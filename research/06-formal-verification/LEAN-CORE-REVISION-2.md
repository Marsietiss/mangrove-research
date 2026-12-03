# LEAN-CORE-REVISION-2: the zero-copy core, eight defects answered

Core revision writer handback, 2026-12-02. Formalization only: no game launch, no
game run, no cargo, no push, no subagents, no background loop. Neutral names
("title" = guest program, "card" = GPU, "host" = translation layer). Rule ids
(PB, MEM, WT, CP, GX, LD) are our own contract ids. This note supersedes the
cancelled earlier attempt; it answers the corrected spec F1..F8 plus the two
mid-turn strengthenings (both-witness reachability, L1-L4 levels) and the
contributor hardware evidence (labelled MEASURED, L6 input).

## 0. Check (CHECKED, not claimed)

```
cd W\lean
lake build                  # exit 0
lake env lean Audit.lean    # exit 0
```

Toolchain leanprover/lean4:v4.36.0 (elan). Both commands exit 0. The ONLY warnings
are the two intentional `sorry` conjectures (ZeroCopy.lean lines 1204 and 1253).
No other warnings, no errors. Files owned and edited: `W\lean\ZeroCopy.lean`,
`W\lean\Audit.lean`. The three submodule writers (Ordering / Regression / Limits)
were NOT touched; every existing public core name is kept available.

## 1. Sources used

- graphify-notes (notes graph): topic query for PB-18 / lean / consumption
  ordering; located LEAN-FORMALIZATION-1 sections and the board's MAX-LEAN lines.
- graphify-code (code graph): query for copyExec / copyRecord / signal / epoch;
  confirmed the live-read and fence/signal sites exist (fence.rs, host.rs). The
  formalization models the CONTRACT TEXT, not a code body, so the graph was used
  for orientation only, not as a proof source.
- `W\docs\contracts\zero-copy.md` (PB-1..22, PB-18 REVISED = relevant completion
  signals + actual consumption ordering; ends at PB-22, no PB-23).
- `W\build-zc-public\docs\zero-copy-open-problems.md` (OP-1 consumption ordering).
- `W\LEAN-FORMALIZATION-1.md`, `W\LEAN-SWARM-1.md` (the prior cut and the partition).
- Mid-turn message 1 (spec strengthening): both witnesses, L1-L4 levels, PB-13
  sole H_Lim, explicit correction notice.
- Mid-turn message 2 (contributor hardware test, MEASURED, L6 input): live-read at
  execution; separate CPU-side copy control; optional VICTORY_L0_EPOCH_CLASS check;
  undetermined relevant signal; the separate unconfirmed road-stale observation.
- Exa: not used (the contract text and the model are local; no web fact was needed).
- Kit (GDKX): not re-opened; no kit text reproduced. The contract ids are our own.

## 2. F1..F8 answered, each with a NAMED MUST-FAIL test

Every must-fail test is a checked theorem asserting the bad execution is REJECTED
(or the old form is trivial). A test that cannot fail proves nothing; each negative
witness is well-typed and reachable, and the type does NOT rule it out.

