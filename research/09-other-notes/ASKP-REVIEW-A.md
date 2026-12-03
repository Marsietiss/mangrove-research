VERDICT: OK TO RUN (behind switches; no P0, no P1; four P2). Read only; nothing built or run. Lens: contract and data loss.

Base 4d97b1b0d, build-askp commits 06dad0804 (ask_once_gap), 5608523ed (heap_ask_lines), 0a1dc1c8c (submit_parallel). Labels: CODE = read in build-askp, EXA = web, KIT = gdkx graph.

## Common ground (CODE)
A kernel ask (GetWriteWatch with reset) is only ever noted to the journal after the ask. Two things keep that safe: other askers of the same pages wait on Asking::hold or hold_spans, and the answer is noted before the hold drops (_all is dropped at function end). None of the three commits changes either. A page is lost only if it is reset and the answer is then dropped, or if ahead claims pages that were never asked. I looked for both and found neither (except the panic case, P2-3).

## Findings
P2-1 heap_ask_lines: a run that lies inside a standing ahead range is now answered from that older asking (answer_ahead, standing=true).
- Before: a range that was only partly covered was asked fresh as a whole.
- Sequence: the title writes a page of an unknown (non-view) line after the standing asking, and take() (standing=true) is then called with a range that is partly covered. The page is not reported by this take. It is found by the next asking, because the kernel bit stays set.
- This is the freedom CP-A25 gives (writes after the submit call). take_now (standing=false) bypasses answer_ahead, so heap-ticket rounds are unaffected. No loss, only later sight.
- Fix if wanted: in writes_by_lines, use whole() when any run is covered by ahead but not known.

P2-2 heap_ask_lines must-fail test 2 (a_store_between_the_look_and_the_take...) never calls writes_by_lines.
- It re-implements the plan loop with writes_with. It therefore proves only that writes_with re-checks published(), which is old code.
- If writes_by_lines were changed to answer known runs with journal_now, test 2 would still pass.
- Fix: call writes_by_lines with a hook, or store between line_runs and the loop through a #[cfg(test)] callback.
- Test 1 (modes 0, 1, 2) does call the real function and does fail for the naive skip.

P2-3 submit_parallel: if a part panics on a helper, Pool::each_on asserts panicked after the join.
- The other parts have already reset their kernel bits, but their answers are dropped (local `answers`, no journal note, no ahead).
- Those pages' stores would be lost. The pages have never been noted, and the next ask will not find them because they were reset.
- Panic sources are only arithmetic or resize in kernel_written, so this is unlikely.
- Fix: collect answers in a struct whose Drop notes them, or catch the panic inside the closure and return the pages.

P2-4 ask_once_gap tests.
- The control (a_store_in_a_gap_not_asked...) stores before the ask. Its naive variant simulates "ahead claims the gap". The real code has no such path, because asked only receives ranges the kernel was asked about.
- No test drives ahead_gap(true) through the live switch. The "off = old" test compares join_spans with a copy of the old code, which is weak but acceptable.
- Cost note, not a loss: single-piece runs now go to ask_rest one call at a time.

## Per-question answers
Q1 state between the ask and the journal note, and who else can write it:
- Others cannot ask the same pages (hold). With VICTORY_ASK_FINE off the hold is (0, MAX), so everything waits. With it on, only the spans are held.
- Readers that use only bits plus the journal (nothing_new, asked) see ahead empty or uncovered during ask_rest (ahead is taken out with mem::take) and fall back to asking. That is fresher, not staler, and it already existed.
- A title store during the ask sets the bit again and is found by the next ask. The notes carry `now`, which is later than the asks. That is conservative.

