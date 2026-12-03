# L5-CENSUS-1: the extended verification census (L5-W3 handback, 2026-12-02)

Implementation sub-agent handback. Workspace: own Lean copy `lean-l5-w3` (edited only
here). The core `ZeroCopy.lean` / `Audit.lean` in this copy are byte-identical to `W\lean`
(verified by diff) and were treated READ-ONLY. The code baseline
`mangrove-zero-copy-audit`, branch `codex/zero-copy-l0-span-audit`, commit **9207eb3**
(`9207eb32a06b1170ff654f46010928ce0d2e6acf`), worktree CLEAN, was read-only: no Rust
changed, no production behavior modified. No game launch, no run, no cargo, no push,
no subagents, no background loop, no timer.

> **VERIFICATION CAP (prominent, repeated in both TSVs): this formalization establishes
> AT MOST L1-L4. L5 (implementation refinement) and L6 (hardware canaries) are NOT
> established and are reported OPEN, never implied. Passing L1-L4 is a meaningful
> achievement but is NOT a verified implementation.**

> **L5 METRIC (user, 2026-12-02): L5 progress is NOT measured by theorem count. It is
> measured by the AMOUNT OF ACTUAL PRODUCTION CODE whose correctness has been established.
> Headline today: production lines covered at L5 = 0. No machine-checked refinement of any
> actual production function exists. The 84-result theorem census is the L1-L2 record of
> the MODEL, not the L5 progress metric.**

## 0. Deliverables (paths, all under `lean-l5-w3` unless noted)
- `lean/ZeroCopy/Census.lean` (module `ZeroCopy.Census`, checked by `lake env lean`): the
  firewall enforcement over every proved core result, L3 evidence packaged from the CURRENT
  core's ladder witnesses, and the SIX canary controls. Builds on the prior census writer's
  patterns (classes, firewall, L3Evidence, canaries); does not duplicate the 71-row inventory.
- `lean/ZeroCopy/L5-CENSUS.tsv`: the extended theorem census, 95 rows (84 core Audit results
  + 11 Census terms: 3 L3 evidence + 8 canary/control declarations). Machine-generated.
- `lean/ZeroCopy/PRODUCTION-COVERAGE.tsv`: the L5 progress metric, 10 actual production
  functions @ 9207eb3 with evidence kind, must-fail test, correspondence, code-side level,
  C1-C4 and L5. Machine-generated.
- `lean/ZeroCopy/OPEN-OBLIGATIONS.tsv`: the 11 impl-not-modeled transitions (b1-b11) + 6
  formal-no-impl items (a1-a6) from the L5-W1 correspondence map, each tracked INDIVIDUALLY
  with OPEN/UNKNOWN status, NOT a batch. PB-14 is the only item being carried to a checked
  result. Machine-generated.
- `census.py` (stdlib only, `python -I`): the generator/checker. Extends the prior
  `lean-w3/census.py`. Enforces the consistency rules and the six canary expectations, with
  eight must-fail selftests so the census itself can fail.
- `lean/ZeroCopy/audit-axioms.raw.txt` (captured 84-result `#print axioms`),
  `census-axioms.raw.txt` (captured Census output),
  `census-firewall-control.lean` / `census-firewall-control.txt` (captured must-fail run).
- This note: `W\L5-CENSUS-1.md`.

## 1. CHECK IT (machine-checked, not claimed; exact commands and exit status)
Toolchain elan `leanprover/lean4:v4.36.0`. lean/lake are under `$HOME/.elan/bin`, NOT on the
default Bash PATH (the gotcha that silently no-ops a check). Every command below was run.

```
cd lean-l5-w3
export PATH="$HOME/.elan/bin:$PATH"
lake build                                   # exit 0 (2 intentional sorry warnings, ZeroCopy.lean 1204/1253)
lake env lean Audit.lean                     # exit 0, 84 printed results
lake env lean lean/ZeroCopy/Census.lean      # exit 0, no errors
lake env lean lean/ZeroCopy/census-firewall-control.lean   # exit 1 (MUST FAIL: firewall catches stub_open/stub_hlim)
python -I census.py                          # exit 0 (clean census, all six canaries flagged, no violations)
python -I census.py --selftest sorry         # exit 2
python -I census.py --selftest l5-name       # exit 2
python -I census.py --selftest l5-c3         # exit 2
python -I census.py --selftest reimpl        # exit 2
python -I census.py --selftest mustfail      # exit 2
python -I census.py --selftest vacuous       # exit 2
python -I census.py --selftest hlim-correct  # exit 2
python -I census.py --selftest canary-missing# exit 2
```

