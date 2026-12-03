# LEAN-LIMITS-1: limitation classification and proof-state bookkeeping (W3)

Implementation sub-agent handback, 2026-12-02. Lean writer 3 of 3, isolated copy
`lean-w3`. Formalization and audit only: no game launch, no game run, no cargo, no
push, no subagents, no merge into `W\lean`. The core `ZeroCopy.lean` and `Audit.lean`
in this copy were treated READ-ONLY (never edited).

Deliverable: ONE new Lean file `lean-w3\lean\ZeroCopy\Limits.lean` (module
`ZeroCopy.Limits`, imports the core `ZeroCopy`). Census artifacts beside it:
`limits-axioms.raw.txt` (captured machine output), `LIMITS-CENSUS.tsv` (machine-readable
inventory), `limits-firewall-control.txt` (captured must-fail evidence), and the
generator `lean-w3\census.py` (stdlib only, run `python -I`).

## CHECK IT (machine-checked, not claimed)

Toolchain: elan, `leanprover/lean4:v4.36.0` (Lean 4.36.0, Lake 5.0.0). lean/lake are
under `%USERPROFILE%\.elan\bin` (not on PATH by default).

```
cd lean-w3
lake build                              # exit 0 (core ZeroCopy; 2 intentional sorry warnings)
lake env lean lean/ZeroCopy/Limits.lean # exit 0
python -I census.py                     # exit 0 (clean census)
python -I census.py --selftest          # exit 2 (must-fail: injected violation is flagged)
```

`lake build` exit 0. `lake env lean lean/ZeroCopy/Limits.lean` exit 0, ZERO errors.
The only warnings are the two INTENTIONAL `sorry` declarations: the U_Lim conjecture
`conjecture_op2_settle_causal` and the OPEN control `audit_canary_open`. NO proved
theorem carries a `sorry` warning. (The core's own two conjecture warnings also appear
in `lake build`; they are the pre-existing OPEN routes, by design.)

## 1. The six-level verification ladder (the prominent cap)

Every census row is classified by the HIGHEST level it actually establishes:

- L1 Lean kernel acceptance: the proof is mathematically valid (no sorry).
- L2 Axiom audit: no unauthorized assumptions (STANDARD axioms only).
- L3 Vacuity / mutation: a legal reachable satisfying witness AND a well-formed
  violating counterexample both exist.
- L4 Console contract correspondence: the model represents the intended guarantee
  (the PB rule mapping; a documented judgment, not Lean-internal).
- L5 Implementation refinement: the actual translation-layer code preserves the
  guarantee. NOT established by this formalization.
- L6 Hardware canaries: the assumptions hold on the tested hardware. NOT established
  by this formalization.

**VERIFICATION CAP: this formalization establishes AT MOST L1-L4. L5 and L6 are NOT
established and are reported OPEN, never implied. Passing L1-L4 is a meaningful
achievement but is NOT a verified implementation.**

This sentence is prominent in `Limits.lean` (section 0), in `LIMITS-CENSUS.tsv` (header
line 2), and here. L1/L2/L3 are machine-checked (kernel acceptance, the `#assert_standard`
axiom firewall, and proved `L3Evidence` / vacuity terms). L4 is the documented PB-rule
correspondence. L5/L6 are external obligations (a Rust refinement proof, a hardware
canary run); this file performs neither, so no row claims them. PB-13's hardware fact
is MEASURED on the card OUTSIDE this file (an L6 measurement cited from the contract);
the Lean file assumes it (`pb13_h_lim`) and validates it against the model
(`pb13_model_dma_dirty`, by `rfl`), never using it as a premise of a correctness or
performance theorem.

## 2. Axiom census (machine-checked class; full table in LIMITS-CENSUS.tsv)

71 declarations. Dependency class is derived from the actual `#print axioms` output:
STANDARD = subset of {propext, Classical.choice, Quot.sound}; H_LIM = depends on
`pb13_h_lim`; OPEN = depends on `sorryAx`.

- STANDARD = 65. EVERY proved PB theorem is STANDARD (enforced by `#assert_standard`,
  section 2a of the file). The PB-7 group uses `Classical.choice` + `Quot.sound`
  (classical decidability for the `freeHome` guard); both are standard.
- H_LIM = 2: `pb13_h_lim` (the single authorized hardware axiom) and the control
  `audit_canary_hlim`.
