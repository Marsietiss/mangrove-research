// ARCH2-EPOCH: transfer scheduling by synchronization epoch (user, 2026-12-03).
//
// Each test drives the real fault handler, guard, asking and refresh over two
// views of one section, with an epoch open as a submission's preparing opens
// one. The named plant in each comment MUST fail the test; the plants were run
// against the old schedule (d5e7976e6: no epoch layer, a copy on every take)
// and against a forced cross-epoch reuse, and the failures are recorded in the
// handback.

use super::*;
use crate::arch2::{self, Cost};
use crate::shadow::Shadow;

fn store(at: usize, byte: u8) {
    // SAFETY: tests pass live mapped addresses and install the guard handler.
    unsafe { (at as *mut u8).write_volatile(byte) };
}

/// Spend the part budget so the block is whole-open in the adaptive cooldown:
/// the population the run recopied some ninety times a frame (the guard reports
/// it on every asking until the cooldown lets it close).
fn whole_open_cooldown(rig: &Arch2Rig) {
    adaptive::TEST_CLOCK.set(Some(100));
    for k in 0..3 {
        store(rig.one + k * KERNEL_PAGE, k as u8 + 1);
    }
    assert_eq!(arch2::test_cost(Cost::Whole), 1, "the block escalated to whole-open");
    assert!(writable(rig.one + 15 * KERNEL_PAGE), "the whole block is writable in the cooldown");
    // The block is whole-open now, so these stores land without a fault (the
    // faulting stores above opened it; what the copy must see is written here).
    store(rig.one + 8, 1);
    store(rig.one + KERNEL_PAGE + 8, 2);
}

fn backing_key(block: usize) -> (usize, u64) {
    let g = guards();
    backing::epoch_views(&g, block).expect("the rig's two views are one tracked backing").0
}

/// (1) Two takes of an open block in ONE epoch: one materialization, and both
/// takes read the same bytes. The second take is a reuse, not a second read of
/// title memory.
///
/// Plant (d5e7976e6's schedule, `epoch::source` always None): the second take
/// reads title memory again -> materializations 2, and the bytes differ (the
/// store between the takes lands in the copy). Both assertions fail.
#[test]
pub(super) fn arch2_epoch_two_takes_of_an_open_block_share_one_materialization() {
    let rig = arch2_setup(0);
    adaptive::TEST_CLOCK.set(Some(100));
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    whole_open_cooldown(&rig);
    let key = backing_key(rig.two / BLOCK);
    epoch::test_epoch(Some(1));
    assert_eq!(copy.update(rig.two, BLOCK), BLOCK);
    assert_eq!(arch2::test_count("materializations"), 1, "the first take of the epoch reads the block once");
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [1]);
    // A store into the open block neither faults nor is told: the epoch's
    // snapshot stands, and the store is owed by the next epoch (never cleared).
    store(rig.one + 8, 7);
    assert_eq!(copy.update(rig.two, BLOCK), BLOCK, "the take still delivers the whole block");
    assert_eq!(
        arch2::test_count("materializations"), 1,
        "MUST FAIL: one block was read twice inside one synchronization epoch"
    );
    assert!(arch2::test_count("reuses") >= 1, "the second take was served from the snapshot");
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [1], "both takes of the epoch read the same snapshot");
    assert_eq!(epoch::test_copies(key, 1), 1, "one materialization of this backing in this epoch");
    assert_eq!(arch2::test_count("epoch_max"), 1, "the max copies of one block in one epoch is 1");
}

/// (2) A title write BETWEEN two epochs: the second epoch's take reads the new
/// bytes. The epoch is the submission, not the frame, so a snapshot of an
/// earlier submission is never reused (that is what resurrected the exploding
/// cars / lines to the screen centre). Also with no epoch open at all (a take
/// between submissions): title memory is read, never an earlier snapshot.
///
/// Plant (force reuse across epochs: drop `e.epoch == epoch` in `epoch::source`):
/// the second epoch serves the first's snapshot -> cpu_side [1], materializations
/// 1. Both assertions fail.
#[test]
pub(super) fn arch2_epoch_a_write_between_epochs_is_read_again() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    whole_open_cooldown(&rig);

    epoch::test_epoch(Some(1));
    copy.update(rig.two, BLOCK);
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [1]);
    store(rig.one + 8, 7);
    // No submission is preparing: the take reads title memory itself.
    epoch::test_epoch(None);
    copy.update(rig.two, BLOCK);
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [7], "a take outside an open epoch reads title memory");
    // The next submission's epoch reads the block again.
    store(rig.one + 8, 9);
    epoch::test_epoch(Some(2));
    copy.update(rig.two, BLOCK);
    assert_eq!(
        copy.cpu_side(rig.two + 8, 1), [9],
        "MUST FAIL: the second epoch reused the first epoch's snapshot"
    );
    assert_eq!(arch2::test_count("materializations"), 2, "one read per epoch, never one across them");
    assert_eq!(arch2::test_count("epochs"), 2);
}

