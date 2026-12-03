# COUNT-BATCH-REVIEW-1: independent review of the step-1 count batch

Independent reviewer (COUNT-REVIEW), 2026-12-03. CONDUCTOR step 6: re-derived the
claims from the built diff, did not trust the handback. MAX reads after this.

UNDER REVIEW: build-count-batch, branch max/count-batch, commit b43c8556c, base
92670e84d. Worktree clean. Spec STEP1-COUNT-BY-BLOCK-DESIGN-1 revision 3 (sec 2,
4.1 item 1, 7.7). Builder note COUNT-BATCH-BUILD-1.

## VERDICT: FAIL (3 P1 blocking, 4 P2 non-blocking)

The batch is count-only, default OFF, byte-identical old path, and MOST counters
landed correctly (asks, faults(all) at top, guard 8-class bit-state, g.opened
exclusion, eviction, copy-back FETCH rows + DERIVED, generation-keyed cache,
crosswalk). But three claimed deliverables are broken in ways the 49 tests do
NOT catch, exactly the "plausible-looking counter that misses the fix" failure
mode the brief names. Two are CONFIRMED BY EXECUTION (review probes on a scratch
clone), one by code re-derivation. Fix the three P1s, re-review, then run. Do not
take the per-block fill / home / MS-BAR-net figures from a run of this commit.

The fixes are small and local. Nothing here is a behaviour change or a hardware
limit; all three are I_Lim (implementation), fixable now.

## Actual test / check output observed (re-run, not quoted from the builder)

blockcount tests (cargo test -p victory-gpu --lib blockcount::tests::,
--test-threads=1, through tools/lock.py, shared base-target cache):
  test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 1353 filtered out
  lock released, exit 0 (41 s).

check.py build-count-batch --base 92670e84d (auto groups):
  unified_back 6/0; keep_left 0/0; shadow 122/0; replan 23/0; lock 159/0;
  ladder 12/0; foxcopyup 4/0; cpuonly_count 0/0; NO NEW FAILURES.
  log check-logs/20261203-020506-build-count-batch.log

check.py --groups menu:
  menu 150/1 (1 known); NO NEW FAILURES; base cached.
  known menu: switches::tests::every_victory_variable_read_is_declared
  (fails on the base too). log check-logs/20261203-020915-build-count-batch.log

Menu known-fail independently verified pre-existing: the base cache
check-logs/cache/92670e84d693-menu-80afcc0e.json records base 92670e84d menu
149 passed / 2 failed, failed_names = [host::modmenu::frame::tests::
missing_data_is_never_drawn, switches::tests::every_victory_variable_read_is_declared].
So every_victory_variable_read_is_declared fails on the base commit, which has
NO VICTORY_BLOCK_COUNT. It is genuinely pre-existing, not caused by the new
switch. VICTORY_BLOCK_COUNT IS declared (launch_var! at blockcount.rs:47), so it
is not one of the undeclared reads. (The base also fails missing_data_is_never_drawn,
which the branch passes; that is a base-side flake/order issue, not a new branch
failure. NO NEW FAILURES holds.)

## Per-counter-fix verification table (the brief's 9 P0 fixes)

