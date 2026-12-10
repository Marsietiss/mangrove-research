# PORT-MAP-VERIFY-1: independent code-level verification of the combine port map

2026-12-03. Review sub-agent (independent of the map's authors and of the response's author).
Read-only: no code changed, no cargo, no game, no network, no worktree edits, nothing pruned.
Deliverable: this file. Every claim below is tagged CODE (read in the pinned tree), UNVERIFIED
(could not determine), or a ruling on a map claim (CONFIRMED / REFUTED / PARTIAL).

## 0. Baseline discipline, method, sources

TARGET PIN: mangrove/zero-copy 6210d1f9 (full 6210d1f9e4c5d2315eb09f820b12ba1750aec6c9),
"docs: road artifact test kit, OP-10 corrected". Resolves in the zero-copy worktree.

HEAD AT VERIFICATION: 92670e84d ("docs: response to the combine port map"). Branch zero-copy,
worktree clean (git status empty).

DRIFT PIN -> HEAD: `git diff --stat 6210d1f9..HEAD` = TWO files, both docs
(docs/findings-exchange.md +133, docs/port-map-response.md +137). `git diff 6210d1f9..HEAD --
crates/ apps/` is EMPTY. Therefore every code line cited below is IDENTICAL at the pin and at
head; the working tree equals the pin for all crates/apps files. The "drift at head" column is
"none" for every code citation, proven by the empty diff, not assumed.

THE L5 MERGE IS AN ANCESTOR OF THE PIN, not after it: `git merge-base --is-ancestor 6622266e6
6210d1f9` succeeds (6622266e6 "merge: PB-14 span gate verified in place", and a676ef820 "docs:
record the first L5 result", both precede 6210d1f9). So the map's line numbers were already
taken post-L5. The response's P1-1 phrasing ("the branch has SINCE carried the L5 merge and
a676ef820 and later") is stale: the pin already contains them; only two docs commits follow.
The code baseline can be frozen at 6210d1f9 == head (code). See section 8, item 8.

METHOD: because the code diff is empty and the worktree is clean, working-tree reads ARE reads
of 6210d1f9. Line numbers were taken with grep -n / read at those paths and cross-checked against
the pin via the empty-diff proof. No moving target was used.

SOURCES USED (per the holy-grail rule, with reasons):
- Contracts: docs/contracts/zero-copy.md in the zero-copy worktree (PB-1..22, section G). This is
  the kit-derived contract set (kit 10.0.26100.9661, own words, rule ids). Read in full. PB-13 is
  the only H_Lim it declares. No kit text is reproduced here.
- Notes graph (graphify-notes): queried "port map combine host pool OP-9 verification zero-copy";
  returned ZEROCOPY-OWNERSHIP-ROADMAP, POOL-COUNT-REVIEW-1, the zero-copy.md contract node. Nothing
  contradicting this verification; the port-map history is on the board (lines 2917, 2920).
- WORKBOARD.md tail + grep "port-map": the map was attached 00:4x and reviewed as a DOCUMENT 00:5x
  (proceed planning + count-only, hold live placement). This task is the code-level pass that
  review explicitly deferred.
- graphify-code: NOT used for line numbers. Its snapshot (docs/graph/src-current, c651a290e) is of
  the max/exp2 tree, a DIFFERENT lineage from this cool_fox-import zero-copy branch; symbols like
  try_open_low_l0_dma / placeonion / ringbook are not authoritative there. Git-pinned reads are the
  correct tool for this branch. Reason recorded per source.
- Kit (GDKX): consulted THROUGH the contract doc (PB rules cite the kit ids). No direct kit grep was
  needed: every question here is about OUR code, not a console guarantee the contracts do not
  already name. No kit binary run, no kit text copied.
- Exa: NOT used. Every claim verified is a local code/contract fact; there is no external driver or
  D3D12 behaviour claim in the map that needs web evidence. The one host-behaviour unknown (can two
  heaps open on one range) is labelled U_Lim and would be settled by a local host/card test, not by
  a web search. Reason recorded per source.

PATHS: repo-relative to the zero-copy worktree root. No local user paths, no personal handles, no
kit text, no em dashes.

## 1. Per-citation verification table

Claimed line = the map's (or response's) citation. Actual = line at 6210d1f9 (== head, code).
Drift = none for all code rows (empty diff, section 0). "What is there" is the CODE fact.

