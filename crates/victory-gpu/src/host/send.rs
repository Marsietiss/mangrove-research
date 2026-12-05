//! What goes up to copies in the card's memory goes up as it was when its
//! submission was prepared (`VICTORY_SEND_OWN`, on by default; `0`: as
//! before).
//!
//! The sends were copies out of the copies' CPU sides, which the card makes
//! when it comes to the submission. By then later submissions are prepared
//! (two frames of them with `VICTORY_RELAY`), and their refreshes have
//! written the same CPU sides: the earlier submission's shaders then read a
//! later one's bytes. For what the title's CPU writes that is as on the
//! console (it does not write what the card still reads). But the title's
//! own buffer copies are commands in its lists, and those are done by us
//! when a submission is prepared: "a value to a buffer, a draw that reads
//! it" in one submission and the same with another value in the next is
//! ordinary, and both draws read the second value.
//!
//! So each submission's bytes are taken out of the CPU sides into memory of
//! the submission's own when they are taken from the dirty lists, and the
//! card copies them from there. Runs of a few words, which a refresh that
//! sends only what changed makes many of, go as pairs of offset and value,
//! stored by one dispatch per copy; the others as a copy each.

use super::*;
use crate::shadow::{Shadow, arch1_section};

pub(super) fn own() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SEND_OWN").is_none_or(|v| v != "0"))
}

/// Runs up to this many bytes go as pairs.
const SHORT: usize = 256;

/// Whether a run of `len` bytes at offset `at` of a copy goes as pairs.
fn short(at: usize, len: usize) -> bool {
    len <= SHORT && at % 4 == 0 && len % 4 == 0
}

/// Whether a run of `len` bytes at offset `at` of a copy in the card's memory
/// is no copy command of its own, but pairs of one dispatch.
pub(crate) fn goes_as_words(at: usize, len: usize) -> bool {
    own() && short(at, len)
}

/// Whether the title's bytes that go in under flights' writes
/// (`Shadow::merge_under_writes`) go in by whole words
/// (`VICTORY_UNDER_WORDS=0`: by the bytes that changed, as before).
///
/// By bytes nearly every run (a float's three low bytes) was a copy command
/// of its own, and a submission with more than 4,096 of them stood until the
/// flights had landed: 4 to 14 ms of a steady frame (session play-1125-0203:
/// "more changed runs than a submission sends up"), for some 20 KB. Whole
/// words are pairs of one dispatch, and are not counted.
///
/// A word is taken to be the title's or the shaders', not shared: where the
/// title changed a byte of a word of which a flight's shader writes another
/// byte, that byte is as it was before the flight. The landing rests on the
/// same ([`crate::shadow::exact_back`]).
pub(crate) fn words_under() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| own() && std::env::var_os("VICTORY_UNDER_WORDS").is_none_or(|v| v != "0"))
}

const SCATTER: &str = r#"
#define RS "RootConstants(num32BitConstants=2, b0), SRV(t0), UAV(u0)"
cbuffer Part : register(b0) { uint at; uint count; };
ByteAddressBuffer pairs : register(t0);
RWByteAddressBuffer card : register(u0);
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= count) return;
    uint2 p = pairs.Load2(at + id.x * 8u);
    card.Store(p.x, p.y);
}
"#;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}

fn pass(host: &Host) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let code = compile(SCATTER, windows::core::s!("main"), windows::core::s!("cs_5_1")).ok()?;
        // SAFETY: the code lives through the calls; the root signature is
        // inside it.
        unsafe {
            let root: ID3D12RootSignature = crate::pipeline::create_root_signature(&host.device, &code, "send").ok()?;
            let pso: ID3D12PipelineState = host
                .device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: code.as_ptr().cast(),
                        BytecodeLength: code.len(),
                    },
                    ..Default::default()
                })
                .ok()?;
            name(&pso, || "victory: changed words sent to the card".into());
            Some(Pass { root, pso })
        }
    })
    .as_ref()
}

/// Memory a submission's sends come from, mapped.
pub(super) struct Memory {
    buffer: ID3D12Resource,
    data: usize,
    size: u64,
}

// SAFETY: a D3D12 object (free-threaded) and its mapping, with one owner.
unsafe impl Send for Memory {}

/// What submissions that have run gave back.
static SPARE: Mutex<Vec<Memory>> = Mutex::new(Vec::new());

/// At most this much is kept (of the card's memory, with [`on_card`]).
fn kept() -> u64 {
    if on_card() { 256 << 20 } else { 768 << 20 }
}

/// (buffers, bytes) kept now.
pub(super) fn spare_held() -> [u64; 2] {
    let spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
    [spare.len() as u64, spare.iter().map(|m| m.size).sum()]
}

/// Whether the memory lies in the card's memory, written by the CPU through
/// the bus (`VICTORY_SEND_BAR=1`): the copies on the card's drawing queue, which
/// nothing overlaps, then cross no bus. In a captured frame they took 5.4 ms of
/// the card's 30 (342 copies), and take 0.4 this way; but filling it takes the
/// submitting thread 8-9 ms a frame instead of 3 (73-93 MB, run card-3 against
/// card-1), so it is a loss while the card waits for that thread: off by
/// default.
fn on_card() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SEND_BAR").is_some_and(|v| v == "1"))
}

/// Takes a pooled memory of at least `size` bytes (the smallest that fits):
/// the flight's from then on, in no pool. `None`: none fits. The one place a
/// submission's memory is handed out, so a memory a flight still holds (not
/// yet given back at its fence) can never be handed out again
/// (EPOCH-COUNT-1, SCOPE 4: no snapshot is refreshed while its flight is
/// active).
fn pooled(size: u64) -> Option<Memory> {
    let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
    let i = spare.iter().enumerate().filter(|(_, m)| m.size >= size).min_by_key(|(_, m)| m.size).map(|(i, _)| i)?;
    Some(spare.swap_remove(i))
}

fn memory(host: &Host, size: u64) -> Option<Memory> {
    if let Some(fit) = pooled(size) {
        return Some(fit);
    }
    // By doubles, so that the next of about this size finds it: what
    // submissions send differs from frame to frame.
    let size = size.max(8 << 20).next_power_of_two();
    let mapped = if on_card() { host.mapped_card_buffer(size, false) } else { None };
    let (buffer, data) = match mapped {
        Some(made) => made,
        None => {
            // Same shared-memory gate as list scratch: trim idle bytes first, count the new ones.
            host.ensure_shared_room(size, None);
            let made = host.upload_buffer(size)?;
            crate::shared::note(crate::shared::Site::Other, size);
            made
        }
    };
    name(&buffer, || "bytes a submission sends up".into());
    Some(Memory {
        buffer,
        data: data as usize,
        size,
    })
}

/// The submission has run.
pub(super) fn give_back(memory: Memory) {
    let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
    spare.push(memory);
    spare.sort_by_key(|m| std::cmp::Reverse(m.size));
    while spare.iter().map(|m| m.size).sum::<u64>() > kept() {
        spare.remove(0);
    }
}

/// Since the last frame-rate line: bytes copied, runs copied, words stored,
/// microseconds of taking them out of the CPU sides.
pub(super) static STATS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// One copy's sends: ranges copied (offset in the copy, in the memory,
/// bytes), ranges sent straight from the title's memory (offset in the
/// copy, bytes; `VICTORY_LOW_L0_DMA`), and its pairs (where in the memory,
/// how many).
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Copy {
    runs: Vec<(usize, u64, usize)>,
    l0_runs: Vec<(usize, usize)>,
    sections: Vec<SectionRun>,
    pairs: (u64, u32),
}

#[cfg_attr(test, derive(Debug, PartialEq))]
struct SectionRun {
    at: usize,
    source: arch1_section::Source,
    sample: Option<Vec<u8>>,
    bytes: usize,
    fallback: Option<u64>,
    mirror_skipped: u64,
}

impl Copy {
    fn section(&self, at: usize) -> Option<&SectionRun> {
        self.sections.binary_search_by_key(&at, |run| run.at).ok().map(|i| &self.sections[i])
    }

    fn reserve_fallbacks(&mut self, next: &mut u64) {
        for run in &mut self.sections {
            run.fallback = Some(*next);
            *next += (run.bytes as u64).next_multiple_of(16);
        }
    }
}

/// Where a submission's bytes are taken to.
pub(super) struct Own {
    memory: Memory,
    copies: Vec<Copy>,
    /// `VICTORY_LOW_L0_DMA`: a hold on [`crate::shadow::L0_IN_LAYOUT`] while
    /// direct runs laid out against a heap are not yet recorded. Released at
    /// the end of [`Own::record`], or on drop if it never is, so a let-go
    /// waits for the record before it samples the flights and the counter
    /// cannot leak.
    l0_in_layout: Option<L0InLayout>,
}

/// One submission's laid-out direct runs, counted in
/// [`crate::shadow::L0_IN_LAYOUT`] from BEFORE the first gate look of the
/// layout (a let-go that marks the heap gone after that point must wait for
/// this submission's record, not miss it between the gate and the count).
/// Idempotent: released once.
pub(super) struct L0InLayout {
    counted: std::sync::atomic::AtomicBool,
}

