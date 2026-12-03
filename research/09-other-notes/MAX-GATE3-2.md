# MAX-GATE3-2: why world entry was not held at gate level 3, and the fix (batch4b)

Written 2026-11-30 about 03:38 PC clock by the max-gate3b agent. No game run, not pushed.

## 0. Build
- Worktree `work\build-max-gate3b`, branch **`exp/max-gate3b`**, from `exp/max-batch4` `9464a134c`.
- Commit **`14c8c714b`** "gate_always 3: a finished hold no longer hides world entry; ...". One file, `crates/victory-gpu/src/pipeline/make.rs`. Author Marsietiss (noreply).
- Own target dir `build-max-gate3b\target`, seeded from `build-max-batch4\target` (incremental dirs left out).

## 1. Kit (GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`)
- The contract is unchanged from MAX-GATE3-1 section 1: a created pipeline is usable at its first draw; on a run-time compile the console pauses, it never skips the draw; a GDK title has no hang time-out.
- Checked again for this change: `[kit-ref:57e160f5]`, 001-01, fail example 3 (line 89): a non-interactive pause or static screen of more than 20 s fails. The fix keeps the 20 s bound per stall and the 60 s cap; holds that open again after a load share that load's cap, so a load never holds more than 60 s in all.

## 2. Why world entry was missed (run 20261130-025444, `bvh-runs\...\victory.log`, ANSI stripped)
Times are 30 Nov, UTC as in the log.

| Time | Frame | What happened |
|---|---|---|
| 00:55:31.52 | 13166 | Hold C opens at a menu moment: quiet for 45 s, 2 new pipelines, one 1 ms wait. |
| about 00:55:33.52 | | Hold C's 2 s tail passes. Nothing closes it: a hold closed only at a hole wait or at the 5 s frame line (the last one was 00:55:31.08, the next 00:55:37.6). Loading frames run at 474 fps with no new pipelines. |
| 00:55:34.28 | 14218 | The world's first frame begins. Its first binds are pipelines already made by the prefetch. |
| 00:55:34.3407 | 14218 | Its **first new pipeline** (n = 1). The open test ran only at n = 1 and only if no hold was on. Hold C still counted as on, so nothing opened. |
| 00:55:34.3408 | 14218 | That draw's hole wait found hold C past its tail and closed it (the `load hold: 1 hole draws waited 1 ms ... open_ms=2823` line), then waited at level 2. |
| 00:55:34.44 | 14218 | World-entry gate open (64 drops in this frame). The frame drew 1,000-4,000 lookups, so every later frame was busy: no quiet signal again. |
| 00:55:39.26 | | `scene start` frame 14218: 4,679 hole draws dropped past the budget, made=0, `load_hold=false`. |
| 00:55:50 / 00:56:04 | 14224 / 14314 | Streaming in after entry (+5 s, +16 s): 1,058 and 1,819 hole draws dropped, both level 2. The quiet signal could never open a hold there: the frames before were busy. |

The hypotheses in the brief, checked against the log:
- **The 00:55:34 hold used up the window: yes, this is the cause.** It had passed its tail, but it was still on at the world's first new pipeline. Opens were tried only at a frame's first new pipeline, so the world-entry frame never got another chance.
- Loading-screen lookups over 500: **no.** The 5 s lines show 5, 13 and 9 draws a frame at 00:55:21, :26 and :31 (441-476 fps).
- World frames within 2 s of the last hold: **yes, as part of the cause.** The world's first frame came 2.8 s after hold C opened, so C was still on in name.
- Only draws that ask for new pipelines are held: **no.** Once a hold is on, every hole draw waits. But the hold could open only at a new pipeline, at n = 1, and that is what failed.
- The two lock-free stalls (00:55:36, 00:55:52, "no frame begun for 2018 ms") are the memory burst at world entry, as the brief says. The gate plays no part in them.

## 3. The fix (combined signal, level 3 only; levels 0-2 unchanged)
1. **A hold past its tail or cap closes at the next new pipeline,** before the open test runs (`Hold::step`). A hole wait that closes a hold also runs the open test again (`wait_hold`). A finished hold can no longer hide a load.
2. **Every new pipeline of a frame may open a hold,** not only the first one in the frame.
3. **Load signals** (`LoadSig::opens`). A new load is any one of:
   - **Loading screen:** as batch4. The last frame had at most 500 lookups, and no busy frame for at least 1 s.
   - **World's first frame:** `VICTORY_GATE_LOAD_FIRSTS`, 256 new pipelines in one frame, the world-entry measure the gate already uses (1,061-1,205 measured; never more than 30 in a menu). It counts at the first entry (`WORLD_AT` unset), or within `VICTORY_GATE_LOAD_RECENT_MS` (5 s) of a loading screen's end. A loading screen ends at the first busy frame after at least 1 s of quiet frames; a long held frame in the world does not count.
     - This covers a loading screen that draws more than 500 lookups, or whose last frames are busy.
4. **Streaming in after a load:** for `VICTORY_GATE_LOAD_SETTLE_S` (60 s, never past the cap) after a load began, a frame with `VICTORY_GATE_LOAD_SCENE` (8) new pipelines opens a hold again.
   - These holds share the load's cap (`cap_at`), so a load holds 60 s at most in all.
   - Caps unchanged: 20 s per stall (then 1 s at level 2), 2 s tail, 60 s cap; after a cap is hit, no hold until a busy frame.
