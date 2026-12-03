# PORT1-RECONCILED-DESIGN-4: the direct-read host pool, REVISION 4 answering PORT1-REFUTE-3 under the REACHABILITY AND VACUOUS-ZERO standard

Design on paper, CONDUCTOR step 4. Documents only: no code, no cargo, no game, no network
writes, no worktree edits, no subagents, nothing pruned. NEW revision (rev4); rev1, rev2 and
rev3 are NOT overwritten. Every P0, P1 and P2 of PORT1-REFUTE-3.md (verdict BUILD THE COUNT
ONLY) is answered IN THE TEXT with a NAMED FAILING TEST. An explicit CORRECTIONS section
(E0-E14) says what changed from rev3 and why; nothing is silently replaced.

Author: design sub-agent (Port 1 revision 4), 2026-12-03. Commissioned by the conductor thread
after PORT1-REFUTE-3 and the user's binding REACHABILITY AND VACUOUS-ZERO ruling.

## THE GOVERNING RULE OF THIS REVISION (the user's binding ruling, 2026-12-03, project standard)

"Every claimed mechanism must demonstrate that it executes on the real configuration for which
the claim is made. Every diagnostic zero must distinguish absence of events from absence of
observation."

Three rounds each fixed the cited defect and re-introduced the same class: a mechanism cited on a
path the configuration under evaluation never takes, or a counter that reads zero regardless of
behaviour. That is the architectural form of a vacuous theorem. Rev4 applies the rule to EVERY
mechanism and EVERY counter, not only to the four findings, through one device used throughout:

THE REACHABILITY RECORD (required for every cited mechanism, sec R): (a) the exact site in
build-l5-pb14 at 8c2ad1e; (b) WHICH configuration reaches it; (c) the DEFAULT of every switch on
that path; (d) a NAMED test that FAILS if the site is unreachable in the default configuration,
plus, where the claim is about the road, a ROAD LINE (a counter the run prints) whose absence or
zero VOIDS the run through the missing-line gate.

THE OBSERVATION RECORD (required for every counter that can read zero, sec R2): what makes it
non-zero ON THE ROAD; the paired "observer armed" counter that separates "no events" from "no
observation"; and a positive control that fires in the DEFAULT COUNT CONFIGURATION (not Live
mode, not a cfg(test) branch), at the same spot.

Applying the device to the inherited text found a FIFTH instance of the class that no refuter
named (E3: the "private write-watched substrate" the count was placed on is NOT the default; the
default 32-bit reservation is shown through VIEWS, VICTORY_LOW_PRIVATE_WATCH defaults 0). It is
corrected here, not carried.

## VERDICT CARRIED AND ORDER

BUILD THE COUNT ONLY, CONDITIONAL ON CORRECTING THE COUNT'S REACHABILITY DEFECT FIRST (the
user's ruling). P0-2 (the working road reader path with a road-exercised positive) is therefore
answered FIRST (sec 2), ahead of P0-1 (sec 3), P1-1 (sec 4), P1-2 (sec 5) and the P2s (sec 6).
The dual-view discovery (error 87 is an allocation-shape I_Lim; view B of the same section is
protectable while the GPU keeps consuming through view A, MAX-ZEROCOPY0 row 2, 13/13, 200 rounds
during a 159 ms dispatch) is INTACT and NOT re-litigated: the findings refute particular
synchronization implementations around it, not the hardware fact or the feasibility of
independent protection.

## CORRECTIONS (what changed from rev3, why; no silent replacement)

E0 (METHOD). Every mechanism section now carries a REACHABILITY RECORD and every counter an
OBSERVATION RECORD (sec R, sec R2). A mechanism without one is not cited. A positive that fires
only under cfg(test), or only in Live mode, does not count as a road positive.

E1 (P0-2, the count's reader). STRUCK: rev3 sec 3.2's "reader recording ... filtered to
shadow.in_place()" AS THE COUNT'S READER (it is retained only as the C-build serve's reader, where
a placed shadow exists), and rev3 sec 5.2's reliance on the book's existing reader
(ringbook.rs:595, set only inside live_pages). VERIFIED this pass: live_pages returns None at
ringbook.rs:565 whenever mode() != Live; the count arm runs the book in CHECK mode (Live is a
behaviour change: "the watch is not asked for it", ringbook.rs:8-10), so in the count arm
live_pages never sets a reader at all, independent of the guard (570, guarded_all =
PROTECTED.all && !ARMING, watch.rs:2979-2984). REPLACED by the ROAD READER PATH (sec 2.1): record
the reader at the drain's Step::Refresh arm (host.rs:14253-14263) for EVERY shadow, NOT filtered
to in_place(), for every booked ring chunk the refreshed range overlaps, page-granular, into the
SAME per-page hold table (HOLDPAGES, sec 2.2) the later mechanism uses.

