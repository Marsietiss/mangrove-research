# HACKS1-REFUTE-REPLAN: independent refute of idea 1 of ZEROCOPY-HACKS-1 (Opus, 2026-12-01, paper only)

No build, cargo, game, post. Tree read: `build-wcnb` 4d97b1b0d, `crates\victory-gpu\src` (line numbers are of that tree). Labels: CODE / MEASURED (existing logs, own script) / DERIVED / GUESS / KIT (rule ids of docs\contracts).
Sources, short: CG = code graph (src-ondemand, its lines are about 25-75 higher), T = tree, L = logs, N = notes grep, K = kit graph.

## Verdict: **BUILD WITH CHANGES**
The race is real and the 2.2 ms is on the submitting thread. But the retry as proposed turns a path that re-asks the write watch (WAIT) into one that does not (SEND), and there is a smaller change that removes most of the race with no extra try. Order: **(1)** re-ask after a plan is made again (a hole in today's tree, not only in the proposal); **(2)** no counter bump at the relay's take; **(3)** more than 2 tries only if the waits are still above 0.05 a frame after (2).

## Numbers checked (L; last 100 one-second lines, means; run 20261201-084745 unless said)
| | author | mine |
|---|---|---|
| waits a frame / ms a frame | 0.32 / 2.13 | 0.347 / 2.21 (correct, medians 2.13) |
| plans made again / found nothing | 1.0-1.3 / - | 1.13 / 0.030 |
| of plans made again and not empty, second one fails | - | **0.347 / 1.10 = 32 %** |
| per wait: flights in the air / needed / landing in hand only | 5-7 | 5.7 / 3.6 / 16 %; 6.4 ms a wait |
| "stood waiting" | 2.1, all of it | 2.215; correlation with the waits per second 0.99: yes, all of it |
| the ten other reasons | 0.00 | 0.00 in all 100 lines; "could not tell" 0.00 |
| other runs | N2 | 084256: 0.27 / 1.27; c0 0.51 / 2.55 and 0.44 / 2.76; wcnb256 0.16 / 0.61; togg-off 0.02-0.04 / 0.03-0.07 |
Correction: "256 lists" is an effective cap of **512** (and "32" is 64): `late_most()` doubles with SETTLE_ROOM (T host.rs 4127; the drain line prints cap 512 / 64).

## A. Is the race real, and what does the WAIT protect?
**Real** (CG + T). `LINE_MOVES` is bumped at exactly three places: relay take 6883, relay rebuild 9940, `settle` without relay 10502 (CG callers: `relay_worker`, `relay_land`, `settle`). Read by `plan_from_writers` 10727, `plan_holds`, and two diagnostics counts. One relay landing = two bumps.

**Partly landed bytes through the plan itself: no** (tried, could not break). The plan copies from the *writer's card buffer*. The relay merge reads the copy or the fetched bytes and writes title memory and the CPU side / snapshot only (`relay_merge` shadow.rs 5480, `card_merge_relay` 7190, `land::piece_at`). The flight's fence has completed before its take. `by_copy` / `written` are not touched at the take, only at the rebuild, after the whole merge. A plan made mid-merge still names the whole range.

**Partly landed or old bytes through the CPU refresh beside the plan: YES. P0.**
CODE (T): after `from_writers_checked`, `submit` makes the write-watch asking again **only if the plan came back None** (host.rs 11221, "Flights may have landed: title memory written": `if from_writers.is_none() { ask_once }`). WAIT and NOTHING return None, so they re-ask. AGAIN -> SEND returns Some: **no re-ask**. The standing asking answers every refresh of the submission from the journal (`answer_ahead`, watch.rs 346), and a landing through the title's own address (write-watched private memory: the hot window 0x98bc00000 lies in slot 1) is noted nowhere in that journal: `put_changed` / `piece_at` call `watch::landing` -> `writing`, which only opens guards (5562). Only landings through a view of ours are noted (`landed_beside`, sections).

Exact interleaving (one submission S, reader copy R, writers W1 and W2 at disjoint ranges A and B, both inside S's refresh of R):
1. S plans P0 = {W1->R over A, W2->R over B}; `moves` = m.
2. S: `ask_once` at t1; it stands to `ask_once_end`. Page(A) is clean.
3. Relay: takes F1 (m+1), merges A into title memory at t2 > t1, `copy_back_done`, rebuild (m+2); `by` has only W2 now.
4. S: check: moves differ -> Moved -> AGAIN: P1 = {W2->R over B}. Check: stale test (journal of t1) untouched, moves same -> **Send(P1)**. No re-ask.
5. S refreshes R over A: journal of t1 says nothing written -> R's old A stays (unless R has a `card_ahead` mark on A, which `resend_ahead` takes whole from title memory, or ASK_EARLY's thread happened to note the page, or the asking was ended early by a step, 13388).
6. S's draws read A from before F1: one submission old. The next submission's asking finds the page and heals it.
Rules: **LD-A1** (one copy, a GPU store changes the bytes in place) and CP-A25's duty (no bookkeeping of ours loses a write; here a GPU write ordered before S on the queue). Not excused by CP-A2 / LD-A16 (read moment silent): the write is older than S in queue order.
With today's two tries this already happens on the 0.75 a frame that end AGAIN -> SEND *where the bump came from a rebuild*. The author's change moves up to 0.35 a frame more from the safe path to this one. So the answer to the author's open question is: the wait does not cover the merge window, **it covers the re-ask**.
Reachability is CODE, not measured: how often R has no mark on A is unknown. L: 35.1 marks taken whole against 35.8 card copies a frame, so marks usually are gone by the next time. It fits the "one frame old input" shape WHITE-FLASH-PATHS.md A3 asked about; **not shown to be the flash**.

Not reachable (tried): (a) W2 over A while F1 of W1 also wrote A (writer's older bytes over a landed store): P0 sees both in `by` (flights only leave: all joins are under the submission lock, T `send_late` 10248, `execute_own_marked` 10432) and refuses with TwoCopies; OwnWrites the same. (b) Landing after the check and before the send: P0's bytes cover it, the card copy goes over them in queue order. (c) `settle_stale` between plan and check: it re-asks itself. (d) Snapshot dropped (`copy_back_done`) before the rebuild: `same_as_reference` says None -> Unknown -> Wait, never Send; 0.00 in the log.

## B. Livelock, starvation, locks, cost
- **Livelock: impossible.** The submission lock is held, joins need it, so with n flights in the air at most 2n + 1 bumps can come (5.7 -> about 12); 4 tries is bounded anyway.
- **Lock order: unchanged.** The plan takes `line`, lets it go, then the shadow table, then the list pool. The check takes journal, `copied`, `pending`, `merging.write`, `before`, none under `line`. Landings take `merging.read` and never the submission lock.
- **P1 (blind meter).** `merging.write()` waits behind a landing job on that copy, so a check can stand while the merge it fears is running, and is then told Moved by the rebuild that follows: each retry makes such a hidden wait possible. It is in neither number the author wants to judge by: `UNDER_OTHERS[6]` and "stood waiting" time only `relay_wait`, and the whole check is added to `settled`, which is taken out of "preparing". Fix: one timer around the check (tries, us, us blocked), printed on the same line; verdict on paired frame time.
- **Cost of one re-plan: not measured.** Bounds: step walk + clone of `by` / `written` + refs; MAX-PREPREWRITE-MAP S5-S7 about 2.8 ms a frame [D] for all 18 submissions = at most 0.16 ms each, plus about 37 KB of compares per check (87.6 KB a frame over 2.4 checks). 0.05-0.2 ms each x about 0.4 extra a frame = **0.02-0.08 ms**. MAX-PREPREWRITE-A's 50-150 us is the cost of another design's rebuild, not of this function (P2, wrong citation). A re-ask: the author's 1.9 ms of submitting thread for all askings / 18 = about 0.1 ms x 1.13 = **0.1 ms a frame**.
- Why 32 % fail again (DERIVED): relay lands 6.6 ms in 13.5 landings = 0.49 ms each; a plan that saw a *take* is followed by the *rebuild* within 0.49 ms by construction. The two bumps are one event, not two independent ones: author's "counter changes twice" is right, and this is why a third try would mostly hold (after the rebuild the next take needs the card: 12.5-13.5 a frame = about 0.4 per ms).
- With more tries: 0.347 -> GUESS 0.02-0.1 waits a frame.

## C. Would the proposed must-fail tests fail if the claim were false?
- [Moved, Moved, Holds] / [Moved x 4] / [Moved, Stale] on `checked_flow`: yes for the loop bound (today's test 7557 pins the opposite, so it must be changed in the same commit). But they feed scripted answers: **none can fail on the claim that matters** ("every plan sent is as safe as today's"), because bytes and the asking are outside the function. `[Moved, Stale] must Wait` is passed by today's code and by a broken one.
- In-game control (value 1 raises the waits to about 1.1): good, it is a real positive control for the counter.
- Stop bar "a title-wrote wait appears": **blind** (CONDUCTOR question 2): the stale test asks the same journal of t1, so it cannot see step 3. And with the fix (re-ask) a few such waits may appear legally (an in-hand writer whose snapshot is gone answers Unknown). Replace it.
- Needed (each must fail on the code without its fix): **T1** `a_plan_made_again_is_followed_by_an_asking`: R over write-watched memory, `ask_once`, write A as a landing does (no journal note), then refresh: without the re-ask 0 bytes taken (control, must be red today), with it A's bytes. **T2** order in `checked_flow`: holds, unused, ask, plan, holds. **T3** the relay's take does not bump, its rebuild does, the non-relay settle does (control: put the take's bump back, T3 red). **T4** N read once per submission, clamped to 1..4. **T5** the author's three. Count for the run: bytes of P0 no longer in P1, and of those the ones where R's CPU side differs from title memory at the refresh; control: with the re-ask off it must be above 0 at some point, or the hole is unreachable and the count says so.

## D. Is the 2.2 ms recoverable?
- On the submitting thread: yes (0.99 above; the settle line gives it all to "title memory read").
- Reappears elsewhere? Present drain off (0 settles), list cap 512 with a peak of 144-158 (most 215), card about 79 % busy (about 27 of 34 ms), so neither cap nor card catches it at once. Nothing of ours queued 7.2 ms a frame, and it grows by 0.7 ms per ms waited: a wait drains the card, so removing it fills idle card time.
- Within-run slope of frame time on wait ms (100 one-second lines, list calls held, 8 runs of 4 set-ups: togg-on, c0, census, s0): **0.79 +- 0.09** (084745), 0.80, 0.60, 0.71, 0.59, 0.77, 0.59, 0.60. Observational, seconds are confounded. So 0.6-0.8 of the wait is frame: 2.21 -> **ceiling 1.3-1.75 ms**, minus about 0.1-0.2 for re-asks and re-plans, about 90 % of waits removed: GUESS **0.9-1.4 ms** (author 1.0-2.0). Runs with 0.6-1.3 ms waited give 0.4-0.9.
- Two identical togg-on runs differ by 2.9 ms a frame (31.3 / 34.2): only ABAB inside one run can judge this; the author's plan does that.

## E. Smaller alternatives
- **E1, recommended: no bump at the relay's take (6883).** In relay mode the take changes neither `by_copy` nor `written`, so a plan made before it and one made after it are the same plan (after it the writer is found by `peek`, same id). Checked: a plan made *after* a take and checked before the rebuild is sent today with no move seen (the comment at 5385 says so), and a landing between check and send has never been seen either; the title-wrote test is the safety in both. The bump of `settle` without relay stays (it clears `by_copy` there). Effect: [take][rebuild] around one re-plan, the correlated pair, can no longer fail twice; a second failure needs a whole landing (0.49 ms) inside one re-plan. One line behind a live switch, no extra try, and fewer first re-plans too. It also removes cases from the P0 path (take before the check, rebuild after it: nothing is dropped from the plan) but [rebuild, then take] now sends: the re-ask is still needed.
- **E2 insensitive plan:** Moved only if a planned (writer, range) has left `by_copy`. Correct (flights only leave; an unrelated landing cannot touch what S reads under others), stronger than E1, but needs the line lock and a range test per piece at the check. Keep for later, only if E1 leaves waits.
- **E3 re-ask cheaper:** `watch::wrote` for the pieces dropped from P0 (about 16) instead of a whole asking. Journal note with a fresh number, so nothing is lost; only after the plain re-ask has been measured.
- Not safe: keep P0 after a rebuild and send it. A window writer's snapshot may be gone (Unknown -> Wait by the stale test when its page was touched, 26 % of pieces), and bytes the title wrote after the landing are judged by the old journal.

## Idea "9" (split of the toggle)
The file has no idea 9; taken as N3. **Not sound as a split, plausible as a direction.** The runs differ in three things (exe file name, not hashed by me; cap 64 / 512; WC_NO_BACK unset / 2); L: togg-off 13.5 ms all at "lists in the air", landing 11.4 ms; togg-on landing 6.8-7.5, waits 1.3-2.2. The wait at the cap is *cap x landing time*, and the skip halves the landing time, so part of the 12 ms belongs to the skip. Stated as "the cap" it is double counted. Needed: the third arm, copy-all at 256 in the same exe, ABAB (or three launches). "Never measured alone" is right.

## Findings
| | What | Sequence | Smallest fix |
|---|---|---|---|
| **P0-1** | AGAIN -> SEND does not re-ask; exists today (0.75 a frame end so; part from a rebuild), idea adds up to 0.35 | A, steps 1-6 | after every `Again`, `ask_once(&ranges)` before the next plan and check; T1, T2 |
| **P1-1** | The stop bar and unit tests are blind to P0-1 | stale test asks the journal of t1 | count in C, replace the bar |
| **P1-2** | Re-plan and check time is in neither meter | `merging.write` behind a landing; `settled` | timer; paired frame time |
| **P1-3** | Retry treats two bumps as two events | one take and its rebuild | E1 first; N only if waits > 0.05 |
| P2-1 | Cost citation is of another function | B | measure |
| P2-2 | "256 lists" is 512, "32" is 64 | L | correct the labels |
| P2-3 | N3 counts landing time as cap | above | third arm |
| P2-4 | Judged history: caps over 32 brought the mesh stretch in mode 1 (N, board 691, 936, 958). Waits are no cure (958: cap 64 stretched with them on) but the eye must judge a change that keeps more in the air | - | user looks |

## Tried and could not break
Livelock; lock order; partly landed bytes through the card copy; two writers / own writes after a re-plan; landing between check and send; plan pool (`unused` before the new plan, fence 0); Texels, NoWriter, Outside on a re-plan (Wait as today); mode 2's `PlannedAheadGuard` (made after the check); SUBMIT_SPLIT (0 in this run; joins are under the submission lock either way).

## Contract, rule by rule
CP-A25 duty: **kept only with P0-1 fixed** (today broken on that path). LD-A1: **broken by one submission on that path**, else kept. LD-A11 (REF to MEM-A26): not touched (CPU reads of title memory unchanged). LD-A13: not touched (the copy is by declared byte range, as today). MEM-A26: not touched. SILENT: read moment (CP-A2), nothing new leans on it. Title-visible: no change but the bytes S reads, in the direction of the console.

## Not checked
How often R has no mark on A (P0-1's rate); whether ASK_EARLY covers it; cost of a re-plan and of a re-ask; E1 in practice; the share of take and rebuild bumps among the 1.13; kit pages (K: one query gave page titles only, "[REDACTED: kit quote]", "system memory overview"; the rules come from docs\contracts); Exa not used, nothing outside our code is asked; nothing was run.
