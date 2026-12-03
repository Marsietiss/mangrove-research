# PORT1-REFUTE-1: independent refute of the reconciled Port 1 direct-read host pool

Independent refuter (not the author). Documents only: no code, no cargo, no game, no network
writes, no subagents, no background loops, no worktree edits, nothing pruned. Every decisive
cite re-read in the baseline worktree, not taken from a graph snapshot or from the design.

BASELINE: build-l5-pb14 at 8c2ad1e1de86b36af82b5caf7e20c96de27917a7, git status clean, C: 25 GB
free. Cross-checked against PORT-MAP-VERIFY-1 (pin 6210d1f9, code-identical for the cited files).
DESIGN UNDER REFUTE: PORT1-RECONCILED-DESIGN-1.md (1158 lines).

SOURCES USED (holy-grail rule, per source):
- graphify-code: NOT used for line numbers. The brief requires verifying every cite in
  build-l5-pb14; direct Read/Grep of that worktree is the grounded route (the same choice the
  design and PORT-MAP-VERIFY recorded). The src-current snapshot is a different lineage.
- graphify-kit / kit (GDKX 10.0.26100.9661): consulted THROUGH docs/contracts/zero-copy.md
  (PB-9, PB-13, PB-18 read in full, lines 40/52/79-189) and the MEM/WT/CP/GX/LD rule ids the
  design cites. No kit text reproduced; rule ids are our own paraphrase. No kit binary run.
- graphify-notes: the topic notes are the named input documents; the load-bearing ones
  (PORT-MAP-VERIFY-1, HEAP-PROBE-BUILD-1, the contract) were read directly. WORKBOARD.md tail
  (lines 2917-2990) + MAX-MORNING.md read for newest-wins; the heap probe result (board 03:1x)
  and the user's gate-4a authorization (board 02:6x) are the newest facts and are carried.
- Exa: NOT used. Every fact here is local (our code, the kit-cited contract, the measured
  in-tree probe). No web fact was needed; no network writes made.

LABELS: KIT (console guarantee via a contract rule id), MEASURED (our run/probe, cited), CODE
(read in build-l5-pb14 at 8c2ad1e), THEIRS (reference package, unverified here), GUESS.
LIMITS: H_Lim / I_Lim / U_Lim per the HARD rule; PB-13 is the ONLY H_Lim. Nothing declared
impossible; a park is a cost/risk verdict (I_Lim). No em dashes, no kit text, no personal
handles, no local user paths (repo-relative code paths, W-relative doc names, worktree ids).

## VERDICT: BUILD THE COUNT ONLY

Stage A (count-only, VICTORY_HOST_POOL_COUNT) is buildable after the P1/P2 text fixes below; it
changes no byte and no behaviour. Stage B (the owner-registry refusal) is a correctness fix
INDEPENDENT of gate 4a and is buildable after its own lock-context P1 is answered and an
independent review reads the diff; the gate P0 does NOT block Stage B. Stage C's LIVE arm is
REFUSED: the design's central preventing mechanism (gate, frame-level origin hold) is refuted
by the FROZEN contract PB-18 as a per-chunk preventer (P0-1). The per-chunk give-back hold plus
write prevention that PB-18(c) requires is named in the design only as a "narrower alternative"
and is NOT built, so the live arm cannot be admitted. The economic case rests on an unmeasured
CPU credit that the measured probe makes unlikely to cover the bus cost of the mandated
whole-buffer unit (P1-4).

This is a cost/risk/unknown verdict (I_Lim / U_Lim), NOT an impossibility. The substrate,
registry, no-op and copy-out machinery still hand back. The live direct-read serve stays gated
until a per-chunk PB-18 mechanism is designed, built and refuted, and the net prize is measured.

## P0 FINDINGS

### P0-1. Gate (frame-level origin hold) is NOT a PB-18 preventer; the admission must-fail tests the wrong hazard (attacks 5, 6)

THE DESIGN CLAIM (sec 4.1, 4.6 item 1): gate (level 2) holds origin token T until T-1's present
mark LANDS, so every T-1 graphics-queue flight including ring-reading draws has executed and
landed; "the done signal is withheld until consumption is complete. This is a PREVENTER, not an
observer." Sec 4.6 recommends "ADMIT GATE as the live-arm preventer" if RelevantDone = origin,
the ring reads are graphics-queue, the cost is acceptable, and the must-fail demonstrates it.

WHAT IS CODE-CORRECT (verified, could not break): gate DOES wait for LAND, not just execute.
- throttle.rs:611-613 (2,true) -> origin_wait 359 -> origin_wait_for 366 (Want::Present, back=1).
  token = next-1 (378); finds the present whose plane token was T-1 (390-391); wait_frame_for
  435 -> book.wait_mark 445 -> card.wait_landed(mark) 448.
- HostCard::wait_landed 580 -> host::wait_landed 7176: waits until line.landed_items >= mark.
- The gate mark is STRONGER than the design's "present mark" wording: look_for (throttle.rs:240)
  Want::Present = present_mark.max(every flight mark of T-1 AND all older frames). So it covers
  all T-1 flights, not only the present.
- landed_items counts NON-WRITER flights too: landable (host.rs:4263-4265) returns the count of
  line items from the front whose fence <= host.fence.GetCompletedValue(); every flight (writer
  or not) signals the one host fence (host.rs:10993), and relay_land increments landed_items by
  the items taken (10650) after they are processed. So a ring-reading draw (a non-writer) IS
  covered once executed. The design's read-coverage claim is correct.

