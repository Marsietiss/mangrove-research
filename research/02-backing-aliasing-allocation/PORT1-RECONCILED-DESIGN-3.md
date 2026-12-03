# PORT1-RECONCILED-DESIGN-3: the direct-read host pool, REVISION 3 answering PORT1-REFUTE-2 on the write-prevention route

Design on paper, CONDUCTOR step 4. Documents only: no code, no cargo, no game, no network
writes, no worktree edits, no subagents, no background loops, nothing pruned. This is a NEW
revision (rev3); PORT1-RECONCILED-DESIGN-1.md (rev1) and PORT1-RECONCILED-DESIGN-2.md (rev2)
are NOT overwritten. Every P0, P1 and P2 of PORT1-REFUTE-2.md (verdict BUILD THE COUNT ONLY)
is answered IN THE TEXT with a NAMED FAILING TEST. An explicit CORRECTIONS section (D0-D13)
says what changed and why; nothing is silently replaced.

Author: design sub-agent (Port 1 revision 3), 2026-12-03. Commissioned by the conductor thread
after the independent re-refute and the independent Opus write-prevention pass
(WRITE-PREVENTION-ROUTES-1.md). The user's binding decision of 2026-12-03 (COUNT FIRST, THEN
SIGN OFF) governs the staging: the first stage is a COUNT that does NOT break WT-A1; the live
arm that deviates from WT-A1 is NOT designed for admission here, it waits on that count and a
LATER, SEPARATE sign-off.

## CORRECTIONS (what changed from rev2, why; no silent replacement)

D0 (THE NEW BASIS, replaces rev2 sec 4.2 Part 3's "write protection is error-87-blocked, so
write-once is the buildable route"). Error 87 is an I_Lim of the POOL'S ALLOCATION SHAPE, not a
platform limit. When a heap is opened FROM an address, only THAT address range is locked
(inplace.rs:33-36, CODE; the software probe: protect inside the opened part fails, decommit
outside it in the SAME allocation works, MEASURED; MAX-ZEROCOPY0.md row 2: on our 5080, driver
616.56, with the heap on OUR view A of a section, the TITLE's view B of the SAME physical pages
could be protected, guarded, unmapped and remapped, 13/13 steps including 200 rounds during a
159 ms dispatch, GPU unaffected, MEASURED). rev2 substituted the pool with ONE private
allocation that is BOTH the title's address and the heap's opened address, so every chunk was
inside the locked range. Give the card and the title DIFFERENT views of one section and
per-page protection on the title's view is open. The (c)(2) preventer is REBUILT on that route
(WRITE-PREVENTION-ROUTES-1 route 1), with route 2 (a cooperative wait in the hooked writers) in
front of it. WRITE-ONCE IS DEMOTED: it no longer licenses anything; it only explains why the
guard should almost never fire. NOT H_Lim. PB-13 stays the only H_Lim.

D1 (P0-1, the reader point). STRUCK: rev2's reader point host/send.rs:931-942. That site is the
L0 CopyBufferRegion branch (`else if let Some((l0, bias, off)) = shadow.card_l0_dma()`, 935);
card_l0_dma (shadow.rs:8383-8387) returns `self.card.as_ref()?.l0_dma.as_ref()?`, None when card
is None; the proposed serve is placed_card (shadow.rs:6222-6233, "Not a copy", heap None, card
None), so that branch NEVER EXECUTES for it and the ledger never populates. REPLACED with the
placed-serve reference drain verified in code: host.rs:12093 `list.run_deferred(...)` ->
host.rs:14153 `fn run_deferred` -> the `Step::Refresh(shadow, address, len)` arm at
host.rs:14253-14263 -> `batch.add` (host.rs:15227), filtered to `shadow.in_place()`. Every
placed-serve binding pushes a Step::Refresh (root_view draw.rs:1379, vertex draw.rs:2235, index
draw.rs:2276, descriptor-table slots via the heap pass spliced at host.rs:12916), so the drain
runs for the placed serve. The submission ORDINAL `this_submission` (host.rs:11939,
STARTED.fetch_add+1) is in scope in the caller and is threaded into run_deferred. Must-fail:
contract_pb18_22_the_live_route_records_its_reader must FAIL with reader=0 on the PLACED serve
if the ledger is hooked to the L0 copy branch (sec 3.2, sec 4).

D2 (P0-2, the fence keying). STRUCK: rev2's "set hold(C) = the consuming fence F at the
record point, before the submit call returns". F DOES NOT EXIST at record: it is assigned at
PUBLISH (host.rs:12199-12222, `*submitted += 1` at 12203, `Handoff { fence: *submitted }` at
12220-12222), AFTER the record/drain. The book's reader is an ORDINAL (ringbook.rs:219-224
reader_now = host::submissions().0 = STARTED; 228-233 finished_now = .1 = FINISHED), a different
counter. REPLACED with: arm a PROVISIONAL hold keyed on the ORDINAL at the reader point (the
ordinal exists at record); resolve ordinal -> fence at PUBLISH under the submission lock; the
give-back hold and the guard wait on the provisional hold until it resolves AND the fence
completes. A give-back between record and publish is blocked by the provisional hold (no
unprotected gap). Must-fail: contract_pb18_hold_armed_on_ordinal_not_unassigned_fence (a hold
armed on a value that is not yet the consuming fence FAILS; a give-back injected between record
and publish is blocked, sec 3.3).

D3 (P0-3, write-once relabeling). RESOLVED by the demotion (D0). Carried precisely: PB-18(c)(2)
(zero-copy.md:100-106) DOES admit "a proven write-once use of the chunk" as an alternative to
write protection, so a proof route is not per se a relabeling. But the contract demands a
PROSPECTIVE guarantee (zero-copy.md:107-117: admission prospective, the book an observer until
coverage established, canary FAIL while book 0 = gap). rev2's "proof" was an inductive
conjunction (coverage "MEASURED not proven" with 4.8-6.6% expected misses, a SAMPLED canary, a
retrospective zero counter), which is not a prospective guarantee, and its must-fail tested
DETECTION not PREVENTION. The GUARD (route 1) is now the (c)(2) mechanism: it PREVENTS a second
write on every path (hardware page protection on the only VA the title has). Write-once is only
an explanation of why the guard almost never fires. Must-fail:
contract_pb18_c2_write_once_alone_cannot_admit (a retrospective zero + coverage + structural
argument WITHOUT a preventing mechanism FAILS admission);
contract_pb18_c2_second_write_prevented_by_title_view_guard (the prevention witness, sec 4).

D4 (P1-2, ledger fence coverage). STRUCK: rev2's "every flight signals the one host fence" and
"set hold(C) = F" (single fence, overwrite). The prompt L0 list (VICTORY_L0_PROMPT) is sent on
host.queue (send.rs:587 prompt_send) but signals a SEPARATE gear.fence (created send.rs:573-575,
signalled 403, value PROMPT_VALUE 407; exposed host.rs:7630 l0_prompt_value / 7636
l0_prompt_completed), NOT host.fence; and deferred_l0 (send.rs:1049-1050) returns &[] when the
prompt took the run, so a prompt-taken run is NOT recorded at the deferred site. REPLACED with:
the ledger holds a SET of reader entries {ordinal, fence_object (host | gear | compute | dma),
fence_value}; per fence object the MAX value (never overwrite); across objects the hold waits
until EVERY entry completes on its OWN fence. The prompt path is recorded at prompt_send with
gear.fence's value, not excluded. Must-fail: contract_pb18_ledger_covers_prompt_and_multi_reader
(a prompt-only reader, and a chunk read by two submissions, both keep the hold armed until the
LAST reader's fence; FAILS under the deferred-only single-fence ledger, sec 3.4).

D5 (P1-1, cross-submission deadlock + freeze). STRUCK: rev2's "no title-satisfied wait in the
HELD submission" exclusion as sufficient, and "fail loud, KEEP HOLDING, the hold inherits not
creates the hang". The exclusion misses the queue-order case: held S1 queued behind copy-served
S0 whose GX-A17 wait the BLOCKED thread must satisfy -> S0 stalls, F1 never signals, permanent
freeze; keep-holding CREATES it. REPLACED with BOTH: (a) a queue-order-aware conservative
exclusion (if ANY earlier queued submission carries a title-satisfied wait whose satisfying
thread could be the one the hold blocks, the live serve falls back to copy for the held unit;
we know our own lists' Wait packets at the reader point, the satisfying thread is U_Lim so the
exclusion is conservative); AND (b) a snapshot-on-expiry escape (on bound expiry, snapshot the
chunk's read range to a flight-private buffer BEFORE releasing the title thread, redirect the
in-flight draw to the snapshot (route (a)), mark the unit REGRESSED, then unblock; a copy on the
rare expiry, not a freeze). Must-fail: contract_pb18_hold_excludes_cross_submission_wait (the
S0-ahead-of-S1 sequence deadlocks by timeout under the own-submission-only exclusion, FAILS);
contract_pb18_hold_expiry_snapshots_not_freezes (on expiry the title thread unblocks, the draw
reads the snapshot, REGRESSED counted; FAILS if it keeps holding indefinitely, sec 3.8).

D6 (P1-3, third release site + in-place rewrite). rev2 hooked give_before only and COUNTED an
in-place rewrite. REPLACED: (i) EVERY release/retake path is enumerated and hooked (the two
GIVE_BACKS ringhook.rs:32, the third release site the contract names unhooked
zero-copy.md:113, the take paths, the in-place rewrite path); the third site MUST be found and
hooked with a positive control before the hold covers (c)(1). (ii) An in-place rewrite of a
held chunk is now PREVENTED by the title-view guard (route 1), not just counted; route 2's
cooperative wait catches the hooked writers first so only unhooked stores reach the guard.
Must-fail: contract_pb18_c2_in_place_rewrite_of_held_chunk_prevented (a same-hold rewrite via B
faults/waits, the canary reads V1, C holds V2 after the fence; FAILS under the give_before-only
hold); contract_pb18_third_release_site_hooked (an injected give-back via the third site is
reported AND blocked; FAILS while unhooked, sec 3.6/3.9).

D7 (P1-4, C-build gate 6 circular). STRUCK: rev2's four-arm sub-ON pacing A/B as a C-build
PRECONDITION (arms 3/4 need substitution ON = C-build built). REPLACED: C-build gate 6 is the
pacing-ONLY cost/sign-off (sub OFF, Arms 1/2), producible before C-build (VICTORY_FRAME_THROTTLE
is an existing switch). The sub-ON pacing arms (3/4) are C-exercise OUTPUTS. Must-fail:
contract_cbuild_gates_producible_before_build (the gate-dependency check FAILS on a four-arm
sub-ON gate 6, sec 6).

D8 (P2-1, the 174 MiB figure). rev2 cited "~53 ms live bus vs ~3.2 ms copy at m=1" as a settled
MEASURED probe figure. QUALIFIED beside HEAP-PROBE-REVIEW-1: the 174 MiB class's A-vs-B is
UNRESOLVED (per-class A/A noise 4.60/9.69/21.90 ms, resolution 13.8-65.7 ms; A at m=1 ranged
34-54 ms across runs, ~30%; the meter-independence control VACUOUS for that class, noise > the
5 ms delay). The review licenses GPU-COST statements ONLY, nothing about the total critical
path. The net-negative case is DIRECTIONAL (copy wins GPU cost at every swept m>=1, robust for
the ring, directional for 174 MiB); the ~53 ms MAGNITUDE is noisy and the imported-vs-native
equality is not established for 174 MiB; the real-workload multiplicity is unmeasured (the
census). Never quote ~53 ms as settled (sec 0, sec 8).

D9 (P2-2, ms-bar picture conditioning). STRUCK: rev2's "the ms bar conditioned on a picture pass
on both arms". The ms bar is a Stage A COUNT (count-only, byte-identical, no substitution, no
live serve); a count arm has no two picture arms. REPLACED: the ms bar is a GROSS CPU-share
COUNT pre-filter (no picture arms); the M2 picture-correct reference gate binds the
C-exercise/C-live-admission TOTAL A/B (admission gate 7), where both arms render. M2 stays wired
where it belongs (the total A/B), not on the count (sec 6).

D10 (P2-3, hold-ON cell threading). SPECIFIED: the card resume in the intra-frame must-fail's
hold-ON cell runs on a SEPARATE thread / event-driven model, independent of the blocked title
thread (as in reality: the GPU executes independently), so the blocked give_before does not
prevent the resume and the witness is constructible. A one-thread model that hangs the hold-ON
cell is a test artifact, not a mechanism result (sec 4).

D11 (the route-1 shape, new). The pool becomes ONE SEC_COMMIT section; the TITLE's view B stays
at the 32-bit reservation (MapViewOfFile3 with MEM_REPLACE_PLACEHOLDER into the title's
placeholder); OUR view A (the whole section, also below 4 GiB) is opened as the single heap
(OpenExistingHeapFromAddress on A, inplace.rs:289-298); B's chunk pages are READ-ONLY from
record until the consuming fence. This blocks writes on EVERY path, keeps PB-1/PB-2 (identity
becomes literally (section, gen, offset)), PB-6 (view A = one allocation, whole buffer), PB-12
(the write lands after the fence, not lost), G-12/PB-14 (B and A below 4 GiB), and changes no
GPU bus traffic (same physical pages as the private live serve). It breaks WT-A1 ONLY when the
title actually writes a held chunk (fault + wait for the fence): sign-off. Route 2 goes in
front: a cooperative wait in the HOOKED writers, so only UNHOOKED stores ever hit the guard
(sec 3.1, sec 3.5).

D12 (COUNT FIRST, the user's binding decision 2026-12-03). The first stage is a COUNT, NOT a
live arm. It measures (a) the cost of the read-only protect calls on busy title threads and
(b) how often the guard WOULD fire, against the ~0.3-0.6 ms ring prize (RING COUNT run 085042).
The count does NOT break WT-A1: would-be fires are measured through the EXISTING write-watch
machinery WITHOUT actually read-only-ing the title's pages (an overlap counter, observation
only); protect-call cost is measured OFF the title path (our own view A or a scratch
allocation). Each has a positive control (a zero without one proves nothing). The WT-A1
sign-off is a LATER, SEPARATE decision made on that data. No live arm that breaks WT-A1 is
designed for admission here (sec 5).

D13 (carried rulings, unchanged). The exp4 copy-back ms is HIDDEN cost, never credited (measure
deferred work on an explicit UNIFIED_BACK=0 arm, C7). M2 compares CORRECTLY RENDERED work
against CORRECTLY RENDERED work: both arms must pass RT-flicker and skinning BEFORE any ms delta
is admissible; a flashing arm is DISQUALIFIED as a reference. C-build / C-exercise /
C-live-admission are THREE SEPARATE DECISIONS. C-build gates on a NET pre-filter, not the gross
ms bar. HT-GATE-INDEP (no favourable probe or pacing arm closes a correctness gate). G-12 NO
waiver. PB-13 the only H_Lim. The contributor 35->25 stays THEIRS at the beach. The roadmap is
NOT expanded beyond M1-M5 (A count, B registry, C-build, C-exercise, C-live-admission); Stage D
stays descoped research.

