# LARP-DECONSOLE-1: new routes to deconsole the console title in Larp rc3 (Opus 5.5, acct 3; 2026-12-09 23:45-00:3x)

no comments. Read-only: no build, no cargo, no source edit, no game touched (the user was playing larp.exe).
This resumes the acct-7 worker that died at 21:56 with no note. I re-checked its scratch work (parsed b1709 / b1910 card rows, Exa results) against the logs and code before using any of it. Two of its leads did not hold up:
- "the per-dispatch clamp": the indirect clamp runs only for the split programs (`indirect.rs:463 bound_split`), not for every indirect execution.
- "list gaps": most of the "lists of one submission" gap is the instrument itself.
Labels: KIT / MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. First lines: what falls short, and its class

1. **Every saving below is GUESS.** No new route has a measured card gain on the 5080. This task cannot launch the game, so only MAX's launch moves a row to MEASURED (U_Lim until then). The *targets* (the rows each route would remove or shrink) are MEASURED from b1709-1off, and from b1910-memcard where the RT-counts fix changed the picture.
2. **The routes do not add up to the ~6 ms needed for 60 fps.** The ranked routes sum to about **1.0-2.9 ms (GUESS)**. The biggest remaining single items have no new deconsole route:
   - DLSS RR, 2.4 ms: already native; only settings change it.
   - The volumetric gather df3aef23, 0.8-1.8 ms: the sibling native replacement was slower (I_Lim, LARP-SHADER-1). AMORTIZE is excluded.
   - The mesh G-buffer draws, about 6.9 ms: MESH_LOOP and XEL #2/#5/#6 are excluded. Route R1 below is the only new lever on them.
