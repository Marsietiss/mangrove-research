# SETTLE-COMPARE-COZ-1 - the refuse-less deciding number + Coz settle region (12-02 20:3x, build sub-agent)

Branch max/settle-count, worktree build-settle-count, base 655fb13a6 (settle_count + copy_census merged). Count only: no refusal, plan, wait, copy or landing is changed. Nothing run, nothing pushed, no exe.
Sources: graphify-notes used (settle/Coz topic); code graph SKIPPED (snapshot behind the merged head, worktree lines read directly); kit graph SKIPPED (host-side wait, contracts LD/CP already hold it); Exa SKIPPED (nothing outside our code decides a host shadow compare). Coz mechanism ported from our own max/coz 34c540cfd (build-coz), not donor code.

## Why this exists
The measured run 20261202-201643: settle ~8-9.3 ms/frame = title-wrote 4.80-6.42 ms (0.65-0.73 waits) + replan-again 2.91-3.28 ms; mostly CARD wait (C5 card 7.80-8.85 ms). ALL pieces U6 unresolved and C2v KB compared 0, so the refuse-less payoff (SETTLE-10MS-1 option 1) was UNMEASURED. C2v compared 0 because `verify` only kept and compared a LANDED (U2) piece's bytes; every piece was U6 (writer in the air), so nothing was kept. This wires the U6 pieces into the keep-and-compare path and adds the per-refusal deciding number.

## Switch table
| switch | kind | default | what |
|---|---|---|---|
| VICTORY_SETTLE_COMPARE | launch | 0 (off) | implies VICTORY_SETTLE_COUNT; keeps the could-not-tell (U6) pieces' title bytes at the check, compares them after the wait, counts title-wrote refusals by zero-change / differing / unresolved. Count only, changes no refusal. |
| VICTORY_SETTLE_COUNT | launch | 0 (off) | unchanged: alone it keeps only a landed (U2) piece's bytes as before (C2v still 0 for an all-U6 wait). |
| VICTORY_COZ | launch | unset (off) | ported causal profiler; NEW region `settle` (the wait_for_other_writers wait) beside ask/prep_copy/copyback/land/desc/gpu_wait. Off: one relaxed load, no pause, no clock. |

Off (both new switches unset): byte-identical old path. on() reads one OnceLock; the probe is not called; Coz Zone::begin returns None (no clock) and pause() returns (no sleep).

## What is counted (VICTORY_SETTLE_COMPARE=1)
- At each TitleWrote refusal, the U6 pieces' title bytes read in the probe's locked section (merging try_read, pending lock, before try_lock; the bytes were already read for `resolved`) are kept (capped: 1 MiB/piece, 4 MiB/wait, shared with the U2 budget).
- After the wait, `verify` reads title memory again (outside any lock) and compares: the existing C2v byte fields (KB compared / differing noted / UNNOTED / unjudged / unchecked) now apply to U6 too, so C2v KB compared is non-zero.
- NEW per-refusal buckets (the deciding number), title-wrote refusals only:
  - CMP zero-change refusals = every kept byte equal after the wait = the refuse-less candidates (the wait changed nothing).
  - CMP differing refusals = some byte changed (the wait was needed); the byte-level noted/UNNOTED split says whether the journal noted the write (title or a landing) or not (the red flag).
  - CMP unresolved refusals = no byte could be compared (too big, unreadable, or no kept piece).
- The line carries 4 CMP fields only with the compare switch (72 fields); the count-only line is unchanged (68).

## Coz settle region
- Ported max/coz 34c540cfd verbatim (coz.rs, the pause points at the sender / relay_worker / late_helper / card_clock / descriptor loop tops, the region zones, the frame line, the no-lock pause-point test). The send.rs ID3D12Fence import fix was already on this branch (not duplicated).
- NEW Region::Settle = 7 ("settle"): a Zone around the wait_for_other_writers wait (the relay_wait(WHY_READ) / self.settle call). It is a SUBSET of gpu_wait (which times every relay_wait/settle); only one region is profiled at a time, so no double charge.
- LIMIT (I_Lim/U_Lim, stated so a result is not read past it): the settle wait is mostly the CARD finishing the writer flight (C5 card 7.8-8.85 ms). Slowing our threads cannot make the card faster, so Coz settle answers HEADROOM (can be negative), like gpu_wait; the landing part is ours and a pause there lengthens it. The submitting thread is not a pause point (residual, as in max/coz). This is the method's known approximation, not a defect.

## Contract map (docs/contracts)
READS LD-A1 (one copy; bytes the card does not store keep the title's), CP-A25 (a submission reads every title write before its submit call), CP-A14 (the landing merge is the reference). Changes none. LD-A15 SILENT and stays so (nothing served). The compare is stricter than the contract: it only reads title bytes at the check and after the wait, counts, and never alters the refusal. Coz sleeps our threads only when armed (a measurement run, not a play/perf config); the title's threads are never touched.

## Tests (must-fail each)
- settle_count (host-only, single-threaded): 16 = 12 existing + 4 new.
  - compare_counts_refusals_by_whether_a_byte_changed: zero/differing/unresolved buckets; MUST FAIL if zero and differing are swapped, a replan-again refusal is counted, or the switch is ignored (positive controls: noted:1 differing, bytes:100 zero).
  - compare_verifies_a_u6_pieces_bytes_after_the_wait: a U6 piece's kept bytes compared after the wait; unchanged reads zero differing, a changed byte reads differing; off reads nothing. MUST FAIL if the U6 piece is skipped. VERIFIED BY MUTATION: forcing verify to skip U6 made it fail (bytes 0 vs 64), the exact "compared 0" bug; reverted.
  - compare_off_keeps_no_u6_bytes_and_no_fields: off keeps no U6 bytes, line stays 68 fields.
  - compare_on_adds_the_refusal_fields: on adds the 4 CMP fields (72), named once, per frame.
- coz (host-only): 5 = 4 ported + the_settle_region_pauses_other_threads_only_when_armed (settle armed owes its time and another thread sleeps it; gpu_wait not charged by a settle zone; off keeps no time and no pause). MUST FAIL if settle charges nothing when armed, charges gpu_wait, or pauses when off.
- shadow (device): the_settle_probe_keeps_u6_bytes_only_with_the_compare (U6 keeps bytes only with the compare; off classes U6 but keeps none) + the 2 existing probe tests. 3/3.
- The ported no-lock pause-point test (host::split_tests::the_causal_pause_point_holds_no_lock) stands.

## Check
`- 20:41 CHECK build-settle-count 655fb13a6+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 158/0; smoke 334/0; settle_count 16/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-203617-build-settle-count.log`
(shadow 121 = 120 + the new U6-keep probe test; settle_count 16 = 12 + 4 compare tests. coz 5/5 run alone, not in a check group.)

## Not checked / limits
- No real run: the CMP buckets and the settle Zone are exercised by unit folds and the probe test, not a live frame. The refuse-less payoff is now MEASURABLE (CMP zero-change) but still unmeasured until a run.
- Coz settle off-cost: one relaxed load per pause point / zone; the ported gpu_wait charged() reads waiting.elapsed() even when off (as in max/coz, accepted). The settle Zone itself reads no clock when off.
- The compare keeps U2 (landed) and U6 (in-air) title bytes; U3/U4/U5 keep none (not readable/covered), so a refusal of only those reads unresolved. One scene is all a run gives; thresholds unjudged.
- All limitations I_Lim/U_Lim; nothing declared impossible.