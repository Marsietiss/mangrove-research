# DSTORAGE-CENSUS-REFUTE-A: independent refute of DSTORAGE-CENSUS-1, lens CONTRACT + DATA

Review sub-agent (T3 thread 8e462611), 2026-12-03 ~17:57 PC clock. Read-only: no cargo, no game, no commit, no exe.
I did not write the design and was not told its author's hope. Code read in `build-cbcount` (max/cbcount eb03fef6e);
every line below re-checked there (the graph is a snapshot of another commit). Kit GDKX 10.0.26100.9661, read through
the project's kit-derived contracts (`docs/contracts/DS.md` 27 axioms, `WT.md`, `LD.md`, `MEM.md`, own words, never quoted).
Labels: KIT / MEASURED / CODE / EXA / GUESS / SILENT. Limitation classes H_Lim / I_Lim / U_Lim (default I_Lim/U_Lim).

Sources used: graphify-code (`explain dstorage.rs::execute`, callers/callees, then worktree bodies); contracts DS/WT/LD/MEM;
code `dstorage.rs` (execute 2040, into_destination 2350, work 987, count 1042, start_in 1091, finish 1123),
`memclass.rs` (pieces 273, read_census 725, read_census_pieces 745, read_census_exempt 735),
`readcensus.rs` (record 256, asked 396, asked_consumers 406, census_answer 425, Kind 76),
`frame.rs` (before_present 504), `texture.rs` (fill_plane 1063, Staging::detile 1812, refresh Kind::Refresh 1416/record 1668),
`probe.rs` (on_fault 97) and `probe/class.rs` (arm_all 386, arm_unguarded 408, forget_stale 368), `watch.rs` (kernel_writing 7060).
Notes: STREAM-HITCH-1, MAX-STREAM-1, RING-PUTBACK-1, COPYBACK-COUNT-REVIEW (board tail). Exa NOT used (MCP down; the design's
PC codec/licensing facts stay EXA-class, not re-verified). The other lens (cost/evidence/tests-can-fail) is not mine.

## VERDICT

- **S0 census (C1-C6 minus C3c): BUILD WITH CHANGES.** The count is fundamentally sound and non-perturbing when off, but
  two P0s must be answered in the text before build, or the eligibility gate is a broken observer (the dangerous
  "zero = safe to enable" case, CONDUCTOR reachability/vacuous-zero). No H_Lim anywhere; all findings I_Lim/U_Lim.
- **C3c READPROBE arm: DO NOT BUILD as written** (P0-2). Redesign to the by-class probe + coverage reporting; its own arm,
  deferred behind the C3a/b gate, so it does not block the S0 count run.
- **S1/S2: not yet.** Gate on the CORRECTED C6 eligible share + C1 causal value (Coz) + C5 (hitches elsewhere?). S2 risks below.

## P0 (must answer in text before build)

### P0-1 (DATA, vacuous eligibility gate): C3b/C6 "our-reader-clean" must use the ALL-KINDS census query, per piece INCLUDING GPU_RO

The design says C3b "reuses READ-CENSUS" / "readcensus marks" and C6 gates on "our-reader-clean", but never names the query.
The two existing placement-gate APIs it would naturally reuse are blind to exactly the reads that disqualify GPU delivery:

- `memclass::read_census_pieces` (memclass.rs:745-761) **skips the read check entirely for GPU_RO pieces** (`if class == GPU_RO
  { continue; }`, :751). It answers "may a copy be PLACED here" (no conforming title STORES on GPU_RO, MEM-A29/LD-A12),
  NOT "does our code READ it". A GPU_RO destination our detile reads every frame returns `Clear`.
- `readcensus::asked_consumers` / `census_read_consumers` (readcensus.rs:406-423, mask = CONSUMER only) and
  `memclass::read_census_exempt` (:735) **exempt PRODUCER kinds** (Refresh/Send/Compare/Land/CopyRun, readcensus.rs:76-98).
  Our texture refresh detile is `Kind::Refresh`: texture.rs:1416 `with_kind(Kind::Refresh)`, :1668 `record(self.memory, size)`
  where `self.memory` IS the DS destination. So the exempt answer reads `Clear` on a destination our path CPU-reads each frame.

