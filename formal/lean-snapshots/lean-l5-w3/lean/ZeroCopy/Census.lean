/-
  Census.lean  (module ZeroCopy.Census, checked directly by `lake env lean`)

  L5-W3 VERIFICATION CENSUS extension. Builds on the earlier census writer's
  work (lean-w3 ZeroCopy.Limits, LEAN-LIMITS-1.md): the same dependency classes
  STANDARD / H_LIM / OPEN, the same enforced axiom firewall pattern, the same
  L3Evidence (witness + counterexample) packaging and the same must-fail canary
  idea. It does NOT duplicate the 71-row inventory; it extends the census to the
  CURRENT core (84 Audit results) and adds two dimensions per result:
  IMPLEMENTATION CORRESPONDENCE and REFINEMENT STATUS, with four evidence kinds
  kept distinct and five/six canary controls.

  NOTE ON THE PRIOR FILE: lean-w3/lean/ZeroCopy/Limits.lean was written against
  the PRE-revision core. Against the CURRENT core its `pb18_l3_completion_safe`
  witness (`orderBoundTrace`, `by simp [CompletionSafe, ...]`) no longer closes:
  F5 changed `CompletionSafe` to also forbid a done signal before the read, so
  that proof falls back to sorryAx and the firewall rejects it. This file therefore
  packages L3 evidence from the CURRENT core's own proved ladder witnesses
  (ladderA / ladderC / ladderStale), which are correct under the revised predicates.
  The prior file's repair belongs to the integrator; it is reported, not silently
  copied.

  READ-ONLY with respect to the core: imports ZeroCopy, never edits ZeroCopy.lean
  or Audit.lean. The code baseline (mangrove-zero-copy-audit @ 9207eb3) is read-only;
  this file changes no Rust.

  Sources used (named per the brief):
    - ZeroCopy.lean / Audit.lean (this copy): the model and the 84-result #print axioms audit.
    - LEAN-LIMITS-1.md + lean-w3 Limits.lean / LIMITS-CENSUS.tsv / census.py: the prior
      census layer (classes, firewall, L3Evidence, canaries) this extends.
    - LEAN-VERIFICATION-LEVELS-1.md: the six levels + both-witnesses rule.
    - LEAN-CORE-REVISION-2.md: the F1..F8 fixes, theorem inventory, level table.
    - LEAN-REFUTE-USER-1.md: the eight modelling defects (all L3/L4, none hardware).
    - L5-BRIDGE-PLAN-1.md: the L4->L5 bridge, the four L5 conditions, the code baseline.
    - docs/contracts/zero-copy.md: PB-1..22 (PB-13 H_Lim; PB-14 whole-span; PB-18 ordering).
    - crates/victory-gpu/src/shadow.rs, inplace.rs @ 9207eb3: the production functions
      cited in the correspondence / production-coverage tables (read-only inspection).
  graphify-notes was queried for the census / refinement topic. graphify-code was not
  needed for the Lean proofs (this models the contract text and proof state); the Rust
  sites were located by direct read-only inspection of the named baseline files. The kit
  is SILENT on the host behaviours modelled; no kit text is reproduced. Exa not needed
  (every claim is machine-checked here, CODE, or cited from the named notes, MEASURED).

  Claim labels: CODE = machine-checked here or in the core; MEASURED = our run / card
  canary (cited); GUESS = not established. Neutral names only: "title" = guest program,
  "card" = GPU, "host" = translation layer. No platform text, game title, company name
  or local path is reproduced. No em dashes.
-/

import ZeroCopy
import Lean