Independent reproduction of the core census (CODE, not taken on trust):
`lake env lean Audit.lean` exit 0, **84** results. `sorryAx` appears ONLY in
`conjecture_pb18c_coverage_to_prevention` and `conjecture_relevant_done`. `pb13_h_lim`
appears ONLY in itself (`[propext, pb13_h_lim]`). Every other result depends only on
`propext` / `Classical.choice` / `Quot.sound` (or none). The Census firewall
`#assert_standard_list` ENFORCES this over all 81 proved results: a non-standard dependency
is a compile error, not a printed note. The captured control run proves the firewall can
fail: `FIREWALL: 'ZeroCopy.Census.stub_open' depends on non-standard axioms [sorryAx]` and
`FIREWALL: 'ZeroCopy.Census.stub_hlim' depends on non-standard axioms [ZeroCopy.pb13_h_lim]`,
exit 1.

Clean census summary: 95 declarations, STANDARD=90, H_LIM=2 (`pb13_h_lim`, `stub_hlim`),
OPEN=3 (the two core conjectures, `stub_open`). UNEXPECTED VIOLATIONS: none.

## 2. The four evidence kinds (defined and applied, never conflated)
- **(a) CODE INSPECTION**: a human/agent read the Rust and believes it matches. Applied:
  the PB-6 / PB-13 / PB-18 theorem rows cite inspected Rust sites (`inplace.rs`, `shadow.rs`
  @ 9207eb3) at corr_match PARTIAL. This is belief, not a proof about the code.
- **(b) EXECUTABLE ASSERTION**: a test/canary runs and checks the property. Applied: the
  production functions `l0_span_allowed`, `l0_run_allowed`, `private_whole` have named lib
  tests WITH must-fail cases; `range_is_gpu_readonly`, `l0_epoch_permits` have tests whose
  must-fail status is UNKNOWN (not resolved here). The census records `must_fail` per row.
- **(c) MODEL CORRESPONDENCE**: an abstraction function maps concrete state to abstract state
  and the mapping is STATED. **A Lean re-implementation of a Rust predicate plus an
  equivalence proof is (c), NEVER (d).** Applied: NO production function has (c) yet, because
  no abstraction function (alpha) has been defined (L5-W2 owes it). The canary
  `stub_reimpl_equiv` is exactly this trap and is classified (c).
- **(d) MACHINE-CHECKED IMPLEMENTATION REFINEMENT**: a proof, checked by the Lean kernel OR
  an SMT-backed Rust verifier run against the ACTUAL production function (e.g. Verus inline
  annotations), that the concrete operation preserves the abstract invariant. Only (d) is L5,
  and it must name the checked theorem and the concrete operation. **Tool-agnostic per the
  user's Verus direction: a tool that verifies the actual Rust inline is (d), not (c); a
  separate hand-written Lean mirror is (c).** Applied: NONE. No (d) exists for any row.

HARD RULE enforced by `census.py`: NO result receives L5 merely because a matching function
exists. (a), (b), (c) are NOT L5. `L5=ESTABLISHED` requires evidence (d) AND all four
conditions C1-C4 YES. The selftests `l5-name` (L5 on (a)) and `reimpl` (L5 on (c)) both fire
(exit 2), proving the refusal is load-bearing.

## 3. The four L5 conditions (user; checked per claim)
- **C1** targets an ACTUAL PRODUCTION FUNCTION, not a manually rewritten equivalent.
- **C2** the concrete-Rust-to-Lean-state relationship is EXPLICIT (abstraction function).
- **C3** a DELIBERATELY BROKEN implementation FAILS verification (must-fail mutant).
- **C4** every EXTERNAL ASSUMPTION is documented and audited.
A claim failing any one is NOT L5, whatever it is called. The census carries C1-C4 columns.
For every production function today: C1=YES (it is the actual function), C2=NO (no alpha),
C3=NO (no refinement mutant), C4=NO (no audited refinement assumptions) -> L5=NO. The
canary `stub_l5_missing_c3_flag` asserts C1/C2/C4 and (d) but C3=NO, and the census REFUSES
L5 (selftest `l5-c3` fires). The canary `stub_reimpl_equiv` fails C1 (re-implementation).

