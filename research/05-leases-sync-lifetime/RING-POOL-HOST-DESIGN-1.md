# RING-POOL-HOST-DESIGN-1: the upload pool as one host-openable committed region

Design only. No code, no build, no run. Author: design sub-agent (3660c4aa), 2026-12-02.
Direction chosen by the user (board 18:3x): substrate ring/pool host-open.
Kit: GDKX 10.0.26100.9661 (own words; no kit text reproduced). Contracts: repo
`docs/contracts/zero-copy.md` (PB-1..23) and W `docs/contracts/` (CP, GX, LD, MEM, WT, A-numbered).
Reference material (contributor package `ref/wt-memory-source-20261202`) is IDEAS-ONLY:
re-implement behind a switch, never copy or merge.

Sources used before reading files by hand: graphify-notes (topic query: upload pool,
placeholder, host-open; hit ZEROCOPY-PRIVATE-WIRING, MAX-FREEZE-LOCK-1 PHYSICAL takers,
lowprivate test names), graphify-code (src-current: XMemVirtualAlloc, XMemMapPhysicalPages,
private_whole, place_part, low_private_part, watch/lowprivate tests), WORKBOARD.md tail +
grep (RING-HOST / HOST_POOLS / barpool lines 2712-2726), MAX-MORNING.md. graphify-kit was
queried through the contract files it indexes (W docs/contracts, kit-cited); the kit graph
itself was not re-walked because every rule used here is already cited in the contract files
with its kit page. Exa not used: the question is our substrate + the contributor's measured
package, both local; no driver/web fact was needed that the code and contracts do not hold.
Code read in build-ringbook (head 20ab44597): xmem.rs (placeholder path 137-304,
address_range 117-135, XMemMapPhysicalPages 1586-1677, map/unmap/split/note_physical/
write_physical/page_window), xmem/lowprivate.rs (all 544), inplace.rs (doc 1-37, From/open/
place 219-360, private_whole 737-747, write_watch_probe 764-799), placeonion.rs (all 961),
shadow.rs (lookup_with placed_for path 10505-10656, try_open_low_l0_dma_on 1386-1498,
l0_watch_probe/silent 1500-1518), watch/lowprivate.rs (all 394). Contributor IDEAS-ONLY:
barpool.rs (part() doc 153-175, make_host 639-712, source() 267-278, ring_to_card 185-244),
memory-at-the-source.md (Order section 1172-1271), ringbook.rs (header 1-60).

Every claim below is labelled: KIT (console guarantee, via the contract files), MEASURED
(our run/canary), CODE (this tree), THEIRS (contributor package, unverified here), GUESS
(estimate, not measured). Every limitation is labelled H_Lim / I_Lim / U_Lim per the hard
rule. No em dashes. No game titles, console company names or kit text.

## 0. The problem, restated from the code

- The title reserves its upload POOL as a 64 KiB-page PLACEHOLDER (XMemVirtualAlloc,
  kind PAGES_64K, no MEM_COMMIT, flags GRAPHICS|ADDRESS_32BIT), below 4 GiB
  (address_range 32-bit branch returns (0, u32::MAX), xmem.rs:126-135). CODE.
  It splits FIVE pieces out of the placeholder with MEM_REPLACE_PLACEHOLDER
  (xmem.rs:168-173: bookkeeping only, returns base, notes protection). CODE.
  The ring is the write-combined piece at offset 0xb00000, len 0x1b00000 (27 MiB),
  attributes 0x8404. THEIRS (barpool.part() doc) + CODE (our L0 span_len 0x1b00000).
- Each piece is filled by XMemMapPhysicalPages (xmem.rs:1586-1677): section slices are
  mapped as views (guarded, read-only until first write) or, with VICTORY_LOW_PRIVATE_WATCH=1,
  as write-watched private runs (lowprivate::make, one allocation per mapping call). CODE.
- So the 174 MiB pool buffer (e.g. 0xeb20000, len 0xae00000) is NOT one allocation: it is
  ~6 composite runs plus placeholder holes. private_whole (inplace.rs:737-747) fails for the
  whole; OpenExistingHeapFromAddress refuses a span crossing two allocations (PB-6, MEASURED).
  L0 falls back to one heap on the largest GPU-RO run (the 27 MiB ring, whole=false,
  span_len 0x1b00000, shadow.rs:1422-1470). CODE + MEASURED (run 085042, board 18:2x).
- The ring's bytes are therefore already DMA'd from PC memory (L0), ~0 MB CPU copy up
  (MEASURED runs 070512/085042). The remaining pool cost is guard faults, compare/land-echo,
  per-run asking overhead, and CPU copies of the non-GPU-RO pieces. CODE + MEASURED.
- placeonion's ring-host gate (VICTORY_PLACE_RING_SITES / _LEN) never fires: title_memory_onion
  is called per fresh COMMITTED allocation (xmem.rs:274-276), and the pool is a placeholder
  whose pieces arrive through XMemMapPhysicalPages, not through committed allocations.
  Neither the site RVA nor the length gate matches a placeholder reservation. CODE (root
  cause, board 18:2x, I_Lim substrate).
- TITLE_TOP_BITS=37 (xmem.rs:117) caps non-32-bit title memory below 2^37; 32-bit requests
  are below 4 GiB. All title memory is host-openable by address. CODE. The contributor's
  make_host commits whole below 2^37 for the same reason (shaders read zeros above the
  by-address directory). THEIRS + CODE.

The fix is a substrate change: make the pool ONE committed private write-watched region at
reservation time, host-open it whole, and turn XMemMapPhysicalPages into it into copy-in
bookkeeping instead of view mapping. The title's addresses, piece offsets and ring globals
do not move (unlike the contributor's ring_to_card, which relocated the ring and patched
title globals; we do not need that). THEIRS (idea) + CODE (our hook points).

## 1. Contract map

Rule -> what this design does -> kept / SILENT / unproven, with its test. PB ids from repo
docs/contracts/zero-copy.md; A-ids from W docs/contracts. AL-1/AL-3 and MEM-7 are the PB
file's own citations for the alias rules and write tracking; their verified W homes are
MEM-A16 (one page at many addresses, all show the same bytes) and WT-A19 / MEM-A14 (journal
order; map over mapped replaces, null unmaps, reservation stays).

### A. Backing identity and sharing (the hard part)

