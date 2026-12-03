# COUNT-BATCH-REFIX-REVIEW-1: independent re-review of the count batch FIX

Independent re-reviewer (COUNT-REFIX-REVIEW), 2026-12-03. Not the author, not the
first reviewer. CONDUCTOR step 6: re-derived every claim from the built diff and
my own executions, did not trust the handback. MAX reads after this.

UNDER REVIEW: build-count-batch, branch max/count-batch, commit d530b7de3, parent
b43c8556c (the reviewed batch), check base 92670e84d. Worktree clean. Spec
STEP1-COUNT-BY-BLOCK-DESIGN-1 rev3 (sec 2.1-2.8). Notes: COUNT-BATCH-FIX-1 (the
fixer), COUNT-BATCH-REVIEW-1 (first review, FAIL 3 P1 + 4 P2), COUNT-BATCH-BUILD-1.
All work on a detached scratch worktree (count-refix-scratch) at d530b7de3;
build-count-batch NOT modified. Scratch and my own target removed at handback.

## VERDICT: PASS WITH FINDINGS

All seven named findings (F1-F7) are genuinely closed. Each closure is a real
production behaviour change with a must-fail test that fails for ITS OWN finding
when that finding alone is reverted (per-finding controls reproduced individually,
not just all-eight-together). The gates re-derive clean: 57 blockcount tests pass,
check.py NO NEW FAILURES, the menu known failure is pre-existing on the base.
Byte-identical OFF holds, no GetWriteWatch call added, faults(all) still at the top
of the handler, the original 11 arithmetic-preserving deletions untouched, and the
first reviewer's two broken-variant probes still fail.

TWO residual findings remain (one P2, one P3), plus two named limits I judge
acceptable for the count stage. The most material: F2's inline attribution defect
is fixed and tested, but the DOMINANT gathered-fill path (Batch::fill, wide_fills
default on at >=4 CPUs) still has no per-block note_up, so the per-block UP_FILL
column reads ~0 in a typical run on this rig. The count run may proceed (count-only,
OFF byte-identical, reconciliation bar passes), but the integrator must NOT read
UP_FILL per-block bytes as complete. Nothing here is a behaviour change or a
hardware limit; the residuals are I_Lim (implementation), fixable.

## My own test / check output (re-derived, not quoted from the fixer)

Pass-after, all 57 blockcount tests (cargo test -p victory-gpu --lib
blockcount::tests:: --test-threads=1, through tools/lock.py, external target):
  test result: ok. 57 passed; 0 failed; 0 ignored; 0 measured; 1353 filtered out
  lock released, exit 0 (50 s). (49 original + 8 new.)

check.py auto groups (count-refix-scratch d530b7de3 vs base 92670e84d), quoted:
  - 03:07 CHECK count-refix-scratch d530b7de3 vs base 92670e84d: unified_back 6/0;
    keep_left 0/0; shadow 122/0; replan 23/0; lock 159/0; ladder 12/0; foxcopyup 4/0;
    cpuonly_count 0/0; NO NEW FAILURES; log check-logs\20261203-030404-count-refix-scratch.log

check.py --groups menu, quoted:
  - 03:08 CHECK count-refix-scratch d530b7de3 vs base 92670e84d: menu 150/1
    (1 known); NO NEW FAILURES; log check-logs\20261203-030803-count-refix-scratch.log
  known menu = switches::tests::every_victory_variable_read_is_declared.

Menu known-fail independently verified pre-existing: the base cache
check-logs/cache/92670e84d693-menu-80afcc0e.json records base 92670e84d menu
149 passed / 2 failed, failed_names = [host::modmenu::frame::tests::
missing_data_is_never_drawn, switches::tests::every_victory_variable_read_is_declared].
So every_victory_variable_read_is_declared fails on the base commit, which has NO
VICTORY_BLOCK_COUNT. Genuinely pre-existing. VICTORY_BLOCK_COUNT IS declared
(launch_var! at blockcount.rs:47). The base also fails missing_data_is_never_drawn,
which the branch passes (base-side order flake, not a new branch failure). NO NEW
FAILURES holds.

## Per-finding closure ruling, with MY individual revert evidence

Method: on the scratch worktree, revert ONE finding's production behaviour (tests
and scaffolding kept), run the full 57-test suite, record exactly which tests fail,
restore with git checkout. A closure is real only if its own named test fails when
that finding alone is reverted (a per-finding control, not an all-or-nothing one).

