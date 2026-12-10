# LIST-STEPS-2: the refresh and fill runs between title-memory writers, and the join that stands in them (Opus 5.5, 2026-12-07, resumed session)

Branch `max/list-steps2` commit 78b847aa9 (from integration 94381084e), worktree `W\build-list-steps2`. Nothing here was run in the game; no frame-time gain is claimed.
Resume note: the first agent died at 07:20 with the work uncommitted. I read its whole diff against the brief and the code; kept all of it (each claim below checked by code), fixed one hang (a panicking piece never set its mark, sec. 4), added a test for it, and wrote this note.

Labels: MEASURED (a run line / test log), CODE (read in the worktree), EXA, GUESS.

## 1. Scope table

| id | status | evidence / what is left |
|---|---|---|
| S1 | done (built, tests pass, not run in the game) | `VICTORY_LIST_STEPS_BESIDE=1` (launch, default 0). By code the refresh and fill steps of such a run move no bytes on the submitting thread already (sec. 2); what serialised them is the front spread's WHOLE join at the first step that gives a copy to shaders. With the switch that step waits for its copy's piece only and the run goes on beside the rest. Admission line with unaccounted; bytes-equal tests incl. a writer between two refreshes of the range it writes; mutation shown failing (sec. 5). Running the step BODIES on several threads: not done, I_Lim (cost: a body is a hash look-up or a push, ~0.1-0.2 us, sec. 2). |
| S2 | done (switch exists, never launched) | The repeated work per refresh step is the `ahead`/`index` look-up of the same copy by many draws; its cut is the existing `VICTORY_ADD_LAST_KEY` (live, default 0, PREP-ASK-1), OFF in run 065855 and never launched with 1 (grep of board/notes). No second copy of it built. The new line splits the 8.0 ms "refresh" into the join charged to it and the rest, so the launch shows what bookkeeping is left (sec. 3). |
| S3 | done (estimate, GUESS-labelled) | Sec. 6. |

## 2. What a "run" is, and what its steps really cost (CODE, host.rs on 94381084e)