| Defect | Fix in the model | Named MUST-FAIL test | Result |
|---|---|---|---|
| F1 acceptance was byte equality | `ContractAccepts` is an execution-ORDERING predicate on the `Ladder`; byte equality is separate (`BoundaryBytesCorrectL`), `CopyCorrect` kept as a commented alias of `BoundaryBytesCorrect` marked NOT THE CONTRACT | `ladderC_rejected : ¬ ContractAccepts ladderC` while `ladderC_bytes_correct` holds; `bytes_correct_not_contract` | PROVED |
| F2 legal exemplar was premature completion; trace bakes consumption-last | New `Ladder` with INDEPENDENT `tSubmit`/`tConsume`/`tDone` (no ordering in the type); `ordering_from_hypotheses` derives submit<=consume<=done from `OwnershipHyp`+`LifetimeHyp`; A/B re-exhibited genuinely legal, C illegal | `ladderC_no_lifetime : ¬ LifetimeHyp ladderC`; `ladderC_completion_unsafe`; positive `ladderA_accepts`, `ladderB_accepts` | PROVED |
| F3 waitSignal was a no-op | `Enabled`/`enabledB`/`ValidRun`/`stepGuard`: a wait on an unsignaled n is not a valid execution and `stepGuard` returns none | `waitBeforeSignal_invalid : ¬ ValidRun ...`; `waitBeforeSignal_stuck : stepGuard ... = none`; positive `waitAfterSignal_valid` | PROVED |
| F4 visibility was definitional | `State.cardMem` (card-visible) distinct from host `mem`; `copyExec` reads `cardMem`; `sync` is the explicit coherence mechanism; `CoherentSrc`/`VisibilityHyp` are real hypotheses, NOT rfl | `ladderStale_not_visible : ¬ VisibilityHyp ladderStale` (pre-submit write 7 not published, card reads 0); positive `ladderA_visible`, `ladderA_visibility_discharged` | PROVED |
| F5 CompletionSafe forbade writes but not ordering | `CompletionSafe` (legacy) now also forbids any done signal before the read; `CompletionSafeL l := tConsume <= tDone` rejects premature completion with zero writes; old meaning kept as `CompletionSafeNoWrites` | `ladderC_completion_unsafe : ¬ CompletionSafeL ladderC` (C has zero intervening writes); legacy `pb18_canary_unsafe`, `pb18_done_before_read_unsafe` | PROVED |
| F6 snapshot creation not established | `snapCreate src dst` copies host source bytes into the snapshot at submit; `snapCreate_eq`/`snapshot_equals_source_at_creation`; `snapshotTrace` and `ladderSnap` rebuilt on it; `SnapshotCreatedCorrect` relative to the ORIGINAL source | `ladderUncreated_not_correct : ¬ SnapshotCreatedCorrect ladderUncreated bSrc` (zero-initialized backing delivers 0, source holds 3); positive `ladderSnap_created_correct` | PROVED |
| F7 Coverage was an uninterpreted Prop | `BookCoverage` concrete over the ladder (every source write booked); `PreventionMechanism` an explicit DISCHARGEABLE hypothesis (I_Lim) = the enforced strict check; `coverage_to_prevention` PROVED from both; the empirical coverage gap stays a U_Lim sorry | `ladderUnguarded_coverage_gap : ¬ BookCoverage ladderUnguarded []` (a window write not booked is not prevented); positive `ladderGuarded_prevented` | PROVED + OPEN conjecture |
| F8 relevant-done conjecture was vacuous | `RelevantDone` concrete = `CompletionSafeL` AND `TitleKeysReuse` (caused by consumption AND title keys reuse on it); `vacuity_canary` proves the OLD `∃ p:Prop, p` trivial; WHICH signal during gameplay stays a non-trivial U_Lim sorry | `vacuity_canary : ∃ p:Prop, p := ⟨True, trivial⟩` (records why the old form was rejected); positive `ladderA_relevant_done`; `conjecture_relevant_done` conclusion is concrete, not trivially provable | PROVED canary + OPEN conjecture |

## 3. The four property families, kept distinct and named

1. Visibility: `VisibilityHyp`, `ladder_visibility`, `CoherentSrc`, `pb18_visibility`
   (restated with the coherence hypothesis). NOT rfl; stale flight violates it.
2. Race-free outcome: `RaceFreeOutcomeL`, `pb18_iff` (restated), `ladderB` (an
   unordered write before consumption is legal and changes delivered vs recorded).
3. Completion safety: `CompletionSafeL`, `CompletionSafe` (fixed), `CompletionSafeNoWrites`
   (legacy alias), `contract_completion_safe`, `ladderC_completion_unsafe`.
4. Internal correctness: `WindowFrozen`, `pb18_sound`, `SnapshotCreatedCorrect`,
   `ladderSnap_created_correct`, `ladderUncreated_not_correct`.

SEPARATION proved both ways (and a third, ordering vs visibility):
- `bytes_correct_not_contract`: correct bytes does NOT imply acceptance (witness C).
- `contract_not_snapshot`: acceptance does NOT imply SnapshotCorrect (witness B).
- `contract_not_visibility`: ordering acceptance does NOT imply visibility (stale).

## 4. New / restated theorem names and status

PROVED (standard axioms only; see census):
- Ladder core: `ordering_from_hypotheses`, `contract_completion_safe`, `deliveredL_eq`,
  `deliveredL_prefix`, `ladder_visibility`, `ladderA_visibility_discharged`,
  `snapshot_equals_source_at_creation`, `coverage_to_prevention`, `vacuity_canary`.
- Separation: `bytes_correct_not_contract`, `contract_not_snapshot`, `contract_not_visibility`.
- Guards: `enabledB_iff`, `validRun_cons`, `stepGuard_wait_unsignaled`.
- Witnesses / must-fail: `ladderA_wf/valid/accepts/visible/relevant_done`,
  `ladderB_wf/valid/accepts/delivered/recorded/not_snapshot`,
  `ladderC_wf/valid/delivered/recorded/atDone/bytes_correct/rejected/completion_unsafe/no_lifetime`,
  `waitBeforeSignal_wf/invalid/stuck`, `waitAfterSignal_valid`,
  `ladderStale_wf/valid/accepts/delivered/host/not_visible`,
  `ladderSnap_wf/valid/accepts/delivered/source/created_correct`,
  `ladderUncreated_wf/valid/delivered/source/not_correct`,
  `ladderGuarded_prevented`, `ladderUnguarded_coverage_gap`.
