# LEAN-ORDERING-1: independently ordered submit / consume / done (OP-1 refinement)

Lean writer 1 of 3 handback, 2026-12-02. Formalization only: no game, no cargo,
no run, no push, no subagents. Neutral names ("title" = guest program, "card" =
GPU, "host" = translation layer). Rule ids (PB, CP, GX) are our own contract ids.

## Deliverable

One new file: `lean-w1\lean\ZeroCopy\Ordering.lean` (module `ZeroCopy.Ordering`,
namespace `Ordering`). It imports the core `ZeroCopy` and reuses its `Byte`
abbrev. Core Lean only (no Mathlib, no Batteries). The core `ZeroCopy.lean` and
`Audit.lean` in this copy were treated as READ-ONLY and not edited.

Layout note for the integrator: this copy's `lakefile.toml` sits at the project
root with the default `srcDir` ("."), so for `lake` to build the file as the
submodule `ZeroCopy.Ordering` it belongs at `<project root>\ZeroCopy\Ordering.lean`
(in `W\lean` that is `W\lean\ZeroCopy\Ordering.lean`). The file is location
independent: it only does `import ZeroCopy`. It was delivered at the brief's path
and checked with the brief's exact commands below.

## Check commands and exit status (CHECKED, not claimed)

Toolchain `leanprover/lean4:v4.36.0` via elan (`%USERPROFILE%\.elan\bin`).

```
cd lean-w1
lake build                              # exit 0
lake env lean lean/ZeroCopy/Ordering.lean   # exit 0
```

- `lake build`: "Build completed successfully", exit 0. The only warnings are the
  core's two intentional `sorry` conjectures (`ZeroCopy.lean:835`, `:844`), NOT
  this file.
- `lake env lean lean/ZeroCopy/Ordering.lean`: exit 0, NO errors, NO `sorry`
  warnings in this file (it contains no `sorry`).

## Verification level of each result (the spec's L1-L6 ladder)

| Level | Meaning | Established here? |
|---|---|---|
| L1 | Lean kernel acceptance (the file elaborates and checks) | YES, exit 0 |
| L2 | Axiom audit (proved theorems use only standard axioms, no sorryAx, no pb13_h_lim) | YES, all 35 report "does not depend on any axioms" |
| L3 | Vacuity and mutation tests (must-fail mutants, vacuity guard, paired reachable witnesses) | YES, proved below |
| L4 | Console-contract correspondence (the hypotheses match the PB-18 event ladder) | YES, by construction of the named hypotheses (comment-mapped) |
| L5 | Implementation refinement (the Rust code preserves the guarantees) | NO, not established |
| L6 | Hardware canaries | NO, not established |

This module establishes at most L1-L4. It is NOT a verified implementation. No
claim is made that the live build satisfies the hypotheses; that is the core's
open U_Lim conjectures (`conjecture_pb18c_coverage_to_prevention`,
`conjecture_relevant_done`).

## The model

`OrderedFlight` carries three INDEPENDENT event times `t_submit`, `t_consume`,
`t_done : Nat` plus the live source and destination byte histories
`src dst : Nat -> Byte`. NO ordering constraint is baked into the type: any triple
of naturals is well typed, including bad ones (used as must-fail controls).

Byte functions: `recorded f = src t_submit`, `consumed f = src t_consume`,
`delivered f = dst t_consume`. `BytesEqual f := delivered f = recorded f` (a
SEPARATE property). `Ordered f := t_submit <= t_consume /\ t_consume <= t_done`.

Named hypotheses, each labelled, minimal, with which one does the work:

- VISIBILITY (`Visibility f := delivered f = consumed f`): the card reads LIVE
  memory at execution (core `pb18_visibility`, CP-A25 duty). A byte identity only;
  it does NO ordering work. Proved irrelevant to the order
  (`ordering_of_ownership_lifetime` uses only the other two).
- OWNERSHIP (`Ownership f := t_submit <= t_consume`): queue causality, the
  consuming read is the execution of THIS submission (source handed to the flight
  at the submit call). DOES THE WORK for the first inequality.