- PB-1 (backing identity = section, generation, 64 KiB offset; VA is a view only).
  The pool region is private memory holding COPIES of section pages, not a view. The pool
  book keeps address -> (section, index) for every mapped page, so the identity is still
  resolvable for alias detection, copy-out and DirectStorage redirect. While a page is in
  the pool, the pool address is its ONE home; the section page is the backing of record and
  is kept coherent by copy-in/copy-out. KEPT, with the alias refusal below. Test: two VAs
  over one page must not resolve to two live homes (must-fail M2).
- PB-2 (every alias names one physical page and one canonical home). A private region breaks
  true sharing: a write through another alias does not reach the pool copy. Design answer:
  REFUSE sharing. If any pool page is shown elsewhere (at map time, or later by a mapping
  call, a page-mapping copy source, or a scatter), the whole pool GIVES BACK to the old view
  path (fail-closed, counted). There is never a second live home. KEPT by refusal.
  Test: an aliased pool page forces give-back and the section holds the pool's bytes (M2).
  This is the same rule lowprivate::make already enforces per run (none of its pages shown
  elsewhere); we extend it to the whole pool. CODE.
- PB-3 (one live page in at most one imported home; partial overlap falls back to copy).
  The pool placement is one home for its mapped pages; a request overlapping the pool but
  reaching outside it is served by the copy path (placed_for returns None on overrun,
  placeonion pattern). KEPT. Test: partial overlap does not import a second home (M3).
- PB-4 (generation changes on destroy/recreate, unmap/remap, replacement; stale lookups
  invalidated). Give-back drops the pool book and the heap; a later lookup sees the old view
  path. A freed section handle reused never resolves through the pool book (it is cleared on
  give-back and on section gone). KEPT. Test: freed handle reused, old home not resolved (M4).
- MEM-A16 / AL-1/3 (one page at many addresses shows the same bytes). KEPT by the PB-2 refusal:
  aliased pages are never left in the private pool. The settled finding in zero-copy.md
  section G ("aliased 64-bit pages stay coherent views, never one-home private; the private
  pool is only un-aliased 32-bit reservation") is exactly this design's scope. KIT + CODE.
- MEM-A14 (map over mapped replaces; null unmaps; reservation stays). Copy-in on map,
  copy-out on unmap/give-back retains the bytes in the section pages ("a page mapped again
  shows what it held"). The reservation stays (give-back restores a placeholder and remaps
  views). KEPT. Test: unmap then remap shows the retained bytes (M5).
- MEM-A17 (one cache attribute per page; mismatch is an error). The pool region is private
  cached write-back, NOT a view of the section, so the in-place-on-a-view cache hazard does
  not apply. The section pages keep their own attribute. The title asked WC for the ring
  piece and gets cached: today's substrate ALREADY drops WC/uncached (HOST_PROTECTION mask,
  xmem.rs:103-105), so this is the existing behaviour, not a new deviation. SILENT (cached
  where WC asked is a timing deviation the kit does not promise); counted, and unchanged
  from today. THEIRS: cached costs the card ~1.7x per draw vs WC for live reads (rhost5/8/9);
  our L0 ring already reads cached private memory byte-exact (MEASURED 070512). A WC option
  (PAGE_WRITECOMBINE) is counted, not default: our translation reads the pool on the CPU and
  WC CPU reads crawl (THEIRS ~40 MB/s, 814 ms frames). Test: cache attribute of the region is
  one value; no view of a section is opened in place (M6).

### B. One allocation, outer span

- PB-6 (host heap span must lie in ONE allocation; multi-allocation opens per-run).
  Satisfied BY CONSTRUCTION: the pool is one MEM_COMMIT region. This is the whole point of
  the substrate change. H_Lim (MEASURED software + card: the host refuses a span crossing two
  private allocations). KEPT. Test: a two-allocation span still refuses (existing inplace
  must-fail, reused as M1).
- PB-5 (outer span expands to containing 64 KiB pages; exact inner range by bias). The pool
  region is whole 64 KiB pages (reservation size is a multiple; placed buffer covers it).
  Sub-range asks are served at bias (placeonion placed_for pattern). KEPT. Test: boundary
  fixture bias (M7, reuse placeonion sub-range canary).

### C. Lifetime, fence authority, locks

- PB-7 (home alive until last referencing resource/segment/fence/landing retires; GPU fence
  and CPU landing are separate edges). The placement heap/buffer are held by the book and by
  every Shadow/list that references them; give-back waits for the flights that read the heap
  before dropping it (l0_dma_let_go / host::retire pattern, lowprivate::back). KEPT. Test:
  reuse after GPU fence but before CPU landing refuses (M8).
- PB-8 (fence authority = queue order + ordered retirement, not a numeric per-backing fence;
  a pre-remap borrower keeps its backing). Give-back is a remap: borrowers holding the placed
  buffer keep it until their lists retire; new lookups after give-back see the view path.
  KEPT. Test: pre-remap borrower reads its own backing, new lookup reads the new one (M9).
- PB-9 (mapping changes serialized; lock order acyclic, no VIEWS->GUARDS while GUARDS->VIEWS).
  The pool book lives in xmem under PHYSICAL. Give-back takes PHYSICAL only, calls the GPU
  let-go (which waits flights) with no landing lock held, exactly as lowprivate::back does
  (FOX-ALL-REVIEW-1 P2-4). The placement book (GPU side) is a leaf RwLock, never held while
  taking PHYSICAL. KEPT. Test: opposite-order deadlock control (M10, reuse lock suite).
- PB-10 (going-back lease: a run going back to views holds a note from before RUNS drop until
  after free/restore; prepare must not remove its read-only guard). Give-back notes
  going_back per piece before dropping its RUNS/book entry, holds it across the RO-promote +
  copy-out + free/restore window, drops it after (title_memory_low_private_going_back pattern).
  prepare_rw skips going-back pages (going_back_covering). KEPT. Test: prepare restores RW on
  a mid-back run must fail (M11).
- GX-A10 / GX-A31 (reuse after a waited fence; SILENT whether frame events alone license
  per-frame reuse). Mode S keeps card copies, so the flight snapshot is the copy and the
  title's reuse of ring slots after its own fence is the console's own timing. Mode P (live
  reads) rests on GX-A31's silence: see PB-18 below. SILENT counted; mode P gated on the
  run-ahead count + user sign-off. KIT (GX-A10 stated, GX-A31 silent).

### D. Fail-closed and writes

- PB-11 (holes/scattered/multi-section/ambiguous/unresolved fail closed to copy). Every
  refusal below leaves the old path byte-identical and is counted. KEPT. Test: each refusal
  imports no home (M12 suite).
