# NEXT-VERSION-REFUTE-1: independent refute of the two next-version designs

Refuter ae2d20ee (CONDUCTOR step 3, lens: contract / data loss / cost / evidence / can-the-test-fail).
Documents only. No code, no cargo, no game, no network write, no worktree edit, no subagent.
Baseline verified read-only: `build-l5-pb14` HEAD = **8c2ad1e1de86b36af82b5caf7e20c96de27917a7**
(`8c2ad1e`, one commit past the L5 audit's `9207eb3`; the PB-14 span gate extracted into `l0_span.rs`).
`git status` clean. Every `crates/...` line below was re-read in that worktree. Paths are relative to
`crates/victory-gpu/src/` unless prefixed `victory-hle` or `host/`.

Sources used (holy-grail rule, per source):
- graphify-notes / graphify-code: the MCP tools are connected this session; the two designs already
  ran the topic queries and re-read every cite in 8c2ad1e. This refute used the code graph snapshot
  (`src-current`, c651a290e) for orientation only and re-read each decisive line in the baseline
  worktree directly (the snapshot is a different commit, so its lines were not trusted). The notes
  graph located RING-PUTBACK-1, L5-CORRESPONDENCE-1, L5-REFINEMENT-1, PERF-LAUNCH-1 and the board
  order lines (2879/2880), all read here.
- kit (GDKX 10.0.26100.9661): via `docs/contracts/` (zero-copy PB-1..22, MEM, WT, CP, GX, LD). No kit
  text reproduced; rule ids are our own. The wait scoping and the backing-generation stamp are
  host-side, on which the kit is SILENT; the console guarantees that decide correctness (LD-A1/A16,
  MEM-7, CP-A25, PB-4/7/8/12/13/18) are already paraphrased into the contract set.
- Exa: NOT used. No web fact decides a host shadow wait, a backing-generation stamp, or the atomicity
  of a compare-then-store against a guest CPU thread. The one D3D12 point (queue Wait on a
  CPU-signalled fence) is parked in the design and marked GUESS; nothing here rests on it.
- Prior MEASURED results cited to their notes (PERF-LAUNCH-1 run 20261202-230323; RING-PUTBACK-1 run
  085042), not re-run.

Labels: KIT / MEASURED / CODE / GUESS. Limits H_Lim / I_Lim / U_Lim per the HARD rule; PB-13 stays the
only H_Lim. A DO NOT BUILD or a park below is a cost/risk verdict (I_Lim), never an impossibility.

---

## VERDICTS (one word each, separately)

- **ALLOC-VERSION-WAIT-DESIGN-1 (orders 1+2): BUILD THE COUNT ONLY.**
  The generation stamping (order 1) and the per-allocation writer record (order 2) are sound in
  direction and the count-only-first staging is right. But the count stage's BUILD DECIDER is
  internally contradictory (A-P1-1), the writer record has NO population source for placed-copy GPU
  writes in this tree (A-P1-2, shared with L-P1-2), and the judgement plan omits the ROAD spot
  (A-P1-3). The scoped-wait behaviour stage (W1) must NOT build until those are answered in the text
  and the count is read. The count stage (C0) may build after the decider and the G3 staging are
  corrected. No P0.

- **LATE-UPLOAD-RACE-DESIGN-1 (order 3): BUILD WITH CHANGES.**
  The race enumeration is largely complete and the REFUSE/REBASE direction is correct, but the fix
  mechanism is NOT atomic against a concurrent guest CPU writer (L-P1-1): the land-time re-ask narrows
  the window, it does not close it, and the design claims it closes it. The must-fail control is blind
  to the residual window (L-P1-1b). The consumed interface contradicts the order-1+2 record (X-1/X-2),
  and the L0_PROMPT early-send path is missing from the enumeration (L-P2-1). The COUNT stage may
  build (it is genuinely count-only); the FIX arm must answer L-P1-1 and the interface contradictions
  in the text before code, per order 3 (correctness first). No P0.

Both designs are buildable in their count stages. Neither fix arm is ready: the late-upload fix does
not yet fully nail the race it is ordered to nail, and the scoped wait's prize decider would mislead
the build decision. The interface between them must be co-owned and reconciled before either fix arm.

---

## P0 findings

None. No finding makes either design unbuildable or provably data-losing in its count stage. The
serious gaps below are P1 (must be answered in the text before the fix arm, CONDUCTOR step 4).

---

## P1 findings, ALLOC-VERSION-WAIT-DESIGN-1

### A-P1-1. The count stage's build decider contradicts the honest-prize decomposition (CODE + MEASURED)
Sequence: sec 5.6 correctly decomposes the measured 7.0 ms settle (PERF-LAUNCH-1: card 6.7 ms +
landing 0.3 ms, ~0.96 waits/frame, all "title wrote" U6, ~2.7 pieces / 4.0 KB) and states that the
needed writer's OWN card work and the EARLIER-UNRELATED flights' card execution are NOT removable by
wait scoping (the card runs lists in queue order; the writer's GPU work finishes only after earlier
work). Only the unrelated earlier flights' CPU LANDING (a fraction of 0.3 ms) and multi-refresh
decoupling are removable. But sec 6's decider says: "if W2 earlier-unrelated **card + landing** is a
resolved share of the wait AND W3 several-allocations share is non-trivial, build the scoped wait."
The earlier-unrelated CARD time is exactly the part sec 5.6 says scoping cannot remove. So the decider
would green-light W1 on a large non-removable component. The count measures a quantity that is not the
prize, and the build decision keys on it.
- Why it matters: the measured wait is ~2.7 pieces, all U6 (writer still in the air). The removable
  fraction is at most a sliver of 0.3 ms plus decoupling. A decider that includes card time could
  spend a build cycle on a lever that buys ~nothing, against order 3 (correctness first, no perf fix
  until the race is nailed).
- Smallest fix: rewrite the decider to key ONLY on the removable parts: W2 earlier-unrelated LANDING
  ms (not card) AND W3 several-allocations-under-writer share, with a resolved non-trivial bar. State
  explicitly that W2 earlier-unrelated CARD is counted for attribution but is NOT a build trigger
  (queue order, PB-8). Mark the removable fraction UNKNOWN until C0, as sec 5.6 already does.
- Label: I_Lim (the decider is our choice; the card execution bound is a hardware ceiling on the
  prize, not an impossibility of scoping). The park-if-own-card-dominates outcome stays I_Lim.

### A-P1-2. The per-allocation writer record has NO population source for placed-copy GPU writes (CODE)
Sequence: sec 5.2 says the record is "Populated at DECLARE time (`Shadow::writing`/`gpu_writes` ->
`pending`/`flights.declare`, shadow.rs:6581-6603)". Two errors:
1. The wait (`wait_for_other_writers`, host.rs:11415) reads `flight.back`, which is built by
   `declared_writes` (host.rs:8857-8879) from `Step::GpuWrite` steps, pushed by `defer_gpu_write`
   (host.rs:13677-13688), called from `Shadow::gpu_writes` (shadow.rs:6314-6352). `Shadow::writing`
   (shadow.rs:6581) is the REFRESH-side pending/snapshot book, a DIFFERENT book; it is not the wait's
   source. The cite 6581-6603 is `writing`, not `gpu_writes` (6314).