5. **In play:** a camera cut with busy frames before it, more than 60 s after a load, opens nothing: level 2 as before.
   - Accepted: in the first minute after a load, a frame with 8 or more new pipelines pauses until they are made. This is the console behaviour (it pauses on a run-time compile) and the user's choice. `VICTORY_GATE_LOAD_SETTLE_S=0` turns it off.
6. **Not used:** DirectStorage bursts, because the title streams with them during play too.
7. **Lines:**
   - `load hold armed:` adds world_firsts, recent_ms, settle_s and settle_firsts.
   - Each `load hold:` line adds `opened_by` ("a loading screen", "the world's first frame" or "streaming in after a load") and `load_s` (seconds from the load's start to this hold).

## 4. Tests and build
- **Targeted run:** `cargo test --locked -p victory-gpu --features diagnostics --lib -- pipeline:: perf:: modmenu::tests::perf_switches`, debug test profile, BUILD-HOLD held: **97 passed, 0 failed**. That is MAX-BATCH4's set plus 3 new tests. The extra "1 passed" lines in the output come from the sampler test's child processes.
- **New tests** (pure: a clock of their own, driven through the same `Hold::step` / `Hold::begin` / `LoadSig` code the game uses; only the globals are left out):
  - `world_entry_holds_right_after_a_menu_hold` replays run 025444:
    - three menu holds (524 ms, 187 ms, 1 ms);
    - world entry 2.8 s after the third, with that hold still on past its tail. The test asserts that state, which is where batch4 stopped.
    - Now the stale hold closes and is written first. A hold opens at the world's first new pipeline: `opened_by` = a loading screen, 361 new pipelines, 1,000 hole draws waiting with no frame budget. Result: **0 dropped, cap not hit**.
    - Then streaming in at +5 s and later: the 8th new pipeline holds again, with its cap counted from world entry.
    - A camera cut 61 s after entry, with 300 new pipelines: no hold, level 2.
  - `the_worlds_first_frame_is_a_load_after_a_loading_screen_only`:
    - a loading screen drawing 600 lookups a frame, so never quiet: the first world entry still holds, at its 256th new pipeline;
    - a later load whose last frames were busy: held 2 s after the loading screen, not 6 s after;
    - a 300-pipeline cut in play: not held.
  - `holds_after_a_load_share_its_cap`:
    - a reopen at +59 s waits no further than +60 s;
    - at +60 s: cap hit, then nothing until a busy frame re-arms it;
    - `VICTORY_GATE_LOAD_SETTLE_S=0` never reopens.
  - `the_load_hold_settings_default_and_stay_in_bounds` now also covers the four new settings (defaults 256 / 5 s / 60 s / 8, and their bounds).
- **Alone with `--exact`:** all passed. Two are timing tests, run 10 times each:
  - `a_held_hole_draw_waits_for_its_pipeline_past_the_budget` 10/10;
  - `a_hole_waits_within_its_frame_budget_on_every_frame` 10/10.
  - The 3 new tests and `the_load_hold_waits_unbudgeted_within_its_stall_and_cap`: 3/3 each.
- **Exe:** `cargo build --locked --release -p victory --features diagnostics`, 60 s, below-normal priority, BUILD-HOLD held. The exe contains the new line text.
  - sha256 **bb1eaa870a3ad8a3c4ee21511575ab7b117e537a0a337800a06a74ad6e407c61**
  - Copies:
    - `W\play-coolfox\mangrove-max-batch4b.exe` (+ .pdb), and `W\play-coolfox\victory-batch4b.exe` (+ .pdb) so the launchers also work there;
    - `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\victory-batch4b.exe` (+ .pdb).
- **Launchers:** `Play-max-batch4b.cmd` and `Play-max-batch4b-dlss.cmd`, identical in both play-coolfox folders.
  - Byte copies of the batch4 launchers with three lines changed: the RUN tag `max-batch4b`, `EXE=victory-batch4b.exe`, and `VICTORY_CACHE_DIR=%W%\bvh-runs\cache-max-batch4b`. That cache folder is new and fixed, and does not exist yet, so the first launch is cold.
  - CRLF on every line, ASCII, no tabs.
  - New switches are left at their defaults (unset).
- **Not run:** the full victory-gpu and victory-shader suites.

## 5. Judge (one cold launch, Play-max-batch4b.cmd, new empty cache-max-batch4b)
- **At world entry:**
  - A `load hold:` line with `opened_by="a loading screen"` (or "the world's first frame"), **0 hole draws dropped** and **cap hit: no**. A few dropped are acceptable only with `stalls_cut` > 0, meaning a single stall reached 20 s.
  - The world-entry `scene start:` line shows `load_hold=true` and close to 0 hole draws dropped past the budget.
  - The loading screen stays up longer: seconds, at most 20 s per stall.
- **First minute:**
  - Holds with `opened_by="streaming in after a load"` and small `load_s` values.
  - The 5 s `hole draws waited` lines show `dropped_past_budget` close to 0.
  - Eye check: no shadow staircase and no missing heads.
- **After 60 s:** cuts show `load_hold=false` and frames are not frozen (level 2, about 310 ms at most).
- **Stop** once the entry hold line, the first-minute lines and the eye check are in.
