# LARP-RT-GRAIN-1: what in Larp v1.2.4 can make "HDR(?) flicker in dark areas and general ray graininess" (Sonnet 5.5; no game, no build, no push, no source edit)

Task (user 12-08 15:4x): investigate Larp's RT for "hdr(?) flicker in dark areas and general ray graininess".
Larp = LarpCity v1.2.4, source `W\larp-base` (00af3db58), the build at `%USERPROFILE%\Desktop\Larp` (BUILD.txt: same commit). Ours = integration 8017e85c5 (`W\build-integration`, read only).
Session 2 of the task (session 1 died on the account limit at 13:53Z with no note on disk; its leads are reused and re-checked here).
Labels: KIT / MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Sources: graphify-notes (flicker / exposure / floor-history / REFLECT_CARRY nodes -> the notes read below); graphify-code was not queried for Larp (no Larp graph; files read directly, our graph not needed: our side was read in the worktree); graphify-kit not used (the kit says nothing about a host-side upscaler's exposure or Larp's readback path; contracts RT.md: SILENT); Exa (one search, DLSS preset guidance, sec. 4 S1).

## 0. Verdict first (what I can and cannot say)
- **No picture evidence of Larp v1.2.4 exists on disk** (U_Lim): `W\recordings\larpmem*` are OUR build with Larp's memory model (WORKBOARD 22:5x LARP-MEM-1), not Larp; Larp's own folder holds no recording and its release log has no RT counters. So no 30-frame sheet was made and **nothing below is a picture judgement**. Every suspect is from code + log; the first Larp launch with a recorder is what ranks them (sec. 6).
- **Larp's own RT code does not choose the sample counts, seeds, blue noise or denoisers.** The 86 replacement shaders are the console's tracer programs translated to HLSL with host ray queries (headers: "the layer's translation of the console program ... query sites as host ray queries"; e.g. `shaders\replace\f22a76fcb967ee59.compute.hlsl` l.1-60). Rays per pixel, jitter seeds, accumulation, the temporal resolves (`CS_ScreenProbes_TemporalResolve*`, `TemporalResolve2`, the TAA resolve) are the TITLE's own shaders, run by Larp and by us alike (RT-SPOTTY-3 sec. 1, HOST-RT-REFLECT-3 sec. 1: "none of Larp's 86 is a denoise, temporal or resolve pass"). So the **base grain level is the title's design on a 30 fps console path** (CODE/MEASURED by names); what Larp can add is on its side of that: the upscaler it puts after the RT chain, the exposure it feeds, the readback of the title's exposure meter, the structures the rays hit.
- The two symptoms most likely have a **common home: the DLSS stage** (S1 to S3 below), because it integrates the noisy RT lighting over time with an exposure estimate of its own, and dark areas are where the noise is relatively largest. This is a ranking by mechanism and code, not proven (GUESS until the switch tests of sec. 6).

