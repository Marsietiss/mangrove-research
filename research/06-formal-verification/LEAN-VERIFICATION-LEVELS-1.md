# LEAN-VERIFICATION-LEVELS-1: what the formalization does and does not establish (user, 2026-12-02 22:0x)

## The six levels (user's table, adopted verbatim as our reporting standard)

| level | what it establishes |
|---|---|
| L1 Lean kernel acceptance | the proof is mathematically valid |
| L2 Axiom audit | the proof does not depend on unauthorized assumptions |
| L3 Vacuity and mutation tests | the specification meaningfully distinguishes correct and incorrect behaviour |
| L4 Console contract correspondence | the model represents the intended guarantees |
| L5 Implementation refinement | the actual Rust code preserves those guarantees |
| L6 Hardware canaries | the assumptions hold on the tested hardware |

We are working through the FIRST FOUR. Passing L1-L4 is a meaningful achievement, but it is
NOT a verified implementation. L5 and L6 stay open and must never be implied by a green
`lake build`. Every theorem in the census carries the highest level it actually establishes.

This is the formalization's own version of the H_Lim / I_Lim / U_Lim rule: a green check at
one level is not evidence about a different level. L1 acceptance of a proof of the WRONG
property is not a failure of Lean; it is the reason specification review is indispensable.
The eight modelling defects (LEAN-REFUTE-USER-1.md) were all L3/L4 failures that L1 and L2
passed cleanly.

## The both-witnesses rule (user, applies to EVERY safety theorem)

Every safety/correctness theorem needs BOTH:
1. a legal, REACHABLE execution that SATISFIES it, and
2. a well-formed counterexample that VIOLATES it.

Reachable means constructible from `init` by a valid event sequence with the guards satisfied,
not an arbitrary term of the type.

Why: otherwise an agent can accidentally prove correctness by constructing a model in which
incorrect executions are impossible BY DEFINITION, rather than proving that the proposed
mechanism prevents them. A type that rules out the bad execution makes the theorem vacuous.
That is exactly what the old `CopyTrace` did: it appended `copyExec` last, so premature
completion was universal and no ordering theorem over it could have content.

Census consequence (W3): a new L3 column records, per theorem, whether both witnesses exist.
A theorem with one direction, or whose type excludes the bad execution, is FLAGGED VACUOUS and
is not counted as a safety result. The census itself must have a canary: a deliberately vacuous
theorem that the L3 column flags, so the column can fail.

## PB-13 classification confirmed
Keeping `pb13_h_lim` as the only H_Lim axiom is appropriate under the current evidence. None of
the eight modelling defects establishes a hardware limitation. F1/F2/F5 are spec errors,
F3/F4/F6 are missing mechanism in the model, F7/F8 are mis-stated open problems whose `sorry`
masked vacuity rather than depth.

## Public correction notice (to ship WITH the next checked release, not silently)

The user asked for an explicit correction rather than a silent replacement. Draft text, neutral,
ready to paste into `docs/lean-formalization.md` and the release notes:

> CORRECTION (2026-12-02). The exemplar `legalWriteTrace`, shipped in commit 6c73228f7 and
> described there as a console-legal execution that violates the over-strict
> `delivered = recorded` reading, is NOT console-legal. Its event order is submit, write,
> completion signal, wait, then GPU consumption: the relevant completion signal PRECEDES source
> consumption. The trace type itself appended consumption last
> (`pre ++ [copyRecord] ++ midBefore ++ boundary ++ midAfter ++ [copyExec] ++ post`), so every
> trace in that model had premature completion by construction, and an ordering theorem over it
> would have been vacuous.
>
> `pb18_regression_counterexample` remains valid for what it actually proves: the two
> byte-equality predicates differ. It does not witness a legal execution, and byte equality at
> either epoch is not the console guarantee. An execution with illegal completion ordering can
> satisfy both `CopyCorrect` (bytes unchanged) and `CompletionSafe` (no intervening write).
>
> The revised model replaces the fixed-segment trace with an event ladder whose submission,
> consumption and completion positions are independently ordered, proves
> `t_submit <= t_consume <= t_done` from named visibility, ownership and lifetime hypotheses,
> and makes the contract predicate an ORDERING predicate. Byte equality is retained separately
> (`SnapshotCorrect`, `BoundaryBytesCorrect`) and can never substitute for ordering. The
> regression suite accepts two reachable legal executions and rejects an illegal-ordering
> execution whose delivered bytes are correct.
>
> Verification status: L1-L4 only (kernel acceptance, axiom audit, vacuity and mutation tests,
> contract correspondence). L5 implementation refinement and L6 hardware canaries are NOT
> established. This is not a verified implementation.

Do not push this before the revised model machine-checks and passes independent review. The
correction ships together with the checked model, so the public record never carries the
correction without the fix.

## Where this is recorded
- Architecture flowchart: a VERIFICATION LEVELS section (L1-L6, we are at L1-L4) plus the
  both-witnesses rule, beside the existing MEASUREMENT LIMITS section.
- W3 census: the level column and the L3 both-witnesses column with a vacuity canary.
- Core revision, W1, W2: steered mid-task with the both-witnesses rule and the level labelling.
- Public open problems: OP-1 stays U_Lim; add the level ladder so no reader infers L5/L6.
