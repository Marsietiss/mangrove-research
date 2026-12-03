# LEAN-REGRESSION-1: the A/B/C regression suite (Lean writer 2)

Sub-agent handback, 2026-12-02. Formalization only: no game, no cargo, no run, no
push, no subagents. Neutral names ("title" = guest program, "card" = GPU, "host" =
translation layer). Rule ids (PB) are our own contract ids. No platform text, game
title, company name or local user path is reproduced in the code or this note.

## 1. Deliverable and check status (CHECKED, not claimed)

- File: `lean-w2\lean\ZeroCopy\Regression.lean` (namespace `ZeroCopy.Regression`,
  imports the read-only core `ZeroCopy`). The core `ZeroCopy.lean` and `Audit.lean`
  in this copy were NOT edited; no other copy or worktree was touched.
- Toolchain: `leanprover/lean4:v4.36.0` via elan (`%USERPROFILE%\.elan\bin`, added to
  PATH for the check only).
- Exact commands, both exit 0:
  - `cd lean-w2 && lake build` -> "Build completed successfully", exit 0.
  - `lake env lean lean/ZeroCopy/Regression.lean` -> exit 0, no errors, no warnings
    from this file.
- The only `sorry` warnings in the build are the core's two intentional U_Lim
  conjectures (`ZeroCopy.lean:835`, `:844`). This file adds NO sorry and depends on
  neither conjecture nor the H_Lim axiom `pb13_h_lim`.
- Axiom audit (`#print axioms`, end of file): every proved theorem here depends on
  `propext` only, or on no axioms at all. None depends on `sorryAx`, `Classical.choice`,
  `Quot.sound` or `pb13_h_lim`. (The byte/property theorems use `propext` via `simp`;
  the ordering/well-formedness/verdict theorems are axiom-free `decide`/term proofs.)

## 2. The core defect this suite does NOT inherit (CODE)

The core `CopyTrace` skeleton is
`pre ++ [copyRecord] ++ midBefore ++ boundary ++ midAfter ++ [copyExec] ++ post`,
so consumption (`copyExec`) is baked LAST, after the done signal in `boundary`.
The core's `legalWriteTrace` runs Submit -> Write -> Signal -> Wait -> GPU copy:
the completion signal PRECEDES consumption. By the console event ladder (KIT,
PB-18: "source read after the relevant done = CONFIRMED violation") that ordering
is NOT console-legal, even though its bytes match. The core's `CopyCorrect` /
`CompletionSafe` are defined on that consumption-last segment order, so they cannot
define legality here.

This suite defines its own acceptance on a flat event LADDER (`Exec` = a list of
events run from `init`, with designated submit / consume / done positions found by
`List.findIdx`). Legality is the ordering guard, NOT the segment order and NOT byte
equality:

```
Accepted e := WellFormed e ∧ (submit < consume) ∧ (consume < done)
```