- PB-12 (a write to a held page loses no bytes; storage pre-write lands before the notice).
  Copy-in copies committed section bytes; DirectStorage writes into a pool page are redirected
  to the pool address (lowprivate::write / PAGES_AT pattern) so a storage write is never lost
  beside the copy. Give-back promotes RO before copy-out so a concurrent title store faults
  and waits (came_back), then lands in the restored view. KEPT. Test: a pre-write overwritten
  by the landing must fail (M13); a title store during give-back is not lost (M14).
- PB-13 (GPU DMA writes bypass the CPU dirty bit; landings must be DECLARED and the refresh
  compares landed pages vs title bytes, sending only what differs). H_Lim, MEASURED on the
  card (GPU write names 0 in GetWriteWatch). Mode S keeps card copies for shader-written
  pieces; their landings are declared and compared (land_echo, existing machinery). The pool
  region is the landing target for those pieces; the watch cannot name our own landing, so
  the compare is kept. Mode P has no card copy for the served pieces, so no landing echo is
  needed for them (shader stores land in place, LD-A1); but mode P is only for GPU-RO pieces
  (no GPU stores, MEM-A29/A30), so PB-13 does not arise there. KEPT. Test: an undeclared
  landing, or a title store lost in a landed page, must fail (M15, existing land suite).
- MEM-A29 / MEM-A30 (GPU read-only means no GPU store; a store there is a documented
  violation). Mode P serves only GPU-RO pieces live; shader-written pieces stay mode S.
  The ring piece's GPU-RO record is kept through placement (PB-17). KIT. Test: a UAV-writable
  run served live must fail (M16, reuse l0_run_allowed gate test).
- WT-A1 (a title thread may write writable committed memory at any moment, no fault, no wait
  for GPU activity). The pool region is RW private; title writes never fault while it stands
  (no guards). Give-back introduces a bounded RO window (WT-A14, SILENT): the title's write
  faults and waits for the remap, within the came_back bound (2 ms / 1 s, watch.rs). The
  largest piece is 27 MiB; copy-out ~2-3 ms at memory speed is NEAR the 2 ms bound. I_Lim:
  give-back is per piece and chunked if needed; stage 1 counts whether give-back ever fires
  in game (contributor: ring pages mapped once, THEIRS). Test: give-back copy-out within the
  WT-A14 bound, or chunked (M17).
- WT-A19 / MEM-7 (every write before the submit call is in the journal before the work reads
  it). The watch on the pool region answers per flush; asking is coalesced per reservation
  (PB-22). KEPT. Test: a between-flush write is found (M18, existing ask suite).

### E. L0 eligibility, epoch, flight snapshot

- PB-14 (L0 only on the 32-bit graphics reservation, start < 4 GiB, span >= 16 MiB). The pool
  is 32-bit graphics, below 4 GiB, 174 MiB. KEPT. Test: L0 opens at >= 4 GiB or < 16 MiB must
  fail (existing).
- PB-15 (a run goes direct only if !send_changed && !changes_only && (!allow_uav ||
  GPU-RO(run)) && inside the opened span). With the whole pool open, span_len = pool len,
  off = 0, whole = true; l0_run_allowed still gates per run. The GPU-RO ring goes direct;
  cached shader-written pieces do not. KEPT. Test: a UAV-writable run direct must fail
  (existing gate test).
- PB-16 (restore read-write before opening so a stale guard does not split the region). The
  pool region is committed RW from the start; there are no RO views inside it to restore.
  prepare_for_l0_dma / prepare_rw skip pool pages (they are private, not guarded). KEPT.
  Test: a guard-RO page makes the whole-region query refuse (existing private_whole test).
- PB-17 (placeholder coalesce inside the reservation is a no-op that KEEPS the standing run's
  GPU-RO record). The piece-split interception (MEM_REPLACE_PLACEHOLDER) is bookkeeping only;
  it notes protection per piece and keeps the ring's GPU-RO record. The region is never split
  into separate allocations. KEPT. Test: coalesce splits below 16 MiB, frees the home, or
  clears the record must fail (M19).
- PB-18 / PB-23 (FLIGHT-SNAPSHOT: every direct L0 copy consumes bytes of its submission epoch;
  a title write after that epoch belongs to a later flight; a live-memory read at GPU
  execution violates this when the source ring is reused between record and execution).
  MEASURED: card canary FAIL for live L0 (run 070512, road quilt); upload-snapshot control
  PASS. This is the design's central correctness gate.
  - Mode S (default): card copies exist; the copy IS the flight-private snapshot. The pool
    region is the SOURCE of the copy (L0 DMA at refresh time, which is submit time, CP-A25).
    A title write after refresh belongs to the next flight's copy. KEPT. No live read at
    execution. Test: record, pause, reuse ring, resume; earlier destination holds later bytes
    must fail (M20, existing card canary dest-vs-snapshot 2aca166cc).
  - Mode P (live placed serving, VICTORY_PLACE_POOL=2): the card reads the pool at execution.
    For the MUTABLE ring this is the known FAIL. PB-18 says mutable sources use a flight-private
    epoch-frozen snapshot, or L0 live only provably-immutable. A snapshot per flight is a copy
    (defeats the win). The only copy-free route is to bound the title's run-ahead so a slot is
    never reused before the card read it: the PresentX hold (GX-A23, README row 4), which
    PRESENTX-HOLD-1 verdict says COUNT FIRST (PACE_COUNT 7a0b755ef, not run; killed by
    low-memory reap 13:13). Frame pacing is SILENT; a default change needs the user's sign-off
    (board 08:3x). So mode P is NOT built until (a) the count launch shows run-ahead depth > P
    with early presents, (b) the hold (or its D2 proxy: present_drain=2 + PRESENT_GATE_FRAMES=2)
    is measured cheap, (c) the user signs off, (d) the road picture check passes (shop speed
    alone cannot show the quilt, board 17:30/18:09). U_Lim (run-ahead depth unmeasured) +
    I_Lim (hold implementation). Test: the ring card canary must FAIL for mode P without the
    hold (it does today, MEASURED), and PASS with it (M21, gated).
  - The PB-18 "IMPOSSIBILITY" sentence in the contract file is labelled there as no mechanism
    letting the title overwrite a live ring while a delayed GPU copy reads previous contents.
    Per the hard rule this is an I_Lim/U_Lim (a scheduling/implementation limit: the hold or a
    snapshot removes it), NOT an H_Lim. The design keeps attempting (mode P conditional).