| # | sev | ruling | individual revert -> result | the failing test(s) |
|---|---|---|---|---|
| F1 | P1 | CLOSED | revert line() fold to ms_bar_net(asking, guard_net, 0, guard_self+self_ask) | 56 passed / 1 failed: block_count_ms_bar_net_integration ONLY |
| F2 | P1 | CLOSED (inline; residual gap below) | revert up_target Fill arm to (UP_FILL, *dst) | 56 / 1: block_count_fill_copy_up_attributes_to_title_source ONLY |
| F3 | P1 | CLOSED (persistence; residual below) | revert line() home merge to HOME_NAMES[row.home] | 56 / 1: block_count_home_persists_across_frames ONLY |
| F4 | P2 | CLOSED | remove take_with's percopy_if_untagged() | 56 / 1: block_count_tracked_take_tagged ONLY |
| F5 | P2 | CLOSED | guard_accumulate back to global key (0,0) + no BESIDE filter | 55 / 2: block_count_repeat_excludes_beside AND block_count_repeat_per_range_not_conflated (exactly its two) |
| F6 | P2 | CLOSED | note_fetch back to (derived, _rounding_residual), no assignment | 56 / 1: block_count_derived_remainder_assigned ONLY |
| F7 | P2 | CLOSED | remove both note_opened_nonfault hooks | 56 / 1: block_count_non_fault_open_counted_not_vanished ONLY |

Every revert fails ONLY its own named test(s); the other 56 (or 55 for F5) pass.
These are true per-finding controls.

All-seven reverted together (the fixer's fail-before claim, reproduced):
  test result: FAILED. 49 passed; 8 failed; 0 ignored; 0 measured; 1353 filtered out
  The 8 failures are EXACTLY the new tests: block_count_ms_bar_net_integration,
  block_count_fill_copy_up_attributes_to_title_source,
  block_count_home_persists_across_frames, block_count_tracked_take_tagged,
  block_count_repeat_excludes_beside, block_count_repeat_per_range_not_conflated,
  block_count_derived_remainder_assigned,
  block_count_non_fault_open_counted_not_vanished. The original 49 pass.

The first reviewer's two broken-variant probes STILL FAIL (reproduced):
  A. note_ask made a no-op (early return even when on): block_count_ask_live FAILED
     (tests.rs:80, no row created). 16 ask-dependent tests fail in total; ask_live
     is among them. The ask instrument-live must-fail CAN fail.
  B. classify_guard fault_opened exclusion removed (only resting excluded):
     block_count_bit_state_excludes_fault_opened FAILED, panicked tests.rs:462
     "assertion left == right failed: the fault-edge exclusion" (left Some(4)
     CL_PROTECTED, right None). The fault-edge exclusion must-fail CAN fail.

## Verification against the original defect (integration, not just the fold)

F1 (MS BAR net). CONFIRMED end to end. line() (blockcount.rs:964) now feeds
ms_bar_net(asking_us_sum, guard_us_sum + guard_self_sum, 0, guard_self_sum). Since
guard_us_sum is already NET (guard_accumulate:458 subtracts the in-span self) and
asking_us_sum is the GetWriteWatch-ONLY kernel clock (note_ask:320 reads KERNEL_US,
fed by bc_kernel at watch.rs:756-770 wrapping just the GetWriteWatch call), the fold
returns asking + guard_net. The reviewer's probe numbers reproduce: asking kernel
1000 us + guard span 800 us with self 100 us (net 700) -> the named integration test
drives ask()/guard_begin()/guard_self_us_add(100)/guard_accumulate(800) then line()
and asserts "NET 1.700 ms" and "in-span self-cost 0.100 ms SUBTRACTED" (tests.rs:1058-
1059). The asking-note self (SELF_ASK_US) is printed apart (blockcount.rs:830/835),
never subtracted. The old fold printed 1.588 (1.700 - 0.100 - 0.012); my F1 revert
reproduces that failure. The integration is correct, not just the pure fold.

F2 (Fill copy-up attribution). The inline defect is CLOSED. Step::up_target
(host.rs:3709) maps Fill(_, src, ..) -> (UP_FILL, *src); Copy(dst)/Placed(p.dst)
keep their title dst. The Step enum doc (host.rs:3661) confirms Fill is "a copy of
title memory into the list's own upload memory" (dst = upload, src = title), and
run_deferred executes Fill with copy_mapped(dst, src, len, false) (host.rs:14276,
title_dst = false) and gave(CPU_FILL, 0, src, len) (:14260). Independent corroboration:
host.rs:4791 and :5201 already use Fill's SRC as the title range. The named test
drives a real Step::Fill whose dst is a non-reservation upload address (lookup None)
and whose src is a title reservation, asserting the target is (UP_FILL, title.base)
and the row lands on the title block (tests.rs:1078-1084). The hook is inside
if on() (host.rs:14389) and step_us is captured before up_target/note_up, so the
attribution decision is not inside the span it reports. RESIDUAL GAP: see New
finding N1 (the gathered-fill path bypasses this hook entirely).

F3 (home persistence). CLOSED for persistence. HOMES (blockcount.rs:265) is a
persistent Mutex<BTreeMap<u64,u8>> keyed by reservation base; note_home:708 inserts
first-wins; line():792 clones it and :855 merges it into any row whose home was
cleared by the per-frame ROWS take. The named test places once, prints frame 1
(home:lowprivate), keeps the row alive with a copy-up (NO new placement), prints
frame 2 and asserts home:lowprivate and NOT home:unknown (tests.rs:1098-1104).
Because HOMES is never taken per frame and is merged at every line(), home is present
on frame 2 AND every later frame (the mechanism is frame-independent). RESIDUAL:
HOMES has no production eviction and is first-wins per base, so it can grow
unboundedly and leak a stale home across a remap (New finding N2).

F4 (tracked take tag). CLOSED. take_with (watch.rs:2183) now calls
percopy_if_untagged() before writes_with, exactly as the writes wrapper (:1959).
percopy_if_untagged (blockcount.rs:127) short-circuits when off (no thread-local
touched) and tags PerCopy only when untagged. The named test drives a real
Tracked::take of a kernel-write-watched range with a dirty page and asserts
Untagged == 0 and PerCopy >= 1 (tests.rs:1122-1123).

F5 (repeat excludes BESIDE + per-range). CLOSED. guard_accumulate (blockcount.rs:446)
keys LAST_REPORTED by the guard range (start, end) and excludes CL_BESIDE from both
the stored set (:448) and the repeat count (:450). The two named tests reproduce:
BESIDE-then-protected is not a repeat (tests.rs:1148), and range A's repeat survives
range B's intervening asking (tests.rs:1176). My F5 revert (global key + no BESIDE
filter) fails exactly these two.