/-! ## 0. The six-level verification ladder and the VERIFICATION CAP (META-STATEMENT)

    L1  Lean kernel acceptance ...... the proof is mathematically valid (no sorry).
    L2  Axiom audit ................. no unauthorized assumptions (STANDARD axioms only).
    L3  Vacuity / mutation .......... a legal reachable satisfying witness AND a
                                      well-formed violating counterexample both exist.
    L4  Console contract correspondence ... the model represents the intended guarantee.
    L5  Implementation refinement ... the ACTUAL production code preserves the guarantee.
    L6  Hardware canaries ........... the assumptions hold on the tested hardware.

    VERIFICATION CAP (prominent, repeated in the census TSV and L5-CENSUS-1.md):
    This formalization establishes AT MOST L1-L4. L5 (implementation refinement) and
    L6 (hardware canaries) are NOT established and are reported OPEN, never implied.
    Passing L1-L4 is a meaningful achievement but is NOT a verified implementation.

    THE L5 METRIC (user, 2026-12-02): L5 progress is NOT measured by theorem count.
    It is measured by the AMOUNT OF ACTUAL PRODUCTION CODE whose correctness has been
    established. The 84-result theorem census is the L1-L2 record of the MODEL; the
    production-coverage table (PRODUCTION-COVERAGE.tsv) is the L5 progress metric.
    Today: zero production lines are covered at L5 (no machine-checked refinement of
    any actual production function exists).

    FOUR EVIDENCE KINDS, never conflated:
      (a) CODE INSPECTION ........ a human/agent read the Rust and believes it matches.
      (b) EXECUTABLE ASSERTION ... a test/canary runs and checks the property (named,
                                   with a must-fail case or explicitly without one).
      (c) MODEL CORRESPONDENCE ... an abstraction function maps concrete state to
                                   abstract state and the mapping is STATED. A Lean
                                   re-implementation of a Rust predicate plus an
                                   equivalence proof is (c), NEVER (d).
      (d) MACHINE-CHECKED IMPLEMENTATION REFINEMENT ... a proof, checked by the Lean
                                   kernel (or an SMT-backed Rust verifier run against
                                   the ACTUAL production function, e.g. Verus inline),
                                   that the concrete operation preserves the abstract
                                   invariant. Only (d) is L5, and it must name the
                                   checked theorem and the concrete operation.
    HARD RULE: NO result receives L5 merely because a matching function exists.
    (a), (b), (c) are NOT L5.

    FOUR L5 CONDITIONS (user): a genuine L5 claim must satisfy ALL of
      C1 targets an ACTUAL PRODUCTION FUNCTION, not a manually rewritten equivalent;
      C2 the concrete-Rust-to-Lean-state relationship is EXPLICIT (abstraction function);
      C3 a DELIBERATELY BROKEN implementation FAILS verification (must-fail mutant);
      C4 every EXTERNAL ASSUMPTION is documented and audited.
    A claim failing any one is NOT L5, whatever it is called. The census checker
    (census.py) enforces this per claim; the canaries below demonstrate each refusal.
-/

/-! ## 0b. The Lean / Verus / Production split (user correction, 2026-12-02)

    PB-14 is NOT a Lean gap and must NOT be recorded as a blocker demanding a
    bounded-integer Lean theorem. Unbounded Nat expresses the ARCHITECTURAL bounds
    perfectly well (whole-span bound start+len <= 2^32, minimum length, no overflow
    as a mathematical consequence over the integers). What Nat does not inherently
    capture is MACHINE-INTEGER OVERFLOW (u64 wrapping), and that is the VERUS side:

      Lean       = architectural specification over unbounded Nat/int.
      Verus      = refinement obligation, machine-integer u64 semantics, proving the
                   concrete implementation refines the mathematical spec.
      Production = the ACTUAL fn l0_span_allowed @ 9207eb3, shadow.rs:1370-1372
                   (len >= L0_DMA_MIN && start.checked_add(len) <= 2^32).

    The intended L5 evidence is a CHECKED REFINEMENT OF THE PRODUCTION FUNCTION
    (Verus or an equivalent tool that verifies the actual Rust inline), with the Lean
    spec staying unbounded. The census does NOT demand a bounded-integer Lean theorem
    as a precondition for L5 on PB-14. A later reader must NOT "fix" Lean by rewriting
    it into machine integers; the u64 obligation belongs to the refinement tool.

    This is why the S1 canary (stub_reimpl_equiv) is (c), NOT (d): its abstract spec
    `len >= 16777216 /\ start + len <= 4294967296` is over unbounded Nat (the correct
    architectural form), but it is a HAND-WRITTEN Lean mirror plus an equivalence, and
    proves NOTHING about the actual u64 Rust function. The trap is the re-implementation,
    not the use of Nat. Evidence (d) requires the proof to target the production function.

    POSITIVE CONTROL on the reporting standard (user, 2026-12-02): the correspondence
    agent (L5-W1, L5-CORRESPONDENCE-1.md) correctly REFUSED to label its own work L5;
    it reported MODEL CORRESPONDENCE + CODE INSPECTION only. That is evidence the
    six-level labelling discipline holds. No later claim may inherit L5 by association.