WHY THE CLAIM STILL COLLAPSES (KIT, FROZEN CONTRACT): docs/contracts/zero-copy.md PB-18, lines
175-178, verbatim in our own words: "FRAME-LEVEL SYNC IS TOO COARSE: PB-18 is a per-chunk rule.
Pacing (PresentX hold, ORIGIN GATING, present drain) bounds frames, not chunks: with even one
frame of CPU lead a ring chunk can be rewritten before the card reads it (holds whenever a chunk
is given back and taken again INSIDE ONE FRAME)." The contract names origin gating (gate)
explicitly as too coarse. PB-18(c) (lines 100-106) requires, BEFORE the submit call, a mechanism
that for every byte the run reads, from record to the reading submission's fence: (1) the chunk
is not given back and taken again (its give-back held to that fence), AND (2) the title does not
write those bytes while it holds the chunk. Gate provides NEITHER per-chunk guarantee.

CONCRETE SEQUENCE the design's must-fail does NOT test (the contract's named must-fail, line 180
"record, pause, reuse ring, resume"):
1. Frame N: the title takes ring chunk C, writes V1, submits draw L that READS C. L is queued on
   the graphics line; the card has not run it.
2. STILL INSIDE frame N (no origin boundary, no flip, no fence the title waited for): the title's
   own chunk pool gives C back and re-takes it for another pass of the SAME frame, writes V2.
3. The card runs L, reads V2. The earlier destination holds later bytes. CONFIRMED hazardous
   reuse (contract ladder line 165-167).
4. Gate ON: origin N+1 is held until N's present lands. But step 2 happened INSIDE N, before
   origin N+1 was ever requested. Gate holds the NEXT frame's origin; it does not hold C's
   give-back, and it does not stop the title rewriting C within N. The forbidden execution STILL
   occurs with gate ON.

