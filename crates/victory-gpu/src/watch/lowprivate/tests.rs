//! Askings over the runtime's 32-bit private runs: made allocation by
//! allocation once the reservation is noted (refused as before when it is
//! not); every page written is named, a landing's and the title's alike.

use super::super::{kernel_written, landing};
use super::*;
use windows_sys::Win32::System::Memory as mem;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// 8 pages of 64 KiB laid out as the runtime leaves the reservation:
/// runs (private, write-watched, committed) `[0, 2)` and `[3, 6)`,
/// placeholders `[2, 3)` and `[6, 8)`. The runs are told as the runtime
/// tells them; the reservation is not (the tests do that).
struct Layout {
    base: usize,
}

const PRIVATE: [(usize, usize, bool); 2] = [(0, 2, true), (3, 6, true)];
const HOLES: [(usize, usize); 2] = [(2, 3), (6, 8)];

impl Layout {
    fn new() -> Layout {
        // SAFETY (the block): memory of the test's own.
        unsafe {
            let base = mem::VirtualAlloc2(
                GetCurrentProcess(),
                std::ptr::null(),
                8 * PAGE,
                mem::MEM_RESERVE | mem::MEM_RESERVE_PLACEHOLDER,
                mem::PAGE_NOACCESS,
                std::ptr::null_mut(),
                0,
            ) as usize;
            assert_ne!(base, 0);
            for (a, b) in [(0, 2), (2, 3), (3, 6)] {
                assert_ne!(mem::VirtualFree((base + a * PAGE) as *mut _, (b - a) * PAGE, mem::MEM_RELEASE | mem::MEM_PRESERVE_PLACEHOLDER), 0);
            }
            for (a, b, commit) in PRIVATE {
                let kind = mem::MEM_RESERVE | mem::MEM_REPLACE_PLACEHOLDER | 0x20_0000 | if commit { mem::MEM_COMMIT } else { 0 };
                let at = mem::VirtualAlloc2(
                    GetCurrentProcess(),
                    (base + a * PAGE) as *const _,
                    (b - a) * PAGE,
                    kind,
                    if commit { mem::PAGE_READWRITE } else { mem::PAGE_NOACCESS },
                    std::ptr::null_mut(),
                    0,
                ) as usize;
                assert_eq!(at, base + a * PAGE, "private write-watched memory in a placeholder");
                title_memory_low_private_run(at, (b - a) * PAGE, true);
            }
            Layout { base }
        }
    }

    fn pages(&self) -> (usize, usize) {
        (self.base / PAGE, self.base / PAGE + 8)
    }
}

impl Drop for Layout {
    fn drop(&mut self) {
        // SAFETY: our own allocations and placeholders.
        unsafe {
            for (a, b, _) in PRIVATE {
                title_memory_low_private_run(self.base + a * PAGE, (b - a) * PAGE, false);
                mem::VirtualFree((self.base + a * PAGE) as *mut _, 0, mem::MEM_RELEASE);
            }
            for (a, _) in HOLES {
                mem::VirtualFree((self.base + a * PAGE) as *mut _, 0, mem::MEM_RELEASE);
            }
        }
    }
}

/// The 4 KiB pages an answer names, by address, in order.
fn named(pages: &[(usize, u16)]) -> Vec<usize> {
    let mut out: Vec<usize> = pages
        .iter()
        .flat_map(|&(page, parts)| (0..PARTS).filter(move |p| parts >> p & 1 != 0).map(move |p| page * PAGE + p * KERNEL_PAGE))
        .collect();
    out.sort_unstable();
    out
}

fn write(at: usize, v: u8) {
    // SAFETY: committed read-write memory of the test's own.
    unsafe { (at as *mut u8).write_volatile(v) }
}