- PB-19 (overlap identity: descriptor/table and buffer views sharing backing use one identity
  + generation, exact inner offsets). Sub-range asks inside the pool resolve to the same
  placed buffer at bias (mode P) or the same card copy (mode S). KEPT. Test: overlapping views
  resolve different bytes must fail (M7 reuse).

### F. Write-combined and asking

- PB-20 (WC registration reads the raw asked WC bit before masking, for committed allocations
  too). The pool region is committed; the ring piece's WC bit (0x400 in 0x8404) is noted via
  title_memory_write_combined at the split interception (raw asked protect). KEPT. Test: a
  committed WC allocation does not register must fail (existing).
- PB-21 (WC_BAR=3 needs GPU-upload support + agility; smart gate admits no-UAV WC). Not used
  by this design (the pool is host memory, not card memory). SILENT/not applicable; counted as
  out of scope.
- PB-22 (asking coalesces per reservation, one walk per flush, journal-cached, re-asked each
  flush; an asking reaching outside a noted reservation asks the outside part and refuses on
  None). The pool is ONE write-watched allocation noted as one run; coalesce_by_res unions the
  asked pieces into one walk (watch/lowprivate.rs:209-241). by_allocation sees one run, no
  holes inside the region. A straddling ask outside the pool still asks the outside part and
  refuses on None. KEPT. Test: > 1 walk per reservation per flush, a between-flush write lost,
  or an outside part skipped must fail (M18, existing).

### SILENT rules counted (changing title-visible behaviour there needs sign-off)

1. GX-A31 / CP-A2: mode P reads at execution; legal under CP-A25 only if no early done signal
   licenses reuse. Counted by PACE_COUNT; sign-off before mode P default.