2. `gpu_writes` RETURNS EARLY for a placed copy (shadow.rs:6320-6323): `if self.place.is_some() {
   list.forget_placed_constants(..); return; }`. The committed comment there says exactly: "In place
   the shaders write title memory itself ... another host copy of the same bytes (a title buffer
   inside this one with a copy of its own, a texture in it) is not told: the card's writes are not
   seen by write watching." So a placed copy's GPU write is NEVER declared into `flight.back`.
Consequence: the per-allocation record, if populated from the existing declaration, is BLIND to
placed-copy GPU writes. The hard cross-copy case (a placed copy P written by a shader in flight F,
and a non-placed copy B aliasing the same backing refreshed by a later submission) is not gated:
`under_others` (host.rs:5340) never sees P's write, so B's refresh reads pre-F title bytes. This is
the very hazard order 2's per-allocation record is meant to catch, and the design's population
mechanism does not cover it in this tree.
- Smallest fix: name the actual wait source (`gpu_writes` -> `defer_gpu_write` -> `Step::GpuWrite` ->
  `declared_writes` -> `flight.back`) and add a NEW declaration path for placed-copy GPU writes into
  the per-allocation record (or gate the aliasing refresh on the placed copy's flight fence directly).
  Do not claim the existing declaration populates the record for placed homes; it deliberately does
  not. The count stage's W2/W3 must count placed-copy writers separately, or they undercount.
- Label: I_Lim (our bookkeeping choice; `gpu_writes` could declare placed writes at a cost). Not H_Lim.
  PB-13 (the watch cannot see a DMA write) is the H_Lim floor; the declaration is the route around it,
  and that route is incomplete for placed copies today.

### A-P1-3. The judgement plan omits the ROAD spot and the write-too-late / read-too-early distinction (CODE)
Sequence: sec 11 names only the SHOP spot (-2029.14,-5326.99,5.98,0) noon 256 lists save data-9376,
plus "a close face pass". The HARD picture goals (skinning faces, RT flicker) are pass/fail at the
shop only. The user's order 4 (board 2879) and the brief require BOTH spots: the road save and coords
now exist (ROAD-TEST-KIT-1: spot (-2292,-5547,3,0) clock 12 on foot 256 lists, save data-9376 /
backup data-9376-backup-ringhost). The late-upload design's sec 8/10 carries both spots; this design
does not. Sec 11 also does not distinguish write-too-late from read-too-early or state that the road
artifact is unattributed.
- Smallest fix: add the ROAD spot row (both picture goals pass/fail, recorder on, mark KEEP, "not
  visible" stated where the scene shows no faces / no RT), and a line that the road artifact is NOT
  attributed without the late-upload + ladder counter evidence (consume the late-upload design's
  sec 8 distinguishing observation). A perf win regressing either goal at either spot is not a win.
- Label: I_Lim (a judgement-plan omission, correctable in the text).

---

## P1 findings, LATE-UPLOAD-RACE-DESIGN-1

### L-P1-1. The fix is REFUSE but NOT atomic against a concurrent guest CPU writer; "close the window" is an overclaim (CODE)
Sequence: the unifying invariant (sec 4) says the three authorities (generation, write-journal epoch
re-asked at the write moment, last-GPU-writer fence) "close the window at the write moment, which is
the only point that can refuse the actual store." For the CPU side the authority is (c) a land-time
watch re-ask + refuse bytes written since the source epoch. But:
1. The re-ask is per-PIECE, BEFORE the merge. The actual store is `safecopy::merge` (safecopy.rs:181),
   whose own doc (165-170) says "Title memory is read 32 bytes at a time, each just before what
   changes of them is stored ... the title's own threads may be writing those beside them." The store
   is a compare-then-store (`if title != now { store now }`, the sub-dword leg 193-203 and the
   `victory_safe_merge` block leg), NOT a CAS. There is a window between the re-ask and each per-dword
   store, and between the per-block title read and its store.
2. Nothing holds the title out during `land_card`. `land_card` (shadow.rs:8984) takes only
   `self.merging.read()` (8989). The `merging` RwLock (shadow.rs:244) is between the refresh-side
   `merge_under_writes` (write lock, 7436) and the landing (read lock); the guest's CPU stores take no
   such lock. For private write-watched memory the kernel watch is past-tense and does NOT block
   stores (L5-REFINEMENT-1 G3). For guarded view memory the store faults, but the fault handler
   journals and re-applies (`came_back`, watch.rs:6833) without taking `merging`. `reading_range`
   (watch.rs:7048, held by texback land_with at texback.rs:417) takes the MAPPING lock (prevents
   remap during the read), NOT a write-protection that blocks guest stores.
Concrete interleaving the fix does NOT close: re-ask at land says "no title write since epoch E" (or
names the written sub-ranges to skip); the merge begins; the title stores T2 into a dword AFTER the
re-ask; the merge reads that dword (T2), now = T1 (stale card / L0 live copy), T2 != T1 -> stores T1
over T2. Lost title write, MEM-7 / PB-12 broken, exactly the P1/P2 hazard, surviving the fix.
- Why it matters: order 3 is "nail the late-upload race ... or it will eventually overwrite newer GPU
  data." A fix that leaves a residual window does not fully nail it. The re-ask catches the bulk (the
  ~1 frame [refresh, land] window measured at 0.02-0.06 MB/frame), but the residual [re-ask, per-dword
  store] window is real and grows with piece size (a late block's window is the whole merge up to it).
- Smallest fix: make the store atomic and title-wins: per-dword CAS against the refresh baseline
  `held` (store `now` only if the title dword still equals `held`; if the title wrote anything newer,
  the CAS fails -> refuse). That closes the [read, store] window and is the precise "the card changed
  it AND the title has not written since" rule. Alternatively hold the title out during the
  compare+store (write-protect the range so guest stores fault and block until the landing releases),
  at a counted cost. Either way, qualify sec 4's "close the window" to the mechanism actually
  specified, or specify the CAS. The GPU side (b) is a WAIT and is correctly ordered; the atomicity
  gap is the CPU-side landing/upload store only.
- Label: I_Lim (the store could be a CAS or the range held out; a different implementation closes it).
  Not H_Lim. PB-13 is unrelated here (the watch DOES see CPU stores; the gap is atomicity, not
  visibility).

### L-P1-1b. The injected late-write must-fail control is blind to the residual window (CODE)
Sequence: MF1 / injection A (sec 6/7) injects a title store V2 AFTER the refresh epoch and BEFORE the
land, then asserts the counter sees `late_cpu > 0` and (fix on) the landing refuses. That injection is
caught by the piece-level re-ask, so MF1 PASSES even with the non-atomic merge of L-P1-1. There is no
control that injects a title store DURING the merge (after the re-ask, before the per-dword store). So
the must-fail suite would pass while the residual race persists: "would the test pass if the claim
were false?" Yes, for the atomicity claim.
- Smallest fix: add injection A2: a concurrent thread stores T2 into the piece WHILE `land_card` /
  `safecopy::merge` runs (after the re-ask), and assert the atomic store refuses it (title keeps T2).
  With the plain compare-then-store this MUST FAIL (T1 over T2); with the CAS it passes. This is the
  positive counterpart that proves the window is closed, not just narrowed.
- Label: I_Lim (a missing control, addable).

### L-P1-2. The consumed per-allocation record is not populated for placed copies (shared with A-P1-2) (CODE)
Sequence: sec 5 consumes order 2's `last_gpu_writer` for the upload wait (P4b/P6) and the landing
ordering. But the existing declaration (`gpu_writes`, shadow.rs:6314) skips placed copies (6320), so
`flight.back` and any record populated from it are blind to placed-copy GPU writes. The interim (ii)
(sec 5) uses `flight.back` + line order via `wait_for_other_writers`; that interim inherits the same
blind spot. A retry upload to a range a PLACED copy's in-air flight declares would not be gated,
because the placed flight's write is not in `flight.back`.
- Smallest fix: the interim and the final record must both add a placed-copy GPU-write declaration
  (see A-P1-2). Until then, state that P4b/P6 ordering covers non-placed card-home writers only, and
  count placed-copy writers separately. Do not claim the interim settle gates all in-air writers.
- Label: I_Lim.

### L-P1-3. The interface record contradicts the order-1+2 record (see X-1 / X-2 below)
The `AllocRecord` this design consumes (sec 5) lacks the CPU landing edge its own ordering rule
requires, and its key differs from the order-1+2 design's alternative key. Detailed in the interface
section. Smallest fix: co-own one record schema with the order-1+2 designer before either fix arm.

---

## P2 findings

### A-P2-1. C0's G3 stale-use counter needs the generation registry that V1 builds (staging)
Sec 6 G3 counts "a consumer about to use a placed resource whose backing gen would mismatch (count
only, no refusal)". Computing a gen mismatch requires the gen stamping (InPlace.gen / L0Dma.gen /
Placement.gen) that sec 10 puts in V1, not C0. So C0 cannot measure G3 without building V1's registry.
- Smallest fix: either C0 builds the gen stamping READ-ONLY (stamp at open, no refusal, no
  title-visible byte change) and G3 reads it, or G3 is deferred to V1's count arm. State which. The
  off = byte-identical claim holds either way (off = no registry, no counter); the on arm is
  host-bookkeeping only, but the staging must say the registry exists in C0.
