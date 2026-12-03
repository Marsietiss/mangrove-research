# STEP1-RECHECK-1: independent re-check of the count-by-block design, revision 2 (new mechanisms only)

Re-check sub-agent, 2026-12-03. NARROW SCOPE: attack only the mechanisms revision 2 newly
introduced or changed, and verify the seven P0 closures are real. Not a re-refute of the whole
design. Documents only: no code, no cargo, no game, no network writes, no worktree edits, no
subagents. A game eye run (exp3-fast) is up; nothing here launches, stops or touches it.

Target: STEP1-COUNT-BY-BLOCK-DESIGN-1.md revision 2 (1713 lines). Read with it:
STEP1-REFUTE-A-1.md, STEP1-REFUTE-B-1.md, CONDUCTOR.md, CLAUDE.md, PROJECT.md, AGENTS.md,
GUARD-WRITTEN-1.md, GX21-FAITHFUL-ORIGIN-1.md, the WORKBOARD tail (2910-2933) and MAX-MORNING top.
Baseline: read-only build-l5-pb14, HEAD verified 8c2ad1e1de86b36af82b5caf7e20c96de27917a7 (8c2ad1e),
clean. Every load-bearing file:line below was read in that worktree at that pin. C: 28.7 GB free.

Labels: CODE (read at 8c2ad1e), MEASURED (a recorded run/note), THEIRS (reference line, not
re-derived), GUESS. Limits H_Lim / I_Lim / U_Lim; PB-13 the only established H_Lim. Nothing here
declares anything impossible. No kit text, no personal handles, no local user paths (worktree-relative
code paths, W-relative doc names), no em dashes.

Sources, per the holy-grail rule: graphify-code indexes src-current (c651a290e), NOT build-l5-pb14,
so it cannot ground a pin-specific file:line; direct Read/Grep of build-l5-pb14 at 8c2ad1e was the
grounded route (the same choice the design and both refuters recorded). graphify-notes: the topic
nodes (GX21-FAITHFUL-ORIGIN, GUARD-WRITTEN, the DONE-LADDER line, the port-map/ownership board lines)
were reached through the design's own source list and the board tail and re-read as files; the four
build-order notes were confirmed present by Glob. graphify-kit: not re-walked; every console rule
here enters through the kit-cited contract ids the design already uses (CP/GX/LD/MEM/WT/PB), no kit
text reproduced. Exa: not used; every fact is local (our code, our notes, the kit-cited contracts).

---

## VERDICT: BUILD WITH CHANGES (the count batch only)

The count batch is buildable and the seven P0 fixes are real in direction: the guard bit-state
population is counted where it is produced, the refresh copy-up joins COPY_CENSUS across all six
PREPARING sites, copy-back is at fetch granularity with a DERIVED-or-absent per-block column, the
resetting re-ask is replaced by a no-kernel peek, the arms run one per phase, the ownership table no
longer inverts placement, and every S2 gate names a producing stage. No behaviour stage is approved.

But five of the NEW mechanisms have spec gaps that a literal build would turn into a wrong or blind
number, and two of the seven closures are therefore "closed with changes", not "closed". All are
text-fixable inside the count; none is a behaviour change and none is an impossibility. The LATE and
ALLOC count arms stay BLOCKED from the batch (their owners' texts still carry the withdrawn claim,
and the peek's measurement deliverable is incomplete, F1). The smallest fixes are named per finding.

Why not BUILD THE COUNT BATCH unqualified: the guard tally as specified double-counts fault-opened
blocks and misses a whole reported-written class (F2), and the MS BAR terms are inflated by the
instrument's own in-span cost that is printed but never subtracted (F3). Those are in the batch (P1,
P6) and corrupt the very numbers A-P0-1 and B-P1-4 exist to produce. Why not DO NOT BUILD: every
finding is a small text addition to a count that is otherwise the right shape, the peek is
implementable from an existing function (F1), and the phase table genuinely removes the journal
contamination (verified, could-not-break).

---

## FINDINGS ON THE NEW MECHANISMS

### F1 (P1, the writes_peek deliverable, B-P0-1): the peek removes the hazard but is blind to the late-write population it exists to count

