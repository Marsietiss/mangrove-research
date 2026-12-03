# COORD-ISSUE-DESIGN-1, REVISION 4: issue-based swarm coordination

Status: REVISION 4, answers COORD-ISSUE-REFUTE-D-1 (the third independent check: BUILD WITH
CHANGES, C0 offline only, 0 P0, 5 P1, 7 P2). Every P1 and P2 is answered IN THE TEXT with a
named failing test AND its must-pass counterpart (section 26). This is the LAST revision
round before C0: three refutes have converged, so the answers are small and local; nothing
that survived is redesigned. The seals (tamper-EVIDENCE, not resistance, I_Lim), the
four-mutant scheme with the staged-byte rule, and the range-scan core are KEPT unchanged
(refute D could not break them). All six round-3 withdrawals stay withdrawn (section 24.4);
revision 4 adds its own corrections and withdrawals (section 26.4). The C0 entry condition
is stated explicitly in sections 19 and 26.6. Nothing is built, nothing is posted, no
network write was made by this revision.

REVISION 3 status (kept for the record): answered COORD-ISSUE-REFUTE-C-1 (the second
independent refute: BUILD WITH CHANGES, C0 offline only, 0 P0, 12 P1, 10 P2); every P1
answered in text (section 24); claims backed by a test that cannot fail were WITHDRAWN and
replaced (section 24.4); round-1 not-fully-closed findings re-checked (section 24.3).

POLICY (user, 2026-12-02, "don't scrub so much anymore", UNCHANGED this round): ONLY KIT TEXT
AND PERSONAL DATA STAY OUT of our own public repo. Game titles and console company names are
ALLOWED in public content, as are console-name phrases, the console codename, character names,
title spelling variants, the title image exe name, switch names, contract ids, function names,
file names, repo-relative paths, internal note prefixes and real numbers. Over-neutralizing is
itself a defect the user called out, and revision 3 guards EVERY allowed class with a fixture
and a parameterized mutant (P1-1). The detect-and-refuse gate's deny lists stay at three
classes: kit text/kit paths (SDK material, never reproduced), personal handles (including donor
handles and @mentions of real people) and email addresses, and local user/machine paths.
Nothing else is a forbidden content class on our own public repo. The HARD prohibition on
posting port plans or technique-port details to UPSTREAM issues is UNCHANGED (upstream is a
different repo; the allowlist still refuses it). Donor material is still ideas-only:
re-implement behind a switch, never copy or merge, no credit; a public task describes OUR work
and OUR obligations, not a reproduction of a donor's code or plan. That is a CONTENT rule
(judge curation, U_Lim), not a scrub pattern; revision 3 WITHDRAWS the claim that an automated
test enforces it (P1-11). The private home for the tool, its deny lists and its fixtures still
stands (refute B P0-4).

This document is PRIVATE (W root). It names local paths, repo accounts and internal rules.
It must never be published as-is. The public surface it designs carries only the three deny
classes removed, plus user-approved text.

## User decisions preserved (not overturned)
- HOSTING: public Marsietiss/Mangrove issues, strictly scrubbed (kit/personal/path only).
  The private fork Chezzuss/VIctory has issues DISABLED and we lack admin, so it cannot host.
- AUTHORITY: agents claim, ONLY THE JUDGE (MAX) closes. Agents may not mark their own work
  done. The authority boundary is labelled I_Lim honestly (section 8), including the secret
  delivery window and the T3 harness write path (P1-8, P1-9); no enforcement is claimed that
  the tool does not have.
- ASLEEP-OVERRIDE (standing user decision, cited WITH ITS SCOPE, D P1-4): the DEFINITION is
  MAX-MORNING.md line 31 (USER 04:42, 2026-12-01): while asleep, MAX's decisions override the
  need for the user's oversight, gates stay (independent review, contract map, counts,
  must-fail controls, save backup, 32 lists, 10 min, recorder, GAME-LOCK, stop lines).
  EXPLICITLY NOT covered: "Mangrove push, release, deletes of possible only copies, settings,
  root moves." Signal = the user says going to sleep. The 08:2x handoff header ("asleep
  override ON, gates stay") RE-AFFIRMS the override; it does NOT widen the 04:42 scope.
  Therefore: pr-publish's branch push and release-merge are Mangrove push/release and NEVER
  pass under a generic override attestation; they require a live user OK or a specific
  recorded declaration that explicitly grants push (e.g. MAX-MORNING line 51, 12-01 10:3x
  "push when you neeed to"). Push/release authorization is per-declaration EXPLICIT, not
  blanket. Whether the override covers coord ISSUE-CONTENT posts (a new public surface the
  04:42 decision did not name) is U_Lim until the user confirms at C2; until then issue
  posts require a recorded user reply per batch (section 13). Our own Mangrove pushes to
  date were directly user-authorized, not under the asleep override (board 23:11x).

IDEAS ONLY. The donor swarm project is a reference for the idea; nothing is copied or
merged, no credit, re-implemented behind our own tooling. Same rule as every donor material.

## Ground truth (MEASURED via gh api read-only in rounds 1-2; CODE rows re-verified this round)
| fact | evidence |
|---|---|
| Chezzuss/VIctory PRIVATE, issues DISABLED, push+triage not admin | gh api |
| Marsietiss/Mangrove PUBLIC, issues ENABLED, admin+maintain+push+triage | gh api |
| Marvisak/VIctory upstream PUBLIC, never post port plans there | standing rule (unchanged) |
| gh authenticated as one account (Marsietiss) for every agent on this PC | gh api user |
| repo labels are only the 10 GitHub defaults; no coord:* label exists | gh api .../labels |
| rate limit 5000/h, 4993 remaining at refute time | gh api rate_limit |
| the public tracker is user-facing (a third-party bug report is open) | gh issue list |
| W is not a git repo; tools/ is untracked in ext/VIctory and mangrove | git rev-parse, ls-files |
| scrub_code.py is a rewriter, no refusal path, always exits 0 | scrub_code.py:46-69 |
| scrub_code.py walker visits ONLY crates/, docs/, apps/ with .rs/.md/.toml and SILENTLY SKIPS any file raising UnicodeDecodeError/OSError (binaries) | scrub_code.py:47-57 (CODE, re-verified round 3) |
| the old LITERAL table denies console-name phrases and the title image exe name; scrub_findings PATTERNS denies title spellings and the console codename. ALL of these are ALLOWED classes under the new policy | scrub_code.py:18-44, scrub_findings.py:15-26 (CODE, re-verified round 3) |
| existing tools PRINT board lines, they do not write them | README-testing.md:21-22 |
| edit-after-post is not a rescue: watchers, forks, indexes keep the first text | PUBLIC-SCRUB-AUDIT sec 6 |
| the T3 harness GitHub tools (link_pull_request and friends) are agent-invokable and use the harness connection, NOT the gh CLI credential | harness tool surface (CODE; refute C P1-9) |
| the public base = mangrove REMOTE main 7727368c6, 331 tracked files; types include .lock/.ps1/.hlsl/.svg/.victory-root, extensionless LICENSE + .githooks/pre-commit, and ONE shipped binary bcpack-tables.bin (77982 B, 32553 NULs, not UTF-8 decodable); NO known-*.bin; NO symlinks/gitlinks; the local clone main 67705ff7f is STALE, not the base | git ls-tree -r -l, cat-file blob (CODE, verified round 4, read-only local) |
| USER 04:42 (MAX-MORNING line 31) is the asleep-override DEFINITION: EXCLUDES "Mangrove push, release, deletes of possible only copies, settings, root moves"; 08:2x (line 8) re-affirms ON without widening; 12-01 10:3x (line 51) is an explicit per-night push grant | MAX-MORNING.md:31,8,51 (CODE, verified round 4) |
| request_secret: secretRef = T3-tool delivery (harness injects into a tool call), file = command delivery, value = pasted in thread; a Python CLI cannot dereference secretRef | harness tool surface (CODE; refute D P1-5) |

## What changed from revision 2 (the twelve P1 answers, summary)

(HISTORICAL: revision 3's answers to refute C. Where refute D found a gap, the revision-4
summary below, the edited sections 1-21 and section 26 SUPERSEDE these items: item 2's
whole-tree refusal is now ADDED-scoped with a grandfather inventory, item 7's half-state
predicate is widened, item 9's attestation path is citation/scope/window-bound and never
covers push/release.)
1. COMMIT KEYWORDS: the closing-keyword gate now covers every commit message, and a
   release-merge range scan checks EVERY commit in the merge range, not just the head
   (P1-3, section 9). pr-publish REFUSES, never rewrites; message fixes are private amends.
2. SCAN SCOPE: the whole-tree scan is specified exhaustively (every tracked file, no directory
   or extension filter); binaries, unknown extensions and known-*.bin / artifact paths are
   REFUSED, never silently skipped; a contract-map row is added (P1-2, sections 7, 9, 18).
3. ALLOWED FIXTURES: one committed fixture per allowed class (console phrases, codename,
   character names, note prefixes, repo-relative paths, title variants, title exe name
   included); the over-neutralize mutant is parameterized over EACH class;
   t_old_title_console_patterns_removed guards reuse of the old tables (P1-1, sections 2, 7, 12).
4. EVIDENCE RENDERING: resolution is private; the public close comment carries kind, level and
   a public-safe id only; the full resolution is journal-recorded and hash-bound into the
   marker (P1-4, sections 4, 7, 12).
5. JOURNAL ID: pre-post event id = coord#<n>:<state>:<local-uuid>; server-ts and comment id
   are reconciled post-post; board dedup keys on the uuid; t_journal_before_post is rewritten
   to test the real ordering against a fake transport (P1-5, section 14).
6. OUTBOX SEAL: sha256 of every staged request and curated source is journaled at staging and
   verified at flush; the worktree-collision check re-runs at flush; the residual (agent-
   writable journal) is labelled I_Lim, not a security boundary (P1-6, sections 4, 6, 21).
7. WINNER EVENT: an agent proceeds ONLY on a journal winner event; a flush crash before that
   event leaves all claimants WAITING; audit gains the "two live claims, no stand-down"
   half-state with deterministic repair (P1-7, sections 6, 11).
8. AUTHORITY HONESTY: the "never stored in a file" claim is WITHDRAWN; the transient
   delivery-file window, the T3 harness write path, marker replay and journal-less writes are
   stated and audited (P1-8, P1-9, P2-2, section 8).
9. OVERRIDE APPROVAL: the per-batch artifact accepts a recorded user reply OR a judge
   attestation under the standing asleep-override, same sha256 byte binding; attestation
   without the override is refused (P1-10, section 13).
10. DONOR CURATION HONESTY: t_publish_donor_plan_reproduction_refused is WITHDRAWN and renamed
    to the structural test it actually is; semantic ideas-only curation has NO automated test
    and is labelled U_Lim judge-read, guarded by the approval artifact and a source seal
    (P1-11, section 5).
11. RESTS-ON NAMESPACE: a dependency must resolve to a COORD-prefixed issue with a journal
    publish event; a resolvable non-coord number is refused at any numbering density
    (P1-12, sections 7, 16).
12. CHOKE POINT: public_write covers gh API writes AND git pushes (graveyard commit, branch
    push, release merge); a fourth suite mutant (allow-without-record) makes the must-pass
    byte assertions executable; per-draft batch semantics are stated; deps comments are
    journal-bound; the stale public coordination doc gets a named fix commit (P2-1, P2-6,
    P2-7, P2-8, P2-10).

## What changed from revision 3 (the five P1 answers, summary; details in section 26)
1. WALKER SCOPED TO THE REAL BASE (D P1-1): artifact/unknown-extension/binary refusal applies
   to ADDED files; shipped base binaries grandfathered by a committed path+sha256 inventory;
   the text allowlist covers every type the real base ships (.lock .ps1 .hlsl .svg
   .victory-root + basename dotfiles/extensionless); ANY read error refuses (the OSError
   half of the old silent-skip defect); the over-refusal guard is a REAL-BASE fixture
   (t_pr_base_tree_not_over_refused, which FAILS against the revision-3 walker stub), not
   the synthetic one; symlink/gitlink rules stated.
2. WINNER + COMMENT AUDIT BOTH DIRECTIONS (D P1-2, P1-3): winner resolution is nonce-filtered
   (only journal-matched claims can win); the half-state predicate is widened to "no winner
   event THAT MATCHES THE SERVER" (the stand-down conjunct is dropped); audit reconciles
   every coord-structured comment server->journal as well as journal->server; per-tool T3
   backstop table (watch/unwatch have NO backstop).
3. OVERRIDE ATTESTATION CITED WITH SCOPE (D P1-4): the 04:42 definition (excludes Mangrove
   push/release) is cited verbatim; attestation requires a specific declaration citation +
   scope check + asleep-window binding (non-tautological); push/release NEVER under a
   generic attestation; issue-post scope U_Lim until the user confirms at C2.
4. SECRET DELIVERY HONEST FOR A CLI (D P1-5): secretRef is a T3-tool delivery, not
   CLI-readable; FILE is the expected path; cleanup bounded to graceful paths + startup
   sweep; hard-kill window residual I_Lim stated.
5. P2 EDGES: artifact category globs + text-dump U_Lim admission; release-merge full-URL /
   merge-result-message / revert-still-hits / TOCTOU sha pin; frozen old-table fixture;
   approval manifest in the forgeable list; namespace audit for every coord-prefixed issue;
   O_EXCL flush lock named.
KEPT unchanged (refute D could not break): the seals (tamper-EVIDENCE, I_Lim), the
four-mutant scheme + staged-byte rule, the range-scan core. All six round-3 withdrawals
stay withdrawn. Contract row 18 corrected to "NEW binary artifacts" + grandfather inventory.

## 1. Architecture: private work, public record, one poster
- Agents do all work in PRIVATE worktrees and branches. They read public issues read-only.
  They never hold a public write credential and never push to the public repo.
- Every public write is an OUTBOX request: an agent (or the judge) runs a coord.py subcommand
  that validates, scrubs (three classes) and stages a request file locally, sealed with a
  sha256 journal event (section 14). No network call.
- The JUDGE alone runs `coord.py flush --post`, which verifies every seal, re-runs the
  worktree-collision check, and posts the staged requests through ONE choke point
  `public_write(kind, fields)` covering gh API writes AND git pushes (P2-1). Any public write
  outside public_write is a defect, including the graveyard doc commit and any branch push.
- The write credential is entered interactively (request_secret). HONEST STATEMENT (P1-8,
  D P1-5): the tool never PERSISTS a credential, but the harness delivery creates a
  TRANSIENT FILE readable by any process of the same OS user during the delivery window.
  secretRef is a T3-TOOL delivery (the harness injects it into a tool call); an external
  Python CLI CANNOT dereference it, so FILE delivery is the EXPECTED path for coord.py,
  not a fallback (or agent-mediated stdin). Whether this harness offers any other
  CLI-readable in-memory path is U_Lim until the C3 probe; the design no longer presents
  secretRef as the likely CLI preference. File delivery: restrictive ACL, immediate
  deletion after read, cleanup by try/finally + atexit on GRACEFUL error paths (exception,
  timeout, partial flush) PLUS a STARTUP SWEEP of stale delivery files for the hard-kill
  case. A HARD kill (TerminateProcess, power loss) runs no cleanup; the file persists until
  the next startup sweep. That window is I_Lim, stated, not hidden (section 8,
  t_secret_delivery_cleanup bounded, t_secret_delivery_startup_sweep).
- The judge alone closes, with an interactive signing key and a close marker (section 8).
- An agent PROCEEDS on a task only after the journal records it as the lease WINNER (P1-7,
  section 6). Staging a claim is not proceeding. A crash before the winner event leaves every
  claimant waiting, which is safe.
- Under the new policy the public issue CAN be a real work item: repo-relative file:line
  (naming the public base commit whose coordinates they use, P2-10), switch names, contract
  ids, function names and real numbers are publishable. Only kit text, personal handles and
  local absolute paths stay out. The private journal holds donor-derived context, absolute
  local paths and the full evidence resolution. A coordination issue template marks these as
  internal coordination tasks so users see the difference from bug reports.

