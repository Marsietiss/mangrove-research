# MAX-DLSS-3: live dlss_mode and framegen, frame generation on by default with DLSS

Branch `exp/max-dlss2` (worktree `W\build-max-dlss2`, from exp/max-batch4 9464a134c), own target dir `W\target-max-dlss2`. No exe built and nothing pushed: the MAX session merges and builds. Author Marsietiss (noreply). All of this is our own code; no fork code was ported, so no Credit: lines are needed. Nothing changes for a launch without `VICTORY_DLSS=1`.

## 1. Kit contract: console present and frame pacing, and what generated frames could break

**Kit:** GDKX 10.0.26100.9661 (2026.10), `[kit-dir:52e6d8ab]`. The notes below are my own paraphrase.
- `DOCS` = `...\Microsoft [kit-docs-root]/`
- `REF` = `[kit-dir:70bd4c04]\`
- `H` = `[kit-dir]`

| Topic | Kit (own words) | Path |
|---|---|---|
| Frame period | `SetFrameIntervalX(output, length in us, period in intervals, flags)`. The length is the time between flips: 8333, 16667, 25000 or 33333 us (20 and 15 Hz are allowed too). Multiples of 16.7 ms always work; multiples of 8.3 ms need display support. The length is rounded to whole refreshes and aligned to vblank. **The period (1-4) is the pipeline depth from a frame's origin to its display.** With period 3, a frame starts in one interval and is shown two intervals later. The CPU may run period-1 frames ahead, and latency stays under period × length. A late frame holds back the next origin until it has flipped. A new interval takes effect at the next flip. The `60FPS_PLUS` flag asks for 60-120 on a VRR display. | REF `[kit-ref:d9db9f60]` ~l.37-89; H ~l.17442-17451; REF `[kit-ref:f40ab071]` ~l.42-46 |
| Frame events | There are three events: origin (0), vblank (1) and flip (2). Only the origin takes an offset within the interval. Vblank and flip are notices and may come more than once per interval. A suggested origin offset is about period × length minus the measured frame time minus a margin. | H ~l.17462-17464; REF `[kit-ref:73ead628]` ~l.33-45; `[kit-ref:c5a8bfb3]` ~l.64-72 |
| Tokens | An origin wait that does not time out produces a new pipeline token. With PROCESS_TOKEN_ON_TIMEOUT the token comes early, and a PresentX that uses it waits for the real origin. The token goes into every plane of the PresentX. **Tokens are presented in creation order, none dropped or reordered.** At most 2 planes. Showing the same resource and token again keeps a plane up. | `[kit-ref:f03dc5b6]` ~l.78-84; H ~l.17455-17457, 17488, 17505, 17593; REF `[kit-ref:c9a4726e]` ~l.68-74 |
| Late presents | A present that misses its vblank but lands inside the immediate-threshold part of the scan flips at once, with tearing. The next origin then fires only once its time has passed. Present flags: IMMEDIATE, DO_NOT_WAIT, PERSIST, DISABLE_VARIABLE_REFRESH_RATE. | presentx.md ~l.74; H ~l.17511-17515 |
| Statistics | `GetFrameStatisticsX` keeps about 17 frames of QPC times. Frame events: wait call, signal, wait return, offset, pending flags. Present: call, queue, return, GPU process time, queued frame count, plane mask, frame-drop flag. Render: GPU write complete, busy time. Display: vsync time, flip time, percent scanned. There is also input and interval data. There is no vsync or present counter (`VSyncCount` is not supported). The intended uses are an origin-offset feedback loop and dynamic resolution. | REF `[kit-ref:bfd48dce]` ~l.63-81; H ~l.17631-17730; DOCS `[kit-ref:280507b5]` ~l.79-80, 113, 294-343; DOCS `[kit-ref:51d021ec]` ~l.185-240 |
| Input | The pad's sample is timed to land just before the origin. The title should read input right after its origin wait. Latency is lowest when the origin sits close to the target vblank. | `[kit-ref:c5a8bfb3]` ~l.64; [kit-ref:280507b5] ~l.58; DOCS `[kit-ref:7425d982]` ~l.23-40 |

**What our emulation does** (`crates/victory-gpu/src/frame.rs`): it runs one clock tick per interval, and the token is the frame number. It ignores offsets (`schedule` does nothing) and logs the period without using it. It honours token-on-timeout. `before_present` holds a present until a flip tick, and the statistics always report 0 entries.

**Frame generation is host-side.** It runs on our swap chain present, after the title's PresentX has been translated. The title never sees a generated frame. So:
- **Intact:**
  - Tokens and their order: one PresentX per token, still in order.
  - Origin and flip cadence, and period throttling. They come from our clock, not from the host swap chain.
  - The interval and VRR asks.
  - Statistics, since we return none. The title cannot see extra presents, half-interval flip times or frame-drop marks.
  - Game-clock and dynamic-resolution deltas, which follow origin-to-origin times. They move only if frame generation makes our PresentX or the title's frames late, for example through extra card load.
- **Would break if it became visible:** if we ever return real statistics from host presents, they must hold one entry per title token, timed at the real frame's flip. Otherwise:
  - flip and vsync times at 2x would not match the tokens;
  - present-to-flip times would include frame generation's hold-back, so an origin feedback loop would pull origins earlier and add latency;
  - half-interval flip spacing could fool pacing or dynamic-resolution heuristics.
- **Breaks regardless (a cost, not a contract):**
  - Input-to-photon latency grows by about one real frame of hold-back (about 50 ms at an 18-20 fps base). This goes against the kit's short input path.
  - `before_present` hold timing plus frame generation's own pacing can judder.
  - Frame generation interpolates whatever we composite, including the HUD plane and immediate or catch-up presents. This is why the HUD handling (`framegen_ui`) matters.

## 2. Design

### Frame generation on by default with DLSS (`plan::framegen_ask`)

| VICTORY_FRAMEGEN | VICTORY_DLSS=1 | Result |
|---|---|---|
| unset | yes | **Default: on where supported**, otherwise off with one log line saying why |
| unset | no | off, as before |
| `0` | any | off (log: "DLSS Frame Generation: off (VICTORY_FRAMEGEN=0)") |
| `1` | any | asked, as before |

**"Supported"** means all of these hold at launch:
- the line of submissions is on (`VICTORY_THIN=1` or `ASYNC_SUBMIT=1`);
- the Streamline folder holds `sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll` and `nvngx_dlssg.dll` (new file check);
- Streamline reports that DLSS-G and Reflex are supported on this GPU and driver.

After that, the existing hand-over steps must also succeed: the device proxy, the slDLSSG/slPCL functions, the queue through the proxy and the swap chain through the factory proxy. Each of those already logs a warning if it fails.

**Log lines:**
- On: "DLSS Frame Generation: on by default with DLSS (2x; live switch framegen; VICTORY_FRAMEGEN=0 keeps it off at launch)".
- Off: "...off for this launch, though on by default with DLSS: <why>".

The stdout line `upscaling` says `on (default with DLSS ...)` or `off (...)`.

**HUD:** when frame generation is on by default and `VICTORY_FRAMEGEN_UI` is unset, `framegen_ui` starts at `scaled`. That is the HUD the user judged better (mod14fg2, WORKBOARD 10:45). With `VICTORY_FRAMEGEN=1` it still starts at `premul`, as before.

### Live `dlss_mode` (control port `set_switch dlss_mode <v>`, F8 > Graphics > "DLSS mode")

**Choices:** `auto` (the launch behaviour, shown as `auto (now quality)`), `off`, `quality`, `balanced`, `performance`, `ultra_performance`. `dlaa` is parsed and then refused as below.

**Refusals** (`plan::refuse_dlss_mode`, each with a warning in the log and the reason as the switch error):
- Any choice but `auto` while DLSS is not running in this launch.
- `dlaa` in Series S mode. Anywhere, `dlaa` unless the scene is the output's size.
- `off` where a title upscaler context was made smaller than asked. The title's own FidelityFX could not run there, and only the bilinear fallback would be shown. On Series S the context is not clamped, so `off` is allowed and the title's FSR4 runs.
- A mode whose render range (DLSS's optimal/min/max for that output, from the cache) does not hold the title's scene. If the range is not known yet, the switch takes the mode. The upscaling then uses the mode that fits, with a warning.

**Safe switching between frames:**
- The value is read once per upscale dispatch, so a frame is never split.
- A change moves DLSS to a fresh Streamline viewport (`dlss_viewport(turn)`). Streamline makes a new DLSS feature at its first evaluation, and the constants carry `reset` for that frame because there is no stale history.
- The old viewport is let go of (`slFreeResources`) 16 upscale dispatches later. By then no list that names it can still be on the card, so nothing waits for the GPU and there is no stall.
- `off` stops DLSS evaluating, so the title's FidelityFX runs (frame generation still gets its depth and motion vectors). The old feature is freed after 16 dispatches, which gives VRAM back while DLSS is off.
- Destroying the upscaler frees the current viewport and every retired one.
- I avoided `finish_submitted` on the switch path. It drains the line from inside a recording, which risks a deadlock with the present that shares our Streamline lock.

**Limit (honest):** our tree has no `prepare_upscaler`. On Series S the scene is the title's own 1280x720 for a 1920x1080 output, which is exactly DLSS Quality's optimal size.
- `balanced`, `performance` and `ultra_performance` change the DLSS mode, model and preset handling only where their render range holds a 1280x720 scene. They do **not** make the title render smaller.
- **So frame ms should stay about flat across modes.** The DLSS card time counter shows what the upscaler itself costs.
- A real scene-scale change needs phase 2 (trustno1 prepare_upscaler plus the DLAA guards). It is launch-time only, because the title sizes its render targets once.

### Live `framegen` (existing switch, extended)
- **Choices:** `off`, `on` (2x), `3`, `4`. Also accepted: `2`..`6` and `2x`..`6x`.
- **Refused:**
  - when frame generation was not made ready at launch;
  - 3x and up when slDLSSGGetState's numFramesToGenerateMax (now remembered from every state query) says this card and driver generate fewer frames.
- Before frame generation has first reported its state, the value is taken and the present clamps it, as before, with a warning.
- F8 stepping skips refused choices for both `framegen` and `dlss_mode`, so the button cannot get stuck on a refused value.

### Counters, one line per frame-rate line, normalised to per second
"DLSS per second: X frames rendered by the title, Y generated by frame generation (on (2x frames)), Z shown; dlss_mode auto (DLSS quality); DLSS N ms on the card per upscaling (K timed); frame generation's own card time is not reported by Streamline".
- **Rendered** = presents (when frame generation is on). **Generated** = frames shown minus presents with it on.
- **DLSS card time:** two timestamps around `slEvaluateFeature` in the title's list, in a ring of 64 slots in a mapped shared buffer, read 32 upscalings later. This adds 2 queries and 1 resolve per frame, and only under DLSS.
- **Frame generation card time:** Streamline does not expose it. The existing frame generation time line still gives the CPU side of the present call.

### Files
- `crates/victory-gpu/src/streamline/plan.rs`: framegen_ask, FRAMEGEN_FILES, LiveMode, parse/refuse/range, refuse_framegen, and their tests.
- `crates/victory-gpu/src/streamline.rs`: Asked.framegen_ask, the launch line, viewport generations, switch_framegen/set_dlss_mode/dlss_mode_text/context_made, the timestamps, the per-second line, the HUD default.
- `crates/victory-gpu/src/host.rs`: `Host::timestamp_frequency`.
- `crates/victory-gpu/src/host/modmenu.rs` and `modmenu/window.rs`: the switch, Change::DlssMode, the F8 row and stepping.
- `crates/victory-hle/src/modules/fidelityfx.rs`: `context_made(clamped)`.
- `apps/victory/src/run.rs`: the stdout text.

## 3. Tests
See section 6 (results) for what ran.
- **New, plan.rs:**
  - `frame_generation_is_on_by_default_with_dlss_only`
  - `dlss_mode_choices_parse_and_round_trip`
  - `dlss_mode_refusals`
  - `render_ranges`
  - `framegen_refusals`
- **modmenu:** parse_change for `dlss_mode` and `framegen on`. `apply` refuses DLSS modes and frame generation when they are not ready; `auto` is accepted.
- **Existing:** every SWITCHES choice parses, and every switch shows a value.

## 4. Judge (one session, Series S, RTX 5080, the MAX build with this branch merged)

**Launcher:** Play-max-dlss.cmd unchanged (`VICTORY_DLSS=1`, `THIN=1`, `STREAMLINE_PRESENT=1`). Frame generation is now on from the start, with the HUD at `scaled`.

**Answer lines:**
- About +5 s: "DLSS Frame Generation: on by default with DLSS" (or "off for this launch ...: <why>": then the run answers the dlss_mode part only).
- Then "our swap chain is Streamline's proxy" and "DLSS Frame Generation switched ... on=true times=2".
- From world entry, every second: "DLSS per second: ~18-20 rendered, ~18-20 generated, ~36-40 shown; dlss_mode auto (DLSS quality); DLSS N ms on the card".

**At the heavy spot** (-2099.18, -5535.08, 5.81), standing still, matched draws:
1. `set_switch framegen off`, about 20 s: frame line ms, GPU wait, "rendered" per second. This is the base.
2. `set_switch framegen on`, about 20 s: the same lines; "generated" should be about equal to "rendered". **By eye:** artefacts on a camera turn, HUD (scaled), stutter. Also note the fps shown on the F8 overlay.
3. `set_switch dlss_mode quality`, then `balanced`, then `performance`, about 15 s each, with frame generation off for clean numbers. For each: frame ms, GPU wait, and the "DLSS ... ms on the card" counter.
   - Expect frame ms about flat (the scene stays 1280x720), and the DLSS card time and look may differ a little.
   - A refusal line, or "does not take the title's scene ... the mode it fits is used", is itself an answer: that mode's range excludes 720p for 1080p.
4. Optional: `dlss_mode off` for about 10 s. The title's FSR4 runs, a pipeline hitch at first is possible, and the leaves flicker as before. Then back to `auto`.

**Stop at once:** "failed" above 0 in the DLSS line for more than 10 s, "a present failed", repeated out-of-VRAM warnings with frame generation on (16 GB card, already close to budget), or a device removal. Then STOP-RUN.

**Decision:**
- Frame generation artefacts and stutter acceptable → keep it on by default. If not, set `VICTORY_FRAMEGEN=0` in the DLSS launcher (one line) until the base is about 30 fps.
- dlss_mode flat → keep `auto`; the real ms lever is phase 2 (launch-time scene scale).

## 5. Licence
No NVIDIA binary was added. Players get Streamline, DLSS and DLSS-G from NVIDIA through Get-DLSS.cmd. The new file check only reads names in the user's folder.

## 6. Build and tests
- **Commit:** `0ca290e67` on `exp/max-dlss2` (parent 9464a134c). 7 files, +742/-29.
- **Target dir:** `W\target-max-dlss2`, seeded from `target-max-dlss`. Every cargo ran under BUILD-HOLD at below-normal priority, one at a time.
- **`cargo check -p victory -p victory-gpu -p victory-hle --tests`:** clean, no warnings in the edited files.
- **`cargo test -p victory-gpu --lib -- streamline modmenu`:** 67 passed, 0 failed. That covers the 5 new plan tests, the modmenu parse/refusal and switch-table tests, and the F8 window tests.
- **`cargo test -p victory-hle --lib -- fidelityfx`:** 5 passed, 0 failed.
- **Not run:** the full suites, victory-shader (untouched), and any exe build (left to the MAX session).
- **Merge note:** Play-max-dlss.cmd needs no change. To get the old behaviour (DLSS without frame generation), add `set "VICTORY_FRAMEGEN=0"`.
