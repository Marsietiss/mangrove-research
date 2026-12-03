# REPLAN-REVIEW-2: independent review of max/replan-fix (Opus, 2026-12-01, paper only)

Tree: `W\build-replan` at 095225d32 (e363a6cf8 count, 864f4adc2 replan_ask, 095225d32 replan_take; base 4d97b1b0d), clean. Line numbers are of that tree, `crates\victory-gpu\src`. No edit, build, test or run.
Labels: CODE / LOG (run `rel045-dev2-check\replan\bvh-runs\20261201-113019`: victory.log and env.txt, own script) / DERIVED / GUESS.
Sources: code graph (callers of `line_moved`, `landing`, `ask_once`: agree with the tree), tree, log, notes grep, docs\contracts. Kit and Exa not used: nothing outside our own code is asked.

## Verdict
- **Count: an upper-bound indicator, not the count that was asked for.** It intersects addresses. HACKS1-REFUTE-REPLAN C asked for the pieces whose copy *differs from title memory at the refresh*. It cannot prove that one wrong byte was sent.
- **replan_ask: INCOMPLETE.** It asks *before* the new plan is made. A landing that is rebuilt between the asking and the plan is dropped from the plan and is not in the asking. The order came from the refute itself ("ask_once before the next plan and check"; T2 "holds, unused, ask, plan, holds"), so the refute's prescription was wrong; the author built what it said. P0-1 (LD-A1, CP-A25 duty) stays open on a narrower window.
- **replan_take (E1): correct** in every interleaving tried. No lost wake, no missed plan.
- All off: same behaviour (a few loads and one thread-local read more).

## The numbers, corrected (LOG)
The quoted ask-0 mean (0.21 pieces / 0.47 KB, 69 of 128 lines) includes 62 loading and menu lines. Only lines with at least 11 takes a frame:

| arm | lines | any | pieces | KB | plans exposed | dropped pieces / KB | plans made again | waited |
|---|---|---|---|---|---|---|---|---|
| ask 0 take 0 | 66 | 64 | 0.373 | 0.784 | 0.146 | 2.64 / 13.5 | 0.97 | 0.293 |
| ask 1 take 0 | 118 | 83 | 0.119 | 0.175 | 0.040 | 3.66 / 19.4 | 1.02 | 0.308 |
| ask 1 take 1 | 118 | 54 | 0.086 | 0.050 | 0.021 | 3.40 / 21.3 | 0.88 | 0.143 |

(Per frame; the quoted 52 of 78 and 26 of 54 are a subset of these lines.) So replan_ask removes 68 % of the pieces and 78 % of the KB; with take 77 % and 94 %. Log overflow 0, settles 0. One launch, one spot; ask 0 is one phase only (no ABAB) and may still hold warm-up lines.
Waits per phase in order: 0.318 / 0.144 / 0.303 / 0.132 / 0.304 / 0.153 (take 0/1/0/1/0/1): E1 halves the waits in each pair, a clean result. Its frame time is not clean: raw take 1 minus take 0 by pair is -1.84 / -1.08 / **+0.93** ms, the phases drift in opposite directions, both FLAGGED. us/draw is lower in all three pairs (-0.19 / -0.04 / -0.18). 0.165 fewer waits x 6.4 ms (per-wait cost of the earlier run) is up to about 1 ms: in line with -0.8, not proof of it.

## 1. The count
**Exposed means** (replan.rs `exposure`): byte ranges of P0 that P1 does not hold for the same reader copy, cut with the ranges passed to `watch::landing` since the last `ask_once` began (watch.rs 1063-1065). Only plans that end in Send.
**Right:** Nothing and Wait are left out with reason (both re-ask, host.rs 11411-11414). P0 against P1 is per reader copy, so a piece now given by another writer counts as kept. No double count inside one plan: two writers of the same bytes are refused (5330). One landing in two submissions counts twice, rightly.
**It counts what is safe:**
1. *Landing noted after the clear, before the kernel is asked about that page.* The clear runs before `ask_ahead` / `ask_rest`; `landing` is noted before the bytes are put (land.rs 751, shadow.rs 3615). Part of the ask-1 residue.
2. *The reader has a `card_ahead` mark on A* (an earlier submission planned it): `nothing_new` says no (shadow.rs 6391) and `update` takes it whole from title memory (`resend_ahead` 5857) or leaves the card's bytes (`held_in` 5802). LOG: 35-37 marks taken whole against 35-38 card copies a frame, 24-29 marks standing. Possibly the largest safe share; not measured.
3. *Journal told some other way:* `VICTORY_ASK_EARLY=2` was on; its thread asks the hot 2 MiB pieces every 2 ms unless the standing asking covers the whole piece, and the standing asking answers from the live journal (`answer_ahead`, watch.rs 346).
4. *Reader memory the standing asking does not answer for:* not watched (copied whole, shadow.rs 6492); guarded views (the landing opens the guard, watch.rs 5569, and the next refresh asks); a range outside `ahead` (the kernel is asked at the refresh).
5. *Bytes that did not change:* `piece_at` gives first to last differing 4 KiB page cut to the piece (land.rs 735-751), `put_changed` first to last differing byte. KB is an upper bound.

