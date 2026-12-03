# LEAN-MODULE-REPAIR-1 (2026-12-02)

Implementation sub-agent handback. Repaired the two submodules in `lean-fix/` that
were written against an older core and failed against the revised core
(`ZeroCopy.lean` REVISION 2, defects F1..F8). The core, `Audit.lean` and
`ZeroCopy/Ordering.lean` were NOT touched. `lakefile.toml` globs widened.

Labels: CODE = machine-checked in this repair (read core semantics + checked proofs).
No kit text, no platform names, no local absolute paths. No em dashes.

## 1. Checks (exact commands, all exit 0)

```
export PATH="$HOME/.elan/bin:$PATH"
cd lean-fix
lake env lean ZeroCopy/Regression.lean   # exit 0
lake env lean ZeroCopy/Limits.lean       # exit 0
lake build                               # exit 0 (10 jobs, all four modules)
lake env lean Audit.lean                 # exit 0
```

Baseline before repair: Regression exit 1 (six `decide` failures), Limits exit 1
(unsolved goals at line 328 + FIREWALL sorryAx at line 356), lake build exit 0,
Audit exit 0. After repair all four exit 0.

## 2. FAILURE 1: Regression, six `decide` failures

Cause (CODE): the revised core F4 separates `State.cardMem` (what the card actually
reads) from host `mem`. `copyExec src dst` now delivers `cardMem src`, and a host
`titleWrite` updates `mem` only; it reaches the card side only after an explicit
`sync` coherence event. Every Regression trace wrote host `mem` without a `sync`,
so `cardMem src` stayed at the init value 0 and `delivered` evaluated to 0, not the
intended byte. `consumedSrc` and `recorded` read host `mem`, so they were unaffected
and their `decide`s already passed.

Repair: add `sync bSrc` after each host write, before consumption. This is exactly
the coherence step the core's own exemplars use (`legalWriteTrace`, `canaryTrace`,
`ladderB`, `ladderSnap` all publish writes with `sync`). It discharges the F4
coherence hypothesis (`CoherentSrc` / `VisibilityHyp`) for each trace, so the
card-visible source equals the host source at the read. NO expected value was
flipped; the traces were repaired, not the assertions.

Six byte values, old -> new -> why (all UNCHANGED, proof repaired):

| execution | expected old | expected new | delivered WITHOUT sync (the failure) | repair |
|---|---|---|---|---|
| execA | 3 | 3 | 0 (stale cardMem) | `sync bSrc` after both `titleWrite bSrc 3` |
| execB | 7 | 7 | 0 | `sync bSrc` after `titleWrite bSrc 7` |
| execC | 5 | 5 | 0 | `sync bSrc` after `titleWrite bSrc 5` |
| execLegacy | 7 | 7 | 0 | `sync bSrc` after `titleWrite bSrc 7` |
| execA_mut | 3 | 3 | 0 | `sync bSrc` after both `titleWrite bSrc 3` |
| execC_mut | 5 | 5 | 0 | `sync bSrc` after `titleWrite bSrc 5` |

`execB_mut` also gained `sync bSrc` for consistency (it is the same shape as
`execLegacy`); it has no byte assertion and remains rejected by ordering.