/// Not noted: refused across allocations, as before. Noted: asked run by
/// run, and every written page named, no other (randomized); a view the
/// runtime told of in a hole refuses the whole again.
#[test]
fn an_asking_across_the_private_runs_is_made_by_allocation() {
    let layout = Layout::new();
    let (first, last) = layout.pages();
    assert!(kernel_written(first, last).is_none(), "not noted: refused, as before");
    title_memory_low_private(layout.base, 8 * PAGE);
    assert!(kernel_written(first, last).is_some());
    let mut seed = 0x1234_5678_9abc_def1u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let committed: Vec<usize> = PRIVATE.iter().filter(|p| p.2).flat_map(|&(a, b, _)| a..b).collect();
    for round in 0..200 {
        let mut want = Vec::new();
        for _ in 0..(next() % 20) {
            let page = committed[next() as usize % committed.len()];
            let at = layout.base + page * PAGE + next() as usize % PAGE;
            write(at, next() as u8);
            want.push(at & !(KERNEL_PAGE - 1));
        }
        want.sort_unstable();
        want.dedup();
        let got = kernel_written(first, last).expect("asked by allocation");
        assert_eq!(named(&got), want, "round {round}");
    }
    // A view in the hole: the whole is refused, as for any view.
    // SAFETY: a section of the test's own, over the placeholder.
    unsafe {
        let section = mem::CreateFileMappingW(
            windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE,
            std::ptr::null(),
            mem::PAGE_READWRITE,
            0,
            PAGE as u32,
            std::ptr::null(),
        );
        assert!(!section.is_null());
        let hole = layout.base + 2 * PAGE;
        let view = mem::MapViewOfFile3(section, GetCurrentProcess(), hole as *const _, 0, PAGE, mem::MEM_REPLACE_PLACEHOLDER, mem::PAGE_READWRITE, std::ptr::null_mut(), 0);
        assert_eq!(view.Value as usize, hole);
        crate::inplace::title_memory_view(hole, PAGE, section as usize, 0);
        assert!(kernel_written(first, last).is_none(), "a view there: refused");
        crate::inplace::views_gone(hole, PAGE);
        mem::UnmapViewOfFile2(GetCurrentProcess(), view, mem::MEM_PRESERVE_PLACEHOLDER);
        windows_sys::Win32::Foundation::CloseHandle(section);
    }
    assert!(kernel_written(first, last).is_some());
    title_memory_low_private_gone(layout.base);
    assert!(kernel_written(first, last).is_none(), "gone: as before");
}

/// P1-A must-fail: a range straddling the reservation boundary reaches memory
/// OUTSIDE the noted reservation (not a run, no view — private non-view
/// allocations). That part must be ASKED, not skipped as an empty hole, else a
/// partial answer is taken as the whole written set and title writes outside
/// are never sent (stale card bytes). With the hole-skip bug the outside part
/// is never asked and this fails. No real memory is touched (a mock ask).
#[test]
fn a_part_outside_the_reservation_is_asked_not_skipped() {
    let base = 0x1000_0000usize; // arbitrary page-aligned address
    title_memory_low_private(base, 4 * PAGE); // reservation [base, base+4PAGE)
    title_memory_low_private_run(base, 2 * PAGE, true); // run [base, base+2PAGE)
    let mut asked: Vec<(usize, usize)> = Vec::new();
    let got = by_allocation(base, base + 6 * PAGE, |at, to| {
        asked.push((at, to));
        Some(Vec::new())
    });
    title_memory_low_private_run(base, 2 * PAGE, false);
    title_memory_low_private_gone(base);
    assert!(got.is_some(), "the mock ask tells every part");
    // The hole is split by RUNS, not by the reservation boundary, so the part
    // reaching outside is [base+2PAGE, base+6PAGE). It must be ASKED (covers an
    // address outside the reservation), not skipped as an empty hole.
    assert!(
        asked.iter().any(|&(at, to)| at <= base + 5 * PAGE && base + 5 * PAGE < to),
        "the part reaching outside the reservation must be asked, not skipped as a hole; asked {asked:?}"
    );
}

