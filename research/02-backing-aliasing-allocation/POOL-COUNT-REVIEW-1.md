# POOL-COUNT-REVIEW-1: independent review of the upload pool census, stage 1

Review sub-agent, 2026-12-02. Documents only: no code, build, test run, game, exe or push.
Target: `build-ringbook`, commit `71b06a266` on `max/ringbook` (base `20ab44597`).
Note reviewed: `POOL-COUNT-BUILD-1.md`. Design: `RING-POOL-HOST-DESIGN-1.md` section 5 stage 1.
Refutes checked: `RING-POOL-HOST-REFUTE-A.md` (P0-1/P0-2/P1-4/P1-5), `RING-POOL-HOST-REFUTE-B.md`
(P0-1/P1-1/P1-2/P1-6).

Sources before reading files by hand: graphify-notes query (upload pool, alias rate, give-back,
refutes), the note itself, both refute texts, the design, `git show 71b06a266` and the code at
`build-ringbook` (the graph snapshot predates this commit). graphify-code was not used for the new
module because `placepool.rs` is new in this commit and not in the snapshot; the hook bodies were
read in the worktree. Exa not used: the question is our own substrate and counters, no driver or web
fact is needed. check.py and the test suite were NOT run here (documents only); the note's
`NO NEW FAILURES` line and the 11 passing tests are taken from the author, not re-run.

## Verdict: FIX-FIRST

The count-only construction is sound: I found no path where the census returns a different value,
takes an early return the old logic needed, or changes a map, an ask, a copy or a give-back. The
locks are acceptable (POOLS is a leaf in every path). The gross / residual split is correct for the
arm it names. But the decisive output, the ALIAS rate, has a real completeness hole (P0-1): a pool
page shown at an address outside every booked pool, and a duplicate page within one mapping call,
are never counted. The stage-2 gate is the alias rate, so a zero from this build would not prove
what it is quoted to prove. The fix is small and count-only. P1s: the per-pool line conflates alias
calls and pages; the in-game control uses a key inside the 32-bit range; the call-site wiring and
the classification have no must-fail. None of the P1s need a game run to fix, but P0-1 changes the
count's answer, so it goes first.

Labels: P0-1 and P1s are I_Lim (implementation, fixable in the count). The alias rate in our build
stays U_Lim until the (fixed) count runs. No H_Lim is claimed anywhere here.

## Item 1. Count-only, switch off = old path

Every hook function reads `on()` before any lock or table: `reservation` placepool.rs:240-243,
`piece_split` 266-269, `map_event` 306-309, `scatter_event` 344-347, `alias_event` 357-360,
`ds_write` 378-381, `free_event` 393-396, `guard_fault` 407-410, `asking` 423-426, `asking_res`
434-437, `copy` 448-451, `whole` 463-466, `compare` 478-481, `note_read` 494-497, `tick` 512-515.
`holds` is `on() && res_of(..)` (182-184), so the xmem free hook and the asking hook take no lock
when the switch is off. `res_of` checks the `ANY` atomic before the POOLS read (171-178).

No returned value or early return differs: the split hook runs just before `return base`
(xmem.rs:172-175), the reservation hook after `lowprivate::reserved` (267-272), the map census
before the fast paths with the call continuing (1697-1701), `map_alias` returns
`map_alias_uncounted` unchanged (1956-1970), the batch fallbacks were renamed to the uncounted body
and nothing else changed (2083, 2093), `pages_written` adds one call inside its loop (1430-1432),
the free hook is before the removal and the return stays `1` (1155-1180). The read-census change
(`with_kind` arms when the pool census is on, readcensus.rs:176-189; `record` notes the read first,
223-232) cannot alter the placement gate: `asked_consumers` is reached only when
`producer_exempt()` is on (shadow.rs:1979-1983), and that switch already makes `kinds_on()` true
(readcensus.rs:144-146), so arming adds nothing in that case.

One off-path cost, P2-1: `XMemVirtualAlloc` evaluates `victory_gpu::title_site_rva()` as an
argument at xmem.rs:270-271 whenever a fresh placeholder is reserved, whatever the switch says.
`site_rva` walks the stack (placeonion.rs:578-609). That is not a state change, but it is work on
the "byte-identical" path and it contradicts the note's "every hook reads on() first and returns".
Fix: put `pool_count_on() &&` in the condition.

