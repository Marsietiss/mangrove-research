# HEAP-TWIN-1: graphics-heap twin, found at run time

2026-12-04 17:2x, OPUS HEAP-TWIN. No push, no posting, no game run.
Branch exp/heap-twin, worktree W\build-heap-twin, commit 125b20521 on 2ce1ceff0 (0.4.5-exp4).
Exe target\release\victory.exe SHA256 ccdedff8... (embeds 125b20521 exp/heap-twin).
Source: Darner e6245bf (GPL-3.0-or-later); checked e3dc83a: heap_twin.rs and darner-game unchanged since e6245bf
(the xmem/lib/run diffs in between are RT gathering, an 85% memory cap, a tile heap; none touch the twin).

## 1. What Darner's twin does (CODE = read in e6245bf; GUESS = inferred)
- Which memory: one title reservation, the "graphics heap": 32-bit, 64 KiB pages, placeholder, later split into
  five parts and given physical pages (darner-hle xmem.rs L495-L570). CODE.
- Identified by build constants: `GraphicsHeap { total, prefix, kind }` (darner-game lib.rs L43; values at L174,
  set from run.rs L777 via `heap_twin_layout`). xmem matches `base null && flags&32BIT && kind==K && size==total`.
  `prefix` = the first two parts, which get no twin. CODE. (Numbers not copied here.)
- With the switch: xmem makes the heap ONE private block below 4 GiB, `MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH`,
  and answers the title's later part replacements, splits and physical mappings in it without doing anything
  (the physical pages stay unused). CODE (xmem L559-L577, L528-L555).
- Twin: one `D3D12_HEAP_TYPE_GPU_UPLOAD` heap of the heap's size minus prefix, one buffer mapped for the CPU
  (written, never read) (heap_twin.rs L177-L229). Title buffers/windows there are placed in the twin by the
  renderer port (`port::place_in`, port.rs L147-L210): the card reads and writes the twin; no refresh. CODE.
- Dirty sync: per 2 MiB chunk a `used` bit (set when a buffer is placed) and an `after` asking number. Before
  each host submission `sync(needed)` asks the shared write-watch journal (`watch::writes_after`) per run of used
  chunks (<=16 chunks a piece), gets 4 KiB parts written after `after`, memcpy's them into the mapped twin, sets
  `after = now`. A helper thread (`ahead`) does the same when the title submits; a submission skips its sync if a
  sync begun after its title stamp completed and no step of ours wrote (`covered`). CODE (L231-L515).
- Fences: none of its own. Relies on (risk 1) the title not rewriting bytes a submitted list still reads, and on
  every submission being waited for; GPU writes stay in the twin, never copied back (risk 3); a CPU-written 4 KiB
  part overwrites GPU bytes beside it (risk 2); aliases of the heap's pages not kept (risk 4). CODE (doc L29-L48).
- Measured by its author: 71 -> 59 ms/frame on an RTX 5080 / i9-13900K; ~87k write faults / 10 s on the section-view
  heap avoided. Their number, not ours.