CLAIM UNDER TEST (2.10, P3): writes_peek "(a) answers from the journal or the epoch map when covered,
(b) otherwise returns Uncovered and COUNTS it ... (c) NEVER calls GetWriteWatch", and P3 answers
"late_cpu / would_overwrite per path per region". Section 5 names "the uncovered-write rate during a
peek is U_Lim (reported as a third tally, not guessed)".

CODE (build-l5-pb14, watch.rs):
- A no-kernel journal reader ALREADY EXISTS: `asked(start, end)` :1891, doc "What writes would say ...
  from the journal alone, if the range lies in one asked ahead ... None if the kernel would have to be
  asked." It checks ahead coverage (:1896) and owned (:1903/:1910) and returns the journal set or None.
  It never calls GetWriteWatch. So the peek IS implementable (the fix is real), but 2.10 says "a NEW
  function, not an edit of writes" and never cites `asked`; the design's own consume-do-not-duplicate
  rule says extend `asked` with the uncovered tally, not invent a parallel reader.
- `epochs_start()` :146 is a one-time idempotent init (EPOCHS_STARTED flag), not a per-call epoch
  advance, so a peek built on `asked` is a pure reader after init: it does not contaminate the journal
  or the epochs. This is what makes the phase isolation work (could-not-break).
- The journal answer is the SUBMIT-TIME set. `answer_ahead` :353 returns `j.written.range(first..last)`
  (:364), the pages `note_found` :369 recorded at the last kernel ask, plus our own `wrote` :1760 notes.
  A raw title store to a write-watched page after that ask is in the kernel bit state ONLY; it is not
  journaled (the fault handler :7471 sets BESIDE/opened, it does not note the journal; a write-watched
  raw store does not fault at all). `ask_ahead_done` :1478 clears `j.ahead` unless `kept`.