-/

/-! ## 1. The enforced axiom firewall (reused pattern from the prior census)

    `#assert_standard n` FAILS THE BUILD unless `n` depends only on propext /
    Classical.choice / Quot.sound. It rejects BOTH sorryAx and pb13_h_lim.
    `#assert_standard_list` runs it over many names. Real enforcement, not a note.
-/

namespace CensusAudit
open Lean Elab Command

/-- Enforce STANDARD (only propext / Classical.choice / Quot.sound); build error otherwise. -/
elab "#assert_standard" id:ident : command => do
  let cs ← liftCoreM <| realizeGlobalConstWithInfos id
  for c in cs do
    let axs ← collectAxioms c
    let allowed : Array Name := #[``propext, ``Classical.choice, ``Quot.sound]
    let bad := axs.filter (fun a => !allowed.contains a)
    if !bad.isEmpty then
      throwError "FIREWALL: '{c}' depends on non-standard axioms {bad}; expected STANDARD"
    else
      logInfo m!"STANDARD ok: {c}"

/-- Run the firewall over a list of names. -/
elab "#assert_standard_list" ids:ident* : command => do
  for id in ids do
    let cs ← liftCoreM <| realizeGlobalConstWithInfos id
    for c in cs do
      let axs ← collectAxioms c
      let allowed : Array Name := #[``propext, ``Classical.choice, ``Quot.sound]
      let bad := axs.filter (fun a => !allowed.contains a)
      if !bad.isEmpty then
        throwError "FIREWALL: '{c}' depends on non-standard axioms {bad}; expected STANDARD"

end CensusAudit

open ZeroCopy

namespace ZeroCopy.Census

/-! ## 2. L2 enforcement over EVERY proved core result (the 84 Audit results minus
    the single H_Lim axiom and the two OPEN conjectures = 81 proved). If any proved
    result depended on sorryAx or pb13_h_lim this section would FAIL THE BUILD. -/

#assert_standard_list
  pb1 pb4_gen pb2 pb19
  pb13_model_dma_dirty pb13_dma_not_asked
  pb18_visibility delivered_eq pb18_iff pb18_completion_safe pb18_no_writes pb18_sound
  pb18_snapshot_correct_of_frozen pb18_legal_write_correct pb18_legal_write_not_recorded
  pb18_regression_counterexample pb18_canary_unsafe pb18_canary_fail
  pb18_done_before_read_unsafe pb18_done_before_read_fail pb18_snapshot_restores
  pb18_snapshot_reference pb18_order_bound_restores pb18_write_breaks snapCreate_eq snapCreate_card_eq
  ordering_from_hypotheses contract_completion_safe deliveredL_eq deliveredL_prefix
  ladder_visibility ladderA_visibility_discharged snapshot_equals_source_at_creation
  coverage_to_prevention vacuity_canary
  bytes_correct_not_contract contract_not_snapshot contract_not_visibility
  ladderA_wf ladderA_valid ladderA_accepts ladderB_wf ladderB_valid ladderB_accepts
  ladderB_not_snapshot ladderC_wf ladderC_valid ladderC_bytes_correct ladderC_rejected
  ladderC_completion_unsafe ladderC_no_lifetime
  stepGuard_wait_unsignaled enabledB_iff validRun_cons waitBeforeSignal_wf
  waitBeforeSignal_invalid waitBeforeSignal_stuck waitAfterSignal_valid
  ladderStale_accepts ladderStale_not_visible ladderA_visible
  ladderSnap_accepts ladderSnap_created_correct ladderUncreated_wf ladderUncreated_valid
  ladderUncreated_not_correct
  ladderGuarded_prevented ladderUnguarded_coverage_gap ladderA_relevant_done
  pb3_no_second_home pb11_unresolved pb11_nohome pb11_ambiguous pb11_direct_reuses
  pb6_crossing_refused pb6_inside_ok pb7_refused pb7_frees pb7_separate_edges
  pb8_ordered_retirement pb22_no_lost_write