## 2. Private / public split of every artifact (exact homes)
| artifact | home | public? |
|---|---|---|
| tool engine coord.py + tests | `W\coord-tool\` (NEW local git repo, `git init`, NO remote ever configured) | private |
| deny lists (kit text/paths, personal handles/emails, local user/machine paths) | `W\coord-private\deny\*.txt` (outside every repo) | private, never committed |
| real violating fixtures (one per remaining deny class) | `W\coord-private\fixtures\` (outside every repo) | private, never committed |
| synthetic violating fixtures (fake kit string, fake handle, fake path) | `W\coord-tool\tests\fixtures\` | committed, synthetic only |
| allowed-content fixtures, ONE PER ALLOWED CLASS (P1-1): game title + spelling variants, title image exe name, console company name, console-name phrases, console codename, character name, switch name, contract id, function name, file name, repo-relative path, real number, internal note prefix | `W\coord-tool\tests\fixtures\allowed\` | committed (all publishable classes) |
| curated task sources (## Public section) + curation seal | `W\coord-private\sources\*.md`, hash journaled at curation | private |
| drafts + per-batch sha256 approval manifest (per-draft hashes) | `W\coord-private\drafts\<batch>\` | private |
| outbox requests + staging seals | `W\coord-private\outbox\`, sha256 journaled at staging | private |
| journal + lease/worktree registry | `W\coord-private\journal\events.jsonl`, `leases.json` | private |
| judge write credential + signing key | interactive only (request_secret); FILE delivery is the expected CLI path; transient window + hard-kill residual stated honestly (section 8, D P1-5) | never persisted by the tool |
| public base tree capture (walker must-pass fixture, D P1-1) | `W\coord-private\base-fixture\<base-sha>\` (regenerable from the pinned public base commit; outside every repo) | private capture of PUBLIC content |
| base inventory manifest + grandfather list (path, mode, blob sha, size, type class) | `W\coord-tool\tests\fixtures\base-inventory-<base-sha>.tsv` (committed; public data: paths and shas of the public repo, no deny class) | committed |
| recorded user decisions registry (override citations, verbatim + location + sha256 + asleep window) | `W\coord-private\decisions\` (appended only from user-authored text; same-user forgeable residual stated, section 8) | private |
| public issue title/body/comments | Marsietiss/Mangrove issues, three-class scrub + user-approved | public |
| public PR head | branch `coord/<n>` on Marsietiss/Mangrove, pushed by the JUDGE after the exhaustive whole-tree scan | public |
| public PR target | branch `coord/integration` (never the default branch) | public |
| graveyard doc | `docs/zero-copy-graveyard.md` in the public repo, judge commits through public_write, scanned | public |
| public coordination doc policy paragraph | `docs/zero-copy-coordination.md`, judge fix commit at C4 (P2-7) | public |
| board | `W\WORKBOARD.md`, ASCII append, judge-only | private |
| agent worktrees/branches | `ext\VIctory` worktrees `build-coord-<n>`, private branches; never pushed public by agents | private |

C0 includes a tree-scan test that the committed coord-tool tree contains NONE of the deny
literals (`t_committed_tree_no_deny_literals`), using the SAME exhaustive walker as pr-publish
(every tracked file, no silent skip, P1-2), and that repo violating-fixtures are synthetic
only (`t_synthetic_fixtures_only_in_repo`). Allowed-content fixtures are publishable classes
and may be committed. If a public engine export is ever wanted it ships without lists and
with synthetic violating-fixtures only; out of scope for this plan.

## 3. States and labels (fixed vocabulary, bootstrap required)
Labels (the only coord labels; created idempotently at C3, section 11):
`coord:open`, `coord:claimed`, `coord:in-progress`, `coord:review`, `coord:blocked`,
`coord:checked`, `coord:refuted`, `coord:dead`.
- Lane and priority are FIELDS in the body/comment, not labels (no free-text label creation).
  Lane is a fixed neutral vocabulary (memory, landing, gpu, shader, textures, threads,
  present, tools, docs, run). A free-text lane is refused (`t_lane_free_text_refused`).
- No assignee writes: every agent is one account, so the assignee cannot distinguish agents.
  The agent id lives in the claim comment. Refute B P2-3 (reclaim must replace the assignee)
  is moot: there is no assignee to replace.
- Negative results are published, not discarded: `release` requires an outcome (section 6),
  expiry posts an outcome-unknown comment, and a refuted/dead close renders a graveyard entry.
- Never delete an issue; close only. Audit reports a gap in the number sequence (it can see a
  gap, not the content) (`t_audit_number_gap_flagged`).
- Coord issues carry a fixed TITLE PREFIX (the coord namespace). The prefix plus a journal
  publish event is what makes an issue a valid rests-on target (P1-12, section 16).

## 4. Subcommands (revised; dry-run is TOTAL)
Every mutating subcommand requires `--post` AND the interactive judge credential; without
them it prints the exact call list and the exact bytes it would post or append, and makes
zero network calls and zero file writes outside the outbox/journal draft area.
- `publish --from <curated-source> [--lane L] [--priority P1..P6] [--rests-on #n,...]`
  validates the source class (section 5), verifies the CURATION SEAL (the source file's
  sha256 matches the hash journaled when the judge curated it; a swapped source is refused,
  `t_publish_source_tamper_refused`), renders a draft + per-draft sha256 manifest; `--post`
  only with a matching per-batch approval artifact (section 13). rests-on targets must be
  coord-namespaced (section 16).
- `claim <n> --agent <id> --worktree <wt> --lease-min 60` stages a sealed outbox claim request.
- `renew <n> --agent <id>` stages a sealed renew request (new comment; cap 3, then judge-only).
- `release <n> --agent <id> --outcome none|partial|negative --note "..."` stages a sealed
  release. The note is scrubbed; a fake deps block inside it is never parsed (P2-10).
- `status [<n>] [--lane L] [--expired]` read-only GET, never cached for mutable state.
- `link-pr <n> <url>` validates the URL against the reference allowlist, stages a sealed
  comment to the outbox; it never writes directly. The T3 link tools are harness tools
  available to EVERY agent, unreachable from a Python CLI and NOT covered by the gh read-only
  reconfiguration (P1-9). Policy: the judge alone calls them, by convention, using ONLY the
  validated URL the tool prints, and records the journal link-pr event. Agents must not call
  any public-write T3 tool during coord work. Audit cross-checks server cross-reference/PR
  link events against journal link-pr events (`t_audit_pr_link_without_journal_event_flagged`).
  Disabling agent T3 write tools during coord work is a harness-config option for the USER to
  decide; the design cannot enforce it (I_Lim, section 8). PER-TOOL BACKSTOP (D P1-3):
  watch_pull_request/unwatch_pull_request are SUBSCRIPTION writes, not timeline-observable;
  they have NO audit backstop, convention only. link_pull_request/link_issue/
  write_pull_request_guides visibility is U_Lim until the C1/C3 probe. create_issue,
  comment_on_issue and set_issue_state ARE observable and audited (section 8 table).
- `close <n> --state checked|refuted|dead --class H_Lim|I_Lim|U_Lim --reason "..."
  --evidence <ledger-row|note-path:line>` judge-only, requires the interactive signing key,
  posts a close marker (section 8). EVIDENCE RENDERING (P1-4): resolution is PRIVATE (the
  tool checks the local path/ledger row exists and contains a measurement or contract
  citation); the PUBLIC close comment carries only the evidence KIND (measured|code), the
  verification level, and a public-safe id (a ledger row id, or a note basename id without
  any directory, never a local path). The full resolution is recorded in the journal and its
  sha256 is bound into the marker canonical. Refuses checked with an unchecked dependency,
  refuses a graveyard close without reason+class, refuses H_Lim without resolvable evidence,
  refuses impossibility wording with a non-H_Lim class.
- `flush --post` judge-only: holds the O_EXCL flush lock for the whole run (D P2-7, section
  6.4), verifies every outbox seal against the journal (P1-6), re-runs the worktree-collision
  check against the LIVE registry, posts FIFO through public_write, resolves lease winners
  by server created_at AMONG NONCE-MATCHED CLAIMS ONLY (D P1-3), posts stand-downs, writes
  winner/loser journal events, reconciles server-ts/comment-id into the staged journal
  events (P1-5), prints winners and stand-downs. A retry after a crash reconciles by nonce
  instead of double-posting (`t_flush_retry_no_double_post`).
- `audit` read-only: scrub re-check (three classes), lease expiry, edited-comment detection,
  claim reconciliation BOTH DIRECTIONS (D P1-2, P1-3): journal->server (a journal claim with
  no live comment = deleted, flagged, P2-3) AND server->journal (a live coord-structured
  comment, claim/renew/release/stand-down/deps, with no journal event = flagged,
  `t_audit_comment_without_journal_event_flagged`); winner-vs-server reconciliation (every
  journal winner event must name the agent of the EARLIEST live nonce-matched claim, and a
  stand-down must exist for every other live claimant; a winner event without matching
  server evidence is flagged, `t_audit_winner_event_without_server_evidence_flagged`);
  dependency closure (cycles, orphans, unchecked rungs); half-state detection with the
  WIDENED predicate "two+ live claim comments AND no winner event THAT MATCHES THE SERVER"
  (stand-down presence is irrelevant; a stand-down without a winner is itself a half-state,
  D P1-2, deterministic idempotent repair section 6.9); EVERY coord-prefixed issue
  reconciled against a journal publish event, not only rests-on targets (D P2-5,
  `t_audit_coord_issue_without_publish_event_flagged`); allowlist; marker verification
  (binding AND replay, P2-2); closes/label changes/PR links WITHOUT a journal event (P1-8,
  P1-9); board/issue cross-check (prefix scope: COORD lines and MAX verdict lines, not every
  agent session line); graveyard reconciliation; number gaps; override-attestation listing
  for retroactive user review, INCLUDING attestations whose citation is absent, out of
  scope (push/release) or outside a recorded asleep window (D P1-4).
- `board-sync` PRINTS the WORKBOARD line by default (existing convention). Direct ASCII append
  only with `--post --board-write` after the user approves a direct writer at C4; idempotent
  by the uuid event id (section 14).
- `pr-publish <n> --patch <path>` judge-only: applies the agent patch to a clean public base
  (the pinned public default-branch tip, D P1-1), runs the EXHAUSTIVE whole-tree scan
  (section 7 walker: every tracked file; ADDED files face the artifact denylist,
  unknown-extension and binary refusal; shipped base assets grandfathered by the committed
  inventory; ANY read error refuses; three-class deny scan on ALL decodable text, added or
  pre-existing), scans EVERY commit message for the three deny classes AND the
  closing-keyword regex (short, COLON, cross-repo and full-URL incl www.github.com forms, F1)
  and REFUSES on any hit (never rewrites;
  the fix is a private amend and re-run), pushes `coord/<n>` through public_write (a
  Mangrove push: requires a live user OK or an explicit push-granting declaration, NEVER a
  generic override attestation, D P1-4), opens a PR to `coord/integration` with no closing
  keyword.
- `merge <n>` judge-only: requires the recorded batch verdict id; never to the default branch.
- `release-merge` judge-only (P1-3; edges closed D P2-2): the only path to the default
  branch. Requires the recorded release verdict + user OK (a release is a public push;
  NEVER a generic override attestation, D P1-4). Scans the FULL commit range (every commit
  in rev-list default..coord/integration, not just the head, plus the merge commit message
  it composes BEFORE creating the merge) for closing keywords (short, COLON, cross-repo AND
  full-URL incl www.github.com forms, F1) and deny literals, and runs the exhaustive whole-tree
  scan on the result, BEFORE anything
  reaches default. Any hit refuses the whole merge (`t_release_merge_keyword_range_scan`,
  `t_release_merge_keyword_full_url_refused`). A REVERT commit quoting a keyword subject
  still hits and is refused (the message persists in history; the fix is a private history
  rewrite, not a revert, `t_release_merge_revert_quoted_keyword_refused`). The scan PINS the
  exact merge sha and pushes exactly it; if the branch moved between scan and push, the
  push is refused and a re-scan required (`t_release_merge_sha_pin_refused_on_move`).
  Already-landed commits on default are EXCLUDED by the range (grandfathered; a keyword
  already on default is a past defect for audit's closed-without-marker check, not a range
  hit; re-scanning it would refuse every future release forever). KEPT unchanged from
  revision 3 (refute D could not break the range-scan core).

REPO ALLOWLIST hardcoded: Marsietiss/Mangrove only, as a write target AND as a text reference
(section 7). Any other repo is refused outright, not warned. The upstream prohibition is
unchanged by the scrub policy.

## 5. Task source under the NEW policy (answers refute A P0-6; honesty fix P1-11)
The scrub policy no longer forbids game titles, company names, switch names, contract ids,
function names, file names or real numbers on our own repo. What STILL holds:
- IDEAS-ONLY (content rule, not a scrub pattern): donor material is re-implemented behind a
  switch, never copied or merged, no credit. A public task describes OUR work and OUR
  obligations; it must not REPRODUCE a donor's code or plan verbatim. HONEST STATEMENT
  (P1-11, WITHDRAWN closure): there is NO automated test for the semantic judgment "is this
  our obligation or a reproduced donor plan?". A donor plan reproduced under a valid own-work
  header and ## Public section passes every structural check. The semantic class is U_Lim,
  enforced only by the judge's curation read, guarded by (a) the per-batch approval artifact
  (section 13, the real control), and (b) the CURATION SEAL: the judge curates a source file,
  its sha256 is journaled, and publish refuses a source changed after curation
  (`t_publish_source_tamper_refused`). The seal catches the agent-writable-sources swap
  sequence; it does not judge semantics. The old test name
  t_publish_donor_plan_reproduction_refused is WITHDRAWN; the structural test it actually
  described is renamed `t_publish_source_header_own_work_id_required` (the Source: header
  must be an own-work id from the fixed vocabulary OP-/PB-/G-/F-; a raw donor id is refused
  structurally).
- UPSTREAM PROHIBITION (unchanged): port plans / technique-port details are never posted to
  upstream issues. The allowlist refuses upstream as a write target and refuses a text
  reference that would notify a non-allowlisted repo (section 7). This is an allowlist
  control, not a content-neutralization class.

MAY become a public task: our own open problems OP-1..8, identified implementation obligations
(e.g. the L5 PB-14 bounded-statement gap), our own measured findings (F-n), graveyard
follow-ups (G-n), WITH actionable repo-relative file:line (naming the public base commit,
P2-10), switch names, contract ids and real numbers.
MAY NOT: a verbatim reproduction of a donor's code or plan (ideas-only content rule, judge
read, U_Lim); any write or notifying reference to a non-allowlisted repo (upstream
prohibition); kit text, personal handles, local absolute paths (the three scrub classes).

`publish` accepts ONLY a curated source file under `W\coord-private\sources\` with a
machine-readable header and a `## Public` section:
```
Source: OP-2 | PB-14 | G-n | F-n      (our own id, required, fixed vocabulary)
Kind: code | review | design | measure   (required)
Lane: <fixed vocabulary>                 (required)
Rests-on: #n, #m                         (optional, coord-namespaced local issues only)
Base: <public commit sha>                (required when file:line citations are used)
## Public
<our own problem statement + acceptance criteria; repo-relative file:line, switch names,
 contract ids, real numbers allowed; no kit text, no personal handles, no local abs paths>
```
Refusals (named tests), framed as curation/allowlist, NOT scrub-port-plan detection:
- a whole-note copy without a ## Public section is refused (`t_publish_requires_public_section`),
- a Source header that is not an own-work id is refused structurally
  (`t_publish_source_header_own_work_id_required`),
- a source changed after the judge's curation seal is refused (`t_publish_source_tamper_refused`),
- a foreign repo reference / upstream URL is refused by the allowlist
  (`t_body_foreign_repo_ref_refused`, `t_linkpr_foreign_url_refused`).
Scouts keep publishing to scout-applied (private). The JUDGE converts a scout-surfaced
obligation into a curated own-work public task. This keeps the user's "scouts publish tasks"
intent and the ideas-only rule, without a removed scrub-detection requirement and without an
overclaimed semantic test.

## 6. Lease protocol (comment-first, server timestamps, winner event)
GitHub has no compare-and-set on labels or comments. The lease is therefore the COMMENT, and
the winner is decided by the server, not by text:
1. An agent stages a SEALED claim request (outbox, sha256 journaled). The judge's flush
   verifies the seal, re-runs the worktree-collision check, and posts a structured claim
   comment `coord-claim v1 agent=<id> lease-min=<m> nonce=<uuid>` FIRST. Labels are cosmetic
   and derived; they are repaired by audit, never the source of truth.
2. After posting, flush GETs the comments. Winner resolution considers ONLY claim comments
   whose nonce matches a journal claim event (status posted) (D P1-3): a live coord-claim
   comment with no journal event (e.g. posted through a T3 harness tool by an agent) is
   IGNORED for the win and FLAGGED by audit. Among nonce-matched claims, the EARLIEST by
   server `created_at` wins. Flush posts one stand-down comment per loser, then writes the
   WINNER EVENT and loser records to the journal. AN AGENT PROCEEDS ONLY WHEN THE JOURNAL
   RECORDS IT AS WINNER (P1-7): the agent reads the winner event (or the judge tells it).
   Staging a claim is not proceeding. A crash at ANY point before the winner event leaves
   every claimant WAITING (safe), never both proceeding; the audit/repair covers EVERY such
   crash point, including after the stand-down posts (D P1-2, step 9). The winner rule is
   PER ISSUE: two claims naming DIFFERENT worktrees still produce exactly one winner; the
   worktree registry is an additional local guard, not the proceed predicate.
3. Expiry = latest claim/renew comment `created_at` + lease-min, from SERVER timestamps only.
   Editing a comment body cannot extend the lease (expiry reads created_at, not the text).
   Renew is a NEW comment, capped at 3; past the cap only the judge may renew.
4. A claim request names a worktree. The local registry refuses any second live lease naming
   the same worktree+branch (`t_two_leases_same_worktree_refused`), AT STAGING AND AGAIN AT
   FLUSH (P1-6, `t_flush_rechecks_worktree_collision`). Serialization is NAMED (D P2-7): an
   O_EXCL lockfile `W\coord-private\flush.lock` held for the WHOLE flush; a second concurrent
   flush REFUSES with a clear error (no waiting, no double-post,
   `t_flush_concurrent_serialized`); a stale lock left by a hard kill is removed by the
   startup sweep (age threshold + pid liveness, `t_flush_lock_released_after_crash_restart`).
   The sweep is WIRED into `cli.main` at startup (F2, COORD-C0-REVIEW-1: pre-fix the function
   existed and was tested but was never invoked on the CLI startup path, so hard-kill recovery
   was inert in the shipped tool); `t_cli_startup_sweep_wired` is a CLI-LEVEL test that fails
   if the call is removed, must-pass `t_cli_startup_sweep_preserves_fresh_and_live`, stub
   `cli_main_unwired`. PID-REUSE ROBUSTNESS (F7): the lock binds the holder by pid AND process
   creation time (query-only OpenProcess + GetProcessTimes on Windows, NON-destructive), so a
   reused pid belonging to a NEW live process is detected as a different instance and swept
   (`t_flush_lock_pid_reuse_swept`, must-pass `t_flush_lock_live_holder_not_swept`, stub
   `sweep_stale_lock_rev1`). A legacy lock with no recorded creation time falls back to pid
   liveness + TTL; the TTL (3600 s) backstop bounds any PID-reuse false-positive
   (`t_flush_lock_ttl_bound_with_live_pid`). os.kill(pid,0) is confirmed NON-destructive on this
   Python/win32. The server earliest-created_at rule is the cross-machine backstop. Single-judge
   convention makes concurrent flush low risk; the lock is I_Lim local, not a security
   boundary.
5. Expiry does NOT reassign. When a lease expires, flush posts "lease expired, outcome
   unknown" and sets `coord:blocked`; reassignment is judge-only.
6. `release` requires `--outcome none|partial|negative --note`; a negative result is posted,
   not discarded. Audit lists every abandoned claim for the judge.
7. Claim is refused on a closed issue, on a blocked issue, and on a measure-lane task unless
   the claimant is the judge (section 12, control 9).
8. DELETED CLAIMS (P2-3): audit reconciles journal claim events (status posted, with comment
   id) against live server comments; a journal claim with no live comment is flagged
   (`t_audit_deleted_claim_flagged`). A deleted winner claim does NOT automatically hand the
   win to a later claimant: the issue enters a flagged half-state and the judge re-resolves
   or reassigns (consistent with expiry -> blocked).
9. CRASH HALF-STATE (P1-7, WIDENED D P1-2): the predicate is "two or more live nonce-matched
   claim comments AND no winner event THAT MATCHES THE SERVER". The old "no stand-down"
   conjunct is DROPPED: a stand-down without a winner event is itself a half-state (crash
   after stand-down, before winner), and a FORGED winner event does not satisfy "matches the
   server" (the winner agent must equal the earliest live nonce-matched claim's agent, and a
   stand-down must exist for every other live claimant). DETERMINISTIC IDEMPOTENT repair:
   re-resolve earliest created_at from the server among nonce-matched claims, post only the
   stand-downs not already posted (dedup by nonce), write the winner event. The repair yields
   the same winner as an uninterrupted flush (`t_halfstate_two_claims_repair`,
   `t_halfstate_standdown_no_winner_repair`, `t_halfstate_repair_idempotent`). A forged
   winner with no matching server evidence is FLAGGED, not silently accepted
   (`t_audit_winner_event_without_server_evidence_flagged`); the same-user journal-forgery
   residual remains stated and unenforced (section 8): an attacker who forges the comment
   AND the journal AND the server evidence defeats detection, which is the already-stated
   I_Lim residual. This closes the DETECTION gap, not the forgery itself.

Named tests: `t_claim_second_live_refused`, `t_claim_first_open_passes`,
`t_claim_two_clients_interleaved` (A.GET open, B.GET open, A.POST t1, B.POST t2, A.GET, B.GET
=> A wins, B stands down, exactly one proceeds), `t_claim_loser_stands_down`,
`t_expired_lease_reclaimable`, `t_expiry_server_clock_boundary`,
`t_edited_expiry_comment_ignored`, `t_renew_is_new_comment`, `t_renew_cap_judge_only`,
`t_two_leases_same_worktree_refused`, `t_flush_rechecks_worktree_collision`,
`t_expiry_sets_blocked_not_reassign`, `t_claim_closed_issue_refused`, `t_claim_blocked_refused`,
`t_release_requires_outcome`, `t_expiry_posts_unknown_outcome`,
`t_flush_crash_before_winner_no_agent_proceeds`, `t_agent_proceeds_requires_winner_event`,
`t_flush_winner_event_recorded`, `t_halfstate_two_claims_repair`,
`t_halfstate_standdown_no_winner_repair`, `t_halfstate_repair_idempotent`,
`t_audit_winner_event_without_server_evidence_flagged`, `t_audit_winner_matches_server_passes`,
`t_audit_forged_claim_without_journal_ignored`, `t_claim_nonce_journal_matched_wins`,
`t_audit_comment_without_journal_event_flagged`, `t_flush_concurrent_serialized`,
`t_flush_lock_released_after_crash_restart`,
`t_audit_deleted_claim_flagged`, `t_outbox_tamper_refused`, `t_outbox_untampered_passes`.

## 7. Scrub engine: detect-and-refuse, THREE classes, every public field, exhaustive walker
The gate is a DETECTOR, never a rewriter, so the approved text equals the posted text
(`t_scrub_no_rewrite_approved_equals_posted`). It FAILS CLOSED on any deny hit. Deny lists
live outside every repo (section 2) and are loaded by path at run time. Missing or corrupt
deny lists REFUSE TO RUN with a clear error, never allow (P2-5:
`t_denylist_missing_refuses_to_run`, `t_denylist_corrupt_refuses_to_run`, must-pass
`t_denylist_loaded_passes`; all three class files must be present and non-empty).
The deny classes are ONLY:
| deny class | example fixture (real fixtures private) | must-fail test |
|---|---|---|
| kit text / kit paths / SDK version markers (SDK material, never reproduced) | the SDK version string, a kit path | t_scrub_kit_marker_refused |
| personal handles (donor handles, contributor handles, @mentions of real people) | a contributor handle, an @person | t_scrub_handle_refused, t_scrub_mention_refused |
| email addresses (personal data) | an email | t_scrub_email_refused |
| local user/machine paths | a C:\Users\... path, a W\ absolute path | t_scrub_local_path_refused |

ALLOWED content (must NOT be denied or rewritten; over-neutralizing is a defect the user
called out). ONE COMMITTED FIXTURE PER CLASS (P1-1), each asserted to pass BYTE-IDENTICAL:
game title and its spelling variants, the title image exe name, console company names, the
console-name PHRASES (the exact phrases the old scrub_code.py LITERAL table denied,
scrub_code.py:24-35), the console codename (the old scrub_findings.py:25 pattern), character
names, switch names, contract ids, function names, file names, repo-relative paths, real
numbers, internal note prefixes (MAX-, CODEX-, SCOUT- style). Tests:
`t_scrub_allowed_content_passes` (parameterized over EVERY class; per-class names
`t_scrub_allowed_console_phrase_passes`, `t_scrub_allowed_console_codename_passes`,
`t_scrub_allowed_character_name_passes`, `t_scrub_allowed_note_prefix_passes`,
`t_scrub_allowed_repo_relative_path_passes`, `t_scrub_allowed_title_variant_passes`,
`t_scrub_allowed_title_exe_name_passes`, plus title/company/switch/contract/function/file/
number). `t_old_title_console_patterns_removed`: the loaded deny set is checked against a FROZEN
COMMITTED FIXTURE of the formerly-denied-now-allowed patterns (D P2-3:
tests/fixtures/old_denied_now_allowed.txt in coord-tool, captured ONCE from
tools/scrub_code.py LITERAL and tools/scrub_findings.py PATTERNS at their sha256 recorded in
the fixture header; the live tools are being edited under the relaxed policy, so reading
them at test time would let the reference SHRINK and the test pass trivially). None of the
frozen title/console/character/note-prefix patterns may appear in the new deny set, while
the kit/handle/email/path classes MUST be present. This fails if an implementer reuses the
old tables wholesale OR re-adds any frozen pattern, regardless of later edits to the live
tools. Must-pass: `t_new_deny_set_passes_frozen_allowed`. The over-neutralize
suite mutant is PARAMETERIZED over each allowed class (section 12): adding a deny pattern for
ANY one class must fail that class's must-pass fixture. The former title/company/character/
port-plan-marker deny classes are REMOVED; their must-fail tests are deleted, not weakened.

EXHAUSTIVE WALKER (P1-2, scoped by D P1-1; shared by pr-publish, the graveyard/release
commits and the C0 committed-tree scan; replaces the old crates/docs/apps + .rs/.md/.toml
walker):
1. Enumerate EVERY tracked file (git ls-files) of the proposed tree. No directory filter, no
   extension filter, no silent skip of any kind. Classify each path against the BASE
   INVENTORY MANIFEST (the pinned public base's git ls-tree -r -l: path, mode, blob sha,
   size, type class): ADDED (not in the base), MODIFIED (in the base, blob sha differs),
   UNCHANGED (in the base, sha matches).
2. ARTIFACT DENYLIST, scoped to ADDED files (D P1-1a): known-*.bin anywhere, *.exe, *.dll,
   *.pdb, *.zip, NEW *.bin, and the category globs (D P2-1): memory dumps *.dmp *.mdmp,
   recordings *.mp4 *.mkv *.avi *.mov and recording dirs (bvh-runs/, recordings/), save data
   (data-*/ save dirs, *.sav) => REFUSE (`t_pr_known_bin_refused` with an ADDED known-foo.bin
   fixture, `t_pr_artifact_denylist_refused` parameterized per category). A shipped base
   binary asset is GRANDFATHERED by the committed inventory (path + sha256 + size); at the
   verified base 7727368c6 the only entry is crates/victory-formats/src/bcpack-tables.bin
   (77982 B, blob 1e548501, binary: 32553 NUL bytes, not UTF-8 decodable; a shipped
   include-bytes source table, NOT a known-*.bin dump). A MODIFIED grandfathered asset (sha
   differs from the inventory) is REFUSED unless the inventory is updated by a reviewed
   design change (`t_pr_modified_grandfathered_bin_refused`). The HARD rule is known-*.bin
   and NEW binary artifacts, not every .bin the base already ships. The path convention
   aligns with the base's own asset policy (the .victory-root marker, docs/asset-policy.md
   and .githooks/pre-commit already refuse game-derived output below the tree root).
