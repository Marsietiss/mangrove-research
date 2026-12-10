# MAX-SKYSCOPE-1: the sky fix held to the cloud sort (VICTORY_LDS_ONLY), and what each switch really changes

Written 2026-11-30 ~01:20 by the MAX sky-scope agent. No game run, not pushed. **F** = fact (shown), **G** = guess.
Kit: GDKX 10.0.26100.9661, text unpack `[kit-dir:52e6d8ab]` (paths below are under `[kit-dir]`). Own words only; no kit binary run.

## 0. Short answer
- **F: `VICTORY_LDS_LOOP_ATOMICS=1` alone already changes exactly ONE program: `a1bf269d5b19f025` (scattering_transmittance_system `CS_SortRayTiles`, the cloud/volume ray-tile sort).** All other 19,102 programs of the book come out byte-identical. So in the ldsA run (20261130-005517) no shadow, cascade or face program was translated differently. The staircase, haze and face steps the user saw there do **not** come from the loop switch touching shadow programs. Scoping can not change ldsA.
- **F: `VICTORY_LDS_BOUNDS=1` alone changes 470 programs at runtime, 190 of them used in the ldsB run.** The CLI census on the book showed 497; the other 27 differed only because of the CLI pitfall (section 1): the 25 exempt face programs, plus the 2 water transmission programs that take the paired form. Among the 190 are 22 shadow programs: RT sun shadows, screen shadow masks and their denoise, cascade classification, shadow-reveal tiles, the cascade-shadow mesh programs, density shadow maps. Also auto exposure (avgLuminanceCompute x7), TAA resolves, bloom, lens flares, sky ambient. That fits "washed out" and the tree glow in B. Scoping removes all of them.
- **F: the cascade raster programs, `f133e35efed2a48a` (CS_ShadowRenderTiledCascadesAlphaCBPPPC) included, are changed by neither switch.** They are not in either switch's scope.
- **Built: `VICTORY_LDS_ONLY`.** While either switch is on, it applies only to the listed programs. The default is `a1bf269d5b19f025`; `all` gives today's behaviour. The face exemption still holds. The list is in the shader cache key.
- **G, what the staircase in ldsA most likely is:** (a) the cache-0.3.0 state, i.e. a pipeline library reloaded from earlier play runs. The cold run used a brand-new cache dir, ldsA/ldsB used cache-0.3.0, and the release runs on cache-0.3.0 with NO switches had the staircase too (MAX-STAIRCASE-1; WORKBOARD 11-27 17:42 "library saved by a previous play run -> staircase on reload"). Or (b) the now-correct sort output feeding the volume passes downstream (haze). Section 6 says how one run splits them.

## 1. Method (offline, no GPU, no game)
- **Exe:** `play-coolfox\mangrove-max-batch2.exe` (sha 32c3f6f3, = exp/max-batch2 e92e81464), a byte copy in the scratchpad.
- **Command:** `translate --list` over `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\cache-0.3.0\pipelines\known-shaders.bin` (19,103 programs), 3 passes: off / LOOP_ATOMICS=1 / BOUNDS=1.
  - Env: every VICTORY_* of the cold run's env.txt (WAVE_WIDE_ONLY list etc.) plus VICTORY_HOST_MAX_WAVE=32 and VICTORY_HOST_WAVE=32. Below-normal priority, about 80 s per pass.
- **Compare:** the "emitted <module hash>" lines, joined by book offset.
- **Pitfall found (F):** for raw containers in a file, the CLI hashes the bytes from the container's start to the end of the FILE, not the container alone (`apps/victory/src/shader.rs` `Source::Raw`, `translate.rs` `translate`).
  - So for this book the CLI's `#hash` labels are not the run-log hashes.
  - The CLI's per-program switches (`VICTORY_LDS_BOUNDS_EXEMPT`, `VICTORY_WAVE_WIDE_ONLY`, and now `VICTORY_LDS_ONLY`) also miss there. This is why the census shows the 25 face programs as changed: at runtime they are exempt.
  - I mapped offsets to true hashes with my own BLAKE3 (pure Python, checked against the official test vectors) over the container's declared size.
  - Not fixed: CLI only, no game effect. A census of a book with this CLI must use extracted single-container files.
