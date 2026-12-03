# MAX-GATE3-1: gate level 3, "wait in the loading screen, don't drop" (`gate_always 3`)

Written 2026-11-30 about 02:31 PC clock by the max-gate3 agent. No game run, no exe built, not pushed.

## 0. Build
- Worktree `work\build-max-gate3`, branch **`exp/max-gate3`**, from `exp/max-batch3` `80ec5c981`.
- Commit **`a03641cf8`** "gate_always 3: after a loading screen hole draws wait for their pipeline with no frame budget". Files: `pipeline/make.rs`, `perf.rs`. Author Marsietiss (noreply). No fork code was ported.
- Own target dir `build-max-gate3\target`, seeded from `build-max-gate\target\debug` (incremental dirs left out).
- No exe: the MAX session merges this with the sampler fix and builds once.

## 1. What the kit says (GDKX 10.0.26100.9661)
Paths are under `[kit-docs-root]/`.

### (a) Pipeline availability: what the title expects
- `[kit-ref:8bb7b6a7]`, "Return value":
  - Creation returns a finished object.
  - Even when shaders had to be recompiled at run time, that happens inside the call, and the call reports it as a success code.
  - The title never sees a "not ready yet" state, so it has no way to wait for one or recover from one.
- `[kit-ref:8de7445a]`, "Precompilation and recompilation":
  - On the console, a run-time compile makes the game pause while the shader compiles.
  - The console stalls. It never skips the draw.
- `[kit-ref:f1533fe9]` (first list): the console accepts serialized PSOs so that building pipelines at run time costs next to nothing. Titles are written for creation at load and use at the first draw.
- This matches PIPELINE-SPEED-GDKX.md section 4: R1, a created pipeline is usable at its first draw; R3, a draw is never dropped for its pipeline.
- **Consequence:** holding a frame until its pipelines exist matches what the console does. Dropping the draw does not.

### (b) Limits a long stall during a load could trip
- **GPU hang or TDR:**
  - `[kit-ref:a4b6ec18]`: the flag that turns off the GPU time-out is ignored on Xbox. So the console has a GPU-side time-out that a title cannot change, and the kit gives no number for it.
  - `[kit-ref:2e32fbb1]`, `[kit-ref:12de6ac9]`, `[kit-ref:8ec8c0d4]` and `[kit-ref:60e83ae6]`: a "hang" here is work on the GPU that does not finish (a shader exception, a page fault, a wave that is stuck). It ends in a hang dump.
  - Our stall is on the CPU, **before** the draw is recorded. No long GPU work is outstanding, so neither the console-style GPU time-out nor the host's TDR (Windows, 2 s by default) has anything to fire on.
- **Process hang time-outs:** `[kit-ref:1736f258]`, "[REDACTED: kit quote]" (table near line 663):
  - A GDK title has **no** activation or hang time-out. Xbox One ERA and UWP had a 2 s hang time-out; for GDK the table says not applicable.
  - The only one left is the **suspend time-out, 1 s**: the title's suspend handlers must return within it.
  - That handler runs on the title's own state-change thread, not on the recording threads we block. A PC never suspends the title in any case.
- **Frame pacing and present:** `[kit-ref:f03dc5b6]`:
  - The origin wait takes a finite or infinite time-out. When the time-out passes, it returns "not yet" (S_FALSE), which is not an error.
  - It returns device-removed only when the GPU hangs on an earlier PresentX, or when the title is suspended during the wait.
  - Our frame clock (`frame.rs` `wait`) answers ticks on its own schedule, so a held recording thread does not make it fail. A title thread polling it just sees late frames.
- **DirectStorage, audio and streaming:**
  - The DirectStorage reference (`[kit-dir:a01514bb]\...`) and its overview (`[kit-dir:ceb396ca]\...`) define no request time-out: 0 matches for time-out.
  - Loading and audio run on their own title threads, which we do not block. They keep streaming during a hold, which is what a loading screen is for.
- **Certification limits** (the real bound on how long a title expects to stall):
  - `[kit-ref:57e160f5]`, 001-01 Title Stability, fail examples (lines 87-91):
    - a non-interactive pause or static screen over **20 s** fails;
    - a loading screen over 2 minutes without a progress indicator, or over 3 minutes with one, fails.
  - `[kit-ref:e30333c4]` line 44 repeats the loading-screen limits.
- **Title-side watchdog** (our own finding, not in the kit): a frame over 30 s ended a run (decision 0007, `make.rs` header; also `memory.rs` 11-27). The title watches its own frame progress.

### Choice
- We **wait on the CPU before recording**, and do not submit empty or hold frames. The title's recording thread is blocked inside its own draw call, so we cannot present on its behalf without splitting the title's frame. The GPU stays idle, so no GPU time-out applies.
- The only binding limits are the title's 30 s watchdog and the 20 s static-screen rule. So **one continuous stall is cut at 20 s** (`VICTORY_GATE_HOLD_FRAME_S`, at most 25):
  - the frame goes out, with whatever is still missing dropped;
  - the title runs 1 s at level 2 (frames present, the watchdog is fed);
  - then the hold resumes.