Sequence: a GPU_RO texture destination is refreshed (detiled) each frame -> readcensus marks its pages Refresh -> if C6 uses
`read_census_pieces` or `asked_consumers`, our-reader-clean = true -> `eligible_bytes` counts it -> the gate says "most bytes
eligible, our path does not read them" -> S1 converter + S2 GPU delivery built -> S2 skips the CPU detile the texture path
actually needs (the detile IS the layout conversion the GPU samples, LD-A23/TX-A1) -> stale/garbage textures. The low refusal
share is a broken observer, not absence of reads.

Smallest fix: C3b/C6 compute our-reader-clean = (`readcensus::census_read(piece) == Clear`) for EVERY piece including GPU_RO
(all-kinds mask u8::MAX, readcensus.rs:415-417); never `read_census_pieces` / `asked_consumers` / `read_census_exempt`. Add a
refusal bucket `our_reader_read` (our code reads it) distinct from `title_read_unknown`.
Must-fail test: land a DS write into a GPU_RO texture destination, refresh it (Kind::Refresh record on its pages), assert C6
our-reader-clean = false / bucket `our_reader_read`; a build using the piece-gated or exempt answer returns clean -> FAILS.
Positive control: the same destination with no refresh read -> clean. Reachability: the refresh must run on the default
texture path (texture.rs:1416/1668), not a test-only seam.

### P0-2 (DATA + contract, READPROBE not safe as written): "reuse the guard machinery in read-fault mode" is underspecified; the obvious reuse clears write-guards and is blind on reused/page-array GPU_RO destinations

- `probe.rs::on_fault` (probe.rs:116-122) restores **PAGE_READWRITE unconditionally**, not the original protection, and does
  not check the write guard. Arming NOACCESS on a page the write guard holds and then faulting clears the guard -> later title
  writes untracked -> lost write / stale texture (WT-A19, MEM-7, RING-PUTBACK class). `probe.rs` also watches ONE copy of a
  wanted length (`VICTORY_READER_PROBE_LEN`, AT[0]/AT[1]), not a 1% sample of many DS destinations.
- The safe existing machinery is the **by-class probe** (`probe/class.rs`, `VICTORY_READER_PROBE_CLASS=wc,gpu_ro`):
  `arm_all` only arms `MEM_COMMIT && PAGE_READWRITE` (:398), `arm_unguarded` skips write-guarded 64 KiB blocks
  (`!watch::guards_any(block,1)`, :413), `forget_stale` disarms opened pages (:368). BUT it is class-run-based on a 1 s loop,
  not per-request post-completion, and:
  - default `VICTORY_READER_PROBE_MIN = 0x10000` (64 KiB, :339): DS destinations shorter than 64 KiB are never armed;
  - default skips physical views (`VICTORY_READER_PROBE_VIEWS=1` needed, :340/doc:15): page-array DS destinations
    (PAGE_DESTINATION, the common streaming form) are not armed by default;
  - `kernel_writing` (watch.rs:7060, `open` :7073) opens (RW) the destination on every new request into a reused buffer
    (`requests_through_reused_buffers_give_the_same_bytes`) -> `forget_stale` disarms -> armed duty cycle collapses for hot
    destinations.

Sequence: READPROBE arms a GPU_RO DS destination; the title's streaming thread reuses the buffer for the next request;
`kernel_writing` opens it RW; the probe disarms; the title's CPU read of the decoded buffer happens in the RW gap -> no fault
-> "0 title reads" -> C3c pass -> S2 GPU-only delivery -> the title CPU reads stale host bytes (GPU delivered to card/staging
only, LD-A1 one copy). Vacuous pass.