- **Names:** from the old scratchpad map `names.txt` (26,503 hashes).
- **"Used in the run":** the hash appears in a `shader translated` line of the ldsB victory.log. That line is printed for cache hits too, so it means "set up in this session".
- **Full lists:** `work\MAX-SKYSCOPE-1-lists.txt` (hash, used-in-ldsB-run, name). Its bounds list has 472 entries; 5dc3b259 and 6f225b64 are not changed at runtime.

## 2. Which programs each switch changes
| Switch (alone) | Keyed (in scope) | Emitted differently | Used in its run | Notes |
|---|---|---|---|---|
| LOOP_ATOMICS=1 | 360 | **1**: a1bf269d5b19f025 CS_SortRayTiles | 1 | Same as SKY-LDS-1's census on the older book. The ldsA run had misses=198 = the in-scope programs re-keyed and translated again. Their DXIL is unchanged, so the pipeline library hit. |
| BOUNDS=1 | 502 (CLI) / 472 (runtime) | 497 in the CLI census, **470 at runtime**. The other 27 are the 25 face programs (exempt) and water_shading CS_TransmissionVolumetrics_Tiled 5dc3b259 / _LocalLights 6f225b64 (VICTORY_WAVE_PAIRS_ONLY default: paired form, no bounds). Re-checked with correct hashes, section 5. | 190 | The other 5 keyed programs are the shadowmask CS_TraceShadowRays_{Full,Half,Quarter,Eighth,FullAdaptive}. They do not emit in either pass ("a descriptor read only as data"). |

- **Cloud sort program(s):** only `a1bf269d5b19f025` (`scattering_transmittance_system:CS_SortRayTiles`, 2,480-byte container, 256 threads, wave64, 2,560 B LDS).
  - It is the only CS_SortRayTiles in the name map. The lane test of SKY-LDS-1 is its loop.
  - It is first bound in every run (cold frame 11251, ldsA 13177, ldsB 18897).
  - Its neighbours in the same system (CS_ClassifyRayTiles 690e2883, CS_ResetRayTileArgs 6a00f3f2) are not changed by the loop switch.
- **Bounds-changed shadow / cascade programs used in the ldsB run (22 of the 190):**
  - RT sun shadows: rtdirectionalshadows `a1b20bc47e3c9597`, `e8c962358d862e3f`, `afeea48bbb9913ad`, `17829ac71aab4e8d`.
  - Ray-traced shadows: sr_tracing CS_RaytraceShadows_Mixed `0873f80dd84a3c5c`; deferred_tiled CS_LaserLightShadowRaytracing `32ed072b9f845048`; indirect_light_probes CS_IrradianceCache_ShadowTrace_WithFar `f607780aa8e502d0`.
  - Shadow masks: shadowmask CS_TraceShadowRays_Checkerboard `559d9f0184e15fe3`, CS_GenerateShadowMasks_Checkerboard_NoHair `5cf00dc39042edaf`, _HairOnly `0a5ecfee6b79e13b`, CS_DenoiseShadowMaskLDSPacked `0ea6fac38d096770`.
  - Cascade classification: cascadeshadows_classify CS_CalcRasterClassificationListCounts `eae3498e6553afa8`, CS_WriteRasterClassificationResults `b8f3f7979d6bbc50`, CS_ShadowUnifiedClearRaster `0c028454b58543f0`.
  - Shadow-reveal tiles: tiled_lighting CS_ShadowRevealTiles `f11c3ddeaeb7d602`, ..Initial `5741294cf872ffb9`.
  - Cascade-shadow mesh draws: MSTS_VS_CascadeShadows_draw_PNTriTexture `1a00e7214715d63f`, `b158a04bf23afd41`, `d6c72a00e3608824`.
  - Paraboloid shadow culling: meshlet_culling `87bf9e3f2bf2f052`.
  - Density shadow maps: scattering_transmittance_system CS_DensityShadowMapMips `5b2ce592c3a5dd09`, ..Checkerboard `ef05293f6107fc99`.
  - In the book but not used in that run: 25 more rtdirectionalshadows, 15 more shadowmask, and others.