D14 (THE USER'S BINDING REQUIREMENT 1, 2026-12-03: PROTECTION FOLLOWS PHYSICAL BACKING, NOT
MERELY VIEW B). A guard on B with A still writable is NOT complete write prevention. EVERY
writable alias of the served physical pages is enumerated and covered or excluded (sec 3.1a):
B (the title's view) page-guarded; A (OUR whole-section view, the heap's opened range) CANNOT be
page-protected while the heap stands (error 87 locks A's range, inplace.rs:33-36), so every
COMPATIBILITY-LAYER write through A into a held range is SOFTWARE-GATED (the route-2 cooperative
wait applied to our own writes: check the hold ledger, wait for the consuming fence or
refuse/fall back, never land while held); any THIRD writable alias (the title maps a pool page
elsewhere) FAILS CLOSED to copy (PB-2/PB-11, the live serve refused for that page/unit); a new
map/scatter that would create a writable alias of held pages is gated (no-op only the identical
mapping, else copy-in waits or refuses+copy-out); GPU writes are EXCLUDED (the served unit is
GPU-RO, no GPU store, PB-13/MEM-A29; a GPU-writable piece stays on the copy route). This is NOT
a new architecture: it is the two-view guard plus the cooperative hooked-writer wait (route 2)
extended to our own layer writes, the sanctioned mechanism completed. PER-PAGE PROTECTION IS A
REFERENCE COUNT over the chunks sharing that page (sec 3.5a): two in-flight chunks sharing a
4 KiB page need OVERLAPPING protection lifetimes; retiring one chunk must NOT make the page
writable while the other is still consumed; the page restores RW only when the LAST consuming
fence completes (hold refcount reaches 0 AND the watch guard no longer wants RO). Must-fail:
contract_pb18_c2_shared_page_refcount (chunk 1 retires while chunk 2 still outstanding on the
same page; the page stays RO; a write to chunk 2's bytes after chunk 1's retirement is still
prevented; FAILS if the page goes RW on chunk 1's retirement);
contract_pb18_c2_layer_write_through_a_gated (an injected layer write through A into a held
chunk waits for the fence or is refused; FAILS if it lands while held);
contract_pb18_c2_writable_alias_enumerated (a third writable alias of a served page admitted to
the live serve FAILS; the enumeration's positive control per alias).

D15 (THE USER'S BINDING REQUIREMENT 2, 2026-12-03: THE COUNT IS AN ESTIMATE, NOT AN EXACT FAULT
PREDICTION). GetWriteWatch reports MODIFIED PAGES SINCE THE LAST RESET, not individual write
attempts (SPEC, the offline mirror memory-management-functions.md: "the addresses [REDACTED: kit text]
[REDACTED: kit text]"; CODE watch.rs:734 GetWriteWatch with WRITE_WATCH_FLAG_RESET 720, so
each asking resets and reports pages dirtied since the last asking). Its documented allocation
mechanism is VirtualAlloc with MEM_WRITE_WATCH (PRIVATE memory; the watch.rs tests allocate
MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH), so it is NOT assumed to transfer to SECTION-BACKED
views. The observational count (sec 5.2) therefore: (i) runs on the CURRENT PRIVATE substrate
(the existing write-watch asking machinery, acceptable per the user) NOT on the unbuilt
section-backed route-1 shape; (ii) LABELS every would-be-fire figure as PAGES-DIRTIED-PER-
INTERVAL, not a fault count; (iii) STATES the sampling interval (the asking cadence: ask_once
per submission/flush, host.rs:12002, reset each ask) and what it CANNOT resolve (multiple writes
to one page within an interval collapse to one; the figure is a LOWER BOUND on write attempts
and an ESTIMATE of the guard fault rate, not a 1:1 fault prediction); (iv) VERIFIES whether
MEM_WRITE_WATCH / GetWriteWatch is available on the section-backed shape BEFORE relying on it
there (a probe, sec 5.3 item 5, U_Lim until measured). The positive controls still apply (an
injected rewrite dirties the page, counted), but the figure is an estimate, labelled honestly.

D16 (THE USER'S STATUS TABLE + VALUED POINTS + ORDER, carried verbatim in intent). STATUS TABLE:
protecting imported memory fails = REPRODUCED on the original mapping; independent alias
protection = DEMONSTRATED on the 5080; per-chunk write prevention = CONCRETE IMPLEMENTATION
CANDIDATE; global pacing requirement = POTENTIALLY AVOIDABLE; additional GPU data movement =
NONE required by the proposed mechanism; PB-18 compliance = STILL OPEN pending implementation
validation; WT-A1 deviation = AWAITING measured cost and sign-off. VALUED POINTS: (a) the
200-round hardware experiment (MAX-ZEROCOPY0 row 2) was NOT just an API-success test: the GPU
CONTINUED CONSUMING the backing while the CPU-side mapping was manipulated (200 protect/unprotect
and unmap/remap rounds during a 159 ms dispatch, result right, device alive) - the load-bearing
fact is the card's read survived the manipulation, not merely that the calls returned success;
(b) demoting write-once from a CORRECTNESS PREMISE to a PERFORMANCE HYPOTHESIS is exactly right:
the mechanism must remain correct when the title does something UNEXPECTED, not because we
expect it never to (the guard prevents regardless of write-once; write-once only predicts the
guard's cost). ORDER: PROCEED WITH REV3 AND COUNT FIRST. NO ADDITIONAL ARCHITECTURE CHANGES
until the measurements arrive. The architecture is FIXED at the two-view guard (route 1) plus
the cooperative hooked-writer wait (route 2); D14's alias gate and per-page refcount are the
sanctioned mechanism COMPLETED (the cooperative wait extended to our own writes, the guard's
release discipline refcounted), NOT a new architecture. The count is designed and labelled
honestly (D15); the WT-A1 sign-off stays SEPARATE (sec 5.5). Everything else in the brief stands.

CARRIED UNCHANGED (the re-refute could not break them, refute-2 "WHAT I COULD NOT BREAK"):
the gate ruling (C0: frame-level sync too coarse per-chunk, zero-copy.md:175-178; gate waits
for LAND and covers non-writer graphics draws, code-correct, but NOT a PB-18(c) preventer);
gate's relay-dependence and MOST=250 ms give-up (C9/C10); the hold's fence-wait
relay-INDEPENDENCE in principle (GetCompletedValue not relay-gated); private_whole a pure
VirtualQuery with no owner check (the second-heap hazard real, Stage B's registry refusal a
correctness fix independent of the live serve); the copy-out keep=false hazard and C4's
unconditional RO window; the registry leaf-lock acyclicity (C5, retire a short leaf take, the
let-go wait outside the leaf, PB-9 acyclic); the both-witnesses structure of the half-1
intra-frame retake test; HT-GATE-INDEP, G-12 NO WAIVER, PB-13 the only H_Lim, their 35->25
THEIRS; the three-way C split concept and the picture-correct reference gate wired into
admission gate 7.

## Baseline, method, sources

CODE BASELINE: build-l5-pb14 at 8c2ad1e1de86b36af82b5caf7e20c96de27917a7 (branch max/l5-pb14).
git status clean (verified this pass). EVERY decisive file:line below was RE-READ in that
worktree by this reviser, not taken from a graph snapshot, from rev2, or from the refute.

SOURCES USED (holy-grail rule, per source):
- graphify-code: USED to locate the symbols (query_graph for placed_card / InPlace / draw
  record / descriptor / reader; get_node candidates). Its snapshot (src-current) is a different
  lineage from the baseline, so it was used for NAVIGATION only; every decisive line number was
  then verified by direct Read/Grep of build-l5-pb14 (the grounded route the brief requires).
  The placed-serve reader point (D1) was found this way: graphify located Shadow::gpu /
  placed_card / the binding sites, then the drain chain host.rs:12093 -> 14153 -> 14253 ->
  15227 was read in the baseline.
- graphify-notes: queried "Port 1 host pool per-chunk hold PB-18 write prevention two-view
  section guard count WT-A1 sign-off"; returned the topic lineage (RING-POOL-HOST-DESIGN-1,
  RING-POOL-HOST-REFUTE-A, POOL-COUNT-REVIEW-1, LEAN-REFUTE-USER-1 F7 "coverage cannot imply
  prevention without a mechanism"). The load-bearing inputs were read directly: PORT1-REFUTE-2,
  PORT1-RECONCILED-DESIGN-2, WRITE-PREVENTION-ROUTES-1, PORT1-REFUTE-1, docs/contracts/
  zero-copy.md (PB-18 read in full, PB-1/2/6/9/12/13/14/16, G-12), WT.md (WT-A1), CP.md (CP-A2),
  GX.md (GX-A16/A17), docs/anchors/LOCK_ORDER.md, LEAN-VERIFICATION-LEVELS-1,
  HEAP-PROBE-REVIEW-1, MAX-ZEROCOPY0.md row 2. WORKBOARD.md tail + grep PORT1/WP-ROUTES,
  MAX-MORNING.md read for newest-wins; grep of MAX-*.md for PORT1-REV3 / DESIGN-3 / COUNT FIRST
  found no newer ruling than the board's WP-ROUTES and PORT1-REFUTE2 lines.
- graphify-kit / kit (GDKX 10.0.26100.9661): consulted THROUGH docs/contracts (rule ids, own
  words). No kit text reproduced; no kit binary run.
- Exa: NOT used. Every fact here is local (our code, the kit-cited contract, the measured
  in-tree probe and its review, the measured 5080 view-protection result). No web fact was
  needed; no network writes made.

LABELS: KIT (console guarantee via a contract rule id), MEASURED (our run/probe, cited), CODE
(read in build-l5-pb14 at 8c2ad1e), THEIRS (reference package / contributor, unverified here),
GUESS. LIMITS: H_Lim / I_Lim / U_Lim per the HARD rule; PB-13 is the ONLY H_Lim. Nothing declared
impossible; a park is a cost/risk verdict (I_Lim). No em dashes, no kit text, no personal
handles, no local user paths (repo-relative code paths, W-relative doc names, worktree ids).

VERIFIED DECISIVE CITES (this reviser re-read each in build-l5-pb14 at 8c2ad1e):
- shadow.rs:6222-6233 placed_card ("Not a copy" 6225-6226, NOT_WATCHED 6229, `place = Some(InPlace
  { heap: None, bias })` 6231, card left None); 6152-6154 `fn gpu(&self, address) = self.gpu +
  (address - self.start)`; 6237-6240 refresh -> list.defer_refresh; 8383-8387 card_l0_dma =
  `self.card.as_ref()?.l0_dma.as_ref()?` (None when card None); 10558 / 11113 the two
  placed_card call sites (buffer path / window path).
- host/send.rs:931 `let direct = deferred_l0(&copy.l0_runs, took[index])`; 935 `else if let
  Some((l0, bias, off)) = shadow.card_l0_dma()`; 942 `list.CopyBufferRegion(&shadow.buffer, a,
  &l0, src, n)` (the L0 COPY branch, inert for placed_card); 1049-1050 deferred_l0 returns &[]
  when took; 573-575 gear.fence CreateFence; 403 `queue.Signal(&gear.fence, value)`; 407
  PROMPT_VALUE.store; 587 prompt_send(&host.device, &host.queue, gear, runs).
- host.rs:104-105 STARTED / FINISHED atomics; 766-767 submissions() = (STARTED, FINISHED);
  11939 `let this_submission = STARTED.fetch_add(1, AcqRel) + 1`; 12093
  `list.run_deferred(&mut batch, &air, ...)`; 12199-12222 publish (`*submitted += 1` 12203,
  `Handoff { number: this_submission, fence: *submitted, ... }` 12220-12230); 14153
  `fn run_deferred(&self, batch, air, taken)`; 14253-14263 `Step::Refresh(shadow, address, len)
  => { ... batch.add(shadow, *address, *len); continue; }`; 15227-15265 `fn add` (coalesces the
  range per shadow key into batch.refreshes); 12916 the heap-pass found ranges spliced as
  Step::Refresh; 6245-6246 / 6267 asking spans retain `!shadow.in_place()` (placed excluded
  from asking, NOT from the drain); 7630 l0_prompt_value / 7636 l0_prompt_completed; 7155-7189
  landed_items / line_mark / wait_landed (relay-gated); 4263 landable.
- draw.rs:1365-1385 root_view (1373 shadow::find, 1377 shadow.gpu, 1379 shadow.refresh(list,
  address, len)); 2217-2240 vertex binding (2235 shadow.refresh, 2237 BufferLocation =
  shadow.gpu); 2258-2283 index binding (2276 shadow.refresh, 2278 shadow.gpu).
- descriptor/host.rs:4323 `shadow::find(address, len).map(|s| s.gpu(address))`; 5174-5208
  make_twinned (5188 shadow::find, 5189 shadow.gpu; descriptor created at heap-write time, its
  per-submission refresh gathered by the heap pass draw.rs:1405 -> host.rs:12916).
- ringbook.rs:219-224 reader_now = host::submissions().0 (STARTED ordinal); 228-233 finished_now
  = .1 (FINISHED ordinal).
- victory-hle/src/ringhook.rs:30-37 SLOW_PATHS [0x4d9f450,0x4e32460], TAKE 0x5c280, GIVE_BACKS
  [0x1f75eb0,0x24749d0], WRITER 0x325b4f0, RING_START 0x75df138, RING_LEN 0x75df1d0, CHUNK_SIZE
  0x75df1cc (the chunk size is a title global, read at runtime); 221-237 give_before (ENTRY
  hook, walks the r8 node chain through NODE_NEXT +0x38, bounded 64, calls
  ringbook::chunk_given_back; does NOT block or modify the call today).
- inplace.rs:33-36 error-87 header (while a heap opened from an address stands, VirtualFree /
  VirtualProtect fail 87 on pages IN the opened part, nor unmap a view in it; pages OUTSIDE the
  opened part free to change); 278-309 open_section (by_view: MapViewOfFile 289 +
  OpenExistingHeapFromAddress 293; by_section: OpenExistingHeapFromFileMapping 284; the
  fallback comment 301-302 "that heap would keep its commit past the process. (A view above 4
  GiB is refused, E_INVALIDARG, as are reserved pages.)"); 737-747 private_whole (pure
  VirtualQuery: MEM_COMMIT, MEM_PRIVATE, PAGE_READWRITE, region covers span; NO owner check).
- watch.rs:3299 static GUARDS: Mutex<Guards>; 5150 fn view_guard; 6767 again_after_change;
  6833 fn came_back (write fault -> lock_vp_all + open(guards) or writable); 12741
  a_page_of_many_views_is_guarded_one_view_at_a_time (test).
- docs/contracts/zero-copy.md:100-106 PB-18(c)(1)/(2) verbatim; 107-117 prospective admission /
  coverage / canary-cross-check; 113 "a third release site not" hooked; 119-120 give-back hold
  SILENT sign-off; 121-138 admission atomic, protect-then-check-then-record; 175-178 frame-level
  too coarse; PB-1/2 (11-17), PB-6 (28-30), PB-9 (40-41), PB-12 (49-51), PB-13 (52-55), PB-14
  (58-61), PB-16 (70-72); WT.md:19 WT-A1 GUARANTEE; GX.md:30 GX-A16 (hang), 31 GX-A17 (list-side
  32-bit wait satisfied by a CPU store, engine polls); CP.md:82 CP-A2 (read moment SILENT).

## 0. The problem, the route, and the prize HONESTLY

THE ROUTE (OP-9, THEIRS demonstrated, CODE-verified insertion points): the title builds its
upload pool once at start, reserves 185 MiB (0xb900000) as a 32-bit graphics placeholder (flags
7 = GRAPHICS(3)|ADDRESS_32BIT(4)), splits it into five pieces, commits each, fills each with
physical-page maps, and registers ring+pieces3/4 as ONE 0xae00000 (174 MiB) GPU buffer at
pool+0xb00000. Our substrate answers that reservation with a placeholder + per-map private runs
or views, so the whole buffer is never ONE allocation, private_whole fails for the whole, and
L0 falls back to one heap on the largest GPU-RO run (the 27 MiB ring). THE SUBSTITUTION (rev3,
D11): never let the five pieces exist; answer the reservation with ONE SEC_COMMIT section of
ours; the TITLE's view B maps at the 32-bit reservation (below 4 GiB for flags 7); OUR view A
(the whole section, below 4 GiB) is opened as ONE card heap; the card reads the ring where the
CPU wrote it (CP-A14 KIT: CPU and GPU share one address space and one copy of graphics memory;
every copy of ours is a layer artefact). The guest's own operations on that block become
contract-preserving no-ops (sec 3.4 of rev2, carried). Module crates/victory-gpu/src/hostpool.rs,
switch VICTORY_HOST_POOL (launch, OnceLock, default off = byte-identical). The owner registry is
a shared leaf module crates/victory-gpu/src/backing.rs co-owned with ALLOC order 1.

THE PRIZE, HONESTLY (carried C7/M2, D8). The contributor's 35 -> 25 ms is THEIRS at the BEACH on
the reference line, a STACK delta not heap-only, including pieces 3/4 served live UNBOOKED and
UNPROVEN. It does NOT transfer by assertion; it must be REPRODUCED on a COMBINED baseline
(sec 8). OUR prize is bounded by:
  the pool's MEASURED CPU share of asking+guard+compare (the count stage, UNMEASURED today)
  MINUS the live bus-read GPU cost (the probe + the bus-probe arm)
  MINUS the per-chunk mechanism's pacing cost (the give-back waits + the guard fault/cooperative
  waits, sec 3)
  AND subject to the PICTURE GOALS (no flashes/flicker regression, skinning faces intact).
The ms bar (> 1.5 ms gross share) is a COUNT PRE-FILTER, not the net decision (D9, sec 6).

THE MEASURED EVIDENCE, WEIGHED (D8 qualification carried):
- HEAP-PROBE (GPU-ONLY, our 5080, MEASURED, HEAP-PROBE-BUILD-1, QUALIFIED by HEAP-PROBE-REVIEW-1):
  copy wins on GPU COST at every swept m>=1 for BOTH classes (robust for the ring, directional
  for 174 MiB). ring-27MiB R_host 0.0218 ns/byte vs R_VRAM 0.0012; m=1 host read ~0.73 ms vs copy
  ~0.49 ms (ring class stable, A/A spread 0.049-0.170 ms). registered-174MiB R_host 0.2275
  ns/byte; m=1 host read ~53 ms vs copy ~3.2 ms is the BUILDER's number, but the 174 MiB class's
  A-vs-B is UNRESOLVED (A/A noise 4.60/9.69/21.90 ms, A at m=1 ranged 34-54 ms, the
  meter-independence control VACUOUS for that class). The ~53 ms MAGNITUDE is NOT settled; the
  DIRECTION (copy wins GPU cost) is. The cheap part is the ring (27 MiB), which PB-6
  whole-buffer eligibility FORBIDS serving alone. The 10x per-byte and the L3-residency
  explanation are GUESS; the synthetic sweep is not the workload; the real per-region
  multiplicity is unmeasured (the census).
- THE LIVE RUN (20261203-032026, published 0.4.5-exp4, user judged the picture good, MEASURED):
  27.3-32.5 fps, 30.7-36.7 ms/frame at 3795-4355 draws; 21.3-25.3 ms PREPARING (copies 10.0-11.0
  ms for 44.2-52.8 MB); 0.1-1.1 ms ON THE GPU; 3.7-3.9 ms copying back. The frame IS
  CPU-copy-bound and the GPU nearly idle, so the CPU removal credit is plausibly LARGE. BUT
  these are INDICATIVE of CPU-boundness, NOT an economic ledger (the user's correction).
- THE USER'S CORRECTION (C7, carried verbatim in intent): the exp4 "copying back 3.7-3.9 ms" is
  a HIDDEN-COST figure (the work is deferred/hidden, its symptom is PICTURE FLASHES), NOT a
  trustworthy copy-back cost; it is NOT credited as a CPU removal credit, and the prize bound /
  ms bar / placement decision must NOT rest on it. The deferred work must be measured on an
  explicit UNIFIED_BACK=0 arm (sec 6, the HIDDEN-COST arm), both arms picture-correct (M2).

THE TENSION (honest, carried): the mandated unit is the WHOLE registered buffer (174 MiB) or
the whole 0xb900000 reservation, NOT the ring alone (PB-6 one allocation, whole-buffer
eligibility). The probe's 174 MiB live read DIRECTIONALLY exceeds any plausible CPU credit
(the pool's asking+guard+compare share is at most a few ms; our whole asking is ~2.0-2.2 ms
median of a 4.1-4.8 ms submit wait, the pool's share a fraction, UNMEASURED). So for the
MANDATED unit the net (CPU share - bus cost) is almost certainly a large LOSS at m=1
(directional, magnitude unresolved, D8). The likely outcome is the bus probe refusing 3/4 ->
whole-buffer granularity means the registered buffer is NOT substituted -> the ring does NOT
gain the direct read -> NO prize. This is a cost verdict (I_Lim) + U_Lim (the real multiplicity,
the pool share, the hidden cost unmeasured), NOT an impossibility. KEEP ATTEMPTING: the routes
that could still win are named in sec 8 (eligibility relaxation / the per-range serve, a
smaller unit, a different home, the CPU credit measured large).

THE NEW BASIS CHANGES THE CORRECTNESS CASE, NOT THE ECONOMIC ONE (D0). Write prevention is now
BUILDABLE (route 1, I_Lim of allocation shape, MEASURED on our card). That removes the
correctness blocker that forced rev2 to write-once. It does NOT change the bus-cost tension:
the live serve still reads the same physical pages over the same bus, so the economic case is
unchanged and still gated on the NET pre-filter. The count stage (sec 5) buys the data that
decides whether route 1's protect/fault cost is worth the WT-A1 sign-off, against the ring
prize; it does not decide the whole-buffer economic case (that is the bus probe, C-exercise).

THE USER'S STATUS TABLE (D16, carried; the state of each claim, not a verdict of safety):
| Claim | Status |
|---|---|
| Protecting imported memory fails (error 87 on the opened range) | REPRODUCED on the original mapping (the sw probe + inplace.rs:33-36) |
| Independent alias protection (a different view of the same pages protectable under the heap) | DEMONSTRATED on the 5080 (MAX-ZEROCOPY0 row 2, 13/13) |
| Per-chunk write prevention | CONCRETE IMPLEMENTATION CANDIDATE (route 1 + route 2, UNBUILT, I_Lim) |
| Global pacing requirement | POTENTIALLY AVOIDABLE (the per-chunk mechanism is narrower than the game-wide gate; the count + the bus probe decide) |
| Additional GPU data movement | NONE required by the proposed mechanism (same physical pages, the guard is CPU-side; the snapshot appears only as the rare expiry escape) |
| PB-18 compliance | STILL OPEN pending implementation validation (nothing here is L5; the must-fails are targets, not passes) |
| WT-A1 deviation | AWAITING measured cost and sign-off (the count measures the cost; the sign-off is separate, sec 5.5) |

THE TWO VALUED POINTS (D16): (a) the 200-round experiment's load-bearing fact is that the GPU
CONTINUED CONSUMING the backing while the CPU-side mapping was manipulated (not merely that the
protect/unmap calls returned success); the card's read surviving the manipulation is what makes
route 1 viable. (b) Write-once is a PERFORMANCE HYPOTHESIS, not a correctness premise: the guard
must remain correct when the title does something UNEXPECTED; write-once only predicts the guard
almost never fires (its cost), it never licenses the live read.

THE ARCHITECTURE IS FIXED (D16, the user's order): the two-view guard (route 1) plus the
cooperative hooked-writer wait (route 2). NO ADDITIONAL ARCHITECTURE CHANGES until the
measurements arrive. D14's writable-alias gate (the cooperative wait extended to our own layer
writes through A) and the per-page protection refcount (the guard's release discipline) COMPLETE
the sanctioned mechanism; they are not a new architecture. The count is designed and labelled
honestly (D15); the WT-A1 sign-off stays separate (sec 5.5).

## 1. CONTRACT MAP FIRST (rule id -> what the design does -> KEPT / SILENT / UNPROVEN + its test)

The console contract is question 1. Kit 10.0.26100.9661, via docs/contracts (own words, rule
ids). Where the kit is SILENT it is named and counted/measured, never treated as licence; a
title-visible change there needs the user's sign-off. "KEPT (target)" means a design obligation
with a named must-fail test, NOT a verified implementation (nothing here is L5). The map carries
rev2's rows (the re-refute could not break them) and REVISES the PB-18, WT-A1, PB-1/2/6/16 rows
the new basis touches.

### A. Backing identity, sharing, one allocation, ownership
| Rule | What the design does | Status | Test (must-fail named) |
|---|---|---|---|
| PB-1 backing identity = (section, gen, 64KiB offset) | route 1 makes the pool ONE section; identity becomes LITERALLY (section, gen, offset); the owner registry + ALLOC gen key the backing; view A and view B are two VAs of one section | KEPT (target) | contract_pb01_two_vas_one_home (A and B resolve to ONE home; FAILS if they resolve to two) |
| PB-2/PB-3 one canonical home, partial overlap falls back | the registry admits ONE owner per generation; a second home on an owned range refused; partial overlap fails closed to copy; A and B are aliases of one section, one canonical home | KEPT | contract_pb03_second_home_on_owned_range_refused; contract_pb02_alias_resolves_owner_bytes |
| PB-4 generation changes on destroy/recreate/unmap/remap | a remap bumps gen AND retires the owner under the REGISTRY LEAF lock (C5); the let-go wait OUTSIDE the leaf | KEPT | contract_pb04_remap_invalidates_ownership; contract_pb09_registry_retire_wait_outside_leaf |
| PB-6 heap span in ONE allocation (host, SILENT in kit, MEASURED software+card, I_Lim) | view A is ONE MapViewOfFile of the whole section, opened as ONE heap; the live unit is one allocation by construction | KEPT | contract_mc4_one_allocation (private_whole on A passes; a two-allocation span refuses) |
| PB-5/PB-19 outer span expands to containing 64KiB pages, exact inner by bias | the registered 0xae00000 buffer served at bias 0xb00000 ONLY when the placement covers the whole key | KEPT | contract_mc4_14_registered_buffer_coverage |
| MEM-A16/A14 (KIT one page at many addresses shows same bytes; map over mapped replaces) | A and B are coherent views of one section (MEASURED MAX-ZEROCOPY0 row 1a/2: a GPU store via A is seen via B); a physical map of NEW pages copies in or refuses, never drops | KEPT by section coherence; UNPROVEN until census for alias rates | contract_mem14_a_map_shows_the_pages_it_maps; contract_mc10_alias_refusal |
| MEM-A17 (KIT all mappings of one page identical cache attributes) | the section is created with one cache attribute; A and B share it; the title asked WC for the ring, the census reads the reserve-time protect to decide the label | SILENT or KEPT (census decides) | contract_mc9_cache_property |

### B. Lifetime, fence authority, locks
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-7/PB-8 home alive until last referencing flight retires; GPU fence and CPU landing separate edges | the pool heap held by the book + every referencing Shadow; the per-chunk HOLD keys on the GPU FENCE edge (a read is consumed at execution); the ledger holds EVERY consuming fence (D4) | KEPT | contract_pb08_borrower_keeps_backing; contract_pb07_two_edges |
| PB-9 mapping changes serialized, lock order acyclic | the registry a TRUE LEAF RwLock; the let-go wait OUTSIDE the leaf (C5); the hold-guard changes under GUARDS (watch.rs:3299), the guard fault handler holds NO lock while waiting (sec 3.5); order edges DOWN to leaves | KEPT | contract_pb09_registry_retire_wait_outside_leaf; contract_pb09_guard_wait_holds_no_lock; the opposite-order deadlock control |
| PB-10 going-back lease | the copy-out takes the going-back note before the run leaves RUNS (lowprivate.rs:280) | KEPT | existing lowprivate lease tests |
| GX-A10/GX-A12 (KIT fence authority, fence value told after the card ran) | the design changes no fence value; the HOLD waits on the honest fence (GetCompletedValue), relay-independent; the ordinal->fence resolution at publish (D2) keys on the real consuming fence | KEPT | existing fence honesty tests; contract_pb18_hold_armed_on_ordinal_not_unassigned_fence |
| CP-A15/CP-A17/GX-A31 (SILENT: whether frame events alone license overwrite of per-frame CPU-written memory an earlier list reads) | the live read rests on this silence; the PER-CHUNK mechanism (sec 3) is the preventer, NOT frame pacing; counted (run-ahead, ladder, intra-frame retake); a title-visible pacing/hold change needs sign-off | SILENT, UNPROVEN until measured | contract_pb18_intra_frame_retake_not_prevented_by_origin_gate; contract_pb18_per_chunk_hold_prevents_intra_frame_retake |

### C. Fail-closed and writes
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-11 holes/scattered/multi-section/ambiguous fail closed to copy | every refusal leaves the old path byte-identical and is counted | KEPT | contract_mc3_off_byte_identical + the refusal suite |
| PB-12/MEM-7/WT-A19 a write to a held page loses no bytes | the guard DEFERS a write to a held chunk (fault + wait for the fence, then the write lands, route 1); the cooperative wait defers it (route 2); the snapshot-on-expiry escape preserves the in-flight read's bytes before release (D5); the copy-out fallback preserves bytes including a write DURING the window (C4) | KEPT | contract_pb12_13_a_title_write_survives_a_region_fallback; contract_pb12_13_during_window_write_survives; contract_pb18_c2_second_write_prevented_by_title_view_guard (C holds V2 after the fence) |
| PB-13 (the ONLY H_Lim, MEASURED: GPU DMA writes bypass the CPU dirty bit) | the served GPU-RO ring has no GPU store, so no landing arises; any shader-written piece that still lands keeps DECLARED landings + compare AND the general title-wins merge | KEPT (exclusion + declaration) | contract_pb13_dma_writer_declared; contract_pb13_placed_copy_writer_declared |
| MEM-A29/A30 (KIT GPU read-only = no GPU store), LD-A12 | the live serve is only for a GPU-RO unit; the ring is GPU-RO (range_is_gpu_readonly) | KEPT | contract_mc6_epoch_witness / mc7_put_back |
| WT-A1 (KIT GUARANTEE: a title thread may write writable committed memory at any moment, no fault, no wait for GPU) | route 1 DEVIATES: a write to a HELD chunk faults (RO guard) and waits for the consuming fence; route 2 DEVIATES: a hooked writer waits for the fence (no fault). BOTH are WT-A1 deviations ONLY on a prevented write (zero if write-once holds). The COUNT stage (sec 5) does NOT deviate (B stays RW, protect cost measured off the title path). The copy-out RO window is a NAMED deviation during the fallback only (C4). ALL deviations need sign-off, counted, NOT tagged kept | SILENT deviation (sign-off, counted); the COUNT stage KEPT (no deviation) | contract_wt1_count_stage_title_store_no_fault_no_wait (the count arm: a title store to a would-be-held chunk neither faults nor waits, B stays RW); contract_pb18_c2_second_write_prevented_by_title_view_guard (the post-sign-off guard arm); contract_wt1_deviation_never_ships_tagged_kept (zero-copy.md:213-214) |

### D. L0 eligibility, epoch, consumption ordering (the central gate, REVISED)
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-14 (L0 only on the 32-bit graphics reservation, WHOLE span exclusive end <= 4 GiB, len >= 16 MiB) | the pool is a flags-7 32-bit request; view B at the reservation below 4 GiB; view A ALSO below 4 GiB (open_section refuses a view above 4 GiB, inplace.rs:302-303); make uses address_range(flags) ∩ below-2^37 ∩ 2 MiB alignment | KEPT | contract_mem_07_a_32bit_request_returns_below_4gib; contract_pb14_view_a_below_4gib |
| PB-15 (a run goes direct only if !send_changed && !changes_only && (!allow_uav || GPU-RO) && inside span && PB-18-legal source) | the placed serve bypasses the per-run copy gate; the GPU-RO record kept (PB-17); the PB-18-legal term is the PER-CHUNK mechanism (guard + hold) + witness, NOT l0_run_allowed alone | KEPT for GPU-RO once admission closes | contract_mc6_epoch_witness |
| PB-16 restore RW before opening so a stale guard does not split the region | route 1 orders OPEN FIRST (heap on A), GUARD AFTER (on B); the count tests whether opening A while B carries a guard trips the whole-region query refusal (sec 5.3); the design never opens under a standing B guard | KEPT by order; UNPROVEN until the open-order test | contract_pb16_open_before_guard (open A while B guarded MUST be refused or ordered open-first; FAILS if a guard-RO page makes the whole-region query refuse the open) |
| PB-17 (placeholder coalesce keeps the standing run's GPU-RO record; REVERSED 12-02) | the split no-op keeps the ring's GPU-RO record | KEPT | contract_pb17_split_keeps_gpu_ro_record |
| PB-18 (FLIGHT-SNAPSHOT / source-epoch, TEXT FROZEN; admission PROSPECTIVE, atomic, coverage-proven; PER-CHUNK) | THE ROUTE'S CORRECTNESS GATE. (c)(1) the give-back hold (sec 3.6); (c)(2) the TITLE-VIEW GUARD (route 1, sec 3.5) PREVENTS a second write on every path, with route 2's cooperative wait in front; write-once DEMOTED to an explanation (D0/D3). The reader point is the placed-serve drain (D1); the hold keyed ordinal-at-record / fence-at-publish (D2); the ledger covers EVERY consuming fence including the prompt gear.fence (D4). FRAME-LEVEL GATE IS NOT A PREVENTER (zero-copy.md:175, C0). A retrospective count is evidence, never a licence | UNPROVEN (route (c) NOT MEASURED, NOT ADMITTED); the mechanism a DEPENDENCY of enabling live consumption, gated on the COUNT + the WT-A1 sign-off | contract_pb18_intra_frame_retake_not_prevented_by_origin_gate; contract_pb18_per_chunk_hold_prevents_intra_frame_retake; contract_pb18_c2_second_write_prevented_by_title_view_guard; contract_pb18_c2_write_once_alone_cannot_admit; contract_pb18_c2_in_place_rewrite_of_held_chunk_prevented; contract_pb18_22_the_live_route_records_its_reader; contract_pb18_hold_armed_on_ordinal_not_unassigned_fence; contract_pb18_ledger_covers_prompt_and_multi_reader; contract_pb18_atomic_protect_then_check_then_record; contract_pb18_hold_excludes_cross_submission_wait; contract_pb18_hold_expiry_snapshots_not_freezes; contract_pb18_third_release_site_hooked; contract_pb18_23_gpu_readback_canary_sees_stale_read; contract_pb18_c2_shared_page_refcount (D14); contract_pb18_c2_layer_write_through_a_gated (D14); contract_pb18_c2_writable_alias_enumerated (D14) |
| PB-20/21/22 (WC raw bit; WC_BAR=3; asking coalesces per reservation) | the direct read asks NOTHING for the served unit (placed excluded from asking, host.rs:6267); the WC raw bit still noted (reservation only, C8) | KEPT / not-applicable | contract_asking_ms_for_unit_zero (with its instrument-live positive) |

### E. The intercepted operations (carried rev2 sec 3.4, no-op semantics)
| Rule | What the design does | Status | Test |
|---|---|---|---|
| MEM-A14 (KIT map replaces) | physical map / scatter carry backing AND CONTENT: no-op ONLY the identical mapping; a DIFFERENT mapping copies in or refuses+copy-out, never drops | KEPT | contract_mem14_a_map_shows_the_pages_it_maps; contract_mem19_14_scatter_filters_per_address |
| MEM-A8 (KIT cache mode fixed at reserve) | the protect no-op keeps host RW but RECORDS the asked class | KEPT (recording); SILENT (cache, census decides) | contract_mem10_14_protect_returns_guests_previous_protection |
| WT-A14 (SILENT concurrent access during a mapping change) | the copy-out makes the sub-range RO for the WHOLE window REGARDLESS of keep (C4); a title store waits via came_back (bounded ~1 s); counted | SILENT, counted, sign-off | contract_pb12_13_during_window_write_survives |
| G-12 (flags & 4 answered below 4 GiB) | make honours address_range(flags), highest, alignment; below 4 GiB for flags 7; view A also below 4 GiB | KEPT, NO WAIVER | contract_mem_07_a_32bit_request_returns_below_4gib |
| Frame pacing GX-A21/A22/A23/A25/A26/A31 (SILENT on memory reuse); the per-chunk hold's allocator timing (SILENT); the guard's write-fault timing (WT-A1 deviation) | gate OPT-IN default 0, a COARSE bound only; the hold + guard OPT-IN default off, SILENT/deviation, sign-off; no default flip proposed; the COUNT stage breaks neither | SILENT / deviation, sign-off | contract_pb18_per_chunk_hold_prevents_intra_frame_retake + the pacing-only cost A/B (Arms 1/2) |

SILENT rules counted (title-visible change needs sign-off): (1) GX-A31/CP-A2/CP-A17 the live
read at execution (run-ahead + ladder + intra-frame retake counted); (2) MEM-A17 cache deviation
(census reads reserve-time protect); (3) WT-A14 copy-out RO window (counted, BOTH keep values,
C4); (4) frame pacing (gate as coarse bound, opt-in, sign-off); (5) the per-chunk hold's
give-back timing (SILENT, counted, sign-off, zero-copy.md:119-120); (6) the map/protect/split/
release no-ops (counted with calls-seen positives); (7) NEW: the title-view guard's write-fault
+ wait and route 2's cooperative wait (WT-A1 deviations, counted, sign-off, sec 5.5); (8) NEW:
the pool's region type changing from MEM_PRIVATE to MEM_MAPPED (the title may query it, SILENT,
counted before the guard, sec 5.3).

## 2. THE NEW BASIS: error 87 is an allocation-shape I_Lim (verified, do not re-litigate)

CAUSE (CODE + MEASURED, verified this pass): the lock is on the VIRTUAL ADDRESS RANGE handed to
an open-from-address heap call, not on the physical pages, not on page granularity.
- CODE inplace.rs:33-36: while a heap opened FROM an address stands, VirtualFree / VirtualProtect
  fail 87 on pages inside the opened part, nor unmap a view in it; pages OUTSIDE the opened part
  are free to change.
- MEASURED (software adapter, MAX-WAVE1-logs/sw_inplace.txt, probe `private`): one private
  allocation, a part opened with OpenExistingHeapFromAddress1; read-only INSIDE the part = false,
  decommit inside = false, decommit OUTSIDE (same allocation) = true. Same allocation, same page
  size, so it is not allocation-wide and not a granularity issue.
- MEASURED (RTX 5080, driver 616.56, MAX-ZEROCOPY0.md row 2): heap opened on OUR view A of a
  section; the TITLE's view B of the SAME physical pages could be protected, guarded, unmapped
  and remapped, 13/13 steps, including 200 protect/unprotect and unmap/remap rounds while a
  159 ms dispatch wrote the part; result right, device alive. "Only view A's part is locked
  (error 87)".
- MEASURED (software adapter, probe `section`): "the view made read-only under the heap true,
  and the GPU writes it all the same true". The GPU path ignores the CPU protection of other
  views (so the guard on B does not block the card's read of the same pages via A).
Eliminated, with cite: not MEM_LARGE_PAGES (no large-page flag in the tree, CODE); not the
placeholder split (the failing probe allocation is a plain VirtualAlloc, no placeholder, CODE);
not "section view vs private" (a view opened from address is locked the same way, its own range;
a different view of the same section is not).
Kernel mechanism (why the open-from-address call locks the range): GUESS, not in the spec
mirror. It does not change the routes: the MEASURED fact is "the opened VA range is frozen,
other VAs of the same pages are not".

CONSEQUENCE (D0): per-chunk protection was blocked ONLY because rev2's pool was ONE private
allocation that is BOTH the title's address and the heap's opened address. That is an I_Lim of
the allocation shape, not of the platform. Route 1 (D11) gives the card and the title different
views of one section; per-page protection on the title's view B is open (MEASURED on our card).
NOT H_Lim. PB-13 stays the only H_Lim. The contract is FROZEN; this reads it, it does not change
it.

## 3. THE PER-CHUNK MECHANISM ON ROUTE 1 + ROUTE 2 (the REQUIRED preventer; UNBUILT; post-sign-off)

This is the REQUIRED PB-18(c) preventer, rebuilt on the write-prevention route (D0/D11). It
protects the SPECIFIC memory whose lifetime matters (the chunk an outstanding GPU read
references) instead of slowing the whole title (the user's endorsed direction). It is UNBUILT;
its own design + independent refute is a prior dependency of C-build, and C-build's LIVE arm is
gated on the COUNT (sec 5) + the WT-A1 sign-off (sec 5.5). Switch VICTORY_PB18_HOLD (launch,
OnceLock, default off = byte-identical). The COUNT stage (sec 5) is separate and breaks nothing.

### 3.1 THE TWO-VIEW POOL SHAPE (route 1, D11)
- The pool is ONE SEC_COMMIT section (CreateFileMappingW, PAGE_READWRITE | SEC_COMMIT, 185 MiB).
  SEC_COMMIT charges the whole section at creation (MEASURED MAX-ZEROCOPY0 row 4: +1798 MB for
  1795 MB), so the commit budget is counted (K11); SEC_RESERVE is refused as a heap
  (inplace.rs:23, open_section needs committed pages).
- The TITLE's view B: MapViewOfFile3 with MEM_REPLACE_PLACEHOLDER into the title's 32-bit
  reservation (below 4 GiB for flags 7). B is the ONLY VA the title has for the pool. The
  guest's split/commit/map/protect/free operations on B become the contract-preserving no-ops
  (rev2 sec 3.4, carried).
- OUR view A: MapViewOfFile(FILE_MAP_WRITE) of the WHOLE section, ALSO below 4 GiB (open_section
  refuses a view above 4 GiB, inplace.rs:302-303; the low-VA room is a U_Lim the count resolves,
  sec 5.3). A is opened as the ONE heap (OpenExistingHeapFromAddress on A, inplace.rs:289-298).
  The placed buffer is placed over A (inplace::place), the placed_card serve references it.
- The card reads the ring via A's heap; the title writes via B. A and B are coherent views of
  one section (MEASURED row 1a/2). The guard is set on B's chunk pages (RO from record to the
  consuming fence); A's range stays locked by the heap (error 87 on A, expected); the card's
  read of the same physical pages via A is unaffected by B's RO (MEASURED section probe).
- GPU bus traffic UNCHANGED (same physical pages as the private live serve). PB-1/PB-2 identity
  literally (section, gen, offset). PB-6: A is one allocation. G-12/PB-14: A and B below 4 GiB.
- FALLBACK (named, a cost not a block): if no free 185 MiB below 4 GiB for A, open on the
  SECTION itself (OpenExistingHeapFromFileMapping, inplace.rs:284). That heap keeps its commit
  past the process (inplace.rs:301-302, MEASURED ~239 MB per 256 MiB after exit). The count
  reads the low-VA room and the commit budget; the fallback is refused if the leak is
  unacceptable (sec 5.3). NOT H_Lim.
- Every layer write (landing, journal, canary, copy-in, fallback) goes through A or another
  unguarded view, NEVER B (a landing into a held chunk via B would fault on our own thread;
  must-fail contract_pb18_c2_layer_write_never_hits_title_guard). BUT A is WRITABLE and cannot be
  page-protected under the standing heap (error 87 locks A's range), so a layer write through A
  into a HELD range is SOFTWARE-GATED (sec 3.1a), not left unguarded. "Through A, never B" avoids
  faulting our own thread on B's guard; it does NOT exempt the write from the hold.

### 3.1a WRITABLE-ALIAS ENUMERATION + THE A GATE (D14, protection follows physical backing)
A guard on B alone is NOT prevention: any other writable alias of the served physical pages
bypasses it. EVERY writable alias is enumerated and covered or excluded:
| Alias | Writable by | Coverage | Rule |
|---|---|---|---|
| View B (the title's view at the reservation) | the title | PAGE-GUARDED RO per-page during the hold (route 1, sec 3.5); the only VA the title has for the pool | PB-18(c)(2), WT-A1 deviation on a prevented write |
| View A (OUR whole-section view, the heap's opened range) | the compat layer (us) | CANNOT page-protect (error 87 locks A under the heap, inplace.rs:33-36); SOFTWARE-GATED: every layer write into a held range checks the hold ledger and WAITS for the consuming fence or refuses/falls back (the route-2 cooperative wait applied to our own writes). The served unit is GPU-RO + placed (no fetch/land/compare), so the residual layer writes are the copy-in for content-bearing maps (MEM-A14), the copy-out fallback (the heap is let go first, A's gate moot), and any fill/scratch (our own upload memory, not the pool). Each is gated. | PB-12 (no byte lost), PB-18(c)(2); must-fail contract_pb18_c2_layer_write_through_a_gated |
| A THIRD writable alias (the title maps a pool page at another address, scatter views) | the title | FAILS CLOSED to copy: an aliased pool page refuses the live serve for that page/unit (the census counts alias rates; PB-2 one canonical home, PB-11 fail-closed). The live serve is only for an UN-ALIASED page. | PB-2/PB-11/MEM-A16; must-fail contract_pb18_c2_writable_alias_enumerated |
| A NEW map/scatter over held pages (XMemMapPhysicalPages / scatter) | the title | GATED no-op semantics (rev2 sec 3.4): no-op ONLY the identical mapping; a DIFFERENT mapping copies in (the copy-in waits on the hold) or refuses+copy-out (REGRESSED) BEFORE a new writable alias stands. A map that would create a writable alias of held pages never lands while held. | MEM-A14; contract_mem14_a_map_shows_the_pages_it_maps + the hold gate |
| GPU writes (a shader store into the served pages) | the card | EXCLUDED: the served unit is GPU-RO (no GPU store, range_is_gpu_readonly, PB-13/MEM-A29); a GPU-writable piece (3/4) stays on the COPY route (declared landings + the title-wins merge), never the live serve. If a GPU-writable unit were ever admitted, its landings go through A and are software-gated + declared (PB-13). | PB-13/MEM-A29/LD-A12; contract_pb13_dma_writer_declared |
| The section handle itself | us (we created it) | The title cannot open our section by handle (it is ours, not handed to the title); the title's only access is B and its own map operations (gated above). A future view WE make of the section is either A (gated) or a read-only diagnostic view (no write). | PB-1/PB-2 |
THE PRINCIPLE (D14): protection follows the PHYSICAL BACKING. Every writable path to the served
physical pages is page-guarded (B), software-gated (A, our writes), or excluded (third aliases,
new maps, GPU-writable). The guard on B is necessary but NOT sufficient; the A gate and the
alias refusal complete it. This is the sanctioned two-view guard + cooperative wait COMPLETED
(the cooperative wait extended to our own layer writes), NOT a new architecture (D16).
The A gate holds NO lock while waiting (PB-9, the same discipline as the guard fault handler);
it consults the hold ledger (a leaf read) and waits on the fence, then proceeds or refuses.
Must-fail: contract_pb18_c2_layer_write_through_a_gated (an injected layer write through A into
a held chunk waits for the fence or is refused, the canary reads V1; FAILS if it lands while
held, the canary reads V2); contract_pb18_c2_writable_alias_enumerated (a third writable alias
of a served page admitted to the live serve FAILS; each alias in the table has a positive
control: an injected write on that path is reported and covered/excluded).

### 3.2 THE READER POINT (P0-1 fix, D1, verified)
The placed-serve reference drain, NOT the L0 copy branch:
- Every placed-serve binding pushes a Step::Refresh into the HostList's deferred: root_view
  (draw.rs:1379 shadow.refresh(list, address, len)), vertex (draw.rs:2235), index (draw.rs:2276),
  descriptor-table slots via the heap pass (draw.rs:1405) spliced as Step::Refresh at
  host.rs:12916. For a placed shadow the refresh itself is a no-op (update does nothing), but
  the STEP is still pushed and drained.
- At submit, host.rs:12093 `list.run_deferred(&mut batch, &air, ...)` drains the steps;
  host.rs:14153 `fn run_deferred`; the `Step::Refresh(shadow, address, len)` arm at
  host.rs:14253-14263 calls `batch.add(shadow, *address, *len)` (host.rs:15227), which coalesces
  the range per shadow key into batch.refreshes.
- THE READER RECORDING is added at that arm, filtered to `shadow.in_place()` (the placed serve):
  for each placed shadow referenced, record (this_submission, shadow, address, len) into the
  book (the reading ORDINAL, for epoch_violations) AND arm the provisional hold (sec 3.3). The
  submission ORDINAL this_submission (host.rs:11939) is in scope in the caller (submit) and is
  threaded into run_deferred (a parameter; the method today does not receive it, a small wiring
  change). This runs BEFORE publish (host.rs:12199) and BEFORE the submit call returns.
- The coalesced range (batch.add merges per shadow) is the UNION of the submission's references
  to that shadow; the hold keys every ring chunk OVERLAPPING that union range (conservative
  over-hold of a partially-overlapped chunk is safe).
- WHY NOT the L0 copy branch (send.rs:931-942): card_l0_dma is None for placed_card (card None),
  so that branch never executes for the placed serve (D1). The drain at 14253 DOES run for it.
- WHY NOT Shadow::gpu alone (shadow.rs:6152): it is called at draw-translation time (the ordinal
  not yet assigned) AND at make time (memory.rs:1137), so it is not a per-submission record
  point. The drain is per-submission and knows the ordinal.
- COVERAGE BURDEN (named, the must-fail enforces it): every placed reference must push a
  Step::Refresh drained at 14253. The bindings above do. A binding path that references the
  placed buffer WITHOUT pushing a Refresh step would be missed (the same class as P0-1); the
  coverage enumeration (sec 3.9) and the must-fail (reader>0 on the placed serve, an injected
  reference counted) catch it. The descriptor-table path is covered via the heap pass
  (host.rs:12916), verified.
Must-fail: contract_pb18_22_the_live_route_records_its_reader must FAIL with reader=0 on the
PLACED serve if the ledger is hooked to the L0 copy branch (send.rs:931-942) or to any path the
serve does not take; PASSES with reader>0 at the drain (14253) for an injected placed reference.
POSITIVE: an injected placed-serve draw referencing chunk C records reader(C)=this_submission.

### 3.3 FENCE KEYING: ordinal at record, fence at publish (P0-2 fix, D2)
The consuming fence F does not exist at record (assigned at publish host.rs:12203). The book's
reader/finished are ORDINALS (ringbook.rs:219/228). So:
- AT RECORD (the drain, sec 3.2): arm a PROVISIONAL hold keyed on the ORDINAL this_submission:
  hold(C) = Provisional { ordinal: this_submission, fence: None }. The ordinal exists at record
  (11939, before the drain at 12093). The provisional hold BLOCKS a give-back of C from this
  moment (the give_before hook sees an active hold, sec 3.6), even though the fence is not yet
  known.
- AT PUBLISH (host.rs:12199-12222, under the submission lock): resolve ordinal -> fence. The
  Handoff carries number = this_submission and fence = *submitted (12220-12222). The ledger
  records the mapping ordinal -> (fence_object = host, fence_value = *submitted) and upgrades
  hold(C) from Provisional to Armed { ordinal, fence_object: host, fence_value }. For a
  prompt-taken reader the consuming fence is gear.fence (sec 3.4), resolved at prompt_send.
- THE WAIT (give_before / guard fault): a hold on C waits until (i) it is resolved (fence known)
  AND (ii) EVERY reader entry's fence completes on its own fence object. A give-back arriving
  between record and publish sees the Provisional hold and waits for resolution + completion
  (no unprotected gap, PB-18 atomic).
- The book records the reading ORDINAL (for epoch_violations, consistent with ringbook's
  reader_now/finished_now); the ledger records the FENCE (for the hold): two keys, one record,
  but the FENCE is resolved at publish, NOT assumed at record (rev2's conflation struck).
Must-fail: contract_pb18_hold_armed_on_ordinal_not_unassigned_fence: inject a give-back of C
BETWEEN record (drain) and publish; the provisional hold MUST block it (the hold is armed on the
ordinal, not on an unassigned fence). A design that arms hold(C) = F at record with F unknown
FAILS (F is not yet the consuming fence; the give-back proceeds unheld). POSITIVE: after publish
the hold resolves to the real fence and the give-back waits for its completion.

### 3.4 THE LEDGER: every consuming fence, prompt coverage (P1-2 fix, D4)
- The ledger maps chunk_base -> Hold { readers: Vec<ReaderEntry> }, ReaderEntry { ordinal,
  fence_object: FenceObject (Host | Gear | Compute | Dma), fence_value: u64 }.
- PER FENCE OBJECT the MAX value (a chunk read by two host submissions holds the higher fence;
  queue order means the higher fence's completion implies the lower's read ran). NEVER overwrite
  with the last recorded. ACROSS fence objects the hold waits until EVERY entry completes on its
  OWN fence (host.fence.GetCompletedValue for Host; gear.fence via l0_prompt_completed
  host.rs:7636 for Gear; the compute/DMA fence for those queues). Fences of different objects
  are NOT comparable by value, so "max" is per object, the set across objects.
- THE PROMPT PATH (VICTORY_L0_PROMPT): a prompt-taken run is recorded at prompt_send
  (send.rs:567-587) with fence_object = Gear, fence_value = the value signalled at send.rs:403
  (PROMPT_VALUE 407). It is NOT excluded by deferred_l0 (send.rs:1049-1050 returns &[] for the
  DEFERRED list, but the prompt reader is recorded separately at the prompt site). The prompt
  list is sent on host.queue (587) ahead of the main list; its consuming fence is gear.fence,
  not host.fence. A prompt-only reader of C is recorded and held to gear.fence's completion.
- MULTI-READER: a chunk read by a prompt copy AND a later draw holds BOTH entries (Gear value +
  Host value); the give-back waits until both complete. A chunk read by two submissions holds
  the max Host value (and any Gear entry).
- COMPUTE/DMA reads (named, rev2 sec 4.4): a compute/DMA flight reading C records its OWN
  consuming fence (fence_object Compute/Dma), not assumed to be the host fence. The reader point
  for those is their record site (the same drain pattern for their references); named, the
  coverage enumeration includes them.
Must-fail: contract_pb18_ledger_covers_prompt_and_multi_reader:
  (a) a prompt-only reader of C (gear.fence), give-back of C before the prompt copy executes:
  the hold MUST block until gear.fence completes; FAILS under the deferred-only site (the
  prompt reader never recorded, give-back proceeds, stale read).
  (b) a chunk read by two host submissions S1 (fence F1) and S2 (fence F2>F1): the hold MUST
  stay armed until F2; FAILS if the ledger overwrites with F1 (the last recorded) and releases
  early.
  (c) a chunk read by a prompt copy AND a later draw: the hold MUST wait for BOTH fences; FAILS
  if either is dropped.
POSITIVE: each injected reader records its entry; the hold releases only after the LAST fence.

### 3.5 THE (c)(2) PREVENTER: the title-view guard (route 1) + the cooperative wait (route 2); write-once DEMOTED (P0-3 fix, D0/D3)
ROUTE 1 (the guard, the mechanism that PREVENTS on every path):
- B's chunk pages are made READ-ONLY (VirtualProtect PAGE_READONLY on B's range) from record
  until the consuming fence. The guard is a HOLD-guard kind in GUARDS (watch.rs:3299), nested
  with the existing watch guard (a page of many views is guarded one view at a time,
  watch.rs:12741; the hold release must leave the watch guard's RO intact, must-fail
  contract_pb18_c2_hold_release_keeps_watch_guard).
- A title store to a hold-guarded page FAULTS; the fault handler (extending came_back,
  watch.rs:6833) waits for that page's reader fences (the ledger), then restores RW and resumes
  the store (the write lands AFTER the fence, PB-12: not lost). The handler holds NO lock while
  waiting (PB-9; must-fail contract_pb09_guard_wait_holds_no_lock).
- This PREVENTS a second write on EVERY path (hardware page protection on the only VA the title
  has, B). An in-place rewrite (neither take nor give-back) is PREVENTED, not just counted
  (D6). The card's read via A is unaffected by B's RO (MEASURED section probe).
- WT-A1 DEVIATION: a write to a held chunk faults + waits for the GPU. This is a deviation ONLY
  on a prevented write (zero if write-once holds). SILENT/deviation, counted (prevented_writes,
  fault wait ms), sign-off (sec 5.5). NOT tagged kept (zero-copy.md:213-214).
ROUTE 2 (in front of the guard, the fault-avoider):
- At the HOOKED writer entries (WRITER 0x325b4f0 ringhook.rs:33, the take paths, the sec 3.9
  writer list), a destination overlapping a held chunk WAITS cooperatively for the reader's
  fence BEFORE the store (a ledger lookup per hooked call, no syscall, no fault). So only
  UNHOOKED stores ever reach the page guard; the fault count then measures unhooked writers
  directly.
- WT-A1 DEVIATION (wait for GPU, no fault) on a prevented write; SILENT timing, counted
  (cooperative_waits), sign-off. Route 2 alone is NOT a (c)(2) preventer (inline/unhooked stores
  are not stopped); it is the fault-avoider in front of route 1, which IS the every-path
  preventer.
WRITE-ONCE DEMOTED (D0/D3): write-once no longer licenses anything. It only explains why the
guard should almost never fire (the title's intended lifecycle is take -> fill -> submit ->
give-back, so a held chunk is rarely rewritten). The guard makes it SAFE; write-once makes it
FREE. The inductive conjunction (non-exhaustive coverage, sampled canary, zero counter) is NOT
the (c)(2) guarantee and cannot admit (contract_pb18_c2_write_once_alone_cannot_admit). The
write-before-fence counter survives as a WOULD-FIRE / coverage observer (sec 5.2), never as the
admission mechanism.
ATOMIC ADMISSION ORDER (PB-18 "admission is atomic", protect-then-check-then-record): at the
reader point, (1) TAKE the protection FIRST (set the RO guard on B's read range, route 1; arm
the provisional hold, route 2 / give-back); (2) CHECK the source is still the intended epoch
(the chunk's reader/epoch book); (3) RECORD the reader (ordinal). RELEASE at the consuming
fence. Check-then-protect is FORBIDDEN. Must-fail
contract_pb18_atomic_protect_then_check_then_record: a write or release injected between the
check and the protection MUST fail; FAILS under check-then-protect.
contract_pb18_c2_guard_then_check_then_record: a write injected between protect and record must
be seen by the epoch check; FAILS under check-then-protect.
RELEASE: the guard is released at the consuming fence AFTER the reader's GPU read is retired
(PB-7 GPU edge); the hold release leaves the watch guard intact
(contract_pb18_c2_hold_release_keeps_watch_guard). Releasing before the fence is the same
failure as no protection (contract_pb18_c2_guard_released_before_fence_fails). The release is
PER-PAGE REFERENCE-COUNTED (sec 3.5a), not per-chunk: a page shared by two held chunks restores
RW only when the LAST consuming fence completes.

### 3.5a PER-PAGE PROTECTION REFERENCE COUNT (D14, overlapping lifetimes on a shared page)
VirtualProtect granularity is the 4 KiB page; a chunk may be smaller than a page or not
page-aligned, so TWO (or more) in-flight chunks can SHARE a guarded page (the false-share factor
the count reads, sec 5.3 item 2). Their protection lifetimes OVERLAP: chunk 1 held to F1, chunk
2 held to F2, both on page P. Retiring chunk 1 (F1 completes) must NOT make P writable while
chunk 2 is still consumed (F2 outstanding): a write to chunk 2's bytes on P would then be
unprevented. So the hold-guard on P is a REFERENCE COUNT over the chunks sharing P:
- ACQUIRE: when a chunk C on page P is held (the reader point arms the hold), increment P's
  hold refcount; set P RO if the refcount goes 0 -> 1 (and the watch guard's state allows the
  nesting, watch.rs:12741 a page of many views guarded one view at a time).
- RELEASE: when C's consuming fence completes (the GPU read retires, PB-7), decrement P's hold
  refcount; restore P RW ONLY when the refcount reaches 0 AND the watch guard no longer wants P
  RO (the hold release leaves the watch guard intact,
  contract_pb18_c2_hold_release_keeps_watch_guard). The LAST consuming fence on P releases it.
- The refcount is keyed on the PHYSICAL PAGE (the section page offset), not the chunk VA, so it
  follows the backing (D14): two chunks on the same section page share one refcount even if
  their VA ranges differ. The guard is on B's page; the refcount tracks every held chunk whose
  bytes lie on that page.
- The fence wait per chunk is unchanged (sec 3.3/3.4): each chunk's hold resolves ordinal->fence
  and waits for its OWN consuming fence; the PAGE release is the refcount reaching 0, which is
  the MAX of the sharing chunks' fences (the last to complete).
- This is the guard's RELEASE DISCIPLINE, not a new architecture (D16): the guard already
  exists (route 1); its release is refcounted so overlapping lifetimes are correct.
Must-fail: contract_pb18_c2_shared_page_refcount: chunks C1 and C2 share page P; take C1, write
V1, record+submit L1 reading C1 (hold to F1); take C2, write W1, record+submit L2 reading C2
(hold to F2); card PAUSED. F1 completes (L1 read V1), C1 retires. ASSERT P STAYS RO (refcount 1,
C2 still held); a second thread writes W2 to C2's bytes on P -> PREVENTED (faults/waits for F2);
the canary shows L2 read W1. Then F2 completes, C2 retires, refcount 0, P restores RW, W2 lands.
FAILS if P goes RW on C1's retirement (W2 lands before F2, the canary shows L2 read W2).
POSITIVE: the injected W2 after C1's retirement is prevented (prevented_writes >= 1); a control
with C2 NOT held (refcount 0 after C1) restores RW and W2 lands (the refcount distinguishes the
two cases). A run where no W2 was attempted is NOT EXERCISED, never PASS.

### 3.6 THE (c)(1) PREVENTER: the give-back hold + the third release site (P1-3 fix, D6)
- In ringhook give_before (victory-hle/src/ringhook.rs:221-237, the ENTRY hook on GIVE_BACKS
  [0x1f75eb0,0x24749d0] AND the third release site once found, sec 3.9), BEFORE the original
  give-back body runs, walk the r8 chunk-node chain (through NODE_NEXT +0x38, bounded 64); for
  each ring chunk C with an active hold (Provisional or Armed) whose fences are not all
  complete, WAIT on the title's OWN thread until resolution + completion (sec 3.3/3.4). Only
  then let the original give-back proceed.
- WHAT HOLDS THE CHUNK: the ledger entry + the blocked give_before call. C is not returned to
  the title's free pool until every consuming fence completes, so the title's next take cannot
  get C. This prevents the GIVE-BACK-and-RETAKE (c)(1). The in-place rewrite is prevented by the
  guard (c)(2), sec 3.5, NOT by give_before (which hooks give-back only).
- WHAT THE TITLE OBSERVES: its give-back call BLOCKS (returns later). A title-visible TIMING
  change: SILENT (the kit does not guarantee allocator-call timing), counted (hold wait ms, hold
  events, pool-dry/take-fail events), sign-off (zero-copy.md:119-120). The give-back runs on the
  title's own thread after the wait (no cross-thread allocator call). WT-A1 is about WRITES, not
  allocator calls; blocking an allocator call is a title-visible wait (SILENT), not a WT-A1
  write fault. Pool-dry/take-fail on exhaustion is U_Lim (counted, SILENT, sign-off).
- THE THIRD RELEASE SITE (the contract names it unhooked, zero-copy.md:113): MUST be found and
  hooked with a positive control before the hold covers (c)(1). Until then the hold is not a
  complete (c)(1) preventer and the live arm stays refused. The enumeration (sec 3.9) is a
  coverage task; an injected give-back via the third site MUST be reported AND blocked.
Must-fail: contract_pb18_third_release_site_hooked (an injected give-back via the third site is
reported (positive control) AND blocks under the hold; FAILS while unhooked);
contract_pb18_per_chunk_hold_prevents_intra_frame_retake (the four-cell test, sec 4).

### 3.7 THE ATOMIC ADMISSION ORDER (summary, PB-18 atomic)
Per-submit, at the reader point (drain, sec 3.2), BEFORE the submit call returns:
(1) PROTECT: set the RO guard on B's read range (route 1) + arm the provisional hold (ordinal)
    + the cooperative-wait ledger entry (route 2).
(2) CHECK: the source is still the intended epoch (the chunk's reader/epoch book).
(3) RECORD: the reader ordinal in the book; the provisional hold in the ledger.
At publish: resolve ordinal -> fence (sec 3.3); the ledger entry becomes Armed.
At the consuming fence: release the guard + the hold (after the GPU read retires, PB-7).
The check-then-protect gap is FORBIDDEN. The half-2 write-once is NOT a per-submit admission
condition anymore (the guard is); write-once is demoted to an explanation (D3).

### 3.8 DEADLOCK EXCLUSION + SNAPSHOT-ON-EXPIRY ESCAPE (P1-1 fix, D5)
THE HAZARD (cross-submission, verified reachable in principle): held S1 queued behind
copy-served S0 whose GX-A17 wait (GX.md:31, a list-side 32-bit wait satisfied by a CPU store,
the engine polls) the BLOCKED thread must satisfy -> S0 stalls, F1 never signals, the hold
blocks the satisfying thread forever -> permanent freeze. The hold CREATES it (the card could
complete, but the hold blocks the satisfying thread). The own-submission-only exclusion misses
it. The fence-completion path itself needs no title-held lock (host.rs:7174-7175 land takes
neither the submission lock nor the title's; the fence is signalled by the GPU after execution,
host.rs:11134/12292); the stall is via GPU EXECUTION waiting on a title store, not a lock. The
title's OWN allocator lock at give_before is a second vector (U_Lim: if the satisfying store
comes from a thread that needs the allocator lock the blocked thread holds).
THE FIX, BOTH:
(a) QUEUE-ORDER-AWARE CONSERVATIVE EXCLUSION: at the reader point we know our own lists' Wait
    packets (we translate them). The live serve admits a submission to the hold ONLY if no
    title-satisfied wait AHEAD of it in the queue can depend on a thread the hold would block.
    The satisfying thread is the title's (U_Lim, not knowable at the reader point), so the
    exclusion is CONSERVATIVE: if ANY earlier queued submission (ahead of the held one on the
    same queue) carries a title-satisfied wait, the held unit falls back to COPY (fail-closed).
    This over-refuses (a wait ahead that no blocked thread would satisfy still refuses), which
    is safe; the count measures the refusal rate (sec 5). A submission with its OWN
    title-satisfied wait is also served by copy (rev2's rule, kept).
(b) SNAPSHOT-ON-EXPIRY ESCAPE (the freeze cure): the hold/guard waits with a generous bound (the
    5 s let-go precedent, shadow.rs:1766). On expiry it does NOT keep holding indefinitely
    (rev2's no-escape STRUCK). Instead: SNAPSHOT the chunk's read range to a flight-private
    buffer BEFORE releasing the title thread; redirect the in-flight draw to the snapshot
    (route (a), PB-18(a): a flight-private snapshot frozen before the submit call returns is
    legal); mark the unit REGRESSED (refuse future live serves); THEN unblock the give-back /
    restore RW so the title's write lands (PB-12). This costs a copy on the RARE expiry, not a
    freeze. The snapshot is taken while the guard still holds (the bytes are still V1), so the
    in-flight read's bytes are preserved.
    NOTE: the snapshot-on-expiry is a FALLBACK to route (a) for that flight; it is counted
    (hold_over_bound, REGRESSED) and is NOT the normal path. The normal path is the guard
    preventing the write until the fence.
Must-fail: contract_pb18_hold_excludes_cross_submission_wait: the S0-copy-served-with-wait
ahead of held S1, the satisfying store on the blocked thread, MUST be refused to copy (the
conservative exclusion) or escape via snapshot; FAILS (deadlock by timeout) under the
own-submission-only exclusion with keep-holding.
contract_pb18_hold_expiry_snapshots_not_freezes: a forced-slow card (> bound) shows the title
thread UNBLOCKS on expiry, the in-flight draw reads the SNAPSHOT (V1), the unit REGRESSED
counted, the title's write lands after release; FAILS if the hold keeps holding indefinitely
(the freeze) or releases without the snapshot (the in-flight read sees V2).
contract_pb18_hold_does_not_release_early (carried, refined): before the bound, the hold does
NOT release on a transient timeout (the chunk still held, the give-back still blocked); the
ONLY release before the fence is the snapshot-on-expiry escape at the bound, which preserves
the bytes. FAILS if the hold releases early WITHOUT the snapshot.

### 3.9 RELEASE/RETAKE/WRITE PATH ENUMERATION (P1-3 coverage, D6)
EVERY path that takes, writes, gives back, releases or reads a chunk is enumerated and hooked,
each with a positive control (an injected operation on that path MUST be reported). The set
(THEIRS ringhook RVAs, our coverage in parens):
- slow paths 0x4d9f450 / 0x4e32460 (HOOKED, ringhook.rs:30);
- take 0x5c280 (HOOKED, ringhook.rs:31);
- give-backs 0x1f75eb0 / 0x24749d0 (HOOKED, ringhook.rs:32);
- per-pass writer 0x325b4f0 (HOOKED, ringhook.rs:33, route 2's cooperative wait);
- THE THIRD RELEASE SITE (the contract names it unhooked, zero-copy.md:113): MUST be found and
  hooked (a coverage task; until then the hold is not a complete (c)(1) preventer, live arm
  refused);
- ADD transform job 0x4e333f0, record filler 0x4e4af00, the second allocator 0x31e30, per-frame
  arrays (parity flip 0x3d0d80, AREA_BASE 0x8f23700, writers 0x4f3fc40), lock-free slot pools
  (alloc 0x4f3fad0 / 0x4f3f960, free 0x5244d50, tables 0x8f23608 / 0x8f23798), the remaining
  chunk users (+0x517a480, +0x50b8970) or prove they do not write;
- IN-PLACE REWRITE (the title writes V2 to a held chunk without give-back/re-take): neither take
  nor give-back, so it bypasses give_before; PREVENTED by the guard (route 1, sec 3.5), caught
  first by route 2 if on a hooked writer. The fault count measures unhooked in-place writers.
The bar is the PACKAGE's measured misses (4.8-6.6% best rclass2, ~8% lag 6, 11-19% mirror), NOT
the withdrawn ~99.9%. BUT coverage is now the OBSERVER's burden (the would-fire counter, sec
5.2), NOT the admission mechanism: the GUARD prevents on every path regardless of coverage, so
a coverage gap means an unhooked writer FAULTS (counted, prevented), not a silent stale read.
This is the decisive change from rev2: coverage gaps are now CAUGHT by the guard, not licensed
by a non-exhaustive enumeration. The canary cross-check (sec 4) still detects a gap (canary FAIL
while book 0 = gap, route closed), but the guard PREVENTS the stale read even when the book is
blind.
Must-fail: contract_pb18_c2_in_place_rewrite_of_held_chunk_prevented (a same-hold rewrite via B
faults/waits, canary V1, C holds V2 after the fence; FAILS under give_before-only);
contract_pb18_third_release_site_hooked; contract_mc2_coverage (each path's positive control).

## 4. THE MUST-FAILS (both-witnesses, LEAN-VERIFICATION-LEVELS-1; threading D10)

THE DECISIVE INTRA-FRAME TEST (carried rev2 sec 4.3, the half-1 structure the re-refute could
not break): contract_pb18_intra_frame_retake_not_prevented_by_origin_gate.
- MODEL: a ring with chunks C, C' free; the hold ledger; the gate (level 2) ON or OFF; the live
  serve ON for the unit; the card execution controlled by the test (pause/resume); the GPU
  readback canary with EXPECTED bytes. Synthetic, in the canary/test arm, NEVER a live guest
  write in the measured arm.
- THREADING (D10, P2-3 fix): the card resume runs on a SEPARATE thread / event-driven model,
  INDEPENDENT of the blocked title thread (as in reality: the GPU executes independently of the
  title thread). The blocked give_before (on the title thread) does NOT prevent the card resume
  (on the test's card thread). A one-thread model that hangs the hold-ON cell is a test
  artifact, not a mechanism result; the test MUST use the independent resume.
- REACHABLE SATISFYING WITNESS (hold ON): from init, take(C), write V1 to C, record+submit draw
  L reading C [provisional hold(C)=ordinal set at the drain, resolved to F_L at publish,
  reader(C)=L ordinal], L queued (card PAUSED). STILL INSIDE frame N (no origin N+1, no flip, no
  fence the title waited for): give_back(C) [give_before sees hold(C) unfinished -> BLOCKS]. The
  test's CARD THREAD resumes the card; L executes, reads V1; F_L completes; give_before
  unblocks, the give-back proceeds, C returns to the pool. take(C) again [now permitted], write
  V2. CANARY: L read V1 = expected. epoch_violations=0, retake_before_fence=0. A legal reachable
  execution satisfying PB-18(c)(1), constructible from init.
- WELL-FORMED VIOLATOR (hold OFF, gate ON): from init, take(C), write V1, record+submit L
  [reader(C)=L, NO hold], L queued (card PAUSED). Gate ON holds origin N+1 (but origin N+1 is
  NEVER requested in this sequence). STILL INSIDE frame N: give_back(C) [proceeds], take(C)
  again [gets C], write V2. Resume card; L reads V2. CANARY: L read V2 != expected V1 -> FAIL.
  retake_before_fence fires; epoch_violations fires (ringbook 315-316). REACHABLE WITH GATE ON.
- THE DECISIVE ASSERTION: gate ON + hold OFF MUST STILL report the violation (gate does NOT
  prevent the intra-frame hazard). The violator is keyed on the CHUNK POOL (no frame signal),
  reachable with gate ON, so the theorem has content (not vacuous like the old inter-frame test).

THE HOLD'S OWN MUST-FAIL: contract_pb18_per_chunk_hold_prevents_intra_frame_retake. Four cells:
  (gate OFF, hold OFF): violation (L reads V2).
  (gate ON, hold OFF): violation STILL (the decisive cell).
  (gate OFF, hold ON): prevented (L reads V1; give-back blocked, re-take gets C').
  (gate ON, hold ON): prevented.
The hold-ON cells use the independent card resume (D10). FAILS if the hold does not block the
give-back. POSITIVE: the hold-ON cells reachable satisfying witnesses; the hold-OFF cells
well-formed violators.

THE (c)(2) PREVENTION MUST-FAILS (route 1, the new mechanism, from WRITE-PREVENTION-ROUTES-1):
contract_pb18_c2_second_write_prevented_by_title_view_guard: section, A heap, B title view;
take C, write V1 via B, record+submit L reading C, card PAUSED, guard ON; a SECOND THREAD writes
V2 to C via B. PASS requires ALL of: the write was ATTEMPTED (prevented_writes == 1 and the
writer's resume time is after F_L), the canary shows L read V1, C holds V2 after F_L (PB-12: not
lost). CONTROL arm guard OFF: canary reads V2, the test MUST FAIL. A run where no write was
attempted (prevented_writes == 0) is reported NOT EXERCISED, never PASS.
contract_pb18_c2_guard_released_before_fence_fails: release injected before F_L -> canary V2 ->
must fail.
contract_pb18_c2_layer_write_never_hits_title_guard: a landing into a held chunk via B must be
caught (fault on our own thread = fail); layer writes go through A.
contract_pb18_c2_hold_release_keeps_watch_guard: watch guard + hold guard on one page; hold
release must leave the page RO; fails if it restores RW.
contract_pb18_c2_guard_then_check_then_record: a write injected between protect and record must
be seen by the epoch check; fails under check-then-protect.
contract_pb18_c2_heap_view_stays_locked_title_view_free (ENVIRONMENT CONTROL): VirtualProtect on
A's range MUST return 87 and on B's MUST succeed while the heap stands; if A ever becomes
protectable or B not, the route's premise changed (the basis re-checked, sec 2).
contract_pb18_c2_cooperative_wait_has_no_fault (route 2): a hooked-path write to a held chunk
waits, prevented_writes stays 0, cooperative_waits == 1, canary V1.
contract_pb18_c2_in_place_rewrite_of_held_chunk_prevented: a same-hold rewrite (no give-back)
via B faults/waits, canary V1, C holds V2 after the fence; FAILS under give_before-only (rev2's
detection-only test replaced by prevention).
contract_pb18_c2_write_once_alone_cannot_admit: admission with a retrospective zero + coverage +
structural argument but NO preventing mechanism (guard OFF) MUST FAIL; the inductive conjunction
is not the (c)(2) guarantee (D3). FAILS if the live arm admits on write-once alone.

THE PHYSICAL-BACKING / SHARED-PAGE MUST-FAILS (D14, the user's binding requirement 1):
contract_pb18_c2_shared_page_refcount: C1 and C2 share page P; F1 completes, C1 retires; P MUST
stay RO (C2 still held); a write W2 to C2's bytes on P after C1's retirement is PREVENTED
(faults/waits for F2), the canary shows L2 read W1; FAILS if P goes RW on C1's retirement (W2
lands before F2). Control: C2 NOT held -> refcount 0 after C1 -> P RW, W2 lands. No W2 attempted
= NOT EXERCISED. (sec 3.5a)
contract_pb18_c2_layer_write_through_a_gated: an injected compat-layer write through A into a
held chunk WAITS for the fence or is refused, the canary reads V1; FAILS if it lands while held
(the canary reads V2). A is writable and cannot be page-protected under the heap, so the software
gate is the coverage; this must-fail proves it. (sec 3.1a)
contract_pb18_c2_writable_alias_enumerated: a THIRD writable alias of a served page admitted to
the live serve FAILS (fail-closed to copy); each alias in the sec 3.1a table has a positive
control (an injected write on that path reported and covered/excluded). A guard on B with A
ungated, or a third alias admitted, is NOT prevention. (sec 3.1a)
contract_pb18_c2_alias_gate_holds_no_lock: the A software gate holds no lock while waiting (a
concurrent landing/lookup completes); FAILS if the wait is under GUARDS or the registry leaf
(PB-9, the same discipline as the guard fault handler).

THE LEDGER / FENCE MUST-FAILS (D1/D2/D4):
contract_pb18_22_the_live_route_records_its_reader (reader>0 on the PLACED serve at the drain;
FAILS with reader=0 if hooked to the L0 copy branch).
contract_pb18_hold_armed_on_ordinal_not_unassigned_fence (a give-back between record and publish
blocked by the provisional hold; FAILS if armed on an unassigned fence).
contract_pb18_ledger_covers_prompt_and_multi_reader (prompt-only reader, two-submission reader,
prompt+draw reader: hold armed to the LAST fence; FAILS under deferred-only single-fence).

THE DEADLOCK / ESCAPE MUST-FAILS (D5):
contract_pb18_hold_excludes_cross_submission_wait; contract_pb18_hold_expiry_snapshots_not_freezes;
contract_pb18_hold_does_not_release_early (refined, sec 3.8).
contract_pb09_guard_wait_holds_no_lock (the fault handler holds no lock while waiting; a
concurrent landing/lookup completes; FAILS if the wait is under GUARDS or the registry leaf).

THE COVERAGE MUST-FAILS (D6):
contract_pb18_third_release_site_hooked; contract_mc2_coverage (each path's positive control).

THE CANARY (the independent detector, carried): contract_pb18_23_gpu_readback_canary_sees_stale_read
(a diagnostic compute pass reads a known part of each chunk at execution into a readback buffer,
the CPU compares with the EXPECTED bytes; FAILS on an injected reuse, PASSES with honest done).
The canary arm is SEPARATE (C-exercise), never the measured arm. Canary FAIL while the book
reports 0 = coverage gap, route closed. NOTE (D3): the canary is SAMPLED, so it cannot establish
full coverage; but the GUARD prevents on every path regardless, so the canary is a cross-check
on the observer, not the admission mechanism. A full-range destination byte compare is the
stronger detector if built (named, the canary arm may use it); the sampled canary plus the guard
is admissible because the guard PREVENTS, the canary DETECTS a residual gap.

BOTH-WITNESSES (LEAN-VERIFICATION-LEVELS-1:24-42): every safety theorem needs a reachable
satisfying witness AND a well-formed violator. The half-1 retake test has both (above). The
(c)(2) guard test has both: the satisfying witness (guard ON, the second write prevented, L
reads V1, C holds V2) and the violator (guard OFF, L reads V2). A must-fail with no attempted
violation (prevented_writes == 0) counts as NOT EXERCISED, never a pass. Nothing here is L5
(L1-L4 at most; L5 implementation refinement and L6 hardware canaries open).

## 5. COUNT FIRST: the first stage (the user's binding decision 2026-12-03, D12)

THE FIRST STAGE IS A COUNT, NOT A LIVE ARM. It does NOT break WT-A1. It measures the two
quantities that decide whether route 1 is worth the sign-off, against the ~0.3-0.6 ms ring prize
(RING COUNT run 085042: ~0.3-0.6 ms fetch wait + up to 1.2 ms land CPU, upper bounds). Switch
VICTORY_HOST_POOL_COUNT=1 (+ the existing VICTORY_RING_BOOK, VICTORY_POOL_COUNT census,
VICTORY_PACE_COUNT). Default off = byte-identical. NO behaviour change, NO title-visible byte
change ON, NO protection change on the title's view B. The WT-A1 sign-off (sec 5.5) is a LATER,
SEPARATE decision made on this data.

### 5.1 (a) THE PROTECT-CALL COST, measured OFF the title path
WHAT IS COUNTED: the cost of the read-only protect calls (VirtualProtect PAGE_READONLY /
PAGE_READWRITE pairs) that route 1 would make on B's held ranges, measured on OUR OWN memory,
NOT the title's:
- A timed dry run on a SCRATCH SEC_COMMIT section view of ours (or on view A itself, which is
  our memory, not the title's), with the same range sizes and the same per-frame held-range
  count the census predicts. The protect pairs are issued on a busy thread pool mimicking the
  title's thread count (the TLB shootdown cost scales with the number of threads that have the
  range mapped; GUESS 5-30 us each, UNMEASURED, WRITE-PREVENTION-ROUTES-1 sec 4).
- The count reads: per-call protect ms (RO set + RW restore), the per-frame held-range count
  (from the census: how many chunks are referenced per submission, coalesced into ranges),
  the coalescing factor (adjacent chunks merged into one protect call), and the total per-frame
  protect cost = per-call cost x ranges-per-frame.
- The shootdown cost is measured WITH the title's threads running (the busy pool), because a
  protect on a range mapped by many threads costs a shootdown across them; an idle measurement
  understates it. The scratch view is mapped by the same number of threads as B would be.
POSITIVE CONTROL (a zero without one proves nothing):
- INSTRUMENT-LIVE: a deliberately LARGE-range protect must measure LARGER than a small-range one
  (the meter responds to a known cost); a no-protect arm must read ~0. If the meter reads the
  same for large and small, it is blind (the cost figure invalid).
- METER-INDEPENDENCE: inject a known CPU delay beside the protect meter; the protect-cost meter
  must NOT rise with the injected delay (it measures protect cost, not general CPU load). NOTE
  (HEAP-PROBE-REVIEW-1 lesson): for a noisy class this control can be VACUOUS (noise > the
  delay); the protect cost is CPU-side and small, so the control uses a delay LARGER than the
  per-class A/A spread (measured first), else the control is reported vacuous and the cost
  figure carries its own A/A spread (the count pre-registers the protect-cost A/A noise).
- The count reports the protect-cost A/A spread (repeat runs) beside the figure, so a cost
  below the noise is reported UNRESOLVED, not zero (the 174 MiB lesson, D8).
WHAT WOULD REFUSE ROUTE 1 (economically): if the per-frame protect cost (at the counted
held-range count, with coalescing) EXCEEDS the ring prize (~0.3-0.6 ms) by a resolved margin,
route 1's guard costs more than the prize it protects -> the live arm is refused economically
(I_Lim cost verdict, NOT impossibility; route 2 alone or a cheaper home named, sec 8). The
count does NOT decide this alone; it feeds the sign-off (sec 5.5) with the cost figure + its
noise.

### 5.2 (b) THE WOULD-BE GUARD FIRES, measured WITHOUT breaking WT-A1 (AN ESTIMATE, D15)
THE LABEL (D15, binding): every figure here is PAGES-DIRTIED-PER-INTERVAL, NOT a fault count and
NOT an exact fault prediction. GetWriteWatch reports the pages MODIFIED SINCE THE LAST RESET,
not individual write attempts (SPEC, the offline mirror memory-management-functions.md: "the
addresses [REDACTED: kit text]"; CODE watch.rs:734 GetWriteWatch with
WRITE_WATCH_FLAG_RESET 720, each asking resets). So:
- THE SAMPLING INTERVAL = the asking cadence: ask_once per submission/flush (host.rs:12002,
  watch.rs:1521), reset each ask. The count reports pages dirtied per asking interval.
- WHAT IT CANNOT RESOLVE: multiple writes to ONE page within an interval COLLAPSE TO ONE (the
  page is reported once). The figure is a LOWER BOUND on write attempts and an ESTIMATE of the
  guard fault rate (each dirtied held page would fault at least once), NOT a 1:1 fault count. A
  burst of N writes to one held page in one interval reads as 1, though the guard would fault N
  times (each store to a RO page faults). The estimate is labelled with this limitation
  wherever it is reported.
- THE SUBSTRATE = the CURRENT PRIVATE substrate (the existing write-watch asking machinery on
  the private write-watched allocations, watch.rs / lowprivate / xmem page pool). MEM_WRITE_WATCH
  is a VirtualAlloc flag (PRIVATE memory; the watch.rs tests allocate
  MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH); it is NOT assumed to transfer to SECTION-BACKED views.
  The count runs on the private substrate (acceptable per the user, PROVIDED the temporal
  resolution is sufficient and the results LABELLED accordingly). The section-backed route-1
  shape's write-watch availability is VERIFIED before relying on it there (sec 5.3 item 5, a
  probe, U_Lim until measured). The count's figures are PRIVATE-SUBSTRATE pages-dirtied
  estimates, NOT section-shape fault predictions.
WHAT IS COUNTED: how often the guard WOULD fire (a title write to a held chunk while its reader
is unfinished), measured through the EXISTING write-watch machinery WITHOUT actually
read-only-ing the title's pages:
- B stays RW (NO protect on B, NO fault, NO wait: WT-A1 KEPT in the count arm). The existing
  write-watch asking (watch.rs ask_once / the told write spans, writer_left / observe_top / the
  extended hooks) already records the dirtied pages per interval. The WOULD-FIRE counter counts,
  for every DIRTIED PAGE overlapping a chunk whose reader is unfinished (reader ordinal >
  finished_now(), ringbook.rs:219/228), one PAGES-DIRTIED-PER-INTERVAL event (labelled, not a
  fault). This is rev2's write-before-fence counter (sec 3.3 item 3) RECAST as a WOULD-FIRE
  ESTIMATE observer: it observes the overlap that the guard WOULD prevent, without preventing it.
- The count reads: pages-dirtied-per-interval overlapping held chunks on the ROAD ladder (the
  road count run, live arm OFF), separated into (i) hooked-writer overlaps (route 2 would
  cooperative-wait, no fault) and (ii) unhooked/inline overlaps (route 1's guard would fault).
  The split uses the writer coverage (sec 3.9): a dirtied page attributed to a hooked writer is
  class (i), else class (ii). The guard fault ESTIMATE is class (ii); the cooperative-wait
  ESTIMATE is class (i). Both are pages-dirtied estimates, not fault counts (D15).
- The count ALSO reads the false-share rate (sec 5.3): a neighbour chunk's legal fill hitting a
  shared guarded page would fault even though the neighbour is not held; counted as
  false_share_would_fire (the chunk size vs the 4 KiB page, sec 5.3).
POSITIVE CONTROL (a zero without one proves nothing):
- INJECTED REWRITE: in the synthetic/test arm, inject a same-hold rewrite of a held chunk (the
  title still holds C, writes V2 without give-back/re-take, reader unfinished). The would_fire
  counter MUST rise (the overlap is seen). FAILS today if the counter is blind to an in-place
  rewrite (neither take nor give-back, rev2's hole). This is the positive that proves the
  counter SEES the hazard the guard would prevent.
- INJECTED NEIGHBOUR FILL: inject a legal fill of a neighbour chunk sharing a guarded page;
  false_share_would_fire MUST rise.
- The write-watch's OWN positive (a known write booked, the existing instrument-live matrix):
  every zero counter has a positive at the same spot.
- The intra-frame retake positive (carried): an injected intra-frame give-back-and-retake is
  counted (the road ladder's retake_before_fence).
WHAT WOULD REFUSE ROUTE 1: if the pages-dirtied fault ESTIMATE (class ii) + false_share_would_fire
is LARGE on the road (the guard would fault often, each fault a WT-A1 deviation + a wait for the
fence), the guard's pacing cost (fault wait ms x the estimated rate) exceeds the prize -> route 1
refused economically, or write-once is DISPROVEN (the title does rewrite held chunks) so the
guard fires often and the "almost never fires" PERFORMANCE HYPOTHESIS fails (D16). The count
measures the ESTIMATE (pages-dirtied-per-interval, with the collapse limitation, D15); the
sign-off (sec 5.5) judges it, treating the figure as a lower-bound estimate, not an exact fault
count. If the estimate is ZERO with every positive fired, write-once is SUPPORTED (inductive
evidence, U_Lim, NOT a proof, D3) and the guard would almost never fire (the hypothesis holds);
the guard still PREVENTS (it is the mechanism, correct even when the title does something
unexpected, D16), write-once only predicts the cost. A zero estimate is NOT proof of zero faults
(the interval collapses bursts, D15); it is evidence the hypothesis is plausible, labelled.

### 5.3 THE COUNT'S ANSWERS TO THE OPUS PASS'S U_Lim UNKNOWNS (decide whether route 1 is worth the sign-off)
Each says what the count reads and what result would refuse route 1.
1. FREE 185 MiB BELOW 4 GiB FOR VIEW A (U_Lim, WRITE-PREVENTION-ROUTES-1 sec 4):
   - WHAT THE COUNT READS: a VirtualQuery walk of the below-4GiB VA space at pool-make time,
     finding free spans >= 185 MiB with the 2 MiB alignment make needs (address_range(flags) ∩
     below-2^37 ∩ 2 MiB). The census reports the largest free below-4GiB span and whether a
     185 MiB aligned span exists. POSITIVE: a known free span (a deliberately reserved-then-
     released hole) is measured at its size.
   - WHAT REFUSES ROUTE 1: if NO free 185 MiB below 4 GiB exists, view A cannot be placed below
     4 GiB (open_section refuses a view above 4 GiB, inplace.rs:302-303). The FALLBACK is opening
     on the SECTION itself (OpenExistingHeapFromFileMapping, inplace.rs:284), which leaks commit
     past the process (~239 MB per 256 MiB, MEASURED). The count reads the commit budget
     (available_physical_ram, host.rs:156; the process commit ~27-28 GB on this 32 GB PC). If the
     fallback's leak is unacceptable (the commit budget cannot afford it), route 1 is refused
     for THIS build (I_Lim of VA room / commit budget, NOT H_Lim; a smaller unit or a different
     home named, sec 8). The fallback is a COST, not a block (the Opus pass's ruling carried).
2. CHUNK SIZE + NEIGHBOUR CHUNKS SHARING A GUARDED PAGE (U_Lim, the false-fire rate):
   - WHAT THE COUNT READS: the chunk size from the title global CHUNK_SIZE (ringhook.rs:37,
     0x75df1cc) at runtime; the ring start/length (RING_START 0x75df138, RING_LEN 0x75df1d0).
     The count computes how many adjacent chunks share a 4 KiB guard page: if chunk_size < 4096
     or chunk_size is not a multiple of 4096, neighbours share a page; the count reports the
     share factor (chunks per page) and the false_share_would_fire rate (a neighbour's legal
     fill hitting a held chunk's guarded page, sec 5.2). POSITIVE: an injected neighbour fill
     counted (sec 5.2).
   - WHAT REFUSES ROUTE 1: if the false-share rate is LARGE (many neighbours share a guarded
     page, so a legal fill of an unheld neighbour faults on the held chunk's page), the guard's
     false-fire stalls exceed the prize. The cure is COALESCING (guard whole pages covering
     adjacent held chunks together) or sub-page handling; if chunk_size is small relative to
     4096 the false-fire rate is high and route 1 needs page-granular coalescing (named, I_Lim)
     or is refused economically. The count sets the coalescing requirement.
3. THE TITLE SEES THE POOL CHANGE FROM PRIVATE TO MAPPED (U_Lim, SILENT):
   - WHAT THE COUNT READS: the title's VirtualQuery / VirtualProtect calls on the pool region
     (the census hooks, rev2 Stage A: VirtualProtect reachability, protect/release/decommit
     calls). A query of the region TYPE (MEM_PRIVATE vs MEM_MAPPED) is observable: route 1
     changes the pool from MEM_PRIVATE (rev2's private allocation) to MEM_MAPPED (a section
     view). The count reads whether the title queries the region type and whether any call
     branches on it. POSITIVE: an injected query on the pool region counted.
   - WHAT REFUSES ROUTE 1: if the title BRANCHES on the region type (a query whose result changes
     its behaviour, e.g. a MEM_PRIVATE assumption), the change is title-visible beyond timing
     and needs sign-off or a refusal. SILENT (the kit does not guarantee the region type of a
     graphics reservation), counted before the guard (sec 5.5). If the title only queries
     protection/size (not type), the change is invisible (KEPT by observation, still SILENT,
     counted). The count decides the label.
4. OPENING HEAP A WHILE B CARRIES A GUARD TRIPS PB-16 (U_Lim):
   - WHAT THE COUNT READS / TESTS: PB-16 (zero-copy.md:70-72) restore RW before opening so a
     stale guard does not split the region; a guard-RO page makes the whole-region query refuse.
     The MEASURED 13/13 (MAX-ZEROCOPY0 row 2) set guards AFTER the open. The count/test orders
     OPEN FIRST (heap on A), GUARD AFTER (on B), and tests the reverse: open A while B already
     carries a guard -> does the whole-region query (private_whole on A, or the open's region
     check) refuse? POSITIVE (the must-fail): a guard-before-open attempt that MUST refuse (or
     the open must be ordered first).
   - WHAT REFUSES ROUTE 1: if opening A under a standing B guard FAILS (the whole-region query
     refuses, PB-16), the design MUST order open-before-guard (it does, sec 3.1/3.7); if even
     open-before-guard fails on our driver (a U_Lim the test resolves), route 1 is refused for
     this build (I_Lim, a different open order or home named). The design orders open-first and
     the test confirms it; the count runs the test as a Stage A output (a local host/card test,
     no game).
5. MEM_WRITE_WATCH / GetWriteWatch ON THE SECTION-BACKED SHAPE (U_Lim, D15):
   - WHAT THE COUNT READS / TESTS: whether the write-watch machinery transfers to the route-1
     section-backed view. MEM_WRITE_WATCH is documented as a VirtualAlloc flag (PRIVATE memory);
     a section view is mapped (MapViewOfFile3), not VirtualAlloc'd with MEM_WRITE_WATCH. The
     probe: create a SEC_COMMIT section, map a view, attempt GetWriteWatch / ResetWriteWatch on
     it (and attempt to allocate a write-watched region over the section pages if the API allows),
     and report whether the kernel tracks writes on the section-backed view. POSITIVE: a known
     write to a private MEM_WRITE_WATCH allocation IS reported (the existing machinery's
     positive); the section-shape probe compares against it.
   - WHAT REFUSES RELIANCE: if GetWriteWatch does NOT track the section-backed view (returns
     failure or names 0 for a known write), the would-fire count CANNOT run on the route-1 shape;
     it stays on the PRIVATE substrate (acceptable per the user, D15) and the figures are
     labelled PRIVATE-SUBSTRATE estimates, NOT section-shape fault predictions. The guard itself
     (route 1) does NOT depend on write-watch (it is page protection, not watch); only the
     observational count's substrate is affected. So a negative probe does NOT refuse route 1's
     mechanism, it refuses using the section shape for the COUNT (the count uses the private
     substrate, labelled). U_Lim until the probe runs; the design does NOT assume transfer.

### 5.4 THE ECONOMIC COMPARISON (the count feeds the sign-off)
The count compares (a) the per-frame protect cost (sec 5.1) + (b) the would-fire pacing cost
(fault wait ms x class-ii rate + cooperative-wait ms x class-i rate + false-share stalls, sec
5.2/5.3) against the ~0.3-0.6 ms ring prize. This is the PER-CHUNK MECHANISM's cost on the RING,
NOT the whole-buffer economic case (that is the bus probe, C-exercise, sec 6). The count's
output: a cost figure WITH its A/A noise (D8 lesson), the would-fire rate WITH its positives,
the U_Lim answers (sec 5.3). If the mechanism cost exceeds the ring prize by a resolved margin,
route 1 is refused economically for the ring (I_Lim); the whole-buffer case is separately
directionally net-negative (D8). The count does NOT admit anything; it feeds the sign-off.

### 5.5 THE WT-A1 SIGN-OFF GATE (LATER, SEPARATE, kept distinct from the count)
THE COUNT IS NOT THE SIGN-OFF. The user's decision (2026-12-03, binding): COUNT FIRST, THEN SIGN
OFF. The first stage (sec 5.1-5.4) breaks NO WT-A1 (B stays RW, protect cost off the title path).
The WT-A1 sign-off is a LATER, SEPARATE decision made on the count data:
- THE ASK (after the count, NOT before): "Route 1's guard makes a title write to a held chunk
  fault and wait for the consuming fence (a WT-A1 deviation, zero-copy.md:213-214); route 2's
  cooperative wait makes a hooked writer wait (a WT-A1 deviation, no fault). The count measured
  the protect cost (sec 5.1, with noise), the would-fire rate (sec 5.2, with positives), the
  false-share rate and the U_Lim answers (sec 5.3). On that data I ask sign-off to BUILD AND
  EXERCISE the guard arm (VICTORY_PB18_HOLD, opt-in, default off), reporting the deviation count
  (prevented_writes, cooperative_waits, fault wait ms) and the picture. I do NOT ask to flip any
  default. I do NOT ask to admit the live arm (that is C-live-admission, sec 6, after the
  mechanism is built, exercised, its must-fails demonstrated, the net prize measured, and a
  picture pass on both arms)."
- THE SIGN-OFF IS SEPARATE FROM C-build / C-exercise / C-live-admission (the three-way split,
  C14): the WT-A1 sign-off authorizes the DEVIATION (the guard arm); C-build authorizes building
  the mechanism blind; C-exercise authorizes exercising it; C-live-admission authorizes normal
  operation. The WT-A1 sign-off is a precondition of the guard arm's C-exercise (the deviation
  runs only with sign-off), NOT of the count (which deviates nothing).
- NO LIVE ARM THAT BREAKS WT-A1 IS DESIGNED FOR ADMISSION HERE. The mechanism (sec 3) is designed
  (UNBUILT, I_Lim) but its live arm waits on the count + the sign-off. The count stage is the
  only thing buildable now (after the text fixes + review).

## 6. STAGES M1-M5 (the three-way C split, C14; gate 6 fix D7; NET pre-filter; M2 wiring D9)

Every stage: independent review of the diff (not its author), MAX reads it before any run,
tools/check.py NO NEW FAILURES (quote its line), the lock gated before a measured run. Agents
never launch or wait on a run; MAX merges ONE exe and runs ONE A/B. Nothing that holds or stores
game memory runs before review. THE FIVE MILESTONES (NOT expanded, C14/D13): M1 = A (count),
M2 = B (registry), M3 = C-build, M4 = C-exercise, M5 = C-live-admission. Stage D stays DESCOPED
research, not a new milestone.

M1 = STAGE A (COUNT ONLY, one commit, BUILDABLE after the text fixes + review):
VICTORY_HOST_POOL_COUNT=1 (+ VICTORY_RING_BOOK, VICTORY_POOL_COUNT census, VICTORY_PACE_COUNT).
Default off = byte-identical. NO behaviour change, NO title-visible byte change ON, NO WT-A1
deviation (B stays RW). Files: xmem.rs (reservation candidate capture + diag; split/commit/map/
protect/free census hooks, count only), hostpool.rs (census book, counters, line), backing.rs
(owner registry READ-ONLY: stamp at open + remap gen++ bookkeeping, NO consumer refusal, G3-style
would-mismatch count), ringhook.rs/ringbook.rs (extend writer coverage count-only; the
placed-serve reader point at the drain host.rs:14253 + the would-fire counter + the provisional
hold ledger, COUNT-ONLY: the ledger records but the give-back hold does NOT block in the count
arm, the guard does NOT protect B), shadow.rs/host.rs (pool share of guard/asking/compare/copy,
read census; the protect-cost dry run on scratch/A, sec 5.1), pace-count + event ladder
(run-ahead, done-signal honesty, the INTRA-FRAME retake count).
Counts: the ACTUAL reservation shape/site/size (raw kind/flags/protect/base-null/placeholder);
the reserve-time cache protect (MEM-A17 label); the five-piece split offsets/protects;
map/remap/unmap/alias rates + content-bearing source pages; CopyPageMappingsX pool hits;
DirectStorage destinations over pool pages; VirtualProtect reachability + the region-type query
census (sec 5.3 item 3); protect/release/decommit calls; the pool's share of guard faults /
asking ms / compare ms / copy MB; OUR CPU reads of the pool by kind; writer coverage (book vs
guard faults, per-path positive controls); run-ahead depth + event ladder rungs + the INTRA-FRAME
give-back-and-retake count; the hook cost; the cached-shadow window; THE PROTECT-CALL COST (sec
5.1, off the title path, with A/A noise + positives); THE WOULD-FIRE RATE (sec 5.2, through the
write-watch, B RW, with injected positives); THE U_Lim ANSWERS (sec 5.3: low-VA room, chunk size
/ false share, region-type visibility, the PB-16 open-order test).
THE INSTRUMENT-LIVE MATRIX: every zero counter has a positive at the same spot. THE ROAD LADDER
RUN (a road count run, ladder + run-ahead + intra-frame retake + would-fire, recorder on, live
arm OFF, B RW) is a Stage A output / C-exercise gate. THE RelevantDone IDENTIFICATION PROCEDURE:
run it; output a validated candidate or an honest refusal; SEPARATE inter-frame from intra-frame
(C3). Stage A DOES NOT decide pieces 3/4 (the CPU census cannot see GPU traffic, PB-13); defaults
them REFUSED, names the GPU-side bus probe.
Must-fail: contract_mc2_coverage, contract_mc3_off_inert, contract_g3_readonly_registry_no_refusal,
contract_wt1_count_stage_title_store_no_fault_no_wait (the count arm breaks no WT-A1),
contract_pb18_22_the_live_route_records_its_reader (the drain records on the placed serve,
count-only), contract_pb18_c2_would_fire_counter_sees_injected_rewrite (the would-fire positive).
Positive: a deliberately aliased page counted; a known write booked; each counter's
instrument-live positive; the injected intra-frame retake counted; the injected same-hold
rewrite raises would_fire; the protect-cost meter responds to a known large range.

M2 = STAGE B (OWNER REGISTRY REFUSAL, one commit, the FIRST behaviour change WHEN ITS SWITCH IS
ON): VICTORY_BACKING_OWNER=1 (default off = byte-identical). The registry refusal active for ALL
homes, co-owned with ALLOC order 1's gen. Fixes the competing-owner hazard (private_whole
inplace.rs:737-747 has no owner check; try_open_low_l0_dma can open a SECOND heap on a pool
range); may fix the pre-existing placeonion Drop/STATS underflow. THIS IS A BEHAVIOUR CHANGE: a
second home on an owned range REFUSED (fail-closed to copy, PREFER COPY when the first owner's
serve is an unadmitted direct read). GATED on: Stage A's registry census read (G3 would-mismatch
rate), independent review, MAX read. It is a correctness fix INDEPENDENT of gate 4a AND of the
per-chunk mechanism AND of the WT-A1 sign-off; it does NOT require them.
Must-fail: contract_pb03_second_home_on_owned_range_refused, contract_pb04_remap_invalidates_ownership,
contract_pb08_borrower_keeps_backing, contract_pb09_registry_retire_wait_outside_leaf (C5).
Positive: one owner resolves in both paths; the in-flight borrower keeps its backing; the lookup
completes during the let-go wait. Files: backing.rs, inplace.rs, shadow.rs, placeonion.rs/
placegarlic.rs, xmem/lowprivate.rs, watch.rs (the remap/free hooks bump gen + retire under the
LEAF, the let-go wait OUTSIDE the leaf).

M3 = C-BUILD (build the experimental mechanism blind, behind a switch, off by default; one
commit): VICTORY_HOST_POOL=1 + VICTORY_PB18_HOLD=1 (default off = byte-identical). The make
answers the reservation with ONE SEC_COMMIT section, view B at the reservation, view A below 4
GiB opened as one heap (route 1, sec 3.1), the contract-preserving no-ops (rev2 sec 3.4), the
placed_card serve infrastructure, the copy-out fallback (rev2 sec 3.2, unconditional RO window),
the per-chunk mechanism (sec 3: the reader point at the drain, the ordinal/fence ledger, the
give-back hold, the title-view guard + route 2 cooperative wait, the would-fire counter), the GPU
readback canary arm infrastructure. THE LIVE UNIT IS THE REGISTERED BUFFER (ring+3/4, 0xae00000)
or the whole 0xb900000 reservation, NOT the ring alone (PB-6 whole-buffer eligibility). NO
in-region hybrid. THE GUARD ARM (the WT-A1 deviation) runs in C-exercise ONLY with the WT-A1
sign-off (sec 5.5); C-build builds it blind, default off.
GATED ON (all producible by the stages/text that PRECEDE the build, NOT circular, D7):
  1. Stage A census: alias/content/CopyPageMappingsX/DirectStorage answers safe (else
     refuse/copy-in); the region-type query census (sec 5.3 item 3); the low-VA room + commit
     budget (sec 5.3 item 1); the chunk size / false-share (sec 5.3 item 2); the PB-16 open-order
     test (sec 5.3 item 4).
  2. Stage B registry IN (exclusive ownership, no second heap).
  3. The per-chunk mechanism DESIGNED + REFUTED (this revision + its independent re-refute): a
     TEXT gate, producible before the build.
  4. The ROAD LADDER (Stage A count run, live arm OFF, B RW): 0 confirmed hazardous reuse on the
     ROAD, the intra-frame retake count, the would-fire rate (with positives), the RelevantDone
     procedure output.
  5. The NET PRE-FILTER (Stage A count, D9/D13): the pool's GROSS asking+guard+compare share
     MINUS the directional live bus cost at the real multiplicity > 0 for an ELIGIBLE unit (a
     NET pre-filter, NOT the gross ms bar alone). The gross ms bar (> 1.5 ms) is a CPU-share
     COUNT pre-filter (no picture arms, D9); the NET pre-filter subtracts the bus cost. The
     174 MiB bus cost is DIRECTIONAL (magnitude unresolved, D8); the pre-filter uses the
     directional bound and the census multiplicity, and reports UNRESOLVED where the noise
     dominates. C-build gates on the NET pre-filter, not the gross bar (the gross bar could
     green-light a net-negative build, refute-2 attack 8).
  6. The PACING-ONLY cost/sign-off (sub OFF, Arms 1/2, D7): producible before C-build
     (VICTORY_FRAME_THROTTLE is an existing switch). The sub-ON pacing arms (3/4) are C-exercise
     OUTPUTS, NOT C-build gates (the four-arm sub-ON gate was circular, struck).
  7. The observer counts (epoch_violations, would_fire) from the ringbook observer (hooks the
     title's ring operations regardless of serve route): Stage A outputs.
  8. The writer/release coverage ENUMERATION + hook build (sec 3.9, including the third release
     site found and hooked): its establishment is a C-exercise output (the road ladder with the
     extended hooks); the enumeration + hook build is a Stage A / C-build text+count gate.
  9. THE WT-A1 SIGN-OFF (sec 5.5) for the GUARD ARM's exercise: a SEPARATE decision on the count
     data. C-build builds the guard blind (default off) without it; the guard arm RUNS in
     C-exercise only with it. The count (M1) needs no sign-off (it deviates nothing).
"NOT built blind" applies to these TEXT/census gates. The canary and bus probe are NOT C-build
gates (they need the built serve); they are C-exercise outputs (C6 fixes the circularity).
Must-fail (the build's own controls, synthetic/off): contract_mc1_window (G-12),
contract_mc3_off_byte_identical (incl the export), contract_mc4_one_allocation,
contract_mc5_no_ops + calls-seen, contract_mc8_content_map, contract_mc9_cache_property,
contract_mc10_alias, contract_mc11_per_region_fallback, contract_pb12_13_write_survives_fallback,
contract_pb12_13_during_window_write_survives (C4), contract_mem14_map_shows_pages,
contract_mem19_14_scatter_per_address, contract_mem10_14_protect_old,
contract_pb11_14_release_keeps_class, contract_pb17_14_store_after_commit_succeeds,
contract_pb14_view_a_below_4gib, contract_pb16_open_before_guard,
contract_pb18_intra_frame_retake_not_prevented_by_origin_gate (synthetic),
contract_pb18_per_chunk_hold_prevents_intra_frame_retake (synthetic),
contract_pb18_c2_second_write_prevented_by_title_view_guard (synthetic),
contract_pb18_c2_write_once_alone_cannot_admit,
contract_pb18_c2_in_place_rewrite_of_held_chunk_prevented,
contract_pb18_22_the_live_route_records_its_reader,
contract_pb18_hold_armed_on_ordinal_not_unassigned_fence,
contract_pb18_ledger_covers_prompt_and_multi_reader,
contract_pb18_atomic_protect_then_check_then_record,
contract_pb18_hold_excludes_cross_submission_wait,
contract_pb18_hold_expiry_snapshots_not_freezes, contract_pb18_third_release_site_hooked,
contract_pb09_registry_retire_wait_outside_leaf, contract_pb09_guard_wait_holds_no_lock,
contract_cbuild_gates_producible_before_build (the gate-dependency check, D7),
contract_pb18_c2_shared_page_refcount (D14), contract_pb18_c2_layer_write_through_a_gated (D14),
contract_pb18_c2_writable_alias_enumerated (D14), contract_pb18_c2_alias_gate_holds_no_lock (D14).

M4 = C-EXERCISE (exercise the built mechanism under CONTROLLED conditions, gather evidence,
DECLARE NOTHING SAFE; separate diagnostic arms, NEVER the measured arm): run C-build in SEPARATE
arms:
  - The GPU READBACK CANARY arm (the live read of the substituted unit witnessed, expected bytes;
    each with its injected positive control). PRODUCED here, not a C-build gate (C6).
  - The PIECES 3/4 BUS-COST PROBE arm (an intervene A/B, Coz cannot speed a card-bound wait; the
    live bus-read cost of 3/4). PRODUCED here. If it refuses 3/4 (many-times), whole-buffer
    granularity means the registered buffer is NOT substituted, the ring does NOT gain the
    direct read.
  - The GUARD ARM (the WT-A1 deviation, WITH the sign-off sec 5.5): the title-view guard ON,
    route 2 in front; the prevented_writes / cooperative_waits / fault wait ms counted; the
    (c)(2) prevention must-fails demonstrated on the built mechanism (sec 4); the false-share
    rate measured live. The hold-ON live serve picture judged (M2).
  - The ROAD LADDER WITH LIVE arm (the would-fire rate on the road with the live serve ON in a
    diagnostic arm; the intra-frame retake count; the coverage establishment with the extended
    hooks; write-once SUPPORTED or DISPROVEN as inductive evidence, U_Lim, never the admission
    mechanism, D3).
  - The HOLD MUST-FAIL arm (the intra-frame test on the built mechanism: hold OFF permits even
    with gate ON, hold ON prevents; the cross-submission deadlock exclusion; the
    snapshot-on-expiry escape; the independent card resume, D10).
  - The SUB-ON PACING arms (3/4, D7): the four-arm pacing split completed here (Arms 3/4 need
    substitution ON = C-build built); the per-chunk mechanism's pacing cost ON ITS OWN (hold/guard
    ON vs OFF, sub ON), never netted against the placement win.
  - The PICTURE VERDICT arm (M2): the hold-ON live serve picture-correct (RT flicker, skinning
    faces) at the shop AND the road; the hold-OFF live serve flashes (disqualified as a
    reference); the picture-correct reference arm identified.
  - The HIDDEN-COST arm (C7): the deferred copy-back work counted on the UNIFIED_BACK=0 / explicit
    arm, both arms picture-correct (M2).
C-exercise OUTPUTS are the evidence; C-exercise does NOT admit the mechanism. It is gated on
C-build IN (the switch built, off by default) + independent review + MAX read + the WT-A1
sign-off for the guard arm. Each arm: GAME-LOCK, recorder on, save backed up, mark KEEP, stop
when answered, the missing-line gate.

M5 = C-LIVE-ADMISSION (admit into NORMAL operation; the THIRD decision, gated on the C-exercise
outputs): the live serve is ADMITTED (still opt-in, default off, sign-off) ONLY IF ALL OF:
  1. The GPU readback canary arm CLEAN (each injected control fired).
  2. The pieces 3/4 bus probe ADMITS live serve (else no substitution, no prize).
  3. The (c)(2) PREVENTION DEMONSTRATED: the guard prevents a second write on every path
     (contract_pb18_c2_second_write_prevented_by_title_view_guard, the prevention witness, NOT a
     retrospective zero); write-once alone CANNOT admit (D3). The would-fire rate measured, the
     coverage established (the third release site hooked), the canary cross-check clean.
  4. The per-chunk hold must-fail DEMONSTRATED (hold OFF permits even with gate ON, hold ON
     prevents; the cross-submission exclusion; the snapshot-on-expiry escape, no freeze).
  5. The epoch witness clean (epoch_violations=0, would_fire counted with positives, canary
     clean, positives fired).
  6. The NET prize measured: the matched-draws CI excludes 0 at the shop AND no card-bound
     regression at the heavy spot, the NET = CPU share - bus cost - mechanism pacing cost (NOT
     the gross ms bar).
  7. A PICTURE PASS ON BOTH ARMS (M2/C13/D9): the hold-ON live serve AND the picture-correct
     reference both RT-flicker-pass + skinning-faces-pass at BOTH spots; the ms delta admissible
     ONLY after this; an arm that flashes is DISQUALIFIED, its ms win NOT credited; the report
     names which arm failed if one did. (M2 binds the TOTAL A/B here, NOT the count, D9.)
  8. The pacing/hold/guard cost acceptable ON ITS OWN (user sign-off, SILENT/deviation); the
     WT-A1 deviation sign-off (sec 5.5) in force.
  9. Give-ups=0 on the road for gate as a coarse bound (or the residual named); the hold's
     snapshot-on-expiry escape counted (hold_over_bound=0 or the unit REGRESSED, no freeze).
If any fails: the live arm is REFUSED (I_Lim cost/risk verdict, NOT impossibility); the count +
substrate + registry + no-op + fallback + hold/guard machinery still hand back; the registered
buffer stays old-shape, the ring does NOT gain the direct read. HT-GATE-INDEP: no favourable
probe or pacing arm closes a correctness gate; the four correctness gates (registry, copy-out,
PB-18 admission, no-ops) stay OPEN regardless of any performance result.

STAGE D (DESCOPED / RESEARCH, NOT a new milestone, NOT built until C-live-admission is judged):
the per-range serve (a lookup keyed by the RUN's range, not the buffer key, so a run inside the
substituted range is served live while a crossing run still copies; the range-aware cached
shadow; I_Lim, its own correctness burden, contract_pb15_14/15/16); the whole-block end-state;
pieces 0/1 graduation; the instruction-book route. This is the route that would capture the
CHEAP part (the ring alone) IF whole-buffer granularity is ever relaxed (sec 8). NOT expanded
into the roadmap now (C14/D13).

THE FIRST BEHAVIOUR STAGE: M2 = Stage B (the registry refusal). C-build is the first that changes
TITLE-VISIBLE MEMORY (the reservation substituted, the live serve infrastructure), but it is NOT
admitted until C-live-admission. C-exercise gathers evidence without admitting. The COUNT (M1)
breaks nothing (B RW, no deviation). All default OFF byte-identical. Gate 4a (the per-chunk
mechanism) gates C-live-admission, NOT Stage B. The WT-A1 sign-off gates the guard arm's
C-exercise, NOT the count.

THE IN-GAME JUDGEMENT PLAN for MAX (carried rev2 sec 7, M2 picture-correct reference): one exe,
one A/B per graduated unit, live ABAB in one launch (first phase = all new switches off). SPOTS:
SHOP front (-2029.14,-5326.99,5.98,0) noon 256 lists save data-9376 (the canonical fps bar,
MATCHED DRAWS, ab.py fit, camera held, within 5%); ROAD (-2292,-5547,3,0) clock 12 on foot 256
lists; a HEAVY/card-bound spot at matched draws + the CARD METER (the bus-read cost needs an
intervene A/B, Coz cannot speed a card-bound wait). ARMS: the pacing-only split (Arms 1/2, sub
OFF) for the C-build gate 6; the sub-ON arms 3/4 + the hold/guard ON/OFF (sub ON) in C-exercise;
the substitution A/B (OFF vs ON) matched draws ABAB. MOVE my-settings.txt ASIDE FOR BOTH ARMS,
set the SAME substrate switches explicitly in both, check env.txt of every arm. The GPU readback
canary is a SEPARATE arm, NEVER the measured arm. The HIDDEN-COST arm (UNIFIED_BACK=0) separate.
mc_ab_arms_differ_only_by_the_route_switch. THE PICTURE-CORRECT REFERENCE GATE (M2): BEFORE any
ms delta is admissible, BOTH arms PICTURE-CORRECT (RT flicker pass, skinning faces pass) at BOTH
spots; an arm that FLASHES is DISQUALIFIED, its ms win NOT credited; the report carries the
picture verdict alongside the ms and names the failed arm. The hold-OFF live-serve arm (the
measured-FAIL config) flashes -> disqualified; the valid reference is the old copy route or the
hold-ON serve IF picture-correct. Neither the probe nor the exp4 frame line is a valid
total-frame reference. HARD PICTURE GOALS (pass/fail at BOTH spots, EVERY arm, PAIRED with
mechanism checks; a clean picture is NOT a pass without the mechanism checks): SKINNING FACES
(no stale-byte skinning; "not visible" stated where no faces), RT FLICKER (no ray-traced
lighting/reflection flicker; the rt arm forces the safe pair unified_back). ROAD ARTIFACT
NON-ATTRIBUTION: the road artifact is OPEN and UNATTRIBUTED; this design does NOT claim the
substitution causes or fixes it; run BOTH counter sets (late-upload vs ladder/epoch) at the
artifact frame before any attribution. THE MISSING-LINE GATE: the exp json carries the log
filter + each count's target; the run script greps the first 60 s for each expected line and
STOP-RUNs (void) if one is missing.

## 7. KILL SEQUENCES (carried K1-K18, classified; K3/K6/K17 revised for the guard route)

- K1 CPU reads the ring in CARD memory -> 800+ ms frames (THEIRS). A MEASURED PCIe cost fact, NOT
  a limitation this route meets (the pool is HOST PC memory). Handled by construction. Not H_Lim.
- K2 Allocation outside address_range(flags) or >= 2^37 -> truncated 32-bit request / shaders
  read zeros. I_Lim. Fix: address_range(flags) ∩ below-2^37 ∩ 2 MiB alignment, refuse+free if
  outside (G-12 NO WAIVER). Handled. View A also below 4 GiB (sec 5.3 item 1).
- K3 Title runs ahead -> reuses a ring slot before the card reads it -> road quilt. I_Lim +
  U_Lim. REVISED (D0): the fix is the PER-CHUNK HOLD (c)(1) + the TITLE-VIEW GUARD (c)(2), NOT
  frame-level gate (the frozen contract refutes gate as a per-chunk preventer) and NOT write-once
  (demoted). Gate is at most a coarse inter-frame bound. NOT H_Lim; keep attempting.
- K4 A missed writer -> book blind -> epoch unproven. I_Lim (hook coverage). REVISED (D6): the
  GUARD prevents on every path regardless of coverage, so a coverage gap means an unhooked
  writer FAULTS (counted, prevented), not a silent stale read. The full set (sec 3.9) + per-path
  positive control + the canary cross-check + the would-fire counter. contract_mc2_coverage. The
  third release site MUST be found for the hold to cover every give-back.
- K5 A map no-op loses content-bearing pages. U_Lim. Fix: census counts; copy-in or refuse
  (contract_mem14_a_map_shows_the_pages_it_maps). Not a wall.
- K6 VirtualProtect/release/decommit on the pool under a STANDING heap -> error 87. I_Lim
  (RE-LABELLED, D0): the lock is on the OPENED VA RANGE (view A), not the physical pages; the
  TITLE's view B of the same section is protectable (MEASURED 13/13). Fix: route 1 guards B (a
  different view), A stays locked; the copy-out lets the heap go first (the error-87 cure for
  A's own release). Per-chunk write protection is BUILDABLE on B (the new basis), NOT
  error-87-blocked as rev2 claimed. The old "write-once is the only buildable (c)(2) route"
  WITHDRAWN. NOT H_Lim.
- K7 Put-back landing overwrites newer title writes (RING-PUTBACK-1, MEASURED 0.02-0.06 MB/frame).
  I_Lim. Fix: placed_card removes fetch/land for the served unit; a refused-live unit stays
  old-shape with the GENERAL title-wins merge + the CAS (NOT GPU_RO_LEAVES); the in-region hybrid
  STRUCK. Layer writes go through A, never B (contract_pb18_c2_layer_write_never_hits_title_guard).
- K8 Double heap. I_Lim. Fix: the owner registry refuses a second home; try_open_low_l0_dma
  consults it; private_whole alone insufficient. contract_pb03. The host two-heap willingness
  U_Lim.
- K9 An aliased pool page (INCLUDING CopyPageMappingsX). I_Lim/U_Lim. Fix: census counts; refuse/
  give-back if any (contract_mc10_alias). PB-2/MEM-A16. Route 1's section is coherent across A
  and B (MEASURED), but a THIRD alias (the title maps a pool page elsewhere) still refuses.
- K10 The substitution answers the reservation but the registration/commit expects a
  placeholder. U_Lim. Fix: census confirms the raw kind; the make-before-no-op ordering; refuse
  on shape mismatch. The registrations key on the ASKED kind (C8).
- K11 One-time open cost / resident memory over budget. I_Lim. Fix: budget refusal, counted;
  SEC_COMMIT charges the whole section at creation (MEASURED row 4, +185 MB commit); the
  section-itself fallback leaks commit past exit (~239 MB per 256 MiB, sec 5.3 item 1); the
  count reads the commit budget. +185 MB affordable but counted.
- K12 The watch silent at whole-pool scale (residual copy arm). U_Lim. The direct read needs no
  watch. Not a wall for this route.
- K13 A GPU-writable piece (3/4) served live in host read/written MANY times a frame -> bus crawl
  (THEIRS 91-100 ms). I_Lim/U_Lim (access frequency unmeasured; the CPU census CANNOT see it,
  PB-13). Fix: the GPU-side bus probe (C-exercise) measures it; REFUSE live serve for a
  many-times piece; the copy route keeps declared landings + the title-wins merge.
  contract_mc11.
- K14 The ledger/book interface mismatches. I_Lim. Fix: the shared Piece-record region id, the
  co-owned states, the co-owned AllocRecord v1 + owner registry (ONE record), per-region
  fallback at the registered-buffer granularity. The ordinal/fence ledger (sec 3.3/3.4) keys on
  the real consuming fence per reader.
- K15 The epoch gate INERT on the live route (reader set only by live_pages, the copy path; an
  in-place rewrite is neither take nor give-back). I_Lim. REVISED (D1/D6): the reader point is
  the placed-serve drain (host.rs:14253), NOT live_pages; the in-place rewrite is PREVENTED by
  the guard, not just counted. contract_pb18_22 / _c2_in_place_rewrite_prevented / _23.
- K16 The Drop/STATS underflow (placeonion placed_for returns heap Some, never adds inplace
  STATS, Drop calls gone, fetch_sub WRAPS; ALREADY LIVE for placeonion). I_Lim. Fix: the pool
  uses placed_card (heap None, no gone on Drop); the registry stage may make gone saturating or
  count onion placements. Not H_Lim.
- K17 The preventing mechanism's coverage gap. REVISED (D0/D6): gate governs origin only (NOT
  flip, NOT compute/DMA, NOT the intra-frame chunk recycling); writer_n T-2 writers only. The
  PER-CHUNK HOLD + GUARD govern the specific chunk regardless of frame signal; the ledger
  records EVERY consuming fence (compute/DMA/prompt gear.fence included, sec 3.4); the guard
  prevents on every write path regardless of writer coverage. I_Lim/U_Lim (RelevantDone
  unidentified, the would-fire rate unmeasured). GATE 4a OPEN until the mechanism is built,
  exercised, admitted. contract_pb18_intra_frame_retake_not_prevented_by_origin_gate.
- K18 The early return at the alloc site skips the eight registrations -> the GPU-RO gate goes
  blind. I_Lim. Fix: substitute-and-continue; the eight run on the RESERVATION (C8); the
  per-piece commits take 166-172 (memclass at 171). HT-NOOP-SEMANTICS.
Every limit I_Lim or U_Lim except PB-13 (the ONLY H_Lim, handled by exclusion + declaration).
None declared impossible; parked branches parked for cost/risk/unknown. The former H_Lim labels
on error 87 / PB-6 one-allocation / the 2^37 directory reach RE-LABELLED I_Lim with measured
evidence and in-tree workaround. The ~40 MB/s CPU read of card memory is a MEASURED PCIe cost
fact the route AVOIDS by construction (PC memory), not a route H_Lim.

## 8. WHAT REMAINS UNKNOWN (U_Lim register) + THE ECONOMIC FALSIFIERS + THE REPRODUCTION REQUIREMENT

UNKNOWN (each named with what resolves it):
- The actual reservation shape/site/size in OUR build (the kind-0x42000 branch precision). Stage
  A census resolves.
- The pool's alias/unmap/remap/content-map/CopyPageMappingsX/DirectStorage-form rates; whether a
  DLL calls VirtualProtect on the pool; whether the title queries the region TYPE (sec 5.3 item
  3). Stage A counts.
- THE PROTECT-CALL COST on busy title threads (the TLB shootdown, GUESS 5-30 us each, UNMEASURED).
  The count's dry run on scratch/A (sec 5.1), with A/A noise + positives. U_Lim until measured.
- THE WOULD-FIRE RATE (how often the guard would fault / the cooperative wait would wait), the
  false-share rate (neighbour chunks sharing a guarded page). The count's would-fire counter
  through the write-watch (sec 5.2), B RW, with injected positives. U_Lim until measured.
- FREE 185 MiB BELOW 4 GiB for view A; the commit budget for the section-itself fallback (sec
  5.3 item 1). The count's VA walk + commit read. U_Lim.
- THE CHUNK SIZE (the title global CHUNK_SIZE 0x75df1cc) and the neighbour-share factor (sec 5.3
  item 2). The count reads it at runtime. U_Lim until read. The per-page refcount (sec 3.5a)
  handles overlapping holds on a shared page; the false-share rate (a held + an unheld neighbour)
  is the cost the count measures.
- WHETHER GetWriteWatch / MEM_WRITE_WATCH TRACKS THE SECTION-BACKED SHAPE (sec 5.3 item 5, D15).
  MEM_WRITE_WATCH is a VirtualAlloc (private) flag; transfer to a section view is NOT assumed.
  The probe resolves it. U_Lim; until then the count uses the PRIVATE substrate, labelled
  pages-dirtied-per-interval estimates (NOT section-shape fault predictions). The guard mechanism
  does not depend on write-watch; only the count's substrate does.
- THE WRITABLE-ALIAS ENUMERATION'S COMPLETENESS (D14, sec 3.1a): whether any writable path to the
  served physical pages is missed (a layer write through A not gated, a third alias not refused,
  a new map not gated). The census counts alias rates; the per-alias positive controls catch a
  missed path; the guard on B + the A gate + the alias refusal are the coverage. U_Lim until the
  enumeration's positives all fire on the road. The principle: protection follows the physical
  backing, a guard on B alone is NOT prevention.
- WHETHER OPENING A UNDER A STANDING B GUARD TRIPS PB-16 (sec 5.3 item 4). The open-order test
  (a local host/card test, Stage A output). U_Lim; the design orders open-first.
- The title's run-ahead depth on the ROAD and WHICH done signal authorizes ring reuse
  (RelevantDone), SEPARATING inter-frame (origin-keyed) from intra-frame (pool-keyed). Stage A's
  road ladder + the identification procedure. Identifying RelevantDone = origin does NOT close
  the intra-frame hazard (C3). The per-chunk mechanism is required regardless.
- WHETHER THE TITLE RECYCLES A RING CHUNK INTRA-FRAME ON THE ROAD (U_Lim, the contract labels it
  CODE/GUESS, not measured). The road ladder intra-frame retake count (Stage A) + the hold
  must-fail (C-exercise).
- WRITE-ONCE (whether every write lies between take and the reading submit, no in-place rewrite
  of a held chunk). U_Lim, DEMOTED (D3): the would-fire counter measures it as INDUCTIVE evidence
  (the guard would almost never fire), NEVER as the admission mechanism. The guard PREVENTS
  regardless. If the would-fire rate is high, write-once is DISPROVEN and the guard fires often
  (a cost, sec 5.4), not a correctness failure (the guard still prevents).
- The pieces 3/4 GPU bus cost (many-times access; the CPU census cannot see it, PB-13). The
  GPU-side bus probe (C-exercise), NOT the census. The 174 MiB magnitude UNRESOLVED (D8).
- The pool's exact asking/guard/compare ms share; the live bus-read cost at shop AND a
  card-bound spot; the ~1.7x cached cost on OUR card. Stage A + the resolved A/B + the card meter.
- THE HIDDEN COPY-BACK COST (C7): the deferred work on exp4-class builds (lazy_holdback/
  lazy_compare/map_decouple). UNMEASURED as a real ledger entry. Resolved by the HIDDEN-COST arm
  (the deferred-work counter on the UNIFIED_BACK=0 / explicit arm, both arms picture-correct,
  M2). The exp4 "copying back 3.7-3.9 ms" is NOT credited.
- Whether the host allows a SECOND OpenExistingHeapFromAddress1 heap on a range that already has
  one. A local host/card test. The registry needed either way (I_Lim); the host willingness
  U_Lim.
- The title's internal allocator locking at give_before and which thread satisfies a given Wait
  (U_Lim, the cross-submission deadlock's in-game rate). The conservative exclusion (sec 3.8)
  over-refuses safely; the rate counted.
- The in-game rate of the late-write hazards on the REFUSED pieces. The consumed counters count
  them; the rates UNMEASURED.
- The per-range serve's correctness (if built, Stage D): the range-aware cached shadow, the
  crossing-run copy, the partial-overlap refusal. Descoped research.
- The road artifact attribution (write-too-late vs read-too-early). Needs both counter sets at
  the road spot. UNATTRIBUTED until then.
- THE ALIGNMENT HYPOTHESIS (C13): whether the per-chunk guard ALSO resolves the flashing
  (correctness and performance aligned). NEEDS DEMONSTRATION (the C-exercise picture verdict +
  the admissible ms delta), NOT asserted.

THE ECONOMIC CASE, HONESTLY BOUNDED (C7, D8, M2). The prize is bounded by the pool's MEASURED CPU
share MINUS the live bus-read GPU cost MINUS the mechanism pacing cost (protect + fault +
cooperative waits), SUBJECT TO the picture goals. The CPU credit is plausibly large (the live
run shows the frame CPU-copy-bound, GPU nearly idle) but UNMEASURED for the pool specifically,
and the preparing/copies figures are INDICATIVE not a ledger (the copy-back line is hidden-cost,
NOT credited). The mandated 174 MiB unit's live bus cost DIRECTIONALLY exceeds any plausible CPU
share (the ~53 ms magnitude UNRESOLVED, D8, but the direction copy-wins is robust) -> the net is
almost certainly a large LOSS at m=1 (directional). The cheap part (the ring, 27 MiB) is
FORBIDDEN from serving alone (PB-6). The likely outcome is the bus probe refusing 3/4 -> no
substitution -> no prize. I_Lim/U_Lim, NOT H_Lim, KEEP ATTEMPTING.

WHAT WOULD HAVE TO CHANGE FOR ANY ELIGIBLE UNIT TO WIN (named, I_Lim/U_Lim):
1. ELIGIBILITY: relax whole-buffer granularity so the RING ALONE (27 MiB, ~0.6-0.7 ms live GPU at
   m~1) serves direct while 3/4 stay copied. The per-range serve (Stage D, descoped), which PB-6
   currently forbids for the registered buffer. Its own correctness burden
   (contract_pb15_14/15/16). I_Lim, NOT H_Lim.
2. UNIT SIZE: a smaller eligible unit whose live bus cost is below its CPU share. Even the ring
   alone is GPU-cost-negative at m=1 (copy wins, ~0.73 vs ~0.49 ms), but the CPU removal credit
   (the ring's asking+guard+compare share) could exceed the ~0.24 ms GPU delta IF the ring's CPU
   share is large enough. The count measures it. U_Lim.
3. A DIFFERENT HOME: a home where the live read is cheaper (the ring L3-resident, or a native
   heap steered below 4 GiB). The probe shows imported ~= native at the 2x decision margin (heap
   TYPE not the lever, F1 FIRES); the 10x per-byte for 174 MiB is GUESS (L3 residency). A home
   keeping the ring L3-resident could lower R_host. U_Lim. NOT H_Lim.
4. THE CPU CREDIT MEASURED LARGE: if the count shows the pool's CPU share exceeds the live bus
   cost at the REAL workload multiplicity (the census, not the synthetic sweep), the net could
   be positive. U_Lim. But the mandated 174 MiB unit's directional bus cost exceeds any plausible
   share, so this route requires a SMALLER unit (1 or 2) first.
5. A CHEAPER (c)(2) MECHANISM: if route 1's protect/fault cost exceeds the ring prize (sec 5.4),
   route 2 alone is NOT a preventer (unhooked stores), but a cheaper guard (coalesced ranges,
   sub-page handling) or route 3 (a GPU-DMA snapshot under a short guard, WRITE-PREVENTION-ROUTES-1
   sec 2) could cost less. Route 3 changes the problem to PB-18(a) (a copy, the prize reduced).
   Named, I_Lim/U_Lim, NOT built (the roadmap not expanded).

WHAT WOULD FALSIFY THE CASE (pre-registered):
- The measured pool CPU share <= the live bus-read GPU cost at the real workload multiplicity.
- OR the bus probe refuses 3/4 (no prize by whole-buffer granularity).
- OR the card-meter A/B shows a card-bound regression at the heavy spot.
- OR the PICTURE GOALS regress (flashes/flicker, skinning faces) at either spot: a ms win that
  pays in flashes is NOT a win (M2); an arm that flashes is DISQUALIFIED as a reference.
- OR the hidden copy-back cost, measured on the explicit arm (both arms picture-correct), shows
  the CPU credit was overstated.
- OR the mechanism cost (protect + fault + cooperative waits, sec 5.4) exceeds the ring prize by
  a resolved margin (route 1 refused economically for the ring).
- OR the U_Lim answers refuse route 1 (no low-VA room AND an unaffordable fallback leak; a
  false-share rate too high to coalesce; the title branches on the region type; the open-order
  test fails on our driver). Each I_Lim/U_Lim, NOT H_Lim; a different home or unit named.

THE REPRODUCTION REQUIREMENT (binding, carried): the contributor's 35 -> 25 ms is THEIRS at the
BEACH on the reference line, a STACK delta including pieces 3/4 served live UNBOOKED and
UNPROVEN. It MUST be REPRODUCED on a COMBINED baseline (our tree + the ported host pool + the
four protections + the admitted per-chunk mechanism), NOT assumed to transfer. The cleaner pair
on their side is rhost5/9 vs rbase2 (host-pool only). OUR prize is bounded by Stage A's measured
pool share minus the live bus cost minus the mechanism pacing cost, subject to the picture
goals; the gross ms bar (> 1.5 ms) is a COUNT pre-filter (D9), the NET pre-filter the C-build
gate. Do NOT promise 10 ms at shop. The combined-baseline reproduction is a C-live-admission
judgement output, not a precondition asserted from their numbers. AND the reproduction's ms
delta is admissible ONLY if both arms are picture-correct (M2); their 35->25 included unbooked
3/4 (a flashing-risk config), so it is NOT a valid picture-correct reference until reproduced
with the protections and a picture pass.

WHAT THIS DESIGN DOES NOT DO:
- It does not move the ring or patch title globals; it does not put the pool in card memory.
- It does not build a per-flight snapshot as the normal path (a copy defeats the win); the epoch
  is discharged by the PER-CHUNK HOLD + the TITLE-VIEW GUARD (route 1) + route 2 + honest done
  signals + the witness. The snapshot appears ONLY as the rare expiry escape (sec 3.8) and the
  canary arm.
- It does not admit FRAME-LEVEL GATE as the PB-18 preventer (STRUCK, C0); gate is at most a
  coarse inter-frame bound.
- It does not admit WRITE-ONCE as the (c)(2) mechanism (DEMOTED, D3); the guard prevents,
  write-once explains.
- It does not make aliased pages coherent beyond the section's own A/B coherence (a third alias
  refuses, PB-2).
- It does not build the live serve blind: C-build is gated on the census + registry + the
  mechanism design/refute + the road ladder + the NET pre-filter + the pacing-only sign-off +
  the coverage enumeration; C-exercise gathers the canary/bus/road/hold/guard/picture evidence;
  C-live-admission admits only after all of it + the net prize + a picture pass on both arms.
- It does not break WT-A1 in the COUNT stage (B stays RW, protect cost off the title path); the
  guard arm's WT-A1 deviation waits on the count + a LATER SEPARATE sign-off (sec 5.5).
- It does not graduate the RING ALONE through the existing placed serve (the smallest live unit
  is the registered buffer); the per-range serve is DESCOPED to Stage D research.
- It does not keep a card-copy hybrid inside a substituted region (STRUCK).
- It does not use a bare release+re-reserve fallback (WITHDRAWN); the copy-out preserves bytes
  INCLUDING a write DURING the window (C4).
- It does not answer a 32-bit request above 4 GiB (G-12 NO WAIVER); view A also below 4 GiB.
- It does not duplicate the CAS or the placed-copy declaration (CONSUMED).
- It does not let a favourable heap probe or pacing arm close a correctness gate (HT-GATE-INDEP).
- It does not flip a pacing/hold/guard default or pretend the mechanism is admitted (OPT-IN,
  sign-off, OPEN until C-live-admission).
- It does not credit the exp4 hidden copy-back ms as a CPU removal credit (C7); it does not use
  the probe or the exp4 frame line as a total-frame reference (M2); it does not quote the 174
  MiB ~53 ms as settled (D8).
- It does not assert the correctness/performance ALIGNMENT as established (C13); it designs the
  demonstration.
- It does not expand the roadmap beyond M1-M5 (C14/D13); Stage D stays descoped.
- It does not copy, merge or credit the reference code (IDEAS-ONLY, re-implemented behind our
  switch).
- It does not declare anything impossible; PB-13 is the only H_Lim, every other limit
  I_Lim/U_Lim.
- It does not introduce ANY additional architecture beyond the two-view guard (route 1) + the
  cooperative hooked-writer wait (route 2) until the measurements arrive (D16, the user's order).
  The alias gate (A) and the per-page refcount COMPLETE that mechanism, they are not new
  architecture.
- It does not treat a guard on B alone as prevention (D14): every writable alias of the served
  physical pages is covered (A software-gated) or excluded (third alias, GPU); protection follows
  the physical backing.
- It does not treat the count as an exact fault prediction (D15): the would-fire figures are
  pages-dirtied-per-interval estimates on the private substrate, with the interval + collapse
  limitation labelled; MEM_WRITE_WATCH on the section shape is verified before reliance.
- It does not build, run, push or create an exe. Design only; an independent re-refute, then MAX
  reads, then the count stage.

## 9. PER-FINDING CLOSURE TABLE (every P0/P1/P2 of PORT1-REFUTE-2 -> where answered -> the named failing test)

| Finding | Where answered | The named failing test (must-fail) |
|---|---|---|
| P0-1 the hold ledger's reader point is the inert L0-copy path for the placed serve | D1; sec 3.2 (the reader point CORRECTED to the placed-serve drain host.rs:12093 -> 14153 -> 14253 -> batch.add 15227, filtered to in_place(), ordinal threaded; the bindings push Refresh verified draw.rs:1379/2235/2276, descriptor via host.rs:12916; card_l0_dma None for placed_card verified shadow.rs:8384) | contract_pb18_22_the_live_route_records_its_reader (FAILS with reader=0 on the PLACED serve if hooked to the L0 copy branch send.rs:931-942; PASSES with reader>0 at the drain for an injected placed reference) |
| P0-2 the consuming fence is assigned at publish after the record point; F unknown at the cited site | D2; sec 3.3 (provisional hold keyed on the ORDINAL this_submission at record, resolved ordinal->fence at publish host.rs:12199-12222; give-back between record and publish blocked by the provisional hold; the book's reader/finished are ordinals ringbook.rs:219/228) | contract_pb18_hold_armed_on_ordinal_not_unassigned_fence (a give-back injected between record and publish MUST be blocked by the provisional hold; FAILS if armed on a value that is not yet the consuming fence) |
| P0-3 the write-once half relabels an inductive observation as the (c)(2) guarantee; its must-fail tests detection not prevention | D0/D3; sec 3.5 (the GUARD route 1 is the (c)(2) preventer on every path; route 2 in front; write-once DEMOTED to an explanation; the inductive conjunction cannot admit) | contract_pb18_c2_second_write_prevented_by_title_view_guard (the prevention witness: second write attempted, prevented_writes==1, canary V1, C holds V2; guard-OFF control MUST FAIL; prevented_writes==0 = NOT EXERCISED); contract_pb18_c2_write_once_alone_cannot_admit (a retrospective zero + coverage + structural argument WITHOUT the guard FAILS admission) |
| P1-1 the deadlock exclusion is insufficient cross-submission; keep-holding creates a permanent freeze | D5; sec 3.8 (queue-order-aware conservative exclusion: any earlier queued title-satisfied wait -> fall back to copy; AND snapshot-on-expiry escape: snapshot the read range before release, redirect the draw, REGRESSED, unblock; keep-holding-no-escape STRUCK) | contract_pb18_hold_excludes_cross_submission_wait (S0 copy-served wait ahead of held S1, satisfying store on the blocked thread -> deadlock by timeout under own-submission-only exclusion, FAILS); contract_pb18_hold_expiry_snapshots_not_freezes (on expiry the title unblocks, the draw reads the snapshot V1, REGRESSED counted; FAILS if it keeps holding or releases without the snapshot) |
| P1-2 the prompt L0 path uses a separate fence and is excluded from the cited reader site; single-fence overwrite | D4; sec 3.4 (the ledger holds a SET of reader entries {ordinal, fence_object, value}, max per object, wait for EVERY entry; the prompt path recorded at prompt_send send.rs:587 with gear.fence value 403/407, l0_prompt_completed host.rs:7636; deferred_l0 1049 excludes only the deferred list, the prompt reader recorded separately; compute/DMA own fences) | contract_pb18_ledger_covers_prompt_and_multi_reader (a prompt-only reader, a two-submission reader, a prompt+draw reader: hold armed to the LAST fence; FAILS under the deferred-only single-fence ledger) |
| P1-3 the third release site unhooked; an in-place rewrite bypasses give_before | D6; sec 3.6/3.9 (EVERY release/retake/write path enumerated and hooked, the third site found+hooked with a positive control; the in-place rewrite PREVENTED by the guard route 1, caught first by route 2; coverage gaps now FAULT not silently stale) | contract_pb18_third_release_site_hooked (an injected give-back via the third site reported AND blocked; FAILS while unhooked); contract_pb18_c2_in_place_rewrite_of_held_chunk_prevented (a same-hold rewrite via B faults/waits, canary V1, C holds V2; FAILS under give_before-only) |
| P1-4 C-build gate 6's four-arm sub-ON pacing A/B is circular | D7; sec 6 (C-build gate 6 = pacing-ONLY sub OFF Arms 1/2, producible before C-build via VICTORY_FRAME_THROTTLE; the sub-ON arms 3/4 are C-exercise OUTPUTS) | contract_cbuild_gates_producible_before_build (the gate-dependency check FAILS on a four-arm sub-ON gate 6; every C-build gate producible by the preceding stage) |
| P2-1 the 174 MiB probe figure is UNRESOLVED per its review | D8; sec 0/sec 8 (cite HEAP-PROBE-REVIEW-1's unresolved-174MiB beside the builder's ~53 ms; the net-negative case DIRECTIONAL, magnitude uncertain, multiplicity unmeasured; never quote ~53 ms as settled) | The economic falsifiers (sec 8) carry the qualification; the NET pre-filter (sec 6 gate 5) reports UNRESOLVED where the noise dominates; no unit test (a measured-evidence honesty rule, the review's finding carried) |
| P2-2 the ms-bar picture conditioning conflates count with total A/B | D9; sec 6 (the ms bar is a GROSS CPU-share COUNT pre-filter, no picture arms; M2 picture-correct reference binds the C-exercise/C-live-admission TOTAL A/B gate 7, where both arms render) | The PICTURE-CORRECT REFERENCE GATE wired into C-live-admission gate 7 (an arm that flashes DISQUALIFIED, its ms delta inadmissible); the count pre-filter has NO picture conditioning (mc_ab_arms_differ_only_by_the_route_switch + the picture verdict alongside ms at the TOTAL A/B) |
| P2-3 the intra-frame must-fail's hold-ON cell threading unspecified | D10; sec 4 (the card resume on a SEPARATE thread / event-driven model, independent of the blocked title thread; a one-thread model that hangs the hold-ON cell is a test artifact) | contract_pb18_per_chunk_hold_prevents_intra_frame_retake (the four cells, the hold-ON cells use the independent card resume; FAILS if the hold does not block the give-back; the hold-ON witness constructible) |
| USER REQ 1 (binding): protection follows physical backing not merely B; enumerate every writable alias; per-page refcount for shared pages | D14; sec 3.1a (alias enumeration: B page-guarded, A software-gated since error 87 locks it under the heap, third alias fail-closed, new map gated, GPU excluded), sec 3.5a (per-page hold refcount, release only at the LAST consuming fence), sec 4 | contract_pb18_c2_shared_page_refcount (C1 retires while C2 outstanding on the same page, P stays RO, W2 prevented; FAILS if P goes RW on C1's retirement); contract_pb18_c2_layer_write_through_a_gated (a layer write through A into a held chunk waits/refused; FAILS if it lands); contract_pb18_c2_writable_alias_enumerated (a third writable alias admitted FAILS); contract_pb18_c2_alias_gate_holds_no_lock |
| USER REQ 2 (binding): the count is an estimate not an exact fault prediction; GetWriteWatch = pages since reset; MEM_WRITE_WATCH is VirtualAlloc-private, not assumed on sections | D15; sec 5.2 (label pages-dirtied-per-interval, state the asking interval + the collapse limitation, run on the PRIVATE substrate), sec 5.3 item 5 (probe MEM_WRITE_WATCH on the section shape before relying on it) | The estimate LABEL is the control: every would-fire figure reported as pages-dirtied-per-interval with the interval + collapse limitation; contract_pb18_c2_would_fire_counter_sees_injected_rewrite (the positive: an injected rewrite dirties the page, counted) but the figure is an estimate, not a fault count; the section-shape probe (sec 5.3 item 5) must report availability before the count relies on the section substrate |

CARRIED FINDINGS (rev2's answers the re-refute could not break, unchanged): C0 gate-admission
struck (frame-level too coarse); C4 copy-out unconditional RO window +
contract_pb12_13_during_window_write_survives; C5 registry leaf-lock + let-go wait outside the
leaf + contract_pb09_registry_retire_wait_outside_leaf; C6 three-way C split (canary/bus are
C-exercise outputs); C7 hidden copy-back cost not credited; C9 gate relay-dependence named; C10
MOST give-up named; C13/M2 picture-correct reference; C14/M4 three-way split. HT-GATE-INDEP
carried (no favourable probe or pacing arm closes a correctness gate). G-12 NO WAIVER carried.
PB-13 the ONLY H_Lim carried. The contributor 35->25 THEIRS at the beach carried. Every KEPT is
a design TARGET with a named must-fail, NOT a verified implementation; nothing here is L5
(LEAN-VERIFICATION-LEVELS-1: L1-L4 at most, L5/L6 open). A must-fail with no attempted violation
counts as NOT EXERCISED, never a pass.

## 10. HANDBACK

Note: W\PORT1-RECONCILED-DESIGN-3.md (this file), a NEW revision; rev1 and rev2 NOT overwritten.
CONDUCTOR step 4: every P0, P1 and P2 of PORT1-REFUTE-2 answered IN THE TEXT with a NAMED FAILING
TEST; an explicit CORRECTIONS section (D0-D13) says what changed and why; no silent replacement.

THE NEW BASIS (D0, established, cites verified): error 87 is an I_Lim of the pool's ALLOCATION
SHAPE, not a platform limit (inplace.rs:33-36; the sw probe; MAX-ZEROCOPY0 row 2, 13/13 on our
5080). The per-chunk (c)(2) preventer is REBUILT on WRITE-PREVENTION-ROUTES-1 route 1 (the pool
= ONE SEC_COMMIT section, the title's view B at the 32-bit reservation, our view A below 4 GiB
opened as the one heap, B's chunk pages RO from record to the consuming fence), with route 2 (a
cooperative wait in the hooked writers) in front. WRITE-ONCE DEMOTED: it licenses nothing, it
only explains why the guard almost never fires.

THE P0 ANSWERS: P0-1 the reader point CORRECTED to the placed-serve drain (host.rs:12093 ->
14153 -> 14253 -> batch.add 15227, in_place filter, ordinal threaded; the L0 copy branch
send.rs:931-942 is inert for placed_card, card_l0_dma None verified). P0-2 the hold keyed on the
ORDINAL at record (this_submission, host.rs:11939), resolved to the consuming FENCE at PUBLISH
(host.rs:12203); a give-back between record and publish blocked by the provisional hold. P0-3
the GUARD is the (c)(2) preventer (prevention witness, not detection); write-once alone cannot
admit.

THE P1 ANSWERS: P1-1 a queue-order-aware conservative exclusion AND a snapshot-on-expiry escape
(no freeze; keep-holding-no-escape struck). P1-2 the ledger holds EVERY consuming fence (a set,
max per fence object), the prompt gear.fence covered (send.rs:403/587, host.rs:7636), not
excluded by deferred_l0. P1-3 every release/retake/write path enumerated and hooked (the third
site found), the in-place rewrite PREVENTED by the guard. P1-4 C-build gate 6 is pacing-only
(sub OFF Arms 1/2); the sub-ON arms are C-exercise outputs.

THE P2 ANSWERS: P2-1 the 174 MiB figure qualified UNRESOLVED (HEAP-PROBE-REVIEW-1), the
net-negative case directional. P2-2 the ms bar a gross COUNT pre-filter (no picture arms); M2
binds the TOTAL A/B (admission gate 7). P2-3 the hold-ON cell's card resume on a separate
thread, independent of the blocked title thread.

COUNT FIRST (D12, the user's binding decision 2026-12-03): the first stage (M1, sec 5) is a
COUNT that does NOT break WT-A1. (a) protect-call cost measured OFF the title path (scratch/A,
busy thread pool, with A/A noise + instrument-live + meter-independence positives). (b) would-be
guard fires measured through the EXISTING write-watch WITHOUT read-only-ing B (an overlap
counter, B RW, with injected same-hold-rewrite + neighbour-fill positives). The count answers
the U_Lim unknowns (free 185 MiB below 4 GiB + the fallback commit leak; chunk size + neighbour
false-share; the title's region-type visibility; the PB-16 open-order test), each with what
refuses route 1. The WT-A1 sign-off (sec 5.5) is a LATER, SEPARATE decision on that data; no
live arm that breaks WT-A1 is designed for admission here.

THE TWO BINDING AMENDMENTS (D14/D15/D16, the user's requirements delivered after the first rev3
handback, now in force; explicit corrections, no silent replacement):
- REQ 1 (D14): PROTECTION FOLLOWS PHYSICAL BACKING, NOT MERELY VIEW B. Every writable alias of the
  served physical pages is enumerated and covered/excluded (sec 3.1a): B page-guarded; A (our
  view, the heap's opened range) CANNOT be page-protected under the standing heap (error 87), so
  every compat-layer write through A into a held range is SOFTWARE-GATED (the route-2 cooperative
  wait extended to our own writes); a third writable alias fails closed to copy; a new map over
  held pages is gated; GPU writes excluded (GPU-RO). A guard on B with A ungated is NOT
  prevention. PER-PAGE PROTECTION IS A REFERENCE COUNT (sec 3.5a): two in-flight chunks sharing a
  page have overlapping lifetimes; the page restores RW only when the LAST consuming fence
  completes. Must-fails: contract_pb18_c2_shared_page_refcount (C1 retires while C2 outstanding,
  P stays RO), contract_pb18_c2_layer_write_through_a_gated, contract_pb18_c2_writable_alias_enumerated,
  contract_pb18_c2_alias_gate_holds_no_lock. These COMPLETE the sanctioned two-view guard +
  cooperative wait; they are NOT a new architecture (D16).
- REQ 2 (D15): THE COUNT IS AN ESTIMATE, NOT AN EXACT FAULT PREDICTION. GetWriteWatch reports
  pages MODIFIED SINCE THE LAST RESET (watch.rs:734 WRITE_WATCH_FLAG_RESET), not write attempts;
  MEM_WRITE_WATCH is a VirtualAlloc (private) flag, NOT assumed on section-backed views. The count
  (sec 5.2) runs on the CURRENT PRIVATE substrate, LABELS every would-fire figure as
  PAGES-DIRTIED-PER-INTERVAL, STATES the asking interval (ask_once per submission/flush) and the
  collapse limitation (multiple writes to one page per interval = one; a lower-bound estimate, not
  a fault count), and VERIFIES MEM_WRITE_WATCH on the section shape before relying on it there
  (sec 5.3 item 5, a probe, U_Lim). The guard mechanism does not depend on write-watch; only the
  count's substrate does.
- D16: the USER STATUS TABLE carried (sec 0); the two valued points carried (the 200-round
  experiment's load-bearing fact is the GPU CONTINUED CONSUMING during the manipulation, not just
  API success; write-once demoted to a PERFORMANCE HYPOTHESIS, the mechanism stays correct when
  the title does something unexpected). ORDER: PROCEED WITH REV3 AND COUNT FIRST, NO ADDITIONAL
  ARCHITECTURE CHANGES until the measurements arrive. The architecture is FIXED at the two-view
  guard + the cooperative hooked-writer wait; the WT-A1 sign-off stays SEPARATE (sec 5.5).

BASELINE build-l5-pb14 8c2ad1e verified clean; every decisive cite RE-READ by this reviser (the
verification list in the Baseline section). graphify-code used for navigation, every line
verified in the baseline; graphify-notes queried for the lineage; kit via docs/contracts (rule
ids, no kit text); Exa not used (all facts local). The amendment cites verified: watch.rs:734
GetWriteWatch WRITE_WATCH_FLAG_RESET 720, ask_once 1521, the spec mirror
memory-management-functions.md (GetWriteWatch = pages written to), the MEM_WRITE_WATCH
VirtualAlloc tests. Contract map first (sec 1). The per-chunk
mechanism is UNBUILT (I_Lim); the protect cost, the would-fire rate, the low-VA room, the chunk
size, the region-type visibility and the open-order are U_Lim (the count resolves them); PB-13
the only H_Lim; nothing impossible; KEEP ATTEMPTING. The five milestones M1-M5 (A count, B
registry, C-build, C-exercise, C-live-admission), Stage D descoped, not expanded. The standing
rulings carried (C7 hidden cost, M2 picture-correct reference, three-way C split, NET pre-filter,
HT-GATE-INDEP, G-12 no waiver, PB-13 only H_Lim, their 35->25 THEIRS).

Next per CONDUCTOR (the user's order D16: PROCEED WITH REV3 AND COUNT FIRST, NO ADDITIONAL
ARCHITECTURE CHANGES until the measurements arrive): an independent RE-REFUTE of this changed
mechanism including the D14/D15 amendments (step 3 repeat), then MAX reads, then M1 count-only
behind VICTORY_HOST_POOL_COUNT (no WT-A1 deviation, the count an estimate labelled pages-dirtied-
per-interval on the private substrate), then the WT-A1 sign-off decision on the count data. The
architecture stays FIXED at the two-view guard + the cooperative hooked-writer wait. One
WORKBOARD line prefixed PORT1-REV3 (appended ASCII via shell, the legacy-encoding rule). No code,
no cargo, no game, no network writes, no subagents, no worktree edits.