/-
  ZeroCopy/Refine.lean  --  L5-W2 refinement obligations (first milestone).

  WHAT THIS FILE IS, AND IS NOT (read before counting any result).
  The architectural spec is ZeroCopy.lean (L1-L4). This file starts L5
  (implementation refinement) for ONE small production function:

      fn l0_span_allowed(start: u64, len: u64) -> bool
      crates/victory-gpu/src/shadow.rs:1370-1372, commit 9207eb3
      body: len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))
      called from try_open_low_l0_dma (shadow.rs:1359-1368).

  The user's L5 acceptance bar (four conditions):
    1. the proof targets an ACTUAL PRODUCTION FUNCTION, not a rewritten copy;
    2. the concrete-Rust <-> Lean-state relationship is EXPLICIT;
    3. a DELIBERATELY BROKEN implementation FAILS verification;
    4. every EXTERNAL ASSUMPTION is documented and audited.

  THE LEAN / VERUS / PRODUCTION SEPARATION (user correction, 12-02).
    Lean   = ARCHITECTURAL SPECIFICATION over UNBOUNDED Nat. `SpanSpec` is
             `MINVAL <= l && s + l <= LIMITVAL` on mathematical Nats. The
             whole-span bound `s + l <= 2^32` ALREADY rules out overflow
             mathematically (2^32 < 2^64), so the architectural spec needs NO
             overflow clause and NO bounded machine integers. The core's
             Span/Alloc are NOT modified; no machine-integer type is added to
             Lean to make the model match the code.
    Verus  = REFINEMENT OBLIGATION: the u64 MACHINE semantics (checked_add vs
             wrapping_add, the u64->u128 widening) and the proof that the
             concrete u64 implementation refines the mathematical spec. That
             is Verus's job, NOT a Lean gap. It remains UNKNOWN here until the
             Verus feasibility delegate reports.
    Production = the ACTUAL fn l0_span_allowed at 9207eb3 (shadow.rs:1370-1372),
             never a rewritten equivalent.

  HONEST STATUS OF THIS FILE.
    (c) MODEL CORRESPONDENCE, PROVED, standard axioms only:
        `transcription_matches_spec` -- a MANUAL Lean transcription of the
        production body (`l0_span_allowed_model`) is pointwise equivalent to
        the unbounded architectural spec (`SpanSpec`). This is NOT L5: it
        relates two Lean terms, not the compiled Rust. The transcription keeps
        the checked_add structure ONLY to mirror the code for the mutant
        controls; it is labelled (c) and never reported as refinement.
    (c) MUTATION CONTROLS, PROVED: FOUR deliberately broken variants
        (mutant_a/b/c/d) each DIFFER from `SpanSpec` on a concrete witness, so
        the spec-equivalence obligation REJECTS each. Condition 3 at the
        model-correspondence level. (a) old open-coded start check admitting
        overflow; (b) strict `<` refusing end == 4 GiB; (c) wrapping add;
        (d) dropped minimum-length floor.
    L5 GOAL, OPEN (UNKNOWN, sorryAx, never in the proved census):
        `obligation_production_faithful` and `obligation_production_refines`.
        `production_l0_span_allowed` is an OPAQUE (irreducible) stand-in for
        the ACTUAL compiled Rust function. Its placeholder body is irrelevant
        and never unfolds; the symbol denotes the real function. The missing
        step is the u64 machine-integer refinement (Verus reads the real body).
        Lean cannot read the Rust, so this is an explicit UNKNOWN, NOT a hidden
        sorry in a proved theorem.

  SCOPE (user): PB-14 is the ONLY milestone carried to a checked result here.
  The other counterexamples (placement reuse, missing-heap stale submission,
  landing put-back, frame-tick premature done) are recorded as OPEN obligations
  in L5-REFINEMENT-1.md, not formalized or fixed in this module. Priority after
  PB-14: PB-3/PB-4 identity+generation, PB-12 lost-write prevention,
  PB-15/PB-18 admission+completion. Do not batch them.

  ALPHA for this subsystem (condition 2, explicit).
    Rust `start: u64`, `len: u64`  ->  Lean `s l : Nat` = their mathematical
    values, with the u64 invariant `s < 2^64`, `l < 2^64`. The admission
    decision is a Bool; `SpanSpec` is the Prop it must decide. The overflow
    check `checked_add` is modelled by `checkedAddVal` (None iff the true sum
    reaches 2^64). Because the spec bound `s + l <= 2^32` already implies
    `s + l < 2^64`, the spec needs no separate overflow clause; the
    transcription keeps the checked_add structure so the mutants are faithful.

  WHAT WOULD DISCHARGE THE L5 OBLIGATION AGAINST THE ACTUAL RUST (condition 1).
  A tool that reads the production source and proves an inline specification
  on the REAL function, with no duplicated implementation. Verus direction
  (the separate feasibility delegate owns the tool; not installed/run here):

      // inline spec on the actual shadow.rs:1370 function
      fn l0_span_allowed(start: u64, len: u64) -> (allowed: bool)
        ensures allowed == (len >= L0_DMA_MIN
                            && (start as u128 + len as u128) <= (1u128 << 32))
      { /* the unchanged production body */ }

  Verus proves the `ensures` from the actual body (checked_add overflow,
  the <= bound, the u64->u128 widening), discharging faithfulness AND
  refinement in one step against the real code. The Lean `SpanSpec` below is
  the architectural target that inline spec must match. Every obligation that
  would otherwise need a duplicated implementation is flagged OPAQUE/UNKNOWN.

  EXTERNAL ASSUMPTIONS (condition 4), audited, never counted as proved:
    E1 u64 arithmetic semantics (checked_add = None on overflow, wrapping_add
       = mod 2^64, `1 << 32` as u64) are Rust LANGUAGE semantics, modelled
       exactly below; not hardware. The transcription's fidelity to these is
       part of the faithfulness obligation (Verus reads the real ops).
    E2 L0_DMA_MIN = 16 << 20 (shadow.rs:1037) and the 4 GiB bound are CODE
       constants; mirrored as MINVAL / LIMITVAL (decimal literals equal to the
       shifts, proved below). A change there must update spec + inline spec.
    E3 PB-6 (one allocation) is NOT in l0_span_allowed. It is enforced by
       inplace::private_whole (VirtualQuery, inplace.rs:737-747) and the host
       OpenExistingHeapFromAddress1 refusal (inplace.rs:1625-1676 WARP test).
       Those are OS/driver EXTERNAL behaviours, a SEPARATE obligation, not
       proved here. l0_span_allowed is the PB-14 address gate only.
    E4 The caller passes the true buffer start/len; the gate's correctness is
       conditional on that. Not established here.

  Sources used: graphify-code (orientation: try_open_low_l0_dma, l0_span_allowed,
  l0_epoch_class, place_part nodes; snapshot is a different commit, every line
  re-verified in the 9207eb3 worktree), graphify-notes (LEAN-* / PB-18 topic),
  the 9207eb3 worktree (shadow.rs, inplace.rs, host/send.rs, safecopy.rs,
  frame.rs, throttle.rs, queue.rs, fence.rs, placeonion.rs, placegarlic.rs,
  ringbook.rs), docs/contracts/zero-copy.md (PB-6/PB-14/PB-18). Exa: not used
  (no web fact needed; the spec is local). Kit: not re-opened; PB ids are ours.

  Core Lean only (no Mathlib). Check: lake env lean ZeroCopy/Refine.lean
