# INJECT-FIX-1: the injector review's two P1s and the cheap P2s, closed (count arm only)

Implementation sub-agent, 2026-12-03. Worktree `build-count-batch`, branch `max/count-batch`, from
66f4fbb16 (base 92670e84d). Answers INJECT-REVIEW-1.md (verdict RUN WITH CHANGES, no P0). No game
launched, no push, no merge, no subagents, no run waited on. Every cargo through `tools\lock.cmd`
(owner INJECT-FIX), one at a time, C: at 41 GB. Injector arm still OFF by default
(`VICTORY_HOST_POOL_COUNT_INJECT_MS` unset = 0); nothing here adds a lock, allocation or kernel call
to the OFF hot path (see "OFF path").

## Commits (one per logical change)

| Change | SHA | What |
|---|---|---|
| P1-1 | bc8796a64 | NOT EXERCISED verdict with explicit admission conditions; `lock_held` > 0 is INSTRUMENT BROKEN |
| P1-2 | 22a7b6c43 | the injected arm refuses to run with copy-back by class on; REFUSED verdict and its own line |
| P2-5 | 9c2e48862 | page check before every store (`Skipped` outcome), for P, OURS and the sequence's Q |
| P2-4 | 845f1eeb8 | a fall-back is labelled Held and counted by itself; outcomes by mode on line 1 |
| P2-2 | 195b466e6 | the sequence's Q store is the injector's (own cause, own count); injector faults and would-fire told apart from the title's |
| P2-6 | 4c646a37b | per-store cost on the count line (`inject_cost{...}`), NOT REACHED with no store |
| P2-7 | 762dbbb5c | the count's switches are read when the write-fault handler is installed |

`tools\check-groups.json` (outside the worktree, not in a commit): new group `injector_admission`
pins the 8 must-fails by exact name (a rename or a miss shows as fewer than 8 tests, not a clean zero);
they also run inside `hostpoolcount` (filters `holdpages::`, `watch::holdcount_tests`), now 36 tests
(was 28).

## Quoted gate line

- 09:42 CHECK build-count-batch 762dbbb5c vs base 92670e84d: hostpoolcount 36/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 136/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 173/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 20/0; NO NEW FAILURES; log check-logs\20261203-093745-build-count-batch.log

The NO TESTS RAN groups are other branches' groups whose filters match nothing in this tree (no
observation, not a pass). The one menu failure (`every_victory_variable_read_is_declared`) is known and
fails on the base too. No new environment variable was added by this work.

## The verdict, in order, for the injected arm (admission conditions)

Rules are taken in this order; the first that holds is the verdict.

1. **REFUSED**: injector arm on and (copy-back by class on now, or any injector turn was refused).
2. **NOT ADMITTED**: the self-probe has not passed on this binary.
3. **VOID**: an observer never ran (ring book not `check`, hooks < 6, booked_spans 0, reads_recorded 0,
   resolved_late 0, relay retire 0 / no retire, unresolved_retired > 0, overflow > 0).
