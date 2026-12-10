# DROP-TRUTH-1: the exact reasons for the dropped draws (Opus 5.5; 2026-12-07; no game run, nothing pushed)

Branch `max/drop-truth` (from integration 38e5db415; commits 56b255422 S2, b96d5723a S1/S3/S4 observers). Evidence run: 20261207-193929
(exe 38e5db415, `VICTORY_DROP_REASONS=1`, host RT shadow, `RT_SITES=host`, `PROGRAM_REPLACE=all`, `RT_WAVE_WIDE=chain`).
Labels: MEASURED / CODE / KIT / GUESS. Contract rules: `docs\contracts\RT.md` (RT-A*, RT-D*), `GX.md`.

## The ~100-145 drops a frame, by reason (MEASURED, run 193929, lines 2275-3156)
| reason | per frame | what it is | item |
|---|---|---|---|
| dispatch builder-off | 98.6-144.4 (22.1 in the first window) | the console structure builder's compute stages, dropped at `draw.rs` dispatch_inner (`pipeline::builder_runs()` false without `VICTORY_BVH_BUILDER=1`); the count line agrees: `builder dispatches 130.99 (0.00 ran)` | S1 |
| dispatch refused | 0.6-1.0 | one compute pipeline the driver refused (0x80070057) that the title binds every frame: 02384a60 CS_DefragHeap_ComputeRelocations | S2 |
| pending (being made) | 0 (absent) | not compilation stalls; MAX's run 195354 confirms 0 first-use stalls | - |
| empty vertex view | 0 | - | - |
| masked twin (outside the total) | 0-558.7 | NOT a drop: draws RUN with the sample-mask twin | S4 |
| not in the total: slot 0x1c8 / 0x218 | 25,450 + 2,689 calls at load (earlier runs) | failed Deserialize*PipelineStateX | S3 |

## [S1] builder-off: does host RT replace every output of the skipped builder dispatches?
**What the skipped dispatches write (KIT + CODE):** the finished structures at the title's destination addresses in
plain title memory (RT-A1, RT-A7 node layout); rehydrated structures in place over the dehydrated stream (RT-A5/A6);
top levels whose instances point at bottom levels (RT-A16); post-build information such as the compacted size, which the
title reads to size a compacting copy (RT-A11). With the builder off none of it is written: title memory keeps what the
allocation held (old bytes, dehydrated streams).

