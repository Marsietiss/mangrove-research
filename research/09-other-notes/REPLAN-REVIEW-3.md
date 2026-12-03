# REPLAN-REVIEW-3: independent re-review of max/replan-fix (08f64d552 + c1244b1ac), Sonnet, 2026-12-01, paper + existing logs only

Verdict: **RUN OK** for one more ABAB (second launch, heavy spot); the switches stay OFF by default. NOT "256 lists contract safe" (section 6).
Tree: `ext\VIctory` branch max/replan-fix, `git diff 4d97b1b0d..max/replan-fix`. Line numbers are of that branch. No edit, build or run.
Labels: CODE (read in code) / LOG (existing victory.log, own script) / DOC (docs\contracts) / KIT / EXA / GUESS.
Sources used: code graph (`graphify explain` of line_moved: callers relay_worker, relay_land, settle; from_writers_checked <- submit; ask_once callers incl. settle_stale, ask_uncovered, ask_also; the snapshot is src-current, lines about 270 lower than the branch, used for callers only); kit graph (graphify-kit query on lists / submissions in flight: only page titles for ExecuteCommandLists and queues, no page that limits them; agrees with GX-A20 SILENT); Exa (Microsoft docs on GetWriteWatch: the reset flag form is the one that does not lose a write between read and reset, the separate-reset form can; ours uses the flag form, watch.rs `kernel_written`: CODE).

## 1. REPLAN-REVIEW-2 findings
- **P0-1 (landing rebuilt between asking and plan): CLOSED in code** (`checked_flow`, host.rs about 5780-5795). Order now: m0 = line_moves(), plan given back, reask, new plan, if its moves differ from m0 reask again, then the check. For a rebuild bump B (its put always comes before it): B before m0, the put is before the asking: covered. B after m0 and before the new plan's look at the line: moves differ, asked again (put < B < second asking): covered. B after the new plan's look: the check says Moved, second plan, so Wait. A bump cannot precede its put. CODE; I tried to break it and could not.
- **P1-1 (count was address overlap): CLOSED.** c1244b1ac `stale_against_title` compares the reader's CPU side with title memory by bytes after `batch.flush()`, leaving out declared ranges, in classes marked / uncovered / noted / none.
- **P1-2 (tests):** T1 now `flow_with_a_landing` with Plant InHolds / InAgain / AfterPlan and First Once / AskFirst / AskBeside; T2 rewritten with the m0 events; T6 red is quoted in the 12:30 board line (replan 23/0). Not re-run by me. The clear in `ask_once` and `off_counts_nothing` not re-checked: P2.
- **P1-3 (ASK_FIRST / ASK_BESIDE: asking older than the first plan, no `redo` for a landing nobody waited for): STILL OPEN.** The diff does not touch `redo` (host.rs 11331-11452). Sequence: the beside thread asks at t1 (11327, before P0 is made); a landing puts A at t2 > t1; its rebuild bump comes before P0's look at the line; P0 has no W1 (by_copy rebuilt), no Moved, no ask (the `Some(true)` path, 11500-11506). R reads old A. Both switches are off in the shipping config and in the replan runs (ask_first=0); replan_ask does not reach it. Fix: `redo` when line_moves changed since the beside start, or keep both off. CODE.
- P2-3: `LINE_TAKEN` fixes SENT_UNDER_N[10] (test present); the stale test is redone after a re-ask (`stale_after`).

## 2. Off = byte-identical?
CODE: with replan_ask, replan_take and replan_count all 0, `reask` is a no-op closure, `stale_after` short-circuits on `ask()`, `moves()` / `moves_of` are plain loads; no result changes. Extra work with switches off: one atomic add (`LINE_TAKEN`) per take, a `taken` field in SentPiece (only with under_others_counted), `lock_write` in `same_as_reference` (replan.rs 429; I did not open its body: GUESS that it is the old write() when not counting), a `counting()` load in `landing` and `ask_once`. `hash_sent_under`'s new condition (`moves !=  or taken !=`): with take off both move together, same result. Behaviour identical; the code is not bit-identical. Menu: three switches added to SWITCHES / ALL / OLD_PATH; choices[0]="0" asserted by a test.

