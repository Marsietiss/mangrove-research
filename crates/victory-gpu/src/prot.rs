//! PROT-OWNER: ONE owner of title-page protection (ARCH1-LEASE-CRASH-1,
//! PROT-OWNER-1).
//!
//! Every read-only a Mangrove subsystem imposes on title memory is a HOLD in
//! this module, and this module is the only code that changes the protection of
//! a page for those holds. A page is read-only while any hold stands; it goes
//! back to the protection it had before the first hold when the last one goes.
//! A page therefore cannot be left read-only by us without a hold naming who
//! holds it, and a fault can always ask who holds the page (`holds_on`,
//! `can_write`).
//!
//! Before this module, four owners changed protection independently (the write
//! watch, the ARCH-1 read lease, lazy landing windows, `commit_section`) and
//! every pair needed its own composition rule; each missing rule was a
//! 0xC0000005 in which the title wrote a page that was read-only for an owner
//! no handler could name (run 20261204-044908, 052342, 054214, 054438, 055009).
//!
//! Granularity is 4 KiB: the runtime maps title views at page offsets (a 4 KiB
//! view was measured), and a 64 KiB identity missed them.
//!
//! Base protection: the protection a page had when this module first saw it,
//! kept exactly (a read-only base stays read-only, counted `base_ro`). If
//! another owner changes the page's protection while we hold it (we set
//! read-only; it is something else when the last hold goes), that owner's
//! newer protection wins and becomes the base: the last hold never restores
//! over another owner's change. A page we never held is never touched.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_READONLY, PAGE_READWRITE, VirtualProtect, VirtualQuery,
};

/// The pages this module keys on.
pub(crate) const PAGE: usize = 4096;
/// Lock stripes, by 64 KiB group. ARBITER-COST (run 20261204-111227): with 64,
/// groups 4 MiB apart shared a lock and ~20 threads queued on 64 locks (wait
/// 946 ms summed a frame for 824 ms held); 1024 keeps every transition under
/// its page's lock (the protection change and the record together) and only
/// cuts the false sharing.
const STRIPES: usize = 1024;
/// A touched page is remembered (its base) while it has no hold so `self_check`
/// and `sweep` can prove it went back; past this many, empty entries go.
const MOST_EMPTY: usize = 1 << 16;

/// Why a page is read-only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    /// The ARCH-1 read lease: held until a fence value.
    Lease,
    /// The write watch (the texture pass guarding a block).
    Guard,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Lease => "lease",
            Kind::Guard => "guard",
        }
    }
}

/// One owner's hold on one page. Dropping it (`drop_holds`) is the only way a
/// page goes back; the token is not Copy so it is used once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Hold {
    page: usize,
    kind: Kind,
    owner: u64,
}

/// What a writer may do with a page now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Write {
    /// No hold stands and the page is either writable already or ours to give
    /// back (`grant_rw`).
    Granted,
    /// These holds stand. A lease can be waited out (`Kind::Lease`); a guard
    /// is the write watch's to open.
    Deferred(Vec<(Kind, u64)>),
    /// Read-only with no hold of ours: another owner's, not ours to touch.
    Foreign,
    /// Not committed: not ours to touch.
    NotMapped,
}

struct PageState {
    base: u32,
    holds: Vec<(Kind, u64)>,
    /// Another owner may have changed the page's protection since we last
    /// looked (`touched`): the next hold or drop asks the system. While
    /// false and a hold stands, the page is read-only by this module's own
    /// record, and nothing asks.
    unknown: bool,
    /// PROT-LAZY stage B (`VICTORY_PROT_LAZY=2`): no hold stands, and the
    /// page is still read-only from the last LEASE hold, left so by this
    /// module (no give-back syscall). Only with a writable base and only
    /// set under the page's lock together with the read-only it describes.
    /// A new hold takes it with no syscall; a write fault, a kernel write
    /// (`wake`) or an outside change (`outside_change`) gives the base back
    /// under the lock first. Never set at levels 0 and 1.
    idle: bool,
}

static PAGES: [Mutex<BTreeMap<usize, PageState>>; STRIPES] =
    [const { Mutex::new(BTreeMap::new()) }; STRIPES];

static HOLD_N: AtomicU64 = AtomicU64::new(0);
static TO_RO: AtomicU64 = AtomicU64::new(0);
static TO_BASE: AtomicU64 = AtomicU64::new(0);
static DEFERRED: AtomicU64 = AtomicU64::new(0);
static BASE_RO: AtomicU64 = AtomicU64::new(0);
static SWEPT: AtomicU64 = AtomicU64::new(0);
static UNMAPPED: AtomicU64 = AtomicU64::new(0);
static ADOPTED: AtomicU64 = AtomicU64::new(0);
/// Pages a hold could not make read-only (gone or changed under our records).
static HOLD_FAILED: AtomicU64 = AtomicU64::new(0);
static FORGOT: AtomicU64 = AtomicU64::new(0);

/// Pages per lock group: one 64 KiB block. Ownership stays per 4 KiB page;
/// the lock and the protection syscalls go per group and per run of pages
/// (PROT-OWNER-1 rule 5: "a 64 KiB page is 16 entries, batched in one
/// VirtualProtect per contiguous run"). Run 20261204-070715 had one
/// VirtualQuery + one VirtualProtect + one lock per 4 KiB page: guards calls
/// of ~790 ms and 8.4 s per frame in card_record.
const GROUP: usize = 16;

// Cost profile (per frame, swapped by `cost`): time waiting for a stripe
// lock, time in protection syscalls, and their counts.
static LOCK_WAIT_NS: AtomicU64 = AtomicU64::new(0);
static LOCK_TAKES: AtomicU64 = AtomicU64::new(0);
static LOCK_HELD_NS: AtomicU64 = AtomicU64::new(0);
static QUERY_NS: AtomicU64 = AtomicU64::new(0);
static QUERY_N: AtomicU64 = AtomicU64::new(0);
static PROTECT_NS: AtomicU64 = AtomicU64::new(0);
static PROTECT_N: AtomicU64 = AtomicU64::new(0);
static PROTECT_PAGES: AtomicU64 = AtomicU64::new(0);
/// VirtualQuery calls by caller: hold, drop, can_write, grant_rw, forget, other.
static QUERY_BY: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
const Q_HOLD: usize = 0;
const Q_DROP: usize = 1;
const Q_CAN: usize = 2;
const Q_GRANT: usize = 3;
const Q_FORGET: usize = 4;
const Q_OTHER: usize = 5;
/// Pieces decided from our own records, no query.
static KNOWN: AtomicU64 = AtomicU64::new(0);
/// Entries marked unknown by another owner's change (`touched`).
static TOUCHED: AtomicU64 = AtomicU64::new(0);

// PROT-LAZY counters (printed on `cost` only at VICTORY_PROT_LAZY >= 1).
/// Pages left read-only and idle at a lease's last drop (no syscall).
static IDLE_KEPT: AtomicU64 = AtomicU64::new(0);
/// Pages a new hold took from idle (no syscall).
static IDLE_REUSED: AtomicU64 = AtomicU64::new(0);
/// Write faults on idle pages repaired (base given back under the lock).
static IDLE_REPAIRED: AtomicU64 = AtomicU64::new(0);
/// Idle pages given back before a kernel write (`wake`).
static IDLE_WOKEN: AtomicU64 = AtomicU64::new(0);
/// Idle pages an outside change was reported over after the fact
/// (`touched`): the page is then treated as unknown (today's rule).
static IDLE_TOUCHED: AtomicU64 = AtomicU64::new(0);
/// Idle pages now (a gauge, not swapped).
static IDLE_NOW: AtomicU64 = AtomicU64::new(0);
/// Hold pieces decided from records with no query (stage A's per-page rule
/// included).
static HOLD_VQ_SKIPPED: AtomicU64 = AtomicU64::new(0);
/// Drop pieces decided from records with no query.
static DROP_VQ_SKIPPED: AtomicU64 = AtomicU64::new(0);
/// VirtualQuery calls for guard holds and guard drops (the rest of
/// `vq_by[hold]` / `vq_by[drop]` is leases'), at level >= 1.
static QUERY_GUARD: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
/// The title's own VirtualProtect calls that went through `outside_change`.
static TITLE_PROTECTS: AtomicU64 = AtomicU64::new(0);
/// A `who` bit: the query is for a guard's hold or drop (counted apart).
const Q_GUARD: usize = 8;

/// `VICTORY_PROT_LAZY` (read once): 0 = off, today's arbiter exactly; 1 =
/// stage A (per-page decisions from records, the title's VirtualProtect told
/// to the arbiter, split counters; no protection behaviour change); 2 =
/// stage A + B (a lease's last drop leaves the page read-only and idle).
static LEVEL: AtomicU8 = AtomicU8::new(u8::MAX);

#[cfg(test)]
thread_local! {
    /// Tests: this thread's level (other test threads keep theirs).
    static TEST_LEVEL: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
    /// Tests: this thread's protection syscalls (the global counters are
    /// shared by tests running in parallel).
    static MY_VQ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static MY_VP: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub(crate) fn lazy_level() -> u8 {
    #[cfg(test)]
    if let Some(l) = TEST_LEVEL.with(|c| c.get()) {
        return l;
    }
    let l = LEVEL.load(Relaxed);
    if l != u8::MAX {
        return l;
    }
    let v = std::env::var("VICTORY_PROT_LAZY").ok().and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(0).min(2);
    LEVEL.store(v, Relaxed);
    v
}

fn count_vq() {
    #[cfg(test)]
    MY_VQ.with(|c| c.set(c.get() + 1));
}

fn count_vp() {
    #[cfg(test)]
    MY_VP.with(|c| c.set(c.get() + 1));
}

/// A stripe's lock, timed: the wait to take it and the time it is held.
struct Taken {
    map: std::sync::MutexGuard<'static, BTreeMap<usize, PageState>>,
    since: std::time::Instant,
}

impl std::ops::Deref for Taken {
    type Target = BTreeMap<usize, PageState>;
    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl std::ops::DerefMut for Taken {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        LOCK_HELD_NS.fetch_add(self.since.elapsed().as_nanos() as u64, Relaxed);
    }
}

fn take(index: usize) -> Taken {
    let asked = std::time::Instant::now();
    let map = PAGES[index].lock().unwrap_or_else(|e| e.into_inner());
    let since = std::time::Instant::now();
    LOCK_WAIT_NS.fetch_add((since - asked).as_nanos() as u64, Relaxed);
    LOCK_TAKES.fetch_add(1, Relaxed);
    Taken { map, since }
}

/// The stripes in use: `VICTORY_PROT_STRIPES` (a power of two, 1..=1024; read
/// once), default all 1024. For the A/B against the old 64 on one exe; every
/// stripe count keeps a page's holds and protection under one lock.
fn stripes_used() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("VICTORY_PROT_STRIPES")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|n| n.is_power_of_two() && *n <= STRIPES)
            .unwrap_or(STRIPES)
    })
}

fn stripe_index(page: usize) -> usize {
    (page / GROUP) & (stripes_used() - 1)
}

fn stripe(page: usize) -> Taken {
    take(stripe_index(page))
}

