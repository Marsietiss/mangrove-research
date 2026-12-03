# COUNT-BATCH-FIX-1: the count batch review fixes (F1..F7)

Implementation sub-agent (COUNT-FIX), 2026-12-03. Fixes the seven findings of
COUNT-BATCH-REVIEW-1 (3 P1 blocking + 4 P2) on the count-only VICTORY_BLOCK_COUNT
arm. Small, local fixes; no redesign. Default OFF stays byte-identical, no
GetWriteWatch call added, no behaviour change. Spec STEP1-COUNT-BY-BLOCK-DESIGN-1
rev3 (sec 2.1-2.8). Builds on b43c8556c (the reviewed commit), base 92670e84d.

## Commit

- Branch `max/count-batch`, worktree `build-count-batch`.
- Commit **d530b7de358932c57c39dbc37be30d1c1108f7f6** (d530b7de3), neutral
  subject, Co-Authored-By: Claude Code. NOT pushed, NOT merged.
- Parent b43c8556c (the reviewed batch); check.py base 92670e84d.

## Per-finding fix table

| # | sev | site | fix | named must-fail test |
|---|---|---|---|---|
| F1 | P1 | blockcount.rs line() MS BAR fold | feed GROSS guard (`guard_us_sum + guard_self_sum`) and subtract `guard_self_sum` ONCE; asking term is the GetWriteWatch-only kernel clock, so the asking-note self is printed apart (header), never subtracted | `block_count_ms_bar_net_integration` |
| F2 | P1 | host.rs Step::Fill attribution (now `Step::up_target`) | Fill attributes to its title SOURCE (`Step::Fill(_, src, ..)`); the dst is the list's upload memory, not a title reservation. Copy/Placed keep their title dst | `block_count_fill_copy_up_attributes_to_title_source` |
| F3 | P1 | blockcount.rs note_home / line() | persistent `HOMES` map keyed by reservation base, merged into the row at print time, so home survives the per-frame ROWS take (steady state) | `block_count_home_persists_across_frames` |
| F4 | P2 | watch.rs Tracked::take_with | tag the ask `percopy_if_untagged()` (as the `writes` wrapper does), so a tracked kernel take is not untagged | `block_count_tracked_take_tagged` |
| F5 | P2 | blockcount.rs guard_accumulate / LAST_REPORTED | exclude CL_BESIDE from the repeat set (stored and counted); key the previous-reported set per range `(start, end)`, not one global set | `block_count_repeat_excludes_beside`, `block_count_repeat_per_range_not_conflated` |
| F6 | P2 | blockcount.rs note_fetch | assign the DERIVED rounding remainder to the last block (the note_back_put_fetch pattern) so the per-block parts sum to the fetch span exactly | `block_count_derived_remainder_assigned` |
| F7 | P2 | watch.rs opened_for_writing / settle_unlocked; blockcount.rs | count non-fault `g.opened` sites in a new `opened_nonfault` tally (printed beside `opened`), so the g.opened exclusion does not lose them from BOTH tallies | `block_count_non_fault_open_counted_not_vanished` |

### Fail-before / pass-after evidence

Method: the eight new tests were run against the committed fix (pass-after), then
the seven production behaviours were reverted in the working tree (tests and
scaffolding kept) and the suite re-run (fail-before); the fix was restored with
`git checkout`. Each new test fails for its own finding; the original 49 pass in
both states (the reverts touch only the new behaviours).

- PASS-AFTER (commit d530b7de3): `test result: ok. 57 passed; 0 failed; 0 ignored;
  0 measured; 1353 filtered out` (49 original + 8 new). Log count-fix-passafter.log.
- FAIL-BEFORE (the seven production behaviours reverted in the working tree,
  tests + scaffolding kept): `test result: FAILED. 49 passed; 8 failed; 0 ignored;
  0 measured; 1353 filtered out`. The 8 failures are EXACTLY the new tests, each
  panicking at its own assertion: block_count_ms_bar_net_integration (tests.rs
  :1058), block_count_fill_copy_up_attributes_to_title_source (:1079),
  block_count_home_persists_across_frames (:1103), block_count_tracked_take_tagged
  (:1122), block_count_repeat_excludes_beside (:1148),
  block_count_repeat_per_range_not_conflated (:1176),
  block_count_derived_remainder_assigned (:1200),
  block_count_non_fault_open_counted_not_vanished (:1234). The original 49 pass in
  both states. Log count-fix-failbefore.log. Fix restored with `git checkout`
  (working tree clean at d530b7de3).