## 3. Paths where a plan is taken, dropped, rebuilt; what the code is between ask and take
| path | closed? |
|---|---|
| P0 -> Moved -> P1 -> Send (`checked_flow`) | yes, section 1 |
| Moved twice -> Wait | yes: `wait_for_other_writers`, then `ask_once` again (11547) |
| plan None (by_copy empty / no pairs) | re-ask at 11547 (`from_writers.is_none()`), unchanged |
| first plan P0 made before the submission's ask | safe: a rebuild before P0's look has its put before the asking; after the look it is a move |
| beside / ask_first asking begun before P0 | **open (P1-3)** |
| settle_stale / late_blocked / relay_wait (`redo`) | they ask again themselves (settle_stale 10917 / 10927) |
| landing after the check, before the send | writers in P1 go over by queue order; writers dropped from P1 are all in title memory (put < bump < check): unchanged |
| Late::Write and texel read-backs (no `watch::landing`) | not in by_copy plans (overlapping texels refuse the plan); not in the count (REVIEW-2 miss 2) |
| second `stale_under_flights` after a re-ask (late_exact) | not idempotent: `merge_under_writes` runs again with a fresh `runs_left` budget and merges title bytes into writers' copies under flights (shadow.rs about 6039). It compares against the copy's reference, which the landing updates under `merging.write` (comment there), so a landing's bytes should not pass for title bytes. GUESS, no data: P2 |

**Can asking again CONSUME a write another reader still needs? Not as far as I could construct it.**
(a) A bit set by a title store between asking 1 and 2 is in asking 2's answer and noted with a number above any copy's taken number (`ask_rest`: `note_any(page, parts, now)`); notes only grow. (b) `ask_once_end` clears only `kept` and `ahead` (watch.rs about 1277), not `written`, so asking 1's notes stay. (c) Ask-early thread or any other asker between end and re-install: `Asking::hold_spans` makes other askers wait until the answer is in the journal (Drop notifies); the kernel reset is the flag form (EXA). (d) Other submitter threads: the submission lock is held, flights join only under it, the beside thread is joined first. (e) Landings never take the submission lock; a put during asking 2 is in its answer or sets the bit again for the next asking. (f) `ahead_asked` rises to the new number; this submission's refreshes come later (about 11580), so no copy took pages under the old number. Title stores: CP-A25 duty before the call kept; the extra asking can only add notes (extra copying = cost, not loss).
With `replan_take`: between take and rebuild a plan finds the writer by `peek` (same id), its bytes are final (fence done); the rebuild bumps after the whole merge (relay_land about 10205-10209, one relay thread). A check after copy_back_done and before the rebuild finds the snapshot gone: Unknown -> Stale -> Wait. Safe, costs a wait.

## 4. Is the stale count independent of the fix? Positive control
CODE: `compare_stale_pieces` reads the reader's CPU side and title memory directly (`read_into`) after the last refresh. Only the class label uses the journal; the COUNT does not depend on the asking. It covers only ranges P0 had and P1 dropped, in plans that end Send, in copies not in place. It can read false stale (a title store after the refresh), so a zero is not blind. It IS blind to: first-plan sends, the beside hole (P1-3), Late::Write, texels, in-place copies, mode-1 front-pass gaps.
Positive control exists (LOG, my script over the three replan3 runs, per-second lines): 256 lists, WC_NO_BACK 0: ask 0 had stale bytes in 117 of 183 lines (34.2 KB summed, none-class 14.5), ask 1 in 1 of 98 (0.185 KB). WC_NO_BACK 2: ask 0 90 of 183, ask 1 1 of 99. 32 lists: ask 0 only 10 of 184 lines (0.675 KB), ask 1 0: **the control is weak at 32 lists**, strong at 256. The compared volume at ask 1 is large (hundreds of KB summed), so the ask 1 zero is not vacuous. One launch each, one spot, 2 x 40 s per arm: not a picture result.

## 5. Contract map (rule ids from docs\contracts; the kit is silent where marked)
- **CP-A25** (duty: a submission reads at least every title write before its call; no bookkeeping of ours loses one): replan_ask 0 (default): BROKEN on the P0 path (a landing put after the asking is not in the journal). replan_ask 1: KEPT on every path traced except beside / ask_first (P1-3). Freedom after the call: unchanged.
- **LD-A1** (one copy, a GPU store changes the bytes in place; our copy-back is the emulation): same as CP-A25: broken for one submission on that path with ask 0, kept with ask 1 except P1-3.
- **WT-A1** (a title thread never blocks or faults on our bookkeeping): not touched. The extra `ask_once` costs submitting-thread time only; no guard is rearmed. KEPT (timing only).
- **GX-A20** (SILENT: nothing limits lists in flight; our cap is a resource measure that must never change an ordering or a told value; code map says HOST, no axiom behind the numbers): the fix does not touch the cap. KIT silent (graph query found no limit page). The "never change an ordering" duty is exactly what section 6 lists as open.
- CP-A2 (read moment, SILENT): nothing new leans on it. LD-A11 / MEM-A26: not touched; copy-back full keeps them.