4. **INSTRUMENT BROKEN**: missed > 0, or ours_missed > 0, or sequence missed > 0, or `lock_held` > 0.
5. **NOT EXERCISED** (the instrument never tested enough to be read): ANY of
   - no injector store reached memory (stores = detected + classified_blind + missed + raced + aborted +
     ours_detected + ours_missed = 0), or every store aborted (aborted = stores);
   - detected = 0;
   - three-way (detected + classified_blind + missed) < 400 (`E2_MIN`);
   - sequence done < 20 (`SEQUENCE_MIN`, the design's 20), or done but none classified (blind + rearmed = 0);
   - ours_detected = 0;
   - no injection placed in its hold window (positions all 0).
   The line lists every failed condition (`verdict=NOT EXERCISED (..; ..)`).
6. **ACCOUNTING DISAGREES**: E1 outside E2's Wilson 95 % interval, or raced share above 0.01, or a tenth
   of the hold window above 0.25 (all only reachable once 5 is passed).
7. **UNANSWERABLE**: tested (admitted), but the TITLE's would-fire is 0 and the blind share is above
   `BLIND_MAX` (0.20). The title's would-fire is S1 minus the injector's own (see P2-2): before this fix
   an injected run's would-fire could never be 0.
8. **ANSWERED**: everything above passed.

NOT EXERCISED means the instrument never tested enough (or anything). UNANSWERABLE means it tested and
cannot see enough. They are separate words, separate rules, and a test pins that an admitted run with a
mostly blind share is UNANSWERABLE while every missing condition is NOT EXERCISED. The uninjected arm (A1)
has no injector admission: the same counters with the injector off still print ANSWERED (pinned).

Deviation from the brief, named: the brief lists `lock_held` non-zero beside the NOT EXERCISED conditions.
I made it INSTRUMENT BROKEN, as INJECT-REVIEW-1 recommends: production never holds a lock at a store, so a
non-zero means a path does, which is a fault of the instrument, not an instrument that tested too little.
It is still never ANSWERED, UNANSWERABLE or NOT EXERCISED-readable-as-pass (pinned: must be InstrumentBroken).

## Must-fail demonstrations (each: revert only that change, run, restore; all restored, tree clean)

Method: single-change reverts, run through `lock.cmd`, then the file put back byte for byte. P1-1 used one
temporary build with a switch per condition (removed afterwards, 0 leftovers), run once per condition.

P1-1 (`holdpages::tests::contract_count_injected_run_not_exercised_is_not_answered`). The positive control
(every condition met) prints ANSWERED. Each condition removed on its own, the rule disabled:
- no detection: rule disabled -> `MUST FAIL: no detection printed AccountingDisagrees` (the run slid on to
  the next rule, not NOT EXERCISED).
- fewer than 400 three-way (399): rule disabled -> `one short of the required three-way printed Answered`.
- fewer than 20 completed sequences (19): rule disabled -> `too few completed sequences printed Answered`.
  (The 0-sequence case is caught by two rules, done < 20 and none classified; disabling the first alone
  leaves the second, so that case needs both reverted to flip; it flips with all rules disabled.)
- sequence done, none classified: rule disabled -> `sequence done, none classified printed Answered`.
- no OURS detection: rule disabled -> `no OURS detection printed Answered`.
- no injection placed in its hold window: rule disabled -> `no hold window position placed printed Answered`.
- every store aborted: caught redundantly (aborted = stores implies detected = 0, three-way = 0 and
  ours_detected = 0), so no single revert flips it; it flips with all rules disabled (named, not hidden).
  Also pinned: every page skipped (nothing stored), and the all-zero run, both NOT EXERCISED.
- lock_held = 1 -> INSTRUMENT BROKEN (pinned in the same test).
- all rules disabled (MF=100): fails at the first case. The test at the commit passes with the rules in.
The review's own must-fail (all observers satisfied, injected, `Injections::default()`) is the
"nothing at all" case: NOT EXERCISED, never ANSWERED.

P1-2 (`watch::holdcount_tests::contract_count_injector_refused_with_copy_back_on`): with `VICTORY_UNIFIED_BACK`
set to 1 through the live switch, one injector turn on a guarded view stores nothing (block still armed,
faults_seen unchanged, `refused_copy_back` 1, no outcome counted, no `no_target`), the verdict is REFUSED,
the refusal line names the setting (`VICTORY_UNIFIED_BACK`). With it back to 0 the same turn is DETECTED
(1), `refused_copy_back` stays 1, and the verdict is still REFUSED (latched: a run that refused any turn is
not an injected run). A1 and an injected arm that never refused have no refusal.
- revert: no check in `injector_once` -> fails at the refused count (`left: 0 right: 1`: the store went in).
- revert: no REFUSED rule in the verdict -> `MUST FAIL: an injected run with copy-back on is not refused:
  ["retired_by_site.relay 0 (NOT REACHED)"]` (it printed VOID).

P2-5 (`holdpages::tests::contract_count_injector_checks_the_page_before_storing`): a guard page, a no-access
page and an executable page are each refused (P store and OURS store) with the protection untouched (the
guard flag still set after), 6 `skipped`, nothing else counted; a plain page is an injection; the sequence's
Q on a guarded page is refused (`sequence` returns None, `skipped` + 1, guard still set).
- revert: no page check for P -> `MUST FAIL: a guard page page was stored to (left: Aborted right: Skipped)`:
  the read consumed the guard and aborted.
- revert: no page check for Q -> sequence returns None by abort, `skipped` stays 6 (left 6, right 7).

P2-4 (`watch::holdcount_tests::contract_count_injector_label_is_what_was_targeted`): with two views an alias
target is at the other view and is labelled Alias (road witness: `by_mode[Alias][Detected]` 1); with one view
the alias turn goes in labelled Held, `fell_back[Alias]` counts it, driven through `injector_once(3, 0)`
(only the real alias store is under Alias); a part read whole has no neighbour word, so a neighbour turn
falls back to Held and is counted.
- revert: the fall-back keeps the asked label -> `MUST FAIL: a fall-back keeps the alias label (left Some(Alias)
  right Some(Held))`.
- revert: the fall-back not counted -> fails (`left: 0 right: 1`).

P2-2 (`..._sequence_q_store_is_the_injectors`, `..._injector_would_fire_is_not_the_titles`): through the road
function `sequence` on a guarded view with P held and Q free, P is classified blind, Q's fault is the
injector's (`injected_faults` 1, title faults 0), the blind time put on P is cause `injector` and NEIGHBOUR
is 0; a real neighbour write from another thread (the control) is still the title's. The verdict reads the
title's would-fire (S1 minus the injector's).
- revert: Q stored without the injector token -> fails (`q` = [1, 0] against [1, 1]: Q's fault not seen as
  the injector's; the cause assertions that follow are the same fault).
- revert: verdict reads the raw would-fire -> `MUST FAIL: the injector's own would-fire reads as the title's
  (left Answered right Unanswerable)`.

P2-6 (`..._injector_cost_is_reported`): five stores (a faulting P, a blind P, an OURS store, the sequence's Q
and P) are counted as stores 5, faulting 2, with time and blocks opened; no store prints
`inject_cost{NOT REACHED (no store made)}`; the line carries `inject_cost{stores=5 faulted=2 ...}` and
"never a timing arm".
- revert: no `note_cost` on the plain store -> `(0, 0, 0)` against `(1, 1, 1)`.
- revert: faulting stores not counted separately -> `(1, 0, 1)` against `(1, 1, 1)`.

P2-7 (`holdpages::tests::contract_count_switch_is_read_when_the_handler_is_installed`): a fresh child process
(the parent re-runs its own test exe with the environment cleared); precondition: no switch read yet (so the
assertion distinguishes); after `watch::install()` both the count's and the injector's switches are read.
- revert: `read_switches()` not called in install -> child fails at `MUST FAIL: the handler's install does
  not read the count's switches`, parent fails with it.

## What the injected count line now carries (target `victory_gpu::host`)

Line 1 `inject{...}` adds: `skipped`, `refused_copy_back`, `by_mode(det/blind/missed/ours_det/ours_missed/
aborted/skipped){held=.. neighbour=.. alias=.. ours=..}`, `fell_back_to_held{neighbour alias ours}`,
`inject_cost{stores faulted us_per_store longest_us total_ms blocks_opened_upper recopy_mib_upper}`,
`sequence{... q_stores q_faulted}`. Line 2 S1: `(faults looked at N, of them the injector's M; would_fire of the
injector's own K)`. A REFUSED run prints a separate first line `host-pool count REFUSED: injector REFUSED:
copy-back by class is on (VICTORY_UNIFIED_BACK is not 0; N injector turns refused ...)`.
`recopy_mib_upper` is an upper bound (every faulting store opens the page's blocks at every view and the next
refresh recopies up to 64 KiB each); `us_per_store` is the store's own wall time (the fault, the handler's
opening and its protection changes), not the later recopy.