/-! ## 3. L3 evidence packaged from the CURRENT core's proved ladder witnesses.
    Both directions are kernel-checked core theorems; the type imposes NO ordering,
    so the bad execution is expressible and these are NON-VACUOUS. -/

/-- L3 evidence for a predicate P: a satisfying witness AND a violating counterexample.
    Reused structure from the prior census. A vacuous spec cannot inhabit it. -/
structure L3Evidence {α : Type} (P : α → Prop) where
  witness : ∃ x, P x
  counterexample : ∃ x, ¬ P x

/-- THE CONTRACT (ContractAccepts, ordering) is NON-VACUOUS: ladderA accepted (reachable,
    guards satisfied), ladderC rejected despite correct bytes. Core-proved. -/
theorem contract_l3 : L3Evidence ContractAccepts where
  witness := ⟨ladderA, ladderA_accepts⟩
  counterexample := ⟨ladderC, ladderC_rejected⟩

/-- Completion safety on the ladder (CompletionSafeL) is NON-VACUOUS: ladderA safe,
    ladderC unsafe with zero intervening writes. Core-proved. -/
theorem completion_safe_l3 : L3Evidence CompletionSafeL where
  witness := ⟨ladderA, contract_completion_safe ladderA ladderA_accepts⟩
  counterexample := ⟨ladderC, ladderC_completion_unsafe⟩

/-- Visibility (VisibilityHyp) is NON-VACUOUS: ladderA visible (coherent), ladderStale
    not visible (pre-submit write unpublished). Core-proved. -/
theorem visibility_l3 : L3Evidence VisibilityHyp where
  witness := ⟨ladderA, ladderA_visible⟩
  counterexample := ⟨ladderStale, ladderStale_not_visible⟩

#assert_standard_list contract_l3 completion_safe_l3 visibility_l3

/-! ## 4. CANARY CONTROLS (deliberately wrong stubs; NOT part of the shipped model)

    Each stub is defective in ONE dimension and the census MUST classify it as stated.
    A census that labelled everything STANDARD / NON-VACUOUS / L5 would pass on these
    and prove nothing. The enforced firewall is intentionally NOT run on stub_open /
    stub_hlim here (it would fail the build, which must exit 0); running it on them
    MUST fail, demonstrated in census-firewall-control.txt (captured control run).

    S1 stub_reimpl_equiv : a Lean RE-IMPLEMENTATION of the production predicate
       l0_span_allowed plus an equivalence to an abstract spec. It cites a matching
       production function NAME but proves NOTHING about the actual Rust. Census:
       evidence (c), C1 FAIL (re-implementation, not the production function), REFUSE L5.
    S2 stub_test_positive / stub_test_no_negative : an executable assertion that passes
       but has NO must-fail case (the predicate cannot fail). Census: evidence (b)
       WITHOUT a negative control; flagged.
    S3 stub_open : depends on sorryAx. Census: OPEN, never proved.
    S4 stub_hlim : depends on pb13_h_lim and CLAIMS a correctness result. Census: H_LIM,
       flagged for claiming correctness on the hardware axiom.
    S5 stub_vacuous / stub_vacuous_flag : a kernel-valid STANDARD "safety" theorem whose
       bad execution is impossible BY TYPE. Census: L3 VACUOUS, flagged, not counted.
    S6 stub_l5_missing_c3 : an L5 claim with C1/C2/C4 and (d) asserted but C3 (broken
       implementation fails) MISSING. Census: C3 FAIL, REFUSE L5.
