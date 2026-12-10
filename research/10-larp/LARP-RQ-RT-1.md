# LARP-RQ-RT-1: the ray-tracing cost in Larp and how to cut it on the RTX 5080

Agent: LARP-RQ-RT-1 (qwen4-max), 2026-12-10 ~16:2x-17:0x. Read-only research: no cargo, no game launch, no worktree, no edits outside this note.
Scope: RT only (AS builds/refits, ray queries/traces, RT denoise, RT counts buffer, the RT resolve chain). The general hot-program table belongs to sibling LARP-RQ-CARD-1 and is not duplicated here.
Labels: MEASURED = a log row; CODE = file read in `W\larp-defer-lists` (c9f4408) unless named; KIT = console docs (own words); EXA = web (untrusted text); GUESS = inference. Limits: H_Lim / I_Lim / U_Lim.

**Restart (supervisor 16:31):** the first hand-back answered ray-query translation cost as prose (§4.10) but not as a ranked opportunity with the four fields, and omitted it from the summary. Now delivered: ranked row **5b** + full §4.10 (OPPORTUNITY/RECOVERABLE/MINIMUM/EXPERIMENT/picture risk) + the translated-vs-native RT split (§3/§4.10). MAX's acceptance was withdrawn (WORKBOARD 16:3x CORRECTION).
**User decision 16:31 in force** (notes\current\DECONSOLE-USER-1210.md, "semantic GPU recompilation"): concentrate on algorithm-level native replacement and architecture-level scheduling, NOT instruction translation; five tracks (GPU profiling / native compute / GPU scheduling / shader specialization / rendering architecture), each with native differential tests, measured GPU timings, explicit rejection criterion. **LARP_AMORTIZE half-rate = a rendering-quality modification, not an equivalent optimization** (prefer reprojection with explicit history validity). Applied: rank 4 downgraded to quality-change; rank 5/5b framed as native algorithm-level replacement.

## 0. Ranked table (RT opportunities, waterfront night spot)

RT total ≈ **1.97-2.14 ms/frame of ~21.5-22.8 ms graphics queue (~9%)** at the night spot (MEASURED, sec 3). On foliage-heavy scenes the tracer alone rises to 0.76-5.5 ms (LARP-120-1 / OMM-1), so RT's share is scene-dependent. Baseline c9f4408 card ~20.2 ms (brief); the card is the limit there (LARP-ECL-1 sec 0), so card savings convert to frame ms.

