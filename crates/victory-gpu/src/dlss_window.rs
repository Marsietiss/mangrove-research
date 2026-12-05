//! `VICTORY_DLSS_WINDOW_HOLD=1` (launch, off by default): the title's address
//! window kept whole while NVIDIA's libraries load.
//!
//! Ported from Darner (GPL-3.0-or-later), commit e6245bf:
//! crates/darner-gpu/src/title_window.rs L1-L160, its call sites
//! crates/darner-gpu/src/streamline.rs L1264-L1267 (`device_made`) and
//! crates/darner-hle/src/modules/xmem.rs L552-L554 (`XMemVirtualAlloc`).
//! Changed here: the switch's name, the window's top taken from the title's
//! address bits (2^37, as `xmem::TITLE_TOP_BITS`), and the gate also taken by
//! the large-block reservation of `XMemAlloc` (`watched_reservation`), which
//! picks its place in the same window.
//!
//! Why (Darner's finding, not measured here): loading DLSS (`slSetD3DDevice`:
//! NGX and CUDA) made two private reservations of tens of GB at round
//! addresses inside [4 GiB, 128 GiB), the window the title reserves its
//! memory in and the card's by-address directory reaches. The window's
//! largest free run fell from ~53 GB to ~4 GB; the title's multi-GB heap then
//! found no room at first, and on smaller PCs a 2.2-2.5 GB request was refused
//! and the title ended at start.
//!
//! With the switch, every free run of the window is reserved (address space
//! only, no memory) for the time of the load, so the driver's reservations go
//! elsewhere, and given back after it. The title's own reservations that pick
//! their place wait for that time ([`allocating`]). Off: nothing is reserved
//! and no lock is taken.

use std::sync::{RwLock, RwLockReadGuard};

/// The window: [4 GiB, 2^37).
const LOWEST: usize = 4 << 30;
const HIGHEST: usize = 1 << 37;
/// Windows' allocation granularity.
const GRANULE: usize = 64 << 10;

static GATE: RwLock<()> = RwLock::new(());

/// Taken by the title's reservations that pick their own place in the
/// window, so none falls in the time the window is held. Off: `None`, no
/// lock is taken (the old path).
pub fn allocating() -> Option<RwLockReadGuard<'static, ()>> {
    on().then(read_gate)
}

fn read_gate() -> RwLockReadGuard<'static, ()> {
    GATE.read().unwrap_or_else(|e| e.into_inner())
}

victory_core::launch_var!("VICTORY_DLSS_WINDOW_HOLD", "0", "The title's address window held while NVIDIA's DLSS libraries load, so none of their memory lands in it (1)");

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_DLSS_WINDOW_HOLD"))
}

/// The window's free runs reserved, given back when dropped.
pub(crate) struct Hold {
    runs: Vec<usize>,
    bytes: usize,
    _gate: std::sync::RwLockWriteGuard<'static, ()>,
}

/// Holds the window when the switch is on.
pub(crate) fn hold() -> Option<Hold> {
    on().then(hold_now)
}

/// Holds the window (whatever the switch says).
fn hold_now() -> Hold {
    let gate = GATE.write().unwrap_or_else(|e| e.into_inner());
    let (runs, bytes) = reserve_free_runs();
    tracing::info!(
        runs = runs.len(),
        mb = bytes >> 20,
        "title window held while NVIDIA's libraries load (VICTORY_DLSS_WINDOW_HOLD=1)"
    );
    Hold { runs, bytes, _gate: gate }
}

impl Drop for Hold {
    fn drop(&mut self) {
        release(&self.runs);
        tracing::info!(runs = self.runs.len(), mb = self.bytes >> 20, "title window given back");
    }
}

/// The free runs of the window as granule-aligned (start, length).
fn free_runs(query: impl Fn(usize) -> Option<(usize, usize, bool)>) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = LOWEST;
    while at < HIGHEST {
        let Some((base, size, free)) = query(at) else { break };
        let end = base.saturating_add(size).min(HIGHEST);
        if free {
            let start = at.max(base).next_multiple_of(GRANULE);
            let stop = end / GRANULE * GRANULE;
            if stop > start {
                out.push((start, stop - start));
            }
        }
        if end <= at {
            break;
        }
        at = end;
    }
    out
}

#[cfg(windows)]
fn query(at: usize) -> Option<(usize, usize, bool)> {
    use std::ffi::c_void;
    use windows_sys::Win32::System::Memory::{MEM_FREE, MEMORY_BASIC_INFORMATION, VirtualQuery};
    // SAFETY: a plain structure, filled by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a query of our own address space into a structure of ours.
    let n = unsafe { VirtualQuery(at as *const c_void, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) };
    (n != 0).then_some((info.BaseAddress as usize, info.RegionSize, info.State == MEM_FREE))
}

