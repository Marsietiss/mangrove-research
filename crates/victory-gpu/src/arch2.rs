//! ARCH-2: writer-aware 4 KiB guard parts for the 64 KiB guarded class.
//!
//! `VICTORY_ARCH2_PARTS=1` (launch, default 0 = the old whole-block path,
//! behaviour byte-identical). A title write fault opens only the faulted
//! 4 KiB part, keeps the other 15 read-only, and notes the dirty PARTS in the
//! journal so the refresh re-reads 4 KiB instead of 64 KiB. The mask equals
//! the writable parts, so re-reading it is correct (a store into an open part
//! during rest is caught by the conservative re-report; a store into a still
//! read-only part faults and opens that part).
//!
//! This module is the experiment's own instrumentation and correctness
//! canary. It adds no lock and no kernel call; with the switch off every
//! entry point returns at once after one cached look. The counters answer the
//! brief: faults/s by part, MB/s no longer copied, parts copied vs whole
//! blocks, guard re-arm cost, and a sampled canary that compares the full
//! 64 KiB of the copy against the title after a partial take (a mismatch in a
//! part NOT masked = a lost write, counted with its address).
//!
//! Reachability / vacuous zero (CONDUCTOR): every zero that could be read as
//! "safe" prints whether its observer ran. `canary divergences 0` with
//! `samples 0` is NO OBSERVATION, never safety; the canary's positive control
//! is a planted store to an unmasked part that MUST be counted (else VOID).

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// The experiment switch: off unless `VICTORY_ARCH2_PARTS=1` (read once).
pub(crate) fn on() -> bool {
    #[cfg(test)]
    {
        if let Some(v) = ARCH2_HERE.get() {
            return v;
        }
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_ARCH2_PARTS").is_some_and(|v| v == "1"))
}

#[cfg(test)]
thread_local! {
    /// Tests: the experiment on/off on this thread whatever the env says.
    static ARCH2_HERE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Tests: force the experiment on/off on this thread (`None`: the env).
#[cfg(test)]
pub(crate) fn test_on(v: Option<bool>) {
    ARCH2_HERE.with(|c| c.set(v));
}

/// ARCH2-VERFAST (`VICTORY_ARCH2_VERFAST=1`, off by default; off: no version
/// is kept or read, the snapshot path is as before): a shared block a copy found
/// clean is answered by one lock-free identity + version check while nothing
/// changed its backing since (`crate::watch::backing::VerCache`). Only with the
/// experiment on. With the canary on it stays on, and 1 in
/// [`verfast_check_every`] fast hits is re-checked against the locked snapshot
/// (`verfast_stale`, review P1-2); with the canary off its correctness is NOT
/// OBSERVED (the frame line says so).
pub(crate) fn verfast() -> bool {
    #[cfg(test)]
    {
        if let Some(v) = VERFAST_HERE.get() {
            return v;
        }
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| on() && std::env::var_os("VICTORY_ARCH2_VERFAST").is_some_and(|v| v == "1"))
}

#[cfg(test)]
thread_local! {
    static VERFAST_HERE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Tests: force ARCH2-VERFAST on/off on this thread (`None`: the env).
#[cfg(test)]
pub(crate) fn test_verfast(v: Option<bool>) {
    VERFAST_HERE.with(|c| c.set(v));
}

/// ARCH2-COPYFAST (`VICTORY_ARCH2_COPYFAST=1`, off by default; off: the copy
/// path takes the guards' lock exactly as before): the copy's consume reads the
/// physical backing's atomics without the guards' lock, and a range's dirty
/// blocks reuse the batch snapshot instead of taking the lock once more per
/// block. It needs [`verfast`] (the per-view (Key, version) slot is what proves
/// the view still shows the snapshot's backing). Only with the experiment on.
pub(crate) fn copyfast() -> bool {
    #[cfg(test)]
    {
        if let Some(v) = COPYFAST_HERE.get() {
            return v;
        }
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        on() && verfast() && std::env::var_os("VICTORY_ARCH2_COPYFAST").is_some_and(|v| v == "1")
    })
}

#[cfg(test)]
thread_local! {
    static COPYFAST_HERE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Tests: force ARCH2-COPYFAST on/off on this thread (`None`: the env).
#[cfg(test)]
pub(crate) fn test_copyfast(v: Option<bool>) {
    COPYFAST_HERE.with(|c| c.set(v));
}

/// ARCH2-COPYFAST counters: guard-lock takes the fast path answered itself:
/// a copy's consume, and the per-block snapshot the range's batch already took.
/// (`still_closed` keeps the lock: it is a view/exposure structure question.)
pub(crate) const CF_CONSUMED: usize = 0;
pub(crate) const CF_SNAPSHOT: usize = 1;
pub(crate) static COPYFAST_SAVED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Copy operations and their sizes: [shared (by part), legacy (whole)] x
/// [<=4 KiB, <=8 KiB, <=64 KiB, >64 KiB]. Evidence for the copy-cost hunt.
static COPY_OPS: [[AtomicU64; 4]; 2] = [const { [const { AtomicU64::new(0) }; 4] }; 2];

pub(crate) fn note_copyfast_saved(which: usize) {
    COPYFAST_SAVED[which].fetch_add(1, Relaxed);
}

pub(crate) fn note_copy_op(shared: bool, bytes: usize) {
    if !on() {
        return;
    }
    let bucket = match bytes {
        0..=4096 => 0,
        4097..=8192 => 1,
        8193..=65536 => 2,
        _ => 3,
    };
    COPY_OPS[usize::from(!shared)][bucket].fetch_add(1, Relaxed);
}

/// ARCH2-VERFAST counters: fast-path hits, then the misses by reason (the
/// block's view now shows another backing or none; the backing's version moved;
/// the identity/version pair was being republished while read; no clean
/// snapshot of this copy was kept for the block, or not for this range).
pub(crate) const VF_HIT: usize = 0;
pub(crate) const VF_IDENTITY: usize = 1;
pub(crate) const VF_VERSION: usize = 2;
pub(crate) const VF_SEQLOCK: usize = 3;
pub(crate) const VF_FIRST: usize = 4;
/// The canary's re-checks of fast hits: made, stale (the locked path owes a
/// block the fast path skipped while the slot still validates: a missed bump, a
/// correctness failure), raced (the version moved after the fast read).
pub(crate) const VF_CHECKED: usize = 5;
pub(crate) const VF_STALE: usize = 6;
pub(crate) const VF_RACED: usize = 7;
pub(crate) const VF_AGREE: usize = 8;
static VERFAST: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];
/// Since start (never swapped): agreements and stales, so a stale in any
/// frame stays in the last line a check arm reads.
static VERFAST_TOTAL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

pub(crate) fn note_verfast(which: usize) {
    use std::sync::atomic::Ordering::Release;

    let ordering = match which {
        VF_AGREE => {
            VERFAST_TOTAL[0].fetch_add(1, Relaxed);
            Release
        }
        VF_STALE => {
            VERFAST_TOTAL[1].fetch_add(1, Relaxed);
            Release
        }
        _ => Relaxed,
    };
    VERFAST[which].fetch_add(1, ordering);
}

/// Parse `VICTORY_ARCH2_VERFAST_CHECK_EVERY`: a positive N re-checks 1 in N fast
/// hits, `0` none (correctness NOT OBSERVED, said in the frame line), unset or
/// unparseable the default 16. Pure, as [`parse_canary_rate`].
fn parse_check_every(v: Option<String>) -> u64 {
    v.and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(16)
}

/// ARCH2-VERFAST canary: 1 in N fast hits is re-checked under the lock. Only
/// with the canary on ([`canary_rate`] != 0); 0 with it off.
pub(crate) fn verfast_check_every() -> u64 {
    if canary_rate() == 0 {
        return 0;
    }
    #[cfg(test)]
    {
        if let Some(n) = CHECK_EVERY_HERE.get() {
            return n;
        }
    }
    static N: OnceLock<u64> = OnceLock::new();
    *N.get_or_init(|| parse_check_every(std::env::var("VICTORY_ARCH2_VERFAST_CHECK_EVERY").ok()))
}

/// Whether this fast hit is the 1 in N the canary re-checks.
pub(crate) fn verfast_check_now() -> bool {
    let n = verfast_check_every();
    if n == 0 {
        return false;
    }
    static TICK: AtomicU64 = AtomicU64::new(0);
    TICK.fetch_add(1, Relaxed) % n == 0
}

#[cfg(test)]
thread_local! {
    static CHECK_EVERY_HERE: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// Tests: force the verfast re-check rate on this thread (`None`: the env).
#[cfg(test)]
pub(crate) fn test_verfast_check_every(n: Option<u64>) {
    CHECK_EVERY_HERE.with(|c| c.set(n));
}

/// The fault budget: a block that takes this many distinct part-faults in one
/// rest window escalates to today's whole-block open + WHOLE note (the cost
/// bound, refute B P1-4/P1-5). `VICTORY_ARCH2_K`, default 2, minimum 1.
pub(crate) fn k() -> u8 {
    static K: OnceLock<u8> = OnceLock::new();
    *K.get_or_init(|| {
        std::env::var("VICTORY_ARCH2_K").ok().and_then(|v| v.trim().parse().ok()).filter(|&k: &u8| k >= 1).unwrap_or(2)
    })
}

/// Parse `VICTORY_ARCH2_CANARY`: `0` fully disables sampling (the canary-off
/// control arm for creditable ms), a positive N samples 1 in N, unset or
/// unparseable falls back to the default 64. (The old `.filter(n >= 1)` dropped
/// 0 and silently re-enabled 64: the off switch did not work.) Pure, so the
/// off switch is tested without a process-global env/OnceLock race.
fn parse_canary_rate(v: Option<String>) -> u64 {
    match v.and_then(|v| v.trim().parse::<u64>().ok()) {
        Some(0) => 0,
        Some(n) => n,
        None => 64,
    }
}

/// The canary sample rate: 1 in N partial takes is compared full against the
/// title. `VICTORY_ARCH2_CANARY`, default 64 when the experiment is on, 0 =
/// off. A run with the canary off reports NO OBSERVATION for divergences.
pub(crate) fn canary_rate() -> u64 {
    #[cfg(test)]
    {
        if let Some(n) = CANARY_HERE.get() {
            return n;
        }
    }
    static N: OnceLock<u64> = OnceLock::new();
    *N.get_or_init(|| {
        if !on() {
            return 0;
        }
        parse_canary_rate(std::env::var("VICTORY_ARCH2_CANARY").ok())
    })
}

#[cfg(test)]
thread_local! {
    static CANARY_HERE: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// Tests: force the canary sample rate on this thread (`None`: the env).
#[cfg(test)]
pub(crate) fn test_canary_rate(n: Option<u64>) {
    CANARY_HERE.with(|c| c.set(n));
}

// --- counters (relaxed: counts only, no ordering owed) ---
static PART_FAULTS: AtomicU64 = AtomicU64::new(0);
static ESCALATIONS: AtomicU64 = AtomicU64::new(0);
static REFUSALS: AtomicU64 = AtomicU64::new(0);
/// FULL-ARCH (PROT-OWNER composition): part protection through the arbiter:
/// [part opens made writable, part opens not writable (hold put back), parts
/// skipped because a read lease held them, part re-arms held, re-arms failed].
static PART_ARB: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

/// FULL-ARCH: one ARCH-2 part protection change, made through the protection
/// arbiter (`crate::prot`). `rearm`: a re-arm (`ok` = every page held) or an
/// open (`ok` = writable now; an open refused before asking, because a read
/// lease held the part, is `rearm = false, ok = false` from the lease check and
/// counted by [`note_part_lease_skip`]).
pub(crate) fn note_part_arbiter(rearm: bool, ok: bool) {
    if !on() {
        return;
    }
    let i = match (rearm, ok) {
        (false, true) => 0,
        (false, false) => 1,
        (true, true) => 3,
        (true, false) => 4,
    };
    PART_ARB[i].fetch_add(1, Relaxed);
}

/// FULL-ARCH: a part fault on a page a read lease holds went to the whole-block
/// path without asking the arbiter for the part.
pub(crate) fn note_part_lease_skip() {
    if on() {
        PART_ARB[2].fetch_add(1, Relaxed);
    }
}
/// Distinct faulting 4 KiB parts per finalized block: [1, 2-3, 4-7, 8-16].
static HIST: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static FINALIZED: AtomicU64 = AtomicU64::new(0);
static REARM_NS: AtomicU64 = AtomicU64::new(0);
static REARM_N: AtomicU64 = AtomicU64::new(0);
/// Bytes the part cut no longer re-reads (guard population), and the takes.
static BYTES_SAVED: AtomicU64 = AtomicU64::new(0);
static PARTS_COPIED: AtomicU64 = AtomicU64::new(0);
static PART_BLOCKS: AtomicU64 = AtomicU64::new(0);
static WHOLE_BLOCKS: AtomicU64 = AtomicU64::new(0);
/// The canary.
static CANARY_SAMPLES: AtomicU64 = AtomicU64::new(0);
static CANARY_DIVERGE: AtomicU64 = AtomicU64::new(0);
static CANARY_MASKDIFF: AtomicU64 = AtomicU64::new(0);
static CANARY_SKIP: AtomicU64 = AtomicU64::new(0);
static CANARY_UNJUDGED: AtomicU64 = AtomicU64::new(0);
static FRAME: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

#[derive(Clone, Copy)]
pub(crate) enum Cost {
    Open,
    Rearm,
    FaultGeneration,
    TakeGeneration,
    SharedCopy,
    LegacyCopy,
    FaultLock,
    TakeLock,
    Contention,
    Alias,
    Views,
    Fault,
    Refault,
    Hot,
    Cooled,
    Whole,
    /// ARCH2-EPOCH: the one title read of a block that materializes its snapshot
    /// for the open synchronization epoch.
    EpochRead,
    Count,
}

static COST: [[AtomicU64; 2]; Cost::Count as usize] =
    [const { [const { AtomicU64::new(0) }; 2] }; Cost::Count as usize];

pub(crate) fn count(stage: Cost, n: u64) {
    COST[stage as usize][0].fetch_add(n, Relaxed);
}

pub(crate) fn spent(stage: Cost, began: Instant) {
    let ns = began.elapsed().as_nanos() as u64;
    count(stage, 1);
    COST[stage as usize][1].fetch_add(ns, Relaxed);
}

pub(crate) struct Timed(Cost, Instant);

impl Timed {
    pub(crate) fn new(stage: Cost) -> Self {
        Self(stage, Instant::now())
    }
}

impl Drop for Timed {
    fn drop(&mut self) {
        spent(self.0, self.1);
    }
}

fn cost_line(frame: u64) {
    static AT: Mutex<Option<Instant>> = Mutex::new(None);
    let now = Instant::now();
    let elapsed = AT.lock().unwrap_or_else(|e| e.into_inner()).replace(now)
        .map_or(0.0, |at| (now - at).as_secs_f64());
    let [open, rearm, fg, tg, shared, legacy, fl, tl, wait, alias, views, fault, refault, hot, cooled, whole, epoch_read] =
        COST.each_ref().map(|stage| [stage[0].swap(0, Relaxed), stage[1].swap(0, Relaxed) / 1000]);
    let pair = |[calls, us]: [u64; 2]| format!("{calls}/{us}");
    let rate = if elapsed > 0.0 { fault[0] as f64 / elapsed } else { 0.0 };
    let [epochs, mat, reuse, max, invalid, whole_copies, staged, gave_up] =
        EPOCH.each_ref().map(|c| c.swap(0, Relaxed));
    let ops = COPY_OPS.each_ref().map(|b| b.each_ref().map(|c| c.swap(0, Relaxed)));
    let saved = COPYFAST_SAVED.each_ref().map(|c| c.swap(0, Relaxed));
    let hist = |[a, b, c, d]: [u64; 4]| format!("<=4K {a} 4-8K {b} 8-64K {c} >64K {d}");
    let per = |n: u64| if epochs == 0 { 0.0 } else { n as f64 / epochs as f64 };
    // ARCH2-EPOCH (CONDUCTOR vacuous zero): no epochs means no observer ran, and
    // the materialization/reuse counts are NO OBSERVATION, never a clean bill.
    let observed = if epochs == 0 { " NO OBSERVATION (0 epochs)" } else { "" };
    tracing::info!(
        target: "victory_gpu::host",
        "ARCH2 cost frame {frame} (calls/us): protect open {} re-arm {}; generation fault {} take {}; copy shared {} legacy {}; guards acquire fault {} take {}, contended {}; alias walks {} visited {}; faults {} ({rate:.0}/s), re-fault <=8ms {}, kept-hot parts {}, cooled parts {}, whole-fallback blocks {}; epoch read {}{}: epochs {epochs}, materializations {mat} ({:.1}/epoch), reuses {reuse} ({:.1}/epoch), max copies of one block in one epoch {max}, invalidations {invalid}, fill waits gave up {gave_up}, whole-block copies {whole_copies}, staged bytes {staged}; copy ops shared {} legacy {}; lock-free consume {}, batched snapshots {}",
        pair(open), pair(rearm), pair(fg), pair(tg), pair(shared), pair(legacy), pair(fl), pair(tl), pair(wait), pair(alias), views[0],
        fault[0], refault[0], hot[0], cooled[0], whole[0], pair(epoch_read), observed,
        per(mat), per(reuse),
        hist(ops[0]), hist(ops[1]), saved[CF_CONSUMED], saved[CF_SNAPSHOT],
    );
    crate::watch::epoch::diff_report(frame);
    lock_sites_line(frame);
    if verfast() {
        let [hits, identity, version, seqlock, first, checked, stale, raced, agree] =
            VERFAST.each_ref().map(|c| c.swap(0, std::sync::atomic::Ordering::Acquire));
        // Vacuous zero (CONDUCTOR): no asks at all means the fast path was never
        // consulted this frame (NO OBSERVATION), not that every block was dirty.
        let observed = if hits + identity + version + seqlock + first == 0 { " NO OBSERVATION (0 asks)" } else { "" };
        // Only re-checks with a stable hit stamp count as evidence.
        let every = verfast_check_every();
        let judged = agree + stale;
        let verdict = if every == 0 {
            " correctness NOT OBSERVED (canary off)".to_string()
        } else if stale != 0 {
            format!(" CORRECTNESS FAILURE: {stale} stale fast hits")
        } else if judged == 0 {
            " NOT REACHED (correctness NOT EXERCISED: 0 judged re-checks)".to_string()
        } else {
            String::new()
        };
        let total_agree = VERFAST_TOTAL[0].load(Relaxed);
        let total_stale = VERFAST_TOTAL[1].load(Relaxed);
        tracing::info!(target: "victory_gpu::host", "ARCH2 verfast frame {frame}: fast-path hits {hits}, misses identity {identity} version {version} seqlock retry {seqlock} first sight {first}{observed}; canary re-checks 1 in {every}: checked {checked} verfast_stale {stale} raced {raced} judged {judged} (since start: verfast_stale {total_stale} among {} re-checks){verdict}", total_agree + total_stale);
    }
    let skipped = BATCH_SKIP.swap(0, Relaxed);
    let [checked_clean, checked_dirty] = BATCH_CANARY.each_ref().map(|count| count.swap(0, Relaxed));
    let [bad_clean, bad_dirty] = BATCH_DIVERGED.each_ref().map(|count| count.swap(0, Relaxed));
    let [calls, blocks] = BATCH_TAKES.each_ref().map(|count| count.swap(0, Relaxed));
    let refreshed = BATCH_REFRESH.swap(0, Relaxed);
    if calls != 0 || refreshed != 0 || skipped != 0 || saved[CF_SNAPSHOT] != 0 || checked_clean != 0 || checked_dirty != 0 {
        let [clean_control, dirty_control] = BATCH_CONTROL.each_ref().map(|count| match count.load(Relaxed) {
            2 => "caught",
            3 => "missed",
            _ => "pending",
        });
        tracing::info!(target: "victory_gpu::host", "ARCH2 batch frame {frame}: batches {calls}, blocks {blocks}, re-snapshotted {refreshed}, clean shared blocks skipped after one batched snapshot {skipped}; judged clean skips {checked_clean}, judged carried COPYFAST snapshots {checked_dirty}; divergent parts clean {bad_clean}, carried {bad_dirty}; controls clean {clean_control}, carried {dirty_control}");
    }
    let [landed, dropped] = LAZY_RW.each_ref().map(|c| c.swap(0, Relaxed));
    // (Zero with VICTORY_LAZY_LAND unset is no observer, not safety; the
    // switch is read from the run's env.txt, not asked here: `lazy::on` installs.)
    tracing::info!(
        target: "victory_gpu::host",
        "ARCH2 lazy frame {frame}: pages made read-write by the lazy landing inside blocks the watch holds read-only: landed {landed}, dropped {dropped}"
    );
}

/// ARCH2-LAZY witness: [landed ahead, dropped] pages the lazy landing made
/// read-write in blocks `crate::watch` holds read-only (it is never told).
static LAZY_RW: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

static BATCH_SKIP: AtomicU64 = AtomicU64::new(0);
static BATCH_CANARY: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static BATCH_DIVERGED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static BATCH_CONTROL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static BATCH_TAKES: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

static BATCH_REFRESH: AtomicU64 = AtomicU64::new(0);

pub(crate) fn note_batch_refresh() {
    BATCH_REFRESH.fetch_add(1, Relaxed);
}

pub(crate) fn note_batch_take(blocks: usize) {
    BATCH_TAKES[0].fetch_add(1, Relaxed);
    BATCH_TAKES[1].fetch_add(blocks as u64, Relaxed);
}

/// Schedule one planted comparison for each batch arm per process.
pub(crate) fn note_batch_canary(carried: bool, diverged: u16) -> bool {
    let arm = usize::from(carried);
    BATCH_CANARY[arm].fetch_add(1, Relaxed);
    BATCH_DIVERGED[arm].fetch_add(u64::from(diverged.count_ones()), Relaxed);
    BATCH_CONTROL[arm].compare_exchange(0, 1, Relaxed, Relaxed).is_ok()
}

pub(crate) fn note_batch_control(carried: bool, block: usize, part: usize, caught: bool) {
    BATCH_CONTROL[usize::from(carried)].store(if caught { 2 } else { 3 }, Relaxed);
    let arm = if carried { "carried COPYFAST" } else { "clean skip" };
    let verdict = if caught { "CAUGHT" } else { "MISSED" };
    tracing::info!(target: "victory_gpu::host", "ARCH2 batch byte control {arm}: {verdict} planted stale part {part} in block {:#x}", block * crate::watch::PAGE);
}

/// ARCH2-BATCH: a shared block found clean by the batched snapshot, skipped.
pub(crate) fn note_batch_skip() {
    BATCH_SKIP.fetch_add(1, Relaxed);
}

pub(crate) fn note_lazy_rw(which: usize, pages: u64) {
    LAZY_RW[which].fetch_add(pages, Relaxed);
}

// --- ARCH2-EPOCH: transfer scheduling by synchronization epoch ---
/// Index into [`EPOCH`]: the epochs begun this frame (the submissions whose
/// preparing opened one). Zero means the observer never ran.
pub(crate) const E_EPOCHS: usize = 0;
/// Materializations: the one title read of a block for an epoch.
pub(crate) const E_MAT: usize = 1;
/// Reuses: a take served from a snapshot another take of the same epoch made.
pub(crate) const E_REUSE: usize = 2;
/// The most materializations of one physical backing within one epoch. The
/// design's witness: 1. Above 1 only when a tracked write dropped the snapshot
/// mid-epoch (`invalidations`) or a fill wait gave up.
pub(crate) const E_MAX: usize = 3;
/// Snapshots dropped by a tracked write inside their own epoch.
pub(crate) const E_INVALID: usize = 4;
/// Whole 64 KiB blocks delivered to copies this frame (staged or read direct).
pub(crate) const E_WHOLE: usize = 5;
/// Bytes delivered from a snapshot instead of read from title memory.
pub(crate) const E_STAGED: usize = 6;
/// Fill waits that gave up and read title memory themselves (a second copy).
pub(crate) const E_GAVEUP: usize = 7;
static EPOCH: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

pub(crate) fn note_epoch(which: usize, n: u64) {
    EPOCH[which].fetch_add(n, Relaxed);
}

pub(crate) fn note_epoch_max(n: u64) {
    EPOCH[E_MAX].fetch_max(n, Relaxed);
}

pub(crate) fn note_wait_gave_up() {
    EPOCH[E_GAVEUP].fetch_add(1, Relaxed);
}

/// A delivery of `[from, to)` to a copy: the whole 64 KiB blocks it holds.
/// Counted at the read sites, staged or not, so the whole-block copy count is
/// the transfer the frame made, not the guard's report of it.
pub(crate) fn note_copied(from: usize, to: usize) {
    if !on() {
        return;
    }
    const BLOCK: usize = 64 << 10;
    let whole = (to / BLOCK).saturating_sub(from.div_ceil(BLOCK));
    if whole != 0 {
        EPOCH[E_WHOLE].fetch_add(whole as u64, Relaxed);
    }
}

/// Contiguous 4 KiB runs, relative to a 64 KiB block.
pub(crate) fn runs(mut mask: u16) -> impl Iterator<Item = (usize, usize)> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let first = mask.trailing_zeros();
        let len = (mask >> first).trailing_ones();
        mask &= !((((1u32 << len) - 1) << first) as u16);
        Some((first as usize, len as usize))
    })
}
pub(crate) fn note_taken(shared: bool, bytes: usize) {
    FRAME[usize::from(!shared)].fetch_add(bytes as u64, Relaxed);
}

pub(crate) fn note_view_lookup() {
    FRAME[2].fetch_add(1, Relaxed);
}

pub(crate) fn note_backing_rearm() {
    FRAME[3].fetch_add(1, Relaxed);
}

pub(crate) fn note_unjudged(parts: u16) {
    let count = u64::from(parts.count_ones());
    CANARY_UNJUDGED.fetch_add(count, Relaxed);
    FRAME[4].fetch_add(count, Relaxed);
}

pub(crate) fn frame_line(frame: u64) {
    if on() {
        let [shared, unshared, lookups, rearms, unjudged] = FRAME.each_ref().map(|count| count.swap(0, Relaxed));
        tracing::info!(
            target: "victory_gpu::host",
            "arch2 frame {frame}: {shared} shared bytes, {unshared} unshared bytes, {lookups} view lookups, {rearms} view re-arms, {unjudged} unjudged parts"
        );
        cost_line(frame);
        report();
    }
}
/// The last divergences (address, the non-mask parts that differed), capped.
static DIVERGED: Mutex<Vec<(usize, u16)>> = Mutex::new(Vec::new());
/// A positive control fired (a planted unmasked store the canary caught).
static CANARY_CONTROL: AtomicU64 = AtomicU64::new(0);
/// Blocks the canary caught losing a write and fell back to the whole-block
/// re-read (the writer class that does not fault). Counted apart from the
/// divergences: a fallback repairs the loss, so the part cut's prize is kept for
/// every block that never diverged.
static CANARY_FALLBACK: AtomicU64 = AtomicU64::new(0);
/// ARCH2-FIX-2: the writer classes, counted AT the write site (the guarded
/// blocks each whole-opened or masked), so attribution is measured, not guessed.
/// Index: 0 ours (`writing`/`kernel_will_write`, incl. copy-back/landing through
/// `copy_mapped`), 1 file (`kernel_writing`, ReadFile/fread), 2 pages
/// (`title_memory_written` pages=true, DirectStorage/XMem physical-page puts),
/// 3 beside (`beside_parts`, a store through our own never-guarded view).
static WRITERS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
pub(crate) const W_OURS: usize = 0;
pub(crate) const W_FILE: usize = 1;
pub(crate) const W_PAGES: usize = 2;
pub(crate) const W_BESIDE: usize = 3;

static START: OnceLock<Instant> = OnceLock::new();
fn start() -> &'static Instant {
    START.get_or_init(Instant::now)
}

