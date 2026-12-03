# CAMFIX-REVIEW-1: independent review of the camera-hold fix

Independent review, not the author. Read-only: no cargo, no game, no commits, no edits. PC clock 15:46, 2026-12-03.

Reviewed:
- `ext/VIctory` commit `03e7e0b24` on `max/camfix` (base `684102ee1`): `crates/victory-core/src/camera.rs` (rewritten loop), `crates/victory-hle/src/mousehook.rs` (Step match + WARN), `crates/victory-gpu/src/host/modmenu/control.rs` (doc only, confirmed).
- `diff tools/bench/bench.py.bak-camfix tools/bench/bench.py`, camera hunks only. Another agent may be editing bench.py for eval_check/expect_fail; the line numbers below are as read at 15:46 and may shift.
- Journal `tools/bench/journal/s1_timing_684102ee1-off-20261203-150712.jsonl` (the spin run).
- `CAMFIX-1.md` (author note), `CONDUCTOR.md` (refute lenses).
- Consumer check: `mousehook.rs`, `start_state.rs`, `control.rs`; the recipes (`camera: null` in all four, so `pin()` always goes through `verified_cam`).

Labels: CODE = read in the source, MEASURED = in a journal/test, GUESS = not proven.

## Verdict: RUN WITH CHANGES

No P0: nothing here touches memory, the copy path, or the default look injection, and the bench's own fallback disables a spinning `set_camera` at the warm-up pin (before the measured window). But two P1s keep the author's "bounded by construction" claim from being true and keep the harness from attesting the camera it claims to hold. Both are cheap. If the user prefers to run anyway, the gross spin is unlikely to reach the window (fallback fires in warm-up) and the mode is recorded, so a run is still interpretable, but it would not prove the camera was held.

## (1) Can the hold still oscillate or spin under any sign/gain/lag combination?

**Yes. One unbounded, undetected spin path remains, and one bounded oscillation path is not dropped.**

P1-1 (unbounded spin, CODE; reachability GUESS): the per-axis sign learner and the divergence guard use the **same** 0.5 factor against the same quantity, so a wrong-sign axis whose block moves **less than half** the asked delta is invisible to both. Then the error grows every observation and nothing ever fires.

- Learner: `camera.rs:168` (heading) and `:172` (pitch) require `mh.abs() > 0.5 * l.eh.abs() && mh * l.eh < 0.0`.
- Guard: `camera.rs:177` requires `err > l.err + 0.5 * asked`.
- Plant with magnitude gain G, wrong sign: observed movement on that axis = `G * |l.eh|`. Both conditions become `G > 0.5`. For `G <= 0.5` neither fires. Growth is `G * |asked|` per observation, and once the error exceeds `MAX_STEP` the clamp (`camera.rs:28,232-233`) fixes `asked` at 10 deg, so the camera turns up to `G * 10 deg` **away** from the target every observation, forever.
- `reached` (`camera.rs:218`) never true, so the one-shot path also never ends; for `hold_ms=0` with `now_ms=None` this is an infinite correction loop, not a bounded hold.
- Combined-axis case: because the guard compares the hypot of both axes to `0.5 * hypot(asked)`, a single wrong axis with `G <= 0.5` still evades it while the other (correct) axis shrinks, which is the common pin case (pitch near the target, heading far).
- Reachability is GUESS: the title's actual block gain is not measured. But the whole lesson of the refute discipline is that an unmeasured gain must not be assumed `> 0.5`, and smoothing/a follow-camera lag can plausibly put it below 0.5.

Smallest fix: add one gain-independent progress test. Keep a small counter; on each observation with `asked > JUDGE_MIN`, if `err >= l.err` (no reduction) increment it, else reset it; at, say, 4 consecutive no-progress observations return `Step::Abandoned` (or count a strike). This catches every wrong-sign/small-gain runaway without loosening the drift tolerance (single noisy observations and the `drift 0.004` test never reach 4). It does not need a new threshold on `asked`.

P1-1b (bounded oscillation, CODE): with correct sign, an effective loop gain of exactly 2 (plant gain 2, or L corrections in flight at lag L with `L * G * gain = 2`) gives `e -> -e`, a constant-amplitude oscillation near `MAX_STEP`. `err == l.err`, so the guard never fires, and `reached` never true, so the loop runs to the hold's end. It is bounded (about 10 deg), not a spin, but the "hold" is not a hold and the camera moves for the whole 12 s. Caught by the bench only if the camera is sampled while it moves (see Q4). Same smallest fix (the no-progress counter resets only on **reduction**, so a constant-amplitude oscillation trips it).

