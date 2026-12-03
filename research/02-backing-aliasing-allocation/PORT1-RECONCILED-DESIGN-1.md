# PORT1-RECONCILED-DESIGN-1: the direct-read host pool built into our tree, every OP-9 protection carried

Design on paper. Documents only. No code, no cargo, no game, no network writes, no subagents, no
worktree edits. An independent refute follows before any build (CONDUCTOR step 3). The four
correctness additions ARE the design, not appendices. Gate 4a (the preventing mechanism) is OPEN
and named, not pretended closed.

Author: design sub-agent (reconciled Port 1), 2026-12-03. Commissioned by the user "so, we perfect
it" (board 2980), with the gate-4a authorization (opt-in pacing experiment, five deliverables,
four-arm split) carried verbatim into section 4.

## Baseline, method, sources

CODE BASELINE: `build-l5-pb14` at **8c2ad1e** (branch max/l5-pb14, base 9207eb3; the PB-14 L5 commit
extracts the L0 span predicate into l0_span.rs). `git status` clean. EVERY file:line below was
re-read in that worktree, not taken from a graph snapshot. Cross-checked against PORT-MAP-VERIFY-1
(which verified the same lines at the zero-copy pin 6210d1f9): the two baselines AGREE on every
decisive line. The L5 merge 6622266e6 is an ancestor of the pin, so 8c2ad1e and 6210d1f9 carry the
same code for the cited files. Small drifts are if-line vs return-line only (card_steps holder
refuse 921/922, host.rs SameBuffer 11515/11516, watch RESET arg 734/735); ranges are cited.

PRECISION CORRECTION found in this pass (CODE): the 185 MiB RESERVATION kind 0x42000 =
MEM_RESERVE | MEM_RESERVE_PLACEHOLDER does NOT carry the PAGES_64K bits (PAGES_2M = 0x2000_0000,
PAGES_64K = 0x2040_0000, xmem.rs:98-101), so it does NOT hit the placeholder branch at xmem.rs:166
(which requires kind & PAGES_64K == PAGES_64K). It is a MEM_RESERVE_PLACEHOLDER reservation made by
the normal VirtualAlloc2 path (xmem.rs:216), write-watch omitted because the placeholder bit is set
(xmem.rs:190-192). The PER-PIECE COMMIT kind 0x20406000 = PAGES_64K | MEM_RESERVE |
MEM_REPLACE_PLACEHOLDER DOES hit 166 -> 168 -> 171 (title_memory_protection) -> 172 (return base).
RING-ROUTE-DESIGN-1's loose ":166" cite for the reservation is corrected here. The pool gate after
address_range (xmem.rs:144) intercepts the reservation regardless of which branch it would take; the
count stage captures the RAW kind so the gate keys on the measured shape, not an assumed one.

SOURCES USED (holy-grail rule, per source):
- graphify-notes: the topic notes ARE the named input documents (RING-ROUTE-DESIGN-1 REV2 + refutes
  A/B, PORT-MAP-VERIFY-1, port-map-response, ALLOC-VERSION-WAIT-DESIGN-1 REV2,
  LATE-UPLOAD-RACE-DESIGN-1 REV2, NEXT-VERSION-REFUTE-1, HEAP-TYPE-HYPOTHESIS-1 REV2 sec 4a,
  EXPORT-LISTS-ANALYSIS-1). All read in full or in the decisive sections. The upstream verification
  documents ran the notes-graph queries and recorded their hits; I consumed those results and read
  the load-bearing notes directly. WORKBOARD.md tail + grep "PORT-MAP|PORT1|direct-read|host pool"
  (lines 2917/2920/2927/2929/2958/2962/2964/2966/2967/2974/2980) and MAX-MORNING.md read for the
  newest-wins check; nothing newer overrides this brief.
- graphify-code: NOT used for line numbers. Its snapshot (src-current c651a290e) is a different
  lineage; the brief requires verifying every cite in build-l5-pb14, so direct Read/Grep of that
  worktree was the grounded route (the same choice PORT-MAP-VERIFY and both ring refuters recorded).
- graphify-kit / kit (GDKX 10.0.26100.9661): consulted THROUGH docs/contracts/ (zero-copy PB-1..22,
  MEM, WT, CP, GX, LD), read for the rules cited below. No kit text reproduced; rule ids are our own
  paraphrase. No kit binary run.
- Exa: NOT used. Every fact here is local (our code, the kit-cited contracts, the reference package's
  reported numbers labelled THEIRS). The host behaviours the design rests on (error 87 under a
  standing heap, the by-address directory reach, cache-coherent card reads of host memory) are
  already MEASURED in-tree or in the reference runs. No web fact was needed; no network writes made.
- LOCK_ORDER.md: read header (line 3: proven lock-order invariants live in docs/contracts MEM/WT/GX;
  the anchor lists primitives). The decisive order fact is PB-9 + the lowprivate::back comment
  (xmem/lowprivate.rs:267-271: the let-go wait runs under PHYSICAL only, no landing lock held).

LABELS: KIT (console guarantee via a contract rule id), MEASURED (our run/canary, cited), CODE (read
in build-l5-pb14 at 8c2ad1e), THEIRS (reference package / contributor, unverified here), GUESS
(estimate). LIMITS: H_Lim / I_Lim / U_Lim per the HARD rule; PB-13 is the ONLY H_Lim this design
declares. Nothing is declared impossible; a park is a cost/risk verdict (I_Lim), never a wall.
No em dashes. No kit text, no personal handles, no local user paths (repo-relative code paths,
W-relative doc names, worktree identifiers only; game/console names allowed).

BINDING CONSTRAINTS carried (each is a design body section, not a footnote):
- G-12 NO WAIVER (sec 2 step 1, sec 3.4): a flags-7 32-bit request is answered BELOW 4 GiB, and
  below 2^37 is a SEPARATE constraint that also holds. The contributor's above-4-GiB win is a
  deviation on THEIR side, not a licence for ours.
- WHOLE REGISTERED-BUFFER ELIGIBILITY, no in-region hybrid (sec 3.4, sec 5): placed_for requires
  start+len <= placement.end(); the smallest live unit is the registered buffer. A refused piece
  filled by card copy inside the host region has no view, no write watch, and keeps the lost-write
  hazard; it is STRUCK.
- The late-write path CONSUMES the atomic per-dword CAS (LATE-UPLOAD-RACE-DESIGN-1 sec 4.1) and the
  placed-copy GPU-write declaration (ALLOC-VERSION-WAIT-DESIGN-1 sec 5.2b); it does NOT duplicate
  them (sec 3.5).
- HEAP PERFORMANCE NEVER DETERMINES LEGALITY (HEAP-TYPE-HYPOTHESIS-1 REV2 sec 4a): the four
  correctness gates bind the IMPORTED substitution too and stay OPEN regardless of any probe result.
  A favourable heap probe never unblocks the live arm (sec 3, HT-GATE-INDEP).

## 0. The problem, the route, and what "reconciled" means

THE ROUTE (OP-9, THEIRS demonstrated, CODE-verified insertion points): the title builds its upload
pool once at start (THEIRS rpool1; EXPORT-LISTS-ANALYSIS-1 confirms the reservation caller
FUN_141e86440 at call site 0x1e8649f, and the five "blocks" 1e1d03e/1e1d186/1e1d28d/1e1d36e/1e1d4db
are call sites of ONE allocator FUN_141e1cf60, DATA-level identity not verified call targets). It
reserves 185 MiB (0xb900000) as a 32-bit graphics placeholder (flags 7 = GRAPHICS(3) |
ADDRESS_32BIT(4), xmem.rs:107/109), splits it into five pieces, commits each, fills each with
physical-page maps, and registers ring+pieces3/4 as ONE 0xae00000 (174 MiB) GPU buffer at
pool+0xb00000. Our substrate answers that reservation with a placeholder + per-map private runs or
views (xmem.rs:1648-1675), so the whole buffer is never ONE allocation, private_whole fails for the
whole, and L0 falls back to one heap on the largest GPU-RO run (the 27 MiB ring). The ring-host gate
never fires (I_Lim, the G-5 root cause).

THE SUBSTITUTION: never let the five pieces exist. Answer the reservation with ONE committed host
allocation of ours, BELOW 4 GiB for the flags-7 request (and so below 2^37), opened as ONE card heap.
Turn the guest's own operations on that block into contract-preserving no-ops. The card reads the
ring where the CPU wrote it: nothing copied, nothing asked of the write watch, nothing guarded. This
is the console's own model restored for the pool (CP-A14 KIT: CPU and GPU share one address space
and one copy of graphics memory; every copy of ours is a layer artefact).