## Item 2. Gross vs run-split residual (refute B P0-1)

The line prints the gross asking separately: `ASK_NS` as ms, `ASK_BYTES` as MB, `ASK_RUNS`,
`ASK_WALKS`, and then `residual = ASK_RUNS - ASK_WALKS` labelled "run-split residual ... the
one-allocation delta, NOT the gross" (placepool.rs:536, 582-612). That is correct for the arm the
note names (`LOW_PRIVATE_WATCH=1`, `ASK_FLUSH=1`): `coalesce_by_res` unions the asked pieces per
reservation into one `by_allocation` walk per flush (watch.rs:1089-1091, 970, 1235), and
`by_allocation` makes one `ask` call per run inside it (watch/lowprivate.rs:280-315). So walks is
one per flush and runs - walks is the kernel asks beyond the first, which is the one-allocation
delta. It is not double-counted: the note and the line both say the guarded / coalesced asking is
already banked.

P2-2: the guard count is printed as `{} guard faults` with no "gross share" label (placepool.rs:586),
which is the label refute B P1-2 asked for. P2-3: all totals in the line are cumulative since
launch (the counters are never reset; `say` at 525-626), and the line does not say so, unlike the
per-frame lowprivate line; a reader comparing the asking ms to a per-frame budget must divide by
the flush count. P2-4: the residual is only the stated delta when `VICTORY_ASK_FLUSH=1`; the
handback gives no run command, so the run must set `VICTORY_POOL_COUNT=1`, `VICTORY_LOW_PRIVATE_WATCH=1`,
`VICTORY_ASK_FLUSH=1`, `VICTORY_LOW_L0_DMA=1`, or the residual understates by (walks - 1).

## Item 3. Controls

M23 is a real must-fail for the alias counter (`a_deliberately_aliased_pool_page_is_counted`,
placepool.rs:867-881): it fails if the counter is blind. The one-home coverage test
(`every_entry_point_has_a_positive_control`, 903-946) fires one known event per counter function
(map / map_kept as Same, scatter, alias source, alias target, DS, free, guard, asking, copy, whole,
compare, read) and each assertion would fail if that counter stopped moving.

What that test does NOT do, P1-4: it calls the counter functions directly from `placepool`, never
through the xmem entry points. The in-game control does the same (`run_control` calls `map_event`,
`scatter_event`, `alias_event`, ... at placepool.rs:643-654). So if a hook were deleted from
`pages_written` (xmem.rs:1432), `XMemFreePhysicalPages` (1158), `scatter` (2158), `map_alias`
(1961) or the map path (1701), every one of the 11 tests and the in-game control would still pass,
and the run would print a false zero. This is the CONDUCTOR "a zero without a control proves
nothing" case, and it is the same class as refute A P1-4, which asked for a control per path, not
per counter. The wiring is present in this diff (I read each call site), but nothing proves it
stays. Named must-fail: `every_entry_point_is_wired` (book a pool, call `XMemMapPhysicalPages`,
`pages_written`, `XMemFreePhysicalPages`, `scatter`, `map_alias` through the public surface, assert
each counter moved).

The in-game control's subtraction is arithmetically right: each global it adds is subtracted with
the control's own per-reservation value or the same constant (placepool.rs:673-700), and
`the_positive_control_moves_every_counter_and_subtracts_itself` (987-1003) proves the totals return
to zero. P2-5: it checks 11 counters, not the class slots (Same / New / Unmap / Remap) or
ALIAS_TO_POOL, so "fires every counter" is an overclaim. P2-6: it subtracts even when a check
failed, so a blind counter would wrap the global (u64) and print a huge number beside "control
FAIL"; harmless, but the line would be unreadable exactly when it matters.

P1-3: the control reservation is booked at a fixed `0x0000_0000_7000_0000` (placepool.rs:635-638),
inside the 32-bit title range (`address_range` returns 0..u32::MAX for ADDRESS_32BIT,
xmem.rs:126-135). If the title's real pool reservation ever lands at that base, the insert replaces
it (losing its pieces and counters) and the remove at 701 drops it; if a real reservation merely
contains the range, events in the overlap are attributed to the control and then subtracted. Low
probability, but the fix is one line: use a key outside the 32-bit range (e.g. `u64::MAX - 16 MiB`)
and skip the control if the key is taken. Named must-fail:
`the_in_game_control_does_not_replace_a_booked_pool`.