-/

import ZeroCopy

namespace ZeroCopy.Refine

open ZeroCopy

/-! ## 1. The u64 address domain (E1: Rust language semantics, modelled)

    Constants are decimal LITERALS equal to the Rust shift expressions, so the
    kernel reduces them with `decide` (2^64 is too big for shift-reduction).
    alpha maps a Rust u64 to its Nat value; the u64 invariant is `< U64MOD`. -/

/-- 2^64, the u64 modulus (Rust `1 << 64`). -/
def U64MOD : Nat := 18446744073709551616
/-- 2^32, the exclusive 4 GiB reservation bound (Rust `1 << 32`, PB-14). -/
def LIMITVAL : Nat := 4294967296
/-- L0_DMA_MIN = 16 MiB (Rust `16 << 20`, shadow.rs:1037, E2). -/
def MINVAL : Nat := 16777216

theorem limit_lt_mod : LIMITVAL < U64MOD := by decide
theorem min_pos : 0 < MINVAL := by decide
theorem min_lt_limit : MINVAL < LIMITVAL := by decide
/-- The literals equal the Rust shift expressions (E2 audit). -/
theorem mod_eq_shift : U64MOD = 2^64 := by decide
theorem limit_eq_shift : LIMITVAL = 2^32 := by decide
theorem min_eq_shift : MINVAL = 16 * 2^20 := by decide