RECONCILED means: the contributor's port map (ref/mangrove-combine-port-map-20261203.md, UNTRUSTED
DATA, ideas only) is the wiring INVENTORY; PORT-MAP-VERIFY-1 confirmed its insertion points and its
four P0 gaps at code level; port-map-response.md asked for six reconciliations; RING-ROUTE-DESIGN-1
REV2 already designed the OP-9 protections (copy-out fallback, corrected window, whole-buffer
granularity, epoch witness). THIS design builds the host pool INTO our tree as the SINGLE
implementation of that substitution, carrying every protection, and adds the one gap with no built
owner (gate 4a's preventing mechanism, sec 4). Module `crates/victory-gpu/src/hostpool.rs` (our
re-implementation, ideas-only from the contributor's barpool, never copied or merged), switch
`VICTORY_HOST_POOL` (launch, OnceLock, default off = byte-identical). This SUPERSEDES the working
name placering/VICTORY_RING_SUB in RING-ROUTE-DESIGN-1 (one mechanism, one implementation, one
switch); the ring-route protections are CONSUMED verbatim, not duplicated. The owner registry is a
shared leaf module `crates/victory-gpu/src/backing.rs` co-owned with ALLOC order 1 (sec 3.1).

THE PRIZE, HONESTLY (THEIRS, not ours): the contributor's 35 -> 25 ms is at the BEACH on the
reference line (rdma1/2 host pool vs rbase1 guarded), a STACK delta not heap-only, and included
pieces 3/4 served live UNBOOKED and UNPROVEN. It does NOT transfer by assertion. OUR prize is bounded
by the count stage's measured pool share of asking + guard + compare, minus the live bus-read cost.
OUR asking is a few ms (MEASURED ~2.0-2.2 ms median of a 4.1-4.8 ms submit wait; board medians
~3.1-3.4 ms), NOT THEIRS ~4.5 ms. The pool's share is UNMEASURED until the count stage. A
pre-registered ms bar (> 1.5 ms against the ~1.2 ms noise floor) gates whether the live stage is
worth a run. REPRODUCTION REQUIREMENT: the 35 -> 25 must be reproduced on a COMBINED baseline (our
tree + the ported pool + the protections), not assumed (sec 8).

## 1. CONTRACT MAP FIRST (rule id -> what the design does -> KEPT / SILENT / UNPROVEN + its test)

The console contract is question 1. Kit 10.0.26100.9661, via docs/contracts (own words, rule ids).
Where the kit is SILENT it is named and counted/measured, never treated as licence; a title-visible
change there needs the user's sign-off. Every statement is labelled. "KEPT (target)" means a design
obligation with a named must-fail test, NOT a verified implementation (nothing here is L5).

### A. Backing identity, sharing, one allocation, ownership
| Rule | What the design does | Status | Test (must-fail named) |
|---|---|---|---|
| PB-1 backing identity = (section, gen, 64KiB offset) | the owner registry + ALLOC gen key the backing; the pool region is one private allocation, not a view | KEPT (target) | contract_pb01_two_vas_one_home (two VAs over one page resolve to one home; fails if gen dropped) |
| PB-2/PB-3 one canonical home, partial overlap falls back | the registry admits ONE owner per generation; a second home on an owned range is refused; partial overlap fails closed to copy | KEPT | contract_pb03_second_home_on_owned_range_refused (sec 3.1 must-fail) |
| PB-4 generation changes on destroy/recreate/unmap/remap; stale lookups invalidated; handle reuse never turns an old home into a new backing | a remap bumps gen AND retires the owner entry atomically under the mapping lock (co-owned ALLOC order 1); the pool ownership is per-generation | KEPT | contract_pb04_remap_invalidates_ownership (place pool, remap, use -> refused; fails with gen check removed) |
| PB-6 heap span in ONE allocation (host, SILENT in kit, MEASURED software+card, I_Lim) | the substitution makes the live unit ONE MEM_COMMIT region by construction, so it opens as one heap | KEPT | contract_mc4_one_allocation (private_whole passes, inplace.rs:737-747; a two-allocation span refuses, inplace.rs:1574 test) |
| PB-5/PB-19 outer span expands to containing 64KiB pages, exact inner range by bias | the registered 0xae00000 buffer is served at bias 0xb00000 ONLY when the placement covers the whole key | KEPT | contract_mc4_14_registered_buffer_coverage (sec 3.4) |
| MEM-A16 (KIT one page at many addresses shows same bytes) / MEM-A14 (KIT map over mapped replaces, NULL unmaps, reservation stays) | the pool region is private, not a section view; REFUSE sharing (fail-closed); a physical map of NEW pages copies in or refuses, never silently drops | KEPT by refusal; UNPROVEN until census counts content-bearing maps | contract_mem14_a_map_shows_the_pages_it_maps (sec 3.4); contract_mc10_alias_refusal |
| MEM-A17 (KIT all mappings of one page identical cache attributes) | the region is private cached write-back (one attribute); the title asked WC for the ring, it gets cached; MAY be MEM-A8-correct (cache fixed at reserve), census reads the reserve-time protect to decide the label | SILENT or KEPT (census decides); the ~1.7x card cost is THEIRS, moves to the card-meter A/B | contract_mc9_cache_property (one attribute, no section view; PROPERTY only, not the cost) |

### B. Lifetime, fence authority, locks
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-7/PB-8 home alive until last referencing flight retires; GPU fence and CPU landing separate edges; pre-remap borrower keeps its backing | the pool heap/buffer held by the book + every referencing Shadow/list; the copy-out fallback lets the heap go and waits its flights first; an in-flight borrower keeps the old backing to its fence, a new lookup sees the new gen | KEPT | contract_pb08_borrower_keeps_backing (ALLOC T3); contract_pb07_two_edges (ALLOC T11) |
| PB-9 mapping changes serialized, lock order acyclic | the registry is a leaf RwLock; the no-ops return before physical() for the pool; the copy-out fallback serializes release/re-reserve under PHYSICAL, no landing lock held while waiting (xmem/lowprivate.rs:267-271) | KEPT | the opposite-order deadlock control (existing lock suite) |
| PB-10 going-back lease | the copy-out fallback takes the going-back note before the run leaves RUNS (the lowprivate::back pattern, xmem/lowprivate.rs:280) | KEPT | existing lowprivate lease tests |
| GX-A10 (KIT ordering statement 4 stated half: title reuses only after a fence it waited for) | the guest's OWN FENCED REUSE is the memory-reuse authority; the live read is correct PROVIDED every done signal we deliver is honest | KEPT if signals honest; the SILENT edge GX-A31 below | contract_gx10_fence_before_reuse |
| GX-A12 (KIT fence value, wait ends completed >= wanted) | fence values are told only after the card ran (MEASURED, PB23-TITLE-SYNC-1 a = no early done); the design changes no fence value | KEPT | existing fence honesty tests |
| CP-A15/CP-A17/GX-A31 (SILENT: whether frame events alone license the title to overwrite per-frame CPU-written memory an earlier frame's list reads) | the live read rests on this silence; the preventing mechanism (sec 4) makes the frame origin honest; counted (run-ahead, ladder); a title-visible pacing change needs sign-off | SILENT, UNPROVEN on our build until measured | contract_pb18_preventer_off_permits_forbidden_reuse (sec 4.3) |

### C. Fail-closed and writes
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-11 holes/scattered/multi-section/ambiguous/unresolved fail closed to copy | every refusal leaves the old path byte-identical and is counted | KEPT | contract_mc3_off_byte_identical + the refusal suite |
| PB-12/MEM-7/WT-A19 a write to a held page loses no bytes | the live read consumes the title's bytes at execution (CP-A25 duty holds because the card reads the actual memory); the put-back hazard is REMOVED for a genuinely placed range (no copy/fetch/land); the copy-out fallback preserves the bytes | KEPT | contract_pb12_13_a_title_write_survives_a_region_fallback (sec 3.2) |
| PB-13 (the ONLY H_Lim, MEASURED: GPU DMA writes bypass the CPU dirty bit, GetWriteWatch names 0) | the served GPU-RO ring has no GPU store, so no landing arises; any shader-written piece that still lands keeps DECLARED landings + compare AND the general title-wins merge (consumed, sec 3.5); a GPU-written region never graduates by CPU book alone | KEPT (handled by exclusion + declaration) | contract_pb13_dma_writer_declared (ALLOC T8); contract_pb13_placed_copy_writer_declared (ALLOC T12) |
| MEM-A29/A30 (KIT GPU read-only = no GPU store for a conforming title), LD-A12 | the live serve is only for a GPU-RO unit (or an admitted GPU-writable unit on the coherent host copy); the ring is GPU-RO (range_is_gpu_readonly, shadow.rs:1687) | KEPT | contract_mc6_epoch_witness / mc7_put_back |
| WT-A1 (KIT GUARANTEE: a title thread may write writable committed memory at any moment, no fault, no wait) | the pool region is RW private, no guards, so title writes never fault while it stands; the no-op protect keeps it RW and returns the guest's previous protection | KEPT (stricter than today's guarded substrate) | contract_wt1_title_store_during_live_serve_not_lost_no_fault |

### D. L0 eligibility, epoch, consumption ordering (the central gate)
| Rule | What the design does | Status | Test |
|---|---|---|---|
| PB-14 (L0 only on the 32-bit graphics reservation, WHOLE span exclusive end <= 4 GiB, len >= 16 MiB; machine-verified l0_span.rs:102-111) | the pool is a flags-7 32-bit request; make uses address_range(flags) ∩ below-2^37 ∩ 2 MiB alignment, so it lands BELOW 4 GiB; the old (1<<32, (1<<37)-1) window is WITHDRAWN | KEPT | contract_mem_07_a_32bit_request_returns_below_4gib (fails under the old floor) |
| PB-15 (a run goes direct only if !send_changed && !changes_only && (!allow_uav || GPU-RO) && inside span && PB-18-legal source) | the placed serve bypasses the per-run copy gate; the GPU-RO record is kept through the substitution (PB-17); the PB-18-legal term is the preventing mechanism + witness (sec 4), NOT l0_run_allowed alone (shadow.rs:1618-1639 has no epoch term) | KEPT for GPU-RO once admission closes | contract_mc6_epoch_witness |
| PB-16 restore RW before opening | the region is committed RW from the start, no RO views inside | KEPT by construction | private_whole passes (inplace.rs:737-747) |
| PB-17 (placeholder coalesce inside the reservation is a no-op that KEEPS the standing run's GPU-RO record; REVERSED 12-02) | the split no-op keeps the ring's GPU-RO record (the early return does not call title_memory_freed, xmem.rs:2712-2714) | KEPT | contract_pb17_split_keeps_gpu_ro_record (a split that clears the record must fail) |
| PB-18 (FLIGHT-SNAPSHOT / source-epoch, TEXT FROZEN; admission PROSPECTIVE, atomic, coverage-proven) | THIS IS THE ROUTE'S CORRECTNESS GATE. The direct-read live read is legal only by (a) snapshot, (b) immutable, or (c) admitted epoch. The ring is NOT immutable (the title rewrites GPU-RO slots). (c) requires a PREVENTING MECHANISM before enable (sec 4) + the live-route reader point + write-before-fence counter + GPU readback canary (sec 3.3). A retrospective count is evidence, never a licence. The default direct L0 route is the MEASURED-FAIL live config (card canary FAIL run 070512); the pool's live serve is NOT admitted until the gate closes | UNPROVEN (route (c) NOT MEASURED, NOT ADMITTED); the gate is a DEPENDENCY of enabling live consumption | contract_pb18_20_early_origin_tick_makes_live_arm_refuse; contract_pb18_21_in_place_rewrite_counted; contract_pb18_22_live_route_records_reader; contract_pb18_23_gpu_readback_canary_sees_stale_read; contract_pb18_preventer_off_permits_forbidden_reuse |
| PB-20/21/22 (WC raw bit; WC_BAR=3; asking coalesces per reservation) | the direct read asks NOTHING for the served unit; the WC raw bit is still noted (xmem.rs:288-289) | KEPT / not-applicable | contract_asking_ms_for_unit_zero (with its instrument-live positive) |

### E. The intercepted operations (contract-preserving no-op semantics, sec 3.4)
| Rule | What the design does | Status | Test |
|---|---|---|---|
| MEM-A14 (KIT map replaces) | physical map / scatter carry backing AND CONTENT: no-op ONLY the identical mapping (lowprivate::same precedent, xmem/lowprivate.rs:213-222 used at xmem.rs:1618-1620); a DIFFERENT mapping copies in or refuses+copy-out, never drops the new pages' bytes | KEPT | contract_mem14_a_map_shows_the_pages_it_maps; contract_mem19_14_scatter_filters_per_address |
| MEM-A8 (KIT cache mode fixed at reserve) | the protect no-op keeps the host RW but RECORDS the asked class (title_memory_protection / note_protection, xmem.rs:260/269); the cache deviation may be MEM-A8-correct | KEPT (recording); SILENT (cache, census decides) | contract_mem10_14_protect_returns_guests_previous_protection |
| WT-A14 (SILENT concurrent access during a mapping change) | the copy-out fallback makes the sub-range RO for the copy window; a title store waits via came_back (bounded ~1 s, watch.rs:6833); counted | SILENT, counted | existing came_back tests |
| G-12 (flags & 4 must be answered below 4 GiB; xmem.rs:109/126-135) | make honours address_range(flags), highest, alignment; below 4 GiB for flags 7; below 2^37 ALSO holds (separate constraint) | KEPT, NO WAIVER | contract_mem_07_a_32bit_request_returns_below_4gib |
| Frame pacing GX-A21/A22/A23/A25/A26/A31 (SILENT on memory reuse) | the preventing mechanism (sec 4) is OPT-IN, default 0 unchanged; no default flip proposed; sign-off asked | SILENT, sign-off | contract_pb18_preventer_off_permits_forbidden_reuse + the four-arm cost A/B |

SILENT rules counted (title-visible change needs sign-off): (1) GX-A31/CP-A2/CP-A17 the live read at
execution, legal only if no early done licenses reuse (run-ahead + ladder counted, sec 4); (2)
MEM-A17 cache deviation (census reads reserve-time protect); (3) WT-A14 give-back RO window (the
copy-out fallback, counted); (4) frame pacing (sec 4, opt-in, sign-off); (5) the map/protect/split/
release no-ops (a host implementation choice, counted with calls-seen positives, bytes must still be
what the title expects).

## 2. Insertion points in OUR tree (file:line, verified at 8c2ad1e, cross-checked vs PORT-MAP-VERIFY-1)

Switch `VICTORY_HOST_POOL` (launch, OnceLock, default off = byte-identical). Count switch
`VICTORY_HOST_POOL_COUNT`. Owner registry switch `VICTORY_BACKING_OWNER` (sec 3.1). Every new
VICTORY_* read is declared beside it (victory_core::launch_var!), test
every_victory_variable_read_is_declared (switches/tests.rs:258). Placement switches are OnceLock,
not toggled!/opted! (the live A/B macro asked_for! is file-local at titlewrite.rs:157, not used here).

| # | Insertion | Site (CODE, verified) | What goes there |
|---|---|---|---|
| 1 | module declaration | lib.rs:73 (mod placeonion; 71 mod inplace, 75 mod placegarlic, 120 mod shadow, 153 mod upload, 161 pub mod ringbook) | `mod hostpool;` beside placeonion; `mod backing;` for the shared owner registry |
| 2 | allocation helper | upload.rs:138 reserve(len), fixed [4 GiB, 2^37) write-watched (148-149), MEM_RESERVE\|MEM_COMMIT\|MEM_WRITE_WATCH PAGE_READWRITE (162-163) | a NEW helper taking flags/protection/address-range; upload::reserve is NOT reused (it always adds MEM_WRITE_WATCH and floors at 4 GiB, both wrong for the pool). The flags/protection/range allocator pattern is xmem.rs's VirtualAlloc2 path (145-153, 216-228) |
| 3 | caller-site identity | placeonion.rs:581 site_rva() (own-exe offset via GetModuleHandleW(null)+RtlCaptureStackBackTrace, 582-608; SETTLED own-exe offset, NOT a guest RVA) | the pool gate keys on the CAPTURED reservation shape (site/size/kind/flags) from the census; the guest reservation caller is FUN_141e86440 / site 0x1e8649f (EXPORT-LISTS, DATA identity). site_rva reaches the host call site; the census confirms which helper reaches the reservation and its stack-walk cost |
| 4 | THE ALLOC GATE | xmem.rs:137 XMemVirtualAlloc; address_range at 144; placeholder branch 166-175 (REPLACE_PLACEHOLDER returns base 172); garlic 200-210; substitute-and-continue 213-230; VirtualAlloc2 216 | pool check AFTER address_range (144), for base.is_null() && size >= 64 MiB && hostpool::wanted(shape): make(size, flags) substitutes `at` and CONTINUES (garlic-style 213-230), so the EIGHT downstream registrations run on the placed address. NOT an early return (sec 3.4 enumerates the eight) |
| 5 | the eight registrations | xmem.rs:255 title_memory_allocated, 257 track_virtual, 260 note_protection, 262 lowprivate::reserved, 269 title_memory_protection (memclass), 275 title_memory_onion, 289 title_memory_write_combined, 292 allocclass::note | substitute-and-continue runs ALL eight on the pool address; lowprivate::reserved (262) must NOT note a pool-owned range (mutual exclusion, sec 3.1); title_memory_onion (275) gated on fresh committed base-null (the pool reservation is a placeholder, so onion is not called for it; the census confirms) |
| 6 | split / coalesce no-op | xmem.rs:2698 title_virtual_free; lowprivate check 2702; split/coalesce no-op 2712-2714; plain release/decommit refuse 2716-2717; record-clearing 2720-2731; host VirtualFree 2737 | at the TOP, if hostpool::holds(address, size) && kind & (MEM_PRESERVE_PLACEHOLDER\|MEM_COALESCE_PLACEHOLDERS) != 0 -> return 1 (no host call, keeps the GPU-RO record, PB-17). Plain release/decommit of a held range -> no-op success keeping region+records (sec 3.4), never the record-clearing order before a host call that can fail 87 |
| 7 | physical map no-op + copy-in | xmem.rs:1586 XMemMapPhysicalPages; physical() 1602; lowprivate same 1618-1620 / clear 1621; make 1648-1652; map views 1670-1671 | at the TOP, before physical() (1602), if hostpool::holds(base, n*PAGE): no-op ONLY the identical mapping (same-page check); a content-bearing map COPIES IN (xmem/lowprivate.rs:435-441 pattern) or refuses+copy-out; never a blanket return-the-address (drops the new pages' bytes) |
| 8 | scatter per-address | xmem.rs:1744 XMemMapPhysicalPagesScatter; scatter fn 1997; lowprivate::clear 2035; split(op.at, PAGE) 2246 | filter pool pages PER ADDRESS (not one holds(base, n*PAGE) span check); no-op only the pool entries, map the rest; return success when all were pool pages; count mixed calls |
| 9 | VirtualProtect export | xmem.rs:2744-2765 module() exports VirtualFree (2749) but NOT VirtualProtect | ADD a VirtualProtect export INSTALLED ONLY WHEN VICTORY_HOST_POOL IS ON (off = no export, byte-identical). title_virtual_protect: if holds -> *old = the guest's tracked previous asked protection, note the asked GPU class, keep RW, return 1; non-RW protect on a substituted range -> refuse (fail-closed) or sign-off. Reachability U_Lim (the exe imports no VirtualProtect, WT-M2; DLLs unchecked); census counts it |
| 10 | buffer home selection | shadow.rs:10505 lookup_with; key len 10544; onion placed_for 10548; garlic 10557; inplace 10571; wc/home 10581-10582; copy make 10599 -> copied_buffer 10600 | hostpool::placed_for(key.0, len) consulted; the owner registry (sec 3.1) makes the home order irrelevant (a second home on an owned range is refused). The pool serve uses placed_card (heap None, sec 3.1) to avoid the Drop/STATS underflow |
| 11 | window home selection + clip | shadow.rs:11046 loose; key cell/named 11047-11048; fast-path read 11067-11069; clip selection 11075-11086; map.get 11087; inplace 11093; onion 11102; garlic 11112; winaudit Made::Placed 11097/11106/11116; loose_ticketed 11175 | clip the window to hostpool::pool_span AFTER 11086 AND adjust the key cell/named at 11047-11048 (else the fast path 11069 returns an unclipped window); hostpool::placed_for first among the homes; the registry refuses a competing owner |
| 12 | the copy-fallback second-heap hazard | shadow.rs:10686 copied_buffer; try_open_low_l0_dma call 10698; def 1356 (guards low_l0_dma + l0_span_allowed 1357, buffer_has_gpu_ro 1360); _on 1382 (prepare_for_l0_dma 1383, place_part 1384, watch probe 1390-1394); private_whole inplace.rs:737-747 (pure VirtualQuery, NO owner check) | try_open_low_l0_dma MUST consult the owner registry and REFUSE a pool-owned range (sec 3.1 must-fail). private_whole alone is insufficient (a pool allocation is MEM_PRIVATE committed RW, passes it) |
| 13 | placed serve constructors | shadow.rs:6204 placed (InPlace heap Some 6213, LIVE sub 6209-6210, NOT_WATCHED 6211); 6222 placed_card (heap None 6231); Drop 5184-5204 (place.heap.is_some() -> gone 5201-5202, return 5204 before LIVE sub); inplace::gone 171-175 (fetch_sub WRAPS); STATS 104; place_for adds STATS 153-154 | the pool uses placed_card (heap None) with gpu = GPU address of START and bias = start - pool_base; the pool heap is owned by the hostpool book + a pool freeing hook. Drop does NOT call gone (heap None), so no STATS underflow. NOTE: placeonion's existing placed_for (386-409) returns heap Some and never adds inplace STATS, so every onion-placed Shadow that drops ALREADY underflows inplace::STATS (a pre-existing I_Lim bug, PORT-MAP-VERIFY sec 6); the pool must not add to it, and the registry stage may fix it (saturating gone or count onion placements) |
| 14 | freeing / retirement | inplace.rs:183-194 title_memory_freeing (onion freeing 187, garlic freeing 188, early return 189, in_place_let_go 192, STATS[7] 193); placeonion::freeing 451; placegarlic::freeing 427; shadow.rs:10407 in_place_let_go; l0_dma_let_go 1736 (gone 1756, 5 s bound 1766, L0_IN_LAYOUT wait 1770) | a pool freeing hook beside onion/garlic freeing (187-188) retires the pool owner entry + lets go the pool heap (waits flights). The registry entry is removed atomically with the gen bump (sec 3.1) |
| 15 | remap / free hooks (registry invalidation) | watch.rs:7403 title_memory_changed (-> title_memory_freeing 7413); title_memory_freed 7176 / walked_first 7305; prepare_for_l0_dma 821; REMAP_EPOCH 7093; xmem.rs:1637 unmap, 2398 map | every remap/free path bumps gen AND retires the owner entry under the mapping lock (co-owned ALLOC order 1 R1-R10); the pool no-ops intercept the pool range before these fire on it |
| 16 | the refusers (keep refusing the RIGHT owner) | card_steps.rs:907 holder / 921-922 refuse; host.rs:11515-11516 from_writers SameBuffer refuse; host/place.rs:349-350 shaders_own / 370-371 owned / 384-385 late_size_copy / 399/406 place_copy (all filter !in_place) | a pool placed_card shadow is in_place, so these REFUSE it correctly (no host copy holds it, no card-served refresh of it). The registry ensures the refusal names the right owner |
| 17 | GPU-RO / L0 gates | shadow.rs:1687 range_is_gpu_readonly, 1704 buffer_has_gpu_ro, 1618-1639 l0_run_allowed, 8511-8543 card_l0_dma_allows (epoch_ok 8528 = !l0_epoch_class \|\| l0_epoch_permits(stable)), 1656 l0_epoch_class (default OFF), 1678 l0_epoch_permits, 8415 declare_l0_stable (dead code, zero production callers); l0_span.rs:102-111 | the pool's GPU-RO record is kept (PB-17); the live serve's PB-18 admission is the preventing mechanism + witness (sec 3.3/4), NOT l0_epoch_class (infrastructure only, stable never set true in production). The placed serve takes precedence over L0; the registry refuses a second heap |
| 18 | the epoch observer | ringbook.rs:106 epoch_violations, 219 reader_now, 228 finished_now, 298 chunk_taken (violation 315-316), 350 chunk_given_back (violation 360-361), 395 observe_top, 422 writer_left, 564 live_pages (mode Live gate 565, reader = reader_now() 593); ringhook.rs:30-37 (SLOW_PATHS [0x4d9f450,0x4e32460], TAKE 0x5c280, GIVE_BACKS [0x1f75eb0,0x24749d0], WRITER 0x325b4f0, RING_START 0x75df138, RING_LEN 0x75df1d0, CHUNK_SIZE 0x75df1cc) | EXTEND: the live-route reader-recording point (reader is set ONLY by live_pages 593, the copy-route path; on the direct-read live route it stays 0 and epoch_violations can NEVER fire), the write-before-fence counter, the full writer set (sec 3.3). Count-only first |
| 19 | the preventing mechanism (pacing) | throttle.rs:568-571 level(), 606-627 frame_wait (611 gate (2,true), 615 writer/writer_n (3\|4,true), 619 flip (1,false), 623 _ => return at level 0), 359-407 origin_wait/origin_wait_for, 410-428 flip_wait, 435-453 wait_frame_for, 594 sent, 600 flight; frame.rs:337-383 wait (351-353 calls frame_wait for ORIGIN/FLIP, then the clock) | the OPT-IN pacing experiment (sec 4): evaluate gate (level 2) and writer_n (level 4) as the PB-18 preventer; VICTORY_FRAME_THROTTLE is already a live switch, default 0. No new level built unless coverage fails (sec 4.6) |
| 20 | the late-write interface (CONSUME) | safecopy.rs:181 merge (compare-then-store), 78-137 victory_safe_merge asm; shadow.rs:6314 gpu_writes (placed early return 6320-6323), 8984 land_card, 8810 card_merge_relay; host.rs:8857 declared_writes, 13677 defer_gpu_write, 5340 under_others, 11415 wait_for_other_writers; host/send.rs:909-920 prompt, 931-942 L0 record, 944-949 slot-gone fallback | the pool's placed_card serve has NO landing (P7 placed); the CAS (LATE sec 4.1) + placed-copy declaration (ALLOC sec 5.2b) bind the REFUSED pieces that stay on the copy route and any aliasing copy. CONSUMED, not duplicated (sec 3.5) |
| 21 | the by-address directory reach | placegarlic.rs:101 WINDOW_TOP = 1<<37, 284 garlic_reservation, 407 placed_for, 500 install_va_block; xmem.rs:117 TITLE_TOP_BITS=37, 126-135 address_range; victory-shader/src/emit/shader.rs:65 MEMORY_PAGES = 1<<21 | the pool below 4 GiB is strictly inside below 2^37, so the by-address directory reaches it; the garlic VA block is the precedent for steering (not needed for the imported pool, which VirtualAlloc2 steers directly) |

## 3. THE FOUR CORRECTNESS ADDITIONS AS DESIGNS (each with must-fail + positive counterpart)

These are the design, not appendices. Each binds the IMPORTED substitution (HEAP-TYPE 4a: heap
performance never determines legality; a favourable probe never closes these gates). HT-GATE-INDEP:
feed a synthetic favourable probe result into the decision rule; the live arm MUST still show all
four gates OPEN. FAILS if any performance result closes a correctness gate.

### 3.1 ADDITION 1: EXCLUSIVE BACKING OWNERSHIP (one authoritative owner per allocation generation)

THE GAP (CODE, CONFIRMED PORT-MAP-VERIFY P0-1): check ordering alone is insufficient. private_whole
(inplace.rs:737-747) is a PURE VirtualQuery (State==MEM_COMMIT, Type==MEM_PRIVATE,
Protect==PAGE_READWRITE, region covers the span) with NO owner registry, NO check for an existing
heap, NO check against any home book. A pool-owned range (MEM_PRIVATE committed RW) PASSES it. The
buffer path tries onion (10548) BEFORE inplace (10571); the window path tries inplace (11093) BEFORE
onion (11102): INCONSISTENT order, neither recognizes the other's ownership. try_open_low_l0_dma
(1356) is called FROM copied_buffer (10698), the copy-FALLBACK path, precisely when a range fell back
to a copy; its gate private_whole passes a pool range, so a SECOND heap opens on pool memory.
lowprivate::reserved (xmem/lowprivate.rs:74-94) notes the SAME 32-bit graphics placeholder
reservation (flags & ADDRESS_32BIT, flags & GRAPHICS == GRAPHICS, host_kind no MEM_COMMIT + with
MEM_RESERVE_PLACEHOLDER, size 16..=512 MiB): the 185 MiB pool reservation MEETS these, so the pool
and lowprivate are two homes for one reservation. The host's willingness to open two
OpenExistingHeapFromAddress1 heaps on one range is U_Lim (unmeasured); our code does not prevent it
(I_Lim).

THE DESIGN: a shared leaf registry `backing.rs`, ONE entry per backing run, co-owned with ALLOC
order 1's BackingGen (ONE registry, not two):
```
BackingOwner {
  span: (start, len),                 // the allocation's address span
  generation: u64,                    // ALLOC order 1 owns: bumped on remap/free/page-replace (R1-R8,R10), NOT on protection/commit/coalesce
  owner: OwnerKind,                   // Pool | Onion | Garlic | Inplace | LowPrivate | L0 | Copy
  heap: Option<ID3D12Heap>,           // the ONE authoritative heap (Pool/Onion/Inplace/L0); None for Garlic/Copy
  resource: Option<ID3D12Resource>,
  state: Open | Waiting | Retired,
}
```
- SET at substitution (hostpool::make registers owner=Pool, gen from the registry) or at placement
  open (onion/garlic/inplace/L0 register their owner). ONE owner per generation; a second open on an
  owned span is REFUSED (fail-closed to the existing owner's serve, or to copy).
- CONSULTED by EVERY later mapping, lookup, fallback and retirement (the consumer table below).
  The home ORDER becomes irrelevant: whichever home is tried first checks the registry; if Pool
  owns, the pool serve wins and the others refuse. This fixes the buffer/window order inconsistency
  by construction, not by reordering.
- MUTUAL EXCLUSION with lowprivate: if Pool owns the reservation, lowprivate::reserved (xmem.rs:262)
  must NOT note it (the registry is checked before the note), and lowprivate::inside/make
  (xmem/lowprivate.rs:105/380) refuse a pool-owned range. VICTORY_HOST_POOL and
  VICTORY_LOW_PRIVATE_WATCH are mutually exclusive by construction; the refusal is counted.
- REMAP INVALIDATION ATOMIC (interface with ALLOC order 1): a remap that bumps generation MUST
  retire the owner entry atomically under the mapping lock (PHYSICAL) with the gen++ (ALLOC sec 7,
  X-3 CONFIRMED). A new lookup sees the new gen (no owner, or a new owner); the pre-remap borrower
  (an in-flight flight) keeps its OLD backing to its fence (PB-8, ALLOC sec 3.4). The pool's
  ownership is per-generation: a remap invalidates it atomically, never a stale owner over new pages.
- RETIREMENT: the pool freeing hook (inplace.rs:187-188 beside onion/garlic freeing) retires the
  owner entry + lets go the pool heap (l0_dma_let_go pattern, shadow.rs:1736, waits flights to the
  5 s bound 1766). in_place_let_go (10407) removes placed Shadows from LOOSE/buffers. The registry
  entry is removed with the gen bump, so no waiter sees a new gen with an old owner.

EVERY CONSUMER THAT MUST CONSULT THE REGISTRY (CODE, verified; a consumer that does not check is a
FINDING). This is the PORT-MAP-VERIFY sec 2 list, re-verified at 8c2ad1e:
1. shadow.rs lookup_with 10505 (buffer home), loose 11046 / loose_ticketed 11175 (window home).
2. shadow.rs copied_buffer 10686 -> try_open_low_l0_dma 10698 / 1356 / _on 1382; the per-run fallback
   (candidates from watch::runs_in intersected with GPU-RO pieces).
3. inplace.rs place_for 136, place_part 120, private_whole 737, open 230 (the heap-open gate itself).
4. placeonion.rs placed_for 386, title_memory_onion 248, freeing 451; placegarlic.rs placed_for 407,
   garlic_reservation 284, freeing 427.
5. inplace.rs title_memory_freeing 183 + shadow.rs in_place_let_go 10407 (retirement).
6. watch.rs title_memory_changed 7403 (-> title_memory_freeing 7413), prepare_for_l0_dma 821,
   runs_in; title_memory_freed 7176 / walked_first 7305.
7. xmem.rs lowprivate::reserved 74 / inside 105 / make 380 / clear 230 / back 262 / refuses_free 538
   (the substrate's own owner book); hooks title_virtual_free 2698, XMemMapPhysicalPages 1586,
   scatter 1997.
8. The refusers that must keep refusing the RIGHT owner: card_steps.rs holder 907/921-922, host.rs
   from_writers 11515-11516, host/place.rs owned 370 / shaders_own 349-350 / late_size_copy 384 /
   place_copy 399.
9. shadow.rs wc_bar_wants 1927 / home::wanted (10581-10582); memclass records
   (title_memory_protection xmem.rs:269), allocclass::note (292); the by-address directory
   (shader.rs:65 MEMORY_PAGES).
10. shadow.rs card_l0_dma_allows 8511 / l0_run_allowed 1618 / range_is_gpu_readonly 1687;
    host/send.rs L0 record 931-942 / deferred_l0 1049; lazy::copy_made / wcnoback::copy_made
    (Shadow::new).

MUST-FAIL (HT-OWNER-REGISTRY / contract_pb03_second_home_on_owned_range_refused): a pool-owned range
with a standing heap MUST refuse try_open_low_l0_dma; private_whole alone must not admit a second
open. Inject: make the pool (owner=Pool, heap stands), force a placement refusal so the range falls
to copied_buffer -> try_open_low_l0_dma -> private_whole PASSES (MEM_PRIVATE committed RW) -> WITHOUT
the registry a SECOND heap opens (the failing case). WITH the registry: refused, counted, one heap.
POSITIVE: the pool serve resolves placed_card for the registered key (asks served > 0), ONE heap in
the registry, the buffer and window paths both resolve the SAME owner regardless of order.
REMAP must-fail (contract_pb04_remap_invalidates_ownership): place pool (gen g), remap its pages
(gen g+1), use -> refused; a new lookup sees g+1; the in-flight borrower keeps g to its fence (T3).
CLASS: I_Lim (the registry is buildable); the host two-heap willingness U_Lim. NOT H_Lim.

### 3.2 ADDITION 2: THE COPY-OUT FALLBACK (refusal BEFORE vs AFTER substitution)

THE GAP (CODE, CONFIRMED P0-2): the port map's wiring omits the fallback. Refusal BEFORE
substitution (make returns None) leaves the old path byte-identical, no live bytes in a placed
backing, nothing to copy out (safe). Refusal AFTER substitution (the pool backing holds LIVE guest
bytes, a regression/refusal fires) is a DIFFERENT operation: releasing without copy-out loses the
bytes. While a heap stands, VirtualProtect/VirtualFree fail error 87 (inplace.rs:33-36 header,
MEASURED); the heap must go first. The proven sequence EXISTS in-tree: xmem/lowprivate.rs `fn back`
262-373 (re-read in full at 8c2ad1e).

THE DESIGN (wire the full lowprivate::back sequence for the pool, per substituted unit, serialized
under PHYSICAL, the REGRESSED recovery per ledger region never global):
1. RETAIN in the hostpool book the last map's Slices + protection + class per piece
   (XMemFreePhysicalPages drops the page-table entry, xmem.rs:1139-1150, so the retained slices are
   the recovery; count a free of them).
2. LET THE HEAP GO and wait its flights: title_memory_low_private_let_go (xmem/lowprivate.rs:272) /
   the pool's own let-go (l0_dma_let_go pattern, shadow.rs:1736, the 5 s bound 1766), UNDER PHYSICAL
   ONLY, no landing lock held while waiting (the back comment 267-271, FOX-ALL-REVIEW-1 P2-4). This
   is the error-87 cure: the heap goes before protect/release.
3. Remapping note + going-back lease (PB-10): title_memory_remapping_in (275),
   title_memory_low_private_going_back(at, len, true) (280) taken BEFORE the run leaves RUNS, held
   until freed/restored; title_memory_low_private_run(at, len, false) (282); title_memory_unmapping
   (283).
4. READ-ONLY copy-out window: VirtualProtect(at, len, PAGE_READONLY) (288, conditional on keep) so a
   title store waits (came_back/change_done, bounded ~1 s, watch.rs:6833) and no write is lost
   during the copy.
5. COPY OUT into the section pages: copy_page(slice, at + i*PAGE, out=true) (294, fn 184-209),
   PAGES_AT entries removed (290-293), count(COPIED_OUT) (296), shown.forget (298-301). The pages
   exist (XMemAllocatePhysicalPages is NOT no-oped, xmem.rs:1040).
6. VirtualFree(at, len, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER) (304) -- LEGAL because the heap is
   gone. On failure: restore guard RW (314), PAGES_AT (317-320), shown (323-326), physical.private
   (328), run back in RUNS (329), going-back note ends (332), error logged (334), return false.
7. keep=true: RE-MAP the pages as views (note_physical 347 + map 348, 338-350), re-arm guards (the
   old shape), count(BACK) (351). keep=false: physical.holes.insert (361), count(LET_GO) (362),
   bytes kept in the pages.
8. drop(changing) (371). Report REGRESSED to the ledger for THAT region only; the other regions keep
   their state. On a failed re-reserve, fail LOUDLY, never hand the guest a broken address.
SERIALIZED under PHYSICAL + the allocator switches so the re-reserve cannot race (A P1-8).
COST (honest, A P2-9): the let-go wait up to ~5 s (shadow.rs:1766) + the title-store wait up to ~1 s
(watch.rs:6833 came_back), NOT a 2-3 ms copy bound; both rare (a refusal/regression), not per frame.

MUST-FAIL (HT-FALLBACK-COPYOUT / contract_pb12_13_a_title_write_survives_a_region_fallback): write V
into the substituted unit, force REGRESSED, assert V at the title address AND through the re-mapped
views. FAILS under a bare release (V lost, the section pages hold older bytes). PASSES under
copy-out. POSITIVE: COPIED_OUT > 0, the heap let go before release (no error 87), the retained
slices re-map. contract_pb11_15_a_fallback_re_reserve_is_serialized_and_retains_its_slices: FAILS if
the re-reserve races or the slices are dropped.
CLASS: I_Lim (the sequence exists, lowprivate::back PROVES the pages go back to a placeholder after
the heap is let go; the former "per-piece PRESERVE is error 87 / impossible" claim is WITHDRAWN).
Error 87 holds only WHILE the heap stands (MEASURED host API behaviour, re-labelled I_Lim). NOT H_Lim.

### 3.3 ADDITION 3: PROSPECTIVE PB-18 ADMISSION + the independent GPU-side witness

THE GAP (CODE, CONFIRMED P0-3): admission does not exist today. ringbook is RETROSPECTIVE
(epoch_violations rises only on chunk_taken 315-316 / chunk_given_back 360-361 when reader >
finished_now()); declare_l0_stable (shadow.rs:8415) is dead code with ZERO production callers,
L0Dma.stable initialized false and never set true; l0_epoch_class default OFF, so epoch_ok = true
and the direct route is gated ONLY by l0_run_allowed (1618-1639, no epoch term). The default direct
L0 route is the MEASURED-FAIL live config (card canary FAIL run 070512). AND the epoch gate is INERT
on the live route: reader is set ONLY by live_pages (ringbook.rs:593, the copy-route refresh path),
so for a substituted unit reader stays 0 and epoch_violations can NEVER fire even on take/give-back;
an in-place rewrite of a held chunk is neither take nor give-back, so it reads 0 too.

THE DESIGN (a DEPENDENCY of enabling live consumption, not a later task; count/canary VALIDATE, they
never LICENSE):
1. THE PREVENTING MECHANISM (sec 4, gate 4a): a mechanism that BEFORE the submit call guarantees no
   give-back-and-retake and no title write to the read bytes from record to the consuming fence.
   This is the prospective admission. The opt-in pacing experiment (gate/writer_n) is the candidate;
   it must be IN and its must-fail demonstrated BEFORE the live arm is enabled. A measured run-ahead
   bound is evidence, not a mechanism.
2. THE LIVE-ROUTE READER-RECORDING POINT (NEW): on the direct-read route the refresh is removed, so
   live_pages is never called for the substituted unit. The observer MUST record the reading
   submission when a submission REFERENCES a chunk range (at the placed-serve / list-record point,
   host/send.rs:931-942), not via live_pages. Without this the whole epoch gate is inert (K15).
3. THE WRITE-BEFORE-FENCE COUNTER (NEW, closes the in-place-rewrite hole): for every told write span
   (writer_left 422 / observe_top 395 / the extended hooks), if the chunk's current reader is still
   unfinished (reader > finished_now()) and the span overlaps the chunk, count it. A write to a
   still-held chunk is neither take nor give-back, so epoch_violations stays 0 today; this sees it.
4. THE GPU-SIDE READBACK CANARY ARM (NEW, the independent detector for the live route): a diagnostic
   compute pass reads a small known part of each chunk at execution into a readback buffer; the CPU
   compares it with the EXPECTED bytes the title wrote before submit (the wrong-material lesson,
   zero-copy.md sec G: a valid-looking wrong value is only caught with expected bytes supplied). Run
   in a SEPARATE canary arm, NEVER the measured arm (it adds card work + a readback). The L0 prompt
   canary (shadow.rs:1075-1088 / send.rs:417-419) tests the COPY route's destination and stalls
   submit; it cannot witness the live read.
5. THE GATE: epoch_violations = 0 AND write_before_fence = 0 AND the canary arm clean, EACH with its
   injected positive control. Canary FAIL while the book reports 0 = coverage gap, route closed
   (PB-18(c)).
6. COVERAGE (MEASURED, not proven): every path that takes/writes/gives-back/releases/reads a chunk is
   enumerated and hooked, each with a positive control (an injected premature reuse on that path
   MUST be reported). The full writer set (THEIRS ringhook/ringbook RVAs, our current coverage in
   parens): slow paths 0x4d9f450/0x4e32460 (HOOKED, ringhook.rs:30), take 0x5c280 (HOOKED, 31),
   give-backs 0x1f75eb0/0x24749d0 (HOOKED, 32), per-pass writer 0x325b4f0 (HOOKED, 33); ADD transform
   job 0x4e333f0, record filler 0x4e4af00, the second allocator 0x31e30 (cursors at +0x77ae310 /
   words +0x77ae340), per-frame arrays (parity flip 0x3d0d80, AREA_BASE 0x8f23700, writers
   0x4f3fc40), lock-free slot pools (alloc 0x4f3fad0/0x4f3f960, free 0x5244d50, tables
   0x8f23608/0x8f23798), the remaining chunk users (+0x517a480, +0x50b8970) or prove they do not
   write. The bar is the PACKAGE's measured misses (4.8-6.6% best rclass2, ~8% lag 6 rab2, 11-19%
   mirror written pages), NOT the withdrawn ~99.9%. The reference coverage is guard-fault-based (an
   UPPER bound, blind to open-page writes); our canary target is strictly harder.
7. RelevantDone IDENTIFIED, not presumed (B P1-7): for every give-back record the latest done signal
   delivered before it and the earliest after; if one signal always separates give-back from reuse
   with no others intervening, it is the candidate; validate with the injected early-done control;
   if the procedure cannot separate, the honest disposition is the hold or a refused live arm.

MUST-FAIL (HT-PB18-ADMISSION): a live read admitted on a retrospective count, or with a coverage path
lacking its positive control, MUST fail. contract_pb18_20_an_early_origin_tick_makes_the_live_arm_
refuse (FAILS under retrospective-count admission); contract_pb18_21_an_in_place_rewrite_of_a_held_
chunk_is_counted (FAILS today, the counter is new); contract_pb18_22_the_live_route_records_its_
reader (FAILS with reader=0 on the live route); contract_pb18_23_the_gpu_readback_canary_sees_a_
stale_live_read (FAILS on an injected reuse, PASSES with honest done); contract_pb18_24_relevant_
done_is_identified_not_presumed. POSITIVE: the injected early-done take/give-back (model
ringbook.rs:716/726, 731/740) MUST raise epoch_violations; each counter fires on its injection; the
canary FAILS on an injected reuse and PASSES with honest done.
CLASS: route (c) U_Lim (NOT MEASURED, NOT ADMITTED); the missing admission/witness machinery I_Lim
(buildable); the default live route's measured canary FAIL is MEASURED, not H_Lim. PB-13 stays the
only H_Lim.

### 3.4 ADDITION 4: CONTRACT-PRESERVING NO-OP SEMANTICS

THE GAP (CODE, CONFIRMED P0-4): split/coalesce are virtual bookkeeping (defensible); physical map
and scatter carry backing AND CONTENT, so a blanket return-the-address DROPS the new pages' bytes
(our substrate no-ops ONLY the IDENTICAL mapping, lowprivate::same xmem/lowprivate.rs:213-222 used at
xmem.rs:1618-1620). Protect must still record the asked class. An early return at the allocation
site skips EIGHT downstream registrations, so it must substitute-and-continue.

THE DESIGN, per intercepted operation:
(a) SPLIT / COALESCE (title_virtual_free xmem.rs:2712-2714): VIRTUAL BOOKKEEPING. The no-op returns
1, keeps the run private + its GPU-RO record (PB-17, range_is_gpu_readonly needs it). The pool keeps
its one-allocation shape (PB-6). Insert the pool check BEFORE the lowprivate check (2702); the early
return does NOT call title_memory_freed (2722) / write_combined_released (2724) / protection_freed
(2731), so the records stand. DEFENSIBLE. Must-fail: a split that clears the GPU-RO record (the gate
then refuses every run, safe no gain). Positive: the record stands, the run stays one allocation.
(b) PHYSICAL MAP (XMemMapPhysicalPages xmem.rs:1586): PHYSICAL BACKING + CONTENT. The call CHANGES
what bytes the address shows. A blanket "return the address for a pool range" DROPS the new pages'
bytes. The pool MUST: no-op ONLY if the pages are already shown (same-page check, the
lowprivate::same precedent); ELSE COPY the new pages' bytes INTO the pool (the lowprivate::make
copy-in pattern, xmem/lowprivate.rs:435-441, a one-time copy per mapping); ELSE refuse/fall back via
the copy-out sequence (sec 3.2). The 185 MiB reservation DOES receive physical-page maps (that is
the substrate's purpose). Must-fail (contract_mem14_a_map_shows_the_pages_it_maps): fill a page, map
it, read it through the pool; FAILS under the bare no-op (zeros); PASSES with copy-in. Positive: a
fresh zero page map no-ops safely; maps-seen > 0.
(c) SCATTER (xmem.rs:1744/1997): same class as (b), per-page. "Drop pool addresses" avoids touching
them but DROPS the content update. Filter PER ADDRESS (not one holds(base, n*PAGE) span check):
no-op only the pool entries, map the rest, return success when all were pool pages, count mixed
calls. Must-fail (contract_mem19_14_a_scatter_filters_pool_pages_per_address): a scatter mapping one
pool page + one tiled-heap page no-ops ONLY the pool entry; FAILS under a whole-call no-op (the
second page unmapped).
(d) PROTECT (VirtualProtect, NOT hooked, exports xmem.rs:2748-2763): the title's VirtualProtect on a
pool range with a heap standing fails error 87. ADD an export ONLY WHEN ON (off = no export,
byte-identical). The no-op MUST STILL RECORD the asked class (note_protection xmem.rs:260 /
title_memory_protection 269, the RAW asked bit before masking) even though the host protection stays
RW, or memclass/unified_back/WC/range_is_gpu_readonly go blind. *old = the guest's tracked previous
asked protection (NOT always PAGE_READWRITE). A non-RW protect on a substituted range -> refuse
(fail-closed) or sign-off (a guest using protection for write detection never faults). Must-fail
(contract_mem10_14_protect_returns_the_guests_previous_protection): FAILS with *old always RW;
mc3_off_installs_no_protect_export: FAILS if the export is live off. Positive: a non-pool protect
reaches the host; the asked class is recorded.
(e) PLAIN RELEASE / DECOMMIT of a held range: NO-OP (return success, KEEP the region + its
class/GPU-RO/WC records, count). NEVER run the record-clearing order (xmem.rs:2720-2731) before a
host call that can fail 87 (2737). If the title depends on a real free, the COPY-OUT fallback
(sec 3.2, whole unit), never a bare release. Must-fail (contract_pb11_14_a_release_inside_a_
substituted_region_keeps_the_region_and_its_class): FAILS today's order (records cleared, host 87,
title sees a failed free); PASSES when the no-op keeps region+class+counts.
(f) THE ALLOC INSERTION ITSELF (xmem.rs:144): an EARLY return skips the EIGHT registrations
(255-302). SUBSTITUTE `at` AND CONTINUE (garlic-style 213-230), so all eight run on the placed
address. THE EIGHT, each what it needs:
  1. title_memory_allocated (255): the GPU-side allocation note; needs the pool address + size.
  2. track_virtual (257): the VIRTUAL_BLOCKS census (xmem.rs:79-87); needs the pool address (base
     null + committed). The pool reservation is a placeholder, so this fires on the COMMIT shape;
     the census confirms.
  3. note_protection (260): the asked protection record; needs the RAW asked protect + flags.
  4. lowprivate::reserved (262): MUST NOT note a pool-owned range (mutual exclusion, sec 3.1); the
     registry is checked before the note.
  5. title_memory_protection / memclass (269): feeds range_is_gpu_readonly (shadow.rs:1687),
     unified_back, WC; needs the asked class. SKIPPING THIS LOSES THE GPU-RO GATE for the served
     buffer (the ring would not route direct).
  6. title_memory_onion (275): gated on fresh committed base-null; the pool reservation is a
     placeholder so onion is not called for it; the registry prevents a competing onion owner.
  7. title_memory_write_combined (289): the RAW WC bit (asked & 0x400); needs the asked protect.
  8. allocclass::note (292): the allocation-class record; needs kind/flags/protect.
Must-fail (HT-NOOP-SEMANTICS): a physical map of NEW pages into a substituted range MUST copy in or
refuse, never silently drop; the asked class MUST be recorded; an early return that skips the eight
MUST fail (the GPU-RO gate goes blind). Positive: copy-in shows the bytes; all eight registrations
run on the pool address; the GPU-RO record stands.
CLASS: I_Lim (the semantics are buildable; error 87 is I_Lim, the heap goes first). The
0x20406000 piece-commit "already a no-op in both trees" claim is REFUTED as literal for our tree
(the constant is PAGES_64K | MEM_RESERVE | MEM_REPLACE_PLACEHOLDER, handled at xmem.rs:166-172;
there is no separate no-op keyed on a bare 0x20406000); the real no-ops are REPLACE_PLACEHOLDER
return-base, lowprivate::same, split/coalesce. Do not port against a kind value our tree does not
handle. NOT H_Lim.

### 3.5 THE LATE-WRITE INTERFACE (CONSUME, do not duplicate)

The pool's placed_card serve has NO copy/fetch/landing (Shadow::placed_card heap None, card None;
every copy/land/compare path returns early on place; land_card shadow.rs:8984 / card_merge_relay
8810 return 0 on card None). So P1/P2 put-back is REMOVED BY CONSTRUCTION for the served unit. The
late-write protections bind what STAYS on the copy route:
- The REFUSED pieces (3/4 if the bus probe refuses, or the whole registered buffer if not
  substituted) stay WHOLLY on the old guarded copy path, where the GENERAL title-wins merge
  (safecopy::merge + the CAS, LATE sec 4.1) protects the newer write. NOT VICTORY_GPU_RO_LEAVES
  (which skips only GPU-RO and cannot cover GPU-writable 3/4). The in-region card-copy hybrid is
  STRUCK (no view, no guard, no write watch inside a committed private region; a card fill
  reintroduces the put-back over a larger range, RING-ROUTE A P0-2).
- The per-dword CAS against `held` (LATE sec 4.1: store now only if the title dword still equals
  held; held advances only on refresh/successful store, NOT rebased on CAS failure; the
  store-and-revert residual U_Lim counted, the held-out-range alternative I_Lim) is CONSUMED for any
  landing into a range that aliases the pool backing. The pool does NOT re-implement it.
- The placed-copy GPU-write declaration (ALLOC sec 5.2b: gpu_writes returns early for placed copies
  at shadow.rs:6320, so a NEW declaration path records the placed flight + range into the per-backing
  AllocRecord with writer_landing = InPlaceAtFence) is CONSUMED so an aliasing non-placed copy's
  refresh/upload waits on the pool's in-air GPU write. The pool does NOT re-implement it.
- The co-owned AllocRecord v1 (four fields {generation, last_writer_flight, writer_fence,
  writer_landing}, per-backing key (section,gen,offset), same-copy per-refresh filter) is the shared
  record; the owner registry (sec 3.1) carries the generation field, ALLOC order 2 owns the writer
  fields, LATE order 3 consumes them. ONE record, co-owned, stated identically (the SHARED-RECORD v1
  block in ALLOC sec 5.2 / LATE sec 5).
MUST-FAIL (consumed, not duplicated): contract_pb12_14_a_title_write_after_a_live_fill_survives_the_
landing (V1, fill, V2, land; V2 must survive; FAILS under the struck hybrid + GPU_RO_LEAVES-only);
contract_pb13_placed_copy_writer_declared (ALLOC T12 / LATE MF11); contract_late_cas_during_merge
(LATE MF9). The pool's own must-fail is that the served unit has NO landing (put-back 0.00 MB/frame,
the UB=0 OFF arm shows it > 0).

## 4. GATE 4a: THE PREVENTING MECHANISM (the one gap with no built owner; OPEN, named, not closed)

USER AUTHORIZATION (carried verbatim in intent): an OPT-IN pacing experiment, NOT a default pacing
change. Behind a switch, default off, no default flip proposed. The user's distinction: pacing
silence in the console contracts gives IMPLEMENTATION FREEDOM, not freedom to violate observable
synchronization guarantees. SILENT IS NOT A LICENCE. If an existing pacing level (writer_n or gate)
satisfies PB-18 at an acceptable cost, there is NO reason to implement period from scratch; evaluate
the existing levels FIRST. Gate 4a stays OPEN until the five deliverables below are answered and the
must-fail demonstrated.

THE GAP (CODE): the GX21 period throttle level is PAPER ONLY (throttle.rs choices are 0/flip/gate/
writer/writer_n, verified switches/tests.rs:1272 FRAME_THROTTLE_CHOICES). The done-ladder is an
OBSERVER not a preventer (RING-ADDRESS-1 blocks its reading). At level 0 (DEFAULT), frame_wait
returns immediately (throttle.rs:623 `_ => return`), so frame origin/flip are CLOCK TICKS
(frame.rs:354 next_tick, 372/376 sleep). Fence values are honest (told after the card ran, MEASURED
PB23-TITLE-SYNC-1 a), but the clock-tick frame events let the title run ahead and reuse ring slots
before the card reads them (b). The kit is SILENT (GX-A31b) on whether frame events alone license
memory reuse; GX-A21's "completed" is about PRESENTATION, and GX-A26/A31 say the pages do NOT
guarantee every list of the frame finished nor that PresentX orders behind all earlier work. So the
console's memory-reuse authority is the title's OWN FENCE (GX-A10), not the frame events; whether
the title keys ring reuse on a fence or on a frame event is U_Lim (the reference's fenced-reuse
claim is a CODE comment, not a must-fail). The measured canary FAIL (070512) shows the hazard fires.

### 4.1 MECHANISM (exactly HOW the level prevents premature title-visible completion; the causal chain)

GATE (level 2, CODE throttle.rs:611-613 -> origin_wait 359 -> origin_wait_for 366 Want::Present
back=1):
- The origin wait that hands out token T computes token = T-1 (378), finds the present whose plane
  token was T-1 (390-391), and waits for THAT FRAME's present mark to LAND (wait_frame_for 435 ->
  book.wait_mark(frame, Want::Present) 445 -> card.wait_landed(mark) 448).
