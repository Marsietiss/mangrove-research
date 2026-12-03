# PORT1-REFUTE-2: independent RE-REFUTE of the reconciled Port 1 design, revision 2

Independent re-refuter (not the author, not the first refuter). Documents only: no code, no
cargo, no game, no network writes, no worktree edits, no subagents, no background loops,
nothing pruned. Every decisive cite re-read in the baseline worktree, not taken from a graph
snapshot, from rev1, or from the design under test.

BASELINE: build-l5-pb14 at 8c2ad1e1de86b36af82b5caf7e20c96de27917a7, git status clean.
DESIGN UNDER TEST: PORT1-RECONCILED-DESIGN-2.md (1595 lines, CORRECTIONS C0-C14).
PRIOR ROUND: PORT1-REFUTE-1.md (BUILD THE COUNT ONLY) and PORT1-RECONCILED-DESIGN-1.md (rev1).

SOURCES USED (holy-grail rule, per source):
- graphify-code: NOT used for line numbers. The brief requires verifying every cite in
  build-l5-pb14; the src-current snapshot is a different lineage. Direct Read/Grep of that
  worktree is the grounded route (the same choice rev1, refute-1 and PORT-MAP-VERIFY recorded).
- graphify-kit / kit (GDKX 10.0.26100.9661): consulted THROUGH docs/contracts/zero-copy.md
  (PB-18 read in full, lines 79-189; PB-4/6/7/9/12/13, G-12) and GX.md (GX-A16/A17/A21),
  MEM/WT/CP/LD rule ids. No kit text reproduced; rule ids are our own paraphrase. No kit binary run.
- graphify-notes: the topic lineage is the named input documents (PORT1-*, PORT-MAP-VERIFY-1,
  HEAP-PROBE-REVIEW-1, LEAN-VERIFICATION-LEVELS-1); the load-bearing ones read directly.
  WORKBOARD.md tail + MAX-MORNING.md read for newest-wins; grep of MAX-*.md for the topic
  (PORT1 / per-chunk / PB18_HOLD / write-once) found no newer ruling than the board's PORT1-REV2 line.
- Exa: NOT used. Every fact here is local (our code, the kit-cited contract, the measured
  in-tree probe and its review). No web fact was needed; no network writes made.

LABELS: KIT (console guarantee via a contract rule id), MEASURED (our run/probe, cited), CODE
(read in build-l5-pb14 at 8c2ad1e), THEIRS (reference package / contributor, unverified here),
GUESS. LIMITS: H_Lim / I_Lim / U_Lim per the HARD rule; PB-13 is the ONLY H_Lim. Nothing declared
impossible; a park is a cost/risk verdict (I_Lim). No em dashes, no kit text, no personal handles,
no local user paths (repo-relative code paths, W-relative doc names, worktree ids).

## VERDICT: BUILD THE COUNT ONLY

Stage A (count, VICTORY_HOST_POOL_COUNT) is buildable after the text fixes below; it changes no
byte and no behaviour. Stage B (the owner-registry refusal) is a correctness fix INDEPENDENT of
the per-chunk mechanism and of gate 4a, buildable after its own review (its lock P1 is answered
by C5). STAGE C-BUILD IS BLOCKED and the LIVE ARM REFUSED: the per-chunk mechanism that revision 2
promotes to REQUIRED is itself mis-designed in three decisive ways (P0-1, P0-2, P0-3 below). The
design correctly says the mechanism is UNBUILT and that its own design + refute is a prior
dependency of C-exercise (C1, sec 4.2). This re-refute IS that refute of the mechanism as designed
in sec 4.2, and it does not pass: the reader point is on a path that does not run for the proposed
serve, the consuming fence is not yet assigned at that point, and the write-once half relabels an
inductive observation as a prospective guarantee. The keep-holding failure mode is a title-thread
freeze the hold can CREATE (P1-1). None of this is an impossibility; it is I_Lim (the mechanism is
buildable a different way) plus U_Lim (the write-once property and the intra-frame road recycling
are unmeasured). The substrate, registry, no-op and copy-out machinery still hand back.

This verdict is NOT a repeat of refute-1's. Refute-1 struck GATE as the preventer; revision 2
correctly struck gate (C0) and promoted the per-chunk hold. The new P0s are in the PROMOTED
mechanism, verified against the code, not in the gate ruling (which I could not break).

## RULING ON ATTACK (1): DOES WRITE-ONCE SATISFY (c)(2), OR RELABEL IT?

RELABEL, as designed. The route is admissible IN PRINCIPLE but the design's version does not meet
the contract's bar, and its must-fail cannot distinguish absence from prevention.

THE VERBATIM CONTRACT (docs/contracts/zero-copy.md:100-106, PB-18(c)): a ring chunk may be read
live only if, BEFORE the submit call, a MECHANISM guarantees for every byte the run reads, from
the record to the reading submission's fence: (1) the chunk is not given back and taken again,
AND (2) the title does not write those bytes while it still holds the chunk (ownership is not
immutability ... this needs its own proof, e.g. write protection or a proven write-once use of the
chunk). So (c)(2) DOES name "proven write-once use" as an alternative to write protection. A proof
route is therefore not per se a relabeling, and I do not rule that the contract demands prevention
exclusively. The brief's conditional ("if the contract demands prevention") is not triggered by the
bare text.

WHAT THE CONTRACT STILL DEMANDS (the same clause, lines 107-117): admission is PROSPECTIVE; "an
observation that a chunk was not reused after the submission finished is evidence for design,
never a licence to submit; detecting corruption is not preventing it." The book is "an OBSERVER,
not an authority, until its COVERAGE is established," and coverage = every path enumerated and
hooked, each with a positive control, cross-checked against an independent detector; "canary FAIL
while the book reports 0 = coverage gap, route closed." The guarantee must hold BEFORE the submit
call, for every byte, from record to fence. A proof that GUARANTEES the write-once property is
admissible; an observation that makes it plausible is not.

