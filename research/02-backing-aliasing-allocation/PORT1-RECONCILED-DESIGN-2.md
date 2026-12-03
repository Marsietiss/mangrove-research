# PORT1-RECONCILED-DESIGN-2: the direct-read host pool, REVISION answering PORT1-REFUTE-1

Design on paper, CONDUCTOR step 4. Documents only: no code, no cargo, no game, no network
writes, no worktree edits, no subagents, no background loops. This is a NEW revision of
PORT1-RECONCILED-DESIGN-1.md (rev1, 1158 lines); rev1 is NOT overwritten. Every P0 and P1 of
PORT1-REFUTE-1.md (verdict BUILD THE COUNT ONLY) is answered IN THE TEXT with a NAMED FAILING
TEST. The P2s are carried. An explicit CORRECTIONS section says what changed and why; nothing
is silently replaced.

Author: design sub-agent (Port 1 revision), 2026-12-03. Commissioned by the conductor thread
after the independent refute. The user's mid-turn correction on the hidden copy-back cost is
carried verbatim in intent into the economic section (sec 0, sec 4.5, sec 8) and CORRECTIONS.

## CORRECTIONS (what changed from rev1, why; no silent replacement)

C0 (P0-1, the headline). STRUCK: rev1 sec 4.6 item 1 "ADMIT GATE as the live-arm preventer"
and sec 4.1's offer of frame-level gate as the candidate that could meet PB-18(c). The frozen
contract (docs/contracts/zero-copy.md:175-178) says FRAME-LEVEL SYNC IS TOO COARSE: PB-18 is a
PER-CHUNK rule; pacing (PresentX hold, ORIGIN GATING, present drain) bounds frames, not chunks.
Gate's read-coverage is CODE-correct (it waits for LAND, covers non-writer graphics draws) but
it is NOT a PB-18(c) preventer: it cannot stop a chunk given back and taken again INSIDE ONE
FRAME. Gate may remain a COARSE inter-frame run-ahead bound (evaluated in the four-arm cost
experiment), never the admission preventer. WHY: the refute confirmed the code claim and
refuted the admission on the frozen contract; rev1's must-fail (sec 4.3) modelled only
INTER-frame reuse keyed on origin N+1, which gate holds by construction, so it PASSED WITH GATE
ON while the intra-frame hazard remained (a test that passes if the claim is false).

C1 (P0-1). PROMOTED: the per-chunk give-back hold (PB-18(c)(1)) + write prevention over the read
bytes (PB-18(c)(2)) from rev1's "narrower alternative" (sec 4.5) to the REQUIRED mechanism, and
DESIGNED CONCRETELY (sec 4.2): the hold ledger, the give-back hold in the title's own entry hook,
the write-once proof route (write protection is error-87-blocked under the standing pool heap),
the atomic protect-then-check-then-record order, the deadlock exclusion, the bound with no
early-release escape, what the title observes, and the contract rule each part keeps. It is
UNBUILT; its own design + refute is a prior dependency of Stage C's live arm.

C2 (P0-1). ADDED: the INTRA-FRAME MUST-FAIL (sec 4.3),
contract_pb18_intra_frame_retake_not_prevented_by_origin_gate, with a concrete sequence where
chunk C is given back and taken again within frame N BEFORE the queued draw L executes. It must
FAIL with the per-chunk hold absent (gate ON does NOT prevent it) and PASS with the hold present.
The both-witnesses rule (LEAN-VERIFICATION-LEVELS-1) is stated: a reachable satisfying witness
AND a well-formed violator; why the old inter-frame test was VACUOUS for the per-chunk claim.

C3 (P0-1). RelevantDone is a PRIOR DEPENDENCY, still unidentified (U_Lim). Sec 4.4 states what
identifying it requires and says PLAINLY: identifying it as origin for INTER-frame reuse does
NOT close the INTRA-frame hazard (pool-keyed recycling is keyed on no frame signal at all). The
per-chunk hold is required REGARDLESS of the RelevantDone outcome.

C4 (P1-1). The copy-out fallback's RO window is made UNCONDITIONAL (not `keep &&`) for the pool
(sec 3.2). rev1 wired lowprivate::back's sequence but never addressed the keep=false hazard: the
pool region is GUARDLESS RW, so a title write between copy_page (294) and VirtualFree (304) is
LOST (no fault, came_back never runs). The fix: the pool's own copy-out makes the region RO for
the WHOLE window regardless of keep, so a concurrent write always faults and came_back defers
it; the pool's keep value is specified (keep=true, re-map views, so a deferred write lands in
the re-mapped views). ADDED must-fail contract_pb12_13_during_window_write_survives that injects
a write DURING the window for BOTH keep values. rev1's must-fail wrote V BEFORE REGRESSED, not
DURING; it passed even though keep=false loses a concurrent write.

C5 (P1-2). The registry retire lock context is corrected (sec 3.1). rev1 said "atomically under
the mapping lock (PHYSICAL)". NOT uniform: the remap path runs under PHYSICAL, the FREE path
(title_virtual_free 2720-2737) is GUARDS-only (title_memory_freed 2722 takes lock_vp_all+guards,
not PHYSICAL; the physical() borrow at 2702 is a temporary inside the lowprivate condition).
Atomicity comes from the REGISTRY LEAF lock (gen++ + owner removal under one leaf take), not from
PHYSICAL. The 5 s let-go flight wait MUST be OUTSIDE the leaf lock or it deadlocks (a landing
consulting the registry blocks behind the wait; the flight cannot land; the wait never finishes).
The order edge the leaf adds is named; PB-9 acyclic. ADDED must-fail
contract_pb09_registry_retire_wait_outside_leaf (deadlock/convoy if the wait is inside the leaf).

C6 (P1-3). Stage C is SPLIT into C-build and C-live-admission (sec 5). rev1 listed the GPU
readback canary and the pieces 3/4 bus probe as gates "NOT built blind", but they can only be
produced by RUNNING the built live serve: circular. C-build is gated on what the preceding
stages produce (census, registry, the mechanism design+refute, the road ladder, the ms bar, the
pacing sign-off, the observer counts). C-live-admission is gated on what RUNNING C-build in
SEPARATE diagnostic arms produces (the canary arm, the bus probe, the write-once proof on the
road, the hold must-fail, the net prize). Every gate is producible by the stage that precedes it.

C7 (P1-4 + the user's mid-turn correction). The economic case is rewritten honestly (sec 0,
sec 4.5, sec 8). The ms bar is a PRE-FILTER on the GROSS pool share, NOT the net decision. The
NET (CPU share - live bus cost - hold pacing cost) is the decision quantity. The probe (GPU-ONLY)
shows copy wins at every swept m>=1; the mandated 174 MiB whole-buffer unit costs ~53 ms live bus
vs ~3.2 ms copy at m=1, and PB-6 whole-buffer eligibility FORBIDS the cheap ring-alone serve. THE
USER'S CORRECTION: the live run's "copying back 3.7-3.9 ms" on exp4-class builds is a HIDDEN-COST
figure (the work is deferred/hidden, its symptom is PICTURE FLASHES), NOT a trustworthy copy-back
cost; it is NOT credited as a CPU removal credit, and the prize bound / ms bar / placement
decision must NOT rest on it. The preparing/copies figures (21-25 ms preparing, 10-11 ms copies
for 44-53 MB, GPU 0.1-1.1 ms) support "the frame is CPU-copy-bound, the card nearly idle" but are
INDICATIVE, not an economic ledger. The picture goals (flashes/flicker, skinning faces) are
FIRST-CLASS evidence alongside ms. Sec 8 names where the hidden cost must be measured (which
counter, which arm, which build) before any economic claim. I_Lim/U_Lim, KEEP ATTEMPTING; not
impossible.

C8 (P2-1). The eight registrations run on the RESERVATION call only; the per-piece commits take
xmem.rs:166-172 (memclass at 171). Sec 2 / sec 3.4f state this precisely, and add: the
registrations key on the ASKED kind, not the substituted region's actual shape (the pool make
substitutes a committed region but asked_kind stays the reservation kind, no MEM_COMMIT, so
track_virtual and onion remain gated off). The census confirms the per-piece class records feed
range_is_gpu_readonly and the copy-route consumers for refused pieces.

C9 (P2-2). Gate is INERT WITHOUT RELAY (named dependency, sec 4.1/4.4). host.rs:7155-7179:
without relay, landed_items=u64::MAX, line_mark=0, wait_landed returns true immediately; relay()
(4181) = late_stage()>0 && shadow::relay(); shadow::relay (2699) defaults ON unless keeps();
late_stage (4091-4105) returns 0 if VICTORY_GPU_TIMING set. The four arms hold VICTORY_RELAY=2,
keeps OFF, VICTORY_GPU_TIMING unset identically, plus an instrument-live positive (ON arm origin
wait held > 0). NOTE: the per-chunk HOLD keys on the host FENCE (GetCompletedValue), not
landed_items, so it does NOT depend on relay (sec 4.2).

C10 (P2-3). The MOST=250 ms give-up escape is named (sec 4.1/4.4). throttle.rs:59 MOST=250 ms;
wait_frame_for 448 returns false on timeout, gave_up set, origin IS handed out. Gate's guarantee
is CONDITIONAL on no give-up; live admission requires give-ups=0 on the road (or the residual
hazard named); a forced-timeout must-fail is added. NOTE: the per-chunk hold has NO early-release
escape (bound expiry fails loud and keeps holding), unlike the gate (sec 4.2).

C11 (P2-4). Reservation-vs-placeholder wording tightened (sec 2 / sec 3.4f). The reservation
0x42000 has no MEM_COMMIT, so track_virtual (257) and onion (275) are gated off; it does NOT hit
the 166 PAGES_64K placeholder branch. rev1's "the pool reservation is a placeholder, so onion is
not called" conflated the host MEM_RESERVE_PLACEHOLDER kind with the 166 branch. Corrected.

C12 (precision, found in this pass). ringhook is in victory-hle, NOT victory-gpu:
crates/victory-hle/src/ringhook.rs:30-37 (rev1 cited "ringhook.rs" without the crate). The hook
machinery is callhook::hook_entry_scan (prologue-copy entry hooks) + after_stub (return
interception); give_before is an ENTRY hook running on the title's own thread BEFORE the
give-back body. This is the insertion point for the give-back hold (sec 4.2). Verified.

