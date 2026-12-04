// ARCH2-VERFAST (`VICTORY_ARCH2_VERFAST=1`): a clean shared block costs one
// lock-free identity + version check, not a guards take (ARCH2-VERSION-FASTPATH-1).
//
// Oracle for every mutation site: after the mutation, a fast-path hit is only
// allowed where the locked path also answers clean. Each site test runs twice:
// as built (the fast path must miss and the locked path must owe the block), and
// with that site's bump planted away (`backing::test_plant`), where the fast path
// MUST serve a stale clean the locked path contradicts. The planted half is the
// test's must-fail control: if the plant did not produce a stale clean, the test
// could not see a missing bump, and it fails.

use super::*;
use crate::arch2::{self, Cost};
use crate::shadow::Shadow;
use crate::watch::backing::{Site, VerCache};
use std::sync::Arc;

fn store(at: usize, byte: u8) {
    // SAFETY: tests pass live mapped addresses and install the guard handler.
    unsafe { (at as *mut u8).write_volatile(byte) };
}

/// A block of address space nothing else will be given (reserved, never freed),
/// to stand for one more view of a backing.
fn spare_block() -> usize {
    use windows_sys::Win32::System::Memory::{MEM_RESERVE, PAGE_NOACCESS, VirtualAlloc};
    // SAFETY: a fresh reservation; never touched, never freed.
    let at = unsafe { VirtualAlloc(std::ptr::null(), BLOCK, MEM_RESERVE, PAGE_NOACCESS) } as usize;
    assert_ne!(at, 0);
    at / BLOCK
}

/// A consumer of view two that took the block once and then found it clean,
/// with that clean snapshot kept in its cache (as `Shadow::update_backing` does).
struct Cached {
    consumer: Arc<()>,
    cache: VerCache,
    block: usize,
    range: (usize, usize),
    key: (usize, u64),
    version: u64,
}

fn cached_clean(rig: &Arch2Rig) -> Cached {
    let consumer = Arc::new(());
    let block = rig.two / BLOCK;
    let range = (rig.two, rig.two + BLOCK);
    let cache = VerCache::default();
    let first = backing::snapshot(&consumer, block, range, range).unwrap();
    assert_ne!(first.dirty, 0, "first sight owes the block");
    cache.keep(block, Some(&first));
    backing::consumed(&consumer, block, &first);
    let again = backing::snapshot(&consumer, block, range, range).unwrap();
    assert_eq!(again.dirty, 0, "the consumed block is clean");
    cache.keep(block, Some(&again));
    let (key, version) = backing::test_version(&again);
    assert_ne!(version, 0, "the switch keeps a version");
    Cached { consumer, cache, block, range, key, version }
}

impl Cached {
    /// The fast path's answer.
    fn fast(&self) -> bool {
        self.cache.clean(self.range, &[(self.block, self.range)], |_, _| {})[0]
    }

    /// The locked path's answer (the full snapshot body, unchanged).
    fn slow_clean(&self) -> bool {
        backing::snapshot(&self.consumer, self.block, self.range, self.range).is_some_and(|s| s.dirty == 0)
    }
}

/// One mutation against a cached clean block of view two, with `plant` (if any)
/// skipping that site's bump. Returns (fast answer, locked answer) after it.
fn mutate(plant: Option<Site>, prepare: fn(&Arch2Rig), mutation: fn(&Arch2Rig, &Cached)) -> (bool, bool) {
    arch2::test_verfast(Some(true));
    let rig = arch2_setup(10_000_000);
    prepare(&rig);
    let cached = cached_clean(&rig);
    assert!(cached.fast(), "positive control: an unchanged backing is a fast-path hit");
    backing::test_plant(plant);
    mutation(&rig, &cached);
    backing::test_plant(None);
    let fast = cached.fast();
    let slow = cached.slow_clean();
    (fast, slow)
}

fn nothing(_: &Arch2Rig) {}

/// The site test: as built the fast path misses where the locked path owes the
/// block; with `site` planted away the fast path serves the stale clean.
fn site_case(name: &str, site: Site, prepare: fn(&Arch2Rig), mutation: fn(&Arch2Rig, &Cached)) {
    let (fast, slow) = mutate(None, prepare, mutation);
    assert!(!slow, "{name}: the locked path owes the block after the mutation");
    assert!(!fast, "{name}: MUST FAIL: the fast path served a stale clean (a missed bump)");
    let (fast, slow) = mutate(Some(site), prepare, mutation);
    assert!(
        fast && !slow,
        "{name}: with {site:?} planted away the fast path must serve a stale clean (else the test is blind)"
    );
}