- Therefore at LAND time a landed piece is either UNCOVERED (ahead released, the common case: the relay
  lands after the submission's asking is done) -> the peek returns Uncovered, a coverage tally of
  ranges, NOT a count of the writes inside them; or COVERED (ask_once keeps the asking standing,
  `kept`) -> the peek returns the submit-time journal set, which EXCLUDES the post-submit pre-land
  stores. In BOTH states the peek cannot see the late CPU writes that are the LATE arm's whole subject.

CONCRETE SEQUENCE: piece uploaded at submit T0 (ahead ask journals the pre-submit writes); title stores
V2 at T1 (after submit, before land); land at T2. P3's peek re-ask at T2: ahead released -> Uncovered
(the V2 store is not counted, only the range is tallied "not observable"); or kept -> the T0 journal set
(V2 absent, late_cpu reads 0). P3 prints "late_cpu 0, uncovered N" and the race population is invisible.
The must-pass `writes_peek_counts_journal_write_before_land` tests a write the journal saw BEFORE the
land (a T0 write), not the T1 late store, so it passes while the arm is blind to the race. The must-fail
`late_upload_count_does_not_change_the_next_refresh` proves byte-identity (the hazard is gone) but says
nothing about whether the arm measures the race.

THE RULE IS STRICTER THAN ITS OWN TEST: 2.10 says "NEVER calls GetWriteWatch"; the must-pass
`block_count_observer_no_kernel_call` says "a RESETTING call in any count arm FAILS". The hazard is the
RESET flag (:720/:734 WRITE_WATCH_FLAG_RESET=1), not the read. GetWriteWatch with flags=0 reads the dirty
set WITHOUT clearing it: a pure observer that DOES see the late writes. The code's own cost comment
(:867-870) puts a resetting call at 30-70 us whatever the range; a non-resetting walk costs the same, so
the cost is real but is a budget problem, not a byte-identity problem.

SMALLEST FIX (choose one, state it): (a) relax the rule to "no RESETTING kernel call"; let the peek read
uncovered ranges with GetWriteWatch flags=0 (no reset, no production journal note), coalesced to one walk
per reservation per frame (the ask_by_res shape) to bound the 30-70 us cost; late_cpu = the flags=0 dirty
set minus the submit-time journaled set. This restores the measurement and still passes the no-resetting
must-pass. OR (b) keep the no-kernel peek and RE-SCOPE the LATE deliverable: late_cpu counts only
journal-visible writes (our copies, fault-recorded writes at the next asking); the raw-store late
population is U_Lim in BOTH coverage states (covered-stale AND uncovered-blind, not just the uncovered
rate); would_overwrite moves to the byte-canary / CAS refused_bytes arm. Either way name that the covered
answer is the submit-time set, and cite `asked` :1891 as the function to extend. The positive control must
inject a post-submit pre-land store and require the arm to see it (or require the Uncovered tally to fire
and the late_cpu column to print n/a, never 0).

CLASS: I_Lim (the flags=0 observer is implementable) / U_Lim (the raw-store late rate under a pure
no-kernel peek). NOT a byte-identity defect once the reset is gone; the hazard fix itself is sound.
RULING ON B-P0-1: closed for the byte-identity hazard; the measurement deliverable is incomplete as
specified. The LATE arm stays blocked until F1 is answered in its text (with the withdrawal, F-prop).

### F2 (P1, the guard written-without-fault tally, A-P0-1): the six classes are not exhaustive and the tally double-counts fault-opened blocks

CLAIM UNDER TEST (2.2): at watch.rs:4607 a per-guard-block tally of "reported written WITHOUT a fault",
six classes (i BESIDE, ii in_air, iii foreign, iv left_alone, v protected-not-clean, vi
not-protected-rearmable-false-or-arm-failed) plus vii repeat; must-pass `block_count_fault_opened_tally`
(a block opened by a fault increments the fault and opened tallies, NOT the bit-state tally).

CODE (watch.rs): `known = g.clean.word & !(BESIDE.word | in_air) | g.absent.word` :4602; with
`port_guard` skip, `known &= !g.arming.word` :4603-4605; `written.extend(!known ...)` :4607. So a block
is reported written when !absent and (!clean OR BESIDE OR in_air OR (skip AND arming)).
- GAP 1 (a missing class): a CLEAN block that another asking is arming (`g.arming`, skip on) is reported
  written via the arming term and left as is (:4627-4632, PS_LEFT). It is clean, so it is not iii-vi
  (those are !clean); it is not BESIDE/in_air. It fits NONE of the six. The six classes are not
  exhaustive of the !known population whenever port_guard skip is on. GUARD-WRITTEN-1 scoped its six to
  site 0x500000000; the design's tally is per block across all sites, so the arming class appears.
- GAP 2 (double-count): a block opened by a write fault is recorded in `Guards.opened` (:3225, set by
  `opened()` :3261, called from the handler :7610) and `rests` :3256 keeps it un-rearmable for the rest
  window. At the next guard() it is !clean (opened) -> reported written :4607, AND the fault was already
  counted (:7636 C::GuardFaults, :7639 What::Fault). The same write event lands in BOTH the fault tally
  and the "written without a fault" tally. A resting block falls in class vi (rearmable false via rests),
  so the label "without a fault" is false for it. The must-pass names the right outcome (exclude it) but
  the spec never names the exclusion mechanism.

SMALLEST FIX: (1) add class viii "being armed by another asking (skip/arming, PS_LEFT)" with its own lane,
and a must-pass that injects an arming block. (2) Name `g.opened` (:3225) as the fault-edge exclusion:
subtract blocks opened by a fault since the last asking from the bit-state tally and count them in the
fault/opened tally; class vi excludes resting-after-fault blocks. (3) Note the exclusion is best-effort:
`opened` is bounded at 8192 and evicts under pressure (:3262-3267), so under heavy faulting an evicted
block re-enters the bit-state tally; print the eviction count or bound the claim. (4) The always-compiled
"faults (all)" tally must hook the TOP of the write-fault branch (before the store-beside early return
:7515-7523), because store-beside faults return at :7522 WITHOUT reaching :7636/:7639; a tally hooked only
at the open path counts opened faults, not "all", and the store-beside writes (BESIDE class i) are then
the only record of those faults.

CLASS: I_Lim (measurement spec). The population IS counted at :4607 (the fix direction is right); the
class list and the fault-edge exclusion need the named additions for the number to be honest.
RULING ON A-P0-1: closed with changes. The must-fail/must-pass CAN fail (they name the right outcomes),
but a builder following the six-class spec literally produces a mis-classifying, double-counting tally.

### F3 (P1, per-arm self-cost, B-P0-2 / B-P1-4): self-cost is printed, not subtracted, and the tally sits inside the span it reports

CLAIM UNDER TEST (2.8/2.9): each phase prints its own self-cost; the MS BAR (3.2) is asking ms + guard ms
+ compare ms > 1.5 ms, joined P1+P6.

CODE: the guard bit-state tally hooks :4607, INSIDE guard() (:4458-4665). The guard() span is timed into
C::GuardUs by the Instant pair at :1979-1988 (guarding = now() at :1979, guard() at :1980, us added at
:1985). So the per-reservation guard ms the design extends from C::GuardUs INCLUDES the tally's own cost
at :4607. The per-ask wall-us clock (2.1) is not named: if it wraps kernel_written (where the census note
and the class_of lookup sit) rather than the GetWriteWatch-only prepsplit KERNEL_ASKS span (:731-743), the
asking ms also includes the census note. 2.8 prints self-cost arm-wide ("self ms M") and says the ON frame
line is inflated "when per-piece timers are on" (the copy-back case), but never subtracts the in-span note
cost from the asking/guard terms and never bounds it per term.

CONCRETE SEQUENCE: P1 runs, the guard tally adds a bit test + atomic add + class_of lookup per reported
block inside guard(); the per-reservation guard ms is inflated by that cost; P6's compare ms joins; the
team computes share = asking + guard + compare and reads > 1.5 ms. Up to the arm's whole 0.5 ms budget can
be instrument cost inside the terms, a third of the bar, so the bar can be cleared by the instrument rather
than by title behaviour (the same false-go shape B-P1-4 names for the asking term alone).

SMALLEST FIX: name which clock each per-block ms column uses; measure self-cost PER SITE (not just
arm-wide) and subtract it from the span it sits inside, or place the tally outside the timed span; require
the bar to be cleared by (share - in-span self-cost) > 1.5 ms, or state the per-term inflation bound. The
guard tally is cheap (~330 written blocks/frame at site 0, GUARD-WRITTEN-1), so the guard-term inflation is
likely tens of us; the asking-term inflation depends on the unnamed clock and the ~15k census calls/frame,
so it is the one to bound. CLASS: I_Lim. RULING: B-P0-2 closed for contamination (F-could-not-break); the
self-cost subtraction is a new P1 on the MS BAR terms (B-P1-4's closure is incomplete without it).

### F4 (P1, one home per reservation, B-P0-3): the rule has no producing counter, and two closure tests cannot fail in the batch

CLAIM UNDER TEST (3.13 lowprivate row, 3.12): "the count stage counts ONE of them per reservation, never
both"; must-fails `ownership_lowprivate_pool_mutual_exclusion` (both homes counted, or a second heap on a
pool range) and `ownership_incumbent_not_deleted_before_measured` (a working impl removed on design naming).

CODE: the second-heap hazard is real: `try_open_low_l0_dma(start, len, allow_uav)` at shadow.rs:10698 is
inside the copied_buffer/card_for path (comment :10696), the copy fallback itself; board 2927/2929
(PORT-MAP-VERIFY) confirmed def :1356, gate private_whole :737 a pure VirtualQuery with no owner registry,
lowprivate::reserved :74 notes the same 185 MB placeholder. So the mutual-exclusion rule is correctly named.
BUT section 2 (the counter spec) has no `home:` column on the block row: the row key is (reservation base,
class) (2.1), the coverage word is tracked/known-clean/not-tracked (2.6), neither says which HOME served the
reservation. The "count ONE home" rule is asserted in 3.13/3.12 with no producing line in section 2.

CONCRETE SEQUENCE / CAN-IT-FAIL: in the count batch OP-9 is UNBUILT and the host pool is absent, so a
reservation is served by lowprivate-or-copy only; there is no second home to double-count. The
`ownership_lowprivate_pool_mutual_exclusion` must-fail therefore cannot exercise the real conflict in the
batch; it can only run as a fold/mock against a simulated pool until OP-9 joins. And
`ownership_incumbent_not_deleted_before_measured` is a PROCESS rule (no branch deletes a working impl);
there is no code mechanism it can fail against in cargo. The closure table lists both as named failing
tests without saying they are process/mock gates.

SMALLEST FIX: (1) add a `home:` column per reservation row (copy-path / lowprivate / pool), read from the
placement decision site, so the count is attributable to one home; a must-fail that a reservation served by
the pool with a lowprivate fallback prints one home. (2) Assign `ownership_lowprivate_pool_mutual_exclusion`
to the OP-9 BUILD stage (4.1 item 4) as a gate test that runs when the pool exists, not to the count batch.
(3) Label `ownership_incumbent_not_deleted_before_measured` and `ownership_moves_on_measured_replacement` as
MAX-review process gates (a human checks the table's STATUS against the branch build state), not cargo tests.
CLASS: I_Lim. RULING ON B-P0-3: the TABLE correction is closed (incumbent/target/status, lowprivate row,
pick-by-measurement, no inversion); the "count ONE home" mechanism and the two process tests are not closed
as code tests. The garlic/BAR row IS genuinely pick-by-measurement now (3.4/3.13, STATUS OPEN, the WC_BAR
134817 placements were WC copies not 5eb1fc2, board 2691/2692) - verified, no residual pre-decision.

### F5 (P2, the fetch-span rename, A-P0-3): the rename is not propagated to 2.5

CLAIM UNDER TEST (2.3): the two parts are renamed "fetch span (submit plus wait)" and "merge span".
CODE: confirmed the span includes the submit: relay_card_back's `waiting` clock starts at host.rs:10340
BEFORE Reset/CopyBufferRegion/Close/ExecuteCommandLists/Signal/WaitForSingleObject (:10352-10388), added to
COPY_BACK_WAIT[0] at :10405; the settle path's copying clock :11306 wraps card_back (:11314, which adds
COPY_BACK_WAIT) + hand_back (:11329), COPY_BACK[0] at :11330. So COPY_BACK_WAIT is submit+wait in both paths.
BUT 2.5 still calls COPY_BACK_WAIT "the fetch's copy-queue wait" and writes "moving = total - wait (per
landing)", dropping the "submit plus" qualifier the 2.3 rename established. The arithmetic is correct
(moving = merge+done), but the LABEL silently re-includes the submit in the word "wait" elsewhere, exactly
what the brief asks to check. SMALLEST FIX: use "fetch span (submit plus wait)" and "moving = total - fetch
span" everywhere COPY_BACK_WAIT is described (2.5, 3.6, the handback). CLASS: I_Lim (label). RULING ON
A-P0-3: closed (fetch granularity, DERIVED-or-absent, reconcile, the must-fail can fail); the rename
propagation and the DERIVED basis (F6) are minor text fixes.

