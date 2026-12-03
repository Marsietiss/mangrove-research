# L5-BRIDGE-PLAN-1: from the abstract model to the actual Rust (user objective, 2026-12-02)

User: "Next objective: bridge L4 -> L5. Once the current Lean revision passes L1-L4, redirect
the formalization agents toward the actual VIctory codebase. Do not expand the abstract model
without an identified implementation obligation."

## Gate: L1-L4 verified independently by MAX (not taken on the writer's word)
`lake build` exit 0, `lake env lean Audit.lean` exit 0 (PATH needs `$HOME/.elan/bin`; lake/lean
are NOT on the default Bash PATH, which is why the first check attempt silently did nothing).
84 census results. Every proved result depends only on propext / Classical.choice / Quot.sound.
`pb13_h_lim` appears ONLY in itself. `sorryAx` appears ONLY in
`conjecture_pb18c_coverage_to_prevention` and `conjecture_relevant_done`. Two intentional sorry
warnings (ZeroCopy.lean 1204, 1253), no others.

## Code baseline for all L5 work (COMMITTED, user requirement)
The user: make the four uncommitted contributor files part of an identifiable baseline commit,
otherwise different agents could prove refinement against subtly different versions.
DONE. `W\mangrove-zero-copy-audit`, branch `codex/zero-copy-l0-span-audit`, commit
**9207eb32a06b1170ff654f46010928ce0d2e6acf** (short **9207eb3**), worktree CLEAN (0 dirty).
Parent 6c73228. Contents: `l0_span_allowed` + its boundary test, the prompt-canary wording
correction, the missing-heap fallback comment, and the two doc updates. Read-only for the
agents; nothing pushed. The earlier "6c73228 + uncommitted" citation marker is OBSOLETE and
all three L5 agents were steered to 9207eb3.

## Priority order (user, replaces the earlier ordering)
| priority | target | verification objective |
|---|---|---|
| 1 | PB-14 | address arithmetic, overflow and whole-span bounds |
| 2 | PB-3 | unique physical backing ownership |
| 3 | PB-4 | generation invalidation and stale handles |
| 4 | PB-15 | concrete DMA eligibility predicate |
| 5 | PB-7/8 | asynchronous resource lifetime and retirement |
| 6 | PB-18 | source consumption and completion ordering |

P1 target is concrete and committed: `fn l0_span_allowed(start: u64, len: u64) -> bool` in
`crates/victory-gpu/src/shadow.rs`, body
`len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))`,
called from `try_open_low_l0_dma`; boundary test
`l0_dma_refuses_spans_outside_the_32_bit_reservation`.

## The four conditions for the first genuine L5 result (user)
1. The proof targets an ACTUAL PRODUCTION FUNCTION, not a manually rewritten equivalent.
2. The relationship between concrete Rust state and Lean state is EXPLICIT.
3. A DELIBERATELY BROKEN implementation FAILS verification.
4. Every EXTERNAL ASSUMPTION is documented and audited.

Consequence: a Lean re-implementation of the predicate plus an equivalence proof is evidence
kind (c) MODEL CORRESPONDENCE, never (d) machine-checked refinement, and never L5. The census
must be able to check all four conditions per claim and refuse L5 when any is unmet.
Must-fail mutants for `l0_span_allowed`: the old open-coded `start >= (1 << 32)` check (admits
an overflowing span); `end < (1 << 32)` (wrongly refuses an exclusive end of exactly 4 GiB);
a wrapping add instead of `checked_add`.

## Verus direction (user)
Investigate Verus for the RUST-SIDE obligations while Lean stays the ARCHITECTURAL
SPECIFICATION, so we do not have to manually establish correspondence between two independent
implementations of the same algorithm. Delegated: VERUS-FEASIBILITY (13b20731), note
`VERUS-FEASIBILITY-1.md`. The decisive question it must answer with evidence: can Verus verify
EXISTING production Rust essentially as-is, or does it require rewriting into its own subset
(spec/exec/proof modes, ghost code, its own integer types)? If a rewrite is required, the
verified artifact is a parallel implementation and the user's problem is reintroduced, not
solved. Spike in a NEW EMPTY dir `W\verus-spike`, with a deliberately broken variant that must
FAIL; a copy-based spike must be labelled verification of a COPY, not of the production
function. Lean/Verus split recommendation required, plus cost and disk (C: must stay > 20 GB).

## The L5 metric (user)
Do NOT measure L5 progress by THEOREM COUNT. Measure it by the AMOUNT OF ACTUAL PRODUCTION CODE
whose correctness has been established: functions, file:line ranges at 9207eb3, and the highest
evidence kind and level actually established for each. The 84-result theorem census stays as
the L1-L2 record; it is not the L5 progress metric. Even one small production function genuinely
elevated to L5 is the goal, and would be a new class of achievement for this project.