## A2 settings recipe

A1 plus `VICTORY_HOST_POOL_COUNT_INJECT_MS=20`, and COPY-BACK BY CLASS OFF, ENFORCED:
- `VICTORY_UNIFIED_BACK=0` (the release launcher default is 0, `rt` holds it at 0, `fastcopy` sets it to 1:
  do NOT pass `fastcopy`). Confirm in env.txt that `VICTORY_UNIFIED_BACK` is unset or 0, `MANGROVE_SETTINGS_FILE`
  defined, and `VICTORY_HOST_POOL_COUNT=1`, `VICTORY_RING_BOOK=check`.
- Enforcement: while `unified_back` is 1 or ro (set at launch, by the menu or by the control port) the
  injector stores nothing, counts `refused_copy_back`, the verdict is REFUSED and the count prints its own
  first line naming `VICTORY_UNIFIED_BACK`. The refusal latches for the run. Read line 1's
  `refused_copy_back=0` and the absence of a `REFUSED` line before reading anything else.
- Read order for A2: no REFUSED line; line 2 `probe=pass`; the verdict word; then line 1 `inject{...}`:
  three-way >= 400, detected > 0, missed 0, ours_missed 0, ours_detected > 0, lock_held 0, sequence done >= 20
  with sequence missed 0, positions placed, aborted and `skipped` small (list any), raced share <= 0.01,
  E1 inside E2's Wilson interval, `by_mode` alias detected > 0 if a second view exists (else `fell_back_to_held`
  alias shows why not). The user watches the picture; any visible difference from A1 ends the run.