WHY THE DESIGN'S VERSION IS THE LATTER (CODE + the design's own admissions):
1. Coverage is conceded NOT exhaustive. Sec 3.3 item 6 is headed "COVERAGE (MEASURED, not proven)"
   and sets the bar at the reference package's measured misses (4.8-6.6% best rclass2, ~8% lag 6,
   11-19% mirror). A coverage that expects misses is not the contract's "every path enumerated and
   hooked." The structural lifecycle argument (sec 4.2 Part 3 iii) rests on that non-exhaustive
   enumeration, so it is inductive: it argues the title's intended lifecycle is take -> fill ->
   submit -> give-back, and that no hooked path rewrites a held chunk. It cannot rule out an
   unhooked writer, which is exactly the contract's "ownership is not immutability" hazard.
2. The independent detector is SAMPLED, not full-range. Sec 3.3 item 4: the GPU readback canary
   reads "a small known part of each chunk at execution." The contract's cross-check offers "card
   canary / destination byte compare"; a full destination byte compare would catch any stale byte,
   but a sample catches a coverage gap only if the gap lands on the sampled bytes. An unhooked
   writer to an unsampled byte of a held chunk passes both the counter (it never sees the write)
   and the canary (it never reads that byte). So the cross-check cannot establish full coverage,
   and "canary FAIL while book 0 = gap" never fires for the unsampled miss.
3. The write-before-fence counter is retrospective. It counts a told write span overlapping a
   chunk whose reader is unfinished (sec 3.3 item 3). A zero on the road is evidence about past
   runs, not a barrier against the next write. The design says this itself ("a retrospective zero
   ALONE is NOT the proof"), but its definition of "PROVEN" (coverage established AND counter zero
   AND structural argument) is still the conjunction of three inductive inputs, none of which
   guarantees the next write.

THE MUST-FAIL CANNOT DISTINGUISH ABSENCE FROM PREVENTION (the vacuity the brief names):
- contract_pb18_c2_in_place_rewrite_of_held_chunk_counted (sec 4.3) asserts the counter SEES an
  injected same-hold rewrite. That is a DETECTION test. There is no prevention in half 2: the hold
  hooks give_before only (sec 4.2 Part 2), and an in-place rewrite is not a give-back, so the hold
  never blocks it (confirmed: ringhook.rs:221-237 give_before walks the r8 chain and calls
  chunk_given_back; it does not hook writes). The rewrite is counted, not stopped.
- contract_pb18_c2_write_once_proof_required_for_admission asserts admission FAILS without the
  proof. But "the proof" it requires is the inductive conjunction above. The test passes when that
  conjunction is present, yet the conjunction does not guarantee no second write. So the test
  greens admission on a proof that is an observation. It passes because the hazard never occurred
  in the measured runs, not because a second write was prevented. That is the SAME vacuity failure
  as round 1's inter-frame test (a test that passes if the claim is false), now in the write-once
  half instead of the gate half.

WOULD A SATISFYING WITNESS HELP? The hold-ON intra-frame witness (sec 4.3) does show prevention for
half 1: the give-back blocks, the re-take and V2 happen AFTER the fence, the canary reads V1. So
half 1 has a real prevention witness. Half 2 has none: its "witness" is a zero counter, which is
absence, not prevention. The both-witnesses rule (LEAN-VERIFICATION-LEVELS-1:24-42) is satisfied
for half 1 and VACUOUS for half 2.

SMALLEST ADMISSIBLE ALTERNATIVE (I_Lim, named, not impossible):
- (i) Genuine write prevention over the read bytes from record to fence: a mechanism that faults
  or blocks a second write. Per-chunk VirtualProtect is error-87-blocked under the standing pool
  heap (inplace.rs:33-36, MEASURED, I_Lim). The routes are a different home that permits protection,
  or let-go-first (which costs the live read), or a hardware watchpoint over the chunk (a WT-A1
  deviation, sign-off). Any of these PREVENTS, so its must-fail can show a second write blocked.
- (ii) Upgrade write-once to a GUARANTEE: an exhaustive writer enumeration proven complete (not
  "measured, not proven" with expected misses) AND a FULL-range independent detector (destination
  byte compare over the whole read range, not a sample) AND a must-fail that demonstrates a second
  write is PREVENTED, not merely counted. Absent exhaustiveness, this collapses back to (i).
- (iii) Refuse the live serve for the unit (fail-closed to copy), the design's own disposition if
  write-once is disproven (sec 4.2 Part 3). This is admissible today and costs the prize.
As designed, write-once is admissible ONLY as count-only U_Lim evidence-gathering (Stage A), never
as the (c)(2) admission mechanism. The design's sec 4.2 Part 4 already concedes half 2 is a per-UNIT
admission condition "established once on the road ladder"; that establishment is inductive, so it
cannot carry the prospective guarantee (c)(2) demands.

CLASS: I_Lim (write prevention is buildable a different way; the registry/hold machinery exists) +
U_Lim (the write-once property unmeasured, the enumeration non-exhaustive). NOT H_Lim. PB-13 stays
the only H_Lim. The contract is FROZEN; this ruling reads it, it does not change it.

## P0 FINDINGS

### P0-1. The hold ledger's reader point is on the L0 COPY path, which does not run for the proposed placed serve (attack 2, attack 6)

THE DESIGN CLAIM (sec 3.3 item 2, sec 4.2 Part 1): the live-route reader-recording point is "at the
placed-serve / list-record point, host/send.rs:931-942", BEFORE the submit call returns, and sets
hold(C) = the consuming fence F for each chunk the submission reads.

