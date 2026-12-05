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
use windows_sys::Win32::System::Memory::{PAGE_READONLY, VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT};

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
            Target::Submission(n) => {
                if crate::host::submissions().1 >= n {
                    return true;
                }
                // LEASE-DURATION: the GPU's own completion of the submission
                // (its host fence value), not FINISHED, which waits for the
                // landing (read-backs, late writes) too.
                let done = crate::host::submission_fence(n).is_some_and(|v| crate::host::host_fence_completed() >= v);
                if done {
                    LANDING_LAG.fetch_add(1, Relaxed);
                }
                done
            }
        }
    }

    /// The fence and value whose completion reaches this target, once the
    /// value is known (a submission still recording has none yet).
    fn fence(self) -> Option<(windows::Win32::Graphics::Direct3D12::ID3D12Fence, u64)> {
        #[cfg(test)]
        if TEST_FENCE_ARMED.load(Relaxed) {
            return None;
        }
        match self {
            Target::Prompt(v) => crate::host::l0_prompt_fence().map(|f| (f, v)),
            Target::Submission(n) => {
                let v = crate::host::submission_fence(n)?;
                crate::host::host_fence().map(|f| (f, v))
            }
        }
    }
}

/// Reached through the fence while FINISHED still lagged (the landing): the
/// waits the old FINISHED test made for nothing.
static LANDING_LAG: AtomicU64 = AtomicU64::new(0);
/// Release parts: [us waiting for the table lock, us in the bypass check, us
/// dropping the pages (arbiter), releases that found the lease already gone].
static REL_PARTS_US: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
/// Acquire parts: [us finding the views, us waiting for the table lock, us
/// holding (arbiter, no table lock), us attaching + waiting for in-flight
/// holds, waits for another acquire's in-flight holds (count)].
static ACQ_PARTS_US: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

/// Per-frame acquire split for the section line. Swapped.
pub(crate) fn acquire_split() -> [u64; 5] {
    std::array::from_fn(|i| ACQ_PARTS_US[i].swap(0, Relaxed))
}

/// Per-frame release split for the section line. Swapped.
pub(crate) fn release_split() -> [u64; 4] {
    std::array::from_fn(|i| REL_PARTS_US[i].swap(0, Relaxed))
}