- A2 is never a timing arm; `inject_cost` says what it cost. The uninjected arm's E1 stays the figure carried
  forward.

## OFF path (injector arm off, count on or off)

- Count off: the hooks are as before; `read_switches()` in the handler's `install` (once, inside `call_once`
  beside `wtaudit::on()`) only moves the first environment read out of the handler; no other new code runs
  without the count. `on_fault` returns first with the count off.
- Count on, injector off (A1): `copy_back_on()` and `store_page_ok()` are called only on the injector thread
  and `copy_back_on()` only from `line()` when `injected`; the per-fault additions are two integer adds inside
  the lock the fault already takes. No new lock, allocation or kernel call on any hot path.

## What remains open (named, not closed)

- INJECT-REVIEW-1 P2-1 (named in the brief, left alone): the no-lock must-fail runs on write-watched private
  memory, which never faults, so the store-in-handler deadlock path (the store faults, the handler takes the
  table) is still NOT exercised by it; it proves only the refusal and the re-lock deadlock before the store.
- P2-3, driving the road `sequence()` from a test, is still open. Two new tests call it (Q refused on a guarded
  page of private memory; P blind after Q's fault on a guarded view, one view), because P2-2 and P2-5 needed
  it, but the `DETECTED with a re-arm between` bin, the Raced binning (P2-3 notes a Raced P is binned as sequence
  missed, so INSTRUMENT BROKEN, a false alarm not a false pass), and a multi-view Phys key with `with_part` are
  not driven.
- Injected faults are told apart from the title's, not removed: S1's `would_fire_*` counters still include
  the injector's stores (line 2 prints the injector's share beside them). Read S1 from A1; the A2 verdict reads
  the title's would-fire (S1 minus the injector's).
- `ro` counts as copy-back on and is refused as well (conservative: it owns every declared write; the write
  hole needs shader writes left on the card, which `ro` leaves only for GPU read-only memory). Not shown to
  matter either way.
- The aborted share is reported and a run where every store aborted is NOT EXERCISED, but no threshold is set
  for "aborted small" (INJECT-REVIEW-1's A2 list); read it by eye.
- U_Lim carried from the review: the default (copy-back off) refresh path under injector-induced dirtying
  (equal to a same-value title store, not traced to closure); title VEHs; the timing flake's cause
  (load-dependent handoff, most likely); Poisson arrival independence and PASTA unbiasedness of E2 under the
  injector's own induced blindness; behaviour with map_decouple 3 or guard_lock_split; the self-probe's scope
  (guarded-view fault and write-watch bit, not the no-clobber race, P2-8). Whether the title keeps PAGE_GUARD
  pages in the held set at all is unknown (the road `skipped` count will say).
- H_Lim: PB-13 only (GPU DMA writes name no dirty bit), unchanged by the injector. Nothing here is declared
  impossible.