WHAT THE CODE ACTUALLY IS (verified):
- send.rs:931-942 is inside Own::record, in the branch `else if let Some((l0, bias, off)) =
  shadow.card_l0_dma()` (935). It records `list.CopyBufferRegion(&shadow.buffer, a, &l0, src, n)`
  (942): a COPY from the L0 heap (live title memory) into the shadow card buffer. This is the
  VICTORY_LOW_L0_DMA copy route, the recorded-copy-from-live config that PB-18(a) calls the
  measured FAIL (zero-copy.md:96-97).
- card_l0_dma (shadow.rs:8383-8387) returns `self.card.as_ref()?.l0_dma.as_ref()?` -> None when
  card is None.
- The proposed serve is placed_card (sec 0 "the card reads the ring where the CPU wrote it";
  sec 3.5 "placed_card serve has NO copy/fetch/landing (heap None, card None)"). placed_card
  (shadow.rs:6222-6233) is explicitly "Not a copy: ... nothing asks what the title wrote there",
  sets `place = Some(InPlace { heap: None, bias })`, `watched = NOT_WATCHED`, and leaves card None.
- Therefore for the placed serve, card_l0_dma() is None, copy.l0_runs is empty, direct.is_empty()
  at send.rs:932, and the cited reader point NEVER EXECUTES. The hold ledger is never populated.
  The give-back hold (sec 4.2 Part 2) finds no active hold and never blocks. The central preventer
  is inert for the very serve it is meant to protect.