/// Told write (`wrote` -> `written` -> `advance` -> `invalidate`).
#[test]
fn arch2_verfast_a_told_write_invalidates() {
    site_case("told write", Site::Invalidate, nothing, |rig, _| wrote(rig.one + 8, 1));
}

/// A title store through the other view faults: the part path bumps in
/// `invalidate` before Windows makes the part writable, and again in `part_open`.
#[test]
fn arch2_verfast_a_part_fault_invalidates() {
    site_case("part fault", Site::Invalidate, nothing, |rig, _| store(rig.one + 8, 7));
}

/// A told writer opens the block whole (`whole_open` -> `advance`).
#[test]
fn arch2_verfast_a_whole_open_invalidates() {
    site_case("whole open", Site::Invalidate, nothing, |rig, _| writing(rig.one + 12 * KERNEL_PAGE + 8, 1));
}

/// The canary's whole-block fallback (`fallback` -> `invalidate`).
#[test]
fn arch2_verfast_a_fallback_invalidates() {
    site_case("fallback", Site::Invalidate, nothing, |rig, _| arch2_fallback_whole(rig.one / BLOCK));
}

/// An alias walk past its limit caps the backing (`join(None)` -> `invalidate`):
/// the locked path then takes the whole range (no snapshot).
#[test]
fn arch2_verfast_a_cap_invalidates() {
    site_case("cap", Site::Invalidate, nothing, |rig, _| backing::test_cap(&mut guards(), rig.one / BLOCK));
}

/// One more view joins the backing, writable (`join` -> `invalidate`).
#[test]
fn arch2_verfast_a_joined_view_invalidates() {
    site_case("join", Site::Invalidate, nothing, |rig, _| {
        backing::test_join(&mut guards(), rig.one / BLOCK, spare_block(), false);
    });
}

/// A mapping change detaches the cached view itself (`forget` unpublishes it).
#[test]
fn arch2_verfast_forgetting_the_view_invalidates() {
    site_case("forget the view", Site::Forget, nothing, |rig, _| title_memory_remapped(rig.two, 2 * BLOCK));
}

/// A mapping change detaches ANOTHER view: the survivors owe WHOLE (`forget`'s
/// survivor bump). Three views, so the cached one is not collapsed (that would
/// unpublish it and hide this site).
#[test]
fn arch2_verfast_forgetting_another_view_invalidates_the_survivors() {
    fn third_view(rig: &Arch2Rig) {
        // Track the backing first (the views join on their first take).
        let range = (rig.two, rig.two + BLOCK);
        backing::snapshot(&Arc::new(()), rig.two / BLOCK, range, range);
        // Closed like the rig's views, so the join exposes nothing.
        backing::test_join(&mut guards(), rig.one / BLOCK, spare_block(), true);
    }
    site_case("forget a survivor's sibling", Site::ForgetSurvivor, third_view, |rig, _| {
        title_memory_remapped(rig.one, 2 * BLOCK)
    });
}

/// A consumer let go as idle (8 frames without asking) starts again from
/// nothing taken: `prune` bumps.
#[test]
fn arch2_verfast_a_pruned_consumer_invalidates() {
    site_case("prune", Site::Prune, nothing, |_, cached| {
        for _ in 0..8 {
            crate::frame::test_advance();
        }
        let other = Arc::new(());
        backing::snapshot(&other, cached.block, cached.range, cached.range);
    });
}

/// A fast-path hit keeps the consumer's last ask, so it is not pruned as idle
/// (else every eighth frame would re-read every clean block whole).
/// MUST FAIL if a hit did not refresh the stamp (the prune test above shows a
/// consumer that does not ask is let go).
#[test]
fn arch2_verfast_hits_keep_the_consumer_from_idling_out() {
    arch2::test_verfast(Some(true));
    let rig = arch2_setup(10_000_000);
    let cached = cached_clean(&rig);
    for _ in 0..20 {
        crate::frame::test_advance();
        assert!(cached.fast());
    }
    let other = Arc::new(());
    backing::snapshot(&other, cached.block, cached.range, cached.range);
    assert!(cached.fast(), "MUST FAIL: the hits did not keep the consumer's last ask, it was pruned");
    assert!(cached.slow_clean(), "the locked path agrees: the consumer still holds the block");
    drop(rig);
}

