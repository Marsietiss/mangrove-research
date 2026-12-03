# BENCH-STEP-1: stepped-teleport streaming fixture for the bench (implementation sub-agent, 2026-12-03)

Task: a repeatable STREAMING test. Move the player in small fixed steps along a path (25 m every
0.25 s = 100 m/s) so data streams continuously and identically every run. Added to
`tools\bench\bench.py` (backup `bench.py.bak-step`, pre-edit sha 184e7962…). Recipe
`tools\bench\recipes\s6-stepstream-0b51433a7.json`. No game launched, no `bench.py run`, no cargo,
no commits. Coordination: BENCH-S5 was writing `s5-timing-0b51433a7.json` concurrently; I re-read
bench.py before each edit, touched only my own recipe, and used distinct run folders (`stepstream-*`).

Labels below: CODE = read in the pinned tree `build-texcam` (0b51433a7); MEASURED = user/run record;
GUESS = inferred, not verified; I_Lim / U_Lim per the standing impossibility rule.

## 1. What was built

Pure helpers (self-tested, no I/O):
- `step_plan(waypoints, step_m, step_s, repeats, direction)` — interpolates a polyline into fixed
  ARC-LENGTH steps (3D `math.dist`). Steps at k*step_m, k=1..floor(L/step_m); waypoint 0 is the
  warm-up start (k=0); the final partial segment is dropped. z is interpolated linearly between the
  waypoints' known z samples. `heading_deg` = segment bearing atan2(dy,dx). `direction='pingpong'`
  reverses every other repeat (heading +180). Returns positions + a flat traversal-order step list
  `{k, repeat, seq, t_off, x, y, z, heading_deg}`. Refuses bad input (must-fail cases tested).
- `step_verdict(plan_steps, rows, pos_tol_m, late_s, bad_frac)` — a planned step with NO journal row,
  a refused teleport (ok False), or a late one (late_s > threshold) VOIDs the arm (no silent skip).
  A readback off the commanded point by > pos_tol_m, or an invalid readback, marks that STEP bad
  (counted, NOT VOID); the arm VOIDs only if bad/total > bad_frac (default 10%). This is the MAX
  traffic add-on: one car/ped/ground-snap deviation does not kill the arm.
- `step_stream_metrics(step_rows, ft_rows, spike_ms)` — per-arm pooled p50/p99/max ms, frames > 50 ms
  (exact sum of per-second over-50 counts), worst 1 s window (the row with the largest max), and a
  per-step-index profile across repeats: ms_median, draws_median, **draws_spread (max-min per-repeat
  draws = the traffic noise figure)**, frames_median, bad count. `traffic_noise_draws` = median spread.
- `start_state_facts(log, journal, w)` — on foot vs in vehicle, READ from the log seat/start markers
  and the driver's get_stats seat row, RECORDED for every arm. 'unknown' = no observation, never read
  as on-foot.

Integration:
- `parse_log` now collects the per-second pace distribution rows (`frame pace per second: …`).
- `validate_recipe` accepts/validates `fixture.step_route` (kind must be moving), `fixture.start_state`,
  and per-arm `step_s`/`repeats` overrides.
- `postcheck` records `facts.start_state` for every arm; a step route requires seat=none (VOID otherwise);
  legacy recipes with no seat reader record 'unknown' as a WARNING (so existing replays stay green).
- `analyze_one` builds `res.step_stream` (plan, verdict, metrics, ft_source) and adds step VOID problems.
- `compare` refuses arms whose recorded start state differs (on-foot vs in-vehicle: never a silent mix).
- `cmd_run` branches to `step_walk` for a step_route fixture: warm-up at waypoint 0 (existing
  keepalive/re-pin machinery), then per repeat re-pin to waypoint 0 and walk the steps on an ABSOLUTE
  schedule (t0 + seq*step_s), camera pinned to the path heading. Per step it journals commanded /
  landed / readback position, dev, ok, lateness, frames_begun, draws, the get_stats pace snapshot, seat.
- `print_result` prints a step summary.

Self-test: **220 checks pass (177 existing + 43 new)**, all green. New cases cover interpolation, step
count, timing, pingpong, must-fail inputs, VOID on refused/late/missing, BAD-step share gate, metrics
on a synthetic row set incl. one spike (max 120, over50=3, worst 1 s), per-step draw spread, repeats
medians, start-state read/unknown, a full synthetic step run (OK + seated VOID + refused VOID),
compare mismatch refusal, and the live driver via a fake port (seat guard + per-step journal).

