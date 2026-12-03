# COORD-ISSUE-REFUTE-D-1: third independent check of COORD-ISSUE-DESIGN-1 (REVISION 3)

Scope: NARROW. Two full refutes already ran (A, B) and a second independent refute (C) returned
BUILD WITH CHANGES with 12 P1; revision 3 answered all 12 and withdrew six claims. I did NOT
re-refute the whole design. I attacked ONLY the mechanisms revision 3 newly introduced or changed,
which no refuter has seen: the exhaustive walker, the release-merge range scan, the winner-event
predicate, the seals, the override attestation, secretRef delivery/cleanup, the T3 write-path audit,
and the four suite mutants. Plus closure honesty on the six WITHDRAWN claims (24.4).

Lens: third independent refuter. Not the author, not A/B/C. Documents only: no code, no cargo, no
game, no network write, no issue or PR touched, no subagent, no background loop. Date: 2026-12-02.

Read: COORD-ISSUE-DESIGN-1.md (REVISION 3, all 1083 lines), COORD-ISSUE-REFUTE-C-1.md (all 398 lines),
CLAUDE.md, PROJECT.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md, WORKBOARD.md tail (the 23:0x / 23:5x /
23:6x COORD lines), tools/scrub_code.py:1-69, tools/scrub_findings.py:1-45.

Verified myself (read-only, local, no network):
- CODE: `git ls-tree -r refs/remotes/mangrove/main` in ext/VIctory (public base 7727368c6, 331 tracked
  files). The base tracks file types the walker's declared text allowlist does NOT list, and one
  legitimate shipped .bin. Enumerated below (P1-1). `bcpack-tables.bin` is a 77982-byte source blob
  (1e548501), not a known-*.bin; NO known-*.bin is tracked on the public base. `.victory-root` is a
  text marker file.
- CODE: MAX-MORNING.md line 31 (USER 04:42) is the override DEFINITION and explicitly excludes
  "Mangrove push, release"; line 8 (08:2x handoff header) re-affirms "asleep override ON, gates stay";
  line 51 (12-01 10:3x) shows push authorization is per-night and explicit ("push when you neeed to").
- CODE: the harness request_secret tool surface returns secretRef for a T3 TOOL, delivery:"file" for a
  COMMAND, or value pasted in thread. A Python CLI cannot dereference a secretRef (P1-5).
- CODE: scrub_code.py:47-57 walks only crates/docs/apps with .rs/.md/.toml and silently skips
  UnicodeDecodeError AND OSError; scrub_findings.py:15-26 PATTERNS denies title spellings/codename.
- Notes graph (graphify-notes) queried for the COORD topic: stale for this design (no COORD note beyond
  the design/refutes), same as refute C found. WORKBOARD/MAX-*.md grepped for COORD: the 23:6x revision-3
  handback line and the 23:5x second-refute line; no newer override re-scope.

Policy applied: the CURRENT relaxed scrub policy (only kit text/kit paths, personal handles/emails,
local user/machine paths stay out of our own public content; titles/company/switch/ids/numbers allowed;
over-neutralizing is a defect). Upstream port-plan prohibition unchanged. Donor ideas-only is a content
curation rule (U_Lim), not a scrub pattern. User decisions that must hold: hosting = public
Marsietiss/Mangrove issues; authority = agents claim, only the judge (MAX) closes.

## VERDICT: BUILD WITH CHANGES (C0 offline only)

Class I_Lim / U_Lim throughout. No H_Lim asserted anywhere. The coordination model is sound and
revision 3's answers to refute C are substantive: the exhaustive walker, the range scan, the
winner-event predicate, the seals, the override path and the four mutants are all implementable and
mostly honest. I could not break the model, the seals' honest label, the four-mutant scheme, or the
range scan's core. The six withdrawals ARE propagated (checked, below).

