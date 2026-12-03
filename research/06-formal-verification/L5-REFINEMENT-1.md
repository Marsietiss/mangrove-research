# L5-REFINEMENT-1: refinement obligations and the first PB-14 milestone (L5-W2, 2026-12-02)

Implementation sub-agent handback. Formalization + code inspection only: no game, no
run, no push, no subagents, no background loop. Lean edits ONLY in `W\lean-l5-w2`.
Production baseline READ-ONLY: `W\mangrove-zero-copy-audit`, branch
`codex/zero-copy-l0-span-audit`, commit **9207eb3** (9207eb32a06b1170ff654f46010928ce0d2e6acf),
worktree CLEAN. Every Rust cite below is at 9207eb3. The earlier "6c73228 + uncommitted"
marker is OBSOLETE (the contributor's span/canary edits are committed in 9207eb3).

Sources used: graphify-code (orientation only; its snapshot is a different commit, so
every line was re-verified in the 9207eb3 worktree), graphify-notes (LEAN-*/PB-18 topic),
the 9207eb3 worktree (shadow.rs, inplace.rs, host/send.rs, safecopy.rs, frame.rs,
throttle.rs, queue.rs, fence.rs, placeonion.rs, placegarlic.rs, ringbook.rs),
docs/contracts/zero-copy.md. Exa: not used (no web fact needed). Kit: not re-opened;
PB/MEM/WT/CP/GX/LD ids are our own contract ids, no kit text reproduced.

## 0. What is established, and the honest level of each (user's L5 bar)

The user's four L5 acceptance conditions: (1) target the ACTUAL production function;
(2) explicit concrete-Rust-to-Lean-state relationship; (3) a deliberately broken
implementation FAILS verification; (4) every external assumption documented and audited.

The user's Lean/Verus/Production separation (correction, 12-02):
- **Lean = architectural specification over UNBOUNDED Nat.** Whole-span bounds, minimum
  length, no overflow as a mathematical consequence of the bound. The core's Span/Alloc
  are NOT modified; NO bounded machine integers are added to Lean to match the code.
- **Verus = refinement obligation:** u64 machine semantics (checked_add vs wrapping_add,
  the u64->u128 widening) and the proof the concrete u64 implementation refines the
  mathematical spec. UNKNOWN here until the Verus feasibility delegate reports.
- **Production = the actual `fn l0_span_allowed` at 9207eb3 (shadow.rs:1370-1372).**

What this handback carries to a CHECKED result (PB-14 only, deliberately narrow):

| result | level | axioms | status |
|---|---|---|---|
| `SpanSpec` (unbounded architectural PB-14 predicate) | spec | n/a | defined |
| `transcription_matches_spec` (manual transcription <-> spec) | **(c) model correspondence** | propext, Quot.sound | PROVED, NOT L5 |
| `spec_*` controls (6, mirror the Rust boundary test) | L3 both-witnesses | none | PROVED |
| `mutant_a/b/c/d_rejected`, `mutants_all_rejected` | L3 mutation (condition 3) | none | PROVED |
| `obligation_production_faithful` (actual Rust = transcription) | **L5 gap** | sorryAx | **OPEN / UNKNOWN** |
| `obligation_production_refines` (actual Rust refines spec) | **L5 goal** | propext, sorryAx, Quot.sound | **OPEN / UNKNOWN** |

**This is NOT a verified implementation.** The proved part is model correspondence (c)
plus mutation controls. The genuine L5 step (the compiled u64 function refines the
unbounded spec) is an explicit UNKNOWN, shaped for Verus, never a hidden sorry. The
opaque `production_l0_span_allowed` is a DEF with no axioms; it denotes the real function
and never unfolds. Metric (user): the production code addressed is ONE function,
`l0_span_allowed` (shadow.rs:1370-1372, 3 lines) plus its caller gate
`try_open_low_l0_dma` (shadow.rs:1359-1368). What is established about it: its
architectural spec is stated unbounded, a faithful transcription is proved equivalent,
and four broken variants are proved rejected. What is NOT established: that the compiled
Rust matches the transcription (Verus's obligation).

## 1. The abstraction function alpha (concrete Rust -> Lean State), with gaps

Lean `State` (ZeroCopy.lean:147-156): mem, cardMem, dirty, home, view, signaled, retired,
landed. Concrete state is the `Shadow` (shadow.rs:204-306), its `Card` (310-349), its
`L0Dma` (1127-1161), the HLE xmem views, the fence (fence.rs), the frame clock (frame.rs),
and the host flight/relay machinery (host.rs). alpha is per-backing; a backing is
(section, gen, 64KiB offset) in the model, but the concrete keys by `Shadow` (per buffer)
and by memclass range. That keying mismatch is gap G0.

| Lean field | concrete counterpart (9207eb3) | notes / gap |
|---|---|---|
| `mem` (host bytes) | `Shadow.data` (*mut u8, shadow.rs:214) for a card copy; the title memory at `Shadow.start` (217) for an in-place onion/garlic (`Shadow.place`, 289) | for in-place there is ONE memory (host=card); the model's two sides collapse. G1 |
| `cardMem` (card-visible bytes) | `Shadow.buffer` (ID3D12Resource, 213) contents; for L0 the card reads the title heap (`Card.l0_dma`, 320) directly at execution | the model's `sync` has no concrete twin: coherence IS the upload/copy or the bus, not a separate event. G2 |
| `dirty` (CPU write-watch bit) | `Card.dirty` (Mutex<Vec<range>>, 330) + the OS write-watch (watch.rs, GetWriteWatch) | model is per-backing Bool refreshed by `flush`; concrete is range lists + an EXTERNAL OS watch. The watch is past-tense, no timestamp. G3 |
| `home` (canonical home) | `Shadow.place` (onion/garlic), `Shadow.card`/`l0_dma`, memclass records (GPU_RO/WC/UNKNOWN) | model home in {watched,card,heap}; concrete is finer (memclass per range) and keyed per Shadow not per backing. G0 |
| `view` (addr->backing) | HLE `xmem` views / `watch::views` (not in victory-gpu) | alpha must reach into victory-hle; not modelled in this crate. G4 |
| `signaled` (done told to title) | `fence.value` (fence.rs:85-87), frame tokens (`frame.rs` FRAME/last, 378), `Late::Signal` applied at relay_land/settle (host.rs) | TWO kinds of done: a real fence (told after the card ran) and a frame tick (told on the clock, no card condition). The model has one `signal`. G5 (the counterexample in 3.4) |
| `retired` (GPU fence edge) | host `GetCompletedValue` / card_done (host.rs), fence completed | concrete retirement is per-flight by queue order; model is a Bool per flight id. partial |
| `landed` (CPU landing edge) | `Shadow.landings`/`landing` (208-210), `copy_back_done`, `land::piece` | separate from retired (PB-7 two edges); concrete keeps them separate too. ok |
| Ladder `tSubmit` | `Own::record` (send.rs:899-966), the send number | the model serializes; concrete is concurrent across threads/queues. G6 |
| Ladder `tConsume` | the card executing `CopyBufferRegion` (send.rs:925/942) AT EXECUTION | live-read is EXTERNAL (driver/hardware), MEASURED by the contributor. G6 |
| Ladder `tDone` | fence signal applied / frame tick handed out | see G5 |

**Obligation gaps: concrete state with NO abstract counterpart (do not silently drop).**
- `Card.sent` / `SentRuns` (shadow.rs:335, 2234-2290): send-numbered ranges kept until a
  later fetch merges; the landing skip list (land_card, 8999-9005). No model term. G7.
- `Shadow.pending` / `flights` (229-233): in-air ranges shaders may write. No model term. G8.
- `Shadow.before` / `Card.before` (238, 325): the per-range snapshot bytes. Partial twin of
  `snapCreate` dst, but the model has no retention-to-fence bookkeeping. G9.
- `Shadow.kept` (247): which snapshot pieces hold current bytes. No model term. G10.
- `L0Dma.gone` / `slot` / `L0_IN_LAYOUT` (1138, 1133, 1340): heap lifetime + layout hold.
  No model term (the model's PB-7 freeHome is abstract). G11.
- ring book (ringbook.rs): an OBSERVER (Off/Check/Live), not an authority; the model's
  `BookCoverage`/`PreventionMechanism` assume an enforced mechanism the book is not. G12.
- relay / behind lanes, thread-local buffers, the merge locks (merging RwLock, 243): no
  model term; the sequential Ladder cannot express the interleavings. G6.

**Abstract state with NO concrete counterpart.**
- `Event.sync` (ZeroCopy.lean:184/204): there is no separate host->card publish call;
  coherence is the copy/upload itself or the bus. The model's sync is an abstraction of
  the upload, not a real operation. G2.
- The single sequential event list / `ValidRun` guard: the concrete is concurrent; a wait
  is not a guarded sequential step but a fence block / clock sleep / held-queue. G6.

**Model adequacy finding (do NOT change production to fit the model).** The model cannot
express "a recorded run is DROPPED from this submission and deferred to the next refresh"
(the missing-heap fallback, 3.2): `LadderWF` requires a `copyExec` at `tConsume` for the
same src/dst, so a record-without-exec is not a well-formed ladder. PROPOSED MODEL FIX:
add an event `copyDrop src dst` (or a `deferred` flag) and a property
`SubmissionDeliversRecorded` stating every pre-submit write to a run laid out for this
submission is delivered by THIS submission's consumption. This is a model gap, not a
licence to change the code. Recorded as an open obligation, not built (user scope).

## 2. Invariant-preservation table (PROVEN / UNPROVEN / EXTERNAL, kept separate)

"PROVEN" = a machine-checked Lean theorem. "UNPROVEN" = no proof; code inspection only,
or an open conjecture. "EXTERNAL" = driver/hardware/OS assumption, never counted as proved.
The model-level theorems in ZeroCopy.lean are L1-L4; they do NOT establish that the Rust
preserves the invariant (that is L5, open).

| invariant | concrete ops that must preserve it | category | evidence / gap |
|---|---|---|---|
| `ContractAccepts` (submit<=consume<=done) | send record (send.rs:899), card exec, fence signal (fence.rs), frame tick (frame.rs:337) | **UNPROVEN** (L5) | fence/late_signal told after card ran (CODE, PB23-TITLE-SYNC-1) but frame tick told on clock with no card condition -> counterexample 3.4. No refinement proof. |
| `CompletionSafeL` (consume<=done) | same | **UNPROVEN** | frame tick = premature done (3.4). |
| `VisibilityHyp`/`CoherentSrc` | upload/send copy; onion/garlic bus coherence | **EXTERNAL** + UNPROVEN | garlic CPU-store-before-read MEASURED on a 5090 canary (placegarlic.rs:84-87), in-game ordering UNVALIDATED. Driver/bus coherence is external. |
| `BookCoverage` | ring book hooks (ringbook.rs) | **UNPROVEN** (U_Lim) | core `conjecture_pb18c_coverage_to_prevention` is sorry; coverage census not established (a third release site unhooked, watch-readers unbooked). |
| `PreventionMechanism` | `l0_epoch_class` strict check (shadow.rs:1663/8535) | **UNPROVEN** (I_Lim) | the check is OPTIONAL, default OFF, and production declares ZERO immutable sources (`declare_l0_stable` 8422, only test caller 14053). Not enforced -> dischargeable, not impossible. |
| `RelevantDone` | which signal authorizes reuse | **UNPROVEN** (U_Lim) | core `conjecture_relevant_done` sorry; undetermined (contributor open question). |
| `SnapshotCreatedCorrect` | upload snapshot (`before`), send copy | **UNPROVEN** | creation is the copy; the missing-heap fallback (3.2) leaves the current submission without its update. No refinement proof. |
| `BoundaryBytesCorrectL` | card exec delivering cardMem src | **EXTERNAL** | live-read at execution is driver/hardware (MEASURED contributor). |
| PB-6 `spanValid` (one allocation) | `private_whole` (inplace.rs:737-747), host `OpenExistingHeapFromAddress1` refusal | **EXTERNAL** | VirtualQuery region + host refusal; WARP test asserts the refusal (inplace.rs:1625-1676). OS/driver behaviour, not proved. Lean `pb6_crossing_refused` is model-level only. |
| PB-14 `SpanSpec` (address gate) | `l0_span_allowed` (shadow.rs:1370-1372) | **(c) PROVED** + **L5 OPEN** | transcription<->spec PROVED (standard axioms); actual-Rust refinement OPEN (Verus). 4 mutants PROVED rejected. |
| PB-7 two edges / PB-8 ordered retirement | `l0_dma_let_go` (shadow.rs:1743), host retire | **UNPROVEN** | let-go waits L0_IN_LAYOUT then the card target; timed-out let-go retires the heap and keeps the run private (fail-closed, CODE). No refinement proof. |
| PB-22 no lost write between flushes | write-watch asking, `card_changed_runs` | **UNPROVEN** | model `pb22_no_lost_write` PROVED at model level; concrete asking coverage unproven. |

No invariant is claimed PROVEN at L5. The only PROVEN refinement-adjacent result is the
PB-14 model correspondence (c), explicitly not L5.

## 3. Counterexamples: implementation transitions the model FORBIDS

Each is CODE-confirmed at 9207eb3, with the concrete sequence, the formal statement it
violates, and production reachability (switch state). These are a RECORD of open
obligations (user scope), NOT a batch to fix now. Priority after PB-14: PB-3/PB-4, then
PB-12 (lost-write, 3.3), then PB-15/PB-18 (3.1/3.4).

### 3.1 Placement paths bind live memory with NO epoch gate (P6, PB-15/PB-18)
- The epoch gate `l0_epoch_class` (shadow.rs:1663, default OFF) is consulted ONLY in
  `card_l0_dma_allows` (shadow.rs:8535), which gates L0 SENDS (called from send.rs:801).
- `placeonion.rs` (VICTORY_PLACE_ONION, default 0) host-opens a heap over the title's
  onion reservation: "the card reads the title's memory, not a snapshot"
  (placeonion.rs:635-639), "Nothing is sent, compared or landed back" (1-14). The WC
  upload ring is host-opened by VICTORY_PLACE_RING_SITES/LEN (default unset, 70-104).
- `placegarlic.rs` (VICTORY_PLACE_GARLIC, default off) puts class-2 WC memory in a
  GPU_UPLOAD heap the CPU maps: "nothing is sent, compared or landed back" (1-13),
  "the in-game ordering is unvalidated" (84-87).
- NONE of these placement paths consults `l0_epoch_permits`/`stable`/`card_l0_dma_allows`.
  So a placement binds live title memory for GPU reads with no PB-18 admission at all.
- **Sequence:** title makes an onion/ring reservation -> placeonion places it (no gate) ->
  a submission's shaders read the ring live at card execution -> the title, told done by a
  frame tick (3.4), rewrites the ring slot before the card reads it -> the card reads NEW
  bytes for the EARLIER command.
- **Violates:** `ContractAccepts`/`CompletionSafeL` (consume<=done) and PB-18 (a live read
  after the title was told done). The model's `PreventionMechanism` is not even instantiated
  on this path (no book, no gate).
- **Reachable:** VICTORY_PLACE_ONION=1 or VICTORY_PLACE_RING_SITES/LEN set or
  VICTORY_PLACE_GARLIC=1 (all default OFF). With L0 also on, the L0 gate's optional strict
  check does not cover placements. CODE; the in-game reuse rate is UNMEASURED.

### 3.2 Missing-heap fallback delivers a submission WITHOUT its source update (P3/PB-12, PB-18)
- `Own::record` (send.rs:899): direct L0 runs are laid out in `copy.l0_runs`, NOT copied
  into the submission memory (`moves` holds only `copy.runs`, send.rs:849).
- If the heap was let go between layout and record (send.rs:944-949), the branch calls
  `shadow.card_l0_again(direct)` (shadow.rs:8488-8494) -> `card_changed_runs` (8333) marks
  the runs dirty for the NEXT refresh. The CURRENT submission's list contains NO copy for
  those runs: the card keeps stale bytes for THIS submission.
- The committed comment at 9207eb3 now says so plainly: "This leaves the current
  submission's copy stale" (send.rs:948). The old comment claimed "never a silent skip";
  the next refresh does send them, but the current submission is delivered without its
  pre-submit update.
- **Sequence:** title writes V before submit (write-watch finds it) -> refresh lays the run
  out direct -> a let-go marks the heap gone -> record drops the copy, marks dirty ->
  THIS submission's shaders read the old card bytes (not V) -> next refresh sends V.
- **Violates:** PB-18 epoch duty "every title write made before the call MUST be seen"
  (CP-A25 duty). In the model this is NOT expressible as a well-formed Ladder (LadderWF
  requires a copyExec at tConsume): see the model-adequacy finding in section 1. The
  closest formal statement is `SnapshotCreatedCorrect`/the pre-submit-visibility duty;
  the model needs `copyDrop`/`SubmissionDeliversRecorded` to state it.
- **Reachable:** VICTORY_LOW_L0_DMA=1 (default OFF) AND a let-go races the record
  (timed-out let-go, or the run went back to views first). CODE; rate UNMEASURED.

### 3.3 Landing put-back writes stale bytes over newer title writes (P3, PB-12/MEM-7)
- Confirmed in RING-PUTBACK-1.md (on build-substrate-wire); RE-VERIFIED present at 9207eb3.
  The fix `VICTORY_GPU_RO_LEAVES` is NOT in this tree (grep: no match), so the hazard stands.
- `land_card` (shadow.rs:8991-9055): the skip list is `card.dirty` (filled only at refresh)
  plus `sent.near(fetched_after,..)` (8999-9005). A title store AFTER the last refresh is in
  neither list. `land::piece` -> `safecopy::merge` (safecopy.rs:181-239) stores a dword where
  card != held AND title != card.
- With L0 on, the card holds title bytes NEWER than `held` wherever the title wrote between
  refresh and the copy (the card reads live). Those read as "GPU writes"; a later title
  store V2 (after the copy, before the land) is overwritten by V1.
- **Sequence:** refresh reads title -> held=X; title stores V1; card reads V1 live (L0);
  title stores V2 (no refresh); land: card(V1) != held(X) and title(V2) != card(V1) ->
  merge stores V1 over V2. Lost title write.
- **Violates:** PB-12 (a write to a held page loses no bytes), MEM-7, and PB-18's "a write
  after the epoch belongs to a later flight and must not alter the earlier destination"
  (here it also alters TITLE memory). Model: `land` writing over a newer `titleWrite` is a
  forbidden transition; the model's `IsWriteTo`/run_preserves_mem family captures the duty.
- **Reachable:** VICTORY_LOW_L0_DMA=1 + UNIFIED_BACK=0 (the substrate rig's all-on
  my-settings, and the user's 070512 run). MEASURED 0.02-0.06 MB/frame put back into a
  GPU-RO ring that should put back 0 (run 085042). With the shipped unified_back=1 the
  GPU-RO ring is left on the card (no fetch/land), so the default is not hit. CODE+MEASURED.

### 3.4 Frame tick tells "done" with no card condition (P6, PB-18 premature completion)
- `frame.rs:337-383` `wait`: for ORIGIN/FLIP it calls `throttle::frame_wait` (352) then
  hands out a clock tick token (`last(kind).fetch_max(tick)`, 378).
- `throttle.rs:606-627` `frame_wait`: at level 0 the match falls to `_ => return` (623) --
  NO card condition. Default level 0 (perf.rs:878-891, 1062-1066; test 2021 asserts
  choices[0]="0", "the clock, as before").
- So the title's frame wait (the event a title may key per-frame reuse on, GX-A21) returns
  on a clock tick, with no landing/fence condition. The title can run ahead and reuse a
  ring slot before the card reads it.
- **Sequence:** submission F records an L0 live read of ring range R -> F's present is sent
  -> a FLIP/ORIGIN tick is handed out (no card wait) -> the title reuses R (writes V2) ->
  the card executes F's CopyBufferRegion, reads V2 for the EARLIER flight.
- **Violates:** `CompletionSafeL`/`ContractAccepts` (consume<=done): the model's `signal`
  (done) is told before `copyExec` (consume) with no `retire` between -- exactly `ladderC`
  (ZeroCopy.lean:907-941, PROVED rejected). `LifetimeHyp` fails. The model's `waitSignal`
  guard is satisfied only because we SET signaled prematurely (the tick); the forbidden
  transition is the premature signal, not the wait itself.
- **Reachable:** DEFAULT (frame_throttle=0) with VICTORY_LOW_L0_DMA=1 (default OFF) or a
  host-opened ring (3.1). CODE; the in-game lag/reuse rate UNMEASURED (PB23-TITLE-SYNC-1
  count closed: the probe hook is blind on unguarded L0 runs).
- Checked and NOT a bypass: queue `WaitX` (slot 37) is a logged stub returning E_NOTIMPL
  (object.rs:294-304), not S_OK; the blocking fence wait times out to E_NOTIMPL
  (fence.rs:126/131), fail-loud; queue `Wait` holds by default (waits() ON, queue.rs:73-76,
  off only by VICTORY_QUEUE_WAIT=0). The frame tick is the title-visible premature done.

## 4. The first milestone: PB-14 refinement state (machine-checked vs UNKNOWN)

File: `W\lean-l5-w2\ZeroCopy\Refine.lean` (submodule of the ZeroCopy lib; lakefile globs
updated). Census: `W\lean-l5-w2\Audit.lean` section 9.

MACHINE-CHECKED (standard axioms only, or none):
- `SpanSpec s l := MINVAL <= l && s + l <= LIMITVAL` on UNBOUNDED Nat. `s+l <= 2^32`
  implies `s+l < 2^64`, so overflow is ruled out mathematically; no machine integers in Lean.
- `l0_span_allowed_model` = manual transcription of the production body (checked_add +
  the <= bound), labelled (c).
- `transcription_matches_spec : model s l = true <-> SpanSpec s l` [propext, Quot.sound].
- 6 spec controls mirroring the Rust boundary test (inside ok, exact-boundary ok, crossing
  refused, start-at-limit refused, too-short refused, overflow refused) [no axioms].
- 3 transcription evaluations on the Rust-test witnesses [no axioms].
- `mutant_a/b/c/d_rejected`, `mutants_all_rejected` [no axioms].

UNKNOWN / OPEN (sorryAx, NOT in the proved census, NOT L5-proved):
- `obligation_production_faithful`: the ACTUAL compiled `l0_span_allowed` (opaque
  `production_l0_span_allowed`) equals the transcription on valid u64 inputs. This is the
  u64 machine-integer step Verus discharges by reading the real body. Lean cannot read Rust.
- `obligation_production_refines`: the actual function refines `SpanSpec`. Follows from
  faithfulness + correspondence, so it inherits sorryAx. OPEN until Verus reports.

What remains UNKNOWN until the Verus feasibility delegate reports: whether Verus can
express the inline spec on the real `l0_span_allowed` (u64 checked_add, the u64->u128
widening, the `1<<32` bound) and prove the `ensures` against the unchanged production body,
with no duplicated implementation. The Lean side is shaped for that: `SpanSpec` is the
architectural target the inline `ensures` must match; the opaque production symbol is the
hook a verified extraction/inline proof would discharge. Do NOT install or run Verus here.

## 5. Must-fail control for the refinement (condition 3): FOUR mutants REJECTED

Each mutant is a precise change to shadow.rs:1370-1372, transcribed in Lean, and PROVED to
differ from `SpanSpec` on a concrete witness (so the spec-equivalence obligation rejects it).
The same witnesses apply to the real Rust mutants via the faithfulness obligation.

| mutant | changed condition (shadow.rs:1370-1372) | witness | mutant | spec | theorem |
|---|---|---|---|---|---|
| (a) old open-coded start check (6c73228:1360) | drop checked_add; `len>=MIN && start < (1<<32)` | start=2^32-1, len=u64::MAX | admits | refuses (overflow) | `mutant_a_rejected` |
| (b) strict bound | `is_some_and(\|e\| e < (1<<32))` | start=2^32-16MiB, len=16MiB (end==2^32) | refuses | admits | `mutant_b_rejected` |
| (c) wrapping add | `start.wrapping_add(len) <= (1<<32)` | start=2^32, len=2^64-2^32 (wrap=0) | admits | refuses (overflow) | `mutant_c_rejected` |
| (d) drop min floor | remove `len >= L0_DMA_MIN` | start=0, len=16MiB-1 | admits | refuses (too short) | `mutant_d_rejected` |

`mutants_all_rejected` conjoins all four. Without these the obligation could not fail and
would prove nothing; each is a well-formed violator with a reachable concrete input. The
production boundary test `l0_dma_refuses_spans_outside_the_32_bit_reservation`
(shadow.rs:13147-13155) asserts the exact-boundary admit, the crossing/start-at-limit/
too-short/overflow refusals; the Lean controls mirror it line for line.

## 6. Checks (exact commands and exit status)

Lean (PATH needs $HOME/.elan/bin; toolchain leanprover/lean4:v4.36.0):
```
cd W\lean-l5-w2
lake build                          # exit 0 (only the intentional sorry warnings:
                                    #   ZeroCopy.lean:1204,1253 core conjectures;
                                    #   Refine.lean:265 obligation_production_faithful)
lake env lean ZeroCopy/Refine.lean  # exit 0 (one sorry warning, the L5 obligation)
lake env lean Audit.lean            # exit 0
```
Axiom census (Audit.lean section 9), CHECKED:
- `transcription_matches_spec` -> [propext, Quot.sound]
- `spec_exact_boundary_ok`, `spec_overflow_refused`, `mutant_a/b/c/d_rejected`,
  `mutants_all_rejected`, `production_l0_span_allowed` -> no axioms
- `obligation_production_faithful` -> [sorryAx]
- `obligation_production_refines` -> [propext, sorryAx, Quot.sound]
- NO `pb13_h_lim`, NO unauthorized axiom anywhere in Refine. The opaque production symbol
  is a DEF (no axioms), not an axiom.

Rust executable assertion (supporting evidence, NOT L5), via the lock, external target dir
to keep the audit worktree read-only:
```
cd W\mangrove-zero-copy-audit
CARGO_TARGET_DIR=W\target-l5-w2 python -I W\tools\lock.py run --kind test --owner L5-W2 -- \
  cargo test --locked -p victory-gpu --lib l0_dma_refuses_spans_outside -- --nocapture
```
Status: **PASS** (exit 0). `test shadow::fox_zerocopy_tests::l0_dma_refuses_spans_outside_the_32_bit_reservation ... ok`,
1 passed; 0 failed; 1352 filtered out. Lock granted IDLE (6.5 GB free), released after 1m03s.
External target dir `W\target-l5-w2`, `--locked`: the audit worktree stayed CLEAN (verified
`git status` after). This is an EXECUTABLE ASSERTION (the boundary test passes at 9207eb3),
NOT L5; it corroborates the Lean controls but does not prove the compiled function refines
the spec (that is the Verus obligation, OPEN).

## 7. Limits, labelled (HARD rule) and what is NOT claimed

- H_Lim: none new. `pb13_h_lim` stays the single isolated core axiom; NOT used in Refine.
- I_Lim (dischargeable): `PreventionMechanism` (the optional strict epoch check, default off,
  zero declarations) could be enforced at a cost; the missing-heap stale submission could be
  fixed (copy the run the CPU way at record, or hold the done signal); the landing put-back
  could be excluded for GPU-RO ring pieces (the GPU_RO_LEAVES fix, not in this tree). None
  is declared impossible.
- U_Lim (OPEN): ring-book coverage; which signal authorizes reuse; the in-game reuse rate
  for 3.1/3.4; whether Verus can discharge the u64 obligation against the real function.
- L5 NOT established for any production function. The PB-14 result is model correspondence
  (c) + mutation controls; the actual-Rust refinement is OPEN. L6 not established (the
  contributor hardware test is L6 INPUT, not our canary).
- The counterexamples (3.1-3.4) are CODE-confirmed mechanisms; their in-game rates and
  picture effects are UNMEASURED here (no run). They are a record of open obligations, not
  a batch to fix (user scope: PB-14 is the only milestone carried to checked).

## 8. Roadmap (user priority, after PB-14; NOT started here)
1. PB-14: establish the verification PIPELINE (this milestone; Verus delegate pending).
2. PB-3/PB-4: backing identity + generation management (alpha G0/G4; xmem views).
3. PB-12: formalize lost-write prevention using the production transitions in 3.2/3.3
   (needs the model fix `copyDrop`/`SubmissionDeliversRecorded`, and the landing merge rule).
4. PB-15/PB-18: connect admission + completion semantics to production (3.1/3.4).
Do NOT attempt to close all missing transitions simultaneously.