/// Invariant 2: the view is remapped to another backing BETWEEN the reader's
/// identity read and its version read, and that backing's version coincides
/// with the cached one. The seqlock sends the reader to the lock.
/// Plant (`test_no_seqlock`): the torn pair (old identity, coinciding version)
/// validates and the fast path answers clean for a block that shows another
/// backing.
#[test]
fn arch2_verfast_a_remap_between_the_reads_takes_the_slow_path() {
    fn case(no_seqlock: bool) -> bool {
        arch2::test_verfast(Some(true));
        let rig = arch2_setup(10_000_000);
        let cached = cached_clean(&rig);
        let (block, key, version) = (cached.block, cached.key, cached.version);
        arch2::test_reset();
        backing::test_between(Box::new(move || backing::test_publish(block, (key.0 + 1, key.1), version)));
        backing::test_no_seqlock(no_seqlock);
        let fast = cached.fast();
        backing::test_no_seqlock(false);
        if !no_seqlock {
            assert_eq!(arch2::test_count("vf_seqlock"), 1, "the miss is counted as a seqlock retry");
        }
        drop(rig);
        fast
    }
    assert!(!case(false), "MUST FAIL: a remap between the identity and version reads validated a stale version");
    assert!(case(true), "plant: without the seqlock the torn read validates (else this test is blind)");
}

/// Two views of one backing, by the real refresh: a store through view one
/// moves the version every view's slot shows, so the copy of view two re-reads.
/// Plant (`Site::Invalidate` away): the copy of view two is served its old bytes.
#[test]
fn arch2_verfast_two_views_of_one_backing() {
    fn case(plant: Option<Site>) -> (usize, u8) {
        arch2::test_verfast(Some(true));
        let rig = arch2_setup(10_000_000);
        let mut first = vec![0; BLOCK];
        let mut second = vec![0; BLOCK];
        let a = Shadow::unbacked(rig.one as u64, first.as_mut_ptr(), BLOCK as u64, false);
        let b = Shadow::unbacked(rig.two as u64, second.as_mut_ptr(), BLOCK as u64, false);
        for _ in 0..2 {
            a.update(rig.one, BLOCK);
            b.update(rig.two, BLOCK);
        }
        arch2::test_reset();
        assert_eq!(b.update(rig.two, BLOCK), 0, "the clean block of view two");
        assert_eq!(arch2::test_count("vf_hit"), 1, "positive control: view two's clean block is a fast hit");
        backing::test_plant(plant);
        store(rig.one + 8, 5);
        backing::test_plant(None);
        let bytes = b.update(rig.two, BLOCK);
        let byte = b.cpu_side(rig.two + 8, 1)[0];
        drop(rig);
        (bytes, byte)
    }
    let (bytes, byte) = case(None);
    assert_eq!(bytes, KERNEL_PAGE, "MUST FAIL: the other view's copy was not re-read");
    assert_eq!(byte, 5);
    assert_eq!(arch2::test_count("vf_version"), 1, "the miss is the version the backing moved");
    let (bytes, byte) = case(Some(Site::Invalidate));
    assert_eq!((bytes, byte), (0, 0), "plant: the other view's copy is served stale (else this test is blind)");
}

/// Reachability (CONDUCTOR): on the real refresh path a clean block of a kept
/// snapshot takes no guards lock and counts a hit; off, it takes the lock as
/// before and the fast path never runs (no hit, no miss: NO OBSERVATION).
#[test]
fn arch2_verfast_a_clean_refresh_takes_no_guards_lock() {
    for on in [true, false] {
        arch2::test_verfast(Some(on));
        let rig = arch2_setup(10_000_000);
        let mut bytes = vec![0; BLOCK];
        let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
        copy.update(rig.two, BLOCK);
        copy.update(rig.two, BLOCK);
        arch2::test_reset();
        assert_eq!(copy.update(rig.two, BLOCK), 0, "nothing was written");
        let takes = arch2::test_cost(Cost::TakeLock);
        let asks: u64 = ["vf_hit", "vf_identity", "vf_version", "vf_seqlock", "vf_first"]
            .iter()
            .map(|c| arch2::test_count(c))
            .sum();
        if on {
            assert_eq!(takes, 0, "MUST FAIL: a clean block of a kept snapshot took the guards' lock");
            assert_eq!(arch2::test_count("vf_hit"), 1);
        } else {
            assert!(takes >= 1, "control: off, a clean block takes the guards' lock as before");
            assert_eq!(asks, 0, "off: the fast path is never consulted");
        }
        drop(rig);
    }
}

/// The fast path is consulted at all in a wrapped test (not a vacuous pass).
fn asked() -> u64 {
    ["vf_hit", "vf_identity", "vf_version", "vf_seqlock", "vf_first"].iter().map(|c| arch2::test_count(c)).sum()
}

