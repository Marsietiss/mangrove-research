# COORD-ISSUE-REFUTE-B-1: independent refute of COORD-ISSUE-DESIGN-1

Lens (b): cost, evidence, and whether the tests can fail. Refuter is not the author.
Documents only: no code changes, no builds, no game, no writes to GitHub.

Verdict: **BUILD WITH CHANGES** (C0 only, offline, until every P0 is answered in the text
with a named failing test). The idea is sound and fills a real gap (leases and dependency
closure are prose today); the design as written cannot enforce what it claims, and its two
load-bearing controls (scrub, lease) would pass with the property false.

Classification is used throughout: H_Lim (proven hardware), I_Lim (implementation), U_Lim
(understanding). No claim below is H_Lim.

## What was read and measured

Read: COORD-ISSUE-DESIGN-1.md (all), CONDUCTOR.md, CLAUDE.md, AGENTS.md, PROJECT.md,
MAX-MORNING.md, WORKBOARD.md tail, tools/scrub_code.py, tools/scrub_findings.py,
tools/README-testing.md, build-zc-public/docs/zero-copy-coordination.md.

Measured (read-only, gh 2.105.0, no writes):

| fact | evidence |
|---|---|
| Repo labels are only the 10 GitHub defaults; no `coord:*` label exists | `gh api repos/Marsietiss/Mangrove/labels` |
| One account is authenticated for every agent: `Marsietiss` | `gh api user` |
| Rate limit 5000/h, 4993 remaining at refute time | `gh api rate_limit` |
| The public tracker is user-facing: issue #8 is a third-party bug report, issue #1 is ours | `gh issue list --state open` |
| W is not a git repo (`.git` holds only `hooks/`, no HEAD); `tools/` is untracked in ext/VIctory and mangrove | `git -C . rev-parse` fails; `git ls-files` |
| `tools/scrub_code.py` has no refusal path: it rewrites in place and always exits 0 | scrub_code.py:46-69 |
| The game-title pattern exists only in `tools/scrub_findings.py:24`, not in scrub_code.py | grep |
| Existing tool convention: board lines are printed, not written | README-testing.md:21-22 |

Not measured (and the design does not resolve): whether `gh issue edit --add-label` or the
REST labels call is used, and what each does with a missing label. This is the first real
write path in C3 and it is untested.

---

## P0 findings

### P0-1 The scrub gate cannot refuse what it claims, and it is pointed at the wrong tool [I_Lim for the literal classes, U_Lim for semantic ones]

**Attacks:** control 4 (unscrubbed draft refused), the "critical control" of the design
(COORD-ISSUE-DESIGN-1.md:66-72).

**Sequence (the test passes while the gate is false).** The design says "Reuse the neutral
replacements already in tools/scrub_code.py" (line 69). That file is a rewriter: it applies
`LITERAL`/`REGEX` replacements, writes the file, prints "scrubbed N files", and never exits
non-zero (scrub_code.py:46-69). Its pattern table (18-44) has no game-title pattern at all
(the title pattern lives only in scrub_findings.py:24), no local-path pattern, no
donor/port-plan detection, and its walker only visits `crates/`, `docs/`, `apps/` with
suffixes `.rs`, `.md`, `.toml` (47-52). A draft held as a `.txt` temp file, or passed as a
string, is outside even that scope. So: the judge writes a draft body that names the title
and describes a donor port; the gate applies these patterns, finds nothing, returns
"clean"; `--post` runs; the public issue carries both. The must-fail test in the design
only says "a deliberately UNSCRUBBED draft" (line 92); if it is built from a personal
handle or an SDK string, it fails correctly, and the suite is green while the two most
likely leaks pass. Worse, the gate rewrites rather than refuses, so the posted text is not
the text the user was shown (line 52): the user approves "the title texture ...", the gate
rewrites it to "the texture ...", and something else is published.

**Smallest fix:** (1) the gate is detect-and-refuse, never rewrite, so the approved text
equals the posted text; (2) deny patterns live in a file outside the repo, covering the
title, the console name in prose (not the functional identifiers the public base keeps,
design line 70), the SDK version and path strings, local paths, handles, and a port-plan
list; (3) one must-fail case per class, named; (4) the gate covers every user-supplied text
field, not only publish: claim note, renew comment, close reason (line 57 currently posts
`--reason` with no gate), link-pr text; (5) the user sees every batch, not only the first
(line 107); (6) say plainly that semantic port-plan detection is U_Lim and the per-batch
user read is the real control for that class.