E2 (P0-2, the count's dirty sources). STRUCK: rev3's single "existing write-watch asking" source.
REPLACED by three sources, each with its own reachability record (sec 2.3): S1 the watch's write
fault handler, which ALREADY calls the book in Check mode (watch.rs:7503-7508 ->
ringbook::note_guard_write, ringbook.rs:540); S2 the one reset-reading GetWriteWatch site
(watch.rs:718-742, kernel_written_in) for the LOW_PRIVATE_WATCH substrate; S3 the ringhook hooks
(writer_after ringhook.rs:296, slow_after 191, take_after 212, give_before 233).

E3 (NEW, found by the method: the count's substrate). STRUCK: rev3 D15 / sec 5.2 "the count runs
on the CURRENT PRIVATE substrate (the existing write-watch asking machinery on the private
write-watched allocations)". VERIFIED: VICTORY_LOW_PRIVATE_WATCH is a launch switch DEFAULT "0"
("views as before", victory-hle/src/modules/xmem/lowprivate.rs:45, 53). In the default config the
title's 32-bit reservation is shown through VIEWS, which GetWriteWatch refuses ("a refused asking
means not write-watched", watch/lowprivate.rs header); the watch then observes those pages by its
RO GUARDS (view_guard default ON, watch.rs:5150-5152). So in the DEFAULT count configuration the
dirty source is S1 (guard faults), NOT write-watch. The write-watch source S2 exists only in a
LOW_PRIVATE_WATCH=1 arm. Both substrates are named arms (sec 2.6), each labelled; neither is
assumed.

E4 (P0-2, the positive). STRUCK: rev3 sec 5.2's "INJECTED REWRITE: in the synthetic/test arm".
REPLACED by the ROAD INJECTOR (sec 2.4): an identity compare-exchange (same value) by a thread of
ours at an aligned word inside a held, observed page, in the DEFAULT count configuration (Check
mode, no cfg(test)), with a ground-truth ledger the detection code never reads. Its own probe
(identity CAS faults on a read-only page and dirties a write-watched page) is a named test.

E5 (P0-1, fence resolution). STRUCK: rev3 D2 / sec 3.3 "AT PUBLISH (host.rs:12199-12222) resolve
ordinal -> fence" as the resolution site. REPLACED: resolution at ALL THREE fence-assignment sites
(12203 publish, 12274 late, 12347 synchronous) with the per-configuration table (sec 3.1), an
immediate release on the synchronous path after its inline wait (12367, FINISHED stored 12405),
an RAII release of still-provisional entries on an aborted submit, and an explicit NON-release on
a synchronous Signal failure (12371) where lists already executed.

E6 (P0-1, the test configuration trap, NEW). Under cfg(test), shadow::relay() is false
(shadow.rs:2692-2699, `map_or(!cfg!(test), ...)`), so host::late() is false (host.rs:4086-4105)
and a unit test of "the default" takes the SYNCHRONOUS path, not the road's late path. Every
fence-path test therefore forces its path explicitly, and a separate test pins the production
route selection (sec 3.4).

E7 (P1-1, the A gate). STRUCK: rev3 sec 3.1a "every layer write through A into a held RANGE".
REPLACED by a PAGE-GRANULAR gate consulting HOLDPAGES (the same table as the B refcount), keyed
on the section page offset; the false-sharing cases are enumerated (sec 4.2).

E8 (P1-2, expiry). STRUCK: rev3 D5(b) / sec 3.8(b) snapshot-on-expiry with "redirect the
in-flight draw to the snapshot (route (a))" for ALL binding types, and the route-(a) label.
REPLACED: NO release while any recorded read of the held page is outstanding, for every binding
type (root, vertex, index baked into the closed list; descriptor slots too); expiry becomes a
diagnosis (genuine hang vs card progressing) with a fail-loud stop on the progressing case
(sec 5). No recovery is claimed.

E9 (P2-1, retire trigger). NAMED: the retire sweeps run at the three FINISHED.store sites
(host.rs:10625 relay landing, 11356 settle, 12405 synchronous) AFTER their locks are let go;
acquire / release / protect / watch-guard re-check form one GUARDS critical section with
HOLDPAGES as a leaf under it (sec 6.1).

E10 (P2-2, compute/DMA). STRUCK: FenceObject::Compute / FenceObject::Dma as title-reader fence
objects. VERIFIED: title queues of every kind are funnelled into the one host submit
(queue.rs:133-171, 381-393, 635-642; "The host picks engines itself", queue.rs:534), so a title
compute or copy submission takes the same drain (12093) and the same host.fence. The remaining
non-host fences are OURS: gear.fence (prompt L0) and the relay copy queue (VICTORY_RELAY_COPY,
default 0, host.rs:4200, 4218-4220). Sec 6.2.

E11 (P2-3, "B stays RW"). STRUCK wording. The count arm has no section and no view B. Replaced
by: "the count adds NO protection change to the title's pool pages; their protection is whatever
the existing watch gives them on the old path" (sec 2.7).

E12 (prompt Signal failure, NEW, found by the method). send.rs:403-405: a failed gear.fence Signal
returns false (the prompt did not take). A Gear reader entry recorded for that prompt is resolved
to DOMINANCE by the same submission's host entry (the prompt list was sent on host.queue ahead of
the main lists, send.rs:587; queue order), never released on its own (sec 3.2).

E13 (count-arm book mode). The count requires VICTORY_RING_BOOK=check explicitly (default unset =
no hooks, ringhook.rs:87-96, 309-312). Without it no chunk is booked and every count reads zero
by absence of observation; the missing-line gate voids such a run (sec 2.5).

E14 (carried rulings, unchanged): count first, NO WT-A1 break in the count arm, the WT-A1
sign-off later and separate on measured cost; no architecture beyond route 1 (two views, guard B)
+ route 2 (cooperative hooked-writer wait, extended to our own A writes); protection follows
PHYSICAL BACKING with a per-page refcount; write-once is a PERFORMANCE HYPOTHESIS licensing
nothing; the count is PAGES-DIRTIED-PER-INTERVAL (a lower bound, collapse stated); MEM_WRITE_WATCH
on section-backed views probed not assumed; the exp4 copy-back ms is HIDDEN cost never credited;
the probe licenses GPU-COST ONLY and the 174 MiB class is UNRESOLVED; M2 compares correctly
rendered work against correctly rendered work, a flashing arm DISQUALIFIED; C-build / C-exercise /
C-live-admission are three separate decisions with every C-build gate producible beforehand and a
NET pre-filter; HT-GATE-INDEP; G-12 no waiver; PB-13 the only H_Lim; the contributor 35->25 stays
THEIRS. Roadmap M1-M5, not expanded. Rev3 sections NOT touched by E0-E13 stand as written in
PORT1-RECONCILED-DESIGN-3.md and are incorporated by reference.

## Baseline, method, sources

CODE BASELINE: build-l5-pb14 at 8c2ad1e1de86b36af82b5caf7e20c96de27917a7 (rev-parse verified
this pass; git status porcelain empty). Every decisive file:line below was re-read in that
worktree by this reviser.

SOURCES (holy-grail rule, per source):
- graphify-code (CLI, docs/graph/src-current): used FIRST for navigation (live_pages: callers
  update_free, callees guarded_all / mode / reader_now / find_holding; split_send: caller
  send_late, callees submit_split / relay_exact / relay_copy / own). That snapshot is a
  different lineage (its line numbers differ, e.g. split_send L4546 vs 4545), so EVERY decisive
  line was then verified by direct read of build-l5-pb14.
- graphify-notes / notes: the load-bearing inputs read directly: PORT1-REFUTE-3, -2, -1,
  PORT1-RECONCILED-DESIGN-3, WRITE-PREVENTION-ROUTES-1, docs/contracts/zero-copy.md (PB-18 at
  79-120, 175, 213-214), docs/contracts/WT.md:19 (WT-A1), CP.md:43/82 (CP-A2), GX.md:30-31
  (GX-A16/A17), docs/anchors/LOCK_ORDER.md (GUARDS listed at watch.rs:2581 in its lineage; the
  baseline's is watch.rs:3299; no proven GUARDS-vs-submission-lock order is recorded there),
  CONDUCTOR.md (the new standard), LEAN-VERIFICATION-LEVELS-1. WORKBOARD.md tail read: newest
  ruling is the 05:1x REACHABILITY AND VACUOUS ZERO line; nothing newer on PORT1.
- Kit (GDKX 10.0.26100.9661): through docs/contracts rule ids only; no kit text reproduced, no
  kit binary run.
- Exa / web: NOT used; every fact is local.

LABELS: KIT, MEASURED, CODE (read at 8c2ad1e), THEIRS, GUESS, SPEC. LIMITS H_Lim / I_Lim / U_Lim;
PB-13 the ONLY H_Lim. Nothing declared impossible. "KEPT (target)" = a design obligation with a
named must-fail, never a verified implementation; nothing here is L5. A must-fail with no
attempted violation is NOT EXERCISED, never a pass.

## R. THE CONFIGURATION / SITE TABLE (every cited mechanism; reachability record)

Switch defaults verified this pass (CODE):
- VICTORY_RELAY unset -> shadow::relay() = !cfg!(test) && !keeps() (shadow.rs:2692-2699): ON in
  production, OFF in unit tests.
- VICTORY_LATE_WAIT unset -> late_stage 3 when relay() (host.rs:4090-4105); VICTORY_GPU_TIMING
  set forces 0. So host::late() is TRUE by default in production, FALSE under cfg(test).
- VICTORY_SUBMIT_SPLIT default "0" (perf.rs:826-837, 1072-1075, choices[0] asserted 2018).
- VICTORY_RELAY_COPY default "0" (host.rs:4200, relay_copy 4218-4220). split_send (4545-4554)
  needs submit_split AND relay_exact AND relay_copy AND send::own AND RELAY_FETCH_COPY==1
  (set 10072 when the relay copy queue exists) AND !upcheck AND !flight AND !tiles. So the split
  path needs AT LEAST two non-default switches (SUBMIT_SPLIT=1, RELAY_COPY=1).
- VICTORY_RING_BOOK unset -> no hooks, Mode Off (ringhook.rs:87-96, 309-312).
- VICTORY_LOW_PRIVATE_WATCH default "0" (xmem/lowprivate.rs:45, 53): pool shown through views.
- VICTORY_VIEW_GUARD default ON (watch.rs:5150-5152). VICTORY_ASK_ONCE default ON
  (watch.rs:1510-1516).
- VICTORY_LOW_L0_DMA default off (shadow.rs:1042-1049); the prompt L0 (VICTORY_L0_PROMPT) rides on
  the L0 serve, so it is off by default (U_Lim: its own default not re-read this pass; the
  reachability test below pins it).
- NEW switches of this design, all launch-only OnceLock, default off = byte-identical:
  VICTORY_HOST_POOL_COUNT (the count), VICTORY_HOST_POOL_COUNT_INJECT=N (the road injector, 0 =
  off), VICTORY_PB18_HOLD (C-build mechanism), VICTORY_HOST_POOL (substitution).

| # | Mechanism | Exact site (CODE) | Configuration that reaches it | Defaults on the path | Unreachability test (fails if not reached by default) + road line |
|---|---|---|---|---|---|
| M-a | Title submission routed LATE | queue.rs:160-165 / 381-386 `late()` -> execute_late -> execute_parts (host.rs:10898-10904) -> send_late (10952) -> submit(.., late=true, .., publish=split_send()) (10960-10963) | DEFAULT production (relay on, LATE_WAIT unset) | relay ON, LATE_WAIT unset, SUBMIT_SPLIT 0 | contract_route_default_is_late_unsplit (evaluates the pure route selector at the production defaults, not at cfg(test)'s relay-off); road line `pb18 resolved late=N` N>0 on the default arm |
| M-b | Fence at LATE site | host.rs:12273-12292 (`*submitted += 1` 12274, ExecuteCommandLists 12286/12290, Signal 12292, fail() on error 12299-12300, return 12330) | M-a (default) and execute_own_marked (11160: late=true, publish=false, the present copy) | as M-a | contract_pb18_hold_resolves_on_late_path_default; road line `resolved late` |
| M-c | Fence at PUBLISH site | host.rs:12199-12243 (`*submitted += 1` 12203, Handoff fence 12220-12222); Signal later on the sender, send_published 11125-11141 (fail() on error) | SPLIT arm only: SUBMIT_SPLIT=1 + RELAY_COPY=1 + the other split_send terms | two non-default switches | contract_pb18_hold_resolves_on_split_publish_path; road line `resolved publish` N>0 on the SPLIT arm, ==0 on the default arm (a non-zero there means the route table is wrong) |
| M-d | Fence at SYNCHRONOUS site | host.rs:12345-12373 (`*submitted += 1` per group 12347, Signal+SetEventOnCompletion 12356-12359, WaitForSingleObject INFINITE 12367, Err warn 12371), FINISHED.store 12405 | execute (host.rs:10876-10881) from queue.rs:171/393/642 and ~20 internal callers (resource.rs, indirect.rs, capture.rs, compose.rs, host.rs:1858/1883/17334-17361), execute_sync_internal (10888-10889, draw.rs:3233, streamline.rs:2531); ALSO every submission under cfg(test) | reached on the default road AND the test default | contract_pb18_hold_released_on_sync_path_after_wait; road line `resolved sync` |
| M-e | Drain (record point) | host.rs:12092-12093 `list.run_deferred(...)` inside submit, BEFORE the branch at 12199; run_deferred 14153; Step::Refresh arm 14253-14263 (no in_place filter, no `taken` skip: the skip at 14174 is Copy/Fill only) | EVERY submit path (M-b, M-c, M-d) | none | contract_count_reader_set_without_guard_or_placed_shadow; road line `count reads_recorded` |
| M-f | Refresh steps exist for ring reads | draw.rs:1378-1379 root_view (else 1384 fill_scratch = a copy, not a live read), 2235 vertex, 2276 index; descriptor slots via the heap pass spliced host.rs:12916; defer_refresh 13657-13669 (dedup per list by key) | any binding whose address shadow::find resolves | none | road line `count reads_recorded / booked_spans`: booked_spans>0 with reads_recorded==0 VOIDS the run (observer unarmed) |
| M-g | Book hooks (booking, give-back, writer, slow path) | ringhook.rs:309-312 install only if VICTORY_RING_BOOK asks; 191, 212, 233, 296 | count arm with RING_BOOK=check | RING_BOOK unset by default = OFF | contract_count_requires_ring_book_check (the count line prints `book OFF` and the run is VOID if hooks absent); road line `booked_spans` > 0 |
| M-h | Dirty source S1: guard write fault -> book | watch.rs:7503-7509 (`if ringbook::on() { note_guard_write(at) }`, BEFORE the handler opens the guard) -> ringbook.rs:540-559 | Check OR Live mode; page under a standing watch guard (PROTECTED and not ARMING) | view_guard ON; LOW_PRIVATE_WATCH 0 (views) | contract_count_s1_fault_reaches_holdpages; road line `observed_by_guard` |
| M-i | Dirty source S2: reset-reading GetWriteWatch | watch.rs:718-742 kernel_written_in (the ONLY GetWriteWatch call, RESET flag 720/735), entered via kernel_written 702-714 | LOW_PRIVATE_WATCH=1 arm only | LOW_PRIVATE_WATCH 0 by default -> NOT reached by default | contract_count_s2_reports_only_on_low_private_arm (asserts S2 count is labelled n/a, not 0, on the default arm); road line `observed_by_watch` (n/a on default arm) |
| M-j | Dirty source S3: hooked writers | ringhook.rs:278-297 writer_after -> ringbook writer_left 422; slow_after 182-193 -> allocator_state 371; take_after 208-213 -> chunk_taken 298 | RING_BOOK=check | as M-g | contract_count_s3_hooked_write_classified; road line `writer_calls` > 0 |
| M-k | FINISHED ordinal (the "unfinished" test) | host.rs:10625 (relay landing), 11356 (settle), 12405 (sync); finished_now ringbook.rs:228-234 | every path | relay ON -> 10625 is the default late retire | contract_holdpages_retire_runs_at_each_finished_site |
| M-l | Prompt gear.fence | send.rs:567-587 prompt_send on host.queue, Signal 403 (failure 403-405 returns false), PROMPT_VALUE 407 | L0 serve + prompt switch | off by default | contract_pb18_prompt_entry_dominated_on_signal_failure; road line `gear entries` (n/a when prompt off) |

Every row above has a test that FAILS if its site is unreachable under the configuration the claim
names, and every road claim has a line the missing-line gate requires. A row whose road line is
"n/a" on the default arm is printed as n/a (absence of observation), never as 0.

## R2. THE OBSERVATION TABLE (every counter that can read zero)

| Counter | Non-zero on the road when | "Observer armed" pair (separates no-events from no-observation) | Road positive in the DEFAULT count config |
|---|---|---|---|
| reads_recorded | a submission refreshes a range overlapping a booked chunk | booked_spans (M-g), writer_calls | the title's own draws (a road run with booked_spans>0 and reads_recorded==0 is VOID) |
| would_fire_unhooked (class ii, S1/S2) | a non-hooked write lands on a held, observed page while its reader ordinal > FINISHED | held_pages_observed vs held_pages_blind (per record, sec 2.3) | the ROAD INJECTOR (sec 2.4): detected >= injected_truth |
| would_fire_hooked (class i, S3) | a hooked writer's byte range overlaps an unfinished read span | writer_calls, bytes_told (existing book counters 109-110, 93) | hook liveness only on the road (writer_calls>0); a road injection through title code is U_Lim (sec 2.4) |
| false_share_would_fire | a write on a held page outside every read span of that page | as above per source | the injector's NEIGHBOUR mode (sec 2.4) |
| epoch_violations (existing, ringbook 106, 315-316, 360-361) | a give-back or retake of a chunk whose reader > FINISHED | reads_recorded > 0 (the reader is now set on the road) | injected via the injector's ground truth? NO: a give-back cannot be injected without title code; positive = the synthetic must-fail + reads_recorded>0 (stated as observer-armed, events U_Lim) |
| resolved_{late,publish,sync}, released_aborted, unresolved_expired | per path taken | submissions per route (existing LATE_STATS / SEND_STATS / sync count) | the route table: each arm must show the path its configuration selects |
| a_gate_waits (C-build) | an A write touches a held page | a_writes_seen (every gated write counted, held or not) | contract_pb18_c2_a_gate_page_granular (synthetic) + the C-exercise injected landing |

## 1. WHAT THE COUNT IS FOR (unchanged in purpose)

The count (M1) measures, without breaking WT-A1, (a) the protect-call cost off the title path
(rev3 sec 5.1, carried unchanged) and (b) how often route 1's guard WOULD fire, as
PAGES-DIRTIED-PER-INTERVAL (a lower bound; multiple writes to one page within one observation
interval collapse to one). Rev3's (b) was structurally blind (P0-2). Sec 2 replaces it.

## 2. P0-2 FIRST: THE WORKING ROAD READER PATH AND ITS ROAD POSITIVE (the gating item)

### 2.1 The reader point for the count (R1)

SITE: host.rs:14253-14263, the Step::Refresh arm of run_deferred, which today calls
`batch.add(shadow, *address, *len)` for EVERY shadow. The count adds, before `continue`:
`if count_on() { ringbook::record_read(*address, *address + *len, ordinal) }`, NO in_place()
filter. `ordinal` = this_submission (host.rs:11939, STARTED.fetch_add + 1, in scope in submit
before the drain at 12093), threaded into run_deferred (signature change at 14153; today it does
not receive it).

ringbook::record_read (NEW): for every booked chunk OVERLAPPING [from, to) (per-chunk walk with
find_at, NOT find_holding, which demands the whole range in one chunk, ringbook.rs:290-293), and
for every 4 KiB page of the overlap: (i) set chunk.reader = max(chunk.reader, ordinal) and keep
chunk.prev_reader (the previous distinct ordinal) so a check made later in the same submission
judges against the EARLIER reader, not the one just written; (ii) insert a read span
{ordinal, byte_from, byte_to, fence: Provisional} into HOLDPAGES[page] (sec 2.2); (iii) classify
the page OBSERVED or BLIND at this moment (sec 2.3) and count held_pages_observed /
held_pages_blind.

WHY IT REACHES THE ROAD (reachability record): (a) host.rs:14253; (b) every submit path, because
the drain 12093 precedes the publish/late/sync branch 12199/12273/12345; (c) no switch on the
path other than the new VICTORY_HOST_POOL_COUNT (default 0) and VICTORY_RING_BOOK=check (so that
chunks are booked); (d) contract_count_reader_set_without_guard_or_placed_shadow: Mode::Check,
no watch guard standing on the range, no shadow in_place(), a non-placed shadow over a booked
chunk refreshed by a submission -> the chunk's reader MUST equal that ordinal and HOLDPAGES MUST
hold the span; FAILS under rev3 (reader set only in live_pages at ringbook.rs:595, unreachable in
Check mode at 565; the drain reader filtered to in_place()). This test contains no cfg(test)
branch in the code under test (sec 2.5).

WHY NOT the rev3 alternatives: a count-only live_pages variant still runs inside update_free
(shadow.rs:7882-7897), which is skipped for NOT_WATCHED shadows (7883) and for in-place shadows
(no asking, host.rs:6245-6246/6267): it would re-create the blindness for any ring range served
in place or unwatched. The drain runs for ALL shadows regardless of serve route.

### 2.2 HOLDPAGES: one per-page hold table for the count, the guard and the A gate

A leaf-locked table keyed by PHYSICAL page identity: in the count arm (no section) the key is the
title VA page (the pool is one mapping per page on the old path; a VA aliasing check is the
census's job, PB-2); in the C-build shape the key is the SECTION PAGE OFFSET (D14: protection
follows the backing; view A and view B resolve to one key). Entry: Vec<ReadSpan {ordinal,
byte_from, byte_to, fence: Provisional | Armed{object, value} | Retired}>, plus observed/blind and
pre_dirty bits. The COUNT populates and retires it exactly as the mechanism will, but issues NO
VirtualProtect and blocks NOTHING. This is deliberate: the count exercises the SAME table and the
SAME resolution/retire sites the mechanism will use, so a resolution or retire site that is not
reached shows up in the count's road lines (unresolved_expired, sec 3) BEFORE the mechanism is
built. That is how this revision breaks the pattern: the count is also the reachability witness
for the mechanism's bookkeeping.

### 2.3 The dirty sources and what makes the counter non-zero on the road

"Would fire" for a page P at event time t := HOLDPAGES[P] has a span with ordinal > finished_now()
(ringbook.rs:228-234, FINISHED, which advances at the retire sites M-k). Using FINISHED (not
GetCompletedValue) is deliberate: it is exactly when the mechanism as specified (retire at the
FINISHED.store sites, sec 6.1) would still hold P, so the count measures the mechanism's own
behaviour, including its retire lag. Labelled: a write after the GPU finished but before the
landing advanced FINISHED is counted (it WOULD fault under the specified retire).

S1 (DEFAULT substrate: views + watch guards). Site watch.rs:7503-7508: on a write fault, BEFORE
the handler opens the guard, `if ringbook::on() { ringbook::note_guard_write(at) }`. Check mode
satisfies on(). note_guard_write (ringbook.rs:540) is extended: look up HOLDPAGES[page(at)];
if a span is unfinished -> would_fire_unhooked += 1, split into byte-hit (at inside a read span)
and false_share (at on the page, outside every read span). OBSERVED iff the page was under a
standing watch guard at record (guarded_all(page, page+4096): PROTECTED.all && !ARMING,
watch.rs:2979-2984). A page not standing guarded at record (opened by an earlier write and not
yet re-armed, or never watched: NOT_WATCHED or in-place shadows) is BLIND for that hold. LIMIT:
one fault per page per arming; later writes until the watch re-arms collapse (the D15 label holds
with "per arming interval").

S2 (LOW_PRIVATE_WATCH=1 arm only). Site watch.rs:718-742, the single GetWriteWatch call with
RESET. After a successful call, the returned pages are intersected with HOLDPAGES (unfinished
span -> would_fire_unhooked). OBSERVED iff the page lies in a write-watched run
(watch::lowprivate::touches). PRE-DIRT: a held page that this submission did not ask (so its last
reset may predate the hold) is queried at record with a NON-resetting GetWriteWatch (flag 0, which
does not disturb the existing machinery's bits); if already dirty it is marked pre_dirty and its
next S2 report is counted BLIND, not would-fire. SPEC + U_Lim: flag-0 GetWriteWatch semantics on
these runs is probed by contract_count_s2_nonreset_query_does_not_clear (a known write stays
reported to the next RESET ask).

S3 (hooked writers, any substrate). writer_left (ringbook.rs:422), observe_top (395, via
allocator_state 371 and tell 487), chunk_taken (298). Each reports a BYTE range: overlap with an
unfinished read span -> would_fire_hooked (route 2's cooperative-wait estimate); same page but no
byte overlap -> false_share_hooked. Note (CODE, ringbook.rs:395-416): observe_top reports the NEW
bytes [top, old_top) a bump allocation moved over; these never overlap bytes already read, so
in-chunk allocation after a draw reads earlier bytes of the same chunk lands in false_share, not
in would_fire: the count therefore measures the within-chunk false-share the guard would suffer.

WHAT MAKES IT NON-ZERO ON THE ROAD: a title write, hooked or not, to a page holding bytes a
not-yet-finished submission read, on an observed page. WHAT A ZERO MEANS: only with
held_pages_observed > 0 AND the injector's detected >= injected_truth on the same run is a zero
"no events on observed pages"; held_pages_blind is reported beside it as the unobserved share,
never folded into the zero.

### 2.4 The ROAD positive control (default count configuration, no Live mode, no test branch)

VICTORY_HOST_POOL_COUNT_INJECT=N (launch, default 0; meaningful only with the count on). Every
Nth submission, on the submitting thread right after submit returns (the reading submission was
just sent, so its ordinal is almost surely > FINISHED):
1. pick one HOLDPAGES page P recorded by THIS ordinal that is OBSERVED, and an 8-byte-aligned word
   W inside one of its read spans (NEIGHBOUR mode: a word on P outside every read span, for the
   false-share positive);
2. perform an IDENTITY write through the title's VA: AtomicU64::compare_exchange(v, v) where v
   was just loaded. Bytes are unchanged (on success the same value is stored; on failure, a
   locked compare-exchange writes back the current value, so a concurrent title store is never
   clobbered: SPEC, the x86 locked-RMW rule, probed below). It is a write access: it faults on a
   watch guard (S1) and sets the write-watch bit (S2);
3. AFTER the store, re-read finished_now(); only if the ordinal is still unfinished, append
   (P, ordinal, mode) to INJECTED_TRUTH, a ledger the detection code never reads.
The run's count line reports injected_truth, detected (would_fire_unhooked events on injected
pages within that hold), and missed = injected_truth - detected. PASS: missed == 0 and
injected_truth > 0. injected_truth == 0 (no observed held page found) is NOT EXERCISED: the run
is VOID as a positive, and that itself is reported as "observer coverage zero" (held_pages_blind
dominates), not as a clean count.

This is the DEFAULT count configuration: Mode::Check, VICTORY_LOW_PRIVATE_WATCH unset, no Live
mode, no cfg(test), no substitution. The injector adds one identity store per N submissions by a
thread of ours (WT-A1 is about TITLE threads; no title thread faults or waits that would not on
the old path), and its cost (a guard fault on our thread, one page re-copied) is counted. The
injector arm is a SEPARATE diagnostic arm from the measured count arm (the injector perturbs
timing slightly); the measured arm runs with INJECT=0 and reports held_pages_observed/blind with
the injected arm's missed==0 as its instrument-live evidence AT THE SAME SPOT (shop, road).

Class (i) (hooked) has NO road injection: driving a hooked title writer from our thread would
call title code. Its road evidence is hook liveness (writer_calls, bytes_told > 0) plus the
synthetic must-fail; a class-(i) zero is reported as "no hooked overlap observed, hooks live",
with the road injection U_Lim.

Probe: contract_count_identity_cas_is_a_write: an identity compare-exchange on a PAGE_READONLY
page MUST raise a write access violation; on a MEM_WRITE_WATCH page it MUST be reported by
GetWriteWatch; and with a concurrent writer storing w2 between load and CAS the word MUST end as
w2 (no clobber). FAILS if any of the three does not hold (then the injector is invalid and the
road positive must be redesigned before the count is built).

### 2.5 The must-fails for P0-2 (the user's acceptance condition 2)

- contract_count_reader_set_without_guard_or_placed_shadow (sec 2.1).
- contract_pb18_c2_would_fire_counter_sees_injected_rewrite, NOW in two forms: (a) unit form:
  Mode::Check, a non-placed unguarded-by-hold shadow over a booked chunk, a standing WATCH guard
  on the page (the real watch arming, not ringbook.rs:570's cfg(test) bypass), an identity write
  from a second thread while the reader is unfinished -> would_fire_unhooked == 1; FAILS under
  rev3 (no reader in Check mode). (b) ROAD form: the injector arm on the default config:
  missed == 0 and injected_truth > 0, else FAIL (missed > 0) or NOT EXERCISED (truth 0).
- contract_count_detection_has_no_test_branch: a source check over ringbook.rs's new functions,
  the HOLDPAGES module and the watch.rs/host.rs count hooks: NO cfg(test) / cfg!(test) / the
  test_reader / test_finished overrides (ringbook.rs:220-233) on the detection path. FAILS if
  detection depends on a test-only branch. (Unit tests drive STARTED/FINISHED through the real
  submissions() pair, not the overrides.)
- contract_count_zero_requires_observer_armed: the count line formatter MUST print
  "VOID (observer unarmed)" when booked_spans == 0, or reads_recorded == 0, or
  held_pages_observed == 0, or the injector arm's injected_truth == 0; it FAILS if it can print
  would_fire=0 in any of those states.
- contract_count_requires_ring_book_check (M-g).
- Missing-line gate for the count runs: the first 60 s must show the count line with
  booked_spans>0, reads_recorded>0, held_pages_observed>0, resolved_late>0 (default arm); else
  STOP-RUN, void.

### 2.6 Count arms (all Mode::Check, no Live, no substitution)
- COUNT-DEFAULT: VICTORY_HOST_POOL_COUNT=1, VICTORY_RING_BOOK=check, everything else default
  (views substrate, S1+S3). Measured arm INJECT=0; positive arm INJECT=N.
- COUNT-LOWPRIVATE: as above + VICTORY_LOW_PRIVATE_WATCH=1 (S2+S3, and S1 for any page the
  fallback guards). Labelled LOW-PRIVATE-SUBSTRATE estimates. Its baseline for any timing
  comparison is LOW_PRIVATE_WATCH=1 with the count off (the substrate switch is not the count).
- COUNT-SPLIT (for P0-1 resolution only): COUNT-DEFAULT + SUBMIT_SPLIT=1 + RELAY_COPY=1 (and the
  other split_send terms at their defaults where they already hold); its purpose is the
  resolved_publish line (sec 3), not a would-fire figure.
Every figure is labelled with its arm and substrate; none is a section-shape fault prediction
(the section-shape write-watch probe, rev3 sec 5.3 item 5, stays U_Lim and separate).

### 2.7 WT-A1 in the count arm (P2-3 wording)
The count adds NO protection change to the title's pool pages and NO wait on any title thread;
their protection and the watch's faults are exactly the old path's (the watch guards views on
the old path too). There is no view B in the count arm. The injector's identity store is ours.
Must-fail contract_wt1_count_stage_title_store_no_fault_no_wait, reworded: with the count ON vs
OFF, a title-thread store to a page held in HOLDPAGES produces the SAME fault/no-fault outcome as
the old path and never waits on a fence; FAILS if the count adds a protect or a wait.

## 3. P0-1: FENCE RESOLUTION AT EVERY SITE (the user's acceptance condition 1)

### 3.1 Which site each real configuration takes (verified)

| Configuration | late() | split_send() | Path into submit | Fence assigned | Signal | Resolution / release |
|---|---|---|---|---|---|---|
| DEFAULT production (relay ON, LATE_WAIT unset, SUBMIT_SPLIT 0) title queue submissions | true | false | queue.rs:160-165/381-386 -> execute_late -> execute_parts -> send_late 10960-10963: submit(late=true, publish=false) | 12274 | 12292 inline; error -> fail() diverges 12299-12300 | RESOLVE at 12274 (value = *submitted) BEFORE ExecuteCommandLists 12286; retire at FINISHED 10625 / 11356 |
| DEFAULT, present copy | n/a | n/a | execute_own_marked 11160: submit(late=true, publish=false) | 12274 | 12292 | as above |
| DEFAULT, synchronous callers (queue.rs:171/393/642 when not late or first lists; ~20 internal execute / execute_sync_internal callers) | any | any | submit(late=false, publish=false) | 12347 per group | 12356-12359; Err -> warn 12371, no wait | RESOLVE at 12347 to the LAST group's value (queue order); RELEASE immediately after the wait loop at 12405 (FINISHED = this_submission); on Err: NOT released (lists executed), stays Armed at that value, which completes when ANY later host.fence signal completes (values strictly increase under the submission lock), counted hold_signal_failed |
| SPLIT (SUBMIT_SPLIT=1, RELAY_COPY=1, relay copy queue made, send::own, !upcheck/flight/tiles) | true | true | send_late with apart=true: submit(late=true, publish=true) | 12203 | later, sender thread send_published 11134; error -> fail() 11140-11141 | RESOLVE at 12203 (value known, not yet signalled; the hold waits for completion, so the gap to the sender's Signal is covered) |
| UNIT TESTS (cfg(test): relay OFF -> late OFF) | false | false | synchronous | 12347 | inline | the test default is NOT the road default (E6); every test forces its path |
| Aborted submit (panic/unwind between the drain 12093 and a fence site) | any | any | n/a | none | none | RAII ProvisionalGuard created at the drain, disarmed at the resolution point; its Drop RELEASES this ordinal's still-Provisional spans immediately (no list of this submission was executed: in submit the title lists reach ExecuteCommandLists only at 12286/12290, 12351/12353, or in send_published), counted released_aborted |

VERIFIED: no `return` lies between the drain (12093) and the three fence sites inside submit
(grep of returns 11751-12243: none before 12243); fail() (host.rs:1329) is `-> !` and ends the
process, so a publish/late Signal failure cannot leave a hold to stall on. U_Lim (named, tested):
whether a prelude list executed earlier inside submit (the prelude sends near host.rs:11656 /
11097) reads a held page; contract_pb18_prelude_reads_recorded covers it by recording any
prelude Refresh at the same drain.

### 3.2 Resolution, per fence object
- Host entries: resolved at the site the path takes (table above). The resolver is ONE function
  `holdpages::resolve(ordinal, FenceObject::Host, value)` called at 12203, 12274 and 12347 (after
  the increment, under the submission lock, before any ExecuteCommandLists of that path).
- Gear entries (prompt L0, off by default): resolved at prompt_send with the value signalled at
  send.rs:403/407. On the Signal failure path (403-405, returns false) the entry is resolved to
  DOMINANCE: it completes when the SAME submission's Host entry completes (the prompt list went on
  host.queue ahead of the main lists, send.rs:587), never released on its own (E12).
- No Compute/Dma objects for title readers (E10, sec 6.2).

### 3.3 The waiters
give_before (ringhook.rs:221-237, C-build), the B guard fault handler, and the A gate (sec 4)
wait until every span on the page is Armed AND complete (GetCompletedValue >= value on its own
object) or Retired. A Provisional span is waited on, never skipped. Bounded by the expiry
diagnosis (sec 5), which is now reachable only by a genuine hang or an exclusion gap, not by an
unresolved default path.

### 3.4 Must-fails for P0-1
- contract_route_default_is_late_unsplit: the route selector evaluated at the PRODUCTION defaults
  (relay on, LATE_WAIT unset, SUBMIT_SPLIT 0) returns Late-unsplit; at SUBMIT_SPLIT=1 + RELAY_COPY=1
  (+ copy queue) returns Late-split; with relay off returns Sync. FAILS if the selection the
  design keys resolution on differs from host.rs:4086-4105 / 4545-4554 / 10960. (Implemented on a
  pure function extracted from those predicates so cfg(test)'s relay-off does not decide it.)
- contract_pb18_hold_resolves_on_late_path_default: forced late=true, publish=false: the span is
  Armed with the 12274 value before ExecuteCommandLists, a give-back waits, completes when that
  value completes. FAILS under rev3 (resolution only at 12203: the span stays Provisional and the
  wait reaches expiry).
- contract_pb18_hold_resolves_on_split_publish_path: forced publish=true with a slowed sender
  (SENDER_SLOW_MS, host.rs:11064): the span is Armed with the Handoff value at 12203 and a
  give-back waits across the sender's delay until completion. FAILS if resolved at Signal time or
  not at all.
- contract_pb18_hold_released_on_sync_path_after_wait: forced synchronous: the span is released
  before submit returns (after 12367/12405); a give-back right after submit does not wait. FAILS
  if it waits to expiry or is released before the wait.
- contract_pb18_hold_sync_signal_failure_not_released_early: inject a Signal error at 12356-12359:
  the span is NOT released; it completes when a later submission's value completes. FAILS if
  released at the error (the executed lists may still read).
- contract_pb18_hold_released_on_failed_submit: unwind injected between the drain and the fence
  site: the ProvisionalGuard releases the span; a give-back proceeds at once; released_aborted==1.
  FAILS if the span stays Provisional (5 s stall).
- contract_pb18_hold_armed_on_ordinal_not_unassigned_fence (carried, now run on ALL THREE paths):
  a give-back injected between record and resolution is blocked by the Provisional span.
- ROAD (acceptance condition 1): COUNT-DEFAULT shows resolved_late>0, resolved_publish==0,
  unresolved_expired==0; COUNT-SPLIT shows resolved_publish>0, unresolved_expired==0; both show
  resolved_sync>0 when internal uploads ran. A non-zero unresolved_expired on either arm FAILS the
  count's own bookkeeping before any mechanism is built.

## 4. P1-1: THE PAGE-GRANULAR A GATE (the user's acceptance condition 3)

### 4.1 The rule
"If two rooms share a movable wall, neither room can independently authorize moving it."
Every layer write through view A (and, in the count arm, every OUR write the hold would govern)
computes the SET OF PHYSICAL PAGES its byte range touches and consults HOLDPAGES for each: if ANY
touched page carries an unfinished span (Provisional or Armed-incomplete), the write waits for
every span on every touched page (holding no lock, PB-9) or refuses and falls back (REGRESSED),
even when the write's own bytes lie entirely in an unheld neighbour. The B guard and the A gate
read the SAME HOLDPAGES entry, keyed on the section page offset, so the two entrances obey one
authority. The GPU entrance is closed separately: the served unit is GPU-RO (no GPU store,
PB-13/MEM-A29); a GPU-writable piece (3/4) is on the copy route and its landings are layer writes
through A, hence gated here (the "maintenance staff" path).

### 4.2 Enumerated false-sharing cases (each must pass the gate)
1. Chunk | chunk: CHUNK_SIZE (title global ringhook.rs:37) not a multiple of 4096 or a chunk
   base not page-aligned: two ring chunks share a boundary page; a write to the unheld one waits.
2. Chunk tail record: CHUNK_TAIL 0x18 (ringhook.rs:39) at the end of each chunk, written by the
   pool, may share a page with the next chunk's held bytes or its own held bytes.
3. Ring | piece 3: the ring's end (RING_START + RING_LEN, runtime globals 35-36) not on a page
   boundary inside the registered buffer: a piece-3 landing shares the ring's last page.
4. Piece 3 | piece 4 and piece 4 | the registered buffer's end.
5. Within a chunk: a bump allocation's new bytes [top, old_top) (ringbook.rs:395-416) on the page
   holding bytes an unfinished draw reads (title write via B: guard faults; our copy-in via A:
   gated).
6. Our own writes through A: the MEM-A14 copy-in for a content-bearing map, a declared landing of
   a GPU-writable piece, a journal or canary write. Fill/scratch go to our own upload memory (not
   the pool) and do not touch HOLDPAGES pages; the copy-out fallback lets the heap go first (A's
   gate moot after release, B's guard governs).
7. Sub-page reads: a refresh range not page-aligned (the drain range is byte-exact, batch.add
   coalesces per shadow, host.rs:15227): the span records bytes, the hold covers the whole page.

### 4.3 Must-fails
- contract_pb18_c2_a_gate_page_granular (ACCEPTANCE 3): chunks C1 and C2 share page P; C1 held by
  an unfinished reader, C2 unheld; a layer write through A to C2's bytes on P MUST wait for C1's
  fence (or refuse); the canary of C1's read shows V1. FAILS under the range check (C2's range is
  unheld, the write lands, C1's reader sees the neighbour's bytes). Control: C1 not held -> the
  write lands at once. No write attempted = NOT EXERCISED.
- contract_pb18_c2_layer_write_through_a_gated (carried) now INCLUDES the ring|piece-3 boundary
  landing (case 3).
- contract_pb18_c2_shared_page_refcount (carried) shares the HOLDPAGES entry with the A gate: a
  test asserts the B release and the A gate read ONE entry (FAILS if two tables can disagree).
- Reachability: the A gate exists only in C-build (VICTORY_HOST_POOL=1 + VICTORY_PB18_HOLD=1,
  default off); in the count arm the same page test is exercised by false_share_would_fire, and
  contract_holdpages_gate_and_count_share_lookup pins that the count's classification and the
  gate call one lookup function.

## 5. P1-2: EXPIRY WITHOUT REDIRECT (the user's acceptance condition 4)

### 5.1 What is struck and why
Root CBV (draw.rs:1377-1382 returns `shadow.gpu(address)` into the root argument), vertex
(2237 BufferLocation = shadow.gpu) and index (2278) bake the GPU VA into the list at translation;
the list is Closed before submit. Nothing can patch them after Close, and for a list already on
the queue nothing can redirect the read. Descriptor slots are read from the descriptor heap at
execution, but patching one races the GPU and no fence orders it. So no binding type has a
redirect mechanism here, and the route-(a) label was wrong in any case (PB-18(a), zero-copy.md:94-
97, requires bytes frozen BEFORE the submit call returns; an expiry snapshot is taken after).
Recovery by snapshot is NOT claimed. The already-recorded addresses REMAIN VALID only in the sense
that view A and its heap are never moved or released while any span is outstanding; their BYTES
are protected only by not releasing.

### 5.2 What expiry does now
RULE: no release of a page while any recorded read of it is outstanding, for every binding type.
The bounded wait (5 s, the let-go precedent shadow.rs:1766) ends in a DIAGNOSIS, not a release:
- GENUINE HANG (host.fence's completed value has not advanced during the bound, and the device
  reports removal or no progress): GX-A16 territory; the title's own fence never signals either;
  the hold keeps holding (no stale read is possible: the draw never executes), counted
  hold_expiry_hang, and the existing device-loss path (fail(), host.rs:1329) owns the outcome.
- CARD PROGRESSING (completed value advanced but not to this span's value): this can only happen
  if the conservative cross-submission exclusion (rev3 sec 3.8(a), carried) has a gap. The hold
  does NOT release; the run STOPS LOUD with a named reason (fail(): "PB18 hold expiry with the card
  progressing: exclusion gap"), the unit is marked REGRESSED in the log, counted
  hold_expiry_progressing. A loud stop is chosen over a silent stale read and over an indefinite
  freeze; it is a diagnostic-arm outcome (C-exercise), never shipped as normal operation.
The expiry is therefore reachable only by a genuine hang if the exclusion is complete; its
completeness (the satisfying-thread protocol, the allocator-lock vector) stays U_Lim and is a
named C-live-admission burden: hold_expiry_progressing == 0 across every C-exercise arm.

NAMED, NOT ADOPTED (needs a user ruling as possibly new architecture): diverting the title's view
B page to a private copy on expiry (unmap/remap of B while the GPU reads via A, which row 2
measured as survivable) would let the title proceed while baked VAs keep reading V1 via A, with a
gated write-back after the fence. It changes PB-1 identity for the page during the diversion and
the region type the title sees; it is not designed here.

### 5.3 Must-fails
- contract_pb18_hold_expiry_never_releases_outstanding_baked_read (ACCEPTANCE 4; REPLACES
  contract_pb18_hold_expiry_snapshots_not_freezes): a vertex (and separately a root CBV and an
  index) binding recorded, list Closed and queued, card paused past the bound: the page MUST stay
  held and the title write MUST NOT land before the fence; the canary reads V1. FAILS under rev3's
  escape (release after the bound, the queued draw reads V2).
- contract_pb18_hold_expiry_fails_loud_when_card_progresses: a test card advances other values
  but not the held one past the bound: the run stops with the named reason; FAILS if it releases or
  waits silently.
- contract_pb18_hold_expiry_on_hang_keeps_holding: completed value frozen: keeps holding, counts
  hold_expiry_hang, releases nothing.
- contract_pb18_hold_excludes_cross_submission_wait (carried).

## 6. P2 ANSWERS

### 6.1 P2-1 The retire trigger and lock order
RETIRE SITES (reachability record): host.rs:10625 (relay landing, the DEFAULT late retire since
relay is on), 11356 (the settle path), 12405 (synchronous). Each, AFTER its existing lock scope
ends (10625/11356 run inside the landing loop; the sweep is called after `line().landed.extend`
returns, holding no lock), calls holdpages::retire_upto(FINISHED). In the count arm the sweep is
bookkeeping only. In the guard arm the sweep takes, in order, lock_vp_all + GUARDS (watch.rs:3299,
the existing order used by came_back 6839-6841), then HOLDPAGES as a LEAF inside it; under that one
critical section it decrements the page refcount, re-checks that the watch guard does not want
the page RO, and only then restores RW. Acquire (at the drain, under the submission lock) takes
GUARDS then HOLDPAGES the same way. The waiters (give_before, B fault, A gate) read HOLDPAGES
briefly, drop it, and wait holding NO lock (PB-9). Edges added: submission lock -> GUARDS (already
present: refresh-time guarding runs under the submission lock), GUARDS -> HOLDPAGES (new, leaf),
submission lock -> HOLDPAGES (leaf). HOLDPAGES never takes another lock. U_Lim: LOCK_ORDER.md
records no proven GUARDS-vs-submission-lock invariant; contract_pb09_holdpages_is_leaf (a
lock-rank debug assertion: acquiring any lock while HOLDPAGES is held panics in tests) and the
concurrent stress cell contract_pb18_c2_shared_page_refcount_concurrent (two threads arming and
retiring C1/C2 on one page 10^5 times; the page is never RW while a span is unfinished) are the
tests. Reachability: contract_holdpages_retire_runs_at_each_finished_site drives each of the three
paths and asserts the sweep ran.

### 6.2 P2-2 Compute / DMA reader sites
VERIFIED: title submissions of every queue kind enter crate::host::host() submit (queue.rs:133-171
submit_cut, 381-393, 635-642; queue.rs:534 "The host picks engines itself"), so a title compute
pass reading ring bytes is recorded at the same drain and resolved on host.fence; no separate
Compute/Dma fence object exists for title readers (E10). Our own other queues: gear.fence (prompt
L0, sec 3.2) and the relay copy queue (RELAY_COPY default 0; it fetches card copies back, U_Lim
whether it ever reads a held host page). Must-fail contract_pb18_ledger_covers_title_compute_queue:
a compute-kind title submission referencing a booked chunk records a span and resolves on the host
path its configuration takes; FAILS if a compute submission bypasses the drain.
contract_pb18_relay_copy_reads_no_held_page: with RELAY_COPY=1, no relay copy source lies in a
HOLDPAGES page (else it must be recorded); NOT EXERCISED on the default arm (switch off), reported
n/a.

### 6.3 P2-3 answered in sec 2.7.

## 7. CONTRACT MAP DELTAS (rev3 sec 1 rows changed; all others carried)

| Rule | Rev4 change | Status | Test |
|---|---|---|---|
| PB-18 (c)(1)/(c)(2) | reader recorded at the drain for every shadow (count) and resolved at the site the path takes; one HOLDPAGES authority for B guard and A gate; no release while outstanding | UNPROVEN (target) | sec 2.5, 3.4, 4.3, 5.3 tests |
| PB-18 "book is an observer until coverage" (zero-copy.md:107-118) | the observer is now ARMED on the road (reads_recorded) and its zeros carry an observed/blind split and a road positive | KEPT (target) | contract_count_zero_requires_observer_armed; road injector |
| PB-18(a) | no longer cited for expiry | KEPT by not claiming it | contract_pb18_hold_expiry_never_releases_outstanding_baked_read |
| PB-9 | HOLDPAGES leaf; GUARDS -> HOLDPAGES; waits hold no lock | KEPT (target) | contract_pb09_holdpages_is_leaf; ..._refcount_concurrent |
| PB-12 | the A gate waits, does not drop; expiry never drops | KEPT (target) | 4.3, 5.3 |
| WT-A1 | count arm adds no protect/wait; injector store is ours | KEPT in the count (target) | contract_wt1_count_stage_title_store_no_fault_no_wait (reworded) |
| GX-A16 | expiry on a genuine hang keeps holding, device-loss path owns it | KEPT | contract_pb18_hold_expiry_on_hang_keeps_holding |
| CP-A2 (SILENT) | unchanged | SILENT | carried |

SILENT rules counted (carried list of rev3 sec 1, plus): (9) NEW the run-stopping fail-loud on a
progressing-card expiry in C-exercise arms (title-visible: the run ends), counted, diagnostic arms
only, sign-off before any arm that could reach it; (10) NEW the injector's identity store into
title memory in the positive arm (bytes unchanged, timing perturbed), diagnostic arm only,
counted. SILENT count: 10 (rev3's 8 + 2).

## 8. M1 (STAGE A, the COUNT) RESTATED WITH ITS REACHABILITY GATES

Switches: VICTORY_HOST_POOL_COUNT=1 + VICTORY_RING_BOOK=check (+ census VICTORY_POOL_COUNT,
VICTORY_PACE_COUNT), arms per sec 2.6. Default off = byte-identical (contract_mc3_off_inert).
Files: ringbook.rs (record_read, prev_reader, note_guard_write extension, classification),
a HOLDPAGES leaf module, host.rs (ordinal into run_deferred 14153; the 14253 hook; resolve at
12203/12274/12347; ProvisionalGuard; retire calls at 10625/11356/12405), watch.rs (the 7507 and
734 intersections), the injector, plus rev3's census files. NO protect, NO block, NO Live mode.
Build-readiness (all text gates, producible now): sec R table complete; sec R2 complete; the
must-fails of sec 2.5 and 3.4 written. Run-validity (missing-line gate): booked_spans>0,
reads_recorded>0, held_pages_observed>0, resolved_late>0, unresolved_expired==0 on COUNT-DEFAULT;
injector arm missed==0 with truth>0. Any missing -> VOID.

M2-M5 unchanged from rev3 sec 6 except: C-build gate 4 (road ladder) now REQUIRES the count's
reachability lines above; the C-build must-fail list replaces contract_pb18_hold_expiry_
snapshots_not_freezes with the three sec 5.3 tests and adds the sec 3.4, 4.3 and 6 tests; C-live-
admission gate 9 reads "hold_expiry_progressing == 0 and hold_over_bound only on genuine hangs"
instead of "the snapshot escape counted".

## 9. WHAT REMAINS U_Lim

- The would-fire RATE on the road (the count's job, now with an armed observer).
- held_pages_blind share on the default views substrate: how much of the ring is under a standing
  watch guard at record. If most held pages are blind, the default arm cannot answer and the
  LOW_PRIVATE arm (or a count-only arming) is needed; reported, not assumed.
- Class (i) road injection (hooked writers) without calling title code.
- Identity-CAS write semantics on our CPU and OS (probe contract_count_identity_cas_is_a_write);
  flag-0 GetWriteWatch semantics (probe in sec 2.3).
- Whether in-submit prelude lists read held pages (contract_pb18_prelude_reads_recorded).
- The relay copy queue as a reader (RELAY_COPY=1 only).
- The GUARDS vs submission-lock order beyond the edges named (no proven invariant in
  LOCK_ORDER.md).
- The cross-submission exclusion's completeness (satisfying thread, allocator lock): expiry with a
  progressing card is now a loud stop, not a release.
- keeps() (shadow.rs:2699) and send::own() defaults, which gate relay() and split_send(): not
  re-read this pass; contract_route_default_is_late_unsplit pins the outcome.
- The prompt L0 switch default (off with LOW_L0_DMA off; pinned by M-l's test).
- Carried from rev3 sec 8: low-VA room for A, chunk size / false-share factor, region-type
  visibility, PB-16 open order, MEM_WRITE_WATCH on section views, the third release site, the
  pieces 3/4 bus cost, the 174 MiB magnitude, the hidden copy-back cost, the road artifact
  attribution, write-once (a performance hypothesis).
Nothing is declared impossible; PB-13 stays the only H_Lim.

## 10. ACCEPTANCE CONDITIONS (round 4) -> where met -> the control

| User condition | Where | Required control |
|---|---|---|
| 1 Fence on the wrong path: exercise default late AND split | sec 3.1-3.4 | contract_pb18_hold_resolves_on_late_path_default + ..._on_split_publish_path + route test; ROAD: COUNT-DEFAULT resolved_late>0, COUNT-SPLIT resolved_publish>0, unresolved_expired==0 on both |
| 2 Vacuous counter: default count config detects an injected conflicting write, no Live, no test branch | sec 2.1-2.5 | road injector arm missed==0, truth>0 on COUNT-DEFAULT (Mode::Check); contract_count_detection_has_no_test_branch; contract_count_zero_requires_observer_armed |
| 3 Alias bypass: two chunks sharing a page, A write respects the PAGE hold | sec 4 | contract_pb18_c2_a_gate_page_granular (+ boundary cases 1-7) |
| 4 Expiry: no recovery claim unless addresses stay valid or can be redirected | sec 5 | contract_pb18_hold_expiry_never_releases_outstanding_baked_read (root, vertex, index); no redirect claimed |

## 11. PER-FINDING CLOSURE TABLE (PORT1-REFUTE-3)

| Finding | Where answered | Named failing test |
|---|---|---|
| P0-2 count would-fire vacuous on the road | E1-E4, E13; sec 2 (drain reader for every shadow host.rs:14253, HOLDPAGES, S1 watch.rs:7507 / S2 734 / S3 hooks, observed/blind split, road injector) | contract_count_reader_set_without_guard_or_placed_shadow; contract_pb18_c2_would_fire_counter_sees_injected_rewrite (unit + ROAD form); contract_count_detection_has_no_test_branch; contract_count_zero_requires_observer_armed; contract_count_identity_cas_is_a_write |
| P0-1 fence resolution only at publish | E5, E6; sec 3 (12203 / 12274 / 12347, sync release after 12367/12405, RAII abort release, sync Signal-failure non-release) | contract_route_default_is_late_unsplit; contract_pb18_hold_resolves_on_late_path_default; ..._on_split_publish_path; contract_pb18_hold_released_on_sync_path_after_wait; contract_pb18_hold_sync_signal_failure_not_released_early; contract_pb18_hold_released_on_failed_submit |
| P1-1 A gate range-granular | E7; sec 4 (page-granular, one HOLDPAGES authority, cases 1-7) | contract_pb18_c2_a_gate_page_granular; contract_pb18_c2_layer_write_through_a_gated (with case 3); contract_holdpages_gate_and_count_share_lookup |
| P1-2 expiry redirect unviable, route-(a) misapplied | E8; sec 5 (no release while outstanding, hang vs progressing diagnosis, loud stop) | contract_pb18_hold_expiry_never_releases_outstanding_baked_read; contract_pb18_hold_expiry_fails_loud_when_card_progresses; contract_pb18_hold_expiry_on_hang_keeps_holding |
| P2-1 retire trigger unnamed | E9; sec 6.1 (10625 / 11356 / 12405, GUARDS -> HOLDPAGES leaf, one critical section) | contract_holdpages_retire_runs_at_each_finished_site; contract_pb09_holdpages_is_leaf; contract_pb18_c2_shared_page_refcount_concurrent |
| P2-2 compute/DMA unverified | E10; sec 6.2 (title queues share the host submit; our own fences named) | contract_pb18_ledger_covers_title_compute_queue; contract_pb18_relay_copy_reads_no_held_page |
| P2-3 "B stays RW" in the count | E11; sec 2.7 | contract_wt1_count_stage_title_store_no_fault_no_wait (reworded) |
| (new, by the method) count substrate is views by default | E3; sec 2.3, 2.6 | contract_count_s2_reports_only_on_low_private_arm; contract_count_s1_fault_reaches_holdpages |
| (new) test default is the sync path | E6 | contract_route_default_is_late_unsplit |
| (new) prompt Signal failure | E12; sec 3.2 | contract_pb18_prompt_entry_dominated_on_signal_failure |

Nothing here is built, run or L5. Every KEPT is a target with its must-fail. Next per CONDUCTOR:
an independent re-refute of THIS revision applying the reachability and vacuous-zero standard
(especially: does every sec R row's test really fail by default, and can any count line print a
zero while its observer pair is unarmed), then MAX reads, then the count.