- The cap per hold (60 s, `VICTORY_GATE_MAX_S`) stays well inside the 2-3 minute loading-screen limits.

## 2. Design (level 3 = level 2 plus the load hold)
### When it holds: only at a load transition (user refinement, "during the loading screens of course")
- **Signal used:** the number of pipeline lookups (draws and dispatches) per title frame, counted in `make::ready` at level 3 only.
  - The cold run 20261130-021007 shows 4-10 draws a frame on the loading screen and 2,300-7,800 in the world.
  - A frame with at most **500** lookups (`VICTORY_GATE_LOAD_DRAWS`) is quiet.
- **Load transition** = the first draw of a frame that asks for a new pipeline, when both hold:
  - the last finished frame was quiet;
  - no busy frame has finished for **1 s** (`VICTORY_GATE_LOAD_QUIET_MS`).
  - That draw opens the hold **before** it waits. All of that frame's hole draws are held, not only those after the 32nd new pipeline.
- **What is covered:**
  - World entry after a load, and any later load or long fade to black: the player is looking at the loading or fade screen, and holding the first world frame just extends it.
  - A long in-game frame (cold, over 1 s) does not count: the last finished frame was busy.
- **What stays at level 2 (budgeted, no freeze):**
  - camera cuts and cutscene cuts with no loading screen: the frames just before were busy;
  - any scene start that is not a load transition.
- **Not used, and why:**
  - `VICTORY_LOAD_FPS` / `LOADING_OVER`: the first load only, and only with that switch.
  - The world-entry first-request count (256): the first load only. Its decision comes after 256 draws of the frame have already been decided.
  - DirectStorage bursts: they also run while playing.
- After a hold ends at its cap, no new hold starts until the world has drawn a busy frame. So a loading screen that keeps asking for pipelines cannot be held for minute after minute.

### What a held hole draw does
- **Hole draws** (compute, shadow, depth, opaque, other; `hole_class`, as levels 1/2):
  - The pipeline goes to the hole lane (`hole_first`): every general and extra worker takes this lane first, and past the memory policy's limit.
  - The draw waits until its pipeline is made, with **no frame budget**.
  - There is no shared-budget pool, so the five recording threads all wait at once. Under the level-2 pool, a second waiting thread got nothing and dropped.
- **Blends** go to level 2, which drops them at once, as before.
- **Safety:**
  - A stall is a run of waits with less than 250 ms of free running between them. Each stall is bounded at 20 s; after a cut, 1 s at level 2.
  - The hold ends 2 s after its last wait (`VICTORY_GATE_HOLD_TAIL_S`). It also ends at its cap, 60 s after it opened: "cap hit", then level 2.
  - A wait never runs past the stall bound or the cap.
- **Outside a hold** level 3 is exactly level 2 (slow pool, 250 ms budget).

### Building as much as possible during the loading screen
- During a hole wait, the hole lane goes before the demand lane, the requested FIFO and the prewarm (level 1/2 code).
- **New:** at level 3, while the title shows a loading screen and no hold is on, the slow prewarm runs as it does before world entry (`VICTORY_PREFETCH_SLOW`; the launchers set 0 = all slow ones at once). Before, that applied only until world entry; now it applies at every later loading screen too.
- The rest is the launcher's job, unchanged: `VICTORY_PIPELINE_PREFETCH=1` plus the first-use order (build at the title's first pipeline), `VICTORY_PSO_EXTRA_PREWARM=1`, `VICTORY_PSO_BOOST=1`. **Keep them.** The hold is short when the prefetch has built the pipelines first.
- **Limit:**
  - A held frame records one draw at a time per thread, so at most about 5 hole pipelines are waited for at once.
  - What the prefetch did not build costs roughly (missing pipelines x make time) / 5.
  - About 1,000 cold pipelines at 50-100 ms each is about 10-20 s. That is why the 20 s stall bound and the 60 s cap matter.

### Lines (logs)
- **At launch:** `load hold armed: ...` (cap_s, stall_s, tail_s, quiet_draws, quiet_ms).
- **Per hold:** `load hold: N hole draws waited X ms with no frame budget, M pipelines made meanwhile, longest frame Y ms, K hole draws dropped, cap hit: yes|no (VICTORY_GATE_ALWAYS=3)`.
  - Fields: frame, quiet_before_ms, first_requests, held_ms (wall), waits_made, stalls_cut, level2_waits, holds_without_waits, queued, why (tail / cap).
  - X is summed over the recording threads; held_ms is wall time.
  - M counts jobs the workers finished while the hold was on.
  - Holds in which nothing waited are only counted (holds_without_waits).
- **Per scene:** the `scene start:` line has a new field **`load_hold=true|false`**. A held scene stays open until its hold ends, so its line has all of it.
- The 5-s `hole draws waited ...` line is unchanged, with mode=3.