### P0-2 The lease is not exclusive under a concurrent claim, and it is stored in text the holder can edit [I_Lim]

**Attacks:** controls 1 and 2, and the whole claim flow (lines 29-30, 53).

**Sequence (two agents, one task).** Agent A and agent B are launched together on the
same task. At 12:00:00 both run `claim 12`: each GETs the issue, each sees no
`coord:claimed` label and no expiry comment, each PATCHes the label, each POSTs its expiry
comment. Both proceed. The control "a second claim on a LIVE lease is refused" is a
sequential test (A claims, then B runs), so it passes; the real race, which is the reason
for a lease at all, is never tested. GitHub has no compare-and-set on labels or comments,
so the design's "label + assignee + an expiry comment" (line 29) is three non-atomic
writes with no winner rule.

There is a second, independent break: the lease state is free text. The expiry lives in a
comment body the holder can edit, and the dependency list lives in the issue body
("rests on #N", line 46) which the holder can edit. Sequence: A holds #12; at 12:50 A edits
its expiry comment to 15:00; B's claim at 13:10 is refused, though A may be gone.
Separately: A rests on #5; at close time A edits "rests on #5" out of the body; `close
--state checked` passes with #5 unchecked (control 5 defeated by an edit, not by a bug).
And `--agent <name>` is free text, so B can claim as "MAX".

**Smallest fix:** the lease is the earliest live claim comment, judged by the server
`created_at`, never by text: claim = POST comment; then GET comments; if my comment is the
earliest live one, I hold it; otherwise I stand down and say so in one comment. Expiry =
latest claim/renew `created_at` + lease-min, so editing cannot extend it and renew is a new
comment. Dependencies are a tool-written structured comment (one machine-readable block),
read back at close, never parsed from the body. Tests: two interleaved fake clients both
claim, exactly one proceeds; a body edit removing the dependency does not change the close
result; an edited expiry comment does not move the expiry.

### P0-3 Eight of the nine controls have no positive counterpart, and no test is named, so a gate stuck closed is green [U_Lim, cheap to fix]

**Attacks:** the whole control list (lines 88-98) and the C0 stage claim (line 101).

**Sequence.** Take the delivered tool and replace every gate with `refuse` (a one-line
mutation). Control 1 passes (second claim refused), 3 passes (close refused), 4 passes
(unscrubbed refused), 5, 6, 7, 8, 9 pass. Only control 2 (expired lease reclaimable) is
itself a positive. The design says "Each control has a named test and a positive
counterpart where relevant" (line 98), but names no test and lists no counterpart except
control 2. A suite that cannot distinguish "refuses the bad case" from "refuses
everything" proves nothing about the gate. The same is true in the other direction: no
"always allow" mutant is named either, so a gate wired to the identity function is caught
only by the must-fail rows, which do exist, so that direction is partly covered.

**Smallest fix:** a 9-row table in the design: control id, must-fail case, must-pass case,
and the mutation that must be caught. Add both mutants to the suite: "always refuse" must
fail at least one must-pass row, "always allow" at least one must-fail row. Name the test
functions in the design, not just in the code.

### P0-4 "One commit each" has no home, and putting the tool in the public repo publishes the deny lists and the test fixtures [I_Lim]

**Attacks:** the stage plan (line 100), the publishing rules.

**Sequence.** `tools/` is untracked in every repo checked; W is not a git repo (measured:
`.git` holds only `hooks/`). The public base carries only `tools/victory-mcp`; the private
fork has issues disabled (design line 18), but its code line is still a repo. So C0 cannot
be "one commit" until the design names the repo and branch. If the named home is the
public repo, then the tool source carries the deny patterns (the title, the console name,
the SDK version string) and the must-fail fixtures carry the same strings in cleartext:
the first commit publishes exactly what the gate exists to hide. This is true even for a
correct gate, because the test data must contain a violating sample.

**Smallest fix:** name the private home (the private code line, or a small repo under W
that never pushes); keep deny lists and fixtures outside it and load them by path at run
time; if the engine itself is to be public, it ships without lists, and the public test
suite covers only synthetic classes (a fake proper noun, a fake path) that do not name
anything real. Add to C0 a check that the committed tree contains none of the deny
literals.

### P0-5 "Only the judge closes" is a protocol, not a permission, and the contract map calls it KEPT [I_Lim]

**Attacks:** control 3 (close without the judge token refused), the authority decision
(line 12), the contract map row (line 78).

**Sequence.** The design never defines the "judge token" (line 58). Whatever it is (a
flag, a constant, an env var), it runs on the same PC under the same GitHub account
(measured: `gh api user` = Marsietiss for all agents), and every agent can set an env var,
read a constant or delete a label. So an agent can run `close --judge`; nothing in GitHub
distinguishes it from MAX. The control only proves that an invocation that omits the flag
is refused. It is a mock of authority, not authority. The same is true of labels: anyone
with triage can add or remove `coord:claimed`; the lease is cooperative.

**Smallest fix:** relabel the row I_Lim in the contract map ("protocol-only; any agent
with the shared account can close; audit surfaces it"), require the close comment to carry
a judge marker and the judge identity, and have `audit` list every close or label change
whose comment marker is not the judge, plus every lease comment whose `updated_at` differs
from `created_at` (an edited lease). Do not claim KEPT.

---

## P1 findings

### P1-1 The user-draft gate is one-shot and has no artifact [I_Lim]

Line 107 gates only "the first real batch". After that, `--post` needs only the judge's
flag. Sequence: batch 2 contains a semantically leaky draft (port-plan wording the literal
gate cannot see, see P0-1); the user never sees it; it posts.
Smallest fix: the user gate is per batch, always; `--post` requires `--draft <path>` whose
sha256 matches the text that would be posted, and dry-run writes that file; refuse when the
draft changed after the user read it. State plainly that "the user saw it" cannot be
proven by the tool (I_Lim).

### P1-2 Dry-run is not total: board-sync and link-pr can write without --post, and link-pr bypasses the allowlist [I_Lim]

Design line 49 promises "Nothing is posted without an explicit --post". Line 61 has
`board-sync` append a WORKBOARD line (a write) with no `--post`; line 56's `link-pr` falls
back to `gh` (a write) with no `--post` and takes a bare URL, so an upstream PR URL is not
checked against the allowlist of line 63 (the allowlist only guards the repo the tool
talks to, not a URL a user supplies). Also, a Python CLI cannot call the T3 MCP tools
(they are agent tools), so the "uses the T3 link tools where available" branch is
unreachable from the tool and the agent will do that step outside the tool, outside its
gates.
Sequence: `coord.py link-pr 12 https://github.com/<upstream>/VIctory/pull/9`; the tool
comments that URL on the public issue, pointing readers at the upstream repo, and the
allowlist never sees it. Or: `coord.py board-sync` on a dry run changes the board that all
agents read.
Smallest fix: every mutation takes `--post`, including board-sync and link-pr; link-pr
parses owner/repo from the URL and refuses anything but the allowlist; dry-run prints the
exact call list and the exact bytes it would post or append.