- Legacy preserved/restated: `pb18_visibility`, `delivered_eq`, `pb18_iff`,
  `pb18_completion_safe`, `pb18_no_writes`, `pb18_sound`, `pb18_snapshot_correct_of_frozen`,
  `pb18_legal_write_correct`, `pb18_legal_write_not_recorded`, `pb18_regression_counterexample`,
  `pb18_canary_unsafe/fail`, `pb18_done_before_read_unsafe/fail`, `pb18_snapshot_restores`,
  `pb18_snapshot_reference`, `pb18_order_bound_restores`, `pb18_write_breaks`,
  `snapCreate_eq`, `snapCreate_card_eq`.
- Unchanged proved: `pb1`, `pb4_gen`, `pb2`, `pb19`, `pb13_model_dma_dirty`,
  `pb13_dma_not_asked`, `pb3_no_second_home`, `pb11_*`, `pb6_crossing_refused`,
  `pb6_inside_ok`, `pb7_refused/frees/separate_edges`, `pb8_ordered_retirement`,
  `pb22_no_lost_write`.

AXIOM (H_Lim, single, isolated): `pb13_h_lim`. No proved theorem depends on it.

OPEN CONJECTURE (sorryAx, labelled, never claimed proved):
- `conjecture_pb18c_coverage_to_prevention` (U_Lim): the empirical ring-book
  coverage gap. Conclusion is a CONCRETE prevention statement over the ladder;
  not trivially provable (realBook arbitrary, coverage not given).
- `conjecture_relevant_done` (U_Lim): WHICH signal authorizes reuse of a given
  source during gameplay. Conclusion `RelevantDone` is concrete (requires
  consume<=done, not given); not trivially provable. We do NOT invent the answer.

Restated-with-hypothesis note (F4): the legacy general pb18 theorems now take a
`CoherentSrc` hypothesis because visibility is no longer definitional. The names
are kept; the concrete legacy traces discharge coherence by `sync`. This is the
intended consequence of F4, not a regression.

## 5. Axiom census summary (L2, from Audit.lean, 84 printed results)

Distinct axiom tokens across the whole census: `propext`, `Classical.choice`,
`Quot.sound`, `pb13_h_lim`, `sorryAx`.
- Every PROVED result depends only on `propext` / `Classical.choice` / `Quot.sound`
  (the PB-7 group uses classical decidability for `freeHome`), or on none.
- `pb13_h_lim` appears ONLY in itself: `[propext, pb13_h_lim]`. Single H_Lim axiom.
- `sorryAx` appears ONLY in the two conjectures:
  `conjecture_pb18c_coverage_to_prevention : [propext, sorryAx]`,
  `conjecture_relevant_done : [propext, sorryAx]`.
- NO proved result depends on `sorryAx` or on `pb13_h_lim`. No silent sorry.

## 6. Verification level table (this work establishes AT MOST L1-L4)

| Level | Meaning | Established here? |
|---|---|---|
| L1 | Lean kernel acceptance (proof mathematically valid) | YES for every PROVED result; the two conjectures are OPEN (sorry), not L1-proved |
| L2 | Axiom audit (no unauthorized assumptions) | YES (section 5): standard axioms only, single H_Lim, labelled sorry |
| L3 | Vacuity / mutation tests (spec distinguishes correct from incorrect) | YES: every safety result has a reachable positive witness AND a well-formed violator (section 2/7) |
| L4 | Console contract correspondence (model represents the guarantees) | YES at the model level: ContractAccepts encodes revised PB-18 ordering; four families match the contract text |
| L5 | Implementation refinement (the Rust preserves the guarantees) | NO. Not established by this formalization |
| L6 | Hardware canaries (assumptions hold on tested hardware) | NO. The contributor test is L6 INPUT (MEASURED) for the live-read assumption; it does not make this work L6 |

Per-theorem marking: all PROVED results are L1+L2+L3+L4 (model level). The two
`conjecture_*` are U_Lim OPEN (not L1-proved). `pb13_h_lim` is an H_Lim axiom
(MEASURED on the card externally; in-model it is assumed and isolated). NOTHING
here is a verified implementation; do not describe the outcome as one.

## 7. Both-witness reachability (strengthening 1)

The `Ladder` type imposes NO ordering, so illegal executions are expressible. For
each safety/correctness result:
- Positive (legal, REACHABLE from init, guards satisfied): `ladderA_accepts`
  (ContractAccepts), `ladderA_visible` (Visibility), `ladderSnap_created_correct`
  (snapshot), `ladderGuarded_prevented` (mechanism), `ladderA_relevant_done`
  (RelevantDone), `waitAfterSignal_valid` (guard). Each is built from `pre`/`events`
  run from `init`, and `ValidRun` is proved (guards satisfied), not assumed.