THE DESIGN'S MUST-FAIL (sec 4.3) MODELS ONLY THE INTER-FRAME CASE: "frame N writes C (V1),
executes L; origin N+1 tick returns while L is queued; the title takes C FOR N+1, writes V2."
That reuse is keyed on origin N+1, which gate holds. So the design's must-fail PASSES with gate
ON while the intra-frame hazard (the contract's actual named case) remains. This is exactly the
CONDUCTOR failure "would the test pass if the claim were false": the must-fail tests a different
hazard than the one PB-18 forbids, so it can green-light an insufficient preventer.

The design's sec 3.3 item 1 STATES the per-chunk requirement correctly ("no give-back-and-retake
and no title write to the read bytes from record to the consuming fence"), and sec 4.5 names the
per-chunk give-back hold plus the write-prevention half. But sec 4.1/4.6 then offer frame-level
gate as the candidate that could meet it and recommend admitting gate FIRST. That is internally
inconsistent and contradicts the frozen contract. The per-chunk hold is NOT a "narrower
alternative" to gate; it is the REQUIRED mechanism, and gate is insufficient at any cost.

RelevantDone (attacks 6): the design correctly keeps it U_Lim and a prior dependency (sec 3.3
item 7, sec 8). But identifying RelevantDone = origin for INTER-frame reuse does NOT exclude the
INTRA-frame chunk-pool recycling, which is keyed on no frame signal at all. So admission cannot
be granted while the intra-frame hazard is untested, even if RelevantDone = origin is established
for the inter-frame case. The road ladder and the write-before-fence counter must see intra-frame
give-back-and-retake, not only origin-keyed reuse.

SMALLEST FIX (I_Lim, the per-chunk mechanism is buildable; U_Lim whether the title recycles
intra-frame on the road, unmeasured):
- Strike "ADMIT GATE as the live-arm preventer" (sec 4.6 item 1). Gate may be evaluated as a
  COARSE run-ahead/cost bound in the four-arm experiment, but it is NOT a PB-18(c) preventer and
  cannot admit the live arm. State the contract ruling (zero-copy.md:175) in sec 4.1.
- Promote the per-chunk give-back hold (PB-18(c)(1)) + write prevention over the read bytes
  (PB-18(c)(2)) from "narrower alternative" (sec 4.5) to the REQUIRED preventer. It is unbuilt;
  its own design + refute is a prior dependency of Stage C's live arm.
- Add the intra-frame must-fail to sec 4.3: record L reading C, pause L queued, give back and
  re-take C and write V2 WITHIN the same frame before L executes, resume -> L reads V2. Gate ON
  MUST still report the violation (proving gate does not prevent it); the per-chunk hold ON must
  prevent it. Name it contract_pb18_intra_frame_retake_not_prevented_by_origin_gate.
- The RelevantDone procedure must separate inter-frame (origin-keyed) from intra-frame
  (chunk-pool-keyed) reuse; a write-before-fence positive control must inject the intra-frame case.

CLASS: I_Lim (the per-chunk mechanism is buildable; gate's read-coverage is real but insufficient)
+ U_Lim (whether the title recycles a chunk intra-frame on the road is not measured). NOT H_Lim.
PB-13 stays the only H_Lim. The contract is FROZEN (PB-18 line 79-82); changing it needs an audit
or a measured ladder outcome, not a design preference.

## P1 FINDINGS

### P1-1. The copy-out fallback's RO window is conditional on keep; the keep=false path can lose a guest write during the copy, and the must-fail does not inject a concurrent write (attack 3)

VERIFIED (could not break): the wired sequence (sec 3.2) matches xmem/lowprivate.rs `fn back`
262-373 EXACTLY: let-go 272 (under PHYSICAL only, comment 267-271), remapping_in 275, going-back
lease 280 before the run leaves RUNS, run(false) 282, unmapping 283, RO 288, copy_page(out=true)
294, PAGES_AT removal 290-293, COPIED_OUT 296, shown.forget 298-301, VirtualFree(MEM_RELEASE |
MEM_PRESERVE_PLACEHOLDER) 304, failure restore 309-335, keep=true re-map 338-351, keep=false
holes 361, drop(changing) 371. Error 87 holds only while the heap stands (inplace.rs:33-36), so
the let-go-first cure is real (I_Lim, correctly re-labelled).

THE GAP: line 288 is `let guarded = keep && VirtualProtect(..., PAGE_READONLY, ...) != 0`. The RO
window exists ONLY when keep=true. The pool region is RW private with NO guards and NO write
watch (the design's WT-A1 claim: title writes never fault while it stands). came_back (watch.rs:
6833) is called only on a FAULT (write fault 7652, read fault 7496); it waits via again_after_change
(~1 s bound, 6812) and re-checks writable. With keep=true the RO protect makes a title write fault
-> came_back defers it -> it lands in the re-mapped views. SAFE. With keep=false there is NO RO
protect and NO guard, so a title write does NOT fault:

CONCRETE SEQUENCE (keep=false let-go path):
1. back removes the run (263), lets the heap go and waits its flights (272). No card access in air.
2. copy_page copies the region's bytes into the section pages (294). The region is still RW.
3. A title thread writes V to the region BETWEEN 294 and 304. No RO, no guard -> no fault ->
   came_back never runs -> V lands in the private region.
4. VirtualFree(MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER) (304) releases the region. V is LOST; the
   section pages hold the pre-V bytes copied at 294.

The design's must-fail contract_pb12_13 (sec 3.2) writes V BEFORE forcing REGRESSED, then asserts
V survives. It does NOT inject a write DURING the copy window, so it PASSES even though the
keep=false window loses a concurrent write. The design notes "conditional on keep" (sec 3.2 step
4) but never addresses the keep=false hazard or specifies which keep value the pool uses.

SMALLEST FIX (I_Lim): the pool's copy-out must make the region RO (or guard it) for the WHOLE copy
window regardless of keep, so a concurrent title write always faults and came_back defers it; OR
prove keep=false is never used for a range the title can still write (it is: clear() 247 uses
keep=false for "unmapped or mapped over whole", and WT-A1 allows a write at any moment). Add a
must-fail that injects a write BETWEEN copy_page and VirtualFree and asserts it survives (lands in
the re-mapped views or the section pages), for BOTH keep values. Specify the pool's keep value and
where a deferred write lands when the range becomes a placeholder.

### P1-2. The registry retire is not uniformly "under PHYSICAL", and the let-go flight wait must not be held under the registry leaf lock (attack 2)

VERIFIED (could not break): private_whole (inplace.rs:737-747) is a pure VirtualQuery (MEM_COMMIT,
MEM_PRIVATE, PAGE_READWRITE, region covers span) with NO owner check; a pool-owned range passes it.
try_open_low_l0_dma is called FROM copied_buffer (shadow.rs:10698, def 1356), the copy-fallback
path, so a refused pool range can open a SECOND heap. The buffer path tries onion before inplace
(10548 vs 10571); the window path tries inplace before onion (11093 vs 11102). The hazard is real
(PORT-MAP-VERIFY P0-1 CONFIRMED). The 10 consumer groups (sec 3.1) match PORT-MAP-VERIFY sec 2.

CONSUMER COMPLETENESS (attack 2, searched): the only paths that open a heap ON A TITLE ADDRESS are
inplace::open (235 OpenExistingHeapFromAddress Region / 236 ...Address1 Part), placeonion, and the
L0 per-run fallback (place_part -> open Part). All are in the consumer list. inplace::open_section
(278-300, the section-by-view path at 293) opens on a SECTION or a view of it, NOT on the pool's
private allocation, and is probe-only in production (comment 257-259). bufferheaps.rs:472,
pool.rs:674, texture.rs:2505, indirect.rs CreatePlacedResource are on HOST-CREATED heaps, not title
address ranges. So I could NOT find a missed consumer that opens a second heap on the pool range.
The list is complete for the pool's private backing. (Precision: name open_section as a
backing-open path the registry would consult if the pool ever used a section, which it does not.)

THE LOCK GAP: the design (sec 3.1) says "a remap that bumps generation MUST retire the owner entry
atomically under the mapping lock (PHYSICAL)". This is NOT uniform:
- The remap/unmap path (title_memory_remapped 7118 / unmapping 7133 -> title_memory_changed 7403
  -> title_memory_freeing 7413) runs under PHYSICAL on the mapping-change path.
- The FREE path (title_virtual_free 2698, plain release/decommit 2720-2737) does NOT hold PHYSICAL:
  the physical() borrow at 2702 is a temporary inside the lowprivate condition; title_memory_freed
  (2722) is GUARDS-only (confirmed by the LOCK-FREE-PORT-REFUTE finding, board 01:7x). So a retire
  on the free path is under GUARDS, not PHYSICAL.
- The existing gen (REMAP_EPOCH, watch.rs:7093) is an atomic fetch_add in remap_invalidate (7101),
  called at the START of remapped/unmapping (7119/7137), BEFORE title_memory_changed/freeing. So
  the gen bump and the retire are SEPARATE steps today, not one atomic operation.

The proven order (LOCK_ORDER + the LOCK-FREE refute): PHYSICAL -> stripes(W) -> {TICKETS,lazy,
RANGES,VIEWS} -> LOOSE/BUFFERS -> VP_STRIPE -> GUARDS. A leaf registry RwLock taken under PHYSICAL
(remap), GUARDS (free) and LOOSE/BUFFERS (lookups) adds only DOWN edges to a leaf: NO new cycle,
PROVIDED the registry is a true leaf (takes nothing else while held). So the atomicity claim is
achievable, but it comes from the REGISTRY lock (gen++ and owner removal under one leaf take), not
from "PHYSICAL". The design's "atomically under the mapping lock (PHYSICAL)" is imprecise.

THE DEADLOCK RISK: sec 3.1 RETIREMENT says the pool freeing hook "retires the owner entry + lets
go the pool heap (waits flights to the 5 s bound)". If the let-go flight wait (up to 5 s,
shadow.rs:1766) is held UNDER the registry leaf lock, and a landing or a lookup consults the
registry, that is a deadlock or a 5 s convoy on a leaf lock. The copy-out fallback (sec 3.2)
correctly runs the let-go wait under PHYSICAL only with no landing lock held (back comment
267-271), but sec 3.1 conflates the registry retire with the let-go wait.

