//! Section-backed source buffers for the ARCH-1 whole-send experiment.

use super::{L0_HEAPS, Shadow, l0_run_allowed, l0_wait_for_release};
use crate::inplace::{self, Cover};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{OnceLock, RwLock, RwLockWriteGuard};
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Direct3D12::{ID3D12Device, ID3D12Heap, ID3D12Resource};

#[derive(Clone, Copy)]
enum Mode {
    Off,
    First,
    Address(usize),
    All,
}

fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("VICTORY_ARCH1_SECTION").as_deref() {
        Ok("all") => Mode::All,
        Ok("1") => match std::env::var("VICTORY_ARCH1_SECTION_ONLY").as_deref() {
            Err(_) | Ok("first") => Mode::First,
            Ok(at) => usize::from_str_radix(at.trim_start_matches("0x"), 16)
                .map(Mode::Address)
                .unwrap_or(Mode::Off),
        },
        _ => Mode::Off,
    })
}

victory_core::launch_var!("VICTORY_ARCH1_SECTION", "", "ARCH-1 B1 experiment: import the section-backed whole-send card copies as GPU heaps (OpenExistingHeapFromFileMapping on the title's section, one heap per section shared by all its views), so their direct runs read title memory instead of the CPU upload. 1 = one representative section (VICTORY_ARCH1_SECTION_ONLY), all = every eligible section. Needs VICTORY_ARCH1_DIRECT + VICTORY_LOW_L0_DMA; unsupported sections keep the counted copy fallback; default off");
victory_core::launch_var!("VICTORY_ARCH1_SECTION_ONLY", "", "With VICTORY_ARCH1_SECTION=1: which single section to import. first (default) = the first eligible section; a hex title address = the section covering that address. Latched for the run; ignored when VICTORY_ARCH1_SECTION=all");

pub fn enabled() -> bool {
    super::arch1_direct() && super::low_l0_dma() && !matches!(mode(), Mode::Off)
}

// UMA-POSITIVE-1 (PRIVATE research): which section runs go straight (and so
// are leased). Each lever is its own launch switch; off/unset = today's
// admission exactly (no look, no count, no line). A refused run takes the CPU
// path every non-section run takes (mirror -> upload; the title -> mirror
// refresh of the run was done this frame as for every dirty range), so a
// refused run keeps today's CPU-path read moment (CP-A2) and no title write
// is lost by refusing; fewer leases means fewer read-only pages and fewer
// waits (WT-A1: a title store waits on nothing but time; MEM-A11: fewer
// pages a query sees read-only). No protection call is added (MEM-A10).
victory_core::launch_var!("VICTORY_UMAPOS_MIN_KB", "", "UMA-POSITIVE-1: the smallest section run (KiB) that goes straight from title memory to the card under a read lease; smaller runs take the CPU upload (a lease costs a VirtualProtect pair and stall exposure per 4 KiB page, far more than a memcpy of a few KiB). 0/unset = off (today: every run from 512 B)");
victory_core::launch_var!("VICTORY_UMAPOS_RO_ONLY", "", "UMA-POSITIVE-1: 1 = a section run goes straight only if every 4 KiB page of it is read-only by the protection arbiter's own records right now (a guard or lease hold), so its lease takes no VirtualProtect on the submitting thread; other runs take the CPU upload. Unset/0 = off");
victory_core::launch_var!("VICTORY_UMAPOS_REAP", "", "UMA-POSITIVE-1: 1 = release every lease whose fence is reached at each submission's record (outside the prompt lock), not only at the once-a-second section line or a title store's fault. Unset/0 = off");

#[cfg(test)]
thread_local! {
    /// Tests: (floor bytes, read-only only, reap) for this thread.
    static UMAPOS_TEST: std::cell::Cell<Option<(u64, bool, bool)>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_umapos_test(levers: Option<(u64, bool, bool)>) {
    UMAPOS_TEST.with(|c| c.set(levers));
}

/// (floor in bytes, read-only only, reap at record). Read once.
fn umapos_levers() -> (u64, bool, bool) {
    #[cfg(test)]
    if let Some(v) = UMAPOS_TEST.with(|c| c.get()) {
        return v;
    }
    static L: OnceLock<(u64, bool, bool)> = OnceLock::new();
    *L.get_or_init(|| {
        let kb = std::env::var("VICTORY_UMAPOS_MIN_KB").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0);
        let on = |name: &str| std::env::var(name).is_ok_and(|v| v.trim() == "1");
        (kb.saturating_mul(1024), on("VICTORY_UMAPOS_RO_ONLY"), on("VICTORY_UMAPOS_REAP"))
    })
}

/// `VICTORY_UMAPOS_REAP`: release reached leases at each record.
pub(crate) fn umapos_reap() -> bool {
    umapos_levers().2
}

/// Why a UMA-POSITIVE lever kept a run off the direct path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UmaRefusal {
    /// Below `VICTORY_UMAPOS_MIN_KB`.
    Small,
    /// `VICTORY_UMAPOS_RO_ONLY`: a page of it is not read-only by the
    /// arbiter's records now (its lease would make a `VirtualProtect`).
    NotReadOnly,
}

/// [admitted runs, admitted bytes, small runs, small bytes, not-read-only
/// runs, not-read-only bytes, leases released by the record-time reap].
/// Swapped by the section line.
static UMAPOS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