/// A landing of ours and a title write in the same 4 KiB page, and a title
/// write elsewhere: the asking names both pages (no title write is lost),
/// and the counter tells the landed page from the title's.
#[test]
fn a_landing_is_counted_as_ours_and_no_title_write_beside_it_is_lost() {
    let layout = Layout::new();
    let (first, last) = layout.pages();
    title_memory_low_private(layout.base, 8 * PAGE);
    kernel_written(first, last).expect("asked");
    let [ours, title] = NAMED.each_ref().map(|n| n.load(Relaxed));
    let landed = layout.base + 3 * PAGE + 5 * KERNEL_PAGE;
    landing(landed, 64);
    for i in 0..64 {
        write(landed + i, 0x5a);
    }
    // The title, in the same page meanwhile, and in another.
    write(landed + 1000, 0x11);
    let other = layout.base + PAGE + 2 * KERNEL_PAGE;
    write(other, 0x22);
    let got = kernel_written(first, last).expect("asked");
    assert_eq!(named(&got), vec![other, landed], "both pages named: the title's write beside the landing is not lost");
    let [ours_now, title_now] = NAMED.each_ref().map(|n| n.load(Relaxed));
    assert!(ours_now > ours, "the landed page counts as ours");
    assert!(title_now > title, "the other as the title's");
    // Nothing since: nothing named.
    assert!(kernel_written(first, last).expect("asked").is_empty());
    title_memory_low_private_gone(layout.base);
}

/// The joining of a submission's ranges: inside a noted reservation only
/// across gaps of [`GAP`] at most; elsewhere (or not noted) as before.
#[test]
fn inside_the_runs_askings_join_only_small_gaps() {
    use super::super::{AHEAD_GAP, ahead_gap};
    let layout = Layout::new();
    let base = layout.base / PAGE;
    assert_eq!(ahead_gap(AHEAD_GAP, base + 1, base + 5), AHEAD_GAP, "not noted: as before");
    title_memory_low_private(layout.base, 8 * PAGE);
    assert!(GAP < AHEAD_GAP);
    assert_eq!(ahead_gap(AHEAD_GAP, base + 1, base + 5), GAP);
    assert_eq!(ahead_gap(0, base + 1, base + 5), 0, "VICTORY_ASK_TIGHT stays tight");
    assert_eq!(ahead_gap(AHEAD_GAP, base + 100, base + 140), AHEAD_GAP, "beyond the reservation: as before");
    title_memory_low_private_gone(layout.base);
    assert_eq!(ahead_gap(AHEAD_GAP, base + 1, base + 5), AHEAD_GAP);
}

/// What an asking with reset costs by the bytes it walks, on this PC, with
/// and without busy threads beside (`--ignored --nocapture`).
#[test]
#[ignore = "a benchmark"]
fn bench_asking_by_range() {
    use std::sync::atomic::AtomicBool;
    const MB: usize = 1 << 20;
    // SAFETY (the block): memory of the test's own.
    unsafe {
        let size = 100 * MB;
        let base = mem::VirtualAlloc(std::ptr::null(), size, mem::MEM_RESERVE | mem::MEM_COMMIT | 0x20_0000, mem::PAGE_READWRITE) as usize;
        assert_ne!(base, 0);
        std::ptr::write_bytes(base as *mut u8, 1, size);
        let stop = AtomicBool::new(false);
        for busy in [0usize, 12] {
            std::thread::scope(|s| {
                for i in 0..busy {
                    let stop = &stop;
                    s.spawn(move || {
                        let mut other = vec![0u8; 4 * MB];
                        let mut x = 0x9e37_79b9u64 + i as u64;
                        while !stop.load(Relaxed) {
                            other.fill(i as u8);
                            x ^= x << 13;
                            x ^= x >> 7;
                            x ^= x << 17;
                            write(base + (x as usize % size) / 4096 * 4096, 3);
                        }
                    });
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
                for mb in [1usize, 4, 27, 47, 100] {
                    let mut times: Vec<u128> = (0..40)
                        .map(|_| {
                            for k in 0..(2 * mb + 8) {
                                write(base + (k * 7919 % (mb * MB / 4096)) * 4096, 2);
                            }
                            let began = std::time::Instant::now();
                            kernel_written_bytes(base, base + mb * MB);
                            began.elapsed().as_nanos()
                        })
                        .collect();
                    times.sort_unstable();
                    eprintln!("asking with reset, {busy} busy threads, {mb} MB: median {:.1} us, p90 {:.1} us", times[20] as f64 / 1e3, times[36] as f64 / 1e3);
                }
                stop.store(true, Relaxed);
            });
            stop.store(false, Relaxed);
        }
        mem::VirtualFree(base as *mut _, 0, mem::MEM_RELEASE);
    }
}

fn kernel_written_bytes(start: usize, end: usize) -> Option<Vec<(usize, u16)>> {
    super::super::kernel_written_in(start, end)
}