But five NEW-mechanism gaps must be answered IN THE TEXT with a named failing test before C0 code
(CONDUCTOR step 4). The most material: the exhaustive walker OVER-REFUSES the actual public base on
every pr-publish/release-merge/graveyard commit, and its must-pass test is synthetic so it cannot fail
for that (P1-1, verified against the real tree); the winner-event and T3-comment audits have a
server->journal blind spot that lets a forged claim/winner evade detection (P1-2, P1-3); the override
attestation is applied to Mangrove push/release that the user's recorded decision EXCLUDES (P1-4); and
the preferred secretRef path is unavailable to a Python CLI while cleanup overclaims hard-kill (P1-5).
None is unbuildable; each has a small fix. DO NOT BUILD is not warranted. BUILD THE COUNT ONLY is not
the right shape (C0 is the whole offline engine, buildable after these text fixes).

Summary: 0 P0, 5 P1, 7 P2.

## P1 findings (new mechanisms only; concrete sequence, smallest fix, class)

### P1-1. The exhaustive walker refuses the ACTUAL public base; its must-pass test is vacuous. (Attack 1)
Sections 7 (walker steps 1-5), 9 (pr-publish), 4 (release-merge/graveyard), 18 (contract row), 12
(control 4 must-pass), 21.18. Verified CODE against mangrove/main 7727368c6 (331 tracked files).

Sequence: at C5 the judge runs `pr-publish <n> --patch <p>`. The tool applies the patch to the clean
public base and runs the walker on the PROPOSED TREE = every tracked file (step 1, git ls-files), which
includes the base's own 331 files, not just the patch. Then:
- Step 2 (artifact denylist `*.bin`) REFUSES `crates/victory-formats/src/bcpack-tables.bin`, a legitimate
  77982-byte shipped source table (include-bytes asset), NOT a known-*.bin memory dump. No known-*.bin is
  tracked on the base at all.
- Step 3 (unknown extension) REFUSES: `LICENSE` and `.githooks/pre-commit` (extensionless), `Cargo.lock`
  and `tests/fixtures/hle-probe/Cargo.lock` (.lock), five `.ps1` scripts (play-coolfox/Get-DLSS.ps1,
  Report-Log.ps1, scripts/coolfox-play/Flip-run.ps1, scripts/play.ps1, tools/victory-mcp/stop-watch.ps1),
  `crates/victory-shader/src/emit/testdata/wave64-mask-scc.hlsl` (.hlsl), `docs/art/banner.svg` and
  `docs/art/icon.svg` (.svg), and `.victory-root` (a text marker). NONE of .lock/.ps1/.hlsl/.svg/
  .victory-root/extensionless is in the declared allowlist (.rs .md .toml .json .cmd .txt .py .yml .yaml
  .html .css .js .ts .lean .csv .tsv .gitignore .gitattributes).
- Even the allowlisted `.gitignore`/`.gitattributes` are refused by a naive suffix matcher: pathlib's
  `.suffix` of a dotfile is empty, so they match no allowlist entry unless basename matching is specified.
Result: pr-publish refuses EVERY patch; no coord branch can ever be published. release-merge and the
graveyard commit scan the RESULT tree (same base files) and refuse likewise. The gate is unusable against
the very repo it is designed for. Meanwhile the C0 must-pass `t_pr_clean_tree_all_files_passes` uses "a
tree with allowed content across many dirs and text extensions" (a SYNTHETIC fixture of allowlisted types);
it passes green while the real base is refused. The test cannot fail for the over-refusal claim
(CONDUCTOR: would the test pass if the claim were false; only checked in one scenario). The contract row
18 "Never ship known-*.bin / binary artifacts = KEPT (tool gate)" conflates the HARD rule (known-*.bin
dumps) with ALL binary artifacts, and the base legitimately ships a .bin.

Second sequence (the silent-skip closure is incomplete): step 4 names only "file fails UTF-8 decode =>
REFUSE as binary". The named old defect (ground-truth line 60, scrub_code.py:56-57) skips
UnicodeDecodeError AND OSError. A tracked file that is unreadable (deleted in the worktree, permission
denied, dangling symlink) raises OSError, not UnicodeDecodeError; the spec does not say refuse, so an
implementer catches OSError and continues = the exact silent skip P1-2 claims to remove. "No silent skip
of any kind" is asserted but only decode is specified.