/// A title write fault opened one 4 KiB part (the exact faulting address is
/// known). `mask` is the block's dirty-part mask AFTER this fault; the
/// distinct faulting parts are its bits (a same-value store faults too and is
/// counted, refute B P1-3). Called under the guards' lock.
pub(crate) fn note_part_fault() {
    if !on() {
        return;
    }
    PART_FAULTS.fetch_add(1, Relaxed);
}

/// A block fell back to the whole-block open: the fault budget was spent
/// (escalation) or the part could not be opened (error 87 / title protection /
/// concurrent opening). `escalated` tells the budget case from the refusal.
pub(crate) fn note_whole_fallback(escalated: bool) {
    if !on() {
        return;
    }
    if escalated {
        ESCALATIONS.fetch_add(1, Relaxed);
    } else {
        REFUSALS.fetch_add(1, Relaxed);
    }
}

/// A directly-faulted block's window ended (re-armed or escalated): bucket its
/// distinct faulting parts. This is the S0 fault histogram, taken at the
/// FAULT, not at the judge (refute B P1-3).
pub(crate) fn note_finalize(mask: u16) {
    if !on() || mask == 0 {
        return;
    }
    let n = mask.count_ones();
    let bucket = match n {
        1 => 0,
        2..=3 => 1,
        4..=7 => 2,
        _ => 3,
    };
    HIST[bucket].fetch_add(1, Relaxed);
    FINALIZED.fetch_add(1, Relaxed);
}