- The present mark is recorded where T-1's present is handed to the card (throttle sent 594), AFTER
  T-1's flights entered the line (flight 600). Landings go in LINE ORDER and the card executes in
  QUEUE ORDER, so T-1's present landed => EVERY T-1 graphics-queue flight (including the draws that
  READ the ring) has EXECUTED and its CPU landing completed.
- Only THEN is origin T handed to the title (frame.rs:352 frame_wait returns, then the clock).
- CAUSAL CHAIN: origin T withheld -> T-1's card reads complete -> title cannot overwrite T-1's ring
  bytes before the card read them. IF the title's ring-chunk reuse for frame T is keyed on origin T
  (RelevantDone = origin), the forbidden execution (read-too-early) is PREVENTED. The done signal is
  withheld until consumption is complete. This is a PREVENTER, not an observer.

WRITER_N (level 4, CODE throttle.rs:615-617 -> origin_wait_for Want::Writers back=2):
- Origin T waits until frame T-2's last flight that WRITES TITLE MEMORY has landed (and every older
  frame's writers), T-2's present handed to the card first (so all its flights are in the line).
- Ring-reading draws are NON-writers (they write card memory / render targets, not title memory;
  throttle WRITES_ bits 533-536 = WRITES_BACK/READ_BACK/CARD_COPY/BOTTOM, all title-memory writes).
  They are covered ONLY if they precede T-2's last writer mark in line order. A frame whose last
  flights are non-writers (present copy, post-processing into host textures) leaves ring reads AFTER
  the waited mark UNCOVERED. And writer_n waits T-2, not T-1, so T-1's reads are not directly waited.
