# PREP-REST-2: VICTORY_FRONT_SUM reached on the play profile's route, and the gather from the same summaries (Opus 5.5, 2026-12-07 22:2x-; no game, no push)

Branch `max/prep-rest2` (worktree `W\build-prep-rest2`, from integration f003819b8). Commits: b5a0c95d1 (S1+S2: the front route),
26bb102d4 (S3: the gather), b32b261fe (S2: device must-fail test + `HostList::front_summary_at_close`, the close block moved verbatim).
Switch unchanged: `VICTORY_FRONT_SUM` / `front_sum` = `0|1|check` (live, default `0` = the old walks, byte-identical code paths:
`collect_front_spans` and `asked_spans` are called as before; `check` kept and extended to the new consumers).

Sources: graphify-code (`.refresh_ahead()` neighbours: only the ahead route calls into the summaries' consumer; then the lines in the
worktree); graphify-notes (LANE-PAR-2/3, REFRESH-PATH-1: the front route `refresh_front` exists since JOIN_PARTS work); PREP-REST-1.md;
run log 20261207-221603 (its `switches` line and the prep_split / front sums lines). Exa: not used (nothing outside our tree). Kit: not
needed (host bookkeeping).

## S1. Why the consumer saw 0 lists (CODE + MEASURED)

- MEASURED (run 221603, front_sum=1): `front sums per frame ... submissions 0.0; lists reached 0.0 ... made at close 224.9 (6.8 of them on
  victory-submit; 54099 steps, 2.860 ms on the closing threads)`; the same second's prep_split line: `front 4.97`, `front_spans 20.2 3.94`
  (front_spans timer fired on 20.2 submissions a frame while the consumer counted none).
- CODE, f003819b8: the submit (host.rs:13719) does `if refresh_front() { batch.refresh_front(runs, &parts) } else if ahead_of_writes()
  { batch.refresh_ahead(...) }`. `refresh_front()` (host.rs:17174-17177) = `ahead_of_writes() && (joins_asked().0 > 1 || VICTORY_REFRESH_FRONT)`.
- The switch responsible: **`VICTORY_JOIN_PARTS=8`**, set by `Play-batch-base2.cmd` (in the run's switches line). With it the front route is
  taken on every submission: `Batch::refresh_front` -> `collect_front_spans` (host.rs:17549), a walk of every step of every list. PREP-REST-1
  wired the summaries into `Batch::refresh_ahead` only (host.rs:18350), which this profile never calls. (PREP-REST-1's runs 195354 / 193454
  read "refresh_front() is off in this profile": true for those runs, not for profile-prep3 on base2.) LANE_SPLIT, SEND_ONE_PASS,
  LIST_STEPS_BESIDE, TILE_LISTS, TWIN_*, HEAP_TWIN: not on this decision (CODE: none of them is read by `refresh_front` / `ahead_of_writes`).

Fix (b5a0c95d1): the summary made at close now also carries, over the whole list (the front route has no stop), per copy the refreshes
before its first write (`whole`), whether it is written (`whole_w`), and the list's texture steps in order. `frontsum::front` composes them
with `front_spans`' rule (per part: a copy given to shaders in the current part takes no more refreshes until the next part; parts begin at
the lists `parts` names): same spans, **same order** (first appearance), same texture order handed to the texture callback.
`host.rs front_gather` dispatches: `0` = `collect_front_spans` (unchanged); `1` = the summaries; `check` = both, the walk's used, spans and
textures compared as sets (`differing` must be 0). `refresh_front()` now reads through `frontsum::route_of` (same reads, same order, same
laziness), so the route rule is under test.

Contract: host bookkeeping; the same spans are refreshed from the same title memory at the same point; SILENT on all rules (as PREP-REST-1).

## S2. Test + the line can no longer read 0 silently

Line (`front sums per frame (front_sum=.., PREP-REST-1/2)`), new head: `submissions S by route: front (JOIN_PARTS>1 or REFRESH_FRONT) F,
walk ahead A, no front N; the consumer reached on the front F' + ahead A'; not reached U;` with U = S - F' - A' - N, must be 0. Run 221603
would have read `submissions 20.2 by route: front 20.2 ...; reached on the front 0.0 + ahead 0.0; not reached 20` (per second).
Then the lists breakdown as before (lists reached = summed + no summary + changed; unaccounted 0), now fed by both consumers.

Tests (module only, `tools\lock run --kind test`): see the table under Status. MUST FAIL:
- `host::refresh_tests::the_play_route_reaches_the_summaries_made_at_close` (device): the play profile's route (route_of(true, 8) = Front),
  3 host lists summarized as close does, `front_gather` (the function `Batch::refresh_front` calls) at `1`: lists reached 3 = summed 3,
  0 steps walked on the submitting thread, spans equal to `collect_front_spans`' in order. At 5c31daecf this route called
  `collect_front_spans` whatever the switch: summed 0.