| # | Citation (claimed) | Actual at pin | Drift | What is there (CODE) | Ruling |
|---|---|---|---|---|---|
| 1 | victory-gpu/src/lib.rs: mod placeonion ~73 | 73 | none | `mod placeonion;` (71 mod inplace, 75 mod placegarlic, 120 mod shadow, 153 mod upload, 161 pub mod ringbook) | CONFIRMED exact |
| 2 | upload.rs: reserve(len) 138, fixed [4 GiB, 2^37) write-watched | 138 | none | `pub(crate) fn reserve(len: usize) -> Option<usize>`; requirements Lowest 1<<32, Highest (1<<37)-1 (148-149); MEM_RESERVE\|MEM_COMMIT\|MEM_WRITE_WATCH, PAGE_READWRITE (162-163). No flags/protection/range parameters | CONFIRMED |
| 2b | upload.rs has NO allocate-in-window helper taking flags/protection/address range | fn list | none | Whole-file fns: low 40, gap 46, reserve_early 74, from_early 124, reserve 138, Upload::new 172, Drop 224, block 236, tests. None takes flags/protection/highest. The flags/protection/range allocator is xmem.rs's VirtualAlloc2 path (145-153, 216-228), in victory-hle, not a victory-gpu upload helper | CONFIRMED (for upload.rs) |
| 3 | placeonion.rs: site_rva 581, "probably an offset in our own exe (unverified)" | 581 | none | `pub(crate) fn site_rva() -> u64`: GetModuleHandleW(null) = OUR exe module, GetModuleInformation -> [base, base+SizeOfImage), RtlCaptureStackBackTrace(2, 8 frames), returns (ip - base) for the first ip inside OUR exe module, else 0 (582-608). It is a HOST call-site offset in our own exe, NOT a guest caller RVA. Guest code is recompiled and runs in our process; IPs outside the exe module return 0 | CONFIRMED; the map's UNVERIFIED is SETTLED: own-exe offset |
| 4 | xmem.rs: XMemVirtualAlloc 137-304 | 137-304 | none | `pub extern "system" fn XMemVirtualAlloc(base, size, kind, flags, protect)` spans 137-304 exactly | CONFIRMED exact |
| 4b | xmem.rs: address_range at 144 | 144 (call), fn 126-135 | none | 144 `let (lowest, highest) = address_range(flags);`. fn address_range 126-135: flags & ADDRESS_32BIT(=4, :109) -> (0, u32::MAX); else (1<<32, (1<<min(bits, TITLE_TOP_BITS=37))-1) | CONFIRMED |
| 5 | xmem.rs: title_virtual_free 2698, lowprivate check 2702 | 2698, 2702 | none | 2698 `extern "system" fn title_virtual_free`. 2702 `if lowprivate::any() && lowprivate::refuses_free(&physical(), address, size)`. Split/coalesce no-op return 1 at 2712-2714 (keeps the run private + its GPU-RO record). Plain release/decommit of a private run REFUSED: SetLastError(ERROR_INVALID_PARAMETER), return 0 (2716-2717) | CONFIRMED exact |
| 6 | xmem.rs: XMemMapPhysicalPages 1586, "before physical()/lowprivate (1591)" | fn 1586; 1591 is `let base` | none | 1586 fn start. 1591 = `let base = address as usize;`. physical() at 1602. lowprivate block 1610-1624 (same -> return address 1618-1620; clear 1621). lowprivate::make 1648-1650. The map's inner line 1591 is NOT physical()/lowprivate | PARTIAL: fn line correct, inner annotation off (physical() 1602, lowprivate 1610+) |
| 7 | xmem.rs: scatter 1997 | 1997 | none | `fn scatter(wanted: &[(usize, usize)]) -> bool`; groups ops, lowprivate::clear for private runs at 2032-2036, map_first 2039, split(op.at, PAGE) 2246. Export XMemMapPhysicalPagesScatter at 1744 | CONFIRMED |
| 8 | xmem.rs: VirtualProtect not hooked at all | exports 2748-2763 | none | module() exports VirtualFree (title_virtual_free), XMemAlloc/Free/AllocDefault/FreeDefault, XMemAllocatePhysicalPages, XMemFreePhysicalPages, XMemMapPhysicalPages, XMemMapPhysicalPagesScatter, XMemVirtualAlloc, XMemVirtualQuery, XMemGetWorkingSetStatistics, XMemTransferMemory. NO VirtualProtect export. VirtualProtect appears only as an internal host call (xmem 444, lowprivate 288/314, dstorage 2977) and in tests. No XMemVirtualProtect anywhere | CONFIRMED |
| 9 | "Piece commits (kind 0x20406000) are already no-ops in both trees" | constant ABSENT | none | grep 0x20406000 / 0x2040_6000 / 20406000 over the WHOLE worktree (crates, docs, apps): ZERO hits. PAGES_64K = 0x2040_0000 (98-101). Nearest real no-ops: XMemVirtualAlloc MEM_REPLACE_PLACEHOLDER return base (168-173); XMemMapPhysicalPages lowprivate::same return address (1618-1620); title_virtual_free split/coalesce return 1 (2712-2714). A 64K-reservation commit WITHOUT REPLACE_PLACEHOLDER is NOT a no-op (goes to VirtualAlloc2; comment 161-165 says it would fail) | REFUTED as literal for OUR tree (no such kind, no no-op keyed on it); UNVERIFIED for theirs |
| 10 | shadow.rs: lookup_with 10505, placeonion call 10548, insert between 10544 and 10548 | 10505, 10548 | none | 10505 `fn lookup_with(address, len, any, make)`. 10544 `let len = entry.end - key.0;`. 10545-10547 comment. 10548 `if let Some(placed) = crate::placeonion::placed_for(key.0, len)`. Buffer-path home order: onion 10548, garlic 10557, inplace 10571, wc_bar/home 10581-10582, copy make 10599 | CONFIRMED exact |
| 11 | shadow.rs: loose 11046, fast-path key 11067-11069 | 11046, 11067-11069 | none | 11046 `fn loose(address, end, unsized_ask, any)`. 11047 cell = window_of(..WINDOW); 11048 named = window_of(..window()). 11067 fast-path guard, 11068 LOOSE.read(), 11069 map.get(&named). The KEY (named/cell) is computed at 11047-11048; 11067-11069 is the fast-path READ. A window clip must adjust named/cell too or the fast path returns an unclipped window | CONFIRMED (with the key-location precision) |
| 12 | shadow.rs: window clip point 11086 | 11086 | none | 11075-11086 select (start, len) (tails / holder / named); 11086 = `};` closing that selection; 11087 map.get(&(start,len)). Clip after 11086, before 11087, is the right place | CONFIRMED |
| 13 | shadow.rs: homes ordering 11093, place_for first, winaudit Made::Placed | 11093 | none | 11093 `crate::inplace::place_for(start, len, true)` is the FIRST home in loose; 11102 placeonion; 11112 placegarlic. winaudit::window_made(.., Made::Placed) at 11097 and 11106. NOTE: window path order (inplace FIRST) is the REVERSE of the buffer path (onion FIRST, 10548 vs 10571). See P0-1 | CONFIRMED; ordering inconsistency noted |
| 14 | shadow.rs: Shadow::placed 6204, placed_card 6222 | 6204, 6222 | none | 6204 `fn placed(placed: crate::inplace::Placed, start, len, window) -> Shadow`; sets place = InPlace{heap: Some(placed.heap), bias} (6213). 6222 `fn placed_card(buffer, gpu, start, len, window, bias)`; sets place = InPlace{heap: None, bias} (6231). Both subtract LIVE that new() added (balanced) and set watched = NOT_WATCHED | CONFIRMED exact |
| 15 | shadow.rs: try_open_low_l0_dma 10698 | CALL SITE 10698; def 1356 | none | 10698 `let l0_dma = try_open_low_l0_dma(start, len, allow_uav);` INSIDE copied_buffer (fn 10686), the copy-FALLBACK path. Definition `fn try_open_low_l0_dma` 1356; `fn try_open_low_l0_dma_on` 1382. The map's 10698 is the call site, not the definition | CONFIRMED as call site (imprecise as a definition pointer); the hazard is real, see P0-1 |
| 16 | inplace.rs: title_memory_freeing 183-188 | fn 183-194 | none | 183 `pub fn title_memory_freeing(at, len)`. 187 crate::placeonion::freeing; 188 crate::placegarlic::freeing. 189 early return if STATS[0]+STATS[2]==0. 192 in_place_let_go; 193 STATS[7]. The map's 183-188 covers the signature + the two freeing calls; the body extends to 194 | CONFIRMED (range slightly short) |
| 17 | inplace::Placed "identical in both trees" | struct 107-114 | none | `pub(crate) struct Placed { buffer: ID3D12Resource, heap: ID3D12Heap, gpu: u64, bias: u64 }`. OUR side confirmed. "Identical in both trees" cannot be checked (their tree unavailable) | CONFIRMED (ours); UNVERIFIED (theirs) |
| 18 | inplace::gone and STATS | gone 171-175, STATS 104 | none | 104 `static STATS: [AtomicU64; 8]`. 171 `pub(crate) fn gone(window, bytes)`: at = if window {0} else {2}; STATS[at].fetch_sub(1); STATS[at+1].fetch_sub(bytes). AtomicU64 fetch_sub WRAPS on underflow (no saturating guard) | CONFIRMED |
| 19 | host/card_steps.rs: holder 921 refuses a placed range | fn 907, line 921 | none | 907 `fn holder(writers, from, to) -> Result<Arc<Shadow>, &str>`. 921 `if shadow.in_place() \|\| from < start \|\| to > start+len { return Err("no host copy holds all of it"); }`. REFUSES (Err), does not break | CONFIRMED exact |
| 20 | host.rs: 11515 refuses a placed range | 11515 | none | 11515 `if writer.in_place() \|\| writer.buffer.as_raw() == shadow.buffer.as_raw() { return Err(NotOnCard::SameBuffer); }`. REFUSES | CONFIRMED exact |
| 21 | host/place.rs: 350-406 refuse a placed range | 350-406 | none | 350 shaders_own filters owned(.., s.in_place(), ..); 370-372 `owned = !in_place && (written \|\| (by_address && stores_kept))`; 384-394 late_size_copy; 399-406 place_copy filters `!s.in_place()`. All SKIP/REFUSE in_place, never break it | CONFIRMED |
| 22 | Garlic address block + by-address directory want the pool below 128 GiB | placegarlic 101/272-276/494-500; xmem 113-117/134; shader.rs 65 | none | placegarlic WINDOW_TOP = 1<<37 (101); adoptable requires end <= highest+1 (272-276); garlic_reservation takes highest (284); a block reserves free VA ABOVE 128 GiB so mappings land under it (494-500). xmem TITLE_TOP_BITS=37 (117), comment "MEMORY_PAGES = 2^21 pages of 64 KiB = 128 GiB; title memory above it read as 0 by shaders (#218)" (113-116); address_range caps highest at 2^37-1 (134); test title_memory_stays_within_the_by_address_directory asserts highest < 1<<37 (2781-2786). victory-shader/src/emit/shader.rs MEMORY_PAGES = 1<<21 (65) | CONFIRMED |
| 23 | switches/tests.rs: every_victory_variable_read_is_declared 258 | 258 | none | 258 `fn every_victory_variable_read_is_declared()`. UNREGISTERED = docs/switches-unregistered.txt (244), MOST_UNREGISTERED = 467 (245). Reads must be declared (launch_var! or a live switch) or on the let-be list; the list only shrinks | CONFIRMED exact |
| 24 | Placement switches read once (OnceLock), not toggled!/opted! | placeonion/placegarlic/inplace | none | placeonion: LEVEL 47, MOST 59, ON 66, SITES 81, LEN 97, all OnceLock. placegarlic: LEVEL 117, MOST 140, ON 149, OnceLock. inplace: LEVEL 61/87, MOST 96, SECTION_BY_VIEW ON 261, OnceLock. No toggled!/opted! in these modules | CONFIRMED |
| 25 | "There is no crate-wide asked_for! in his tree" | titlewrite.rs 157 | none | A FILE-LOCAL `macro_rules! asked_for` EXISTS at titlewrite.rs:157, used at 182 (VICTORY_COPY_BESIDE) and 190 (VICTORY_STORE_BESIDE). It is OnceLock-based but supports live A/B flipping via crate::ab::on(bit) under the diagnostics feature. It is NOT crate-wide (no macro_export, no pub use) and NOT used by the placement modules | CONFIRMED with nuance: no CRATE-WIDE asked_for!, but a file-local one exists |
| 26 | response P0-2: lowprivate::back is the in-tree copy-out sequence | lowprivate.rs 262-373 | none | `fn back(physical, at, keep, why) -> bool` 262-373. Full sequence present (see P0-2) | CONFIRMED exact |
| 27 | G-12: a 32-bit request (flags & 4) must not be answered above 4 GiB | xmem 109/130 | none | ADDRESS_32BIT = 4 (109); address_range returns (0, u32::MAX) for it (130). upload::reserve's window [4 GiB, 2^37) CANNOT answer a 32-bit request; the port's make must allocate below 4 GiB and honour highest | CONFIRMED |
| 28 | barpool.rs / region.rs / copysite.rs / heap_hooks.rs absent in our tree | Glob | none | Glob crates/**/{barpool,region,copysite,heap_hooks,heap_sites}.rs: NO files. lib.rs has no mod barpool. These are the contributor's modules to port | CONFIRMED absent |