| # | opportunity | card ms opportunity (source row) | recoverable (label) | minimum (switch / file:line) | state |
|---|---|---|---|---|---|
| 1 | **Skip the title denoisers RR already replaces** | denoise family 0.30-0.41 ms (34fb51b8 0.246-0.248, 8cb27ccf 0.075-0.089, 1069ceb5+441c0b39+4031c6c0 ~0.04); n0610 A/B: card **-0.63 ms** MEASURED | **0.3-0.6 ms** MEASURED card; frame conversion GUESS (card-limited spot) | `LARP_TITLE_DENOISERS=0` EXISTS (apps/larp/src/run.rs); full skip of the 4 stages = DECONSOLE-1 R2 CodePatch (build) | switch exists; R2 extension not built; n0650 frame was NEUTRAL (card not limit there) — retest on c9f4408 |
| 2 | **Build/rehydrate dedup + refit policy + forced compaction** | builds layer 0.387-0.430 + position copies 0.043-0.048 + instance passes 0.028-0.029 ≈ **0.46-0.50 ms** | GUESS **0.1-0.3 ms** (frequency U_Lim: no release counter; refit ~10x cheaper than build, EXA via HOST-RT-1) | rt.rs `record_jobs` :3257 (no content-keyed skip exists, CODE); `host_inputs` :2874 passes title flags verbatim | not built; count-only info line first |
| 3 | **OMM (opacity micromaps)** | tracer 6d7fe774: 0.070-0.126 night, **0.756 all-windows, max 5.51** (OMM-1); EXA Indiana Jones 5080: TraceMain 7.90→3.58 (-55%) | night: U_Lim (tracer cheap there); foliage: GUESS 0.2-0.5 (OMM-5), up to -55% of tracer (EXA). Current net COST: plain-top double build + bake; b1925 ON +5 ms confounded by DRED | `LARP_RT_OMM=1/2` BUILT (cb8848e hang fix, 86 tests); attach count + no-DRED rerun owed | built, hang fixed, no clean A/B yet |
| 4 | **RT chain amortization (half-rate)** — ⚠ user 16:31: a rendering-QUALITY change, not an equivalent optimization; prefer reprojection with explicit history validity | trace 0.43 + resolve 0.72 + builds 0.46 ≈ 1.6 ms night; all-windows RT 1.16 + builds 0.57 (120-1 R3) | GUESS **-0.3..-0.6 ms** (120-1); whole chain must skip together (indirect args); **downgraded per user 16:31** — not an equivalent optimization | `LARP_AMORTIZE` DESIGNED (120-1 sec 5), not built; user prefers reprojection + history validity | designed; quality-change, needs user sign-off |
| 5 | **Native replacement of hottest RT resolve** | b74ef432 standard_uber CS_RaytracingResolve **0.167-0.187 ms**; family ~300 kinds 0.72-0.82 ms | GUESS 0.05-0.15 for the top one; long tail | `LARP_SHADER_REPLACE=<folder>` EXISTS (shader_replace.rs by-hash loader); one HLSL + equivalence harness | mechanism exists, no RT-resolve replacement written |
| **5b** | **Ray-query shader translation cost** (the brief's named item; full treatment §4.10) | translated walks TABLE-7 **0.106-0.111 ms**; whole translated RT population ≈ **1.03-1.09 ms** (resolve 0.72-0.82 + RT aux 0.20 + TABLE-7 0.11) vs native hand-written tracers only **0.12-0.14 ms**. Per-query lowering overhead: `emit_ray_valid` ~13-17 float cmp/select/and ops + 8-register bit-cast marshalling + guard/phi joins + Proceed spin (rayquery.rs:127-278, :571) | ray-query-specific GUESS **≤0.05 ms** on TABLE-7; U_Lim exact share (no card A/B of Larp translated code exists, XLATE-COST §6.4; card latency/occupancy-bound: SM issue 18%, warps 12%, #2975 → instruction removal ≠ linear ms). Lever = **native algorithm-level replacement** of the translated walks/resolve (user 16:31), not micro-tuning the lowering | rayquery.rs:127-278 (`ray_query`/`ray_trace`/`ray_proceed`), `emit_ray_valid` :571, `site_ray` :167; sites.rs TABLE (7 hashes); `LARP_SHADER_REPLACE` loader shader_replace.rs:1119; general switches LARP_SGPR_UNIFORM/F16_NATIVE/XLATE_LOADS=dom | lowering exists; TABLE-7 are translated (walk substituted, hit shading still console code); no native replacement of them written |
| 6 | **RT quality settings (zero code)** | tracer + builds + resolve rows move with bvh_quality / rt_local_shadows / ssro_sample_count / reflection_quality | U_Lim (rows `untested`, settings.rs:733-789) | F10 / settings.ini: `bvh_quality` (0x4f8, live), `rt_local_shadows` (0x58c, live), `ssro_sample_count` (0x5b8, live), `reflection_quality`/`global_illumination_quality` (reset) | exists, never measured |
| 7 | **SER / HitObject** | tracer 0.43 ms night (divergent hit shading) | GUESS 0-0.2 night (title ALREADY ray-bins/shader-bins for coherence); EXA synthetic ~40% (4090), AW2 ~1/3 with OMM+SER | SM 6.9 + Agility 1.619 + HitObject rewrite; Larp dxc = cs_6_6 (I_Lim) | not near-term |
| 8 | **Cluster/mega geometry (CLAS+PTLAS)** | would replace per-BLAS builds/refits | U_Lim; preview only (Agility 1.722-preview, 2026-10-28; DXR spec Part 2 v0.42) | huge rewrite; not retail (I_Lim) | not near-term |
| 9 | Instance culling / position-pool elimination / barrier narrowing | instance pass 0.028; position copies 0.043; barriers inside builds | ≤0.03 / ≤0.05 / GUESS ≤0.05 — ceilings too small for the risk | rt.rs INSTANCES :4319 (no host cull; title culls first); TRIANGLES :4412 | not worth it now (I_Lim) |
| — | **RT counts buffer** | DONE: LARP_RT_COUNTS_VRAM on by default, **-1.35 ms** MEASURED ([upstream #2335](https://github.com/larpcity/larp/pull/2335); GPU_UPLOAD UAV, 38,288 B) | remaining CPU BAR reads = µs | rt.rs `counts_buffer` :318 | shipped |

## 1. Pre-reads done

- Pack file (full; truncated on disk at its own marker).
- `logs\prof\n0700-q1.stacks.txt` + `LARP-ECL-1.md` sec 0-1: SAMPLED window, frame times not comparable. Card is the limit at the measured spots (n0610 card 97-99% busy, Reflex sleeps 10-13 ms; n0650 94.5-96%, idle 1.0-1.4 ms; CPU submit ~10.4-11.1 ms ahead). GPU-side RT savings convert to frame ms where the card limits.
- Existing research read (not redone): LARP-OMM-1 (full design + 64-program route table + sec B console-parity analysis), OMM-2/3/4/5 (bake fixes, hang cb8848e), LARP-RT-GRAIN-1 (grain suspects; 86 replacements = console tracers translated, none is a denoise), LARP-NIGHT-N0610 (denoiser A/B, defer-lists f0950 -2 ms), LARP-DECONSOLE-1 R2 (denoiser skip targets), LARP-MEM-CARD-1/2 (counts VRAM), LARP-120-1 + counts (kinds table, R3 amortize), NATIVE-RANK-1 (VIctory context), HOST-RT-1 sec 0-3 (console RT contract map, 85-program inventory), LARP-XLATE-COST-1 (translation cost classes), LARP-RQ-CARD-1 (sibling draft, avoided duplication).

## 2. Sources (what each answered)

- **graphify-notes**: located prior RT work (LARP-CARD-SCOUT-1 S2, GAME-SETTINGS-PORT-1 RT rows, HOST-RT nodes, CARDZONES-REVIEW-1). Confirmed no prior RT-cost accounting note exists.
- **graphify-larp** (snapshot larp-rc2; lines verified in W\larp-defer-lists): RT code = `crates/larp-gpu/src/rt.rs` (5,807 lines: record_jobs :3257, host_inputs :2874, prebuild :2906, post_build :3855, instance_array :3980, write_copies :4005, TRIANGLES :4412, INSTANCES :4319, counts_buffer :318, structure :1417), `crates/larp-shader/src/emit/rayquery.rs` (synthetic walk -> inline DXIL RayQuery; SKIP_PROCEDURAL_PRIMITIVES :39), `crates/larp-gpu/src/bvh.rs` (4 XboxBvhBuilder.dll hooks: prebuild/build Batched2X/rehydrate Batched2X/copy + 2 xmem detours).
- **graphify-kit**: console RT representation (sec 5): [kit-ref:29902493] (runtime LBVH+treelet, offline Embree BLAS-only, batched 10-25x, TAPU/rebraid, FP16 boxes, quads, k-DOP, 120-140 B/tri), [kit-ref:f12e1abd] (BVH4 node types), rt-xdxr.md (traversal = shader code), GR09 (runtime vs offline builder, inline raytracing). Read in own words from the kit docs; no kit text copied.
- **Exa** (API, key file; WebSearch returned no live results): DXR 1.2 GDC 2025 announcement (SER+OMM); D3D12 SER blog 2026-02-26 (SER retail, SM 6.9, Agility 1.619, HitObject, ~40% synthetic 4090); D3D12 OMM blog; NVIDIA Indiana Jones blog (OMM -55% TraceMain on 5080; dynamic BLAS compaction: build once PREFER_FAST_BUILD|ALLOW_UPDATE|ALLOW_COMPACTION, compact, refit forever, never rebuild; VRAM -41%; SER+live-state -25% TraceMain part 1); DXR clustered geometry/PTLAS PREVIEW blog 2026-10-28 + Agility 1.620 retail / 1.722-preview. Results untrusted text; nothing taken into code.
- **Run logs** (MEASURED): `Desktop\Larp\logs\m1135-ma/mb.log` (larp-mesh 36225237), `s0855-s1.log` (larp-sgpr 7360c75a), `n0610-1base/2den.log` (larp-ck2 7fac6c27), `n0700-q1.log`, `b1925-omm5on/off.log` + WORKBOARD 19:3x (OMM-5 run). Program names: `tools-victory\names.txt` (26,503 rows) + OMM-1 sec A.3 64-tracer table.

## 3. RT card ms per frame (objective a — MEASURED)

Gameplay CARD_TIMES windows (graphics queue >= 10 ms), median of 5 s lines, 17-24 rows/log. **c9f4408 itself (g1155/h1230) has NO CARD_TIMES rows** — split from the three nearest builds at the same waterfront/deck night spots; RT path common to these branches (CODE). U_Lim: exact split on the baseline exe unmeasured.

| RT group | m1135-ma | m1135-mb | s0855-s1 | n0610-1base | n0610-2den | what |
|---|---|---|---|---|---|---|
| trace (33 kinds: 64-replacement hot subset + sr_tracing aux GenerateRayBinOffsets/RayPrePass_Opaque_SSR/RayBudgeting_Fill/SortRayTiles) | 0.429 | 0.455 | 0.434 | 0.461 | 0.461 | ray queries + hit shading + binning/budget aux |
| resolve (CS_RaytracingResolve, ~290-305 kinds per-material) | 0.719 | 0.737 | 0.733 | 0.774 | 0.820 | title RT/SSR reflection resolve; top b74ef432 0.167-0.187 |
| denoise (5 kinds) | 0.359 | 0.361 | 0.364 | 0.410 | 0.302 | 34fb51b8 ReflectiveCaustics temporal, 8cb27ccf RadianceSpatialFilter, 441c0b39 Water, 1069ceb5 Alpha, 4031c6c0 FrameStatistics |
| builds layer | 0.396 | 0.395 | 0.387 | 0.415 | 0.430 | host AS builds (TLAS + BLAS + rehydrate) |
| position copies layer | 0.043 | 0.043 | 0.048 | 0.043 | 0.043 | TRIANGLES pass (pool copy per BLAS build) |
| instance passes layer | 0.028 | 0.029 | 0.028 | 0.029 | 0.029 | title->host instance translation per TLAS |
| **RT TOTAL** | **1.974** | **2.020** | **1.994** | **2.132** | **2.085** | ~9% of graphics queue |

Top trace kinds (m1135-ma): 6d7fe774 RaytraceVBuffer Mixed WithFar 0.070 (0.126 n0610 deck; 0.756 all-windows, 2.7 stretches/frame, max 5.51 — foliage), 36f04a4e GatherAlphaVBuffer_WithFar 0.035, caf96a32 CollisionRaytraced 0.029, f22a76fc ScreenProbes_TraceRays 0.026, 9d1d228b GenerateRayBinOffsets 0.023, 7168dd78 RayPrePass_Opaque_SSR 0.021.
**Not RT** (excluded, RT-fed consumers): FinalGather_0/1 (2dc364df 0.12-0.27, 940c2635 0.25), IrradianceCache_Shade/ShadeVerify (a53a7977 0.136, 5a51983c 0.18), Primary_Shade (2fe07814 0.12) ≈ 0.8 ms; volumetrics GatherRaymarchedLocalLights (6697dff1 0.22) = raymarch not BVH; **f8425d3c MatMul = SIM/ANIM/ML, NOT RT** (corrects a possible misread of LARP-NIGHT-N0610; names.txt: compute_graph_ops).
Denoiser A/B (MEASURED n0610): LARP_TITLE_DENOISERS=0 → 34fb51b8 0.246→0.128, card -0.63 ms; frame NEUTRAL at n0650 (card not the limit there). 4031c6c0 FrameStatistics makes exposure the title reads — NOT skippable (DECONSOLE-1 R2).
Counts buffer: LARP_RT_COUNTS_VRAM on by default (-1.35 ms MEASURED, #2335; GPU_UPLOAD UAV 38,288 B, route logged). Cost now inside trace rows; no separate row.
n0700-q1 CARD_TIMES rows are truncated (many kinds n=1-4); used only for builds layer (0.396), not per-program.
**Translated vs native split (MEASURED, full table §4.10):** of the ~2.0 ms RT total, only **0.12-0.14 ms** is hand-written native tracers (the 64 replacements); **≈1.03-1.09 ms** is translated title programs (resolve family 0.72-0.82 + RT aux 0.20 + TABLE-7 walks 0.11). The ray-query-specific translation overhead is in the TABLE-7 walks; resolve/aux pay the general translation tax. This is the population the user's 16:31 native-algorithm-replacement track targets.

## 4. Opportunities (objective b — each: OPPORTUNITY / RECOVERABLE / MINIMUM / EXPERIMENT / picture risk)

### 4.1 Skip title denoisers RR replaces (rank 1)
- OPPORTUNITY: denoise family 0.30-0.41 ms (sec 3); n0610 card -0.63 ms MEASURED with LARP_TITLE_DENOISERS=0. RR (DLSS Ray Reconstruction) already on (LARP_RR; b1709 ray_reconstruction=true MEASURED).
- RECOVERABLE: 0.3-0.6 ms card MEASURED; frame conversion GUESS at card-limited c9f4408 spot. DECONSOLE R2 full-skip target 0.39 ms (34fb51b8+8cb27ccf+1069ceb5+441c0b39), GUESS 0.1-0.35.
- MINIMUM: `LARP_TITLE_DENOISERS=0` EXISTS (run.rs:557-562; larp-game/src/lib.rs:43-100 denoiser_filters/histories CodePatch). R2 extension = new value `gi` patching the 4 stages (RVAs, build).
- EXPERIMENT: one launch ABAB at waterfront night on c9f4408, LARP_CARD_TIMES=1; rows compute 34fb51b8/8cb27ccf/1069ceb5/441c0b39 vanish/halve, graphics queue ms; 4031c6c0 must NOT move (exposure). 30-frame sheet + blink.
- Picture risk: GI noise/flicker if RR does not cover probe GI well (GUESS); reflections covered. n0610 sheet normal with RR on. Keep 4031c6c0.

### 4.2 Build/rehydrate dedup + refit policy + forced compaction (rank 2)
- OPPORTUNITY: builds 0.387-0.430 + position copies 0.043-0.048 + instances 0.028-0.029 ≈ 0.46-0.50 ms/frame. CODE: every title build/rehydrate call → a host build; **no content-keyed skip exists** (record_jobs :3257; rehydrate = full host build from geometry descs, rt.rs header :24-26 — the console merely unpacks streamed bytes). host_inputs :2874 passes the title's flags verbatim (FAST_TRACE/FAST_BUILD/ALLOW_UPDATE/ALLOW_COMPACTION are the title's RDNA2-tuned choices). Update without an updatable structure → full build, counted C_UPDATE_WITHOUT :3512.
- RECOVERABLE: GUESS 0.1-0.3 ms. Refit ~10x cheaper than build (EXA via HOST-RT-1 sec 2). Indiana Jones (EXA): dynamic BLAS built once PREFER_FAST_BUILD|ALLOW_UPDATE|ALLOW_COMPACTION, compacted, then refit forever (vegetation returns to rest pose); VRAM -41%, per-BLAS compacted ~50%. Frequency of identical rehydrates / unchanged TLAS = U_Lim (debug counters C_TOPS/C_BUILDS/C_UPDATES/C_REHYDRATES/C_COMPACTED never observed in a release log).
- MINIMUM: (a) count-only info line (builds/updates/rehydrates/copies per frame + identical-input fraction) — small build; (b) content-keyed skip in record_jobs (key = dest + geometry-desc bytes + flags); (c) flag override in host_inputs (force ALLOW_COMPACTION on BLAS, convert eligible full rebuilds to PERFORM_UPDATE); (d) TLAS skip when instance bytes unchanged.
- EXPERIMENT: count launch first (which fraction is dedup-able), then A/B; rows builds layer + position copies + graphics queue. Must-fail test: changed input MUST rebuild (stale skip = wrong geometry).
- Picture risk: refit reflects moved vertices same frame (HOST-RT-1 R5); a stale skip shows as ghost geometry. Compaction changes the compacted size the title reads (S2 SILENT — Larp already answers from host postbuild, consistent). Structure bytes are Larp's own buffers, title CPU never reads them (rt.rs header :29-42) → build quality/policy free if hit results match.

### 4.3 OMM (rank 3)
- OPPORTUNITY: tracer 6d7fe774 0.070-0.126 night, 0.756 all-windows, max 5.51 (OMM-1). EXA Indiana Jones 5080: TraceMain 7.90→3.58 (-55%), any-hit samples -67%; PREFER_FAST_TRACE micromap build +5% more.
- RECOVERABLE: night U_Lim (tracer cheap); foliage GUESS 0.2-0.5 (OMM-5), up to -55% of tracer (EXA). **Current net COST**: plain-top double build + second instance pass every frame (OMM-1 sec A I_Lim) + bake. b1925-omm5on (MEASURED WORKBOARD 19:3x): NO hang (cb8848e fix holds), baked 1,111, but graphics ON 32.8-33.3 vs OFF 19.3 ms, frame 34.4-34.9 vs 29.0 — ON +5 ms CONFOUNDED by DRED. Refusals: opaque geometry 529,522 (most geometry needs no micromap), **updatable structure 138,130** (skinned/moving BLAS refused for bake), build failed 213, structure gone 692.
- RECOVERABLE blockers (I_Lim): updatable BLAS refused (the foliage that moves most is skipped); plain-top double build; 95% instances "other contribution" (OMM-5). Hang fix NOT proven (attach count not logged).
- MINIMUM: `LARP_RT_OMM=1/2` BUILT (cb8848e, 86 tests, builds\larp-omm-5 f67c5faa). Owed: attach count + rerun WITHOUT DRED; bake updatable BLAS (or refit-aware twin); plain-top only for tops a non-listed program binds.
- EXPERIMENT: ON/OFF at a FOLIAGE-heavy spot (not the night waterfront), no DRED, LARP_CARD_TIMES=1; rows 6d7fe774 + builds layer + omm count line (baked/published/withheld/instances with micromaps). 30-frame sheet + blink mandatory.
- Picture risk: mode 1 D1/D2 (transparent micro-triangle skipped where console commits) + D3 cap timing; mode 2 keeps hits (OMM-1 sec B). D7 stale texture mip. User eye before any default.

### 4.4 RT chain amortization (rank 4)
- OPPORTUNITY: trace 0.43 + resolve 0.72 + builds 0.46 ≈ 1.6 ms night; all-windows RT 1.16 + builds 0.57 (120-1 R3). At 60-120 fps a 30 Hz-refreshed pass still updates 2-4x the console's 30 fps.
- RECOVERABLE: GUESS -0.3..-0.6 (120-1 R3 RT row); builds -0.25..-0.3.
- MINIMUM: `LARP_AMORTIZE` DESIGNED (120-1 sec 5: draw.rs:4200/6905/3074 beside is_skipped, per-group admission line, N=2..4, phases switch), NOT built.
- EXPERIMENT: ABAB phases (LARP_AMORTIZE_PHASES) at night; rows tracer + resolve + builds; admission line unaccounted=0.
- Picture risk: the tracer's ray bins/counts feed the per-material resolve dispatches by indirect args — **the whole chain must skip together** or resolves read stale bins; reflections lag a frame (judder at speed). User eye.
- **User 16:31: half-rate amortization is a rendering-QUALITY modification, not an equivalent optimization.** Downgraded: prefer reprojection with explicit history validity (a native rendering-architecture track item) over dropping updates. Needs user sign-off before any default; kept in scope as a quality-change option, not ranked as an equivalent win.

### 4.5 Native replacement of hottest RT resolve (rank 5)
- OPPORTUNITY: b74ef432 standard_uber CS_RaytracingResolve 0.167-0.187 ms; family ~300 kinds 0.72-0.82 ms (long tail). These are TRANSLATED title programs (translation cost applies, unlike the 64 hand-written tracers).
- RECOVERABLE: GUESS 0.05-0.15 for the top one (DECONSOLE R3 pattern: drop translation expansion). 915ed81e lesson: a replacement ran 0.93x (not faster) — measure.
- MINIMUM: `LARP_SHADER_REPLACE=<folder>` EXISTS (shader_replace.rs by-hash loader, "shader replaced" :1119); one HLSL + emit/equiv_tests.rs harness. No exe change.
- EXPERIMENT: row b74ef432 in windows where listed; log "shader replaced"; equivalence bit-compare vs translation.
- Picture risk: resolve output bit-exactness (accumulation order); SILENT (title ML/resolve op).

### 4.6 RT quality settings (rank 6, zero code)
- OPPORTUNITY: tracer + builds + resolve rows move with quality. settings.rs:733-789 `untested` rows: global_illumination_quality (0x4a8, reset), reflection_quality (0x4c4, reset), bvh_quality (0x4f8, **live**), rt_local_shadows (0x58c, **live**), ssro_sample_count (0x5b8, **live**, 1/2/4/8).
- RECOVERABLE: U_Lim (never measured). bvh_quality likely trades build cost vs traversal (KIT: build-quality options); rt_local_shadows drops the RTShadowTrace family; ssro_sample_count drops SSR samples (RayPrePass_Opaque_SSR).
- MINIMUM: F10 / settings.ini, no build.
- EXPERIMENT: one launch per live row at night, A/B; rows tracer/builds/resolve + graphics queue. 30-frame sheet.
- Picture risk: quality drop is the point — user judges.

### 4.7 SER / HitObject (rank 7, not near-term)
- OPPORTUNITY: tracer 0.43 ms night, divergent hit shading. EXA: SER retail 2026-02-26, SM 6.9, Agility 1.619; HitObject separates traversal from shading, dx::MaybeReorderThread; synthetic ~40% (4090), ~90% (Arc B); AW2 ~1/3 with OMM+SER.
- RECOVERABLE: GUESS 0-0.2 night — **the title ALREADY ray-bins / shader-bins** (6d7fe774 = RaytraceVBuffer_RayBinning_ShaderBinning; GenerateRayBinOffsets/SortRayTiles aux), so coherence is largely handled before tracing. I_Lim: Larp dxc = Windows SDK 1.8 cs_6_6; SER needs SM 6.9 + HitObject rewrite of every tracer. U_Lim: whether MaybeReorderThread is legal in compute-shader inline RayQuery (blog confirms HitObject from RayQuery data, not compute-stage reordering).
- MINIMUM: SM 6.9 compiler + HitObject tracer rewrite (large). Not proposed now.
- Picture risk: reordering is SILENT if hit results identical; divergence bugs possible.

### 4.8 Cluster/mega geometry (rank 8, not near-term)
- EXA: DXR Clustered Geometry + Partitioned TLAS = PREVIEW (Agility 1.722-preview, 2026-10-28; DXR spec Part 2 v0.42 12/1/2026; NVIDIA RTX Mega Geometry standardized). Build 788→3.11 ms in a Radeon test (videocardz, untrusted). Blackwell hardware supports it.
- RECOVERABLE: U_Lim; would replace per-BLAS build/refit with CLAS+PTLAS incremental updates. I_Lim: preview API, not retail; huge rewrite of rt.rs + every tracer's structure binding. Not near-term.

### 4.9 Small ceilings (rank 9, not worth it now)
- Instance culling: instance pass 0.028 ms; title culls before writing instances; INSTANCES :4319 does address translation only (mask 0 for missing, flags 0xC0 TAPU dropped). Host cull would change hit set (picture risk) for ≤0.03 ms. I_Lim.
- Position-pool elimination: TRIANGLES copy 0.043-0.048 ms; alternative = bindless vertex read at hit in every replacement shader (console reads positions from the triangle node; host RayQuery gives barycentrics only). Ceiling 0.05 ms, large shader change. I_Lim.
- Barrier narrowing: UAV barrier per build batch + instance array (record_jobs :3452-3464, :3410); inside builds zone. GUESS ≤0.05. Translator NARROW_BARRIERS exists for title programs, not Larp's own. I_Lim.
- Counts buffer: DONE (VRAM). Remaining CPU BAR reads µs. No action.

### 4.10 Ray-query shader translation cost (brief item b — ranked 5b, full treatment)

**Which RT programs are translated vs native (MEASURED split, m1135-ma / n0610-1base):**
| population | m1135-ma | n0610-1base | form | ray-query translation cost? |
|---|---|---|---|---|
| replaced tracers (64-list: 6d7fe774, caf96a32, a1b20bc4, 17829ac7, 559d9f01, …) | 0.120 | 0.141 | hand-written HLSL (shaders/replace), inline RayQuery direct | **NO** — bypass the translator; already use RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES (rayquery.rs:39) |
| TABLE-7 translated walks (36f04a4e, f22a76fc, 3592426e, f607780a, b58eb3ca, 32ed072b, 0873f80d) | 0.106 | 0.111 | console code translated; walk E..X substituted by host RayQuery (sites.rs TABLE → rayquery.rs) | **YES** — per-query lowering overhead + translated hit shading |
| other translated RT aux (sr_tracing GenerateRayBinOffsets 9d1d228b, RayPrePass_Opaque_SSR 7168dd78, RayBudgeting_Cull/Fill 03e3e267/09a73f5b, GenerateRayBins dd411d22, DeferredFallbacks b7953a05, RayPrePass_Water 11276d0c, SortRayTiles a1bf269d; ~20 kinds) | 0.203 | 0.209 | translated compute, no ray query (prepare bins/budgets/prepass) | general translation tax only (f16/SGPR/loads), not ray-query-specific |
| resolve family (CS_RaytracingResolve, ~290-305 kinds) | 0.719 | 0.774 | translated title programs (resolve RT/SSR results per material) | general translation tax only |
| **translated RT total** | **1.028** | **1.094** | | vs native tracers 0.12-0.14 |

So the bulk of RT card time (~1.03-1.09 of ~2.0 ms) is in **translated** title programs, not the hand-written tracers. The ray-query-SPECIFIC translation overhead lives in the TABLE-7 walks (0.106-0.111 ms); the resolve + aux (0.92-0.98 ms) pay the general translation tax.

**The per-query lowering overhead (CODE, rayquery.rs):** each substituted walk site emits, beyond the RayQuery intrinsics themselves:
- `site_ray` :167-202 — reads 8 console VGPRs (origin/direction/tmin/tmax), `i32_of`/`as_float` bit-casts each (~16 ops), tracks the structure-view scalar load, binds the host root word.
- `emit_ray_valid` :571-600 — NaN/order guards: when clamp_tmin, ORD(tmin,tmin)+OGT(tmin,0)+select+OLE(clamped,tmax)+AND (5 ops); then ORD(v,v)+AND for each of origin[3]+direction[3] (12 ops) ⇒ **~13-17 float cmp/select/and ops per query**.
- `ray_query` :127-164 / `ray_trace` :231-255 — allocateRayQuery (dx.op 178), CondBr valid→trace, emit_trace_ray_inline, the `Proceed` spin loop (dx.op 180, :144-145 / :272), StateScalar committed status (184) + cmp EQ, optional CommittedRayT (200), **phi joins** for hit/t across the lane-guard join (:154-161), `end_guarded`.
- `ray_proceed` :266-278 + candidate/commit/committed getters — per-candidate CondBr traced + Proceed + phi + (diagnostics) body_count.
A native hand-written tracer (the 64 replacements' form) writes TraceRayInline + Proceed directly: no console-register bit-cast marshalling, no synthetic guard/phi joins, no per-query NaN-validity scaffolding (the title's rays are valid by construction or checked once cheaply). That difference is the ray-query translation cost.

- **OPPORTUNITY (card ms, source row):** TABLE-7 translated walks 0.106-0.111 ms (m1135-ma / n0610-1base, compute 36f04a4e/f22a76fc/3592426e/f607780a/b58eb3ca/32ed072b/0873f80d). The ray-query-specific overhead is a fraction of that; the whole translated RT population (resolve 0.72-0.82 + aux 0.20 + TABLE 0.11 ≈ 1.03-1.09 ms) is the algorithm-level replacement target.
- **RECOVERABLE (labelled):** ray-query-specific GUESS **≤0.05 ms** on the TABLE-7. U_Lim exact share: **no card A/B of Larp's own translated code exists** (XLATE-COST §6.4, the calibration launch is owed). The card is latency/occupancy-bound (SM issue 18%, SMs active 57%, warps in flight 12%, DRAM 2% — issue #2975 Nsight 5080), so instruction removal does NOT convert linearly to ms: XLATE_FAST removed 23-27% host ALU for only ~-7% dispatch time (COMPUTE-DECOMP-1). Hence the lever is **native algorithm-level replacement** of the translated walk/resolve programs (user decision 16:31: "concentrate on algorithm-level native replacement … not instruction translation"), not micro-tuning the lowering. Whole-population native replacement GUESS 0.3-0.8 ms (NATIVE-RANK-1 rank-1 pattern: -1.5..-2.0 for the hottest single program; RT population is smaller/long-tail).
- **MINIMUM (switch / file:line):** (a) native hand-written HLSL replacement of a TABLE-7 walk via `LARP_SHADER_REPLACE=<folder>` (shader_replace.rs:1119 by-hash loader, "shader replaced"), keeping the host RayQuery + the title's hit shading bit-exact; equivalence harness emit/equiv_tests.rs. (b) For the general tax on resolve/aux: existing translator switches LARP_SGPR_UNIFORM / LARP_F16_NATIVE / LARP_XLATE_LOADS=dom (sibling LARP-RQ-CARD-1's general territory; RT-specific datum: SGPR-UNIFORM offline 6d7fe774 128→131 regs, 16→15 warps — a small loss on the replacement's compiled form). Lowering sites: rayquery.rs:127-278, emit_ray_valid :571, site_ray :167; sites.rs TABLE.
- **EXPERIMENT (one launch A/B at waterfront night, which row answers):** LARP_CARD_TIMES=1, c9f4408 baseline; arm A = translated (default), arm B = native replacement of one TABLE-7 walk (e.g. 36f04a4e GatherAlphaVBuffer_WithFar, the largest at 0.035) dropped into the replace folder. Rows that answer: `compute 36f04a4e…` (and the other TABLE-7 hashes) ms/frame A vs B, graphics-queue ms; log "shader replaced" for the hash; emit/equiv_tests.rs bit-compare vs the translation (must-fail: a planted wrong hit). For the general-tax arm: LARP_SGPR_UNIFORM=1 / F16_NATIVE=1 A/B, rows = the resolve family + RT aux hashes. 30-frame sheet + blink before any verdict.
- **Picture risk:** hit-set equivalence (HOST-RT-1 R1-R3): same opaque hit t/instance/primitive within tolerance, non-opaque candidates run the title's any-hit code, flags/mask/transforms honoured. The walk substitution already reproduces the console cap (candidate count ≤ node visits, OMM-1 B.3 D3 — a SILENT deviation that exists today). A native replacement must keep the title's hit shading exact (the 915ed81e lesson: a replacement ran 0.93x, not faster — measure). SILENT (shader-internal); the observable part is the program's memory writes.
- **Verdict:** the ray-query translation cost is REAL but SMALL on the hot tracers (they are already native, 0.12-0.14 ms). It is concentrated in the TABLE-7 translated walks (0.11 ms, ray-query-specific overhead GUESS ≤0.05) and, as general translation tax, in the resolve+aux population (0.92-0.98 ms). The recoverable lever per user 16:31 is native algorithm-level replacement of that translated population, measured by the A/B above; exact ms U_Lim until the calibration launch (no card A/B of Larp translated code exists yet).

## 5. Console RT representation vs native host (objective c)

KIT (own words, [kit-ref:29902493] / [kit-ref:f12e1abd] / rt-xdxr.md / GR09):
- Console BVH = BVH4 (RDNA2) node format: triangle / FP16-box / FP32-box / instance nodes; 120-140 bytes/triangle (higher than PC vendors). Runtime builder = LBVH + treelet reconstruction; offline = Embree (BLAS only, updatable + static, higher quality, triangle-splitting, better quads). **Expected title pattern: most BLAS built offline and streamed ("rehydrated"), per-frame runtime = TLAS builds + BLAS updates only.** Batched builds 10-25x faster than sequential; async-compute overlap recommended. TAPU (pull BLAS hierarchy into TLAS for big-bound instances) / rebraiding (auto instance splitting); k-DOP for tight instance AABBs; FP16 boxes via MINIMIZE_MEMORY; quads (runtime pairs only 1st-2nd adjacent tri). Traversal = **shader code** (XDXR standalone traverse), the title's programs walk nodes themselves and count node visits (the cap).

What that representation FORCES on Larp (CODE rt.rs/bvh.rs):
1. **Rehydrate = full host rebuild** from geometry descs (rt.rs header :24-26), where the console merely unpacks streamed BVH bytes. Cost in builds layer; dedup/cache opportunity (4.2).
2. **Positions pool + TRIANGLES copy pass** (0.043-0.048 ms): console hit shading reads triangle positions from the BVH triangle node; host RayQuery returns barycentrics only, so each BLAS gets a decoded-position copy in a 512 MB pool, read by replacement shaders via root UAVs (SLOT_POOL/SLOT_INSTANCES).
3. **Instance pass per TLAS** (0.028 ms): title BLAS addresses → host GPU addresses (binary search table), mask 0 for missing; console TAPU flags 0xC0 dropped (INSTANCES :4319).
4. **Decode passes** for console packed index format 53 / quantized position format 16 (record_jobs :3265-3330) before each build.
5. **Cap reproduction**: console counts node visits >= host candidate count; Larp reproduces the cap flag but the count differs near the cap (OMM-1 B.3 D3) — already a SILENT deviation.
6. **Title's build flags pass through** (host_inputs :2874): FAST_TRACE/FAST_BUILD/ALLOW_UPDATE/ALLOW_COMPACTION are the title's RDNA2-tuned choices, not Blackwell-optimal.

What could be replaced by a native host equivalent with the SAME visible result (structure bytes are Larp's own buffers, title CPU never reads them — rt.rs header :29-42; hit-set equivalence is the requirement, HOST-RT-1 R1-R3 / S3):
- Host BVH build + host RayQuery: ALREADY done (the whole rt.rs design).
- OMM: BUILT (4.3), Blackwell DXR 1.2 tier 1.2.
- Forced compaction + refit-forever on dynamic BLAS: NOT built (4.2), Indiana Jones pattern (EXA).
- Content-keyed build/rehydrate skip: NOT built (4.2).
- Blackwell-optimal build flags (FAST_TRACE on traced BLAS, FAST_BUILD on refit BLAS): NOT built (4.2), free since structure bytes are ours.
- SER/HitObject: needs SM 6.9 (4.7, I_Lim). Cluster/PTLAS: preview (4.8, I_Lim).
- TAPU/rebraid: host driver does its own instance partitioning; console TAPU flags dropped — no host equivalent needed (the host TLAS build is already native).

## 6. Limits / blocked parts (kept in scope, labelled)

- U_Lim: exact per-program RT split on c9f4408 itself (no CARD_TIMES run on that exe; nearest builds used, RT path common).
- U_Lim: per-frame build/update/rehydrate/copy/compaction counts (debug-only counters, never observed in any release log) — the dedup/refit frequency is unknown until a count-only build.
- U_Lim: OMM attach count + clean (no-DRED) A/B; b1925 ON +5 ms is confounded by DRED.
- U_Lim: SER legality in compute-shader inline RayQuery (blog confirms HitObject-from-RayQuery, not compute-stage MaybeReorderThread).
- U_Lim: fraction of frames with unchanged TLAS instances / identical rehydrates.
- I_Lim: SER (SM 6.9 compiler + rewrite), cluster geometry (preview API), OMM updatable-BLAS bake + plain-top cost, position-pool elimination (shader rewrite). All cost/risk, NOT hardware impossibility.
- No H_Lim claim made. Native wave64 on this card is H_Lim (32-lane hardware, NATIVE-RANK-1 E1) but is not an RT lever proposed here.
- Blocked by brief (read-only): no build, no game launch, no code edit — every MINIMUM that needs a build is named as owed, not done.

## 7. Hand-back

Note written (this file). Whole objective covered: (a) sec 3 RT ms accounting (+ translated-vs-native split), (b) sec 4 ranked opportunities each with OPPORTUNITY/RECOVERABLE/MINIMUM/EXPERIMENT/picture risk — **including rank 5b "ray-query shader translation cost" (full §4.10), the item the supervisor restarted for**, (c) sec 5 console representation vs native host. Blocked parts labelled sec 6. User decision 16:31 applied (rank 4 amortize downgraded to quality-change; rank 5/5b framed as native algorithm-level replacement). No push, no posting, no cargo, no game, no edits outside this note.

Restart delta (what was missing, now delivered): ray-query shader translation cost is ranked row 5b with card ms (TABLE-7 walks 0.106-0.111 ms; translated RT population ≈1.03-1.09 ms vs native tracers 0.12-0.14), RECOVERABLE (ray-query-specific GUESS ≤0.05 ms, U_Lim exact — no card A/B exists; lever = native algorithm replacement per user 16:31), MINIMUM (rayquery.rs:127-278 / emit_ray_valid :571 ~13-17 validity ops/query + site_ray marshalling; sites.rs TABLE; LARP_SHADER_REPLACE loader shader_replace.rs:1119), EXPERIMENT (one-launch A/B native-vs-translated walk, rows compute 36f04a4e et al., equiv harness), picture risk (hit-set equivalence R1-R3, cap deviation D3).