### F6 (P2, the DERIVED apportionment basis, A-P0-3): "proportional to bytes" does not say which bytes

2.3 reports per-block bytes "put back and scanned" and a per-block ms "DERIVED (proportional to bytes)".
The two byte columns give different apportionments (a fetch scans every piece but puts back only changed
runs), and the wait is per fetch independent of bytes, so the basis must be named. SMALLEST FIX: name the
basis (scanned bytes, since the fetch covers all pieces scanned) and state it is a proxy, not a causal
attribution; the residual is zero by construction under proportional apportionment (print it for rounding).
CLASS: I_Lim. The DERIVED label and the reconciliation bar are present and sound; this is a precision fix.

### F7 (P2, the phase table's per-piece timer state, B-P0-2): P1 does not name it

2.9 names "per-piece block timers" OFF in P2 and P5, but P1 (which reports "copy-back fetch rows") does not
name their state. 2.8 says per-piece timers inside relay_land's span inflate COPY_BACK[0] and absolute
timings come from a split-only arm. If P1 turns them on, its reconciliation bar is self-consistent (both
sides inflated) but its absolute copy-back numbers are inflated and it is not the split-only arm. SMALLEST
FIX: name the per-piece timer switch state per phase (P1 OFF, fetch rows from the existing waiting/copying
clocks only; P2 is the split-only arm). CLASS: I_Lim.

