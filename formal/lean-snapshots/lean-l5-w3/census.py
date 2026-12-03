#!/usr/bin/env python3
"""L5-W3 extended verification census (stdlib only, run with python -I).

Builds on the prior census writer (lean-w3/census.py, LEAN-LIMITS-1.md): same
dependency classes STANDARD / H_LIM / OPEN derived from #print axioms, same
must-fail canary idea. Extends it to the CURRENT core (84 Audit results) and adds
two dimensions per result: IMPLEMENTATION CORRESPONDENCE and REFINEMENT STATUS,
with four evidence kinds (a/b/c/d) kept distinct, the four L5 conditions (C1-C4),
and six canary controls. Also emits PRODUCTION-COVERAGE.tsv: the L5 progress
metric (amount of ACTUAL production code covered, NOT theorem count).

Machine-checked: dependency class (from axioms), the firewall (Census.lean), the
vacuity flags (proved Lean terms). Documented judgments: correspondence, evidence
kind, L4 rule mapping, refinement status. The checker enforces consistency rules
and canary expectations, and has must-fail selftests so the census itself can fail.

VERIFICATION CAP: this formalization establishes AT MOST L1-L4. L5 (implementation
refinement) and L6 (hardware canaries) are NOT established. Passing L1-L4 is a
meaningful achievement but is NOT a verified implementation.

Usage:
  python -I census.py                 # clean census, exit 0 (only expected control flags)
  python -I census.py --selftest MODE # inject a violation, exit 2 (the rule fires)
MODEs: sorry, l5-name, l5-c3, reimpl, mustfail, vacuous, hlim-correct, canary-missing
"""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
AUDIT_RAW = HERE / "lean" / "ZeroCopy" / "audit-axioms.raw.txt"
CENSUS_RAW = HERE / "lean" / "ZeroCopy" / "census-axioms.raw.txt"
OUT_TSV = HERE / "lean" / "ZeroCopy" / "L5-CENSUS.tsv"
OUT_PROD = HERE / "lean" / "ZeroCopy" / "PRODUCTION-COVERAGE.tsv"

STANDARD_AXIOMS = {"propext", "Classical.choice", "Quot.sound"}
HLIM_AXIOM = "pb13_h_lim"
OPEN_AXIOM = "sorryAx"
COMMIT = "9207eb3"

CAP = ("VERIFICATION CAP: this formalization establishes AT MOST L1-L4. "
       "L5 (implementation refinement) and L6 (hardware canaries) are NOT established "
       "and are reported OPEN, never implied. Passing L1-L4 is a meaningful achievement "
       "but is NOT a verified implementation. L5 progress is measured by ACTUAL PRODUCTION "
       "CODE covered (PRODUCTION-COVERAGE.tsv), NOT by theorem count.")

# ---------------------------------------------------------------------------
# Annotation table. Carries forward the prior LIMITS-CENSUS judgments for legacy
# names and adds the revised-core Ladder names + the Census canary terms.
# Fields: rule kind ladder l3 witness counterexample label note
#         corr corr_match evidence must_fail l5 c1 c2 c3 c4 refinement limitation
# kind: safety identity helper l3evidence ilim axiom conjecture control separation guard
# l3:   NONVACUOUS VACUOUS CONSTRUCTION NA
# evidence: (a) inspection (b) executable assertion (c) model correspondence (d) refinement NONE
# corr_match: EXACT PARTIAL ABSENT UNKNOWN
# ---------------------------------------------------------------------------
A = {}

DEF_REFINE = "needs alpha(concrete->abstract) + kernel/SMT refinement of the ACTUAL Rust op; none exists"


def ann(name, rule, kind, ladder, l3, witness="-", counterexample="-", label="-", note="",
        corr="UNKNOWN", corr_match="UNKNOWN", evidence="NONE", must_fail="NA",
        l5="NOT_ESTABLISHED", c1="NA", c2="NA", c3="NA", c4="NA",
        refinement=DEF_REFINE, limitation="U_Lim(L5 open)"):
    A[name] = dict(rule=rule, kind=kind, ladder=ladder, l3=l3, witness=witness,
                   counterexample=counterexample, label=label, note=note, corr=corr,
                   corr_match=corr_match, evidence=evidence, must_fail=must_fail, l5=l5,
                   c1=c1, c2=c2, c3=c3, c4=c4, refinement=refinement, limitation=limitation)


# Rust sites inspected read-only @ 9207eb3 (CODE).
C_PB6 = "inplace.rs:737-747,120@9207eb3 (private_whole/place_part)"
C_PB13 = "inplace.rs:776-799@9207eb3 (write_watch_probe); watch.rs"
C_PB18 = "shadow.rs:1663-1687@9207eb3 (l0_epoch_class/l0_epoch_permits); host/send.rs"
MODEL_INTERNAL = "ABSENT(model-internal lemma, no Rust counterpart intended)"

