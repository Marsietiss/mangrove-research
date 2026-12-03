# FREECAM-1 (impl sub-agent, skunk works: hypothesis -> implementation -> experiment -> verdict)

Branch `exp/freecam`, worktree `build-freecam`, base `0b51433a7` (texcam). Off by default.
No game launched, no push. Builds through `tools\lock` (owner FREECAM).

## Hypothesis
A world-fixed or free camera gives benchmark views that do not move with the player.
The old bench bug teleported the ped while the camera stayed put (BENCH-DESIGN-1.md:
"the user saw the camera not follow the teleport"); same effect wanted on purpose.

## What was built (the quickest mechanism on the checked, known paths)
Two control-port commands, both off by default, plus a world-position CANARY so the
experiment can MEASURE whether the view actually stayed put instead of guessing.

- `camhold {on|off, yaw?, pitch?, degrees?}`: hold the current (or a given) view's
  heading/pitch PERSISTENTLY. Reuses the tested `set_camera` control loop
  (`victory-core::camera`), with a new `persist` flag so the lock never expires on
  its own and keeps correcting against the title's idle drift. `off`/`on:false`/
  `clear` releases it. Freezes ORIENTATION.
- `freecam {on|off, x?, y?, z?, yaw?, pitch?, degrees?}`: hold the view at a
  commanded pose. With `x`,`y` the local ped is teleported there first (the checked
  `CPed::Teleport` path, on foot only), anchoring the view at that world spot; the
  follow camera does not snap to a teleport, so the view stays put. `yaw`/`pitch`
  set the held orientation (default: current).
- Follow-camera auto-center bypass extended to ON FOOT while camhold/freecam is on
  (`victory-hle::mousehook::auto_center_before`). The vehicle-only bypass is
  byte-identical when the mode is off; a reset/blend call (rdx flag) is never bypassed.
- CANARY: the title-thread camera check (`victory-loader` cutscene `camera_gap`)
  now publishes the FINAL RENDERED camera world position (`victory_core::camera::
  set_rendered_pos`). `get_camera` reports `mode` ("off"/"camhold"/"freecam"),
  `persist`, and `rendered_valid`/`rendered_x`/`rendered_y`/`rendered_z`/`rendered_seq`.
  `rendered_valid:false` means NO OBSERVATION (camera bindings absent/unreadable),
  NOT "the camera did not move" (the vacuous-zero rule). The canary needs the
  cutscene watch / start config on so the camera bindings are checked (the bench
  runs with `VICTORY_START_*`, so it is alive there).
- One `tracing::info` line on engage and on disengage.

## How to engage from the control port (127.0.0.1:47800, VICTORY_CONTROL=1)
- Hold the current view: `{"cmd":"camhold","on":true}`
- Hold at angles: `{"cmd":"camhold","on":true,"yaw":90,"pitch":-10,"degrees":true}`
- Free camera at a world spot: `{"cmd":"freecam","on":true,"x":-2029.14,"y":-5326.99,"z":5.98,"yaw":0,"pitch":0}`
- Release: `{"cmd":"camhold","off":true}` or `{"cmd":"freecam","off":true}`
- Read the mode + canary: `{"cmd":"get_camera"}` -> `mode`, `persist`, `rendered_*`.
Needs `VICTORY_NATIVE_MOUSE` on (default) for the angle observation; `freecam` with
x/y needs the teleport hook (`VICTORY_CONTROL_WRITE=1`, supported build, on foot).

## What streaming follows
The view anchor is the PED position. `freecam x,y` teleports the ped, so world
streaming follows the ped to that spot (the checked teleport already does this).
The camera orientation is held; the rendered camera world position is the canary.

## Honest limitation (labelled)
- I_Lim / U_Lim: a TRUE freeze of the rendered camera's WORLD TRANSFORM (position
  fixed while the ped moves freely) needs the camera transform WRITE address. The
  local address file has only the position GETTERS (`cam_gameplay_coord`,
  `cam_rendered_coord`), no setter and no free-cam activation command. So this
  prototype freezes ORIENTATION and anchors position via the ped teleport (which
  the camera does not follow), and MEASURES the rendered position with the canary.
  Whether that is enough for a world-fixed benchmark view is the experiment's
  verdict, not a claim here. Finding the transform write address (static RE of the
  getter handler, or a control-port scan in a run) is the next step if the canary
  shows the position still drifts. NOT declared impossible.

