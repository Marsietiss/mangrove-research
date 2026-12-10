# LARP-RQ-SETTINGS-1: frame-time wins from configuration (no code) — Larp switches, game settings, upscaler/resolution, driver/OS, pacing

Agent: LARP-RQ-SETTINGS-1 (qwen4-max), 2026-12-10 ~16:2x-17:xx. Read-only research: NO cargo, NO game launch, no setting/driver/file changed except this note. Owns no worktree.
Scope: AVERAGE frame time from configuration. Sibling LARP-RQ-STUTTER-1 owns spikes/p99 in depth; LARP-RQ-CARD-1 / -RT-1 / -MEM-1 / -UPSTREAM-1 own the GPU/RT/memory/upstream code sides. This note = the config table + ranked config candidates + test-vs-play launcher diff.
Source of truth: `W\larp-defer-lists` @ **c9f4408** (perf/larp-defer-lists; on cache-key2 53253e4 ← combo fd625b3 ← rc3-stack d0ea2c3). Line numbers from that tree unless named.
Labels: MEASURED (named log/run) / CODE (file:line) / EXA (web, untrusted) / GUESS (arithmetic/expectation). Limits: H_Lim / I_Lim / U_Lim.

## 0. Ranked candidates (top of deliverable)

**Premise (MEASURED — LARP-ECL-1, NIGHT-N0610, board f0950/g1155/h1230, DECONSOLE-1 sec.0):** at waterfront night the frame was ~22.3 ms with the CPU submit/record path holding ~1-2 ms over the card (~20.5 ms). `LARP_DEFER_LISTS=1` removed ~2.05 ms (matched draws) → frame ~20.2 ms ≈ card time. **Post-defer the card is the limit again**, so GPU-side config cuts (render size, RT, denoisers, effect quality) should now reach the frame. The pre-defer "GPU saving doesn't show" verdicts (n0610/n0650: card -0.6/-1.1 ms but frame neutral) were CPU-bound and MUST be re-tested post-defer. DECONSOLE-1: b1709 windows card-limited (24.6 ms frame vs 22.7 card, incl ~0.9 ms CARD_TIMES instrument); b1910 CPU-limited (26-28 frame vs 24 card, "submission not yet sent" 2.63 ms).

**Card-side budget at our spot (MEASURED, DECONSOLE-1 / LARP-120-1 census, b1709/b1910/cardtimes-all-1108):** mesh G-buffer draws ~6.9 ms; DLSS upscaling+RR layer **2.43 ms**; volumetric gather df3aef23 0.82-1.84 ms; RT resolve chain (294 programs) 0.843 ms; RT structure builds 0.459 ms; MatMul f8425d3c 0.277-0.576 ms; title denoise temporal passes 0.39 ms. Top-10 kinds = 11.1 ms, top-100 = 22.6, flat tail (1,929 kinds). These are what config knobs shrink.

