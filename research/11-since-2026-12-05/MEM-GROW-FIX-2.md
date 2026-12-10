# MEM-GROW-FIX-2: built bottom-level host RT records end at the title's own arena free (Opus 5.5, 2026-12-07; no game launched)

Branch `max/mem-grow-fix2` (worktree `W\build-mem-grow-fix2`, from integration 8bf5d5a67). Labels: MEASURED (log line, UTC, run 20261207-085325 unless named) / CODE (file at the branch) / KIT / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## Scope table

| id | status | evidence or what is left |
|---|---|---|
| S1 | done (CODE + MEASURED; the share of growth the new hook explains is GUESS until the count launch) | section 1: built structures are ranges of the title's ONE structure arena, given back by the title function `xmem_free_bvh` (no OS call). Our records end only at OS frees / unmaps, overlapping builds and refused builds, so a freed range not yet reused keeps its record and card buffer. "free calls seen" counts every OS free of any title memory, not structure frees. New count line settles it. |
| S2 | done; module tests passed through tools\lock (section 2, Test result) | section 2: `VICTORY_HOST_RT_ARENA_FREE=count|1` (launch, default 0 = no hook placed, old path byte for byte): an observe-only entry hook on `xmem_free_bvh` (title+0xBFAFB0, build 1.0.2.1, prologue bytes compared) ends the record that STARTS at the freed address = RT.md sec. 5 **k4**. Admission line with unaccounted, canary, positive control, must-fail tests. |
| S3 | done (recipe; numbers GUESS until the launch) | section 3 |

No item excluded; none recommended for exclusion.

## 1. S1: why built bottom-level records do not end

### 1a. What the run says (MEASURED, shadow line every ~120 frames)
| window (UTC) | bottom full / update a frame | rehydr. bottom | built bottom | held w/o record | ended: by free (free calls seen) / replaced / overlapped |
|---|---|---|---|---|---|
| 06:54:22 | 2.43 / 0.00 | 412 (45.0 MB) | 439 (35.1 MB) | 27 (3.5 MB) | 0.22 (54.9) / 0.24 / 0.00 |
| 06:54:43 | 0.62 / 16.42 | 1,169 (98.5) | 866 (139.0) | 179 (23.1) | 0.00 (32.0) / 20.87 / 0.00 |
| 06:55:02 (hop) | **10.57** / 11.65 | 1,621 (114.9) | 1,572 (257.4) | 21 (2.6) | 2.33 (192.5) / 20.68 / 0.66 |
| 06:55:36 | 0.15 / 95.72 | 1,475 (122.4) | 1,517 (260.8) | 0 | 0.00 (10.9) / 100.91 / 0.00 |
| 06:55:43 (hop) | 3.80 / 43.61 | 821 (36.5) | 1,574 (276.3) | **1,099 (113.2)** | 7.55 (386.4) / 49.88 / 1.81 |
| 06:56:09 | 0.36 / 24.88 | 674 (53.0) | 1,651 (298.8) | 92 (4.6) | 0.00 (9.9) / 29.10 / 0.36 |
| 06:56:15 (hop) | **11.30** / 7.30 | 1,415 (99.5) | 2,274 (346.6) | 568 (72.8) | 0.72 (105.4) / 14.52 / 3.15 |
| 06:56:35 | 0.78 / 7.99 | 1,235 (97.1) | 2,270 (345.8) | 789 (78.5) | 0.01 (9.2) / 12.68 / 0.13 |

Reading (MEASURED pattern): built bottoms come in bursts of FULL builds at each hop (10-11 a frame), then ~7-100 updates a frame that each replace their own record 1:1 (`replaced` = updates + full). Between hops the built count barely falls (1,631 -> 1,516 in 30 s, 1,651 -> 1,669 ...): the previous place's built structures are never ended. The rehydrated count does fall (1,475 -> 821 at 06:55:43: the OS unmaps of streamed memory, `by free 7.55` a frame, plus the FIX-1 sweep).

