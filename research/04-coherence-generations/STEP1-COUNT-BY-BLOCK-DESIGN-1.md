# STEP1-COUNT-BY-BLOCK-DESIGN-1: the count-first stage, reconciled to the shared/copied framing

Design sub-agent, STEP 1 of the contributor's eight-step plan (documents only; no code, no cargo,
no game, no subagents, no network writes, no worktree edits). Author: design reconciler, 2026-12-03.
REVISION 2 (2026-12-03): answers STEP1-REFUTE-A-1 (BUILD THE COUNT ONLY) and STEP1-REFUTE-B-1
(BUILD WITH CHANGES) in the text, every P0/P1/P2 mapped to a named failing test and a must-pass
counterpart (section 7). The false "does not reset bits at ask time" justification is WITHDRAWN
explicitly (2.10, 7.1). The ownership table is corrected to incumbent/target/status with a
lowprivate row (3.13). A phase table with one arm per phase and per-arm self-cost is added (2.9).
The build order is corrected so every gate is produced by some stage (4.1). Nothing here is built.
REVISION 3 (2026-12-03): answers STEP1-RECHECK-1 (BUILD WITH CHANGES, count batch only) with TARGETED
edits, not a redesign. The five new spec gaps are closed: the guard tally gains the skip/arming class
and the g.opened fault-edge exclusion and its "faults (all)" hook moves to the TOP of the write-fault
branch (2.2, F2); writes_peek is re-scoped to a NON-RESETTING flags=0 observer coalesced per reservation
per frame, citing the existing `asked` reader, with the positive control injecting the actual post-submit
pre-land race (2.10, F1); a `home:` column produces the one-home-per-reservation count and the two
ownership closure tests are labelled process/mock gates (2.1/2.6/3.13, F4); the guard tally accumulation
moves OUTSIDE the C::GuardUs span it reports and the MS BAR applies to the NET of in-span self-cost
(2.2/2.8/3.2, F3); the fetch-span rename, the DERIVED apportionment basis, P1's per-piece timer state,
the peek's published journal path and the reservation-cache generation invalidation are propagated
(2.5/2.3/2.9/2.10/2.1, F5-F9). The eight withdrawals are carried INTO the owners' texts in place
(ALLOC-VERSION-WAIT-DESIGN-1 sec 6, LATE-UPLOAD-RACE-DESIGN-1 sec 6) and the no-resetting observer test is
wired to the real LATE re-ask site (2.10, 7.7). Gate 4a is recorded honestly: the GX21 `period` level is
PAPER ONLY and UNBUILT, the done-ladder is an OBSERVER with the RING-ADDRESS-1 blocker, so 4a has no built
owner for the period level; the substitution live arm stays BLOCKED and the smallest buildable preventing
mechanism is named (4.1 stage 4a, 7.7). Section 7.7 maps every re-check item to its fix and named test.
The count batch is BUILDABLE; the LATE/ALLOC arms join only after the carried corrections land (they have,
in place) and the flags=0 injected control witnesses the late population on this driver. Nothing here is built.

## Sources, in the user's order, and why any was skipped

- graphify-notes: topic query re-run for this revision (step 1 count, guard written without fault,
  ownership host pool lowprivate, phase arm). Hit POOL-COUNT-BUILD/FIX/REVIEW, ZEROCOPY-OWNERSHIP-
  ROADMAP, GX21-FAITHFUL-ORIGIN-1 (the paper-only preventing-mechanism candidate, 4.1 stage 4a),
  WC-BAR-SECOND-ARM-1, the DONE-LADDER nodes and the GUARD-WRITTEN / CPUONLY-COUNT board lines.
  Used to name the preventing-mechanism design owner and to confirm the pool census is built.
- graphify-code: the kept graph indexes src-current (c651a290e), NOT build-l5-pb14; it returns no
  COPY_SITES node in our crates. The brief requires every file:line verified at 8c2ad1e, so direct
  Read/Grep of that worktree was the grounded route (the same choice RING-ROUTE-DESIGN-1 revision 2
  and both its refuters recorded). The graph is a snapshot; every line below was read in
  build-l5-pb14 unless explicitly marked side-branch. Revision 2 re-verified every load-bearing
  citation; the drifts found are listed in 7.4.
- graphify-kit: not re-walked. Every console rule used here is already kit-cited in own words with rule
  ids in docs/contracts/ (MEM, WT, CP, GX, LD) and zero-copy.md (PB-1..22), read in full. No kit text is
  reproduced; the kit's statements enter only through those paraphrased rows. Kit GDKX 10.0.26100.9661.
- Exa: not used. Every fact this design rests on is local (our code, the kit-cited contracts, the
  reference package's measured runs, our own run notes). The driver behaviours it needs are already
  MEASURED in inplace.rs's doc and the reference runs. No web fact was needed; no network writes made.
- Board tail (WORKBOARD.md 2856-2926) + grep (COPY_SITES/COPY_CENSUS/ASK_FLUSH/rdma/rcopy/rmovers/rpart/
  rwc/5eb1fc2/WC_BAR/134817/144950), MAX-MORNING.md, ZEROCOPY-MASTER-PLAN-1.md, RING-ROUTE-DESIGN-1.md
  rev 2 (sec 6/12), INSTRUCTION-BOOK-DESIGN-1.md rev 2, DESC-TABLE-HOOK-DESIGN-1.md + REFUTE-A-1 +
  REFUTE-B-1 + REVISION-1, ALLOC-VERSION-WAIT-DESIGN-1.md (sec 5.6/6/14), LATE-UPLOAD-RACE-DESIGN-1.md
  (sec 4.1/5/6/12), NEXT-VERSION-REFUTE-1.md, RING-ROUTE-REFERENCE-1.md, ZEROCOPY-COMPARE-1.md,
  PERF-LAUNCH-1.md, SETTLE-COUNT-1.md, COPY-CENSUS-1.md, BACK-SPLIT-1.md, CPUONLY-COUNT-DESIGN-1.md,
  CPUONLY-COUNT-RUN-1.md, GUARD-WRITTEN-1.md, RING-PUTBACK-1.md, RING-ADDRESS-1.md,
  GX21-FAITHFUL-ORIGIN-1.md, ref/mangrove-combine-port-map-20261203.md (DATA),
  build-zc-public/docs/port-map-response.md, ref/wt-memory-source-20261202 (THEIRS copysite.rs).

Labels: KIT (console guarantee via the contract files), MEASURED (our run/canary), CODE (tree, verified
at 8c2ad1e unless marked side-branch), THEIRS (reference package or contributor relay, unverified here),
GUESS (estimate). Every limitation is H_Lim / I_Lim / U_Lim per the hard rule; default I_Lim/U_Lim,
never impossibility; PB-13 is the ONLY established H_Lim. No em dashes. No kit text, no personal handles,
no local user paths (repo-relative code paths, W-relative docs, worktree identifiers only; game/console
names allowed under the relaxed scrub).

## 0. THE ORGANIZING PRINCIPLE (the user's framing, unified with the access-behaviour taxonomy)

FRAMING (user, 2026-12-03): this is a HETEROGENEOUS MEMORY ARCHITECTURE attempting to reproduce the
advantages of console unified memory on discrete PC hardware, NOT zero-copy as an isolated feature. The
console has one memory the CPU and GPU share (CP-A14/LD-A1, KIT); a discrete PC has separate CPU and card
pools joined by PCIe, so every copy/ask/guard is a layer artefact reproducing what the console gets by
construction. The shared/copied homes below are the means; the goal is the console's unified-memory
advantage (one copy, no copy-back, no tracking) wherever the access behaviour permits it on this hardware.

LABEL (user, everywhere it appears): the end-state / target-home tables in this document (0.1, 3.12, 4.1)
are a PROPOSED TARGET ARCHITECTURE, NOT current verified production behaviour. Nothing in them is built or
measured on our line except where explicitly marked MEASURED/CODE. They are the target the count stages
size and the behaviour stages gate toward, not a description of today's tree.

[withheld: a contributor's unpublished plan or package]

The placement-by-access-behaviour taxonomy is the SAME idea from the other direction: the access
behaviour DECIDES which home is legal, and the home decides whether tracking exists by construction.
Unifying them (do not present both as separate schemes):

| Access behaviour (what step 1 must count) | Home it permits | Tracking by construction |
|---|---|---|
| CPU-heavy, GPU-read (CPU writes, card reads, CPU may read) | SHARED host (PC memory card reads) | none if GPU-RO and epoch-legal; else the copy is the host artefact |
| GPU-heavy, rarely CPU-accessed (card writes, CPU does not read) | SHARED card (card memory CPU writes) OR GPU-local | none while CPU reads = 0 (flag 2 census) |
| Streamed immutable resources | COPIED card, converted once | one upload per resource generation, none after first fill |
| GPU-produced, CPU-unused | retain on GPU (card keeps it) | no copy-back (MEM-A29/A30, LD-A12) |
| GPU-produced, CPU-read | COPIED (card + PC copy) OR reader-triggered fetch | tracking + the late-write fix (flag 3) |
| Unknown or mixed | conservative COPIED reference path | guards, write-watch, explicit sync |

PB-13 (KIT/MEASURED, the only H_Lim) bounds every "no tracking" claim: a GPU DMA write sets no CPU dirty
bit (GetWriteWatch names 0), so a block the GPU writes cannot be declared untracked on the strength of a
CPU-side mechanism. Step 1 must say, PER BLOCK, whether the GPU writes it (flag 4). A CPU guard and a CPU
instruction book are both blind to GPU writes; only a DECLARED landing record or a GPU-side probe sees them.

### 0.1 Target homes per block (PROPOSED TARGET ARCHITECTURE, not current verified production behaviour)

[withheld: a contributor's unpublished plan or package]

The 185 MiB block's piece layout, classes and registered-buffer arithmetic are CODE/THEIRS verified in
RING-ROUTE-DESIGN-1 rev 2 sections 0/0b (reservation 0xb900000 at title+0x1e8649f, flags 7; five pieces;
registered GPU buffer 0xae00000 = ring + piece3 + piece4 at pool+0xb00000). Step 1 consumes that, does not
re-derive it.

## 1. WHAT VICTORY_COPY_SITES IS, AND WHAT OUR TREE HAS (the brief's "find it in our tree")

FINDING (CODE, verified): `VICTORY_COPY_SITES` is NOT in build-l5-pb14 at 8c2ad1e. A grep of the whole
worktree returns no match. It is THEIRS: ref/wt-memory-source-20261202/package_wt_memory_source/wt_native/
crates/victory-gpu/src/copysite.rs (96 lines), switch `VICTORY_COPY_SITES=1` via `asked_for!` (:17), off by
default. What it attributes TODAY (read in full):
- `note(kind, at, len, us)` (:36) tallies (kind, place) -> (bytes, us, count) under a Mutex (:21). `place`
  (:23) = `region::site_of(at)` formatted `rva+offM` (the TITLE allocation-site RVA, to the MiB).
- `line(frames)` (:49) prints, with the frame line: total MB; by kind; by block (top 8 by time, :77);
  slowest 16 (:71); largest 16 (:66). Kinds are the submitting thread's copies, refreshes and fills (:1-4).
- It does NOT attribute write-watch asks, guard faults, or copy-back. Confirmed by reading: the only
  callers tally copy/refresh/fill bytes and time. This is exactly the gap the plan's step 1 names.

OUR closest equivalent is `VICTORY_COPY_CENSUS` (side-branch max/copy-census a1a8d5095, build-copy-census,
copycensus.rs; COPY-CENSUS-1.md; merged into max/perf-launch 72741de73 and MEASURED in run 230323): copies
by class and by reservation site (top 8), copy-back by class and site, a check line against the frame
line's copy_mb/back_mb (diff 0.00 = full coverage). It keys by `memclass::reservation_of(addr)` (guest
reservation base+len), NOT by title RVA. It is NOT in build-l5-pb14 either. Step 1 JOINS it (A-P0-2).

What build-l5-pb14 DOES have (CODE, verified at 8c2ad1e), the meters step 1 joins:
- The frame line (host.rs:16889-16896): `copies {copy_ms} ms {copy_mb} MB` from PREPARING[0/1] (:1267);
  `{back_ms} copying back {back_mb} MB` from COPY_BACK[0/1] (:1160).
- COPY_BACK_WAIT[0/1] (:1166): "microseconds waited for the card", a SUB-component of COPY_BACK[0]
  (added inside relay_card_back :10405 and card_back :10794). The relay line (:7446-7452) states it
  plainly: "was {:.1} ms landing in all (the frame line's 'copying back' is its time; 'settles' above are
  waits of other threads for it)".
- run_deferred (host.rs:14153-14347): the step loop. Step::Copy (:14179, copy_mapped :15974), Step::Fill
  (:14205), Step::Placed (:14226, p.prepare), Step::Refresh (:14253 -> Batch::update :15406),
  Step::GpuWrite (:14295 -> shadow.writing :6581), Step::Texture (:14317), Step::Plane (:14326).
  PREPARING[0] += us, [1] += bytes at :14337-14338 (the DEFERRED INLINE contribution only). The frame
  line's "copies" is the sum of SIX PREPARING[0] sites: :14337 (deferred inline), :15421 (per-range
  refresh, Batch::update -> shadow.update), :15726 (batch spread, thread sum replaced by wall),
  :15817 (gathered fills), :15890 (retain_changed in flush_all), :15912 (the ask_ahead span in flush_all).
  prepsplit::Steps (:415) counts by kind. Batch::update already times refresh per call under diagnostics
  (REFRESH_SPLIT[2/3/4] ns sum/count/max, host.rs:15413-15417), process-wide, not per reservation.
- The asking path (watch.rs): next_asking :115, kernel_written :702 / kernel_written_in :718 (the
  GetWriteWatch walk, WRITE_WATCH_FLAG_RESET=1 at :720/:734), ask_ahead :927, ask_once :1521
  (VICTORY_ASK_ONCE default ON here, :1515), ask_rest :1535, ask_once_end :1740, wrote :1760,
  writes :1918, writes_with :1925, answer_ahead :353, note_found :369, ask_more :1202, ask_also :1619,
  ask_uncovered :1631, ask_run :1868, ask_early :1430, reservation_walk_pages :1183,
  ask_reservation_once :1159. The 30-70 us resetting-call cost is the code's own comment (:869).
- ASK_FLUSH / ask_by_res IS IN THE BASELINE (CODE, corrected from revision 1 which wrongly listed it as
  side-branch-only): launch_var watch.rs:1049 (default 0), ask_by_res :1089, ON :1068-1072, the
  "reservation noted" gate comment :1052-1055, ask_reservation_once :1159, reservation_walk_pages :1183.
  The side-branch max/perf-launch 72741de73 is where it was MEASURED, not where it lives. Step 1 consumes
  the baseline switch; the decoupling from any private-watch route (3.5a) is still owed.
- The guard fault log (faultbook.rs, diagnostics-only, `#![cfg(feature = "diagnostics")]` :9): What enum
  :16 (Frame/Fault/Taken/Known/Asked/Ours/Alias/Open/Site/Stored), note :68, frame :79 (VICTORY_FAULT_BOOK
  file, 40 frames at given times). The VEH handler on_write (watch.rs:7471, install :7465) notes
  What::Fault :7639, What::Site :7640, What::Open :7539, inside the diagnostics block :7634-7641;
  copystat C::GuardFaults is added at :7636 (also diagnostics). BLIND SPOT (CODE + the L5 finding): a
  write to an already-OPEN page never faults, so the fault log cannot see it; What::Open is a fault on a
  block someone else opened, not a write to an open page. A fault count of zero is NOT evidence of no
  writes (flag 1). A SECOND, larger blind spot (A-P0-1, GUARD-WRITTEN-1): guard() reports blocks written
  from BIT STATE with no fault at all (2.2).
- guard() (watch.rs:4458): `known = clean & !(BESIDE | in_air) | absent` (:4602),
  `written.extend(!known ...)` (:4607). What::Asked noted at :4663 (c = written.len(), diagnostics).
  guards_timed (:3029) tallies ASKS[7] = guard-lock wait ns (:3036); protection changes tally ASKS[8]
  (:4886, :5226, :5303, :6463); the guard() span is timed into copystat C::GuardUs / C::WatchUs
  (:1984-1988). ALL diagnostics, ALL process-wide. These are the existing guard-TIME instruments the
  S2 MS BAR's guard term joins (B-P1-4); per-block guard ms needs a new tally (2.2).
- readcensus.rs (VICTORY_READ_CENSUS / READER_CLASS / CENSUS_PRODUCER_EXEMPT / CENSUS_PIECE_GATE,
  launch_var :58-61, off by default): with_kind :176, Kind NAMES :82 (refresh/send/compare/land/
  copy-run/consumer), KIND_READS/BYTES/PAGES :210-212, record :220, asked_consumers :356,
  census_read_consumers :371, line :425. The doc (:1-2) scopes it to "the title memory OUR OWN code
  reads". Producer reads (refresh/send/compare/land/copy-run) are counted unless
  VICTORY_CENSUS_PRODUCER_EXEMPT=1 (memclass.rs:681-687 read_census_of combines it). BLIND SPOT (CODE,
  flag 2): descriptor reads use raw `read_unaligned` (descriptor.rs:995, 1547, 1557, 1567, 1646-1647,
  1844, 1865) which NEVER call readcensus; the ring's command stream is read raw in list.rs
  (read_unaligned :1660, :1995; from_raw_parts title-pointer slices :863, :874, :1526, :1653, :2047)
  and draw.rs (read_unaligned :4940, :5097, :6484, :6574). The CPU-read census cannot see any of them.
- prepsplit.rs (VICTORY_PREP_SPLIT, off by default): Steps :415, step :436, kinds DRAW_PARTS :199-200
  (pipeline/early_textures/set/tables/constants/root_views/vertex_index), line :703, draw_lap :588.
- perf.rs:1785 line, :1817 "descriptor copies per frame: table fills {:.2} ms in {:.0} calls of {:.0},
  others ...". MEASURED run 190231: table fills 0.66 ms in 7053 calls of 54267, others 0.36 ms
  (DESC-TABLE-REFUTE-B-1.md:133). This is the measured table-fill ceiling, NOT 12-16 ms.
- HostHeap.quick (descriptor/host.rs:282, key :4135-4138, quick_mirror :5674 = VICTORY_QUICK_MIRROR
  default ON, quick_is :4266): the THIRD memo, per-heap per-slot host descriptor keyed on
  (generation<<32)|index, cross-list generation-validated reuse, ON by default (CODE).
- memclass.rs: of_protection :87, pieces :263 (cuts a range where class changes, UNKNOWN where no record;
  takes RECORDS.read() :265 and builds a Vec :266, so EVERY call allocates and read-locks), leaves :450,
  Records struct :111-115 (ranges :112, reservations :113), RECORDS RwLock :117-118, write locks on every
  protection change :139/:188/:226; doc :1-30 (classes; :16-17 the title reads GPU-written pages of its
  1.3 GB pool, reader probe MEASURED 2026-11-28). There is NO reservation_of(addr) helper in this
  baseline (it is the side-branch COPY_CENSUS helper); the reservation base lives in Records.reservations.
- l0_span.rs: the L5-refined `l0_span_allowed` (:102, production body verified in place by Verus against
  `span_ok_math` :63: len >= 16 MiB && start + len <= 2^32), boundary_witness :71 positive control,
  L0_DMA_MIN = 16<<20 :91. shadow.rs:1357 calls it; tests :13142-13146 (exact-fit pass, straddle fail,
  start-at-bound fail, below-floor fail, overflow fail). The Lean architectural spec tie is
  mangrove-zero-copy-audit/lean/{ZeroCopy,Audit}.lean (the ordering model / ContractAccepts).
- xmem.rs: ADDRESS_32BIT=4 :109, TITLE_TOP_BITS=37 :117 (corrected from :113), address_range :126-135
  returns (0, u32::MAX) for any flags carrying ADDRESS_32BIT (:130).
- placeonion.rs: placed_for :386, the whole-buffer requirement `start+len <= placement.end()` :398-400.
- shadow.rs: gpu_writes :6314 RETURNS EARLY for placed copies (:6320-6322); stale_runs :117 takes a page
  when write>taken (:162); land_card :8984, land_back :9089, card_merge :8745, card_merge_relay :8810,
  back_piece :4323, copy_back_with :6701. land.rs piece_at :704, spent :128.
- host.rs: relay_card_back :10102 (the fetch `waiting` clock starts :10340, BEFORE Reset/CopyBufferRegion/
  Close/ExecuteCommandLists/Signal/WaitForSingleObject :10352-10388, so COPY_BACK_WAIT includes the fetch
  list's CPU submit); card_back :10701 (waiting :10760); relay_land :10522 (hand_back.merge :10570,
  COPY_BACK[0] over the whole landing span :10581); settle :11220 (card wait WaitForSingleObject
  :11263-11279 counted in LATE_WAITED/SUBMISSION_US[1] :11282-11283, NOT in COPY_BACK[0]; the copying
  clock :11305, COPY_BACK[0] :11330); sync submit COPY_BACK[0] :12466; relay_wait :7079 (its own
  start/end, LATE_WAITED/SUBMISSION_US[1] :7106-7107); relay_worker :7217 (takes only landable flights,
  landable :4263, fence complete); under_others :5340; list.epoch unique per list :2135-2138;
  entry_burst note :132 (keys by OUR host Location, not the guest RVA). COPY_BACK[1] byte sites
  :7382, :9016, :9048, :10500, :10866.

Side-branch instruments step 1 CONSUMES, not duplicates (each NOT in 8c2ad1e; cite by worktree/commit):
- VICTORY_COPY_CENSUS: max/copy-census a1a8d5095 (build-copy-census copycensus.rs), merged in
  max/perf-launch 72741de73, MEASURED run 230323. Per-reservation refresh ms/bytes + the frame-line check.
- VICTORY_SETTLE_COUNT: max/settle-count 68dfdf19d (build-settle-count host/settle_count.rs). C5 splits
  card (wait start -> relay takes flights) / landing-to-pending-empty / by_copy rebuilt / wake after,
  plus title-blocked ms and queue growth per wait (the critical-path columns, A lens 5).
- VICTORY_BACK_SPLIT / BACK_LOG: max/back-split 5717ac1cf (build-back-split backsplit.rs). Landing split
  card wall vs PC wall vs fetch vs scan vs done; B1 coverage bar (split landing within 10% of frame line).
- VICTORY_CPUONLY_COUNT: max/cpuonly-count cbfbd7d06 (build-cpuonly-count). Buckets watched/guarded/
  NOT_WATCHED, copied vs written vs sampled-changed, callers, flush wall, faults for the 0x500000000 site.
  Its own compare+snapshot costs ~4.6-6.7 ms/frame per site (CPUONLY-COUNT-RUN-1), the precedent that
  sets the per-arm phase rule (2.9). Its ring-site overcount (count 11.2 vs census 1.71 MB) is a known
  P1 to fix before its numbers are used.
- VICTORY_RING_SUB_COUNT + RING_BOOK + POOL_COUNT: build-ringbook (placepool.rs 71b06a266,
  build-ringbook 182f46ffe). S1's census book, writer coverage, pool share of guard/asking/compare/copy.
- HEAP_HOOKS (340 descriptor-heap store sites): THEIRS, build-up4526 (branch up/4526, an upstream fork,
  NOT our line) victory-loader heap_sites.rs / descriptor_sites.rs, and ref wt_native. NOT in
  build-l5-pb14 (step 3 integration, section 3.3; provenance corrected per B-P1-6).
- VICTORY_GPU_RO_LEAVES: max/substrate-wire 32b6f0f8f.
- VICTORY_LATE_UPLOAD_COUNT / ALLOC_WAIT_COUNT / ALLOC_GEN_COUNT / INSTR_BOOK_COUNT / DESC_TABLE_COUNT:
  the other count stages (4.1 item 2). The LATE and ALLOC arms' texts NOW CARRY the no-resetting observer
  correction in place (rev 3, ALLOC/LATE sec 6); their code joins once the flags=0 injected control witnesses
  the late population (2.10, B-P0-1/F1), else `not joined (arm blocked)`.

## 2. TASK A: THE STEP-1 COUNTER SPEC (count-only, default OFF, byte-identical)