## 2. P0-1: SECOND HEAP / COMPETING OWNER. Ruling: CONFIRMED (map claim and response blocker both hold)

QUESTION: can try_open_low_l0_dma open a second heap on a range a host pool owns or that fell back
to a copy? Is check ordering alone sufficient?

CODE TRACE:
- The ONLY production caller of try_open_low_l0_dma is shadow.rs:10698, inside copied_buffer
  (fn 10686). copied_buffer IS the copy-fallback path: lookup_with reaches it (10599-10600) only
  after placeonion (10548), placegarlic (10557), inplace (10571), wc_bar/home (10581-10588) all
  declined. So L0 is tried precisely WHEN a range fell back to a copy. (grep try_open_low_l0_dma(
  in shadow.rs: definition 1356, call 10698, no other caller.)
- Guards in try_open_low_l0_dma (1356-1365): low_l0_dma() switch; l0_span_allowed(start, len)
  (l0_span.rs:102-111, Verus-verified: len >= 16 MiB AND start+len <= 4 GiB, no overflow = PB-14);
  if allow_uav, buffer_has_gpu_ro (1704-1706). Then try_open_low_l0_dma_on (1382): watch::
  prepare_for_l0_dma (restores RW on stale guard pages), inplace::place_part (120-131) whose gate is
  private_whole (737-747).
- private_whole (737-747) is a PURE VirtualQuery: State==MEM_COMMIT, Type==MEM_PRIVATE,
  Protect==PAGE_READWRITE, region covers [at, at+len). It has NO owner registry, NO check for an
  existing heap, NO check against placeonion/placegarlic/inplace/lowprivate/pool books. A ported host
  pool allocation (upload::reserve-style: MEM_PRIVATE, committed, PAGE_READWRITE) PASSES it.
- inplace::open (230-240) calls OpenExistingHeapFromAddress (Region) / OpenExistingHeapFromAddress1
  (Part). Nothing in our code prevents a second open on a range that already has a heap.

CONSEQUENCE: a pool-owned range whose placement was refused (budget, switch, or a later regression)
falls back to copied_buffer -> try_open_low_l0_dma -> private_whole passes -> a SECOND heap opens on
pool memory. The per-run fallback (1418-1467, l0_candidates over watch::runs_in intersected with
GPU-RO pieces) can likewise open a heap on a SUB-RUN of the pool allocation. The pool's own heap (if
it opened one at alloc time) still stands. Two owners, two heaps, one range.