(Not a hole, for the record: a lag of 2 can make a correct sign look wrong right after an overshoot, exactly the user's hypothesis, because an in-flight correction moves the camera in the old direction while `l.eh` has the reversed error sign (`camera.rs:164,168`). That false flip then drives growth, which for `G > 0.5` clears `0.5 * asked` and ends in `Step::Abandoned` on the next growth (`camera.rs:181-194`). So lag+false-flip ends safe for `G > 0.5`; it only becomes a spin through the `G <= 0.5` blind spot above.)

## (2) Wrap-around at +-180: is the error wrapped everywhere?

Yes, no hole found.
- `eh = wrap(lock.heading - h)` at `camera.rs:160`; `mh = wrap(h - l.h)` at `:164`; `lock.heading` is wrapped in `set` (`camera.rs:304`).
- Pitch is not wrapped, correctly: `control.rs` bounds pitch to `|p| <= 1.6` (`camera_target`), and `ep`/`mp` are pitch differences, so no wrap is needed.
- Bench: `cam_deviation` wraps yaw with `(dy + 180) % 360 - 180` (`bench.py:1107-1110`); `check_journal`'s in-window camera spread also wraps (`bench.py:542`). The new self-test checks 179 vs -179 = 2 deg.
- `Abandon.before/after` are scalar magnitudes, fine.

## (3) Can a legitimate 0/0 camera be refused forever (stuck invalid)?

In the **library**, no: `SEEN_NONZERO` latches on the first non-(0,0) reading (`camera.rs:260-262`), and a genuine 0/0 after that is accepted (covered by the test that observes 0.5 then 0/0 and expects `Some((0.0,0.0))`). The only library edge is a camera whose **first and only** real reading is exactly 0/0 and never moves: `SEEN_NONZERO` never latches, `get_camera` stays `valid:false` indefinitely. That is safe (set_camera is refused, bench falls back) but it is a real stuck state. P2, smallest fix: none needed if acceptable; otherwise latch on a finite reading after a short delay, or expose `looks > 0` as a secondary "hook alive" signal. Not worth changing now.

In the **bench**, yes, a legitimate 0/0 is refused forever by `cam_trusted` (`bench.py:1091-1104`), which rejects any read with `yaw_deg == 0 and pitch_deg == 0` unconditionally. That was written to reject the load-screen zero, but the library now already refuses that zero, so the Python clause also rejects a **genuine** 0/0 pin (yaw 0, pitch 0) forever. P2, smallest fix: drop the unconditional 0/0 clause from `cam_trusted`. The library's `SEEN_NONZERO` gate plus the requirement that `observations` **and** `looks` both grew (`bench.py:1100-1103`) already exclude the load-screen zero (it no longer increments `observations`), so the clause is redundant and only harms a real 0/0 fixture.

## (4) Does the fallback ever re-enable set_camera, and is the mode change marked?

- Re-enable: no. `cam_off` is set true once (`bench.py:1225`) and every later `set_camera` is gated on `not cam_off` (`bench.py:1210,1216`); nothing resets it. `verified_cam` is retried only while `cam_off` is still false and no camera reference exists, which is re-verification of the reference, not re-enabling `set_camera`.
- Marking: yes, but only at run level. One `mark/what=set_camera_off` row is written (`bench.py:1227`), and `check_journal` turns its presence into the single string in `facts['camera_mode']` (`bench.py:537-538`). Two gaps:
  - P1-2 (analysis): the mark is not windowed or segmented. `check_journal` scans the **whole** journal for the mark (`:537`, not `rows`/`in_win`), so a `set_camera_off` that happens **inside** the measured window labels the whole run "teleport-only", pooling frames from before and after the switch, and frames shot while the camera was still being corrected. Nothing reports "camera mode changed at t inside the window".
  - The fix leans on a single 1.5 s sample (`bench.py:1218-1224`) to decide convergence. `cam` rows are written only inside `pin()` (`bench.py:1229`), i.e. about once per dwell, so a window of `window_s` with `repin_s` 12 s can contain ~1 camera sample and `check_journal`'s `camera_dev_deg` (`:540-545`) is computed over that. A camera that passes the 1.5 s check but oscillates later in the hold is invisible to analysis.
- Smallest fix for both: write a `cam` row on every stats tick in `hold_for` (`bench.py:1253-1254`), and in `check_journal` record `camera_mode_changed_at` (and optionally VOID if the mark's `t` falls in `(w[0], w[1])`). That gives the existing wrapped `camera_dev_deg` check the whole window's samples at negligible cost.

Note: because `pin()` is called on the first `hold_for` iteration (`last_pin = 0`), the first `set_camera` and its 1.5 s check happen in warm-up, before `w0` (`bench.py:1242,1257-1260`). So a gross spin is normally disabled before the window starts. That is why this is P1, not P0.

## (5) Do the tests fail on the old code (would they have caught the spin)?

Mostly no, and the must-fail evidence rests on the author's mutations, not on old-code runs:
- The camera tests (`camera.rs` tests) are written against the **new** `Ctl`/`Step`/`Plant`. The old code had no `Ctl`, no `Step`, no injectable plant, so these tests cannot compile or run against `684102ee1` and are not old-code regression tests. They are new-loop tests.
- The genuine must-fail controls are the author's mutation runs (guard off -> 4 failed, clamp off -> 6, shared pitch sign -> 2). Those are legitimate: they show each new mechanism is load-bearing. MEASURED by the author, not re-run here.
- Coverage gap tied to Q1: no test uses a **wrong-sign plant with gain `<= 0.5`** (the `a_block_that_turns_too_far` test uses gain 3, the opposite-block test uses gain 1). So the suite cannot catch the P1-1 spin. The lag test (`lag = 2`) exists and asserts "abandoned or final_err <= 0.05", which is reasonable for `G > 0.5`.
- The bench self-tests (`bench.py:1537-1544`) test the helpers `cam_trusted`/`cam_deviation`, not `pin()`. They would not catch a regression that reintroduces an unverified read in `pin()` itself, and the "must-fail" 0/0 case is a property of `cam_trusted`, not of the orchestration that the bug actually lived in. P2, smallest fix: factor the pin's reference decision (what would `pin` choose given these reads?) into a pure helper and assert that a run whose only reads are 0/0 or non-growing never issues `set_camera`.

## (6) Is the default path (no set_camera call) unchanged?

- Look injection: yes. When no `set_camera` is pending, `LOCKED` is false (`camera.rs:318`), `correction` returns `Step::None`, and the hook maps it to `None` (`mousehook.rs:193`); no delta is added. Same as the old `Option` path.
- But the author's claim of "safety on a path only set_camera uses" is **not accurate** for the 0/0 gate: `observe()` (`camera.rs:251-267`) runs on the **default** path. `observe_camera` (`mousehook.rs:291-305`) is called unconditionally from `auto_center_before` (`mousehook.rs:307-309`), which is installed whenever native mouse is on (`mousehook.rs:757`, and native mouse is on unless `VICTORY_NATIVE_MOUSE=0`, `gameinput.rs:825`). So the 0/0 gate changes, with no switch:
  - `get_camera` `valid` now stays false until a non-(0,0) reading (documented in `control.rs`).
  - `start_state`'s `follow` signal (`start_state.rs:72`, `Some(seq)` only if `seq > 0`) is now silent until a real reading; the driver's `follow_seen` evidence (`victory-core/src/start/driver.rs:282-285`) no longer counts the load-screen zero as follow evidence. This is arguably more honest, but it is a default-path behavior change on the start-state heuristic, and it is not behind a switch.
  - P2, smallest fix: none required if the start-state effect is intended; but correct the CAMFIX-1 wording and add the `follow`/start-state change to the note so the next reviewer does not rely on "only set_camera uses it."

## Findings summary

- P0: none.
- P1-1 (spin, CODE; reachability GUESS): learner (`camera.rs:168,172`) and guard (`:177`) share the 0.5 factor, so a wrong-sign axis with block gain `<= 0.5` spins unbounded and undetected. Smallest fix: a gain-independent no-progress counter (abandon after ~4 observations with `asked > JUDGE_MIN` and `err >= l.err`).
- P1-2 (analysis/attestation): `set_camera_off` is a run-level string (`bench.py:537-538`), not a window segment; `cam` rows are per-pin (`:1229`), so an oscillation inside the window is invisible and frames before/after a mid-window mode change are pooled. Smallest fix: a `cam` row per stats tick (`:1253-1254`) plus a `camera_mode_changed_at` fact (VOID if inside the window).
- P2: legitimate 0/0 refused by `cam_trusted` (`:1091-1104`); drop its unconditional 0/0 clause (redundant with the library gate).
- P2: `observe()` 0/0 gate is not switch-gated and changes the default path's `get_camera` validity and `start_state.follow`; correct the note.
- P2: a strike flips **both** signs (`camera.rs:201-202`) even when only one axis was wrong; bounded by abandon, but a one-axis fault drops the whole hold. Smallest fix: flip only the axis whose own movement was opposite.
- P2: bench self-tests cover helpers, not `pin()`; the unverified-reference bug could regress unnoticed.

## What I tried and could not break

- Wrap at +-180: error and bench deviation both wrapped, no hole.
- Correct sign with any gain > 1 but <= ~2.5: self-limiting once the clamp saturates (error falls by `G * MAX_STEP` per observation), so not a spin; the guard catches the larger gains.
- Drift on a good hold: `drift 0.004` per observation is below `JUDGE_MIN`, and the guard's `0.5 * asked` margin does not trip; the test covers it.
- `set_camera` before a real reading: refused by `control.rs` (`o.angles` is `None` until a nonzero), so the load-screen zero cannot be commanded.
- 0/0 after a real reading: accepted by the library (test).

## What I did not check

- Did not run `cargo test`, `bench.py --self-test`, `tools/check.py`, or the game (read-only brief). The author's mutation and check numbers are quoted, not reproduced.
- Did not measure the title's actual block gain `G` (needed to say whether P1-1 is reachable in this game); GUESS stands.
- Did not review the non-camera hunks of the concurrent bench.py edit (eval_check/expect_fail).