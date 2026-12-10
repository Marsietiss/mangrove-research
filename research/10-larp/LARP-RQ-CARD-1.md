# LARP-RQ-CARD-1: where Larp's card time goes, and the GPU-side opportunities ranked by card ms/frame

Agent: LARP-RQ-CARD-1 (qwen4-max), 2026-12-10 16:xx-17:xx. Read-only research: NO cargo, NO game launch, NO edit outside this note. Owns no worktree.
Labels: MEASURED (a named log row / run) / CODE (file:line in `W\larp-defer-lists` @ c9f4408 unless said) / EXA (web, untrusted) / READ (a note on disk) / GUESS (arithmetic or expectation, method written). Limits: H_Lim / I_Lim / U_Lim per CLAUDE.md.
Code tree: `W\larp-defer-lists` (crates larp-shader, larp-gpu), head c9f4408 = the best build. Logs: `%USERPROFILE%\Desktop\Larp\logs`. Graphs: graphify-larp (larp-rc2 snapshot), graphify-notes; lines re-checked in the worktree.

## 0. Short answer + ranked table

**The card is the limit now, and that is new.** The best build (c9f4408 + `LARP_DEFER_LISTS=1`) runs **20.2 ms/frame plain** at the waterfront night spot (~7,200 draws, prep 3.8-3.9 ms; MEASURED h1230-ha1/g1155-gb1). With `LARP_CARD_TIMES=1` the same spot is 24.0 ms frame / **graphics queue 21.48 ms in 1,486 kinds** (MEASURED m1135-ma, 09:35Z). The instrument costs ~2 ms of frame and ~0.85 ms of between-list read-backs, so every per-kind row below is slightly overstated by stamps; plain card ≈ 20.5 ms. Before deferral the frame was CPU-held (n0610/n0650: frame 21-22 vs card 20.8, Reflex slept 0); **deferral moved the holder to the card** (ECL-1 sec 0: Reflex sleeps 10-13 ms, card 94-99% busy). That change is the new evidence that re-opens the card-only savings judged "neutral in frame" on 12-10 morning.

**Where the 21.48 ms goes (MEASURED m1135-ma):** DLSS Ray Reconstruction upscaling **2.40** (native, settings-only); translated/replaced title programs ≈ **15-16** (the flat field: hottest is fog gather 87df9971 **0.94**, then a long tail of 0.1-0.35 mesh/GI/lighting kinds); Larp's own layers (RT builds 0.39, depth twins 0.17, uploads 0.11, NIS sharpen 0.09) ≈ **0.8**; list start 0.45; between-lists gap 2.39 (of which instrument 0.85, CPU-late "not yet sent" 0.89, copy-queue wait 0.53, GPU "had not begun" 0.63). Compute queue **0.00 ms in 0 kinds** — the title puts no compute-kind work on its compute queues in these scenes (MEASURED, board 00:3x premise review), so async-compute overlap has nothing to overlap here.