THE INTERNAL CONTRADICTION: sec 3.3 item 2 says "on the direct-read route the refresh is removed,
so live_pages is never called for the substituted unit" and then cites the copy-record site as the
replacement reader point. The replacement is on the removed path. The actual placed-serve reader
point is where the DRAW references the placed buffer (the list/draw translation that points a
descriptor at shadow.buffer's GPU address), not Own::record (which records copies). The design has
not named that site, and the brief's decisive cite is wrong.

SMALLEST FIX (I_Lim): name the placed-serve draw-record site (where a submission's descriptor
references the placed buffer over a chunk range) and verify it in build-l5-pb14. Record the reader
there. Do NOT cite the L0 copy-record branch, which is inert for placed_card. If the design instead
intends the live route to KEEP an L0 copy from the pool heap, say so explicitly and withdraw sec
3.5's "no copy"; then the route is the recorded-copy-from-live config and the hold must protect the
source until the COPY's fence, and P0-2/P1-2 below still bind. Must-fail:
contract_pb18_22_the_live_route_records_its_reader must FAIL with reader=0 on the PLACED serve (not
only on the L0 copy route); as cited it would pass vacuously because the site never runs.

### P0-2. The consuming fence F is assigned at PUBLISH, after the record point; the ledger cannot set F where the design says (attack 2)

VERIFIED (host.rs): the fence value is assigned at publish, under the submission lock:
`if publish { *submitted += 1; ... Handoff { number: this_submission, fence: *submitted, lists, ... } }`
(host.rs:12199-12222). The comment (12200-12202): "Its fence value now, under the lock: what is
sent later, by any thread, signals a higher one." The lists are ALREADY BUILT (recorded) when the
Handoff is published; the copy/draw record (Own::record via card_record, host.rs:9484/9680/9872)
runs BEFORE publish. The Signal happens later still at send (host.rs:11134, 12292).

So at the cited reader point (send.rs:931-942, during record), the consuming fence value F DOES
NOT EXIST YET. The design's "set hold(C) = the reading submission's consuming fence F ... BEFORE
the submit call returns" at that site is not implementable: F is unknown at record time. The book's
reader is a submission ORDINAL (ringbook.rs:219-224 reader_now = host::submissions().0 = STARTED),
which IS known at record; the FENCE is a different counter assigned at publish. The design's "two
keys, one record" (sec 4.2 Part 1) conflates them: the ordinal is available at record, the fence is
not.

SMALLEST FIX (I_Lim): set the hold at PUBLISH (host.rs:12199-12222), where h.fence is known and
which is still before the submit call returns, keyed by the chunk ranges the submission references.
Or record the ordinal at the reader point and resolve it to the fence at publish, ensuring the hold
is armed before any give-back can proceed. Either way the cited record-time site cannot carry F.
Must-fail: contract_pb18_atomic_protect_then_check_then_record must inject a give-back between
record and publish and show the hold is NOT yet armed at record (so the design's claimed record-time
arming is false); the arming must be at publish.

### P0-3. The write-once half relabels an inductive observation as the (c)(2) guarantee; its must-fail tests detection, not prevention (attack 1, attack 5)

This is the RULING ON ATTACK (1) above, raised to P0 because it is the (c)(2) admission gate. The
hold (half 1) is a real preventer for give-back-and-retake; the write-once half (half 2) is NOT a
preventer for an in-place rewrite of a held chunk. The hold hooks give_before only
(ringhook.rs:221-237); an in-place rewrite is neither take nor give-back, so it bypasses the hold
entirely and is only COUNTED (write_before_fence). The contract's (c)(2) demands a prospective
guarantee for every byte; a sampled canary plus a non-exhaustive enumeration plus a zero counter is
an inductive argument, not a guarantee. The named must-fails for half 2 are detection tests
(the counter fires) and an admission-rule test (admission fails without the inductive proof); neither
shows a second write PREVENTED. So the live arm would be admitted on a proof that is an observation,
the vacuity pattern the both-witnesses rule forbids.

SMALLEST FIX: see the RULING ON ATTACK (1) alternatives (i)/(ii)/(iii). Until half 2 is a guarantee
(write prevention, or an exhaustive+full-range-detector proof with a prevention must-fail), the live
serve is REFUSED for the unit (fail-closed to copy). The count stage may still gather the write-once
evidence (U_Lim), but it cannot admit. Must-fail:
contract_pb18_c2_write_once_proof_required_for_admission must be strengthened so that a proof which
is only a retrospective zero (even with positives and a structural argument) FAILS admission; as
written it accepts the inductive conjunction.

## P1 FINDINGS

### P1-1. The deadlock exclusion is insufficient (cross-submission queue order), and keep-holding then CREATES a permanent freeze (attacks 3, 4)

THE EXCLUSION (sec 4.2 Part 2): "the live serve admits a submission to the per-chunk hold ONLY if
it carries NO title-satisfied wait (we translate the list; we know its Wait packets)." Enforceable
at the reader point: yes, we translate the list and know its Wait packets (GX-A17, GX.md:31: a
list-side 32-bit wait is satisfied when a CPU store makes the masked memory word compare true; the
engine polls until then). But it is NOT SUFFICIENT.

CONCRETE CROSS-SUBMISSION SEQUENCE (the hazard the exclusion misses):
1. Submission S0 carries a title-satisfied Wait (GX-A17). S0 is served by COPY (excluded from the
   hold, per the rule). S0 is queued on the graphics queue; the GPU stalls at S0's Wait until a CPU
   store satisfies it.
2. Submission S1 carries NO title-satisfied wait, reads chunk C, live serve, hold(C)=F1 armed. S1
   is queued BEHIND S0 on the same queue (queue order, host.rs:11070-11075 "the values are given ...
   in publishing order, this thread sends the published ones in that order").
3. Title thread T calls give_back(C). give_before sees hold(C)=F1 incomplete and BLOCKS T (sec 4.2
   Part 2).
4. The CPU store that satisfies S0's Wait must come from T (or a thread that depends on T). T is
   blocked. S0's Wait is never satisfied (GX-A16 hang class). S0 never completes. S1 never executes
   (queue order). F1 never signals. T never unblocks. DEADLOCK.

The exclusion checks only S1's OWN waits, not the waits of submissions AHEAD of S1 in the queue. A
held submission queued behind a copy-served title-satisfied wait that the blocked thread must
satisfy is a deadlock the rule does not exclude. The design's own deadlock scenario names the
same-thread store for the HELD submission; the cross-submission variant is equally real because the
graphics queue serializes, and it is the more likely shape (the title issues waits in earlier lists
and gives back chunks later).

LOCK QUESTION (attack 3): the fence-COMPLETION path itself does not need a title-held lock. The
land path "take[s] neither the submission lock nor the title's" (host.rs:7174-7175), and the fence
is signalled by the GPU after execution (Signal, host.rs:11134), not by a CPU lock. So blocking the
title thread does not stall the fence via a lock. The stall is via GPU EXECUTION waiting on a
title-satisfied store (GX-A17), which is the sequence above. The title's OWN allocator lock at
give_before is U_Lim (the design concedes the lock-free slot pools / second allocator are the
title's structures, sec 4.2 alternative); if the satisfying store comes from a thread that needs
the allocator lock T holds while blocked, that is a second deadlock vector, unanalysed.

KEEP-HOLDING IS A FREEZE THE HOLD CREATES (attack 4). On bound expiry (the 5 s let-go precedent,
shadow.rs:1766) the design "fails loud, KEEPS HOLDING, REGRESSED ... the blocked call CONTINUES to
wait" and calls it "a GX-A16-class fatal hang, which the hold inherits, not creates" (sec 4.2 Part
2). That framing is WRONG for the sequence above: the card CAN complete (S0's Wait is satisfiable),
but the hold blocks the very thread that would satisfy it. The hold CREATES the hang; it does not
inherit a pre-existing one. "Keeps holding" then means the title thread is blocked INDEFINITELY: a
user-visible freeze, not a bounded wait. Compare the gate's MOST=250 ms give-up (throttle.rs:59,
wait_frame_for 448-450): the gate gives up and hands out the origin (permits the reuse, counted, but
the title keeps running). The hold's no-escape trades a counted hazard for a permanent freeze.

RULING: fail-loud-and-keep-holding is NOT admissible as designed. It is admissible ONLY if admission
provably excludes every hold-induced deadlock (so the bound is hit only on a genuine card hang,
where the game is frozen regardless). The design's exclusion does not (cross-submission). Smallest
safe alternative, either:
- (a) Strengthen the exclusion to cover queue-order dependencies: a submission is admitted to the
  hold only if no title-satisfied wait AHEAD of it in the queue can depend on a thread the hold
  would block. This is hard to know at the reader point (we know our own lists' waits, but the
  satisfying thread is the title's, U_Lim). If it cannot be guaranteed, the hold is not safe.
- (b) A safe escape on expiry that preserves the in-flight read's bytes: snapshot the chunk's read
  range to a flight-private buffer BEFORE releasing the title thread, then unblock give_back and
  mark the unit REGRESSED. The in-flight draw then reads the snapshot (route (a)), not the live
  chunk, so releasing does not reopen the hazard. This costs a copy on the rare expiry, not a freeze.
The design names neither. Must-fail: contract_pb18_hold_excludes_title_satisfied_wait must include
the CROSS-SUBMISSION case (S0 copy-served with a wait ahead of held S1, the satisfying store on the
blocked thread) and FAIL (deadlock by timeout) under the own-submission-only exclusion;
contract_pb18_hold_does_not_release_early must be paired with a safe-escape test showing the title
thread is NOT frozen indefinitely on expiry.

CLASS: I_Lim (a safe exclusion or a snapshot-on-expiry escape is buildable) + U_Lim (the title's
satisfying-thread and allocator protocol). NOT H_Lim.

### P1-2. The prompt L0 path signals a SEPARATE fence and is excluded from the cited reader site; "every flight signals the one host fence" is false (attacks 2, 6)

VERIFIED: the prompt L0 list (VICTORY_L0_PROMPT) is sent on host.queue (send.rs:587
prompt_send(&host.device, &host.queue, gear, runs)) but signals gear.fence, a SEPARATE fence
created at send.rs:573-575 and signalled at 403/493, NOT host.fence (self.fence). The deferred
reader site uses `direct = deferred_l0(&copy.l0_runs, took[index])` (send.rs:931), and deferred_l0
(send.rs:1049-1050) returns `&[]` when the prompt took the run. So a chunk whose run is taken by the
prompt list is NOT recorded at the cited reader site at all, and its consuming fence is gear.fence,
not host.fence.

The design's claim "every flight signals the one host fence" (sec 4.2 Part 1) is false for the
prompt flight. Refute-1 repeated it (host.rs:10993 is the graphics Flight.fence = *submitted, true
for the main flights, not for the prompt gear). The let-go code itself knows this: l0_dma_let_go
waits the prompt lists' OWN fence separately (shadow.rs:1777-1780, "the prompt lists' own fence ...
the newest value signalled now covers every prompt copy").

CONSEQUENCE for the hold: a prompt-only reader of chunk C is never recorded in the hold ledger at
the cited site, so give_before finds no hold and never blocks. Even if recorded, the hold waits on
host.fence.GetCompletedValue() (sec 4.2 Part 2), which does not advance when the prompt copy
completes (gear.fence does). Queue order on host.queue means a LATER main-submission fence would
imply the prompt copy ran, but the ledger has no main-submission fence for a prompt-only chunk.

SMALLEST FIX (I_Lim): the reader point must cover the prompt path (record prompt-taken runs too)
and the ledger must key on the ACTUAL consuming fence of the reading submission, whatever queue or
gear (the design's sec 4.4 names compute/DMA but the single-fence ledger does not implement it). For
a chunk read by several submissions, the ledger must hold the MAX consuming fence (or a set), not
overwrite with the last recorded; the design says "set hold(C) = F" without specifying max-vs-
overwrite or multi-reader coverage. Must-fail: a chunk read by a prompt copy AND a later draw, and a
chunk read by two submissions, must both keep the hold armed until the LAST reader's fence;
contract_pb18_22 must FAIL for a prompt-only reader under the cited deferred-only site.

### P1-3. The third give-back/release site is unhooked and an in-place rewrite bypasses give_before; the hold's coverage is incomplete (attack 5)

VERIFIED: ringhook.rs GIVE_BACKS = [0x1f75eb0, 0x24749d0] (two sites, ringhook.rs:32). The contract
(zero-copy.md:113) names "a third release site not" hooked. The design (sec 3.3 item 6, K4) says the
third site "MUST be found and hooked for the hold to cover every give-back." Until it is, a give-back
via the third site bypasses give_before, so the hold never blocks it: the chunk returns to the pool
while a live read is outstanding, the intra-frame hazard reintroduced through an unhooked path.

And an in-place rewrite (the title writes V2 to a held chunk without give-back/re-take) is neither
take nor give-back, so it bypasses give_before entirely (P0-3). The hold sees give-back only. The
write-before-fence counter is the only thing that sees an in-place rewrite, and it only counts
(detection), it does not prevent. So the hold's coverage of (c)(1) is incomplete (third site) and
(c)(2) is unprevented (in-place rewrite).

SMALLEST FIX (I_Lim/U_Lim): find and hook the third release site (a coverage enumeration task, the
contract's positive control per path); until then the hold is not a complete (c)(1) preventer and
the live arm stays refused. For (c)(2), see P0-3. Must-fail: an injected give-back via the third
site MUST be reported (positive control) and MUST block under the hold; as designed it is neither
hooked nor blocked. contract_pb18_c2_in_place_rewrite_of_held_chunk_counted is a detection test only;
add a prevention must-fail or refuse the live serve.

### P1-4. C-build gate 6 (the four-arm pacing A/B with substitution ON) is circular (attack 7)

Sec 5 C-build gate 6: "The four-arm pacing cost A/B acceptable ON ITS OWN (user sign-off, SILENT)
for gate as a COARSE bound." The four arms (sec 4.5) are Arm1 (sub OFF, pacing OFF), Arm2 (sub OFF,
pacing ON), Arm3 (sub ON, pacing OFF), Arm4 (sub ON, pacing ON). Arms 3/4 require substitution ON =
C-build BUILT. So the four-arm A/B needs C-build to produce it, yet it is listed as a C-build
PRECONDITION. That is the same circularity C6 fixed for the canary/bus probe, reintroduced for the
pacing A/B.

The other C-build gates ARE producible before the build: Stage A census (1), Stage B registry (2),
the mechanism design+refute text (3), the road ladder count run live-OFF (4), the ms bar count (5),
the observer counts (7), the write-once coverage enumeration + hook build (8, the hooks are Stage A
count, the establishment is C-exercise). The canary and bus probe are correctly C-exercise OUTPUTS
(C6). HT-GATE-INDEP is wired (no favourable probe/pacing arm closes a correctness gate). The
picture-correct reference gate IS wired into C-live-admission gate 7 (both arms RT-flicker +
skinning pass before ms admissible; a flashing arm DISQUALIFIED), not just mentioned.

SMALLEST FIX (I_Lim, precision): C-build gate 6 must be the pacing-only (sub OFF, Arms 1/2)
cost/sign-off, which is producible before C-build (VICTORY_FRAME_THROTTLE is an existing switch).
The sub-ON pacing arms (3/4) are C-exercise OUTPUTS, not C-build gates. As written ("four-arm") it
reads circular. Must-fail: the gate-dependency check (every C-build gate producible by the preceding
stage) must FAIL on gate 6 as written.

## P2 FINDINGS

### P2-1. The 174 MiB bus-cost figure is UNRESOLVED per the probe's own review; the design cites the builder's number without the qualification (attack 8)

The design (sec 0, sec 4.5, sec 8) cites "~53 ms live bus vs ~3.2 ms copy at m=1" for the mandated
174 MiB unit as MEASURED probe, from HEAP-PROBE-BUILD-1. HEAP-PROBE-REVIEW-1 (the independent
review, six re-runs) qualifies it: the 174 MiB class's A-vs-B comparison is UNRESOLVED (per-class
A/A noise 4.60/9.69/21.90 ms, resolution 13.8-65.7 ms; A at m=1 ranged 34-54 ms across runs, ~30%;
the meter-independence control is VACUOUS for that class, noise > the 5 ms delay). The review
licenses GPU-COST statements ONLY and NOTHING about the total critical path. The DIRECTION (copy
wins on GPU cost at every swept m>=1) is robust for the ring class and directional for 174 MiB, but
the ~53 ms MAGNITUDE is noisy and the imported-vs-native equality is not established for 174 MiB.

The design's net-negative conclusion survives directionally (copy wins, the CPU credit is at most a
few ms), but it should carry the review's qualification rather than cite ~53 ms as a settled
MEASURED figure. SMALLEST FIX: cite HEAP-PROBE-REVIEW-1's unresolved-174MiB finding beside the
builder's number; state the net-negative case is directional (copy wins GPU cost) with an uncertain
magnitude, and the real-workload multiplicity is unmeasured (the census). This does not change the
verdict; it keeps the economic claim honest.

### P2-2. The ms bar "conditioned on a picture pass on both arms" conflates the count with the total A/B (attack 7)

Sec 5 C-build gate 5 and sec 4.5: the ms bar (gross pool asking+guard+compare share > 1.5 ms) is "a
PRE-FILTER, conditioned on a picture pass on both arms when measured, M2." But the ms bar is a
Stage A COUNT (count-only, byte-identical, no substitution, no live serve). A count arm has no two
picture arms; the picture-correct reference gate (M2) binds matched-draw TOTAL A/Bs, not a CPU-share
count. The conditioning is loose: the count pre-filter is not a total A/B and has no picture delta
to gate. SMALLEST FIX: state the ms bar is a gross CPU-share count pre-filter (no picture arms); the
picture-correct reference gate binds the C-exercise/C-live-admission TOTAL A/B (gate 7), where both
arms render. Keep M2 wired where it belongs (the total A/B), not on the count.

### P2-3. The intra-frame must-fail's hold-ON cell needs the card resume independent of the blocked title thread; the threading is unspecified (attack 5)

Sec 4.3's satisfying witness (hold ON): give_back(C) BLOCKS the title thread, then "the test resumes
the card; L executes ... F_L completes; give_before unblocks." If the synthetic model runs the title
thread and the card resume on ONE thread, the blocked give_before prevents the resume and the
hold-ON cell hangs (a test artifact, not a mechanism result). The design says "the card execution
controlled by the test (pause/resume)" but does not specify that the resume is on a separate
thread/context (as in reality: the GPU executes independently of the title thread). SMALLEST FIX:
specify the card resume is independent of the blocked title thread (a separate thread or an
event-driven model), so the hold-ON witness is constructible. The four cells are otherwise
non-degenerate: the violator is pool-keyed (no frame signal), reachable with gate ON, so the
decisive cell (gate ON, hold OFF) still reports the violation. The both-witnesses structure for
half 1 is sound (I could not break it); only the threading precision is missing.

## RULINGS THE BRIEF ASKS FOR EXPLICITLY

LEDGER FENCE COVERAGE (attack 2): NOT ESTABLISHED. (a) The cited reader point is before submit
returns in the sense that record precedes send, BUT (b) the consuming fence F is assigned at publish
(host.rs:12203), AFTER record, so F is unknown at the cited site (P0-2); and the site is the L0
copy path, inert for the placed serve (P0-1). (c) ONE fence does NOT cover all queued readers: the
prompt path uses a separate gear.fence and is excluded from the cited site (P1-2); a chunk read by
several submissions needs the MAX fence (or a set), and the design's "set hold(C)=F" specifies
neither max-vs-overwrite nor multi-queue coverage (sec 4.4 names compute/DMA but the single-fence
ledger does not implement it). Concrete multi-reader sequence: a prompt copy reads C (gear.fence,
not recorded at the deferred site), the title gives back C, give_before finds no hold, C re-taken
and rewritten before the prompt copy executes -> stale read, hold inert. The intra-frame hazard is
reintroduced through the ledger's coverage gaps, not through a single fence retiring early.

KEEP-HOLDING FAILURE MODE (attack 4): NOT ADMISSIBLE as designed. On expiry the title thread stays
blocked indefinitely = a user-visible freeze. In the cross-submission deadlock (P1-1) the hold
CREATES the hang (the card could complete, but the hold blocks the satisfying thread), so the
design's "inherits, not creates" framing is refuted. The gate's MOST=250 ms give-up at least keeps
the title running. Smallest safe alternative: a deadlock-free admission guarantee, or a
snapshot-on-expiry escape that preserves the in-flight read's bytes before unblocking the title
thread (P1-1 (a)/(b)).

## ATTACK-BY-ATTACK SUMMARY

(1) Write-once: RELABELS as designed (see the RULING above). (c)(2) admits a proof route by its own
example, but the design's proof is inductive (non-exhaustive coverage, sampled canary, zero counter)
and its must-fail tests detection, not prevention. Admissible only as count-only evidence; the live
arm needs write prevention or a deductive guarantee, else refuse.
(2) Ledger fence coverage: NOT ESTABLISHED (P0-1, P0-2, P1-2). Reader point inert for placed serve;
fence assigned after record; prompt separate fence and multi-reader coverage unspecified.
(3) Blocking the title thread: the exclusion is enforceable at the reader point (we know our Wait
packets) but INSUFFICIENT (cross-submission queue order, P1-1). The fence-completion path needs no
title-held lock (host.rs:7174-7175); the stall is GPU execution waiting on a title store (GX-A17).
The hold is a title-visible BLOCKED ALLOCATOR CALL, SILENT, sign-off needed; the design names this
(sec 4.2 Part 2, zero-copy.md:119-120) but understates how often the title blocks: every give-back of
a held chunk blocks until the consuming fence, which on a card-bound road scene is the frame's GPU
latency, not a rare event. The pool-dry/take-fail behaviour on exhaustion is U_Lim, counted.
(4) 5 s bound, no escape: keep-holding is a freeze the hold can CREATE (P1-1). Not admissible as
designed; needs a deadlock-free exclusion or a snapshot-on-expiry escape.
(5) Intra-frame must-fail: the half-1 retake test is well-formed (both witnesses, four cells,
pool-keyed violator reachable with gate ON), modulo the threading precision (P2-3). The C2
in-place-rewrite case is NOT prevented by the hold (give_before hooks give-back only); it is counted
only (P0-3, P1-3). The third release site is unhooked (P1-3).
(6) Relay independence: the hold's WAIT is relay-independent (it keys on host.fence.GetCompletedValue,
not wait_landed/landed_items, which ARE relay-gated, host.rs:7155-7190). That claim is CODE-correct.
BUT the reader point that populates the ledger is inert for the placed serve (P0-1), so the hold is
never armed; relay independence of the wait is moot. In the DEFAULT configuration (HOST_POOL off)
there is no placed serve and no reader point at all; with HOST_POOL on, the cited L0-copy site does
not run for placed_card. VICTORY_RELAY defaults to 2 (shadow.rs:2674/2699) and the gate is live by
default, but the hold is not reached.
(7) Split gates: mostly non-circular (canary/bus are C-exercise outputs, C6); HT-GATE-INDEP wired;
the picture-correct reference gate wired into C-live-admission gate 7. ONE residual circularity:
C-build gate 6 (four-arm pacing A/B with sub ON) needs C-build built (P1-4). The ms-bar picture
conditioning is conflated (P2-2).
(8) Economic case / whether to build: Stage A (count) BUYS the measurement that decides the case
regardless of the live serve: the pool's actual CPU share, the reservation shape, alias/content-map
rates, the road ladder (intra-frame retake count, RelevantDone procedure), the write-once evidence,
the hidden copy-back cost on the explicit arm, and the observer infrastructure any future per-chunk
mechanism needs. Stage B (registry refusal) BUYS a real correctness fix INDEPENDENT of the live serve
and gate 4a: private_whole (inplace.rs:737-747) has NO owner check, so a pool-owned range passes it
and try_open_low_l0_dma (called from copied_buffer) can open a SECOND heap today; the registry
refuses that. Both are worth building. STAGE C's live arm on the CURRENT eligibility rule is almost
certainly NET-NEGATIVE: the mandated 174 MiB unit's live bus cost (directionally ~53 ms, magnitude
unresolved, P2-1) exceeds any plausible CPU credit (at most a few ms), PB-6 forbids the cheap
ring-alone serve, and the likely outcome is the bus probe refusing 3/4 -> no substitution -> no
prize. C-build should be gated on a NET pre-filter from the count (CPU share - bus cost at the real
multiplicity > 0 for an ELIGIBLE unit), not the gross ms bar > 1.5 ms, which does not subtract the
bus cost. As written the gross bar could green-light a net-negative build. This is a cost/risk
verdict (I_Lim), NOT an impossibility. KEEP ATTEMPTING via the named routes (sec 8): eligibility
relaxation / the per-range serve (Stage D) so the ring alone serves; a smaller eligible unit; a
different home (L3-resident ring, native heap below 4 GiB); a measured large CPU credit. The exp4
copy-back ms is HIDDEN cost, NOT credited (C7); neither the probe nor the exp4 frame line is a valid
total-frame reference (M2); the correctness/performance alignment is to be DEMONSTRATED (sec 4.7),
not asserted. Their 35->25 stays THEIRS at the beach, a stack delta including unbooked 3/4, to be
reproduced on a combined baseline with a picture pass, never assumed.
(9) RelevantDone: still U_Lim, a prior dependency. The design does NOT proceed as if closed: sec 4.4
/ C3 keep it unidentified, say identifying it as origin for INTER-frame reuse does NOT close the
INTRA-frame hazard (pool-keyed recycling, no frame signal), and make the per-chunk hold the admission
gate REQUIRED REGARDLESS of the RelevantDone outcome. C-build gate 4 requires the RelevantDone
procedure OUTPUT (a validated candidate or an honest refusal); the disposition on refusal is "the
hold or a refused live arm." No C-live-admission gate grants admission while the write-once proof,
the hold must-fail, or the canary are unproven. What remains unproven: RelevantDone itself, the
write-once property, the intra-frame road recycling, the third release site, and (new) the reader
point wiring. The design's position is coherent: the hold protects the chunk from record to fence
regardless of which done signal the title keys on, so RelevantDone identification informs the gate's
inter-frame bound but is not the admission gate. I could not break that reasoning; the admission
still fails on P0-1/P0-2/P0-3, not on RelevantDone.

