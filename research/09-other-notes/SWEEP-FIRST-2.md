# SWEEP-FIRST-2: fixes for SWEEP-FIRST-REVIEW-1 (verdict FIX FIRST)

12-01. Worktree W\build-sweepfirst2, branch max/sweep-first2 off max/sweep-first cc34a777b (base e9129ed77). Head b33a203f5. VICTORY_SWEEP_FIRST stays off by default; off path unchanged except P2-1 (restored).
Read first: PROJECT.md (not 'Now'), CLAUDE.md, AGENTS.md, CONDUCTOR.md, WORKBOARD.md tail, SWEEP-FIRST-1.md, SWEEP-FIRST-REVIEW-1.md.
Sources: code graph (graphify explain bare names take_coming, execute_parts, heap_buffers on docs\graph\src-current: edges confirmed, snapshot ~320 lines older than the worktree), kit graph (MCP query on ExecuteCommandLists order: only the ExecuteCommandLists pages; KIT is SILENT on which host list carries host refreshes; no new kit claim made), notes graph (MCP query: nothing newer than SWEEP-FIRST-1 / REVIEW-1), Exa: not used (no D3D12 question; the review already read the submission-order fact). Labels: CODE, TEST (ran), GUESS.

## Commits (one per finding; P2-1, the tests and the counter line share the last one) and must-fail evidence
Evidence = a mutant (the fix undone in the source) run against the tests: the named test FAILS; log sweepfirst2-mutants.log. TEST.
| commit | finding | change | test | mutant result |
|---|---|---|---|---|
| 6cc5bada3 | P1-A | give-up remembered on the slot per give call (`gave_up_in`) and one deadline per call (`Call`) | the_wait_bound_is_per_submission_not_per_claim (real `found()` path, a pass never found: the 2nd claim must not wait, took < 40 ms; a later call waits its own bound) | fails (also a_pass_not_found_in_time fails) |
| e603569f1 | P1-B | claim number (`ticket`) at claim, per-list `claimed` (key, seq, carrier); at the submission lock `sweepfirst::locked` compares: carrier below a higher number already locked for its key = 'carrier submitted after a claimer', counted + warn | a_carrier_that_locks_after_a_later_claimer_is_counted_two_threads (2 real threads) + claims_and_locks_in_order_count_nothing (control) | fails |
| a1922a828 | P2-2 | no give in execute_sync_internal | the_bake_lists_submission_does_not_claim (TEXT test on host.rs; the function needs a device) | fails |
| d85675ec7 | P2-4 | age cap 8 frames (`AGE`), counted `aged` | a_pass_older_than_the_age_cap_is_not_given | fails |
| 579d9b2c4 | P2-5 | claim takes `coming` out of the slot (Option), give_back restores it | a_taken_slot_does_not_hold_the_pass (Arc strong count) | fails |
| c61762f4e | P2-6 | only a grant of the list's own key counts as 'carries' (`carried_by`); else `older_only` counted | an_older_only_grant_is_not_the_frames_pass | fails |
| 97ef411b3 | P2-7 | handle on the beginner's note carries a generation bumped at Note::clear (reset); a late claim does not zero a recycled list's note | a_recycled_beginner_keeps_its_new_pass | fails |
| b33a203f5 | P2-1 + tests + counter | off: `Coming::wait_take` moves the Vec as before (no clone per refresh); splice and picks slot testable (`splice_at`, `PicksSlot`); 5 s short line | the_refreshes_are_spliced_at_the_noted_place_after_a_split_too, reset_clears_the_picks (slot + TEXT check that reset calls it) | splice mutant fails, reset mutant fails |
Deviation: P2-7 uses a note generation, not HostList::epoch(): the epoch moves at every change of the list (changed_something), so it would also disable the correct move off the beginner; the generation moves only at reset.
Own tests: 22 passed / 0 failed (`cargo test -p victory-gpu --lib sweepfirst`, through tools\lock).

## P1-B: is claiming inside the submission lock feasible? (design note, lock order NOT changed)
Counter fires only in a real out-of-order submit (two submitting threads in one frame); it does not fire in the tests except in the must-fail one. Claim inside the lock: `give` would wait for aside (up to 250 ms, bound per call now) while holding `submitted`, so every other submission (the line's thread, title threads in Host::execute/submit_cut) stalls behind it, and give would have to run after cut_or_plan/free_cut, which read Step::Refresh (the point of giving first). Feasible only as: wait for `found` before the lock (as now) and take the grant under the lock, no waiting there: cost = one extra short registry lock under `submitted`, but the refresh splice then happens after cut/plan decided, so plan must run again or the pass must be spliced before the plan by a pre-claim... i.e. a re-plan. GUESS, not built. Only if `carrier submitted after a claimer` is > 0 in a run.

## Not done / limits
- P2-3 (CP-A25 'better' overstated) is wording: read SWEEP-FIRST-1's 'kept better' as 'kept for the carrier; lists after the old beginner read an earlier snapshot' (review section 7).
- No test builds a real HostList (needs a device): splice and picks tested as pure parts; reset and execute_sync_internal by source text.
- check.py has no group that runs host::sweepfirst (shadow, menu... do not match); the 22 tests were run by hand through the lock.
- Not run in a game. Run use: count run at VICTORY_THIN_THREADS 8 and 1; stop if longest wait > 50 ms, gave up > 0 per 5 s, or carrier-after-claimer > 0.
- Counter lines every 5 s while on: short 'VICTORY_SWEEP_FIRST: longest wait at a claim X ms, gave up N, carrier submitted after a claimer N, bare (unpicked) passes N' with frame=, plus the existing two lines.

## Check
check.py build-sweepfirst2 --base 2f35691b6: `19:12 CHECK build-sweepfirst2 b33a203f5 vs base 2f35691b6: unified_back 6/0; keep_left 0/0; shadow 87/0; menu 150/1 NEW: switches::tests::every_victory_variable_read_is_declared; launcher 71/0; replan 23/0; lock 119/0; reuse 0/0; 1 NEW FAILURE(S); log check-logs\20261201-190331-build-sweepfirst2.log` (the one NEW is the inherited exp2 undeclared switches, expected).
Exe: release through tools\lock (1m25s). sha1 9cd2656ba6a0ae36e0fb1cfc200f97d8bc37de0f, sha256 8d3e2c313ca6d780... in W\rel045-dev2-check\sweepfirst2\play-coolfox (layout of cullcount; my-settings.txt + VICTORY_SWEEP_FIRST=1, VICTORY_CULL_COUNT=0: that module is not in this branch).