| # | claim | verdict | evidence |
|---|---|---|---|
| 1 | guard bit-state EIGHT classes incl skip/arming PS_LEFT + g.opened fault-edge exclusion + eviction count | LANDED, with P2 caveats F5/F7 | classify_guard (blockcount.rs:346) 7 disjoint lanes + repeat; CL_ARMING = clean && skip && arming matches the PS_LEFT path (watch.rs:4663-4665 known &= !g.arming, skip = port_parts().0 :4536); fault_opened \|\| resting -> None; eviction count at Guards::opened (watch.rs:3310-3325). Read the classify code, not the test names. |
| 2 | faults(all) at TOP of handler BEFORE store-beside early return | LANDED | note_fault_all(block) at watch.rs:7606, before the store-beside return at :7610-7618 (titlewrite::store -> return :7617). No write-fault early return between branch entry and :7606. handler_timer on every exit path. |
| 3 | guard tally OUTSIDE C::GuardUs span + per-site self-cost SUBTRACTED + MS BAR on NET | PARTIAL, P1 F1 | Tally outside span: LANDED (bc_guard_us captured before the C::GuardUs add; guard_accumulate called after, watch.rs:2024-2040). Guard term net: LANDED (row.guard_us = span - self). MS BAR net: BROKEN, double-subtracts (F1 below, probe-confirmed). |
| 4 | copy-up ALL SIX PREPARING sites + Batch::update refresh join + reconciliation bar | PARTIAL, P1 F2 | Six site US ledger LANDED (SITE_DEFERRED/REFRESH/SPREAD/FILLS/RETAIN/ASKAHEAD). Refresh join LANDED (note_up(from,...) at host.rs:15464, from = title address). Bar present. BUT Step::Fill per-block attribution uses the upload-memory dst, not a title reservation -> UP_FILL blind (F2). Copy/Placed dst are title (correct). |
| 5 | copy-back FETCH granularity + block set + per-block bytes + DERIVED ms basis=scanned + span named consistently | LANDED, P2 F6 | note_fetch / FetchRow / derived_apportion (basis=scanned), "fetch span (submit plus wait)" at both fetch sites and the line; fetch_us = the production waiting clock = COPY_BACK_WAIT[0] (host.rs:10399/10408, 10810), reconciles by construction. F6: rounding residual discarded. |
| 6 | home: column from placement site, ONE per reservation, never both | PARTIAL, P1 F3 | note_home first-wins (one home, never both) LANDED (blockcount.rs:651). BUT home lost after the placement frame (F3, probe-confirmed): ROWS cleared per frame, note_home fires once at copied_buffer (cached per entry). |
| 7 | reservation cache keyed by memclass GENERATION, non-allocating, no stale class | LANDED | lookup keyed by memclass::generation() (blockcount.rs:164); class_of/class_span single-record read-locked, no Vec (memclass.rs:294-330); GENERATION bumps on every RECORDS change (memclass.rs:176/216/229). cache_invalidates_on_class_change passes. |
| 8 | ask split tagged across the populations, per-copy distinguishable | PARTIAL, P2 F4 | writes + ask_ahead/once/rest/more/also/uncovered/early/run/walk_reservation/reservation_walk_pages tagged LANDED. BUT Tracked::take_with (watch.rs:2178) calls writes_with directly with no tag -> untagged asks (F4). |
| 9 | call-site keying correction: five labels are call sites of ONE allocator FUN_141e1cf60, rows keep reservation key joined base+len, NO new RVA hook | LANDED | The crosswalk note (blockcount.rs:761-771) states it plainly; rows key (base,class); no RVA-capture hook anywhere in the diff. |

Byte-identical OFF: VERIFIED. Every hook gated by on() (one OnceLock read); off
no clock, no allocation, no atomic add, no lock, no kernel call (the call-site
`if on()` blocks and `on().then(Instant::now)` evaluate nothing off). NO
GetWriteWatch call of any kind added (the bc_kernel clock wraps the EXISTING
call; writes_peek flags=0 is NOT in this diff). off_path_byte_identical and
block_count_observer_no_resetting_call pass (on/off same kernel-call count, same
written page set). The 11 deletions are all arithmetic-preserving (elapsed
captured into a local feeding both the production counter and the hook;
kernel_written early-return folded into if-else with the same value). No
unrelated change.

LATE / ALLOC print "not joined (arm blocked)"; settle-intersection, critical-path,
read-census-raw-load print "not joined (switch off)". VERIFIED in the installed
line (probe output). No behaviour stage.

## Two broken-variant results (scratch clone, build-count-batch NOT modified)

Scratch worktree count-review-scratch at b43c8556c (removed after).

