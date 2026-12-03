# FREECAM-3-REVIEW (independent; diff 0b51433a7..4151752a2, exp/freecam, build-freecam)

VERDICT: **RUN WITH CHANGES** (bench-side rules only; no code change is needed before the run). P0: none.
Method: read the diff and the surrounding code; graphify explain on src-current for the touched base functions. No build, no tests, no game; exe sha fc1a750c not checked; kit and Exa not used (host-side bench tool, no console guarantee at issue here).

## P1
- **P1-1, the canary can say "held" when the angles were not observed.** `get_camera` yaw/pitch are the follow camera's last values from `observe()`, called only from `auto_center_before` (crates/victory-hle/src/mousehook.rs:293, :310). If that update stops (another director, the idle cinematic: whether it does is U_Lim), yaw/pitch stay frozen on target, `locked`/`persist` stay true, `relearns` stays 0. `rendered_*` is position only (crates/victory-loader/src/teleport/gameplay/cutscene.rs:390-399), so a rotation-only change of the rendered view is invisible. The "fields that PROVE the view held" list in FREECAM-1.md omits `observations`/`looks`.
  Change: VOID the window unless `observations` AND `looks` (already reported; bench.py:1705 `cam_trusted` does this for references) grow between every pair of polls, besides `rendered_seq`. State the result as "follow-camera angles + rendered position held", not "rendered view held".
- **P1-2, "freecam x,y is on foot only" has no guard.** `freecam_command` (crates/victory-gpu/src/host/modmenu/control.rs, new) calls `teleport_command`, and `on_game_tick` calls `CPed::Teleport` with no vehicle or seat test (crates/victory-loader/src/teleport.rs, on_game_tick, `ped_teleport(...)`). Same path as the old `teleport` command, so not a new write; what it does to a seated ped is U_Lim.
  Change: the bench sends `freecam` with x/y only with the player on foot (or add a refusal). `camhold` is unaffected.

## 1. Off byte-identical: yes (RUN)
- camera.rs: `persist` false by default and reset by `Ctl::set`; `holding` and both backstops reduce to the old code. The new statics only report unless a command engages.
- mousehook.rs:315-321: with mode 0 the decision equals the old one; `vehicle_seat()` is still called in the same cases (disabled && rdx==0); rdx reset calls are never bypassed.
- cutscene.rs:390-399: the `Option<f32>` result is unchanged. The one delta: the rendered getter is now also called when the gameplay getter returns no value. `CAMERA_READY` requires all camera keys (cutscene.rs:152-161), so that means a non-finite/failed gameplay read. It is the same no-argument getter the base calls every 5th tick on the same thread; no title write by our code. `native()` fails closed on a missing/mismatched key only (gameplay.rs, `native`/`symbol`), it does not catch a fault inside the handler; the handler body being side-effect free is taken from its use, not verified.
- Other off-path differences: extra `get_camera` fields and the unknown-cmd text (control port only).

## 2. Title memory: no new crash/corruption path found (RUN WITH CHANGES: P1-2)
- Camera write: the existing `set_camera` look-block write (mousehook.rs look_returned), step clamped to 10 deg x gain <= 1; inputs finite, |pitch| <= 1.6, `wrap` is modulo with a non-finite guard (camera.rs:50).
- On-foot auto-center bypass: same `apply_auto_center_hold` writes on the same `camFollowAutoCenter` type from the same call site as the vehicle path, pointers checked; on foot it has not been run in a game by this review (U_Lim).
- Teleport: see P1-2. A refused freecam (bad angle, no observation, no hook) does not move the ped.

## 3. Deadlock / spin: none found (RUN)
`STATE` is held only for arithmetic, no nested lock, no callback; `relearn` returns `Step::None`, no loop. At most one correction per new observation. The 4 s `teleport::wait_for` sleeps on the control thread, not the title thread. An unreachable target means bounded corrections for as long as the hold is on (no thread spin); the yaw/pitch tolerance voids it.

## 4. Canary: distinguishes for position, with the P1-1 gap (RUN WITH CHANGES)
`rendered_valid` false = never read or last read failed; true with a flat `rendered_seq` = stale (tick stopped); only valid && growing seq is an observation (camera.rs `set_rendered_pos`; published every 5th tick, only with the cutscene watch on and camera keys matched, cutscene.rs:430). FREECAM-1.md states that gate correctly. Angles need P1-1.

## Below P1 (note only)
`set_camera {"clear":true}` or a plain `set_camera` after camhold leaves `mode` != 0, so the on-foot bypass stays until `camhold off`; release with `camhold {"off":true}`.