## The wave
| agent | workspace | deliverable |
|---|---|---|
| L5-W1 correspondence | `lean-l5-w1` | formal state/transition/invariant/guard -> Rust file:line + commit; EXACT/PARTIAL/ABSENT/UNKNOWN; both mismatch directions (formal with no impl, impl absent from model); prioritize PB-1..4, PB-7, PB-8, PB-15, PB-18; propose the first small real L5 milestone. Note `L5-CORRESPONDENCE-1.md` |
| L5-W2 refinement | `lean-l5-w2` | abstraction function alpha (concrete Rust -> Lean), with hidden-state gaps named; invariant preservation split PROVEN / UNPROVEN / EXTERNAL ASSUMPTION; counterexamples where the impl permits a model-forbidden transition; carry ONE small subsystem toward machine-checked refinement (`Refine.lean`) + a must-fail mutant. Note `L5-REFINEMENT-1.md` |
| L5-W3 census | `lean-l5-w3` | census extended with correspondence + refinement status; four evidence kinds kept distinct (code inspection / executable assertion / model correspondence / machine-checked refinement); NO L5 merely because a matching function exists; five canary stubs the census must flag. Note `L5-CENSUS-1.md` |
| L5-W4 independent refute | after W1/W2 hand back | attack alpha; omitted writers, concurrent transitions, lifetime edges, hidden state; verify a concrete implementation defect can actually FALSIFY the refinement obligations |

W4 runs after W1/W2 because it needs their abstraction function to attack. Two independent
refuters with different lenses, per CONDUCTOR step 3.

## First L5 target: PB-14, deliberately narrow (user, 22:5x)
| layer | owns |
|---|---|
| Lean architectural specification | whole-span bounds, minimum length, no overflow (over unbounded Nat/int) |
| Verus refinement obligation | machine-integer semantics, u64 arithmetic |
| Production `l0_span_allowed` | the ACTUAL implementation at 9207eb3, shadow.rs:1370-1372, not a rewritten equivalent |
| Four must-fail mutants | demonstrate verification detects incorrect implementations |

### CORRECTION to the earlier framing (important, do not re-introduce)
W1 reported PB-14 as "ABSENT as a Lean theorem because the core Span/Alloc are unbounded Nat",
and MAX relayed that. The user corrected it: **unbounded Nat can express the architectural
bounds perfectly well.** What Nat does not inherently capture is MACHINE-INTEGER OVERFLOW.
So the gap is NOT a Lean gap and must not be "fixed" by rewriting Lean with bounded machine
integers. Lean states the mathematical obligation; Verus proves the concrete u64
implementation refines it. That separation is desirable. All three running agents (L5-W2,
L5-W3, Verus) were steered with this correction; the core Span/Alloc stay untouched.

### Four must-fail mutants for `l0_span_allowed`
`end < (1 << 32)` instead of `<=`; a wrapping add instead of `checked_add`; dropping the
minimum-length floor; the old open-coded `start >= (1 << 32)` check that admits an overflowing
span. All four must FAIL verification; if any passes, the result proves nothing.

### External assumptions to document and audit
The value and const-ness of `L0_DMA_MIN`; u64 semantics; and that VirtualQuery / `place_part`
eligibility is a SEPARATE second step (PB-6) outside this predicate.

## Priority sequence after PB-14 (user) and the scope limit
1. **PB-14**: establish the verification PIPELINE.
2. **PB-3 / PB-4**: extend it to backing identity and generation management.
3. **PB-12**: formalize lost-write prevention using the newly identified production transitions.
4. **PB-15 / PB-18**: connect admission and completion semantics to production.

**Do NOT attempt to close all eleven missing transitions simultaneously.** The eleven
impl-not-modeled transitions from the correspondence map are individual OPEN OBLIGATIONS to
track, not a batch to fix. PB-14 is the only one being carried to a checked result now.

## Reporting discipline
W1 correctly REFUSED to label its own work L5 (it reported model correspondence + code
inspection). The user noted this is evidence the six-level standard is functioning as
intended. Recorded as a positive control on the labelling discipline itself.

The user is assessing REPORTED findings, not independently inspecting baseline 9207eb3. So
MAX's reporting burden is higher: the L1/L2 census was re-run independently by MAX, but the
correspondence map is W1's code inspection. Spot-verify the most consequential claims before
relaying them as fact, and mark whose evidence each claim is.

## Known gaps fed into the briefs (to verify, not to trust)
1. The epoch gate covers only L0 sends, is OPTIONAL, and production declares zero immutable
   sources. Host-opened onion/ring and GPU-upload garlic placements bind live memory separately;
   each path needs its own consumption-before-reuse guarantee.
2. The missing-heap fallback (`host/send.rs` ~944) marks bytes dirty for the NEXT refresh,
   leaving the CURRENT submission without its update.
3. The landing put-back path writes stale bytes over newer title writes with L0 on
   (RING-PUTBACK-1, confirmed by code). A different mechanism from the contributor's
   read-too-early hazard; do not conflate.

## Standing rules preserved
No unauthorized axioms. No vacuous proofs. No unmeasured hardware claims. Named must-fail
controls. Explicit UNKNOWN for unresolved obligations. **Do not modify production behavior
merely to make the implementation match an inadequate formal model** (fix the model instead,
and say so). Agents never launch or wait on a game; cargo only through tools/lock; one game at
a time; no kit text, no game/console names, no em dashes.

## Still owed elsewhere (not dropped)
- The settle intervene A/B: cure built `3a8d5de23` on `max/settle-count`,
  `VICTORY_SETTLE_REFUSE_LESS=1`. Measure eliminated wait AND frame time at the shop spot,
  matched draws. OP-2 stays open until it runs. Needs the lock gated first.
- The public correction notice for `legalWriteTrace` ships WITH the next checked model.
- Disk: C: at 23 GB free (floor 20 GB). Six Lean copies exist; prune the spent ones after merge.
