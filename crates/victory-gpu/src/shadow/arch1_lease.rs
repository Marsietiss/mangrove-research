//! ARCH-1 B1-LEASE: a read lease over the section-backed direct reads.
//!
//! When a submission records a `CopyBufferRegion` that reads a section heap,
//! the title pages backing that range are protected read-only in EVERY title
//! view of the same physical backing (the physical-identity records in
//! `crate::inplace`, never per-view state). The lease is held until the
//! submission's fence VALUE is reached (the FIX-5 value confirmation, never a
//! wake), then each page's previous protection is restored, composed with the
//! write watch / refresh-from-writers / ARCH-2 parts (a guarded page stays
//! guarded; never blindly set RW).
//!
//! A title store into a leased page faults. The lease vectored handler runs
//! AHEAD of the write-watch handler, finds the leases holding the faulting
//! VIEW ADDRESS in its own table (never through the view registry, which may
//! have forgotten the view), waits for their fence values bounded
//! (`VICTORY_ARCH1_LEASE_MS`, default 50 ms) holding NO guards/submit/registry
//! lock, releases them and resumes the store (or chains to the guard handler
//! for a guarded page). A view of a leased page mapped while held is protected
//! too; our own writes (landings, kernel writes) wait for the lease; a watch
//! opening of a leased page is deferred to the release; any other removal of
//! the protection is found at release and breaks the lease. A wait that exceeds the
//! bound is a CORRECTNESS FAILURE: the lease is broken, counted, warned loudly,
//! and every canary sample of its submission is FAILED (never judged clean).
//!
//! Off (`VICTORY_ARCH1_LEASE` unset/0): no lease, no protection change, the
//! handler is a one-load no-op; the direct path is byte-identical to B1.

use super::arch1_section;
use crate::inplace::{self, Cover};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::Memory::{PAGE_READONLY, VirtualProtect, VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT};

const K64: u64 = 64 << 10;
const BLOCK: usize = 64 << 10;

/// `VICTORY_ARCH1_LEASE=1` (default off): hold a read lease over every
/// section-backed direct read until its fence value, so the title cannot
/// rewrite the bytes between the record and the GPU read. Needs
/// `VICTORY_ARCH1_SECTION` (the section import) on.
pub fn enabled() -> bool {
    #[cfg(test)]
    if let Some(on) = LEASE_IN_TEST.with(|c| c.get()) {
        return on;
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        arch1_section::enabled()
            && std::env::var("VICTORY_ARCH1_LEASE").is_ok_and(|v| v.trim() == "1")
    })
}