**Each reader and what it sees under host RT (run 193929's config):**
| reader (RT.md class) | sees | label |
|---|---|---|
| C1 node-test programs REPLACED by a Larp file (86 listed; every dispatched one replaced: run 180254 `dispatches 32.00 = replaced 32.00 ... unaccounted 0`, incl. 6d7fe774, 17829ac7, 559d9f01, a1b20bc4, afeea48b, e8c96235 = RT-CUBES-1's "S8" list, and collision caf96a32 at load) | the host top level by the view's address (`rtbind`) | MEASURED (180254) |
| C1 programs translated with host ray-query sites (`RT_SITES=host`, 7 programs) | the host top level | CODE (`rtbind.rs`) |
| C1 programs neither replaced nor fully sited | **the never-written title bytes**: `VICTORY_BVH_NO_HIT` unset + builder off -> `pipeline::structures_walked()` = true -> `draw.rs host_word` gives the node-test word 1 -> node tests read memory (`pipeline.rs` no_hit / structures_walked). This is the class the user confirmed by eye on 12-06 ("yea bvh it was": the character cubes). How many such programs run: **NOT OBSERVED** before this branch (the progreplace line counts only listed programs; the rtsites census was not logged). | CODE; count owed to the run |
| C2a by-address readers without a node test (V-buffer hit-triangle reads, header reads) | the same never-written bytes, if any reads a structure range | U_Lim: no program-level observer can tell a structure read from any other by-address read (RT.md G4) |
| C3 the DLL's own top-level builds (read bottom levels, TAPU) | dropped with the builder; the host builds its top levels over host bottom levels | MEASURED: `instances the host tracer can answer ... 100.00 %`, `naming no host structure 0.0` (both windows) |
| post-build info (RT-A11) | not written (stale title bytes) | CODE; MEASURED no consumer acted in the window: `copies clone 0.00 / compact 0.00` (no compacting copy sized by it). RT-D8 open |
| C4 title CPU reads of structure ranges | title bytes, not built bytes (already so with the builder on, RT-M1) | U_Lim: no observer exists (RT-A13 SILENT) |

**RT-MISS-1's 1,383 instances: NOT the same gap.** The 1,383 was the pooled counts buffer never cleared (RT-MISS-1,
fixed by ZERO_COUNTS fc492e3a8, in integration since 07:36). Run 193929 MEASURED `of 2986.2 listed a frame answered
2986.2 (100.00 %) + no host structure 0.0` and `of 2641.8 ... 100.00 %`. Every instance the host tracer is asked about
names a host structure; the builder-off gap is on the READER side (C1 unserved programs, C2a, post-build), not the
instance side.

**Contract:** the user's S1 sign-off (HOST-RT-1 sec. 7a, C1: "No consumer may accidentally read the obsolete console
representation") and RT-D4 / RT-D10 (an unreplaced C1 / C2a reader may not run over a structure with no console bytes)
are the rules; RT-D4's guard is open (not built). So the default play config BREAKS RT-D4 for every unserved C1 program.

**Built (switch-free observer, prints only with `VICTORY_DROP_REASONS=1`; off = one `OnceLock` read per site):**
`droptruth.rs` + hooks at the direct and indirect dispatch sites and the draw site. Appended to the drop-reasons line:
`structure readers while the console builder has not run (DROP-TRUTH-1 S1): N = replaced R + sites S + built B + no-hit H
+ UNBUILT U; unaccounted 0; UNBUILT by program <hash:rate ...>` (`NOT OBSERVED` when no reader ran in the window).
Positive control: `replaced` > 0 in any host-RT window (the replaced tracers dispatch every frame).
**The fix:** U > 0 names the programs. Containment now: `VICTORY_BVH_NO_HIT=1` (existing; live `bvh_no_hit`): their node
tests answer no hit instead of reading never-written bytes; RT-D4 (iii) allows that only for cosmetic readers (the
gameplay reader caf96a32 is replaced, MEASURED). The real fix is a replacement for each named program (size per program:
unknown until named, I_Lim). If U = 0 in the run, every C1 reader is served and S1's only open parts are C2a / C4
(U_Lim) and the post-build info (RT-D8, open).

## [S2] dispatch refused: 6 compute pipelines, one bound every frame
- Which (MEASURED, 193929 lines 62-1001; same six in every run since 12-06): 02384a60 CS_DefragHeap_ComputeRelocations
  (bound every frame: the 0.6-1.0), 6b82bc7d CS_CollectTriangles_Meshlets, 407eca66 / 5e3dd99e / 57f1b81d (particle
  CS_Emit_Dynamic_Model family) and ae0deeaf.
- Why D3D12 refuses (CODE + MEASURED): their translation asks `WaveSize(64)` (console wave64 code that crosses 32-lane
  halves: `lower.rs` ~2118-2230 keeps 64 when the paired form is not tried and the program reads other lanes); the 5080 runs
  32-lane waves only (H_Lim of the card), so `CreateComputePipelineState` fails E_INVALIDARG. `wavedep::too_wide` names this.
- What the title loses: the heap defragmentation's relocation pass every frame (its outputs never written; the title's
  next passes read stale relocation data: GUESS at the visible effect) and four particle / meshlet passes when used.
- Existing fix nobody launched: `VICTORY_RT_WAVE_WIDE=dependent` (WAVE-EXACT-1/2) retakes too-wide translations wave-wide.
  It also re-forms 29 approximate programs (a picture change). **Fix 1 built:** `VICTORY_WAVE_TOO_WIDE=1` (launch;
  default unset): only the too-wide rule of `dependent`.
