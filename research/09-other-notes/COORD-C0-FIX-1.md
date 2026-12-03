# COORD-C0-FIX-1: fixes for the independent C0 review (F1..F7 + two overclaim corrections)

Date: 2026-12-02. Writer: C0 FIX implementation sub-agent (not the reviewer, not the original
builder). OFFLINE ONLY: no network, no GitHub read/write, no issue/PR touched, no game, no
cargo, no subagent, no background loop, no timer. Local git only (add/commit/ls-files/ls-tree),
local file reads/writes, and scratch mutant experiments (since removed).

UNDER FIX: `W\coord-tool`, pre-fix commit fe9cf9925dcd994af3f3589b18302f29518b07b0 (59 files,
NO remote). Review: COORD-C0-REVIEW-1.md (PASS WITH FINDINGS). Build note: COORD-C0-BUILD-1.md.
Design: COORD-ISSUE-DESIGN-1 REVISION 4 (sections 1-21 + 26 operative; new section 27 records
this fix). Private material `W\coord-private` stays outside every repo, never committed.

## Deliverable
- NEW commit: **cc58be725a4a625731863fe9d76de4d812f2a510** (cc58be7), on top of fe9cf99.
  59 tracked files (13 modified, 0 added/deleted; all fixes are edits to existing files).
  NO remote configured (`git remote -v` empty). Clean working tree post-commit.
- Suite: `python -I tests/run.py` -> **Ran 246 tests ... OK** (0 failures, 0 errors; was 220).
- Stub evidence: `python -I tests/stubcheck.py` -> **RESULT: ALL GATES stub-FAIL / engine-PASS**
  (12 gates; was 6).
- Committed tree passes its own walker: `t_committed_tree_no_deny_literals` 59/59 accepted, and
  the new `t_committed_tree_no_real_handles` (no real handle, no generic local-user path).
  Hygiene scan over all 59 tracked files: 0 em dashes (U+2014), 0 en dashes (U+2013), 0 kit
  markers, 0 real handles.
- Dry-run default holds for every subcommand (test_dryrun_zero_writes_all_subcommands,
  test_agent_no_write_path, test_c0_post_offline_refused all pass; OfflineTransport unchanged).

## Finding-by-finding fix table (each: named must-fail that FAILS pre-fix + PASSES after,
## must-pass counterpart, permanent stub/mutant, fail-before/pass-after evidence)

### F1 IMPORTANT (I_Lim; U_Lim exact platform semantics until C5): keyword gate colon + www
- Defect: the regex required whitespace then #/URL with no optional colon and matched only
  `github.com`, so "Closes: #12", "fixed: #12" and `www.github.com` URLs returned None (an
  auto-close bypass for commit messages and the release-merge range scan).
- Fix (`coord/keywords.py`): separator `\s*:?\s*` (optional colon + surrounding whitespace) in
  all three forms; URL host `(?:www\.)?github\.com`. Conservative over-refusal is acceptable
  (the fix is a private amend); a NON-keyword colon ("Task: #12") does not hit.
- Named must-fails: `t_commit_autoclose_keyword_colon_refused`,
  `t_commit_autoclose_keyword_www_url_refused`, `t_release_merge_keyword_colon_range_refused`,
  `t_release_merge_keyword_www_url_refused`,
  `t_release_merge_colon_keyword_in_merge_message_refused`.