## 1. What Larp does here (MEASURED from the user's log `Desktop\Larp\logs\play.log.err`, session 12:15Z-14:13Z)
- Console `series-x`, output 3440x1440, `upscaler=default` (= DLSS), `upscaler_mode=balanced` (0.58 -> render 2000x832, log 12:18:35), `frame_generation=2x` (DLSS-G, log 12:18:45 "1 generated to each frame of the title (2x)"), frame cap default (the title's 30), exposure / gamma / taa default, every title quality row `default` (`data\7952987A\settings.ini`, read in full).
- DLSS feature: `preset="M"` for every mode seen (native 12:18:17, 0.77, 0.667, 0.58), `flags=0x4b` = HDR (bit 0) | MV at render size (bit 1) | depth inverted (bit 3) | **auto-exposure (bit 6)**; MV-jittered (bit 2) is NOT set; the title's context: `flags=0x29 hdr=true depth_inverted=true auto_exposure=true` (log 12:15:45).
- No `DLSS: history restarted` line and no `DLSS: a dispatch recorded nothing` warning in the whole session (the first is logged for the first 3 occurrences, the second once: so **zero** such events: DLSS history was never reset or skipped = ruled out as the cause, MEASURED; weak only in that a release build counts nothing else).
- No HDR10 line: `LARP_HDR` unset, so no HDR10 swap chain; the F10 exposure offset is `default` (EV 0), so Larp's own exposure pass is not drawn (CODE `planes.rs:104` `exposure_active`). So "HDR" in the user's words is the title's scene exposure / tone path, not Larp's HDR output (MEASURED + CODE).
- Presents: median 25-29 ms, 95th 30-34 ms (log 14:13:28-38): the title runs at ~30-34 fps with 2x generated frames on top.
- Release builds cap the filter at info (docs `LARP_LOG`): the DLSS first-dispatch line with `exposure_given`, the RT positions-pool line (`rt.rs:4753`, debug) and every diagnostics counter are NOT in this log (U_Lim: not observed).

## 2. Larp vs ours, the part that matters (CODE both sides)
| item | Larp v1.2.4 | ours 8017e85c5 |
|---|---|---|
| DLSS preset | **M forced for all six hint slots** (`dlss.rs:351 PRESET_M`, `:894-908`, `:1456-1466`); env `LARP_DLSS_PRESET` only | `VICTORY_DLSS_PRESET` default = driver default (`streamline.rs:141`; `default, e, f, j, k, l, m`) |
| auto exposure | on when the title's flag is set or no exposure texture (`dlss.rs:1444, :1667`); the title's exposure texture is then not used by DLSS; no way to turn it off for DLSS (`LARP_FSR_AUTO_EXPOSURE` is FSR only) | same decision: exposure resource unused when the title's auto flag is set (`streamline.rs:1305`), `use_auto_exposure` true (`dlss_stall.rs:276`) |
| reactive / bias mask to DLSS | **none**: only Color, Output, Depth, MotionVectors, ExposureTexture, jitter, pre-exposure are set (`dlss.rs:1719-1735`); the title's reactive and transparency masks are used by the FSR path only (`fsr.rs:22-23`) | passed as the bias-current-colour hint, default on (`streamline.rs:88-89, :155, :1750`; `VICTORY_DLSS_REACTIVE=0` = off) |
| exposure meter readback (the title's two 1x1 / 5x1 float targets read every frame) | Larp's copy-back: the CPU read Map is answered with a readback buffer filled by a copy behind each submission; "a read never waits for a copy" (`copyback.rs:1-35`, `mapped` `:151-209`; `host.rs:6750-6757` names "the exposure metering's two small float targets, every frame") | default: title memory landed as the title expects, with `VICTORY_WC_NO_BACK_MIN_KB` 1024 floor so small results (exposure) are always copied back (`wcnoback.rs` header: "with every write-combined copy left on the card the tester's cutscenes went dark (small results the title reads back, such as exposure)"); Larp's route exists in ours only behind `VICTORY_TEX_LARP_PAGER=1` (`larp_copyback.rs`, default off) |
| frame generation | DLSS-G 2x (user's setting) | user's good config used FG as set in its profile; not compared |

## 3. Ruled out or not Larp's (with evidence)
- **Larp's HDR output / own tone or exposure pass**: off in this session (sec. 1). `hdr.rs`, `planes.rs`, `sharpen.rs` have no R11G11B10 or fp16 handling at all; their only clamps are `saturate` on the 8-bit / PQ output plane (CODE `planes.rs:60-82`, `sharpen.rs:38-66`). Nothing there can produce flicker with EV 0 and HDR off. (CODE)
- **DLSS history resets** (sec. 1, MEASURED).
- **RT seeds / blue noise / sample counts / per-pixel jitter**: console code, translated; no Larp-side seed exists (CODE headers). Same in ours: not a difference.
- **Fixes of ours that cure a mechanism in our own RT route and do not exist in Larp's** (so nothing to port): `VICTORY_RT_REFLECT_CARRY` / epoch (RT-FLICKER-1, RT-EPOCH-FIX-1): it decides, in OUR miss-image logic, whether the title's reflection miss pass is zeroed; Larp "has no miss / stand-in handling" (HOST-RT-REFLECT-3 sec. 1, OURS-OVER-LARP-1 P7): the title's miss pass runs after Larp's tracer unconditionally, so the one-frame-in-ten blink of the miss image cannot come from that code in Larp. `VICTORY_AMBIENT` stand-in: not in Larp (it has host RT structures instead). `unified_back` / SHADOW_BACK / heap twin: our memory architecture, not Larp's.
- **Mechanisms ours cured that Larp already has**: `RT_WAVE_WIDE=chain` (RT-SPOTTY-3): the two programs it fixes (8dd8d739 bin offsets, 0a5d4f90 SH integration) are exact in Larp by hash rules (`larp-shader/src/emit/by_hash/whole.rs:120-128` ConsoleBranches; `alike.rs`, `half_wave_lds.rs`, `batched_lane_reads.rs`). `INDIRECT_WIDE=query` (RT-SPOTTY-5): Larp already splits FinalGather's > 65,535-group dispatches (`indirect.rs` OVER list, RT-SPOTTY-5 sec. 2). The white specks are the title's own dust, seen in Larp too (RT-SPOTTY-4 S1).

## 4. Ranked suspects
Rank = likelihood x cheapness to test. "Test" = what the user does at the next Larp launch.

### S1. DLSS preset M forced on Balanced (and every mode) (CODE + EXA; effect size GUESS) - ONE-SWITCH
- CODE `larp-base\crates\larp-gpu\src\dlss.rs:351` (`PRESET_M = 13`, "the preset requested by default"), `:894-908` (`preset()`: `LARP_DLSS_PRESET` else M), `:1456-1466` (all six `DLSS.Hint.Render.Preset.*` slots set to it, including DLAA / Quality / Balanced). MEASURED log: `preset="M"` at perf_quality 0, 1, 2 and 5.
- EXA (WebSearch, untrusted press / docs): NVIDIA's own "recommended" mapping is **M for Performance only, L for Ultra Performance, K for Balanced / Quality / DLAA**; Unity's docs add that preset J lowers ghosting but increases flicker and NVIDIA recommends K (https://engadget.com/2307797/nvidia-dlss-4-5-presets-should-know ; https://docs.unity3d.com/ScriptReference/NVIDIA.DLSSPreset.html ; https://www.noobfeed.com/hardware/dlss-4-5-preset-l-vs-m-image-quality). I found no source on M's behaviour on noisy ray-traced input.
- Why it could flicker / grain: M is the aggressive 2nd-generation transformer tuned for a 0.5 render scale; used at 0.58 on a stochastic, 30 fps RT input it can over-trust or over-reject history, which reads as shimmer or boiling in low-signal (dark) regions. GUESS (no measurement).
- Ours: default preset (driver's choice), so this is a real difference between the two builds.
- Test: launch with `LARP_DLSS_PRESET=K` (letter or number 11) in `series-x.cmd` / the shell, same spot, same time of day; A/B with `LARP_DLSS_PRESET=M`. A change of the dark-area shimmer settles it.

### S2. DLSS auto-exposure on noisy RT lighting (CODE + MEASURED flag; mechanism GUESS) - observation switch + one-line change
- MEASURED: `flags=0x4b` (bit 6 = auto exposure) on every feature made; title context `auto_exposure=true`.
- CODE `dlss.rs:1444-1446, :1667`; the title's exposure texture (`dlss.rs:1579`, `:1724 ExposureTexture`) is passed but DLSS is told to find the exposure itself.
- Why: with auto exposure DLSS meters brightness from its own (noisy, jittered, 30 fps) input. A stochastic RT term moves its estimate frame to frame, the gain moves with it, and dark areas, where the gain is highest, show it first; this looks exactly like "HDR flicker in dark areas". The same noise feeds the title's own metering (S3).
- Ours has the same flag decision (`streamline.rs:1305`, `dlss_stall.rs:276`), so this alone is not what separates Larp from ours; it is the strongest suspect for the symptom in both and the user may simply not have seen it on ours (the old "DLSS looks very good + no flicker", MAX-DLSS-1 era, was a different build and scene: not comparable).
- **Not observed (U_Lim)**: whether the title hands a real exposure texture (the `exposure_given` line is debug-only, `dlss.rs:1611`; release caps at info). If it does, the I_Lim fix is to stop setting `DLSS_AUTO_EXPOSURE` when `exposure` is non-null and the title's flag is set (one condition at `:1667`), at the cost of trusting the title's value (a build, not a switch).
- Test: none for the user without a build (`LARP_LOG` cannot lift the release cap, so `exposure_given` cannot be read). Cheapest: a diagnostics build of Larp printing `exposure_given` once, then the one-condition change above behind a new env switch (not built; I edited nothing).

### S3. The title's exposure meter is read through Larp's readback buffer with no wait (CODE; race GUESS)
- CODE `copyback.rs:1-35`: the title Maps its exposure value targets with a read lock "a frame after recording their write, with no fence"; alternating two targets, "what it reads on the console is the previous write of the same target"; Larp answers the Map with a readback buffer filled by a copy that rides behind the submission that wrote it, and a read "never waits for a copy"; `host.rs:6750-6757` says the same for "the exposure metering's two small float targets, every frame". `mapped` `:151-209` has no wait and no staleness check outside diagnostics builds (`judge_read`).
- Why: the console's GPU has the previous frame finished by then; on the PC with DLSS-G, Reflex and a 30 fps title the GPU can still be on frame N-1 when the CPU reads, so the title sometimes gets the fresh value and sometimes the one two frames old of the same target. The title uses the meter for its own exposure adaptation / pre-exposure (also passed to DLSS as `DLSS.Pre.Exposure`, `dlss.rs:1733`). An exposure that alternates between two ages, on a noisy metered value, is a brightness shimmer that is largest in dark scenes. GUESS: no counter in the release build says how often the copy is late (U_Lim); diagnostics counters exist (`check`, `judge_read`).
- Ours: our default route avoids this path (title memory is landed, the 1 MiB floor keeps small results copied: `wcnoback.rs` header); the same race is in our `VICTORY_TEX_LARP_PAGER=1` port of it (`larp_copyback.rs`), default off.
- Cheapest confirming test: a diagnostics build of Larp counting `judge_read` "copy not run / two frames old" for the exposure targets over a dark-room minute; the one-line change is to wait on the copy's fence for the mapped textures only (two 1x1 targets: cost nil). Related open item: the phone-photo bug note of WORKBOARD 16:3x, same root (a read never waits for a copy); if that is confirmed this becomes a strong lead.

### S4. Frame generation 2x on a 30 fps title with noisy lighting (MEASURED setting; mechanism GUESS) - ONE-SWITCH
- MEASURED log 12:18:45-48: DLSS-G on, 1 generated per title frame, render 2000x832 -> 3440x1440.
- Why: the generated frame interpolates two frames whose RT noise differs, with motion vectors and depth but no knowledge of the lighting noise; the real/generated alternation can show as a 30 Hz dark-area shimmer. GUESS.
- Test: F10 `Frame generation` = off (live), or `LARP_FRAME_GENERATION=off`; if the flicker is at half the displayed frame rate it is this.

### S5. Render scale 0.58: fewer RT rays per output pixel (MEASURED scale, CODE for the dependence; grain effect GUESS) - ONE-SWITCH
- MEASURED: render 2000x832 vs 3440x1440 output (12:18:35). CODE/MEASURED: the title's RT tile lists are per render-resolution tile (FinalGather: 115,200 groups at 2560x1440, RT-SPOTTY-5 sec. 2), so rays and probes per output pixel fall with the render scale; the title's own TAA path renders at two thirds (settings.rs `upscaler` text), i.e. more rays per output pixel than balanced.
- Test: F10 `Upscaler mode` = quality (0.667) / native (DLAA); and `Upscaler` = off (title's own TAA, no DLSS) as the split: if grain and dark flicker vanish with `off`, DLSS is the cause; if they stay, it is the title's RT.

### S6. No reactive / bias mask given to DLSS (CODE; GUESS)
- CODE `dlss.rs:1719-1735` (see sec. 2). Emissive particles, lights and RT-lit transparencies are the pixels a reactive mask protects; without it DLSS smooths them across frames: shimmer or lag around lights in dark scenes.
- Ours passes it (default on). **Port candidate**: read the title's reactive resource from the dispatch description (the offset `fsr.rs` already uses) and set it as `DLSS.Input.Bias.Current.Color.Mask`. About 20-30 lines in `dlss.rs`; not a user switch (I_Lim: needs a build).

### S7. Host structures that miss geometry, positions pool (CODE; GUESS; not observed)
- CODE `rt.rs:15-19`: an instance naming no host structure gets mask 0 (rays pass through it, counted but only in diagnostics); an update without its structure is a full build (counted); the positions pool is 512 MB (log 12:15:46: "copied into a pool mb=512"); copies "refused (no room)" and the pool's most-used are reported at debug only (`rt.rs:4753`). Rays that pass through a missing instance or lose the hit normal change probe / shadow results frame to frame in dark interiors.
- U_Lim: nothing in the release log says whether any of it happens.
- Test: `LARP_RT_POSITIONS_MB=1024` (launch; cheap, rules the pool in or out); a diagnostics build prints the refused counts.

### S8. Approximate wave-form programs in the lighting / TAA chain (CODE; shared with ours; GUESS)
- Larp: `CS_TemporalResolve2_Opaque_FrameStatistics` 71883e40 and `CS_ScanMip0-3` have only the idle-LDS-reads rule (`by_hash/idle_lds_reads.rs:10-24`), no wave-wide form; LIGHT-GROUND / WAVE-EXACT-1 name 71883e40 the only lighting / TAA program lowered APPROXIMATE, its consumer unknown. Ours has the same unless `VICTORY_RT_WAVE_WIDE=dependent` (WAVE-EXACT-1: expected EQUIVALENT for it, not exercised). So this does not explain a Larp-versus-ours difference; it is a shared candidate for temporal statistics noise (U_Lim).

## 5. Which of our fixes could be ported, and which cannot
| ours | mechanism it fixed | in Larp? | port |
|---|---|---|---|
| default DLSS preset + `VICTORY_DLSS_REACTIVE` | preset not forced; reactive mask given | Larp forces M, passes no mask | S1 is a one-env test already; S6 a ~25-line port |
| WC_NO_BACK floor / title-memory landing of small readbacks | exposure read back stale | Larp's route has no wait (S3) | a wait on the copy fence for the mapped 1x1 / 5x1 targets, not the whole architecture |
| RT_REFLECT_CARRY (epoch) | miss image answered or zeroed wrongly one frame in ten | Larp has no such decision | none; do not port |
| RT_WAVE_WIDE=chain | exact 8dd8d739 and 0a5d4f90 | already exact in Larp | none |
| INDIRECT_WIDE=query | final gather dispatch above 65,535 groups | Larp splits | none |
| RT_WAVE_WIDE=dependent (FrameStatistics etc.) | 29 approximate programs | Larp approximate too | optional, after S1-S5 |
| ambient stand-in, shadow back, heap twin, unified_back | our architecture | not in Larp | none |

## 6. What the user does at the next Larp launch (one or two sessions, same spot, a dark interior and a night street)
Record both with the recorder on (30-frame sheet + A-B-A blink map per CLAUDE.md before any claim). Order, cheapest first, each one change from the baseline (balanced, FG 2x, preset M):
1. `LARP_DLSS_PRESET=K` (S1).
2. F10 Frame generation off (S4).
3. F10 Upscaler mode quality, then native (S5); and Upscaler off (the DLSS-vs-title split).
4. `LARP_RT_POSITIONS_MB=1024` (S7).
Reading: flicker or grain gone with 1 = S1; with 2 only = S4; with 3's `off` but not with 1-2 = DLSS family (S2 / S3 / S6, then one build per sec. 4); still there with `off` = the title's own RT at this resolution (shared with ours; not Larp-specific) and the next step is a title-setting row (F10 untested tab: `ssro_sample_count`, `global_illumination_quality`, `reflection_quality`, `bvh_quality`, `rt_local_shadows`; `settings.rs:562-618`; all `default` today, effect NOT MEASURED).

## 7. Limits stated
- U_Lim: no Larp v1.2.4 recording or RT counter exists; S2 `exposure_given`, S3 late-copy rate and S7 pool refusals are not observed in the release log.
- I_Lim: S2 / S3 / S6 need a build (not a switch); my brief forbids builds and source edits, so none was made.
- No H_Lim claim is made anywhere above.