ALLOC-TIME OVERLAP (the same reservation, two homes): lowprivate::reserved (lowprivate.rs:74-94)
notes ANY reservation that is: switch on, flags & ADDRESS_32BIT, flags & GRAPHICS == GRAPHICS,
host_kind without MEM_COMMIT and with MEM_RESERVE_PLACEHOLDER, size 16..=512 MiB. The 185 MB
32-bit graphics placeholder reservation MEETS these conditions. The map's pool check ("null base and
size >= 64 MiB", inserted after address_range at xmem.rs:144) overlaps that exact reservation.
- If the pool SUBSTITUTES its address and lets the function continue (garlic-style, 213-230),
  lowprivate::reserved(at, ...) at 262 still notes the pool allocation as its substrate; a later
  XMemMapPhysicalPages inside it -> lowprivate::make (1648-1650) creates private runs INSIDE the pool
  allocation. Two homes for one reservation. The map itself says they must be mutually exclusive;
  the code confirms the overlap is real, not hypothetical.
- If the pool RETURNS EARLY at 144, it skips EIGHT downstream registrations (255-302):
  title_memory_allocated (255), track_virtual (257), note_protection (260), lowprivate::reserved
  (262), title_memory_protection / memclass (269), title_memory_onion (275),
  title_memory_write_combined (289), allocclass::note (292). memclass feeds range_is_gpu_readonly
  (1687-1698), unified_back, WC registration; allocclass feeds the allocation-class records; the
  by-address directory and track_virtual feed the GPU side. An early return blinds all of them.
  Either wiring choice is incomplete as the map states it.

ORDERING IS NOT EVEN CONSISTENT TODAY (pre-existing instance of the same class): the buffer path
(lookup_with) tries onion (10548) BEFORE inplace (10571); the window path (loose) tries inplace
(11093) BEFORE onion (11102). With VICTORY_INPLACE >= 1 and VICTORY_PLACE_ONION on, a loose window
inside an onion reservation passes inplace::place_for's cover() (which only refuses VIEW memory,
141-144) and private_whole (the onion reservation is private committed RW), so inplace opens its OWN
heap on a reservation the onion book already holds a heap for. Neither path recognizes the other's
ownership; they rely on ordering + private_whole. Whether the HOST refuses a second
OpenExistingHeapFromAddress1 on one range is U_Lim (no test found; not measured here). Our code does
not prevent it: I_Lim.

IS CHECK ORDERING ALONE SUFFICIENT? NO (CONFIRMED). Every later mapping, lookup, fallback and
retirement operation must recognize the selected owner. CONSUMERS THAT WOULD NEED TO KNOW (CODE,
file:line):
1. shadow.rs lookup_with 10505 (buffer home selection) and loose 11046 / loose_ticketed 11175
   (window home selection).
2. shadow.rs copied_buffer 10686 -> try_open_low_l0_dma 10698 / 1356 / try_open_low_l0_dma_on 1382;
   l0_candidates + watch::runs_in (the per-run fallback).
3. inplace.rs place_for 136, place_part 120, private_whole 737, open 230 (the heap-open gate itself).
4. placeonion.rs placed_for 386, title_memory_onion 248, freeing 451; placegarlic.rs placed_for 407,
   garlic_reservation 284, freeing 427.
5. inplace.rs title_memory_freeing 183 (calls onion/garlic freeing 187-188) + shadow.rs
   in_place_let_go 10407 (retirement: removes placed shadows from LOOSE and buffers, retires them).
6. watch.rs title_memory_changed 7403 (-> title_memory_freeing 7413), prepare_for_l0_dma, runs_in;
   the freed path title_memory_freed 7176 / title_memory_freed_walked_first 7305.
