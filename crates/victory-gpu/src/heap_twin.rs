//! The title's 32-bit graphics heap as private memory with a write-only twin
//! in the card's memory (`VICTORY_HEAP_TWIN`; experimental, off by default).
//!
//! Adapted from Darner (GPL-3.0-or-later, commit e6245bf,
//! `crates/darner-gpu/src/heap_twin.rs` L1-L48, L165-L229, L364-L515;
//! `crates/darner-hle/src/modules/xmem.rs` L495-L570), with one change of
//! substance: Darner finds the heap by its size and allocation type, written
//! down per build (`darner-game/src/lib.rs` L43, L174). Here nothing of one
//! build is written down; the heap is found by what the title asks of
//! `XMemVirtualAlloc` (the discovery rule, [`is_heap_request`]), and what of
//! it gets the twin by the memory class the title gives each part
//! (`crate::memclass`), not by a byte count.
//!
//! Discovery rule: the heap is a reservation the title makes with no base
//! address, with both graphics bits and the 32-bit address bit in its XMem
//! flags, not committed and not replacing a placeholder, that takes its
//! pages later: a placeholder (`MEM_RESERVE_PLACEHOLDER`, whose page size is
//! chosen only when its parts are replaced) or a reservation of 64 KiB or
//! 2 MiB pages. The kit sets the low 4 GB aside for graphics allocations
//! that need 32-bit addresses (MEM-A7; the driver's descriptor heaps and
//! pipeline memory, MEM-A32); physical pages map only into reservations of
//! 64 KiB or 2 MiB pages with no commit (MEM-A13), which for a placeholder
//! are its replacements. The first such reservation is the heap; later ones
//! are counted. Its parts are the title's later placeholder replacements in
//! it, each with the GPU protection the title asks (MEM-A3, MEM-A10). With
//! the switch on, every `XMemVirtualAlloc` with the 32-bit address bit is
//! logged with what the rule says of it ([`asked`]).
//!
//! Modes (launch only):
//! - `0` (unset): nothing here runs; every function returns at its first
//!   line, xmem reserves and maps the heap as before.
//! - `count`: the heap is found and reported, nothing is changed: its
//!   parts and their classes, the title's mappings into it and any page of
//!   it shown at a second address (an alias the twin could not keep), the
//!   write faults the guards take in it, what host copies refresh from it,
//!   and the buffers and windows a twin would hold.
//! - `ro`: the heap is private memory the kernel watches (xmem); buffers and
//!   windows wholly inside its GPU read-only parts are placed in the twin.
//!   GPU read-only memory has no GPU store for a conforming title
//!   (MEM-A29/A30, CP-A23, LD-A12): what the twin never sends back the
//!   title cannot miss.
//! - `1` (or `all`): as `ro`, and the parts that are write-combined or
//!   cached non-coherent too (Darner's choice). Shader writes there stay in
//!   the twin, never seen by the title's CPU (breaks LD-A1 for a title that
//!   reads them; the shipped `unified_back 1` already leaves such writes
//!   uncopied for write-combined pieces over its floor), and a 4 KiB part
//!   the CPU wrote is sent over what shaders wrote beside it.
//!
//! On (`ro`, `1`): before each host submission ([`sync`]) the 4 KiB parts of
//! the twin's used chunks that the title wrote since are copied up, one
//! write-only stream into the card's memory, asked of the write watch's
//! journal (`crate::watch::writes_now`), so the other copies of the same
//! memory (textures, buffers not placed) keep their own answers. The
//! journal is asked first and the bytes copied after: a write made between
//! them is noted again by the kernel and copied at the next sync. The card
//! reads the twin; draws ask no refresh of what is placed in it
//! (`crate::shadow`'s placed copies, as for `VICTORY_INPLACE`).
//!
//! What on assumes (not checked by code; `count` measures 1 and 2):
//! 1. No page of the heap is shown at a second address, and nothing writes
//!    its physical pages other than through the heap (MEM-A16). xmem answers
//!    the title's mappings into the private heap without mapping; writes of
//!    ours to its physical pages are also made in the heap.
//! 2. No page-mapping copy (MEM-A22) moves the heap's GPU mappings.
//! 3. Every earlier host submission has run when the next one is synced:
//!    true while each is waited for (admission checks effective late
//!    submission, including the relay default), so the CPU never writes twin bytes a list in
//!    flight reads.
//! 4. The driver offers GPU upload heaps (a resizable BAR); without one no
//!    twin is made and copies are made as for other private memory.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock, RwLock};

victory_core::launch_var!(
    "VICTORY_HEAP_TWIN",
    "0",
    "The title's 32-bit graphics heap as private memory with a write-only twin on the card (count: find and report only; ro: twin its GPU read-only parts; 1: also write-combined and cached non-coherent parts; 0: off)"
);

/// What `VICTORY_HEAP_TWIN` asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off,
    Count,
    Ro,
    All,
}

impl Mode {
    /// Whether the heap becomes private memory with a twin.
    pub fn on(self) -> bool {
        matches!(self, Mode::Ro | Mode::All)
    }
}

/// The mode a value of `VICTORY_HEAP_TWIN` asks for; anything else is off.
pub(crate) fn parse_mode(value: Option<&str>) -> Mode {
    match value.map(str::trim) {
        Some("count") => Mode::Count,
        Some("ro") => Mode::Ro,
        Some("1" | "all") => Mode::All,
        _ => Mode::Off,
    }
}

/// `VICTORY_HEAP_TWIN`, read once.
pub fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let mode = parse_mode(std::env::var("VICTORY_HEAP_TWIN").ok().as_deref());
        if mode != Mode::Off {
            tracing::info!(?mode, "VICTORY_HEAP_TWIN: the title's 32-bit graphics heap is looked for");
        }
        mode
    })
}

// Allocation type bits (the console's page sizes as xmem reads them: bit
// `PAGES_2M` alone is 2 MiB pages, with bit 0x40_0000 too it is 64 KiB).
const PAGES_2M: u32 = 0x2000_0000;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_REPLACE_PLACEHOLDER: u32 = 0x4000;
const MEM_RESERVE_PLACEHOLDER: u32 = 0x4_0000;
/// XMem flags: both bits of memory both processors reach (CPU-only memory
/// has the low one alone), and the bit of its 32-bit form.
const GRAPHICS: u64 = 3;
const ADDRESS_32BIT: u64 = 4;
/// The unit placed buffers and the heap are cut on.
const K64: usize = 64 << 10;

/// The discovery rule's terms for an `XMemVirtualAlloc` call: each as what
/// is said when the call fails it, and whether the call meets it.
fn terms(base_null: bool, kind: u32, flags: u64) -> [(&'static str, bool); 7] {
    [
        ("a base given", base_null),
        ("no 32-bit address bit", flags & ADDRESS_32BIT != 0),
        ("not graphics memory", flags & GRAPHICS == GRAPHICS),
        ("not a reservation", kind & MEM_RESERVE != 0),
        ("committed", kind & MEM_COMMIT == 0),
        ("replaces a placeholder", kind & MEM_REPLACE_PLACEHOLDER == 0),
        // (`PAGES_2M` is in the 64 KiB form too.)
        ("neither a placeholder nor 64 KiB or 2 MiB pages", kind & (MEM_RESERVE_PLACEHOLDER | PAGES_2M) != 0),
    ]
}

/// The discovery rule: whether an `XMemVirtualAlloc` call with these
/// arguments (`base_null`: no base address; `kind` and `flags` as the title
/// passed them) reserves, without committing, 32-bit graphics memory that
/// takes its pages later: a placeholder (whose page size is chosen when its
/// parts are replaced) or a reservation of 64 KiB or 2 MiB pages. Nothing of
/// any one build enters it.
pub fn is_heap_request(base_null: bool, kind: u32, flags: u64) -> bool {
    terms(base_null, kind, flags).iter().all(|&(_, met)| met)
}

/// What the rule says of a call: that it matches, or every term it fails.
fn verdict(base_null: bool, kind: u32, flags: u64) -> String {
    let failed: Vec<&str> = terms(base_null, kind, flags).iter().filter(|t| !t.1).map(|t| t.0).collect();
    if failed.is_empty() { "matches the rule".into() } else { format!("fails the rule: {}", failed.join(", ")) }
}

/// Most lines [`asked`] writes in one run.
const ASKED_LINES: u64 = 512;

/// The line [`asked`] writes for a call, if any: only with a mode other than
/// off, only for flags with the 32-bit address bit.
fn asked_line(mode: Mode, base_null: bool, size: usize, kind: u32, flags: u64, protect: u32) -> Option<String> {
    (mode != Mode::Off && flags & ADDRESS_32BIT != 0).then(|| {
        format!(
            "VICTORY_HEAP_TWIN: a 32-bit XMemVirtualAlloc: kind {kind:#x}, flags {flags:#x}, size {size:#x}, base_null {base_null}, protect {protect:#x}: {}",
            verdict(base_null, kind, flags)
        )
    })
}

/// An `XMemVirtualAlloc` call as the title made it (`xmem`, before anything
/// is done with it): with the switch on, one line for each call with the
/// 32-bit address bit, matched by the rule or not, so a run shows its
/// candidates even if the rule misses.
pub fn asked(base_null: bool, size: usize, kind: u32, flags: u64, protect: u32) {
    let Some(line) = asked_line(mode(), base_null, size, kind, flags, protect) else { return };
    static LINES: AtomicU64 = AtomicU64::new(0);
    match LINES.fetch_add(1, Relaxed) + 1 {
        n if n < ASKED_LINES => tracing::info!("{line}"),
        ASKED_LINES => tracing::info!("{line} (the last such line of this run)"),
        _ => {}
    }
}

/// The heap: `[start, end)`, end 0 for none yet; whether it is private.
static RANGE: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static PRIVATE: AtomicBool = AtomicBool::new(false);
/// Taken by the first heap request that becomes private memory.
static CLAIMED: AtomicBool = AtomicBool::new(false);

/// Whether xmem makes the heap of this request private memory (a mode that
/// is on, the request a heap by [`is_heap_request`], the first one, late
/// wait off). Taken once: a `true` must be followed by [`heap_reserved`] or
/// [`heap_refused`].
pub fn wants_private(base_null: bool, kind: u32, flags: u64) -> bool {
    wants_private_in(mode(), base_null, kind, flags)
}

fn wants_private_in(mode: Mode, base_null: bool, kind: u32, flags: u64) -> bool {
    if !mode.on() || !is_heap_request(base_null, kind, flags) {
        return false;
    }
    // The relay can enable late submission even with VICTORY_LATE_WAIT
    // unset. With a single twin, CPU sync must follow all previous readers.
    if crate::host::late() {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| tracing::warn!("VICTORY_HEAP_TWIN refused with effective late submission: its sync needs every submission waited for"));
        return false;
    }
    !CLAIMED.swap(true, SeqCst)
}

