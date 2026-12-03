# ZEROCOPY-NEXT: the next buildable zero-copy step for MAX (2026-11-30, design only)

What I did: read and design only. No build, no game, no push, no post.
Sources:
- ZEROCOPY-STATUS.md and MAX-WAVE1-CHECK.md.
- lxcky77's STAGE2-PULL-IN-PLACE.md (chezzuss/friend/lxcky77-zerocopy-stage2-design ece40e7d3) and the stage 1 branches (bae627057, 203cb8780, 69211a347).
- MAX-ZEROCOPY0.md / MAX-ZEROCOPY-1.md (friend/max-gdkx-findings), MAX-UNIFIEDBACK-1.md, WORKBOARD.
- The 19:47 run log (rel045-dev2-check ...\20261130-194708-...\victory.log).

Code lines are from `W\build-rel045-dev2` (rel/0.4.5-dev.2, 0fc0bc66b). S/ = crates\victory-gpu\src\.
Kit: GDKX 10.0.26100.9661 at [kit-docs-root]/. All kit content below is in our own words.

Labels:
- KIT = what the console contract says.
- MEASURED = from a test or run of ours.
- DESIGN = my proposal, not yet tested.

## 1. Bottom line

- DESIGN. The step is **Z1 "land in place on the card"**: a new live switch `inplace_land`, default 0.
- Which copies: title buffers whose host copy is in the card's memory and whose pages are **view memory**. View memory means the title's physical pages, mapped through section views. Every GPU-writable class is included.
- What the card does: at the end of each flight, before the fence, a compute pass of ours writes the dwords the shaders changed straight into title memory. It writes through a heap opened on our own view of the section.
- What the CPU stops doing for those pieces: fetching them and merging them.
- MEASURED: view memory is where the stretch carrier lives. The 174 MB heap and its hot blocks are there. View memory was also ~2/3 of the landed pieces in 9d (644-650 of 931-941 went "through our view").
- DESIGN: the pass diffs against a **reference twin kept in the card's memory**. Only our sends and our landings change the twin, in queue order. So a host write can never pass as a shader write, which was A1's way to lose bytes. The stamp table is not needed either.
- Whole changed dwords are landed by 32-bit stores. FXC is enough; no dxc needed.
- Dwords that changed only in part are left to the CPU, byte-exact, and counted by kind (16-bit half / lone byte). That counter answers status unknown #2 in the same run.
- One game run judges it: the shop-front stretch spot, cap 256, `unified_back 0`, ABAB on `inplace_land`.

## 2. The contract (kit), and what the PC host can do

### 2a. When may the title's CPU rely on GPU writes, by protection class?
- KIT, all classes:
  - There is one memory and one copy of each byte. CPU and GPU share one virtual address space for graphics memory ([kit-ref:2ab7229e], introduction).
  - A GPU write is promised to the CPU only after the work has finished **and** the GPU caches holding the write have been written back. The end-of-pipe release does both, then writes the fence or label value ([kit-ref:3f277511], cache coherency).
  - With Signal2X the title picks the bottom-of-pipe flushes, none included ([kit-ref:01c00101]; [kit-ref:33332032]).
  - Submission boundaries flush nothing (our finding SY-1).
  - Before the fence, bytes under in-flight writes are unspecified (MEM-13). Bytes the GPU does not write keep what the CPU last stored.
- KIT, GPU-uncached (PAGE_GRAPHICS_NOCACHE: fence write-back and command memory): end-of-pipe writes bypass the GPU caches, so the CPU sees them as soon as they are made. Titles poll this memory ([kit-ref:2ab7229e], NOCACHE paragraph and type table).
- KIT, coherent ("onion", PAGE_GRAPHICS_COHERENT): GPU traffic snoops the CPU caches. After the GPU cache write-back, the CPU reads the GPU's bytes with no cache work of its own ([kit-ref:0238014e], coherence and access flags).
- KIT, write-combined ("garlic", 0x2404): the CPU's reads are uncached, so after the GPU write-back they see the GPU's bytes. The reads are slow, but they are legal (same whitepaper; [kit-ref:2ab7229e], descriptor heap section).
- KIT, cached non-coherent ("cached garlic", GPU read-write): the title flushes and invalidates its own CPU caches in 64-byte lines and gives one writer at a time. After that it may read GPU writes ([kit-ref:2ab7229e], cached garlic rules).
- KIT, GPU read-only (READONLY / EXECUTE_READ): the GPU never writes it, so there is nothing to see.
- KIT, no GPU bits: the GPU reaches these pages only through another mapping. All mappings of a page share its bytes and its cache mode ([kit-ref:0c95a724], remarks; [kit-ref:e9704767]).
- So (KIT): for every GPU-writable class, every byte the shaders changed must be in title memory by the time the fence or label is visible. Only gpu-ro may be skipped.
  - unified_back=1 skips wc/noncoherent pieces, which is outside this (memclass.rs:36-55 says the same).
  - Zero copy meets the contract by construction for every class.

