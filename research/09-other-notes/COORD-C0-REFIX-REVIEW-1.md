# COORD-C0-REFIX-REVIEW-1: independent re-review of the C0 FIX commit

Date: 2026-12-03. Reviewer: independent RE-review sub-agent (NOT the fixer, NOT the first
reviewer). CONDUCTOR step 6, the independent read the fixer explicitly left owed. OFFLINE
ONLY: no network, no GitHub read/write, no issue/PR touched, no game, no cargo, no subagent,
no background loop. Local git reads, local file reads, and scratch-clone experiments only.
`W\coord-tool` and `W\coord-private` were NOT modified (verified clean at handback). All
execution ran on scratch clones `W\coord-c0-refix-a` (clean) and `W\coord-c0-refix-b` (mutant
workbench), plus scratch scripts in `W\coord-c0-refix-scratch`; all three removed after the
evidence was captured.

UNDER REVIEW: `W\coord-tool` commit cc58be725a4a625731863fe9d76de4d812f2a510 (cc58be7) on
fe9cf99, 59 tracked files (13 modified, 0 added/deleted), NO remote. Fix note:
COORD-C0-FIX-1.md. First review: COORD-C0-REVIEW-1.md (PASS WITH FINDINGS, F1..F7). Design:
COORD-ISSUE-DESIGN-1 REVISION 4 (sections 1-21, 26 operative; new 27). Build note:
COORD-C0-BUILD-1.md (CORRECTIONS section).

## VERDICT: PASS WITH FINDINGS

Every original finding F1..F7 is GENUINELY CLOSED, not merely test-present. I re-derived the
suite and stubcheck myself, re-ran both fifth mutants against the MUTATED ENGINE on scratch
clones (both now DETECTED, with the exact failure counts the fixer claims), removed the F2
call and watched the wiring test fail, reintroduced a real handle and watched the hygiene
test fail, and probed F1/F5/F7 with my own variants. The two overclaim corrections are
explicit and marked in all three required places. The committed tree is hygienic (59/59,
zero dashes, zero kit markers, zero real handles).

ONE NEW FINDING (R1, P2 coverage, I_Lim, same class as F3/F4): my own sixth mutant, a keyword
gate that scans only the FIRST line of a commit message, SURVIVES the full 246-test suite
(246 OK). The "every commit message is scanned for closing keywords" guarantee has no
distinguishing must-fail for a keyword in a multi-line message BODY. The current engine is
correct (it scans the whole message); the gap is regression-detection, exactly as F3/F4 were.
It does not block offline C0, but should be closed before C3/C5 rely on the keyword gate.
Plus four minor observations (O1..O4), none blocking. Nothing is classified H_Lim; nothing is
declared impossible.

## 1. Suite and stubcheck, re-derived myself (actual output, clean clone A)

`python -I tests/run.py`:

    Ran 246 tests in 6.999s
    OK

exit 0, 0 failures, 0 errors (was 220 at fe9cf99; +26). The REFUSED / REFUSE TO RUN lines
interleaved in stdout are the expected CLI-gate test output.

`python -I tests/stubcheck.py` (12 gates, was 6):

    gate / named test                                              stub     engine
    t_pr_base_tree_not_over_refused                                FAIL     PASS     OK
    t_audit_winner_event_without_server_evidence_flagged           FAIL     PASS     OK
    t_halfstate_standdown_no_winner_repair                         FAIL     PASS     OK
    t_audit_forged_claim_without_journal_ignored                   FAIL     PASS     OK
    t_approval_attestation_push_release_refused                    FAIL     PASS     OK
    t_secret_delivery_startup_sweep                                FAIL     PASS     OK
    t_commit_autoclose_keyword_colon_refused                       FAIL     PASS     OK
    t_scrub_multi_field_later_leak_refused                         FAIL     PASS     OK
    t_scrub_walker_every_text_type_deny_leak_refused               FAIL     PASS     OK
    t_reference_own_coord_branch_passes                            FAIL     PASS     OK
    t_cli_startup_sweep_wired                                      FAIL     PASS     OK
    t_flush_lock_pid_reuse_swept                                   FAIL     PASS     OK
    RESULT: ALL GATES stub-FAIL / engine-PASS