Smallest fix:
(a) Scope artifact-denylist / unknown-extension / binary-decode REFUSAL to files ADDED or MODIFIED by the
    patch (and by the merge), not pre-existing base assets. The three-class deny TEXT scan still covers the
    whole tree (every decodable file), so a base .json/.cmd carrying a local path is still caught (the
    P1-2 goal is preserved).
(b) Extend the declared text allowlist to the base's real types: .lock .ps1 .hlsl .svg .victory-root, and
    BASENAME matching for extensionless LICENSE, .githooks/pre-commit, .gitignore, .gitattributes.
(c) Grandfather shipped base binary assets (bcpack-tables.bin) by a base-asset path allowlist; the HARD
    rule is known-*.bin / NEW binary artifacts, not every .bin the base already ships.
(d) `t_pr_clean_tree_all_files_passes` must run against a fixture enumerating the ACTUAL public base file
    types (capture the ls-tree list at C0/C1 as a private fixture) and assert the walker accepts every one;
    add `t_pr_base_tree_not_over_refused` (must-pass) and keep `t_pr_known_bin_refused` for an ADDED
    known-foo.bin.
(e) Step 4 = "ANY read failure (UnicodeDecodeError, OSError, missing/unreadable tracked file) => REFUSE,
    never skip"; add `t_pr_unreadable_tracked_file_refused`.
(f) Reword contract row 18 to "never ship known-*.bin / NEW binary artifacts".
Class I_Lim. (The over-refusal is a design choice, not a hardware limit; the fix is small.)

### P1-2. The winner-event audit blind spot: a forged winner and a post-stand-down crash both evade the half-state predicate. (Attack 3)
Sections 6.2, 6.9, 11 (half-state list), 4 (audit), 24.1 P1-7.

Sequence (a), forged winner: agents A and B claim issue N; flush posts both claim comments then crashes
before the stand-down posts and the winner event. B appends a FORGED journal winner event naming B
(coord-private is agent-WRITABLE, the stated I_Lim residual). B's proceed predicate reads the journal =>
true => B proceeds. Audit's half-state (6.9, 11) is "two or more live claim comments, NO stand-down, NO
winner event"; a winner event EXISTS (forged) => predicate false => NOT flagged. No named audit check
reconciles the winner event against the server's earliest-created_at claim, or requires a stand-down
comment for every loser. The board cross-check sees claimed/claimed (no verdict yet), no mismatch. B works
a task it did not win; the server winner is A. The design claims audit detects the two-claims half-state,
but the forgery evades the named predicate. The journal-less WRITE audit covers closes/labels/PR links, not
a forged winner EVENT.

Sequence (b), crash after stand-down before winner: flush posts claim A, claim B, stand-down B, then
crashes before the winner event. Server: two claims + one stand-down, no winner. All agents wait (safe).
Audit's half-state requires "NO stand-down"; a stand-down EXISTS => predicate false => NOT flagged, NOT
repaired. The state stalls until the judge notices; the "deterministic repair" is never triggered. The
design's "a crash at ANY point before the winner event leaves every claimant WAITING (safe)" holds for
SAFETY, but the audit/repair claim does not cover this crash point (the brief asks it explicitly).

Smallest fix: half-state predicate = "two or more live claim comments AND no winner event THAT MATCHES THE
SERVER" (drop the "no stand-down" requirement; a stand-down without a winner is itself a half-state). Audit
reconciles every journal winner event against the server: the winner agent id must equal the earliest live
claim's agent, and a stand-down comment must exist for every other live claimant; a winner event without
matching server evidence is flagged (`t_audit_winner_event_without_server_evidence_flagged`). Repair is
idempotent (skip stand-downs already posted, dedup by nonce); add `t_halfstate_standdown_no_winner_repair`.
Class I_Lim. (The same-user journal-forgery residual remains stated and unenforced; this closes the
DETECTION gap, not the forgery itself. An attacker who forges the comment AND the journal AND the server
evidence defeats it, which is the already-stated residual.)

### P1-3. The T3 write-path audit has no server->journal check for comments; a forged claim can win. (Attack 7)
Sections 4 (link-pr, audit), 6.2 (winner rule), 8 (T3 path), 16 (deps journal-bound), 21.16, 24.1 P1-9.

