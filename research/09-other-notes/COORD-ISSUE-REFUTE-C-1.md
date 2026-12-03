# COORD-ISSUE-REFUTE-C-1: second independent refute of COORD-ISSUE-DESIGN-1 (REVISION 2)

Lens: second independent refuter. Not the author, not refuter A or B. I did not inherit their
reasoning; I re-derived every closure claim from the revision text and verified the load-bearing
ground facts myself (read-only). Documents only: no code, no builds, no game, no network writes,
no subagents. Date: 2026-12-02.

Read: COORD-ISSUE-DESIGN-1.md (Revision 2, all 638 lines), COORD-ISSUE-REFUTE-A-1.md,
COORD-ISSUE-REFUTE-B-1.md, CLAUDE.md, PROJECT.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md,
WORKBOARD.md tail (the 22:4x / 22:5x / 23:0x COORD lines), build-zc-public/docs/zero-copy-coordination.md.
Verified myself (read-only): tools/scrub_code.py (walker scope, LITERAL/REGEX tables, binary skip),
tools/scrub_findings.py (title/console/handle patterns), the notes graph (no COORD note beyond the
design and refutes; graph is stale for this topic), and that no coord-tool/coord-private tree exists.

Policy applied: the CURRENT (relaxed) scrub policy. Only kit text/kit paths, personal handles/emails,
and local user/machine paths stay out of our own public content. Game titles, console company names,
switch names, contract ids, function names, file names and real numbers are publishable.
Over-neutralizing allowed content is itself a defect. The upstream port-plan prohibition is unchanged.
Donor material is ideas-only (a content curation rule, not a scrub pattern). User decisions that must
hold: hosting = public Marsietiss/Mangrove issues; authority = agents claim, only the judge (MAX) closes.

## VERDICT: BUILD WITH CHANGES (C0 offline only)

Class I_Lim throughout. No H_Lim is asserted anywhere. The coordination model is sound and the
revision answered the first round's P0s in substance: the gate is now detect-and-refuse on three
classes, the tool has a private home, the lease is comment-first with server timestamps, authority
is honestly relabelled I_Lim, and the nine-row control table plus three suite mutants exist. I could
not break the model itself.

But several closures are partial, and two named tests cannot do what the closure table claims (one
cannot pass as specified, one tests a mock). Every P1 below must be answered IN THE TEXT with a named
failing test before C0 code, per CONDUCTOR step 4. The P0s of round 1 are substantially closed; the
gaps are specification and closure-honesty gaps, not a redesign. DO NOT BUILD is not warranted: none
of these makes the design unimplementable, and each has a small fix.

Summary: 0 P0, 12 P1, 10 P2. The most material: the commit-message closing-keyword gap (P1-3, defeats
"only the judge closes" on a later release merge), the whole-tree scan scope / binary artifact gap
(P1-2, a standing HARD publishing rule with no gate), the allowed-content fixture coverage gap (P1-1,
the over-neutralize defect the user called out is not fully guarded), and the journal event-id format
that cannot be built pre-post (P1-5).

## P1 findings (concrete sequence, smallest fix, class)