Recipe s6: exe pinned as s3 (build-texcam 0b51433a7, SHA256 524E1AA5…DEE5). Arms `split` (cause-split
prep timers on), `step100` and `step50` (control-only, 25 m / 0.25 s and 25 m / 0.5 s). Order
ABCABC = two runs of each arm (the REPEATABILITY probe: two runs of the same arm must agree before any
A/B). `claim=count` so residency-mode/clock changes during streaming are WARNINGS, not spurious VOIDs
(the per-step metrics are the deliverable, not a clean still-view ms verdict). Run folders
`rel045-dev2-check\stepstream-split` and `stepstream-control` (copied from cause-texcheck: pinned exe,
launchers, clock mod-addresses), CRLF my-settings.txt, eye-queue entries added. **Preflight on `split`
passes with no problems on a calm machine** (verified by injecting a calm state; exe + settings bytes
checked clean against the real folder). The live preflight currently refuses ONLY on machine state:
BENCH-S5's s5 game is up (GAME-LOCK, 0.3 GB RAM) — environmental, not a recipe defect.

## 2. Teleport semantics found (CODE, pinned tree)

Path: control port `teleport` (`victory-gpu/src/host/modmenu/control.rs:328 teleport_command`) ->
`victory-core/src/teleport.rs:140 submit` / `:192 wait_for` -> main-thread hook
`victory-loader/src/teleport.rs:153 on_game_tick`.
- **heading is RADIANS** (control.rs:342, "the ped's facing", default 0). The bench converts the
  path bearing with `math.radians`.
- **z is used EXACTLY when given** (teleport.rs:223 `opt_z.unwrap_or_else(...)`). Omitted z falls back
  to the title's coarse quantized heightmap + 3 m, or 50 m if absent (teleport.rs:110/223-227). So our
  steps give z explicitly (interpolated from known samples); there is NO ground snap on a given z.
- The hook always targets the **local player PED**: `FindLocalPlayer` (RVA 0x04f8c6a0,
  teleport.rs:187-189), reads `CPed+0x70` sector-encoded WorldPos and publishes it as live_pos
  (teleport.rs:214-217) every tick. It calls `CPed::Teleport(ped, [x,y,z,0], heading, 0,1,1,1)`
  (teleport.rs:232). **No seat check, no vehicle handling.** The four trailing flags are unnamed in our
  code (GUESS: snap/keep flags; their effect is the title's ABI, U_Lim).
- The teleport REPLY returns the **commanded** xyz (teleport.rs:233-235 sets live_pos and finish to the
  asked values), NOT a re-read. The TRUE landed position is observed on the NEXT tick via
  `get_position` (control.rs:239 -> live_pos). The driver therefore reads back with `get_position`
  after each step and computes dev against the commanded point.
- `hold_frames` default = 45 for a hop > 300 m else 0 (control.rs:347-359), max 600. A new `submit`
  REPLACES the pending request, so steps (hold_frames 2) are not blocked by the reposition's hold.
  `wait_for` waits up to 4 s for the main tick (control.rs:361); "timed out waiting for main game tick"
  is the refusal the bench retries.
- **Teleport does NOT work while seated (MEASURED, user).** Consistent with CODE: the hook teleports
  the ped, and the start-state driver always presses F to leave a vehicle FIRST
  (start_state.rs:112-115 PressLeave). The step route is ON FOOT only.

## 3. Start-state guard (MAX add-on: the player-spawning-in-a-car problem)

History: `MAX-ABHARNESS-1.md` §2c/§3 — the free-roam save sometimes loads in a car; the ab harness
start state presses F ("start state: in a vehicle: F pressed" -> "vehicle seat state changed seat=None"),
and a pinned save (`W\saves-pinned`) was the planned fix.

**bench.py had NO start-state guard before this change**: `cmd_run` only pressed menu keys until
`get_position` was valid (in_world); it never read the seat or pressed F. The game's own start-state
driver (`VICTORY_START_*`) does that, but the bench recipes did not enable it.

Now (CODE):
- `vehicle_seat()` (`victory-hle/src/mousehook.rs:710`) reads the seat from title memory and logs
  "vehicle seat state changed seat=…" on every CHANGE (:732-734). It runs from the input poll/camera
  hooks whenever the native mouse hook is on. BUT `LAST_LOGGED_SEAT` inits to 0 (None) (:79), so an
  on-foot load with no seat change logs NOTHING — the log alone cannot attest on-foot.
- `get_stats` exposes `seat`/`paused` only when the reader is registered, and the reader is registered
  ONLY if `VICTORY_START_*` is configured (mousehook.rs:774-775 -> start_state.rs:240-242). So the s6
  recipe sets `VICTORY_START_SPOT/-ONFOOT=1/-CLOCK=12/-CAMERA=gameplay`: the game's driver guarantees
  on-foot at waypoint 0 (presses F if seated, gives up after 3 tries -> "start state NOT reached"),
  and get_stats then exposes seat for the bench to read.
- The driver reads get_stats seat at walk start, journals a `seat` row, and **Refuses (VOID) if seat !=
  none** (seated OR unattested). postcheck records `facts.start_state` for EVERY arm; a step route
  requires on_foot; `compare` refuses arms whose recorded seat differs. Legacy recipes record 'unknown'
  as a warning (no silent mix, no spurious VOID of old replays).

Requirement met: start state is READ from the log/hook, RECORDED per arm, must be the SAME in every
arm, mismatch = VOID/refused with reason.

## 4. Idle cinematic camera vs stepped teleports

User facts: the idle cam starts only when the player is idle ON FOOT (~44 s stillness, BENCH-KEEPALIVE);
never in a vehicle; moving the camera does not reset it, moving the player does. The bench's own
recorded finding (keepalive docstring, CODE comment) is that **teleport RE-PINS alone do not reset it**
(that finding is for same-spot re-pins). Whether a stepped teleport that actually DISPLACES the player
25 m counts as "movement" to the title's idle detector is **U_Lim** (title-side logic, not in our code;
our hook only writes the ped position).