### P1-3 Multi-step writes have no defined state, and the rate-limit answer (caching) is the hazard [I_Lim]

Claim as designed writes label, then expiry comment (or the reverse). If call 2 fails
(rate limit, 5xx, token expiry mid-batch), the state is "label claimed, no expiry". A
later reader must choose: missing expiry = live (task stuck until manual release) or
expired (second lease while A works). Both are wrong and the design picks neither.
Publish has the same shape: create issue succeeds, label write fails, so the issue exists
with no `coord:*` label and `status`/`audit` never see it; if the title carries a coord
prefix it is visibly half-done, otherwise it is invisible.
Separately, line 110 says rate limits are "handled by caching". A cached GET of lease
state is exactly how control 1 dies: A claims at 12:00; B's process served a cached
"unclaimed" at 11:59 and proceeds; both hold.
Smallest fix: order writes so the lease is the comment (P0-2); every multi-step write gets
an idempotent repair step and `audit` detects half states (coord-prefixed issue without a
label; claim comment without a label; label without a claim comment); never cache issue,
label or comment reads, cache only immutable values. Test with a fake transport that fails
at call 1, 2 and 3 and check the repair.

### P1-4 Dependencies are checked only at close, so work is wasted, and "blocked" has no state transition [I_Lim]

`publish --rests-on N` (line 50) does not say whether the task starts `coord:blocked`
(line 41 defines blocked as "a resting rung is not checked"), and nothing refuses a claim
on a task whose dependency is unchecked. Sequence: #20 rests on #19 (unchecked); #20 is
published as `coord:open`, claimed, built; #19 is refuted; #20's work is wasted and its
close is refused because refuted is not checked.
Smallest fix: publish with an unchecked dependency starts `coord:blocked`; claim refuses
blocked; the judge (or `audit --unblock`) moves it to open when the dependency closes
checked; decide what a refuted dependency means for a dependent (see P2-4); test both
transitions.