## WHAT I COULD NOT BREAK

1. The gate ruling (C0): frame-level sync is too coarse per-chunk (zero-copy.md:175-178); gate waits
   for LAND and covers non-writer graphics draws (throttle.rs:240/448, host.rs:4263/7176), but it is
   NOT a PB-18(c) preventer. Revision 2 correctly struck gate-admission. The intra-frame hazard is
   real and pool-keyed.
2. The gate's relay-dependence and MOST give-up (C9/C10): landed_items=u64::MAX / line_mark=0 /
   wait_landed=true without relay (host.rs:7155-7190); MOST=250 ms, wait_frame_for gives up and hands
   out the origin (throttle.rs:59/448-450). Confirmed.
3. The hold's fence-wait relay-INDEPENDENCE in principle: GetCompletedValue is not relay-gated
   (unlike wait_landed). Correct, though moot while the reader point is mis-wired (P0-1).
4. Error-87 I_Lim relabeling (inplace.rs:33-36): per-chunk VirtualProtect/VirtualFree fail 87 while
   the heap stands; pages outside the opened part are free; the let-go-first cure is real
   (lowprivate.rs:272/304). NOT H_Lim. The write-protection route is genuinely blocked under the
   standing pool heap, which is why the design reaches for write-once.
5. private_whole (inplace.rs:737-747) is a pure VirtualQuery with NO owner check; the second-heap
   hazard via try_open_low_l0_dma is real; Stage B's registry refusal is a correctness fix
   independent of the live serve and gate 4a.