## 2. Discovery rule (replaces the constants) and its contract basis
- Rule (`heap_twin::is_heap_request`): an `XMemVirtualAlloc` with NO base address, XMem flags carrying the
  graphics bits AND the 32-bit address bit, kind of 64 KiB pages, not committed, not a placeholder replacement.
  The first such reservation is the heap; later ones are logged and counted, never twinned.
  - KIT (graphics-memory-overview, kit 10.0.26100.9661): the low 4 GB is set aside for graphics allocations that
    need 32-bit addresses (driver descriptor heaps, pipeline memory). Contract: MEM-A7 (kept: still below 4 GiB),
    MEM-A32. Physical pages map only into 64 KiB/2 MiB reserve-without-commit reservations: MEM-A13.
  - MEASURED (old log bvh-runs/20261129-081633, our tree's own `title memory asked for` line): exactly ONE 32-bit
    graphics reservation per session (flags 0x7, 64 KiB-page placeholder). Uniqueness is per that log only.
- What gets twinned: not a byte prefix but the memory class of each part, from the protection the title gives
  the part (`memclass::of_protection`; MEM-A3, MEM-A10, MEM-A25): a buffer/window is placed only if every byte
  of it is of a taken class (`eligible`, unknown never).
  - `ro`: GPU read-only parts only. KEEPS LD-A1/CP-A23/LD-A12/MEM-A29-A30: no GPU store there for a conforming
    title, so nothing is to come back and no CPU part can overwrite a shader's bytes (risks 2, 3 gone).
  - `1`: + write-combined and cached non-coherent parts (Darner's scope, GUESS that these are its parts 3-5).
    BREAKS LD-A1 for a title that reads shader writes there (MEM-A26 says WC reads are legal); same deviation the
    shipped `unified_back 1` already makes for WC pieces over its floor. Stricter rule of ours (title wins) not met.
- Physical backing: in on-modes the heap has exactly one address per byte (the title's mappings into it are not
  made), so dirty tracking keyed to the private address IS keyed to the backing; aliases are COUNTED
  (pages mapped into the heap that are shown elsewhere, heap pages mapped elsewhere): MEM-A16 is kept only while
  that count is 0. Our own writes to the heap's physical pages (DirectStorage `write_physical`) are also made in the
  private heap; `page_window` is refused for them (falls back to `write_physical`). Page-mapping copies
  (MEM-A22) into the private heap are answered and counted.
- Label: discovery is NOT impossible. Residual U_Lim: whether every title has one such heap (one log, one title).

## 3. Switch modes (VICTORY_HEAP_TWIN, launch; default 0 = old path)
- `0`: every hook returns at a single atomic load; xmem reserves/maps as before. Byte-identical behaviour (CODE).
- `count`: heap found and reported, NOTHING changed. Logs: `VICTORY_HEAP_TWIN: the 32-bit graphics heap found by
  the rule`, one `a part of the heap` line per part (offset, KiB, protection, class), and per frame-line period:
  `heap twin (VICTORY_HEAP_TWIN=Count) per frame: heap ... as views, N parts (class MB...); title submits, host
  submits; write faults in the heap F; refreshed from the heap R copies X MB; asked to place P (MB), of a twinned
  class E (MB), placed 0; ...; pages mapped into the heap, aliases A (must be 0 for the twin), physical writes,
  page-mapping copies`. "of a twinned class" judges by `ro`.
- `ro` / `1`: private heap + twin + sync; same line with `private`, `placed`, `syncs`, `4 KiB parts copied (MB)`,
  `ms (ms asking)`, `unanswered`, `twin used MB`. Refused (warn, old path) with VICTORY_LATE_WAIT.

## 4. Correctness (CP-A25 / WT-A19: no write before the submit is lost)
- Sync point: host submit_inner, right after the waits (`lap.beside(WAITS)`), before the sweep and any Execute.
  With late wait off every earlier host submission has run (submissions are waited for), so no list in flight
  reads twin bytes the CPU rewrites (Darner risk 1 reduced to the current path's own behaviour: our refresh also
  reads the newest bytes at host submit). CODE; not run.
- Order inside a sync: journal asked first (`watch::writes_now`: kernel bits reset and noted under a new number,
  never answered from a standing submission asking, which may be older), bytes copied after, `after = that
  number`. A write between asking and copy is either in the copy or re-noted by the kernel with a higher number
  and copied next sync. Shared journal: other copies of the same memory (textures, unplaced buffers) lose nothing.
- No skip ("covered") and no ahead thread: every host submission syncs all used chunks. I_Lim (cost): skipping
  needs a generation for every write of ours into title memory; left for after the first measurement.

## 5. Tests (heap_twin::tests, 9/9) and must-fails shown (mutation applied, test failed, restored, cmp identical)
- M1 discovery: 32-bit check removed -> `only_a_32_bit_graphics_placeholder_reservation_is_the_heap` FAILS.
- M2 dirty sync: the sync records an asking newer than the one whose answer it copied ->
  `a_write_between_asking_and_copy_stays_dirty` FAILS. (Found on the way: a reused test address inherits journal
  notes; the rig now primes with one sync, else the mutation was masked.)
- M3 off path: mode ignored in `wants_private_in` -> `off_and_count_change_nothing` FAILS.
- M4 class: any piece instead of all -> `a_range_not_wholly_of_a_twinned_class_is_never_placed` FAILS.
- xmem existing tests: 28/0 (2 ignored). check.py quoted on the board (NO NEW FAILURES).

## 6. Contract map (rule -> design -> status)
- MEM-A7/A34: heap below 4 GiB, 2 MiB aligned (VirtualAlloc2 requirements) -> KEPT.
- MEM-A13/A14/A19: title mappings into the private heap answered without mapping -> title-visible only through
  bytes; KEPT while aliases = 0 and fresh pages are not relied on (MEM-A6: contents not guaranteed). counted.
- MEM-A16: one physical page at several addresses -> BROKEN if aliases > 0 (counted; `count` answers it first).
- MEM-A1/A5: placeholder split/join/free in the private heap answered TRUE -> SILENT for title (commit stays).
- MEM-A11/A33: XMemVirtualQuery shows a private commit -> SILENT (freedom).
- Working-set: the heap's ~size is committed at once beside the unused physical pages -> SILENT, title-visible via
  working-set stats; not measured.
- LD-A1: `ro` KEPT (no GPU store); `1` BROKEN for CPU reads of shader writes.
- CP-A25/WT-A19: KEPT by the sync order + tests M2; CP-A7: unchanged (plain reads at sync).
- GX-A10/GX-A31: unchanged from the current path (host-submit-time bytes).

## 7. What the lead reads
(a) count run: the `found by the rule` line (exactly one heap? kind/flags/MB), the part lines (classes; how many MB
    are gpu-ro vs wc), and per frame: `write faults in the heap` (the faults on is meant to remove), `refreshed from
    the heap X MB` (copies on would replace), `of a twinned class` (what `ro` would place), `aliases` (must be 0),
    `physical writes`, `page-mapping copies`, host submits/frame (the number of syncs on would make).
(b) off vs on: frame ms + preparing + copies MB at matched draws; on's line `syncs`, `4 KiB parts copied (MB)`,
    `ms (ms asking)` (sync cost per frame on the submitting thread), `placed`, `unanswered` (must be ~0),
    `aliases` (must be 0); the picture (user) and the canary.

## 8. Not verified
- No game run: nothing measured; whether the heap's parts are GPU read-only at all (if not, `ro` places nothing
  and only `1` can win), the sync's cost per submission, faults removed.
- GPU upload heap placement of shadow buffers (CreatePlacedResource in a GPU_UPLOAD heap, UAV flag) not run on the
  card; Shadow::placed's other users (views, copies) assumed to treat twin buffers as in-place ones.
- Whether every path that runs title lists goes through submit_inner after the sync (card steps exist only with
  late wait, which refuses the twin).
- Kernel-mode writes into the heap (file reads straight into title memory) and write watch: same exposure as all
  private title memory today.
- No independent refute/review (CONDUCTOR 3/6) of this diff.
- Search used: graphify-code (`explain XMemVirtualAlloc`, `XMemMapPhysicalPages`); kit (graphics-memory-overview,
  own words only); Exa NOT used (nothing outside code and kit was needed: the design rests on our tree and the
  kit; GPU upload heap behaviour was taken from our own `mapped_card_buffer` path).

## 9. HEAP-TWIN-FIX (2026-12-04 17:5x, Sonnet; no game run)
Commit b4453dff9 on exp/heap-twin. Exe rig play-coolfox\victory-heap-twin-e0aa1c26.exe
(sha256 e0aa1c262bc2795f1b6a00e962847b79c3d4dc15132711afd4b95ffae346ce6f; `cargo build --release`). This replaces the rule in section 2.
- Run 1 (20261204-172629) inert: the rule asked 64 KiB page bits on the reservation. KIT (XMemVirtualAlloc page,
  10.0.26100.9661): a placeholder reservation does not lock a page size; it is chosen when replaced. CODE.
- Correction to the cause's evidence: the `title memory asked for` line prints xmem's CLEANED host kind
  (xmem.rs strips the page bits and adds reserve|placeholder before note_protection), so kind 0x42000 there would
  also appear for a 64 KiB request. What rules that out is the inert run (the rule reads the raw kind). The new
  per-call line prints the raw kind, so the next run settles it directly.
- Rule: no base; flags & 3 == 3 (xmem.rs GRAPHICS; header XMEM_GRAPHICS=3, CPU=1, 32BIT=7) and flags & 4;
  MEM_RESERVE; no MEM_COMMIT; no MEM_REPLACE_PLACEHOLDER; MEM_RESERVE_PLACEHOLDER or the 0x20000000 page bit
  (2 MiB alone, or 64 KiB with 0x400000: xmem.rs PAGES_2M / PAGES_64K).
- Log (switch on only; first 512 calls with flags bit 4): `VICTORY_HEAP_TWIN: a 32-bit XMemVirtualAlloc: kind ..,
  flags .., size .., base_null .., protect ..: matches the rule | fails the rule: <terms>`.
- Tests: heap_twin 10/10 (not in any check.py group: run directly). Old rule: the logged-arguments test FAILED
  (8 passed, 1 failed). Mutations, each caught: M1 no 32-bit term; M2 sync records a newer asking; M3 mode ignored
  in wants_private_in; M4 any piece instead of all; M5 graphics `!= 0`; M6 old 64 KiB-only page term; M7 line
  written with the switch off. Source restored identical.
  Ignored xmem test `the_logged_reservation_becomes_the_private_heap`, run alone with VICTORY_HEAP_TWIN=ro: 1/0
  (reservation, split, 64 KiB part, page map/unmap, release through the title's entry points).
- Not verified: no game; GPU upload heap placement and sync on the card; no independent review of either commit.

## 10. HEAP-TWIN-WIRE (2026-12-04 18:1x, Opus sub-agent; no game run)
Commit 42c63de41 on exp/heap-twin (on b4453dff9). Exe rig play-coolfox\victory-heap-twin-52aa82b5.exe
(sha256 52aa82b5631375179f9e614b0b9c7613eb91ae3dbf0089573614762b99628008, `cargo build --release`, embeds 42c63de41).
Sources: graphify-code (`explain inplace.rs::place_for` -> callers shadow.rs `lookup_with`, `loose`; `watch.rs::Tracked`);
kit graph (CreatePlacedResourceX places title resources at title addresses: the buffer table is the site, not a heap call);
contracts MEM-A6/A14/A16/A29/A30, LD-A1, CP-A13/A25; Darner e3dc83a `port.rs` L147-L210, `shadow.rs` L12300-L12350,
L12960 (twin asked before the size test, "big or not"). Exa NOT used: nothing outside our tree, the kit and two run logs was needed.

### 10.1 Why nothing asked to place (CODE + MEASURED)
- Site: `shadow.rs lookup_with` made a title buffer's first copy with `if !big && place_for(..)`; the twin hook sat inside
  `inplace::place_for`. `big = cards() && size >= card_limits().0`; `Play-mangrove.cmd` L161 sets
  `VICTORY_CARD_BUFFERS_MIN_KB=64`, and a buffer's size is rounded up to 64 KiB, so EVERY title buffer is big: the hook was
  unreachable on the rig (CODE). Windows (`loose`) did reach it, but no window was made in the heap (MEASURED: no window line).
- The second wall (MEASURED, run 175027 log): the title has ONE buffer over the heap, `0x10d00000` + 174 MB = heap offset
  11 MB to its end, i.e. its gpu-ro part at 0xb00000 (27 MB), the wc part (47 MB) and the noncoherent part (100 MB). It is
  the only one of 3487 card buffers in the heap; its card copy is the "refreshed from the heap ~9 copies 6.5 MB". Darner's
  twin = heap minus its first two parts = exactly this buffer, placed whole (their mode 1). `ro` never takes it whole
  (`eligible`: every byte of a taken class), so wiring the old hook alone would have placed 0 again.
- Fix: (a) `buffer_placement`: the twin is asked first, big or not (Darner's order); in place only when not big, as before.
  (b) `twin_part`: at the top of `lookup_with` (every `find`/`find_any`), a range wholly inside one twinned part
  (`heap_twin::part_of`: ro = gpu-ro parts only, LD-A1 kept) gets that whole part placed in the twin, made once and cached;
  the 174 MB buffer's card copy is then asked only for its wc/noncoherent ranges. (c) windows: twin first, then in place.
- Reachability, rig config = launcher defaults + my-settings-twin-ro.txt: VICTORY_HEAP_TWIN=ro (default 0),
  VICTORY_CARD_BUFFERS unset (default on), VICTORY_CARD_BUFFERS_MIN_KB=64 (launcher), VICTORY_CARD_ALL unset (off),
  VICTORY_INPLACE unset (0), VICTORY_LATE_WAIT unset (off; on refuses the twin), VICTORY_SHADOW_TICKETS unset (on; the
  twin is asked before the ticket path). Path: title draw/view -> `shadow::find` -> `lookup` -> `lookup_with` ->
  `twin_part` -> `heap_twin::part_of` -> `heap_twin::place(window=true)` -> `Shadow::placed`; and `lookup_with` ->
  `buffer_placement` -> `heap_twin::place(window=false)`. Sync site unchanged: host `submit_inner` -> `heap_twin::sync`;
  MEASURED reachable: run 175027 "host submits 20.0" = "title submits 20.0" (counted inside `sync`).
- Tests: `the_heap_twin_is_asked_for_every_title_buffer_on_the_rig` (rig values; every size big; twin asked once, in place
  never for a big one); `an_ask_inside_a_gpu_read_only_part_is_that_part` (positive control + wc, across parts, count, off,
  not private). Positive control in a run: `asked to place` > 0 and `placed` > 0 within seconds of the world loading.

### 10.2 The 17 MB/frame copy drop and the +3 ms preparing (off 163141 vs ro 175027, same rig, placement inert)
- Copy drop = finer tracking, not a skipped copy. CODE: in off the heap is placeholder views of physical pages, watched by
  the guards, which report a written 64 KiB page WHOLE (`watch.rs writes_with`: `guard(..) -> (p, WHOLE)`); private
  MEM_WRITE_WATCH memory is asked of the kernel, which reports 4 KiB parts (`kernel_written`, 16 parts a page). MEASURED:
  the unified line's "KB sent whole to card copies with writes left" 21964 -> 7178 KB/frame (-14.8 MB: the 174 MB buffer
  has shader writes left, so title-changed runs are sent whole), front copies 7.94 -> 6.1-6.3 ms, copies 9.65 -> 7.8-8.0 ms.
  GUESS: the remaining ~2 MB is the same granularity on other refreshes.
- Is a needed copy skipped? No path found that loses a title CPU write (CODE): the private heap is the only address of its
  bytes while aliases = 0 (MEASURED 0), DirectStorage writes into its pages are mirrored (MEASURED 0 MB), and the kernel's
  write watch sees CPU stores at 4 KiB. One hole WAS found and fixed (CODE, P0-class, not seen in a run): a physical page
  filled before being mapped into the private heap (by the title through another mapping, or by our stream to an unmapped
  page) showed the private heap's stale bytes instead (MEM-A16; MEM-A14). Now the page's bytes are copied in at mapping and
  the heap's bytes copied out at unmapping/replacement. Run 175027 mapped 39 pages into the heap before the first frame line,
  0 after; whether any held bytes is unknown (U_Lim) -> the new counter `(N not zero)` answers it.
- +3 ms preparing, MEASURED by stage: heaps_wait 0.65 -> 4.1-6.0 ms (submitting thread waits for the descriptor-records
  round), ask 2.56 -> 4.5-4.7 ms (kernel_asks on the submitting thread 1.84 -> 3.6 ms; all threads 3.7 -> ~6.2 ms);
  against faults on other threads 5.7 -> 1.7-2.5 ms and copies -1.8 ms. GUESS (CODE-backed): the title's shader-visible
  descriptor heaps lie in the heap (low 4 GB is where the kit puts them, MEM-A32; CP-A13: write-combined, plain stores);
  their raw-write tracking (`descriptor::sync_heaps` -> `Tracked::take`) now asks the kernel instead of reading the guards'
  bits, and the round the submission waits for got slower. Not MEASURED: the descriptor line (`victory_gpu::descriptor`)
  was not in the rig's VICTORY_LOG. The new counters settle it: "shader-visible descriptor heaps in the heap N (MB)" and
  "kernel askings touching the heap N (ms)". Not from `sync` (0 syncs) nor from "refreshed from the heap" (that is the old
  card copy's refresh, the same in off).

### 10.3 New counters (frame line; with the switch only; zero meanings)
- asked across the heap's edge N (MB, never placed): range touches the heap but is not inside it.
- shader writes declared on the twin N (MB): ro must be 0 (MEM-A29/A30); counted at the only site that hears declared
  writes on a placed copy (`Shadow::gpu_writes`). 0 = no declaration; an undeclared store is not observable (U_Lim).
- kernel askings touching the heap N (ms): every GetWriteWatch call overlapping it. Positive control: >0 whenever the 174 MB
  buffer's card copy is refreshed (it was: 9 refreshes/frame).
- pages filled from their physical pages at mapping N (M not zero), written back at unmapping K: >0 at load (39 maps seen).
- shader-visible descriptor heaps in the heap N (MB): counted at creation, cumulative.
- Tests: `the_counters_see_the_heap_and_nothing_else`; xmem ignored end-to-end (run alone with VICTORY_HEAP_TWIN=ro) now
  fills a page before mapping and checks the heap shows it, then checks a heap write reaches the page at unmapping.

### 10.4 Must-fails (each applied, test FAILED, source restored, cmp identical)
M-A twin only when not big -> rig reachability test; M-B part_of ignores class and M-C ignores the part's end ->
part test; M-D touches_heap = in_heap and M-E gpu_wrote counts outside the heap -> counters test; M-F no fill at mapping
("the page's bytes at mapping") and M-G no copy out at unmapping -> xmem end-to-end.
Targeted: victory-gpu 14/0 (heap_twin 12, rig reachability, card limits); xmem end-to-end (=ro, ignored) 1/0; xmem 27/1:
`copy_page_mappings_lets_a_title_map_run_between_ranges` failed once under the parallel run (150 ms sleep timing; heap path
not entered with the switch off), passed alone twice.
QUOTED: - 18:10 CHECK build-heap-twin b4453dff9+dirty vs base 2ce1ceff0: unified_back 6/0; shadow 94/0; inplace 9/0;
replan 23/0; lock 119/0; smoke 327/0; (14 groups NO TESTS RAN); NO NEW FAILURES; log check-logs\20261204-180654-build-heap-twin.log
(the dirty tree = 42c63de41's content).

### 10.5 What a run should read (rig B1, my-settings-twin-ro.txt + add `victory_gpu::descriptor=info` to VICTORY_LOG, CRLF)
- "the heap has a twin in the card's memory" once (twin made at the first placement; absent = no GPU upload heap, I_Lim).
- frame line: asked to place > 0, of a twinned class > 0, placed ~1-2 (the 27 MB gpu-ro part; the 10 MB + 1 MB gpu-ro
  parts below the buffer only if asked), twin used ~28-40 MB, syncs ~= host submits, 4 KiB parts copied + ms (the sync cost),
  unanswered ~0, aliases 0, shader writes declared on the twin 0, pages filled (M not zero), descriptor heaps in the heap.
- Off vs ro at matched draws: copies MB/ms, "refreshed from the heap" MB (should fall if the gpu-ro part was read through
  the buffer), preparing split heaps_wait and ask, frame ms. Canary/picture unchanged.
- Decides: if heaps_wait/ask (+3 ms) outweigh the copy win, the cost is the private heap's kernel askings on the
  descriptor heaps (GUESS until the descriptor line shows it); next step would be guard-bit tracking for the descriptor
  heaps' range inside the private heap (I_Lim, not built).

### 10.6 Limits (labelled)
- `ro` covers only the 27 MB (+11 MB) gpu-ro parts; the 147 MB wc+noncoherent of the buffer stay copied: I_Lim (our
  LD-A1 choice; mode 1 = Darner's whole-buffer placement, BREAKS LD-A1, needs the user's sign-off).
- A shader store into gpu-ro without a declaration is not counted: U_Lim (MEM-A30: outcome not promised).
- Whether the +3 ms is the descriptor heaps: U_Lim until the counters/descriptor line are read.
- Not verified on the card: twin placement of a 27 MB part, its views (offset math through `Shadow::placed` bias), sync cost.
- No independent review of 42c63de41.

## 11. HEAP-TWIN-PLACE (2026-12-04 23:2x, Opus sub-agent; no game run)
Commit 454352e21 on exp/heap-twin (on 42c63de41). Exe rig play-coolfox\victory-heap-twin-e4392f68.exe
(sha256 e4392f68f82fd52b5b3bcdbf2fd6f12abec40d07e5c736723833a0783d3770d8, `cargo build --release`, embeds 454352e21).
Sources: graphify-code CLI (`explain descriptor_heap`, `explain shadow.rs::peek`: callers place.rs/host.rs only; the
src-current graph predates heap_twin, so twin lines were read in the worktree); kit files read directly (graphics-memory-
overview.md: PAGE_GRAPHICS_* table, 32-bit memory used for descriptor heaps and PSO memory, GPU-visible descriptor heaps are
write-combined; xmem.h; not via the graphify-kit graph); Exa (one search: GPU upload heaps = CPU writes go straight to VRAM over
PCIe, CPU reads very slow, DirectX-Specs D3D12GPUUploadHeaps; it backs the write-only twin, nothing new); run log 230205 (nothing
added to it).

### 11.1 Answer: (d), the counter could not see it. Placement DID happen, once.
- CODE: the twin is made only in `twin()`, whose first caller is `place()` after the class check and PRIVATE (`sync()` returns
  at `!active()` before any twin exists). `used` chunks are set only after `CreatePlacedResource` succeeded.
- MEASURED (log L94): `21:02:22.306 VICTORY_HEAP_TWIN: the heap has a twin in the card's memory` = the first placement. Every
  frame line: `twin used 28 MB` = 14 chunks = chunks 5..18 = the 27 MB part at 0xb00000 (11..38 MB). Part 0 (10 MB) would add
  chunks 0..4, so it was not placed; part 1 (10..11 MB) lies inside chunk 5, so that test cannot rule it out. First frame line
  (21:02:22.964): `placed 0.0 (0.05 MB)` = the 27 MB averaged over the frames counted since the start (GUESS: ~540 frames).
- CODE: from then on `shadow::twin_part` answers every ask inside the part from `TWIN_PARTS`, so `place()` is not called and
  per frame "asked to place 0.0 / placed 0.0" = NO OBSERVER for cached answers, not "no request" (CONDUCTOR vacuous-zero class).
- (a) refuted (CODE): the twin is not tied to buffer creation; `twin_part` runs at every `find`/`find_any`, before the buffer
  table, on every lookup. (b) refuted for GPU reads (CODE, grep): descriptor/host.rs L4582/L4812/L4816/L5066/L5179/L5473,
  draw.rs root views, vertex/index and indirect all go `find(_any)` -> `lookup` -> `lookup_with` -> twin first. `peek`
  (place.rs, submission.rs: copy planning) skips the twin and sees only the buffer's copy (I_Lim, not a GPU read).
- (c) as stated, not supported. KIT + CODE: the 27 MB part's protection 0x8404 = PAGE_READWRITE | PAGE_WRITECOMBINE | 0x8000
  (one of the GPU-execute values; memclass/MEM-A25 counts it read-only by name). The descriptor heap is 38 MiB = 1,245,184 x
  32 B (log L89 `views past it read a null slot count=1245184`), but the log gives no offset for it. GUESS: it sits in the wc
  part (47 MB, WC, GPU read-write: the kit's kind for GPU-visible descriptor heaps). At [0, 38 MB) it would span three parts with
  three protections. The new line settles it.
- So run 4 MEASURED the `ro` twin of the 27 MB part WITH placement: sync 20/frame, ~925 x 4 KiB = 3.6 MB, 1.1 ms; `refreshed
  from the heap` 4-5 copies 6.27 MB (run 2, nothing placed: ~9 copies 6.5 MB). The old copy's refresh fell ~0.2 MB while the
  sync added 3.6 MB: the twin copies MORE than it saves (MEASURED totals; GUESS on why). CODE: a sync copies every written 4 KiB
  part of a USED 2 MiB chunk. Chunk 5 includes the unplaced 1 MB part (0x1404, WC GPU-read-only), and a part rewritten at every
  submission is copied 20x a frame, while the old refresh copied only ranges draws asked for.

### 11.2 The change (454352e21; VICTORY_HEAP_TWIN off = unchanged: every new site sits behind the mode load)
- `heap_twin::part_cached` (the lookups' site, called from `shadow::twin_part`, gated by `asks_parts(mode)` = ro/1) counts
  EVERY ask: answered by the twin (count, MB asked), or not answered (inside one part of a class not taken / across a part's
  or the heap's edge). `placed since the start N (MB)` is cumulative.
- Sync copies only the placed spans (`Twin::spans`, `clip`), and counts what it left out. A new placement (`Twin::cover`) sets
  its chunks' askings to 0, so bytes left out earlier reach the card at its first sync. CP-A25/WT-A19 KEPT: the card reads the
  twin only through placed buffers, each over exactly its recorded span (test + MC). LD-A1/MEM-A29/A30: unchanged (`ro` =
  gpu-ro parts only). MEM-A16: unchanged.
- `kernel askings touching the heap N (ms), of which over descriptor heaps D (ms)`; each shader-visible descriptor heap in the
  heap gets one line: `VICTORY_HEAP_TWIN: a shader-visible descriptor heap in the heap offset=.. kib=.. parts=<offset+KiB class>`.
- Reachability, rig config (my-settings-twin-ro.txt; defaults as s10.1): VICTORY_HEAP_TWIN=ro (default 0) -> `asks_parts(Ro)`
  -> `shadow::find` -> `lookup` -> `lookup_with` -> `twin_part` -> `part_cached` -> `Served`. Positive control in the SHIPPING
  config: `lookups answered by the twin` > 0 per frame once `placed since the start` >= 1.
- Tests (`cargo test -p victory-gpu --lib heap_twin`): 17/0. New: `every_lookup_inside_a_placed_part_is_counted_not_only_the_
  first` (rig mode reaches the site; count/off do not; 3 asks -> made 1, served 3; class/edge misses), `written_runs_are_cut_to_
  the_placed_spans`, `a_sync_copies_only_placed_bytes_and_a_later_placement_gets_what_was_left_out`. Must-fails, each applied
  -> test FAILED -> restored (cmp identical): MA served counted only when the part is made (run 4's counter) -> left 1 right 3;
  MB no clip; MC cover keeps the askings; MD only mode 1 asks parts. (A first MA variant still counted the cached path and
  PASSED: not a valid mutation; redone.)
- QUOTED: - 23:23 CHECK build-heap-twin 454352e21 vs base 2ce1ceff0: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0
  (NO TESTS RAN); unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 94/0; inplace 9/0; replan 23/0; lock 119/0; ladder 0/0
  (NO TESTS RAN); smoke 327/0; foxcopyup 0/0 (NO TESTS RAN); cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN);
  blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); lowroom 0/0 (NO TESTS RAN); inorder 0/0 (NO TESTS RAN);
  refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 0/0 (NO TESTS RAN); NO NEW FAILURES; log
  check-logs\20261204-231731-build-heap-twin.log (heap_twin is in no group: the 17/0 above was run directly).

### 11.3 What the next run reads (same rig + settings as run 4, exe e4392f68; VICTORY_LOG already has heap_twin=info)
1. Once, at load: `VICTORY_HEAP_TWIN: a shader-visible descriptor heap in the heap offset=<..> kib=38912 parts=<..>` -> (c):
   which part(s) hold the descriptor heap.
2. Frame line, in world: `placed since the start 1 (27.0 MB)` (or 2 if the 1 MB part is asked too). The positive control is
   `lookups answered by the twin X (Y MB asked)`: X > 0 = the GPU reads the twin. X = 0 with placed >= 1 = the twin is pure
   cost (the part was asked once at load, e.g. a root view), so drop it.
3. `not answered: of a class not taken A (MB), across a part's edge B (MB)` -> B = asks spanning the 174 MB buffer / several
   parts (served by the old copy).
4. `4 KiB parts copied N (MB), left out (outside placed parts) L, .. ms`: N + L ~ run 4's ~925. L = what run 4 copied for
   nothing; the sync ms should fall with N.
5. `kernel askings touching the heap K (ms), of which over descriptor heaps D (ms)` -> whether run 4's ~3.4 ms is descriptor-
   heap tracking (then the next lever is guard bits for the descriptor heap's range, I_Lim) or the old copy's refreshes.
6. Frame/preparing/copies vs run 4 (33.5 ms @ ~4300 draws) and off 163141 (32.4 @ ~4000); picture/canary as before.
Decision: if X > 0 and N falls to the part's real writes, keep `ro` and look at D. If X ~ 0, `ro` of this part is overhead:
the prize is the 147 MB wc + noncoherent (`refreshed from the heap` ~6.3 MB/frame), which only mode 1 places (BREAKS LD-A1:
the user's sign-off).

### 11.4 Limits (labelled)
- Where the descriptor heap lies: U_Lim until line 1 is read.
- A root view (len 1) inside the 27 MB part gets the part's copy, which ends at the part's end (it used to end at the 174 MB
  buffer's end). A shader reading past the part reads unsynced twin bytes of the wc part: possible wrong picture, not counted
  (U_Lim; present since 42c63de41).
- No independent review of 42c63de41 or 454352e21 (CONDUCTOR 6). No game run; nothing on the card verified.
- C: had 9.3 GB free at 23:23 (below the 20 GB floor; not from this work: one 15 MB exe added).