#[cfg(windows)]
fn reserve_free_runs() -> (Vec<usize>, usize) {
    use std::ffi::c_void;
    use windows_sys::Win32::System::Memory::{MEM_RESERVE, PAGE_NOACCESS, VirtualAlloc};
    let (mut runs, mut bytes) = (Vec::new(), 0);
    for (start, len) in free_runs(query) {
        // SAFETY: address space only, in a run that was free.
        let got = unsafe { VirtualAlloc(start as *const c_void, len, MEM_RESERVE, PAGE_NOACCESS) };
        if !got.is_null() {
            runs.push(got as usize);
            bytes += len;
        }
    }
    (runs, bytes)
}

#[cfg(not(windows))]
fn reserve_free_runs() -> (Vec<usize>, usize) {
    (Vec::new(), 0)
}

#[cfg(windows)]
fn release(runs: &[usize]) {
    use windows_sys::Win32::System::Memory::{MEM_RELEASE, VirtualFree};
    for &at in runs {
        // SAFETY: a reservation of ours, released whole.
        unsafe { VirtualFree(at as *mut std::ffi::c_void, 0, MEM_RELEASE) };
    }
}

#[cfg(not(windows))]
fn release(_: &[usize]) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_runs_are_cut_to_granules_inside_the_window() {
        const G: usize = GRANULE;
        // A taken run, a free one off the granule, a taken one, a free one past the top.
        let regions = [
            (LOWEST, 10 * G, false),
            (LOWEST + 10 * G, 5 * G + 4096, true),
            (LOWEST + 15 * G + 4096, 3 * G - 4096, false),
            (LOWEST + 18 * G, HIGHEST, true),
        ];
        let query = |at: usize| regions.iter().find(|(b, s, _)| at >= *b && at < b + s).copied();
        let runs = free_runs(query);
        assert_eq!(runs, [(LOWEST + 10 * G, 5 * G), (LOWEST + 18 * G, HIGHEST - LOWEST - 18 * G)]);
    }

    /// A reservation of `bytes` that picks its place inside the window, as
    /// the title's do (`VirtualAlloc2` with address requirements), released
    /// at once. Whether it found room.
    #[cfg(windows)]
    fn room_in_window(bytes: usize) -> bool {
        use std::ffi::c_void;
        use windows_sys::Win32::System::Memory::{
            MEM_ADDRESS_REQUIREMENTS, MEM_EXTENDED_PARAMETER, MEM_RELEASE, MEM_RESERVE, MemExtendedParameterAddressRequirements,
            PAGE_NOACCESS, VirtualAlloc2, VirtualFree,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        let mut requirements = MEM_ADDRESS_REQUIREMENTS {
            LowestStartingAddress: LOWEST as *mut c_void,
            HighestEndingAddress: (HIGHEST - 1) as *mut c_void,
            Alignment: 0,
        };
        // SAFETY: a plain structure, filled below.
        let mut parameter: MEM_EXTENDED_PARAMETER = unsafe { std::mem::zeroed() };
        parameter.Anonymous1._bitfield = MemExtendedParameterAddressRequirements as u64;
        parameter.Anonymous2.Pointer = (&raw mut requirements).cast();
        // SAFETY: address space only, one live requirements record.
        let at = unsafe {
            VirtualAlloc2(GetCurrentProcess(), std::ptr::null(), bytes, MEM_RESERVE, PAGE_NOACCESS, &mut parameter, 1)
        };
        if at.is_null() {
            return false;
        }
        // SAFETY: the reservation just made, released whole.
        unsafe { VirtualFree(at, 0, MEM_RELEASE) };
        true
    }

    /// Must-fail control: the hold leaves the driver no room in the window.
    /// Without the hold (the switch off, or `reserve_free_runs` reverted to
    /// reserve nothing) a 1 GiB reservation inside the window is made, and
    /// this test fails at the middle assertion.
    #[cfg(windows)]
    #[test]
    fn a_hold_leaves_no_room_in_the_window_and_gives_all_back() {
        const GIB: usize = 1 << 30;
        assert!(room_in_window(GIB), "the window has room before the hold");
        let hold = hold_now();
        assert!(hold.bytes > 0, "the hold reserved nothing");
        assert!(!room_in_window(GIB), "a 1 GiB reservation found room in the window during the hold");
        let free_now: usize = free_runs(query).iter().map(|r| r.1).sum();
        // (Other test threads may free a little meanwhile.)
        assert!(free_now < hold.bytes / 100, "{free_now} of {} still free", hold.bytes);
        drop(hold);
        assert!(room_in_window(GIB), "the window was not given back");
    }

    /// The title's own reservations wait while the window is held: the gate
    /// cannot be taken for reading during the hold, and can after it.
    #[cfg(windows)]
    #[test]
    fn title_reservations_wait_for_the_hold() {
        let hold = hold_now();
        assert!(GATE.try_read().is_err(), "a title reservation could run during the hold");
        drop(hold);
        assert!(GATE.try_read().is_ok());
        drop(read_gate());
    }

    /// Off (the default): nothing is held.
    #[test]
    fn off_holds_nothing() {
        if std::env::var_os("VICTORY_DLSS_WINDOW_HOLD").is_none() {
            assert!(hold().is_none());
            assert!(allocating().is_none());
        }
    }
}