Why it is nonetheless safe at 4 steps/s (CODE + timing argument):
- A repeat is n*step_s = 7*0.25 = 1.75 s (100 m/s) or 3.5 s (50 m/s), far below the ~44 s stillness
  threshold, so the idle cam cannot START mid-repeat even if teleports do not count as movement.
- Between repeats the driver re-pins via `pin()`, which presses W (keepalive, 1500 ms) — real player
  movement that resets the idle timer — then teleports back to waypoint 0.
- Warm-up (120 s at waypoint 0) uses the existing `hold_for` re-pin loop with keepalive capped at 20 s,
  so the idle cam cannot start during warm-up either.
- `idle_cam_check=true` is set on the fixture as a net: with dense step teleports the grace window
  ignores heading jumps (the fixture's own), but round-preset parking (the idle cam signature) is still
  flagged. No W press is interleaved BETWEEN steps (it would break the 0.25 s schedule); it is not
  needed at this step rate for the reason above.

## 5. Collisions: z offset / vehicle (MAX add-on, CODE/GUESS)

- **Small z offset (+1 m):** z is used exactly when given (CODE, §2), so commanding z = road_z + 1
  places the ped 1 m above the sampled road. Whether that avoids car/ped collisions is **GUESS/U_Lim**:
  cars are ~1.5 m tall (1 m may still intersect), and `CPed::Teleport`'s trailing flags (0,1,1,1) may
  snap to ground (undoing the offset) or let the ped fall 1 m (a landing/ragdoll). Not verified. The
  robust mitigation is the readback tolerance + bad-step counting (§1), not a z trick.
- **Keeping the player in a vehicle:** NOT possible for stepping — teleport does not work seated
  (MEASURED). An in-vehicle step route would need a vehicle-entity teleport path (§6), not built.

## 6. Research only (no build): player entity, and could the path reach the VEHICLE?

- How teleport/get_position find the player (CODE): `FindLocalPlayer` (RVA 0x04f8c6a0,
  victory-loader/teleport.rs:15/187-189) returns the local player PED; `CPed+0x70` is the sector-encoded
  WorldPos (:41-47/214-217); live_pos is published every tick and read by get_position. The ped is
  verified (vtable inside the image) before any call.
- Could the same path reach the vehicle's position? The hook only resolves the PED. A seated ped's
  current vehicle is a separate CVehicle entity reachable via a ped->vehicle pointer at an offset our
  code does NOT read (U_Lim: the offset and the CVehicle matrix layout for title 1.0.2.1 are not
  located/verified in our tree). Two candidate routes, both **I_Lim** (implementable, not built):
  (a) read the ped's vehicle pointer, then write the vehicle's world matrix via the control port
  `write_memory` (control.rs:55/192, allow-list `modmenu/memory.rs`) — needs the address in the
  allow-list and the correct matrix offset; (b) call a `CVehicle::Teleport`-style function if one exists
  (U_Lim: not located). Whether writing the matrix moves the vehicle cleanly without physics rejection
  is **U_Lim**. So a later in-vehicle step route is possible in principle (I_Lim) but unproven (U_Lim);
  do not build now. The on-foot route is the supported one.

## 7. Research only (no build): where the title gets time / randomness in our HLE (MAX add-on 4)

graphify-code first (query "QueryPerformanceCounter KeQuerySystemTime RtlRandomEx system time
randomness" on docs/graph/src-current), then verified by grep in build-texcam:
- The HLE import dispatch is **override-or-passthrough**: `registry.rs:56 lookup(dll,name)` returns our
  implementation only for names registered in `modules::all`; everything else falls through to the
  HOST's real DLL export. The test `host_lookups_by_name_get_our_overrides`
  (`victory-hle/src/modules/kernel.rs:803-806`) proves it: `CreateFileW` is overridden, but
  `GetTickCount` resolves to the host's real `GetProcAddress(kernel32, GetTickCount)`. `host.rs:189`
  (`victory-hle`) is the host lookup path. **No time or RNG import is registered as an override**
  (grep found none), so the title reads the HOST's real clock / QPC / system time.
- RNG: `victory-hle/src/modules/rpcrt4.rs:50 random()` fills GUID bytes from the host CSPRNG
  (`BCryptGenRandom`, BCRYPT_USE_SYSTEM_PREFERRED_RNG). The title's traffic/AI RNG is internal title
  code, not located in our tree (U_Lim).
- Could an off-by-default switch pin them so traffic repeats? **I_Lim**: the registry mechanism exists
  (registry.rs:56) — we could register deterministic overrides for the time imports
  (QueryPerformanceCounter / GetSystemTimeAsFileTime / GetTickCount) returning a fixed or
  frame-advanced clock, behind a switch off by default. **U_Lim**: whether that makes TRAFFIC repeat is
  unproven — the title may seed its RNG once at load (pinning time after load will not reseed it), may
  draw other entropy (host CSPRNG, ASLR, frame timing), and the traffic spawn/AI logic is untraced. So
  pinning the time source is implementable (I_Lim); traffic determinism from it is not established
  (U_Lim). Do not build.

## 8. Path choice (which points and why)

Waypoints: **road-artifact spot (-2292, -5547, 3)** -> **heavy spot (-2099.18, -5535.08, 5.81)**.
- Both are recorded, used coordinates with sampled z: road spot is CONFIRMED road
  (ROAD-TEST-KIT-1.md:13, 16 runs on 2026-12-02, env VICTORY_START_SPOT=-2292,-5547,3,0); heavy spot is
  MAX-DLSS-1.md:173 (s3 route spot 3). They are nearly collinear along +x (dx 192.82, dy 11.92,
  bearing ~3.5 deg), the best-supported straight road corridor in the repo.
- 3D length ~193.2 m -> **7 steps at 25 m** (k=1..7, arc 25..175 m; the last ~18 m partial is dropped).
  z interpolates 3 -> 5.81 from the two known samples.
- Why not longer: the other known points (shop, garage, prison, bar, shore) are km-scale hops that do
  not form a confirmed straight road; extending past the heavy spot would be extrapolated terrain
  (GUESS). 193 m walked 6 times streams the corridor continuously and identically; it is a
  REPEATABILITY probe, not an eviction stress (s3's km hops evict; this does not). A longer surveyed
  road would stream more (I_Lim, future).
- **z/ground risk (U_Lim):** the segment is not surveyed as exactly road, and z between the samples is
  interpolated, not measured. A given z is used exactly (no snap), so a wrong z puts the ped under/over
  the surface. Mitigation: pos_tol_m 3.0 readback + bad-step share gate; the first run reveals the dev
  profile. The heading convention (0 rad = which axis) is also unverified (GUESS/U_Lim), held
  consistent across arms; camera_required=false and cam_tol_deg=360 so a facing error does not VOID the
  repeatability probe (it changes the scene, identically in every arm).

## 9. How to read the result

- `res.step_stream.verdict`: planned / bad / bad_frac / refused / late / missing. Any refused/late/
  missing, or bad_frac > 10%, VOIDs the arm with the reason. Bad steps within the share are counted and
  tolerated (traffic/ground), not silently skipped.
- `res.step_stream.metrics.pooled`: ms_p50 / ms_p99 / ms_max, frames_over_spike (>50 ms), frames_total,
  worst_1s (the worst second: its max/mean/over50). **Granularity I_Lim:** these are pooled across the
  1 s pace distribution rows (VICTORY_FRAME_PACE=1), not a single frame-level histogram; ms_p50/p99 are
  medians of per-second percentiles, ms_max is the largest per-second max, over50 is the exact summed
  count. `ft_source` says whether pace rows or (fallback) ~5 s frame-line means were used.
- `res.step_stream.metrics.per_step[k]`: ms_median across repeats, draws_median, **draws_spread** (the
  traffic noise at that step), frames_median, bad count. `traffic_noise_draws` = median spread.
- REPEATABILITY FIRST: run the order ABCABC; the two runs of each arm must agree on the per-step
  medians and the pooled metrics (within the draw-spread noise) before any split-vs-control or
  50-vs-100 A/B is credited. `compare` still refuses a start-state mismatch / residency mismatch.
- dstorage per step: `dstorage_n` counts the `dstorage: submit` marker per step interval. With the s6
  LOG line (host=info, frame=info) that DEBUG marker is NOT emitted, so the count is 0 = **no
  observation** (I_Lim), not "no requests". To observe, add `victory_hle::modules::dstorage=debug` to
  VICTORY_LOG (costs ms; keep it off the timing arms or treat as a count arm).

## 10. Open risks (labelled)

- I_Lim: frame-time granularity is 1 s pace distributions + ~5 s frame lines; no per-frame ring is
  readable per step from the pinned exe. Percentiles are pooled across seconds. A per-frame timing
  export would need a game-code change (not built).
- I_Lim: dstorage request lines are DEBUG and off in the timing LOG profile -> per-step dstorage = 0
  is no-observation, not absence.
- I_Lim: pooled metrics span the whole repeat cycle (walk + reposition re-pin); per-step metrics cover
  only the walked steps. The reposition (keepalive W + teleport back) is part of the stimulus cycle.
- U_Lim: the road segment is not surveyed as exactly road; z between samples is interpolated; the
  heading/yaw 0-convention is unverified. First run must read the dev profile and the camera readback.
- U_Lim: whether a displacing teleport resets the title's idle-cam timer (§4); mitigated by the
  sub-44 s repeat + keepalive between repeats + idle_cam_check net.
- U_Lim: traffic/ped randomness is not pinned (§7); the draw_spread figure quantifies it, and repeats +
  per-step medians keep one jam from deciding. A deterministic-time switch is I_Lim but traffic
  repeatability from it is U_Lim.
- MEASURED constraint: teleport fails seated -> on-foot only; an in-vehicle route needs a vehicle
  entity path (§6, I_Lim/U_Lim, not built).
- Environmental: the live preflight refuses while BENCH-S5's s5 game is up (GAME-LOCK / RAM); the
  recipe itself preflights clean on a calm machine. MAX runs it under `tools\lock wait-idle --gate`.

## 11. Verification / hand-back

- `python -I tools\bench\bench.py --self-test` -> **SELF-TEST OK (220 checks passed)** (177 + 43).
- All existing recipes still validate (s1/s2/s3/s4/s5 + aa/coz), no regression.
- s6 preflight(split) = no problems on a calm machine; exe SHA + settings bytes verified against the
  real folder; live refusal is only the concurrent s5 game/lock/RAM.
- Files: `tools\bench\bench.py` (+ `bench.py.bak-step`), `tools\bench\recipes\s6-stepstream-0b51433a7.json`,
  `tools\eye-queue.json` (2 entries added), run folders `rel045-dev2-check\stepstream-{split,control}`,
  this note, one WORKBOARD line. No game, no cargo, no commits.
