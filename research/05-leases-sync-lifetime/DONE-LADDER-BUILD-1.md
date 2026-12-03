# DONE-LADDER-BUILD-1 (2026-12-02, built, NOT run)
Worktree build-done-ladder, branch max/done-ladder, from 0f59631f1. Count only. Sources: code graph (explain on fence::set,
send::prepare; snapshot behind HEAD, lines re-read in the worktree), Exa and kit graph not used (no done-signal promise in doubt).
## Commits
1. e873ce246 ring-book port (credit max/ringbook 7174fd8a8 + 606e4e3fe): ringbook.rs, ringhook.rs, callhook::hook_entry_scan, tls::title_index,
   run.rs install. CHECK only: ringhook parses `live` as off, ringbook::set_mode stores Live as Check outside tests. P1-1: give-back chain
   walked by ReadProcessMemory reads, 8-aligned, no repeats, stop and count (give_chain_invalid). P1-2: ringhook tests drive take/slow/give
   with fake regs + fake image. Residual: the book's hooks still take its Mutex on title threads (as ported); the ladder itself never does.
2. ac7a18d5e VICTORY_DONE_LADDER (default 0, one OnceLock read): crates/victory-gpu/src/ladder.rs (+ ladder/tests.rs), hooks in fence.rs,
   frame.rs, host.rs (2 landing loops, 2 flight sites, submit entry), host/send.rs, shadow.rs, throttle.rs (line), ringbook.rs.
## Refute points -> where answered
- A P0-1/P0-2 told at publish: fence::set stamps before the store (and before the waiters lock), Late::Write stamped before write, origin
  before token write; polls push nothing. Fence set outside the landing loop with flights up -> those copies UNKNOWN (unordered). Fences
  readable by address are counted (address_handed). Tests g, h, s.
- A P0-3 / B P0-1 ring book absent -> A/B/D UNKNOWN(n) 'ring book absent'; relevant only from take/give events. Test e.
- A P1 no confirmed D/C: C always UNKNOWN; D labelled potential, no 'confirmed' in the line (test i, c). Same-path A apart (test f).
  P1-4 drops taint the line (test j). P1-5 relevance needs 30 cycles (test d). P2 wording: no unchanged claims (test p); verdict reads no
  clock (test k); no off/off baseline -> overhead UNKNOWN with noise floor 3 ms (binding 1).
- B P0-2 line prints 'L0 opened: yes/no, runs n', VOID flag after 30 s without a direct run (script must STOP-RUN on 'VOID'; script not touched).
  B P0-3 thresholds X=90% count AND MB, Y=1%, n of N with MB, unjudged by reason, rule-of-three, 60 s judged load, 3 words + scene (test l, m).
  B P2: known-B control, D UNKNOWN without chunk, busy-slot drops (tests b, n, u, o). Log target victory_gpu::host (launcher line 45 has =info).
- Binding: overhead UNKNOWN; two controls required (also run at each line: controls_hold, test o fails them under a broken timeline);
  zero-copy opened is a per-line precondition, not-opened = VOID never absent (test l).
## Tests (ladder::tests, 21, single-threaded; mutation each catches in the test comment)
a read-before-done=A; b potential=B once, D only in window; c never-given-back; d relevance; e ring book absent; f same-path; g publish vs poll;
h unordered; i D potential; j drops; k verdict no clock; l thresholds; m line terms; n no chunk=UNKNOWN; o controls; p wording/overhead;
q off pushes nothing; r hooks end to end; s fence hook before store; t host/send/frame/shadow site pins; u busy slot drop.
## Not done / limits
Level 2 markers, Flip/Present kinds, lane-copy judgement (counted only, 'no read-bound marker'). Frame numbering assumed same series as
origin tokens (throttle book does the same). Hook ns measured; frame-ms effect not resolvable in one launch.
## Check (tools/check.py, quoted)
- 23:14 CHECK build-done-ladder ac7a18d5e vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 116/0; inplace 15/0; replan 23/0; lock 158/0; smoke 342/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-230938-build-done-ladder.log
## Exe
W\build-done-ladder\target\diag\victory.exe sha256 7af751840f3e05f7c253f3beefcde0d23c9df45e1b682aaef0470449aa21f36a
Run: VICTORY_RING_BOOK=1 VICTORY_DONE_LADDER=1 VICTORY_DONE_LADDER_SCENE=<name> + the 190231 set; STOP-RUN on 'VOID'.

## REVIEW-1 fixes (commit 4aaf51785; all 7 P1 + cheap P2)
- P1-1 group 'ladder' (ladder:: + ringbook::, 1 thread) added to tools/check-groups.json. Check, verbatim:
  - 23:30 CHECK build-done-ladder 4aaf51785 vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 116/0; inplace 15/0; replan 23/0; lock 158/0; ladder 34/0; smoke 344/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-232527-build-done-ladder.log
  - Mutations actually run (made, run, reverted; ladder.rs identical to the committed file afterwards):
    1 positive control: `Some(d) if r < d` -> `r > d` in Joiner::resolve: 9 FAILED, 14 passed, including a_read_before_done_is_a_and_done_first_is_not,
      a_potential_case_counts_b_once_and_d_only_inside_the_window, d_is_potential_never_confirmed, the_controls_hold_and_fail_when_the_classifier_is_broken.
    2 unidentified-chunk control: chunk_of falls back to Some((addr,0)) instead of None: 2 FAILED, 21 passed:
      a_copy_with_no_chunk_is_unknown_never_zero, the_controls_hold_and_fail_when_the_classifier_is_broken.