Both fixer counts confirmed (246 OK; 12 gates). Stubcheck is non-circular: I read
tests/stubcheck.py and tests/stubs/broken.py. Each new gate calls the REAL engine function
against a stub that embodies the named defect (keyword_hit_rev1 = the pre-F1 regex;
FirstFieldOnlyEngine = M5a; walk_skip_md = M5b; reference_scan_rev1 monkeypatches
_is_own_coord_branch to False; cli_main_unwired monkeypatches startup_sweeps to a no-op;
sweep_stale_lock_rev1 = pid-liveness-only). The check predicates catch Refusal specifically,
so a stub fails for the RIGHT reason, not an import error.

## 2. Both fifth mutants re-run against the MUTATED ENGINE (scratch clone B)

I mutated the engine itself (not just the permanent stub fixtures), exactly as the first
reviewer did, and ran the FULL suite:

- M5a (coord/scrub.py scrub_fields scrubs only the FIRST string field):
  `Ran 246 tests ... FAILED (failures=8)`. The 8: test_mutant_first_field_only_detected,
  the six later-field subtests of test_scrub_multi_field_later_leak_refused
  (note/reason/body/title/url/message), and the parent method. Matches the fixer's claim.
- M5b (coord/walker.py walk_tree skips the deny TEXT scan for .md):
  `Ran 246 tests ... FAILED (failures=3)`. The 3: test_mutant_walker_skip_md_detected, the
  probe.md subtest of test_scrub_walker_every_text_type_deny_leak_refused, and
  test_walker_md_leak_fails_against_skip_md_stub. Matches the fixer's claim.

Both are PERMANENT fixtures in the shipped suite: FirstFieldOnlyEngine and walk_skip_md live
in committed tests/stubs/broken.py, are imported by committed tests/test_mutants.py, and back
two committed stubcheck gates. So the detection ships, it is not a scratch-only experiment.
Pre-fix (fe9cf99, 220 tests) both survived (first review). Confirmed closed.

## 3. Per-finding verification (my own probes, not the note's word)

### F1 (keyword colon + www) CLOSED
Read coord/keywords.py: separator `_SEP = \s*:?\s*` (optional colon + surrounding whitespace)
in all three forms; URL host `(?:www\.)?github\.com`; re.IGNORECASE. My probes (clean engine):
- HIT and REFUSED at commit-message level: "Closes: #12", "fixed: #12", "Fixes: #123",
  "RESOLVES: #7", "resolved: #9", "closes:#12" (zero space), "Closes : #12" (space before
  colon), "CLOSES: #12" (upper), "closes\t#12" (tab), "Closes:\n#12" (newline),
  "This commit fixes #12 and more" (keyword in a longer sentence), "fixes: Marsietiss/Mangrove#12"
  (cross-repo colon), "closes https://www.github.com/o/r/issues/12",
  "fixed: http://www.github.com/o/r/issues/7", "closes https://github.com/o/r/issues/12/files"
  (full URL with a path), "resolve https://WWW.GITHUB.COM/o/r/issues/9" (upper host),
  "closes https://www.github.com/o/r/issues/12#issuecomment-99" (URL with fragment).
- MISS and PASS byte-identical: "Task: #12", "count stage: CP-A2, Task: #12 note",
  "Merge coord/integration into main", "branch coord/12, see #34", "see #34", "discussion #12".
  The benign non-keyword colon "Task: #12" does NOT hit (the stem must be a closing keyword).
- RANGE level (range_scan): a colon keyword in a NON-HEAD commit, a www URL in the range, a
  colon keyword in the composed MERGE message, and "resolved: #5" in the range all REFUSE the
  whole merge. Confirmed at commit-message AND release-merge range level.
- DESIGN updated: section 9 (lines 796-808) now shows `(close[sd]?|fix(e[sd])?|resolve[sd]?)\s*:?\s*#\d+`
  and `https?://(www\.)?github.com/...`, names the colon idiom and www host, and lists the
  must-fails + must-pass; section 4 (lines 319, 330-331) says "short, COLON, cross-repo and
  full-URL incl www.github.com forms, F1". The omission is gone.