impl L0InLayout {
    fn new() -> L0InLayout {
        crate::shadow::L0_IN_LAYOUT.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        L0InLayout { counted: std::sync::atomic::AtomicBool::new(true) }
    }

    fn done(&self) {
        if self.counted.swap(false, std::sync::atomic::Ordering::AcqRel) {
            crate::shadow::L0_IN_LAYOUT.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        }
    }
}

impl Drop for L0InLayout {
    fn drop(&mut self) {
        self.done();
    }
}

/// One direct run the prompt list sends at once (`VICTORY_L0_PROMPT`): the
/// card buffer and offset it goes to, the heap and its offset it comes from,
/// its length, and (with [`crate::shadow::l0_prompt_canary`]) the title's
/// bytes at record.
pub(super) struct PromptRun {
    pub(super) dest: ID3D12Resource,
    pub(super) at: u64,
    pub(super) src: ID3D12Resource,
    pub(super) from: u64,
    pub(super) len: u64,
    pub(super) sample: Option<Vec<u8>>,
    section: bool,
    mirror_skipped: u64,
    /// The section handle a section run reads (0 for a private run): the read
    /// lease's physical identity.
    handle: usize,
}

/// The prompt list's allocator and list, the fence value its last send
/// signalled, and when (0: free, its send has run).
struct PromptSlot {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    value: u64,
    began: Option<std::time::Instant>,
}

/// The prompt lists' own objects (`VICTORY_L0_PROMPT`): one fence for every
/// slot, and the canary's event and readback buffer.
struct PromptGear {
    fence: ID3D12Fence,
    slots: Vec<PromptSlot>,
    value: u64,
    event: HANDLE,
    readback: Option<(ID3D12Resource, u64)>,
}

// SAFETY: D3D12 objects are free-threaded; the event is used under the lock.
unsafe impl Send for PromptGear {}

/// The prompt gear, one for the process (the host has one device).
static PROMPT: Mutex<Option<PromptGear>> = Mutex::new(None);
/// The newest fence value signalled on the prompt gear ([`crate::shadow::l0_dma_let_go`]).
static PROMPT_VALUE: AtomicU64 = const { AtomicU64::new(0) };

/// At most this many prompt lists in the air: a slot is reused only when its
/// fence value has completed, so a list is never reset under the card. No
/// free slot sends the runs the deferred way instead (counted).
const PROMPT_SLOTS: usize = 4;

/// The canary's readback buffer is at least this many bytes.
const CANARY_BYTES: u64 = 8 << 20;

/// The newest prompt fence value, for [`crate::shadow::l0_dma_let_go`].
pub(super) fn prompt_value() -> u64 {
    PROMPT_VALUE.load(Ordering::Acquire)
}

/// The prompt fence (a clone), taken under the lock and waited on without it.
pub(super) fn prompt_fence() -> Option<ID3D12Fence> {
    PROMPT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|g| g.fence.clone())
}

/// The prompt fence's completed value (`u64::MAX`: no prompt list ever ran).
pub(super) fn prompt_completed() -> u64 {
    let guard = PROMPT.lock().unwrap_or_else(|e| e.into_inner());
    match guard.as_ref() {
        // SAFETY: a plain query on our fence.
        Some(gear) => unsafe { gear.fence.GetCompletedValue() },
        None => u64::MAX,
    }
}

fn prompt_slot(device: &ID3D12Device) -> Option<PromptSlot> {
    // SAFETY: plain object creation.
    let made: windows::core::Result<PromptSlot> = unsafe {
        (|| {
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
            list.Close()?;
            Ok(PromptSlot { allocator, list, value: 0, began: None })
        })()
    };
    match made {
        Ok(slot) => Some(slot),
        Err(e) => {
            tracing::warn!(error = %e, "no list for the prompt L0 sends (VICTORY_L0_PROMPT)");
            None
        }
    }
}

impl PromptGear {
    /// A slot whose last list has run (or a new one): its allocator may be
    /// reset. A finished slot counts as executed, with the time from its
    /// submit to now (an upper bound on submit->fence). `None`: every slot is
    /// still in the air.
    fn free_slot(&mut self, device: &ID3D12Device) -> Option<usize> {
        // SAFETY: a plain query.
        let completed = unsafe { self.fence.GetCompletedValue() };
        for slot in &mut self.slots {
            if slot.value != 0 && completed >= slot.value {
                if let Some(began) = slot.began.take() {
                    crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::US]
                        .fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
                    crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::EXECUTED]
                        .fetch_add(1, Ordering::Relaxed);
                }
                slot.value = 0;
            }
        }
        if let Some(i) = self.slots.iter().position(|s| s.value == 0) {
            return Some(i);
        }
        if self.slots.len() >= PROMPT_SLOTS {
            return None;
        }
        let slot = prompt_slot(device)?;
        self.slots.push(slot);
        Some(self.slots.len() - 1)
    }
}

/// Records `runs` into a list of the gear's own and sends it at once on
/// `queue`, before the submission's lists, then signals `gear.value`. A
/// slot is never reset under a list the card may still run: only a value the
/// fence has completed frees it. `false`: the runs stayed in the deferred
/// list (counted by the caller).
fn prompt_send(
    device: &ID3D12Device,
    queue: &ID3D12CommandQueue,
    gear: &mut PromptGear,
    runs: &mut [PromptRun],
) -> bool {
    let Some(index) = gear.free_slot(device) else {
        return false;
    };
    gear.value += 1;
    let value = gear.value;
    // B1-LEASE: protect the title pages behind every section read in this list
    // read-only until its fence value (`value`). One lease per section handle
    // covering the span its runs read; a break fails the whole batch's canary
    // samples. Acquired before ExecuteCommandLists, so the lease covers the
    // record -> GPU-read interval; the judged samples are staged again from
    // the section's bytes once it is held (ARCH1-LEASE-LOOKUP B(iii): the
    // layout's mirror copy was taken before the lease, so a title store in
    // between diverged with no lease stall). Off: no lease, the old unjudged
    // canary.
    let samples = runs.iter().filter(|r| r.section && r.sample.is_some()).count() as u64;
    let mut lease_ids: Vec<u64> = Vec::new();
    if crate::shadow::arch1_lease::enabled() {
        // LEASE-SCOPE: the exact runs per section, not their hull.
        let mut spans: std::collections::BTreeMap<usize, Vec<(u64, u64)>> = std::collections::BTreeMap::new();
        for run in runs.iter().filter(|r| r.section) {
            spans.entry(run.handle).or_default().push((run.from, run.len));
        }
        for (handle, reads) in spans {
            let mut stage: Vec<(u64, u64, &mut Option<Vec<u8>>)> = runs
                .iter_mut()
                .filter(|r| r.section && r.handle == handle)
                .map(|r| (r.from, r.len, &mut r.sample))
                .collect();
            let id = if crate::shadow::dnm::on() {
                let count = stage.iter().filter(|s| s.2.is_some()).count() as u64;
                let id = crate::shadow::arch1_lease::acquire_runs(handle, &reads, Some(value), count, &mut []);
                if !crate::shadow::arch1_lease::active(id) {
                    crate::shadow::arch1_lease::abandon(id);
                    let _ = crate::shadow::arch1_lease::take_outcome(id);
                    for id in lease_ids {
                        crate::shadow::arch1_lease::abandon(id);
                        let _ = crate::shadow::arch1_lease::take_outcome(id);
                    }
                    return false;
                }
                crate::shadow::arch1_lease::stage_under(handle, &mut stage);
                id
            } else {
                crate::shadow::arch1_lease::acquire_runs(handle, &reads, Some(value), samples, &mut stage)
            };
            if id != 0 {
                lease_ids.push(id);
            }
        }
    }
    // SAFETY: a slot whose last list ran (or a fresh one) reset with its own
    // allocator; live buffers, the ranges inside them.
    let sent = unsafe {
        (|| -> windows::core::Result<()> {
            let slot = &mut gear.slots[index];
            slot.allocator.Reset()?;
            slot.list.Reset(&slot.allocator, None)?;
            for run in runs.iter() {
                slot.list.CopyBufferRegion(&run.dest, run.at, &run.src, run.from, run.len);
            }
            slot.list.Close()?;
            queue.ExecuteCommandLists(&[Some(slot.list.cast()?)]);
            Ok(())
        })()
    };
    // The slot is the fence's from here on whether or not the signal below
    // lands, so it is never reset under a list the card may still run.
    {
        let slot = &mut gear.slots[index];
        slot.value = value;
        slot.began = Some(std::time::Instant::now());
    }
    if let Err(e) = sent {
        tracing::warn!(error = %e, "the prompt L0 list could not be recorded or sent (VICTORY_L0_PROMPT); its runs go the deferred way too");
        // The prompt fence value will not be reached: let the leases go (the
        // deferred list leases its own reads), never leave pages read-only.
        for &id in &lease_ids {
            crate::shadow::arch1_lease::abandon(id);
        }
        return false;
    }
    let mut section_sent = false;
    for run in runs.iter().filter(|run| run.section) {
        arch1_section::issued(run.len);
        if run.mirror_skipped != 0 {
            crate::shadow::dnm::add(crate::shadow::dnm::stat::DIRECT, run.mirror_skipped);
        }
        section_sent = true;
    }
    // ExecuteCommandLists has already accepted the section reads. A failed
    // Signal must leave an unsatisfied retirement target, and must not
    // have the deferred list repeat those reads.
    if section_sent {
        PROMPT_VALUE.store(value, Ordering::Release);
    }
    // SAFETY: our queue and fence.
    if let Err(e) = unsafe { queue.Signal(&gear.fence, value) } {
        tracing::warn!(error = %e, "the prompt L0 list's fence could not be signalled (VICTORY_L0_PROMPT)");
        return section_sent;
    }
    PROMPT_VALUE.store(value, Ordering::Release);
    crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::LISTS].fetch_add(1, Ordering::Relaxed);
    crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::RUNS].fetch_add(runs.len() as u64, Ordering::Relaxed);
    crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::BYTES]
        .fetch_add(runs.iter().map(|r| r.len).sum(), Ordering::Relaxed);
    canary(device, queue, gear, index, runs, value, &lease_ids);
    true
}