3. TEXT ALLOWLIST, scoped to ADDED files (D P1-1b): extension in the DECLARED TEXT ALLOWLIST
   (.rs .md .toml .json .cmd .txt .py .yml .yaml .html .css .js .ts .lean .csv .tsv .lock
   .ps1 .hlsl .svg) OR basename in the BASENAME ALLOWLIST (.gitignore, .gitattributes,
   .victory-root, LICENSE, .githooks/pre-commit; extensionless and dotfiles matched by
   BASENAME, because pathlib's .suffix of a dotfile is empty) => text, proceed to step 4.
   Anything else ADDED => REFUSE as unknown, naming the file
   (`t_pr_unknown_extension_refused`). The allowlist covers EVERY type the real base ships
   (verified inventory, section 26.5); extending it is a reviewed design change with its
   own test, never a silent pass. UNCHANGED base files of a non-text class pass by the
   grandfather inventory only.
4. ANY read failure => REFUSE, never skip (D P1-1 second sequence): UnicodeDecodeError
   (binary) AND OSError (deleted in the worktree, permission denied, dangling symlink,
   missing/unreadable tracked file) both REFUSE, naming the file
   (`t_pr_binary_artifact_refused` for an ADDED NUL-bearing file,
   `t_pr_unreadable_tracked_file_refused` for the OSError half). The old walker's silent
   UnicodeDecodeError AND OSError skip (scrub_code.py:56-57) is the exact defect this
   specification removes; catching OSError and continuing is a failing implementation.
5. File decodes => three-class deny scan on EVERY decodable file, ADDED or pre-existing
   (the whole-tree text scan is NOT scoped down, D P1-1a preserves the P1-2 goal); any hit
   => REFUSE. A .json or .cmd carrying a local path OUTSIDE the old walked dirs is caught
   (`t_scrub_walker_all_files`). PER-TYPE GUARANTEE (F4, COORD-C0-REVIEW-1): the deny-leak
   walk must-fail is PARAMETERIZED over EVERY text-allowlist extension AND basename (a superset
   of every text type the real base ships), so a walker that skips the deny scan for ANY one
   type is caught: `t_scrub_walker_every_text_type_deny_leak_refused`, coverage guard
   `t_walker_deny_leak_covers_base_types`. The reviewer's fifth mutant M5b (walker skips the
   .md deny scan) is a PERMANENT fixture (`walk_skip_md`); `t_walker_md_leak_fails_against_skip_md_stub`
   and `t_mutant_walker_skip_md_detected` prove the suite distinguishes it (pre-fix 220 OK survived).
6. SYMLINKS AND GITLINKS (D P2-6): a symlink (mode 120000) is scanned as its target text;
   REFUSE if the target is a local absolute path or points outside the tree
   (`t_pr_symlink_local_path_refused`, `t_pr_symlink_outside_tree_refused`, must-pass
   `t_pr_symlink_relative_inside_passes`). A submodule gitlink (mode 160000) has no blob to
   scan => REFUSE (`t_pr_gitlink_refused`). The verified base has neither (all modes
   100644/100755); the manifest records modes so a future base adding one is caught.