thread_local! {
    /// The lease ids this thread's last `fault` waited on (the deadline log).
    static LAST_HELD: std::cell::RefCell<Vec<(u64, bool, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}
/// Wait parts (us): [the submission not sent yet (no fence value), on the
/// fence event (the GPU's completion plus the wake), wake to release done].
static WAIT_PARTS_US: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

thread_local! {
    /// This thread's auto-reset event for fence waits (0: none yet / failed).
    static WAIT_EVENT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn wait_event() -> Option<windows::Win32::Foundation::HANDLE> {
    WAIT_EVENT.with(|e| {
        if e.get() == 0 {
            // SAFETY: a plain unnamed auto-reset event, kept for the thread.
            if let Ok(h) = unsafe { windows::Win32::System::Threading::CreateEventW(None, false, false, None) } {
                e.set(h.0 as usize);
            }
        }
        (e.get() != 0).then(|| windows::Win32::Foundation::HANDLE(e.get() as *mut _))
    })
}

/// Wait until `target` is reached or `until`: on the fence's event once its
/// value is known (no polling tick), else (still recording) a short yield.
fn wait_target(target: Target, began: Instant, until: Instant) {
    loop {
        if target.reached() {
            return;
        }
        let now = Instant::now();
        if now >= until {
            return;
        }
        match (target.fence(), wait_event()) {
            (Some((fence, value)), Some(event)) => {
                let left = (until - now).as_millis().min(u128::from(u32::MAX - 1)) as u32 + 1;
                // SAFETY: our fence and our thread's event.
                let armed = unsafe { fence.SetEventOnCompletion(value, event) }.is_ok();
                if armed {
                    // SAFETY: our event.
                    unsafe { windows::Win32::System::Threading::WaitForSingleObject(event, left) };
                } else {
                    std::thread::sleep(Duration::from_millis(1));
                }
                WAIT_PARTS_US[1].fetch_add(now.elapsed().as_micros() as u64, Relaxed);
            }
            _ => {
                if now.duration_since(began) < Duration::from_millis(2) {
                    std::thread::yield_now();
                } else {
                    std::thread::sleep(Duration::from_millis(1));
                }
                WAIT_PARTS_US[0].fetch_add(now.elapsed().as_micros() as u64, Relaxed);
            }
        }
    }
}

/// One protected view page (64 KiB), shared by every lease covering it: the
/// leases holding it, and the page's holds in the protection arbiter
/// (`crate::prot`), taken by the FIRST lease and dropped by the LAST. Keyed by
/// the VIEW ADDRESS: the fault path never needs this table any more (the
/// arbiter names the holders at 4 KiB), it is here for the refcount and for
/// `host_write`.
struct Protected {
    addr: usize,
    len: usize,
    holds: Vec<crate::prot::Hold>,
    ids: Vec<u64>,
    /// The 4 KiB sub-pages of this 64 KiB view page held (bit i: page i).
    /// A lease holds only the sub-pages its runs read (LEASE-SCOPE: the old
    /// lease held the 64 KiB-rounded hull of every run on a section).
    mask: u16,
    /// The arbiter hold owner of this entry: unique per entry (`new_owner`),
    /// never the address alone, so an entry made again at the same address
    /// while the old one's holds are still being dropped (outside the table
    /// lock) is never confused with it.
    owner: u64,
    /// Acquires whose arbiter holds on this entry are in flight (made with no
    /// table lock): no lease relying on the entry returns until it is 0.
    pending: u32,
    /// Sub-pages being held right now (not yet in `mask`: the bypass check
    /// reads `mask`, which names only sub-pages actually held).
    inflight: u16,
}

static OWNER_GEN: AtomicU64 = AtomicU64::new(1);

/// A fresh hold owner for an entry at `addr`: the address in the high bits
/// (the fault path finds the entry from it), a generation in the low 16.
fn new_owner(addr: usize) -> u64 {
    ((addr as u64) << 16) | (OWNER_GEN.fetch_add(1, Relaxed) & 0xFFFF)
}

/// The entry address an owner names.
fn owner_addr(owner: u64) -> usize {
    (owner >> 16) as usize
}

/// The runs of set bits of a sub-page mask: (first sub-page, count).
fn mask_runs(mask: u16) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < 16 {
        if mask & (1 << i) != 0 {
            let start = i;
            while i < 16 && mask & (1 << i) != 0 {
                i += 1;
            }
            out.push((start, i - start));
        } else {
            i += 1;
        }
    }
    out
}

const SUB: u64 = crate::prot::PAGE as u64;

/// Hold the sub-pages `mask` of the view page at `addr` for its entry.
/// `None`: a sub-page run could not be held (not committed).
fn hold_mask(addr: usize, owner: u64, mask: u16) -> Option<Vec<crate::prot::Hold>> {
    let mut holds = Vec::new();
    for (first, n) in mask_runs(mask) {
        let (h, _) = crate::prot::hold(addr + first * SUB as usize, n * SUB as usize, crate::prot::Kind::Lease, owner);
        if h.is_empty() {
            return if holds.is_empty() { None } else { Some(holds) };
        }
        holds.extend(h);
    }
    (!holds.is_empty()).then_some(holds)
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
    /// 4 KiB page (the granularity the protection arbiter and the runtime's
    /// views use) -> the 64 KiB entry covering it, so a fault finds EVERY lease
    /// holding its page, whatever the view's offset (ARCH1-LEASE-CRASH-1).
    page4: BTreeMap<usize, usize>,
    next: u64,
    /// id -> broken, kept for the canary to read after the fence wait. Only
    /// batches with samples (canary on) record one; bounded.
    outcomes: BTreeMap<u64, bool>,
    /// Owners of entries taken out of `prot` whose arbiter holds are being
    /// dropped outside the table lock: a fault on one is a race, not an orphan.
    retiring: std::collections::BTreeSet<u64>,
    /// Leases between their removal and their recorded outcome: the canary's
    /// `take_outcome` waits for them (never judges before the bypass check).
    releasing: std::collections::BTreeSet<u64>,
}

static LEASES: Mutex<Table> = Mutex::new(Table {
    leases: BTreeMap::new(),
    by_physical: BTreeMap::new(),
    prot: BTreeMap::new(),
    page4: BTreeMap::new(),
    next: 1,
    outcomes: BTreeMap::new(),
    retiring: std::collections::BTreeSet::new(),
    releasing: std::collections::BTreeSet::new(),
});
/// Active leases: the fault handler's one-load fast path (0: nothing leased).
static ACTIVE: AtomicU64 = AtomicU64::new(0);


/// View pages a lease restored lately: a store that faulted on one while it
/// was held and is looked at after the release (the page writable, no longer
/// in the table) is ours and resumed, even if the view registry forgot it.
const RECENT_N: usize = 512;
static RECENT: [AtomicUsize; RECENT_N] = [const { AtomicUsize::new(0) }; RECENT_N];
static RECENT_AT: AtomicUsize = AtomicUsize::new(0);

fn note_recent(page: usize) {
    RECENT[RECENT_AT.fetch_add(1, Relaxed) % RECENT_N].store(page, Relaxed);
}



static LEASE_STALLS: AtomicU64 = AtomicU64::new(0);
static LEASE_US: AtomicU64 = AtomicU64::new(0);
/// The longest single lease wait (us), and waits by target kind
/// [prompt list only, a whole submission]: count and us. Swapped per frame.
static LEASE_MAX_US: AtomicU64 = AtomicU64::new(0);
static WAIT_BY_KIND: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static WAIT_US_BY_KIND: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Per-frame wait split for the section line: (max wait ms, [prompt n, ms],
/// [submission n, ms]). Swapped.
pub(crate) fn wait_split() -> (f64, [(u64, f64); 2], [f64; 3], u64) {
    let k = |i: usize| (WAIT_BY_KIND[i].swap(0, Relaxed), WAIT_US_BY_KIND[i].swap(0, Relaxed) as f64 / 1000.0);
    (
        LEASE_MAX_US.swap(0, Relaxed) as f64 / 1000.0,
        [k(0), k(1)],
        std::array::from_fn(|i| WAIT_PARTS_US[i].swap(0, Relaxed) as f64 / 1000.0),
        LANDING_LAG.swap(0, Relaxed),
    )
}
static BROKEN_LEASES: AtomicU64 = AtomicU64::new(0);
static CANARY_JUDGED: AtomicU64 = AtomicU64::new(0);
static CANARY_JUDGED_DIVERGE: AtomicU64 = AtomicU64::new(0);
static CANARY_FAILED: AtomicU64 = AtomicU64::new(0);
/// Read-only section pages no lease and no write-watch guard claimed, resumed
/// by the safety net. A correct build keeps this 0.
static ORPHAN_PROTECTIONS: AtomicU64 = AtomicU64::new(0);
static ORPHAN_LOGGED: AtomicU64 = AtomicU64::new(0);
/// Orphan recoveries by source: [an entry whose leases are all gone, a lease
/// hold whose entry is gone (decided under the table lock), a real conflict
/// (leased and writable under the page's lock), the store's deadline]. And
/// races that are NOT orphans: [the hold went before the table was looked at,
/// a hold taken between the writable look and the lease look].
static ORPHAN_SRC: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static RACE_SRC: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Per-frame orphan sources and races, for the section line. Swapped.
pub(crate) fn orphan_sources() -> ([u64; 4], [u64; 2]) {
    (
        std::array::from_fn(|i| ORPHAN_SRC[i].swap(0, Relaxed)),
        std::array::from_fn(|i| RACE_SRC[i].swap(0, Relaxed)),
    )
}

fn recently_released(addr: usize) -> bool {
    RECENT.iter().any(|r| r.load(Relaxed) == addr)
}
/// Write faults on a committed read-only page that the protection arbiter
/// holds for nobody: named in the log with its facts, never restored here (it
/// is not ours to restore).
static UNCLAIMED_RO: AtomicU64 = AtomicU64::new(0);
static UNCLAIMED_LOGGED: AtomicU64 = AtomicU64::new(0);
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

/// [`acquire_staged`] over the exact runs a submission reads from one
/// section: the lease holds the 4 KiB pages of those runs and nothing
/// between them (LEASE-SCOPE).
pub(crate) fn acquire_runs(
    handle: usize,
    runs: &[(u64, u64)],
    target_prompt: Option<u64>,
    samples: u64,
    stage: &mut [(u64, u64, &mut Option<Vec<u8>>)],
) -> u64 {
    if !enabled() || runs.iter().all(|r| r.1 == 0) {
        return 0;
    }
    let target = match target_prompt {
        Some(v) => Target::Prompt(v),
        None => Target::Submission(crate::host::submissions().0),
    };
    let id = acquire_inner(handle, runs, target, samples);
    stage_under(handle, stage);
    id
}

/// A lease ID also identifies a failed acquisition for diagnostic outcomes.
/// Only an installed, unbroken lease authorizes a new GPU read.
pub(crate) fn active(id: u64) -> bool {
    id != 0 && table().leases.get(&id).is_some_and(|lease| !lease.tainted)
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
    acquire_inner(handle, &[(offset, len)], Target::Submission(target_value), samples)
}

/// Tests: [`acquire_runs`] with an explicit fence target value.
#[cfg(test)]
pub(crate) fn acquire_runs_test(handle: usize, runs: &[(u64, u64)], target_value: u64) -> u64 {
    acquire_inner(handle, runs, Target::Submission(target_value), 0)
}

#[cfg(test)]
thread_local! {
    /// Tests: run once on this thread between an acquire's phase 1 (entries
    /// reserved, lease live) and phase 2 (the arbiter holds).
    static PHASE2_HOOK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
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
    let id = acquire_inner(handle, &[(offset, len)], target, samples);
    stage_under(handle, stage);
    id
}

/// Only now, the lease held: the judged reference.
pub(crate) fn stage_under(handle: usize, stage: &mut [(u64, u64, &mut Option<Vec<u8>>)]) {
    for (at, n, sample) in stage.iter_mut() {
        if sample.is_none() {
            continue;
        }
        **sample = stage_bytes(handle, *at, *n);
        if sample.is_none() {
            count_failed(1);
        }
    }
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

fn acquire_inner(handle: usize, runs: &[(u64, u64)], target: Target, samples: u64) -> u64 {
    // Physical 64 KiB page -> the 4 KiB sub-pages the runs read.
    let mut want: BTreeMap<u64, u16> = BTreeMap::new();
    for &(offset, len) in runs {
        if len == 0 {
            continue;
        }
        let end = offset + len;
        let mut p = offset / SUB * SUB;
        while p < end {
            let phys = p & !(K64 - 1);
            *want.entry(phys).or_default() |= 1 << ((p - phys) / SUB);
            p += SUB;
        }
    }
    let (offset, len) = runs.first().copied().unwrap_or((0, 0));
    // Gather the physical pages and EVERY title view address of them first (the
    // identity's read lock, dropped here).
    let began = Instant::now();
    let mut physical: Vec<(usize, u64)> = Vec::new();
    let mut view_addrs: Vec<(usize, u16)> = Vec::new();
    let mut missing = false;
    for (&at, &mask) in &want {
        let views = inplace::section_page_views(handle, at);
        if views.is_empty() {
            // A physical page with no title view in the identity: the lease
            // cannot cover it (unmapped view / not found).
            missing = true;
            break;
        }
        physical.push((handle, at));
        view_addrs.extend(views.into_iter().map(|v| (v, mask)));
    }
    let asked = Instant::now();
    ACQ_PARTS_US[0].fetch_add((asked - began).as_micros() as u64, Relaxed);
    // Lock order: LEASES -> the arbiter's stripe locks (leaves). The write
    // watch takes GUARDS -> arbiter stripes and never LEASES, so no cycle.
    let mut t = table();
    ACQ_PARTS_US[1].fetch_add(asked.elapsed().as_micros() as u64, Relaxed);
    let id = t.next;
    t.next += 1;
    if missing {
        BROKEN_LEASES.fetch_add(1, Relaxed);
        tracing::error!(handle, offset, len, "ARCH1 LEASE broken at acquire: a physical page has no title view in the identity");
        record_outcome(&mut t, id, true, samples);
        return id;
    }
    // LEASE-ACQUIRE OFF THE LOCK (run 20261204-080341: the card stage 21-24
    // ms vs 11 lease-off). Phase 1, under the table lock: reserve every entry
    // (new ones with no hold yet) and make the lease live. Phase 2, no table
    // lock: the arbiter holds. Phase 3, under it: attach the holds. The lease
    // is never returned (so never read by the GPU) before every entry it
    // relies on has no hold in flight, its own and any concurrent acquire's.
    let mut pages: Vec<usize> = Vec::new();
    let mut work: Vec<(usize, u64, u16)> = Vec::new();
    // Every (entry, owner, sub-pages) this lease relies on: checked held at
    // the end, whoever's acquire made the holds (a concurrent one may fail).
    let mut need: Vec<(usize, u64, u16)> = Vec::new();
    {
        let Table { prot, page4, .. } = &mut *t;
        for (addr, mask) in view_addrs {
            if let Some(p) = prot.get_mut(&addr) {
                // Join; the sub-pages neither held nor in flight are ours to hold.
                let extra = mask & !p.mask & !p.inflight;
                if extra != 0 {
                    p.pending += 1;
                    p.inflight |= extra;
                    work.push((addr, p.owner, extra));
                }
                need.push((addr, p.owner, mask));
                if !p.ids.contains(&id) {
                    p.ids.push(id);
                    pages.push(addr);
                }
                continue;
            }
            let owner = new_owner(addr);
            for page in (addr..addr + K64 as usize).step_by(crate::prot::PAGE) {
                page4.insert(page, addr);
            }
            prot.insert(
                addr,
                Protected { addr, len: K64 as usize, holds: Vec::new(), ids: vec![id], mask: 0, owner, pending: 1, inflight: mask },
            );
            work.push((addr, owner, mask));
            need.push((addr, owner, mask));
            pages.push(addr);
        }
    }
    for &key in &physical {
        t.by_physical.entry(key).or_default().push(id);
    }
    t.leases.insert(id, Lease { target, pages: pages.clone(), physical: physical.clone(), samples, tainted: false });
    ACTIVE.fetch_add(1, Relaxed);
    drop(t);
    // Phase 2: the arbiter holds, no table lock.
    #[cfg(test)]
    if let Some(hook) = PHASE2_HOOK.with(|h| h.borrow_mut().take()) {
        hook();
    }
    let holding = Instant::now();
    let made: Vec<(usize, u64, u16, Option<Vec<crate::prot::Hold>>)> =
        work.iter().map(|&(addr, owner, m)| (addr, owner, m, hold_mask(addr, owner, m))).collect();
    let attaching = Instant::now();
    ACQ_PARTS_US[2].fetch_add((attaching - holding).as_micros() as u64, Relaxed);
    // Phase 3: attach.
    let mut t = table();
    let mut failure = false;
    for (addr, owner, m, holds) in made {
        match t.prot.get_mut(&addr) {
            Some(p) if p.owner == owner => {
                p.pending = p.pending.saturating_sub(1);
                p.inflight &= !m;
                match holds {
                    Some(h) => {
                        p.holds.extend(h);
                        p.mask |= m;
                    }
                    None => failure = true,
                }
            }
            _ => {
                // The entry went meanwhile (a view remapped at its address, or
                // a release): the holds just made have no entry; drop them
                // and break the lease, never leave it half protected.
                if let Some(h) = holds {
                    let _ = crate::prot::drop_holds(&h);
                }
                failure = true;
            }
        }
    }
    // Every entry this lease relies on established (no hold in flight).
    loop {
        let busy = need.iter().any(|(a, o, _)| t.prot.get(a).is_some_and(|p| p.owner == *o && p.pending > 0));
        if !busy {
            break;
        }
        ACQ_PARTS_US[4].fetch_add(1, Relaxed);
        drop(t);
        std::thread::yield_now();
        t = table();
    }
    // Established = every sub-page this lease reads is held by the entry it
    // joined (a concurrent acquire's failed hold, or the entry replaced at a
    // remap, leaves it unheld: the lease is broken, never returned half held).
    if !failure {
        failure = need.iter().any(|(a, o, m)| !t.prot.get(a).is_some_and(|p| p.owner == *o && p.mask & m == *m));
    }
    if failure {
        // Give back what this lease took, break it, fail its samples.
        if t.leases.remove(&id).is_some() {
            ACTIVE.fetch_sub(1, Relaxed);
        }
        for key in &physical {
            if let Some(ids) = t.by_physical.get_mut(key) {
                ids.retain(|&i| i != id);
                if ids.is_empty() {
                    t.by_physical.remove(key);
                }
            }
        }
        drop_pages(&mut t, id, &pages);
        BROKEN_LEASES.fetch_add(1, Relaxed);
        tracing::error!(handle, offset, len, "ARCH1 LEASE broken at acquire: a page could not be protected in every view");
        record_outcome(&mut t, id, true, samples);
        return id;
    }
    ACQ_PARTS_US[3].fetch_add(attaching.elapsed().as_micros() as u64, Relaxed);
    id
}

/// Drop lease `id` from each page; the pages no lease holds any more are
/// restored (the last release), composed with the guards: a page the write
/// watch guards stays read-only; a page opened (RW) meanwhile, or that the
/// watch opened while it was held ([`watch_opens_held`]), is made / left RW;
/// otherwise the saved previous protection is restored exactly. Called under
/// the registry lock so a new lease never saves a not-yet-restored page.
fn drop_pages(t: &mut Table, id: u64, pages: &[usize]) {
    let last = detach_pages(t, id, pages);
    drop_detached(&last);
    for p in &last {
        t.retiring.remove(&p.owner);
    }
}

/// The table half of a release (under the table lock): take lease `id` off
/// each page; an entry no lease holds any more leaves the table and its owner
/// is marked retiring. Its arbiter holds stay until [`drop_detached`].
fn detach_pages(t: &mut Table, id: u64, pages: &[usize]) -> Vec<Protected> {
    let mut last: Vec<Protected> = Vec::new();
    for addr in pages {
        let Some(p) = t.prot.get_mut(addr) else { continue };
        p.ids.retain(|&i| i != id);
        if p.ids.is_empty()
            && let Some(p) = t.prot.remove(addr)
        {
            for page in (p.addr..p.addr + p.len).step_by(crate::prot::PAGE) {
                if t.page4.get(&page) == Some(&p.addr) {
                    t.page4.remove(&page);
                }
            }
            t.retiring.insert(p.owner);
            last.push(p);
        }
    }
    last
}

/// The arbiter half of a release, with NO table lock held (run
/// 20261204-075806: releases waited 150-235 ms a frame for the table lock,
/// a convoy of arbiter syscalls under it). Unique owners make it safe: an
/// entry made again at an address meanwhile has its own holds.
fn drop_detached(last: &[Protected]) {
    if last.is_empty() {
        return;
    }
    // PROT-OWNER: the arbiter orders every protection change (its
        // stripe locks); no guards' lock, no VP-stripe sweep (run
        // 20261204-074823: 0.83 ms per release, wake to release done).
        {
        for p in last {
            // PROT-OWNER: the arbiter decides. A page a guard still holds
            // stays read-only; otherwise it goes back to its base, which is
            // write access (a read-only base is never restored by the
            // arbiter). No VirtualProtect here.
            let _ = crate::prot::drop_holds(&p.holds);
            note_recent(p.addr);
        }
    }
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
fn opened_under(pages: &[(usize, u16)]) -> bool {
    // Only the sub-pages the entries hold (LEASE-SCOPE: an entry's other
    // sub-pages are legitimately writable).
    for &(addr, mask) in pages {
        for (first, n) in mask_runs(mask) {
            let mut at = addr + first * SUB as usize;
            let end = at + n * SUB as usize;
            while at < end {
                // SAFETY: plain data filled by the query.
                let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
                // SAFETY: a valid out pointer of the right size.
                let q = unsafe { VirtualQuery(at as *const _, &mut info, size_of_val(&info)) };
                if q == 0 {
                    break;
                }
                if info.State == MEM_COMMIT && writable_protect(info.Protect) {
                    return true;
                }
                at = (info.BaseAddress as usize).saturating_add(info.RegionSize);
            }
        }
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
    let asked = Instant::now();
    let (lease, bypassed) = {
        let mut t = table();
        let took = Instant::now();
        REL_PARTS_US[0].fetch_add((took - asked).as_micros() as u64, Relaxed);
        let Some(lease) = t.leases.remove(&id) else {
            REL_PARTS_US[3].fetch_add(1, Relaxed);
            return;
        };
        for key in &lease.physical {
            if let Some(ids) = t.by_physical.get_mut(key) {
                ids.retain(|&i| i != id);
                if ids.is_empty() {
                    t.by_physical.remove(key);
                }
            }
        }
        ACTIVE.fetch_sub(1, Relaxed);
        // The bypass check (a held page found writable) runs for JUDGED
        // leases (samples > 0): their outcome is the canary's evidence; an
        // unjudged lease records none (record_outcome), so its check bought
        // nothing but a VirtualQuery per page on the release path.
        // What the bypass check needs (the held sub-pages), then the table
        // half; the check and the arbiter half run with no table lock.
        let check: Vec<(usize, u16)> = if !broken && lease.samples > 0 && !lease.tainted {
            lease.pages.iter().filter_map(|a| t.prot.get(a).map(|p| (*a, p.mask))).collect()
        } else {
            Vec::new()
        };
        t.releasing.insert(id);
        let last = detach_pages(&mut t, id, &lease.pages);
        drop(t);
        let checking = Instant::now();
        // The pages are still held (the arbiter holds go below): a held page
        // found writable is a bypass.
        let bypassed = !broken && lease.samples > 0 && (lease.tainted || opened_under(&check));
        let dropping = Instant::now();
        REL_PARTS_US[1].fetch_add((dropping - checking).as_micros() as u64, Relaxed);
        drop_detached(&last);
        REL_PARTS_US[2].fetch_add(dropping.elapsed().as_micros() as u64, Relaxed);
        let mut t = table();
        record_outcome(&mut t, id, broken || bypassed, lease.samples);
        t.releasing.remove(&id);
        for p in &last {
            t.retiring.remove(&p.owner);
        }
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
pub(crate) fn reap() -> u64 {
    if !enabled() {
        return 0;
    }
    // Snapshot the targets under the registry lock, then query the fences with
    // NO lock held: `prompt_send` holds the PROMPT lock across `acquire`
    // (PROMPT -> LEASES), so reached() (which may take PROMPT) must never run
    // under LEASES (LEASES -> PROMPT would cycle).
    let candidates: Vec<(u64, Target)> = {
        let t = table();
        t.leases.iter().map(|(&id, l)| (id, l.target)).collect()
    };
    let mut released = 0;
    for (id, target) in candidates {
        if target.reached() {
            release(id, false);
            released += 1;
        }
    }
    released
}

/// The canary reads whether a lease broke (its samples are then FAILED, counted
/// at the break). `None`: no outcome recorded (no samples / already taken).
pub(crate) fn take_outcome(id: u64) -> Option<bool> {
    if id == 0 {
        return None;
    }
    // A release in progress records its outcome after its bypass check (no
    // table lock across it): wait for it, never judge before it.
    loop {
        let mut t = table();
        if !t.releasing.contains(&id) {
            return t.outcomes.remove(&id);
        }
        drop(t);
        std::thread::yield_now();
    }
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
    let mut stale_holds: Vec<Protected> = Vec::new();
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
            for page in (p.addr..p.addr + p.len).step_by(crate::prot::PAGE) {
                if t.page4.get(&page) == Some(&p.addr) {
                    t.page4.remove(&page);
                }
            }
            for &id in &p.ids {
                if let Some(l) = t.leases.get_mut(&id) {
                    l.pages.retain(|x| x != a);
                }
            }
            // PROT-OWNER: the mapping at this address is gone, so its hold must
            // go too (the page may still be held through other views).
            stale_holds.push(p);
        }
    }
    let mut tainted: Vec<u64> = Vec::new();
    let mut added = 0u64;
    {
        let Table { prot, page4, leases, .. } = &mut *t;
        // PROT-OWNER: the arbiter orders every protection change (its
        // stripe locks); no guards' lock, no VP-stripe sweep (run
        // 20261204-074823: 0.83 ms per release, wake to release done).
        {
            for p in &stale_holds {
                let _ = crate::prot::drop_holds(&p.holds);
                note_recent(p.addr);
            }
            for (addr, ids) in add {
                // PROT-OWNER: one hold per new view page, owned by the first
                // lease holding it (dropped when the entry goes).
                let owner = new_owner(addr);
                let (holds, _old) = crate::prot::hold(addr, K64 as usize, crate::prot::Kind::Lease, owner);
                if holds.is_empty() {
                    tainted.extend(ids);
                    continue;
                }
                for id in &ids {
                    if let Some(l) = leases.get_mut(id) {
                        l.pages.push(addr);
                    }
                }
                for page in (addr..addr + K64 as usize).step_by(crate::prot::PAGE) {
                    page4.insert(page, addr);
                }
                prot.insert(addr, Protected { addr, len: K64 as usize, holds, ids, mask: u16::MAX, owner, pending: 0, inflight: 0 });
                added += 1;
            }
        }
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
    // PROT-OWNER: the arbiter's own record (the HELD map is gone).
    let leased = crate::prot::lease_holds(page);
    if leased {
        WATCH_HELD.fetch_add(1, Relaxed);
    }
    leased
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
    let to = at.saturating_add(len);
    if crate::prot::lazy_level() >= 1 {
        // PROT-LAZY-2 (review P2, older than PROT-LAZY): every 4 KiB page of
        // the write that an entry covers, not each entry's first page: a lease
        // holding only later sub-pages of its view page was not waited for
        // (`fault` returns at once unless its page has a lease hold), and an
        // entry starting below the write's 64 KiB page was missed.
        let sub = crate::prot::PAGE;
        let lo = at.saturating_sub(K64 as usize - 1);
        let mut pages: Vec<usize> = Vec::new();
        for (_, p) in table().prot.range(lo..to) {
            let (a, b) = (p.addr.max(at) / sub * sub, (p.addr + p.len).min(to));
            pages.extend((a..b).step_by(sub));
        }
        pages.sort_unstable();
        pages.dedup();
        if pages.is_empty() {
            return;
        }
        HOST_WAITS.fetch_add(1, Relaxed);
        for page in pages {
            fault(page);
        }
        return;
    }
    let from = at & !(K64 as usize - 1);
    let pages: Vec<usize> = table().prot.range(from..to).map(|(&a, _)| a).collect();
    if pages.is_empty() {
        return;
    }
    HOST_WAITS.fetch_add(1, Relaxed);
    for page in pages {
        fault(page);
    }
}

/// A store faulted at `at`: release every read lease holding its page and say
/// whether any lease held it. The holders come from the protection arbiter
/// (`crate::prot`), at 4 KiB granularity, so a view mapped at a page offset
/// inside a leased 64 KiB page is found too (ARCH1-LEASE-CRASH-1). A guard's
/// hold is NOT released here: that is the write watch's.
fn fault(at: usize) -> bool {
    if !crate::prot::holds_on(at).iter().any(|(kind, _)| *kind == crate::prot::Kind::Lease) {
        return false;
    }
    // Every lease entry whose 64 KiB view page covers this 4 KiB page: views
    // are mapped at 4 KiB offsets, so entries overlap, and a single page index
    // loses a page when the entry it named goes while another still holds it
    // (run 20261204-064104: arbiter hold lease(6), no entry found, crash).
    let page = crate::prot::page_of(at);
    let mut orphaned: Vec<(u64, bool)> = Vec::new();
    let mut raced = false;
    let held: Vec<(u64, Target)> = {
        let mut t = table();
        let lo = page.saturating_sub(K64 as usize - 1);
        let mut held: Vec<(u64, Target)> = Vec::new();
        let mut dead: Vec<usize> = Vec::new();
        for (_, entry) in t.prot.range(lo..=page) {
            if page >= entry.addr + entry.len {
                continue;
            }
            let mut live = false;
            for id in &entry.ids {
                if let Some(l) = t.leases.get(id) {
                    live = true;
                    if !held.iter().any(|(h, _)| h == id) {
                        held.push((*id, l.target));
                    }
                }
            }
            if !live {
                dead.push(entry.addr);
            }
        }
        // An entry whose leases are all gone still holding pages: an orphan
        // (diagnostic failure), removed with its hold.
        for addr in dead {
            if let Some(p) = t.prot.remove(&addr) {
                for pg in (p.addr..p.addr + p.len).step_by(crate::prot::PAGE) {
                    if t.page4.get(&pg) == Some(&p.addr) {
                        t.page4.remove(&pg);
                    }
                }
                let _ = crate::prot::drop_holds(&p.holds);
                ORPHAN_PROTECTIONS.fetch_add(1, Relaxed);
                ORPHAN_SRC[0].fetch_add(1, Relaxed);
            }
        }
        if held.is_empty() {
            // Decided UNDER the table lock: every lease hold is taken and
            // dropped under it (acquire, view_mapped, drop_pages), so the
            // arbiter's lease holds and the table agree here. A hold whose
            // owner (its entry's address) has no entry is an orphan; no lease
            // hold at all means a release won the race since the first look.
            let owners: Vec<u64> = crate::prot::holds_on(page)
                .into_iter()
                .filter(|(k, _)| *k == crate::prot::Kind::Lease)
                .map(|(_, o)| o)
                .collect();
            if owners.is_empty() {
                raced = true;
            }
            // An owner whose entry is being retired (holds dropped outside
            // the table lock right now) is a race, not an orphan.
            if !owners.is_empty() && owners.iter().all(|o| t.retiring.contains(o)) {
                raced = true;
            }
            for owner in owners {
                let live = t.prot.get(&owner_addr(owner)).is_some_and(|p| p.owner == owner);
                if !live && !t.retiring.contains(&owner) {
                    // Only THIS owner's hold goes: a live lease's hold on the
                    // same page stays (drop_at would take it too).
                    let _ = crate::prot::drop_owner(page, crate::prot::PAGE, crate::prot::Kind::Lease, owner);
                    orphaned.push((owner, recently_released(owner as usize)));
                }
            }
        }
        held
    };
    if raced {
        RACE_SRC[0].fetch_add(1, Relaxed);
        return true;
    }
    if held.is_empty() {
        // The arbiter held the page for a lease whose entry is gone: an orphan.
        // Recovered so the store never dies, and counted: an orphan is a
        // diagnostic FAILURE (the frame's judged samples fail), never coherence.
        for (owner, recent) in orphaned {
            ORPHAN_PROTECTIONS.fetch_add(1, Relaxed);
            ORPHAN_SRC[1].fetch_add(1, Relaxed);
            let n = ORPHAN_LOGGED.fetch_add(1, Relaxed);
            if n < 16 || n.is_multiple_of(256) {
                tracing::error!(
                    page = format_args!("{page:#x}"),
                    owner = format_args!("{owner:#x}"),
                    recently_released = recent,
                    holds_after = %crate::prot::describe(at),
                    "ARCH1 LEASE orphan hold: the arbiter held a page for a lease entry that is gone; that owner's hold dropped (diagnostic failure)"
                );
            }
        }
        return true;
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
    // LEASE-DURATION: a 200 us sleep is >= 1 ms on Windows (timer
    // resolution): a fence reached at 0.1 ms cost the store a whole tick.
    // Each target is waited on its fence's EVENT (SetEventOnCompletion).
    for (_, tg) in &held {
        wait_target(*tg, began, until);
    }
    let waited = began.elapsed().as_micros() as u64;
    LEASE_US.fetch_add(waited, Relaxed);
    LEASE_MAX_US.fetch_max(waited, Relaxed);
    let kind = usize::from(held.iter().any(|(_, tg)| matches!(tg, Target::Submission(_))));
    WAIT_BY_KIND[kind].fetch_add(1, Relaxed);
    WAIT_US_BY_KIND[kind].fetch_add(waited, Relaxed);
    let woke = Instant::now();
    LAST_HELD.with(|l| {
        let mut l = l.borrow_mut();
        l.clear();
        l.extend(held.iter().map(|(id, tg)| (*id, matches!(tg, Target::Submission(_)), tg.reached())));
    });
    for (id, tg) in held {
        release(id, !tg.reached());
    }
    WAIT_PARTS_US[2].fetch_add(woke.elapsed().as_micros() as u64, Relaxed);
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

/// A failing title store hit a committed read-only page that nothing of ours
/// claims. Diagnostic only: the page is left exactly as it is (it is not ours
/// to restore), and the line names what it is so the owner of the read-only can
/// be found. Counted in the section line (`unclaimed_ro`).
fn note_unclaimed(at: usize) {
    if !is_readonly_commit(at) {
        return;
    }
    UNCLAIMED_RO.fetch_add(1, Relaxed);
    let n = UNCLAIMED_LOGGED.fetch_add(1, Relaxed);
    // Every one at first, a sample after: enough to name the leak, never a flood.
    if n >= 16 && !n.is_multiple_of(256) {
        return;
    }
    // SAFETY: plain data filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer of the right size.
    let queried = unsafe { VirtualQuery(at as *const _, &mut info, size_of_val(&info)) } != 0;
    let (state, kind, protect, region) =
        if queried { (info.State, info.Type, info.Protect, info.RegionSize) } else { (0, 0, 0, 0) };
    tracing::error!(
        at,
        page = crate::prot::page_of(at),
        state,
        kind,
        protect,
        region,
        holds = %crate::prot::describe(at),
        cover_run = matches!(inplace::cover(at, 1), Cover::Run(..)),
        "ARCH1 LEASE unclaimed read-only write fault: a title store hit a committed read-only page the protection arbiter holds for nobody; left as it is"
    );
}

/// A write fault at `at`: ask the protection arbiter who holds the page, wait
/// out the read leases (bounded), and say whether the store can retry.
///
/// PROT-OWNER: there is one answer, from one place. `Granted`: ours to give
/// back (`grant_rw`). `Deferred` with a lease: wait for its fence value, release
/// it, retry. `Deferred` with only a guard: the write watch owns the fault (it
/// opens the block and resumes). `Foreign`: read-only with no hold of ours, so
/// not ours to restore. `NotMapped`: not ours.
fn resolve(at: usize) -> bool {
    use crate::prot::{self, Write};
    let lease_at_entry = prot::lease_holds(at);
    let ro_at_entry = is_readonly_commit(at);
    if writable_now(at) {
        if !prot::lease_holds(at) {
            // A STALE fault: raised under a protection another thread's fault
            // (or a release) has lifted since. Retried, never passed on: passed
            // on, a lease can re-protect the page before the next handler looks
            // (run 20261204-065116: threads on one entry, crash).
            PASSED_ON[0].fetch_add(1, Relaxed);
            return true;
        }
        // Looked at again under the page's own lock: a hold taken between
        // the writable look and the lease look is a race (its read-only is
        // set with the hold), not a conflict; retried.
        if !prot::lease_conflict(at) {
            RACE_SRC[1].fetch_add(1, Relaxed);
            return true;
        }
        // An ownership CONFLICT: the arbiter holds the page for a lease and it
        // is writable (its read-only removed under the lease). Counted as a
        // bypass (the frame's judged samples FAIL), logged, then retried.
        BYPASSED.fetch_add(1, Relaxed);
        ORPHAN_PROTECTIONS.fetch_add(1, Relaxed);
        ORPHAN_SRC[2].fetch_add(1, Relaxed);
        passed_on(at, "conflict: leased and writable", lease_at_entry, ro_at_entry);
        return true;
    }
    // PROT-LAZY stage B: an idle page (a lease's leftover read-only, no hold)
    // goes back to its base under its lock, and the store retries.
    if prot::repair_idle(at) {
        return true;
    }
    match prot::can_write(at) {
        Write::Granted => {
            // Gives back a page whose holds are gone (idempotent when writable).
            prot::grant_rw(at);
            true
        }
        Write::NotMapped => {
            passed_on(at, "not mapped", lease_at_entry, ro_at_entry);
            false
        }
        Write::Foreign => {
            note_unclaimed(at);
            passed_on(at, "foreign", lease_at_entry, ro_at_entry);
            false
        }
        Write::Deferred(holds) => {
            if !holds.iter().any(|(kind, _)| *kind == prot::Kind::Lease) {
                // A guard's: the write watch opens it.
                passed_on(at, "guard only", lease_at_entry, ro_at_entry);
                return false;
            }
            // One deadline for the whole store (review P0-2): past it, every
            // lease hold left on the page is forced off, counted broken and as
            // an orphan (the frame's judged samples FAIL), and the store goes on.
            // Never give up while the page is leased.
            let until = Instant::now() + Duration::from_millis(2 * lease_ms() + 10);
            // The deadline log: every lease this store waited through.
            let mut through: Vec<(u64, bool, bool)> = Vec::new();
            let mut rounds = 0u32;
            loop {
                LAST_HELD.with(|l| l.borrow_mut().clear());
                fault(at);
                rounds += 1;
                LAST_HELD.with(|l| {
                    for &h in l.borrow().iter() {
                        if !through.iter().any(|x| x.0 == h.0) {
                            through.push(h);
                        }
                    }
                });
                if writable_now(at) {
                    return true;
                }
                // PROT-LAZY stage B: the last lease left the page idle.
                if prot::repair_idle(at) {
                    return true;
                }
                let holds = prot::holds_on(at);
                if holds.is_empty() {
                    // A lease was dropped and the page is still not writable: a
                    // hold outside the arbiter or a foreign read-only. Not ours.
                    note_unclaimed(at);
                    passed_on(at, "holds gone, still read-only", lease_at_entry, ro_at_entry);
                    return false;
                }
                if !holds.iter().any(|(kind, _)| *kind == prot::Kind::Lease) {
                    // Only a guard is left: the write watch opens it.
                    passed_on(at, "only a guard left", lease_at_entry, ro_at_entry);
                    return false;
                }
                if Instant::now() >= until {
                    let page = prot::page_of(at);
                    let _ = prot::drop_at(page, prot::PAGE, prot::Kind::Lease);
                    BROKEN_LEASES.fetch_add(1, Relaxed);
                    ORPHAN_PROTECTIONS.fetch_add(1, Relaxed);
                    ORPHAN_SRC[3].fetch_add(1, Relaxed);
                    tracing::error!(
                        page = format_args!("{page:#x}"),
                        rounds,
                        leases_waited_through = through.len(),
                        through = ?through,
                        holds_now = %prot::describe(at),
                        "ARCH1 LEASE forced off a page at the store's deadline (broken, diagnostic failure); through = (id, submission target, reached after its wait)"
                    );
                    return writable_now(at) || !prot::holds_on(at).iter().any(|(k, _)| *k == prot::Kind::Lease);
                }
                std::thread::sleep(Duration::from_micros(200));
            }
        }
    }
}

static HANDLER_SEEN: AtomicU64 = AtomicU64::new(0);
static PASSED_ON: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
static PASSED_LOGGED: AtomicU64 = AtomicU64::new(0);

/// TRACE (user, 2026-12-04: trace the handler's early returns before changing
/// the lease machinery): `resolve` passes a write fault on (returns "not
/// mine"). Counted per path; logged (rate-limited) with whether the arbiter
/// held the page for a lease at entry and now, and the page's protection at
/// entry and now, so a crash names the path that let it through.
fn passed_on(at: usize, path: &'static str, lease_at_entry: bool, ro_at_entry: bool) {
    let slot = match path {
        "writable at entry" => 0,
        "conflict: leased and writable" => 5,
        "not mapped" => 1,
        "foreign" => 2,
        "guard only" => 3,
        "holds gone, still read-only" => 4,
        _ => 5,
    };
    PASSED_ON[slot].fetch_add(1, Relaxed);
    let lease_now = crate::prot::lease_holds(at);
    let ro_now = is_readonly_commit(at);
    // The interesting ones: a lease involved now or at entry. A guard-only
    // pass-on is the write watch's normal traffic (counted, not logged: it
    // drowned the rate limit in run 20261204-070306).
    if !(lease_at_entry || lease_now) {
        return;
    }
    let n = PASSED_LOGGED.fetch_add(1, Relaxed);
    if n >= 48 && !n.is_multiple_of(256) {
        return;
    }
    tracing::error!(
        at = format_args!("{at:#x}"),
        path,
        lease_at_entry,
        lease_now,
        ro_at_entry,
        ro_now,
        holds = %crate::prot::describe(at),
        thread = ?std::thread::current().id(),
        "ARCH1 LEASE TRACE: the lease handler passed a write fault on"
    );
}

/// Per-path counts of faults the lease handler passed on, since the start.
pub(crate) fn passed_on_counts() -> [u64; 6] {
    std::array::from_fn(|i| PASSED_ON[i].load(Relaxed))
}

/// Whether the page at `addr` is committed and plain PAGE_READONLY.
fn is_readonly_commit(addr: usize) -> bool {
    // SAFETY: plain data filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer of the right size.
    let n = unsafe { VirtualQuery(addr as *const _, &mut info, size_of_val(&info)) };
    n != 0 && info.State == MEM_COMMIT && info.Protect == PAGE_READONLY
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
            HANDLER_SEEN.fetch_add(1, Relaxed);
            if resolve(r.ExceptionInformation[1]) {
                return EXCEPTION_CONTINUE_EXECUTION;
            }
        }
        // Still protected (or not ours): the write-watch handler (or the
        // default) owns it. Never replaces it.
        EXCEPTION_CONTINUE_SEARCH
    }
    // SAFETY: the handler only reads a fault record and our lease state.
    let h = unsafe { AddVectoredExceptionHandler(1, Some(on_lease)) };
    tracing::info!(installed = !h.is_null(), "ARCH1 LEASE TRACE: lease fault handler installed (ahead of the write watch)");
}

/// TRACE: write faults the lease handler saw, since the start.
pub(crate) fn handler_seen() -> u64 {
    HANDLER_SEEN.load(Relaxed)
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

/// Per-frame release/fault leak counters for the ARCH1 SECTION line, in this
/// order: (read-only write faults nothing claimed = `unclaimed_ro`, bases that
/// were read-only = `base_ro`, sweep restorations = `swept`). Swapped (reset)
/// each call. (Review P1-F: the old doc and the line's destructuring named
/// them lost_ro / restore_failed / unclaimed_ro, so the real unclaimed count
/// printed as lost_ro and unclaimed_ro was the sweep's, always 0.)
pub(crate) fn leak_stats() -> (u64, u64, u64) {
    let prot = crate::prot::stats();
    (UNCLAIMED_RO.swap(0, Relaxed), prot.4, prot.5)
}

/// The ARCH1 SECTION line's leak fields, each from its own slot of
/// [`leak_stats`] (review P1-F: the line destructured them in the wrong order,
/// so the real unclaimed count printed as `lost_ro` and `unclaimed_ro` was the
/// sweep's, always 0 in production). Swaps the counters.
pub(crate) fn leak_fields() -> String {
    let (unclaimed_ro, base_ro, swept) = leak_stats();
    format!("unclaimed_ro={unclaimed_ro} base_ro={base_ro} swept={swept}")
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
        t.page4.clear();
        // PROT-OWNER: a protected page's arbiter holds must go with the entry,
        // and the arbiter's own map is cleared by the test hook below.
        for (_, p) in std::mem::take(&mut t.prot) {
            let _ = crate::prot::drop_holds(&p.holds);
        }
        t.outcomes.clear();
        t.retiring.clear();
        t.releasing.clear();
        ACTIVE.store(0, Relaxed);
        LEASE_STALLS.store(0, Relaxed);
        LEASE_US.store(0, Relaxed);
        BROKEN_LEASES.store(0, Relaxed);
        CANARY_JUDGED.store(0, Relaxed);
        CANARY_JUDGED_DIVERGE.store(0, Relaxed);
        CANARY_FAILED.store(0, Relaxed);
        ORPHAN_PROTECTIONS.store(0, Relaxed);
        for c in &ORPHAN_SRC {
            c.store(0, Relaxed);
        }
        for c in &RACE_SRC {
            c.store(0, Relaxed);
        }
        BYPASSED.store(0, Relaxed);
        VIEWS_ADDED.store(0, Relaxed);
        HOST_WAITS.store(0, Relaxed);
        WATCH_HELD.store(0, Relaxed);
        UNCLAIMED_RO.store(0, Relaxed);
        UNCLAIMED_LOGGED.store(0, Relaxed);
        drop(t);
        crate::prot::reset_for_test();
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

    #[test]
    fn a_failed_acquisition_id_does_not_authorize_a_direct_read() {
        reset();
        enable(100);
        let views = Views::new();
        let handle = views.handle as usize;
        // Views::new registers only the section's second physical page.
        let failed = acquire_runs_test(handle, &[(0, 4)], 10);
        assert_ne!(failed, 0, "the failure still has a diagnostic ID");
        assert!(!active(failed));
        let live = acquire_runs_test(handle, &[(PAGE as u64, 4)], 10);
        assert!(active(live));
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY);
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY);
        abandon(live);
        assert!(!active(live));
        reset();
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
    fn resolve_claims_only_read_only_pages_it_owns() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let addr = views.second + 64;
        // A writable page with no lease hold: a stale fault, retried (the
        // store goes through); never counted as a conflict.
        let bypassed = BYPASSED.load(Relaxed);
        assert!(resolve(addr), "a stale fault is retried");
        assert_eq!(BYPASSED.load(Relaxed), bypassed, "MUST FAIL if a stale fault were counted as a conflict");
        // A writable page the arbiter holds for a lease: a CONFLICT, counted.
        let (_h, _) = crate::prot::hold(views.second, PAGE, crate::prot::Kind::Lease, 4343);
        let mut old = 0;
        // SAFETY: our own view: the lease's read-only removed under it.
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READWRITE, &mut old) };
        assert!(resolve(addr));
        assert_eq!(BYPASSED.load(Relaxed), bypassed + 1, "MUST FAIL if a leased writable page were taken for a stale fault");
        let _ = crate::prot::drop_at(views.second, PAGE, crate::prot::Kind::Lease);
        crate::prot::forget(views.second, PAGE);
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
        // Writable, never leased: a stale fault, retried; never a conflict.
        let before = BYPASSED.load(Relaxed);
        assert!(resolve(&local as *const u8 as usize), "a writable address is a stale fault, retried");
        assert_eq!(BYPASSED.load(Relaxed), before);
        // A lease held and released: the page is writable again: a store that
        // faulted before the release is a stale fault, retried, and no lease
        // hold is left, so it is never counted as a conflict.
        let views2 = Views::new();
        let id = acquire_test(views2.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        set_test_fence(Some(5));
        reap();
        assert_eq!(protect_of(views2.second), mem::PAGE_READWRITE, "the released page is writable");
        assert!(!crate::prot::lease_holds(views2.second), "MUST FAIL if the release left a lease hold");
        let before = BYPASSED.load(Relaxed);
        assert!(resolve(views2.second + 64), "a stale fault after the release is retried");
        assert_eq!(BYPASSED.load(Relaxed), before, "MUST FAIL if a released page were taken for a conflict");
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

    /// LAST LOOK (crashes 20261204-104642/-105414): the write watch's last
    /// look before giving a store up. A guard hold on a block the watch no
    /// longer counts as guarded (not protected, armed or opening) is stale: it
    /// is dropped and the store retried. A guard the watch still counts is
    /// kept. MUST FAIL if the stale hold were given up (the access violation)
    /// or a counted guard dropped.
    #[test]
    fn the_watchs_last_look_drops_only_a_guard_hold_it_no_longer_counts() {
        reset();
        let views = Views::new();
        let block = views.second / BLOCK;
        let addr = views.second + 32;
        // Counted by the watch: kept, the store is not taken from the watch.
        crate::watch::lease_test_guard(block, true);
        let _ = crate::prot::hold(views.second, crate::prot::PAGE, crate::prot::Kind::Guard, 5);
        assert!(!crate::watch::last_look(addr), "MUST FAIL if a guard the watch counts were dropped");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY);
        // No longer counted: stale, dropped, retried.
        crate::watch::lease_test_guard(block, false);
        let stale = crate::watch::LAST_LOOK[3].load(Relaxed);
        assert!(crate::watch::last_look(addr), "MUST FAIL if a stale guard hold were given up");
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE);
        assert_eq!(crate::watch::LAST_LOOK[3].load(Relaxed), stale + 1, "counted");
        // Leased: re-dispatched to the lease handler, nothing changed.
        let (l, _) = crate::prot::hold(views.second, crate::prot::PAGE, crate::prot::Kind::Lease, 6);
        assert!(crate::watch::last_look(addr));
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "a lease's read-only stays");
        crate::prot::drop_holds(&l);
        reset();
    }

    /// PROT-OWNER: a page read-only with no hold of the arbiter is another
    /// owner's, and is LEFT AS IT IS (the title's legitimate read-only pages
    /// must stay protected). A page a guard holds is the write watch's. Neither
    /// is restored or counted as an orphan any more. MUST FAIL if a foreign
    /// read-only page were given write access.
    #[test]
    fn a_foreign_read_only_page_is_not_ours_and_a_guarded_page_is_the_watchs() {
        reset();
        install_handler();
        let views = Views::new();
        let mut old = 0;
        // SAFETY: our own view, made read-only with no arbiter hold (as another
        // owner's protection looks).
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READONLY, &mut old) };
        let addr = views.second + 64;
        assert!(!resolve(addr), "MUST FAIL if a foreign read-only page were restored");
        assert_eq!(UNCLAIMED_RO.load(Relaxed), 1, "it is named, not restored");
        // PROT-LAZY-2 (review P1-F): the section line prints it as
        // unclaimed_ro. MUST FAIL with the old slot order (it printed the
        // sweep's count there, 0, and this one as lost_ro).
        let fields = leak_fields();
        assert!(fields.starts_with("unclaimed_ro=1 "), "MUST FAIL (P1-F): {fields}");
        assert_eq!(UNCLAIMED_RO.load(Relaxed), 0, "swapped per frame");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "left as it was");
        // A guard's hold: the write watch opens it, not us.
        unsafe { mem::VirtualProtect(views.second as *const _, PAGE, mem::PAGE_READWRITE, &mut old) };
        crate::watch::lease_test_guard(views.second / BLOCK, true);
        let _ = crate::prot::hold(views.second, crate::prot::PAGE, crate::prot::Kind::Guard, 99);
        assert!(!resolve(addr), "MUST FAIL if a guarded page were taken from the write watch");
        crate::watch::lease_test_guard(views.second / BLOCK, false);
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
        // The write watch's guard is a hold in the protection arbiter.
        let (guard, _old) = crate::prot::hold(views.first, PAGE, crate::prot::Kind::Guard, 7);
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY);
        set_test_fence(Some(5));
        reap();
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(
            protect_of(views.first),
            mem::PAGE_READONLY,
            "MUST FAIL if a guard-held page were given write access on the lease's release"
        );
        crate::prot::drop_holds(&guard);
        assert_eq!(protect_of(views.first), mem::PAGE_READWRITE, "the last hold gives the base back");
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "the other view's base is RW");
        reset();
    }

    /// Run 20261204-064104: two lease entries over one 4 KiB page (views at
    /// 4 KiB offsets), different owners; the entry the page index named goes,
    /// the other's hold stands. A store into the page must find the standing
    /// lease (by range), wait for its fence and go through. MUST FAIL (the test
    /// process dies 0xC0000005) with the single-entry page index.
    #[test]
    fn a_page_two_overlapping_entries_cover_is_found_after_one_goes() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let h = views.handle as usize;
        // The whole 64 KiB page read: the entry holds every sub-page.
        let a = acquire_test(h, PAGE as u64, PAGE as u64, 5, 0);
        assert_ne!(a, 0);
        // A second entry over the same page with another owner, keyed 4 KiB
        // further on, as view_mapped makes for a view mapped at a page offset.
        let later = views.first + crate::prot::PAGE;
        {
            let mut t = table();
            let (holds, _) = crate::prot::hold(later, K64 as usize - crate::prot::PAGE, crate::prot::Kind::Lease, 77);
            for page in (later..views.first + K64 as usize).step_by(crate::prot::PAGE) {
                t.page4.insert(page, later);
            }
            t.prot.insert(later, Protected { addr: later, len: K64 as usize - crate::prot::PAGE, holds, ids: vec![a], mask: u16::MAX, owner: 77, pending: 0, inflight: 0 });
        }
        // The later entry goes (its page-index entries with it).
        {
            let mut t = table();
            drop_pages(&mut t, a, &[later]);
        }
        // Drop_pages only drops an entry whose ids are all gone; force it.
        {
            let mut t = table();
            if let Some(p) = t.prot.remove(&later) {
                for page in (later..views.first + K64 as usize).step_by(crate::prot::PAGE) {
                    if t.page4.get(&page) == Some(&later) {
                        t.page4.remove(&page);
                    }
                }
                let _ = crate::prot::drop_holds(&p.holds);
            }
        }
        assert_eq!(protect_of(later), mem::PAGE_READONLY, "the first entry still holds the page");
        let target = later + 64;
        let t = std::thread::spawn(move || {
            // SAFETY: our own view page, leased read-only; the handler waits.
            unsafe { (target as *mut u8).write_volatile(9) };
        });
        std::thread::sleep(Duration::from_millis(100));
        set_test_fence(Some(5));
        t.join().unwrap();
        // SAFETY: our own view.
        assert_eq!(unsafe { *(target as *const u8) }, 9);
        assert_eq!(ORPHAN_PROTECTIONS.load(Relaxed), 0, "found by range: not an orphan");
        reset();
    }

    /// LEASE-SCOPE: a lease holds the 4 KiB pages its runs read, not the
    /// 64 KiB page around them nor the hull between runs. MUST FAIL with the
    /// old 64 KiB rounding (the next sub-page read-only).
    #[test]
    fn a_lease_holds_only_the_pages_its_runs_read() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let sub = crate::prot::PAGE;
        // Two runs in one 64 KiB page: sub-pages 0 and 3 (bytes inside each).
        let id = acquire_runs_test(views.handle as usize, &[(PAGE as u64 + 16, 32), (PAGE as u64 + 3 * sub as u64, 8)], 5);
        assert_ne!(id, 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY, "the read sub-page is held");
        assert_eq!(protect_of(views.first + 3 * sub), mem::PAGE_READONLY, "the second run's sub-page is held");
        assert_eq!(protect_of(views.first + sub), mem::PAGE_READWRITE, "MUST FAIL if the lease held the page between the runs");
        assert_eq!(protect_of(views.first + 8 * sub), mem::PAGE_READWRITE, "MUST FAIL if the lease rounded to 64 KiB");
        assert_eq!(protect_of(views.second + sub), mem::PAGE_READWRITE, "the same scope in every view");
        assert_eq!(protect_of(views.second + 3 * sub), mem::PAGE_READONLY, "the same scope in every view");
        set_test_fence(Some(5));
        reap();
        assert_eq!(protect_of(views.first), mem::PAGE_READWRITE);
        assert_eq!(protect_of(views.first + 3 * sub), mem::PAGE_READWRITE);
        reset();
    }

    /// LEASE-ACQUIRE OFF THE LOCK: a second lease joining an entry whose holds
    /// another acquire is still making (no table lock) does not return before
    /// the page is read-only. MUST FAIL without the in-flight wait (the joiner
    /// returns while the first acquire is parked before its holds).
    #[test]
    fn a_joiner_never_returns_before_the_entrys_holds_exist() {
        use std::sync::atomic::AtomicBool;
        use std::sync::Arc;
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let handle = views.handle as usize;
        let first = views.first;
        let returned = Arc::new(AtomicBool::new(false));
        let seen = Arc::new(AtomicU64::new(0));
        let (r2, s2) = (returned.clone(), seen.clone());
        let joiner: Arc<std::sync::Mutex<Option<std::thread::JoinHandle<()>>>> = Default::default();
        let j2 = joiner.clone();
        PHASE2_HOOK.with(|h| {
            *h.borrow_mut() = Some(Box::new(move || {
                let t = std::thread::spawn(move || {
                    let id = acquire_runs_test(handle, &[(PAGE as u64, 64)], 6);
                    assert_ne!(id, 0);
                    s2.store(protect_of(first) as u64, Relaxed);
                    r2.store(true, Relaxed);
                });
                *j2.lock().unwrap() = Some(t);
                // The first acquire is parked before its holds: the joiner
                // must still be waiting when it resumes.
                std::thread::sleep(std::time::Duration::from_millis(80));
            }));
        });
        let id = acquire_runs_test(handle, &[(PAGE as u64, 64)], 5);
        assert_ne!(id, 0);
        joiner.lock().unwrap().take().unwrap().join().unwrap();
        assert!(returned.load(Relaxed));
        assert_eq!(seen.load(Relaxed), mem::PAGE_READONLY as u64, "MUST FAIL if the joiner returned with the page writable");
        assert_eq!(protect_of(first), mem::PAGE_READONLY);
        set_test_fence(Some(6));
        reap();
        assert_eq!(protect_of(first), mem::PAGE_READWRITE);
        reset();
    }

    /// A lease hold the arbiter keeps for no live entry is recovered (the store
    /// goes through) and counted as an orphan, never left to crash. MUST FAIL
    /// (0xC0000005) without the orphan recovery.
    #[test]
    fn an_orphan_lease_hold_is_recovered_and_counted() {
        reset();
        enable(5000);
        let views = Views::new();
        let (_h, _) = crate::prot::hold(views.first, crate::prot::PAGE, crate::prot::Kind::Lease, 4242);
        ACTIVE.fetch_add(1, Relaxed);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY);
        let target = views.first + 8;
        std::thread::spawn(move || {
            // SAFETY: our own view page.
            unsafe { (target as *mut u8).write_volatile(3) };
        })
        .join()
        .unwrap();
        assert_eq!(ORPHAN_PROTECTIONS.load(Relaxed), 1, "MUST FAIL if the orphan was not counted");
        ACTIVE.fetch_sub(1, Relaxed);
        reset();
    }

    /// Orphan recovery drops ONLY the hold whose entry is gone: a lease hold
    /// on the same page whose owner is a live entry stays, and the page stays
    /// read-only (run 20261204-072821: 8211 orphans; the old recovery's
    /// drop_at took every lease hold on the page, a live one included).
    /// MUST FAIL with drop_at in the recovery.
    #[test]
    fn an_orphan_recovery_never_drops_a_live_entrys_hold() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        let live_owner = {
            let t = table();
            t.prot.values().next().expect("the lease made an entry").owner
        };
        // A page no entry covers, held by a gone owner and by the live entry's
        // owner (as a hold taken under the lease would be).
        // SAFETY: a fresh page of our own, outside every view.
        let page = unsafe {
            mem::VirtualAlloc(std::ptr::null(), crate::prot::PAGE, mem::MEM_RESERVE | mem::MEM_COMMIT, mem::PAGE_READWRITE)
        } as usize;
        assert_ne!(page, 0);
        assert!(
            !table().prot.range(..=page).any(|(_, e)| page < e.addr + e.len),
            "the page must be one no entry covers (else the test is vacuous)"
        );
        let (_gone, _) = crate::prot::hold(page, crate::prot::PAGE, crate::prot::Kind::Lease, 4242);
        let (live, _) = crate::prot::hold(page, crate::prot::PAGE, crate::prot::Kind::Lease, live_owner);
        assert!(fault(page + 8));
        let holds = crate::prot::holds_on(page);
        assert!(!holds.contains(&(crate::prot::Kind::Lease, 4242)), "the orphan's hold goes");
        assert!(
            holds.contains(&(crate::prot::Kind::Lease, live_owner)),
            "MUST FAIL if the recovery dropped a live entry's hold"
        );
        assert_eq!(protect_of(page), mem::PAGE_READONLY, "still read-only for the live owner");
        assert_eq!(ORPHAN_SRC[1].load(Relaxed), 1);
        let _ = crate::prot::drop_holds(&live);
        set_test_fence(Some(5));
        reap();
        reset();
    }

    /// ARCH1-LEASE-CRASH-1 (run 20261204-044908) under PROT-OWNER: a page
    /// another owner left read-only before the lease keeps that owner's
    /// protection after the release (the original protection stays intact
    /// beneath the hold), and it is that owner's, not ours: no sweep flags it,
    /// the fault path calls it foreign. The 044908 case proper (the owner gives
    /// the page back while the lease holds it) is
    /// `prot::tests::another_owners_change_under_a_hold_wins_over_the_base`.
    /// MUST FAIL if the release made the owner's page writable.
    #[test]
    fn a_release_never_leaves_a_page_read_only_with_no_hold() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        // A transient read-only on the first view before the lease.
        let mut old = 0;
        // SAFETY: our own view.
        unsafe { mem::VirtualProtect(views.first as *const _, PAGE, mem::PAGE_READONLY, &mut old) };
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        assert_eq!(protect_of(views.first), mem::PAGE_READONLY);
        set_test_fence(Some(5));
        reap();
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(
            protect_of(views.first),
            mem::PAGE_READONLY,
            "MUST FAIL if the release overrode the other owner's read-only"
        );
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "the other view's RW is its base");
        assert!(matches!(crate::prot::can_write(views.first), crate::prot::Write::Foreign), "the owner's, not ours");
        assert!(!crate::prot::self_check().contains(&(views.first / crate::prot::PAGE)), "not a leftover");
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
        // PROT-OWNER: the arbiter gives the page back even though the view
        // registry forgot it; no unowned read-only page is left behind.
        assert_eq!(protect_of(leased), mem::PAGE_READWRITE, "MUST FAIL if the release left the page read-only");
        assert_eq!(inplace::cover(leased, 1), Cover::None);
        // A page we held and gave back, then found read-only again with no
        // hold (another owner's transient protection, or a leak): the arbiter
        // gives it back to its base, because the title is trying to write it.
        let mut old = 0;
        // SAFETY: our own view.
        unsafe { mem::VirtualProtect(leased as *const _, PAGE, mem::PAGE_READONLY, &mut old) };
        assert!(resolve(leased + 64), "MUST FAIL if a page we held were left read-only by a foreign flip");
        assert_eq!(protect_of(leased), mem::PAGE_READWRITE, "given back to its base");
        // A never-leased address that is writable: a STALE fault (raised under
        // a protection lifted since), retried, counted stale, no bypass.
        let local = 0u8;
        let bypassed = BYPASSED.load(Relaxed);
        assert!(resolve(&local as *const u8 as usize));
        assert_eq!(BYPASSED.load(Relaxed), bypassed, "MUST FAIL if a stale fault were counted as a conflict");
        reset();
    }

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

    /// PROT-LAZY-2, review P1-C: `watch::writing` (the runtime's
    /// `kernel_will_write`) gives idle pages back AFTER `host_write` releases
    /// the leases on its range: at level 2 those releases leave the pages
    /// idle, and a wake before them left the destination read-only for the
    /// kernel's write (which fails, no fault: WT-A20). Shown with a real kernel
    /// copy into the page. MUST FAIL with the old order (wake, then host_write).
    #[test]
    fn writing_gives_back_the_pages_its_own_lease_releases_left_idle() {
        use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        reset();
        enable(5000);
        set_test_fence(Some(0));
        crate::prot::set_test_level(Some(2));
        let views = Views::new();
        let id = acquire_test(views.handle as usize, PAGE as u64, 4096, 5, 0);
        assert_ne!(id, 0);
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "leased");
        // The fence is reached: host_write's wait ends at once and the
        // release is a lazy one (stage B: the pages go idle).
        set_test_fence(Some(5));
        crate::watch::writing(views.second, 64);
        let after = protect_of(views.second);
        let src = [9u8; 64];
        let mut done = 0usize;
        // SAFETY: the kernel copies 64 bytes of ours into the view.
        let landed = unsafe {
            ReadProcessMemory(GetCurrentProcess(), src.as_ptr().cast(), views.second as *mut _, 64, &mut done) != 0
        };
        crate::prot::set_test_level(None);
        assert_eq!(after, mem::PAGE_READWRITE, "MUST FAIL (P1-C): writing() left its destination read-only");
        assert!(landed, "MUST FAIL (P1-C): the kernel's write failed on an idle page");
        reset();
    }

    /// PROT-LAZY-2 (review P2, older than PROT-LAZY): `host_write` waits for a
    /// lease that holds only a LATER 4 KiB sub-page of its 64 KiB view page.
    /// Before, it handed `fault` the entry's first page, which has no hold, so
    /// the write went ahead under the lease. Level >= 1 only (level 0 is
    /// today's). MUST FAIL with the old page list.
    #[test]
    fn host_write_waits_for_a_lease_on_a_later_sub_page() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        crate::prot::set_test_level(Some(1));
        let views = Views::new();
        // The section's second 4 KiB page of its 64 KiB page: sub-page 1.
        let id = acquire_test(views.handle as usize, PAGE as u64 + 4096, 4096, 5, 0);
        assert_ne!(id, 0);
        let sub = views.second + 4096;
        assert_eq!(protect_of(sub), mem::PAGE_READONLY, "sub-page 1 leased");
        assert!(crate::prot::lease_holds(sub));
        assert!(!crate::prot::lease_holds(views.second), "sub-page 0 is not");
        let waits = HOST_WAITS.load(Relaxed);
        let (tx, rx) = mpsc::channel();
        let t = std::thread::spawn(move || {
            crate::prot::set_test_level(Some(1));
            host_write(sub + 8, 64);
            tx.send(()).unwrap();
        });
        let waited = rx.recv_timeout(Duration::from_millis(300)).is_err();
        set_test_fence(Some(5));
        if waited {
            rx.recv_timeout(Duration::from_secs(5)).expect("the write goes once the fence is reached");
        }
        t.join().unwrap();
        crate::prot::set_test_level(None);
        assert!(waited, "MUST FAIL (P2): host_write did not wait for the lease on a later sub-page");
        assert!(HOST_WAITS.load(Relaxed) > waits);
        assert!(!crate::prot::lease_holds(sub), "released");
        reset();
    }

    /// UMA-POSITIVE-1 `VICTORY_UMAPOS_REAP`: the record-time reap releases
    /// exactly the leases whose fence is reached and says how many (the
    /// positive control the UMAPOS line prints). MUST FAIL if reap releases
    /// a lease before its fence, or reports a count that is not the releases.
    #[test]
    fn umapos_reap_releases_reached_leases_and_counts_them() {
        reset();
        enable(5000);
        set_test_fence(Some(0));
        let views = Views::new();
        let a = acquire_test(views.handle as usize, PAGE as u64, 4096, 3, 0);
        let b = acquire_test(views.handle as usize, PAGE as u64, 4096, 7, 0);
        assert!(a != 0 && b != 0);
        assert_eq!(reap(), 0, "MUST FAIL if a lease were released before its fence");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY);
        set_test_fence(Some(3));
        assert_eq!(reap(), 1, "one lease reached, one released");
        assert_eq!(protect_of(views.second), mem::PAGE_READONLY, "the other lease still holds the page");
        set_test_fence(Some(7));
        assert_eq!(reap(), 1);
        assert_eq!(ACTIVE.load(Relaxed), 0);
        assert_eq!(protect_of(views.second), mem::PAGE_READWRITE, "given back by the last release");
        assert_eq!(reap(), 0, "nothing left");
        reset();
    }
}