/// The prompt canary (`VICTORY_L0_PROMPT_CANARY`): wait for the prompt
/// list, copy the destinations back, and count the runs whose bytes are not
/// the source's at record. Diagnostic: it stalls the submitting thread.
fn canary(device: &ID3D12Device, queue: &ID3D12CommandQueue, gear: &mut PromptGear, index: usize, runs: &[PromptRun], value: u64, lease_ids: &[u64]) {
    if !crate::shadow::l0_prompt_canary() {
        return;
    }
    let total: u64 = runs.iter().filter(|r| r.sample.is_some()).map(|r| r.len).sum();
    if total == 0 {
        return;
    }
    let event = gear.event;
    // SAFETY: our fence and event; the prompt list is on the queue.
    unsafe {
        if gear.fence.SetEventOnCompletion(value, event).is_err() || WaitForSingleObject(event, 10_000).0 != 0 {
            tracing::warn!("the prompt canary could not wait for the prompt list's fence (VICTORY_L0_PROMPT_CANARY)");
            return;
        }
    }
    // The fence value is reached: the GPU read is done. Let the leases go now
    // (restore the title pages) rather than wait for the per-frame reap. A lease
    // already broken during the wait keeps its broken outcome (abandon is a
    // no-op on a released lease).
    for &id in lease_ids {
        crate::shadow::arch1_lease::abandon(id);
    }
    // The handle is cloned so that the gear's slot below can be borrowed.
    let Some((back, size)) = canary_back(device, gear, total) else {
        return;
    };
    // The copy's card buffer is in COPY_DEST (the prompt list left it so, as
    // the deferred list expects); the readback needs COPY_SOURCE and back.
    let mut seen: Vec<*mut core::ffi::c_void> = Vec::new();
    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut placed: Vec<(usize, u64, u64)> = Vec::new();
    let mut at = 0u64;
    for (i, run) in runs.iter().enumerate() {
        let Some(sample) = run.sample.as_ref() else { continue };
        let n = sample.len() as u64;
        if n == 0 || at + n > size {
            continue;
        }
        let raw = run.dest.as_raw();
        if !seen.contains(&raw) {
            seen.push(raw);
            before.push(transition(&run.dest, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE));
            after.push(transition(&run.dest, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST));
        }
        placed.push((i, at, n));
        at += n;
    }
    if placed.is_empty() {
        return;
    }
    // SAFETY: the slot's last list (the prompt one) has run, so its
    // allocator may be reset; live buffers, ranges inside them.
    let read = unsafe {
        (|| -> windows::core::Result<()> {
            let slot = &mut gear.slots[index];
            slot.allocator.Reset()?;
            slot.list.Reset(&slot.allocator, None)?;
            if !before.is_empty() {
                slot.list.ResourceBarrier(&before);
            }
            for &(i, to, n) in &placed {
                slot.list.CopyBufferRegion(&back, to, &runs[i].dest, runs[i].at, n);
            }
            if !after.is_empty() {
                slot.list.ResourceBarrier(&after);
            }
            slot.list.Close()?;
            queue.ExecuteCommandLists(&[Some(slot.list.cast()?)]);
            Ok(())
        })()
    };
    if let Err(e) = read {
        tracing::warn!(error = %e, "the prompt canary could not read the destinations back");
        return;
    }
    gear.value += 1;
    let done = gear.value;
    // SAFETY: our queue and fence.
    unsafe {
        if queue.Signal(&gear.fence, done).is_err()
            || gear.fence.SetEventOnCompletion(done, event).is_err()
            || WaitForSingleObject(event, 10_000).0 != 0
        {
            tracing::warn!("the prompt canary could not wait for its readback");
            return;
        }
    }
    let mut data = std::ptr::null_mut();
    // SAFETY: the readback resource, mapped until unmapped below.
    unsafe {
        if back.Map(0, None, Some(&mut data)).is_err() {
            tracing::warn!("the prompt canary could not map its readback buffer");
            return;
        }
        let bytes = std::slice::from_raw_parts(data.cast::<u8>().cast_const(), size as usize);
        let mut compared = 0u64;
        let mut mismatched = 0u64;
        // B1-LEASE: a leased batch is JUDGED (the lease held over record->GPU
        // read); a broken lease FAILS every sample of the submission (never
        // judged clean). An unleased batch keeps the old unjudged canary.
        let leased = !lease_ids.is_empty();
        let mut broken = false;
        for &id in lease_ids {
            // The readback ran after the prompt list: the lease's target is
            // reached. Release it HERE (its bypass check included) if no fault
            // or reap has, so no sample is judged before that check.
            crate::shadow::arch1_lease::abandon(id);
            if crate::shadow::arch1_lease::take_outcome(id) == Some(true) {
                broken = true;
            }
        }
        if leased && broken {
            let failed = runs.iter().filter(|r| r.section && r.sample.is_some()).count() as u64;
            crate::shadow::arch1_lease::count_failed(failed);
            tracing::warn!(failed, "ARCH1 SECTION canary: a lease broke; every sample of this submission is FAILED, not judged");
        }
        for &(i, to, n) in &placed {
            let Some(sample) = runs[i].sample.as_ref() else { continue };
            let dest = &bytes[to as usize..to as usize + n as usize];
            if runs[i].section && leased {
                if broken {
                    continue; // FAILED, counted whole above
                }
                compared += 1;
                let agrees = crate::shadow::arch1_lease::compare_judged(sample, dest);
                if runs[i].mirror_skipped != 0 {
                    use crate::shadow::dnm::{add, stat};
                    add(stat::DIRECT_JUDGED, 1);
                    add(stat::DIRECT_MISMATCH, u64::from(!agrees));
                }
                if !agrees {
                    mismatched += 1;
                    if mismatched <= 4 {
                        tracing::warn!(at = runs[i].at, len = n, "ARCH1 SECTION judged canary divergence with no broken lease: a real bug");
                    }
                }
                continue;
            }
            compared += 1;
            let matches = if runs[i].section {
                arch1_section::compare(sample, dest)
            } else {
                crate::shadow::prompt_matches(sample, dest)
            };
            if !matches {
                mismatched += 1;
                if runs[i].section && mismatched <= 4 {
                    tracing::warn!(at = runs[i].at, len = n, "ARCH1 SECTION canary divergence: GPU destination differs from the staged CPU copy");
                }
                if mismatched <= 4 {
                    tracing::warn!(
                        at = runs[i].at,
                        len = n,
                        "prompt L0 canary: the destination is not the source's bytes at record (PB-18: the epoch was reused before the copy ran)"
                    );
                }
            }
        }
        back.Unmap(0, None);
        crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::CANARY_RUNS].fetch_add(compared, Ordering::Relaxed);
        crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::CANARY_MISMATCH].fetch_add(mismatched, Ordering::Relaxed);
    }
}

/// The canary's readback buffer, at least `total` bytes ([`CANARY_BYTES`]
/// when made). Kept between submits; grown when a submission's runs are
/// bigger.
fn canary_back(device: &ID3D12Device, gear: &mut PromptGear, total: u64) -> Option<(ID3D12Resource, u64)> {
    if let Some((back, had)) = &gear.readback
        && *had >= total
    {
        return Some((back.clone(), *had));
    }
    let size = total.max(CANARY_BYTES).next_multiple_of(4096);
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut back: Option<ID3D12Resource> = None;
    // SAFETY: plain creation of a readback buffer of the canary's own.
    unsafe {
        device
            .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut back)
            .ok()?;
    }
    let back = back?;
    gear.readback = Some((back, size));
    gear.readback.as_ref().map(|(b, s)| (b.clone(), *s))
}