- CAUSAL CHAIN: WEAKER. writer_n does NOT guarantee T-1's ring reads are complete before origin T.
  It bounds run-ahead to ~2 frames of WRITERS, not of READS.

HONEST CONCLUSION: GATE is the stronger candidate for the ring-read hazard (its present mark covers
the WHOLE frame's graphics-queue reads). writer_n covers only writer flights of T-2. Evaluate gate
FIRST. Neither is admitted until RelevantDone is identified and the coverage gaps (4.2) are closed
or named.

### 4.2 COVERAGE (which READERS, WRITERS, QUEUES, COMPLETION SIGNALS it governs; and what it does NOT)

GATE governs:
- READERS: the graphics-queue draws of frame T-1 that read the ring (covered via the present mark =
  the whole frame's line).
- WRITERS: all T-1 graphics-queue flights (the present mark covers writers AND non-writers).
- QUEUES: the GRAPHICS queue's line (the present mark is the graphics line's landed_items).
- COMPLETION SIGNALS: the ORIGIN wait (one signal).
GATE does NOT govern (each an uncovered hazard):
- The FLIP wait: at level 2, flip is STILL a clock tick (throttle.rs:619 fires flip_wait only at
  level 1). If RelevantDone = flip (GX-A25: flip = the cue a swap buffer may be cycled), gate does
  NOT prevent flip-keyed reuse. UNCOVERED.
- Fence values (GX-A12): already honest, a SEPARATE signal; gate does not change them (and need not).
- COMPUTE / DMA queues: the present mark covers the GRAPHICS line; a ring read or GPU write on a
  compute/DMA queue flight is NOT in that mark. GX-A26 is SILENT on cross-queue ordering. UNCOVERED
  (the ring is read by graphics draws, so this is likely moot for the ring, but pieces 3/4
  GPU-writable writes may ride compute; named, not assumed).
- Any reuse keyed on a signal OTHER than origin (a frame token, a flip, a fence the title polls).
WRITER_N governs: the ORIGIN wait, the WRITER flights of T-2 and older (graphics line). Does NOT
govern: flip, fence values, NON-writer flights (ring-reading draws) after the last writer mark,
compute/DMA queues, T-1's reads directly. STRICTLY WEAKER coverage than gate for the ring read.

THE UNCOVERED SIGNAL IS AN UNCOVERED HAZARD. The RelevantDone identification procedure (sec 3.3
item 7, B P1-7) MUST establish which signal authorizes ring reuse BEFORE a level is admitted. If it
cannot separate the candidates, the honest disposition is the hold or a refused live arm, NOT "the
level covers it".

### 4.3 CORRECTNESS (the must-fail: DISABLING the preventer permits the forbidden execution)

contract_pb18_preventer_off_permits_forbidden_reuse:
- Inject the road-hazard interleaving (synthetic, in the canary/test arm, NEVER a live guest write in
  the measured arm): frame N writes ring chunk C (V1), executes L (reads C); origin N+1 tick returns
  while L is queued (level 0); the title takes C for N+1, writes V2; the card runs L, reads V2. The
  epoch witness (write_before_fence / the GPU readback canary with expected V1) MUST report the
  forbidden reuse (the card read V2, not V1).
- With the preventer OFF (level 0): the forbidden execution HAPPENS, the witness reports it. This is
  the control that proves the hazard is real and the witness can see it.
- With the preventer ON (gate): origin N+1 is WITHHELD until N's present landed => L executed => the
  title cannot take C for N+1 before the card read V1 => the forbidden execution does NOT occur, the
  witness reads 0.
- MUST FAIL THE CLAIM: if the forbidden execution STILL occurs with gate ON, then gate is NOT what
  prevents it (RelevantDone != origin, or a compute-queue read, or flip-keyed reuse) => the claim is
  WRONG, the level is NOT admitted. This is the user's requirement: "If the forbidden execution still
  cannot happen with the preventer off, the preventer is not what is preventing it and the claim is
  wrong." The contrapositive is enforced: the preventer OFF must PERMIT it, ON must PREVENT it, and
  the difference must be attributable to the level (the four-arm split, 4.4, isolates it).
- POSITIVE counterpart: with honest done (gate ON, RelevantDone = origin), the canary PASSES (the
  card reads V1), epoch_violations = 0, write_before_fence = 0, each with its injected control fired.

### 4.4 COST (matched A/B: FRAME TIME, FRAME-TIME VARIANCE, CPU/GPU IDLE; FOUR arms; pacing cost on its own)

MEASUREMENT SPLIT (required, four arms not two): measure pacing with substitution DISABLED and
ENABLED SEPARATELY, so a substantial placement improvement cannot CONCEAL an expensive preventer.
- Arm 1: substitution OFF (VICTORY_HOST_POOL unset), pacing OFF (VICTORY_FRAME_THROTTLE=0).
- Arm 2: substitution OFF, pacing ON (the admitted level, gate=2 or writer_n=4).
- Arm 3: substitution ON (VICTORY_HOST_POOL=1), pacing OFF.
- Arm 4: substitution ON, pacing ON.
REPORT THE PACING COST ON ITS OWN, never netted against the placement win:
- Pacing cost WITHOUT substitution = Arm 2 - Arm 1.
- Pacing cost WITH substitution = Arm 4 - Arm 3.
- Placement win WITHOUT pacing = Arm 3 - Arm 1.
- Placement win WITH pacing = Arm 4 - Arm 2.
METRICS (each arm, matched draws at the shop AND the road, ab.py fit, gameplay camera held):
- FRAME TIME: ms/frame (the mean), us/draw at matched draws.
- FRAME-TIME VARIANCE: p90/p99, std dev, the throttle give-up count (MOST = 250 ms bound,
  throttle.rs:59; give-ups counted apart while held/loading, A5). VARIANCE MATTERS AS MUCH AS THE
  MEAN: a pacing mechanism that trades throughput for stalls shows up here (a mean win with a
  variance blow-up is not acceptable).
- CPU/GPU IDLE: the origin wait held ms (throttle STATS US/MOST_US, the per-frame line 640), the
  card idle between flights, the submit-thread wait ms. The hold is CPU idle the title pays; the
  card idle is GPU throughput lost.
- The instrument-live positive: the OFF arm shows the run-ahead depth > 0 / early tokens (PACE_COUNT,
  the ladder); the ON arm shows the origin wait held > 0 (calls-seen). A zero without its positive
  proves nothing.
THE MS BAR: the pool's asking+guard+compare share (count stage) must EXCEED 1.5 ms before the
substitution is worth a run (against the ~1.2 ms noise floor; a 25-40 s x4 ABAB resolves ~0.8-1.2 ms).
The pacing cost must be acceptable ON ITS OWN (user sign-off, SILENT). Coz cannot speed a card-bound
wait, so the bus-read cost needs an intervene A/B, not a Coz null.

### 4.5 SCOPE (ONLY substituted allocations, or the ENTIRE GAME; this decides acceptability)

PACING AFFECTS THE ENTIRE GAME, not only substituted allocations. The frame origin/flip are GLOBAL
frame events (frame.rs:337-383 wait, called for EVERY frame's ORIGIN/FLIP). gate holds EVERY frame's
origin wait until the prior present landed, regardless of whether any allocation is substituted. So:
- The COST is game-wide: every frame pays the hold (CPU idle), even frames with no substituted unit.
- The BENEFIT (preventing ring reuse) is needed only for the substituted unit's live read.
- This is the acceptability question: a game-wide pacing cost for a per-region correctness gate. The
  user decides (sign-off). The four-arm split (4.4) measures the game-wide cost on its own (Arm 2 -
  Arm 1, substitution OFF) so it is not hidden by the placement win.
- A NARROWER alternative exists in principle: a per-chunk give-back hold (PB-18(c)(1): hold the
  chunk's give-back until the reading submission's fence) would touch ONLY the ring chunks, not every
  frame. But it is NOT built, it changes title-visible timing (SILENT, sign-off), and it needs the
  write-prevention half too (PB-18(c)(2): the title must not write the read bytes while held;
  ownership is not immutability). The design names it as the narrower option if the game-wide pacing
  cost is unacceptable, NOT as a built mechanism.

### 4.6 THE SMALLEST BUILDABLE PREVENTING MECHANISM (evaluate existing FIRST; the sign-off ask)

RECOMMENDATION (buildable specifics, not an options survey):
1. EVALUATE GATE FIRST (level 2, ALREADY BUILT, throttle.rs:611-613). Run the four-arm experiment
   (4.4) with gate, the RelevantDone identification (3.3 item 7), and the must-fail (4.3). If
   RelevantDone = origin AND the ring reads are graphics-queue (covered by the present mark) AND the
   game-wide cost is acceptable AND the must-fail demonstrates gate prevents the forbidden reuse:
   ADMIT GATE as the live-arm preventer (opt-in, default 0 unchanged). NO new level built.
2. EVALUATE WRITER_N SECOND (level 4, ALREADY BUILT) only if gate's cost is unacceptable and
   writer_n's weaker coverage is shown to suffice for the measured RelevantDone (unlikely for the
   ring read, since writer_n does not cover non-writer draws; named honestly).
3. ONLY IF COVERAGE FAILS (RelevantDone = flip, or a compute-queue read, or both origin and flip
   authorize reuse): build the SMALLEST new level, NOT a period level from scratch. The smallest is a
   COMBINED origin+flip level: at level 2 ALSO call flip_wait (throttle.rs:410) so both frame events
   are held on the card's landings (a few lines, I_Lim). OR the per-chunk give-back hold (narrower
   scope, PB-18(c), SILENT, sign-off, its own design + refute). The GX21 period level is PAPER ONLY
   and is NOT built from scratch while an existing or smallest-combined level can cover.