Sequence: after the gh read-only reconfiguration, an agent calls T3 `comment_on_issue` (harness connection,
NOT covered by the reconfig, stated P1-9) to post a structured `coord-claim v1 agent=B lease-min=60
nonce=<random>` comment on issue N BEFORE the judge's flush posts A's claim. The comment is live on the
server. Flush GETs the comments; the winner rule (6.2) is "the EARLIEST live claim comment by server
created_at wins"; it does NOT filter to comments whose nonce matches a journal claim event. B's forged
comment is earliest => B wins. Audit's claim reconciliation is journal->server ONLY (deleted-claim: a
journal claim with no live comment, P2-3); there is NO server->journal check (a live coord-structured
comment with no journal event). So the forged claim wins and is not flagged. The DEPS comment IS
journal-bound (16), but the CLAIM comment is not. The journal-less write audit covers closes/labels/PR
links, not claim/renew/release/stand-down comments.

Observability (which T3 writes audit can actually see): `create_issue` (issue existence), `comment_on_issue`
(comments list), `set_issue_state` (timeline closed/reopened + issue state) ARE GitHub-observable.
Cross-referenced/connected/disconnected timeline events (from a PR body referencing an issue) are
observable. `watch_pull_request`/`unwatch_pull_request` are SUBSCRIPTION writes, not cross-reference events;
the issue timeline API does not expose them, so the audit's "cross-reference/PR link" cross-check CANNOT
see them (no detection backstop, convention only). `link_pull_request`/`link_issue`/`write_pull_request_guides`
GitHub-visibility is UNKNOWN from the tool surface (U_Lim, as UNKNOWN 16 honestly says; verified at C1/C3).
The design implies audit covers "the T3 path"; it does not cover watches, and may not cover links/guides.

Smallest fix:
(a) Winner resolution considers ONLY claim comments whose nonce matches a journal claim event (status
    posted); a live claim comment with no journal event is ignored for the win and flagged.
(b) Audit reconciles BOTH directions for EVERY coord-structured comment (claim/renew/release/stand-down/
    deps): a live comment with no journal event is flagged (`t_audit_comment_without_journal_event_flagged`).
(c) State explicitly which T3 writes have NO audit backstop (watch/unwatch always; link/guides pending the
    C1/C3 observability probe), so the I_Lim label is precise per tool, not blanket. Add
    `t_audit_forged_claim_without_journal_ignored` (must-fail: a T3-style claim with no journal event does
    not win and is flagged).
Class I_Lim procedural. (Same-user journal forgery remains the stated residual; this makes the T3-ONLY
forgery detectable, which today it is not.)

### P1-4. The override attestation is applied to Mangrove push/release the user's recorded decision EXCLUDES; the no-override check is a tautology. (Attack 5)
Sections 13, 4 (release-merge "user OK"), 9 (merge = public push), 24.1 P1-10, "User decisions preserved".

Sequence: the judge runs `release-merge` at C5 while the user is asleep and records a judge attestation
under the "standing asleep-override" as the user OK. But MAX-MORNING.md line 31 (USER 04:42, the override
DEFINITION) says: "while asleep, MAX's decisions override the need for the user's oversight (gates stay:
independent review, contract map, counts, must-fail controls, ...). Not: Mangrove push, release, deletes
of possible only copies, settings, root moves. Signal = the user says going to sleep." release-merge IS a
Mangrove push/release => EXCLUDED. pr-publish's coord/<n> branch push is also a Mangrove push => excluded.
The design cites "MAX-MORNING 08:2x" (the 08:3x handoff header "asleep override ON, gates stay") but omits
the 04:42 exclusion, and section 13 presents the attestation as a general approval path. Per-night
declarations vary (12-01 06:25 "No Mangrove push, no release"; 10:3x "push when you neeed to" explicitly
grants a push): push/release authorization is per-declaration EXPLICIT, not blanket. The check
"attestation WITHOUT the standing override recorded is refused" is a tautology if the judge records the
override flag themselves (same actor, same agent-writable coord-private); it does not bind the override to
a user-authored decision or an asleep window. At 23:0x-23:4x the user was AWAKE (giving instructions); an
attestation then is outside any asleep window. So the attestation can become a universal bypass for exactly
the actions the user excluded, and the design's "so the override cannot become a universal bypass"
overclaims.