/// Records and sends a submission's direct runs at once (`VICTORY_L0_PROMPT`).
/// `false`: they stay in the deferred list (the caller counts the fallback).
fn prompt_submit(host: &Host, runs: &mut [PromptRun]) -> bool {
    let mut guard = PROMPT.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        // SAFETY: plain object creation.
        let made = unsafe {
            (|| -> windows::core::Result<PromptGear> {
                let fence: ID3D12Fence = host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
                let event = CreateEventW(None, false, false, None)?;
                Ok(PromptGear { fence, slots: Vec::new(), value: 0, event, readback: None })
            })()
        };
        match made {
            Ok(gear) => *guard = Some(gear),
            Err(e) => {
                tracing::warn!(error = %e, "no fence for the prompt L0 lists (VICTORY_L0_PROMPT); their runs go the deferred way");
                return false;
            }
        }
    }
    let gear = guard.as_mut().expect("made above");
    prompt_send(&host.device, &host.queue, gear, runs)
}

/// Whether a submission's sends are copied out on several threads from
/// [`WIDE_FROM`] bytes on (`VICTORY_SEND_WIDE=1`, or `VICTORY_CPU_CARD=1`;
/// off by default: from 4 MiB, as every [`crate::shadow::copy_all`]).
///
/// Taking them out was 2.2-2.3 ms a frame of the submitting thread in the
/// heavy scenes, 45-48 MB in some 300 copies over 37 submissions (run
/// P3-AB1): about a megabyte and a half a submission, so nearly all of it
/// one copy after another on that thread.
///
/// Run CC1 (the umbrella's A/B): no change at all (2.30 ms either way), so
/// it is not under `VICTORY_CPU_CARD`; `TAKE_NS` says where the time goes.
fn send_wide() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_SEND_WIDE").is_ok_and(|v| v.trim() == "1"))
}

/// Since the last frame-rate line, nanoseconds of [`take`]: finding room
/// for the sends, storing the pairs, copying the runs.
pub(super) static TAKE_NS: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// With [`send_wide`]: the bytes from which the copies are spread.
const WIDE_FROM: usize = 256 << 10;

/// Runs whose pairs are one piece of work.
const RUNS_AT_A_TIME: usize = 4096;

/// One copy's part of what a submission sends up, in one pass over its
/// `ranges` (TaynanGT/Vice-Tay#286 a9b49046): the runs copied get their
/// places in the memory from `at` on and the pairs come behind them (`at`
/// is moved past both), and the pieces of work that store the pairs (their
/// ranges, where in the memory their pairs begin, as offsets).
fn laid_out<'a>(ranges: &'a [(usize, usize)], at: &mut u64) -> (Copy, Vec<(&'a [(usize, usize)], usize)>) {
    laid_out_with(ranges, at, |_, _| false)
}

/// [`laid_out`], with `l0(a, b)` saying whether the run `[a, b)` of the copy
/// goes straight from the title's memory to the card's side
/// (`Shadow::card_l0_dma_allows`). Such runs take no room in the memory and
/// are no pairs.
fn laid_out_with<'a>(
    ranges: &'a [(usize, usize)],
    at: &mut u64,
    mut l0: impl FnMut(usize, usize) -> bool,
) -> (Copy, Vec<(&'a [(usize, usize)], usize)>) {
    let mut runs = Vec::new();
    let mut l0_runs = Vec::new();
    // (80,000 runs of some words a frame: in pieces of work. Each with the
    // words of the pieces before it, until the pairs' place is known.)
    let mut pieces = Vec::new();
    let (mut words, mut before) = (0, 0);
    for piece in ranges.chunks(RUNS_AT_A_TIME) {
        for &(a, b) in piece {
            // Runs of whole words of the copy: only those are pairs. (A byte
            // beside them in a word may be the card's.)
            if short(a, b - a) {
                words += (b - a) / 4;
            } else if b - a >= crate::shadow::L0_RUN_MIN && l0(a, b) {
                l0_runs.push((a, b - a));
            } else {
                runs.push((a, *at, b - a));
                *at += ((b - a) as u64).next_multiple_of(16);
            }
        }
        if words > before {
            pieces.push((piece, before));
            before = words;
        }
    }
    let pairs = *at;
    for piece in &mut pieces {
        piece.1 = pairs as usize + piece.1 * 8;
    }
    *at += (words as u64 * 8).next_multiple_of(16);
    (Copy { runs, l0_runs, sections: Vec::new(), pairs: (pairs, words as u32) }, pieces)
}

/// The CPU sends of a copy's `runs` (offset in the copy, offset in the
/// submission's memory at `data`, bytes) as (source, destination, bytes):
/// out of the mirror (`moves`), or, DIRECT-NO-MIRROR-1, the pieces whose
/// mirror is stale straight out of title memory (`title_moves`). Off: every
/// run out of the mirror, as before.
fn split_moves(
    shadow: &Shadow,
    runs: &[(usize, u64, usize)],
    data: usize,
    moves: &mut Vec<(usize, usize, usize)>,
    title_moves: &mut Vec<(usize, usize, usize)>,
) {
    let from = shadow.card_data() as usize;
    if !shadow.dnm_any() {
        moves.extend(runs.iter().map(|&(a, to, n)| (from + a, data + to as usize, n)));
        return;
    }
    let title = shadow.title_start();
    for &(a, to, n) in runs {
        for (x, y, stale) in shadow.dnm_split(a, a + n) {
            let dst = data + to as usize + (x - a);
            if stale {
                // Poison's positive control: the mirror there holds the
                // pattern (poison mode only).
                crate::shadow::dnm::note_stale_sent(shadow.card_data(), x, y);
                title_moves.push((title + x, dst, y - x));
            } else {
                moves.push((from + x, dst, y - x));
            }
        }
    }
}

/// A declined direct run has its own upload reservation. Fill only once,
/// using title bytes for stale pieces and the normal mirror for the rest.
pub(crate) fn fill_direct_fallback(shadow: &Shadow, at: usize, len: usize, upload: usize) {
    for (from, to, stale) in shadow.dnm_split(at, at + len) {
        let dest = (upload + from - at) as *mut u8;
        if stale {
            crate::host::copy_mapped(dest, (shadow.title_start() + from) as *const u8, to - from, false);
        } else {
            // SAFETY: the source is inside the live mirror and its distinct
            // destination is inside this run's reserved upload span.
            unsafe { std::ptr::copy_nonoverlapping(shadow.card_data().add(from), dest, to - from) };
        }
    }
}

/// Tests: [`split_moves`].
#[cfg(test)]
pub(crate) fn split_moves_for_test(
    shadow: &Shadow,
    runs: &[(usize, u64, usize)],
    data: usize,
    moves: &mut Vec<(usize, usize, usize)>,
    title_moves: &mut Vec<(usize, usize, usize)>,
) {
    split_moves(shadow, runs, data, moves, title_moves);
}

/// DIRECT-NO-MIRROR-1 poison check (`VICTORY_DIRECT_NO_MIRROR=poison`): a
/// send out of the mirror that carries the poison pattern sent a stale
/// mirror byte. The source (the mirror, cached PC memory) is looked at, not
/// the upload memory it was copied to (write-combined: slow to read); the
/// bytes are the same. Off / on: nothing.
pub(crate) fn poison_check(src: usize, _dst: usize, len: usize) {
    use crate::shadow::dnm;
    if dnm::mode() != dnm::Mode::Poison {
        return;
    }
    // SAFETY: the mirror's run just copied from, `len` bytes (mapped while
    // its copy lives: the submission holds it).
    let sent = unsafe { std::slice::from_raw_parts(src as *const u8, len) };
    dnm::add(dnm::stat::POISON_LOOKED, len as u64);
    if dnm::carries_poison(src, sent) {
        dnm::add(dnm::stat::POISON_SENT, 1);
    }
}

/// Takes what `dirty` sends up out of the CPU sides.
/// Target bytes per parallel `memcpy` job when filling upload memory
/// (`VICTORY_SEND_OVERLAP`).
const MOVE_CHUNK_BYTES: usize = 256 << 10;

/// Splits large `(src, dst, len)` copies into slices of at most `chunk_bytes`
/// and groups small adjacent copies into ranges of roughly `chunk_bytes`.
/// After trustno1-coder/VIctory-NVIDIA#1403.
fn chunk_moves(raw: &[(usize, usize, usize)], chunk_bytes: usize) -> (Vec<(usize, usize, usize)>, Vec<std::ops::Range<usize>>) {
    let chunk_bytes = chunk_bytes.max(1);
    let mut flat = Vec::with_capacity(raw.len());
    let mut chunks = Vec::new();
    let mut start = 0usize;
    let mut acc = 0usize;
    for &(src, dst, len) in raw {
        let mut off = 0usize;
        while off < len {
            let take = (len - off).min(chunk_bytes);
            if acc > 0 && acc + take > chunk_bytes {
                chunks.push(start..flat.len());
                start = flat.len();
                acc = 0;
            }
            flat.push((src + off, dst + off, take));
            acc += take;
            off += take;
            if acc >= chunk_bytes {
                chunks.push(start..flat.len());
                start = flat.len();
                acc = 0;
            }
        }
    }
    if start < flat.len() {
        chunks.push(start..flat.len());
    }
    (flat, chunks)
}

/// Upload memory and copy/scatter layout prepared before the bytes are
/// stored. `own()`'s D3D12 buffer and offsets are final, so the lists that
/// copy from it can be recorded while other threads fill disjoint ranges
/// of the memory with [`Prepared::run_job`] (`VICTORY_SEND_OVERLAP`).
pub(super) struct Prepared<'a> {
    own: Own,
    work: Vec<(usize, &'a [(usize, usize)], usize)>,
    moves: Vec<(usize, usize, usize)>,
    move_chunks: Vec<std::ops::Range<usize>>,
    /// DIRECT-NO-MIRROR-1: runs whose mirror is stale, read straight from
    /// title memory (`copy_mapped`, as the refresh read it); empty when off.
    title_moves: Vec<(usize, usize, usize)>,
    title_chunks: Vec<std::ops::Range<usize>>,
    began: std::time::Instant,
}

impl Prepared<'_> {
    pub(super) fn own(&self) -> &Own {
        &self.own
    }

    /// Independent jobs: the pair stores, then the copy chunks.
    pub(super) fn job_count(&self) -> usize {
        self.work.len() + self.move_chunks.len() + self.title_chunks.len()
    }

    pub(super) fn elapsed_us(&self) -> u64 {
        self.began.elapsed().as_micros() as u64
    }

    /// One piece of pair stores into the memory.
    fn run_work(&self, index: usize) {
        let short = |&(a, b): &(usize, usize)| short(a, b - a);
        let (from, ranges, to) = self.work[index];
        let mut to = to as *mut [u32; 2];
        for &(a, b) in ranges.iter().filter(|r| short(r)) {
            for offset in (a..b).step_by(4) {
                // SAFETY: inside the copy's mapping (its CPU side, which
                // the thread that asked, and waits, alone writes in these
                // ranges) and inside the memory, which has room for every
                // pair, a piece of work's behind the last one's.
                unsafe {
                    let word = ((from + offset) as *const u32).read_unaligned();
                    to.write([offset as u32, word]);
                    to = to.add(1);
                }
            }
        }
    }

    /// Executes one independent scatter or memcpy chunk into the memory.
    pub(super) fn run_job(&self, index: usize) {
        if index < self.work.len() {
            return self.run_work(index);
        }
        let index = index - self.work.len();
        if index >= self.move_chunks.len() {
            // DIRECT-NO-MIRROR-1: title memory -> upload memory, one CPU copy.
            for &(src, dst, len) in &self.title_moves[self.title_chunks[index - self.move_chunks.len()].clone()] {
                crate::host::copy_mapped(dst as *mut u8, src as *const u8, len, false);
            }
            return;
        }
        let chunk = &self.move_chunks[index];
        for &(src, dst, len) in &self.moves[chunk.clone()] {
            // SAFETY: disjoint ranges of live CPU-side shadow memory and upload memory.
            unsafe { std::ptr::copy_nonoverlapping(src as *const u8, dst as *mut u8, len) };
            poison_check(src, dst, len);
        }
    }

    pub(super) fn finish(self, elapsed_us: u64) -> Own {
        STATS[3].fetch_add(elapsed_us, Ordering::Relaxed);
        self.own
    }
}