/-- Rust `checked_add`: None exactly when the true sum overflows u64. -/
def checkedAddVal (a b : Nat) : Option Nat :=
  if a + b < U64MOD then some (a + b) else none

/-- Rust `wrapping_add`: the sum modulo 2^64 (always defined). -/
def wrappingAddVal (a b : Nat) : Nat := (a + b) % U64MOD

theorem wrappingAddVal_lt (a b : Nat) : wrappingAddVal a b < U64MOD :=
  Nat.mod_lt _ (by decide)

/-- checked_add returns some exactly when there is no overflow. -/
theorem checkedAddVal_some_iff (a b : Nat) :
    (checkedAddVal a b).isSome ↔ a + b < U64MOD := by
  by_cases h : a + b < U64MOD <;> simp [checkedAddVal, h]

/-- When checked_add succeeds it returns the true (unbounded) sum. -/
theorem checkedAddVal_eq (a b : Nat) (h : a + b < U64MOD) :
    checkedAddVal a b = some (a + b) := by
  simp [checkedAddVal, h]

/-! ## 2. The abstract spec (architectural target, unbounded arithmetic)

    PB-14: the WHOLE span [start, start+len) lies below 4 GiB and is at least
    16 MiB. Stated on mathematical Nats: `s + l <= 2^32` already implies no
    u64 overflow (2^32 < 2^64), so the spec needs no separate overflow clause.
    This is the property the Verus inline spec must match. -/

/-- The abstract admission spec on the mathematical values of start/len.
    Reducible so `decide` synthesizes its Decidable instance for the controls. -/
@[reducible] def SpanSpec (s l : Nat) : Prop :=
  MINVAL ≤ l ∧ s + l ≤ LIMITVAL

/-! ## 3. The transcription of the production body (MODEL CORRESPONDENCE (c))

    A MANUAL Lean rendering of shadow.rs:1370-1372 at 9207eb3. This is NOT the
    actual Rust and NOT L5; it is the term whose equivalence to the spec we
    can prove in Lean. The faithfulness of this transcription to the compiled
    function is the OPEN obligation in section 5. -/

/-- Transcription of `l0_span_allowed` (shadow.rs:1370-1372, 9207eb3):
    `len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|e| e <= 1<<32)`.
    Bool comparisons use `decide`; the Option test is an explicit match. -/
def l0_span_allowed_model (s l : Nat) : Bool :=
  decide (MINVAL ≤ l) &&
    (match checkedAddVal s l with
     | some e => decide (e ≤ LIMITVAL)
     | none => false)

/-- (c) MODEL CORRESPONDENCE, PROVED. The transcription is pointwise equivalent
    to the abstract spec. Standard axioms only. NOT L5: both sides are Lean
    terms; the link to the actual Rust is section 5 (OPEN). -/
theorem transcription_matches_spec (s l : Nat) :
    l0_span_allowed_model s l = true ↔ SpanSpec s l := by
  have hlim : LIMITVAL < U64MOD := limit_lt_mod
  by_cases h : s + l < U64MOD
  · have hca : checkedAddVal s l = some (s + l) := checkedAddVal_eq s l h
    simp only [l0_span_allowed_model, SpanSpec, hca, Bool.and_eq_true, decide_eq_true_eq]
  · have hca : checkedAddVal s l = none := by simp [checkedAddVal, h]
    simp only [l0_span_allowed_model, SpanSpec, hca, Bool.and_false]
    have hge : U64MOD ≤ s + l := Nat.le_of_not_lt h
    constructor
    · intro hf; cases hf
    · intro ⟨_, hle⟩; exfalso; omega

/-! ## 4. Both-witnesses controls for the spec (L3), mirroring the Rust test

    The production boundary test is
    `l0_dma_refuses_spans_outside_the_32_bit_reservation`
    (shadow.rs:13147-13155, 9207eb3). Each Lean control below mirrors one of
    its assertions, so the spec is non-vacuous and matches the executable test.
    All are concrete literal computations (`decide`). -/

-- positive: a 16 MiB span at 0 is inside the reservation (accepted).
theorem spec_inside_ok : SpanSpec 0 MINVAL := by decide

-- exact boundary: exclusive end == 4 GiB is ADMITTED (the <= bound).
theorem spec_exact_boundary_ok : SpanSpec (LIMITVAL - MINVAL) MINVAL := by decide

-- negative: one byte past the boundary is REFUSED (crossing 4 GiB).
theorem spec_crossing_refused : ¬ SpanSpec (LIMITVAL - MINVAL) (MINVAL + 1) := by decide

