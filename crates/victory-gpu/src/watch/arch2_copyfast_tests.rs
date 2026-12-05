// ARCH2-COPYFAST (`VICTORY_ARCH2_COPYFAST=1`, off by default; off: the copy
// path takes the guards' lock exactly as before).
//
// The copy's bookkeeping moves off the guards' lock: the consume advances this
// copy's own generations (atomics in its consumer entry), and a range's dirty
// blocks reuse the snapshot the range's one batched take already made. The
// correctness rules are unchanged and each has a test whose named mutation MUST
// fail it:
//   - never mark a part clean that was not copied (only `covered & dirty` rise);
//   - the generation snapshot is taken BEFORE the bytes are read and consumption
//     records THAT snapshot, so a write during the copy stays owed;
//   - a consumer the page no longer knows (a prune or a mapping change) cannot
//     consume as clean, though it still holds the generations;
//   - the journal's lasting claim (`still_closed`) keeps the lock.

use super::*;
use crate::shadow::Shadow;
use std::sync::Arc;

fn take(consumer: &Arc<()>, block: usize, range: (usize, usize)) -> backing::Snapshot {
    backing::snapshot(consumer, block, range, range).expect("the rig's block is tracked")
}

/// Consume advances only the parts the copy covered and found dirty: a part the
/// copy never read stays owed on the next take.
/// MUST FAIL if the consume stores the page's current generations for all parts
/// (an unread part would be marked clean).
#[test]
fn arch2_copyfast_consume_advances_only_the_parts_copied() {
    crate::arch2::test_on(Some(true));
    let rig = arch2_setup(10_000_000);
    crate::arch2::test_verfast(Some(true));
    crate::arch2::test_copyfast(Some(true));
    let consumer = Arc::new(());
    let block = rig.two / BLOCK;
    let full = (rig.two, rig.two + BLOCK);
    let low = (rig.two, rig.two + 4 * KERNEL_PAGE);
    let first = take(&consumer, block, low);
    assert_eq!(first.dirty.count_ones(), 4, "first sight owes the low half");
    let (_, clean) = backing::consumed(&consumer, block, &first);
    assert!(!clean, "the high half was never copied");
    let again = take(&consumer, block, full);
    assert_eq!(again.dirty & 0x000f, 0, "the copied parts are clean");
    assert_ne!(again.dirty & 0xfff0, 0, "the parts the copy never read stay owed");
}

/// A prune drops the consumer from the page without moving a generation. The
/// copy still holding its `Arc` must not consume as clean from it.
/// MUST FAIL if the detach checks are dropped: `Consumer::live` and the view's
/// published (Key, version) (`unchanged`).
#[test]
fn arch2_copyfast_a_pruned_consumer_cannot_consume_as_clean() {
    crate::arch2::test_on(Some(true));
    let rig = arch2_setup(10_000_000);
    crate::arch2::test_verfast(Some(true));
    crate::arch2::test_copyfast(Some(true));
    let consumer = Arc::new(());
    let block = rig.two / BLOCK;
    let range = (rig.two, rig.two + BLOCK);
    let first = take(&consumer, block, range);
    let (_, clean) = backing::consumed(&consumer, block, &first);
    assert!(clean, "positive control: the block was copied whole and nothing is open");
    // Idle past the prune horizon, then a take by another copy prunes this one.
    for _ in 0..9 {
        crate::frame::test_advance();
    }
    let other = Arc::new(());
    assert!(backing::snapshot(&other, block, range, range).is_some());
    let (changed, clean) = backing::consumed(&consumer, block, &first);
    assert!(!changed, "a prune moves no generation");
    assert!(!clean, "a pruned consumer must not consume as clean");
}

/// The take was made BEFORE the bytes were read: a store that lands after the
/// snapshot is not in the bytes, so it stays owed even though the copy read the
/// old ones.
/// MUST FAIL if the consume records the page's CURRENT generation (`written`)
/// instead of the snapshot's.
#[test]
fn arch2_copyfast_a_write_after_the_snapshot_stays_owed() {
    crate::arch2::test_on(Some(true));
    let rig = arch2_setup(10_000_000);
    crate::arch2::test_verfast(Some(true));
    crate::arch2::test_copyfast(Some(true));
    let consumer = Arc::new(());
    let block = rig.two / BLOCK;
    let range = (rig.two, rig.two + BLOCK);
    let first = take(&consumer, block, range);
    {
        let mut g = guards();
        backing::written(&mut g, rig.two, KERNEL_PAGE);
    }
    let (changed, clean) = backing::consumed(&consumer, block, &first);
    assert!(changed, "the generation moved after the snapshot");
    assert!(!clean, "bytes read before a store are not clean");
    let next = take(&consumer, block, range);
    assert_ne!(next.dirty & 0x0001, 0, "the part written after the snapshot stays owed");
    assert_eq!(next.dirty & !0x0001, 0, "only that part is owed");
}