/// A guard re-arm (the open parts made read-only again), timed.
pub(crate) fn note_rearm(ns: u64) {
    if !on() {
        return;
    }
    REARM_NS.fetch_add(ns, Relaxed);
    REARM_N.fetch_add(1, Relaxed);
}

/// The guard reported a block with `mask` (the parts to re-read). WHOLE = a
/// whole 64 KiB re-read; otherwise the part cut saves the unmasked bytes.
/// Fed from the guard asking, so it counts the GUARDED population only.
pub(crate) fn note_guard_report(mask: u16) {
    if !on() {
        return;
    }
    const PART: u64 = 4096;
    if mask == u16::MAX {
        WHOLE_BLOCKS.fetch_add(1, Relaxed);
    } else if mask != 0 {
        let n = mask.count_ones() as u64;
        PART_BLOCKS.fetch_add(1, Relaxed);
        PARTS_COPIED.fetch_add(n, Relaxed);
        BYTES_SAVED.fetch_add((16 - n) * PART, Relaxed);
    }
}

/// The canary sampled one partial take: `diverged` are the NON-mask parts
/// where the copy differs from the title (a lost write), `maskdiff` the mask
/// parts that differ (a concurrent store, caught by the next asking, not a
/// loss). `addr` is the title page address.
pub(crate) fn canary_result(addr: usize, diverged: u16, maskdiff: u16) {
    if !on() {
        return;
    }
    CANARY_SAMPLES.fetch_add(1, Relaxed);
    if diverged != 0 {
        CANARY_DIVERGE.fetch_add(diverged.count_ones() as u64, Relaxed);
        if let Ok(mut v) = DIVERGED.lock() {
            if v.len() < 64 {
                v.push((addr, diverged));
            }
        }
    }
    if maskdiff != 0 {
        CANARY_MASKDIFF.fetch_add(maskdiff.count_ones() as u64, Relaxed);
    }
    // The positive control: the comparator observed a difference (a lost write
    // or a concurrent store). A run whose canary never fires this while taking
    // partial copies has an observer that may be blind, not a clean bill.
    if diverged != 0 || maskdiff != 0 {
        CANARY_CONTROL.fetch_add(1, Relaxed);
    }
}