-- negative: start at 4 GiB is REFUSED.
theorem spec_start_at_limit_refused : ¬ SpanSpec LIMITVAL MINVAL := by decide

-- negative: shorter than 16 MiB is REFUSED.
theorem spec_too_short_refused : ¬ SpanSpec 0 (MINVAL - 1) := by decide

-- negative: an overflowing span is REFUSED (start 1, len u64::MAX).
theorem spec_overflow_refused : ¬ SpanSpec 1 (U64MOD - 1) := by decide

/-- The transcription agrees with the spec on the Rust-test witnesses
    (executable-assertion correspondence, still (c) not L5). -/
theorem transcription_boundary_ok :
    l0_span_allowed_model (LIMITVAL - MINVAL) MINVAL = true := by decide

theorem transcription_crossing_refused :
    l0_span_allowed_model (LIMITVAL - MINVAL) (MINVAL + 1) = false := by decide

theorem transcription_overflow_refused :
    l0_span_allowed_model 1 (U64MOD - 1) = false := by decide

/-! ## 5. The L5 obligation against the ACTUAL production function (OPEN)

    `production_l0_span_allowed` is OPAQUE (irreducible): it denotes the real
    compiled `l0_span_allowed` at 9207eb3, NOT the transcription. Its
    placeholder body never unfolds and is never used in a proof. The two
    obligations below are the genuine L5 gap; they are UNKNOWN (sorryAx) and
    are kept OUT of the proved census. A tool reading the actual Rust (Verus
    inline spec, section header) discharges them; Lean alone cannot. -/

/-- Opaque stand-in for the ACTUAL production function (shadow.rs:1370,
    9207eb3), on the mathematical values of its u64 arguments. Irreducible:
    the placeholder value is irrelevant and never enters a proof. -/
opaque production_l0_span_allowed : Nat → Nat → Bool := fun _ _ => false

/-- L5 OBLIGATION 1 (UNKNOWN, external): the actual production function is
    pointwise the transcription, on valid u64 inputs. Discharged by a tool
    that reads the real Rust body (Verus), NOT by Lean. The sorry marks
    exactly this faithfulness gap; it is not a mathematical unprovability of
    the transcription↔spec claim (that IS proved, section 3). -/
theorem obligation_production_faithful :
    ∀ s l, s < U64MOD → l < U64MOD →
      production_l0_span_allowed s l = l0_span_allowed_model s l := by
  sorry

/-- L5 GOAL (OPEN, depends on the faithfulness obligation): the ACTUAL
    production function refines the abstract spec on valid u64 inputs. This is
    the statement the Verus inline `ensures` proves against the real code. It
    targets the opaque production symbol, not the transcription, so it is NOT
    model correspondence. UNKNOWN until faithfulness is discharged externally. -/
theorem obligation_production_refines :
    ∀ s l, s < U64MOD → l < U64MOD →
      (production_l0_span_allowed s l = true ↔ SpanSpec s l) := by
  intro s l hs hl
  rw [obligation_production_faithful s l hs hl]
  exact transcription_matches_spec s l

/-! ## 6. Must-fail mutation controls (condition 3), PROVED

    Three deliberately broken variants of the production predicate. Each is a
    transcription of a precise mutant of shadow.rs:1370-1372. We prove each
    DIFFERS from `SpanSpec` on a concrete witness, so the spec-equivalence
    obligation (section 5) REJECTS each mutant. A mutant that the obligation
    could not reject would make the obligation vacuous; these prove it can
    fail. (The mutants are model-level transcriptions; the same witnesses
    apply to the real Rust mutants via the faithfulness obligation.) -/

/-- MUTANT (a): the OLD open-coded check (pre-9207eb3, 6c73228 shadow.rs:1360)
    `len >= L0_DMA_MIN && start < (1 << 32)`. It never computes start+len, so
    it ADMITS a span whose true sum overflows u64 / exceeds 4 GiB.
    Changed condition: drop checked_add, test only `start < 2^32`. -/
def mutant_a (s l : Nat) : Bool :=
  decide (MINVAL ≤ l) && decide (s < LIMITVAL)

/-- (a) is REJECTED: at start = 2^32-1, len = u64::MAX it admits, spec refuses. -/
theorem mutant_a_rejected :
    ∃ s l, mutant_a s l = true ∧ ¬ SpanSpec s l :=
  ⟨LIMITVAL - 1, U64MOD - 1, by decide, by decide⟩