C13 (M2, the user's second mid-turn ruling). PICTURE-CORRECT REFERENCE governs which numbers may
be used as a performance reference AT ALL. Verbatim intent: "I'd insist on comparing correctly
rendered work against correctly rendered work. A build that achieves better frame times by
omitting necessary synchronization and producing flashes is not a valid performance reference."
So EVERY matched-draw TOTAL A/B must establish that BOTH arms are PICTURE-CORRECT (RT flicker pass,
skinning faces pass) BEFORE its ms delta is admissible as evidence. An arm that flashes is
DISQUALIFIED as a reference, not credited with its ms win. The ms bar is CONDITIONED on a picture
pass on both arms; the report carries the picture verdict alongside the ms and names which arm
failed if one did. This is STRONGER than the per-run hard picture goals (which were acceptance
criteria per run): it now governs admissibility of the reference. Neither the probe (GPU-cost only)
nor the exp4 frame line (hidden copy-back cost, C7) is a valid total-frame reference. Written into
sec 4.5, sec 7, sec 8. The user also endorsed the per-chunk direction (architecturally closer to a
native unified-memory system: protect the specific memory whose lifetime matters instead of slowing
the whole title to protect one outstanding GPU read); IF that also resolves the flashing,
correctness and performance become ALIGNED rather than competing. This alignment STILL NEEDS TO BE
DEMONSTRATED, not asserted (sec 4.7 designs the demonstration: the intra-frame must-fail + a picture
pass on both arms).

C14 (M4, the user's third mid-turn ruling). THREE DIFFERENT DECISIONS, kept distinct: building an
experimental mechanism (C-build), exercising it under controlled conditions (C-exercise), and
admitting it into normal operation (C-live-admission). The user endorsed this split so evidence can
be gathered WITHOUT prematurely declaring the mechanism safe. rev1's Stage C and the brief's
two-way C-build/C-live-admission split are refined into THREE (sec 5): C-build (build blind behind
a switch, off by default), C-exercise (run in SEPARATE controlled diagnostic arms, gather the
canary/bus/road/hold/picture evidence, declare nothing safe), C-live-admission (admit into normal
operation gated on the exercise outputs + the net prize + a picture pass on both arms + sign-off).
The roadmap is NOT expanded beyond the five milestones (A count, B registry, C-build, C-exercise,
C-live-admission); Stage D stays descoped research, not a new milestone.

CARRIED UNCHANGED (the refute could not break them): the precision correction (0x42000 does not
hit 166; 0x20406000 hits 166-172; the gate at 144 is upstream); the eight registrations exist at
the cited lines; substitute-and-continue is the right wiring; the copy-out sequence matches
lowprivate::back 262-373; error 87 holds only while the heap stands (I_Lim, let-go-first cure);
private_whole is a pure VirtualQuery (the second-heap hazard real); the 10 consumer groups
complete; gate waits for LAND and covers non-writer graphics draws (code-correct); writer_n
strictly weaker; flip a clock at level 2; scope game-wide; the Drop/STATS underflow already live
for placeonion (placed_card heap None avoids it); the gpu/bias convention; HT-GATE-INDEP; G-12 NO
WAIVER; PB-13 the only H_Lim; the contributor 35->25 THEIRS at the beach.

## Baseline, method, sources

CODE BASELINE: build-l5-pb14 at 8c2ad1e1de86b36af82b5caf7e20c96de27917a7 (branch max/l5-pb14).
git status clean. EVERY decisive file:line below was RE-READ in that worktree by this reviser,
not taken from a graph snapshot or from rev1. Cross-checked against PORT-MAP-VERIFY-1 (pin
6210d1f9, code-identical for the cited files; the L5 merge 6622266e6 is an ancestor of the pin).

SOURCES USED (holy-grail rule, per source):
- graphify-notes: queried "Port 1 host pool per-chunk give-back hold PB-18 intra-frame reuse gate
  preventer copy-out fallback owner registry"; returned the topic lineage (RING-ROUTE-DESIGN-1,
  RING-POOL-HOST-REFUTE-A, ZEROCOPY-OWNERSHIP-ROADMAP, POOL-COUNT-REVIEW-1, MAX-ZEROCOPY-STATUS).
  The load-bearing inputs were read directly: PORT1-REFUTE-1, PORT1-RECONCILED-DESIGN-1,
  PORT-MAP-VERIFY-1, HEAP-PROBE-BUILD-1, HEAP-TYPE-HYPOTHESIS-1 rev2 (sec 4a),
  LEAN-VERIFICATION-LEVELS-1, docs/contracts/zero-copy.md (PB-9/13/18 read in full),
  docs/contracts/{MEM,WT,CP,GX,LD}.md (the cited rule ids), docs/anchors/LOCK_ORDER.md (header:
  proven order lives in the contracts). WORKBOARD.md tail + grep PORT1, MAX-MORNING.md,
  MAX-ZEROCOPY-STATUS.md read for newest-wins. One historical scout note (a contributor report, gate
  removed the STRETCH at cap 64 on a different card, by eye) is THEIRS on a different card and about the stretch (a
  late copy-back landing), NOT the ring chunk intra-frame epoch; it does not rescue gate as a
  PB-18 preventer (HT-GATE-INDEP: a favourable report never closes a correctness gate).
- graphify-code: NOT used for line numbers. Its snapshot (src-current c651a290e) is a different
  lineage; the brief requires verifying every cite in build-l5-pb14, so direct Read/Grep of that
  worktree was the grounded route (the same choice rev1, the refute and PORT-MAP-VERIFY recorded).
- graphify-kit / kit (GDKX 10.0.26100.9661): consulted THROUGH docs/contracts (zero-copy PB-1..22,
  MEM, WT, CP, GX, LD), read for the rules cited below. No kit text reproduced; rule ids are our
  own paraphrase. No kit binary run.
- Exa: NOT used. Every fact here is local (our code, the kit-cited contract, the measured in-tree
  probe, the measured live run). No web fact was needed; no network writes made.

LABELS: KIT (console guarantee via a contract rule id), MEASURED (our run/probe, cited), CODE
(read in build-l5-pb14 at 8c2ad1e), THEIRS (reference package / contributor, unverified here),
GUESS. LIMITS: H_Lim / I_Lim / U_Lim per the HARD rule; PB-13 is the ONLY H_Lim. Nothing declared
impossible; a park is a cost/risk verdict (I_Lim). No em dashes, no kit text, no personal handles,
no local user paths (repo-relative code paths, W-relative doc names, worktree ids).

VERIFIED DECISIVE CITES (this reviser re-read each in build-l5-pb14):
- throttle.rs:59 MOST=250 ms; 231-243 look_for (Want::Present 240 = present mark.max(every flight
  mark of T-1 AND older); Want::Writers 241 = max writer mark of T-2 and older); 359-361
  origin_wait (Want::Present, back=1); 366-407 origin_wait_for (token=next-back 378, present find
  390-391); 435-453 wait_frame_for (wait_mark 445, card.wait_landed 448, held(...,!landed,...) 450
  = gave_up); 533-536 WRITES_ bits (title-memory writes); 568-571 level(); 594 sent / 600 flight;
  606-627 frame_wait ((2,true) gate 611-613, (3|4,true) writer/writer_n 615-617, (1,false) flip
  619, _ => return 623 at level 0); 580-582 HostCard::wait_landed -> host::wait_landed.
- host.rs:7155-7160 landed_items (u64::MAX without relay); 7164-7170 line_mark (0 without relay);
  7176-7189 wait_landed (true immediately without relay; bounded LINE_LANDED condvar wait);
  4263-4265 landable (count of line items from the front whose fence <= completed); 4091-4105
  late_stage (0 if VICTORY_GPU_TIMING; default 3 when relay on, LATE_WAIT unset); 4181-4184
  relay() = late_stage()>0 && shadow::relay().
- shadow.rs:2674 VICTORY_RELAY default "2"; 2692-2700 relay() (env "1"/"2", default !cfg!(test),
  && !keeps()); 1736 l0_dma_let_go, 1766 5 s bound, 1770 L0_IN_LAYOUT wait.
- xmem/lowprivate.rs:262-373 back; 267-271 comment (let-go under PHYSICAL only, no landing lock
  held while waiting); 272 let-go; 275 remapping_in; 280 going-back lease; 282 run(false); 283
  unmapping; 288 `let guarded = keep && VirtualProtect(..., PAGE_READONLY, ...) != 0`; 290-293
  PAGES_AT removal; 294 copy_page(out=true); 296 COPIED_OUT; 298-301 shown.forget; 304
  VirtualFree(MEM_RELEASE|MEM_PRESERVE_PLACEHOLDER); 309-335 failure restore; 338-351 keep=true
  re-map; 361 keep=false holes; 371 drop(changing).
- xmem.rs:98-101 PAGES_2M=0x2000_0000, PAGES_64K_BIT=0x40_0000, PAGES_64K=0x2040_0000; 144
  address_range call; 166 placeholder = kind&PAGES_64K==PAGES_64K && no MEM_COMMIT; 168
  REPLACE_PLACEHOLDER -> 171 title_memory_protection -> 172 return base; 190-192 write-watch
  omitted for placeholder; 200-210 garlic; 213-230 substitute-and-continue (VirtualAlloc2 216);
  254-301 the eight registrations (255 title_memory_allocated gated !placeholder; 257 track_virtual
  gated base-null && MEM_COMMIT; 260 note_protection; 262 lowprivate::reserved gated base-null;
  269 title_memory_protection gated at-non-null; 275 onion gated base-null && MEM_COMMIT; 289
  write_combined gated asked&0x400; 292 allocclass gated base-null); 2698-2742 title_virtual_free
  (2702 physical() temporary inside the lowprivate condition; 2712-2714 split/coalesce no-op;
  2716-2717 plain release/decommit refuse; 2720-2731 record-clearing; 2722 title_memory_freed;
  2737 VirtualFree); 2744-2765 exports (VirtualFree 2749, NO VirtualProtect).
- watch.rs:7093 REMAP_EPOCH; 7100-7106 remap_invalidate (fetch_add 7101); 7118 title_memory_remapped
  (remap_invalidate 7119 BEFORE title_memory_changed 7125); 7133 title_memory_unmapping
  (remap_invalidate 7137 BEFORE title_memory_changed 7147); 7176 title_memory_freed (GUARDS-only:
  lock_vp_all+guards 7202-7205, NOT PHYSICAL); 7403 title_memory_changed -> 7413
  title_memory_freeing, then guards() under lock_vp_all 7422-7425; 6800-6818 again_after_change
  (~1 s bound 6812); 6833-6849 came_back (write fault -> lock_vp_all+open(guards) or writable).
- inplace.rs:33-36 error-87 header (while a heap stands, VirtualFree/VirtualProtect fail 87 on
  pages IN the opened part; pages OUTSIDE the opened part free to change); 737-747 private_whole
  (pure VirtualQuery: MEM_COMMIT, MEM_PRIVATE, PAGE_READWRITE, region covers span; NO owner check).
- ringbook.rs:219 reader_now (host::submissions().0, a SUBMISSION ORDINAL); 228 finished_now
  (host::submissions().1); 298 chunk_taken (violation 315-316: was_live && reader!=0 &&
  reader>finished_now); 350 chunk_given_back (violation 360-361: reader!=0 && reader>finished_now).
- victory-hle/src/ringhook.rs:30-37 SLOW_PATHS [0x4d9f450,0x4e32460], TAKE 0x5c280, GIVE_BACKS
  [0x1f75eb0,0x24749d0], WRITER 0x325b4f0, RING_START 0x75df138, RING_LEN 0x75df1d0, CHUNK_SIZE
  0x75df1cc; 221-237 give_before (ENTRY hook, walks the r8 node chain through +0x38, calls
  chunk_given_back; does NOT block or modify the call today); 200-219 take_before/take_after;
  309-380 install (callhook::hook_entry_scan + after_stub).

## 0. The problem, the route, and the prize HONESTLY

THE ROUTE (OP-9, THEIRS demonstrated, CODE-verified insertion points): the title builds its
upload pool once at start, reserves 185 MiB (0xb900000) as a 32-bit graphics placeholder (flags 7
= GRAPHICS(3)|ADDRESS_32BIT(4)), splits it into five pieces, commits each, fills each with
physical-page maps, and registers ring+pieces3/4 as ONE 0xae00000 (174 MiB) GPU buffer at
pool+0xb00000. Our substrate answers that reservation with a placeholder + per-map private runs
or views, so the whole buffer is never ONE allocation, private_whole fails for the whole, and L0
falls back to one heap on the largest GPU-RO run (the 27 MiB ring). THE SUBSTITUTION: never let
the five pieces exist; answer the reservation with ONE committed host allocation of ours, BELOW
4 GiB for the flags-7 request (and so below 2^37), opened as ONE card heap; turn the guest's own
operations on that block into contract-preserving no-ops; the card reads the ring where the CPU
wrote it (CP-A14 KIT: CPU and GPU share one address space and one copy of graphics memory; every
copy of ours is a layer artefact). Module crates/victory-gpu/src/hostpool.rs, switch
VICTORY_HOST_POOL (launch, OnceLock, default off = byte-identical). The owner registry is a shared
leaf module crates/victory-gpu/src/backing.rs co-owned with ALLOC order 1.

THE PRIZE, HONESTLY (REVISED, C7). The contributor's 35 -> 25 ms is THEIRS at the BEACH on the
reference line (rdma1/2 host pool vs rbase1 guarded), a STACK delta not heap-only, including
pieces 3/4 served live UNBOOKED and UNPROVEN. It does NOT transfer by assertion; it must be
REPRODUCED on a COMBINED baseline (sec 8). OUR prize is bounded by:
  the pool's MEASURED CPU share of asking+guard+compare (the count stage, UNMEASURED today)
  MINUS the live bus-read GPU cost (the probe + the bus-probe arm)
  MINUS the per-chunk hold's pacing cost (the give-back waits, sec 4.6)
  AND subject to the PICTURE GOALS (no flashes/flicker regression, skinning faces intact).
The ms bar (> 1.5 ms gross share) is a PRE-FILTER, not the net decision (sec 4.5).

THE MEASURED EVIDENCE, WEIGHED:
- HEAP-PROBE (GPU-ONLY, our 5080, MEASURED, HEAP-PROBE-BUILD-1): copy wins at every swept m>=1
  for BOTH classes. ring-27MiB R_host 0.0218 ns/byte vs R_VRAM 0.0012; m=1 host read ~0.73 ms vs
  copy ~0.49 ms. registered-174MiB R_host 0.2275 ns/byte (~10x the ring per byte); m=1 host read
  ~53 ms vs copy ~3.2 ms. The cheap part is the ring (27 MiB), which PB-6 whole-buffer
  eligibility FORBIDS serving alone. The 10x per-byte and the L3-residency explanation are GUESS;
  the synthetic sweep is not the workload; the real per-region multiplicity is unmeasured.
- THE LIVE RUN (20261203-032026, published 0.4.5-exp4, user judged the picture good, MEASURED):
  27.3-32.5 fps, 30.7-36.7 ms/frame at 3795-4355 draws; 21.3-25.3 ms PREPARING (copies 10.0-11.0
  ms for 44.2-52.8 MB); 0.1-1.1 ms ON THE GPU; 3.7-3.9 ms copying back. The frame IS CPU-copy-bound
  and the GPU is nearly idle, so the CPU removal credit is plausibly LARGE. BUT these are
  INDICATIVE of CPU-boundness, NOT an economic ledger (the user's correction).
- THE USER'S CORRECTION (mid-turn, carried verbatim in intent): "the copy back number is not real
  on the latest released builds, the copy back cost is merely hidden, the problem with that is
  the flashes etc, do not rely on economic figures entirely." On exp4-class builds
  (unified_back=1, lazy_holdback=1, lazy_compare_mb=64, map_decouple=3) the frame line's "copying
  back 3.7-3.9 ms / 2.5-3.2 MB" UNDERSTATES the true cost: the work is deferred/hidden elsewhere,
  not eliminated; its visible symptom is PICTURE FLASHES (the RT flicker class), which a ms line
  does not show. Therefore: (1) that 3.7-3.9 ms is NOT credited as the copy-back cost, and the
  prize bound / ms bar / placement decision must NOT rest on it alone; (2) the preparing/copies
  figures still support CPU-copy-boundness but are indicative, not a ledger; (3) the picture
  goals are FIRST-CLASS evidence alongside ms, not subordinate to the economics. A design that
  wins ms and pays in flashes is NOT a win. Sec 8 names where the hidden cost must be measured.

THE TENSION (honest): the mandated unit is the WHOLE registered buffer (174 MiB) or the whole
0xb900000 reservation, NOT the ring alone (PB-6 one allocation, whole-buffer eligibility). The
probe's 174 MiB live read at m=1 is ~53 ms GPU vs ~3.2 ms copy. The CPU removal credit (the pool's
asking+guard+compare share) is at most a few ms (our whole asking is ~2.0-2.2 ms median of a
4.1-4.8 ms submit wait; the pool's share is a fraction, UNMEASURED). So for the MANDATED unit the
net (CPU share - bus cost) is almost certainly a large LOSS at m=1. The correctness constraint
and the economic case pull OPPOSITE ways. The likely outcome is the bus probe refusing 3/4
(many-times access, K13 THEIRS 91-100 ms) -> whole-buffer granularity means the registered buffer
is NOT substituted -> the ring does NOT gain the direct read -> NO prize. This is a cost verdict
(I_Lim) + U_Lim (the real multiplicity, the pool share, the hidden cost unmeasured), NOT an
impossibility. KEEP ATTEMPTING: the routes that could still win are named in sec 8 (eligibility
relaxation / the per-range serve, a smaller unit, a different home, the CPU credit measured large).

## 1. CONTRACT MAP FIRST (rule id -> what the design does -> KEPT / SILENT / UNPROVEN + its test)

The console contract is question 1. Kit 10.0.26100.9661, via docs/contracts (own words, rule ids).
Where the kit is SILENT it is named and counted/measured, never treated as licence; a title-visible
change there needs the user's sign-off. "KEPT (target)" means a design obligation with a named
must-fail test, NOT a verified implementation (nothing here is L5). The map below carries rev1's
rows (the refute could not break them) and REVISES the PB-18 row and the rows the findings touch.

### A. Backing identity, sharing, one allocation, ownership
| Rule | What the design does | Status | Test (must-fail named) |
|---|---|---|---|
| PB-1 backing identity = (section, gen, 64KiB offset) | the owner registry + ALLOC gen key the backing; the pool region is one private allocation | KEPT (target) | contract_pb01_two_vas_one_home |
| PB-2/PB-3 one canonical home, partial overlap falls back | the registry admits ONE owner per generation; a second home on an owned range refused; partial overlap fails closed to copy | KEPT | contract_pb03_second_home_on_owned_range_refused |
| PB-4 generation changes on destroy/recreate/unmap/remap; stale lookups invalidated | a remap bumps gen AND retires the owner entry under the REGISTRY LEAF lock (atomic w.r.t. lookups; the outer lock is PHYSICAL on remap, GUARDS on free, C5); per-generation ownership | KEPT | contract_pb04_remap_invalidates_ownership; contract_pb09_registry_retire_wait_outside_leaf |
| PB-6 heap span in ONE allocation (host, SILENT in kit, MEASURED software+card, I_Lim) | the substitution makes the live unit ONE MEM_COMMIT region by construction | KEPT | contract_mc4_one_allocation (private_whole passes; a two-allocation span refuses) |
| PB-5/PB-19 outer span expands to containing 64KiB pages, exact inner range by bias | the registered 0xae00000 buffer served at bias 0xb00000 ONLY when the placement covers the whole key | KEPT | contract_mc4_14_registered_buffer_coverage |
| MEM-A16/A14 (KIT one page at many addresses shows same bytes; map over mapped replaces, NULL unmaps) | the pool region is private, not a section view; REFUSE sharing; a physical map of NEW pages copies in or refuses, never drops | KEPT by refusal; UNPROVEN until census | contract_mem14_a_map_shows_the_pages_it_maps; contract_mc10_alias_refusal |
| MEM-A17 (KIT all mappings of one page identical cache attributes) | the region is private cached write-back; the title asked WC for the ring, it gets cached; census reads the reserve-time protect to decide the label | SILENT or KEPT (census decides) | contract_mc9_cache_property |

### B. Lifetime, fence authority, locks
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-7/PB-8 home alive until last referencing flight retires; GPU fence and CPU landing separate edges; pre-remap borrower keeps its backing | the pool heap held by the book + every referencing Shadow; the copy-out lets the heap go and waits flights first; the per-chunk HOLD keys on the GPU FENCE edge (a read is consumed at execution, CPU landing not needed for a read) | KEPT | contract_pb08_borrower_keeps_backing; contract_pb07_two_edges |
| PB-9 mapping changes serialized, lock order acyclic | the registry is a TRUE LEAF RwLock (takes nothing else while held); the let-go flight wait runs OUTSIDE the leaf (C5); the no-ops return before physical() for the pool; the copy-out serializes under PHYSICAL, no landing lock held while waiting (lowprivate.rs:267-271) | KEPT | contract_pb09_registry_retire_wait_outside_leaf; the opposite-order deadlock control (existing lock suite) |
| PB-10 going-back lease | the copy-out takes the going-back note before the run leaves RUNS (lowprivate.rs:280) | KEPT | existing lowprivate lease tests |
| GX-A10 (KIT ordering statement 4 stated half: title reuses only after a fence it waited for) | the guest's OWN FENCED REUSE is the memory-reuse authority; the live read is correct PROVIDED every done signal we deliver is honest | KEPT if signals honest; the SILENT edge GX-A31 | contract_gx10_fence_before_reuse |
| GX-A12 (KIT fence value, wait ends completed >= wanted) | fence values told only after the card ran (MEASURED PB23-TITLE-SYNC-1 a=no early done); the design changes no fence value; the HOLD waits on this honest fence | KEPT | existing fence honesty tests |
| CP-A15/CP-A17/GX-A31 (SILENT: whether frame events alone license the title to overwrite per-frame CPU-written memory an earlier frame's list reads) | the live read rests on this silence; the PER-CHUNK mechanism (sec 4.2) is the preventer, NOT frame pacing; counted (run-ahead, ladder, intra-frame retake); a title-visible pacing/hold change needs sign-off | SILENT, UNPROVEN until measured | contract_pb18_intra_frame_retake_not_prevented_by_origin_gate; contract_pb18_per_chunk_hold_prevents_intra_frame_retake |

### C. Fail-closed and writes
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-11 holes/scattered/multi-section/ambiguous/unresolved fail closed to copy | every refusal leaves the old path byte-identical and is counted | KEPT | contract_mc3_off_byte_identical + the refusal suite |
| PB-12/MEM-7/WT-A19 a write to a held page loses no bytes | the live read consumes the title's bytes at execution; the put-back hazard REMOVED for a genuinely placed range; the copy-out fallback preserves the bytes INCLUDING a write DURING the copy window (C4) | KEPT | contract_pb12_13_a_title_write_survives_a_region_fallback; contract_pb12_13_during_window_write_survives |
| PB-13 (the ONLY H_Lim, MEASURED: GPU DMA writes bypass the CPU dirty bit, GetWriteWatch names 0) | the served GPU-RO ring has no GPU store, so no landing arises; any shader-written piece that still lands keeps DECLARED landings + compare AND the general title-wins merge; a GPU-written region never graduates by CPU book alone | KEPT (exclusion + declaration) | contract_pb13_dma_writer_declared; contract_pb13_placed_copy_writer_declared |
| MEM-A29/A30 (KIT GPU read-only = no GPU store for a conforming title), LD-A12 | the live serve is only for a GPU-RO unit (or an admitted GPU-writable unit on the coherent host copy); the ring is GPU-RO (range_is_gpu_readonly) | KEPT | contract_mc6_epoch_witness / mc7_put_back |
| WT-A1 (KIT GUARANTEE: a title thread may write writable committed memory at any moment, no fault, no wait) | the pool region is RW private, no guards, so title writes never fault while it stands; the write-once proof route (sec 4.2) keeps WT-A1 (no protection change); the copy-out RO window is a NAMED WT-A1 deviation during the fallback only (fault+wait, sign-off, counted, the lowprivate precedent) | KEPT (write-once route); SILENT deviation (copy-out window, sign-off) | contract_wt1_title_store_during_live_serve_not_lost_no_fault; contract_pb12_13_during_window_write_survives |

### D. L0 eligibility, epoch, consumption ordering (the central gate, REVISED)
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-14 (L0 only on the 32-bit graphics reservation, WHOLE span exclusive end <= 4 GiB, len >= 16 MiB; machine-verified l0_span.rs:102-111) | the pool is a flags-7 32-bit request; make uses address_range(flags) ∩ below-2^37 ∩ 2 MiB alignment, BELOW 4 GiB; the old (1<<32,(1<<37)-1) window WITHDRAWN | KEPT | contract_mem_07_a_32bit_request_returns_below_4gib |
| PB-15 (a run goes direct only if !send_changed && !changes_only && (!allow_uav || GPU-RO) && inside span && PB-18-legal source) | the placed serve bypasses the per-run copy gate; the GPU-RO record kept (PB-17); the PB-18-legal term is the PER-CHUNK mechanism + witness (sec 4.2/3.3), NOT l0_run_allowed alone (no epoch term) | KEPT for GPU-RO once admission closes | contract_mc6_epoch_witness |
| PB-16 restore RW before opening | the region committed RW from the start, no RO views inside | KEPT by construction | private_whole passes |
| PB-17 (placeholder coalesce inside the reservation is a no-op that KEEPS the standing run's GPU-RO record; REVERSED 12-02) | the split no-op keeps the ring's GPU-RO record (the early return does not call title_memory_freed) | KEPT | contract_pb17_split_keeps_gpu_ro_record |
| PB-18 (FLIGHT-SNAPSHOT / source-epoch, TEXT FROZEN; admission PROSPECTIVE, atomic, coverage-proven; PER-CHUNK, frame-level sync TOO COARSE) | THE ROUTE'S CORRECTNESS GATE. The live read is legal only by (a) snapshot, (b) immutable, or (c) admitted epoch. The ring is NOT immutable. (c) requires the PER-CHUNK give-back hold (c)(1) + write prevention over the read bytes (c)(2) BEFORE the submit call (sec 4.2), the live-route reader point, the write-before-fence counter, the GPU readback canary. FRAME-LEVEL GATE IS NOT A PREVENTER (zero-copy.md:175, C0); it is at most a coarse inter-frame bound. A retrospective count is evidence, never a licence. The default direct L0 route is the MEASURED-FAIL live config (card canary FAIL run 070512) | UNPROVEN (route (c) NOT MEASURED, NOT ADMITTED); the per-chunk mechanism is a DEPENDENCY of enabling live consumption | contract_pb18_intra_frame_retake_not_prevented_by_origin_gate; contract_pb18_per_chunk_hold_prevents_intra_frame_retake; contract_pb18_c2_in_place_rewrite_of_held_chunk_counted; contract_pb18_c2_write_once_proof_required_for_admission; contract_pb18_20_early_origin_tick_makes_live_arm_refuse; contract_pb18_22_live_route_records_reader; contract_pb18_23_gpu_readback_canary_sees_stale_read; contract_pb18_atomic_protect_then_check_then_record; contract_pb18_hold_excludes_title_satisfied_wait; contract_pb18_hold_does_not_release_early |
| PB-20/21/22 (WC raw bit; WC_BAR=3; asking coalesces per reservation) | the direct read asks NOTHING for the served unit; the WC raw bit still noted (xmem.rs:288-289, reservation only, C8) | KEPT / not-applicable | contract_asking_ms_for_unit_zero (with its instrument-live positive) |

### E. The intercepted operations (contract-preserving no-op semantics, sec 3.4)
| Rule | What the design does | Status | Test |
|---|---|---|---|
| MEM-A14 (KIT map replaces) | physical map / scatter carry backing AND CONTENT: no-op ONLY the identical mapping; a DIFFERENT mapping copies in or refuses+copy-out, never drops | KEPT | contract_mem14_a_map_shows_the_pages_it_maps; contract_mem19_14_scatter_filters_per_address |
| MEM-A8 (KIT cache mode fixed at reserve) | the protect no-op keeps host RW but RECORDS the asked class; the cache deviation may be MEM-A8-correct | KEPT (recording); SILENT (cache, census decides) | contract_mem10_14_protect_returns_guests_previous_protection |
| WT-A14 (SILENT concurrent access during a mapping change) | the copy-out makes the sub-range RO for the WHOLE window REGARDLESS of keep (C4); a title store waits via came_back (bounded ~1 s); counted | SILENT, counted, sign-off | contract_pb12_13_during_window_write_survives; existing came_back tests |
| G-12 (flags & 4 answered below 4 GiB) | make honours address_range(flags), highest, alignment; below 4 GiB for flags 7; below 2^37 ALSO holds (separate constraint) | KEPT, NO WAIVER | contract_mem_07_a_32bit_request_returns_below_4gib |
| Frame pacing GX-A21/A22/A23/A25/A26/A31 (SILENT on memory reuse); the per-chunk hold's allocator timing (SILENT) | gate is OPT-IN, default 0 unchanged, a COARSE bound only; the per-chunk hold is OPT-IN, default off, SILENT timing, sign-off; no default flip proposed | SILENT, sign-off | contract_pb18_per_chunk_hold_prevents_intra_frame_retake + the four-arm cost A/B |

SILENT rules counted (title-visible change needs sign-off): (1) GX-A31/CP-A2/CP-A17 the live read
at execution, legal only if no early done licenses reuse (run-ahead + ladder + intra-frame retake
counted); (2) MEM-A17 cache deviation (census reads reserve-time protect); (3) WT-A14 copy-out RO
window (counted, BOTH keep values, C4); (4) frame pacing (gate as coarse bound, opt-in, sign-off);
(5) the per-chunk hold's give-back timing (SILENT, counted, sign-off, zero-copy.md:119-120); (6)
the map/protect/split/release no-ops (a host implementation choice, counted with calls-seen
positives, bytes must still be what the title expects).

## 2. Insertion points in OUR tree (file:line, verified at 8c2ad1e)

Switch VICTORY_HOST_POOL (launch, OnceLock, default off = byte-identical). Count switch
VICTORY_HOST_POOL_COUNT. Owner registry switch VICTORY_BACKING_OWNER. Per-chunk hold switch
VICTORY_PB18_HOLD (launch, OnceLock, default off; sec 4.2). Every new VICTORY_* read declared
beside it (victory_core::launch_var!), test every_victory_variable_read_is_declared. Placement
switches OnceLock, not toggled!/opted!.

The 21 insertion rows of rev1 sec 2 are CARRIED (the refute verified them; PORT-MAP-VERIFY sec 1
confirmed each at the pin). The revisions to them:
- Row 5 (the eight registrations): PRECISION (C8, P2-1). Substitute-and-continue runs the eight
  on the RESERVATION call only. On the reservation (base null, kind 0x42000, no MEM_COMMIT,
  placeholder FALSE because 0x42000 & PAGES_64K == 0): #1 title_memory_allocated runs; #2
  track_virtual GATED OFF (asked_kind & MEM_COMMIT == 0); #3 note_protection runs; #4
  lowprivate::reserved runs (MUST be suppressed for the pool, mutual exclusion sec 3.1); #5
  title_memory_protection/memclass runs; #6 onion GATED OFF (no MEM_COMMIT); #7 write_combined
  runs only if asked & 0x400; #8 allocclass runs. The PER-PIECE commits (kind 0x20406000, base
  non-null, placeholder TRUE) hit 166 -> 168 REPLACE_PLACEHOLDER -> 171 title_memory_protection
  (reserve=true) -> 172 return base; ONLY #5-equivalent (memclass at 171) runs, NOT the other
  seven. The registrations key on the ASKED kind, not the substituted region's actual shape: the
  pool make substitutes a committed region but asked_kind stays the reservation kind (no
  MEM_COMMIT), so track_virtual and onion remain gated off even though the region is committed.
  The ring's GPU-RO class IS established (the piece commit's memclass at 171 feeds
  range_is_gpu_readonly). The census confirms the reservation's asked protect (WC?) and that the
  per-piece class records feed range_is_gpu_readonly and the copy-route consumers for refused
  pieces. Must-fail HT-NOOP-SEMANTICS ("the asked class MUST be recorded") satisfied at 171/269.
- Row 6 (split/coalesce no-op) and row 5 #6: WORDING (C11, P2-4). The reservation has no
  MEM_COMMIT, so track_virtual (257) and onion (275) are gated off; it does NOT hit the 166
  PAGES_64K placeholder branch. NOT "the pool reservation is a placeholder so onion is not called"
  (onion is gated on MEM_COMMIT at 274, not on the 166 branch). The census confirms the commit
  shape.
- Row 18 (the epoch observer): PATH PRECISION (C12). ringhook is crates/victory-hle/src/ringhook.rs
  (NOT victory-gpu). ringbook.rs:219 reader_now / 228 finished_now are SUBMISSION ORDINALS
  (host::submissions().0/.1), not fence values. EXTEND: the live-route reader-recording point
  (records the reading submission ordinal in the book AND the consuming FENCE in the hold ledger,
  sec 4.2), the write-before-fence counter, the full writer set. Count-only first.
- Row 19 (the preventing mechanism): REVISED (C0/C1). The OPT-IN pacing experiment evaluates gate
  (level 2) and writer_n (level 4) as a COARSE inter-frame bound ONLY, never as the PB-18
  preventer. The REQUIRED preventer is the per-chunk hold (sec 4.2), inserted at ringhook
  give_before (victory-hle/src/ringhook.rs:221-237) + the hold ledger + the live-route reader
  point. VICTORY_FRAME_THROTTLE stays a live switch, default 0; VICTORY_PB18_HOLD default off.
- NEW row 22 (the give-back hold): victory-hle/src/ringhook.rs give_before (221-237), the ENTRY
  hook on GIVE_BACKS [0x1f75eb0,0x24749d0] (+ the third release site once found). Before the
  original give-back body runs, walk the r8 chain; for each ring chunk with an active hold whose
  fence is incomplete, WAIT on the title's own thread (sec 4.2). The hold ledger lives in
  ringbook (or a sibling hold module); the fence wait reads host.fence.GetCompletedValue().

## 3. THE FOUR CORRECTNESS ADDITIONS AS DESIGNS (each with must-fail + positive counterpart)

These are the design, not appendices. Each binds the IMPORTED substitution (HEAP-TYPE 4a: heap
performance never determines legality; a favourable probe never closes these gates).
HT-GATE-INDEP: feed a synthetic favourable probe result into the decision rule; the live arm MUST
still show all four gates OPEN. FAILS if any performance result closes a correctness gate.

### 3.1 ADDITION 1: EXCLUSIVE BACKING OWNERSHIP (REVISED lock context, C5)

THE GAP (CODE, CONFIRMED PORT-MAP-VERIFY P0-1): private_whole (inplace.rs:737-747) is a PURE
VirtualQuery (MEM_COMMIT, MEM_PRIVATE, PAGE_READWRITE, region covers span) with NO owner check. A
pool-owned range PASSES it. The buffer path tries onion (10548) BEFORE inplace (10571); the window
path tries inplace (11093) BEFORE onion (11102): INCONSISTENT order. try_open_low_l0_dma (1356) is
called FROM copied_buffer (10698), the copy-FALLBACK path; private_whole passes a pool range, so a
SECOND heap opens on pool memory. lowprivate::reserved notes the SAME 32-bit graphics placeholder
reservation: two homes for one reservation. The host's willingness to open two heaps is U_Lim; our
code does not prevent it (I_Lim).

THE DESIGN: a shared leaf registry backing.rs, ONE entry per backing run, co-owned with ALLOC
order 1's BackingGen (ONE registry): BackingOwner { span, generation, owner: OwnerKind, heap:
Option<ID3D12Heap>, resource, state: Open|Waiting|Retired }. SET at substitution or placement open;
ONE owner per generation; a second open on an owned span REFUSED (fail-closed to the existing
owner's serve, or to copy; PREFER COPY when the first owner's serve is an UNADMITTED direct read,
so the refusal does not route more ranges through the measured-FAIL live L0). CONSULTED by EVERY
later mapping, lookup, fallback, retirement (the 10 consumer groups, PORT-MAP-VERIFY sec 2,
re-verified). MUTUAL EXCLUSION with lowprivate (the registry checked before lowprivate::reserved;
VICTORY_HOST_POOL and VICTORY_LOW_PRIVATE_WATCH mutually exclusive by construction).

THE LOCK CONTEXT (REVISED, C5, P1-2). The registry is a TRUE LEAF RwLock: it takes NOTHING else
while held (no nested acquisition, no flight wait, no callback into a locked subsystem). Atomicity
of gen++ + owner removal comes from ONE leaf take, NOT from "PHYSICAL". The OUTER lock differs by
path (CODE, verified):
- REMAP path: title_memory_remapped (watch.rs:7118) / unmapping (7133) -> title_memory_changed
  (7403) -> title_memory_freeing (7413) runs under PHYSICAL on the mapping-change path. The gen
  bump (remap_invalidate 7101, REMAP_EPOCH fetch_add) happens at the START of remapped/unmapping
  (7119/7137), BEFORE title_memory_changed/freeing: today the gen bump and the retire are SEPARATE
  steps. The registry makes them ONE atomic leaf take (gen++ + owner removal under the leaf).
- FREE path: title_virtual_free (xmem.rs:2698), plain release/decommit 2720-2737, does NOT hold
  PHYSICAL: the physical() borrow at 2702 is a TEMPORARY inside the lowprivate condition;
  title_memory_freed (2722 -> watch.rs:7176) is GUARDS-only (lock_vp_all+guards 7202-7205, NOT
  PHYSICAL). So a retire on the free path is under GUARDS, not PHYSICAL.
- LOOKUP path: LOOSE/BUFFERS (the home books).
The order edge the leaf adds: PHYSICAL -> REGISTRY (remap), GUARDS -> REGISTRY (free),
LOOSE/BUFFERS -> REGISTRY (lookups). All DOWN edges to a leaf; the registry takes nothing else
while held, so NO new cycle (PB-9 acyclic). The proven order (LOCK_ORDER header + the contracts +
the LOCK-FREE refute): PHYSICAL -> stripes(W) -> {TICKETS,lazy,RANGES,VIEWS} -> LOOSE/BUFFERS ->
VP_STRIPE -> GUARDS; the registry leaf sits BELOW all of these.

THE LET-GO WAIT IS OUTSIDE THE LEAF (C5, the deadlock fix). The pool freeing hook (inplace.rs:187-
188 beside onion/garlic freeing) does TWO SEPARATE operations:
1. RETIRE: a SHORT leaf take (gen++ + owner removal), atomic w.r.t. lookups. No wait inside.
2. LET GO the pool heap + wait its flights (l0_dma_let_go pattern, shadow.rs:1736, the 5 s bound
   1766): runs OUTSIDE the registry leaf lock. For the copy-out path it runs under PHYSICAL only,
   no landing lock held while waiting (lowprivate.rs:267-271, the proven discipline). For the free
   path the outer lock is GUARDS (the caller's); the let-go wait inherits the existing onion/garlic
   freeing discipline (the pool hook follows the same pattern), and MUST NOT hold the registry leaf
   across the wait.
WHY: if the let-go flight wait (up to 5 s) were held UNDER the registry leaf, and a landing or a
lookup consults the registry, that is a DEADLOCK or a 5 s convoy on a leaf lock. The concrete
cycle: the retire holds the leaf and waits flights; a landing thread (relay_land) needs the
registry to attribute a landing -> blocks on the leaf; the flight's landing cannot complete ->
the wait never finishes -> deadlock. The fix (wait outside the leaf) breaks it.

MUST-FAIL (HT-OWNER-REGISTRY / contract_pb03_second_home_on_owned_range_refused): a pool-owned
range with a standing heap MUST refuse try_open_low_l0_dma; private_whole alone must not admit a
second open. Inject: make the pool (owner=Pool, heap stands), force a placement refusal so the
range falls to copied_buffer -> try_open_low_l0_dma -> private_whole PASSES -> WITHOUT the registry
a SECOND heap opens (the failing case). WITH the registry: refused, counted, one heap. POSITIVE:
the pool serve resolves placed_card for the registered key, ONE heap, buffer and window paths
resolve the SAME owner regardless of order.
REMAP must-fail (contract_pb04_remap_invalidates_ownership): place pool (gen g), remap its pages
(gen g+1), use -> refused; a new lookup sees g+1; the in-flight borrower keeps g to its fence.
LOCK must-fail (NEW, C5, contract_pb09_registry_retire_wait_outside_leaf): inject a slow flight
(the let-go wait takes ~5 s bound); a concurrent landing/lookup thread consults the registry while
the retire is in progress. ASSERT the lookup completes promptly (not blocked by the flight wait)
and the retire completes. FAILS if the wait is inside the leaf (the lookup blocks behind the 5 s
wait = convoy, or the landing-needs-registry cycle = deadlock, detected by timeout). POSITIVE:
with the wait outside the leaf, the lookup resolves during the wait and the retire retires after.
CLASS: I_Lim (the registry is buildable); the host two-heap willingness U_Lim. NOT H_Lim.

### 3.2 ADDITION 2: THE COPY-OUT FALLBACK (REVISED RO window, C4)

THE GAP (CODE, CONFIRMED P0-2): refusal BEFORE substitution (make returns None) leaves the old
path byte-identical, nothing to copy out (safe). Refusal AFTER substitution (the pool backing holds
LIVE guest bytes) is DIFFERENT: releasing without copy-out loses the bytes. While a heap stands,
VirtualProtect/VirtualFree fail error 87 (inplace.rs:33-36, MEASURED); the heap must go first. The
proven sequence EXISTS: xmem/lowprivate.rs back 262-373.

THE keep=false HAZARD (CODE, CONFIRMED P1-1, the new finding). Line 288 is
`let guarded = keep && VirtualProtect(..., PAGE_READONLY, ...) != 0`. The RO window exists ONLY
when keep=true. The pool region is RW private with NO guards and NO write watch (WT-A1: title
writes never fault while it stands). came_back (watch.rs:6833) is called only on a FAULT; it waits
via again_after_change (~1 s bound, 6812) and re-checks writable. With keep=true the RO protect
makes a title write fault -> came_back defers it -> it lands in the re-mapped views (SAFE). With
keep=false there is NO RO protect and NO guard, so a title write does NOT fault:
1. back lets the heap go and waits flights (272). No card access in air.
2. copy_page copies the region's bytes into the section pages (294). The region is still RW.
3. A title thread writes V to the region BETWEEN 294 and 304. No RO, no guard -> no fault ->
   came_back never runs -> V lands in the private region.
4. VirtualFree(MEM_RELEASE|MEM_PRESERVE_PLACEHOLDER) (304) releases the region. V is LOST; the
   section pages hold the pre-V bytes copied at 294.
rev1's must-fail wrote V BEFORE forcing REGRESSED, not DURING the window, so it PASSED even though
keep=false loses a concurrent write. clear() (lowprivate.rs:247) uses keep=false for "unmapped or
mapped over whole", and WT-A1 allows a write at any moment, so keep=false IS reachable for a range
the title can still write.

THE FIX (C4, I_Lim). The POOL's copy-out is its OWN sequence (the back pattern, consumed), with
the RO window UNCONDITIONAL regardless of keep:
1. RETAIN in the hostpool book the last map's Slices + protection + class per piece.
2. LET THE HEAP GO and wait its flights (the pool's let-go, l0_dma_let_go pattern, 5 s bound),
   UNDER PHYSICAL ONLY, no landing lock held while waiting (back 267-271), OUTSIDE the registry
   leaf (C5). The error-87 cure: the heap goes before protect/release.
3. Remapping note + going-back lease (PB-10): remapping_in (275), going_back(at,len,true) (280)
   BEFORE the run leaves RUNS, run(false) (282), unmapping (283).
4. READ-ONLY copy-out window, UNCONDITIONAL: VirtualProtect(at, len, PAGE_READONLY) ALWAYS (NOT
   `keep &&`), legal because the heap is gone (error 87 only while it stands). A title store during
   the window faults -> came_back defers it (bounded ~1 s) -> no write is lost. This is a WT-A1
   deviation (fault+wait) DURING THE FALLBACK ONLY, the existing lowprivate precedent, SILENT,
   counted (came_back calls, wait ms, bound-exceeded AVs), sign-off required (zero-copy.md sec G:
   "WT-A1 is a GUARANTEE; a fault+read-back deviation needs sign-off, not tagged kept").
   NOTE: lowprivate::back itself is NOT mutated for its own keep=false callers (that would be a
   separate behaviour change needing its own review); the POOL's fallback is its own sequence with
   the unconditional window.
5. COPY OUT into the section pages: copy_page(out=true) (294), PAGES_AT removed (290-293),
   COPIED_OUT (296), shown.forget (298-301).
6. VirtualFree(MEM_RELEASE|MEM_PRESERVE_PLACEHOLDER) (304), legal because the heap is gone. On
   failure: restore guard RW (314), PAGES_AT (317-320), shown (323-326), physical.private (328),
   run back in RUNS (329), going-back note ends (332), error logged (334), return false.
7. THE POOL'S keep VALUE: keep=true (RE-MAP the pages as views at the same address, note_physical
   347 + map 348, 338-350, re-arm guards, count BACK 351), so the old substrate shape is restored
   and a DEFERRED write lands in the RE-MAPPED VIEWS. keep=false (holes.insert 361) is used ONLY
   for a range the title itself unmapped (the title's own unmap means it will not write the old
   address without a new map; the new map commits RW before the deferred write proceeds, came_back
   re-checks writable). Where a deferred write lands when the range becomes a placeholder: it waits
   in came_back until the new mapping stands (the remap completes), then proceeds into the new
   committed RW pages; past the ~1 s bound the title gets a real AV on a page it never gave up
   (the named WT-A14 deviation, README sec 5 row 27), counted.
8. drop(changing) (371). Report REGRESSED to the ledger for THAT region only. On a failed
   re-reserve, fail LOUDLY, never hand the guest a broken address. SERIALIZED under PHYSICAL + the
   allocator switches so the re-reserve cannot race.
COST (honest): the let-go wait up to ~5 s + the title-store wait up to ~1 s, NOT a 2-3 ms copy
bound; both rare (a refusal/regression), not per frame.

MUST-FAIL (HT-FALLBACK-COPYOUT / contract_pb12_13_a_title_write_survives_a_region_fallback): write
V into the substituted unit, force REGRESSED, assert V at the title address AND through the
re-mapped views. FAILS under a bare release (V lost). PASSES under copy-out.
DURING-WINDOW must-fail (NEW, C4, contract_pb12_13_during_window_write_survives): inject a title
write V BETWEEN copy_page (294) and VirtualFree (304), for BOTH keep values. ASSERT V survives
(lands in the re-mapped views for keep=true, or the new mapping for keep=false; never lost). FAILS
on the keep=false path with the conditional `keep &&` window (no RO, no fault, V lands in the
private region, VirtualFree releases it, V lost). PASSES with the unconditional RO window (the
write faults, came_back defers it, it lands after the region is restored). POSITIVE: COPIED_OUT > 0,
the heap let go before release (no error 87), came_back calls-seen > 0 during the window, the
retained slices re-map. contract_pb11_15_a_fallback_re_reserve_is_serialized_and_retains_its_slices:
FAILS if the re-reserve races or the slices are dropped.
CLASS: I_Lim (the sequence exists; back PROVES the pages go back to a placeholder after the heap is
let go; the former "per-piece PRESERVE is error 87 / impossible" claim WITHDRAWN). Error 87 holds
only WHILE the heap stands (MEASURED host API behaviour, I_Lim). NOT H_Lim.

### 3.3 ADDITION 3: PROSPECTIVE PB-18 ADMISSION + the independent GPU-side witness (REVISED, C1/C2/C3)

THE GAP (CODE, CONFIRMED P0-3): admission does not exist today. ringbook is RETROSPECTIVE
(epoch_violations rises only on chunk_taken 315-316 / chunk_given_back 360-361 when reader >
finished_now()); declare_l0_stable is dead code (zero production callers), L0Dma.stable never set
true; l0_epoch_class default OFF, so the direct route is gated ONLY by l0_run_allowed (no epoch
term). The default direct L0 route is the MEASURED-FAIL live config (card canary FAIL run 070512).
AND the epoch gate is INERT on the live route: reader is set ONLY by live_pages (ringbook.rs:593,
the copy-route refresh path), so for a substituted unit reader stays 0 and epoch_violations can
NEVER fire; an in-place rewrite of a held chunk is neither take nor give-back, so it reads 0 too.

THE DESIGN (a DEPENDENCY of enabling live consumption; count/canary VALIDATE, they never LICENSE):
1. THE PREVENTING MECHANISM = THE PER-CHUNK HOLD + WRITE PREVENTION (sec 4.2, REQUIRED, C1). NOT
   frame-level gate (C0). A mechanism that BEFORE the submit call guarantees, for every byte the
   run reads, from record to the consuming fence: (1) the chunk is not given back and taken again
   (its give-back held to that fence), AND (2) the title does not write those bytes while it holds
   the chunk. It must be IN and its must-fail demonstrated BEFORE the live arm is enabled. A
   measured run-ahead bound is evidence, not a mechanism.
2. THE LIVE-ROUTE READER-RECORDING POINT (NEW): on the direct-read route the refresh is removed, so
   live_pages is never called for the substituted unit. The observer MUST record the reading
   submission when a submission REFERENCES a chunk range (at the placed-serve / list-record point,
   host/send.rs:931-942), not via live_pages. It records the reading SUBMISSION ORDINAL in the book
   (for epoch_violations) AND the consuming FENCE in the hold ledger (for the hold, sec 4.2).
   Without this the whole epoch gate is inert (K15).
3. THE WRITE-BEFORE-FENCE COUNTER (NEW, closes the in-place-rewrite hole): for every told write
   span (writer_left 422 / observe_top 395 / the extended hooks), if the chunk's current reader is
   still unfinished (reader > finished_now()) and the span overlaps the chunk, count it. A write to
   a still-held chunk is neither take nor give-back, so epoch_violations stays 0 today; this sees
   it. This is the (c)(2) write-once evidence (sec 4.2).
4. THE GPU-SIDE READBACK CANARY ARM (NEW, the independent detector for the live route): a
   diagnostic compute pass reads a small known part of each chunk at execution into a readback
   buffer; the CPU compares it with the EXPECTED bytes the title wrote before submit (the
   wrong-material lesson, zero-copy.md sec G). Run in a SEPARATE canary arm, NEVER the measured arm.
   The L0 prompt canary tests the COPY route's destination and stalls submit; it cannot witness the
   live read.
5. THE GATE: epoch_violations = 0 AND write_before_fence = 0 AND the canary arm clean, EACH with its
   injected positive control. Canary FAIL while the book reports 0 = coverage gap, route closed.
6. COVERAGE (MEASURED, not proven): every path that takes/writes/gives-back/releases/reads a chunk
   enumerated and hooked, each with a positive control. The full writer set (THEIRS ringhook RVAs,
   our current coverage in parens): slow paths 0x4d9f450/0x4e32460 (HOOKED), take 0x5c280 (HOOKED),
   give-backs 0x1f75eb0/0x24749d0 (HOOKED), per-pass writer 0x325b4f0 (HOOKED); ADD transform job
   0x4e333f0, record filler 0x4e4af00, the second allocator 0x31e30, per-frame arrays (parity flip
   0x3d0d80, AREA_BASE 0x8f23700, writers 0x4f3fc40), lock-free slot pools (alloc 0x4f3fad0/
   0x4f3f960, free 0x5244d50, tables 0x8f23608/0x8f23798), the remaining chunk users (+0x517a480,
   +0x50b8970) or prove they do not write. The third give-back/release site (the contract names it
   unhooked) MUST be found and hooked for the hold to cover every give-back. The bar is the
   PACKAGE's measured misses (4.8-6.6% best rclass2, ~8% lag 6 rab2, 11-19% mirror written pages),
   NOT the withdrawn ~99.9%.
7. RelevantDone IDENTIFIED, not presumed (PRIOR DEPENDENCY, C3): see sec 4.4. Identifying it as
   origin for INTER-frame reuse does NOT close the INTRA-frame hazard.

MUST-FAIL (HT-PB18-ADMISSION): a live read admitted on a retrospective count, or with a coverage
path lacking its positive control, MUST fail. The named tests:
contract_pb18_intra_frame_retake_not_prevented_by_origin_gate (sec 4.3, the decisive per-chunk test);
contract_pb18_per_chunk_hold_prevents_intra_frame_retake (sec 4.3);
contract_pb18_c2_in_place_rewrite_of_held_chunk_counted (the write-before-fence counter sees a
same-hold rewrite; FAILS today, the counter is new);
contract_pb18_c2_write_once_proof_required_for_admission (admission with an unproven write-once and
no write protection MUST fail; FAILS if the live arm admits on a retrospective zero alone);
contract_pb18_20_an_early_origin_tick_makes_the_live_arm_refuse (FAILS under retrospective-count
admission); contract_pb18_22_the_live_route_records_its_reader (FAILS with reader=0 on the live
route); contract_pb18_23_the_gpu_readback_canary_sees_a_stale_live_read (FAILS on an injected reuse,
PASSES with honest done); contract_pb18_24_relevant_done_is_identified_not_presumed;
contract_pb18_atomic_protect_then_check_then_record (sec 4.2);
contract_pb18_hold_excludes_title_satisfied_wait (sec 4.2);
contract_pb18_hold_does_not_release_early (sec 4.2).
POSITIVE: the injected early-done take/give-back MUST raise epoch_violations; each counter fires on
its injection; the canary FAILS on an injected reuse and PASSES with honest done.
CLASS: route (c) U_Lim (NOT MEASURED, NOT ADMITTED); the missing admission/witness/hold machinery
I_Lim (buildable); the default live route's measured canary FAIL is MEASURED, not H_Lim. PB-13
stays the only H_Lim.

### 3.4 ADDITION 4: CONTRACT-PRESERVING NO-OP SEMANTICS (carried, with C8/C11 precision)

THE GAP (CODE, CONFIRMED P0-4): split/coalesce are virtual bookkeeping (defensible); physical map
and scatter carry backing AND CONTENT, so a blanket return-the-address DROPS the new pages' bytes.
Protect must still record the asked class. An early return at the allocation site skips the eight
registrations, so it must substitute-and-continue.

Per intercepted operation (carried from rev1, verified):
(a) SPLIT/COALESCE (title_virtual_free 2712-2714): VIRTUAL BOOKKEEPING, no-op returns 1, keeps the
run private + its GPU-RO record (PB-17). Insert the pool check BEFORE the lowprivate check (2702);
the early return does NOT call title_memory_freed (2722) / write_combined_released (2724) /
protection_freed (2731), so the records stand. Must-fail: a split that clears the GPU-RO record.
(b) PHYSICAL MAP (XMemMapPhysicalPages 1586): PHYSICAL BACKING + CONTENT. No-op ONLY if the pages
are already shown (same-page check, lowprivate::same precedent 213-222 used at 1618-1620); ELSE
COPY the new pages' bytes INTO the pool (lowprivate::make copy-in pattern 435-441); ELSE refuse/
fall back via copy-out (sec 3.2). Must-fail contract_mem14_a_map_shows_the_pages_it_maps: fill a
page, map it, read it through the pool; FAILS under the bare no-op (zeros); PASSES with copy-in.
(c) SCATTER (1744/1997): same class, per-page. Filter PER ADDRESS (not one holds(base,n*PAGE) span
check): no-op only the pool entries, map the rest, return success when all were pool pages, count
mixed calls. Must-fail contract_mem19_14_a_scatter_filters_pool_pages_per_address.
(d) PROTECT (VirtualProtect, NOT hooked, exports 2748-2763): ADD an export ONLY WHEN ON (off = no
export, byte-identical). The no-op MUST STILL RECORD the asked class (note_protection 260 /
title_memory_protection 269, the RAW asked bit before masking) even though host protection stays
RW. *old = the guest's tracked previous asked protection (NOT always RW). A non-RW protect on a
substituted range -> refuse (fail-closed) or sign-off. Must-fail
contract_mem10_14_protect_returns_the_guests_previous_protection; mc3_off_installs_no_protect_export.
(e) PLAIN RELEASE/DECOMMIT of a held range: NO-OP (return success, KEEP the region + its class/
GPU-RO/WC records, count). NEVER run the record-clearing order (2720-2731) before a host call that
can fail 87 (2737). If the title depends on a real free, the COPY-OUT fallback (sec 3.2, whole
unit). Must-fail contract_pb11_14_a_release_inside_a_substituted_region_keeps_the_region_and_its_class.
(f) THE ALLOC INSERTION (xmem.rs:144): SUBSTITUTE at AND CONTINUE (garlic-style 213-230). THE
EIGHT run on the RESERVATION call only (C8, P2-1 precision in sec 2 row 5); the per-piece commits
take 166-172 (memclass at 171). The registrations key on the ASKED kind, not the substituted shape.
#4 lowprivate::reserved MUST NOT note a pool-owned range (mutual exclusion). #2 track_virtual and
#6 onion are gated off (no MEM_COMMIT in the reservation's asked_kind, C11/P2-4); the census
confirms the commit shape. #7 write_combined fires only if the RESERVATION asked WC (asked & 0x400);
the piece commits do not reach 289; for a REFUSED piece that stays on the copy route those consumers
read the WC class, and the census confirms the per-piece class records (via 171) feed them.
Must-fail HT-NOOP-SEMANTICS: a physical map of NEW pages MUST copy in or refuse, never drop; the
asked class MUST be recorded; an early return that skips the eight MUST fail.
CLASS: I_Lim. The 0x20406000 piece-commit "already a no-op in both trees" claim REFUTED as literal
for our tree (the constant is PAGES_64K|MEM_RESERVE|MEM_REPLACE_PLACEHOLDER, handled at 166-172; no
separate no-op keyed on a bare 0x20406000). NOT H_Lim.

### 3.5 THE LATE-WRITE INTERFACE (CONSUME, do not duplicate; carried)

The pool's placed_card serve has NO copy/fetch/landing (heap None, card None; every copy/land/
compare path returns early on place). So put-back is REMOVED BY CONSTRUCTION for the served unit.
The late-write protections bind what STAYS on the copy route: the REFUSED pieces (3/4 if the bus
probe refuses, or the whole registered buffer if not substituted) stay WHOLLY on the old guarded
copy path, where the GENERAL title-wins merge (safecopy::merge + the CAS, LATE sec 4.1) protects
the newer write (NOT VICTORY_GPU_RO_LEAVES, which skips only GPU-RO). The in-region card-copy hybrid
is STRUCK. The per-dword CAS against held (LATE sec 4.1) and the placed-copy GPU-write declaration
(ALLOC sec 5.2b) are CONSUMED for any landing into a range that aliases the pool backing; the pool
does NOT re-implement them. The co-owned AllocRecord v1 {generation, last_writer_flight,
writer_fence, writer_landing} is the shared record. MUST-FAIL (consumed):
contract_pb12_14_a_title_write_after_a_live_fill_survives_the_landing;
contract_pb13_placed_copy_writer_declared; contract_late_cas_during_merge. The pool's own must-fail:
the served unit has NO landing (put-back 0.00 MB/frame, the UB=0 OFF arm shows it > 0).

## 4. GATE 4a AND THE REQUIRED PER-CHUNK MECHANISM (REVISED, C0/C1/C2/C3)

USER AUTHORIZATION (carried): an OPT-IN pacing experiment, NOT a default pacing change. Behind a
switch, default off, no default flip. The user's distinction: pacing silence gives IMPLEMENTATION
FREEDOM, not freedom to violate observable synchronization guarantees. SILENT IS NOT A LICENCE.
The per-chunk hold's give-back timing is ALSO SILENT (zero-copy.md:119-120), opt-in, sign-off.

### 4.1 THE CONTRACT RULING + gate's code-correct inter-frame bound (C0, C9, C10)

THE FROZEN CONTRACT RULING (KIT, zero-copy.md:175-178, verbatim in our own words): "FRAME-LEVEL
SYNC IS TOO COARSE: PB-18 is a per-chunk rule. Pacing (PresentX hold, ORIGIN GATING, present drain)
bounds frames, not chunks: with even one frame of CPU lead a ring chunk can be rewritten before the
card reads it (holds whenever a chunk is given back and taken again INSIDE ONE FRAME)." The
contract names origin gating (gate) EXPLICITLY as too coarse. PB-18(c) (lines 100-106) requires,
BEFORE the submit call, a mechanism that for every byte the run reads, from record to the reading
submission's fence: (1) the chunk is not given back and taken again (its give-back held to that
fence), AND (2) the title does not write those bytes while it holds the chunk. GATE PROVIDES
NEITHER per-chunk guarantee. Gate is STRUCK as the live-arm preventer (C0).