## Corrected builder overclaims (explicit, not silent)

COUNT-BATCH-BUILD-1 claimed these; each was false as built and is corrected here:

1. "MS BAR on NET with per-site self-cost SUBTRACTED" (F1): the guard term was
   net, but line() fed the already-net guard plus the kernel-only asking into a
   fold that subtracted the guard self AGAIN and the asking-note self spuriously.
   The printed NET was under-reported by (guard_self + ask_self); the reviewer's
   probe printed 1.588 where the true net is 1.700. CORRECTED: subtract once; the
   asking-note self is not in the kernel term and is printed apart, not subtracted.
2. "copy-up six PREPARING sites" (F2): the six-site US ledger was present, but the
   Step::Fill per-block population was BLIND (attributed to the upload-memory dst,
   lookup None, row dropped; UP_FILL read ~0). CORRECTED: Fill attributes to the
   title source. The six-site ledger itself was correct and is kept.
3. "home: column one-per-reservation" (F3): correct within the placement frame,
   LOST after (steady-state home:unknown, because ROWS is taken per frame and
   note_home fires once at the cached copied_buffer). CORRECTED: persistent home
   map; one home per reservation, stable across frames.
4. "population tags at every caller" (F4): Tracked::take_with called writes_with
   directly, an untagged ask lane. CORRECTED: take_with tags per-copy.