**It misses:**
1. Noted before the clear, put after the kernel's answer. Microseconds per piece; small.
2. Puts that do not go through `watch::landing`: texels and read-backs (`read_backs_flight`, host.rs 8453, after `copy_back_done`, before the rebuild) and `Late::Write`. Overlapping texels refuse the plan (5317), so no Send. `Late::Write` is in no `by_copy`, so no plan sees it either (bottom-of-pipe words).
3. `landed_beside` is left out rightly: the journal is told, after the bytes are in.
4. Mode 1 with the front pass (`REFRESH_FROM_WRITERS=1`, `JOIN_PARTS=8` in env.txt): the pass refreshes bounding spans, the plan holds only the raw refreshes (5949). Gap bytes under writers are in no plan and so in no count. Known (MAX-STRETCH-1 #1, WHITE-FLASH A3), outside this branch.
5. Settle without relay: one thread under the submission lock, bump kept, 0 in the log. `ask_also` / `ask_uncovered` do not clear the log (ASK_FIRST / ASK_BESIDE, off here).

**Second asker:** `ask_once` is reached only under the submission lock or on the beside thread, which is joined first. OK.
**With a perfect fix?** Any fix whose last asking begins after P1's line look makes this count about 0 *by construction*: a dropped writer's landing ended before that look, so before the clear. It would then be blind to every other cause (coverage, journal, marks). Zero would not prove the fix; a byte compare can.

## 2. The fix
**Remaining path (P0-1, narrower).** `checked_flow` 5748-5755: `unused, replanned, reask, again`.
1. P0 = {W1->R over A, ...}. A take, or another flight's rebuild, moves the line: Moved.
2. `reask`: asking t2 stands. A's page is clean at t2.
3. The relay puts F1's A at t3 > t2 (title's own address, no journal note), `copy_back_done`, rebuild (10092-10094). A leaves `by_copy`.
4. `plan_from_writers` walks all steps first (10874), then takes the line lock (10876-10895): P1 has no A; its `moves` is the number after the rebuild.
5. Check: no move since P1; the stale test is over P1's writers only: **Send(P1)**. `from_writers` is Some, so 11412 does not ask.
6. Refresh of R over A: t2's journal says nothing. Old A for one submission.

The window is from the kernel's answer to P1's line lock. DERIVED, fits the log: with take 0 the first Moved is often the *take* and the rebuild follows within about 0.49 ms (one landing), so the window is hit more (0.040 plans a frame); with take 1 Moved means the rebuild is *done*, so a whole further landing has to end inside the window (0.021 plans, 0.05 KB). The share that is the safe case 1.1 cannot be separated from this log.
**Why the first plan is safe and the second is not:** first plan (11300) -> ask (11354-11379) -> check: what is rebuilt after the plan is a move, what was rebuilt before it was put before the asking. The second plan has the opposite order.
**Smallest complete fix (preferred, no extra asking in the usual case):** read `line_moves()` before the re-ask (m0). After P1 is made, if P1's `moves != m0`, ask again before the check. A rebuild after P1 is Moved -> Wait -> asked, as today. Moving the ask behind the plan is also complete but holds the plan open for an asking (about 0.1 ms), so more plans go to Wait (GUESS +0.03-0.04 waits, about 0.2 ms a frame at 13 rebuilds). Alternative: the refute's E3, `watch::wrote` of P0-minus-P1 after P1 (those bytes are all in title memory by then): complete, no kernel asking, notes only the parts; judge later.