7. xmem.rs lowprivate::reserved 74 / inside 105 / make 380 / clear 230 / back 262 / refuses_free
   (the substrate's own owner book) and the hooks title_virtual_free 2698, XMemMapPhysicalPages 1586,
   scatter 1997.
8. Refusers that must keep refusing the RIGHT owner: card_steps.rs holder 907/921, host.rs
   from_writers 11515, host/place.rs owned 370 / shaders_own 350 / late_size_copy 384 / place_copy
   399.
9. shadow.rs home::wanted / wc_bar_wants 10581-10582; memclass records (title_memory_protection),
   allocclass::note; the by-address directory (memory.rs MEMORY_PAGES, shader.rs 65).
10. shadow.rs card_l0_dma_allows 8511 / l0_run_allowed 1618 / range_is_gpu_readonly 1687; send.rs
    l0_runs (635-663, 804-834) / deferred_l0 1049; lazy::copy_made / wcnoback::copy_made (Shadow::new
    6258-6259).

CLASSIFICATION: the missing owner registry is I_Lim (a different implementation could add one). The
host's willingness to open two heaps on one range is U_Lim (not measured). Nothing here is H_Lim.
PB-13 remains the only H_Lim. The response's P0-1 ("one authoritative owner per allocation
generation, recognized everywhere, not a precedence rule at one call site") is CONFIRMED as the
correct requirement.

## 3. P0-2: THE FALLBACK SEQUENCE. Ruling: CONFIRMED (exists in-tree; the map's wiring omits it)

DOES OUR TREE HAVE THE SERIALIZED COPY-OUT / PRESERVATION / REMAP / RETAINED-SLICES SEQUENCE?
YES. lowprivate.rs `fn back` 262-373 (CODE), the exact sequence the response names:
1. LET THE HEAP GO and wait its flights: victory_gpu::title_memory_low_private_let_go(at, len)
   (272), under PHYSICAL only, no landing lock held while waiting (comment 267-271). This is the
   error-87 cure: the heap must go before protect/release.
2. Remapping note + going-back lease (PB-10): title_memory_remapping_in (275),
   title_memory_low_private_going_back(at, len, true) (280) taken BEFORE the run leaves RUNS, held
   until freed/restored; title_memory_low_private_run(at, len, false) (282); title_memory_unmapping
   (283).
3. READ-ONLY copy-out window: VirtualProtect(at, len, PAGE_READONLY) (288) so a title store waits
   (came_back/change_done) and no write is lost during the copy.
4. COPY OUT into the section pages: copy_page(slice, at + i*PAGE, out=true) (294, fn 184-209),
   PAGES_AT entries removed (291-293), count(COPIED_OUT) (296), shown.forget (298-301).
5. VirtualFree(at, len, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER) (304) -- LEGAL because the heap is
   gone. On failure: restore guard RW (314), PAGES_AT (317-320), shown (323-326), physical.private
   (328), run back in RUNS (329), going-back note ends (332), error logged (334), return false.
6. keep=true: RE-MAP the pages as views (note_physical + map, 338-350), count(BACK) (351).
   keep=false: physical.holes.insert (361), count(LET_GO) (362), bytes kept in the pages.
7. drop(changing) (371).
Retained slices: run.slices is the recovery (XMemFreePhysicalPages drops the page-table entry,
xmem.rs:1139-1150, so the slices must be retained by the owner's book; the design's A P1-8).

DOES THE MAP'S WIRING INCLUDE IT? NO. The map's Port 1 lists placement insertion points and the
refusers, and step 6 names title_memory_freeing, but it NEVER describes a copy-out / preservation /
remap / retained-slices recovery for a pool range that is refused or regresses AFTER substitution.
CONFIRMED omission (the response's P0-2).

REFUSAL BEFORE vs AFTER SUBSTITUTION (CODE):
- BEFORE: inplace::place_for returns None (136-168) / placeonion::placed_for returns None (386-409)
  -> the caller makes a copy exactly as before (placeonion header 18-22: "Every refusal ... leaves
  the copy path of today exactly as it was and is counted"). No live bytes are in a placed backing;
  nothing to copy out. Safe.
- AFTER: the pool backing holds LIVE guest bytes. Releasing it without copy-out loses them. While a
  heap stands, VirtualProtect/VirtualFree fail with error 87 (inplace.rs 82-84, placeonion header
  27-28), so a bare release is not even possible until the heap goes; and once it goes, the bytes
  must already be in the section pages (back's step 4) or they are lost. The two operations are
  fundamentally different, as the response states. CONFIRMED.

CLASSIFICATION: error 87 while a heap stands is a host API behaviour, MEASURED (the probe), but per
the design's W1 re-label it is I_Lim (the copy-out sequence lets the heap go first; lowprivate::back
PROVES the pages can go back to a placeholder). NOT H_Lim. The missing fallback wiring is I_Lim.

## 4. P0-3: PB-18 ADMISSION. Ruling: CONFIRMED (the map's implementation list omits it; none of the three exists in production today)

WHAT EXISTS (CODE):
- ringbook.rs (VICTORY_RING_BOOK, default OFF; modes Off/Check/Live, 48-85). An OBSERVER: spans told
  by the allocator slow path / chunk take / per-pass writer (header 15-24); chunk_taken 298,
  chunk_given_back 350; epoch_violations counted RETROSPECTIVELY when a chunk is given back /
  re-taken while its recorded reader > finished_now() (315-316, 359-361). BOOK-LIVE replaces the
  write-watch ASKING for a refresh wholly inside one booked chunk with no miss; guards stay armed; a
  guard fault the book did not name marks the chunk missed and the watch is asked again (header
  6-13). live_pages 564-595 records reader = reader_now() (593-595) ONLY for refresh reads that go
  through the book. This is the map's "BOOK-LIVE ... epoch-violation count" -- CONFIRMED present.
- shadow.rs l0_epoch_class 1656-1663 (VICTORY_L0_EPOCH_CLASS, default OFF) + l0_epoch_permits(stable)
  1678-1680 (returns stable). card_l0_dma_allows 8511-8541: epoch_ok = !l0_epoch_class() ||
  l0_epoch_permits(l0.stable.load()) (8528). declare_l0_stable 8415-8417 is #[allow(dead_code)]
  ("the classifier's test and a future proven-stable source (WT-A1) declare it"); NOTHING in
  production calls it. L0Dma.stable is initialized false (1415, 1465) and never set true in
  production. So the classifier is infrastructure only: with it ON and no declarations, every direct
  run fails closed to the snapshot path (L0 effectively off); with it OFF (default), epoch_ok = true
  and the direct route is gated ONLY by l0_run_allowed (1618-1639: has_heap, !changes_only,
  !send_changed, GPU-RO or !allow_uav&&!written, inside span). There is NO PB-18 epoch term in
  l0_run_allowed.
- send.rs snapshot discipline for the COPY path: pooled 144-154 (a flight's memory is in no pool
  until its fence, EPOCH-COUNT-1 SCOPE 4), memory 156-164, test
  a_flights_snapshot_is_in_no_pool_until_its_fence 1197. This is a TRUE snapshot (flight-private
  bytes held to the consuming fence) for the copy path.
- The DEFAULT direct L0 route: l0_runs (send.rs 635-663, 804-834) -> deferred_l0 1049-1051 -> a GPU
  copy RECORDED from the heap (live title memory) and read at execution. Per the contract PB-18, "a
  GPU copy RECORDED from live memory and read at execution is NOT a snapshot (a recorded copy is the
  measured FAIL config)". MEASURED: card canary FAIL for live L0 (contract PB-18; handoff run
  070512). So the default direct route is the measured-FAIL configuration, not an admitted one.
- Card canary / destination byte compare: a TEST harness, not a runtime GPU-side witness.

WHAT DOES NOT EXIST (CODE / UNVERIFIED where noted):
- PROSPECTIVE epoch admission for route (c): no mechanism that, BEFORE the submit call, holds a
  chunk's give-back to the reading submission's fence AND prevents title writes to the read bytes.
  ringbook only COUNTS violations after the fact. The contract PB-18(c) is explicit: "Admission is
  PROSPECTIVE ... detecting corruption is not preventing it. The book is an OBSERVER, not an
  authority, until its COVERAGE is established." CONFIRMED absent.
- LIVE-READER RECORDING for chunks read through the WATCH: live_pages records a reader only for
  book-read refreshes; the contract names "chunks read through the watch record no reader" as a
  coverage gap. CONFIRMED absent (the watch-read path records no reader in ringbook).
- A RUNTIME GPU-SIDE WITNESS: none. The canary is a test. CONFIRMED absent.
- COVERAGE with positive controls for every take/write/give-back/release/read path: the contract
  names a third release site unhooked and requires an injected premature reuse on each path to be
  reported. Not established in code. UNVERIFIED as complete; the contract states it is not.

WHAT MUST BE BUILT BEFORE LIVE CONSUMPTION COULD BE ENABLED (contract PB-18(c), PB-15):
a prospective preventing mechanism (give-back held to the consuming fence + write prevention over
the read bytes, protection lifetime to the fence); atomic protect-then-check-then-record (no
check-then-protect gap); coverage enumeration of every chunk path with a positive control each;
cross-check against an independent detector (card canary / destination byte compare), canary FAIL
while the book reports 0 = coverage gap, route closed; the reader-vs-finished boundary pinned by a
test; and the event-ladder rung named per count. The map's implementation list includes NONE of
these. CONFIRMED omission (the response's P0-3). The response is right that "an argument plus a test
is not enough if admission is retrospective or the witness is the guard log" (the guard log is blind
to writes while a page is open, contract + map's own heap-hook finding).

CLASSIFICATION: route (c) is U_Lim (NOT MEASURED, NOT ADMITTED, per the contract). The missing
admission/witness machinery is I_Lim (buildable). The default live route's measured canary FAIL is
MEASURED, not H_Lim. PB-13 stays the only H_Lim.

## 5. P0-4: NO-OP SEMANTICS. Ruling: CONFIRMED (the distinction is real; the map's wiring is unsafe as written for physical map / scatter, incomplete for protect / release, and the early-return skips registrations)

Per intercepted operation, VIRTUAL BOOKKEEPING vs PHYSICAL-BACKING LIFETIME / CONTENT, from code and
contracts:

(a) SPLIT / COALESCE (title_virtual_free 2712-2714). VIRTUAL BOOKKEEPING. The no-op returns 1 and
keeps the run private + its GPU-RO record. Comment 2719: "Splitting and joining placeholders changes
nothing they show." PB-17 (MEASURED, REVERSED 12-02) explicitly blesses this: the no-op KEEPS the
standing run's GPU-RO record because range_is_gpu_readonly needs it; clearing it makes the gate
refuse every run (safe, no gain). Inserting a pool check BEFORE 2702 that returns 1 also skips
2720-2731 (title_memory_freed / write_combined_released / protection_freed), so the records are kept,
matching the lowprivate precedent ([foxhound #413](https://github.com/readmet3xt-lab/foxhound/issues/413)). DEFENSIBLE for a pool, PROVIDED the pool keeps its
one-allocation shape (PB-6: a heap span must lie in ONE allocation). Caveat: the title's later
MEM_RELEASE of a "coalesced" placeholder expects one region; the pool must keep its shape coherent.
Classification: virtual bookkeeping, no-op preserves observable bytes. KEPT (PB-17).

(b) PHYSICAL MAP (XMemMapPhysicalPages 1586). PHYSICAL BACKING + CONTENT, not pure bookkeeping. The
call CHANGES what bytes the address shows (maps physical pages). The map's wiring "return the address
for a pool range" (before physical()/lowprivate) is a BLANKET no-op. That DROPS the new pages' bytes:
the title relies on the map to show the new physical pages. Our own substrate no-ops ONLY the
IDENTICAL mapping: lowprivate::same (213-222, same_page = Arc::ptr_eq(section) && index equal) used at
1618-1620 ("the same mapping again changes nothing"); a DIFFERENT mapping goes through clear (back to
views, with copy-out) or make. The 185 MB reservation DOES receive physical-page maps (that is the
substrate's purpose: reservation placeholder -> map pages -> private runs). So a pool that answers
that reservation MUST, on a physical map: no-op only if the pages are already shown (same-page
check), else COPY the new pages' bytes INTO the pool, else refuse/fall back via the copy-out
sequence. The map states none of these. GAP (CONFIRMED). XMemFreePhysicalPages (1139-1150) drops the
page-table entry: physical lifetime; the pool's private bytes would go stale on a later remap unless
copied in. The retained-slices recovery (P0-2) is the other half.

(c) SCATTER (scatter 1997, XMemMapPhysicalPagesScatter 1744). Same class as (b): per-page physical
mapping. "Drop pool addresses" (the map) avoids touching them, but DROPS the content update for those
addresses. Today scatter would lowprivate::clear private runs (2032-2036) and split(op.at, PAGE)
(2246); on a pool's private committed allocation with a heap standing, the split/map would FAIL
(error 87) rather than silently corrupt, so the title would see a failure (observable deviation).
Dropping the addresses avoids the failure but loses the new pages' bytes. Same same-page / copy-in /
refuse qualification needed. GAP (CONFIRMED).

(d) PROTECT (VirtualProtect). NOT HOOKED (exports 2748-2763, confirmed). The title's VirtualProtect on
a pool range with a heap standing fails with error 87 (inplace 82-84, placeonion 27-28). Protection
is observable: the title relies on RO/RW for its own write tracking and on the GPU access bits; our
memclass/unified_back/WC/range_is_gpu_readonly read the ASKED protection (note_protection 260,
title_memory_protection 269, the RAW asked bit before masking, comment 277-287). A no-op protect
export must STILL RECORD the asked class even if the host protection stays RW (the lowprivate
pattern), or those consumers go blind. The map says "add an export only when the switch is on"
(contributor's 4179-4197, exported only with SOFT_VIEWS) but gives NO semantics for what the no-op
records or how error 87 is avoided. PARTIAL GAP (CONFIRMED). Classification: error 87 is I_Lim (the
heap can go first, P0-2); the recording is virtual bookkeeping that MUST be kept.

(e) PIECE COMMIT kind 0x20406000. The constant is ABSENT from our tree (section 1, row 9). The claim
"already no-ops in both trees" is REFUTED as literal for ours; UNVERIFIED for theirs. The nearest
real no-ops are the REPLACE_PLACEHOLDER return-base, lowprivate::same, and split/coalesce. A 64K
commit without REPLACE_PLACEHOLDER is NOT a no-op here.

(f) THE ALLOC INSERTION ITSELF (xmem.rs:144, "return our address"). An EARLY return skips the eight
registrations listed in P0-1 (255-302). Garlic avoids this by SUBSTITUTING `at` and CONTINUING
(213-230), so all downstream registrations run on the placed address. The pool port must do the same
(substitute and continue, or run the registrations explicitly), not return early. GAP / precision
(CONFIRMED). This is a P0-4-class observability gap: the console-visible class/protection records and
the GPU-side directory must still be populated for a pool range.

SUMMARY: split/coalesce = virtual bookkeeping, no-op defensible (PB-17). Physical map / scatter =
physical backing + content, blanket no-op UNSAFE (needs same-page qualification or copy-in or
refuse+copy-out). Protect = not hooked, no-op must record the asked class. Release/decommit of a pool
range is NOT covered by the map's free wiring (only split/coalesce named); in our tree lowprivate
refuses those for ITS runs (2716-2717), but a pool range outside lowprivate would reach VirtualFree
(2737) -> error 87 with a heap, or frees the pool backing without one. The response's P0-4
("distinguish VIRTUAL ALLOCATION BOOKKEEPING from PHYSICAL-BACKING LIFETIME") is CONFIRMED as the
correct requirement, and the map as written does not meet it for (b), (c), (d), (f).

## 6. THE Drop / STATS FINDING. Ruling: CONFIRMED, and STRONGER than the map states (it already happens for placeonion today)

MAP CLAIM: "His Shadow::placed (6204) takes it unchanged, but Drop then calls inplace::gone and wraps
inplace::STATS below zero. Use his placed_card (6222, heap None, the pool owns the heap), passing the
GPU address of start."

CODE:
- impl Drop for Shadow (shadow.rs 5184). At 5197-5204: if self.place is Some, then
  `if place.heap.is_some() { crate::inplace::gone(self.window, self.len); }` (5201-5202), then
  return (5204) BEFORE the LIVE subtraction. So a placed shadow with a heap calls gone on drop.
- inplace::gone (171-175): STATS[at].fetch_sub(1), STATS[at+1].fetch_sub(bytes), at = 0 (window) or
  2 (buffer). AtomicU64 fetch_sub WRAPS below zero (no saturating guard).
- inplace::STATS is incremented ONLY in inplace::place_for (153-154) on a successful place_part.
- placeonion::placed_for (386-409) returns crate::inplace::Placed { buffer: clone, heap: clone,
  gpu: placement.gpu + bias, bias } and increments ONLY its OWN STATS[SERVED] (401). It NEVER calls
  inplace::place_for and NEVER adds inplace::STATS.
- lookup_with 10549 and loose 11103 build Shadow::placed from a placeonion Placed (heap Some).
THEREFORE: every onion-placed Shadow that drops calls inplace::gone, subtracting STATS that were
never added -> UNDERFLOW. This is NOT only a hazard for a ported barpool Placed; it is ALREADY LIVE
for placeonion placements in the pinned tree. CONFIRMED, stronger than the map's framing.

CONSEQUENCES (CODE):
- The budget check inplace::place_for 145: `STATS[1] + STATS[3] + len > most()`. After one onion
  shadow drops, STATS[1] or STATS[3] wraps to a huge value -> the check is permanently true -> ALL
  future inplace placements are refused (silent, counted as OverBudget STATS[6]). An onion placement
  thus poisons the inplace budget.
- title_memory_freeing 189 early return `STATS[0] + STATS[2] == 0` never fires once wrapped.
- say() (197-214) prints absurd window/buffer counts and MB (s[1]>>20 etc.).
- LIVE counters are balanced (placed subtracts what new added, 6209-6210; Drop returns before the
  LIVE sub for placed, 5204), so LIVE is NOT corrupted. The corruption is confined to inplace::STATS.

placed_card IS THE CORRECT ALTERNATIVE (CONFIRMED): placed_card sets place = InPlace{heap: None}
(6231); Drop's `if place.heap.is_some()` is false -> gone is NOT called -> no STATS subtraction. The
pool owns its heap elsewhere (its own book + a freeing hook alongside placeonion::freeing /
placegarlic::freeing in title_memory_freeing 187-188). The map's recommendation is right.

PRECISION ON "passing the GPU address of start" (CODE): Shadow::gpu(address) = self.gpu + (address -
self.start) (6152-6153), NO bias added. Shadow::offset(address) = address - self.start + place.bias
(6196-6197). placed_card stores the passed gpu verbatim as self.gpu (6224). So passing the GPU
address of START makes gpu() correct, and bias must STILL be passed for offset() to be correct
(buffer-relative). The map's instruction is therefore CORRECT for gpu() provided bias is also passed.
Note: garlic's own call (10558, 11113) passes placement.gpu = the GPU address of the reservation BASE
(placegarlic placed_for 420 returns gpu: placement.gpu, bias: start - placement.at), NOT the GPU
address of start; that is correct for offset()-based consumers and for bias == 0, but gpu() on a
garlic shadow with bias > 0 would be short by bias. Whether any gpu() consumer actually hits a
bias > 0 garlic window shadow is UNVERIFIED (not traced to a bind site here). This is a precision
note on the existing garlic convention, not a defect in the map's instruction (which is the safer
convention). The port should pass gpu = GPU address of start AND bias = start - pool_base.

CLASSIFICATION: the STATS underflow is an I_Lim bug (fixable: count onion placements in inplace::
STATS, or route them through placed_card / a heap-None variant, or make gone saturating). NOT H_Lim.

## 7. WHAT THE MAP GOT RIGHT (worth stating plainly)

- The insertion points are real and well identified: lib.rs:73, upload.rs:138, placeonion.rs:581,
  xmem.rs:137-304/144/2698/2702/1586/1997, shadow.rs:10505/10548/11046/11086/11093/6204/6222/10698
  (call site), inplace.rs:183-188, card_steps.rs:921, host.rs:11515, place.rs:350-406,
  switches/tests.rs:258. All CONFIRMED at the pin (section 1).
- site_rva is an own-exe offset (the map's UNVERIFIED guess was right; now SETTLED, CODE).
- The refusers REFUSE rather than break a placed range (holder 921, host.rs 11515, place.rs
  350-406): CONFIRMED. A ported pool that produces in_place shadows inherits these refusals correctly.
- Garlic's address block and the by-address directory require < 128 GiB: CONFIRMED (WINDOW_TOP
  1<<37, TITLE_TOP_BITS 37, MEMORY_PAGES 2^21 x 64 KiB).
- G-12 (flags & 4 must be answered below 4 GiB; upload::reserve cannot): CONFIRMED.
- Placement switches are OnceLock, not toggled!/opted!: CONFIRMED.
- The two homes for the SAME 185 MB reservation must be mutually exclusive: CONFIRMED at code level
  (lowprivate::reserved conditions overlap the pool's target reservation, P0-1).
- try_open_low_l0_dma could open a second heap on a pool range that fell back to a copy: CONFIRMED
  (the call IS in the fallback path, and private_whole has no owner check, P0-1).
- BOOK-LIVE / epoch-violation count / ring hooks present: CONFIRMED (ringbook.rs).
- lowprivate::back is the in-tree copy-out sequence: CONFIRMED (262-373).

## 8. WHAT IS WRONG, STALE, OR IMPRECISE IN THE MAP (and one item in the response)

1. try_open_low_l0_dma "shadow.rs:10698" is the CALL SITE inside copied_buffer, not the definition
   (1356, _on 1382). The hazard pointer is correct; a reader looking for the guards at 10698 finds
   the call, not the gate. Imprecise, not wrong.
2. XMemMapPhysicalPages "before physical()/lowprivate (1591)": 1591 is `let base = address as
   usize;`. physical() is at 1602, the lowprivate block at 1610-1624, make at 1648-1650. The inner
   line annotation is off by ~11-57 lines. The function line 1586 is correct.
3. "Piece commits (kind 0x20406000) are already no-ops in both trees": the constant 0x20406000 does
   not exist anywhere in our tree, and no no-op keyed on it was found. REFUTED as literal for ours
   (UNVERIFIED for theirs). The real no-ops are REPLACE_PLACEHOLDER return-base, lowprivate::same,
   and split/coalesce. Do not port against a kind value our tree does not handle.
4. "There is no crate-wide asked_for!": true crate-wide, but a FILE-LOCAL macro_rules! asked_for
   exists (titlewrite.rs:157, used for COPY_BESIDE/STORE_BESIDE, with live A/B under diagnostics).
   Nuance: a porter grepping asked_for! will find it; it is not crate-wide and not a placement
   switch. Not a blocker.
5. placed_card "passing the GPU address of start": correct for gpu() (6153) but bias must ALSO be
   passed for offset() (6197). Garlic's own call passes the BASE gpu address, a different convention.
   Precision note (section 6); the map's instruction is the safer one if bias is also passed.
6. The free wiring (step 4: "return 1 for a split/coalesce inside a pool") covers ONLY split/coalesce.
   Plain MEM_RELEASE / MEM_DECOMMIT of a pool range, and VirtualProtect semantics, are not wired. In
   our tree lowprivate refuses release/decommit of ITS runs (2716-2717); a pool range outside
   lowprivate reaches VirtualFree (2737) -> error 87 with a heap, or frees the pool backing without
   one. GAP (feeds P0-4).
7. The physical-map / scatter no-ops ("return the address for a pool range", "drop pool addresses")
   lack the same-page qualification (lowprivate::same precedent) or a copy-in / refuse+copy-out. As
   written they DROP the new pages' bytes. GAP (feeds P0-4). The alloc insertion "return our address
   right after address_range" would, if implemented as an early return, skip eight downstream
   registrations (255-302); it must substitute-and-continue (garlic-style) or run them. GAP.
8. RESPONSE P1-1 phrasing is stale: "the branch has SINCE carried the function-scoped L5 merge and
   the published corrections (a676ef820 and later)". The L5 merge 6622266e6 and a676ef820 are
   ANCESTORS of the pin 6210d1f9, not after it. Only two DOCS commits (78e13fe46, 92670e84d) follow
   the pin; code is identical. The integration baseline can be frozen at 6210d1f9 (code) == head
   (code). The requirement to freeze the CONTRIBUTOR's uncommitted source still stands (their side is
   unidentifiable from here).
9. The map's Port-1 step-5 window clip "after 11086 (and the fast-path key at 11067-11069)": the KEY
   (named/cell) is computed at 11047-11048; 11067-11069 is the fast-path READ. A clip applied only
   after 11086 leaves the fast path (11069 map.get(&named)) returning an unclipped window. The clip
   must adjust named/cell at 11047-11048 too. The map acknowledges the fast path but the line
   annotation points at the read, not the key computation. Precision.

## 9. UNVERIFIED / U_Lim REGISTER (could not determine from here)

CONTRIBUTOR SIDE (their tree is not on this machine; no network; all UNVERIFIED):
- Their barpool.rs lines (wanted 56, host_listed 76, make 85, holds 257, place_for 288, pool_span
  398, make_host 639) and the claim make_host allocates in [4 GiB, 2^37) and ignores highest.
- Their upload::allocate_in_window_as (upload.rs:84), region::caller_rva (region.rs:442), their
  xmem.rs wiring lines (183-209, 4142-4146, 2181, 2809, 4179-4197), their SOFT_VIEWS-gated
  VirtualProtect export.
- Their 0x20406000 piece-commit no-op; "inplace::Placed identical in both trees"; their 340
  descriptor-heap store sites; their extra ring writers; their 35 -> 25 ms host-pool measurement;
  their settle finding (8-9 ms waiting on the card, 0.2-0.4 ms landing).
HOST BEHAVIOUR (U_Lim, settle by a local host/card test, not run here):
- Whether Windows allows a SECOND OpenExistingHeapFromAddress1 heap on a range that already has one
  (the code does not prevent it; the host's answer is unmeasured). If it refuses, the second open
  fails closed (Err(Some)) and L0 falls back; if it allows, two heaps reference one range and
  retirement must coordinate both. Either way an owner registry is needed (I_Lim).
- Whether any Shadow::gpu() consumer hits a garlic window shadow with bias > 0 (the garlic
  placed_card convention passes the base gpu; not traced to a bind site here).
CONTRACT-SIDE (stated by the contract, not re-derived here):
- PB-18(c) coverage completeness (the contract names a third release site unhooked and watch-read
  chunks recording no reader); the epoch route is U_Lim, NOT MEASURED, NOT ADMITTED.

## 10. LIMITATIONS CLASSIFICATION (HARD rule; PB-13 the only H_Lim)

- H_Lim: PB-13 only (GPU DMA writes bypass the CPU dirty bit; GetWriteWatch names 0; MEASURED,
  contract). NOTHING in this verification declares a new H_Lim. No impossibility is asserted.
- I_Lim (implementation, fixable at some cost): the missing owner registry (P0-1); the missing
  fallback wiring in the map (P0-2, the sequence EXISTS in lowprivate::back); the missing prospective
  admission / live-reader / GPU-witness machinery (P0-3, buildable); the unsafe blanket physical-map /
  scatter no-ops and the incomplete protect/release wiring (P0-4); the inplace::STATS underflow
  (section 6); error 87 while a heap stands (host API behaviour, MEASURED, but the copy-out sequence
  lets the heap go first, per the design's W1 re-label, so I_Lim not H_Lim).
- U_Lim (understanding, not proven impossible): whether the host allows two heaps on one range;
  PB-18 route (c) epoch legality (NOT MEASURED, NOT ADMITTED); the garlic bias>0 gpu() reachability;
  the contributor's uncommitted source state.
- A parked design is parked for its labelled class (cost/risk/unknown), never declared
  hardware-impossible. The response's HOLD on live placement is a cost/risk/unknown verdict (I_Lim /
  U_Lim), consistent with this rule.

## 11. BOTTOM LINE

The map is a accurate integration INVENTORY: nearly every cited insertion point exists at the pinned
line (section 1), the refusers refuse rather than break, and the two-homes overlap and the
second-heap hazard are real at code level. The four P0 blockers in the response are ALL CONFIRMED as
genuine code-level gaps, not document-only concerns:
- P0-1: no owner registry; try_open_low_l0_dma is called FROM the copy fallback and private_whole
  has no owner check; the alloc-time lowprivate overlap is real; ordering is inconsistent between the
  buffer and window paths. Check ordering alone is insufficient.
- P0-2: lowprivate::back (262-373) is the proven copy-out sequence; the map's wiring omits it;
  refusal after substitution loses live bytes without it.
- P0-3: no prospective admission, no watch-read live-reader recording, no runtime GPU witness; the
  ringbook is a retrospective observer; the epoch classifier is default-off with zero production
  declarations; the default direct L0 route is the measured-FAIL live config.
- P0-4: split/coalesce no-op is defensible (PB-17); physical map / scatter blanket no-ops drop
  content; protect is unhooked and a no-op must record the asked class; release/decommit and the
  early-return registrations are unwired.
The Drop/STATS finding is CONFIRMED and already live for placeonion (not just a future barpool
hazard); placed_card (heap None) is the correct alternative, with the gpu/bias precision in section 6.
WRONG/stale items: the 0x20406000 no-op claim (refuted as literal for our tree), the
XMemMapPhysicalPages inner line, the try_open_low_l0_dma definition-vs-call-site imprecision, the
asked_for! nuance, and the response's P1-1 "since the L5 merge" phrasing (the pin already contains it;
code drift pin->head is empty).
RECOMMENDATION (consistent with the response, now code-backed): proceed with integration planning and
count-only instrumentation; HOLD live placement until the port design adds (1) one authoritative
owner per allocation generation recognized by every consumer in section 2, (2) the lowprivate::back
copy-out fallback for refusal-after-substitution, (3) prospective PB-18 admission + live-reader
recording + an independent GPU-side witness with coverage positive controls, and (4) contract-
preserving semantics for physical map / scatter / protect / release (same-page qualification or
copy-in or refuse+copy-out, asked-class recording, substitute-and-continue at the alloc site). Freeze
the code baseline at 6210d1f9 (== head, code) and freeze the contributor's uncommitted source before
porting. Reproduce the 35 -> 25 ms gain on the combined baseline; do not assume it transfers.

NOT CHECKED / NOT CLAIMED: no build, no test run, no game, no card measurement was performed (the
task is read-only code verification). The contributor's tree was not read. The host two-heap
question and the garlic bias reachability were not settled. The MEASURED figures cited (card canary
FAIL for live L0, error 87 probe, 35 -> 25 ms) are taken from the contract / handoff / map, not
re-measured here.