### F8 (P2, the peek's journal paths): the peek spec misses the published path

2.10's peek answers from "the journal or the epoch map when covered". writes_with answers from the journal
on THREE paths: answer_ahead (:1929), owned (:1933), and guarded && published (:1937-1943). `asked` :1891
covers ahead + owned but NOT published. A peek built on `asked` alone reports Uncovered for a guarded
published range that writes() answers from the journal, over-reporting the uncovered tally. SMALLEST FIX:
the peek mirrors all three journal paths (or names that the LATE pieces are write-watched, not guarded
views, so the published path does not apply to them). CLASS: I_Lim, minor.

### F9 (P2, the reservation cache invalidation, B-P1-3): the cache can return a stale class

2.1's thread-local last-reservation cache avoids the RECORDS read lock "when the reservation is unchanged".
The row key is (reservation base, class) and memclass takes RECORDS.write on every protection change
(:139/:188/:226). A protection change can alter the CLASS while the base is unchanged; a cache keyed by base
alone returns the stale class and the row lands in the wrong class lane. SMALLEST FIX: invalidate the cache
on a class/protection change (key by base + a class generation, or re-query when RECORDS version bumps).
CLASS: I_Lim, minor. The non-allocating class_of lookup itself is sound (one BTreeMap range query, no Vec).