F6 (DERIVED remainder). CLOSED. note_fetch (blockcount.rs:621-624) assigns the
rounding residual to the last block (saturating_add), the note_back_put_fetch
pattern, so the per-block parts sum to the fetch span exactly. The named test uses
101 us over two equal scanned blocks (50+50, residual 1) and asserts the parts sum
to 101 (tests.rs:1200). The "zero by construction" overclaim is withdrawn (the fold
truncates; the residual is non-zero before assignment). The builder comment in
tests.rs was corrected (the only removed tests.rs line).

F7 (non-fault opens counted). CLOSED. note_opened_nonfault (blockcount.rs:506)
increments a new opened_nonfault tally, hooked at the two NON-fault production
g.opened sites: opened_for_writing (watch.rs:2748) and settle_unlocked (:5980),
printed beside opened (blockcount.rs:902). I grepped every .opened( receiver in
watch.rs: the production sites are exactly 2743, 5976 (non-fault, hooked) and 7730
(fault handler, counted by note_fault_opened:7733); the other three (9654/9731/9887)
are inside #[cfg(test)] functions. So no production non-fault open is missed. The
named test drives the real locked opened_for_writing path (test_open_unlocked_here
forced off) and asserts opened_nonfault >= 1, faults_opened == 0, faults_all == 0
(tests.rs:1235-1237). The settle_unlocked hook is code-verified, not driven (needs
SETTLE slots; named by the fixer).

## ATTACK results

- OFF path alloc/lock/kernel: NONE added. Every new hook short-circuits on !on()
  (one OnceLock read): note_opened_nonfault (blockcount.rs:507), percopy_if_untagged
  (:128, the || short-circuits before touching POP), note_home's HOMES insert (:700
  guard before :708), line()'s HOMES clone (:785 returns None before :792). The
  up_target refactor sits inside if on() (host.rs:14389), so OFF never calls it.
  off_path_byte_identical and block_count_observer_no_resetting_call pass in the 57.
- Persistent HOMES on the OFF path: NO. HOMES is locked only inside note_home and
  line(), both gated by on(). OFF never locks or inserts HOMES. The static exists
  but is inert off.
- Timer inside the span it reports: NO. bc_kernel (watch.rs:756-770) reads
  Instant::now before GetWriteWatch and elapsed after, measuring only the kernel
  call (the asking term). step_us (host.rs:14390) is captured before up_target/
  note_up. guard_accumulate's began (blockcount.rs:437/474) measures the accumulate's
  OWN cost into SELF_US (the arm overhead print), NOT into guard_self_us, so it is
  not subtracted from the guard span (which excludes the accumulate). No double count.
