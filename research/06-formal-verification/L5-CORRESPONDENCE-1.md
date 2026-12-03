# L5-CORRESPONDENCE-1: the formal zero-copy model mapped onto the actual Rust (L5-W1)

Implementation-correspondence handback, 2026-12-02. This note is MODEL CORRESPONDENCE
plus CODE INSPECTION. It is NOT L5 (machine-checked implementation refinement) and
establishes no refinement. Every status below is the correspondence of a formal item
to a production site, with the evidence kind named.

## 0. Baseline, sources, evidence kinds

BASELINE (read-only, cited exactly): repo `mangrove-zero-copy-audit`, branch
`codex/zero-copy-l0-span-audit`, commit **9207eb3** (full
9207eb32a06b1170ff654f46010928ce0d2e6acf), worktree CLEAN. The four contributor
files are committed in it; the earlier "6c73228 + uncommitted" marker is obsolete and
is not used. All `crates/...` line numbers below are at 9207eb3. Nothing there was
modified or committed by this task.

MODEL cited: `W\lean\ZeroCopy.lean` and `W\lean\Audit.lean` (revision 2). My own copy
`W\lean-l5-w1` is byte-identical to `W\lean` (diff silent) and re-checked here:
`lake build` exit 0, `lake env lean Audit.lean` exit 0, 84 census lines, the only
warnings are the two intended `sorry` conjectures (ZeroCopy.lean:1204, :1253). No
Lean file was edited by this task.

SOURCES USED (per the holy-grail rule):
- graphify-notes: topic query (L5 / zero-copy / PB-18 / epoch / span). Located
  LEAN-FORMALIZATION-1, ZEROCOPY-EPOCH-1 + refutes, EPOCH-COUNT-REVIEW-2, the board's
  MAX-LEAN lines. Used for orientation and prior verdicts.
- graphify-code: query for the L0 admission / epoch / placement symbols. IMPORTANT:
  the code graph snapshot is `src-current` (c651a290e), NOT this baseline, so its
  line numbers differ; it was used for orientation only and EVERY citation below was
  re-read in the 9207eb3 worktree.
- docs/anchors/VICTORY_FLAGS.md: grepped for the L0 flags; no rows for them (the
  anchors predate these switches), so flag sites were taken from the code directly.
- Contract text: `mangrove-zero-copy-audit/docs/contracts/zero-copy.md` (PB-1..22,
  PB-18 re-frozen after the event ladder) and `docs/zero-copy/README.md` (the
  contributor audit, section 7 residuals). W-side notes: LEAN-CORE-REVISION-2,
  LEAN-VERIFICATION-LEVELS-1, LEAN-REFUTE-USER-1, CONTRIBUTOR-MEMORY-REUSE-1.
- Exa: NOT used. No web fact was needed; every claim is local code, local contract
  text, or a prior MEASURED result cited to its note. Kit (GDKX): NOT re-opened; no
  kit text reproduced; rule ids are our own. graphify-kit: not used (no kit question
  this task).