---

## PER-P0 CLOSURE RULING (does the named test test the real mechanism, and can it fail)

| P0 | Closure ruling | Real mechanism or mock | Can the named test fail |
|---|---|---|---|
| A-P0-1 guard bit-state | CLOSED WITH CHANGES (F2) | real: the tally at watch.rs:4607 inside guard(); six classes miss the skip/arming population and double-count fault-opened blocks unless g.opened exclusion is named | yes: `block_count_guard_written_without_fault` and `block_count_fault_opened_tally` drive real guard bit state and can fail; but the spec lacks the mechanism the must-pass asserts |
| A-P0-2 refresh copy-up | CLOSED | real: COPY_CENSUS Batch::update hook (host.rs:15406/15421) + six PREPARING sites + a runtime reconciliation bar | yes: `block_count_copies_reconcile_with_frame_line` fails if parts do not add or refresh is absent (it failed as rev 1 stood) |
| A-P0-3 fetch-granularity copy-back | CLOSED (F5/F6 minor) | real attribution fold + the runtime bar against COPY_BACK[0]/WAIT[0]; the production fetch is one span per fetch (host.rs:10340-10405), verified | yes: `block_count_back_wait_not_multiplied` fails if a two-block fetch doubles the wait or leaves the total unreconciled |
| B-P0-1 no-kernel peek | CLOSED FOR THE HAZARD; DELIVERABLE INCOMPLETE (F1) | real: `asked` :1891 is an existing no-kernel journal reader, epochs_start idempotent; the peek is implementable and pure | the byte-identity must-fail CAN fail with the old arm, but ONLY on the UNCOVERED path (ahead released): if the harness leaves the range ahead-covered the old arm answers from the journal too and the test passes vacuously. The positive control tests a journal-known write, NOT the late population, so it passes while the arm is blind to the race |
| B-P0-2 phase isolation | CLOSED (F3/F7 minor) | real: one arm per phase; the peek writes no journal (verified), so P3 cannot contaminate a later ask census; ask split read from P1 LATE OFF | yes: `block_count_phase_isolation_ask_split` fails with the OLD resetting LATE arm (its note_found journal entries make later asks journal-covered, dropping the kernel-walk count) |
| B-P0-3 ownership table | TABLE CLOSED; ONE-HOME COUNTER + PROCESS TESTS NOT CLOSED (F4) | the table correction is real text; the second-heap hazard is real code (shadow.rs:10698); but "count ONE home" has no section-2 counter | `ownership_lowprivate_pool_mutual_exclusion` cannot exercise the real pool+lowprivate conflict in the batch (OP-9 unbuilt) -> fold/mock until OP-9; `ownership_incumbent_not_deleted_before_measured` is a process rule, cannot fail in cargo |
| B-P0-4 every gate has a stage | CLOSED | real: 4a/4b/4c named; GX21-FAITHFUL-ORIGIN-1.md exists (paper only), the `period` level is UNBUILT (throttle.rs choices 0/flip/gate/writer/writer_n, :1272), the done-ladder alternative is real (6117bef5e, LADDER-LAUNCH-2 ran, RING-ADDRESS-1 blocker); ROAD-TEST-KIT-1.md exists | the must-fails are DOCUMENT-structure tests: they fail against rev 1's text and pass against rev 2; they test the text, not a built mechanism (honest, but they do not guarantee the stages get built). 4b's numeric threshold X is unnamed (minor) |

