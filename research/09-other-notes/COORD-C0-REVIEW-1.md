# COORD-C0-REVIEW-1: independent review of the C0 offline engine + control suite

Date: 2026-12-02. Reviewer: independent review sub-agent (NOT the builder). CONDUCTOR step 6.
OFFLINE only: no network, no GitHub read/write, no issue/PR touched, no game, no cargo, no
subagent, no background loop. Local git reads, local file reads, and scratch experiments only.
The original `W\coord-tool` and `W\coord-private` were NOT modified. Mutant experiments ran on
a separate scratch clone (`W\coord-c0-mutant5`, since removed) and scratch scripts in
`W\coord-c0-review-scratch`.

UNDER REVIEW: `W\coord-tool` commit fe9cf9925dcd994af3f3589b18302f29518b07b0, 59 tracked files,
no remote. Design: COORD-ISSUE-DESIGN-1 REVISION 4 (sections 1-21 + 26 operative). Builder note:
COORD-C0-BUILD-1.md. Refutes A/B/C/D read for the finding lineage.

## VERDICT: PASS WITH FINDINGS

The C0 offline skeleton and its control suite are sound and usable as an offline gate. Every
headline claim I was asked to re-derive reproduced exactly. No public write path is reachable
at C0, no network call is made, and the private material stays outside the repo. The findings
below are gate-completeness, wiring, and test-coverage defects that do NOT block offline C0,
but MUST be fixed before the live stages (C3 flush/push, C5 release-merge) rely on those gates.
None is classified H_Lim; all are I_Lim or U_Lim. Nothing is declared impossible.

## 1. Suite and stub check, re-derived myself (actual output)

`python -I tests/run.py` (run in `W\coord-tool`):

    Ran 220 tests in 5.208s
    OK

0 failures, 0 errors. The REFUSED lines interleaved in stdout are the expected CLI-gate test
output (judge-secret refusal, C0 offline refusal, deny-list-missing refusal, allowlist refusal).

`python -I tests/stubcheck.py`:

    gate / named test                                              stub     engine
    t_pr_base_tree_not_over_refused                                FAIL     PASS     OK
    t_audit_winner_event_without_server_evidence_flagged           FAIL     PASS     OK
    t_halfstate_standdown_no_winner_repair                         FAIL     PASS     OK
    t_audit_forged_claim_without_journal_ignored                   FAIL     PASS     OK
    t_approval_attestation_push_release_refused                    FAIL     PASS     OK
    t_secret_delivery_startup_sweep                                FAIL     PASS     OK
    RESULT: ALL GATES stub-FAIL / engine-PASS

Both builder counts confirmed (220 OK; 6 gates stub-FAIL / engine-PASS).

### Stub check is NOT circular

I read `tests/stubcheck.py` and `tests/stubs/broken.py`. Each gate calls the REAL engine
function (`walker.walk_tree`, `lease.halfstate_predicate`, `lease.winner_resolve`,
`approval.check_attestation`, `secrets.startup_sweep`) against a stub that embodies the named
defect, using one shared check predicate. The stubs genuinely differ from the engine in the way
the finding describes:

- `walk_rev3`: revision-3 text allowlist (no .lock/.ps1/.hlsl/.svg, no LICENSE/pre-commit/
  .victory-root basenames), `*.bin` refused with NO grandfather, and OSError SILENTLY SKIPPED
  (`continue`). This is exactly D P1-1. It refuses the real base at the shipped .bin, so the
  check (count == 331) fails by Refusal, not by an import error or fixture miss.
- `halfstate_old`: `(not has_standdown) and (not has_winner)`, the overbroad pre-D predicate.
- `winner_unfiltered`: earliest live claim wins, no nonce filter (D P1-3).
- `attestation_rev3`: a judge-set `override_flag` alone approves ANY action (D P1-4 tautology).
- `sweep_none`: never removes stale delivery files (D P1-5).

