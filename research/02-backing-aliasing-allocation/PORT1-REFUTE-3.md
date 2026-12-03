# PORT1-REFUTE-3: independent RE-REFUTE (round 3) of the Port 1 design, revision 3

Independent re-refuter (not the author, not either prior refuter). Documents only: no code, no
cargo, no game, no network writes, no worktree edits, no subagents, no background loops, nothing
pruned. Every decisive cite re-read in the baseline worktree, not taken from a graph snapshot,
from rev2, or from the design under test.

BASELINE: build-l5-pb14 at 8c2ad1e1de86b36af82b5caf7e20c96de27917a7, git status clean (verified
this pass: rev-parse HEAD = 8c2ad1e, porcelain empty).
DESIGN UNDER TEST: PORT1-RECONCILED-DESIGN-3.md (1739 lines, CORRECTIONS D0-D16).
PRIOR ROUNDS: PORT1-REFUTE-2.md (BUILD THE COUNT ONLY; 3 P0) and PORT1-REFUTE-1.md (BUILD THE
COUNT ONLY; gate struck). Diffed against PORT1-RECONCILED-DESIGN-2.md: rev3 adds D0-D16, rebuilds
the (c)(2) preventer on the two-view guard (route 1) plus the cooperative wait (route 2), moves
the reader point to the placed-serve drain, keys the hold ordinal-at-record / fence-at-publish,
demotes write-once, adds the writable-alias gate (D14 sec 3.1a), the per-page refcount (D14 sec
3.5a), the count-first staging (D12/D15 sec 5), and the snapshot-on-expiry escape (D5 sec 3.8).

SOURCES USED (holy-grail rule, per source):
- graphify-code: loaded and queried for navigation (placed_card / run_deferred / live_pages /
  submit). Its src-current snapshot is a different lineage from the baseline, so EVERY decisive
  line number below was verified by direct Read/Grep of build-l5-pb14, not from the graph.
- graphify-notes: queried the topic (Port 1 write prevention placed_card hold fence ledger alias
  per-page refcount); the load-bearing inputs were read directly (PORT1-REFUTE-2, PORT1-REFUTE-1,
  WRITE-PREVENTION-ROUTES-1, docs/contracts/zero-copy.md, WT.md, GX.md, CP.md, LOCK_ORDER.md,
  LEAN-VERIFICATION-LEVELS-1). WORKBOARD.md tail + MAX-MORNING.md read for newest-wins; grep
  PORT1 found no newer ruling than the board's PORT1-REV3 / D14-D16 lines.
- graphify-kit / kit (GDKX 10.0.26100.9661): consulted THROUGH docs/contracts (rule ids, own
  words). No kit text reproduced; no kit binary run.
- Exa: NOT used. Every fact here is local (our code at 8c2ad1e, the kit-cited contract, the
  measured in-tree probe and its review). No web fact was needed; no network writes made.

LABELS: KIT (console guarantee via a contract rule id), MEASURED (our run/probe, cited), CODE
(read in build-l5-pb14 at 8c2ad1e), THEIRS (reference package / contributor, unverified here),
GUESS. LIMITS: H_Lim / I_Lim / U_Lim per the HARD rule; PB-13 is the ONLY H_Lim. Nothing declared
impossible; a park is a cost/risk verdict (I_Lim). No em dashes, no kit text, no personal handles,
no local user paths (repo-relative code paths, W-relative doc names, worktree ids).

## VERDICT: BUILD THE COUNT ONLY

The count (M1, VICTORY_HOST_POOL_COUNT) remains the only stage worth building, and the substrate,
registry, no-op and copy-out machinery still hand back. BUT the count AS DESIGNED is vacuous on
the road (P0-2 below): its would-fire counter has no working reader-setting path in the count arm,
so it reads zero regardless of the title's behaviour. P0-2 is a MANDATORY text fix BEFORE the
count is built; without it the count buys nothing for the write-once hypothesis and the user's
COUNT-FIRST decision is not honoured. C-BUILD IS BLOCKED by P0-1: the fence-resolution point the
design cites (the publish branch, host.rs:12199-12222) is NOT reached in the default configuration,
so the provisional hold never resolves and every give-back of a held chunk stalls to the 5 s
expiry. This is the SAME class of error as round-2 P0-1 (a cite on a path the serve does not take),
reintroduced in the D2 fix. The live arm stays REFUSED. None of this is an impossibility; it is
I_Lim (both gaps are fixable in text and code) plus U_Lim (the write-once property, the intra-frame
road recycling, the compute/DMA reader sites, the satisfying-thread protocol).

This verdict is NOT a repeat of refute-2's. Refute-2's three P0s (reader point inert, fence
unassigned at record, write-once relabel) ARE answered in rev3: D1's drain reader point genuinely
executes for the placed serve (verified), D3's demotion is clean (no remaining text lets write-once
admit), D4's prompt coverage is code-correct. The two NEW P0s are in the FIXES themselves: D2's
resolution cite covers one of three fence-assignment branches, and D12/D15's count arm cannot set
the reader the would-fire counter needs.

## P0 FINDINGS

### P0-1. D2's ordinal->fence resolution is cited at the publish branch only; the DEFAULT submit path assigns the fence elsewhere, so the provisional hold never resolves (attack 1b)

