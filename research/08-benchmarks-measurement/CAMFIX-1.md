# CAMFIX-1: the bench camera spin (run 20261203-150713)

Worktree `build-camfix`, branch `max/camfix` (from `max/count-batch` 684102ee1), commit `03e7e0b24`. Labels: CODE = read in the source, MEASURED = seen in a journal / test, GUESS = not proven.

## Cause

1. CODE: the old loop (`crates/victory-core/src/camera.rs` at 684102ee1, `correction`, line 184) injected the whole `target - observed` error through the look block on every new observation, with no clamp (no limit on the radians per step) and no check whether the error shrank. A wrong gain or sign therefore multiplies the error each observation (error doubles per step with a wrong sign; a block that turns 3x as far also grows it). `wrap()` hides the size, so it shows as endless spinning.
2. CODE: one learned `sign` (line 66) served heading and pitch, and it was learned from a single sample of heading movement only (lines 155-160), with the thresholds `asked > 0.02`, `moved > 0.5 asked`. Any independent movement of the follow camera (the teleport sets the ped's heading, the follow camera swings in behind it) in that one observation can flip it wrongly, and a pitch axis whose convention differs from heading's got the heading's sign. There was no second line of defence: nothing stopped a correction that made things worse.
3. CODE+MEASURED: the bench's reference was bad. `pin()` (bench.py 1170-1175 before the fix) took `cam_ref` from the FIRST `get_camera` after `in_world`; the journal `s1_timing_684102ee1-off-20261203-150712.jsonl` shows `valid:true, yaw_deg:0, pitch_deg:0` there, an exact 0/0 (the camera floats not yet filled in; `observe()` accepted any finite pair, lines 82-90). `set_camera(0,0,hold_ms=12000)` was then re-issued every 15 s. `control.rs:320` passes `now_ms=None`, so the hold is `hold_ms/16` = 750 corrected observations.
4. MEASURED: the reads taken at the next pin were 16.7, -23.2, 84.7, 69.7, 86.8, 132.8, 1.6, -139.1 deg yaw (pitch -8..29.8): the hold did not converge to a fixed point.
5. GUESS: which of (2) actually fired in that run (a mislearned sign from the first sample, the shared pitch sign, or observation lag making the loop overshoot) is NOT proven; the run left no log of the loop's internals and I did not launch the game. The fix covers all three by construction (see mutation results below). Before the bench used `set_camera`, runs used teleport-only re-pins, so the loop was never exercised in a bench.

## Fix (no switch: safety on a path only `set_camera` uses)

`camera.rs` (control loop moved into a testable `Ctl`; the process-wide API is unchanged except `correction` now returns `Step`):
- (b) clamp: `MAX_STEP` = 10 deg per axis per observation (line 28).
- per-axis sign: `sign_h`, `sign_p` learned separately.
- (a) divergence guard (line 177): if the error after a correction is larger than before by more than half the correction, count a strike. Strike 1: flip both signs, or, when the camera turned the right way but too far, halve a `gain` (min 0.25); when the per-axis learner already flipped on that observation, no second flip. Strike 2 (`MAX_STRIKES`): `Step::Abandoned` (lock dropped, learned signs/gain reset to the initial guess, `locked` goes false). Strikes are forgotten at "reached" or after 20 calm observations. Corrections under 0.005 rad are not judged (slow follow-camera drift must not trip it).
- (c) `observe()` (line 251) ignores an exact 0/0 until some non-zero reading was seen, so `get_camera` stays `valid:false` and `observations` 0 at that stage (this also keeps `start_state`'s `follow = seq>0` honest).
`mousehook.rs:189` logs one WARN `set_camera abandoned: diverging` with `before_deg after_deg sign_h sign_p gain target_yaw_deg target_pitch_deg`. `control.rs`: doc comment only.

`tools/bench/bench.py` (backup `bench.py.bak-camfix`):
- `cam_ref` only from `verified_cam()`: two reads 0.5 s apart where `observations` AND `looks` grew, both valid, not exact 0/0 (`cam_trusted`); fixture/spot `camera` still preferred. Unverified: no set_camera that pin, journal `cam_ref ok=false`.
- After each `set_camera`: wait `cam_settle_s` (1.5), read, `cam_check` journal row; if the deviation from the wanted camera exceeds `cam_settle_tol_deg` (10) or is unreadable: `set_camera clear`, journal mark `set_camera_off`, and the rest of the run re-pins by teleport only. `check_journal` then reports `camera_mode` "teleport-only re-pins ...".
- `cam` journal rows now also carry `looks`, `observations`.

## Tests

`cargo test -p victory-core camera::` 13/13 (each with a must-fail case): clamp (`a_step_never_exceeds_the_clamp`), opposite block (`an_opposite_block_converges_or_is_dropped_never_grows`), per-axis sign (`each_axis_learns_its_own_sign`), gain 3 (`a_block_that_turns_too_far_...`), sign flipping every 3 frames (must abandon), 2-observation lag, drift not abandoning, abandon resets learned state, the global 0/0 guard, plus the old one-shot/hold tests ported.
MEASURED mutation runs (code temporarily broken, then restored): guard disabled -> 4 tests fail; clamp removed -> 6 fail; shared pitch sign -> 2 fail.
`bench.py --self-test`: SELF-TEST OK, 110 checks (101 before; +9: 0/0, looks/observations not growing, invalid, missing counters, yaw wrap, unreadable, set_camera_off recorded).

## Check line (tools\check.py build-camfix)

- 15:39 CHECK build-camfix 684102ee1+dirty vs base 84c2eda0b: shadow 156/0; menu 150/1 (1 known); smoke 336/0; refreshclass 74/0; coz 15/0; NO NEW FAILURES; log check-logs\20261203-153349-build-camfix.log
(Ran on the uncommitted tree; the commit is exactly that tree. The check groups do not include the victory-core camera tests; those were run separately as above.)

## Build

`cargo build --release` through the lock, exit 0, 49 s: `build-camfix\target\release\victory.exe`, 15669248 B, SHA256 `3A48ABC9C43C84D466CDDC6C18395BA12FB9F428A6D2B4E86B2ECB0DDBF8456B`. Not launched (rule). Stage a fresh byte copy for a run.

## Open

- `set_camera` still uses `hold_ms/16` observations when the engine clock is unknown; unchanged.
- Untested in the game: the first live use should read the log for the WARN line and the bench journal's `cam_check` rows.

## Round 2 (CAMFIX-2, 2026-12-03 16:05): the two P1s of CAMFIX-REVIEW-1 + the P2 strike flip

Commit `6faa07464` on `max/camfix` (on top of `03e7e0b24`). `camera.rs` only in the repo; `tools/bench/bench.py` is outside git (backup `bench.py.bak-camfix2`, the concurrent BENCH-PREP eval_check/expect_fail edits kept). Labels: CODE = read in the source, MEASURED = in a test run.

### P1-1 / P1-1b (camera.rs): gain-independent no-progress backstop
- CODE: the sign learner (`mh.abs() > 0.5 * l.eh.abs()`) and the growth guard (`err > l.err + 0.5 * asked`) share the 0.5 factor, so a wrong-sign axis whose block moves <= half the asked delta evades both and the error grows every observation (a spin); a loop gain of 2 gives `err == l.err`, a constant-amplitude oscillation the guard never fires on.
- Fix: new `STUCK_LIMIT = 4` and a `stuck` counter on `Ctl`. After the guard, on each observation with `asked > JUDGE_MIN`, `err >= l.err` increments `stuck`, a real reduction resets it; at 4 it drops the hold through the same `Step::Abandoned` path (factored into `Ctl::drop_hold`, reset signs/gain, `lock = None`), so `mousehook.rs` logs the same WARN `set_camera abandoned: diverging`. `stuck` resets on `reached` and in `set`. No new threshold on `asked`; slow drift (`asked <= JUDGE_MIN`) is never judged, so the drift test still holds.
- MEASURED must-fail: `a_wrong_sign_small_gain_block_is_dropped_not_spun` (plant sign -1/-1, gain 0.3) and `a_constant_amplitude_oscillation_is_dropped` (gain 2). With `STUCK_LIMIT` temporarily set to 1_000_000 both FAIL (the oscillation is never dropped; the small-gain wrong sign runs the pitch error away to 39.67 deg), the other 14 pass; restored -> 16/16.

### P2 (camera.rs): a strike flips only the faulty axis
- CODE: the `!learned` flip branch flipped both `sign_h` and `sign_p`. Now it flips only the axis whose own movement was opposite to what it was asked (`mh * l.eh < 0` for heading, `mp * l.ep < 0` for pitch).
- MEASURED must-fail: `a_strike_flips_only_the_axis_that_moved_opposite` (heading moved opposite by less than half so the learner stays silent, pitch overshot in the asked direction; the combined error grew enough for a strike). With an extra both-flip mutation it FAILS (`sign_p` -1, expected 1); restored -> pass.

### P1-2 (bench.py): windowed camera-mode mark + per-tick cam rows
- `hold_for` writes a `cam` row (valid/yaw/pitch/locked/looks/observations) on EVERY stats tick, not just per pin, so `check_journal`'s wrapped `camera_dev_deg` sees the whole window and a hold that passes the 1.5 s settle check but oscillates later is visible. The pin `cam` row also carries `locked` now.
- `check_journal` finds the `set_camera_off` mark, records `facts['camera_mode_changed_at'] = iso(t)`, and VOIDs the arm (`camera mode changed inside the measurement window ...`) when the mark falls in `[w0, w1]`. A warm-up mark (before w0) is the normal safe fallback: recorded, not VOID. The deviation check already used all in-window `cam` rows; the per-tick rows now feed it.
- MEASURED: `--self-test` OK, 131 checks (was 127; +4: in-window mark VOID, warm-up mark no-VOID, `camera_mode_changed_at` recorded, dense per-tick rows catch a mid-window deviation). Must-fail: disabling the in-window VOID (`and False`) fails the in-window check (130 passed, 1 FAIL); restored -> 131.

### Check line (tools\check.py build-camfix)
- 16:03 CHECK build-camfix 03e7e0b24+dirty vs base 684102ee1: shadow 156/0; menu 150/1 (1 known); smoke 336/0; NO NEW FAILURES; log check-logs\20261203-155846-build-camfix.log
(Ran on the uncommitted tree, which is exactly commit 6faa07464. The check groups do not include the victory-core camera tests; those ran separately: 16/16.)

### Build
`cargo build --release` through the lock, exit 0, 54 s, reused `build-camfix\target`: `target\release\victory.exe`, 15549440 B, SHA256 `8FBFA7DD26DDB21695B69A10845DB688F3612365ECE53F05B0D6E75C46261CC2`. Not launched, not pushed (rule). Stage a fresh byte copy for a run.

### Still open / not done
- The reviewer's other P2s were out of this brief's scope and are NOT changed: `cam_trusted`'s unconditional 0/0 clause (redundant with the library gate), the `observe()` 0/0 gate's default-path effect on `get_camera` validity / `start_state.follow` (the CAMFIX-1 "only set_camera uses it" wording is still inaccurate), and factoring `pin()`'s reference decision into a pure helper.
- Untested in the game: the title's actual block gain G is still unmeasured (P1-1 reachability remains GUESS); the backstop bounds it by construction regardless.