WHAT GATE DOES (CODE, code-correct, the refute could not break it): gate (level 2,
throttle.rs:611-613 -> origin_wait 359 -> origin_wait_for 366 Want::Present back=1) holds origin
token T until T-1's present mark LANDS. The gate mark (look_for 240) = present_mark.max(every
flight mark of T-1 AND all older frames), so it covers ALL T-1 graphics flights, not only the
present. wait_frame_for 435 -> book.wait_mark 445 -> card.wait_landed 448 -> host::wait_landed 7176
waits until landed_items >= mark. landed_items counts NON-WRITER flights too (landable 4263 returns
the count of line items from the front whose fence <= GetCompletedValue; every flight signals the
one host fence; relay_land increments landed_items). So a ring-reading draw (a non-writer) IS
covered once executed and landed. Gate's read-coverage claim is CODE-correct. It is a valid COARSE
INTER-FRAME bound: IF the title's ring-chunk reuse for frame T is keyed on origin T (RelevantDone =
origin), gate bounds the INTER-frame run-ahead. It does NOT bound the INTRA-frame chunk-pool
recycling (keyed on no frame signal), and it is NOT the PB-18(c) preventer.

GATE'S TWO NAMED LIMITS (C9, C10):
- INERT WITHOUT RELAY (P2-2): host.rs:7155-7179 without relay -> landed_items=u64::MAX, line_mark=0,
  wait_landed returns true immediately; relay() (4181) = late_stage()>0 && shadow::relay();
  shadow::relay (2699) defaults ON (VICTORY_RELAY default "2", 2674) unless keeps(); late_stage
  (4091-4105) returns 0 if VICTORY_GPU_TIMING set. So gate is live in the default config but
  SILENTLY inert if an arm sets VICTORY_RELAY=0, or keeps(), or VICTORY_GPU_TIMING. The four arms
  hold VICTORY_RELAY=2, keeps OFF, VICTORY_GPU_TIMING unset identically, else the preventer-ON arm
  is silently a clock tick and the must-fail difference vanishes. An instrument-live positive: the
  ON arm shows origin wait held > 0 (calls-seen), so a zero-hold ON arm is detected as inert, not as
  "prevents". NOTE: the per-chunk HOLD keys on the host FENCE (GetCompletedValue), NOT landed_items,
  so it does NOT depend on relay (sec 4.2); a read is consumed at execution and the fence signals
  after execution (fence honesty MEASURED, PB23-TITLE-SYNC-1 a).