| # | candidate | OPPORTUNITY (ms, source) | RECOVERABLE | MINIMUM (exact line) | EXPERIMENT (waterfront night A/B; log row) | picture risk |
|---|---|---|---|---|---|---|
| 1 | **Play copy lacks DEFER_LISTS** (test defer2 has it; play combo exe does not). Play heavy scene MEASURED 24.3-27.2 ms @6.3-8k draws, preparing 5.0-6.5 ms (play.log 01:38-01:39) vs test defer ~20.2 ms | **-2.05 ms** MEASURED f0950 matched / g1155 (22.3→20.2); play gap also FG-on + scene | I_Lim (build/config choice; port exists c9f4408) | play: run an exe carrying defer + `LARP_DEFER_LISTS=1` (user.env). Test: `series-x-defer.cmd` already does | already measured (f0950/g1155). Play-check owed: `ms/frame` matched draws + `dropped per frame: 0` + 30-frame sheet | none seen (sheets fa2/fb2 same); [upstream #3706](https://github.com/larpcity/larp/pull/3706) camera-jerk/p99/device-removal reports → long play check (STUTTER-1) |
| 2 | **Upscaler mode balanced→performance** (render 2000x832→1728x720, -25% pixels). Shrinks DLSS 2.43 ms layer + pixel-bound mesh/post/RT | GUESS **-1.5 to -3 ms card** (CARD-SCOUT-1 arithmetic; DECONSOLE pixel share; post-defer card-bound) | I_Lim (setting) | `LARP_UPSCALER_SCALE=performance` or settings.ini `upscaler_mode = performance` | A/B one launch each, FG off, FRAME_RATE=60. Rows: NGX `Render Resolution: WxH`, `ms/frame` matched draws; `LARP_CARD_TIMES=1` arm for `layer: DLSS upscaling` + draws-by-target | softer (DLSS perf at 1440p UW). Community "blue shoreline" = ultra-perf, NOT perf (recommended-settings.md:58) |
| 3 | **RT effect quality** (rt_directional/local/dynamic/lod shadows, bvh_quality, reflection_quality, ssro_sample_count) | GUESS **-0.5 to -2 ms card** (RT resolve 0.843 + builds 0.459 + ray counts scale w/ quality; RT-GRAIN-1: title chooses counts) | I_Lim (settings.ini [untested]) | one at a time: `rt_local_shadows = medium`, `bvh_quality = medium`, `ssro_sample_count = 2` | A/B per setting, FG off. Rows: card-times RT program ms + `ms/frame`; OMM count line if OMM on | grainier shadows/reflections (RR denoises); ssro=1 "blocky sun shadows" (recommended-settings.md:58) |
| 4 | **Title denoisers off under RR** (`LARP_TITLE_DENOISERS=0`) | MEASURED **-0.6 ms card** (n0610-2den); frame NEUTRAL pre-defer (n0650) → re-test post-defer. DECONSOLE R2 targets 0.39 ms temporal passes | I_Lim (switch) | `LARP_TITLE_DENOISERS=0` (RR on; run.rs:557) | A/B post-defer, FG off. Rows: `ms/frame` matched draws + card-times `34fb51b8`/`8cb27ccf`/`1069ceb5`/`441c0b39` | n0610 sheets normal w/ RR; needs reflections/GI-heavy spot by eye (RT-GRAIN-1); GI flicker risk if RR doesn't cover probe GI (DECONSOLE R2) |
| 5 | **Shader translation switches** (`LARP_MESH_LOOP=1 LARP_XLATE_LOADS=dom LARP_F16_NATIVE=1`) | MEASURED **-1.1 ms card** (n0610-3shader; MatMul -0.39); frame neutral pre-defer → re-test post-defer. SHADER-2: per-program can be +27% SLOWER on pathological input → game effect U_Lim | I_Lim/U_Lim (switches in ck2/defer2, default off) | the three env lines (xcost.rs:196/233/215) | A/B post-defer. Rows: card-times per-program ms + `ms/frame`. First launch re-translates (~10 min, cache key) | F16 native = half precision → banding risk; SHADER-2 equivalence on=off for c89489af (planted differs); sheets owed |
| 6 | **Detail distance / cull** (object_detail_distance, grass_lod, small_cull_threshold, texture_distance_*, vehicle_hd_count) | GUESS **-0.5 to -2 ms card** (mesh G-buffer ~6.9 ms is the biggest item; fewer draws → less mesh/RT work) | I_Lim (settings.ini [untested]) | `object_detail_distance = 0.75`, `grass_lod = 0.75`, `small_cull_threshold = 1` (one at a time) | A/B, FG off. Rows: `draws/frame` + card-times mesh program ms + `ms/frame` | pop-in / shorter draw distance / sparser grass; user picture choice |
| 7 | **Volumetrics quality** (volumetrics_quality, volumetrics_lighting_quality, volumetrics_raymarch_resolution_unclamped) | GUESS **-0.3 to -1 ms card** (gather df3aef23 0.82-1.84 ms; DECONSOLE: no native route, settings only) | I_Lim (settings.ini [untested]) | `volumetrics_quality = medium` (Reset); `volumetrics_raymarch_resolution_unclamped = off` | A/B at foggy spot, FG off. Rows: card-times `df3aef23` + `ms/frame` | softer fog/light shafts; night waterfront has fog |
| 8 | **Driver Shader Cache Size → Unlimited/10GB+** (global NVCP, distinct from per-exe heap) | EXA #2512: default limit makes blob loads rebuild; **Unlimited cut pipeline hold 3:20→1:06**. Avg steady ~0; warm-up/load big. #3977: DXCache .nvph paging = multi-second freezes (p99) | I_Lim (driver global setting) | NVCP → Manage 3D Settings → Shader Cache Size → Unlimited (or 10 GB+) | boot pipeline-hold time + `warm manifest`/`shader cache:` lines; hitch count (STUTTER-1) | none |
| 9 | **Shader heap 512→2048 for RENAMED test exes** (crash fix, not avg) | CODE FAQ: 512 MiB default fills at ~2,200+ RT/compute pipelines → **0x887A0005 Device Removed** after loading. PLAY larp.exe already 2048 (profile matched); TEST defer2/ck2/etc = 512 (no profile match) | I_Lim (per-exe driver profile) | Admin: `<test exe> nv-profile --mb 2048`, OR name test exes `larp.exe` (matches global profile) | boot `nvidia shader heap:` line (512→2048); watch device-removal | none |
| 10 | **Reflex boost** (`LARP_REFLEX=boost`) | GUESS 0..-0.5 ms (holds max clock; card already 97-99% busy → clocks high). EXA: boost helps CPU-bound/latency, little when GPU-bound | I_Lim (setting) | `LARP_REFLEX=boost` (settings.rs:558; default on) | A/B. Rows: `ms/frame` + GPU clock (F9 overlay); power/heat cost | none |
| 11 | **RT OMM** (`LARP_RT_OMM=2`) | OMM-1..5; reduces alpha-test ray walks (foliage). GUESS -0.3..-1 ms at foliage spots. OMM-5 hang defects CLOSED in cb8848e; flicker risk at a0cc3b0 | I_Lim/U_Lim (switch; tier 1.2 + Agility 1.619+) | `LARP_RT_OMM=2` (default 0; mode 2 keeps every hit/reject) | A/B at foliage spot, DRED on. Rows: OMM count line + card-times + `ms/frame`; watch device removal | mode 1 differs for transparent; mode 2 safer; OMM-5 flicker; 30-frame sheet |
| 12 | **AMORTIZE fog/gi** (`LARP_AMORTIZE=fog,gi`) | MEASURED **INERT** (120-2 sec.4: 100% refused "outputs not fully seen", fog ~12,864 + gi ~1,650 candidates, 0 skipped). Group cost fog 0.74 + gi 0.87 ms; worth **≤0.8 ms even if admitted** (I_Lim, low value) | I_Lim (refusal rule: layer can't name fog/GI views; code change to relax = out of scope) | `LARP_AMORTIZE=fog,gi` (amortize.rs:485; default off) | one launch, read `amortize` admitted/refused line; if refused>0 it does nothing | temporal lag/ghosting if it ever engages |
| 13 | **FG 2x (play) vs off (test runs)** | FG adds card work (GUESS +1..2 ms base) but doubles displayed fps; NOT a base-ms win. Play heavy 24.3-27.2 ms includes FG | I_Lim (setting; trade-off) | play `frame_generation = 2x`; test runs force off (launch-test.ps1:14) | n/a (user play choice). For FPS-A1 16.67 ms no-FG goal, measure FG off | FG latency/ghosting; user preference |
| 14 | **Output resolution 3440x1440→2560x1440** | GUESS -0.5..-1.5 ms card (output-sized passes -25% width; render shrinks at fixed scale) | I_Lim (setting; changes window/aspect) | `LARP_RESOLUTION=2560x1440` (When::Start) | A/B at start. Rows: `resolution the title's output size` + `ms/frame` | letterbox/stretch on UW monitor; user display choice — likely NOT wanted |
| 15 | **Warm-up / cache knobs** (CACHE_KEY_STABLE, PER_SHADER, KEEP_WORLD_LOAD, QUAD_PREWARM, PIPELINE_WAIT_MS, WARM_MANIFEST, KEEP_DRAWN_PIPELINES; don't clear cache) | first-minutes hitches, not steady avg. KEEP_WORLD_LOAD avoids 1.6 s world-entry frame (doc:145). #2443: mesh-stage resident removed in-play waits in 32 GB test. Test cache cleared 11:07 (D71) → next test launch re-translates ~10 min | I_Lim (config) | keep `LARP_CACHE_KEY_STABLE=1` (default on); `LARP_KEEP_WORLD_LOAD=1`; `LARP_QUAD_PREWARM=1`; `LARP_PIPELINE_WAIT_MS=8`; `LARP_KEEP_DRAWN_PIPELINES=1` (default on); don't delete cache between runs | boot `shader cache:`/`warm manifest` lines; world-entry frame ms; in-play pipeline-wait count | quad prewarm costs RAM; **KEEP_GRAPHICS_PIPELINES OFF** (32 GB < 64 required) |
| 16 | **DirectStorage / streaming / VRAM** (DSTORAGE_STAGING_MB/WORKERS/CACHE_GB, stream_budget, texture_detail, card_budget) | avg ~0 unless pressure. PLAY VRAM MEASURED 12.6/14.7 GB (86%, ~2.1 GB headroom) → no eviction pressure at this spot. Staging 64-128 MB may cut NVMe streaming hitches | I_Lim (config) | `LARP_DSTORAGE_STAGING_MB=64` (default 32); workers default 12 @32 GB; CACHE_GB default 256; stream_budget default | `memory:`/`card memory` lines; hitch count (STUTTER-1) | texture_detail down = blurrier textures; only if VRAM fills |
| 17 | **Windows/driver OS** (HAGS, game mode, X3D core parking, power plan, ReBAR, XMP) | ReBAR already ON (GPU_UPLOAD logged). LARP_CORES default **Fast** binds to better cores (X3D V-Cache handled by LARP). Others avg small post-defer (card-bound); p99/CPU help. EXA sec.4 | I_Lim/U_Lim (OS config) | sec.4 (HAGS on/off A/B needs reboot; power "prefer max perf"; game mode on; XMP verified by advisor) | OS-level; `ms/frame` + framewaits; advisor RAM warning | none |

**Bottom line:** biggest config win for PLAY = #1 (defer-lists, -2 ms measured, already built; play exe lacks it). For the TEST/measured line post-defer, #2/#3/#4/#5/#6/#7 are the card-side levers to re-test now the card is the limit. #8/#9 are free driver fixes (warm-up + crash, not avg). #12 AMORTIZE is inert/low-value. #13 FG is a user trade-off. Everything else small.

## 1. Current configuration: TEST (Desktop\Larp) vs PLAY (Desktop\Larp131\Larp) — read-only diff

### 1.1 Builds (sha256 verified)
| copy | exe in use | sha256 | what it is |
|---|---|---|---|
| PLAY | `bin\larp.exe` (19,169,792 B, 12-09 21:25) | `3585248E…731885` | **rc3-combo fd625b3** (COMBO-1 sec.6): rc3-stack + RR + weather-progression + FRAME_RATE uncap + AMORTIZE + RT_COUNTS_VRAM ON. **No DEFER_LISTS, no CACHE_KEY_STABLE.** |
| PLAY | also larp-rc3-play.exe `B14F9C2D…`, larp-rc3-stack.exe `CE411F1A…`, larp-rc3-test1.exe `5A7BE57C…` | | not launched |
| TEST | `bin\larp.exe` (18,272,256 B) | `81B70B9E…` | weather-fix port (launch.ps1:49 "since 12-08"); NOT official rc2. Named larp.exe → matches global shader-heap profile (2048) |
| TEST | `bin\larp-backup-rc2.exe` | `947D7A2D…` | official v1.2.6-rc.2 (BUILD.txt) |
| TEST | `bin\larp-ck2.exe` | `7FAC6C27…` | cache-key2 = combo + CACHE_KEY_STABLE (NIGHT-N0610). Renamed → 512 heap |
| TEST | `bin\larp-defer2.exe` | `D8BEAED3…` | **c9f4408 feature build** (defer ON in launch-defer.ps1); accepted measured exe. Renamed → 512 heap |
| TEST | also larp-120.exe `6CBF3C6C…` | | experiment exes, renamed → 512 heap |

PLAY BUILD.txt (v1.3.1-rc.2 FULL) and TEST-BUILD.txt (rc3-test1) are stale labels: launched larp.exe = combo (sha matches COMBO-1). TEST BUILD.txt (v1.2.6-rc.2) ≠ larp.exe sha (weather port).

### 1.2 Launchers / env
| item | TEST | PLAY |
|---|---|---|
| launcher | `series-x.cmd`→`launch.ps1`; `series-x-defer.cmd`→`launch-defer.ps1` (defer2, `LARP_DEFER_LISTS=1` unless `DEFER_OFF=1`); experiment .cmd (omm/presetk/profile/stacks/weather/rain) + `launch-test.ps1` | `series-x.cmd`/`series-s.cmd`→`launch.ps1` (larp.exe) |
| base env (both) | clears LARP_*, sets CACHE_DIR/DATA_DIR/FRAME_RATE=60/DLSS_PATH/FSR_PATH/DS_TRIGGERS=1/PROMPTS=auto/TRAINER=1 | same |
| weather | `LARP_WEATHER_FIX=1` (launch.ps1:50) | `user.env`: WEATHER_FIX=1 + WEATHER_PROGRESSION=1 (wins) |
| defer | launch-defer.ps1:52 `LARP_DEFER_LISTS=1` | **absent** |
| FG during runs | launch-test.ps1:12-16 rewrites `frame_generation = off`, restores after (.bak-test) | not rewritten → **FG 2x ON** |
| user.env/ps1 | none | user.env (weather); user.ps1 absent; launch.ps1:63-96 reads them |
| options.ini | frame_rate=60, stream_budget=default | **identical** (hash) |
| controls.ini | identical (hash) | identical |
| game-dir.txt | `[game folder]` | identical |
| bin extras | **OptiScaler winmm.dll proxy (26 MB, nitec, FileVersion 10.0.0.1), ReShade.ini + ReShade64.dll.off (disabled), mods/ plugins/ profiles/ scripts/ vise (xinput1_4.dll.vise, vise_core.dll), shader-replace-omm/, D3D12/ dlss/ fsr/** | **D3D12/ dlss/ fsr/ shader-replace/ only** — no OptiScaler/winmm/ReShade/mods/vise |
| dlss models | nvngx_dlss 58,956,912 / dlssd 48,343,664 / dlssg 7,506,544 | **identical** |
| cache | cleared 12-10 11:07 (D71) → next test launch re-translates once | intact (12-07) |
| shader heap | larp.exe→2048 (profile match); **renamed exes→512 (no match)** | larp.exe→**2048** (play.log:7-8 profile "Larp (shader heap)" matched) |

**Suboptimal / notable:**
- PLAY misses -2 ms defer (#1) + stable cache key (but play exe fixed → cache warm).
- TEST renamed exes (defer2/ck2/mesh/120/async) miss the global "Larp (shader heap)" profile → **512 MiB → 0x887A0005 device-removal risk** after loading ~2,200+ RT/compute pipelines (FAQ/troubleshooting CODE). All measured runs carried this risk (survived). Fix #9.
- TEST runs go through **OptiScaler winmm proxy** on present (ECL-1 sec.1: `Host::present → OptiScaler/FSR in WINMM`); PLAY does not. OptiScaler.ini: Dx12Upscaler=auto, FGInput/FGOutput=auto, RenderPresetOverride=auto, Enabled=auto → pass-through (no forced preset, avoids shimmer), but proxy adds present-path work. **Confound for A/B:** measured test numbers include OptiScaler; play doesn't.
- Neither sets the global driver **Shader Cache Size** (#8) — distinct from the per-exe heap.
- `sync_interval = 2` = title's own default (log:1841); with cap 60 it doesn't set rate (settings.rs:721-730). Present pacing → STUTTER-1.
- Advisor checks XMP/EXPO RAM speed (advisor.rs:2, SMBIOS Type 17); no RAM warning seen in logs → RAM likely at rated (verify).

### 1.3 settings.ini (data\7952987A\) — F10 picture config
Diff TEST vs PLAY = **2 lines only**: TEST `motion_blur = off`, `timecycle_quality = default`; PLAY `motion_blur = default` (title on), `timecycle_quality = medium`.
Shared: resolution 3440x1440, upscaler dlss, upscaler_mode balanced, ray_reconstruction **on**, upscaler_sharpening 0.3, hud_placement screen edges, frame_generation 2x (PLAY live; TEST off during runs), frame_generator default (DLSS), reflex default (on), texture_detail full, nvapi_cvv off, sync_interval 2, first_person off, rest default.
Boot (g1155-gb1.log:126): "10 of 115 options set"; :1841 "resolution 3440x1440 (the title's 3840x2160), frame_rate 60 (the title's 30), motion_blur off (the title's on), sync_interval 2 (the title's 2)"; NGX :1878 "Render Resolution: 2000x832, Display 3440x1440, Quality: 1".

### 1.4 PLAY copy actual performance (MEASURED, play.log 12-10 01:38-01:39, user playing, FG 2x + Reflex on + combo, no defer)
| scene | draws | fps | ms/frame | preparing | VRAM |
|---|---|---|---|---|---|
| menu/light | ~1,700 | 60.0 | 16.7 (cap binding) | 1.7-1.8 | 12,628/14,761 MB |
| heavy | 6,284 | 41.1 | 24.3 | 5.0 | 12,644/14,761 |
| heavier | 8,058 | 36.7 | 27.2 | 6.5 | 12,640/14,765 |
Reflex toggled by user during session (default→off→on→boost→on→boost→default; final on, boost=false, play.log:44-49/130). FG 2x on (:38/138). Shader heap 2048 (:7-8). VRAM 86% (~2.1 GB headroom) → no eviction pressure. **Play heavy-scene preparing 5.0-6.5 ms vs test-defer ~4.0-4.6** → defer saves ~1-2 ms preparing; play frame gap vs test also FG-on + scene/draws.

## 2. Full switch / setting table (every Larp knob that can change frame time)
Defaults + read sites from c9f4408 (Select-String extraction + docs/environment-variables.md). "measured?" cites run/note. Input/UX/test-only compact at end.

### 2.1 Picture / output / upscaler / FG / Reflex (settings.ini [picture] + env)
| key / env | default | what (file:line) | when | measured? |
|---|---|---|---|---|
| resolution / LARP_RESOLUTION | title 3840x2160; set 3440x1440 | output size, window+backbuffers once (settings.rs:342-365) | Start | log:127/1841 |
| frame_rate / LARP_FRAME_RATE | unset=title 30; launcher 60; uncap/1..1000 | cap + game-clock least step; larp clock floor (settings.rs:367-378; pacing.rs:82; hle settings.rs:1148) | Now | log:1840/2220; 120-1/2 |
| upscaler / LARP_UPSCALER | unset=DLSS where ready else FSR; set dlss | answers title upscaler; off=title's own 2/3 (settings.rs:380-388; dlss.rs:62) | Reset | CARD-SCOUT renderer 6→7 |
| upscaler_mode / LARP_UPSCALER_SCALE | **performance 0.5**; set balanced 0.58 | render fraction, 16px grid (settings.rs:390-405) | Reset | NGX 2000x832; #2 |
| upscaler_sharpening / LARP_SHARPENING | off; set 0.3 | NIS under DLSS / FSR own (settings.rs:407-427) | Now | — |
| ray_reconstruction / LARP_RR | off; set **on** | DLSS RR denoise replaces title spatial filters, needs dlssd (settings.rs:449-457; rr.rs:61) | Start | RT-GRAIN-1; DECONSOLE 2.43 ms layer |
| LARP_RR_PRESET | f | RR render preset (rr.rs:91) | launch | COMBO-1; DECONSOLE preset F |
| LARP_RR_HIT/_REACTIVE/_TRANSLATION | 1/1/1 | RR inputs (rr.rs:460, convert.rs:27, rr.rs:340) | launch | COMBO-1 |
| LARP_TITLE_DENOISERS | auto (RR on→spatial patched); 0=off | title spatial+temporal denoisers (run.rs:557) | Start | **n0610-2den -0.6 card; n0650 neutral** (#4) |
| frame_generation / LARP_FRAME_GENERATION | off; play 2x, test off | 0..5 generated per title frame (settings.rs:531-539) | Now | launch-test.ps1; play.log:38 |
| frame_generator / LARP_FRAME_GENERATOR | unset=DLSS else FSR | dlss/fsr/mvfg/ditto (settings.rs:541-549) | Now | log:1835-1838 |
| reflex / LARP_REFLEX | **on**; boost=max clock | driver low-latency pre-tick (settings.rs:551-559) | Now | ECL-1 sleep 10-13 ms; play.log:130 |
| LARP_REFLEX_SLEEP | 1 | skip pre-tick Reflex sleep (reflex.rs:375); latency↔overlap, native Win untested | launch | doc:94 |
| texture_detail / LARP_TEXTURE_DETAIL | full | textures 1-2 levels coarser (settings.rs:561-569) | Now | VRAM 86% → not needed |
| nvapi_cvv / LARP_CVV | off | CPU-visible VRAM when no GPU_UPLOAD (settings.rs:571-579; nvapi.rs:100); 5080+24H2 has it → off | Start | — |
| hdr / LARP_HDR | off | HDR10 (settings.rs:483-491; hdr.rs:114) | Start | — |
| exposure / LARP_EXPOSURE | 0 EV | live brightness (settings.rs:459-481) | Now | — |
| scaling_mode | default | title render fraction when upscaler off (settings.rs:635-656, 0x594) | Reset | — |
| taa | default | title TAA; under DLSS/FSR runs FidelityFX path (settings.rs:658-667, 0x4CC) | Reset | CARD-SCOUT |
| motion_blur | title on; TEST off, PLAY default | 0x56C (settings.rs:669-678) | Reset | log:1841 |
| motion_blur_limit/_scale | 16/1 | 0x570/0x574 (settings.rs:680-700) | Now | — |
| sync_interval | 2 (title's) | vSync; rate only when cap 0 (settings.rs:721-730, 0x664) | Reset | log:1841 |
| gamma | 15 | 0x490 (settings.rs:702-719) | Now | — |
| LARP_DLSS_PRESET | M | NGX render preset, all modes (dlss.rs:911) | Start | log:1827; EXA DLSS4 |
| LARP_DLSS_JITTER | (dlss.rs:1047) | jitter override | launch | — |
| LARP_FG_BACKEND | ngx (auto streamline if unlocker+SL) | DLSS-G backend (slfg.rs:80; mods.rs:235/315) | launch | FRAME-GENERATION.md |
| LARP_FG_HUDLESS/_FG_PACE_MADE | on/on | FG excludes UI / paces from generated (hudless.rs:50; dlssfg.rs:2452) | launch | doc:83-84 |
| LARP_MFG_UNLOCKER/_DLL | 0 (auto-detects winmm.dll in exe dir) | 2x-6x on 40/50; external unlocker (mfg.rs:78/89) | launch | test winmm=OptiScaler (auto) |
| LARP_SL_BUFFERS/_SLFG_NO_CAMERA/_STREAMLINE_* | 4/0/verify on | Streamline knobs (slfg.rs:194/201/277/289; dlssfg.rs:2631) | launch | — |
| LARP_NO_TEARING | off | disables ALLOW_TEARING (host.rs:17526/18807) | launch | pacing |
| LARP_DISPLAY_MODE | windowed | borderless (host.rs:17625) | Start | pacing |
| LARP_BORDERLESS_COMPOSED/_EXACT | off (composed also if NO_TEARING/oversized) | flip variants (host.rs:18808/18810) | launch | pacing |
| LARP_STRETCH | 0 | stretch vs letterbox (planes.rs:335) | Now | — |
| LARP_NATIVE_OUTPUT/_NATIVE_SIZE | precedence over RESOLUTION (hle settings.rs:246) | native UW | Start | — |
| LARP_DLSS_PATH/_FSR_PATH/_DITTOSR_PATH | launcher bin\dlss / bin\fsr / dittosr beside exe | model folders (dlss.rs:844; fsr; slfg.rs:214) | launch | log:1827-1828 |
| LARP_FSR_AUTO_EXPOSURE/_PRE_EXPOSURE | title/FSR default | FSR-only exposure overrides (fsr.rs:122/136); ignored by DLSS | launch | doc:194-195 (AMD) |
| LARP_RR_CAMERA/_RR_PROBE(_DIR)/_DLSS_LOG | (rr.rs:336; gbuffer.rs:136/146; dlss.rs:986) | RR camera/probe dumps, NGX log | launch/diag | — |
| hud_placement/hud_scale | centered/100%; set screen edges | radar (settings.rs:429-447) | Now | — |
| first_person / LARP_FIRST_PERSON | off | title FP (settings.rs:581-589) | Now | — |
| vignette/film_grain/lens_flares | on | title screen fx, no env (settings.rs:594-623) | Now | — |
| fov_* | title's | per-view FOV (settings.rs:590-593) | Now | — |
| weather_fix / LARP_WEATHER_FIX | off; both 1 | rc3 stuck-weather hook (settings.rs:625-633) | Start | user.env |
| LARP_WEATHER_PROGRESSION | off; play 1 | combo 11-site port (weather.rs:1107) | Start | COMBO-1 sec.2 |

### 2.2 Title graphics quality ([untested] settings.ini; title reads, host effect not fully known)
All `default` both copies unless noted. QUALITY=low/medium/high/ultra. Sites settings.rs:731-811 (offsets). Reset=renderer remade; Now=live. **No per-setting ms measurement on our rig (U_Lim)**; ranked by GUESS from census.
- Shadows: directional_shadow_quality(0x4a0,R), local_shadow_quality(0x4b8,R), shadow_soft_shadows(0x5ac,R), shadow_alpha_shadow_quality(0x59c), shadow_grass_shadows(0x5a4), shadow_long_shadows(0x5a8), shadow_particle_shadows(0x5a9), shadow_alpha_tinted_shadows(0x5a0), directional_screen_space_shadow_quality(0x50c,F32 0-3), world_height_shadow_quality(0x614).
- RT: rt_directional_shadows(0x588), rt_local_shadows(0x58c), rt_lod_light_shadows(0x590,B), rt_dynamic_shadows(0x591,B), bvh_quality(0x4f8). → #3.
- Lighting/GI: global_illumination_quality(0x4a8,R), lighting_quality(0x4b4), subsurface_scatter_quality(0x4c8,R), alpha_transmission(0x4f4).
- Reflections/water: reflection_quality(0x4c4,R), mirror_quality(0x4bc,R), ssro_sample_count(0x5b8,1/2/4/8), water_quality(0x4dc), water_lighting_quality(0x5ec,R), water_reflection_res_x/y(0x5f0/0x5f4), water_reflection_ssr(0x5f8), water_simulation_quality(0x604,R), water_surface_wave_sim_quality(0x608), water_tessellation_quality(0x60c).
- Volumetrics: volumetrics_quality(0x4d8), volumetrics_lighting_quality(0x5e0,R), volumetrics_raymarch_resolution_unclamped(0x5e8,B,R). → #7.
- Geometry/detail: tessellation(0x4d0), tree_quality(0x5c8), tree_tessellation_enabled(0x5cc), imposter_quality(0x5d0), grass_lod(0x518,F32), object_detail_distance(0x524,F32), small_cull_threshold(0x55c,F32), vehicle_lod_bias(0x5d4), vehicle_hd_count(0x5dc), deepsurface_quality(0x508,R), fur_display_quality(0x514), hair_simulation_quality(0x520), hair_gpu_memory_budget(0x51c), pom_quality(0x584), decal_quality(0x500), particle_quality(0x4c0). → #6.
- Textures/streaming: texture_quality(0x4d4), texture_streaming_quality(0x564), texture_upgrades_a_frame(0x560), texture_distance_*(0x528-0x558), decoration_texture_shift(0x504,R), texture_level_bias(0x620), people/vehicle/weapon_texture_limit(0x57c/0x5d8/0x610).
- Queues/shading: async_compute_enabled(0x4f0,B), transfer_queues_enabled(0x5c4,B), vrs_enabled(0x619,B), map_msaa(0x618,B).
- timecycle_quality(0x61c; PLAY medium, TEST default). desired_fps(0x49c,no reader), graphics_quality_preset(0x4ac,no reader), sharpen_intensity(0x5b4,no reader).

### 2.3 Shader / pipeline cache & warm-up
| switch | default | read site | what | measured? |
|---|---|---|---|---|
| LARP_CACHE_KEY_STABLE | **on** (0/off=old) | shader_cache.rs:184-199 | translator code identity in key → test-only rebuild doesn't re-translate | CACHE-KEY-2; ck2 |
| LARP_CACHE_KEY_PER_SHADER | Global(0); 1=PerProgram, check | shader_cache.rs:68-85 | per-program key: switch enters only where it changes that program | CACHE-KEY-1 |
| LARP_CACHE_KEY_BOOK/_JOBS/_LIMIT | test-only | emit/cache_key_tests.rs | offline key book | — |
| LARP_WARM_MANIFEST | on; verify | manifest.rs:155 | skip pipeline whose blob already on disk | doc:138 |
| LARP_PIPELINE_BLOBS | 1 | blobs.rs:225 | keep compiled pipelines on disk | doc:137 |
| LARP_PIPELINE_BLOBS_MEMORY_MB | 1024 | blobs.rs:135 | in-mem cap when no disk folder | doc:142 |
| LARP_PIPELINE_CACHE_DIR | unset | run.rs:327/330; config.rs:64 | pipeline folder override | — |
| LARP_KEEP_DRAWN_PIPELINES | **on** | make.rs:448 | keep drawn pipelines resident (pauses <4 GiB headroom) | doc:146; #2443 |
| LARP_KEEP_GRAPHICS_PIPELINES | off (64 GB+ only) | run.rs:41 | keep warmed in RAM; **32 GB → OFF** | doc:147 |
| LARP_KEEP_WORLD_LOAD | off | make.rs:1399 | keep world-load pipelines → avoids 1.6 s world-entry frame | doc:145 |
| LARP_QUAD_PREWARM | off | make.rs:1525 | prewarm quad mask variants (fade-in) | doc:132 |
| LARP_QUAD_VARIANT_WAIT | off | make.rs:723 | draw waits for variant vs base fallback | doc:144 |
| LARP_PIPELINE_WAIT_MS | 0 | make.rs:741 | per-frame wait budget kills compile hitches | doc:143 |
| LARP_PRELOAD | 0 | make.rs:447/1700 | preload run then exit | doc:131 |
| LARP_PRELOAD_THREADS/_CPU | 75% logical, RAM-capped (32 GB→12) | make.rs:2008/2009 | compile workers | doc:129 |
| LARP_PIPELINE_HOLD_PRIORITY | below | make.rs:2179 | menu-hold worker priority (+3% one pair) | doc:130 |
| LARP_PRELOAD_FLUSH_S | 120 | make.rs:2553 | blob writer wait | doc:131 |
| LARP_WORKER_STACK_MB | 64 Wine/Rust default | make.rs:2091 | worker stack | doc:133 |
| LARP_SHADER_REPLACE | bin\shader-replace | shader_replace.rs:306/352 | replacement folder; 0=translated | DECONSOLE E3 |
| LARP_NVIDIA_SHADOW_REPLACE | auto (Blackwell 616-620.99→-Od) | shader_replace.rs:1002 | 191ecaed CS_ShadowRenderTiledCascades -O3/-Od | doc:178; #1265 ptxas OOM |
| LARP_SHADER_OPT | all passes | emit/mod.rs:205 | cleanup bitmask | doc:172 |
| LARP_HOST_FLOAT | 0 | emit/lower.rs:2306 | NVIDIA float fast-paths; cache-isolated | doc:179 |
| LARP_MESH_LOOP | **off** | xcost.rs:196 | mesh loop form | **n0610-3shader -1.1 card**; SHADER-2 per-program U_Lim (#5) |
| LARP_XLATE_LOADS | wide (dom opt-in) | xcost.rs:233 | load passes | n0610-3shader (#5) |
| LARP_F16_NATIVE | bits (1=native,2=add) | xcost.rs:215 | half-precision form | n0610-3shader (#5); precision risk |
| LARP_LEGACY_MUL_PROVE | off | xcost.rs:224 | legacy mul prove | — |
| LARP_MESH_EDGE_FLAGS | off | emit/mod.rs:950 | 9-bit index+edge | doc:175 |
| LARP_SHADER_LOOP_LIMIT | per-stage (128px/256vtx/4096cs) | emit/mod.rs:160 | loop limit | doc:173 |
| LARP_SHADER_SAVE/_NAMES | (pipeline.rs:167; cardzones.rs:1144) | dump | diag |
| LARP_LEAVE_OUT | unset | make.rs:2512 | skip pipelines by hash | doc:127 |
| LARP_SKIP_PIPELINES | (pipeline.rs:712) | skip creation | diag |
| LARP_AMD_GLASS_PREPASS | 0 | make.rs:2527 | AMD glass keep | AMD-only |
| LARP_BCPACK_OLD_BC7 | (bcpack.rs:286) | old BC7 | formats |
| LARP_DESCRIPTION_CODE/_X/_X1 | manifest internals | manifest.rs:426/602/660 | cache-key components | — |

### 2.4 Memory routes / residency / VRAM
| switch | default | read site | what | measured? |
|---|---|---|---|---|
| LARP_RT_COUNTS_VRAM | **on** | memcard.rs:57 | RT counts in mapped card mem (GPU_UPLOAD+UAV) vs system | **b1910 1.50→0.147 (-1.35)** COMBO/MEM-CARD |
| LARP_FEED_DIRECT | 0 (1/2) | heapfeed.rs switch::on | fed heap straight to mapped card mem; 1=no unfinished reader+no queued copy (CP-A25), 2=title ordering | b1910 confounded w/ COALESCE; MEM-CARD-2 |
| LARP_HEAP_COALESCE | 0 | memcard.rs (ck2:93) | join fed-heap copies ≤4 KiB gaps | **user 12-09 "stays off"**; ECL-1 R1a |
| LARP_RT_POSITIONS_MB | (rt.rs:116) | positions pool | RT |
| LARP_RT_OMM/_LEVEL/_MB/_BAKE_PRIMS | 0/3/384/8192 | omm/mod.rs:207 | opacity micromaps DXR 1.2 | OMM-1..5; **OMM-5 hang closed cb8848e** (#11) |
| LARP_RESIDENCY_PRIORITY | on | residency.rs:102 | tiered WDDM priorities | doc:189 |
| LARP_RESIDENCY_ALIAS_POOL | on | residency.rs:127 | alias pool HIGH <10 GiB (5080 16 GiB→no effect) | doc:190 |
| LARP_OWNERLESS_VIEWS | 1048576 | descriptor.rs:815 | cap orphan views (leak→frame doubles) | doc:181 |
| LARP_KEPT_MIPS_MB | card/24 bounded 128-512 | mips.rs:1759 | unused mip ceiling | doc:182 |
| LARP_HOST_RAM_FLOOR_MB | 768 | host.rs:1191 | min free RAM for card shadow copy | doc:157 |
| LARP_MEMORY_ORPHANS | 0 | memory.rs:162 | release freed host copies idle 8 frames (#468) | doc:156 |
| LARP_ALIAS_SHARE/_ALIAS_POOL_DUMP | (cardmem.rs:264; regions.rs:1032) | alias share/dump | diag |
| LARP_VIEW_LIMIT/_VIEW_HEAP_SIZE | (main.rs:261) | view table sizing | — |
| LARP_TITLE_MEMORY | process | hle xmem.rs:232 | working-set told to title | doc:123 |
| LARP_GUARD_HOT | 0 (Win) | watch.rs:582 | re-write guard window (Wine) | doc:134 |
| LARP_WINE_NO_SPARSE/_RT_WHOLE | 0/0 | sparse.rs:222/236 | whole vs tiled (Wine/capture) | doc:135/162 |
| LARP_BYTE_VIEWS | on (0=by-element) | byteviews.rs:73 | byte-offset SRVs | doc:171 |
| stream_budget (--stream-budget) | default (~1/3 card) | options.ini; run.rs | streamed MB cap | recommended-settings.md |
| card_budget (--card-budget) | default | run.rs | layer GPU budget cap | doc:11 |

### 2.5 CPU threads / queues / scheduling / submit
| switch | default | read site | what | measured? |
|---|---|---|---|---|
| LARP_DEFER_LISTS | **0** (1/auto) | list/thin.rs:75 | translate on larp threads, off title record workers | **f0950/g1155 -2.05** (#1) |
| LARP_ASYNC_SUBMIT/_EARLY_COPY_FLUSH | off (async branch 683366f, NOT c9f4408) | queue/behind port | submit off title thread | **h1230 ~0 over defer** (ECL-1 R2) |
| LARP_OPT_SKIP_UNTOUCHED_LISTS/_OPT_LIST_REUSE | on | perf_flags/queue | skip unchanged / reuse | ECL-1 (on ck2) |
| LARP_OPT_RELEASE_HELD | on | queue.rs | try_lock release_held + reaper | doc:188 |
| LARP_OPT_COPY_BATCH | on | perf_flags.rs:35 | unify copies, one list7 barrier | doc:184 |
| LARP_OPT_VIEW_MIRROR | on | perf_flags.rs:41 | skip redundant null_for/WC flush | doc:186 |
| LARP_FAST_HEAP_TABLES | on | perf_flags.rs:29 | (list.id,heaps) cache | doc:183 |
| LARP_DESCRIPTOR_STRIPES | 0 (1/2 exp) | descriptor/host.rs:525 | lock striping | doc:185 |
| LARP_TEXTURE_AT_CACHE | 0 | resource.rs:3335 | texture_at lookup cache (Win no consistent 1% low gain) | doc:196 |
| LARP_COPY_MEMO | 0 | descriptor/host.rs:2736 | shadow::find memo (Linux tested) | doc:197 |
| LARP_ONE_QUEUE | off (parse_one_queue) | queues.rs:100 | 1=compute submissions on graphics queue | — |
| LARP_WRITERS | off (=="1") | writers.rs:120 | **diagnostic root-view observer**, NOT thread count | — |
| LARP_SUBRENDER_WORKERS | BUILT (raise to most) | subrender.rs:625 | subrender recording threads | — |
| LARP_CORES | **Fast** (title/free) | hle placement.rs:244 | Fast=bind host's better cores (X3D V-Cache); title=pass mask; free=unbind | parse_mode |
| LARP_XMA_PRIORITY/_XMA_STREAMS | (audio.rs:1247; xma.rs:2330) | audio priority/streams | audio |
| LARP_WAIT_SPIN_US | 0 | hle waits.rs:60 | spin before block | doc:150 |
| LARP_AUDIO_LOCK | off | hle audio.rs:241 | lock APU pages (long session) | doc:192 |
| LARP_DSP_REVERB | 1 | hle dsp.rs:56 | CPU convolution reverb (0=bypass) | doc:112 |
| LARP_GPU_TIMING | 0 | host.rs:4162/19346 | 1=late submission OFF (slower) | doc:155; diag cost |
| LARP_OCC_* | test-only | emit/occ_tests.rs | occlusion offline harness | not runtime |

### 2.6 DirectStorage / streaming
| switch | default | read site | what |
|---|---|---|---|
| LARP_DSTORAGE_WORKERS | logical, RAM-capped (32 GB→12) | hle dstorage.rs:610 | decompression workers (doc:151) |
| LARP_DSTORAGE_STAGING_MB | 32 | dstorage.rs:237 | staging MiB for NVMe (doc:152) |
| LARP_DSTORAGE_CACHE_GB | **256** (DEFAULT_CAP_GB) | store.rs:182 | decoded-results cache cap across runs |
| LARP_DSTORAGE_CACHE_CHECK | (store.rs:46) | cache check | diag |
| LARP_STREAMED_FINAL_CHECK/_WCHEAP_FINAL_CHECK/_KEPT_CHECK/_HEAP_CHECK | various | final/check diagnostics | diag |

### 2.7 Diagnostics / capture (COST frame time — keep OFF for averages)
| switch | default | read site | cost |
|---|---|---|---|
| LARP_CARD_TIMES/_ALL/_TOP | off/off/40 | cardzones.rs:127/1075/1076; host.rs:15726 | **~+2 ms frame** n0610 (24.0 vs 22.0); ~0.9 ms read-backs (DECONSOLE sec.0.3) |
| LARP_GPU_TIMING | 0 | host.rs:4162 | late-submission off = slower |
| LARP_PIX/_PIX_MARKERS | 0/auto | pix/mod.rs:285/86 | PIX capture |
| LARP_D3D12_DEBUG/_GBV/_DRED/_NAME_OBJECTS | 0 | host.rs:1306/1313/4137/4222 | debug layer/validation/DRED/names |
| LARP_TRACY_FINE/_WAIT | off | larp-tracy/lib.rs:82/55 | Tracy zones |
| LARP_STACKS/_STACKS_AT_KILL | 0 | loader stacks.rs:36; crash.rs:399 | stack sampling |
| LARP_RECORD*/_CAPTURE*/_DUMP*/_EMIT_DUMP/_LIST_BENCH_*/_EQUIV_*/_TEST_* | off | passrec/capture/etc. | recording/test harnesses |
| LARP_PERF_OVERLAY | off | overlay/perf.rs:49 | F9 panel (small) |
| LARP_SESSION_WATCH | on | sessionwatch.rs:376 | once-a-minute (negligible) |
| LARP_LOG/_LOG_FILE | info | core/logging.rs:64 | debug levels cost (n0345 stall risk) |
| LARP_NO_ADVISOR | 0 | advisor.rs:12 | silence heap/XMP warnings |
| LARP_AGILITY | unset (bundled 1.620) | agility.rs:40 | 0=Windows runtime |
| LARP_AFTERMATH/_PATH | off | aftermath.rs:118/166 | Aftermath |
| LARP_STALL_S/_ASK_WHY/_WATCH_PICKS/_NOTE_BUFFERS | off | stall.rs:244/askwhy.rs:163/pickwatch.rs:75/host.rs:1320 | diag |
| LARP_TITLE_WATCHDOG | unset | run.rs:1068 | 0=disable 30 s watchdog |
| LARP_ALLOW_NO_RT | off | host.rs:2925 | start without DXR (stalls/crash) |

### 2.8 Input / UX / mods / misc (no average-frame effect; completeness)
LARP_CONTROLS(_INI), _MOUSE_SENS/_INVERT_Y/_CAMERA(_SENS), _WHEEL_SCROLL_INVERT, _MAP_MOUSE/_WHEEL_INVERT/_DRAG_INVERT/_DRAG_SENS, _VEHICLE_AUTO_CENTER, _KEYBOARD_DRIVING, _WALK_KEY/_SCALE, _LMB_MELEE, _ADS_SENS, _STICK_DRAG_RANGE, _FLIGHT_MOUSE, _PROMPTS, _DS_TRIGGERS/_STRENGTH/_RUMBLE/_LIGHTBAR/_TOUCHPAD/_HAPTICS/_GAIN_DB/_LOG/_PAD_EFFECTS_LOG/_PAD_SECONDS/_DUALSENSE, _SDL_PATH, _INPUT_SCRIPT, _SKIP_INTRO/_SKIP_BINK (load-time), _TRAINER, _HOST_NAME, _NO_MODS, _MFG_UNLOCKER_DLL, _LANGUAGE, _DARK_TITLE, _IME_DETACH, _HUD_PLACEMENT/_SCALE, _PANEL_*, _MENU_SHOT, _EXPERIMENTAL_VIRTUAL_HUD, _FIRST_PERSON, _WARP/_HOST_NVIDIA/_HOST_MAX_WAVE (CLI translate), _DXIL, _BUILD/_COMMIT/_COMMIT_BUILT, _RELAUNCHED_FROM. Sites: hle gameinput/*, modules/*, overlay/*, apps/larp/src/*. Negligible per-frame.

## 3. Log rows that answer each experiment (g1155-gb1.log format)
- Frame: `larp_gpu::host: N fps, X ms/frame (Y ms preparing: copies …; Z ms on the GPU; W ms copying back …), D draws/frame; dropped per frame: …` (5 s).
- Settings: `settings …: N of 115 options set: …` (boot); `the title's first settings apply: ours put in: …`.
- Output/render: `resolution the title's output size this run: …`; NGX `Render Resolution: WxH, Display …, Quality: …`.
- Card busy by kind/target/program: `LARP_CARD_TIMES=1` (+`_ALL=1`) → cardzones report near frame line (costs ~2 ms; compare card busy, not frame). `layer: DLSS upscaling 2.43`, mesh/RT/volumetric program rows.
- Card clock split (ours-idle vs title-not-submitted): `LARP_LOG=info,larp_gpu::host=debug` → host.rs:2248 (ECL-1 sec.5).
- Shader heap: `nvidia shader heap: … MiB` + `[advisor] … nv-profile --mb 2048`.
- Cache: `shader cache: … (LARP_CACHE_KEY_STABLE …)`, warm-manifest lines.
- Reflex/pacing: `larp_gpu::reflex: … boost=false`; framewaits lines (ECL-1: slept 10-13 ms n0610, 0 n0650).
- VRAM: `card memory, the system's count: the card's own in use … MB of a budget of … MB`.
- AMORTIZE: `amortize (…) candidates = run + skipped + refused + unaccounted 0`.

## 4. Driver / OS candidates (EXA + CODE)
| candidate | evidence | expected | action | label |
|---|---|---|---|---|
| **Per-exe shader heap 0x001ABC0F** | CODE setup-and-quickstart.md:48-62 / troubleshooting:23: 512 MiB default fills at ~2,200+ RT/compute pipelines → **0x887A0005 Device Removed** after loading. advisor.rs:1 checks <1024. PLAY larp.exe=2048 (profile match); TEST renamed exes=512 | crash fix, avg ~0 | Admin `<exe> nv-profile --mb 2048` (16 GB+) / 1024 (8 GB); or name test exes larp.exe | I_Lim (#9) |
| **Global driver Shader Cache Size** | EXA larpcity/larp#2512: default DX12 shader-cache limit makes blob loads rebuild; **Unlimited cut pipeline hold 3:20→1:06**. #3977: DXCache .nvph paging = multi-second freezes (p99). Distinct from per-exe heap | warm-up/load big; avg steady ~0 | NVCP → Manage 3D Settings → Shader Cache Size → Unlimited (or 10 GB+) | I_Lim (#8) |
| **ReBAR / GPU_UPLOAD** | CODE: RT_COUNTS_VRAM/scratch route logged GPU_UPLOAD → ReBAR already ON | required for card-mapped routes; no action | verify BIOS ReBAR on (already) | H_Lim if off (no GPU_UPLOAD) |
| **XMP/EXPO RAM speed** | CODE advisor.rs:2 SMBIOS Type 17 configured vs rated; no warning in logs → likely at rated | CPU/memory bandwidth; post-defer card-bound → small | verify advisor silent; BIOS XMP on | I_Lim |
| **HAGS** | EXA DX devblog / BabelTechReviews (26 games, Win11 RTX 3080) / GamersNexus: offloads scheduling to GPU processor; benefit varies, some regress; interacts w/ WDDM residency (LARP_RESIDENCY_PRIORITY) | avg small/U_Lim; latency/p99 maybe | A/B on/off (reboot); keep on if no regression | I_Lim/U_Lim |
| **Power mode "Prefer max performance"** | EXA Reflex/boost articles: holds clocks; Reflex boost already per-frame | avg small GPU-bound (clocks high) | NVCP power management prefer max perf (or let Reflex boost) | I_Lim |
| **Windows Game Mode / X3D core parking** | EXA Vectree/AMD forum: 9950X3D dual-CCD, 3D V-Cache Performance Optimizer driver + Windows core parking schedule threads to V-Cache CCD. CODE LARP_CORES default **Fast** binds host's better cores itself | avg small post-defer; LARP already binds | Game Mode on; verify AMD optimizer driver installed; LARP_CORES=Fast (default) | I_Lim/U_Lim |
| **DLSS 4 transformer preset M on Blackwell** | EXA TechPowerUp RTX 5080 DLSS4 review / Digital Foundry DLSS4 interview; DECONSOLE-1 sec.4 cites TechPowerUp DLSS 4.5 RR review: **no meaningful RR cost over earlier model on RTX 5090**. DLSS layer 2.43 ms total (MEASURED) | preset M acceptable on 5080; lever is render size not preset | keep M (quality); #2 render size for ms | U_Lim exact preset ms |
| **Reflex boost** | EXA NVIDIA Reflex platform / igorslab / kkthnx: boost holds max clock, helps CPU-bound/latency; little when GPU-bound | 0..-0.5 ms (#10) | LARP_REFLEX=boost A/B | I_Lim |

## 5. Sources (which answered what)
- **graphify-notes** (query: Larp frame time settings DLSS upscaler measured): pointed to DLSS-X-1, LIVE-RES-2/3/FIX-2, LARP-CARD-SCOUT-1, MAX-DLSS-3, ARCH-PARKED-1. Used to avoid re-judging.
- **graphify-larp** (query: LARP_ env switches settings read sites; graph=larp-rc2, older): located config.rs/settings.rs/host.rs SWITCHES; every line verified in c9f4408 by Select-String (graph is a snapshot).
- **Source c9f4408**: docs/environment-variables.md (canonical, 203 long lines), docs/recommended-settings.md (community table+advisor), docs/faq.md + setup-and-quickstart.md + troubleshooting-and-crashes.md (shader heap crash fix), apps/larp/src/advisor.rs (heap+XMP checks), crates/larp-game/src/settings.rs (SETTINGS+offsets), larp-core/config.rs, emit/xcost.rs, shader_cache.rs, placement.rs, store.rs, queues.rs, writers.rs, subrender.rs, host.rs + read-site extraction (sec.2 file:line).
- **Logs**: TEST g1155-gb1.log (boot settings, heap 512, advisor 2048, render 2000x832, frame format); PLAY play.log (heap 2048 profile, FG 2x, reflex toggles, frame 16.7/24.3/27.2, VRAM 12.6/14.7). n0610/n0650/f0950/h1230 via NIGHT-N0610+ECL-1+board.
- **Notes read**: LARP-ECL-1 (sec.0-1 mandatory), LARP-CARD-SCOUT-1, LARP-RC3-PLAY-1, LARP-RC3-COMBO-1, LARP-NIGHT-N0610, LARP-120-2 (AMORTIZE inert, uncap), LARP-DECONSOLE-1 (card budget, RR 2.43, R1-R8), LARP-OMM-5 (hang closed cb8848e), LARP-SHADER-2 (MESH_LOOP per-program U_Lim), LARP-RT-GRAIN-1 (title chooses counts/denoisers), LARP-MEM-CARD-2 (FEED_DIRECT/COALESCE), LARP-REF-1 (Larp vs ours copies), LARP-PORT-QOL-1 (freecam/control, not perf), LARP-CACHE-KEY-2 (stable key default on). Sibling RQ-CARD/RT/STUTTER/MEM/UPSTREAM headers (scope boundaries).
- **Launchers/configs read-only**: Desktop\Larp + Desktop\Larp131\Larp (launch.ps1, launch-defer.ps1, launch-test.ps1, options.ini, settings.ini, user.env, BUILD/TEST-BUILD, bin listings+hashes, OptiScaler.ini, winmm version).
- **EXA** (API, search words only, results untrusted): larpcity/larp#2512 (shader cache Unlimited 3:20→1:06), #3977 (DXCache .nvph freezes), #2443 (mesh-stage resident); TechPowerUp RTX 5080 DLSS4; Digital Foundry DLSS4 interview; DX devblog HAGS; BabelTechReviews/GamersNexus HAGS; Vectree/AMD 9950X3D core parking; NVIDIA Reflex/igorslab/kkthnx boost.
- **graphify-kit**: not used (config only, no title-visible contract change; SILENT).

## 6. Blocked / limits
- No part excluded. All sec.0-4 filled.
- Per-setting ms for [untested] quality knobs: U_Lim (no measured A/B on our rig); ranked by GUESS from census.
- AMORTIZE engagement: I_Lim (refusal rule, inert; ≤0.8 ms low value).
- MESH_LOOP game effect: U_Lim per-program (SHADER-2); net -1.1 card measured n0610.
- OMM perf at our spot: U_Lim (hang closed cb8848e; flicker risk; not measured post-fix at waterfront).
- HAGS/game-mode/power exact ms: U_Lim (no A/B; system toggles need reboot).
- Agents never launch: every EXPERIMENT is for MAX/user, one launch A/B at waterfront night, FG off, FRAME_RATE=60, matched draws, 30-frame sheet before any picture verdict.