/// The canary caught a block losing a title write in a still-read-only part and
/// fell it back to the whole-block re-read (`watch::arch2_fallback_whole`).
/// Canary parts that differed where the write watch had seen a store since
/// the last asking (reclassified as concurrent stores, not losses).
static CANARY_WW: AtomicU64 = AtomicU64::new(0);

pub(crate) fn note_canary_ww(n: u64) {
    CANARY_WW.fetch_add(n, Relaxed);
}

static CANARY_LATER_NOTE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn note_canary_later_note(n: u64) {
    CANARY_LATER_NOTE.fetch_add(n, Relaxed);
}

pub(crate) fn note_canary_fallback() {
    if on() {
        CANARY_FALLBACK.fetch_add(1, Relaxed);
    }
}

/// ARCH2-FIX-2: a told writer (`class`, one of `W_*`) whole-opened or masked
/// `n` guarded blocks at its write site. Counted so the run attributes the
/// whole-open races to the writers that cause them (measured, not guessed).
pub(crate) fn note_writer(class: usize, n: u64) {
    if on() && n != 0 && class < WRITERS.len() {
        WRITERS[class].fetch_add(n, Relaxed);
    }
}

/// A partial take the canary did NOT compare (a pending shader range or a
/// recent landing there: a divergence would be a card write, not a lost title
/// write). Counted so a zero divergence with everything skipped is NO
/// OBSERVATION, not safety.
pub(crate) fn canary_skip() {
    if on() {
        CANARY_SKIP.fetch_add(1, Relaxed);
    }
}