### 1b. What we key on (CODE, `hostrt/build.rs`, `watch.rs`)
- A record is keyed `[dest, dest + console extent)` (`build::put`). It ends at: (1) `build::freed(at, end)`, called ONLY from `watch::title_memory_freed` (the title's `XMemFree` / `VirtualFree` of its own allocations, `victory-hle xmem.rs:980/990/3700`) and `watch::title_memory_unmapping` (unmaps of mapped physical memory, `xmem.rs:760/3186/3535`, `lowprivate.rs:283`); (2) a later build / copy over an overlapping range (`replaced` at the same start, `overlapped` otherwise); (3) a refused build there (`stale`).
- `free calls seen` = `S::FreeCalls`, +1 per call of `build::freed`, i.e. per OS free / unmap of ANY title memory (textures, streamed pages, heaps). `ended by free` = the records lying in those ranges. So 386 vs 7.55 is not a missed match: 379 of the 386 frees were of memory that holds no structure.
- The title's built structures: RT.md sec. 5 (CNF CODE, offsets for build 1.0.2.1 = ours, b99f876b): structure memory comes from `xmem_alloc_wc_256_or_break` for ONE structure arena (plus each top level's instance-ring block and two small records); the title's own allocator hands out ranges of the arena; `xmem_free_bvh(memory)` gives a range back to the arena (or a block back to the write-combined heap). Neither reaches the OS: **no event we see ends a built structure** except the arena handing the range out again and a build landing on it. A range freed and not yet reused keeps its record (and its card buffer, 152 KB on average: 346 MB / 2,270) for as long as the arena does not reuse it.
- Larp ends the same records at the same title event (`ref\larp-20261207 crates/larp-gpu/src/rt.rs freed`, via its detour on `xmem_free_bvh`): `in_arena(at) && handed_out(at) != 0` -> `end_at(at)`, i.e. by the exact start address.