6. The copy-out keep=false hazard (lowprivate.rs:288 `keep && VirtualProtect`) and C4's fix
   (unconditional RO window for the pool's own copy-out, keep=true specified, during-window
   must-fail for BOTH keep values): the back sequence matches 262-304 exactly; the fix is sound.
7. The registry leaf-lock acyclicity (C5): retire is a short leaf take (gen++ + owner removal), the
   let-go flight wait runs OUTSIDE the leaf, the order edges are DOWN to a leaf (PHYSICAL->REGISTRY
   on remap, GUARDS->REGISTRY on free, LOOSE/BUFFERS->REGISTRY on lookup); the free path is
   GUARDS-only (watch.rs title_memory_freed), not PHYSICAL. PB-9 acyclic. The deadlock must-fail
   (contract_pb09_registry_retire_wait_outside_leaf) is well-named.
8. The both-witnesses structure of the half-1 intra-frame retake test (sec 4.3): the violator is
   pool-keyed and reachable with gate ON, the four cells attribute the difference to the hold, the
   old inter-frame test is correctly re-labelled vacuous for the per-chunk claim. Modulo P2-3
   threading and the half-2 vacuity (P0-3).
9. HT-GATE-INDEP (no favourable probe/pacing arm closes a correctness gate), G-12 NO WAIVER, PB-13
   the only H_Lim, their 35->25 THEIRS: carried, intact.
