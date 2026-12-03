# SETTLE-COUNT-1 - VICTORY_SETTLE_COUNT, the count stage only (12-02 19:45, Sonnet)
Commit 68dfdf19d on max/settle-count (from count-launch 0f59631f1), worktree build-settle-count. Nothing run, nothing pushed. Count only: no plan, wait, copy or landing changes.
Sources: code graph SKIPPED (snapshot behind; worktree lines read directly), kit graph SKIPPED (host-side, contracts already hold LD/CP), Exa SKIPPED (nothing outside our code decides it).
Contract: READS LD-A1, CP-A25, CP-A14; LD-A15 stays SILENT (nothing served).

## Files
- host/settle_count.rs (new): switch (launch_var), classes, folds, line, tests (10).
- shadow.rs: `settle_probe` (one look at a writer), `journal_skips` (C6), 4 tests. host.rs: hooks in from_writers_stale, from_writers_checked, wait_for_other_writers, relay_worker/relay_land, late_line (line printed beside drain::line; needs late()). queue/behind.rs: 3 one-line hooks. send.rs:1266: test compile fix only (ID3D12Fence path; was broken on the base).
- Line: target victory_gpu::host (Play-mangrove.cmd line 45 has victory_gpu::host=info: passes, no change needed). Starts "settle count per frame (VICTORY_SETTLE_COUNT=1)", 65 fields, per frame.

## What is counted (all per frame, in WAITS)
- waits and ms by cause: title-wrote, replan-again (LineMoved), other (cause set in from_writers_checked).
- per wait shape (title-wrote and replan-again): no piece / only U2 / U3U4 / U5 / U6 / other, waits and ms. Decider: only-U2 share.
- pieces and KB per class: U2 landed (no pending range overlaps), U3 partly covered, U4 covered no snapshot, U5 read failed, U6 writer in the air (covered + snapshot + readable, or merge/snapshot lock busy), other. U6 split busy / same bytes / differing.
- landed KB equal / unknown (byte check of the landed claim; unknown = not equal or unreadable, never equal).
- C2v: KB compared after the wait; differing bytes noted (journal says page written since: title or a landing) / UNNOTED (the red flag) / unjudged; pieces unchecked (too big: 1 MiB piece, 4 MiB wait, or unreadable).
- C6: pages of U2 pieces the reader's journal says clean (would be skipped), pages, pieces unjudged.
- C5 ms: card (wait start to the relay thread taking the flights), landing to pending-empty, to by_copy rebuilt, wake after; waits with no take found.
- critical path: ms title threads waited (room in line, at a present, for a drain; counted when each ends), waits with any, queued submissions at start/end, waits where the queue grew.

## Refute points answered
- A P1-2 / P1-2a: classes from ONE look: merging try_write, pending lock kept while before is try_locked (copy_back_done's order); landed = pending alone. Test: just-landed = U2.
- A P1-3: class is the probe's own reading, not a later one; C2v bytes taken in the same locked section; noise split by journal stamps (taken just before the section); C6 added; C5 split pending-empty vs by_copy-rebuilt.
- A P0-1/P1-1 (a' needs ask, copy whole): not applicable, a' not built; C6 and C2v measure the hazard.
- B P0 critical path: title-blocked ms + queue growth per wait. LIMIT (I_Lim): a title wait still in progress at the wait's end is counted in the next window.
- B P1 U6 added; counts in waits; shapes split by cause. B P2: one scene is all a run gives; thresholds unjudged.
- Not answered: the UB=0-not-shipped point (a decision, not a count); LD-A15 overlap (C3) not counted.

## Tests, mutation each catches
settle_count (host-only): classes_on_own_timeline (swapped arm); just_landed_is_u2_not_u4 (snapshot before pending: RUN, fails 3 tests); writer_in_the_air_is_not_u2 (U6 counted U2); fold_counts_waits_not_pieces (pieces as waits); wait_splits_card_landing_rebuild_wake (parts not adding to the wait); critical_path (queue growth wrong end); c2v_separates_noted_from_unnoted (journal compare inverted; unnoted > 0 positive control); line_has_every_field_once (field without name/dropped); off_counts_nothing (a hook ignoring the switch); hooks_follow_a_wait (pieces of an Other wait kept).
shadow (device): settle_probe_classes_by_pending; landed_claim_counts_equal_bytes (unknown as equal); probe_waits_for_pending_and_never_for_a_landing (flag instead of lock; blocking merge lock); count_never_alters_the_plan (probe changing pending/snapshot/bytes or the answer; control: on classes U2).
Added check group "settle_count" to W\tools\check-groups.json (single-threaded).
Check: `- 19:44 CHECK build-settle-count 0f59631f1+dirty vs base 4030004c9: settle_count 10/0; shadow 120/0; NO NEW FAILURES; log check-logs\20261202-194042-build-settle-count.log` (first full run: lib test build broken at send.rs:1266 ID3D12Fence on the base; fixed with the full path, nothing else touched).
Exe: build-settle-count\target\diag\victory.exe, SHA256 5df34e36b484279ac19175616624dc59177cb31d98e55dba2a04321fdde492f7 (diag, built from 68dfdf19d).
Not checked: a real run (C5 stamps and queue hooks only exercised by unit folds); off-cost by measurement.

## Review fixes (SETTLE-COUNT-REVIEW-1, second commit on 68dfdf19d)
- Probe: merging try_read (readers coexist, a writer = in the air). Off: no clock read (hooks pass the Instant). Critical path: label "3 hooks only", clipped to the wait, per-thread max, "title-hook waits seen"; 0 seen = UNKNOWN. New "U6 unresolved". 68 fields. send.rs: import form.
- Not done: end-to-end control through wait_for_other_writers (needs a device Host and a live line; not cheap), the fold and hook tests stand instead.
- check (groups: settle_count, shadow, unified_back, keep_left, inplace, replan, foxcopyup, card_steps, lock, menu, reuse): `- 19:54 CHECK build-settle-count 68dfdf19d+dirty vs base 4030004c9: settle_count 12/0; shadow 120/0; unified_back 6/0; keep_left 0/0; inplace 15/0; replan 23/0; foxcopyup 4/0; card_steps 24/0; lock 158/0; menu 150/1 (1 known); reuse 0/0; NO NEW FAILURES; log check-logs61202-195021-build-settle-count.log`. Exe hash above is of the first commit (MAX builds the merged one). check-groups.json "settle_count" group lives in W	ools (not in the repo): keep it.