## Off = byte-identical
`mode` defaults 0, `persist` defaults false. With no camhold/freecam engaged:
`camera::correction` is the old one-shot/timed loop; `auto_center_before` is the old
vehicle-only bypass; the cutscene `camera_gap` only adds a read-only publish (no
title write). No new write path runs unless a command engages it.

## Tests (unit, no game)
- `victory-core::camera`: persist keeps the lock past reaching it and past its timer
  (must fail without persist); a plain `set` resets persist; mode + rendered canary
  roundtrip and distinguish no-observation (None != a fake (0,0,0)).
- `victory-gpu host::modmenu::control`: camhold/freecam parse, refusals (no on/off,
  bad angle, no observation yet), engage -> mode/persist/locked, disengage -> off =
  no hold / no lock / mode off.
- check.py line (FREECAM-3): `- 21:14 CHECK build-freecam 0b51433a7+dirty vs base 0b51433a7: shadow 156/0; menu 151/1 (1 known); smoke 336/0; camera 24/0; NO NEW FAILURES; log check-logs\20261203-211118-build-freecam.log`
- Commit `exp/freecam` **4151752a2**. Release exe `freecam-exe\victory.exe` 15556608 B,
  SHA256 **fc1a750ca93ce46d21fda18d8d5208f5165d90c65a002178924bf19d927617e9**.

## Next (experiment)
Run the exe at the shop front, engage camhold, read `get_camera.rendered_*` over a
window: if the rendered world position stays put (and draws are stable), the view is
world-fixed for the pinned-ped timing case. If it drifts, the canary names it and the
transform-write address is the next build. Judge by the canary + matched draws.

## FREECAM-3 (finish): what changed, and how the bench uses it