### P1-5 Label bootstrap is missing; the first claim write is the first test of it [U_Lim until one C3 test]

Measured: no `coord:*` label exists today (only the 10 defaults). The design assumes nine
labels (lines 37-44) and C0 is offline, so nothing creates them. It also does not say
whether the tool uses `gh issue edit --add-label` (which validates against the repo label
set) or the REST labels endpoint (which may behave differently). Sequence: C3's first real
claim fails at the label write, or silently creates nine default-coloured labels with no
description, which then are not audited.
Smallest fix: an idempotent label-create step as a C3 precondition, one call per label,
with a test for "label absent" that asserts one clear error and zero partial writes, and a
positive control after creation.

### P1-6 The public tracker is user-facing, and the public issue cannot stand alone as a work item [I_Lim, with a value cost]

Measured: issue #8 is a third-party bug report, issue #1 is ours; the tracker is the
support surface. The design adds an internal backlog to it. Because the scrub gate strips
exactly the content that makes a task actionable (file:line, port ids, switch names,
measurements), a public issue cannot be the work item: an agent still reads the private
note and the board. Example: the L5 PB-14 task (design line 103) can be published only as
"bounded-statement gap", with no file:line, so the issue is a pointer, not a specification.
So the set of claims is real, but the content of work stays private, and the tracker
carries a lossy mirror. There is a second ledger and no precedence rule: if MAX writes a
board verdict "parked" and issue #12 stays `coord:claimed`, which wins? The design never
says, and both are read by agents.
Smallest fix: declare the precedence in one line: issues are authoritative for ownership
and state, the board for measurements and verdicts; `board-sync` is the only writer of
coord board lines; `audit` cross-checks every open issue against a board line and every
close against a verdict line, and reports mismatches; add a coordination issue template
so users see it is internal. Count the double bookkeeping in the cost section (see P2-1).

### P1-7 Control 8 does not test evidence, only the presence of a field [U_Lim]

"Dead asserting a hardware limit without H_Lim evidence is refused" (line 96). What is
"evidence"? If it is a free-text flag, the test passes with `--evidence "measured"`.
Sequence: `close 30 --state dead --class H_Lim --reason "the card cannot do this"
--evidence "proven"` posts a hardware impossibility with no artifact, against the standing
H_Lim rule. Conversely, `--class U_Lim --reason "not possible ..."` asserts an
impossibility and passes, because the tool reads the flag, not the prose.
Smallest fix: `--class H_Lim` requires `--evidence <ledger row id | note path:line>` and
the tool checks the artifact exists and contains a measurement or a contract citation; a
must-fail case where the evidence string is not resolvable; and a rule in the design that
impossibility wording with a non-H_Lim class is refused or flagged. State the semantic
limit as U_Lim.

### P1-8 Control 9 gates a declaration, not a run task [I_Lim]

"An agent lane cannot be assigned a game-run task" (line 97). The tool can only know a
task is a run task from a `--lane` flag chosen at publish. Sequence: a note says "measure
the settle wait in one launch"; it is published without `--lane run`; an agent claims it;
the agent now holds a run task, exactly what the rule forbids. The control passes because
it tests the flag.
Smallest fix: require `--lane` on every `--post`, make `run` a lane the tool refuses to
assign to any `--agent` (judge only), and state the residual bypass: the lane is a
publication-time declaration and the tool cannot read intent (I_Lim). Add the positive
control (judge may hold a run task).