/// Whether the canary should sample this take (1 in N). A cheap counter.
pub(crate) fn canary_sample_now() -> bool {
    let n = canary_rate();
    if n == 0 {
        return false;
    }
    static TICK: AtomicU64 = AtomicU64::new(0);
    TICK.fetch_add(1, Relaxed) % n == 0
}

static LAST_REPORT: OnceLock<Mutex<Instant>> = OnceLock::new();

/// The report line, at most once a second, from the refresh path (so it is
/// reached exactly when the guarded population is copied). Target
/// `victory_gpu::host` (the launcher whitelists it). With the switch off this
/// is never called.
pub(crate) fn report() {
    if !on() {
        return;
    }
    let last = LAST_REPORT.get_or_init(|| Mutex::new(Instant::now()));
    let Ok(mut last) = last.lock() else { return };
    if last.elapsed().as_secs() < 1 {
        return;
    }
    *last = Instant::now();
    let secs = start().elapsed().as_secs_f64().max(0.001);
    let pf = PART_FAULTS.load(Relaxed);
    let fin = FINALIZED.load(Relaxed);
    let samples = CANARY_SAMPLES.load(Relaxed);
    let diverge = CANARY_DIVERGE.load(Relaxed);
    let skip = CANARY_SKIP.load(Relaxed);
    let rn = REARM_N.load(Relaxed);
    let rearm_avg = if rn == 0 { 0 } else { REARM_NS.load(Relaxed) / rn };
    let saved_mb_s = BYTES_SAVED.load(Relaxed) as f64 / secs / 1e6;
    let hist = [HIST[0].load(Relaxed), HIST[1].load(Relaxed), HIST[2].load(Relaxed), HIST[3].load(Relaxed)];
    let addrs: Vec<String> = DIVERGED.lock().map(|v| v.iter().take(8).map(|&(a, m)| format!("{a:#x}:{m:#06x}")).collect()).unwrap_or_default();
    let fell = CANARY_FALLBACK.load(Relaxed);
    let unjudged = CANARY_UNJUDGED.load(Relaxed);
    let later_notes = CANARY_LATER_NOTE.load(Relaxed);
    let canary_zero = if samples == 0 {
        format!("NO OBSERVATION (0 samples, {skip} skipped, canary rate {})", canary_rate())
    } else if diverge == 0 {
        format!("0 among {samples} samples ({skip} skipped, control {}, whole-fallback {fell}, write-watch-set parts {}, journal-advanced parts {later_notes})", CANARY_CONTROL.load(Relaxed), CANARY_WW.load(Relaxed))
    } else {
        format!("{diverge} among {samples} samples ({skip} skipped, whole-fallback {fell}, write-watch-set parts {}, journal-advanced parts {later_notes}) [{}]", CANARY_WW.load(Relaxed), addrs.join(" "))
    };
    let writers = format!(
        "writers [ours:{} file:{} pages:{} beside:{}]",
        WRITERS[W_OURS].load(Relaxed), WRITERS[W_FILE].load(Relaxed), WRITERS[W_PAGES].load(Relaxed), WRITERS[W_BESIDE].load(Relaxed),
    );
    let faults_reached = if pf == 0 { " NOT REACHED (no part fault)".to_string() } else { String::new() };
    let kk = k();
    let rate = pf as f64 / secs;
    let escalations = ESCALATIONS.load(Relaxed);
    let refusals = REFUSALS.load(Relaxed);
    let part_blocks = PART_BLOCKS.load(Relaxed);
    let parts_copied = PARTS_COPIED.load(Relaxed);
    let whole_blocks = WHOLE_BLOCKS.load(Relaxed);
    tracing::info!(
        target: "victory_gpu::host",
        "arch2 parts (VICTORY_ARCH2_PARTS=1, k={kk}, {secs:.0}s): part-faults {pf} ({rate:.0}/s){faults_reached}, escalations {escalations}, refusals {refusals}; distinct faulting parts/block [1:{} 2-3:{} 4-7:{} 8-16:{}] of {fin} finalized; rearm {rearm_avg} ns avg over {rn}; copy: {part_blocks} blocks by part ({parts_copied} parts) vs {whole_blocks} whole, {saved_mb_s:.2} MB/s no longer copied; {writers}; canary divergences {canary_zero}; unjudged parts {unjudged}; arbiter (FULL-ARCH): part opens writable {} / not writable {} / lease-held skipped {}, part re-arms held {} / failed {}{}",
        hist[0], hist[1], hist[2], hist[3],
        PART_ARB[0].load(Relaxed), PART_ARB[1].load(Relaxed), PART_ARB[2].load(Relaxed), PART_ARB[3].load(Relaxed), PART_ARB[4].load(Relaxed),
        if pf != 0 && PART_ARB[0].load(Relaxed) == 0 { " ARBITER PATH NOT REACHED with part-faults > 0" } else { "" },
    );
}