Smallest fix: C3c is its own arm, DO NOT BUILD as written. Redesign to reuse the by-class probe
(`VICTORY_READER_PROBE_CLASS=gpu_ro`, `VIEWS=1`, `MIN` lowered) OR a bounded post-completion sampler that:
(a) never arms a write-guarded block (`guards_any` check); (b) restores the ORIGINAL protection, not blanket RW;
(c) joins fault addresses to the C6 DS destination ledger and filters to TITLE reads (module = title image, write=false;
`probe.rs` already classifies by module/read-write, :144/:186); (d) reports armed coverage: pages_armed/pages_landed,
armed-ms/window-ms, and the share of DS destination bytes never armed (min-length / physical-view / guarded / reopened) as
NO-OBSERVATION. Pass criterion rewritten: "0 title read faults ON ARMED pages, coverage X% of eligible bytes; un-armed share =
`title_read_unknown`", never "0 title reads -> GPU-only safe".
Must-fail / positive control: a deliberate CPU read of an armed GPU_RO DS destination registers a title read fault (proves the
probe observes); a build whose arming never covers the destination reports coverage 0 = no-observation and FAILS if it reports
pass. Reachability: the probe must arm a real GPU_RO DS destination on the default landing path; establish that GPU_RO DS
destinations are host PAGE_READWRITE unguarded (armable) in the shipping config (not measured here).
Label: "title never CPU-reads" without perturbation = U_Lim (design correct); the probe = I_Lim. No H_Lim.

## P1

- **P1-1 (reachability, co-switches):** C3b/C6 are vacuous unless the live census is ON. `readcensus::asked` returns None when
  `VICTORY_READ_CENSUS=0` (readcensus.rs:396-401); `memclass::read_census` then falls back to the learned file (empty in a fresh
  run) + CENSUS_CLEAN (empty) -> Blind for every destination. The design names only `VICTORY_DSTORAGE_CENSUS`. Fix: the count
  run pins `VICTORY_READ_CENSUS=1`, `VICTORY_READER_CLASS=1`, `VICTORY_CENSUS_PRODUCER_EXEMPT=0`, `VICTORY_CENSUS_PIECE_GATE=0`
  (the last two else blind, P0-1); C3b reports the blind share; positive control that a known refreshed GPU_RO texture
  destination reads Read in the shipping config.
- **P1-2 (DATA, missing refusal bucket):** C6's buckets (cpu_read_by_us, title_read_unknown, layout_unknown,
  codec_unconvertible, dest_cpu_only) have NO `our_reader_blind`. `census_read` returns Blind for uncovered ranges
  (coverage required for Clear, readcensus.rs:425-452; a reservation predating the census is uncovered). Blind must not fold
  into eligible nor into cpu_read_by_us. Fix: add `our_reader_blind`; eligible requires `census_read == Clear` specifically
  (Read -> our_reader_read, Blind -> our_reader_blind). Must-fail: an uncovered destination counts our_reader_blind.
- **P1-3 (lock order / call sites, the COPYBACK-COUNT class):** the census ledger lock must be a LEAF and every hook must
  compute its class/layout/readcensus answers BEFORE taking it. `landed` calls `memclass::pieces` (RECORDS.read) and
  readcensus (READ/COVER); `bind_covered` (submit/recording thread, under descriptor locks) calls `resource::texture_layout`.
  Holding the ledger across those calls inverts the order (ledger > RECORDS/descriptor, while `title_memory_protection` holds
  RECORDS > readcensus and submit holds descriptor > ledger) -> deadlock or blocking on the submit path
  (COPYBACK-COUNT-REVIEW P0/P1 class). Fix: specify call sites (`landed`/`decoded` in work() after execute, AFTER
  into_destination drops the writing guard / page_window, dstorage.rs:2364/2417; `bind_covered` compute-then-insert); the
  ledger lock never wraps a memclass/readcensus/resource/descriptor call. Must-fail: drive bind_covered on the real submit
  path holding the descriptor lock and landed on the real worker path; assert no deadlock, no blocking lock under the ledger.
- **P1-4 (DATA, per-frame vs per-window accumulators):** C1 has "a global per-codec atomic for the window"; C5 "reads C1/C2
  per-frame accumulators (swap at tick)". If the frame tick swaps the SAME atomic the 5 s window sums, the window line loses
  every frame's decode ms/bytes -> C1/C2 5 s figures vacuous. Fix: separate per-frame atomics (swapped at frame_tick) from
  per-window atomics (swapped at 5 s close); thread-locals summed at window close only. Must-fail: a 5 s window of N frames
  reports decode_ms = sum of all frames, not the last frame's.