// The epoch tests of a1e4a9106 with VERFAST on: the epoch/submission rules
// apply unchanged (a write between epochs is still re-read).

#[test]
fn arch2_verfast_epoch_two_takes_of_an_open_block_share_one_materialization() {
    arch2::test_verfast(Some(true));
    super::epoch_tests::arch2_epoch_two_takes_of_an_open_block_share_one_materialization();
    assert!(asked() > 0, "the fast path was consulted");
}

#[test]
fn arch2_verfast_epoch_a_write_between_epochs_is_read_again() {
    arch2::test_verfast(Some(true));
    super::epoch_tests::arch2_epoch_a_write_between_epochs_is_read_again();
    assert!(asked() > 0, "the fast path was consulted");
}

#[test]
fn arch2_verfast_epoch_two_views_of_one_backing_share_one_materialization() {
    arch2::test_verfast(Some(true));
    super::epoch_tests::arch2_epoch_two_views_of_one_backing_share_one_materialization();
    assert!(asked() > 0, "the fast path was consulted");
}

#[test]
fn arch2_verfast_epoch_a_write_during_materialization_is_owed_by_the_next_epoch() {
    arch2::test_verfast(Some(true));
    super::epoch_tests::arch2_epoch_a_write_during_materialization_is_owed_by_the_next_epoch();
}

// The round-2 refresh tests with VERFAST on.

#[test]
fn arch2_verfast_refresh_reads_repeated_stores_through_the_other_view() {
    arch2::test_verfast(Some(true));
    super::arch2_refresh_reads_repeated_stores_through_the_other_view();
    assert!(asked() > 0, "the fast path was consulted");
}

#[test]
fn arch2_verfast_refresh_copies_a_whole_open_through_the_other_view() {
    arch2::test_verfast(Some(true));
    super::arch2_refresh_copies_a_whole_open_through_the_other_view();
}

#[test]
fn arch2_verfast_consuming_one_copy_leaves_the_second_dirty() {
    arch2::test_verfast(Some(true));
    super::arch2_consuming_one_copy_leaves_the_second_dirty();
    assert!(asked() > 0, "the fast path was consulted");
}

#[test]
fn arch2_verfast_a_take_only_consumes_its_generation_snapshot() {
    arch2::test_verfast(Some(true));
    super::arch2_a_take_only_consumes_its_generation_snapshot();
}

// --- review P1-2: the canary keeps VERFAST on and re-checks fast hits ---

/// With the canary on the fast path stays active, and a re-checked fast hit
/// that the locked path contradicts while the slot still validates is counted
/// as `verfast_stale` (then taken by the locked path, so the copy is right).
/// Plant (`Site::Invalidate` away on a store through the other view): the fast
/// path serves a stale clean; the re-check MUST count it. Without the re-check
/// (or with a blind one) `vf_stale` stays 0 and this test fails.
#[test]
fn arch2_verfast_canary_counts_a_stale_fast_hit() {
    fn case(plant: Option<Site>) -> (u64, u64, u64, u8) {
        arch2::test_verfast(Some(true));
        let rig = arch2_setup(10_000_000);
        arch2::test_canary_rate(Some(64));
        arch2::test_verfast_check_every(Some(1));
        let mut first = vec![0; BLOCK];
        let mut second = vec![0; BLOCK];
        let a = Shadow::unbacked(rig.one as u64, first.as_mut_ptr(), BLOCK as u64, false);
        let b = Shadow::unbacked(rig.two as u64, second.as_mut_ptr(), BLOCK as u64, false);
        for _ in 0..2 {
            a.update(rig.one, BLOCK);
            b.update(rig.two, BLOCK);
        }
        arch2::test_reset();
        assert_eq!(b.update(rig.two, BLOCK), 0, "the clean block of view two");
        assert_eq!(arch2::test_count("vf_hit"), 1, "positive control: with the canary on the fast path stays on");
        assert_eq!(arch2::test_count("vf_checked"), 1, "positive control: the hit was re-checked");
        assert_eq!(arch2::test_count("vf_stale"), 0, "an unchanged backing re-checks clean");
        assert_eq!(arch2::test_count("vf_agree"), 1, "the stable hit was judged");
        backing::test_plant(plant);
        store(rig.one + 8, 5);
        backing::test_plant(None);
        arch2::test_reset();
        b.update(rig.two, BLOCK);
        let byte = b.cpu_side(rig.two + 8, 1)[0];
        let counts = (arch2::test_count("vf_hit"), arch2::test_count("vf_checked"), arch2::test_count("vf_stale"));
        drop(rig);
        (counts.0, counts.1, counts.2, byte)
    }
    let (_, _, stale, byte) = case(None);
    assert_eq!(stale, 0, "as built: the version moved, no stale hit");
    assert_eq!(byte, 5);
    let (hits, checked, stale, byte) = case(Some(Site::Invalidate));
    assert_eq!((hits, checked), (1, 1), "plant: the stale clean was a fast hit and was re-checked");
    assert!(stale > 0, "MUST FAIL: a planted missing bump served a stale clean and verfast_stale did not count it");
    assert_eq!(byte, 5, "the stale hit then takes the locked path");
}