SMALLEST FIX (I_Lim): state that the registry retire is a SHORT leaf operation (gen++ + owner
removal under the registry lock, atomic w.r.t. lookups), and the heap let-go flight wait runs
OUTSIDE the registry lock (under PHYSICAL only for the copy-out path, per back 267-271). Correct
"under the mapping lock (PHYSICAL)" to "under the registry leaf lock; the outer lock is PHYSICAL
on the remap path and GUARDS on the free path". Add a must-fail that a landing consulting the
registry while a retire waits flights does NOT deadlock (the wait is outside the leaf lock). The
registry remains acyclic (PB-9, zero-copy.md:40).

### P1-3. Stage C lists the GPU readback canary and the pieces 3/4 bus probe as build gates, but they can only be produced by RUNNING the built Stage C (attack 8)

Sec 5 Stage C is "GATED ON ALL OF (NOT built blind)", including item 4 (the epoch witness: the GPU
readback canary arm clean) and item 6 (the pieces 3/4 bus-cost probe admitting live serve). But:
- The GPU readback canary (sec 3.3 item 4) witnesses the LIVE read of the SUBSTITUTED unit. With
  the live arm OFF there is no substituted live read to witness. So the canary needs Stage C's
  substitution built and running in a diagnostic arm.
- The pieces 3/4 bus probe measures the LIVE bus-read cost of 3/4 (sec 4.4: an intervene A/B, Coz
  cannot speed a card-bound wait). That needs the live serve built.
So items 4 and 6 are OUTPUTS of running the built Stage C, listed as preconditions "NOT built
blind". As written this is circular: Stage C is gated on a witness that only Stage C can produce.

The other gates ARE producible before the build: Stage A census (item 1), Stage B registry (item
2), gate 4a closed (item 3, from the RelevantDone procedure + a synthetic must-fail), the road
ladder (item 5, a Stage A count run with the live arm OFF, sec 5 Stage A), the ms bar (item 7, the
count stage), the pacing sign-off (item 8, the four-arm experiment). The epoch_violations and
write_before_fence COUNTS (part of item 4) come from the ringbook observer, which hooks the
title's ring operations regardless of our serve route, so they are Stage A outputs. Only the GPU
readback CANARY and the BUS PROBE need the built live serve.

SMALLEST FIX (I_Lim): split Stage C into C-build (gated on items 1,2,3,5,7,8 + the observer counts)
and C-live-admission (gated on the GPU readback canary arm + the bus probe, produced by running
C-build in SEPARATE diagnostic arms, never the measured arm, sec 7). State the sequence: build ->
canary/bus diagnostic arms -> measured admission. Then no gate is circular. The design's sec 3.3
("count/canary VALIDATE, they never LICENSE") and sec 7 (the canary is a separate arm) already
imply this; make the build-vs-admission split explicit so "NOT built blind" does not read as a
precondition on the canary.

STAGE B INDEPENDENCE (attack 8, verified): Stage B (the registry refusal) is independent of gate
4a. Refusing a second home on an owned range CAN change title-visible routing on its own (a range
that today might open a second heap is instead served by the first owner or copied), and that is a
behaviour change requiring its own review. But it does NOT newly enable a direct read: it
preserves the first owner's existing serve or fails closed to copy. It is a net correctness fix
(the second-heap hazard removed), not a new epoch hazard, so gate 4a does not gate it. Nuance: the
refusal should fail closed to COPY when the first owner's serve is an unadmitted direct read,
rather than blindly routing more ranges through the measured-FAIL live L0; the design says
"fail-closed to the existing owner's serve, or to copy" (sec 3.1) and should prefer copy for an
unadmitted serve. Stage B is buildable after P1-2 + review.

