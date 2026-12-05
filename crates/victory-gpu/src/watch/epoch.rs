//! ARCH2-EPOCH: transfer scheduling by synchronization epoch (user, 2026-12-03).
//!
//! Three states are kept apart, and only the third one is new:
//!
//! * DIRTY: the physical backing may have changed. The generation model
//!   ([`super::backing`]) and the journal decide this, unchanged. An open part
//!   is dirty for every consumer, always: that is correct, and it stays.
//! * MATERIALIZED: a snapshot of the block exists for one consumption interval.
//!   This module holds it: one 64 KiB read of the block, made once.
//! * REUSABLE: another consumer may legally read that snapshot. It may, while
//!   the same synchronization epoch is open and nothing tracked has written the
//!   block since the snapshot was read.
//!
//! The unit of reuse is the EPOCH, not the frame: the title-visible submission
//! boundary ([`crate::host::Host::submit`], which calls [`begin`] with the
//! submission number it just took under the submission lock, and [`end`] when
//! the submission's refreshes are done). The title may write between two
//! submissions inside one frame, so a snapshot of an earlier epoch is never
//! reused: that is what resurrected the exploding cars / lines to the screen
//! centre. Takes outside an open epoch (no submission being prepared) read
//! title memory as before.
//!
//! What was wrong (run 20261203-224037, MEASURED): "an open part is dirty for
//! every consumer" was implemented as "copy on every take". ~80-100 whole-open
//! blocks in the adaptive cooldown, plus the kept-hot parts, were reported by
//! the guard on every asking and re-read whole each time: ~9,500 whole-block
//! copies and 303-355 MB a frame, against ~570 and 35-38 MB in round 2. The
//! dirty answer was right; the transfer schedule was not. Now the first take of
//! a block in an epoch reads it once, and every other take of that epoch reads
//! the snapshot.
//!
//! The generation model is not touched. A consumer's consumed generation is
//! still the snapshot's PRE-READ generation ([`super::backing::consumed`]), so a
//! write during or after the read is never cleared: it is owed by the next
//! asking, and the next epoch reads the block again. A tracked write (a fault,
//! a told writer, a beside put, a close, a mapping change) drops the snapshot at
//! once ([`invalidate`]), so the rest of the epoch reads title memory again
//! rather than serve bytes from before that write.
//!
//! Locks: the table is a LEAF mutex. It is never held while the guards' lock is
//! taken, and never held across the title read. The guards' lock may be held
//! while the table is taken ([`invalidate`] runs at the write sites, under it),
//! so the order is guards -> table, one way. No existing lock changes.
//!
//! Reachability / vacuous zero (CONDUCTOR): `begin` is called by every
//! submission that prepares refreshes, with `VICTORY_ARCH2_PARTS=1` (the arm
//! this is measured on; off: nothing here runs). The cost line prints the epoch
//! count, so `materializations 0` with `epochs 0` is NO OBSERVATION, never a
//! clean bill; `epochs 20` with `materializations 0` means the population was
//! empty, and `max copies of one block in one epoch` is the witness that the
//! repetition is gone (1 = one read per block per epoch).

use super::{PAGE, arch2_epoch_identity};
use crate::arch2::{self, E_INVALID, E_MAT, E_REUSE, E_STAGED};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

/// The submission whose preparing is under way (0: none open). Stored by
/// [`begin`] under the submission lock, cleared by [`end`] when its refreshes
/// are done, so a take between two submissions never reuses either's snapshot.
static OPEN: AtomicU64 = AtomicU64::new(0);

/// One materialization: the whole 64 KiB block as read, immutable once ready.
/// Readers hold an `Arc` of it and copy out without any lock, so a snapshot
/// replaced by a later epoch is never freed under a reader.
pub(crate) struct Mat {
    pub(crate) bytes: Box<[u8]>,
}

/// A block's entry for one epoch. `Cold`: the block is not of the population
/// that repeats (it closes, so the journal answers for it); `Filling`: an
/// owner is reading the backing; `Ready`: the snapshot is ready to read.
enum Slot {
    Cold,
    Filling(Arc<()>),
    Ready(Arc<Mat>),
}

struct Entry {
    epoch: u64,
    slot: Slot,
}

#[derive(Default)]
struct Table {
    /// By virtual block. Every view of one physical backing is entered together
    /// and points at the same snapshot, so two views share one materialization.
    entries: BTreeMap<usize, Entry>,
    /// Invalidations between looking up a backing and claiming its views.
    revision: u64,
    /// (canonical backing, epoch) -> materializations made. The max of these is
    /// the counter that must read 1: more than one means a tracked write dropped
    /// the snapshot mid-epoch (counted apart, `invalidations`).
    copies: BTreeMap<((usize, u64), u64), u32>,
}