/// Computes the upload layout and gets the memory, without copying bytes
/// yet. `chunked`: the copies in 256 KiB jobs ([`Prepared::run_job`]), else
/// whole, for [`take`].
pub(super) fn prepare<'a>(
    host: &Host,
    dirty: &'a [(std::sync::Arc<Shadow>, crate::shadow::DirtyRanges)],
    chunked: bool,
) -> Option<Prepared<'a>> {
    let began = std::time::Instant::now();
    pass(host)?;
    // Runs of whole words of the copy: only those are pairs. (A byte beside
    // them in a word may be the card's.)
    let short = |&(a, b): &(usize, usize)| short(a, b - a);
    let one_pass = crate::perf::send_one_pass();
    let mut at = 0u64;
    let mut copies = Vec::with_capacity(dirty.len());
    // With [`crate::perf::send_one_pass`]: the pieces of work, their pairs'
    // places as offsets into the memory (made once its size is known).
    let mut laid: Vec<(usize, &[(usize, usize)], usize)> = Vec::new();
    let mut l0_total = 0u64;
    let strict_b1 = crate::shadow::dnm::on();
    // The hold is taken BEFORE this loop's first gate look: a let-go that
    // marks a heap gone after the look but before the count below waits here.
    let mut l0_in_layout: Option<L0InLayout> = None;
    for (shadow, ranges) in dirty {
        // DIRECT-NO-MIRROR-1: the pair words are read from the mirror by the
        // stores below: its stale parts are refreshed from title memory now
        // (and sent from it here). Off: nothing is stale.
        if shadow.dnm_any() {
            for &(a, b) in ranges.iter().filter(|r| short(r)) {
                shadow.dnm_fill(a, b, crate::shadow::dnm::Why::Pairs, false);
            }
        }
        let private = shadow.has_l0_dma();
        let section = arch1_section::candidate(shadow) && (!strict_b1 || crate::shadow::arch1_lease::enabled());
        if private || section {
            l0_in_layout.get_or_insert_with(L0InLayout::new);
        }
        // `VICTORY_LOW_L0_DMA`: this copy's large runs may go straight from
        // the title's memory to the card's side (`Shadow::card_l0_dma_allows`).
        let mut sections = Vec::new();
        let mut l0 = |a: usize, b: usize| {
            let mirror_skipped = shadow.dnm_stale_bytes(a, b) as u64;
            if private && mirror_skipped == 0 && shadow.card_l0_dma_allows(a, b) {
                return true;
            }
            if section && let Some(source) = arch1_section::admit(&host.device, shadow, a, b) {
                let sample = arch1_section::should_sample().then(|| {
                    if strict_b1 {
                        // The lease will stage this sample after protecting
                        // every view. The mirror can be stale by design.
                        return Vec::new();
                    }
                    // This is the same staging span the memcpy job would use.
                    // SAFETY: the live card copy contains the admitted range.
                    unsafe { std::slice::from_raw_parts(shadow.card_data().add(a), b - a) }.to_vec()
                });
                sections.push(SectionRun { at: a, source, sample, bytes: b - a, fallback: None, mirror_skipped });
                return true;
            }
            !private && mirror_skipped == 0 && shadow.card_l0_dma_allows(a, b)
        };
        if one_pass {
            let (mut copy, pieces) = laid_out_with(ranges, &mut at, l0);
            sections.sort_unstable_by_key(|run| run.at);
            copy.sections = sections;
            if strict_b1 {
                copy.reserve_fallbacks(&mut at);
            }
            l0_total += copy.l0_runs.iter().map(|r| r.1 as u64).sum::<u64>();
            let from = shadow.card_data() as usize;
            laid.extend(pieces.into_iter().map(|(ranges, to)| (from, ranges, to)));
            copies.push(copy);
            continue;
        }
        let mut runs = Vec::new();
        let mut l0_runs = Vec::new();
        let mut words = 0usize;
        for &(a, b) in ranges.iter() {
            let len = b - a;
            if short(&(a, b)) {
                words += len / 4;
            } else if len >= crate::shadow::L0_RUN_MIN && l0(a, b) {
                l0_runs.push((a, len));
            } else {
                runs.push((a, at, len));
                at += (len as u64).next_multiple_of(16);
            }
        }
        l0_total += l0_runs.iter().map(|r| r.1 as u64).sum::<u64>();
        sections.sort_unstable_by_key(|run| run.at);
        let mut copy = Copy { runs, l0_runs, sections, pairs: (at, words as u32) };
        at += (words as u64 * 8).next_multiple_of(16);
        if strict_b1 {
            copy.reserve_fallbacks(&mut at);
        }
        copies.push(copy);
    }
    if at == 0 && l0_total == 0 {
        return None;
    }
    if l0_total > 0 {
        crate::shadow::L0_DMA_STATS[0].fetch_add(l0_total, Ordering::Relaxed);
        crate::shadow::L0_DMA_STATS[1].fetch_add(
            copies.iter().map(|c| c.l0_runs.len() as u64).sum::<u64>(),
            Ordering::Relaxed,
        );
        // `VICTORY_PACE_COUNT`: the runs laid out here (the flight enters next).
        crate::throttle::count::l0_laid_out(copies.iter().map(|c| c.l0_runs.len() as u64).sum::<u64>());
    }
    let roomed = std::time::Instant::now();
    // (16 bytes when every run went straight: nothing to copy into it.)
    let memory = memory(host, at.max(16))?;
    TAKE_NS[0].fetch_add(roomed.elapsed().as_nanos() as u64, Ordering::Relaxed);
    let mut moves: Vec<(usize, usize, usize)> = Vec::with_capacity(copies.iter().map(|c| c.runs.len()).sum());
    let mut title_moves: Vec<(usize, usize, usize)> = Vec::new();
    let mut work: Vec<(usize, &'a [(usize, usize)], usize)> = Vec::new();
    if one_pass {
        work = laid.into_iter().map(|(from, ranges, to)| (from, ranges, memory.data + to)).collect();
    }
    for ((shadow, ranges), copy) in dirty.iter().zip(&copies) {
        let from = shadow.card_data() as usize;
        split_moves(shadow, &copy.runs, memory.data, &mut moves, &mut title_moves);
        if one_pass {
            continue;
        }
        // (80,000 runs of some words a frame: in pieces of work.)
        let mut to = memory.data + copy.pairs.0 as usize;
        for ranges in ranges.chunks(RUNS_AT_A_TIME) {
            let words: usize = ranges.iter().filter(|r| short(r)).map(|r| (r.1 - r.0) / 4).sum();
            if words > 0 {
                work.push((from, ranges, to));
                to += words * 8;
            }
        }
    }
    STATS[0].fetch_add(moves.iter().map(|m| m.2 as u64).sum(), Ordering::Relaxed);
    STATS[1].fetch_add(moves.len() as u64, Ordering::Relaxed);
    STATS[2].fetch_add(copies.iter().map(|c| u64::from(c.pairs.1)).sum(), Ordering::Relaxed);
    if !title_moves.is_empty() {
        use crate::shadow::dnm::{add, stat};
        add(stat::SENT_TITLE, title_moves.iter().map(|m| m.2 as u64).sum());
        add(stat::SENT_TITLE_RUNS, title_moves.len() as u64);
        STATS[0].fetch_add(title_moves.iter().map(|m| m.2 as u64).sum(), Ordering::Relaxed);
        STATS[1].fetch_add(title_moves.len() as u64, Ordering::Relaxed);
    }
    let (moves, move_chunks) = if chunked { chunk_moves(&moves, MOVE_CHUNK_BYTES) } else { (moves, Vec::new()) };
    let (title_moves, title_chunks) =
        if chunked { chunk_moves(&title_moves, MOVE_CHUNK_BYTES) } else { (title_moves, Vec::new()) };
    // Nothing went straight: no hold is kept (and it is released now).
    let l0_in_layout = l0_in_layout.filter(|_| l0_total > 0);
    Some(Prepared { own: Own { memory, copies, l0_in_layout }, work, moves, move_chunks, title_moves, title_chunks, began })
}