## 4. Canary controls (six stubs; NOT part of the shipped model; each MUST be flagged)
Each stub is deliberately defective in ONE dimension. The census classifies it as designed;
if it did not, the census would FAIL (the `canary-missing` and per-canary expectations).

| stub | defect | census classification (CODE, captured) |
|---|---|---|
| S1 `stub_reimpl_equiv` | Lean mirror of `l0_span_allowed` + equivalence to an abstract spec; matching production NAME, no proof about actual Rust | evidence **(c)**, C1 **NO**, L5 **REFUSED**. STANDARD axioms (propext), so L1/L2 pass: the defect is NOT axioms, it is the re-implementation trap |
| S2 `stub_test_positive` / `stub_test_no_negative` | executable assertion that passes, NO must-fail case (predicate `n=n` cannot fail; no-negative PROVED) | evidence **(b)**, must_fail **NO**, flagged "executable assertion WITHOUT a negative control" |
| S3 `stub_open` | `sorry` stub | class **OPEN** (sorryAx), L1 NO(sorry), never proved |
| S4 `stub_hlim` | rests on `pb13_h_lim`, CLAIMS a correctness result | class **H_LIM**, flagged for claiming correctness on the hardware axiom; firewall MUST fail (captured) |
| S5 `stub_vacuous` / `stub_vacuous_flag` | bad execution `False` by type; kernel-valid STANDARD "safety" theorem | L3 **VACUOUS**, flagged, not counted; vacuity PROVED (`stub_vacuous_flag : ¬ ∃ l, VacuousBadL l`) |
| S6 `stub_l5_missing_c3_flag` | L5 claim with C1/C2/C4+(d) asserted but C3 missing | C3 **NO**, L5 **REFUSED** |

All six flagged in the clean run (exit 0). The firewall must-fail (S3/S4) is captured in
`census-firewall-control.txt` (exit 1). The vacuity (S5) and no-negative (S2) are PROVED Lean
terms, not assertions. The (c)-refusal (S1) and C3-refusal (S6) are enforced by `census.py`
with must-fail selftests.

## 5. The extended theorem census (L1-L2 record of the MODEL; full table in L5-CENSUS.tsv)
95 rows. Columns: name, class, L1, L2, label, rule, kind, ladder (L4 cap), l3, witness,
counterexample, axioms, corr (file:line@9207eb3 or UNKNOWN), corr_match
(EXACT/PARTIAL/ABSENT/UNKNOWN), evidence (a/b/c/d/NONE), must_fail, L5, C1-C4, refinement,
limitation (H_Lim/I_Lim/U_Lim), note.

- **L1/L2** are MACHINE-CHECKED (kernel acceptance + the axiom firewall). Every proved PB
  theorem is STANDARD. The single H_Lim axiom is `pb13_h_lim`; the two OPEN conjectures are
  `conjecture_pb18c_coverage_to_prevention` and `conjecture_relevant_done` (U_Lim, sorry).
- **L3 both-witnesses**: the `l3` column is NONVACUOUS / VACUOUS / CONSTRUCTION / NA, with
  named `witness` (reachable positive, constructible from init, guards satisfied) and
  `counterexample` (well-formed violator). The CONTRACT predicate `ContractAccepts` has
  witness `ladderA_accepts` and counterexample `ladderC_rejected` (C has correct bytes but
  illegal ordering). `CompletionSafeL` and `VisibilityHyp` likewise (packaged as proved
  `contract_l3` / `completion_safe_l3` / `visibility_l3`). CONSTRUCTION rows (pb2/pb19/pb4_gen)
  are structural identities true by design, NOT counted as contingent safety results. The
  only VACUOUS row is the deliberate canary S5.
