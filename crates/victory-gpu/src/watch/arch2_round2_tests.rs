use super::*;
use crate::arch2::{self, Cost};
use crate::shadow::{Shadow, arch2_after_backing_take};
use windows_sys::Win32::System::Memory::{
    FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, UnmapViewOfFile,
};

struct Alias {
    at: usize,
    registered: bool,
}

impl Alias {
    fn new(section: usize, registered: bool) -> Self {
        // SAFETY: the fixture owns the live section.
        let at =
            unsafe { MapViewOfFile(section as *mut _, FILE_MAP_WRITE, 0, 0, BLOCK) }.Value as usize;
        assert_ne!(at, 0);
        if registered {
            crate::inplace::title_memory_view(at, BLOCK, section, 0);
        }
        Self { at, registered }
    }
}

impl Drop for Alias {
    fn drop(&mut self) {
        if self.registered {
            title_memory_remapped(self.at, BLOCK);
        }
        // SAFETY: this fixture owns the mapping.
        unsafe {
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS {
                Value: self.at as *mut _,
            })
        };
    }
}

fn store(at: usize, byte: u8) {
    // SAFETY: tests pass live mapped addresses and install the guard handler.
    unsafe { (at as *mut u8).write_volatile(byte) };
}

#[test]
fn arch2_adaptive_keeps_hot_parts_open_then_backs_off() {
    let rig = arch2_setup(0);
    adaptive::TEST_CLOCK.set(Some(100));
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    store(rig.one + 8, 1);
    copy.update(rig.two, BLOCK);
    copy.update(rig.two, BLOCK);
    assert!(!writable(rig.one));

    adaptive::TEST_CLOCK.set(Some(104));
    store(rig.one + 8, 2);
    copy.update(rig.two, BLOCK);
    copy.update(rig.two, BLOCK);
    assert!(writable(rig.one), "a quick re-fault keeps this part open");
    store(rig.one + 8, 3);
    store(rig.one + KERNEL_PAGE + 8, 4);
    copy.update(rig.two, BLOCK);
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [3]);
    copy.update(rig.two, BLOCK);
    assert!(
        writable(rig.one) && !writable(rig.one + KERNEL_PAGE),
        "the cold part still closes"
    );
    assert_eq!(arch2::test_cost(Cost::Refault), 1);

    adaptive::TEST_CLOCK.set(Some(137));
    copy.update(rig.two, BLOCK);
    assert!(!writable(rig.one), "the expired part gets another trial");
    adaptive::TEST_CLOCK.set(Some(141));
    store(rig.one + 8, 5);
    copy.update(rig.two, BLOCK);
    adaptive::TEST_CLOCK.set(Some(175));
    copy.update(rig.two, BLOCK);
    assert!(
        writable(rig.one),
        "a second quick re-fault doubles the delay"
    );
    adaptive::TEST_CLOCK.set(Some(206));
    copy.update(rig.two, BLOCK);
    assert!(!writable(rig.one));
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [5]);
    assert_eq!(arch2::test_cost(Cost::Cooled), 2);
}

#[test]
fn arch2_adaptive_expensive_block_stays_whole_until_cool() {
    let rig = arch2_setup(0);
    adaptive::TEST_CLOCK.set(Some(100));
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    for k in 0..3 {
        store(rig.one + k * KERNEL_PAGE, k as u8 + 1);
    }
    assert_eq!(arch2::test_cost(Cost::Whole), 1);
    assert_eq!(copy.update(rig.two, BLOCK), BLOCK);
    assert_eq!(copy.update(rig.two, BLOCK), BLOCK);
    assert!(writable(rig.one + 15 * KERNEL_PAGE));
    store(rig.one + 15 * KERNEL_PAGE, 9);
    adaptive::TEST_CLOCK.set(Some(133));
    copy.update(rig.two, BLOCK);
    assert!(!writable(rig.one + 15 * KERNEL_PAGE));
    assert_eq!(copy.cpu_side(rig.two + 15 * KERNEL_PAGE, 1), [9]);
}