static TABLE: Mutex<Table> = Mutex::new(Table { entries: BTreeMap::new(), revision: 0, copies: BTreeMap::new() });

fn table() -> std::sync::MutexGuard<'static, Table> {
    TABLE.lock().unwrap_or_else(|e| e.into_inner())
}

/// A submission's preparing begins: this is its epoch. Called from
/// `crate::shadow::preparing` (the submission number taken under the submission
/// lock in `Host::submit`). The previous epoch's snapshots are let go: they are
/// never reused across the boundary.
pub(crate) fn begin(number: u64) {
    if !arch2::on() || number == 0 {
        return;
    }
    let mut t = table();
    OPEN.store(number, Relaxed);
    arch2::note_epoch(arch2::E_EPOCHS, 1);
    t.revision = t.revision.wrapping_add(1);
    t.entries.clear();
    t.copies.clear();
    drop(t);
    if diff_on() {
        diff_rotate();
    }
}

// --- ARCH2-EPOCH-DIFF (count only, `VICTORY_ARCH2_EPOCH_DIFF=1`; off: one
// OnceLock look per materialization and per epoch, nothing kept) ---
//
// The question (user, 2026-12-03 23:4x): are the ~200 blocks materialized in
// every epoch really written between submissions, or only treated as written
// because they stay writable (whole-open / kept-hot)? Each materialization is
// compared with the previous snapshot of the same physical backing (kept for
// two epochs), per 4 KiB part. Nothing served or copied changes: the snapshot
// is only read. Memory: the snapshots of two epochs (~2 x 230 x 64 KiB).
//
// Vacuous zero: `compared 0` with materializations above zero means no backing
// was seen twice within two epochs (NO OBSERVATION of repetition), never "all
// unchanged". The positive control is `changed` > 0 in the same line.

fn diff_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_ARCH2_EPOCH_DIFF").is_some_and(|v| v == "1"))
}

type Snaps = std::collections::HashMap<(usize, u64), Arc<Mat>>;

/// (this epoch's snapshots, the previous epoch's). A leaf lock: never held with
/// the table's or the guards' lock, never across a compare.
static SNAPS: Mutex<Option<(Snaps, Snaps)>> = Mutex::new(None);

/// [first seen, compared, unchanged, changed, parts 1, 2-3, 4-7, 8-16, compare ns]
static DIFF: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];

fn diff_rotate() {
    let mut s = SNAPS.lock().unwrap_or_else(|e| e.into_inner());
    let (cur, prev) = s.get_or_insert_with(Default::default);
    *prev = std::mem::take(cur);
}

fn diff_note(key: (usize, u64), mat: &Arc<Mat>) {
    let old = {
        let mut s = SNAPS.lock().unwrap_or_else(|e| e.into_inner());
        let (cur, prev) = s.get_or_insert_with(Default::default);
        let old = cur.get(&key).or_else(|| prev.get(&key)).cloned();
        cur.insert(key, mat.clone());
        old
    };
    let Some(old) = old else {
        DIFF[0].fetch_add(1, Relaxed);
        return;
    };
    let began = std::time::Instant::now();
    let part = PAGE / 16;
    let n = (0..16).filter(|&k| old.bytes[k * part..(k + 1) * part] != mat.bytes[k * part..(k + 1) * part]).count();
    DIFF[8].fetch_add(began.elapsed().as_nanos() as u64, Relaxed);
    DIFF[1].fetch_add(1, Relaxed);
    let slot = match n {
        0 => 2,
        1 => 4,
        2..=3 => 5,
        4..=7 => 6,
        _ => 7,
    };
    if n != 0 {
        DIFF[3].fetch_add(1, Relaxed);
    }
    DIFF[slot].fetch_add(1, Relaxed);
}

/// The diff line, beside the ARCH2 cost line (same frame). Off: nothing.
pub(crate) fn diff_report(frame: u64) {
    if !diff_on() {
        return;
    }
    let [first, compared, same, changed, p1, p23, p47, p816, ns] = DIFF.each_ref().map(|c| c.swap(0, Relaxed));
    let observed = if compared == 0 { " NO OBSERVATION (no backing materialized twice within two epochs)" } else { "" };
    let pct = |n: u64| if compared == 0 { 0.0 } else { 100.0 * n as f64 / compared as f64 };
    tracing::info!(
        target: "victory_gpu::host",
        "ARCH2 epoch diff frame {frame}{observed}: materializations first seen {first}, compared with the previous snapshot {compared}: unchanged {same} ({:.1}%), changed {changed} ({:.1}%) [4 KiB parts changed 1:{p1} 2-3:{p23} 4-7:{p47} 8-16:{p816}]; compare {} us",
        pct(same), pct(changed), ns / 1000,
    );
}