- P1-2 take_after / slow_after / read_writer / TLS entry / ring globals / tell: safe reads (ringbook::safe_read*); install verifies all six sites
  (writer pinned bytes 41 57 41 56 41 55, others a whole prologue starting with a push; no image hash: U_Lim) then patches; partial install = book off;
  hooks_ready needs take + both give-backs. Tests: the_title_pointer_reads_never_fault, the_site_check_is_real_and_both_give_backs_are_needed.
- P1-3 wording fixed everywhere; line prints ring-book hook calls, us/frame and safe reads next to the ladder's. P1-4 ABSENT -> INCONCLUSIVE while
  flip/present (always, not hooked) or by-address paths exist; listed in the line. P1-5 sticky taint (taint_floor). P1-6/7 same-path: B, D UNKNOWN, no bound.
  P2: same-path A UNKNOWN where not looked, no_done printed, judged secs per relevant kind, LAID drained.
- Consequence: ABSENT-IN-MEASURED-WORKLOAD cannot print in this build (flip/present unhooked); a clean run reads INCONCLUSIVE with B/D counts.
- Exe now: sha256 6d1ae808182592ccfd0d172f5e890b248f62e472db3512466203aaf51012a33e (supersedes the one above).

## Launch 2 (commit aa10338cd; from LADDER-LAUNCH-1.md)
- Line now prints: ring takes / give-backs seen, bases known, ring globals as the hooks read them (start, len, chunk), a per-copy no-chunk reason
  histogram (ring book off / no take seen / address below every base / past the chunk end / run crosses the chunk end / take after the copy /
  give-back before the copy) with a printed sum check against the no-chunk count, and per-hook (slow path, take, give-back, writer, other)
  calls, safe reads and us per frame with the total (target under 1000 us, measured).
- chunk_of tries the newest 8 bases at or below the address. Ring globals cached (re-read on every 1024th out-of-ring base), give-back node = ONE safe
  read, writer TLS block = one kernel read per thread then plain reads, state = one 12-byte read, 8 foreign nodes in a row stop the walk.
  Caveat (I_Lim): the writer's plain reads rely on a live thread's TLS block staying mapped (validated once by the kernel read); not a measured cost yet.
- Ring-book log target: victory_gpu::ringbook (info; its line every 512 tells). Add victory_gpu::ringbook=info to VICTORY_LOG.
- Mutations run (made, run, reverted): CANDIDATE_BASES=1 -> the_lookup_tries_the_newest_few_bases FAILED; reason not recorded ->
  every_no_chunk_copy_has_one_reason_and_the_sum_is_checked FAILED; globals re-read per node -> a_node_walk_does_one_read_per_node_and_the_globals_are_cached and
  a_foreign_chain_stops_after_a_few_nodes FAILED.
- Check, verbatim: - 23:50 CHECK build-done-ladder aa10338cd vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 116/0; inplace 15/0; replan 23/0; lock 158/0; ladder 36/0; smoke 347/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-234400-build-done-ladder.log
- Exe: W\build-done-ladder\target\diag\victory.exe sha256 ef7514d7cd0f877346f989ef032fd29a96324118f2ddee9b4e1d6e3b1cca7278
- Pass for launch 2: takes > 0 and the histogram explains every unjudged copy ("reasons sum N: check ok").

## REVIEW-2 (commit 6117bef5e)
- P1: walk_give_chain's stop after 8 foreign nodes is counted (Counters::give_chain_cut) and sent to the ladder (Ev::Cut); copies laid out before a cut are
  unjudged ('give chain cut after the copy'), never A; the line prints cuts seen. Nodes left unwalked are unknown (not claimed).
- P2: labels (nearest bases by address; window-exhausted reason; precedence in the doc comment; sum check = no-leak check only); unset ring globals re-read every 1024th call.
- Mutations run: cut ignored -> a_cut_give_chain_after_the_copy_makes_it_unknown_not_a FAILED; silent stop -> a_foreign_chain_stops_after_a_few_nodes FAILED;
  window label folded -> a_window_exhausted_lookup_has_its_own_reason FAILED.
- Check, verbatim: - 00:03 CHECK build-done-ladder 6117bef5e vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 116/0; inplace 15/0; replan 23/0; lock 158/0; ladder 38/0; smoke 347/0; foxcopyup 4/0; cpuonly_count 0/0; NO NEW FAILURES; log check-logs\20261202-235741-build-done-ladder.log
- Exe: W\build-done-ladder\target\diag\victory.exe sha256 c8eb1a6fd2af51a94df99a579574659b549bc1feb1c8ef6a2a5e7635b28f960c
