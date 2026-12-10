# HEAP-HOOKS-7: take's coverage gap explained, owed patch, exact put order (Opus 5.5, 2026-12-07)

Branch `max/heap-hooks` (worktree W\build-heap-hooks): head 4913dfc43 (608bd2f41 work, merge of integration e80a63aa4, test fix); queued on the merge train.
Switches (all launch-time, read once; defaults = today's take):

| switch | values | default | what |
|---|---|---|---|
| `VICTORY_HEAP_HOOKS` | off / count / check / take / takesafe | off | unchanged (HEAP-HOOKS-2..6) |
| `VICTORY_HEAP_HOOKS_TAKE` | both / twin / desc | both | S6: which askings take replaces (twin sync, descriptor step); the other asks the kernel, admission reason 7 |
| `VICTORY_HEAP_HOOKS_PATCH` | 0 / count / owed | 0 | S2: the owed patch at send. `count` = find and count only (any mode with a take, real or simulated in check); `owed` = also copy into the twin (take / takesafe) |

Labels: MEASURED = from a run log; CODE = read in the code; TEST = a unit test; KIT = contract row.

## Scope table

| id | status | evidence / what is left |
|---|---|---|
| [S1] take hang of run 131932 | **blocked, U_Lim** | Cause NOT established. Ruled out by code + log (below). Signature matches the host-RT hang class (RAM 97 %, preparing stall; MEM-GROW-FIX-1). One hang, one clean take run (130422, older exe): not separable yet. Recipe and log lines for the next take launches below. |
| [S2] late write-back gap | **done (code + tests), not yet run** | Owed patch at send, behind `VICTORY_HEAP_HOOKS_PATCH`, counted per frame with its ms. Must-fail test and positive control. CODE: take's sync for S always starts after S's put, so the patch is expected to find ~0 pages. The run-131616 late write-backs measured by S3 are expected to be NOT OWED (named after the put). |
| [S3] exact per-submission put order | **done (code + tests), not yet run** | Put counter per title put; each line entry carries it; the reader's put is kept per page at the serve. A late naming is classed OWED / NOT OWED / NOT BOUNDED / HELD / unknown. No sampling, no snapshot. Positive control on the real path. |
| [S4] take's ms against the askings it replaces | **done (line), not yet run** | New line section `TAKE AGAINST THE ASKINGS IT REPLACES`: replaced askings' ms (1 in 32 timed with a find-only call over the same range, scaled), take's own ms (twin / desc), + patch ms, SAVED. |
| [S5] check 0.00 vs take 7-30 SEEN ONLY | **done (MEASURED + CODE + TEST)** | Not a coverage difference: take's heal sweep findings misjudged by the ±3-frame window. Fixed in the instrument; test + must-fail. Details below. |
| [S6] twin / desc separately switchable | **done (TEST)** | `VICTORY_HEAP_HOOKS_TAKE=twin|desc|both`; test `heap_events_take_twin_and_descriptor_switch_apart` (unaccounted 0 for each value). |
| [S7] patch = exactly the OWED set; ARCH6-LEAN-1 | **done (code + invariant stated); coordination one-way** | The patch selects pages whose first naming since their last take came before S's put; pages named after the put are left alone. ARCH6-LEAN-1's note does not exist yet: the invariant is stated below in its terms for it to prove or refute. |

## [S5] Why take showed [descriptor heaps] SEEN ONLY 7-30 a frame and check 0.00

- **What SEEN ONLY is** (CODE, `Book::judge_in`): a page an asking saw written while no naming was reported within ±`LAG`=3 title frames of it.
- **What take adds** (CODE, HEAP-HOOKS-6 S2, `sweep_claim` / `sweep_kernel`): the heal sweep asks the kernel WITH its reset, once per page in 16 title frames. A sweep finding is therefore a write made up to 16 frames earlier. When that page was named 4-16 frames earlier (and sent at that naming's take), the frame-window judge finds no naming within ±3 frames and calls it SEEN ONLY. Check runs no real sweep: its kernel askings repeat every frame, so their findings are at most a frame old and fall inside the window.
- **MEASURED, run 131932 (take).**
  - The heal sweep found 137-615 pages a frame. Only 0.00-0.22 a frame were REPAIRED (no naming since their last sweep); the rest had been named.
  - The exact asking-number classifier shows "named by nothing yet" 0.0 in every window after the first.
  - So the descriptor writers were covered: the 7-30 are an artefact of the judge.
- **MEASURED, run 131616 (check).** [descriptor heaps] SEEN ONLY 0.00 a frame; MISSED 0-1 a window.
- **Does check's own asking keep correctness that take lacks?**
  - Check's kernel askings (with reset) also send pages written but not yet named. NAMED WHILE ASKED was ~377 twin-sync and ~46 descriptor-step pages a frame (MEASURED, 131616).
  - Those writes are named after the asking. Where that is also after the reading submission's put, CP-A25 does not owe them (freedom), and take is allowed not to send them.
  - Where a title wait holds the list (GX-A17 / GX-A1), they are owed up to the release. Take syncs held lists after the release (CODE: `preparing_needs(0)`), so it sends them.
  - Answer: check over-publishes (more than owed). It hides no owed-write coverage that take lacks. S3 measures this per late page in the next launch.
- **Fix** (CODE, `kernel_saw`): a sweep finding of a page named since its last finding is counted apart (`SWEEP_NAMED`, by part, printed in the TAKE HEAL SWEEP section) and not marked seen. A finding with no naming is still seen.
- **Tests.**
  - `heap_events_take_sweep_does_not_call_a_named_page_seen_only`.
  - Must-fail `heap_events_take_sweep_seeing_every_finding_fails`: seeing every finding, the HEAP-HOOKS-6 way, makes it fail.
- **Caveat (U_Lim).** An unnamed write made after the page's naming, in the same 16-frame cycle, is now not seen by the sweep's judge. The sweep still sends it (the asking resets and answers). Check measures that class as MISSED: 0-1 a window in 131616.

## [S1] Take hang, run 20261207-131932 (0x887A0006, ~7 s into gameplay)

Ruled out (CODE + MEASURED):
- **S3 namers** (our writes, kernel writes): none of the 131932 lines shows them naming inside the heap at a rate that could stall anything.
- **The share guard** (`VICTORY_WATCH_SHARE=check` in the profile): it observes only, with no behaviour change.
- **The heal sweep**: it only adds pages to the answer. Its reset asking goes to the journal through the normal path (WT-A19, under the range's hold). Its cost was 0.11-0.21 ms a frame.
- **The SEEN ONLY numbers**: an artefact of the judge (S5), not a coverage hole.

Matches (MEASURED): the base-rate host-RT hang class. RAM was at 97 %, and the submitting thread was preparing a 41-list submission for 533.8 ms. MEM-GROW-FIX-1 counts 2-3 such hangs in ~10 launches.

Label: **U_Lim**. One take hang plus one clean take run on the older exe (130422, 90 s) separate nothing.

Next take launches (MAX's choice; each needs the user's run allowance):
1. `VICTORY_HEAP_HOOKS=take VICTORY_HEAP_HOOKS_PATCH=count` (TAKE=both).
2. If it hangs again: `TAKE=twin`, then `TAKE=desc`, to isolate the population (S6).

Lines that confirm or deny:
- the failure snapshot (RAM %, the preparing thread's ms);
- admission reason 7 counts (non-zero only in the split arms);
- TAKE HEAL SWEEP with the S5 named counts;
- OWED PATCH (expected ~0);
- the S4 line.

A hang with TAKE=desc and none with TAKE=twin (or the reverse), in more than one launch each, names the population. A hang in all three arms at the base rate points away from take.

## [S2] / [S7] The owed patch and the invariant (for ARCH6-LEAN-1)

**Invariant (CP-A25 with GX-A17 / GX-A1, CP-A7):**
- A submission S is OWED every title write that ended before S's put (title thread order). For cached noncoherent memory, a write ends at its write-back (CP-A7).
- If a title wait held S's list, S is also owed every write that ended before that wait's release.
- The twin must hold every owed byte when S's lists execute: publish(S) ⊇ owed(S) at exec(S).
- A write that ended after S's put (S not held) is NOT owed. S may read it or not; it is the title's race, with no promised outcome. "Every write before host execution" is not the target.

**Why take keeps it** (CODE):
- The sync for S begins after S's put on every path: the preparing thread, or the beside helper joined inside `Host::submit`.
- The ahead thread's cover counts only if its asking began after the put stamp (`heap_twin::covered_by`).
- Held lists sync after the wait is met.
- A naming made before the put is therefore pending at the sync's take and goes up with it.

**The patch** (CODE):
- Place: `heap_twin::patch_owed`, called in `Host::submit` after the twin-beside join and before the lists execute.
- Rule: it re-checks the invariant and copies only the OWED pages still pending, i.e. pages whose FIRST naming since their last take came before S's put number.
  - Pages named after the put are left for the next sync (not owed).
  - A page named before and again after the put is still owed.
- Counted per frame: looks, put not known, held, OWED PAGES NOT YET SENT, copied, ms.
- Race: `take_pages` resets a page's first put before taking it, so a racing naming can leave a value that is only too early (one extra copy, never a miss).

**Tests:**
- `the_owed_patch_finds_the_pages_named_before_the_put_and_not_yet_sent`;
- positive control `the_owed_patch_closes_the_gap`: a sync that ran before an owed naming, and the card gets the byte;
- must-fail `with_the_patch_off_the_owed_page_is_missed`.

## [S3] The exact put order

- **Counting** (CODE): `title_put` counts each title put on the title's thread, before the line's lock. The line entry records the count including that put. Entries taken along together keep the max. `preparing_put` hands the number (or HELD) to the serve.
- **Per page:** the reader's put is kept at the serve. A late naming is classed against it:
  - OWED (named before the put);
  - NOT OWED (a write-back of cached noncoherent memory named after the put: CP-A7 ends the write there);
  - NOT BOUNDED (another kind, or memory that is not noncoherent: the naming does not date the store; U_Lim);
  - HELD (owed to the release, which the put order does not see: NOT OBSERVED);
  - put not known.
- **Positive control on the real path:** pages a served submission read that its asking found named, by whether the naming came before or after the put.
- **Over-count:** another thread's put between `title_put` and the lock can raise the number. That over-counts OWED, the safe direction.
- **Tests:**
  - `a_late_page_is_placed_against_its_readers_exact_put`;
  - `a_late_page_is_counted_by_its_readers_put_end_to_end`.
- **What the console guarantees for a write after the put that the GPU still reads** (KIT, CP-A25 + CP-A2): nothing. The submission reads it only where a title wait held the list (GX-A17 / GX-A1). Otherwise no outcome is promised, and the GPU's read time is SILENT (CP-A2).

## What MAX reads in the next check and take launches

**Check launch** (add `VICTORY_HEAP_HOOKS_PATCH=count`):
- `LATE PAGES BY THEIR READER'S PUT (HEAP-HOOKS-7 S3 ...)`: run 131616's 31.8 late write-backs a frame should land in NOT OWED. Any in OWED is a real gap.
- The put control: non-zero both ways.
- `OWED PATCH`: OWED PAGES NOT YET SENT, expected ~0.

**Take launch** (`VICTORY_HEAP_HOOKS=take VICTORY_HEAP_HOOKS_PATCH=count`, later `owed`):
- `TAKE AGAINST THE ASKINGS IT REPLACES`: SAVED ms per window.
- TAKE HEAL SWEEP: the named-since-last-finding counts.
- [descriptor heaps] SEEN ONLY: expected ~0 now.
- Admission reason 7: 0 with TAKE=both.
- The failure snapshot if it hangs (S1).

## Tests (through tools\lock, --test-threads=1, head 4913dfc43)

- `cargo test -p victory-gpu --lib -- heap_events heap_hooks twinbeside heap_twin watch::share behind`: 193 passed, 3 failed.
  - `a_late_page_is_counted_by_its_readers_put_end_to_end`: mine. It failed only because the process put count was 0 (0 means "not known"). Fixed in 4913dfc43; passes.
  - `heap_twin_admission_obeys_effective_late_submission`: the known base failure (WORKBOARD 20:30 / 21:18 / 21:26).
  - `heap_twin::tests::a_landing_accounts_for_every_declared_byte` (TWIN-EXACT-2's test): ORDER-DEPENDENT.
    - It passes alone, and with all of heap_events before it (56 passed, 0 failed).
    - It fails after `a_bounded_sync...` / `a_copy_of_ours...` (filter `heap_hooks heap_twin::tests::a_`: 12 passed, 1 failed; no_record 0 instead of 32).
    - My only heap_twin change is a verbatim extraction of the sync's copy loop into `copy_up`, plus `patch_owed`, which no test calls (CODE, diff 608bd2f41).
    - NOT shown failing on the base: the game was up, so no extra build was made. MAX's train check will show it if it is old.
- All 9 new tests pass:
  - S3: `a_late_page_is_placed_against_its_readers_exact_put`, `a_late_page_is_counted_by_its_readers_put_end_to_end`;
  - S2: `the_owed_patch_finds_the_pages_named_before_the_put_and_not_yet_sent`, `the_owed_patch_closes_the_gap`, must-fail `with_the_patch_off_the_owed_page_is_missed`;
  - S6: `heap_events_take_twin_and_descriptor_switch_apart`;
  - S5: `heap_events_take_sweep_does_not_call_a_named_page_seen_only`, must-fail `heap_events_take_sweep_seeing_every_finding_fails`;
  - parsing: `the_take_and_patch_switches_parse`.
- `cargo check -p victory-gpu -p victory`: exit 0.
- Not run: `every_victory_variable_read_is_declared`. The two new variables are declared in the module's launch-variable list.

## Sources

- **Code graph:** used for the HEAP-HOOKS-6 callers. It is stale (10:37) for the new symbols, so the worktree code was read directly.
- **Contracts:** used (docs/contracts CP-A25, CP-A7, CP-A2, GX-A17, GX-A1, WT-A19).
- **Kit graph:** not used beyond the contracts, which carry the kit's rows in our words. No new kit question arose.
- **Exa:** not used. The question is our own code and logs, not driver behaviour.
- **Larp** (W\ref\larp-20261207, GPL-3.0-or-later, credit "Larp"): its heapfeed sends everything named before each host submission. The patch is the owed-only form of that idea.

## Recommendations (assigner's decision)

- Keep the patch default 0. Turn on `owed` only if a check launch shows OWED pages non-zero.
- S1 stays open as U_Lim until the S6 split launches are run.