/-- MUTANT (b): `e < (1 << 32)` (strict) instead of `<=`. It wrongly REFUSES
    an exclusive end of exactly 4 GiB, which the spec admits.
    Changed condition: `is_some_and(|e| e < (1 << 32))`. -/
def mutant_b (s l : Nat) : Bool :=
  decide (MINVAL ≤ l) &&
    (match checkedAddVal s l with
     | some e => decide (e < LIMITVAL)
     | none => false)

/-- (b) is REJECTED: at start = 2^32-16MiB, len = 16MiB (end == 2^32) it
    refuses, spec admits. This is the exact-boundary control. -/
theorem mutant_b_rejected :
    ∃ s l, mutant_b s l = false ∧ SpanSpec s l :=
  ⟨LIMITVAL - MINVAL, MINVAL, by decide, by decide⟩

/-- MUTANT (c): a WRAPPING add instead of checked_add:
    `len >= MIN && start.wrapping_add(len) <= (1 << 32)`. The wrapped sum can
    fall below 4 GiB even when the true span overflows, so it ADMITS a bad
    span. Changed condition: `wrapping_add` in place of `checked_add`. -/
def mutant_c (s l : Nat) : Bool :=
  decide (MINVAL ≤ l) && decide (wrappingAddVal s l ≤ LIMITVAL)

/-- (c) is REJECTED: at start = 2^32, len = 2^64 - 2^32 the wrapping sum is 0
    (<= 4 GiB) so it admits, while the true span overflows and the spec
    refuses. -/
theorem mutant_c_rejected :
    ∃ s l, mutant_c s l = true ∧ ¬ SpanSpec s l :=
  ⟨LIMITVAL, U64MOD - LIMITVAL, by decide, by decide⟩

/-- MUTANT (d): DROP the minimum-length floor:
    `start.checked_add(len).is_some_and(|e| e <= (1 << 32))` with no
    `len >= L0_DMA_MIN`. It ADMITS a span shorter than 16 MiB.
    Changed condition: remove the `len >= L0_DMA_MIN` conjunct. -/
def mutant_d (s l : Nat) : Bool :=
  (match checkedAddVal s l with
   | some e => decide (e ≤ LIMITVAL)
   | none => false)

/-- (d) is REJECTED: at start = 0, len = 16MiB-1 it admits (end < 4 GiB),
    spec refuses (below the minimum length). -/
theorem mutant_d_rejected :
    ∃ s l, mutant_d s l = true ∧ ¬ SpanSpec s l :=
  ⟨0, MINVAL - 1, by decide, by decide⟩

/-- The four mutants are each rejected on a witness, so the obligation is
    non-vacuous: it can fail, and does fail each mutant. -/
theorem mutants_all_rejected :
    (∃ s l, mutant_a s l = true ∧ ¬ SpanSpec s l) ∧
    (∃ s l, mutant_b s l = false ∧ SpanSpec s l) ∧
    (∃ s l, mutant_c s l = true ∧ ¬ SpanSpec s l) ∧
    (∃ s l, mutant_d s l = true ∧ ¬ SpanSpec s l) :=
  ⟨mutant_a_rejected, mutant_b_rejected, mutant_c_rejected, mutant_d_rejected⟩

/-! ## 7. Census (see Audit.lean section 9)

    PROVED, standard axioms only (model correspondence (c) + controls):
      transcription_matches_spec, spec_inside_ok, spec_exact_boundary_ok,
      spec_crossing_refused, spec_start_at_limit_refused, spec_too_short_refused,
      spec_overflow_refused, transcription_boundary_ok,
      transcription_crossing_refused, transcription_overflow_refused,
      mutant_a_rejected, mutant_b_rejected, mutant_c_rejected, mutant_d_rejected,
      mutants_all_rejected, checkedAddVal_some_iff, checkedAddVal_eq,
      wrappingAddVal_lt, limit_lt_mod, min_pos, min_lt_limit, mod_eq_shift,
      limit_eq_shift, min_eq_shift.
    OPEN, UNKNOWN (sorryAx), NOT L5-proved, kept out of the proved census:
      obligation_production_faithful, obligation_production_refines.
    NO new axiom. `production_l0_span_allowed` is an opaque DEF (no axioms).
    pb13_h_lim is NOT used here. Nothing in this file is a verified
    implementation; the L5 goal is OPEN until a tool reads the actual Rust. -/

end ZeroCopy.Refine