### P1-4. The economic case rests on an unmeasured CPU credit the probe makes unlikely to cover the bus cost of the mandated whole-buffer unit; the ms bar is on the gross share, not the net (attack 9)

MEASURED (HEAP-PROBE-BUILD-1.md, our 5080, board 03:1x, GPU-ONLY):
- A ~= B at every swept m, both classes: heap TYPE (imported vs native) is NOT our lever. The
  ownership explanation collapsed (the contributor's winning host pool IMPORTS its own allocation
  through the same OpenExistingHeapFromAddress our onion uses). Their 35 -> 25 is a STACK delta at
  the beach (rdma1/2 vs rbase1), incl unbooked 3/4. THEIRS, not ours.
- ring-27MiB: R_host 0.0218 ns/byte, R_VRAM 0.0012, C_DMA intercept 0.0005 ms.
- registered-174MiB: R_host 0.2275 ns/byte (~10x the ring per byte), R_VRAM 0.0010. The m=1 host
  read is ~53 ms (~3.6 GB/s); the copy slope is ~0.01816 ms/MiB (~55 GB/s), so 174 MiB copies in
  ~3.2 ms GPU. EMPIRICAL crossover m=1 for BOTH classes: COPY WINS ON GPU COST AT EVERY SWEPT m>=1.
- The 10x per-byte and the L3-residency explanation are GUESS; the synthetic sweep is not the
  workload (limit 4); the real per-region multiplicity is unmeasured (the census). GPU-ONLY: the
  TOTAL pivot needs the count arm's CPU credit; the probe alone cannot pivot the live route.

THE TENSION: the design's live unit is the WHOLE registered buffer (ring+3+4, 0xae00000 = 174 MiB)
or the whole 0xb900000 reservation, NOT the ring alone (whole-buffer eligibility, PB-6 one
allocation, sec 5; the ring-alone serve is descoped to Stage D). The probe's 174 MiB live read at
m=1 is ~53 ms GPU vs ~3.2 ms copy. The CPU removal credit (the pool's asking+guard+compare share)
is at most a few ms (our whole asking is ~2.0-2.2 ms median of a 4.1-4.8 ms submit wait, board
medians ~3.1-3.4 ms; the pool's share is a fraction, UNMEASURED until the count stage). So for the
mandated 174 MiB unit the net (CPU share - bus cost) is almost certainly a large LOSS at m=1. The
cheap part is the ring (27 MiB, ~0.6 ms live GPU at m~1), which the whole-buffer correctness rule
FORBIDS serving alone. The correctness constraint and the economic case pull opposite ways.

The bus probe (item 6) refuses 3/4 if many-times (K13: THEIRS 1e1d4db in host 91-100 ms). Pieces
3/4 are ~147 MiB of the buffer and GPU-writable. If refused, whole-buffer granularity means the
registered buffer is NOT substituted and the ring does NOT gain the direct read: NO prize. The
design acknowledges this (sec 5 Stage C ships count-only/refused-live), so the most likely outcome
is a refused live serve, not a win.

THE MS BAR IS ON THE WRONG QUANTITY: sec 4.4 / sec 5 item 7 gate the run on the GROSS pool
asking+guard+compare share > 1.5 ms. Passing it does NOT establish a net win, because the bus cost
(the probe shows it is large for 174 MiB) is not subtracted. The net is judged later (sec 7: the
matched-draws CI excludes 0 at the shop AND no card-bound regression at the heavy spot), so the
structure is coherent (ms bar = necessary pre-filter, A/B + card meter = the net gate), but the
design should not present the gross ms bar as evidence the substitution is worth a run when the
probe's GPU result points the other way.

RULING: the economic case is coherent ONLY as an unproven hypothesis resting entirely on the
unmeasured CPU credit. The probe's GPU-cost result (copy wins at every m; 174 MiB m=1 ~53 ms live)
combined with the whole-buffer eligibility makes a net win for the mandated unit very unlikely,
and the likely outcome is the bus probe refusing 3/4 -> no substitution -> no prize. This is a
cost verdict (I_Lim), NOT an impossibility; the count stage and the real-multiplicity census could
still show a cheap unit, and the ring-alone per-range serve (Stage D) is the route that would
capture the cheap part if whole-buffer granularity is ever relaxed.

WHAT WOULD FALSIFY IT (name it in sec 8): measured pool CPU share <= live bus-read GPU cost at the
real workload multiplicity (the probe's 174 MiB m=1 ~53 ms already exceeds any plausible CPU
share); OR the bus probe refuses 3/4 (then no prize by whole-buffer granularity); OR the
card-meter A/B shows a card-bound regression at the heavy spot. SMALLEST FIX: state the ms bar is
a pre-filter on the gross share, the NET (share - bus cost) is the decision quantity, and
pre-register that the probe makes the whole-buffer live serve likely net-negative; do not promise
a prize before the count arm's CPU credit and the real multiplicity are measured. Their 35 -> 25
stays THEIRS and must be reproduced on the combined baseline (sec 8), not assumed.

## P2 FINDINGS

### P2-1. The eight registrations run on the RESERVATION call; the per-piece commits return early at 172 and only record memclass at 171 (attack 4)

VERIFIED (could not break the enumeration): the eight exist at the cited lines, xmem.rs:255
title_memory_allocated, 257 track_virtual, 260 note_protection, 262 lowprivate::reserved, 269
title_memory_protection/memclass, 275 title_memory_onion, 289 title_memory_write_combined, 292
allocclass::note. Substitute-and-continue (garlic-style 213-230) is the right wiring (an early
return at 144 would skip them).

THE PRECISION: the gate at 144 fires for the RESERVATION (base null, size >= 64 MiB, kind 0x42000,
no MEM_COMMIT). On that call: #1 runs (!placeholder), #2 track_virtual is GATED OFF (asked_kind &
MEM_COMMIT == 0), #3 runs, #4 lowprivate::reserved runs but MUST be suppressed for the pool
(mutual exclusion, sec 3.1), #5 memclass runs, #6 onion GATED OFF (no MEM_COMMIT), #7
write_combined runs only if asked & 0x400, #8 allocclass runs. The PER-PIECE commits (kind
0x20406000, base non-null) hit the placeholder branch 166 -> REPLACE_PLACEHOLDER 168 ->
title_memory_protection 171 -> return base 172. They run ONLY #5-equivalent (memclass at 171,
reserve=true), NOT the other seven. So "substitute-and-continue runs ALL eight on the pool
address" (insertion #5) is true for the reservation only.