The check predicates catch `Refusal` specifically; a stub that could not load would raise
ImportError and crash the runner (it would not print a clean FAIL row). The table printed clean
FAIL/PASS for all six, and all six named tests are implemented in the suite (verified by grep:
test_walker, test_lease x3, test_approval, test_secrets). So each stub fails for the RIGHT
reason. Minor robustness note: stubcheck re-implements each check inline rather than invoking
the unittest method; the properties currently align with the suite tests, but a future divergence
between the inline check and the suite test would not be caught. Not a defect today.

## 2. The four mutants, and my own fifth mutants

The four suite mutants (`tests/test_mutants.py`) are detected, and the must-pass assertions check
STAGED BYTES, not return codes:

- always-refuse: a must-pass allowed fixture is refused by the mutant; the real engine passes it.
- always-allow: a must-fail kit-marker fixture is NOT refused by the mutant; the real engine refuses.
- over-neutralize: parameterized over all 14 allowed classes; each class's fixture must pass
  BYTE-IDENTICAL (`out.encode == text.encode`) under the real engine and be refused under the mutant.
- allow-without-record: asserts `r["bytes"] == b""`, `r["journal"] is None`, journal `by_kind` empty,
  outbox glob empty under the mutant; the real engine records non-empty bytes + 1 journal event.

I added TWO fifth mutants on the scratch clone and ran the full suite against each:

- M5a, a scrub gate that refuses only the FIRST string field (`scrub_fields` skips later strings):
  suite result `Ran 220 tests ... OK`. NOT DETECTED.
- M5b, a walker that skips the deny TEXT scan for one extension (`.md`):
  suite result `Ran 220 tests ... OK`. NOT DETECTED.

Both are findings (F3, F4 below). The engine code is correct today (it scrubs every field and
scans every decodable file), but the suite cannot distinguish these regressions, so the central
"every field / every file" guarantee is not proven by a must-fail that can fail for it.

## 3. The walker against the REAL base (independently verified)

Pin verified offline against the local clone's refs and objects:

- `coord-private/config.json` base_sha = 7727368c6529157f83f77b33c8469fe1ff93ffe5.
- In `W\mangrove`: `refs/remotes/origin/main` = 7727368c6... (the REMOTE main),
  `refs/heads/main` = 67705ff7f... (the STALE local main).
- `git ls-tree -r --full-tree 7727368c6...` = 331 files; local `main` = 324 files.
- Committed `tests/fixtures/base-inventory-7727368c6.tsv` = 331 rows.
- `test_base_inventory_manifest_current` regenerates the inventory from the PINNED sha (not the
  stale main ref) and compares to the committed TSV; it passed. So the fixture is pinned to the
  remote main, not the stale local clone.

My own walker probes (real base capture + committed manifest + real deny lists):

- real base must-pass: `walk_tree` count = 331 (accepted 331).
- base really contains LICENSE, .githooks/pre-commit, Cargo.lock, .victory-root, 5 .ps1, 1 .hlsl,
  2 .svg; all accepted by the must-pass.
- MODIFIED grandfathered .bin (one byte flipped): REFUSED ("sha differs from inventory").
- ADDED known-x.bin: REFUSED ("known-*.bin dump").
- ADDED thing.dat (unknown extension): REFUSED.
- MISSING tracked file (OSError half): REFUSED ("unreadable: FileNotFoundError ... refuse, never skip").

Grandfather inventory: `crates/victory-formats/src/bcpack-tables.bin`, size 77982,
sha256 1f1d4760419202bb5672f0c428ce51e456b5d08fbaec8f371d043fd94e01c36b. I recomputed the sha256
of the base-capture file: size 77982, sha256 matches EXACTLY. Grandfathered by path+sha256+size.

Artifact / unknown-extension / binary-decode refusal is scoped to ADDED files (read in
`walk_tree`: the `state == "ADDED"` branch). MODIFIED non-grandfather files fall through to
read+decode+deny scan (a binary that stays binary is refused at decode). UNCHANGED grandfathered
binary is accepted by inventory sha without decode. ANY read error (OSError AND UnicodeDecodeError)
refuses. Gitlink (160000) refused. Symlink (120000) scanned as target text, refused if local-absolute
or outside tree. All confirmed by reading + the suite + my probes.