- Label: I_Lim.

### A-P2-2. The scoping rule's "proceed with the ready refreshes" does not specify the submission split
Sec 5.4: "the submission proceeds with the ready refreshes and waits only for the not-ready ones' own
writers." A submission is one unit under the submission lock (CP-A18); its refreshes are copies into
card buffers read at submit. Proceeding with A's refresh while B's writer is still in the air implies
either splitting the submission or reordering refresh reads within it. The design does not say which,
and the measured wait is all "title wrote" (so `plan_from_writers`, host.rs:11460, returns
`Err(TitleWrote)` at 11464 and falls back to the wait; the card-served route is unavailable for the
measured case). Without a split, the thread still waits for B before submitting, so the decoupling
prize is not realized.
- Smallest fix: specify the mechanism (split the submission, or read ready refreshes then wait then
  read the rest) and its cost, or concede the decoupling prize is UNKNOWN and likely ~0 for the
  measured single-allocation-under-writer case. The count W3 (one vs several allocations under a
  writer) is the right measurement; tie the build decision to it, not to card time (A-P1-1).
- Label: I_Lim / U_Lim (the prize is unmeasured).

### A-P2-3. The same-copy exclusion must be preserved by the per-allocation key
`under_others` (host.rs:5360-5374) subtracts the refreshed copy's OWN declared ranges: a refresh of
copy A is not gated by A's own writes (the same-copy rule, board 460). A per-allocation record keyed
by backing identity (section,gen,offset) unifies aliases A and B over one backing. If the scoped wait
keys purely by backing and drops the per-copy exclusion, it would over-wait (a refresh of A gating on
A's own writer) or, if it keeps a per-copy exclusion while unifying the backing, under-wait the
cross-copy case. The design's "or by shadow id + gen" alternative (sec 5.2) is per-copy and would NOT
unify aliases, missing the cross-copy hazard the late-upload fix needs.
- Smallest fix: specify the key as per-BACKING (section,gen,offset) for the writer record, and preserve
  the same-copy exclusion as a per-refresh filter on top (a refresh of copy A still skips A's own
  declared ranges, but waits on another copy's write to the same backing). Drop the "or shadow id +
  gen" alternative, or label it insufficient for cross-copy ordering.
- Label: I_Lim.

### L-P2-1. The L0_PROMPT early-send path is missing from the race enumeration
Sec 2 enumerates P1-P8 but does not name `VICTORY_L0_PROMPT` (host/send.rs:909-920,
`prompt_runs`/`prompt_submit`), which sends the direct L0 runs in a list of their OWN, ahead of the
submission's lists, with their own fence; the deferred list skips them (`took`). L5-CORRESPONDENCE-1
b7 and L5-REFINEMENT-1 record this as a distinct unmodeled upload ordering. It is present in this
baseline (the code at 909-920 is live). Its early fence and its slot-gone fallback ordering differ
from the main submission's, so P1's mechanism covers the bytes but the ORDERING (an early prompt
flight vs a later main-list upload to the same range) is not enumerated.
- Smallest fix: add a path row (P9) for the prompt early-send: its live read at execution (P1
  mechanism), its own fence, and whether a later main-list upload or a retry can write the same range
  before the prompt flight's landing. Count it separately. The canary stall (send.rs:417-419) is an
  observation effect, not a fix.
- Label: I_Lim / U_Lim (the in-game rate is unmeasured).

### L-P2-2. Cite corrections (the mechanism is right, the line is wrong)
- Sec 5.2 / sec 3 cite `Shadow::writing/gpu_writes -> pending/flights.declare, shadow.rs:6581-6603`
  as the writer-record population. 6581-6603 is `writing` (the refresh-side pending/snapshot book).
  The GPU-write declaration that feeds the wait is `gpu_writes` (shadow.rs:6314) -> `defer_gpu_write`
  (host.rs:13677) -> `Step::GpuWrite` -> `declared_writes` (host.rs:8857) -> `flight.back`. Correct the
  cite and the mechanism (see A-P1-2 / L-P1-2).
- `send.rs:NNN` throughout is `host/send.rs:NNN` (there is no `crates/victory-gpu/src/send.rs`). The
  line numbers themselves verify (817 gate, 849 moves, 925 upload record, 942 live L0 record, 944-950
  slot-gone fallback). Correct the path prefix.
- Sec 2 P4 cites `shadow.rs:8481` for `card_l0_again` (correct) and `shadow.rs:2296` for `card_dirty`;
  the re-dirty is `card_changed_runs` (called at 8486). Verify the 2296 cite against the worktree (the
  function the retry's dirty ranges are taken at). Minor.
- Label: I_Lim (documentation precision; the underlying mechanism is confirmed present).

### A-P2-4 / L-P2-3. Count-only safety: the ON count arm has CPU overhead, state it as such
Both count stages are byte-identical OFF (no env read past a OnceLock, no counter, no log line) and
change no title-visible byte ON. But the late-upload ON arm adds a watch re-ask per landed piece
(the ask is ~2 ms/frame total today, PERF-LAUNCH-1; per-piece re-ask adds), and the alloc ON arm adds
registry reads. "Byte-identical" is about output BYTES, not timing. The late-upload design sec 10
already says the count overhead is UNKNOWN and not to claim a perf win from the count arm; the alloc
design should say the same for its registry reads. No counter requires a behaviour change to produce
its number (the re-ask is a read; `watch::writes`, watch.rs:1918, reads the journal/kernel, it does not
reset bits at ask time). The G3 staging (A-P2-1) is the one place a count needs a structure built
first; resolve it.
- Label: I_Lim.

---

## INTERFACE CONTRADICTIONS (the two designs must agree, attack #4)

### X-1. The consumed record lacks the CPU landing edge its own ordering rule requires
- ALLOC-VERSION-WAIT sec 5.2 / sec 7 record: `{gen, last_writer, writer_fence, writer_landing}`. The
  CPU landing edge (`writer_landing`, the relay's `landed_items` mark) is explicit, and sec 5.3 says a
  refresh that reads title memory needs the CPU edge (LD-A1), a card-served refresh needs the GPU edge.
- LATE-UPLOAD sec 5 `AllocRecord`: `{generation: u64, last_gpu_writer: Option<FenceRef>,
  writer_range: RangeSet}`. There is NO `writer_landing` / CPU-edge field. Yet sec 5 says "the landing
  orders itself after the last GPU writer's LANDING for the same range" and sec 4 P4b/P6 says the
  upload "waits for that flight's LANDING" (PB-7/SY-3, the two edges). The consumed struct cannot
  express the CPU edge the rule needs. A waiter resolving only `last_gpu_writer` (a fence) would
  proceed after the GPU fence but BEFORE the CPU landing, reading pre-merge title bytes: the exact
  PB-7 must-fail (reuse after GPU fence but before CPU landing).
- Smallest fix: one co-owned schema carrying BOTH edges: `{generation, last_writer_flight,
  writer_fence (GPU edge), writer_landing (CPU edge), writer_range}`. The late-upload landing/upload
  resolves the CPU edge for a title-memory read and the GPU edge for a card-served read, exactly as
  the alloc design's sec 5.3 already specifies. Adopt the alloc design's four-field record; drop the
  three-field `AllocRecord`.

### X-2. The record key differs: per-backing vs "or shadow id + gen"
- ALLOC-VERSION-WAIT sec 5.2: keyed by "(section,gen,offset) from ORDER 1, OR by shadow id + gen".
- LATE-UPLOAD sec 5: keyed by PB-1 identity (section, generation, page).
- The "or shadow id + gen" alternative is per-COPY. Two host copies aliasing one backing (the P1/P2
  cross-copy hazard, and the placed-copy case of A-P1-2) have different shadow ids, so a per-copy key
  would NOT unify them, and the late-upload landing ordering across copies would miss the shared
  backing. The per-backing key is required for the cross-copy ordering the late-upload fix consumes.
- Smallest fix: mandate the per-BACKING key (section,gen,offset) for the shared record; remove the
  per-copy alternative (or label it a count-only convenience that does NOT serve the cross-copy
  ordering). Preserve the same-copy exclusion as a per-refresh filter (A-P2-3), not as the key.

### X-3. The invalidation agreement is correct (not a contradiction, confirmed)
Both designs agree a remap that bumps the generation MUST also invalidate the writer/fence record
(ALLOC sec 7; LATE sec 5 "This fix relies on that invalidation; it does not re-implement it"). The
alloc design's sec 7 retires the old writer entry atomically under the mapping lock with the gen++,
and the pre-remap borrower (sec 3.4) keeps its old record to its fence (PB-8). This is consistent and
is the right interaction. Confirmed against `l0_dma_let_go` (shadow.rs:1736+, marks gone, waits
L0_IN_LAYOUT->0 and FINISHED>=target, then takes the slots) and the remap hook chain
(`title_memory_changed`, watch.rs:7403 -> `in_place_let_go`, shadow.rs:10407). No contradiction here;
the contradiction is the record SHAPE (X-1) and KEY (X-2), not the invalidation rule.

### X-4. The interim vs final record handoff is underspecified
LATE sec 5 interim (i) is a per-COPY generation counter on Shadow; interim (ii) is `flight.back` +
line order (the existing settle). The alloc design's gen is per-BACKING. If order 3 lands FIRST
(correctness first), the interim per-copy gen does not unify aliases, and the interim settle inherits
the placed-copy blind spot (L-P1-2). The handoff from interim to final must say how the per-copy
interim gen maps to the per-backing gen, and that the interim does NOT cover placed-copy writers.
- Smallest fix: state the interim's scope limit (non-placed card-home copies only) and the migration
  to the per-backing record; do not claim the interim nails the whole race.

---

## WHAT I TRIED AND COULD NOT BREAK

- The honest-prize FRAMING (ALLOC sec 5.6): scoping removes waiting on unrelated writers, it does not
  make the card finish sooner; the prize is at most a fraction of the 0.3 ms landing plus decoupling,
  UNKNOWN until counted, never the whole 7-9 ms. This is correct and matches PERF-LAUNCH-1 (card
  6.7 ms dominant, ~2.7 pieces). I could not break the framing; only the DECIDER that contradicts it
  (A-P1-1).
- The REFUSE/REBASE direction (LATE sec 4): preferring a refuse/rebase at the write moment over hoping
  the timing works is right; the three-authority decomposition (generation for remap, journal epoch
  for CPU writes, declared fence for GPU writes) correctly assigns each authority what the others
  cannot see. I could not break the direction; only the atomicity of the CPU-side store (L-P1-1).
- The PB-13 routing (both): the watch cannot see a GPU DMA write (MEASURED, card canary, the only
  H_Lim); tracking GPU writes by DECLARATION is I_Lim bookkeeping, not a way around the H_Lim. Correct.
  The declaration mechanism IS present for non-placed card-home copies (`gpu_writes` ->
  `defer_gpu_write` -> `flight.back`); I confirmed it. The gap is placed copies (A-P1-2), not the
  mechanism's existence.
- The generation invalidation requirement and the pre-remap borrower (ALLOC sec 3.4 / sec 7, PB-8):
  an in-flight flight keeps its old backing to its fence; a new lookup sees the new gen; the remap
  retires the writer entry with the gen++ under the mapping lock. Consistent with `l0_dma_let_go` and
  the remap hook chain. I could not break it.
- The Arc-identity analysis (ALLOC sec 3.6): Arc identity gives a generation-like guarantee for FRESH
  HLE lookups (a new allocation is a new Arc, `slice_at` returns the current one) but NOT for cached
  consumers, handle-value reuse, or page-number recycling. Confirmed against `Slice{section:Arc<Section>,
  index}` (victory-hle xmem.rs:793-796), the address-keyed registries, and `title_memory_section`
  handle-reuse retain (inplace.rs:410-417). Matches L5-CORRESPONDENCE-1 P3 (PARTIAL/UNKNOWN). Correct.
- The remap-path enumeration (ALLOC sec 2 R1-R10): R1 (XMemMapPhysicalPages, xmem.rs:1586, unmap 1637,
  map 2398), R2 map_kept, R3 scatter, R7 title_virtual_free, R8 lowprivate, R10 page recycling verify.
  Protection does NOT bump gen (class only, memclass GENERATION), commit does NOT bump (R9), placeholder
  coalesce keeps the standing run's gen (PB-17, the 12-02 reversal). I could not find a backing-changing
  path that wrongly bumps or wrongly keeps gen in the enumeration. The gen-absence claim is confirmed
  (no `gen` field in Slice; L5-CORRESPONDENCE-1 P3).
- The count-only-first staging and the off = byte-identical discipline (both): no env read past a
  OnceLock when off, no counter, no log line; the counters sit ahead of the existing store and change
  no byte. The injected controls run in the test harness, not the game; a game zero is trusted only
  after the injected case fired. Correct discipline. The gaps are the G3 staging (A-P2-1) and the
  missing during-merge injection (L-P1-1b), not the discipline.
- The road-artifact non-attribution (LATE sec 8): the road artifact is OPEN and UNATTRIBUTED; the
  late-upload counter (late_cpu/late_gpu/would_overwrite_bytes) non-zero on the affected region at the
  artifact frame distinguishes write-too-late from read-too-early (ladder/PACE_COUNT non-zero, late
  counter zero). The road save + coords now exist so it is testable. I could not break this; it is the
  right distinguishing observation, and the alloc design should consume it (A-P1-3).
- The missing-heap fallback staleness (LATE P4a / ALLOC gap b5): host/send.rs:944-950 leaves the
  CURRENT submission's card side stale, `card_l0_again` (shadow.rs:8481) re-dirties for the NEXT
  refresh. Confirmed by the committed comment ("This leaves the current submission's copy stale") and
  L5-CORRESPONDENCE-1 GAP 2 / L5-REFINEMENT-1 3.2. The K4 fix (copy the run the CPU way at record
  instead of only re-dirtying) is the right smallest fix for the CP-A25 duty gap. I could not break it.
- The texback P3 hazard (LATE sec 2 P3): `land_with` (texback.rs:413) reads title bytes at LANDING
  (446) only to keep uncovered bytes, tiles the GPU result over (467), writes via `copy_mapped` (481)
  or whole (432); NO submit-time snapshot merge, NO dirty/sent skip; `ticket.valid` (419) catches
  remap/free only, not a same-allocation rewrite; the `same` switch (428) compares against title read
  AT LANDING. Confirmed. The generation + snapshot + merge fix direction is right. I could not break
  the hazard's existence.

---

## Limits, labelled (HARD rule)

- H_Lim: PB-13 ONLY (GPU DMA writes do not set the CPU dirty bit; MEASURED, card canary). No new H_Lim.
  The card execution time of the needed writer is a hardware ceiling on the scoping prize, not an
  impossibility of scoping. The non-atomic compare-then-store is NOT a hardware limit; a CAS or a
  held-out range closes it (I_Lim).
- I_Lim (dischargeable): the non-atomic landing store (L-P1-1); the placed-copy declaration gap
  (A-P1-2 / L-P1-2); the contradictory prize decider (A-P1-1); the record shape/key mismatch (X-1/X-2);
  the missing road spot (A-P1-3); the missing during-merge control (L-P1-1b); the prompt-path
  enumeration (L-P2-1); the G3 staging (A-P2-1); the submission-split mechanism (A-P2-2); the
  same-copy exclusion under a per-backing key (A-P2-3). Each could be changed at a cost. None is
  declared impossible.
- U_Lim (OPEN): the removable fraction of the settle wait (UNKNOWN until C0, and the decider must key
  on the removable part only); whether the scoped wait's decoupling prize is realizable without a
  submission split; the in-game rate of the prompt early-send hazard and the placed-copy cross-copy
  staleness; whether the residual [re-ask, store] window fires in play (the during-merge injection
  would prove the mechanism, the game rate is unmeasured); whether Arc identity fully discharges
  pb4_gen (L5-CORRESPONDENCE-1 P3); the critical path (whether the settle wait holds the title,
  PERF-LAUNCH-1 UNKNOWN).
- Nothing here is L5. The PB-14 Verus milestone (L5-REFINEMENT-1) is separate; these designs are
  CODE + MEASURED correspondence, not a proof. Every "KEPT" in either contract map is a design target
  with a named must-fail test, not a verified implementation.

## Not checked / not claimed
- No run, no build, no cargo, no game, no network write, no subagent, no worktree edit. The baseline
  was read-only at 8c2ad1e (git status clean before and after).
- I did not re-measure the settle split or the put-back rate; both are cited to PERF-LAUNCH-1 /
  RING-PUTBACK-1. I did not re-run the Lean controls; L5-REFINEMENT-1's PB-14 result is model
  correspondence (c) + mutation controls, NOT L5, and is cited as such.
- The consumer enumeration (ALLOC sec 3.5) is largely complete; the LOOSE window-creation path
  (shadow.rs:11093-11118) is part of the LOOSE registry the design covers (invalidated by
  `in_place_let_go`), so not a missed consumer, but the gen re-validation of a cached window Arc should
  be confirmed explicitly in V1. I did not find a placed-resource consumer outside the design's table
  that is un-invalidated on remap.
- The picture-goal attribution (skinning faces / RT flicker) is a CANDIDATE via P3/P1/P2, not proven;
  the judgement plan decides. I did not attribute the road artifact.
- Next: CONDUCTOR step 4, answer every P0/P1 in the text with a named failing test each, then re-refute
  the changed designs. The two fix arms must co-own ONE record schema (X-1/X-2) before either builds.