/// Tests: the diff counters as [first, compared, unchanged, changed].
#[cfg(test)]
pub(crate) fn test_diff() -> [u64; 4] {
    [0, 1, 2, 3].map(|i| DIFF[i].load(Relaxed))
}

/// The submission's refreshes are done: no epoch is open until the next one
/// begins. A take from here to the next submission reads title memory itself.
pub(crate) fn end() {
    OPEN.store(0, Relaxed);
}

/// The open epoch, if any. One atomic load: with the experiment off, or between
/// submissions, every caller below returns at once.
pub(crate) fn current() -> Option<u64> {
    let n = OPEN.load(Relaxed);
    (n != 0).then_some(n)
}

/// The identity of the block's physical backing, and whether it is of the
/// population that repeats. Filled by `super::arch2_epoch_identity` under the
/// guards' lock (the table's lock is NOT held then).
pub(crate) struct Identity {
    /// The canonical backing: (section, offset) for shared pages, (block,
    /// `u64::MAX`) for a block shown at one address only.
    pub(crate) key: (usize, u64),
    /// Every virtual block of that backing (this one included).
    pub(crate) views: Vec<usize>,
    /// The title address the snapshot is read from.
    pub(crate) base: usize,
}

/// The snapshot of `block` for the open epoch: read it once if none exists,
/// reuse it if one does. `None`: read title memory as before (the experiment is
/// off, no epoch is open, the block is not of the repeating population, or a
/// fill wait gave up, which is counted).
///
/// At most one materialization per epoch per physical backing: the claim is
/// taken under the table's lock before the read, and every view of the backing
/// is entered with it, so a second take of any of those views finds the claim
/// and waits for the one read instead of making another.
pub(crate) fn source(block: usize) -> Option<Arc<Mat>> {
    let epoch = current()?;
    if !arch2::on() {
        return None;
    }
    let mut waits = 0u32;
    loop {
        // The table alone (a leaf lock, let go before the guards are taken).
        let (found, revision) = {
            let t = table();
            if current() != Some(epoch) {
                return None;
            }
            let found = match t.entries.get(&block) {
                Some(e) if e.epoch == epoch => match &e.slot {
                    Slot::Ready(mat) => Some(Ok(mat.clone())),
                    Slot::Filling(_) => Some(Err(())),
                    Slot::Cold => return None,
                },
                _ => None,
            };
            (found, t.revision)
        };
        match found {
            Some(Ok(mat)) => {
                arch2::note_epoch(E_REUSE, 1);
                return Some(mat);
            }
            Some(Err(())) => {
                // One read of this backing is under way on another thread. Wait
                // for it rather than make a second one (the max must stay 1).
                waits += 1;
                if waits > WAIT_MAX {
                    arch2::note_wait_gave_up();
                    return None;
                }
                if waits < 64 {
                    std::hint::spin_loop();
                } else if waits < 512 {
                    std::thread::yield_now();
                } else {
                    std::thread::sleep(std::time::Duration::from_micros(20));
                }
                continue;
            }
            None => {}
        }
        // Not entered for this epoch: ask the guards what this block is.
        let Some(id) = arch2_epoch_identity(block) else {
            // Not of the repeating population. Remember that for this epoch so
            // the next take of it does not ask the guards again; a write that
            // opens it drops this note (`invalidate`), so it is asked anew.
            let mut t = table();
            if current() == Some(epoch) && revision == t.revision {
                t.entries.entry(block).or_insert(Entry { epoch, slot: Slot::Cold });
            }
            return None;
        };
        // Claim, or take the snapshot a sibling view already holds.
        let fill = Arc::new(());
        let claimed = {
            let mut t = table();
            if current() != Some(epoch) || revision != t.revision {
                return None;
            }
            let mut sibling = None;
            for &view in &id.views {
                if let Some(e) = t.entries.get(&view)
                    && e.epoch == epoch
                {
                    sibling = Some(match &e.slot {
                        Slot::Ready(mat) => Ok(mat.clone()),
                        Slot::Filling(_) => Err(()),
                        Slot::Cold => continue,
                    });
                    break;
                }
            }
            match sibling {
                Some(Ok(mat)) => {
                    t.entries.insert(block, Entry { epoch, slot: Slot::Ready(mat.clone()) });
                    Some(Ok(mat))
                }
                Some(Err(())) => Some(Err(())),
                None => {
                    for &view in &id.views {
                        t.entries.insert(view, Entry { epoch, slot: Slot::Filling(fill.clone()) });
                    }
                    None
                }
            }
        };
        match claimed {
            Some(Ok(mat)) => {
                arch2::note_epoch(E_REUSE, 1);
                return Some(mat);
            }
            Some(Err(())) => {
                waits += 1;
                if waits > WAIT_MAX {
                    arch2::note_wait_gave_up();
                    return None;
                }
                std::thread::yield_now();
                continue;
            }
            None => {}
        }
        // The claim is ours: one read of the whole block, no lock held across it
        // (the guards' lock is not held, so the title's fault handler is not
        // kept waiting by the read, and the read cannot deadlock against it).
        let _read = arch2::Timed::new(arch2::Cost::EpochRead);
        let mut bytes = vec![0u8; PAGE].into_boxed_slice();
        // (Pages not there read as zeros, as every refresh read does.)
        crate::host::copy_mapped(bytes.as_mut_ptr(), id.base as *const u8, PAGE, false);
        #[cfg(test)]
        AFTER_READ.with(|hook| {
            let hook = hook.borrow_mut().take();
            if let Some(hook) = hook {
                hook();
            }
        });
        let mat = Arc::new(Mat { bytes });
        let mut t = table();
        let owns = |t: &Table, view: usize| {
            t.entries.get(&view).is_some_and(|entry| {
                entry.epoch == epoch
                    && matches!(&entry.slot, Slot::Filling(owner) if Arc::ptr_eq(owner, &fill))
            })
        };
        // A writer may have invalidated this claim, and another reader may
        // already own its replacement. Never publish or return our old bytes.
        if current() != Some(epoch) || !id.views.iter().all(|&view| owns(&t, view)) {
            for &view in &id.views {
                if owns(&t, view) {
                    t.entries.remove(&view);
                }
            }
            return None;
        }
        for &view in &id.views {
            t.entries.insert(view, Entry { epoch, slot: Slot::Ready(mat.clone()) });
        }
        let copies = t.copies.entry((id.key, epoch)).or_insert(0);
        *copies += 1;
        arch2::note_epoch_max(u64::from(*copies));
        drop(t);
        arch2::note_epoch(E_MAT, 1);
        if diff_on() {
            diff_note(id.key, &mat);
        }
        return Some(mat);
    }
}