### 2b. Can placed resources over title memory on the PC host honour it?
- KIT (the kit's own PC-D3D12 pages):
  - A heap opened from an existing address lives in system memory, is CPU-reachable and wraps an allocation ([kit-ref:c8c880df]).
  - Such heaps are only system-memory, cross-adapter heaps, meant for diagnostics ([kit-ref:ccdbce55]).
  - So on the PC, title memory always stays across PCIe from the card.
- MEASURED (stage 0, RTX 5080, driver 616.56, a3d274ad5):
  - `OpenExistingHeapFromAddress1` on a part of **our** whole-section view opens when all the part's pages are committed. That includes today's SEC_RESERVE pool.
  - A part that touches a never-committed page is refused (E_INVALIDARG), and so is the whole view.
  - Heap flags are 0x421: shared, cross-adapter, shader atomics.
  - A placed buffer needs ALLOW_CROSS_ADAPTER. Textures: row-major, one level only. Tile mappings into these heaps remove the device (S/inplace.rs:9-36).
  - GPU stores are seen by the CPU through the title's view after the fence.
  - The title's view can be protected, unmapped and remapped while the heap is open, even during a dispatch (13/13 steps).
  - Only our view's opened part is locked (error 87).
  - Speeds: in-order dword stores ~50 GB/s; scattered ~430 M/s.
  - Byte races: 16-bit stores are byte-exact against racing CPU stores (0 lost). GPU CAS is not atomic against CPU stores (~1 % lost). A plain read-modify-write loses 41-65 %.
- MEASURED (code), write-combined and cache modes:
  - The host drops write-combining and uncached from every title mapping (victory-hle\src\modules\xmem.rs:98-101). The opened heaps are custom heaps over write-back pages (S/inplace.rs:28-31).
  - So on the PC every class is cache-coherent between CPU and card. That is stronger than the console for wc and cached non-coherent memory.
  - The host can honour every class this way. It cannot make memory write-combined, and it does not need to.
- DESIGN:
  - Address-pinned heaps are not needed. The pass reaches title pages through UAV descriptors of the opened parts.
  - Shaders keep working in the card's copies, because in-place reads lose (MAX-ZEROCOPY-1: compute loads 18-39x slower). So the host honours the contract by keeping title memory up to date **in queue order, before the fence**. Z1 is that "land" half; stage 2 ("pull") is the other half.

### 2c. What must still be copied (after Z1)
- KIT / MEASURED: tiled textures. Host tiling differs, and imported heaps take row-major only.
- KIT: descriptor heaps, indirect args, fence and label words. They are translated records, and they stay ours.
- MEASURED: lone changed bytes. HLSL has no 8-bit store, so they go to the CPU. In Z1, half-changed dwords go to the CPU too, until a 16-bit path exists.
- MEASURED: private XMemVirtualAlloc memory (write-watched). While a heap is open on it, the title's free and protect calls fail with error 87 (B2/B3). It waits for Z2. Whether the 1277 MB WC pool at 0x948a00000 is private or view memory is **not checked**.
- DESIGN, still copied after Z1:
  - every copy in the PC's memory, the 4 MiB windows, EXACT and unaligned CBV twins;
  - copies *into* card copies (the title's CPU writes): those wait for Z3 (pull in place);
  - the twin refreshes, which are card-to-card copies only.

## 3. Z1: what goes in place first, and how

### 3a. Scope (exact)
- In (DESIGN): every compared, declared range of a **card copy** (`Shadow.card` Some, S/shadow.rs:290-323) whose 64 KiB piece lies in a page that a section view shows. Through our whole-section view that page is committed (S/inplace.rs:644-682 `beside`, 520-530 `pages_of`).
  - Both views count: `Cover::Run` and per-page `Cover::Scattered`.
  - The 174 MB heap is Scattered across sections (MAX-ZEROCOPY-1 §2), so per-page handling is required.
  - Classes: wc, noncoherent, coherent, cpu-only (the 185 MB placeholder whose parts hold the 174 MB heap), unknown.
- Out (DESIGN), each counted by reason:
  - gpu-ro (nothing to land) and uncached (fence and label words; stays on the CPU path);
  - private memory and holes;
  - picked, lazy and flight-capture ranges (`CardRange` flags, S/host.rs:3290-3308);
  - copies hit by `land_never` or `attr_skipped` (S/host.rs:3965, 3996);
  - copies that card steps' own copies write in that flight;
  - anything over budget.
- First in practice: the 174 MB heap's card copy (hot blocks 0x47ff0000 / 0x477a0000 / 0x47780000 / 0x48010000 / 0x48030000 / 0x47fc0000), then the mappable wc (1790 MB) and noncoherent (3977 MB) reservations' card copies.

### 3b. Switches (DESIGN)
- `inplace_land` / `VICTORY_INPLACE_LAND`: live, choices `0` (default, byte-identical path), `1`, `alt` (0/1 in 20 s halves).
  - It is named so that it does not collide with lxcky77's `zero_copy`.
  - Add it to perf.rs beside UNIFIED_BACK (S/perf.rs:931-936), ALL 86 -> 87 (S/perf.rs:1708), and the menu table (S/host/modmenu.rs:538-541).
- `VICTORY_INPLACE_LAND_MB`: launch setting, default 1024. It covers the twins in the card's memory plus the locked parts.

### 3c. Mechanism, per flight (DESIGN)
1. **Parts.** A cache keyed by (section, 2 MiB offset). Each entry opens `From::Part` on our whole-section view (S/inplace.rs:215-235, `beside` base + offset). If that is refused (uncommitted pages), it falls back to the single 64 KiB page.
   - Each part gets `place()` (S/inplace.rs:348-355) and one raw-buffer UAV slot in a shader-visible descriptor heap of ours (cap 2048 slots).
   - Each part holds an `Arc` of our whole view. `title_memory_section_gone` (S/inplace.rs:409-421, which today unmaps at once) must drop the section's parts through `crate::host::retire`, and unmap only when the last part is gone. This is the SectionView pattern at S/inplace.rs:306-330 and lxcky77's Arc'd whole view (stage 2 doc §3).
2. **Page map per copy.** For each 64 KiB page of a copy: its (slot, byte offset in the part), or "none".
   - It is a small GPU-readable buffer (`Host::shared_buffer`, S/host.rs:16474), rebuilt when a views generation counter moves. Bump that counter in `title_memory_view` (S/inplace.rs:425-440) and `views_gone` (445-474).
   - Each plan holds the `Arc` it recorded with.
3. **Twin.** A new `Card` field: a buffer in the card's memory of `card.size` (`Host::title_card_buffer`, S/host.rs:16884).
   - It is made next to `before` in `card_whole` (S/host.rs:8770-8791 -> `card_make_before`, S/shadow.rs:6880-6909).
   - It is (re)filled whole, card to twin, in the sync prelude of the first flight that uses it, or whenever it is marked stale. A flight run with the switch at 0 marks it stale, so `alt` needs no work in its off half.
   - The sync prelude is today made only when `dirty` is non-empty (S/host.rs:8960-8966). Make it also when a twin needs a fill.
4. **Twin follows every host write to the card side:**
   - In `record_sync`, after the rehash loop (S/host.rs:9022-9047) and before `Close` (9048): for twinned copies, copy the same piece runs card to twin.
     - The card goes NON_PIXEL_SHADER_RESOURCE -> COPY_SOURCE. The twin promotes from COMMON.
     - The rehash runs are exactly the pieces the sends touched; the compare already depends on that set being complete.
   - `from_writers` (S/host.rs:10853-10856): copy the same ranges card to twin for twinned destinations, before the `after` barrier.
5. **Land pass**, in `record_check` after the compare passes (S/host.rs:9115-9122), behind a UAV barrier:
   - (a) A compaction pass: one thread per compared piece of in-place ranges. It reads the `differs` flag and appends the piece to a list in the card's memory.
   - (b) `ExecuteIndirect` over the listed pieces. 256 groups per piece, one thread per dword (the measured layout, WAVE1 §3: 0.16-0.44 ms per 8 MiB dense).
   - (c) Results go to the card's memory: per piece, whole / half / lone dword counts and a "left" bit. One group-level atomic each. Then one `CopyBufferRegion` to a readback slice that lives as long as the plan (`CardPlan`, S/host.rs:3331-3350).
   - Without compaction, every declared piece's 256 groups would launch just to exit. That is ~0.4 ms per flight on the 174 MB heap alone, ~6 ms a frame at ~17 flights (DESIGN, extrapolated from the MEASURED rate of 0.018 ms per 32k empty groups in WAVE1 §3). So compaction is required.
6. **Per-dword rule** (DESIGN; the CPU's rule is `merge_piece`, S/shadow.rs:1532-1542). `c` = card, `r` = twin:

   ```
   if c == r: nothing
   m = changed-byte mask; twin[d] = c
   if m == 0xFFFFFFFF: title[d] = c (32-bit store through the part); staging[d] = c (the CPU side, GPU-writable custom L0 buffer, S/host.rs:3503); whole += 1
   else: piece.left = 1; half += (m == 0x0000FFFF || m == 0xFFFF0000); lone += otherwise
   ```

   - The pass never reads title memory.
   - Changed bytes of partial dwords stay in the card copy and the CPU side differs there, so the CPU merge finds exactly them.
   - Compile with `host::compile` (FXC, S/host.rs:2142).
7. **After the fence**, in `relay_card_back` (S/host.rs:9372-9500):
   - At 9404-9416, a piece of an in-place range counts as flagged only if its result has `left` set. Everything else is unchanged for it (fetch, `torn`, sent skips).
   - A fully landed piece gets the CPU landing's bookkeeping with no bytes moved:
     - push its pages, span and `(block, copy, false)` into `land::Notes`, as `piece_at` does at S/land.rs:793-806;
     - then `Notes::flush` (S/land.rs:649-676 -> `watch::landed_beside`, S/watch.rs:3376, and `Shadow::landed`).
     - Other copies and textures then re-take those blocks, and this copy's echo is filtered.
   - Left pieces of in-place copies are landed with **byte** stores of the changed bytes only, not the dword merge. A later flight's GPU dword store may hit the same dword at the same moment, and a byte store cannot undo it (in `land_card`, S/shadow.rs:7217-7281, or a mode flag of `land::piece`, S/land.rs:687).
   - The non-relay path `card_back` (S/host.rs:9934-10079) applies the same rule, or Z1 stays off without the relay.

### 3d. Build list, in order (one Opus session)
Must:
1. Switches and budget.
2. Part cache and slots, with the section-gone retire order.
3. Page map.
4. Twin: make, fill, stale, follow the sends.
5. Compaction pass, land pass and results readback.
6. Consumption in relay_card_back, with Notes and byte-store fallback.
7. The frame line (§5).
8. Tests:
   - WARP: whole dwords land; partial dwords are untouched and counted; twin == card; a send of title bytes for the same flight is never landed (the phantom test); title bytes beside are kept.
   - Unit: slot resolution for Scattered pages; budget refusal; section gone with a part open (drop order, no error 87).
   - Ignored 5080 test: 2,000 landings while a CPU thread stores the other dwords and the untouched bytes of partial dwords: 0 lost; 8 MiB dense time.
   - Registry: `perf` / `modmenu` / `registry` counts.

Cut if late:
- `from_writers` twin follow -> refuse in-place for that flight's from_writers destinations (counted).
- The 5080 timing case (reuse WAVE1 numbers).

Optional, same build (rule 2, stack): cherry-pick lxcky77's Task E (copyback-counters a2916bc71 + 1a694be59, 10/0/0, ~750 lines, mostly a new module), credited. Only if `host.rs` conflicts stay at the known switch counts. Otherwise skip it; §5's line already splits fetched from landed.

Suites, under BUILD-HOLD for `cargo build` only:
- victory-gpu filters `inplace`, `land`, `shadow`, `perf`, `modmenu`, `registry`, plus the new tests.
- The full victory-shader suite waits for a gap with no queued runs.

## 4. Coexistence with lxcky77's branches

- Don't wait, and don't merge.
  - Their stage 1 sits on 0153d5750 (titlewins), which is not in dev2: 7,613 lines over 18 files.
  - Their pass still has A1 (CAS loses CPU bytes, P0).
  - Their private path has B2 and B3 (P0).
  - The fixes are in their files and blocked on them.
- Port ideas, with credit ("after lxcky77's zero-copy stage 1/2 design", in the commit and in CREDITS):
  - parts on our section view through `From::Part` (Task B);
  - landing at the flight's end, before the fence, with an indirect dispatch (Task C, 0e5e09035);
  - the Arc'd whole view with retire (stage 2 doc §3).
- Not ported: the CAS pass, the private path, `VICTORY_POOL_COMMIT` (B5: not needed), the stamp table (the twin makes it unnecessary for Z1).
- The masked-store rule, the one-thread-per-dword layout and the results kept on the card come from MAX's Wave 1 check (MEASURED).
- No file collides:
  - new module `S/host/inplace_land.rs`;
  - small hooks in inplace.rs, shadow.rs, host.rs and land.rs of our tree;
  - switch `inplace_land`, not `zero_copy`.
- Tell the friend through the user:
  - Z1 occupies `inplace_land`;
  - the twin in the card's memory replaces their `held` in PC memory and the stamps for queue-ordered landing;
  - their stage 2 doc should build on the twin (its §4B "phantom write" case goes away).
- Compare their Wave 2 with Z1 on the same harness when it lands. Keep whichever is clean.

## 5. Proof that bytes stopped being copied (DESIGN)

New frame line, target `victory_gpu::host`, beside `memclass::line` (S/host.rs:15515) and `log_from_writers` (S/host.rs:7089):

```
land in place per frame (inplace_land=1, budget 1024 MB): P pieces flagged in place, L landed on the card (M MB in W whole dwords),
left to the CPU: K pieces (half H, lone-byte B dwords); fetched for the CPU F pieces (G MB); not in place: N pieces
(private a, holes b, host refused c, budget d, card steps e, from_writers f); parts p (q MB locked, 2 MiB r / 64 KiB s), twins t (u MB on the card)
```

- Bytes no longer copied = drop in `G` and in the frame line's "copying back X ms Y MB", ON against OFF, at matched draws.
- Expected: `L x 64 KiB` ≈ the drop in the fetch.
- Cross-check with the relay line ("waited A ms for fetches", "landing in all B ms").
- `W / (W + H + B)` is the changed-dword-class share. It decides Z2's 16-bit / lone-byte work.
- Per class: add in-place bytes per memclass to the same line (`memclass::pieces`, S/memclass.rs:248-277), so wc and noncoherent show up by name.

## 6. Picture risk (DESIGN unless marked)

1. **Phantom landing.** A host write into a card side that the twin missed would be landed as a shader write, over newer title bytes, and look like stretch.
   - Guard: the twin follows every rehash run and `from_writers`; card steps' destinations are refused; the WARP phantom test.
   - Watch for: spikes or stretched meshes in ON phases only.
2. **GPU wins in queue order.**
   - A whole dword the shader changed beats a title CPU write to that dword made after the put. The CPU path's skips let the title win.
   - On the console the later write wins.
   - MEASURED (9h, 13:35): title_wins v2 found 0 landed pieces with a post-put title write at the stretch spot. Rare there.
3. **Earlier-flight CPU landing against a later flight's pass on one dword.** Handled by byte stores on left pieces. What remains is a race on the same byte only.
4. **The title remaps a view between record and GPU run.** The pass writes the old section page. On the console that would be a title race (KIT: CPU remaps are synchronous; AL-3).
5. **Freeing a section with a part open.** Device removal or error 87 if the retire order is wrong. Covered by a unit test; watch for warnings.
6. **Memory.**
   - Locked RAM = the opened parts (MEASURED: exactly their pages).
   - Twins add ~174 MB+ in the card's memory and count against the 97 % room rule (scout #4242 notes 16 GB pressure with FG).
7. **Undeclared shader writes in a piece** are taken into the twin by a whole fill and never landed. Today they land "the next time a declared range holds the piece". An edge case.
8. **Stretch.**
   - Z1 moves landings of view-memory copies onto the GPU timeline and removes reference-drift diffs.
   - It does not change when *readers* (other copies, textures) take title memory: they still snapshot at prep.
   - If the shop-front stretch flips with `inplace_land` as it did with `unified_back`, landing was the carrier. If not, the readers are, and Z3 is next.

## 7. The run that judges Z1 (one launch, about 6 min)

Pre-run checklist:
1. Latest baseline: the step's exe = current release line plus Z1 (plus Task E if it merged clean), as a fresh byte copy.
2. A substantial batch: Z1 plus counters (plus E).
3. No tester recipe supersedes it (scout 1945 and SCOUT-INTEL have no zero-copy fix).
4. The answer comes from the lines in §5 plus the eye, within ~4 min.

Setup:
- Exe: the build above.
- Settings: `VICTORY_LATE_WAIT_LISTS=256`, `UNIFIED_BACK=0` (the contract-safe baseline that stretches at this spot), `TABLE_SAME=0`, `FRAMEGEN=0`, `STRETCH_ROUTE=0`.
- Cache: warm, from a copy of the library stored without the FG plugin (cache-0.4.5-good-fgoff or cache-max-batch11-fg0), so the BAD state stays out.

Scene: the shop-front stretch spot (-2029.14, -5326.99, 5.98), clock 12, through ab.py as in the batch 11 judging. This is the scene where the stretch flips live with the switch (16:32).

Phases: ABAB x4 at 25 s on `inplace_land` 0/1, gameplay camera held. Each phase needs at least 6 frame lines.

Look at, per phase:
- The user's eye: NPC and face stretch, spikes, sparkle, flicker, black patches.
- `indirect mesh largest group count` (healthy ≤ ~425).
- §5's line: landed MB, left share, half/lone, refusals.
- The frame line: copying back ms and MB, "on the GPU".
- The relay line: fetch waits.
- ab.py: ms/frame at matched draws.
- Warnings: "not opened in place", error 87, device removed.

Verdicts:
- Pass: ON copies back clearly less (fetched MB down by about the landed MB; copy-back at least -1 ms), the picture is equal or better, indirect stays healthy, and GPU time is up by at most ~1.5 ms.
- STOP-RUN at once: any new artefact in an ON phase, device removal, error-87 or refusal storms, or frame time +3 ms or more.
- Stretch: record the verdict either way. ON clean while OFF stretched means landing was the carrier.
- Close the run once both questions are answered (STOP-RUN file).

Not in this run: the cold prison-scene face stretch. It lasts once started, so it needs its own cold launch with `inplace_land=1` from the start. That is the next run if Z1 passes.

Estimate (DESIGN, not measured): if at least half of the view pieces land whole, copy-back drops by ~2-4 ms from ~9-10 ms at `unified_back 0`. If half and lone dwords dominate, the drop is ~0, and Z2's 16-bit and byte list become the lever.

## 8. The two steps after Z1

**Z2: partial dwords and private memory.**
- Half-changed dwords: 16-bit stores (SM 6.2), with DXIL pre-built by the SDK's dxc into the tree. MEASURED: 0 lost; isolated halves only, because the in-order 16-bit cliff is 47 M/s.
- Lone bytes: an (offset, value, mask) list from the pass, applied by CPU byte stores with no piece fetch.
- Private XMemVirtualAlloc memory in place, with a synchronous drain of open parts before the title's VirtualFree or VirtualProtect (fixes B2/B3 by design). Writes are declared through Notes, since the write watch misses GPU writes.

**Z3: pull in place (lxcky77's stage 2, updated).**
- In the sync prelude, `CopyBufferRegion` copies dirty runs of 4 KiB or more from the opened parts into card copies and twins. This replaces `copy_mapped` + `send::take`.
- Guard: a wait on `line.pulling` before CPU Step::Copy / Placed / Run writes, as in the design's §4A.
- With Z1 this makes every reader take title memory in queue order: the console's single copy, and the fix for stale readers. Judge it on the cold prison-scene face stretch at 256.

## 9. What Z1 answers and what it leaves

- Answers:
  - the whole / half / lone share in the hot blocks;
  - copy-back bytes and ms removed per frame, measured in game;
  - the GPU cost of a queue-ordered landing;
  - whether the shop-front stretch is a landing problem.
- Leaves:
  - whether the 1277 MB WC pool is private (a one-line log of the XMemVirtualAlloc kind at victory-hle\src\modules\xmem.rs:230-243 can ride along in Z1);
  - the GPU writer of the hot blocks;
  - the cold-launch face stretch;
  - lxcky77's Wave 2 timing.

## REFUTE (independent, 2026-11-30; read only, no build, no game)

Read: this file, ZEROCOPY-STATUS.md, MAX-WAVE1-CHECK.md, source in `W\build-rel045-dev2` (S/ as above), the 19:47 run log (L/ = `W\rel045-dev2-check\Mangrove-0.4.5-dev.1\bvh-runs\20261130-194708-mangrove-series-s-play\victory.log`; that run had `unified_back=1`, not the judge config).
Kit checked by me, GDKX 10.0.26100.9661. The real kit root has one more folder than §0 says: `[kit-docs-root]/` (K/ below).

### Objections

**R1. HOLDS (P0). The pass stores into title memory and into the CPU side (`staging`) with no lock, and CPU code compares those two.**
- MEASURED (code): today both are changed only under the copy's `merging` lock. `land_card` takes it for reading (S/shadow.rs:7222), `merge_under_writes` and `placed_copy` for writing (S/shadow.rs:5934, 6824). The safety notes say nothing else writes the reference meanwhile (S/shadow.rs:5967-5972, 6094-6097).
- DESIGN fault a: `merge_under_writes` compares title memory with the CPU side for pages the title wrote, while flights are in the air (S/shadow.rs:5845-5869). Step 6 makes two GPU stores per dword (title, staging) that reach PC memory at different moments. In between, the compare sees a difference the title never made and sends it up as a title write. A later flight's shader write to that dword is then overwritten on the card by a stale value.
- MEASURED exposure: 39 pages a frame are compared this way at the judge scene, 0 changed runs today (L/:17305).
- DESIGN fault b: a left piece is merged on the CPU from a fetch (`merge_piece`, S/shadow.rs:1532-1542: bytes differ where fetched != CPU side). A later flight's pass stores into the same CPU side between that fetch and the merge. The merge then takes the newer CPU side for "old", and puts the older fetched bytes into title memory over what the later pass landed. Title memory ends one flight old; other copies re-take it (Notes) and their shaders read old bytes. That is the stretch class.
- §3c step 7's byte stores cover only the title side of fault b, not the compare and not the write-back of the CPU side. §6 risk 3 ("same byte only") is too optimistic.
- MEASURED: lists in the air peak 102, most 143 (L/:17293); 287.5 pieces fetched a frame, 1.12 already not what their flight ended with (L/:17298). The window is real.

**R2. HOLDS. One partial dword makes the whole 64 KiB piece "left", so the fetch is not saved.**
- DESIGN (§3c 6-7): a piece is fetched and merged on the CPU if its `left` bit is set.
- A dword counts as whole only if all four bytes changed. A float that keeps its sign and exponent byte, a counter, an index: all partial. Even for unrelated random values about 1.6 % of changed dwords keep one byte; with 1,000 changed dwords in a piece the chance of no partial one is about 0.
- So nearly every dense piece is landed twice (GPU whole dwords, CPU fetch and merge), and copy-back does not drop. §7's estimate admits "~0" if partials dominate; one per piece is enough.
- The share is not measured (STATUS unknown #2). A CPU counter in `merge_piece` gives it with no new mechanism.

**R3. HOLDS (medium). The twin misses host writes to the card side.**
- MEASURED (code): the title's buffer copies are done on the card in the destination copy, and only the CPU side takes the bytes; nothing is sent (S/host/place.rs:14-32; `placed_copy`, S/shadow.rs:6818-6833). §3c step 4 follows only rehash runs and `from_writers`.
- So every placed copy differs from the twin and is landed as a shader write: 18.6 copies, 85.4 KB a frame (L/:17299). Values are right, but the whole/half/lone counts are polluted and those pieces go "left".
- DESIGN: a flight refused in place (card steps, `from_writers` when cut) leaves the twin behind with no stale mark. The next in-place flight lands those bytes as shader writes, possibly over newer title bytes (phantom landing, §6 risk 1). §3c only marks stale for the switch at 0.
- Overlapping declared ranges (about 6,000 a frame, views of the whole heap; L/ unified memory line) put one piece in the list many times. Harmless for values, but counts double.

**R4. HOLDS (minor, needs a counter). Remap or free while the pass is queued.**
- MEASURED (code): `beside` is valid only while the caller holds `title_memory_reading` (S/inplace.rs:644-651). A remap waits only for those CPU readers (S/watch.rs:6019-6040). A queued GPU pass holds nothing.
- The pass writes the physical page it resolved at record time. If the runtime has handed that page to another allocation, shader bytes land in unrelated title memory. Today's CPU landing resolves the address when it lands and skips unmapped memory (S/shadow.rs:7268-7269).
- KIT: on the console this is a title race only if the title frees before its fence. The host runs up to 143 lists late, so a title that frees by frame count can hit it here and not there. §6 risk 4 states it and adds no guard.

**R5. HOLDS. Too large for one session.**
- §3d touches the send prelude, the compare list, the relay and non-relay landings, `land.rs`, the section-gone order, two new shaders with ExecuteIndirect, a new descriptor heap, and WARP plus card tests.
- MEASURED: the friend's same scope (Tasks A+B+C) arrived with 12 defects and 8 failing tests (MAX-WAVE1-CHECK §1, §5).

**R6. HOLDS (minor). Counts and budgets.**
- 2048 slots: if 2 MiB parts are refused (one uncommitted page in the part is enough, S/inplace.rs:9-36 and §2b), the 174 MB heap alone needs about 2,784 pages of 64 KiB. Opening cost at that count is not measured.
- Locked bytes come back only after the retire lag of 64 submissions (defect B1, WAVE1 §5); the budget must not count on them sooner.
- MEASURED: 1,066 MB of PC memory available in this run (L/ entry burst line). Locked parts cannot be trimmed.
- Small: `log_from_writers` is at S/host.rs:5739, not 7089.

**R7. FAILS. A kit rule broken.**
- KIT: GPU writes are promised to the CPU only after the work and the cache write-back, done by the end-of-pipe release ahead of the fence write; bottom of pipe alone promises nothing about memory ([kit-ref:3f277511], pipelining and cache coherency sections). Landing before the fence meets it.
- KIT: class table and the uncached, coherent and cached-noncoherent rules are as §2a says ([kit-ref:2ab7229e]).
- KIT: heaps on existing memory are system-memory, cross-adapter, meant for diagnostics ([kit-ref:ccdbce55]; [kit-ref:c8c880df]). §2b reads it right.

**R8. FAILS. Host D3D12 limits.**
- MEASURED: parts open on our view, 64 KiB aligned, placed buffers with cross-adapter plus unordered access are taken, overlapping parts are allowed (S/inplace.rs:9-36, 348-355; stage 0 on the 5080).
- Write-combined reads: the host drops write-combining from title mappings (victory-hle\src\modules\xmem.rs:98-101), and the pass never reads title memory.
- Driver refusal falls back to the CPU path per page. Only driver 616.56 is measured; keep the refusal count in the frame line.
- FXC cs_5_1 can index a descriptor array and do 32-bit stores; indirect dispatch already exists in the friend's Task C.

**R9. FAILS, with a gate. Masked store / compare-and-swap.**
- The pass does plain 32-bit stores of fully changed dwords and no read of title memory, which is the rule that lost 0 (WAVE1 §2).
- That 0 was measured in the old layout. WAVE1 §2 asks to race the one-thread-per-dword layout again. The 5080 race test must be a gate before any game run, never "cut if late".

**R10. FAILS at this scene. A later title write to a dword the pass lands.**
- MEASURED: 10.1-13.1 landed runs a frame lie over bytes given after the landing flight was sent, but 0.0 of them into the landing copy itself (L/:17266, 17306). The other copies are the reader problem (Z3).
- KIT: bytes under in-flight writes are unspecified before the fence. Keep a counter; that run was `unified_back=1`.

**R11. FAILS. Ray tracing.**
- Readers (BVH builds, draws) still read card copies; Z1 adds no reader path. Only the twins' card memory competes with it.

### Must change before build

1. One owner per piece. A piece with a CPU merge pending, or in a page `merge_under_writes` may compare, must not get GPU stores into title memory or the CPU side; or the CPU compares must stop using the CPU side for in-place pieces. Design this hand-over in queue order (for example a per-piece "CPU owns" bit kept on the card) and have it refuted again.
2. No piece fetch for partial dwords: the pass writes them out as a short list (offset, value, mask) with the results, or the step lands nothing until the share is known.
3. Measure first, with no stores: twin plus pass in count-only mode (whole / half / lone dwords, pieces with no partial dword, parts opened 2 MiB / 64 KiB, refusals). No picture risk; it can ride in any batch.
4. The twin follows placed copies, and any flight not landed in place marks its pieces stale and refills those pieces only.
5. Count plans whose views changed before their fence; decide on a settle at unmap from that number.
6. The 5080 race test in the real layout is a gate. Dedupe pieces in the list.
7. Split the build: (a) parts, slots, section-gone order with tests; (b) twin and count-only pass; (c) stores, after 1 and 2.

### Verdict

REDESIGN: keep parts, twin and pass layout; build the count-only pass now; redo steps 6-7 (who owns a piece, partial dwords) before any store reaches title memory.

## BUILT (count only) — 2026-11-30, branch max/zerocopy-z1 (from rel/0.4.5-dev.2 07b6932e7), worktree W\build-zerocopy

What was built: parts (a) and (b) of "Must change before build" item 7, in count-only mode (item 3), with items 4 and 5. Nothing in this build stores into title memory or into a copy's CPU side. No game run, no push.
S/ = crates\victory-gpu\src\ of build-zerocopy. Line numbers are at the (b) commit.

### Switches
- `inplace_land` / `VICTORY_INPLACE_LAND`, live: `0` (default), `count`, `alt` (0 and count in 20 s halves). `1` (and `on`/`true`) is refused with a warning, from the launch variable, the menu and the control port ("inplace_land=1 (stores into title memory) is kept for the storing step and not built: refused; use count"). S/perf.rs:975-994 (switch), 996-1006 (`RESERVED`, `reserved`), 43-49 (launch refusal) and 84-87 (`set` refusal), ALL 86 -> 87 (S/perf.rs:1751, entry :1838); menu table 106 -> 107 (S/host/modmenu.rs:543) and its refusal (S/host/modmenu.rs:718-726); release launchers must not set it (S/release_defaults.rs:109, OLD_PATH 18 -> 19).
- `VICTORY_INPLACE_LAND_MB`, launch, default 1024: twins (card memory) plus locked parts (PC memory) together; half under memory pressure, none while the PC's commit is critical (after lxcky77's part budget). S/host/inplace_land.rs:196-223.

### Hooks (file:line)
- With the switch at 0 from launch every hook returns at once (`inplace_land::active()` false: switch 0, no twin, no part): same lists, same bytes, same landings as 07b6932e7. Added work at 0: one atomic add per view mapped or forgotten, two atomic loads per section gone, one switch read per CPU merge.
- (a) parts: S/host/inplace_land/parts.rs (cache keyed by (section, 2 MiB offset), fallback to the one 64 KiB page, refusals kept per section, cut at the section's end, 4 openings per plan, `census` at :162).
- (a) section gone: S/inplace.rs:409-435 `title_memory_section_gone`: the section's parts come back from `inplace_land::section_gone` (S/host/inplace_land/parts.rs:152) and go through `crate::host::retire((parts, SectionView(base)))`, parts first, our view after; with none open the view is unmapped at once, as before.
- (a) views generation: S/inplace.rs:437-444 (`VIEWS_GENERATION`), bumped in `title_memory_view` (:514) and `views_gone` (:537); removals logged (last 4096, only while in use) for the precise check (`views_removed_over`, :455). Page lookup under one read lock `page_sections` (:469); our whole view `whole_of` (:484), `whole_is` (:498).
- (b) twin slot: S/shadow.rs:323-325 (`Card::land`), accessors S/shadow.rs:6883-6899, test constructor S/shadow.rs:7211.
- (b) plan, per counted flight: S/host.rs:8985-8988 in `card_record` (`inplace_land::plan_for`, S/host/inplace_land.rs:1320; `plan` :1075).
- (b) twin copies (fill whole, stale pieces, sends followed) as a list of ours right after the sync list, under the queue's order: S/host.rs:9185-9187 (sequential path) and 9284-9286 (overlapped path); `send_follow` S/host/inplace_land.rs:1340.
- (b) placed copies, card steps, copies from writers of the flight: collected at S/host.rs:11319-11321 (`inplace_land::written`, S/host/inplace_land.rs:706), passed through `card_before`/`card_take` (S/host.rs:8698-8714, 8763-8778; marked stale when there is no plan); their pieces are not counted and are refilled before the next counted flight. Card steps' destinations: S/host/card_steps.rs:1459-1464.
- (b) flight not counted (`alt` off half, switch back at 0 with twins left): `mark_off` (S/host/inplace_land.rs:753) marks every piece the flight may change (declared ranges, sends, own copies) stale; only those are refilled.
- (b) count pass: S/host.rs:9153-9156 in `record_check`, behind the compare (`LandPlan::record_count`, S/host/inplace_land.rs:871; shaders `COUNT_PASS` :229 and `PLAN_PASSES` :272, FXC cs_5_1).
- (b) fence seen: S/host.rs:9422-9426 (`relay_card_back`), 9992-9994 (`card_back`).
- (b) results read: S/host.rs:9340-9346 in `card_done` (`LandPlan::done`, S/host/inplace_land.rs:965).
- CPU cross-check: S/shadow.rs:1536-1542 (`merge_piece`) and S/land.rs:754-770 (`piece_at`, the landing the relay uses: `merge_piece` alone is not on the default path).
- Frame line: S/host.rs:15576 (target `victory_gpu::host`, beside the memclass line).

### What the pass does (DESIGN, as built)
1. Twin per card copy in scope: made at the first counted flight that declares the copy, if part of it is view memory, it is compared on the card, not all gpu-ro/uncached, and it fits the budget. Filled whole card -> twin after that flight's sync list.
2. Pieces in scope: compared, under a range that is not picked/lazy/captured, view memory, not uncached nor all gpu-ro, not attr_skip, not written by the flight's own copies, twin present. Each piece once per plan; all of its compare dwords (any range) are its entries, so a flag under any range lists it.
3. After the compare, in the check list: clear; compaction (one thread per entry, a per-piece flag dedupes, appends an indirect record); ExecuteIndirect (record = 4 root constants, the card side as root SRV, the twin as root UAV, Dispatch of dwords/64 groups; the runtime takes the root arguments only in root-parameter order: MEASURED on WARP); count (one thread per dword: whole / half / lone, twin takes the card's dword); sum; one 48-byte copy of the plan's totals plus two timestamps to PC memory.
4. After the fence, in `card_done`: totals, a CPU listing of the same compare (must equal the GPU's: "GPU/CPU listed mismatch"), out-of-scope pieces the compare flagged, views moved between record and fence.
5. Parts: for the pieces in scope, the 2 MiB part (else the page) is opened on our view of the section and a buffer placed on it; never written; slots counted against 2048 (no descriptor heap made).

### Cut or changed (the smaller safe thing)
- No GPU page map buffer and no descriptor heap: count-only writes nothing through parts, so the page map is a CPU lookup per plan under one read lock, and slots are only counted against 2048.
- Placed copies, card steps and copies from writers are not mirrored into the twin at their place in the flight: their pieces are left out of that flight's count (by reason) and refilled card -> twin before the next counted flight. Shader writes in such a piece in that flight are not counted.
- `from_writers` twin follow: as above (refused for that flight, counted as "from_writers"), the design's "cut if late".
- `land_never` (a test-only env) is not looked at; attr_skip pieces are out of scope.
- A 2 MiB part the host refused is not asked again while its section lives (pages committed later still get 64 KiB parts).
- The CPU cross-check counts every CPU merge (card and PC copies, all classes); "view memory" there is the landing's own `beside` view. Compare class shares (whole %), not absolute counts.
- Known gaps: shader writes to undeclared parts of a twinned copy are not seen until the piece is refilled (design risk 7); a placed copy in a submission with no card plan, published by the splitting sender after an older plan was recorded, could be refilled one flight early (rare: such a submission declares its placed copy, so it has a plan).

### The exact log line
```
land in place per frame (count only; inplace_land={count|alt (now ..)}, budget {MB} MB): {P} pieces flagged in scope of {D} declared in scope, changed dwords whole {W} / half {H} / lone {L} (whole {W%}%), pieces with no partial dword {C} ({CMB} MB: what a storing step could save), flagged but equal to the twin {E}, GPU/CPU listed mismatch in {X} plans; out of scope, flagged/declared pieces: {not view memory a/b, class .., picked .., lazy .., capture .., not compared .., attr_skip .., placed copy .., card steps .., from_writers .., no twin .., no room ..}; parts {p2} of 2 MiB + {p64} of 64 KiB open ({lockedMB} MB locked; slots over 2048: {s}), refused by the host {r2} of 2 MiB / {r64} of 64 KiB, over budget {rb}, waiting {rw}, pages with a part {pp}; twins {t} ({tMB} MB on the card; made {m}, refused {r}; filled {f} MB, refilled {rf} MB, followed sends {sf} MB); plans {n} counted, {o} off, {k} with no kit, views moved before the fence in {g} ({gt} touched their pages); pass on the card {ms} ms; CPU merges (cross-check): {cp} pieces ({cv} view memory), whole {cw} / half {ch} / lone {cl} (whole {cw%}%), no partial dword {cc} ({ccMB} MB)
```
Per-frame values; out-of-scope reasons print only when non-zero. It prints only while the switch is not 0 or twins/parts are left.

### Tests (WARP, `cargo test -p victory-gpu --lib`)
MEASURED (software adapter, this PC), `cargo test -p victory-gpu --lib -- inplace land perf modmenu registry release_defaults` on the (b) commit: 130 run, **126 passed, 1 failed, 3 ignored**.
- By filter (they overlap): inplace 21 passed / 0 failed / 2 ignored; land 60 / 0 / 1; perf 11 / 0 / 0; modmenu 48 / 0 / 0; registry 1 / 0 / 0; release_defaults 1 / 1 / 0.
- The 1 failure is not from this work: `release_defaults::the_release_launchers_start_with_the_release_defaults` wants 256 lists in every release launcher, and Play-mangrove-16gb.cmd sets `VICTORY_LATE_WAIT_LISTS=32` (line 79) at 07b6932e7 already; no launcher is touched here.
- New tests, 12 passed / 0 failed:
  - WARP count: `host::inplace_land::tests::warp_the_count_takes_whole_half_and_lone_dwords_and_the_twin_takes_the_card` (crafted whole / low and high half / 1-, 2- and 3-byte lone; a flagged piece with no change; a changed piece not flagged; a piece under two compare dwords counted once: totals exactly [listed 5, whole 155, half 50, lone 12, clean 2, clean dwords 32768, equal 1]; twin == card for listed pieces, unchanged for the unflagged one; card side not written; CPU listing == GPU listing).
  - WARP through `plan`: `warp_a_send_and_a_placed_copy_are_never_counted_and_title_memory_stays` (twin filled whole; flight 1 counts [2, 10, 5, 0, 1, 16384, 0]; flight 2's send and placed copy not counted: [1, 3, 0, 0, 1, 16384, 0], the placed piece out as "placed copy"; flight 3 refills it and the twin equals the card side byte for byte; an off-half flight marks every piece for refill; title memory and the CPU side byte for byte as before; the frame line prints).
  - WARP parts through `plan`: `warp_parts_are_opened_never_written_and_go_before_our_view` (one 2 MiB part on our view of a committed section; title memory as before through the title's view and ours; section gone: our view stays while its part is retired, both gone after the retired are dropped, no error 87).
  - Part cache: `parts::tests::warp_scattered_pages_open_alone_where_two_mib_are_refused`, `warp_parts_over_the_budget_are_not_opened`, `warp_a_section_gone_with_a_part_open_gives_the_parts_before_the_view` (MEASURED: unmapping our view under an open part fails with 87, succeeds after), `warp_the_last_part_is_cut_at_the_sections_end`.
  - Pure: `the_ring_gives_runs_first_in_first_out_and_wraps`, `the_classes_are_the_count_passes`, `the_budget_holds_twins_and_parts_and_halves_under_pressure`, `a_piece_is_out_for_uncached_bytes_or_all_gpu_read_only`; registry: `perf::tests::inplace_land_is_registered_count_only_and_refuses_1`.
- The (a) commit alone: `-- inplace perf modmenu registry`: 70 passed / 0 failed / 2 ignored.
- Not run: the full victory-gpu and victory-shader suites, any card (5080) test, any game run.

### What a game run should show (DESIGN; this build has not run in game)
- Launcher line (a run copy of play-coolfox\Play-mangrove.cmd, after line 261, before `set "EXE=..."`): `set "VICTORY_INPLACE_LAND=count"` (optional: `set "VICTORY_INPLACE_LAND_MB=1024"`). Live instead: control port `set_switch inplace_land count` (or `alt` for 20 s halves), or the F8 menu.
- Same judge setup as section 7, but `VICTORY_INPLACE_LAND=count` from the start (count only: no picture change is possible by construction; the switch can also be set live).
- Within ~30 s: twins made ~1-5, "twins N (~174+ MB on the card)", "no kit" 0, "GPU/CPU listed mismatch in 0 plans", no warning "inplace_land: the count pass could not be made".
- The answers: whole share W/(W+H+L) and "pieces with no partial dword" (MB) against "pieces flagged in scope" (R2: if no-partial pieces are ~0, a storing step saves no fetch; the 16-bit / lone list of Z2 is the lever); parts 2 MiB vs 64 KiB and "refused by the host" (R6, driver 616.56); "views moved before the fence ... touched their pages" (R4/item 5: decides a settle at unmap); "pass on the card" ms (cost of the layout).
- Cross-check: CPU merges' whole % near the pass's whole % (different populations: same order of magnitude expected).
- Stop at once on: device removed, warnings with error 87, frame time +3 ms, "GPU/CPU listed mismatch" growing every frame.
- The memory: twins add their MB to the card (count against the 97 % room rule); parts lock up to the budget of PC memory (VICTORY_INPLACE_LAND_MB=256 if PC memory is tight).

## COUNT RUN (MEASURED, run 20261130-215509, exe 87d4c457, safe pair from launch, in the world, per frame)
- Trust: GPU/CPU listed mismatch 0 plans, no kit 0, no D3D12 error or device loss in the log. Pass on the card 0.43 ms.
- In scope: 4185 pieces declared, 885 flagged (21%), of those 300 equal to the twin (flag with no change).
- Changed dwords: whole 3.89 M / half 0.37 M / lone 0.74 M (whole 78%).
- Pieces with NO partial dword: 57 of 885 = 3.66 MB. A store that needs a wholly clean piece saves almost nothing. The stores must work per dword (or prove partial dwords safe), not per piece.
- Out of scope per frame (flagged/declared): not view memory 489/2493, class 121/431, lazy 59/714, no twin 4/170. More declared pieces are outside the scope than in it.
- Budget 1024 MB is too small: over budget 2032 parts, twins refused 182 (96 twins = 435 MB on the card, 76 MB locked in 37+39 parts). Host refused 0 parts.
- Extra card copies the twins cost per frame: refill 75 MB + followed sends 43 MB.
- Process working set 18.3 GB in the world (5.6 GB in the earlier dev.2 run): check whether count mode causes it.