Smallest fix:
(a) The attestation must cite the SPECIFIC user sleep declaration (verbatim quote + its location/hash) and
    record the asleep window; the tool checks the citation exists and matches a recorded user decision, not
    a judge-set flag.
(b) State that the asleep override does NOT cover Mangrove git push or release (04:42 exclusion):
    pr-publish's branch push and release-merge ALWAYS require a live user OK or a specific declaration that
    explicitly grants push (e.g. 10:3x), NEVER a generic override attestation.
(c) Issue-content batches (publish/claim/close comments, not git push) may use the attestation only under a
    cited declaration whose scope covers them; the user should confirm at C2 that the override extends to
    this NEW public surface (the 04:42 decision was about internal oversight, and the 08:2x words were
    "work w the other agent"). Until confirmed, label the issue-post scope U_Lim.
(d) Audit flags attestations whose citation is absent, out of scope (push/release), or outside a recorded
    asleep window (`t_approval_attestation_out_of_scope_refused`,
    `t_approval_attestation_outside_asleep_window_flagged`).
Class I_Lim (attestation) / U_Lim (whether the standing override covers coord issue posts until the user
confirms). Is the override in force? Yes (08:2x re-affirms ON), but cited incompletely (08:2x without the
04:42 scope) and applied beyond it.

### P1-5. secretRef is not CLI-readable (file is the real path), and cleanup overclaims hard-kill. (Attack 6)
Sections 1, 8, 21.15, 24.1 P1-8, 19 (C3 probe).

Sequence (usability): the design prefers "in-memory secretRef delivery where the harness supports it for a
Python CLI (U_Lim until the C3 probe)", with file delivery as fallback. But the harness request_secret
surface returns secretRef for consumption by a T3 TOOL (the harness injects the secret into the tool call);
an external Python CLI (coord.py) cannot dereference a secretRef. The modes are secretRef (T3 tools), file
(a command reads it, e.g. "$(cat <file>)"), value (pasted in thread). For coord.py the FILE delivery is the
ACTUAL path, not a fallback; the "preferred" secretRef path is unavailable by construction for a CLI. The
C3 probe will confirm, but the tool surface already indicates it, so the window residual is the MAIN path,
not a fallback, and the honesty should say so now rather than after C3.

Sequence (cleanup): `t_secret_delivery_cleanup` asserts the delivery file is gone "including error paths".
try/finally + atexit cover exceptions, timeouts and partial flush (graceful), but a HARD kill
(SIGKILL/TerminateProcess, power loss) runs NO cleanup; the file persists. The design does not state who
owns deletion (tool vs harness one-use semantics) or the hard-kill residual, so "including error paths"
overclaims.

Smallest fix:
(a) State secretRef is a T3-tool delivery, not CLI-readable; for coord.py file delivery (or agent-mediated
    stdin) is the expected path; keep U_Lim until the C3 probe but do not present secretRef as the likely
    CLI preference.
(b) Cleanup = try/finally + atexit for graceful paths PLUS a startup sweep of stale delivery files (age >
    threshold) for the hard-kill case; state the harness one-use deletion semantics if known.
(c) `t_secret_delivery_cleanup` enumerates the graceful error paths it covers (exception, timeout, partial
    flush) and explicitly EXCLUDES hard kill (or tests the startup sweep); label the hard-kill window
    residual I_Lim.
Class U_Lim (secretRef CLI usability until probe) / I_Lim (window, hard-kill residual). The design is honest
that the window is I_Lim; the gap is the misdirected preference and the unbounded cleanup claim.

## P2 findings (smaller, each with a fix)