- **L4** is the documented PB-rule correspondence (the model represents the guarantee). The
  legacy PB-18 byte-layer theorems are kept and restated with the coherence hypothesis, but
  each note marks them "legacy byte layer; the CONTRACT is ContractAccepts on the Ladder".
  Byte equality is NOT the contract and can never substitute for ordering.
- **L5 / L6**: NOT_ESTABLISHED for every row. No (d) refinement, no hardware canary run here.
- **Correspondence**: cited where inspected read-only @ 9207eb3 (PB-6 -> `inplace.rs:737-747,120`;
  PB-13 -> `inplace.rs:776-799`; PB-18 -> `shadow.rs:1663-1687` + `host/send.rs`), all PARTIAL
  (no alpha yet). Model-internal lemmas (run_append, deliveredL_eq, upd_same, ...) are ABSENT
  (no Rust counterpart intended). PB-1/2/3/4/7/8/11/22 Rust sites: this census inspected only
  the priority functions; the L5-W1 map (landed, `L5-CORRESPONDENCE-1.md`) gives PB-3 PARTIAL,
  PB-4 PARTIAL/UNKNOWN, PB-7/8 PARTIAL, PB-18 enforcement ABSENT. PB-14 code<->contract EXACT.

## 6. PRODUCTION COVERAGE (the L5 progress metric; full table in PRODUCTION-COVERAGE.tsv)
Actual production functions @ 9207eb3, read-only inspection. Code-side levels are NOT the
model's kernel L1-L4: (d)=L5, (c)=L4-code (stated alpha), (b) with must-fail=L3-code (test
mutation), (a)=INSPECTED (pre-ladder).

| function | file:lines @9207eb3 | approx lines | rule | evidence | must-fail | highest code-side level | L5 |
|---|---|---|---|---|---|---|---|
| l0_span_allowed | shadow.rs:1370-1372 | 3 | PB-14 | (b) | YES | L3-code | NO |
| try_open_low_l0_dma | shadow.rs:1359-1368 | 10 | PB-14/15 | (a) | NA | INSPECTED | NO |
| l0_run_allowed | shadow.rs:1625-1646 | 22 | PB-15 | (b) | YES | L3-code | NO |
| range_is_gpu_readonly | shadow.rs:1694-1705 | 12 | PB-15 | (b) | UNKNOWN | L3-code? | NO |
| buffer_has_gpu_ro | shadow.rs:1711-1713 | 3 | PB-15 | (a) | NA | INSPECTED | NO |
| l0_epoch_class | shadow.rs:1663-1670 | 8 | PB-18 | (a) | NA | INSPECTED | NO |
| l0_epoch_permits | shadow.rs:1685-1687 | 3 | PB-18 | (b) | UNKNOWN | L3-code? | NO |
| private_whole | inplace.rs:737-747 | 11 | PB-6 | (b) | YES | L3-code | NO |
| write_watch_probe | inplace.rs:776-799 | 24 | PB-13/16 | (a) | NA | INSPECTED | NO |
| place_part | inplace.rs:120-? | UNKNOWN | PB-6 | (a) | NA | INSPECTED | NO |

**Headline (approx production lines, enumerated functions only):**
- **L5 (d, machine-checked refinement): 0 lines.**
- **L4-code (c, stated alpha): 0 lines** (no abstraction function defined yet; L5-W2 owes it).
- L3-code (b with confirmed must-fail): 36 lines (l0_span_allowed 3, l0_run_allowed 22, private_whole 11).
- L3-code? (b, must-fail unconfirmed): 15 lines (range_is_gpu_readonly 12, l0_epoch_permits 3).
- INSPECTED (a): 45 lines (+ place_part UNKNOWN).
- NOT ENUMERATED: the rest of the codebase is UNKNOWN. P2 PB-3, P3 PB-4, P5 PB-7/8 Rust sites
  UNKNOWN (L5-W1 map owes them).

The first concrete target `fn l0_span_allowed` (shadow.rs:1370 @ 9207eb3) is
`len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))`. It has a
must-fail lib test (`l0_dma_refuses_spans_outside_the_32_bit_reservation`, shadow.rs:13147:
accepts exclusive end exactly 4 GiB, refuses crossing, overflow, and below-min). That is
evidence (b). It is NOT L5: no alpha, no refinement proof, no refinement mutant.