/// The host refused the private heap: reserved as always, no twin.
pub fn heap_refused(size: usize, error: &std::io::Error) {
    tracing::warn!(size, %error, "VICTORY_HEAP_TWIN: the title's 32-bit graphics heap as private memory was refused: reserved as always");
}

/// Heaps found by the rule (the first is the heap; more are only counted).
static FOUND: AtomicU64 = AtomicU64::new(0);

/// A reservation the rule names a heap was made at `[at, at + size)`
/// (`private`: as private memory the kernel watches, by xmem).
pub fn heap_reserved(at: usize, size: usize, kind: u32, flags: u64, protect: u32, private: bool) {
    if mode() == Mode::Off || at == 0 || size == 0 {
        return;
    }
    let n = FOUND.fetch_add(1, SeqCst);
    if n == 0 {
        PRIVATE.store(private, SeqCst);
        RANGE[0].store(at, SeqCst);
        RANGE[1].store(at + size, SeqCst);
    }
    tracing::info!(
        at = format_args!("{at:#x}"),
        mb = size >> 20,
        kind = format_args!("{kind:#x}"),
        flags = format_args!("{flags:#x}"),
        protect = format_args!("{protect:#x}"),
        private,
        "VICTORY_HEAP_TWIN: {} 32-bit graphics heap found by the rule{}",
        if n == 0 { "the" } else { "another" },
        if n == 0 { "" } else { " (only counted: the first is the one kept)" }
    );
}

/// The heap's first byte, if one was found.
pub fn heap_start() -> Option<usize> {
    heap().map(|(start, _)| start)
}

/// The title releases the whole heap (xmem, before the host call): nothing
/// is synced or placed from now on.
pub fn heap_released() {
    tracing::warn!("VICTORY_HEAP_TWIN: the title released its 32-bit graphics heap: the twin is left");
    PRIVATE.store(false, SeqCst);
    RANGE[1].store(0, SeqCst);
}

/// The heap's `[start, end)`, if one was found.
fn heap() -> Option<(usize, usize)> {
    let end = RANGE[1].load(Relaxed);
    (end != 0).then(|| (RANGE[0].load(Relaxed), end))
}

/// Whether `[at, at + len)` has a byte in the heap (`len` 0 counts as one).
#[inline]
pub fn touches_heap(at: usize, len: usize) -> bool {
    let end = RANGE[1].load(Relaxed);
    end != 0 && at < end && at.saturating_add(len.max(1)) > RANGE[0].load(Relaxed)
}

/// Whether `[at, at + len)` lies in the heap (`len` 0 counts as one byte).
#[inline]
pub fn in_heap(at: usize, len: usize) -> bool {
    let end = RANGE[1].load(Relaxed);
    end != 0 && at >= RANGE[0].load(Relaxed) && at.saturating_add(len.max(1)) <= end
}

/// Whether the heap is private memory with the twin's sync (xmem answers its
/// splits and mappings itself).
#[inline]
pub fn private_heap(at: usize, len: usize) -> bool {
    PRIVATE.load(Relaxed) && in_heap(at, len)
}

/// The parts the title made in the heap: start -> (end, protection).
static PARTS: RwLock<BTreeMap<usize, (usize, u32)>> = RwLock::new(BTreeMap::new());

/// The title made a part `[at, at + len)` of a placeholder with `protect`.
pub fn heap_part(at: usize, len: usize, protect: u32) {
    if mode() == Mode::Off || !in_heap(at, len) {
        return;
    }
    let mut parts = PARTS.write().unwrap_or_else(|e| e.into_inner());
    let over: Vec<usize> = parts.range(..at + len).filter(|(_, (e, _))| *e > at).map(|(s, _)| *s).collect();
    for s in over {
        parts.remove(&s);
    }
    parts.insert(at, (at + len, protect));
    let (start, _) = heap().unwrap_or((at, 0));
    tracing::info!(
        offset = format_args!("{:#x}", at - start),
        kib = len >> 10,
        protect = format_args!("{protect:#x}"),
        class = crate::memclass::NAMES[crate::memclass::of_protection(protect)],
        "VICTORY_HEAP_TWIN: a part of the heap"
    );
}

/// Per-frame counters, swapped out by [`line`].
#[derive(Clone, Copy)]
#[repr(usize)]
enum C {
    TitleSubmits,
    HostSubmits,
    Faults,
    Refreshes,
    RefreshBytes,
    PlaceAsks,
    PlaceAskBytes,
    PlaceEligible,
    PlaceEligibleBytes,
    Placed,
    PlacedBytes,
    Syncs,
    SyncParts,
    SyncUs,
    AskUs,
    Unanswered,
    MapPages,
    Aliases,
    PhysicalWrites,
    Mirrored,
    PageCopies,
    Frees,
    AsksAcross,
    AsksAcrossBytes,
    GpuWrites,
    GpuWriteBytes,
    KernelAsks,
    KernelAskUs,
    MapFilled,
    MapFilledNonzero,
    MapBack,
    Served,
    ServedBytes,
    MissClass,
    MissClassBytes,
    MissEdge,
    MissEdgeBytes,
    SyncLeftOut,
    KernelAsksDescriptor,
    KernelAskDescriptorUs,
    N,
}

static STATS: [AtomicU64; C::N as usize] = [const { AtomicU64::new(0) }; C::N as usize];

#[inline]
fn add(c: C, n: u64) {
    STATS[c as usize].fetch_add(n, Relaxed);
}

/// The title submitted lists (`crate::queue`).
#[inline]
pub(crate) fn title_submitted() {
    if heap().is_some() {
        add(C::TitleSubmits, 1);
    }
}

/// A write fault our guards took at `at` (`crate::watch`): counted if in the
/// heap (the faults the private heap does without).
#[inline]
pub(crate) fn fault(at: usize) {
    if in_heap(at, 1) {
        add(C::Faults, 1);
    }
}

/// A host copy refreshed `bytes` of `[from, to)` from title memory
/// (`crate::shadow`): counted if in the heap (what the twin replaces).
#[inline]
pub(crate) fn refreshed(from: usize, to: usize, bytes: usize) {
    if bytes != 0 && in_heap(from, to - from) {
        add(C::Refreshes, 1);
        add(C::RefreshBytes, bytes as u64);
    }
}

/// The title mapped `pages` physical pages into the heap (`xmem`); `aliased`
/// of them are shown at another address too.
pub fn mapped(pages: u64, aliased: u64) {
    add(C::MapPages, pages);
    add(C::Aliases, aliased);
}