- **P1-5 (contract map accuracy, DS-A17):** the DS-A17 row claims census work is "not in the title's enqueue/submit calls".
  But C1 contention (a) hooks the lock-WAIT path of PHYSICAL/guards ("a waiter reads it and charges its wait ms to
  held_by_ds"), and the title's `XMemMapPhysicalPages` mapping calls run on the TITLE's calling thread inside its submit
  (MAX-STREAM-1 step 1b; STREAM-HITCH-1: the mapping-lock wait is the title's streaming thread). So the waiter-side tag read
  DOES execute on the title's calling thread. Cheap (atomic load) but a title-visible perturbation when on. Fix: correct the
  row to "worker threads, before_present, and the lock-wait path the title's mapping calls take (atomic load only); on-cost
  counted, ms not creditable"; label held_by_ds (a) a PROXY (P2-1), not MEASURED.

## P2

- **P2-1 (DATA quality, owner tag):** the per-lock `owner_is_ds_worker` atomic set at DS destination entry is not described as
  CLEARED at release, and multiple DS workers race on one tag. A waiter charging from a stale tag misattributes. Label (a)
  proxy/GUESS like (b); specify set-at-acquire/clear-at-release under the lock, or accept it as an upper-bound proxy.
- **P2-2 (DATA quality, frame_ms proxy):** frame_ms = Instant between before_present ticks; before_present can be called for a
  present that does not flip (movie catch-up, frame.rs:498-503). The inter-tick interval is the present-call interval, a proxy
  for the title's frame time. Label it; the spike threshold operates on this proxy. Fine for correlation, not a frame-time measure.
- **P2-3 (DATA, DS memory-source reads blind):** dstorage's own `read_into` MEMORY_SOURCE path (dstorage.rs:2299-2302) copies
  from the title source but does NOT call `readcensus::record` (entry points are host::read_into, copy_mapped, texture
  refresh). A GPU-delivered destination later used as a memory source is CPU-read by us invisibly -> our-reader-clean stays
  true. The title's queues are file-sourced (MAX-STREAM-1: 17), so memory-source may be rare; C3b must hook it or report that
  population unknown. Must-fail if a memory-source read of a destination counts clean without observation.
- **P2-4 (run config / boost plumbing):** C1(b) decode_ms_boosted needs the worker's boost state (work() local `boosted`,
  dstorage.rs:989-1012) plumbed to the decode timer; boost fires only with `DSTORAGE_PRIORITY=below` + `BOOST_MS>0`. The count
  run must pin those to the launcher values (below / 16) or decode_ms_boosted is vacuously 0. Specify the plumbing and pin it.

## What I tried and could NOT break

- **frame_tick reachability (the brief's flag):** before_present (frame.rs:504) runs every present; `stream_trace::presented`
  is already FIRST (:506-508), before the FLIP_HOLD early return (:512-514, `if !on || FLIPPED.swap(false) { return; }`).
  Placing frame_tick alongside it fires regardless of FLIP_HOLD. The design's "place the tick FIRST" claim holds. Off = one
  OnceLock look; on = atomics + ring write before the unchanged flip sleep. No title-visible byte/order change.
- **in-flight gauge balance:** every `start_in` pop (dstorage.rs:1105) reaches `finish` (:1123) via work() (:1031) with no
  early return between; execute failure still finishes; `close_lane` drops only UNSTARTED (never popped) and waits for
  running. Increment-at-pop / decrement-at-finish balances; no leak found. (Add a gauge-returns-to-0 must-fail control anyway.)
- **no count-path self-deadlock:** unlike COPYBACK-COUNT (cbcount_whole blocking on self.copied held by copy_stale on the same
  thread), the census hooks at execute end / before_present / bind do not re-take a lock the calling thread already holds,
  PROVIDED P1-3's compute-before-leaf-lock discipline. `memclass::pieces` takes RECORDS.read (not PHYSICAL, not the scheduler
  lock); at execute end no lock is held. I could not construct a same-thread re-entrancy deadlock for the count path as designed.
- **C1/C2/C4 site accuracy:** decode sites 2077/2084/2087 (2084/2087 run INSIDE the into_destination closure, under the
  writing guard / page_window, so the decode timer adds ~100 ns to a lock hold the title's mapping calls wait on: bounded,
  counted, not a deadlock); count bcpack whole-request elapsed 1047-1050 (confirms C1's pure-decode timer is genuinely
  missing); Staging::detile timer 1812-1819; fill_plane detile 1084 unwrapped (confirms C4's addition); refresh marks
  Kind::Refresh on the destination 1416/1668. All match the design.
- **off byte-identical pattern:** follows stream_trace::on() OnceLock-first; no new lock the title meets when off.

## C3/C6 eligibility decidability (the core lens answer)

- "GPU-bound / eligible" is NOT decidable without perturbation for the TITLE's CPU reads (U_Lim, design correct). It IS
  decidable for OUR reads (C3b), the structural class (C3a) and layout (C6) without perturbation, BUT only with the all-kinds
  query (P0-1), the live-census co-switch on (P1-1), coverage/blind bucketed (P1-2), and the alias/view population counted.
- **eligible WILL be overstated as written**, three ways: (1) the natural census API is blind to GPU_RO/producer reads
  (P0-1); (2) Blind folds toward clean if not bucketed (P1-2); (3) our-reader-clean is snapshotted AT LANDING, before the
  refresh detile reads it later. The design says "join at window close" (good) but C6's ledger insert "at landing records
  our-reader-clean C3b" (a landing-time snapshot) contradicts it. readcensus READ marks PERSIST across frames (the page map is
  not cleared per frame; only counters swap, readcensus.rs:475-494), so a window-close join CAN see later refresh reads; a
  landing-time snapshot cannot. Fix: store the range at landing, evaluate our-reader-clean at WINDOW CLOSE against
  census_read, not at landing.
- **aliases/views:** a destination page shown at several title addresses with different protections (MEM-A16/WT-A9): C3a must
  classify over ALL shown_at views (the design does for page destinations) AND resolve a virtual-address destination's
  underlying physical page's other views. If the title CPU-reads through a RW alias of a GPU_RO destination, C3a (GPU_RO on
  the named view) + C3c (probe on the named view) miss it. The by-class probe with VIEWS=1 arms physical views; the census must
  still report the alias population. S2 must write every view (WT-A22/MEM-A16).