Observation (I_Lim, not a C0 defect): symlink scanning fidelity depends on the TreeSpec source.
`from_dir` follows symlinks and reads target content as a regular 100644 file, so it never produces
mode 120000; the symlink-target-text path only triggers for `from_git`/`from_manifest` entries. The
real base has no symlinks/gitlinks, so this is unexercised at C0. Worth care when C3 builds patch
trees from a working directory that may contain symlinks.

## 4. The scrub engine

Three classes only (kit, personal, paths). Detect-and-REFUSE, never a rewriter: `scrub_check`
returns the text UNCHANGED or raises; `test_scrub_no_rewrite_approved_equals_posted` and the
per-class allowed fixtures assert byte-identical pass. Allowed content (game titles + variants +
exe name, console company name, console phrases, codename, character name, switch names, contract
ids, function/file names, repo-relative paths, real numbers, note prefixes) passes byte-identical
(parameterized over all 14 classes). The frozen old-pattern fixture proves the formerly-denied
now-allowed patterns are no longer denied, while kit/handle/email/path classes still refuse their
real fixtures.

Deny lists live in `coord-private/deny/{kit,personal,paths}.txt` (5 / 7 / 3 entries, all non-empty,
L and R kinds), NOT in the committed tree (git ls-files has no deny/ files). Missing/corrupt/empty
lists REFUSE TO RUN (fail closed), verified by test + CLI probe. Committed violating fixtures are
synthetic only: `test_synthetic_fixtures_only_in_repo` asserts each synthetic fixture hits the
synthetic deny set but NOT the real one, and the real fixtures dir is outside the repo. Confirmed.

BASE-CLEAN scoping (builder finding 1, verified): the generator excluded two contributor handles
and the generic local-user-path regex from the deny lists because the public base already ships
them (recorded in `coord-private/base-content-findings.json`). This keeps the real-base must-pass
green and avoids over-neutralization. Consequence: the path gate is narrower than the old generic
regex (a NEW arbitrary local-user subpath other than the work-root / title-folder literals is not
caught), and the two excluded handles are not caught by the walker. This is an honest I_Lim trade,
and whether those base credits / test path are intended public is a U_Lim judge/user decision.
It also produces F6 below (a committed test fixture carries one excluded handle).

## 5. Keyword and range scan

Read `coord/keywords.py` and `tests/test_keywords.py`, and probed `keyword_hit` directly.