### P1-1. Allowed-content fixtures and the over-neutralize mutant do not cover every allowed class.
Sections 2, 7, 12 (control 4), 21.14. Attacks area 1 and area 6.
Sequence: the existing scrub_code.py LITERAL table denies console-name phrases ("Xbox Series title",
"Xbox Series X|S") and the title image exe name; scrub_findings.py denies the console codename and the
title spellings. Under the new policy ALL of these are ALLOWED. The committed allowed-content fixtures
(section 2) are "title, company, switch, contract id, function, file, number". They omit the console
codename, the console-name PHRASES, character names, internal note prefixes, repo-relative paths, and
title spelling variants. An implementer reusing the old table, or a future edit re-adding one console
phrase pattern, over-neutralizes allowed content; t_scrub_allowed_content_passes still passes (no such
fixture) and t_mutant_over_neutralize_detected (defined only over "a game title, a switch name, a real
number") is caught for those three but NOT for the omitted classes. The exact defect the user called
out slips through the regression guard.
Smallest fix: one committed fixture per allowed class listed in section 7 (console codename, the
console-name phrases, a character name, a note prefix, a repo-relative path, a title spelling variant,
the title image exe name); parameterize the over-neutralize mutant over EACH class; add
t_old_title_console_patterns_removed (the new deny set must NOT contain the old title/console
patterns). Class I_Lim.

### P1-2. Whole-tree PR scrub scope is unspecified; binary and known-*.bin artifacts are ungated.
Sections 9, 18. Attacks area 5. AGENTS.md: "Never ship known-*.bin".
Sequence: pr-publish runs a "whole-tree scrub (three classes)". The existing instrument
(scrub_code.py:47-57) walks only crates/, docs/, apps/ with suffixes .rs/.md/.toml and SILENTLY SKIPS
any file that raises UnicodeDecodeError (binaries). An agent patch adds a title-memory dump
(known-foo.bin) under a tests/data dir, or a .json/.cmd file carrying a local path outside the three
walked dirs. The three-class text scan never sees it; the judge pushes coord/<n>; the PR carries the
forbidden artifact. No named test fails. The contract map (section 18) has no known-*.bin / binary
artifact row at all; refute A P0-4 raised it and the closure table does not answer it.
Smallest fix: pr-publish scans EVERY tracked file regardless of directory or extension; refuses any
added binary file and any path matching known-*.bin plus a stated artifact denylist; add
t_pr_binary_artifact_refused, t_pr_known_bin_refused, t_scrub_walker_all_files; add a contract-map row
"never ship known-*.bin / binary artifacts" = KEPT by the tool gate (not only procedurally). Class I_Lim.

### P1-3. A closing keyword in a COMMIT MESSAGE is outside the gate's defined field scope; a later
release merge to default auto-closes an issue with no judge close predicate. Section 9. Attacks area 5.
This is A P0-4 NOT FULLY CLOSED.
Sequence: agent commit subject "Fix landing race, fixes #12". pr-publish rewrites commit messages for
kit/personal/path ONLY (section 4); "fixes #12" is none of those and survives. t_pr_autoclose_keyword_refused
covers PR title/body and tool-written comments, NOT commit messages; t_commit_message_denylist_refused
covers the three deny classes, NOT keywords. The PR targets coord/integration (non-default), so no
auto-close yet. The judge merges. At a later release, coord/integration is merged to the default
branch; the commit lands on default; GitHub auto-closes #12 with no class, no reason, no marker, no
dependency check. Audit flags "closed without a valid marker" only AFTER the public close. Section 9
claims "the gate refuses the keyword anyway" but no named test or field-scope line covers commit
messages for the keyword class, so an implementer building to the section 7 field table leaves it open.
Smallest fix: the commit-message gate includes the same closing-keyword regex as the PR body; the
release-merge step re-scans the FULL commit range for keywords before anything reaches default; add
t_commit_autoclose_keyword_refused and t_release_merge_keyword_range_scan. Label the precise
auto-close-on-default semantics as a platform fact to verify at C5 (the design already plans a live
keyword audit there). Class I_Lim (gate); platform semantics U_Lim until C5.

### P1-4. The close --evidence field has no public-safe rendering rule: as specified it either leaks a
local path or deadlocks every H_Lim close. Sections 4, 7 (field table), 12 (control 8). Attacks area 1/7.
Sequence: close 30 --state dead --class H_Lim --evidence <a local note path:line>. Control 8 requires
the evidence to resolve to an existing note path:line or ledger row. If the resolved local path is
published in the close comment, gh_write's local-path deny refuses it, so EVERY H_Lim close citing a
local note is refused (functional deadlock). If it is not published, the public close record carries no
evidence citation, and the section 7 field-coverage table has no must-fail test for the evidence field
either way. The design never says which.
Smallest fix: evidence RESOLUTION is private (the tool checks the local path/ledger row exists); the
PUBLIC close comment carries only the evidence KIND (measured|code), the verification level, and a
public-safe id (a ledger row id, never a local path); the full resolution is recorded in the journal and
bound into the marker's reason hash. Add t_close_evidence_path_not_published and
t_scrub_field_close_evidence_refused. Class I_Lim.

### P1-5. The journal event id embeds server-ts BEFORE the post; t_journal_before_post cannot pass as
specified. Section 14. This is A P1-5 NOT CLOSED AS SPECIFIED (test cannot pass / tests a mock).
Sequence: section 14 defines the event id as coord#<n>:<state>:<server-ts> written to the local journal
BEFORE the post. The server created_at does not exist until the post returns. The id cannot be
constructed pre-post. Either the test mocks the server-ts (then it tests a weaker statement, not the
real crash-repair flow) or the implementation blocks. Board dedup keys on this id.
Smallest fix: pre-post event id = coord#<n>:<state>:<local-uuid>; after the post, record server-ts and
comment id in the journal; board dedup on the uuid; t_journal_before_post asserts the uuid exists
pre-post and the server-ts is filled post-post. Class I_Lim.

### P1-6. Outbox requests are not integrity-sealed; any agent on the shared OS user can edit another's
staged request before flush. Sections 1, 4, 6.4, 21.3. CONDUCTOR: who else can write the state between
steps.
Sequence: agent A stages a claim request (an outbox file). Agent B (same OS user) edits the file:
changes the agent id to B, or the worktree to B's, or edits a publish draft body after the approval
manifest was computed. Flush posts the edited bytes. The publish approval binds the DRAFT hash
(section 13), but claim/renew/release requests have no stated hash seal; gh_write scrubs content but
does not verify the request was untampered since staging. The worktree-collision check ran at staging,
not at flush. Section 21.3 admits agents can READ coord-private; on a shared OS user they can WRITE it
too, and the outbox is agent-writable by design.
Smallest fix: the tool records a sha256 of each staged outbox request in the journal at staging; flush
verifies the hash before posting and refuses a mismatch; the worktree-collision check re-runs at flush.
Add t_outbox_tamper_refused. State that coord-private is agent-WRITABLE and the seal detects casual
tamper (a determined same-user attacker can also edit the journal; label that residual I_Lim honestly,
do not claim the seal is a security boundary). Class I_Lim.

### P1-7. A flush crash mid-batch leaves two live claims with no stand-down; the agent-proceeds
predicate is not tied to a journal winner event. Sections 6.2, 11. Attacks area 4. A P1-2 / B P0-2
partial.
Sequence: flush posts claim A (t1), posts claim B (t2), then crashes before the winner GET, the
stand-down post, and the journal loser record. The server has two live claims and no stand-down.
Audit's half-state list (section 11) covers "claim comment without a label" and friends, but NOT "two
live claims, no stand-down". Neither agent has a journal winner event. If an agent proceeds on having
STAGED a claim rather than on a RECORDED win, both work. The worktree registry only refuses
same-worktree claims; two different worktrees on the same issue both proceed (duplicate work, merge
conflict). Section 24 asks this question; the text does not fully answer it.
Smallest fix: an agent proceeds ONLY after the journal records it as winner (flush writes the winner
event; the agent reads it, or the judge tells it). A crash before the winner event leaves both agents
WAITING (safe), not both proceeding. Add "two live claims, no stand-down" to audit's half-state list
with a deterministic repair (re-resolve earliest created_at, post the stand-down). Add
t_flush_crash_before_winner_no_agent_proceeds and t_halfstate_two_claims_repair. Class I_Lim.

### P1-8. The interactive secret's one-use delivery FILE is readable by any agent process during the
window; the post-reconfig authority residual is understated. Section 8, 21.3, 21.10. Attacks area 3.
A P0-5 / B P0-5 closure honesty.
Sequence: after read-only reconfig, the judge's flush obtains the write credential via request_secret
delivery:"file" (a transient file under the same OS user). An agent process polling the filesystem
reads it during the window and can post anything, including a close. The signing key is delivered the
same way; stealing BOTH allows a forged marker that passes JUDGE audit, not just agent audit. Section 8
claims the credential is "never stored in env, file or repo" (contradicted by the file delivery it
names) and "after reconfig a direct agent write fails at GitHub" (true for the agent's OWN credential,
not a stolen judge credential). The stated residual (a forged marker fails judge audit) assumes the key
is unreachable; it is reachable in the delivery window.
Smallest fix: state the transient-file window residual honestly (I_Lim); prefer in-memory secretRef
delivery over file delivery where the harness supports it; if file delivery is used, restrictive ACL +
immediate deletion + t_secret_delivery_cleanup; label that marker forgery is UNDETECTABLE if both
secrets are compromised in the window, and the real backstop is the judge's attention plus audit of
journal-less writes. Do not claim "never stored in a file". Class I_Lim.

### P1-9. The T3 link tools are an agent-invokable public write path outside the tool's gate, and the
gh read-only reconfig does not cover them. Section 4 (link-pr), 21.3. Attacks area 2/3. B P1-2 partial.
Sequence: section 4 says the judge agent calls the T3 link tools outside coord.py using the validated
URL. But link_pull_request and friends are harness tools available to EVERY agent, and they use the
harness's GitHub connection, not the gh CLI credential. An agent calls link_pull_request with an
upstream PR URL directly, bypassing the coord allowlist; the gh read-only reconfig does not make the T3
connection read-only. The public write happens outside gh_write with no journal event, and audit's
"label change without a journal event" does not cover a PR link. The design names the out-of-tool step
but never addresses that agents can invoke it themselves.
Smallest fix: name the T3 link tools as an out-of-tool public write path available to agents (I_Lim
procedural); the judge alone calls them by convention; audit cross-checks every PR link / cross-reference
event against a journal link-pr event and flags an unjournaled link
(t_audit_pr_link_without_journal_event_flagged); state that the gh reconfig does NOT cover the T3
connection, and that disabling agent T3 link access during coord work is a harness-config option for
the user to decide. Class I_Lim.

### P1-10. Per-batch approval requires a user REPLY; the standing asleep-override has no approval path,
blocking coord during the user's asleep hours. Section 13. CONDUCTOR cost/attention; operational.
Sequence: section 13 requires the judge to send the draft to the user and record the user's REPLY in
the approval file. The standing override (MAX-MORNING 04:42: while the user is asleep, MAX's decisions
override the need for oversight, gates stay) means there is no reply. Most coordination work happens
while the user is asleep (per the handoffs). --post refuses without an approval artifact; the judge
cannot create one without a reply; coord stalls, or the judge bypasses the tool and defeats the gate.
Smallest fix: the approval artifact accepts EITHER a recorded user reply OR a judge attestation under
the standing asleep-override (recorded with an override flag, the judge's read, and the same sha256 byte
binding). The byte binding and the per-batch requirement stay. Add
t_approval_judge_attestation_under_override. State that the override is the user's standing decision,
not a tool invention, and the attestation is I_Lim (the tool cannot prove the judge read it). Class I_Lim.

### P1-11. t_publish_donor_plan_reproduction_refused tests a structural check or a mock, not the U_Lim
semantic curation it is named for. Section 5, 22 (A P0-6 row). Attacks area 1/7. Closure honesty.
Sequence: section 5 labels ideas-only curation as the judge's read, U_Lim, and says "we do not invent a
scrub-detection requirement the user removed". Yet the closure table names
t_publish_donor_plan_reproduction_refused as a test. Offline it can only check structure (the Source:
header is an own-work id, a ## Public section exists), which duplicates t_publish_requires_public_section,
or mock the judge's verdict. A donor plan reproduced UNDER a valid own-work header and ## Public section
(the sources dir is agent-writable, P1-6) passes the structural test. The named test cannot fail for the
semantic claim it is cited to close.
Smallest fix: rename the test to what it checks (t_publish_source_header_own_work_id_required) and state
plainly that verbatim-donor-reproduction detection has NO automated test; it is judge curation (U_Lim)
guarded only by the per-batch approval read. The A P0-6 closure row should cite the structural test plus
the approval artifact, not a semantic-detection test. Class U_Lim (semantic), I_Lim (structural).

### P1-12. --rests-on bare-number validation is safe only while local numbering is sparse; a non-coord
local collision silently mis-points a dependency. Section 7. Attacks area 2. A P0-3 / B P2 rests-on.
Sequence: t_rests_on_bare_foreign_number_refused refuses a number that does not resolve locally. Today
the public repo has about a dozen issues, so a note's upstream #4097 does not resolve and is refused
(correct). Later, public issue #4097 exists (a user bug report); the same note's upstream #4097 now
resolves to a LOCAL non-coord issue and is accepted, so the dependency silently points at an unrelated
bug report. Control 5 (checked requires deps checked) is defeated by a wrong-but-resolvable dependency.
This is a one-scenario check (one repo, sparse numbering) that does not hold as the tracker grows.
Smallest fix: --rests-on accepts only ids resolving to an existing COORD-prefixed issue (the tool's own
namespace); a bare number resolving to a non-coord issue is refused; add
t_rests_on_non_coord_issue_refused. This kills the upstream-number collision at any numbering density.
Class I_Lim.

## P2 findings (smaller, each with a fix)

- P2-1. The graveyard doc commit (section 17) is a public GIT write outside gh_write and outside
  pr-publish's named tests. "Any write outside gh_write is a defect" is contradicted by the design's own
  graveyard commit and branch push. Fix: one public_write choke point covering gh API AND git push,
  whole-tree + message scan for any push including the graveyard commit; t_graveyard_commit_scrub_refused.
- P2-2. The close marker binds issue/state/reason-hash but no event id or nonce; a valid marker can be
  replayed on the same issue after a reopen (the close predicate is not re-run). Fix: sign the journal
  event id in the canonical; audit verifies it exists in the journal and matches the close; extend
  t_close_marker_binding.
- P2-3. A DELETED claim comment is invisible to audit (edited-comment detection uses updated_at !=
  created_at). A holder can delete its claim to hand the win to a later claimant while still working.
  Fix: audit reconciles journal claim events against live server comments; a journal claim with no live
  comment is flagged; t_audit_deleted_claim_flagged.
- P2-4. t_agent_no_write_path should enumerate the ACTUAL CLI surface by introspection, not a hardcoded
  subcommand list, so a future write subcommand that skips the judge secret is caught.
- P2-5. Missing/corrupt deny-list behavior is unspecified. Fail-closed must mean "refuse to run with a
  clear error", not "allow". Fix: t_denylist_missing_refuses_to_run.
- P2-6. Multi-draft batch approval semantics are unspecified (section 24 asks it). If one draft in a
  batch changes, is it refused individually or is the whole batch refused? Fix: per-draft hash in the
  manifest; flush checks each request's draft hash; state the chosen semantics;
  t_batch_one_draft_changed_refused.
- P2-7. The public build-zc-public/docs/zero-copy-coordination.md Publishing paragraph is STALE: it
  still says "neutral console wording, no title names", contradicting the new policy and over-neutralizing
  allowed content. Fix: name a C3/C4 judge commit revising that paragraph to the three-class policy,
  scrubbed; the design currently names the graveyard doc but not this one.
- P2-8. Must-pass tests should assert the STAGED BYTES (the structured comment, the journal event), not
  only the predicate verdict, so an engine that allows but does not record is caught. Otherwise a
  must-pass can pass for the wrong reason (area 6).
- P2-9. The allowlist must-pass set should include a bare company name that is also a GitHub owner
  (allowed word) and our own full owner/repo#N in body text (allowed reference), proving the detector
  refuses repo TOKENS, not company words, and does not over-refuse our own repo (area 2).
- P2-10. Deps comments should be journal-bound: a free-text release --note containing a fake
  "coord-deps v1 rests-on:" block must not be parsed as a deps comment at close. Fix: close accepts only
  a deps comment matching a journal publish/deps event; t_deps_comment_journal_bound. Also state the
  credit-rule interaction (a public credit naming a real contributor is refused by the personal-handle
  class; credits with handles stay on the private/shared line) and give the expiry and approval comments
  named field tests. Public file:line citations should name the branch/commit whose coordinates they
  use, since the scrubbed public base's line numbers differ from the private worktree's.

## Finding-by-finding closure check (round 1 -> revision 2)

closed = the named test can fail and tests the claim. not closed = a real gap remains.
cannot fail/pass = the named test is vacuous or unbuildable for the claimed property.

| finding | status | note |
|---|---|---|
| A P0-1 rewriter gate | closed (core) | detector-not-rewriter testable; residual fixture coverage P1-1, walker scope P1-2 |
| A P0-2 draft-only coverage | not fully closed | gh_write named, but evidence field P1-4, graveyard git commit P2-1, expiry/approval comments P2-10 lack named field tests |
| A P0-3 allowlist target not text | closed (core) | reference allowlist + link-pr parse + rests-on local; residual collision P1-12, must-pass P2-9 |
| A P0-4 ungated push + auto-close | not fully closed | push gated, PR-body keyword refused; commit-message keyword P1-3 and binary/known-*.bin P1-2 ungated |
| A P0-5 authority asserted | closed (label honest I_Lim) | residual understated: delivery-file window P1-8, marker replay P2-2, T3 link path P1-9 |
| A P0-6 task source forbidden class | partly dissolved + honesty gap | U_Lim label correct; named semantic test is a mock/structural duplicate P1-11 (cannot fail for the claim) |
| A P1-1 deps local | closed (core) | server deps comment; residual journal-binding P2-10 |
| A P1-2 claim race / worktree | not fully closed | comment-first + registry + expiry->blocked good; flush-crash two-winner + agent-proceeds predicate P1-7; deleted-claim P2-3 |
| A P1-3 negative discarded | closed | release outcome + expiry unknown testable |
| A P1-4 graveyard loses reason/class | closed (core) | graveyard commit scrub choke point P2-1 |
| A P1-5 board sync idempotent | not closed as specified | event id server-ts pre-post impossible P1-5; test cannot pass as written |
| A P1-6 untrusted comments | closed | data-never-instructions + close needs secret testable |
| A P1-7 one-game rule | closed (core) | Kind+Lane, measure judge-only, residual I_Lim honest |
| A P1-8 checked conflates | closed | Evidence kind + level required |
| A P1-9 merge authority | closed (core) | commit-keyword release-merge gap P1-3 |
| A P1-10 dry-run not mitigation | closed (core) | per-batch sha256; multi-draft semantics P2-6, override path P1-10 |
| A P1-11 tool home/secrets | closed (core) | private repo + tree scan; delivery-file window P1-8 |
| A P2 lease clock | closed | server timestamps |
| A P2 rests-on namespace | not fully closed | collision P1-12 |
| A P2 lane free text | closed | fixed vocab |
| A P2 assignee one account | closed (moot) | no assignee writes |
| A P2 issues deletable | closed | never delete + audit gap |
| A P2 @name notifies | closed | personal-handle class |
| A P2 whole-note copy | closed | ## Public required |
| A P2 only enforced rules stated | closed | contract map labels each row |
| B P0-1 gate cannot refuse | closed (core) | same residuals as A P0-1 |
| B P0-2 lease not exclusive | not fully closed | flush-crash half state P1-7 |
| B P0-3 controls no positive | closed (core) | nine-row + 3 mutants; parameterization P1-1, must-pass asserts bytes P2-8 |
| B P0-4 no home / leak lists | closed | private repo, synthetic fixtures, tree scan testable |
| B P0-5 judge-only KEPT | closed (I_Lim label) | residual P1-8 |
| B P1-1 one-shot user gate | closed (core) | override path P1-10 |
| B P1-2 dry-run not total / link-pr | not fully closed | dry-run total + link-pr validated good; T3 link agent-invokable out-of-tool write P1-9 |
| B P1-3 half states / caching | closed (core) | two-winner half state P1-7 |
| B P1-4 deps blocked transition | closed | publish blocked + claim refuses + judge unblock |
| B P1-5 label bootstrap | closed (U_Lim until C3, honest) | idempotent create + missing-label test |
| B P1-6 user-facing / precedence | closed (core) | precedence + cross-check + template; public file:line coordinates P2-10 |
| B P1-7 evidence presence | closed (core) | existence+pattern; public rendering P1-4 |
| B P1-8 control 9 declaration | closed (core) | Kind+Lane required, run-verb flagged, residual I_Lim |
| B P2-1 cost attention | closed | counted, no polling |
| B P2-2 renewal starvation | closed | cap 3 then judge |
| B P2-3 reclaim assignee | closed (moot) | no assignee |
| B P2-4 refuted dep deadlock | closed | terminal != checked, re-scope |
| B P2-5 other actors | closed | two tested, lifecycle flagged |
| B P2-6 board convention | closed | print default, direct write user OK at C4 |
| B P2-7 clock source | closed | server timestamps, boundary tested |

## CONDUCTOR questions, answered

- State between two steps, who else can write it: the outbox, journal and coord-private are
  agent-WRITABLE on a shared OS user (the design admits read only). A staged request can be edited
  before flush (P1-6); the journal event id cannot be built pre-post as specified (P1-5); a flush crash
  leaves two live claims with no winner event (P1-7). The seal, the uuid id and the winner-event
  predicate are the fixes.
- Is any counter blind to what we fear: audit sees a number gap not content (honest); edited-comment
  detection misses a DELETED claim (P2-3); marker verification is blind to a forgery made with a stolen
  key (P1-8); the board/issue cross-check should match COORD and MAX verdict lines, not every agent
  session line (state the prefix scope).
- Would the test pass if the claim were false: t_publish_donor_plan_reproduction_refused cannot fail
  for the semantic claim (P1-11); t_journal_before_post cannot pass as specified (P1-5);
  t_scrub_allowed_content_passes passes trivially for the omitted allowed classes (P1-1); a must-pass
  that checks only the verdict, not the staged bytes, passes for an engine that allows but does not
  record (P2-8).
- Only checked in one scenario: one repo, one token, one machine, labels absent until C3, rests-on
  collision safe only while numbering is sparse (P1-12), single-machine worktree registry (UNKNOWN 7,
  honest), and a SECOND write credential (the T3 harness connection) that the gh reconfig does not cover
  (P1-9). The over-neutralize mutant covers three classes, not all (P1-1).
- Cost in attention and API vs today's WORKBOARD flow: API cost is small and counted (section 20, no
  polling, flush batches). The real cost is the per-batch user read plus double bookkeeping. The
  per-batch reply requirement collides with the standing asleep-override and would stall coord during
  the hours most coordination work happens (P1-10); the attestation path is the fix.
- Which ledger wins when they disagree: issues for ownership/state, board for measurements/verdicts,
  audit flags mismatches, judge reconciles (section 14). Closed. The cross-check prefix scope should be
  stated (P2 above).

## What I tried and COULD NOT break

- The coordination model itself (one judge, comment-first leases, server-timestamp expiry, explicit
  dependency closure, mandatory classes, negative results published): consistent with the standing
  rules and the user's hosting/authority decisions. No contradiction found.
- Detect-and-refuse as the gate instrument: sound. A detector that fails closed on a deny hit and passes
  allowed content byte-identical is implementable and testable; the rewriter objection of round 1 is
  genuinely answered. I could not make a correct three-class detector leak a kit/personal/path literal
  that is IN its deny list and routed through gh_write.
- The private home (coord-tool, git init, no remote) with deny lists and real fixtures outside every
  repo and a committed-tree scan: I could not find a path that publishes a real deny literal through the
  stated C0 tree-scan, provided the scan covers the whole committed tree (the walker-scope gap P1-2 is
  about the PR tree, not the tool repo).
- The lease winner rule as a DETERMINISTIC function of server created_at: given the live comments, the
  earliest wins reproducibly; I could not make two readers disagree on the winner from the same server
  state. The breaks are in the write/crash sequencing (P1-7) and deletion (P2-3), not the rule.
- The nine-row table plus always-refuse / always-allow mutants: by construction they distinguish a
  stuck-closed from a stuck-open gate. I could not make a gate that always refuses or always allows pass
  both directions, provided the must-pass rows assert real staged output (P2-8).
- The per-batch sha256 byte binding for a SINGLE draft: a changed draft is refused; I could not make a
  stale single draft post. The multi-draft semantics (P2-6) and the override path (P1-10) are the gaps.
- The upstream prohibition via the reference allowlist: refusing a foreign owner/repo token is correct
  under the new policy (it is a NOTIFICATION control, not content neutralization), and it does not
  over-refuse our own repo or bare company words. I could not make an allowlisted local reference fail
  or a foreign notifying reference pass through the tool's own write path (the T3 path P1-9 is outside
  the tool).