10. The three-way C split CONCEPT (C-build/C-exercise/C-live-admission) and the picture-correct
    reference gate wired into admission gate 7: sound, modulo the gate-6 circularity (P1-4).

## WHAT I DID NOT CHECK

- No build, no test run, no game, no card measurement (documents only). The MEASURED figures (probe
  R_host/R_VRAM, card canary FAIL 070512, error 87, the 174 MiB noise) are taken from
  HEAP-PROBE-BUILD-1 / HEAP-PROBE-REVIEW-1 / the board / the contract, not re-measured.
- The title's actual intra-frame ring recycling on the ROAD is U_Lim (the contract labels it
  CODE/GUESS, not measured; the road ladder is a Stage A output). The P0s stand on the code and the
  frozen contract regardless.
- The title's internal allocator locking at give_before and which thread satisfies a given Wait
  (U_Lim). The cross-submission deadlock (P1-1) is reachable in principle; its in-game rate is
  unmeasured.
- The correct placed-serve draw-record site (the reader point the design SHOULD name) was not
  located line-by-line; I verified the cited site is inert for placed_card, which is enough to
  refute the cite. The fix must name and verify the real site.
- The contributor's tree was not read; their 35->25 and their barpool wiring stay THEIRS /
  UNVERIFIED. The host two-heap willingness is U_Lim, not settled here.