The ring's GPU-RO class IS established (the piece commit's memclass note at 171 feeds
range_is_gpu_readonly, shadow.rs:1687), so the GPU-RO gate is NOT blind. But the WC raw bit
(#7, 289) fires only if the RESERVATION asked WC; the piece commits do not reach 289. For a
placed_card serve (no copy/land) WC_BAR/unified_back/attr_skip do not apply, so this is moot for
the served unit; for a REFUSED piece that stays on the copy route those consumers read the WC
class, and the census must confirm the per-piece class records (via 171) feed them. The design's
sec 3.4f acknowledges #2/#4/#6 but lists #7 as needing the asked protect without noting it is
conditional and does not fire for the piece commits.

SMALLEST FIX (I_Lim, precision): state that the eight run on the reservation call; the per-piece
commits take 166-172 (memclass at 171); the census confirms the reservation's asked protect (WC?)
and that the per-piece GPU-RO/WC class records feed range_is_gpu_readonly and the copy-route
consumers for refused pieces. The must-fail HT-NOOP-SEMANTICS ("the asked class MUST be recorded")
is satisfied at 171/269; keep it.

### P2-2. The gate mechanism is inert without relay, and the design never names this dependency (attack 5)

VERIFIED: host::landed_items (7155-7159) returns u64::MAX without relay(); line_mark (7164-7167)
returns 0; wait_landed (7176-7179) returns true immediately. So without relay the present mark is
0, wait_landed never waits, and gate is a CLOCK TICK (no prevention). relay() (host.rs:4181) =
late_stage() > 0 && shadow::relay(); shadow::relay (2699) defaults ON (VICTORY_RELAY launch_var
default "2", shadow.rs:2674) unless keeps(); late_stage (4091-4105) defaults to 3 when relay is on
and VICTORY_LATE_WAIT is unset, but returns 0 if VICTORY_GPU_TIMING is set. So gate is live in the
default config, but it is SILENTLY inert if an arm sets VICTORY_RELAY=0, or keeps(), or
VICTORY_GPU_TIMING. The four-arm experiment (sec 4.4) does not name holding relay constant.

SMALLEST FIX (I_Lim, precision): sec 4.1 must state that gate's wait_landed requires relay ON
(and late_stage > 0); the four arms must hold VICTORY_RELAY=2 and keeps OFF and VICTORY_GPU_TIMING
unset identically, else the preventer ON arm is silently a clock tick and the must-fail difference
vanishes. Add an instrument-live positive: the ON arm shows origin wait held > 0 (calls-seen), so
a zero-hold ON arm is detected as inert, not as "prevents".

### P2-3. The MOST=250 ms give-up escape is not in the preventing-mechanism claim or the must-fail (attack 5)

VERIFIED: MOST = 250 ms (throttle.rs:59); every wait is bounded and counted when it gives up
(doc 45-47). wait_frame_for 448: card.wait_landed(mark, until) returns false on timeout; held(...,
!landed, ...) sets gave_up; frame_wait returns and the origin IS handed out. So in a card-bound
scene (>250 ms to land T-1), gate GIVES UP and hands origin T to the title WITHOUT T-1's reads
landing. The causal chain (sec 4.1 "origin T withheld until T-1's present landed") is a BOUNDED
hold, not an absolute preventer. Sec 4.4 counts give-ups, but sec 4.3's must-fail and sec 4.1's
claim do not address the give-up case.

SMALLEST FIX (I_Lim): state that gate's guarantee is conditional on no give-up; a give-up permits
the forbidden reuse even with gate ON. The live-admission criteria must require give-ups = 0 on
the road (or name the residual hazard), and the must-fail should include a forced-timeout case
(the card held > MOST) showing the origin is handed out early. This compounds P0-1: even the
inter-frame coverage gate claims is bounded.

### P2-4. The precision correction is correct, but the reservation-vs-placeholder wording is loose (attack 1)

VERIFIED (could not break the correction): PAGES_2M = 0x2000_0000 (xmem.rs:98), PAGES_64K_BIT =
0x40_0000 (100), PAGES_64K = 0x2040_0000 (101). Reservation kind 0x42000 = MEM_RESERVE(0x2000) |
MEM_RESERVE_PLACEHOLDER(0x40000); 0x42000 & PAGES_64K == 0, so placeholder (166) is FALSE; it is
a normal VirtualAlloc2 (216) MEM_RESERVE_PLACEHOLDER reservation, write-watch omitted because the
placeholder bit is set (190-192). Piece commit 0x20406000 = PAGES_64K | MEM_RESERVE |
MEM_REPLACE_PLACEHOLDER(0x4000); & PAGES_64K == PAGES_64K and no MEM_COMMIT, so placeholder TRUE
-> 168 REPLACE_PLACEHOLDER -> 171 title_memory_protection -> 172 return base. The gate at 144 is
UPSTREAM of 166, so it intercepts the reservation regardless of branch. The design's precision
correction is RIGHT and the interception point does NOT shift. The "already a no-op keyed on bare
0x20406000" claim is correctly REFUTED as literal (the constant is absent; the real no-op is
REPLACE_PLACEHOLDER return-base).