- THE MOST=250 ms GIVE-UP ESCAPE (P2-3): throttle.rs:59 MOST=250 ms; every wait is bounded and
  counted when it gives up. wait_frame_for 448 card.wait_landed(mark, until) returns false on
  timeout; held(..., !landed, ...) sets gave_up; frame_wait returns and the origin IS handed out.
  In a card-bound scene (>250 ms to land T-1), gate GIVES UP and hands origin T to the title WITHOUT
  T-1's reads landing. Gate's guarantee is CONDITIONAL on no give-up; a give-up permits the
  forbidden reuse even with gate ON. Live admission (for gate as a coarse bound) requires give-ups=0
  on the road, or the residual hazard named. Must-fail: a forced-timeout case (the card held > MOST)
  shows the origin handed out early. This compounds C0: even the inter-frame coverage gate claims is
  BOUNDED. NOTE: the per-chunk HOLD has NO early-release escape (sec 4.2); its bound expiry fails
  loud and KEEPS holding, unlike the gate.

WRITER_N (level 4, CODE throttle.rs:615-617 -> origin_wait_for Want::Writers back=2): origin T waits
until frame T-2's last WRITER flight landed (and older). Ring-reading draws are NON-writers
(WRITES_ bits 533-536 are title-memory writes), covered ONLY if before the waited writer mark.
writer_n does NOT guarantee T-1's reads complete; STRICTLY WEAKER than gate for the ring read. It
is also NOT a PB-18(c) preventer (frame-level, too coarse). Evaluated only as a coarse bound.