### F2 (startup sweep wired) CLOSED
Read coord/cli.py: `startup_sweeps(cfg)` calls secrets.startup_sweep(cfg.secrets_dir) and
outbox.sweep_stale_lock(cfg.flush_lock); main invokes it after Config creation and BEFORE the
deny load / any read (line 114), so even a refuse-to-run startup sweeps. The CLI-level test
test_cli_startup_sweep_wired runs cli.main itself (TestCliSurface.setUp copies real deny into
the sandbox so main reaches rc 0) with a stale delivery file + stale flush lock present, and
asserts both are gone. REMOVAL EXPERIMENT (scratch clone B): deleting the startup_sweeps(cfg)
call gives `Ran 246 tests ... FAILED (failures=2)`: test_cli_startup_sweep_wired and
test_cli_startup_sweep_wired_fails_against_unwired_stub. So the test genuinely fails if the
call is removed. The must-pass counterpart (fresh delivery + live lock survive) still passes.
Confirmed closed.

### F3 / F4 (multi-field scrub + per-type walker) CLOSED
- F3: test_scrub_multi_field_later_leak_refused puts a clean FIRST string and the deny leak in
  a LATER string, parameterized over note/reason/body/title/url/message, through scrub_fields,
  stage AND public_write. The M5a engine run above proves the leak-in-later-field is the
  distinguishing case (6 subtests fail). The engine scrub_fields iterates EVERY string field
  (coord/scrub.py), correct.
- F4: walk_tree's deny TEXT scan (coord/walker.py line 224) applies to EVERY decodable regular
  file, not an allowlisted subset (the allowlist only gates ADDED unknown-extension refusal).
  test_scrub_walker_every_text_type_deny_leak_refused is parameterized over EVERY
  TEXT_ALLOWLIST extension (20) AND BASENAME_ALLOWLIST basename (5) = 25 cases. My coverage
  probe: the real base inventory (331 rows) ships 10 distinct text suffixes + 5 special
  basenames; ALL are covered by the 25 cases; the only base suffix outside TEXT_ALLOWLIST is
  .bin (grandfathered binary, handled by inventory sha, correctly not a text deny-leak case).
  test_walker_deny_leak_covers_base_types guards that the allowlist cannot shrink below the
  base types. So it is NOT a hardcoded subset. The M5b engine run proves skipping any one
  type (.md) is caught. Both mutants are permanent fixtures (section 2). Confirmed closed.

### F5 (own coord/ branch namespace) CLOSED
Read coord/allowlist.py: `_is_own_coord_branch(owner, repo)` = owner == "coord" and
(repo == "integration" or repo.isdigit()); `_is_repo_ref` returns False for them. My probes:
- OWN, PASS unchanged: "coord/integration", "coord/12", "coord/007",
  "target coord/integration, branch coord/12, issue coord/123", and coord/ inside a PATH
  ("src/coord/integration", "docs/coord/12", "coord/integration/foo").
- FOREIGN, still REFUSED (the tricky cases the brief asked for): "somecoord/repo" and
  "mycoord/integration" (foreign owner CONTAINING coord), "coord/notabranch" and "coord/repo"
  (coord/<other>, not a known branch form), "fakedonor/fakerepo", "see fakedonor/fakerepo#12",
  "port from syntheticowner/syntheticrepo", and crucially the foreign repo URLs
  "https://github.com/coord/integration" and "https://github.com/coord/12" (the URL scan
  refuses a non-allowlisted owner/repo even though the token scan would treat coord/ as own;
  defense in depth). Confirmed closed: own namespace allowed, genuinely foreign tokens refused.

### F6 (real donor handle removed) CLOSED
tests/test_allowlist.py:54 now uses the SYNTHETIC token "fakedonor/fakerepo" (the real donor
handle is gone). t_committed_tree_no_real_handles reads the EXCLUDED patterns from the private
base-content-findings.json at runtime (2 personal literals + 1 generic local-user-path regex;
never committed) and asserts no committed file carries them. REINTRODUCTION EXPERIMENT
(scratch clone B): appending one excluded donor handle to a tracked file makes the test
`FAILED (failures=1)` (path=tests/test_allowlist.py, cls=personal); reverting restores it. So
the test would fail if a handle were reintroduced. My hygiene scan over all 59 tracked files:
0 excluded-pattern hits. Confirmed closed. (The handle value surfaced in unittest's assertion
text during the experiment; it is deliberately NOT reproduced in this report.)