/// A page of the heap was shown at another address (`xmem`): an alias.
pub fn aliased(pages: u64) {
    add(C::Aliases, pages);
}

/// We wrote `bytes` into physical pages the heap holds (DirectStorage);
/// `mirrored`: the same bytes were written in the private heap.
pub fn physical_write(bytes: u64, mirrored: bool) {
    add(C::PhysicalWrites, bytes);
    if mirrored {
        add(C::Mirrored, bytes);
    }
}

/// A page-mapping copy moved mappings into or out of the heap (assumption 2).
pub fn page_copy(pages: u64) {
    add(C::PageCopies, pages);
}

/// The title freed, split or joined parts of the private heap (answered by
/// xmem without a host call).
pub fn freed() {
    add(C::Frees, 1);
}

/// The part of the private heap that holds all of `[at, at + len)`, if it
/// is of a class the mode takes: `(start, bytes)`. `None` at one load with
/// the switch off or in `count`.
///
/// Why parts and not only buffers: the title's one buffer over the heap
/// (run 20261204-175027: `0x10d00000` + 174 MB, from 11 MB in to the end)
/// spans its GPU read-only, write-combined and non-coherent parts, so `ro`
/// never takes it whole ([`eligible`]); a draw's or a view's range inside
/// one GPU read-only part is placed as that part (`crate::shadow`).
pub(crate) fn part_of(at: u64, len: u64) -> Option<(u64, u64)> {
    part_of_in(mode(), at, len)
}

fn part_of_in(mode: Mode, at: u64, len: u64) -> Option<(u64, u64)> {
    if !mode.on() || !private_heap(at as usize, len as usize) {
        return None;
    }
    let (at, end) = (at as usize, at as usize + len.max(1) as usize);
    let parts = PARTS.read().unwrap_or_else(|e| e.into_inner());
    let (&start, &(part_end, protect)) = parts.range(..=at).next_back()?;
    (end <= part_end && takes(mode, crate::memclass::of_protection(protect))).then_some((start as u64, (part_end - start) as u64))
}

/// Whether `crate::shadow`'s lookups ask the twin's parts first in `mode`
/// (`ro` and `1`; the gate of the site [`part_cached`] counts at).
#[inline]
pub(crate) fn asks_parts(mode: Mode) -> bool {
    mode.on()
}

/// The copy of the twinned part holding `[at, at + len)` from `cache` (by
/// the part's start), made by `make(start, bytes)` at the first ask and kept
/// (a refusal too): the lookups' site (`crate::shadow`). Every ask is
/// counted, answered or not: run 20261204-230205 counted only the asks
/// that reached [`place`], which after the first are all answered from the
/// cache, so the frame line read "asked to place 0" every frame while the
/// 27 MB part sat in the twin (a zero of no observer).
pub(crate) fn part_cached<T: Clone>(
    cache: &RwLock<BTreeMap<u64, Option<T>>>,
    at: u64,
    len: u64,
    make: impl FnOnce(u64, u64) -> Option<T>,
) -> Option<T> {
    part_cached_in(mode(), cache, at, len, make)
}

fn part_cached_in<T: Clone>(
    mode: Mode,
    cache: &RwLock<BTreeMap<u64, Option<T>>>,
    at: u64,
    len: u64,
    make: impl FnOnce(u64, u64) -> Option<T>,
) -> Option<T> {
    let Some((start, bytes)) = part_of_in(mode, at, len) else {
        missed(at, len);
        return None;
    };
    let known = cache.read().unwrap_or_else(|e| e.into_inner()).get(&start).cloned();
    let got = match known {
        Some(known) => known,
        None => {
            let mut parts = cache.write().unwrap_or_else(|e| e.into_inner());
            match parts.get(&start) {
                Some(known) => known.clone(),
                None => {
                    let made = make(start, bytes);
                    parts.insert(start, made.clone());
                    made
                }
            }
        }
    };
    if got.is_some() {
        add(C::Served, 1);
        add(C::ServedBytes, len.max(1));
    }
    got
}

/// A lookup the twin did not answer: counted if it lies in the private heap
/// (or crosses its edge), by why: wholly inside one part of a class the
/// mode does not take, or across a part's edge (or the heap's, or with no
/// part recorded). What these read comes from the old copies.
fn missed(at: u64, len: u64) {
    if !PRIVATE.load(Relaxed) || !touches_heap(at as usize, len as usize) {
        return;
    }
    let (a, end) = (at as usize, at as usize + len.max(1) as usize);
    let inside_one = in_heap(a, len as usize) && {
        let parts = PARTS.read().unwrap_or_else(|e| e.into_inner());
        parts.range(..=a).next_back().is_some_and(|(_, &(part_end, _))| end <= part_end)
    };
    if inside_one {
        add(C::MissClass, 1);
        add(C::MissClassBytes, len.max(1));
    } else {
        add(C::MissEdge, 1);
        add(C::MissEdgeBytes, len.max(1));
    }
}

/// Shaders were declared to write `[at, at + len)` of a placed copy
/// (`crate::shadow`): counted if in the private heap. What they write stays
/// in the twin; a conforming title has no GPU store in GPU read-only memory
/// (`ro`: must stay 0; MEM-A29/A30, LD-A1).
#[inline]
pub(crate) fn gpu_wrote(at: u64, len: u64) {
    if private_heap(at as usize, len as usize) {
        add(C::GpuWrites, 1);
        add(C::GpuWriteBytes, len);
    }
}

/// The kernel is about to be asked what was written of `[at, at + len)`
/// (`crate::watch`): a clock if that touches the heap with the switch on
/// (the askings the private heap costs), else `None` at one load.
/// The bool: whether the asking touches a shader-visible descriptor heap
/// the title placed in the heap ([`descriptor_heap`]).
#[inline]
pub(crate) fn kernel_asking(at: usize, len: usize) -> Option<(std::time::Instant, bool)> {
    (mode() != Mode::Off && touches_heap(at, len)).then(|| (std::time::Instant::now(), touches_descriptors(at, len)))
}

/// [`kernel_asking`]'s asking is answered.
pub(crate) fn kernel_asked(began: Option<(std::time::Instant, bool)>) {
    if let Some((began, descriptors)) = began {
        let us = began.elapsed().as_micros() as u64;
        add(C::KernelAsks, 1);
        add(C::KernelAskUs, us);
        if descriptors {
            add(C::KernelAsksDescriptor, 1);
            add(C::KernelAskDescriptorUs, us);
        }
    }
}

/// The shader-visible descriptor heaps the title placed in the heap.
static DESCRIPTOR_RANGES: RwLock<Vec<(usize, usize)>> = RwLock::new(Vec::new());

fn touches_descriptors(at: usize, len: usize) -> bool {
    let end = at.saturating_add(len.max(1));
    DESCRIPTOR_RANGES.read().unwrap_or_else(|e| e.into_inner()).iter().any(|&(a, e)| at < e && end > a)
}

/// Shader-visible descriptor heaps the title placed in the heap (their
/// write-tracked records are asked of the kernel when private): count, bytes.
static DESCRIPTOR_HEAPS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The title placed a shader-visible descriptor heap at `[at, at + len)`
/// (`crate::descriptor`, its records tracked for raw writes).
pub(crate) fn descriptor_heap(at: usize, len: usize) {
    if mode() != Mode::Off && touches_heap(at, len) {
        let n = DESCRIPTOR_HEAPS[0].fetch_add(1, Relaxed);
        DESCRIPTOR_HEAPS[1].fetch_add(len as u64, Relaxed);
        DESCRIPTOR_RANGES.write().unwrap_or_else(|e| e.into_inner()).push((at, at + len));
        if n < 16 {
            let start = heap().map_or(at, |(s, _)| s);
            tracing::info!(
                offset = format_args!("{:#x}", at.wrapping_sub(start)),
                kib = len >> 10,
                parts = parts_in(at, len),
                "VICTORY_HEAP_TWIN: a shader-visible descriptor heap in the heap"
            );
        }
    }
}

/// The parts of the heap `[at, at + len)` lies in, as `offset+KiB class`.
fn parts_in(at: usize, len: usize) -> String {
    let start = heap().map_or(0, |(s, _)| s);
    let end = at.saturating_add(len.max(1));
    let parts = PARTS.read().unwrap_or_else(|e| e.into_inner());
    let found: Vec<String> = parts
        .iter()
        .filter(|&(&a, &(e, _))| a < end && e > at)
        .map(|(&a, &(e, p))| format!("{:#x}+{} KiB {}", a - start, (e - a) >> 10, crate::memclass::NAMES[crate::memclass::of_protection(p)]))
        .collect();
    if found.is_empty() { "none recorded".into() } else { found.join(", ") }
}