### Switches
- `set_switch gate_always 3` is live. `VICTORY_GATE_ALWAYS=3` sets it at launch.
- Default 0 = the old path. Levels 1/2 are unchanged.
- The hold's settings (launch only):
  - `VICTORY_GATE_MAX_S` (60; 1-600);
  - `VICTORY_GATE_HOLD_FRAME_S` (20; 1-25);
  - `VICTORY_GATE_HOLD_TAIL_S` (2; 0-30);
  - `VICTORY_GATE_LOAD_DRAWS` (500);
  - `VICTORY_GATE_LOAD_QUIET_MS` (1000; 100-60000).

## 3. Tests
- **Run:** victory-gpu, debug test profile with diagnostics, no game, BUILD-HOLD around each cargo.
- `cargo test -p victory-gpu --features diagnostics --lib -- pipeline:: perf:: modmenu::tests::perf_switches`: **87 passed, 0 failed**. That is the 83 of MAX-GATE-1 plus 4 new.
- **New tests**, each also run alone with `--exact` (all pass):
  - `the_load_hold_settings_default_and_stay_in_bounds`:
    - the defaults are 60 s, 20 s, 2 s, 500 lookups and 1 s;
    - a stall bound asked at 99 is clamped to 25 (below the title's watchdog), a cap of 0 to 1 s;
    - a value that does not parse falls back to the default;
    - level 3 is in the switch's choices.
  - `a_load_transition_follows_quiet_frames_only`:
    - no history means no hold;
    - one second of loading-screen frames is a load transition, just under a second is not;
    - a long in-game frame (7,500 lookups) is not one;
    - the threshold is 500 / 501.
  - `the_load_hold_waits_unbudgeted_within_its_stall_and_cap` (level logic on a clock of its own), **25/25 alone**:
    - waits last until the stall bound, with two threads in the same stall;
    - waits within the gap stay in the same stall; after more than 250 ms of free running, a new stall begins;
    - at 20 s the stall is cut, then level 2 while resting, then a new stall;
    - the tail closes the hold;
    - no wait runs past the cap, and at the cap the hold closes with `cap_hit`;
    - the frame line leaves a hold with a wait in progress alone;
    - counts are checked: waits, made, dropped, level-2 waits, longest frame.
  - `a_held_hole_draw_waits_for_its_pipeline_past_the_budget` (timing, own pending pipelines), **25/25 alone**:
    - with no hold it goes to level 2;
    - held, it waits about 600 ms (more than twice the 250 ms budget) until its pipeline is made;
    - a blend returns at once;
    - a deadline ends the wait of a pipeline that is never made;
    - the hold line is written.
- **Unchanged and run alone again:** `a_hole_waits_within_its_frame_budget_on_every_frame` and `a_scene_starts_at_its_first_requests_and_not_twice_in_a_row`. Both pass.
- **Not run:** the full victory-gpu and victory-shader suites (left for a gap with no queued runs). No exe built.

## 4. What judges it in a run
- **Setup:** a cold launch as Play-max-batch3-cold.cmd (fresh empty cache) with `set "VICTORY_GATE_ALWAYS=3"`, on the merged exe (with the sampler fix). Nothing else changed.
- **At world entry:**
  - The loading screen stays up longer: a hold of seconds, up to 20 s per stall.
  - Then a `load hold:` line with `cap hit: no` and `0 hole draws dropped` (or a few, only if `stalls_cut` > 0).
  - The `scene start:` line with `load_hold=true` should show **0 hole draws dropped past the budget**.
- **First minute:**
  - Eye check: no shadow staircase and no missing heads.
  - By-reason lines: `being made` drops about 0 for hole classes in the hold.
  - After the hold, the 5-s `hole draws waited` lines at mode 3 should show `dropped_past_budget` near 0 (streaming-in is level 2 again).
- **Later cuts and cutscenes without a loading screen:** `scene start: ... load_hold=false`, frames not frozen (at most about 310 ms, as level 2).
- **Stop** once the world-entry hold line, one in-game scene line and the eye check are in.
- **If there is no `load hold:` line at entry:** the title drew more than 500 lookups a frame on its loading screen. Read the 5-s draws/frame before entry and set `VICTORY_GATE_LOAD_DRAWS` above it.

## 5. Risks / not done
- **Stall bound cuts:** a stall that reaches 20 s (an empty cache with more than about 1,500 world pipelines, or one 20-s compile) still drops what is missing at the cut for one frame, then holds again. `stalls_cut` in the hold line counts these.
- **Tail:** the 2 s tail means streaming-in a few seconds after entry (the 6-s and 12-s steps of the old staircase) is level 2 again. This is deliberate: it is in play, so it must not freeze. `VICTORY_GATE_HOLD_TAIL_S` can lengthen it.
- **Fades:** a fade to black of over 1 s in play, with new pipelines right after, is held. This is accepted: the screen is static or black then.
- **Thresholds:** the quiet threshold (500 lookups) and window (1 s) come from one cold log.
- **Not run:** the full victory-gpu and victory-shader suites (left for a gap with no queued runs).