#[test]
fn arch2_adaptive_adjacent_parts_close_with_one_call_and_use_cached_aliases() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    let walks = arch2::test_cost(Cost::Alias);
    for k in 0..2 {
        store(rig.one + k * KERNEL_PAGE, 8);
    }
    assert_eq!(
        arch2::test_cost(Cost::Alias),
        walks,
        "registered faults use the cached backing"
    );
    copy.update(rig.two, BLOCK);
    let calls = arch2::test_cost(Cost::Rearm);
    copy.update(rig.two, BLOCK);
    assert_eq!(
        arch2::test_cost(Cost::Rearm) - calls,
        1,
        "adjacent exposed parts form one call"
    );
    assert!(!writable(rig.one) && !writable(rig.one + KERNEL_PAGE));
    for stage in [
        Cost::Open,
        Cost::FaultGeneration,
        Cost::TakeGeneration,
        Cost::SharedCopy,
        Cost::FaultLock,
        Cost::TakeLock,
    ] {
        assert!(
            arch2::test_cost(stage) != 0,
            "bench-style fault and take exercise the cost counters"
        );
    }
}

#[test]
fn arch2_adaptive_unshared_tell_does_not_take_the_backing_lock() {
    let rig = arch2_setup(0);
    let (section, addr) = super::super::tests::one_view(BLOCK);
    let takes = TAKES.with(|n| n.get());
    let backing_locks = arch2::test_cost(Cost::TakeLock);
    wrote(addr + 8, 1);
    assert_eq!(TAKES.with(|n| n.get()), takes);
    assert_eq!(arch2::test_cost(Cost::TakeLock), backing_locks);
    drop_views(section, &[addr], BLOCK);
    drop(rig);
}

thread_local! {
    static OPEN_ALIAS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static OPEN_WAS_PUBLISHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[test]
fn arch2_adaptive_fault_unpublishes_all_views_before_the_page_is_writable() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    let _ = writes_with(rig.one, rig.one + BLOCK, true, false);
    assert!(
        PUBLISHED.any(rig.two / BLOCK, rig.two / BLOCK + 1),
        "the alias hot path is armed"
    );
    OPEN_ALIAS.set(rig.two / BLOCK);
    OPEN_WAS_PUBLISHED.set(true);
    ARCH2_OPEN_PROBE.set(Some(|block| {
        let alias = OPEN_ALIAS.get();
        OPEN_WAS_PUBLISHED.set(PUBLISHED.any(block, block + 1) || PUBLISHED.any(alias, alias + 1));
    }));
    store(rig.one + 8, 17);
    assert!(
        !OPEN_WAS_PUBLISHED.get(),
        "another thread could store and observe an obsolete journal"
    );
    copy.update(rig.two, BLOCK);
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [17]);
}

#[test]
fn arch2_round2_remap_while_every_view_is_open() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.one as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.one, BLOCK);
    writing(rig.one, BLOCK);
    writing(rig.two, BLOCK);
    assert!(writable(rig.one) && writable(rig.two));
    let third = Alias::new(rig.section, true);
    copy.update(rig.one, BLOCK);
    copy.update(rig.one, BLOCK);
    store(third.at + 15, 97);
    copy.update(rig.one, BLOCK);
    assert_eq!(
        copy.cpu_side(rig.one + 15, 1),
        [97],
        "new view must join the backing"
    );
}

#[test]
fn arch2_round2_canary_does_not_judge_open_or_unconsumed_parts() {
    let rig = arch2_setup(10_000_000);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    store(rig.one + 9, 3);
    store(rig.one + KERNEL_PAGE + 9, 4);
    crate::arch2::test_canary_rate(Some(1));
    copy.update(rig.two, KERNEL_PAGE);
    assert_eq!(
        crate::arch2::test_count("diverge"),
        0,
        "an unconsumed open part is not judged"
    );
    assert!(crate::arch2::test_count("unjudged") >= 2);
    assert!(
        crate::arch2::test_count("samples") > 0,
        "protected current parts were judged"
    );
}