Correct and tested: short form (closes/fixed/resolves #N), cross-repo owner/repo#N, full
github.com URL form, case-insensitive; commit-message scan = three deny classes AND keyword;
release-merge `range_scan` scans EVERY commit message in the range plus the composed merge message;
a revert quoting a keyword still hits; `check_sha_pin` refuses on a moved branch (TOCTOU). The
range-scan core (non-head caught, already-landed excluded, merge message scannable pre-create) is
sound. The suite covers all of these.

FINDING F1 (important): the keyword regex misses two common forms. My probe:

    'Closes: #12'                                  -> None   (NOT caught)
    'fixed: #12'                                   -> None   (NOT caught)
    'closes https://www.github.com/o/r/issues/12'  -> None   (NOT caught)

The regex requires whitespace then `#`/URL with no optional colon, and the URL form matches only
`github.com`, not `www.github.com`. The colon form ("Fixes: #123") is a common closing-keyword
idiom. A commit message using it would pass the gate, survive into coord/integration, and could
auto-close the issue on a later release merge to default, defeating judge-only close. The design
enumerates short + full-URL forms but omits the colon form, so the build faithfully implements an
incomplete design regex. Whether GitHub auto-closes on the colon form / www URL is U_Lim until the
C5 live probe, but the conservative gate should refuse it regardless (over-refusal of a commit
message is acceptable; the fix is a private amend). No suite test exercises the colon or www form.
Smallest fix: allow an optional colon and surrounding whitespace after the keyword in all three
forms, and allow optional `www.` in the URL form; add must-fail tests for each.

Note: the actual rev-list default..integration computation and the composed merge message are C3+
wiring (not built at C0); `engine.scan_release_merge` takes the message list + merge message as
inputs and the C0 tests simulate the range with lists. The scan LOGIC is built and tested; the
range COMPUTATION is UNKNOWN until C3.

## 6. Journal, lease, close, seals

Read journal.py, lease.py, closeop.py, outbox.py, audit.py and probed them.

- Journal: local uuid4 PRE-post (`stage`: status staged, server_ts None, nonce = uuid for a claim,
  request_sha256 seal); `reconcile` appends a posted record with server created_at + comment id.
  `test_journal_before_post` asserts server_ts ABSENT pre-post and filled post-post, no transport
  call before flush. Confirmed.
- Winner: `winner_resolve` = earliest server created_at AMONG NONCE-MATCHED claims only; a live
  claim with no journal event (T3-forged) is ignored. `nonce_matched_claims` matches posted OR
  staged nonces (staged inclusion is needed for crash-after-post-before-reconcile repair). Probed
  via stubcheck gate (forged earliest claim does NOT win). Confirmed.
- Half-state: WIDENED predicate = two+ live nonce-matched claims AND no winner event THAT MATCHES
  THE SERVER (`winner_matches_server`: winner agent == earliest matched claim AND a stand-down for
  every other matched claimant). Stand-down conjunct dropped. Both stubcheck gates (forged winner,
  stand-down-no-winner) fail the old predicate and pass the engine. Confirmed.
- Close marker: HMAC-SHA256 over a canonical string bound to issue + state + class + reason-sha +
  evidence-sha + EVENT UUID + judge id. `verify_marker_replay` refuses a used event, a journal-less
  event, and an issue/state mismatch. My probe: fresh marker OK, replayed used event REFUSED,
  wrong-issue marker REFUSED. Evidence resolves PRIVATELY; the public rendering carries kind +
  level + public-safe id (basename only for note evidence, never a directory/local path). Confirmed.
- Outbox seal: sha256 of the canonical request bytes, verified at flush. My probe: appending one
  byte to a staged request -> `verify_seals` REFUSED. `test_outbox_tamper_refused` tampers the agent
  field -> flush refuses. Confirmed tamper-EVIDENCE.

Honesty labels in code comments (required): `outbox.py` docstring states seals are
"tamper-EVIDENCE against casual tamper / cross-agent accident, NOT tamper-RESISTANCE against a
determined same-user attacker (request + seal + journal editable together). I_Lim, not a security
boundary." `closeop.py` states authority is I_Lim and a stolen-key forgery passes signature
verification (backstop = journal-less write audit). `audit.py` states a determined same-user
attacker who forges comment AND journal AND server evidence defeats detection (I_Lim residual).
`approval.py` states the approval manifest is agent-writable/forgeable (I_Lim). All present. The
seals are honestly tamper-EVIDENCE, not tamper-RESISTANCE. Confirmed.

## 7. Approval path, and no public write at C0

Read approval.py and probed `check_attestation` with the REAL decisions registry.

- Citation: verbatim quote + quote_sha256 must match the registry decision; a judge-set flag alone
  is refused. I verified all three registry decisions bind to the handoff: quote present in
  MAX-MORNING.md = True, sha256(quote) == recorded quote_sha256 = True, location + source_sha256
  present, for D-0442, D-082x, D-1030.
- Scope: EXCLUDED_ACTIONS (settings, root-moves, deletes-of-possible-only-copies) refused;
  PUSH_RELEASE_ACTIONS (push, release, pr-publish-push, release-merge, merge) require
  `grants_push`. Probe: D-0442 (generic override, grants_push False) + release-merge -> REFUSED;
  D-1030 (explicit push grant, grants_push True) + release-merge -> APPROVED at the FUNCTION level.
  issue-post requires c2_confirmed AND covers_issue_post; C2 confirmation file absent -> REFUSED
  (fail-closed). Asleep-window binding: start/end/timestamp required and timestamp within window.
- Push/release attestation DISABLED at C0: the CLI constructs `Engine(..., transport=OfflineTransport())`
  for every subcommand, and `stage_gate` refuses `--post` at C0 for every PUBLIC_WRITE command
  (publish, close, flush, pr-publish, merge, release-merge, board-sync). I probed OfflineTransport:
  get_issue, get_comments, post_comment, create_issue, push, set_issue_state, add_label,
  edit_comment, delete_comment, timeline ALL refuse. So NO code path can post at C0. The
  attestation function models the explicit-push-grant path for C3+, but no C0 CLI path reaches a
  live push. The builder's "push/release attestation DISABLED in C0" is accurate at the
  CLI/transport level. Nuance worth stating: `check_attestation` CAN approve release-merge under
  the explicit push-grant declaration (by design); it is the offline transport + stage gate, not
  the attestation function, that disables push at C0.
- Dry-run default for EVERY subcommand: claim/renew/release/link-pr stage locally and print bytes
  (zero transport calls; `test_linkpr_requires_post` asserts server.calls == []). publish/status/
  audit print C0-offline placeholders. board-sync prints by default; `--board-write` requires
  `--post` (and is C4-offline). close/flush/pr-publish/merge/release-merge print dry-run without
  `--post`, refuse with it. `test_agent_no_write_path` enumerates the surface by argparse
  introspection and asserts every `--post` command carries the judge-secret gate and matches
  PUBLIC_WRITE. Confirmed.

Observation (scope, not a defect): CLI publish/status/audit are C0 placeholders; the engine
functions (validate_source, run_audit, etc.) are tested directly by the suite, not through the CLI.
Acceptable for an offline skeleton; the CLI wiring of those verbs is C1/C3 work.

## 8. Secret delivery

Read secrets.py and cli.py. FILE is the expected CLI path (`require_judge_post` ->
`secrets.read_and_delete(--judge-secret-file)`). `read_and_delete` has try/finally (read once,
delete immediately). `graceful_read` adds atexit + try/finally and is BOUNDED to graceful paths
(exception, timeout, partial flush); `test_secret_delivery_cleanup` enumerates exactly those and
explicitly EXCLUDES hard kill. `HARD_KILL_WINDOW` is labelled I_Lim in code. `startup_sweep`
removes delivery files older than the threshold (300 s); `test_secret_delivery_startup_sweep`
asserts a stale (7200 s) file is swept and a FRESH (0 s) file is NOT swept (cannot delete a live
secret within the threshold). All confirmed at the FUNCTION level.

FINDING F2 (important): the startup sweep is NOT WIRED into the CLI. `startup_sweep` and
`sweep_stale_lock` are referenced only by the engine facade (`Engine.sweep`), stubcheck, and the
tests. Neither `cli.main` nor `Engine.__init__` calls them. I grepped the whole repo to confirm.
The design (sections 8, 6.4, D P1-5, P2-7) specifies the sweep runs AT STARTUP ("the file persists
until the next startup sweep"; "a stale lock is swept at startup"). The build delivers and tests
the function but never invokes it on the startup path, so the hard-kill recovery backstop is inert
in the shipped CLI: a hard-killed judge-secret delivery file or a stale flush lock persists until
someone calls the sweep manually. `test_flush_lock_released_after_crash_restart` calls
`sweep_stale_lock` directly, which is why the suite stays green despite the missing wiring.
Smallest fix: call `secrets.startup_sweep(cfg.secrets_dir)` and `outbox.sweep_stale_lock(cfg.flush_lock)`
in `cli.main` before dispatch (or in `Engine.__init__`), and add a test that runs `cli.main` with a
stale delivery file present and asserts it is swept (proving the wiring, not just the function).

Minor observations: the CLI uses `read_and_delete` (try/finally) rather than `graceful_read`
(atexit); the atexit path is tested but not on the CLI read path. The 300 s sweep threshold assumes
a delivery is consumed within 5 minutes; a secret still in use after that could be swept by a
concurrent startup (moot until the sweep is wired). `scrub_fields` scans only top-level string
values; nested dict/list fields are not scanned at staging, but the public choke point re-scrubs
the rendered body at flush, so no public leak at C0 (I_Lim, care for future kinds).

## 9. Scope and hygiene

- 59 tracked files, single commit fe9cf99, clean working tree, NO remote (`git remote -v` empty).
- Stdlib only: top-level imports are argparse, atexit, datetime, fnmatch, hashlib, hmac, itertools,
  json, os, pathlib, re, shutil, subprocess, sys, tempfile, time, unittest, urllib (urllib.parse),
  uuid, plus coord/tests. NO network-capable import (urllib.request, http.client, socket, requests,
  httpx, urllib3, aiohttp): grep for actual import statements returned NONE. (A naive word-search
  for "requests" hits the `outbox.requests()` method name, not a library; not a network import.)
  subprocess is used only for local git reads (ls-files, ls-tree).
- python -I compatible: coord.py and tests/run.py insert the repo root onto sys.path themselves.
- Em dashes: 0 (U+2014); en dashes: 0 (U+2013), scanned across all 59 tracked files.
- Kit text: 0 hits for the kit version marker and the kit word (case-insensitive) in the committed tree.
- Generic local-user-path pattern: 0 hits in the committed tree. The kept path literals (work-root,
  title-folder) are absent (the committed-tree walker scan passed 59/59).
- Committed fixtures synthetic only; real fixtures + deny lists + base capture + decisions outside
  the repo. Nothing unrelated in the tree (all files are the tool, its tests, or its fixtures).

FINDING F6 (P2 hygiene / overclaim): the committed tree DOES contain one real contributor handle,
in `tests/test_allowlist.py:54`, used as a foreign-repo-token refusal fixture (a donor repo name).
The BASE-CLEAN deny scope excludes that handle, so the committed-tree walker scan does not catch it.
The builder's confirmation "no personal handles in the committed tree" is therefore not strictly
true. Risk is low (coord-tool is a no-remote local repo, and the handle is already public on the
base), but it contradicts the stated hygiene guarantee and the user's "personal handles stay out of
public" policy if the tool is ever published. Smallest fix: use a SYNTHETIC foreign repo token in
that test instead of the real donor repo, so the committed tree carries no real personal handle.

## Findings (ranked, with severity, class, and smallest fix)

- F1 IMPORTANT (I_Lim implementation; U_Lim exact platform semantics until C5): closing-keyword
  gate misses the colon form ("Closes: #12", "fixed: #12") and the www.github.com URL form. An
  auto-close bypass for commit messages / the release-merge range. Fix: optional colon + whitespace
  after the keyword in all three regex forms, optional www. in the URL form; add must-fail tests.
- F2 IMPORTANT (I_Lim): startup sweep (secrets + flush lock) implemented and tested but NOT invoked
  by cli.main / Engine.__init__; hard-kill recovery inert in the shipped CLI, contrary to the design.
  Fix: call both sweeps at startup; add a CLI-level wiring test.
- F3 P2 coverage (I_Lim): fifth mutant M5a (scrub refuses only the first string field) NOT detected
  by the suite (220 OK). The "every public field" guarantee lacks a distinguishing must-fail. Fix:
  add a multi-field must-fail with a clean first string and a deny leak in a later string, through
  scrub_fields and public_write/stage.
- F4 P2 coverage (I_Lim): fifth mutant M5b (walker skips the deny scan for .md) NOT detected (220 OK).
  The "every decodable file" guarantee is not proven per extension. Fix: parameterize a deny-leak
  walk must-fail over EVERY text-allowlist extension and basename, so skipping any one is caught.
- F5 P2 (I_Lim): reference_scan over-refuses the tool's OWN branch namespace: "coord/integration"
  and "coord/12" are refused as foreign repo tokens (the _REPO_DIRS heuristic lacks "coord"). This
  would block the tool's own PR bodies/titles at C3+. Latent at C0 (PR rendering not built; untested).
  Fix: recognize the coord/ branch prefix as own namespace (add to _REPO_DIRS or a branch-prefix check).
- F6 P2 hygiene/overclaim (I_Lim): a real contributor handle in tests/test_allowlist.py:54 (donor
  repo refusal fixture), not caught by the BASE-CLEAN-scoped deny list. Fix: synthetic foreign repo
  token in that test.
- F7 NIT (I_Lim): pid_alive on Windows can return True for a dead holder's pid via PID reuse (I
  observed True for an exited child's pid after handle release; an externally-killed pid returned
  False). This can defeat EARLY stale-lock sweep; the TTL (3600 s) backstop bounds it. NON-destructive
  confirmed: os.kill(pid, 0) on Python 3.15.2 win32 does NOT terminate the live process (I probed a
  sacrificial subprocess; it stayed alive). Fix (optional): use a query-only liveness check
  (OpenProcess + GetExitCodeProcess via ctypes) instead of os.kill, to avoid PID-reuse false-positives.

Intended-by-design observation (NOT a defect, user policy question): reference_scan refuses EVERY
non-github URL host (e.g. a public paper/write-up citation). The design explicitly allows only
Marsietiss/Mangrove URLs and local #N, so this is intended; but it over-refuses ordinary public
citations that carry no personal/kit/path data. The judge/user may wish to widen the URL allowlist
for neutral citation hosts. U_Lim policy decision, not a build bug.

## What the builder overclaimed

- "No personal handles in the committed tree": one real contributor handle is present (F6).
- "startup sweep" presented as a delivered operational mechanism: the function is delivered and
  tested, but it is never invoked at CLI startup, so the hard-kill recovery does not actually happen
  in the shipped tool (F2).
- Everything else I was asked to re-derive is ACCURATE: 220 tests OK; stubcheck ALL GATES
  stub-FAIL/engine-PASS; committed tree passes t_committed_tree_no_deny_literals with the same walker
  (59/59); base pinned to remote main 7727368c6 (331 files), not the stale local main; grandfather
  path+sha256+size exact; modified grandfathered asset refused; special base types accepted;
  artifact/unknown-extension/binary refusal scoped to ADDED; ANY read error refuses; three-class
  detect-and-refuse scrub, no rewrite, allowed content byte-identical; deny lists outside the repo;
  synthetic committed fixtures; keyword range scan + revert + sha pin; journal uuid pre-post +
  reconcile; nonce-filtered winner; widened half-state; close marker binding + replay refusal;
  outbox seal tamper-evidence with honest I_Lim comments; approval citation+scope+window binding;
  push/release disabled at C0; no code path can post; dry-run default for every subcommand; secret
  FILE path + bounded graceful cleanup + I_Lim hard-kill window; 59 files, stdlib only, python -I,
  no em dashes, no kit text, no generic local-user paths, no remote.

## What remains UNKNOWN (not checked / not buildable offline)

- Exact GitHub auto-close semantics: colon form, www URL, and a keyword commit arriving on default
  via a later release merge. U_Lim until the C5 live probe. F1's risk is conditional on this, but the
  conservative gate fix is warranted regardless.
- Live stages C1-C5: live GET transport, label bootstrap, outbox flush to GitHub, close posting,
  graveyard commit, pr-publish push, release-merge push, and the rev-list range COMPUTATION. Not
  built/exercised at C0 (offline). The scan/gate LOGIC is built and tested; the live wiring is UNKNOWN.
- secretRef CLI usability and harness one-use deletion semantics. U_Lim until the C3 probe.
- T3 link/watch timeline observability and the agent-invokable T3 public-write path. U_Lim until
  C1/C3; watch/unwatch have NO audit backstop (convention only), as the design states.
- Whether the public base credits and the json.rs test path are intended public. U_Lim judge/user
  decision (builder finding 1); until decided, the path gate stays narrower than the old generic regex.
- Decision registry verified_by_judge = False for all three decisions; the judge must verify before
  C2. Asleep-window end precision for D-0442/D-1030 is best-known from the handoffs; D-082x end is
  None (fail-closed). U_Lim.
- I did NOT fetch the remote (offline). The pin was verified against the local clone's origin/main
  ref and the commit object, which equal the stated remote sha 7727368c6 (331 files). I could not
  independently confirm github.com's current remote HEAD without network; the local origin/main ref
  is the offline evidence.

## Method note (sources used)

Notes graph (graphify-notes) queried for the coordination topic; the graph snapshot predates the
COORD notes, so the WORKBOARD COORD lines and MAX-MORNING handoff were the authoritative lineage
(grepped, read). Code read directly in `W\coord-tool` (the graph is a snapshot of the game tree, not
this new tool). Kit: not applicable to this offline tool review (no title-visible behaviour); the
committed tree was scanned for kit markers (0). Exa: not used (offline review, no network permitted
by the brief). Every claim above names what I ran or read.