/// (3) Two views of one physical backing share ONE materialization in an epoch:
/// the second consumer reads the snapshot the first one made, it does not read
/// title memory again.
///
/// Plant (key the table by virtual block alone, without the backing's views):
/// each view materializes its own -> materializations 2, copies of the backing 2.
#[test]
pub(super) fn arch2_epoch_two_views_of_one_backing_share_one_materialization() {
    let rig = arch2_setup(0);
    let mut first = vec![0; BLOCK];
    let mut second = vec![0; BLOCK];
    let a = Shadow::unbacked(rig.one as u64, first.as_mut_ptr(), BLOCK as u64, false);
    let b = Shadow::unbacked(rig.two as u64, second.as_mut_ptr(), BLOCK as u64, false);
    a.update(rig.one, BLOCK);
    b.update(rig.two, BLOCK);
    whole_open_cooldown(&rig);
    let key = backing_key(rig.two / BLOCK);

    epoch::test_epoch(Some(1));
    a.update(rig.one, BLOCK);
    assert_eq!(arch2::test_count("materializations"), 1);
    b.update(rig.two, BLOCK);
    assert_eq!(
        arch2::test_count("materializations"), 1,
        "MUST FAIL: two views of one backing read it twice in one epoch"
    );
    assert!(arch2::test_count("reuses") >= 1, "the second view was served from the first's snapshot");
    assert_eq!(a.cpu_side(rig.one + 8, 1), [1]);
    assert_eq!(b.cpu_side(rig.two + 8, 1), [1], "both views hold the same snapshot bytes");
    assert_eq!(epoch::test_copies(key, 1), 1, "one materialization of the physical backing");
}

/// (4) A tracked write DURING the materialization leaves the block dirty for the
/// next epoch: the consumer's consumed generation is the snapshot's PRE-READ
/// one, so the write is never cleared, and the snapshot is dropped at once so
/// the rest of this epoch reads title memory again rather than serve bytes from
/// before that write.
///
/// Plant (set the consumer's taken from the generation AFTER the read, or keep
/// the snapshot across the tracked write): taken == written and the next epoch's
/// snapshot is clean -> the write is lost. Both assertions fail.
#[test]
pub(super) fn arch2_epoch_a_write_during_materialization_is_owed_by_the_next_epoch() {
    let rig = arch2_setup(10_000_000);
    let consumer = std::sync::Arc::new(());
    let block = rig.two / BLOCK;
    let range = (rig.two, rig.two + BLOCK);
    // A first take establishes what the consumer holds, as round 2 does.
    let seed = backing::snapshot(&consumer, block, range, range).unwrap();
    backing::consumed(&consumer, block, &seed);
    // The part opens through the other view and stays open (rest is long); the
    // second store lands in the open part.
    store(rig.one + 8, 0);
    store(rig.one + 8, 1);
    let key = backing_key(block);

    epoch::test_epoch(Some(1));
    let first = backing::snapshot(&consumer, block, range, range).unwrap();
    assert_eq!(first.dirty, 1, "the open part is dirty for this consumer");
    let mat = epoch::source(block).expect("the open block is of the epoch population");
    assert_eq!(mat.bytes[8], 1, "the snapshot holds the bytes as read");
    assert_eq!(arch2::test_count("materializations"), 1);
    // The write lands DURING the materialization: after the read, before the
    // consumer's generation is committed. It is told, so it is tracked.
    store(rig.one + 8, 9);
    wrote(rig.one + 8, 1);
    backing::consumed(&consumer, block, &first);
    let (written, taken) = backing::test_generations(&consumer, block, 0);
    assert!(
        taken < written,
        "MUST FAIL: the take consumed a write that was reported after its snapshot"
    );
    assert!(arch2::test_count("invalidations") >= 1, "the tracked write dropped the snapshot");
    let again = epoch::source(block).expect("the rest of the epoch reads title memory again");
    assert_eq!(again.bytes[8], 9, "the dropped snapshot is not served after the write");
    // The next epoch still owes the block, and reads the new bytes.
    epoch::test_epoch(Some(2));
    let next = backing::snapshot(&consumer, block, range, range).unwrap();
    assert_ne!(next.dirty, 0, "MUST FAIL: the block was left clean for the next epoch");
    let mat = epoch::source(block).expect("the next epoch materializes again");
    assert_eq!(mat.bytes[8], 9);
    assert_eq!(epoch::test_copies(key, 2), 1, "one materialization in the next epoch");
}