/// The region holding `page`: its protection if committed, and the first
/// page after it (every page between has the same state and protection).
fn region(page: usize, who: usize) -> (Option<u32>, usize) {
    if who & Q_GUARD != 0 {
        QUERY_GUARD[usize::from(who & !Q_GUARD == Q_DROP)].fetch_add(1, Relaxed);
    }
    let who = who & !Q_GUARD;
    count_vq();
    QUERY_BY[who].fetch_add(1, Relaxed);
    // SAFETY: plain data filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let began = std::time::Instant::now();
    // SAFETY: a valid out pointer of the right size.
    let n = unsafe { VirtualQuery((page * PAGE) as *const _, &mut info, std::mem::size_of_val(&info)) };
    QUERY_NS.fetch_add(began.elapsed().as_nanos() as u64, Relaxed);
    QUERY_N.fetch_add(1, Relaxed);
    if n == 0 {
        return (None, page + 1);
    }
    let end = ((info.BaseAddress as usize).saturating_add(info.RegionSize) / PAGE).max(page + 1);
    ((info.State == MEM_COMMIT).then_some(info.Protect), end)
}

/// The page's protection, or `None` if it is not committed.
fn query(page: usize) -> Option<u32> {
    region(page, Q_OTHER).0
}

fn query_for(page: usize, who: usize) -> Option<u32> {
    region(page, who).0
}

/// Set `count` pages from `page` (one region: one call).
fn set_run(page: usize, count: usize, protect: u32) -> bool {
    let mut old = 0u32;
    let began = std::time::Instant::now();
    // SAFETY: committed title memory; only its protection changes.
    let ok = (unsafe { VirtualProtect((page * PAGE) as *const _, count * PAGE, protect, &mut old) }) != 0;
    count_vp();
    PROTECT_NS.fetch_add(began.elapsed().as_nanos() as u64, Relaxed);
    PROTECT_N.fetch_add(1, Relaxed);
    PROTECT_PAGES.fetch_add(count as u64, Relaxed);
    ok
}

fn set(page: usize, protect: u32) -> bool {
    set_run(page, 1, protect)
}

/// Walk `[first, last)` in pieces that stay inside one lock group and one
/// region; `f(map, a, b, protect)` runs with the group's lock held (the
/// query is made under it, so nothing of ours changes the piece between the
/// look and the change).
/// `who` names the caller for the query count; a drop (`Q_DROP`) skips a
/// group with no entry of ours in the range without asking the system (a
/// VirtualQuery costs ~56 us here: run 20261204-071923, 34k a frame).
///
/// `known(map, a, b)`: our own records already decide the piece (every page
/// held, so read-only by this module's invariant): `f` runs once with
/// `Some(PAGE_READONLY)` and no query (run 20261204-072315: 7-35k queries a
/// frame for holds on held pages and drops that leave a hold, ~80 us each,
/// against ~3 us for a VirtualProtect).
fn each_piece(
    first: usize,
    last: usize,
    who: usize,
    known: impl Fn(&BTreeMap<usize, PageState>, usize, usize) -> Option<u32>,
    mut f: impl FnMut(&mut BTreeMap<usize, PageState>, usize, usize, Option<u32>),
) {
    let mut page = first;
    while page < last {
        let group_end = (page / GROUP + 1) * GROUP;
        let stop = last.min(group_end);
        let mut map = stripe(page);
        if who & !Q_GUARD == Q_DROP && map.range(page..stop).next().is_none() {
            page = stop;
            continue;
        }
        if let Some(protect) = known(&map, page, stop) {
            KNOWN.fetch_add(1, Relaxed);
            if who & !Q_GUARD == Q_DROP {
                DROP_VQ_SKIPPED.fetch_add(1, Relaxed);
            } else if who & !Q_GUARD == Q_HOLD {
                HOLD_VQ_SKIPPED.fetch_add(1, Relaxed);
            }
            f(&mut map, page, stop, Some(protect));
            page = stop;
            continue;
        }
        while page < stop {
            let (protect, region_end) = region(page, who);
            let end = region_end.min(stop);
            f(&mut map, page, end, protect);
            page = end;
        }
    }
}

/// What our own records say every page of `[a, b)` is now, when they say one
/// thing for all of them: read-only while held, else the base we gave back.
/// `None` (ask the system) for a page with no entry or marked unknown (an
/// outside change was reported: `touched`), or pages that differ.
/// LEASE-COST (run 20261204-081502: 24k queries a second, half of them for
/// pages whose state was ours to know).
fn effective_all(map: &BTreeMap<usize, PageState>, a: usize, b: usize) -> Option<u32> {
    let mut all = None;
    for index in a..b {
        let e = map.get(&index)?;
        if e.unknown {
            return None;
        }
        let now = if e.holds.is_empty() { e.base } else { PAGE_READONLY };
        match all {
            None => all = Some(now),
            Some(x) if x == now => {}
            Some(_) => return None,
        }
    }
    all
}

/// A drop's known case: every entry of ours in `[a, b)` is held and not
/// marked unknown, so read-only by this module's invariant (the pages with no
/// entry are skipped by the drop).
fn held_all(map: &BTreeMap<usize, PageState>, a: usize, b: usize) -> Option<u32> {
    map.range(a..b).all(|(_, e)| !e.unknown && !e.holds.is_empty()).then_some(PAGE_READONLY)
}

/// The protection to go back to when the last hold goes: the page's protection
/// at the first hold, taken BEFORE that hold changes it. A read-only base stays
/// read-only (counted: `base_ro`); this module never infers that an originally
/// read-only page was writable.
fn base_of(old: u32) -> u32 {
    if old == PAGE_READONLY {
        BASE_RO.fetch_add(1, Relaxed);
    }
    old
}

/// Hold `[start, start + len)` for `(kind, owner)`: the pages become read-only.
/// Returns the holds to drop and the protection the FIRST page had before this
/// call (the write watch's `guardable` test). Pages that are not committed are
/// skipped (counted) and get no hold. One lock take per 64 KiB group and one
/// `VirtualProtect` per run of pages that are not read-only yet.
pub(crate) fn hold(start: usize, len: usize, kind: Kind, owner: u64) -> (Vec<Hold>, u32) {
    if lazy_level() >= 1 {
        return hold_lazy(start, len, kind, owner);
    }
    let first = start / PAGE;
    let last = start.saturating_add(len.max(1)).div_ceil(PAGE);
    let mut holds = Vec::with_capacity(last.saturating_sub(first));
    let mut old_first = PAGE_READWRITE;
    let mut seen = false;
    // A given-back page is trusted only for a lease (short-lived, on section
    // views whose remaps are told: title_memory_remapped / unmapping). The
    // write watch keeps asking for pages nobody holds: it guards memory whose
    // replacement it may not be told of (other_memory_at_a_guarded_address_*).
    let known = |map: &BTreeMap<usize, PageState>, a: usize, b: usize| {
        if kind == Kind::Lease {
            effective_all(map, a, b)
        } else {
            (a..b).all(|p| map.get(&p).is_some_and(|e| !e.holds.is_empty() && !e.unknown)).then_some(PAGE_READONLY)
        }
    };
    each_piece(first, last, Q_HOLD, known, |map, a, b, protect| {
        let Some(old) = protect else {
            UNMAPPED.fetch_add((b - a) as u64, Relaxed);
            return;
        };
        if !seen {
            old_first = old;
            seen = true;
        }
        for index in a..b {
            let entry = map
                .entry(index)
                .or_insert_with(|| PageState { base: base_of(old), holds: Vec::new(), unknown: false, idle: false });
            if entry.holds.is_empty() && entry.base != old {
                // Nobody holds it: what the page is now is its base (an
                // outside change reported by `touched` and looked at above).
                ADOPTED.fetch_add(1, Relaxed);
                entry.base = base_of(old);
            }
            if !entry.holds.contains(&(kind, owner)) {
                entry.holds.push((kind, owner));
                HOLD_N.fetch_add(1, Relaxed);
            }
            holds.push(Hold { page: index, kind, owner });
        }
        // A hold means read-only NOW, whatever an earlier hold assumed (a new
        // mapping at the address, an opening that bypassed us).
        let read_only = old == PAGE_READONLY || set_run(a, b - a, PAGE_READONLY);
        if old != PAGE_READONLY && read_only {
            TO_RO.fetch_add((b - a) as u64, Relaxed);
        }
        if read_only {
            for index in a..b {
                if let Some(entry) = map.get_mut(&index) {
                    entry.unknown = false;
                }
            }
        } else {
            // Not made read-only (gone or changed under our records): no hold
            // on these pages, and the next look asks the system.
            for index in a..b {
                if let Some(entry) = map.get_mut(&index)
                    && let Some(i) = entry.holds.iter().position(|&x| x == (kind, owner))
                {
                    entry.holds.remove(i);
                    HOLD_N.fetch_sub(1, Relaxed);
                    entry.unknown = true;
                }
            }
            holds.retain(|h| h.page < a || h.page >= b);
            HOLD_FAILED.fetch_add((b - a) as u64, Relaxed);
        }
    });
    (holds, old_first)
}

/// Clear a page's idle mark (the gauge follows).
fn unidle(entry: &mut PageState) {
    if entry.idle {
        entry.idle = false;
        IDLE_NOW.fetch_sub(1, Relaxed);
    }
}