- **title re-reading a decoded buffer:** memory-sourced DS requests (P2-3) and the title's own CPU reads (C3c, U_Lim) are the
  two re-read populations; both must be unknown-bucketed unless observed.

## S2 risk list (separate; PoC, not the census)

Rules GPU delivery must keep: DS-A3 (FIFO completion, data usable AT notification), DS-A10/A19 (final bytes in the named
destination, zlib->BCPack->swizzle order, in place), DS-A13/A14 (status E_PENDING->first failure/S_OK, IsComplete), DS-A18
(GPU cache visibility SILENT), DS-A22/WT-A22 (page-array write reaches every view), WT-A20 (kernel/hardware write, no title
fault, pages pinned), WT-A21 (signal after bytes noted), WT-A23 (pending-destination observation SILENT), MEM-A16/WT-A9 (one
physical page, many views, same bytes), MEM-A29/A30/LD-A12 (GPU must not WRITE GPU_RO memory: a shader store is a documented
violation, outcome not promised), LD-A1 (one copy in place; bytes the GPU never stores keep the CPU value), LD-A2/A4 (a release
WITH cache write-back publishes data before the fence value), LD-A3 (must not read GPU-written data on a plain
bottom-of-pipe/end-of-shader event without write-back), LD-A5 (plain Signal/fence visibility SILENT), LD-A23/TX-A1 (GPU-written
texture lies in its swizzle layout), CP-A25/WT-A19 (writes before submit in the journal).