THE DESIGN CLAIM (D2, sec 3.3): "AT PUBLISH (host.rs:12199-12222, under the submission lock):
resolve ordinal -> fence. The Handoff carries number = this_submission and fence = *submitted
(12220-12222)." The provisional hold armed at the drain is upgraded to Armed here; the give-back
wait blocks until resolution AND completion.

WHAT THE CODE ACTUALLY IS (verified in build-l5-pb14):
- submit (host.rs:11751-11758) takes BOTH `late: bool` and `publish: bool` parameters. The drain
  `list.run_deferred(...)` (host.rs:12093) runs for EVERY submission, BEFORE the publish/late
  branch. So the provisional hold is armed on every path.
- The fence value `*submitted` is incremented at THREE distinct sites, all under the submission
  lock (host.rs:11770):
  1. publish=true: host.rs:12203 `*submitted += 1`, Handoff at 12220-12230, returns. THIS is the
     only site the design cites.
  2. publish=false, late=true: host.rs:12274 `*submitted += 1`, inline ExecuteCommandLists +
     Signal at 12292, returns at 12330. NO Handoff is created.
  3. publish=false, late=false (the SYNCHRONOUS path): host.rs:12347 `*submitted += 1` PER GROUP,
     ExecuteCommandLists + Signal at 12358, then WaitForSingleObject INFINITE at 12367 (the card
     completes before submit returns).
- The MAIN title submission path is send_late (host.rs:10952-10963): `self.submit(&runs, parts,
  true, preplan, apart)` where `apart = split_send()` (host.rs:10960). split_send (host.rs:4545-
  4553) is a CONJUNCTION: submit_split() && relay_exact() && relay_copy() && send::own() &&
  RELAY_FETCH_COPY==1 && !upcheck && !flight && !tiles. submit_split (perf.rs:1073-1074) is
  `SUBMIT_SPLIT.now_text() == "1"`, a switch DEFAULT OFF. So in the default configuration
  split_send()=false, apart=false, and send_late takes path 2 (publish=false, late=true): the
  fence is assigned at 12274, NOT at 12199-12222.
- execute (host.rs:10876-10881) and execute_sync_internal (host.rs:10888-10889) call
  submit(..., false, None, false): path 3, the synchronous branch.

CONSEQUENCE: the design's resolution hook at 12199-12222 fires ONLY when publish=true. In the
default config (split_send off) the placed serve's submissions take path 2, and the synchronous
internal uploads take path 3. The provisional hold armed at the drain is NEVER upgraded to Armed
on those paths. The give-back wait (sec 3.3: "waits until (i) it is resolved AND (ii) EVERY reader
entry's fence completes") blocks on resolution that never comes, until the 5 s snapshot-on-expiry
escape (sec 3.8). Every give-back of a held chunk stalls 5 s. The mechanism is inert-or-harmful in
the default configuration, exactly the failure mode round-2 P0-1 named (a cite on a path the serve
does not take), now in the D2 fix instead of the D1 reader point.

THE NEVER-SUBMITTED / FAILED-SUBMIT CASE (the brief asks explicitly): a chunk recorded at the
drain whose submission then fails or is aborted (no fence assigned on any path) also leaves the
provisional hold unresolved; the only release is the 5 s expiry. The design does not name an
immediate release on a failed/aborted submit, nor an immediate release on the synchronous path
(where the fence completes inline before submit returns, so the hold could drop at once). A 5 s
title-thread stall per give-back is not a bounded-wait cost the design acknowledges; it is a
freeze-class regression on the default path.

SMALLEST FIX (I_Lim): resolve ordinal->fence at EVERY fence-assignment site the drain precedes
(host.rs:12203, 12274, 12347), not the publish branch alone; OR arm the hold at the point where
the fence is known for the ACTUAL path taken (for the synchronous path, release immediately after
the inline wait; for a failed/aborted submit with no fence, release the provisional hold at the
abort point). Name all three sites in D2/sec 3.3 and add the failed-submit release. Must-fail:
contract_pb18_hold_armed_on_ordinal_not_unassigned_fence MUST include a submission that takes the
late path (publish=false, split_send off, the DEFAULT) and a synchronous submission, and verify
the hold resolves on each; it FAILS as cited because the resolution hook never fires on those
paths. Add contract_pb18_hold_released_on_failed_submit (a recorded chunk whose submit aborts
releases the provisional hold without a 5 s stall).

CLASS: I_Lim (the resolution is buildable at all three sites). NOT H_Lim. PB-13 stays the only
H_Lim.

### P0-2. The count arm's would-fire counter has NO working reader-setting path; it reads zero vacuously on the road (attack 7, and the count is the only buildable stage)

THE DESIGN CLAIM (D12/D15, sec 5.2, sec 6 M1): the count runs on the CURRENT PRIVATE substrate
(NOT the section shape), B stays RW (no guard, no substitution), and the would-fire counter counts
"for every DIRTIED PAGE overlapping a chunk whose reader is unfinished (reader ordinal >
finished_now(), ringbook.rs:219/228)". The new reader point is "the placed-serve reader point at
the drain host.rs:14253 ... filtered to shadow.in_place()" (sec 3.2, sec 6 M1). The positive
control is an injected same-hold rewrite in the synthetic/test arm.