- OPEN = 4: `conjecture_pb18c_coverage_to_prevention`, `conjecture_relevant_done`
  (core U_Lim routes), `conjecture_op2_settle_causal` (this file's U_Lim example), and
  the control `audit_canary_open`.

No proved PB theorem is non-STANDARD. The census flags any that would be (see section 6).

## 3. Dependency firewall (ENFORCED, not just printed)

`Limits.lean` defines a command `#assert_standard n` (Lean meta API `collectAxioms`,
from the toolchain source `Lean/Util/CollectAxioms.lean`) that FAILS THE BUILD unless
`n` depends only on the standard axioms. It rejects BOTH `sorryAx` and `pb13_h_lim`.
It is run over EVERY proved PB theorem (section 2a), including the core PB-18 results
`pb18_visibility`, `pb18_iff`, `pb18_completion_safe`, `pb18_sound`,
`pb18_regression_counterexample` and friends. All pass (CODE, machine-checked): none
depends on `sorryAx`, none depends on `pb13_h_lim`. This is a real enforcement: a
violation is a compile error, not a printed note.

## 4. H_Lim isolation

CODE (machine-checked): the exact set of declarations depending on `pb13_h_lim` is
{ `pb13_h_lim` itself } plus the deliberate control `audit_canary_hlim`. NO proved
theorem depends on it. The PB-13 MODEL theorems (`pb13_model_dma_dirty`,
`pb13_dma_not_asked`, and this file's `pb13_model_is_independent`) are proved
independently (by `rfl` / `simp`), depend only on `propext`, and are enforced STANDARD
by the firewall. So the axiom is VALIDATED by the model rather than used as an
unverified premise. PB-13 stays the ONLY H_Lim axiom; none of the modelling defects
establishes a hardware limitation.

## 5. L3 non-vacuity column (witness AND counterexample)

A safety/correctness spec is NON-VACUOUS only if it has BOTH a legal reachable
satisfying witness (`∃ x, P x`) AND a well-formed violating counterexample (`∃ x, ¬ P x`).
`Limits.lean` packages both as a proved `L3Evidence` term for the central specs:
`pb18_l3_correct` (CopyCorrect: legalWriteTrace correct, canaryTrace incorrect),
`pb18_l3_completion_safe`, `pb18_l3_window_frozen`, `pb6_l3_witness` /
`pb6_l3_counterexample`, `pb22_l3_flush_clears` (premise-necessity mutation control),
and `ilim_l3` (the I_Lim hypothesis distinguishes implementations). The census L3
column cites the named witness/counterexample for each safety theorem.

L3 taxonomy used in the census:
- NONVACUOUS: contingent safety spec, both directions proved (the real safety results).
- CONSTRUCTION: structural invariant true by design (pb2/pb19/pb4_gen, home/bytes keyed
  by backing); the bad case is impossible by construction, so it is NOT counted as a
  contingent safety result (a correspondence fact, not a safety test).
- VACUOUS: a spec CLAIMED as a safety result whose bad execution is impossible BY TYPE
  -> FLAGGED, not counted. Demonstrated by the canary below.
- NA: helper lemma / logical equivalence / open conjecture (not a safety spec).

## 6. Must-fail controls (the census is not vacuous)

Three deliberate controls in `Limits.lean`, each defective in ONE dimension, each
correctly caught (captured evidence in `limits-firewall-control.txt` and the TSV):

1. `audit_canary_open` (a `sorry` stub): census class OPEN. The enforced firewall
   `#assert_standard audit_canary_open` MUST fail; captured control run shows
   `error: FIREWALL ... [sorryAx]`, exit 1.
2. `audit_canary_hlim` (rests on `pb13_h_lim`): census class H_LIM.
   `#assert_standard audit_canary_hlim` MUST fail; captured control run shows
   `error: FIREWALL ... [ZeroCopy.pb13_h_lim]`, exit 1. This is the leak the firewall
   exists to catch (a "correctness" claim that is really the H_Lim assumption).
3. `audit_canary_vacuous` (`¬ VacuousBad t` with `VacuousBad := False`): kernel-valid
   (L1), STANDARD axioms (L2), so `#assert_standard` PASSES, yet L3 VACUOUS (no reachable
   violating counterexample). The census FLAGS it (ladder "L2 (L3 FAIL)"). The vacuity is
   PROVED, not asserted: `audit_canary_vacuous_flag : ¬ ∃ t, VacuousBad t`. This proves
   the L3 column can fail and that L1/L2 alone are not enough.

The firewall must-fail is reproducible by uncommenting the two marked
`-- #assert_standard audit_canary_...` lines in `Limits.lean` (they are commented in the
shipped file so it exits 0). The census STANDARD rule must-fail is reproducible via
`python -I census.py --selftest` (injects `pb18_visibility` depending on `sorryAx`,
flags `PROVED PB theorem pb18_visibility is OPEN, expected STANDARD`, exit 2).

What I tried and could not break:
- The enforced firewall caught my OWN broken proof during development: a malformed
  `pb18_l3_window_frozen` counterexample fell back to `sorryAx` and the firewall
  reported `FIREWALL ... [sorryAx]`, failing the build until I fixed the proof. So the
  firewall is live, not decorative.
- Every proved PB theorem (52 `#assert_standard` assertions) passes STANDARD; I could
  not find one resting on `sorryAx` or `pb13_h_lim`.
- The H_Lim dependency set is exactly {`pb13_h_lim`}; no correctness/performance theorem
  leaks it.
- The L3 evidence terms are non-vacuous (both directions proved); the only VACUOUS row is
  the deliberate canary.
- `lake build` does not race the other writers: this is an isolated copy, and the file
  lives at `lean/ZeroCopy/Limits.lean` (checked directly by `lake env lean`), outside the
  core lib's built module tree.

## 7. I_Lim dischargeable, U_Lim non-vacuous (classification bookkeeping)

- I_Lim (section 5 of the file): `CompareFirst` is a PARAMETERIZED HYPOTHESIS over a
  `RefusalPolicy`, DISCHARGED by the concrete term `compareFirst`
  (`ilim_compare_first_discharged : CompareFirst compareFirst`, by `rfl`). The current
  `alwaysWait` implementation fails it (`always_wait_not_compare_first`), so the limit is
  implementation-relative, NOT a hardware impossibility. The cure is correctness-preserving
  (`compare_first_waits_when_changed`: still waits when bytes changed). Tied to OP-2/OP-3
  (the compare-first settle cure). `ilim_l3` shows the hypothesis is non-vacuous.
- U_Lim (section 6): `conjecture_op2_settle_causal` is an explicitly named, `sorry`-marked,
  U_Lim-labelled NON-VACUOUS conjecture (abstract premise `Intervene`, conclusion `Causal`
  not forced by the type; the gap is the missing intervene A/B measurement). Census class
  OPEN. Never claimed proved.

## 8. The classification principle (meta-statement, OP-2)

A measurement technique's inability to demonstrate a speedup is NOT evidence the speedup
is impossible. A null result from a method that cannot exercise the region is U_Lim/I_Lim,
never H_Lim. Worked instance OP-2 (MEASURED, cited): the ~8-9 ms settle wait is card-bound
(C5 card 7.8-8.85 ms); Coz virtual-speed pauses CPU threads and CANNOT shorten a card-bound
wait, so a Coz on/off null delta is INCONCLUSIVE, not headroom. The decisive test is an
INTERVENE A/B of the correctness-preserving compare-first cure at matched draws, measuring
BOTH eliminated wait AND frame time. Until then OP-2 stays OPEN: do not credit the wait as
fps, do not dismiss it as headroom. This is recorded as a comment meta-statement (file
section 0a), NOT a fake theorem, and tied to the I_Lim discharge (section 7) and the U_Lim
conjecture (section 6).

## 9. Sources used

ZeroCopy.lean / Audit.lean (this copy, READ-ONLY); LEAN-FORMALIZATION-1.md;
docs/contracts/zero-copy.md (PB-1..22, PB-13 H_Lim, PB-18 revised, no PB-23);
build-zc-public/docs/zero-copy-open-problems.md (OP-1..8 + classification principle);
CLAUDE.md "Impossibility classification (HARD rule)"; the WORKBOARD tail (21:1x settle
correction, 21:4x Lean swarm brief) and MAX-MORNING.md. Lean toolchain source
`Lean/Util/CollectAxioms.lean` and `Lean/Elab/Print.lean` for the firewall meta API.
graphify-code was not needed (this models the contract text and proof state, not a Rust
body); the kit is SILENT on the host write-watch (PB-13), no kit text reproduced; Exa not
needed (every claim is machine-checked here, CODE, or cited from the named notes, MEASURED).

## 10. Full census

The complete 71-row inventory (name, class, label, rule, kind, ladder, l3, witness,
counterexample, axioms, note) is `lean-w3\lean\ZeroCopy\LIMITS-CENSUS.tsv`, regenerated by
`python -I census.py` from the captured `#print axioms` output. Summary: STANDARD=65,
H_LIM=2, OPEN=4; every proved PB theorem STANDARD; control flags OPEN/H_LIM/VACUOUS all
fire; no unexpected violations. L5/L6 OPEN for every row.