Semantics preserved (CODE, all checked):
- A and B are LEGAL and REACHABLE. Added guarded-reachability theorems
  `execX_valid : ValidRun execX.events init` (F3) for all seven executions, and
  `regression_A_legal_reachable` / `regression_B_legal_reachable`
  = `Accepted execX ∧ ValidRun execX.events init`. "Constructible from init with
  guards satisfied" is now machine-checked, not just asserted. `WellFormed` records
  presence only; its doc was corrected (the old "step is total so any sequence is
  reachable" is false under the F3 wait guard).
- C is an ILLEGAL completion ordering (done before consume) with CORRECT bytes,
  still REJECTED: `regression_C_rejected : ¬ Accepted execC`,
  `regression_C_bytes_correct : RaceFreeOutcome execC`,
  `regression_C_snapshot_correct : SnapshotCorrect execC`, `execC_valid` (guards ok).
- execLegacy still REJECTED: `regression_legacy_rejected`. It now matches the
  revised core `legalWriteTrace` flattened exactly.
- Mutants behave as named: A_mut rejected, C_mut accepted, B_mut rejected;
  `same_bytes_different_acceptance` (C_mut and C both deliver 5, opposite verdicts).
- All separation / non-vacuity theorems intact.
- L2: every Regression result is now STANDARD (propext only, or axiom-free). The
  baseline downstream `sorryAx` (caused by the six failed `decide`s being
  sorry-filled) is gone. No `sorryAx`, no `pb13_h_lim` in any Regression result.

## 3. FAILURE 2: Limits

(a) Line 328 unsolved goals. The revised `CompletionSafe` (F5) is now the
conjunction `(∀ e ∈ mid t, ¬ IsDoneSignal e) ∧ CompletionSafeNoWrites t`; the old
no-writes meaning was renamed `CompletionSafeNoWrites`. The old witness proof
`by simp [CompletionSafe, orderBoundTrace]` no longer unfolded `mid` or the new
first conjunct, leaving the goal open. Repaired with an explicit two-conjunct proof
(`mid orderBoundTrace = []` and `midAfter orderBoundTrace = []`, so both conjuncts
hold), mirroring the core's own proof of `pb18_order_bound_restores`. Witness
`orderBoundTrace` and counterexample `canaryTrace` (`pb18_canary_unsafe`) are
unchanged. The lemma is NOT weakened: both L3 directions (satisfying witness AND
well-formed violator) are kept.

(b) Line 356 FIREWALL sorryAx on `pb18_l3_completion_safe`. ROOT CAUSE = (a): the
unsolved goals in the witness were sorry-filled, so the theorem depended on
`sorryAx`, and the firewall correctly rejected it. It does NOT route through a core
conjecture (verified: the witness is a direct proof over `orderBoundTrace`; the
counterexample `pb18_canary_unsafe` is a core-proved STANDARD result). Resolution:
REPAIRED TO STANDARD by completing (a). `#print axioms pb18_l3_completion_safe` now
reports `[propext]`; `#assert_standard pb18_l3_completion_safe` passes. No honest
reclassification was needed because the result is provable, not an open obligation.
The firewall catching this is the audit working correctly.

## 4. Firewall and canary controls (confirmed still firing)

- The enforced firewall `#assert_standard` over every proved PB theorem passes
  (Limits exit 0, lake build exit 0).
- Transient must-fail control run (file created, run, then deleted):
  `#assert_standard audit_canary_open` -> FIREWALL `[sorryAx]`;
  `#assert_standard audit_canary_hlim` -> FIREWALL `[pb13_h_lim]`;
  control exit 1 (the expected must-fail). Reproducible by uncommenting the marked
  lines in Limits.lean section 7.
- VACUOUS canary `audit_canary_vacuous` passes the firewall (standard axioms) yet is
  flagged by the proved `audit_canary_vacuous_flag : ¬ ∃ t, VacuousBad t` (no
  reachable violator exists). The census L3 column flags it; L1/L2 alone are not
  enough.
- OPEN stubs remain OPEN and labelled: core `conjecture_pb18c_coverage_to_prevention`
  and `conjecture_relevant_done` (U_Lim, sorryAx); Limits
  `conjecture_op2_settle_causal` (U_Lim, sorryAx); `audit_canary_open` (OPEN control).
- H_Lim isolation holds: `pb13_h_lim` is the single hardware axiom; only itself and
  the `audit_canary_hlim` control depend on it. No proved correctness result does.

## 5. Final lakefile globs

```
[[lean_lib]]
name = "ZeroCopy"
globs = ["ZeroCopy", "ZeroCopy.Ordering", "ZeroCopy.Regression", "ZeroCopy.Limits"]
```

`defaultTargets = ["ZeroCopy"]` unchanged; the lib target now builds all four
modules. `lake build` compiles them (10 jobs), exit 0.

## 6. Classification and verification cap

- This repair establishes L1 (kernel acceptance), L2 (axiom audit), L3 (witness +
  violator, mutants, canaries) and L4 (contract correspondence, documented). It does
  NOT establish L5 (implementation refinement) or L6 (hardware canaries). This is
  NOT a verified implementation.
- No impossibility claims. The F4 coherence requirement (a `sync` step is needed for
  the card to see a host write) is an I_Lim / U_Lim modelling fact, not H_Lim.
  `pb13_h_lim` remains the single isolated H_Lim axiom, unused by any proved result
  here.

## 7. UNKNOWN

None outstanding for the repair. L5 and L6 remain open by design and are not
resolved here.

## 8. Files touched

- `lean-fix/ZeroCopy/Regression.lean`: traces + `sync`, ValidRun reachability
  theorems, exhibited-sequence theorems, doc corrections, axiom-audit lines.
- `lean-fix/ZeroCopy/Limits.lean`: `pb18_l3_completion_safe` witness proof + doc.
- `lean-fix/lakefile.toml`: globs widened.
- NOT touched: `ZeroCopy.lean`, `Audit.lean`, `ZeroCopy/Ordering.lean`, any other
  worktree.
- Transient `lean-fix/_canary_control.lean` created for the must-fail control run,
  then deleted (workspace clean).
