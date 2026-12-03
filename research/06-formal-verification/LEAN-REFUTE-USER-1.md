# LEAN-REFUTE-USER-1: independent source inspection of the core model (user, 2026-12-02 21:5x)

The user inspected `W\lean\ZeroCopy.lean` directly (no Lean checker on their side; these are
source-inspection findings, not proof-checker results). MAX verified EVERY finding against the
file at the cited line before acting. All eight are CONFIRMED. This is the refute step of the
CONDUCTOR loop applied to the formalization itself, and it is the second time the spec was
caught before it hardened into an implementation.

Verdict: DO NOT SHIP THE CURRENT MODEL AS THE CONTRACT. The byte-equality predicate is not the
console guarantee, and the exemplar we called "legal" is itself an illegal completion ordering.

## F1 (line 295) P0: the acceptance predicate is byte equality, not the contract
```
def CopyCorrect (t : CopyTrace) : Prop := delivered t = atBoundary t
```
Replacing equality-with-record-time bytes by equality-with-completion-time bytes does not give
the console guarantee. NEITHER equality is the contract. An execution with an illegal completion
ordering passes `CopyCorrect` (bytes unchanged) AND passes `CompletionSafe` (no intervening
write). This is exactly the correct-output vs correct-execution-ordering distinction the event
ladder established.
Smallest fix: the contract predicate is an EXECUTION-ORDERING predicate; byte equality is a
separate property that can never substitute for it.
Named must-fail test: execution C (illegal ordering, correct bytes) must be REJECTED by the
contract predicate while `regression_C_bytes_correct` still holds.

## F2 (lines 379-386) P0: the regression counterexample contains premature completion
```
def legalWriteTrace : CopyTrace where
  pre := []; src := bSrc; dst := bDst
  midBefore := [.titleWrite bSrc 7]
  boundary  := [.signal 1, .waitSignal 1]
  midAfter  := []; post := []
```
`CopyTrace` runs `pre ++ [copyRecord] ++ midBefore ++ boundary ++ midAfter ++ [copyExec] ++ post`
(line 249), so the execution order is Submit -> Write -> Signal -> Wait -> GPU copy. The relevant
completion signal PRECEDES consumption. `pb18_regression_counterexample` therefore shows only
that the two byte predicates differ; it does NOT exhibit a console-legal execution.
ROOT CAUSE (structural): the fixed-segment trace BAKES IN consumption-last, so every trace has
premature completion by construction and any ordering theorem over it would be vacuous.
Smallest fix: an explicit event ladder with submission, consumption and completion as
INDEPENDENTLY ORDERED positions, no ordering in the type; then prove
`t_submit <= t_consume <= t_done` from named visibility / ownership / lifetime hypotheses.
Named must-fail test: a well-typed ladder flight that VIOLATES the ordering (vacuity guard), plus
mutants `t_consume < t_submit` and `t_done < t_consume`.
CONSEQUENCE FOR WHAT WE ALREADY POSTED: public Mangrove `zero-copy` 6c73228f7 ships this
exemplar as "legal". It must be corrected once the revision machine-checks (CONDUCTOR: correct
anything already posted). Not pushed yet.

## F3 (line 150) P1: waitSignal is a no-op
```
| .waitSignal _ => s
```
It advances even when the signal has not occurred, so the model cannot express a title blocking
on an untold completion.
Smallest fix: a guard (Enabled predicate / Option-valued step / stuck-trace judgement).
Named must-fail test: a trace that waits before the signal is NOT a valid execution.

## F4 (line 288) P1: Visibility is definitional
```
theorem pb18_visibility (t : CopyTrace) : delivered t = consumedSrc t := by
  simp only [delivered, consumedSrc, step, upd_same]
```
It follows from `copyExec` reading live `src` by definition. It does not model stale host/card
backing, so it carries no content.
Smallest fix: State carries a card-visible memory distinct from host mem plus an explicit
coherence mechanism; `copyExec` reads the card-visible side. Visibility then needs a real
coherence hypothesis. The measured coherent case becomes a discharged instance.
Named must-fail test: a stale-backing flight where a pre-submit write is NOT visible at
consumption.