/// `Shadow::update_free` hands the range's batched snapshots to
/// `update_backing`, so a dirty block is not re-snapshotted under the lock.
/// MUST FAIL if the carried snapshot is ignored (cf_snapshot stays 0) while the
/// bytes are still copied.
#[test]
fn arch2_copyfast_a_range_consumes_the_batched_snapshot() {
    crate::arch2::test_on(Some(true));
    let rig = arch2_setup(10_000_000);
    crate::arch2::test_verfast(Some(true));
    crate::arch2::test_copyfast(Some(true));
    crate::shadow::test_batch(Some(true));
    let mut bytes = vec![0u8; 2 * BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), (2 * BLOCK) as u64, false);
    let before = crate::arch2::test_count("cf_snapshot");
    let copied = copy.update(rig.two, 2 * BLOCK);
    let after = crate::arch2::test_count("cf_snapshot");
    assert_eq!(copied, 2 * BLOCK, "both dirty blocks are copied");
    assert_eq!(after - before, 2, "both blocks consumed the range's batched take");
    drop(copy);
    crate::shadow::test_batch(None);
}
#[test]
fn arch2_batch_canary_judges_both_arms_and_catches_a_stale_part() {
    let rig = arch2_setup(10_000_000);
    crate::arch2::test_verfast(Some(true));
    crate::arch2::test_copyfast(Some(true));
    crate::arch2::test_canary_rate(Some(1));
    crate::shadow::test_batch(Some(true));
    // Close both views of both blocks so dirty, freshly copied parts can
    // become stable enough to judge.
    let _ = writes(rig.one, rig.one + 2 * BLOCK, true);
    let _ = writes(rig.two, rig.two + 2 * BLOCK, true);
    let mut bytes = vec![0u8; 2 * BLOCK];
    let shadow_bytes = bytes.as_mut_ptr();
    let copy = Shadow::unbacked(rig.two as u64, shadow_bytes, (2 * BLOCK) as u64, false);

    assert_eq!(copy.update(rig.two, 2 * BLOCK), 2 * BLOCK);
    assert!(crate::arch2::test_count("batch_carried") > 0);
    assert_eq!(crate::arch2::test_count("batch_carried_control"), 2);
    assert_eq!(copy.update(rig.two, 2 * BLOCK), 0);
    assert!(crate::arch2::test_count("batch_clean") > 0);
    assert_eq!(crate::arch2::test_count("batch_clean_control"), 2);
    assert_eq!(crate::arch2::test_count("diverge"), 0);

    // Check an actual stale mirror byte via a clean batch, beyond the
    // production scratch control. Suppress VERFAST so it cannot hide BATCH.
    crate::arch2::test_verfast(Some(false));
    crate::arch2::test_copyfast(Some(false));
    // SAFETY: this test owns the backing bytes, and no refresh is in flight.
    unsafe { *shadow_bytes.add(KERNEL_PAGE + 3) ^= 1 };
    copy.update(rig.two, 2 * BLOCK);
    assert_eq!(crate::arch2::test_count("batch_clean_bad"), 1);
    assert_eq!(crate::arch2::test_count("diverge"), 1);
    crate::arch2::test_canary_rate(None);
    crate::shadow::test_batch(None);
}

#[test]
fn arch2_copyfast_rechecks_a_later_blocks_clean_snapshot_after_a_reported_write() {
    let rig = arch2_setup(10_000_000);
    crate::arch2::test_verfast(Some(true));
    crate::arch2::test_copyfast(Some(true));
    crate::arch2::test_canary_rate(Some(0));
    crate::shadow::test_batch(Some(true));
    let mut bytes = vec![0u8; 2 * BLOCK];
    let shadow = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), (2 * BLOCK) as u64, false);
    assert_eq!(shadow.update(rig.two, 2 * BLOCK), 2 * BLOCK);
    // The dirty first block and clean second block are both VERFAST misses:
    // the first batch held dirty snapshots and installed no clean hit.
    let first = rig.one + 8;
    let second = rig.one + BLOCK + 8;
    // SAFETY: addresses belong to the two views of the rig.
    unsafe { (first as *mut u8).write_volatile(1) };
    crate::shadow::arch2_after_backing_take(Some(Box::new(move || {
        // SAFETY: the rig outlives the refresh and this hook.
        unsafe { (second as *mut u8).write_volatile(9) };
        wrote(second, 1);
    })));
    shadow.update(rig.two, 2 * BLOCK);
    assert_eq!(shadow.cpu_side(rig.two + BLOCK + 8, 1), [9], "earlier batch answers cannot hide a write to a later block");
    assert_eq!(crate::arch2::test_count("batch_refresh"), 1, "the stale batch answer was replaced");
    crate::arch2::test_canary_rate(None);
    crate::shadow::test_batch(None);
}

#[test]
fn arch2_copyfast_retries_when_a_carried_take_observes_a_new_generation() {
    let rig = arch2_setup(10_000_000);
    crate::arch2::test_verfast(Some(true));
    crate::arch2::test_copyfast(Some(true));
    crate::shadow::test_batch(Some(true));
    let mut bytes = vec![0u8; 2 * BLOCK];
    let shadow = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), (2 * BLOCK) as u64, false);
    assert_eq!(shadow.update(rig.two, 2 * BLOCK), 2 * BLOCK);
    let at = rig.one + 8;
    // SAFETY: this test owns both views of the rig.
    unsafe { (at as *mut u8).write_volatile(1) };
    crate::shadow::arch2_after_backing_take(Some(Box::new(move || {
        // SAFETY: the rig outlives the refresh and this hook.
        unsafe { ((at + KERNEL_PAGE) as *mut u8).write_volatile(9) };
        wrote(at + KERNEL_PAGE, 1);
    })));
    let before = crate::arch2::test_count("cf_snapshot");
    shadow.update(rig.two, 2 * BLOCK);
    assert!(crate::arch2::test_count("cf_snapshot") > before, "the refresh used a carried dirty mask");
    assert_eq!(shadow.cpu_side(rig.two + KERNEL_PAGE + 8, 1), [9], "an observed new generation was owed before submission");
    crate::shadow::test_batch(None);
}