- up_target change for Copy/Placed: NONE. Copy -> (UP_COPY, dst), Placed ->
  (UP_PLACED, p.dst), identical to the old match. The old _ => (UP_KINDS, 0) with
  kind < UP_KINDS guard becomes _ => None (skipped): equivalent. OFF unchanged.
- Unrelated change: NONE. The fix diff is 4 files (blockcount.rs, blockcount/tests.rs,
  host.rs, watch.rs), all count-arm. tests.rs is purely additive except ONE removed
  comment (the F6 "zero by construction" overclaim); no existing test assertion was
  weakened (the original 49 are intact). The only removed production lines are the
  old inline (kind, dst) match in run_deferred (the F2 hook, inside if on()). The
  original 11 arithmetic-preserving deletions of the base batch are untouched; the
  fix alters no production behaviour.
- faults(all) top-of-handler: UNCHANGED. note_fault_all at watch.rs:7628, before the
  store-beside early return at :7632-7639 (titlewrite::store -> return :7639).
  handler_timer at :7629 on every exit path.
- No GetWriteWatch added: CONFIRMED. bc_kernel wraps the EXISTING call; the
  observer control (KERNEL_CALLS, cfg(test)) shows the same call count on/off.

## New findings (severity, smallest fix)

N1 (P2, I_Lim, residual/pre-existing, NOT a regression) gathered fills have no
per-block copy-up attribution, so F2's deliverable is still unmet in a typical run.
run_deferred's gather_fills branch (host.rs:14270-14274) does batch.push_fill(dst,
src, len) then `continue`, SKIPPING the inline note_up hook at :14389. The gathered
fills are drained by Batch::fill (host.rs:15866-15897), which calls copy_mapped(dst,
src, len, false) and records ONLY note_site_us(SITE_FILLS, took) (the US ledger),
with NO per-block note_up. gather_fills(wide, soft) = wide || soft (:15118);
wide_fills() defaults ON when wide_refresh() is on (:15096), and wide_refresh()
defaults ON at >=4 logical CPUs (:14707). This rig (32 threads) therefore gathers
the dominant Fill population (7,000-12,000 a frame, ~500 bytes each, ~5 ms), so
per-block UP_FILL bytes read ~0 in a default run EVEN AFTER the F2 fix. The inline
src attribution (the fix) only runs when wide_fills off AND soft_fast off. The
reconciliation bar still passes because refresh dominates (first review: refresh
40.9 of 48.3 MB), so the bar does NOT catch it. The fixer's "full run_deferred copy
path code-verified" overstates coverage: it verified the inline Fill src decision but
missed the gather_fills -> Batch::fill bypass. The first review's requested real-path
positive control "a Step::Fill through run_deferred" was not delivered (the named test
drives up_target + note_up directly, not run_deferred execution, and not the gathered
path). Smallest fix: in Batch::fill's drain, add per-block note_up(src, len, UP_FILL,
per-fill us) so gathered fills attribute to the title source (apportion the site us,
or attribute bytes with the site ledger carrying the us); OR explicitly name the
gathered-fill per-block blindness in the line/notes so the integrator does not read
UP_FILL as complete. Until then, do not take per-block fill bytes from a run of this
commit. F2 itself (the named inline dst defect) is CLOSED; this is a separate gap.

N2 (P3, I_Lim, count-only) HOMES is uncapped and first-wins per base, so it can grow
unboundedly and leak a stale home across a remap. HOMES (blockcount.rs:265) is
inserted first-wins (note_home:708 entry(base).or_insert(home)) and merged at print
(:855 homes.get(&base)). It is cleared ONLY by forget() (:998), which is #[cfg(test)];
there is NO production eviction. (a) Growth: one entry per distinct reservation base
ever placed, never pruned in a run. Entries are tiny (u64->u8), and the title's
reservation bases are largely stable (the five allocator blocks), so practical growth
is slow, but it is uncapped in principle. (b) Stale home: HOMES is keyed by base alone,
NOT by the memclass generation (unlike the lookup cache, :164-175). If a reservation
at base B is freed and re-reserved (a remap) with a different class or a different
placement home, note_home re-fires but or_insert keeps the OLD home, and a new row
(base, newclass) with home NONE merges the stale home from HOMES.get(B). The named
test only covers a stable reservation across two frames, not a remap. The fixer's F3
note claims "one home per reservation, stable across frames" but does not name growth
or remap. Smallest fix: key HOMES by (base, generation) or store the generation and
refresh when it changes; evict on reservation free; cap/evict for growth. Count-only
diagnostic, rare in practice, so P3, but it should be named or fixed before the home
column is relied on across scene changes.

## The two named limits, judged