2. WT-A14: give-back RO window. Counted (give-back rate, copy-out ms); bounded per piece.
3. MEM-A17 cache deviation (cached where WC asked): existing substrate behaviour, unchanged;
   counted, no new sign-off needed (it is today's path).
4. Frame pacing (GX-A23 hold): SILENT; user sign-off before any default change (standing rule).
5. Unmapped pool ranges: while the heap stands, the region cannot be NOACCESS-guarded (error
   87, H_Lim MEASURED). A title read of an unmapped pool range would see stale bytes instead of
   faulting. The design GIVES BACK on any unmap, so this window does not persist; counted.
   If stage 1 shows the title never reads holes, the deviation is never title-visible.

## 2. The mechanism

### 2.1 Reservation time: one committed host-openable region

Hook: XMemVirtualAlloc, base == null, placeholder shape (kind & PAGES_64K == PAGES_64K,
MEM_COMMIT == 0), flags GRAPHICS|ADDRESS_32BIT, size in [16 MiB, 512 MiB] (the lowprivate
reservation shape), AND the pool gate (stable length 0xae00000, or a listed site RVA, or the
stage-1 census shape). Switch VICTORY_PLACE_POOL (launch, unset = 0 = old path byte for byte).

When gated:
1. VirtualAlloc2(GetCurrentProcess(), null, size, MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH,
   PAGE_READWRITE, address requirements (0, u32::MAX)). ONE committed private write-watched
   region below 4 GiB. (CODE precedent: the constrained non-placeholder path already adds
   MEM_WRITE_WATCH, xmem.rs:190-192; lowprivate::make commits with MEM_WRITE_WATCH.)
   If the host refuses: fall back to the old placeholder path, counted (fail-closed).
2. Open the heap on the WHOLE region: inplace::open(device, From::Region(at))
   (OpenExistingHeapFromAddress). private_whole(at, size) must pass first (one MEM_PRIVATE,
   MEM_COMMIT, PAGE_READWRITE region). Place ONE buffer: inplace::place(device, heap, 0, size)
   (ALLOW_CROSS_ADAPTER | ALLOW_UNORDERED_ACCESS). Book it (placepool book, placeonion
   Placement shape: at, bytes, protect, site, heap, buffer, gpu).
   If the device is not up yet: book Waiting, open at first use or on the submitting thread's
   tick (placeonion pattern). The region is committed and write-watched meanwhile; asking and
   copy-in work without the heap (the heap is only for GPU reads).
3. Post-open watch probe: inplace::write_watch_probe(at, size), flags 0. Opening a
   write-watched allocation names all its pages (MEASURED inplace doc, card 1277 MiB in 20
   parts). Pages(0) or Refused means the watch is silent on heap-opened memory at this scale:
   fail-closed, give back (drop heap, release region to placeholder, old path), counted.
   U_Lim: measured on the 27 MiB run, not on a 174 MiB whole region; the probe decides.
4. Note the region as ONE run for asking (title_memory_low_private-style RUNS entry, or a
   pool-specific note the asking reads). Note protection per piece as splits arrive.
   Register the region with allocclass / title_memory_protection / write_combined as the old
   path does for the reservation, so memclass and unified_back see the same classes.

Cost: opening locks every page into PC memory at once (MEASURED inplace: 256 MiB never
touched = 70 ms + 256 MB working set). The pool ~174 MiB -> ~50 ms one-time + ~174 MB resident.
The process is ~15 GB on a 32 GB PC with ~2 GB free during runs (PROJECT.md); +174 MB is
affordable but counted, and an over-budget refusal (VICTORY_PLACE_POOL_MB, default 4096)
exists. GUESS on the exact one-time ms; MEASURED on the per-MiB cost.

### 2.2 Piece splits: bookkeeping only

XMemVirtualAlloc(base inside the pool region, kind & PAGES_64K, MEM_REPLACE_PLACEHOLDER):
the region is committed, not a placeholder, so a real REPLACE_PLACEHOLDER would fail.
Intercept: return base, note protection per piece (title_memory_protection reserve=true,
asked protect), keep the ring piece's GPU-RO record (PB-17), note WC raw bit (PB-20).
No host call. The five pieces stay at their offsets; the ring stays at pool+0xb00000,
len 0x1b00000. The title's allocator globals (start/end/base) keep pointing at the same
addresses; nothing is patched (unlike THEIRS ring_to_card). CODE + THEIRS (idea).

If a piece arrives with MEM_COMMIT instead of REPLACE_PLACEHOLDER (unexpected shape):
the region is already committed; return base, note protection (garlic_holds pattern).
If any other shape reaches the pool (decommit, release, protect): give back first (the heap
forbids those calls, error 87, H_Lim), then let the old path handle it. Counted.

### 2.3 XMemMapPhysicalPages into the pool

Under PHYSICAL, with the pool book:
- SAME pages already shown at the target (pool book slice match, lowprivate::same pattern):
  no-op, return address, counted. (The console's map over mapped pages replaces them; a page
  replaced by itself holds what it held, CODE map_kept doc.)
- NEW pages, none shown elsewhere (SHOWN.at(page) empty, no duplicate within the call):
  copy-in. For each slice: if committed, copy its 64 KiB from the section window (or a
  temporary View::map) to region+offset; if not committed, the region is already zero
  (fresh commit), nothing to copy. Record slice->offset in the pool book and in a PAGES_AT-style
  map (page key -> pool address). Note SHOWN (so a later alias detection sees the pool address).
  note_physical(offset, len, section.flags). Redirect DirectStorage writes: write_physical
  checks the pool map first and writes to the pool address (lowprivate::write pattern).
  page_window reads of a pool page read the region bytes (any_private pattern).
  The GATE (DirectStorage write into pages under way) is respected: a copy-in waits at most
  BUSY_MS (50 ms) for the gate, else keeps the old view path for that call (counted), as
  lowprivate::make does.
- ALIASED page (any new page shown elsewhere, or a pool page about to be shown elsewhere by a
  mapping call, a page-mapping copy source, or a scatter): GIVE BACK the whole pool (2.4),
  then the old path maps views. Fail-closed, counted. Rationale: maintaining two coherent
  homes under every writer is the section-pages-one-holder problem (refuted elsewhere with
  6 P0s); refusal is the contract-safe answer (PB-2, settled finding G).
- UNMAP (pages == null) or REMAP over mapped pages: GIVE BACK (copy-out retains bytes in the
  sections per MEM-A14), then the old path. Counted. Stage 1 measures whether this ever fires
  in game; THEIRS says the ring's pages are mapped once and shown nowhere else.
- A page-mapping copy FROM a pool page (scatter / map_aliases source): the source bytes are
  read from the region (coherent CPU read), but the destination shows the page elsewhere ->
  alias -> GIVE BACK. Counted.

### 2.4 Give-back (fail-closed, per piece, bounded)

Triggered by: alias, unmap, remap, free of a mapped page, watch silent, host refusal after
open, title decommit/release/protect, over budget. Procedure (lowprivate::back extended to
the whole pool, per piece):
1. Note going_back for the pool (PB-10) BEFORE dropping the book/RUNS entries.
2. Wait for the flights that read the heap, then drop heap + buffer (l0_dma_let_go /
   host::retire). Only PHYSICAL held; no landing lock held while waiting (PB-9,
   FOX-ALL-REVIEW-1 P2-4).
3. Per piece (bounded by piece size, largest 27 MiB): VirtualProtect(piece, PAGE_READONLY)
   (the heap is gone, so protect is allowed). A title write faults and waits (came_back,
   WT-A14). Copy-out every mapped page of the piece to its section (bytes retained).
   VirtualFree(piece, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER) restores a placeholder part.
   Map the piece's pages as views (old path, map()). Drop the going_back note for the piece.
   Chunk the copy-out if it would exceed the WT-A14 bound (I_Lim; stage 1 counts give-back
   rate; if zero in game this path is only exercised by tests).
4. Clear the pool book, PAGES_AT map, SHOWN notes for pool addresses. The reservation is a
   placeholder again with views per piece: the old path, byte for byte. Counted (LET_GO).

No title write is lost: the RO guard covers the copy-out window; came_back re-makes the write
after the views are there (PB-12, lowprivate::back pattern). No GPU read meets the change:
the heap is dropped after its flights retire; title_memory_remapping_in covers the window
(CODE lowprivate::back).

### 2.5 Refresh, asking, L0 (mode S, the default when placed)

- The region is ONE write-watched allocation. Asking (watch::ask_once / by_allocation) sees
  one run; coalesce_by_res unions the asked pieces into ONE GetWriteWatch walk per flush
  (PB-22). Walk cost ~477 us / 100 MB (CODE watch/lowprivate doc) -> ~800 us for 174 MiB,
  once per flush instead of ~21 full walks/frame of the reservation today (CODE: ~147
  askings / ~3.9 GB walked). The journal caches covered ranges; re-asked each flush so a
  between-flush write is found.
- L0: try_open_low_l0_dma_on finds private_whole true for a buffer inside the pool. The
  placement heap already covers the whole region; L0 REUSES it (one heap, not two:
  OpenExistingHeapFromAddress1 parts may overlap the whole, MEASURED inplace doc, but sharing
  the placement's heap/buffer is simpler and avoids a second open). span_len = pool len,
  off = 0, whole = true. l0_run_allowed still gates direct sends per run (PB-15): the GPU-RO
  ring's dirty runs go straight from the region to the card copy (CopyBufferRegion, no CPU
  copy); cached shader-written pieces go by CPU copy (they are not GPU-RO) or direct if a
  piece is GPU-RO. The watch probe (l0_watch_probe) verifies the watch answers over the span;
  silent -> fail-closed (existing).
- Card copies still exist (Shadow::copied_buffer / home_mapped_buffer etc.). The pool region
  is their SOURCE. Refresh brings the copy up to date at submit time (CP-A25): the copy is
  the flight-private snapshot (PB-18 KEPT). Landings into shader-written pieces are declared
  and compared (PB-13, land_echo); the compare sends only what differs.
- Guards: NONE inside the pool (private RW, no RO views). The 84-85% of guard write faults
  the contributor's census put in this region (THEIRS census2/3) are gone. Our own pool guard
  fault share is unmeasured; stage 1 counts it.
- placed_for does NOT serve live in mode S. The card reads its copy, not the region, at
  execution. This is what keeps PB-18 without a hold.

### 2.6 Mode P (live placed serving, conditional, stage 3)

VICTORY_PLACE_POOL=2 (separate value, default off): placed_for serves the pool buffer live
(Shadow::placed, no copy/send/compare/land), as placeonion does for onion heaps. The card
reads the title's bytes over the bus at execution.
- ONLY for GPU-RO pieces (the ring; MEM-A29/A30: no GPU stores there). Cached shader-written
  pieces stay mode S (their stores need declared landings, and live bus reads of a pool the
  card reads many times a frame measured 91-100 ms, THEIRS rwc1).
- PB-18 gate: the mutable ring read live is the known card canary FAIL (MEASURED 070512).
  Mode P requires the run-ahead hold (GX-A23 PresentX hold) or per-flight snapshots. The hold
  is counted first (PACE_COUNT, D2 proxy), needs the user's sign-off (frame pacing SILENT),
  and a ROAD picture check (the quilt is a road phenomenon; shop speed cannot show it).
  Until then mode P is NOT built. U_Lim (run-ahead unmeasured) + I_Lim (hold).
- The contributor's 35->25 ms was mode P (HOST_POOLS=1e8649f, ring in PC memory read direct,
  rdma runs); their mirror (card copy kept in step) measured about even (rmirror20 27.1 ms vs
  rdma3 28.7 ms at unequal draws). THEIRS. Their road picture was not verified clean (board
  17:30 asks exactly this). We do not assume their win transfers without the hold.