Sequences where destination bytes or completion semantics differ:
1. **Title CPU reads destination before GPU fence / after status, bytes GPU-side only:** GPU decompress lands in staging/card;
   status fires; the title CPU reads the destination's HOST bytes (LD-A1 one copy) -> pre-decode bytes. Breaks DS-A10/LD-A1.
   C3c bounds the title-read population; any title CPU read -> ineligible or keep a CPU copy (prize lost).
2. **Status written before data visible:** async GPU decompress; status on dispatch (not fence+write-back) -> title samples
   stale bytes (DS-A3/WT-A21). LD-A3 forbids relying on a plain event; LD-A5/DS-A18 SILENT. The design's "status after GPU
   fence" is unsafe unless the fence carries a last-level write-back (LD-A2/A4). Fix: status only after a release WITH
   write-back signals AND bytes are in the destination; card test contract_ds_18 must-fail if stale bytes sampled with the
   write-back dropped. Resolve before S2.
3. **Journal not told -> refresh overwrites:** GPU delivery writes card/staging; if the WT journal is not told (WT-A20/A21,
   DS-A11), our texture refresh reads stale TITLE memory and re-detiles/re-uploads over the GPU-delivered bytes -> delivery
   undone / stale skinning ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) class). Fix: tell the journal at every view after the GPU landing; the refresh must source
   the GPU-delivered bytes, not re-detile stale CPU bytes. This is why eligible requires our-reader-clean (P0-1).
4. **RING-PUTBACK class re-landing:** with UNIFIED_BACK=0, land_card/card_merge_relay fetch+land GPU_RO pieces and write stale
   bytes over newer title writes (RING-PUTBACK-1, MEM-7/PB-23). A GPU-delivered destination must be excluded from fetch/land
   (VICTORY_GPU_RO_LEAVES / declare-time GPU_RO skip) and never re-landed. If S2 flips protection or the dest is WC, the
   exclusion may not apply. Fix: write once at completion; declare the range left; a title CPU write after delivery is its own.
5. **Shader writes GPU_RO destination (MEM-A30):** Route B GDeflate compute must write OUR GPU-writable STAGING, never the
   title GPU_RO destination as a UAV (a shader store to GPU_RO is a documented violation; may not land / hang). The final
   landing is a COPY (copy-queue, not a shader store) into the destination in the pre-converted swizzle layout (LD-A23/TX-A1).
   Must-fail: a build dispatching decompress with the GPU_RO destination as UAV. The design's "into GPU-only staging, then
   existing upload/bind" is the right shape but must name MEM-A30 and REPLACE the CPU detile path for eligible textures.
6. **Alias views stale (MEM-A16/WT-A22):** delivery to one view leaves other views of the same physical page stale. Fix: write
   the physical page / every shown_at view; card test comparing two aliases after delivery.
7. **FIFO break across async decompress:** a later request's status before an earlier one's bytes land (shared fence), DS-A3.
   Fix: per-queue completion sequencing; must-fail contract_ds_03 with GPU delivery.
8. **Licensing (design sec 6, not my lens, noted):** Route B MIT GDeflate reference GPL-3.0-compatible (EXA, verify the repo
   license file at PoC); converted files local-only never shipped; attribution travels. Route A DLL not a System Library,
   do-not-ship. The design's open legal gate stands.

## What was not checked

- Exa (MCP down): the design's PC codec/licensing facts are EXA-class, not re-verified.
- No cargo/game/commit (read-only brief). The must-fail tests are specified, not run.
- Kit pages read through the project's kit-derived contracts (DS/WT/LD/MEM, kit 10.0.26100.9661, own words), not re-opened
  byte-for-byte. DS-A18/LD-A5 GPU-cache visibility is SILENT; only a card test settles it.
- The other lens (cost/evidence/tests-can-fail): census ms not priced, Coz/A-B design not audited.
- probe/class.rs beyond 340-456: the by-class probe shares probe.rs `on_fault` (blanket RW restore), safe ONLY because it arms
  unguarded RW pages; a post-completion sampler on guarded pages would not be safe. Whether GPU_RO DS destinations are host
  PAGE_READWRITE unguarded (armable) in the shipping config: not measured (P0-2 positive control must establish it).