- **Picture-wide programs bounds-changed in the run:**
  - avgLuminanceCompute x7 (exposure histogram / min-max): fits "washed out";
  - TAA_Utilities x5, TAA2 x2, TAA2U x1;
  - Bloom x3, lens_flares x8;
  - ambient_map sky x3 and sky_system/sky_scattering: fits leaves glowing against the sky in B (WORKBOARD 01:01: "now trees glow and clouds f***ed" with BOUNDS only).
- **NOT changed by either switch:**
  - f133e35efed2a48a and all 20 cascadeshadows_rendering CS_ShadowRenderTiled* programs (the cascade raster/alpha passes);
  - CS_DownsampleAlphaShadowMap (4b57ec4a) and ..NoWaves (a3caa083) are bounds-changed but not used in the ldsB run.
- **"Changed" means changed DXIL, not changed pixels (F).** With bounds, every LDS access gets an "inside?" select. So every non-exempt LDS program differs, even one that never leaves its memory. Pixels change only where a program's address really lands past its header size (section 3).
  - A static scan of the 497 programs' `ds_*` immediate offsets found none at or past the header size. Every out-of-header access is a computed address, and only a run (or a GPU counter) can show which programs do it.

## 3. Why the fix changes shadow programs' results (kit + lane tests)
**Loop atomics (A).**
- It changes no shadow program (section 2), so it cannot change one's results.
- The 32-lane question it answers is the sort's alone: a group barrier inside a loop whose exit is per lane. The two host waves of one console wave run different round counts, so the barriers do not pair.
- On the card, 32 of 64 lanes read wrong bins with the switch off (sky_lds_tests 1, SKY-LDS-1).
- Our lane tests T1 (ds_add_rtn slots + lane-0 header), T3 (claim loop with lanes leaving on different passes) and T2/T4 (spill, mask as data) cover the other LDS idioms. Their translation is right on 32 lanes without the switch: T1/T3 exact as sets, T2 an unrelated spill gap, T4 refused rather than wrong (MAX-WAVE64-1).
  - None of the shadow programs is touched by A, so nothing in them is "exposed".
- If ldsA still shows the staircase, its cause is outside the translation: the cache state (section 0) or the sort's output (below).

**Bounds (B): the limit we use is not the console's limit for every program.**
- **F (our code):** the bounds use the program header's LDS size (`native.rs` `lds_bytes()` = COMPUTE_PGM_RSRC2 LDS_SIZE x 512 B; mesh: `lds_bytes`) as the end of the program's memory. Past it, reads give 0 and writes are dropped.
- **F (kit): a Series compute program's LDS allocation is not fixed by its header.**
  - (1) `ID3D12GraphicsCommandList6::SetComputeShaderLaunchParametersX` overrides, per dispatch, the LDS size each thread group gets (field LDSSize, 9 bits, unit 128 dwords, up to 64 KB). The thread-group size and WGP/CU mode can be overridden the same way. This works for indirect dispatches too, through the `..._COMPUTE_SHADER_LAUNCH_PARAMETERSX` indirect argument.
    - Docs `[kit-docs-root]/[kit-ref:0c2e264b]`, `[kit-ref:78107635]` (flag LDS_SIZE), `[kit-ref:2ad90582]`.
    - Header `[kit-ref:f5d79124]` (D3D12XBOX_COMPUTE_SHADER_LAUNCH_PARAMETERS, about line 12984).
  - (2) `ID3D12PipelineState::SetOptionX` with `..._SET_LDS_SIZE_IN_DWORDS_PER_THREADGROUP` rewrites LDS_SIZE of a compute PSO in place. The docs say the console ray-tracing library (XDXR) uses this to set the LDS size (and VGPRs, scratch).
    - `[kit-ref:66325c13]`, `[kit-ref:e430791a]`, d3d12_xs.h about line 18283.
  - (3) The ray-tracing talk says the traversal keeps a per-wave stack in LDS (2 KB per wave32). The standalone ray-query header can be used from compute and pixel programs that allocate LDS.
    - `[kit-docs-root]/[kit-ref:20b58595]`, `[kit-ref:10c16c6f]`.
