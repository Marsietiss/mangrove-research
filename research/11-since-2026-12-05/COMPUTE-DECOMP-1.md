# COMPUTE-DECOMP-1: what the ~10-13 ms of title compute is (Opus 5.5, acct 6, 2026-12-07 15:23-15:4x)

No game launched, no build, no cargo. Read-only. The only files written are this note and one board line.
Labels: MEASURED (log line, run named) / CODE (file:line, build-integration 84fefc132) / EXA (web, untrusted) / KIT (GDKX, own words) / GUESS (arithmetic or expectation).
Limits: H_Lim / I_Lim / U_Lim as in CLAUDE.md.

## Answer first

1. **Title compute is a flat field of ~450-620 small dispatches a frame, not a few heavy passes.** MEASURED, per-kind card stamps:
   - At the 1,280-draw start spot (run 152059 phase B), dispatches cost **11.05 ms**. Only **5 kinds are ≥ 0.2 ms (2.57 ms)**.
   - The rest is spread: **48 kinds at 0.05-0.2 ms (4.03 ms)**, **229 kinds under 0.05 ms (3.83 ms, ~330 dispatches)**, and an unprinted 0.48 ms.
2. **It does not follow the scene.**
   - Same exe, same scale, same launch, one teleport apart: draws fell 21.8 -> 3.9 ms (-82 %). Dispatches fell only 14.1 -> 11.0 ms.
   - The 308 kinds present at both spots cost 11.41 -> 10.24 ms (**-10 %**).
   - The pixel side was barely tested. The "0.58 scale" is of a **3840x2160** output: the scene went 2560x1440 -> **2227x1252**, only **-24 % pixels**, and the title also changed renderers (6 -> 7, with a 4x bigger shadow atlas, 1024x4096 -> 2048x8192). So "compute does not scale with render scale" is a weak result. The real result is "**it does not scale with geometry**".
3. **A per-dispatch floor is a large part of it.**
   - MEASURED: the cheapest dispatches cost **5 µs** each (p10 in all three windows). BatchCullInitArgs `9146291b` runs 31-54 times a frame at **6 µs** each, for nearly empty work. The median dispatch costs 10-12 µs.
   - GUESS (MEASURED floor × MEASURED count): **2.2-3.1 ms a frame is floor alone** (445-623 printed dispatches × 5 µs).
   - What makes the floor is not split yet: launch + drain behind our **global UAV barrier**, or the stamps themselves (U_Lim).
   - CODE `list.rs:895-959`: **every title barrier that names a buffer becomes a null-resource (global) UAV barrier on the host.** Each such barrier drains all shader work in flight before the next dispatch starts.
4. **Translation ALU is not the main bound.**
   - Full res 102443 -> 152059 phase A: XLATE_FAST (-26.8 % static ALU on the hot programs) + be6c pairs + 24 % fewer pixels moved total dispatches only **15.16 -> 14.06 ms (-7 %)**. be6c's pair form gives 0.76 of that 1.1 ms.
   - About 20 mid-size kinds did not move at all. Their full / A ratio is 0.95-1.15, e.g. eae3498e 1.01, 731a3917 1.01, 922e1d0e 1.02, 9991e29f 1.13. That is fixed-size work.