3. **b1709's 22.3-23.0 ms includes about 0.9 ms of the instrument** (MEASURED): `between lists: the lists' read-backs of their timestamps` is 0.893 ms in 207 stretches a frame. The "lists of one submission" gap (0.942 ms in 193) is almost entirely that same read-back. LARP-120-1 found the same (0.83). A route aimed at list boundaries therefore buys little without the instrument (R8).
4. **b1910-memcard is CPU-limited** (MEASURED): 175-190 frames per 5 s window, so 26-28 ms a frame, against 24 ms of card. Its `a submission not yet sent` is 2.63 ms a frame. Card-side wins show as fps only where the card is the limit. The b1709 windows are card-limited: about 203 frames per 5 s, 24.6 ms a frame against 22.7 ms of card.

## 1. Ranked table (new routes only)

Reference rows are ms a frame, the mean of the 13 gameplay windows of b1709-1off (log lines 2693-2948), with b1910-memcard's 12 windows (lines 2758-3102) in brackets where they differ.

| # | route | targets (card ms/frame) | rc3 file:line it replaces | native PC mechanism | title can see / contract / risk | port size | saving (label) |
|---|---|---|---|---|---|---|---|
| **R1** | **Console SGPR values as host wave-uniform values.** The translator re-asserts that a console scalar is uniform with `WaveReadLaneFirst` at each non-mask SGPR definition that does not escape a per-lane region. The driver can then hold it in uniform registers instead of a copy per lane | Register-limited programs: about 4-5 ms of card time (MEASURED rows, LARP-SHADER-2 table A, pairs counted once). Mesh programs a657e35d, adc5c689, df4b2c77, 89a62261, ff2afa5e, 9b330a4c, 903776ba, 0a2ea81c run at 8 warps/SM on 207-255 registers. CS 5cf00dc3, 5a51983c, 915ed81e, 6d7fe774 run at 12 warps on 168 | `larp-shader/src/emit/lower.rs` scalar lowering. It keeps `scalar_escapes` (:1146) and `joined_alike` (:9737) as the exclusions. `bitcode/opt.rs:68` FIRST is the existing readfirstlane skip, which is not this | DXIL `WaveReadLaneFirst` (dx.op 118) on values the console holds once per wave. KIT: "[REDACTED: kit text]"; scalar instructions "[REDACTED: kit quote]" (GDK 261000 docs, xbox-one-gpu-overview "VGPR and SGPR", compute-units "Scalar instructions") | Title sees nothing if exact: host register use is SILENT in every contract. Risk: a value the translator thinks is scalar but that differs per lane (lane masks VCC/EXEC, escapes, wave64 halves). Exclude masks and the `scalar_escapes` list; the two 32-lane halves of a console wave64 compute the same scalar, so it is exact there. Must-fail test: a planted per-lane value | medium: one lowering rule plus a switch in SWITCHES (cache key: one cold cache) | **0.3-1.0 ms GUESS.** LARP-SHADER-2 A3: 26-39 % of the live values at peak are uniform (MEASURED, DXIL view). How many the driver already moves is U_Lim |
| **R2** | **RR takes over the title GI and reflection temporal passes it still runs.** Extend the title-code patch set that already removes the reflection and shadow spatial filters, so the title skips these passes instead of only cutting their history | 0.390 ms (0.410): 34fb51b8 ScreenProbes_TemporalResolve_ReflectiveCaustics 0.245; 8cb27ccf ScreenProbes_RadianceSpatialFilter 0.083 (0.087); sr_denoising 1069ceb5 TemporalResolveAlpha 0.045 and 441c0b39 TemporalResolveWater 0.018. **Not** 4031c6c0 TemporalResolveOpaque_FrameStatistics: it makes frame statistics the title may read (exposure) | `larp-game/src/lib.rs:43-100` (`denoiser_filters`, `denoiser_histories` CodePatch tables), `apps/larp/src/run.rs:557-562` (`LARP_TITLE_DENOISERS`) | DLSS Ray Reconstruction is already on (`rr::gbuffer` and `rr::convert` matched, `ray_reconstruction=true`: MEASURED, b1709 log 15:17:46-50Z) and takes the noisy signal in place of the title's filtered one | Title-visible: its own GI and reflection history buffers stop updating. Title code patches are outside the console contracts; they change title-visible behaviour, which needs the user's sign-off (CLAUDE.md base rule). Risk: GI noise or flicker if RR does not cover probe GI well (GUESS); a later title pass that reads the skipped output | small in code; the RVAs are reverse engineering, U_Lim | **0.1-0.35 ms GUESS** |
| **R3** | **Native replacement of the title's ML matrix multiply** (compute_graph_ops f8425d3c CS_MatMulAlignedOperation). Hand-written HLSL GEMM with packed f16 math, loaded by hash | f8425d3c 0.576 (b1910; absent from the b1709 windows). Intermittent: LARP-120-1 has 0.277 over all windows and 0.652 when listed (42 % of windows). The whole compute_graph_ops family is 0.23 (0.97) | `larp-gpu/src/shader_replace.rs` (the by-hash loader, `<hash>.compute.dxil`, "shader replaced" :1119). No exe change: the file goes in the replace folder | A native tiled GEMM in groupshared, with `dot2add` / min16float packed half. Tensor cores through Cooperative Vector are preview only and the spec was superseded by linalg 0035 (EXA, MS DirectX blog 2025-06/09, hlsl-specs 0029): I_Lim of API availability | Output of a title ML op, SILENT. Bit-exactness needs the console's accumulation order. The 915ed81e lesson applies (-Gis precise made the replacement 0.93x), but the gain here comes from dropping a 20x instruction expansion (555 to 11,286; LARP-XLATE-COST-1, CODE count), not from fusing | medium: one HLSL file plus the LARP-SHADER-1 equivalence harness (`emit/equiv_tests.rs`) | **0.1-0.4 ms GUESS** when present. What F16_NATIVE already removed is U_Lim |
| R4 | **The per-material RT resolve chain as one native launch**: 294 programs `*:CS_RaytracingResolve` run in about 1,016 stretches a frame, one per material bin | 0.843 (0.876); 282 kinds take under 2 µs a stretch: 0.337 ms (0.364) in 962 stretches. Heaviest: 511b165e 0.134, b74ef432 0.090, efdb8133 0.078 | Title dispatches through `larp-gpu/src/draw.rs:7250-7300` (dispatch / indirect path). The binning is 6d7fe774 (already a Larp replacement, `shader_replace.rs`) | (a) Work graphs: one broadcasting node per material fed by the binning node; one DispatchGraph replaces about 1,000 dispatches (EXA: NVIDIA "Work Graphs ... deferred shading" case study; vkd3d-proton docs call implementations' performance "questionable"). (b) SER (`HitObject` + `MaybeReorderThread`, SM 6.9 required feature; EXA, MS DirectX blog / hlsl-specs 0027) in a native tracer that shades hits in place | Same pixels written if exact; SILENT. Risk: large rewrite; the order of material writes | large | **0.2-0.5 ms GUESS**. That the floor is barrier-bound and not launch-bound is U_Lim |
| R5 | **Upstream translator passes not in rc3**: #4536 DXIL LICM, #3887 dominating-branch facts, #4534 resource-handle hoist (all open, cache FULL) | Translated programs, about 75 % of card time (LARP-SHADER-1) | `larp-shader/src/emit/bitcode/opt.rs:52-85`. **Bit clash** (CODE): upstream takes HOIST=128 and LICM=256, which rc3 already uses for WIDE=128 and DOM_LOADS=256 (LARP-SHADER-1), so the port must renumber | Translator clean-up passes (a different instruction stream, the same results) | None if the passes are sound; their own tests and soundness guards are in the PRs (gh read) | small to medium (+708 / +959 / +1756 lines) | **0.1-0.3 ms GUESS** (LARP-XLATE-COST-1's ALU-to-ms factor 0.09-0.10). #4534 claims mostly DXIL size (compile), not card time |
| R6 | **Title queue waits as host GPU waits** instead of held submissions released by the CPU | `between lists: a submission not yet sent` 0.659 (**2.625**); `sent and not begun, behind a wait for the copy queue` 0.282 (0.740) | `larp-gpu/src/queue.rs:44` (`held`), :202 `watch_values` (100 µs poll, :180), :382 `drain_held`, :537 `release_held`; `host.rs:10307` `order` | Host queue `Wait` on host fences signalled by the writing queue (GX-A1, GX-A12 semantics on the host); this needs the title queues on host queues of their own, which is XEL #1 (excluded, waiting for a run) | CP-A1 / GX-A17: a list may wait on a memory value. D3D12 has no GPU wait on memory, so the CPU watcher stays for CPU-stored gate words (I_Lim of the API). CP-A6: the layer may join or split submissions while keeping queue order and fences | medium, after XEL #1 | **0-0.5 ms GUESS**. How much of the "not yet sent" idle is held-behind-a-wait and how much is just a late CPU is U_Lim: the line does not split it |
| R7 | **Video-plane uploads into texture objects through the copy queue** | `layer: uploads into texture objects` 0.183 (0.097); b1910 also has `a list the queue had and not begun, after layer: uploads into texture objects` 0.393 | `larp-gpu/src/host.rs:8955-9011` (`object_send`, graphics-queue list, `barriers::bracket` to the copy layout and back) | Copy queue (DMA) with a fence before first use, as heapfeed already does (`host submissions put behind it 8.5`) | Order of upload before read kept by the fence (CP-A20: GPU-timeline copies in queue order). Risk: layout transitions must stay on the graphics queue | small to medium | **0.05-0.4 ms GUESS** |
| R8 | **One host list per title submission**: record a submission's consecutive title lists into one host list | `list start, before a draw or dispatch` 0.411 (0.405) in about 195 lists; the inside gap 0.942 (0.795) is mostly the instrument (sec. 0.3) | `host.rs:10440-10490` (`send_lists` / `send_groups` already send one ExecuteCommandLists call per submission), `host.rs:12469` `prelude` | Fewer command lists. EXA (NVIDIA "Advanced API Performance: Command Buffers"): aim for 5-10 ExecuteCommandLists calls a frame, about 50-80 µs of OS overhead each. rc3 is already about 9 a frame (MEASURED `ExecuteCommandLists 5.82 (9.0, ...)`) | CP-A6 allows the join. Title lists are recorded on several threads, so this needs deferred re-recording (CPU cost) | large | **0-0.4 ms GUESS**. Probably mostly the instrument |

Total of R1-R8: **about 1.0-2.9 ms, GUESS**.

## 2. Evidence per item

### R1 SGPR to uniform
- MEASURED (LARP-SHADER-2 table A; card ms from `cardtimes-all-1108`):
  - mesh programs 8 warps/SM (17 %) at 207-255 driver registers; limiter "registers";
  - CS 6d7fe774, 915ed81e and 5cf00dc3 at 168 registers, 12 warps.
- MEASURED, the DXIL view (A3): uniform values live at the peak are 39/149, 89/238, 74/209 and 88/226 for those four compute programs, and 35-74 for the mesh programs.
- CODE: the translator already knows which scalars stay uniform:
  - `scalar_escapes` (lower.rs:1146) lists "SGPR values that are not lane masks ... written where only some lanes run ... and read where the others run too";
  - `joined_alike` (:9737) marks non-uniform descriptors.
  - Nothing tells the driver that the remaining SGPR values are uniform. DXIL has no scalar registers, so they are SSA values per thread (LARP-SHADER-2 A3).
- KIT (GDK 261000, `[kit-ref:4fab3530]` "General purpose registers"; `[kit-ref:44169385]` "Scalar instructions"): an SGPR holds one value shared by the wave; scalar results "are shared by all threads in a wave". So asserting uniformity at the definition is the console semantics, not an approximation. The excluded cases are exactly the ones the translator splits per lane.
- GUESS: the saving needs the driver to (a) use uniform registers for `WaveReadLaneFirst` results and (b) drop below a warp step (MS 255 to <= 215 gives 9 warps; CS 168 to <= 128 gives 16). (a) has no Exa source found; I_Lim/U_Lim, settled by the offline register count in E1.

### R2 RR absorbs the remaining denoise passes
- CODE: `KNOWN_BUILDS` patches (lib.rs:43-100):
  - removed: "reflections: spatial filter off", "reflections: blur count 0", "shadows: denoise stage not called" (x2);
  - histories (kept unless `LARP_TITLE_DENOISERS=0`): "reflections: history length 1" (x2), "reflections: camera cut each frame", "GI: camera cut each frame".
  - A camera cut does not skip a pass, so the GI and reflection temporal passes still run with RR on. MEASURED: rows 34fb51b8, 8cb27ccf, 1069ceb5 and 441c0b39 are present in every window of b1709 and b1910.
- MEASURED (log): RR is on (`DLSS: feature made render=2000x832 output=3440x1440 ... ray_reconstruction=true`).
- `LARP_TITLE_DENOISERS=0` has no measurement on WORKBOARD (grep). It is a zero-build positive control for E2.

### R3 MatMul
- MEASURED: f8425d3c 0.576 ms in b1910, absent in the b1709 windows; LARP-120-1 0.277 averaged over 1,256 windows. The family (`compute_graph_ops:*`) is 0.23 / 0.97.
- CODE count (LARP-XLATE-COST-1): 555 console instructions become 11,286 host instructions, about half of them f16 narrowing; F16_NATIVE (excluded) addresses that half.
- The replacement loader takes a DXIL by hash with no exe change (`shader_replace.rs:1-30`, CODE). The equivalence harness exists (LARP-SHADER-1 B).
- EXA: Cooperative Vector in D3D12 was a preview (MS DirectX blog 2025-06-02). Spec 0029 is "Rejected, superseded by 0035-linalg-matrix"; the 2025-09-11 blog plans matrix ops "in a future Shader Model". The tensor-core route is not shippable today: I_Lim (API availability).

### R4 RT resolve chain
- MEASURED: 294 kinds and 1,015.8 stretches a frame, 0.843 ms. Of them, 282 kinds under 2 µs a stretch hold 0.337 ms. b1910 has the same shape (280 kinds, 0.364 ms).
- For comparison, the 27 empty Gather_Classified kinds cost about 0.001 ms in all. So an empty dispatch here costs about 0.04 µs, while a near-empty resolve costs about 0.35 µs: these resolves are not free launches. Whether barriers sit between them is U_Lim (needs a capture).
- EXA:
  - NVIDIA blog: ExecuteIndirect cannot change shaders, so "a series of SetPipelineState and ExecuteIndirect calls" is the only alternative to work graphs.
  - SER `HitObject::FromRayQuery` is allowed only in raygen / closest-hit / miss (hlsl-specs 0027). A compute-based rayQuery tracer like the title's would have to become a raygen shader: a large change.

### R5 Upstream passes
- gh read-only, larpcity/larp PRs since 12-01, perf in the title: #4536 LICM (+959), #3887 guarded facts (+1756), #4534 HOIST (+708). All open. Others are CPU or instrument only, e.g. #4205 `LARP_CARD_TIMES=coarse` (instrument, relevant to sec. 0.3); #5017 (translator speed, byte-identical, compile time only).
- CODE: rc3 `opt.rs:79-85` WIDE=128, DOM_LOADS=256, so the bits clash.

### R6 Held submissions
- CODE: `queue.rs` holds what a title queue is given behind an unmet fence or memory wait. The CPU releases it (`release_held`). A watcher thread polls memory values every 100 µs (`VALUE_WATCH`, :180).
- MEASURED: "from the title's signal of a fence to the fence's value: 9.0 a frame, 11.72 ms on average"; `a submission not yet sent` 0.659 / 2.625.
- KIT and contracts: CP-A1 and GX-A17 (memory-value wait), GX-A1 (a queue wait holds only that queue), GX-A11 (one graphics queue), CP-A6.

### R7 Uploads
- CODE: `object_send` records a graphics-queue list per submission for the texture events' uploads (video planes), with layout brackets.
- MEASURED: the rows above.

### R8 Lists
- MEASURED: rows above; 9 ExecuteCommandLists calls a frame.
- CODE: `send_lists` sends a submission's lists in one call. The per-list cost is therefore on the card, not in the OS call.

## 3. Experiments for the top 3

| | switch | smallest build | one-launch proof row (LARP_CARD_TIMES=1 + _ALL, ABAB, first phase off) | kills it |
|---|---|---|---|---|
| E1 (R1) | `LARP_SGPR_UNIFORM=1` (launch; in `SWITCHES`, cache key) | larp-shader lowering rule plus tests: off is byte-identical; a planted per-lane value must fail the device equivalence test. **Before any launch**, the offline driver register count of the 12 programs with LARP-SHADER-2's harness (`data\regs`, Nsight D3D12 column) | Sum of `draws: mesh a657e35d + pixel d1991e2e`, `mesh adc5c689 + pixel 64ea0f34`, `mesh df4b2c77 + pixel d9fcb8a4`, `mesh 89a62261 + pixel 6539386a`, `compute 5cf00dc3`, `compute 5a51983c` at matched draws, plus the 30-frame picture sheet | Offline: no program crosses a warp step (MS stays > 215 registers, CS > 128). Launch: summed rows down < 3 % |
| E2 (R2) | Arm 0: `LARP_TITLE_DENOISERS=0` (exists, zero build). Arm 1: new value `LARP_TITLE_DENOISERS=gi` (patch set extended to the 34fb51b8 / 8cb27ccf / 1069ceb5 / 441c0b39 stages) | Arm 0 none. Arm 1: CodePatch entries in `larp-game/src/lib.rs` plus `run.rs:557` parsing; RVAs from the title image (reverse engineering) | Rows `compute 34fb51b8`, `compute 8cb27ccf`, `compute 1069ceb5`, `compute 441c0b39` vanish, while `layer: DLSS upscaling` (2.43) does not rise by as much; picture sheet at night and indoors (GI) | Rows still present (wrong stage patched) or a GI flicker on the sheet |
| E3 (R3) | `LARP_SHADER_REPLACE=<folder>` holding `f8425d3c....compute.dxil` (existing switch, no exe build) | The HLSL GEMM plus an equivalence run of the existing `emit/equiv_tests.rs` harness on the 5080 (bit-equal against the translation, planted wrong case caught) | Row `compute f8425d3c...` (and `7de0f9db`, `b22a16a1`) in windows where it is listed; log `shader replaced` for the hash | Row not lower than the translation (as with 915ed81e: 0.93x) |

## 4. What could not be established, with class

- **Card ms of R1-R8**: U_Lim until MAX's launch (sec. 0.1).
- **Whether the NVIDIA compiler maps `WaveReadLaneFirst` results to uniform registers**: U_Lim. No Exa source; the offline register count of E1 answers it without a launch.
- **The number of indirect executions a frame and the barriers between the 294 resolves**: U_Lim. Not printed by CARD_TIMES; needs a capture.
- **Why near-empty RT resolves cost about 0.35 µs and empty gathers about 0.04 µs**: U_Lim.
- **The split of "a submission not yet sent" into held-behind-a-title-wait and a late CPU**: U_Lim. One instrument line would split it (in `cardzones.rs` `between`).
- **A GPU wait on a memory value**: I_Lim. D3D12 has none (an API limit, not hardware: the console's command processor polls, per GX-A17). The CPU watcher stays for CPU-stored gate words.
- **Cooperative vectors / tensor cores for R3**: I_Lim (API preview only; EXA).
- **DLSS RR 2.43 ms**: no deconsole route. It is already native. Its cost is set by mode, preset and output (3440x1440 Balanced, preset "F" logged). That is a settings choice, outside this brief. EXA: TechPowerUp's DLSS 4.5 RR review measured no meaningful cost over the earlier model on an RTX 5090.
- **Volumetric gather df3aef23 (0.82, b1910 group 1.84)**: no new route.
  - Native HLSL was slower for its sibling: I_Lim, -Gis fusing (LARP-SHADER-1).
  - The DXIL-level replacement LARP-SHADER-1 named is the open path.
  - AMORTIZE is excluded.
- **Depth twins (`layer: depth textures and their twins` 0.191)**: I_Lim. D3D12 allows no UAV on depth formats (NATIVE-RANK-1 E5).
- **RT structure builds (0.459)**: the title chooses the flags (rc3 passes them, `rt.rs:916-925`). The update/rebuild mix is not in this log: U_Lim.
- **DRS**: the title made its FidelityFX context with `max_render=2000x832` (MEASURED). No dynamic-resolution line was found in the log: U_Lim whether the title scales.
- **Async compute** (XEL #1): excluded and open. R6 depends on it.

## 5. Sources, per source

- **graphify-notes** (first call): pointed to COMPUTE-GAP-1, NATIVE-RANK-1, SHADER-XLATE-2, DLSS-X-1 and the LARP-* notes. I read LARP-120-1/-2, LARP-SHADER-1/-2, LARP-XLATE-COST-1, LARP-CARD-SCOUT-1, LARP-RT-GRAIN-1, XEL-STUDY-1, NATIVE-RANK-1, COMPUTE-DECOMP-1 and LARP-PORT-CARD-1 (head and ranked sections) to exclude repeats.
- **graphify-larp**:
  - `queue.rs` Watcher :157, `watch_values` :202, `release_held` :537, `drain_held` :382;
  - `host.rs` HostList :3369, `prelude` :12336 (rc2 graph; rc3 line :12469 by grep);
  - `indirect.rs` Clamp :314, `record_passes` :757, `bound_split` :462.
  - The graph is the rc2 snapshot, so every line was re-checked in `W\larp-rc3-combo` (fd625b3).
- **graphify-kit**:
  - "GPU wait on memory value ... queue": memory and queue pages, nothing on the wait itself. The contracts CP-A1, GX-A1, GX-A11, GX-A12 and GX-A17 cover it.
  - "wave64 scalar registers SGPR": the GPU overview and compute-unit pages quoted in R1. Kit folder `[kit-dir:9bc4a359]`, not the 10.0.26100.9661 tree the contracts cite; same text class.
- **Exa** (search words only): the dead worker's five searches (work graphs, SER, RR cost, command buffers, shader advice) were re-read from its scratch, plus one new search (D3D12 cooperative vector). Results are untrusted text, used only as cited above.
- **gh** (read-only): larpcity/larp PRs created since 12-01 (R5).
- **Logs**: `Desktop\Larp\logs\b1709-1off.log` (13 windows, 2693-2948) and `b1910-memcard.log` (12 windows, 2758-3102). Scripts and tables are in the scratch folders of this session and the dead one (`kinds-named*.tsv`).
- **Profiler capture** `logs\prof\20261208-121013-...stacks.txt`: not used. It is of the VIctory exe, not Larp.