### 2.7 The no-write-watch hazard, solved

THEIRS: a host pool has NO write watch, so a CPU refresh copied everything asked each
submission (164 MB/frame of the ring's copies for views no host view can begin at, run
rhost4); they fixed it by having the CARD copy it (barpool.source() -> poolfill, a
CopyBufferRegion ahead of the lists). Our design does NOT remove the write watch: the region
is committed WITH MEM_WRITE_WATCH (one allocation, so the watch answers over the whole pool;
MEASURED on our card for private runs, probe-verified at open). Refresh asks the kernel and
sends only dirty runs (L0 DMA for GPU-RO, CPU copy for the rest). The 164 MB/frame hazard
does not arise. If the watch proves silent at whole-pool scale (U_Lim, probe fail-closed),
the fallback is the contributor's card-copy refresh (source() idea: CopyBufferRegion from the
pool buffer for the asked ranges, no CPU copy) BUT that copies everything asked unless a
watch or a told-book names the dirty set; so the fallback is give-back to the old path, not
a blind whole-pool card copy. The card-copy refresh is only safe with a dirty-set source
(watch, or THEIRS ringbook allocator hook, which missed 11-19% of written pages and stayed
unused). We keep the watch. CODE + THEIRS + MEASURED.

## 3. Fail-closed, counted refusals, the switch

Switch: VICTORY_PLACE_POOL (launch only, read once; unset or 0 = the old path byte for byte).
Values: 1 = mode S (host-open whole, card copies kept, L0 source, one watch walk);
2 = mode P (live placed serving for GPU-RO pieces, ONLY after the PB-18 gate of 2.6;
until then value 2 is refused and counted, not built).
Optional gates: VICTORY_PLACE_POOL_LEN (stable length, hex, default 0xae00000 when the switch
is on), VICTORY_PLACE_POOL_SITES (comma hex RVA list, build-dependent, secondary),
VICTORY_PLACE_POOL_MB (budget, default 4096), VICTORY_POOL_COUNT (stage 1 census, independent).

Refusals (each counted, each leaves the old path exactly as it was):
- NotPool: the reservation is not the gated shape (not a fresh 64K placeholder, not 32-bit
  graphics, size out of range, length/site gate miss).
- NotFresh: a commit into an existing reservation cannot be opened whole.
- HostRefused: VirtualAlloc2 commit refused, or the heap/buffer open refused.
- WatchSilent: the post-open probe named 0 pages or refused (fail-closed, give back).
- Aliased: a pool page is shown elsewhere (give back).
- Unmapped/Remapped: the title unmapped or mapped over pool pages (give back).
- Freed: a mapped pool page's physical page was freed, or the title decommitted/released/
  protected the region (give back).
- OverBudget: over VICTORY_PLACE_POOL_MB.
- Busy: DirectStorage kept writing into pages for BUSY_MS (keep views for that call).
- ModePGated: value 2 asked before the PB-18 gate is met (refused, counted).
- NotWhole: private_whole failed (should not happen by construction; counted if it does).

Default off = byte-identical: every new code path is behind `if pool::wanted(...)` /
`if pool::holds(...)` guards that read the switch once and return false when unset. The
placeholder path, the split path, XMemMapPhysicalPages, asking, L0, placed_for are unchanged
when off. The existing placeonion ring-host gates (44193cc73/20ab44597) are kept, default off,
harmless (board 18:3x); this design supersedes them for the pool but does not remove them.

## 4. Must-fail controls and the positive card canary

Positive canary (the claim is true when this passes):
- P1: WARP/card rig (inplace::Rig) fetch from the pool placed buffer == the CPU bytes at the
  same offset, over the whole region and at a sub-range bias; then a later CPU write is what
  the card reads next (live, mode P) or what the next refresh's copy holds (mode S). Reuses
  the placeonion byte-exact test shape. MUST FAIL if the card reads anything but the title's
  own bytes.
- P2: one GetWriteWatch walk per flush over the pool reservation names a page written between
  two flushes (positive control for the asking, PB-22). MUST FAIL if the walk is blind.

Must-fail (each fails without the fix / with a wrong implementation):
- M1 (PB-6): a span over two adjacent private allocations refuses to open whole (existing
  inplace must-fail, reused). The pool region is one allocation; this controls the premise.
- M2 (PB-1/2/3, MEM-A16): map a pool page at a second address -> the pool gives back, the
  section holds the pool's bytes, and no second live home resolves. MUST FAIL if an aliased
  page stays in the private pool.
- M3 (PB-3): a request overlapping the pool but reaching outside it is served by the copy
  path, not a second home.
- M4 (PB-4): free a section handle, reuse it; the old pool book entry does not resolve as the
  new backing.
- M5 (MEM-A14): unmap a pool range (give back), remap the same pages; the bytes retained in
  the sections are what the new mapping shows.
- M6 (MEM-A17): the region has one cache attribute; no view of a section is opened in place.
- M7 (PB-5/19): boundary-straddling sub-range ask resolves to the right bias and bytes;
  overlapping views resolve the same bytes.