/// PROT-LAZY [`hold`] (`VICTORY_PROT_LAZY >= 1`). Same contract as today's
/// hold; what changes is how much is asked of the system:
/// - stage A: a lease's piece is decided PER PAGE from our records when every
///   page has an entry not marked unknown (held or idle -> read-only now; given
///   back -> its base), and one `VirtualProtect` per run of pages not
///   read-only yet. Today's rule wanted every page of the piece in ONE state
///   and asked otherwise; lease view pages sit at 4 KiB offsets, so their
///   64 KiB groups are routinely half held by an overlapping entry.
/// - stage B: an idle page is read-only by our own last lease (no syscall to
///   take it). Its base stays the base (never adopted as read-only), and the
///   protection reported for it is its base (what the page is for everyone
///   but this module), so the write watch's `guardable` test sees what it saw
///   before stage B.
///
/// The write watch's holds keep asking for pages nobody holds (untold
/// replacement, `other_memory_at_a_guarded_address_*`): an idle page is
/// nobody's hold, so a guard asks for it as today, and a read-only answer on
/// an idle page that no outside change was reported over is our own.
fn hold_lazy(start: usize, len: usize, kind: Kind, owner: u64) -> (Vec<Hold>, u32) {
    let first = start / PAGE;
    let last = start.saturating_add(len.max(1)).div_ceil(PAGE);
    let mut holds = Vec::with_capacity(last.saturating_sub(first));
    let mut old_first = PAGE_READWRITE;
    let mut seen = false;
    let guard_bit = if kind == Kind::Guard { Q_GUARD } else { 0 };
    let mut page = first;
    while page < last {
        let stop = last.min((page / GROUP + 1) * GROUP);
        let mut map = stripe(page);
        let known = (page..stop).all(|p| {
            map.get(&p).is_some_and(|e| !e.unknown && (kind == Kind::Lease || !e.holds.is_empty()))
        });
        if known {
            HOLD_VQ_SKIPPED.fetch_add(1, Relaxed);
            KNOWN.fetch_add(1, Relaxed);
            // Runs of pages that are not read-only yet: (first, count).
            let mut runs: Vec<(usize, usize)> = Vec::new();
            for index in page..stop {
                let entry = map.get_mut(&index).expect("known: every page has an entry");
                let read_only_now = !entry.holds.is_empty() || entry.idle || entry.base == PAGE_READONLY;
                if !seen {
                    old_first = if entry.holds.is_empty() { entry.base } else { PAGE_READONLY };
                    seen = true;
                }
                if entry.idle {
                    unidle(entry);
                    if kind == Kind::Lease {
                        IDLE_REUSED.fetch_add(1, Relaxed);
                    }
                }
                if !entry.holds.contains(&(kind, owner)) {
                    entry.holds.push((kind, owner));
                    HOLD_N.fetch_add(1, Relaxed);
                }
                holds.push(Hold { page: index, kind, owner });
                if !read_only_now {
                    match runs.last_mut() {
                        Some((a, n)) if *a + *n == index => *n += 1,
                        _ => runs.push((index, 1)),
                    }
                }
            }
            for (a, n) in runs {
                if set_run(a, n, PAGE_READONLY) {
                    TO_RO.fetch_add(n as u64, Relaxed);
                } else {
                    // Not made read-only (gone or changed under our records):
                    // no hold on these pages, and the next look asks.
                    for index in a..a + n {
                        if let Some(entry) = map.get_mut(&index)
                            && let Some(i) = entry.holds.iter().position(|&x| x == (kind, owner))
                        {
                            entry.holds.remove(i);
                            HOLD_N.fetch_sub(1, Relaxed);
                            entry.unknown = true;
                        }
                    }
                    holds.retain(|h| h.page < a || h.page >= a + n);
                    HOLD_FAILED.fetch_add(n as u64, Relaxed);
                }
            }
            page = stop;
            continue;
        }
        while page < stop {
            let (protect, region_end) = region(page, Q_HOLD | guard_bit);
            let end = region_end.min(stop);
            let (a, b) = (page, end);
            page = end;
            let Some(old) = protect else {
                UNMAPPED.fetch_add((b - a) as u64, Relaxed);
                continue;
            };
            for index in a..b {
                let entry = map
                    .entry(index)
                    .or_insert_with(|| PageState { base: base_of(old), holds: Vec::new(), unknown: false, idle: false });
                // Our own idle read-only, nothing reported over it: the base
                // stays (never adopted read-only), and it is what the page is.
                let ours_idle = entry.idle && !entry.unknown && old == PAGE_READONLY;
                if !seen {
                    old_first = if ours_idle { entry.base } else { old };
                    seen = true;
                }
                if entry.holds.is_empty() && entry.base != old && !ours_idle {
                    ADOPTED.fetch_add(1, Relaxed);
                    entry.base = base_of(old);
                }
                if entry.idle {
                    unidle(entry);
                    if ours_idle && kind == Kind::Lease {
                        IDLE_REUSED.fetch_add(1, Relaxed);
                    }
                }
                if !entry.holds.contains(&(kind, owner)) {
                    entry.holds.push((kind, owner));
                    HOLD_N.fetch_add(1, Relaxed);
                }
                holds.push(Hold { page: index, kind, owner });
            }
            let read_only = old == PAGE_READONLY || set_run(a, b - a, PAGE_READONLY);
            if old != PAGE_READONLY && read_only {
                TO_RO.fetch_add((b - a) as u64, Relaxed);
            }
            if read_only {
                for index in a..b {
                    if let Some(entry) = map.get_mut(&index) {
                        entry.unknown = false;
                    }
                }
            } else {
                for index in a..b {
                    if let Some(entry) = map.get_mut(&index)
                        && let Some(i) = entry.holds.iter().position(|&x| x == (kind, owner))
                    {
                        entry.holds.remove(i);
                        HOLD_N.fetch_sub(1, Relaxed);
                        entry.unknown = true;
                    }
                }
                holds.retain(|h| h.page < a || h.page >= b);
                HOLD_FAILED.fetch_add((b - a) as u64, Relaxed);
            }
        }
    }
    (holds, old_first)
}

/// Give back the idle run around `page` (inside its 64 KiB group) under the
/// group's lock, already held as `map`: one `VirtualProtect` per run of one
/// base. Only idle pages with no outside change reported over them. Returns
/// how many pages went back.
fn give_back_idle(map: &mut BTreeMap<usize, PageState>, from: usize, to: usize) -> u64 {
    let mut runs = Runs::default();
    let mut n = 0;
    for index in from..to {
        match map.get_mut(&index) {
            Some(entry) if entry.idle && !entry.unknown && entry.holds.is_empty() => {
                unidle(entry);
                runs.add(index, entry.base);
                n += 1;
            }
            _ => runs.flush(),
        }
    }
    runs.flush();
    n
}

/// The run of idle pages (with no outside change reported) that holds `page`,
/// inside its group: `[from, to)`.
fn idle_run(map: &BTreeMap<usize, PageState>, page: usize) -> Option<(usize, usize)> {
    let idle = |p: usize| map.get(&p).is_some_and(|e| e.idle && !e.unknown && e.holds.is_empty());
    if !idle(page) {
        return None;
    }
    let g0 = page / GROUP * GROUP;
    let mut from = page;
    while from > g0 && idle(from - 1) {
        from -= 1;
    }
    let mut to = page + 1;
    while to < g0 + GROUP && idle(to) {
        to += 1;
    }
    Some((from, to))
}

/// A write fault at `at` (stage B): if its page is idle, give its idle run
/// back to the base under the page's lock and say so (the store retries).
/// The look and the change are one step under the lock that every hold and
/// drop of the page takes, so no hold can come between them. Counted
/// (`idle_repaired`).
pub(crate) fn repair_idle(at: usize) -> bool {
    if IDLE_NOW.load(Relaxed) == 0 {
        return false;
    }
    let page = at / PAGE;
    let mut map = stripe(page);
    let Some((from, to)) = idle_run(&map, page) else { return false };
    if give_back_idle(&mut map, from, to) == 0 {
        return false;
    }
    IDLE_REPAIRED.fetch_add(1, Relaxed);
    true
}

/// Before a kernel write into `[at, at + len)` (a file read, a DirectStorage
/// read): the kernel's write fails on a read-only page instead of faulting,
/// so idle pages there go back to their base first, under their locks.
/// Counted (`idle_woken`). Nothing to do while no page is idle.
pub(crate) fn wake(at: usize, len: usize) {
    if len == 0 || IDLE_NOW.load(Relaxed) == 0 {
        return;
    }
    let first = at / PAGE;
    let last = at.saturating_add(len).div_ceil(PAGE);
    let mut page = first;
    while page < last {
        let stop = last.min((page / GROUP + 1) * GROUP);
        let mut map = stripe(page);
        let n = give_back_idle(&mut map, page, stop);
        IDLE_WOKEN.fetch_add(n, Relaxed);
        page = stop;
    }
}

/// Another owner is about to change the protection of `[start, start + len)`
/// (the title's own `VirtualProtect`): our idle read-only there goes back to
/// its base FIRST (so the title's call sees and replaces the page's real
/// protection), every page of ours there is marked unknown, and the change
/// runs while the groups' locks are held, so no hold or drop of ours can
/// interleave with it (the records and the protection agree when the locks
/// go). Past 64 groups the locks are taken one group at a time, and the
/// range is told again after the change (`touched`).
pub(crate) fn outside_change<T>(start: usize, len: usize, change: impl FnOnce() -> T) -> T {
    let first = start / PAGE;
    let last = start.saturating_add(len.max(1)).div_ceil(PAGE);
    let (g0, g1) = (first / GROUP, last.div_ceil(GROUP));
    let mark = |map: &mut BTreeMap<usize, PageState>, a: usize, b: usize| {
        let _ = give_back_idle(map, a, b);
        for (_, entry) in map.range_mut(a..b) {
            entry.unknown = true;
            TOUCHED.fetch_add(1, Relaxed);
        }
    };
    if g1 - g0 <= 64 {
        let mut stripes: Vec<usize> = (g0..g1).map(|g| stripe_index(g * GROUP)).collect();
        stripes.sort_unstable();
        stripes.dedup();
        // Ascending stripe order: no other path holds two stripes at once.
        let mut taken: Vec<(usize, Taken)> = stripes.into_iter().map(|i| (i, take(i))).collect();
        let mut page = first;
        while page < last {
            let stop = last.min((page / GROUP + 1) * GROUP);
            let i = stripe_index(page);
            let map = &mut taken.iter_mut().find(|(j, _)| *j == i).expect("taken above").1;
            mark(map, page, stop);
            page = stop;
        }
        return change();
    }
    let mut page = first;
    while page < last {
        let stop = last.min((page / GROUP + 1) * GROUP);
        let mut map = stripe(page);
        mark(&mut map, page, stop);
        page = stop;
    }
    let r = change();
    touched(start, len);
    r
}

/// What the title's `VirtualProtect` import is bound to: at level >= 1 our
/// wrapper ([`title_virtual_protect`]), else the system's own.
pub(crate) fn bind_title_protect(address: usize) -> usize {
    if lazy_level() == 0 {
        return address;
    }
    TITLE_PROTECT_REAL.store(address, Relaxed);
    tracing::info!("PROT-LAZY: the title's VirtualProtect import goes through the protection arbiter");
    title_virtual_protect as *const () as usize
}

static TITLE_PROTECT_REAL: AtomicUsize = AtomicUsize::new(0);

/// The title's `VirtualProtect`, told to the arbiter ([`outside_change`]).
unsafe extern "system" fn title_virtual_protect(at: *const core::ffi::c_void, size: usize, new: u32, old: *mut u32) -> i32 {
    TITLE_PROTECTS.fetch_add(1, Relaxed);
    // SAFETY: the system's VirtualProtect, stored at binding.
    let real: unsafe extern "system" fn(*const core::ffi::c_void, usize, u32, *mut u32) -> i32 =
        unsafe { std::mem::transmute(TITLE_PROTECT_REAL.load(Relaxed)) };
    // SAFETY: the title's own call, as it made it.
    outside_change(at as usize, size, || unsafe { real(at, size, new, old) })
}

/// Pages to give back, gathered into runs of one base.
#[derive(Default)]
struct Runs(Option<(usize, usize, u32)>);

impl Runs {
    fn add(&mut self, page: usize, base: u32) {
        match &mut self.0 {
            Some((start, count, b)) if *start + *count == page && *b == base => *count += 1,
            _ => {
                self.flush();
                self.0 = Some((page, 1, base));
            }
        }
    }
    fn flush(&mut self) {
        if let Some((start, count, base)) = self.0.take()
            && set_run(start, count, base)
        {
            TO_BASE.fetch_add(count as u64, Relaxed);
        }
    }
}

/// One piece of a drop, under its group's lock: `remove` takes the dropped
/// holds off each page's entry; a page whose last hold went is given back
/// (`give_back`'s rule) in runs. Returns (any entry seen, all writable).
fn release_piece(
    map: &mut BTreeMap<usize, PageState>,
    a: usize,
    b: usize,
    before: u32,
    lazy: bool,
    mut remove: impl FnMut(usize, &mut PageState),
) -> (bool, bool) {
    let mut seen = false;
    let mut writable = true;
    let mut runs = Runs::default();
    for index in a..b {
        let Some(entry) = map.get_mut(&index) else {
            runs.flush();
            continue;
        };
        seen = true;
        remove(index, entry);
        // Looked at now: a page still held is known read-only only if it is.
        entry.unknown = !entry.holds.is_empty() && before != PAGE_READONLY;
        if entry.holds.is_empty() && lazy && before == PAGE_READONLY && entry.base != PAGE_READONLY {
            // PROT-LAZY stage B: read-only by our own hold, under this lock:
            // left so, marked idle, no give-back syscall.
            runs.flush();
            if !entry.idle {
                entry.idle = true;
                IDLE_NOW.fetch_add(1, Relaxed);
            }
            IDLE_KEPT.fetch_add(1, Relaxed);
            writable = false;
        } else if entry.holds.is_empty() {
            match give_back_to(entry, before) {
                Some(base) => runs.add(index, base),
                None => runs.flush(),
            }
            writable &= entry.base != PAGE_READONLY;
        } else {
            runs.flush();
            writable = false;
        }
    }
    runs.flush();
    (seen, writable)
}