Q2 journal told after the join:
- ask_spans_split and ask_rest_split note only after each_split returns (all parts done). Answers go in per-part slots, merged in address order.
- The parts are disjoint: split_runs uses `reach`, and ask_rest_split requires disjoint ranges or falls back to serial.
- A cut inside a long piece is merged back by joined(), so covers() still holds for the whole piece. If one share fails, the piece is uncovered and ask_rest re-asks it.
- A range crossing two reservations: ask_run halves it, ask_part and a share fail and leave the piece to ask_rest or writes (which then use guard()). GetWriteWatch failing whole made no reset (existing assumption, same as before).
- Overlapping spans on two threads: Asking hold (fine) or each_split `turn`. Lock order is Asking, then turn, then no other lock inside the parts, so no cycle.
- PROTECTED and light() paths: heap_ask_lines re-reads published() per run in writes_with, so a plan made earlier cannot go stale. BESIDE (the kernel/DirectStorage put) is part of line_known, so those lines are asked.
- Aliases and remap: no change in exposure (the window is the same as one thread's).

Q3 growth of ahead over a gap:
- Never. Every ahead entry is pushed after a successful kernel_written. The gaps between parts are unasked, so writes() on a gap range sees covers=false and asks fresh.

Q4 same value written after a card write (CP-A25):
- A store is tracked by the page bit, not by value. None of the three commits removes a page from asking: gap pages are asked later by writes(), cut-gap pages likewise, known lines are journal notes. wrote() and ask_once_end are untouched.
- The only new "later sight" is P2-1.

Q5 can the must-fail control fail for its bug: see P2-2 and P2-4.
- ask_once_gap: yes for "ahead claims the gap".
- heap_ask_lines test 1: yes for the naive skip. Test 2: only for an emulated plan.
- submit_parallel: not read in full in the test file; see the tests to run below.

## Per-rule table
| Rule | 06dad (gap) | 5608 (lines) | 0a1dc (parallel) |
|---|---|---|---|
| CP-A25 (writes before the submit call are in what a submission reads) | KEPT (ask is later, fresher) | KEPT (P2-1 is a post-call freedom) | KEPT except the panic case (P2-3) |
| LD-A1 (one copy; our host copies are artefacts) | SILENT | SILENT | SILENT |
| LD-A11 / MEM-A26 (CPU reads of WC memory legal, slow) | SILENT | SILENT | SILENT |
| WT journal order (no bookkeeping may lose a write) | KEPT | KEPT | KEPT (P2-3 caveat) |

## Tried and could not break
- A gap store seen late or lost; ahead covering a gap.
- Overlapping or duplicated pieces across runs.
- A long piece split across shares with one share failing.
- A known-to-unknown flip between the plan and the ask.
- A heap run failing, then whole() re-asking: the earlier notes persist in the journal.
- A deadlock between turn, Asking and the beside thread.
- Duplicate pages from runs (runs are disjoint by 64-block lines).

## Tests I would run in the next free slot
1. `cargo test -p victory-gpu ask_cheap_tests` (all three tests plus the new counts; gap, heap lines, split).
2. The split test around watch.rs line 12740 (a split-versus-serial equality test, if present), with a case that alters the cut so a share fails (a range straddling a reservation).
3. `known_views_skip_only_askings_the_kernel_refuses` (watch.rs 7559) as a regression check, with VICTORY_LIGHT_REFRESH on and off.

## Sources
- Code graph: not queried; I read the source in build-askp directly. This is a gap.
- Contracts CP.md rows A25 and A2, LD.md A1 and A11 read; MEM-A26 read only through the LD-A11 REF row.
- Kit graph: queried; it returned only XMem write-watch reference nodes. It said nothing on submit ordering beyond CP-A25's cited page. The result was unspecific, so no kit claim is used.
- Exa: Microsoft Learn GetWriteWatch and ResetWriteWatch say the reset flag is the safe form. The separate-reset form can miss concurrent writes, and the combined flag avoids that. The pages say nothing on multi-reservation ranges or on concurrent callers (the code's own halving covers that). A Stack Overflow answer says the tracking is MMU-level.