- ALLOC-VERSION-WAIT-DESIGN-1 / LATE-UPLOAD-RACE sec 4.1 (the consumed CAS / gen atomicity) were not
  re-read in full; the design CONSUMES them and PORT-MAP-VERIFY confirms the interface gaps.

## HANDBACK

Note: W\PORT1-REFUTE-2.md (this file). VERDICT BUILD THE COUNT ONLY. Three P0 (the hold ledger's
reader point is the inert L0-copy path for the placed serve; the consuming fence is assigned at
publish after the cited record point; the write-once half relabels an inductive observation as the
(c)(2) guarantee and its must-fail tests detection not prevention), four P1 (the deadlock exclusion
is insufficient cross-submission and keep-holding creates a permanent freeze; the prompt L0 path
uses a separate fence and is excluded from the cited reader site; the third release site is unhooked
and an in-place rewrite bypasses give_before; C-build gate 6's four-arm sub-ON pacing A/B is
circular), three P2 (the 174 MiB probe figure is UNRESOLVED per its review; the ms-bar picture
conditioning conflates count with total A/B; the intra-frame must-fail's hold-ON cell threading is
unspecified). RULING on attack (1): write-once RELABELS as designed (admissible in principle under
(c)(2)'s own example, but the design's proof is inductive and its must-fail is vacuous for the
guarantee). RULING on ledger fence coverage: NOT ESTABLISHED. RULING on keep-holding: NOT ADMISSIBLE
(a freeze the hold can create). Stage A count + Stage B registry buildable after the text fixes;
Stage C-build BLOCKED on the mechanism P0s; the live arm REFUSED. Every limit I_Lim/U_Lim except
PB-13; nothing impossible; their numbers stay THEIRS; KEEP ATTEMPTING via the named routes. Next per
CONDUCTOR: answer every P0/P1 in the design text with a named failing test (step 4), then an
independent re-refute of the changed mechanism, then MAX reads, then Stage A count-only. One
WORKBOARD line prefixed PORT1-REFUTE2 (appended ASCII via shell, the legacy-encoding rule). No code,
no cargo, no game, no network writes, no subagents, no worktree edits.