## Item 4. Alias detection (the decisive rate)

Private-run awareness: verified. `Shown` is the title-address book (xmem.rs:895-957); `lowprivate::make`
notes every private page into it (hle lowprivate.rs:443-448) and `back` forgets it (297-302), and
`Shown::at` covers long views (950-954). The map census also reads private runs as "what the target
shows now" (`physical.private` at xmem.rs:1642-1646). Unmap and remap are classified
(1628-1630 for null pages; 1662-1670 for Remap over occupied targets).

P0-1, the decisive hole. `pool_map_census` returns at once unless the CALL TARGET lies in a booked
pool (xmem.rs:1625-1627), and the only per-page alias test is `shown.at(slice)` for the page being
mapped at a pool target (1654). So two real alias events are never counted:
- A pool page shown at an address outside every booked pool, by a plain `XMemMapPhysicalPages` or
  scatter call into that address. The pool's give-back trigger (design 2.3: "a pool page about to
  be shown elsewhere by a mapping call") includes this; the census does not see the call at all.
  The documented streaming pattern (a page in the pool, then a GPU page-mapping copy into the tiled
  heap, xmem.rs:1528-1529) IS counted by `map_alias` (1961-1967), and a second mapping into another
  pool-shaped reservation is counted too (that reservation is booked). What is missed is any
  destination that is not pool-shaped.
- A duplicate page within one call (two targets for one slice): at census time neither target is in
  SHOWN yet, so `shown.at(slice)` is empty and alias_pages stays 0 on the first occurrence. The
  tree already treats this as the same class: `lowprivate::make` refuses a call with a duplicate key
  exactly as it refuses a page shown elsewhere (hle lowprivate.rs:386-394).

Why P0 and not P1: the whole stage-2 gate is "is the alias rate near zero". A zero from this build
would be unproven for a subset of the feared event, and proving a zero later costs another run.
Smallest fix, count only: in the map path (and the scatter group), for every slice of the call, read
`shown.at(slice)` once and count ALIAS_FROM_POOL when any address in it is a pool address and is not
the target; keep a per-call `seen` set of (section, index) keys and count a repeated key as an alias
when either target is a pool address. Guard the whole block with `pool_count_on()` and the `ANY`
atomic. Named must-fails: `a_pool_page_shown_at_a_non_pool_address_is_counted` and
`a_duplicate_page_in_one_pool_mapping_is_counted`. Both fail today (no code path counts them).

P2-7: `map_alias` and `map_aliases` only count a source wholly inside a pool
(`pool_holds(from, len)`, xmem.rs:1963, 2030); a copy whose range crosses the pool end is not
counted as an alias. Same class, smaller probability.

## Item 5. Locks

Every census lock is a leaf: POOLS is taken by `res_of` only (placepool.rs:171-178) and nothing
takes POOLS before another lock, so no cycle exists. Edges added, all POOLS last:
- map path: PHYSICAL -> PAGES (read, dropped) -> SHOWN (read) -> POOLS (xmem.rs:1632-1636, 1671);
- free path: PAGES (write) -> SHOWN (read) -> POOLS (1154-1172, 1163);
- scatter: PHYSICAL -> SHOWN -> POOLS (2158-2172);
- guard fault handler: (whatever the handler holds) -> POOLS (watch.rs:7510-7514), beside the ring
  book hook that already does the same;
- asking: RUNS dropped before the loop, POOLS per run (watch/lowprivate.rs:278-311).

The only new order is PAGES -> SHOWN in the free hook: existing code releases the page table before
taking SHOWN (shown_at at xmem.rs:1392-1398, pages_shown at 1273-1277), and no path takes SHOWN then
PAGES (`Shown::at` locks nothing; the `shown_mut` users in `change`/`map` hold PHYSICAL, not PAGES).
So it is acyclic today. P2-8: it is a new invariant with no test; a future SHOWN -> PAGES reader
would deadlock the free path, and nothing would say so.