---

## P2 findings

- **P2-1 Cost is not the API; it is attention, and a cheaper path buys the same
  coordination.** Measured budget: 5000/h, 4993 free. Per operation: publish 2-3 calls,
  claim 4 (GET issue, GET comments, POST comment, PATCH labels), release 2, renew 1-2,
  close 4 + one GET per dependency, status 1 + one comments GET per claimed issue, audit
  1 + two per open issue, board-sync 0. A 9-agent swarm doing 30 operations plus two audits
  an hour is well under 300 calls. Wall clock is 1 second per call at most (a close with
  six dependencies is about 6 s). The new cost is human and agent attention: ~3-5 extra
  commands per task plus a board line per state change, on top of the board tail every
  agent already reads. The cheaper path that keeps the gains (leases, expiry, dependency
  closure) is a local state file (JSON/TOML in W) with the nine controls fully offline,
  plus a rendered snapshot published as a doc (the form `docs/zero-copy-coordination.md`
  already uses). The user chose issues, so the hybrid is: local lease state authoritative,
  public issues the visible record. If issues are the single state, add no polling: the
  design has no poll loop today and must keep it that way (a per-turn status in nine agent
  loops is the only way this reaches the limit).
- **P2-2 Renewal starvation.** `renew` is unbounded (line 54); an agent can hold a task
  forever. Cap renewals (for example 3) or require a judge to renew past the cap; audit
  lists leases renewed more than twice.
- **P2-3 Reclaim must replace the assignee.** GitHub allows several assignees; the design
  says "label + assignee + expiry comment" (line 29) but not that a reclaim removes the old
  assignee. Test that after reclaim the old assignee is gone, not just that the label moved.
- **P2-4 Refuted dependency deadlock.** A rests on B; B closes `refuted` (terminal, not
  checked); A's `checked` close is refused forever because "unchecked dependency" (line 93)
  does not distinguish terminal from open. Decide: terminal closes count as resolved, or A
  must be re-scoped.
- **P2-5 Other actors and lifecycle events untested.** A human user commenting on or
  editing a coord issue, a label rename (filters break), an issue transfer, an archived
  repo, a claim on a closed issue. Pick two and test.
- **P2-6 Board write convention conflict.** Existing tools print the WORKBOARD line and do
  not write it (README-testing.md:21-22); `board-sync` writes. Line 61 also says "ASCII
  bytes via shell" (correct for the legacy file), but the design should follow the existing
  print-only convention unless the user approves a direct writer, and should define the
  session prefix for coord lines.
- **P2-7 Clock source.** Lease expiry from the local wall clock is wrong on a second
  machine (T3 linked environment) and at the boundary (claimed at exactly expiry). Use
  server timestamps only; test the boundary.

---

## Control by control

| # | control | real gate or mock | offline? | positive control | passes if the claim is false |
|---|---|---|---|---|---|
| 1 | second claim on a live lease refused | predicate over injected state; live atomicity untested | yes, with a fake | no (must-pass claim missing) | yes, under two concurrent claims (P0-2) |
| 2 | expired lease reclaimable | same | yes | is the positive for 1 | passes even if the old assignee stays (P2-3) |
| 3 | close without the judge token refused | mock: token undefined, shared account | yes | no | yes, with any agent setting the flag (P0-5) |
| 4 | unscrubbed draft refused | mock of a rewriter, not a detector | yes | no (clean draft must post) | yes for the title/port classes (P0-1) |
| 5 | checked with an unchecked dependency refused | predicate over editable text | yes | no | yes, after the body is edited (P0-2) |
| 6 | repo outside the allowlist refused | real, if every call is chokepointed | yes | no (Mangrove must pass) | not via the tool; link-pr URL bypass (P1-2) |
| 7 | graveyard close without reason/class refused | predicate over flags | yes | no | a class flag with no evidence passes (P1-7) |
| 8 | dead H_Lim without evidence refused | predicate over a free-text field | yes | no | yes, with a fake evidence string (P1-7) |
| 9 | agent lane cannot take a run task | predicate over a publish-time flag | yes | no | yes, publish without the lane (P1-8) |