CLOSURE-HONESTY SUMMARY: no row's test is outright vacuous, but two rows name outcomes the spec does not
show how to achieve (A-P0-1's fault-edge exclusion, B-P0-3's one-home counter), one row's positive control
tests the wrong population (B-P0-1), and two of B-P0-3's tests are process/mock gates mislabeled as code
tests. The document-structure tests (B-P0-4) are legitimate but must be read as text lint, not mechanism
proof. The byte-identity must-fail (B-P0-1) must be constructed on the UNCOVERED path or it passes with the
old arm.

---

## WITHDRAWAL PROPAGATION (7.1, the eight withdrawals)

WITHIN the design: all eight propagated. Grep of the operative text finds the withdrawn claims only in
their WITHDRAWN/corrected contexts: "does not reset bits" (7/697/1543/1581, all withdrawal), "use our BAR
pools / runs well there on ours" (890/1583, withdrawn; 3.4/3.13 now pick-by-measurement), "partly overlaps"
(1545, withdrawn; 2.5 now sequential), "census + desc lever removes reads" (1547/1601, withdrawn; 4.1 item 6
now an unproven lever), tell cost moved to step 3 (875/1271/1326), first-fill/refill moved to step 7
(1078/1499), ASK_FLUSH corrected to baseline (152, watch.rs:1049/1089 verified in the pin), the ownership
inversion replaced (3.13). No residual assertion survives in the design's own operative sections.

TO THE OWNERS' TEXTS: NOT propagated. ALLOC-VERSION-WAIT-DESIGN-1.md:585 STILL asserts "watch::writes
watch.rs:1918 reads the journal/kernel, it does not reset bits at ask time". LATE-UPLOAD-RACE-DESIGN-1.md:344
STILL asserts "The count stage is byte-identical off and on (it only counts)" and "the ON arm adds a watch
re-ask per landed piece ... per-piece re-ask adds" with no bound. So the design's block ("LATE/ALLOC arms
BLOCKED until their own texts carry the no-kernel observer correction") is LIVE and correctly stated.

DOES THE BLOCK ACTUALLY PREVENT JOINING: it is a TEXT/PROCESS gate (the integrator joins the arms, MAX reads
the joined diff), not an automatic code check. Its code enforcement is the must-pass
`block_count_observer_no_kernel_call` ("a resetting call in any count arm FAILS"): IF that test is wired to
the LATE arm's real re-ask call site (not a mock), a still-resetting arm fails it and cannot join. The design
does not say the test drives the real LATE path; name that wiring so the block is enforced by a failing test,
not only by reviewer discipline. Until the owners' texts carry the correction AND F1's deliverable scope is
answered, P3/P4 print "not joined (arm blocked: resetting ask)" and the batch builds without them. This is
consistent with the count batch being buildable now.

---

## WHAT I COULD NOT BREAK

- The peek's IMPLEMENTABILITY and purity: `asked` :1891 already reads the journal without the kernel;
  `epochs_start` :146 is idempotent init; the peek writes no journal and resets no bit. The byte-identity
  hazard fix is sound (the reset flag :720/:734 is the only state change, and the peek avoids it).