/// The lever decision for the title range `[at, at + len)` (pure in its
/// inputs but for the arbiter look): `None` = may go straight.
pub(crate) fn umapos_refusal(min_bytes: u64, ro_only: bool, at: usize, len: usize) -> Option<UmaRefusal> {
    if (len as u64) < min_bytes {
        return Some(UmaRefusal::Small);
    }
    if ro_only && !crate::prot::recorded_read_only(at, len) {
        return Some(UmaRefusal::NotReadOnly);
    }
    None
}

/// The levers at the admission: `true` = refused (counted). Off: `false`
/// with no look and no count.
fn umapos_refused(at: usize, len: usize) -> bool {
    let (min, ro, _) = umapos_levers();
    if min == 0 && !ro {
        return false;
    }
    match umapos_refusal(min, ro, at, len) {
        None => false,
        Some(reason) => {
            let slot = match reason {
                UmaRefusal::Small => 2,
                UmaRefusal::NotReadOnly => 4,
            };
            UMAPOS[slot].fetch_add(1, Relaxed);
            UMAPOS[slot + 1].fetch_add(len as u64, Relaxed);
            true
        }
    }
}

/// Leases released by the record-time reap (`VICTORY_UMAPOS_REAP`).
pub(crate) fn umapos_reaped(n: u64) {
    UMAPOS[6].fetch_add(n, Relaxed);
}

// A change takes the writer before resolving the backing and holds it through
// the OS mapping calls. Layout never blocks for the reader: it falls back to
// the staging copy, so it can finish while a change is waiting for its flight.
static REMAPPING: RwLock<()> = RwLock::new(());

pub struct Remapping(#[allow(dead_code)] Option<RwLockWriteGuard<'static, ()>>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    Unregistered,
    Holes,
    Scattered,
    Reserved,
    Alignment,
    NotSelected,
    Open,
    Place,
    Remapping,
    Retiring,
    Class,
    Epoch,
    CopyMode,
    Span,
}

const REASONS: [&str; 14] = [
    "unregistered", "holes", "scattered", "reserved", "alignment", "not_selected",
    "open", "place", "remapping", "retiring", "class", "epoch", "copy_mode", "span",
];
static COPIED: [AtomicU64; REASONS.len()] = [const { AtomicU64::new(0) }; REASONS.len()];
static OPENED: AtomicU64 = AtomicU64::new(0);
static ISSUED_BYTES: AtomicU64 = AtomicU64::new(0);
static ISSUED_RUNS: AtomicU64 = AtomicU64::new(0);
static CANARY_SAMPLES: AtomicU64 = AtomicU64::new(0);
static CANARY_DIVERGENCES: AtomicU64 = AtomicU64::new(0);
static CANARY_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static FENCE_WAITS: AtomicU64 = AtomicU64::new(0);
static FENCE_MAX_US: AtomicU64 = AtomicU64::new(0);
static FENCE_TIMEOUTS: AtomicU64 = AtomicU64::new(0);

/// The whole view of the section an address-based import was opened on
/// (ARCH1-LEASEFIX). Unmapped when the heap goes: declared after the buffer
/// and the heap in [`Heap`], so it drops last (the heap may outlive its view,
/// measured; this order keeps the import's own mapping standing until the
/// heap itself is gone).
struct ImportView(usize);

impl Drop for ImportView {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Memory::{MEMORY_MAPPED_VIEW_ADDRESS, UnmapViewOfFile};
        // SAFETY: a view `Cache::open` mapped; nothing else unmaps it.
        unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.0 as *mut std::ffi::c_void }) };
    }
}

struct Heap {
    // Drop the buffer before its heap, and the import view after both. A
    // single section-wide buffer permits distinct views to read overlapping
    // bytes with no placed-resource alias.
    buffer: ID3D12Resource,
    _heap: ID3D12Heap,
    _view: ImportView,
    bytes: u64,
    used: BTreeMap<u64, u64>,
    retiring: bool,
    extra: BTreeMap<u64, ID3D12Resource>,
}

impl Heap {
    fn note_use(&mut self, from: u64, to: u64) {
        let (mut first, mut last) = (from, to);
        if let Some((&start, &end)) = self.used.range(..=from).next_back()
            && end >= from
        {
            first = start;
            last = last.max(end);
        }
        while let Some((&start, &end)) = self.used.range(first..=last).next() {
            self.used.remove(&start);
            last = last.max(end);
        }
        self.used.insert(first, last);
    }

    fn overlaps(&self, from: u64, to: u64) -> bool {
        self.used.range(..to).next_back().is_some_and(|(_, &end)| from < end)
    }
}

pub(super) struct Cache {
    heaps: BTreeMap<usize, Result<Heap, Refusal>>,
    // None until the first eligible import succeeds. After that section
    // closes, keep the selector latched so a reused HANDLE cannot pick anew.
    selected: Option<Option<usize>>,
}

impl Cache {
    pub(super) const fn new() -> Self {
        Self { heaps: BTreeMap::new(), selected: None }
    }