/// The title mapped `pages` physical pages into the private heap (xmem):
/// their bytes were copied in from the pages (MEM-A16: an address shows
/// its page's bytes), `nonzero` of them held something; `back` pages
/// unmapped or replaced there got the heap's bytes copied out first.
pub fn map_filled(pages: u64, nonzero: u64, back: u64) {
    add(C::MapFilled, pages);
    add(C::MapFilledNonzero, nonzero);
    add(C::MapBack, back);
}

/// Classes the twin takes in `mode`.
fn takes(mode: Mode, class: usize) -> bool {
    use crate::memclass as m;
    match mode {
        Mode::Ro => class == m::GPU_RO,
        Mode::All => matches!(class, m::GPU_RO | m::WC | m::NONCOHERENT),
        Mode::Off | Mode::Count => false,
    }
}

/// Whether every byte of `[start, start + len)` is of a class `mode` takes
/// (by the protection the title gave each part; unknown is never taken).
fn eligible(mode: Mode, start: u64, len: u64) -> bool {
    let pieces = crate::memclass::pieces(start, len.max(1));
    !pieces.is_empty() && pieces.iter().all(|&(_, _, class)| takes(mode, class))
}

/// The twin: the heap's `[start, end)` in one GPU upload heap at the same
/// offsets, mapped for the CPU (written, never read).
struct Twin {
    start: usize,
    end: usize,
    mapped: usize,
    heap: Option<windows::Win32::Graphics::Direct3D12::ID3D12Heap>,
    /// Of each [`CHUNK`]: whether a buffer or window is placed there (only
    /// those are synced).
    used: Vec<AtomicBool>,
    /// Of each chunk: the journal's asking up to which the twin holds the
    /// CPU's writes.
    after: Mutex<Vec<u64>>,
    /// The byte ranges placed buffers cover (the only bytes the card reads
    /// of the twin): a sync copies nothing outside them. Locked after
    /// `after`.
    spans: Mutex<Vec<(usize, usize)>>,
}

// SAFETY: D3D12 objects are free-threaded; `mapped` is an address.
unsafe impl Send for Twin {}
// SAFETY: as above.
unsafe impl Sync for Twin {}

/// The unit kept up to date (2 MiB; Darner's).
const CHUNK: usize = 2 << 20;
/// Chunks one asking of the journal covers at most (32 MiB; Darner's).
const PIECE: usize = 16;

static TWIN: OnceLock<Option<Twin>> = OnceLock::new();

/// Whether a twin was made (and [`sync`] has work).
#[inline]
fn active() -> bool {
    TWIN.get().is_some_and(Option::is_some)
}

/// The twin, made at the first placement (the host device exists by then).
fn twin() -> Option<&'static Twin> {
    TWIN.get_or_init(|| {
        let (start, end) = heap()?;
        match make(start, end) {
            Ok(twin) => Some(twin),
            Err(why) => {
                tracing::warn!(why, "VICTORY_HEAP_TWIN: no twin of the heap: its copies are made as for other private memory");
                None
            }
        }
    })
    .as_ref()
}

fn make(start: usize, end: usize) -> Result<Twin, String> {
    use windows::Win32::Graphics::Direct3D12::*;
    let host = crate::host::host().ok_or("no host device")?;
    if !host.mapped_card_memory() {
        return Err("the driver has no GPU upload heaps".into());
    }
    let len = end - start;
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: len as u64,
        Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_GPU_UPLOAD, ..Default::default() },
        Alignment: 0,
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
    };
    let mut heap: Option<ID3D12Heap> = None;
    // SAFETY: plain creation.
    unsafe { host.device.CreateHeap(&desc, &mut heap) }.map_err(|e| format!("no GPU upload heap of {} MB: {e}", len >> 20))?;
    let heap = heap.ok_or("no heap")?;
    // One buffer over all of it, mapped once for the CPU's writes.
    let whole = place_plain(&host.device, &heap, 0, len as u64).map_err(|e| format!("no buffer: {e}"))?;
    let mut data: *mut std::ffi::c_void = std::ptr::null_mut();
    let none = D3D12_RANGE { Begin: 0, End: 0 };
    // SAFETY: a live buffer in a CPU-visible heap.
    unsafe { whole.Map(0, Some(&none), Some(&mut data)) }.map_err(|e| format!("not mapped: {e}"))?;
    crate::host::name(&whole, || format!("twin of the title's 32-bit graphics heap {start:#x}+{len:#x}"));
    // (The mapping stays while the heap does: the buffer is kept with it.)
    std::mem::forget(whole);
    let chunks = len.div_ceil(CHUNK);
    tracing::info!(
        start = format_args!("{start:#x}"),
        mb = len >> 20,
        "VICTORY_HEAP_TWIN: the heap has a twin in the card's memory, written by the CPU before each submission"
    );
    Ok(Twin {
        start,
        end,
        mapped: data as usize,
        heap: Some(heap),
        used: (0..chunks).map(|_| AtomicBool::new(false)).collect(),
        after: Mutex::new(vec![0; chunks]),
        spans: Mutex::new(Vec::new()),
    })
}

/// A buffer over `size` bytes of `heap` from `offset`, which shaders may read
/// and write.
fn place_plain(
    device: &windows::Win32::Graphics::Direct3D12::ID3D12Device,
    heap: &windows::Win32::Graphics::Direct3D12::ID3D12Heap,
    offset: u64,
    size: u64,
) -> windows::core::Result<windows::Win32::Graphics::Direct3D12::ID3D12Resource> {
    use windows::Win32::Graphics::Direct3D12::*;
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size.max(1),
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    };
    let mut placed: Option<ID3D12Resource> = None;
    // SAFETY: plain creation in a live heap.
    unsafe { device.CreatePlacedResource(heap, offset, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut placed)? };
    placed.ok_or_else(windows::core::Error::empty)
}

/// The chunks of a twin from `start` with `chunks` of them that hold
/// `[at, at + len)`, as `first..=last`.
fn chunk_span(start: usize, chunks: usize, at: usize, len: usize) -> (usize, usize) {
    let len = len.max(1);
    let first = (at - start) / CHUNK;
    let last = ((at + len - 1 - start) / CHUNK).min(chunks - 1);
    (first, last)
}

/// Title memory `[start, start + len)` for a buffer (`window` false) or a
/// window outside buffers, in the twin, if the mode places it there
/// (`crate::inplace::place_for`); `None` leaves the caller to make a copy.
/// With `count` the asks are counted and nothing is placed.
pub(crate) fn place(start: u64, len: u64, window: bool) -> Option<crate::inplace::Placed> {
    let mode = mode();
    if mode == Mode::Off {
        return None;
    }
    if !in_heap(start as usize, len as usize) {
        // (Across the heap's edge: never placed, counted.)
        if touches_heap(start as usize, len as usize) {
            add(C::AsksAcross, 1);
            add(C::AsksAcrossBytes, len);
        }
        return None;
    }
    add(C::PlaceAsks, 1);
    add(C::PlaceAskBytes, len);
    // (`count`: what `ro` would place, as the class record says.)
    let judged = if mode == Mode::Count { Mode::Ro } else { mode };
    if !eligible(judged, start, len) {
        return None;
    }
    add(C::PlaceEligible, 1);
    add(C::PlaceEligibleBytes, len);
    if !mode.on() || !PRIVATE.load(Relaxed) {
        return None;
    }
    let t = twin()?;
    let host = crate::host::host()?;
    let at = (start as usize) & !(K64 - 1);
    let end = ((start + len.max(1)) as usize).next_multiple_of(K64).min(t.end);
    if at < t.start || end <= at {
        return None;
    }
    let buffer = match place_plain(&host.device, t.heap.as_ref()?, (at - t.start) as u64, (end - at) as u64) {
        Ok(buffer) => buffer,
        Err(e) => {
            static SAID: AtomicU64 = AtomicU64::new(0);
            if SAID.fetch_add(1, Relaxed) < 8 {
                tracing::warn!(start = format_args!("{start:#x}"), len, error = %e, "VICTORY_HEAP_TWIN: not placed in the twin: a copy instead");
            }
            return None;
        }
    };
    // From now on the card reads these bytes: each sync keeps them.
    let (first, last) = chunk_span(t.start, t.used.len(), at, end - at);
    t.cover(at, end, first, last);
    add(C::Placed, 1);
    add(C::PlacedBytes, len);
    PLACED_TOTAL[0].fetch_add(1, Relaxed);
    PLACED_TOTAL[1].fetch_add(len, Relaxed);
    crate::inplace::counted(window, len);
    // SAFETY: a live buffer.
    let gpu = unsafe { buffer.GetGPUVirtualAddress() } + (start - at as u64);
    Some(crate::inplace::Placed { buffer, heap: t.heap.clone()?, gpu, bias: start - at as u64 })
}