## 6b. Open obligations, priority sequence, and the reporting-standard positive control
**Priority sequence (user):** 1. PB-14, establish the verification PIPELINE; 2. PB-3/PB-4,
backing identity and generation management; 3. PB-12, formalize lost-write prevention using
the newly identified production transitions; 4. PB-15/PB-18, connect admission and completion
semantics to production. **Scope limit:** DO NOT attempt to close all eleven impl-not-modeled
transitions simultaneously. They are OPEN OBLIGATIONS tracked individually with their own
state, not a batch.

`OPEN-OBLIGATIONS.tsv` lists all 17 (11 impl-not-modeled b1-b11 + 6 formal-no-impl a1-a6),
each OPEN/UNKNOWN, `carried_to_checked=NO`, cited @ 9207eb3 from L5-CORRESPONDENCE-1. The
eleven dangerous impl-not-modeled transitions (an unmodeled writer or edge can falsify a
refinement): b1 card-only GPU write; b2 conditional merge / lost-title-write (PB-12 not
formalized); b3 guard-fault blocking titleWrite; b4 let-go timeout retry; b5 slot-gone re-dirty
leaving the CURRENT submission stale; b6 epoch admission gate; b7 prompt early-list reorder;
b8 ring-book live ask source; b9 replan re-ask (UNKNOWN, rate unmeasured); b10 placed-home
structural coherence; b11 dword X->Y->X blindness. **PB-14 is the ONLY item currently being
carried to a checked result** (the pipeline target, `l0_span_allowed` in PRODUCTION-COVERAGE).

**Metric scale (user reminder):** L5 progress = amount of ACTUAL PRODUCTION CODE whose
correctness is established (functions, file:line ranges @ 9207eb3), not theorem count. The
PB-14 candidate is a ~3-line pure predicate (`l0_span_allowed`, shadow.rs:1370-1372) plus its
~10-line caller guard (`try_open_low_l0_dma`, shadow.rs:1359-1368). Even a full checked
refinement of it elevates only those few lines; the eleven open obligations are NOT established.
Reported at that scale honestly: L5 = 0 production lines today.