- The ideas-only U_Lim label and the I_Lim authority label: honestly stated. I could not fault the
  CLASSIFICATION; the fault is that a named test overclaims enforcement of the U_Lim class (P1-11) and
  the authority residual omits the delivery window (P1-8).

## What I did not check

- The live repo state (current labels, issue templates, watchers, .gitignore for known-*.bin): no
  network used; the design's ground-truth table and refute B's measurements are taken as given.
- GitHub's exact auto-close semantics for a keyword in a commit arriving on default via a later merge
  (U_Lim until the C5 live probe); the gate fix P1-3 is needed regardless of the precise semantics.
- The live label-write behavior (gh CLI vs REST, missing label): U_Lim until C3, as the design states.
- A real concurrent claim on GitHub, token expiry mid-flush, the T3 harness connection's actual
  permission scope after a gh read-only reconfig, and whether request_secret supports in-memory
  secretRef delivery for a Python CLI on this harness (P1-8's preferred fix depends on it).
- The candidate C2 drafts' full text; I checked the gate's coverage and the control logic, not those
  notes.
- No code was written, no build, no game, no issue/PR created/edited/closed, no subagent.

## One WORKBOARD line for the conductor (not written by this refuter)

COORD: REFUTE-C-1 (second independent) = BUILD WITH CHANGES, C0 offline only; 0 P0, 12 P1, 10 P2.
Round-1 P0s substantially closed; partial closures: A P0-2 (evidence/graveyard fields), A P0-4
(commit-message keyword + binary/known-*.bin ungated), A P0-5/B P0-5 (secret delivery-file window),
A P1-2/B P0-2 (flush-crash two-winner), A P1-5 (journal id server-ts pre-post unbuildable), B P1-2
(T3 link agent write path). Two named tests cannot do the claim: donor-plan semantic test is a mock,
journal-before-post id cannot pass as written. Over-neutralize guard misses console phrases/character
names/note prefixes. Answer every P1 in text with a named failing test before C0. Note
COORD-ISSUE-REFUTE-C-1.md. Nothing posted.
