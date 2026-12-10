# SHADOW-GHOST-1: bright ghost on ground the player uncovers when the camera moves

2026-12-06 17:15-, Opus 5.5 (acct 4 session ea6af5e8). No game run by this task; I made no keys or launches.
Labels: KIT / MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.

Symptom (the user's eyes, run 20261206-170159, exe f07c947d4, profile-best-rt): when the camera moves, ground the player
uncovers comes up brighter than the shadow around it, in the player's shape, then settles. The user also said: "not dlss",
which ruled out (c), the upscaler's history (17:15, DLSS off from the F8 menu, log line 10430). The 17:19 board note adds
"does happen with rt off" (run 20261206-171710, Play-best.cmd, Series X mode), which rules out host rays as the only
cause of (a).

## 1. Cause, ranked (the 3-arm live check in sec. 2 decides between these)

What a pixel in sun shadow shows is the indirect (diffuse) light. In this rig, that light is the title's
`CS_ScreenProbes_TemporalResolve` output **after our ambient stand-in rewrites it** (`crates/victory-gpu/src/ambient.rs`,
`VICTORY_AMBIENT=0.8`, `AMBIENT_HUE=1`, `AMBIENT_AIR=1.5`; these switches are on in profile-best.txt and profile-best-rt.txt,
and in every run where the ghost was seen). MEASURED: log line 1704, `VICTORY_AMBIENT_HUE: the resolve's other diffuse
output tamed=true`.

What the stand-in does (CODE, ambient.rs RAISE shader, run right after the resolve on the same list):
`found = estimate x 0.8 x open`, where `estimate` comes from 64x36 cells of the **previous frame's** screen radiance
(`CS_CacheScreenSpaceRadiance`, Role::Radiance) plus a slow mean, `open` is crease shading worked out from the depth view
(resolve's table s0+464), and nothing else occludes it. The title's own value `was` is capped at `most = 4.0` times found
and then `light = max(was, found)`. With HUE on, the second output (s1+152, the bounced light the lighting pass reads) keeps
the title's brightness up to 4x found, in found's colour.

| # | mechanism | for it | against it / unknown | label |
|---|---|---|---|---|
| S1 | **The title's resolve at disocclusion, passed through by the stand-in.** The resolve drops its history where the player uncovered ground. Its fresh value there comes from probes whose rays (walks over unbuilt console structures, RT off) find nothing, so it holds the sky's light, which is bright. The stand-in keeps the title's value up to 4x the estimate (`max(was, found)`, and HUE's tamed output keeps the brightness up to 4x). Settled neighbours sit near `found`, and the uncovered pixels sit up to 4x above it until the title's history builds up again. | Fits "brighter than other shadows" and "then settles" (history building up again). The cap of 4 is large. Fits RT off and RT on alike, because with RT on the probes' rays mostly hit, so settled pixels go darker and the gap is wider. | Untested: what the resolve writes on a reset. (U_Lim: title code not read; its history rule is GUESS) | CODE + GUESS |
| S2 | **The estimate lags a frame behind the geometry.** The cells' light is last frame's screen radiance, and their positions come from this frame's depth (`place`). Where the player stood last frame (lit skin and clothes), that light is now placed on the ground behind the player. | Shaped like the player, near the player. | The cells are coarse (64x36 at 0.58 scale, about 17 px each). It lasts one frame plus the slow mean, so it would be very short ("hard to catch" fits). | CODE + GUESS |
| S3 | **The stand-in's depth input could be last frame's.** `DEPTH = (0, 464)` is a view of the resolve, and a temporal resolve reads both depths. If 464 is the previous depth, then normals, creases and which of the 160x90 points is picked all follow the player's old silhouette for one frame. | Shaped like the silhouette. | U_Lim: which depth 464 is was never checked (no capture names it). | U_Lim |
| B  | **Stale previous-frame inputs from our copies** (previous depth, motion, camera constants) cause the title's own disocclusion test to fail, so history of the player leaks onto the ground. | Classic ghost shape. | The 89 stale-texture warnings are small streamed textures, not history targets. MEASURED, this run's log: 30 addresses, 176 KB to 2.2 MB each. A 0.58-scale depth target would be about 2.8 MB at another kind of address. They also appear without RT (101 and 84). There is no evidence for this yet. | GUESS |
| A  | **Host RT queries missing** (instances naming no host structure, 2.0 of about 33 a frame, MEASURED) | (none left) | The ghost appears with RT off (user 17:19). It may still add to S1 with RT on (see sec. 3). | MEASURED (out as the sole cause) |

So rank: S1 > S2 / S3 > B. Every candidate except B lives in the stand-in or passes through it.

Title passes involved (CODE, from RT-CUBES-1 sec. 5 and ambient.rs):
- `f22a76fc` ScreenProbes trace. It reads the structure. With RT_SITES=host it is a host ray query (5 sites); otherwise it walks.
- `CS_ScreenProbes_TemporalResolve` reads the probes, its own history, and depth. Our raise runs after it.
- `CS_CacheScreenSpaceRadiance` (the frame before) is the source of the estimate.
- `f607780a` IrradianceCache_ShadowTrace and `0873f80d` RaytraceShadows_Mixed are blind traces that read the structure. They are the sun-shadow side and are not implicated by the RT-off ghost.

Places where our side could give the title an old or empty input:
- the Radiance cells (last frame's, by design);
- the raise's depth view (S3);
- a NULL host structure (rtbind binds VA 0 when there is no record; DXR spec: every query misses, EXA via RT-CUBES-1);
- copies of history targets (B, not observed).

## 2. The one next run (exe f07c947d4, no build needed; every switch below is live in the F8 menu)

Play-best.cmd, which is RT off: the configuration where the ghost is confirmed and the simplest one. Use the same dusk
spot, time 6 as in 170159. Make the same camera pans around the standing player, 20 s for each arm:

| arm | F8 `ambient` | stand-in output | if the ghost... |
|---|---|---|---|
| A | `estimate` (as launched, 0.8) | max(title capped at 4x, estimate) | is seen here: positive control (must show the ghost, or the pans are not reproducing it) |
| B | `off` | the title's resolve as it is | **gone**: the stand-in is needed for the ghost. **Still there**: the stand-in is not the cause, so go to B (stale inputs) and the title's own reset behaviour |
| C | `constant:10` (dusk level, a decade under 100) | constant x creases only; **the title's value is dropped** (RAISE returns before `max`) | **gone in C, present in A**: the title's value passed through the cap (S1) or the estimate (S2). **Present in C**: the stand-in's own per-pixel depth work (S3) |
| A | `estimate` | | must come back (closes ABCA) |

Readings: the stills or recorder at each pan; log lines `mod menu: switch changed while the title runs change=Ambient...`
to line up the arms. The case that must fail: arm B or C showing the ghost refutes S1 (B) or S2/S1 (C). The run is answered
as soon as B and C are each judged once. End it then (STOP-RUN).
If C is too dark to judge at dusk: `constant:100`.
If A shows the ghost and C does not, a follow-up can separate S1 from S2 offline: HUE off (launch) changes only the
tamed output.

## 3. Code delivered (separate from the ghost: the user's 17:2x point that the stand-in is not needed with RT)

CODE finding: `ambient::on()` (ambient.rs:287 at f07c947d4) turns the stand-in off only when the **console** builder runs
(`pipeline::builder_runs`, which needs `VICTORY_BVH_BUILDER=1`). With `HOST_RT=shadow` + `RT_SITES=host`, the screen probes'
rays ARE answered by host structures. MEASURED in run 132219: f22a76fc translated, every bind found its record. The stand-in
still floors the light with an unoccluded estimate and lets the title's value through up to 4x. That is an I_Lim (a gate
that is missing), not a limit of anything else.

Branch `max/shadow-ghost` (worktree `build-shadow-ghost`, from integration f07c947d4), commits a09fb5d53 (heap_twin test: missing `Sent` field; victory-gpu lib tests did not compile at f07c947d4) + 8f853f597, queued on the merge train:
- `VICTORY_AMBIENT_HOST_RAYS=yield` (launch; default unset = off). Off follows the same code path as before: `on()` returns the
  old expression before anything new is read, nothing is counted, no line is printed.
- With `yield`: the stand-in (every role: resolve raise, radiance keep, air, alpha, march) steps aside while a host top
  level was **bound** for `f22a76fc` (the screen probes' trace) within the last 4 frames. This is the rtbind `bound` outcome
  (recorded or run order); a NULL structure, a refused translation or a probe trace that did not run keeps the stand-in on.
  The check is for reachability: the gate uses the bind itself, not the switch values.
- Admission line every 120 frames (`victory_gpu::ambient`, info): `resolve dispatches N = raised + off by setting + console
  builder runs + host answers the probes' rays; unaccounted U`, and `NOT EXERCISED` when no resolve dispatch was seen.
  Positive control: with RT_SITES=host and the probes bound, `host answers` should be about 1 per frame. With RT off, it
  must be 0, and `raised` should be about 1 per frame.
- Tests (victory-gpu lib): `ambient::tests::host_rays_yield_rule` (MUST-FAIL before: with yield and the probes answered, the
  stand-in steps aside; the old rule kept it on), `rtbind::tests::probes_bind_marks_answered_and_goes_stale`. Result: `cargo test -p victory-gpu --lib -- ambient:: rtbind:: switches` through tools\lock: 40 passed / 0 failed (not check.py: merge-train rule). The must-fail case is asserted directly on the rule (`decide`); no separate mutation run was made.
- Run use: profile-best-rt with `VICTORY_AMBIENT_HOST_RAYS=yield` instead of MAX's 17:19 blanket `AMBIENT=0`. The
  stand-in then stays available for the moments the probes' trace is not bound. Add
  `victory_gpu::ambient=info,victory_gpu::rtbind=info` to VICTORY_LOG. The play profile's filter hides both lines, so
  without it the lines are absent: that would mean nobody looked, not that nothing happened. The same is true of RT-SITES
  lines in run 170159: absent there for the same reason.
- Contract: SILENT. No contract file covers RT or lighting (HOST-RT-1 sec. 1). This changes only which of our two
  picture paths acts, under the existing user OK for the stand-in and S1-S3 of HOST-RT-1 sec. 7a.

Same gap elsewhere, not changed here and proposed for whoever owns them:
(i) `reflection.rs` (`VICTORY_REFLECTION=miss` in the play profiles) also stays on unless the console builder runs. It
clears the RT specular image even when host queries answer. This is an I_Lim of the same kind.
(ii) `memclass::held_off()` holds `unified_back` at 0 only for `VICTORY_BVH_BUILDER=1`. Its own reason ("RT lighting blinked:
the title reads memory the set leaves on the card") applies equally under host RT, and run 170159 had `UNIFIED_BACK=1`
with host rays. This is candidate (b)-adjacent and untested (U_Lim).

## 4. Sources used
- graphify-notes: used. It found the stand-in's earlier "screen-only + self-feedback" findings (LIGHT-GROUND), SHADOW-SHIFT-1,
  and the 12-05 "SHADOWS GHOST" Darner runs.
- graphify-code: not used. The question needed the shader text inside ambient.rs and the live gate lines, so I read them
  with rg from the worktree at f07c947d4. The 12-05 graph snapshot postdates none of this code's changes.
- Kit (graph query): it covers the console's builder and copy calls, but nothing on the title's probes or temporal resolve.
  Those are title code. The question became RT-independent at 17:19.
- Contracts: SILENT (above).
- Exa: not used. The null-structure question (every query misses) is already EXA-cited in rtbind.rs via RT-CUBES-1, and it
  stopped deciding anything once the ghost showed with RT off.

## Rebase onto integration c9350aab6 (session 2, 12-07 21:5x)

| id | status | evidence |
|---|---|---|
| S1 | done | max/shadow-ghost 328240bf8 = c9350aab6 + one commit (was 8f853f597 + a09fb5d53). a09fb5d53 (heap_twin test `Sent` field) dropped: integration has it (0d5719c2e), so heap_twin.rs does not conflict any more. Tests (lock, test kind): `victory-gpu --lib ambient:: rtbind:: heap_twin::` 112 passed, 1 failed = `heap_twin_admission_obeys_effective_late_submission`, the known base failure (WORKBOARD 20:30; UMA-PRIME-1 sec. F); `ambient::tests::host_rays_yield_rule` and `rtbind::tests::probes_bind_marks_answered_and_goes_stale` pass. |
| S2 | done | queued on the merge train: `merge_train.py add max/shadow-ghost --owner SHADOW-GHOST-1 --switch "VICTORY_AMBIENT_HOST_RAYS=yield"`. |

Overlap settled (one owner): RT-CUBES-3 (f3d890e4b) already holds the stand-in off when the host answers the screen probes, ALWAYS (no switch): `ambient::on()` calls `host_answers_probes()`. My old gate (`on()` rewritten, own `Why`/`decide`) is NOT carried: its off-path "as before SHADOW-GHOST-1" would have dropped RT-CUBES-3's hold-off from the default. `on()` is integration's, unchanged.
What this commit carries on top, all through `host_answers_probes()` (the single decision): `VICTORY_AMBIENT_HOST_RAYS=yield` (launch, default 0) makes the hold-off need a host top level BOUND by the probes' trace in the last 4 frames (`rtbind::probes_answered`), via the pure `ambient::probes_held(site_host, yields, bound)`; without it the stand-in stays on in frames where the host trace bound nothing (the title's rays found nothing). Off = RT-CUBES-3's rule byte for byte (`bound` is never asked; test). Plus the 120-frame admission line (resolve dispatches = raised + set off + builder + host answers; unaccounted; NOT EXERCISED if 0).
Meaning change to know: `yield` is now STRICTER than the integration default (a refinement), no longer "the hold-off itself". The ghost check (VICTORY_AMBIENT off in the F8 menu) is unchanged and is MAX's run; whether the stricter predicate is wanted is a U_Lim until a run shows frames with `answered but unbound`.