`tick` and the line run on the submitting thread: `sweep` calls `placepool::tick` before its own
switch and rate gate (host.rs:673-680), and `sweep` is called in the submit path (host.rs:11884,
11896). `run_control` and `say` take POOLS.write / POOLS.read for short windows only. A title thread
blocked behind the write lock during a reservation or the one control pass is bounded by that
window; no deadlock.

## Item 6. Tests (11)

Present: placepool.rs:776, 801, 824, 840, 867, 885, 903, 951, 969, 987, 1007. Count is 11 as the
note says.

Are the must-fails real? At the counter level, yes: switch off (776), non-pool refusal (801), shape
(824), piece class / UAV / GPU-RO (840), alias counter (867), class slots (885), per-entry-point
counters (903), residual arithmetic (951), reads by kind (969), control self-subtraction (987),
no pollution after the control (1007). Each assertion would fail if its target function were
neutered. Two weaknesses:
- P2-9: the switch-off test's docstring says it fails if the default changes, but the test overrides
  the switch with `test_on(false)` (777-795); changing the launch default to "1" would not fail it.
- P1-4 above: the decisive detection (non-pool target, duplicate in call) and the classification in
  `pool_map_census` (Same / New / Remap / Unmap, private-run target) have no test at all; the
  residual test calls `asking` directly, not `by_allocation`, so the wiring of the per-run census
  (watch/lowprivate.rs:305-329) is untested too. Named must-fail:
  `by_allocation_counts_pool_runs_and_the_residual`.

## Findings (ranked)

- P0-1 (I_Lim): alias detection is blind to a pool page shown outside every booked pool and to a
  duplicate page within one call. Evidence: xmem.rs:1625-1627, 1654; hle lowprivate.rs:386-394.
  Tests: `a_pool_page_shown_at_a_non_pool_address_is_counted`,
  `a_duplicate_page_in_one_pool_mapping_is_counted`. Fix: the per-call SHOWN check plus a `seen` set.
- P1-1 (I_Lim, reporting): the per-pool line prints `r.alias_pages` in both the "alias" calls slot
  and the "alias pages" slot (placepool.rs:559, 567, 570; `Res` has no alias_calls, 100-122), so a
  call aliasing 4 pages reads "4 alias" among calls. Test:
  `the_per_pool_line_reports_alias_calls_and_pages_apart`.
- P1-2 (I_Lim, safety of the count): the in-game control books at 0x7000_0000, inside the 32-bit
  range, and can replace or shadow a real pool (placepool.rs:635-638, 701). Test:
  `the_in_game_control_does_not_replace_a_booked_pool`.
- P1-3 (I_Lim, evidence): no test or in-game control exercises the real entry points, so a missing
  hook is invisible (placepool.rs:903-946, 643-654). Test: `every_entry_point_is_wired`.
- P2-1: off-path stack walk at every fresh placeholder (xmem.rs:270-271). Gate it.
- P2-2: guard faults printed without the "gross share" label (placepool.rs:586).
- P2-3: the line's totals are cumulative, unlabelled (525-626).
- P2-4: the run must set ASK_FLUSH=1 or the residual understates (watch.rs:1089-1091).
- P2-5: the in-game control omits the class slots and ALIAS_TO_POOL (placepool.rs:656-668).
- P2-6: the control subtracts even after a failed check, wrapping the global (673-700).
- P2-7: a page-mapping copy crossing the pool end is not counted (xmem.rs:1963, 2030).
- P2-8: PAGES -> SHOWN is a new lock edge with no test (1154-1172).
- P2-9: the switch-off test does not test the launch default (776-795).

## What was not checked

No build, no test run, no check.py, no game, no card. The note's 11 passing tests and
`NO NEW FAILURES` line are the author's, not re-derived. The alias-rate, run-split ms and guard
share remain unmeasured (U_Lim). The design's stage 2 and both refutes' stage-2 P0s are outside this
review.

## Handback

- Note: `W\POOL-COUNT-REVIEW-1.md` (this file).
- Verdict: FIX-FIRST (P0-1), then run the count.
- P0: P0-1 alias detection incomplete (non-pool target, duplicate in call).
- P1: per-pool alias slot conflation; control key inside the 32-bit range; entry-point wiring and
  classification untested.
- One WORKBOARD line prefixed MAX-POOLCOUNT-REVIEW (ASCII).