/// Drop holds: each page whose last hold this is goes back to its base. A page
/// another hold still wants stays read-only. Returns the protection the first
/// page had before this drop and whether every page is writable now.
pub(crate) fn drop_holds(holds: &[Hold]) -> (u32, bool) {
    let mut old_first = 0;
    let mut seen = false;
    let mut writable = true;
    let mut at = 0;
    while at < holds.len() {
        // A run of holds of one (kind, owner) on consecutive pages.
        let h = holds[at];
        let mut next = at + 1;
        while next < holds.len()
            && holds[next].kind == h.kind
            && holds[next].owner == h.owner
            && holds[next].page == holds[next - 1].page + 1
        {
            next += 1;
        }
        let (first, last) = (h.page, holds[next - 1].page + 1);
        let level = lazy_level();
        let lazy = level >= 2 && h.kind == Kind::Lease;
        let who = if level >= 1 && h.kind == Kind::Guard { Q_DROP | Q_GUARD } else { Q_DROP };
        // A lease's last drop is decided from our records (see `hold`); any
        // other kind asks when its drop leaves a page with no hold.
        let known = |map: &BTreeMap<usize, PageState>, a: usize, b: usize| {
            if h.kind == Kind::Lease {
                held_all(map, a, b)
            } else {
                map.range(a..b).all(|(_, e)| !e.unknown && e.holds.iter().any(|&x| x != (h.kind, h.owner))).then_some(PAGE_READONLY)
            }
        };
        each_piece(first, last, who, known, |map, a, b, protect| {
            let before = protect.unwrap_or(0);
            let (any, all) = release_piece(map, a, b, before, lazy, |_, entry| {
                if let Some(i) = entry.holds.iter().position(|&x| x == (h.kind, h.owner)) {
                    entry.holds.remove(i);
                    HOLD_N.fetch_sub(1, Relaxed);
                }
            });
            if any && !seen {
                old_first = before;
                seen = true;
            }
            writable &= all;
        });
        at = next;
    }
    (old_first, writable)
}

/// The last hold on a page went: what to set it to. Back to its base, but
/// only over our own read-only (`Some(base)`). If the page is something else
/// now, another owner changed it under our hold; its protection wins and
/// becomes the base (counted), and nothing is set.
fn give_back_to(entry: &mut PageState, before: u32) -> Option<u32> {
    if before == PAGE_READONLY {
        (entry.base != PAGE_READONLY).then_some(entry.base)
    } else {
        if before != 0 && before != entry.base {
            ADOPTED.fetch_add(1, Relaxed);
            entry.base = before;
        }
        None
    }
}

/// The memory at `[start, start + len)` is being unmapped, freed or mapped
/// again: forget every page of it (holds and base). Holds and bases are of the
/// memory that WAS there; kept, they would describe the next mapping at the
/// address (a hold that skips making it read-only; a base from another
/// mapping). A page our holds left read-only gets its base back FIRST: the
/// mapping may stay (a remap at the same address keeps the page), and a
/// read-only page nobody holds is an access violation nobody takes. A token
/// dropped later finds no entry and does nothing.
pub(crate) fn forget(start: usize, len: usize) {
    if len == 0 {
        return;
    }
    let first = start / PAGE;
    let last = start.saturating_add(len).div_ceil(PAGE);
    if last - first <= 4 * STRIPES * GROUP {
        // One lock take per 64 KiB group, not per page.
        let mut page = first;
        while page < last {
            let stop = last.min((page / GROUP + 1) * GROUP);
            let mut map = stripe(page);
            let gone: Vec<usize> = map.range(page..stop).map(|(&p, _)| p).collect();
            // One query per region for the pages our holds left read-only.
            let mut region_of: Option<(usize, Option<u32>)> = None;
            for p in gone {
                if let Some(entry) = map.remove(&p) {
                    if entry.idle {
                        IDLE_NOW.fetch_sub(1, Relaxed);
                    }
                    if (!entry.holds.is_empty() || entry.idle) && entry.base != PAGE_READONLY {
                        let protect = match region_of {
                            Some((end, protect)) if p < end => protect,
                            _ => {
                                let (protect, end) = region(p, Q_FORGET);
                                region_of = Some((end, protect));
                                protect
                            }
                        };
                        if protect == Some(PAGE_READONLY) && set(p, entry.base) {
                            TO_BASE.fetch_add(1, Relaxed);
                        }
                    }
                    HOLD_N.fetch_sub(entry.holds.len() as u64, Relaxed);
                    FORGOT.fetch_add(1, Relaxed);
                }
            }
            page = stop;
        }
        return;
    }
    for stripe_index in 0..STRIPES {
        let mut map = take(stripe_index);
        let gone: Vec<usize> = map.range(first..last).map(|(&p, _)| p).collect();
        for page in gone {
            if let Some(entry) = map.remove(&page) {
                let_go(page, &entry);
            }
        }
    }
}

/// A forgotten page: our holds go, and a read-only they made goes with them.
fn let_go(page: usize, entry: &PageState) {
    if entry.idle {
        IDLE_NOW.fetch_sub(1, Relaxed);
    }
    if !entry.holds.is_empty() || entry.idle {
        HOLD_N.fetch_sub(entry.holds.len() as u64, Relaxed);
        if entry.base != PAGE_READONLY && query_for(page, Q_FORGET) == Some(PAGE_READONLY) && set(page, entry.base) {
            TO_BASE.fetch_add(1, Relaxed);
        }
    }
    FORGOT.fetch_add(1, Relaxed);
}

/// Another owner changed (or may have changed) the protection of
/// `[start, start + len)` without a hold here: the title's own protection
/// call, a lazy landing window. Our records of those pages are no longer
/// authoritative: their next hold or drop asks the system. No syscall; one
/// lock take per 64 KiB group that has entries.
pub(crate) fn touched(start: usize, len: usize) {
    if len == 0 {
        return;
    }
    let first = start / PAGE;
    let last = start.saturating_add(len).div_ceil(PAGE);
    if last - first > 4 * STRIPES * GROUP {
        for stripe_index in 0..STRIPES {
            let mut map = take(stripe_index);
            for (_, entry) in map.range_mut(first..last) {
                entry.unknown = true;
                TOUCHED.fetch_add(1, Relaxed);
                if entry.idle {
                    IDLE_TOUCHED.fetch_add(1, Relaxed);
                }
            }
        }
        return;
    }
    let mut page = first;
    while page < last {
        let stop = last.min((page / GROUP + 1) * GROUP);
        let mut map = stripe(page);
        for (_, entry) in map.range_mut(page..stop) {
            entry.unknown = true;
            TOUCHED.fetch_add(1, Relaxed);
            if entry.idle {
                IDLE_TOUCHED.fetch_add(1, Relaxed);
            }
        }
        page = stop;
    }
}

/// Drop the holds of one `(kind, owner)` over `[start, start + len)` and no
/// other: an orphan's recovery must never take a LIVE owner's hold with it
/// (`drop_at` drops every hold of the kind).
pub(crate) fn drop_owner(start: usize, len: usize, kind: Kind, owner: u64) -> (u32, bool) {
    let first = start / PAGE;
    let last = start.saturating_add(len.max(1)).div_ceil(PAGE);
    let holds: Vec<Hold> = (first..last).map(|page| Hold { page, kind, owner }).collect();
    drop_holds(&holds)
}

/// Under the page's own lock (where a hold and its read-only are set
/// together): a lease hold stands on the page and the page is not read-only.
/// A real ownership conflict, not a fault racing a hold being taken.
pub(crate) fn lease_conflict(at: usize) -> bool {
    let page = at / PAGE;
    let map = stripe(page);
    let leased = map.get(&page).is_some_and(|e| e.holds.iter().any(|(k, _)| *k == Kind::Lease));
    leased && query_for(page, Q_OTHER).is_some_and(|p| p != PAGE_READONLY)
}

/// A write fault's last look, taken ONCE under the page's own lock (where the
/// arbiter changes a page's holds and its protection together): the page is
/// writable now (a stale fault: retry), held by a lease (the lease handler
/// waits: re-dispatch), or neither (not resolvable here). Two separate looks
/// (an unlocked query, then the holds) race a release or a hold between them
/// (run 20261204-073512: a store given up on a page a lease took meanwhile).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Settle {
    Writable,
    Leased,
    Other,
}

pub(crate) fn settle(at: usize) -> Settle {
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_WRITECOPY};
    let page = at / PAGE;
    let mut map = stripe(page);
    // PROT-LAZY: our own idle read-only goes back under this lock.
    if let Some((from, to)) = idle_run(&map, page)
        && give_back_idle(&mut map, from, to) > 0
    {
        IDLE_REPAIRED.fetch_add(1, Relaxed);
        return Settle::Writable;
    }
    let leased = map.get(&page).is_some_and(|e| e.holds.iter().any(|(k, _)| *k == Kind::Lease));
    let writable = query_for(page, Q_OTHER).is_some_and(|p| {
        matches!(p & 0xff, PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)
    });
    if writable {
        Settle::Writable
    } else if leased {
        Settle::Leased
    } else {
        Settle::Other
    }
}

/// A write fault's LAST look before it is given up (an access violation):
/// the decision and, for the arbiter's own leftover, its repair, made under
/// the page's lock with the system's answer read inside it, so no hold or drop
/// of ours can slip between the look and the decision (PROT-OWNER-1 rule 6:
/// one decision, one place). Crashes 20261204-104642 and -105414: the write
/// watch gave up on a read-only section-view page from separate looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LastLook {
    /// Writable now: retry the store.
    Writable,
    /// A lease holds it: re-dispatch (the lease handler waits).
    Leased,
    /// Guard holds only: the write watch decides (it may hold a stale one).
    Guarded,
    /// Ours, no hold left, read-only over a writable base, a mapped view's
    /// page: given back now (counted `leftover`); retry.
    Repaired,
    /// Read-only, and nothing of ours explains it: not ours to touch.
    Foreign,
    /// Not committed.
    NotMapped,
}

/// Leftovers repaired by [`last_look`] (since the start; never swapped).
static LEFTOVER: AtomicU64 = AtomicU64::new(0);

/// Leftover read-only pages [`last_look`] gave back, since the start.
pub(crate) fn leftovers() -> u64 {
    LEFTOVER.load(Relaxed)
}

pub(crate) fn last_look(at: usize) -> LastLook {
    use windows_sys::Win32::System::Memory::{MEM_MAPPED, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_WRITECOPY};
    let page = at / PAGE;
    let mut map = stripe(page);
    QUERY_BY[Q_OTHER].fetch_add(1, Relaxed);
    // SAFETY: plain data filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer of the right size.
    let n = unsafe { VirtualQuery((page * PAGE) as *const _, &mut info, std::mem::size_of_val(&info)) };
    QUERY_N.fetch_add(1, Relaxed);
    count_vq();
    if n == 0 || info.State != MEM_COMMIT {
        return LastLook::NotMapped;
    }
    if matches!(info.Protect & 0xff, PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY) {
        return LastLook::Writable;
    }
    // PROT-LAZY: our own idle read-only (no hold, no outside change reported
    // over it), private or mapped memory alike: given back under this lock.
    if info.Protect == PAGE_READONLY
        && let Some((from, to)) = idle_run(&map, page)
        && give_back_idle(&mut map, from, to) > 0
    {
        IDLE_REPAIRED.fetch_add(1, Relaxed);
        return LastLook::Repaired;
    }
    let Some(entry) = map.get_mut(&page) else { return LastLook::Foreign };
    if entry.holds.iter().any(|(k, _)| *k == Kind::Lease) {
        return LastLook::Leased;
    }
    if !entry.holds.is_empty() {
        return LastLook::Guarded;
    }
    // No hold of ours stands. Repaired only where nothing else of ours can
    // own a read-only: a mapped view (lazy windows are private memory),
    // read-only exactly, our records not marked changed by another owner, and
    // a writable base (a read-only base is the title's own).
    if info.Type == MEM_MAPPED && info.Protect == PAGE_READONLY && !entry.unknown && entry.base != PAGE_READONLY && set(page, entry.base) {
        LEFTOVER.fetch_add(1, Relaxed);
        TO_BASE.fetch_add(1, Relaxed);
        return LastLook::Repaired;
    }
    LastLook::Foreign
}