5. "residual zero by construction" (F6, DERIVED): NOT zero when the span does not
   divide evenly; the fold truncates and the residual was discarded. CORRECTED:
   the remainder is assigned to the last block, so the parts sum exactly; the
   claim is withdrawn (the fold's residual is non-zero before assignment).

## What the review verified is KEPT (not weakened)

- OFF byte-identical: every new hook short-circuits on `!on()` (one OnceLock
  read); the up_target refactor is inside `if on()`; no clock/alloc/atomic/lock/
  kernel call added off. off_path_byte_identical and
  block_count_observer_no_resetting_call still pass.
- NO GetWriteWatch call added (the bc_kernel clock wraps the existing call).
- The 11 original deletions stay arithmetic-preserving; this fix adds no
  production behaviour change (count-only).
- faults(all) at the TOP of the handler before the store-beside return
  (watch.rs note_fault_all before the titlewrite::store return): unchanged.
- The switch declaration (launch_var VICTORY_BLOCK_COUNT): unchanged.
- The pre-existing menu registration failure
  (every_victory_variable_read_is_declared) is genuinely pre-existing (fails on
  base 92670e84d, which has no VICTORY_BLOCK_COUNT); not caused by this arm.
- The two broken-variant probes the reviewer ran (note_ask no-op ->
  block_count_ask_live FAILS; classify_guard dropping fault_opened ->
  block_count_bit_state_excludes_fault_opened FAILS) still fail: neither hook was
  touched by this fix.

## Gates

- blockcount tests: 57 passed / 0 failed (quoted above), through tools/lock.py,
  shared external CARGO_TARGET_DIR.
- check.py build-count-batch --base 92670e84d (auto groups), quoted:
  `- 02:42 CHECK build-count-batch d530b7de3 vs base 92670e84d: unified_back 6/0;
  keep_left 0/0; shadow 122/0; replan 23/0; lock 159/0; ladder 12/0; foxcopyup 4/0;
  cpuonly_count 0/0; NO NEW FAILURES; log
  check-logs\20261203-023747-build-count-batch.log`
- check.py --groups menu (the batch's launch_var touches the switch index; base
  cached), quoted:
  `- 02:43 CHECK build-count-batch d530b7de3 vs base 92670e84d: menu 150/1
  (1 known); NO NEW FAILURES; log check-logs\20261203-024303-build-count-batch.log`
  known menu = switches::tests::every_victory_variable_read_is_declared, fails on
  the base too (pre-existing, not VICTORY_BLOCK_COUNT, which is declared). No base
  rebuild was needed (no new failures; the menu base-result cache persisted).
- byte-identical OFF: re-verified by the pass-after suite (57 passed includes
  off_path_byte_identical and block_count_observer_no_resetting_call: off, a real
  watch::writes makes exactly the production kernel call (1), no rows/calls/line;
  on, the SAME GetWriteWatch call count and the SAME written page set). Diff
  review confirms every new hook short-circuits on !on() (take_with's
  percopy_if_untagged, the two note_opened_nonfault hooks, note_home's HOMES
  insert) and the up_target refactor sits inside if on(): off, no clock, no
  allocation, no atomic add, no lock, no kernel call added.
- own diff review: DONE (see below).

## Own diff review (reasons)

- host.rs: `Step::up_target` extracts the copy-up attribution decision; Fill ->
  src (the fix), Copy/Placed -> dst (unchanged), others None (the old `kind <
  UP_KINDS` guard). The hook calls it inside `if on()`. OFF unchanged. A cfg(test)
  helper exposes the real Step::Fill decision so the domain is witnessed with the
  real enum, not an injected note_up.
- watch.rs: take_with gains `percopy_if_untagged()` (inactive off); two
  `note_opened_nonfault` hooks sit inside the existing g.opened branches (no
  guarding change, off = one on() read); a cfg(test) open-unlocked override. The
  g.opened -> ROWS lock order matches the existing note_fault_opened pattern
  (GUARDS then ROWS; no ROWS-then-GUARDS path exists).
- blockcount.rs: HOMES (persistent, first-wins per base) + per-range LAST_REPORTED
  (BTreeMap) + opened_nonfault counter + the F1 fold feed + the F6 remainder.
  note_home takes HOMES then ROWS sequentially (guards dropped between, no
  nesting); line() takes ROWS (released by mem::take) then clones HOMES, so no
  lock-order inversion. forget() clears HOMES and the new LAST_REPORTED.

## UNKNOWN / not checked (labelled)

- No game run (count-only; MAX runs the phases). Per-block shop numbers
  unmeasured (U_Lim).
- F2: the attribution decision (Step::up_target) is unit-tested with a real
  Step::Fill; the FULL run_deferred copy path (copy_mapped / gather_fills
  branching / Batch) is code-verified, not driven in a unit test (I_Lim: driving
  it needs a HostList + Batch + upload memory; the bug site is the attribution
  decision, which is tested). Copy/Placed dst-title and Fill src-title verified
  by code at host.rs run_deferred.
- F5: per-range repeat keying is code-derived for parallel guards; not measured
  under real concurrency (U_Lim). The LAST_REPORTED map holds one set per distinct
  guarded range (bounded by the title's protection ranges in practice); uncapped,
  named. LAST_ASK (the fault-edge "since last asking" instant) is still global;
  F5 named only LAST_REPORTED, so that is left as-is (a parallel guard's instant
  can still conflate "since last asking"; out of this fix's scope, named).
- F7: the non-fault open control drives the locked opened_for_writing path
  (VICTORY_OPEN_UNLOCKED default 0, forced off in the test). The settle_unlocked
  hook is code-verified (the deferred note of an unlocked open); not driven in a
  unit test (needs SETTLE slots). The open-page blind spot (flag 1, canary
  separate) is unchanged and still named.
- LATE / ALLOC arms still printed not joined (arm blocked); settle-intersection /
  critical-path / read-census-raw-load not joined (switch off). Unchanged.
- MS BAR compare term (S1 POOL_COUNT) still not joined; the bar prints "compare
  absent: not a go". F1 corrects the NET figure, not the compare join.

## DISK FLAG (needs MAX attention)

C: fell below the 20 GB floor during this fix, driven by CONCURRENT sessions
(check:build-rel-exp4 and TABLE-WAIT building), not by this arm. My own fresh
scratch (target-count-fix) was pruned. To stay above the floor I reused the warm
shared external target `target-table-wait` (a finished session's regenerable
cargo cache) as CARGO_TARGET_DIR, so my build was an incremental victory-gpu
rebuild (<1 GB) rather than a 3-4 GB fresh dep build. Disk hovered ~20 GB. The
regenerable external scratch `target-table-wait` (3.67 GB), `target-rel-exp3/4`
(0.65 GB each) and the large pre-existing `build-done-ladder` target (12.49 GB)
are NOT mine to prune (brief: prune only your own scratch; memory: keep shipped/
ready targets). MAX should reclaim the orphaned regenerable external scratch
(target-table-wait, its owner finished) to restore headroom. No shipped/rel/exp
target or worktree was touched.

## Next

Independent re-review of the fix diff (not its author), then MAX reads it before
any run (CONDUCTOR step 6). Nothing here runs the game.