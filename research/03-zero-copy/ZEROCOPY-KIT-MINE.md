# ZEROCOPY-KIT-MINE: what the console contract lets the zero-copy layer skip (2026-12-01)

What was done: read-only research. No code edit, no build, no cargo, no game, no card test, no post, no push. One file written: this one. It stays in W (private): everything below that comes from the kit is my own paraphrase, and none of it may go into code comments, commits or public posts.

Sources and keys
- **K/** = the kit documentation, GDKX 10.0.26100.9661: `[kit-docs-root]/`. I read HOWTO.md and used the kit graph first. Its `query` matches page titles only, so it gave little for body-text questions. After that I found pages by file name and full-text search and read each cited paragraph. The line numbers given are for this kit version.
- **H/** = kit headers `[kit-dir]` (`[kit-ref:f5d79124]`, `xmem.h`). **KS/** = kit sample source `[kit-dir]`. Only file, line and symbol names are cited. No declaration is pasted.
- **Z/** = `W\build-zerocopy\crates\victory-gpu\src\` and **HLE/** = `W\build-zerocopy\crates\victory-hle\src\modules\`, both on branch `max/zerocopy-z1` at bfed02242 with a clean tree. I went to the code graph (`W\docs\graph\src-current\graphify-out\graph.json`) first for callers: `map_alias` is called only by `map_aliases`; `title_memory_view` is called by the xmem `map`/`show` paths and by tests; `write64` calls `defer_write` and `value_written`; `signal2_x` calls `signal`. I checked every line number against the worktree.
- **C2** = count run 2, `W\rel045-dev2-check\Mangrove-0.4.5-dev.2-proof\bvh-runs\20261130-225710-mangrove-series-s-play\victory.log`. Sync shapes come from `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\20261130-041623-max-batch5-series-s-play\victory.log` (a diagnostics build).
- Earlier kit work that this file builds on and does not redo: MAX-GDKX-TRACKING-1, MAX-THROTTLE-1, MAX-UNIFIEDBACK-1, MAX-ALIASFAULT-1, plus the kit sections of ZEROCOPY-Z1-STORES (R3), ZEROCOPY-UPLOAD and ZEROCOPY-PRIVATE and their refutes.
- Exa: not used. Every question here was answered by the kit or by our own code and logs.
- Labels: **KIT** = the kit says it (page named). **DESIGN** = my proposal built on a kit statement. **GUESS** = my estimate. **MEASURED** = our code, log or test (source named).
- Cost terms from the brief: **(a)** asking the write watch and guards what the title's CPU wrote; **(b)** the copy up (9-23 ms a frame, about half of it (a)); **(c)** finding what the card wrote and copying it back on the CPU (20-35 ms a frame).

---

## Ranked list (expected gain over effort)

1. **[KIT+DESIGN]** Page-mapping copy destinations are in the GPU's page tables only, never the CPU's. The "shown twice" bar (R3-10a) that leaves Z1 with nothing to lease in C2 can therefore be narrowed. Unlocks the in-scope view share of (c), GUESS 8-13 ms before Z1's own gates. Effort: one origin bit plus a count.
2. **[KIT+DESIGN]** A title may reuse per-frame memory without a fence only on the frame events (origin/flip/PresentX). With those events made faithful (`VICTORY_FRAME_THROTTLE`), the GPU reading at execution time cannot be observed. That makes option E safe and drops R3-1's snapshot. Saves the second CPU copy of (b) (1.9-3.9 ms median) plus the snapshot work. It costs the gate's frame time.
3. **[KIT+DESIGN]** The title must fence GPU work before it frees, decommits or remaps memory. So the settle at unmap (Z1 R4/R3-4) and the bounded wait in the free hook (PRIVATE P2) become a check plus a STOP counter. Few ms, but it clears objection O4 and the PRIVATE refute's P0-1. Small effort.
4. **[KIT+DESIGN]** Bottom-of-pipe labels and SignalX/Signal2X without an L2 write-back promise nothing about data. No landing is owed before them, and landings can be merged up to the next sync the title can observe. Our hooks currently throw the flags away. Gain unknown, from 0 up to part of (c). Effort: one count first.
5. **[KIT+DESIGN]** CPU reads of write-combined memory are uncached and discouraged, and read-back belongs in coherent or GPU-uncached memory. A fault-in (lazy) landing for the WC class is the contract-safe form of the dead [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) lead. Up to the WC share of (c) (27 of 63 MB in the 11-29 split). Effort: high, and it overlaps item 1.
6. **[KIT+DESIGN]** CopyMemoryToMemoryX, fills and page-mapping copies run on the GPU timeline on the console. Running ours on the card, in queue order, removes the W2 early-write hazard class (E-2 registry, R3-1c forced runs). Small in bytes (0.1-0.5 MB a frame). Small-medium effort.
7. **[KIT]** The GPU cannot write GPU-read-only memory: such a write faults and does not land, so it never needs a copy-back. This is built already (memclass `GPU_RO`, measured 0 MB a frame). Two gaps should be closed as insurance: the title's VirtualProtect with GPU bits and the XMemAlloc memory types.
8. **[KIT]** Cached-garlic rules: the title must flush CPU caches after it writes and before it reads, and one writer per 64-byte line at a time. Its flush routine names its CPU write and read set for the 3,977 MB pool. This helps (a) for textures only; C2 has 0 GPU-written cached-garlic pieces in scope.
9. **[KIT+GUESS]** The GPU is entitled to CPU writes only after a top-of-pipe cache invalidate. If the title invalidates less often than it submits, asking could follow its invalidates. This is risky because the console GPU often sees newer data anyway. Count first.
10. **[KIT, negative]** Ranged GPU syncs (GL2_RANGE in SyncTop/BottomOfPipeX, Signal2X params) and PrefetchMemoryX could name write and read sets. This title issues only whole-memory syncs (5 shapes logged), so nothing is gained. For (a) itself the kit has no cheaper channel than the write watch: the console's own capture tool uses the write watch too.

---

## 1. Page-mapping destinations are GPU-only: Z1 may lease blocks "shown twice" through them

**What the kit says (KIT)**
- CopyPageMappingsX copies 64 KiB page mappings into [REDACTED: kit text] leaves the CPU page tables unchanged. It idles the GPU pipeline before the update and flushes the GPU TLB after it. The usage pattern is a source page pool (an XMEM_GRAPHICS|XMEM_MAPPABLE reservation filled with XMemMapPhysicalPages) plus a reservation per resource that receives the copied mappings. The title must keep the pool pages mapped while the copies are in use.
  - [kit-ref:bce6fe3c], Remarks (L73, L75-89); symbol `ID3D12CommandQueue::CopyPageMappingsX`.
  - The batch form maps into the GPU virtual address space: [kit-ref:6bc794da] L15, `CopyPageMappingsBatchX`.
- The flag NO_HAZARD tells the system to skip the GPU idle before the update. That flag is the title's promise that no in-flight work depends on the old mapping: [kit-ref:ed9943fb], `D3D12XBOX_PAGE_MAPPING_FLAG_NO_HAZARD` ([kit-ref:f5d79124] L15244).
- All mappings of one physical page must use the same caching attributes; cached is implied when none is given: [kit-ref:e9704767] L60.
- The overview lists GPU page mappings reached through tiled-resource and page-mapping APIs as a separate feature: [kit-ref:2ab7229e] L26.

**What it means here**
- MEASURED (code): our `copy_page_mappings` (Z/queue.rs:1312-1370, slot 29 at :1400) maps each destination as a CPU-visible view (HLE/xmem.rs:1771 `map_alias`, which registers it through `title_memory_view` at HLE/xmem.rs:2135 and :2287 and Z/inplace.rs:537). `pages_twice` (Z/inplace.rs:541-546) counts these views exactly like a second title mapping. Nothing records where a view came from.
- MEASURED (C2:19470): 4,329 of 4,329 in-scope view blocks lie on a section page shown at more than one title address. In the same line, "blocks landed through two copies in one plan" is 0.0 and hand-back pressure is 0.0. Every in-scope piece is in the write-combined class.
- KIT+DESIGN inference: the in-scope pool is the WC mappable reservation (0x2404/0x23). The identical-caching rule forbids mapping those pages into the cached CPU-only reservation (0x4/0x21). The census shows no second WC mappable reservation. That leaves the title's own page-mapping copies (into its tiled heap, the 16 GB 0x801 reservation, which has no CPU access) as the source of the second address. MAX-ALIASFAULT-1 §3 reached the same view for guard faults.
- So on the console the title's CPU can never read or write the second address, and only the GPU sees it.

**What it lets us skip (DESIGN)**
- **Z1 (c):** R3-10a says "a block shown at two title addresses is never the card's". As written, it leases nothing in C2 (PRIVATE §0 flag; UPLOAD refute P0-2). Narrow it to: a section block is leasable when every title address but one is a page-mapping destination, and no buffer copy over a destination address declares writes to the block. Texture copies over destinations stay readers: they read title memory after the fence, which is what in-place landing provides. The lease key stays (section, offset >> 16), as R3-10a already wants.
- **Gain (GUESS):** about 46 % of CPU merges go through views (PRIVATE §0: 504 of 927 merges are not view memory). The S copy-back median is 23.8 ms (UPLOAD 1b), so the view share is about 8-13 ms of (c). This is the scope Z1 targets; what Z1 really saves depends on its own gates ({BAR}, line shapes, budget).
- **Guards (a), already designed:** MAX-ALIASFAULT-1 D2 `gpu_only_views` (not built) guards destination views by notes only, with no VirtualProtect. The same origin bit serves both. In C2 the guards' lock costs are small (C2:5592), so the (a) part is now worth little.
- **Lazy landing scope (item 5):** with one CPU-reachable address, a fault-in landing has only one view to arm.

**Verify with an original test before relying on it**
1. Count (no behaviour change): for each in-scope block, how many of its title addresses came from `map_alias` and how many from XMemMapPhysicalPages, and through which address each declaring copy reaches it. Pass: every second address comes from `map_alias`, and declaring copies use one address per block.
2. Probe: map destination views read-only (not RW) for one run, in a probe build only, and count title faults on them. Pass: 0 faults across two scenes, driving included. Our own writers (DirectStorage emulation, `writing()`) must not use destination addresses, or must go through the pool view.
3. WARP host test: a block leased through its pool address, with a texture copy over the destination that is refreshed after the fence, reads the landed bytes.

**How to read it from the title's calls**
- `CopyPageMappingsBatchX` → Z/queue.rs:1312 (`_flags` ignored at :1318, so the NO_HAZARD bit is dropped) → HLE/xmem.rs:1771 `map_alias` → `title_memory_view`. Missing piece: an origin argument ("GPU page-table copy") carried from `map_alias` into `inplace::Views` next to `pages` (Z/inplace.rs:541-546). It would also feed `has_alias` / `shown_elsewhere` (Z/inplace.rs:603, 622).

---

## 2. Frame events bound the latency; once they are faithful, an execution-time read cannot be told apart

**What the kit says (KIT)**
- The origin wait is the main throttle. A new frame token is handed out only when earlier frames have finished and reached the display, or while their deadlines are still ahead. A token taken early (on time-out, with PROCESS_TOKEN_ON_TIMEOUT) makes the later PresentX of that frame block until the origin is really signalled: [kit-ref:f03dc5b6], Remarks (L82-84); `WaitFrameEventX`, `D3D12XBOX_WAIT_FRAME_EVENT_FLAG_PROCESS_TOKEN_ON_TIMEOUT`.
- The period (1-4 intervals) is how far CPU work may run ahead of display. A frame that misses its deadline holds the next one until it has been presented and flipped: [kit-ref:d9db9f60] L47, L87-89 (`SetFrameIntervalX`, `PeriodInIntervals`). The sample's comment says that with period 2, frame n+2 is held until the GPU has finished frame n and flipped it: [kit-ref:280507b5] L176-184.
- Throttling is a deliberate stall that keeps render latency from growing without bound. With the newer APIs it happens at WaitFrameEventX, not at Present. The flip notification is the way to know when a swap buffer may be reused: [kit-ref:1a1188b2] L313-323, L384-392.
- No page gives a limit on command lists in flight. The only latency limits are in frames: the period above, and on the legacy DXGI path SetMaximumFrameLatency (default 3, 1-16): [kit-ref:462c974b] L30.
- Destroying a resource needs a fence that the title waits on: [kit-ref:f1533fe9] L43. Reuse through the frame events is a different, fence-free route that the kit describes for frames and swap buffers.
- The GPU reads memory when the work runs, and a list may even wait for data written after submission (Wait32BitValueX; WaitX). This is already in ZEROCOPY-UPLOAD 2c.

**So, to the open objection (UPLOAD refute P0-1):** yes, a title may rely on the frame bound to reuse per-frame memory without its own fence. It may do so only through these events: a token that was really signalled, PresentX returning for an early token, or a flip. MEASURED: this title uses period 3, polls origin with time-out 0 and early tokens, and blocks on FLIP (MAX-THROTTLE-1 §1). MEASURED (WORKBOARD 12:00, batch9b): with `VICTORY_FRAME_THROTTLE=gate` the stretch went away ("not anymore") and the origin was held about 43 ms a frame. So this title does lean on the frame bound.

**What it lets us skip (DESIGN)**
- When our origin, flip and present returns are given only after the frame's flights have run and landed (Z/throttle.rs: `gate`, `writer`, `writer_n`), a title that keeps the contract cannot write a page that an unexecuted flight reads, unless it races. A race is undefined on the console too. Under that switch an execution-time pull (UPLOAD option E) is faithful, and K presents in UPLOAD's hard rule equals 0.
- **(b):** E removes the second CPU copy (CPU side → upload memory, S median 1.9 ms, X median 3.9 ms) and the staging. In Z1 it removes R3-1's snapshot at the take, the 16-bit `gen` per dword, the F ring and the deferral re-listing for the title's own CPU writes (UPLOAD §4 already argued this; P0-1 was the only blocker). The early-write hazard of our own (W2) stays: see item 6.
- **Cost:** the gate's frame time. It held the origin about 43 ms a frame at cap 64, and the frame went from 36.5-38.3 ms (flip) to 45.8-47.1 ms (gate) in batch9b. `writer_n` gives one frame more slack. The faithful period is the title's own (3), not 1. GUESS: a period-faithful gate (frame N held on N-P landing) costs much less than gate (N-1).

**Verify before relying on it**
- U0's rewrite counter, at byte level up to the prelude (UPLOAD refute change 1), in two A/B halves: throttle 0 against `writer_n` (or a period-P gate). Pass: rewrites inside the plan's read ranges between take and prelude are 0 under the gate, across a drive and a scene change.
- That pass rests on our frame events being faithful. A unit test should show that origin T (non-early) and flip F are never given before the marks of the frames the kit ties them to.

**How to read it from the title's calls**
- `SetFrameIntervalX` → Z/frame.rs:101-123: the period is logged only. ScheduleFrameEventX → Z/frame.rs:184. WaitFrameEventX → Z/frame.rs:335 (wait), held by Z/throttle.rs (`VICTORY_FRAME_THROTTLE`). PresentX → Z/queue.rs (present, slot 30). The period should drive the throttle depth; today the depth is fixed per mode.

---

## 3. Memory under the title's GPU work is fenced before it is freed or remapped: the unmap settle becomes a check

**What the kit says (KIT)**
- The title must make sure the GPU has finished with a resource before destroying it: fence, then wait: [kit-ref:f1533fe9] L43.
- Memory from XMemVirtualAlloc is expected to be released with VirtualFree. Unmapping goes through XMemMapPhysicalPages with a null page list: [kit-ref:0c95a724] (Remarks); [kit-ref:e9704767] L58.
- Page-mapping copies take no reference on the pool pages; keeping the pool mapped while copies use it is the title's job: [kit-ref:bce6fe3c] L89.
- DESIGN inference: a title that keeps these rules never frees, decommits or remaps pages that unexecuted GPU work of its own still writes. The kit does not say this about raw memory in one sentence; it follows from the resource rule plus the GPU reading at run time.

**What it lets us skip (DESIGN)**
- Our fence and label values are given only after landing (Z/host.rs:10467-10479, as REFUTE 2 checked). So when the title calls VirtualFree, XMemMapPhysicalPages(null) or a remap on pages it fenced, every flight of ours that writes those pages has already landed. Z1's settle at unmap (R4/R3-4) for those pages degenerates to a check. The only real hazard left is the frame-event case of item 2, which the gate closes.
- MEASURED: "views moved before the fence ... 0.0 touched their pages" in every C2 line.
- Replace the 250 ms bounded wait with: a counter, a STOP-RUN line when it is above 0, and for the failing case the epoch skip R3-4 already has. This removes the wait that REFUTE 2 O4 found sitting under the mapping lock and the views lock.
- For PRIVATE route P, the kit shortens the hook's job, but only for the pages being freed. Closing a 2 MiB part still waits for any other flights in that part, which the title did not fence. So PRIVATE refute P0-1 is narrowed, not closed.

**Verify before relying on it**
- The existing counter, across a drive, a scene change and a load screen, with the gate on and off. Pass: 0 with the gate on. Without the gate, a non-zero count names the frame-event case.

**How to read it**
- `title_virtual_free` HLE/xmem.rs:2575-2589 (only VirtualFree is overridden; :2597). The XMemMapPhysicalPages paths in HLE/xmem.rs call `title_memory_remapping` (REFUTE 2 O4 lists the sites). The title's VirtualAlloc(MEM_RESET), VirtualProtect, VirtualAllocEx and the like are not hooked (PRIVATE refute P0-2).

---

## 4. Labels and signals without an L2 write-back promise nothing about data

**What the kit says (KIT)**
- A bottom-of-pipe value write lands after shaders and render back ends are done, but **before** the memory writes of earlier draws and dispatches are complete: [kit-ref:e2719064] L80 (`Write64BitValueBottomOfPipe2X`); the same for the older form, [kit-ref:5a6750bb] L68 (`Write64BitValueBottomOfPipeX`, flush argument of type `D3D12XBOX_FLUSH`).
- Bottom of pipe by itself guarantees nothing about memory. A release that does a cache write-back before writing the fence value does guarantee that the write-back is done first: [kit-ref:3f277511] L56, L122.
- L2 holds GPU writes as long as it can and writes back only when asked: same page L148.
- SignalX and Signal2X let the title choose the flushes done at the signal, including none; the kit tells titles to prefer them to Signal: [kit-ref:fd3ad859] L53; [kit-ref:01c00101] L61 (`Signal2X`, `D3D12XBOX_SYNC_PARAMS`).
- The write-back flags are `D3D12XBOX_SYNC_FLAG_GL2_WRITEBACK` ([kit-ref:f5d79124] L15423) and `D3D12XBOX_FLUSH_BOP_TEXTURE_L2_WRITEBACK` (L15348): [kit-ref:3bb613db] L79-84.
- Non-coherent GPU writes reach DRAM only when the L2 line is evicted or written back, and the CPU does not see them in its own caches: [kit-ref:0238014e] L297-305.
- Memory marked GPU-uncached is used for fence write-back so that values reach memory at once: [kit-ref:2ab7229e] L55. That is the label word itself, not the data before it.

**What it lets us skip (DESIGN)**
- Today every bottom-of-pipe value and fence signal is given after the flight's landing (Z/host.rs:10467-10479). By contract a label or SignalX/Signal2X whose flags carry no L2 write-back does not entitle the CPU to the data written before it. Such a label can be stored as soon as its list has run, without waiting for the landing. The landing then only has to be done before the next sync the title can observe and that does carry a write-back: a plain Signal (the "prefer SignalX" note implies plain Signal flushes in full), a label with write-back flags, a fence the CPU waits on, or the frame events of item 2.
- **(c), GUESS:** this does not cut bytes by itself. It does allow landings to be merged: bytes that several flights write before the next observed write-back point are landed once, not once per flight. The size depends on how often the same pieces are written again inside such a window, and no counter measures that today.
- The title's per-present Signal is plain (MAX-THROTTLE-1: one "the title's queue Signal" after each Present). So a frame-level landing point stays.
- GPU-to-GPU waits on labels (the depth-pyramid wait, Z/list.rs:2625-2633) never need a landing at all: the card copies hold the data. MEASURED: the settle reason "a wait for a memory value" is 0.0 in C2, so nothing is lost there today.

**Verify before relying on it**
- Count first (cheap): label writes per frame by flush flag (write-back or not), Signal vs SignalX vs Signal2X per frame with their bottom flags, and how many label words the CPU reads (the reader probe can watch the label pages).
- Then count the bytes that two flights land into the same piece between two observed write-back points. That is the merge gain.
- Risk test: with landing deferred past write-back-free labels, the picture and the counters (lost writes 0) at 256 lists. A title that reads data after such a label is broken on the console too, but it might work there by luck, because a 5 MB L2 evicts fast. The deferral must stay bounded (for example, to the next frame point).

**How to read it from the title's calls**
- `write32` / `write64` Z/list.rs:2607 and :2611 receive `_flush` and drop it (slots 69/70, newer +2: table at :2745-2746).
- `signal_x` Z/queue.rs:916 drops `_flush`; `signal2_x` Z/queue.rs:766-774 drops `_bottom` and `_top`.
- The Series forms `Write32/64BitValueBottomOfPipe2X` ([kit-ref:f5d79124] L27702-27716) are not in our tables (Z/list.rs:2785-2790 lists only 4 newer methods).
- WaitX is a logged stub (Z/queue.rs:1418).

---

## 5. CPU reads of write-combined memory are discouraged, and read-back belongs in coherent or uncached memory: fault-in landing for WC

**What the kit says (KIT)**
- [REDACTED: kit text] reads of write-combined memory on this platform: [kit-ref:2ab7229e] L78.
- The WC type: the CPU does not cache it, CPU writes are write-combined, and a write barrier plus a GPU cache flush are needed before the GPU uses CPU data: [kit-ref:0238014e] L347-352.
- For GPU-write/CPU-read the whitepaper discourages cached non-coherent memory. Coherent memory needs a GPU cache flush before the CPU reads: same page L325-342.
- Coherent traffic takes the slower bus. On Xbox One, saturating it slows all GPU memory traffic: same page L43, L50-53, L308-319.
- On the newer console all CPU-cached graphics memory is encrypted, and GPU partial writes into it are inefficient: [kit-ref:2ab7229e] L96-97.
- Memory for fence write-back is the GPU-uncached coherent type, for prompt CPU visibility: same page L55, L66.
- DESIGN reading: the kit's model is that bulk GPU output goes to non-coherent WC memory for GPU consumers, and the CPU reads small results from coherent or GPU-uncached memory. That fits C2: every in-scope GPU-written piece is WC.

**What it lets us skip (DESIGN)**
- The contract allows a late landing up to the moment the CPU touches the page after observing completion. So a WC-class block need not be landed at its fence. It can be landed when the CPU first reads or writes it (a guard fault-in), or when one of our own CPU readers needs it. This is MEM-14 (MAX-UNIFIEDBACK-1 §1: "lazy landing with a fault-in path is safe but not built"). It is the contract-safe form of `unified_back=1` ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)), which is a dead lead because of faces (MAX-MORNING; ZEROCOPY-Z1-STORES header).
- **(c), GUESS:** up to the WC share of the copy-back: WC 27.3 of 62.8 MB a frame in the 11-29 split (WORKBOARD 06:15), minus the pages the CPU really touches. MEASURED, the probe: 5,089 title reads in 75 blocks of 64 KiB in the WC pool (MAX-UNIFIEDBACK-1 §1 item 3), and 42.5 title writes a frame into skipped blocks (11-28). Fault cost is about 14-19 µs each (UPLOAD 2d, PRIVATE §0).
- **Overlap:** this competes with Z1 for the same blocks (item 1). Z1 lands them for the price of card time; fault-in lands only touched blocks, on the CPU. Pick per block from counts, not both.
- **Effort:** high. Every CPU reader of ours (texture refresh, other copies' refresh, `merge_under_writes`, placed copies) must fault in first. That is the readers problem (Z3), and the alias case is handled by item 1.

**Verify before relying on it**
- The reader probe by class (Z/probe/class.rs) for 2 scenes plus driving: CPU-touched WC blocks per frame against WC blocks landed per frame.
- WARP: a WC block left unlanded is faulted in before a title read, before a title write that would send the whole page up, and before each of our CPU readers. Lost bytes must be 0.

**How to read it**
- The class is known per range: HLE/xmem.rs:236-260 → `memclass::title_memory_protection` (Z/memclass.rs:134) and `allocclass::note`. Write-combined reservations are noted at HLE/xmem.rs:247-249 (`title_memory_write_combined`). The lazy machinery exists for private blocks (`VICTORY_LAZY_LAND`, HLE/xmem.rs:567-570).

---

## 6. GPU-timeline copies never run on the CPU on the console: put ours on the card

**What the kit says (KIT)**
- CopyMemoryToMemoryX copies between GPU virtual addresses, as GPU work in the list. Its flags include running through CP DMA: [kit-ref:34c03628]; `D3D12XBOX_COPY_FLAG_USE_CP_DMA` ([kit-ref:f5d79124] L17330).
- CP DMA [REDACTED: kit text] and is a producer like the shaders: [kit-ref:3f277511] L50; [kit-ref:798aa357] L278-285.
- Page-mapping copies run on the GPU timeline (item 1).

**What it lets us skip (DESIGN)**
- Our CPU-side execution at prep (Z/list.rs:1775-1798 `copy_memory` fallback; `Step::Copy`, free `Step::Placed` in `run_deferred`, UPLOAD 1a) has no console counterpart. It is the only writer class (W2) that makes the execution-time pull and Z1 need the registry of unrun pulls (E-2), the forced runs (R3-1c) and the s/s0 rule for placed copies (REFUTE 2, addition to O1).
- Doing them as card steps in queue order removes that machinery and the hand-back waits it causes. The bytes are small, 0.1-0.5 MB a frame (UPLOAD 1b: our title copies 39-270 KB, card steps 11-174 KB). The CPU time saved is a few hundred µs, and the design and risk saved is larger.
- Keep the CPU path only for copies whose destination no flight reads before the next fence.

**Verify:** UPLOAD's {OVERTAKE} count (U0 item) and the WARP test "a draw ahead of a later submission's placed copy reads the old bytes".

**How to read it:** `copy_memory` slot 60 (Z/list.rs:2743); copy steps in `HostList::run_deferred` (Z/host.rs:13268-13450 per UPLOAD 1a).

---

## 7. GPU-read-only memory is never GPU-written

**What the kit says (KIT)**
- Protection bits ([kit-ref:0c95a724] L123-137): PAGE_GRAPHICS_NOACCESS 0x800 (the GPU cannot reach it), READONLY 0x1000, READWRITE 0x2000, EXECUTE 0x4000, EXECUTE_READ 0x8000, EXECUTE_READWRITE 0x10000 (one of these is required for graphics memory), plus COHERENT 0x20000 and NOCACHE 0x40000 (Series only).
- The GPU protection may also be set later with VirtualProtect on ranges allocated as graphics memory (L123).
- XMEM_CPU memory is reachable only by the CPU, and XMEM_GRAPHICS commits are entered in the GPU page tables (L78-79).
- Write-combine and no-cache are fixed at reserve time (L172).
- A GPU write into memory marked GPU read-only is a memory violation. In the kit's case story a copy into such memory silently did not land, and a memory-exception option catches it: [kit-ref:60e83ae6] L75, L193.
- XMemAlloc memory types carry the same split: `XALLOC_MEMTYPE_GRAPHICS_WRITECOMBINE_GPU_READONLY` (0x2) and `XALLOC_MEMTYPE_GRAPHICS_CACHEABLE_NONCOHERENT_GPU_READONLY` (0x4) (H/xmem.h L427-439, in the `MemoryType` field of `XALLOC_ATTRIBUTES`, L464-475). The kit's default heap maps those types to PAGE_GRAPHICS_READONLY (KS/heap.c, memory-type table near L146-157).
- The memory-type table is in [kit-ref:2ab7229e] L59-66.

**What it lets us skip:** no copy-back, no lease and no landing for GPU-RO pieces. Neither memory that is CPU-only nor memory the GPU cannot reach ever needs a copy or an asking. **Already built:** Z/memclass.rs (`GPU_RO` L67, `title_memory_protection` L134); `unified_back=ro`; Z/host/inplace_land.rs:868-871 (`class_out`). MEASURED: GPU-RO copy-back is 0 MB a frame (WORKBOARD 06:15), and the protection census has no GPU-RO reservation (MAX-UNIFIEDBACK-1 §1). **Gain for this title: about 0.**

**Correction to the brief:** the layer does know the GPU bits today. HLE/xmem.rs strips them only from the host call (`HOST_PROTECTION`, :98-101, :153-156) and passes what the title asked for to `memclass` and `allocclass` (:236-260). The gaps:
1. The title's VirtualProtect is not hooked: the host function is bound directly, and only VirtualFree is overridden (HLE/xmem.rs:2597). A later change of GPU bits is never seen.
2. XMemAlloc memory types are recorded only when `allocclass` is on (HLE/xmem.rs:504-512).
3. The 32-bit XMemAllocDefault blocks are recorded as `unknown` (:539-542).
- Close gap 1 as insurance; the PRIVATE refute P0-2 needs the same hook. It must strip the GPU bits before the host call, which probably fails today with them.

**Verify:** count VirtualProtect calls by the title that carry bits 0x800-0x40000 (an import-scan probe and a hook in count mode).

---

## 8. Cached garlic: the title's own flushes name its CPU write and read sets

**What the kit says (KIT)**
- For cached non-coherent memory: flush caches before and after access on whichever side; one writer at a time, under synchronization; think in 64-byte lines: [kit-ref:2ab7229e] L89-94.
- The kit's CPU flush is an inline per-line flush loop between fences: [kit-ref:f5d79124] `D3DFlushCpuCache` L4390, using clflush. The whole-cache variant is an exported call, `D3DFlushEntireCpuCache` L4417.
- A titles-only switch to swap cached garlic for coherent memory is advised for debugging: [kit-ref:2ab7229e] L99.

**What it lets us skip (DESIGN, already in MAX-GDKX-TRACKING-1):** guards on the 3,977 MB cached pool, if every CPU write there is followed by the title's flush routine (RVA 0x4e4b670 plus the inline loops). That is (a) for textures. The one-writer rule also gives Z1's gap fill for this class (R3-9).
- **Gain now:** small. C2 has 0 cached non-coherent pieces in scope (line shapes C2:19469), and texture asking is 0.8 ms a frame (C2:19472).
- **Kit silence:** non-temporal stores need only a store fence, with no line flush (TRACKING-1 check), which is a hole in this method.

**Verify:** TRACKING-1 counters C1-C3 ("uncovered writes" = 0 over two scenes).

**Read from:** not intercepted. It needs a patch of title code at the flush routine.

---

## 9. CPU writes are owed to the GPU only after a top-of-pipe invalidate (risky; count only)

**What the kit says (KIT)**
- The GPU's L0/L1/K$ are non-coherent and must be invalidated when the previous access may have been a write. L2 is invalidated when the previous access did not go through it: [kit-ref:3f277511] L108-152.
- On Xbox no flush is issued at an ExecuteCommandLists boundary: [kit-ref:9e5961b5] L243-244.
- For a constant buffer the CPU updates, the guidance is a K$ and L2 flush at top of pipe once per kickoff: [kit-ref:798aa357] L319-322.
- Coherent memory spares only the CPU-side flush; the GPU caches still need one: [kit-ref:0238014e] L319.

**MEASURED (sync shapes, batch5 log L71-74, L740):** the title's syncs are whole-memory, with address 0 and size `D3D12XBOX_FLUSH_RANGE_ALL`:
- 0x100000 and 0x700000: partial flushes at bottom of pipe;
- 0xc380, 0xc280 and 0xc3c0: full L2 write-back and invalidate, plus L1, L0 and K$, at top of pipe. K$ is a top-only flag ([kit-ref:f5d79124] L15449-15473).

**DESIGN / GUESS:** the GPU is entitled to see the title's CPU writes only after such an invalidate. If the title issues those invalidates fewer times than it submits, our per-submission asking could become per-invalidate. Risk: the console GPU reads DRAM on a cache miss and so usually sees newer data anyway. A title that forgets an invalidate works on the console by luck and would break here. Rank low; count only.

**Verify:** count, per frame, top-of-pipe GL2/K$ invalidates (`sync` with those flags) against submissions, and the title's CPU writes between an invalidate and the next submission that reads them.

**Read from:** Z/list.rs:1896 `sync(flags, control, address, size)` for both SyncTopOfPipeX and SyncBottomOfPipeX (slots 129/130, :2764-2765). The shapes are logged only in diagnostics builds (:1902-1916).

---

## 10. Negative results (checked so nobody re-mines them)

- **Ranged syncs.** SyncTop/BottomOfPipeX take a GPU address range, and GL2_RANGE / GL1_RANGE / ICACHE_RANGE limit the operation to it: [kit-ref:8ef42d66] L43-51; [kit-ref:3bb613db] L77-84; `D3D12XBOX_SYNC_PARAMS` and `D3D12XBOX_FLUSH_RANGE_ALL` ([kit-ref:f5d79124] L15556-15567). A ranged bottom write-back would have named the read-back set. **This title uses only the whole range (all 5 shapes).** No gain.
- **PrefetchMemoryX** (a GPU hint that a range will be read soon; it runs on CP DMA): [kit-ref:68913b2f] L15, L54; [kit-ref:f5d79124] L27689. It is not in our tables (Z/list.rs:2785-2790), and whether the title calls it is unknown. A missing-slot warning would show it. It is a read hint, not a write set.
- **The write watch itself.** On the console, write watching is switched on automatically for all graphics allocations whenever PIX capture is possible, because PIX uses it to find memory changes: [kit-ref:09a0da96] L113; the kernel keeps the bitmaps ([kit-ref:416c7bcb], pool tag Mmww).
  - The title does not import XMemGetWriteWatch or any D3DFlush call (TRACKING-1 import scan).
  - So the console's own tool answers "what did the CPU write" exactly as we do. MEASURED (Z/watch.rs:942-944): an asking's cost follows the pages it finds and resets, about 1.4 µs each, at about 7,000 pages a frame. Batching or moving askings (ASK_EARLY exists) does not lower that.
  - **(a) has no kit shortcut for the private WC and coherent heaps.** Only cached garlic (item 8) and GPU-only aliases (item 1) offer one.
- **XMEM_CPU and GPU-NOACCESS ranges** are never in the GPU page tables ([kit-ref:0c95a724] L78-79, L127), so nothing should ever ask or copy them. HLE/xmem.rs:186-188 still adds MEM_WRITE_WATCH to them (33 MB of 0x4 reservations); it is harmless unless a copy covers them. Check that the count of copies over XMEM_CPU ranges is 0.
- **D3D12ZeroMemoryX** (system zeroing of ranges, with a CPU-memset-only flag: [kit-ref:bf80ee6b]; H L13180-13181) would hand us a write set. The title binds no missing import (C2:32), and its use is unknown.

---

## Points where the contract makes a late or early landing unobservable (summary table)

| Direction | The title may rely on the data only after | Before that, landing time is free | Kit page |
|---|---|---|---|
| GPU → CPU | the GPU work finished **and** an L2 write-back ran before a fence or label it observes (fence value/event, label with write-back, plain Signal, frame events) **and**, for CPU-cached non-coherent memory, its own CPU flush of the range | yes; a write-back-free label or SignalX/Signal2X does not end the window (item 4) | [kit-ref:3f277511] L56, L122, L148; write64bitvaluebottomofpipe2x.md L80; [kit-ref:2ab7229e] L89-94 |
| CPU → GPU | it finished the writes before the submission (or before the CPU write a GPU wait waits for), WC drained with a store fence, cached garlic flushed, and a top-of-pipe invalidate ran | newer CPU data may be shown any time before execution (a racing write is undefined) | UPLOAD 2c pages; [kit-ref:0238014e] L319, L347-352; caches-and-coherency L319-322 |
| Memory reuse | its fence, or a frame event (token really signalled, early-token PresentX returned, flip) | our frame events must not be given early (item 2) | waitframeeventx.md L82-84; setframeintervalx.md L87-89; [kit-ref:f1533fe9] L43 |
| Free / unmap | its fence on the GPU work over those pages | no settle needed for its own pages (item 3) | [kit-ref:f1533fe9] L43; copypagemappingsx.md L89 |
| Page-mapping destinations | never on the CPU | CPU-side tracking and landing never needed through that address (item 1) | copypagemappingsx.md L73 |
| GPU-RO memory | never written by the GPU | nothing to land (item 7) | [kit-ref:60e83ae6] L75, L193 |

---

## Questions the kit does not answer

1. Whether CopyPageMappings destinations may also be mapped for the CPU by any other call (VirtualAlloc over the destination, a later XMemMapPhysicalPages). The kit says only that this API leaves CPU page tables alone. Item 1's count settles it for this title.
2. What a plain `ID3D12CommandQueue::Signal` flushes on Series. It is implied by "prefer SignalX/Signal2X; they give full control, including none", but no page lists it.
3. Whether a CPU read of memory a GPU label points at, after a write-back-free label, is "undefined" or only "not promised". The kit states the order of the label against the data writes, not a rule for titles.
4. Any limit on command lists or submissions in flight. Only frame-based limits exist (period 1-4; DXGI maximum frame latency 3).
5. Whether the title's early token plus FLIP wait (this title's pattern) is meant to bound reuse by itself, or only together with PresentX blocking. The kit describes each mechanism, not the combination.
6. Whether the console's kernel write watch covers XMEM_MAPPABLE views of physical pages (TRACKING-1 §7: only "graphics reserves" is said).
7. Non-temporal CPU stores into cached-garlic memory: the kit's flush rule does not mention them (TRACKING-1 check).
8. Whether GPU writes to PAGE_GRAPHICS_COHERENT memory on Series stay in GL2 until written back, like non-coherent writes (the Xbox One whitepaper says so for its GPU; the Series cache page says nothing about coherent memory).
9. Whether XMemAlloc memory-type hints are binding on a title-provided allocator hook (this title has one, `__XMemAllocationHooks__`). The kit's sample heap maps them to protections, but a hook may ignore them.
10. Unmap of memory the GPU only reads, under a frame-event-based reuse: the destroy rule speaks of resources and fences, not of raw memory reused by frame count.