**Asking's end, coverage, generation (tried, could not break):**
- `ranges` is the first asking's own vector (early + also; same one at 11410), so coverage is equal in every beside case.
- No refresh of this submission has been made at that point (front pass and steps come later); one made under an older number is taken again, the page gets a higher number (`ahead_asked = next_asking()`).
- Kernel bits reset by t1 are in the journal; the second reset adds, never removes. `ask_once_end` clears only `kept` / `ahead`; another thread asking in between holds its range (`Asking::hold`) and notes its own number.
- `settle_stale` (10802, 10812) and 11413 already end and remake the asking here; nothing keeps a reference to the old one.
- Not redone after the re-ask: `stale_under_flights` (11395). A title write found only by the second asking is a write after the submit call (CP-A25 freedom) or our own landing; its number stays above R's note, so the next submission puts it in. As 11413 today. P2.
- Side effect: R here is a PC-memory window whose mapping the card reads (0x98bc00000 + 4 MiB). A re-ask makes it take more landed pages in place. A itself is safe (F1's fence is done, earlier readers are behind it in queue order); neighbours in the page under other writers rest on marks (`held_in`). Needs the eye, as any change of refresh order here.

**Other path under an old asking:** `ASK_FIRST` / `ASK_BESIDE` on: the asking begins *before* the first plan and is kept unless `redo` (11366). A landing nobody waited for does not set `redo`, so P0 itself, or "nothing found", can be under an old asking. Off in this run (ask_first=0 in the log), but a live menu switch; replan_ask does not reach it. P1 for whoever turns it on.

## 3. What it would look like
LOG: the pairs line names the same four over and over (about 300 each, every other pair 12 or fewer): reader window **0x98bc00000 + 0x400000** under writers **0x98be71460, 0x98be72d70, 0x98be74680 (+0x1910)** and **0x98be5c460 (+0x5000)**. Dropped pieces average 5.1-6.3 KB, the size of these writers (0x1910 = 6,416 B). Notes (MAX-STRETCH-1 63-67, MAX-ALIASCARD-1): very likely per-entity bone palettes from a compute pass (100 x 64 B + 16; their guess from size and fit with stretched peds and cars). DERIVED: almost all exposure is **skinning palettes in the write-combined hot window**, not guards, constants or textures. Not confirmed per exposed piece: the count keeps no addresses.
Picture (GUESS): one ped or car drawn by *one submission* with bones of an earlier frame. Exposed KB per piece is 2.1 / 1.5 / 0.6, less than a palette, so a mix of new and old bones is possible: a limb stretch, a jump, or a mismatch between passes (depth or shadow against colour) for one frame. Healed at the next submission that refreshes the window. Upper bound at 30 fps: 4.4 plans a second with ask 0, 0.6 with ask 1 + take 1. It fits a one-entity one-frame glitch; **it does not explain a full-height wedge or a white flash.**

## 4. E1 (replan_take)
**Claim true.** All changes of `by_copy` / `written`: joins (10396-10398, 10580-10582; under the submission lock the planner holds, so never between plan and check), the relay's rebuild (10092-10105), the settle without relay (10654-10655). Between take (6919) and rebuild the relay changes only `settling, taking, in_hand, landing` and the floor. One relay thread (6730); its jobs (`land::each`) do not touch the line.
- *Plan before the take, check after it:* the same plan as one made after (writers by `peek`, same id; else NoWriter -> Wait). Bytes: the writer's fence is done, its card buffer final; merges never write it.
- *Check after `copy_back_done`, before the rebuild:* a small writer's snapshot is gone, `same_as_reference` None -> Unknown -> **Stale -> Wait**, where the take's bump gave Moved -> Again. Safe; costs a wait if the page was touched ("could not tell" is 0.00 in the log).
- *Second landing:* its rebuild bumps; a take alone changes nothing. *Texture landing:* overlapping texels refuse the plan until the rebuild. *Title told before the rebuild:* its CPU writes then come after this submit call (CP-A25). *Settle with relay:* only waits. *Two relay threads:* there is one.
- *Wakes:* nothing waits on `LINE_MOVES`; the condvars are separate and unchanged.
- P2: `SENT_UNDER_N[10]` reads the counter and undercounts with take 1; the comment at 5383-5394 still says three places.

E1 neither adds nor removes an exposure by itself; it shortens the remaining window's hit rate.

## 5. Must-fail tests (read, not run)
- **T1** (`refresh_after_a_plan_made_again`): real. With `reask()` out of `checked_flow` it is red (0 bytes). But the landing is planted inside `holds`, *before* the re-ask, so it **cannot see the remaining hole**. Planted in the `again` closure (after the re-ask) today's fix takes 0 bytes: the missing must-fail. In parallel runs another test that ends the asking can turn it green; single-threaded only.
- **`t1_fails_with_replan_ask_off`**, **`without_the_switch_...`**: good controls.
- **T2**: red if the ask is removed or moved, but **pins the wrong order** as "the whole claim". Must change with the fix.
- **T3**: red if `line_moved_in`'s condition goes. Its "must-fail" leg skips the bump *in the test* and asserts the bad value: it passes whatever the code does. A `line_moved` that ignores the switch is not seen.
- **Source pin**: red if a bump call is removed; green if it is moved out of the lock or ahead of the clear. Weak.
- **Count tests**: arithmetic and the hook in `watch::landing` are tested. The clear in `ask_once` is **not** (the test calls `own.asked()` on a private one): taking watch.rs 1063-1065 out leaves all green and makes ask 1 read high.
- `off_counts_nothing` checks a lock, not that off counts nothing.

## Findings
| | What | Fix |
|---|---|---|
| **P0-1 (still open, narrower)** | Ask, then plan: a landing rebuilt in between is sent under the old asking (5748-5755, 10874-10895) | m0 before the ask; if P1.moves != m0 ask again before the check; T6 = T1 with the landing in `again` |
| **P1-1** | The count is address overlap, not stale bytes; the compare that was asked for was not built; with a correct order it is 0 by construction | byte compare, below |
| **P1-2** | T1 cannot see the hole, T2 pins the order that causes it, the `ask_once` clear is untested | section 5 |
| **P1-3** | ASK_FIRST / ASK_BESIDE: asking older than the first plan, no `redo` for landings nobody waited for | `redo` if `line_moves()` changed since the beside asking began; keep both off until then |
| P2-1 | Ask-0 baseline quoted 40 % low (loading lines) | table above |
| P2-2 | E1's -0.8 ms: raw pairs -1.84 / -1.08 / +0.93; waits halved in every pair | more repeats, ask equal in both arms |
| P2-3 | Stale test not redone after the re-ask; comment 5383; SENT_UNDER_N[10]; T3's must-fail leg; source pin | small |

## Exact next step
1. `checked_flow`: the m0 rule. T6 red on 095225d32 first; T2 rewritten (`holds, unused, replanned, ask, plan, [ask if moved], holds`).
2. Count 2, same switch, count only: keep the P0-minus-P1 pieces; after the last refreshes (`batch.flush()` in `submit`) and before the sends compare, per piece, the reader's CPU side with title memory outside `held_in`. (No flight writes these bytes any more, so title memory stands but for title CPU writes.) Count stale pieces and bytes, split into: had a mark before the refresh / not covered by `ahead` / page noted by the journal / none of these (the only class that may be stale). Top 4 by reader start, writer start + length, first stale offset. Must-fail: ask 0 must show stale > 0 at some point; else P0-1 was never reached here and replan_ask is insurance only.
3. One run, ABAB: ask 0 / ask 1 / ask 1 + m0 (take 1 in all), then the user's eye. No picture claim before that.

## Contract
CP-A25 duty and LD-A1: broken on the path of section 2 (a GPU store older than S in queue order is not in what S reads); kept on every other path tried. LD-A11 (REF to MEM-A26): not touched. SILENT (read moment, CP-A2): nothing new leans on it. Title-visible: replan_ask changes only which bytes S reads, towards the console; replan_take nothing.

## Tried and could not break
Coverage of the second asking; kernel bits lost between askings; two askings in flight; double count within a plan; a dropped writer still in the air (`by_copy` is rebuilt from the flights left); E1 in all orders above; a switch flipped live (counts only).

## Not checked
Tests not run. Share of marked, covered or early-noted pieces among the exposed (no data). Whether palettes are what the exposed pieces hold (pairs line and sizes only). `merge_under_writes` after a re-ask beyond its first half. SUBMIT_SPLIT on. The 32-list run. Kit pages, Exa.
