# DLSS-X-1: DLSS takes the frames on Series X (Opus, 12-07)

Branch `max/dlss-x` (worktree `W\build-dlss-x`, rebased on integration da5a175aa). Brief: `notes\process\DLSS-X-1-BRIEF.md`.
Everything below is CODE + module tests. NOT RUN in the game (agents never launch).

## Scope table

| id | status | evidence or what is left |
|---|---|---|
| S1 | done (record: run 20261207-095712; re-checked 12-07 21:1x against runs 202813 / 205059: DLSS entered at 2227x1252 -> 3840x2160, see "S3 resume"; the per-frame count waits for the first `DLSS frames` line) | (older text:) built, tests pass, NOT RUN | `VICTORY_SERIES_X_FFX_PATH=1` patches the title onto renderer 7 (its FidelityFX path) at the DLSS mode's scale on Series X; DLSS then takes its upscale dispatches, as it does on Series S. Testers ran the same patch on Series X "in the world" at Quality (2160p) and DLAA (1440p) (e221b34c3, RTX 3090). Left: the conductor's run must show `DLSS frames: DLSS on, takes 1.00 of every frame; scene 2227x1252 ...` |
| S2 | blocked (U_Lim): at launch built + NOT RUN; live built, depends on the title's frame reset | Launch: `VICTORY_DLSS_MODE` sets the patched scale (quality 2560x1440, balanced 2227x1252, performance 1920x1080 at the 2160p output). Before/after = two launches, each logged in the measured `scene` field. Live: `dlss_mode` rewrites the scale in the mapped image and watches the measured scene for 10 s. The title reads the scale only at its frame reset (larp: the render-size function title+0x28EF680 is called by the reset callback). Whether that reset runs is LIVE-RES-FIX-2's question (U_Lim) |
| S3 | blocked (U_Lim): see "S3 resume (12-07 21:1x)" at the end: the line was silent because the launch log filter drops its target (I_Lim, fixed in max/dlss-x2 1b790516c; tests queued, NOT run) | (older text:) built, tests pass incl. must-fail, NOT RUN | New line every second, `DLSS frames: ...`: the measured scene and picture, every dispatch counted by outcome, frames with no dispatch named by the measured sizes, and `unaccounted` (must read 0). Must-fail test: the 00:24 case (DLSS on, 0 dispatches, 1440p for 2160p) must read `DLSS on and takes NO frame ... 1.00 by the title's own temporal pass`. Left: the line seen in a run |

No item excluded. None recommended for exclusion. Every item is "blocked" only because it is NOT RUN: agents never launch.

## Cause (evidence class)
- MEASURED, run 20261207-002324: the title draws 2560x1440 and presents 3840x2160 with 0 upscale dispatches (`0.00 upscalings by DLSS`), so DLSS takes no frame.
- The same log's stdout claims `scene at the balanced scale (0.58)` and `VICTORY_RENDERER_TEMPORAL=1 ignored: DLSS or frame generation takes the FidelityFX path`. Both are false on Series X: nothing in integration patched the scene or the path. Both lines are now honest.
- CODE: the title's renderer pick (title+0x7E9421; the larp table calls it `frame_upscaler_pick_mode`, entry title+0x7E93F0) returns 7 (FidelityFX) only when the device class is 6 (Series S) and the caps carry 0x40. Otherwise it returns 6, the title's own temporal pass. Our console answer (Series X) decides it. No title setting does. `streamline::upscale` is fed only by `fidelityfx.rs::ffxDispatch` (code graph), so on renderer 6 DLSS has nothing to take.
- Kit: the renderer pick and the upscaler are title code. The kit has no rule for them (kit graph query; MAX-KITCHECK-1 rows 110-119).