    fn open(device: &ID3D12Device, handle: usize, bytes: u64) -> Result<Heap, Refusal> {
        // B1-LEASE: commit ONLY this imported section, lazily here (the title
        // pool stays reserved, commit-on-touch, as the original). The heap
        // import needs committed pages; a refused commit leaves it reserved.
        if !inplace::commit_section(handle, bytes) {
            tracing::warn!(handle, bytes, "ARCH1 SECTION commit refused; the section stays reserved");
            return Err(Refusal::Reserved);
        }
        // Re-register committed so later resolves see it (and the per-frame
        // heap accounting knows it is a committed import).
        inplace::title_memory_section(handle, bytes, true);
        // LEASEFIX: `OpenExistingHeapFromFileMapping` checks the section's
        // CREATION flag and refuses SEC_RESERVE even with every page committed
        // (E_INVALIDARG, measured: runs 20261204-003459/003716 opened zero
        // sections). The address API (`From::Part`, OpenExistingHeapFromAddress1)
        // checks the PAGE state instead: it takes the committed pages of the
        // pool's SEC_RESERVE sections at any address (measured), and the
        // title's other views stay protectable under the heap (the read lease).
        // So the import opens on a whole view of OUR own, kept until the heap
        // goes (`ImportView`); the title's views are untouched. The pool's
        // creation stays SEC_RESERVE: no up-front commit (the +4 GB of stage 1).
        use windows_sys::Win32::System::Memory::{FILE_MAP_WRITE, MapViewOfFile};
        // SAFETY: REMAPPING holds the section handle live; a whole view of it.
        let view = unsafe { MapViewOfFile(handle as _, FILE_MAP_WRITE, 0, 0, bytes as usize) };
        if view.Value.is_null() {
            tracing::warn!(handle, bytes, error = %std::io::Error::last_os_error(), "ARCH1 SECTION import view refused");
            return Err(Refusal::Open);
        }
        let view = ImportView(view.Value as usize);
        let heap = inplace::open(device, inplace::From::Part(view.0, bytes as usize)).map_err(|error| {
            tracing::warn!(handle, bytes, %error, "ARCH1 SECTION open refused");
            Refusal::Open
        })?;
        // SAFETY: an opened heap of our own.
        let heap_bytes = unsafe { heap.GetDesc() }.SizeInBytes;
        if bytes > heap_bytes {
            return Err(Refusal::Span);
        }
        let buffer = inplace::place(device, &heap, 0, bytes).map_err(|error| {
            tracing::warn!(handle, bytes, %error, "ARCH1 SECTION placement refused");
            Refusal::Place
        })?;
        OPENED.fetch_add(1, Relaxed);
        Ok(Heap { buffer, _heap: heap, _view: view, bytes: heap_bytes, used: BTreeMap::new(), retiring: false, extra: BTreeMap::new() })
    }
}