- LIFETIME (`Lifetime f := t_consume <= t_done`): completion safety / protection
  lifetime, the relevant done signal (GX-A12 fence value, GX-A21 frame origin) is
  told only after the consuming read finishes (PB-18 ladder rung "source read
  completes before done"). DOES THE WORK for the second inequality.

These are causal/contract premises about the execution, NOT consequences of the
delivered bytes. The ordering is proved FROM them, never from byte equality.

## Theorem list (status: all PROVED, no axiom, no sorry)

Ordering from the hypotheses:
- `submit_le_consume` (Ownership -> first inequality)
- `consume_le_done` (Lifetime -> second inequality)
- `ordering`, `ordering_of_ownership_lifetime` (Ownership + Lifetime -> Ordered;
  Visibility unused)
- `submit_le_done` (transitivity corollary, `Nat.le_trans`)
- `ordered_iff` (Ordered <-> Ownership /\ Lifetime, definitional)

Independence of byte equality and ordering (BOTH directions):
- `ordering_not_from_bytes` : exists f, BytesEqual f /\ Visibility f /\ ¬ Ordered f
  (witness `byteEqBadOrder`: consume@3 before submit@5, constant bytes equal)
- `byteEqBadOrder_bytes`, `byteEqBadOrder_visible`, `byteEqBadOrder_not_ordered`
- `byteEqBadOrder2_bytes`, `byteEqBadOrder2_not_ordered` (done@3 before consume@5,
  bytes equal)
- `ordering_not_from_bytes_converse` : exists f, Ordered f /\ Visibility f /\
  ¬ BytesEqual f (witness `orderedDiffBytes`: a legal unordered post-submission
  write changes the live source; ordered but bytes differ)
- `orderedDiffBytes_ordered`, `orderedDiffBytes_visible`, `orderedDiffBytes_not_bytes`

Must-fail controls (a test that cannot fail proves nothing):
- `mutant_consume_lt_submit` (5,3,9): `mutant_consume_lt_submit_fails_first`
  (¬ submit<=consume), `mutant_consume_lt_submit_fails` (¬ Ordered)
- `mutant_done_lt_consume` (1,5,3): `mutant_done_lt_consume_fails_second`
  (¬ consume<=done), `mutant_done_lt_consume_fails` (¬ Ordered)

Vacuity guard and positive control:
- `ordering_not_vacuous` : exists f, ¬ Ordered f (the type does NOT rule out bad
  executions, so the hypotheses do real work)
- `goodFlight` (1,2,3): `goodFlight_ordered`, `goodFlight_visibility`,
  `goodFlight_ownership`, `goodFlight_lifetime`, `goodFlight_hyps`,
  `goodFlight_bytes` (jointly satisfiable hypotheses, not contradictory)

Reachability (a guarded mechanism, independent of the core CopyTrace):
- `Phase`, `MState`, `mInit`, `mStep` (guarded, single-fire, causal preconditions,
  monotone clock), `mRun` (Option, none on a violated guard), `mStepU`/`mRunU`
  (unguarded), `Reachable`, `ReachableUnguarded`
- `goodFlight_reachable` : POSITIVE REACHABLE WITNESS, the canonical guarded run
  submit->consume->done reaches goodFlight (times 1,2,3)
- `goodFlight_reachable_ordered`, `goodFlight_reachable_hyps` (the abstract
  ordering theorem applies to a REACHABLE flight)
- `guard_refuses_consume_before_submit`, `guard_refuses_done_before_consume`
  (the mechanism REFUSES the bad sequences: mRun = none)
- `badUFlight` (2,1,3), `badUFlight_reachable_unguarded` (the bad ordering IS
  reachable when guards are absent), `badUFlight_not_ordered`
- `ordering_witnesses` : PAIRED witnesses for the ordering theorem, a reachable
  flight satisfies it AND an unguarded-reachable well-formed flight violates it

## Axiom audit summary

`#print axioms` on all 35 theorems: every one reports "does not depend on any
axioms". In particular NO proved theorem depends on `sorryAx` or on the hardware
axiom `pb13_h_lim`, and none even needs `propext` / `Classical.choice` /
`Quot.sound` (the proofs are `decide`, `rfl`, `Iff.rfl`, `Nat.le_trans`, and
constructor packaging). This file introduces no axiom and no `sorry`.

## What I tried and could not break

- Tried to make the ordering follow from byte equality: it does not.
  `byteEqBadOrder` (and `byteEqBadOrder2`) have delivered = recorded and satisfy
  Visibility, yet violate Ordered; machine-checked. The converse also fails
  (`orderedDiffBytes` is ordered with differing bytes). So neither property
  substitutes for the other.
- Tried to make the ordering theorem vacuous (true by type alone): it is not.
  `mutant_consume_lt_submit`, `mutant_done_lt_consume` and `badUFlight` are
  well-typed flights violating Ordered, and `badUFlight` is reachable through the
  unguarded machine. The guarded machine refuses the bad sequences
  (`guard_refuses_*`), so the guards are the mechanism that prevents the bad
  ordering, not the type.
- Tried the mutants against each inequality separately: each fails the intended
  inequality (`..._fails_first`, `..._fails_second`), proved by `decide` on the
  concrete numbers.
- First compile attempt failed: `decide` could not synthesize `Decidable` for the
  `def`-defined propositions (they hid the underlying Eq/And/LE from instance
  synthesis). Fixed by making the simple projection definitions `abbrev`
  (reducible). Re-check exit 0. Also rewrote the machine guards as Prop
  conditions (`= true` / `= false`) to stay core-safe (no Bool notation needed).

## Self-containment (spec point 3)

`OrderedFlight` and the lifecycle machine are independent. The file does NOT use
the core `CopyTrace` or its segment order (pre ++ [copyRecord] ++ midBefore ++
boundary ++ midAfter ++ [copyExec] ++ post), which bakes in consumption-last and
would make an ordering theorem over it vacuous. The only dependency on the core is
the `Byte` abbrev. The ordering here is a theorem from named hypotheses plus a
guarded reachability mechanism, never a consequence of the type.

## Limitations, labelled (HARD rule)

Nothing is declared impossible. No H_Lim is used or claimed in this file. The
ordering is an I_Lim / U_Lim property of an implementation that must ESTABLISH the
named hypotheses (ownership causality, completion-safety lifetime). Whether the
live build establishes them is OPEN (the core's U_Lim conjectures: ring-book
coverage, relevant-done establishment). L5 (Rust refinement) and L6 (hardware
canaries) are not established here; this is not a verified implementation.

## Sources used

- graphify-notes (`query_graph`): surfaced LEAN-FORMALIZATION-1 and DONE-LADDER-1
  (the PB-18 event ladder) for the topic.
- `lean-w1\ZeroCopy.lean` (the core model, read in full) and `lean-w1\Audit.lean`
  (the axiom-audit style).
- `W\LEAN-FORMALIZATION-1.md` (the revised PB-18 semantics, four properties).
- `W\docs\contracts\zero-copy.md` (PB-18 revised, the event ladder rungs, PB-22;
  no PB-23).
- `W\build-zc-public\docs\zero-copy-open-problems.md` (OP-1, the classification
  principle).
- The mid-turn spec strengthening (paired reachable witnesses, verification
  levels, self-containment) is incorporated above.
- graphify-code / Exa were not needed: this formalizes the contract text and an
  independent event machine, not a code body or a web fact.