- M8 (PB-7): reuse after the GPU fence but before the CPU landing refuses.
- M9 (PB-8): a pre-give-back borrower keeps its backing; a new lookup sees the view path.
- M10 (PB-9): opposite-order lock control deadlocks (the existing lock suite's must-fail).
- M11 (PB-10): prepare_rw restoring RW on a mid-give-back piece fails the going-back guard.
- M12 (PB-11): each refusal (NotPool, HostRefused, WatchSilent, Aliased, Unmapped, OverBudget,
  Busy) imports no home and leaves the old path; counters increment.
- M13 (PB-12): a DirectStorage pre-write into a pool page lands at the pool address before the
  notice; not overwritten by a later copy-in.
- M14 (PB-12, WT-A14): a title store during give-back copy-out faults, waits, and is not lost
  (came_back re-makes it after the views are there).
- M15 (PB-13): an undeclared landing, or a title store lost in a landed page, fails the
  existing land/compare suite.
- M16 (PB-15, MEM-A29/30): a UAV-writable run served direct (or live in mode P) fails the gate.
- M17 (WT-A14): give-back copy-out of the largest piece within the came_back bound, or chunked;
  a control with an unbounded copy-out fails the bound.
- M18 (PB-22, WT-A19): > 1 walk per reservation per flush, a between-flush write lost, or an
  outside part skipped fails the existing ask suite.
- M19 (PB-17): a piece split that clears the ring's GPU-RO record, or splits the region below
  16 MiB, fails.
- M20 (PB-18, mode S): record, pause, reuse the ring, resume; the earlier destination holds
  later bytes -> the card canary (dest-vs-snapshot, 2aca166cc) FAILS. Mode S must PASS it
  (the copy is the snapshot).
- M21 (PB-18, mode P): the same canary FAILS for live serving without the hold (it does today,
  MEASURED). Mode P is gated on it passing WITH the hold + the road picture check.
- M22 (switch off): with VICTORY_PLACE_POOL unset, nothing is opened, booked or counted; the
  old path is taken byte for byte (placeonion off-test pattern). MUST FAIL if the gate is gone.
- M23 (counter blindness, stage 1): the alias counter is checked against a deliberately
  aliased page (positive control); a zero without it proves nothing (CONDUCTOR refuter question).

## 5. Staged build plan (one commit each, switch-gated, default off)

Stage 1: identify and count the pool reservation. VICTORY_POOL_COUNT=1.
- Files: xmem.rs (placeholder reservation hook, split interception census, map-path census),
  new crates/victory-gpu/src/placepool.rs (census book, counters, line).
- Counts: pool reservations (shape, size, site), piece splits (offsets, protects, classes),
  mapping calls into the pool (pages, same/new/alias/unmap/remap), aliases of pool pages
  (SHOWN.at), DirectStorage writes into pool pages, our CPU reads of pool bytes (read census
  by kind), guard faults / asking ms / compare ms / copy MB attributable to pool pieces
  (copystat / sitecensus / watch counters), per-piece memclass + allow_uav + GPU-RO record.
- Positive control: a deliberately aliased page is counted (M23).
- No behaviour change. Risk: I_Lim (count plumbing). Decides: alias/unmap rate (is give-back
  ever needed in game?), pool's share of the 24 ms preparing, which pieces are GPU-RO.
- check.py NO NEW FAILURES; one WORKBOARD line; hand back for MAX read + refute.

Stage 2: host-open one block, mode S. VICTORY_PLACE_POOL=1.
- Files: xmem.rs (reservation commit hook, split interception, XMemMapPhysicalPages pool path:
  same no-op / copy-in / alias-unmap-remap give-back), placepool.rs (open, book, watch probe,
  give-back per piece, RUNS note, placed_for for mode S = None), watch/lowprivate.rs or
  watch.rs (one-run asking note reuse), shadow.rs (L0 reuses the placement heap when the span
  covers; l0_run_allowed unchanged), inplace.rs (no change expected; private_whole / open /
  place / write_watch_probe reused).
- Behaviour: the pool is one committed write-watched private region, heap open whole, one
  placed buffer booked; card copies kept; GPU-RO dirty runs L0 DMA from the region; asking
  one walk per flush; guards gone inside the pool; give-back fail-closed on alias/unmap/remap/
  watch-silent/host-refused.
- Risks: I_Lim (substrate change, the root cause fixed); U_Lim (watch answering at whole-pool
  scale, probe fail-closed); I_Lim (give-back copy-out vs WT-A14 bound, per piece + chunk).
  No new H_Lim: PB-6 (one allocation) and PB-13 (DMA dirty bit) are existing H_Lims handled
  by construction and by declared landings + compare.
- Must-fail: M1-M20, M22, M23 + positive P1 (mode S: the copy holds the bytes), P2.
- check.py NO NEW FAILURES; one commit; MAX reads the diff; independent review before any run.
- Run (when MAX gates it): ABAB at the SHOP spot, matched draws, OFF vs POOL=1, recorder on,
  save backed up; read the pool census line (guard faults 0, one walk/flush, L0 whole=true,
  give-back 0) + ms. A road picture check is owed for any later mode P, not for mode S (mode
  S keeps the flight snapshot).

Stage 3: physical-map handling + sharing refinement, and/or mode P. CONDITIONAL.
- If stage 1 shows aliases/unmaps > 0 in game: design per-piece coherence or a narrower
  fallback (keep the non-aliased pieces placed, give back only the aliased piece). That needs
  its own contract map + refute (the section-pages-one-holder problem). U_Lim / I_Lim.
  Do NOT build whole-pool give-back as the hot path if it fires every frame.
- If stage 1 shows zero aliases/unmaps AND PACE_COUNT shows run-ahead bounded AND the hold
  (or D2 proxy) is measured cheap AND the user signs off (frame pacing SILENT): build mode P
  (VICTORY_PLACE_POOL=2) for GPU-RO pieces, with the PresentX hold (GX-A23). One commit.
  Risks: U_Lim (run-ahead depth, hold cost), I_Lim (hold implementation). PB-18 gate: M21
  must PASS with the hold; road picture check mandatory (user eye, recorder).
- If the count shows run-ahead unbounded or the hold expensive: mode P stays parked (I_Lim
  cost verdict, NOT an impossibility); mode S is the shipped win. The PB-18 "IMPOSSIBILITY"
  sentence is re-labelled I_Lim/U_Lim per the hard rule (the hold or a snapshot removes it).
- Each branch: one commit, switch-gated, default off, check.py, independent review, MAX read.

## 6. Honest payoff estimate (ESTIMATE, not measured)

What is already ~0: the ring's CPU copy up. L0 DMAs the GPU-RO ring run direct (MEASURED
runs 070512/085042: ~0 MB up, 3.9 MB/frame direct, counters 0). So the win is NOT ring copy.
The board's 18:2x correction stands: remaining ring/pool cost is guard, compare, asking.

What the pool host-open removes (mode S):
- Guard faults inside the pool: the region is private RW, no RO views. THEIRS census2/3 put
  84-85% of ALL guard write faults in this region (178 MB CPU-only pool). Our share unmeasured
  -> stage 1. Each fault costs a journal write, a lock take, and a came_back wait; removing
  them removes that traffic. ESTIMATE: 1-3 ms of the 24 ms preparing (GUESS, from their fault
  share and our asking-cost findings; our pool fault count is not measured).
- Asking overhead: today ~6 runs per pool, ~21 full walks/frame of the 185 MiB reservation
  (CODE: ~147 askings / ~3.9 GB walked). One allocation -> one coalesced walk per flush
  (~800 us at 477 us/100 MB, CODE). ESTIMATE saving 0.5-1.5 ms (GUESS; flush count unmeasured).
