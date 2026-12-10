# LARP-PIECES-1 gate 1: access census, fallback after exposure, contract exceptions (Opus 5.5, 2026-12-07, no game, no build)

Assignment: the user's decision of 16:40 (LEAD-OUTSIDE-2 S2 approved as an off-by-default architectural experiment, Larp's allocation model, staged gates). This note is GATE 1 only. Nothing was built or run. No branch or worktree was made: every path that could be settled from code is settled below, and the paths that need a measurement are the census build (S1-M). That build is the first stage of gate 2 (S4) and starts only after MAX passes this gate.
Labels: KIT (kit 10.0.26100.9661 via the kit graph, in my own words) / MEASURED (a log line) / CODE (file:line) / EXA / GUESS.
Larp = gamingwithhomie/larp a8d0dee (`W\ref\larp-scout-20261207`), GPL-3.0-or-later, ported with credit. Ours = integration 48d562e1f (`W\build-integration`, read only).

## Scope table
Status as the scope record holds it (19:06, `session_start.py --scope-show LARP-PIECES-1`); the gate-1 detail per item is in sec. 1-6 below.

| id | status | evidence / what is left |
|---|---|---|
| S1 | carried to S6 | Sec. 1: code census of every access path done. The measured part depends on the live run: pieces were never made in runs 183101, 183924 and 184357. LARP-TRACE-1 (a33958e9a, integration 6f21e8f5f) fixes admission; its activation check is running now (run larptrace1, 19:02). |
| S2 | done | Sec. 2: F1-F6 with labels. Under Larp as written, no fallback exists. F1 demotion is buildable (I_Lim). A CPU access through a number can be handled only by emulation (I_Lim) or by variant L+. |
| S3 | done | Sec. 3: CP-A14 / LD-A1 exceptions plus the other rules, each kept / breaks / SILENT; no correctness claim without independent review. |
| S4 | done | G2-0..G2-5 built (2cb3608dc a6535d64e 181f8f827 136768b09 d603aa85c), plus c16817a36 and LARP-TRACE-1 a33958e9a; merged into integration 6f21e8f5f; switch VICTORY_LARP_PIECES default off. |
| S5 | done | Module tests `cargo test -p victory-gpu --lib larp_pieces`: 19 passed at a33958e9a, including the must-fail tests (LARP-TRACE-1.md sec. 4). |
| S6 | open | The performance arm (sec. 6) waits until a run shows pieces made AND consumed (user 18:5x: no benchmark before that). |
| S7 | open | Boundaries done (PREP-GAP-1.md sec. 1, the same Host::submit counter). Same pose and draws NOT done: Larp was measured in its own scene at 6,227-7,208 draws, ours at the shop pose at 5,430. Needs one Larp run at the shop pose. |
| S8 | done | PREP-GAP-1.md sec. 3-4: ours measured per stage (run 163821); Larp bounded by its total only. |
| S9 | carried to S6 | The highest-value mechanism is pieces (this task); it is implemented, and its measurement is S6. |


