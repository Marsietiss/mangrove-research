# TITLE-RAISE-3 (2026-12-01 ~18:50)

Branch max/title-raise3, worktree build-raise3, off max/title-raise2 49e05137f. Head 5f8084bbc. 8 commits, one per item, author Marsietiss. Fixes TITLE-RAISE-2-REVIEW.md (FIX FIRST). Labels: MEASURED / CODE / EXA.
Read: PROJECT.md (not Now), CLAUDE.md, AGENTS.md, CONDUCTOR.md, top of MAX-MORNING.md, tail of WORKBOARD.md, TITLE-RAISE-2.md, TITLE-RAISE-2-REVIEW.md.
Sources: code graph (`graphify explain "crates/victory-gpu/src/watch.rs::Held|wait_opening|change_done|unsole" --graph docs\graph\src-current\graphify-out\graph.json`: Held.wait callers settled() 3936 and armed_and_opened() 6327; wait_opening callers incl. armed_and_opened; change_done called from again_after_change). Exa (Sleep docs, Raymond Chen, J. Duffy): Sleep(0) never lets a lower-priority thread run, Sleep(1) does; the balance set manager lifts a starved thread after about 3-4 s. Kit graph not used: no claim here is title-visible beyond TITLE-RAISE-2 (SILENT stands).

## Commits (order)
1. 89227146a leak check: `title_raise_leaked()` (entry flagged raised, span depth 0) + stall dump line "title threads at time critical in no raise (VICTORY_TITLE_RAISE=2): N [ids]", seen twice 30 ms apart; only with VICTORY_FREEZE_HOLDER=1 and level 2.
2. f692a1256 P0-1 `Held::wait`: the outer raise moves into the new Held (inner depth-2 raise dropped first). The reviewer's candidate, checked: after `Held::new` the new hold has depth 2 and `raised: None`; taking it and putting the outer one in is the same as the intended nesting. Nested case covered by test.
3. 5fbdf082a P2-1 `now` read again under the entry lock.
4. c15d1e2d9 P2-2 `stale()`: flagged raised, own thread, DEPTH 0 = not raised (set and read).
5. 59308a968 P2-3 `is_ours` fails closed (query error, zero start, module lookup failure = ours).
6. 97b2aad5d P2-5 unsole path: `wait_opening_unraised` drops the raise before the wait.
7. 40e72ccb3 P2-6 `change_done` sleeps 1 ms from the first sleep try while at time critical (`change_done_pause`); unchanged otherwise (still bounded to 1 s).
8. 5f8084bbc tests: level 0 and level 1 around Held::wait.

## Tests, MUST-FAIL evidence (MEASURED; through tools\lock kind test; --test-threads=1)
Run A = tests of all 8 commits on the tree with ONLY commit 1's feature (no fixes): 22 pass, 8 FAIL (log raise3-logs\s0.log). Run B = HEAD: 30 pass, 0 fail, + freeze_holder 7 pass (raise3-logs\final.log).
Fail on 49e05137f-equivalent, pass at HEAD:
- watch::tests::level_2_a_title_thread_that_waits_with_the_guards_comes_back (P0-1: priority 15 after wait, drop and end; leaked true)
- watch::tests::level_2_a_title_set_during_the_wait_is_kept_and_given_at_the_end (stays 15, set never given)
- watch::tests::level_1_a_title_thread_below_normal_that_waits_with_the_guards_comes_back (same defect at level 1: stays 1)
- title_raise::tests::level_2_a_set_by_another_thread_while_a_raise_begins_is_not_lost (P2-1)
- title_raise::tests::level_2_an_entry_flagged_raised_by_a_thread_in_no_span_counts_as_not_raised (P2-2)
- title_raise::tests::level_2_a_thread_that_cannot_be_classified_is_ours (P2-3)
- watch::tests::level_2_a_raised_waiter_for_an_opening_is_lowered_while_it_waits (P2-5)
- watch::tests::change_done_sleeps_1_ms_at_time_critical_and_is_as_before_otherwise (P2-6)
Pass in both (controls / guards): level_2_a_title_thread_that_waits_inside_an_outer_raise_comes_back (nested), level_2_a_panic_in_the_wait_gives_the_priority_back, level_0_a_title_thread_that_waits_with_the_guards_is_never_touched, level_2_the_leak_check_names_a_raise_never_given_back_and_only_that (positive and negative control), level_2_says_whether_this_thread_is_at_time_critical, the_leak_line_counts_and_names_the_threads.
First attempt had two tests using priority -3 (not a value the system keeps: THREAD_PRIORITY -3 maps to a neighbour); changed to -2 (found by running them; the earlier run's failures at HEAD were that, not the code).

## Level 0 / 1 / alt byte-identical (CODE argument + tests)
Level 0: `title_raise()` returns at `!on()` before any new field is touched; `span_enter`/`span_leave` are only reached after `counted` (on). `change_done_pause` returns `tries > 200` when not at time critical, and `AT_TIME_CRITICAL` is set only by level 2. `wait_opening_unraised` with level 0: drop of a `counted:false` raise = no-op, wait_opening as before. `is_ours` is called only at level 2. `alt` = choices 0 and 1 only. Level 1: raise path untouched except it now has the Held::wait fix (it had the same leak in the base: intended change). Tests: level_0_... (nothing touched), level_1_... (comes back). Not shown by a binary diff of an exe.

## Check
`python -I tools/check.py build-raise3 --base 2f35691b6`:
18:45 CHECK build-raise3 5f8084bbc vs base 2f35691b6: unified_back 6/0; keep_left 0/0; shadow 87/0; menu 150/1 NEW: switches::tests::every_victory_variable_read_is_declared; launcher 71/0; replan 23/0; lock 127/0; smoke 329/0; reuse 0/0; cullrb 8/0; 1 NEW FAILURE(S); log check-logs\20261201-183628-build-raise3.log
That failure is INHERITED: the panic names only VICTORY_CULL_COUNT(_HASHES), DESC_MIRROR_CAP, SKIP_UNREAD_TWINS, THIN_PEEPHOLE(_COPIES) (exp2 lineage, cullcount.rs, descriptor.rs, descriptor/host.rs, list/thin.rs). This diff adds no env read (`git diff 49e05137f | grep VICTORY_` shows only VICTORY_TITLE_RAISE in text of strings/comments). The 5 menu failures of raise2 are gone (commit 3 of raise2).

## Exe
Release through the lock (kind build, `cargo build --release -p victory -j 8`, 1m12s). victory.exe sha256 50c1baaf621a1ab8ccc692d9d82959f7312a5bfc0da96e01f3c81fd724e7638c. Folder rel045-dev2-check\raise3\play-coolfox (copy of cullcount\play-coolfox, its Play-mangrove.cmd and my-settings.txt + `VICTORY_TITLE_RAISE=2`, CRLF). Not run.

## Leftovers
- Not measured: cost of level 2 (3 syscalls + 2 locks per outermost span); P2-4 DLL threads counted as title (accepted); BACKGROUND_MODE restore unverified.
- Leak line only when VICTORY_FREEZE_HOLDER=1 (stall dump); no once-a-second leak line (stall only). Run check: stop at the first line with N > 0.
- Starvation test of raise2 still not reproducing the 4-5 s; no game run, no frame time yet.
- P2-6 sleeps 1 ms per try only while at time critical, up to 1 s total as before.
- Smoke timing test copy_page_mappings_lets_a_title_map_run_between_ranges passed this time (known flake).