EVIDENCE KINDS (kept distinct, a matching name is NOT L5):
- CODE = code inspection at 9207eb3 (this note's default).
- EXEC = executable assertion (a lib test that runs, with its must-fail cases).
- MEASURED = a prior run/canary result, cited to its note (not re-run here).
- MODEL = the Lean statement (L1-L4 only).
- REFINEMENT = machine-checked implementation refinement. NONE established here.

STATUS WORDS: EXACT / PARTIAL / ABSENT / UNKNOWN (correspondence of the formal item
to the production site, not a correctness verdict).

## 1. State components (ZeroCopy.lean:147-165)

| Formal item | Rust representation (9207eb3) | Status |
|---|---|---|
| `State.mem` (host bytes, Backing->Byte) | TWO host stores, not one: the title's own memory (guest VA, mapped by `Physical.views`/`private`, crates/victory-hle/src/modules/xmem.rs:799-806) AND the shadow CPU side `Shadow.data` (`card_data`, crates/victory-gpu/src/shadow.rs:8553-8555). For a card-home backing the canonical host bytes are `Shadow.data`; for a placed home (onion/garlic/L0/home-ReBAR) they are the title memory itself. The model has one `mem` keyed by Backing and does not distinguish. | PARTIAL |
| `State.cardMem` (F4, card-visible) | The card-side D3D12 resource `shadow.buffer` for a card home; for placed homes the card reads the title memory directly (coherent), so cardMem == mem there. crates/victory-gpu/src/placeonion.rs:1-15, placegarlic.rs:1-14, shadow.rs:8553-8567. The model's host/card split is real for card homes but OVER-requires a `sync` for placed homes (coherence is structural there). | PARTIAL |
| `State.dirty` (CPU watch bit per page) | Kernel write-watch bits (`GetWriteWatch`, crates/victory-gpu/src/watch.rs:734) + the journal (watch.rs:6,101) + `Shadow` changed ranges (`card_changed_runs`, shadow.rs:8488-8494). GRANULARITY MISMATCH: model Backing is a 64 KiB page (ZeroCopy.lean:57-63); the watch answers 4 KiB pages (ringbook.rs:33 PAGE=4096, watch walk). | PARTIAL |
| `State.home` (Backing->Option Home) | No single canonical Backing->Home registry. Placement is per buffer/range: `inplace::place_for`/`place_part` (inplace.rs:120-168), `placeonion`, `placegarlic`, `home::classify` (home.rs:67), WC_BAR. The "one home per byte" registry (EMUS-1) is NOT built. Homes are keyed by address range, not by (sec,gen,off). | PARTIAL / ABSENT (registry) |
| `State.view` (Addr->Option Backing) | `Physical.views: BTreeMap<usize,(usize,Slice)>` and `slice_at` (xmem.rs:799-806,808-820): address -> `Slice{section:Arc<Section>, index}`. This IS an address->backing map. | PARTIAL (Backing lacks gen, see PB-4) |
| `State.signaled` (completion told to TITLE) | Title-visible pacing tokens: frame origin/flip (crates/victory-gpu/src/throttle.rs:13,569; level 0 = clock ticks, NOT keyed on our landing). Our internal fence (`queue.Signal`, host.rs:447,10368,10775; `FINISHED`, host.rs:105,10625) is NOT title-visible. The guest GPU-fence signal site (GX-A12, a fence value the title can read) was NOT pinpointed in this baseline. | PARTIAL / UNKNOWN (guest fence) |
| `State.retired` (GPU fence edge of flight) | `FINISHED` (host.rs:105, stored :10625) + `retire`/`retire_resource` tickets (host.rs:821-845). Model: per-flight bool; impl: global monotonic counter + ticket. | PARTIAL |
| `State.landed` (CPU landing edge, PB-7) | `landed_items` (host.rs:7155), `wait_landed` (host.rs:7176), `land::Book.landing` (land.rs:537). Separate from FINISHED. | PARTIAL |

## 2. Events / transitions (ZeroCopy.lean:171-208)

| Formal event | Rust site (9207eb3) | Status |
|---|---|---|
| `titleWrite b v` (mem+dirty) | Guest CPU store into title memory; tracked by the kernel watch (private substrate) or a guard fault (`note_guard_write`, watch.rs:7507-7508; ringbook.rs:540). The model sets dirty unconditionally; the impl can BLOCK the store on a read-only guard (fault, pull-fence wait, `came_back` re-apply: lowprivate.rs:24-28 doc). | PARTIAL (fault/block unmodeled) |
| `titleRead b` (no-op) | Guest load; not generally intercepted. Our own readers are censused (`readcensus`, home.rs:20-24). Model no-op matches the byte effect. | PARTIAL |
| `dmaWrite b v` (writes mem AND cardMem, dirty unchanged) | Shader/GPU write. To a CARD-home buffer it changes cardMem ONLY (host mem updated later at landing); to a PLACED home (onion/garlic) it lands in title memory directly (coherent). The model's dmaWrite writes BOTH sides, so it matches placed homes but NOT card homes. PB-13 (dirty unchanged) holds for both (MEASURED, card canary, LEAN-FORMALIZATION-1). | PARTIAL + gap (b1) |
| `gpuRead b` (live read at execution) | The card reading a source when a recorded command EXECUTES: `CopyBufferRegion` sources (send.rs:925,942) run at submit+ (host.rs:437,445 ExecuteCommandLists). MEASURED live-read: contributor hardware test (CONTRIBUTOR-MEMORY-REUSE-1, L6 input). | PARTIAL |
| `copyRecord src dst` (no bytes moved) | `list.CopyBufferRegion(...)` recording: CPU path send.rs:925, L0 direct send.rs:942. Recording moves no bytes. | EXACT |
| `copyExec src dst` (reads cardMem src, delivers) | GPU execution of the recorded list: `ExecuteCommandLists` (host.rs:437,445), fence Signal (host.rs:447), FINISHED (host.rs:10625). No single fn; the card performing the copy. | PARTIAL |
| `land b v` (blind host write) | Landing merge `safecopy::merge` (crates/victory-gpu/src/safecopy.rs:181-235) via land.rs:765-778: writes only bytes where `now != held`, reads title just before storing. NOT a blind write; conditional. PB-12 (no lost title write) is the invariant this must keep, and it is NOT formalized in the core. | PARTIAL + gap (b2) |
| `signal n` (told to title) | Our `queue.Signal` (host.rs:447,10368,10775) is INTERNAL. The title-visible signal is the frame token / guest fence (see signaled). The model's `signal` is title-told; conflating it with our internal fence is the F8 hazard. | PARTIAL / UNKNOWN |
| `waitSignal n` (guarded, F3) | TITLE wait: frame_wait (throttle.rs:604-615), guest fence wait (UNKNOWN site). HOST waits (`wait_prompt` shadow.rs:1592-1602, let-go wait shadow.rs:1743+) are NOT title waits and must not be mapped to `waitSignal`. | PARTIAL |
| `flush bs` (clears dirty) | Write-watch asking + journal per flush: `ask_more`/`begin_flush` (watch.rs:1204+), `ask_reservation_once` (watch.rs:1159-1178), kernel reset via the watch flags (watch.rs:734; ResetWriteWatch named at :819). | PARTIAL |
| `retire f` (GPU fence edge) | `retire`/`retire_resource` (host.rs:821-845): drop when STARTED+queued <= FINISHED, else ticket. | EXACT-ish (PARTIAL: global ticket vs per-flight) |
| `cpuLand f` (CPU landing edge) | `landed_items` (host.rs:7155), `Book.landing` (land.rs:537). | PARTIAL |
| `sync b` (F4 coherence event) | NO single event. Coherence for a card home = the refresh PIPELINE: refresh_from_writers -> `take` copy into submission memory (send.rs:873-890, copy_all :883-886) -> record -> exec. For placed homes coherence is structural (no sync). The model's atomic per-backing `sync` does not exist as one call. | ABSENT (event) / PARTIAL (mechanism) |
| `snapCreate src dst` (F6, private snapshot at submit) | The CPU upload copy into the submission's own memory (`take`, send.rs:873-890; moves built :849) is a snapshot at TAKE time (BEFORE the submit call), held in `Own` until its flights finish. A PB-18(a) flight-private snapshot frozen at the submit call WITH recheck/refuse+rebuild is NOT BUILT (PB-23 snapshot, handoff). Epoch differs (take vs submit); no recheck. | PARTIAL / ABSENT (PB-23 snapshot) |

## 3. Guards and invariants

| Formal item | Rust site (9207eb3) | Status |
|---|---|---|
| `Enabled`/`ValidRun`/`stepGuard` (F3, only waitSignal guarded) | Title waits block (throttle.rs:604); host let-go/prompt waits loop (shadow.rs:1592,1743). The model guards ONLY waitSignal; the impl also blocks titleWrite on a guard fault (unmodeled, gap b3). | PARTIAL |
| epoch admission gate (NOT a model `Enabled`) | `epoch_ok = !l0_epoch_class() \|\| l0_epoch_permits(stable)` (shadow.rs:8535) inside `card_l0_dma_allows` (shadow.rs:8518-8550). An ADMISSION guard, optional (default off, :1663-1671), L0-send-only. The model has no admission guard; its `PreventionMechanism` is write-prevention, a DIFFERENT mechanism. | ABSENT (in model) / gap (a4,b6) |
| `ContractAccepts` (F1 ordering: submit<=consume<=done) | No mechanism enforces this ordering for live L0. The epoch gate is optional with zero declarations; the ring book only OBSERVES (ringbook.rs:315-317,360-362 count epoch_violations, prevent nothing). | ABSENT (enforcement) |
| `CompletionSafeL` (tConsume<=tDone) | Same as ContractAccepts: not enforced. MEASURED hazard: card canary FAIL for live L0 (handoff 08:3x, run 070512); contributor test (CONTRIBUTOR-MEMORY-REUSE-1). | ABSENT |
| `VisibilityHyp`/`CoherentSrc` (F4) | Card home: coherence via the refresh pipeline (stale-backing flights expressible = refresh lag, cf. ladderStale). Placed home: structural coherence. The model requires a `sync` even where the impl is structurally coherent. | PARTIAL |
| `BookCoverage` (F7, every source write booked) | The ring book: crates/victory-gpu/src/ringbook.rs; hooks ONLY via victory-hle/src/ringhook.rs:191 (allocator_state), :212 (chunk_taken), :233 (chunk_given_back), :296 (writer_left). COVERAGE GAP CONFIRMED IN CODE: the reader is recorded ONLY in `live_pages` (ringbook.rs:593-595); a chunk read through the WATCH records no reader. Give-back is hooked only at ringhook.rs:233; any release not through that thunk is unbooked (the contract's "third release site"; exact site UNKNOWN here). | PARTIAL (coverage U_Lim) |
| `PreventionMechanism` (F7, booked write PREVENTED) | ABSENT. The book counts (ringbook.rs:315,360) and `live_pages` falls back to the watch on a miss (:583-591), but nothing PREVENTS a write or a give-back in the window. The epoch gate refuses ADMISSION (shadow.rs:8535), not writes. The model's dischargeable prevention hypothesis has no production discharger. | ABSENT |
| `RelevantDone`/`TitleKeysReuse` (F8) | U_Lim OPEN. Which signal authorizes reuse of a given source is not established. At throttle level 0 the frame origin/flip are clock ticks (throttle.rs:13,569), so the frame token does NOT key on our landing; the title can run ahead (handoff PB23-TITLE-SYNC-1, CODE). | ABSENT / UNKNOWN |
| `SnapshotCreatedCorrect` (F6) | The upload snapshot exists (take, send.rs:873-890) but its creation epoch is take-time, not submit-time, and there is no recheck; the PB-23 flight snapshot is not built. `snapCreate_eq` has no production discharger at the submit epoch. | PARTIAL / ABSENT |
| `BoundaryBytesCorrectL` (byte equality, SEPARATE from contract) | The prompt canary: `prompt_matches` (shadow.rs:1584-1586), `canary` (send.rs:417-520) compares the destination with a record-time CPU sample. This measures BYTES, not ordering (the committed comment at send.rs:417-419 and shadow.rs:1078-1081 says exactly this). It is NOT a ContractAccepts check. | PARTIAL (bytes only) |
| `assignHome`/`resolve` (PB-3/PB-11) | No canonical-home resolver. Placement feasibility: `private_whole` (inplace.rs:737-747), `place_part` containment (inplace.rs:120-131), `lowprivate::make` refuses an aliased page (lowprivate.rs:18-21 doc, :380), `home::classify` (home.rs:67). Fail-closed to copy on refusal. | PARTIAL / ABSENT (resolver) |
| `freeHome`/`noLiveRef`/`flightDone` (PB-7) | `l0_dma_let_go` (shadow.rs:1743+): mark gone, wait L0_IN_LAYOUT->0, sample target, wait FINISHED>=target; timeout RETIRES the heap (host::retire) and the title's mapping call fails/retries. Two edges separate: FINISHED (GPU) vs landed_items (CPU). | PARTIAL |
| `retireGuard`/pb8 ordered retirement | `retire` uses the STARTED+queued ticket (queue order), not a per-backing numeric fence (host.rs:821-845). Matches "queue order + ordered retirement". The contract's `mapping_done` name was NOT found in this baseline. | PARTIAL / UNKNOWN (mapping_done) |
| `ask`/pb22 (between-flush write found) | `ask_reservation_once` (watch.rs:1159-1178): one walk per noted reservation per flush, journal-cached, re-asked each flush (`ask_more`/`begin_flush`). | PARTIAL (EXEC: watch tests) |

## 4. Priority rules (user order P1..P6)

### P1 PB-14 (address arithmetic, overflow, whole-span bounds)
- Rule (contract E): L0 only on the 32-bit graphics reservation; WHOLE span
  [start,start+len) below 4 GiB (start+len <= 4 GiB, no overflow), len >= 16 MiB.
- Formal statement: the Lean core has NO bounded-arithmetic PB-14 theorem. Its
  `Span`/`Alloc`/`inAlloc`/`spanValid` (ZeroCopy.lean:1347-1383) are over unbounded
  `Nat`, so overflow and the 4 GiB bound are INEXPRESSIBLE there; PB-6
  (`pb6_crossing_refused`, :1366) is containment only. The PB-14 obligation is
  currently a CONTRACT-TEXT statement, not a MODEL theorem. (Model fix proposed, sec 8.)
- Rust site: `fn l0_span_allowed(start: u64, len: u64) -> bool`,
  crates/victory-gpu/src/shadow.rs:1370-1372, body
  `len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))`;
  `L0_DMA_MIN = 16 << 20` (shadow.rs:1037). Called from `try_open_low_l0_dma`
  (shadow.rs:1359-1368, guard at :1360).
- Boundary test (EXEC): `l0_dma_refuses_spans_outside_the_32_bit_reservation`,
  mod fox_zerocopy_tests, shadow.rs:13147-13155: exact-boundary control
  `l0_span_allowed(limit - L0_DMA_MIN, L0_DMA_MIN)` passes (:13149); crossing
  (:13150), start at 4 GiB (:13151), short (:13152), overflow (:13153) all refused.
- Correspondence: code <-> contract text EXACT. Code <-> MODEL theorem ABSENT (no
  bounded PB-14 in core). Evidence: CODE + EXEC. NOT REFINEMENT.

### P2 PB-3 (unique physical backing ownership)
- Rule (A): one live page in at most one imported home; contained request reuses;
  partial overlap falls back to copy.
- Formal: `assignHome`/`pb3_no_second_home` (ZeroCopy.lean:1263-1285), `resolve`/
  `pb11_direct_reuses` (:1294-1343).
- Rust: no canonical Backing->Home registry. The one-home discipline is enforced
  piecemeal: `private_whole` (inplace.rs:737-747, one MEM_PRIVATE RW region covering
  the span), `place_part` (inplace.rs:120-131), `lowprivate::make` refuses a page
  shown elsewhere (lowprivate.rs:18-21, :380), `home::classify` (home.rs:67).
- Correspondence: PARTIAL. The model's per-backing resolver is ABSENT; the impl's
  per-range placement rules keep the spirit but are not keyed by (sec,gen,off).

### P3 PB-4 (generation invalidation, stale handles)
- Rule (A): generation changes on destroy/recreate, unmap/remap, page replacement;
  handle reuse never turns an old home into a new backing.
- Formal: `Backing{sec,gen,off}` + `pb4_gen` (ZeroCopy.lean:59-77).
- Rust: `Slice{section:Arc<Section>, index:usize}` (xmem.rs:793-796). NO explicit
  generation field. Identity is (section object, page index); generation is IMPLICIT
  in section object identity and in remap clearing (`lowprivate::clear` :230,
  `back` :262; `title_virtual_free` keeps the protection record, xmem.rs:2698-2708,
  PB-17). A literal `gen` counter was NOT found.
- Correspondence: PARTIAL / UNKNOWN (no explicit generation; whether Arc identity
  fully discharges pb4_gen is not established).

### P4 PB-15 (concrete DMA eligibility predicate)
- Rule (E): direct only if !send_changed && !changes_only && (!allow_uav ||
  GPU-RO(run)) AND inside the opened span AND source PB-18-legal at the submit call.
- Formal: no single Lean predicate; the conjuncts map to `l0_run_allowed`-shaped
  guards plus ContractAccepts (the PB-18-legal conjunct).
- Rust: `l0_run_allowed` (shadow.rs:1625-1646):
  `has_heap && !changes_only && !send_changed && (gpu_ro || (!allow_uav && !written))
  && from<to && to<=len && from>=off && to<=off+span_len`;
  `card_l0_dma_allows` (shadow.rs:8518-8550) adds `epoch_ok` (:8535) and computes
  `gpu_ro = allow_uav && range_is_gpu_readonly` (:8529, range_is_gpu_readonly :1694).
- Correspondence: PARTIAL. The eligibility conjuncts are present (and `written` is
  an EXTRA belt-and-braces conjunct, stricter than the rule). The PB-18-legal
  conjunct is ONLY the optional epoch gate (default off, zero declarations), so it
  is NOT enforced by default. Evidence: CODE + EXEC (shadow.rs:14034-14066 tests).

### P5 PB-7/PB-8 (async lifetime and retirement)
- Rule (C): home alive until last referencing flight retires; GPU fence and CPU
  landing separate edges; fence authority = queue order + ordered retirement.
- Formal: `Flight`/`flightDone`/`noLiveRef`/`freeHome`/`pb7_*`
  (ZeroCopy.lean:1386-1427), `retireGuard`/`pb8_ordered_retirement` (:1429-1438).
- Rust: `l0_dma_let_go` (shadow.rs:1743+), `retire`/`retire_resource`
  (host.rs:821-845), FINISHED (host.rs:105,10625) vs landed_items (host.rs:7155).
- Correspondence: PARTIAL. Two edges are separate in the impl (matches pb7). The
  model's per-backing `freeHome` predicate is not the impl's per-heap let-go +
  global ticket; the let-go TIMEOUT path (retire + title mapping fails/retries) is
  unmodeled (gap b4). `mapping_done` name UNKNOWN.

### P6 PB-18 (source consumption and completion ordering)
- Rule (E, re-frozen): every copy consumes its submission epoch; a live read at GPU
  execution violates it when the title is told done and reuses before the card reads.
  Legal source only by (a) snapshot, (b) immutable, (c) admitted epoch (U_Lim).
- Formal: `Ladder`/`ContractAccepts`/`CompletionSafeL`/`VisibilityHyp`/`BookCoverage`/
  `PreventionMechanism`/`RelevantDone`/`SnapshotCreatedCorrect`
  (ZeroCopy.lean:745-1257); the two U_Lim conjectures (:1204,:1253).
- Rust: epoch gate optional + zero declarations (shadow.rs:8535,8422,14053);
  ring book observer (ringbook.rs:315,360,593); prompt canary bytes-only
  (shadow.rs:1584, send.rs:417); throttle level 0 clock (throttle.rs:13,569).
- Correspondence: ABSENT (enforcement of ordering). The model's prevention
  mechanism has no production discharger; coverage is U_Lim; relevant-done is U_Lim.
  MEASURED hazard: card canary FAIL (handoff 070512), contributor test
  (CONTRIBUTOR-MEMORY-REUSE-1). This is the open core of the whole effort.

## 5. Mismatch direction (a): formal items with NO implementation equivalent

- a1. `sync` as one atomic coherence event (ZeroCopy.lean:204). No single Rust call;
  coherence is a multi-stage pipeline (refresh -> take -> record -> exec) with
  DIFFERENT epochs per stage, or structural for placed homes. The model's atomic
  sync over-states what one call does.
- a2. `snapCreate` at the SUBMIT epoch with recheck (F6, :205-208, :1077). The impl
  snapshot is at TAKE time (send.rs:873-890), before the submit call, with no
  recheck/refuse+rebuild. The PB-23 flight-private snapshot is not built.
- a3. `PreventionMechanism` (F7, :1139-1141): a booked write PREVENTED in the window.
  Nothing in the impl prevents a write or give-back; the book counts (ringbook.rs:315,
  360) and the gate refuses admission (shadow.rs:8535). Different mechanism.
- a4. `RelevantDone`/`TitleKeysReuse` (F8, :1215-1225): no code establishes which
  signal authorizes reuse of a given source; at level 0 the frame token is a clock
  tick (throttle.rs:13). U_Lim OPEN.
- a5. `assignHome`/`resolve` canonical-home resolver (PB-3/PB-11, :1263-1343): no
  per-backing registry; placement is per-range feasibility (sec 4 P2).
- a6. ADMISSION guard in `Enabled`: the model guards only waitSignal; the impl's
  epoch gate (shadow.rs:8535) is an admission guard the model does not represent.
  (The model needs an admission predicate, not just a wait guard.)

## 6. Mismatch direction (b): implementation transitions ABSENT from the model
(The dangerous direction: an unmodeled writer or edge can falsify a refinement.)

- b1. CARD-ONLY GPU write. The model's `dmaWrite` writes mem AND cardMem
  (ZeroCopy.lean:191). A shader write to a card-home `shadow.buffer` changes cardMem
  ONLY; host mem is updated later at landing. There is NO card-only-write event in
  the model. A refinement claiming dmaWrite coherence would be falsified by any
  card-home shader write between record and land. (shadow.rs card side; land.rs:765.)
- b2. CONDITIONAL landing merge + lost-title-write. The model's `land b v` is a blind
  host write (:198). The impl `safecopy::merge` (safecopy.rs:181-235) writes only
  bytes where now!=held and can overwrite a NEWER title write when held is stale
  (the RING-PUTBACK lost-write mechanism, CONFIRMED by code, RING-PUTBACK-1 / handoff
  08:5x). PB-12 (no lost title write) is NOT formalized in the core, so the model
  cannot even state the invariant this transition must keep. MEASURED put-back
  0.02-0.06 MB/frame into a GPU-RO ring that should put back 0.
- b3. GUARD-FAULT blocking titleWrite. The model's titleWrite is instantaneous and
  unguarded (:189). The impl can fault a title store on a read-only guard, wait a
  pull fence, and re-apply it (`came_back`, lowprivate.rs:24-28; watch.rs:7507).
  `Enabled` guards only waitSignal, so a blocked/faulted store is unmodeled.
- b4. LET-GO TIMEOUT failure/retry edge. `l0_dma_let_go` on timeout RETIRES the heap
  and the title's mapping call FAILS and retries (shadow.rs:1737-1742). The model's
  `freeHome` is total (no failure/retry). An unmodeled failure edge.
- b5. SLOT-GONE fallback leaving the CURRENT submission stale. send.rs:944-950:
  if the heap is gone at record, the laid-out direct runs are NOT copied this
  submission; `card_l0_again` (shadow.rs:8488-8494) marks them dirty for the NEXT
  refresh. The model has no "abandon a laid-out copy + re-dirty" event; every
  copyRecord is followed by a copyExec of the same src/dst. This transition can
  falsify a CP-A25/PB-18 refinement (the current submission misses its update).
- b6. EPOCH ADMISSION gate as a transition. shadow.rs:8535 refuses admission based on
  `stable`; the model has no admission step (see a6). The gate's optional/default-off
  nature means the modeled prevention is not what runs.
- b7. PROMPT early-list reordering. `VICTORY_L0_PROMPT` sends direct runs in a list
  of their OWN, ahead of the submission's lists, with their own fence
  (shadow.rs:1064-1076; send.rs:909-920 prompt_runs/prompt_submit); the deferred list
  skips them (`took`). The model has ONE ladder per copy; two lists + an early fence
  + the skip are unmodeled. The canary also STALLS the submitting thread
  (send.rs:417-419), an observation effect with no model counterpart.
- b8. RING-BOOK LIVE replaces the watch ask. In `live` mode the written set comes
  from the book, not the kernel (`live_pages`, ringbook.rs:564-597; shadow.rs:7898-7916).
  The model's `ask` reads `s.dirty` (the kernel analogue). A book miss falls back to
  the watch (:583-591), but the information SOURCE differs and is unmodeled.
- b9. REPLAN re-ask. After a re-plan the write watch is re-asked
  (`refresh_from_writers`, HACKS1 P0-1, handoff 4c). No model event; a stale-bytes
  window for one submission is possible in the tree (rate unmeasured).
- b10. PLACED-HOME structural coherence (onion/garlic/home-ReBAR/WC_BAR). For these
  homes a titleWrite is card-visible WITHOUT a sync (placeonion.rs:1-15,
  placegarlic.rs:1-14, home.rs:1-9). The model requires `sync` for visibility
  (VisibilityHyp), so it OVER-constrains placed homes; a refinement that demands a
  sync event there would be falsified by the structural coherence. Conversely the
  model has no home-dependent coherence rule.
- b11. DWORD-granular "send changed" paths. `changes_only`/`send_changed` send only
  changed dwords (shadow.rs:1617-1619); the page-level watch cannot tell an X->Y->X
  store, which is WHY l0_run_allowed refuses them. The model's per-page dirty bool
  cannot express the X->Y->X blindness; the refusal conjunct is unmodeled.

## 7. The three known gaps, VERIFIED (not taken on trust)

- GAP 1 (epoch gate L0-only, optional, zero declarations; onion/ring/garlic bind live
  memory separately): CONFIRMED (CODE). The gate is `epoch_ok` in
  `card_l0_dma_allows` (shadow.rs:8535), whose only production caller is the send
  layout (send.rs:801). `l0_epoch_class` defaults off (shadow.rs:1663-1671).
  `declare_l0_stable` (shadow.rs:8422) has exactly ONE caller, the test
  (shadow.rs:14053); production declares ZERO immutable sources. `placeonion.rs`,
  `placegarlic.rs`, `home.rs` contain ZERO "epoch" references (grep count 0): their
  eligibility (classify/adoptable/placed_for) establishes placement feasibility only,
  with no consumption-before-reuse guarantee. Matches README section 7 (lines
  100-103). Each live-binding path needs its own guarantee.
- GAP 2 (missing-heap fallback leaves the CURRENT submission stale): CONFIRMED
  (CODE). send.rs:944-950 else branch: when `card_l0_dma()` is None at record, the
  direct runs are not copied; `card_l0_again` (shadow.rs:8488-8494) increments
  L0_NO_SLOT and calls `card_changed_runs` to mark them dirty for the NEXT refresh.
  The current submission's card bytes for those runs are NOT updated. The committed
  comment (send.rs:947-948) states this exactly. This is gap b5.
- GAP 3 (span check rejects crossing/overflow, exact-4GiB end passes): CONFIRMED
  (CODE + EXEC). `l0_span_allowed` (shadow.rs:1370-1372) uses `checked_add` (no
  overflow) and `end <= (1 << 32)` (inclusive). The boundary test
  (shadow.rs:13147-13155) asserts the exact-boundary span passes (:13149) and
  crossing/start-at-4GiB/short/overflow are refused (:13150-13153). A span whose
  exclusive end is exactly 4 GiB passes. NOTE: at the prior commit 6c73228 the check
  was only `start < 4 GiB`; the whole-span check is what 9207eb3 now carries.

## 8. First L5 milestone proposal (under the user's Verus direction)

TARGET (the default candidate is the right first target): the L0 span admission
predicate, P1 PB-14.
- Exact production function: `fn l0_span_allowed(start: u64, len: u64) -> bool`,
  crates/victory-gpu/src/shadow.rs:1370-1372, and its caller's guard
  `try_open_low_l0_dma` (shadow.rs:1359-1368, guard at :1360). Constant
  `L0_DMA_MIN = 16 << 20` (shadow.rs:1037). Boundary test
  `l0_dma_refuses_spans_outside_the_32_bit_reservation` (shadow.rs:13147-13155).
- Why it is right: small (3 lines), mostly PURE (no IO, no unsafe, no globals beyond
  the constant), already has lib tests with an exact-boundary control and must-fail
  cases, and is a genuine production gate (every L0 heap open passes through it).
  It is the smallest real subsystem where machine-checked refinement of the ACTUAL
  Rust is achievable. PB-6 one-allocation containment (`private_whole`,
  inplace.rs:737-747) is the natural SECOND step but touches VirtualQuery (an OS
  assumption), so it is not first.

FORMAL STATEMENT it should refine (PB-14 whole-span bound):
  `len >= 16 MiB  AND  start + len <= 2^32  AND  no u64 overflow`.
As a mathematical predicate over the integers:
  `L0_DMA_MIN <= len  /\  start + len <= 4294967296` (with start,len in [0,2^64)).
The Lean core does NOT currently state this (its Span/Alloc are unbounded Nat,
ZeroCopy.lean:1347-1383; PB-6 is containment only). MODEL FIX PROPOSED: either add a
bounded PB-14 span spec to the Lean architectural model, OR (preferred under the
Verus direction) keep Lean as the ARCHITECTURAL specification (PB-6 containment,
PB-14 as contract text) and let Verus own the u64 bounded-arithmetic obligation over
the ACTUAL function. Do NOT hand-rewrite `l0_span_allowed` as a separate Lean def and
prove a correspondence: that is MODEL CORRESPONDENCE, not L5 (user point 4).

ABSTRACTION FUNCTION must carry:
- concrete `start: u64`, `len: u64` -> mathematical integers (the u64 -> int embedding);
- the reservation bound `2^32` and the floor `L0_DMA_MIN = 16<<20` as spec constants;
- the overflow discipline: `checked_add` returns None on wrap, so the spec must be
  over UNBOUNDED integers (start+len) with the bound, not over wrapping u64 arithmetic;
- for the PB-6 second step: the allocation identity from `private_whole`'s
  VirtualQuery (BaseAddress, RegionSize, State=MEM_COMMIT, Type=MEM_PRIVATE,
  Protect=PAGE_READWRITE) -> the model's `Alloc{base,size}` and `inAlloc`.

THE FOUR CONDITIONS (user point 3), how this target meets them:
1. ACTUAL PRODUCTION FUNCTION: Verus spec/proof attributes attach to the real
   `l0_span_allowed` (or a Verus-annotated copy compiled from the same source under
   verification), NOT a manually rewritten twin. FLAG: if the toolchain cannot read
   the production crate directly and requires a re-expressed body, that is a
   DUPLICATED IMPLEMENTATION and must be labelled model correspondence, not L5.
2. EXPLICIT concrete<->abstract relation: the u64->int abstraction above, written as
   the refinement relation, not left implicit.
3. DELIBERATELY BROKEN impl FAILS: mutants that must fail verification, e.g.
   (m1) `end < (1<<32)` (rejects the exact-boundary span the test admits);
   (m2) `start + len` without checked_add (wrapping, admits an overflow span);
   (m3) drop the `len >= L0_DMA_MIN` conjunct;
   (m4) `start < (1<<32)` only (the OLD 6c73228 check, admits a crossing span).
   Each mutant must be REJECTED by the proof AND by the existing boundary test.
4. EXTERNAL ASSUMPTIONS documented and audited: `L0_DMA_MIN` value; `(1<<32)` as a
   u64 literal (= 4294967296, no overflow in the constant); u64 semantics; and, for
   the PB-6 step ONLY, the VirtualQuery/OS guarantee (outside the pure predicate).
   The pure predicate has NO hardware assumption; PB-13's H_Lim is not involved here.

METRIC (user point 5), production code elevated, by function and line range:
- `l0_span_allowed` shadow.rs:1370-1372: today CODE + EXEC (boundary test with
  must-fails). Target: REFINEMENT (Verus) of the PB-14 bound. NOT yet L5.
- `try_open_low_l0_dma` guard shadow.rs:1359-1368: today CODE (calls the predicate).
  Target: the guard inherits the refined predicate. NOT yet L5.
- `private_whole` inplace.rs:737-747: today CODE + EXEC
  (private_whole_over_two_adjacent_private_runs, inplace.rs:1574). SECOND step
  (PB-6), carries an OS assumption. NOT yet L5.
- Everything else in this note: CODE / MODEL correspondence only, NO refinement.
Progress is measured by these production ranges, NOT by theorem count.

## 9. UNKNOWN / not resolved (never guessed)

- The guest GPU-fence signal site (GX-A12, a fence value the TITLE can read) was not
  pinpointed in this baseline; `signaled`/`signal`/`waitSignal` map to the frame token
  (throttle) and an UNKNOWN guest-fence site. (grep of hle modules found fence only
  in dstorage.rs.)
- PB-4 explicit generation: no `gen` counter found; whether `Arc<Section>` identity
  fully discharges `pb4_gen` is UNKNOWN.
- PB-8 `mapping_done`: the name is not in this baseline; the ordered-retirement
  mechanism is the STARTED+queued ticket (host.rs:821), but the contract's exact
  `mapping_done` referent is UNKNOWN.
- The ring book's "third release site" (contract PB-18(c)): the only give-back hook
  found is ringhook.rs:233; the exact unhooked release site is UNKNOWN here.
- Which signal authorizes reuse of a given source during gameplay (F8 / PB-18
  relevant-done): U_Lim OPEN, not invented.
- Ring-book coverage (every take/write/give-back/release/read path enumerated and
  hooked with a positive control): U_Lim OPEN; the reader-via-watch gap is CONFIRMED
  (ringbook.rs:593-595) but full coverage is not established.
- Whether the refresh pipeline's per-stage epochs (refresh/take/record/exec) compose
  to the model's single `sync`/`snapCreate` epoch: not established (PARTIAL, sec 2).

## 10. What this note does NOT claim

- NO L5 (machine-checked implementation refinement) is established anywhere here.
- NO L6 hardware canary was re-run; MEASURED items are cited to prior notes.
- NO production behavior was changed; the baseline is read-only at 9207eb3.
- NO Lean file was edited; my copy was only re-checked (build + census exit 0).
- A matching function name is NOT L5. Every "EXACT" above is correspondence of a
  formal item to a production site at the CODE/EXEC level, not a refinement proof.
- The model is INADEQUATE where flagged (a1-a6, b1-b11, PB-14 bounded arithmetic,
  PB-12 not formalized); the fix proposed is a MODEL fix or a Verus obligation over
  the real Rust, NEVER a production change to match an inadequate model.