- P2-1 (Attack 1). Artifact-denylist categories undefined + text dump. "memory dumps, recordings, save
  data" are categories with NO stated globs; `t_pr_artifact_denylist_refused` has no fixture for them. A
  text-rendered dump (hex/JSON) named dump.txt passes path/extension/decode and carries no deny literal =>
  ships. Fix: state the category globs (*.dmp, *.mp4/*.mkv, save dirs) and a path convention; admit an
  arbitrarily named TEXT dump is not detectable by the three classes (U_Lim content), backstop = the
  judge's independent diff read (CONDUCTOR 6, already required). Class I_Lim (globs) / U_Lim (semantic).
- P2-2 (Attack 2). Release-merge edges. (a) `t_release_merge_keyword_range_scan` fixtures only the short
  form "closes #12"; add a full-URL fixture (section 9 claims URL-form coverage in commit messages).
  (b) `merge <n>` does not scan its OWN resulting merge/squash commit message; a GitHub squash compose
  creates a new message AFTER pr-publish scanned the originals; it is caught only later at release-merge.
  State that merge <n> scans its result message too, or explicitly relies on the release range scan.
  (c) A revert commit quoting a keyword subject ('Revert "Fix ..., fixes #12"') still matches the regex;
  refusing is CORRECT (the message persists in history and can auto-close), but the design should state
  reverting does NOT clear the hit; the fix is a private history rewrite, not a revert. (d) Pin the scanned
  merge sha and push exactly it (refuse if the branch moved between scan and push) to close the TOCTOU.
  Class I_Lim.
- P2-3 (Attack 8). Old-table reference is mutable. `t_old_title_console_patterns_removed` reads
  tools/scrub_code.py LITERAL and scrub_findings.py PATTERNS AT TEST TIME. Those are live tools being
  edited under the relaxed policy (board 23:0x "deny lists shrink"); if the old title/console patterns are
  removed from them, the test's reference shrinks and it passes trivially even if the NEW deny set re-adds
  them. Fix: freeze the formerly-denied-now-allowed patterns as a committed synthetic fixture in coord-tool
  (or pin the old tools' sha256 and refuse if changed). Class I_Lim.
- P2-4 (Attack 4). Approval manifest forgeable, residual list incomplete. 21.3 names coord-private "(deny
  lists, journal, outbox, sources)" as agent-writable but omits drafts/approval manifest/attestation (home
  W\coord-private\drafts\<batch>, section 2). A same-user attacker can edit the draft + recompute the
  manifest hash + forge the attestation; all layers pass. The I_Lim residual covers it in substance; state
  the approval manifest/attestation explicitly in the forgeable list so the byte-binding's limit is honest.
  Class I_Lim.
- P2-5 (Attack 7). Coord-issue namespace audit scope. Section 15 flags a coord-prefixed issue without a
  journal publish event in the RESTS-ON context; a T3 `create_issue` making a coord-prefixed issue never
  referenced as rests-on may not be flagged. Fix: audit reconciles EVERY coord-prefixed issue against a
  journal publish event, not only rests-on targets. Class I_Lim.
- P2-6 (Attack 1). Walker symlinks/gitlinks. git ls-files lists symlinks (mode 120000) and submodule
  gitlinks (160000); the spec does not say how they are handled (a symlink's blob is its target text; a
  gitlink has no blob). Fix: state symlinks are scanned as their target text and refused if the target is a
  local abs path or points outside the tree; gitlinks refused (or resolved and scanned). Class I_Lim.
- P2-7 (Attack 3). Concurrent flush serialization unnamed. 6.4 asserts "the poster serializes claims
  locally" but names no mechanism; two concurrent flush processes race the worktree-collision re-check and
  can double-post. Fix: name a local flush lock (O_EXCL lockfile in coord-private) and
  `t_flush_concurrent_serialized`. Class I_Lim (single-judge convention makes it low risk).

## The eight attacks: which I could NOT break

- Attack 4 (SEALS): COULD NOT BREAK. The design honestly labels the seal tamper-EVIDENCE against casual
  tamper / cross-agent accident, NOT tamper-RESISTANCE against a determined same-user attacker. Sections
  14, 21.3 and the 8 detectable-vs-enforced table all say request + seal + journal are editable together,
  I_Lim, "NOT a security boundary". The curation seal hashes the whole source file (covers the ## Public
  bytes). I could not make it overclaim resistance. Only the P2-4 completeness nit (name the approval
  manifest in the forgeable list).
- Attack 8 (FOUR MUTANTS): COULD NOT BREAK the scheme as specified. always-refuse fails a must-pass;
  always-allow fails a must-fail; over-neutralize (parameterized per class) fails that class's byte-identical
  fixture; allow-without-record fails the staged-byte assertions. A REWRITING over-neutralizer is caught by
  byte-identity (staged != fixture), a fake-record engine by exact-byte match. GIVEN the suite-wide
  staged-byte rule (12, P2-8), each mutant is detected. Only P2-3 (the old-table reference is mutable).
- Attack 2 (RANGE SCAN) core: COULD NOT BREAK. A non-head keyword is caught (named three-commit fixture);
  already-landed commits are correctly EXCLUDED by rev-list default..coord/integration (grandfathered; a
  keyword already on default is a past defect caught by audit's closed-without-marker check, not a range
  hit, and re-scanning it would refuse every future release forever); the merge commit message is
  composable BEFORE the merge is created and scannable as an input. The scan runs before anything reaches
  default. Only the P2-2 edges (full-URL fixture, merge-result message at integration, revert, TOCTOU pin).
- Attacks 1, 3, 5, 6, 7: BROKEN as above (P1-1 walker over-refusal + OSError; P1-2 winner/half-state;
  P1-3 T3 comment server->journal; P1-4 override scope; P1-5 secretRef/cleanup). Each has a small fix.

## Closure honesty: the six WITHDRAWN claims (24.4) ARE propagated

Checked by re-reading every section that previously asserted them and grepping the design for the old
wording. Each withdrawn/replaced claim appears ONLY in a withdrawal/replacement context; no earlier
section still relies on it:
1. "never stored in env/file/repo" (absolute): WITHDRAWN. Sections 1 (line 118-124 honest statement), 2
   (table "never persisted by the tool"), 8, 10, 21.15 all updated. Grep "never stored": lines 89, 119,
   458, 995, 999 only, all withdrawal/replacement. PROPAGATED.
2. donor-plan semantic test: WITHDRAWN/renamed to t_publish_source_header_own_work_id_required. Sections 5,
   18, 21.1, 22 (A P0-6 row), 24.1 P1-11 all cite the structural test + seal + approval, NO automated
   semantic test claimed. Grep "donor_plan_reproduction": lines 95, 264, 1005 only, all withdrawal.
   PROPAGATED.
3. server-ts-pre-post journal id: WITHDRAWN, replaced by local-uuid + post-post reconciliation. Sections
   14, 18, 22 (A P1-5), 24.1 P1-5, 24.3 all updated. Grep "server-ts": only redesign/withdrawal contexts.
   PROPAGATED.
4. "the gate refuses the keyword anyway" (unsupported): WITHDRAWN, replaced by the commit-message gate +
   release-merge range scan with named tests. Sections 4, 7, 9, 22 (A P0-4), 24.1 P1-3 updated. Grep
   "refuses the keyword anyway": line 1014 only (withdrawal). PROPAGATED.
5. reconfig scope NARROWED to the agent's OWN gh credential. Sections 8, 18, 21.4, 24.4 item 5 all state
   it does NOT cover a stolen judge credential or the T3 connection. PROPAGATED.
6. pr-publish "rewrites commit messages" REPLACED by detect-and-REFUSE + private amend. Sections 4, 7
   ("DETECTOR, never a rewriter"), 9, 22 (A P0-1), 24.4 item 6 updated. Grep "rewrites commit": line 1021
   only (withdrawal). PROPAGATED.

The ONE citation-completeness issue is the override (P1-4): the design cites the 08:2x re-affirmation
without the 04:42 scope exclusion. That is not a withdrawn claim; it is an incomplete citation of a standing
decision's LIMITS, and an application beyond them. The NEW contract row 18 "never ship known-*.bin / binary
artifacts = KEPT (tool gate)" also overclaims given the base ships a .bin (P1-1f); reword to NEW binary
artifacts.

## CONDUCTOR questions, answered (new mechanisms)

- State between two steps, who else can write it: coord-private (outbox, journal, sources, drafts/approval)
  is agent-WRITABLE (stated I_Lim). Between stand-down post and winner write, a crash leaves a half-state
  the named predicate misses (P1-2b). Between staging and flush, a T3-forged comment can appear on the
  server with no journal event (P1-3). The seal/winner/uuid fixes are right but the audit reconciliation is
  one-directional.
- Is any counter blind to what we fear: YES. The half-state predicate requires "no stand-down AND no winner
  event", so a forged winner (P1-2a) and a post-stand-down crash (P1-2b) evade it. The claim audit is
  journal->server only, so a live forged claim evades it (P1-3). The walker must-pass is synthetic, blind to
  the real base's file types (P1-1). watch/unwatch are not timeline-observable (P1-3).
- Would the test pass if the claim were false: YES for t_pr_clean_tree_all_files_passes (synthetic tree,
  P1-1); the over-refusal of the real base is not tested. t_old_title_console_patterns_removed passes
  trivially if the live old tables are edited (P2-3). The four mutants and the staged-byte rule are sound
  (could not break).
- Only checked in one scenario: the walker is checked against a synthetic allowlisted tree, not the actual
  public base (P1-1, verified: .lock/.ps1/.hlsl/.svg/.victory-root/extensionless/bcpack-tables.bin). The
  override is checked as a generic flag, not against the recorded per-night scope (P1-4). secretRef
  usability is U_Lim until C3 but the tool surface already answers it for a CLI (P1-5).
- Cost in attention/ms vs today: the walker over-refusal would block ALL coord publishing (infinite
  attention cost, P1-1). The override stall it fixes is real, but the fix must not exceed the user's
  recorded scope (P1-4). The audit additions (server->journal reconciliation) are a few GETs per flush,
  within the counted API budget (section 20).

## What I did not check

- Live GitHub state (current labels, watchers, the timeline API's actual event coverage for link/guides):
  no network used; the design's ground-truth table and refute C's measurements are taken as given. The
  timeline observability of link_pull_request/link_issue/write_pull_request_guides is U_Lim until C1/C3
  (the design says so; I confirmed watch/unwatch are subscription writes, not timeline events, from the
  tool semantics, but the exact GitHub visibility of the link tools is UNKNOWN).
- GitHub's exact auto-close semantics for a keyword commit arriving on default via a later merge (U_Lim
  until C5, as the design states); the range gate is needed regardless.
- Whether request_secret has any in-memory path usable by an external Python CLI on THIS harness (the C3
  probe); I read the tool surface, which indicates secretRef is T3-tool-only and file is the command path.
- The candidate C2 drafts' full text; I checked the gate/approval/override mechanics, not those notes.
- No code written, no build, no game, no issue/PR created/edited/closed, no subagent, no background loop.
  Local git reads were read-only (ls-tree/show/for-each-ref); no fetch, no push, no network.

## One WORKBOARD line for the conductor (not written by this refuter)

COORD: REFUTE-D-1 (third independent, NEW mechanisms only) = BUILD WITH CHANGES, C0 offline only; 0 P0,
5 P1, 7 P2. Could NOT break the model, the seals' honest I_Lim label, the four-mutant scheme, the
range-scan core; all six WITHDRAWN claims ARE propagated. MATERIAL P1s: walker OVER-REFUSES the real
public base (verified ls-tree mangrove/main: LICENSE/Cargo.lock/.ps1/.hlsl/.svg/.victory-root/pre-commit
unlisted, bcpack-tables.bin shipped asset refused by *.bin) and its must-pass is synthetic (P1-1);
winner-event half-state predicate misses a forged winner AND a post-stand-down crash (P1-2); T3 comment
audit has no server->journal check so a forged claim can win, watch/unwatch not timeline-observable
(P1-3); override attestation applied to Mangrove push/release that USER 04:42 EXCLUDES, cited 08:2x
without the scope, no-override check a tautology (P1-4); secretRef not CLI-readable (file is the real
path), cleanup overclaims hard-kill (P1-5). Answer every P1 in text with a named failing test before C0.
Note COORD-ISSUE-REFUTE-D-1.md. Nothing built/posted.