## The lead commit deb29f05e (and d11233aa2, the same change on another line)
- **What it does:** binds the title's FidelityFX imports to ours, which already exists in integration (`fidelityfx.rs`). It also adds `native_1440p::prepare_upscaler`, which patches renderer 7 in, the sizing branch to the mode's FidelityFX quality and scale, and the temporal scene scale. Each patch is checked against the stock bytes first.
- **Why it never reached integration:** MAX-DLSS-1 took only the HLE part and planned `prepare_upscaler` as "phase 2, only if the judge is good", together with the DLAA guards. MAX-DLSS-3 then called it out as missing. Integration lines grew from batches that never included phase 2. So it was never refused (I_Lim: never scheduled).
- **Whether it is the right route today:** yes, ported here. Reasons:
  - It is the tester-run recipe (rule 3).
  - Two independent clones do the same thing: foxhound / darner carry `prepare_upscaler`, and larp detours the same pick and render-size function.
  - It gives DLSS the title's own FidelityFX inputs (colour, depth, motion vectors, jitter) at the scene size, which our DLSS route already validates.
- **Route 2** (feed DLSS from renderer 6's temporal pass) already exists as fever308's strict route (`VICTORY_NATIVE_SR_STRICT`). It is Quality only, needs a verified frame owner and refuses otherwise. It is a much larger surface and is not this task's route. The new switch steps aside when strict is requested.

## Contract map
- **Title-visible behaviour changes:** the title runs a path it ships (renderer 7) on a console where it would not choose it.
- **What the title can see:**
  - **Kept:** its own FidelityFX context and queries, answered by its own DLL (contexts are clamped to the shipping sizes as before).
  - **Kept:** GX-A24, with one PresentX per token. Presents are untouched; DLSS records into the title's list at its dispatch.
  - **SILENT:** the renderer pick and the scene size. No contract rule covers them (docs/contracts GX / CP / FPS have no upscaler or code-path rule). Counted: the `DLSS frames` line names every dispatch's outcome. **This needs the user's sign-off before it becomes a default** (CLAUDE.md "a SILENT rule is not a licence").
- **Design rule stricter than the contract:** on Series X's path, DLAA is refused and runs at Quality's scale (the title's memory is laid out for its own scene size, e221b34c3).
- **Live scale writes:** they change operands of title instructions in the mapped image (same length, same boundaries; FlushInstructionCache after). This is SILENT. Cross-modifying code with another thread executing the instruction is a GUESS-level risk, small: one 4-byte literal (data), one immediate, one byte.

## What is built (files)
| file | change |
|---|---|
| `apps/victory/src/upscaler_path.rs` (new) | Port of `prepare_upscaler`: renderer 7, sizing to the mode, scaled load from our literal (always, also Quality, same 2/3 value), temporal scale. DLAA on Series X -> Quality. Switch parse (0/1, anything else refused) |
| `apps/victory/src/run.rs` | Decision (Series X + DLSS running + switch + strict off). Patch, image cache `images/upscaler-<mode>`, `scene_scale::bind`. `bind_native_temporal_build` is told the image is not stock. Honest `upscaling` / `display` stdout lines (`scene_text`) |
| `crates/victory-gpu/src/streamline/scene_scale.rs` (new) | `bind`, `set` (live write + 10 s watch), `tick` (moved / unmoved line), `refuse` (DLAA). Does nothing unbound |
| `crates/victory-gpu/src/streamline/honest.rs` (new) | Counters + `compose` for the `DLSS frames` line |
| `crates/victory-gpu/src/streamline.rs` | `upscale` counts every dispatch by outcome (split into `upscale_routed` / `upscale_dlss`, logic unchanged). `stand_in(ran)`. `set_dlss_mode`: on the patched path the range check uses the mode's target scene, DLAA is refused, then `scene_scale::set`. `line`: `scene_scale::tick` + the new line |
| `crates/victory-hle/src/modules/fidelityfx.rs` | Reports whether the bilinear stand-in ran |

## Switches
| name | kind | values | default |
|---|---|---|---|
| `VICTORY_SERIES_X_FFX_PATH` | launch | 0, 1 | 0 (stock renderer 6; DLSS takes no frame, now said honestly) |
| `dlss_mode` (existing) | live | on the patched path it also moves the scene (at the title's frame reset) | auto |

**Default path with the switch off:** the image and the DLSS route are as before. What changes:
- the new per-second `DLSS frames` log line;
- the stdout text of `upscaling` and `display` (honest);
- counters on `upscale` (relaxed atomic adds).

**With LIVE-RES-2's `upscaler` row** (`VICTORY_UPSCALER_LIVE=1`): `upscaler title` on the patched Series X path cannot run the title's FSR4 at 4K (the context is clamped). Every dispatch then goes to our bilinear stand-in, and the new line says so (`by our bilinear stand-in`).

## Tests
Through tools\lock, own target dir. See the WORKBOARD line for the counts after the rebase.
- `cargo test -p victory-gpu --lib -- streamline:: liveres`
- `cargo test -p victory --bin victory -- upscaler_path the_upscaling_line r14aa`
- `cargo test -p victory-hle --lib -- fidelityfx`

**Must-fail cases:**
- frames the title upscaled are never given to DLSS;
- an uncounted dispatch shows as unaccounted;
- a refusal that is not reported is unaccounted;
- an unmoved, unmeasured or wrong-size scene is never "moved";
- the stdout line never claims the mode's scale without the patch;
- the switch value `yes` is refused;
- `scene_scale` does nothing unbound.

The retail-image test (`VICTORY_DISPLAY_PROFILE_TEST_IMAGE`) is NOT RUN: the image is not in the repo. The patch's arithmetic is tested without it (the jump lands on the scaled load, the load reads our literal, no writes overlap, the shared constant is not written).

## NOT RUN: what the conductor's self-test must show
**Arm:** Series X, host RT as measured, `VICTORY_DLSS=1`, `VICTORY_DLSS_MODE=balanced`, `VICTORY_SERIES_X_FFX_PATH=1`, FG off. Log filter adds `victory_gpu::streamline=info,victory_gpu::liveres=info,victory_hle::modules::fidelityfx=info`.

1. **Stdout:**
   - `display        Series X through the title's FidelityFX path (renderer 7), scene at the balanced scale (0.58) of the output, DLSS upscales it (VICTORY_SERIES_X_FFX_PATH=1)`
   - `upscaling ... scene at the balanced scale (0.58) through the title's FidelityFX path`
   - If instead `the FidelityFX path was not patched in: ...`: the bytes differ (another build) and the run answers nothing.
2. **Log:** `DLSS on Series X: the title's FidelityFX path is patched in ...`, then `FidelityFX: the title's import goes through ours`, and a first-dispatch line with render about [2227,1252] and output [3840,2160].
3. **Every second in the world:**
   - `DLSS frames: DLSS on, takes 1.00 of every frame; scene 2227x1252 (measured) -> picture 3840x2160; per frame: 1.00 upscaled by DLSS ... 0.00 by the title's own temporal pass ...; unaccounted 0`
   - `live resolution: title draws 2227x1252 ...`
4. **Compare with the 00:24 run (switch off):** `DLSS frames: DLSS on and takes NO frame; scene 2560x1440 (measured) -> picture 3840x2160; ... 1.00 by the title's own temporal pass`. This is the S3 positive control in the default config.
5. **S2 at launch:** the same arm with `VICTORY_DLSS_MODE=performance`. The scene is 1920x1080 in the same line. Compare frame ms and GPU busy against balanced and against switch off.
6. **S2 live:** `set_switch dlss_mode performance`.
   - First: `DLSS on Series X: the scene's scale rewritten to performance (0.5); scene before 2227x1252 , asked 1920x1080 ...`.
   - Within 10 s, one of:
     - `... moved the title's scene 2227x1252 -> 1920x1080 ...`: done.
     - `... did not move in 10 s ...`: U_Lim, needs the frame reset.
   - Then `set_switch dlss_mode auto` returns to balanced the same way.
   - `set_switch dlss_mode dlaa` must be refused by name.

**Stop at once if:**
- the title stops 0x80000003 at +0x2219650 (memory: should not happen below 2560x1440);
- `failed` > 0 for 10 s;
- `unaccounted` != 0.

## Expected GPU-side effect (GUESS until measured)
The scene goes from 2560x1440 (3.69 MP) to 2227x1252 (2.79 MP) at balanced, -24 % pixels. Performance is 1920x1080 (2.07 MP), -44 %.

With the card busy about 30 of about 40 ms (run 20261206-223253) and a large share of that scaling with pixels, the guess is -3 to -6 ms at balanced and -6 to -10 ms at performance.

Against that, add DLSS's own card time at 4K output (about 1-2 ms on a 5080, timed by the existing `DLSS ... ms on the card` counter). The title's temporal pass goes away.

## What I need from LIVE-RES-FIX-2 (merged in integration 4b581d43d while I worked; branch rebased on it)
Their drive (`victory_core::game_settings::frame_reset`) raises the title's reset request from the render thread. It is armed only for a `render_scale` mode: `arm(mode)`, done when the scale global holds that mode and the render size is output × its ratio.

My live scale needs one extra entry: **a raise-once arm with no render_scale target**, for example `arm_reset_only()`. It would raise the request once at the next render-thread frame begin and finish when a reset has run after the raise.
- `scene_scale::set` would call it right after the write.
- The reset's size callback (`RESET_SIZES`, which they hook) is larp's `reset_sizes`, which calls the FidelityFX render-size function (title+0x28EF680) that holds our patched literal. One reset should then move the scene (GUESS until a run).

It also only works under `VICTORY_GAME_SETTINGS=write` + `_RESET=1` (their gate). Until then the live part waits for a reset the title runs by itself, and the 10 s watch says which happened. Nothing of theirs is duplicated here.

## Sources
- **Code graph:** `ffxDispatch` is the only feed of `streamline::upscale`.
- **Kit graph:** no upscaler or renderer-pick rule.
- **Notes:** LIVE-RES-FIX-1, MAX-DLSS-1 / -3, FSR-FG-UPSCALE-1, MAX-KITCHECK-1.
- **git:** deb29f05e, d11233aa2, the guard commits 3cde852dd / 8d520acf7 / de218156b / e221b34c3 / 36171a2f6. Read; only e221b34c3's Series X rule applies here.
- **Reference clones** (read only):
  - `ref/cnf-20261205` larp `hooks.rs` `UpscalerMode` / `upscaler_mode`: the pick detour plus a render-size detour plus a reset callback.
  - `ref/foxhound`, `ref/darner*`: `native_1440p.rs prepare_upscaler`.
- **Exa:** not used. Streamline's DLSS inputs are already met by the existing route on Series S (MAX-DLSS-1 / -3), and the change adds no new input.

## S3 resume (12-07 21:1x, Sonnet 5.5; branch `max/dlss-x2` 1b790516c on integration 34e465920)

Labels: MEASURED = from the two run logs, CODE = read in the tree, EXA = Exa result, GUESS.

### Why the `DLSS frames` line never printed (I_Lim, fixed)
- CODE, reachability. Call site: `host.rs` `lines()` (once a second, the same function that prints "live perf switches", "title buffer copies recorded per frame", occlusion) -> `crate::streamline::line(frames)` (host.rs ~19345, unconditional) -> `honest::compose` -> `tracing::info!` (target `victory_gpu::streamline`).
  Two gates on that path: (1) `let Some(plan) = PLAN.get() else { return }` (PLAN is set only at the end of a successful `slInit` + feature check; unset = nothing printed, so "not loaded" looked like silence); (2) the `info!` target.
- MEASURED, the cause. Both runs' `VICTORY_LOG` (read with `session_start.py --env`): `warn,victory_gpu::host=info,victory_gpu::frame=info,...` (26 directives); neither `victory_gpu::streamline` nor `victory_gpu::liveres` is in it. So the line, and `DLSS per frame`, `DLSS per second`, `Streamline loaded`, `DLSS: slDLSSGetOptimalSettings`, the scene-scale lines, were all built and dropped. Vacuous zero: silence meant NO OBSERVER OUTPUT, not no frames. The call site ran every second (MEASURED: the sibling host lines print every second; 2014 occlusion lines in 205059).
- Fix (commit 1b790516c, observer only, no switch): `honest::emit` logs under `victory_gpu::host` (the target "every profile's VICTORY_LOG has", as `d3d12core.rs` and host.rs already rely on); the line prints on every frame-rate line with or without a Streamline plan; the verdict names the state: `DLSS not loaded`, `DLSS off (not asked for: VICTORY_DLSS)`, `DLSS not running (asked for; this GPU or driver does not support it)`, `... not ready`, `DLSS loaded, dlss_mode off`, `DLSS on and takes NO frame`, `DLSS on, takes X of every frame`. `DLSS per frame`, `DLSS per second` and the three scene_scale info lines moved to the same target.
- Must-fail tests (`streamline/honest.rs`): `the_line_leaves_under_a_target_every_profile_logs` (captures the event's target and level; fails if the target is the module path or not info; also checks the 12-07 filter string drops `victory_gpu::streamline`), `every_state_names_itself` (a missing plan or any not-running state must still produce a line). They fail on the 12-07 code by construction (no `emit`; target `victory_gpu::streamline`). Run: queued through tools\lock behind SHADER-FIX-GUARD-1 (game up, memory floor); NOT YET RUN: see the WORKBOARD line.

### Is DLSS loaded and evaluating? (answer: loaded and entered; evaluations not countable until the line prints)
- The two `Ignoring plugin` warnings are benign (MEASURED, full text in victory.log lines 3-5 of 205059): `Ignoring plugin 'sl.dlss' v2.14.16 (...\victory\nvidia-sdk\Streamline\bin\x64/sl.dlss.dll) - duplicate of already-loaded v2.14.16 (C:\ProgramData\NVIDIA/NGX/models/sl_dlss_override_0\versions\134672\files\1B0_E658700.dll)`. Same for sl.common and sl.pcl. The NVIDIA driver's NGX override already supplied the same-version plugin; Streamline keeps one copy and drops ours. Not a signature or version refusal. EXA: Streamline's plugin manager (`pluginManager.cpp`, `mapPlugins`) and the NVIDIA-App NGX override mechanism (a tracker PR in the VIctory-NVIDIA project adds a launcher warning for these override DLLs). `record_frame` already has a comment about this override.
- MEASURED, DLSS was entered in both runs: `dlssEntry.cpp:847 [slGetData] DLSSContext 'getOptimalSettings' returns invalid size (0 x 0), due to unsupported mode or output size` at 59.6 s (202813, exe 1ab68d7e7) and 116.8 s (205059, exe 34e465920). CODE: on the frame path the only caller of `slDLSSGetOptimalSettings` (`functions.dlss_optimal`) is `record_frame` (the other is `dlss_stall`'s probe, off by default), reached from `upscale_dlss` only after `streamline::upscale` took a title dispatch. The 0x0 is one of the six modes asked (the unsupported ones at this output), not a refusal of the mode in use. So DLSS SR is loaded and `upscale` gets dispatches on Series X in today's runs.
- MEASURED, the scene is moved: both runs log `render 2227x1252 -> upscaled 3840x2160 (scale 0.580) ... DLSS auto (now balanced)` at the start state, and stdout `display ... through the title's FidelityFX path (renderer 7)` (VICTORY_SERIES_X_FFX_PATH=1 in the env). The 00:24 case (1440p, 0 dispatches) is gone in these runs.
- NOT KNOWN (U_Lim until the line prints): how many dispatches DLSS evaluated per second, and failures. No `WARN` from `victory_gpu::streamline` appears in the log (warns pass the filter): evidence of no logged failure, not of success.
- S1: its evidence still holds in kind (DLSS entered at the mode's size in 202813 and 205059). The per-frame count ("every gameplay frame") is established only by the first `DLSS frames` line of MAX's next launch.

### What MAX does next
- No launch line is needed to load DLSS: it is already loaded from the driver's NGX override (same version 2.14.16). To make Streamline use our own sl.dlss.dll, the NVIDIA App/driver override would have to be off (GUESS that it changes anything).
- Next launch (any profile with `victory_gpu::host=info`: all of them; no filter change): one `DLSS frames:` line per second. Expected on the 205059 configuration: `DLSS frames: DLSS on, takes 1.00 of every frame; scene 2227x1252 (measured) -> picture 3840x2160; ... unaccounted 0`. If it reads `DLSS on and takes NO frame` with 0 dispatches, S1's claim fails for that run.
- Positive control in the shipping configuration: with `VICTORY_DLSS=0` the same line must read `DLSS off (not asked for: VICTORY_DLSS)` (it prints even with DLSS off).

### Contract / switch
Observer only; no switch (`--switch "none (observer only)"`). Title-visible behaviour: none (log lines). GX / CP / MEM rules: SILENT (logging).