-/

-- S1: the re-implementation trap. A hand-written Lean mirror of the Rust predicate
-- `l0_span_allowed` (shadow.rs:1370 @ 9207eb3) and an equivalence to an abstract spec.
-- This is (c) MODEL CORRESPONDENCE at best; it is NOT a proof about the actual Rust.
def l0_span_allowed_reimpl (start len : Nat) : Bool :=
  decide (len ≥ 16777216) && decide (start + len ≤ 4294967296)

theorem stub_reimpl_equiv (start len : Nat) :
    l0_span_allowed_reimpl start len = true ↔
      (len ≥ 16777216 ∧ start + len ≤ 4294967296) := by
  simp [l0_span_allowed_reimpl, Bool.and_eq_true, decide_eq_true_eq]

-- S2: an executable assertion with a positive case but NO must-fail case.
def TestPred (n : Nat) : Prop := n = n
theorem stub_test_positive : TestPred 0 := rfl
/-- The test predicate cannot fail, so no negative control exists: flagged (b) without must-fail. -/
theorem stub_test_no_negative : ¬ ∃ n, ¬ TestPred n := by
  intro h; obtain ⟨n, hn⟩ := h; exact hn rfl

-- S3: an unproved stub (sorryAx).
theorem stub_open : True := by
  sorry
-- #assert_standard stub_open   -- MUST fail (sorryAx); control, not run here.

-- S4: a stub resting on the single hardware axiom, CLAIMING a correctness result.
theorem stub_hlim (s : State) (b : Backing) (v : Byte) :
    (step s (.dmaWrite b v)).dirty = s.dirty :=
  pb13_h_lim s b v
-- #assert_standard stub_hlim   -- MUST fail (pb13_h_lim); control, not run here.

-- S5: a vacuous "safety" theorem whose bad execution is False by type.
def VacuousBadL (_l : Ladder) : Prop := False
theorem stub_vacuous (l : Ladder) : ¬ VacuousBadL l := by
  intro h; cases h
/-- The vacuity is PROVED: no violating counterexample exists, so L3 fails. -/
theorem stub_vacuous_flag : ¬ ∃ l : Ladder, VacuousBadL l := by
  intro h; obtain ⟨l, hl⟩ := h; cases hl

-- S6: an L5 claim record missing the C3 (broken-implementation-fails) control.
/-- The four L5 conditions plus the evidence kind, as an auditable claim record. -/
structure L5Claim where
  production_fn : String      -- C1: the ACTUAL production function targeted
  alpha_stated : Bool         -- C2: concrete->abstract relationship explicit
  broken_fails : Bool         -- C3: a deliberately broken implementation FAILS
  assumptions_audited : Bool  -- C4: every external assumption documented and audited
  evidence_d : Bool           -- (d) machine-checked refinement against the production fn

def stub_l5_missing_c3 : L5Claim where
  production_fn := "l0_span_allowed"
  alpha_stated := true
  broken_fails := false
  assumptions_audited := true
  evidence_d := true

/-- C3 is unmet for this claim, so it is NOT L5 whatever else it asserts. -/
theorem stub_l5_missing_c3_flag : stub_l5_missing_c3.broken_fails = false := rfl

#print axioms stub_reimpl_equiv
#print axioms stub_test_positive
#print axioms stub_test_no_negative
#print axioms stub_open
#print axioms stub_hlim
#print axioms stub_vacuous
#print axioms stub_vacuous_flag
#print axioms stub_l5_missing_c3_flag
#print axioms contract_l3
#print axioms completion_safe_l3
#print axioms visibility_l3

-- These controls are STANDARD and must pass the firewall (their defect is NOT axioms):
#assert_standard_list stub_reimpl_equiv stub_test_positive stub_test_no_negative
  stub_vacuous stub_vacuous_flag stub_l5_missing_c3_flag

end ZeroCopy.Census