/// How long a take waits for another thread's one read of the same backing
/// before it reads title memory itself (counted: a gave-up wait is a second
/// copy, never a silent one). The read is some microseconds; this is far past
/// any normal wait, and bounds a fill that never completes.
const WAIT_MAX: u32 = 20_000;

/// A tracked write made this block's bytes newer than any snapshot of it: drop
/// the snapshot, so the rest of this epoch reads title memory again. Called at
/// the write sites, which hold the guards' lock (guards -> table, one way).
/// With the experiment off, or no epoch open, nothing is kept and nothing runs.
pub(crate) fn invalidate(blocks: impl Iterator<Item = usize>) {
    if !arch2::on() || current().is_none() {
        return;
    }
    let mut t = table();
    let mut dropped = 0u64;
    let mut blocks = blocks.peekable();
    if blocks.peek().is_none() {
        return;
    }
    t.revision = t.revision.wrapping_add(1);
    for block in blocks {
        if t.entries.remove(&block).is_some() {
            dropped += 1;
        }
    }
    if dropped != 0 {
        arch2::note_epoch(E_INVALID, dropped);
    }
}

/// Bytes served from a snapshot instead of read from title memory (the transfer
/// the epoch took out of the frame). Counted at the delivery, so a zero with
/// materializations above zero is a delivery that never ran, not a saving.
pub(crate) fn note_staged(bytes: usize) {
    arch2::note_epoch(E_STAGED, bytes as u64);
}

#[cfg(test)]
thread_local! {
    static AFTER_READ: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn test_after_read(hook: impl FnOnce() + 'static) {
    AFTER_READ.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
}

/// Tests: the epoch clock, without a submission. `None` closes it.
#[cfg(test)]
pub(crate) fn test_epoch(number: Option<u64>) {
    match number {
        Some(n) => begin(n),
        None => end(),
    }
}

/// Tests: forget every snapshot and count (the guards and the journal are
/// process-wide, and the OS may reuse a freed address for the next test).
#[cfg(test)]
pub(crate) fn test_reset() {
    AFTER_READ.with(|hook| {
        hook.borrow_mut().take();
    });
    let mut t = table();
    t.entries.clear();
    t.copies.clear();
    drop(t);
    end();
}

/// Tests: how many materializations of one canonical backing in one epoch.
#[cfg(test)]
pub(crate) fn test_copies(key: (usize, u64), epoch: u64) -> u32 {
    table().copies.get(&(key, epoch)).copied().unwrap_or(0)
}