- The phase isolation from JOURNAL contamination: with the peek, P3's LATE arm cannot make a later ask
  journal-covered, so the ask split is independent of instrument order; the production asks (the old path)
  write the journal identically in every phase. The counters reset per frame; the fault book is diagnostics;
  no instrument state leaks across phases. (The self-cost inflation, F3, is a different issue: it is inside
  a phase's own number, not a cross-phase leak.)
- The fetch-span code fact: COPY_BACK_WAIT includes the fetch list's CPU submit in both the relay
  (host.rs:10340-10405) and settle (:11306-11330 via card_back) paths; the 2.3 rename is correct, and the
  relay/non-relay asymmetry (the earlier fence wait in LATE_WAITED/SUBMISSION_US[1], not COPY_BACK[0]) holds.
- The ownership TABLE correction: placement incumbent HIS working+measured, target OURS OP-9 HELD unbuilt,
  ownership moves only on a measured replacement; lowprivate added as the incumbent home with mutual
  exclusion + pool-check-first; garlic/BAR genuinely pick-by-measurement; quiet BLOCKED on AllocRecord v1;
  the L0 dirty-run route NOT a duplicate of our merge. No row still inverts a mechanism.
- The build-order gate owners are REAL notes, not invented: GX21-FAITHFUL-ORIGIN-1.md (paper only, the
  `period` level unbuilt, honestly labeled), the done-ladder line (count built 6117bef5e, LADDER-LAUNCH-2 ran,
  RING-ADDRESS-1 the current blocker), ROAD-TEST-KIT-1.md (the road spot + save backup). 4a is a design+refute+
  build stage whose source is a real paper; the S2 live arm is blocked on all three (4a/4b/4c), stated.
- The eight withdrawals are marked explicitly and propagated within the design's operative text.
- The A-P0-2 refresh join and the A-P0-3 fetch-granularity reconciliation: the six PREPARING sites and the
  COPY_CENSUS Batch::update hook are real, the bar can fail, the DERIVED-or-absent rule is sound.
- PB-13 the only H_Lim; every limit here is I_Lim or U_Lim; no impossibility claim in the design or here.

---

## WHAT I DID NOT CHECK

- I did not re-refute the whole design, OP-9, the CAS/AllocRecord semantics, or the descriptor residual;
  scope was the new mechanisms and the seven closures only.
- I did not build, run or time anything; no number here is a new measurement. The 30-70 us ask cost is the
  code's comment (:867-870); the 0.5 ms budget / 1.5 ms bar / 4.6-6.7 ms count precedent are the design's and
  CPUONLY-COUNT-RUN-1's, quoted not re-measured.
- I did not verify the side-branch instruments' own lines (COPY_CENSUS a1a8d5095, settle-count 68dfdf19d,
  back-split 5717ac1cf, ringbook 71b06a266/182f46ffe, cpuonly-count cbfbd7d06) beyond the baseline hooks they
  join; their line numbers are their notes' and must be re-read in the worktree that builds the batch.
- I did not verify the contributor's tree or the 35->25 beach figure (THEIRS); the crosswalk/run card remain
  U_Lim until his run card arrives.
- I read GX21-FAITHFUL-ORIGIN-1.md sections 0-3 (verdict, contract map, hooks) to confirm the `period` level
  and its unbuilt state, not its full wait-condition proofs; the throttle.rs level set was verified directly.
- The flags=0 GetWriteWatch observer (F1 fix a) is documented Windows behaviour (the RESET flag is the only
  state-changing flag); I did not run a card/host test to confirm a non-resetting walk sees a concurrent late
  store on this driver. It is I_Lim implementable, U_Lim until witnessed; the design's injected control settles it.

---

## SMALLEST CHANGES, IN ORDER (before/while building the count batch)

1. F2: add the skip/arming class (viii) and name the g.opened fault-edge exclusion (+ the eviction caveat and
   the top-of-handler "faults (all)" hook) in 2.2, so the guard tally is exhaustive and disjoint from faults.
2. F3: name each per-block ms clock; measure self-cost per site and subtract it from the span it sits inside
   (or tally outside the span); require (share - in-span self-cost) > 1.5 ms for the MS BAR.
3. F4: add a `home:` column per reservation row; move the pool+lowprivate mutual-exclusion must-fail to the
   OP-9 build stage; label the two ownership process rules as MAX-review gates, not cargo tests.
4. F1: in 2.10 cite `asked` :1891; either allow a non-resetting GetWriteWatch (flags=0) peek with a
   per-reservation per-frame coalescing bound, or re-scope the LATE deliverable and name the covered-stale +
   uncovered-blind late population U_Lim; fix the positive control to inject a post-submit pre-land store.
   Carry this AND the withdrawal into ALLOC sec 6 (:585) and LATE sec 6 (:344) before those arms join; wire
   `block_count_observer_no_kernel_call` to the real LATE re-ask site.
5. F5/F6/F7/F8/F9: propagate the fetch-span rename to 2.5/3.6; name the DERIVED apportionment basis; name the
   per-piece timer state per phase; mirror the published journal path in the peek (or scope it out); invalidate
   the reservation cache on class change.

No behaviour stage is approved. The count batch (block count, S1, instruction-book canary, DESC stage 1,
settle/back-split) is buildable after fixes 1-3 and 5; the LATE/ALLOC arms stay blocked until fix 4 and the
owners' text corrections land. Nothing here is built.