/// Who holds the page at `at` now.
pub(crate) fn holds_on(at: usize) -> Vec<(Kind, u64)> {
    let page = at / PAGE;
    stripe(page).get(&page).map(|p| p.holds.clone()).unwrap_or_default()
}

/// Whether a lease holds the page at `at`.
pub(crate) fn lease_holds(at: usize) -> bool {
    holds_on(at).iter().any(|(k, _)| *k == Kind::Lease)
}

/// Canonicalise an address to this module's page.
pub(crate) fn page_of(at: usize) -> usize {
    at / PAGE * PAGE
}

/// What a writer may do with the page at `at` now.
pub(crate) fn can_write(at: usize) -> Write {
    let page = at / PAGE;
    let (holds, ours) = {
        let map = stripe(page);
        match map.get(&page) {
            Some(entry) => (entry.holds.clone(), entry.base != PAGE_READONLY),
            None => (Vec::new(), false),
        }
    };
    // A hold stands: deferred, whatever the system says (a hold is only taken
    // on committed memory and forgotten when it goes); no query needed.
    if !holds.is_empty() {
        DEFERRED.fetch_add(1, Relaxed);
        return Write::Deferred(holds);
    }
    let Some(protect) = query_for(page, Q_CAN) else {
        return Write::NotMapped;
    };
    if protect == PAGE_READONLY && !ours {
        // Read-only, and not by a hold of ours (never held, or its own base is
        // read-only): another owner's.
        return Write::Foreign;
    }
    Write::Granted
}

/// Make the page at `at` writable if nothing holds it: an opening. Returns
/// whether it did; `false` means a hold stands (the caller defers or waits).
pub(crate) fn grant_rw(at: usize) -> bool {
    let page = at / PAGE;
    let Some(old) = query_for(page, Q_GRANT) else { return false };
    let mut map = stripe(page);
    match map.get_mut(&page) {
        Some(entry) if !entry.holds.is_empty() => false,
        Some(entry) => {
            if old != entry.base && set(page, entry.base) {
                TO_BASE.fetch_add(1, Relaxed);
            }
            unidle(entry);
            entry.base != PAGE_READONLY
        }
        None => {
            // Not ours (no hold ever taken): only a writable page is left alone;
            // a read-only one is foreign.
            old != PAGE_READONLY
        }
    }
}

/// Drop every hold of `kind` over `[start, start + len)`: the way a subsystem
/// that does not keep its tokens (the write watch opens a block) gives the page
/// back. Returns the protection the first page had before the drop and whether
/// the pages are writable now (no hold left on any). A hold of another kind
/// keeps them read-only. One lock take per group, one `VirtualProtect` per run.
pub(crate) fn drop_at(start: usize, len: usize, kind: Kind) -> (u32, bool) {
    let first = start / PAGE;
    let last = start.saturating_add(len.max(1)).div_ceil(PAGE);
    let mut writable = true;
    let mut old_first = 0;
    let mut seen = false;
    let keeps = |map: &BTreeMap<usize, PageState>, a: usize, b: usize| {
        map.range(a..b).all(|(_, e)| !e.unknown && e.holds.iter().any(|&(k, _)| k != kind)).then_some(PAGE_READONLY)
    };
    let who = if lazy_level() >= 1 && kind == Kind::Guard { Q_DROP | Q_GUARD } else { Q_DROP };
    each_piece(first, last, who, keeps, |map, a, b, protect| {
        let before = protect.unwrap_or(0);
        // Never idle: an opening (the watch's, a forced lease drop) wants
        // the page writable now.
        let (any, all) = release_piece(map, a, b, before, false, |_, entry| {
            entry.holds.retain(|&(k, _)| {
                if k == kind {
                    HOLD_N.fetch_sub(1, Relaxed);
                    false
                } else {
                    true
                }
            });
        });
        if any && !seen {
            old_first = before;
            seen = true;
        }
        writable &= all;
    });
    // Nothing of ours in the range: nothing was given back.
    (old_first, writable && seen)
}

/// Restore a page whose holds are all gone but that was found read-only: the
/// self-healing sweep. Returns whether it changed anything.
pub(crate) fn restore_base(at: usize) -> bool {
    let page = at / PAGE;
    let mut map = stripe(page);
    let Some(entry) = map.get_mut(&page) else { return false };
    if !entry.holds.is_empty() {
        return false;
    }
    if entry.base != PAGE_READONLY && query(page) == Some(PAGE_READONLY) {
        if set(page, entry.base) {
            unidle(entry);
            SWEPT.fetch_add(1, Relaxed);
            return true;
        }
    }
    false
}

/// Prove the invariant: a page with no hold is at its base, a page with a hold
/// is read-only. Returns the offending pages (and fixes them: this is the
/// self-healing check, run per frame). Counted.
pub(crate) fn self_check() -> Vec<usize> {
    let mut bad = Vec::new();
    for stripe_index in 0..STRIPES {
        let mut map = PAGES[stripe_index].lock().unwrap_or_else(|e| e.into_inner());
        let mut empty = 0usize;
        let mut trim = Vec::new();
        for (&page, entry) in map.iter() {
            let Some(protect) = query(page) else { continue };
            if entry.holds.is_empty() {
                empty += 1;
                if entry.idle && !entry.unknown && protect == PAGE_READONLY {
                    // PROT-LAZY: our own idle read-only, as recorded.
                    continue;
                }
                if protect == PAGE_READONLY && entry.base != PAGE_READONLY {
                    if set(page, entry.base) {
                        SWEPT.fetch_add(1, Relaxed);
                    }
                    bad.push(page);
                }
            } else if protect != PAGE_READONLY {
                // A hold without its protection: re-impose it.
                if set(page, PAGE_READONLY) {
                    TO_RO.fetch_add(1, Relaxed);
                }
                bad.push(page);
            }
        }
        // Empty entries are only kept for the check: bound them.
        if empty > MOST_EMPTY / STRIPES {
            for (&page, entry) in map.iter() {
                // (Idle entries stay: they name a read-only of ours.)
                if entry.holds.is_empty() && !entry.idle {
                    trim.push(page);
                }
            }
            for page in trim {
                map.remove(&page);
            }
        }
    }
    bad
}