Answering the C0 question directly: no control needs the live API to *execute*, but only
control 6's predicate is the real gate end to end. Controls 1, 2, 5, 7, 8, 9 test state
logic; 3, 4 test a mock; and the live behaviour of labels, comments and permissions is
first exercised in C3, after C0 is declared done. So "all nine run offline" is true and
C0's claim that the controls therefore protect the public surface is not.

## The six questions, answered

1. **Can each control fail?** See the table. The suite can be green with a gate that
   refuses everything (P0-3) and with the title leak posting (P0-1). The controls that
   need the live API in substance, not just in a fake, are 1 (atomicity), 3 (identity),
   5 (editable dependency record), 7 and 8 (evidence semantics), 9 (publication flag).
2. **Is the dry-run default real?** No. `board-sync` writes by default; `link-pr`'s gh
   fallback writes by default and accepts any URL; every multi-step write has an
   undefined half state; a 5xx or rate limit between steps leaves a label without an
   expiry, which is either a stuck lease or a second lease depending on the reader. There
   is no repair step (P1-2, P1-3).
3. **Cost.** API cost is small (a few hundred calls an hour at the stated scale; 4993 of
   5000 free); wall clock is seconds; the real cost is attention and a second ledger.
   Cheaper path: local state plus a published snapshot (P2-1).
4. **Evidence.** One repo, one token, one identity, one lease duration; labels absent
   (measured); label-missing behaviour unknown; no second human actor, no label rename, no
   transfer, no archived repo. Measured: the four ground-truth rows and the rate limit.
   Guessed: caching, "no game impact" (true), disk (negligible), and that the tests named
   in line 98 exist (they are not named).
5. **Value.** Real gain: machine-checkable leases, expiry and dependency closure, which the
   board cannot do. Real cost: a second ledger with no precedence rule, a public tracker
   mixing internal tasks with user bug reports, and a public issue that cannot carry the
   private work content so agents still read notes and the board. Add the precedence rule
   and the cross-check (P1-6), and count the double bookkeeping.
6. **Stages.** C0 to C4 can be one commit each only once the home is named (P0-4). C3 is
   the first public write and has no stage-specific must-fail tests; its controls were
   tested against a fake in C0. The user gate is one-shot and has no artifact, so it can be
   bypassed after the first batch (P1-1). Nothing in C0 or C1 posts, which is correct.

## What I tried and could not break

- The allowlist as a single chokepoint: if every network call goes through one function,
  the hardcoded allowlist holds; I could not bypass it, I found only the link-pr URL path
  outside it (P1-2).
- The rate limit as a cost problem at the stated scale: could not break it; 4993 free, and
  the per-operation counts are small. It only breaks if status is polled.
- Offline testability: could not break it as a concept; a recorded fake transport (capture
  the C1 responses as fixtures) plus failure injection at each call index makes the nine
  testable offline. Nothing here is H_Lim; the C0 claim needs restating, not removing.
- The expiry concept itself with server timestamps: could not break the logic; only the
  storage (editable text) and the write order.
- The user's hosting decision: not mine to break; the constraints it creates (public
  surface, user tracker, private content) are findings, not objections.
- The scrub replacement table as a starting point: could not break the replacement
  approach for code trees; it is the wrong instrument for a refusal gate and for drafts.

## What was not checked

The live label-write behaviour (missing label: gh CLI vs REST), a real second claim under
concurrency on GitHub, token expiry during a multi-step write, a comment edit's effect on
the fake reader, the two open issues' labels after any coord activity, and whether the
private fork could host a second tracker. No writes were made; gh was read-only. No code,
builds or game.

## One WORKBOARD line for the conductor (not written by this refuter)

`COORD: REFUTE-B-1 = BUILD WITH CHANGES (C0 only); 5 P0 (scrub gate not a gate; lease race
+ editable text; 8/9 controls have no positive; no repo home + denylist/fixture leak;
authority claimed KEPT but I_Lim); P1 x8; P2 x7; note COORD-ISSUE-REFUTE-B-1.md`