### F7 (PID-reuse, query-only creation time + TTL) CLOSED
Read coord/outbox.py: process_create_time(pid) is Windows-only ctypes
OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION=0x1000) + GetProcessTimes + CloseHandle (in a
finally), returns None on non-Windows or query failure. NO termination, NO os.kill in it.
FlushLock.acquire records proc_create; _lock_meta_stale treats a live pid whose creation time
DIFFERS from the recorded one as reused (stale), and only when the current query is non-None
(a failed query does NOT sweep a live holder). A legacy lock with no proc_create falls back to
pid liveness + TTL. My NON-DESTRUCTIVE probe: spawned a sacrificial child, queried its creation
time twice (stable, equal), confirmed the child was ALIVE after both queries AND after
pid_alive (os.kill(pid,0)); os.name=nt. So the binding kills/signals nothing. The suite's
test_flush_lock_live_holder_not_swept (live holder preserved, second flush still refuses),
test_flush_lock_ttl_bound_with_live_pid (legacy lock, live pid, age > TTL still swept), and
test_process_create_time_query_only (non-destructive, stable) all pass. The non-Windows
fallback is stated in code and tested via the equivalent legacy-lock (proc_create=None) TTL
path (see O4). Confirmed closed.

## 4. The two overclaim corrections (explicit, marked, original text preserved)
Verified in all three required places:
- COORD-C0-BUILD-1.md: a CORRECTIONS section at the TOP (lines 11-32) names both overclaims
  ("no personal handles" FALSE per F6; "startup sweep" never invoked per F2), marks each
  WITHDRAWN as stated, and leaves the original Deliverable/confirmation text in place below.
- COORD-ISSUE-DESIGN-1 section 27 (lines 1672-1681): both corrections explicit, marked.
- Commit message cc58be7: "Two builder overclaims corrected explicitly in the build note and
  design 27." Not silent. Confirmed.

## 5. My SIXTH mutant (R1): first-line-only keyword scan SURVIVES
I added my own mutant to coord/keywords.py on scratch clone B: commit_message_scan scans only
the first line (`keyword_hit(message.splitlines()[0])`) instead of the whole message. This is
a realistic auto-close bypass: a closing keyword in a commit BODY ("Subject\n\nCloses: #12")
is the canonical commit form and auto-closes on a later merge to default.

Result: `Ran 246 tests ... OK`, exit 0. NOT DETECTED by any of the 246 tests or 12 gates.

Positive control (the distinguishing case the suite lacks), clean engine vs M6:
- "Fix landing race\n\nCloses: #12": clean REFUSED, M6 PASS (bypass).
- "count stage\n\nbody text\nfixes #34\nmore text": clean REFUSED, M6 PASS (bypass).
- "Subject\n\nResolved: https://www.github.com/o/r/issues/9": clean REFUSED, M6 PASS (bypass).
- range_scan with a multi-line NON-HEAD commit carrying the keyword in its body: clean REFUSED,
  M6 PASS (bypass).

So the current engine is correct (whole-message scan) but the suite cannot distinguish a
first-line-only regression. NEW FINDING R1, P2 coverage, I_Lim, same class as F3/F4.
Smallest fix: add a must-fail with a multi-line commit message whose closing keyword is on a
NON-first line, through commit_message_scan AND range_scan (non-head multi-line body);
optionally keep a permanent first-line-only keyword stub mirroring the M5a/M5b pattern and a
stubcheck gate. Every keyword test message in the current suite is single-line, which is why
the mutant survives.

