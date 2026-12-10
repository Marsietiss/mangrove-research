# HYBRID-PLACE-2: hybrid placement at the right granularity

Opus 5.5, 2026-12-06 20:0x-20:3x. Brief `notes\process\HYBRID-PLACE-2-BRIEF.md`. Worktree `W\build-hybrid-place2`, branch
`max/hybrid-place2` from integration 729103f48: CLEAN, nothing committed (see B.0). No game launched.
Labels: KIT (via docs\contracts rows, kit 10.0.26100.9661; the kit itself was not re-opened: every question below is answered by a
distilled row), CODE (worktree file:line at 729103f48), EXA (untrusted web text), MEASURED (run named), GUESS. Limits: H_Lim / I_Lim / U_Lim.

## STATUS IN ONE LINE
Part A DONE (below). Part B (the offset census) is WRITTEN BUT NOT APPLIED. The harness refused Edit/Write in `W\build-hybrid-place2` (OWNER rule:
it reads only the delegation message, which does not name the worktree; the brief file does). The user ruled at 20:12 that getting
around the harness through a shell or Python is not acceptable, so I did not apply it. The code and the exact edits are in
`notes\current\HYBRID-PLACE-2-partB\` (HUNKS.md + census_block.rs + census_tests.rs). It needs a continuation whose delegation message
names `W\build-hybrid-place2`, or the fix from HARNESS-OWN-1. Nothing is compiled, tested or queued.

---------------------------------------------------------------------------------------------------------------------------------
## Part A: is per-range placement legal, and can D3D12 express it?

### A.1 What the console lets the title assume (contracts)
| question | answer | rule |
|---|---|---|
| One placed buffer's GPU address range: contiguous? | Yes, as the title sees it: the CPU and the GPU share ONE virtual address space for graphics memory and there is one copy of each byte. A GPU address the title uses is its CPU address. Whatever the title can do with pointer arithmetic on the CPU, it may do on the GPU. | LD-A1 (G), CP-A14 (REF) |
| Which physical pages are behind it: does the title see that? | Only through its own calls. The same physical page may sit at several addresses (aliases, MEM-A16), and the GPU page tables may be changed at **64 KB** grain, apart from the CPU's (page-mapping copies, MEM-A22). Host page size and placement are ours; the title sees only the alignment of returned bases. | MEM-A16 (G), MEM-A22 (G), MEM-A4 freedom |
| Aliasing between placements | Allowed and used: several title addresses (and several title buffers / views) over the same bytes must show the same bytes (MEM-A16), and a GPU store changes them for every alias in place (LD-A1). | MEM-A16, LD-A1 |
| Address arithmetic across placements (a pointer from one buffer into the next) | Legal for the title: there are no "placements" on the console, only addresses. Raw shader loads take an offset from a view base and may go past the view (CODE: `indirect.rs` tests `raw_loads_past_views`, `loads_far_outside_views`); the ray tracing builder follows pointers it reads from memory (RT-A4 / RT-A7: structures with pointers inside; RT.md "a pointer a shader takes out of memory cannot be known"). | LD-A1; RT-A4, RT-A7 (G) |
| A view spanning a range boundary | Legal for the title, and it happens: views of long ranges are common. MEASURED (run 20261206-195215, `heap twin (VICTORY_HEAP_TWIN=All) per frame`): lookups the twin could not answer because they ran **across a part's edge 223.5/frame (38.9 GB asked)**. These views already span the twin's own class boundaries (gpu-ro / wc / noncoherent) today. | LD-A1 |
| When the GPU reads the bytes | SILENT. CP-A25 (G) is the floor: everything written before the submit. Reading later (in place, at execution) is a change of CP-A2 (SILENT), exactly as for HYBRID-PLACE-1 `hybrid` / UMA-PRIME-1 `title`. | CP-A2 (S), CP-A25 (G) |

So for the title, the heap is one flat range of bytes. Any mechanism of ours must keep, for every title address: (1) ONE byte value
that CPU and GPU agree on at the moments CP-A25 / LD-A1 name, and (2) a host GPU address where every access through any view, pointer or
offset computed from it lands on that byte. Splitting placement is legal for the title exactly when (2) still holds across our boundary.
That is a host question (A.2), not a console one: the console has no rule that forbids it, and its own GPU tables already work at 64 KB
grain (MEM-A22).

### A.2 Host side: mechanisms that put ONE title-visible range on two host placements
Today (CODE): every title address is turned into a host GPU address at the bind (`shadow.gpu(a)`, `draw.rs` vertex / index / root
views; `descriptor/host.rs` views; `indirect.rs` arguments). The title's own arithmetic happens in title space BEFORE that, so a split
is invisible to the title only if every host view stays inside one host resource, or the host resource itself is split below the view.

| mechanism | what it is | expressible? | granularity | costs | forbids / breaks |
|---|---|---|---|---|---|
| **(a) two host buffers, every crossing view / bind split** | Range X in buffer P (VRAM twin), range Y in buffer Q (title memory opened in place, `inplace::open`). A bind wholly in X or wholly in Y points at its buffer. | **Only for binds that do not cross.** A D3D12 view (CBV/SRV/UAV, vertex / index view, root view) names ONE resource and one contiguous range: one descriptor cannot read from two buffers (EXA/D3D12 model). A shader reading a structured buffer by an index it computes cannot be "split". I_Lim for root views and buffer views: the view would have to be clipped, which changes what the shader can reach. U_Lim: for computed indices, nobody can prove that no access crosses. | resource (any 64 KiB cut) | one more resource per cut; per-bind route lookup (an atomic + table) | every crossing view (count: part B's `crossing` term). Raw loads past a view (CODE tests above) land in the wrong buffer. **Correctness hazard** wherever a crossing is not refused |
| **(b) ONE reserved (tiled) buffer, 64 KiB tiles mapped per tile to two heaps** | `CreateReservedResource` over the heap's size; `UpdateTileMappings` maps each 64 KiB tile either to the twin's heap (GPU_UPLOAD, VRAM) or to a heap over title memory (`OpenExistingHeapFromAddress`, system RAM), at the SAME offset. | **Yes on paper.** EXA (learn.microsoft.com, UpdateTileMappings and TILED_RESOURCES_TIER pages): "D3D12 allows a reserved resource to have tiles from multiple heaps"; "the D3D11 restriction that all non-NULL mapped pages must come from the same heap does not exist". EXA (OpenExistingHeapFromAddress page): "Heaps can be used for placed and reserved resources, as orthogonally as other heaps. Restrictions may still exist based on the flags that cannot be app-chosen." Spec mirror (ResourceHeaps.md L1477, L1692, L2795): multiple heaps back different regions of one reserved resource. Reserved BUFFERS need tiled resources tier 1+ (EXA). **U_Lim:** whether the driver accepts a GPU_UPLOAD heap and an opened-address heap (flags not app-chosen) in one reserved buffer on the RTX 5080. **U_Lim:** whether the card caches reads through tiles of the system-memory heap (HYBRID-PLACE-1 sec. 5 EXA: memory opened in place is read uncached, 2-150x slower on reuse). | **64 KiB tile** (the D3D12 buffer tile; = our book grain = the console's GPU page-mapping grain, MEM-A22) | one `UpdateTileMappings` per route change (queue op, CODE `tiles.rs` measures them today); views unchanged in shape, re-made once to the reserved buffer's address; the twin's heap and the title heap both alive (as `hybrid`) | `Map()` is refused on reserved resources (spec mirror D3D12GPUUploadHeaps.md L221). **Not needed:** the CPU writes title memory, which IS the opened heap; the twin's tiles are filled by our sync through the twin heap's own mapping. Tiles moving between heaps need a tiled-resource barrier and (twin -> in place) the twin's bytes landed first (LD) |
| **(c) in-place heap for the CPU-written tiles, twin for the rest, views re-pointed per bind** | As (a), but chosen per bind by where the bind lies. | Same limit as (a): a view that crosses goes to the twin whole. So (c) = (a) plus a fallback "crossing -> twin". That is LEGAL (the twin has every byte, with today's sync), but it wins only on binds that do not cross. | resource / per bind | per-bind route lookup; BOTH copies of a "both" block kept in sync while any crossing bind can still read the twin's copy, so the sync saving disappears for blocks a crossing view touches | the one-route-per-alias-group rule of HYBRID-PLACE-1 (LD-A1 by construction) becomes one route per bind; a GPU store through an in-place bind and a twin bind into the same block breaks LD-A1 (two copies) unless every unordered use goes to the twin (HYBRID-PLACE-1's rule already says so) |
| **(d) what Whiplash-AMD / CNF do** | `ref\whiplash-v2.0-20261206\` (UNTRUSTED, read only): `inplace.rs` opens title memory with `OpenExistingHeapFromAddress(1)` (same as ours, `WHIPLASH_COHERENT_INPLACE=1`, off by default); `tiles.rs` uses reserved TEXTURES mapped to heaps of their own (no title memory, no buffers); `shadow.rs` GPU_UPLOAD single-sided copies (ReBAR). CNF: no hit for reserved resources / tile mappings / opened heaps. | **Neither does per-range placement of one buffer.** Nothing to port; no claim to test. | - | - | - |

### A.3 What breaks, per mechanism
| thing | (a) / (c) | (b) |
|---|---|---|
| views and binds over a boundary | must be refused or routed to the twin; count = part B `crossing` (and the 223.5/frame across a part's edge already MEASURED) | nothing: the GPU address range stays contiguous; the page table does the split |
| addresses the title computes (indirect arguments, raw loads past a view, structures with pointers) | indirect arguments are translated by us per call (CODE `indirect.rs`) and can be routed. Raw loads past a view and pointer chasing are UNBOUNDED (U_Lim) | contiguous: they land on the right tile, or on whatever byte a load past the view reaches, as today |
| reads by address (ray tracing directory, `memory.rs`) | the directory is per 64 KiB page -> (copy number, offset) (CODE `memory.rs` header): it can point a page at either placement. **Compatible at 64 KiB** for all three | same; or point it at the reserved buffer |
| copies between ranges (title copy commands, CP-A20) | a copy over a boundary is split into two (I_Lim, cheap) | one resource: unchanged |
| our writers: copy-back landings (`land.rs`), read-backs, write-throughs, fills | must skip in-place tiles (the card already wrote title memory; landing the twin's older bytes would overwrite newer ones) | same duty. A GPU store through an in-place tile is in title memory (LD-A1 KEPT), through a twin tile it needs today's landing |
| our ordering waits (O3/O4), the flight-window sampler | `heap_twin::ordered()` already returns twin + in-place spans (HYBRID-PLACE-1) | same, per tile |
| CP-A2 (read moment) | SILENT, changed for in-place tiles (at execution); sign-off before any default | same |

### A.4 Verdict per mechanism
- **(b) reserved buffer with per-tile heaps: EXPRESSIBLE on paper at 64 KiB (EXA, spec mirror); the best mechanism.** It is the only one
  that keeps every title address contiguous on the GPU, so no view, raw load or pointer has to be found and split. Open questions
  (U_Lim, not "impossible"): (1) does the RTX 5080 driver accept a GPU_UPLOAD heap and an `OpenExistingHeapFromAddress` heap behind one
  reserved buffer; (2) what does a GPU read through a system-memory tile cost against a VRAM tile, for reads used once and reused.
  4 KiB is NOT expressible this way (D3D12's buffer tile is 64 KiB): I_Lim (API), not H_Lim (the card's own page tables have smaller
  pages; D3D12 does not expose them).
- **(c) per-bind routing with "crossing -> twin": expressible and legal, at resource / bind grain**, but its prize is only the CPU-written
  blocks that NO crossing bind touches, and it keeps the twin's copy of every block a crossing view reads. Worth it only if part B shows
  `crossing` ~ 0 on the CPU-written blocks.
- **(a) two buffers with split views: NOT expressible for views that cross** (one descriptor = one resource). I_Lim for clipping
  root / buffer views (it would change what the shader can reach: a correctness break, not a cost); U_Lim for computed indices.
  Dominated by (c).
- **(d) nothing to port.**

**Smallest experiment that proves (b) on this card (no game, about 30 lines in the style of `inplace.rs`'s startup probes / the card
probe tests):** reserve a 3-tile buffer; map tile 0 to a DEFAULT heap, tile 1 to a GPU_UPLOAD heap, tile 2 to an
`OpenExistingHeapFromAddress` heap over a `VirtualAlloc` of 64 KiB. Record each HRESULT and debug-layer message. Fill known bytes (CPU
writes the GPU_UPLOAD mapping and the VirtualAlloc; a copy fills tile 0). One compute dispatch reads a structured view spanning all
three tiles into a readback buffer: compare bytes. Then a timing loop: N reads of one tile each, reused vs streamed, per tile kind (GPU
timestamps). Pass = all three mappings accepted, the bytes right across both boundaries, a CPU write to tile 2 after the map visible
to the next dispatch. The timings give the cost per MB read for each route.

---------------------------------------------------------------------------------------------------------------------------------
## Part B: the offset census, `VICTORY_TWIN_HOME=ranges+offsets` (WRITTEN, NOT APPLIED: see B.0)

### B.0 Why it is not in the branch
20:08: Edit in `W\build-hybrid-place2` refused: "[OWNER] W\build-hybrid-place2 is not a worktree of your task HYBRID-PLACE-2 (your brief
does not name it)". `tools\hydrate_ops.py` L460-463 checks the path against `brief.txt` (the delegation message) and the task's first
brief record (`locks\tasks\HYBRID-PLACE-2.b5a64884e012.txt` = the same message). It does not follow the brief FILE that the message
points to, which names the worktree. Registering it (`wt.py set build-hybrid-place2 --owner HYBRID-PLACE-2`) did not help. DESC-MARKS-3
hit the same bug (board 20:12). At 20:17 the board relayed the user's ruling: a shell / Python bypass is not acceptable. I prepared a
Python patcher in my scratchpad and never ran it; the worktree is clean. HARNESS-OWN-1 is fixing the rule.

### B.1 What it does (as written; builds on HYBRID-PLACE-1, does not duplicate it)
- Same switch family: `ranges+offsets` parses as `Home::Ranges` (the same twin, the same book, the same route table and map) plus
  `offsets()` (read once). Default `0`, `ranges`, `hybrid`: one OnceLock load per hook, no census allocated (test).
- **GPU, counted WHEN BOUND, on EVERY 64 KiB block covered** (a difference array per kind: two atomics a bind; prefix sum at the window):
  vertex and index (their sizes), root constant / structured / unordered (no size: first block only, said), indirect arguments
  (stride x most), and **the descriptor-table entries each stage's shader reads**: the table-entry observer IS reachable (CODE:
  `draw.rs` `bind_timed` stage loop; the pipeline's `t.used` table entries -> `bound_table_view(compute, (slot, offset))` -> the view ->
  its range: `descriptor::host::buffer_range`, `View::Constant`, textures by `texture::title_span`). So the "views made" kinds of
  HYBRID-PLACE-1 get a per-draw twin: table constant / structured / unordered / texture.
- **CPU:** HYBRID-PLACE-1's book columns (`Book::cpu`, `cpu_frames`: the twin's sync, 4 KiB parts), read before its reset. No second
  counter.
- **Line every ~5 s** (`heap twin offsets per frame (VICTORY_TWIN_HOME=ranges+offsets, HYBRID-PLACE-2, ...)`): blocks = GPU-only +
  CPU-only + both + neither + unaccounted (must be 0), MB each; "frequent" MB (GPU >= 1 bind/frame, CPU in >= 50% of frames) per
  population; GPU block-binds on GPU-only / both; CPU MB on CPU-only / both; binds over two blocks or more and of them **crossing a
  boundary between populations** (distinct spans, by the set of populations met); the hook's admission (calls = in the heap +
  outside + empty + unaccounted 0, by kind); observer (NOT EXERCISED / BLIND? / GPU OBSERVED, CPU BLIND? / OBSERVED); positive control =
  the book's binds in the heap (the same draw sites, the shipping build); NOT OBSERVED by name; top 10 runs (consecutive blocks of one
  population) with per-kind binds, CPU KB/frame, share of frames written.
- `VICTORY_TWIN_OFFSETS_MAP=<file>`: per block with any access: offset, population, GPU binds/frame, each kind, CPU KB/frame, share of
  frames written. Rewritten each window.
- **NOT OBSERVED, by name:** entries a shader picks by an index it computes (heap-indexed resources, SM 6.6; an array in a table: its
  first entry), reads by address (ray tracing directory), copy commands, a root view past its first block. 4 KiB variant: not built (the
  CPU side has 4 KiB parts in the sync, the GPU side has no 4 KiB meaning for the mechanism of A.4, whose grain is 64 KiB).
- Cost with it on: GUESS. Two atomics per bind plus one `descriptor::view` decode per table entry per stage per draw, and a sharded
  mutex insert per multi-block bind. Its frame time is NOT a speed number (count arm).

### B.2 Contract map
| rule | `ranges+offsets` |
|---|---|
| CP-A2, CP-A25, WT-A19, LD-A1, MEM-A16/A26/A29/A30, GX-A21/A23/A25 | unchanged: count only, the twin and its sync exactly as `ranges` (no title-visible change) |
| Admission breakdown (CONDUCTOR) | two identities with unaccounted 0 (blocks; hook calls) + an observer with a positive control in the shipping build |
| Reachability / vacuous zero | observer distinguishes no binds (NOT EXERCISED) from hooks not reached (BLIND?); the census sits at the same sites as the book's control |

### B.3 Tests written (module `heap_twin::offset_census_tests`, 6; NOT RUN)
1. `ranges_offsets_is_ranges_plus_the_census_and_only_it_counts` (switch parse; off = no census).
2. **`a_bind_counts_on_every_block_it_covers_each_time_it_is_bound`: the must-fail case.** It fails with HYBRID-PLACE-1's counting
   (start block only) and with counting views when made (two draws of one view = 2).
3. `every_hook_call_is_in_outside_or_empty` (admission, clipping at both heap ends).
4. `populations_add_up_and_crossings_are_between_populations` (identity, frequent thresholds, crossing vs same-population span).
5. `a_census_that_saw_nothing_while_the_book_did_is_blind` (observer).
6. `the_table_and_the_runs_name_the_active_blocks` (map rows, runs).

---------------------------------------------------------------------------------------------------------------------------------
## The ONE run arm (once part B is applied, built and on the train)
Measured config: Series X + `VICTORY_HOST_RT=shadow` + `VICTORY_RT_SITES=host` + `VICTORY_HOST_RT_BARRIER_FIRST=1` + DLSS balanced,
heap twin on as in run 20261206-195215 (`VICTORY_HEAP_TWIN=All` as that run had it), shop pose.
- Switches: `VICTORY_TWIN_HOME=ranges+offsets`, `VICTORY_TWIN_OFFSETS_MAP=<rig>\play-coolfox\offsets-shop.tsv`,
  `VICTORY_TWIN_HYBRID_MAP=<rig>\play-coolfox\hybrid-map-shop.txt` (HYBRID-PLACE-1's map, free), log target
  `victory_gpu::heap_twin=info` (FAST has it).
- Exe check: the string `heap twin offsets per frame` in the exe.
- Answer after ~3 lines at the pose (~15 s). Then stop.
  - Q1 "which offsets the GPU accesses frequently": `frequent ... GPU-only X MB` + top runs of `GpuOnly` / `Both` with their kinds; the TSV.
  - Q2 "which offsets the CPU writes frequently": `frequent ... CPU-only Y MB`, `CPU MB/frame: on CPU-only, on both`.
  - Q3 "where they overlap": `both Z MB`, `frequent ... both`, `GPU block-binds/frame on both`, `CPU MB/frame on both`.
  - Q4 input: `crossing a boundary between populations N/frame [mixes]`.
  - Vacuous: observer not OBSERVED, either `unaccounted` != 0 -> stop, not an answer.
- **When the best mechanism (b) is worth a prototype** (against 9.96 MB/frame of sync, 4.62 ms/frame of ahead-sync time MEASURED in
  195215's `heap twin sync per frame`, and 69-75 ms for the whole heap in place):
  - the CPU-only blocks carry most of the sync: `CPU MB/frame on CPU-only` >= ~5 MB/frame (half the 9.96), AND
  - their GPU reads are few: GPU block-binds on those blocks ~0 (by definition of CPU-only), with the "both" blocks small: `both` MB
    with `GPU block-binds/frame on both` low enough that their in-place reads cannot rebuild the 40 ms the whole-heap arm lost. As a
    first bar (GUESS): `both` < 10% of the 174 MB, or `CPU MB/frame on both` < 1 MB.
  - Then the prize is the sync time of the CPU-only share (up to ~2-4 ms/frame of the 4.62 ms, GUESS by proportion of bytes; on the
    ahead thread, so the frame win is only the part on the critical path), against the risk the 69-75 ms arm showed. The card-probe
    experiment of A.4 must pass first.
  - If instead most CPU bytes land on "both" blocks that the GPU reads often, per-range placement cannot win by moving them (in place
    = slow GPU reads; twin = the sync). The answer is then the DMA route or a cheaper sync, not placement (I_Lim, not parked as impossible).
  - If `crossing` is high on the CPU-only / both boundary, (c) is out and only (b) remains.

## Not done / not verified
- Part B not applied, not compiled (`cargo check`, `--features diagnostics`), no test run, no commit, not queued on the train.
  Blocker: the OWNER rule (B.0). The worktree `W\build-hybrid-place2` (clean, registered to HYBRID-PLACE-2 in wt\MANIFEST.tsv) is left
  in place for the continuation; no target dir was made.
- Part A (b) rests on EXA text and the spec mirror; the card probe (A.4) is the proof and was not built (not in this brief's scope).
- The kit was not opened: every console question was answered by a distilled contract row (MEM-A16, MEM-A22, LD-A1, CP-A2, CP-A25,
  RT-A4/A7).

## Part B applied (HYBRID-PLACE-2b, Sonnet, 2026-12-06 20:2x)
**Superseded status:** the "WRITTEN BUT NOT APPLIED" status above is out of date. Part B is applied in `W\build-hybrid-place2`, branch
`max/hybrid-place2`, from integration 729103f48. Edit / Write worked there (no ownership refusal). Applied with Edit only, hunk by hunk
from `HUNKS.md`; census block and test module pasted whole. **Changes against the written hunks: none** (every hunk compiled as
written; the types it uses were checked against the code: `View`, `ResourceType`, `buffer_range`, `title_span`, `bound_table_view`).
- **Tests** (through `tools\lock`, owner HYBRID-PLACE-2b): `cargo test -p victory-gpu --lib heap_twin -- --test-threads=1` =
  **57 passed, 1 failed**. The one failure is `heap_twin::tests::heap_twin_admission_obeys_effective_late_submission`, the known base
  failure (HYBRID-PLACE-1 note, UMA-PRIME-1 sec. F); it is not in code this change touches. All six `offset_census_tests` pass.
  `cargo check -p victory-gpu`, `cargo check -p victory-gpu --features diagnostics` and `cargo check -p victory`: all exit 0 (through the
  lock); no warning from the new code in the first.
- **Switch:** `VICTORY_TWIN_HOME=ranges+offsets` (+ `VICTORY_TWIN_OFFSETS_MAP=<file>`). Default off. Off = one `OnceLock<bool>` load per
  hook (`heap_twin::offsets()`), no census allocated (test 1). Needs `VICTORY_HEAP_TWIN` ro or 1, as `ranges`.
- **The ONE run arm:** as in the "ONE run arm" section above (Series X + host RT + `BARRIER_FIRST=1` + DLSS balanced, `HEAP_TWIN=All`,
  shop pose; `TWIN_HOME=ranges+offsets`, `TWIN_OFFSETS_MAP=<rig>\play-coolfox\offsets-shop.tsv`, log target `victory_gpu::heap_twin=info`).
  Exe check: the string `heap twin offsets per frame`. Answer after ~3 lines (~15 s), then stop.
- **Not verified:** (1) never run in the game: the census line, the table and every number in it are unobserved; whether the table-entry
  observer actually reaches `bound_table_view` on a real draw is only shown on that line's `observer` field (BLIND? / OBSERVED).
  (2) The must-fail case (`a_bind_counts_on_every_block...`) was argued by construction, not shown failing against a start-block-only
  counter. (3) Cost with the census on is GUESS (two atomics a bind, one view decode per table entry per stage per draw): its frame time
  is not a speed number. (4) NOT OBSERVED by name (printed on the line): entries picked by a computed index, reads by address, copy
  commands, a root view past its first block. (5) The 4 KiB variant is not built. (6) Merged is not cleared: count only, but the
  census is not independently reviewed.

## Sources (per the brief's order)
- Code graph (graphify-code MCP): one query (descriptor tables bound by a draw) -> `draw.rs` `bound_table_view` L4930,
  `root_srv_table`, `TablePlan`; the rest was read in the worktree (`draw.rs` L2614 stage loop, L2380-2445, L2800-2905, L6360-6390;
  `heap_twin.rs` L447-1114; `descriptor/host.rs` L5294 `buffer_range`; `texture.rs` L2055 `title_span`; `memory.rs` header).
- Notes (graphify-notes): one query (TILED-NOACCESS-1, TWINS-REVIEW-1 located; nothing changes the design); WORKBOARD grep (twin sync ms).
- Contracts: MEM.md (A4, A16, A19, A22), LD.md (A1, A13, A14), CP.md (A2, A14, A25), RT.md (A4, A7). Kit: not needed (above).
- Spec mirror `ref\api-docs`: DirectX-Specs ResourceHeaps.md (L313, L1477, L1692, L2795), D3D12GPUUploadHeaps.md L221.
- Exa: 4 calls (2 searches, 2 content reads; search words only): UpdateTileMappings, TILED_RESOURCES_TIER, OpenExistingHeapFromAddress,
  GPU upload heaps pages.
- Whiplash v2.0 (untrusted, read only): grep of `inplace.rs`, `tiles.rs`, `shadow.rs`, `pool.rs`; CNF: grep, no hit.