#[test]
fn arch2_round2_clean_canary_fires_on_untold_store() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    let plant = Alias::new(rig.section, false);
    store(plant.at + 3, 92);
    crate::arch2::test_canary_rate(Some(1));
    assert_eq!(copy.update(rig.two, BLOCK), 0);
    assert_eq!(
        crate::arch2::test_count("diverge"),
        1,
        "the zero-byte take must still be sampled"
    );
}

#[test]
fn arch2_round2_clean_page_uses_one_journal_note() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    let (_, first) = writes_with(rig.two, rig.two + BLOCK, true, false).unwrap();
    let (_, second) = writes_with(rig.two, rig.two + BLOCK, true, false).unwrap();
    assert_eq!(
        first, second,
        "journal must not flush a protected current backing twice"
    );
    assert!(!first.is_empty());
    assert!(
        copy.arch2_test_page_stamp(rig.two) >= first[0].1,
        "a whole take records its journal stamp"
    );
    store(rig.one + 7, 42);
    let (_, changed) = writes_with(rig.two, rig.two + BLOCK, true, false).unwrap();
    assert_ne!(
        changed, second,
        "writers invalidate journal state across the aliases"
    );
}

#[test]
fn arch2_round2_subpart_ask_does_not_block_rearm() {
    let rig = arch2_setup(10_000_000);
    let mut a = vec![0; BLOCK];
    let mut b = vec![0; BLOCK];
    let full = Shadow::unbacked(rig.one as u64, a.as_mut_ptr(), BLOCK as u64, false);
    let edge = Shadow::unbacked(rig.two as u64, b.as_mut_ptr(), BLOCK as u64, false);
    full.update(rig.one, BLOCK);
    edge.update(rig.two + 4, 32);
    store(rig.one + 8, 24);
    full.update(rig.one, BLOCK);
    REST_IN_TEST.with(|r| r.set(std::time::Duration::ZERO));
    full.update(rig.one, BLOCK);
    assert!(
        !writable(rig.one),
        "a partial request cannot keep the backing open"
    );
    edge.update(rig.two + 4, 32);
    assert_eq!(edge.cpu_side(rig.two + 8, 1), [24]);
}

#[test]
fn arch2_round2_two_copies_rearm_and_the_idle_copy_retakes_whole() {
    let rig = arch2_setup(10_000_000);
    let mut a = vec![0; BLOCK];
    let mut b = vec![0; BLOCK];
    let active = Shadow::unbacked(rig.one as u64, a.as_mut_ptr(), BLOCK as u64, false);
    let idle = Shadow::unbacked(rig.two as u64, b.as_mut_ptr(), BLOCK as u64, false);
    active.update(rig.one, BLOCK);
    idle.update(rig.two, BLOCK);
    store(rig.one + 8, 67);
    active.update(rig.one, BLOCK);
    assert_eq!(
        idle.cpu_side(rig.two + 8, 1),
        [0],
        "the first consumer did not update the second"
    );
    for _ in 0..8 {
        crate::frame::test_advance();
    }
    REST_IN_TEST.with(|r| r.set(std::time::Duration::ZERO));
    active.update(rig.one, BLOCK);
    assert!(!writable(rig.one), "the idle copy left the re-arm set");
    assert_eq!(
        idle.update(rig.two, BLOCK),
        BLOCK,
        "an expired copy owes a whole take"
    );
    assert_eq!(idle.cpu_side(rig.two + 8, 1), [67]);
}

#[test]
fn arch2_round2_rearm_is_before_the_take() {
    let rig = arch2_setup(10_000_000);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    store(rig.one + 8, 12);
    copy.update(rig.two, BLOCK);
    store(rig.one + 8, 47);
    REST_IN_TEST.with(|r| r.set(std::time::Duration::ZERO));
    assert_eq!(
        copy.update(rig.two, BLOCK),
        KERNEL_PAGE,
        "the close and its final read take one part once"
    );
    assert!(!writable(rig.one));
    assert_eq!(copy.cpu_side(rig.two + 8, 1), [47]);
}