- CPU copies of GPU-RO pieces: already ~0 (L0). CPU copies of cached shader-written pieces:
  REMAIN in mode S (they are not GPU-RO; PB-15). The pool's share of the 10.9 ms copies is
  unknown -> stage 1. ESTIMATE 0-2 ms removed if some cached pieces are GPU-RO (GUESS).
- Compare/land-echo: GPU-RO pieces leave (unified_back=1 default, no land); cached
  shader-written pieces keep declared-landing compare (PB-13). ESTIMATE 0-1 ms (GUESS).
- Cost added: ~50 ms one-time open + ~174 MB resident (MEASURED per-MiB cost, GUESS on exact).
  Card bus reads for L0 direct runs: already today's cost. No new per-frame bus cost in mode S
  (the card reads its copy, not the region).

Mode S total ESTIMATE: 2-5 ms of the 24 ms preparing (OFF baseline shop 42.39 ms matched,
copies 10.9 ms). Labelled ESTIMATE / GUESS, NOT measured. The resolved win needs the stage-1
count + an ABAB at shop matched draws (noise floor ~1.2 ms, PROJECT.md; the 18:2x pair was
NOISY, draws differ 7%, so a resolved win needs matched draws and a tight CI).

Mode P (conditional): THEIRS 35->25 ms (10 ms) was live ring reads in PC memory at the beach
(rdma runs), road picture unverified. Our mode P could approach that for the GPU-RO pieces
(no copy, no compare, no asking for the served ranges) BUT minus the hold cost (unmeasured;
D2 proxy present_drain=2 + PRESENT_GATE_FRAMES=2, PACE_COUNT decides) and with the PB-23 road
quilt risk. The contributor's mirror (card copy kept in step) measured about even with live
(rmirror20 27.1 vs rdma3 28.7 at unequal draws), so the live win is not clearly beyond a
well-fed copy. ESTIMATE mode P: up to ~8-10 ms gross, minus hold cost, NET UNKNOWN. Do not
promise it. The honest shipped target is mode S's 2-5 ms estimate, verified by A/B.

Context: the asking levers (write-sites + ask_first + onion) normalized ~2 ms at shop
(board 18:2x, NOISY pair). The 1e1d03e texture block (~10 ms / 2 MB) is a DIFFERENT block and
a bigger measured bottleneck; the pool host-open does not touch it. This design is the user's
chosen direction 1, not a claim that it is the largest lever.

## 7. Limitations register (hard rule: every limitation labelled)

- H_Lim: a host heap span must lie in ONE allocation (PB-6, MEASURED software + card).
  Handled by construction (one committed region). Evidence: inplace probe, L0 whole=false log.
- H_Lim: GPU DMA writes bypass the CPU dirty bit (PB-13, MEASURED card: GPU write names 0).
  Handled: declared landings + compare (mode S); mode P only GPU-RO (no GPU stores).
- H_Lim: a heap open on pages forbids decommit/release/protect (error 87, MEASURED inplace
  doc). Handled: give-back drops the heap first; unmapped ranges cannot be NOACCESS-guarded
  while open (give back on unmap removes the window).
- H_Lim: CPU-mapped card memory reads crawl (~40 MB/s, THEIRS 814 ms frames; our RING-HOST-1
  agrees). Handled: the pool is PC memory, never card memory (the garlic/rebar route is
  separate and refused for CPU-read pools).
- I_Lim: our substrate makes one allocation per XMemMapPhysicalPages (today's root cause,
  board 18:2x). This design changes it. Evidence: lowprivate::make, L0 whole=false.
- I_Lim: give-back copy-out vs the WT-A14 came_back bound (2 ms). Largest piece 27 MiB ~2-3 ms
  copy-out is near the bound. Handled: per-piece give-back, chunk if needed; stage 1 counts
  whether it ever fires in game. A different implementation (faster copy-out, or no give-back
  when aliases are zero) removes it.
- I_Lim: mode P's PB-18 flight snapshot. A live read of a mutable ring loses earlier bytes.
  The hold (GX-A23) or a per-flight snapshot removes it; the snapshot is a copy (cost), the
  hold is a pacing change (sign-off). NOT an H_Lim: the PB-18 "IMPOSSIBILITY" sentence is
  re-labelled I_Lim/U_Lim per the hard rule (three "impossibilities" were broken today;
  default I_Lim/U_Lim and keep attempting).
- U_Lim: the write watch answering over a 174 MiB whole heap-opened region. MEASURED on the
  27 MiB run; not at whole-pool scale. The post-open probe decides (fail-closed). Not proven
  impossible.
- U_Lim: the title's run-ahead depth and the hold's cost. PACE_COUNT built, NOT run (killed
  13:13). Mode P gated on it. Not proven impossible.
- U_Lim: the pool's alias/unmap rate in OUR title build. THEIRS says mapped once, shown
  nowhere else; our census (wave 2) measured many-address pages for the TEXTURE streaming
  pool, not necessarily the upload pool. Stage 1 counts it. Not proven either way.
- U_Lim: the pool's exact share of our 24 ms preparing / 10.9 ms copies. Unmeasured; stage 1.
  The payoff is an ESTIMATE until the count + A/B.

## 8. What this design does NOT do

- It does not move the ring or patch title globals (THEIRS ring_to_card does; we keep the
  title's addresses). It does not put the pool in card memory (H_Lim crawl for CPU-read pools).
- It does not make aliased pages coherent in a private pool (PB-2 refusal instead; the
  one-holder-per-page design is a separate, refuted problem).
- It does not build mode P before the PB-18 gate (count + hold + sign-off + road check).
- It does not remove the existing placeonion/ring-host/garlic gates (kept, default off).
- It does not touch the 1e1d03e texture block asking cost (a different, larger lever).
- It does not copy, merge or credit the contributor's code (IDEAS-ONLY, re-implemented).
- It does not build, run, push or create an exe. Design only; MAX refutes, then stages.

## 9. Handback

Note: W\RING-POOL-HOST-DESIGN-1.md (this file).
Next per CONDUCTOR: two independent Sonnet refuters (lenses: contract/data-loss; cost/evidence/
can-fail), neither told the author's hope; answer every P0/P1 in the text with a named failing
test; then MAX reads, then stage 1 (count only) behind VICTORY_POOL_COUNT.
One WORKBOARD line prefixed MAX-RINGPOOL-DESIGN (appended ASCII via shell).