### 4.2 THE REQUIRED PER-CHUNK MECHANISM (C1, the concrete design; UNBUILT, I_Lim)

This is the REQUIRED PB-18(c) preventer, promoted from rev1's "narrower alternative". It protects
the SPECIFIC memory whose lifetime matters (the chunk an outstanding GPU read references) instead
of slowing the whole title (the user's endorsed direction, C13; the alignment benefit needs
demonstration, sec 4.7). It is UNBUILT; its own design + independent refute is a prior dependency of
C-exercise. Switch VICTORY_PB18_HOLD (launch, OnceLock, default off = byte-identical).

PART 1: THE HOLD LEDGER + THE LIVE-ROUTE READER POINT (PB-18(c)(1), PB-15, PB-7, GX-A12).
A new ledger (in ringbook or a sibling hold module) maps chunk_base -> Hold { reader_submission:
u64 (the book ordinal), consuming_fence: u64 (the host fence value), line_mark: u64 }. SET at the
live-route reader-recording point (sec 3.3 item 2): when a submission is recorded that REFERENCES a
chunk range (at the placed-serve / list-record point, host/send.rs:931-942), BEFORE the submit call
returns, for each chunk C the submission reads, set hold(C) = the reading submission's consuming
fence F. F is the host fence value that signals AFTER the reading draw L executes (every flight
signals the one host fence; the card executes in queue order, so F completes => L executed => L read
C). The hold keys on the GPU FENCE edge (a read is consumed at execution; CPU landing is NOT needed
for a read, PB-7's two edges), so it does NOT depend on relay (unlike the gate, C9). The book records
the reading SUBMISSION ORDINAL (for epoch_violations); the ledger records the FENCE (for the hold):
two keys, one record. RULE KEPT: PB-18(c)(1) (give-back held to the consuming fence), PB-15
(PB-18-legal source at the submit call), GX-A12 (the fence is honest, told after the card ran).

PART 2: THE GIVE-BACK HOLD (the preventer half 1, PB-18(c)(1); SILENT timing, sign-off).
In ringhook give_before (victory-hle/src/ringhook.rs:221-237, the ENTRY hook on GIVE_BACKS
[0x1f75eb0,0x24749d0] AND the third release site once found), BEFORE the original give-back body
runs, walk the r8 chunk-node chain (through +0x38, bounded 64 as today); for each ring chunk C with
an active hold(C) whose fence F is not yet complete (host.fence.GetCompletedValue() < F), WAIT on
the title's OWN thread until F completes (poll the fence completed value, or wait on the fence
event). Only then let the original give-back proceed (return C to the title's pool).
- WHAT HOLDS THE CHUNK: the hold ledger entry + the blocked give_before call. C is not returned to
  the title's free pool until F completes, so the title's next take cannot get C.
- WHO PREVENTES THE WRITE (half 1): the give-back hold prevents the GIVE-BACK-and-RETAKE (C never
  re-enters the pool while held). It does NOT prevent an in-place rewrite by the current holder
  (that is half 2, Part 3).
- WHAT THE TITLE OBSERVES: its give-back call BLOCKS (returns later than it would have). A
  title-visible TIMING change: SILENT (the kit does not guarantee allocator-call timing), counted
  (hold wait ms, hold events, pool-dry/take-fail events), needs sign-off (zero-copy.md:119-120:
  "Holding a give-back until the fence changes title-visible timing: SILENT, counted first, needs
  sign-off"). The title's allocator STATE stays consistent: the give-back runs on the title's own
  thread after the wait, so the free-list push happens on the thread the title expects (no
  cross-thread allocator call). WT-A1 is about WRITES, not allocator calls; blocking an allocator
  call is not a WT-A1 write fault (it is a title-visible wait, SILENT). If the pool runs dry (all
  chunks held), the title's take fails/blocks per its OWN behavior (U_Lim: what the title does on
  pool exhaustion; counted, SILENT, sign-off).
- RULE KEPT: PB-18(c)(1). RULE SILENT: allocator-call timing (counted, sign-off). WT-A1 not violated
  by half 1 (no write fault).
- DEADLOCK EXCLUSION (named, GX-A17/GX-A16, its own must-fail): the hold blocks the title thread
  until F completes. F completes only if L executes. If L contains a TITLE-SATISFIED wait (a held
  list, queue.rs submit_split, GX-A17: a Wait packet satisfied by a later CPU store), and the store
  must come from the SAME thread now blocked in give_before, F never completes -> DEADLOCK.
  EXCLUSION RULE: the live serve admits a submission to the per-chunk hold ONLY if it carries NO
  title-satisfied wait (we translate the list; we know its Wait packets). A submission with a
  title-satisfied wait is served by COPY (fail-closed), never the live hold. Must-fail
  contract_pb18_hold_excludes_title_satisfied_wait: a live submission with a CPU-satisfied Wait + a
  give-back on the satisfying thread MUST be refused to copy, not held; FAILS if the hold admits it
  (deadlock detected by timeout).
- BOUND, NO EARLY-RELEASE ESCAPE (named, unlike the gate's MOST give-up, C10): the hold waits with a
  generous bound (the 5 s let-go precedent, shadow.rs:1766). On expiry it does NOT release the chunk
  (releasing early reopens the hazard); it counts hold_over_bound, fails LOUD, marks the unit
  REGRESSED (refuses future live serves), and the blocked call CONTINUES to wait (a card that never
  completes is a GX-A16-class fatal hang, which the hold inherits, not creates). Must-fail
  contract_pb18_hold_does_not_release_early: a forced-slow card (> bound) shows the chunk still
  held, the give-back still blocked, hold_over_bound counted; FAILS if the hold releases on timeout.
- ALTERNATIVE (named, NOT primary, I_Lim/U_Lim): deferred completion (suppress the give-back's
  free-list push, complete it on a worker thread when F lands). Rejected as primary because it calls
  the title's allocator from OUR thread (the lock-free slot pools / second allocator are the title's
  own structures; cross-thread free is U_Lim, may race the title's protocol). The blocking hold keeps
  the call on the title's thread. Named with its own burden, not built.

PART 3: THE WRITE-PREVENTION HALF (PB-18(c)(2); the title must not write the read bytes while it
holds the chunk, from record to the consuming fence). The contract names two routes: write
protection, or proven write-once use.
- WRITE PROTECTION (the contract's first example): VirtualProtect RO / PAGE_GUARD on the chunk range
  from record to fence. BLOCKED in the substituted pool (I_Lim, MEASURED): the pool heap opens the
  WHOLE registered buffer (174 MiB), every chunk is inside the opened part, and VirtualProtect on
  pages in a standing heap fails error 87 (inplace.rs:33-36: "While a heap opened from an address
  stands, the title cannot ... protect the pages in it ... Pages outside the opened part are free to
  change"). So per-chunk write protection inside the standing-heap pool is I_Lim (the heap could be
  let go first, but that defeats the live serve). NOT H_Lim (a different home that permits protection
  could do it; the let-go-first cure exists but costs the live read). If used, it is a WT-A1
  deviation (fault+wait, sign-off). Named honestly, NOT the buildable route here.
- PROVEN WRITE-ONCE USE (the contract's second example, the BUILDABLE route, U_Lim until measured):
  establish that every write to a chunk lies between take(C) and the reading submit call, and no
  path rewrites a held chunk in place after its reading submit. WHAT ESTABLISHING IT REQUIRES:
  (i) FULL WRITER COVERAGE (sec 3.3 item 6): every path that writes a chunk enumerated and hooked
  (the current set + transform job 0x4e333f0, record filler 0x4e4af00, second allocator 0x31e30,
  per-frame arrays, lock-free slot pools, chunk users +0x517a480/+0x50b8970), each with a positive
  control (an injected write on that path MUST be reported).
  (ii) THE WRITE-BEFORE-FENCE COUNTER (sec 3.3 item 3): for every told write span overlapping a
  chunk whose reader is unfinished, count it. This sees the in-place rewrite (neither take nor
  give-back).
  (iii) THE STRUCTURAL LIFECYCLE ARGUMENT: the title's chunk lifecycle is take -> fill (writes) ->
  submit (reads) -> give-back; the fill writes complete before the submit call; no hooked path writes
  a chunk after its reading submit while held. Established by (i)+(ii) reading ZERO on the ROAD
  ladder with every positive fired, PLUS the enumeration argument that no unhooked writer exists.
  "PROVEN" = coverage established (every path hooked + positive controls) AND the counter zero on the
  road AND the structural argument. It is U_Lim until measured; a retrospective zero ALONE is NOT the
  proof (the contract: admission PROSPECTIVE, a count is evidence never a licence). The proof shape
  the contract allows for (2) is "proven write-once use"; the design states what proving it requires
  and that it is NOT yet established.
  DISPOSITION if write-once is DISPROVEN (any in-place rewrite observed, counter > 0 with its
  positive): (c)(2) cannot be met by write-once; write protection is error-87-blocked (I_Lim); the
  live serve is REFUSED for that unit (fail-closed to copy). Named.
  RULE KEPT: PB-18(c)(2), WT-A1 (KEPT, no protection change, no write fault). NOTE: (c)(2) is
  STRICTER than CP-A2's race freedom (a post-submit pre-done write is a legal race per CP-A2/CP-A25,
  but route (c)'s FROZEN admission forbids it). The design keeps the frozen stricter rule and says so
  (it does not relax it; per CLAUDE.md, state where a rule is stricter than the contract's bare
  freedom). WHAT THE TITLE OBSERVES (half 2, write-once route): NOTHING new (no protection change, no
  fault; the write-once proof is an observation of the title's own behavior, not a change to it). This
  is the advantage of the write-once route over write protection: no WT-A1 deviation.

PART 4: THE ATOMIC ADMISSION ORDER (PB-18 "ADMISSION IS ATOMIC", protect-then-check-then-record, no
check-then-protect gap). At the live-route reader-recording point, BEFORE the submit call returns:
(1) TAKE the hold on C (half 1); the write-once proof status (half 2) is a per-UNIT admission
condition already established before the live arm is enabled, not a per-submit protection; (2) CHECK
the source is still the intended epoch (the chunk's reader/epoch book); (3) RECORD the reader.
RELEASE the hold at the consuming fence. The check-then-protect gap is FORBIDDEN: the hold is taken
FIRST, then the epoch check, then the record. Must-fail
contract_pb18_atomic_protect_then_check_then_record: a release or write injected between the check
and the hold MUST fail; FAILS under check-then-protect (check passes -> another thread releases or
writes the chunk -> protection taken -> card reads the wrong epoch). PRECISION: half 2 (write-once)
is a per-UNIT admission proof (established once on the road ladder before the live arm is enabled);
half 1 (the hold) is per-submit (set at record, released at fence). The atomic order applies to the
per-submit hold. If write-once is not established, the live arm is REFUSED (no per-submit hold cures
an unproven write-once).

PART 5: THE WITNESS (sec 3.3, VALIDATE never LICENSE). The GPU readback canary (expected bytes), the
write-before-fence counter, epoch_violations, the live-route reader point. The canary arm is a
SEPARATE diagnostic arm (C-exercise), never the measured arm. Canary FAIL while the book reports 0 =
coverage gap, route closed.

CONTRACT RULES EACH PART KEEPS (summary): hold ledger + reader point -> PB-18(c)(1), PB-15, PB-7
(GPU fence edge), GX-A12. Give-back hold -> PB-18(c)(1); SILENT allocator timing (counted, sign-off);
WT-A1 not violated. Write-once proof -> PB-18(c)(2), WT-A1 (kept); stricter than CP-A2 race freedom
(stated). Write protection alternative -> PB-18(c)(2) but I_Lim (error 87), WT-A1 deviation if used.
Atomic order -> PB-18 admission atomic. Witness -> PB-18 coverage. Deadlock exclusion -> GX-A17,
GX-A16. Bound/no-early-release -> PB-18(c) guarantee (a give-up would permit the reuse).
CLASS: I_Lim (the mechanism is buildable: the hook machinery exists, the hold ledger + fence wait are
new); U_Lim (the write-once proof not measured; whether the title recycles intra-frame on the road
not measured). NOT H_Lim. PB-13 stays the only H_Lim.

### 4.3 THE MUST-FAILS (C2; the both-witnesses rule, LEAN-VERIFICATION-LEVELS-1)

THE DECISIVE INTRA-FRAME TEST (the refute's named test):
contract_pb18_intra_frame_retake_not_prevented_by_origin_gate.
- MODEL: a ring with chunks C, C' free; the hold ledger; the gate (level 2) ON or OFF; the live serve
  ON for the unit; the card execution controlled by the test (pause/resume); the GPU readback canary
  with EXPECTED bytes. Synthetic, in the canary/test arm, NEVER a live guest write in the measured
  arm.
- REACHABLE SATISFYING WITNESS (hold ON): from init, take(C) [chunk_taken fires], write V1 to C,
  record+submit draw L reading C [hold(C)=F_L set, reader(C)=L ordinal], L queued (card PAUSED).
  STILL INSIDE frame N (no origin N+1 requested, no flip, no fence the title waited for): give_back(C)
  [give_before sees hold(C)=F_L unfinished -> BLOCKS]. The test resumes the card; L executes, reads
  V1; F_L completes; give_before unblocks, the give-back proceeds, C returns to the pool. take(C)
  again [now permitted], write V2. CANARY: L read V1 = expected. epoch_violations=0,
  write_before_fence=0, retake_before_fence=0. A LEGAL REACHABLE execution satisfying PB-18(c),
  constructible from init by a valid event sequence with the guards satisfied.
- WELL-FORMED VIOLATOR (hold OFF, gate ON): from init, take(C), write V1, record+submit L reading C
  [reader(C)=L, NO hold], L queued (card PAUSED). Gate ON holds origin N+1 (but origin N+1 is NEVER
  requested in this sequence). STILL INSIDE frame N: give_back(C) [proceeds, C returns to pool],
  take(C) again [gets C], write V2. Resume card; L executes, reads V2. CANARY: L read V2 != expected
  V1 -> FAIL. retake_before_fence fires (chunk_taken while reader(C)=L unfinished). epoch_violations
  fires (ringbook 315-316). The CONFIRMED hazardous reuse (contract ladder line 165-167), REACHABLE
  WITH GATE ON.
- THE DECISIVE ASSERTION: gate ON + hold OFF MUST STILL report the violation (proving gate does NOT
  prevent the intra-frame hazard). If the test model EXCLUDES the intra-frame retake when gate is ON
  (as the old inter-frame test did by keying reuse on origin N+1), the test is VACUOUS for the
  per-chunk claim.
- BOTH-WITNESSES (LEAN-VERIFICATION-LEVELS-1): the satisfying witness (hold ON, L reads V1) is
  constructible from init; the violator (hold OFF, L reads V2) is well-formed and constructible (the
  model does NOT exclude it by definition). WHY THE OLD INTER-FRAME TEST WAS VACUOUS FOR THIS CLAIM:
  its violator was keyed on origin N+1, which gate holds BY CONSTRUCTION, so with gate ON the bad
  execution was IMPOSSIBLE IN THE MODEL -> "gate prevents it" passed without testing the intra-frame
  hazard (the type excluded the bad execution; a theorem whose type rules out the bad execution is
  vacuous, flagged not counted as a safety result). The new test's violator is keyed on the CHUNK
  POOL (no frame signal), so it is reachable with gate ON, and the theorem has content.

THE HOLD'S OWN MUST-FAIL: contract_pb18_per_chunk_hold_prevents_intra_frame_retake. Four cells, the
difference attributable to the HOLD (not the gate):
  (gate OFF, hold OFF): violation (L reads V2).
  (gate ON, hold OFF): violation STILL (the decisive cell, gate does not prevent it).
  (gate OFF, hold ON): prevented (L reads V1; the give-back blocked, re-take gets C').
  (gate ON, hold ON): prevented.
POSITIVE: the hold-ON cells are reachable satisfying witnesses; the hold-OFF cells are well-formed
violators. FAILS if the hold does not block the give-back (the re-take gets C, L reads V2).

THE WRITE-ONCE HALF MUST-FAILS:
contract_pb18_c2_in_place_rewrite_of_held_chunk_counted: a same-hold rewrite AFTER record, BEFORE the
consuming fence (the title still holds C, writes V2 without give-back/re-take), MUST be counted by
write_before_fence. FAILS today (the counter is new; an in-place rewrite is neither take nor
give-back, so epoch_violations stays 0). POSITIVE: the injected rewrite fires the counter.
contract_pb18_c2_write_once_proof_required_for_admission: admission with an UNPROVEN write-once (no
coverage-established zero, no structural argument) and no write protection MUST fail. FAILS if the
live arm admits on a retrospective zero alone (the contract: a count is evidence, never a licence).

THE INTER-FRAME TEST (rev1 sec 4.3, KEPT but RE-LABELLED, C0):
contract_pb18_preventer_off_permits_forbidden_reuse now tests ONLY the INTER-frame hazard
(origin-keyed reuse): frame N writes C (V1), executes L; origin N+1 tick returns while L is queued
(level 0); the title takes C FOR N+1, writes V2; the card runs L, reads V2. Gate OFF permits it; gate
ON prevents it (origin N+1 withheld until N's present landed), attributable to the level (the
four-arm split). This is a valid COARSE INTER-FRAME BOUND test with its own both-witnesses. It is
NOT the PB-18 per-chunk admission test and does NOT admit the live arm (the per-chunk hold is
required regardless). The admission test is the intra-frame one + the hold's must-fail + the
write-once must-fails.

### 4.4 COVERAGE + RelevantDone (C3, the prior dependency)

GATE governs (as a COARSE bound, NOT the preventer): the graphics-queue draws of T-1 that read the
ring (via the present mark = the whole frame's line); all T-1 graphics flights; the ORIGIN wait.
GATE does NOT govern: the FLIP wait (a clock tick at level 2, throttle.rs:619 fires flip_wait only at
level 1); fence values (a separate honest signal, unchanged); COMPUTE/DMA queues (not in the graphics
present mark); any reuse keyed on a signal other than origin; and THE INTRA-FRAME CHUNK-POOL
RECYCLING (keyed on no frame signal at all, C0). WRITER_N strictly weaker (T-2 writers only).
THE PER-CHUNK HOLD governs: the SPECIFIC chunk an outstanding live read references, from record to
its consuming fence, REGARDLESS of frame signal (inter- AND intra-frame). It does NOT govern: a
chunk read by a compute/DMA flight whose fence is not the recorded one (the reader point must record
the consuming fence of the ACTUAL reading submission, whatever queue; a compute/DMA read needs its
own fence recorded, named, not assumed); a write to a chunk by an UNHOOKED path (the coverage burden,
sec 3.3 item 6).

RelevantDone (PRIOR DEPENDENCY, still unidentified, U_Lim, C3). WHAT IDENTIFYING IT REQUIRES: the
sec 3.3 item 7 procedure (for every give-back record the latest done signal delivered before it and
the earliest after; if one signal always separates give-back from reuse with no others intervening,
it is the candidate; validate with the injected early-done control; if the procedure cannot
separate, the honest disposition is the hold or a refused live arm), PLUS the NEW requirement to
SEPARATE inter-frame (origin-keyed) from intra-frame (chunk-pool-keyed, no frame signal) reuse. The
road ladder must count intra-frame give-back-and-retake events (take/give-back hooks with frame-token
context: did an origin/flip/fence signal intervene between give-back and re-take? If NONE, it is
pool-keyed). STATE PLAINLY: identifying RelevantDone = origin for INTER-frame reuse does NOT close
the INTRA-frame hazard, because intra-frame recycling is keyed on NO frame signal at all. The
per-chunk hold is required REGARDLESS of the RelevantDone outcome. RelevantDone identification
informs whether gate's inter-frame bound is useful (a coarse run-ahead bound), but it is NOT the
admission gate. The admission gate is the per-chunk hold + write-once proof + witness. The
write-before-fence positive control MUST inject the intra-frame case (not only origin-keyed reuse).

### 4.5 COST + THE MS BAR + THE PICTURE-CORRECT REFERENCE (C7, M2/C13)

MEASUREMENT SPLIT (four arms, carried): measure pacing with substitution DISABLED and ENABLED
separately, so a placement improvement cannot conceal an expensive preventer. Arm 1 (sub OFF, pacing
OFF), Arm 2 (sub OFF, pacing ON), Arm 3 (sub ON, pacing OFF), Arm 4 (sub ON, pacing ON). Pacing cost
WITHOUT substitution = Arm2-Arm1; WITH = Arm4-Arm3; placement win WITHOUT pacing = Arm3-Arm1; WITH =
Arm4-Arm2. The arms hold VICTORY_RELAY=2, keeps OFF, VICTORY_GPU_TIMING unset identically (C9). The
per-chunk hold is a SEPARATE switch (VICTORY_PB18_HOLD); its pacing cost (the give-back waits) is
measured ON ITS OWN (hold ON vs OFF, substitution ON), never netted against the placement win.
METRICS: frame time (ms/frame, us/draw at matched draws); FRAME-TIME VARIANCE (p90/p99, std dev, the
gate give-up count, the hold wait ms / hold_over_bound / pool-dry events); CPU/GPU IDLE (origin wait
held ms, card idle between flights, submit-thread wait ms, the hold blocked ms). The instrument-live
positive: OFF arm run-ahead depth > 0 / early tokens; ON arm origin wait held > 0 / hold events > 0.

THE MS BAR IS A GROSS PRE-FILTER, NOT THE NET DECISION (C7, P1-4). The pool's asking+guard+compare
share (count stage) must EXCEED 1.5 ms (against the ~1.2 ms noise floor) before the substitution is
worth a run. Passing it does NOT establish a net win: the bus cost (the probe shows it large for
174 MiB) is NOT subtracted. The NET (CPU share - live bus cost - hold pacing cost) is the DECISION
quantity, judged by the matched-draws A/B + the card meter at the heavy spot + the picture goals.
PRE-REGISTER: the probe makes the whole-buffer live serve likely NET-NEGATIVE (174 MiB m=1 ~53 ms
live bus vs ~3.2 ms copy, vs a CPU share of at most a few ms); do not promise a prize before the count
arm's CPU credit and the real multiplicity are measured. Coz cannot speed a card-bound wait, so the
bus-read cost needs an intervene A/B, not a Coz null.

THE PICTURE-CORRECT REFERENCE (M2/C13, BINDS EVERY TOTAL A/B). EVERY matched-draw TOTAL A/B must
establish that BOTH arms are PICTURE-CORRECT (RT flicker pass, skinning faces pass) BEFORE its ms
delta is ADMISSIBLE as evidence. An arm that FLASHES is DISQUALIFIED as a reference, NOT credited
with its ms win. The ms bar is CONDITIONED on a picture pass on both arms. The report carries the
PICTURE VERDICT alongside the ms and NAMES which arm failed if one did. This governs which numbers
may be used as a performance REFERENCE AT ALL (stronger than the per-run acceptance goals).
CONSEQUENCES:
- Neither the probe (GPU-cost only) nor the exp4 frame line (hidden copy-back cost, C7) is a valid
  total-frame reference. The probe establishes hardware cost relationships only; the exp4 frame line
  understates the copy-back cost (deferred/hidden, symptom = flashes).
- The live serve OFF arm with the substitution ON but the hold OFF is the MEASURED-FAIL config (card
  canary FAIL, flashes): it is DISQUALIFIED as a reference. The valid picture-correct reference is the
  OLD COPY route (or the substitution with the hold ON, IF it is picture-correct). A ms delta against
  a flashing arm is NOT admissible.
- A design that wins ms and pays in flashes is NOT a win (the user's correction). The hidden copy-back
  cost's symptom (flashes) IS the RT flicker hard goal; the economic case cannot be judged on ms alone
  while the picture goal is open.

THE HIDDEN COPY-BACK COST (C7, where it must be measured). The exp4 "copying back 3.7-3.9 ms" is NOT
credited. Before any economic claim, the deferred copy-back work must be counted on a build/arm where
it is NOT hidden: the UNIFIED_BACK=0 arm (which declares GPU-RO landings and does the copy-back
explicitly) OR a count arm that names the deferred work (the lazy_holdback / lazy_compare deferred
queue + the map_decouple deferred mapping). The counter: the relay_land / late-stage deferred work ms
(the hidden copy-back is the deferred queue work), measured on the arm where it runs explicitly, NOT
the exp4 frame line's "copying back" figure. The build: a count exe with the deferred-work counters
ON, run on the UNIFIED_BACK=0 arm (or the explicit-copy-back arm) at the shop AND the road, matched
draws, BOTH arms picture-correct (M2). Only then is the copy-back cost a real ledger entry. Until
then the preparing/copies figures are INDICATIVE of CPU-boundness, not an economic ledger.

### 4.6 SCOPE (the per-chunk hold is NARROWER than the game-wide gate)

PACING (gate) affects the ENTIRE GAME: frame origin/flip are GLOBAL frame events (frame.rs:337-383,
called for EVERY frame). Gate holds EVERY frame's origin wait regardless of substitution. The COST
is game-wide; the BENEFIT (bounding inter-frame ring reuse) is per-region. The four-arm split
measures the game-wide cost on its own (Arm2-Arm1).
THE PER-CHUNK HOLD is NARROWER (the user's endorsed direction, C13): it touches ONLY the ring chunks
an outstanding live read references, and ONLY the threads giving back a held chunk wait, ONLY while
a live read is in flight. It does NOT slow every frame. This is architecturally closer to a native
unified-memory system: protect the specific memory whose lifetime matters instead of slowing the
whole title to protect one outstanding GPU read. The hold's pacing cost is measured ON ITS OWN (hold
ON vs OFF, sub ON), sec 4.5. IF the hold also resolves the flashing, correctness and performance
become ALIGNED rather than competing (C13); this STILL NEEDS DEMONSTRATION (sec 4.7), not assertion.
The hold changes title-visible timing (SILENT, sign-off); the pool-dry/take-fail behavior on
exhaustion is U_Lim (counted).

### 4.7 THE SIGN-OFF ASK + THE ALIGNMENT DEMONSTRATION (C13, needs demonstration)

THE SIGN-OFF ASK (revised): "Frame pacing is SILENT (GX-A31b/CP-A17); the per-chunk hold's give-back
timing is ALSO SILENT (zero-copy.md:119-120). I ask sign-off to RUN THE OPT-IN experiments, default 0
UNCHANGED, no default flip: (1) the four-arm pacing experiment (gate/writer_n as a COARSE inter-frame
bound ONLY, NOT the preventer), reporting the game-wide pacing cost ON ITS OWN; (2) the per-chunk
hold experiment (VICTORY_PB18_HOLD, opt-in), reporting the hold's pacing cost ON ITS OWN and
demonstrating the intra-frame must-fail (hold OFF permits the forbidden reuse EVEN WITH GATE ON, hold
ON prevents it). I do NOT ask to admit gate as the preventer (the frozen contract refutes it, C0). I
do NOT ask to flip any default. The live arm is admitted only by C-live-admission (sec 5) after the
per-chunk mechanism is built, exercised, and its must-fail + write-once proof + canary + net prize +
a PICTURE PASS ON BOTH ARMS are demonstrated."

THE ALIGNMENT DEMONSTRATION (C13, designed, NOT asserted as established). The user's hypothesis: IF
per-chunk ownership + write prevention also resolves the flashing, correctness and performance become
ALIGNED. To DEMONSTRATE it (not assert it):
1. MECHANISM CORRECTNESS: the intra-frame must-fail (sec 4.3) shows hold OFF permits the forbidden
   reuse (gate ON does not prevent it), hold ON prevents it; the write-once proof established; the
   canary clean with positives.
2. PICTURE PASS ON BOTH ARMS (M2): the hold-ON live-serve arm is PICTURE-CORRECT (RT flicker pass,
   skinning faces pass) at the shop AND the road; the picture-correct REFERENCE arm (the old copy
   route, or hold-ON) is also picture-correct. The hold-OFF live-serve arm FLASHES (the hazard
   visible) and is DISQUALIFIED as a reference.
3. THE MS DELTA ADMISSIBLE ONLY AFTER BOTH ARMS PICTURE-CORRECT: the hold-ON live serve must beat a
   PICTURE-CORRECT reference (not the flashing hold-OFF arm). If hold-ON is picture-correct AND faster
   than the picture-correct reference, alignment is DEMONSTRATED (correctness and performance both
   won). If hold-ON is picture-correct but NOT faster, correctness won without a perf prize (honest).
   If hold-ON FLASHES, the mechanism did not resolve the hazard (the write-once proof or the hold
   failed), and it is disqualified. The demonstration is a C-exercise/C-live-admission output, never
   asserted from the architecture alone.

## 5. STAGES (REVISED: the three-way C split, M4/C14; five milestones, not expanded)

Every stage: independent review of the diff (not its author), MAX reads it before any run,
tools/check.py NO NEW FAILURES (quote its line), the lock gated before a measured run. Agents never
launch or wait on a run; MAX merges ONE exe and runs ONE A/B. Nothing that holds or stores game
memory runs before review. THE FIVE MILESTONES: A (count), B (registry), C-build, C-exercise,
C-live-admission. Stage D stays DESCOPED research, not a new milestone (C14: do not expand the
roadmap).

STAGE A (COUNT ONLY, one commit, BUILDABLE after the text fixes): VICTORY_HOST_POOL_COUNT=1 (+ the
existing VICTORY_RING_BOOK, VICTORY_POOL_COUNT / placepool census from build-ringbook 182f46ffe,
VICTORY_PACE_COUNT). Default off = byte-identical. NO behaviour change, NO title-visible byte change
ON. Files: xmem.rs (reservation candidate capture + diag; split/commit/map/protect/free census hooks,
count only), hostpool.rs (census book, counters, line), backing.rs (owner registry READ-ONLY: stamp
at open + remap gen++ bookkeeping, NO consumer refusal, G3-style would-mismatch count), ringhook.rs/
ringbook.rs (extend writer coverage count-only; the live-route reader-recording point + the
write-before-fence counter + the hold ledger, count-only), shadow.rs/host.rs (pool share of guard/
asking/compare/copy, read census), pace-count + event ladder (run-ahead, done-signal honesty, the
INTRA-FRAME retake count). Counts: the ACTUAL reservation shape/site/size (raw kind/flags/protect/
base-null/placeholder; resolves the 0xb900000-vs-0xae00000 U_Lim and the kind-0x42000 branch
precision); the reserve-time cache protect (decides the MEM-A17 label); the five-piece split offsets/
protects; map/remap/unmap/alias rates + content-bearing source pages; CopyPageMappingsX pool hits;
DirectStorage destinations over pool pages; VirtualProtect reachability; protect/release/decommit
calls; the pool's share of guard faults / asking ms / compare ms / copy MB; OUR CPU reads of the pool
by kind; writer coverage (book vs guard faults, per-path positive controls); run-ahead depth + event
ladder rungs + the INTRA-FRAME give-back-and-retake count; the hook cost; the cached-shadow window.
THE INSTRUMENT-LIVE MATRIX: every zero counter has a positive at the same spot. THE ROAD LADDER RUN
(a road count run, ladder + run-ahead + intra-frame retake, recorder on, live arm OFF) is a Stage A
output / C-exercise gate. THE RelevantDone IDENTIFICATION PROCEDURE: run it; output a validated
candidate or an honest refusal; SEPARATE inter-frame from intra-frame (C3). Stage A DOES NOT decide
pieces 3/4 (the CPU census cannot see GPU traffic, PB-13); defaults them REFUSED, names the GPU-side
bus probe. Must-fail: contract_mc2_coverage, contract_mc3_off_inert,
contract_g3_readonly_registry_no_refusal. Positive: a deliberately aliased page counted; a known
write booked; each counter's instrument-live positive; the injected intra-frame retake counted.

STAGE B (OWNER REGISTRY REFUSAL, one commit, the FIRST behaviour change WHEN ITS SWITCH IS ON):
VICTORY_BACKING_OWNER=1 (default off = byte-identical). The registry refusal active for ALL homes,
co-owned with ALLOC order 1's gen. Fixes the competing-owner hazard; may fix the pre-existing
placeonion Drop/STATS underflow. THIS IS A BEHAVIOUR CHANGE: a second home on an owned range REFUSED
(fail-closed to copy, PREFER COPY when the first owner's serve is an unadmitted direct read). GATED
on: Stage A's registry census read (G3 would-mismatch rate), independent review, MAX read. It is a
correctness fix INDEPENDENT of gate 4a AND of the per-chunk mechanism; it does NOT require them.
Must-fail: contract_pb03_second_home_on_owned_range_refused, contract_pb04_remap_invalidates_ownership,
contract_pb08_borrower_keeps_backing, contract_pb09_registry_retire_wait_outside_leaf (C5). Positive:
one owner resolves in both paths; the in-flight borrower keeps its backing; the lookup completes
during the let-go wait. Files: backing.rs, inplace.rs, shadow.rs, placeonion.rs/placegarlic.rs,
xmem/lowprivate.rs, watch.rs (the remap/free hooks bump gen + retire under the LEAF, the let-go wait
OUTSIDE the leaf).

STAGE C, THREE DISTINCT DECISIONS (M4/C14). Building, exercising, and admitting are SEPARATE; evidence
is gathered WITHOUT prematurely declaring the mechanism safe.

C-BUILD (build the experimental mechanism blind, behind a switch, off by default; one commit):
VICTORY_HOST_POOL=1 + VICTORY_PB18_HOLD=1 (default off = byte-identical). The make answers the
reservation with one committed host region below 4 GiB, the contract-preserving no-ops (sec 3.4), one
heap, the placed_card serve infrastructure, the copy-out fallback (sec 3.2, unconditional RO window),
the per-chunk hold machinery (sec 4.2: hold ledger, give-back hold, reader point, write-before-fence
counter), the GPU readback canary arm infrastructure. THE LIVE UNIT IS THE REGISTERED BUFFER (ring+
3/4, 0xae00000) or the whole 0xb900000 reservation, NOT the ring alone (PB-6 whole-buffer
eligibility). NO in-region hybrid.
GATED ON (all producible by the stages/text that PRECEDE the build, NOT circular):
  1. Stage A census: alias/content/CopyPageMappingsX/DirectStorage answers safe (else refuse/copy-in).
  2. Stage B registry IN (exclusive ownership, no second heap).
  3. The per-chunk mechanism DESIGNED + REFUTED (this revision + its independent re-refute): a TEXT
     gate, producible before the build.
  4. The ROAD LADDER (Stage A count run, live arm OFF): 0 confirmed hazardous reuse on the ROAD, the
     intra-frame retake count, the RelevantDone procedure output.
  5. The MS BAR (Stage A count): the pool's GROSS asking+guard+compare share > 1.5 ms (a PRE-FILTER,
     conditioned on a picture pass on both arms when measured, M2).
  6. The four-arm pacing cost A/B acceptable ON ITS OWN (user sign-off, SILENT) for gate as a COARSE
     bound (NOT the preventer).
  7. The observer counts (epoch_violations, write_before_fence) from the ringbook observer (hooks the
     title's ring operations regardless of serve route): Stage A outputs.
  8. The write-once proof PROCEDURE's coverage ENUMERATION + hook build (its ESTABLISHMENT is a
     C-exercise output, needs the road ladder with the extended hooks).
"NOT built blind" applies to these TEXT/census gates. The canary and bus probe are NOT C-build gates
(they need the built serve); they are C-exercise outputs (C6 fixes the circularity).
Must-fail (the build's own controls, synthetic/off): contract_mc1_window (G-12),
contract_mc3_off_byte_identical (incl the export), contract_mc4_one_allocation,
contract_mc5_no_ops + calls-seen, contract_mc8_content_map, contract_mc9_cache_property,
contract_mc10_alias, contract_mc11_per_region_fallback, contract_pb12_13_write_survives_fallback,
contract_pb12_13_during_window_write_survives (C4), contract_mem14_map_shows_pages,
contract_mem19_14_scatter_per_address, contract_mem10_14_protect_old,
contract_pb11_14_release_keeps_class, contract_pb17_14_store_after_commit_succeeds,
contract_pb18_intra_frame_retake_not_prevented_by_origin_gate (synthetic),
contract_pb18_per_chunk_hold_prevents_intra_frame_retake (synthetic),
contract_pb18_c2_in_place_rewrite_of_held_chunk_counted,
contract_pb18_c2_write_once_proof_required_for_admission,
contract_pb18_atomic_protect_then_check_then_record, contract_pb18_hold_excludes_title_satisfied_wait,
contract_pb18_hold_does_not_release_early, contract_pb09_registry_retire_wait_outside_leaf.

C-EXERCISE (exercise the built mechanism under CONTROLLED conditions, gather evidence, DECLARE
NOTHING SAFE; separate diagnostic arms, NEVER the measured arm): run C-build in SEPARATE arms:
  - The GPU READBACK CANARY arm (the live read of the substituted unit witnessed, expected bytes;
    each with its injected positive control). PRODUCED here, not a C-build gate (C6).
  - The PIECES 3/4 BUS-COST PROBE arm (an intervene A/B, Coz cannot speed a card-bound wait; the live
    bus-read cost of 3/4). PRODUCED here. If it refuses 3/4 (many-times), whole-buffer granularity
    means the registered buffer is NOT substituted, the ring does NOT gain the direct read.
  - The ROAD LADDER WITH LIVE arm (the write-once proof ESTABLISHED: write_before_fence zero with
    every positive fired, coverage established, the structural argument; the intra-frame retake count
    on the road with the live serve ON in a diagnostic arm).
  - The HOLD MUST-FAIL arm (the intra-frame test on the built mechanism: hold OFF permits even with
    gate ON, hold ON prevents; the deadlock exclusion; the no-early-release bound).
  - The PICTURE VERDICT arm (M2): the hold-ON live serve picture-correct (RT flicker, skinning faces)
    at the shop AND the road; the hold-OFF live serve flashes (disqualified as a reference); the
    picture-correct reference arm identified.
  - The HIDDEN-COST arm (C7): the deferred copy-back work counted on the UNIFIED_BACK=0 / explicit
    arm, both arms picture-correct (M2).
C-exercise OUTPUTS are the evidence; C-exercise does NOT admit the mechanism. It is gated on C-build
IN (the switch built, off by default) + independent review + MAX read. Each arm: GAME-LOCK, recorder
on, save backed up, mark KEEP, stop when answered, the missing-line gate.

C-LIVE-ADMISSION (admit into NORMAL operation; the THIRD decision, gated on the C-exercise outputs):
the live serve is ADMITTED (still opt-in, default off, sign-off) ONLY IF ALL OF:
  1. The GPU readback canary arm CLEAN (each injected control fired).
  2. The pieces 3/4 bus probe ADMITS live serve (else no substitution, no prize).
  3. The WRITE-ONCE PROOF ESTABLISHED on the road (coverage + zero + positives + structural argument).
  4. The per-chunk hold must-fail DEMONSTRATED (hold OFF permits even with gate ON, hold ON prevents).
  5. The epoch witness clean (epoch_violations=0, write_before_fence=0, canary clean, positives fired).
  6. The NET prize measured: the matched-draws CI excludes 0 at the shop AND no card-bound regression
     at the heavy spot, the NET = CPU share - bus cost - hold pacing cost (NOT the gross ms bar).
  7. A PICTURE PASS ON BOTH ARMS (M2/C13): the hold-ON live serve AND the picture-correct reference
     both RT-flicker-pass + skinning-faces-pass at BOTH spots; the ms delta admissible ONLY after
     this; an arm that flashes is DISQUALIFIED, its ms win NOT credited; the report names which arm
     failed if one did.
  8. The pacing/hold cost acceptable ON ITS OWN (user sign-off, SILENT).
  9. Give-ups=0 on the road for gate as a coarse bound (or the residual named); the hold has no
     early-release escape (hold_over_bound=0 or the unit REGRESSED).
If any fails: the live arm is REFUSED (I_Lim cost/risk verdict, NOT impossibility); the count +
substrate + registry + no-op + fallback + hold machinery still hand back; the registered buffer stays
old-shape, the ring does NOT gain the direct read. HT-GATE-INDEP: no favourable probe or pacing arm
closes a correctness gate; the four correctness gates (registry, copy-out, PB-18 admission, no-ops)
stay OPEN regardless of any performance result.

STAGE D (DESCOPED / RESEARCH, NOT a new milestone, NOT built until C-live-admission is judged): the
per-range serve (a lookup keyed by the RUN's range, not the buffer key, so a run inside the
substituted range is served live while a crossing run still copies; the range-aware cached shadow;
I_Lim, its own correctness burden, contract_pb15_14/15/16); the whole-block end-state; pieces 0/1
graduation; the instruction-book route. This is the route that would capture the CHEAP part (the ring
alone) IF whole-buffer granularity is ever relaxed (sec 8). NOT expanded into the roadmap now (C14).

THE FIRST BEHAVIOUR STAGE: Stage B (the registry refusal). C-build is the first that changes
TITLE-VISIBLE MEMORY (the reservation substituted, the live serve infrastructure), but it is NOT
admitted until C-live-admission. C-exercise gathers evidence without admitting. All default OFF
byte-identical. Gate 4a (the per-chunk mechanism) gates C-live-admission, NOT Stage B.

## 6. KILL SEQUENCES (carried K1-K18, classified; K3/K17 revised for the per-chunk hold)

- K1 CPU reads the ring in CARD memory -> 800+ ms frames (THEIRS). A MEASURED PCIe cost fact, NOT a
  limitation this route meets (the pool is HOST PC memory). Handled by construction. Not a route H_Lim.
- K2 Allocation outside address_range(flags) or >= 2^37 -> truncated 32-bit request / shaders read
  zeros. I_Lim. Fix: address_range(flags) ∩ below-2^37 ∩ 2 MiB alignment, refuse+free if outside
  (G-12 NO WAIVER, contract_mem_07). Handled.
- K3 Title runs ahead -> reuses a ring slot before the card reads it -> road quilt. I_Lim + U_Lim.
  REVISED (C0/C1): the fix is the PER-CHUNK HOLD (sec 4.2), NOT frame-level gate (the frozen contract
  refutes gate as a per-chunk preventer). Gate is at most a coarse inter-frame bound. The hold +
  write-once proof + witness gate the live arm. NOT H_Lim; keep attempting.
- K4 A missed writer -> book blind -> epoch unproven. I_Lim (hook coverage). Fix: the full set (sec
  3.3 item 6) + per-path positive control + the canary cross-check + the write-before-fence counter.
  contract_mc2_coverage. The third give-back/release site MUST be found for the hold to cover every
  give-back.
- K5 A map no-op loses content-bearing pages. U_Lim. Fix: census counts; copy-in or refuse
  (contract_mem14_a_map_shows_the_pages_it_maps). Not a wall.
- K6 VirtualProtect/release/decommit on the pool under a STANDING heap -> error 87. I_Lim (RE-LABELLED
  from H_Lim: back PROVES the pages go back to a placeholder after the heap is let go; error 87 holds
  only WHILE the heap stands). Fix: no-op protect; no-op plain release/decommit; the copy-out lets the
  heap go first. ALSO (sec 4.2): per-chunk WRITE PROTECTION is error-87-blocked under the standing
  pool heap, so the write-once proof route is the buildable (c)(2) half. The old "never a per-piece
  PRESERVE" claim WITHDRAWN.
- K7 Put-back landing overwrites newer title writes (RING-PUTBACK-1, MEASURED 0.02-0.06 MB/frame).
  I_Lim. Fix: placed_card removes fetch/land for the served unit; a refused-live unit stays old-shape
  with the GENERAL title-wins merge + the CAS (NOT GPU_RO_LEAVES); the in-region hybrid STRUCK.
- K8 Double heap. I_Lim. Fix: the owner registry refuses a second home; try_open_low_l0_dma consults
  it; private_whole alone insufficient. contract_pb03. The host two-heap willingness U_Lim.
- K9 An aliased pool page (INCLUDING CopyPageMappingsX). I_Lim/U_Lim. Fix: census counts; refuse/
  give-back if any (contract_mc10_alias). PB-2/MEM-A16.
- K10 The substitution answers the reservation but the registration/commit expects a placeholder.
  U_Lim. Fix: census confirms the raw kind; the make-before-no-op ordering; refuse on shape mismatch.
  contract_pb17_14_store_after_commit_succeeds. The registrations key on the ASKED kind (C8).
- K11 One-time open cost / resident memory over budget. I_Lim. Fix: budget refusal, counted; ~50 ms
  open; ~185 MB resident + the title's physical pages (double backing until copy-out); +185 MB
  affordable but counted.
- K12 The watch silent at whole-pool scale (residual copy arm). U_Lim. The direct read needs no watch.
  Not a wall for this route.
- K13 A GPU-writable piece (3/4) served live in host read/written MANY times a frame -> bus crawl
  (THEIRS 1e1d4db in host 91-100 ms). I_Lim/U_Lim (access frequency unmeasured; the CPU census CANNOT
  see it, PB-13). Fix: the GPU-side bus probe (C-exercise) measures it; REFUSE live serve for a
  many-times piece (the registered buffer then stays old-shape, the ring does NOT gain the direct
  read); the copy route keeps declared landings + the title-wins merge. contract_mc11.
- K14 The ledger/book interface mismatches. I_Lim. Fix: the shared Piece-record region id, the
  co-owned states, the co-owned AllocRecord v1 + owner registry (ONE record), per-region fallback at
  the registered-buffer granularity.
- K15 The epoch gate INERT on the live route (reader set only by live_pages, the copy path; an
  in-place rewrite is neither take nor give-back). I_Lim. Fix: the live-route reader-recording point +
  the write-before-fence counter + the GPU readback canary + the HOLD LEDGER (sec 3.3/4.2).
  contract_pb18_22 / _21 / _23.
- K16 The Drop/STATS underflow (placeonion placed_for returns heap Some, never adds inplace STATS,
  Drop calls gone, fetch_sub WRAPS; ALREADY LIVE for placeonion). I_Lim. Fix: the pool uses
  placed_card (heap None, no gone on Drop); the registry stage may make gone saturating or count onion
  placements. The budget check poisons after one wrap. Not H_Lim.
- K17 The preventing mechanism's coverage gap. REVISED (C0/C1): gate governs origin only (NOT flip,
  NOT compute/DMA, NOT the intra-frame chunk recycling); writer_n T-2 writers only. The PER-CHUNK
  HOLD governs the specific chunk regardless of frame signal, but needs the consuming fence of the
  ACTUAL reading submission recorded (compute/DMA reads need their own fence) and full writer
  coverage. I_Lim/U_Lim (RelevantDone unidentified, the write-once proof unmeasured). Fix: the
  identification procedure (sec 4.4) + the per-chunk hold (sec 4.2) + the write-once proof. GATE 4a
  OPEN until the per-chunk mechanism is built, exercised, admitted.
  contract_pb18_intra_frame_retake_not_prevented_by_origin_gate.
- K18 The early return at the alloc site skips the eight registrations -> the GPU-RO gate goes blind.
  I_Lim. Fix: substitute-and-continue; the eight run on the RESERVATION (C8); the per-piece commits
  take 166-172 (memclass at 171). HT-NOOP-SEMANTICS.
Every limit I_Lim or U_Lim except PB-13 (the ONLY H_Lim, handled by exclusion + declaration). None
declared impossible; parked branches parked for cost/risk/unknown. The former H_Lim labels on error
87 / PB-6 one-allocation / the 2^37 directory reach RE-LABELLED I_Lim with measured evidence and
in-tree workaround. The ~40 MB/s CPU read of card memory is a MEASURED PCIe cost fact the route
AVOIDS by construction (PC memory), not a route H_Lim.

## 7. IN-GAME JUDGEMENT PLAN for MAX (one exe, one A/B, matched draws, shop AND road, M2 picture-correct reference)

Agents never launch or wait on a run. MAX builds the joined exe after the independent review and reads
the diff. ONE exe, ONE A/B per graduated unit, live ABAB in one launch (first phase = all new switches
off). THE EXE: baseline build-l5-pb14 8c2ad1e + Stage A count + Stage B registry + C-build hostpool
substitution + the per-chunk hold + the extended writer hooks + pace-count + the epoch witness + the
OPT-IN pacing experiment + the consumed mechanisms (CAS, placed-copy declaration, REPLAN_ASK,
GPU_RO_LEAVES where a refused piece still lands), ALL default off. Fresh byte copy per launch.
GAME-LOCK on, recorder on, save backed up, mark KEEP. Smooth Motion off before any picture verdict.
The lock gated before a measured run. Stop when answered.

SPOTS (BOTH required): SHOP front (-2029.14,-5326.99,5.98,0), noon, 256 lists, save data-9376 (the
canonical fps bar, MATCHED DRAWS, ab.py fit, gameplay camera held, within 5%). ROAD (-2292,-5547,3,0),
clock 12, on foot, 256 lists, save data-9376 from a FRESH COPY of the stable road-era backup (the road
artifact scene; shop speed cannot show it). A HEAVY/card-bound spot at matched draws + the CARD METER
(the bus-read cost needs an intervene A/B, Coz cannot speed a card-bound wait).

ARMS: the four-arm pacing split (sec 4.5); the per-chunk hold ON/OFF (sub ON); the substitution A/B
(OFF vs ON), matched draws, ABAB interleaved. MOVE my-settings.txt ASIDE FOR BOTH ARMS, set the SAME
substrate switches explicitly in both, check env.txt of every arm. Stack the diagnostic switches
IDENTICALLY in both. The GPU readback canary is a SEPARATE arm (C-exercise), NEVER the measured arm.
The HIDDEN-COST arm (UNIFIED_BACK=0 / explicit copy-back, C7) is separate. mc_ab_arms_differ_only_by_
the_route_switch.

THE PICTURE-CORRECT REFERENCE GATE (M2/C13, BINDS EVERY TOTAL A/B): BEFORE any ms delta is admissible,
BOTH arms must be PICTURE-CORRECT (RT flicker pass, skinning faces pass) at BOTH spots. An arm that
FLASHES is DISQUALIFIED as a reference, its ms win NOT credited. The report carries the PICTURE
VERDICT alongside the ms and NAMES which arm failed. The hold-OFF live-serve arm (the measured-FAIL
config) flashes -> disqualified; the valid reference is the old copy route or the hold-ON serve IF
picture-correct. Neither the probe nor the exp4 frame line is a valid total-frame reference.

LOG LINES / COUNTERS (each with its instrument-live positive): placement book (unit substituted, asks
served > 0, whole=true, ONE heap, refusals counted); owner registry (one owner per generation,
second-home refusals > 0 on the injected control, remap invalidations, G3 would-mismatch vs refusal
rate, the lookup-completes-during-let-go positive); pool census (guard faults in unit = 0, OFF arm > 0;
asking ms for unit = 0, OFF arm > 0; no-op calls-seen > 0; alias/unmap/remap/CopyPageMappingsX/
DirectStorage counted; content-bearing maps = 0, maps-seen > 0; the eight registrations ran on the
reservation, the per-piece memclass at 171); ring book coverage (missed = 0 with every per-path
positive fired; epoch_violations = 0 + write_before_fence = 0, injected early-done positive fired; the
live-route reader recorded, reader > 0; the canary clean, injected stale-read control fired; canary
FAIL while book 0 = coverage gap, route closed); THE HOLD (hold events > 0, hold wait ms,
hold_over_bound = 0 or unit REGRESSED, pool-dry/take-fail counted, the intra-frame retake count, the
hold must-fail: hold OFF permits even with gate ON, hold ON prevents); event ladder/pacing
(CONFIRMED hazardous reuse = 0, source-read-after-done = 0, run-ahead depth, the ROAD ladder present,
RelevantDone identified or arm refused, origin wait held ms / give-ups / variance, the forced-timeout
give-up case); L0_RING (put-back 0.00 MB every frame, UB=0 OFF arm > 0, ring fetched ~0); late-write
(consumed counters on the REFUSED pieces); ledger (per-region state, graduated by=Substitution vs
by=Book, REGRESSED events, per-unit bus cost, submit-thread ms breakdown); frame line (ms_per_frame,
draws_per_frame, us_per_draw, preparing_ms, prep_copies_ms, copy_back_ms [NOT credited as the true
cost, C7], gpu_wait_ms, VARIANCE p90/p99, CPU/GPU IDLE, the CARD METER at BOTH spots); THE HIDDEN-COST
counter (the deferred copy-back work ms on the explicit arm, C7).

HARD PICTURE GOALS (pass/fail at BOTH spots, EVERY arm, PAIRED with mechanism checks; A CLEAN PICTURE
IS NOT A PASS, and a FLASHING arm is DISQUALIFIED as a reference, M2):
- SKINNING FACES: pass = faces/skinning intact (no stale-byte skinning); fail = any baked-skin stale
  frame. Observed at the SHOP (NPCs) and a close face pass, AND at the ROAD (on foot). Where the scene
  shows no faces, state "not visible" explicitly, never a silent pass. PAIRED MECHANISM CHECK: the
  late-write counters on the skinning region at the artifact frame + the epoch witness; a clean face
  picture with a non-zero would_overwrite or a coverage gap is NOT a pass.
- RT FLICKER: pass = no ray-traced lighting/reflection flicker (rt arm); fail = any flicker frame.
  Observed at BOTH spots where RT active; else "not visible". PAIRED MECHANISM CHECK: the epoch
  witness + the ladder + the late-write counters on the RT region; the rt pass forces the safe pair
  (unified_back), so a flicker-free rt arm with an open epoch gate is NOT a pass. THE FLASHES are the
  hidden copy-back cost's symptom (C7); the RT flicker goal is first-class economic evidence (M2).
- A perf win regressing either goal at EITHER spot is NOT a win. A clean picture without the mechanism
  checks is NOT a pass. An arm that flashes is DISQUALIFIED as a performance reference (M2), its ms
  win not credited. The picture is the user's judgement; the mechanism checks are the design's; BOTH
  must hold, AND both arms picture-correct before the ms delta is admissible.
- ROAD ARTIFACT NON-ATTRIBUTION: the road artifact is OPEN and UNATTRIBUTED. This design does NOT claim
  the substitution causes or fixes it. The distinguishing observation (write-too-late vs
  read-too-early): if the late-upload counter is NON-ZERO on the affected region at the artifact frame,
  it is a landing/upload putting OLD bytes over a NEWER write; if ZERO there and the ladder/epoch
  counters NON-ZERO, it is premature done (read-too-early). Run BOTH counter sets and read the artifact
  frame's region before any attribution.

DECISION: a resolved win = the matched-draws CI excludes 0 at the shop AND no card-bound regression at
the heavy spot AND the road picture clean (both hard goals) AND the mechanism checks hold AND the
pacing/hold cost acceptable ON ITS OWN (sign-off) AND BOTH ARMS PICTURE-CORRECT (M2, the ms delta
admissible only after this) AND the NET (not the gross ms bar) positive. The ms bar (gross share >
1.5 ms) is a pre-filter conditioned on a picture pass. If the per-chunk mechanism stays unadmitted, or
the epoch is dishonest, or the bus probe refuses 3/4, or an arm flashes, the live arm is GATED/refused,
not shipped; the count + registry + substrate + hold stages still hand back. THE MISSING-LINE GATE:
the exp json carries the log filter + each count's target; the run script greps the first 60 s for each
expected line and STOP-RUNs (void) if one is missing.

## 8. WHAT REMAINS UNKNOWN (U_Lim register) + THE ECONOMIC FALSIFIERS + THE REPRODUCTION REQUIREMENT

UNKNOWN (each named with what resolves it):
- The actual reservation shape/site/size in OUR build (the kind-0x42000 branch precision). Stage A
  census resolves.
- The pool's alias/unmap/remap/content-map/CopyPageMappingsX/DirectStorage-form rates; whether a DLL
  calls VirtualProtect on the pool. Stage A counts.
- The title's run-ahead depth on the ROAD and WHICH done signal authorizes ring reuse (RelevantDone),
  SEPARATING inter-frame (origin-keyed) from intra-frame (pool-keyed). Stage A's road ladder + the
  identification procedure. Identifying RelevantDone = origin does NOT close the intra-frame hazard
  (C3). The per-chunk hold is required regardless.
- WHETHER THE TITLE RECYCLES A RING CHUNK INTRA-FRAME ON THE ROAD (U_Lim, the contract labels it
  CODE/GUESS, not measured). The road ladder intra-frame retake count (Stage A) + the hold must-fail
  (C-exercise). P0 stands on the frozen contract regardless: gate is too coarse per-chunk.
- THE WRITE-ONCE PROOF (PB-18(c)(2)): whether every write to a chunk lies between take and the reading
  submit, no in-place rewrite of a held chunk. U_Lim until the coverage + write-before-fence counter
  zero on the road with positives + the structural argument (C-exercise). If disproven, the live serve
  is refused (write protection error-87-blocked, I_Lim).
- The pieces 3/4 GPU bus cost (many-times access; the CPU census cannot see it, PB-13). The GPU-side
  bus probe (C-exercise), NOT the census.
- The pool's exact asking/guard/compare ms share; the live bus-read cost at shop AND a card-bound spot;
  the ~1.7x cached cost on OUR card. Stage A + the resolved A/B + the card meter.
- THE HIDDEN COPY-BACK COST (C7): the deferred work on exp4-class builds (lazy_holdback/lazy_compare/
  map_decouple). UNMEASURED as a real ledger entry. Resolved by the HIDDEN-COST arm (the deferred-work
  counter on the UNIFIED_BACK=0 / explicit arm, both arms picture-correct, M2). The exp4 "copying back
  3.7-3.9 ms" is NOT credited.
- Whether the host allows a SECOND OpenExistingHeapFromAddress1 heap on a range that already has one.
  A local host/card test. The registry needed either way (I_Lim); the host willingness U_Lim.
- Whether OpenExistingHeapFromAddress on the substituted block behaves identically on OUR driver/
  adapter. A probe.
- The in-game rate of the late-write hazards on the REFUSED pieces. The consumed counters count them;
  the rates UNMEASURED.
- The per-range serve's correctness (if built, Stage D): the range-aware cached shadow, the
  crossing-run copy, the partial-overlap refusal. Descoped research.
- The road artifact attribution (write-too-late vs read-too-early). Needs both counter sets at the road
  spot. UNATTRIBUTED until then.
- THE ALIGNMENT HYPOTHESIS (C13): whether the per-chunk hold ALSO resolves the flashing (correctness
  and performance aligned). NEEDS DEMONSTRATION (sec 4.7), NOT asserted. The C-exercise picture verdict
  + the admissible ms delta resolve it.

THE ECONOMIC CASE, HONESTLY BOUNDED (C7, P1-4, M2). The prize is bounded by the pool's MEASURED CPU
share MINUS the live bus-read GPU cost MINUS the hold pacing cost, SUBJECT TO the picture goals. The
CPU credit is plausibly large (the live run shows the frame CPU-copy-bound, GPU nearly idle) but
UNMEASURED for the pool specifically, and the preparing/copies figures are INDICATIVE not a ledger
(the copy-back line is hidden-cost, NOT credited). The mandated 174 MiB unit's live bus cost (~53 ms
at m=1, MEASURED probe) EXCEEDS any plausible CPU share -> the net is almost certainly a large LOSS at
m=1. The cheap part (the ring, 27 MiB) is FORBIDDEN from serving alone (PB-6). The likely outcome is
the bus probe refusing 3/4 -> no substitution -> no prize. I_Lim/U_Lim, NOT H_Lim, KEEP ATTEMPTING.

WHAT WOULD HAVE TO CHANGE FOR ANY ELIGIBLE UNIT TO WIN (named, I_Lim/U_Lim):
1. ELIGIBILITY: relax whole-buffer granularity so the RING ALONE (27 MiB, ~0.6-0.7 ms live GPU at m~1)
   serves direct while 3/4 stay copied. The per-range serve (Stage D, descoped), which PB-6 (one
   allocation, a HOST software+card MEASURED rule, SILENT in kit, I_Lim) currently forbids for the
   registered buffer. Its own correctness burden (contract_pb15_14/15/16). I_Lim, NOT H_Lim.
2. UNIT SIZE: a smaller eligible unit whose live bus cost is below its CPU share. Even the ring alone
   is GPU-cost-negative at m=1 (copy wins, ~0.73 vs ~0.49 ms), but the CPU removal credit (the ring's
   asking+guard+compare share) could exceed the ~0.24 ms GPU delta IF the ring's CPU share is large
   enough. The count stage measures it. U_Lim.
3. A DIFFERENT HOME: a home where the live read is cheaper (the ring L3-resident, or a native heap
   steered below 4 GiB). The probe shows imported ~= native (heap TYPE not the lever, F1 FIRES); the
   10x per-byte for 174 MiB is GUESS (L3 residency). A home keeping the ring L3-resident could lower
   R_host. U_Lim (the probe does not control cache residency). NOT H_Lim.
4. THE CPU CREDIT MEASURED LARGE: if the count stage shows the pool's CPU share exceeds the live bus
   cost at the REAL workload multiplicity (the census, not the synthetic sweep), the net could be
   positive. U_Lim. But the mandated 174 MiB unit's ~53 ms exceeds any plausible share, so this route
   requires a SMALLER unit (1 or 2) first.

WHAT WOULD FALSIFY THE CASE (pre-registered):
- The measured pool CPU share <= the live bus-read GPU cost at the real workload multiplicity (the
  probe's 174 MiB m=1 ~53 ms already exceeds any plausible CPU share).
- OR the bus probe refuses 3/4 (no prize by whole-buffer granularity).
- OR the card-meter A/B shows a card-bound regression at the heavy spot.
- OR the PICTURE GOALS regress (flashes/flicker, skinning faces) at either spot: a ms win that pays in
  flashes is NOT a win (M2); an arm that flashes is DISQUALIFIED as a reference.
- OR the hidden copy-back cost, measured on the explicit arm (both arms picture-correct), shows the CPU
  credit was overstated (the deferred work is real cost, not removed).
- OR the write-once proof is disproven (an in-place rewrite observed) -> the live serve refused.

THE REPRODUCTION REQUIREMENT (binding): the contributor's 35 -> 25 ms is THEIRS at the BEACH on the
reference line, a STACK delta (rdma1/2 host pool vs rbase1 guarded) including pieces 3/4 served live
UNBOOKED and UNPROVEN. It MUST be REPRODUCED on a COMBINED baseline (our tree + the ported host pool +
the four protections + the admitted per-chunk mechanism), NOT assumed to transfer. The cleaner pair on
their side is rhost5/9 vs rbase2 (host-pool only). OUR prize is bounded by Stage A's measured pool share
minus the live bus cost minus the hold pacing cost, subject to the picture goals; the ms bar (gross >
1.5 ms) is a pre-filter conditioned on a picture pass on both arms (M2). Do NOT promise 10 ms at shop.
The combined-baseline reproduction is a C-live-admission judgement output, not a precondition asserted
from their numbers. AND the reproduction's ms delta is admissible ONLY if both arms are picture-correct
(M2); their 35->25 included unbooked 3/4 (a flashing-risk config), so it is NOT a valid picture-correct
reference until reproduced with the protections and a picture pass.

WHAT THIS DESIGN DOES NOT DO:
- It does not move the ring or patch title globals; it does not put the pool in card memory.
- It does not build a per-flight snapshot (a copy defeats the win); the epoch is discharged by the
  PER-CHUNK HOLD + write-once proof + honest done signals + the witness, gated on the ladder/coverage/
  road check.
- It does not admit FRAME-LEVEL GATE as the PB-18 preventer (STRUCK, C0; the frozen contract refutes
  it); gate is at most a coarse inter-frame bound.
- It does not make aliased pages coherent in a private pool (PB-2 refusal).
- It does not build the live serve blind: C-build is gated on the census + registry + the mechanism
  design/refute + the road ladder + the ms bar + the pacing sign-off; C-exercise gathers the canary/
  bus/road/hold/picture evidence; C-live-admission admits only after all of it + the net prize + a
  picture pass on both arms (M2).
- It does not graduate the RING ALONE through the existing placed serve (the smallest live unit is the
  registered buffer); the per-range serve is DESCOPED to Stage D research.
- It does not keep a card-copy hybrid inside a substituted region (STRUCK).
- It does not use a bare release+re-reserve fallback (WITHDRAWN); the copy-out preserves bytes
  INCLUDING a write DURING the window (C4).
- It does not answer a 32-bit request above 4 GiB (G-12 NO WAIVER).
- It does not duplicate the CAS or the placed-copy declaration (CONSUMED).
- It does not let a favourable heap probe or pacing arm close a correctness gate (HT-GATE-INDEP).
- It does not flip a pacing/hold default or pretend the per-chunk mechanism is admitted (OPT-IN,
  sign-off, OPEN until C-live-admission).
- It does not credit the exp4 hidden copy-back ms as a CPU removal credit (C7); it does not use the
  probe or the exp4 frame line as a total-frame reference (M2).
- It does not assert the correctness/performance ALIGNMENT as established (C13); it designs the
  demonstration.
- It does not expand the roadmap beyond the five milestones (C14); Stage D stays descoped.
- It does not copy, merge or credit the reference code (IDEAS-ONLY, re-implemented behind our switch).
- It does not declare anything impossible; PB-13 is the only H_Lim, every other limit I_Lim/U_Lim.
- It does not build, run, push or create an exe. Design only; an independent re-refute, then MAX reads,
  then the stages.

## 9. PER-FINDING CLOSURE TABLE (every P0/P1/P2 -> where answered -> the named failing test)

| Finding | Where answered | The named failing test (must-fail) |
|---|---|---|
| P0-1 gate not a PB-18 per-chunk preventer; admission must-fail tests the wrong hazard | C0/C1/C2/C3; sec 4.1 (contract ruling, gate STRUCK), sec 4.2 (per-chunk mechanism REQUIRED, concrete), sec 4.3 (intra-frame must-fail + both-witnesses), sec 4.4 (RelevantDone prior dependency) | contract_pb18_intra_frame_retake_not_prevented_by_origin_gate (gate ON + hold OFF MUST still report the violation; hold ON prevents); contract_pb18_per_chunk_hold_prevents_intra_frame_retake (four cells); contract_pb18_c2_in_place_rewrite_of_held_chunk_counted; contract_pb18_c2_write_once_proof_required_for_admission; contract_pb18_atomic_protect_then_check_then_record; contract_pb18_hold_excludes_title_satisfied_wait; contract_pb18_hold_does_not_release_early |
| P1-1 copy-out keep=false lost-write window; no concurrent-write must-fail | C4; sec 3.2 (unconditional RO window, pool keep=true specified, deferred-write landing) | contract_pb12_13_during_window_write_survives (write BETWEEN copy_page 294 and VirtualFree 304, BOTH keep values; FAILS on keep=false with `keep &&`, PASSES with unconditional RO); contract_pb12_13_a_title_write_survives_a_region_fallback |
| P1-2 registry retire not uniformly under PHYSICAL; let-go wait must be outside the leaf | C5; sec 3.1 (leaf-lock atomicity, outer lock PHYSICAL on remap / GUARDS on free, let-go wait OUTSIDE the leaf, order edge named, PB-9 acyclic) | contract_pb09_registry_retire_wait_outside_leaf (a landing/lookup during a retire's flight wait completes promptly; FAILS if the wait is inside the leaf = convoy/deadlock); contract_pb04_remap_invalidates_ownership |
| P1-3 Stage C canary/bus-probe build-gate circularity | C6/C14; sec 5 (C-build / C-exercise / C-live-admission three-way split; every gate producible by the preceding stage) | The C-build controls (synthetic/off must-fails, sec 5) are producible before the build; the canary/bus probe are C-exercise OUTPUTS (contract_pb18_23_gpu_readback_canary_sees_a_stale_read run in the canary arm; the bus probe intervene A/B), not C-build gates. No circular gate remains. |
| P1-4 economic case rests on an unmeasured CPU credit; ms bar on gross not net; + the user's hidden-cost correction (C7) and picture-correct reference (M2/C13) | C7/C13; sec 0 (prize honestly bounded), sec 4.5 (ms bar GROSS pre-filter, NET decision, hidden-cost NOT credited, picture-correct reference), sec 8 (falsifiers, what would have to change, where the hidden cost is measured) | The economic falsifiers (sec 8) are pre-registered measured conditions, not a unit test; the BINDING control is the PICTURE-CORRECT REFERENCE GATE (M2): a total A/B whose arm flashes is DISQUALIFIED, its ms delta inadmissible (mc_ab_arms_differ_only_by_the_route_switch + the picture verdict alongside ms). contract_asking_ms_for_unit_zero (the served unit asks nothing, with its instrument-live positive). |
| P2-1 the eight run on the RESERVATION only; pieces take 166-172 | C8; sec 2 row 5, sec 3.4f (the eight enumerated per call shape; the registrations key on the ASKED kind; the census confirms the per-piece class records feed the consumers) | HT-NOOP-SEMANTICS ("the asked class MUST be recorded", satisfied at 171/269); contract_pb17_split_keeps_gpu_ro_record; an early return that skips the eight MUST fail (the GPU-RO gate goes blind) |
| P2-2 gate inert without relay, unnamed | C9; sec 4.1 (relay dependency named: landed_items/line_mark/wait_landed without relay; the four arms hold RELAY=2/keeps OFF/GPU_TIMING unset; instrument-live positive). The HOLD keys on the fence, NOT relay-dependent | The instrument-live positive (ON arm origin wait held > 0, calls-seen); a zero-hold ON arm detected as inert. The hold's fence-wait positive (hold events > 0) is relay-independent. |
| P2-3 MOST=250 ms give-up escape unnamed | C10; sec 4.1 (gate's guarantee conditional on no give-up; live admission requires give-ups=0 or residual named; the hold has NO early-release escape) | The forced-timeout case (card held > MOST shows origin handed out early, gave_up counted); contract_pb18_hold_does_not_release_early (the hold's bound expiry keeps holding, fails loud) |
| P2-4 reservation-vs-placeholder wording loose | C11; sec 2 row 5/6, sec 3.4f (the reservation has no MEM_COMMIT so track_virtual/onion gated off; it does NOT hit the 166 PAGES_64K branch; wording corrected) | The census confirms the commit shape; HT-NOOP-SEMANTICS (the asked class recorded); contract_mc4_one_allocation (the substituted region is one MEM_COMMIT allocation) |
| M2 picture-correct reference (user ruling) | C13; sec 4.5, sec 7, sec 8 (every total A/B both arms picture-correct before ms admissible; a flashing arm disqualified; the ms bar conditioned on a picture pass; the report names the failed arm) | The PICTURE-CORRECT REFERENCE GATE: an arm that flashes is DISQUALIFIED, its ms win not credited; the hard picture goals (skinning faces, RT flicker) pass/fail at both spots paired with mechanism checks |
| M4 three-way C split (user ruling) | C14; sec 5 (C-build / C-exercise / C-live-admission distinct; five milestones, not expanded) | C-build controls (synthetic/off); C-exercise outputs (canary/bus/road/hold/picture); C-live-admission gates (all outputs + net prize + picture pass + sign-off) |

HT-GATE-INDEP CARRIED: no favourable probe or pacing arm closes a correctness gate; the four
correctness gates (registry, copy-out, PB-18 admission, no-ops) stay OPEN regardless. G-12 NO WAIVER
carried. PB-13 the ONLY H_Lim carried. The contributor 35->25 THEIRS at the beach, never ours,
carried. Every KEPT is a design TARGET with a named must-fail, NOT a verified implementation; nothing
here is L5 (LEAN-VERIFICATION-LEVELS-1: L1-L4 at most, L5/L6 open).

## 10. HANDBACK

Note: W\PORT1-RECONCILED-DESIGN-2.md (this file), a NEW revision of PORT1-RECONCILED-DESIGN-1.md (rev1
NOT overwritten). CONDUCTOR step 4: every P0 and P1 of PORT1-REFUTE-1 answered IN THE TEXT with a
NAMED FAILING TEST; the P2s carried; the user's three mid-turn rulings (C7 hidden copy-back cost, M2
picture-correct reference, M4 three-way C split) incorporated. An explicit CORRECTIONS section (C0-C14)
says what changed and why; no silent replacement.

THE P0 ANSWER: gate-admission STRUCK (the frozen contract zero-copy.md:175 names origin gating too
coarse; PB-18 is per-chunk). The per-chunk give-back hold + write prevention PROMOTED to REQUIRED and
DESIGNED CONCRETELY (sec 4.2: the hold ledger keyed on the consuming fence, the give-back hold in the
title's own entry hook, the write-once proof route since write protection is error-87-blocked under the
standing pool heap, the atomic protect-then-check-then-record order, the deadlock exclusion for
title-satisfied waits, the bound with no early-release escape, what the title observes, the rule each
part keeps). The INTRA-FRAME MUST-FAIL added (sec 4.3,
contract_pb18_intra_frame_retake_not_prevented_by_origin_gate: chunk C given back and taken again
within frame N before the queued draw L executes; FAILS with the hold absent even with gate ON, PASSES
with the hold present; the both-witnesses rule stated, why the old inter-frame test was vacuous).
RelevantDone a PRIOR DEPENDENCY, still unidentified; identifying it as origin for inter-frame reuse
does NOT close the intra-frame hazard (sec 4.4).

THE P1 ANSWERS: copy-out RO window unconditional + during-window must-fail (sec 3.2); registry retire
a short leaf take, the let-go wait outside the leaf, the order edge named, the deadlock must-fail (sec
3.1); Stage C split three ways C-build/C-exercise/C-live-admission, no circular gate (sec 5); the
economic case honestly bounded, the ms bar a gross pre-filter, the net the decision, the hidden
copy-back cost NOT credited, the picture-correct reference binding every total A/B (sec 0/4.5/8).

THE P2 ANSWERS: the eight on the reservation only (sec 2/3.4f); gate inert without relay named, the
hold fence-keyed and relay-independent (sec 4.1); the MOST give-up escape named, the hold has no
early-release escape (sec 4.1); reservation-vs-placeholder wording tightened (sec 2/3.4f).

BASELINE build-l5-pb14 8c2ad1e verified clean; every decisive cite RE-READ by this reviser (the
verification list in the Baseline section). Contract map first (sec 1). The per-chunk mechanism is
UNBUILT (I_Lim); the write-once proof and the intra-frame road recycling are U_Lim; PB-13 the only
H_Lim; nothing impossible; KEEP ATTEMPTING. The five milestones (A, B, C-build, C-exercise,
C-live-admission), Stage D descoped, not expanded.

Next per CONDUCTOR: an independent RE-REFUTE of this changed design (step 3 repeat), then MAX reads,
then Stage A count-only behind VICTORY_HOST_POOL_COUNT. One WORKBOARD line prefixed PORT1-REV2
(appended ASCII via shell, the legacy-encoding rule). No code, no cargo, no game, no network writes,
no subagents, no worktree edits.