### 1c. Which title event ends a built structure on the console (contract; KIT through the contracts)
- GX-A10 (stated half, the kit's): the title gives up or reuses memory the GPU uses only after a fence it waited for. RT-A12 refers to it; GX-A31(a) SILENT for raw memory without a resource object (the arena is raw memory). Larp's table note: "every caller [of `xmem_free_bvh`] delays it past the GPU's last use" (the title's deferred free list `xmem_bvh_deferred_free_list_flush_q`).
- So on the console a built structure's memory is dead at the title's `xmem_free_bvh` of its range (k4), or when a build / copy overwrites its range (k2; a compaction copy into a new range followed by the free of the old one is k4 for the old). After the free the title may not name it in a top level (RT-A16: a top level must be rebuilt after a bottom level it names changes; naming a freed range would read whatever the arena put there next); a stale top level naming it is the title's error, not a read we must keep valid.
- Kit graph ([kit-dir:29a184b6]): queried for structure memory free / reuse; it holds the BVH-builder page (sizes, batched builds, FP16 / k-DOP) and nothing on how the title's allocator gives memory back: that allocator is title code, not the kit's. The rule that applies is GX-A10.

### 1d. "Held without a record" spikes (1,099 buffers, 113 MB at 06:55:43; 92 at 06:56:09)
- CODE: a buffer is "held without a record" when no record-time record names it but something still holds its `Arc`: (i) a top level's `holds`, which `fill_table` fills with EVERY run-order bottom level at the top level's submission (a superset, MEM-GROW-FIX-1's safety argument); (ii) a list in flight (`HostList::keep`) until its reset; (iii) a trace list's bound top level (`rtbind::hold_rt`).
- MEASURED co-occurrence: the spike appears in the window where 654 rehydrated records ended (06:55:43: unmaps `by free 7.55` a frame x ~120 frames plus the sweep) and lasts ~25 s, then drops to 92. Lists are reset within frames, so 25 s points at (i): a top level whose record is not rebuilt every frame (5 top records, 4-5 top builds a frame: one top level is rebuilt rarely, GUESS) holds the superset taken before the hop until it is rebuilt.
- Verdict: not a leak (bounded by one top level's superset, released at its next build or free); counted, not fixed. The new always-on clause splits it: `of those held without a record (MEM-GROW-FIX-2): by a live top level's holds N (MB) + by lists in flight or top levels no record names N (MB)`. If the first part carries the spike, a later change can hold only the entries the top level's naming pass marked (I_Lim; not built: the holds must be taken at submission, before the card says which entries were used).

### 1e. What a count line has to print to settle it (added, section 2)
`calls` of the hook a frame (positive control: > 0 while moving) = at a record's start: built bottom + top + rehydrated + inside a record, not its start + no record + unaccounted 0. GUESS to be settled: "at a start: built bottom" a window is about the built records that otherwise stay (built count growth + the later overlap ends), and "inside a record, not its start" is ~0 (if it is large, the title frees at an offset from the build address and the keying must use the arena's size entry, Larp's `handed_out`).

## 2. S2: the mechanism (CODE, branch max/mem-grow-fix2, commit f9fa65255)

### Route table (cheapest valid)
| population | valid routes | cost | chosen |
|---|---|---|---|
| built bottom levels (and top-level blocks) in the title's arena, freed by `xmem_free_bvh` | (a) the title's own free event: entry hook on `xmem_free_bvh` (k4), end the record at that start | one hooked call per structure free (a few to ~100 a frame at hops, GUESS) x one mutex lookup in a BTreeMap; no card work, no read-back | **chosen** |
| | (b) FIX-1's "unnamed since + no live namer" extended to built records, age in frames AND ms | naming pass already runs with the sweep (one `InterlockedOr` per instance + ~100 dwords read back); BUT a built structure the title keeps and stops naming for a while (out of view, culled from the top level) would be ended while alive; the title never rebuilds it (it thinks it is built): the instance then reads as "naming no host structure" forever. A rebuild from the title's inputs is not valid either: a built structure keeps no reference to its inputs (RT-A16) and the vertex / index memory may hold other data by then (I_Lim). | not chosen: it ends live structures by inference where (a) has the title's own statement |
| | (c) byte budget, oldest-unnamed first | same false-end risk as (b), plus a tuning number | not chosen |
| rehydrated bottoms in streamed memory | FIX-1's sweep (header gone + unnamed) | as FIX-1 | unchanged; (a) also counts any `xmem_free_bvh` at a rehydrated start (expected ~0: Larp says a prebuilt entry is freed through it only when the WC heap owns it) |

### Switch
`VICTORY_HOST_RT_ARENA_FREE` (launch, read once): `0` (default) = the installer returns before reading any title byte, no hook, the gpu side returns at its first line, the naming pass is not made unless the sweep is on: the old path byte for byte (the only always-on change is the extra `held without a record` clause on the shadow line, a pure count). `count` = hook placed, each record at a freed start counted as "would end" and marked with the submission ticket of the free; nothing ends. `1` = ended in both maps (record time and run order).

Files: `crates\victory-gpu\src\hostrt\arena_free.rs` (switch, counters, clause, tests), `hostrt\build.rs` (`Structure::title_freed`, `Records::containing`, `arena_freed`, canary in `read_names`, naming gate via `hostrt::naming_on`, `held_clause`), `hostrt.rs` (`naming_on`), `crates\victory-hle\src\arena_free_hook.rs` (the hook: `callhook::hook_entry` at title+0xBFAFB0 with prologue `56 48 83 EC 20`, refused unless BLAKE3 = b99f876b and the bytes match; reads only `rcx`; `catch_unwind` so nothing unwinds into the title), `apps\victory\src\run.rs` (install beside `console_latch`), `CHANGES.md`. The offset and the event are Larp's (table `crates/larp-game/src/hooks.rs` for b99f876b, `rt.rs freed`; GPL-3.0-or-later, credited); the hook is our existing observe-only entry hook, not Larp's detour.

### Safety (same as MEM-GROW-FIX-1, plus the title's own statement)
- Ending drops only the two maps' references. Every top level submitted while the record was in run order holds it (`fill_table` superset); trace lists hold the top levels they bound; build / copy lists keep what they name until reset. So no buffer goes while a list that can read it may run (test: the buffer stays while a top level built before the free holds it, goes when it lets go).
- The title calls `xmem_free_bvh` only after the GPU's last use (GX-A10; its deferred free list). We act at that call, before the title's own code returns the range to the arena, so the range cannot have been handed out and built into again before our end (no race with a new record at that address; a new build there afterwards is a fresh record, tested).
- Only a record that STARTS at the address ends; inside-a-record and no-record are counted and end nothing.
- A top level built after the end resolves no entry for it: an inactive instance, counted on the card as "naming no host structure" (RT-MISS-1), never a freed address (RT-A16 kept).
- Canary: in `count`, a read-back batch submitted AFTER the free (its ticket > the free's ticket) that names the record = `NAMED AFTER THE TITLE FREED IT` (must be 0; a batch submitted before the free is legal and not counted, tested). In `1` that count is structurally 0 (an ended record is in no later table), so its observer is the shadow line's `naming no host structure N per frame` against the `count` phase's figure (say so; never read the `1`-phase 0 as evidence).
- Ended then named again by the title: it cannot be rebuilt by us (RT-A16, inputs not kept: I_Lim); it stays a counted miss. With the title's own free as the trigger this is the title naming freed memory, which the canary in `count` measures first.

Contracts: GX-A10, RT-A12, RT-A16 KEPT; RT.md sec. 5 k4 IMPLEMENTED (it was "optional, CNF's way, exe hash checked": both checks are in); GX-A31(a) SILENT (raw memory: we follow the title's order as the console does); host memory only, nothing title-visible: SILENT for the title (the hook reads `rcx`, restores every register, runs the displaced prologue). Stricter than the contract: only the exact start ends.

### Admission line (shadow line, every window; empty when off)
`; title's structure-arena frees (VICTORY_HOST_RT_ARENA_FREE=count|1, RT.md k4, MEM-GROW-FIX-2): hook on xmem_free_bvh placed | NOT PLACED (why): nothing observed ...; calls N (x a frame) = at a record's start: built bottom B + top T + rehydrated R + inside a record, not its start (kept) I + no record Z + unaccounted 0; of the S at a start: would end W (MB; count: nothing ends) | ended E (MB; run order: the same / another built there / none) + unaccounted 0; since the start: calls, ended N (MB); NAMED AFTER THE TITLE FREED IT x in this window, y since the start (must be 0)[ NO CALLS in this window ...]`
Positive control: `calls` > 0 while moving with `hook ... placed`; `NOT PLACED` and `NO CALLS` are said in words, never a bare 0.

### Must-fail tests
- `hostrt::arena_free::tests::arena_free_mode_parses`; `arena_free_clause_balances_and_says_not_observed` (a call met nowhere shows as unaccounted 1; NOT PLACED / installer never ran / NO CALLS said in words).
- `hostrt::build::tests::arena_free_ends_the_built_record_at_its_start` (Windows; the real maps): off counts and ends nothing; `count` ends nothing, counts would-end, marks the ticket; canary counts a batch submitted after the free and not one before; inside-not-start and no-record counted, nothing ends; `1` ends the built record in both maps (FAILS without the fix: before it only an OS free or an overlapping build ended it); another record stays; its buffer stays while a top level built before the free holds it and goes when that lets go; a new build at the address is a fresh, unmarked record.
- `hostrt::build::tests::arena_free_held_clause_splits`.
- `victory-hle arena_free_hook::tests::arena_free_hook_refuses_another_build_or_other_bytes` (refused for another build or other prologue bytes).

### Test result
Through `tools\lock` (own CARGO_TARGET_DIR in the worktree, deleted after), logs `W\logs\mem-grow-fix-2-test1.log`, `-test2.log`:
- 09:07-09:08 `cargo test -p victory-gpu -p victory-hle --lib -- hostrt::arena_free hostrt::build::tests arena_free_hook every_victory_variable_read_is_declared --test-threads=1`: victory-gpu **38 passed, 1 failed** = `switches::tests::every_victory_variable_read_is_declared`, naming only other tasks' variables (CARD_STEPS_COUNT / _LEARN, LATE_FILLS, LEARN_FORGET, RT_DUMP_DIR, SHADER_XLATE_FAST_HASH, TWIN_HYBRID_MAP, TWIN_OFFSETS_MAP, TWIN_RANGES_RULE, XLATE_FAST_SOURCE; LANE_SPLIT to take off the unregistered list): none is `VICTORY_HOST_RT_ARENA_FREE`. Of the 38: the 4 new ones and all of hostrt::build::tests incl. FIX-1's `mem_grow_fix_sweep_ends_only_dead_unnamed_records` and the WARP naming pass.
- 09:08 `cargo test -p victory-hle --lib -- arena_free_hook`: **1 passed**.
- 09:09 `cargo check -p victory` (run.rs install line): **ok** (warnings only, none in the new files).

## 3. S3: one launch for MAX

- Exe: the next train with `max/mem-grow-fix2`. Profile: Play-reflect27 (= reflect26 + `VICTORY_HOST_RT_SWEEP=1`, Series X + host RT shadow), with `VICTORY_HOST_RT_ARENA_FREE=count` for the FIRST launch. `VICTORY_LOG` must keep `victory_gpu::hostrt=info` (the shadow line carries every clause below) and `victory_gpu::memgrow=info` (card memory by owner); the installer's own result is a `println` (`arena free  ...` in the console / log) and a `victory_gpu::hostrt` warn line when NOT placed.
- Route: as 085325: start scene ~1 min, then 4-5 teleport hops (gun shop / -1600,-5000 / -1100,-4500 / -600,-4000 / reference spot), ~1 min each.
- Lines (shadow line, every ~120 frames), in order:
  1. `title's structure-arena frees (... count ...): hook on xmem_free_bvh placed` (else NOT PLACED + why: stop, tell me). `calls` > 0 after the first hop (positive control); `unaccounted 0` both places.
  2. `at a record's start: built bottom B` per window vs `records by kind ... built bottom N`: S1 settled when B over a hop-to-hop stretch is of the order of the built records that piled up (085325: +600-700 per hop). `inside a record, not its start` ~0 (if large: the keying needs the arena's size entry; tell me). `no record` = frees of ranges we never built (refused builds, instance-ring blocks): any size is fine.
  3. CANARY (count): `NAMED AFTER THE TITLE FREED IT 0 ... since the start` must stay 0. Non-zero: the title names memory it gave back (or our keying is wrong): `1` stays DO NOT RUN; stop and tell me.
  4. `of those held without a record (MEM-GROW-FIX-2): by a live top level's holds N + by lists ...`: which part carries the 1,099-buffer spike (1d).
- Then `VICTORY_HOST_RT_ARENA_FREE=1` (relaunch; launch-only, I_Lim: the switch goldens) on the same route if count's canary is 0 and `would end` is > 0 while hopping:
  - `ended ... since the start` rising; `records by kind` built bottom falling back after each hop instead of piling (085325: 439 -> 866 -> 1,631 -> 1,574 -> 2,270); `structure buffers alive` MB.
  - `card memory by owner ... host ray tracing structures` (085325: 45 -> 250 -> 370 -> 456 -> 499 MB over 3.5 min; 073029: 1,060 MB at 9 min).
  - Expected (GUESS, from the run's per-place numbers): host RT structures hold about one place's set, ~150-300 MB while moving (built ~140-280 MB at a place + rehydrated ~40-120 MB, minus overlap), flat across hops, instead of climbing ~120 MB a hop. Not a claim before the launch.
  - CANARY in `1` (stop at once, `play-coolfox\STOP-RUN`): `naming no host structure` per frame above the `count` phase's figure (085325: 0.0-1.0 a frame) for two windows; any device removal (compare its time with the last `ended` window, as FIX-1 sec. 3).
- Stop when: count has 3 windows standing + 3 hops with lines 1-4; `1` has 3 hops with `ended` > 0 and the canary at 0.

## 4. Sources
- Code graph: queried (`hostrt build freed records put`): the snapshot resolves the names to other modules (lazy.rs, memclass.rs); the hostrt sites are newer than the snapshot, so they were read in the worktree (rg + Read).
- Kit graph: queried (structure memory free / reuse after fence): BVH-builder page only; the allocator is title code. Rule applied: GX-A10 through docs\contracts.
- Notes / contracts: MEM-GROW-1.md, MEM-GROW-FIX-1.md (read in full), WORKBOARD 08:58 / 09:05 / 09:10 / 09:20; docs\contracts\RT.md sec. 5 (k1-k6; k4 is this), RT-A12, RT-A16, GX-A10, GX-A31. HOST-RT-1.md: its lifetime paragraph is the module header of build.rs (read there).
- Larp (`ref\larp-20261207`, read only): the event and offset (`crates/larp-game/src/hooks.rs` bvh_free for b99f876b; `crates/larp-gpu/src/rt.rs freed`, `bvh.rs`); no code taken; credited in CHANGES.md and the module headers.
- Exa: not used. No driver / D3D12 behaviour is claimed beyond what the code already keeps (a buffer lives while a list that names it is not reset).