#[test]
fn arch2_round2_defers_to_whole_reads_above_the_view_cap() {
    let rig = arch2_setup(0);
    let aliases: Vec<_> = (0..MANY_VIEWS - 1)
        .map(|_| Alias::new(rig.section, true))
        .collect();
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.one as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.one, BLOCK);
    copy.update(rig.one, BLOCK);
    assert!(
        writable(aliases[0].at),
        "over-cap pages are never re-armed by ARCH-2"
    );
    store(aliases[0].at + 8, 32);
    assert_eq!(copy.update(rig.one, BLOCK), BLOCK);
    assert_eq!(copy.cpu_side(rig.one + 8, 1), [32]);
}

#[test]
fn arch2_round2_store_from_new_alias_during_a_shadow_take() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.one as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.one, BLOCK);
    writing(rig.one, BLOCK);
    writing(rig.two, BLOCK);
    let third = Alias::new(rig.section, true);
    copy.update(rig.one, BLOCK);
    copy.update(rig.one, BLOCK);
    // A new consumer needs a take without a setup fault that would register
    // the missing alias before the write we inject during the refresh.
    let mut second_bytes = vec![0; BLOCK];
    let second = Shadow::unbacked(
        rig.one as u64,
        second_bytes.as_mut_ptr(),
        BLOCK as u64,
        false,
    );
    let late = third.at + KERNEL_PAGE + 8;
    arch2_after_backing_take(Some(Box::new(move || store(late, 98))));
    second.update(rig.one, BLOCK);
    assert_eq!(
        second.cpu_side(rig.one + KERNEL_PAGE + 8, 1),
        [98],
        "the later generation was not consumed by the first take"
    );
}

/// FULL-ARCH (PROT-OWNER composition, CP/LD rules: one owner of title-page
/// protection): an ARCH-2 part open goes through the arbiter. Positive control:
/// with no lease, the part opens (returns 1) and the arbiter holds no guard on
/// that page any more (a direct VirtualProtect would leave the guard hold
/// recorded: that mutation fails here). Must-fail case for the lease: a part a
/// read lease holds is NOT opened (returns 0, the page stays read-only with the
/// lease hold intact, the whole-block path takes the fault).
#[test]
fn full_arch_part_open_goes_through_the_arbiter_and_never_opens_a_leased_part() {
    let rig = arch2_setup(0);
    let mut bytes = vec![0; BLOCK];
    let copy = Shadow::unbacked(rig.two as u64, bytes.as_mut_ptr(), BLOCK as u64, false);
    copy.update(rig.two, BLOCK);
    let leased = rig.one + 3 * KERNEL_PAGE + 8;
    let page = leased & !(KERNEL_PAGE - 1);
    let has_guard = |at: usize| crate::prot::holds_on(at).iter().any(|&(k, _)| k == crate::prot::Kind::Guard);
    assert!(has_guard(page), "the asking guarded the block through the arbiter");
    assert!(!writable(rig.one), "guarded read-only");

    // Lease on the part: ARCH-2 must not open it.
    let (holds, _) = crate::prot::hold(page, KERNEL_PAGE, crate::prot::Kind::Lease, 0xF0A1);
    assert_eq!(holds.len(), 1);
    {
        let mut g = guards();
        assert_eq!(open_part(&mut g, leased), 0, "a leased part goes to the whole-block path");
    }
    assert!(crate::prot::lease_holds(page), "the lease hold stands");
    assert!(!writable(page), "a leased part stays read-only");
    let _ = crate::prot::drop_owner(page, KERNEL_PAGE, crate::prot::Kind::Lease, 0xF0A1);

    // No lease on another part: opened through the arbiter.
    let free = rig.one + 5 * KERNEL_PAGE + 8;
    let free_page = free & !(KERNEL_PAGE - 1);
    assert!(has_guard(free_page));
    {
        let mut g = guards();
        assert_eq!(open_part(&mut g, free), 1, "an unleased part opens");
    }
    assert!(!has_guard(free_page), "the arbiter dropped the part's guard hold (not a raw protection change)");
    assert!(writable(free_page), "the part is writable");
    assert!(has_guard(rig.one), "the other parts keep their guard holds");
    copy.update(rig.two, BLOCK);
}