- **F (our code): we honour neither override.**
  - `crates\victory-gpu\src\pipeline.rs` `set_option` accepts SetOptionX and leaves it out. It logs only the first call; in these runs that was kind 0, so a later LDS-size call would not show.
  - No launch-parameter handling exists in the list/indirect code (grep).
  - So the host group gets the header size plus ours.
- **F (tester):** the 25 face programs are proven cases of programs that use LDS past their header on the console and work there. Held to the header they gave zeros ([trustno1 #938](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/938)).
  - That is exactly what a per-dispatch LDS override looks like: compute_graph_ops are generic matrix/reduction ops, the "can't build every permutation" use the kit describes.
- **G:** the ray-traced shadow family (rtdirectionalshadows, sr_tracing RaytraceShadows, shadowmask TraceShadowRays/Raytraced, irradiance ShadowTrace) are the programs that call the traversal. Their headers say 2,048 B (static offsets up to 1,024), where XDXR may have set more by SetOptionX.
  - With bounds, their traversal stack past 2 KB reads 0: lost or wrong shadow rays, so blocky shadow tiles that stay all session. Same with exposure/TAA programs if their dispatches override LDS.
  - Not proven per program: that needs the title's real LDS size, or a GPU counter of out-of-header accesses per program.
- **So for the shadow programs the old (no-bounds) behaviour is the better one, but not proven right either.**
  - Without bounds, an access past the header lands in host LDS beyond the title's part: our exchange dwords / wave counter in the wave64-on-32 forms, or past the array.
  - That is the sort's case: its groups 2+ write past 640 dwords onto our exchange dwords, by design (it relies on the console dropping them).
  - The bounds are the right rule only where the header size IS the allocation. The switch cannot know that per dispatch.
  - So the bounds fix is not "exposing a different lane bug". It applies a console rule with the wrong limit to programs whose real limit is set elsewhere. The lane tests T1-T4 do not touch this: they are all in-bounds.
- **Fix direction (not built):** carry the LDS size the title sets (launch params, SetOptionX type 2) to the dispatch, and size the host group's LDS from it. Until then, bounds only where the header is known to be the allocation (the sort), which is what the default list does.

**The sort's own output (G, for the haze).**
- a1bf269d's classified tile lists feed the volume/cloud raymarch passes (ReconstructRaymarchClassified*, DensityShadowMap*, Gather_Classified dispatches).
- With the sort right, every tile of the sorted class gets its rays. Before, about 9% of tiles went missing (foxhound: 971 of 1,068).
- If one downstream pass is itself wrong, more tiles make it more visible: haze, or volumetric shadow steps at 8x4-tile size. "Washed out" in the indoor prison scene of ldsA fits volumetric in-scatter better than a shadow program.
- Not shown; the run in section 4 splits it from the cache cause.

## 4. Built: commit, switch, tests
- **Branch** `exp/max-skyscope` in `work\build-max-skyscope`, from exp/max-batch2 e92e81464. Own target dir `build-max-skyscope\target`. Commit: see section 5.
- **Switch `VICTORY_LDS_ONLY`** (read once at launch; only matters while VICTORY_LDS_LOOP_ATOMICS=1 or VICTORY_LDS_BOUNDS=1):
  - unset: `a1bf269d5b19f025` only (`lower.rs` `LDS_ONLY_DEFAULT`);
  - `all` or `*`: every program in scope, = batch2 behaviour;
  - `<hash>[,<hash>..]`: hashes or prefixes, case and spaces ignored;
  - `0` / `none` / empty: no program.
- **Where it applies:**
  - `lower.rs`: `lds_bounds()` = asked && listed && not face-exempt (the face exemption is unchanged and still wins for a listed face program); `loop_atomics()` = on && listed, used for the fences and for the scope.
  - `lds_switch_scope` uses both, so a program off the list is not keyed on the switches and keeps its switch-off cache key and translation.
  - `emit::lds_switch_key` adds `only=<parsed list>` (the default spelled out), so changing the list or the default rekeys the listed programs.
  - `shader_cache.rs` logs once, under victory_gpu::pipeline: `SKY-LDS switches apply to these programs only ... only=a1bf269d5b19f025`.
- **Translation without a program name** (replay tool) is on no list, so the switches do nothing there. The game path (`shader_cache::translate_one`) and the CLI set the name.
- **Tests** (`crates\victory-shader\src\emit\sky_lds_tests.rs`, results in section 5):
  - `the_lds_only_list_parses_to_hashes_all_or_none`: default, all/*, lists, prefixes, none, empty name, key strings.
  - `a_program_not_on_the_list_is_emitted_as_with_the_switches_off`:
    - for the loop program and the past-the-end program, under each of (bounds), (loop), (both):
      - a program off the list (the cascade pass's hash), a nameless one and an empty list give DXIL byte-identical to switch-off, with 0 fences, and are not keyed;
      - the listed sort gives the same DXIL and fences as `all`;
    - loop-only: 2 fences for the sort, 0 for the other;
    - a face hash put on the list is still left alone by the bounds.
  - The 3 SKY-LDS-1 tests now run under `all` (unchanged meaning).

## 5. Results
- **Commit `cbfd524c5`** on exp/max-skyscope (author Marsietiss noreply; neutral text). 4 files: lower.rs, mod.rs, sky_lds_tests.rs, shader_cache.rs. Not pushed.
- **Tests** (own target dir, BUILD-HOLD held around each cargo, below-normal priority, no game running, one cargo at a time):
  - `cargo test --locked -p victory-shader --lib -- sky_lds_tests --test-threads 1`: **5 passed** (the 3 old + 2 new), twice. These run on the RTX 5080 and validate with dxil.dll.
  - `cargo test --locked -p victory-gpu --lib -- shader_cache --test-threads 1`: 2 passed.
  - Full suites not run.
- **Release build** for the offline check: `cargo build --locked --release -p victory` (no diagnostics feature), `build-max-skyscope	arget
eleaseictory.exe`. Not staged, no launcher made: the batch-3 build agent owns those.
- **Offline end-to-end check with the new exe.** The 497 bounds-changed containers were extracted as single files, so the CLI hashes are right. Programs differing from switch-off:

| Setting | Keyed | Differ from off |
|---|---|---|
| BOUNDS=1 (default list) | 1 | **1: a1bf269d** |
| LOOP_ATOMICS=1 (default) | 1 | **1: a1bf269d** |
| both (default) | 1 | **1: a1bf269d** |
| BOUNDS=1, ONLY=all | 472 | 470 (faces exempt; 5dc3b259/6f225b64 paired) |
| BOUNDS=1, ONLY=f133e35e,a1b20bc4 | 1 | 1: a1b20bc47e3c9597 (f133e35e has no LDS in scope) |


## 6. What judges it in a run
- **Expected effect of the default list:**
  - `VICTORY_LDS_LOOP_ATOMICS=1`: identical to ldsA (it already changed only a1bf269d).
  - `VICTORY_LDS_BOUNDS=1`: only a1bf269d gets bounds. The 469 others go back to switch-off, so the B tree glow / exposure / shadow-program changes must go.
  - Batch-3 plan (WORKBOARD 01:01): LOOP_ATOMICS only. Bounds alone do not fix the clouds (user, ldsB).
- **Log:**
  - `SKY-LDS switches apply to these programs only ... only=a1bf269d5b19f025` once.
  - On a warm cache whose translations were made by this exe with the switch off, turning LOOP_ATOMICS on should add exactly 1 shader-cache miss ("shaders from the cache and translated so far ... misses="), not ~198.
- **The split the user needs ("still cascading"):** same exe, same scene, two short launches on the SAME fresh empty cache dir:
  - (1) no LDS lines, (2) LOOP_ATOMICS=1 (default list).
  - Staircase only at scene starts in both: the loop fix is clean, and the persistent staircase of ldsA/ldsB was the cache-0.3.0 state.
  - Staircase stays in (2) only: it comes from the sort's own output (the volume passes, section 3), not from shadow programs. Next step then: look at the scattering_transmittance passes after the sort, not at the switches.
  - Clouds: no grey/blue 8x4 rectangles in (2).
- **Frames:** sky at -2058,-5257.83 clock 12 (SKY-LDS-1), then one outdoor face shot after pipelines are made ("pipelines being made" 0). End the run as soon as both are judged (STOP-RUN).