4. IF NO LEVEL COVERS RelevantDone at acceptable cost: the live arm is REFUSED (I_Lim cost/risk
   verdict, NOT impossibility); the count + substrate + registry + no-op + fallback stages still hand
   back; the pool serves the GPU-RO ring only if admission closes, else the registered buffer stays
   old-shape and the ring does NOT gain the direct read (whole-buffer granularity, sec 5).

THE SIGN-OFF ASK (exactly what I would ask the user, frame pacing SILENT, default change needs sign-off):
"Frame pacing is SILENT (GX-A31b/CP-A17): the kit does not say frame events license memory reuse, and
SILENT is not a licence to violate observable synchronization. I ask sign-off to RUN THE OPT-IN
FOUR-ARM PACING EXPERIMENT (gate level 2 and writer_n level 4, substitution OFF and ON separately,
VICTORY_FRAME_THROTTLE live switch, default 0 UNCHANGED, no default flip). It measures the pacing
cost ON ITS OWN (frame time, frame-time variance p90/p99/give-ups, CPU/GPU idle) and demonstrates the
must-fail (preventer OFF permits the forbidden ring reuse, ON prevents it, attributable to the level).
Pacing is GAME-WIDE (every frame's origin wait held), so the cost is not limited to substituted
allocations; the four arms report it separately so the placement win cannot conceal it. I do NOT ask
to flip any default. IF the experiment shows gate covers RelevantDone at acceptable game-wide cost, I
ask a SECOND sign-off to ADMIT GATE as the live-arm preventer (still opt-in, default off). IF
RelevantDone = flip or a compute-queue read, gate does not cover it; I ask whether to build the
smallest combined origin+flip level (I_Lim, a few lines) or the narrower per-chunk give-back hold
(SILENT, its own sign-off), NOT a period level from scratch. Gate 4a stays OPEN until the five
deliverables are answered and the must-fail demonstrated."

GATE 4a IS OPEN. This design does NOT pretend it is closed. The live arm (stage C, sec 5) is GATED on
gate 4a closing (the preventing mechanism IN, the must-fail demonstrated, the epoch witness clean,
the sign-off given). A favourable heap probe NEVER closes it (HEAP-TYPE 4a, HT-GATE-INDEP).

## 5. STAGES (one commit each, behind a switch default OFF byte-identical, count-only first)

Every stage: independent review of the diff (not its author), MAX reads it before any run,
tools/check.py NO NEW FAILURES (quote its line), the lock gated before a measured run. Agents never
launch or wait on a run; MAX merges ONE exe and runs ONE A/B. Nothing that holds or stores game
memory runs before review.

STAGE A (COUNT ONLY, one commit, BUILDABLE after the refute): `VICTORY_HOST_POOL_COUNT=1` (+ the
existing VICTORY_RING_BOOK, VICTORY_POOL_COUNT / placepool census brought from build-ringbook
182f46ffe, VICTORY_PACE_COUNT). Default off = byte-identical (no env read past a OnceLock, no
counter, no log line). NO behaviour change, NO title-visible byte change ON.
- Files: xmem.rs (reservation candidate capture + diag; split/commit/map/protect/free census hooks,
  count only), hostpool.rs (census book, counters, line), backing.rs (owner registry READ-ONLY: stamp
  at open + remap gen++ bookkeeping, NO consumer refusal, G3-style would-mismatch count),
  ringhook.rs/ringbook.rs (extend writer coverage count-only; the live-route reader-recording point +
  write-before-fence counter, count-only), shadow.rs/host.rs (pool share of guard/asking/compare/copy,
  read census), pace-count + event ladder (run-ahead, done-signal honesty).
- Counts: the ACTUAL reservation shape/site/size at 1e8649f/1e86440 (raw kind/flags/protect/base-null/
  placeholder; resolves the 0xb900000-vs-0xae00000 U_Lim and the kind-0x42000 branch precision); the
  reserve-time cache protect (decides the MEM-A17 label); the five-piece split offsets/protects;
  map/remap/unmap/alias rates + content-bearing source pages; CopyPageMappingsX pool hits
  (queue.rs:1310-1315, the tiled-heap alias path); DirectStorage destinations over pool pages
  (address vs page number); VirtualProtect reachability by caller module; XMemVirtualQuery on the
  pool; protect/release/decommit calls; the pool's share of guard faults / asking ms / compare ms /
  copy MB; OUR CPU reads of the pool by kind; writer coverage (book vs guard faults, per-path positive
  controls); run-ahead depth + event ladder rungs; the hook cost; the cached-shadow window (a copy
  made before the placement).
- THE INSTRUMENT-LIVE MATRIX: every zero counter has a positive at the same spot (the OFF arm shows
  it > 0, or a calls-seen counter > 0). Named per counter.
- THE ROAD LADDER RUN (a road count run, ladder + run-ahead, recorder on, live arm OFF) is a Stage A
  output / Stage C gate. A shop-only ladder cannot clear Stage C.
- THE RelevantDone IDENTIFICATION PROCEDURE: run it; output a validated candidate or an honest refusal.
- Stage A DOES NOT decide pieces 3/4 (the CPU census cannot see GPU traffic, PB-13); defaults them
  REFUSED, names the GPU-side bus probe (a diagnostic compute pass counting accesses, or a card-meter
  A/B live vs copied) with a numeric threshold.
- Must-fail: contract_mc2_coverage (synthetic injected events, NEVER a live guest write in the count
  arm), contract_mc3_off_inert, contract_g3_readonly_registry_no_refusal (the registry counts but does
  not refuse or change a byte; ALLOC T16 pattern). Positive: a deliberately aliased page counted; a
  known write booked; each counter's instrument-live positive.
- Exports: the ledger region ids (Piece records) + the writer/region map.
- Integration scheduled: placepool.rs from build-ringbook 182f46ffe; VICTORY_GPU_RO_LEAVES
  (max/substrate-wire 32b6f0f8f) MOOT for a placed range, NOT the GPU-writable put-back answer (the
  general title-wins merge is); name the branch + conflict risk at join.

STAGE B (OWNER REGISTRY REFUSAL, one commit, the FIRST stage that changes behaviour WHEN ITS SWITCH
IS ON): `VICTORY_BACKING_OWNER=1` (default off = byte-identical). The registry refusal active for ALL
homes (Pool/Onion/Garlic/Inplace/LowPrivate/L0), co-owned with ALLOC order 1's gen. Fixes the
competing-owner hazard (the buffer/window order inconsistency, the try_open_low_l0_dma second heap,
the lowprivate overlap) and may fix the pre-existing placeonion Drop/STATS underflow (saturating gone
or count onion placements).
- THIS IS A BEHAVIOUR CHANGE: a second home on an owned range is REFUSED (fail-closed to copy or to
  the existing owner's serve) where today it might open. With the switch OFF: byte-identical.
- GATED on: Stage A's registry census read (G3 would-mismatch rate), independent review, MAX read.
  It is a correctness fix independent of the pool substitution; it does NOT require gate 4a.
- Must-fail: contract_pb03_second_home_on_owned_range_refused (HT-OWNER-REGISTRY),
  contract_pb04_remap_invalidates_ownership, contract_pb08_borrower_keeps_backing (ALLOC T3).
  Positive: one owner resolves in both paths; the in-flight borrower keeps its backing.
- Files: backing.rs (the registry + refusal), inplace.rs (place_for/place_part/private_whole/open
  consult it), shadow.rs (lookup_with/loose/copied_buffer/try_open_low_l0_dma consult it),
  placeonion.rs/placegarlic.rs (placed_for/freeing consult it), xmem/lowprivate.rs (reserved/inside/
  make refuse a pool-owned range), watch.rs (the remap/free hooks bump gen + retire the entry).

STAGE C (THE POOL SUBSTITUTION + NO-OPS + COPY-OUT FALLBACK + LIVE SERVE, one commit, the FIRST stage
that changes TITLE-VISIBLE MEMORY): `VICTORY_HOST_POOL=1` (default off = byte-identical). The make
answers the reservation with one committed host region below 4 GiB, the contract-preserving no-ops
(sec 3.4), one heap, the placed_card live serve for the admitted unit, the copy-out fallback (sec 3.2).
- THE LIVE UNIT IS THE REGISTERED BUFFER (ring+3+4, 0xae00000 at pool+0xb00000) or the whole
  0xb900000 reservation, NOT the ring alone (whole-buffer eligibility, placed_for start+len <= end,
  placeonion.rs:398-400). Pieces 0/1 (outside the key) may be separate regions. NO in-region hybrid.
- GATED ON ALL OF (NOT built blind):
  1. Stage A census: alias/content/CopyPageMappingsX/DirectStorage answers safe (else refuse/copy-in).
  2. Stage B registry IN (exclusive ownership, no second heap).
  3. GATE 4a CLOSED: the preventing mechanism IN (gate admitted with sign-off, or the smallest
     combined level built + refuted), the must-fail demonstrated (preventer OFF permits, ON prevents).
  4. THE EPOCH WITNESS: epoch_violations = 0 + write_before_fence = 0 + the GPU readback canary arm
     clean, EACH with its injected control (sec 3.3).
  5. THE ROAD LADDER: 0 confirmed hazardous reuse on the ROAD (not just shop).
  6. THE PIECES 3/4 BUS-COST PROBE admitting live serve (else the registered buffer is NOT
     substituted, stays old-shape, the ring does NOT gain the direct read).
  7. THE MS BAR: pool asking+guard+compare share > 1.5 ms.
  8. The four-arm pacing cost A/B acceptable ON ITS OWN (user sign-off, SILENT, game-wide scope).
- If the bus probe refuses 3/4, or the epoch is dishonest with no cure, or the share is below the bar,
  or gate 4a stays OPEN: Stage C ships COUNT-ONLY / refused live serve (I_Lim cost verdict, NOT
  impossibility). The substrate + registry + no-op + fallback machinery still hand back.
- Must-fail: contract_mc1_window (G-12), contract_mc3_off_byte_identical (incl the export),
  contract_mc4_14_registered_buffer_coverage + one allocation + the LIVE-READ canary,
  contract_mc5_no_ops + calls-seen + wrong-export, contract_mc6_epoch_witness, contract_mc7_put_back
  (the UB=0 arm), contract_mc8_content_map, contract_mc9_cache_property, contract_mc10_alias,
  contract_mc11_per_region_fallback, contract_pb12_13_write_survives_fallback,
  contract_mem14_map_shows_pages, contract_mem19_14_scatter_per_address,
  contract_mem10_14_protect_old, contract_pb11_14_release_keeps_class,
  contract_pb17_14_store_after_commit_succeeds (make-before-no-op). Positive: the card reads the
  title's bytes live byte-exact at bias (the GPU readback canary); asking ms for the unit = 0; guard
  faults in the unit = 0; put-back 0.00 MB/frame; each zero's instrument-live positive.
- Files: xmem.rs (the corrected-window gate step 4, split no-op step 6, map no-op + copy-in step 7,
  scatter per-address step 8, VirtualProtect export only-on step 9, plain release/decommit no-op,
  substitute-and-continue the eight step 5), hostpool.rs (make/holds/book/wanted/placed_for/retained
  slices/refusals/copy-out fallback), backing.rs (the pool owner entry), inplace.rs (reused open/
  place/private_whole), shadow.rs (placed_card serve precedence over the whole key, L0 skips the
  owned range, the cached-shadow window counted), ringhook.rs/ringbook.rs (the observer hooks + the
  live-route reader point + write-before-fence the coverage gate reads).

STAGE D (DESCOPED / RESEARCH, NOT built until Stage C's whole-buffer serve is judged; one commit each
later): the per-range serve (a lookup keyed by the RUN's range, not the buffer key, so a run inside
the substituted range is served live while a crossing run still copies; the cached shadow must become
range-aware; I_Lim, its own correctness burden, named tests contract_pb15_14/15/16); the whole-block
end-state (0xb900000 one region once every piece admitted, its fallback the whole block, stated
honestly); pieces 0/1 graduation; the instruction-book route learns the regions that STAY guarded
(BOOK-LIVE -> SHADOW -> LEARNED by=Book, the PB-13 floor bounds it). The submit thread is NOT idle at
this end-state (descriptor translation ~14.4 us/draw, the other blocks' copies/asking remain).

THE FIRST BEHAVIOUR STAGE: Stage B (the owner registry refusal) is the first that changes behaviour
when its switch is ON (a competing-owner refusal, fail-closed). Stage C is the first that changes
TITLE-VISIBLE MEMORY (the reservation substituted, the live serve). Both default OFF byte-identical.
Stage A is count-only (no behaviour change). Gate 4a gates Stage C's LIVE arm, not Stage B.

## 6. KILL SEQUENCES (concrete, smallest fix, classified H_Lim / I_Lim / U_Lim; PB-13 the only H_Lim)

- K1 CPU reads the ring in CARD memory -> 800+ ms frames (THEIRS barup5/rring7). A MEASURED PCIe cost
  fact (~40 MB/s CPU-mapped VRAM read), hardware in nature; NOT a limitation this route meets (the
  pool is HOST PC memory). Handled by construction. Not a route H_Lim.
- K2 Allocation outside address_range(flags) or >= 2^37 -> a 32-bit request truncated, or shaders read
  zeros above the directory reach (THEIRS rhost2/3). I_Lim (one argument to the allocation; the
  directory reach is OUR shader emit limit, TITLE_TOP_BITS=37 xmem.rs:117, widen-able at cost). Fix:
  address_range(flags) ∩ below-2^37 ∩ 2 MiB alignment, refuse + free if outside (G-12 NO WAIVER,
  contract_mem_07). Handled.
- K3 Title runs ahead (clock-tick origin/flip, throttle level 0, throttle.rs:623) -> reuses a ring
  slot before the card reads it -> road quilt. I_Lim (our pacing/done-signal honesty) + U_Lim
  (run-ahead depth on the ROAD unmeasured, RelevantDone unidentified). Fix: the preventing mechanism
  (sec 4, gate admitted opt-in with sign-off + must-fail, or the smallest combined level), gate the
  live arm on the witness + road check. NOT H_Lim; keep attempting. GATE 4a OPEN until closed.
- K4 A missed writer (second allocator 0x31e30, transform job 0x4e333f0, record filler 0x4e4af00,
  per-frame arrays, slot pools, chunk users +0x517a480/+0x50b8970) -> book blind -> epoch unproven.
  I_Lim (hook coverage). Fix: the full set (sec 3.3 item 6) + per-path positive control + the GPU
  readback canary cross-check + the write-before-fence counter. contract_mc2_coverage.
- K5 A map no-op loses content-bearing pages. U_Lim (whether pool pages carry content at map; THEIRS
  mapped once). Fix: census counts; copy-in (xmem/lowprivate.rs:435-441) or refuse
  (contract_mem14_a_map_shows_the_pages_it_maps). Not a wall.
- K6 VirtualProtect / release / decommit on the pool under a STANDING heap -> error 87. I_Lim
  (RE-LABELLED from H_Lim: lowprivate::back PROVES the pages go back to a placeholder after the heap
  is let go, xmem/lowprivate.rs:272/304; error 87 holds only WHILE the heap stands). Fix: no-op
  protect (sec 3.4d); no-op plain release/decommit keeping region+records (3.4e); the copy-out
  fallback lets the heap go first (3.2). The old "never a per-piece PRESERVE" claim WITHDRAWN.
- K7 Put-back landing overwrites newer title writes (RING-PUTBACK-1, MEASURED 0.02-0.06 MB/frame).
  I_Lim. Fix: the placed_card serve removes fetch/land for the served unit; a refused-live unit stays
  old-shape with the GENERAL title-wins merge + the CAS (consumed, sec 3.5), NOT GPU_RO_LEAVES; the
  in-region hybrid STRUCK. Removed by construction for a placed range.
- K8 Double heap (L0 / onion / inplace opens the pool range too). I_Lim. Fix: the owner registry
  (sec 3.1) refuses a second home on an owned range; try_open_low_l0_dma consults it; private_whole
  alone is insufficient. contract_pb03_second_home_on_owned_range_refused. The host two-heap
  willingness U_Lim (unmeasured), the registry I_Lim.
- K9 An aliased pool page (shown elsewhere, INCLUDING CopyPageMappingsX queue.rs:1310-1315). I_Lim /
  U_Lim (alias rate unproven). Fix: census counts (incl the page-mapping copy path); refuse/give-back
  if any (contract_mc10_alias). PB-2/MEM-A16.
- K10 The substitution answers the reservation but the registration/commit expects a placeholder.
  U_Lim. Fix: census confirms the raw kind (the 0x42000 branch precision, sec 0); the
  make-before-no-op ordering (the piece commit MAKE before xmem.rs:168, the no-op only for an
  already-substituted piece); refuse on a shape mismatch. contract_pb17_14_store_after_commit_succeeds.
- K11 One-time open cost / resident memory over budget. I_Lim. Fix: budget refusal, counted; ~50 ms
  open (MEASURED per-MiB inplace cost ~70 ms/256 MB); ~185 MB resident + the title's physical pages
  still allocated (double backing until copy-out); the process ~15 GB on a 32 GB PC with ~2 GB free,
  +185 MB affordable but counted.
- K12 The watch silent at whole-pool scale (only for a residual copy arm). U_Lim. The direct read
  needs no watch. Not a wall for this route.
- K13 A GPU-writable piece (3/4) served live in host is read/written MANY times a frame -> bus crawl
  (THEIRS 1e1d4db in host 91-100 ms). I_Lim / U_Lim (access frequency unmeasured; the CPU census
  CANNOT see it, PB-13). Fix: the GPU-side bus probe measures it; REFUSE live serve for a many-times
  piece (the registered buffer then stays old-shape, the ring does NOT gain the direct read); the
  copy route keeps declared landings + the title-wins merge. Per-region refusal (contract_mc11).
- K14 The ledger/book interface mismatches. I_Lim. Fix: the shared Piece-record region id, the
  co-owned states (UNLEARNED/BOOK-LIVE/SHADOW/LEARNED/REGRESSED, by=Book vs by=Substitution), the
  co-owned AllocRecord v1 + owner registry (ONE record), per-region fallback at the registered-buffer
  granularity, substitution graduates only after the epoch witness.
- K15 The epoch gate INERT on the live route: reader set only by live_pages (ringbook.rs:593, the
  copy path), so on a substituted unit reader=0 and epoch_violations never fires; an in-place rewrite
  of a held chunk is neither take nor give-back. I_Lim. Fix: the live-route reader-recording point +
  the write-before-fence counter + the GPU readback canary (sec 3.3). Without it the gate is a blind
  zero. contract_pb18_22 / _21 / _23.
- K16 The Drop/STATS underflow (placeonion placed_for returns heap Some, never adds inplace STATS,
  Drop calls gone, fetch_sub WRAPS; PORT-MAP-VERIFY sec 6, ALREADY LIVE for placeonion). I_Lim. Fix:
  the pool uses placed_card (heap None, no gone on Drop); the registry stage may make gone saturating
  or count onion placements. The budget check (inplace.rs:145) poisons after one wrap (all future
  inplace placements refused, OverBudget STATS[6]); title_memory_freeing early return (189) never
  fires. Not H_Lim.
- K17 The preventing mechanism's coverage gap (gate governs origin only, NOT flip; writer_n governs
  T-2 writers only, NOT non-writer ring reads; compute/DMA queues not in the graphics present mark).
  I_Lim / U_Lim (RelevantDone unidentified). Fix: the identification procedure (sec 3.3 item 7); if
  gate covers RelevantDone admit it; else the smallest combined origin+flip level or the per-chunk
  hold (sec 4.6), NOT a period from scratch. GATE 4a OPEN. contract_pb18_preventer_off_permits_forbidden_reuse.
- K18 The early return at the alloc site skips the eight registrations -> the GPU-RO gate goes blind
  (range_is_gpu_readonly needs the memclass record). I_Lim. Fix: substitute-and-continue (garlic-style
  xmem.rs:213-230), all eight run on the pool address (sec 3.4f). HT-NOOP-SEMANTICS.
Every limit is I_Lim or U_Lim except PB-13 (the ONLY H_Lim, handled by exclusion + declaration). None
declared impossible; parked branches are parked for cost/risk/unknown (the HARD rule). The former
H_Lim labels on error 87 / PB-6 one-allocation / the 2^37 directory reach are RE-LABELLED I_Lim with
their measured evidence and in-tree workaround. The ~40 MB/s CPU read of card memory is a MEASURED
PCIe cost fact the route AVOIDS by construction (PC memory), not a route H_Lim.

## 7. IN-GAME JUDGEMENT PLAN for MAX (one exe, one A/B, matched draws, shop AND road, hard picture goals)

Agents never launch or wait on a run. MAX builds the joined exe after the independent review and reads
the diff; agents hand back switch-gated branches. ONE exe, ONE A/B per graduated unit, live ABAB in
one launch (first phase = all new switches off).

THE EXE: baseline build-l5-pb14 8c2ad1e + Stage A count + Stage B registry + Stage C hostpool
substitution + the extended writer hooks + pace-count + the epoch witness (live-route reader point,
write-before-fence, GPU readback canary arm) + the OPT-IN pacing experiment (VICTORY_FRAME_THROTTLE
gate/writer_n) + the consumed mechanisms (the CAS LATE sec 4.1, the placed-copy declaration ALLOC sec
5.2b, REPLAN_ASK, GPU_RO_LEAVES where a refused piece still lands), ALL default off (byte-identical
old path). Fresh byte copy of the exe per launch. GAME-LOCK on, recorder on, save backed up, mark KEEP
(eye runs autonomous, never prune). Smooth Motion off before any picture verdict. The lock gated
before a measured run (tools\lock wait-idle --gate 20 --owner MAX). Stop when answered (STOP-RUN).

SPOTS (BOTH required, the road save + coords now exist, ROAD-TEST-KIT-1):
- SHOP front (-2029.14, -5326.99, 5.98, 0), noon, 256 lists, save data-9376 (the canonical fps bar,
  MEASURED, NOT the road spot the zero-copy A/Bs used). MATCHED DRAWS (ab.py fit, gameplay camera
  held), within 5%. The CPU-side fps verdict.
- ROAD (-2292, -5547, 3, 0), clock 12, on foot, 256 lists, save data-9376 loaded from a FRESH COPY of
  the stable road-era backup data-9376-backup-ringhost (the live save oscillates between shop and road
  load points; the backup is never modified). The road artifact scene (the quilt is a road phenomenon;
  shop speed cannot show it).
- A HEAVY/card-bound spot at matched draws + the CARD METER (the route's cost is card-side; a shop win
  can become a loss in a card-bound scene). The bus-read cost needs an intervene A/B (Coz cannot speed
  a card-bound wait).

ARMS (the FOUR-ARM pacing split, sec 4.4, REQUIRED; plus the substitution A/B):
- Pacing experiment (four arms): (sub OFF, pacing OFF), (sub OFF, pacing ON=gate), (sub ON, pacing
  OFF), (sub ON, pacing ON). Report the pacing cost ON ITS OWN (Arm2-Arm1, Arm4-Arm3), never netted
  against the placement win. Repeat with writer_n if gate's coverage/cost is in question.
- Substitution A/B: OFF (VICTORY_HOST_POOL unset) vs ON (=1), matched draws, ABAB interleaved.
- MOVE my-settings.txt ASIDE FOR BOTH ARMS and set the SAME substrate switches explicitly in both, so
  the ONLY difference is the arm's switch; check env.txt of every arm. Stack the diagnostic switches
  IDENTICALLY in both (RING_BOOK, PACE_COUNT, POOL_COUNT, PLACEMENT_BOOK, the epoch witness). Measure
  the hook cost separately (hooks off vs on). The GPU readback canary is a SEPARATE arm, NEVER the
  measured arm. mc_ab_arms_differ_only_by_the_route_switch.

LOG LINES / COUNTERS that answer it (each with its instrument-live positive):
- placement book: the unit substituted (site 1e8649f), asks served > 0, whole=true, ONE heap; refusals
  counted (NotRing/HostRefused/OutsideAddressRange/Aliased/EpochUnproven/BusCostRefused/SecondOwner).
- owner registry: one owner per generation; second-home refusals > 0 on the injected control; remap
  invalidations; the G3 would-mismatch rate (Stage A) vs the refusal rate (Stage B).
- pool census: guard faults in the unit = 0 (OFF arm > 0); asking ms for the unit = 0 (OFF arm > 0);
  map/split/protect/release no-ops calls-seen > 0; alias/unmap/remap/CopyPageMappingsX/DirectStorage
  counted; content-bearing maps = 0 (maps-seen > 0); the eight registrations ran (class record present).
- ring book coverage: missed = 0 with every per-path positive fired; epoch_violations = 0 +
  write_before_fence = 0 (the injected early-done positive fired); the live-route reader recorded
  (reader > 0 on the live route); the GPU readback canary clean (the injected stale-read control fired);
  canary FAIL while book 0 = coverage gap, route closed.
- event ladder / pacing: CONFIRMED hazardous reuse = 0, source-read-after-done = 0; run-ahead depth;
  the ROAD ladder run present; RelevantDone identified or the arm refused; the origin wait held ms /
  give-ups / variance (gate ON vs OFF); the preventer must-fail (OFF permits the forbidden reuse, ON
  prevents it).
- L0_RING: put-back 0.00 MB every frame (the UB=0 OFF arm shows it > 0), ring fetched ~0.
- late-write (consumed): late_cpu / late_gpu / would_overwrite_bytes / refused_bytes / revert_residual
  on the REFUSED pieces that stay on the copy route; placed_writer_ungated (the cross-copy alias rate);
  prompt_early_send. Read alongside the ladder to distinguish write-too-late from read-too-early at
  the artifact frame (the road artifact is OPEN and UNATTRIBUTED; no attribution without both counter
  sets, LATE sec 8).
- ledger: per-region state; which units graduated by=Substitution vs by=Book; REGRESSED events
  (copy-out fallback, per region); the per-unit bus cost (the GPU probe) for 3/4; the submit-thread ms
  breakdown (the honest bound).
- frame line: ms_per_frame, draws_per_frame, us_per_draw, preparing_ms, prep_copies_ms, copy_back_ms,
  gpu_wait_ms; FRAME-TIME VARIANCE (p90/p99, std dev); CPU/GPU IDLE; the CARD METER (bus read time for
  the live unit) at BOTH spots.

HARD PICTURE GOALS (pass/fail at BOTH spots, EVERY arm, paired with mechanism checks; A CLEAN PICTURE
IS NOT A PASS):
- SKINNING FACES: pass = faces/skinning intact (no stale-byte skinning, the #4516 signature); fail =
  any baked-skin stale frame. Observed at the SHOP (NPCs present) and a close face pass, AND at the
  ROAD (on foot). Where the scene shows no faces, state "not visible" explicitly, never a silent pass.
  PAIRED MECHANISM CHECK: the late-write counters (late_cpu/late_gpu/would_overwrite_bytes) on the
  skinning region at the artifact frame + the epoch witness; a clean face picture with a non-zero
  would_overwrite or a coverage gap is NOT a pass (the hazard is masked, not cured).
- RT FLICKER: pass = no ray-traced lighting/reflection flicker (rt arm); fail = any flicker frame.
  Observed at BOTH spots where RT is active; else "not visible". PAIRED MECHANISM CHECK: the epoch
  witness + the ladder + the late-write counters on the RT region; the rt pass forces the safe pair
  (unified_back), so a flicker-free rt arm with an open epoch gate is NOT a pass.
- A perf win regressing either goal at EITHER spot is NOT a win. A clean picture without the mechanism
  checks (registry one-owner, epoch witness clean with positives, put-back 0, no-op calls-seen, the
  preventer must-fail) is NOT a pass. The picture is the user's judgement; the mechanism checks are
  the design's, and BOTH must hold.
- ROAD ARTIFACT NON-ATTRIBUTION: the road artifact is OPEN and UNATTRIBUTED. This design does NOT claim
  the substitution causes or fixes it. The distinguishing observation (write-too-late vs read-too-early):
  if the late-upload counter is NON-ZERO on the affected region at the artifact frame, it is a landing/
  upload putting OLD bytes over a NEWER write; if ZERO there and the ladder/epoch counters NON-ZERO, it
  is premature done (read-too-early). Run BOTH counter sets and read the artifact frame's region before
  any attribution. No release note or finding may cite the road artifact as fixed/reproduced/caused
  without that evidence.

DECISION: a resolved win = the matched-draws CI excludes 0 at the shop AND no card-bound regression at
the heavy spot AND the road picture clean (both hard goals) AND the mechanism checks hold (coverage 0
missed with positives, epoch witness clean, put-back 0, registry one-owner, the preventer must-fail
demonstrated) AND the pacing cost acceptable ON ITS OWN (sign-off). The ms bar (pool share > 1.5 ms)
gates whether Stage C is worth a run at all. If gate 4a stays OPEN, or the epoch is dishonest, or the
bus probe refuses 3/4, the live arm is GATED/refused, not shipped; the count + registry + substrate
stages still hand back. THE MISSING-LINE GATE: the exp json carries the log filter + each count's
target; the run script greps the first 60 s for each expected line and STOP-RUNs (void) if one is missing.

## 8. WHAT REMAINS UNKNOWN (U_Lim register, never guessed) + THE REPRODUCTION REQUIREMENT

UNKNOWN (each named with what resolves it):
- The actual reservation shape/site/size in OUR build (0xb900000 placeholder per THEIRS vs the
  0xae00000 POOL-GATE-FIX observed; the kind-0x42000 branch precision, sec 0). Stage A census resolves.
- The pool's alias/unmap/remap/content-map/CopyPageMappingsX/DirectStorage-form rates; whether a DLL
  calls VirtualProtect on the pool. Stage A counts.
- The title's run-ahead depth on the ROAD and WHICH done signal authorizes ring reuse (RelevantDone).
  Stage A's road ladder + the identification procedure; the reference's fenced-reuse claim is a CODE
  comment + reported behaviour, not a package must-fail (U_Lim under our timing). GATE 4a depends on it.
- Whether gate (or writer_n) COVERS RelevantDone at acceptable game-wide cost, and whether the
  preventer must-fail demonstrates it (OFF permits, ON prevents). The four-arm experiment + sec 4.3.
  GATE 4a OPEN until answered.
- The pieces 3/4 GPU bus cost (many-times access; the CPU census cannot see it, PB-13). The GPU-side
  probe, NOT the census.
- The pool's exact asking/guard/compare ms share; the live bus-read cost at shop AND a card-bound spot;
  the ~1.7x cached cost on OUR card. Stage A + the resolved A/B + the card meter.
- Whether the host allows a SECOND OpenExistingHeapFromAddress1 heap on a range that already has one
  (the code does not prevent it; the host's answer unmeasured). A local host/card test. The registry is
  needed either way (I_Lim); the host willingness U_Lim.
- Whether OpenExistingHeapFromAddress on the substituted block behaves identically on OUR driver/
  adapter (the reference's rules were measured on its PC, partly software adapter). A probe.
- Whether any Shadow::gpu() consumer hits a garlic window shadow with bias > 0 (the garlic placed_card
  convention passes the base gpu; not traced to a bind site). The pool uses the safer convention (gpu =
  GPU address of start AND bias), so this is a precision note on existing garlic, not a pool defect.
- The in-game rate of the late-write hazards on the REFUSED pieces (P4b/P6/P9 prompt early-send, the
  placed-copy cross-copy staleness, the store-and-revert CAS residual). The consumed counters (LATE
  sec 6) count them; the rates UNMEASURED.
- The per-range serve's correctness (if built, Stage D): the range-aware cached shadow, the
  crossing-run copy, the partial-overlap refusal. Descoped research.
- The exact split offset between pieces 0 and 1 (THEIRS doc: not measured). The census.
- The road artifact attribution (write-too-late vs read-too-early). Needs both counter sets at the road
  spot. UNATTRIBUTED until then.

THE REPRODUCTION REQUIREMENT (binding, port-map-response + PORT-MAP-VERIFY sec 11): the contributor's
35 -> 25 ms is THEIRS at the BEACH on the reference line, a STACK delta (rdma1/2 host pool vs rbase1
guarded) that included pieces 3/4 served live UNBOOKED and UNPROVEN. It MUST be REPRODUCED on a
COMBINED baseline (our tree + the ported host pool + the four protections + the admitted preventer),
NOT assumed to transfer. The cleaner pair on their side is rhost5/9 vs rbase2 (host-pool only). OUR
prize is bounded by Stage A's measured pool share minus the live bus cost; the ms bar (> 1.5 ms) gates
the run. Do NOT promise 10 ms at shop. The combined-baseline reproduction is a Stage C judgement
output, not a precondition asserted from their numbers.

WHAT THIS DESIGN DOES NOT DO:
- It does not move the ring or patch title globals; it does not put the pool in card memory.
- It does not build a per-flight snapshot (a copy defeats the win); the epoch is discharged by the
  preventing mechanism + fenced reuse + honest done signals + the witness, gated on the ladder/
  coverage/road check.
- It does not make aliased pages coherent in a private pool (PB-2 refusal).
- It does not build the live serve blind: Stage C is gated on the census + registry + gate 4a + the
  epoch witness + the bus probe + the ms bar + the road ladder + the pacing sign-off.
- It does not graduate the RING ALONE through the existing placed serve (the smallest live unit is the
  registered buffer); the per-range serve is DESCOPED to Stage D research.
- It does not keep a card-copy hybrid inside a substituted region (STRUCK); a refused-live unit stays
  WHOLLY old-shape with the title-wins merge + the CAS.
- It does not use a bare release+re-reserve fallback (WITHDRAWN); the copy-out sequence preserves bytes.
- It does not answer a 32-bit request above 4 GiB (G-12 NO WAIVER; the old window WITHDRAWN).
- It does not duplicate the CAS or the placed-copy declaration (CONSUMED from LATE/ALLOC).
- It does not let a favourable heap probe close a correctness gate (HEAP-TYPE 4a, HT-GATE-INDEP).
- It does not flip a pacing default or pretend gate 4a is closed (OPT-IN, sign-off asked, OPEN).
- It does not build a period throttle level from scratch while an existing or smallest-combined level
  can cover (evaluate gate/writer_n FIRST).
- It does not copy, merge or credit the reference code (IDEAS-ONLY, re-implemented behind our switch).
- It does not declare anything impossible; PB-13 is the only H_Lim, every other limit I_Lim/U_Lim.
- It does not build, run, push or create an exe. Design only; an independent refute, then MAX reads,
  then the stages.

## 9. HANDBACK

Note: W\PORT1-RECONCILED-DESIGN-1.md (this file). The reconciled Port 1: the direct-read host pool
built into our tree (hostpool.rs / VICTORY_HOST_POOL, supersedes the placering/VICTORY_RING_SUB working
name, ONE implementation), every OP-9 protection carried, the four correctness additions AS the design
body (sec 3), gate 4a's preventing mechanism named and OPEN with the user's five deliverables + the
four-arm split + the opt-in sign-off ask (sec 4). Baseline build-l5-pb14 8c2ad1e verified clean; every
file:line re-read there and cross-checked against PORT-MAP-VERIFY-1's pin (agree on all decisive lines;
the kind-0x42000 placeholder-branch precision corrected, sec 0). Contract map first (sec 1). Insertion
points (sec 2, 21 rows verified). Stages A count-only / B owner-refusal (first behaviour change) / C
substitution+live (first title-visible change, gated on gate 4a + the witness + the bus probe + the ms
bar + the road ladder + the pacing sign-off) / D descoped (sec 5). Kill sequences K1-K18 classified,
PB-13 the only H_Lim (sec 6). Judgement plan one exe one A/B four-arm pacing split, shop AND road,
skinning faces + RT flicker hard pass/fail PAIRED with mechanism checks, a clean picture is not a pass
(sec 7). UNKNOWN register + the combined-baseline reproduction requirement (sec 8).

CONTRACT MAP SUMMARY: PB-1/2/3/4/5/6/19 backing identity + exclusive ownership + generation (KEPT
target); PB-7/8/9/10 lifetime/fence/locks/lease (KEPT); PB-11/12 fail-closed + no lost write (KEPT);
PB-13 the ONLY H_Lim (GPU DMA bypasses the dirty bit, handled by exclusion + declaration); PB-14/15/16/
17 L0 eligibility + the corrected window + the GPU-RO record (KEPT); PB-18 the central gate
(UNPROVEN, route (c) NOT ADMITTED, the preventing mechanism + witness are DEPENDENCIES of live
consumption); PB-20/21/22 WC/asking (KEPT/n-a); MEM-A8/A14/A16/A17/A29/A30, WT-A1/A14/A19, CP-A2/A14/
A15/A17/A18/A25, GX-A10/A12/A21/A22/A23/A25/A26/A31, LD-A1/A15/A16 mapped (sec 1); G-12 NO WAIVER;
frame pacing SILENT (sign-off). Every KEPT is a design target with a named must-fail, NOT a verified
implementation; nothing here is L5.

THE FOUR ADDITIONS + CONTROLS: (1) exclusive backing ownership, the shared backing.rs registry co-owned
with ALLOC gen, every consumer named (10 groups, sec 3.1), must-fail HT-OWNER-REGISTRY (a second heap
on a pool-owned range refused), remap invalidates ownership atomically; (2) the copy-out fallback, the
full lowprivate::back sequence wired (sec 3.2), must-fail contract_pb12_13 (a guest write survives a
region fallback); (3) prospective PB-18 admission + the independent GPU witness (sec 3.3), the
preventing mechanism a DEPENDENCY, the live-route reader point + write-before-fence counter + GPU
readback canary with expected bytes, count/canary VALIDATE never LICENSE, must-fails contract_pb18_20/
21/22/23/24; (4) contract-preserving no-op semantics (sec 3.4), split/coalesce virtual bookkeeping
(PB-17), physical map/scatter same-page-or-copy-in-or-refuse (per-address scatter), protect records the
asked class + returns the guest's previous protection, plain release keeps region+records, the alloc
insertion substitute-and-continue (the eight registrations enumerated), must-fail HT-NOOP-SEMANTICS.

THE PREVENTING MECHANISM + SIGN-OFF: evaluate GATE (level 2) FIRST (its present mark covers the whole
frame's graphics-queue reads), writer_n SECOND (weaker, T-2 writers only). Five deliverables answered:
MECHANISM (the causal chain, sec 4.1), COVERAGE (gate governs origin + the graphics line, NOT flip/
fence/compute-DMA; writer_n weaker; the uncovered signal is an uncovered hazard, sec 4.2), CORRECTNESS
(the must-fail: preventer OFF permits the forbidden reuse, ON prevents it, attributable to the level,
sec 4.3), COST (four arms, frame time + VARIANCE + CPU/GPU idle, pacing cost ON ITS OWN, sec 4.4),
SCOPE (GAME-WIDE, every frame's origin held, not only substituted allocations, sec 4.5). The smallest
buildable mechanism: admit gate if it covers RelevantDone at acceptable cost; else the smallest
combined origin+flip level (a few lines) or the narrower per-chunk hold, NOT a period from scratch
(sec 4.6). SIGN-OFF ASK: run the OPT-IN four-arm pacing experiment (default 0 unchanged, no default
flip), then a second sign-off to admit gate as the live-arm preventer if it covers; gate 4a OPEN until
the five are answered and the must-fail demonstrated. SILENT is not a licence.

STAGE PLAN: A count-only (BUILDABLE after refute); B owner-registry refusal (first behaviour change,
gated on A census + review, independent of gate 4a); C substitution + no-ops + fallback + live serve
(first title-visible change, gated on A + B + gate 4a CLOSED + the epoch witness + the road ladder +
the bus probe + the ms bar + the pacing sign-off); D per-range serve / whole-block end-state descoped.
One commit each, switch default OFF byte-identical, independent review + MAX read before any run.

WHAT REMAINS UNKNOWN: the reservation shape, the alias/content rates, RelevantDone + the road run-ahead,
gate's coverage/cost + the must-fail, the pieces 3/4 bus cost, the pool ms share, the host two-heap
willingness, the driver/adapter open behaviour, the late-write rates on refused pieces, the road
artifact attribution. THE REPRODUCTION REQUIREMENT: the contributor 35 -> 25 must be reproduced on a
COMBINED baseline, not assumed to transfer; our prize is bounded by the measured pool share minus the
live bus cost, the ms bar gates the run.

Next per CONDUCTOR: an independent refute of this design (step 3), then answer every P0/P1 in the text
with a named failing test (step 4), then MAX reads, then Stage A count-only behind
VICTORY_HOST_POOL_COUNT. One WORKBOARD line prefixed MAX-PORT1-DESIGN (appended ASCII via shell, the
legacy-encoding rule). No code, no cargo, no game, no network writes, no subagents, no worktree edits.