/// Tests: forget every page and counter (the shadow group runs single-threaded;
/// each lease test starts from a clean arbiter).
#[cfg(test)]
pub(crate) fn reset_for_test() {
    for stripe_index in 0..STRIPES {
        PAGES[stripe_index].lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
    HOLD_N.store(0, Relaxed);
    TO_RO.store(0, Relaxed);
    TO_BASE.store(0, Relaxed);
    DEFERRED.store(0, Relaxed);
    BASE_RO.store(0, Relaxed);
    SWEPT.store(0, Relaxed);
    UNMAPPED.store(0, Relaxed);
    ADOPTED.store(0, Relaxed);
    FORGOT.store(0, Relaxed);
    IDLE_NOW.store(0, Relaxed);
}

/// Per-frame counters for the ARCH1 SECTION line: (holds standing, pages made
/// read-only, pages given back, deferred writers, bases that were read-only,
/// sweep restorations, unmapped pages skipped). Swapped (reset).
pub(crate) fn stats() -> (u64, u64, u64, u64, u64, u64, u64) {
    (
        HOLD_N.load(Relaxed),
        TO_RO.swap(0, Relaxed),
        TO_BASE.swap(0, Relaxed),
        DEFERRED.swap(0, Relaxed),
        BASE_RO.swap(0, Relaxed),
        SWEPT.swap(0, Relaxed),
        UNMAPPED.swap(0, Relaxed),
    )
}

/// Per-frame cost of the arbiter (swapped): lock takes, ms waited for a
/// stripe lock, ms held, VirtualQuery calls and ms, VirtualProtect calls, ms
/// and pages. Waiting vs. syscalls under the lock tells what batching won.
pub(crate) fn cost() -> String {
    let ms = |a: &AtomicU64| a.swap(0, Relaxed) as f64 / 1e6;
    let takes = LOCK_TAKES.swap(0, Relaxed);
    let wait = ms(&LOCK_WAIT_NS);
    let held = ms(&LOCK_HELD_NS);
    let qn = QUERY_N.swap(0, Relaxed);
    let qms = ms(&QUERY_NS);
    let pn = PROTECT_N.swap(0, Relaxed);
    let pms = ms(&PROTECT_NS);
    let pages = PROTECT_PAGES.swap(0, Relaxed);
    let by: Vec<u64> = QUERY_BY.iter().map(|a| a.swap(0, Relaxed)).collect();
    let known = KNOWN.swap(0, Relaxed);
    let touched = TOUCHED.swap(0, Relaxed);
    let adopted = ADOPTED.load(Relaxed);
    let failed = HOLD_FAILED.load(Relaxed);
    let lazy = lazy_counters();
    format!(
        "prot_cost[takes={takes} wait_ms={wait:.2} held_ms={held:.2} vq={qn} vq_ms={qms:.2} vq_by[hold,drop,can_write,grant,forget,other]={by:?} known={known} touched={touched} vp={pn} vp_ms={pms:.2} vp_pages={pages} adopted_total={adopted} hold_failed_total={failed}]{lazy}"
    )
}

/// The PROT-LAZY fields of `cost` (swapped), empty at level 0 so the line
/// stays today's.
fn lazy_counters() -> String {
    let level = lazy_level();
    let swap = |a: &AtomicU64| a.swap(0, Relaxed);
    let (kept, reused, repaired, woken, touched) =
        (swap(&IDLE_KEPT), swap(&IDLE_REUSED), swap(&IDLE_REPAIRED), swap(&IDLE_WOKEN), swap(&IDLE_TOUCHED));
    let (hold_skip, drop_skip) = (swap(&HOLD_VQ_SKIPPED), swap(&DROP_VQ_SKIPPED));
    let guard = [swap(&QUERY_GUARD[0]), swap(&QUERY_GUARD[1])];
    let title = swap(&TITLE_PROTECTS);
    let forgot = swap(&FORGOT);
    if level == 0 {
        return String::new();
    }
    format!(
        " prot_lazy[level={level} idle_kept={kept} idle_reused={reused} idle_repaired={repaired} idle_woken={woken} idle_touched={touched} idle_now={} hold_vq_skipped={hold_skip} drop_vq_skipped={drop_skip} vq_guard[hold,drop]={guard:?} title_protects={title} forgot={forgot}]",
        IDLE_NOW.load(Relaxed)
    )
}

/// A one-line description of the holds on `at`, for a fault log.
pub(crate) fn describe(at: usize) -> String {
    let holds = holds_on(at);
    if holds.is_empty() {
        return "no hold".to_owned();
    }
    let mut text = String::new();
    for (kind, owner) in holds {
        use std::fmt::Write;
        let _ = write!(text, " {}({owner})", kind.name());
    }
    text.trim_start().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{VirtualAlloc, MEM_COMMIT as C, MEM_RESERVE, PAGE_EXECUTE_READWRITE, PAGE_READWRITE as RW};

    fn pages(n: usize) -> usize {
        // SAFETY: a fresh mapping of our own.
        let base = unsafe { VirtualAlloc(std::ptr::null(), n * PAGE, MEM_RESERVE | C, RW) };
        assert!(!base.is_null());
        base as usize
    }

    fn protect(at: usize) -> u32 {
        query(at / PAGE).unwrap()
    }

    #[test]
    fn a_block_is_held_and_given_back_in_one_protection_call_each() {
        // PROT-OWNER-1 rule 5: 4 KiB ownership, run-sized syscalls. MUST FAIL
        // with a per-page VirtualProtect (16 calls a way; run 20261204-070715).
        // A 64 KiB-aligned block inside a larger allocation: one group.
        let raw = pages(32);
        let at = (raw + GROUP * PAGE - 1) / (GROUP * PAGE) * (GROUP * PAGE);
        let calls = || PROTECT_N.load(Relaxed);
        let before = calls();
        let (h, _) = hold(at, GROUP * PAGE, Kind::Guard, 5);
        assert_eq!(h.len(), GROUP, "every 4 KiB page is owned");
        assert_eq!(calls() - before, 1, "one VirtualProtect to make the block read-only");
        let mid = calls();
        let (_, writable) = drop_holds(&h);
        assert!(writable);
        assert_eq!(calls() - mid, 1, "one VirtualProtect to give the block back");
        assert_eq!(protect(at + 5 * PAGE), PAGE_READWRITE);
        // A lease on one page in the middle splits the give-back into runs:
        // ownership stays exact per page.
        let (_, _) = hold(at, GROUP * PAGE, Kind::Guard, 6);
        let (l, _) = hold(at + 7 * PAGE, PAGE, Kind::Lease, 9);
        let (_, writable) = drop_at(at, GROUP * PAGE, Kind::Guard);
        assert!(!writable, "the lease still holds a page");
        assert_eq!(protect(at + 7 * PAGE), PAGE_READONLY, "the leased page stays read-only");
        assert_eq!(protect(at + 6 * PAGE), PAGE_READWRITE);
        assert_eq!(protect(at + 8 * PAGE), PAGE_READWRITE);
        drop_holds(&l);
        assert_eq!(protect(at + 7 * PAGE), PAGE_READWRITE);
        // A second hold on held pages, and a drop that leaves a hold, are
        // decided from our own records: no VirtualQuery (MUST FAIL if every
        // piece asks the system, run 20261204-072315).
        let queries = || QUERY_BY.iter().map(|q| q.load(Relaxed)).sum::<u64>();
        let (g, _) = hold(at, GROUP * PAGE, Kind::Guard, 11);
        let q0 = queries();
        let (l, _) = hold(at, GROUP * PAGE, Kind::Lease, 12);
        assert_eq!(queries() - q0, 0, "holding held pages asks nothing");
        let (_, writable) = drop_holds(&g);
        assert!(!writable);
        assert_eq!(queries() - q0, 0, "a drop that leaves a hold asks nothing");
        assert_eq!(protect(at), PAGE_READONLY);
        let (_, writable) = drop_holds(&l);
        assert!(writable, "the last drop asks and gives back");
        assert_eq!(protect(at + 3 * PAGE), PAGE_READWRITE);
    }

    /// LEASE-COST: a lease cycle on pages the arbiter has already seen asks
    /// the system nothing (the last drop and the next hold are decided from our
    /// own records); an outside change reported with `touched` makes the next
    /// look ask again and adopt what it finds. MUST FAIL if the last drop or a
    /// hold on a given-back page queries (run 20261204-081502: 24k a second).
    #[test]
    fn a_repeated_lease_on_known_pages_asks_nothing_until_touched() {
        let raw = pages(32);
        let at = (raw + GROUP * PAGE - 1) / (GROUP * PAGE) * (GROUP * PAGE);
        let queries = || QUERY_BY.iter().map(|q| q.load(Relaxed)).sum::<u64>();
        let (h, _) = hold(at, 4 * PAGE, Kind::Lease, 21);
        assert_eq!(protect(at), PAGE_READONLY);
        let q0 = queries();
        let (_, writable) = drop_holds(&h);
        assert!(writable);
        assert_eq!(queries() - q0, 0, "MUST FAIL if the last drop asks the system");
        assert_eq!(protect(at + PAGE), PAGE_READWRITE, "given back");
        let q0 = queries();
        let (h, _) = hold(at, 4 * PAGE, Kind::Lease, 22);
        assert_eq!(queries() - q0, 0, "MUST FAIL if a hold on a given-back page asks");
        assert_eq!(protect(at + 3 * PAGE), PAGE_READONLY, "read-only again with no query");
        drop_holds(&h);
        // An outside change, reported: the next hold asks and keeps what it found
        // as the base to give back.
        let mut old = 0;
        // SAFETY: our own committed pages.
        assert_ne!(unsafe { VirtualProtect(at as *const _, PAGE, PAGE_EXECUTE_READWRITE, &mut old) }, 0);
        touched(at, PAGE);
        let q1 = queries();
        let (h, _) = hold(at, PAGE, Kind::Lease, 23);
        assert!(queries() > q1, "a touched page is looked at");
        assert_eq!(protect(at), PAGE_READONLY);
        drop_holds(&h);
        assert_eq!(protect(at), PAGE_EXECUTE_READWRITE, "the outside protection is the base given back");
    }

    #[test]
    fn a_hold_makes_read_only_and_the_last_drop_gives_write_back() {
        let at = pages(2);
        let (a, old) = hold(at, PAGE, Kind::Lease, 1);
        assert_eq!(old, PAGE_READWRITE);
        assert_eq!(protect(at), PAGE_READONLY);
        let (b, _) = hold(at, PAGE, Kind::Guard, 7);
        assert_eq!(protect(at), PAGE_READONLY);
        assert_eq!(holds_on(at), vec![(Kind::Lease, 1), (Kind::Guard, 7)]);
        let (_, writable) = drop_holds(&a);
        assert!(!writable, "the guard still holds it");
        assert_eq!(protect(at), PAGE_READONLY, "the guard still holds it");
        drop_holds(&b);
        assert_eq!(protect(at), PAGE_READWRITE, "the last hold gives the base back");
        assert!(holds_on(at).is_empty());
    }

    #[test]
    fn a_deferred_writer_is_told_who_holds_the_page() {
        let at = pages(1);
        assert_eq!(can_write(at), Write::Granted);
        let (h, _) = hold(at, PAGE, Kind::Lease, 42);
        assert_eq!(can_write(at), Write::Deferred(vec![(Kind::Lease, 42)]));
        assert!(!grant_rw(at), "a hold stands: an opening is refused");
        assert_eq!(protect(at), PAGE_READONLY);
        drop_holds(&h);
        assert!(grant_rw(at));
        assert_eq!(protect(at), PAGE_READWRITE);
    }

    #[test]
    fn a_read_only_base_is_restored_read_only_and_never_inferred_writable() {
        let at = pages(1);
        let mut old = 0;
        // SAFETY: our own page, made read-only as another owner would leave it.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READONLY, &mut old) };
        let (h, old) = hold(at, PAGE, Kind::Lease, 3);
        assert_eq!(old, PAGE_READONLY, "the base is the protection BEFORE the hold");
        let (_, writable) = drop_holds(&h);
        assert!(!writable);
        assert_eq!(protect(at), PAGE_READONLY, "MUST FAIL if the drop inferred a writable base");
    }

    #[test]
    fn another_owners_change_under_a_hold_wins_over_the_base() {
        let at = pages(1);
        let mut old = 0;
        // SAFETY: our own page, read-only as another owner left it.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READONLY, &mut old) };
        let (h, _) = hold(at, PAGE, Kind::Lease, 4);
        // The other owner gives its page back while we hold it.
        // SAFETY: our own page.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READWRITE, &mut old) };
        // Every outside change is reported (memclass / lazy / watch hooks):
        // the arbiter trusts its records otherwise (LEASE-COST).
        touched(at, PAGE);
        let (_, writable) = drop_holds(&h);
        assert_eq!(protect(at), PAGE_READWRITE, "MUST FAIL if the last drop restored the stale read-only base");
        assert!(writable);
        assert!(self_check().iter().all(|&p| p != at / PAGE), "an adopted base is not a leftover");
        assert!(matches!(can_write(at), Write::Granted));
    }

    #[test]
    fn a_read_only_base_is_foreign_and_never_swept() {
        let at = pages(1);
        let mut old = 0;
        // SAFETY: our own page.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READONLY, &mut old) };
        let (h, _) = hold(at, PAGE, Kind::Guard, 5);
        drop_holds(&h);
        assert!(matches!(can_write(at), Write::Foreign), "MUST FAIL if a read-only base were granted as ours");
        assert!(!self_check().contains(&(at / PAGE)), "MUST FAIL if the sweep flagged the owner's read-only");
        assert!(!grant_rw(at));
        assert_eq!(protect(at), PAGE_READONLY);
    }

    #[test]
    fn a_hold_at_a_reused_address_is_read_only_after_the_old_mapping_is_forgotten() {
        let at = pages(1);
        let (_stale, _) = hold(at, PAGE, Kind::Guard, 11);
        // The mapping is told remapped while the hold stands: the page is
        // given back, never left read-only with nobody holding it.
        forget(at, PAGE);
        assert_eq!(protect(at), PAGE_READWRITE, "MUST FAIL if forget left our read-only behind");
        assert!(holds_on(at).is_empty());
        let mut old = 0;
        // SAFETY: our own page, as the new mapping's writable page.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READWRITE, &mut old) };
        let (h, _) = hold(at, PAGE, Kind::Guard, 11);
        assert_eq!(protect(at), PAGE_READONLY, "MUST FAIL if a stale hold made the new hold skip read-only");
        drop_holds(&h);
        assert_eq!(protect(at), PAGE_READWRITE, "the new mapping's base, not the old one's");
        // Without forget, another owner's change TOLD to the arbiter
        // (`touched`) makes the next hold look again and enforce read-only.
        let (_a, _) = hold(at, PAGE, Kind::Guard, 12);
        // SAFETY: our own page.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READWRITE, &mut old) };
        touched(at, PAGE);
        let (b, _) = hold(at, PAGE, Kind::Guard, 13);
        assert_eq!(protect(at), PAGE_READONLY, "MUST FAIL if a hold after a told change trusted the old state");
        drop_holds(&b);
    }

    #[test]
    fn a_faults_last_look_settles_leased_writable_or_other_in_one_look() {
        let at = pages(1);
        let (h, _) = hold(at, PAGE, Kind::Lease, 31);
        assert_eq!(settle(at + 8), Settle::Leased, "MUST FAIL if a leased store could be given up");
        drop_holds(&h);
        assert_eq!(settle(at + 8), Settle::Writable, "a released page: the fault is stale, retried");
        let (g, _) = hold(at, PAGE, Kind::Guard, 32);
        assert_eq!(settle(at), Settle::Other, "a guard's page is the watch's own business");
        drop_holds(&g);
        let mut old = 0;
        // SAFETY: our own page, read-only as another owner would leave it.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READONLY, &mut old) };
        assert_eq!(settle(at), Settle::Other, "foreign read-only, no hold: not settled here");
    }

    #[test]
    fn a_four_kib_view_is_held_on_its_own_page() {
        let at = pages(2) + PAGE;
        let (h, _) = hold(at, 4096, Kind::Lease, 9);
        assert_eq!(protect(at), PAGE_READONLY);
        assert!(!holds_on(at - PAGE).iter().any(|(k, _)| *k == Kind::Lease), "the page before is untouched");
        assert!(lease_holds(at));
        drop_holds(&h);
        assert_eq!(protect(at), PAGE_READWRITE);
    }

    #[test]
    fn an_unmapped_page_gets_no_hold() {
        let missing = 0x1000_0000usize;
        let (holds, _) = hold(missing, PAGE, Kind::Lease, 1);
        assert!(holds.is_empty());
        assert_eq!(can_write(missing), Write::NotMapped);
    }

    #[test]
    fn self_check_restores_a_page_left_read_only_with_no_hold() {
        let at = pages(1);
        let (h, _) = hold(at, PAGE, Kind::Lease, 5);
        drop_holds(&h);
        let mut old = 0;
        // SAFETY: our own page, left read-only behind the arbiter's back.
        unsafe { VirtualProtect(at as *const _, PAGE, PAGE_READONLY, &mut old) };
        let bad = self_check();
        assert!(bad.contains(&(at / PAGE)));
        assert_eq!(protect(at), PAGE_READWRITE, "the sweep gives the page back");
    }

    /// A mapped view's page (the section views the lease and the watch guard
    /// are `MEM_MAPPED`; lazy windows are private memory).
    fn mapped_page() -> usize {
        use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
        use windows_sys::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_WRITE, MapViewOfFile, SEC_COMMIT};
        // SAFETY: a pagefile section of our own, one page, mapped writable.
        unsafe {
            let h = CreateFileMappingW(INVALID_HANDLE_VALUE, std::ptr::null(), RW | SEC_COMMIT, 0, PAGE as u32, std::ptr::null());
            assert!(!h.is_null());
            let v = MapViewOfFile(h, FILE_MAP_WRITE, 0, 0, PAGE);
            assert!(!v.Value.is_null());
            v.Value as usize
        }
    }

    /// LAST LOOK (crashes 20261204-104642/-105414): a page of ours with no hold
    /// left read-only is given back by the fault's last look instead of the
    /// store being given up; a page we never held, a leased one, one an outside
    /// owner changed (`touched`) and private memory are not. MUST FAIL if the
    /// leftover were answered `Foreign` (the access violation) or a foreign
    /// page repaired.
    #[test]
    fn the_last_look_repairs_only_our_own_leftover_read_only() {
        let mut old = 0;
        // Ours: held and dropped, then read-only behind our back.
        let ours = mapped_page();
        let (h, _) = hold(ours, PAGE, Kind::Lease, 41);
        drop_holds(&h);
        // SAFETY: our own page.
        unsafe { VirtualProtect(ours as *const _, PAGE, PAGE_READONLY, &mut old) };
        let before = leftovers();
        assert_eq!(last_look(ours + 8), LastLook::Repaired, "MUST FAIL if our leftover were given up");
        assert_eq!(protect(ours), PAGE_READWRITE);
        assert_eq!(leftovers(), before + 1, "counted");
        assert_eq!(last_look(ours), LastLook::Writable);
        // Never held: foreign, left as it is.
        let never = mapped_page();
        // SAFETY: our own page.
        unsafe { VirtualProtect(never as *const _, PAGE, PAGE_READONLY, &mut old) };
        assert_eq!(last_look(never), LastLook::Foreign, "MUST FAIL if a page we never held were repaired");
        assert_eq!(protect(never), PAGE_READONLY);
        // Leased: the lease handler waits; nothing is changed.
        let (l, _) = hold(ours, PAGE, Kind::Lease, 42);
        assert_eq!(last_look(ours), LastLook::Leased);
        assert_eq!(protect(ours), PAGE_READONLY);
        drop_holds(&l);
        // Guarded only: the write watch's to decide.
        let (g, _) = hold(ours, PAGE, Kind::Guard, 43);
        assert_eq!(last_look(ours), LastLook::Guarded);
        drop_holds(&g);
        // Changed by another owner since we looked: not trusted, not repaired.
        // SAFETY: our own page.
        unsafe { VirtualProtect(ours as *const _, PAGE, PAGE_READONLY, &mut old) };
        touched(ours, PAGE);
        assert_eq!(last_look(ours), LastLook::Foreign, "MUST FAIL if an outside owner's read-only were repaired");
        assert_eq!(protect(ours), PAGE_READONLY);
        // Private memory (a lazy window's kind): never repaired here.
        let private = pages(1);
        let (h, _) = hold(private, PAGE, Kind::Lease, 44);
        drop_holds(&h);
        // SAFETY: our own page.
        unsafe { VirtualProtect(private as *const _, PAGE, PAGE_READONLY, &mut old) };
        assert_eq!(last_look(private), LastLook::Foreign);
        assert_eq!(protect(private), PAGE_READONLY);
    }

    // ---- PROT-LAZY (VICTORY_PROT_LAZY) ----------------------------------

    /// PROT-LAZY tests share the idle counters: one at a time.
    static LAZY_TESTS: Mutex<()> = Mutex::new(());

    fn lazy(level: u8) -> std::sync::MutexGuard<'static, ()> {
        let g = LAZY_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        TEST_LEVEL.with(|c| c.set(Some(level)));
        g
    }

    /// This thread's (VirtualQuery, VirtualProtect) calls so far.
    fn syscalls() -> (u64, u64) {
        (MY_VQ.with(|c| c.get()), MY_VP.with(|c| c.get()))
    }

    fn n(a: &AtomicU64) -> u64 {
        a.load(Relaxed)
    }

    /// A 64 KiB-aligned run of 16 pages (one lock group) of private memory.
    fn group() -> usize {
        let raw = pages(32);
        (raw + GROUP * PAGE - 1) / (GROUP * PAGE) * (GROUP * PAGE)
    }

    fn is_idle(at: usize) -> bool {
        let page = at / PAGE;
        stripe(page).get(&page).is_some_and(|e| e.idle)
    }

    /// Stage B, the prize: a lease's last drop leaves the pages read-only and
    /// idle with no syscall, and the next lease takes them with no syscall at
    /// all (no VirtualQuery, no VirtualProtect). Positive controls of
    /// idle_kept, idle_reused, drop_vq_skipped and hold_vq_skipped.
    /// MUST FAIL (M1) if a hold re-protects an idle page.
    #[test]
    fn a_re_lease_of_an_idle_page_makes_no_protection_syscall() {
        let _l = lazy(2);
        let at = group();
        let (h, _) = hold(at, GROUP * PAGE, Kind::Lease, 7001);
        assert_eq!(protect(at + 3 * PAGE), PAGE_READONLY);
        let (kept, drop_skip) = (n(&IDLE_KEPT), n(&DROP_VQ_SKIPPED));
        let s0 = syscalls();
        let (_, writable) = drop_holds(&h);
        assert_eq!(syscalls(), s0, "the last drop of a lease makes no syscall (stage B)");
        assert!(!writable, "idle pages are read-only");
        assert_eq!(n(&IDLE_KEPT) - kept, GROUP as u64, "idle_kept fires per page");
        assert!(n(&DROP_VQ_SKIPPED) > drop_skip, "drop_vq_skipped fires");
        assert!(is_idle(at) && is_idle(at + 15 * PAGE));
        assert_eq!(protect(at), PAGE_READONLY, "left read-only");
        let (reused, hold_skip) = (n(&IDLE_REUSED), n(&HOLD_VQ_SKIPPED));
        let s0 = syscalls();
        let (h, _) = hold(at, GROUP * PAGE, Kind::Lease, 7002);
        assert_eq!(syscalls(), s0, "MUST FAIL (M1): a re-lease of an idle page asks and protects nothing");
        assert_eq!(h.len(), GROUP);
        assert_eq!(n(&IDLE_REUSED) - reused, GROUP as u64, "idle_reused fires per page");
        assert!(n(&HOLD_VQ_SKIPPED) > hold_skip, "hold_vq_skipped fires");
        assert!(!is_idle(at), "held, not idle");
        assert_eq!(holds_on(at), vec![(Kind::Lease, 7002)]);
        assert_eq!(protect(at + 9 * PAGE), PAGE_READONLY);
        drop_holds(&h);
        forget(at, GROUP * PAGE);
    }

    /// Level 0 stays today's: the last drop gives the base back (one
    /// VirtualProtect) and nothing is left idle.
    #[test]
    fn level_zero_gives_back_at_the_last_drop_as_today() {
        let _l = lazy(0);
        let at = group();
        let (h, _) = hold(at, GROUP * PAGE, Kind::Lease, 7101);
        let (_, vp0) = syscalls();
        let (_, writable) = drop_holds(&h);
        assert!(writable);
        assert_eq!(syscalls().1 - vp0, 1, "one give-back call");
        assert!(!is_idle(at));
        assert_eq!(protect(at), PAGE_READWRITE);
        forget(at, GROUP * PAGE);
    }

    /// Stage A: a lease piece half held by an overlapping entry (another
    /// owner) and half given back is decided page by page from the records:
    /// no VirtualQuery, one VirtualProtect for the run not yet read-only.
    /// Today's rule (level 0) asks the system for such a piece.
    #[test]
    fn stage_a_decides_a_mixed_lease_piece_from_records() {
        for (level, asks) in [(0u8, true), (1, false)] {
            let _l = lazy(level);
            let at = group();
            // Seen once (entries with their base), then given back.
            let (h, _) = hold(at, GROUP * PAGE, Kind::Lease, 7201);
            drop_holds(&h);
            // Another entry holds the first half (a view at a 4 KiB offset).
            let (other, _) = hold(at, 8 * PAGE, Kind::Lease, 7202);
            let skip = n(&HOLD_VQ_SKIPPED);
            let (vq0, vp0) = syscalls();
            let (h, _) = hold(at, GROUP * PAGE, Kind::Lease, 7203);
            let (vq, vp) = (syscalls().0 - vq0, syscalls().1 - vp0);
            assert_eq!(h.len(), GROUP);
            if asks {
                assert!(vq > 0, "level 0 asks for a mixed piece (today's cost)");
            } else {
                assert_eq!(vq, 0, "stage A asks nothing for a mixed piece");
                assert_eq!(vp, 1, "one VirtualProtect for the given-back half");
                assert!(n(&HOLD_VQ_SKIPPED) > skip);
            }
            assert_eq!(protect(at + 12 * PAGE), PAGE_READONLY);
            drop_holds(&other);
            drop_holds(&h);
            assert_eq!(protect(at + 2 * PAGE), PAGE_READWRITE, "level {level}: given back");
            forget(at, GROUP * PAGE);
        }
    }

    /// Calls `f`, which writes title memory, with a vectored handler at the
    /// head that settles each write fault by the arbiter's last look (the
    /// write watch's last step) and rescues anything else (counted, so a test
    /// can fail instead of crashing). Returns (faults settled, rescued).
    fn with_last_look(f: impl FnOnce()) -> (u64, u64) {
        use std::sync::atomic::AtomicU64 as A;
        use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
        use windows_sys::Win32::System::Diagnostics::Debug::{
            AddVectoredExceptionHandler, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
            RemoveVectoredExceptionHandler,
        };
        static SETTLED: A = A::new(0);
        static RESCUED: A = A::new(0);
        thread_local! { static ARMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
        unsafe extern "system" fn on(info: *mut EXCEPTION_POINTERS) -> i32 {
            // SAFETY: the record being dispatched.
            let r = unsafe { &*(*info).ExceptionRecord };
            if !ARMED.with(|a| a.get()) || r.ExceptionCode != EXCEPTION_ACCESS_VIOLATION as NTSTATUS || r.ExceptionInformation[0] != 1 {
                return EXCEPTION_CONTINUE_SEARCH;
            }
            let at = r.ExceptionInformation[1];
            match last_look(at) {
                LastLook::Repaired | LastLook::Writable => {
                    SETTLED.fetch_add(1, Relaxed);
                }
                _ => {
                    RESCUED.fetch_add(1, Relaxed);
                    let mut old = 0;
                    // SAFETY: the test's own page.
                    unsafe { VirtualProtect((at / PAGE * PAGE) as *const _, PAGE, RW, &mut old) };
                }
            }
            EXCEPTION_CONTINUE_EXECUTION
        }
        let (s0, r0) = (SETTLED.load(Relaxed), RESCUED.load(Relaxed));
        // SAFETY: a handler of our own, removed below.
        let h = unsafe { AddVectoredExceptionHandler(1, Some(on)) };
        ARMED.with(|a| a.set(true));
        f();
        ARMED.with(|a| a.set(false));
        // SAFETY: the handle just added.
        unsafe { RemoveVectoredExceptionHandler(h) };
        (SETTLED.load(Relaxed) - s0, RESCUED.load(Relaxed) - r0)
    }

    /// Stage B: a title store into an idle page faults once, the fault gives
    /// the idle run back to its base under the page's lock, and the store
    /// lands; the page is writable at its base after. Positive control of
    /// idle_repaired. MUST FAIL (M2) if the last look does not repair an idle
    /// page (the store would be given up: an access violation).
    #[test]
    fn a_title_write_to_an_idle_page_faults_once_and_ends_writable_at_its_base() {
        let _l = lazy(2);
        let at = group();
        let (h, _) = hold(at, GROUP * PAGE, Kind::Lease, 7301);
        drop_holds(&h);
        assert!(is_idle(at + 5 * PAGE));
        let repaired = n(&IDLE_REPAIRED);
        let (settled, rescued) = with_last_look(|| {
            // SAFETY: our own page; read-only (idle) until the fault repairs it.
            unsafe { ((at + 5 * PAGE + 8) as *mut u64).write_volatile(0x5EED) };
            // The rest of the run went back with it: no second fault.
            unsafe { ((at + 6 * PAGE) as *mut u64).write_volatile(0x5EED) };
        });
        assert_eq!(rescued, 0, "MUST FAIL (M2): the idle page was not repaired");
        assert_eq!(settled, 1, "one fault for the whole idle run");
        assert_eq!(n(&IDLE_REPAIRED) - repaired, 1, "idle_repaired fires");
        // SAFETY: as above.
        assert_eq!(unsafe { ((at + 5 * PAGE + 8) as *const u64).read_volatile() }, 0x5EED, "the store landed");
        assert_eq!(protect(at + 5 * PAGE), PAGE_READWRITE, "writable at its base");
        assert!(!is_idle(at + 5 * PAGE));
        // The lease handler's door (`repair_idle`) does the same.
        let (h, _) = hold(at, GROUP * PAGE, Kind::Lease, 7302);
        drop_holds(&h);
        assert!(repair_idle(at + 2 * PAGE));
        assert_eq!(protect(at + 2 * PAGE), PAGE_READWRITE);
        assert!(!repair_idle(at + 2 * PAGE), "nothing idle left there");
        forget(at, GROUP * PAGE);
    }

    /// Stage A/B: another owner's change reported through `touched` is
    /// honoured on the next drop: the drop asks (no record is trusted), finds
    /// the other owner's protection, adopts it, and leaves nothing idle; the
    /// next hold makes it read-only again. MUST FAIL (M3) if a drop trusted a
    /// record marked unknown (the page would be taken for our read-only, left
    /// idle, and the next lease would skip its read-only).
    #[test]
    fn an_outside_change_told_by_touched_is_honoured_on_the_next_drop() {
        let _l = lazy(2);
        let at = group();
        let (h, _) = hold(at, PAGE, Kind::Lease, 7401);
        let mut old = 0;
        // SAFETY: our own page: another owner changes it under the hold.
        assert_ne!(unsafe { VirtualProtect(at as *const _, PAGE, PAGE_EXECUTE_READWRITE, &mut old) }, 0);
        touched(at, PAGE);
        let kept = n(&IDLE_KEPT);
        let (vq0, _) = syscalls();
        drop_holds(&h);
        assert!(syscalls().0 > vq0, "a touched page is asked about at the drop");
        assert_eq!(n(&IDLE_KEPT) - kept, 0, "MUST FAIL (M3): not idle: the page is not our read-only");
        assert!(!is_idle(at));
        assert_eq!(protect(at), PAGE_EXECUTE_READWRITE, "the other owner's protection stands");
        let (h, _) = hold(at, PAGE, Kind::Lease, 7402);
        assert_eq!(protect(at), PAGE_READONLY, "a new lease is read-only");
        drop_holds(&h);
        assert!(is_idle(at), "our own read-only now: idle");
        forget(at, PAGE);
        assert_eq!(protect(at), PAGE_EXECUTE_READWRITE, "the adopted base comes back");
    }

    /// A read-only base is never made writable: (a) a page whose own base is
    /// read-only is never idle and never repaired; (b) a read-only another
    /// owner put over an idle page and reported (`touched`) is theirs: no
    /// fault repairs it, no wake opens it, the next hold adopts it as the base
    /// and the last drop keeps it. Positive control of idle_touched. MUST
    /// FAIL (M4) if an idle page marked unknown were repaired.
    #[test]
    fn a_read_only_base_is_never_made_writable_by_stage_b() {
        let _l = lazy(2);
        let mut old = 0;
        // (a)
        let a = group();
        // SAFETY: our own page, read-only by its owner.
        unsafe { VirtualProtect(a as *const _, PAGE, PAGE_READONLY, &mut old) };
        let (h, _) = hold(a, PAGE, Kind::Lease, 7501);
        drop_holds(&h);
        assert!(!is_idle(a), "a read-only base is not our idle");
        assert!(!repair_idle(a));
        assert_eq!(last_look(a), LastLook::Foreign);
        assert_eq!(protect(a), PAGE_READONLY);
        // (b)
        let b = group();
        let (h, _) = hold(b, PAGE, Kind::Lease, 7502);
        drop_holds(&h);
        assert!(is_idle(b));
        // Another owner makes it read-only (it already is) and says so.
        // SAFETY: our own page.
        unsafe { VirtualProtect(b as *const _, PAGE, PAGE_READONLY, &mut old) };
        let t = n(&IDLE_TOUCHED);
        touched(b, PAGE);
        assert_eq!(n(&IDLE_TOUCHED) - t, 1, "idle_touched fires");
        assert!(!repair_idle(b), "MUST FAIL (M4): an outside read-only is not repaired");
        assert_eq!(last_look(b), LastLook::Foreign, "MUST FAIL (M4)");
        wake(b, PAGE);
        assert_eq!(protect(b), PAGE_READONLY, "not woken writable");
        let (h, old_first) = hold(b, PAGE, Kind::Lease, 7503);
        assert_eq!(old_first, PAGE_READONLY, "adopted: the other owner's read-only is the base");
        drop_holds(&h);
        assert!(!is_idle(b));
        assert_eq!(protect(b), PAGE_READONLY);
        assert!(matches!(can_write(b), Write::Foreign));
        forget(a, PAGE);
        forget(b, PAGE);
        assert_eq!(protect(b), PAGE_READONLY, "forget never makes a read-only base writable");
    }

    /// Unmapping (`forget`, as title_memory_unmapping / remapped / freed call
    /// it) drops the idle entry, and gives our read-only back first (a remap
    /// at the same address may keep the page). MUST FAIL (M5) if forget left
    /// an idle read-only behind.
    #[test]
    fn unmapping_drops_the_idle_entry() {
        let _l = lazy(2);
        let at = mapped_page();
        let (h, _) = hold(at, PAGE, Kind::Lease, 7601);
        drop_holds(&h);
        assert!(is_idle(at));
        let idle_before = n(&IDLE_NOW);
        forget(at, PAGE);
        assert!(!is_idle(at), "the entry is gone");
        assert!(stripe(at / PAGE).get(&(at / PAGE)).is_none());
        assert_eq!(n(&IDLE_NOW), idle_before - 1, "the gauge follows");
        assert_eq!(protect(at), PAGE_READWRITE, "MUST FAIL (M5): our idle read-only went with the entry");
    }

    /// Kernel writes fail (not fault) on a read-only page: `wake` gives idle
    /// pages back first. Positive control of idle_woken, with the kernel's
    /// write shown failing before and landing after.
    #[test]
    fn a_kernel_write_meets_no_idle_read_only_after_wake() {
        use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        let _l = lazy(2);
        let at = group();
        let (h, _) = hold(at, 2 * PAGE, Kind::Lease, 7701);
        drop_holds(&h);
        let src = [7u8; 64];
        let kernel_write = || {
            let mut done = 0usize;
            // SAFETY: the kernel copies 64 bytes of ours into our page.
            unsafe { ReadProcessMemory(GetCurrentProcess(), src.as_ptr().cast(), at as *mut _, 64, &mut done) != 0 }
        };
        assert!(!kernel_write(), "the kernel's write fails on the idle read-only");
        let woken = n(&IDLE_WOKEN);
        wake(at, 64);
        assert_eq!(n(&IDLE_WOKEN) - woken, 1, "idle_woken fires for the page written");
        assert!(kernel_write(), "and lands after wake");
        assert_eq!(protect(at), PAGE_READWRITE);
        assert!(is_idle(at + PAGE), "a page the write does not reach stays idle");
        forget(at, 2 * PAGE);
    }

    /// The title's VirtualProtect, through the arbiter: an idle page goes back
    /// to its base first (the title's `old` is the page's real protection, not
    /// our leftover), the change is made, and the records are unknown, so the
    /// next hold asks and adopts. Positive control of title_protects.
    #[test]
    fn the_titles_virtual_protect_is_told_to_the_arbiter() {
        let _l = lazy(2);
        TITLE_PROTECT_REAL.store(VirtualProtect as *const () as usize, Relaxed);
        let at = group();
        let (h, _) = hold(at, PAGE, Kind::Lease, 7801);
        drop_holds(&h);
        assert!(is_idle(at));
        let calls = n(&TITLE_PROTECTS);
        let mut old = 0u32;
        // SAFETY: the wrapper over the system's call, on our own page.
        let ok = unsafe { title_virtual_protect(at as *const _, PAGE, PAGE_EXECUTE_READWRITE, &mut old) };
        assert_ne!(ok, 0);
        assert_eq!(n(&TITLE_PROTECTS) - calls, 1, "title_protects fires");
        assert_eq!(old, PAGE_READWRITE, "the title sees the base, not our idle read-only");
        assert!(!is_idle(at));
        assert_eq!(protect(at), PAGE_EXECUTE_READWRITE);
        let (h, old_first) = hold(at, PAGE, Kind::Lease, 7802);
        assert_eq!(old_first, PAGE_EXECUTE_READWRITE, "asked again: the title's protection is the base");
        drop_holds(&h);
        forget(at, PAGE);
        assert_eq!(protect(at), PAGE_EXECUTE_READWRITE);
    }
}
