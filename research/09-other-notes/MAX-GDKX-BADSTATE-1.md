# MAX-GDKX-BADSTATE-1: the console pipeline contract vs GOOD (made) / BAD (loaded)

Written 2026-11-30 ~02:05 PC clock by the MAX kit-badstate agent. Read-only: no code edits, no cargo, no game.
**F** = shown (kit text, code or log line), **G** = inferred.
- **Kit:** GDKX 10.0.26100.9661 (2026.10), text unpack `[kit-dir:52e6d8ab]`.
  - `H` = `[kit-dir]`.
  - `Dx` = `[kit-docs-root]/[kit-dir:a2a7d8de]\`.
  - Everything below is in my own words.
- **Code:** worktree `work\build-max-batch3` (80ec5c981).
- **Runs:** `bvh-runs\20261130-013814-max-batch3-fresh-series-s-play` (L1, cold, GOOD) and `20261130-014813-...` (L2, warm, BAD).
- **Not repeated here:** the library-key audit and the made-vs-loaded log diff are in MAX-LIBRARY-1.md.

## 0. Short answer
- **F: The kit's pipeline contract is "fixed at creation".** A console pipeline object carries only these beyond its creation desc:
  - (a) a 32-byte hardware packet inside the object, which the title's inline code reads directly;
  - (b) four compute-only "mutate in place" options set by SetOptionX;
  - (c) PatchShadersX;
  - (d) getters.
- Launch parameters (LDS size, group size, WGP mode) are command-list state for each dispatch. They are not pipeline state.
- Serialization is an offline content step. A runtime PSO cannot be serialized again, so runtime options never reach a serialized blob.
- **F: In both L1 and L2, the title uses none of the post-creation surface.** It makes no call to SetOptionX, GetInformationX, PatchShadersX, GetCachedBlob or Get*Desc, and none to SetComputeShaderLaunchParametersX.
  - Each of these would log a line (an "accepted" INFO line or a "method not implemented" WARN). Neither run has one.
  - The deserialize burst is the same in both runs: 25,450 graphics + 2,689 compute calls, all failed, out=null.
  - The title's own storage did not change between L1 and L2 in any way that matters for pipelines: no title pipeline cache exists, and settings.xml is unchanged since 11-29 21:45.
  - **So the title saw the same pipeline contract on both launches. GOOD vs BAD is not the title taking another path on a second launch.**
- **F: To the title, a pipeline LOADED from host-pipelines.bin is byte-identical to a MADE one.**
  - The title object is built by `hand_out` at Create time in both cases. Its packet is zeros, and no option exists to lose.
  - Only the host D3D12 PSO differs: a driver blob compiled in L1, versus one compiled in this launch.
- **Most likely violation (G, strong):** a host-side state that is baked into a stored driver PSO but depends on the launch. This breaks the console rule that a pipeline is fully defined by its desc.
  - The project already proved one such state: static-sampler numbering (#1459, `pipeline\samplers.rs:4-31`).
  - The user's BAD picture is what wrong samplers give: wrong wrap/filter/LOD on tiling detail textures gives smeared low-res clouds and stretched, scaled wave normals and reflections; lost comparison samplers give odd faces and darker people.
  - MAX-LIBRARY-1 reached the same suspect from the code side.
- **Cheapest decisive test:** one warm launch on a COPY of `cache-batch3-fresh` with ONLY `pipelines\host-pipelines.bin` (+ `.samplers`) removed (section 4).
  - GOOD: the loaded driver blobs are the cause.
  - BAD: the cause is the translation cache or warm timing, not the library.

## 1. Console pipeline object: what it carries beyond its desc (kit)
| Item | What it is | Kit path | Ours |
|---|---|---|---|
| **Hardware packet** in the object (`m_Packet`, 8 dwords right after the IUnknown header, object +0x10) | The title's inline `SetPipelineState` copies 7 of its dwords straight into the command stream. `IsWave32()` reads Dword[4] bit 0x100000, and the title puts that bit into each dispatch packet as its W32 flag. `GetDescriptorX` and `UsesHardwareGSorHS` read it inline too. | H 18344-18377 (layout, IsWave32), H 19613-19634 (inline SetPipelineState sets `pso_wave32`), H 19492 (dispatch packet W32 bit) | `pipeline.rs:690/708` `packet: [u32;8]` at 0x10, always **zero** (`:1013`). So IsWave32 is false for every PSO and no dispatch carries W32. **F: the same on every launch, so not the GOOD/BAD cause.** Still a contract gap: wave64-on-32 is picked by our translator, not by this bit. |
| **SetOptionX** (type, extraFlags=0, size, data) | Compute only; mutates the PSO in place. The 4 types: ENABLE_USE_OF_PRIVATE_SCRATCH (turns SCRATCH_EN off; the shader then calls SetPrivateScratch; the PSO must not be in use), SET_NUM_VGPRS, SET_LDS_SIZE_IN_DWORDS_PER_THREADGROUP (sets LDS_SIZE), SET_EXCP_EN (TRAP_EN etc.). The header says it exists because ray tracing only knows these values once the call graph is known. XDXR uses it. | Dx `[kit-ref:66325c13]`, Dx `[kit-ref:e430791a]`, H 18276-18285 | See the slot note below. **F: never called in L1/L2** (0 "console option is accepted" lines in either log, and in no run since 11-29 21:41). |
| **GetInformationX** (info type, extraOptions, out blob) | Returns either the scratch size per wave or the shader symbol table. Each symbol entry carries LDSDwordsPerThreadgroup, NumVGPRs, NumSGPRs and scratch. | H 18235-18273, H 18314-18318 | Not implemented; would log a WARN. **F: not called.** |
| **PatchShadersX** (VS/PS/ES/GS/LS/HS/FS/CS pointers) | Swaps shader code in a live PSO. | H 18328-18338 | Missing, would WARN. **F: not called.** |
| **GetCachedBlob / GetGraphicsDesc / GetComputeDesc** | Standard getters. GetCachedBlob is the PC-style runtime cache. | H 18295-18311 | Missing, would WARN. **F: not called.** So the title keeps no runtime PSO cache of its own. |
| **Derived PSOs** | CreateDerivedGraphicsPipelineStateX (depth-stencil, raster, blend, sample mask, PS options, DS options, shader limits, tessellation) and CreateDerivedComputePipelineStateX (shader limits). | H 14037-14078, 22346, 22398 | **F: not called** (PIPELINE-SPEED-GDKX). |
| **PSO flags** at creation | Xbox: DISABLE_RB_PLUS, VS_NGG, DISABLE_AUTO_DPBB, DELETE_UNUSED_PARAMS. | H 13698-13708 | Part of the desc, so equal in L1 and L2. |
| **Launch parameters** (per dispatch, not per PSO) | SetComputeShaderLaunchParametersX: Flags 7 bits, LDSSize 9 bits, thread counts X/Y/Z; flags include WGP mode. There is also an indirect-argument form. | H 12994-13015, H 17230, H 27750 (last CommandList6 entry, a real call, not inline), Dx `[kit-ref:0c2e264b]` | No handler (grep). **F: never called in L1/L2** (it would hit a missing stub and WARN). The indirect form was not checked (a command signature with type COMPUTE_SHADER_LAUNCH_PARAMETERSX). |

- **Slot note (F, kit vs our code).** Count the function table in H:
  - IUnknown 3: 0x00-0x10.
  - Object 4: 0x18-0x30 (H 13336).
  - DeviceChild 1: 0x38 (H 13437).
  - Pageable 0 (H 17852).
  - PipelineState: GetCachedBlob 0x40, GetGraphicsDesc 0x48, GetComputeDesc 0x50, **GetInformationX 0x58**, **SetOptionX 0x60**, PatchShadersX 0x68.
- Our `pipeline.rs:1244` puts `set_option` at **0x58** and leaves 0x60 missing. Under this kit's header, the single call seen in dev.17 at 0x58 (GDKX-MINE-2 F2, "caller +0x5870, once") was **GetInformationX**.
  - Our S_OK answer there writes no blob. The title then reads whatever its out pointer held.
  - The title may be built against an older header, so this is not proven for GTA VI's ABI. Verify with the caller's argument types when it reappears.
  - It is not called tonight, so it is **not** the GOOD/BAD cause. Logged as a latent contract bug.
- **Persistence across serialize/deserialize (F + G):**
  - Serialize*PipelineStateX is offline-only (a PC tool or an instrumented devkit), never at game runtime.
  - A PSO that came from Deserialize cannot be serialized again.
  - Deserialize never compiles, and a newer runtime may refuse an old blob with an error, so a fallback is expected.
  - Paths: Dx `[kit-ref:33ee46ec]`, `..._deserializecomputepipelinestatex.md` and the graphics pair.
  - **G:** so a SetOptionX done at runtime can never be inside the title's shipped blob. A title that needs it must apply it again after every Create or Deserialize. Its absence in our logs means GTA VI does not do this on these paths.

## 2. The title's second launch (kit + our answers + logs)
- **F (kit):** the deserialize source is the offline set shipped in the package. The kit has no retail path for writing a new one at runtime (section 1), so "its own cache present on a second launch" does not exist for Deserialize.
  - The only runtime cache in the surface is GetCachedBlob, and the title never calls it.
  - The D3D12 shader-cache session (Dx `[kit-ref:d3d711a4]`) is not called either: it would log a missing-method WARN.
- **F (our code):** `device.rs:349-410` `unknown_pipeline<0x1c8|0x218>` writes `*out = null` and returns failure.
  - The only exception is `VICTORY_DESERIALIZE_COMPUTE=1` (`pipeline.rs:1083-1115`), which is not set in either env.txt.
  - The answer is the same on every launch, whatever is in our cache folders.
- **F (logs):**
  - The `victory_gpu::deser` summary is identical in L1 and L2: graphics_calls=25450, compute_calls=2689, distinct_isa=21509, in_created=0, in_translated=0.
  - The same 29 power-of-two WARN samples of 0x1c8/0x218 appear in both runs, with the same set of descriptor shapes.
  - Only the call ORDER differs: call #8 is another PSO in L1 than in L2, so the burst is multithreaded and runs in no fixed order. This does not discriminate.
  - The WARN/ERROR kinds of both runs are the same 14 kinds (texture "uploaded again" 72 vs 131 aside), and neither run has a "method not implemented".
- **F (title storage, `bvh-runs\data-9376\7952987A`):**
  - settings.xml and SettingsProfileSettings were last written 11-29 21:45, so they are the same for L1 and L2.
  - `storage\cloudcache` and `cloudpers` are empty, and `temp\telemetrycache.dat` holds only telemetry.
  - The launcher backs up saves but does not restore them. The Player save is rewritten every launch, and one 0/1 field (bytes 432/433) alternates:
    - v5 = 0, then v6 = 1 (state before L1), then v7 = 0 (before L2), then v8 = 1 (before relay0-nosky).
  - **G: not the cause.** relay0-nosky started on the same value as L1 and was cold-GOOD, which proves nothing. The decisive point is 26 Nov: saves were restored from saves-preboat on every run (BAD-STATE.md 2(f)), yet GOOD/BAD still split by first run vs repeat.
- **Conclusion (G, strong):** the title does not take another code path on the second launch. Its whole pipeline-facing input is identical. The difference is on our side: L2's host PSOs are driver blobs compiled in L1 and loaded (4,087 loaded / 360 made), and its translations come from `known-shaders.bin` instead of fresh translation (no WAVE64-RETRY lines in L2, many in L1).

## 3. Our host library: does a LOADED pipeline lose title state? (code)
- **F:** the title-visible object comes from `hand_out` at the title's Create in both cases: packet zeros, shaders and graphics state copied from the desc. The host PSO is made later (`make::Pending`), and either `library::pipeline` loads it or the driver compiles it (`pipeline\library.rs:632-705`).
  - The title sets no SetOptionX or launch parameter that could be applied, dropped, or applied to a dead pipeline. **There is nothing per-pipeline to lose. Shown for these two runs.**
- **Root signature:** it is serialized from the title's desc (`pipeline\host.rs:1160-1208`, v1.1, heap directly indexed for CBV/SRV/UAV and samplers). It is part of the library name (`library.rs:621` hashes kind, root bytes, code and state), so it is equal for loaded and made.
- **Wave size / LDS size:** these come from the translation (the header LDS plus our wave64-on-32 forms). They sit in the DXIL, which is in the name. A loaded PSO therefore has the wave and LDS of the DXIL it was compiled from, and that DXIL is today's (key audited in MAX-LIBRARY-1). No kit-side LDS override reaches us (section 1).
- **The one launch-dependent thing a stored PSO is known to bake in:** the driver's numbering of distinct static samplers, which follows the order they are first made on the device (#1459, measured, `pipeline\samplers.rs:4-31`).
  - The library's own check passes because the descs are equal.
  - The fix makes the order stable. The list `static-samplers.txt` has 26 samplers. L2 pre-made all 26 in list order (`samplers=26`, log line 78), L1 started from 0 (`samplers=0`, line 76). The library mark `host-pipelines.samplers` = `samplers-v2 26 30efa43b5391af40` fits the list.
  - There is no "static sampler made outside the kept list" WARN in either run.
  - Direct `CreateRootSignature` calls that bypass the list exist only in test or bench code (`indirect.rs:1722/4649/4654` in `#[ignore]` WARP tests, `tiles.rs:1286` rig, `resource.rs:5112` test).
  - No DLSS/NGX is in these runs, so no third party makes samplers on the device.
  - **So the known hole is closed on paper.** If the library is the cause (section 4 decides), the baked state is either another launch-ordered driver numbering of the same kind, or the static/heap sampler interplay that MAX-LIBRARY-1 names. Neither the kit nor our logs can show which.