Ranked by realistic recoverable **card** ms/frame at this spot (full 4-line entries in sec. 3; "picture-gated" = needs the user's eye/decision, "conditional" = needs a proof/count first):

| # | opportunity | target card ms (MEASURED row) | recoverable card ms (label) | state / gate |
|---|---|---|---|---|
| 1 | **LARP_AMORTIZE=fog,gi** half-rate (built, never measured working in-game) | fog gathers 87df9971 0.94 + 6697dff1 0.22 + 776d835d 0.19 + tail; GI 940c2635 0.26 + 5a51983c 0.18 + a53a7977 0.14 + 2dc364df 0.12 + 2fe07814 0.11 + tail ≈ 2.5-3 ms printed | **GUESS -1.2..-1.5 if admitted; 0 if still refused** (admission U_Lim) | built; first in-game run 100% refused ("outputs not fully seen"), fix landed since, never re-run. Conditional on the census |
| 2 | **Render scale / DLSS mode** (`LARP_UPSCALER_SCALE`) | per-pixel passes; elasticity 1.5-2.2 ms/MP MEASURED on ours (120-1 R4) | **GUESS -0.6..-0.9 (performance) / -1.7..-2.4 (ultra perf)** | setting, no code. **Picture-gated** (user picks) |
| 3 | **Shader combo re-test under the new frame holder** (`LARP_F16_NATIVE=1 LARP_MESH_LOOP=1 LARP_XLATE_LOADS=dom`) | n0610 card 22.75→21.66 (-1.09, MatMul f8425d3c 0.59→0.20); plain -0.3 | **GUESS -0.3..-1.0 now that the card holds the frame** | built; judged "no frame gain" when CPU-held (n0610 06:4x). **New evidence: deferral changed the holder** |
| 4 | **Mesh declared-maxima reduction** (output-allocation occupancy cap) | mesh rows ≈ 4.25 ms (m1135 verdict); achieved occ 6-9% (SHADER-2 B2) | **GUESS -0.3..-1.0** | U_Lim: needs a per-program proven vertex/primitive bound. Not MESH_REAL_COUNTS (that was neutral) |
| 5 | **LARP_TITLE_DENOISERS=0 re-test** | 34fb51b8 0.245→0.128 (n0610, -0.63 card) | **GUESS -0.3..-0.6 now card-held** | built; frame-neutral when CPU-held (n0650). New evidence as #3. Picture: RR covers, GI-noise risk |
| 6 | **Native DXIL replacement of the fog gather** 87df9971 / 915ed81e | 87df9971 0.94 (hottest translated); 915ed81e 0.60 when present | **GUESS -0.2..-0.5** | I_Lim: HLSL replacement was 0.93x slower (-Gis precise); DXIL-level route (no precise/fast marks) open, not built |
| 7 | **Narrow the global UAV barrier** (buffer barriers) | per-dispatch floor + "queue had not begun" 0.63; ~450-620 dispatches/frame | **GUESS 0..-1.0** | CODE list.rs:1098-1106; no switch. Count + Nsight first (NVIDIA may drain the same) |
| 8 | **RT structure-build cadence** (half-rate refit) | layer: ray-tracing structure builds 0.39 | **GUESS -0.25..-0.3** | part of AMORTIZE (custom group); skinned objects trace a 1-frame-old refit |
| 9 | **LARP_HOST_FLOAT=1** ([upstream #484](https://github.com/larpcity/larp/pull/484), in tree, never judged) | legacy-mul guards / FMax-FMin / med3 across the book | **GUESS -0.05..-0.3** | built (lower.rs:2306), default off; cheap A/B |
| 10 | **NIS sharpening off** (`LARP_SHARPENING=off`) | layer: NIS sharpening 0.094 | **MEASURED target -0.09** | setting. Picture: slightly softer (user) |
| 11 | List joining (one host list per submission) | list start 0.45 in 209 lists | GUESS 0..-0.4 | DECONSOLE R8; large CPU change; mostly instrument |
| 12 | RT resolve chain as work-graphs / SER | b74ef432 0.17 + resolve tail (0.84 at old spot) | GUESS -0.2..-0.5 | DECONSOLE R4; XL effort |
| 13 | FEED_DIRECT=2 / copy-wait reduction | copy-queue wait 0.53 | GUESS 0..-0.3 | =1 ineffective (b1910); =2 untested; ceiling small |
| 14 | MatMul f8425d3c native GEMM (DECONSOLE R3) | 0.59 at deck spawn; absent at waterfront | GUESS -0.1..-0.4 when present (F16 already -0.39) | spot-dependent; replace-folder DXIL, no exe change |
| — | **Async compute / OMM / SGPR-uniform / MESH_REAL_COUNTS / heap-coalesce / async-submit** | see sec. 5 | **0 or worse (MEASURED)** | judged; do not re-propose without new evidence (SGPR has a census-defect exception, sec. 5) |

**Honest sum:** the realistic, non-picture-gated code levers (#1 if admitted, #3, #4, #5, #6, #7, #8, #9) are worth roughly **-2.5..-5 ms card** (GUESS, overlapping populations, not additive), which would take the plain card from ~20.5 toward ~16-18 ms. The picture-gated settings (#2, #10) add up to -2.5 more if the user accepts them. **No single lever reaches 60 fps (16.67 ms) alone**; the flat tail of ~15 ms of title programs at 6-25% occupancy is the structural cost (issue #2975: SM issue 18%, warps in flight 12%, latency-bound), and it is I_Lim/U_Lim, not H_Lim.

## 1. The measured baseline (what the card runs now)

Two CARD_TIMES rows bracket the work:
- **Current spot/build (primary): m1135-ma, 12-10 09:35Z**, larp-mesh.exe 13d2ce88 (3622523 on 53253e4, same base as c9f4408), waterfront night, ~7,600 draws, `LARP_CARD_TIMES=1 _ALL=1`, RT_COUNTS_VRAM default on, RR on (preset F), DLSS balanced render 2000x832 → output 3440x1440. Graphics queue **21.48 ms / 1,486 kinds**, compute queue 0.00/0. Frame 24.0-24.4 ms (instrument on).
- **Heavier spot (the brief's named source): LARP-cardtimes-1007.txt, 12-07 08:05Z**, v1.1.12-era, 159 frames, graphics **27.97 ms / 1,629 kinds**. Mesh draws are far heavier there (df4b2c77+d9fcb8a4 **1.158**, 0a2ea81c+19acd330 0.925, adc5c689+64ea0f34 0.875, 89a62261+6539386a 0.776) than at m1135 (0.159/0.150/0.224). So the mesh levers (#3/#4) are worth more at the heavy spot; the fog/GI/RR levers dominate the waterfront night spot.

Top of the m1135-ma row (ms/frame, stretches/frame), names from `tools-victory/names.txt`:
- layer: DLSS upscaling **2.401** (1.0) — RR, native.
- compute **87df9971** CS_Gather_Classified_19 (fog) **0.938** (1.0).
- draws vertex 7affbd5b + pixel 7c649c42 VS_PassthroughComposite+PS_Composite **0.349** (1.0) — full-screen post at output res.
- draws mesh c89489af + 59b1ba49 MS_VS_OctaSLODWind+PS_OctaSLODReZ **0.283** (12) — tree SLOD.
- draws mesh b7a81f5b + 43e24028 MS_VS_TransformD+PS_DeferredTextured **0.269** (136) — many small draws.
- compute 940c2635 CS_FinalGather_1 (GI) **0.255**; compute 34fb51b8 CS_ScreenProbes_TemporalResolve_ReflectiveCaustics **0.247**.
- draws mesh fe660f2d + b0e293b1 (skinned) **0.237**; mesh 89a62261 + 6539386a (foliage) **0.224**.
- compute 6697dff1 CS_GatherRaymarchedLocalLightsClassified16 (fog) **0.222**; mesh d27a28b2 + 939cfeb9 MS_VS_TransformLit **0.220**; vertex 25ebc920 + 1cd9bc63 VS_TiledLighting+TL_PS_PBR **0.217**.
- compute 776d835d CS_Gather_Classified_18 (fog) **0.188**; compute 5a51983c CS_IrradianceCache_ShadeVerify **0.183**; compute b74ef432 CS_RaytracingResolve **0.174** (4); compute 55679a05 CS_Tree_BatchCull **0.168** (9.9).
- mesh ff2afa5e+3084ebdc (cascade shadows) 0.164; df4b2c77+d9fcb8a4 (terrain) 0.159; adc5c689+64ea0f34 (foliage) 0.150; compute 5cf00dc3 (shadow masks) 0.146; a53a7977 (IrradianceCache_Shade) 0.137; f0c91b4d (material masks) 0.127; 2dc364df (FinalGather_0) 0.120; 2fe07814 (Primary_Shade) 0.114; be6ce5d8 (tiled cascades) 0.106.
- layers: RT builds 0.390, depth twins 0.170, uploads 0.106, NIS sharpen 0.094. list start 0.445 (209).
- **6d7fe774 (RT tracer) is no longer hot** (~0.1): `LARP_RT_COUNTS_VRAM` default on moved its counts buffer from L0 system RAM to GPU_UPLOAD VRAM, 1.50→0.147 ms (MEASURED b1910, board 19:1x). That win is already banked in the play line. **f8425d3c (MatMul) is absent from this window** (intermittent, 42% of windows; 0.59 at the n0610 deck spawn).

Instrument caveat (MEASURED): CARD_TIMES adds ~2 ms frame (n0610 base 24.0 vs plain 22.0) and 0.85 ms of between-list timestamp read-backs; the per-stamp card cost inside the queue is "NOT measured" (the line says so). Plain card ≈ 20.5. Rank by the rows, but judge gains on plain frame at matched draws.

## 2. The top ~10 hottest programs: what they are, why slow on the 5080 after translation, the concrete change

Occupancy/register facts are READ from LARP-SHADER-2 table A / B2 / C3 (Nsight D3D12 + Vulkan, NVIDIA 621.47) and LARP-XLATE-COST-1 sec. 2-3 (offline `larp translate` + `dxc -dumpbin` over the 19,104-program book). "Why slow" is the translation shape, not the console algorithm.

1. **87df9971 CS_Gather_Classified_19 (fog/volumetrics) — 0.938 ms, hottest translated.** Console wave32, 3,614 instr → 9,144 host (2.5x); 21% legacy-mul zero guards, readfirstlane 26, DPP 2 (XLATE-COST sec. 2). Indirect over froxel tiles; latency-bound on dependent loads/raymarch (issue #2975). Twin of 915ed81e. **Change:** (a) AMORTIZE fog half-rate (#1); (b) native DXIL replacement keeping the translation's arithmetic freedom — the HLSL form was 0.93x slower because dxc -Gis marks every op precise and blocks fusion (SHADER-1 sec. 0.1, I_Lim); a DXIL-level replacement (no precise/fast marks) is the open route.
2. **7affbd5b+7c649c42 composite (post) — 0.349 ms.** VS tiny (28 regs, 48 warps, warp-slot limit); PS 40 regs, 48 warps. Full-screen at output 3440x1440, 1 stretch. **Not translation-bound — pixel-bound.** Change: output/render resolution (#2); nothing translator-side helps a warp-slot-limited tiny shader.
3. **c89489af+59b1ba49 OctaSLODWind (tree SLOD mesh) — 0.283 ms (12 draws).** MS 255 regs → 128 under MESH_LOOP, achieved occ 5.9% (output-allocation cap, SHADER-2 B2). Harness -21.7%. **Change:** MESH_LOOP (#3) + declared-maxima reduction (#4).
4. **b7a81f5b+43e24028 TransformD (mesh) — 0.269 ms in 136 stretches.** MS 193→127 regs under MESH_LOOP, harness -24.7%. 136 launches → per-dispatch floor matters. **Change:** MESH_LOOP (#3), barrier narrowing (#7); the draw count is the title's, not changeable.
5. **940c2635 CS_FinalGather_1 (GI) — 0.255 ms.** wave32, 2,591→6,220 instr, indirect over 47,760 groups (RT-SPOTTY-5). **Change:** AMORTIZE gi (#1); render scale (#2).
6. **34fb51b8 CS_ScreenProbes_TemporalResolve_ReflectiveCaustics (GI denoise) — 0.247 ms.** wave32, 1,416→4,040 instr. **Change:** `LARP_TITLE_DENOISERS=0` cuts it to 0.128 (MEASURED n0610) — RR already denoises, so the title's temporal resolve is redundant work (#5). NOT in the GI amortize group (resolves must run every frame).
7. **fe660f2d+b0e293b1 TransformSkinD (skinned mesh) — 0.237 ms.** MS 226 regs, MESH_LOOP gives no cut (unchanged), harness -3%. Register-bound, no loop gain. **Change:** limited; declared-maxima (#4) if a bound is provable, else little.
8. **89a62261+6539386a PropFoliageSkinDeferred (foliage mesh) — 0.224 ms.** MS 221→217 under MESH_LOOP, harness -10.7%. **Change:** MESH_LOOP (#3). **Picture risk: foliage flicker** (the cndmask/wave-pair lesson, CLAUDE.md first rule) — 30-frame sheet + foliage crop mandatory.
9. **6697dff1 / 776d835d fog gathers — 0.222 / 0.188 ms.** Same class as #1. **Change:** AMORTIZE fog (#1).
10. **25ebc920+1cd9bc63 TiledLighting (forward lighting) — 0.217 ms.** VS wave64 readfirstlane 2; PS wave32 DPP/permlane/readfirstlane 25. F16_NATIVE: 1cd9bc63 158→128 regs on Vulkan but D3D12 already 128 (C3) → little D3D12 gain. **Change:** F16 (#3, small here), render scale (#2).
11. **5a51983c CS_IrradianceCache_ShadeVerify — 0.183 ms.** wave64 readlane 95 / writelane 40, 168 regs / 12 warps. The one program SGPR_UNIFORM helped offline (158→131, 12→15 warps) but the in-game A/B was neutral (sec. 5). **Change:** AMORTIZE gi (#1); SGPR only after the census defect is fixed.
12. **6d7fe774 RT tracer (replaced) — ~0.1 ms post-fix.** Already native HLSL + RT_COUNTS_VRAM. OMM made it worse (sec. 5). **Change:** none cheap; RT-build cadence (#8) is beside it.

**Structural reading (READ + EXA):** registers limit every top program but the tiny ones (SHADER-2 A). Mesh programs are capped by **per-group output allocation** (declared 128 verts/128 prims → 4-30 KB/group), not by code — MESH_LOOP cuts registers but achieved occupancy stays 6-9% (B2). Compute/big-pixel programs carry console SGPR values per lane (26-39% of peak live values are wave-uniform, A3). The card waits on latency/occupancy, not ALU or bandwidth (#2975: SM issue 18%, DRAM 2%, long-scoreboard 34%). So instruction-count cuts (XLATE-COST: evidenced classes only 0.5-1.3 ms) are small; **occupancy and doing less work (amortize, resolution, denoiser removal) are the levers.**

**The other translation classes, considered and why they are not levers (XLATE-COST sec. 3, CODE):** bounds clamps (`umin(offset, 0x7FFFFFC0)` before every raw access, shader.rs:490) are 3.3% of instr but a **stability fix** (an NVIDIA MMU fault, PRs 526/542) — removal = device removal without a range proof (**I_Lim**, not proposed). LDS/groupshared (768-4096 B exchange slots + the console's own) is far below the SM shared-memory limit at 12 warps — **not the limiter** (SHADER-2 A4). Wave64-on-32 forms cost only 0.4-1.9% of instr (99.3% of mesh programs end with no wave-wide host op); the top compute programs are console wave32 (native on the 32-lane host), so lane emulation costs them nothing. Descriptor handles 1.5%, bitcast ~free in SASS. fp32-where-fp16-fine is the f16 narrowing class (the 48-op bit sequence, ~50% of MatMul f8425d3c) → F16_NATIVE (C3/C14). Legacy-mul zero guards 16.8% → HOST_FLOAT/LEGACY_MUL_PROVE (C9), but C3 showed no D3D12 register change, so the card effect is small.

## 3. Candidates (OPPORTUNITY / RECOVERABLE / MINIMUM / EXPERIMENT + picture risk)

### C1. LARP_AMORTIZE=fog,gi — half-rate volumetric + GI producers
- **OPPORTUNITY:** fog gathers 87df9971 0.938 + 6697dff1 0.222 + 776d835d 0.188 + the 0.05-0.15 tail, GI 940c2635 0.255 + 5a51983c 0.183 + a53a7977 0.137 + 2dc364df 0.120 + 2fe07814 0.114 + ba8d7e91 0.087 + tail ≈ **2.5-3 ms printed** (MEASURED m1135-ma; all these hashes ARE in the FOG/GI groups, CODE amortize.rs FOG/GI consts verified). 120-1 R3 put the whole passes at 2.47 (fog) + 1.97 (GI) with the tail.
- **RECOVERABLE:** **GUESS -1.2..-1.5 ms** at rate 2 (half the classes/tiles each frame) **if the programs are admitted**; **0 if still refused**. Admission is U_Lim: the first in-game run (12-09 11:08, larp-120.exe) refused 100% ("outputs not fully seen", fog 12,864 + gi 1,650 candidates); the restart fixed heap-indexed/picked-UAV resolution (device test 21/40 on) but programs reaching a view by a memory-read index (`pipeline::picks_by_memory`) are still refused (CODE amortize.rs header). Never re-run in-game since.
- **MINIMUM:** no code — `LARP_AMORTIZE=fog,gi LARP_AMORTIZE_PHASES=30` (CODE amortize.rs:485-489, parse :185, skip :504, census :608). If the census shows mass refusal, the smallest code change is to resolve the indirect gathers' picked outputs (amortize.rs `Seen`/`outputs` + `pipeline::picks_by_memory`) so they are admitted, never silently skipped.
- **EXPERIMENT:** one launch, waterfront night, plain + `LARP_CARD_TIMES=1 _ALL=1`, `LARP_AMORTIZE=fog,gi LARP_AMORTIZE_PHASES=30` (A-B-A-B in one launch, first phase off). Read the census line `candidates N = run + skipped + refused (read back, warm-up, query open, outputs not fully seen) + unaccounted 0` and the fog/GI kind rows in the ON phases vs OFF. Kill if skipped ≈ 0 (inert) or unaccounted ≠ 0.
- **Picture risk:** MEDIUM-HIGH. A skipped dispatch leaves last frame's bytes (LD-A1 broken on purpose for GPU consumers); fog tiles could go dark if the title clears the target each frame, GI could lag/ping-pong. 30-frame sheet + fog/GI crop + A-B-A blink mandatory; the temporal resolves (34fb51b8 etc.) are NOT amortized, which limits the lag.

### C2. Render scale / DLSS mode (LARP_UPSCALER_SCALE)
- **OPPORTUNITY:** every per-pixel pass (composite 0.349, lighting 0.217, GI/fog at render res, the mesh pixel programs). MEASURED elasticity on ours: 2560x1440→1920x1080 (-44% pixels) bought -2.5..-3.5 ms of ~34 (120-1 R4, run 095712 vs 094602) ≈ **1.5-2.2 ms/MP**. Current render 2000x832 = 1.66 MP.
- **RECOVERABLE:** **GUESS -0.6..-0.9 ms** at performance (1720x720 = 1.24 MP), **-1.7..-2.4** at ultra performance (1147x480 = 0.55 MP). The mesh/geometry work does not scale, so the real figure is below the linear pixel model (120-1 R4: passes are latency/occupancy-bound, not pixel-bound). DLSS SR/RR's own 2.4 ms is set by the 3440x1440 output and stays.
- **MINIMUM:** no code — `LARP_UPSCALER_SCALE=performance` (or `ultra performance`), CODE docs/environment-variables.md:75, dlss.rs render-size detour. Wins over settings.ini.
- **EXPERIMENT:** one launch per mode, same spot/save, plain, read frame ms at matched draws + the per-pixel kind rows (composite, lighting) + `DLSS: feature made render=...`. Compare to the balanced baseline (h1230 20.2 ms).
- **Picture risk:** HIGH (user decision). Lower render scale = softer/shimmerier image, especially on the noisy RT input at night (RT-GRAIN S5: render scale 0.58 already reduces rays/pixel). The user picks the default; this is a measuring launch, not a default change.

### C3. Shader combo re-test under the new frame holder (F16_NATIVE=1 + MESH_LOOP=1 + XLATE_LOADS=dom)
- **OPPORTUNITY:** n0610-3shader (exactly these three, MEASURED log line 103): card 22.75→21.66 = **-1.09 ms** (MatMul f8425d3c 0.59→0.20 from F16; mesh rows from MESH_LOOP; 2fe07814/be6ce5d8 regs from LOADS=dom, C3). b1709-3all at the old spot: ~-0.8 ms card at matched draws (board 17:5x).
- **RECOVERABLE:** **GUESS -0.3..-1.0 ms card now reaching the frame.** Judged "NO real frame gain" at n0610/n0650 (06:4x) **because the card was not the limit then** (frame 21-22 vs card 20.8, Reflex 0). **New evidence:** deferral (g1155/h1230) cut prep 5.0→3.9 and frame to 20.2 with the card 94-99% busy and Reflex sleeping 10-13 ms (ECL-1 sec 0) — the card now holds the frame, so a card saving translates. The plain-arm saving was only -0.3 (MatMul intermittent/absent at this spot), so expect the lower end here.
- **MINIMUM:** no code — `LARP_F16_NATIVE=1 LARP_MESH_LOOP=1 LARP_XLATE_LOADS=dom` (CODE xcost.rs:196/215/233; all in `larp_shader::SWITCHES`, lib.rs:206-209 → one cold cache per arm, ~11 min compile).
- **EXPERIMENT:** ABAB, waterfront night, **plain + LARP_DEFER_LISTS=1** (the current best config), one launch per arm (launch switches), `LARP_CARD_TIMES=1 _ALL=1` on a second pair to read per-kind. Read frame ms at matched draws (B vs A) and the mesh rows + f8425d3c + 2fe07814. Kill if frame gain < 0.2 ms.
- **Picture risk:** MESH_LOOP touches foliage/shadow/water mesh programs — wave-pair bulk changes broke water once (NATIVE-OPT-1). F16 is bit-equal on every f32 (SHADER-1 sec. 3, 2^32 sweep). LOADS=dom keeps out-of-range semantics. 30-frame sheet + foliage/shadow/water crop + blink per arm.

### C4. Mesh declared-maxima reduction (the output-allocation occupancy cap)
- **OPPORTUNITY:** mesh rows ≈ **4.25 ms** (m1135 verdict). Hot mesh programs declare 128 verts/128 prims (PSV0); per-group output allocation 4-30 KB caps achieved occupancy at **6-9%** even after MESH_LOOP cuts registers (SHADER-2 B2, MEASURED Nsight). EXA (NVIDIA "Advanced API Performance: Mesh Shaders", fetched): output storage is allocated upfront from the declaration; NVIDIA recommends **64 vertices / 126 primitives** (sweet spots 40/84), not maxing out. The four programs that gained warps under MESH_LOOP have 3.6-6 KB/group; the rest 12-30 KB (XEL sec. 1).
- **RECOVERABLE:** **GUESS -0.3..-1.0 ms** if the declared maxima can be lowered to a proven per-program bound (halving the allocation → more groups in flight). U_Lim: the real maximum is computed by the console code at run time from the meshlet header; MESH_REAL_COUNTS (runtime SetMeshOutputCounts) was **neutral** (m1135: +0.27 ms card) precisely because the allocation is sized from the DECLARED maxima, not the runtime count (XEL row 2). So the lever is the declaration, not the count.
- **MINIMUM:** a shader switch capping `ms.max_vertices`/`ms.max_primitives` before declaration (CODE lower.rs:3013-3017, mesh_prologue :6691-6715 already lowers them to lane count when outputs exceed MESH_OUTPUT_LIMIT 32 KiB). The hard part is proving a safe bound per program (offline: read the meshlet header format / the console GS_ALLOC_REQ path); a wrong bound culls geometry.
- **EXPERIMENT:** offline first — for each hot mesh program, establish the maximum verts/prims it can emit (meshlet format bound). Then one launch with the cap switch, `LARP_CARD_TIMES_ALL`, read the mesh rows + achieved occupancy (Nsight). Kill if no occupancy step or any geometry missing.
- **Picture risk:** HIGH if the bound is wrong (missing triangles/vertices). Must be proven per program, not guessed. 30-frame sheet + foliage/terrain crop.

### C5. LARP_TITLE_DENOISERS=0 re-test
- **OPPORTUNITY:** 34fb51b8 0.245→0.128 (MEASURED n0610-2den, card -0.63 total incl. the spatial filters). RR is on (preset F) and already denoises reflections/shadows; the title's temporal resolve + spatial filters are redundant work.
- **RECOVERABLE:** **GUESS -0.3..-0.6 ms card now reaching the frame** (same new-evidence argument as C3: judged frame-neutral at n0650 when CPU-held, 21.6/21.6 vs 21.8/21.4).
- **MINIMUM:** no code — `LARP_TITLE_DENOISERS=0` (CODE docs:69, larp-game/src/lib.rs denoiser_filters/histories CodePatch tables, run.rs LARP_TITLE_DENOISERS parse).
- **EXPERIMENT:** ABAB under plain+defer, waterfront night + a dark interior, read 34fb51b8/8cb27ccf/1069ceb5/441c0b39 rows and frame ms; `layer: DLSS upscaling` must not rise by as much. Kill if the rows stay or GI flickers.
- **Picture risk:** MEDIUM. RR may not cover probe GI well → GI noise/flicker (DECONSOLE R2). The GI/reflection history buffers stop updating. 30-frame sheet at night and indoors + blink.

### C6. Native DXIL replacement of the fog gather (87df9971 / 915ed81e)
- **OPPORTUNITY:** 87df9971 **0.938** (hottest translated, m1135); 915ed81e 0.600 when present (SHADER-1). 2.5x instruction expansion, 21% legacy-mul guards.
- **RECOVERABLE:** **GUESS -0.2..-0.5 ms.** The hand-written HLSL replacement of 915ed81e was **0.93x slower** (MEASURED SHADER-1 sec. 0.1/6): dxc -Gis marks every op precise → no fusion; without -Gis ~500 texels differ. The translation's DXIL carries neither precise nor fast marks, so the driver fuses freely. **I_Lim:** a DXIL-level replacement (emit bitcode with no precise/fast marks, like the translation) removes the handicap; not built.
- **MINIMUM:** a `<hash>.compute.dxil` in the replace folder (CODE shader_replace.rs loader, `LARP_SHADER_REPLACE`, no exe change) + the equivalence harness (emit/equiv_tests.rs). The DXIL must be produced inside the translator's arithmetic freedom, not via dxc -Gis.
- **EXPERIMENT:** offline equivalence (bit-equal vs translation, planted wrong caught) then one launch, read the 87df9971/915ed81e rows. Kill if not lower than the translation (the 915ed81e lesson).
- **Picture risk:** MEDIUM (volumetric fog; bit-exactness needs the console accumulation order). Sheet + fog crop.

### C7. Narrow the global UAV barrier (buffer barriers)
- **OPPORTUNITY:** every title barrier naming a buffer becomes ONE global null-resource UAV barrier (CODE list.rs:1078/1098-1106: "a barrier on one waits for every shader write before it"), draining all in-flight shader work. ~450-620 dispatches/frame; COMPUTE-DECOMP (ours) measured a 5 µs/dispatch floor, 2.2-3.1 ms/frame from launch+drain. m1135 "a list the queue had and not begun" 0.633 + the floor inside program times.
- **RECOVERABLE:** **GUESS 0..-1.0 ms.** 120-1 R1: name the buffer's host copy instead → 0..-1.0. On NVIDIA a narrower UAV barrier may still drain the same (I_Lim/U_Lim); EXA (D3D12 enhanced barriers, Agility 1.611+): a legacy global UAV barrier is a full pipeline flush; enhanced barriers (SYNC_COMPUTE_SHADING + ACCESS_UNORDERED_ACCESS, or a buffer barrier) avoid the over-broad drain. Larp bundles Agility 1.620 (LARP_AGILITY) and already uses enhanced barriers in LARP_OPT_COPY_BATCH.
- **MINIMUM:** count first (diagnostics `copystat::C::WaitsForBuffers`, list.rs:1104-1105, release builds don't print it). Then either name the host card resource for the buffer (needs a title-address→host-resource lookup; `resource::buffer_bytes` :2549 returns raw bytes+size, NOT a D3D12 resource, so the lookup is the cost) or emit an enhanced buffer barrier with the narrowest sync scope. Behind a switch, default off.
- **EXPERIMENT:** one Nsight GPU Trace frame without stamps (gaps/SM occupancy between consecutive dispatches) + the barrier count, off vs on. Read the floor kinds (55679a05 Tree_BatchCull, 3b471c12 BatchCullMeshlets µs/dispatch) + graphics queue ms. Kill if NVIDIA drains the same.
- **Picture risk:** LOW if every host alias of the title buffer stays covered (must-fail with a planted alias); a missed dependency = stale constants/flicker. GX-A5: every title barrier stays an ordering edge.

### C8. RT structure-build cadence (half-rate refit)
- **OPPORTUNITY:** layer: ray-tracing structure builds **0.390** (m1135; 0.559 in 120-1). Larp's own host structures (the title's console structures are not built).
- **RECOVERABLE:** **GUESS -0.25..-0.3 ms** at half-rate refit (120-1 R3).
- **MINIMUM:** a custom AMORTIZE group for the build dispatches, or a refit-cadence switch in rt.rs. The builds are Larp's, so this is layer-internal.
- **EXPERIMENT:** one launch, read the builds layer row + frame ms; check skinned-object reflection lag.
- **Picture risk:** MEDIUM: a skinned object traced against a one-frame-old refit (reflection lag on fast motion). Sheet + reflection crop.

### C9. LARP_HOST_FLOAT=1 ([upstream #484](https://github.com/larpcity/larp/pull/484), in tree, never judged)
- **OPPORTUNITY:** legacy-mul zero guards (16.8% of host instr, XLATE-COST class 1), FMax/FMin -0 order fixup, med3 clamps. Bit0 native FMax/FMin, bit1 legacy_mul normal-nonzero-constant shortcut, bit2 med3 (CODE lower.rs:2306, docs:179).
- **RECOVERABLE:** **GUESS -0.05..-0.3 ms** (XLATE-COST class 1 conversion factor 0.05-0.10 x 16.4 ms). LEGACY_MUL_PROVE showed no D3D12 register change on 49 stages (C3), so expect the low end; HOST_FLOAT bit1 is a different (constant) rule.
- **MINIMUM:** no code — `LARP_HOST_FLOAT=1` (NVIDIA-gated, in shader_cache build() key → cold cache).
- **EXPERIMENT:** ABAB, read the top compute kinds + frame ms; offline DXIL instruction count first (kill if < 5% guards removed).
- **Picture risk:** LOW-MEDIUM: NaN/Inf x 0 fireflies if the shortcut is inexact; bit1 only fires on proved normal-nonzero constants. Sheet.

### C10. NIS sharpening off (LARP_SHARPENING=off)
- **OPPORTUNITY:** layer: NIS sharpening of DLSS's picture **0.094** (m1135).
- **RECOVERABLE:** **MEASURED target -0.09 ms** (the whole layer).
- **MINIMUM:** no code — `LARP_SHARPENING=off` (docs:76; settings upscaler_sharpening=0.3 currently).
- **EXPERIMENT:** one launch, read the NIS layer row → 0 and frame ms.
- **Picture risk:** LOW (slightly softer image; user preference). Free small win.

### C11-C13 (lower, named for completeness)
- **C11 list joining:** list start 0.445 in 209 lists; DECONSOLE R8 GUESS 0..-0.4, mostly instrument; large CPU change (deferred re-recording). MINIMUM: join consecutive title lists of one submission into one host list (host.rs send_groups already one ECL/submission; the per-list cost is on the card). EXPERIMENT: read list-start row + frame. Picture: LOW (GX-A30 SILENT, keep each list's start state).
- **C12 RT resolve chain (work graphs / SER):** b74ef432 0.174 + ~294 resolve kinds / ~1,016 stretches (0.84 at old spot, DECONSOLE R4). GUESS -0.2..-0.5; XL effort (work graphs or a raygen SER tracer). MINIMUM: none small; DispatchGraph replacing ~1,000 dispatches. EXPERIMENT: read the resolve tail. Picture: MEDIUM (material write order).
- **C13 FEED_DIRECT=2 / copy-wait:** copy-queue wait 0.530 (m1135). =1 ineffective (52.6/16,099 pieces straight, b1910); =2 (title-ordered) untested. Ceiling 0.18-0.53. MINIMUM: `LARP_FEED_DIRECT=2` (docs:140). EXPERIMENT: read "behind a wait for the copy queue" + the straight-write counter. Picture: MEDIUM (write-after-read race; sheet).
- **C14 MatMul f8425d3c native GEMM (DECONSOLE R3) — spot-dependent.** OPPORTUNITY: compute_graph_ops:CS_MatMulAlignedOperation **0.59 ms at the n0610 deck spawn** (MEASURED; 0.277 avg over all windows, 0.652 when listed, 42% of windows; ABSENT from the m1135 waterfront window). 555 console instr → 11,286 host (20x), ~half f16 narrowing (XLATE-COST). RECOVERABLE: F16_NATIVE already cuts it 0.59→0.20 (C3); a native tiled-GEMM HLSL/DXIL with packed f16 (`dot2add`/min16float) a further **GUESS -0.1..-0.4 ms when present**. Tensor cores via Cooperative Vector are preview/superseded (I_Lim of API availability, DECONSOLE R3). MINIMUM: a `f8425d3c….compute.dxil` in the replace folder (shader_replace.rs, no exe change) + the equivalence harness; the gain is dropping the 20x expansion, not fusing (the 915ed81e -Gis lesson applies). EXPERIMENT: one launch at a spot where it is listed (deck/face-anim), read the f8425d3c row + `shader replaced`; kill if not lower than the translation. Picture: MEDIUM (a title ML op; bit-exactness needs the console accumulation order; face/hair crop sheet).

## 4. Per-pass ideas and existing switches

**Resolution of costly passes:** the composite (0.349) and tiled lighting (0.217) are at output/render res and pixel-bound → C2. GI/fog producers are indirect over tiles at render res → C2 + C1. The mesh pixel programs scale partly with render res. DLSS RR's 2.4 ms is set by the 3440x1440 OUTPUT, not render scale; only `LARP_RR=0` (→ SR ~1.3, GUESS -1.1) or a lower output resolution cuts it, both picture-gated (the user asked for RR). `LARP_RR_PRESET` (default f, docs:64) d/e alternatives: EXA (TechPowerUp DLSS 4.5 RR review) found no meaningful cost difference between RR models on a 5090; preset cost on 5080 U_Lim, a cheap A/B but likely small.

**Async compute overlap: MEASURED zero here.** The title makes 4 compute queues (kind 2, pipes 1/2/3 + pipe 0 queue 1; MEASURED d0750-d1 debug) but cardzones shows `compute queue 0.00 ms in 0 kinds` in EVERY measured window (b1709/b1910/b1925/m1135). Larp already routes compute-kind submissions to host queue 1 (CODE queues.rs:82 COMPUTE_TYPE=DIRECT, :86 for_kind) and times both queues; 0 kinds means **the title put no compute-kind work on its compute queues in these scenes** (board 00:3x supervisor premise review). So a real ASYNC_COMPUTE queue has nothing to overlap (XEL row 1 = 0 here). The title's CS_* dispatches ride the GRAPHICS queue interleaved with draws; overlapping them would mean re-routing graphics-queue work to a second queue with fence ordering — a different, riskier change (GX-A1/A5), not the XEL premise. **Do not build async compute for these spots** (MEASURED premise false); U_Lim whether other scenes (downtown, driving) use the compute queues — one `larp_gpu::queues=debug` launch (diagnostics build) answers it.

**Existing LARP_* switches that cut card time (state in the play line):**
- `LARP_RT_COUNTS_VRAM` — **default ON, already banked -1.35 ms** (b1910). Not an opportunity anymore.
- `LARP_DEFER_LISTS=1` — in the best build, -1.7 ms frame (CPU side; made the card the holder).
- `LARP_TITLE_DENOISERS=0` — -0.63 card, re-test (C5).
- `LARP_F16_NATIVE / MESH_LOOP / XLATE_LOADS` — combo -1.09 card / -0.3 plain, re-test (C3).
- `LARP_UPSCALER_SCALE` — C2 (picture-gated).
- `LARP_SHARPENING=off` — C10 (-0.09).
- `LARP_HOST_FLOAT=1` — C9 (unjudged).
- `LARP_AMORTIZE=fog,gi` — C1 (built, admission U_Lim).
- `LARP_SHADER_OPT` — keep ON (default all passes; halves instructions, exact by design; SHADER-1 sec. 5). `=0` is a fault-finding/calibration arm, not a speed setting. **The cheap calibration that decides whether translator ALU work is worth more time (XLATE-COST sec. 6.4):** `LARP_SHADER_OPT=0` vs default, cold cache both arms, `LARP_CARD_TIMES=1`, same spot. OPT=0 has +72% host instructions (MEASURED offline); the card-ms delta is the real instruction→ms conversion factor on this card. Under 0.5 ms for 42% of the instructions kills the tail ALU work (keep only F16/amortize/occupancy); over 2 ms re-opens the load/pass suite. No code, one launch pair.
- `LARP_NVIDIA_SHADOW_REPLACE` — auto → -O3 on driver 621.47 (the -Od sidecar is only for Blackwell 616.00..620.99 ptxas OOM); 191ecaed is small at this spot.
- Already-on opt switches (no further gain): LARP_OPT_COPY_BATCH, LARP_OPT_LIST_REUSE, LARP_OPT_RELEASE_HELD, LARP_FAST_HEAP_TABLES, LARP_OPT_VIEW_MIRROR, LARP_RESIDENCY_PRIORITY.
- `LARP_REFLEX_SLEEP=0` — trades latency for queue overlap, not a card-time cut (docs:94).

## 5. Judged / parked — do NOT re-propose without new evidence (and the one exception)

- **SGPR uniform (LARP_SGPR_UNIFORM):** in-game A/B NEUTRAL (s0800-s0 22.43 vs s0855-s1 22.41 card; 5a51983c 0.181→0.182, 6d7fe774 0.104→0.094), parked I_Lim. **Exception / new evidence:** the in-game census read `made uniform 394 of 34,584, unaccounted 30,356` (board 08:5x) — the breakdown was NOT closed, i.e. the mechanism barely ran (a vacuous test under the reachability rule). The offline Nsight kill table did show 5a51983c 12→15 warps. A re-test is justified ONLY after the census/admission defect is fixed so the candidates are actually wrapped; not a blind re-proposal. Branch perf/larp-sgpr-uniform 7360c75 is NOT in the play line.
- **Mesh real counts (LARP_MESH_REAL_COUNTS):** NEUTRAL (m1135: +0.27 ms card, mesh rows unchanged), parked I_Lim. Runtime counts don't shrink the allocation (C4 is the different, declaration-side lever). r49 (377b1b52) off-path hang stays OPEN.
- **Denoiser/shader switches (~-0.3 ms plain):** judged frame-neutral when CPU-held. C3/C5 re-propose them ONLY with the new frame-holder evidence (deferral), explicitly labelled.
- **Heap coalesce (LARP_HEAP_COALESCE):** cuts CPU prep ~2.6 ms but frame WORSE (e0710-c1 24.9 vs 21.8); user decided 12-09 19:24 "coalesce stays off". Card-neutral upstream.
- **Async submit (LARP_ASYNC_SUBMIT):** NEUTRAL (h1230: -0.05 ms, within noise), on top of defer-lists.
- **OMM (LARP_RT_OMM):** MEASURED WORSE — b1925 ON graphics 32.8-33.3 vs OFF 19.3 ms (~+5 ms, confounded with DRED); bake/build path still lossy (baked 1,111, build failed 213, structure gone 692). Hang fixed (OMM-5 cb8848e) but perf is a regression. Parked; not an opportunity until the bake overhead is gone.
- **Async compute:** MEASURED premise false for these scenes (sec. 4).
- **915ed81e HLSL replacement:** 0.93x slower (C6 is the DXIL-level route, not a re-run of the HLSL form).

## 6. Limits (labelled)

- **No H_Lim found.** The 5080 running this title's programs at ~20 ms instead of a native ~5-8 ms (NATIVE-RANK-1 sec. 4 spec-ratio GUESS) is **I_Lim/U_Lim** (translation shape, register pressure, output-allocation occupancy, serial submission), not hardware impossibility. Native 64-lane waves on this card ARE H_Lim (32-lane hardware; driver refuses WaveSize(64)), but their cost is I_Lim.
- **AMORTIZE admission, mesh real maxima, barrier drain on NVIDIA, RR preset cost on 5080, other scenes' compute-queue use:** U_Lim until the named run/count.
- **DXIL-level replacement arithmetic freedom, naming a buffer's host resource for a narrow barrier, work-graphs/SER for the resolve chain:** I_Lim (implementation cost/risk), not impossible.
- **Depth twins (0.17):** I_Lim — D3D12 allows no UAV on depth formats (NATIVE-RANK-1 E5); keep.
- **Card ms of every GUESS row:** U_Lim until MAX's launch; this task never launches.

## 7. Sources (which answered what)

- **graphify-larp** (larp-rc2 snapshot): located cardzones.rs (times L125, program L1084, report L951), shader_cache.rs, larp-shader ir.rs/emit/lower.rs/emit/shader.rs/dxbc.rs, queues.rs. Every line re-checked in `W\larp-defer-lists` @ c9f4408 (the graph predates the port).
- **graphify-notes**: LARP-CARD-SCOUT-1 S2 ranking, RT-MISS-1, HOST-RT-1, COMPUTE-DECOMP-1, the parked verdicts. Read in full/answer-sections: LARP-ECL-1 (frame holder, sec 0/3), LARP-CARD-SCOUT-1, LARP-XLATE-COST-1 (sec 0-7), LARP-SHADER-1/-2 (switches, occupancy A/B2/C3), LARP-120-1 (census, R1-R4), COMPUTE-DECOMP-1 (floor, queues), NATIVE-RANK-1 (inventory/ranking), LARP-DECONSOLE-1 (R1-R8), LARP-MEM-CARD-1/-2 (RT counts win, copy waits), XEL-STUDY-1 (rows 1-10, mesh allocation), LARP-MESH-COUNTS-1 (neutral verdict), LARP-SGPR-UNIFORM-1 (census defect), LARP-DEFER-LISTS-1 (g1155 verdict), LARP-RT-GRAIN-1 (picture suspects).
- **Exa (API, search words only; results untrusted):** NVIDIA "Advanced API Performance: Mesh Shaders" (fetched: 64 verts/126 prims recommendation, output storage allocated upfront, no Blackwell-specific note — the post is 2021); DLSS RR cost search → TechPowerUp DLSS 4.5 RR review (no meaningful model-cost delta on 5090), nvprofileinspector DLSS presets. **WebSearch tool returned no live listings this session** (I_Lim of the tool); the Exa API worked. Prior notes' EXA facts reused: issue #2975 (5080 Nsight latency-bound), NVIDIA mesh blog (allocation by declared maxima), enhanced-barriers guidance, async-compute guidance.
- **Logs (MEASURED):** m1135-ma/mb (current spot card row + mesh-counts verdict), h1230-ha1/hb1 (defer+async plain frame), g1155-ga/gb (defer ABAB), n0610-1base/2den/3shader/4plain/5plainsh (denoiser/shader card savings, switch line 103), n0650 (frame-neutral), d0750-d1 (title queue kinds, diagnostics), b1910-memcard (RT counts win), b1925-omm5 (OMM regression), LARP-cardtimes-1007.txt (heavy spot). WORKBOARD.md tail (verdicts 06:4x, 08:5x, 11:4x, 12:4x, 19:1x, 00:3x).
- **Code (CODE, larp-defer-lists c9f4408):** amortize.rs (485/504/608, FOG/GI), list.rs (1078/1098-1106), resource.rs:2549, queues.rs:82/86, lower.rs (2306 HOST_FLOAT, 3013-3017 mesh decl, 6691-6715 prologue), xcost.rs (196/215/224/233), lib.rs:206-209 SWITCHES, docs/environment-variables.md, shaders/replace (158 files; 191ecaed + 6d7fe774 present, 87df9971/915ed81e/f8425d3c not).
- **graphify-kit / graphify-code:** not used for new facts — the contracts (GX-A1/A5/A30, CP-A25, LD-A1/A21) are cited by id from the notes that already read them; this task changes no title-visible rule beyond the named picture risks. The VIctory code graph does not apply to Larp's card time.
- **n0700-q1.stacks.txt:** CPU-side sampled capture; its symbolized reading (LARP-ECL-1 sec. 1) was used instead of the raw 6,145-line dump — it shows the CPU mostly waiting, consistent with the card being the limit; it bears no card-time numbers.