### Two holes fixed so the held view survives the idle cinematic takeover
The idle cinematic camera pans the view after ~30 s without player input (it voided
the ARCH-2 bench window: jumps of 76/167 deg). The prototype's persist flag kept the
lock past its timer, but two paths still killed the hold:
1. **The divergence backstops dropped a commanded hold.** A constant cinematic pan
   gives a constant tracking error (`err == last err` on every judged observation),
   which trips the gain-independent `STUCK_LIMIT` (and a sign fight trips
   `MAX_STRIKES`). Both called `drop_hold` -> the view was silently released
   mid-window. Fix: when `persist` is on, the backstops **re-learn** (reset sign/gain/
   strikes/stuck, keep the lock) instead of dropping, and keep correcting toward the
   target. Counted in `get_camera` **`relearns`** (reset on engage) so a run sees the
   fight was survived, not a vacuous zero. A plain `set_camera` (persist off) still
   drops exactly as before. MUST-FAIL demonstrated: reverting the persist gate on
   `STUCK_LIMIT` -> `persist_survives_the_idle_cinematic_drift` FAILED ("dropped at
   obs 7"); restored -> green. Positive control `without_persist_the_hold_expires`:
   drop the flag and the same hold expires (past its timer) and is dropped (drift).
2. **The engage race.** `cam_engage` did `set()` then `set_persist(true)` as two mutex
   holds. `camhold {on:true}` at the CURRENT view (target == observed) is `reached` on
   the first correction; a look call between the two calls saw a reached one-shot
   (persist still false) and dropped the lock -> the hold was dead on arrival. Fix:
   `camera::set_persistent` arms the lock and persist under ONE mutex hold. `freecam`
   now validates angles/observation BEFORE teleporting, so a refused command never
   moves the ped.

### Off = byte-identical (verified by reading the diff)
- `camera.rs`: `persist` defaults false; `holding = timed || framed || self.persist`
  reduces to the old `timed || framed` when off; the relearn is gated on `persist`, so
  a plain `set_camera` drops as before. New statics (MODE/RENDERED_*/RELEARNS) are
  read-only reporting unless a command engages them.
- `mousehook.rs auto_center_before`: with mode 0 the bypass decision is the old
  vehicle-only one. The predicates are pure reads (`vehicle_auto_center_disabled` =
  atomic load; `vehicle_seat` reads title memory + a host-side log), and `vehicle_seat`
  is called in exactly the same cases as before; a reset/blend call (rdx flag) is never
  bypassed. The on-foot bypass only runs when mode != 0.
- `cutscene.rs camera_gap`: same `Option<f32>` result. The ONE off-path difference: it
  now also queries the rendered getter when the gameplay getter fails (the old code
  short-circuited). Both are checked no-argument read-only position getters
  (`native()` fails closed on an unchecked key before calling title code); no title
  write. This is needed so the canary publishes None (no observation) instead of a
  stale position when a read fails. Labelled: read-only observation, not a mechanism.
- `control.rs`: camhold/freecam are new commands; nothing runs them unless sent.
  `get_camera` adds read-only fields. The unknown-cmd error text lists the two new
  commands (control-port text, not title-visible).

### How the bench uses it (control port 127.0.0.1:47800, VICTORY_CONTROL=1)
Do NOT edit tools/bench; this is the JSON the bench would send. After warm-up (ped at
the spot, streaming settled, time of day set), INSTEAD of re-issuing a timed
`set_camera` pin every tick:
1. Read the pinned view once: `{"cmd":"get_camera"}` -> take `yaw`,`pitch` (degrees).
2. Engage the persistent hold at that view (one send, not per tick):
   `{"cmd":"camhold","on":true,"yaw":<deg>,"pitch":<deg>,"degrees":true}`
   (or `{"cmd":"camhold","on":true}` to hold whatever the current view is).
   For a world-anchored pose: `{"cmd":"freecam","on":true,"x":-2029.14,"y":-5326.99,"z":5.98,"yaw":0,"pitch":0,"degrees":true}`
   (x/y teleports the ped, on foot, needs VICTORY_CONTROL_WRITE=1).
3. Poll `{"cmd":"get_camera"}` over the timing window (the bench's existing cadence).
4. At the end release: `{"cmd":"camhold","off":true}` (or `freecam`).
IMPORTANT: a plain `set_camera` after camhold RESETS persist and drops the hold; the
bench must not re-issue its old pin while camhold is engaged. The canary needs the
cutscene watch / start config on (`VICTORY_START_*`, which the bench runs) so the
camera bindings are checked; native mouse on (default) for the angle observation.

### Which get_camera fields PROVE the view held (vacuous-zero rule)
- **Observation alive (gate, else VOID):** `rendered_valid == true` AND `rendered_seq`
  GROWS across the window. `rendered_valid == false` or a flat `rendered_seq` = NO
  OBSERVATION (bindings absent/unreadable) -> the arm proves nothing, VOID it. Never
  read a still position from an unobserved canary.
- **Hold engaged and alive:** `mode == "camhold"` (or `"freecam"`), `persist == true`,
  `locked == true` on every poll. If any flips to off/false mid-window, the hold was
  released -> VOID (with the relearn fix this should not happen short of a disengage).
- **Orientation held:** `yaw`,`pitch` stay within tolerance of the commanded target
  (the bench's cam_check deviation). 
- **World position held:** among valid samples, max deviation of
  `rendered_x`/`rendered_y`/`rendered_z` from the first sample < the spot tolerance
  (e.g. 0.5 m). This is the world-fixed verdict for the pinned-ped case.
- **`relearns`:** > 0 means the idle cinematic fought the hold and the hold re-learned
  and survived (the mechanism executed). Cross-check it against the position/orientation
  deviation: relearns growing WITH a stable rendered position = the hold won through the
  takeover; relearns growing WITH drifting position = the hold is fighting but the world
  position still moves (the I_Lim/U_Lim below: orientation hold does not freeze the world
  transform). relearns == 0 with a still view = no fight (calm), not no observation.

### Honest limitation (unchanged, labelled)
I_Lim / U_Lim: this freezes ORIENTATION and anchors position via the ped teleport; a
TRUE freeze of the rendered camera WORLD TRANSFORM needs the transform WRITE address
(the local address file has only position getters). Whether the orientation hold + ped
anchor is enough for a world-fixed benchmark view is the experiment's verdict, read
from the canary above, not a claim here. NOT declared impossible.

### Tooling note (W/tools, not in the repo commit)
- Added a `camera` check group (`-p victory-core --lib`, filter `camera::`, threads 1)
  to `tools/check-groups.json`: no existing group ran victory-core tests, so the camera
  persist tests were never executed by the gate (a test that does not run is not a test).
- Fixed `tools/check.py git()` to `strip('\n')` not `strip()`: the old strip removed the
  leading space of the first `status --porcelain` line, so `changed_files`' `line[3:]`
  chopped the first path's leading char and SILENTLY dropped the alphabetically-first
  changed file (here camera.rs) from group selection. check.py --self-test OK (32 groups).