#[test]
fn arch2_verfast_replacement_cannot_judge_the_original_hit() {
    use backing::Recheck;

    arch2::test_verfast(Some(true));
    let rig = arch2_setup(10_000_000);
    let cached = cached_clean(&rig);
    let mut stamp = None;
    let items = [(cached.block, cached.range)];
    assert!(cached.cache.clean(cached.range, &items, |_, hit| stamp = Some(hit))[0]);
    let original = stamp.unwrap();

    // A closed view joins. The old stamp expires, but this consumer still
    // holds the content, so the new version can be cached as clean.
    backing::test_join(&mut guards(), rig.one / BLOCK, spare_block(), true);
    let replacement = backing::snapshot(&cached.consumer, cached.block, cached.range, cached.range).unwrap();
    assert_eq!(replacement.dirty, 0);
    assert_ne!(backing::test_version(&replacement), (cached.key, cached.version));
    cached.cache.keep(cached.block, Some(&replacement));
    assert!(cached.cache.clean(cached.range, &items, |_, hit| stamp = Some(hit))[0]);
    let recheck = |hit| VerCache::recheck(hit, &cached.consumer, cached.block, cached.range, cached.range);
    assert_eq!(recheck(stamp.unwrap()), Recheck::Agree, "replacement is a judgeable clean hit");
    assert_eq!(recheck(original), Recheck::Raced, "MUST FAIL if the replacement judges the original hit");

    // The replacement still hits when another lifetime ends. The locked
    // snapshot prunes that consumer and bumps the version during the re-check.
    let other = Arc::new(());
    assert!(backing::snapshot(&other, cached.block, cached.range, cached.range).is_some());
    drop(other);
    assert!(cached.fast(), "prune has not run yet");
    assert_eq!(recheck(stamp.unwrap()), Recheck::Raced, "MUST FAIL if snapshot maintenance is ignored");
    assert!(!cached.fast(), "prune advanced the replacement's version");
    assert!(cached.slow_clean(), "the surviving consumer still holds the content");
}

// --- review P1-3: the part fault bumps BEFORE the part is made writable ---

thread_local! {
    static PROBE_CACHED: std::cell::RefCell<Option<Cached>> = const { std::cell::RefCell::new(None) };
    static PROBE_FAST: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// `open_part` calls `invalidate` (a bump) before the RW change; `part_open`
/// bumps again afterwards, so the part-fault site test cannot tell the first
/// bump is missing. `ARCH2_OPEN_PROBE` runs right after the RW change, still
/// under the lock: a store through the page could land from that point, so a
/// cached clean of the other view MUST already miss there.
/// Removing that bump (keeping its PUBLISHED clears) makes the probe see a hit.
#[test]
fn arch2_verfast_the_part_fault_bumps_before_the_page_is_writable() {
    arch2::test_verfast(Some(true));
    let rig = arch2_setup(10_000_000);
    let cached = cached_clean(&rig);
    assert!(cached.fast(), "positive control: an unchanged backing is a fast-path hit");
    PROBE_CACHED.with(|c| *c.borrow_mut() = Some(cached));
    PROBE_FAST.set(None);
    ARCH2_OPEN_PROBE.set(Some(|_| {
        let fast = PROBE_CACHED.with(|c| c.borrow().as_ref().map(|c| c.fast()));
        PROBE_FAST.set(fast);
    }));
    store(rig.one + 8, 7);
    let cached = PROBE_CACHED.with(|c| c.borrow_mut().take()).unwrap();
    let fast = PROBE_FAST.get();
    assert!(fast.is_some(), "reachability: the store took the part path and ran the probe");
    assert_eq!(fast, Some(false), "MUST FAIL: the page was writable while the cached clean of the other view still validated");
    assert!(!cached.slow_clean(), "the locked path owes the block");
    drop(rig);
}