/// Tests: reset the counters so each test starts from zero.
#[cfg(test)]
pub(crate) fn test_reset() {
    BATCH_REFRESH.store(0, Relaxed);
    CANARY_LATER_NOTE.store(0, Relaxed);
    for slots in [&BATCH_CANARY, &BATCH_DIVERGED, &BATCH_CONTROL, &BATCH_TAKES] {
        for slot in slots {
            slot.store(0, Relaxed);
        }
    }
    for stage in &COST {
        for value in stage {
            value.store(0, Relaxed);
        }
    }
    for c in [&PART_FAULTS, &ESCALATIONS, &REFUSALS, &FINALIZED, &REARM_NS, &REARM_N, &BYTES_SAVED, &PARTS_COPIED, &PART_BLOCKS, &WHOLE_BLOCKS, &CANARY_SAMPLES, &CANARY_DIVERGE, &CANARY_MASKDIFF, &CANARY_SKIP, &CANARY_CONTROL, &CANARY_FALLBACK] {
        c.store(0, Relaxed);
    }
    for h in &HIST {
        h.store(0, Relaxed);
    }
    for c in &PART_ARB {
        c.store(0, Relaxed);
    }
    for w in &WRITERS {
        w.store(0, Relaxed);
    }
    CANARY_UNJUDGED.store(0, Relaxed);
    for c in VERFAST.iter().chain(&VERFAST_TOTAL) {
        c.store(0, Relaxed);
    }
    for c in &EPOCH {
        c.store(0, Relaxed);
    }
    for c in &COPYFAST_SAVED {
        c.store(0, Relaxed);
    }
    for bucket in &COPY_OPS {
        for c in bucket {
            c.store(0, Relaxed);
        }
    }
    if let Ok(mut v) = DIVERGED.lock() {
        v.clear();
    }
}