- Must-pass: `t_commit_clean_colon_task_passes` ("Task: #12", "Merge coord/integration into
  main", "branch coord/12, see #34" pass byte-identical).
- Permanent stub: `keyword_hit_rev1` (the pre-fix regex). `t_keyword_colon_www_fails_against_rev1_stub`
  asserts the stub returns None for the colon/www forms while the engine hits them.
- Fail-before/pass-after: stubcheck gate `t_commit_autoclose_keyword_colon_refused` = stub FAIL /
  engine PASS. Reviewer probes pre-fix: 'Closes: #12' -> None, 'fixed: #12' -> None,
  'closes https://www.github.com/o/r/issues/12' -> None; post-fix all hit.
- DESIGN updated: section 9 regex line now shows `\s*:?\s*` + `(www\.)?`, sections 4/9 say
  "short, COLON, cross-repo and full-URL incl www.github.com forms"; the omission is gone.

### F2 IMPORTANT (I_Lim): startup sweep not wired into the CLI
- Defect: `secrets.startup_sweep` and `outbox.sweep_stale_lock` were implemented and tested but
  never invoked by `cli.main` / `Engine.__init__`; the lock-restart test called the function
  directly, hiding the gap. Hard-kill recovery was INERT in the shipped CLI.
- Fix (`coord/cli.py`): new `startup_sweeps(cfg)` calls both sweeps; `main` invokes it after
  Config creation and BEFORE the deny load / any read (so even a refuse-to-run startup sweeps).
- Named must-fail: `t_cli_startup_sweep_wired` (CLI-LEVEL: a stale delivery file + stale flush
  lock present before startup are swept by `cli.main` itself; FAILS if the call is removed).
- Must-pass: `t_cli_startup_sweep_preserves_fresh_and_live` (a fresh delivery within threshold
  and a genuinely live flush lock are NOT swept).
- Permanent stub: `cli_main_unwired` (startup_sweeps no-op).
  `t_cli_startup_sweep_wired_fails_against_unwired_stub` asserts the stub leaves the file.
- Fail-before/pass-after: stubcheck gate `t_cli_startup_sweep_wired` = stub FAIL / engine PASS.
  Pre-fix grep: neither cli.main nor Engine.__init__ referenced the sweeps (review confirmed).

### F3 P2 coverage (I_Lim): scrub refuses only the FIRST string field (M5a)
- Defect: the reviewer's fifth mutant M5a (scrub_fields skips later strings) SURVIVED the
  220-test suite; the "every public field" guarantee had no distinguishing must-fail.
- Fix: the engine already scrubs every field (correct); the GAP was test coverage. Added a
  multi-field must-fail with a clean first string and a deny leak in a LATER string.
- Named must-fail: `t_scrub_multi_field_later_leak_refused` (parameterized over which later
  field carries the leak: note/reason/body/title/url/message; through scrub_fields, stage AND
  public_write). `t_mutant_first_field_only_detected`.
- Must-pass: `t_scrub_multi_field_clean_passes_byte_identical`.
- Permanent mutant: `FirstFieldOnlyEngine` (M5a) in tests/stubs/broken.py.
- Fail-before/pass-after: stubcheck gate `t_scrub_multi_field_later_leak_refused` = stub FAIL /
  engine PASS. ENGINE-mutant scratch run (M5a applied to coord/scrub.py): **FAILED (failures=8)**
  (t_mutant_first_field_only_detected + t_scrub_multi_field_later_leak_refused 6 subtests +
  parent). Pre-fix 220-suite: OK (survived).

### F4 P2 coverage (I_Lim): walker skips the deny scan for .md (M5b)
- Defect: the reviewer's fifth mutant M5b (walker skips deny TEXT scan for .md) SURVIVED 220;
  the "every decodable file" guarantee was not proven per extension.
- Fix: engine already scans every decodable file (correct); added a per-type parameterized
  deny-leak walk must-fail.
- Named must-fail: `t_scrub_walker_every_text_type_deny_leak_refused` (parameterized over EVERY
  text-allowlist extension AND basename, 20 + 5 = 25 cases, a superset of the 10 + 5 text types
  the real base ships). `t_walker_md_leak_fails_against_skip_md_stub`,
  `t_mutant_walker_skip_md_detected`.
- Must-pass / coverage guard: `t_walker_deny_leak_covers_base_types` (every base text type is
  covered; the allowlist must not shrink below the base types).
- Permanent mutant: `walk_skip_md` (M5b) in tests/stubs/broken.py (reuses walk_tree per entry
  with scan_text=False for .md, so only the .md deny scan is reverted).
- Fail-before/pass-after: stubcheck gate `t_scrub_walker_every_text_type_deny_leak_refused` =
  stub FAIL / engine PASS. ENGINE-mutant scratch run (M5b applied to coord/walker.py):
  **FAILED (failures=3)** (t_mutant_walker_skip_md_detected + probe.md subtest +
  t_walker_md_leak_fails_against_skip_md_stub). Pre-fix 220-suite: OK (survived).

### F5 P2 (I_Lim): reference_scan over-refuses the tool's own coord/ branch namespace
- Defect: `_REPO_DIRS` lacked "coord", so "coord/integration" and "coord/12" were refused as
  foreign repo tokens (would block the tool's own PR bodies/titles at C3+).
- Fix (`coord/allowlist.py`): `_is_own_coord_branch(owner, repo)` recognizes coord/integration
  and coord/<digits>; `_is_repo_ref` returns False for them. A coord/<other> token that is not a
  known branch form stays refused (conservative).
- Named must-fail: `t_reference_foreign_token_still_refused` (a genuinely foreign token is STILL
  refused after the fix), `t_reference_coord_non_branch_refused`.
- Must-pass: `t_reference_own_coord_branch_passes` ("target coord/integration, branch coord/12,
  issue coord/123" passes unchanged).
- Permanent stub: `reference_scan_rev1` (reverts exactly the one fix).
- Fail-before/pass-after: stubcheck gate `t_reference_own_coord_branch_passes` = stub FAIL /
  engine PASS.

### F6 P2 hygiene/overclaim (I_Lim): a real contributor handle in the committed tree
- Defect: `tests/test_allowlist.py:54` used a real donor repo token as a foreign-repo refusal
  fixture. The BASE-CLEAN deny scope excluded that handle, so the walker passed and the
  builder's "no personal handles" claim was false.
- Fix: replaced with a SYNTHETIC foreign repo token ("fakedonor/fakerepo"). Added
  `t_committed_tree_no_real_handles`: reads the EXCLUDED patterns from the private
  base-content-findings.json at runtime (never committed) and asserts NO committed file carries
  any real handle or the generic local-user-path regex.
- Named must-fail: `t_committed_tree_no_real_handles` (the PRE-FIX tree FAILED it: the real
  donor handle was present; grep confirmed exactly one occurrence at test_allowlist.py:54).
- Must-pass counterpart: `t_synthetic_fixtures_only_in_repo` (synthetic fixtures hit the
  synthetic deny set, not the real one).
- Fail-before/pass-after: pre-fix grep found the handle in the committed tree; post-fix hygiene
  scan over 59 files = 0 handle hits, and the test passes (walker module 22 OK).

### F7 NIT (I_Lim; TTL bounds it): pid_alive Windows PID reuse
- Defect: `os.kill(pid,0)` can return True for a dead holder's pid via PID reuse, defeating the
  EARLY stale-lock sweep (the 3600 s TTL backstop bounds it). os.kill(pid,0) confirmed
  NON-destructive on this Python/win32 (review probed a sacrificial subprocess).
- Fix (`coord/outbox.py`): `process_create_time(pid)` queries the process creation time
  (Windows: OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION) + GetProcessTimes + CloseHandle,
  query-only, NON-destructive, no os.kill). FlushLock.acquire records `proc_create`;
  `_lock_meta_stale` treats a live pid whose creation time DIFFERS from the recorded one as a
  reused pid (stale). A legacy lock with no proc_create falls back to pid liveness + TTL (I_Lim,
  stated). No destructive probe anywhere.
- Named must-fail: `t_flush_lock_pid_reuse_swept` (pid alive = this process, recorded
  proc_create wrong -> swept; pre-fix kept it), `t_flush_lock_pid_reuse_fails_against_rev1_stub`.
- Must-pass: `t_flush_lock_live_holder_not_swept` (genuine live holder preserved, second flush
  still refuses), `t_flush_lock_ttl_bound_with_live_pid` (legacy lock, live pid, age > TTL ->
  still swept: the TTL backstop), `test_process_create_time_query_only` (non-destructive, stable).
- Permanent stub: `sweep_stale_lock_rev1` (pid liveness only).
- Fail-before/pass-after: stubcheck gate `t_flush_lock_pid_reuse_swept` = stub FAIL / engine PASS.

## The two overclaim corrections (EXPLICIT, not silent)
Recorded in COORD-C0-BUILD-1.md (new CORRECTIONS section at the top) and COORD-ISSUE-DESIGN-1
section 27, and in the commit message:
1. "No personal handles in the committed tree" was FALSE (F6). WITHDRAWN as stated; corrected
   with a synthetic token + t_committed_tree_no_real_handles.
2. "Startup sweep" was presented as operational but was NEVER invoked at CLI startup (F2).
   WITHDRAWN as stated; corrected by wiring cli.main + a CLI-level wiring test.
The original build-note text is left in place with the corrections marked above it (not silently
rewritten). The WORKBOARD build line's "no personal handles" implication is corrected by the new
COORD-FIX board line.

## Proof both fifth mutants are now DETECTED (engine mutated, reviewer's method)
Scratch clones `W\coord-c0-fix-m5a` and `W\coord-c0-fix-m5b` (copies of the FIXED working tree,
git init so the committed-tree tests run; coord-private discovered as the W sibling). The ENGINE
itself was mutated (not just the permanent stub fixtures), exactly as the reviewer did:
- M5a: coord/scrub.py scrub_fields scrubs only the first string field.
  `python -I tests/run.py` -> **Ran 246 tests ... FAILED (failures=8)**.
- M5b: coord/walker.py walk_tree skips the deny scan for .md.
  `python -I tests/run.py` -> **Ran 246 tests ... FAILED (failures=3)**.
Pre-fix (fe9cf99, 220 tests) both survived (review: 220 OK). Both scratch clones REMOVED after
the evidence was captured. The permanent fixtures (FirstFieldOnlyEngine, walk_skip_md) plus the
stubcheck gates keep the detection in the shipped suite.

## Stubcheck output (actual, 12 gates)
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

## OPEN for the judge/user (U_Lim policy, NOT changed)
- reference_scan refuses EVERY non-github URL host, over-refusing neutral public citations
  (e.g. a public paper/write-up with no personal/kit/path data). The reviewer flagged this as
  intended-by-design but a USER POLICY question. The allowlist policy on non-github hosts is
  UNCHANGED by this fix (per the brief). Recorded open in design section 7 and section 27.
- Still open from the build: whether the base credits / json.rs test path are intended public
  (BASE-CLEAN scope); exact GitHub auto-close semantics for the colon/www forms (C5 live probe);
  live C1-C5 wiring incl the rev-list range computation; secretRef CLI usability / T3 link/watch
  observability; decision registry verified_by_judge=False (judge must verify before C2).

## What was NOT done / unfixed (and why)
- Nothing in F1..F7 is left unfixed. All seven have a fix + a named distinguishing must-fail +
  a must-pass counterpart + (where applicable) a permanent stub/mutant + stubcheck gate.
- The non-github URL allowlist policy was deliberately NOT changed (user policy question, U_Lim;
  the brief says do not change it). Recorded open, not silently widened.
- No live stage (C1-C5) was built or exercised (offline only). The scan/gate LOGIC is fixed and
  tested; the live wiring (incl the actual rev-list default..integration computation and the
  composed merge message) remains C3+ UNKNOWN, as the review states.
- F7's creation-time binding is Windows-specific (query-only ctypes); on non-Windows it returns
  None and the lock falls back to pid liveness + TTL (I_Lim, stated and tested via the TTL bound).
  A portable cross-platform creation-time binding is not claimed (U_Lim/I_Lim, not needed here).

## Hygiene / rules kept
- Stdlib Python only, python -I compatible (ctypes is stdlib; no network-capable import added).
- No kit text, no personal handles, no local user path literals in the committed tree (scan: 0).
- No em/en dashes in the committed tree (scan: 0). No remote. Dry-run default total.
- Private material (deny lists, real fixtures, base capture, decisions, base-content-findings)
  stays in W\coord-private, outside every repo, never committed. The new hygiene test READS the
  excluded patterns from private at runtime; it does not embed them.
- C: free space stayed above the 20 GB floor (20.77 GB at handback; a transient 19.9 GB dip from
  other sessions' churn was observed and recovered after the scratch clones were removed; nothing
  was pruned by this agent). Scratch mutant clones removed.

## Method note (sources used)
Read PROJECT.md, CLAUDE.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md (top) and the WORKBOARD tail
(grepped COORD lines for lineage) before planning. Notes graph (graphify-notes) queried for the
coordination topic: the snapshot predates the COORD notes (as the reviewer found), so the
WORKBOARD COORD lines + the review/build/design notes were the authoritative lineage. Code read
directly in W\coord-tool (the graph is a snapshot of the game tree, not this tool). Kit: not
applicable to this offline tool (no title-visible behaviour); the committed tree was scanned for
kit markers (0). Exa: not used (offline, no network permitted by the brief). Every claim above
names what was run or read.