- `frontsum::the_front_route_reads_the_summaries_and_the_line_names_a_route_not_reached`: 10 submissions on the front route x 50 summed
  lists: `not reached 0`, 500 lists summed, 0 steps here; and a submission routed to the front with no consumer reads `not reached 1`.

## S3. The gather from the same summaries (26bb102d4)

`asked_spans` (host.rs:5883; gather 0.32 ms/frame MEASURED in PREP-REST-1, 0.55-0.64 in run 221603): per copy asked about ahead, the hull of
all its refreshes in the submission, a fresh map and a walk of every step each call. Now `asked_gather` at the three gather sites (the asking
beside, the card's own list, the asking): `1` = `frontsum::gather` (per copy the hull `all` of each list's summary, `asked_ahead()` read once a
copy at its first refresh step); `check` = both, compared (`gather ... check: compared, differing`); `0` = `asked_spans` (unchanged). With
`VICTORY_ASK_SPLIT` the old walk (it asks per range), counted as `routed around`. The line's gather part: `gather (S3): calls C from the
summaries + R routed around (ASK_SPLIT, the old walk); lists reached L = summed at close S + walked here H; unaccounted 0; steps walked here
X; check: compared P, differing F`. The card's own list (card steps) is never closed: walked here, counted (~1 a submission expected).

## Run plan for MAX (one launch; MAX runs it)

Exe: integration after the train that merges `max/prep-rest2`. Profile: profile-prep3 on Play-batch-base2 as in 221603 (JOIN_PARTS=8 stays:
it is the route under test), `VICTORY_PREP_SPLIT=1`. Phases (live `set_switch front_sum ...`): `check` 15 s (both `differing` 0.0 with
`compared` ~20/frame, else stop and keep 0), `1` 20 s, `0` 10 s (ABA). Lines: `front sums per frame`: `by route: front ~20`, `reached on the
front ~20`, `not reached 0`, `lists reached` > 0 with `walked on the submitting thread` far below `steps summed at close`; gather part
`lists reached` ~= summed + ~1 walked here; prep_split `front` and `front_spans` (expected down: front_spans 3.9-4.4 ms in 221603 is the
opportunity on this profile, not 1.5) and `gather`. The cost moved onto the closing threads is in `made at close ... ms on the closing
threads`. Tracy for the verdict (PREP-REST-1 S3 recipe). Picture: no change by design; CLAUDE.md's 30-frame sheet before any "picture
normal" claim.

## Status (scope record)

| id | status | evidence / what is left |
|---|---|---|
| S1 | done | cause CODE: `VICTORY_JOIN_PARTS=8` (Play-batch-base2) -> `refresh_front()` true (host.rs:17174 at f003819b8) -> `Batch::refresh_front` / `collect_front_spans`, never `refresh_ahead`. Fix d07a66512 (`front_gather` + `frontsum::front`). NOT OBSERVED in a run yet: MAX's arm above |
| S2 | done | must-fail `host::refresh_tests::the_play_route_reaches_the_summaries_made_at_close` passes on 18bc1b10d, FAILS on the mutant (front route's Live arm = old walk, i.e. 5c31daecf's behaviour on this route): `logs\prep-rest2-mutant.log`, `lists reached 0.0`. Line: route + consumer reached + `not reached` |
| S3 | done | 921d2a4a5 `asked_gather` / `frontsum::gather`; 20,000-case equivalence test + 0 steps walked for summed lists (positive control included). ms not observed yet (MAX's arm) |

TESTS (`tools\lock run --kind test`, `cargo test --release -p victory-gpu --lib -- frontsum written_spans_tests the_play_route_reaches --test-threads=1`,
log `W\logs\prep-rest2-test2.log`): **17 passed, 0 failed** (11 frontsum incl. 4 new, 5 written_spans_tests incl. 1 new, 1 device test). The
device test ran on the 5080 (no NOT EXERCISED). First run (`prep-rest2-test1.log`): 15/16, the failure was the line's text (a lost line
continuation put 10 spaces in it), fixed into d07a66512. Not run: the full check.py (the conductor's, per train). `git merge-tree` onto
integration a83943191: clean. Queued on the merge train 22:5x (owner PREP-REST-2, head 18bc1b10d).

Note for MAX (user decision 22:41, Larp memory model whole): FRONT_SUM's route still depends on JOIN_PARTS; with JOIN_PARTS 1 the ahead
route is taken and its consumer (PREP-REST-1) is reached; either way the line now names the route and `not reached` must be 0.
The `all` hull per copy (S3's input) is made at close from d07a66512 on (one widen per refresh step on the closing threads).