- Negative (well-formed counterexample): `ladderC_rejected` (ordering),
  `ladderStale_not_visible` (visibility), `ladderUncreated_not_correct` (snapshot),
  `ladderUnguarded_coverage_gap` (coverage), `waitBeforeSignal_invalid` (guard).
  Each is WF (`LadderWF` proved) and, where relevant, a valid execution; the type
  does NOT rule it out. The failure mode "incorrect impossible by definition" is
  avoided: C is a valid execution with correct bytes that the contract rejects.

## 8. EXPLICIT correction notice (for the public revision)

The earlier `legalWriteTrace` exemplar (LEAN-FORMALIZATION-1, the first revision)
placed the completion boundary (`boundary := [.signal 1, .waitSignal 1]`) BEFORE
the card's consumption, because `CopyTrace` appends `copyExec` AFTER `midAfter`.
Its execution order was Submit -> Write -> Signal -> Wait -> GPU copy: the relevant
completion signal PRECEDED consumption. That is PREMATURE COMPLETION, the exact
hazard PB-18 forbids. The old `pb18_regression_counterexample` only showed the two
BYTE predicates differ; it did NOT exhibit a console-legal execution. The corrected
core keeps `legalWriteTrace` only as a legacy BYTE-LEVEL witness (with a `sync`
added for coherence), documents the ordering defect in comments, and re-exhibits
the genuinely legal execution as `ladderB` (consumption BEFORE done) on the new
`Ladder`. The public revision should carry this correction explicitly rather than
silently replacing the exemplar.

## 9. What I tried and could not break

- Tried to make C pass `ContractAccepts`: it cannot, because `tConsume=3 > tDone=1`
  is a concrete Nat fact (`ladderC_rejected` by decide). Byte equality (`BoundaryBytesCorrectL`,
  `SnapshotCorrectL`) DOES hold for C, so the separation is real, not asserted.
- Tried to make the stale flight visible: `cardMem bSrc = 0` while `mem bSrc = 7`
  after a pre-submit write with no `sync`; `ladderStale_not_visible` reduces to 0=7.
  Adding `sync` (ladderA) discharges it, so the hypothesis does real work.
- Tried to make the uncreated snapshot correct: `deliveredL = 0` vs source 3;
  `ladderUncreated_not_correct` reduces to 0=3. Only `snapCreate` closes it.
- Tried to make the ordering theorem vacuous: `LifetimeHyp` requires a retire
  strictly between consume and done; C has none (`ladderC_no_lifetime`), so the
  premise is not automatically true. `OwnershipHyp` gives submit<=consume; the
  consume<=done half is the non-vacuous content.
- Tried to prove the F7/F8 conjectures trivially: their conclusions are concrete
  ladder statements with an arbitrary book / no ordering given, so `True` does not
  discharge them (unlike the old `∃ p:Prop, p`, which `vacuity_canary` shows IS trivial).
- Could not break the preserved PB-3/6/7/8/11/13/22 results: they are unchanged or
  only gained the new Event cases in the two case-split proofs, and still check.

## 10. Limitations, labelled (HARD rule)

- H_Lim (axiom, single, isolated): `pb13_h_lim`, GPU DMA writes bypass the CPU
  dirty bit. MEASURED on the card. None of F1..F8 establishes a hardware limit.
- I_Lim (dischargeable, NOT impossible): the prevention mechanism
  (`PreventionMechanism`) models the strict VICTORY_L0_EPOCH_CLASS check being
  ENFORCED. MEASURED/CODE input: that check is OPTIONAL, i.e. NOT ENFORCED by
  default, so book coverage alone does NOT prevent reuse. An implementation could
  enforce it at a cost; it is a hypothesis to discharge, never an axiom of impossibility.
- U_Lim (OPEN conjectures, sorry): the empirical ring-book coverage gap (F7) and
  WHICH signal authorizes reuse of a given source during gameplay (F8). Neither is
  trivially provable; neither is declared impossible.
- L5 / L6 NOT established: this formalization does not show the Rust implementation
  preserves the guarantees (L5), nor re-run hardware canaries (L6). The contributor
  hardware test is L6 INPUT corroborating the live-read assumption and the
  completion-before-consumption hazard; the separate CPU-side copy is a CONTROL
  (evidence the snapshot route preserves bytes), not a proof of creation correctness
  (F6 still stands and is modelled).
- Separate observation, kept distinct (U_Lim, UNCONFIRMED): in one session parts of
  the road surface showed stale data; whether an overwrite caused it is UNCONFIRMED.
  Our own confirmed-by-code mechanism is different (a landing writing stale bytes
  back over newer title writes). The two are NOT conflated, and neither is claimed
  to have caused that picture.

Nothing in this formalization is declared hardware-impossible except the single
labelled H_Lim axiom (PB-13), which is MEASURED and isolated.