#[cfg(test)]
pub(crate) fn test_cost(stage: Cost) -> u64 {
    COST[stage as usize][0].load(Relaxed)
}

/// Tests: read a counter.
#[cfg(test)]
pub(crate) fn test_count(which: &str) -> u64 {
    match which {
        "batch_refresh" => BATCH_REFRESH.load(Relaxed),
        "batch_clean" => BATCH_CANARY[0].load(Relaxed),
        "batch_carried" => BATCH_CANARY[1].load(Relaxed),
        "batch_clean_control" => BATCH_CONTROL[0].load(Relaxed),
        "batch_carried_control" => BATCH_CONTROL[1].load(Relaxed),
        "batch_clean_bad" => BATCH_DIVERGED[0].load(Relaxed),
        "part_faults" => PART_FAULTS.load(Relaxed),
        "escalations" => ESCALATIONS.load(Relaxed),
        "diverge" => CANARY_DIVERGE.load(Relaxed),
        "samples" => CANARY_SAMPLES.load(Relaxed),
        "control" => CANARY_CONTROL.load(Relaxed),
        "fallback" => CANARY_FALLBACK.load(Relaxed),
        "unjudged" => CANARY_UNJUDGED.load(Relaxed),
        "w_ours" => WRITERS[W_OURS].load(Relaxed),
        "w_file" => WRITERS[W_FILE].load(Relaxed),
        "w_pages" => WRITERS[W_PAGES].load(Relaxed),
        "w_beside" => WRITERS[W_BESIDE].load(Relaxed),
        "maskdiff" => CANARY_MASKDIFF.load(Relaxed),
        "saved" => BYTES_SAVED.load(Relaxed),
        "hist1" => HIST[0].load(Relaxed),
        "hist2_3" => HIST[1].load(Relaxed),
        "epochs" => EPOCH[E_EPOCHS].load(Relaxed),
        "materializations" => EPOCH[E_MAT].load(Relaxed),
        "reuses" => EPOCH[E_REUSE].load(Relaxed),
        "epoch_max" => EPOCH[E_MAX].load(Relaxed),
        "invalidations" => EPOCH[E_INVALID].load(Relaxed),
        "whole_copies" => EPOCH[E_WHOLE].load(Relaxed),
        "staged" => EPOCH[E_STAGED].load(Relaxed),
        "gave_up" => EPOCH[E_GAVEUP].load(Relaxed),
        "vf_hit" => VERFAST[VF_HIT].load(Relaxed),
        "vf_identity" => VERFAST[VF_IDENTITY].load(Relaxed),
        "vf_version" => VERFAST[VF_VERSION].load(Relaxed),
        "vf_seqlock" => VERFAST[VF_SEQLOCK].load(Relaxed),
        "vf_first" => VERFAST[VF_FIRST].load(Relaxed),
        "vf_checked" => VERFAST[VF_CHECKED].load(Relaxed),
        "vf_stale" => VERFAST[VF_STALE].load(Relaxed),
        "vf_agree" => VERFAST[VF_AGREE].load(Relaxed),
        "vf_raced" => VERFAST[VF_RACED].load(Relaxed),
        "cf_consumed" => COPYFAST_SAVED[CF_CONSUMED].load(Relaxed),
        "cf_snapshot" => COPYFAST_SAVED[CF_SNAPSHOT].load(Relaxed),
        "batch_clean_judged" => BATCH_CANARY[0].load(Relaxed),
        "batch_carried_judged" => BATCH_CANARY[1].load(Relaxed),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ARCH2-FIX-2 (the canary-off control): `VICTORY_ARCH2_CANARY=0` must fully
    /// disable sampling, not fall back to the default 64. Plant: restore the old
    /// `.filter(n >= 1).unwrap_or(64)` -> 0 parses to 64 and this fails.
    #[test]
    fn arch2_canary_rate_zero_is_off() {
        assert_eq!(parse_canary_rate(Some("0".into())), 0, "MUST FAIL: =0 re-enabled the default 64");
        assert_eq!(parse_canary_rate(Some(" 0 ".into())), 0, "trimmed 0 is off");
        assert_eq!(parse_canary_rate(Some("1".into())), 1);
        assert_eq!(parse_canary_rate(Some("64".into())), 64);
        assert_eq!(parse_canary_rate(None), 64, "unset: the default");
        assert_eq!(parse_canary_rate(Some("nope".into())), 64, "unparseable: the default");
    }

    /// The verfast re-check rate: =0 is off (NOT OBSERVED), not the default.
    #[test]
    fn arch2_verfast_check_every_parse() {
        assert_eq!(parse_check_every(Some("0".into())), 0, "MUST FAIL: =0 re-enabled the default 16");
        assert_eq!(parse_check_every(Some(" 4 ".into())), 4);
        assert_eq!(parse_check_every(None), 16, "unset: the default");
        assert_eq!(parse_check_every(Some("nope".into())), 16, "unparseable: the default");
    }

    /// With the rate 0 the sampler never fires, so `copy_stale` skips the canary
    /// entirely (the creditable-ms arm). The prize counters still report.
    #[test]
    fn arch2_canary_off_never_samples() {
        test_on(Some(true));
        test_canary_rate(Some(0));
        assert_eq!(canary_rate(), 0);
        for _ in 0..1000 {
            assert!(!canary_sample_now(), "MUST FAIL: the canary sampled with rate 0");
        }
        test_canary_rate(None);
        test_on(None);
    }
}

// --- ARCH2-TRACE (`VICTORY_ARCH2_TRACE_BLOCK=0xADDR[,0xADDR...]`, 64 KiB
// blocks; unset: one OnceLock look per call site, nothing logged) ---
// One recurring diverging allocation followed through its whole history:
// every protection change by any owner (with the caller's line), every write of
// ours into it, every guard fault and every canary result there.

fn trace_blocks() -> &'static [usize] {
    static B: OnceLock<Vec<usize>> = OnceLock::new();
    B.get_or_init(|| {
        std::env::var("VICTORY_ARCH2_TRACE_BLOCK")
            .ok()
            .map(|v| {
                v.split(',')
                    .filter_map(|s| usize::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok())
                    .map(|a| a & !0xffff)
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Whether `[at, at + len)` meets a traced block (cheap; empty list: false).
pub(crate) fn traced(at: usize, len: usize) -> bool {
    let b = trace_blocks();
    !b.is_empty() && b.iter().any(|&blk| at < blk + 0x10000 && at.saturating_add(len.max(1)) > blk)
}

#[track_caller]
pub(crate) fn trace(at: usize, len: usize, what: std::fmt::Arguments) {
    if !traced(at, len) {
        return;
    }
    let loc = std::panic::Location::caller();
    let tid = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    tracing::info!(target: "victory_gpu::host", "ARCH2 trace {at:#x}+{len:#x} tid {tid} {}:{}: {what}", loc.file().rsplit(|c| c == '/' || c == char::from(92)).next().unwrap_or(""), loc.line());
}

// --- ARCH2-LOCKSITES (`VICTORY_ARCH2_LOCK_SITES=1`; off: one OnceLock look per
// guards take): who takes the guards' lock, by caller line, per frame. Its own
// tally lock distorts contention a little; the counts are what it is for.
fn lock_sites_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_ARCH2_LOCK_SITES").is_some_and(|v| v == "1"))
}

static LOCK_SITES: Mutex<Vec<(&'static str, u32, u64)>> = Mutex::new(Vec::new());

pub(crate) fn lock_site(loc: &'static std::panic::Location<'static>) {
    if !lock_sites_on() {
        return;
    }
    let mut v = LOCK_SITES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = v.iter_mut().find(|e| e.1 == loc.line() && e.0 == loc.file()) {
        e.2 += 1;
    } else {
        v.push((loc.file(), loc.line(), 1));
    }
}

fn lock_sites_line(frame: u64) {
    if !lock_sites_on() {
        return;
    }
    let mut v = std::mem::take(&mut *LOCK_SITES.lock().unwrap_or_else(|e| e.into_inner()));
    v.sort_by(|a, b| b.2.cmp(&a.2));
    let total: u64 = v.iter().map(|e| e.2).sum();
    let top: Vec<String> = v.iter().take(12).map(|e| format!("{}:{} {}", e.0.rsplit(|c| c == '/' || c == char::from(92)).next().unwrap_or(""), e.1, e.2)).collect();
    tracing::info!(target: "victory_gpu::host", "ARCH2 lock sites frame {frame}: {total} guards takes (arch2_guards + guards_timed callers): {}", top.join(", "));
}