/// Placements made since the start: count, bytes (the frame line's
/// per-frame `placed` is 0 once every part is made).
static PLACED_TOTAL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

impl Twin {
    /// The card reads `[at, end)` (chunks `first..=last`) from now on. The
    /// chunks' askings start again from 0: bytes of the new range written
    /// before and left out by earlier syncs (outside the spans of their
    /// time) are copied at the next sync.
    fn cover(&self, at: usize, end: usize, first: usize, last: usize) {
        let mut after = self.after.lock().unwrap_or_else(|e| e.into_inner());
        self.spans.lock().unwrap_or_else(|e| e.into_inner()).push((at, end));
        for c in first..=last {
            after[c] = 0;
            self.used[c].store(true, SeqCst);
        }
    }
}

/// `runs` cut to `spans`, and the bytes left out.
fn clip(runs: &[(usize, usize)], spans: &[(usize, usize)]) -> (Vec<(usize, usize)>, usize) {
    let mut kept = Vec::new();
    let (mut all, mut inside) = (0, 0);
    for &(a, b) in runs {
        all += b - a;
        let mut cut: Vec<(usize, usize)> = spans.iter().map(|&(s, e)| (a.max(s), b.min(e))).filter(|(x, y)| y > x).collect();
        cut.sort_unstable();
        // (Spans may overlap: joined.)
        let mut joined: Vec<(usize, usize)> = Vec::new();
        for (x, y) in cut {
            match joined.last_mut() {
                Some((_, e)) if x <= *e => *e = (*e).max(y),
                _ => joined.push((x, y)),
            }
        }
        inside += joined.iter().map(|(x, y)| y - x).sum::<usize>();
        kept.extend(joined);
    }
    (kept, all - inside)
}

/// One sync at a time.
static SYNC_LOCK: Mutex<()> = Mutex::new(());

/// Before a host submission runs, with every earlier one run (assumption 3):
/// the 4 KiB parts of the twin's used chunks that were written since the
/// last sync are copied up. Nothing without a twin.
pub(crate) fn sync() {
    if heap().is_some() {
        add(C::HostSubmits, 1);
    }
    if !active() || heap().is_none() {
        return;
    }
    let Some(t) = twin() else { return };
    let started = std::time::Instant::now();
    let _one = SYNC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    sync_twin(t, &mut |_| {});
    add(C::Syncs, 1);
    add(C::SyncUs, started.elapsed().as_micros() as u64);
}

/// The runs of used chunks among `n` (`used(c)`), cut at `most` chunks each,
/// as `(first, end)`.
fn pieces(n: usize, used: impl Fn(usize) -> bool, most: usize) -> Vec<(usize, usize)> {
    let mut pieces = Vec::new();
    let mut c = 0;
    while c < n {
        if !used(c) {
            c += 1;
            continue;
        }
        let first = c;
        while c < n && c - first < most && used(c) {
            c += 1;
        }
        pieces.push((first, c));
    }
    pieces
}

/// [`sync`] of `t`, piece by piece; `between(piece)` runs after a piece's
/// asking and before its copy (tests write there). False if the journal
/// could not answer for some of it (that part stays as it was, and is asked
/// again at the next sync).
fn sync_twin(t: &Twin, between: &mut dyn FnMut(usize)) -> bool {
    let mut after = t.after.lock().unwrap_or_else(|e| e.into_inner());
    let spans = t.spans.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut all = true;
    for (k, (first, end)) in pieces(t.used.len(), |c| t.used[c].load(SeqCst), PIECE).into_iter().enumerate() {
        let since = after[first..end].iter().copied().min().unwrap_or(0);
        let (from, to) = (t.start + first * CHUNK, (t.start + end * CHUNK).min(t.end));
        match sync_run(t, from, to, since, &spans, &mut || between(k)) {
            Some(now) => after[first..end].iter_mut().for_each(|a| *a = now),
            None => {
                add(C::Unanswered, 1);
                all = false;
            }
        }
    }
    all
}

/// The byte ranges to copy for written `pages` (64 KiB page numbers, each
/// with its written 4 KiB parts in `parts`), joined where they follow one
/// another and cut to `[from, to)`. (Darner e6245bf heap_twin.rs L474-L491.)
fn copy_runs(pages: &[usize], parts: &[u16], from: usize, to: usize) -> Vec<(usize, usize)> {
    let page = crate::watch::PAGE;
    let part = page / 16;
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (&p, &mask) in pages.iter().zip(parts) {
        for k in (0..16).filter(|k| mask >> k & 1 != 0) {
            let at = p * page + k * part;
            match runs.last_mut() {
                Some((_, e)) if *e == at => *e = at + part,
                _ => runs.push((at, at + part)),
            }
        }
    }
    runs.into_iter().map(|(a, b)| (a.max(from), b.min(to))).filter(|(a, b)| b > a).collect()
}

/// Copies up what the CPU wrote in `[from, to)` since the journal's asking
/// `since`: the journal is asked first (the kernel's bits are reset and
/// noted under a new number), then the bytes are copied; a write made after
/// the asking is noted again by the kernel and copied at a later sync.
/// Gives the asking the twin now holds (`None`: no answer).
/// Only bytes inside `spans` are copied (the rest of a written 4 KiB part
/// in a used chunk is read by no placed buffer; counted as left out).
fn sync_run(t: &Twin, from: usize, to: usize, since: u64, spans: &[(usize, usize)], between: &mut dyn FnMut()) -> Option<u64> {
    let asking = std::time::Instant::now();
    let (now, pages) = crate::watch::writes_now(from, to)?;
    let written: Vec<(usize, u64)> = pages.iter().filter(|&&(_, at)| at > since).map(|&(p, _)| (p, since)).collect();
    let parts = crate::watch::parts_written(&written);
    add(C::AskUs, asking.elapsed().as_micros() as u64);
    between();
    let pages: Vec<usize> = written.iter().map(|&(p, _)| p).collect();
    let mut copied = 0u64;
    let (runs, left_out) = clip(&copy_runs(&pages, &parts, from, to), spans);
    add(C::SyncLeftOut, left_out.div_ceil(4096) as u64);
    for (a, b) in runs {
        // SAFETY: the title's committed private memory and the twin, mapped,
        // at the same offset; `[a, b)` lies in `[t.start, t.end)`.
        unsafe { std::ptr::copy_nonoverlapping(a as *const u8, (t.mapped + (a - t.start)) as *mut u8, b - a) };
        copied += (b - a).div_ceil(4096) as u64;
    }
    add(C::SyncParts, copied);
    Some(now)
}