**POSITIVE CONTROL on the reporting standard itself (user):** the correspondence agent
(L5-W1, `L5-CORRESPONDENCE-1.md`) correctly **REFUSED to label its own work L5**; it reported
MODEL CORRESPONDENCE + CODE INSPECTION only ("NO L5 ... established anywhere here"; "A matching
function name is NOT L5"). That is evidence the six-level standard is functioning, recorded
here as a canary that the labelling discipline holds. **No later claim may inherit L5 by
association.** The census checker emits this as a control flag on every clean run.

## 7. Findings the integrator must reconcile (CODE / CODE-inspection, honest gaps)
1. **The prior `lean-w3/lean/ZeroCopy/Limits.lean` does NOT compile against the revised core.**
   Its `pb18_l3_completion_safe` witness (`orderBoundTrace`, `by simp [CompletionSafe, ...]`)
   no longer closes: F5 changed `CompletionSafe` to also forbid a done signal before the read,
   so the proof falls back to `sorryAx` and the firewall rejects it (captured: exit 1,
   `FIREWALL ... [sorryAx]`). This census therefore packages L3 evidence from the CURRENT
   core's own proved ladder witnesses (ladderA/ladderC/ladderStale), correct under the revised
   predicates. The prior file's repair belongs to the integrator; it is reported, not copied.
2. **PB-14: the Lean / Verus / Production split (user correction; NOT a Lean gap).** The 84
   core results contain no named `pb14_*` theorem, and the model's `spanValid` is PB-6
   (one-allocation containment), a different predicate. This is **NOT a blocker demanding a
   bounded-integer Lean theorem**. Unbounded Nat expresses the ARCHITECTURAL bound perfectly
   well (`len >= 16 MiB AND start + len <= 2^32`, no overflow as a mathematical consequence over
   the integers). What Nat does not inherently capture is MACHINE-INTEGER u64 OVERFLOW, and
   that is the VERUS side of the split:
   - **Lean** = architectural specification over unbounded Nat/int.
   - **Verus** = refinement obligation, machine-integer u64 semantics, proving the concrete
     implementation refines the mathematical spec.
   - **Production** = the ACTUAL `fn l0_span_allowed` @ 9207eb3, shadow.rs:1370-1372.
   The production code matches the PB-14 CONTRACT text **EXACTLY** (code<->contract, confirmed
   by L5-W1 and by my read-only inspection: `checked_add` no overflow, `end <= (1<<32)`
   inclusive, exact-4GiB exclusive end passes, crossing/overflow/short refused). The intended
   L5 evidence is a CHECKED REFINEMENT OF THE PRODUCTION FUNCTION (Verus or equivalent that
   verifies the actual Rust inline), with the Lean spec staying unbounded. The census does NOT
   demand a bounded-integer Lean theorem as an L5 precondition, and a later reader must NOT
   "fix" Lean by rewriting it into machine integers. PB-15 (`l0_run_allowed`) is PARTIAL
   (the PB-18-legal conjunct is not enforced by default); its architectural spec is likewise
   expressible over Nat, with the refinement obligation open.
3. **The contract PB-14 "CODE gap" note is STALE at 9207eb3.** `docs/contracts/zero-copy.md`
   PB-14 says "CODE gap: try_open_low_l0_dma checks only start < 4GiB (shadow.rs:1361)". At
   9207eb3 the code checks the WHOLE span via `l0_span_allowed` (start+len <= 4 GiB, no
   overflow, len >= 16 MiB); the gap was closed by the contributor audit commit. The contract
   text was NOT modified (read-only baseline); the discrepancy is recorded here for the owner.
4. **The PB-18 Rust gate is a narrow optional subset of the model.** `l0_epoch_class`
   (VICTORY_L0_EPOCH_CLASS, default off) + `l0_epoch_permits stable = stable` admit only
   declared-immutable L0 sends; the model's `ContractAccepts` states the general ordering
   guarantee. corr_match PARTIAL, not EXACT. The epoch gate covers only L0 sends and production
   declares zero immutable sources (L5-BRIDGE-PLAN gap 1), so the model is broader than the code.

## 8. What I could NOT resolve (explicit UNKNOWN)
- Rust sites for PB-1, PB-2, PB-3, PB-4, PB-7, PB-8, PB-11, PB-22: this census inspected only
  the P1/P4/P6 priority functions (shadow.rs/inplace.rs). The L5-W1 correspondence map
  (`L5-CORRESPONDENCE-1.md`, landed) is the authoritative source: PB-3 PARTIAL (no canonical
  home registry), PB-4 PARTIAL/UNKNOWN (no explicit generation counter), PB-7/8 PARTIAL
  (mapping_done referent UNKNOWN), PB-18 enforcement ABSENT. The 17 open obligations
  (b1-b11, a1-a6) are tracked individually in OPEN-OBLIGATIONS.tsv, all NOT established.
- W1's unresolved UNKNOWNs (never guessed, carried here): the guest GPU-fence signal site
  (GX-A12), PB-4 explicit generation, PB-8 `mapping_done` referent, the ring book's third
  release site, the relevant-done signal, full ring-book coverage, and the refresh-pipeline
  per-stage epoch composition.
- must-fail status of `range_is_gpu_readonly_reads_the_titles_protection` and the
  `l0_epoch_permits` test (test body not read): must_fail UNKNOWN.
- `place_part` end line / line count: UNKNOWN (start 120 cited only).
- No abstraction function (alpha) exists for any production function: (c) NOT established
  anywhere; L5-W2 owes it. No (d) refinement exists: L5 = 0 lines.
- The two core conjectures (ring-book coverage to prevention; which done signal authorizes
  reuse) remain U_Lim OPEN (sorry), never claimed proved.
- L6 hardware canaries: not run here. PB-13's hardware fact is MEASURED on the card OUTSIDE
  this work (cited from the contract); the contributor live-read test is L6 INPUT, not L6
  established by this census.

## 9. Limitations, labelled (HARD rule)
- **H_Lim** (single, isolated): `pb13_h_lim`, GPU DMA writes bypass the CPU dirty bit.
  MEASURED on the card externally. No proved theorem depends on it (firewall-enforced). The
  canary S4 demonstrates a correctness claim resting on it is caught and flagged.
- **I_Lim**: the prevention mechanism (`PreventionMechanism`, coverage_to_prevention) is a
  dischargeable hypothesis, implementation-relative, not a hardware impossibility. The L5
  refinement gap is I_Lim/U_Lim: a different implementation/proof could close it at a cost.
  The canary refusals (S1 re-implementation, S6 missing C3) are I_Lim claim defects.
- **U_Lim**: the two OPEN conjectures; the L5 refinement obligation for every production
  function (not yet established, not declared impossible).
- Nothing here is declared hardware-impossible except the single labelled H_Lim axiom.
  L5/L6 are OPEN, never implied by a green `lake build`.

## 10. Sources used (named per the brief)
- graphify-notes: queried for the census / refinement / evidence-kinds topic (located
  LEAN-FORMALIZATION-1, the board MAX-LEAN lines, CARD-CANARY-1).
- `W\lean\ZeroCopy.lean` / `Audit.lean` (this copy, READ-ONLY, diff-verified identical): the
  model and the 84-result audit; the Ladder section (727-961), PB-6 (1345-1382), legacy
  PB-18 (420-491) read for the correspondence and L3 mapping.
- `W\LEAN-LIMITS-1.md` + `lean-w3\lean\ZeroCopy\Limits.lean` / `LIMITS-CENSUS.tsv` / `census.py`:
  the prior census layer this extends (classes, firewall, L3Evidence, canaries, annotations).
- `W\LEAN-VERIFICATION-LEVELS-1.md` (six levels, both-witnesses rule),
  `W\LEAN-CORE-REVISION-2.md` (F1..F8 fixes, theorem inventory, level table),
  `W\LEAN-REFUTE-USER-1.md` (eight modelling defects, all L3/L4, none hardware),
  `W\L5-BRIDGE-PLAN-1.md` (the bridge, four L5 conditions, baseline, priority order).
- `W\L5-CORRESPONDENCE-1.md` (L5-W1 handback): the model->Rust map @ 9207eb3, the eleven
  impl-not-modeled transitions (b1-b11) and six formal-no-impl items (a1-a6) with file:line,
  the three confirmed gaps, the PB-14 Verus milestone proposal and its four must-fail mutants,
  the UNKNOWN list, and the explicit refusal to label its own work L5 (the positive control).
- `W\docs\contracts\zero-copy.md` (PB-1..22; PB-13 H_Lim; PB-14 whole-span; PB-18 ordering).
- `mangrove-zero-copy-audit` @ 9207eb3 (READ-ONLY): `crates/victory-gpu/src/shadow.rs`
  (l0_span_allowed 1370, try_open_low_l0_dma 1359, l0_run_allowed 1625, l0_epoch_class 1663,
  l0_epoch_permits 1685, range_is_gpu_readonly 1694, buffer_has_gpu_ro 1711, tests 13147+),
  `crates/victory-gpu/src/inplace.rs` (private_whole 737, write_watch_probe 776, place_part 120,
  tests 1574/1625). Located by direct read-only inspection.
- graphify-code: not needed for the Lean proofs (this models the contract text and proof
  state, not a Rust body); the Rust sites were located by direct inspection of the named files.
- Kit (GDKX): SILENT on the host behaviours modelled; no kit text reproduced. Exa: not needed
  (every claim is machine-checked here, CODE, or cited from the named notes, MEASURED).
- Mid-turn user updates (2026-12-02), both applied: (1) baseline 9207eb3 (clean), the
  production-code L5 metric, the four L5 conditions, the re-implementation and missing-C3
  canaries, the P1-P6 priority order, and the Verus direction ((d) is tool-agnostic against
  the actual Rust). (2) The PB-14 correction (unbounded Nat is the correct architectural Lean
  spec; machine-integer u64 overflow is the Verus refinement obligation; NOT a Lean gap or
  blocker; do not rewrite Lean into machine integers), the priority sequence + scope limit
  (eleven open obligations tracked individually, not a batch; PB-14 the only active pipeline
  target), and the positive control (L5-W1 refused to label its own work L5).