/// A structured view's element-aligned origin in the same section heap as
/// its ordinary copy source. Hold the mapping read lock through admission
/// and placement, so a descriptor cannot borrow a retiring import.
pub(super) fn extra_buffer(
    device: &ID3D12Device,
    address: usize,
    len: usize,
    stride: u32,
    require_raw: bool,
) -> Option<(inplace::Placed, bool, super::alias_extra::Epoch)> {
    use super::alias_extra::Refuse as R;
    let Ok(_mapping) = REMAPPING.try_read() else { return R::no(0) };
    let (cover, section) = inplace::section_source(address, len);
    let (Cover::Run(handle, offset), Some((section_bytes, _))) = (cover, section) else {
        return R::no(match cover {
            _ if crate::heap_twin::private_heap(address, len) => 12,
            Cover::Holes => 13,
            Cover::Scattered => 14,
            _ => 1,
        });
    };
    let end = offset.checked_add(len as u64).or_else(|| R::no(2))?;
    if end > section_bytes || !section_bytes.is_multiple_of(64 << 10) {
        return R::no(2);
    }
    // A write to a conventional GPU shadow would become visible in the
    // pool only at landing. A directly bound SRV must never bypass that
    // dependency. Admit only bytes that no mapped alias may shader-write.
    if !inplace::section_gpu_read_only(handle, offset, len) {
        return R::no(3);
    }
    let (base, bias) = super::alias_extra::origin(offset, stride).or_else(|| R::no(4))?;
    if require_raw && !bias.is_multiple_of(16) {
        return R::no(5);
    }
    let mut heaps = L0_HEAPS.lock().unwrap_or_else(|e| e.into_inner());
    let heap = heaps.sections.heaps.entry(handle).or_insert_with(|| Cache::open(device, handle, section_bytes)).as_mut().ok().or_else(|| R::no(6))?;
    if heap.retiring {
        return R::no(7);
    }
    let (buffer, made) = if base == 0 {
        (heap.buffer.clone(), false)
    } else { match heap.extra.entry(base) {
        std::collections::btree_map::Entry::Occupied(entry) => (entry.get().clone(), false),
        std::collections::btree_map::Entry::Vacant(entry) => {
            let buffer = inplace::place(device, &heap._heap, base, section_bytes - base).ok().or_else(|| R::no(8))?;
            (entry.insert(buffer).clone(), true)
        }
    }};
    heap.note_use(offset, end);
    // SAFETY: this live buffer covers the view and starts at `base`.
    let gpu = unsafe { buffer.GetGPUVirtualAddress() } + bias;
    Some((inplace::Placed { buffer, heap: heap._heap.clone(), gpu, bias }, made, super::alias_extra::epoch()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Source {
    handle: usize,
    pub(crate) offset: u64,
}

impl Source {
    /// The section handle this source reads (for the read lease's physical
    /// identity).
    pub(crate) fn handle(self) -> usize {
        self.handle
    }

    /// Valid until the layout hold is released. Retiring imports remain
    /// available to work already admitted until FIX-5 confirms completion.
    pub(crate) fn buffer(self) -> ID3D12Resource {
        let heaps = L0_HEAPS.lock().unwrap_or_else(|e| e.into_inner());
        heaps.sections.heaps[&self.handle].as_ref().expect("admitted section source").buffer.clone()
    }
}

pub(crate) fn candidate(shadow: &Shadow) -> bool {
    enabled() && shadow.ub_left.load(Relaxed)
}

pub(crate) fn admit(device: &ID3D12Device, shadow: &Shadow, from: usize, to: usize) -> Option<Source> {
    let len = to - from;
    let result = if super::range_is_gpu_readonly(shadow.start, from, to) {
        Err(Refusal::Class)
    } else if super::l0_epoch_class() {
        Err(Refusal::Epoch)
    } else if shadow.changes_only.load(Relaxed) || super::send_changed() {
        Err(Refusal::CopyMode)
    } else if !l0_run_allowed(true, false, false, false, false, false, true, from, to, shadow.len, 0, shadow.len) {
        Err(Refusal::Span)
    } else if umapos_refused(shadow.start as usize + from, len) {
        // UMA-POSITIVE-1: counted in its own line, the CPU upload takes it.
        return None;
    } else {
        resolve(device, mode(), shadow.start as usize + from, len)
    };
    match result {
        Ok(source) => {
            let (min, ro, _) = umapos_levers();
            if min > 0 || ro {
                UMAPOS[0].fetch_add(1, Relaxed);
                UMAPOS[1].fetch_add(len as u64, Relaxed);
            }
            Some(source)
        }
        Err(reason) => {
            COPIED[reason as usize].fetch_add(len as u64, Relaxed);
            None
        }
    }
}

fn resolve(device: &ID3D12Device, mode: Mode, at: usize, len: usize) -> Result<Source, Refusal> {
    let _mapping = REMAPPING.try_read().map_err(|_| Refusal::Remapping)?;
    let (cover, section) = inplace::section_source(at, len);
    let (handle, offset) = match cover {
        Cover::Run(handle, offset) => (handle, offset),
        Cover::None => return Err(Refusal::Unregistered),
        Cover::Holes => return Err(Refusal::Holes),
        Cover::Scattered => return Err(Refusal::Scattered),
    };
    // B1-LEASE: every section starts reserved (original commit-on-touch). Only
    // the section chosen for import is committed, lazily in `Cache::open`; a
    // refused commit there is the `reserved` reason. So the committed flag is
    // not a gate here (it is false until this section is imported).
    // LEASEFIX: the import in `Cache::open` is address-based (page state), so
    // the pool's SEC_RESERVE creation opens once committed; the file-mapping
    // API's creation-flag refusal (SEC_RESERVE) no longer applies.
    let (bytes, _committed) = section.ok_or(Refusal::Unregistered)?;
    let end = offset.checked_add(len as u64).filter(|&end| end <= bytes).ok_or(Refusal::Span)?;
    if !offset.is_multiple_of(4) || !len.is_multiple_of(4) || !bytes.is_multiple_of(64 << 10) {
        return Err(Refusal::Alignment);
    }
    let mut heaps = L0_HEAPS.lock().unwrap_or_else(|e| e.into_inner());
    let cache = &mut heaps.sections;
    let select = match (mode, cache.selected) {
        (Mode::All, _) => false,
        (Mode::First | Mode::Address(_), Some(Some(selected))) if selected == handle => false,
        (Mode::First, None) => true,
        (Mode::Address(anchor), None) => {
            if !matches!(inplace::cover(anchor, 1), Cover::Run(h, _) if h == handle) {
                return Err(Refusal::NotSelected);
            }
            true
        }
        _ => return Err(Refusal::NotSelected),
    };
    let heap = cache.heaps.entry(handle).or_insert_with(|| Cache::open(device, handle, bytes))
        .as_mut().map_err(|reason| *reason)?;
    if heap.retiring {
        return Err(Refusal::Retiring);
    }
    heap.note_use(offset, end);
    if select {
        cache.selected = Some(Some(handle));
        tracing::info!(handle, bytes, first_source_va = format_args!("{at:#x}"), offset, "ARCH1 SECTION selected");
    }
    Ok(Source { handle, offset })
}

pub(super) fn hold_mapping() -> std::sync::RwLockReadGuard<'static, ()> {
    REMAPPING.read().unwrap_or_else(|e| e.into_inner())
}

fn begin_change() -> RwLockWriteGuard<'static, ()> {
    REMAPPING.write().unwrap_or_else(|e| e.into_inner())
}

pub fn remapping(ranges: impl IntoIterator<Item = (usize, usize)>) -> Result<Remapping, ()> {
    if !enabled() && !super::alias_extra::enabled() {
        return Ok(Remapping(None));
    }
    let mapping = begin_change();
    retire(inplace::section_views_touched(ranges))?;
    Ok(Remapping(Some(mapping)))
}

pub fn freeing(spans: impl IntoIterator<Item = (usize, u64, u64)>) -> Result<Remapping, ()> {
    if !enabled() && !super::alias_extra::enabled() {
        return Ok(Remapping(None));
    }
    let mapping = begin_change();
    retire(spans)?;
    Ok(Remapping(Some(mapping)))
}

fn retire(spans: impl IntoIterator<Item = (usize, u64, u64)>) -> Result<(), ()> {
    retire_with(spans, || l0_wait_for_release(Instant::now() + Duration::from_secs(5)))
}

fn retire_with(spans: impl IntoIterator<Item = (usize, u64, u64)>, wait: impl FnOnce() -> bool) -> Result<(), ()> {
    let marked: BTreeSet<_> = {
        let mut heaps = L0_HEAPS.lock().unwrap_or_else(|e| e.into_inner());
        spans.into_iter().filter_map(|(handle, from, to)| {
            let heap = heaps.sections.heaps.get_mut(&handle)?.as_mut().ok()?;
            if !heap.overlaps(from, to) {
                return None;
            }
            heap.retiring = true;
            Some(handle)
        }).collect()
    };
    if marked.is_empty() {
        return Ok(());
    }
    let began = Instant::now();
    FENCE_WAITS.fetch_add(1, Relaxed);
    let finished = wait();
    FENCE_MAX_US.fetch_max(began.elapsed().as_micros() as u64, Relaxed);
    if !finished {
        FENCE_TIMEOUTS.fetch_add(1, Relaxed);
        tracing::error!(sections = marked.len(), "ARCH1 SECTION free blocked by heap: fence value not reached");
        return Err(());
    }
    let mut heaps = L0_HEAPS.lock().unwrap_or_else(|e| e.into_inner());
    for handle in marked {
        heaps.sections.heaps.remove(&handle);
    }
    Ok(())
}

pub(crate) fn section_gone(handle: usize) {
    let mut heaps = L0_HEAPS.lock().unwrap_or_else(|e| e.into_inner());
    let cache = &mut heaps.sections;
    // The last physical page owner can drop only after its views went away.
    cache.heaps.remove(&handle);
    if cache.selected == Some(Some(handle)) {
        cache.selected = Some(None);
    }
}

pub(crate) fn should_sample() -> bool {
    super::l0_prompt_canary() && CANARY_SEQUENCE.fetch_add(1, Relaxed).is_multiple_of(32)
}

pub(crate) fn issued(bytes: u64) {
    ISSUED_BYTES.fetch_add(bytes, Relaxed);
    ISSUED_RUNS.fetch_add(1, Relaxed);
}

pub(crate) fn compare(sample: &[u8], actual: &[u8]) -> bool {
    let matches = super::prompt_matches(sample, actual);
    CANARY_SAMPLES.fetch_add(1, Relaxed);
    CANARY_DIVERGENCES.fetch_add(u64::from(!matches), Relaxed);
    matches
}

pub(crate) fn say(frames: f64) {
    if !enabled() {
        return;
    }
    // B1-LEASE: release every lease whose fence value is reached, so the title
    // pages do not stay read-only past the GPU read.
    super::arch1_lease::reap();
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let (live, heap_bytes) = {
        let heaps = L0_HEAPS.lock().unwrap_or_else(|e| e.into_inner());
        let live = heaps.sections.heaps.values().filter_map(|entry| entry.as_ref().ok());
        (live.clone().count(), live.map(|heap| heap.bytes).sum::<u64>())
    };
    let mut memory = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: buffer size and layout match PROCESS_MEMORY_COUNTERS_EX.
    let queried = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&mut memory as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), memory.cb) } != 0;
    let mib = |bytes| bytes as f64 / (1 << 20) as f64;
    let per_frame = |bytes| mib(bytes) / frames.max(1.0);
    let mut copied = String::new();
    for (name, count) in REASONS.iter().zip(&COPIED) {
        use std::fmt::Write;
        let _ = write!(copied, " {name}={:.3}", per_frame(count.swap(0, Relaxed)));
    }
    let issued_runs = ISSUED_RUNS.swap(0, Relaxed);
    let (stalls, lease_ms, broken, judged, judged_div, failed, orphans) = super::arch1_lease::stats();
    let (bypassed, views_added, host_waits, watch_held) = super::arch1_lease::lookup_stats();
    let leaks = super::arch1_lease::leak_fields();
    let unleased = if super::arch1_lease::on() { 0 } else { issued_runs };
    let (orphan_src, races) = super::arch1_lease::orphan_sources();
    let (wait_max, wait_kinds, wait_parts, landing_lag) = super::arch1_lease::wait_split();
    tracing::info!(
        "ARCH1 SECTION per frame: sections_opened={} heaps_live={live} heap_MiB={:.2} process_commit_MiB={:?} working_set_MiB={:?} private_MiB={:?} direct_MiB/frame={:.3} gpu_reads_issued={issued_runs} copied_MiB/frame:{copied} lease_stalls={stalls} lease_ms={lease_ms:.3} broken_leases={broken} unleased_reads={unleased} fence_waits={} fence_max_ms={:.3} fence_timeouts={} canary_samples={} canary_divergences={} judged_samples={judged} judged_divergences={judged_div} failed_samples={failed} orphan_protections={orphans} bypassed_leases={bypassed} lease_views_added={views_added} host_write_waits={host_waits} watch_opens_held={watch_held} {leaks} watch_redispatched={} trace_handler_seen={} trace[stale_retry,notmapped,foreign,guard,gone,onlyguard_or_conflict]={:?} orphan_src[dead_entry,entry_gone,conflict,deadline]={:?} races[hold_gone,hold_taken]={:?} lease_wait_max_ms={:.3} waits[prompt,submission](n,ms)={:?} wait_parts_ms[not_sent,fence_event,release]={:.2?} landing_lag_saved={} release_us[lock_wait,bypass_check,drop_pages,already_gone]={:?} acquire_us[views,lock_wait,holds,attach,inflight_waits]={:?} {}",
        OPENED.load(Relaxed), mib(heap_bytes), queried.then(|| mib(memory.PagefileUsage as u64)),
        queried.then(|| mib(memory.WorkingSetSize as u64)),
        queried.then(|| mib(memory.PrivateUsage as u64)), per_frame(ISSUED_BYTES.swap(0, Relaxed)),
        FENCE_WAITS.swap(0, Relaxed), FENCE_MAX_US.swap(0, Relaxed) as f64 / 1000.0,
        FENCE_TIMEOUTS.swap(0, Relaxed), CANARY_SAMPLES.swap(0, Relaxed), CANARY_DIVERGENCES.swap(0, Relaxed),
        crate::watch::REDISPATCHED.load(Relaxed), super::arch1_lease::handler_seen(), super::arch1_lease::passed_on_counts(),
        orphan_src, races, wait_max, wait_kinds, wait_parts, landing_lag, super::arch1_lease::release_split(), super::arch1_lease::acquire_split(),
        crate::prot::cost(),
    );
    let (min, ro, reap) = umapos_levers();
    if min > 0 || ro || reap {
        let n: [u64; 7] = std::array::from_fn(|i| UMAPOS[i].swap(0, Relaxed));
        let runs = |x: u64| x as f64 / frames.max(1.0);
        tracing::info!(
            "UMAPOS per frame (VICTORY_UMAPOS_MIN_KB={} VICTORY_UMAPOS_RO_ONLY={} VICTORY_UMAPOS_REAP={}): direct admitted runs={:.1} MiB={:.3}; to the CPU upload: small runs={:.1} MiB={:.3}, not_ro runs={:.1} MiB={:.3}; leases released at record={:.1}",
            min / 1024, u8::from(ro), u8::from(reap),
            runs(n[0]), per_frame(n[1]), runs(n[2]), per_frame(n[3]), runs(n[4]), per_frame(n[5]), runs(n[6]),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
    use windows::Win32::Graphics::Direct3D12::D3D12CreateDevice;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Memory as mem;

    const PAGE: usize = 64 << 10;

    struct Views {
        handle: HANDLE,
        first: mem::MEMORY_MAPPED_VIEW_ADDRESS,
        second: mem::MEMORY_MAPPED_VIEW_ADDRESS,
    }

    impl Views {
        fn new() -> Self {
            // SAFETY: create a section of our own and map its second page twice.
            unsafe {
                let handle = mem::CreateFileMappingW(INVALID_HANDLE_VALUE, std::ptr::null(),
                    mem::PAGE_READWRITE | mem::SEC_COMMIT, 0, (2 * PAGE) as u32, std::ptr::null());
                assert!(!handle.is_null());
                let first = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, PAGE as u32, PAGE);
                let second = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, PAGE as u32, PAGE);
                assert!(!first.Value.is_null() && !second.Value.is_null());
                assert_ne!(first.Value, second.Value);
                inplace::title_memory_section(handle as usize, (2 * PAGE) as u64, true);
                for view in [first, second] {
                    inplace::title_memory_view(view.Value as usize, PAGE, handle as usize, PAGE as u64);
                }
                Self { handle, first, second }
            }
        }

        fn source(&self, device: &ID3D12Device) -> Source {
            resolve(device, Mode::All, self.first.Value as usize + 64, 4096).unwrap()
        }
    }

    impl Drop for Views {
        fn drop(&mut self) {
            section_gone(self.handle as usize);
            for view in [self.first, self.second] {
                inplace::views_gone(view.Value as usize, PAGE);
                // SAFETY: views of our own, each unmapped exactly once.
                unsafe { mem::UnmapViewOfFile(view) };
            }
            inplace::title_memory_section_gone(self.handle as usize);
            // SAFETY: our section handle.
            unsafe { CloseHandle(self.handle) };
        }
    }

    fn card() -> ID3D12Device {
        let mut device = None;
        // SAFETY: normal default-adapter device creation.
        unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.unwrap();
        device.unwrap()
    }

    #[test]
    fn two_views_share_the_gpu_source_and_canary_catches_stale_bytes() {
        let views = Views::new();
        let device = card();
        let source = views.source(&device);
        assert_eq!(source.offset, PAGE as u64 + 64);
        let alias = resolve(&device, Mode::All, views.second.Value as usize + 64, 4096).unwrap();
        assert_eq!(source, alias);
        assert_eq!(source.buffer(), alias.buffer(), "aliases must use one GPU buffer");
        let mut rig = inplace::Rig::new(&device).unwrap();
        let reference = vec![0x31; 4096];
        // SAFETY: two test-owned, writable views of the same committed page.
        unsafe { views.second.Value.cast::<u8>().add(64).write_bytes(0x31, 4096) };
        let actual = rig.fetch(&source.buffer(), source.offset, reference.len()).unwrap();
        assert!(compare(&reference, &actual), "GPU must see the write through view 2");
        // Deliberately change the GPU source after taking the reference copy.
        unsafe { views.second.Value.cast::<u8>().add(64).write_bytes(0x62, 4096) };
        let stale_for_reference = rig.fetch(&source.buffer(), source.offset, reference.len()).unwrap();
        assert_eq!(stale_for_reference, vec![0x62; 4096]);
        assert!(!compare(&reference, &stale_for_reference), "the canary must flag a stale epoch");
        // A section heap does not prevent protecting its two CPU views.
        for view in [views.first, views.second] {
            let mut old = 0;
            // SAFETY: whole views of our test section, no concurrent readers.
            unsafe {
                assert_ne!(mem::VirtualProtect(view.Value, PAGE, mem::PAGE_READONLY, &mut old), 0);
                let mut previous = 0;
                assert_ne!(mem::VirtualProtect(view.Value, PAGE, old, &mut previous), 0);
            }
        }
    }

    /// B1-LEASE Task 2: a section starts RESERVED (the original commit-on-touch
    /// semantics, no up-front pool commit) and `commit_section` commits it only
    /// when it is chosen for import. MUST FAIL if the section were committed up
    /// front (the first assert) or `commit_section` did not commit (the second).
    #[test]
    fn only_the_imported_section_is_committed_the_pool_stays_reserved() {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE};
        // SAFETY: a reserved section of our own and a whole view of it.
        unsafe {
            let handle = mem::CreateFileMappingW(INVALID_HANDLE_VALUE, std::ptr::null(),
                mem::PAGE_READWRITE | mem::SEC_RESERVE, 0, (2 * PAGE) as u32, std::ptr::null());
            assert!(!handle.is_null());
            let view = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, 0, 2 * PAGE);
            assert!(!view.Value.is_null());
            let state = |addr: usize| {
                let mut info: mem::MEMORY_BASIC_INFORMATION = std::mem::zeroed();
                assert_ne!(mem::VirtualQuery(addr as *const _, &mut info, size_of_val(&info)), 0);
                info.State
            };
            assert_eq!(state(view.Value as usize), MEM_RESERVE, "MUST FAIL if the pool were committed up front");
            // The import commits ONLY this section.
            assert!(inplace::commit_section(handle as usize, (2 * PAGE) as u64), "commit succeeds");
            assert_eq!(state(view.Value as usize), MEM_COMMIT, "MUST FAIL if commit_section did not commit the imported section");
            mem::UnmapViewOfFile(view);
            CloseHandle(handle);
        }
    }

    /// The page state of a live view (MEM_RESERVE / MEM_COMMIT).
    fn page_state(addr: usize) -> u32 {
        let mut info: mem::MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a plain query of a view this test mapped.
        assert_ne!(unsafe { mem::VirtualQuery(addr as *const _, &mut info, size_of_val(&info)) }, 0);
        info.State
    }

    /// ARCH1-LEASEFIX regression, at the API: the file-mapping import checks
    /// the section's CREATION flag, the address import checks its PAGE state.
    /// MUST FAIL controls:
    /// - a SEC_RESERVE section with every page committed is refused by
    ///   `OpenExistingHeapFromFileMapping` (the regression the lease build
    ///   measured: sections_opened=0, open refusals 8-10 MiB/frame, runs
    ///   20261204-003459/003716);
    /// - the SAME section opens through the address API on a whole committed
    ///   view (fails if the fix does not restore the import);
    /// - the GPU reads the title view's bytes through it (physical identity);
    /// - the title view stays protectable under the heap (fails if the
    ///   address import breaks the read lease, the error-87 class).
    #[test]
    fn a_reserved_section_is_refused_by_file_mapping_but_opens_on_a_committed_view() {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE};
        let device = card();
        // SAFETY: a section and views of our own, each unmapped/closed once.
        unsafe {
            let h = mem::CreateFileMappingW(INVALID_HANDLE_VALUE, std::ptr::null(),
                mem::PAGE_READWRITE | mem::SEC_RESERVE, 0, (2 * PAGE) as u32, std::ptr::null());
            assert!(!h.is_null());
            let ours = mem::MapViewOfFile(h, mem::FILE_MAP_WRITE, 0, 0, 2 * PAGE);
            let title = mem::MapViewOfFile(h, mem::FILE_MAP_WRITE, 0, 0, 2 * PAGE);
            assert!(!ours.Value.is_null() && !title.Value.is_null());
            assert_ne!(ours.Value, title.Value);
            assert_eq!(page_state(title.Value as usize), MEM_RESERVE, "the pool starts reserved");
            assert!(inplace::commit_section(h as usize, (2 * PAGE) as u64));
            assert_eq!(page_state(title.Value as usize), MEM_COMMIT, "positive control: the pages ARE committed");
            // The regression: the file-mapping import refuses the creation flag.
            assert!(inplace::open_section(&device, h as usize, false).is_err(),
                "MUST FAIL if the file-mapping import ever takes a SEC_RESERVE creation (the regression would not exist)");
            // The fix: the address import on our whole committed view opens.
            let heap = inplace::open(&device, inplace::From::Part(ours.Value as usize, 2 * PAGE))
                .expect("MUST FAIL if the address import does not take committed SEC_RESERVE pages");
            assert_eq!(heap.GetDesc().SizeInBytes, (2 * PAGE) as u64);
            let buffer = inplace::place(&device, &heap, 0, (2 * PAGE) as u64).unwrap();
            let mut rig = inplace::Rig::new(&device).unwrap();
            title.Value.cast::<u8>().write_bytes(0x5a, 2 * PAGE);
            assert_eq!(rig.fetch(&buffer, 0, 2 * PAGE).unwrap(), vec![0x5a; 2 * PAGE],
                "the GPU reads the title's bytes through the address import (physical identity)");
            // The lease's requirement: the title view protects under the heap.
            let mut old = 0;
            assert_ne!(mem::VirtualProtect(title.Value, PAGE, mem::PAGE_READONLY, &mut old), 0,
                "MUST FAIL if the address heap blocks the lease's protect (the error-87 class)");
            let mut previous = 0;
            assert_ne!(mem::VirtualProtect(title.Value, PAGE, old, &mut previous), 0);
            drop(buffer);
            drop(heap);
            mem::UnmapViewOfFile(ours);
            mem::UnmapViewOfFile(title);
            CloseHandle(h);
        }
    }

    /// ARCH1-LEASEFIX through the whole selection path (`resolve`): the pool's
    /// section, created SEC_RESERVE and registered RESERVED (commit-on-touch,
    /// as `make_physical_section` registers it), is selected, committed lazily
    /// and opened as ONE heap; the admitted source reads the title's bytes.
    /// MUST FAIL controls:
    /// - resolve refuses the reserved-registered section (the regression;
    ///   the first expect fails on the lease build's file-mapping import);
    /// - the import did not commit lazily (the MEM_COMMIT assert);
    /// - a second resolve opened a second heap (the OPENED count assert).
    #[test]
    fn a_reserved_registered_section_is_selected_committed_and_opened() {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE};
        let device = card();
        // SAFETY: a section and view of our own, unmapped/closed once.
        unsafe {
            let handle = mem::CreateFileMappingW(INVALID_HANDLE_VALUE, std::ptr::null(),
                mem::PAGE_READWRITE | mem::SEC_RESERVE, 0, (2 * PAGE) as u32, std::ptr::null());
            assert!(!handle.is_null());
            let view = mem::MapViewOfFile(handle, mem::FILE_MAP_WRITE, 0, 0, 2 * PAGE);
            assert!(!view.Value.is_null());
            inplace::title_memory_section(handle as usize, (2 * PAGE) as u64, false);
            inplace::title_memory_view(view.Value as usize, 2 * PAGE, handle as usize, 0);
            assert_eq!(page_state(view.Value as usize), MEM_RESERVE, "the pool section starts reserved");
            let opened_before = OPENED.load(Relaxed);
            let source = resolve(&device, Mode::First, view.Value as usize + 64, 4096)
                .expect("MUST FAIL if a reserved-registered section is refused before selection/commit/open (the regression)");
            assert_eq!(source.offset, 64);
            assert_eq!(OPENED.load(Relaxed), opened_before + 1, "one section opened");
            assert_eq!(page_state(view.Value as usize), MEM_COMMIT,
                "MUST FAIL if the import did not commit the section lazily");
            let again = resolve(&device, Mode::First, view.Value as usize + 128, 4096).unwrap();
            assert_eq!(again.handle, source.handle);
            assert_eq!(OPENED.load(Relaxed), opened_before + 1,
                "MUST FAIL if the latched section opened a second heap");
            // The admitted run's read path: the GPU's bytes are the title's.
            let mut rig = inplace::Rig::new(&device).unwrap();
            view.Value.cast::<u8>().add(64).write_bytes(0x31, 4096);
            assert_eq!(rig.fetch(&source.buffer(), source.offset, 4096).unwrap(), vec![0x31; 4096]);
            section_gone(handle as usize);
            inplace::views_gone(view.Value as usize, 2 * PAGE);
            mem::UnmapViewOfFile(view);
            inplace::title_memory_section_gone(handle as usize);
            CloseHandle(handle);
        }
    }

    #[test]
    fn retire_through_other_view_blocks_unmap_until_fence_value_arrives() {
        let views = Views::new();
        let device = card();
        let source = views.source(&device);
        let spans = || inplace::section_views_touched([(views.second.Value as usize, PAGE)]);
        let mapping = begin_change();
        let completed = 6;
        let wait = |completed| super::super::wait_prompt(|| completed, 7, Instant::now());
        assert!(retire_with(spans(), || {
            let heaps = L0_HEAPS.lock().unwrap();
            assert!(heaps.sections.heaps[&(views.handle as usize)].as_ref().unwrap().retiring);
            wait(completed)
        }).is_err(), "an incomplete fence must block the unmap");
        assert!(L0_HEAPS.lock().unwrap().sections.heaps.contains_key(&(views.handle as usize)));
        drop(mapping);
        assert_eq!(resolve(&device, Mode::All, views.first.Value as usize + 64, 4096), Err(Refusal::Retiring));
        let _mapping = begin_change();
        assert!(retire_with(spans(), || wait(7)).is_ok());
        assert!(!L0_HEAPS.lock().unwrap().sections.heaps.contains_key(&(views.handle as usize)));
        assert_eq!(source.handle, views.handle as usize);
    }
}