A. note_ask made a no-op (early return even when on).
   block_count_ask_live -> FAILED (panicked tests.rs:80 "the reservation has a
   row"; no row created because the injected dirty page was not counted).
   Proves the ask instrument-live must-fail test CAN fail.

B. classify_guard fault_opened exclusion removed (only resting excluded).
   block_count_bit_state_excludes_fault_opened -> FAILED (tests.rs:462
   assert left Some(4)=CL_PROTECTED, right None). Proves the fault-edge
   exclusion must-fail test CAN fail.

## Two review probes (CONFIRM the P1 findings by execution, scratch clone)

probe_ms_bar_net_integration: ask kernel 1000 us, guard span 800 us with self
100 us (row.guard_us net 700). The line printed:
  asking 1.000 ms(thread-sum) guard 0.700 ms(wall,net) ... in-span self-cost
  0.112 ms SUBTRACTED; NET 1.588 ms
Correct NET = asking kernel 1.000 + guard net 0.700 = 1.700 ms. The code reports
1.588 = 1.700 - 0.112, i.e. it subtracts the guard self (0.100) a SECOND time
(already removed in guard net) plus the ask-note self (0.012) which was never in
the GetWriteWatch-only asking term. F1 CONFIRMED.

probe_home_persists_across_frames: note_home(LOWPRIVATE) at placement, frame 1
line shows home:lowprivate; frame 2 (a copy-up keeps the row alive, no new
placement) line shows home:unknown. F3 CONFIRMED.

## Findings (severity, smallest fix)

F1 (P1, CONFIRMED probe) MS BAR net double-subtracts self-cost.
line() (blockcount.rs:898) calls ms_bar_net(asking_us_sum, guard_us_sum, 0,
guard_self_sum + self_ask_us), but guard_us_sum is ALREADY net (guard_accumulate
subtracted self at :432) and asking_us_sum is the GetWriteWatch-only kernel clock
(no note self in it, spec 2.8:759-765). So guard self is subtracted twice and ask
self is subtracted spuriously. NET under-reported by (guard_self + self_ask); can
flip the printed 1.5 ms comparison (true net just above -> reported below). The
pure fold ms_bar_net is correct and tested; the INTEGRATION is wrong and no test
checks the integrated numeric net (self_cost_per_site_subtracted asserts labels
only). Smallest fix: feed gross guard and subtract once, e.g.
ms_bar_net(asking_us_sum, guard_us_sum + guard_self_sum, 0, guard_self_sum), and
print in-span self = guard_self_sum (ask-note self is not in the kernel term;
print it apart, do not subtract it). Add a must-fail test asserting the
integrated NET number, not just the labels.

F2 (P1, CONFIRMED code) Step::Fill copy-up attributed to a non-title address.
host.rs:14369 `Step::Fill(dst, ..) => (UP_FILL, *dst)`. Step::Fill is "a copy of
title memory INTO the list's own upload memory" (Step enum doc host.rs:3661);
dst = upload memory (our allocation, not a title XMemVirtualAlloc reservation),
src = title memory (stretchroute gave(CPU_FILL, src, Src::Title) at :14236).
lookup(dst) queries memclass reservations -> None -> note_up drops it. UP_FILL
per-block reads ~0 in a run while fills happen; the reconciliation bar may still
pass because refresh dominates (spec 2.4 MEASURED refresh 40.9 of 48.3 MB), so
the bar does NOT catch it. No test exercises the real Fill path (the copy-up
controls inject note_up directly, the measured function, not an independent real
path). Smallest fix: attribute Fill to its title SOURCE,
`Step::Fill(_, src, ..) => (UP_FILL, *src)` (Copy/Placed keep dst, which IS
title). Add a real-path copy-up positive control (a Step::Fill through
run_deferred) so the domain is witnessed, not injected.

F3 (P1, CONFIRMED probe) home column lost after the placement frame.
line() does std::mem::take(ROWS) every frame (blockcount.rs:736). note_home fires
only at copied_buffer (shadow.rs:10719), which is cached per buffer entry
(shadow.rs:10610/10654 set entry.shadow; later lookups return it without
re-calling copied_buffer). So for stably-placed reservations (the five allocator
blocks) home is noted once, then cleared, and reads home:unknown every frame
after. The one_home / home_column tests call note_home + line within one frame,
so they pass. Smallest fix: keep home in a persistent map keyed by reservation
(not cleared by the per-frame ROWS take), merged into the row at print time; or
re-note home each frame from a persistent placement record. Add a must-fail test
that places once, prints two frames, and asserts home survives frame 2.

F4 (P2) untagged ask lane via Tracked::take_with.
watch.rs:2178 take_with calls writes_with(from,to,true,standing) directly, not
through the `writes` wrapper that sets percopy_if_untagged. For non-view
(kernel-write-watched) tracked ranges writes_with reaches kernel_written (:2012)
-> note_ask with current_pop = Untagged. Spec 2.1 says untagged MUST read 0 in a
run; the builder claims "tags at every caller". arm_for_textures (:2886) is
view-only (PROTECTED -> guard branch, no kernel ask), so it is fine. Smallest
fix: tag take_with's ask (percopy_if_untagged or a PerRange tag) or route it
through writes; add a control that drives a real tracked take and asserts
untagged stays 0.

F5 (P2) repeat bit includes BESIDE; global LAST_REPORTED conflates ranges.
Spec 2.2:386 repeat = "also reported in the PREVIOUS asking with no fault and no
BESIDE between". guard_accumulate (blockcount.rs:424-427) counts any block in
LAST_REPORTED, including CL_BESIDE blocks (the comment only excludes fault-origin).
Also LAST_REPORTED is one global set replaced by every guard_accumulate, so under
parallel guards (different ranges) a range's previous-asking set is overwritten
by another range -> repeat under-counts. Tests are single-threaded and use
protected (not BESIDE), so neither is caught. Smallest fix: exclude CL_BESIDE
from the repeat set; key the previous-reported set per reservation/range, or name
the under-count.

F6 (P2) DERIVED rounding residual discarded; "zero by construction" overclaim.
derived_apportion (blockcount.rs:678) truncates each block and returns the
residual; note_fetch (:576) ignores it (_rounding_residual). So per-block
back_derived_us sums to fetch_us - residual, not fetch_us, when not divisible.
The comment and builder note say "residual zero by construction"; it is not.
note_back_put_fetch DOES assign the remainder to the last block (:625); derived
does not. Smallest fix: assign the remainder to the last block (same pattern), or
print the residual. Minor (sub-us), but the claim is false.

F7 (P2, observation) fault-edge exclusion conflates non-fault opens.
The exclusion keys on g.opened, which is set not only by the fault handler
(watch.rs:7708, hooked by note_fault_opened) but also by opened_for_writing
(:2737, proactive "as by a fault") and settle_unlocked (:5958). Those blocks are
excluded from the bit-state tally (fault_opened true if opened since last ask)
but NOT counted in faults_opened -> they appear in NEITHER tally. Spec 2.2:392
says "count it ONLY in the fault/opened tally", which does not hold for
non-handler opens. This overlaps the named open-page blind spot (flag 1, canary
separate), so it is partly expected, but the conflation should be named.
Smallest fix: restrict the exclusion to handler-opened blocks (a separate set),
or count every g.opened site in an "opened" tally (rename), or name the
conflation in the line.

## What the builder overclaimed

- "guard ms NET ... MS BAR on NET with per-site self-cost SUBTRACTED": the guard
  term is net, but the MS BAR net double-subtracts (F1). The printed NET is wrong.
- "copy-up six PREPARING sites": the six-site US ledger is present, but the Fill
  per-block population is blind (F2). UP_FILL reads ~0 in a run.
- "home: column one-per-reservation": correct within the placement frame, lost
  after (F3). Steady-state home:unknown.
- "population tags at every caller": take_with is untagged (F4).
- "residual zero by construction" (DERIVED): not zero when not divisible (F6).

## What remains UNKNOWN / not checked (labelled)

- No game run (count-only build; MAX runs the phases). The per-block numbers at
  the shop are unmeasured (U_Lim). F2/F3 are confirmed by code/probe, not by a
  run; a run of this commit would show UP_FILL ~0 and home:unknown after frame 1.
- LATE / ALLOC arms blocked until the flags=0 concurrent-store witness (U_Lim).
- read-census raw-load blind spot: the three-answers consumer-read column is
  blind to raw descriptor/ring loads until that integration joins (I_Lim, named;
  the fold is proven with injected reads only).
- crosswalk base+len join to the THEIRS run card: card not received (U_Lim).
- F5/F7 concurrency behaviour under parallel guards: code-derived, not measured.
- MS BAR compare term (S1 POOL_COUNT) not joined; the bar prints "compare absent:
  not a go" regardless, so F1 does not produce a false GO this stage, but the NET
  figure is still a stated deliverable and is wrong.
- The copy-up positive controls inject note_up directly (the measured function),
  not an independent real path; the real deferred Copy/Fill/Placed domains were
  verified by code (Copy/Placed dst title, Fill dst upload), not by a run.

## DISK FLAG (needs MAX attention)

C: at 14.75 GB free at handback, BELOW the 20 GB floor. This review reused the
shared regenerable check-logs/base-target dep cache (the brief's shared-external-
target allowance) to avoid a ~3 GB fresh build; that added ~2.2 GB of count-batch
artifacts (base-target now 5.7 GB). A concurrent session (check:build-rel-exp4)
is also building and consuming disk. base-target now mixes multiple sessions'
recent artifacts, so mtime cannot safely isolate mine; per the brief I pruned
NOTHING shared or shipped. I removed my own scratch worktree (count-review-scratch)
and its branch. MAX should reclaim the regenerable base-target cache once the
concurrent check finishes to restore the floor. No shipped/rel/exp target or
worktree was touched.

## Handback

FAIL. Fix F1 (MS BAR net fold integration), F2 (Fill copy-up address domain),
F3 (home persistence) before the count run; each has a small local fix and a
named must-fail test to add. F4-F7 are P2, fix or name them. The core P0 fixes
(guard 8 classes, faults(all) top, g.opened exclusion, eviction, copy-back FETCH
DERIVED, generation cache, crosswalk, byte-identical OFF, no GetWriteWatch added)
are correct and verified. Re-review after the three P1 fixes, then MAX reads the
diff before any run.