Switch `VICTORY_BLOCK_COUNT` (launch_var, default off). OFF = one launch_var/OnceLock read per hook, no
clock, no allocation, no atomic add: the old path byte-identical. ON = the per-block per-frame line below,
printed beside the frame line (target victory_gpu::host, in the Play launcher's log filter). It joins the
existing meters (section 1) and adds the attributions the plan says are missing. It changes no plan,
wait, copy, landing or guard. The count arm's own overhead is CPU cost, stated not hidden (section 2.8);
"byte-identical" is about output BYTES, not timing; no perf win is claimed from the count arm.

THE NO-RESETTING OBSERVER RULE (B-P0-1 hazard closed, F1 deliverable restored; binding on every joined arm):
a count arm is a pure observer only if it never calls a STATE-CHANGING kernel primitive. `watch::writes` is
NOT a pure read: its uncovered path runs GetWriteWatch with WRITE_WATCH_FLAG_RESET (2.10). Any joined arm
that re-asks the watch must use the no-RESETTING `writes_peek` (2.10: tier-1 pure journal, tier-2 a flags=0
non-resetting walk coalesced per reservation per frame, no journal note) or it is NOT byte-identical and is
BLOCKED from the batch. A flags=0 read is allowed (it changes no state); a RESETTING call is not. The block is
enforced by `block_count_observer_no_resetting_call` wired to the real LATE re-ask site (2.10), not by prose.

Baseline choice (GATE): step 1 builds on the CURRENT working line MAX names, which carries the banked
wins (ASK_FLUSH, table_same, quick, the private substrate). Building on a line missing them would re-credit
or regress them. Every hook point below is verified at the read-only reference 8c2ad1e; the side-branch
instruments are cited by commit and joined by the integrator. One commit per stage, count-only, behind the
switch; the BATCH definition and the phase rule are in 2.9 and 4.1.

### 2.1 ASKS: count and wall-ms per block, per flush, split once-per-buffer vs once-per-reservation

Hook: watch.rs kernel_written :702 / kernel_written_in :718 (the GetWriteWatch walk), ask_once :1521,
ask_ahead :927, ask_rest :1535. Per ask, record (reservation key, wall-us, flush id, population).

POPULATION TAGGING AT EVERY CALLER (A-P1-1, the fix that makes the split load-bearing): a thread-local
population kind is set at EVERY caller before the ask, and read inside kernel_written. The lanes:
- per-copy: `writes` (:1918) / `ask_run` (:1868). This is the population step 3/7's ASK_FLUSH removes
  (the ~400 per-copy asks the design's own cited comment :1047-1055 records). Revision 1 left it untagged.
- per-range: `ask_rest` (:1535).
- per-submission (grouped): `ask_ahead` (:927) / `ask_once` (:1521).
- per-flush: `ask_more` (:1202), `ask_also` (:1619), `ask_uncovered` (:1631).
- per-reservation: `reservation_walk_pages` (:1183) / `ask_reservation_once` (:1159) under ASK_FLUSH.
- early: `ask_early` (:1430) calls writes directly every round.
- `untagged`: a lane that MUST read 0. Any ask arriving with no tag is a spec bug, not "other".
Two populations counted SEPARATELY for the prize: once-per-buffer (per-copy + per-range, the old path)
vs once-per-reservation (ask_by_res under ASK_FLUSH, PB-22, the banked cost that REMAINS). Step 3's prize
= (once-per-buffer ms) - (once-per-reservation ms added), NOT the whole asking ms. Do not re-credit the
banked win.

KEY CHAIN (A-P1-4, "block" defined): guard block (64 KiB) -> containing protection range -> containing
reservation (Records.reservations :113) -> THEIRS title RVA (via the crosswalk 2.6). The per-ask row key
is (reservation base, class) with a per-reservation total (B-P2-4); a guard block that straddles two
reservations is split by bytes and counted in both, or refused into an `unmapped` lane (stated rule, not
silent). A range with no containing reservation is its own UNKNOWN row.

THE `home:` COLUMN (RECHECK F4, the producing counter for "count ONE home per reservation", B-P0-3): every
reservation row carries a `home:` field naming WHICH home served it: `copy-path` (the copied_buffer/card_for
fallback), `lowprivate` (watch/lowprivate.rs, the write-watched 32-bit substrate + L0 DMA), or `pool` (the
OP-9 host pool, UNBUILT in the count batch). It is read from the PLACEMENT DECISION SITE, not inferred: the
copied_buffer/card_for path (shadow.rs:10691 `card_for(size)`) and `try_open_low_l0_dma(start, len, allow_uav)`
(shadow.rs:10698, inside that path) are where the home is chosen; the count hook records the selected home
once per reservation per frame. The rule "the count stage counts ONE of them per reservation, never both"
(3.13 lowprivate row) now has a PRODUCING LINE: a reservation served by lowprivate prints `home: lowprivate`
and its bytes/ms land in that home's lane only; a reservation served by the copy fallback prints
`home: copy-path`. In the count batch OP-9 is UNBUILT and the host pool is absent, so `home: pool` never
prints (the pool+lowprivate conflict cannot occur yet); the column still produces the one-home attribution
for the homes that DO exist (copy-path / lowprivate). Must-fail: `block_count_one_home_per_reservation` (a
reservation served by lowprivate with a copy fallback present prints ONE home and its bytes land in one lane;
FAILS if both homes are counted for one reservation, F4). Must-pass: `block_count_home_column_from_placement_site`.
The pool+lowprivate MUTUAL-EXCLUSION conflict test is assigned to the OP-9 BUILD stage (4.1 item 4), where the
pool exists, NOT to the count batch (3.13, F4): until OP-9 joins it can only run as a fold/mock against a
simulated pool, and it is labelled as such.

UNITS (A-P1-2): every time column says `thread-sum` or `wall (thread)`. A thread-sum column carries a
per-thread max beside it (the SETTLE-COUNT review lesson). A frame-time budget is compared ONLY to wall
on the named thread, never to a thread-sum. The block's asking share is reported against the frame's
total asking on the SAME basis; our measured write-watch asking ~2.0-2.2 ms median (board 13:0x) is a
SUBMITTING-THREAD WALL wait, so it is compared only to the submitting-thread wall column, not to the
flush/early thread-sum. THEIRS ~4.5 ms is a different machine/scene, do not transfer.

RESERVATION LOOKUP (B-P1-3, A-P1-9): the count path uses a NON-ALLOCATING single-record lookup
`class_of(addr) -> Option<(base, len, class)>` (one BTreeMap::range(..=addr).next_back() under the same
RECORDS read lock, no Vec), NOT `pieces` (which allocates a Vec and read-locks every call, memclass.rs
:263-266). `pieces` stays for the copy paths that need the cut list. A thread-local last-reservation
cache avoids even the read lock on the hot path when the reservation is unchanged. The per-call cost is
honestly "a read-locked range query (cached)", not "one atomic add".
CACHE INVALIDATION (RECHECK F9, the stale-class fix): the row key is (reservation base, class) and memclass
takes RECORDS.write on EVERY protection change (:139/:188/:226), which can alter the CLASS while the base is
unchanged; a cache keyed by base alone returns the stale class and the row lands in the wrong class lane.
memclass already bumps a GENERATION atomic (memclass.rs:122, `fetch_add(1, Relaxed)` at :176/:216/:229) on
every protection change. The cache stores (base, len, class, GENERATION-snapshot) and RE-QUERIES whenever
the current GENERATION differs from the snapshot (one relaxed atomic load per call, no lock on the hot path
when unchanged). So a protection change invalidates the cached class even when the base is unchanged.
Must-fail: `block_count_reservation_cache_invalidates_on_class_change` (a protection change that alters the
class with the base unchanged, then a count call: the row lands in the NEW class lane; FAILS if the cache
returns the stale class, F9). Must-pass: `block_count_cache_generation_keyed`.

Positive control (instrument-live): inject a known dirty page into a watched reservation in the test
harness; the ask MUST name it and the per-block count MUST increment. A zero ask count on a block known to
be written means the instrument was never installed, not that the block is quiet.
Must-fail: `block_count_ask_split_separates_populations` (a per-buffer ask and a per-reservation ask over
the same block land in different tallies; FAILS if they are summed); `block_count_ask_live` (the injected
dirty page is counted; FAILS if note() is a no-op); `block_count_ask_untagged_lane_zero` (a real
watch::writes call with no caller tag lands in `untagged`; FAILS if the per-copy population is invisible
or mis-tagged, A-P1-1); `block_count_ask_units_labelled` (a thread-sum column compared to a wall budget
FAILS; A-P1-2). Must-pass: `block_count_ask_population_per_caller` (each caller's lane increments);
`block_count_per_thread_max_present`.

### 2.2 GUARD: faults AND the bit-state "reported written without a fault" population, with guard ms

Hook: watch.rs on_write :7471, faultbook::note What::Fault :7639 / What::Open :7539 / What::Site :7640;
guard() :4458, the bit-state extension :4607, What::Asked :4663.

THE GUARD'S COST IS A BIT, NOT A FAULT (A-P0-1, the largest blind spot): guard() builds `written` from
`!known` bits (:4602-4607), where known = clean & !(BESIDE | in_air) | absent. It returns those blocks to
the refresh, which copies them (Batch::update -> shadow.update, host.rs:15421). NO fault handler runs for
that path. MEASURED (GUARD-WRITTEN-1, CPUONLY-COUNT-RUN-1, run 20261203-001312): site 0x500000000 shows
0 guard faults and still 20.6 MB/frame called written from watch bits, 21.0 MB/frame copied, 14.8 ms
thread. The 0 is REAL; the population is elsewhere. Counting faults alone reads a real 0 as "nothing to
remove" and would sink step 2's prize estimate.

THE FIX (count-only, RECHECK F2 closed): at watch.rs:4607 (after `written` is extended), a per-guard-block
tally of "reported written WITHOUT a fault", classified into EIGHT exhaustive, disjoint classes (the six
of GUARD-WRITTEN-1 scoped to site 0x500000000, plus the skip/arming class the per-block all-sites tally
newly meets, plus the repeat bit):
(i) BESIDE set; (ii) in_air; (iii) foreign; (iv) left_alone (kernel/changing ranges); (v) protected but
not clean (cover failed / other view); (vi) not protected and rearmable-false or arm failed, EXCLUDING
resting-after-fault blocks (see the fault-edge exclusion below);
(viii) BEING ARMED BY ANOTHER ASKING (skip/arming, PS_LEFT): a CLEAN block that `known &= !g.arming.word`
(:4603-4605, port_guard skip on) reports written and leaves as is (:4627-4632, `port_count(PS_LEFT, 1)`).
It is clean, so it is NOT iii-vi (those are !clean) and NOT BESIDE/in_air; it fits none of the six. This
class is its own lane, counted whenever skip is on. The eight classes partition the !known population at
:4607 (a block is reported written when !absent and (!clean OR BESIDE OR in_air OR (skip AND arming))).
plus (vii) a repeat bit (block also reported in the PREVIOUS asking with no fault and no BESIDE between).

THE FAULT-EDGE EXCLUSION (F2 GAP 2, named mechanism, not just the must-pass outcome): a block opened by a
write fault is recorded in `Guards.opened` (:3225, set by `opened()` :3261, called from the handler :7610)
and `rests` (:3256) keeps it un-rearmable for the rest window. At the next guard() it is !clean (opened) ->
reported written :4607, AND the fault was already counted. To keep the bit-state tally disjoint from the
fault tally: SUBTRACT every block in `g.opened` whose opening Instant is since the last asking from the
bit-state tally and count it ONLY in the fault/opened tally; class vi excludes resting-after-fault blocks
(`g.rests(block, rest)` true via `opened`). The exclusion is BEST-EFFORT, named not hidden: `opened` is
bounded at MANY = 1<<13 = 8192 and evicts under pressure (:3262-3267: retain entries younger than 50 ms,
then clear if still full), so under heavy faulting an evicted block re-enters the bit-state tally. The
count arm PRINTS the eviction count (a counter incremented at the :3264 retain / :3266 clear) beside the
bit-state row, so a reader knows the exclusion's coverage; the "without a fault" label is bounded by that
eviction count, never claimed exact under heavy faulting.

THE "FAULTS (ALL)" HOOK MOVES TO THE TOP OF THE WRITE-FAULT BRANCH (F2 GAP 3): the always-compiled
`faults (all)` tally hooks at watch.rs:7510-7512 (right after `let block = at / BLOCK;`, beside the existing
always-compiled `prepsplit::any(FAULTS)` span :7512), BEFORE the store-beside early return (:7515-7523,
`titlewrite::store` -> `return EXCEPTION_CONTINUE_EXECUTION` :7522). A tally hooked only at the open path
(:7636 C::GuardFaults / :7639 What::Fault, both diagnostics-only) counts OPENED faults, not "all": the
store-beside faults return at :7522 WITHOUT reaching :7636/:7639, so their only record would be the BESIDE
class (i). Hooking the top counts every write fault (store-beside, opened, open-page/spurious :7539) before
any early return. `faults that opened a block` hooks at :7610 (`g.opened(block)`); `open-page faults` at the
:7537-7541 spurious/open branch. Print `faults (all)`, `faults that opened a block`, `open-page faults`, and
`reported written without a fault (eight classes + repeat, eviction count)` SIDE BY SIDE. NEVER print a bare
`faults 0` as the guard row. What::Asked (:4663, c = written.len()) is the cheapest per-asking count of the
same population at range granularity; extend it per reservation. The fault tally itself is compiled ALWAYS
(not diagnostics-only) so a release exe can count it (A-P1-3); faultbook stays the diagnostics file.

TALLY PLACEMENT vs THE GUARD MS SPAN (RECHECK F3, see 2.8/3.2): the per-block CLASSIFICATION (the bit tests
that read g.clean/BESIDE/in_air/arming/opened/rests under the guards lock) stays inside guard(), but the
tally ACCUMULATION (the atomic adds, the class_of reservation lookup and the per-reservation ms add) moves
OUTSIDE the C::GuardUs span (:1979-1988) that reports guard ms: guard() returns a cheap per-block class tag
beside `written` (OFF: the same Vec as before, byte-identical; ON: the tags too), and the count hook in
writes_with AFTER the C::GuardUs add (:1985-1988) does the accumulation. The residual in-span classification
cost is measured PER SITE with its own Instant pair and printed as a self-cost row; the MS BAR applies to
the NET (3.2). So the guard ms term is not inflated by the tally's own accumulation cost.

GUARD MS (B-P1-4, the S2 MS BAR's guard term): add the VEH handler's us per block (the handler exists,
:7471) and the guard() span us per reservation (the span is already timed into copystat C::GuardUs
:1984-1988; extend it per reservation). The process-wide guard-lock wait (ASKS[7] :3036) and
protection-change ns (ASKS[8]) are diagnostics context, joined from S1 POOL_COUNT, not per-block. The
MS BAR is computed by joining step 1's asking ms + the guard ms here + S1's compare ms IN THE SAME RUN
(3.2); each term names its line.

THE OPEN-PAGE BLIND SPOT IS STILL NAMED (flag 1): the guard log is blind to writes while a page is open,
so a fault count of zero is NOT evidence of no writes. Step 1 ALSO reports, per block, the independent
byte-canary's detected TITLE writes (when the canary arm is on, section 2.7), and distinguishes:
- CONTENT CORRECTNESS: the canary byte diff (did the bytes change?).
- WRITE-EVENT COVERAGE: did the book/hook predict the write event? A canary that only checks content can
  miss an unrecorded write that happened to write the same bytes (net-zero transient); the write-EVENT
  coverage needs the book set vs the canary set, not just the byte diff.
For step 1 (count-only) the canary is a SEPARATE diagnostic arm (its own phase, 2.9), never a live guest
write in the count arm (RING-ROUTE MC2 / B's count-only exception). The fault counter alone is reported
with its blind spot named.
Positive control: inject a write to a GUARDED page -> fault counted; inject a write to an OPEN page ->
fault NOT counted but the canary counts it (proving the blind spot is real and the canary sees it).
Must-fail: `block_count_guard_written_without_fault` (a block not clean reported at two consecutive
askings with no fault: the bit-state tally is 2, the fault tally 0; FAILS if the design reports the block
as quiet, A-P0-1); `block_count_open_page_write_not_faulted` (an open-page write increments the canary,
not the fault tally; FAILS if fault count 0 is claimed as no writes); `block_count_fault_live` (a
guarded-page write is counted); `block_count_faults_all_includes_store_beside` (a store-beside fault that
returns at :7522 increments `faults (all)`; FAILS if the tally hooks only the open path :7636, F2 GAP 3);
`block_count_bit_state_excludes_fault_opened` (a block in g.opened since the last asking is counted in the
fault/opened tally and NOT the bit-state tally; FAILS if the same write event lands in both, F2 GAP 2).
Must-pass: `block_count_guard_bit_state_eight_classes` (each of the eight class lanes increments on its
injected state, INCLUDING class viii: a CLEAN block being armed by another asking with skip on, reported
written and left PS_LEFT :4627, increments the arming lane and none of iii-vi, F2 GAP 1);
`block_count_fault_opened_tally` (a block opened by a fault increments the fault and opened tallies, not
the bit-state tally, via the named g.opened exclusion); `block_count_opened_eviction_count_printed` (under
>8192 opened blocks the eviction count is printed beside the bit-state row, bounding the exclusion);
`block_count_guard_ms_per_reservation`; `block_count_guard_tally_outside_guardus_span` (the per-reservation
guard ms does NOT include the tally accumulation cost; FAILS if the atomic adds sit inside the :1979-1988
span, F3).

### 2.3 COPY-BACK: FETCH-granularity rows, wait-vs-move, and the three answers

Hook: COPY_BACK[0] (host.rs:1160) accumulated at relay_land :10581, settle :11330, sync submit :12466;
COPY_BACK_WAIT[0/1] (:1166) at relay_card_back :10405 and card_back :10794; the byte sites COPY_BACK[1]
(:7382, :9016, :9048, :10500, :10866); land.rs piece_at :704, spent :128; shadow.rs land_card :8984,
land_back :9089, card_merge :8745, card_merge_relay :8810, back_piece :4323, copy_back_with :6701.

THE WAIT IS PER FETCH, NOT PER BLOCK (A-P0-3, the attribution fix): one COPY_BACK_WAIT span is taken per
FETCH over a `pieces` vector collected across flights and shadows (relay_card_back :10340-10405,
card_back :10760-10794). A fetch can cover pieces of SEVERAL blocks. There is no per-piece wait. So step 1
reports copy-back at FETCH GRANULARITY:
- one row per fetch: its block set, per-block bytes (put back and scanned, attributable per piece), the
  fetch span, and the merge span.
- the two parts are RENAMED honestly: `fetch span (submit plus wait)` and `merge span`. The timed
  `waiting` clock starts at :10340 BEFORE Reset/CopyBufferRegion/Close/ExecuteCommandLists/Signal/
  WaitForSingleObject, so COPY_BACK_WAIT is a SUPERSET of card wait: it includes the fetch list's CPU
  submit. A decider that means to cut card wait would partly cut CPU submit cost (I_Lim, removable by
  batching), not card time. The label says so.
- per-block ms: EITHER omitted (NO per-block ms column) OR explicitly DERIVED with the residual printed and
  the word DERIVED on the column. Never an unlabelled per-block wait. THE APPORTIONMENT BASIS IS NAMED
  (RECHECK F6): DERIVED ms is proportional to SCANNED bytes (not put-back bytes), because the fetch spans
  every piece SCANNED while it puts back only the changed runs, and the wait is per fetch independent of
  bytes. The two byte columns (put back, scanned) give different apportionments; scanned is the basis since
  it is what the fetch's span covers. It is a PROXY, not a causal attribution (the wait is not caused by the
  bytes); the residual is ZERO BY CONSTRUCTION under proportional apportionment and is printed for rounding.
  Must-pass: `block_count_derived_basis_scanned_named` (the DERIVED column names scanned bytes as its basis
  and prints the rounding residual; FAILS if the basis is unnamed or put-back is used silently, F6).
- RECONCILIATION BAR: per-block parts plus residual reconcile to COPY_BACK[0] and COPY_BACK_WAIT[0] per
  frame (the BACK-SPLIT B1 pattern, within 10%). The `moving = total - fetch span` subtraction is per LANDING,
  not per block; it is reported at fetch/landing granularity.
This decomposition ALREADY EXISTS in the frame line's two counters (section 1); step 1 attributes it per
fetch and joins it to the settle instrument (2.5) so the double-count is resolved, not repeated.

The three step-6 answers, and the OBSERVATION that distinguishes them per block:
- (a) the card keeps it (the guest never reads it): observation = CPU reads of the block = 0 (readcensus
  WITH the read_unaligned fix, section 2.6, consumer-only) AND the class is GPU-RO or the GPU-written data
  is never read. memclass::leaves :450 already leaves GPU-RO undeclared under unified_back=1 (CODE).
- (b) the card writes the game's memory directly (SHARED home): observation = CPU writes only, CPU reads
  = 0, and the late-write path is made safe (the CAS + placed declaration, section 3.5). For a GPU-writable
  block this is a NEW late-write path, not a free win.
- (c) a reader hook fetches only what it reads: observation = CPU reads > 0 of GPU-written data, and the
  reads are enumerable (which ranges, which reader). Requires flag 3's visibility/ordering/lifetime.
Positive control: a known GPU-RO piece counts 0 CPU reads and 0 copy-back; a known shader-written piece the
title reads counts > 0 CPU reads and > 0 copy-back. A block whose copy-back reads 0 with no injected landing
means the instrument is dead.
Must-fail: `block_count_back_wait_not_multiplied` (a fetch covering blocks A and B must not add its whole
wait to both; the per-block column plus residual sums to the frame's COPY_BACK_WAIT[0]; FAILS if a
two-block fetch doubles the wait or leaves the frame total unreconciled, A-P0-3);
`block_count_back_split_wait_vs_move` (the fetch span and the merge span land in different tallies; FAILS
if summed as one); `block_count_back_three_answers_observable` (a GPU-RO piece, a CPU-write-only piece and
a CPU-read GPU-written piece classify to (a), (b), (c); FAILS if the CPU-read census is blind to the
descriptor reads that decide (b) vs (c)). Must-pass: `block_count_back_single_block_fetch_exact` (a fetch
covering one block reproduces the fetch's own span exactly); `block_count_back_reconciles_to_frame_line`.

### 2.4 COPY-UP per block: ALL SIX PREPARING sites, refreshes joined from COPY_CENSUS

THE MISSING DELIVERABLE (A-P0-2): the job statement promises bytes AND time copied up per block.
Revision 1's 2.4 split only the deferred inline steps at :14337 (1 of 6 PREPARING[0] sites). Refreshes are
the dominant copy population: MEASURED (PERF-LAUNCH-1, run 230323) copies 48.3 MB / 23.7 ms summed thread,
of which refresh is 40.9 MB / 23.4 ms and one site (0x500000000, +16 GB, cpu-only) is 21.7 MB / 16.3 ms.
THEIRS rcopy2 attributes 11.9-12.7 ms to the 1.3 GB block's refreshes. None of that appeared in revision 1.

THE FIX: split by step KIND and by destination reservation across ALL SIX PREPARING[0] sites:
- :14337 deferred inline (Step::Copy :14179 -> copy_mapped :15974, Step::Fill :14205, Step::Placed :14226,
  Step::Plane :14326): the guest's own small buffer copies + placed pieces + fills. Count calls, bytes, us
  by kind. The cost is per-step OVERHEAD (copy_mapped setup, watch::wrote :14197, send_copied :14201,
  prepsplit), not bytes: many tiny copies.
- :15421 per-range refresh (Batch::update :15406 -> shadow.update): CONSUME COPY_CENSUS (side-branch
  max/copy-census a1a8d5095, merged in max/perf-launch 72741de73), which already hooks Batch::update for
  refresh ms/bytes per reservation, keys by reservation_of, labels copies ms as SUMMED THREAD time, and
  prints a check line against the frame line's copy_mb/back_mb. Join it; do NOT write a second unreconciled
  copy counter. If the join is not in the exe, port its Batch::update hook and check line.
- :15726 batch spread (thread sum replaced by wall), :15817 gathered fills, :15890 retain_changed in
  flush_all, :15912 the ask_ahead span in flush_all: each named, each attributed or printed as a residual.
RECONCILIATION BAR (A-P0-2): the sum of per-block copy-up and copy-back plus the named residual equals the
frame line's copies MB and back MB within a stated bar (10%, the BACK-SPLIT B1 pattern) on EVERY printed
line. The residual against the six sites is printed, not hidden.
Report per block: the ms split by kind (thread-sum, with per-thread max), so step 5/6 know they attack the
per-step overhead of many small copies + placed prepare + the refresh volume, NOT one bucket.
Positive control: a known small copy, a known placed piece and a known refresh each increment their kind
tally; the census check line reads diff 0.00 on a covered frame.
Must-fail: `block_count_copies_reconcile_with_frame_line` (the per-block parts plus residual do not add to
the frame line, or the refresh population is absent; FAILS as revision 1 stood, A-P0-2);
`block_count_small_copies_by_kind` (a tiny Step::Copy and a Step::Placed land in different kind tallies
with their own us; FAILS if all copy ms is one bucket). Must-pass:
`block_count_refresh_per_reservation_joins_census` (a known refresh increments its reservation's refresh
ms/bytes and the census check line stays within bar).

### 2.5 COPY-BACK vs SETTLE: the double-count resolution (the largest single number, G-1/G-6 trap)

CODE (verified at 8c2ad1e): the frame line's "copying back" = COPY_BACK[0]. In the RELAY path
(relay_land :10522-10581) the timed span INCLUDES relay_card_back (the card FETCH, whose wait is
COPY_BACK_WAIT :10405) + hand_back.merge (:10570) + copy_back_done. In the NON-relay settle path
(:11220-11330) the card WAIT (:11263-11279, WaitForSingleObject) is counted SEPARATELY in LATE_WAITED /
SUBMISSION_US[1] (:11282-11283) and is NOT in COPY_BACK[0]; COPY_BACK[0] there = card_back + hand_back
(:11305-11330). The relay line (:7446-7452) says the frame line's "copying back" IS the relay's landing
time, and "settles" are waits of OTHER threads for it.

The settle instrument (side-branch max/settle-count 68dfdf19d, C5) times, on the SUBMITTING thread:
card = wait start -> the relay thread TAKES the flights; landing = to pending-empty. PERF-LAUNCH-1
(MEASURED run 230323, shop, L0 open): settle 0.96 waits/frame 7.0 ms = card 6.7 + landing 0.3.

OVERLAP (CODE + MEASURED): the submitting thread's settle wait (relay_wait :7079, waits line.is_empty()
&& !settling) runs WHILE the relay thread does relay_land. So the settle "landing" component and COPY_BACK[0]
are the SAME wall interval observed from two threads. CORRECTION (A lens 5): the settle "card" component
(GPU execution before the relay takes flights) and COPY_BACK_WAIT (the FETCH SPAN, submit plus wait, 2.3) are
SEQUENTIAL for one landing, NOT overlapping: the relay takes a flight only once its fence is complete
(relay_worker :7217, landable :4263), and the fetch runs after the take. Revision 1 said they "partly
overlap" and presented it as established from code; it was not. The union rule is unchanged, but the
premise is corrected: the card component precedes the fetch; the overlap that matters is submitter-settle
vs relay-landing, which IS concurrent. In the NON-relay path the wait and the copy are sequential, so
union = sum there (stated, not assumed).

BUT the runs differ: THEIRS rdma1/2 (185 MB PC, frame 24.6-25.5, copy-back 10.2-10.9) vs OURS PERF-LAUNCH
230323 (shop L0 open, frame 43.0-43.6, settle 7.0, copy-back 1.0 MB put back of 14 MB scanned ~5.4 ms est).
Different scenes, configs, frame times. The 10 ms and the 8-9 ms are NOT the same measurement and must not
be compared across scenes or draw counts.

RESOLUTION (step 1 counter, the smallest fix): per frame, on a COMMON clock, report
- COPY_BACK[0] total, COPY_BACK_WAIT sub-component (the FETCH SPAN, submit plus wait, 2.3), moving = total - fetch span (per landing);
- the submitting thread's settle wait total (join settle_count C5);
- the wall-clock INTERSECTION of (submitter settle wait) and (relay landing span), and their UNION.
The prize for "cut copy-back" (step 6) PLUS "settle cure" is the UNION removed, counted ONCE. Never sum the
two. Every number carries its run id, scene, config and draw count. If the intersection is most of both,
say so: they are one cost from two sides. This is the explicit G-1/G-6 fix the user ordered.

CRITICAL-PATH COLUMNS (A lens 5, the missing frame cost): the wait is a measured cost, NOT necessarily
frame time. PERF-LAUNCH-1 records "title hooks saw 0 waits; queue ~20 lists at start and end of each wait,
never grew", so the submitting thread may not hold the title. Join SETTLE-COUNT C5's title-blocked ms and
queue growth per wait. WITHOUT them a later "prize" from this number can be real cost and zero frame gain.
They are a GATE on any prize claim from the settle/copy-back number.

THE WAIT IS A MEASURED COST, NOT NECESSARILY RECOVERABLE FRAME TIME (user tightening, step 6). Removing
UNNECESSARY waits is the objective; NECESSARY SYNCHRONIZATION MUST REMAIN. The deliverable is the SPLIT of
the card wait into removable vs necessary, consumed from ALLOC-VERSION-WAIT-DESIGN-1 sec 5.6/6 (CODE +
MEASURED, revised sec 14 answers the refute):
- NECESSARY (stays, NOT a prize): the needed writer's OWN card work (the card must compute the GPU result
  the bytes need; most of the measured 6.7 ms, GUESS fits "all U6, writer in the air"); AND the earlier
  UNRELATED flights' CARD execution the needed writer queues behind (queue order, PB-8: the card runs lists
  in order, so the writer's work finishes only after earlier work; removable only by reordering the card,
  which breaks PB-8). Both are ATTRIBUTION ONLY, not build triggers (A-P1-1).
- UNNECESSARY (the only prize): the CPU LANDING of unrelated earlier flights included in the ordered
  landing (removable by serving A's refresh from the card after A's writer's GPU fence, plan_from_writers;
  at most a fraction of the 0.3 ms landing part); redundant re-asks; and multi-refresh decoupling (when
  several allocations are under writers, scoping lets A proceed without B's later writer; UNKNOWN share,
  the measured wait has ~2.7 pieces so few refreshes are involved).
So step 1's counter reports, per wait: own-card ms, earlier-unrelated CARD ms (necessary), earlier-unrelated
LANDING ms (removable), the fence-value gap, and the refreshes-under-writer share (W3). The prize is at most
a fraction of the 0.3 ms landing + decoupling, NOT the whole 7-9 ms. The decider keys on the REMOVABLE parts
only (ALLOC sec 6, must-fail T13 `contract_alloc_decider_removable_only`: a wait whose earlier-unrelated
component is ALL card with landing ~0 and W3=1 MUST NOT green-light the scoped wait). The removable fraction
is UNKNOWN until counted; do not claim the whole 8-9 ms as recoverable.
Must-fail: `block_count_back_settle_overlap_counted_once` (a frame where the submitter waits through the
relay landing reports intersection > 0 and the prize uses the union, not the sum; FAILS if the design adds
copy-back ms and settle ms as separate prizes); `block_count_wait_removable_vs_necessary` (own-card and
earlier-unrelated-card land in the NECESSARY tally, earlier-unrelated-landing in the REMOVABLE tally; FAILS
if the whole card wait is claimed as prize). Must-pass: `block_count_settle_critical_path_columns`
(title-blocked ms and queue growth present per wait); `block_count_nonrelay_union_equals_sum`.
NOTE (A-P1-8): the removable-vs-necessary split needs ALLOC C0's W2 and the settle intersection needs C5's
common-clock intervals; those are stage-2 instruments. In a step-1-alone commit these print
`not joined (switch off)`, and their must-fails run in the BATCH (2.9, 4.1), not as stubs.

### 2.6 The block crosswalk, the run card, 5eb1fc2, and the CPU-read census blind spot (flag 2)

CROSSWALK: their block ids are title allocation-site RVAs (copysite.rs place :23, `region::site_of`); ours
are guest reservation bases (memclass RECORDS / reservations :113). Our tree does NOT key by guest code RVA,
and entry_burst (host/entry_burst.rs:132) keys by OUR host call Location, not the guest RVA, so it is NOT the
crosswalk source. Step 1 prints, per block row, our reservation base+len+class. PRIMARY JOIN = base+len
(B-P2-4: the alloc-caller RVA capture can miss commit-time sites and placeholders); FALLBACK = capturing the
guest alloc caller RVA at the xmem XMemVirtualAlloc hook (count-only, a new capture) OR matching base+len
against the reservation bases their runs publish (e.g. POOL-GATE-FIX-1 MEASURED 0x2fb30000+0xae00000 for the
1e8649f registered buffer). Without it the two baselines cannot be joined. The crosswalk is a step-1 OUTPUT,
not an assumption; the RVA-capture option is count-only and off byte-identical.

THE RUN CARD (B-P1-1, "one baseline" made reproducible): the crosswalk joins block IDENTITY, not
CONFIGURATION. His per-block numbers were taken with his tracking set; ours with ours (unified_back 1 and
the banked switches change which GPU-RO pieces are declared and therefore what the asks and copy-back are).
Two rows joined by base+len but measured under different switch sets are NOT comparable. So 2.6 carries a
run-card subsection and a reproduction recipe:
1. FREEZE both revisions (port-map-response P1-1): the contributor's native-backend head plus its
   uncommitted changes as a named commit, and our combined baseline as a named commit.
2. OBTAIN his run card for rdma1/2, rcopy2, rwc1, rmovers1: spot coordinates, clock, list count, save, full
   switch set, draws and whether draws were matched. findings-exchange section 10 asks for this; it is a
   NAMED DELIVERABLE of the exchange, not an assumption.
3. REPRODUCE as an OFF/ON ABBA of the host pool on ONE tree (the combined baseline), at HIS spot with HIS
   switch set and list count, matched draws, AND at OUR shop spot with OUR set, matched draws. The quantity
   to reproduce is the DELTA, never the absolute 25 ms.
4. The crosswalk confirms the row served by the pool is the SAME reservation (base+len primary).
5. Mark every joined row COMPARABLE or NOT COMPARABLE in the table, with the reason. Without the marks the
   table is a collection, not a baseline. NO cross-branch comparison is drawn from two rows whose switch
   sets differ.
Must-fail: `crosswalk_rows_marked_comparable` (two rows with differing switch sets summed or ranked; FAILS);
`run_card_five_fields_present` (a reproduction attempted without the run card; FAILS). Must-pass:
`crosswalk_base_len_primary_join` (a known block joins by base+len); `pool_delta_reproduced_not_absolute`.

5eb1fc2 (1.8 GB, NEW): the counters key by RESERVATION, so any block gets a row. BUT a zero row is not
evidence (A-P1-5): 5eb1fc2 is "never tracked by us"; if nothing watches, guards or copies it, its
ask/fault/copy/copy-back lane is zero BY CONSTRUCTION. Each row carries a COVERAGE WORD per counter:
`tracked` (in a reservation and in at least one watched/guarded/copied range), `known-clean` (asked and
found nothing), `not-tracked`. A `not-tracked` zero prints `n/a`, NEVER `0`. For 5eb1fc2 specifically,
admission stays on the CPU-read census, and the block row says `copy-up n/a (no PC copy)`. Its asks, faults,
copies and copy-back are attributed like the others WHEN tracked. PLUS its CPU-read census (below) to
confirm on OUR tree the THEIRS reader-audit finding (rbarreads1: no CPU reader, RING-ROUTE-REFERENCE-1.md:191)
before its SHARED-card target is admitted.

CPU-READ CENSUS BLIND SPOT (flag 2, CODE): readcensus counts reads at the host read paths via with_kind
(:176) / record (:220). Descriptor table reads use raw `read_unaligned` (descriptor.rs:995, 1547, 1557,
1567, 1646-1647, 1844, 1865) and NEVER call readcensus. The ring's command stream is read raw in list.rs
(read_unaligned :1660, :1995; from_raw_parts title-pointer slices :863, :874, :1526, :1653, :2047) and
draw.rs (read_unaligned :4940, :5097, :6484, :6574). So the census is blind to exactly the reads that keep
the ring out of card memory and that decide whether 5eb1fc2 is CPU-read.

THE FIX (count-only, off byte-identical), SPLIT BY RESERVATION (A-P1-6):
- route the raw loads through a thin inline counted helper `read_desc<T>(ptr) -> T` that, WHEN the census
  is on, notes (addr, size_of::<T>, kind) and then performs the IDENTICAL read_unaligned; WHEN off, the same
  load with no note (byte-identical). The OFF path is PROVEN identical by a cfg/const-generic that compiles
  to the same expression, checked by disassembly or a baseline A/B (B-P2-2: a hot-load refactor can change
  timing even when it changes no byte).
- TWO censuses, not one: the SHADER-HEAP census (descriptor tables, which live in SHADER_HEAPS, NOT the
  27 MiB ring, DESC-TABLE-REFUTE-B P0-4) and the RING census (command stream, the list.rs sites). Instrument
  the enumerated raw reads in BOTH, plus draw.rs:4940/:5097/:6484/:6574. The instrument list is an
  ENUMERATION (grep read_unaligned + from_raw_parts over title pointers), not a fixed handful; the four
  draw.rs sites and the list.rs slice sites are added to revision 1's descriptor-only list.
- PRODUCER vs CONSUMER (A-P1-6a): readcensus::record is called by the copy paths (host.rs:15992, :16114,
  texture.rs:1590) as well as consumer reads; its kinds include refresh/send/compare/land/copy-run. So a
  block we copy shows CPU reads from OUR OWN copies. Require VICTORY_CENSUS_PRODUCER_EXEMPT=1 for the
  consumer-read columns (the switch exists, readcensus.rs:60, asked_consumers :356 / census_read_consumers
  :371), OR print producer and consumer reads in SEPARATE columns. The positive control "a GPU-RO piece
  counts 0 CPU reads" uses the CONSUMER column, or it fails when the piece is refreshed.
- SCOPE (A-P1-7): the census counts OUR code's reads, NOT the title's own native loads (readcensus.rs:1-2).
  "Zero CPU reads on OUR tree" is NOT the same proposition as "no CPU reader". 5eb1fc2's shared-card
  admission needs BOTH halves; the title-load half is U_Lim until a read-observing mechanism exists (a read
  guard / access-checked mapping). The THEIRS audit (rbarreads1) is evidence for the title half, not a
  licence. Add a positive control for a title-side read if one is built.
Positive control: a known descriptor read and a known ring command-list read each increment their census;
with either helper removed they read 0 (the blind spot is demonstrated, not assumed).
Must-fail: `block_count_read_census_sees_descriptor_reads` (a raw read_unaligned descriptor read is counted;
FAILS on the current census); `block_count_ring_census_sees_list_reads` (a list.rs ring read is counted;
FAILS if only descriptor.rs is instrumented, A-P1-6); `block_count_5eb1fc2_cpu_reads_zero_or_not` (the
block's CPU-read tally is reported with the descriptor reads included; a shared-card admission keyed on a
blind census FAILS); `block_count_not_tracked_prints_na` (a not-tracked zero printed as 0 FAILS, A-P1-5);
`block_count_census_scope_our_code_only` (a claim that the title's native loads are counted FAILS, A-P1-7).
Must-pass: `block_count_producer_consumer_split`; `block_count_coverage_word_per_row`;
`block_count_title_read_half_named_U_Lim`; `read_desc_off_path_identical`.

### 2.7 The independent byte-canary arm (the authority for flag 1, consumed from the instruction book)

Step 1 does NOT build the canary as a behaviour change; it reports the canary's counts when the separate
diagnostic arm is on. The canary spec is the instruction-book revision 2's CORRECTED WINDOW (A-P0-1,
INSTRUCTION-BOOK-DESIGN-1.md:540-553), consumed verbatim:
- baseline = the PREVIOUS submit/consume snapshot; diff at the CURRENT submit. The net byte diff over the
  full inter-submit interval is the candidate TITLE write set the book's claimed pre-submit set must cover.
  The OLD window (snapshot AT submit, compare at consume) baked pre-submit writes into the baseline and saw
  only post-submit changes; it is kept as a SEPARATE epoch detector (PB-18c), not coverage.
- ATTRIBUTION (A-P1-2): the diff subtracts (a) declared GPU landings and (b) our own copy/merge write
  activity; authority is over TITLE writes NET of our declared activity. Each exclusion has a positive
  control (an injected landing is excluded; an injected title write is flagged).
- NET-CHANGE LIMIT: a write X->Y->X nets zero, harmless for the COPY route but NOT for live serve (the card
  may have read Y). The byte canary is sufficient for copy-route net coverage, INSUFFICIENT for live-serve
  transients (the event ladder + card canary detect those). Named, not hidden.
- COST (B-P0-1): the canary's ms/frame and resident snapshot bytes are MEASURED in step 1, not guessed. The
  cost counts against the LEARNED prize (section 3.2). Scoped to graduated regions only, never the whole
  pool in shadow.
CANARY PHASE (B-P2-1): the canary runs in its OWN phase (2.9), NOT the +/-0.5 ms block-count arm. Its
snapshot bytes and reads belong in their own cost row. The block-count phase reports the canary's counts
only when the canary arm is on in a separate phase; it never carries the canary's cost in its own budget.
This is the authority that corroborates "a guard that never fires" (flag 1). Content correctness (byte
diff) is distinguished from write-event coverage (book set vs canary set).

### 2.8 Overhead budget and how it is measured (PER ARM, not the joined union)

Budget: EACH count arm adds <= +0.5 ms/frame vs OFF at matched draws (the desc-table go-bar overhead
precedent). The budget is PER ARM (B-P0-2); the joined ON frame is NOT claimed to be within any budget,
because our own measured count instrument (CPUONLY-COUNT-RUN-1) costs ~4.6-6.7 ms/frame per site against a
0.5 ms budget. With five arms the sum crosses the 0.8-1.2 ms noise floor several times over. So:
- the line prints its OWN cost PER ARM: `block-count calls N/frame, self ms M` (like COPY_CENSUS P1-a).
  The per-call cost is one atomic add + a NON-ALLOCATING reservation lookup (class_of, cached, 2.1) +, for
  the timed spans, one Instant pair already present in the old path. No per-step allocation (the
  CPUONLY-COUNT review P1 lesson; B-P1-3 fixes the pieces Vec).
- a paired ON/OFF A/B PER PHASE at the shop, matched draws (25-40 s x4 ABAB resolves ~0.8-1.2 ms, board
  16:53). If the overhead is below the noise floor the A/B cannot resolve it; then the printed self-cost
  bounds it, and the design states that honestly rather than claiming a resolved zero. +0.5 ms is BELOW
  the A/B floor (A-P1-9), so the self-cost is the primary bound and the A/B is the cross-check, not the
  resolver of a sub-floor delta.
- ABSOLUTE per-block timings come from a SPLIT-ONLY arm with the per-piece timers OFF (A-P1-9: timers
  added inside relay_land's span inflate COPY_BACK[0] itself, the BACK-SPLIT lesson). The ON-arm frame
  line is ONLY for the A/B delta; it is stated to be inflated when per-piece timers are on. Per-thread max
  on every thread-sum column.
IN-SPAN SELF-COST IS SUBTRACTED, NOT JUST PRINTED (RECHECK F3, the MS BAR terms): self-cost is measured
PER SITE (not only arm-wide) and SUBTRACTED from the span it sits inside; the bar applies to the NET. Two
sites named:
- The GUARD term: the per-reservation guard ms extends C::GuardUs, whose Instant pair (:1979-1988) wraps
  guard() (:1980). The tally ACCUMULATION (atomic adds + class_of lookup + per-reservation ms) is moved
  OUTSIDE that span (2.2: guard() returns cheap per-block class tags, the count hook in writes_with after
  :1988 accumulates). The residual IN-SPAN cost (the bit-test classification inside guard()) is measured
  per site with its own Instant pair, printed as a self-cost row, and SUBTRACTED from the guard term. The
  guard tally is cheap (~330 written blocks/frame at site 0, GUARD-WRITTEN-1), so this inflation is tens of
  us, but it is subtracted, not left in the term.
- The ASKING term: the per-ask wall-us clock (2.1) is NAMED. It wraps kernel_written, where the census note
  and the class_of lookup sit, so a naive wrap includes the census note (~15k calls/frame). The asking term
  uses the GetWriteWatch-ONLY clock (the prepsplit KERNEL_ASKS span shape, :731-743, which wraps just the
  GetWriteWatch call) for the kernel-walk ms; the census-note + class_of self-cost is measured per site and
  SUBTRACTED from any asking term that wraps kernel_written rather than the GetWriteWatch-only span. This is
  the term to bound (the re-check: the asking inflation depends on the unnamed clock and the ~15k census
  calls/frame).
THE MS BAR (3.2) is cleared by (asking + guard + compare) - (in-span self-cost) > 1.5 ms, the NET, never the
gross sum. Up to the arm's whole 0.5 ms budget could otherwise be instrument cost inside the terms (a third
of the 1.5 ms bar), clearing the bar by the instrument rather than by title behaviour (the false-go shape
B-P1-4 names). Self-cost is BOTH subtracted from the net AND printed as a separate row per site, so the
reader sees the gross, the self-cost and the net.
The count arm is CPU overhead; it is NOT a perf win and must not be judged as one. The recording paths use
atomics, no STATE mutex held over reads (CPUONLY-COUNT-REVIEW-1 P1), raw sample reads that do not land lazy
pages (its P0). Every counter has a positive control (sections 2.1-2.6) because several read zero simply
because the instrument was never installed (the instrument-live matrix, RING-ROUTE S1 B P1-3).
INSTALLED LINE (A-P1-3): the block line prints, once per run, `installed:` for each counter (switch on,
feature present, hook compiled) and the env var it needed. A run whose line lacks any `installed: yes` is
VOID, not a zero. One injected event per counter in a warm-up or a separate diagnostic arm (a planted ask,
a planted fault, a planted landing, a planted descriptor read), so the proof is in the SHIPPED exe, not
only in cargo test. faultbook is diagnostics-only; the fault tally itself is compiled always (2.2).
Must-fail: `block_count_no_alloc_in_hot_path` (the count path allocates a Vec per ask via pieces; FAILS,
B-P1-3); `block_count_installed_line_required` (a counter prints 0 without installed:yes; FAILS, A-P1-3);
`block_count_phase_isolation_ask_split` (the LATE arm on changes the ask census; FAILS, B-P0-2);
`block_count_ms_bar_net_of_self_cost` (a fold where the gross asking+guard+compare is just above 1.5 ms but
the in-span self-cost puts the NET below it MUST NOT green-light S2; FAILS if the bar reads the gross, F3).
Must-pass: `block_count_split_only_arm_absolute_timings`; `block_count_per_arm_self_cost_printed`;
`block_count_injected_event_per_counter_in_exe`; `block_count_class_of_no_vec`;
`block_count_self_cost_per_site_subtracted` (each in-span site prints its self-cost and the term it is
subtracted from; the guard accumulation is outside the C::GuardUs span, F3).

### 2.9 THE PHASE TABLE (one arm per phase, per-arm self-cost; B-P0-2, A-P1-8)

ONE ON ARM FOR ALL COUNT STAGES CONTAMINATES THE NUMBERS (B-P0-2): the LATE arm's journal entries make
later asks journal-covered (answer_ahead :353) and invisible to the ask census, so the ask split feeding
the 1.5 ms S2 bar depends on INSTRUMENT ORDER. The bar can be met or missed by instrument overlap rather
than title behaviour. So the count stages run ONE ARM PER PHASE inside one launch (the user's rule already
allows phases inside one launch). The one-exe rule is kept; the one-A/B rule becomes one A/B per phase.

| Phase | Arm ON | Arms OFF | Question it answers | Self-cost row | Duration / stop line |
|---|---|---|---|---|---|
| P0 | none (all count switches off) | all | the OFF baseline picture + frame ms; instrument-live warm-up injections fire here | baseline | 25-40 s; stop when the injected positives fired |
| P1 | VICTORY_BLOCK_COUNT (asks, guard bit-state+faults+ms, copy-up six sites, copy-back fetch rows, crosswalk, read census split, home: column) | LATE, ALLOC, canary, settle/back-split timers, PER-PIECE BLOCK TIMERS OFF (F7) | the block count alone; the ask split with NO LATE journal contamination; copy-back fetch rows from the EXISTING waiting/copying clocks only | block-count self ms + calls | 25-40 s x4 ABAB vs P0; stop when the per-block rows + reconciliation bar are stable |
| P2 | VICTORY_SETTLE_COUNT + VICTORY_BACK_SPLIT | LATE, ALLOC, canary, per-piece block timers | the settle/copy-back intersection + critical-path columns (title-blocked ms, queue growth) | settle/back-split self ms | 25-40 s; stop when intersection + union + critical path printed |
| P3 | VICTORY_LATE_UPLOAD_COUNT (writes_peek ONLY, 2.10) | ask census (BLOCK_COUNT ask lanes), ALLOC, canary | late_cpu / would_overwrite per path per region, WITHOUT contaminating the ask split | LATE self ms + uncovered tally | 25-40 s; stop when the late rows + uncovered tally printed |
| P4 | ALLOC C0 (ALLOC_WAIT_COUNT + ALLOC_GEN_COUNT, read-only registry) | LATE, canary, ask census | removable-vs-necessary wait split, W3, gen registry | ALLOC self ms | 25-40 s; stop when the wait split printed |
| P5 | the byte-canary arm (INSTR_BOOK canary, corrected window) | block-count per-piece timers, LATE, ALLOC | canary coverage + its OWN ms/frame and snapshot bytes | canary self ms + snapshot bytes | 25-40 s; stop when the canary cost + coverage printed |
| P6 | S1 RING_SUB_COUNT + RING_BOOK + POOL_COUNT | LATE, ALLOC, canary | pool share of guard/asking/compare ms (the S2 MS BAR terms), writer coverage, instrument-live matrix | S1 self ms | 25-40 s shop; stop when the pool share + coverage printed |

Rules:
- The ask split that feeds the S2 MS BAR is read from P1 (LATE OFF), NEVER from a phase where LATE ran
  first. P3's LATE arm uses writes_peek (no kernel, no journal write), so even P3 does not contaminate a
  later ask census; but the ask census is OFF in P3 by design so the two numbers are never co-dependent.
- Each phase prints its own self-cost. NOTHING is claimed about a joined ON frame. The 2.8 budget is
  per-arm plus a stated sum; the sum is reported, not budgeted.
- PER-PIECE TIMER STATE IS NAMED PER PHASE (RECHECK F7): P1 has the per-piece block timers OFF, so its
  copy-back fetch rows come from the EXISTING waiting/copying clocks only (host.rs:10340/11306) and its
  absolute copy-back numbers are NOT inflated; P1 is therefore a split-only arm for copy-back. P2 (settle +
  back-split) is the split-only arm that MAY turn per-piece timers on for the intersection/critical-path
  columns, and its absolute COPY_BACK[0] is stated inflated when they are on (2.8). P5 has the per-piece
  timers OFF (the canary's own cost row). A phase that turns per-piece timers on inside relay_land's span
  inflates COPY_BACK[0] itself (the BACK-SPLIT lesson); only the split-only arm reads absolute timings, and
  the ON-arm frame line is for the A/B delta only.
- The must-fails that need stage-2 instruments (settle intersection, removable-vs-necessary, canary
  coverage) run in their OWN phase (P2/P4/P5), not as stubs in P1. A step-1-alone commit prints
  `not joined (switch off)` for each absent instrument (A-P1-8).
- The BATCH definition (4.1 item 1): step 1's commit is the BATCH of count stages, one switch each, all off
  byte-identical, with the must-fails grouped by stage/phase. The integrator joins them into ONE exe; MAX
  reads the joined diff; the phases run inside one launch. This is NOT a one-commit count handback; the
  build time is six integrations from separate worktrees (block count, S1, instruction-book stage A,
  DESC stage 1, ALLOC C0, LATE count), several touching host.rs/watch.rs/host/send.rs, plus the counted
  hot-load wrapper at eight or more sites and the RVA capture (B-P1-9). The design says so.
- The LATE and ALLOC arms' texts carry the no-resetting observer correction in place (rev 3, 2.10). Their CODE
  joins once the flags=0 injected control witnesses the late population; until an arm's code carries the
  no-resetting peek, P3/P4 print `not joined (arm blocked: resetting ask)` and `block_count_observer_no_resetting_call`
  (wired to the real re-ask site) FAILS it.

### 2.10 THE NO-RESETTING OBSERVER RULE: writes_peek (B-P0-1 hazard closed; F1 deliverable restored)

WITHDRAWN CLAIM (explicit, B-P0-1): revision 1 consumed ALLOC-VERSION-WAIT-DESIGN-1 sec 6's justification
"`watch::writes` watch.rs:1918 reads the journal/kernel, it does not reset bits at ask time" and
LATE-UPLOAD-RACE-DESIGN-1 sec 6's "the count stage is byte-identical off and on (it only counts)". BOTH ARE
FALSE on the uncovered path. The withdrawal is recorded here and IS NOW CARRIED INTO the owners' texts in
place (revision 3): ALLOC-VERSION-WAIT-DESIGN-1 sec 6 (:584-585) and LATE-UPLOAD-RACE-DESIGN-1 sec 6 (:324
method, :344 byte-identity/overhead) each carry a marked CARRIED CORRECTION with the reason and the code
sites, so the block is genuinely lifted, not declared. The no-resetting observer test is wired to the real
LATE re-ask site (below) so the block is enforced by a failing test, not only reviewer discipline.

CODE (verified at 8c2ad1e): kernel_written_in (watch.rs:718) calls GetWriteWatch with
WRITE_WATCH_FLAG_RESET=1 (:720, :734). writes (:1918) is writes_with(..., standing=true) (:1919). In
writes_with (:1925) a range is answered from the journal only while answer_ahead (:353) covers it
(:1929-1931), or it is ours (:1933-1934), or it was published (:1937-1943). A landed piece OUTSIDE that
coverage falls through to Asking::hold (:1967) and then kernel_written (:1971): a real kernel call that
RESETS the write-tracking state and then journals what it saw (note_found :369). So the counter's "read"
is a STATE-CHANGING call on the uncovered path.

THE HAZARD: a piece lands at T; the title stores to the same page at T+1 (the very window the late-upload
race is about); the count arm's re-ask at T+2 finds the page, journals it under a new asking, and RESETS the
bit; the next refresh's kernel ask at T+3 finds nothing and the journal answers with the T+2 set. A title
write that races the count's own GetWriteWatch can be cleared without being seen by the refresh, so the
refresh can copy FEWER bytes than the old path would have. The rate is U_Lim (the same GetWriteWatch
concurrent-write race the old path accepts once per epoch, now accepted once per landed piece), but the
count arm is no longer a pure observer, and the hazard it adds is the exact hazard it was built to measure.
THE COST: each uncovered re-ask is a kernel call (the code comment :869 puts a resetting call at 30-70 us
whatever the range). At a thousand landed pieces a frame the arm adds 30-70 ms of kernel calls, which alone
would destroy a measured run. LATE sec 6's "per-piece re-ask adds" had no bound.

THE FIX, DECIDED (RECHECK F1, option (a) CHOSEN and justified): the hazard is the RESET flag (:720/:734
WRITE_WATCH_FLAG_RESET=1), NOT the read. GetWriteWatch with flags=0 reads the dirty set WITHOUT clearing it
(documented Windows behaviour: RESET is the only state-changing flag). So the observer rule is relaxed from
"NEVER calls GetWriteWatch" to "NEVER calls a RESETTING GetWriteWatch (flags & WRITE_WATCH_FLAG_RESET == 0
required); a flags=0 non-resetting walk is allowed, with NO production journal note (it does not call
note_found, does not reset, does not advance the asking)". This aligns the rule with its own test (the
re-check's exact point: the rule banned ALL GetWriteWatch while the test banned only a RESETTING call).

CONSUME THE EXISTING NO-KERNEL READER, do not invent a parallel one (F1): a no-kernel journal reader ALREADY
EXISTS, `asked(start, end)` (watch.rs:1891, doc "What writes would say ... from the journal alone ... None if
the kernel would have to be asked"). It checks ahead coverage (:1896) and owned (:1903/:1910) and returns the
journal set or None; it never calls GetWriteWatch. `epochs_start()` (:146) is a one-time idempotent init
(EPOCHS_STARTED flag :141), not a per-call epoch advance, so a peek built on `asked` is a PURE reader after
init: it contaminates no journal and no epoch (this is what makes the phase isolation work, could-not-break).
`writes_peek` EXTENDS `asked` (the design's consume-do-not-duplicate rule), it is not a new parallel reader.

THE PEEK, TWO TIERS:
- Tier 1 (COVERED, pure, no kernel): answer from the journal on ALL THREE paths writes_with uses, not just
  the two `asked` covers (RECHECK F8): ahead (answer_ahead :353 / asked :1896), owned (:1933 / asked
  :1903/:1910), AND guarded && published (:1937-1943). `asked` alone misses the published path, so a peek
  built on it would report Uncovered for a guarded published range writes() answers from the journal,
  over-reporting the uncovered tally. The peek mirrors the published path too: `published(start, end)`
  (:2989) is a PURE bit read (light(), in_flight, PUBLISHED.all, BESIDE.any; no kernel), so the peek calls
  it and returns journal_now (:330) when guarded && published. (Scope note: the LATE pieces are write-watched
  copies, not guarded views, so the published path rarely applies to them; mirroring it keeps the peek from
  over-reporting Uncovered on any range writes() would answer purely.)
- Tier 2 (UNCOVERED, the flags=0 observer): for a write-watched range NOT answered by tier 1, run ONE
  NON-RESETTING GetWriteWatch flags=0 walk, COALESCED to one walk per reservation per frame (the ask_by_res
  shape, watch.rs:1089/1159/1183) to bound the 30-70 us cost (code comment :867-870) to reservations-per-frame,
  not pieces-per-frame. NO production journal note, NO reset, NO asking advance. The walk's dirty set is
  cached per reservation for the frame and attributed per piece by range intersection.

THE late_cpu DELIVERABLE, RESTORED (F1, the measurement the arm exists for): the journal answer is the
SUBMIT-TIME set (answer_ahead :353 returns j.written.range :364, the pages note_found :369 recorded at the
last kernel ask, plus our own wrote :1760 notes). A raw title store to a write-watched page AFTER that ask is
in the kernel bit state ONLY (it does not fault, so the handler :7471 does not journal it). `ask_ahead_done`
(:1478) clears j.ahead unless kept, so at LAND time a landed piece is either UNCOVERED (ahead released, the
common case) or COVERED by the STALE submit-time set. The no-kernel tier-1 peek alone is BLIND to the
post-submit pre-land store in BOTH states (the re-check's F1 finding). The flags=0 tier-2 walk SEES it: the
store set the kernel dirty bit, flags=0 reads it without consuming it. So:
  late_cpu (per piece) = the tier-2 flags=0 dirty pages ∩ piece range THAT ARE POST-CAPTURE, decided by the
EPOCH COMPARISON, not a naive set subtraction. Precise rule (the builder implements this): a page dirty at
land is a late CPU write iff no production RESETTING ask has consumed-and-copied it since the flight's capture
epoch. The journal's asking number for the page (note_found :369) records the last ask that found it written;
compare it against the flight's capture epoch (the submit asking number). If journal_asking(page) <= capture
epoch, OR the page is absent from the journal, the dirty bit is from a POST-capture store -> late_cpu. If
journal_asking(page) > capture epoch, a later production ask already found and COPIED it -> not the lost-write
race population (the flags=0 bit would have been reset by that ask, so it is not dirty anyway). The re-check's
shorthand "flags=0 dirty set MINUS the submit-time journaled set" catches the COMMON case (a page first written
post-submit is absent from the submit set) but MISSES a page written BOTH pre- and post-submit (it is in the
submit journal yet re-dirtied by the late store); the epoch comparison is the precise rule that catches both.
This is why the method keeps LATE sec 6's original "compare the journal epoch against the flight's capture
epoch", now paired with the non-resetting flags=0 read instead of the resetting re-ask.
This is a LOWER bound named honestly: the coalescing window (one walk per reservation per frame, at the
reservation's first land) means a store AFTER the walk for a later piece of the same reservation is not seen
by that piece's late_cpu; that residual is the COALESCING-WINDOW U_Lim, counted as a separate tally
(`late_coalescing_residual`: pieces landing after their reservation's walk), never hidden as a zero.
Must-pass: `writes_peek_late_cpu_epoch_not_set_subtraction` (a page written pre-submit AND re-written
post-submit, dirty at land, journal_asking <= capture: late_cpu COUNTS it; FAILS if a naive set subtraction
drops it because it is in the submit journal).
`would_overwrite_bytes` stays the byte-canary / CAS refused_bytes authority (2.7, LATE sec 4.1) for the
value-changing lost-write size; late_cpu is the write-EVENT population, would_overwrite is the byte size.
The ALLOC C0 wait-read uses the same no-resetting peek wherever it re-asks.

U_Lim UNTIL WITNESSED, with a named fallback (F1): whether a non-resetting flags=0 walk sees a CONCURRENT
late store ON THIS DRIVER is documented Windows behaviour but NOT yet measured here (the re-check did not run
a card/host test). It is I_Lim implementable, U_Lim until the injected control witnesses it. The must-pass
`writes_peek_sees_post_submit_pre_land_store` (below) IS that witness: if the flags=0 read does not see the
injected race on this driver, the control FAILS and the arm FALLS BACK to option (b): keep the pure no-kernel
tier-1 peek, RE-SCOPE late_cpu to journal-visible writes only (our copies, fault-recorded writes at the next
asking), name the raw-store late population U_Lim in BOTH coverage states (covered-stale AND uncovered-blind),
print late_cpu `n/a` (never 0) for the raw-store population, and move would_overwrite wholly to the byte-canary
/ CAS refused_bytes arm. The fallback is named so a builder is never left with a blind zero.

THE COST, BOUNDED (F1): the flags=0 walk costs the same 30-70 us as a resetting walk (code comment :867-870),
but coalesced to one walk per reservation per frame it is bounded by the tracked-reservation count (a handful
at the shop), not the landed-piece count (~1000). The per-arm self-cost row (2.8) prints the walk count and
ms; it sits well under the 0.5 ms arm budget. The unbounded "per-piece re-ask adds 30-70 ms" of the withdrawn
LATE sec 6 is gone (the carried correction replaces it).

Must-fail (byte-identity, constructed on the UNCOVERED path so it cannot pass vacuously):
`late_upload_count_does_not_change_the_next_refresh`: synthetic sequence, submit T0 (ahead ask journals the
pre-submit writes), `ask_ahead_done` RELEASES ahead (the UNCOVERED path, not kept), title stores V2 at T1
(post-submit, pre-land), land T2 with the count arm ON vs OFF, second refresh T3. The refresh's copied byte
set and output bytes are IDENTICAL on/off. The OLD resetting arm FAILS by construction (its T2 re-ask resets
the V2 bit, the T3 refresh finds nothing); the NEW flags=0 arm PASSES (no reset, T3 still sees V2). If the
harness left the range ahead-COVERED the old arm would answer from the journal too and the test would pass
vacuously (the re-check's warning), so the test MUST release ahead first.
Must-fail (the rule, wired to the REAL LATE re-ask site, F-prop): `block_count_observer_no_resetting_call`
(renamed from no_kernel_call): instruments the GetWriteWatch call site (kernel_written_in :718) with a
thread-local recorder of the flags argument; drives a REAL land path (land_card shadow.rs:8984 /
card_merge_relay :8810 / card_merge :8745, the LATE sec 6 re-ask sites) over a synthetic piece with the count
arm ON; asserts EVERY GetWriteWatch call the count arm makes has flags & WRITE_WATCH_FLAG_RESET == 0. A
still-resetting arm FAILS and cannot join. This is the code enforcement of the block (not prose): the test
drives the real LATE re-ask site, not a mock.
Must-pass (the positive control injects the ACTUAL RACE, not a journal-known write, F1):
`writes_peek_sees_post_submit_pre_land_store`: inject a title store V2 AFTER submit, BEFORE land, on the
UNCOVERED path (ahead released); the flags=0 tier-2 walk at land MUST report late_cpu > 0 for that piece (the
V2 page in the dirty set, absent from the submit-time journal). This is the post-submit pre-land race the arm
exists to count; a control that only tested a journal-known T0 write would pass while the arm is blind to the
race (the re-check's finding). If this FAILS on this driver, fall back to option (b) (named above).
Must-pass (secondary, the covered path): `writes_peek_counts_journal_write_before_land` (a write the journal
saw BEFORE the land is still counted on the covered path); `writes_peek_uncovered_tally` (a range not
write-watched at all, unobservable even with flags=0, increments the uncovered tally and calls no kernel);
`writes_peek_mirrors_published_path` (a guarded published range is answered from the journal, not Uncovered,
F8); `late_coalescing_residual_printed` (a piece landing after its reservation's walk increments the
coalescing-window residual, never a silent zero).

## 3. TASK B: RECONCILIATION, organized by the eight steps and the shared/copied framing

Each step: count-only vs behaviour-changing, its gate, the reconciliation flag with the SMALLEST FIX, and
the exchange mark (OURS = already established on our side, with note/commit; HIS = new from his side;
OPEN = still open). The four framing flags are carried throughout.

### 3.1 STEP 1 (count first) = TASK A above. OURS+HIS. Count-only. Gate: none (it is the first buildable).
The one baseline across machines/scenes is the crosswalk + run card (2.6) + the run/scene/config label on
every number, with COMPARABLE/NOT COMPARABLE marks. 5eb1fc2 added with a coverage word. Copy-back at fetch
granularity (2.3) and the settle overlap counted once (2.5). The phase table (2.9) keeps the arms from
contaminating each other.

### 3.2 STEP 2 (185 MB direct read = OUR host pool = his OP-9). OURS established, HIS confirms. Behaviour-changing.

The route is RING-ROUTE-DESIGN-1 rev 2 (OP-9): never let the five pieces exist; answer the reservation with
ONE committed allocation below 4 GiB opened as one card heap; no-op the guest split/protect/map; the card
reads the ring where the CPU wrote it. SHARED host home, no copy/ask/guard by construction.

PRIZE PROVENANCE (flag the discrepancy honestly): the user's relay calls 35 -> 25 ms "our result". Our notes
record it as THEIRS, MEASURED on the reference line at the BEACH (RING-ROUTE-DESIGN-1 rev 2 section 5;
ZEROCOPY-COMPARE-1: HOST_POOLS=1e8649f 35 -> ~25 ms). It is NOT ours and does not transfer by assertion. OUR
shop OFF baseline is 42.39 ms matched @5594 draws (RING-ROUTE 5). OUR prize is bounded by S1's measured pool
share of asking+guard+compare minus the live bus-read cost; the pre-registered MS BAR is pool share > 1.5 ms
before S2 is worth a run (against the ~1.2 ms noise floor). Step 1 produces that share. Do not promise 10 ms
at shop. The reproduction recipe (OFF/ON ABBA on ONE combined tree at his spot and ours, matched draws,
deltas only) is in 2.6; the 35->25 is reproduced as a DELTA, never assumed.

THE MS BAR'S TERMS, NAMED (B-P1-4): the bar is "pool share of asking + guard + compare > 1.5 ms". Each term
names its producing line, computed IN THE SAME RUN:
- asking ms: step 1 P1's per-block asking wall (submitting thread) + thread-sum (2.1), the pool's reservation.
- guard ms: step 1 P1's per-reservation guard() span us + VEH handler us (2.2), joined with S1 POOL_COUNT's
  process-wide ASKS[7] guard-lock / ASKS[8] protection-change context.
- compare ms: S1 POOL_COUNT's pool share of compare ms (the shadow compare sites, readcensus Kind::Compare
  at shadow.rs:2360/:7039/:7122, host/upcheck.rs:516), NOT a step-1 fault count.
The bar is computed by JOINING these in one run (P1 + P6), not from the asking term alone. 4.3 says which
launch carries it. THE BAR APPLIES TO THE NET OF IN-SPAN SELF-COST (RECHECK F3, 2.8): each term subtracts
the self-cost of the instrument that sits inside its span (the guard term subtracts the in-span bit-test
classification cost, the tally accumulation having been moved outside the C::GuardUs span; the asking term
uses the GetWriteWatch-only KERNEL_ASKS clock :731-743 or subtracts the census-note/class_of self-cost). The
go condition is (asking + guard + compare) - (in-span self-cost) > 1.5 ms, never the gross sum, so the bar
cannot be cleared by the instrument's own cost (up to the 0.5 ms arm budget, a third of the bar).
Must-fail: `ms_bar_guard_compare_zero_no_go` (a fold where guard ms and compare ms are zero and asking is
just above the bar MUST NOT green-light S2; FAILS if the asking term alone decides, B-P1-4);
`ms_bar_net_of_self_cost` (the gross is above 1.5 ms but the net is below; MUST NOT green-light, F3).
Must-pass: `ms_bar_terms_named_per_line` (each term has a producing line in the same run, and names its
clock and its subtracted self-cost).

BELOW 4 GiB (his G-12 vs our refute A P0-3): CONFIRMED, the two AGREE. CODE: xmem.rs address_range :126-135
returns (0, u32::MAX) for any flags carrying ADDRESS_32BIT (:109, bit 4); the pool reservation carries flags
7 = GRAPHICS|ADDRESS_32BIT (RING-ROUTE 0; POOL-GATE-FIX-1 MEASURED 0x2fb30000+0xae00000 BELOW 4 GiB). So the
baseline ALREADY answers this block below 4 GiB. Refute A P0-3's corrected substitution window =
address_range(flags) INTERSECT below-2^37 INTERSECT 2MiB (RING-ROUTE rev 2 section 12) constrains the
substitution's OWN host allocation to the same range. The "ours answers above 4 GiB" concern is NOT what
build-l5-pb14's address_range does for flags-7; it would apply only to an UNCONSTRAINED substitution
allocation, which the corrected window now forbids. Smallest fix: none needed beyond keeping the corrected
window; state the agreement and the code fact. The 2^37 cap is the by-address shader directory reach
(xmem.rs TITLE_TOP_BITS=37 :117; shaders read zeros above it, #218), re-labelled I_Lim (RING-ROUTE 10).

PB-18 PROOF HIS CONTRACT NEEDS (MORE THAN AN ARGUMENT, user tightening): an argument plus a test is NOT
enough if admission is RETROSPECTIVE or the witness is the GUARD LOG. Keep OP-9 revision 2's PROSPECTIVE
ADMISSION rule and INDEPENDENT GPU-SIDE WITNESS (RING-ROUTE-DESIGN-1 sec 3, points 2/4/5/6). WHAT WE HAND
HIM (OURS established):
- the PB-18 rule text (zero-copy.md:79-189): a source is legal only by (a) SNAPSHOT, (b) IMMUTABLE, or
  (c) EPOCH (ring book, U_Lim NOT ADMITTED); admission is ATOMIC (protect first, then check epoch, then
  record; release at the consuming fence); check-then-protect is forbidden; the event ladder rungs (source
  read before done = legal; done before consuming fence = potential; source read after relevant done =
  confirmed violation; reuse after done before read = confirmed hazardous reuse).
- the MUST-FAIL WITNESSES (zero-copy.md:181-189): record-pause-reuse-ring-resume -> earlier destination holds
  later bytes; a queued live GPU copy offered as (a); (c) with a re-take before the reader's fence; (c) with
  a title write to a read byte while held; (c) admitted on a retrospective count; (c) accepted while a
  coverage path lacks its positive control; a release/title write injected between check and protection; a
  title write overlapping a snapshot copy that the recheck passes; a fallback shipping post-done bytes; a
  copy missing a pre-submit write.
- the Lean ordering model (mangrove-zero-copy-audit/lean/ZeroCopy.lean, Audit.lean; ContractAccepts) and the
  Verus in-place refinement pattern (l0_span.rs): architectural spec over unbounded integers, abstraction
  function, both-witnesses positive control (boundary_witness), ghost code erased.
- the epoch witness plan (RING-ROUTE rev 2 section 3): epoch_violations + injected early-done positive, a
  LIVE-ROUTE READER-RECORDING POINT, write-before-fence counter, GPU-side readback canary arm, PROSPECTIVE
  admission. The card canary FAIL for live L0 / upload-snapshot control PASS is MEASURED (PB-18).
TWO HARD REQUIREMENTS beyond the argument (user tightening, RING-ROUTE sec 3):
- PROSPECTIVE ADMISSION (sec 3 point 6): the live arm requires a PREVENTING mechanism (the honest-done cure /
  settle / done-ladder, or the GX-A21 origin hold with sign-off) BEFORE it is enabled. The count/canary
  VALIDATE the mechanism; they do not LICENSE submit. A measured run-ahead bound is evidence, not a mechanism.
  RelevantDone is IDENTIFIED, not presumed (the procedure records, for every give-back, the latest done signal
  before it and the earliest after; a candidate is validated with the injected early-done control; if the
  procedure cannot separate candidates, the disposition is the hold or a refused live arm). Retrospective
  admission ("zero observed premature reuses") is explicitly REJECTED (PB-18c: the book is an OBSERVER, not
  an authority, until coverage is established). The preventing mechanism now has a NAMED design owner and
  build stage (4.1 stage 4a: GX21-FAITHFUL-ORIGIN-1, paper only, the `period` throttle level; or the
  honest-done cure from the DONE-LADDER line). It is no longer a gate with no builder (B-P0-4).
- INDEPENDENT GPU-SIDE WITNESS (sec 3 points 2/4/5): the witness is NOT the guard log and NOT the destination
  byte compare the live route lacks. It is (a) a LIVE-ROUTE READER-RECORDING POINT (on the direct-read route
  the refresh is removed, so live_pages ringbook.rs:564-598, the only setter of `reader`, is never called for
  the substituted unit and reader stays 0, making epoch_violations INERT; the observer must record the reading
  submission at the placed-serve/list-record point); (b) a WRITE-BEFORE-FENCE counter (a write to a still-held
  chunk is neither take nor give-back, so epoch_violations stays 0; this counter sees it); (c) a GPU-SIDE
  READBACK CANARY ARM (a diagnostic compute pass reads a known part of each chunk at execution into a readback
  buffer; the CPU compares with the EXPECTED bytes the title wrote before submit, the wrong-material lesson;
  run in a SEPARATE canary arm, never the measured arm). THE GATE: epoch_violations=0 AND write_before_fence=0
  AND the canary arm clean, EACH with its injected control; canary FAIL while the book reports 0 = coverage
  gap, route CLOSED.
HIS needs the argument that the card MAY read live game memory: for a GPU-RO unit with the guest's own
fenced reuse (GX-A10) + honest done signals + the epoch witness, the live read IS the console's model
(CP-A14/LD-A1). But the argument is necessary, NOT sufficient: admission must be prospective and the witness
independent GPU-side, or it is a false zero. The test that fails when broken is the PB-18 must-fail list above.
OPEN: the (c) epoch route is U_Lim, NOT MEASURED, NOT ADMITTED; the RelevantDone identification procedure must
run (RING-ROUTE S1); the reference's fenced-reuse claim is a CODE comment + reported behaviour, NOT a must-fail
in the package, and its direct-read picture check is not recorded (U_Lim under our timing, sec 3).

GATE (behaviour change): S1 counts safe (alias/content/CopyPageMappingsX/DirectStorage answers), the
PREVENTING mechanism in (4.1 stage 4a), the epoch witness (epoch_violations=0 + write_before_fence=0 + GPU
readback canary clean, each with its injected control), the ROAD ladder 0 confirmed hazardous reuse (4.1
stage 4c), the pieces 3/4 BUS-COST PROBE admitting live serve (4.1 stage 4b), the MS BAR > 1.5 ms (P1+P6).
The live unit is the REGISTERED BUFFER (ring+3+4, 174 MiB) or the whole reservation, NOT the ring alone
(B P0-1; placed_for requires start+len <= placement.end(), placeonion.rs:398-400). FLAG 1 applies to the
descriptor-heap guard left in the block (step 3). EVERY gate now has a producing stage (4.1, B-P0-4).

### 3.3 STEP 3 (the descriptor heap inside the 185 MB block: 340 heap hooks, guard armed but never fires). THEIRS source, OURS integration. Behaviour-changing (hooks), check count-only.

HIS step 3 = the 340 descriptor-heap store sites routed through our own view, so the guard stays armed but
never fires. NOT TIMED YET (the user). PROVENANCE (B-P1-6, corrected): the 340 HEAP_HOOKS are THEIRS, NOT
ours. build-up4526 is a worktree on branch `up/4526` with upstream remotes, head by an upstream author; it is
NOT our line. The port map's HAS/HAS-NOT table says the contributor has them and the Mangrove branch does
not. They are in build-up4526 (victory-loader/src/heap_sites.rs, descriptor_sites.rs) and the reference
wt_native (descriptor_sites.rs). INTEGRATION (CODE): to carry them, port heap_sites.rs/descriptor_sites.rs
behind a switch, with EXACT-BYTE windows (hook_entry/patch_bytes byte-checked against the guest image; a
different build is REFUSED, not broken), NOT shape-only hook_entry_scan (DESC-TABLE-HOOK-DESIGN-1 section
4.1/4.3). The builder is only PARTIALLY identified (9 byte-verified heap store/copier windows + per-pass
writer +0x325b4f0); a census finds the rest (read-to-writer via fault book + write_sites), no guessed RVA.
The exchange table (3.12) carries a hooks row marked THEIRS so the contributor is told his work is the
source of step 3.

FLAG 1 (the check MUST COMPARE BYTES): "the guard never fires" is NOT evidence of no writes. A guard on an
already-open page never faults (faultbook blind spot, CODE watch.rs:7539/7639). AND the guard's cost is the
bit-state population (2.2, A-P0-1), not faults. The check is the INDEPENDENT BYTE-CANARY (2.7, corrected
window), corroborating the silence, distinguishing content correctness from write-event coverage. The
guard-fault comparison alone is a FALSE ZERO (the plan's original step-2 flaw, our refuters' finding).
Smallest fix: the canary is the authority; the guard log is a cross-check, never the coverage denominator
(INSTRUCTION-BOOK B-P1-2: `canary_based_coverage_not_guard_fault_based`).

LEDGER (consume verbatim, INSTRUCTION-BOOK rev 2 4.1 / RING-ROUTE 0c): UNLEARNED (default) -> BOOK-LIVE
(PRIMARY graduation: guards ARMED, book replaces asking for covered refreshes, miss/open-page falls back to
asking; the existing ringbook live mode, ringbook.rs:564-598) -> SHADOW (book+guards side by side, canary,
count disagreements both ways) -> LEARNED (EXCEPTION, guards removed for that region only, runtime-gated,
NOT config-settable). REGRESSED auto-restores guards. LEARNED by=Book needs the cost criterion
(tell + hook + CANARY) ms/frame MEASURED < (asking + guard) ms removed (B-P0-1); where the canary alone
exceeds the prize, LEARNED is REFUSED ON COST (I_Lim), BOOK-LIVE is the affordable graduation. The 340 hooks'
tell cost is NOT TIMED YET; it is measured in STEP 3's own check arm (the hooks are not built until step 3,
so step 1 CANNOT measure their tell cost, A-P1-10; the claim is moved here). Step 1 measures the guard cost
REMOVED (2.2 bit-state + guard ms) and the asking cost, which are the terms the criterion compares against.
Must-fail: `learned_refused_when_canary_alone_exceeds_prize`, `book_live_miss_falls_back_to_asking`,
`canary_flags_presubmit_only_writer`, `book_ignores_poisoned_guard_log` (no leakage from the guard log),
`heap_hooks_provenance_theirs` (the exchange omits the hooks row or marks them OURS; FAILS, B-P1-6).
Must-pass: `heap_hooks_exact_byte_window_authority` (a different guest build is REFUSED, not broken).
JUDGEMENT PLAN OWED (B could-not-break gap): the heap-hook stage has no written judgement plan yet; it is
owed before its run (picture rows at shop AND road + the canary mechanism row, 4.2).

### 3.4 STEP 4 (card memory for CPU-write-only pools = his garlic = our BAR pools; 5eb1fc2). HIS+OURS. Behaviour-changing.

PICK BY MEASUREMENT, NOT PRE-DECIDED (B-P1-7, the user's rule): the candidate home is card memory for
5eb1fc2; the IMPLEMENTATION is picked by measurement on the combined baseline (our garlic/WC_BAR against
the contributor's BAR_POOLS), with the CPU-read census proving zero reads including raw descriptor reads.
Revision 1's "use our BAR pools for 5eb1fc2, which runs well there on ours" is WITHDRAWN: "runs well there"
is THEIRS evidence (BAR_POOLS 5eb1fc2 runs on the contributor's side), relabelled as ours. Our nearest
card-memory arm, WC_BAR, did NOT place for 5eb1fc2: the second-arm run 134817 placed 2972 WC copies / 323 MB
(64 via the size arm), 54 refused for our own translation reads (board 2691/2692 CORRECTION of the earlier
"placed 0" line 2690; the placements were WC copies, NOT the 5eb1fc2 reservation), and the R1/R2 size-arm
run 144950 did not move the scene (~0 gain vs 145441). So our arm has no measured 5eb1fc2 placement; the
pick is an OUTPUT of the measurement, not an input. SHARED card home (card memory CPU writes), no copy/no
tracking BY CONSTRUCTION, ONLY WHILE THE CPU DOES NOT READ IT (flag 2). 5eb1fc2's admission needs the
CPU-read census WITH the read_unaligned fix (2.6) proving zero CPU reads on OUR tree (our-code half) AND the
title-load half (U_Lim, A-P1-7); the THEIRS reader audit (rbarreads1, no CPU reader) is evidence for design,
not a licence (PB-18 prospective admission applies by analogy).

FLAG 4 (PB-13 per block): 5eb1fc2's GPU writes are UNKNOWN until step 1 counts declared landings. If the
GPU writes it and the CPU never reads it, the card keeps it (answer (a)) and no copy-back is owed; a CPU
instruction book cannot see the GPU writes, so "no tracking" rests on the SHARED home (one coherent copy,
GPU stores land in place), not on a CPU mechanism.

DO-NOT-REPEAT LIST (our failed trials carry over so nobody repeats them; evidence class each):
- ring (1e8649f) in CARD memory: 800 ms+ frames. MEASURED (ZEROCOPY-COMPARE-1:62, runs barup5/rring7;
  RING-ROUTE-REFERENCE-1:173-177). Cause: OUR CPU descriptor reads from card memory crawl (~40 MB/s WC,
  a MEASURED PCIe cost fact). Class: I_Lim for the reads (redirect them and it changes), the PCIe read
  bandwidth itself is H_Lim-adjacent but the route AVOIDS it by keeping PC memory; do not put the ring in
  card memory while our CPU reads it.
- whole 185 MB block in card memory (BAR_POOLS=5eb1fc2,1e8649f, rbar1-6): 686-866 ms frames. THEIRS
  MEASURED (RING-ROUTE-REFERENCE-1:174). Same cause (the 1e8649f CPU reads).
- 1e1d4db as a SHARED card home: got SLOWER. THEIRS (user relay). Consistent with OURS: memclass.rs:16-17
  reader probe MEASURED the title READS GPU-written pages of this 1.3 GB pool, so a card-memory-CPU-writes
  home fails (the CPU reads crawl). It must stay COPIED (card + PC copy), which is its target home (3.5).
  NOTE the apparent tension with rwc1 (1e1d4db in PC memory 91-100 ms, master plan step 4): rwc1 took it OUT
  of the copies into PC memory and was slow; the shared-CARD trial was also slow because the CPU reads it.
  The resolution is it is CPU-READ, so neither pure shared home works; COPIED with changed-runs-told is the
  target. Label the rwc1 number THEIRS and the reader probe OURS MEASURED; do not assert a contradiction
  without the crosswalk.
- 1e1d186, 1e1d28d: never reached play. THEIRS (user relay; not re-verified in our notes here). Evidence
  class: MEASURED on the reference line per the relay, outcome = did not boot to play. Do not repeat blind.
- 1e1d36e: no gain. THEIRS (user relay). MEASURED neutral on the reference line.
All are I_Lim/U_Lim cost/coverage verdicts, NOT impossibilities (PB-13 the only H_Lim). The list is a
do-not-repeat-without-new-evidence register, not a wall.
Must-fail: `garlic_bar_pick_by_measurement` (the ownership row pre-picks ours on THEIRS evidence; FAILS,
B-P1-7). Must-pass: `wc_bar_5eb1fc2_placement_counted` (the pick follows a measured placement on the
combined baseline, with the census proving zero reads).

### 3.5 STEP 5 (shrink what stays copied: 1e1d4db). OURS+HIS. Count-only first, then behaviour-changing.

Three parts:
(a) ASK ONCE PER FLUSH EVERYWHERE. OURS BANKED: ASK_FLUSH / ask_by_res (IN THE BASELINE watch.rs:1049/1089,
MEASURED on max/perf-launch 72741de73). HIS one-ask-per-flush only switches on together with his
private-watch route today; DECOUPLING it is part of the work. Our ASK_FLUSH gates on "a reservation noted"
(:1052-1065); verify it is decoupled from any private-watch route so it can be on everywhere. Do NOT
re-credit the banked win (step 1's ask split 2.1 separates the once-per-buffer population it removes from
the once-per-reservation cost that remains). PB-22 (one walk per reservation per flush, journal-cached,
re-asked each flush) is the rule kept. RELEASE-EXCLUSION CONFLICT (B-P2-5): the published exp3 release
classified ASK_FLUSH a zero-copy dependency and EXCLUDED it (board 2922), while the contributor plan steps
3/5/7 want it decoupled and available standalone. The decoupling work (3.5a) is what makes the hand-off
true; the conflict is noted, and the release classification is worth revisiting.
(b) LET THE CARD COPY CHANGED RUNS ITSELF (his L0). THE VERIFIED GATE IS OURS AND LOAD-BEARING, AND IT STAYS
INTACT (user tightening): `l0_span_allowed` (l0_span.rs:102, the first L5 result, machine-checked refined IN
PLACE at 8c2ad1e), spec `span_ok_math` :63 = len >= 16 MiB && start + len <= 2^32 (4 GiB). PB-14 is an
ELIGIBILITY BOUNDARY for THIS verified function, NOT evidence that higher-address imports are impossible.
DO NOT relax l0_span_allowed's bound. DO NOT replace its spec. The established gate keeps covering exactly
what it covers (the low 32-bit reservation), unchanged and re-verified.
INVESTIGATE AN ADDITIONAL ELIGIBILITY ROUTE (a SEPARATE mechanism, its own spec, its own refinement):
- a NEW production function (e.g. a high-address import predicate), NOT an edit of l0_span_allowed. The caller
  chooses the route by the span's address; the low route stays the verified gate, the high route is a new
  function with its own architectural spec.
- its OWN architectural spec over unbounded integers, with its OWN safety justification: the by-address shader
  directory reaches 2^37 (xmem.rs TITLE_TOP_BITS=37 :117; above it shaders read ZEROS, #218), the host heap VA
  width and GPU page-table coverage must be argued for the higher range. The 4 GiB bound is the 32-bit
  graphics reservation (PB-14); a higher route needs its own bound and its own reason, not a bigger constant
  on the old one.
- its OWN Verus refinement: the abstraction function (u64 -> int), overflow reasoning (checked_add), the
  `ensures b == <new_spec>(...)` postcondition, bit_vector hints for the new constants. A concrete refinement
  target (production function + spec shape + mutants), NOT a speculative expansion of the abstract model
  (the Lean/Verus organizational decision, section 4.4).
- its OWN BOTH-WITNESSES positive control: a reachable satisfying witness AND a well-formed violator on the
  new spec. A green Lean/Verus build is at most L1-L4, never a verified implementation (memory
  verification-levels); the spec must not be vacuous.
- its OWN mutants, PLUS the existing four kept green for the low route (shadow.rs:13142-13146: exact-fit pass;
  straddle fail; start-at-bound fail; below-floor fail; overflow fail). New high-route mutants: a span above
  4 GiB but below 2^37 admitted only if the new spec allows; a span above 2^37 REFUSED (shaders read zeros);
  the directory-reach invariant; the route-selection boundary (a low span still goes to the verified gate).
  PB-6 placement eligibility stays OUTSIDE both predicates (caller checks), unchanged.
CLASSIFICATION (user tightening): the higher-address question is I_Lim / U_Lim, NEVER H_Lim on the strength
of our gate. Our gate's 2^32 bound is an eligibility boundary for the function it verifies, not a proof that
higher imports cannot work; we do not yet know whether/how a higher route is safe (U_Lim) and a different
implementation could admit it (I_Lim). Until the separate route is specified, refined and witnessed, it is
NOT admitted; the low gate is unaffected. Our verification is load-bearing for his step 5; hand him the
l0_span.rs pattern + the Lean spec + the mutant list as the TEMPLATE for the new route's own refinement.
(c) HOOK THE WRITERS WHERE KNOWN, GUARD AS THE NET = BOOK-LIVE (3.3). 1e1d4db is GPU-written (PB-13 floor):
a CPU book alone cannot graduate it; it needs DECLARED landings + compare + the general title-wins merge
(RING-ROUTE 0c), or the substitution live serve (bus cost), or staying guarded. The writer hooks record CPU
writes; the GPU writes are declared, not watched.

LATE-WRITE SAFETY (step 5's card-copies-changed-runs and step 6's card-writes-guest-memory are NEW late-write
paths): they MUST consume the co-owned AllocRecord v1 and the atomic CAS fix, or they reintroduce the race
we are nailing (order 3). See 3.6.

### 3.6 STEP 6 (copy-back: three answers per class). OURS+HIS. Count-only first, then behaviour-changing. POTENTIALLY THE LARGEST PRIZE.

HIS measurement: most of copy-back is WAITING FOR THE CARD (8-9 ms), not moving bytes (0.2-0.4 ms). The
double-count alert is RESOLVED in 2.5: those numbers are the same shape as OUR settle (card 6.7-8.85 +
landing 0.2-0.4) because both decompose the same relay landing; the frame line's COPY_BACK[0] ALREADY
includes COPY_BACK_WAIT. Step 1 reports the intersection/union and counts the prize ONCE. THE 8-9 MS IS A
MEASURED COST, NOT NECESSARILY RECOVERABLE FRAME TIME (user tightening): the prize is ONLY the UNNECESSARY
part (unrelated-writer LANDING, redundant re-asks, multi-refresh decoupling), NOT the necessary
synchronization (the allocation's own producing card work + earlier-unrelated card execution under queue
order). The split and its decider are in 2.5 (ALLOC sec 5.6/6, T13); the removable fraction is UNKNOWN until
counted and is at most a fraction of the 0.3 ms landing part, not the whole 7-9 ms. Eliminating landing
altogether also eliminates its associated merge hazards (the user), but only where the home is SHARED or the
card keeps it; a reader-triggered fetch is a NEW late-write path.

Three answers per class (the observation that distinguishes them is in 2.3):
(a) the card keeps it (guest never reads): GPU-RO / GPU-written-never-read. memclass::leaves :450 already
leaves GPU-RO undeclared under unified_back=1 (CODE, banked; do not re-credit). No copy-back owed (MEM-A29/
A30, LD-A12).
(b) it lives in a SHARED home (card writes guest memory directly): THIS IS A NEW LATE-WRITE PATH. It MUST
consume (consume, do not duplicate):
- the atomic per-dword CAS fix (LATE-UPLOAD-RACE-DESIGN-1 4.1): replace compare-then-store with
  `lock cmpxchg` against `held` (store now ONLY IF title == held; else REFUSE, count refused_bytes; held
  advances only on success/refresh, NOT rebased on failure). Both legs (AVX2 victory_safe_merge
  safecopy.rs:78-137 -> victory_safe_merge_cas; Rust sub-dword safecopy.rs:187-207). The revert residual
  (write-and-revert-to-held between re-ask and CAS) is U_Lim, counted (injection A3), not claimed closed.
- the placed-copy GPU-write declaration (ALLOC-VERSION-WAIT 5.2b): gpu_writes (shadow.rs:6314) RETURNS
  EARLY for placed copies (:6320-6322), so a placed copy's GPU write is in NO flight.back and an aliasing copy's
  refresh is UNGATED. The new path records the flight+range into the per-backing AllocRecord BEFORE the
  early return, writer kind=placed, writer_landing=InPlaceAtFence. Must-fail T12
  `contract_pb13_placed_copy_writer_declared`.
- the FOUR-FIELD co-owned AllocRecord v1 (ALLOC 5.2 / LATE 5, verbatim-identical): key (section_identity,
  generation, page_offset) PER-BACKING (not per-copy); {generation, last_writer_flight, writer_fence
  (FenceRef), writer_landing (LandingMark)}. The CPU landing edge (writer_landing) is what keeps a waiter
  from proceeding after the GPU fence but before the CPU landing (PB-7 must-fail, X-1). Remap invalidates
  the writer record atomically with gen++ (X-3 confirmed). The same-copy per-refresh filter (under_others
  host.rs:5340) keeps a copy from waiting on itself.
INTERFACE NAME: AllocRecord v1 (per-backing key, four fields) + the CAS store-moment + the placed-copy
declaration. MUST-FAIL: MF9 `contract_late_cas_during_merge` (a concurrent T2 store DURING the merge:
compare-then-store FAILS, CAS passes); MF13/T11 (the PB-7 GPU-fence-before-CPU-landing waiter); T12 (placed
declaration); MF11/T17 (cross-copy alias unified by the per-backing key).
(c) a reader hook fetches only what the game reads: FLAG 3, it must preserve VISIBILITY, ORDERING and
LIFETIME, not merely return the latest bytes. What each requires of a reader hook, and its must-fail:
- VISIBILITY (LD-A2/A3/A8, KIT): the bytes the reader sees must be the GPU-written bytes made visible by a
  write-back-carrying observation, not stale L2. The hook must fetch AFTER the writer's fence/write-back,
  and for GPU-uncached coherent memory land promptly (LD-A8). Must-fail: a reader fetch that returns
  pre-write-back bytes while the fence value is already visible (the LD-A3 stale-read hazard);
  `reader_fetch_visibility_after_writeback`.
- ORDERING (CP-A25, GX-A17, PB-18, KIT): the fetch must respect the submission epoch: every title write
  before the submit call is seen; a write after the call is the title's race; a write after the title was
  told done belongs to a later flight and must not alter the earlier destination. The hook must not fetch
  a later flight's bytes under an earlier fence (LD-A17). Must-fail: record-pause-reuse-resume -> earlier
  destination holds later bytes (the PB-18 witness); `reader_fetch_ordering_epoch`.
- LIFETIME (PB-7/PB-8, GX-A10, KIT): the backing must stay alive until the last referencing resource/
  segment/fence/landing retires; the GPU fence and CPU landing are separate edges; a pre-remap borrower
  keeps its OLD backing to its fence, a new lookup sees the new one. The hook must not fetch from a backing
  freed/remapped under it, and must hold the source to the consuming fence. Must-fail: reuse after GPU fence
  but before CPU landing (PB-7); a pre-remap borrower reads the new backing (PB-8);
  `reader_fetch_lifetime_borrower`.
A reader hook that merely returns the latest available bytes violates all three. This is why step 6(c) is
behaviour-changing and gated on the late-write machinery, not a free win.

GATE: step 1 attributes the copy-back per fetch and per class (2.3), resolves the settle overlap AND the
removable-vs-necessary split (2.5), and the CPU-read census (2.6) decides (a)/(b)/(c). The late-write fix
(order 3) is nailed BEFORE any perf fix (user order 3, correctness first). NEXT-VERSION-REFUTE verdicts:
ALLOC-VERSION-WAIT BUILD THE COUNT ONLY; LATE-UPLOAD-RACE BUILD WITH CHANGES; no P0 in either. The decisive
P1s (L-P1-1 CAS atomicity, L-P1-1b DURING-MERGE injection, A-P1-2/L-P1-2 placed declaration, X-1 four-field,
X-2 per-backing key, A-P1-1 removable-only decider) are NOW ANSWERED in the revised text (ALLOC sec 14, LATE
sec 12, board 00:08 NEXT-VERSION-REVISER; the shared AllocRecord v1 four-field per-backing record stated
identically in both). The FIX arms still need an independent review of the REVISED design and a build before
they run; the count stages are buildable now; the LATE/ALLOC count arms' texts carry the no-resetting observer
correction in place (rev 3, 2.10, B-P0-1/F1), their code joins once the flags=0 injected control witnesses the
late population. The prize is the removable fraction only, UNKNOWN until C0.

### 3.7 STEP 7 (textures: 1e1d03e ask once per flush, then quiet after first fill). OURS+HIS. Count-only first, then behaviour-changing.

OURS: 1e1d03e spends ~10 ms/frame asking about ~2 MB (THEIRS rcopy2; OUR PERF-LAUNCH 0x500000000 +16 GB
cpu-only site 21.7 MB/16.3 ms thread is a DIFFERENT measurement/scene; the crosswalk 2.6 resolves whether
they are the same reservation; do NOT conflate). ASK ONCE PER FLUSH FIRST (ASK_FLUSH banked, 3.5a). THEN
mark buffers filled once QUIET, re-arming only when the game frees or reuses the memory.

QUIET BINDS TO BACKING IDENTITY AND GENERATION, NOT ADDRESS (the amendment). Interface: the AllocRecord
generation (ALLOC 5.2, PB-1/PB-4). A quiet declaration is keyed (section_identity, generation, page_offset);
on free/reuse/remap the generation bumps (PB-4: destroy/recreate/unmap/remap/page-replace) and the quiet
status is INVALIDATED. MUST-FAIL: `contract_pb4_quiet_not_inherited_on_reuse` (an address reused with a NEW
generation must NOT inherit the old quiet declaration; FAILS if quiet is keyed on address alone). Positive
counterpart: a buffer filled once and never freed stays quiet (asks avoided > 0); a freed-and-reused buffer
re-arms (asks resume). This ties directly to the generation-versioned backings design (order 1); consume it,
do not build a parallel address-keyed quiet table. QUIET IS BLOCKED ON AllocRecord v1 (B-P1-8): AllocRecord
v1 is a design, not a build; quiet is therefore blocked on order 1 and is NOT a ready option (3.13 status).

FIRST-FILL vs REFILL RATE (A-P1-10): the quiet prize is the refill asking removed, not the first upload.
Sizing it needs a per-buffer fill/generation count, which the ask-population split (2.1) does NOT produce.
That count is named here as a step-7 deliverable (a per-buffer first-fill/refill tally keyed on the
AllocRecord generation), NOT claimed as a step-1 answer. Step 1 produces the asking population split; the
fill/refill rate is step 7's own count, built with the generation key.

Textures keep ONE UPLOAD EACH (THEIRS limit, matches CP-A11/A13): the console layout must be converted, so
"almost zero" means once per streamed texture, not once per frame. Step 1 counts the asking population
(once-per-buffer vs once-per-reservation, 2.1); step 7 counts the first-fill-vs-refill rate so the quiet
prize is the refill asking removed.

### 3.8 STEP 8 (card-side tuning LAST). OURS+HIS. Behaviour-changing, gated last.

WC pages for the ring make each draw cheaper for the card (cached costs ~1.7x per draw by our card meter,
MEASURED/THEIRS rhost5/8/9; RING-ROUTE 5). That ONLY works once OUR CPU no longer reads descriptor tables out
of the ring. THE PRECONDITION IS AN UNPROVEN OPPORTUNITY, NOT ACHIEVABLE BY ASSERTION (user tightening):
removing our CPU descriptor reads is severely constrained by the THREE memos (table_same, fresh_tables, and
HostHeap.quick ON by default, descriptor/host.rs:4135-4138) and by PER-LIST dynamic slot lifetimes (released
at tables_done, draw.rs:959-975; refute A P0-3). The builder-hook / translate-at-production lever that would
remove the reads is WITHDRAWN as a perf claim (DESC-TABLE-HOOK-REVISION-1, 3.9): the genuinely new population
is <= 2,562 of 53,780 binds (4.8%), the make it would cut is already only 0.66 ms/frame, and the lane does not
translate tables. The read_unaligned census fix (2.6) only MEASURES the reads; it does not REMOVE them. So
step 8's WC-ring precondition is CONDITIONAL on an unproven lever (a way to take our CPU reads off the ring
that survives the three memos and per-list slots), NOT a given. Do not present it as achievable. The ring's
CPU reads are what keep it out of card memory (the 800 ms lesson, 3.4); until a lever removes them, the ring
stays in PC memory.

SEPARATE HOMES PER PIECE need BOTH a relocation AND a finer lookup (B-P1-2, corrected): revision 1 attributed
separate homes per piece to the placement lookup alone ("his G-9 = our whole-registered-buffer finding:
placed_for requires start+len <= placement.end(), placeonion.rs:398-400"). That understates it. A finer lookup
(RING-ROUTE S3) serves SUB-RANGES OF ONE HOME, which is legal; it cannot create a legal MIXED backing if the
driver refuses one (rpart3, 3.10). Separate homes per piece require the RELOCATION (a new buffer, guest globals
repointed; the rpart3/RING_CARD workaround) AND the finer lookup. The per-range serve is DESCOPED to S3
(RING-ROUTE 6, I_Lim not a wall). Step 8 is LAST because it pays only once steps 2-7 have freed the CPU AND the
unproven read-removal lever lands; the submitting thread is the limit. Step 8 is U_Lim until such a lever exists
(B-P1-5: neither the census nor the 5a count removes a read).

### 3.9 STEP 6's descriptor-table sub-lever (the builder hook) MUST NOT assume viability. OURS refuted.

The user's amendment: the latest descriptor refute must reach the contributor BEFORE he builds anything.
DESC-TABLE-HOOK-REVISION-1 (2026-12-03, both refutes verified in code and log) WITHDRAWS the builder-hook /
cross-list-cache lever AS A PERF CLAIM. The precise numbers (MEASURED run 190231 + CODE): the genuinely new
population is at most 2,562 of 53,780 entry binds a frame (4.8%; banked reuse 95.2%, table_same leaves
51,218 of 53,780 as they were); the make it would cut is already only 0.66 ms/frame; per-list dynamic slots
are released at tables_done (draw.rs:959-975) so they cannot move across lists; the lane does NOT translate
tables (they run on the 8 thin threads); the 12-16 ms estimator was wrong by an order of magnitude (12-16
US/bind, THEIRS illustrative). The ~8 ms small-copies question (block 1e8649f) is a DIFFERENT cost and remains
open; the desc-table design never addressed it.
REFUTE A's FOUR P0s STAND (DESC-TABLE-REFUTE-A-1.md:69-159, CODE verified):
- P0-1: the design asserts BOTH stamp-skips-re-read-across-lists AND a content-hash re-check per cached
  bind; only one is implementable. C10 forces the re-read so the READ SAVING IS ZERO; the stamp-trusting
  branch gives a STALE HIT for any unhooked writer.
- P0-2: the stamp covers GUEST writers only; OUR OWN descriptor::record() writes (descriptor.rs:1488-1497
  called at :1579-1752) into a table slot are INVISIBLE to a guest hook; the census never lists this writer class.
- P0-3: defer_constants is recorded PER LIST at table-making (draw.rs:5271); a cross-list hit that skips the
  making loop records NO COPY for the new list, so submit-time-copy-always-runs is FALSE; made slots are
  per-list dynamic slots (draw.rs:817-820 released :970) so they CANNOT be reused across lists anyway.
- P0-4: the count pure_reuse uses list.epoch() which is UNIQUE PER LIST (host.rs:2135-2138), so it counts
  WITHIN-LIST re-binds = the population fresh_tables ALREADY SERVES; the go-bar would be met by the WRONG
  POPULATION. M4 MUST BE FIXED BEFORE THE COUNT IS BUILT.
REFUTE B's P0s ALSO STAND (DESC-TABLE-REFUTE-B-1.md:77-251):
- P0-1 (double count, G-1/G-6): the go bar counts reuse that THREE existing memos already serve: table_same
  (draw.rs:222-263, 4938-4951), fresh_tables (draw.rs:5107-5156), AND HostHeap.quick (descriptor/host.rs:
  4135-4138, ON by default, cross-list generation-validated). The third memo is the one the design missed.
- P0-2 (evidence): the measured target work is 0.66 ms/frame (table fills, run 190231, perf.rs:1817), NOT
  12-16 ms. The descriptor heap sync beside it: 4.7-4.9 ms thread, 0.63-0.89 ms waited. The whole descriptor
  area is bounded at ~5.5 ms thread at most. The contributor's 12-16 us/call x 1000 binds estimator is
  GUESS/illustrative, NOT a prize; the 121.5-123.9 ms all-thread translation (~15.2/thread over 8) is on the
  POOL/LANE, not the submit-thread frame cost.
- P0-3: the lane does not translate tables, so "the prize is on the LANE" is a hypothesis, not a measurement.
- P0-4: M5 cannot see the descriptor reads it is meant to count (the read_unaligned blind spot, 2.6) and
  watches the wrong memory.
WHAT STEP 6 CAN STILL MEASURE (count-only, the RE-SCOPED residual per REVISION-1 sec 5/6): the builder-hook /
cross-list cache is WITHDRAWN, NOT the surviving lever. The honest residual candidates are:
- 5a: the within-list memo's OWN lookup cost (the SAME_ENTRIES linear scan, up to 256 5-tuple comparisons per
  entry bind, ~7M comparisons/frame). COUNT-FIRST: ONE minimal shop count (tables lap split + per-thread max +
  lane recording-wait split + a per-bind inflation sensitivity control) sizes it and settles whether ANY
  pool-side table work is on the critical path. THE SCAN ITSELF IS TIMED (comparisons and ns INSIDE the scan,
  not a table lap that includes the make and the mirror), so the ceiling is MEASURED, not inferred from an
  operation count (B-P1-5). If it clears the noise floor, a hash set is a one-commit candidate with its own
  refute and A/B; if not, close the area ("nothing above the noise floor").
- 5b: the descriptor heap sync (4.3-4.9 ms thread / 0.58-0.89 waited) is REFERRED to step 3 / DESC-SITES
  (already adjudicated DO-NOT-BUILD on its own go rule), NOT re-opened as a builder hook.
- 5c: the honest fallback is "nothing above the noise floor."
The corrected minimal counter (REVISION-1 sec 6: M1' tables lap split with its own timer and per-thread max,
etc.) is the ONLY stage that may build. The per-frame bind total (prepsplit tables lap + perf.rs:1817 table
fills 0.66 ms) and the remaining ring reads (M5 WITH the read_unaligned fix) are still measured, but the
cross-list translate-once cache STAYS UNBUILT and is NOT claimed as a prize. Carry the 0.66 ms ceiling, the
4.8% new population, the three memos and the per-list slot lifetimes to the contributor BEFORE he builds.
Must-fail: `desc_residual_scan_timed_not_inferred` (the residual ceiling stated only as an operation count
with no timed scan; FAILS, B-P1-5). Must-pass: `desc_residual_ms_ceiling_measured`.

### 3.10 The rpart3 DRIVER CONSTRAINT, CLASSIFIED (the brief's task B4)

THEIRS rpart3: the block CANNOT BE SPLIT IN PLACE; the driver will not let PC memory sit beside a card
mapping; a piece moves to card only by pointing the guest's globals at a NEW buffer (as RING_CARD did).
CLASSIFICATION: I_Lim, NOT H_Lim. Evidence and reasoning (B-P1-2, the justification corrected):
- It is a driver/API refusal (OpenExistingHeapFromAddress refuses a span crossing two allocations, PB-6
  MEASURED; VirtualProtect/release/decommit refuse under a STANDING heap, error 87, re-labelled I_Lim in
  RING-ROUTE 10 with the in-tree workaround). A refusal by one implementation is not an architectural
  necessity. The hard rule: do not assume H_Lim because a driver refused; default I_Lim/U_Lim.
- THE IMPLEMENTATION THAT ACTUALLY DOES THE MOVE IS RING_CARD (B-P1-2): a NEW buffer plus pointing the guest
  globals at it. That is the evidence for I_Lim (a different implementation does it). Revision 1 cited the
  whole-reservation SUBSTITUTION (OP-9) as the workaround; that answers a DIFFERENT question (the substitution
  is a whole-reservation alternative home, it does not implement the refused operation of one reservation with
  PC and card pieces). The substitution never lets the five pieces exist, so there is no split to refuse, but
  it is not the implementation that moves a piece to the card. RING_CARD is. Its cost was OUR CPU reads (the
  800 ms lesson, 3.4), which is a SEPARATE I_Lim (redirect the reads), not the placement refusal.
- It is CONSISTENT with OUR whole-registered-buffer granularity finding (placed_for requires start+len <=
  placement.end(), placeonion.rs:398-400): the existing serve cannot chip a piece out of the registered
  buffer; the per-range serve (S3, I_Lim) serves SUB-RANGES OF ONE HOME, not a mixed home (B-P1-2). A finer
  lookup cannot create a legal mixed backing if the driver refuses one; separate homes need the relocation
  (RING_CARD) AND the finer lookup (3.8).
WHAT WOULD SETTLE H_Lim (the evidence that would change the class): a card test showing the driver refuses
EVERY form of mixed backing within one reservation EVEN with a new allocation (not just the in-place split),
AND an architectural argument from the GPU page-table / heap-object model that one VA range cannot have two
homes. Until that is measured, I_Lim with the RING_CARD new-buffer workaround. PB-13 remains the only
established H_Lim. The new-buffer route worked but OUR CPU reads made it crawl (the 800 ms lesson); that crawl
is the CPU-read cost (I_Lim, redirect the reads), not the placement refusal.
Must-fail: `rpart3_ilim_cites_ring_card_move` (the I_Lim justification cites the whole-reservation substitution
as the implementation of the refused split operation; FAILS, B-P1-2). Must-pass:
`s3_serves_subranges_of_one_home` (S3 is a same-home finer serve, not a mixed backing).

### 3.11 STEP 7's "card copy of the ring ABOUT EVEN (27.1 vs 28.7 ms)" does NOT contradict the banked PC-memory direct-read claim

THEIRS: the card-copy-of-ring route (his L0 card-side CopyBufferRegion of dirty runs, STILL ASKS the write
watch) measured ABOUT EVEN, 27.1 vs 28.7 ms. ZEROCOPY-COMPARE-1 (OURS board 2832): HIS route = card heap +
card-side copy of dirty ring runs, still asks ~3.5-3.9 MB/frame, asking ~4.5 ms/frame, NO WIN (placement +
asking ~1-2 ms OVER the no-placement baseline ~42.4 ms). The BANKED PC-memory direct-read claim is a
DIFFERENT configuration: HOST_POOLS=1e8649f, the ring block in PC memory the card reads DIRECTLY, nothing
copied/asked/guarded, 35 -> ~25 ms at the BEACH on the reference line (THEIRS MEASURED).
They are DIFFERENT ROUTES (card-copy-with-asking vs direct-read-no-asking) and DIFFERENT scenes/configs. The
"about even" of the card-copy route does NOT contradict the direct-read win. Step 1 must label each number's
ROUTE + scene + draw count; never compare 27.1/28.7 (card-copy, his spot) against 35/25 (direct-read, beach)
or against OUR shop 42.39 matched @5594 draws. The card-copy route keeps the asking cost the direct-read
route removes; that is why one is even and the other wins. OPEN: our own direct-read A/B is NOT RUN (the
08:10 ABBA was called off; the count launch was reaped); S1 + a resolved shop A/B decide our prize.
THE L0 DIRTY-RUN ROUTE IS NOT A DUPLICATE OF OUR MERGE (B-P2-6): his route replaces copy-up with a card-side
copy of dirty runs and KEEPS asking; ours merges the landing. They are different mechanisms. The ownership
table (3.13) says so; marking it a duplicate risks discarding a measured neutral route on a false equivalence.

### 3.12 EXCHANGE PACKAGE (mark each item: OURS established / HIS new / OPEN)

The user wants the two branches exchange already-established findings before either re-solves the other's
problem. His branch brings a working allocation-time placement mechanism; ours brings explicit correctness
contracts, independent refutes, existing asking optimizations and the beginnings of production-level formal
verification. Complementary. The exchange table:

| Item | Mark | Our note/commit | What he gets / what we get |
|---|---|---|---|
| PB-18 live-read rule + event ladder + must-fail witnesses | OURS | zero-copy.md:79-189; RING-ROUTE rev 2 sec 3 | he gets the contract argument + the test that fails when broken (his step 2 need) |
| l0_span_allowed L5 in-place Verus refinement + Lean spec | OURS | l0_span.rs @8c2ad1e; mangrove-zero-copy-audit/lean/{ZeroCopy,Audit}.lean | he gets the verified gate (kept intact) + the ADDITIONAL-route refinement template (separate spec/mutants, not a relaxation) for higher addresses (his step 5) |
| AllocRecord v1 (per-backing, four-field) + CAS + placed declaration | OURS | ALLOC-VERSION-WAIT 5.2/5.2b; LATE-UPLOAD-RACE 4.1/5; NEXT-VERSION-REFUTE X-1/X-2/X-3 | he gets the late-write safety his step 5/6 card-writes-guest paths must consume |
| ASK_FLUSH / ask_by_res (one ask per flush per reservation) | OURS BANKED | baseline watch.rs:1049/1089; MEASURED max/perf-launch 72741de73; PB-22 | he gets the decoupled asking optimization; we do not re-credit it; the release-exclusion conflict (B-P2-5) is noted |
| HostHeap.quick third memo (cross-list generation-validated, on by default) | OURS | descriptor/host.rs:4135-4138, quick_mirror:5674 | he gets the existing reuse his step 6 must not double-count |
| table fills 0.66 ms measured ceiling + the three-memo double-count | OURS | perf.rs:1817 run 190231; DESC-TABLE-REFUTE-B P0-1/P0-2 | he gets the real prize bound, not the 12-16 ms estimator |
| instruction-book ledger (BOOK-LIVE primary, LEARNED exception, canary window, cost criterion) | OURS | INSTRUCTION-BOOK rev 2 4.1-4.5; RING-ROUTE 0c | he gets the guard-removal discipline his step 2/3 check-mode needs (the false-zero fix) |
| whole-registered-buffer granularity / placed_for | OURS | placeonion.rs:398-400; RING-ROUTE 0b | matches his G-9; the per-range serve is the shared OPEN work |
| the read_unaligned CPU-read census blind spot + fix | OURS (finding) | descriptor.rs:995 etc.; list.rs:1660/1995; draw.rs:4940/5097/6484/6574; readcensus.rs | he gets the census fix his 5eb1fc2 shared-card admission needs (flag 2) |
| 340 descriptor-heap store hooks | THEIRS (B-P1-6, added) | source build-up4526 (branch up/4526, an upstream fork) heap_sites.rs/descriptor_sites.rs + ref wt_native; NOT our line | we port behind EXACT-BYTE windows (a different build REFUSED); he is told his work is the source of step 3; the byte-window check is the authority, not the guard log |
| lowprivate substrate + L0 DMA (the incumbent home for the 185 MB reservation) | OURS (B-P0-3a, added) | watch/lowprivate.rs; VICTORY_LOW_PRIVATE_WATCH + VICTORY_LOW_L0_DMA; port map HAS/HAS-NOT | the second home for the SAME reservation as his host pool; mutual exclusion with the pool check first (3.13); the count stage counts ONE of them per reservation, never both |
| allocation-time placement mechanism (barpool/HOST_POOLS, answers reservation with one allocation) | HIS (incumbent, working+measured) | ref wt_native barpool.rs/ringhook.rs/xmem; RING-ROUTE-REFERENCE-1; 35->25 ms beach | we get the working placement our OP-9 re-implements behind our switch (ideas only, never merge); ownership moves only on a measured replacement (3.13) |
| 5eb1fc2 BAR runs well + reader audit no CPU reader | HIS | RING-ROUTE-REFERENCE-1:174,191 (rbarreads1) | we get the candidate block + the reader evidence to confirm on our tree; the garlic/BAR pick is by measurement, not pre-decided (3.4) |
| per-block copy attribution by title RVA (COPY_SITES) | HIS | ref copysite.rs | we get the crosswalk idea; our COPY_CENSUS keys by reservation, step 1 joins both |
| rpart3 driver constraint (no split in place) | HIS | master plan; RING-ROUTE-REFERENCE-1 | classified I_Lim (3.10), justified by the RING_CARD new-buffer move; consistent with our granularity finding |
| the 800 ms card-memory CPU-read lesson + failed trials | OURS+HIS | ZEROCOPY-COMPARE-1:62 (barup5/rring7); memclass.rs:16-17 reader probe | the do-not-repeat list (3.4) both branches carry |
| the (c) epoch route / RelevantDone identification | OPEN | PB-18(c) U_Lim NOT ADMITTED; RING-ROUTE S1 procedure | neither branch has measured it; the preventing mechanism is the shared open work (4.1 stage 4a) |
| pieces 3/4 GPU bus cost | OPEN | PB-13; RING-ROUTE S1 names the GPU-side probe | the CPU census cannot see it; a card-meter A/B or diagnostic compute pass is needed (4.1 stage 4b) |
| our own direct-read shop A/B | OPEN | not run (ABBA called off, count launch reaped) | S1 + a resolved A/B decide our prize; do not assert theirs transfers |
| his L0 card-copy of dirty runs (keeps asking) | HIS (NOT a duplicate of our merge, B-P2-6) | ZEROCOPY-COMPARE-1; 3.11 | a measured neutral route, different mechanism from our landing merge; not consolidated away |

### 3.13 ONE IMPLEMENTATION PER MECHANISM, ONE CONTRACT, ONE MEASUREMENT STANDARD (organizational decision)

The user's most important decision: neither branch repeats the other's failed experiments. Per mechanism,
name WHICH branch owns the SINGLE implementation, which contract governs it, which measurement standard
applies. Branches: OURS = the VIctory/Mangrove rtx5080 line (this project); HIS = the contributor's
VIctory-NVIDIA zero-copy branch (ref/wt-memory-source-20261202). Ideas only across branches: re-implement
behind our own switch, never copy or merge (PROJECT.md publishing rule).

CORRECTED TABLE (B-P0-3): three columns added, INCUMBENT (working, measured, branch and run), TARGET OWNER,
and STATUS (working / unbuilt / held / blocked). OWNERSHIP MOVES ONLY ON A MEASURED REPLACEMENT on the
combined baseline, NOT when the design names it. NO branch removes a working implementation until the owner's
implementation is measured on the combined baseline. Revision 1 named OURS the single owner of every row and
HIS barpool a duplicate; for placement that INVERTS reality (HIS is working+measured, OURS OP-9 is unbuilt and
HELD), so neither would ship. The lowprivate substrate, the incumbent home for the same reservation, was
omitted entirely; it is added.

| Mechanism | INCUMBENT (working/measured) | TARGET OWNER | STATUS | Governing contract | Measurement standard / release condition |
|---|---|---|---|---|---|
| Placement / substitution (answer reservation with one allocation, open as card heap) | HIS host pool (barpool, VICTORY_HOST_POOLS, 35->25 ms beach, MEASURED THEIRS) | OURS OP-9 (placeonion.rs + RING-ROUTE; ideas from HIS) | HELD per the port verdict; OP-9 UNBUILT | PB-1..6, PB-14..18, MEM-A5/A14/A16, CP-A14 | release condition: the port map incorporates OP-9 rev 2 protections (port-map-response P0-1 exclusive ownership, P0-2 full fallback, P0-3 prospective PB-18 + witness, P0-4 console semantics; P1-1 freeze both, P1-2 count first). Ownership moves only when OP-9 is measured on the combined baseline (S1 count + resolved shop A/B matched draws + ROAD ladder + epoch witness). HIS keeps working until then. |
| Lowprivate substrate + L0 DMA (write-watched 32-bit graphics reservation) | OURS (watch/lowprivate.rs, VICTORY_LOW_PRIVATE_WATCH + VICTORY_LOW_L0_DMA, working) | OURS | WORKING; CONFLICT with the host pool for the SAME reservation | PB-14, MEM-A5, WT-A7/A19, CP-A25 | mutual exclusion with the host pool, POOL CHECK FIRST (port map); every later mapping/lookup/fallback/retirement recognizes the selected owner (port-map-response P0-1, not check ordering alone; try_open_low_l0_dma shadow.rs:10698 could open a SECOND heap on a pool range that fell back to copy). The count stage counts ONE of them per reservation, never both, via the `home:` column read from the placement decision site (2.1, F4); the pool+lowprivate conflict test is an OP-9-stage gate (mock until the pool is built, F4). |
| Garlic / BAR pools (card memory CPU writes, 5eb1fc2) | HIS BAR_POOLS (5eb1fc2 runs well, THEIRS MEASURED); OURS WC_BAR placed WC copies (run 134817, 2972 copies/323 MB) but NOTHING for 5eb1fc2, R1/R2 run 144950 ~0 gain | PICK BY MEASUREMENT (our garlic/WC_BAR vs HIS BAR_POOLS) | OPEN, not pre-decided | PB-20/21, MEM-A8/A17/A25/A26, LD-A11 | the user's rule: pick one by measurement on the combined baseline. CPU-read census incl. read_unaligned proving zero reads (our-code half) + the title-load half (U_Lim) + card-meter A/B + do-not-repeat list (3.4). The pick is an OUTPUT, not an input. |
| Asking (write-watch coalescing, one ask per flush) | OURS (ASK_FLUSH/ask_by_res, baseline watch.rs:1049/1089, BANKED) | OURS | WORKING/BANKED; decoupling owed | PB-22, WT-A7/A19, CP-A25 | ask split populations (2.1) + matched-draws A/B; HIS decouples his one-ask-per-flush from private-watch, we hand him ASK_FLUSH; release-exclusion conflict noted (B-P2-5) |
| Descriptor memo / translation | OURS (table_same/fresh_tables/quick, draw.rs + descriptor/host.rs) | OURS | WORKING; HIS builder-hook WITHDRAWN as perf claim | CP-A13, PB-18, GX descriptor rules | 0.66 ms ceiling + SAME_ENTRIES lookup count timed inside the scan (REVISION-1 sec 6, B-P1-5); HIS gets the refute before building |
| Copy-back / landing / title-wins merge | OURS (safecopy merge / card_merge_relay / merge_under_writes) | OURS | WORKING | LD-A1/A2/A16, PB-7/12/13, CP-A14 | copy-back fetch split + settle overlap + removable-vs-necessary (2.5) + CAS injected controls. HIS L0 card-copy of dirty runs is a DIFFERENT mechanism (keeps asking), NOT a duplicate (B-P2-6); not consolidated away. |
| Guard / write-fault hooks + ledger + canary | ledger+canary OURS (watch.rs/faultbook + instruction-book); the 340 HEAP_HOOKS THEIRS (build-up4526 up/4526 + ref wt_native) | OURS as the INTEGRATION (hooks PORTED, not ours) | ledger/canary WORKING; hooks PORTED behind exact-byte windows | WT-A1/A9/A19, PB-12/18, MEM-A16 | byte-canary coverage (NOT guard log) + tell cost (measured in step 3's check arm, not step 1) + BOOK-LIVE/LEARNED cost criterion; provenance THEIRS (B-P1-6) |
| Late-write safety (CAS + AllocRecord v1 + placed declaration) | OURS (ALLOC/LATE designs, revised sec 14/12) | OURS | DESIGNED, count arms blocked on writes_peek (2.10); FIX arms unbuilt | PB-4/7/8/13, LD-A16 | injected during-merge / revert / placed controls (LATE sec 6); HIS step 5/6 card-writes-guest MUST consume it; NO duplicate |
| L0 span gate + formal verification | OURS (l0_span.rs Verus + lean/ZeroCopy,Audit) | OURS | VERIFIED (L5), low gate intact | PB-14 | the refinement + mutants; the high-address route is a NEW target (4.4), low gate intact; HIS verified gate IS ours |
| Quiet-after-first-fill (textures) | none built | OURS (step 7, keyed backing+gen, consumes AllocRecord) | BLOCKED on AllocRecord v1 (ALLOC order 1), not before V1 lands (B-P1-8) | PB-1/4 | quiet-not-inherited-on-reuse must-fail + ask split + the step-7 fill/refill count; HIS quiet (if it exists) is evidence for the design; our quiet is the target only because the generation key is ours |

ONE MEASUREMENT STANDARD (applies to every mechanism, both branches): count-only first (default off,
byte-identical); a positive control per counter (an injected event it must count); matched-draws A/B at the
shop front (the canonical fps bar) AND the road spot as a HARD PICTURE bar (4.2); the road is an OPTIONAL
second fps point only until a road A/A measures its noise floor (B-P1-10); ms/frame at matched draws (not
us/draw alone, which drifts); noise floor ~0.8-1.2 ms (25-40 s x4 ABAB); picture goals PAIRED with a
mechanism-level check (4.2, a clean picture is not a correctness gate); independent refute + independent
review of the built diff + MAX reads before any run; ledger.py seen before queueing. The do-not-repeat list
(3.4) is SHARED: neither branch repeats the other's failed experiments (ring 800 ms, 1e1d4db shared-card
slower, 1e1d186/1e1d28d never reached play, 1e1d36e no gain). Where both implement a mechanism, the owner
above keeps the single implementation and the other contributes ideas/evidence only, never a parallel copy;
ownership moves only on a measured replacement.
THE CLOSURE TESTS, LABELLED BY KIND (RECHECK F4, not all cargo tests against a live mechanism):
- `ownership_lowprivate_pool_mutual_exclusion` (both homes counted for one reservation, or a second heap
  opened on a pool range; B-P0-3a): the pool+lowprivate CONFLICT CANNOT OCCUR in the count batch because OP-9
  is UNBUILT and the host pool is absent (a reservation is served by lowprivate-or-copy only, there is no
  second home to double-count). So this test is assigned to the OP-9 BUILD stage (4.1 item 4) as a GATE test
  that runs when the pool EXISTS; until OP-9 joins it can only run as a FOLD/MOCK against a simulated pool,
  and it is LABELLED a mock gate, not a live-mechanism cargo test. The count batch's live one-home test is
  `block_count_one_home_per_reservation` (2.1, the home: column over copy-path/lowprivate, which DO exist).
- `ownership_incumbent_not_deleted_before_measured` (a working implementation removed because the design
  names a new owner; B-P0-3) and `ownership_moves_on_measured_replacement`: these are PROCESS rules (no branch
  deletes a working impl; ownership moves only on a measured replacement). There is NO code mechanism they can
  fail against in cargo. They are LABELLED MAX-REVIEW PROCESS GATES: a human (MAX) checks the table's STATUS
  column against the branch build state at review time, not a cargo test. The closure table lists them as
  process gates, not named failing cargo tests.
- `garlic_bar_pick_by_measurement` (3.4): a DOCUMENT-structure test (the row must not pre-pick ours on THEIRS
  evidence); it fails against the rev-1 text and passes against the corrected text. Labelled text lint.
Must-pass (live, count batch): `block_count_one_home_per_reservation` (2.1); `block_count_home_column_from_placement_site`.
Must-pass (process, MAX review): `ownership_moves_on_measured_replacement` (the STATUS column matches the build state).

## 4. TASK C: BUILD ORDER, COUNT-ONLY vs BEHAVIOUR-CHANGING, GATES, PICTURE GOALS

### 4.1 Build order (one commit per stage, behind a switch, off = byte-identical; EVERY GATE HAS A PRODUCING STAGE)

CORRECTED (B-P0-4): revision 1's item 4 was gated on the preventing mechanism and the pieces 3/4 GPU bus
probe, which NO stage built, and item 2's S1 description omitted the ROAD ladder run and the RelevantDone
procedure that S1 itself requires. The order below names a producing stage for every gate.

1. STEP 1 BLOCK COUNT BATCH (count-only, BUILDABLE FIRST). The commit is the BATCH of count stages (2.9),
   one switch each, all off byte-identical: VICTORY_BLOCK_COUNT (asks split + tagged populations, guard
   bit-state eight classes + g.opened fault-edge exclusion + faults + guard ms, copy-up six PREPARING sites joined from COPY_CENSUS, copy-back
   fetch-granularity rows, crosswalk + run card, 5eb1fc2 with coverage word, read census split shader-heap/ring
   with the read_unaligned fix, settle-overlap intersection + critical-path columns). Consumes
   ASK_FLUSH (baseline)/settle_count/back_split/cpuonly_count/COPY_CENSUS where they exist. The LATE and ALLOC
   count arms' texts carry the no-resetting observer correction in place (rev 3, 2.10); their code joins once
   the flags=0 injected control witnesses the late population, else they print `not joined (arm blocked)`. Gate: none (first buildable). Independent review + MAX reads the joined diff
   before any run. The phases (2.9) run inside ONE launch; the must-fails are grouped by phase.
2. The OTHER count stages already designed and buildable (consume, do not duplicate), joined into the batch:
   - RING-ROUTE S1 (RING_SUB_COUNT + RING_BOOK + POOL_COUNT, build-ringbook placepool.rs). S1's description
     CORRECTED to name what S1 itself requires (RING-ROUTE sec 6): the epoch counters (live-route
     reader-recording point, write-before-fence counter, count-only), THE ROAD LADDER RUN (a road count run,
     ladder + run-ahead, recorder on, live arm OFF; an S1 output / S2 gate, NOT a shop phase), and THE
     RelevantDone IDENTIFICATION PROCEDURE (per give-back record the latest done before / earliest after; a
     candidate validated by the injected early-done control, or an honest refusal). S1 DOES NOT decide
     pieces 3/4 and DOES NOT build the preventing mechanism (those are stages 4b/4a).
   - INSTRUCTION-BOOK stage A (INSTR_BOOK_COUNT, the canary arm, its own phase P5).
   - DESC-TABLE stage 1 (DESC_TABLE_COUNT, M4 FIXED first, the SAME_ENTRIES scan timed inside the scan).
   - ALLOC-VERSION-WAIT count (C0, ALLOC_WAIT_COUNT + ALLOC_GEN_COUNT, read-only registry) and LATE-UPLOAD-RACE
     count (LATE_UPLOAD_COUNT with injections A/A2/A3/B/C) ONLY after the writes_peek correction (2.10).
   Each is count-only, off byte-identical. The batch is six integrations from separate worktrees, several
   touching host.rs/watch.rs/host/send.rs, plus the counted hot-load wrapper at eight or more sites and the
   RVA capture; this is NOT a one-commit count handback (B-P1-9). MAX reads the joined diff.
3. STEP 3 heap-hooks integration (behaviour-changing: the 340 hooks PORTED from build-up4526 up/4526 / ref
   wt_native, THEIRS source, exact-byte windows). Gate: the canary check (flag 1) corroborates the guard
   silence AND the bit-state population (2.2); BOOK-LIVE before LEARNED; the tell cost measured in STEP 3's
   OWN check arm (the hooks are not built until step 3, so step 1 cannot measure it, A-P1-10). The check arm
   is count-only; the hooks themselves change the write path. A written judgement plan is OWED before its run
   (picture rows at shop AND road + the canary mechanism row, 4.2; B could-not-break gap).
4. STEP 2 substitution (behaviour-changing, OP-9 S2). Gate: S1 counts safe + the preventing mechanism + the
   epoch witness + the ROAD ladder + the pieces 3/4 bus probe + the MS BAR > 1.5 ms. EVERY gate now has a
   producing stage:
   - 4a. THE PREVENTING MECHANISM (design + refute + build). NAMED OWNER: GX21-FAITHFUL-ORIGIN-1 (paper only,
     2026-12-02, the `period` frame-throttle level that keeps GX-A21 as written; origin S_OK only after frame N
     flipped, early token -> PresentX(N+P) waits). It needs the user's sign-off (frame pacing SILENT). The
     alternative is the honest-done cure / settle / done-ladder from the DONE-LADDER line (count built,
     6117bef5e; LADDER-LAUNCH-2 ran, the ring-book address-domain bug RING-ADDRESS-1 is the current blocker).
     This stage DESIGNS, refutes and builds the mechanism; the count/canary VALIDATE it, they do not LICENSE
     submit. Until it is built, S2's live arm is BLOCKED (not scheduled blind).
     HONEST BUILD STATE (RECHECK, recorded; verified at 8c2ad1e): the `period` level is UNBUILT. The live
     throttle choices are `["0", "flip", "gate", "writer", "writer_n"]` (throttle.rs:1272,
     FRAME_THROTTLE_CHOICES); there is NO `period` entry, so GX21-FAITHFUL-ORIGIN-1 is PAPER ONLY and its
     level does not exist in the tree. The done-ladder (6117bef5e, LADDER-LAUNCH-2 ran) is an OBSERVER (it
     COUNTS hazardous reuse), NOT a preventing mechanism, and its current reading is BLOCKED by the
     address-domain mismatch RING-ADDRESS-1 (the ladder keys copy OFFSETS against the ring book's title VAs,
     so all 586,671 no-chunk copies read "address below every base"; the fix is a count-only address-domain
     join, I_Lim, not yet built). ROAD-TEST-KIT-1.md EXISTS (the road spot + save backup for 4c). So GATE 4a
     HAS NO BUILT OWNER for the period level: neither named candidate is a built preventing mechanism today.
     WHAT THIS MEANS FOR THE SUBSTITUTION LIVE ARM: it STAYS BLOCKED (not scheduled blind). S2's live arm
     needs 4a (a preventing mechanism, admitted with sign-off) AND 4b (the bus probe) AND 4c (the ROAD ladder);
     none is satisfied by a built mechanism yet, so no live serve runs.
     THE SMALLEST BUILDABLE PREVENTING MECHANISM (named, not invented here): the EXISTING BUILT throttle
     levels `gate` and `writer_n` ARE preventing mechanisms (they hold the origin/writer so the title cannot
     run ahead and reuse a ring slot before the card read; GX21-FAITHFUL-ORIGIN-1 sec 2/4 records `gate` at
     depth 1 past the time-out as MEASURED clean, and MAX-MORNING 08:3x records `writer_n` as the lead that
     could make L0 legal without the snapshot, keeping the ~0.45 ms). They are in FRAME_THROTTLE_CHOICES
     (throttle.rs:1272), so they need NO new build to EXIST; what they need is (i) the user's pacing sign-off
     (frame pacing SILENT, GX-A23: `gate`/`writer*` hold the origin past the title's time-out, stricter than
     the contract) and (ii) a MEASURED cost verdict (`gate` ~8-9 ms over `flip`, GX21 sec 0.5; `writer_n`'s
     ~0.45 ms is a LEAD/GUESS, not measured). So 4a's smallest buildable path is: ADMIT an existing built
     level (`writer_n` preferred for cost, `gate` as the measured-clean fallback) as the preventing mechanism,
     with sign-off + a measured cost A/B, WITHOUT building the period level; the GX21 `period` level is the
     cheaper CONTRACT-FAITHFUL refinement (within the title's time-out, GX-A23 kept) to design+refute+build
     if the existing levels' cost or strictness is refused. The done-ladder is NOT a substitute for 4a (it
     observes, it does not prevent); RING-ADDRESS-1 must be fixed before its reading is trusted as evidence.
     CLASS: I_Lim (the preventing mechanism is buildable/admittable, the existing levels exist), U_Lim (the
     writer_n cost and the period level's behaviour at 256 lists are unmeasured). NOT H_Lim, NOT impossibility.
   - 4b. THE PIECES 3/4 GPU-SIDE BUS PROBE (its own diagnostic arm). NAMED: a diagnostic compute pass counting
     accesses, or a card-meter A/B of one live piece against a copied piece, with a numeric threshold (the
     piece's live access must cost the card less than X ms/frame at the measured cost per access, else refuse).
     S1 CANNOT decide it (PB-13 hides GPU traffic from the CPU census, RING-ROUTE sec 12). This stage builds
     and runs the probe; its output admits or refuses live serve for pieces 3/4.
   - 4c. THE ROAD LADDER RUN (an S1 output, stage 2). A road count run at the road spot (-2292,-5547,3,0 clock
     12 on foot 256 lists, save data-9376 + the stable road-era backup, ROAD-TEST-KIT-1), ladder + run-ahead,
     recorder on, live arm OFF. 0 confirmed hazardous reuse gates S2. It is a SECOND scene, not a shop phase.
   - The MS BAR (P1 asking + guard ms, P6 compare ms, same run, 3.2). The epoch witness (S1 counters + the GPU
     readback canary arm, each injected). The live unit is the registered buffer or whole reservation, below
     4 GiB (corrected window). If the bus probe refuses 3/4, or the epoch is dishonest with no cure, or the
     share is below the bar, S2 ships COUNT-ONLY / refused live serve (I_Lim cost verdict, NOT impossibility).
5. STEP 5/6/7 behaviour changes (ask-everywhere decoupling, card-copies-changed-runs, quiet-after-first-fill,
   the three copy-back answers). Gate: the late-write race NAILED FIRST (order 3, correctness first): the CAS
   + placed declaration + AllocRecord v1 fix arms built and reviewed BEFORE any perf fix that adds a late-write
   path. QUIET keyed on backing+generation, BLOCKED on AllocRecord v1 (order 1). The ADDITIONAL high-address
   import route specified, refined and witnessed (3.5b), the verified low gate kept intact, before any
   higher-address import ships.
6. STEP 8 card-side tuning LAST. Gate: steps 2-7 freed the CPU; the ring CPU reads removed by AN UNPROVEN
   READ-REMOVAL LEVER (B-P1-5: neither the read_unaligned census nor the 5a count removes a read; step 8 is
   U_Lim until such a lever exists, 3.8); the per-range serve (S3, sub-ranges of ONE home) plus the relocation
   (RING_CARD new buffer) if separate homes per piece are wanted.

Count-only stages: 1, 2 (and the check arms of 3). Behaviour-changing: 3 (hooks), 4 (substitution, gated on
4a/4b/4c), 5, 6. Each behaviour change is gated on its count + its independent refute + the correctness
machinery it consumes. Nothing that holds or stores game memory runs before an independent review of the
joined diff and MAX reads it (CONDUCTOR step 6). The late-upload race fix (order 3) has priority over every
perf lever in flight (user order 3).
Must-fail: `build_order_every_gate_has_a_producing_stage` (a gate item with no stage that builds it; FAILS as
revision 1's item 4 stood, B-P0-4); `build_order_s1_names_ladder_and_relevantdone` (the S1 description omits
the ROAD ladder run or the RelevantDone procedure; FAILS, B-P0-4). Must-pass:
`build_order_preventing_mechanism_has_owner` (4a names GX21-FAITHFUL-ORIGIN-1 / the done-ladder line);
`build_order_bus_probe_own_arm` (4b is a separate diagnostic arm); `build_order_step8_read_removal_unproven`.

### 4.2 PICTURE GOALS (HARD acceptance, pass/fail in EVERY judgement plan, at the shop AND the road spot)

User order 4: SKINNING FACES and RT FLICKER are pass/fail acceptance goals on every run, not optional notes.
A perf win regressing either is NOT a win. PICTURE CHECKS ARE USEFUL REGRESSION TESTS BUT NOT SUFFICIENT
CORRECTNESS GATES ON THEIR OWN (user tightening): a clean picture does not prove the absence of a lost write.
Every judgement plan must PAIR the picture goals with a MECHANISM-level check (byte-canary diff, an injected
control that fired, a counter positive). Every judgement plan (step 1's count launch included, where the
scene shows them) carries the two picture rows AND a mechanism row:
- SKINNING FACES: pass/fail (faces intact, no stretch/wedge; the late-upload race and the copy-back landing
  are the plausible causes). At the shop AND the road spot. If the scene does not show faces, state "not
  visible" explicitly, do not omit the row.
- RT FLICKER: pass/fail (no ray-traced lighting flicker; the road quilt / PB-23 flight snapshot is the
  plausible cause). At the shop AND the road spot. The road spot exists: (-2292,-5547,3,0) clock 12 on foot
  256 lists, save data-9376 + the stable road-era backup (ROAD-TEST-KIT-1, board 2866/2871). The road
  artifact is testable; do not cite it as fixed/reproduced/caused without evidence (OP-10).
MECHANISM ROW (required beside the picture rows, per stage): the byte-canary diff over the corrected window
(2.7) for any guard-removal/serve stage; the injected late-write control fired (LATE sec 6 A/A2/A3/B/C) for
any landing/upload stage; the counter positive (instrument-live) for any count stage; the epoch witness
(epoch_violations=0 + write_before_fence=0 + GPU readback canary clean, each injected) for any live-serve
stage. A stage passes only if BOTH the picture rows AND the mechanism row pass; a clean picture with a
canary FAIL or an unfired injection is NOT a pass (the false-zero case, flag 1).
The count arm is byte-identical OFF, so its picture is the baseline picture; the ON count arm adds CPU
overhead only (no byte change), but the judgement plan still records both goals AND the mechanism row because
a later behaviour stage joins the same exe. The recorder is ON for every eye run; the user judges the picture
from footage (memory eye-runs-autonomous-record-keep). Matched draws at the shop front
(-2029.14,-5326.99,5.98,0) noon 256 lists data-9376 is the canonical fps bar (memory measurement-spot-shop-front).
THE ROAD SPOT IS A HARD PICTURE BAR, NOT YET A CO-EQUAL FPS BAR (B-P1-10): the road is the artifact scene and
a picture point; there is NO road A/A noise floor in our notes. The road is an OPTIONAL second fps point only
until a road A/A measures its noise floor; two fps bars from one launch doubles the measured time and invites
a road delta that is scene drift. The judgement plan states which rows are fps-resolved (shop) and which are
picture-only (road, until its A/A exists). The heap-hook stage's written judgement plan is OWED (3.3).
Must-fail: `road_fps_bar_needs_noise_floor` (the road made a co-equal matched-draws fps bar before a road A/A;
FAILS, B-P1-10). Must-pass: `road_hard_picture_bar_both_goals` (both picture goals at the road, paired with a
mechanism row).

### 4.3 What step 1's launches answer (know the lines before running; THE LAUNCH COUNT IS HONEST)

CORRECTED (B-P1-9): revision 1 implied ONE launch answers many questions including the S2 gates. It does not.
The S2 gate needs the ROAD ladder run (a second spot, the road save backup, the artifact scene), the
RelevantDone identification procedure, the epoch witness counters and the GPU-side bus probe; none is in the
shop count launch, and the ladder run cannot be a shop phase. So the plan says THREE TO FOUR LAUNCHES before
S2 can be judged, not one:
- LAUNCH 1 (shop count): the block-count batch phases P0-P6 (2.9) inside one launch. Answers: per block asks
  (split populations, tagged) / guard bit-state eight classes + fault-edge exclusion + faults + guard ms / copy-up six sites by kind /
  copy-back fetch rows wait-vs-move / the settle intersection + critical-path columns / 5eb1fc2's row with
  coverage word / the crosswalk + run card / the CPU-read census split (shader-heap + ring, consumer-only) /
  the canary cost (P5) / the pool share of asking+guard+compare (P1+P6, the S2 MS BAR terms). The
  instrument-live positives must have fired (P0 warm-up) before a game zero is trusted. Stop each phase when
  its rows are stable (STOP-RUN); do not sit through the rest.
- LAUNCH 2 (road ladder, S1 output / S2 gate): the road spot, ladder + run-ahead, recorder on, live arm OFF.
  Answers: 0 confirmed hazardous reuse on the road, the run-ahead depth, the RelevantDone candidate (or an
  honest refusal). A second scene + save backup; NOT a shop phase.
- LAUNCH 3 (GPU-side bus probe arm, stage 4b): the pieces 3/4 live-vs-copied card-meter A/B or the diagnostic
  compute pass. Answers: the bus cost admits or refuses live serve for pieces 3/4.
- LAUNCH 4 (canary / epoch witness, if not folded into P5): the GPU readback canary arm + the epoch witness
  injected controls, for the live-serve gate.
The preventing mechanism (4a) is a BUILD stage, not a launch; its validation runs in the above launches once
built. The user's day is the scarce resource: the plan states the launch count and the per-phase durations
(2.9) and stop lines, so MAX can budget them. Build time is stated in 2.9 (six integrations, not one commit).
Must-fail: `launch_count_honest_three_to_four` (one launch claimed to cover the S2 gates; FAILS, B-P1-9).
Must-pass: `phase_durations_and_stop_lines` (each phase has a duration and a stop line).

### 4.4 Lean/Verus refinement targets (independent of the performance roadmap)

ORGANIZATIONAL DECISION (user): Lean/Verus continues INDEPENDENTLY of the perf roadmap. Every newly admitted
placement mechanism becomes a CONCRETE REFINEMENT TARGET (production function, spec shape, mutants), NOT a
reason to expand the abstract model speculatively. The abstract model (mangrove-zero-copy-audit/lean/
ZeroCopy.lean, Audit.lean; the ordering model / ContractAccepts) is not grown on spec; a mechanism earns its
refinement target when ADMITTED (count + refute + witness), and the tie is spec-to-spec (the l0_span.rs
pattern: production body verified in place against an unbounded-integer architectural spec, abstraction
function, both-witnesses positive control, ghost code erased). Per mechanism:

| Mechanism (admission status) | Production function | Spec shape | Mutants |
|---|---|---|---|
| l0_span_allowed (ADMITTED, the first L5 result) | l0_span.rs::l0_span_allowed :102 | span_ok_math :63: len >= 16 MiB && start + len <= 2^32, over unbounded int | shadow.rs:13142-13146 (exact-fit pass, straddle fail, start-at-bound fail, below-floor fail, overflow fail) + boundary_witness :71 both-witnesses |
| High-address import route (PROPOSED, NOT admitted; 3.5b) | NEW separate predicate (NOT an edit of l0_span_allowed); candidate name high_span_allowed (to be specified) | NEW own bound + directory-reach 2^37 + host heap VA width justification, over unbounded int; the spec FORMULA is owed (a NEW own bound is not yet a shape, B-P2-3) | NEW: above-4GiB-below-2^37 admitted only if spec allows; above-2^37 REFUSED (shaders read zeros); route-selection boundary; the low route's four kept green |
| Substitution / placement (OP-9 S2, if admitted) | the make/answer-reservation path (xmem.rs + the placement module; placering.rs is a RING-ROUTE SIDE-BRANCH file, NOT in build-l5-pb14, B-P2-3; the baseline placement module is placeonion.rs) | one allocation + below 4 GiB + whole registered buffer + no-op guest split/protect/map preserves bytes | RING-ROUTE sec 7: MC1 window, MC4 coverage+one-allocation+live-read canary, MC5 no-ops+calls-seen, MC6 epoch, MC7 put-back UB=0, MC8 content map, MC9 cache, MC10 alias, MC11 per-region fallback |
| Late-write CAS + AllocRecord v1 + placed declaration (if admitted) | victory_safe_merge_cas (safecopy.rs) + placed declaration (shadow.rs:6320 area) + AllocRecord | per-dword CAS against held (held advances only on success/refresh); per-backing key unifies aliases; gen invalidation atomic with remap; four-field both-edges | MF9 during-merge, MF10 revert residual, T12 placed declaration, T11 PB-7, MF11/T17 cross-copy, T13 removable-only decider |
| Quiet-after-first-fill (step 7, if admitted; BLOCKED on AllocRecord v1) | quiet table keyed (section, gen, offset); candidate function name owed (B-P2-3) | PB-4 generation invalidation on free/reuse/remap | contract_pb4_quiet_not_inherited_on_reuse + stays-quiet positive |
| Reader-triggered fetch (step 6c, if admitted) | reader hook; candidate function name owed (B-P2-3) | visibility (LD-A2/A3/A8) + ordering (CP-A25/PB-18) + lifetime (PB-7/PB-8) | reader_fetch_visibility_after_writeback, reader_fetch_ordering_epoch, reader_fetch_lifetime_borrower |

No new abstract-model sections are proposed speculatively. The high-address route (3.5b) is a NEW concrete
target with its OWN spec and refinement, keeping the verified low gate intact; it is I_Lim/U_Lim until
admitted, never H_Lim on the strength of the existing gate. The proposed rows owe a candidate function name
and a spec formula before they are concrete refinement targets (B-P2-3); the two ADMITTED/VERIFIED rows are
concrete now.

## 5. WHAT REMAINS UNKNOWN (U_Lim, named; nothing declared impossible)

- The crosswalk between THEIRS title-RVA block ids and OUR guest reservation bases (1e1d03e vs 0x500000000;
  1e1d4db's reservation base). Step 1 prints it; until then the two baselines are not joined. The run card
  (his spot/clock/lists/save/switch set/draws) is a named exchange deliverable, not yet received (B-P1-1).
- 5eb1fc2's GPU writes and CPU reads ON OUR TREE (the THEIRS reader audit is evidence for design, not a
  licence; the census is blind to read_unaligned until the fix). The TITLE's own native loads are outside the
  census (our-code half only); the title-load half is U_Lim until a read-observing mechanism exists (A-P1-7).
- The pool's asking+guard+compare share (the S2 MS BAR > 1.5 ms): unmeasured until step 1 P1 + S1 P6 in one
  run; the guard and compare terms now have named instruments (2.2, 3.2).
- The pieces 3/4 GPU bus cost (PB-13: the CPU census cannot see it; needs the GPU-side probe, stage 4b).
- The (c) epoch route / RelevantDone: U_Lim, NOT MEASURED, NOT ADMITTED; the preventing mechanism has a named
  design owner (GX21-FAITHFUL-ORIGIN-1 / the done-ladder line, stage 4a) but is UNBUILT; the ring-book
  address-domain bug (RING-ADDRESS-1) blocks the ladder's current reading.
- The settle/copy-back intersection ON A COMMON RUN: the code shows the submitter-settle vs relay-landing
  overlap; the card component and the fetch are SEQUENTIAL per landing (corrected, A lens 5); the exact
  fraction is unmeasured until step 1 P2's common-clock counter runs on one config. The critical-path columns
  (title-blocked ms, queue growth) gate any prize claim.
- The honest prize of per-range wait scoping (how much of the measured 7.0 ms settle is unrelated-writer
  wait): UNKNOWN until order 2 counts it (NEXT-VERSION-REFUTE A-P1-1).
- The revert residual rate (write-and-revert-to-held during merge): U_Lim, unmeasured in game; injection A3
  proves the mechanism, the rate is open.
- The descriptor builder's full site set (only partially identified; the census finds the rest, no guessed RVA).
- Our own direct-read shop A/B: NOT RUN; the prize is not asserted from theirs.
- The rpart3 H_Lim question: I_Lim by default, justified by the RING_CARD new-buffer move (B-P1-2); what would
  settle H_Lim is named (3.10), not measured.
- The higher-address import route (3.5b): U_Lim/I_Lim, a SEPARATE spec/refinement not yet designed; the
  verified low gate's 2^32 bound is NOT evidence higher imports are impossible. The candidate function name
  and spec formula are owed (B-P2-3).
- The step-8 CPU-descriptor-read removal lever (3.8): UNPROVEN, constrained by the three memos + per-list
  slots; the WC-ring precondition is conditional on it, not achievable by assertion. Separate homes per piece
  need the relocation (RING_CARD) AND the finer lookup (S3), not the lookup alone (B-P1-2).
- The removable fraction of the card wait (2.5/3.6): UNKNOWN until ALLOC C0 counts it; at most a fraction of
  the 0.3 ms landing part, not the whole 7-9 ms.
- The 1e1d186/1e1d28d/1e1d36e failed trials: THEIRS relay, not re-verified in our notes here; carried as
  do-not-repeat with their evidence class, open to re-examination with new evidence.
- The garlic/BAR pick for 5eb1fc2: OPEN, by measurement on the combined baseline; our WC_BAR placed nothing
  for 5eb1fc2 (the 134817 placements were WC copies, board 2691/2692), the "runs well" evidence is THEIRS.
- The quiet-after-first-fill rate: BLOCKED on AllocRecord v1 (order 1); the first-fill/refill count is a step-7
  deliverable, not a step-1 answer (A-P1-10).
- The LATE/ALLOC count arms' byte-identity: the resetting re-ask is REPLACED by the no-resetting writes_peek
  (2.10, flags=0 coalesced per reservation per frame); the carried corrections are in the owners' texts in
  place (ALLOC sec 6, LATE sec 6). The arms join the batch once the corrections land (they have) AND the
  flags=0 injected control witnesses the late population on this driver. U_Lim until witnessed: whether a
  non-resetting flags=0 walk sees a CONCURRENT post-submit pre-land store ON THIS DRIVER is documented Windows
  behaviour but not yet measured here; `writes_peek_sees_post_submit_pre_land_store` is the witness, and if it
  FAILS the arm falls back to the re-scoped option (b) (late_cpu journal-visible only, the raw-store population
  U_Lim in BOTH coverage states, printed n/a never 0). The coalescing-window residual (a store after the
  reservation's walk for a later piece) is a named U_Lim tally, not a silent zero.
- Gate 4a's preventing mechanism: NO BUILT OWNER for the GX21 `period` level (UNBUILT, throttle.rs:1272 has
  no period entry); the done-ladder is an OBSERVER, not preventing, and RING-ADDRESS-1 blocks its reading.
  The smallest buildable path is admitting an EXISTING built level (`writer_n`/`gate`) with pacing sign-off +
  a measured cost A/B, or building the period level (4.1 stage 4a). The substitution live arm STAYS BLOCKED
  until 4a + 4b + 4c. U_Lim: writer_n's ~0.45 ms is a lead, not measured; the period level at 256 lists is
  unmeasured. I_Lim: the mechanism is buildable/admittable, not impossible.
- The road A/A noise floor: NOT MEASURED; the road is a picture bar, an optional fps point only after its A/A
  (B-P1-10).

## 6. HANDBACK

- Design path: W\STEP1-COUNT-BY-BLOCK-DESIGN-1.md (this file), REVISION 3 (answers STEP1-RECHECK-1; 7.7 maps
  each re-check item to its fix and named test). Carried corrections in place: ALLOC-VERSION-WAIT-DESIGN-1.md
  sec 6, LATE-UPLOAD-RACE-DESIGN-1.md sec 6 (the no-resetting writes_peek correction, marked).
- Step-1 counter spec: section 2 (VICTORY_BLOCK_COUNT, launch, default off byte-identical). Per block per
  frame: asks split once-per-buffer vs once-per-reservation, TAGGED at every caller with an untagged lane
  that must read 0 (2.1); guard faults AND the bit-state "reported written without a fault" EIGHT classes +
  the g.opened fault-edge exclusion + repeat + guard ms, faults(all) at the top of the handler (2.2, A-P0-1/F2);
  the home: column per reservation (2.1, F4); copy-up across ALL SIX PREPARING sites joined from COPY_CENSUS with a
  reconciliation bar (2.4, A-P0-2); copy-back at FETCH granularity, wait renamed "fetch span (submit plus
  wait)", per-block ms DERIVED or absent, reconciled (2.3, A-P0-3); the settle/copy-back overlap counted ONCE
  via intersection/union + critical-path columns (2.5); the crosswalk + run card + 5eb1fc2 coverage word +
  the read census split shader-heap/ring with the read_unaligned fix, producer/consumer apart, our-code scope
  (2.6). Positive controls per counter; the no-RESETTING observer rule writes_peek (tier-1 pure journal +
  tier-2 flags=0 coalesced walk, late_cpu = dirty minus submit-journal, 2.10, B-P0-1/F1); the phase
  table one arm per phase with per-arm self-cost SUBTRACTED from the span it sits inside, MS BAR on the net
  (2.9/2.8/3.2, B-P0-2/F3/F7). Overhead budget PER ARM <= +0.5 ms/frame,
  self-cost primary (below the A/B floor), split-only arm for absolute timings, non-allocating class_of
  lookup, installed line per run (2.8).
- Reconciliation flags, each with the smallest fix: step 2/3 false-zero guard check -> independent byte-canary
  authority + the bit-state population, corrected window, BOOK-LIVE primary, LEARNED exception not
  config-settable, cost criterion (tell+hook+canary) < (asking+guard) (3.2/3.3); step 5/6 card-writes-guest =
  NEW late-write path -> consume AllocRecord v1 + CAS + placed declaration, named must-fails (3.5/3.6); step 4
  PB-13 CPU book blind to GPU writes -> declared landings / shared home / GPU probe, CPU-read census incl.
  read_unaligned + the title-load half U_Lim (3.4/2.6); rpart3 -> I_Lim not H_Lim, justified by the RING_CARD
  new-buffer move, S3 same-home finer serve, what would settle H_Lim (3.10); step 7 about-even -> different
  route/scene, no contradiction, label each number, L0 dirty-run NOT a duplicate of our merge (3.11); step 6
  builder hook -> refute A four P0s + refute B 0.66 ms ceiling + three memos stand, the residual scan TIMED,
  measure not build (3.9); double-count -> copy-back and settle are one cost from two sides, count the union
  once, card/fetch sequential per landing (2.5).
- rpart3 classification: I_Lim (driver/API refusal; the RING_CARD new-buffer move is the implementation that
  does it; consistent with whole-registered-buffer granularity; S3 serves sub-ranges of ONE home). H_Lim only
  if a card test shows EVERY mixed-backing form refused even with a new allocation AND an architectural
  argument; PB-13 the only established H_Lim.
- Build order: section 4.1, EVERY gate has a producing stage (step 1 count batch first; the other count stages
  join; heap hooks ported THEIRS; substitution gated on 4a preventing mechanism [GX21-FAITHFUL-ORIGIN-1 /
  done-ladder], 4b GPU bus probe, 4c ROAD ladder run; the late-write fix BEFORE perf fixes that add late-write
  paths; card-side tuning last, U_Lim until an unproven read-removal lever). Picture goals SKINNING FACES + RT
  FLICKER pass/fail at shop AND road in every judgement plan, PAIRED with a mechanism-level check; a clean
  picture alone is not a correctness gate; the road is a HARD PICTURE bar, an optional fps point only after its
  A/A (4.2). The launch count is honest: three to four launches before S2 (4.3).
- WITHDRAWN explicitly (7.1): the false "watch::writes does not reset bits at ask time" justification (B-P0-1);
  "use our BAR pools for 5eb1fc2, runs well on ours" pre-decision (B-P1-7); the rpart3 substitution-as-workaround
  justification (B-P1-2); the "settle card component partly overlaps COPY_BACK_WAIT" premise (A lens 5); the
  ownership table naming OURS single owner of placement with HIS barpool a duplicate (B-P0-3); build-order item
  6 "(read_unaligned census + desc lever) removes reads" (B-P1-5); "step 1 measures the hook/tell cost" and
  "step 1 answers the first-fill/refill rate" (A-P1-10); ASK_FLUSH listed as side-branch-only (it is in the
  baseline).
- Corrected ownership table: 3.13 (incumbent/target/status, lowprivate row, ownership moves only on a measured
  replacement, garlic/BAR pick by measurement, quiet blocked on AllocRecord v1).
- Phase table: 2.9 (one arm per phase, per-arm self-cost, the ask split read from P1 with LATE OFF).
- Exchange package: 3.12 (OURS established / HIS new / OPEN, with the 340 hooks THEIRS row and the lowprivate
  row added, the L0 dirty-run not-a-duplicate correction).
- UNKNOWN: section 5.
- Sources used: graphify-notes (topic query re-run, found the preventing-mechanism design owner and the pool
  census build), graphify-code (the kept graph indexes another worktree so every line was verified by direct
  Read/Grep of build-l5-pb14 @8c2ad1e; the drifts found are in 7.4), graphify-kit (not re-walked; rules enter
  via the kit-cited contracts read in full), Exa (not used; every fact is local). The holy-grail rule is
  satisfied per source above.
- BUILDABILITY (plain, rev 3; full statement 7.6, re-check answers 7.7): the COUNT BATCH IS BUILDABLE NOW
  (4.1 item 1), count-only, off byte-identical, with the A-P0-1/2/3 counter-spec fixes, the B-P0-2 phase rule,
  the B-P0-3 home: column and the RECHECK F2/F3/F4/F5/F6/F7/F8/F9 fixes in the text. The LATE and ALLOC count
  arms' TEXTS now carry the no-resetting writes_peek correction in place (carried corrections, ALLOC/LATE sec 6);
  their CODE joins once the flags=0 injected control witnesses the late population on this driver (U_Lim until
  then, option-(b) fallback named); until an arm's code carries it, it prints `not joined (arm blocked)` and
  `block_count_observer_no_resetting_call` (wired to the real LATE re-ask site) FAILS it. NO behaviour stage is
  approved: heap hooks, substitution, steps 5-8 stay HELD. The substitution's LIVE arm is BLOCKED on the
  preventing mechanism (4a: period UNBUILT, done-ladder an observer + RING-ADDRESS-1, no built owner for the
  period level; smallest buildable path = admit existing writer_n/gate with sign-off + measured cost, or build
  period), the GPU bus probe (4b) and the ROAD ladder (4c).
- Next: the count batch build (the re-check's BUILD WITH CHANGES is answered in 7.7), with an independent review
  of the joined diff + MAX reads before any run (CONDUCTOR step 6). Nothing here is built.

## 7. ANSWERS TO REFUTES A AND B (the closure table: every P0/P1/P2 -> answer -> named FAILING test + must-pass)

### 7.1 WITHDRAWN CLAIMS (marked explicitly, not silently replaced)

1. THE FALSE "DOES NOT RESET BITS" JUSTIFICATION (B-P0-1, the most urgent). Revision 1 consumed
   ALLOC-VERSION-WAIT-DESIGN-1 sec 6's "`watch::writes` watch.rs:1918 reads the journal/kernel, it does not
   reset bits at ask time" and LATE-UPLOAD-RACE-DESIGN-1 sec 6's "the count stage is byte-identical off and on
   (it only counts)". WITHDRAWN: both are FALSE on the uncovered path. kernel_written_in (watch.rs:718) calls
   GetWriteWatch with WRITE_WATCH_FLAG_RESET=1 (:720/:734); writes_with (:1925) falls through to
   kernel_written (:1971) for any range not journal-covered (:1929-1943), so a landed piece outside coverage
   RESETS the write-tracking state at land time. The count arm is NOT a pure observer as written. REPLACED by
   the no-RESETTING writes_peek (2.10, rev 3: tier-1 pure journal + tier-2 flags=0 coalesced walk). The
   correction IS NOW CARRIED into ALLOC sec 6 (:584-585) and LATE sec 6 (:324/:344) in place, marked, with the
   reason and code sites; the block is enforced by `block_count_observer_no_resetting_call` wired to the real
   LATE re-ask site. The arms' code joins once the flags=0 injected control witnesses the late population.
2. THE GARLIC/BAR PRE-DECISION (B-P1-7). Revision 1's "use our BAR pools for 5eb1fc2, which runs well there on
   ours" is WITHDRAWN. "Runs well there" is THEIRS evidence (BAR_POOLS on the contributor's side). Our WC_BAR
   placed WC copies (run 134817: 2972 copies/323 MB, board 2691/2692 correction of the "placed 0" line 2690),
   NOT the 5eb1fc2 reservation, and the R1/R2 size-arm run 144950 showed ~0 gain. REPLACED by pick-by-measurement
   on the combined baseline (3.4, 3.13).
3. THE rpart3 SUBSTITUTION-AS-WORKAROUND JUSTIFICATION (B-P1-2). Revision 1 justified I_Lim with the
   whole-reservation substitution ("it never lets the five pieces exist"). WITHDRAWN as the justification: the
   substitution answers a different question. REPLACED by RING_CARD (the new-buffer move that actually
   implements the refused operation) as the I_Lim evidence; S3 serves sub-ranges of ONE home, not a mixed home;
   separate homes need the relocation AND the finer lookup (3.10, 3.8). The I_Lim CLASS is kept.
4. THE "SETTLE CARD COMPONENT PARTLY OVERLAPS COPY_BACK_WAIT" PREMISE (A lens 5). WITHDRAWN: the relay takes a
   flight only at fence completion (relay_worker :7217, landable :4263) and the fetch runs after the take, so
   for one landing they are SEQUENTIAL. The union rule is unchanged; the concurrent overlap that matters is
   submitter-settle vs relay-landing (2.5).
5. THE OWNERSHIP INVERSION (B-P0-3). Revision 1's table naming OURS the single owner of placement with HIS
   barpool a DUPLICATE is WITHDRAWN: HIS is working+measured, OURS OP-9 is unbuilt and HELD, so neither would
   ship. REPLACED by the incumbent/target/status table with the lowprivate row and the measured-replacement
   rule (3.13).
6. BUILD-ORDER ITEM 6 "(read_unaligned census + desc lever) removes reads" (B-P1-5). WITHDRAWN: the census only
   MEASURES; the read-removal lever is UNPROVEN. REPLACED by "an unproven read-removal lever; neither the census
   nor the 5a count removes a read", step 8 U_Lim until it exists (4.1 item 6, 3.8).
7. "STEP 1 MEASURES THE HOOK/TELL COST" AND "STEP 1 ANSWERS THE FIRST-FILL/REFILL RATE" (A-P1-10). WITHDRAWN:
   the hooks are not built until step 3, and the fill/refill rate needs a per-buffer generation count step 1
   does not produce. MOVED to step 3's check arm (3.3) and step 7's own count (3.7).
8. ASK_FLUSH LISTED AS SIDE-BRANCH-ONLY (A verified-list correction). WITHDRAWN: ASK_FLUSH IS in the baseline
   (watch.rs:1049/1089). The side branch is where it was MEASURED. Corrected in section 1 and 3.5a.

### 7.2 CLOSURE TABLE: REFUTE A (counter validity, blindness, can the controls fail)

| Finding | Answer (section) | Named FAILING test | Must-pass counterpart |
|---|---|---|---|
| A-P0-1 guard cost invisible (bit-state written, 0 faults); RECHECK F2 closed with changes | 2.2 (rev 3): count "reported written without a fault" at watch.rs:4607, EIGHT classes (add viii skip/arming PS_LEFT) + repeat; g.opened (:3225) fault-edge exclusion (disjoint from faults, eviction count printed); faults(all) hooks the TOP of the write-fault branch (:7510-7512, before the store-beside return :7522); tally accumulation OUTSIDE the C::GuardUs span (F3); What::Asked :4663 per reservation; fault tally compiled always | `block_count_guard_written_without_fault`; `block_count_faults_all_includes_store_beside`; `block_count_bit_state_excludes_fault_opened` | `block_count_guard_bit_state_eight_classes`; `block_count_fault_opened_tally`; `block_count_opened_eviction_count_printed` |
| A-P0-2 no per-block copy-up for refreshes | 2.4: all six PREPARING sites; join COPY_CENSUS Batch::update refresh ms/bytes; reconciliation bar to the frame line | `block_count_copies_reconcile_with_frame_line` (parts don't add up or refresh absent) | `block_count_refresh_per_reservation_joins_census` |
| A-P0-3 copy-back wait cannot be per block | 2.3: fetch-granularity rows (block set, per-block bytes, fetch span, merge span); per-block ms DERIVED or absent; rename "fetch span (submit plus wait)"; reconcile to COPY_BACK[0]/WAIT[0] | `block_count_back_wait_not_multiplied` (a two-block fetch doubles the wait or leaves the total unreconciled) | `block_count_back_single_block_fetch_exact`; `block_count_back_reconciles_to_frame_line` |
| A-P1-1 ask population untagged (writes/ask_more/ask_early) | 2.1: thread-local population kind at EVERY caller; lanes per-copy/per-range/per-submission/per-flush/per-reservation/early; untagged lane must read 0 | `block_count_ask_untagged_lane_zero` (a real watch::writes call with no tag is invisible/mis-tagged) | `block_count_ask_population_per_caller` |
| A-P1-2 summed-thread ms vs submitting-thread wall | 2.1: every time column thread-sum or wall(thread); per-thread max; budget compared only to wall on the named thread | `block_count_ask_units_labelled` (a thread-sum compared to a wall budget) | `block_count_per_thread_max_present` |
| A-P1-3 run zeros can mean not-installed | 2.8: installed: line per counter per run; a run lacking installed:yes is VOID; one injected event per counter in the shipped exe; fault tally always compiled | `block_count_installed_line_required` (a counter prints 0 without installed:yes) | `block_count_injected_event_per_counter_in_exe` |
| A-P1-4 BLOCK means four things | 2.1: key chain guard block(64KiB)->protection range->reservation->THEIRS RVA; row key (reservation,class); straddle split by bytes or unmapped lane | `block_count_key_chain_guard_to_reservation` (a straddling guard block double-counted) | `block_count_unmapped_lane` |
| A-P1-5 5eb1fc2 zeros by construction | 2.6: coverage word per counter (tracked/known-clean/not-tracked); not-tracked zero prints n/a never 0; admission on the census | `block_count_not_tracked_prints_na` (a not-tracked zero printed as 0) | `block_count_coverage_word_per_row` |
| A-P1-6 read census misses list.rs/draw.rs, producer reads | 2.6: split shader-heap/ring censuses; instrument list.rs:1660/1995 + slices :863/874/1526/1653/2047, draw.rs:4940/5097/6484/6574; PRODUCER_EXEMPT=1 or producer/consumer columns | `block_count_ring_census_sees_list_reads` (a list.rs ring read uncounted) | `block_count_producer_consumer_split` |
| A-P1-7 census is our code only, not title loads | 2.6: scope sentence; 5eb1fc2 admission needs both halves; title-load half U_Lim until a read-observing mechanism | `block_count_census_scope_our_code_only` (a claim the title's native loads are counted) | `block_count_title_read_half_named_U_Lim` |
| A-P1-8 three must-fails need stage-2 instruments | 2.9/4.1: step 1's commit is the BATCH; must-fails grouped by phase; a step-1-alone commit prints "not joined (switch off)" | `block_count_batch_must_fails_grouped` (a step-1-only commit carries stage-2 tests as stubs) | `block_count_not_joined_switch_off_printed` |
| A-P1-9 overhead below A/B floor; timers inside the span; pieces allocates | 2.8/2.1: per-arm budget; self-cost primary; split-only arm for absolute timings; non-allocating class_of lookup; ON frame line stated inflated | `block_count_no_alloc_in_hot_path` (pieces Vec allocated per ask) | `block_count_split_only_arm_absolute_timings`; `block_count_class_of_no_vec` |
| A-P1-10 three claimed answers not in the spec | 3.2 (MS BAR terms named), 3.3 (tell cost moved to step 3), 3.7 (fill/refill moved to step 7); each "step 1 answers" sentence names its line/column | `block_count_answers_name_their_column` (a claimed answer with no producing line) | `block_count_later_stage_claims_moved` |
| A lens 5 critical-path columns missing | 2.5: join SETTLE-COUNT C5 title-blocked ms + queue growth; gate any prize on them; card/fetch sequential per landing | `block_count_settle_critical_path_columns` absent (a prize claimed without title-blocked ms/queue growth) | `block_count_nonrelay_union_equals_sum` |

### 7.3 CLOSURE TABLE: REFUTE B (attribution, cost, ownership, build order)

| Finding | Answer (section) | Named FAILING test | Must-pass counterpart |
|---|---|---|---|
| B-P0-1 joined LATE arm not byte-identical (resetting re-ask); RECHECK F1 deliverable restored | 2.10 (rev 3): WITHDRAW the false justification (carried into ALLOC sec 6 / LATE sec 6 in place); writes_peek = tier-1 pure journal (consume `asked` :1891, all three paths incl. published F8) + tier-2 NON-RESETTING flags=0 walk coalesced per reservation per frame; late_cpu = flags=0 dirty pages post-capture by the EPOCH COMPARISON (not naive set subtraction, which misses a page written pre- AND post-submit; sees the race); rule relaxed to no-RESETTING; option-(b) re-scope named as U_Lim fallback; arms join once the injected control witnesses it | `late_upload_count_does_not_change_the_next_refresh` (UNCOVERED path, ahead released, not vacuous); `block_count_observer_no_resetting_call` (wired to the real LATE re-ask site) | `writes_peek_sees_post_submit_pre_land_store` (the race witness); `writes_peek_counts_journal_write_before_land`; `writes_peek_uncovered_tally`; `writes_peek_mirrors_published_path`; `late_coalescing_residual_printed` |
| B-P0-2 one ON arm contaminates the numbers | 2.9: phase table, ONE ARM PER PHASE, per-arm self-cost; ask split read from P1 with LATE OFF; nothing claimed about a joined ON frame | `block_count_phase_isolation_ask_split` (the LATE arm on changes the ask census) | `block_count_per_arm_self_cost_printed` |
| B-P0-3 ownership inverts placement, omits lowprivate; RECHECK F4 one-home counter + process tests | 3.13 (table CLOSED, kept): incumbent/target/status; placement incumbent HIS working+measured, target OURS OP-9 HELD; lowprivate row, mutual exclusion + pool-check-first; ownership moves only on a measured replacement. Rev 3 (F4): 2.1 `home:` column (copy-path/lowprivate/pool) from the placement site PRODUCES the one-home count; pool+lowprivate conflict test -> OP-9 BUILD stage gate (MOCK until built); incumbent-not-deleted + moves-on-measured -> MAX-review PROCESS gates (not cargo) | `block_count_one_home_per_reservation` (live); `ownership_lowprivate_pool_mutual_exclusion` (OP-9-stage gate, MOCK in batch, labelled); `ownership_incumbent_not_deleted_before_measured` (PROCESS gate, labelled) | `block_count_home_column_from_placement_site`; `ownership_moves_on_measured_replacement` (process) |
| B-P0-4 build-order item 4 gated on deliverables no stage builds | 4.1: stage 4a preventing mechanism (GX21-FAITHFUL-ORIGIN-1 / done-ladder, design+refute+build), 4b GPU bus probe (own diagnostic arm), 4c ROAD ladder run (S1 output); item 2 S1 description names the ladder run + RelevantDone procedure | `build_order_every_gate_has_a_producing_stage` (a gate with no builder); `build_order_s1_names_ladder_and_relevantdone` (S1 omits the ladder/procedure) | `build_order_preventing_mechanism_has_owner`; `build_order_bus_probe_own_arm` |
| B-P1-1 one baseline is crosswalk + labels, comparison undefined | 2.6: run-card subsection (freeze both, obtain his run card, OFF/ON ABBA on ONE combined tree at his spot and ours, matched draws, deltas only, base+len primary join, COMPARABLE/NOT COMPARABLE marks) | `crosswalk_rows_marked_comparable` (differing switch sets summed/ranked); `run_card_five_fields_present` (reproduction without the run card) | `crosswalk_base_len_primary_join`; `pool_delta_reproduced_not_absolute` |
| B-P1-2 rpart3 I_Lim cites wrong implementation; S3 mixed home | 3.10/3.8: cite RING_CARD new-buffer move; S3 serves sub-ranges of ONE home; separate homes need relocation AND lookup; H_Lim decider kept | `rpart3_ilim_cites_ring_card_move` (justification cites the substitution as the refused op) | `s3_serves_subranges_of_one_home` |
| B-P1-3 pieces allocates Vec + read lock every call | 2.1/2.8: non-allocating class_of(addr) single-record lookup + thread-local cache; pieces kept for copy paths; per-call cost honestly "a read-locked range query (cached)" | `block_count_class_of_no_vec` (the count path allocates) | `block_count_read_locked_range_query` |
| B-P1-4 MS BAR guard+compare terms have no timed instrument; RECHECK F3 self-cost | 2.2/3.2 (rev 3): VEH handler us + guard() span us per reservation (C::GuardUs); compare ms from S1 POOL_COUNT; bar joined in one run (P1+P6). F3: tally accumulation OUTSIDE the C::GuardUs span; in-span self-cost measured per site and SUBTRACTED; asking term uses the GetWriteWatch-only KERNEL_ASKS clock (:731-743); bar on the NET (share - in-span self-cost) > 1.5 ms | `ms_bar_guard_compare_zero_no_go`; `ms_bar_net_of_self_cost`; `block_count_guard_tally_outside_guardus_span` | `ms_bar_terms_named_per_line` (names clock + subtracted self-cost); `block_count_self_cost_per_site_subtracted` |
| B-P1-5 descriptor residual no ms ceiling; build order implies census removes reads | 3.9: time the SAME_ENTRIES scan itself (ns inside the scan); 4.1 item 6 replaced with "an unproven read-removal lever", step 8 U_Lim | `desc_residual_scan_timed_not_inferred` (ceiling is an op count only); `build_order_step8_read_removal_unproven` absent | `desc_residual_ms_ceiling_measured` |
| B-P1-6 340 heap hooks are THEIRS, missing from exchange | 3.3/3.12: hooks marked THEIRS (build-up4526 up/4526 + ref wt_native); exchange row added; owner OURS as integration, ported not ours; exact-byte window authority | `heap_hooks_provenance_theirs` (exchange omits the row or marks them OURS) | `heap_hooks_exact_byte_window_authority` |
| B-P1-7 garlic/BAR pre-decided on THEIRS evidence | 3.4/3.13: pick by measurement on the combined baseline; WC_BAR placed nothing for 5eb1fc2 (134817 placements were WC copies, board correction); "runs well" is THEIRS | `garlic_bar_pick_by_measurement` (the row pre-picks ours) | `wc_bar_5eb1fc2_placement_counted` |
| B-P1-8 quiet blocked on AllocRecord | 3.7/3.13: status "blocked on AllocRecord v1 (order 1), not before V1 lands"; HIS quiet is evidence; our quiet target because the generation key is ours | `quiet_status_blocked_on_allocrecord` (quiet reads as a ready option) | `quiet_generation_key_ours` |
| B-P1-9 one launch does not cover S2 gates; build/run time unstated | 4.3/2.9: three to four launches (shop count, road ladder, GPU bus probe, canary/epoch); per-phase durations + stop lines; build time six integrations stated | `launch_count_honest_three_to_four` (one launch claimed to cover S2) | `phase_durations_and_stop_lines` |
| B-P1-10 road made co-equal fps bar before noise floor | 4.2/3.13: road is a HARD PICTURE bar; optional fps point only after a road A/A; rows marked fps-resolved (shop) vs picture-only (road) | `road_fps_bar_needs_noise_floor` (road co-equal fps bar before A/A) | `road_hard_picture_bar_both_goals` |
| B-P2-1 canary arm placement | 2.7/2.9: canary in its own phase P5, own cost row (ms + snapshot bytes), not the +/-0.5 ms block-count arm | `canary_phase_own_cost_row` (canary cost folded into the block-count budget) | `canary_counts_reported_when_arm_on` |
| B-P2-2 read_desc OFF path identity | 2.6: cfg/const-generic compiles to the same expression, proven by disassembly or baseline A/B | `read_desc_off_path_identical` (the OFF wrapper changes the load expression/timing) | `read_desc_on_counts_identical_read` |
| B-P2-3 refinement targets vague; placering.rs not in baseline | 4.4: placering.rs cited SIDE-BRANCH (baseline placement module placeonion.rs); high-address/quiet/reader-fetch rows owe a candidate function name + spec formula | `refinement_proposed_rows_concrete` (a proposed row with no function name/spec shape) | `refinement_admitted_rows_concrete` |
| B-P2-4 per-block row key ambiguous | 2.1/2.6: key (reservation base, class) + per-reservation total; base+len primary crosswalk join, RVA capture fallback | `block_count_row_key_reservation_class` (5eb1fc2 printed as several rows under one name) | `block_count_per_reservation_total` |
| B-P2-5 ASK_FLUSH release-exclusion conflict | 3.5a: note the exp3 release classified ASK_FLUSH a zero-copy dependency and excluded it; the decoupling work makes the hand-off true | `ask_flush_release_conflict_noted` (the hand-off claimed without the decoupling) | `ask_flush_decoupled_standalone` |
| B-P2-6 L0 dirty-run called a duplicate of our merge | 3.11/3.13: different mechanisms (his replaces copy-up with a card-side dirty-run copy, keeps asking; ours merges the landing); not a duplicate | `l0_dirty_run_not_duplicate` (the row consolidates his measured neutral route away) | `l0_dirty_run_different_mechanism` |

### 7.4 CITATION DRIFTS FOUND AND CORRECTED (re-verified at 8c2ad1e)

- guard() bit-state: watch.rs:4602 (known) / :4607 (written.extend), not :4601/:4606 (refute A off by one);
  GUARD-WRITTEN-1's :4585/:4590 are build-cpuonly-count (cbfbd7d06) lines. What::Asked :4663 (cfg :4662).
- ASK_FLUSH IS in the baseline: launch_var watch.rs:1049, ask_by_res :1089, ON :1068-1072 (revision 1 wrongly
  listed it side-branch-only at :1042).
- answer_ahead fn watch.rs:353 (refute B cited :930, a comment inside ask_ahead). writes_with coverage
  :1929-1943; Asking::hold :1967; kernel fall-through :1971.
- TITLE_TOP_BITS=37 xmem.rs:117 (revision 1 cited :113).
- Records struct memclass.rs:111-115, RECORDS :117-118 (refute A cited :113-119).
- settle copying clock host.rs:11305 (revision 1 cited :11303); card wait :11263-11279.
- relay_card_back fn :10102, waiting start :10340 (the span includes the fetch submit); card_back fn :10701,
  waiting :10760.
- Batch::update fn host.rs:15406, shadow.update :15410, PREPARING :15421-15422; REFRESH_SPLIT diagnostics
  :15413-15417.
- list.epoch uniqueness comment host.rs:2135-2137, field :2138 (revision 1 cited :2134-2136).
- stale_runs write>taken shadow.rs:162 (GUARD-WRITTEN-1 cited :161).
- list.rs raw reads: read_unaligned :1660/:1995; from_raw_parts title-pointer slices :863/:874/:1526/:1653/:2047.
  draw.rs read_unaligned :4940/:5097 PLUS :6484/:6574 (added beyond refute A's list).
- placering.rs NOT in build-l5-pb14 (B-P2-3 confirmed); it is a RING-ROUTE side-branch file. The baseline
  placement module is placeonion.rs (placed_for :386, requirement :398-400).
- build-up4526 branch = up/4526 (B-P1-6 confirmed, an upstream fork, not our line).
- WC_BAR run 134817 placed 2972 copies/323 MB (board 2691/2692 CORRECTION of the "placed 0" line 2690), NOT 0;
  the placements were WC copies, not the 5eb1fc2 reservation. B-P1-7's "placed nothing" is corrected to "placed
  nothing FOR 5eb1fc2"; the substance (no measured 5eb1fc2 placement on ours, the evidence THEIRS) holds.
- guard TIME instruments exist (diagnostics, process-wide): ASKS[7] guard-lock ns watch.rs:3036, ASKS[8]
  protection-change ns :4886/:5226/:5303/:6463, copystat C::GuardUs/WatchUs :1984-1988, C::GuardFaults :7636.
- faultbook.rs is `#![cfg(feature = "diagnostics")]` (:9), the whole module; the fault tally for the count arm
  is compiled always (2.2), faultbook stays the diagnostics file.

### 7.5 WHAT BOTH REFUTES COULD NOT BREAK (kept intact)

- The count-first order and the fix-arm gate (build order items 1-2 before behaviour stages; the late-write fix
  arms before any perf fix that adds a late-write path; independent review + MAX reads before any run).
- The 2.5 overlap resolution: union once, never the sum; the relay/non-relay asymmetry and the frame-line
  copy-back decomposition (verified line by line). The card/fetch sequential premise is corrected (7.1.4), the
  union rule is kept.
- The builder-hook withdrawal with the 0.66 ms ceiling, the 4.8% new population, the three memos and the
  per-list slot lifetimes; the re-scope to a count-first SAME_ENTRIES measurement.
- The rpart3 I_Lim CLASS (only its justification corrected, 7.1.3).
- The high-address route as a NEW target with its own spec/refinement/mutants/both-witnesses, l0_span_allowed
  kept intact.
- The picture-plus-mechanism pairing and "a clean picture is not a pass" (the heap-hook stage's written plan is
  owed, 3.3).
- PB-13 the only H_Lim; every other limit I_Lim/U_Lim; no impossibility claim.
- The frame-line copy-back decomposition and relay/non-relay asymmetry; the canary window correction; the
  raw-read census blindness; the count-only posture; the 35->25 provenance label (THEIRS, beach, not transferable).

### 7.6 BUILDABILITY STATEMENT (plain)

REVISION 3. The COUNT BATCH IS BUILDABLE NOW (4.1 item 1): count-only, default off, byte-identical, with the
A-P0-1 (guard bit-state, now EIGHT classes + the g.opened fault-edge exclusion + the top-of-handler faults(all)
hook, F2), A-P0-2 (refresh copy-up join), A-P0-3 (fetch-granularity copy-back, DERIVED basis named, F6),
B-P0-2 (phase rule, one arm per phase, P1 per-piece timers OFF, F7), B-P0-3 (the home: column produces the
one-home count, F4) fixes and the F3 self-cost subtraction (the MS BAR on the NET) in the text. The F5/F8/F9
text fixes (fetch-span rename propagated, the peek mirrors the published path, the reservation cache keyed by
GENERATION) are in. The LATE and ALLOC count arms' texts NOW CARRY the no-resetting writes_peek correction in
place (ALLOC sec 6, LATE sec 6, carried corrections marked); they JOIN the batch once the flags=0 injected
control `writes_peek_sees_post_submit_pre_land_store` witnesses the late population on this driver (U_Lim until
then; if it FAILS, the named option-(b) re-scope applies). Until an arm's CODE carries the no-resetting peek it
prints `not joined (arm blocked: resetting ask)` and `block_count_observer_no_resetting_call` (wired to the real
LATE re-ask site) FAILS it. NO behaviour stage is approved: heap hooks (3), substitution (4), steps 5-8 stay
HELD per the port verdict and their gates. The substitution's LIVE arm is BLOCKED on the preventing mechanism
(4a: the GX21 `period` level is UNBUILT, throttle.rs:1272; the done-ladder is an OBSERVER with the RING-ADDRESS-1
blocker; so 4a has NO BUILT OWNER for the period level. The smallest buildable path is admitting an existing
built level `writer_n`/`gate` with pacing sign-off + a measured cost A/B, or building the period level), the GPU
bus probe (4b) and the ROAD ladder run (4c, ROAD-TEST-KIT-1 exists). The ownership table no longer inverts
placement: HIS host pool is the incumbent, OURS OP-9 the held target, ownership moves only on a measured
replacement; lowprivate is the incumbent home for the same reservation with mutual exclusion and pool-check-first;
the two ownership closure tests are labelled process/mock gates (F4), not live cargo tests. PB-13 the only H_Lim;
every other limit I_Lim/U_Lim; no impossibility. Nothing here is built; the next step is the count batch build
(the re-check's BUILD WITH CHANGES is answered in 7.7), with an independent review of the joined diff + MAX reads
before any run (CONDUCTOR step 6).

### 7.7 ANSWERS TO THE RE-CHECK (STEP1-RECHECK-1, revision 3; each item -> fix -> named test)

The re-check returned BUILD WITH CHANGES (count batch only). Its seven P0 closures were ruled real in direction;
four CLOSED (A-P0-2, A-P0-3, B-P0-2, B-P0-4) are KEPT intact. Two were CLOSED WITH CHANGES (A-P0-1, B-P0-3) and
one CLOSED FOR THE HAZARD / DELIVERABLE INCOMPLETE (B-P0-1); those plus the new P1s (F3, F4) and P2s (F5-F9) are
answered below with TARGETED edits, not a redesign. Everything the re-check COULD NOT BREAK is kept: the peek's
implementability and purity (asked :1891, epochs_start :146 idempotent), the phase isolation from journal
contamination, the fetch-span-includes-submit code fact (host.rs:10340-10405, settle :11306-11330), the ownership
table correction, the gate owners, PB-13 the only H_Lim.

| Re-check item | Fix (section) | Named FAILING test | Must-pass counterpart |
|---|---|---|---|
| F2 / A-P0-1 guard classes not exhaustive + double-count fault-opened + faults(all) hook | 2.2: EIGHT classes (add viii skip/arming PS_LEFT :4603-4605/:4627); g.opened (:3225) fault-edge exclusion subtracts fault-opened blocks from the bit-state tally, class vi excludes resting-after-fault; eviction count printed (opened bounded 8192, :3262-3267); faults(all) hooks the TOP of the write-fault branch (:7510-7512, before the store-beside return :7522) | `block_count_faults_all_includes_store_beside`; `block_count_bit_state_excludes_fault_opened` | `block_count_guard_bit_state_eight_classes` (incl. the arming lane); `block_count_fault_opened_tally`; `block_count_opened_eviction_count_printed` |
| F1 / B-P0-1 peek blind to the post-submit pre-land race; rule stricter than its test | 2.10: option (a) CHOSEN, no-RESETTING flags=0 walk coalesced per reservation per frame, late_cpu = flags=0 dirty pages post-capture by the EPOCH COMPARISON (not naive set subtraction, which misses a page written pre- AND post-submit); consume `asked` :1891; rule relaxed to no-RESETTING (aligns with the test); option (b) re-scope named as the U_Lim fallback; positive control injects the ACTUAL race; byte-identity must-fail on the UNCOVERED path | `late_upload_count_does_not_change_the_next_refresh` (ahead RELEASED, not vacuous); `block_count_observer_no_resetting_call` (wired to the real land_card/card_merge_relay/card_merge re-ask site); `writes_peek_late_cpu_epoch_not_set_subtraction` | `writes_peek_sees_post_submit_pre_land_store` (the race witness, U_Lim until it fires); `writes_peek_counts_journal_write_before_land`; `writes_peek_uncovered_tally`; `writes_peek_mirrors_published_path`; `late_coalescing_residual_printed` |
| F4 / B-P0-3 one-home counter missing + two process/mock tests mislabelled | 2.1: `home:` column (copy-path/lowprivate/pool) read from the placement decision site (shadow.rs:10691/10698); 3.13: pool+lowprivate conflict test assigned to the OP-9 BUILD stage (mock until built); incumbent-not-deleted + moves-on-measured labelled MAX-review PROCESS gates | `block_count_one_home_per_reservation` (live, copy-path/lowprivate); `ownership_lowprivate_pool_mutual_exclusion` (OP-9-stage gate, MOCK in the batch, labelled) | `block_count_home_column_from_placement_site`; `ownership_moves_on_measured_replacement` (process, MAX review) |
| F3 self-cost printed not subtracted; guard tally inside the C::GuardUs span | 2.2/2.8/3.2: tally ACCUMULATION moved OUTSIDE the :1979-1988 span (guard() returns class tags, writes_with accumulates after :1988); in-span classification cost measured per site and SUBTRACTED; asking term uses the GetWriteWatch-only KERNEL_ASKS clock (:731-743) or subtracts the census-note self-cost; MS BAR on the NET | `block_count_ms_bar_net_of_self_cost`; `ms_bar_net_of_self_cost`; `block_count_guard_tally_outside_guardus_span` | `block_count_self_cost_per_site_subtracted`; `ms_bar_terms_named_per_line` (names clock + subtracted self-cost) |
| F5 fetch-span rename not propagated to 2.5 | 2.3/2.5: "fetch span (submit plus wait)" and "moving = total - fetch span" everywhere COPY_BACK_WAIT is described (2.5 :565/:579, 2.3 :488) | (label lint, part of `block_count_back_split_wait_vs_move`) | `block_count_back_reconciles_to_frame_line` |
| F6 DERIVED apportionment basis unnamed | 2.3: basis = SCANNED bytes (the fetch spans all pieces scanned), a PROXY not causal, residual zero by construction printed for rounding | `block_count_derived_basis_scanned_named` | `block_count_back_single_block_fetch_exact` |
| F7 P1 per-piece timer state unnamed | 2.9: P1 per-piece block timers OFF (fetch rows from the existing waiting/copying clocks only, P1 is split-only for copy-back); P2 is the split-only arm that may turn them on; P5 OFF | (phase-table lint) | `block_count_split_only_arm_absolute_timings` |
| F8 peek misses the published journal path | 2.10: the peek mirrors ALL THREE journal paths (ahead, owned, guarded && published :1937); published (:2989) is a pure bit read, so the peek calls it and returns journal_now | `writes_peek_mirrors_published_path` | `writes_peek_counts_journal_write_before_land` |
| F9 reservation cache returns a stale class | 2.1: cache keyed by (base, len, class, GENERATION-snapshot); re-query when memclass GENERATION (:122, bumps :176/:216/:229) differs | `block_count_reservation_cache_invalidates_on_class_change` | `block_count_cache_generation_keyed` |
| F-prop withdrawal not propagated to the owners; block not code-enforced | ALLOC sec 6 (:584-585) and LATE sec 6 (:324 method, :344 byte-identity/overhead) carry marked CARRIED CORRECTIONS in place with the reason + code sites; `block_count_observer_no_resetting_call` wired to the REAL LATE re-ask site (not a mock) | `block_count_observer_no_resetting_call` (drives land_card/card_merge_relay/card_merge, a resetting call FAILS) | the owners' texts no longer assert the false does-not-reset claim |
| 4a no built owner (period UNBUILT, done-ladder an observer + RING-ADDRESS-1) | 4.1 stage 4a / 5 / 7.6: recorded honestly (throttle.rs:1272 has no period; done-ladder observes, RING-ADDRESS-1 blocks its reading; ROAD-TEST-KIT-1 exists); substitution live arm STAYS BLOCKED; smallest buildable preventing mechanism named (admit existing `writer_n`/`gate` with sign-off + measured cost, or build the period level) | `build_order_every_gate_has_a_producing_stage` (4a names a buildable path, not a gate with no builder) | `build_order_preventing_mechanism_has_owner` |

KEPT CLOSED (the re-check could not break them, unchanged): A-P0-2 (refresh copy-up six PREPARING sites +
COPY_CENSUS join + reconciliation bar, 2.4), A-P0-3 (fetch-granularity copy-back + DERIVED-or-absent +
reconcile, 2.3), B-P0-2 (phase table one arm per phase, journal isolation, 2.9), B-P0-4 (every gate has a
producing stage, 4.1). KEPT could-not-break: the peek's implementability/purity, the phase isolation, the
fetch-span-includes-submit code fact, the ownership table correction, the gate owners, PB-13 the only H_Lim.

BUILDABILITY (plain, revision 3): the COUNT BATCH is BUILDABLE NOW with the F2/F3/F4/F5/F6/F7/F8/F9 fixes in
the text. The LATE/ALLOC arms' TEXTS carry the correction (done in place); their CODE joins once the flags=0
injected control witnesses the late population (U_Lim until then, option-(b) fallback named). The substitution
LIVE arm stays BLOCKED (4a has no built owner for the period level; 4b/4c unrun). NO behaviour stage is approved.
What remains UNKNOWN is section 5 (the flags=0 concurrent-store witness on this driver, the coalescing-window
residual rate, the 4a preventing-mechanism cost/sign-off, the crosswalk/run card, the pool MS BAR share, the
pieces 3/4 bus cost, the removable wait fraction, the road A/A noise floor). Nothing here is built.