5. **The title's async-compute queue is serialized onto our one DIRECT queue** (CODE). On the console, that work may overlap graphics (KIT guidance; the contract is SILENT on concurrency). Two things are new and testable without a build:
   - The title has its own **"Async compute" setting** (`async_compute`, offset 0x4F0, applies at once, CODE `victory-core/src/game_settings/table.rs:405`). That allows a live ABAB in one launch.
   - Larp's card line shows **compute queue 0.00 ms in 0 kinds** (MEASURED, `notes\current\LARP-cardtimes-1007.txt`). A Larp fork turns the title's async compute off (LARP-FORKS-SCOUT-1).

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | Per-kind table below. The new per-kind run is **20261207-152059**, short (stopped by the identity gate, about 1 min). Exe **0fba0a84e, not e25d97134** (MAX 15:2x board line). Config = the gpustack set (XLATE_FAST, FFX path, 4-hash pairs + FP32, PROGRAM_REPLACE=all/rows, SCRATCH_BAR=1, CARD_TIMES_EVERY=dispatches,draws), read with the redacting env reader. **17 windows / 309 frames: 9 at the save spot (A, ~21.8 ms draws), 8 at the start spot after the teleport (B, ~3.9 ms draws).** Compared with 102443 (563 windows, 15,076 frames). Run 145830 has no per-kind lines (no EVERY). Tracy: no capture (`logs\prof\` newest is 09:06). **Group counts:** no line prints them (I_Lim: the instrument keys by hash only). How to get them: (a) one `VICTORY_RECORD` frame (replay capture; RT-SPOTTY-5 took FinalGather counts this way: 67,440 / 47,760 groups); (b) a group-count field in the per-kind line (new, S4 #7). Most heavy kinds are indirect, so their counts are card-made |
| S2 | done (labels per row; the measurements still owed are named) | Cost classes per kind and for the tail, below. MEASURED: per-dispatch floor, scene-independence, the small ALU effect, constants already card-side (SCRATCH_BAR census 032053: 17,465 binds card-mapped, PC 0). Not measured, with the smallest run that would measure it: stamp overhead (CARD_TIMES 0/1, same pose), barrier drain (Nsight GPU Trace or PIX timing capture of one frame, no stamps), remaining PC reads (`VICTORY_PC_READS=1` in the next arm) |
| S3 | done (CODE + contract; gain GUESS) | All title queues -> one host DIRECT queue (CODE below). Contract: GX-A1 (a Wait holds only its own queue), GX-A5 (without a sync, work may overlap), GX-A11 (one graphics queue; compute per pipe/queue). Concurrency itself is SILENT (KIT gives it as performance advice only). Our merge is **stricter than the contract** (adds ordering; title-visible only as time). Gain GUESS 0.5-2 ms card busy, bounded by idle SM slots during draws. The share on the compute queue is NOT OBSERVED. Route + experiments below |
| S4 | done | Ranked list below; owners NATIVE-OPT-2 (translator) or new tasks. One experiment each, most without a build |

No item recommended for exclusion.

## S1. Per kind (ms a frame, mean over windows weighted by frames; (dispatches a frame))

Windows (MEASURED, `card times per frame ... every kind of title dispatches`):
- **full** = 102443 (Play-reflect40, exe eecde0123, scene 2560x1440 renderer 6, no XLATE_FAST/pairs): dispatches 15.16, draws 15.12, busy 35.3.
- **A** = 152059 13:22:02-11Z, save spot: busy 41-45 (CPU frame 59-130 ms), draws 21.8, dispatches 14.06, 623 printed dispatches.
- **B** = 152059 13:22:13-20Z, start spot -870,64: busy 20.2-21.3 of 32.8-78.9 ms, draws 3.9, dispatches 11.05, 445 printed dispatches.

| hash | name (source) | full | A | B | A/full | B/A | cost class (S2) |
|---|---|---|---|---|---|---|---|
| 191ecaed66eea3b1 | shadow cascades program, **Larp replacement** (our log 08:24:51 `program replaced`; DXIL built -O3, `tools/larp_retarget.py:274`) | 0.07 (1.0) | 0.00 | **1.23 (1.0)**, longest 1.90 | - | - | scene/spot work (absent at A): cascade tiles at this spot. Replacement code, not our translation |
| be6ce5d849d51127 | CS_ShadowRenderTiledCascadesCB (Larp name) | 1.26 (1.0) | 0.50 (1.0) | 0 | **0.39** | - | was translation form (wave64-on-32). Pairs cut it (MEASURED). Spot-dependent |
| 8bbcbda6008eaa37 | Gather_Classified_2 (volumetric scattering class) | 0.61 | 0.73 | 0.23 | 1.19 | 0.31 | scene (tile count of the class); fixed per tile |
| 915ed81ea580a276 | Gather_Classified_3 | 0.62 | 0.52 | 0 | 0.83 | - | same |
| 34fb51b8a0312e82 | unnamed (XLATE_FAST -31.5 % static) | 0.51 | 0.44 | 0.46 | 0.85 | **1.04** | **fixed-size**, ALU-heavy; the best ALU target |
| 2dc364df5d3278b8 | FinalGather_0 (indirect, 1 group per 8x4 tile; 67,440 groups in a captured frame, RT-SPOTTY-5) | 0.36 | 0.24 | 0.42 | 0.68 | 1.73 | pixel/tile-count work |
| 940c2635dc1312f4 | FinalGather_1 (47,760 groups captured) | 0.28 | 0.37 | 0.09 | 1.31 | 0.23 | tile-count work |
| c7feccae4e01e454 | Gather_Classified_0 | 0.35 | 0.23 | 0.12 | 0.67 | 0.49 | tile-count work |
| 9146291b38ea9ce1 | BatchCullInitArgs | 0.28 **(45)** | 0.32 **(54)** | 0.18 **(31.5)** | - | - | **per-dispatch floor**: 6 µs × count; count follows batches (scene) |
| 922e1d0ee1e19a85 | cascade shadows alpha (paired form available) | 0.30 | 0.31 | 0 | 1.02 | - | fixed per cascade |
| a53a7977fe762268 | CS_IrradianceCache_Shade | 0.19 (2) | 0.23 (2) | 0.24 (2) | 1.18 | 1.04 | **fixed-size** |
| 8cb27ccf2d50c606 | unnamed | 0.21 | 0.17 | 0.16 | 0.83 | 0.93 | fixed-size |
| f0c91b4d2578f5bf | unnamed | 0.20 | 0.18 | 0.17 | 0.90 | 0.96 | fixed-size |
| fd46520032208bed | unnamed | 0.11 | 0.17 | 0.15 | 1.48 | 0.86 | fixed-size |
| 9991e29feaa26e3e | cascadeshadows_classify: CS_ShadowTileClassify | 0.14 | 0.16 | 0.13 | 1.13 | 0.84 | fixed-size |
| eae3498e6553afa8 | CS_CalcRasterClassificationListCounts | 0.125 | 0.125 | 0.125 | **1.01** | **1.00** | **fixed-size** (identical everywhere) |
| 3b471c122be79b3e | BatchCullMeshlets | 0.12 (20) | 0.16 (26) | 0.05 (8) | - | - | per-dispatch floor + scene |
| 0a5ecfee6b79e13b | CS_GenerateShadowMasks_HairOnly | 0.00 | 0.11 | 0.13 | - | 1.17 | fixed while hair is on screen |
| 17af15c4015cb4b6 | CS_Prop_BatchCull | 0.05 (2) | 0.02 (2) | 0.14 (1.6), longest 2.42 | - | - | scene; spiky |
| 71883e40620a567a / 731a39171b568298 | TemporalResolve2 FrameStatistics / unnamed | 0.11 / 0.12 | 0.12 / 0.12 | 0.06 / 0.06 | 1.07 / 1.01 | 0.48 / 0.52 | fixed-size per spot |

Names: Larp comments via COMPUTE-GAP-1, RT-CUBES-1, RT-SPOTTY-5, TREE-POPIN-1, WAVE-EXACT-1, NATIVE-OPT-1 (notes graph and grep). Unnamed = no note or graph node names it. A `VICTORY_RECORD` frame plus the title's debug-name table would name them; not done here.

**Bands (MEASURED; ms / dispatches a frame):**
| band (ms a frame per kind) | full | A | B |
|---|---|---|---|
| ≥ 0.2 | 13 kinds, 5.59 / 57 | 10 kinds, 3.88 / 64 | 5 kinds, 2.57 / 6 |
| 0.05-0.2 | 55, 4.81 / 94 | 59, 5.05 / 120 | 48, 4.03 / 110 |
| 0.02-0.05 | 78, 2.46 / 161 | 82, 2.58 / 172 | 70, 2.16 / 114 |
| 0.005-0.02 | 163, 1.71 / 213 | 175, 1.91 / 252 | 159, 1.67 / 194 |
| < 0.005 printed + unprinted | 182 + ~231 kinds, 0.58 | 55 + ~246, 0.64 | 59 + ~246, 0.63 |
| **total** | **15.16 / 539+** | **14.06 / 623+** | **11.05 / 445+** |

"+" = the unprinted kinds' dispatches are not counted by the line (it gives ms only): NOT OBSERVED.

## S2. What the cost is

| class | evidence | share of B's 11.05 ms | label | smallest run that measures it |
|---|---|---|---|---|
| **Per-dispatch floor** (launch + drain behind barriers + stamps) | p10 cost 5.0 µs in all three windows; BatchCullInitArgs 6 µs × 31-54. CODE `list.rs:921-959`: a title barrier naming a buffer -> `UAV_BARRIER` with a null resource (`list.rs:885`), so every unfinished UAV write on the queue drains first. EXA (NVIDIA "Advanced API Performance: Barriers" and "Async compute and overlap", untrusted): broad UAV barriers stop independent dispatches from overlapping; tiny back-to-back dispatches overlap across SMs only without a barrier between them | GUESS **2.2 ms** (445 × 5 µs); up to 3.1 ms at A | MEASURED floor, GUESS split | (1) stamps: same pose, `VICTORY_CARD_TIMES=0` vs `=1`, read 'the card's clock ... card about P % busy' (NATIVE-OPT-1 arm Z). (2) drain: **one Nsight Graphics GPU Trace (or PIX timing capture) of one frame without stamps**: gaps and SM occupancy between consecutive dispatches. (3) barrier count: `copystat WaitsForBuffers` exists only in diagnostics builds (NOT OBSERVED in release); a release counter is S4 #7 |
| **Fixed-size work** (same ms at both spots and both scales) | 20+ kinds at full/A and B/A 0.85-1.17 (table); the 308 common kinds -10 % for -82 % draws | GUESS ~5-6 ms (the 0.05-0.5 ms kinds) | MEASURED (ratios) | none needed. Next: which of these are ALU vs memory: Nsight per-dispatch throughput (same capture as above) |
| **Scene / tile-count work** | Gather_Classified_2/3, FinalGather_0/1, cascades (191ecaed, be6c, 922e), batch culls: present or absent, and 3-10x apart between spots | ~2-3 ms at B | MEASURED | the class question is closed as not ours (MAX, compare run 103812: classes 2/3 also with the console walks; NATIVE-OPT-1) |
| **Translation ALU** | XLATE_FAST + pairs + 24 % fewer pixels moved the total -7 %; ALU-scaled kinds dropped (34fb51b8 0.85, c7feccae 0.67, 2dc364df 0.68, 982f3ccc 0.57), fixed ones did not. SHADER-XLATE-2 counts are static only | GUESS ≤ 1-2 ms is still ALU-bound | MEASURED (ratios) + GUESS | NATIVE-OPT-2's stage runs, read per kind in gpustack2-prof |
| **Memory reads from PC memory** | Constants: SCRATCH_BAR=1 is in this profile, and the census (run 032053) put all 17,465 table-CB binds a frame card-mapped, PC 0. Windows without a card side can still be PC (`CARD-IDLE-1` S1 table) | GUESS small (< 0.5 ms) | MEASURED (constants) / NOT OBSERVED (the rest) | `VICTORY_PC_READS=1` in the next arm (existing; positive control 44/44 in 031834) |
| **Instrument** | stamps between every draw/dispatch, 2,519 a frame (MEASURED line); card cost "NOT measured" (the line itself says so) | unknown, inside every number above | U_Lim | CARD_TIMES 0/1 at the same pose |

Reachability: the `UAV_BARRIER` substitution runs whenever a title barrier names a resource with `buffer_bytes` (`list.rs:905-907`). There is no switch on it, so it runs in every configuration, the play profile included. How many times per frame: NOT OBSERVED in release builds (counter compiled only with `feature = "diagnostics"`, `list.rs:936-937, 949-950`).

## S3. Queues

**CODE (build-integration 84fefc132):**
- The title makes a compute queue: `queue.rs:537-557` `create_x` takes the console queue description (kind 2 = compute, pipe 1; test `queue.rs:1613`) and makes our queue object ("the host picks engines itself").
- Every title submission ends in `host.execute(&host_lists)` (`queue.rs:648`) -> `Host::execute` (`host.rs:12160`) -> `self.queue.ExecuteCommandLists` (`host.rs:13912/13997`). `self.queue` is the one host queue made at `host.rs:1725-1731`: `D3D12_COMMAND_LIST_TYPE_DIRECT`, or Streamline's proxy of it.
- Title lists of any kind get a host list from `host.new_list()` (`list.rs:692-722`). The title list's `kind` is kept on the object (`list.rs:707`) but not used for the host type.
- Cross-queue order is kept CPU-side:
  - A queue `Wait` holds that queue's later submissions in `held` (`queue.rs:836-870`).
  - A list's memory-value wait holds the whole submission (`list.rs:2796-2805`, `queue.rs:610-622`). The comment: the title's compute-queue lighting passes wait for a value the graphics depth pass writes. The shortcut noted there is that the wait holds the whole list.
- The only COMPUTE-type host queue in the tree is `host/awake.rs:140` (our keep-awake counter), not title work.
- **So: the title's async compute runs serialized on our direct queue, interleaved in submission/release order.**

**Contract (docs/contracts, own words):**
- **GX-A1** (G): a queue Wait holds only that queue. Others are not held.
- **GX-A5** (G): without a fence, flush or barrier, producer and consumer work may overlap.
- **GX-A11** (L): one graphics queue; compute queues per pipe and queue index.
- **Concurrency between queues: SILENT.** No rule promises the console runs compute beside graphics. KIT (GDKX docs tree 261000, "[REDACTED: kit quote]", section "Asynchronous compute", read in place, not copied) only advises it: the console GPU is wide; titles should move copies, simulation, RT shadows, AO and depth decompression to async compute; queues on different pipes run together, while queues on one pipe time-slice.
- GX-A6 (S): completion order inside a queue is not written either.
- **Our single queue is stricter than the contract.** It adds ordering the title did not ask for. That is legal while it cannot deadlock (a compute submission held for a graphics value that only a later graphics submission writes is released when that write lands: `release_held`). The title can see it only as time. CP-A6 ("no ordering the title lacks") is about CP's submit boundaries; our cross-queue merge is GX layer rule A4/A5 territory and is legal there.

**What overlap could gain (GUESS):**
- Bounded by (a) the async queue's share of the 11-14 ms, NOT OBSERVED, and (b) the SM slots draws leave idle.
- In 145830 the card was 77-81 % busy with a CPU-bound frame. Overlap lowers card busy, not frame time, until the CPU side is fixed (CHAIN-1 model).
- EXA (NVIDIA async-compute post, untrusted): gains come only when the overlapped work uses different units (e.g. compute beside depth-only or raster-bound draws) and can be negative (cache thrash).
- **GUESS 0.5-2 ms card busy**, sign unknown until measured.

**Routes (switch-gated):**
1. **No build, live (first):** the title's own `async_compute` setting off/on ABAB (`mcp victory game_settings_set async_compute off|on`; `Takes::Now`, `table.rs:405-410`).
   - It answers whether the title's split costs us on one queue: fewer cross-queue memory waits and held submissions with it off, and the same passes recorded in graphics lists.
   - Read: title dispatches ms, card busy, `submissions sent ahead ... a wait for a memory value N`, frame ms. Picture: should be identical (SILENT; eye check).
   - Read the setting's start value with `game_settings_list` first: our runs never logged it (NOT OBSERVED).
2. **Instrument:** split the per-kind line by title list kind (`List.kind` is already on the object): "title dispatches on the compute queue X ms". Small (new task, S4 #7).
3. **Restore overlap: `VICTORY_TITLE_COMPUTE_QUEUE=1` (new, launch, default off = today byte for byte).**
   - A host COMPUTE queue for title queues of kind 2, and COMPUTE-type host lists for their lists. Title Signal/Wait between them become host fence Signal/Wait on the card instead of CPU holds. Memory-value waits stay CPU holds, or later `ID3D12Fence` from the producer's bottom-of-pipe write.
   - Must handle: our passes inside title lists (list-close passes, copies-up, compare) must be compute-legal or moved; no graphics-only states on the compute queue (render-target or depth transitions; `HostList::transition` must refuse or defer); the flights / `late` settle machinery assumes one queue's fence order (`host.rs` `Late::Signal`, `wait_sent`); card-times stamps need the compute queue's own timestamp frequency.
   - Cost **XL**, risk high (ordering, GX family). I_Lim, not H_Lim: the card has independent compute queues.
   - Only worth building if route 1 or the instrument shows ≥ 1-2 ms on the compute queue.

## S4. Fixes ranked by card ms a frame (B window unless said)
| # | fix | expected | label | owner | the one experiment |
|---|---|---|---|---|---|
| 1 | **Measure the stamp cost first**: it decides how real the 2-3 ms floor is | 0 by itself; decides #2 | U_Lim | MAX (run) | gpustack2-prof: one phase `CARD_TIMES=1` + EVERY, one phase `CARD_TIMES=0`, same pose. Compare 'the card's clock ... busy' |
| 2 | **Narrow the global UAV barrier** (`list.rs:905-959`). **CORRECTED 15:4x:** the user already assigned this at 15:28 as **NARROW-BARRIERS-1**: port Darner's existing `DARNER_NARROW_BARRIERS` (place/groups/legacy/sync; [trustno1 #799](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/799) measured submitter -5 ms and GPU busy 65 -> 73 % on an RTX 3060) as `VICTORY_NARROW_BARRIERS`. That follows the user's 14:41 rule: no reimplementation. My first draft's new design (name the title buffer's card copy, a new switch) is **withdrawn**. It is kept only as a check NARROW-BARRIERS-1 can run against Darner's modes: every host alias of a title buffer (window, twin, card copy) must stay covered (must-fail with a planted alias) | **GUESS 0.5-2 ms** card (part of the 2.2-3.1 ms floor) | CODE + GUESS | **NARROW-BARRIERS-1** (existing task). Contract GX-A5 / GX layer A5: every title barrier stays an ordering edge. Not NATIVE-OPT-2 | the arm NARROW-BARRIERS-1 names; read `title dispatches` + the floor kinds (9146291b, 3b471c12 µs/dispatch) + `TOTAL card busy`. A Nsight GPU Trace / PIX timing frame without stamps shows the gaps after buffer barriers, before and after |
| 3 | **Title async compute A/B** (S3 route 1) | GUESS ±0.5 ms; decides #6 | GUESS | MAX (run), no build | live `async_compute` off/on ABAB in gpustack2-prof |
| 4 | **ALU on the fixed-size kinds** (34fb51b8, a53a7977, 8cb27ccf, f0c91b4d, fd465200, 9991e29f, eae3498e, ~20 kinds × 0.1-0.46 ms) | GUESS 0.3-1.0 ms beyond XLATE_FAST | GUESS | **NATIVE-OPT-2** | its stage switch live/launch ABAB, read these hashes in the per-kind line (negative control: replaced kinds like 191ecaed must not move) |
| 5 | **191ecaed (Larp replacement, 1.23 ms at B, longest 1.90)**: the one heavy single kind at the low-draw spot. It is replacement HLSL compiled -O3, not our translation | GUESS 0.2-0.6 ms if its HLSL has a cheaper form; unknown | U_Lim | NATIVE-OPT-2 (read the HLSL against the translation's static count; if the translation of the same program is cheaper, a per-hash opt-out of the replacement) | per-hash replacement off for 191ecaed only (if `VICTORY_PROGRAM_REPLACE` takes a list; else new), read 191ecaed ms + the cascade picture |
| 6 | **Title compute queue on a host COMPUTE queue** (S3 route 3) | GUESS 0.5-2 ms card busy | GUESS; I_Lim (cost/risk) | new task, only after #3 / #7 show ≥ 1-2 ms on the compute queue | ABAB launch, card busy + the queue split line |
| 7 | **Instrument additions** (small, no title effect): per-kind line split by title list kind (direct/compute); group counts per dispatch kind (direct dispatches from the call, indirect from our clamp pass's read of the arguments where we already read them, `indirect.rs`); release-build count of null UAV barriers a frame with `unaccounted 0` | 0 ms; makes #2 / #6 decidable | CODE | **new task (CARD-TIMES-SPLIT-1)**, Sonnet | positive control: a planted compute-queue dispatch and a planted buffer barrier must show up |
| 8 | 2-pair already on (be6c) / 922e pairs | already counted (be6c 1.26 -> 0.50) | MEASURED | done | - |
| - | Gather class bit 2/3 | 0 (scene, not ours: MAX's compare run 103812) | MEASURED | closed | - |

What MAX's gpustack2-prof arm should add for this task:
- `VICTORY_PC_READS=1`.
- The live `async_compute` ABAB.
- A `CARD_TIMES=0` phase (a second launch if the switch is not live; not checked whether it is).
- Two spots: one at ~1,300 draws, one at ~6,000.

Read: `every kind of title dispatches` (this note's parser: scratchpad `kinds.py`; rerun the same aggregation), `TOTAL card busy`, `the card's clock`, the PC-reads census.

## Sources, per source
- **graphify-code** (first): queue/list structure (`queue.rs`, `list.rs` Barrier, `awake.rs` COMPUTE type, `replay/edit.rs` `no_uav_barriers` / `merge_barriers`, an offline replay experiment that already exists and can measure barrier cost on a recorded frame without the game). Broad queries were truncated. Exact lines read in `build-integration` 84fefc132 by grep.
- **graphify-notes:** COMPUTE-GAP-1 and the async/copy-engine nodes; the names of the kinds came from notes found through it and grep.
- **graphify-kit + kit:** the "Asynchronous compute" section of the 2024 GPU performance tips (kit tree 261000; contracts are from 10.0.26100.9661). Own words above; no kit text copied.
- **Contracts:** GX-A1, A5, A6, A11, A18; GX layer A4/A5; CP-A6.
- **Exa** (3 searches, search words only): NVIDIA "Advanced API Performance: Barriers", "Async Compute and Overlap", "Command Buffers"; MJP "Breaking Down Barriers" parts; AMD/GPUOpen barrier talks; Microsoft timing/queries pages. Untrusted; used only for the direction of the barrier and overlap effects, no numbers taken.
- **Logs:** 152059 (new, per-kind), 102443 (per-kind, full res), 145830 (no per-kind), Larp 1007 card line. env.txt read only through `session_start.py --env`.
- **Code read by hand:** `tools/larp_retarget.py:274` (-O3), `victory-core/src/game_settings/table.rs:405`.

## Not checked / limits
- 152059 is one short launch: 123 frames at A, 186 at B, and exe 0fba0a84e (= the 23994c296 tree), not e25d97134. Its A windows have the CPU at 59-130 ms frames. Card numbers are per frame of card work and comparable; the windows are few.
- Whether the stamps serialize dispatches on this driver (U_Lim; S4 #1).
- The share of the title's dispatches on its compute queue (NOT OBSERVED; S4 #7). The start value of the title's `async_compute` setting (NOT OBSERVED).
- Names of ~half of the top 30 kinds.
- Group counts (I_Lim today; routes in S1).

## Addendum 15:4x (MAX's update: run 152826 + the barrier port)

**Status of this run's numbers:** run 152826 comes from a profiler build. The user's 15:36 P0 says no performance result from a prof build is banked until `prof.py --commit` attribution is fixed (152059 was misattributed: it said e25d97134 and ran 0fba0a84e). So A1 is used **only to check the shape** of S1/S2, not as a measured result. The banked windows stay 102443 (and 152059, labelled with its real exe).

### A1. Run 20261207-152826 (said: exe 84fefc132 tracy build, gpustack switches, shop pose): shape only, see above
- 53 steady windows, 1,391 frames, card busy 27.25-28.79 ms.
- Title dispatches 13.37 ms a frame (12.94-14.11), with **578 dispatches printed** and an unprinted 0.48 ms.
- Draws 7.80, list starts 0.68, our passes 2.07, UNATTRIBUTED 1.20-2.41.
- Top kinds: 191ecaed 0.88, 8bbcbda6 0.88, 2dc364df 0.47, 34fb51b8 0.45, c7feccae 0.27, 9146291b 0.24 (41 a frame, **6 µs each**), a53a7977 0.23 (2), 8cb27ccf 0.20, 65de113e 0.19 (new), f0c91b4d 0.18.
- Bands:
  - ≥ 0.2 ms: 8 kinds, 3.62 ms / 49 dispatches
  - 0.05-0.2: 60 kinds, 5.09 / 123
  - 0.02-0.05: 84 kinds, 2.46 / 188
  - 0.005-0.02: 158 kinds, 1.65 / 208
  - < 0.005: 0.06 printed + 0.48 unprinted
- So **~407 dispatches under 0.05 ms make 4.17 ms**: the same shape as 152059 and 102443.
- The floor kinds are the same at every spot and run: BatchCullInitArgs 9146291b 6 µs × 31-54, BatchCullMeshlets 3b471c12 6 µs × 8-26.
- Across the four windows, the tail's cost against its dispatch count is (330, 3.97) (387, 4.27) (407, 4.17) (438, 4.61). That is a **marginal ~5-6 µs per extra dispatch**, the same as the floor. GUESS: mixed kinds; a fit, not a measurement.

### A2. Can the stamps tell a drain between dispatches from work inside them? No (I_Lim of the instrument). What they do say:
- CODE `cardzones.rs:18-23`: a stretch runs **from one mark to the next**, with no gap inside a list. It holds what the title recorded behind its work (barriers included) until the next mark.
  - A stamp is written **when the work before it is done** (bottom of pipe).
  - So with `Dispatch A; Barrier; Dispatch B`, the stretch of A runs from "everything before A done" to "A and the barrier done". A's own drain is **inside A's stretch**. There is no separate gap to compare.
- The only time outside stretches is the line's UNATTRIBUTED (preludes = our barriers and twin copies among the title's lists, queued waits): **1.2-2.4 ms**. Add list starts: 0.68 ms over ~202 lists, about 3.4 µs each.
- **Consequence for judging the barrier port.**
  - Stamps between every kind may themselves hold each dispatch until the one before is done. Then the stamped numbers look serialized **with or without our global UAV barriers**, and a narrowed barrier can show little change under `VICTORY_CARD_TIMES=1` even when it helps.
  - So **each NARROW-BARRIERS arm must be judged with stamps OFF**: `VICTORY_CARD_TIMES=0`, the "the card's clock ... card about P % busy" line and frame ms.
  - Follow the user's 15:36 order: **the four modes one at a time, then together.** A stamped run serves only to see which kinds moved.
  - Whether stamps serialize on this driver: U_Lim. The `CARD_TIMES` 0/1 pair (S4 #1) answers it.
- The Tracy capture `gpustack2-prof-20261207-152840` holds **CPU zones only**, no GPU timeline, so it cannot split the card's time either. One Nsight Graphics GPU Trace frame (no stamps) is the smallest capture that shows the gaps between dispatches and SM occupancy directly.

### A3. For NARROW-BARRIERS-1: where our global UAV barriers come from, and what a narrowed barrier must still order
**Sources of global (null-resource) UAV barriers in title lists today** (CODE build-integration 84fefc132). All run in the play profile; none has a switch. Per-frame counts exist only in diagnostics builds (`copystat` WaitsForBuffers / WaitsForGroups), so release counts are NOT OBSERVED.

| site | title call | what we emit | Darner sub-mode it matches (by name; check against the port) |
|---|---|---|---|
| `list.rs:895-959` `barrier()` | legacy ResourceBarrier | named transitions + **one global UAV barrier if any barrier names a buffer** | `legacy` |
| `list.rs:2902-2925` `barrier_groups()` | enhanced Barrier (buffer/texture/global groups) | **always one global UAV barrier per call**, contents ignored | `groups` |
| `list.rs:~2158-2197` `sync()` | the title's pipeline syncs (wait for earlier work + cache flush) | **always one global UAV barrier** | `sync` |
| `draw.rs:4955-4975` | ours: tile-list makers / passes / ray args (`tile_lists::fences()`; `VICTORY_TILE_LISTS=both` in the profile) | global UAV barrier, counted `Fences` | ours (`place`?) |
| `indirect.rs:1091/1095/4390/5229/5236`, `indirect/batch.rs:297`, `hostrt/build.rs` (6 sites), `card_steps.rs:1388`, `host.rs:10916/13115`, `ambient.rs:1105` | ours | our passes' own barriers | not title barriers: leave alone |

**Cases the narrowed barrier must still order.** Contract: GX-A5 (without a sync, producer and consumer overlap) and GX layer rule A5 (keep every fence, partial flush and barrier as an ordering edge). One must-fail test per case:
1. **The title's pipeline syncs (`sync()`) name no resource.** On the console they are partial flushes: a wait for all earlier work, plus cache flushes. There is nothing to narrow them *to*. The only safe reduction: drop a sync when no shader write was recorded since the last global barrier in that list, and merge back-to-back barriers with no work between. `replay/edit.rs merge_barriers` already does this offline and can measure it on a recorded frame. Must-fail: a dispatch writing X, then sync, then a dispatch reading X through **another binding** of X (root view by address vs table view) must still see the write.
2. **Aliases of one title buffer.** One title buffer can have several host forms: its card copy (`CARD_BUFFERS_MIN_KB=64`), a window (shadow window, GPU_UPLOAD or shared L0), the 32-bit heap twin, root views by GPU address, raw descriptor views.
   - A D3D12 UAV barrier naming resource R does not order writes made through a **different** resource over the same memory.
   - So a narrowed barrier must name **what the dispatches actually bound since the last barrier**, not the resource the title's barrier names, or fall back to global when any write went through an alias or an unknown address.
   - Must-fail: a planted write through the window, then a narrowed barrier naming the card copy, then a read of the card copy.
3. **Depth textures.** A UAV barrier on a depth texture must name its **colour twin** (`list.rs:866-875` already maps it). Narrowing must keep that mapping.
4. **Indirect arguments.** The title writes args with a dispatch, then a barrier, then ExecuteIndirect. Our clamp pass (`indirect.rs`) reads those args first and carries its own barriers (`indirect.rs:1091/1095`). `State::synced()` (set in `barrier()`, `barrier_groups()` and `sync()`) tells the indirect path that arguments may be what earlier shaders wrote. The port must still call `state.synced()` at every title barrier it narrows or drops. Must-fail: a narrowed barrier between an args-writing dispatch and its ExecuteIndirect makes the clamp read stale args.
5. **Our own passes that read what title shaders wrote:**
   - list close: depth twins, texture read-backs, indirect and budget passes (~202 a frame)
   - compare: card hashes of the declared ranges
   - SHADOW_BACK / STRETCH_BACK / copy-back fetches of shader writes
   - the RT builder, which reads title vertex buffers written by compute

   They may lean on the title's global barrier before them today. With narrowing, **each must carry its own barrier** on what it reads (the ones in the last table row do; the list-close passes, compare and read-back copies were **not checked** by me, U_Lim). Must-fail: a title dispatch writes a declared range, then the narrowed title barrier, then our compare pass hashes the range: the hash must be of the written bytes.
6. **Between the title's queues (S3).** All title queues run on our one direct queue.
   - The ordering that a title Signal/Wait (or a list's Wait32/64BitValueX) gives between its graphics and compute queues comes, on our side, from the **ExecuteCommandLists boundary**: D3D12 requires a full finish and flush of all GPU work when an ExecuteCommandLists completes (DirectX-Specs `D3D12EnhancedBarriers.md:177`, `:469`; offline spec mirror, reference only).
   - A held wait's consumer is a later submission. Joined parts still go in **calls of their own** (CODE `host.rs:13908-13912`: one `ExecuteCommandLists(&lists[from..to])` per part). `VICTORY_MERGE_SUBMISSIONS` (which gathers across queues, `queue/behind.rs:698`) is **off** (env of 152826).
   - So the cross-queue edge does not depend on our UAV barriers, and narrowing is safe there **only while that holds**.
   - Rule for the port: never let a narrowed or dropped barrier be the only edge between a wait's producer and consumer. Any mode that joins different title queues' work into one ExecuteCommandLists call (MERGE_SUBMISSIONS=1) must put a **global** barrier at the consumer's head. Must-fail: MERGE_SUBMISSIONS=1 + a narrowed mode, a compute list waiting on the graphics depth value must still read the written depth.
7. **Copy-queue readers.** Copy-backs on the copy queue read after the direct queue's fence (bottom of pipe) at the end of the ECL. Not affected by narrowing inside lists. No case.

Contract labels:
- Case 1: GX-A5 + GX layer A5 (partial flush kept as an edge).
- Cases 2-5: GX-A5 (the title's barrier is an edge on what it names; our extra resources are ours to order, SILENT in the kit).
- Case 6: GX-A1/A5 + the D3D12 ECL rule (host side).

The narrowed form is title-visible only when it is wrong (stale reads), so every mode needs its observer (the must-fails above) before any play profile carries it.