## 6. Contract breaks that remain with 256 lists in flight and copy-back FULL (this fix touches none; from docs\contracts README section 5 and code maps)
1. GX-A21 / GX-A25: origin and flip are clock ticks at throttle level 0, so the title can reuse per-frame memory while an older flight has not read it. A deeper line makes the window longer; board 691 / 936 / 958: caps above 32 brought the mesh stretch in mode 1. VIOLATES.
2. CP-A25 / CP-A2 reader half: `stale_under_flights` covers writers only; a refresh for submission N+1 can replace bytes flight N has not read. VIOLATES, worse with depth.
3. CP-A20: CPU copy at submit, earlier than the GPU timeline; guarded by the card-steps read-through only.
4. LD-A7 / GX-A12: a blocking fence wait gives up after about 2 x 250 ms; longer waits at depth.
5. CP-A16 / GX-A22: throttle level 0; frame period unused.
6. LD-A1 / LD-A23: textures of kinds not read back never land.
7. MEM-A22 / A24: `copy_page_mappings` done at the call, not in queue order; its comment assumes earlier submissions ran, false with flights in the air.
8. GX-A1 / A16 (`forces()` at present releases unmet waits), WaitX stub, LD-A21 made-up query results, CP-A12 upload block lifetime.
9. LD-A13 / A14 dword merge (ASSUMES), LD-A15 (byte written by both sides, SILENT).
10. This branch's own: P1-3 beside hole; Late::Write / texels not in the count; replan_ask OFF by default, so the hole of section 1 is live in the shipped exe.
Plainly: the cap is HOST-only (GX-A20 has no axiom), and items 1-4 and 7 get worse with depth. Nothing measured says "contract safe"; the +1 ms raw cost and the eye result are separate questions.

## 7. Cheapest fair second test
Files in `tools-ab`: exp-replan.json, exp-replan-log.json, exp-replan-32.json, exp-replan-32-log.json (count-1 era, ask 1 take 0/1 pairs), and the replan3 set: exp-replan3.json (256, WC 0), exp-replan3-wc2.json (WC_NO_BACK 2), exp-replan3-32.json (32 lists). All on max/replan-fix, folder rel045-dev2-check\replan\play-coolfox, shop-front spot (-2029.14, -5326.99), ABAB ask0/ask1 x 40 s, take 1 in all, one launch each; the replan3 set ran once each (runs 130033, 130605, 134735).
A second launch plus the heavy arm: copy exp-replan3.json to exp-replan4-heavy.json, set `spot` to the heavy spot of exp-askfine-heavy-256.json (-2058.0, -5257.83, 5.99, 0; same pinned save data-9376), set `repeat` 2, keep replan_count 1 and take 1. Same diagnostics exe as replan3 (f5e88d00), no rebuild. Needs `tools\lock wait-idle --gate 20`, GAME-LOCK, C: above 20 GB, recorder on, env.txt checked for 256 lists. Read: "stale by BYTES" lines (ask 0 must be above 0 at the heavy spot or the control is empty there; none-class at ask 1 about 0), waits / check ms, paired frame time (earlier ask 1 cost +1.0 ms raw, drift flagged). About 14 min. No picture claim: the eye on ask 1 vs ask 0 is the next gate.

## Findings
| | what | fix |
|---|---|---|
| P1-3 (open) | beside / ask_first asking older than the first plan, no redo for a landing nobody waited for (host.rs 11331-11506) | redo when line_moves changed since the beside start; keep both off; test with a landing planted before P0 |
| P2-A | second `stale_under_flights` re-merges with a fresh `runs_left`; effect unmeasured | count "title wrote" waits at ask 1 |
| P2-B | count blind to first-plan sends, Late::Write, texels, in-place copies; control weak at 32 lists | say so in any report |
| P2-C | `ask_once` clear and off-counts-nothing tests not re-checked | small |
| P2-D | replan_ask OFF by default: the CP-A25 / LD-A1 break stays live in the shipped exe until the heavy-spot ABAB and the eye say go | decision |
Not checked: tests not run; `lock_write` body; ask 1 cost at the heavy spot; any eye result; kit pages beyond one graph query.