## GATE 1 VERDICT: PROCEED WITH CHANGES (to gate 2; not a stop)
1. Gate 2 starts with **G2-0, the count-only census** (S1-M). No live stage runs until its dangerous buckets read 0 and its positive controls are above 0 (sec. 1.4). Reason: C1-C3 cannot be settled from code (U_Lim), and Larp's own evidence ("the game runs") covers only the paths its users exercised.
2. **Add what Larp lacks for fallback**: demotion F1, tombstones, numbers that are never reused, and a demote-all in place of "switch off" (F6). Without these, one wrong premise is unrecoverable for the rest of the run (sec. 2).
3. **Variant L+ (a backed range) goes to the assigner** as a choice, not as a replacement of the user's decision. It keeps Larp's per-object pieces and the address rewrite. The number range becomes a third mapping of the same physical pages (MEM-A16), so a title CPU access through +0x38 reads the true bytes instead of faulting. That closes F3 and F5 and keeps the CPU half of CP-A14. Its cost is a different card placement (by system offset, not first fit) and one more view per window-A mapping (sec. 2.4).
4. Defaults stay off. Before any live launch: an independent review against sec. 5's checklist. The 6 replacements and 13 loads change title code, so the table's byte comparison must cover all of them, all or none (as Larp's `install` does).

Not a stop: nothing found is H_Lim against the mechanism. The H_Lim items (executed GPU work cannot be undone) bound only how far back a fallback reaches, as they do for any copy route.

## G2-0: the count-only census, BUILT (Opus 5.5, 2026-12-07 ~17:3x; no game)
Branch `max/larp-pieces` (worktree `W\build-larp-pieces`, from integration 705e5bafa), ONE commit 22c72fcea, queued on the merge train (owner LARP-PIECES-1). Switch `VICTORY_LARP_PIECES=off|census` (launch, read once; default `off`: no hook placed, every seam returns at one relaxed load, nothing changes; CODE). It never changes an address and never skips a copy (CODE: no write anywhere in `larp_census`; the only title-visible effect of C2 is a stop of microseconds per breakpoint hit).
Credit: Larp (gamingwithhomie/larp a8d0dee, GPL-3.0-or-later): the book re-lands 565a9194d (LEAD-OUTSIDE-2, after Larp `pieces.rs` / `hooks.rs`); the C2 positive-control addresses are Larp's b99f876b table (`crates/larp-game/src/hooks.rs`, 6 functions, 13 loads).

### What was built (CODE, file:line in the worktree)
- **The book** (re-land of 565a9194d, whole, `VICTORY_PIECES` path unchanged): `victory_gpu::pieces` + `victory_hle::pieces_hook` (detours on `gbuf_create_resource` +0x6DC20 and `gbuf_release` +0x4FAFDB0, bytes compared, run as they were) + the pager's releases and fills from `finals_hook`. New: `pieces::booking()` = `VICTORY_PIECES=1` or the census; the hooks and pager detours are placed for either (`pieces_hook.rs:134`, `finals_hook.rs:153,174,193,272,312`). Census queries on the book: `Book::meet` / `Book::pick`, `pieces::census_meet` / `census_pick` / `census_state` (`pieces.rs`).
- **C1** (`larp_census.rs`): `shadow::find` / `find_any` now delegate to `find_at` / `find_any_at(site, ..)` (`shadow.rs:12988, 13016`), `#[track_caller]`: every ask is counted at its site, an untagged caller as UNWIRED with its file:line. Sites wired (20 rows):
  O1 `descriptor/host.rs:5685` buffer_srv; O2 `:5812` buffer_uav; O3 `:5394, 5398, 5418, 5421` buffer_copy / cull_view; O4 `:5163` describe_slot, `:6116` make_observed_aux; O6 `draw.rs:1540` root_view; O7 `:3208` root_srv_table; O8 `:3080` root_uav; O9 `:2254` host_word; O10 `:6462` rectangles; O11 `:2465, 2512` prepare_for, `:6772, 6789` execute_indirect; O12 `:4949` tile_lists, `:5247` op_text, `capture.rs:482` dump_buffers; O13 `memory.rs:375` (directory's find); O14 `resource.rs:3307` buffer registration at a title address (direct); O15 `hostrt.rs:105, 112` Title::u32/u64 (direct); O17r/O17w `host.rs:18371, 18373` copy_mapped source / title destination (direct); O18 `host.rs:15533, 15585` defer_fill / defer_fill_buffer (direct); O19t `card_steps.rs:941`, `native_sr_tone.rs:44`, `native_sr_finish.rs:149`; O19r `stale_scan.rs:491` read_title (direct; also counted at O17r, since it calls copy_mapped).
  NOT wired: O5 (the graph's caller is a test fixture, `native_object_binding.rs:83`), O16 (no host-path list value write over a title address was found in this tree; `replay/record.rs` write_immediate is the replay recorder): U_Lim, any such site shows only if it calls `find` (as UNWIRED). Test fixtures (`photo_book.rs:130`, `upcheck.rs:701`, `card_steps.rs:2963`) stay untagged: they never run in the game.
- **C2** (`larp_census/c2.rs`, Windows): a vectored handler (first in the chain; consumes only DR0-DR3 hits, passes a TF single step on) and a sampler thread started once the book's two hooks are placed (`pieces_hook.rs:179`). Self-test first (planted 8-byte cell, helper thread, read then write). Then every 250 ms: ONE live object from the book (rotated over placed / vertex copy / other, 8-aligned), four debug registers = +0x38 read-or-write, +0x38 write-only, +0x18 read-or-write, +0x18 write-only, set on every thread of the process (`SetThreadContext`, thread suspended only for the set, nothing allocated while suspended). R vs W = which DR6 bits fired (the handler never reads the armed bytes: its own thread still holds the breakpoints). `gbuf_release` returning ends attribution for that object (`pieces_hook.rs:102`). Instruction addresses kept since launch (title rva or outside), labelled with Larp's 13 loads (+0x18) and the nearest of R1-R6 / gbuf_release (GUESS: function sizes not known).
- **C3** (`memory.rs:355`): `Memory::map` wrapped: each ask of the by-address directory (pages shaders read by raw address) counted with whether the page meets a live object's window-B range and whether it had / got / was refused an entry. Only the asked page is counted, not the neighbours `map` fills for a whole copy (I_Lim of the count, stated).
- **The line** (`host.rs:19265`, target `victory_gpu::host`, once per window): `larp pieces census (LARP-PIECES-1 G2-0, VICTORY_LARP_PIECES=census; count only: ...) per frame: ...`.

### What each counter's zero means (reachability rule)
| counter | zero means | never a bare zero because |
|---|---|---|
| book | - | `book NOT TRIED` (no installer ran) / `book NOT ALL` (a hook refused); then every "over a live object" figure is suffixed `(NOT OBSERVED: book or windows missing)` |
| C1 per site | asks 0 = the site did not run in this window (`NOT REACHED`), not "no streamed buffer" | per site: asks = windows not known + outside + A (live / not) + B (not live / EXACT / INSIDE / STRADDLING) + unaccounted (must be 0); `unaccounted in all` |
| C1 DANGEROUS | window-B asks over live objects from UNWIRED callers = 0: every caller that met a live object's window-B address is a planned site | the callers are named by file:line; positive control below |
| C1 positive control | window-B asks over live objects at O6-O8 = 0 while objects are bound: the census does not see root views (broken observer) | must be > 0 |
| C2 | hits 0 with the self-test PASSED and threads armed > 0 = no thread touched the sampled fields | `C2 NOT TRIED` (sampler not started), `NOT TRIED YET` (self-test running), `NOT WORKING` (planted read/write not seen: nothing armed, C2 is NOT TRIED, never 0); hits = +0x38 in / outside title + +0x18 in / outside + during a rotation + after the object ended + planted + unaccounted |
| C2 positive control | Larp's L1-L13 loads seen k of 13 (+0x18 reads in the shipped title) | `NOT OBSERVED` if no rotation in the window |
| C2 R1 write | 0 is expected: objects are armed after their making; only a making again writes +0x38 | printed `(NOT OBSERVED: ...)` when 0 |
| C3 | pages asked 0 = the directory was not used (`NOT REACHED`) | asked = not known + outside + A + B not live + B live (entry NOW / had / refused) + unaccounted |
| C3 DANGEROUS | pages over live objects that have a directory entry = 0: no shader resolves a live object's window-B address by itself | must be 0, or a new seam (GPU-side number translation) before G2-3 |

### Tests (module, through tools\lock, --test-threads=1)
- victory-gpu `larp_census::` 9 passed, 0 failed (`logs\larp-pieces-test-gpu2.log`): book meet/pick; off counts nothing (no line); C1 buckets per site with unaccounted 0 and the positive control; **must-fail** C1: an untagged ask over a live object's window-B address reads DANGEROUS 1.0 and is named by file:line (window A: 0); C1 without the book reads NOT OBSERVED; C3 **must-fail**: pages over a live object given an entry read DANGEROUS 2.0; C2 attribution (field, R/W, Larp's L1 load, outside, after end); C2 DR7 encoding; **C2 self-test in the real process: armed, the planted read and write are seen (1, 1); not armed, (0, 0)** (MEASURED in the test process: hardware data breakpoints work in-process on this PC).
- victory-gpu `pieces::` 7 passed (re-landed, unchanged); `switches::` 19 passed, 1 FAILED: `every_victory_variable_read_is_declared`, PRE-EXISTING (14 undeclared reads of other tasks: CARD_STEPS_*, LATE_FILLS, LEARN_FORGET, RT_DUMP_*, SHADER_XLATE_FAST_HASH, TWIN_*; none is VICTORY_LARP_PIECES or VICTORY_PIECES) (`logs\larp-pieces-test-gpu.log`).
- victory-hle `pieces_hook::` 2 + `finals_hook::` 2 passed (`logs\larp-pieces-test-hle.log`). `cargo check -p victory-gpu -p victory-hle -p victory --tests` exit 0, no warning in the new code (`logs\larp-pieces-check2.log`).
- Not tested here: `shadow::find_at` attribution end to end (lookup needs a device; the census call sits before it, CODE), and the sampler's rotation on real title threads (the launch).

### The ONE arm for MAX (a census launch, never a perf launch)
- Exe: the train's build with max/larp-pieces. Settings: the current reference profile (Series X + RT on, rule of 12-06) + `VICTORY_LARP_PIECES=census`; nothing else changed. NOT combined with a frame-time measurement (C2's stops cost time).
- Spot: the reference spot, pinned free-fly camera. Warm-up (objects made and bound: the loading done), then ONE 60 s window (user 16:46).
- Console at start: `pieces  2 of 2 placed (VICTORY_LARP_PIECES=census; ...)` and `finals  6 of 6 placed`; log: `larp pieces census C2: self-test passed`.
- The line that answers: target `victory_gpu::host`, prefix `larp pieces census (LARP-PIECES-1`. Read, from the window lines after warm-up: (1) `book: hooks 2 of 2 placed`, windows known, alive counts; (2) `C1 DANGEROUS ... 0.0` and the untagged list empty, with `C1 positive control > 0`; (3) per site which O-sites receive window-B asks over live objects (the r/w sites O9-O12, O15, O17, O18, O19r are the ones that need readable/refused under L); (4) `C3 ... DANGEROUS 0.0` with the directory REACHED or NOT REACHED said; (5) C2: self-test PASSED, threads armed > 0, `L1-L13 loads seen k of 13` > 0, and the +0x38 instruction list (to be classified by disassembly, CODE, before G2-2).
- Void if: the book is NOT TRIED / NOT ALL; windows NOT KNOWN; C2 NOT WORKING / NOT TRIED; `unaccounted` not 0; the O6-O8 control 0 after warm-up; or the L1-L13 control 0 with rotations > 0 (then C2's silence on +0x38 proves nothing).
- Gate rule (sec. 1.4, unchanged): G2-1 onwards only if every dangerous bucket is 0 with its control above 0; C2's +0x38 list classified as R1-R6 / translated API / stored (second round) / dereferenced.

## 1. S1: access census under Larp's model

### 1.1 What Larp changes (CODE: `apps\larp\src\pieces.rs`, `crates\larp-game\src\hooks.rs:1275-1404`)
A buffer object (`rage_gpu_buffer`) holds its CPU memory at +0x18 and the address the GPU reads at +0x38 (for bind & 4, a constant-view record made from it). In the title as shipped, +0x38 is +0x18 moved from window A (the CPU's) to window B (the GPU's). MEASURED in run 133533: windows A 0x1_0000_0000, B 0x7_0000_0000, 0x6_0000_0000 bytes each.
Under Larp, for memory in the arena (our equivalent: the pager's windows), +0x18 stays the system copy and +0x38 becomes a **piece number**: an address in a range reserved beside the arena that **has no memory behind it**. Ours would be `pieces::holds`.

| # | title site (b99f876b rva) | what it does with +0x18 / +0x38 | who runs it | Larp's form | covered? |
|---|---|---|---|---|---|
| R1 | `gbuf_create_resource` 0x6DC20 | the one writer of +0x18 and +0x38 for created and placed objects (Larp's statement) | title threads (loader, render) | replaced whole: makes the piece, the resource at the number (device method +0x428), and the bind & 4 record from the number | yes (CODE). "The one writer" is Larp's claim; C2 measures it |
| R2 | `tex_lock` 0x5121690 | CPU pointer for a lock: texture path B to A; buffer with no resource: +0x38 moved B to A | title threads | replaced: the no-resource buffer path uses +0x18. The resource path calls the resource's Map, which our `resource.rs` must answer with the system copy (Larp `resource.rs:3344`, `Reader::Map`) | yes, if our Map is changed (seam O13) |
| R3 | `gctx_set_root_srv` 0x4F80240 | stores address and size in the graphics context, with the window move | render threads | replaced: stored as given, no window move | yes |
| R4 | `cctx_set_root_srv` 0x248FF90 | the same for compute | render threads | replaced | yes |
| R5 | `xmem_bvh_title_geometry_from_drawable_q` 0x4EE0430 | 48-byte RT geometry from VB/IB/packed indices +0x38 | RT build thread | replaced: takes +0x38 | yes; our RT readers must translate (O15, O16) |
| R6 | `gbuf_uav_alias_slot_create_q` 0x6EB570 | UAV buffer over the compute graph's constants: memory = source +0x18 | render | replaced: memory = the source's piece (`alias_source`) = a **GPU-written piece** | yes; F2 applies |
| L1-L13 | 13 loads `mov rdx,[reg+18h]` feeding R3/R4 (rvas in hooks.rs:1317-1340) | +0x18 as a GPU address | render | rewritten to +0x38 | yes, if the table's bytes compare (all or none) |

### 1.2 How a +0x38 value spreads in the title (where a number can end up)
| # | holder | who reads it later | covered by | label |
|---|---|---|---|---|
| T1 | the resource object made at the number (R1, device +0x428 = our `resource.rs` "a resource at a virtual address the title mapped itself", `resource.rs:3487`) | our resource code: GetGPUVirtualAddress, Map, views made from it | O13, O14 | CODE |
| T2 | views made by the title's callers from +0x38, including views made straight from an address with no resource (KIT: the console lets a title make shader-resource and UAV views directly from a graphics virtual address) | our descriptor translation (`descriptor/host.rs` `buffer_srv` :5685, `buffer_uav` :5812, `describe_slot` :5163) | O1-O5 | CODE + KIT |
| T3 | bind & 4 constant-view record (pool slot), written by the device's method +0x88 or **inline as raw bits** (`gpu + 1<<52`; Larp pieces.rs) | our record decode at use (`describe_slot`) | O4 | CODE |
| T4 | the recording context's root view fields (+0xDA40 / +0xDAC0) | our root view translation (`draw.rs` `root_view` :1536, `root_srv_table` :3196, `root_uav` :3068) | O6-O8 | CODE |
| T5 | the 48-byte RT geometry, then the title's BVH inputs | our host RT and structure readers | O15, O16 | CODE |
| T6 | **anything else**: title structures, GPU-read tables, indirect argument buffers, command data the title writes itself, CPU code that dereferences it | unknown | **C2, C3** | **U_Lim** |

### 1.3 Our own readers and writers of an address the title gave us (CODE: code graph, `shadow.rs::find` has 24 callers, `find_any` 4; lines from the graph, checked in 48d562e1f)
Two kinds:
- (t) **translated**: goes through `shadow::find` / `find_any` / `lookup`. Larp's `answer()` serves a number first, so these are covered once `lookup` tests `holds()` before everything else.
- (r) **raw**: our code reads or writes title memory at the address itself. Under L a number there faults. Each such site needs `readable()` (reads) or `refused()` (writes), as Larp's 25 sites do.

| # | site | kind | Larp's equivalent | needed under L |
|---|---|---|---|---|
| O1 | `descriptor/host.rs` `buffer_srv` :5685 | t | `descriptor/stage.rs:1865` | answer first |
| O2 | `buffer_uav` :5812 | t (+ shader writes = F2) | `shadow.rs:2243 gpu_written` | answer + mark written |
| O3 | `buffer_copy` :5394, `cull_view` :5418 | t | - | answer |
| O4 | `describe_slot` :5163, `make_observed_aux` :6116, `photo_book.rs` create :130, `dedup.rs` (FOUND-like caches) | t + **cache** | `stage.rs:2450` | answer + invalidation on demotion (F1) |
| O5 | `native_object_binding.rs` :83 (object-real descriptor copy) | t + cache | - | the same |
| O6-O8 | `draw.rs` `root_view` :1536, `root_srv_table` :3196, `root_uav` :3068 | t | `draw.rs:1571, 4278` | answer |
| O9 | `draw.rs` `host_word` :2247 | t then **r** (reads a word on the CPU) | `draw.rs:1438 readable_unwritten(Constants)` | readable / refuse if written |
| O10 | `draw.rs` `rectangles` :6427 | t then r | `draw.rs:6438 readable(Rects)` | readable |
| O11 | `draw.rs` `execute_indirect` :6721, `prepare_for` :2458 (VB/IB, indirect args) | t; arguments read on the CPU = r | - | readable for the args; U_Lim whether the args carry numbers (C3) |
| O12 | `draw.rs` `tile_lists` :4937, `op_text` :5234; `capture.rs dump_buffers` :482 (diagnostics) | t / r | - | readable |
| O13 | `memory.rs` map :336, `resource.rs` Map of a resource at a number | t then r/w (**the title's CPU writes go through the returned pointer**) | `resource.rs:3344 readable(Map)` | system copy pointer; a title write through it is the premise breach (count it) |
| O14 | `resource.rs` GetGPUVirtualAddress and resource registration (`shadow.rs register` :~12775 via resource creation) | value | `resource.rs:2440` (no BUFFERS entry over a number) | skip registration for numbers |
| O15 | host RT geometry readers (`hostrt`, structure inputs: vertex header, packed indices) | r | `rt.rs:2777 readable(Header)`, `bvh.rs:58 readable(PackedIndices)` | readable |
| O16 | RT post-build info writes; list value writes (`replay/record.rs write_immediate` :2705); bottom-of-pipe / query writes | **w** | `rt.rs:3455`, `list.rs:2643 refused(ListWrite)`, `queue.rs:939` | refuse + count (none expected) |
| O17 | `host.rs copy_mapped` :18322 (title copies done in memory) and `copyengine.rs` (title DMA) | r/w | `host.rs:12523 refused(TitleCopy)`, `list.rs:1114` copy on the card | copy on the card (`copy_owned`) |
| O18 | `HostList::defer_fill` / `defer_fill_buffer` (`host.rs` :15524/:15574): fills of constants and scratch from title memory | r | `host.rs:11441 readable(Fill)` | readable |
| O19 | `card_steps.rs holder` :941, `host/upcheck.rs title_of` :701, `native_sr_tone.rs` :44 / `native_sr_finish.rs` :149, `stale_scan.rs read_title` :489, `semcensus`, `gpuowned`, `heap_twin`, `watch` (write watch over the windows), `finals` | t / r / bookkeeping over title addresses | partly (`memory.rs:307`) | each one: a number is not title memory, so skip or translate. **19 sites is a floor**: any site that dereferences an address it was given and is not listed here faults under L (C1) |

Kernel and DMA (CODE):
- file reads into memory the kernel performs (`watch::kernel_will_write`, ranged): they write +0x18 memory, never a number. Under L the piece does not see them. That is right only if the title makes the object after the read; a read into a live piece's system range is the premise breach (count it, Larp's `ours`).
- `XMemMapPhysicalPages` remaps in the windows (`xmem.rs:2507`): they must release the pieces over the remapped range (Larp `pager.rs:676, 785` `released`). Ours: `finals_hook` / LEAD-OUTSIDE-2's pager releases. CODE.
- title DMA: O17.

### 1.4 S1-M: the count-only census switch (G2-0; designed, NOT built)
`VICTORY_LARP_PIECES=census` (launch; default off = byte-identical: one relaxed load per seam). It never changes an address and never skips a copy. Built on LEAD-OUTSIDE-2's book (commit 565a9194d, reverted in 0fba0a84e only while chasing a flicker MAX traced elsewhere): detours on `gbuf_create_resource` and `gbuf_release`, plus the pager's releases and fills, give the live objects with their window-B range [+0x38, +0x38 + count x stride).
- **C1, our consumers at run time.** At every O-site: an address inside window B is tested against the book. Count per site: asks over a live object (exact start / inside / straddling), MB, and t vs r. Answers which O-sites receive streamed-buffer addresses and whether any raw (r/w) site does. Dangerous bucket: **r/w asks over live objects at a site with no readable/refused plan = must be 0**. Positive control: asks over live objects at O6-O8 (root views) > 0 while objects are bound.
- **C2, title CPU readers and writers of +0x38.** Sample a few live objects at a time (rotated over placed / vertex copy / other) and put a hardware data breakpoint (read/write, 8 bytes) on their +0x38 field on every title thread. A vectored handler records the instruction address and continues. Output: the instruction addresses that read or write +0x38. Each one is then classified by disassembly (CODE) as one of R1-R6 / L1-L13 / passed to a translated API / stored (follow it with a second round on the destination) / dereferenced. Dangerous bucket: **a reader not in R1-R6, or a writer other than R1 = must be 0, or a new replacement**. Positive control: R1's write and R3/R4's callers' reads seen > 0. Cost: a stop per hit (census launch only, never a perf launch). U_Lim reduced, not removed: sampling sees only the paths exercised.
- **C3, numbers that shaders resolve themselves.** Any table we build for shaders that read title memory by address (the shader translator's address directory, indirect arguments read on the GPU): count entries whose address lies in a live object's window-B range. Dangerous bucket: **> 0 with no translation of numbers on the GPU side = must be 0, or a new seam**.
- **For L+ only:** count `XMemMapPhysicalPages` calls into window A, and their pages (the extra mapping cost of L+).
- The line follows the admission-breakdown rule: unaccounted = 0, and NOT TRIED / NOT ALL when a hook or a sampler did not place, never a zero.

What MAX reads after one count launch (warm-up, then one 60 s window at the reference spot): the C1 table by site, the C2 instruction list, the C3 count, and the positive controls. Gate-2 live stages proceed only if every dangerous bucket is 0 with its control above 0.

## 2. S2: fallback after a GPU-only address was given to the title

### 2.1 What "fallback" can mean
Fallback = from some moment on, whatever reads the object sees the title's current bytes (the old path), as on the console. The piece number in +0x38 cannot be taken back: the title may have copied it into T1-T6. So fallback works only **at the consumers of the number**, never by rewriting +0x38.

### 2.2 The sequences (L = Larp's model as written)
| seq | what happens | what can still be undone | what cannot | label |
|---|---|---|---|---|
| F1 demote, GPU consumers | (1) mark the piece demoted; the number-to-system entry stays (a tombstone). (2) Bump `BUFFERS_CHANGED` and drop the descriptor caches (O4/O5 dedup, photo book, object-real copies). (3) `answer(number)` returns nothing, and `lookup` maps number to system to window B to the old-path window copy. (4) Lists translated after (2) read the old path. | every translation after step 2 | lists translated before step 2 still bind the piece (re-translation needs re-recording the title's list): they read the bytes at making / last fill | I_Lim (the lists); H_Lim for work the card already executed (the read happened) |
| F2 demote a GPU-written piece (R6, any UAV over a piece; also **undeclared** GPU stores: ARCH6-LEAN-1 A1 is MEASURED violated, so `gpu_written` can miss them) | before F1: wait for the submissions that wrote it, copy the card bytes back to the system copy, then F1 | the written bytes, if the copy-back runs before the old path's next take | without the copy-back the GPU's stores are lost; with undeclared stores the piece is not even known to be written | I_Lim (Larp never copies back); U_Lim (undeclared stores) |
| F3 title CPU access through the number | under L it faults at once (the range has no memory). The value is already in a register or a structure: changing +0x38 does not help | only by a vectored handler that emulates the faulting instruction against `system(number)`. A committed snapshot page is wrong for writes | not by any table change | I_Lim (an instruction emulator: costly, rare path). **Variant L+ removes this sequence** (sec. 2.4) |
| F4 a number stored in GPU-read memory and resolved by a shader without our CPU translation (C3) | the shader reads an address that maps to nothing on the card (the number is not a D3D12 address) | if we own the table it resolves through: put demoted numbers in it | if no table of ours sees it: device removal or garbage | U_Lim (C3 measures it) |
| F5 a number reused after its piece was released | a stale holder (a view kept past `gbuf_release`) reads the new owner's piece, or zeros where the tile is unmapped (EXA: on tier 2 and above a read of a null-mapped tile returns zero and a write is dropped; tier 1 is undefined) | nothing for that read | the console would read the same physical pages, whatever the pager put there since. Use after free is the title's bug (GX-A10 duty; MEM-A21 SILENT), but the bytes differ from the console's | I_Lim: avoided by **never reusing numbers** (a 40-bit range is about 1 TiB; numbers are cheap) with card placement decoupled from the number; Larp reuses them (`release` -> `give`) |
| F6 "switch it off" during a run | objects made while on keep numbers in +0x38 and in T1-T6 | demote-all = F1 for every piece; the mechanism must keep answering numbers until every such object is released | removing the hooks while numbers are alive | I_Lim: the switch is launch-only; "off" during a run means demote-all |

Not undoable in any model: GPU work already executed (H_Lim, causality). This bounds every fallback, the old copy route included. It does not argue against the mechanism.

### 2.3 Why LEAD-OUTSIDE-2 S3's fallback is not enough (CODE + MEASURED)
- It runs in `Shadow::update_inner`, at the refresh of a window copy. Under L a bound piece is an owned card copy that is **never refreshed** (Larp `Shadow::pieces`), so the check never runs. That is the reachability rule: a mechanism that exists but does not execute on this configuration.
- Its fallback target, "the old copy", is the window copy at the window-B address. A piece number has no old copy unless F1's number-to-system route is built.
- MEASURED, run 133533: its positive control read `first takes that took bytes 0.0` (gbuf_create_resource 0.2 to 16.8 calls a frame at that spot). Its observer was not exercised even in its own model.
- A per-use check under L would hash the system bytes of every piece bound in a submission. Its cost scales with the bound MB a frame (unknown until C1: U_Lim). It is not the window refresh's cost.

### 2.4 Variant L+ (for the assigner): the number range backed by the same pages
The number = R + (system − A). Our `XMemMapPhysicalPages` (`xmem.rs:2507`) maps the same physical pages at R whenever the title maps them into window A, and unmaps them likewise. KIT MEM-A16: the console allows one page at several addresses, all showing the same bytes.
Then F3 disappears (a CPU access reads and writes the true bytes). F5 becomes the console's behaviour (the same physical pages). F1 becomes trivial (the old path takes a window copy at R as it does at B). The CPU half of CP-A14 is kept.
What changes from Larp's allocator: card placement follows the system offset (one reserved buffer over R, 64 KiB tiles mapped where live pieces lie, instead of first fit in 256 MiB buffers with 4 MiB chunks), and objects over the same bytes share them (as on the console) instead of getting one piece each.
Costs (GUESS until C1/C2): one extra view per window-A mapping; 24 GiB of reserved address space at R below the title's 40 bits, placed before the title runs; the size limit of a reserved buffer (U_Lim, to check on the card).
The GPU half of the exception (the card reads the bytes at making) stays, as in L.

## 3. S3: contract rules touched (docs\contracts; NO correctness claim, an independent review is needed)
Scope of every exception: only buffer objects made by `gbuf_create_resource` over memory in the pager's windows, and only under `VICTORY_LARP_PIECES=live` (launch; default off). With 133533's population, that is 42k placed objects alive (557-564 MB, MEASURED).

| rule | what it says (own words) | under L | under L+ | what the title can see |
|---|---|---|---|---|
| **CP-A14** | one virtual address space, one copy | **BREAKS**: +0x38 is not an address of the object's memory; the GPU reads a card copy fixed at making / last fill | **BREAKS (GPU half only)** | the value of +0x38 and of everything made from it (T1-T5) is a number outside window B (SILENT: no rule says what the title does with it); a CPU access through it faults (L) |
| **LD-A1** | GPU stores land in place; bytes the GPU never stores keep the CPU's | **BREAKS twice**: CPU stores after making are not seen by the GPU (title premise; only fills re-send); GPU stores into a piece (R6) are not seen by the CPU (no copy-back) | the same | stale geometry if the premise fails; stale CPU reads of GPU-written pieces |
| CP-A25 | bytes written before the submit call are what the list reads | BREAKS where the premise fails (kept for fills: re-sent before the next submission) | the same | as LD-A1 |
| MEM-A26 | CPU reads of GPU-written memory return the bytes | BREAKS for GPU-written pieces (R6) | the same | stale reads |
| MEM-A16 | one page at several addresses, the same bytes | not applicable (the number is not a mapping) | KEPT (R is a third mapping) | - |
| MEM-A22 (KIT) | the console can map pages in the GPU tables only, with no CPU mapping, by the title's own call | grounds L: a GPU-only address is a console state, but **here the title never asked for one** | - | SILENT whether the title relies on +0x38 being CPU-readable: C2 measures it |
| MEM-A21 | views of freed pages: SILENT | F5: SILENT; I_Lim to remove (no reuse) | kept as the console's | - |
| GX-A10 | the title reuses memory only after a fence | our duty: card space is not reused while a submission that bound it can run (Larp's resting queue): KEPT | KEPT | - |
| CP-A2 | when the GPU reads: SILENT | no change | no change | - |
| CP-A7 | the title drains and flushes before the GPU reads | not applicable (we upload) | the same | - |
| LD-A13 / LD-A14 | GPU store granularity | stores stay in card memory, nothing is widened back: KEPT (vacuously) | the same | - |
| MEM-A17 | one cache attribute per page across mappings | not applicable | must hold for R (host views share it): KEPT, to check | - |
| WT rules (WT-A9, WT-A11 REF) | write-watch facts | the watch is not asked for pieces: ours, no title-visible rule: SILENT | the same | - |
| title code | 6 functions replaced, 13 loads rewritten | SILENT (we already patch title code) only if the re-implementations are exact (21 title calls and globals): **review item** | the same | any deviation in the replacements |

Our design rule is stricter than the contract: "the title wins, told after every piece". L breaks it for CPU stores after making. That is recorded here; it is the user's 16:40 approval, and it is not a contract claim.

## 4. S4: gate-2 plan (minimal, isolated; starts only after MAX passes gate 1)
One branch `max/larp-pieces` from integration, `VICTORY_LARP_PIECES=off|census|live` (launch, read once). Off = no hook placed, one relaxed load per seam, byte-identical. One commit per stage:
- **G2-0 census** (sec. 1.4). Seams: re-land 565a9194d's book (`victory_gpu::pieces`, `victory_hle::pieces_hook`), plus the census at O1-O19 and the C2 data-breakpoint sampler (new `victory_hle::pieces_census`). Count only.
- **G2-1 range**: reserve the number range before the title runs (beside the windows; L: no access; L+: placeholder views via `xmem.rs` XMemMapPhysicalPages). `holds()`; numbers never reused.
- **G2-2 title side**: port `apps\larp\src\pieces.rs` (6 replacements + 13 loads, all or none, bytes compared). Seam: `victory-loader callhook.rs` (`patch_bytes`, `hook_entry`), plus a whole-function replacement (port of Larp `larp-loader detour.rs` `replace`).
- **G2-3 GPU side**: the piece allocator (port of `larp-gpu pieces.rs`; committed buffers first, the sparse reserved buffer `sparse.rs` second), one owned `Shadow` per card buffer, `shadow.rs lookup/find` answering numbers first, uploads queued ahead of `Host::submit` (host.rs submission seam, Larp `pieces_send`), `readable` / `refused` at the r/w O-sites C1 names, `gpu_written` from the declared shader writes, and counting of undeclared stores (ARCH6 A1).
- **G2-4 fallback** (ours, not Larp's): F1 demotion with tombstones and cache invalidation, F2 copy-back, demote-all (F6), and a live switch `larp_pieces_demote=0|1|all` for tests and an emergency.
- **G2-5 line**: admission breakdown (made / refused by reason / released / ended / unaccounted 0), Larp's premise counters (title copies, list writes, post-build writes, our writes over a live piece's system range, Map reads, reads of written pieces), and positive controls.

## 5. S5: gate-3 must-fail tests (each must fail with the protection removed)
| path | test |
|---|---|
| R1 | a creation over window memory gets a number; outside it does not; a failed creation releases the piece (`unmade`) |
| R2 | tex_lock on a no-resource piece returns +0x18; on a resource piece, Map returns the system copy, never the number |
| R3/R4 + L1-L13 | a table entry that differs installs nothing (all or none); a root view given a number binds the piece |
| R5 | RT geometry from a piece object names numbers; our RT readers translate them (fails if one dereferences) |
| R6 | a UAV over a piece marks it written; the CPU-side read after it is counted; F2's copy-back lands the card's bytes |
| T2/T3 | a view made straight from a number, and an inline constant-view record (raw bits), both bind the piece |
| T6 / C2 | the census sampler records a planted reader of +0x38 (positive control) |
| O1-O19 | for each raw site: given a number it reads the system copy or refuses, never dereferences (one test per site, enumerated from C1) |
| F1 | after demotion a new translation reads the old path; a cached descriptor answer is not reused (must fail without the cache drop) |
| F2 | demotion without the copy-back loses a GPU store (the must-fail case) |
| F5 | a stale number after release reads nothing of a new object (must fail with reuse on) |
| F6 | demote-all leaves every live number answered |
| premise | a CPU store into a live piece's system range with no fill: counted, and the GPU sees the old bytes (documents the exception) |
| kernel | a file read into a live piece's system range: counted |

Independent review checklist: each S3 row against the code; every O-site reached in the **default** live configuration (reachability rule, named switch defaults); every zero counter given an observer that fires in the shipping build; the replacements line by line against the title's disassembly; the C2 coverage statement (sampled paths only); F1-F6 implemented as written; no default change.

## 6. S6: gate-4 arm (NOT in this brief)
- One launch: Series X + RT on (rule of 12-06), reference spot, pinned free-fly camera, `VICTORY_LARP_PIECES=live`, Tracy on. Warm-up, then ONE 60 s window (user 16:46). No baseline launch (rule of 12-06): compare with the ledgered reference at the same spot (`tools\ledger.py`).
- Verdict, critical path only: the submitting thread's busy ms a frame in `Host::submit` and its children (`refresh_front`, `refresh_ahead`, the 'submit: the lists' steps' zone, 'a copy's refresh', the pre-check), plus frame ms (median, p90) and preparing ms from the frame lines. Pieces' own zones: 'pieces: made', upload queueing, waits for room. **Not** the summed refresh ms (133533's 11.34 ms summed is thread time on all threads, not the critical path).
- Expected shape (GUESS): the window refreshes "partly over live streamed buffers" go (MEASURED in 133533 at 196.5-248.5 a frame, 17-21 MB). The front refresh and steps drop on the submitting thread; uploads at making stay small (MEASURED 0.05-0.59 MB a frame made at that spot).

## Sources (per source)
- **graphify-code** (`docs\graph\src-current`): `shadow.rs::find` (24 callers), `find_any`, `lookup`. The O-table comes from it; its lines were checked in 48d562e1f. The `descriptor/stage.rs` equivalent was not found as a node: our descriptor translation is `descriptor/host.rs`.
- **graphify-notes**: query on the Larp pieces / streamed / +0x38 topics, which found LARP-FORKS-SCOUT-1 S2-A and LEAD-OUTSIDE-2. Read by path: those two and ARCH6-LEAN-1 (A1). Only the topics LEAD-OUTSIDE-2 summarises were taken from LEAD-OUTSIDE-1, LARP-1 and LARP-REF-1. ARENA-HOLE-1 is about our own by-address arenas and the front pass, not Larp's arena, so it was not used.
- **Kit**: graphify-kit query and the section on resource placement for buffers and textures (a placed resource at a title-given address; views made straight from an address). Contracts CP-A2, A7, A14, A25; LD-A1, A13, A14, A16; MEM-A16, A17, A21, A22, A26; GX-A10; WT-A9, A11.
- **Exa**: one search (D3D12 tiled-resource tiers: on tier 2 and above, null-mapped tiles read zero and writes are dropped; tier 1 is undefined; reserved buffers are allowed). Used in F5. The results are untrusted text and match the public docs.
- **Larp** a8d0dee: `apps\larp\src\pieces.rs` (whole), `crates\larp-gpu\src\pieces.rs` (1-1140), `crates\larp-game\src\hooks.rs` (1-140, 1270-1375), and every `pieces::` call site (grep).
- **MEASURED**: run 20261207-133533 `victory.log` lines 47427 and 47471 (pieces lines: windows, objects alive, window refreshes "partly over live streamed buffers", positive control 0.0).