`consume` is `copyExec` (the card's live source read); `done` is the relevant
`signal`. This is the PB-18 ladder rung "source read completes before done = legal"
(KIT). The legacy `legalWriteTrace` shape is exhibited as `execLegacy` and proved
REJECTED (`regression_legacy_rejected`), a must-fail control naming the defect.

## 3. The concrete executions (finite, mechanically decidable)

Positions are 0-based indices in the flat event list; `bSrc`/`bDst` are the core
backings. Every byte value is computed by `run ... init` and proved by `decide`.

| exec | event ladder from init | submit/consume/done | verdict | bytes (recorded/consumed/delivered) |
|---|---|---|---|---|
| A | write3 ; submit ; write3 ; consume ; signal ; wait | 1 / 3 / 4 | ACCEPTED | 3 / 3 / 3 |
| B | submit ; write7 ; consume ; signal ; wait | 0 / 2 / 3 | ACCEPTED | 0 / 7 / 7 |
| C | write5 ; submit ; signal ; wait ; consume | 1 / 4 / 2 | REJECTED | 5 / 5 / 5 |
| legacy | submit ; write7 ; signal ; wait ; consume | 0 / 4 / 2 | REJECTED | 0 / 7 / 7 |
| A_mut | write3 ; submit ; write3 ; signal ; wait ; consume | 1 / 5 / 3 | REJECTED | 3 / 3 / 3 |
| B_mut | submit ; write7 ; signal ; wait ; consume | 0 / 4 / 2 | REJECTED | 0 / 7 / 7 |
| C_mut | write5 ; submit ; consume ; signal ; wait | 1 / 2 / 3 | ACCEPTED | 5 / 5 / 5 |

- A: LEGAL and REACHABLE. Unordered post-submission write that does NOT change the
  consumed bytes (same value 3). Consume before done. Tests Visibility + Race-free
  outcome.
- B: LEGAL and REACHABLE. Unordered post-submission write that DOES change the bytes
  vs the record (0 -> 7), before consumption, so the card reads the new value live.
  `SnapshotCorrect` FAILS (7 != 0); the revised outcome holds (delivered = consumed
  = 7). Consume before done. The case the old over-strict definition wrongly
  rejected. Tests Race-free outcome.
- C: WELL-FORMED counterexample (constructible from init, `execC_wellFormed`). Done
  precedes consume. Delivered bytes are CORRECT under BOTH the revised outcome
  (`regression_C_bytes_correct`) and the old reference
  (`regression_C_snapshot_correct`): recorded = consumed = delivered = 5. REJECTED
  by ordering only (`regression_C_rejected`, proved from `¬ ConsumeBeforeDone`,
  never from a byte value). Tests Completion safety (PB-18).

Reachability of A and B is EXPLICIT: `execA_sequence` / `execB_sequence` exhibit the
event list (`rfl`), `execA_wellFormed` / `execB_wellFormed` prove the three key
events are present, `execA_legalOrdering` / `execB_legalOrdering` prove
submit < consume < done, and the byte theorems compute `run execA.events init`. A
model where the bad execution is impossible by definition proves nothing; here C is
well-formed and reachable as an event sequence, and only the ordering guard rejects
it.

## 4. Positive controls (the tests CAN fail) and separation

Mutants are the smallest change to the base execution: relocating the consume event
across the done signal. Each verdict is proved.

- `execA_mut` (A with consume after done): REJECTED (`regression_A_mut_rejected`),
  yet bytes still correct (`execA_mut_bytes_correct`). Rejection is ordering.
- `execB_mut` (B with consume after done): REJECTED (`regression_B_mut_rejected`);
  this is the legacy done-before-consume shape with the value-changing write.
- `execC_mut` (C with consume before done): ACCEPTED (`regression_C_mut_accepted`),
  delivered bytes IDENTICAL to C (`regression_C_mut_bytes_same`, both 5). The
  smallest change that makes C legal; proves the rejection is about the ordering,
  not about C being arbitrary or its bytes.

Separation (two directions, concrete witnesses):
- `separation_bytes_not_acceptance` : ∃ e, RaceFreeOutcome e ∧ ¬ Accepted e (C).
- `separation_snapshot_not_acceptance` : ∃ e, SnapshotCorrect e ∧ ¬ Accepted e (C).
- `separation_acceptance_not_snapshot` : ∃ e, Accepted e ∧ ¬ SnapshotCorrect e (B).
- `byte_equality_insufficient` / `acceptance_not_snapshot` : universal negations.
- `same_bytes_different_acceptance` : ∃ e1 e2, delivered e1 = delivered e2 ∧
  Accepted e1 ∧ ¬ Accepted e2 (C_mut accepted, C rejected, both deliver 5). Byte
  equality cannot determine acceptance.
- `acceptance_nonvacuous` / `acceptance_both_directions` : a reachable legal witness
  and a well-formed violating witness both exist (neither always-true nor
  always-false).

## 5. Four property families (distinct and named)

1. Visibility (`Visibility e := delivered e = consumedSrc e`): delivery is the
   card's LIVE read at consumption.
2. Race-free outcome (`RaceFreeOutcome e := delivered e = consumedSrc e`): delivery
   equals the consumption-epoch source bytes; unordered post-submission writes
   before consume are legal and reflected.
3. Completion safety (`CompletionSafety e := ConsumeBeforeDone e`): consumption
   precedes the relevant done signal. The deciding guard.
4. Internal correctness (`InternalCorrectness e := recorded e = consumedSrc e`): the
   source is unchanged from submit to consume (a private snapshot intact;
   conservative).

In the corrected ladder, consumption IS the boundary, so (1) and (2) coincide as
the equation delivered = consumedSrc; the core separated them only because its
defective order put done before consume. The old `SnapshotCorrect e := delivered e =
recorded e` is kept as a separate deterministic reference, never the criterion.

Which family each execution tests: A = Visibility + Race-free outcome; B = Race-free
outcome (boundary epoch, the regression the old definition got wrong); C =
Completion safety (PB-18, done before consume with correct bytes).

## 6. Verification level table (HARD classification)

| Level | Meaning | Status here |
|---|---|---|
| L1 | Lean kernel acceptance | ESTABLISHED: `lake build` + `lake env lean Regression.lean` exit 0 |
| L2 | Axiom audit | ESTABLISHED: `#print axioms` = propext / none only; no sorryAx, no pb13_h_lim |
| L3 | Vacuity + mutation tests | ESTABLISHED (PRIMARY): mutants A_mut/B_mut rejected, C_mut accepted, non-vacuity, same-bytes-opposite-verdict |
| L4 | Console contract correspondence | ARGUED, conditional: the guard consume < done is the PB-18 ladder "source read completes before done = legal" rung (KIT). Correspondence holds ASSUMING the designated `signal` is the relevant done; establishing relevance is the core's U_Lim conjecture `conjecture_relevant_done` (not proved here) |
| L5 | Implementation refinement (Rust preserves the guarantees) | NOT established by this suite |
| L6 | Hardware canaries | NOT established by this suite |

This is NOT a verified implementation. The suite is primarily L3, reaching L4 only
for the acceptance predicate's correspondence to the console ordering guarantee,
and that correspondence is conditional on relevant-done establishment (U_Lim).

## 7. Limitations, labelled (nothing declared impossible)

- U_Lim: "relevant done" establishment (which signal authorizes reuse of a given
  source). The suite takes the done signal as designated by `Exec.done`; the core's
  `conjecture_relevant_done` marks the open establishment. L4 is conditional on it.
- I_Lim / out of scope: ownership and lifetime guards (PB-7 fence/landing edges) and
  the full visibility/ownership/lifetime ordering refinement are not modeled here;
  this suite isolates the consumption-ordering regression. A different
  implementation could add them at cost; none is impossible.
- The core's two U_Lim conjectures and its single H_Lim axiom (`pb13_h_lim`) are
  untouched and unused by every theorem here.

## 8. What I tried and could not break

- Moving consume across done flips the verdict while bytes stay fixed: A accepted /
  A_mut rejected (both deliver 3); C rejected / C_mut accepted (both deliver 5). The
  acceptance predicate tracks ordering, not bytes. Could not make a correct-byte
  done-before-consume execution accepted.
- C passes BOTH byte references (revised outcome and old SnapshotCorrect) yet is
  rejected; could not derive its rejection from any byte mismatch (the proof uses
  only `¬ ConsumeBeforeDone`).
- B is accepted on a legal ladder while failing SnapshotCorrect; could not make
  acceptance imply SnapshotCorrect.
- Non-vacuity: found both a reachable legal witness (A) and a well-formed violating
  witness (C); the predicate is neither always true nor always false.
- The legacy core `legalWriteTrace` order is rejected here; could not reconcile it
  with the console ladder (it is done-before-consume).

## 9. Sources used

- graphify-notes (`query_graph`, BFS): located `LEAN-FORMALIZATION-1.md`, the
  revised PB-18 section, and `docs/contracts/zero-copy.md`. Used before reading by
  hand.
- Read directly (named sources): `lean-w2\ZeroCopy.lean` (core semantics: Event,
  step, run, init, upd, Backing, bSrc/bDst; and the defective CopyTrace order),
  `lean-w2\Audit.lean`, `docs\contracts\zero-copy.md` (PB-18 revised + event ladder),
  `LEAN-FORMALIZATION-1.md`, `build-zc-public\docs\zero-copy-open-problems.md` (OP-1).
- graphify-code: NOT applicable (it indexes the Rust crates, not the Lean model);
  the Lean core was read directly. Exa: not needed (the contract text and the core
  suffice for this formalization). Kit: not re-opened; no platform text reproduced.
- WORKBOARD tail + MAX-MORNING handoff read for the 21:3x user refinement
  (independently ordered submit/consume/done; byte equality separate; accept A,B
  reject C with correct bytes) and the 21:4x Lean-swarm brief.
