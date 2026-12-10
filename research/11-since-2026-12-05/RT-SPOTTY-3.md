# RT-SPOTTY-3: white specks, brown blotchy ceiling glow, round ghost smudge indoors (host RT, Series X) (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-spotty3` (worktree `W\build-rt-spotty3`, from integration b08c5fede), commit **28a4d4afc**, queued on the merge train. Labels: MEASURED / CODE / KIT / EXA / GUESS.
Limits: H_Lim / I_Lim / U_Lim. The user's pictures: R45-user-garage-funky-1227.png (run 20261207-121614, exe b08c5fede), R19-user-spotty-ceiling-0734.png.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | blocked, U_Lim (one launch) | Lead found and fix BUILT: CS_GenerateShaderBinOffsets 8dd8d739 runs per host half-wave (MEASURED: run 083311 `translated in an APPROXIMATE wave form`, bound every frame in the user's run 121614); Larp translates it exactly (CODE: Larp `whole.rs` ConsoleBranches; the title's listing: 64-lane prefix sums + lane 63 alone adds the totals). Wrong bin offsets shade probe / irradiance-cache rays with another bin's records = single-ray outliers (GUESS: the specks). Switch `VICTORY_RT_WAVE_WIDE=chain` (launch, default unset = old path). MEASURED offline on the title's container: see sec. 6 (old form approximate, chain form exact). That it removes the specks: one launch (sec. 5). Dump extended so the upstream passes are taken (they were not in run 083311). |
| S2 | blocked, U_Lim (one launch) | Lead found and fix BUILT in the same switch: CS_IrradianceCache_IntegrateIrradianceSH 0a5d4f90 runs per host half-wave (MEASURED, same lines); Larp has three exact rules for it (CODE: `alike.rs`, `half_wave_lds.rs`, `batched_lane_reads.rs`): the probe's 64 SH terms summed through LDS with no barrier, lane 0's sums read by every lane. Per half-wave: a probe's irradiance from half its samples / another probe = probe-sized blotches (GUESS). Different cause from S1 (other program), same switch. Whether our wide form takes 0a5d4f90 exactly is U_Lim: its container is not on disk; the launch's `RT chain wave-wide ... translated` line says `exact` or `APPROXIMATE` (then: port Larp's half-wave LDS rule, I_Lim cost). |
| S3 | blocked, U_Lim | No cause proven, no fix of its own built. Ranked in sec. 3: (a) a stuck wrong probe of the persistent irradiance cache (same cause as S2: the chain arm tests it); (b) MEASURED image 040 (input in1+24 of the probe resolve 34fb51b8, run 083311) holds a head-and-shoulders ghost of the character at ceiling height plus streaked copies of the room = an input that keeps older frames' content; its writer was not in the dump (unnamed program) and is taken by the extended dump in the recipe; (c) the ambient raise is OUT for the user's run (MEASURED: `held off` line in 121614). |
| S4 | done | Sec. 5: one launch (chain is launch-only; arm A = the user's run 121614 / dump 083311, no baseline launch), the gun shop spot, dump arming, what each line / picture must show; split arms with the existing `VICTORY_WAVE_WIDE_ONLY` if the picture changes. Must-fail tests in sec. 6. |

## 1. What the evidence already says (MEASURED unless marked)
- Every program Larp replaces runs Larp's file in the user's run 121614: `program replace per frame ... dispatches 31.64 = replaced 31.64 ... unaccounted 0`, incl. the probe tracer f22a76fc, the irradiance-cache gather b58eb3ca and shadow trace f607780a; the pixel program c3f65a5e replaced too. So the remaining difference to Larp on this chain is in OUR translations of the programs Larp does not replace (and their inputs).
- Run 083311 (gun shop, `VICTORY_RT_WAVE_WIDE=1`, RT_TILE_LISTS=keep): 16 programs still `translated in an APPROXIMATE wave form`, `wave_wide_listed=false`: 2e92491c, **0a5d4f90**, f0aa2b1e/acf14a70/f7982472/3c196d81 (CS_ScanMip3/1/2/0), c06aa621, 2561af95 (replaced), 13698681 (replaced), ce2378e5 (CS_GatherDiffusion), **8dd8d739**, 0a5ecfee (hair shadow masks), 71883e40 (TemporalResolve2 FrameStatistics), b7953a05 (sky probe fallback), e4a9f58e, c4183d3c (replaced). Names from Larp's by_hash lists (CODE); 2e92491c and c06aa621: names U_Lim (recipe saves their containers).
- Both chain programs are bound every frame in 121614 (`first bind ... frame=22124`), translated, i.e. still approximate there (no RT_WAVE_WIDE in that run).
- The ambient stand-in is held off in 121614 (`ambient stand-in (VICTORY_AMBIENT): held off: the host answers the screen probes' rays`): it is not part of these pictures.
- The 083311 dump: input in1+88 of 34fb51b8 (image 045) already carries per-pixel white grain AND the dark / blue-white ceiling patches; its outputs (049/054) and the spatial filter's (068) keep the patches. The spatial filter's input in1+16 (R16G16_FLOAT) holds 17,269 infinities (index.txt, image 062): out-of-range values reach the filters. None of the passes upstream of the resolve were dumped: their containers carry no `CS_` name, and rt_dump named passes by container text only (CODE, rtdump.rs `pass_name`).

## 2. S1 / S2: Larp vs us, file:line both sides
| program | Larp (ref\larp-scout-20261207 a8d0dee) | ours (b08c5fede) |
|---|---|---|
| CS_GenerateShaderBinOffsets 8dd8d739 | `crates/larp-shader/src/emit/by_hash/whole.rs:120-128` ConsoleBranches (exact) | no list: `crates/victory-shader/src/emit/mod.rs:555-579` (`wave_wide_only`) does not name it -> local waves (APPROXIMATE, any mask) |
| CS_IrradianceCache_IntegrateIrradianceSH 0a5d4f90 | `by_hash/alike.rs:5-15`, `half_wave_lds.rs:5-16`, `batched_lane_reads.rs:5-7` | same: APPROXIMATE, any mask |
| CS_IrradianceCache_Shade / ShadeSecondary a53a7977 / be14e72d | `whole.rs:204-237` WaveWide | `VICTORY_RT_WAVE_WIDE=1` (RT-SPOTTY-2): exact in 083311, picture unchanged (MAX's eye) |
| probe tracer f22a76fc, gathers, shadow trace | replaced by Larp's HLSL | Larp's file runs (progreplace line) |
- The title's listing of 8dd8d739 (archive `victory-debug\shaders\8dd8d739047fe557.txt`, title code, not copied anywhere): 0x88-0xf8 and 0x100-0x16c exclusive prefix sums over 64 lanes (DPP row adds, `v_permlanex16_b32`, `v_readlane_b32 s10, v2, 31` added into lanes 32-63); 0x190 `v_cmpx_eq_u32 63, v10`: lane 63 alone; 0x1a0-0x224 the wave's total added to the counters with `buffer_atomic_add`; 0x234 `v_readfirstlane` gives the counter to every lane. Per half-wave this is not the console program (CODE).
- KIT (GDKX 10.0.26100.9661, kit graph node "Wave64 mode", Xfest 2022 graphics troubleshooting; own words): Wave64 is the consoles' default compute mode, and code that uses cross-lane operations or LDS is the case where a title keeps it; so the title may rely on 64-lane semantics here. Contract files: SILENT (no wave rule in docs\contracts; RT.md does not cover translation form).
- EXA (untrusted): AMD's GDC 2024 Brixelizer GI deck: "8x8 thread group per screen probe ... each thread loads 1 of 64 radiance values ... parallel reduction in shared memory to combine all 64 SH values" = the 0a5d4f90 pattern; WickedEngine surfel GI header: radiance over the R11G11B10 range unpacks as +Inf and a later clamp makes NaN that "flashes the grid cell black/white" (a speck / blotch mechanism once a value goes out of range); AMD GDC 2023 two-level radiance caching: blotchy noise from under-sampled cache cells, fireflies from probes restarting their accumulation.
- The fix: `VICTORY_RT_WAVE_WIDE=chain` (`crates/victory-gpu/src/rtchain.rs`, `shader_cache.rs` `translate_one`): the three of `=1` plus 8dd8d739 and 0a5d4f90 take our exact wave-wide form. In victory-gpu on purpose: a victory-shader change re-keys every cached translation. Off (unset / 0 / 1 / all): `listed` false for every program, old selection, old keys. Observer: one INFO line per translation of a listed program, `RT chain wave-wide (VICTORY_RT_WAVE_WIDE=chain, RT-SPOTTY-3): translated hash=.. program=.. form=exact (the wave-wide form took)` or `form=APPROXIMATE (...): our wide form refused it`; no line = cache hit (not observed, never "exact"). Credit: Larp (GPL-3.0-or-later), no code copied (lists and descriptions only).

## 3. S3: the round smudge, ranked
| # | mechanism | for | against / unknown | label |
|---|---|---|---|---|
| a | a wrong probe of the persistent irradiance cache (0a5d4f90 half-wave SH) that stays until re-shaded | round, probe-sized, brown (warm wall bounce), on the ceiling; the cache is world-space and persistent | "trail of something that moved" is MAX's / the user's reading; a stuck probe does not move | GUESS; tested by the chain arm |
| b | input in1+24 of 34fb51b8 keeps older frames: image 040 shows the character's head and shoulders at ceiling height above the real one, and streaked repeated copies of the shelves; 63.9 % written | a player-shaped ghost where the user sees one | the resolve's outputs 049/054 show no streaks, so the input's weight is small or local; its writer is unknown (not dumped); whether it is a history (title's own reset rule) or a buffer we fail to clear: U_Lim | MEASURED (image) + U_Lim |
| c | ambient raise passing the resolve's disocclusion value (SHADOW-GHOST-1 S1) | earlier ghost | held off in 121614 (MEASURED line) | OUT for this run |
No S3 switch of its own: a clear of in1+24 would remove a title input whose role is unknown (I_Lim: the reflection clear in `reflection.rs` takes render-target UAVs only; this one is read as SRV). Next after the launch: the extended dump names the writer of in1+24 (resource address in index.txt: `out` of some pass in frame N = `in1+24` of 34fb51b8); if it is 34fb51b8's own output of frame N-1, it is the title's history and the question becomes its reset (depth / motion inputs); if another pass writes it partially each frame on top of old content, the next fix is a clear before that writer (new switch, title-visible: SILENT, sign-off for a default).

## 4. Dump extension (for S1-S3 evidence): `VICTORY_RT_DUMP_HASHES`
`crate::rtdump::classify(container, hash)`: a pass is named by its container text as before, else by its hash: the 24 tracers / gathers of `tile_lists::RT_MAKERS`, the five of `rtchain::CHAIN`, and any prefix in `VICTORY_RT_DUMP_HASHES=<hash>,...` (launch, read once with the dump armed; named `hash-<16 hex>`). Unarmed: `None` as before (the hash is only formatted at container creation). Buffers are still not taken (2-D textures only: the bin offsets themselves are a buffer, I_Lim).

## 5. S4: the launch for MAX (one launch; I launched nothing)
Profile: the user's run 121614 profile (exe = the train exe with max/rt-spotty3), changed only by:
- `VICTORY_RT_WAVE_WIDE=chain` (launch; new cache key for every program: cold compile at first, as for `=1` in run 083311)
- `VICTORY_RT_DUMP=off` (arms the dump) and `VICTORY_RT_DUMP_HASHES=c06aa621,2e92491c,ce2378e5,71883e40`
- `VICTORY_SHADER_SAVE=<run folder>\shaders` + `VICTORY_SHADER_SAVE_ONLY=0a5d4f9047b3dce4,c06aa62112ffba4c,2e92491c2ae5472b` (the containers for offline work; `.cdxil` = the `.bin` the test reads)
- `VICTORY_START_SPOT=-2140.98,-5534.57,5.07,0` (gun shop: the 083311 dump and R20/R24 pictures exist there for comparison), START_CLOCK=12, ONFOOT=1, SKIP_CUTSCENE=1, CAMERA=gameplay. VICTORY_LOG must keep `victory_gpu::pipeline=info` and `victory_gpu::host=info`.
Arm A = run 121614 / run 083311 (no baseline launch, user rule). Steps, camera still unless said:
1. Log after the world is up: five `RT chain wave-wide (VICTORY_RT_WAVE_WIDE=chain, RT-SPOTTY-3): translated` lines. `form=exact` for 8dd8d739 and 0a5d4f90 = the fix is in effect. `APPROXIMATE` for 0a5d4f90 = our wide form refused it (S2 needs Larp's half-wave LDS rule; S1 is still tested). No line = cache hit: then this is not observed (the cache must be cold for that key).
   Also: no `translated in an APPROXIMATE wave form` line for those two hashes; the `ambient ... held off` line.
2. Gun shop, the R20-user-keep-0805-1 / R24 view (ceiling in view): two screenshots 1.5 s apart. Specks gone or far fewer = S1 confirmed (8dd8d739 or 0a5d4f90); ceiling patches gone = S2 confirmed.
3. Live `rt_dump=two`. In `<run>\rt-dump\rt-dump-<n>\index.txt`: now also the passes CS_ScreenProbes_TraceRays..., CS_IrradianceCache_*, CS_GenerateShaderBinOffsets (it writes buffers: expect `refused ... no host texture` rows for it, which still prove it ran), hash-c06aa621...; compare image `ScreenProbes_TemporalResolve ... in1+88` with 083311's 045 (patches / grain). Find the resource of `in1+24` among the `out` rows of either frame (S3 b).
4. Pitch up to the ceiling and pan slowly left/right 10 s, then still: screenshots; the round smudge present / absent (S3 a).
5. Done: STOP-RUN.
If the picture changes, split (next launch, existing switch, no code): `VICTORY_RT_WAVE_WIDE` unset + `VICTORY_WAVE_WIDE_ONLY=<profile's five>,8dd8d739047fe557` (bin offsets alone), then `...,0a5d4f9047b3dce4` alone.
If nothing changes and both lines say `exact`: both are ruled out (MEASURED); the next candidates are c06aa621 / 2e92491c (names from the saved containers) and the in1+24 writer.

## 6. Tests (module only, through tools\lock, owner RT-SPOTTY-3)
`tools\lock run --kind test --owner RT-SPOTTY-3 -- cargo test -p victory-gpu --lib -- rtchain:: rtdump:: shader_cache:: --test-threads=1`
with `VICTORY_RT_CHAIN_DIR=W\archive\2026-12-06-root2\victory-debug\shaders`, `VICTORY_LDS_BOUNDS=1 VICTORY_LDS_LOOP_ATOMICS=1`:
**13 passed; 0 failed; exit 0** (log `W\logs\rt-spotty-3-test1.log`). MEASURED there on the title's own container:
`8dd8d739047fe557 CS_GenerateShaderBinOffsets: old local waves (APPROXIMATE, any mask) wave [32, 32]; chain exact (the wave-wide form took) wave [32, 32]; validated true`.
`0a5d4f9047b3dce4: NOT EXERCISED (no container)` = U_Lim until the recipe's saved container.
New tests and their must-fail cases:
- `rtchain::the_chain_programs_take_an_exact_form_when_listed`: fails if the old form stops being approximate (the defect is reproduced on the real program), if the chain form is approximate, asks other waves, equals the old DXIL or fails validation; fails if the folder holds no chain container (cannot pass on nothing).
- `rtchain::chain_lists_the_probe_chain_only_when_asked`: fails if any value but `chain` lists a program, or if water / tree / resolve programs are listed.
- `rtchain::the_verdict_says_which_form_took`: fails if an approximate translation is called exact.
- `rtdump::passes_without_a_name_are_taken_by_hash`: fails if the probe tracer, the SH integration or the bin offsets are not named, or an unlisted hash is.
- Existing `rtdump::unarmed_names_nothing` (off = old path), `shader_cache::` tests: pass.
Not run: check.py, a release exe, any game (merge-train rule).

## 7. Sources
- Code graph (`graphify explain`, graph.json 12-07 10:37): `rtdump.rs::wanted` -> its callers (draw.rs `rt_dump`, :5622) and the dump's path; lines verified in the worktree. Other sites (shader_cache `translate_one`, pipeline.rs `shader`) read in the worktree.
- Kit: kit graph "Wave64 mode" node (sec. 2); docs\contracts: SILENT on wave size and RT translation.
- Exa: three results, sec. 2 (untrusted).
- Larp: ref\larp-scout-20261207 a8d0dee by_hash lists; ref\larp-20261207 replacement headers (names of the tracers).
- Run logs 121614, 083311 and the 083311 dump (images 040, 045, 049, 054, 062, 068, 069).