/// Takes what `dirty` sends up out of the CPU sides.
pub(super) fn take(host: &Host, dirty: &[(std::sync::Arc<Shadow>, crate::shadow::DirtyRanges)]) -> Option<Own> {
    let prepared = prepare(host, dirty, false)?;
    let paired = std::time::Instant::now();
    crate::land::each_under(prepared.work.len(), &|i| prepared.run_work(i));
    TAKE_NS[1].fetch_add(paired.elapsed().as_nanos() as u64, Ordering::Relaxed);
    let copying = std::time::Instant::now();
    let Prepared { own, moves, title_moves, began, .. } = prepared;
    if crate::shadow::dnm::mode() == crate::shadow::dnm::Mode::Poison {
        for &(src, dst, len) in &moves {
            poison_check(src, dst, len);
        }
    }
    if send_wide() {
        crate::shadow::copy_all_from(moves, WIDE_FROM);
    } else {
        crate::shadow::copy_all(moves);
    }
    // DIRECT-NO-MIRROR-1: title memory -> upload memory (empty when off).
    for (src, dst, len) in title_moves {
        crate::host::copy_mapped(dst as *mut u8, src as *const u8, len, false);
    }
    TAKE_NS[2].fetch_add(copying.elapsed().as_nanos() as u64, Ordering::Relaxed);
    STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    Some(own)
}

impl Own {
    /// Records the sends into `list`; the copies that `looked` says are in
    /// `COPY_DEST`, the others in the common state. Those with a "before" are
    /// left readable by compute shaders.
    ///
    /// # Safety
    /// An open list of ours, whose compute state is set anew behind this.
    pub(super) unsafe fn record(
        &self,
        host: &Host,
        list: &ID3D12GraphicsCommandList,
        dirty: &[(std::sync::Arc<Shadow>, crate::shadow::DirtyRanges)],
        looked: impl Fn(&Shadow) -> bool,
    ) {
        let read = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
        let write = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let dest = D3D12_RESOURCE_STATE_COPY_DEST;
        // UMA-POSITIVE-1 (`VICTORY_UMAPOS_REAP`): give back the leases whose
        // GPU read is done before this submission leases more, so the title's
        // next store finds those pages writable instead of faulting into the
        // lease. Here, outside the PROMPT lock (reached() may take it).
        if !self.copies.iter().all(|c| c.sections.is_empty()) && arch1_section::umapos_reap() {
            arch1_section::umapos_reaped(crate::shadow::arch1_lease::reap());
        }
        // `VICTORY_L0_PROMPT`: the direct runs go in a list of their own,
        // sent at once ahead of this one; this list must not copy them again.
        let (mut prompt, took) = self.prompt_runs(dirty);
        let took = if !prompt.is_empty() && prompt_submit(host, &mut prompt) {
            took
        } else {
            if !prompt.is_empty() {
                crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::FALLBACK]
                    .fetch_add(1, Ordering::Relaxed);
            }
            vec![false; self.copies.len()]
        };
        // The layout reserves upload space, but does not fill it unless
        // an established read lease is missing at record time. Take each
        // section's lease before the deferred list names the section pages.
        let mut allowed_sections = std::collections::BTreeSet::new();
        if crate::shadow::dnm::on() {
            let mut spans = std::collections::BTreeMap::<usize, Vec<(u64, u64)>>::new();
            for (copy, took) in self.copies.iter().zip(&took) {
                if *took {
                    continue;
                }
                for run in &copy.sections {
                    spans.entry(run.source.handle()).or_default().push((run.source.offset, run.bytes as u64));
                }
            }
            for (handle, reads) in spans {
                let id = crate::shadow::arch1_lease::acquire_runs(handle, &reads, None, 0, &mut []);
                if crate::shadow::arch1_lease::active(id) {
                    allowed_sections.insert(handle);
                } else {
                    crate::shadow::arch1_lease::abandon(id);
                }
            }
        }
        let (mut first, mut last) = (Vec::new(), Vec::new());
        // B1-LEASE: the section reads that stay in this deferred list, leased
        // until this submission's fence value (acquired after the loop).
        let mut deferred_sections: Vec<(usize, u64, u64)> = Vec::new();
        for (index, ((shadow, _), copy)) in dirty.iter().zip(&self.copies).enumerate() {
            for &(a, from, n) in &copy.runs {
                // SAFETY: the caller's; live buffers, ranges inside them.
                unsafe { list.CopyBufferRegion(&shadow.buffer, a as u64, &self.memory.buffer, from, n as u64) };
            }
            // `VICTORY_LOW_L0_DMA`: straight from the title's memory. The run
            // lies inside the opened span (`card_l0_dma_allows`), so its
            // source offset is `bias + a - off` (not `bias + a`: a per-run
            // heap does not start at the buffer's first byte).
            let direct = deferred_l0(&copy.l0_runs, took[index]);
            if !direct.is_empty() {
                let private = shadow.card_l0_dma();
                for &(a, n) in direct {
                    // SAFETY: live heap-placed buffer over the title memory's
                    // span; the run lies inside that span, whose first byte is
                    // at `bias` in the resource. The heap stays until this
                    // submission's flights finish (`l0_dma_let_go`).
                    if let Some(run) = copy.section(a) {
                        let source = run.source;
                        if let Some(fallback) = run.fallback
                            && !allowed_sections.contains(&source.handle())
                        {
                            fill_direct_fallback(shadow, a, n, self.memory.data + fallback as usize);
                            unsafe { list.CopyBufferRegion(&shadow.buffer, a as u64, &self.memory.buffer, fallback, n as u64) };
                            use crate::shadow::dnm::{add, stat};
                            add(stat::LEASE_FALLBACK, n as u64);
                            if run.mirror_skipped != 0 {
                                add(stat::SENT_TITLE, run.mirror_skipped);
                                add(stat::SENT_TITLE_RUNS, 1);
                            }
                            STATS[0].fetch_add(n as u64, Ordering::Relaxed);
                            STATS[1].fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                        unsafe { list.CopyBufferRegion(&shadow.buffer, a as u64, &source.buffer(), source.offset, n as u64) };
                        arch1_section::issued(n as u64);
                        if run.mirror_skipped != 0 {
                            crate::shadow::dnm::add(crate::shadow::dnm::stat::DIRECT, run.mirror_skipped);
                        }
                        if run.fallback.is_none() {
                            deferred_sections.push((source.handle(), source.offset, n as u64));
                        }
                    } else if let Some((l0, bias, off)) = &private {
                        let src = crate::shadow::l0_source_offset(*bias, *off, a);
                        unsafe { list.CopyBufferRegion(&shadow.buffer, a as u64, l0, src, n as u64) };
                    } else {
                        shadow.card_l0_again(&[(a, n)]);
                    }
                }
            }
            let copied_any = !copy.runs.is_empty() || !copy.l0_runs.is_empty();
            let mut state = (looked(shadow) || copied_any).then_some(dest);
            if copy.pairs.1 > 0 {
                if let Some(was) = state {
                    first.push(transition(&shadow.buffer, was, write));
                }
                state = Some(write);
            }
            let hashed = shadow.card_sides().is_some_and(|(_, before, _)| before.is_some());
            if let Some(was) = state
                && hashed
                && (copied_any || copy.pairs.1 > 0)
            {
                last.push(transition(&shadow.buffer, was, read));
            }
        }
        // SAFETY: the caller's; live objects.
        unsafe {
            if !first.is_empty() {
                list.ResourceBarrier(&first);
            }
            if let Some(pass) = pass(host)
                && self.copies.iter().any(|c| c.pairs.1 > 0)
            {
                list.SetComputeRootSignature(&pass.root);
                list.SetPipelineState(&pass.pso);
                list.SetComputeRootShaderResourceView(1, self.memory.buffer.GetGPUVirtualAddress());
                for ((shadow, _), copy) in dirty.iter().zip(&self.copies).filter(|(_, c)| c.pairs.1 > 0) {
                    list.SetComputeRootUnorderedAccessView(2, shadow.buffer.GetGPUVirtualAddress());
                    const MOST: u32 = 64 * D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION;
                    let (at, words) = copy.pairs;
                    let mut done = 0;
                    while done < words {
                        let n = (words - done).min(MOST);
                        let constants = [at as u32 + done * 8, n];
                        list.SetComputeRoot32BitConstants(0, 2, constants.as_ptr().cast(), 0);
                        list.Dispatch(n.div_ceil(64), 1, 1);
                        done += n;
                    }
                }
            }
            if !last.is_empty() {
                list.ResourceBarrier(&last);
            }
        }
        // B1-LEASE: lease the deferred section reads until this submission's
        // fence value. STARTED was taken before the layout (it includes this
        // submission), so FINISHED >= STARTED confirms its list ran. One lease
        // per section handle covering the span its deferred runs read.
        if crate::shadow::arch1_lease::enabled() && !deferred_sections.is_empty() {
            // LEASE-SCOPE: the exact runs per section, not their hull.
            let mut spans: std::collections::BTreeMap<usize, Vec<(u64, u64)>> = std::collections::BTreeMap::new();
            for (handle, off, n) in deferred_sections {
                spans.entry(handle).or_default().push((off, n));
            }
            for (handle, reads) in spans {
                crate::shadow::arch1_lease::acquire_runs(handle, &reads, None, 0, &mut []);
            }
        }
        // Every laid-out direct run is in this list now: a let-go may sample
        // the flights (they include this submission, whose STARTED was
        // taken before the layout).
        drop(prompt);
        if let Some(hold) = &self.l0_in_layout {
            hold.done();
        }
    }