THE LOOSE WORDING: sec 3.4f #6 and insertion #5 say "the pool reservation is a placeholder, so
onion is not called for it". Onion (274) is gated on asked_kind & MEM_COMMIT != 0, NOT on the 166
placeholder branch. The reservation 0x42000 does NOT hit the 166 placeholder branch (that is the
whole point of the correction); onion is skipped because there is no MEM_COMMIT. The conclusion
(onion not called) is correct; the reason given conflates the host MEM_RESERVE_PLACEHOLDER kind
with the 166 PAGES_64K placeholder branch. SMALLEST FIX: say "the reservation has no MEM_COMMIT,
so track_virtual (257) and onion (275) are gated off; the census confirms the commit shape."

## RULING ON THE GATE MECHANISM AND COVERAGE (specifically, attacks 5/6/7)

- DOES GATE WAIT FOR LAND, NOT JUST EXECUTE? YES (CODE). wait_landed waits landed_items >= mark;
  landed_items counts every flight (writer and non-writer) once its host-fence value <= completed
  and it is processed off the line. The gate mark covers all T-1 graphics flights and older
  (throttle.rs:240). The design's read-coverage claim is code-correct. I could not break it.
- IS GATE A SUFFICIENT PB-18 PREVENTER? NO (KIT, P0-1). The frozen contract PB-18
  (zero-copy.md:175) says frame-level origin gating bounds frames, not chunks; the intra-frame
  give-back-and-retake hazard is not prevented. Gate covers inter-frame reuse keyed on origin IF
  RelevantDone = origin, but not the per-chunk intra-frame recycling PB-18(c) forbids. The
  design's must-fail tests only the inter-frame case.
- WRITER_N STRICTLY WEAKER? YES (CODE). throttle.rs:615-617 (3|4,true) -> Want::Writers, back =
  l-2 (writer_n back=2 -> T-2). look_for Want::Writers (241) = max writer mark of T-2 and older.
  WRITES_ bits (533-536) are title-memory writes; ring-reading draws are non-writers, covered only
  if before the waited writer mark. So writer_n does not guarantee T-1's reads complete. The
  design's "strictly weaker" claim is correct.
- COVERAGE GAPS REAL? YES. Flip is a clock tick at level 2 (frame_wait 619 fires flip_wait only
  at level 1; (2,false) falls to `_ => return` 623). Fence values are a separate honest signal
  (gate changes none). Compute/DMA flights: the line uses the one host fence and the graphics
  submission path; a compute/DMA read is not in the graphics present mark (the design names this,
  sec 4.2). The A6 late-flight gap (a flight entering the line after the wait passed is counted
  `late`, throttle.rs:197-199, not waited) is the same compute/DMA-held-at-a-wait case. AND the
  intra-frame chunk recycling (P0-1) is an uncovered hazard the design does NOT name.
- IS THE RESIDUAL HAZARD REAL (can the title key reuse on an uncovered signal)? U_Lim.
  RelevantDone is unidentified. The contract (zero-copy.md:168-171) says it must be ESTABLISHED,
  not assumed. Admission CANNOT be granted while RelevantDone is unknown; identifying it is a
  prior dependency (the design correctly says so, sec 3.3 item 7 / sec 8). But identifying
  RelevantDone = origin for inter-frame reuse does NOT close the intra-frame hazard (P0-1).
- GAME-WIDE SCOPE? YES (CODE). frame.rs:351-352 calls frame_wait for EVERY frame's ORIGIN and
  FLIP. Gate holds every frame's origin regardless of substitution. The cost is game-wide; the
  benefit is per-region. The four-arm split (Arm2-Arm1, substitution OFF) measures the game-wide
  pacing cost on its own. The design's sec 4.5 is correct, and this is the acceptability question
  for the user's sign-off. I could not break it.

## HT-GATE-INDEP (attack 10): CARRIED, could not break

Scanned sec 0, 1 (PB-18 row), 3 (HT-GATE-INDEP), 3.3, 4.6, 5 (Stage C), 8. No wording lets a
favourable heap probe or a favourable pacing COST arm close a correctness gate. Sec 0: "HEAP
PERFORMANCE NEVER DETERMINES LEGALITY ... a favourable heap probe never unblocks the live arm."
Sec 3.3: "count/canary VALIDATE, they never LICENSE." Sec 4.6 item 1 requires the must-fail
demonstrated AND RelevantDone identified AND cost acceptable (cost alone does not admit). The ms
bar and the bus probe are economic gates, not correctness gates; the four correctness gates
(registry, copy-out, PB-18 admission, no-ops) stay OPEN regardless. The measured probe itself
recorded HT-GATE-INDEP PASS (board 03:1x: a synthetic favourable A~=B/A<C leaves live_arm_buildable
FALSE, four gates OPEN). The discipline is intact. NOTE: HT-GATE-INDEP keeps a favourable probe
from closing a gate; it does NOT rescue the gate mechanism from P0-1 (the contract, not the probe,
refutes gate as a per-chunk preventer).