- **G (why it fits the user's 01:58 words):**
  - Sampled with a wrong sampler, a tiling detail texture shows three faults: with clamp instead of wrap or a wrong LOD/filter, the cloud detail noise becomes large smooth swirls with patches of low detail; the water's normal and displacement textures read at another scale or with clamping look "stretched, the reflection hugely scaled"; and a comparison sampler without its compare gives faces lit wrong, darker people and blocky edges, which is #1459's own signature.
  - The sims still run at the right rate and the motion is fine, because the compute passes write the same data. It is the shading passes that read that data wrongly.
  - This matches BAD-STATE.md: the passes run, their output looks different.
  - A missing SetOptionX LDS size would instead break the sims themselves (wrong or zero data, wrong motion). The user says "physics fine", and the title never calls it, so that cause is ruled out.

## 4. The decisive test (no build; one ~5-min warm launch)
- **Setup:** copy `bvh-runs\cache-batch3-fresh` to `cache-badstate-A`, then in the copy delete ONLY `pipelines\host-pipelines.bin` and `pipelines\host-pipelines.samplers`.
  - Keep `static-samplers.txt`, `known-shaders.bin`, `early-pipelines.txt`, `known-pipelines.bin` and `shaders\`.
  - Launch Play-max-batch3-fresh.cmd with VICTORY_CACHE_DIR pointed at the copy, same exe (fresh byte copy).
  - This is purer than `VICTORY_LIBRARY=0`: the samplers are still pre-made in list order, translations are warm, and the early list is still prepared (`library.rs:1112-1121` reads the early file without the bin). The only change from BAD L2 is that every host PSO is compiled by the driver instead of loaded.
- **Log lines that prove the setup:**
  - `no host pipeline library yet; starting an empty one`;
  - `static samplers are made in the order of this cache's list ... samplers=26`;
  - `shaders from the cache ... misses=0` (warm translations);
  - at exit `host pipeline library saved ... made≈3,500 loaded≈0`.
- **What answers it (in the first 3-4 min):**
  - counsellor glasses (triangles in BAD, ~3 min in);
  - Lucia's face shading;
  - then the boat-scene clouds and water, frame like capture-1795996525-8 (f37916).
  - End with STOP-RUN as soon as the glasses and the water are judged.
- **Reading:**
  - **GOOD:** the loaded driver blobs are the violation (a stored PSO is not a function of its desc). Next steps:
    - (i) a debug check that loads and compiles the same name in one launch and compares the samplers each samples with. This could use a tiny probe pipeline per static sampler, stored in L1 and loaded in L2, which reads a known texture: a pure host test, no game.
    - (ii) meanwhile, a release rule: do not load stored pipelines across launches (or key them on the full sampler list order and heap sampler layout).
  - **BAD:** the library is cleared. Second arm: also delete `known-shaders.bin` (= cold translations, known GOOD) to blame the translation cache, i.e. a translation that depends on launch context. If that is GOOD, look at what the translator reads at runtime beyond the container.
- **Not decisive, do not run:**
  - honouring SetOptionX LDS size (the title never calls it);
  - making deserialize fail "the same way" (it already does, identically);
  - VICTORY_DESERIALIZE_COMPUTE=1 (changes the title's path in both arms).

## 5. Contract gaps found (record; not the GOOD/BAD cause)
1. The PSO table slots appear shifted by one entry from 0x58 (section 1 slot note): 0x58 is GetInformationX and 0x60 is SetOptionX in this kit. Verify against the title's call before changing anything.
2. `m_Packet` is all zeros, so `IsWave32()` is false for every PSO, and the W32 dispatch bit and the 7 packet dwords that the inline SetPipelineState copies are meaningless. This is harmless only while our list decoder ignores them.
3. No launch-parameter handling (the per-dispatch LDS size, group size and WGP mode). This is the fix direction already noted in MAX-SKYSCOPE-1, needed once a title calls it.