#[cfg(test)]
thread_local! {
    /// Tests: [`enabled`] for this thread, whatever the variable says.
    static LEASE_IN_TEST: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Tests: the bounded wait milliseconds, process-wide (a faulting thread reads
/// it too). 0: the real `VICTORY_ARCH1_LEASE_MS` / default.
#[cfg(test)]
static TEST_MS_VALUE: AtomicU64 = AtomicU64::new(0);

/// Tests: a process-wide fence completed value [`Target::reached`] sees, so a
/// faulting thread (not the test thread) reads it too. Armed false: the real
/// host counters. The shadow group runs single-threaded; each test resets it.
#[cfg(test)]
static TEST_FENCE_ARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(test)]
static TEST_FENCE_VALUE: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
pub(crate) fn set_test_fence(completed: Option<u64>) {
    match completed {
        Some(v) => {
            TEST_FENCE_VALUE.store(v, Relaxed);
            TEST_FENCE_ARMED.store(true, Relaxed);
        }
        None => TEST_FENCE_ARMED.store(false, Relaxed),
    }
}
victory_core::launch_var!("VICTORY_ARCH1_LEASE", "", "ARCH-1 B1 read lease: protect the title pages behind every section-backed direct read read-only in all their views until the submission's fence value, so the title cannot rewrite them between record and GPU read; a store faults and waits (bounded) for the fence; default off");

/// The bounded wait a faulting store gives the lease's fence, in milliseconds
/// (`VICTORY_ARCH1_LEASE_MS`, default 50). A wait past it breaks the lease.
fn lease_ms() -> u64 {
    #[cfg(test)]
    {
        let ms = TEST_MS_VALUE.load(Relaxed);
        if ms > 0 {
            return ms;
        }
    }
    static MS: OnceLock<u64> = OnceLock::new();
    *MS.get_or_init(|| {
        std::env::var("VICTORY_ARCH1_LEASE_MS").ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(50)
    })
}
victory_core::launch_var!("VICTORY_ARCH1_LEASE_MS", "", "ARCH-1 read lease: the bounded milliseconds a store into a leased page waits for the lease's fence value before the lease is broken and the store proceeds (default 50); a break is a correctness failure and fails the submission's canary samples");

/// The fence value a lease waits for: the prompt list's own fence, or the
/// submission number whose flight carries the deferred list.
#[derive(Clone, Copy)]
enum Target {
    Prompt(u64),
    Submission(u64),
}

impl Target {
    /// The FIX-5 value confirmation: the fence's completed value reached the
    /// target. Never a wake; a plain query, polled.
    fn reached(self) -> bool {
        let target = match self {
            Target::Prompt(v) => v,
            Target::Submission(n) => n,
        };
        #[cfg(test)]
        if TEST_FENCE_ARMED.load(Relaxed) {
            return TEST_FENCE_VALUE.load(Relaxed) >= target;
        }
        match self {
            Target::Prompt(v) => crate::host::l0_prompt_completed() >= v,
            Target::Submission(n) => crate::host::submissions().1 >= n,
        }
    }
}

/// One protected view page (64 KiB), shared by every lease covering it: the
/// leases holding it, and the protection it had before the FIRST lease
/// (restored exactly, composed with the guards, by the LAST release). Keyed by
/// the VIEW ADDRESS the lease protected: the fault handler finds the holders
/// of a faulting address here, never through the view registry (which may
/// have forgotten the view meanwhile, ARCH1-LEASE-LOOKUP hypothesis A).
struct Protected {
    addr: usize,
    len: usize,
    old: u32,
    ids: Vec<u64>,
}

struct Lease {
    target: Target,
    pages: Vec<usize>,
    /// The physical pages (section handle, 64 KiB offset) this lease covers: a
    /// view of them mapped while the lease is held is protected too
    /// ([`view_mapped`]).
    physical: Vec<(usize, u64)>,
    /// Canary samples of this submission: failed whole when the lease breaks.
    samples: u64,
    /// A view of a leased page could not be protected while held: broken at
    /// release.
    tainted: bool,
}

struct Table {
    leases: BTreeMap<u64, Lease>,
    by_physical: BTreeMap<(usize, u64), Vec<u64>>,
    /// view page address -> its reference-counted protection.
    prot: BTreeMap<usize, Protected>,
    next: u64,
    /// id -> broken, kept for the canary to read after the fence wait. Only
    /// batches with samples (canary on) record one; bounded.
    outcomes: BTreeMap<u64, bool>,
}

static LEASES: Mutex<Table> = Mutex::new(Table {
    leases: BTreeMap::new(),
    by_physical: BTreeMap::new(),
    prot: BTreeMap::new(),
    next: 1,
    outcomes: BTreeMap::new(),
});
/// Active leases: the fault handler's one-load fast path (0: nothing leased).
static ACTIVE: AtomicU64 = AtomicU64::new(0);

/// The view pages a lease holds read-only, as the write watch sees them: taken
/// ONLY under the guards' lock (a leaf: nothing is taken inside it), so the
/// watch's own opening ([`watch_opens_held`], from `crate::watch::unguard`)
/// can leave a leased page read-only without taking `LEASES` (lock order
/// LEASES -> VP -> GUARDS). The value: the watch opened it meanwhile (the
/// last release then makes it read-write).
static HELD: Mutex<BTreeMap<usize, bool>> = Mutex::new(BTreeMap::new());

fn held() -> std::sync::MutexGuard<'static, BTreeMap<usize, bool>> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

/// View pages a lease restored lately: a store that faulted on one while it
/// was held and is looked at after the release (the page writable, no longer
/// in the table) is ours and resumed, even if the view registry forgot it.
const RECENT_N: usize = 512;
static RECENT: [AtomicUsize; RECENT_N] = [const { AtomicUsize::new(0) }; RECENT_N];
static RECENT_AT: AtomicUsize = AtomicUsize::new(0);

fn note_recent(page: usize) {
    RECENT[RECENT_AT.fetch_add(1, Relaxed) % RECENT_N].store(page, Relaxed);
}

fn recent(page: usize) -> bool {
    page != 0 && RECENT.iter().any(|r| r.load(Relaxed) == page)
}

static LEASE_STALLS: AtomicU64 = AtomicU64::new(0);
static LEASE_US: AtomicU64 = AtomicU64::new(0);
static BROKEN_LEASES: AtomicU64 = AtomicU64::new(0);
static CANARY_JUDGED: AtomicU64 = AtomicU64::new(0);
static CANARY_JUDGED_DIVERGE: AtomicU64 = AtomicU64::new(0);
static CANARY_FAILED: AtomicU64 = AtomicU64::new(0);
/// Read-only section pages no lease and no write-watch guard claimed, resumed
/// by the safety net. A correct build keeps this 0.
static ORPHAN_PROTECTIONS: AtomicU64 = AtomicU64::new(0);
/// Leases whose protection someone else removed while held (a page found
/// writable at release that no fault of ours released): broken, their samples
/// FAILED. Positive control: `a_protection_removed_under_the_lease_breaks_it`.
static BYPASSED: AtomicU64 = AtomicU64::new(0);
/// Title views of a leased physical page mapped while the lease was held, and
/// protected then ([`view_mapped`]).
static VIEWS_ADDED: AtomicU64 = AtomicU64::new(0);
/// Host writes (landings, kernel writes) that waited for a lease
/// ([`host_write`]).
static HOST_WAITS: AtomicU64 = AtomicU64::new(0);
/// Watch openings of a leased page left read-only until the release
/// ([`watch_opens_held`]).
static WATCH_HELD: AtomicU64 = AtomicU64::new(0);

fn table() -> std::sync::MutexGuard<'static, Table> {
    LEASES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Protect `[offset, offset + len)` of `section` read-only in every title view
/// of its physical pages, held until `target`. `samples`: the canary samples of
/// this submission (failed whole if the lease breaks). Returns the lease id (0
/// when the lease is off). A protection failure breaks the lease at once.
pub(crate) fn acquire(handle: usize, offset: u64, len: u64, target_prompt: Option<u64>, samples: u64) -> u64 {
    acquire_staged(handle, offset, len, target_prompt, samples, &mut [])
}

/// [`acquire`], THEN (with the lease held) stage every judged canary sample of
/// the submission from the section's own bytes: `(offset, len, sample)`, only
/// the `Some` ones. The layout's earlier copy (the mirror at layout time) is
/// replaced, so the reference and the GPU read see the same lease interval: a
/// title store between them must fault into the lease (ARCH1-LEASE-LOOKUP
/// hypothesis B(iii)). A sample that cannot be read is dropped and FAILED.
pub(crate) fn acquire_staged(
    handle: usize,
    offset: u64,
    len: u64,
    target_prompt: Option<u64>,
    samples: u64,
    stage: &mut [(u64, u64, &mut Option<Vec<u8>>)],
) -> u64 {
    if !enabled() || len == 0 {
        return 0;
    }
    let target = match target_prompt {
        Some(v) => Target::Prompt(v),
        None => Target::Submission(crate::host::submissions().0),
    };
    acquire_staged_inner(handle, offset, len, target, samples, stage)
}

/// Tests: acquire a lease with an explicit fence target value (a Submission
/// target whose completion the test controls through `TEST_COMPLETED`).
#[cfg(test)]
pub(crate) fn acquire_test(handle: usize, offset: u64, len: u64, target_value: u64, samples: u64) -> u64 {
    acquire_inner(handle, offset, len, Target::Submission(target_value), samples)
}

/// Tests: [`acquire_staged`] with an explicit fence target value.
#[cfg(test)]
pub(crate) fn acquire_staged_test(
    handle: usize,
    offset: u64,
    len: u64,
    target_value: u64,
    samples: u64,
    stage: &mut [(u64, u64, &mut Option<Vec<u8>>)],
) -> u64 {
    acquire_staged_inner(handle, offset, len, Target::Submission(target_value), samples, stage)
}

fn acquire_staged_inner(
    handle: usize,
    offset: u64,
    len: u64,
    target: Target,
    samples: u64,
    stage: &mut [(u64, u64, &mut Option<Vec<u8>>)],
) -> u64 {
    let id = acquire_inner(handle, offset, len, target, samples);
    // Only now, the lease held: the judged reference.
    for (at, n, sample) in stage.iter_mut() {
        if sample.is_none() {
            continue;
        }
        **sample = stage_bytes(handle, *at, *n);
        if sample.is_none() {
            count_failed(1);
        }
    }
    id
}

/// The section's bytes `[offset, offset + len)`, read through our own whole
/// view of it (the physical bytes the GPU reads). `None`: no such view.
pub(crate) fn stage_bytes(handle: usize, offset: u64, len: u64) -> Option<Vec<u8>> {
    let (base, bytes) = inplace::section_whole(handle)?;
    if offset.checked_add(len)? > bytes {
        return None;
    }
    // SAFETY: our whole view of the section, kept until the section goes; the
    // range lies inside it.
    Some(unsafe { std::slice::from_raw_parts((base + offset as usize) as *const u8, len as usize) }.to_vec())
}

fn acquire_inner(handle: usize, offset: u64, len: u64, target: Target, samples: u64) -> u64 {
    let from = offset & !(K64 - 1);
    let to = (offset + len).next_multiple_of(K64);
    // Gather the physical pages and EVERY title view address of them first (the
    // identity's read lock, dropped here): the protection change below then
    // never nests the guards' lock inside the identity's lock.
    let mut physical: Vec<(usize, u64)> = Vec::new();
    let mut view_addrs: Vec<usize> = Vec::new();
    let mut missing = false;
    let mut at = from;
    while at < to {
        let views = inplace::section_page_views(handle, at);
        if views.is_empty() {
            // A physical page with no title view in the identity: the lease
            // cannot cover it (unmapped view / not found).
            missing = true;
            break;
        }
        physical.push((handle, at));
        view_addrs.extend(views);
        at += K64;
    }
    // Lock order: LEASES -> VP stripes -> GUARDS -> HELD (the restore drops
    // LEASES before taking the guard lock; no path takes them in the opposite
    // order).
    let mut t = table();
    let id = t.next;
    t.next += 1;
    if missing {
        BROKEN_LEASES.fetch_add(1, Relaxed);
        tracing::error!(handle, offset, len, "ARCH1 LEASE broken at acquire: a physical page has no title view in the identity");
        record_outcome(&mut t, id, true, samples);
        return id;
    }
    // Reference-counted: the first lease on a view page saves its real previous
    // protection and sets it read-only; later leases only join its holders.
    let mut pages: Vec<usize> = Vec::new();
    let mut failure = false;
    {
        let Table { prot, .. } = &mut *t;
        crate::watch::lease_under_guard_lock(|| {
            let mut held = held();
            for addr in view_addrs {
                if let Some(p) = prot.get_mut(&addr) {
                    if !p.ids.contains(&id) {
                        p.ids.push(id);
                        pages.push(addr);
                    }
                    continue;
                }
                let mut old = 0u32;
                // SAFETY: a title view of a committed section page; only its
                // protection changes, under the guard lock.
                let done = unsafe { VirtualProtect(addr as *const _, K64 as usize, PAGE_READONLY, &mut old) } != 0;
                if !done {
                    failure = true;
                    break;
                }
                prot.insert(addr, Protected { addr, len: K64 as usize, old, ids: vec![id] });
                held.insert(addr, false);
                pages.push(addr);
            }
        });
    }
    if failure {
        // Give back what this lease took, break it, fail its samples.
        drop_pages(&mut t, id, &pages);
        BROKEN_LEASES.fetch_add(1, Relaxed);
        tracing::error!(handle, offset, len, "ARCH1 LEASE broken at acquire: a page could not be protected in every view");
        record_outcome(&mut t, id, true, samples);
        return id;
    }
    for &key in &physical {
        t.by_physical.entry(key).or_default().push(id);
    }
    t.leases.insert(id, Lease { target, pages, physical, samples, tainted: false });
    ACTIVE.fetch_add(1, Relaxed);
    id
}

/// Drop lease `id` from each page; the pages no lease holds any more are
/// restored (the last release), composed with the guards: a page the write
/// watch guards stays read-only; a page opened (RW) meanwhile, or that the
/// watch opened while it was held ([`watch_opens_held`]), is made / left RW;
/// otherwise the saved previous protection is restored exactly. Called under
/// the registry lock so a new lease never saves a not-yet-restored page.
fn drop_pages(t: &mut Table, id: u64, pages: &[usize]) {
    let mut last: Vec<Protected> = Vec::new();
    for addr in pages {
        let Some(p) = t.prot.get_mut(addr) else { continue };
        p.ids.retain(|&i| i != id);
        if p.ids.is_empty()
            && let Some(p) = t.prot.remove(addr)
        {
            last.push(p);
        }
    }
    if last.is_empty() {
        return;
    }
    crate::watch::lease_under_guard_lock(|| {
        let mut held = held();
        for p in &last {
            let opened = held.remove(&p.addr).unwrap_or(false);
            let block = p.addr / BLOCK;
            let target = if crate::watch::lease_block_guarded(block) {
                PAGE_READONLY
            } else if opened || current_rw(p.addr) {
                windows_sys::Win32::System::Memory::PAGE_READWRITE
            } else {
                p.old
            };
            let mut old = 0u32;
            // SAFETY: the same view page the lease protected; restore under the
            // guard lock so no guard change races it.
            unsafe { VirtualProtect(p.addr as *const _, p.len, target, &mut old) };
            note_recent(p.addr);
        }
    });
}

/// Whether the page at `addr` is committed read-write now (someone opened it
/// during the lease). A plain query.
fn current_rw(addr: usize) -> bool {
    // SAFETY: plain data filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer of the right size.
    let n = unsafe { VirtualQuery(addr as *const _, &mut info, size_of_val(&info)) };
    n != 0 && info.State == MEM_COMMIT
        && info.Protect == windows_sys::Win32::System::Memory::PAGE_READWRITE
}

/// Whether any of `pages` (view pages a lease still holds read-only) is
/// writable now: someone removed the lease's protection without a fault of
/// ours releasing it (B(ii): an opening of ours, a protection change). One
/// query per region of equal protection.
fn opened_under(pages: &[usize]) -> bool {
    let mut sorted = pages.to_vec();
    sorted.sort_unstable();
    let mut skip_to = 0usize;
    for addr in sorted {
        if addr < skip_to {
            continue;
        }
        // SAFETY: plain data filled by the query.
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a valid out pointer of the right size.
        let n = unsafe { VirtualQuery(addr as *const _, &mut info, size_of_val(&info)) };
        if n == 0 {
            continue;
        }
        if info.State == MEM_COMMIT && writable_protect(info.Protect) {
            return true;
        }
        skip_to = (info.BaseAddress as usize).saturating_add(info.RegionSize);
    }
    false
}

fn writable_protect(protect: u32) -> bool {
    use windows_sys::Win32::System::Memory::{
        PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_READWRITE, PAGE_WRITECOPY,
    };
    protect & PAGE_GUARD == 0
        && protect & (PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY) != 0
}

fn record_outcome(t: &mut Table, id: u64, broken: bool, samples: u64) {
    if samples == 0 {
        return;
    }
    if t.outcomes.len() > 1024 {
        let oldest = t.outcomes.keys().next().copied();
        if let Some(k) = oldest {
            t.outcomes.remove(&k);
        }
    }
    t.outcomes.insert(id, broken);
}

/// Release a lease: restore its pages, drop its physical keys. `broken`: the
/// fence was not reached in the bound (a correctness failure) or acquire failed.
/// A lease whose protection someone removed while held (a page writable now)
/// or that could not protect a view mapped while held is broken too.
fn release(id: u64, broken: bool) {
    let (lease, bypassed) = {
        let mut t = table();
        let Some(lease) = t.leases.remove(&id) else { return };
        for key in &lease.physical {
            if let Some(ids) = t.by_physical.get_mut(key) {
                ids.retain(|&i| i != id);
                if ids.is_empty() {
                    t.by_physical.remove(key);
                }
            }
        }
        ACTIVE.fetch_sub(1, Relaxed);
        let bypassed = !broken && (lease.tainted || opened_under(&lease.pages));
        record_outcome(&mut t, id, broken || bypassed, lease.samples);
        drop_pages(&mut t, id, &lease.pages);
        (lease, bypassed)
    };
    if broken {
        BROKEN_LEASES.fetch_add(1, Relaxed);
        tracing::error!(id, samples = lease.samples, "ARCH1 LEASE BROKEN: fence value not reached in the bound; the store proceeded before the GPU read; every canary sample of this submission is FAILED");
    } else if bypassed {
        BROKEN_LEASES.fetch_add(1, Relaxed);
        BYPASSED.fetch_add(1, Relaxed);
        tracing::error!(id, samples = lease.samples, tainted = lease.tainted, "ARCH1 LEASE BYPASSED: a leased view page was writable before the release (its protection removed by someone else, or a view mapped under the lease could not be protected); every canary sample of this submission is FAILED");
    }
}

/// The canary counts its submission's samples FAILED when a lease broke (never
/// judged clean). Called once per batch with the number of sampled runs.
pub(crate) fn count_failed(n: u64) {
    CANARY_FAILED.fetch_add(n, Relaxed);
}

/// Let a lease go without a break (its fence value is reached, or its prompt
/// list fell back to the deferred path). A no-op on an already-released lease,
/// so a broken outcome recorded during a wait is kept.
pub(crate) fn abandon(id: u64) {
    release(id, false);
}

/// Release every lease whose fence value is reached. Called per frame
/// (`arch1_section::say`) so protections do not linger; the fault handler also
/// releases on a reached fence, so a lingering lease never inflates a stall.
pub(crate) fn reap() {
    if !enabled() {
        return;
    }
    // Snapshot the targets under the registry lock, then query the fences with
    // NO lock held: `prompt_send` holds the PROMPT lock across `acquire`
    // (PROMPT -> LEASES), so reached() (which may take PROMPT) must never run
    // under LEASES (LEASES -> PROMPT would cycle).
    let candidates: Vec<(u64, Target)> = {
        let t = table();
        t.leases.iter().map(|(&id, l)| (id, l.target)).collect()
    };
    for (id, target) in candidates {
        if target.reached() {
            release(id, false);
        }
    }
}

/// The canary reads whether a lease broke (its samples are then FAILED, counted
/// at the break). `None`: no outcome recorded (no samples / already taken).
pub(crate) fn take_outcome(id: u64) -> Option<bool> {
    if id == 0 {
        return None;
    }
    table().outcomes.remove(&id)
}

/// The runtime mapped `[at, at + len)` as a view of `section` from `offset`
/// (`inplace::title_memory_view`, after the OS mapping): (1) a lease entry
/// left at these addresses by the mapping that was there before is stale (the
/// address shows a fresh mapping now) and is forgotten, never restored over
/// the new one; (2) a page of the new view whose physical page a lease holds
/// is protected read-only too, joined to those leases (hypothesis B(i): a view
/// mapped while the lease is held was writable). A page that cannot be
/// protected taints its leases (broken at release).
pub(crate) fn view_mapped(at: usize, len: usize, section: usize, offset: u64) {
    // No lease held: no entry anywhere (the last release removes them all).
    if len == 0 || ACTIVE.load(Relaxed) == 0 {
        return;
    }
    let mut t = table();
    if t.prot.is_empty() && t.by_physical.is_empty() {
        return;
    }
    let end = at.saturating_add(len);
    let stale: Vec<usize> = t.prot.range(at..end).map(|(&a, _)| a).collect();
    let mut add: Vec<(usize, Vec<u64>)> = Vec::new();
    for k in 0..len.div_ceil(K64 as usize) {
        if let Some(ids) = t.by_physical.get(&(section, offset + (k as u64) * K64))
            && !ids.is_empty()
        {
            add.push((at + k * K64 as usize, ids.clone()));
        }
    }
    if stale.is_empty() && add.is_empty() {
        return;
    }
    for a in &stale {
        if let Some(p) = t.prot.remove(a) {
            for id in p.ids {
                if let Some(l) = t.leases.get_mut(&id) {
                    l.pages.retain(|x| x != a);
                }
            }
        }
    }
    let mut tainted: Vec<u64> = Vec::new();
    let mut added = 0u64;
    {
        let Table { prot, leases, .. } = &mut *t;
        crate::watch::lease_under_guard_lock(|| {
            let mut held = held();
            for a in &stale {
                held.remove(a);
                note_recent(*a);
            }
            for (addr, ids) in add {
                let mut old = 0u32;
                // SAFETY: a title view of a section page, mapped just now; only
                // its protection changes, under the guard lock.
                let done = unsafe { VirtualProtect(addr as *const _, K64 as usize, PAGE_READONLY, &mut old) } != 0;
                if !done {
                    tainted.extend(ids);
                    continue;
                }
                for id in &ids {
                    if let Some(l) = leases.get_mut(id) {
                        l.pages.push(addr);
                    }
                }
                prot.insert(addr, Protected { addr, len: K64 as usize, old, ids });
                held.insert(addr, false);
                added += 1;
            }
        });
    }
    for id in tainted {
        if let Some(l) = t.leases.get_mut(&id) {
            l.tainted = true;
        }
    }
    VIEWS_ADDED.fetch_add(added, Relaxed);
}

/// The write watch is about to open (set read-write) the 64 KiB page at
/// `page` (`crate::watch::unguard`, under the guards' lock). True: a lease
/// holds it, so it stays read-only until the last release, which then makes it
/// read-write (the watch's wish). Lock-free of `LEASES` (a leaf lock).
pub(crate) fn watch_opens_held(page: usize) -> bool {
    if ACTIVE.load(Relaxed) == 0 {
        return false;
    }
    let mut held = held();
    match held.get_mut(&page) {
        Some(opened) => {
            *opened = true;
            WATCH_HELD.fetch_add(1, Relaxed);
            true
        }
        None => false,
    }
}

/// Our own write into title memory `[at, at + len)` is about to happen (a
/// landing through our whole view, which no protection stops; a kernel write):
/// wait for every lease holding a page of it (bounded, as a faulting store),
/// so the GPU read sees the leased bytes (hypothesis B(ii)). A wait past the
/// bound breaks the lease (counted, samples FAILED).
pub(crate) fn host_write(at: usize, len: usize) {
    if len == 0 || ACTIVE.load(Relaxed) == 0 {
        return;
    }
    let from = at & !(K64 as usize - 1);
    let to = at.saturating_add(len);
    let pages: Vec<usize> = table().prot.range(from..to).map(|(&a, _)| a).collect();
    if pages.is_empty() {
        return;
    }
    HOST_WAITS.fetch_add(1, Relaxed);
    for page in pages {
        fault(page);
    }
}

/// A store faulted at `at`. If leases hold its view page (several in-flight
/// submissions may), wait for EVERY lease's fence value (bounded, NO lock held
/// across the wait), release them all (the last release restores the page),
/// and return true. The holders are looked up by the faulting VIEW ADDRESS in
/// the lease's own table, never through the view registry. Reached fences
/// release at once (no stall counted). A lease whose fence is still pending at
/// the bound is broken. Returns false when nothing is leased there (the common
/// case: one load).
fn fault(at: usize) -> bool {
    if ACTIVE.load(Relaxed) == 0 {
        return false;
    }
    let page = at & !(K64 as usize - 1);
    let held: Vec<(u64, Target)> = {
        let t = table();
        let Some(p) = t.prot.get(&page) else { return false };
        p.ids.iter().filter_map(|id| t.leases.get(id).map(|l| (*id, l.target))).collect()
    };
    if held.is_empty() {
        return false;
    }
    // No lock held from here across the wait.
    if held.iter().all(|(_, tg)| tg.reached()) {
        for (id, _) in held {
            release(id, false);
        }
        return true;
    }
    let began = Instant::now();
    let until = began + Duration::from_millis(lease_ms());
    LEASE_STALLS.fetch_add(1, Relaxed);
    loop {
        if held.iter().all(|(_, tg)| tg.reached()) || Instant::now() >= until {
            break;
        }
        std::thread::sleep(Duration::from_micros(200));
    }
    LEASE_US.fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    for (id, tg) in held {
        release(id, !tg.reached());
    }
    true
}

/// Whether the page at `addr` is committed, writable and not guarded now.
fn writable_now(addr: usize) -> bool {
    // SAFETY: plain data filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer of the right size.
    let n = unsafe { VirtualQuery(addr as *const _, &mut info, size_of_val(&info)) };
    n != 0 && info.State == MEM_COMMIT && writable_protect(info.Protect)
}

/// Whether a lease holds the view page at `page` now.
fn leased(page: usize) -> bool {
    ACTIVE.load(Relaxed) != 0 && table().prot.contains_key(&page)
}

/// A write fault at `at`: release the leases holding its view page (waiting
/// bounded), then report whether the store can simply retry. Ours: a page a
/// lease holds (found by ADDRESS), one a lease released lately (the store
/// raced the release; the registry may have forgotten the view), or a section
/// view (the orphan net). True when the page is now writable and the write
/// watch does not guard it (section title pages are usually not write-watched,
/// so no later handler would resume the store). False leaves a guarded page to
/// the write watch and foreign pages to the other handlers. Lock-free here;
/// `fault` takes none across its wait.
fn resolve(at: usize) -> bool {
    let page = at & !(K64 as usize - 1);
    let block = at / BLOCK;
    if !leased(page) {
        // The write watch's guard: its handler owns the fault.
        if crate::watch::lease_block_guarded(block) {
            return false;
        }
        if !recent(page) && !matches!(inplace::cover(at, 1), Cover::Run(..)) {
            return false;
        }
    }
    for _ in 0..64 {
        fault(at);
        if writable_now(at) {
            return !crate::watch::lease_block_guarded(block);
        }
        // A lease taken since still holds the page: wait on it (fault finds it
        // by address). Otherwise it is guarded (the write watch's) or orphaned.
        if leased(page) {
            continue;
        }
        if crate::watch::lease_block_guarded(block) || !is_readonly_commit(at) {
            return false;
        }
        orphan_restore(page);
        return true;
    }
    false
}

/// Whether the page at `addr` is committed and plain PAGE_READONLY.
fn is_readonly_commit(addr: usize) -> bool {
    // SAFETY: plain data filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer of the right size.
    let n = unsafe { VirtualQuery(addr as *const _, &mut info, size_of_val(&info)) };
    n != 0 && info.State == MEM_COMMIT && info.Protect == PAGE_READONLY
}

/// Safety net: a read-only section page no lease and no guard claims. Counted,
/// loud, counted as broken; set back read-write so the title never dies of it.
fn orphan_restore(base: usize) {
    ORPHAN_PROTECTIONS.fetch_add(1, Relaxed);
    BROKEN_LEASES.fetch_add(1, Relaxed);
    tracing::error!(base, "ARCH1 LEASE ORPHAN protection: a section page was read-only with no lease and no write-watch guard; restored read-write (a bug in the lease bookkeeping)");
    let mut old = 0u32;
    // SAFETY: the faulting page's view run; only its protection changes.
    unsafe { VirtualProtect(base as *const _, BLOCK, windows_sys::Win32::System::Memory::PAGE_READWRITE, &mut old) };
}

/// The lease vectored handler, installed AHEAD of the write-watch handler
/// (`AddVectoredExceptionHandler(1, ..)` puts a handler at the HEAD of the
/// list, so `crate::watch::install` adds this one AFTER its own). It only
/// releases the leases holding the faulted page (waiting bounded for their
/// fences), resumes a store whose page is writable and unguarded, and
/// otherwise chains: the write-watch handler opens a guarded page.
pub(crate) fn install_handler() {
    use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
    use windows_sys::Win32::System::Diagnostics::Debug::{
        AddVectoredExceptionHandler, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH,
        EXCEPTION_POINTERS,
    };
    unsafe extern "system" fn on_lease(info: *mut EXCEPTION_POINTERS) -> i32 {
        // SAFETY: the system passes the exception being dispatched.
        let r = unsafe { &*(*info).ExceptionRecord };
        const WRITE: usize = 1;
        if r.ExceptionCode == EXCEPTION_ACCESS_VIOLATION as NTSTATUS
            && r.NumberParameters >= 2
            && r.ExceptionInformation[0] == WRITE
        {
            if resolve(r.ExceptionInformation[1]) {
                return EXCEPTION_CONTINUE_EXECUTION;
            }
        }
        // Still protected (or not ours): the write-watch handler (or the
        // default) owns it. Never replaces it.
        EXCEPTION_CONTINUE_SEARCH
    }
    // SAFETY: the handler only reads a fault record and our lease state.
    unsafe { AddVectoredExceptionHandler(1, Some(on_lease)) };
}

/// The judged canary comparison: a lease held clean over record->GPU read. A
/// divergence here with no broken lease is a real bug.
pub(crate) fn compare_judged(sample: &[u8], actual: &[u8]) -> bool {
    let matches = super::prompt_matches(sample, actual);
    CANARY_JUDGED.fetch_add(1, Relaxed);
    CANARY_JUDGED_DIVERGE.fetch_add(u64::from(!matches), Relaxed);
    // (stats() fails every sample judged in an orphan frame.)
    if !matches {
        tracing::warn!("ARCH1 LEASE judged canary divergence with NO broken lease: a real bug (the GPU read bytes the lease should have held)");
    }
    matches
}

/// Per-frame counters for the ARCH1 SECTION line: (stalls, ms, broken, judged,
/// judged divergences, failed). Swapped (reset) each call.
pub(crate) fn stats() -> (u64, f64, u64, u64, u64, u64, u64) {
    let orphans = ORPHAN_PROTECTIONS.swap(0, Relaxed);
    let judged = CANARY_JUDGED.swap(0, Relaxed);
    let diverged = CANARY_JUDGED_DIVERGE.swap(0, Relaxed);
    let mut failed = CANARY_FAILED.swap(0, Relaxed);
    // An orphan recovery is a diagnostic FAILURE, never coherence: every sample
    // judged this frame is failed instead of judged-clean.
    let (judged, diverged) = if orphans > 0 {
        failed += judged;
        (0, 0)
    } else {
        (judged, diverged)
    };
    (
        LEASE_STALLS.swap(0, Relaxed),
        LEASE_US.swap(0, Relaxed) as f64 / 1000.0,
        BROKEN_LEASES.swap(0, Relaxed),
        judged,
        diverged,
        failed,
        orphans,
    )
}

/// Per-frame ARCH1-LEASE-LOOKUP counters: (bypassed leases, views protected
/// when mapped under a lease, host writes that waited, watch openings held
/// read-only). Swapped (reset) each call.
pub(crate) fn lookup_stats() -> (u64, u64, u64, u64) {
    (
        BYPASSED.swap(0, Relaxed),
        VIEWS_ADDED.swap(0, Relaxed),
        HOST_WAITS.swap(0, Relaxed),
        WATCH_HELD.swap(0, Relaxed),
    )
}

/// Whether the lease is on (for the per-frame line's unleased_reads).
pub(crate) fn on() -> bool {
    enabled()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Memory as mem;

    const PAGE: usize = 64 << 10;

    /// Two title views of one committed section page (the physical identity the
    /// lease protects through), as `arch1_section::tests::Views`.
    struct Views {
        handle: HANDLE,
        first: usize,
        second: usize,
    }

    impl Views {
        fn new() -> Self {
            // SAFETY: a section of our own, its second page mapped twice.
            unsafe {
                let handle = mem::CreateFileMappingW(
                    INVALID_HANDLE_VALUE, std::ptr::null(),
                    mem::PAGE_READWRITE | mem::SEC_COMMIT, 0, (2 * PAGE) as u32, std::ptr::null(),
                );
                assert!(!handle.is_null());
                let first = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, PAGE as u32, PAGE);
                let second = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, PAGE as u32, PAGE);
                assert!(!first.Value.is_null() && !second.Value.is_null());
                assert_ne!(first.Value, second.Value);
                inplace::title_memory_section(handle as usize, (2 * PAGE) as u64, true);
                for v in [first, second] {
                    inplace::title_memory_view(v.Value as usize, PAGE, handle as usize, PAGE as u64);
                }
                Self { handle, first: first.Value as usize, second: second.Value as usize }
            }
        }
    }

    impl Drop for Views {
        fn drop(&mut self) {
            arch1_section::section_gone(self.handle as usize);
            for v in [self.first, self.second] {
                inplace::views_gone(v, PAGE);
                // SAFETY: our views, each unmapped once.
                unsafe { mem::UnmapViewOfFile(mem::MEMORY_MAPPED_VIEW_ADDRESS { Value: v as *mut _ }) };
            }
            inplace::title_memory_section_gone(self.handle as usize);
            // SAFETY: our section handle.
            unsafe { CloseHandle(self.handle) };
        }
    }

    fn protect_of(addr: usize) -> u32 {
        // SAFETY: plain query data.
        let mut info: mem::MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: valid out pointer.
        let n = unsafe { mem::VirtualQuery(addr as *const _, &mut info, size_of_val(&info)) };
        assert_ne!(n, 0);
        info.Protect
    }

    /// Clear the process-wide lease state between tests (the shadow group runs
    /// single-threaded).
    fn reset() {
        let mut t = table();
        t.leases.clear();
        t.by_physical.clear();
        t.prot.clear();
        t.outcomes.clear();
        ACTIVE.store(0, Relaxed);
        LEASE_STALLS.store(0, Relaxed);
        LEASE_US.store(0, Relaxed);
        BROKEN_LEASES.store(0, Relaxed);
        CANARY_JUDGED.store(0, Relaxed);
        CANARY_JUDGED_DIVERGE.store(0, Relaxed);
        CANARY_FAILED.store(0, Relaxed);
        ORPHAN_PROTECTIONS.store(0, Relaxed);
        BYPASSED.store(0, Relaxed);
        VIEWS_ADDED.store(0, Relaxed);
        HOST_WAITS.store(0, Relaxed);
        WATCH_HELD.store(0, Relaxed);
        drop(t);
        held().clear();
        for r in &RECENT {
            r.store(0, Relaxed);
        }
        set_test_fence(None);
        TEST_MS_VALUE.store(0, Relaxed);
        LEASE_IN_TEST.with(|c| c.set(None));
    }

    fn enable(ms: u64) {
        LEASE_IN_TEST.with(|c| c.set(Some(true)));
        TEST_MS_VALUE.store(ms, Relaxed);
    }

    /// A lease blocks a store into a leased page until its fence VALUE is
    /// reached, then lets it through with the new bytes (seen through the other
    /// view: one physical backing). MUST FAIL if the store proceeds before the
    /// fence, or the lease is not held over the interval.
    #[test]
    fn lease_blocks_a_store_until_the_fence_value_then_lets_the_new_bytes_through() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0, "a lease is acquired");
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY, "view 1 leased");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "view 2 leased");
        let (tx, rx) = mpsc::channel();
        let addr = views.second + 64;
        let t = std::thread::spawn(move || {
            // The vectored handler's core: wait for the fence, release, proceed.
            assert!(fault(addr), "the store is into a leased page");
            // SAFETY: the lease released the page; the store proceeds.
            unsafe { (addr as *mut u8).write_bytes(0x77, 4096) };
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "MUST FAIL if the store does not wait for the fence");
        assert!(LEASE_STALLS.load(Relaxed) >= 1, "a stall is counted");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "still leased while the fence is unreached");
        set_test_fence(Some(5));
        rx.recv_timeout(Duration::from_secs(5)).expect("the store proceeds once the fence value is reached");
        t.join().unwrap();
        // SAFETY: the other view of the same physical page.
        assert_eq!(unsafe { *(views.first as *const u8).add(64) }, 0x77, "the new bytes are visible through the other view");
        assert_eq!(ACTIVE.load(Relaxed), 0, "the lease is released");
        assert_eq!(BROKEN_LEASES.load(Relaxed), 0, "no break");
        reset();
    }

    /// The real vectored handler on a leased section page with NO write watch:
    /// the title-style store from another thread completes once the fence value
    /// is reached. MUST FAIL (the process dies with 0xC0000005) if the handler
    /// returns CONTINUE_SEARCH after releasing the lease.
    #[test]
    fn leased_section_store_without_write_watch_completes_after_the_fence() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        install_handler();
        let views = Views::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        let (tx, rx) = mpsc::channel();
        let addr = views.second + 64;
        let t = std::thread::spawn(move || {
            // SAFETY: a store into the leased page; the handler resumes it.
            unsafe { (addr as *mut u8).write_bytes(0x42, 16) };
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "the store waits for the fence");
        set_test_fence(Some(5));
        rx.recv_timeout(Duration::from_secs(5)).expect("the store completes after the fence value");
        t.join().unwrap();
        // SAFETY: the other view of the same physical page.
        assert_eq!(unsafe { *(views.first as *const u8).add(64) }, 0x42);
        assert_eq!(ACTIVE.load(Relaxed), 0);
        reset();
    }

    /// Race: the lease was released before the handler looked it up (`fault`
    /// finds nothing) but the page is writable: retry. A still-read-only page
    /// and an address outside any section are left to the other handlers.
    #[test]
    fn resolve_retries_a_released_page_and_leaves_protected_or_foreign_pages() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let addr = views.second + 64;
        assert!(resolve(addr), "MUST FAIL if a released (writable) section page is not retried");
        // A page the write watch guards and nobody leased: left to it.
        let mut old = 0;
        // SAFETY: our own view.
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READONLY, &mut old) };
        crate::watch::lease_test_guard(views.second / BLOCK, true);
        assert!(!resolve(addr), "MUST FAIL if a guarded page were resumed");
        crate::watch::lease_test_guard(views.second / BLOCK, false);
        // SAFETY: restore.
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READWRITE, &mut old) };
        let local = 0u8;
        assert!(!resolve(&local as *const u8 as usize), "an address outside any section is not ours");
        reset();
    }

    /// Two leases on ONE page, released in either order: the page stays
    /// read-only until the LAST release. MUST FAIL if the first release restored
    /// the page (the other lease's protection silently dropped).
    fn two_leases_release_order(first_target: u64, second_target: u64) {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let a = acquire_test(views.handle as usize, PAGE as u64, 4096, first_target, 0);
        let b = acquire_test(views.handle as usize, PAGE as u64, 4096, second_target, 0);
        assert!(a != 0 && b != 0);
        let (early, late) = (first_target.min(second_target), first_target.max(second_target));
        set_test_fence(Some(early));
        reap();
        assert_eq!(ACTIVE.load(Relaxed), 1, "one lease still active");
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY, "MUST FAIL if view 1 was restored while a lease still holds it");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "MUST FAIL if view 2 was restored while a lease still holds it");
        set_test_fence(Some(late));
        reap();
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READWRITE, "restored by the last release");
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "restored by the last release");
        reset();
    }

    #[test]
    fn two_leases_one_page_older_released_first_keeps_the_page_read_only() {
        two_leases_release_order(5, 7);
    }

    #[test]
    fn two_leases_one_page_newer_released_first_keeps_the_page_read_only() {
        two_leases_release_order(7, 5);
    }

    /// A title store into a page held by two leases waits for BOTH fences and
    /// never crashes. MUST FAIL (crash 0xC0000005 or early completion) if the
    /// handler only knew one of the leases.
    #[test]
    fn store_into_a_doubly_leased_page_waits_for_both_fences() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        install_handler();
        let views = Views::new();
        let a = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        let b = acquire_test(views.handle as usize, PAGE as u64, 4096, 7, 0);
        assert!(a != 0 && b != 0);
        let (tx, rx) = mpsc::channel();
        let addr = views.second + 64;
        let t = std::thread::spawn(move || {
            // SAFETY: a store into the leased page; the handler resumes it.
            unsafe { (addr as *mut u8).write_bytes(0x31, 16) };
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "waits for the fences");
        set_test_fence(Some(5));
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "MUST FAIL if one reached fence let the store through");
        set_test_fence(Some(7));
        rx.recv_timeout(Duration::from_secs(5)).expect("completes once both fences are reached");
        t.join().unwrap();
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(BROKEN_LEASES.load(Relaxed), 0);
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE);
        reset();
    }

    /// A section page left read-only with no lease and no guard (a bookkeeping
    /// bug): the real handler resumes the store and counts an orphan. MUST FAIL
    /// (crash) without the safety net; a guarded page is NOT an orphan.
    #[test]
    fn orphan_protection_resumes_and_is_counted_but_a_guarded_page_is_not_one() {
        reset();
        install_handler();
        let views = Views::new();
        let mut old = 0;
        // SAFETY: our own view.
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READONLY, &mut old) };
        let addr = views.second + 64;
        let t = std::thread::spawn(move || {
            // SAFETY: the safety net restores the page and the store retries.
            unsafe { (addr as *mut u8).write_bytes(0x21, 16) };
        });
        t.join().expect("MUST FAIL if the orphan crashed the store");
        assert_eq!(ORPHAN_PROTECTIONS.load(Relaxed), 1, "the orphan is counted");
        assert_eq!(BROKEN_LEASES.load(Relaxed), 1, "and counted as broken");
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE);
        // A page the write watch guards belongs to the write watch.
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READONLY, &mut old) };
        crate::watch::lease_test_guard(views.second / BLOCK, true);
        assert!(!resolve(addr), "MUST FAIL if a guarded page were treated as an orphan");
        assert_eq!(ORPHAN_PROTECTIONS.load(Relaxed), 1);
        crate::watch::lease_test_guard(views.second / BLOCK, false);
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READWRITE, &mut old) };
        reset();
    }

    /// An orphan recovery is a diagnostic failure: the frame's judged samples are
    /// reported FAILED, never judged-clean. MUST FAIL if they stay judged.
    #[test]
    fn an_orphan_makes_the_frames_judged_samples_count_as_failed() {
        reset();
        let views = Views::new();
        CANARY_JUDGED.store(4, Relaxed);
        CANARY_FAILED.store(1, Relaxed);
        orphan_restore(views.second);
        let (_, _, broken, judged, judged_div, failed, orphans) = stats();
        assert_eq!(orphans, 1);
        assert!(broken >= 1, "the orphan is also a broken lease");
        assert_eq!(judged, 0, "MUST FAIL if samples stayed judged-clean");
        assert_eq!(judged_div, 0);
        assert_eq!(failed, 5, "the 4 judged + 1 failed are all failed");
        // A frame with no orphan is untouched.
        CANARY_JUDGED.store(2, Relaxed);
        let (_, _, _, judged, _, failed, orphans) = stats();
        assert_eq!((judged, failed, orphans), (2, 0, 0));
        reset();
    }

    /// A wait past the bound BREAKS the lease (a correctness failure) and FAILS
    /// the submission's canary samples: they are never judged clean. MUST FAIL
    /// if a timeout were counted as a pass or the samples judged.
    #[test]
    fn lease_timeout_is_broken_and_fails_the_canary_samples() {
        reset();
        enable(20);
        set_test_fence(Some(0)); // never reaches the target
        let views = Views::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 3);
        assert_ne!(id, 0);
        let addr = views.second + 64;
        assert!(fault(addr), "the store faults into the lease");
        assert_eq!(BROKEN_LEASES.load(Relaxed), 1, "MUST FAIL if a timeout is not a broken lease");
        assert_eq!(take_outcome(id), Some(true), "the outcome is broken");
        // The canary fails every sample of the submission, judges none.
        count_failed(3);
        assert_eq!(CANARY_FAILED.load(Relaxed), 3, "every sample FAILED");
        assert_eq!(CANARY_JUDGED.load(Relaxed), 0, "MUST FAIL if a broken lease's samples were judged");
        assert_eq!(ACTIVE.load(Relaxed), 0, "the lease is released so the store proceeds");
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "the page is writable again");
        // The store proceeds with new bytes (no deadlock, no hang).
        // SAFETY: the page was restored.
        unsafe { (addr as *mut u8).write_bytes(0x55, 4096) };
        assert_eq!(unsafe { *(views.first as *const u8).add(64) }, 0x55);
        reset();
    }

    /// One lease protects BOTH views of one section page. MUST FAIL if only the
    /// faulting view were protected (per-view state instead of physical).
    #[test]
    fn one_lease_protects_both_views_of_a_section() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY, "MUST FAIL if view 1 is not protected");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "MUST FAIL if view 2 is not protected");
        // Both views' physical page is the one lease: reaching its value releases
        // both at once.
        set_test_fence(Some(5));
        reap();
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READWRITE, "view 1 restored");
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "view 2 restored");
        reset();
    }

    /// The previous protection is restored exactly, composed with the guards: a
    /// page the write watch guards stays read-only even if it was RW before the
    /// lease. MUST FAIL if the restore blindly set the saved RW.
    #[test]
    fn previous_protection_restored_exactly_a_guarded_page_stays_guarded() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let block = views.first / BLOCK;
        // The write watch guards view 1's block (wants it read-only).
        crate::watch::lease_test_guard(block, true);
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY);
        // Reach the fence and release.
        set_test_fence(Some(5));
        reap();
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY, "MUST FAIL if a guarded page were set RW on restore");
        crate::watch::lease_test_guard(block, false);
        // A page that was RW before the lease (view 2, unguarded) is restored RW.
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "the previous RW protection is restored exactly");
        reset();
    }

    /// The faulting thread never deadlocks: even when the fence value is NEVER
    /// reached (the submitter/GPU cannot progress), the bounded wait breaks the
    /// lease and the store proceeds. The wait holds no guards/submit/registry
    /// lock, so nothing the faulting thread holds can block the fence. MUST FAIL
    /// if the store hung (the join would time out).
    #[test]
    fn faulting_thread_never_deadlocks_when_the_fence_never_reaches() {
        reset();
        enable(30);
        set_test_fence(Some(0)); // never reaches 5
        let views = Views::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        let (tx, rx) = mpsc::channel();
        let addr = views.second + 64;
        let t = std::thread::spawn(move || {
            fault(addr);
            // SAFETY: the lease broke and restored the page.
            unsafe { (addr as *mut u8).write_bytes(0x99, 4096) };
            tx.send(()).unwrap();
        });
        rx.recv_timeout(Duration::from_secs(3)).expect("MUST FAIL if the faulting thread deadlocked");
        t.join().unwrap();
        assert_eq!(BROKEN_LEASES.load(Relaxed), 1, "the never-reached fence broke the lease");
        assert_eq!(unsafe { *(views.first as *const u8).add(64) }, 0x99);
        reset();
    }

    // ---- ARCH1-LEASE-LOOKUP (run 20261204-014635: crash at a leased view the
    // handler could not find; judged divergences with lease_stalls 0) ----

    /// A section of two pages as xmem shows it: one title view of the whole
    /// section (registered as `xmem::map` registers a view, one record for the
    /// whole range) and a second title view of page 1 alone.
    struct XmemViews {
        handle: HANDLE,
        whole: usize,
        single: usize,
    }

    impl XmemViews {
        fn new() -> Self {
            // SAFETY: a section of our own and two views of it.
            unsafe {
                let handle = mem::CreateFileMappingW(
                    INVALID_HANDLE_VALUE, std::ptr::null(),
                    mem::PAGE_READWRITE | mem::SEC_COMMIT, 0, (2 * PAGE) as u32, std::ptr::null(),
                );
                assert!(!handle.is_null());
                let whole = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, 0, 2 * PAGE);
                let single = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, PAGE as u32, PAGE);
                assert!(!whole.Value.is_null() && !single.Value.is_null());
                inplace::title_memory_section(handle as usize, (2 * PAGE) as u64, true);
                inplace::title_memory_view(whole.Value as usize, 2 * PAGE, handle as usize, 0);
                inplace::title_memory_view(single.Value as usize, PAGE, handle as usize, PAGE as u64);
                Self { handle, whole: whole.Value as usize, single: single.Value as usize }
            }
        }
    }

    impl Drop for XmemViews {
        fn drop(&mut self) {
            arch1_section::section_gone(self.handle as usize);
            for (v, n) in [(self.whole, 2 * PAGE), (self.single, PAGE)] {
                inplace::views_gone(v, n);
                // SAFETY: our views, each unmapped once.
                unsafe { mem::UnmapViewOfFile(mem::MEMORY_MAPPED_VIEW_ADDRESS { Value: v as *mut _ }) };
            }
            inplace::title_memory_section_gone(self.handle as usize);
            // SAFETY: our section handle.
            unsafe { CloseHandle(self.handle) };
        }
    }

    /// Hypothesis A. A title store through a view of the leased page that the
    /// view REGISTRY has forgotten meanwhile (xmem notes a whole view gone when
    /// it remaps a part of it, `inplace::views_gone`, while the lease still
    /// holds that view read-only) waits for the fence and is resumed. MUST FAIL
    /// on 53b97effd (the process dies with 0xC0000005): its handler looked the
    /// address up through `inplace::cover`, found no view and chained the fault
    /// to nobody, as the five title threads of the crash.
    #[test]
    fn store_through_a_second_view_the_registry_forgot_waits_and_never_crashes() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        install_handler();
        let views = XmemViews::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        let leased = views.whole + PAGE;
        assert_eq!(protect_of(leased), mem::PAGE_READONLY, "the whole view's page 1 is leased");
        assert_eq!(protect_of(views.single), mem::PAGE_READONLY, "the second view is leased");
        // xmem remaps page 0 of the whole view: the registry forgets the view.
        inplace::views_gone(views.whole, PAGE);
        assert_eq!(inplace::cover(leased, 1), Cover::None, "precondition: the registry no longer knows the leased view");
        let (tx, rx) = mpsc::channel();
        let addr = leased + 64;
        let t = std::thread::spawn(move || {
            // SAFETY: a title store into the leased page; the handler resumes it.
            unsafe { (addr as *mut u8).write_bytes(0x5a, 16) };
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "MUST FAIL if the store did not wait for the fence");
        assert!(LEASE_STALLS.load(Relaxed) >= 1, "the store stalled on the lease");
        set_test_fence(Some(5));
        rx.recv_timeout(Duration::from_secs(5)).expect("the store completes after the fence value");
        t.join().expect("MUST FAIL if the store crashed");
        // SAFETY: the other view of the same physical page.
        assert_eq!(unsafe { *(views.single as *const u8).add(64) }, 0x5a, "the bytes landed in the physical page");
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(BROKEN_LEASES.load(Relaxed), 0);
        reset();
    }

    /// Hypothesis A, the race: the lease is released (page read-write again)
    /// before the handler looks, and the registry has forgotten the view: the
    /// store is resumed. MUST FAIL on 53b97effd (resolve found no section view
    /// through `cover` and returned false: the store would die).
    #[test]
    fn release_race_on_a_forgotten_view_resumes() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = XmemViews::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        let leased = views.whole + PAGE;
        inplace::views_gone(views.whole, PAGE);
        // Another thread releases the lease first (the fence is reached).
        set_test_fence(Some(5));
        reap();
        assert_eq!(protect_of(leased), mem::PAGE_READWRITE, "released");
        assert_eq!(inplace::cover(leased, 1), Cover::None);
        assert!(resolve(leased + 64), "MUST FAIL if a store that raced the release on a forgotten view is not resumed");
        // A never-leased page outside every view is still not ours.
        let local = 0u8;
        assert!(!resolve(&local as *const u8 as usize));
        reset();
    }

    /// Hypothesis B(i). A title view of a leased physical page mapped WHILE the
    /// lease is held (xmem maps the rest of a view again, fresh and read-write,
    /// at the same address; or a new view elsewhere) is protected too, and a
    /// store through it waits for the fence. MUST FAIL on 53b97effd: nothing
    /// protected a view mapped after the acquire, so the title rewrote leased
    /// bytes with no fault (judged divergence with lease_stalls 0).
    #[test]
    fn a_view_mapped_under_the_lease_is_protected_and_waits_for_the_fence() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        install_handler();
        let views = Views::new();
        let h = views.handle;
        let id = acquire_test(h as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        // xmem: the second view is unmapped and mapped anew at the same address.
        inplace::views_gone(views.second, PAGE);
        // SAFETY: our view; then a fresh view of the same page at that address.
        let again = unsafe {
            mem::UnmapViewOfFile(mem::MEMORY_MAPPED_VIEW_ADDRESS { Value: views.second as *mut _ });
            mem::MapViewOfFileEx(h, mem::FILE_MAP_WRITE, 0, PAGE as u32, PAGE, views.second as *const _)
        };
        assert_eq!(again.Value as usize, views.second, "the page is mapped again at the same address");
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "precondition: a fresh view is read-write");
        inplace::title_memory_view(views.second, PAGE, h as usize, PAGE as u64);
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "MUST FAIL if a view mapped again under the lease stays writable");
        // A third view, elsewhere.
        // SAFETY: a third view of our section's page 1.
        let third = unsafe { mem::MapViewOfFile(h, mem::FILE_MAP_WRITE, 0, PAGE as u32, PAGE) }.Value as usize;
        assert_ne!(third, 0);
        inplace::title_memory_view(third, PAGE, h as usize, PAGE as u64);
        assert_eq!(protect_of(third), mem::PAGE_READONLY, "MUST FAIL if a new view of a leased page is writable");
        assert_eq!(VIEWS_ADDED.load(Relaxed), 2, "both views were protected when mapped");
        let (tx, rx) = mpsc::channel();
        let t = std::thread::spawn(move || {
            // SAFETY: a title store into the newly protected view; resumed.
            unsafe { ((third + 64) as *mut u8).write_bytes(0x6b, 16) };
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "MUST FAIL if the store through the new view did not wait");
        set_test_fence(Some(5));
        rx.recv_timeout(Duration::from_secs(5)).expect("completes after the fence");
        t.join().unwrap();
        assert_eq!(unsafe { *(views.first as *const u8).add(64) }, 0x6b);
        for v in [views.first, views.second, third] {
            assert_eq!(protect_of(v), mem::PAGE_READWRITE, "every view restored");
        }
        assert_eq!(BROKEN_LEASES.load(Relaxed), 0, "no break: the lease held every view");
        inplace::views_gone(third, PAGE);
        // SAFETY: our third view, unmapped once.
        unsafe { mem::UnmapViewOfFile(mem::MEMORY_MAPPED_VIEW_ADDRESS { Value: third as *mut _ }) };
        reset();
    }

    /// Hypothesis B(ii), our own writer: a landing through our whole view of
    /// the section (no protection stops it) waits for the lease over the title
    /// page it writes. MUST FAIL on 53b97effd (no wait: the bytes changed under
    /// the lease with no stall).
    #[test]
    fn a_host_write_into_a_leased_page_waits_for_the_fence() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let h = views.handle as usize;
        let id = acquire_test(h, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        let (base, _) = inplace::section_whole(h).expect("our whole view of the section");
        let title = views.first + 128;
        let (tx, rx) = mpsc::channel();
        let t = std::thread::spawn(move || {
            // As `land::piece_at`: wait for the leases, then write beside.
            host_write(title, 16);
            // SAFETY: our own whole view, page 1 at offset PAGE.
            unsafe { ((base + PAGE + 128) as *mut u8).write_bytes(0x7c, 16) };
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "MUST FAIL if the host write did not wait for the lease");
        // SAFETY: the title view, read-only under the lease.
        assert_eq!(unsafe { *(views.second as *const u8).add(128) }, 0, "the leased bytes held still");
        assert_eq!(HOST_WAITS.load(Relaxed), 1, "the wait is counted");
        set_test_fence(Some(5));
        rx.recv_timeout(Duration::from_secs(5)).expect("the host write proceeds after the fence");
        t.join().unwrap();
        assert_eq!(unsafe { *(views.second as *const u8).add(128) }, 0x7c);
        assert_eq!(BROKEN_LEASES.load(Relaxed), 0);
        reset();
    }

    /// Hypothesis B(ii), any other remover of the protection: a leased page
    /// found writable at release (someone set it read-write with no fault of
    /// ours) breaks the lease and FAILS its samples, never judged clean; the
    /// write watch's own opening of a leased page is held read-only until the
    /// release instead (no break). MUST FAIL on 53b97effd (the release judged
    /// the outcome clean; the watch opened the leased page at once).
    #[test]
    fn a_protection_removed_under_the_lease_breaks_it_and_a_watch_opening_waits() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let h = views.handle as usize;
        // The write watch opens a leased page: it stays read-only.
        let a = acquire_test(h, PAGE as u64, 4096, 5, 2);
        crate::watch::lease_test_unguard(views.first / BLOCK);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY, "MUST FAIL if the watch's opening dropped the lease's protection");
        set_test_fence(Some(5));
        reap();
        assert_eq!(take_outcome(a), Some(false), "held: not a break");
        assert_eq!(protect_of(views.first), mem::PAGE_READWRITE, "the watch's opening applied at the release");
        assert_eq!(WATCH_HELD.load(Relaxed), 1);
        assert_eq!(BYPASSED.load(Relaxed), 0);
        // Someone else removes the protection under a held lease.
        let b = acquire_test(h, PAGE as u64, 4096, 9, 3);
        let mut old = 0;
        // SAFETY: our own view.
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READWRITE, &mut old) };
        set_test_fence(Some(9));
        reap();
        assert_eq!(take_outcome(b), Some(true), "MUST FAIL if a bypassed lease were judged clean");
        assert_eq!(BYPASSED.load(Relaxed), 1, "the bypass is counted (the positive control of bypassed_leases)");
        assert_eq!(BROKEN_LEASES.load(Relaxed), 1);
        reset();
    }

    /// Hypothesis B(iii). The judged canary reference is staged from the
    /// section's bytes only once the lease is held: a title store between the
    /// layout's copy and the acquire is in the reference; one after the
    /// acquire stalls until the fence, so the GPU read equals the reference.
    /// MUST FAIL on 53b97effd: the reference was the layout's mirror copy taken
    /// before the lease, so the earlier store diverged with no lease stall.
    #[test]
    fn canary_staged_under_the_lease_sees_the_bytes_the_gpu_reads() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        install_handler();
        let views = Views::new();
        let h = views.handle as usize;
        // The layout's copy (the mirror at layout time).
        // SAFETY: our view, 4 KiB inside it.
        let layout = unsafe { std::slice::from_raw_parts(views.second as *const u8, 4096) }.to_vec();
        // The title stores between the layout and the lease.
        unsafe { (views.first as *mut u8).write_bytes(0xab, 4096) };
        let mut sample = Some(layout);
        let id = acquire_staged_test(h, PAGE as u64, 4096, 5, 1, &mut [(PAGE as u64, 4096, &mut sample)]);
        assert_ne!(id, 0);
        assert_eq!(sample.as_deref(), Some(&[0xab_u8; 4096][..]), "MUST FAIL if the judged reference is the copy taken before the lease");
        // A title store after the acquire must stall until the fence.
        let (tx, rx) = mpsc::channel();
        let addr = views.second;
        let t = std::thread::spawn(move || {
            // SAFETY: a title store into the leased page; resumed after the fence.
            unsafe { (addr as *mut u8).write_bytes(0xcd, 4096) };
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err(), "the store waits for the lease");
        assert!(LEASE_STALLS.load(Relaxed) >= 1);
        // The GPU read, before the fence: the section's bytes now.
        let gpu = stage_bytes(h, PAGE as u64, 4096).expect("the section's bytes");
        assert!(compare_judged(sample.as_deref().unwrap(), &gpu), "MUST FAIL if the reference and the GPU read differ");
        assert_eq!(CANARY_JUDGED_DIVERGE.load(Relaxed), 0);
        set_test_fence(Some(5));
        rx.recv_timeout(Duration::from_secs(5)).expect("the store completes after the fence");
        t.join().unwrap();
        assert_eq!(take_outcome(id), Some(false));
        reset();
    }
}
