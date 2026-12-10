# Files in research/10-larp

The Larp work: LARP-*, DC-*, VOLFOG-*, MESH-ALLOC-*, VODKA-SCOUT-1.

Listing only (title = first heading of the note). Inside each note its own labels apply (KIT / MEASURED / CODE / EXA /
GUESS; H_Lim / I_Lim / U_Lim). Notes are historical: a later note or board line can overturn an earlier one.

| file | source last changed | title | redactions |
|---|---|---|---|
| [DC-ARCH-1.md](DC-ARCH-1.md) | 2026-12-10 18:02 | DC-ARCH-1: rendering architecture — native culling / geometry / lighting, and temporal reprojection with explicit history validity | banner=1 kit-path=1 |
| [DC-NATIVE-1.md](DC-NATIVE-1.md) | 2026-12-10 17:16 | DC-NATIVE-1: native compute replacement framework + pilot f8425d3c (CS_MatMulAlignedOperation) (Opus 5.5, 12-10, no game) | banner=1 |
| [DC-NATIVE-2.md](DC-NATIVE-2.md) | 2026-12-10 18:12 | DC-NATIVE-2: native replacements for GI final gather (940c2635, 2dc364df + siblings), probe temporal resolve 34fb51b8, tiled cascaded shadows be6ce5d8 (Opus 5.5, 12-10, no game) | banner=1 |
| [DC-PROFILE-1.md](DC-PROFILE-1.md) | 2026-12-10 16:50 | DC-PROFILE-1: the GPU-profiling instrument — full program census, Nsight GPU Trace recipe, PresentMon | banner=1 personal=4 workspace=1 |
| [DC-SCHED-1.md](DC-SCHED-1.md) | 2026-12-10 17:27 | DC-SCHED-1: GPU scheduling census + the buffer-barrier narrowing (qwen4-max, 12-10; no game) | banner=1 kit-path=4 kit-quote=2 |
| [DC-SPEC-1.md](DC-SPEC-1.md) | 2026-12-10 17:16 | DC-SPEC-1: shader specialization keyed to proven runtime invariants | banner=2 kit-quote=1 |
| [LARP-1.md](LARP-1.md) | 2026-12-05 20:32 | LARP-1: the 'larp' VIctory fork (src.zip from the user, 12-05 20:5x) | banner=1 |
| [LARP-120-1.counts/kinds-top.md](LARP-120-1.counts/kinds-top.md) | 2026-12-09 03:28 | \| # \| kind (hash8) \| console program name(s) \| pass \| ms/frame (all windows) \| ms when listed \| windows listed \| stretches/frame \| | - |
| [LARP-120-1.md](LARP-120-1.md) | 2026-12-09 03:32 | LARP-120-1: where Larp's 27 ms card frame goes, the four routes to native 120 fps, and the top route designed | banner=2 personal=1 |
| [LARP-120-2.md](LARP-120-2.md) | 2026-12-09 12:04 | LARP-120-2: uncap port, full card census, LARP_AMORTIZE (Sonnet 5.5, acct 7, 2026-12-09) | banner=2 |
| [LARP-84K-1.md](LARP-84K-1.md) | 2026-12-07 19:48 | LARP-84K-1: why Larp "prepares 84,000 pipelines" and we prepare 5,351 (Opus 5.5, 2026-12-07 ~19:40-20:2x; no game, no build, no code change) | banner=1 |
| [LARP-ASYNC-SUBMIT-1.md](LARP-ASYNC-SUBMIT-1.md) | 2026-12-10 12:39 | LARP-ASYNC-SUBMIT-1: upstream [larpcity/larp #1959](https://github.com/larpcity/larp/pull/1959) on our deferred-lists line | banner=1 |
| [LARP-CACHE-KEY-1.md](LARP-CACHE-KEY-1.md) | 2026-12-09 19:01 | LARP-CACHE-KEY-1: per-program shader cache key for Larp's translator switches | banner=1 personal=1 |
| [LARP-CACHE-KEY-2.md](LARP-CACHE-KEY-2.md) | 2026-12-10 00:16 | LARP-CACHE-KEY-2: a shader cache key that follows only the code a translation runs | banner=1 personal=1 |
| [LARP-CARD-SCOUT-1.md](LARP-CARD-SCOUT-1.md) | 2026-12-07 09:56 | LARP-CARD-SCOUT-1: why Larp's card work is 7-10 ms a frame lighter than ours (Opus 5.5, 2026-12-07 ~10:2x; no game, no cargo, no code) | banner=1 |
| [LARP-DECONSOLE-1.md](LARP-DECONSOLE-1.md) | 2026-12-09 23:55 | LARP-DECONSOLE-1: new routes to deconsole the console title in Larp rc3 (Opus 5.5, acct 3; 2026-12-09 23:45-00:3x) | banner=2 kit-path=3 kit-quote=1 kit-text=1 |
| [LARP-DEFER-LISTS-1.md](LARP-DEFER-LISTS-1.md) | 2026-12-10 12:03 | LARP-DEFER-LISTS-1: upstream #3863 LARP_DEFER_LISTS ported onto the play line (Opus 5.5; no game, nothing pushed) | banner=1 |
| [LARP-ECL-1.md](LARP-ECL-1.md) | 2026-12-10 06:57 | LARP-ECL-1: what Larp does inside the title's ExecuteCommandLists, and whether it holds the frame | banner=2 |
| [LARP-FORKS-SCOUT-1.md](LARP-FORKS-SCOUT-1.md) | 2026-12-07 08:33 | LARP-FORKS-SCOUT-1: what Larp upstream and its forks did since 1e2ebf4 that we do not (Opus 5.5, 2026-12-07, no game) | banner=1 |
| [LARP-FREECAM-CUTSCENE-1.md](LARP-FREECAM-CUTSCENE-1.md) | 2026-12-08 16:20 | LARP-FREECAM-CUTSCENE-1: the nocine hand-back and the cutscene watch, in full, onto Larp v1.2.4 | - |
| [LARP-FREEZE-1.md](LARP-FREEZE-1.md) | 2026-12-08 18:41 | LARP-FREEZE-1: why LarpCity v1.2.4 froze twice at about 2 h (title thread 35696 spinning in a range-allocator free) | banner=1 personal=2 |
| [LARP-HOLD-1.md](LARP-HOLD-1.md) | 2026-12-07 19:31 | LARP-HOLD-1: Larp's pipeline hold (menu + render phases) ported behind VICTORY_LARP_HOLD (2026-12-07) | banner=1 |
| [LARP-MEM-1.md](LARP-MEM-1.md) | 2026-12-07 22:50 | LARP-MEM-1: Larp's memory model whole, one profile + offline self-check (Opus 5.5, 2026-12-07 22:4x, no game, no build) | banner=1 |
| [LARP-MEM-CARD-1.md](LARP-MEM-CARD-1.md) | 2026-12-09 18:23 | LARP-MEM-CARD-1: does Larp's memory routing cost CARD time? (Opus 5.5, 2026-12-09 18:2x, research + design only, no build, no run) | banner=1 personal=1 |
| [LARP-MEM-CARD-2.md](LARP-MEM-CARD-2.md) | 2026-12-09 19:02 | LARP-MEM-CARD-2: three memory-route switches for Larp's card time (Opus 5.5, 2026-12-09 18:2x-19:xx, implementation, no game run) | banner=1 |
| [LARP-MESH-COUNTS-1.md](LARP-MESH-COUNTS-1.md) | 2026-12-10 11:42 | LARP-MESH-COUNTS-1: LARP_MESH_REAL_COUNTS, mesh output counts from the program's allocation request (Opus 5.5; no push, no game run) | banner=1 |
| [LARP-NIGHT-N0610.md](LARP-NIGHT-N0610.md) | 2026-12-10 10:00 | LARP-NIGHT-N0610: overnight arms on larp-ck2 | banner=1 |
| [LARP-OMM-1.md](LARP-OMM-1.md) | 2026-12-08 22:23 | LARP-OMM-1: DXR 1.2 opacity micromaps in Larp behind LARP_RT_OMM (Sonnet 5.5; no game run by the agent, nothing pushed) | banner=1 kit-path=1 personal=2 |
| [LARP-OMM-2.md](LARP-OMM-2.md) | 2026-12-09 12:31 | LARP-OMM-2: make LARP_RT_OMM bake (Sonnet 5.5, acct 7; no push, no posting, no game launch) | banner=1 |
| [LARP-OMM-3.md](LARP-OMM-3.md) | 2026-12-09 12:53 | LARP-OMM-3: make LARP_RT_OMM bake, part 3 (Sonnet 5.5, acct 7; no push, no posting, no game launch) | banner=1 personal=1 |
| [LARP-OMM-4.md](LARP-OMM-4.md) | 2026-12-09 14:25 | LARP-OMM-4: OMM bake throughput, read-back overhead, queue accounting (Sonnet 5.5, acct 7 then acct 6; no push, no posting, no game launch) | banner=1 |
| [LARP-OMM-5.md](LARP-OMM-5.md) | 2026-12-09 19:21 | LARP-OMM-5: OMM hang 0x887A0006 and flicker at a0cc3b0 (Sonnet 5.5, acct 3, resume 2; no push, no posting, NO game launch) | banner=1 |
| [LARP-PATH-1.md](LARP-PATH-1.md) | 2026-12-08 11:51 | LARP-PATH-1: Larp's whole frame-preparing memory path as ONE unit under VICTORY_LARP_PATH | banner=1 personal=2 |
| [LARP-PIECES-1.md](LARP-PIECES-1.md) | 2026-12-07 19:05 | LARP-PIECES-1 gate 1: access census, fallback after exposure, contract exceptions (Opus 5.5, 2026-12-07, no game, no build) | banner=2 |
| [LARP-PORT-CARD-1.md](LARP-PORT-CARD-1.md) | 2026-12-08 15:11 | LARP-PORT-CARD-1: card-time wins ported into Larp (code only, nothing built or run) | banner=1 |
| [LARP-PORT-QOL-1.md](LARP-PORT-QOL-1.md) | 2026-12-08 15:26 | LARP-PORT-QOL-1: teleport, time of day, free-fly camera onto Larp v1.2.4 | - |
| [LARP-RC3-COMBO-1.md](LARP-RC3-COMBO-1.md) | 2026-12-09 21:26 | LARP-RC3-COMBO-1: DLSS RR, weather progression, LARP_FRAME_RATE, LARP_AMORTIZE onto rc3 (Opus 5.5, acct 7; no game launched) | banner=1 |
| [LARP-RC3-PLAY-1.md](LARP-RC3-PLAY-1.md) | 2026-12-09 19:39 | LARP-RC3-PLAY-1: Larp v1.3.1-rc.3-test1 + LARP_RT_COUNTS_VRAM on by default (Sonnet 5.5; no game launched) | banner=1 |
| [LARP-RC3-STACK-1.md](LARP-RC3-STACK-1.md) | 2026-12-09 21:07 | LARP-RC3-STACK-1: shader switches, cache key, OMM fix and mem-card switches onto rc3 (Opus 5.5, acct 7; no game launched) | banner=1 |
| [LARP-REF-1.md](LARP-REF-1.md) | 2026-12-07 08:25 | LARP-REF-1: Larp's own build on this PC, the number behind "Larp level" (MAX, 2026-12-07 08:17-08:24) | banner=1 |
| [LARP-RQ-CARD-1.md](LARP-RQ-CARD-1.md) | 2026-12-10 16:29 | LARP-RQ-CARD-1: where Larp's card time goes, and the GPU-side opportunities ranked by card ms/frame | banner=2 personal=1 |
| [LARP-RQ-CPU-1.md](LARP-RQ-CPU-1.md) | 2026-12-10 16:28 | LARP-RQ-CPU-1: CPU-side opportunities for Larp in heavy scenes, ranked | banner=2 personal=1 |
| [LARP-RQ-CROSS-1.md](LARP-RQ-CROSS-1.md) | 2026-12-10 16:27 | LARP-RQ-CROSS-1: VIctory performance mechanisms with measured wins that Larp lacks | banner=2 personal=1 |
| [LARP-RQ-MEM-1.md](LARP-RQ-MEM-1.md) | 2026-12-10 16:29 | LARP-RQ-MEM-1: Larp's memory traffic and placement as a frame-time cost | banner=1 kit-quote=1 kit-text=1 personal=1 |
| [LARP-RQ-RT-1.md](LARP-RQ-RT-1.md) | 2026-12-10 16:34 | LARP-RQ-RT-1: the ray-tracing cost in Larp and how to cut it on the RTX 5080 | banner=2 kit-path=4 |
| [LARP-RQ-SETTINGS-1.md](LARP-RQ-SETTINGS-1.md) | 2026-12-10 16:31 | LARP-RQ-SETTINGS-1: frame-time wins from configuration (no code) — Larp switches, game settings, upscaler/resolution, driver/OS, pacing | banner=2 personal=1 |
| [LARP-RQ-STUTTER-1.md](LARP-RQ-STUTTER-1.md) | 2026-12-10 16:37 | LARP-RQ-STUTTER-1: Larp frame-time SPIKES (p99, hitches, stutter), not the average | banner=2 personal=1 |
| [LARP-RQ-UPSTREAM-1.md](LARP-RQ-UPSTREAM-1.md) | 2026-12-10 17:03 | LARP-RQ-UPSTREAM-1: upstream larpcity/larp + forks perf sweep vs our test line c9f4408 | banner=2 |
| [LARP-RT-GRAIN-1.md](LARP-RT-GRAIN-1.md) | 2026-12-08 16:19 | LARP-RT-GRAIN-1: what in Larp v1.2.4 can make "HDR(?) flicker in dark areas and general ray graininess" (Sonnet 5.5; no game, no build, no push, no source edit) | banner=1 personal=1 |
| [LARP-SEND-1.md](LARP-SEND-1.md) | 2026-12-07 20:50 | LARP-SEND-1: the LARP pieces' send cost and ask cost (Sonnet 5.5, 2026-12-07 ~20:0x) | banner=1 |
| [LARP-SGPR-UNIFORM-1.md](LARP-SGPR-UNIFORM-1.md) | 2026-12-10 08:48 | LARP-SGPR-UNIFORM-1: console scalars re-asserted uniform (LARP_SGPR_UNIFORM), kill test | banner=1 kit-quote=2 |
| [LARP-SHADER-1.md](LARP-SHADER-1.md) | 2026-12-09 13:18 | LARP-SHADER-1: cutting the cost of Larp's shader translation on the RTX 5080 | banner=2 |
| [LARP-SHADER-2.md](LARP-SHADER-2.md) | 2026-12-09 17:06 | LARP-SHADER-2: why Larp's translated programs run at low occupancy on the RTX 5080, and LARP_MESH_LOOP | banner=1 |
| [LARP-SLOWDOWN-1.md](LARP-SLOWDOWN-1.md) | 2026-12-10 17:05 | LARP-SLOWDOWN-1: "after the really heavy scenes the performance drops and never recovers" (user 12-10 16:3x) | banner=1 |
| [LARP-STALL-1.md](LARP-STALL-1.md) | 2026-12-07 19:28 | LARP-STALL-1: the 3 s frame with LARP pieces live (Opus 5.5, 2026-12-07 ~19:3x) | banner=1 |
| [LARP-STUTTER-PORT-1.md](LARP-STUTTER-PORT-1.md) | 2026-12-10 18:17 | LARP-STUTTER-PORT-1: port four open upstream hitch PRs behind switches | banner=1 |
| [LARP-THREADS-1.md](LARP-THREADS-1.md) | 2026-12-07 20:17 | LARP-THREADS-1: Larp's thread placement and 8 recording threads, behind switches (Sonnet 5.5, 2026-12-07 ~20:1x, no game, no push) | banner=1 |
| [LARP-TRACE-1.md](LARP-TRACE-1.md) | 2026-12-07 18:59 | LARP-TRACE-1: one refused streamed buffer, end to end (Opus 5.5, 2026-12-07 ~19:0x) | banner=1 |
| [LARP-UPDATE-1.md](LARP-UPDATE-1.md) | 2026-12-10 17:12 | LARP-UPDATE-1: make perf/larp-update compile, test, build | banner=1 |
| [LARP-XLATE-COST-1.counts/sample-table.md](LARP-XLATE-COST-1.counts/sample-table.md) | 2026-12-08 20:18 | \| kind \| ms/frame \| console instr \| host instr (x) \| legacy-mul guards (% host) \| umin clamps \| handle ops \| selects \| f16 conv \| host wave ops / barriers / LDS | - |
| [LARP-XLATE-COST-1.md](LARP-XLATE-COST-1.md) | 2026-12-08 20:20 | LARP-XLATE-COST-1: where Larp's shader-translation overhead goes, and what a translator-wide change is worth | banner=2 kit-path=1 personal=3 |
| [MESH-ALLOC-2.md](MESH-ALLOC-2.md) | 2026-12-10 18:26 | MESH-ALLOC-2: meshlet repack — cut the per-group VERTEX reservation 128 -> 64 | banner=1 kit-path=2 |
| [VODKA-SCOUT-1.md](VODKA-SCOUT-1.md) | 2026-12-10 17:11 | VODKA-SCOUT-1: skuza-oss/vodka fork sweep vs our Larp test line c9f4408 | banner=2 personal=1 |
| [VOLFOG-REWRITE-1.md](VOLFOG-REWRITE-1.md) | 2026-12-10 18:09 | VOLFOG-REWRITE-1: exact native rewrite of the volumetric fog compute programs (branch hand-back) | - |