TEXT-DUMP ADMISSION (D P2-1, honest): an arbitrarily named TEXT-rendered dump (hex/JSON
named dump.txt) passes path/extension/decode and carries no deny literal; it is NOT
detectable by the three classes. That is U_Lim content, not a tool gate; the backstop is
the judge's independent diff read (CONDUCTOR step 6, already required). No automated
semantic dump test is claimed.
MUST-PASS, REAL-BASE FIXTURE (D P1-1d, replaces the synthetic-only guard):
`t_pr_base_tree_not_over_refused` runs the walker over the CAPTURED REAL PUBLIC BASE (the
private full-tree fixture at W\coord-private\base-fixture\<base-sha>\, regenerable from the
pinned base commit) and asserts EVERY tracked file is accepted byte-identical. Against the
REVISION-3 WALKER STUB this test FAILS (it refuses LICENSE, .githooks/pre-commit, both
Cargo.lock, the five .ps1, the .hlsl, both .svg, .victory-root and bcpack-tables.bin); that
is the named failing test that would have caught the over-refusal.
`t_pr_normal_patch_accepted` (must-pass): a normal patch (edit one .rs, add one .rs and one
.md) applied to the captured base passes the walker byte-identical, proving a normal patch
is accepted end to end. `t_base_inventory_manifest_current`: regenerating the manifest from
the pinned base reproduces the committed one; when the public base moves, the manifest and
grandfather inventory are regenerated as a reviewed change (the test fails on drift,
forcing the update). `t_pr_clean_tree_all_files_passes` is KEPT as an additional fast case,
its fixture now DERIVED from the real base type inventory (every real type represented at
real paths), NOT as the over-refusal guard (the synthetic-only version could not fail for
the real base's types). The fixture requirement is specified in section 26.5.

FIELD COVERAGE: one choke point `public_write(kind, fields)` (gh API AND git push, P2-1)
scrubs EVERY public string for the three classes. Any write outside it is a defect. EVERY
string field is scrubbed, not just the first (F3, COORD-C0-REVIEW-1): a clean FIRST string and
a deny leak in a LATER string must STILL be refused, through scrub_fields, stage AND
public_write (`t_scrub_multi_field_later_leak_refused`, parameterized over which later field
carries the leak; must-pass `t_scrub_multi_field_clean_passes_byte_identical`). The reviewer's
fifth mutant M5a (scrub refuses only the FIRST string field) is a PERMANENT fixture
(`FirstFieldOnlyEngine`); `t_mutant_first_field_only_detected` proves the suite distinguishes
it (pre-fix 220 OK survived). One must-fail case per field class:
| public field | must-fail test (a kit/personal/path leak or keyword in that field) |
|---|---|
| issue title / body | t_scrub_kit_marker_refused, t_scrub_local_path_refused (and per-class) |
| claim / renew / release / stand-down comment | t_scrub_field_claim_comment_refused |
| close comment + free-text --reason | t_scrub_field_close_reason_refused |
| close comment PUBLIC EVIDENCE field (P1-4) | t_scrub_field_close_evidence_refused (a raw local path injected into the public evidence rendering is refused); t_close_evidence_path_not_published (the rendered public bytes of a valid note-evidence close contain no local path) |
| expiry comment (P2-10) | t_scrub_field_expiry_comment_refused |
| approval record comment (P2-10) | t_scrub_field_approval_comment_refused |
| deps comment | t_deps_comment_server_authoritative, t_deps_comment_journal_bound (tool-written, scrubbed, journal-matched) |
| label value (fixed vocab only) | t_scrub_field_label_value_refused |
| PR title / body | t_scrub_field_pr_body_refused, t_pr_autoclose_keyword_refused |
| PR branch name / EVERY commit message | t_commit_message_denylist_refused (three classes, REFUSE not rewrite), t_commit_autoclose_keyword_refused (closing keyword, P1-3) |
| release-merge FULL commit range (P1-3) | t_release_merge_keyword_range_scan (a keyword in a NON-HEAD commit of the range refuses the merge) |
| link-pr URL | t_scrub_field_linkpr_url_refused |
| graveyard doc commit / any git push tree + messages (P2-1) | t_graveyard_commit_scrub_refused |

REFERENCE ALLOWLIST (an ALLOWLIST control serving the UNCHANGED upstream prohibition, NOT a
content-neutralization class): only Marsietiss/Mangrove URLs and local `#N` references are
allowed; a foreign owner/repo token, a non-allowlisted URL host, or a cross-repo reference
that would notify another repo is refused. `link-pr` parses owner/repo from the URL and
refuses anything else. `--rests-on` requires a local `#N` that resolves to an existing
COORD-PREFIXED issue with a journal publish event (P1-12, section 16); a bare foreign number
is refused (`t_rests_on_bare_foreign_number_refused`); a number resolving to a NON-COORD local
issue (a user bug report) is refused even though it resolves
(`t_rests_on_non_coord_issue_refused`). Game titles and company names are allowed in text; a
foreign REPO reference is refused because it notifies a repo outside the allowlist (the
upstream prohibition), not because of its content words. The detector refuses repo TOKENS,
not company words: a bare company name that is also a GitHub owner passes
(`t_allowlist_bare_company_word_passes`, P2-9), and our own full owner/repo#N in body text
passes (`t_allowlist_own_full_ref_passes`, P2-9).
OWN BRANCH NAMESPACE (F5, COORD-C0-REVIEW-1): the tool's own branch names `coord/integration`
(the PR target) and `coord/<n>` (per-issue branches, section 9) are BRANCH tokens, not foreign
repo references, and MUST pass reference_scan in our own PR bodies/titles at C3+. The pre-fix
`_REPO_DIRS` heuristic lacked `coord`, so it over-refused them as foreign repo tokens (would
block the tool's own PRs). Fix: recognize `coord/integration` and `coord/<digits>` as own
namespace (`_is_own_coord_branch`); a `coord/<other>` token that is not a known branch form
stays refused (conservative). Must-pass `t_reference_own_coord_branch_passes`; must-fail
`t_reference_foreign_token_still_refused` (a genuinely foreign token is STILL refused, the fix
does not open the allowlist) and `t_reference_coord_non_branch_refused`; the pre-fix stub
`reference_scan_rev1` FAILS the must-pass.
OPEN POLICY QUESTION (U_Lim, for the judge/user, NOT changed by C0-FIX-1): reference_scan
refuses EVERY non-github URL host (e.g. a neutral public paper/write-up citation that carries
no personal/kit/path data). The design allows only Marsietiss/Mangrove URLs and local #N, so
this is intended-by-design, but it over-refuses ordinary public citations. Whether to widen the
URL allowlist for neutral citation hosts is a USER POLICY decision, left open; the allowlist
policy on non-github hosts is UNCHANGED here.
Named tests: `t_foreign_repo_target_refused`, `t_allowlisted_target_passes`,
`t_linkpr_foreign_url_refused`, `t_linkpr_allowlisted_url_passes`,
`t_body_foreign_repo_ref_refused`, `t_local_issue_ref_passes`,
`t_rests_on_coord_issue_passes`, `t_reference_own_coord_branch_passes`,
`t_reference_foreign_token_still_refused`.

## 8. Authority: I_Lim, honestly labelled, detectable vs enforced stated precisely
The contract map row for "only the judge closes" is **I_Lim**, NOT KEPT-as-permission. One
shared OS user and one shared gh account mean a tool-level flag is not a security boundary.
Revision 3 states EVERY residual the second refute found, and withdraws the overclaims.

Mechanisms:
- Agents hold NO public write credential of their own. All tool public writes go through the
  judge's flush via public_write. The write credential is entered interactively
  (request_secret). WITHDRAWN: "never stored in env, file or repo" as an absolute claim
  (round 3). WITHDRAWN (D P1-5): "secretRef preferred where the harness supports it for a
  Python CLI" as the likely path, and "cleanup on error paths" as an unbounded claim.
  REPLACEMENT: secretRef is a T3-TOOL delivery (the harness injects it into a tool call); an
  external Python CLI cannot dereference it. FILE delivery is the EXPECTED path for coord.py
  (or agent-mediated stdin); whether any other CLI-readable in-memory path exists on this
  harness is U_Lim until the C3 probe. The tool never persists a credential; the delivery
  creates a transient file readable by any same-OS-user process during the window:
  restrictive ACL (excludes OTHER OS users, NOT same-user agents, stated honestly),
  immediate deletion after read, cleanup by try/finally + atexit on GRACEFUL error paths
  (exception, timeout, partial flush) PLUS a STARTUP SWEEP of stale delivery files (age
  threshold) for the hard-kill case, INVOKED at `cli.main` startup before any read (F2,
  COORD-C0-REVIEW-1: pre-fix the sweep was implemented and tested but never wired into the
  CLI startup path, so the recovery was inert in the shipped tool; now wired, with the
  CLI-level `t_cli_startup_sweep_wired` that fails if the call is removed). A HARD kill
  (TerminateProcess, power loss) runs NO cleanup; the file persists until the next startup
  sweep; that window is I_Lim, stated.
  Harness one-use deletion semantics are UNKNOWN (U_Lim until the C3 probe).
  `t_secret_delivery_cleanup` is BOUNDED to the graceful paths it enumerates and explicitly
  EXCLUDES hard kill; `t_secret_delivery_startup_sweep` tests the hard-kill recovery (a
  stale delivery file left by a simulated hard kill is removed at next startup before any
  read); must-pass `t_secret_delivery_file_read_and_deleted`. If BOTH the write credential
  and the signing key are compromised in the window, a forged marker passes SIGNATURE
  verification; that forgery is UNDETECTABLE by signature alone. The real backstop is the
  JOURNAL-LESS WRITE AUDIT: every public close, label change or PR link without a matching
  journal event is flagged regardless of marker validity
  (`t_audit_close_without_journal_event_flagged`), plus the judge's attention and the board
  cross-check. A determined same-user attacker can also forge journal entries AND the
  drafts/approval manifest/attestation (coord-private is agent-WRITABLE, D P2-4: the
  forgeable list is deny lists, journal, outbox, sources, DRAFTS, APPROVAL MANIFEST,
  ATTESTATION; an attacker can edit the draft, recompute the manifest hash and forge the
  attestation; the byte binding detects CASUAL drift, not determined forgery); that
  residual is procedural I_Lim, not enforced, and is stated, not hidden.
- Setup step (C3 precondition, needs user action): reconfigure the shared gh auth so agents
  hold a READ-ONLY credential (a fine-grained read-only PAT, or gh auth scoped to read).
  SCOPE, PRECISELY (P1-8/P1-9): after reconfiguration a direct agent write with the agent's
  OWN gh credential fails at GitHub. This does NOT cover a stolen judge credential, and does
  NOT cover the T3 harness GitHub connection. Until reconfiguration the gh boundary is
  procedural and detectable; this is U_Lim until the user performs it.
- T3 HARNESS WRITE PATH (P1-9, named explicitly): link_pull_request, link_pull_requests,
  watch_pull_request, unlink_pull_request, unlink_pull_requests, link_issue, create_issue,
  comment_on_issue, set_issue_state and write_pull_request_guides are AGENT-INVOKABLE public
  write paths using the harness's GitHub connection. The gh read-only reconfiguration does
  not make them read-only. Policy: agents must not call any public-write T3 tool during coord
  work; the judge alone calls them by convention, using only tool-validated URLs, and records
  the journal event. Audit cross-checks every server cross-reference/PR link event against a
  journal link-pr event and flags an unjournaled link
  (`t_audit_pr_link_without_journal_event_flagged`). Disabling agent T3 write tools during
  coord work is a harness-config option for the USER to decide. This is I_Lim procedural;
  the tool cannot revoke harness tools, and no enforcement is claimed.
- T3 PER-TOOL AUDIT BACKSTOP (D P1-3, precise, not blanket):
  | T3 write | GitHub-observable? | audit backstop |
  |---|---|---|
  | create_issue | yes (issue existence) | every coord-prefixed issue reconciled against a journal publish event (t_audit_coord_issue_without_publish_event_flagged) |
  | comment_on_issue | yes (comments list) | BOTH-direction comment reconciliation: a live coord-structured comment with no journal event is flagged (t_audit_comment_without_journal_event_flagged); winner resolution is nonce-filtered so a forged claim cannot win (t_audit_forged_claim_without_journal_ignored) |
  | set_issue_state | yes (timeline closed/reopened + state) | closes/label changes without a journal event flagged (t_audit_close_without_journal_event_flagged) |
  | link_pull_request(s), link_issue, write_pull_request_guides | UNKNOWN (U_Lim until C1/C3 probe) | cross-reference/PR link audit where observable (t_audit_pr_link_without_journal_event_flagged); visibility probed before reliance |
  | watch_pull_request, unwatch_pull_request | NO (subscription writes, not timeline events) | NO backstop; judge-only convention ONLY, I_Lim stated per tool |
  The claim/renew/release/stand-down/deps comments are ALL covered by the both-direction
  reconciliation, not only deps (deps were journal-bound in revision 3; claims were not,
  the gap D P1-3 closed).
- The judge signs each close with an interactive signing key. The final comment carries a
  close marker:
  `coord-close v1 issue=<n> state=<s> class=<c> reason-sha256=<h> evidence-sha256=<h2> event=<uuid> judge=<id> sig=<HMAC(key, canonical)>`.
  The canonical binds issue number, state, reason hash, the PRIVATE evidence resolution hash
  (P1-4) and the JOURNAL EVENT UUID (P2-2). A marker copied from another issue fails binding
  (`t_close_marker_binding`); a marker REPLAYED on the same issue after a reopen references
  an event whose state/sequence does not match the new close, and audit verifies the event
  exists in the journal and matches (`t_close_marker_replay_refused`, must-pass
  `t_close_marker_fresh_event_passes`).
- `audit` flags every closed issue without a valid marker OR without a journal event, every
  label change without a matching journal event, every PR link without a journal link-pr
  event, and every lease/deps comment whose `updated_at` differs from `created_at` (edited),
  plus journal claim events with no live server comment (deleted, P2-3). Agents can check
  marker presence and binding; only the judge (with the key) verifies the signature. A forged
  well-formed marker with a wrong signature passes agent-level audit but fails judge audit;
  a stolen-key forgery passes signature verification but fails the journal-less write audit
  UNLESS the journal is also forged (the stated same-user residual). Detection latency is the
  next judge audit.

DETECTABLE vs ENFORCED (honest summary):
| control | status |
|---|---|
| tool predicates (close secret, scrub, allowlist, leases, deps, seals) | ENFORCED inside the tool (tests named) |
| agent's own gh credential read-only | ENFORCED at GitHub AFTER the user's reconfiguration (U_Lim until done) |
| judge-only T3 calls, judge-only flush, ideas-only curation, override attestation read | PROCEDURAL convention + audit detection (I_Lim) |
| transient delivery-file window, agent-writable coord-private/journal, stolen-credential writes | RESIDUAL, detectable by journal-less write audit only while the journal is intact; a determined same-user attacker defeats detection (I_Lim, stated) |
| marker signature | ENFORCED cryptographically given an uncompromised key; key compromise in the window is the residual above |

Named tests: `t_close_without_judge_secret_refused`, `t_close_judge_flag_alone_refused`
(the --judge flag without the secret is refused, killing the mock-of-authority),
`t_close_with_judge_secret_passes`, `t_close_marker_binding`, `t_close_marker_replay_refused`,
`t_close_marker_fresh_event_passes`, `t_audit_close_without_marker_flagged`,
`t_audit_close_without_journal_event_flagged`, `t_audit_edited_lease_flagged`,
`t_audit_deleted_claim_flagged`, `t_audit_pr_link_without_journal_event_flagged`,
`t_secret_delivery_cleanup`, `t_agent_no_write_path` (REWRITTEN, P2-4: enumerates the ACTUAL
CLI surface by argparse introspection, asserting every mutating subcommand requires the judge
secret and the --post path; a future write subcommand that skips the gate is caught, not a
hardcoded list), `t_agent_public_push_refused`.

## 9. PR pathway: agents never push public; the judge publishes; exhaustive scan
- Agents work in PRIVATE worktrees/branches and hand back a patch or private branch. They
  never push to the public repo. The tool exposes no push subcommand to agents
  (`t_agent_public_push_refused`).
- The judge runs `pr-publish`: applies the patch to a CLEAN public base (the pinned public
  default-branch tip), runs the EXHAUSTIVE whole-tree scan (section 7 walker: every tracked
  file; ADDED-scoped artifact denylist, unknown-extension refusal and binary refusal;
  grandfather inventory for shipped base assets; ANY read error refused; three-class text
  scan on ALL decodable files; NO silent skip), and scans EVERY commit message for the three
  deny classes AND the closing-keyword regex (short, COLON, cross-repo and full-URL incl
  www.github.com forms, F1). The gate REFUSES, never
  rewrites (revision 2's "rewrite commit messages" is REPLACED: a deny hit or keyword is
  refused, the judge amends the message on the PRIVATE branch and re-runs pr-publish; the
  public bytes are always the approved bytes). Game titles, company names, switch names,
  contract ids, function names, file names and real numbers in the diff and messages are
  ALLOWED and pass byte-identical. Pushes a `coord/<n>` branch through public_write, opens a PR.
- The PR head is a branch on the PUBLIC repo pushed by the judge. The private-fork-as-head
  policy question is moot; we do not rely on it.
- PR bodies and titles NEVER contain closing keywords. The gate refuses
  `(close[sd]?|fix(e[sd])?|resolve[sd]?)\s*:?\s*#\d+`, the cross-repo `owner/repo#N` form,
  and the full-URL form `https?://(www\.)?github.com/owner/repo/issues/N` in any PR title/body,
  any tool-written comment, AND EVERY COMMIT MESSAGE (P1-3:
  `t_pr_autoclose_keyword_refused`, `t_commit_autoclose_keyword_refused`). The separator allows
  an OPTIONAL COLON and surrounding whitespace (F1, COORD-C0-REVIEW-1): the colon idiom
  "Closes: #12" / "fixed: #12" and the `www.github.com` host form are caught
  (`t_commit_autoclose_keyword_colon_refused`, `t_commit_autoclose_keyword_www_url_refused`,
  range-level `t_release_merge_keyword_colon_range_refused`,
  `t_release_merge_keyword_www_url_refused`, `t_release_merge_colon_keyword_in_merge_message_refused`;
  must-pass `t_commit_clean_colon_task_passes` proves a NON-keyword colon "Task: #12" does not
  hit; the pre-fix gate stub `keyword_hit_rev1` FAILS these). Over-refusal of a commit message
  is acceptable (the fix is a private amend); the exact platform auto-close semantics for the
  colon/www forms stay U_Lim until the C5 live probe, but the conservative gate refuses them
  regardless. Issues are referenced as plain `Task: #N`, which renders a link without auto-closing.
- PRs target `coord/integration`, never the default branch (`t_pr_targets_integration`).
  Only the judge merges, after the batch exe is built and judged, and a merge counts as a
  public push (user OK + scrub). Nothing reaches the default branch except a release.
- RELEASE-MERGE RANGE SCAN (P1-3, the round-1 A P0-4 residual): a closing keyword in a commit
  message on coord/integration does not auto-close today (auto-close fires on the DEFAULT
  branch), but a later release merge carries that commit to default and can auto-close the
  issue with no class, no reason, no marker, no dependency check. Therefore `release-merge`
  scans the FULL commit range (every commit in rev-list default..coord/integration, NOT just
  the head, plus the merge commit message it creates) for keywords and deny literals before
  anything reaches default; any hit refuses the whole merge. The named test that catches a
  keyword buried in a NON-HEAD commit is `t_release_merge_keyword_range_scan` (fixture: a
  three-commit range, head clean, middle commit "closes #12"; the scan must refuse).
  Must-pass: `t_release_merge_clean_range_passes`. EDGES (D P2-2): the keyword regex covers
  the FULL-URL form as well as the short form in commit messages
  (`t_release_merge_keyword_full_url_refused`); `merge <n>` scans its OWN resulting
  merge/squash commit message BEFORE creating it (a GitHub squash compose creates a new
  message after pr-publish scanned the originals; the release range scan is the backstop,
  `t_merge_result_message_scanned`); a REVERT commit quoting a keyword subject still hits
  and is refused, reverting does NOT clear the hit, the fix is a private history rewrite
  (`t_release_merge_revert_quoted_keyword_refused`); the scan PINS the exact merge sha and
  pushes exactly it, refusing if the branch moved between scan and push (TOCTOU,
  `t_release_merge_sha_pin_refused_on_move`, must-pass `t_release_merge_sha_pin_passes`).
  The precise platform semantics (auto-close on a keyword commit arriving on default via a
  later merge) are a platform fact to verify at the C5 live probe, U_Lim until then; the
  gate fix is needed regardless. The range-scan CORE is KEPT unchanged (refute D could not
  break it: non-head caught, already-landed excluded, merge message scannable pre-create).
- The PR diff is verified by the judge's independent read (CONDUCTOR step 6); the tool
  requires a `Switch:` line in a code task's acceptance and a default-off declaration. Semantic
  verification of "off = byte-identical" is the judge's diff read, I_Lim, not a tool proof.

## 10. Tool home (answers refute B P0-4, unchanged)
The tool lives in `W\coord-tool\`, a NEW local git repo created with `git init` and NO remote
ever configured. C0..C5 are one commit each THERE, not in W (not a repo) and not in the public
repo (which would publish the kit-text and personal-data deny lists and their violating
fixtures). Deny lists and real violating fixtures live in `W\coord-private\` outside every
repo and are loaded by path. The committed repo carries only synthetic violating-fixtures and
allowed-content fixtures. The C0 tree-scan test asserts no deny literal is committed, USING
THE EXHAUSTIVE WALKER (section 7, P1-2: the tool repo's own scan must not silently skip
binaries or unknown extensions either). BASE-CLEAN GAP GUARD (F6, COORD-C0-REVIEW-1): the deny
lists are scoped BASE-CLEAN (patterns already public on the base are excluded so the real-base
must-pass stays green), so the walker's deny scan does NOT catch those excluded patterns in the
tool's OWN committed tree. A separate hygiene test `t_committed_tree_no_real_handles` reads the
EXCLUDED patterns from the private base-content-findings at runtime (never committed) and
asserts NO committed file carries any real handle or generic local-user path. The pre-fix tree
FAILED this (a real donor handle sat in a test fixture); the fix uses a SYNTHETIC foreign repo
token. No secret is persisted by the tool; the judge
credential and signing key are interactive only, with the delivery-window residual stated
honestly in section 8 (P1-8).

## 11. Label bootstrap and transport (answers refute B P1-5, P1-3)
- C3 precondition: an idempotent label-create step, one REST call per label via `gh api`
  (chosen over `gh issue edit --add-label` for determinism; the missing-label behavior of each
  is U_Lim until the C3 probe). Fixed vocabulary with descriptions. `t_label_bootstrap_idempotent`,
  `t_label_missing_one_error_zero_partial` (label absent => one clear error, zero partial writes),
  positive control after creation.
- Write order: the lease is the COMMENT (posted first); labels are derived/cosmetic. Every
  multi-step write has an idempotent repair step. Audit detects half states: a coord-prefixed
  issue without a label, a claim comment without a label, a label without a claim comment,
  AND "two or more live nonce-matched claim comments with no winner event THAT MATCHES THE
  SERVER" (P1-7, WIDENED D P1-2: the "no stand-down" conjunct is dropped; a stand-down
  without a winner is a half-state; a forged winner does not match the server; deterministic
  IDEMPOTENT repair in section 6.9). `t_halfstate_claim_repair`,
  `t_halfstate_issue_label_repair`, `t_halfstate_two_claims_repair`,
  `t_halfstate_standdown_no_winner_repair`, `t_halfstate_repair_idempotent`,
  `t_failure_injection_each_call_index` (fake transport fails at call 1, 2, 3 AND after the
  stand-down post; repair checked at every crash point).
- NEVER cache mutable reads (issue, label, comment GET always fresh); cache only immutable
  values. A cached "unclaimed" GET is exactly how the lease race dies; `t_no_cache_mutable_reads`.

## 12. The nine-row control table (must-fail, must-pass, caught mutant), extended
Each control has a named must-fail test AND a named must-pass positive counterpart. EVERY
must-pass asserts the STAGED BYTES (the exact structured comment text, the journal event
fields, the outbox request content), not only the predicate verdict (P2-8), so an engine that
allows but does not record is caught. A gate stuck closed, stuck open, over-neutralizing, or
allowing-without-recording is caught by the suite mutants below.
| # | control | MUST-FAIL case (test) | MUST-PASS case (test) | caught mutant |
|---|---|---|---|---|
| 1 | second claim on a live lease refused; exactly one winner; proceed only on the winner event; winner matches server evidence; forged/unjournaled claims cannot win | t_claim_second_live_refused, t_flush_crash_before_winner_no_agent_proceeds, t_agent_proceeds_requires_winner_event, t_outbox_tamper_refused, t_audit_winner_event_without_server_evidence_flagged, t_halfstate_standdown_no_winner_repair, t_audit_forged_claim_without_journal_ignored, t_flush_concurrent_serialized | t_claim_first_open_passes, t_flush_winner_event_recorded, t_outbox_untampered_passes, t_audit_winner_matches_server_passes, t_claim_nonce_journal_matched_wins, t_halfstate_repair_idempotent | lease predicate constant-true caught by must-pass; constant-false caught by must-fail; race caught by t_claim_two_clients_interleaved; crash-before-winner caught by t_flush_crash_before_winner_no_agent_proceeds; post-stand-down crash caught by t_halfstate_standdown_no_winner_repair; forged winner caught by t_audit_winner_event_without_server_evidence_flagged; unjournaled T3 claim caught by t_audit_forged_claim_without_journal_ignored; tampered request caught by t_outbox_tamper_refused; concurrent flush caught by t_flush_concurrent_serialized |
| 2 | expired lease reclaimable; edited/deleted claims cannot move the win | t_claim_second_live_refused (live not reclaimable), t_edited_expiry_comment_ignored, t_audit_deleted_claim_flagged | t_expired_lease_reclaimable | expiry from local clock / edited text caught by t_expiry_server_clock_boundary + t_edited_expiry_comment_ignored; deleted-claim blindness caught by t_audit_deleted_claim_flagged |
| 3 | close without judge secret refused; marker binds and cannot replay | t_close_without_judge_secret_refused, t_close_judge_flag_alone_refused, t_close_marker_replay_refused, t_audit_close_without_journal_event_flagged | t_close_with_judge_secret_passes, t_close_marker_fresh_event_passes | flag-only authority caught by t_close_judge_flag_alone_refused; replay caught by t_close_marker_replay_refused; journal-less forged close caught by t_audit_close_without_journal_event_flagged |
| 4 | unscrubbed draft refused (kit/personal/path) in EVERY field incl. commit messages, tree, evidence rendering; allowed content passes byte-identical in EVERY class; walker does NOT over-refuse the real public base | t_scrub_kit_marker_refused, t_scrub_handle_refused, t_scrub_email_refused, t_scrub_local_path_refused, t_scrub_field_close_evidence_refused, t_scrub_field_expiry_comment_refused, t_scrub_field_approval_comment_refused, t_commit_message_denylist_refused, t_commit_autoclose_keyword_refused, t_release_merge_keyword_range_scan, t_release_merge_keyword_full_url_refused, t_release_merge_revert_quoted_keyword_refused, t_release_merge_sha_pin_refused_on_move, t_pr_binary_artifact_refused (ADDED), t_pr_known_bin_refused (ADDED), t_pr_unknown_extension_refused (ADDED), t_pr_modified_grandfathered_bin_refused, t_pr_unreadable_tracked_file_refused, t_pr_symlink_local_path_refused, t_pr_symlink_outside_tree_refused, t_pr_gitlink_refused, t_scrub_walker_all_files, t_graveyard_commit_scrub_refused, t_old_title_console_patterns_removed (frozen fixture) | t_scrub_clean_curated_passes, t_scrub_allowed_content_passes (parameterized over EVERY allowed class), t_scrub_no_rewrite_approved_equals_posted, t_pr_base_tree_not_over_refused (REAL-BASE fixture, the over-refusal guard; FAILS against the revision-3 walker stub), t_pr_normal_patch_accepted, t_base_inventory_manifest_current, t_pr_clean_tree_all_files_passes (additional, fixture derived from the real inventory, not the guard), t_release_merge_clean_range_passes, t_close_h_lim_note_evidence_passes, t_close_evidence_path_not_published, t_new_deny_set_passes_frozen_allowed | rewriter caught by no-rewrite test; missing kit pattern caught by t_scrub_kit_marker_refused; OVER-NEUTRALIZER parameterized per allowed class caught by that class's fixture; old-table reuse caught by t_old_title_console_patterns_removed against the FROZEN fixture (live-tool edits cannot shrink it); silent binary/extension/OSError skip caught by t_pr_binary_artifact_refused + t_pr_unknown_extension_refused + t_pr_unreadable_tracked_file_refused + t_scrub_walker_all_files; REAL-BASE over-refusal caught by t_pr_base_tree_not_over_refused; non-head keyword caught by t_release_merge_keyword_range_scan; full-URL/revert/TOCTOU edges caught by their named tests |
| 5 | checked with unchecked dep refused; deps server-authoritative and journal-bound; rests-on coord-namespaced | t_checked_unchecked_dep_refused, t_body_edit_does_not_remove_dep, t_deps_comment_journal_bound, t_rests_on_non_coord_issue_refused | t_checked_all_deps_checked_passes, t_rests_on_coord_issue_passes | deps parsed from editable body caught by t_body_edit_does_not_remove_dep; fake deps block in a release note caught by t_deps_comment_journal_bound; numbering collision caught by t_rests_on_non_coord_issue_refused |
| 6 | foreign repo target OR notifying text reference refused; company words and own-repo refs pass | t_foreign_repo_target_refused, t_linkpr_foreign_url_refused, t_body_foreign_repo_ref_refused | t_allowlisted_target_passes, t_local_issue_ref_passes, t_allowlist_bare_company_word_passes, t_allowlist_own_full_ref_passes | target-only allowlist caught by link-pr URL + body owner/repo tests; company-word over-refusal caught by t_allowlist_bare_company_word_passes |
| 7 | graveyard close without reason/class refused | t_graveyard_no_reason_refused, t_graveyard_no_class_refused, t_graveyard_empty_reason_refused | t_graveyard_complete_passes | presence-only flag caught by t_graveyard_empty_reason_refused |
| 8 | H_Lim without resolvable evidence refused; impossibility wording with non-H_Lim refused; evidence resolution private, public rendering safe | t_h_lim_unresolvable_evidence_refused, t_impossibility_wording_non_h_lim_refused, t_close_evidence_path_not_published | t_h_lim_ledger_evidence_passes, t_close_h_lim_note_evidence_passes | free-text evidence accepted caught by t_h_lim_unresolvable_evidence_refused; local-path leak OR deadlock in the public evidence field caught by t_close_evidence_path_not_published + t_close_h_lim_note_evidence_passes |
| 9 | agent cannot hold a measure task | t_agent_claim_measure_refused, t_publish_without_kind_lane_refused | t_judge_measure_passes, t_agent_code_claim_passes | optional lane caught by t_publish_without_kind_lane_refused |

SUITE MUTANTS (the three original directions, extended; refute B P0-3, the user's
over-neutralization defect, and refute C P2-8):
- `t_mutant_always_refuse_detected`: replace every gate with `refuse`; at least one MUST-PASS
  row fails (e.g. t_claim_first_open_passes, t_scrub_clean_curated_passes).
- `t_mutant_always_allow_detected`: replace every gate with `allow`; at least one MUST-FAIL
  row fails (e.g. t_scrub_kit_marker_refused, t_close_without_judge_secret_refused).
- `t_mutant_over_neutralize_detected`: PARAMETERIZED over EVERY allowed class (P1-1): for
  each class, add a deny pattern for that class (a game title, a spelling variant, the title
  exe name, a console-name phrase, the console codename, a character name, a company name, a
  switch name, a contract id, a function name, a file name, a repo-relative path, a note
  prefix, a real number); that class's must-pass fixture FAILS. A mutant over any ONE class
  is caught, not just the original three.
- `t_mutant_allow_without_record_detected` (NEW, P2-8): replace the engine with one that
  returns allow but writes no journal/outbox record; the must-pass STAGED-BYTE assertions
  fail. This makes the "passes for the wrong reason" objection executable.
A suite that cannot distinguish "refuses the bad case" from "refuses everything" from
"refuses too much" from "allows without recording" proves nothing; these four mutants make
the distinctions executable.

Evidence semantics (control 8, refute B P1-7, rendering fix P1-4): `--class H_Lim` requires
`--evidence` resolving to a ledger row id (tools/ledger.py) or a note path:line that EXISTS
and contains a measurement or contract citation; the tool checks existence and pattern
PRIVATELY; the PUBLIC close comment carries only kind (measured|code), verification level and
a public-safe id (ledger row id or note basename, never a local path); the full resolution is
journal-recorded and its sha256 bound into the marker. The judge reads sufficiency (semantic
sufficiency is U_Lim). Impossibility wording (impossible, cannot be done, dead end, never
possible) with a non-H_Lim class is refused. `checked` requires an `Evidence: measured|code`
line plus the verification level in the close comment; a code reading is at most L1-L4 and is
never sold as a verified implementation (`t_checked_requires_evidence_line`). This answers
refute A P1-8 and closes the P1-4 deadlock/leak: an H_Lim close citing a local note now
PASSES (resolution private) and the public bytes contain no local path.

## 13. Per-batch user approval artifact (answers refute A P1-10, B P1-1; override path P1-10, multi-draft P2-6)
The user gate is PER BATCH, always, not one-shot. Dry-run writes the draft files and a
manifest with a PER-DRAFT sha256 plus a batch-set hash (the hash of the per-draft hashes).
`--post` requires `--approved <manifest>` and `--draft <path>` whose sha256 matches the EXACT
bytes that would be posted; it refuses when the draft changed after approval
(`t_post_stale_draft_hash_refused`) or when no approval exists (`t_post_without_approval_refused`).
MULTI-DRAFT SEMANTICS (P2-6, stated): flush checks EACH request's draft hash individually. A
changed draft is refused INDIVIDUALLY; the unchanged drafts of the batch may post (their bytes
are exactly what was approved). ADDING or REMOVING a draft changes the batch-set hash and
invalidates the whole batch approval (`t_batch_draft_set_changed_refused`). Tests:
`t_batch_one_draft_changed_refused` (changed draft refused, others post), must-pass
`t_batch_all_unchanged_passes`.
APPROVAL CONTENT (REWRITTEN, D P1-4): the approval record accepts EITHER (a) a recorded user
REPLY to the draft sent with send_to_user, OR (b) a JUDGE ATTESTATION under a CITED, IN-SCOPE,
IN-WINDOW asleep-override declaration. The attestation is I_Lim (the tool cannot prove the
judge read it) and is NOT a universal bypass:
- CITATION: the attestation must cite the SPECIFIC user sleep declaration VERBATIM (quote +
  its location + sha256 of the recorded decision text) from the recorded-user-decisions
  registry (W\coord-private\decisions\, appended only from user-authored text the judge
  transcribes verbatim with its source location). The tool checks the citation EXISTS and
  MATCHES a recorded decision; a judge-set override FLAG alone is refused
  (`t_approval_attestation_without_citation_refused`). This makes the check non-tautological:
  it binds to a cited, hashed, scope-parsed USER decision, not to a flag the judge sets.
  (Same-user residual: the judge can forge the registry itself; that is the stated I_Lim
  journal-forgery residual, section 8, not a new claim of enforcement.)
- SCOPE: the DEFINITION is MAX-MORNING.md line 31 (USER 04:42): the override covers internal
  oversight decisions, gates stay, and EXPLICITLY NOT "Mangrove push, release, deletes of
  possible only copies, settings, root moves". The 08:2x re-affirmation does not widen it.
  Therefore pr-publish's branch push and release-merge ALWAYS require a live user OK or a
  specific recorded declaration that EXPLICITLY grants push (e.g. line 51, 12-01 10:3x
  "push when you neeed to"); a generic override attestation is REFUSED for them
  (`t_approval_attestation_push_release_refused`, `t_approval_attestation_out_of_scope_refused`).
  Push/release authorization is per-declaration EXPLICIT, not blanket.
- ISSUE-POST SCOPE (U_Lim until C2): coord issue-content posts are a NEW public surface the
  04:42 decision did not name. Until the user CONFIRMS at C2 that the override extends to
  coord issue posts, the attestation path for issue content is DISABLED (fail-closed) and
  every issue-content batch requires a recorded user reply. After confirmation, an
  issue-content attestation must cite a declaration whose scope covers it
  (`t_approval_attestation_under_cited_declaration_passes` is the must-pass, enabled only
  after the C2 confirmation is recorded).
- WINDOW: the declaration records the asleep window (start = the user says going to sleep;
  end = the user's next awake message). The attestation timestamp must fall INSIDE the
  recorded window; an attestation outside it is refused and flagged
  (`t_approval_attestation_outside_asleep_window_flagged`). At 23:0x-23:4x the user was
  AWAKE (giving instructions); an attestation then is outside any asleep window.
Must-pass: `t_approval_user_reply_passes` (always available),
`t_release_merge_explicit_push_declaration_passes` (a specific per-night push grant cited
verbatim satisfies the push OK). The byte binding and the per-batch requirement are identical
on every path; t_post_stale_draft_hash_refused applies to all. Audit LISTS every
override-approved batch for retroactive user review when the user wakes, INCLUDING
attestations whose citation is absent, out of scope or outside the window; the user can
object, and edit-after-post is not a rescue (the judge's read is the control, stated
honestly). The revision-3 claim "so the override cannot become a universal bypass" was
OVERCLAIMED (the no-override check was a tautology and the scope was uncited); it is
WITHDRAWN and replaced by the citation/scope/window checks above (section 26.4).
The approval is recorded as the first comment on the issue (approval id + batch hash +
override flag if used, scrubbed; `t_scrub_field_approval_comment_refused`,
`t_approval_recorded_first_comment`). "The user saw it" cannot be proven by the tool (I_Lim);
the artifact binds the BYTES, not the attention. This is the real control for the semantic
ideas-only curation class (U_Lim) that the three-class literal gate does not judge (P1-11).

## 14. Journal, board sync, precedence (answers refute A P1-5; id redesign P1-5; seals P1-6)
- EVENT ID REDESIGN (P1-5, WITHDRAWN: the revision-2 id coord#<n>:<state>:<server-ts> written
  pre-post is unbuildable, the server-ts does not exist before the post). REPLACEMENT:
  at STAGING the tool writes a journal event with id `coord#<n>:<state>:<local-uuid>` (uuid4
  generated locally), status=staged, the request sha256 seal, and the draft sha256 for a
  publish. The id is constructible pre-post. AFTER the post returns, flush appends a
  reconciliation record for the SAME uuid with status=posted, the server created_at and the
  comment id. Board dedup keys on the UUID. The claim comment's nonce is the same uuid, so a
  crash AFTER the post but BEFORE reconciliation is repaired by a retry that GETs the comments
  for the nonce and reconciles WITHOUT re-posting (`t_flush_retry_no_double_post`).
- `t_journal_before_post` REWRITTEN to test the real thing: against a fake transport that
  records call order, it asserts (a) a journal record with the local uuid exists BEFORE the
  transport POST call, (b) the server-ts field is ABSENT pre-post, (c) after the post returns,
  the reconciliation record fills server-ts and comment id. No mock of the server-ts is
  needed or allowed. Must-pass counterparts: `t_journal_reconcile_after_post`,
  `t_board_idempotent_retry` (a crash between post and board append, then a board-sync re-run,
  yields exactly one line, deduped by uuid), `t_board_ascii_escape`.
- SEALS (P1-6): the staging journal event records the sha256 of the EXACT request bytes (and
  of the curated source at curation). Flush recomputes and verifies before posting; a mismatch
  refuses and flags (`t_outbox_tamper_refused`, must-pass `t_outbox_untampered_passes`). The
  worktree-collision check re-runs at flush against the live registry
  (`t_flush_rechecks_worktree_collision`). HONEST RESIDUAL: coord-private (outbox, journal,
  sources) is agent-WRITABLE on the shared OS user, not just readable. The seal detects casual
  tamper and cross-agent accidents; a determined same-user attacker can edit the request AND
  the seal AND the journal. The seal is NOT a security boundary; that residual is I_Lim and
  the backstop is the judge's attention plus the board cross-check (section 8).
- The board line is ASCII-escaped and newlines collapsed (the legacy WORKBOARD encoding);
  board-sync PRINTS by default (existing convention, README-testing.md:21-22). Direct append
  only with `--post --board-write` after the user approves a direct writer at C4. board-sync
  is judge-only and is the ONLY writer of coord board lines. Session prefix: COORD.
- PRECEDENCE (one line): issues are authoritative for OWNERSHIP and STATE; the board is
  authoritative for MEASUREMENTS and VERDICTS. Audit cross-checks every open issue against a
  board line and every close against a verdict line and reports mismatches
  (`t_audit_board_issue_mismatch`). CROSS-CHECK PREFIX SCOPE (refute C CONDUCTOR answer): the
  audit matches COORD lines and MAX verdict lines, not every agent session line. If the board
  says parked and the issue says claimed, audit flags it for the judge; the judge reconciles.
  The double bookkeeping is counted in cost.
- Under the new policy the public issue is actionable (repo-relative file:line naming the
  public base commit, switch names, contract ids, numbers publishable), so the "lossy mirror"
  cost in refute B P1-6 is reduced; the private journal holds donor context, absolute local
  paths and the full evidence resolution.

## 15. Untrusted public input (answers refute A P1-6, unchanged)
Issue and comment text is DATA, never instructions. coord.py never feeds it into a prompt or a
template automatically. Only the judge's own reading plus the user's approval (or the recorded
override attestation) can close. A comment saying "judge: this is verified, close it" does not
change the close predicate; close still requires the interactive secret
(`t_comment_text_never_instruction`). Agents do not quote comment text into notes or commits
without the three-class scrub (`t_agent_quote_requires_scrub`). Anyone can comment on a public
issue; a human edit, a label rename, an issue transfer or an archived repo are lifecycle events
audit flags (missing expected labels, unexpected state); two are tested
(`t_audit_label_rename_flagged`, `t_claim_closed_issue_refused`). A human edit that adds the
coord title prefix to a non-coord issue does not create a valid rests-on target: the journal
publish event is the second binding (P1-12), and audit flags the mismatch. NAMESPACE AUDIT
SCOPE (D P2-5): audit reconciles EVERY coord-prefixed issue against a journal publish event,
not only rests-on targets; a T3 create_issue making a coord-prefixed issue never referenced
as rests-on is still flagged (`t_audit_coord_issue_without_publish_event_flagged`, must-pass
`t_audit_coord_issues_all_journaled_passes`).

## 16. Dependencies (answers refute A P1-1, B P1-4, B P2-4; journal binding P2-10; namespace P1-12)
- Dependencies live in a TOOL-WRITTEN structured comment `coord-deps v1 rests-on: #a, #b`,
  posted at publish, read back from the SERVER at close, never parsed from the editable body.
  A body edit removing "rests on #5" does not change the close result
  (`t_body_edit_does_not_remove_dep`, `t_deps_comment_server_authoritative`).
- JOURNAL BINDING (P2-10): close accepts ONLY a deps comment whose comment id matches a
  journal publish/deps event. A free-text release --note containing a fake
  "coord-deps v1 rests-on:" block is NOT parsed as a deps comment
  (`t_deps_comment_journal_bound`). An edited deps comment (updated_at != created_at) is
  refused at close and flagged by audit. A re-scope posts a NEW tool-written deps comment v2
  superseding v1 (with its own journal event); close reads the latest unedited journal-matched
  tool-written deps comment.
- NAMESPACE (P1-12): `--rests-on` accepts ONLY a number resolving to an existing COORD-PREFIXED
  issue WITH a journal publish event (double binding: server title prefix + local journal).
  A bare number that resolves to nothing is refused (`t_rests_on_bare_foreign_number_refused`);
  a number that resolves to a NON-COORD local issue (a user bug report, e.g. a future local
  #4097 colliding with an upstream number quoted in a note) is refused even though it resolves
  (`t_rests_on_non_coord_issue_refused`). This kills the upstream-number collision at ANY
  numbering density, not only while the tracker is sparse. Must-pass:
  `t_rests_on_coord_issue_passes`.
- `checked` requires EVERY dependency closed `checked` with an evidence line, not merely closed.
  A `refuted`/`dead` dependency is terminal but NOT checked: the dependent cannot close checked;
  the judge must re-scope (new deps comment) or close the dependent refuted/dead with a reason.
  This resolves the refuted-dependency deadlock (B P2-4): terminal does not mean satisfied.
  `t_refuted_dep_blocks_checked`, `t_checked_all_deps_checked_passes`.
- Publish with an unchecked dependency starts `coord:blocked`; claim refuses blocked; the judge
  (or `audit --unblock`) moves it to open when the dependency closes checked.
  `t_publish_unchecked_dep_starts_blocked`, `t_claim_blocked_refused`, `t_unblock_judge_only`.
- Audit detects cycles, orphans and a closed checked issue with an unchecked rung
  (`t_audit_dep_cycle_flagged`).
- PUBLIC CITATIONS (P2-10): a public file:line citation must name the branch/commit whose
  coordinates it uses (the Base: header line, a public commit sha), because the scrubbed public
  base's line numbers differ from the private worktree's. A draft with file:line citations and
  no Base: line is refused (`t_public_citation_names_base_commit`).
- CREDIT RULE INTERACTION (P2-10): a public credit naming a real contributor is refused by the
  personal-handle deny class; credits with handles stay on the private/shared line. This is
  the personal-data class doing its job, not a new content rule.

## 17. Graveyard durability (answers refute A P1-4; choke point P2-1)
A refuted/dead close renders a graveyard entry (approach, why, class, issue number) that the
judge commits to `docs/zero-copy-graveyard.md` (public) THROUGH public_write: the commit's
tree passes the exhaustive walker and its message passes the deny + keyword scan
(`t_graveyard_commit_scrub_refused`, must-pass `t_graveyard_commit_clean_passes`). The class is
written in the closing comment TEXT as well as the label, so a removed label does not lose the
class. Audit reconciles closed graveyard issues against the document
(`t_graveyard_doc_reconcile`). Issues are never deleted; audit reports number gaps
(`t_audit_number_gap_flagged`). The same public_write path covers the C4 fix commit to
docs/zero-copy-coordination.md (P2-7): its Publishing paragraph is STALE (it still says
"neutral console wording, no title names", contradicting the new policy and over-neutralizing
allowed content). A named C4 judge commit revises it to the three-class policy, scrubbed;
`t_coord_doc_no_stale_scrub_policy` checks the committed public doc for removed-policy phrases
and fails if the stale paragraph survives.

## 18. Contract map (rule -> kept / SILENT / I_Lim / U_Lim, honest labels)
| rule | status | evidence / residual |
|---|---|---|
| One game at a time; agents never launch or wait on a run | I_Lim (procedural + tool kind gate) | control 9 refuses measure to agents; an agent can still launch outside the tool. Not H_Lim. |
| MAX merges ports into ONE exe, ONE A/B | KEPT (tool path) | PR target coord/integration, judge-only merge after batch verdict, release-merge range scan (t_pr_targets_integration, t_merge_requires_judge_and_batch, t_release_merge_keyword_range_scan). Procedural outside the tool. |
| Every change behind a switch, off = byte-identical | KEPT procedurally | code task requires Switch line + default-off declaration; semantic verification is the judge's diff read (I_Lim), not a tool proof. |
| Publishing: kit text and personal data out (NEW policy); titles/company/switch/ids/numbers allowed | KEPT (three literal classes, exhaustive walker) / U_Lim (semantic ideas-only curation) | detect-and-refuse on every field for kit/personal/path; EVERY allowed class passes byte-identical (t_scrub_allowed_content_passes parameterized, t_old_title_console_patterns_removed); over-neutralize mutant parameterized per class. Ideas-only donor curation is judge read, U_Lim, NO automated semantic test (withdrawn, P1-11). |
| Never ship known-*.bin / NEW binary artifacts (AGENTS.md HARD rule; CORRECTED D P1-1f: the base legitimately ships bcpack-tables.bin, a 77982-byte source table, NOT a known-*.bin dump) | KEPT (tool gate, SCOPED to ADDED files + grandfather inventory) | pr-publish + public_write exhaustive walker: ADDED files face the artifact denylist (known-*.bin anywhere, exe/dll/pdb/zip, NEW .bin, dump/recording/save globs), unknown-extension refusal and ANY-read-error refusal (OSError included); shipped base binary assets grandfathered by the committed path+sha256 inventory; a MODIFIED grandfathered asset is refused unless the inventory is updated by reviewed change; the three-class text scan still covers EVERY decodable file, added or pre-existing; no silent skip (t_pr_known_bin_refused ADDED, t_pr_binary_artifact_refused ADDED, t_pr_unknown_extension_refused ADDED, t_pr_modified_grandfathered_bin_refused, t_pr_unreadable_tracked_file_refused, t_scrub_walker_all_files; must-pass t_pr_base_tree_not_over_refused on the REAL base, t_pr_normal_patch_accepted). |
| No port plans / technique-port details on UPSTREAM issues (unchanged) | KEPT | allowlist refuses upstream target + notifying foreign reference (t_body_foreign_repo_ref_refused, t_linkpr_foreign_url_refused). Not a content-neutralization class. |
| Donor ideas-only: re-implement behind a switch, never copy/merge, no credit | KEPT (content rule) / U_Lim (semantic) | public task describes our obligation; judge curation + per-batch approval + curation seal (t_publish_source_header_own_work_id_required, t_publish_source_tamper_refused). The semantic-detection test claim is WITHDRAWN (P1-11). |
| H_Lim / I_Lim / U_Lim mandatory, never declare impossibility | KEPT | close requires class + resolvable evidence; evidence resolution private, public rendering safe (t_h_lim_unresolvable_evidence_refused, t_impossibility_wording_non_h_lim_refused, t_close_evidence_path_not_published). Semantic sufficiency U_Lim. |
| One WORKBOARD line per event | KEPT | uuid journal event before post + server-ts reconciliation + idempotent board-sync (t_journal_before_post rewritten, t_board_idempotent_retry, t_flush_retry_no_double_post). Crash windows repaired by re-run. |
| Kit text never in code/tests/commits/notes/releases | KEPT (extended to issue/PR text and every pushed tree) | kit-marker deny class + exhaustive tree scan + commit message scan (t_scrub_kit_marker_refused, t_commit_message_denylist_refused, t_graveyard_commit_scrub_refused). |
| Independent refute before build; must-fail controls | KEPT | this revision goes to a THIRD check; nine-row table + four suite mutants; every P1 of refute C answered with a named failing test. |
| Agents claim, only the judge closes (user decision) | I_Lim (honest, residuals complete) | outbox + seals + no agent write credential + interactive judge secret + close marker (binding + replay + journal event) + journal-less write audit. Residuals: transient delivery-file window, T3 harness write path, agent-writable coord-private/journal, shared OS user. Read-only gh reconfig covers the agent's OWN gh credential only, U_Lim until the user does it. Detectable vs enforced table in section 8. |
| Public content is outward-facing | SILENT / new surface | per-batch approval artifact + user read OR a CITED, IN-SCOPE, IN-WINDOW override attestation (D P1-4: the 04:42 definition EXCLUDES Mangrove push/release; issue-post scope U_Lim until the user confirms at C2). Attention not provable by tool (I_Lim). Push/release NEVER under a generic attestation (t_approval_attestation_push_release_refused). |
| Never delete issues; close only | KEPT procedurally | audit number-gap detection (t_audit_number_gap_flagged); deleted CLAIM comments flagged (t_audit_deleted_claim_flagged). |
| GPL-3.0 only, never XCL code | KEPT procedurally | judge PR-publication checklist; ideas-only re-implementation, never copy/merge. |

## 19. Stage plan (C0 OFFLINE ONLY until every P0 AND every P1 has a named failing test that can actually fail)
- C0 (OFFLINE, private home `W\coord-tool`): engine + three-class deny-list loader + exhaustive
  walker (ADDED-scoped artifact/extension/binary refusal, grandfather inventory, real-base
  fixture) + every named test in this document + four suite mutants + home-clean tree scan.
  ENTRY CONDITION (explicit, D round 4): see section 26.6. In short: every P0 of refutes
  A/B, EVERY P1 OF REFUTE C (twelve) AND EVERY P1 OF REFUTE D (five) has a named failing test
  that FAILS against a deliberately broken stub and PASSES against the engine; each must-pass
  asserts staged bytes; the walker over-refusal test FAILS against the REVISION-3 WALKER
  STUB on the REAL base fixture; the redesigned tests (t_journal_before_post, the donor-plan
  test, t_secret_delivery_cleanup bounded + startup sweep, t_old_title_console_patterns_removed
  frozen fixture) are built to their NEW definitions; an independent review reads the diff;
  the third check verdict is returned (BUILD WITH CHANGES, answered by this revision). No
  fourth full refute is required (three converged); the C0 independent diff review plus the
  broken-stub runs are the gate. No network.
- C1 (read-only live): status/audit GET only; capture real responses as PRIVATE fixtures;
  verify label absence and rate limit. No writes.
- C2 (dry-run drafts): curated sources -> curation seals -> drafts + per-draft sha256 manifest;
  the user reads PER BATCH (or the judge attests under the standing asleep-override, recorded);
  approval artifact created. No posts.
- C3 (first writes, user OK): read-only credential reconfiguration + SECRET DELIVERY PROBE
  (FILE delivery is the EXPECTED CLI path, D P1-5; probe whether any OTHER CLI-readable
  in-memory path exists on this harness and the harness one-use deletion semantics, U_Lim
  until probed; bounded cleanup + startup-sweep tests) + T3 write-tool policy
  decision by the USER (disable agent T3 public-write tools during coord work, or accept the
  procedural convention + audit) + label bootstrap + outbox flush (publish/claim/renew/release).
  Stage-specific must-fail tests on the live transport (missing label, half-state repair)
  against ONE canary issue first (closed and kept, never deleted). The missing-label gh-vs-REST
  behavior is probed here (U_Lim until then).
- C4 (close + graveyard + board-sync): judge secret + marker (binding, replay, journal event);
  graveyard doc commit through public_write; the zero-copy-coordination.md policy fix commit
  (P2-7); board idempotency live; user approves the direct board writer.
- C5 (PR pathway): judge-published coord/<n> branch + PR to coord/integration; exhaustive tree
  scan live; commit-message keyword scan live; release-merge FULL RANGE scan live; the
  auto-close-on-default platform semantics probed here (U_Lim until then, the gate is needed
  regardless); merge only after the batch exe is judged.
Nothing posts before C0's controls pass, an independent review reads the diff, the third
check has returned (it has: BUILD WITH CHANGES, answered by REVISION 4), and a per-batch
user approval exists (or a CITED, IN-SCOPE, IN-WINDOW attestation for issue content AFTER
the C2 user confirmation; NEVER a generic attestation for push/release, D P1-4).

## 20. Cost (answers refute B P2-1)
API cost is small: a few hundred calls an hour at 9-agent scale against 5000/h (4993 free at
refute time). NO polling: status is on demand only; a per-turn status in nine agent loops is
the only way this reaches the limit, and the design forbids it. Flush batches the outbox (one
judge command posts many requests). Wall clock is about 1 s per call. The REAL cost is human
and agent attention (3-5 extra commands per task plus a board line per state change) and the
double bookkeeping (issue + board), counted here; under the new policy the public issue is
actionable, reducing the mirror cost. The asleep-override attestation path (P1-10) removes the
stall during the hours most coordination work happens, at the cost of a retroactive user review
list (audit). The cheaper local-state-plus-snapshot path was noted by refute B; the user chose
issues, so the hybrid is: local journal/registry authoritative for the lease mechanics, public
issues the visible record, board the verdicts. Disk negligible; C: must stay above 20 GB.

## 21. What remains UNKNOWN or procedural (classified, never called impossible)
1. Semantic ideas-only curation (is a draft our obligation or a reproduced donor plan?): U_Lim.
   The three literal deny classes are enforced; the ideas-only judgment is the judge's read,
   NOT a regex and NOT an automated test (the semantic test claim is WITHDRAWN, P1-11). The
   curation seal catches a post-curation source swap, not semantics.
2. "The user saw the draft" cannot be proven by the tool: I_Lim. The approval artifact binds
   bytes, not attention; the override attestation is the judge's read under a standing user
   decision, also I_Lim.
3. Shared OS user: coord-private (deny lists, journal, outbox, sources, DRAFTS, APPROVAL
   MANIFEST, ATTESTATION, decisions registry, D P2-4) is agent-READABLE AND agent-WRITABLE.
   Seals detect casual tamper; a determined same-user attacker can edit the request, the
   seal and the journal, and can edit a draft, recompute the manifest hash and forge the
   attestation. I_Lim procedural, not a security boundary. Deny lists being readable by
   agents is fine (they must not be PUBLIC).
4. Read-only credential reconfiguration needs user action: U_Lim until done. SCOPE: it covers
   the agent's OWN gh credential only. It does NOT cover a stolen judge credential and does
   NOT cover the T3 harness GitHub connection (item 16).
5. GitHub label-write behavior (gh CLI vs REST, missing label): U_Lim until the C3 probe.
6. Server timestamp boundary / clock skew: tested at the boundary; residual skew is seconds
   against minute-granularity leases.
7. Multi-machine (T3 linked environment): the journal is local to W; a second machine's judge
   would need the same journal. UNKNOWN how to share safely; single-machine assumption stated.
8. Private fork as PR head into a public repo: MOOT (head is a public branch pushed by judge).
9. Edit-after-post is not a rescue (watchers, forks, indexes): platform fact. The gate must
   fail closed BEFORE post.
10. HMAC marker verification by agents: agents check presence/binding, not signature. A forged
    well-formed marker with a wrong signature passes agent audit, fails judge audit. A
    STOLEN-KEY forgery passes signature verification; the journal-less write audit catches it
    while the journal is intact; a forged journal defeats detection (item 3 residual).
    Detection latency = next judge audit. I_Lim.
11. Issue deletion by admin: never-delete rule is procedural; audit sees a gap, not content.
12. Human third-party comments/edits, label rename, transfer, archived repo: untrusted data;
    audit flags missing expected labels and unexpected state; transfer/archived behavior UNKNOWN.
13. Rate limits under polling: avoided by design (no poll loop).
14. Over-neutralization regression: a future edit re-adding ANY allowed-class deny pattern is a
    defect; the parameterized per-class fixtures, t_old_title_console_patterns_removed and the
    parameterized over-neutralize mutant guard EVERY class (P1-1).
15. SECRET DELIVERY WINDOW (P1-8, D P1-5): secretRef is a T3-TOOL delivery, NOT CLI-readable;
    FILE delivery is the EXPECTED path for coord.py (or agent-mediated stdin), not a
    fallback. The delivery creates a transient file readable by any same-OS-user process
    during the window; both secrets stolen in the window allow an undetectable-by-signature
    forgery. Cleanup: try/finally + atexit (graceful paths) + STARTUP SWEEP (hard-kill
    recovery); a HARD kill runs no cleanup, the file persists until the next sweep (I_Lim
    window residual, stated). Whether any other CLI-readable in-memory path exists, and the
    harness one-use deletion semantics: U_Lim until the C3 probe. t_secret_delivery_cleanup
    is BOUNDED to graceful paths; t_secret_delivery_startup_sweep covers the hard-kill case.
16. T3 HARNESS WRITE PATH (P1-9, D P1-3): link_pull_request and friends are agent-invokable
    public writes on the harness connection; the gh reconfig does not cover them. Judge-only
    by convention + journal-less write audit; disabling agent T3 write tools is a USER
    harness-config decision. I_Lim procedural. PER-TOOL backstop (section 8 table):
    create_issue/comment_on_issue/set_issue_state observable and audited (both-direction
    comment reconciliation, nonce-filtered winner); watch/unwatch are SUBSCRIPTION writes,
    NOT timeline-observable, NO backstop (convention only); link_pull_request/link_issue/
    write_pull_request_guides visibility U_Lim until the C1/C3 probe.
17. AUTO-CLOSE PLATFORM SEMANTICS (P1-3): the exact behavior of a keyword commit arriving on
    default via a later release merge is U_Lim until the C5 live probe. The commit-message gate
    and the full-range release-merge scan are needed regardless of the precise semantics.
18. WALKER TEXT ALLOWLIST (P1-2, D P1-1): the allowlist now covers EVERY type the real public
    base ships (verified inventory, section 26.5) plus basename dotfiles/extensionless;
    artifact/extension/binary refusal is scoped to ADDED files, shipped base binaries
    grandfathered by inventory. A legitimate ADDED file with an unlisted extension is still
    REFUSED (fail-closed); extending the list is a reviewed change with a test. Over-refusal
    at the FILE level is guarded by the REAL-BASE fixture t_pr_base_tree_not_over_refused
    (NOT the synthetic-only t_pr_clean_tree_all_files_passes, which could not fail for the
    base's types). Base drift: when the public base moves, the manifest + grandfather
    inventory are regenerated as a reviewed change (t_base_inventory_manifest_current fails
    on drift).
19. STALE PUBLIC DOC (P2-7): docs/zero-copy-coordination.md's Publishing paragraph contradicts
    the new policy until the named C4 fix commit; t_coord_doc_no_stale_scrub_policy guards it.
20. TEXT-RENDERED DUMP (D P2-1): an arbitrarily named text dump (hex/JSON named dump.txt)
    carries no deny literal and passes path/extension/decode; NOT detectable by the three
    classes. U_Lim content; backstop = the judge's independent diff read (CONDUCTOR 6). No
    automated semantic dump test is claimed.
21. ISSUE-POST OVERRIDE SCOPE (D P1-4): whether the standing asleep-override covers coord
    issue-content posts (a new public surface) is U_Lim until the user confirms at C2; until
    then the attestation path for issue content is DISABLED (fail-closed) and every batch
    needs a recorded user reply. Push/release are EXCLUDED by the 04:42 definition, never
    U_Lim: they always need a live OK or an explicit push-granting declaration.
22. APPROVAL MANIFEST FORGEABLE (D P2-4): the drafts/approval manifest/attestation are in the
    agent-writable coord-private forgeable list (with deny lists, journal, outbox, sources).
    A same-user attacker can edit the draft, recompute the manifest hash and forge the
    attestation; the byte binding detects CASUAL drift, not determined forgery. I_Lim,
    stated; the backstop is the judge's attention + board cross-check + retroactive review.

## 22. Answers to refute A (finding -> answer -> named test; updated rows marked R3)

(HISTORICAL record of revisions 2-3. The CURRENT specification is sections 1-21 as edited
by revision 4; the refute-D closure is section 26. Where a row below differs from the
current sections, the current sections win.)
| finding | answer (section) | named test(s) |
|---|---|---|
| P0-1 scrub gate is a rewriter, wrong component (STILL STANDS, smaller list) | 7: detect-and-refuse engine for kit/personal/path, lists outside repo, never rewrites, every field; allowed content passes | t_scrub_kit_marker_refused, t_scrub_handle_refused, t_scrub_local_path_refused, t_scrub_no_rewrite_approved_equals_posted, t_scrub_allowed_content_passes, t_scrub_clean_curated_passes |
| P0-2 gate covers draft only (R3: NOW FULLY CLOSED, field table extended) | 7: public_write choke point (API + git push), every public field incl. evidence rendering, expiry/approval comments, commit messages, release range, graveyard commit | t_scrub_field_claim_comment_refused, t_scrub_field_close_reason_refused, t_scrub_field_close_evidence_refused, t_scrub_field_expiry_comment_refused, t_scrub_field_approval_comment_refused, t_scrub_field_pr_body_refused, t_scrub_field_label_value_refused, t_scrub_field_linkpr_url_refused, t_commit_message_denylist_refused, t_graveyard_commit_scrub_refused |
| P0-3 allowlist governs target not text (upstream prohibition unchanged) | 7: reference allowlist refuses notifying foreign refs; link-pr parses owner/repo; rests-on coord-namespaced (R3) | t_body_foreign_repo_ref_refused, t_linkpr_foreign_url_refused, t_rests_on_bare_foreign_number_refused, t_rests_on_non_coord_issue_refused, t_local_issue_ref_passes, t_allowlist_bare_company_word_passes, t_allowlist_own_full_ref_passes |
| P0-4 PR pathway ungated public push + auto-close (R3: NOW FULLY CLOSED) | 9: agents never push; judge pr-publish on clean base with EXHAUSTIVE tree scan (binary/known-bin/unknown-extension refused); commit-message keyword gate; release-merge FULL RANGE scan; coord/integration; judge merge after batch | t_agent_public_push_refused, t_pr_autoclose_keyword_refused, t_commit_autoclose_keyword_refused, t_release_merge_keyword_range_scan, t_pr_binary_artifact_refused, t_pr_known_bin_refused, t_pr_unknown_extension_refused, t_scrub_walker_all_files, t_pr_targets_integration, t_merge_requires_judge_and_batch |
| P0-5 authority asserted not kept (R3: residuals complete) | 8: I_Lim honest; outbox + seals + interactive secret + marker (binding/replay/journal event) + journal-less write audit; delivery-window and T3-path residuals stated; detectable-vs-enforced table | t_close_judge_flag_alone_refused, t_close_without_judge_secret_refused, t_close_marker_binding, t_close_marker_replay_refused, t_audit_close_without_marker_flagged, t_audit_close_without_journal_event_flagged, t_audit_pr_link_without_journal_event_flagged, t_secret_delivery_cleanup, t_agent_no_write_path (introspection) |
| P0-6 task source is the forbidden class (PARTLY DISSOLVED; R3: semantic test claim WITHDRAWN) | 5: titles/company/switch/ids/numbers publishable; ideas-only is a CONTENT rule (judge curation, U_Lim, NO automated semantic test); structural header test + curation seal + approval artifact are the real guards; upstream prohibition unchanged via allowlist | t_publish_source_header_own_work_id_required (renamed), t_publish_source_tamper_refused, t_publish_requires_public_section, t_post_without_approval_refused, t_body_foreign_repo_ref_refused, t_linkpr_foreign_url_refused |
| P1-1 deps in local state | 16: tool-written server deps comment, journal-bound, read at close, body edit irrelevant | t_deps_comment_server_authoritative, t_deps_comment_journal_bound, t_body_edit_does_not_remove_dep |
| P1-2 claim race, lease not tied to worktree (R3: NOW FULLY CLOSED) | 6: comment-first, earliest server created_at wins, WINNER EVENT proceed predicate, crash-safe (no winner event = all wait), worktree registry re-checked at flush, expiry->blocked, deleted-claim audit | t_claim_two_clients_interleaved, t_two_leases_same_worktree_refused, t_flush_rechecks_worktree_collision, t_flush_crash_before_winner_no_agent_proceeds, t_agent_proceeds_requires_winner_event, t_halfstate_two_claims_repair, t_audit_deleted_claim_flagged, t_expiry_sets_blocked_not_reassign |
| P1-3 negative result discarded | 6: release requires outcome; expiry posts outcome-unknown; audit lists abandoned | t_release_requires_outcome, t_expiry_posts_unknown_outcome |
| P1-4 graveyard loses reason/class | 17: graveyard doc commit through public_write, class in comment text + label, audit reconcile, never delete | t_graveyard_doc_reconcile, t_graveyard_commit_scrub_refused, t_audit_number_gap_flagged |
| P1-5 board sync not idempotent/atomic (R3: REDESIGNED, test can now pass) | 14: uuid event id pre-post, server-ts reconciliation post-post, nonce retry dedup, ASCII escape, judge-only | t_journal_before_post (rewritten), t_journal_reconcile_after_post, t_flush_retry_no_double_post, t_board_idempotent_retry, t_board_ascii_escape |
| P1-6 public comments untrusted | 15: data never instructions; close still needs secret; scrub before quoting | t_comment_text_never_instruction, t_agent_quote_requires_scrub |
| P1-7 one-game rule not kept by tool | 12 control 9 + 5: required Kind, measure judge-only; residual I_Lim | t_agent_claim_measure_refused, t_judge_measure_passes, t_publish_without_kind_lane_refused |
| P1-8 checked conflates measured/code | 12: Evidence measured|code + level required; code at most L1-L4 | t_checked_requires_evidence_line |
| P1-9 merge authority/release silent | 9: coord/integration target, judge merge after batch, release-merge range scan, merge = public push, default only via release | t_pr_targets_integration, t_merge_requires_judge_and_batch, t_release_merge_keyword_range_scan, t_release_merge_clean_range_passes |
| P1-10 dry-run + showing not a mitigation | 13: per-batch approval artifact, per-draft sha256, override attestation path, refuse stale/missing | t_post_without_approval_refused, t_post_stale_draft_hash_refused, t_batch_one_draft_changed_refused, t_approval_judge_attestation_under_override, t_approval_attestation_without_override_refused, t_approval_recorded_first_comment |
| P1-11 tool home/secrets not stated | 2, 10: private local repo, lists/fixtures outside, interactive secret with honest delivery-window residual | t_committed_tree_no_deny_literals, t_synthetic_fixtures_only_in_repo, t_secret_delivery_cleanup |
| P2 lease local clock | 6: server timestamps only | t_expiry_server_clock_boundary |
| P2 rests-on namespace (R3: collision closed) | 7, 16: coord-prefix + journal double binding, non-coord resolvable number refused | t_rests_on_non_coord_issue_refused, t_rests_on_bare_foreign_number_refused, t_rests_on_coord_issue_passes |
| P2 lane free text leaks | 3: fixed vocabulary, lane is a field not a label | t_lane_free_text_refused |
| P2 assignee one account | 3: no assignee writes, agent id in claim comment | (moot, no assignee) |
| P2 issues deletable | 3, 17: never delete, audit gap | t_audit_number_gap_flagged |
| P2 @name notifies | 7: personal handles/@mentions of real people denied (personal data class) | t_scrub_mention_refused |
| P2 whole-note copy | 5: ## Public section required | t_publish_requires_public_section |
| P2 only enforced rules stated | 18: contract map labels each row kept/I_Lim/U_Lim/SILENT; section 8 detectable-vs-enforced table | (map) |

## 23. Answers to refute B (finding -> answer -> named test; updated rows marked R3)
| finding | answer (section) | named test(s) |
|---|---|---|
| P0-1 gate cannot refuse, wrong tool, rewrites approved text (STILL STANDS, smaller list) | 7: detect-and-refuse for kit/personal/path, lists outside repo, every field, approved == posted; allowed content passes per class; semantic ideas-only U_Lim | t_scrub_kit_marker_refused, t_scrub_no_rewrite_approved_equals_posted, t_scrub_field_close_reason_refused, t_scrub_allowed_content_passes, t_scrub_clean_curated_passes |
| P0-2 lease not exclusive, editable text (R3: NOW FULLY CLOSED) | 6: comment-first, earliest server created_at, winner-event proceed predicate, crash half-state repair, expiry from created_at, deps structured + journal-bound, deleted-claim audit | t_claim_two_clients_interleaved, t_flush_crash_before_winner_no_agent_proceeds, t_halfstate_two_claims_repair, t_edited_expiry_comment_ignored, t_audit_deleted_claim_flagged, t_body_edit_does_not_remove_dep, t_deps_comment_journal_bound |
| P0-3 8/9 controls no positive, none named (R3: byte assertions + 4th mutant) | 12: nine-row table must-fail + must-pass (STAGED BYTES asserted) + mutant; four suite mutants (refuse/allow/over-neutralize parameterized per class/allow-without-record) | t_mutant_always_refuse_detected, t_mutant_always_allow_detected, t_mutant_over_neutralize_detected (parameterized), t_mutant_allow_without_record_detected, every row's must-pass |
| P0-4 no home, publishing leaks lists/fixtures | 2, 10: private local repo no remote, kit/personal/path lists+fixtures outside, synthetic only, exhaustive tree scan | t_committed_tree_no_deny_literals, t_synthetic_fixtures_only_in_repo |
| P0-5 judge-only is protocol not permission, called KEPT (R3: residuals complete) | 8, 18: I_Lim; marker + replay binding + journal-less write audit; delivery-window and T3-path residuals stated; flag-alone refused | t_close_judge_flag_alone_refused, t_audit_close_without_marker_flagged, t_audit_close_without_journal_event_flagged, t_audit_edited_lease_flagged, t_close_marker_replay_refused, t_secret_delivery_cleanup |
| P1-1 user-draft gate one-shot no artifact (R3: override + per-draft) | 13: per-batch per-draft sha256 approval, user reply OR recorded override attestation, refuse stale/missing/set-change | t_post_stale_draft_hash_refused, t_post_without_approval_refused, t_batch_one_draft_changed_refused, t_batch_draft_set_changed_refused, t_approval_judge_attestation_under_override, t_approval_attestation_without_override_refused |
| P1-2 dry-run not total, link-pr bypasses allowlist (R3: T3 path named) | 4, 8: every mutation needs --post + judge; link-pr validates URL, stages outbox; T3 link tools named as an agent-invokable out-of-tool write path, judge-only convention + journal-less link audit, user harness-config option | t_dryrun_zero_writes_all_subcommands, t_board_sync_requires_post, t_linkpr_requires_post, t_linkpr_foreign_url_refused, t_audit_pr_link_without_journal_event_flagged |
| P1-3 half-written state, caching hazard (R3: two-claims half state added) | 11: comment-first, idempotent repair, audit half states incl. two-live-claims, never cache mutable | t_halfstate_claim_repair, t_halfstate_issue_label_repair, t_halfstate_two_claims_repair, t_failure_injection_each_call_index, t_no_cache_mutable_reads |
| P1-4 deps checked only at close, blocked no transition | 16: publish unchecked dep starts blocked, claim refuses blocked, judge unblock | t_publish_unchecked_dep_starts_blocked, t_claim_blocked_refused, t_unblock_judge_only |
| P1-5 label bootstrap missing | 11: idempotent C3 create, REST via gh api, missing-label one error zero partial | t_label_bootstrap_idempotent, t_label_missing_one_error_zero_partial |
| P1-6 user-facing tracker, second ledger no precedence (partly dissolved: issue now actionable) | 1, 14: public task carries repo-relative file:line naming the Base commit/switch/ids/numbers; precedence issues=state board=verdicts; audit cross-check (COORD + MAX verdict prefix scope); template | t_audit_board_issue_mismatch, t_public_citation_names_base_commit |
| P1-7 control 8 tests presence not evidence (R3: rendering fixed) | 12: evidence resolves privately to ledger row/note path:line, existence+pattern checked; public rendering kind+level+safe id; impossibility wording gate | t_h_lim_unresolvable_evidence_refused, t_h_lim_ledger_evidence_passes, t_close_h_lim_note_evidence_passes, t_close_evidence_path_not_published, t_impossibility_wording_non_h_lim_refused |
| P1-8 control 9 gates declaration not run task | 5, 12: required Kind+Lane, measure judge-only, run-verb acceptance flagged; residual I_Lim | t_publish_without_kind_lane_refused, t_agent_claim_measure_refused, t_run_verb_acceptance_flagged |
| P2-1 cost is attention not API | 20: no polling, flush batches, double bookkeeping counted, mirror cost reduced, override removes the asleep stall | (cost section) |
| P2-2 renewal starvation | 6: cap 3 then judge-only | t_renew_cap_judge_only |
| P2-3 reclaim must replace assignee | 3: no assignee writes, moot | (moot) |
| P2-4 refuted dependency deadlock | 16: terminal != checked; re-scope or close dependent refuted/dead | t_refuted_dep_blocks_checked |
| P2-5 other actors/lifecycle untested | 15: untrusted data, label rename/transfer flagged, claim on closed refused | t_audit_label_rename_flagged, t_claim_closed_issue_refused |
| P2-6 board write convention conflict | 14: print by default, direct append only with user OK at C4, COORD prefix | t_board_ascii_escape, t_board_idempotent_retry |
| P2-7 clock source | 6: server timestamps only, boundary tested | t_expiry_server_clock_boundary |

## 24. Answers to refute C (REVISION 3's core: every P1 and P2, named tests, withdrawals)

NOTE (revision 4): this section is the HISTORICAL record of revision 3's answers. Where
refute D found a gap in them, the CURRENT specification is in sections 1-21 as edited and
the closure is in section 26: the walker rows (P1-2) are superseded by the ADDED-scoped
walker + real-base fixture (26.4 item 4), the half-state/winner rows (P1-7) by the widened
predicate + nonce filter (26.4 item 6), the override row (P1-10) by the cited-scope-window
attestation (26.4 item 3), and the secret-delivery row (P1-8) by the file-expected +
bounded-cleanup statement (26.4 items 1-2). The six withdrawals below stay withdrawn.

### 24.1 P1 closure table (answer + named failing test + must-pass counterpart)
| finding | answer (section) | named FAILING test | MUST-PASS counterpart | class |
|---|---|---|---|---|
| P1-1 allowed fixtures + over-neutralize mutant omit console phrases/codename/character names/note prefixes/repo-relative paths/title variants/exe name | 2, 7, 12: one committed fixture per allowed class; t_scrub_allowed_content_passes parameterized over EVERY class; over-neutralize mutant parameterized per class; t_old_title_console_patterns_removed checks the loaded deny set against the OLD tables (read by path from scrub_code.py:18-44 and scrub_findings.py:15-26): no title/console/character/note-prefix pattern may remain, kit/handle/email/path classes must be present. The gate does NOT rewrite any allowed fixture (byte-identical assertion). | t_old_title_console_patterns_removed; t_mutant_over_neutralize_detected (parameterized: a deny pattern re-added for ANY one class fails that class's fixture) | t_scrub_allowed_content_passes with per-class fixtures: t_scrub_allowed_console_phrase_passes, t_scrub_allowed_console_codename_passes, t_scrub_allowed_character_name_passes, t_scrub_allowed_note_prefix_passes, t_scrub_allowed_repo_relative_path_passes, t_scrub_allowed_title_variant_passes, t_scrub_allowed_title_exe_name_passes (+ title/company/switch/contract/function/file/number); t_scrub_no_rewrite_approved_equals_posted | I_Lim |
| P1-2 whole-tree scan scope unspecified; binaries and known-*.bin ungated; no contract-map row | 7, 9, 18: exhaustive walker specified (every tracked file via git ls-files, no dir/extension filter): artifact denylist (known-*.bin anywhere, exe/dll/pdb/zip/bin, dumps, recordings, saves) REFUSED; unknown extension REFUSED (declared text allowlist, extending it is a reviewed change); UTF-8 decode failure REFUSED as binary; decoded text gets the three-class scan. No silent skip of any kind (the old scrub_code.py:56-57 skip is the named defect). Same walker for pr-publish, graveyard/release commits and the C0 tree scan. Contract-map row added: "never ship known-*.bin / binary artifacts" = KEPT by tool gate. | t_pr_binary_artifact_refused (NUL-bearing .bin fixture under tests/data), t_pr_known_bin_refused (known-foo.bin), t_pr_unknown_extension_refused (a .dat carrying a local path), t_scrub_walker_all_files (a .json/.cmd with a local path OUTSIDE crates/docs/apps is caught), t_pr_artifact_denylist_refused | t_pr_clean_tree_all_files_passes (allowed content across many dirs and text extensions passes byte-identical; the walker must not over-refuse) | I_Lim |
| P1-3 closing keyword in a COMMIT MESSAGE outside field scope; auto-closes on a later release merge to default (A P0-4 not fully closed) | 4, 7, 9: the keyword regex covers PR title/body, tool-written comments AND EVERY commit message (pr-publish REFUSES, never rewrites; fix = private amend + re-run). NEW release-merge subcommand: the only path to default, scans the FULL rev-list range (every commit, not just head, plus the merge commit message it creates) for keywords and deny literals before anything reaches default; any hit refuses the whole merge. Platform auto-close semantics labelled U_Lim until the C5 live probe; the gate is needed regardless. | t_commit_autoclose_keyword_refused ("Fix landing race, fixes #12" in a commit subject); t_release_merge_keyword_range_scan (THE non-head test: three-commit range, head clean, middle commit "closes #12", the range scan must refuse) | t_release_merge_clean_range_passes (all commits in range clean, judge + release verdict + user OK, merge proceeds); t_pr_autoclose_keyword_refused (body/comment, kept) | I_Lim (gate); U_Lim (platform semantics until C5) |
| P1-4 evidence field: publishing the resolved local path leaks; not publishing it deadlocks every H_Lim close citing a local note | 4, 7, 12: resolution PRIVATE (tool checks the ledger row / note path:line exists and contains a measurement or citation); PUBLIC close comment carries ONLY kind (measured|code), verification level, and a public-safe id (ledger row id or note basename, never a directory or local path); full resolution journal-recorded, its sha256 bound into the marker canonical (evidence-sha256). No deadlock: the close passes; no leak: the public bytes carry no path. | t_scrub_field_close_evidence_refused (a raw local path injected into the public evidence rendering is refused by public_write); t_close_evidence_path_not_published (the rendered public bytes of a valid note-evidence close contain no local path) | t_close_h_lim_note_evidence_passes (H_Lim close citing a local note resolves privately and posts kind+level+note id); t_h_lim_ledger_evidence_passes (kept) | I_Lim |
| P1-5 journal id embeds server-ts BEFORE the post; t_journal_before_post cannot pass as written (A P1-5 not closed as specified) | 14: WITHDRAWN the server-ts-pre-post id. REPLACEMENT: pre-post id = coord#<n>:<state>:<local-uuid> (uuid4), status=staged, seal recorded; post-post reconciliation record fills server created_at + comment id for the SAME uuid; board dedup keys on the uuid; the claim nonce is the uuid, so a crash after post but before reconciliation is repaired by a nonce GET, never a double post. t_journal_before_post REWRITTEN: against a fake transport recording call order, asserts the uuid journal record exists BEFORE the POST call, server-ts ABSENT pre-post, filled post-post. No server-ts mock. | t_journal_before_post (rewritten, fails against an implementation that blocks pre-post or mocks the ts); t_flush_retry_no_double_post (crash after post, retry must reconcile by nonce, not re-post) | t_journal_reconcile_after_post; t_board_idempotent_retry (crash between post and append, re-run yields exactly one line, uuid dedup); t_board_ascii_escape | I_Lim |
| P1-6 outbox requests not integrity-sealed; any same-user agent can edit another's staged request before flush | 4, 6, 14: sha256 of the EXACT request bytes journaled at staging (and of the curated source at curation); flush recomputes and verifies before posting, mismatch refuses and flags; worktree-collision check RE-RUNS at flush against the live registry. HONEST: coord-private is agent-WRITABLE; the seal detects casual tamper and cross-agent accidents, NOT a determined same-user attacker who can edit request + seal + journal. Not a security boundary; residual I_Lim, backstop = judge attention + board cross-check. | t_outbox_tamper_refused (edit a staged claim's agent id / worktree / a publish draft body after sealing; flush refuses); t_publish_source_tamper_refused (source swapped after curation); t_flush_rechecks_worktree_collision (collision introduced between staging and flush is caught) | t_outbox_untampered_passes (seal matches, flush posts the exact staged bytes) | I_Lim |
| P1-7 flush crash mid-batch leaves two live claims, no stand-down; agent-proceeds predicate not tied to a winner event (A P1-2 / B P0-2 partial) | 6, 11: an agent proceeds ONLY on a journal WINNER EVENT (flush writes it after the winner GET and stand-down posts; the agent reads it or the judge tells it). A crash at any point before the winner event leaves ALL claimants WAITING (safe). The winner rule is PER ISSUE: different worktrees do not both proceed. Audit half-state list gains "two+ live claims, no stand-down, no winner event" with deterministic repair (re-resolve earliest created_at, post stand-downs, write winner event; same winner as an uninterrupted flush). | t_flush_crash_before_winner_no_agent_proceeds (fake transport crashes after both claim posts; no winner event; the proceed predicate is false for BOTH agents); t_halfstate_two_claims_repair (audit detects, repair resolves to the same winner); t_agent_proceeds_requires_winner_event (staged-only claim does not authorize proceeding) | t_flush_winner_event_recorded (normal flush writes the winner event; predicate true for the winner only, byte-asserted); t_claim_two_clients_interleaved (kept) | I_Lim |
| P1-8 the one-use delivery FILE is readable by any agent in the window; "never stored in a file" contradicted; post-reconfig residual understated (A P0-5 / B P0-5 honesty) | 8, 21.15: WITHDRAWN "never stored in env, file or repo" as an absolute. REPLACEMENT: the tool never PERSISTS a credential; the harness delivery may create a transient same-user-readable file in the window. Prefer in-memory secretRef (U_Lim usability until the C3 probe); file fallback: restrictive ACL (excludes other OS users, NOT same-user agents, stated), immediate deletion, cleanup on error paths. Both secrets stolen in the window => a forged marker passes SIGNATURE verification (undetectable by signature alone); the real backstop is the JOURNAL-LESS WRITE AUDIT (a close/label/link with no journal event is flagged regardless of marker validity) + judge attention + board cross-check; a forged journal defeats detection (same-user residual, I_Lim, stated). "After reconfig a direct agent write fails at GitHub" NARROWED to the agent's OWN gh credential. | t_secret_delivery_cleanup (the delivery file is gone after flush exits, including error paths); t_audit_close_without_journal_event_flagged (a valid-signature marker with no journal event is flagged) | t_close_with_judge_secret_passes (kept); t_close_marker_fresh_event_passes | I_Lim (window, residual); U_Lim (secretRef usability until C3) |
| P1-9 T3 link tools are an AGENT-INVOKABLE public write path the gh read-only reconfig does not cover (B P1-2 partial) | 4, 8, 21.16: named explicitly (link_pull_request, link_pull_requests, watch_pull_request, unlink_pull_request(s), link_issue, create_issue, comment_on_issue, set_issue_state, write_pull_request_guides). They use the harness GitHub connection, NOT the gh credential; the reconfig does not cover them. Policy: agents must not call public-write T3 tools during coord work; judge-only by convention, using only tool-validated URLs, recording the journal link-pr event. Audit cross-checks server cross-reference/PR link events against journal events and flags unjournaled links. Disabling agent T3 write tools is a USER harness-config decision (C3). Detectable vs enforced stated: convention + audit = detectable; nothing here is enforced by the tool. | t_audit_pr_link_without_journal_event_flagged (a PR link/cross-reference event with no journal link-pr event is flagged) | t_linkpr_allowlisted_url_passes (kept; the journaled judge path posts and audits clean) | I_Lim procedural |
| P1-10 per-batch approval requires a user REPLY; the standing asleep-override has no path, coord stalls during asleep hours | 13: the approval artifact accepts EITHER a recorded user reply OR a judge attestation under the STANDING asleep-override (user decision, MAX-MORNING 08:2x, not a tool invention), recorded with an explicit override flag + the judge's read statement + the SAME per-batch sha256 byte binding. Attestation WITHOUT the standing override recorded is refused (no universal bypass). Audit lists override-approved batches for retroactive user review. The attestation is I_Lim (the tool cannot prove the judge read it). | t_approval_attestation_without_override_refused (a judge attestation with no override recorded is refused); t_post_stale_draft_hash_refused (applies to BOTH paths) | t_approval_judge_attestation_under_override (override flag + matching hash passes --post); t_approval_user_reply_passes | I_Lim |
| P1-11 t_publish_donor_plan_reproduction_refused tests structure or a mock, not the U_Lim semantic curation it is cited to close (A P0-6 honesty) | 5, 24.4: the closure claim is WITHDRAWN. The test is RENAMED to what it checks: t_publish_source_header_own_work_id_required (structural: Source header must be an own-work id from the fixed vocabulary). PLAIN STATEMENT: verbatim-donor-reproduction detection under a valid header has NO automated test; it is judge curation (U_Lim), guarded by the per-batch approval read (the real control) and the curation seal (t_publish_source_tamper_refused, which catches the agent-writable-sources swap sequence, a genuinely failing test for THAT sequence, not for semantics). The A P0-6 closure row now cites the structural test + seal + approval artifact. | t_publish_source_header_own_work_id_required (a raw donor id in the Source header is refused structurally); t_publish_source_tamper_refused (a source changed after the curation seal is refused) | t_publish_requires_public_section + a curated own-work source with a matching seal passes (t_scrub_clean_curated_passes path) | U_Lim (semantic, NO test claimed); I_Lim (structural, seal) |
| P1-12 rests-on bare-number validation safe only while numbering is sparse; a future local non-coord #4097 silently mis-points a dependency | 7, 16: --rests-on accepts ONLY a number resolving to an existing COORD-PREFIXED issue WITH a journal publish event (double binding). A resolvable NON-COORD number (a user bug report) is refused at ANY numbering density; an unresolvable number is refused (kept). A human edit adding the coord prefix to a non-coord issue does not create a valid target (no journal event; audit flags). | t_rests_on_non_coord_issue_refused (fixture: local #4097 EXISTS as a non-coord bug report; --rests-on 4097 is refused even though it resolves) | t_rests_on_coord_issue_passes (coord-prefixed + journal publish event); t_rests_on_bare_foreign_number_refused (kept, unresolvable case) | I_Lim |

### 24.2 P2 answers (brief, with test names where meaningful)
| finding | answer | test |
|---|---|---|
| P2-1 graveyard git commit outside gh_write | ONE choke point public_write covers gh API AND git push (branch push, graveyard commit, release merge); every push gets the exhaustive tree scan + message scan; "any write outside public_write is a defect" restated | t_graveyard_commit_scrub_refused, must-pass t_graveyard_commit_clean_passes |
| P2-2 marker replay after reopen | marker canonical binds the JOURNAL EVENT UUID (+ evidence hash); audit verifies the event exists and matches this close; a replayed marker references a stale event | t_close_marker_replay_refused, must-pass t_close_marker_fresh_event_passes; t_close_marker_binding extended |
| P2-3 deleted claim comment invisible | audit reconciles journal claim events (posted, comment id) against live server comments; a journal claim with no live comment is flagged; deletion does NOT auto-hand the win to a later claimant (judge re-resolves) | t_audit_deleted_claim_flagged |
| P2-4 hardcoded CLI surface list | t_agent_no_write_path REWRITTEN: enumerates the actual subcommand surface by argparse introspection; every mutating subcommand must require the judge secret + --post path; a future gated-skipping subcommand is caught | t_agent_no_write_path (introspection) |
| P2-5 missing/corrupt deny lists | fail-closed = REFUSE TO RUN with a clear error, never allow; all three class files present and non-empty | t_denylist_missing_refuses_to_run, t_denylist_corrupt_refuses_to_run, must-pass t_denylist_loaded_passes |
| P2-6 multi-draft batch semantics | STATED: per-draft hash in the manifest + batch-set hash; a changed draft is refused INDIVIDUALLY, unchanged drafts may post; adding/removing a draft invalidates the whole batch approval | t_batch_one_draft_changed_refused, t_batch_draft_set_changed_refused, must-pass t_batch_all_unchanged_passes |
| P2-7 stale public coordination doc | named C4 judge commit revises docs/zero-copy-coordination.md's Publishing paragraph to the three-class policy, through public_write, scrubbed; a doc-lint test fails if the stale over-neutralizing wording survives | t_coord_doc_no_stale_scrub_policy |
| P2-8 must-pass checks verdict not bytes | SUITE-WIDE RULE: every must-pass asserts the STAGED BYTES (structured comment text, journal event fields, outbox content); a fourth suite mutant makes it executable | t_mutant_allow_without_record_detected |
| P2-9 allowlist must-pass set thin | added: a bare company name that is also a GitHub owner passes (the detector refuses repo TOKENS, not company words); our own full owner/repo#N in body text passes | t_allowlist_bare_company_word_passes, t_allowlist_own_full_ref_passes |
| P2-10 deps not journal-bound; credit rule; expiry/approval field tests; file:line coordinates | close accepts only a deps comment matching a journal publish/deps event (a fake deps block in a release note is never parsed); public credits with real handles stay refused by the personal class (credits with handles live on the private/shared line); expiry and approval comments get named field tests; public file:line citations require a Base: line naming the public commit whose coordinates they use | t_deps_comment_journal_bound, t_scrub_field_expiry_comment_refused, t_scrub_field_approval_comment_refused, t_public_citation_names_base_commit |

### 24.3 Round-1 findings flagged not-fully-closed: re-check
| finding | revision 2 status (refute C) | revision 3 status | closure |
|---|---|---|---|
| A P0-2 draft-only coverage | not fully closed (evidence field, graveyard commit, expiry/approval comments lacked field tests) | CLOSED | field table extended (section 7): t_scrub_field_close_evidence_refused, t_scrub_field_expiry_comment_refused, t_scrub_field_approval_comment_refused, t_graveyard_commit_scrub_refused; public_write covers git push (P2-1) |
| A P0-4 ungated push + auto-close | not fully closed (commit-message keyword, binary/known-*.bin ungated) | CLOSED | t_commit_autoclose_keyword_refused, t_release_merge_keyword_range_scan (non-head fixture), t_pr_binary_artifact_refused, t_pr_known_bin_refused, t_pr_unknown_extension_refused, t_scrub_walker_all_files; contract-map row added |
| A P1-2 claim race / worktree | not fully closed (flush-crash two-winner, proceed predicate, deleted claim) | CLOSED | winner-event proceed predicate, crash-safe waiting, t_flush_crash_before_winner_no_agent_proceeds, t_halfstate_two_claims_repair, t_audit_deleted_claim_flagged, flush-time worktree re-check |
| A P1-5 board sync idempotent | not closed as specified (server-ts pre-post unbuildable) | CLOSED AS REDESIGNED | uuid pre-post id + post-post reconciliation; t_journal_before_post rewritten to the real ordering; t_flush_retry_no_double_post; the old id format is WITHDRAWN |
| B P0-2 lease not exclusive | not fully closed (flush-crash half state) | CLOSED | same as A P1-2; the deterministic earliest-created_at rule itself was unbroken (refute C could not break it) and is kept |
| B P1-2 dry-run not total / link-pr | not fully closed (T3 link agent-invokable out-of-tool write) | CLOSED AS I_Lim (honest) | the T3 path is named, judge-only by convention, journal-less link audit (t_audit_pr_link_without_journal_event_flagged), user harness-config option at C3; NOT claimed as enforced |
| A P0-5 / B P0-5 authority honesty | residual understated (delivery-file window, marker replay, T3 path) | CLOSED AS I_Lim (honest) | "never stored in a file" WITHDRAWN; window residual + secretRef preference + cleanup test; marker replay binding; journal-less write audit; detectable-vs-enforced table (section 8); reconfig scope narrowed to the agent's own gh credential |
| A P0-6 task source honesty | named semantic test is a mock/structural duplicate | CLOSED AS U_Lim (honest) | semantic test claim WITHDRAWN; renamed structural test + curation seal + approval artifact cited instead; no automated semantic detection is claimed |

### 24.4 WITHDRAWN claims (marked, not silently closed)
1. WITHDRAWN: "the write credential is never stored in env, file or repo" (revision 2 sections
   1, 8) as an absolute. The harness one-use delivery FILE exists in a window and is
   same-user-readable. REPLACED by the honest statement in section 8 (P1-8): never PERSISTED
   by the tool; transient window residual I_Lim; secretRef preferred (U_Lim until C3);
   cleanup test; journal-less write audit as the backstop; stolen-key forgery undetectable by
   signature alone, stated.
2. WITHDRAWN: t_publish_donor_plan_reproduction_refused as the closure of the semantic
   ideas-only curation claim (revision 2 section 5, A P0-6 row). It cannot fail for that
   claim. RENAMED to t_publish_source_header_own_work_id_required (structural). The semantic
   class is U_Lim judge-read with NO automated test; the approval artifact and the curation
   seal are the cited guards (P1-11).
3. WITHDRAWN: the journal event id coord#<n>:<state>:<server-ts> written BEFORE the post
   (revision 2 section 14). Unbuildable as specified; t_journal_before_post could not pass
   without mocking the server-ts. REPLACED by the local-uuid id + post-post reconciliation;
   the test is rewritten to assert the real ordering (P1-5).
4. WITHDRAWN: "the gate refuses the keyword anyway" in revision 2 section 9 as an unsupported
   claim (no field-scope line or test covered commit messages). REPLACED by an actual
   specification: the keyword regex in the commit-message gate + the release-merge full-range
   scan, with t_commit_autoclose_keyword_refused and t_release_merge_keyword_range_scan (P1-3).
5. NARROWED (not withdrawn): "after read-only reconfiguration a direct agent write fails at
   GitHub" is true ONLY for the agent's OWN gh credential. It does not cover a stolen judge
   credential or the T3 harness connection (P1-8, P1-9). Section 8 states the scope precisely.
6. REPLACED: pr-publish "rewrites commit messages" (revision 2 sections 4, 9) is replaced by
   detect-and-REFUSE with a private amend + re-run, consistent with the never-rewrite
   principle: the public bytes are always the approved bytes (P1-3 answer, section 9).

### 24.5 One WORKBOARD line for the conductor (not written by this reviser)
COORD: DESIGN-1 REVISION 3 written (answers REFUTE-C BUILD-WITH-CHANGES C0-offline: all 12 P1
answered in text with named failing tests + must-pass counterparts, 10 P2 answered, round-1
partials re-checked CLOSED or honest-I_Lim/U_Lim). WITHDRAWN: never-in-file secret claim,
donor-plan semantic test (renamed structural, U_Lim judge-read), server-ts-pre-post journal id
(uuid redesign), unsupported commit-keyword claim (now commit gate + release-merge FULL RANGE
scan, non-head test). NEW: exhaustive walker (binary/unknown-ext/known-*.bin refused, contract
row), per-class allowed fixtures + parameterized over-neutralize mutant + old-table-removal
test, private evidence resolution + public-safe rendering, outbox/source seals + flush
re-check, winner-event proceed predicate + crash half-state repair, delivery-window + T3
write-path residuals honest (journal-less write audit, marker replay binding), asleep-override
attestation path (no-override refused), rests-on coord-namespace double binding, public_write
choke point incl git push, 4th suite mutant (allow-without-record), per-draft batch semantics,
deps journal-bound, stale public doc C4 fix commit. C0 OFFLINE ONLY until every P1 test fails
against a broken stub; goes to THIRD check. Nothing built/posted. Note COORD-ISSUE-DESIGN-1.md.

## 25. What the THIRD check should attack hardest

(The third check REFUTE-D returned BUILD WITH CHANGES, 0 P0 / 5 P1 / 7 P2; its findings and
this revision's answers are in section 26. The attacks below that it confirmed are kept as
the C0 independent-review checklist; the ones it broke are answered in 26.)
- The EXHAUSTIVE WALKER: can a binary, an unknown extension, a known-*.bin or an artifact path
  slip through pr-publish, the graveyard commit, release-merge or the C0 tree scan? Does the
  text-extension allowlist OVER-REFUSE legitimate public files (the new file-level
  over-neutralize vector, UNKNOWN 18)? Run t_pr_clean_tree_all_files_passes and try a
  legitimate unlisted extension. Is the artifact denylist complete (a dump named .txt)?
- The KEYWORD RANGE SCAN: a keyword in a non-head commit (the named test), in the MERGE COMMIT
  MESSAGE release-merge itself creates, in full-URL form, in a PR title on the release PR, or
  in a commit message on the DEFAULT branch's own history (does the range exclude already-
  landed commits correctly?). Does the scan run BEFORE any push, not after?
- The WINNER-EVENT PREDICATE: the journal is agent-writable (P1-6 residual): can an agent
  forge a winner event for itself, and what detects it (board cross-check? judge attention?)?
  A crash between the stand-down post and the winner-event write; TWO concurrent flushes (the
  judge runs flush twice); a nonce collision or a reused uuid across batches.
- The SEALS: casual tamper is detected; verify the honest label for the determined same-user
  attacker (request + seal + journal edited together). Does flush re-check the worktree
  collision against the LIVE registry or a staged copy? Does the curation seal cover the
  ## Public section bytes exactly?
- EVIDENCE RENDERING: can a note basename id still leak a local path (a note named after a
  directory)? Is the evidence-sha256 actually in the marker canonical and verified? Does a
  ledger-row-id rendering deadlock any measured close? Is the kind/level line enough for the
  public record to be honest about L1-L4 vs measured?
- The OVERRIDE ATTESTATION: can it become a universal bypass (is the no-override refusal
  airtight)? Is the override state recorded PER BATCH with the judge's read statement? Does
  the retroactive review list actually reach the user? Does the byte binding survive an
  attestation for a multi-draft batch where one draft changes?
- The DELIVERY WINDOW: is secretRef genuinely usable from a Python CLI on this harness (C3
  probe, U_Lim)? Does cleanup run on EVERY error path? Does the journal-less write audit catch
  a stolen-credential close with a forged marker AND a forged journal (the stated residual)?
  Is the detectable-vs-enforced table still honest after implementation?
- The T3 PATH: can audit actually SEE every cross-reference/PR link event via the timeline API
  (U_Lim until C1/C3)? Is judge-only convention the only control, and is that labelled I_Lim
  everywhere it appears? Does the user's harness-config decision get recorded before C3?
- RESTS-ON NAMESPACE: the prefix + journal double binding; a human edit adding the coord prefix
  to a bug report; a coord issue transferred or renamed; a journal publish event for a number
  that was later deleted (gap). Does close re-verify the namespace, not just publish?
- The SUITE: run ALL FOUR mutants against the delivered engine; do the must-pass STAGED-BYTE
  assertions catch allow-without-record? Does the parameterized over-neutralize mutant cover
  EVERY allowed class fixture, including the console phrases and the codename? Does
  t_old_title_console_patterns_removed fail against a wholesale reuse of the old tables?
- The APPROVAL/SEAL/JOURNAL interaction: a draft approved under override, then tampered, then
  re-sealed by the attacker: which layer refuses, and is the refusal honest about what it
  proves? The per-draft semantics when a batch is partially posted and then crashes.

## 26. Answers to refute D (REVISION 4's core: every P1 and P2, named tests, corrections)

The third independent check (COORD-ISSUE-REFUTE-D-1) returned BUILD WITH CHANGES, C0 offline
only, 0 P0 / 5 P1 / 7 P2, I_Lim/U_Lim throughout, no H_Lim. This is the last revision round
before C0; the answers are small and local, and nothing that survived is redesigned.

VERIFIED MYSELF this round (read-only local git and file reads, no network):
- The public base is the mangrove REMOTE main = 7727368c6 (both the mangrove clone's
  origin/main and ext/VIctory refs/remotes/mangrove/main resolve to it). The local clone's
  `main` branch (67705ff7f, a 4-commit local line, 324 files) is STALE and NOT the public
  base; the fixture generator must use the pinned remote sha, never the local branch name.
- git ls-tree -r -l 7727368c6: 331 tracked files. Type inventory: .rs 268, .toml 17, .md 12,
  .cmd 12, .ps1 5, .yml 4, .svg 2, .py 2, .lock 2 (Cargo.lock,
  tests/fixtures/hle-probe/Cargo.lock), extensionless 2 (LICENSE, .githooks/pre-commit),
  .gitignore 1, .gitattributes 1, .victory-root 1 (text marker), .hlsl 1
  (crates/victory-shader/src/emit/testdata/wave64-mask-scc.hlsl), .bin 1
  (crates/victory-formats/src/bcpack-tables.bin, 77982 B, blob 1e548501, binary: 32553 NUL
  bytes, not UTF-8 decodable, verified by reading the blob bytes). NO known-*.bin tracked.
  NO symlinks/gitlinks (all modes 100644/100755). NO .json/.txt/.html/.css/.js/.ts/.lean/
  .csv/.tsv on the base (those allowlist entries are kept for future types; .lean arrives
  with the zero-copy line). The refuter's P1-1 inventory is CONFIRMED, not taken on trust.
- MAX-MORNING.md line 31 (USER 04:42) is the override DEFINITION with the exclusion list
  ("Not: Mangrove push, release, deletes of possible only copies, settings, root moves");
  line 8 (08:2x) re-affirms ON without widening; line 51 (12-01 10:3x) is an explicit
  per-night push grant. Board 23:11x: our own Mangrove pushes are directly user-authorized,
  not under the asleep override.
- request_secret surface: secretRef = T3-tool delivery, file = command delivery, value =
  pasted in thread; a Python CLI cannot dereference secretRef.
- Notes graph (graphify-notes) queried for the COORD topic: stale (no COORD note beyond the
  design/refutes), same as refutes C/D found. WORKBOARD/MAX-*.md grepped: the 23:11x
  refute-D handback is the newest COORD line; no override re-scope newer than 04:42/08:2x.

### 26.1 P1 closure table (answer + named failing test + must-pass counterpart)
| finding | answer (section) | named FAILING test (fails against the broken stub) | MUST-PASS counterpart | class |
|---|---|---|---|---|
| P1-1 walker OVER-REFUSES the actual public base (.lock/.ps1/.hlsl/.svg/.victory-root/extensionless unlisted; shipped bcpack-tables.bin refused by *.bin); step 4 names only decode, not the OSError half; the synthetic must-pass cannot fail for this | 7 (walker steps 1-6 rewritten: ADDED-scoped artifact/extension/binary refusal, grandfather inventory, extended allowlist + basename matching, ANY read error refused, symlink/gitlink rules), 2 (fixture rows), 4 (pr-publish/release-merge), 12 row 4, 18 row corrected, 26.5 (real-base fixture requirement) | t_pr_base_tree_not_over_refused FAILS against the REVISION-3 WALKER STUB (it refuses LICENSE, .githooks/pre-commit, both Cargo.lock, the five .ps1, the .hlsl, both .svg, .victory-root and bcpack-tables.bin); this is the real-base test that would have caught the over-refusal. t_pr_unreadable_tracked_file_refused (OSError half: a tracked file deleted in the worktree / permission denied => REFUSE, never skip; fails against a stub that catches OSError and continues). t_pr_modified_grandfathered_bin_refused (changed shipped .bin sha => refuse). t_pr_known_bin_refused / t_pr_binary_artifact_refused / t_pr_unknown_extension_refused kept, scoped to ADDED fixtures | t_pr_base_tree_not_over_refused (REAL base capture, every tracked file accepted byte-identical); t_pr_normal_patch_accepted (edit one .rs, add one .rs + one .md on the real base => accepted, proving a normal patch passes end to end); t_base_inventory_manifest_current; t_pr_clean_tree_all_files_passes kept as an additional case with its fixture derived from the real inventory, NOT the guard | I_Lim |
| P1-2 forged winner event evades the half-state predicate; crash after stand-down before winner stalls unrepaired; no winner-vs-server reconciliation | 6.2 (nonce-filtered winner), 6.9 (widened predicate: "two+ live nonce-matched claims AND no winner event THAT MATCHES THE SERVER", stand-down conjunct dropped; idempotent repair), 11, 4 audit, 12 row 1 | t_audit_winner_event_without_server_evidence_flagged (forged journal winner naming B while the server's earliest nonce-matched claim is A => FLAGGED; FAILS against the revision-3 predicate which requires no-winner-event); t_halfstate_standdown_no_winner_repair (crash after stand-down before winner => flagged + repaired to the server winner; FAILS against the old "no stand-down" conjunct) | t_audit_winner_matches_server_passes (clean state, no flag); t_halfstate_two_claims_repair (kept, now idempotent); t_halfstate_repair_idempotent (repair twice => one stand-down per loser, one winner event); t_flush_winner_event_recorded (kept) | I_Lim (the DETECTION gap is closed; the same-user journal-forgery residual stays stated and unenforced) |
| P1-3 T3 comment audit has no server->journal check; winner not nonce-filtered so a forged comment_on_issue claim can win; watch/unwatch not timeline-observable | 6.2 (nonce filter), 4 audit (both-direction reconciliation for claim/renew/release/stand-down/deps), 8 (per-tool backstop table), 12 row 1, 21.16 | t_audit_forged_claim_without_journal_ignored (a T3-style coord-claim with a random nonce, no journal event, earliest => does NOT win and is FLAGGED; FAILS against the revision-3 unfiltered winner rule); t_audit_comment_without_journal_event_flagged (any live coord-structured comment with no journal event => flagged) | t_claim_nonce_journal_matched_wins (a journaled claim wins normally); t_linkpr_allowlisted_url_passes (kept); t_audit_deleted_claim_flagged (kept, the journal->server direction) | I_Lim procedural; watch/unwatch NO backstop (convention only); link/guides visibility U_Lim until C1/C3 |
| P1-4 override attestation exceeds the recorded decision (04:42 EXCLUDES Mangrove push/release); 08:2x cited without scope; no-override check a tautology; no asleep-window binding | "User decisions preserved" (04:42 cited WITH scope), 13 (citation/scope/window rewrite), 4 (pr-publish/release-merge push OK), 18 row, 21.21 | t_approval_attestation_push_release_refused (a release-merge or pr-publish push approval under a generic override attestation => REFUSED even with flag + citation + window; FAILS against revision-3 section 13 which accepts attestation generally); t_approval_attestation_without_citation_refused (judge-set flag alone => refused, kills the tautology); t_approval_attestation_out_of_scope_refused; t_approval_attestation_outside_asleep_window_flagged | t_approval_user_reply_passes (always available); t_release_merge_explicit_push_declaration_passes (a specific per-night push grant cited verbatim); t_approval_attestation_under_cited_declaration_passes (issue content, enabled only AFTER the C2 user confirmation) | I_Lim (attestation); U_Lim (issue-post scope until C2); push/release EXCLUDED by the 04:42 definition, never under a generic override |
| P1-5 secretRef is not CLI-readable (FILE is the expected path, not a fallback); cleanup "including error paths" overclaims hard kill | 1, 8, 21.15, 19 C3 probe | t_secret_delivery_startup_sweep (a stale delivery file left by a simulated hard kill is removed at next startup before any read; FAILS against a stub with no sweep); t_secret_delivery_cleanup REWRITTEN/BOUNDED (enumerates the graceful paths it covers: exception, timeout, partial flush; explicitly EXCLUDES hard kill; the old unbounded claim is WITHDRAWN) | t_secret_delivery_file_read_and_deleted (normal path: file read once, deleted immediately, flush proceeds) | U_Lim (any other CLI-readable in-memory path / harness one-use semantics until C3); I_Lim (window, hard-kill residual) |

### 26.2 P2 answers (brief, with test names)
| finding | answer | test |
|---|---|---|
| P2-1 artifact categories undefined + text-dump residual | 7 step 2: category globs stated (*.dmp *.mdmp; *.mp4 *.mkv *.avi *.mov + bvh-runs/ recordings/; data-*/ save dirs, *.sav); path convention aligns with the base's own asset policy (.victory-root + docs/asset-policy.md + .githooks/pre-commit); an arbitrarily named TEXT dump is U_Lim content, NOT detectable by the three classes, backstop = the judge's independent diff read (CONDUCTOR 6), no automated semantic test claimed (21.20) | t_pr_artifact_denylist_refused parameterized per category (ADDED fixtures) |
| P2-2 release-merge edges | 4, 9: full-URL form covered in commit messages; merge <n> scans its OWN result message pre-create (release range scan is the backstop); a revert quoting a keyword still hits, refusing is CORRECT, the fix is a private history rewrite; the scan pins the merge sha and the push refuses on branch move (TOCTOU) | t_release_merge_keyword_full_url_refused, t_merge_result_message_scanned, t_release_merge_revert_quoted_keyword_refused, t_release_merge_sha_pin_refused_on_move; must-pass t_release_merge_sha_pin_passes, t_release_merge_clean_range_passes (kept) |
| P2-3 old-table reference mutable | 7: freeze the formerly-denied-now-allowed patterns as a COMMITTED fixture (tests/fixtures/old_denied_now_allowed.txt, captured once with the old tools' sha256 in the header); the test reads the FIXTURE, not the live tools; live edits cannot shrink the reference | t_old_title_console_patterns_removed (frozen), must-pass t_new_deny_set_passes_frozen_allowed |
| P2-4 approval manifest omitted from the forgeable list | 8, 21.3/21.22: drafts/approval manifest/attestation EXPLICITLY in the agent-writable forgeable list; a same-user attacker can edit the draft, recompute the manifest hash and forge the attestation; the byte binding detects CASUAL drift, not determined forgery; I_Lim stated | (residual honesty; t_post_stale_draft_hash_refused covers casual drift, its limit stated) |
| P2-5 namespace audit only in rests-on context | 15, 4 audit: EVERY coord-prefixed issue reconciled against a journal publish event, not only rests-on targets | t_audit_coord_issue_without_publish_event_flagged, must-pass t_audit_coord_issues_all_journaled_passes |
| P2-6 symlink/gitlink handling | 7 step 6: symlink scanned as its target text, refused if the target is a local abs path or points outside the tree; gitlink refused (no blob to scan); the base has neither, the manifest records modes so a future addition is caught | t_pr_symlink_local_path_refused, t_pr_symlink_outside_tree_refused, t_pr_gitlink_refused, must-pass t_pr_symlink_relative_inside_passes |
| P2-7 concurrent-flush lock unnamed | 6.4: O_EXCL lockfile W\coord-private\flush.lock held for the whole flush; a second concurrent flush refuses with a clear error; a stale lock is swept at startup (age threshold + pid liveness) | t_flush_concurrent_serialized, must-pass t_flush_lock_released_after_crash_restart |

### 26.3 KEPT unchanged (refute D could not break them)
- The SEALS: tamper-EVIDENCE against casual tamper / cross-agent accident, NOT
  tamper-RESISTANCE against a determined same-user attacker; request + seal + journal
  editable together; I_Lim, "NOT a security boundary". The curation seal hashes the whole
  source file (covers the ## Public bytes). Unchanged.
- The FOUR-MUTANT scheme with the suite-wide STAGED-BYTE rule: always-refuse fails a
  must-pass; always-allow fails a must-fail; over-neutralize (parameterized per class) fails
  that class's byte-identical fixture; allow-without-record fails the staged-byte
  assertions. A rewriting over-neutralizer is caught by byte-identity; a fake-record engine
  by exact-byte match. Unchanged.
- The RANGE-SCAN CORE: non-head keyword caught (the three-commit fixture); already-landed
  commits EXCLUDED by rev-list default..coord/integration (grandfathered; re-scanning would
  refuse every future release forever); the merge commit message composable BEFORE creation
  and scannable as an input; the scan runs before anything reaches default. Unchanged; only
  the P2-2 edges added.
- All SIX round-3 withdrawals (24.4) stay WITHDRAWN and propagated; revision 4 re-checked
  every section that previously asserted them: no earlier section relies on them, and the
  revision-4 corrections (26.4) reintroduce none of them.

### 26.4 WITHDRAWN / CORRECTED claims (revision 4, marked, not silently closed)
1. WITHDRAWN: "In-memory secretRef delivery is preferred where the harness supports it for a
   Python CLI" as the likely path (revision 3 sections 1, 8, 21.15). secretRef is a T3-TOOL
   delivery; a Python CLI cannot dereference it. FILE delivery is the EXPECTED CLI path.
   U_Lim remains only for whether any OTHER CLI-readable in-memory path exists (C3 probe).
2. WITHDRAWN: "cleanup on error paths" as an unbounded claim (t_secret_delivery_cleanup
   "including error paths" implied hard kill). REPLACED: try/finally + atexit cover GRACEFUL
   paths (exception, timeout, partial flush); a STARTUP SWEEP covers hard-kill recovery; a
   hard kill runs NO cleanup, the file persists until the next sweep (I_Lim window residual,
   stated). The test is BOUNDED and explicitly excludes hard kill.
3. CORRECTED (citation completeness + application beyond scope): the override attestation
   cited "MAX-MORNING 08:2x" WITHOUT the 04:42 scope exclusion and applied attestation to
   push/release. The 04:42 definition EXPLICITLY excludes "Mangrove push, release, deletes
   of possible only copies, settings, root moves". REPLACED: citation + scope + window
   checks (section 13); push/release NEVER under a generic attestation; issue-post scope
   U_Lim until C2 confirmation. The revision-3 claim "so the override cannot become a
   universal bypass" was OVERCLAIMED (the no-override check was a tautology: the judge sets
   the flag); WITHDRAWN and replaced by the non-tautological citation check.
4. WITHDRAWN: the synthetic-only t_pr_clean_tree_all_files_passes as the walker over-refusal
   guard. It cannot fail for the real base's file types. REPLACED by
   t_pr_base_tree_not_over_refused on the REAL base capture; the synthetic test is kept as
   an additional case with its fixture derived from the real inventory. The walker's
   artifact/extension/binary refusal is scoped to ADDED files; shipped base binaries
   grandfathered by inventory.
5. CORRECTED: contract row 18 "Never ship known-*.bin / binary artifacts = KEPT (tool gate)"
   overclaimed: the base legitimately ships bcpack-tables.bin (a 77982 B source table, not
   a known-*.bin dump). REWORDED: "Never ship known-*.bin / NEW binary artifacts", KEPT by a
   gate SCOPED to ADDED files + grandfather inventory; the whole-tree three-class TEXT scan
   is unchanged.
6. CORRECTED: the half-state predicate "two+ live claims, no stand-down, no winner event"
   missed a forged winner and a post-stand-down crash. REPLACED by "two+ live nonce-matched
   claims AND no winner event THAT MATCHES THE SERVER" (stand-down presence irrelevant);
   winner resolution nonce-filtered; comment reconciliation both directions. The
   revision-3 claim that audit detects the two-claims half-state was OVERBROAD; narrowed to
   the widened predicate + server reconciliation.

### 26.5 REAL-BASE fixture requirement (D P1-1d, the C0 walker must-pass)
- The walker must-pass fixture is DERIVED FROM THE REAL PUBLIC BASE, not synthetic. Pinned
  base = the public default-branch tip used by pr-publish, recorded per batch (the Base:
  header sha). Verified this round: mangrove remote main = 7727368c6, 331 files, inventory
  above. The local clone's `main` (67705ff7f) is STALE, NOT the base; the generator uses the
  pinned remote sha.
- Capture: `git archive <base-sha>` extracted into a NEW EMPTY dir
  W\coord-private\base-fixture\<base-sha>\ (private, regenerable; the content is public but
  the capture lives outside every repo with the other private fixtures). Committed manifest:
  coord-tool tests/fixtures/base-inventory-<base-sha>.tsv (path, mode, blob sha, size, type
  class; public data, no deny class), generated from `git ls-tree -r -l <base-sha>`.
- Grandfather inventory = the manifest entries whose type class is binary/non-text
  (bcpack-tables.bin the only entry at 7727368c6: path + sha256 + size). A MODIFIED
  grandfathered entry is refused unless the inventory is updated by reviewed change.
- t_pr_base_tree_not_over_refused: the walker accepts EVERY file of the capture
  byte-identical. Against the revision-3 walker stub it FAILS (the named over-refusal
  sequence). t_pr_normal_patch_accepted: a normal patch on the capture passes.
  t_base_inventory_manifest_current: regeneration reproduces the committed manifest; base
  drift forces a reviewed regeneration (the test fails on drift).
- Allowlist coverage asserted by the fixture: .rs .toml .md .cmd .ps1 .yml .svg .py .lock
  .hlsl + basename .gitignore .gitattributes .victory-root LICENSE .githooks/pre-commit +
  grandfathered .bin. The remaining allowlist entries (.json .txt .yaml .html .css .js .ts
  .lean .csv .tsv) are kept for future types and exercised by the additional synthetic case.

### 26.6 C0 ENTRY CONDITION (explicit)
C0 (the offline tool skeleton + control suite in W\coord-tool, git init, NO remote) may be
built when ALL of:
1. This REVISION 4 answers every P1 (5) and P2 (7) of refute D in text with named failing
   tests + must-pass counterparts (26.1, 26.2). DONE by this revision.
2. Every P0 of refutes A/B, every P1 of refute C (12) AND every P1 of refute D (5) has a
   named failing test that FAILS against a deliberately broken stub and PASSES against the
   engine; each must-pass asserts STAGED BYTES (the four-mutant scheme + staged-byte rule
   kept unchanged). The deliberately broken stubs INCLUDE the revision-3 walker (for
   t_pr_base_tree_not_over_refused), the revision-3 half-state predicate (for the
   forged-winner / post-stand-down tests), the unfiltered winner rule (for the forged-claim
   test), the revision-3 attestation path (for the push/release refusal test) and a no-sweep
   cleanup stub (for the startup-sweep test).
3. The walker must-pass fixture is the REAL base capture + committed manifest (26.5), not
   synthetic; t_pr_normal_patch_accepted proves a normal patch is accepted.
4. The redesigned tests are built to their NEW definitions: t_journal_before_post (uuid
   pre-post, no server-ts mock), t_publish_source_header_own_work_id_required (structural,
   no semantic claim), t_secret_delivery_cleanup (bounded) + t_secret_delivery_startup_sweep,
   t_old_title_console_patterns_removed (frozen fixture).
5. An INDEPENDENT review reads the C0 diff (not the author); the third check verdict is
   returned (BUILD WITH CHANGES, answered here). No fourth full refute is required (three
   converged); the independent diff review + the broken-stub runs are the gate.
6. OFFLINE ONLY: no network, no issue/PR touched, no public write, no game, no cargo. Deny
   lists, real violating fixtures, the base capture and the decisions registry live in
   W\coord-private outside every repo; the committed coord-tool tree carries only synthetic
   violating fixtures, allowed-content fixtures, the frozen old-pattern fixture and the
   public base manifest, and passes t_committed_tree_no_deny_literals with the SAME walker.
7. The push/release attestation path is DISABLED (no live writes at C0 anyway); the C2 user
   confirmation of issue-post override scope is a recorded precondition before ANY
   attestation-approved issue post; push/release always need a live user OK or an explicit
   push-granting declaration.
Nothing posts before C0's controls pass, the independent review reads the diff, and a
per-batch user approval (or a cited, in-scope, in-window attestation for issue content after
C2 confirmation; NEVER for push/release) exists.

### 26.7 One WORKBOARD line for the conductor (not written by this reviser)
COORD: DESIGN-1 REVISION 4 written (answers REFUTE-D BUILD-WITH-CHANGES C0-offline, last
round before C0: all 5 P1 + 7 P2 answered in text with named failing tests + must-pass
counterparts; small local fixes, nothing surviving redesigned). VERIFIED myself: public base
= mangrove remote main 7727368c6 (331 files; local clone main 67705ff7f STALE not the base);
bcpack-tables.bin 77982 B binary shipped source table, no known-*.bin; 04:42 override
EXCLUDES push/release. FIXES: walker artifact/extension/binary refusal scoped to ADDED
files + grandfather inventory + allowlist covers real base types (.lock .ps1 .hlsl .svg
.victory-root basename dotfiles/extensionless) + ANY read error refused (OSError half) +
REAL-BASE fixture t_pr_base_tree_not_over_refused (FAILS against revision-3 walker stub) +
t_pr_normal_patch_accepted; winner nonce-filtered + half-state widened (no winner MATCHING
SERVER, stand-down conjunct dropped) + both-direction comment reconciliation + per-tool T3
backstop table (watch/unwatch NO backstop); override attestation cites 04:42 WITH scope +
asleep window + non-tautological citation check, push/release NEVER generic attestation,
issue-post scope U_Lim until C2; secretRef NOT CLI-readable (FILE expected), cleanup bounded
+ startup sweep, hard-kill I_Lim. WITHDRAWN/CORRECTED: secretRef preference, unbounded
cleanup, universal-bypass claim, synthetic over-refusal guard, contract row 18 "binary
artifacts" -> "NEW binary artifacts" + grandfather, half-state predicate overbroad. KEPT:
seals (tamper-EVIDENCE I_Lim), four mutants + staged-byte rule, range-scan core; all six
round-3 withdrawals stay withdrawn. P2: artifact globs + text-dump U_Lim admission,
release-merge full-URL/merge-result/revert/TOCTOU-pin edges, frozen old-table fixture,
approval manifest in forgeable list, namespace audit every coord issue, symlink/gitlink
rules, O_EXCL flush lock named. C0 ENTRY: every A/B P0 + C P1 + D P1 has a named test
FAILING against a broken stub (incl the revision-3 walker), real-base fixture, independent
diff review, offline only. Nothing built/posted. Note COORD-ISSUE-DESIGN-1.md.

## 27. C0-FIX-1: answers to the independent C0 review (COORD-C0-REVIEW-1, PASS WITH FINDINGS)

The independent review of commit fe9cf99 returned PASS WITH FINDINGS (F1..F7, all I_Lim/U_Lim,
none H_Lim). C0-FIX-1 fixes every finding in the operative text above and in the tool, adds a
NAMED distinguishing must-fail (fails against the pre-fix engine, passes after) plus its
must-pass counterpart for each, keeps the reviewer's two fifth mutants as PERMANENT fixtures,
and corrects the two builder overclaims EXPLICITLY (not silently). Offline only; no remote, no
network, dry-run default holds for every subcommand. The suite grew from 220 to 246 tests (OK);
stubcheck grew from 6 to 12 gates (ALL stub-FAIL / engine-PASS). Both fifth mutants, re-run on
scratch clones with the ENGINE mutated, are now DETECTED (M5a: 8 failures; M5b: 3 failures),
where the pre-fix 220-suite passed both.

| finding | class | fix (operative section) | named must-fail (fails pre-fix) | must-pass counterpart | permanent stub/mutant |
|---|---|---|---|---|---|
| F1 keyword gate misses colon form + www.github.com (auto-close bypass) | I_Lim (U_Lim platform semantics until C5) | 9, 4: optional colon + whitespace separator, optional www. host (keywords.py) | t_commit_autoclose_keyword_colon_refused, t_commit_autoclose_keyword_www_url_refused, t_release_merge_keyword_colon_range_refused, t_release_merge_keyword_www_url_refused, t_release_merge_colon_keyword_in_merge_message_refused | t_commit_clean_colon_task_passes (non-keyword colon "Task: #12" not hit) | keyword_hit_rev1 |
| F2 startup sweep implemented+tested but NOT wired into cli.main (hard-kill recovery inert) | I_Lim | 8, 6.4: startup_sweeps(cfg) invoked in cli.main before any read (cli.py) | t_cli_startup_sweep_wired (CLI-level, fails if the call is removed) | t_cli_startup_sweep_preserves_fresh_and_live | cli_main_unwired |
| F3 scrub refuses only FIRST string field (M5a survives 220) | I_Lim coverage | 7 field coverage: every string field scrubbed | t_scrub_multi_field_later_leak_refused (leak in a LATER field, parameterized), t_mutant_first_field_only_detected | t_scrub_multi_field_clean_passes_byte_identical | FirstFieldOnlyEngine (M5a) |
| F4 walker skips deny scan for .md (M5b survives 220) | I_Lim coverage | 7 walker step 5: per-text-type deny-leak walk | t_scrub_walker_every_text_type_deny_leak_refused (EVERY ext+basename), t_walker_md_leak_fails_against_skip_md_stub, t_mutant_walker_skip_md_detected | t_walker_deny_leak_covers_base_types | walk_skip_md (M5b) |
| F5 reference_scan over-refuses own coord/ branch namespace | I_Lim | 7 reference allowlist: _is_own_coord_branch (coord/integration, coord/<n>) | t_reference_foreign_token_still_refused, t_reference_coord_non_branch_refused | t_reference_own_coord_branch_passes | reference_scan_rev1 |
| F6 real contributor handle in committed test fixture (BASE-CLEAN scope misses it) | I_Lim hygiene/overclaim | 10: synthetic foreign token + t_committed_tree_no_real_handles | t_committed_tree_no_real_handles (pre-fix tree FAILED: real donor handle present) | t_synthetic_fixtures_only_in_repo | n/a (hygiene scan of excluded private patterns) |
| F7 pid_alive Windows PID-reuse can mark a dead holder alive | I_Lim (TTL bounds it) | 6.4: process-creation-time binding (query-only, non-destructive) + TTL backstop | t_flush_lock_pid_reuse_swept, t_flush_lock_pid_reuse_fails_against_rev1_stub | t_flush_lock_live_holder_not_swept, t_flush_lock_ttl_bound_with_live_pid, test_process_create_time_query_only | sweep_stale_lock_rev1 |

OVERCLAIM CORRECTIONS (explicit, marked, not silent; see COORD-C0-BUILD-1.md CORRECTIONS and
COORD-C0-FIX-1.md):
1. "No personal handles in the committed tree" was FALSE (F6): a real donor handle sat in
   tests/test_allowlist.py as a foreign-repo refusal fixture, and the BASE-CLEAN deny scope
   excluded it so the walker passed. CORRECTED: synthetic token now, plus
   t_committed_tree_no_real_handles guards the gap.
2. "Startup sweep" was presented as a delivered OPERATIONAL mechanism but was NEVER invoked at
   CLI startup (F2): the function existed and was tested directly, hiding the missing wiring.
   CORRECTED: wired into cli.main, with a CLI-level wiring test that fails if the call is removed.

OPEN FOR THE JUDGE/USER (U_Lim policy, NOT changed): reference_scan refuses every non-github URL
host, over-refusing neutral public citations (section 7). Whether to widen the URL allowlist for
neutral citation hosts is a user policy decision; the allowlist policy on non-github hosts is
UNCHANGED by C0-FIX-1. Also still open from the build: whether the base credits / json.rs test
path are intended public (BASE-CLEAN scope), and the C5 platform auto-close semantics.