    /// The direct runs the prompt list would send at once
    /// (`VICTORY_L0_PROMPT`), and per copy whether it took them. A copy
    /// whose heap is gone is not taken: its runs stay in the deferred list
    /// (counted there, never skipped).
    fn prompt_runs(
        &self,
        dirty: &[(std::sync::Arc<Shadow>, crate::shadow::DirtyRanges)],
    ) -> (Vec<PromptRun>, Vec<bool>) {
        let mut runs = Vec::new();
        let mut took = vec![false; self.copies.len()];
        if !crate::shadow::l0_prompt() {
            return (runs, took);
        }
        let canary = crate::shadow::l0_prompt_canary();
        for (index, ((shadow, _), copy)) in dirty.iter().zip(&self.copies).enumerate() {
            if copy.l0_runs.is_empty() {
                continue;
            }
            let private = shadow.card_l0_dma();
            if private.is_none() && copy.sections.is_empty() {
                continue;
            }
            let before = runs.len();
            for &(a, n) in &copy.l0_runs {
                let (src, from, sample, section, handle, mirror_skipped) = if let Some(run) = copy.section(a) {
                    (run.source.buffer(), run.source.offset, run.sample.clone(), true, run.source.handle(), run.mirror_skipped)
                } else if let Some((l0, bias, off)) = &private {
                    (l0.clone(), crate::shadow::l0_source_offset(*bias, *off, a),
                     canary.then(|| shadow.l0_prompt_sample(a, n)), false, 0, 0)
                } else {
                    // A partially recordable copy must use the deferred list.
                    runs.truncate(before);
                    break;
                };
                runs.push(PromptRun {
                    dest: shadow.buffer.clone(),
                    at: a as u64,
                    src,
                    from,
                    len: n as u64,
                    sample,
                    section,
                    mirror_skipped,
                    handle,
                });
            }
            took[index] = runs.len() != before;
        }
        (runs, took)
    }

    /// The memory, to be kept until the submission has run.
    pub(super) fn memory(self) -> Memory {
        self.memory
    }
}

/// The direct runs a deferred list still records: none for a copy the prompt
/// list took (`VICTORY_L0_PROMPT`). A copy in two lists is two reads of one
/// epoch, and the must-fail test's subject.
fn deferred_l0(runs: &[(usize, usize)], took: bool) -> &[(usize, usize)] {
    if took { &[] } else { runs }
}

#[cfg(test)]
mod tests {
    use super::{RUNS_AT_A_TIME, chunk_moves, laid_out, short};

    /// The places of a copy's runs and pairs as three passes over its ranges
    /// gave them: the runs, the pairs' place and number, the pieces of work
    /// (first range, ranges, where their pairs begin), and the end.
    #[allow(clippy::type_complexity)]
    fn in_three_passes(
        ranges: &[(usize, usize)],
        mut at: u64,
    ) -> (Vec<(usize, u64, usize)>, (u64, u32), Vec<(usize, usize, usize)>, u64) {
        let short = |&(a, b): &(usize, usize)| short(a, b - a);
        let mut runs = Vec::new();
        for &(a, b) in ranges.iter().filter(|r| !short(r)) {
            runs.push((a, at, b - a));
            at += ((b - a) as u64).next_multiple_of(16);
        }
        let words: usize = ranges.iter().filter(|r| short(r)).map(|r| (r.1 - r.0) / 4).sum();
        let pairs = (at, words as u32);
        let mut pieces = Vec::new();
        let mut to = at as usize;
        for (index, piece) in ranges.chunks(RUNS_AT_A_TIME).enumerate() {
            let words: usize = piece.iter().filter(|r| short(r)).map(|r| (r.1 - r.0) / 4).sum();
            if words > 0 {
                pieces.push((index * RUNS_AT_A_TIME, piece.len(), to));
                to += words * 8;
            }
        }
        (runs, pairs, pieces, at + (words as u64 * 8).next_multiple_of(16))
    }

