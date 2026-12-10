# FIRSTUSE-OBS-1: first-use pipeline compilation stall observer on the default path (2026-12-07)

Branch `max/firstuse-obs` (worktree `W\build-firstuse-obs`, from integration 38e5db415). Opus 5.5, acct 2. No game launched (MAX runs the arms).
User (12-07 19:3x): "Do not conflate pipeline compilation stalls with dropped draws. [...] 2. Establish whether the menu hold eliminates any measured first-use compilation stalls. If none exist, do not spend further resources on it."

Sources: graphify-code (`make.rs::ready` neighbours: out/defer, note_used, note_lookup, start, note_first_request, demand, wait, note_pending_drop, note_blocked; callers `pipeline.rs:867 host_pipeline`), graphify-notes (VICTORY_PIPELINE_WAIT_MS / WAIT_ONCE / FIRST_FRAMES_WAIT, STALL-STACKS-1), then file reads for exact lines. Kit: not used (host-only, nothing the title can see). Exa: not used (no driver or D3D12 question).

## 0. Why (CODE)

- `hold::note_in_play` (hold.rs:247-254) returns unless `RELEASED`, and `make::ready` times the wait only when `hold::on()` (make.rs, integration 38e5db415 lines 430-440). With the hold off nothing timed or counted a first-use wait: "no stalls with the hold off" was an absent observation.
- Run 20261207-193929 (`VICTORY_DROP_REASONS=1`, hold off; MAX's board line 19:4x): `pending` 0 in the reason line. That counts only lookups that ended **dropped** (`note_pending_drop`, after `wait`). A lookup that waited and got its pipeline within the 500 ms frame budget (`wait_budget`, make.rs:360-370, `VICTORY_PIPELINE_WAIT_MS` unset; `VICTORY_GATE_ALWAYS` default 0, perf.rs:1741) is a stall that draws nothing extra into that count. So `pending 0` does **not** say "no compilation stalls" (CODE). This observer counts those waits.
- Can stalls occur with the hold off? CODE says yes: `ready` starts and waits for any pipeline whose `made` is unset at its lookup (make.rs `if p.made.get().is_none()` -> `start` + `wait`). Before world entry only the early list (pipelines an earlier run drew, `early` make.rs:850ff, `library::wanted_early`) and the prefetch are started; a pipeline no earlier run drew, or one the workers have not reached yet, is made at its first draw. Nothing in code makes everything drawn in the world made before world entry. The run decides how many.

## 1. [S1] The observer: `VICTORY_FIRSTUSE_OBS=1` (launch; default off)

Files: `crates/victory-gpu/src/pipeline/firstuse.rs` (new), `pipeline/make.rs` (`ready`, `made_or_start`, `early`), `pipeline/hold.rs` (`released()`), `world_seen.rs` (`watch_from`), `pipeline.rs` (mod line).

- Off: `ready` reads one `OnceLock<bool>` (plus the hold's two flags) per lookup and takes the old path; nothing is counted or timed, no thread, no line. The `used` swap was only lifted into a local (`first_lookup`); same order, same `note_used` call.
- Armed at the title's first pipeline creation (`make::early`) with the line `FIRSTUSE-OBS-1 observer armed (VICTORY_FIRSTUSE_OBS=1): ... hold off|on alike; world entry = the first frame of 500 host draws; a line every 10 s`, and a thread `victory-firstuse-obs` that prints every 10 s.
- Classes (firstuse.rs `kind`): (a) **first use** = this lookup set the pipeline's `used` flag (its first lookup in the process, through `ready` or `made_or_start`) and it is not made; (b) **asked before** = not made, `used` already set. (a) and (b) are the stalls: timed around `wait` (summed, longest in the window, count of waits >= 1 ms), and split into made in the wait / dropped. (c) **not stalls**: left out (`p.out()`, the `defer` path) and refused (`made == Some(None)`), counted per lookup as drop reasons. `made_or_start` not made = "fallback without wait" (the draw uses its other pipeline; no wait; not a stall).
- Menu vs world: `crate::world_seen` (world_seen.rs:13, `WORLD_DRAWS` = 500; fed at every present, queue.rs:1156): the first frame of 500 host draws or more. Watched from arming on (`watch_from(draw::drawn())`, so draws before arming are not one big frame). Not `make::WORLD_AT`: it is set only by a frame with 256 first requests of pipelines **not made** (make.rs `note_first_request`), so with the hold on it may never be set (biased by the thing compared). Limitation: after world entry, later loading screens count as world (I_Lim: the per-frame quiet test exists only under gate level 3, `note_lookup`).
- Frame-time effect: interval between the first lookups of consecutive title frames (one clock read per frame, a mutex push per world frame) and whether a wait >= 1 ms happened in that frame; per window: world frames, how many had a wait, median of all vs median of those with a wait, the longest. CODE caveat: lookup-to-lookup period, close to but not the present-to-present frame time; a wait that finishes after the frame rolled over marks the next frame (rare, GUESS).
- Line every 10 s: `FIRSTUSE-OBS-1 last 10 s (observer armed, hold off|hold on, ...; world entered at frame F | not entered): WORLD n stalls (first use a, asked before b): w ms waited, longest l ms, k waited 1 ms or more, m made in the wait, d dropped; not stalls: left out o, refused r; fallback without wait f; lookups L; MENU/LOADING ...; world frames N, K with a wait, median X ms vs Y ms with a wait (longest Z ms); SINCE LAUNCH: world N stalls, W ms waited, D dropped; menu M stalls, V ms waited, E dropped`.

Positive control and must-fail tests (all `firstuse_obs*`):
- `pipeline::make::tests::firstuse_obs_counts_a_not_made_lookup_with_the_hold_off`: through the real `ready`, hold OFF (asserted), a pipeline a worker holds and cannot finish: the first lookup must raise first-use and dropped, the second asked-before. Fails if the count depended on the hold having run (the LARP-HOLD-1 gap) or if `ready` skipped the observer.
- `firstuse::tests::firstuse_obs_counts_with_the_hold_off_as_with_it_on`: the count decision ignores the hold (must fail if it were gated on it).
- `firstuse_obs_tells_first_use_from_asked_before_from_refused`, `firstuse_obs_frame_stats_compare_waited_frames_with_the_median`, `firstuse_obs_lines_carry_the_answer`, `firstuse_obs_switch_is_off_unless_asked`.
- Result (MEASURED, tools\lock run --kind test, `cargo test -p victory-gpu --lib firstuse_obs`, 19:5x): 6 passed, exit 0. Mutation check: with `counts` changed to `obs_on && _hold_released` (counted only once the hold ran), 2 failed, exit 101: `firstuse_obs_counts_with_the_hold_off_as_with_it_on` ("hold off: must count") and the positive control through `ready` ("the first lookup of a not-made pipeline is a first use"). Mutant reverted; the committed source is the one that passed.

## 2. [S2] The arms (for MAX)

`W\tools-ab\exp-arm-firstuse1.json` (hold OFF: `VICTORY_LARP_HOLD=0`, `VICTORY_FIRSTUSE_OBS=1`, `VICTORY_DROP_REASONS=1`) and `W\tools-ab\exp-arm-firstuse1-hold.json` (`VICTORY_LARP_HOLD=1` + the same), from `exp-arm-dropwhy1.json`: one 60 s phase each at the shop pose, recorder on, start timeout 420 / 900 s. Identity: exe, commit, sha256, paths = `TBD-by-MAX`; the stale `VICTORY_LARP_PIECES=liveplus` expectation removed (dropwhy1's CONFIG_MISMATCH); the three switches added to `effective_config`; required activation `FIRSTUSE-OBS-1 observer armed` (+ the two LARP-HOLD-1 lines on the hold arm).

## 3. The lines that answer it

1. Armed: `FIRSTUSE-OBS-1 observer armed (VICTORY_FIRSTUSE_OBS=1)`. Absent = NOT OBSERVED, never 0.
2. "First-use stalls exist with the hold off: N in world, total ms" = the last `FIRSTUSE-OBS-1 last 10 s (observer armed, hold off; world entered at frame F)` line of arm 1: `SINCE LAUNCH: world N stalls, W ms waited, D dropped` (N = first use + asked before). Per window: `WORLD n stalls (first use a, asked before b): w ms waited, longest l ms` and `world frames ..., K with a wait, median X ms vs Y ms with a wait`.
3. "The hold removes them: N with hold on" = the same `SINCE LAUNCH: world N stalls` of arm 2 (`hold on, released`), with its `menu M stalls` showing what moved to the menu.
4. Not the answer: `left out`, `refused`, `fallback without wait`, the reason line's builder-off / refused, and the frame line's `dropped N without a host pipeline`.
5. `world not entered` in every line = no world seen: no verdict, re-run.

Per the user's rule: if arm 1 reads world 0 stalls with the observer armed and the world entered, the hold buys 0 ms in play and gets no more resources.

## 4. Status

| id | status | evidence / what is left |
|---|---|---|
| S1 | done (code + tests); NOT MEASURED in a run | `max/firstuse-obs` **b0beab303** (one commit on 38e5db415), queued on the merge train (owner FIRSTUSE-OBS-1), switch `VICTORY_FIRSTUSE_OBS=0|1` (launch; default off). 6 `firstuse_obs` tests pass; the mutant gated on the hold fails 2 (section 1). Frame-time effect: lookup-to-lookup period per world frame, not present-to-present (CODE caveat, section 1). Later loading screens count as world (I_Lim). |
| S2 | done (files); the run is MAX's | `tools-ab\exp-arm-firstuse1.json` (hold OFF) and `exp-arm-firstuse1-hold.json` (hold ON), one 60 s phase each, recorder on, exe/commit/sha = TBD-by-MAX, stale LARP_PIECES expectation removed. Answer lines: section 3. The code cannot rule stalls out with the hold off (section 0): the run decides. |

Not done / for the assigner: no game run (by design, MAX's). Arms log victory_gpu::pipeline=info too (MAX 19:5x). Whether the hold gets more resources depends on arm 1's `SINCE LAUNCH: world N stalls`; this note makes no claim about N.