- LAST_ASK still global (the fixer named it; F5 named only LAST_REPORTED). REAL
  conflation under parallel guards, acceptable as a named limit for this count stage.
  guard_begin (blockcount.rs:397-408) replaces the global LAST_ASK and sets the
  thread-local PREV_ASK to the previous GLOBAL value. Under parallel guards on
  different threads/ranges, a thread's PREV_ASK can be another range's asking instant,
  so the fault-edge exclusion's "opened since the last asking" window is conflated
  (it can misclassify a fault-opened block vs the bit-state tally). I_Lim, count-only,
  out of F5's named scope, and named by the fixer. Acceptable for the count stage;
  residual P3 for the integrator (key LAST_ASK per range/thread if the exclusion is
  relied on under parallel guards). Not blocking.
- LAST_REPORTED uncapped (the fixer named it). Acceptable named limit. The per-range
  BTreeMap (blockcount.rs:298) holds one block-set per distinct guarded (start, end)
  range, never evicted in production (forget is cfg(test)). Bounded in practice by the
  title's protection-range churn; uncapped in principle, slow growth, count-only.
  Acceptable for the count stage; smallest fix if relied on long-run: evict ranges not
  seen recently or cap. P3, not blocking.

## What remains UNKNOWN / not checked (labelled)

- No game run (count-only; MAX runs the phases). Per-block shop numbers unmeasured
  (U_Lim). N1 means a run of this commit would show UP_FILL per-block ~0 for gathered
  fills; that is code-derived, not run-measured here.
- F2 full run_deferred execution path (copy_mapped / gather_fills branching / Batch)
  is code-verified, not driven in a unit test (I_Lim: driving it needs a HostList +
  Batch + upload memory). N1 is the concrete consequence I confirmed by code.
- F5/F7 concurrency under real parallel guards: code-derived, not measured (U_Lim).
  The per-range repeat keying and the non-fault open hooks are single-threaded in the
  tests; LAST_ASK global conflation (above) is the named parallel residual.
- F7 settle_unlocked hook: code-verified, not driven (needs SETTLE slots; I_Lim named).
  The open-page blind spot (flag 1, canary separate) is unchanged and still named.
- LATE / ALLOC arms still printed not joined (arm blocked); settle-intersection /
  critical-path / read-census-raw-load not joined (switch off). Unchanged.
- MS BAR compare term (S1 POOL_COUNT) still not joined; the bar prints "compare
  absent: not a go". F1 corrects the NET figure, not the compare join.
- Sources: graphify-notes searched for the topic (no decisive node for this recent
  fix); the code graph snapshot (src-current c651a290e) predates the new blockcount.rs
  module, so the diff was read directly. Kit (GDKX) and Exa not applicable: this is a
  count-only instrumentation review, no title-visible behaviour and no console
  guarantee touched (the arm is OFF byte-identical). Per-source reason recorded.

## DISK / scratch note

The shared external target I first reused (target-table-wait) was PRUNED mid-review
by its concurrent owner session (check:build-table-wait finished and reclaimed it),
which failed one probeB build with os error 3 (writing into a vanished dir). No code
issue; the scratch was restored clean. I then created my OWN external target
(target-count-refix) so no concurrent session could prune it, and re-ran probeB and
check.py there. C: stayed above the 20 GB floor (23-25 GB free throughout; the prune
of target-table-wait restored headroom). The menu base result was cached, so check.py
did NOT rebuild the base. At handback I remove my scratch worktree (count-refix-scratch)
and my own target (target-count-refix). I pruned nothing shared or shipped. MAX should
note the concurrent-prune hazard when a review shares another session's warm target.

## Handback

PASS WITH FINDINGS. The seven named closures (F1-F7) are real, each with a genuine
per-finding must-fail control I reproduced individually (56/1, F5 55/2), the
all-seven revert gives exactly 49/8 (the new tests), and both broken-variant probes
still fail. Gates re-derived: 57 pass, check.py NO NEW FAILURES, menu known
pre-existing. OFF byte-identical, no GetWriteWatch added, faults(all) top, 11
deletions preserved, no unrelated change. TWO residuals: N1 (P2, gathered fills have
no per-block note_up, so UP_FILL per-block ~0 in a typical run; F2's deliverable
partially unmet, fixer coverage claim overstated) and N2 (P3, HOMES uncapped +
stale-home across remap). Two named limits (LAST_ASK global, LAST_REPORTED uncapped)
judged acceptable for the count stage. The count run may proceed; do NOT read
per-block UP_FILL bytes as complete until N1 is fixed or named in the line. MAX reads
the diff before any run (CONDUCTOR step 6). Nothing here runs the game.