WHAT THE CODE ACTUALLY IS (verified):
- The book's per-chunk reader is set at ONE site: ringbook.rs:595 `book.chunks[index].reader =
  reader`, inside `pub fn live_pages(from, to)` (ringbook.rs:564-597). live_pages returns None
  unless `mode() == Mode::Live` (565) AND `guarded = cfg!(test) || crate::watch::guarded_all(from,
  to)` (570) AND the range is full-page aligned (573) AND the chunk is not given_back/degraded/
  missed (583). If `!guarded` it returns None at 579 (fallbacks++). So the reader is set ONLY for
  a GUARDED range in Live mode (or under cfg(test)).
- The count arm has B RW (NO guard) and runs on the PRIVATE substrate (sec 5.2: "The count runs
  on the private substrate ... PRIVATE-SUBSTRATE pages-dirtied estimates, NOT section-shape fault
  predictions"). The private pool is write-WATCHED (MEM_WRITE_WATCH), not RO-guarded; guarded_all
  is false for it. So live_pages returns None, and chunk.reader stays 0 (Chunk::new, ringbook.rs:
  150). This matches the frozen contract's own admission (zero-copy.md:118): "The one live
  ring-book run logged no book line: no reuse figure exists." The existing live ring book is
  inert for the private pool.
- The NEW drain reader point (sec 3.2) is "filtered to shadow.in_place()". In the count arm there
  is NO substitution (private substrate, no section, no placed_card shadow), so NO shadow is
  in_place(), so the drain reader point records NOTHING. (placed_card, shadow.rs:6222-6233, sets
  place=Some(InPlace{heap:None}); it exists only when the pool is substituted, which the count arm
  does not do.)
- Therefore, in the count arm on the road: the existing reader path is guard-gated (no guard ->
  no reader), and the new reader path is in_place()-gated (no placed shadow -> no reader). NO
  reader is ever set. The would-fire condition "reader ordinal > finished_now()" is "0 > finished"
  = false for every chunk. The counter reads ZERO regardless of how often the title actually
  rewrites held chunks.

THE POSITIVE CONTROL DOES NOT RESCUE THE ROAD ZERO: the injected-rewrite positive (sec 5.2) fires
in the SYNTHETIC/TEST arm, where `cfg!(test)` makes guarded=true (ringbook.rs:570) so live_pages
sets the reader. On the ROAD (the live count arm, not cfg(test)), the reader is never set, so the
positive cannot fire there either. The design's rule "If the estimate is ZERO with every positive
fired, write-once is SUPPORTED" (sec 5.2) is satisfied only in the test arm; the road zero is
STRUCTURALLY BLIND, not evidence. A zero without a positive AT THE SAME SPOT proves nothing
(CONDUCTOR); here the road spot has no working positive because the reader path is inert.

CONSEQUENCE: the count's central deliverable (the would-fire rate that decides whether the guard
is worth the WT-A1 sign-off) is vacuous as designed. The user's COUNT-FIRST decision (D12/D16) is
not honoured: the count would report zero on the road no matter what the title does, and the
sign-off would be made on a blind figure. This blocks the ONLY buildable stage.

SMALLEST FIX (I_Lim): specify a reader-setting path that works on the PRIVATE substrate WITHOUT a
guard and WITHOUT a placed shadow. Options, any one:
(a) In the count arm, set the book reader at the drain for ANY shadow whose refreshed range lies
    in a booked ring chunk (ringbook find_holding), NOT filtered to in_place(); the drain runs for
    the existing copy/L0 serve too, so the reader is set regardless of substitution.
(b) Drop the guarded_all requirement for the count arm's reader-setting (a count-only live_pages
    variant that sets the reader on the private write-watched substrate without an RO guard),
    keeping the guard requirement for the production live mode.
(c) Set the reader from the ringhook take/writer hooks (which fire on the title's ring operations
    regardless of guard or serve route), keyed to the reading submission ordinal.
Whichever is chosen, the road positive control MUST fire at the same spot (an injected rewrite on
the road raises would_fire), not only under cfg(test). Must-fail:
contract_pb18_c2_would_fire_counter_sees_injected_rewrite MUST be exercised ON THE ROAD COUNT ARM
(private substrate, B RW, no placed shadow), not only in the synthetic arm; it FAILS as designed
because the reader is never set there. Add contract_count_reader_set_without_guard (the count arm
sets a non-zero reader for a booked chunk read by a submission, with B RW).

CLASS: I_Lim (a reader path is buildable without the guard). U_Lim (the actual would-fire rate
remains unmeasured until the count runs with a working reader). NOT H_Lim.

## P1 FINDINGS

### P1-1. The A software gate checks the RANGE, not the PAGE: a layer write into an UNHELD neighbour sharing a held page bypasses it and corrupts held bytes through writable A (attack 2)

THE DESIGN CLAIM (D14, sec 3.1a): view A cannot be page-protected under the standing heap (error
87 locks A, inplace.rs:33-36), so "every COMPATIBILITY-LAYER write through A into a held range is
SOFTWARE-GATED (check the hold ledger, wait for the consuming fence or refuse/fall back, never land
while held)". The residual layer writes named: copy-in for content-bearing maps, copy-out fallback
(heap let go first), fill/scratch (our own upload memory). The per-page refcount (sec 3.5a) governs
B's guard RELEASE.

THE MISSED PATH (concrete sequence): the served unit is the WHOLE registered buffer (ring + pieces
3/4, sec 6 M3, PB-6 whole-buffer granularity). Pieces 3/4 are GPU-writable; if the bus probe admits
them, their copy-back landings are CPU layer writes through A (sec 3.1a: "its landings go through
A and are software-gated + declared"). The ring and 3/4 are CONTIGUOUS in the section, so a 4 KiB
page at the ring/3-4 boundary is SHARED. Sequence:
1. Draw L reads ring chunk C whose last bytes lie on boundary page P. The drain arms hold(C); B's
   page P is RO (refcount 1). C is held to F_L.
2. A copy-back landing for piece 3/4 (NOT held; no draw reads it) targets 3/4's first bytes, which
   lie on the SAME page P. The landing is a CPU write through A.
3. The A gate "checks the hold ledger" for the landing's RANGE (3/4's range). 3/4 is not held, so
   the gate passes. A is writable (error 87 forbids protecting it). The landing writes page P
   through A, overwriting C's held bytes. B's RO guard does not stop an A write (different VA).
4. L executes, reads the landing's bytes instead of V1. Stale read. Prevention did not prevent,
   and it is OUR write (fully knowable).

The design's per-page refcount (sec 3.5a) is keyed on the physical page for B's RELEASE, but the A
gate's CHECK is described as range-based ("a write into a held range"). A write into an unheld
range on a held PAGE is not a write "into a held range", so the gate misses it. The false-share
hazard the count measures (sec 5.3 item 2, false_share_would_fire) is described as a B-guard FAULT
(a neighbour's legal fill hitting a guarded page faults on B); through A there is NO fault (A is
writable), so the same false-share is a silent corruption, not a counted stall.

SMALLEST FIX (I_Lim): the A gate must check PAGE overlap, not exact-range overlap: a layer write
through A into ANY physical page that carries a held chunk must wait for that page's consuming
fences or refuse/fall back, even if the write's exact range is in an unheld neighbour. Consult the
same per-page hold state the refcount uses (sec 3.5a), keyed on the section page offset. State this
in sec 3.1a (the gate is page-granular because protection follows the physical backing, D14's own
principle). Must-fail: contract_pb18_c2_layer_write_through_a_gated MUST include the false-share
case (a landing into an unheld neighbour on a held page is gated); it FAILS under a range-only
check. Add contract_pb18_c2_a_gate_page_granular.

CLASS: I_Lim (a page-granular gate is buildable). NOT H_Lim.

RULING ON ALIAS-GATE COMPLETENESS (the brief asks explicitly): NOT COMPLETE as designed. The
enumeration's STRUCTURE is sound (B page-guarded; A software-gated; third alias fail-closed to
copy; new map/scatter gated before a writable alias stands; GPU writes excluded for the GPU-RO
serve; the section handle not handed to the title). Third-alias DETECTION is at the hooked map
call plus the registry (sec 3.1a / sec 3.9), BEFORE the alias stands, which is the right moment;
the residual U_Lim is an unhooked map variant (the coverage enumeration must establish all map
paths, named). But the A gate's range-granular check misses the false-share layer write (P1-1), so
one knowable OUR-write path is ungated. With the page-granular fix the gate is complete for the
enumerated paths; the enumeration's completeness itself stays U_Lim until every per-alias positive
fires on the road (the design says this, sec 8).

### P1-2. The snapshot-on-expiry escape's "redirect the in-flight draw" is unspecified and unviable for baked-VA bindings; the route-(a) label is misapplied (attack 4)

THE DESIGN CLAIM (D5, sec 3.8(b)): on bound expiry, "SNAPSHOT the chunk's read range to a
flight-private buffer BEFORE releasing the title thread; redirect the in-flight draw to the
snapshot (route (a), PB-18(a): a flight-private snapshot frozen before the submit call returns is
legal); mark the unit REGRESSED; THEN unblock".

TWO PROBLEMS:
1. THE ROUTE-(a) LABEL IS WRONG. PB-18(a) (zero-copy.md:94-97) requires bytes "frozen BEFORE the
   submit call returns". The expiry snapshot is taken AFTER submit (at the 5 s bound), so it does
   NOT meet (a)'s timing. The correct legality argument is different: the guard PREVENTED any write
   up to expiry, so the bytes are still the submit-epoch bytes V1; the snapshot captures V1; the
   draw reading the snapshot reads the same bytes it would have read live. That is correctness by
   PREVENTION, not by route (a)'s frozen-before-submit timing. The design should say this and drop
   the route-(a) citation (a contract-map precision error, not a correctness hole on its own).
2. THE REDIRECT MECHANISM IS UNSPECIFIED AND UNVIABLE FOR BAKED VAs. The reader point covers
   root_view (draw.rs:1379), vertex (2235), index (2276) and descriptor-table slots (host.rs:12916).
   For root/vertex/index bindings the GPU VA is baked into the RECORDED, CLOSED command buffer at
   translation time; it cannot be patched after Close. For a draw already sent/executing, redirect
   is impossible. Only descriptor-table reads (the GPU reads the descriptor from host memory at
   execution) could be redirected by patching the descriptor before execution, and that is a race
   with the GPU. The design names no per-binding-type redirect mechanism.

WHY IT IS P1 NOT P0 (the escape is safe IF the exclusion is complete): the conservative exclusion
(sec 3.8(a): ANY earlier queued title-satisfied wait -> the held unit falls back to COPY) breaks
the named cross-submission cycle (S0-copy-served-with-wait ahead of held S1 -> S1 copy, no hold,
the title thread is not blocked). I verified the exclusion is evaluable at the reader point (we
translate the lists, we know their Wait packets; earlier submissions are already published under
the submission lock, so their waits are known). If (a) is COMPLETE, expiry happens only on a
GENUINE card hang (GX-A16), where the draw never executes (or already executed and read V1 before
the hang); releasing the guard then lets the title write V2, but the hung draw never reads V2, so
there is no stale read and the snapshot/redirect is moot. The escape does NOT trade a freeze for a
correctness hole PROVIDED (a) excludes every hold-induced deadlock. The residual risk is (a)'s
completeness for UNKNOWN deadlock shapes (the satisfying thread is the title's, U_Lim; the
allocator-lock vector is named U_Lim). If (a) has a gap, expiry fires while the draw is queued
(not hung), and releasing without a viable redirect lets the draw read V2: a correctness hole.

SMALLEST FIX (I_Lim/U_Lim): (i) drop the route-(a) label; state the escape's legality as
prevention-held-the-bytes (the snapshot is V1 because the guard prevented every write to expiry).
(ii) Specify the redirect per binding type, OR restrict the escape's release to the case where the
read is provably done or the card is genuinely hung (so no redirect is needed), OR for baked-VA
bindings do NOT release on expiry while the read is outstanding: instead hold the DONE signal
(prevent the title being told done) or fail loud REGRESSED without releasing (a counted violation,
not a silent stale read). (iii) State explicitly that the escape's safety DEPENDS on the
exclusion (a) being complete, and keep (a)'s completeness U_Lim (the satisfying-thread protocol)
as a named pre-admission burden. Must-fail: contract_pb18_hold_expiry_snapshots_not_freezes MUST
include a baked-VA (root/vertex/index) binding whose draw is queued-not-executing at expiry, and
show the release does NOT let it read V2 (either the redirect works for that binding type, or the
guard is not released while the read is outstanding); it FAILS as written because no redirect
mechanism is named for baked VAs.

CLASS: I_Lim (a viable escape is buildable) + U_Lim (the exclusion's completeness for unknown
deadlock shapes). NOT H_Lim.

## P2 FINDINGS

### P2-1. The per-page refcount's RETIRE TRIGGER is unspecified; race-freedom is conditional on GUARDS serialization (attack 3)

Sec 3.5a says ACQUIRE increments the refcount and sets RO at 0->1; RELEASE decrements at the
consuming fence and restores RW only at refcount 0 AND the watch guard no longer wanting RO. The
contract map (PB-9 row) says "the hold-guard changes under GUARDS (watch.rs:3299)" (verified:
static GUARDS at watch.rs:3299 in the baseline; LOCK_ORDER.md's 2581 is a different lineage). But
sec 3.5a does NOT name WHICH thread/site observes the fence completion and calls the decrement,
nor restate that acquire/release/protect are all under GUARDS. The fence completion is observed
via GetCompletedValue (relay-independent); the retire could run on the land thread, the send
thread, or a dedicated retire path. The design names none.

RULING ON RACE-FREEDOM (the brief asks explicitly): RACE-FREE CONDITIONAL on every acquire,
release, refcount change and VirtualProtect being serialized under GUARDS, and the restore
re-checking the watch guard's RO want under the same lock. Under that serialization the
interleavings the brief names are all closed: two chunks arming/retiring on one page are
serialized; a retire racing an arm is serialized; a fence completing between the decrement and
the protect cannot interleave (both under GUARDS); the watch-guard double-restore is prevented by
the re-check under GUARDS (the hold release leaves the watch guard's RO intact,
contract_pb18_c2_hold_release_keeps_watch_guard). The lock ORDER is consistent: GUARDS (holders.rs
order 2) -> the ledger leaf (the A gate reads the leaf WITHOUT GUARDS and waits holding no lock,
sec 3.1a; the fault handler waits holding no lock then takes GUARDS to restore, sec 3.5). No
opposite-order edge is introduced. BUT the design must NAME the retire site and confirm it takes
GUARDS in order; as written the retire trigger is unspecified, so race-freedom is asserted in the
contract map but not established in the mechanism section. Smallest fix: name the retire
thread/site (e.g. the fence-completion observer that already retires flights, PB-7's GPU edge) and
state that the decrement + protect + watch-guard re-check are one GUARDS critical section.
Must-fail: contract_pb18_c2_shared_page_refcount already covers the shared-page release; add a
concurrent arm/retire stress cell (two threads arming and retiring C1/C2 on one page) to establish
the serialization, not just the single-threaded sequence. CLASS: I_Lim/U_Lim (the retire site is
buildable; its lock context must be verified). NOT H_Lim.

### P2-2. Compute/DMA reader sites are NAMED but not verified; the multi-reader must-fail does not cover them (attack 5)

D4/sec 3.4 names FenceObject::Compute/Dma and says "a compute/DMA flight reading C records its OWN
consuming fence ... the reader point for those is their record site (the same drain pattern for
their references); named, the coverage enumeration includes them." No file:line is verified for a
compute/DMA record site, and it is not established that compute/DMA submissions go through the
same host.rs submit/drain (the graphics Host) or a different queue host with a different drain.
The must-fail contract_pb18_ledger_covers_prompt_and_multi_reader covers a prompt-only reader, a
two-host-submission reader, and a prompt+draw reader, but NOT a compute/DMA reader. So the
compute/DMA coverage is asserted, not demonstrated. For the GPU-RO ring a compute/DMA read is
possible (a compute pass reading ring bytes); until the site is verified the ledger could miss it.
Smallest fix: verify the compute/DMA record site in the baseline (or state it is a different host
and name its drain), and add a compute/DMA reader cell to the multi-reader must-fail. CLASS: U_Lim
(the site is unverified). NOT H_Lim. The placed serve's OWN fence (host.fence at publish/late) IS
among the ledger's objects (D2/D4), verified; the prompt gear.fence coverage is code-correct
(send.rs:573-575 CreateFence, 403 Signal, 407 PROMPT_VALUE, 587 prompt_send, 1049-1050 deferred_l0
returns &[] when took; host.rs:7630/7636 l0_prompt_value/completed; shadow.rs:1777-1786 the let-go
waits the prompt fence separately). D4's max-per-object + set-across-objects is sound.

### P2-3. The count arm's "B stays RW" language implies a view B that does not exist in the count arm

Sec 5.2 says "B stays RW (NO protect on B, NO fault, NO wait: WT-A1 KEPT in the count arm)" and
contract_wt1_count_stage_title_store_no_fault_no_wait names "B stays RW". But the count runs on the
PRIVATE substrate (sec 5.2), where there is NO section and NO view B; the pool is the existing
private allocation. "B stays RW" is misleading: there is no B to keep RW. The WT-A1 claim is still
TRUE (the count makes no protection change on the title's memory, private or otherwise), but the
language should say "the title's pool pages stay RW (no guard, no substitution)" rather than name
a B that the count arm does not create. This is precision, not a correctness hole; it matters
because it obscures P0-2 (the reader path assumes a serve shape the count arm does not have).
Smallest fix: reword sec 5.2 / the WT-A1 count test to the private substrate, and cross-reference
the reader-setting fix (P0-2). CLASS: I_Lim (text precision).

## ATTACK-BY-ATTACK SUMMARY

(1) DID THE THREE P0s GET FIXED?
  (a) Reader point: YES, genuinely fixed. D1's drain (host.rs:12093 -> 14153 -> the Step::Refresh
      arm 14253-14263 -> batch.add 15227) DOES execute for the placed serve. Verified:
      defer_refresh (host.rs:13657-13669) pushes Step::Refresh unconditionally (dedup by key, no
      in_place skip); the arm calls batch.add with no in_place filter today (the design ADDS the
      reader recording filtered to in_place()); placed_card (shadow.rs:6222-6233) leaves card
      None, so card_l0_dma (shadow.rs:8383-8387) is None and the L0 copy branch (send.rs:931-942)
      is inert for it, exactly as D1 says. The bindings push Refresh: root_view draw.rs:1379
      (guarded by `srv || gpu % 256 == 0` at 1378; the else at 1384 is fill_scratch, a COPY
      fallback, not a live placed read, so not a coverage miss), vertex 2235, index 2276,
      descriptor via the heap-pass splice host.rs:12916 (take_coming). The ordinal this_submission
      (host.rs:11939) exists before the drain and is threadable into run_deferred (whose signature
      at 14153 does not receive it today, a wiring change the design acknowledges). D1 is SOUND.
  (b) Fence keying: NO, the fix is incomplete (P0-1). The ordinal-at-record / fence-at-publish
      CONCEPT is right (the fence truly is assigned after the drain: 12203/12274/12347, all after
      12093), but the cited resolution site covers only the publish branch, missing the DEFAULT
      late branch and the synchronous branch. The never-submitted/failed-submit release is also
      unnamed.
  (c) Write-once demotion: YES, clean. No remaining text lets write-once license admission.
      Sec 3.5 ("write-once no longer licenses anything ... the guard makes it SAFE; write-once
      makes it FREE"), sec 4 (contract_pb18_c2_write_once_alone_cannot_admit: a retrospective zero
      + coverage + structural argument WITHOUT the guard FAILS admission), sec 6 M5 gate 3
      (write-once alone CANNOT admit), sec 8 (write-once U_Lim, inductive evidence, NEVER the
      admission mechanism). D3 is SOUND. The guard is the (c)(2) mechanism; the prevention
      must-fail (contract_pb18_c2_second_write_prevented_by_title_view_guard) requires an ATTEMPTED
      write (prevented_writes==1), the canary V1, C holds V2 after the fence, a guard-OFF control
      that MUST FAIL, and NOT EXERCISED if no write attempted. Both witnesses present.
(2) ALIAS GATING: NOT COMPLETE (P1-1). The structure is sound and third-alias detection is at the
    hooked map before the alias stands, but the A gate's range-granular check misses a false-share
    layer write through A into an unheld neighbour on a held page. Page-granular fix named.
(3) PER-PAGE REFCOUNT: RACE-FREE CONDITIONAL on GUARDS serialization (P2-1); the retire trigger is
    unspecified. The shared-page release logic (RW only at refcount 0 AND watch guard not wanting
    RO) is correct under the lock; the lock order is acyclic (GUARDS -> ledger leaf; waits hold no
    lock). Name the retire site and add a concurrent arm/retire stress cell.
(4) CROSS-SUBMISSION DEADLOCK: the conservative exclusion (a) breaks the named cycle and is
    evaluable at the reader point; the escape (b) is safe IF (a) is complete (expiry then only on
    genuine hang). The escape's redirect is unspecified/unviable for baked VAs and its route-(a)
    label is misapplied (P1-2). The escape does NOT silently release while a read is outstanding
    PROVIDED (a) is complete; that completeness is U_Lim and must stay a pre-admission burden.
(5) FENCE COVERAGE: prompt gear.fence covered and code-correct; multi-reader max-per-object +
    set-across-objects sound; the placed serve's own host.fence is among the objects. Compute/DMA
    sites named but unverified and untested (P2-2). D4's prompt fix is SOUND; the compute/DMA
    coverage is U_Lim.
(6) RELEASE/RETAKE PATHS: the third release site is correctly a coverage task with the live arm
    REFUSED until found+hooked (sec 3.6/3.9, zero-copy.md:113). The in-place rewrite is PREVENTED
    by the B guard (faults, not bypasses) and caught first by route 2 if on a hooked writer; the
    WT-A1 deviation (fault+wait) is accounted, counted, sign-off, NOT tagged kept (sec 3.5,
    zero-copy.md:213-214). D6 is SOUND modulo the third-site discovery (U_Lim, correctly refused).
(7) THE COUNT: honestly LABELLED pages-dirtied-per-interval with the collapse limitation and the
    private substrate (D15; watch.rs:734 GetWriteWatch with WRITE_WATCH_FLAG_RESET 720, ask_once
    1521 called at host.rs:12002/12004, once() default ON since run 81 at 1512-1515). The
    MEM_WRITE_WATCH-on-section probe (sec 5.3 item 5) is a REAL probe design (create section, map
    view, attempt GetWriteWatch/ResetWriteWatch, compare against a private MEM_WRITE_WATCH
    positive), not an assumption; U_Lim until run. The protect-cost dry run (sec 5.1) is off the
    title path with instrument-live + meter-independence positives and a pre-registered A/A
    spread. BUT the would-fire counter is VACUOUS on the road (P0-2): no reader-setting path works
    in the count arm. The temporal-resolution attack succeeds: the count reads zero while the
    guard could fire often, because the reader is never set, not because write-once holds. The
    positive fires only under cfg(test), not at the road spot.
(8) GATE PRODUCIBILITY: D7 resolves the circular gate 6 (pacing-ONLY sub OFF Arms 1/2, producible
    before C-build via the existing VICTORY_FRAME_THROTTLE; sub-ON Arms 3/4 are C-exercise
    outputs). Every C-build gate is producible by a preceding stage/text (sec 6 gates 1-9).
    HT-GATE-INDEP wired (no favourable probe/pacing arm closes a correctness gate). C-live-
    admission cannot be reached by a favourable exercise arm: gate 7 (picture-correct reference)
    is a CONDITION (both arms RT-flicker-pass + skinning-faces-pass at BOTH spots BEFORE any ms
    delta is admissible; a flashing arm DISQUALIFIED, its ms win NOT credited; the report names
    the failed arm), not a mention. The four correctness gates stay OPEN regardless of performance.
    SOUND.
(9) ECONOMICS: the 174 MiB ~53 ms is QUALIFIED as UNRESOLVED (D8: A/A noise 4.60/9.69/21.90 ms,
    A at m=1 ranged 34-54 ms, meter-independence VACUOUS for that class; GPU-COST statements only,
    direction copy-wins robust for the ring, directional for 174 MiB; never quoted as settled).
    The exp4 copy-back 3.7-3.9 ms is HIDDEN cost, NOT credited (C7/D13; measured on an explicit
    UNIFIED_BACK=0 arm, both arms picture-correct). C-build gate 5 is the NET pre-filter (gross
    CPU share MINUS directional bus cost at the census multiplicity > 0 for an ELIGIBLE unit), NOT
    the gross ms bar; the gross >1.5 ms bar is a COUNT pre-filter with no picture arms (D9). Their
    35->25 stays THEIRS at the beach, a stack delta including unbooked 3/4, to be reproduced on a
    combined baseline with a picture pass, never assumed. SOUND.

## WHAT I COULD NOT BREAK

1. D1's reader point: the drain genuinely executes for the placed serve (verified end to end:
   defer_refresh pushes Step::Refresh unconditionally, the 14253 arm calls batch.add, placed_card
   leaves card None so the L0 copy branch is inert). The fill_scratch fallback (draw.rs:1384) is a
   copy, not a live placed read, so not a coverage miss. The coverage burden is named and the
   must-fail (reader>0 on the placed serve) is well-formed.
2. D3's write-once demotion: no remaining admission text rests on write-once; the guard is the
   (c)(2) mechanism; the prevention must-fail has both witnesses and a NOT-EXERCISED rule.
3. D4's prompt coverage and multi-reader ledger: code-correct (send.rs gear.fence cites verified,
   deferred_l0 exclusion verified, l0_prompt_value/completed verified, the let-go's separate
   prompt-fence wait verified). Max-per-object + set-across-objects is the right structure.
4. The error-87 I_Lim basis: inplace.rs:33-36 (the opened VA range is locked, pages outside free),
   open_section 278-309 (by_view MapViewOfFile 289 + OpenExistingHeapFromAddress 293; by_section
   284; the above-4GiB refusal comment 301-303), private_whole 737-747 (pure VirtualQuery,
   MEM_COMMIT/MEM_PRIVATE/PAGE_READWRITE/region-covers-span, NO owner check). The two-view route's
   premise is MEASURED (MAX-ZEROCOPY0 row 2, 13/13, 200 rounds during a 159 ms dispatch, GPU
   unaffected) and the design carries it correctly. NOT H_Lim.
5. D6's third-release-site refusal and in-place-rewrite prevention: the live arm stays refused
   until the third site is found+hooked with a positive control; the in-place rewrite faults on
   the B guard (prevented, not counted), WT-A1 deviation accounted and sign-off, not tagged kept.
6. D7's gate-6 fix and the gate-dependency structure: every C-build gate producible before the
   build; HT-GATE-INDEP; the picture-correct reference gate wired as a CONDITION into admission
   gate 7 (flashing arm disqualified).
7. D8/D9/D13's economics: 174 MiB UNRESOLVED directional, exp4 hidden cost not credited, NET
   pre-filter not gross bar, their 35->25 THEIRS, the reproduction requirement with a picture pass.
8. D14's alias-enumeration STRUCTURE and third-alias detection moment (hooked map + registry,
   before the alias stands); D15's honest count labelling (pages-dirtied-per-interval, collapse,
   private substrate, real section probe). The per-page refcount's release LOGIC (RW only at
   refcount 0 AND watch guard not wanting RO) and the acyclic lock order (GUARDS -> leaf, waits
   hold no lock).
9. The both-witnesses structure (LEAN-VERIFICATION-LEVELS-1:24-42), the NOT-EXERCISED rule, G-12 NO
   WAIVER, PB-13 the only H_Lim, the three-way C split, the count-first staging CONCEPT (D12/D16).
10. The conservative cross-submission exclusion (sec 3.8(a)): evaluable at the reader point,
    breaks the named S0-ahead-of-S1 cycle, over-refuses safely. The escape's safety conditional on
    it is the right structure (modulo P1-2's redirect precision).

## WHAT I DID NOT CHECK

- No build, no test run, no game, no card measurement (documents only). The MEASURED figures
  (error 87, the 13/13 view-protection, the 200-round dispatch, the probe R_host/R_VRAM, the 174
  MiB noise, the ring prize ~0.3-0.6 ms) are taken from the cited notes/review/board, not
  re-measured.
- guarded_all's exact definition was not located in watch.rs (no match there; it may live in a
  watch/ submodule). P0-2 does not depend on its internals: the count arm makes NO RO protection
  change on the title's pool (B RW / private substrate), so whatever guarded_all queries, the
  pool is not RO-guarded in the count arm and live_pages' guard precondition fails. The reader is
  not set. The cfg(test) bypass (ringbook.rs:570) is verified directly.
- The compute/DMA submit path (whether it shares host.rs submit/drain or a different queue host)
  was not traced; P2-2 names it as unverified rather than asserting a site.
- The title's actual intra-frame ring recycling on the ROAD, the satisfying-thread protocol, the
  allocator-lock vector, the chunk size / false-share rate, the low-VA room, the region-type
  visibility: all U_Lim, the count's job to resolve (the design says so). The P0s stand on the
  code and the frozen contract regardless.
- The contributor's tree was not read; their 35->25 and barpool wiring stay THEIRS/UNVERIFIED.
- The retire thread/site for the per-page refcount (P2-1) was not located; the design names none,
  so race-freedom is ruled conditional on GUARDS rather than established.

## HANDBACK

Note: W\PORT1-REFUTE-3.md (this file). VERDICT BUILD THE COUNT ONLY. Two P0 (D2's fence-resolution
cite covers only the publish branch, missing the DEFAULT late branch host.rs:12274 and the
synchronous branch 12347, so the provisional hold never resolves and give-backs stall 5 s; the
count arm's would-fire counter has no working reader-setting path, ringbook live_pages is
guard-gated and the drain reader point is in_place()-gated, neither satisfied on the private
substrate with B RW, so the road count is vacuous and its positive fires only under cfg(test)).
Two P1 (the A software gate is range-granular and misses a false-share layer write through A into
an unheld neighbour on a held page; the snapshot-on-expiry escape's redirect is unspecified and
unviable for baked-VA bindings and its route-(a) label is misapplied, safe only if the conservative
exclusion is complete). Three P2 (the per-page refcount's retire trigger is unspecified,
race-freedom conditional on GUARDS; compute/DMA reader sites named but unverified and untested; the
count arm's "B stays RW" language names a view that does not exist in the count arm). RULING on
alias-gate completeness: NOT COMPLETE (the false-share A-write path is ungated; page-granular fix
named). RULING on per-page refcount: RACE-FREE CONDITIONAL on GUARDS serialization, retire site
unnamed. The three round-2 P0s ARE answered (D1 reader point sound, D3 demotion clean, D4 prompt
coverage code-correct); the new P0s are in the fixes themselves. P0-2 is a MANDATORY pre-build text
fix for the count itself; P0-1 blocks C-build. Every limit I_Lim/U_Lim except PB-13; nothing
impossible; their numbers stay THEIRS; KEEP ATTEMPTING. Next per CONDUCTOR: answer every P0/P1 in
the design text with a named failing test (step 4), then an independent re-refute of the changed
mechanism, then MAX reads, then the count stage (with a working road reader path). One WORKBOARD
line prefixed PORT1-REFUTE3 (appended ASCII via shell, the legacy-encoding rule). No code, no
cargo, no game, no network writes, no subagents, no worktree edits.