/// Reachability (CONDUCTOR): the epoch opens at the submission boundary itself
/// (`crate::shadow::preparing`, called by `Host::submit` with the number it took
/// under the submission lock) and closes when that submission's refreshes are
/// done. Every submission reaches it with `VICTORY_ARCH2_PARTS=1`; the cost
/// line's `epochs` is the witness (0 epochs = NO OBSERVATION, never a clean bill).
///
/// Plant (drop the `epoch::begin` call in `preparing`): current() stays None and
/// the epochs counter stays 0 while submissions run -> both assertions fail.
#[test]
fn arch2_epoch_opens_at_the_submission_boundary_and_closes_after_it() {
    crate::arch2::test_on(Some(true));
    epoch::test_reset();
    arch2::test_reset();
    assert!(epoch::current().is_none(), "no submission is preparing");
    crate::shadow::preparing(7);
    assert_eq!(
        epoch::current(), Some(7),
        "MUST FAIL: the submission's preparing did not open its synchronization epoch"
    );
    assert_eq!(arch2::test_count("epochs"), 1, "the epoch count is the observer's witness");
    crate::shadow::preparing(8);
    assert_eq!(epoch::current(), Some(8), "the next submission is a new epoch");
    epoch::end();
    assert!(epoch::current().is_none(), "the refreshes are done: no epoch is open");
    epoch::test_reset();
    arch2::test_reset();
    crate::arch2::test_on(None);
}

/// Invalidation between reading and publishing must defeat the old fill,
/// even if a replacement has already read and published both aliases.
#[test]
fn arch2_epoch_a_cancelled_fill_cannot_overwrite_its_replacement() {
    let rig = arch2_setup(0);
    whole_open_cooldown(&rig);
    let at = rig.one + 8;
    let alias = rig.two / BLOCK;
    epoch::test_epoch(Some(1));
    epoch::test_after_read(move || {
        store(at, 9);
        wrote(at, 1);
        let replacement = epoch::source(alias).expect("a new fill after invalidation");
        assert_eq!(replacement.bytes[8], 9);
    });
    let cancelled = epoch::source(rig.one / BLOCK);
    assert!(cancelled.is_none(), "a cancelled fill may not return its obsolete bytes");
    assert_eq!(epoch::source(alias).unwrap().bytes[8], 9, "the newer publish must survive");
}

#[test]
fn arch2_epoch_a_kernel_asking_retires_staged_private_bytes() {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree,
    };
    const MEM_WRITE_WATCH: u32 = 0x20_0000;

    let _reset = arch2_setup(0);
    // SAFETY: this test owns a fresh committed write-watched reservation.
    let mem = unsafe {
        VirtualAlloc(std::ptr::null(), BLOCK, MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH, PAGE_READWRITE)
    };
    assert!(!mem.is_null());
    let start = mem as usize;
    let block = start / BLOCK;
    arch2_fallback_whole(block);
    store(start + 8, 1);
    let ask = || {
        let _hold = Asking::hold(block, block + 1);
        kernel_written(block, block + 1).expect("a write-watched reservation")
    };
    assert!(!ask().is_empty(), "the initial store was observed and its bit reset");
    epoch::test_epoch(Some(1));
    assert_eq!(epoch::source(block).unwrap().bytes[8], 1);

    store(start + 8, 9);
    assert_ne!(write_watch_parts(block) & 1, 0, "the second store set its write-watch bit");
    assert!(ask().iter().any(|&(page, parts)| page == block && parts & 1 != 0));
    let reset = write_watch_parts(block);
    let refreshed = epoch::source(block).unwrap().bytes[8];
    arch2_test_clear(block);
    // SAFETY: this is the reservation base; no references to it survive.
    assert_ne!(unsafe { VirtualFree(mem, 0, MEM_RELEASE) }, 0);
    assert_eq!(reset, 0, "the second asking reset the write-watch bit");
    assert_eq!(refreshed, 9, "a reported kernel write must retire the older staged bytes");
}