# --- PB-1/2/4/19 identity / coherence (true by construction) ---
ann("pb1", "PB-1", "identity", "L4", "NA", note="backing identity equivalence; logical, not a safety refusal")
ann("pb4_gen", "PB-4", "identity", "L4", "CONSTRUCTION", note="generation inequality by construction")
ann("pb2", "PB-2", "identity", "L4", "CONSTRUCTION", note="home keyed by backing; bad alias resolution impossible by construction")
ann("pb19", "PB-19", "identity", "L4", "CONSTRUCTION", note="bytes keyed by backing; coherent by construction")
# --- PB-3 one canonical home ---
ann("assignHome_none", "PB-3", "helper", "L2", "NA", note="first-home assignment lemma", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("assignHome_some", "PB-3", "helper", "L2", "NA", note="second-home refusal lemma", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("pb3_no_second_home", "PB-3", "safety", "L4", "NONVACUOUS", witness="assignHome_none", counterexample="assignHome_some", note="first home stands; second refused")
# --- PB-11 fail-closed resolution ---
ann("pb11_unresolved", "PB-11", "safety", "L4", "NONVACUOUS", counterexample="pb11_unresolved", note="unresolved falls back to copy")
ann("pb11_nohome", "PB-11", "safety", "L4", "NONVACUOUS", counterexample="pb11_nohome", note="homeless falls back to copy")
ann("pb11_ambiguous", "PB-11", "safety", "L4", "NONVACUOUS", counterexample="pb11_ambiguous", note="ambiguous falls back to copy")
ann("resolve_direct_aux", "PB-11", "helper", "L2", "NA", note="resolver match lemma", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("pb11_direct_reuses", "PB-11", "safety", "L4", "NONVACUOUS", witness="pb11_direct_reuses", counterexample="pb11_ambiguous", note="direct only reuses an existing equal home")
# --- PB-6 span in one allocation (Rust site inspected) ---
ann("pb6_crossing_refused", "PB-6", "safety", "L4", "NONVACUOUS", witness="pb6_inside_ok", counterexample="pb6_crossing_refused",
    note="crossing span refused (must-fail); model abstract Alloc vs Rust VirtualQuery region, no alpha yet",
    corr=C_PB6, corr_match="PARTIAL", evidence="(a)")
ann("pb6_inside_ok", "PB-6", "safety", "L4", "NONVACUOUS", witness="pb6_inside_ok", counterexample="pb6_crossing_refused",
    note="inside span accepted (positive control)", corr=C_PB6, corr_match="PARTIAL", evidence="(a)")
# --- PB-7 lifetime / separate edges ---
ann("pb7_refused", "PB-7", "safety", "L4", "NONVACUOUS", witness="pb7_frees", counterexample="pb7_refused", note="live reference refuses free")
ann("pb7_frees", "PB-7", "safety", "L4", "NONVACUOUS", witness="pb7_frees", counterexample="pb7_refused", note="no live reference frees")
ann("pb7_separate_edges", "PB-7", "safety", "L4", "NONVACUOUS", witness="pb7_frees", counterexample="pb7_separate_edges", note="fence-before-landing reuse refused (must-fail)")
# --- PB-8 ordered retirement ---
ann("pb8_ordered_retirement", "PB-8", "helper", "L4", "NA", note="downward-closed monotonicity under retireGuard; not a contingent refusal")
# --- PB-13 model (proved WITHOUT the axiom; Rust watch site inspected) ---
ann("pb13_model_dma_dirty", "PB-13", "safety", "L4", "NONVACUOUS", witness="pb13_model_dma_dirty", counterexample="write_sets_dirty",
    note="DMA leaves dirty unchanged; title write sets it (contrast)", corr=C_PB13, corr_match="PARTIAL", evidence="(a)")
ann("pb13_dma_not_asked", "PB-13", "safety", "L4", "NONVACUOUS", witness="pb13_dma_not_asked", counterexample="write_sets_dirty",
    note="DMA not named by watch; declared landings needed", corr=C_PB13, corr_match="PARTIAL", evidence="(a)")
# --- PB-18 legacy byte-level layer (restated with coherence; NOT the contract) ---
for nm, note in [
    ("pb18_visibility", "card reads LIVE src under coherence (delivered = consumedSrc)"),
    ("pb18_iff", "correct iff PostBoundaryFrozen under coherence"),
    ("pb18_completion_safe", "no done-before-read + no reuse implies correct"),
    ("pb18_no_writes", "frozen window preserves src"),
    ("pb18_sound", "intact window implies correct"),
    ("pb18_snapshot_correct_of_frozen", "frozen window satisfies SnapshotCorrect reference"),
    ("pb18_legal_write_correct", "unordered pre-completion write is CORRECT (legacy byte witness)"),
    ("pb18_legal_write_not_recorded", "legal write violates SnapshotCorrect (separation)"),
    ("pb18_regression_counterexample", "exists t CopyCorrect and not SnapshotCorrect (byte predicates differ; NOT a legal-execution witness)"),
    ("pb18_canary_unsafe", "canary violates CompletionSafe (must-fail)"),
    ("pb18_canary_fail", "canary INCORRECT (measured card FAIL, must-fail)"),
    ("pb18_done_before_read_unsafe", "told+waited before read violates CompletionSafe"),
    ("pb18_done_before_read_fail", "told+waited before read INCORRECT (must-fail)"),
    ("pb18_snapshot_restores", "private snapshot restores correctness"),
    ("pb18_snapshot_reference", "intact snapshot satisfies SnapshotCorrect"),
    ("pb18_order_bound_restores", "reuse ordered after consumption restores correctness"),
    ("pb18_write_breaks", "value-changing post-boundary write breaks correctness"),
]:
    ann(nm, "PB-18", "safety", "L4", "NONVACUOUS", witness="pb18_legal_write_correct", counterexample="pb18_canary_fail",
        note=note + " [legacy byte layer; the CONTRACT is ContractAccepts on the Ladder]",
        corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
# --- PB-18 supporting equalities / preservation lemmas (model-internal) ---
for nm in ["run_append", "step_mem_of_not_write", "run_preserves_mem", "run_copyRecord",
           "recorded_eq", "consumedSrc_eq", "delivered_eq", "run_same_write_preserves",
           "run_all_same_write", "snapCreate_eq", "snapCreate_card_eq",
           "deliveredL_eq", "deliveredL_prefix"]:
    ann(nm, "PB-18", "helper", "L2", "NA", note="preservation / equality lemma", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
# --- PB-22 ---
ann("step_dirty_true", "PB-22", "helper", "L2", "NA", note="non-flush step keeps dirty true", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("dirty_stays_true", "PB-22", "helper", "L2", "NA", note="flush-free trace keeps dirty true", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("write_sets_dirty", "PB-22", "helper", "L2", "NA", note="title write sets dirty (contrast for PB-13)", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("pb22_no_lost_write", "PB-22", "safety", "L4", "NONVACUOUS", witness="pb22_no_lost_write", counterexample="pb22_l3_flush_clears", note="between-flush write found; flush premise essential (mutation control)")
# --- function-update helpers ---
ann("upd_same", "helper", "helper", "L2", "NA", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("upd_ne", "helper", "helper", "L2", "NA", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
# --- THE EVENT LADDER / the real contract (revised core) ---
ann("ordering_from_hypotheses", "PB-18", "safety", "L4", "NONVACUOUS", witness="ladderA_accepts", counterexample="ladderC_no_lifetime",
    note="submit<=consume<=done from OwnershipHyp+LifetimeHyp; C violates LifetimeHyp (non-vacuous)", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
ann("contract_completion_safe", "PB-18", "safety", "L4", "NONVACUOUS", witness="ladderA_accepts", counterexample="ladderC_completion_unsafe",
    note="ContractAccepts implies CompletionSafeL", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
ann("ladder_visibility", "PB-18", "safety", "L4", "NONVACUOUS", witness="ladderA_visible", counterexample="ladderStale_not_visible",
    note="visibility under coherence; stale flight violates it", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
ann("ladderA_visibility_discharged", "PB-18", "safety", "L4", "NONVACUOUS", witness="ladderA_visible", counterexample="ladderStale_not_visible",
    note="coherent case discharges VisibilityHyp", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
ann("snapshot_equals_source_at_creation", "PB-18", "safety", "L4", "NONVACUOUS", witness="ladderSnap_created_correct", counterexample="ladderUncreated_not_correct",
    note="snapCreate copies source at submit; uncreated zero backing fails", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
ann("coverage_to_prevention", "PB-18c", "safety", "L4", "NONVACUOUS", witness="ladderGuarded_prevented", counterexample="ladderUnguarded_coverage_gap",
    note="BookCoverage + PreventionMechanism implies prevention; mechanism is I_Lim dischargeable, empirical coverage U_Lim",
    corr=C_PB18, corr_match="PARTIAL", evidence="(a)", limitation="I_Lim(mechanism)/U_Lim(coverage)")
ann("vacuity_canary", "PB-18", "control", "L2", "NA", label="control",
    note="F8: the OLD existential form (exists p:Prop, p) is trivial; records why it was rejected", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
# --- SEPARATION theorems ---
ann("bytes_correct_not_contract", "PB-18", "separation", "L4", "NONVACUOUS", witness="ladderC_bytes_correct", counterexample="ladderC_rejected",
    note="correct bytes does NOT imply contract acceptance (witness C)", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
ann("contract_not_snapshot", "PB-18", "separation", "L4", "NONVACUOUS", witness="ladderB_accepts", counterexample="ladderB_not_snapshot",
    note="contract acceptance does NOT imply SnapshotCorrect (witness B)", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
ann("contract_not_visibility", "PB-18", "separation", "L4", "NONVACUOUS", witness="ladderA_accepts", counterexample="ladderStale_not_visible",
    note="ordering acceptance does NOT imply visibility (stale flight)", corr=C_PB18, corr_match="PARTIAL", evidence="(a)")
# --- Ladder witnesses / must-fail controls (L3 evidence terms) ---
WIT = {
    "ladderA_wf": "A well-formed", "ladderA_valid": "A valid run (guards satisfied, reachable from init)",
    "ladderA_accepts": "A accepted by ContractAccepts (positive reachable witness)",
    "ladderB_wf": "B well-formed", "ladderB_valid": "B valid run", "ladderB_accepts": "B accepted (legal unordered write)",
    "ladderB_not_snapshot": "B violates SnapshotCorrect (separation witness)",
    "ladderC_wf": "C well-formed (bad execution expressible)", "ladderC_valid": "C valid run (guards satisfied)",
    "ladderC_bytes_correct": "C has CORRECT bytes (boundary+snapshot)", "ladderC_rejected": "C REJECTED by contract (F1/F5 must-fail)",
    "ladderC_completion_unsafe": "C completion-UNSAFE with zero writes (F5 must-fail)", "ladderC_no_lifetime": "C violates LifetimeHyp (premise does work)",
    "ladderA_visible": "A visible (coherence discharged)", "ladderA_relevant_done": "A RelevantDone positive witness (F8)",
    "ladderStale_accepts": "stale flight accepted by ordering", "ladderStale_not_visible": "stale flight NOT visible (F4 must-fail)",
    "ladderSnap_accepts": "snapshot flight accepted", "ladderSnap_created_correct": "created snapshot correct (F6 positive)",
    "ladderUncreated_wf": "uncreated well-formed", "ladderUncreated_valid": "uncreated valid", "ladderUncreated_not_correct": "uncreated zero backing NOT correct (F6 must-fail)",
    "ladderGuarded_prevented": "enforced mechanism prevents (F7 positive)", "ladderUnguarded_coverage_gap": "coverage gap not prevented (F7 must-fail)",
}
for nm, note in WIT.items():
    ann(nm, "PB-18", "l3evidence", "L2", "NA", note=note, corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
# --- F3 guards ---
ann("stepGuard_wait_unsignaled", "PB-18", "guard", "L4", "NONVACUOUS", witness="waitAfterSignal_valid", counterexample="waitBeforeSignal_stuck",
    note="wait on unsignaled n returns none (F3)", corr=MODEL_INTERNAL, corr_match="ABSENT")
ann("enabledB_iff", "PB-18", "guard", "L2", "NA", note="Enabled decidability lemma", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("validRun_cons", "PB-18", "guard", "L2", "NA", note="ValidRun cons lemma", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("waitBeforeSignal_wf", "PB-18", "l3evidence", "L2", "NA", note="wait-before-signal well-formed", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("waitBeforeSignal_invalid", "PB-18", "guard", "L4", "NONVACUOUS", witness="waitAfterSignal_valid", counterexample="waitBeforeSignal_invalid",
    note="wait before signal NOT a valid execution (F3 must-fail)", corr=MODEL_INTERNAL, corr_match="ABSENT")
ann("waitBeforeSignal_stuck", "PB-18", "guard", "L4", "NONVACUOUS", witness="waitAfterSignal_valid", counterexample="waitBeforeSignal_stuck",
    note="stepGuard stuck on wait before signal (F3 must-fail)", corr=MODEL_INTERNAL, corr_match="ABSENT")
ann("waitAfterSignal_valid", "PB-18", "l3evidence", "L2", "NA", note="wait after signal valid (F3 positive)", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
# --- the single H_Lim axiom ---
ann("pb13_h_lim", "PB-13", "axiom", "assumed(L6 external)", "NA", label="H_Lim",
    note="GPU DMA bypasses CPU dirty bit; MEASURED on card OUTSIDE this file; sole authorized hardware axiom",
    corr=C_PB13, corr_match="PARTIAL", evidence="(a)", limitation="H_Lim", refinement="L6 hardware canary (external, MEASURED); not L5")
# --- core open routes (U_Lim) ---
ann("conjecture_pb18c_coverage_to_prevention", "PB-18c", "conjecture", "L0(open)", "NA", label="U_Lim",
    note="ring-book coverage to prevention; empirical gap, sorry; concrete non-vacuous conclusion", limitation="U_Lim")
ann("conjecture_relevant_done", "PB-18/GX-A31", "conjecture", "L0(open)", "NA", label="U_Lim",
    note="which done signal authorizes reuse; not established, sorry; concrete non-vacuous conclusion", limitation="U_Lim")
# --- Census L3 evidence terms (this file) ---
ann("contract_l3", "PB-18", "l3evidence", "L2", "NA", note="L3Evidence ContractAccepts (ladderA/ladderC)", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("completion_safe_l3", "PB-18", "l3evidence", "L2", "NA", note="L3Evidence CompletionSafeL (ladderA/ladderC)", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("visibility_l3", "PB-18", "l3evidence", "L2", "NA", note="L3Evidence VisibilityHyp (ladderA/ladderStale)", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
# --- Census CANARY CONTROLS (six stubs; NOT shipped model results) ---
ann("stub_reimpl_equiv", "CONTROL", "control", "L2(L5 REFUSED)", "NA", label="control",
    note="S1 re-implementation trap: Lean mirror of l0_span_allowed + equivalence to abstract spec; cites matching production NAME but NO proof about actual Rust",
    corr="shadow.rs:1370-1372@9207eb3 (NAME match only)", corr_match="ABSENT", evidence="(c)", must_fail="NA",
    l5="REFUSED", c1="NO", c2="NO", c3="NO", c4="NA",
    refinement="(c) model correspondence only; a Lean re-impl + equivalence is NEVER (d); C1 FAIL (not the production fn)", limitation="I_Lim")
ann("stub_test_positive", "CONTROL", "control", "L2(flag)", "NA", label="control",
    note="S2 executable assertion positive case only", corr="UNKNOWN", corr_match="UNKNOWN", evidence="(b)", must_fail="NO",
    l5="NOT_ESTABLISHED", refinement="(b) without a negative control; flagged", limitation="I_Lim")
ann("stub_test_no_negative", "CONTROL", "control", "L2(flag)", "NA", label="control",
    note="S2 PROVES the test predicate cannot fail: no must-fail case exists", corr="UNKNOWN", corr_match="UNKNOWN", evidence="(b)", must_fail="NO",
    l5="NOT_ESTABLISHED", refinement="(b) without a negative control; flagged", limitation="I_Lim")
ann("stub_open", "CONTROL", "control", "L0(open)", "NA", label="control",
    note="S3 deliberate sorry stub; census MUST classify OPEN, never proved", corr="UNKNOWN", corr_match="UNKNOWN", evidence="NONE",
    l5="NOT_ESTABLISHED", limitation="U_Lim")
ann("stub_hlim", "CONTROL", "control", "assumed(flag)", "NA", label="control",
    note="S4 stub resting on pb13_h_lim CLAIMING a correctness result; census MUST classify H_LIM and flag the correctness claim",
    corr=C_PB13, corr_match="PARTIAL", evidence="(a)", l5="NOT_ESTABLISHED", limitation="H_Lim",
    refinement="H_Lim axiom used as a correctness premise; flagged (never a proved correctness/refinement result)")
ann("stub_vacuous", "CONTROL", "control", "L2(L3 FAIL)", "VACUOUS", label="control",
    note="S5 bad execution False by type; passes L1/L2 but L3 VACUOUS; census MUST flag, not count",
    corr=MODEL_INTERNAL, corr_match="ABSENT", evidence="NONE", l5="NOT_ESTABLISHED", limitation="-")
ann("stub_vacuous_flag", "CONTROL", "l3evidence", "L2", "NA", label="control",
    note="S5 PROVED no counterexample exists for VacuousBadL (backs the VACUOUS flag)", corr=MODEL_INTERNAL, corr_match="ABSENT", limitation="-")
ann("stub_l5_missing_c3_flag", "CONTROL", "control", "L2(L5 REFUSED)", "NA", label="control",
    note="S6 L5 claim with C1/C2/C4+(d) asserted but C3 (broken impl fails) MISSING; census MUST refuse L5 (C3 FAIL)",
    corr="shadow.rs:1370-1372@9207eb3", corr_match="UNKNOWN", evidence="(d)", must_fail="NO",
    l5="REFUSED", c1="YES", c2="YES", c3="NO", c4="YES",
    refinement="C3 unmet: no deliberately-broken implementation fails verification; NOT L5 whatever else is asserted", limitation="I_Lim")


def short(name):
    return name.rsplit(".", 1)[-1]


def classify(axioms):
    if OPEN_AXIOM in axioms:
        return "OPEN"
    if HLIM_AXIOM in axioms:
        return "H_LIM"
    extra = axioms - STANDARD_AXIOMS
    if extra:
        return "UNKNOWN:" + ",".join(sorted(extra))
    return "STANDARD"


def parse(text):
    rows = {}
    for line in text.splitlines():
        m = re.match(r"^'([^']+)' depends on axioms: \[(.*)\]\s*$", line)
        if m:
            name = m.group(1)
            axs = {a.strip() for a in m.group(2).split(",") if a.strip()}
            axs = {short(a) if a.endswith(HLIM_AXIOM) else a for a in axs}
            rows[name] = axs
            continue
        m = re.match(r"^'([^']+)' does not depend on any axioms\s*$", line)
        if m:
            rows[m.group(1)] = set()
    return rows


def build(rows):
    out = []
    for name, axs in rows.items():
        sn = short(name)
        cls = classify(axs)
        a = A.get(sn)
        if a is None:
            a = dict(rule="?", kind="?", ladder="?", l3="?", witness="-", counterexample="-",
                     label="-", note="UNANNOTATED", corr="UNKNOWN", corr_match="UNKNOWN",
                     evidence="NONE", must_fail="NA", l5="NOT_ESTABLISHED", c1="NA", c2="NA",
                     c3="NA", c4="NA", refinement=DEF_REFINE, limitation="U_Lim(L5 open)")
        # L1 kernel acceptance / L2 axiom audit, derived from class + kind.
        if cls == "OPEN":
            l1, l2 = "NO(sorry)", "NO"
        elif a["kind"] == "axiom":
            l1, l2 = "AXIOM", "authorized(H_Lim)"
        elif cls == "STANDARD":
            l1, l2 = "YES", "YES"
        else:
            l1, l2 = "YES", "NO"
        out.append(dict(name=name, short=sn, cls=cls, L1=l1, L2=l2,
                        axioms=",".join(sorted(axs)) or "(none)", **a))
    return out


# ---------------------------------------------------------------------------
# Consistency rules + canary expectations. The census itself must be able to FAIL.
# ---------------------------------------------------------------------------
def flags(recs):
    violations, controls = [], []
    by = {r["short"]: r for r in recs}
    for r in recs:
        sn, cls, kind, l3 = r["short"], r["cls"], r["kind"], r["l3"]
        is_control = kind == "control"
        ev, l5 = r["evidence"], r["l5"]
        # RULE: every proved PB theorem must be STANDARD.
        if not is_control and r["rule"].startswith("PB") and kind in ("safety", "identity", "separation", "guard") and cls != "STANDARD":
            violations.append(f"PROVED PB theorem {sn} is {cls}, expected STANDARD")
        # RULE: a safety spec claimed as a result must not be VACUOUS.
        if not is_control and kind in ("safety", "separation", "guard") and l3 == "VACUOUS":
            violations.append(f"safety spec {sn} is L3 VACUOUS but claimed as a result")
        # RULE: unrecognized axioms.
        if cls.startswith("UNKNOWN"):
            violations.append(f"{sn} depends on unrecognized axioms: {cls}")
        # RULE: L5=ESTABLISHED requires (d) AND C1..C4 all YES AND a named refinement.
        if l5 == "ESTABLISHED":
            ok = ("(d)" in ev and r["c1"] == "YES" and r["c2"] == "YES"
                  and r["c3"] == "YES" and r["c4"] == "YES")
            if not ok:
                violations.append(f"{sn} claims L5 ESTABLISHED but fails the four conditions / evidence (d)")
        # RULE: (a)/(b)/(c) can NEVER be L5.
        if l5 == "ESTABLISHED" and "(d)" not in ev:
            violations.append(f"{sn} claims L5 on evidence {ev} (only (d) is L5)")
        # RULE: a correctness/refinement claim resting on the H_Lim axiom is flagged.
        if cls == "H_LIM" and kind in ("safety", "separation", "control") and sn != "pb13_h_lim":
            if "correctness" in r["note"] or r["refinement"].startswith("H_Lim axiom used"):
                controls.append(f"{sn} correctly classified H_LIM and flagged for claiming correctness on pb13_h_lim")
        # RULE: an executable assertion (b) without a must-fail case is flagged.
        if ev == "(b)" and r["must_fail"] == "NO":
            controls.append(f"{sn} flagged: executable assertion (b) WITHOUT a negative control (must_fail=NO)")
        # RULE: a (c) re-implementation claiming L5 is refused (C1 FAIL).
        if ev == "(c)" and l5 in ("REFUSED", "ESTABLISHED") and r["c1"] == "NO":
            controls.append(f"{sn} correctly classified (c) model correspondence, C1 FAIL (re-implementation), L5 REFUSED")
        # RULE: an L5 claim missing C3 is refused.
        if r["c3"] == "NO" and l5 == "REFUSED" and "(d)" in ev:
            controls.append(f"{sn} correctly REFUSED L5: C3 (broken implementation fails) unmet")
        # RULE: OPEN is never proved.
        if cls == "OPEN" and r["L1"].startswith("YES"):
            violations.append(f"{sn} is OPEN (sorryAx) but marked L1 proved")
    # CANARY EXPECTATIONS: each stub MUST be flagged as designed, else the census fails.
    expect = [
        ("stub_open", lambda r: r["cls"] == "OPEN", "S3 stub_open classified OPEN (sorryAx), never proved"),
        ("stub_hlim", lambda r: r["cls"] == "H_LIM", "S4 stub_hlim classified H_LIM (pb13_h_lim), correctness claim flagged"),
        ("stub_vacuous", lambda r: r["l3"] == "VACUOUS", "S5 stub_vacuous flagged L3 VACUOUS (bad execution impossible by type)"),
        ("stub_reimpl_equiv", lambda r: r["evidence"] == "(c)" and r["l5"] == "REFUSED" and r["c1"] == "NO",
         "S1 stub_reimpl_equiv classified (c), C1 FAIL, L5 REFUSED (name match is not refinement)"),
        ("stub_test_no_negative", lambda r: r["evidence"] == "(b)" and r["must_fail"] == "NO",
         "S2 stub_test flagged (b) executable assertion WITHOUT a must-fail case"),
        ("stub_l5_missing_c3_flag", lambda r: r["c3"] == "NO" and r["l5"] == "REFUSED",
         "S6 stub_l5_missing_c3 REFUSED L5: C3 (broken implementation fails) missing"),
    ]
    for sn, pred, msg in expect:
        r = by.get(sn)
        if r is None:
            violations.append(f"CANARY MISSING: {sn} not in census (the control cannot fire)")
        elif pred(r):
            controls.append(msg)
        else:
            violations.append(f"CANARY NOT FLAGGED: {sn} expected [{msg}] but census did not classify it so")
    # POSITIVE CONTROL on the reporting standard itself (user, 2026-12-02): the
    # correspondence agent (L5-W1) correctly REFUSED to label its own work L5.
    controls.append("POSITIVE CONTROL: L5-W1 correspondence agent refused to label its own work L5 "
                    "(reported model correspondence + code inspection only); the six-level labelling discipline holds")
    return violations, controls


# ---------------------------------------------------------------------------
# PRODUCTION COVERAGE: the L5 progress metric (actual production code @ 9207eb3).
# Each function: name, file:line range, approx lines, rule, highest evidence kind,
# must-fail test, model correspondence, highest code-side level, C1-C4, L5.
# Code-side levels are NOT the model's kernel L1-L4: (b) w/ must-fail = L3-code
# (test mutation), (a) = INSPECTED, (c) = L4-code (stated alpha), (d) = L5.
# ---------------------------------------------------------------------------
PROD = [
    # name, file, lines, approx, rule, evidence, must_fail, test, corr_match, model_thm, c1,c2,c3,c4
    ("l0_span_allowed", "crates/victory-gpu/src/shadow.rs", "1370-1372", 3, "PB-14", "(b)", "YES",
     "l0_dma_refuses_spans_outside_the_32_bit_reservation (13147)", "EXACT(code<->contract PB-14)",
     "Lean architectural spec over unbounded Nat; u64 overflow = Verus refinement obligation (OPEN)", "YES", "NO", "NO", "NO"),
    ("try_open_low_l0_dma", "crates/victory-gpu/src/shadow.rs", "1359-1368", 10, "PB-14/15", "(a)", "NA",
     "-", "PARTIAL(caller guard inherits the predicate)", "NONE", "YES", "NO", "NO", "NO"),
    ("l0_run_allowed", "crates/victory-gpu/src/shadow.rs", "1625-1646", 22, "PB-15", "(b)", "YES",
     "l0_dma_refuses_anything_a_shader_writes (13161); l0_run_allowed_refuses_a_run_outside_the_opened_span (13662)",
     "PARTIAL(PB-18-legal conjunct not enforced by default)", "NONE(PB-15 architectural spec expressible over Nat)", "YES", "NO", "NO", "NO"),
    ("range_is_gpu_readonly", "crates/victory-gpu/src/shadow.rs", "1694-1705", 12, "PB-15", "(b)", "UNKNOWN",
     "range_is_gpu_readonly_reads_the_titles_protection (13211)", "PARTIAL", "NONE", "YES", "NO", "NO", "NO"),
    ("buffer_has_gpu_ro", "crates/victory-gpu/src/shadow.rs", "1711-1713", 3, "PB-15", "(a)", "NA",
     "-", "PARTIAL", "NONE", "YES", "NO", "NO", "NO"),
    ("l0_epoch_class", "crates/victory-gpu/src/shadow.rs", "1663-1670", 8, "PB-18", "(a)", "NA",
     "-", "PARTIAL(optional gate, default off)", "ContractAccepts", "YES", "NO", "NO", "NO"),
    ("l0_epoch_permits", "crates/victory-gpu/src/shadow.rs", "1685-1687", 3, "PB-18", "(b)", "UNKNOWN",
     "pure-for-test predicate (test name not resolved)", "PARTIAL", "CompletionSafeL", "YES", "NO", "NO", "NO"),
    ("private_whole", "crates/victory-gpu/src/inplace.rs", "737-747", 11, "PB-6", "(b)", "YES",
     "private_whole_over_two_adjacent_private_runs (1574); warp_opens_a_heap_over_two_adjacent_private_runs (1625)",
     "PARTIAL(abstract Alloc vs VirtualQuery)", "pb6_inside_ok/pb6_crossing_refused", "YES", "NO", "NO", "NO"),
    ("write_watch_probe", "crates/victory-gpu/src/inplace.rs", "776-799", 24, "PB-13/16", "(a)", "NA",
     "-", "PARTIAL", "pb13_model_dma_dirty", "YES", "NO", "NO", "NO"),
    ("place_part", "crates/victory-gpu/src/inplace.rs", "120-?", "UNKNOWN", "PB-6", "(a)", "NA",
     "-", "PARTIAL", "pb6_inside_ok/pb6_crossing_refused", "YES", "NO", "NO", "NO"),
]


def prod_level(ev, must_fail):
    if "(d)" in ev:
        return "L5"
    if "(c)" in ev:
        return "L4-code"
    if "(b)" in ev and must_fail == "YES":
        return "L3-code(test mutation, NOT kernel L3)"
    if "(b)" in ev:
        return "L3-code?(must-fail unconfirmed)"
    if "(a)" in ev:
        return "INSPECTED(pre-ladder)"
    return "UNKNOWN"


def emit_prod():
    lines = ["# PRODUCTION COVERAGE @ 9207eb3 (the L5 progress metric: ACTUAL production code covered, NOT theorem count).",
             "# " + CAP,
             "# Code-side levels are NOT the model's kernel L1-L4. (d)=L5, (c)=L4-code(stated alpha),",
             "# (b) w/ must-fail=L3-code(test mutation), (a)=INSPECTED. C1-C4 are the four L5 conditions.",
             "# HEADLINE: production lines covered at L5 = 0; at (c) stated alpha = 0; no refinement proof exists.",
             "name\tfile\tlines\tapprox_lines\trule\tevidence\tmust_fail\ttest\tcorr_match\tmodel_thm\thighest_level\tC1\tC2\tC3\tC4\tL5"]
    agg = {}
    for (nm, f, ln, approx, rule, ev, mf, test, cm, mt, c1, c2, c3, c4) in PROD:
        lvl = prod_level(ev, mf)
        l5 = "ESTABLISHED" if (lvl == "L5" and c1 == c2 == c3 == c4 == "YES") else "NO"
        lines.append("\t".join([nm, f, ln, str(approx), rule, ev, mf, test, cm, mt, lvl, c1, c2, c3, c4, l5]))
        if isinstance(approx, int):
            agg[lvl] = agg.get(lvl, 0) + approx
    lines.append("# AGGREGATE approx production lines by highest code-side level (enumerated functions only):")
    for lvl in sorted(agg):
        lines.append(f"#   {lvl}: {agg[lvl]} lines")
    lines.append("#   L5: 0 lines (no machine-checked refinement of any actual production function)")
    lines.append("#   L4-code (c, stated alpha): 0 lines (no abstraction function defined yet; L5-W2 owes it)")
    lines.append("# NOT ENUMERATED: the rest of the codebase is UNKNOWN (this census inspected the P1/P4/P6 priority")
    lines.append("#   functions in shadow.rs/inplace.rs only). P2 PB-3, P3 PB-4, P5 PB-7/8 Rust sites UNKNOWN (L5-W1 map owes them).")
    OUT_PROD.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return agg


# ---------------------------------------------------------------------------
# OPEN OBLIGATIONS: the eleven impl-not-modeled transitions (b1-b11) and the six
# formal-no-impl items (a1-a6) from the L5-W1 correspondence map. Each is tracked
# INDIVIDUALLY with its own OPEN/UNKNOWN state, NOT a batch to close at once.
# PB-14 is the ONLY item currently being carried to a checked result (the pipeline
# target, in PRODUCTION-COVERAGE.tsv). Sites cited @ 9207eb3 from L5-CORRESPONDENCE-1.
# ---------------------------------------------------------------------------
OBLIGATIONS = [
    # id, direction, description, site@9207eb3, status, priority_bucket, limitation
    ("b1", "impl-not-modeled", "card-only GPU write (shader writes cardMem only; model dmaWrite writes mem AND cardMem)", "shadow.rs card side; land.rs:765; ZeroCopy.lean:191", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("b2", "impl-not-modeled", "conditional landing merge + lost-title-write (PB-12 NOT formalized; held stale overwrites newer title write)", "safecopy.rs:181-235; RING-PUTBACK-1", "OPEN", "P3 PB-12", "I_Lim"),
    ("b3", "impl-not-modeled", "guard-fault blocking titleWrite (fault, wait pull fence, re-apply; model titleWrite instantaneous)", "lowprivate.rs:24-28; watch.rs:7507", "OPEN", "P2 PB-3/4", "I_Lim"),
    ("b4", "impl-not-modeled", "let-go timeout failure/retry edge (model freeHome is total)", "shadow.rs:1737-1742", "OPEN", "P5 PB-7/8", "I_Lim"),
    ("b5", "impl-not-modeled", "slot-gone re-dirty leaves CURRENT submission stale (abandon laid-out copy + re-dirty for next refresh)", "send.rs:944-950; shadow.rs:8488-8494", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("b6", "impl-not-modeled", "epoch admission gate as a transition (optional, default off; model has no admission step)", "shadow.rs:8535", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("b7", "impl-not-modeled", "prompt early-list reordering (own list + own fence + skip; model one ladder per copy)", "shadow.rs:1064-1076; send.rs:909-920", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("b8", "impl-not-modeled", "ring-book LIVE replaces the watch ask (information source differs; model ask reads s.dirty)", "ringbook.rs:564-597; shadow.rs:7898-7916", "OPEN", "P4 PB-15/18", "U_Lim"),
    ("b9", "impl-not-modeled", "replan re-ask (refresh_from_writers; stale-bytes window for one submission, rate unmeasured)", "refresh_from_writers (HACKS1 P0-1)", "UNKNOWN", "P4 PB-15/18", "U_Lim"),
    ("b10", "impl-not-modeled", "placed-home structural coherence (titleWrite card-visible WITHOUT sync; model over-constrains via VisibilityHyp)", "placeonion.rs:1-15; placegarlic.rs:1-14; home.rs:1-9", "OPEN", "P2 PB-3/4", "I_Lim"),
    ("b11", "impl-not-modeled", "dword X->Y->X blindness (changes_only/send_changed; per-page dirty bool cannot express it)", "shadow.rs:1617-1619", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("a1", "formal-no-impl", "atomic sync coherence event (impl is a multi-stage pipeline with different epochs per stage)", "ZeroCopy.lean:204; refresh/take/record/exec", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("a2", "formal-no-impl", "snapCreate at SUBMIT epoch with recheck (impl snapshot at TAKE time, no recheck/refuse+rebuild)", "send.rs:873-890; ZeroCopy.lean:205-208", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("a3", "formal-no-impl", "PreventionMechanism (booked write PREVENTED; impl book counts + gate refuses admission, different mechanism)", "ringbook.rs:315,360; shadow.rs:8535", "OPEN", "P4 PB-15/18", "I_Lim"),
    ("a4", "formal-no-impl", "RelevantDone/TitleKeysReuse (which signal authorizes reuse; level 0 frame token is a clock tick)", "throttle.rs:13; ZeroCopy.lean:1215-1225", "UNKNOWN", "P4 PB-15/18", "U_Lim"),
    ("a5", "formal-no-impl", "assignHome/resolve canonical-home resolver (no per-backing registry; per-range feasibility only)", "ZeroCopy.lean:1263-1343", "OPEN", "P2 PB-3/4", "I_Lim"),
    ("a6", "formal-no-impl", "admission guard in Enabled (model guards only waitSignal; impl epoch gate is an admission guard)", "shadow.rs:8535", "OPEN", "P4 PB-15/18", "I_Lim"),
]
OUT_OBL = HERE / "lean" / "ZeroCopy" / "OPEN-OBLIGATIONS.tsv"


def emit_obligations():
    lines = ["# OPEN OBLIGATIONS (from L5-CORRESPONDENCE-1, L5-W1). Each tracked INDIVIDUALLY, NOT a batch to close.",
             "# " + CAP,
             "# PRIORITY SEQUENCE (user): 1 PB-14 establish the verification PIPELINE; 2 PB-3/PB-4 backing identity +",
             "# generation; 3 PB-12 lost-write prevention using the new production transitions; 4 PB-15/PB-18 admission",
             "# + completion semantics. DO NOT attempt to close all eleven impl-not-modeled transitions simultaneously.",
             "# PB-14 is the ONLY item currently being carried to a checked result (PRODUCTION-COVERAGE.tsv: l0_span_allowed).",
             "# All eleven b-transitions and six a-items below are OPEN/UNKNOWN, NOT established, NOT L5.",
             "id\tdirection\tdescription\tsite@9207eb3\tstatus\tpriority\tcarried_to_checked\tlimitation"]
    for (oid, direction, desc, site, status, prio, lim) in OBLIGATIONS:
        lines.append("\t".join([oid, direction, desc, site, status, prio, "NO", lim]))
    lines.append("# PB-14 (pipeline target, ACTIVE): l0_span_allowed shadow.rs:1370-1372 @9207eb3. Lean architectural spec")
    lines.append("#   over unbounded Nat; Verus owns the u64 machine-overflow refinement of the ACTUAL function. Today (b)")
    lines.append("#   code+exec; target (d) checked refinement. NOT yet L5. The only item being carried to a checked result.")
    lines.append("# COUNT: 11 impl-not-modeled (b1-b11) + 6 formal-no-impl (a1-a6) = 17 open obligations, all NOT established.")
    OUT_OBL.write_text("\n".join(lines) + "\n", encoding="utf-8")


def emit_tsv(recs, violations, controls):
    lines = ["# L5-W3 extended verification census (machine-generated from #print axioms: Audit 84 + Census controls).",
             "# " + CAP,
             "# LEAN/VERUS/PRODUCTION SPLIT (user): Lean = architectural spec over unbounded Nat/int; Verus = the",
             "# machine-integer u64 refinement obligation over the ACTUAL production fn; Production = l0_span_allowed",
             "# @9207eb3 shadow.rs:1370-1372. PB-14 is NOT a Lean gap; do NOT demand a bounded-integer Lean theorem",
             "# as an L5 precondition, and do NOT rewrite Lean into machine integers. The u64 obligation is Verus's.",
             "# POSITIVE CONTROL: the correspondence agent (L5-W1) REFUSED to label its own work L5 (model",
             "# correspondence + code inspection only). The six-level labelling discipline holds; no claim inherits L5.",
             "# machine-integer u64 refinement obligation over the ACTUAL production fn; Production = l0_span_allowed",
             "# @9207eb3 shadow.rs:1370-1372. PB-14 is NOT a Lean gap; do NOT demand a bounded-integer Lean theorem",
             "# as an L5 precondition, and do NOT rewrite Lean into machine integers. The u64 obligation is Verus's.",
             "# POSITIVE CONTROL: the correspondence agent (L5-W1) REFUSED to label its own work L5 (model",
             "# correspondence + code inspection only). The six-level labelling discipline holds; no claim inherits L5.",
             "# class/L1/L2 are MACHINE-CHECKED (axioms + firewall). ladder/l3/corr/evidence/refinement are DOCUMENTED",
             "# judgments backed by proved Lean terms and read-only Rust inspection @ 9207eb3. L5/L6 OPEN for every row.",
             "# evidence: (a) inspection (b) executable assertion (c) model correspondence (d) machine-checked refinement.",
             "# Only (d) is L5; a matching function name or a Lean re-implementation is NEVER L5.",
             "name\tclass\tL1\tL2\tlabel\trule\tkind\tladder\tl3\twitness\tcounterexample\taxioms\tcorr\tcorr_match\tevidence\tmust_fail\tL5\tC1\tC2\tC3\tC4\trefinement\tlimitation\tnote"]
    for r in recs:
        lines.append("\t".join([r["name"], r["cls"], r["L1"], r["L2"], r["label"], r["rule"], r["kind"],
                                r["ladder"], r["l3"], r["witness"], r["counterexample"], r["axioms"],
                                r["corr"], r["corr_match"], r["evidence"], r["must_fail"], r["l5"],
                                r["c1"], r["c2"], r["c3"], r["c4"], r["refinement"], r["limitation"], r["note"]]))
    lines.append("# CONTROL FLAGS (expected, prove the census can fail): " + ("; ".join(controls) or "none"))
    lines.append("# UNEXPECTED VIOLATIONS: " + ("; ".join(violations) or "none"))
    OUT_TSV.write_text("\n".join(lines) + "\n", encoding="utf-8")


SELFTESTS = {
    "sorry": ("ZeroCopy.pb18_visibility", {"propext", "sorryAx"}, "a proved PB theorem resting on sorryAx"),
    "l5-name": ("ZeroCopy.pb6_inside_ok", None, "L5 ESTABLISHED on evidence (a) name match"),
    "l5-c3": ("ZeroCopy.Census.stub_l5_missing_c3_flag", None, "L5 ESTABLISHED with C3=NO"),
    "reimpl": ("ZeroCopy.Census.stub_reimpl_equiv", None, "(c) re-implementation claiming L5 ESTABLISHED"),
    "mustfail": ("ZeroCopy.Census.stub_test_no_negative", None, "(b) assertion with must_fail=YES injected (should NOT flag)"),
    "vacuous": ("ZeroCopy.pb6_inside_ok", None, "a safety spec marked VACUOUS but claimed as a result"),
    "hlim-correct": ("ZeroCopy.pb18_sound", {"propext", "pb13_h_lim"}, "a correctness theorem resting on pb13_h_lim"),
    "canary-missing": ("ZeroCopy.Census.stub_open", None, "remove the stub_open canary (control cannot fire)"),
}


def apply_selftest(rows, recs, mode):
    if mode not in SELFTESTS:
        print(f"unknown selftest mode {mode}; modes: {','.join(SELFTESTS)}")
        return 2
    name, axs, desc = SELFTESTS[mode]
    print(f"SELFTEST[{mode}]: inject {desc}")
    if mode == "sorry" or mode == "hlim-correct":
        rows[name] = axs
        return None  # rebuild from rows
    if mode == "canary-missing":
        rows.pop(name, None)
        return None
    # mutate the built record's annotation fields
    for r in recs:
        if r["name"] == name:
            if mode == "l5-name":
                r["l5"] = "ESTABLISHED"; r["evidence"] = "(a)"
            elif mode == "l5-c3":
                r["l5"] = "ESTABLISHED"; r["c3"] = "NO"; r["evidence"] = "(d)"
            elif mode == "reimpl":
                r["l5"] = "ESTABLISHED"; r["evidence"] = "(c)"; r["c1"] = "NO"
            elif mode == "mustfail":
                r["must_fail"] = "YES"  # removes the expected flag -> canary-not-flagged violation
            elif mode == "vacuous":
                r["l3"] = "VACUOUS"
    return recs


def main():
    modes = [a for a in sys.argv[1:] if a.startswith("--selftest")]
    selftest = None
    if "--selftest" in sys.argv:
        i = sys.argv.index("--selftest")
        selftest = sys.argv[i + 1] if i + 1 < len(sys.argv) else "sorry"
    rows = parse(AUDIT_RAW.read_text(encoding="utf-8"))
    rows.update(parse(CENSUS_RAW.read_text(encoding="utf-8")))
    n_audit = len(parse(AUDIT_RAW.read_text(encoding="utf-8")))
    recs = build(rows)
    if selftest:
        res = apply_selftest(rows, recs, selftest)
        if res is None:
            recs = build(rows)
        else:
            recs = res
    violations, controls = flags(recs)
    emit_tsv(recs, violations, controls)
    agg = emit_prod()
    emit_obligations()
    n_std = sum(1 for r in recs if r["cls"] == "STANDARD")
    n_hlim = sum(1 for r in recs if r["cls"] == "H_LIM")
    n_open = sum(1 for r in recs if r["cls"] == "OPEN")
    print(f"census: {len(recs)} declarations (Audit core {n_audit} + Census controls/evidence) | STANDARD={n_std} H_LIM={n_hlim} OPEN={n_open}")
    print("CONTROL FLAGS (expected, prove the census can fail):")
    for c in controls:
        print("  [control] " + c)
    print("PRODUCTION COVERAGE headline (approx lines, enumerated functions):")
    for lvl in sorted(agg):
        print(f"  {lvl}: {agg[lvl]} lines")
    print("  L5: 0 lines | L4-code (stated alpha): 0 lines | NO refinement proof exists")
    n_b = sum(1 for o in OBLIGATIONS if o[0].startswith("b"))
    n_a = sum(1 for o in OBLIGATIONS if o[0].startswith("a"))
    print(f"OPEN OBLIGATIONS: {n_b} impl-not-modeled (b1-b{n_b}) + {n_a} formal-no-impl (a1-a{n_a}), each OPEN/UNKNOWN,")
    print("  tracked individually (NOT a batch). PB-14 is the ONLY item being carried to a checked result (pipeline).")
    print("  PB-14 split: Lean architectural spec over unbounded Nat; Verus owns the u64 refinement of the ACTUAL fn.")
    if violations:
        print("UNEXPECTED VIOLATIONS (census FAILS):")
        for v in violations:
            print("  [VIOLATION] " + v)
        print("wrote " + str(OUT_TSV))
        return 2
    print("no unexpected violations; every proved PB theorem is STANDARD; all six canaries flagged.")
    print("wrote " + str(OUT_TSV) + ", " + str(OUT_PROD) + " and " + str(OUT_OBL))
    return 0


if __name__ == "__main__":
    sys.exit(main())