- A run = a maximal sequence of a list's steps in `HostList::run_deferred` of kinds `Step::Refresh`, `Step::Fill` (and `Step::Texture` with wide textures) with no `Copy`, `Placed`, `Run`, `Host`, `Plane` step inside it (those write title memory or run code; CP-A19 keeps them in order).
- `Step::Refresh` body = `Batch::add` (host.rs ~17396): a map look-up; with the front refresh on (`VICTORY_COPY_ENGINE=pipe`, on in 065855) the range is already in `ahead` and it returns. No byte moves.
- `Step::Fill` body = `Batch::push_fill` when fills are gathered (`wide_fills`): a push; the fills are done spread at the flush.
- The bytes of these runs are moved by the FRONT spread (`Batch::refresh_front`, built from every list's steps before the steps run, `collect_front_spans`) on the helpers, and by the fill parts. So the runs are already on several threads where they move bytes.
- What holds the thread: in `run_deferred` the front spread is joined before any step that `step_beside_front` refuses; `GpuWrite` is one, and it comes right after the refreshes of its copy. And the join happens BEFORE `kinds.step(step.kind())`, so `prep_split=2` charges the join to the kind before it, mostly "refresh" (CODE, prepsplit.rs `Steps::step` closes the interval only at a kind change).
- MEASURED (065855, COPY ENGINE line, same seconds as the brief's prep line): front spreads cost the submitting thread 8.31 ms a frame, 7.96 at the join (4.59 waiting, the rest running 84 pieces itself); joins made by gpu_write 12.0, host 5.4, placed 1.0, end 1.0 of 19.4 piped spreads a frame.
- So "refresh 8.0 ms for 33,471 steps" is (GUESS until the new line runs) mostly this join, not bookkeeping.

## 3. The change (switch `VICTORY_LIST_STEPS_BESIDE`, launch, default 0)

- `refresh_front` (with the switch): the spread keeps a done mark per piece (`Pending::begin_marked`), and `front_items` maps each copy to the piece that refreshes it (same index order as the work closure, after `retain_changed` and the sort; a copy in two pieces gets none and is refused).
- `run_deferred` loop top: `Batch::join_for(step, true)`. For a `GpuWrite` whose copy (a) is in a marked spread, (b) the batch refreshes in front, (c) has no refresh of its own pending in the batch (`index`): wait for that copy's piece only (`Pending::join_items`: this thread runs unclaimed pieces up to it in claim order, then waits for a helper's), skip `flush_one` (with front and nothing in `index` it would only join, host.rs `flush_one`), then `Shadow::writing` (the snapshot) as before. Every other case joins the whole spread as before. The steps after go on beside the rest of the spread until a step that writes title memory, runs code, or ends the steps joins it all (unchanged `step_beside_front` rule).
- Off: one load of a `OnceLock<bool>`; `Pending::begin` and the old join, byte-identical path (test `the_beside_sites_are_on_the_path` pins the off branch).
- Commands: a GpuWrite records nothing; the lists' commands and their order are untouched (CODE).

### What two steps of one run share, and how each stays equal to the serial result

| shared | how kept equal | rule |
|---|---|---|
| the same host copy refreshed by many draws | one span per copy in the front; the narrow wait makes THAT copy's piece done before its snapshot; a later refresh of the copy pending in the batch refuses the narrowing (whole join + `flush_one`, as before) | CP-A19 (result = sequential result in list order), CP-A25 (bytes written before submit are in) |
| other copies' pieces still running | they read title memory and write only their own copy; the GpuWrite step reads only its own copy and its own snapshot lock; no title write happens between (any writer step joins the whole spread first) | CP-A19; the title's own concurrent writes: CP-A25 freedom (after-the-call writes need not be seen), unchanged |
| upload chunk allocation | not touched: refresh/fill/GpuWrite allocate nothing in the narrowed path; fills still go at the flush | SILENT (ours) |
| write-watch / dirty state | the asking ahead stays open until the whole join (`finish` -> `ask_ahead_done`), as before; no asking moves relative to a title write | CP-A25, WT-A7 |
| recorded command stream of the list | unchanged (GpuWrite records nothing) | GX-A2 (order of commands) |
| title-visible moments (fence, flip, landing) | none moves: the whole join still happens before any writer step and at end of steps | brief's "nothing the title can see" kept |

## 4. Fix made in this session

`Shared::run_range`: the piece's mark is now set by a drop guard (`Mark`), so a piece that panics counts done for the narrow wait as `Finished` counts it for the join. Before: a helper panic left the mark false and `join_items` spun for ever (CODE). Test `copyengine_join_items_a_piece_that_panics_does_not_hang`.

## 5. Tests (`cargo test -p victory-gpu --lib -- copyengine liststeps refresh_tests front_pipe_tests --test-threads=1`, through tools\lock)

MEASURED. Normal: `logs\list-steps-2-test2.log` (commit 78b847aa9's code): 65 passed, 0 failed, 3 ignored (old ignored perf tests), exit 0. The first agent's earlier run `logs\list-steps-2-test1.log`: 34 passed (before my fix).
Mutation: `logs\list-steps-2-mutation.log` (worktree mutated, then reverted with git checkout): A = `join_items` returns at once (neither claims nor waits); B = the mark set only after the work returns. Result: 5 FAILED as required:
- `copyengine_join_items_makes_only_the_named_pieces_done` (A: piece 3 not run)
- `copyengine_join_items_waits_for_a_piece_a_helper_runs` (A: "piece 3 must be done when the narrow wait returns")
- `copyengine_join_items_a_piece_that_panics_does_not_hang` (B: the panicked piece's mark not set)
- `liststeps_beside_bytes_equal_the_serial_run` (A: "X: refreshed before its snapshot": the writer-between scenario's bytes differ from the serial run)
- `liststeps_beside_through_run_deferred` (A: same; this test ran through `HostList::run_deferred` on the 5080: it reached its byte assertion, so it is EXERCISED, not skipped)
Other must-fail guards kept from the first agent: `the_beside_sites_are_on_the_path` (source order of every site, off branch included), `beside_plan_names_every_reason`, `the_beside_line_accounts_for_every_candidate` (unaccounted 1 when a candidate is not counted).
The writer-between case: in the scenario a fill reads Z, then a copy of ours WRITES Z's range, then Z is refreshed again and given to shaders; the copy step joins the whole spread (not narrowed) and every byte equals the serial run (copies, fill, title memory).

## 6. S3: what the submitting thread keeps, and the next cut

Base (MEASURED 065855, Series X + RT, ~6,000 draws): Host::submit 42.23 ms = preparing 33.50 (copies 12.82; ask 7.67, steps 4.03 +12.24 copies, front 3.43, card 2.12, tail 1.81, under 0.64, gather 0.41) + sweep 2.81, settles 2.49, sending 2.37, card_plan 0.84. New since the brief (MEASURED, user session 071818, Series S + RT off, exe 94381084e, cargo beside part of it): 34.8 ms preparing at 6,218 draws: same limit in both modes.
- What this switch can take (GUESS): the gpu_write-made joins (12.0 of 19.4) become narrow; the whole join moves to the next host/placed step or the end. Upper bound = the join's waiting 4.59 ms plus the part of the 3.37 ms of pieces the thread ran itself that the helpers take instead: <= ~8 ms; realistic a few ms, because host steps (5.4 joins) and the end still join the whole spread and the helpers are busy. The line's "joins at a step ... ms after a refresh step" and the COPY ENGINE "at the join" ms are what to compare.
- What it keeps (GUESS): >= ~34 ms of the 42.2: ask 7.67, copies' remainder, front spans 2.45, card 2.12, tail 1.81, sweep/settles/sending ~7.7, refresh bookkeeping (the part of 8.0 that is not the join; S2's `VICTORY_ADD_LAST_KEY=1` cuts the repeated look-ups of it).
- Tracy reflect16 (older config, stage 3, 11,800 draws; tracy ms not comparable): thread 9 busy 48.7 ms; "a list's steps run" 10.26 self, "the write watch asked" 4.91, "front" 3.66: the steps zone there is the same join + bookkeeping mix.
- NEXT CUT: the write-watch ask, 7.67 ms (8.20/7.28 in neighbouring lines). `VICTORY_WATCH_SHARE` was `check` in 065855 (shares nothing) and `VICTORY_LANE_PAR` was not set. Their live arm (`WATCH_SHARE=1` with `LANE_PAR=1`) is stopped by: (1) its check arm was VACUOUS (run 062136: 0.3-0.4 % sampled, no correctness statement); (2) LANE-PAR-1's latent gap (a submission after a title wait stamped at its put; closed only under `LANE_PAR=1`) plus the heap twin's `preparing_needs` with the same `held` rule not yet looked at; (3) the independent review LANE-PAR-1 sec. 5 asks for before arm 2. Labels: I_Lim (cost/risk, not an impossibility).

## 7. Launch lines for MAX (one launch, ABAB not needed: launch switch)

Profile = 065855's (`VICTORY_COPY_ENGINE=pipe` required: without the pipe there is no pending spread and every candidate count is 0, NOT EXERCISED) + `VICTORY_LIST_STEPS_BESIDE=1` + `VICTORY_PREP_SPLIT=2` (instrument) + optionally live `add_last_key` 0/1 ABAB for S2. VICTORY_LOG must include `victory_gpu::host=info`.
Read: `steps giving a copy to shaders with the front spread pending, per frame (VICTORY_LIST_STEPS_BESIDE=1, ...)`: PASS = unaccounted 0 and "after their copy's piece" > 0 (expect ~12/frame or more; 0 = NOT EXERCISED); "joins at a step ... ms after a refresh step" = the part of prep_split's "refresh" that is the join. With it: the COPY ENGINE line's "at the join" ms and `joined by [gpu_write ...]` (should fall), prep_split's `refresh` ms, and Host::submit in all. Correctness observer: NOT OBSERVED in the game beyond the tests (bytes); an eye check on flicker of compute-written buffers is the cheap one.

## 8. Sources

- Code graph: not usable for the new code (snapshot older than liststeps.rs/copyengine pipe); I verified every line in the worktree by reading host.rs/copyengine.rs/prepsplit.rs/shadow.rs (`Shadow::writing`) directly, the first agent's diff whole.
- Contracts: CP.md (CP-A19 layer row, CP-A25), GX.md (GX-A2, GX-A6), WT.md (WT-A7). Kit not opened: no rule unclear.
- Exa: not used: the question is our own host-side ordering, no D3D12 behaviour involved (nothing records or submits differently).