## 6. Minor observations (NOT findings, none blocking)
- O1 (F1, conservative over-refusal): the keyword stem has no word boundary (deliberate, per
  the code comment and the review's "over-refusal is acceptable"). My probe: "discloses #12"
  and "prefixes #12" HIT (over-refused), while "disclosure #12" and "Task: #12" do not. This
  is acceptable per the design (the fix is a private amend); noted, not a defect.
- O2 (F1, scope): a SCHEMELESS URL "closes github.com/o/r/issues/12" (no https://) is not
  caught (the _URL form requires a scheme; _CROSS requires #N). This is outside the design's
  three enumerated forms and was also missed pre-fix, so it is not an F1 regression. Whether
  GitHub auto-closes on a schemeless URL is U_Lim until C5. If the conservative gate should
  catch it, that is a small follow-up, not a blocker.
- O3 (hygiene fidelity, I_Lim): t_committed_tree_no_deny_literals and
  t_committed_tree_no_real_handles read the WORKING-TREE bytes of tracked paths
  (TreeSpec.from_git lists tracked paths, then reads the working file), not the git blob
  bytes. On a clean C0 tree with no remote this equals the committed content, so the
  guarantees hold today. Worth care if the tool ever scans a dirty tree or a specific commit
  rather than the working tree.
- O4 (F7 fallback test): the non-Windows fallback (process_create_time returns None) is tested
  via the equivalent legacy-lock path (recorded proc_create=None -> pid liveness + TTL) in
  test_flush_lock_ttl_bound_with_live_pid, not via a direct os.name mock. Adequate, since the
  code path is identical; a direct non-nt simulation would be marginally stronger.

## 7. Hygiene / scope re-derived (clean clone A)
- 59 tracked files; committed-tree walker ACCEPTED 59/59; t_committed_tree_no_real_handles
  passes (and fails on reintroduction, section 3 F6).
- 0 em dashes (U+2014), 0 en dashes (U+2013) across all 59 files.
- 0 deny-list hits (kit 0, personal 0, paths 0) and 0 EXCLUDED-pattern hits (the 2 real
  handles + generic local-user-path regex) across all 59 files.
- coord-tool clean at cc58be7, NO remote; coord-private intact (read-only use).
- Dry-run default / C0 offline unchanged (the suite's test_dryrun_zero_writes_all_subcommands,
  test_agent_no_write_path, test_c0_post_offline_refused pass; OfflineTransport untouched).

## 8. What remains UNKNOWN (classified, never called impossible)
- Exact GitHub auto-close semantics: colon form, www URL, multi-line BODY keyword (R1), and
  schemeless URL (O2). U_Lim until the C5 live probe. The conservative gate should refuse the
  body-keyword form regardless (R1's fix is warranted independent of platform confirmation).
- Live stages C1-C5: live GET transport, label bootstrap, outbox flush to GitHub, close
  posting, graveyard commit, pr-publish push, release-merge push, and the rev-list
  default..integration range COMPUTATION + composed merge message. Not built/exercised offline
  (the scan/gate LOGIC is built and tested; the live wiring is UNKNOWN, as the first review
  states).
- The non-github URL allowlist policy (over-refuses neutral public citations): U_Lim user
  policy decision, deliberately UNCHANGED by this fix (recorded open in design 7 and 27).
- BASE-CLEAN scope: whether the public base credits / json.rs test path are intended public.
  U_Lim judge/user decision; until decided the path gate stays narrower than the old generic
  regex (the new hygiene test guards the tool's OWN tree against the excluded patterns).
- Decision registry verified_by_judge=False for all three decisions; the judge must verify
  before C2. U_Lim.

## 9. Disk / rules kept
- C: free was 16.16 GB at start (BELOW the 20 GB floor, pre-existing transient churn from
  other sessions' builds; nothing pruned by me). It recovered to 26.39 GB by handback. My
  scratch clones were ~0.6 MB working tree each (the repo is 0.6 MB); all scratch removed.
- No network, no GitHub, no game, no cargo, no subagent, no background loop. coord-tool and
  coord-private NOT modified (verified). No kit text, no personal handles, no local user path
  literals, no em/en dashes in this report.

## Method note (sources used)
Read PROJECT.md, CLAUDE.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md (top) and the WORKBOARD
tail (grepped the COORD lines for lineage: build fe9cf99 -> review 3fde1ef2 -> fix cc58be7 ->
MAX read ba9d0f27) before planning. Notes graph (graphify-notes): the snapshot predates the
COORD notes (as both prior reviewers found), so the WORKBOARD COORD lines + the
review/build/fix/design notes were the authoritative lineage. Code read directly in
W\coord-tool (read-only) and executed on scratch clones (the graph is a snapshot of the game
tree, not this tool). Kit: not applicable to this offline tool (no title-visible behaviour);
the committed tree was scanned for kit markers (0). Exa: not used (offline, no network
permitted by the brief). Every claim above names what I ran or read, with the actual output.