- MEASURED offline (book test `drop_truth_refused_six_fit_32_lanes_wave_wide`, `wavecensus.rs`, the played programs from
  the book): control = all six as played ask 64 lanes. Under the too-wide rule the four particle programs (407eca66,
  5e3dd99e, 57f1b81d, ae0deeaf) translate wave-wide, exact, 32 lanes. 02384a60 and 6b82bc7d have NO 32-lane form
  (`VICTORY_WAVE_WHY=1`: LDS shared in 128- / 1024-thread groups with an LDS read and write in one lane-branch region,
  the lane mask used as data, `v_mbcnt`, `v_readlane`).
- **Fix 2 built (02384a60, the every-frame one):** `VICTORY_CODE_SPLICE=1` (launch; default unset), ported from Larp
  (CNF, GPL-3.0-or-later, 1e2ebf4, by_hash `Code` + its defrag-scan words; credit: Larp). The DefragHeap scan
  (bytes 0xcc..0x5dc: a serial walk of the heap's blocks spread over a 64-lane wave) is swapped, before decoding and only
  on a 32-lane host, for console code that does the same walk with one lane per console wave and no cross-lane
  instruction (same blocks read, same LDS words, same counts). MEASURED offline: with the switch 02384a60 translates
  with no WaveSize (wave [0, max]) and the book test's expectation flips (without it: not run; with it: runs).
- **6b82bc7d CS_CollectTriangles_Meshlets: still no form. Blocked, I_Lim:** Larp's recipe is a lowering rule
  (OWN_BARRIERS: the program's own barriers instead of the console wave's lock-step, plus a half-wave append), a change
  inside `lower.rs`, not ported here. It is not the every-frame refusal (02384a60 is).
- Cache: both switches sit in the WAVE-DEP part of the translator key (`shader_cache.rs` region, `code_splice.rs` /
  `defrag_scan.rs` in DEP_FILES): unset = the same `VICTORY_TRANSLATOR` key as before (checked: the keyed text of every
  touched keyed file is identical to the base). Set = a different key: the first launch with them translates cold.
- Tests (all through tools\lock, module filters): droptruth + dropwhy 10 passed; wavedep + shader_cache 6 passed;
  code_splice 2 passed; book test without the splice 1 passed (02384a60 and 6b82bc7d expected formless), with
  `VICTORY_CODE_SPLICE=1` 1 passed (only 6b82bc7d expected formless). The first book run before the splice failed as
  designed (the must-fail case).
- Contract: the program's results are the title's own code (SILENT beyond its semantics); the wave-wide form is the
  console's 64-lane semantics (GDKX-WAVE64). Today the title's dispatch is silently not run: that is the violation.

## [S3] slots 0x1c8 / 0x218
- What (KIT, the device table): 0x1c8 = DeserializeGraphicsPipelineStateX, 0x218 = DeserializeComputePipelineStateX:
  a pipeline from an offline-serialized blob, never compiled at runtime. The kit makes a refusal a documented outcome
  ("an older blob may be refused with an error; rebuild it"), so returning a failure keeps the contract (MAX-KITCHECK-1).
- What the title creates through them (MEASURED earlier runs, MAX-GDKX-BADSTATE-1): a burst at load, 25,450 graphics +
  2,689 compute calls in ~1.3 s, 21,509 distinct code blocks; descriptions = our root signature, a 0x184-byte packet,
  metadata, then {code, size, metadata, size} per stage (run 193929 lines 63-192).
- What it loses: unknown until now. Our log line says "the title goes without this pipeline", but that was never shown.
  GUESS against it: the compute count (2,689) is close to the 2,763 compute programs the title creates through
  CreateComputePipelineState, which suggests it falls back. **Observer built** (S3 segment of the drop-reasons line, once
  the totals move): per thread, a failed deserialize followed by a create of the same kind before the next deserialize.
- Implementation: compute exists behind `VICTORY_DESERIALIZE_COMPUTE=1` (packet -> container; never judged). Graphics
  needs the 0x184-byte hardware packet decoded into raster / blend / depth / formats state: U_Lim (layout not in the
  kit pages read) and well over ~500 lines: NOT BUILT, stopped per the brief. Only worth building if the observer says
  `not followed` for a real share.

## [S4] masked twin (0-558.7 a frame)
- What (CODE, `draw.rs` prepare_for, `dropwhy.rs` MASKED): NOT skipped work. It counts draws RUN with the sample-mask
  twin: the console's per-quad `OMSetSampleMaskX` (bit 16i = pixel i of each 2x2 quad on a 1-sample target) emulated by a
  pixel program that discards the masked pixels (`VICTORY_COVERAGE_FIX`, default on). MEASURED samples: masks 0x9 / 0x6 /
  0x2 / 0xe on mesh cf43bdbf + pixel 573d1857 (dither patterns: LOD cross-fade). Peaks = windows with many fading draws.
- Contract: GX-A27 (a new graphics pipeline resets the mask) kept (`set_pipeline` clears it); the mask rule itself kept
  exactly for 1-sample targets.
- Gap found (CODE): while a twin is being made, the draw takes the PLAIN pipeline and draws every pixel, including those
  the title masked out, and nothing counted it. Now counted: `draws under a sample mask (DROP-TRUTH-1 S4): N = with the
  twin T + WHOLE, twin not made W`. W > 0 for more than the first frames of a new pipeline = a fix (make the twin before
  first use) is worth it.

## What MAX's run reads (one launch <= 60 s; no picture change unless a fix switch is on)
Switches: the play profile + `VICTORY_DROP_REASONS=1` + `VICTORY_WAVE_TOO_WIDE=1` + `VICTORY_CODE_SPLICE=1` (S2's
fixes; they change the translator key: the first launch with them translates cold, so leave the load time out of any
timing).
- `drops by reason` line: `dispatch refused` 0.0 and no `host pipeline refused` for 02384a60, 407eca66, 5e3dd99e,
  57f1b81d, ae0deeaf; one may remain for 6b82bc7d (blocked, I_Lim); log `wider waves than the device: translated again
  ... taken=true` for the four particle programs.
- same line, S1 segment: `UNBUILT` count and its programs; `replaced` > 0 (control). If UNBUILT > 0: flip live
  `bvh_no_hit` on for a window: those move to `no-hit`.
- S3 segment (after the load burst): graphics / compute `followed by a create` vs `not followed`.
- S4 segment: `WHOLE, twin not made`.
- Picture: S2's fix changes what the title draws (defrag relocations, particles): 30-frame sheet per CLAUDE.md.

## Scope
| id | status | evidence / blocker |
|---|---|---|
| S1 | done (evidence + observer); fix = containment switch existing + per-program replacements owed | see S1; RT-MISS-1 not the same gap (100.00 % answered, MEASURED); unserved C1 count owed to the run; C2a / C4 U_Lim; post-build RT-D8 open |
| S2 | done for 5 of 6 (fix switches + tests; awaits run); 6b82bc7d blocked I_Lim | six WaveSize(64) pipelines refused by a 32-lane card (H_Lim of the card, not of the work); `VICTORY_WAVE_TOO_WIDE=1` (4 particle programs) + `VICTORY_CODE_SPLICE=1` (02384a60, Larp's splice); 6b82bc7d needs Larp's OWN_BARRIERS lowering rule in `lower.rs` (I_Lim, not ported) |
| S3 | blocked (U_Lim) | identified (Deserialize*PipelineStateX), contract kept by failing; fallback observer built; graphics implementation U_Lim (packet layout) and > 500 lines; compute exists behind VICTORY_DESERIALIZE_COMPUTE=1 |
| S4 | done | not a drop: draws run with the mask twin; GX-A27 kept; the uncounted whole-draw gap now counted |