/// The frame line (only with the switch).
pub(crate) fn line(frames: f64) {
    let mode = mode();
    if mode == Mode::Off || frames <= 0.0 {
        return;
    }
    let s: Vec<f64> = STATS.iter().map(|s| s.swap(0, Relaxed) as f64 / frames).collect();
    let mb = |c: C| s[c as usize] / (1 << 20) as f64;
    let Some((start, end)) = heap() else {
        tracing::info!("heap twin (VICTORY_HEAP_TWIN={mode:?}): no 32-bit graphics heap found by the rule yet");
        return;
    };
    let mut by_class = [0u64; crate::memclass::COUNT];
    let parts = {
        let parts = PARTS.read().unwrap_or_else(|e| e.into_inner());
        for (&a, &(e, p)) in parts.iter() {
            by_class[crate::memclass::of_protection(p)] += (e - a) as u64;
        }
        parts.len()
    };
    let classes: Vec<String> = by_class
        .iter()
        .enumerate()
        .filter(|(_, b)| **b != 0)
        .map(|(c, b)| format!("{} {:.1} MB", crate::memclass::NAMES[c], *b as f64 / (1 << 20) as f64))
        .collect();
    let used = TWIN.get().and_then(Option::as_ref).map_or(0, |t| t.used.iter().filter(|u| u.load(Relaxed)).count() * CHUNK);
    tracing::info!(
        "heap twin (VICTORY_HEAP_TWIN={mode:?}) per frame: heap {start:#x}+{} MB {} ({} found), {parts} parts ({}); title submits {:.1}, host submits {:.1}; \
         write faults in the heap {:.0}; refreshed from the heap {:.0} copies {:.2} MB; asked to place {:.1} ({:.2} MB), of a twinned class {:.1} ({:.2} MB), placed {:.1} ({:.2} MB), placed since the start {} ({:.1} MB); \
         lookups answered by the twin {:.1} ({:.2} MB asked), not answered: of a class not taken {:.1} ({:.2} MB), across a part's edge {:.1} ({:.2} MB); \
         syncs {:.1}, 4 KiB parts copied {:.0} ({:.2} MB), left out (outside placed parts) {:.0}, {:.2} ms ({:.2} ms asking), unanswered {:.1}; twin used {} MB; \
         pages mapped into the heap {:.0}, aliases {:.0} (must be 0 for the twin), physical writes {:.3} MB (mirrored {:.3} MB), page-mapping copies {:.0}, frees answered {:.0};          asked across the heap's edge {:.1} ({:.2} MB, never placed); shader writes declared on the twin {:.1} ({:.2} MB, ro: must be 0);          kernel askings touching the heap {:.1} ({:.2} ms), of which over descriptor heaps {:.1} ({:.2} ms); pages filled from their physical pages at mapping {:.0} ({:.0} not zero), written back at unmapping {:.0};          shader-visible descriptor heaps in the heap {} ({:.1} MB)",
        (end - start) >> 20,
        if PRIVATE.load(Relaxed) { "private" } else { "as views" },
        FOUND.load(Relaxed),
        classes.join(", "),
        s[C::TitleSubmits as usize],
        s[C::HostSubmits as usize],
        s[C::Faults as usize],
        s[C::Refreshes as usize],
        mb(C::RefreshBytes),
        s[C::PlaceAsks as usize],
        mb(C::PlaceAskBytes),
        s[C::PlaceEligible as usize],
        mb(C::PlaceEligibleBytes),
        s[C::Placed as usize],
        mb(C::PlacedBytes),
        PLACED_TOTAL[0].load(Relaxed),
        PLACED_TOTAL[1].load(Relaxed) as f64 / (1 << 20) as f64,
        s[C::Served as usize],
        mb(C::ServedBytes),
        s[C::MissClass as usize],
        mb(C::MissClassBytes),
        s[C::MissEdge as usize],
        mb(C::MissEdgeBytes),
        s[C::Syncs as usize],
        s[C::SyncParts as usize],
        s[C::SyncParts as usize] * 4096.0 / (1 << 20) as f64,
        s[C::SyncLeftOut as usize],
        s[C::SyncUs as usize] / 1000.0,
        s[C::AskUs as usize] / 1000.0,
        s[C::Unanswered as usize],
        used >> 20,
        s[C::MapPages as usize],
        s[C::Aliases as usize],
        mb(C::PhysicalWrites),
        mb(C::Mirrored),
        s[C::PageCopies as usize],
        s[C::Frees as usize],
        s[C::AsksAcross as usize],
        mb(C::AsksAcrossBytes),
        s[C::GpuWrites as usize],
        mb(C::GpuWriteBytes),
        s[C::KernelAsks as usize],
        s[C::KernelAskUs as usize] / 1000.0,
        s[C::KernelAsksDescriptor as usize],
        s[C::KernelAskDescriptorUs as usize] / 1000.0,
        s[C::MapFilled as usize],
        s[C::MapFilledNonzero as usize],
        s[C::MapBack as usize],
        DESCRIPTOR_HEAPS[0].load(Relaxed),
        DESCRIPTOR_HEAPS[1].load(Relaxed) as f64 / (1 << 20) as f64,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{MEM_RELEASE, VirtualFree};

    #[test]
    fn heap_twin_admission_obeys_effective_late_submission() {
        const CHILD: &str = "VICTORY_TEST_TWIN_ADMISSION";
        const TEST: &str = "heap_twin::tests::heap_twin_admission_obeys_effective_late_submission";
        if let Some(expected) = std::env::var_os(CHILD) {
            let admitted = wants_private_in(Mode::Ro, true, RESERVE | PAGES_64K, GRAPHICS | ADDRESS_32BIT);
            assert_eq!(admitted, expected == "admit");
            return;
        }
        for (explicit_wait, expected) in [(None, "refuse"), (Some("0"), "admit")] {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            child.args(["--exact", TEST]).env(CHILD, expected).env("VICTORY_RELAY", "2")
                .env_remove("VICTORY_LATE_WAIT").env_remove("VICTORY_GPU_TIMING")
                .env_remove("VICTORY_KEEP_SNAPSHOTS");
            if let Some(wait) = explicit_wait {
                child.env("VICTORY_LATE_WAIT", wait);
            }
            let result = child.output().unwrap();
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stdout));
            assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"));
        }
    }

    const RESERVE: u32 = 0x2000;
    /// 64 KiB pages: the 2 MiB bit and the one beside it.
    const PAGES_64K: u32 = PAGES_2M | 0x40_0000;

    /// The discovery rule names a 32-bit graphics reservation that takes its
    /// pages later and nothing else (a must-fail case each: no 32-bit bit,
    /// not graphics, a base given, no reserve, committed, a part of a
    /// placeholder, 4 KiB pages).
    #[test]
    fn only_a_32_bit_graphics_placeholder_reservation_is_the_heap() {
        let heap_kind = RESERVE | PAGES_64K;
        assert!(is_heap_request(true, heap_kind, GRAPHICS | ADDRESS_32BIT), "the positive control");
        assert!(is_heap_request(true, RESERVE | PAGES_2M, GRAPHICS | ADDRESS_32BIT), "2 MiB pages");
        assert!(is_heap_request(true, RESERVE | MEM_RESERVE_PLACEHOLDER, GRAPHICS | ADDRESS_32BIT), "a placeholder");
        // The same reservation without the 32-bit bit: the title's big pools.
        assert!(!is_heap_request(true, heap_kind, GRAPHICS), "a 64-bit graphics pool is never the heap");
        // (Other flag bits, such as the address-bit field, do not matter.)
        assert!(is_heap_request(true, heap_kind, GRAPHICS | ADDRESS_32BIT | 0x2000));
        assert!(!is_heap_request(true, heap_kind, ADDRESS_32BIT), "no graphics bits");
        // CPU-only memory has one of the two graphics bits.
        assert!(!is_heap_request(true, heap_kind, 1 | ADDRESS_32BIT), "CPU-only 32-bit memory");
        assert!(!is_heap_request(false, heap_kind, GRAPHICS | ADDRESS_32BIT), "a base given");
        assert!(!is_heap_request(true, PAGES_64K, GRAPHICS | ADDRESS_32BIT), "not a reservation");
        assert!(!is_heap_request(true, heap_kind | MEM_COMMIT, GRAPHICS | ADDRESS_32BIT), "committed at once");
        assert!(!is_heap_request(true, heap_kind | MEM_REPLACE_PLACEHOLDER, GRAPHICS | ADDRESS_32BIT), "a part of one");
        assert!(!is_heap_request(true, RESERVE, GRAPHICS | ADDRESS_32BIT), "4 KiB pages");
    }

    /// The reservation a logged run shows, with its exact arguments: no base,
    /// reserve + placeholder (no page-size bits: those come with the later
    /// replacements), 32-bit graphics flags. With the same kind and no base,
    /// the CPU-only mappable reservations of that log (flags 0x21) and its
    /// 64-bit graphics ones (0x23) are not the heap.
    #[test]
    fn the_logged_placeholder_reservation_is_the_heap() {
        assert!(is_heap_request(true, 0x4_2000, 0x7));
        assert!(!is_heap_request(true, 0x4_2000, 0x21));
        assert!(!is_heap_request(true, 0x4_2000, 0x23));
    }

    /// A call with the 32-bit address bit gets a line with its arguments and
    /// every term it fails, in each mode but off; other calls get none.
    #[test]
    fn a_32_bit_call_is_said_with_what_it_fails() {
        let line = |mode, base_null, kind, flags| asked_line(mode, base_null, 0xb90_0000, kind, flags, 1);
        assert_eq!(
            line(Mode::Count, true, 0x4_2000, 0x7).unwrap(),
            "VICTORY_HEAP_TWIN: a 32-bit XMemVirtualAlloc: kind 0x42000, flags 0x7, size 0xb900000, base_null true, protect 0x1: matches the rule"
        );
        // A later part of that placeholder.
        let part = line(Mode::Ro, false, 0x2040_6000, 0x27).unwrap();
        assert!(part.ends_with("base_null false, protect 0x1: fails the rule: a base given, replaces a placeholder"), "{part}");
        let cpu = line(Mode::All, true, 0x3000, 0x5).unwrap();
        assert!(cpu.ends_with("fails the rule: not graphics memory, committed, neither a placeholder nor 64 KiB or 2 MiB pages"), "{cpu}");
        assert!(line(Mode::Off, true, 0x4_2000, 0x7).is_none(), "off says nothing");
        assert!(line(Mode::Count, true, 0x4_2000, 0x21).is_none(), "no 32-bit bit");
    }

    /// Off (unset, 0, anything unknown): no heap is made private and nothing
    /// is placed or synced; `count` changes nothing either.
    #[test]
    fn off_and_count_change_nothing() {
        assert_eq!(parse_mode(None), Mode::Off);
        assert_eq!(parse_mode(Some("0")), Mode::Off);
        assert_eq!(parse_mode(Some("yes")), Mode::Off);
        assert_eq!(parse_mode(Some(" count ")), Mode::Count);
        assert_eq!(parse_mode(Some("ro")), Mode::Ro);
        assert_eq!(parse_mode(Some("1")), Mode::All);
        let heap_kind = RESERVE | PAGES_64K;
        assert!(!wants_private_in(Mode::Off, true, heap_kind, GRAPHICS | ADDRESS_32BIT));
        assert!(!wants_private_in(Mode::Count, true, heap_kind, GRAPHICS | ADDRESS_32BIT));
        // (This process runs with the switch unset: the hot paths return at
        // once.)
        assert_eq!(mode(), Mode::Off);
        assert!(!active());
        assert!(place(0x1000_0000, 0x100, false).is_none());
        sync();
        assert!(!active());
    }

    /// The twin takes only the classes its mode names: GPU read-only for
    /// `ro`; a write-combined, coherent, uncached, CPU-only or unknown part
    /// is never twinned by `ro`.
    #[test]
    fn ro_takes_only_gpu_read_only_parts() {
        use crate::memclass as m;
        assert!(takes(Mode::Ro, m::GPU_RO));
        for class in [m::UNKNOWN, m::WC, m::COHERENT, m::NONCOHERENT, m::CPU_ONLY, m::UNCACHED] {
            assert!(!takes(Mode::Ro, class), "ro took {}", m::NAMES[class]);
        }
        for class in [m::UNKNOWN, m::COHERENT, m::CPU_ONLY, m::UNCACHED] {
            assert!(!takes(Mode::All, class), "all took {}", m::NAMES[class]);
        }
        assert!(!takes(Mode::Count, m::GPU_RO) && !takes(Mode::Off, m::GPU_RO));
    }

    /// A range is placed only if every byte of it is of a class the mode
    /// takes, by the protection the title gave: a write-combined part, a
    /// range across two classes, or memory with no record is never placed.
    #[test]
    fn a_range_not_wholly_of_a_twinned_class_is_never_placed() {
        // (Far from any other test's addresses: the class record is global.)
        let a: u64 = 0x7e00_0000_0000;
        let k = 64 << 10;
        crate::memclass::title_memory_protection(a as usize, k, 0x1000 | 0x4, GRAPHICS | ADDRESS_32BIT, true, false);
        crate::memclass::title_memory_protection((a + k as u64) as usize, k, 0x2000 | 0x400 | 0x4, GRAPHICS | ADDRESS_32BIT, true, false);
        assert!(eligible(Mode::Ro, a, 256), "the positive control: GPU read-only");
        assert!(!eligible(Mode::Ro, a + k as u64, 256), "write-combined, GPU-writable");
        assert!(!eligible(Mode::Ro, a + k as u64 - 16, 32), "across a read-only and a writable part");
        assert!(!eligible(Mode::Ro, a + 4 * k as u64, 16), "no record");
        assert!(eligible(Mode::All, a, 2 * k as u64), "all takes both");
        crate::memclass::title_memory_protection_freed(a as usize, 2 * k, true);
    }

    /// The tests that set the heap's range (a global) one at a time.
    static HEAP_TESTS: Mutex<()> = Mutex::new(());

    /// The new counters' positive controls: a declared shader write on the
    /// private heap is counted, one outside it is not; a range across the
    /// heap's edge touches it but is not in it (never placed, counted as
    /// such); with the switch off (this process) the kernel askings are not
    /// timed. Must fail if `touches_heap` reads as `in_heap` or `gpu_wrote`
    /// counts outside the heap.
    #[test]
    fn the_counters_see_the_heap_and_nothing_else() {
        let _one = HEAP_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (a, end) = (0x7d00_0000_0000usize, 0x7d00_0100_0000usize);
        let was = (RANGE[0].load(SeqCst), RANGE[1].load(SeqCst), PRIVATE.load(SeqCst));
        RANGE[0].store(a, SeqCst);
        RANGE[1].store(end, SeqCst);
        PRIVATE.store(true, SeqCst);
        let writes = || STATS[C::GpuWrites as usize].load(SeqCst);
        let before = writes();
        gpu_wrote(a as u64 + 0x1000, 256);
        assert_eq!(writes(), before + 1, "the positive control: a write declared in the heap");
        gpu_wrote(end as u64, 256);
        gpu_wrote(a as u64 - 0x100, 0x200);
        assert_eq!(writes(), before + 1, "outside the heap, or across its edge");
        assert!(touches_heap(a - 0x100, 0x200) && !in_heap(a - 0x100, 0x200), "across the start");
        assert!(touches_heap(end - 1, 2) && !in_heap(end - 1, 2), "across the end");
        assert!(!touches_heap(end, 16) && !touches_heap(a - 16, 16), "beside it");
        assert!(touches_heap(a, 0) && in_heap(a, 0));
        assert!(kernel_asking(a, 0x1000).is_none(), "off: one load, no clock");
        RANGE[0].store(was.0, SeqCst);
        RANGE[1].store(was.1, SeqCst);
        PRIVATE.store(was.2, SeqCst);
    }

    /// The title's one buffer over the heap spans parts of three classes
    /// (run 20261204-175027), so `ro` never places it whole; an ask inside
    /// its GPU read-only part is that part (the reachable site for `ro`),
    /// one inside a write-combined part or across two parts is not. Must
    /// fail if `part_of` ignores the class or the part's end.
    #[test]
    fn an_ask_inside_a_gpu_read_only_part_is_that_part() {
        let _one = HEAP_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let a = 0x7c00_0000_0000usize;
        let k = 64 << 10;
        let was = (RANGE[0].load(SeqCst), RANGE[1].load(SeqCst), PRIVATE.load(SeqCst));
        RANGE[0].store(a, SeqCst);
        RANGE[1].store(a + 8 * k, SeqCst);
        PRIVATE.store(true, SeqCst);
        {
            let mut parts = PARTS.write().unwrap();
            parts.insert(a, (a + 4 * k, 0x8404));
            parts.insert(a + 4 * k, (a + 8 * k, 0x2404));
        }
        let ro = |at: usize, len: usize| part_of_in(Mode::Ro, at as u64, len as u64);
        assert_eq!(ro(a + k, 256), Some((a as u64, 4 * k as u64)), "the positive control");
        assert_eq!(ro(a + 5 * k, 256), None, "write-combined: not for ro");
        assert_eq!(ro(a + 4 * k - 16, 32), None, "across two parts");
        assert_eq!(part_of_in(Mode::All, (a + 5 * k) as u64, 256), Some(((a + 4 * k) as u64, 4 * k as u64)));
        assert_eq!(part_of_in(Mode::Count, (a + k) as u64, 256), None, "count places nothing");
        assert_eq!(part_of(a as u64 + 16, 16), None, "off (this process): nothing");
        PRIVATE.store(false, SeqCst);
        assert_eq!(ro(a + k, 256), None, "the heap not private: nothing");
        {
            let mut parts = PARTS.write().unwrap();
            parts.remove(&a);
            parts.remove(&(a + 4 * k));
        }
        RANGE[0].store(was.0, SeqCst);
        RANGE[1].store(was.1, SeqCst);
        PRIVATE.store(was.2, SeqCst);
    }

    /// The lookups' counter on the rig (`VICTORY_HEAP_TWIN=ro`): every ask
    /// inside the placed part is counted, the first (which places it) and
    /// every later one answered from the cache; asks the twin cannot answer
    /// are counted by why. Run 20261204-230205 counted only asks that reached
    /// `place`, so its "asked to place 0" read as "nothing asked" while the
    /// part was placed once and read from then on. Must fail if only the
    /// asks that make the part are counted, or if `ro` does not reach the
    /// site.
    #[test]
    fn every_lookup_inside_a_placed_part_is_counted_not_only_the_first() {
        let _one = HEAP_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let ro = parse_mode(Some("ro"));
        assert!(asks_parts(ro), "the rig's mode reaches the lookups' site");
        assert!(!asks_parts(parse_mode(Some("count"))) && !asks_parts(parse_mode(None)), "count and off never do");
        let a = 0x7b00_0000_0000usize;
        let k = 64 << 10;
        let was = (RANGE[0].load(SeqCst), RANGE[1].load(SeqCst), PRIVATE.load(SeqCst));
        RANGE[0].store(a, SeqCst);
        RANGE[1].store(a + 8 * k, SeqCst);
        PRIVATE.store(true, SeqCst);
        {
            let mut parts = PARTS.write().unwrap();
            parts.insert(a, (a + 4 * k, 0x8404));
            parts.insert(a + 4 * k, (a + 8 * k, 0x2404));
        }
        let stat = |c: C| STATS[c as usize].load(SeqCst);
        let (served, class, edge) = (stat(C::Served), stat(C::MissClass), stat(C::MissEdge));
        let cache: RwLock<BTreeMap<u64, Option<u32>>> = RwLock::new(BTreeMap::new());
        let made = std::cell::Cell::new(0);
        let ask = |at: usize, len: usize| {
            part_cached_in(ro, &cache, at as u64, len as u64, |start, bytes| {
                assert_eq!((start, bytes), (a as u64, 4 * k as u64), "the whole part is placed");
                made.set(made.get() + 1);
                Some(7)
            })
        };
        assert_eq!(ask(a + 16, 256), Some(7), "the positive control: placed at the first ask");
        assert_eq!(ask(a + k, 1), Some(7));
        assert_eq!(ask(a + 3 * k, 4096), Some(7));
        assert_eq!(made.get(), 1, "made once");
        assert_eq!(stat(C::Served) - served, 3, "every ask is counted, not only the one that placed it");
        assert_eq!(ask(a + 5 * k, 256), None, "write-combined: not for ro");
        assert_eq!(stat(C::MissClass) - class, 1);
        assert_eq!(ask(a + 4 * k - 16, 32), None, "across two parts");
        assert_eq!(ask(a + 7 * k, 2 * k), None, "across the heap's end");
        assert_eq!(stat(C::MissEdge) - edge, 2);
        assert_eq!(stat(C::Served) - served, 3, "a miss is never counted as answered");
        assert_eq!(made.get(), 1);
        {
            let mut parts = PARTS.write().unwrap();
            parts.remove(&a);
            parts.remove(&(a + 4 * k));
        }
        RANGE[0].store(was.0, SeqCst);
        RANGE[1].store(was.1, SeqCst);
        PRIVATE.store(was.2, SeqCst);
    }

    #[test]
    fn written_runs_are_cut_to_the_placed_spans() {
        let (kept, out) = clip(&[(0, 100), (200, 300)], &[(50, 120), (90, 250)]);
        assert_eq!(kept, vec![(50, 100), (200, 250)]);
        assert_eq!(out, 50 + 50);
        let (kept, out) = clip(&[(0, 100)], &[]);
        assert!(kept.is_empty());
        assert_eq!(out, 100);
        let (kept, out) = clip(&[(10, 20)], &[(0, 1000)]);
        assert_eq!((kept, out), (vec![(10, 20)], 0));
    }

    #[test]
    fn runs_of_used_chunks() {
        let used = [false, true, true, true, false, true, false, false, true, true];
        let at = |c: usize| used[c];
        assert_eq!(pieces(used.len(), at, usize::MAX), vec![(1, 4), (5, 6), (8, 10)]);
        assert_eq!(pieces(used.len(), at, 2), vec![(1, 3), (3, 4), (5, 6), (8, 10)]);
        assert!(pieces(4, |_| false, 3).is_empty());
    }

    #[test]
    fn written_parts_become_joined_copies() {
        let page = crate::watch::PAGE;
        let part = page / 16;
        let runs = copy_runs(&[2, 3], &[0b1000_0000_0000_0011, 1], 0, usize::MAX);
        assert_eq!(runs, vec![(2 * page, 2 * page + 2 * part), (2 * page + 15 * part, 3 * page + part)]);
        let runs = copy_runs(&[2], &[u16::MAX], 2 * page + part / 2, 2 * page + part);
        assert_eq!(runs, vec![(2 * page + part / 2, 2 * page + part)]);
        assert!(copy_runs(&[2], &[0], 0, usize::MAX).is_empty());
    }

    /// A twin over fresh write-watched memory, its "card side" a plain
    /// buffer of ours.
    struct Rig {
        memory: usize,
        len: usize,
        card: Vec<u8>,
        twin: Twin,
    }

    impl Rig {
        fn new(chunks: usize) -> Rig {
            use windows_sys::Win32::System::Memory::{MEM_COMMIT as COMMIT, MEM_RESERVE as RES, PAGE_READWRITE, VirtualAlloc};
            const MEM_WRITE_WATCH: u32 = 0x20_0000;
            let len = chunks * CHUNK;
            // SAFETY: a fresh allocation, freed on drop.
            let memory = unsafe { VirtualAlloc(std::ptr::null(), len, RES | COMMIT | MEM_WRITE_WATCH, PAGE_READWRITE) } as usize;
            assert_ne!(memory, 0);
            let mut card = vec![0u8; len];
            let twin = Twin {
                start: memory,
                end: memory + len,
                mapped: card.as_mut_ptr() as usize,
                heap: None,
                used: (0..chunks).map(|_| AtomicBool::new(true)).collect(),
                after: Mutex::new(vec![0; chunks]),
                spans: Mutex::new(vec![(memory, memory + len)]),
            };
            let rig = Rig { memory, len, card, twin };
            // A first sync: what the journal holds of this address from an
            // allocation before (another test's) is behind it, so a later
            // sync copies only what is written from here on.
            assert!(sync_twin(&rig.twin, &mut |_| {}));
            rig
        }

        fn write(&self, offset: usize, value: u8) {
            // SAFETY: committed memory of ours.
            unsafe { ((self.memory + offset) as *mut u8).write_volatile(value) };
        }

        fn same(&self) -> bool {
            // SAFETY: committed memory of ours, `len` bytes.
            let title = unsafe { std::slice::from_raw_parts(self.memory as *const u8, self.len) };
            title == &self.card[..]
        }
    }

    impl Drop for Rig {
        fn drop(&mut self) {
            // SAFETY: our allocation.
            unsafe { VirtualFree(self.memory as *mut _, 0, MEM_RELEASE) };
        }
    }

    /// What the title wrote before a sync is on the card after it.
    #[test]
    fn a_sync_brings_up_what_was_written() {
        let rig = Rig::new(2);
        rig.write(5, 1);
        rig.write(CHUNK + 3 * 4096 + 9, 2);
        assert!(!rig.same(), "the control: the card does not have it yet");
        assert!(sync_twin(&rig.twin, &mut |_| {}));
        assert!(rig.same(), "a write before the sync is on the card");
        // Nothing written since: nothing copied, still the same.
        assert!(sync_twin(&rig.twin, &mut |_| {}));
        assert!(rig.same());
    }

    /// A sync copies only what placed buffers cover (the rest of a used
    /// chunk is read by no one: run 20261204-230205 synced the whole 2 MiB
    /// chunk the 27 MB part starts in, with the 1 MB part before it), and a
    /// later placement over bytes left out gets them at its first sync.
    /// Must fail if the sync copies outside the spans, or if a placement
    /// keeps its chunks' askings (the left-out write is then lost).
    #[test]
    fn a_sync_copies_only_placed_bytes_and_a_later_placement_gets_what_was_left_out() {
        let rig = Rig::new(1);
        let k = 64 << 10;
        *rig.twin.spans.lock().unwrap() = vec![(rig.memory, rig.memory + k)];
        rig.write(5, 1);
        rig.write(2 * k + 3, 2);
        assert!(sync_twin(&rig.twin, &mut |_| {}));
        assert_eq!(rig.card[5], 1, "inside the placed span: copied");
        assert_eq!(rig.card[2 * k + 3], 0, "outside every placed span: left out");
        rig.twin.cover(rig.memory + 2 * k, rig.memory + 3 * k, 0, 0);
        assert!(sync_twin(&rig.twin, &mut |_| {}));
        assert_eq!(rig.card[2 * k + 3], 2, "a write left out before the placement reached the card");
        assert!(rig.same());
    }

    /// The dirty sync's ordering: a title write made after the journal was
    /// asked and before (or while) the bytes are copied stays dirty, and the
    /// next sync brings it up. Fails if the sync notes an asking newer than
    /// the one whose answer it copied (the write is then taken as copied).
    #[test]
    fn a_write_between_asking_and_copy_stays_dirty() {
        let rig = Rig::new(1);
        rig.write(100, 7);
        let mut wrote = false;
        // Between the asking and the copy: a write to a page the asking
        // found, one to another 4 KiB part of it, and one to a 64 KiB page
        // it did not find at all.
        let memory = rig.memory;
        let page = crate::watch::PAGE;
        assert!(sync_twin(&rig.twin, &mut |_| {
            if !wrote {
                // SAFETY: committed memory of ours.
                unsafe {
                    ((memory + 100) as *mut u8).write_volatile(8);
                    ((memory + 9 * 4096 + 1) as *mut u8).write_volatile(9);
                    ((memory + 3 * page + 5 * 4096 + 2) as *mut u8).write_volatile(10);
                }
                wrote = true;
            }
        }));
        assert!(wrote);
        assert!(sync_twin(&rig.twin, &mut |_| {}));
        assert!(rig.same(), "a write made during a sync was lost to the card");
    }
}