    /// One pass lays a copy's runs and pairs out as the three did: copies of
    /// no range, of one piece of work and of several, with pieces that hold
    /// no pair, and one behind the other in the memory.
    #[test]
    fn one_pass_lays_out_what_three_did() {
        let mut seed = 2026u32;
        let mut random = move |n: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (seed >> 16) % n
        };
        let mut at = 0u64;
        let (mut pairs_seen, mut runs_seen, mut several) = (0, 0, 0);
        for count in [0, 1, 7, RUNS_AT_A_TIME - 1, RUNS_AT_A_TIME, RUNS_AT_A_TIME + 1, 3 * RUNS_AT_A_TIME + 5] {
            for long_piece in [false, true] {
                let mut next = 0usize;
                let ranges: Vec<(usize, usize)> = (0..count)
                    .map(|i| {
                        // A piece of work of long runs only, in one of the two.
                        let long = long_piece && i / RUNS_AT_A_TIME == 1;
                        let len = match random(8) {
                            _ if long => 260 + random(900) as usize,
                            0 => 257 + random(4000) as usize,
                            1 => 1 + random(255) as usize,
                            _ => 4 * (1 + random(64) as usize),
                        };
                        let from = next + random(3) as usize * if random(4) == 0 { 1 } else { 4 };
                        next = from + len;
                        (from, next)
                    })
                    .collect();
                let (runs, pairs, pieces, end) = in_three_passes(&ranges, at);
                let (copy, work) = laid_out(&ranges, &mut at);
                assert_eq!(copy, super::Copy { runs: runs.clone(), l0_runs: Vec::new(), sections: Vec::new(), pairs });
                assert_eq!(copy.runs, runs);
                assert_eq!(copy.pairs, pairs);
                let work: Vec<(usize, usize, usize)> = work
                    .iter()
                    .map(|&(piece, to)| {
                        // SAFETY: `piece` is a sub-slice of `ranges`.
                        let first = unsafe { piece.as_ptr().offset_from(ranges.as_ptr()) } as usize;
                        (first, piece.len(), to)
                    })
                    .collect();
                assert_eq!(work, pieces);
                assert_eq!(at, end);
                pairs_seen += pairs.1;
                runs_seen += runs.len();
                several += usize::from(pieces.len() > 1);
            }
        }
        assert!(pairs_seen > 0 && runs_seen > 0 && several > 0);
    }
    /// `VICTORY_LOW_L0_DMA`: a run the gate allows takes no room in the
    /// submission's memory and is no pair; a run it refuses goes up as
    /// before. MUST FAIL on a build that sends a refused run straight.
    #[test]
    fn l0_runs_take_no_upload_room_and_refused_runs_do_not() {
        let ranges = [(0usize, 4096usize), (4096, 4396), (8192, 8792), (9000, 10000)];
        let mut at = 0u64;
        let (copy, _) = super::laid_out_with(&ranges, &mut at, |a: usize, b: usize| b - a >= 512);
        // 0..4096 and 8192..8792 and 9000..10000 are long (the predicate says
        // yes: the gate is the caller's); 4096..4396 (300 bytes) is neither
        // short (pairs) nor long enough for the direct send.
        assert_eq!(copy.l0_runs, vec![(0, 4096), (8192, 600), (9000, 1000)]);
        assert_eq!(copy.runs, vec![(4096, 0, 300)]);
        assert_eq!(copy.pairs.1, 0);
        assert_eq!(at, 304);
        // Refused: every run goes through the memory, as before.
        let mut at = 0u64;
        let (copy, _) = super::laid_out_with(&ranges, &mut at, |_, _| false);
        assert!(copy.l0_runs.is_empty());
        assert_eq!(copy.runs.len(), 4);
        assert_eq!(copy.runs[0], (0, 0, 4096));
        // Short runs stay pairs whatever the gate says.
        let mut at = 0u64;
        let (copy, _) = super::laid_out_with(&[(0usize, 64usize)], &mut at, |_, _| true);
        assert!(copy.l0_runs.is_empty());
        assert_eq!(copy.pairs.1, 16);
    }

    /// Chunked copies cover exactly the bytes of the whole ones, each chunk
    /// group within the limit unless one copy piece alone is.
    #[test]
    fn chunk_moves_copy_what_whole_copies_did() {
        let raw = vec![(1000, 2000, 600), (3000, 4000, 100), (5000, 6000, 120), (7000, 8000, 90)];
        let (flat, chunks) = chunk_moves(&raw, 256);
        assert_eq!(chunks, vec![0..1, 1..2, 2..4, 4..6]);
        let src: Vec<u8> = (0..10_000u32).map(|i| (i * 7 + 3) as u8).collect();
        let (mut whole, mut parts) = (vec![0u8; 10_000], vec![0u8; 10_000]);
        for &(a, b, n) in &raw {
            whole[b..b + n].copy_from_slice(&src[a..a + n]);
        }
        for chunk in &chunks {
            for &(a, b, n) in &flat[chunk.clone()] {
                parts[b..b + n].copy_from_slice(&src[a..a + n]);
            }
        }
        assert_eq!(whole, parts);
        assert_eq!(chunk_moves(&[], 256).1.len(), 0);
        assert_eq!(chunk_moves(&[(0, 0, 0)], 256).1.len(), 0);
    }

    /// The snapshot discipline (EPOCH-COUNT-1, SCOPE 4; MUST FAIL if a
    /// snapshot is refreshed while its flight is active): a submission's
    /// send memory is taken from the pool when the submission is prepared,
    /// is in no pool while the flight holds it, and comes back only at its
    /// fence (`card_done` -> [`super::give_back`]). So a held snapshot can
    /// never be handed to another prepare: it cannot be refreshed under a
    /// live flight. In tree the bytes are copied at prepare (by `take`,
    /// before the record) and there is no recheck-before-submit to drop: the
    /// pool's lifetime is the whole discipline.
    #[test]
    fn a_flights_snapshot_is_in_no_pool_until_its_fence() {
        use windows::Win32::Graphics::Direct3D12::{D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_STATE_GENERIC_READ};
        let Some(device) = crate::inplace::tests::warp() else { return };
        let rig = crate::inplace::Rig::new(&device).expect("a rig of the test's own");
        let buffer = rig
            .committed(D3D12_HEAP_TYPE_UPLOAD, 4096, D3D12_RESOURCE_STATE_GENERIC_READ)
            .expect("an upload buffer");
        let mut data = std::ptr::null_mut();
        // SAFETY: mapped and not read here; the buffer lives through the test.
        unsafe { buffer.Map(0, None, Some(&mut data)).expect("map") };
        let memory = super::Memory { buffer, data: data as usize, size: 4096 };
        let held = super::spare_held();
        // Prepare: the flight holds it. It is in no pool (the count did not
        // move; a held snapshot is nowhere a prepare can find it).
        assert_eq!(super::spare_held(), held, "before its fence the snapshot is in no pool");
        // The flight's fence: card_done gives it back.
        super::give_back(memory);
        let pooled = super::spare_held();
        assert!(pooled[0] > held[0] || pooled[1] >= held[1] + 4096, "the fence's give_back returns it");
        // A later prepare takes it, through the one place memory is handed out.
        let taken = super::pooled(4096).expect("the snapshot is in the pool at its fence");
        let flying = super::spare_held();
        assert!(
            flying[0] < pooled[0],
            "MUST FAIL if a held snapshot stays in the pool: a refresh could hand it out under a live flight"
        );
        let absent = {
            let spare = super::SPARE.lock().unwrap_or_else(|e| e.into_inner());
            !spare.iter().any(|m| m.size == 4096)
        };
        assert!(absent, "MUST FAIL if the snapshot could be refreshed while its flight is active");
        super::give_back(taken);
        assert!(super::spare_held()[0] > flying[0], "its next fence returns it");
    }

    /// `VICTORY_L0_PROMPT`: a copy the prompt list took keeps no run in the
    /// deferred list (one copy of one epoch); off or not taken, every direct
    /// run stays there, as before. MUST FAIL if a prompted copy's runs are
    /// recorded again.
    #[test]
    fn a_prompted_copy_keeps_no_run_in_the_deferred_list() {
        let runs = [(0usize, 4096usize), (8192, 600)];
        assert_eq!(super::deferred_l0(&runs, false), runs.as_slice(), "off: the deferred list records every direct run");
        assert!(super::deferred_l0(&runs, true).is_empty(), "MUST FAIL if a prompted copy is copied twice");
        assert!(super::deferred_l0(&[], true).is_empty());
        assert!(super::deferred_l0(&[], false).is_empty());
    }

    /// The prompt list's own path on a WARP device: it is sent at once and
    /// its fence retires; the slot it used is free only after that. MUST FAIL
    /// if the fence is never signalled or a slot is handed out under a list
    /// still on the card.
    #[test]
    fn the_prompt_list_sends_at_once_and_its_fence_retires() {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::Graphics::Direct3D12::{
            D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12_FENCE_FLAG_NONE, D3D12_HEAP_TYPE_DEFAULT,
            D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE, ID3D12Fence,
        };
        use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
        let Some(device) = crate::inplace::tests::warp() else { return };
        let rig = crate::inplace::Rig::new(&device).expect("a rig");
        let src = rig.committed(D3D12_HEAP_TYPE_DEFAULT, 4096, D3D12_RESOURCE_STATE_COPY_SOURCE).expect("a source");
        let dest = rig.committed(D3D12_HEAP_TYPE_DEFAULT, 4096, D3D12_RESOURCE_STATE_COPY_DEST).expect("a destination");
        // SAFETY: a queue, a fence and an event of the test's own.
        let (queue, fence, event) = unsafe {
            (
                device
                    .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                    .expect("a queue"),
                device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE).expect("a fence"),
                CreateEventW(None, false, false, None).expect("an event"),
            )
        };
        let mut gear = super::PromptGear { fence: fence.clone(), slots: Vec::new(), value: 0, event, readback: None };
        let mut runs = [super::PromptRun { dest: dest.clone(), at: 0, src: src.clone(), from: 0, len: 4096, sample: None, section: false, mirror_skipped: 0, handle: 0 }];
        let counted = crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::LISTS]
            .load(std::sync::atomic::Ordering::Relaxed);
        let before = gear.value;
        assert!(super::prompt_send(&device, &queue, &mut gear, &mut runs), "the prompt list is sent");
        let value = gear.value;
        assert!(value > before, "the fence value counts the list");
        assert!(
            crate::shadow::L0_PROMPT_STATS[crate::shadow::prompt_stat::LISTS]
                .load(std::sync::atomic::Ordering::Relaxed)
                > counted,
            "the list is counted"
        );
        assert_eq!(gear.slots[0].value, value, "the slot is the fence's until it retires");
        // SAFETY: our fence and event.
        unsafe {
            fence.SetEventOnCompletion(value, event).expect("the event");
            assert_eq!(WaitForSingleObject(event, 10_000).0, 0, "MUST FAIL if the prompt fence never retires");
            assert!(fence.GetCompletedValue() >= value);
            let _ = CloseHandle(event);
        }
        assert!(gear.free_slot(&device).is_some(), "the slot is free once its fence retired");
        assert_eq!(gear.slots[0].value, 0, "MUST FAIL if a list still on the card keeps its allocator for a reset");
    }
}