## F5 (line 303) P1: CompletionSafe forbids writes but does not enforce ordering
```
def CompletionSafe (t : CopyTrace) : Prop := forall e in t.midAfter, not IsWriteTo t.src e
```
Smallest fix: require the relevant completion to be CAUSED BY actual consumption of that source
(consumption precedes the done signal), so premature completion is rejected with zero
intervening writes.
Named must-fail test: execution C again (F1/F2), rejected by CompletionSafe alone.

## F6 (line 468) P1: snapshot creation is not established
`snapshotTrace` uses `src := bSnap`, and `init.mem := fun _ => 0` (line 116). The snapshot starts
on a separate zero-initialized backing; nothing establishes that a correct snapshot was CREATED
from the source. `pb18_snapshot_restores` is therefore about an untouched zero page, not about a
snapshot mechanism.
Smallest fix: a snapshot-creation event copying source bytes at submit, a theorem that the
snapshot equals the source at creation, and snapshotTrace rebuilt on it.
Named must-fail test: an uncreated (zero-initialized) snapshot backing must NOT satisfy the
snapshot-correctness theorem.

## F7 (line 835) P1: coverage cannot imply prevention without a mechanism
```
theorem conjecture_pb18c_coverage_to_prevention (t : CopyTrace)
    (Coverage : Prop) (hcov : Coverage) :
    forall e in mid t, not IsWriteTo t.src e := by sorry
```
`Coverage` is an uninterpreted Prop with no connection to the trace, so the implication is not
well-posed, and the sorry hides that.
Smallest fix: Coverage becomes a CONCRETE predicate over the ladder (every write path to the
source has a book line), and the ADDITIONAL MECHANISM turning a booked write into a prevented
write (guard / fault / admission refusal) is named as an explicit dischargeable hypothesis.
Class I_Lim for the mechanism (an implementation could satisfy it at a cost), U_Lim for the
empirical coverage gap. Never an axiom of impossibility.
Named must-fail test: a flight with a book line but no prevention mechanism must NOT yield
prevention.

## F8 (line 844) P1: the relevant-done conjecture is vacuous
```
theorem conjecture_relevant_done (source : Backing) (signal : Nat)
    (Keys : Backing -> Nat -> Prop) (hkeys : Keys source signal) :
    exists (authorizes : Prop), authorizes := by sorry
```
Provable by `authorizes := True`. The sorry hides a triviality, so the "open problem" is not
actually stated.
Smallest fix: a concrete non-vacuous RelevantDone (the signal must be caused by consumption of
THIS source and the title must actually key reuse on it).
Named must-fail test / regression: `vacuity_canary : exists p : Prop, p := <True, trivial>`
records why the old form was rejected. Any remaining open part is a labelled conjecture that is
NOT trivially provable.

## What this changes in the swarm
- The earlier ordering-revision delegate (29043cde) was CANCELLED and replaced by one core
  revision (618904c8) carrying all eight findings plus the ordering spec, so two agents do not
  rewrite the same file. It owns `W\lean\ZeroCopy.lean` and `Audit.lean`.
- W1 (Ordering.lean), W2 (Regression.lean), W3 (Limits.lean) continue in their own copies. Their
  briefs already forbid byte equality as the acceptance criterion; the integrator reconciles
  them onto the new ordering predicate (`ContractAccepts`) and the corrected event ladder.
- After the writers hand back: merge ONE lake project, two independent refuters (smaller tier,
  lenses: contract/data-loss vs can-the-test-fail), answer every P0/P1 in the text with a named
  failing test, machine-check, independent review, then ship the correction to public.

## Label summary
F1, F2, F5 are spec errors (our model, I_Lim in the sense that a different model states it
correctly). F3, F4, F6 are missing mechanism in the model (I_Lim). F7, F8 are mis-stated open
problems (U_Lim, and the sorry was masking vacuity, not depth). NONE of the eight is a hardware
limit; PB-13 remains the only H_Lim axiom. No impossibility is declared anywhere.