## WHAT I COULD NOT BREAK

1. The precision correction (attack 1): 0x42000 does not hit 166; 0x20406000 hits 166-172; the
   gate at 144 is upstream and intercepts regardless. Verified bit-by-bit against xmem.rs:98-101,
   166-172, 190-192, 216. The interception point does not shift.
2. The eight registrations exist at the cited lines (255/257/260/262/269/275/289/292);
   substitute-and-continue is the right wiring; an early return would blind them.
3. The copy-out sequence matches lowprivate::back 262-373 exactly; error 87 holds only while the
   heap stands (inplace.rs:33-36), so the let-go-first cure is real and correctly re-labelled I_Lim.
4. private_whole (737-747) is a pure VirtualQuery with no owner check; the second-heap hazard via
   try_open_low_l0_dma (called from copied_buffer 10698) is real; the buffer/window order
   inconsistency is real.
5. The 10 consumer groups are complete for title-address heap-open paths; open_section is
   section-only/probe-only, the other CreatePlacedResource calls are on host heaps. No missed
   consumer that opens a second heap on the pool's private range.
6. Gate waits for LAND (not just execute) and covers non-writer graphics draws (landable counts
   every flight; the gate mark is the max over all T-1 and older flights). The read-coverage claim
   is code-correct. writer_n is strictly weaker. Flip is a clock at level 2. Scope is game-wide.
7. The Drop/STATS underflow is already live for placeonion (placed_for returns heap Some, never
   adds inplace STATS, Drop calls gone which fetch_sub WRAPS); placed_card (heap None) avoids it;
   the gpu = GPU address of start AND bias convention is correct (PORT-MAP-VERIFY sec 6).
8. HT-GATE-INDEP is carried; PB-13 is the only H_Lim; the G-12 no-waiver (flags-7 below 4 GiB AND
   below 2^37 separately) is correct (address_range 126-135, TITLE_TOP_BITS 37).
9. The registry as a leaf RwLock adds no new lock-order cycle (all edges down to a leaf), so the
   atomicity is achievable (the fix is precision about the outer lock and the let-go wait, P1-2).

## WHAT I DID NOT CHECK

- No build, no test run, no game, no card measurement (documents only). The MEASURED figures
  (probe R_host/R_VRAM/crossover, card canary FAIL 070512, error 87) are taken from
  HEAP-PROBE-BUILD-1 / the board / the contract, not re-measured.
- The contributor's tree was not read; their 35 -> 25 and their barpool wiring stay THEIRS /
  UNVERIFIED. The host two-heap willingness (can OpenExistingHeapFromAddress1 open a second heap
  on one range) is U_Lim, not settled here.
- Whether the title actually recycles a ring chunk intra-frame on the ROAD is U_Lim (the contract
  labels it CODE/GUESS, not measured; the road ladder is a Stage A output). P0-1 stands on the
  frozen contract regardless: gate is too coarse per-chunk, and the must-fail does not test it.
- ALLOC-VERSION-WAIT-DESIGN-1 sec 7 X-3 (the co-owned gen atomicity) and LATE-UPLOAD-RACE sec 4.1
  (the CAS) were not re-read in full; the design CONSUMES them and PORT-MAP-VERIFY confirms the
  interface gaps. The registry/gen atomicity finding (P1-2) is from the code lock context, not
  from those docs.

## HANDBACK

Note: W\PORT1-REFUTE-1.md (this file). VERDICT BUILD THE COUNT ONLY. One P0 (gate is not a PB-18
per-chunk preventer; the frozen contract zero-copy.md:175 names origin gating as too coarse; the
admission must-fail tests only inter-frame reuse, missing the intra-frame give-back-and-retake the
contract forbids), four P1 (copy-out keep=false lost-write window + no concurrent-write must-fail;
registry retire lock-context imprecision + let-go wait must be outside the leaf lock; Stage C
canary/bus-probe build-gate circularity; economic case rests on an unmeasured CPU credit the probe
makes unlikely to cover the 174 MiB whole-buffer bus cost, ms bar on gross not net), four P2 (the
eight run on the reservation only, pieces take 166-172; gate inert without relay, unnamed; MOST
give-up escape unnamed; reservation-vs-placeholder wording loose). Stage A count buildable after
the text fixes; Stage B registry independent of gate 4a and buildable after P1-2 + review; Stage C
live arm REFUSED until a per-chunk PB-18 mechanism is designed, built and refuted and the net prize
is measured. Every limit I_Lim/U_Lim except PB-13; nothing impossible; their numbers stay THEIRS.
Next per CONDUCTOR: answer every P0/P1 in the design text with a named failing test (step 4), then
an independent re-refute of the changed design, then MAX reads, then Stage A count-only. One
WORKBOARD line prefixed MAX-PORT1-REFUTE (appended ASCII via shell, the legacy-encoding rule). No
code, no cargo, no game, no network writes, no subagents, no worktree edits.
