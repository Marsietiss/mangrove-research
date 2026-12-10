# PREP-REST-1: our own submission machinery in preparing (front, card, gather, tail, heaps wait), and the first cut (Opus 5.5, 2026-12-07 21:4x-; no game, no push)

Branch `max/prep-rest` (worktree `W\build-prep-rest`, from integration c9350aab6). Switch `VICTORY_FRONT_SUM` / `front_sum` = `0|1|check`
(live, default `0` = the old walk, byte-identical path; registered by build.rs from `frontsum.rs`). Status table at the end.

Sources used: graphify-code (stage symbols: `collect_front_spans`, `.refresh_ahead()`, `.card_before()`, `.card_record()`, `begin_sync_heaps`,
then the lines read in the worktree, since the graph is a snapshot); graphify-notes (earlier attempts: PREPSPLIT runs, REFRESH-WAIT-1,
SWEEP-FIRST, CARDZONES-REVIEW-1, HEAP_TICKET history); the Larp donor tree `W\ref\larp-scout-20261207` (a8d0dee, GPL-3.0-or-later) for
each stage; the run logs 20261207-195354 and -193454; the stack capture `logs\prof\reflect30-20261207-090622.stacks.txt` (old exe, only the
top 4 stacks per thread survive in the file: not usable for the front) and the Tracy summary `logs\prof\asksplit-prof-20261207-162534.txt`.
Exa: not used (nothing here is outside our tree and Larp's). Kit: not needed (host-side bookkeeping; see Contract).

## S1. Decomposition, per call, with Larp's same stage

MEASURED = prep_split=1 lines, in-world only (preparing > 10 ms and >= 15 submissions a second): run 195354 41 lines, run 193454 89 lines,
medians (p10-p90). File:line at integration c9350aab6 (`build-integration\crates\victory-gpu\src\host.rs` unless named).

| stage (prep_split name) | 195354 ms/frame | 193454 ms/frame | calls/frame | per call | what runs (CODE) | Larp a8d0dee, same place (CODE) |
|---|---|---|---|---|---|---|
| **front** | 2.23 (1.75-2.92) | 1.98 (1.80-2.68) | 21 | ~105 us | host.rs:13707-13733: `refresh_front()` is off in this profile (host.rs:17147: needs VICTORY_REFRESH_FRONT or JOIN_PARTS>1 asked; not set), so `Batch::refresh_ahead` (host.rs:18220) runs | **no such stage**: larp host.rs:9786-9850 asks once, then runs each list's steps (9864-9900). Larp refreshes in the steps only |
| . front_spans (inside front) | 1.51 (1.06-2.13) | 1.31 (1.10-1.85) | 21 | ~72 us | host.rs:18222-18246: on the submitting thread, every step of every list up to the first untaken Copy / Run / Placed becomes a `Touch` (a Vec push per step), a `ByCopy` entry + Arc clone per refreshed copy, then `written_spans` (host.rs:17218) hashes each refresh again; `ahead_insert` per due copy. Steps a frame: refresh 11-28k + fill 5.6-13.6k (list-steps counts, same lines) | none |
| . the rest of front | ~0.7 | ~0.7 | 21 | ~33 us | host.rs:18247-18265: `wide_each_at(Fanout::Ahead)` over the due copies, `nothing_new` per chunk (journal), `update` when changed (copies inside: +0.03 ms only) | none |
| **card** (the brief's "card plan 1.7") | 1.73 (1.47-2.91) | 1.78 (1.68-2.39) | 21 | | host.rs:13881-13888 `card_before` (host.rs:10604) | larp host.rs:8016 `card_before` (same lineage, one call at host.rs:10039) |
| . card_gather | 0.10 | 0.10 | 21 | 5 us | host.rs:10618: declared ranges filtered, QUEUE_ORDER held (relay), `shadow::card_dirty` | larp host.rs:8030-8057: the same, plus `flights()` for the compute queue |
| . card_record | 1.62 (1.38-2.77) | 1.68 (1.58-2.19) | 13-17 | ~95-120 us | host.rs:10712-11290: CARD_WORK lock; plan of compared ranges (lazy pick, sweep); with SEND_OVERLAP=1 (its default) `send::prepare` + `land::each_under` fan-out recording the sync list (copies, barriers, rehash passes `card_pass`) and the check list (compare passes) in parallel with the upload copies, then ExecuteCommandLists of the sync list | larp host.rs:8058 on: the same machinery. Larp's count of card copies is smaller (pieces + finals take streamed / final buffers out: LARP-PIECES-1, FINALS-PORT-1), Larp per call not measured (its log has no split) |
| **card_plan** (beside, NOT in preparing) | 0.31 (0.17-0.61) | 0.70 (0.22-1.17) | 21 | | host.rs:13367-13396: `asked_spans` for the asking beside + `card_steps` planning (VICTORY_CARD_STEPS=2) | larp: card steps exist (PLANNED, larp host.rs:9821-9833) |
| **gather** | 0.33 (0.27-0.55) | 0.32 (0.29-0.43) | 21 | 16 us | host.rs:13592-13607 `asked_spans` (host.rs:5871): a walk of every refresh step, `ByCopy` hull per copy, fresh map each call | larp host.rs:9786-9835: the same walk, `unwatched()` skip, **thread-local scratch map reused** (`ASK_SCRATCH`, 9790-9796) |
| **tail** | 0.81 (0.43-2.36) | 0.89 (0.56-2.52) | 21 | | host.rs:13968-13984 | larp host.rs:9725-9735: `make_waiting` only |
| . heaps_wait | 0.80 (0.41-2.29) | 0.87 (0.54-2.43) | 21 | ~40 us (p90 ~110) | host.rs:13970-13973 `drop(heaps_synced)`: waits for the `victory-heap-sync` thread's round (descriptor.rs:252 `begin_sync_heaps`, round = descriptor.rs:474 `sync_heaps`: GetWriteWatch over the descriptor heaps + a `land::Pool` fan-out). The round is begun early (VICTORY_HEAP_SYNC_FIRST=1: host.rs:13361) unless a wait for flights forces a new one (host.rs:13455-13470, `redo`). The heap-sync thread is 89% idle in the stack capture (2042-2098 of the .stacks file): the wait is ordering, not load | **none**: Larp mirrors a descriptor when it is written (larp descriptor.rs:217 `mirror_now`, fed by its title hooks), so no round exists at submit |
| . make_waiting | 0.01 | 0.01 | 21 | 0.5 us | host.rs:13977-13980 | larp host.rs:9731, same |

Sum of my share (MEASURED, 195354 medians): front 2.23 + card 1.73 + tail 0.81 + gather 0.33 = 5.1 ms of the preparing (brief: ~6 with
p90-ish values). All of it is on the submitting thread (the frame's critical path, PREP-GAP-1 sec. 4: the thread is busy ~35 of 36 ms).

## Ranked cuts

Which side moves: all of these are submitting-thread CPU. The frame shortens only while the submitting thread holds the frame
(PREP-GAP-1: card ~25.5 ms, frame ~36 ms, ~10 ms of slack); the GPU side is untouched by every cut below.

| rank | cut | opportunity | recoverable (label) | moves to | status |
|---|---|---|---|---|---|
| 1 | **front_spans from summaries made at list close** (`VICTORY_FRONT_SUM`) | 1.3-1.5 ms | GUESS 1.0-1.4 ms off the submitting thread (what is left: lock + compose per list, one Arc clone per new copy); the close-time cost lands on the recording threads (`victory-list-N`, 20% idle in the stack capture) and is printed in the line | recording threads | BUILT (S2) |
| 2 | heaps wait: the round asked when the title submitted (VICTORY_HEAP_TICKET=1, exists, off) | 0.8 ms | GUESS 0.4-0.8 ms; earlier: CC3 heaps wait 2.8 -> 0 (archive board 19:45 12-0x) but run 152127 NO GAIN with MERGE_SUBMISSIONS stacked (not separated) | none (it starts the same round earlier) | existing switch: arm in S3, nothing to build. Larp's route (descriptor write hooks) = HEAP_HOOKS=take, parked by the user (picture): I_Lim |
| 3 | gather from the same summaries (per copy the hull of all its refreshes in the list, `asked_ahead()` filtered at submit) | 0.33 ms (+ the beside asking's own walk inside card_plan) | GUESS 0.2-0.3 ms | recording threads | NOT BUILT (second mechanism, one commit each; rank 1 first) |
| 4 | the rest of front (the Ahead fan-out over due copies) | ~0.7 ms | U_Lim: REFRESH_FAN=guided was judged a LOSS (run 222653), so a fan-out schedule change is not it; inline when due is small is the open idea | - | NOT BUILT |
| 5 | card_record | 1.6 ms | U_Lim per part (list recording vs `send::prepare` vs ECL: no zone split; a Tracy capture with the existing zones "copies in the card's memory: taken / the list" answers it). Population cut = Larp's pieces / finals (other owners) | - | NOT BUILT: needs the Tracy split first |
| 6 | card_gather 0.1, make_waiting 0.01 | 0.11 | nothing worth a mechanism | - | - |

## S2. The cut: VICTORY_FRONT_SUM

Mechanism (CODE): `crates\victory-gpu\src\frontsum.rs` (new) + host.rs:
- `HostList::close` (after `take_coming`, i.e. after the aside pass splices its refreshes in): if the switch is not 0, one walk of the
  list's own steps makes a `Summary` (per copy: the refresh hull before its first write in the list, written or not, the refresh hull after
  that write up to a second write, the step of its first refresh; and where the walk stops: the first Copy (the card may take it) or
  Run/Placed). Stored in `Deferred::front_sum`; dropped at the steps' reset (`clear_keep_capacity`) and at a splice (`take_coming`).
- `Batch::refresh_ahead`: switch 0 = the old walk, moved verbatim into `front_walk` (same code, same order). `1` = `frontsum::due` composes
  the summaries in submission order (`Walk::apply`: the old per-step rule applied to a copy's events); a list without a usable summary
  (none, or more steps than the summary saw) is summarized here; a stop at a copy the card takes is walked here from that copy on with the
  old per-step rule. `check` = both, the old result used, compared as sets (`compare`).
- Equivalence: by construction, and by two tests that compare against the old rule on 20,000 random submissions each (one of them against
  host.rs's own `written_spans`, the function the old path calls). Order of the due spans can differ from the old HashMap order: it only
  changes which spread job refreshes which copy.

Admission line (once a second, target victory_gpu::host, only while the switch is or was on):
`front sums per frame (front_sum=.., PREP-REST-1): submissions S; lists reached N = summed at close A + walked here: no summary B, changed since
close C; unaccounted U; of the summed, walked on after a copy the card takes T; steps summed at close X, walked on the submitting thread Y;
copies in the summaries K; made at close M (Q of them on victory-submit; Z steps, W ms on the closing threads), dropped (reset or spliced) D;
check: compared P, differing F`. Candidates = lists the walk reaches; every list is summed or walked here for a named reason; U must be 0
(test). Positive control that the counters fire in the shipped configuration: at `0` nothing is counted (no line, by design: the old path
has no summaries); at `check`/`1` `lists reached` > 0 and `made at close` > 0 prove the hooks run; `differing` is the correctness observer
(0 with `compared` > 0 = exercised; `compared` 0 = NOT EXERCISED).

Contract (docs/contracts): host bookkeeping; the same spans are refreshed from the same title memory at the same point of the submission;
no title-visible behaviour changes. SILENT on all rules (no CP/MEM/LD rule names our refresh scheduling); the set equality is tested.

Commit `5c31daecf` on `max/prep-rest` (one commit, one mechanism), merges clean onto integration 8ed68d73e (`git merge-tree`), queued
on the merge train 22:1x (owner PREP-REST-1). Target dir deleted after queueing.

TESTS (`tools\lock run --kind test`, `cargo test --release -p victory-gpu --lib -- frontsum written_spans_tests --test-threads=1`,
log `W\logs\prep-rest-test3.log`): **11 passed, 0 failed**.
| test | what it holds |
|---|---|
| frontsum::the_summaries_give_the_old_walks_spans_on_random_lists | 20,000 random submissions: summaries == the old per-step rule |
| host::written_spans_tests::front_sums_give_what_written_spans_gives | 20,000 random submissions against host.rs's own `written_spans` (the function the old path calls) |
| frontsum::a_copy_the_card_takes_lets_the_walk_go_on_in_the_same_list | a stop at a taken copy is walked on with the old rule |
| frontsum::a_copy_written_before_its_refresh_counts_its_later_refreshes_only_if_new | the write-before-refresh case |
| **frontsum::the_submitting_thread_walks_no_step_of_a_list_summed_at_close** | **MUST FAIL on the old code**: the old walk walks every step on the submitting thread; here 0 steps for 50 summed lists; positive control in the same test: without summaries every step is counted (`STEPS_HERE == steps`, `NO_SUMMARY == 50`) |
| frontsum::the_admission_line_accounts_for_every_list | `lists reached 3 = summed 1 + no summary 1 + changed 1; unaccounted 0` |
| frontsum::check_counts_a_difference | the `check` observer counts a differing set (it can fire) |
| frontsum::the_switch_is_off_by_default | default index 0; every choice parses through the mod menu / control pipe (`parse_change`) |
| 3 written_spans_tests (old) | unchanged, pass |
A wider run (`... -- frontsum written_spans_tests front_sums perf:: modmenu switches`, log `prep-rest-test2.log`, before the count fix):
232 passed, 3 failed: mine (`SUMMED` 52 vs 50: the test's loop overshot 50 lists; fixed with `truncate(50)`), and two that are NOT
mine (CODE): `switches::tests::every_victory_variable_read_is_declared` (known, tools\check-groups.json:239; card_steps/learn.rs,
rtdump.rs, code_splice variables) and `host::modmenu::tests::changes_are_checked_before_anything_changes` ("narrow_barriers 0":
list/narrow.rs from 0a81f46ac NARROW-BARRIERS-1, unchanged by this branch; `parse_change` has no route for it at c9350aab6, so it fails
on the base too; NOT in check-groups.json's known list: for MAX's train check). Not run: the full check.py (the conductor's, per train).

## S3. Run plan for MAX (one launch, ~70 s in world, shop pose; MAX runs it)

Exe: the integration exe after the train that merges `max/prep-rest`. Profile: `rel045-dev2-check\cause-b1-rev\play-coolfox\profile-batch2.txt`
with exactly these differences:
- `+ VICTORY_PREP_SPLIT=1` (the split lines; 193454 had it live at 1);
- `+ VICTORY_FRONT_SUM=0` (named explicitly; the arm's first phase is all-new-switches-off);
- `VICTORY_LOG`: unchanged (the line is `victory_gpu::host=info`, already in it).
Nothing else (do not touch LARP_PIECES / LARP_SEND switches: other owners; if 193454 parity is wanted, the comparison is against that run's
split, which had LARP_PIECES=liveplus: say so in the verdict).

Phases (live, `set_switch front_sum ...`; pose = `pose-shop.json` = VICTORY_START_SPOT -2017,-5344,5.98,0, still camera):
1. `front_sum=0` 20 s: reference (front, front_spans, preparing, frame ms).
2. `front_sum=check` 15 s: `differing` must be 0.0 with `compared` ~21/frame. Any `differing` > 0 or the warn "the summaries' spans differ"
   = stop, keep 0.
3. `front_sum=1` 20 s: the answer.
4. `front_sum=0` 10 s: ABA closure.
Stop the run as soon as phase 4 has 8 lines (`play-coolfox\STOP-RUN`).

The lines that answer it:
- prep_split=1 `preparing split per frame`: `front X` and `front_spans n X` (phase 3 vs 1/4; expected front_spans 1.3-1.5 -> GUESS 0.1-0.4),
  `preparing P ms` (expected P down by about the same), `Host::submit in all`.
- `front sums per frame`: `unaccounted 0`; `lists reached = summed ...` with `no summary` small (the card-steps list each submission is
  expected there: ~1/submission) and `changed since close` ~0; `walked on the submitting thread` far below `steps summed at close`;
  `made at close ... Q of them on victory-submit` (Q > 0 means the cost moved onto the critical path for those lists: report it);
  `W ms on the closing threads` (the cost moved to the recording threads).
- frame line: ms/frame and draws/frame per phase (phase 3 vs 1 and 4).
Tracy (mandatory for a perf verdict): a second launch with the tracy exe of the same commit (`python -I tools\prof.py build`), the same
profile + `VICTORY_FRONT_SUM=1`, 30 s, `python -I tools\prof.py tracy <arm> --seconds 20`; read the submitting thread's busy ms and the
zones "submit: the refreshes made ahead of the writes" (front) and "closing a host list" (where the summaries now go, per thread).
Optional same launch (existing switch, no build): phase 5 `VICTORY_HEAP_TICKET` is launch-only (`opted!`), so it needs its own launch:
not in this one.

Picture: the cut changes no picture by design (same spans refreshed), but CLAUDE.md's first rule applies to "memory routes": a 30-frame
sheet + blink map from the recording of phase 3 against phase 1 before any "picture normal" claim.

## Status (scope record)

| id | status | evidence / what is left |
|---|---|---|
| S1 | done | table above: MEASURED medians from 195354 (41 lines) and 193454 (89 lines), file:line at c9350aab6, Larp a8d0dee counterpart per stage. Per-part split of card_record (1.6 ms) is NOT measured: U_Lim, needs the Tracy capture of S3 |
| S2 | done (built, tested, queued; NOT RUN) | 5c31daecf on max/prep-rest, queued; 11 module tests pass incl. the must-fail; admission line built. Ranks 2-6 NOT BUILT: rank 2 is an existing switch (HEAP_TICKET, launch-only, its own launch); rank 3 (gather from the same summaries) is the next commit; ranks 4-5 U_Lim until the Tracy split |
| S3 | done (plan written; MAX runs it) | one launch, 4 live phases at the shop pose, profile diff, answering lines, Tracy second launch: section S3 above. Not run (agents never launch) |

What the cut can and cannot buy (labels): front_spans 1.3-1.5 ms MEASURED is the opportunity; recoverable GUESS 1.0-1.4 ms of
submitting-thread time; the frame only shortens while the submitting thread holds it (PREP-GAP-1: it does, ~35 of 36 ms busy); the
GPU side does not move. The cost lands on the list-closing threads and is printed (`W ms on the closing threads`, `Q of them on
victory-submit`): if Q is large the saving shrinks (U_Lim until the run).
