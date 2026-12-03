# RING-ROUTE-REFUTE-A-1: independent refute, lens A (contract and data loss)

Target: `RING-ROUTE-DESIGN-1.md` (the direct-read ring route, OP-9), design only.
Code read: `build-l5-pb14`, head `8c2ad1e1de` (base `9207eb3`; PB-14 L5 on top). Every
file:line below was read in that worktree. The design says "verified in build-l5-pb14 at
9207eb3"; the worktree carries one PB-14 commit on that base, which does not touch the
lines used here.

Sources used before reading files by hand (holy-grail order):
- graphify-notes: the prior designs and refutes (`RING-POOL-HOST-DESIGN-1`,
  `RING-POOL-HOST-REFUTE-A/-B`, `RING-PUTBACK-1`, `PB23-TITLE-SYNC-1`, `ZEROCOPY-COMPARE-1`,
  `RING-ROUTE-REFERENCE-1`) and the board lines 23:2x to 23:10x.
- graphify-code: node lookups only to find the symbols; every body was then read in the
  worktree, because the kept graph is a snapshot of another tree.
- graphify-kit: not re-walked for this lens. Every rule used here is already kit-cited in
  `docs/contracts/` (MEM, WT, CP, GX, LD) and in `docs/contracts/zero-copy.md` (PB-1..22).
- Exa: not used. No driver or web fact decides this lens; the questions are our code and our
  own measured canary.

Labels: CODE (a line in this tree), DOC (a contract rule), MEASURED (a recorded run named in
the board or a note), THEIRS (the reference package, unverified here), GUESS. Limitations are
labelled H_Lim / I_Lim / U_Lim per the hard rule; nothing here is called impossible.

## Verdict

**BUILD THE COUNT ONLY.**

S1 (`VICTORY_RING_SUB_COUNT`, `VICTORY_RING_BOOK`, the pool census, count only) is safe to
build and is the right next step. It answers the questions this refute cannot: the actual
reservation shape, the alias/unmap/content-map rates, the pieces 3/4 access frequency, the
run-ahead depth, and the pool's share of asking/guard/compare.

S2 (per-piece live serve) and S3 (region by region, then the whole block) as written are
**DO NOT BUILD** until P0-1, P0-2 and P0-3 are answered in the text with named must-fail
tests. None of the three touches S1.

---

## P0 findings

### P0-1. The REGRESSED / per-region fallback loses the piece's live bytes

Design text (0c): "on any refusal (alias, content-map, host-refused, bus-crawl, or a hazardous
reuse the observer/canary detects), this route falls back for THAT REGION ONLY: release the
piece's host sub-region, re-reserve its placeholder sub-range, re-map views+guards".

Concrete sequence:
1. The piece is substituted and opened as a host heap; the title writes V into it; the card
   reads V live from the same bytes.
2. At runtime the observer sees a hazardous reuse (or the alias/content gate fires after a
   level load), and the ledger says REGRESSED for that piece.
3. The fallback releases the host sub-region. There is no copy-out in the sequence: V exists
   only in the committed (or replaced) allocation being released. The re-reserved placeholder
   and the re-mapped section views hold the section's older bytes, not V.
4. The title reads zeros or stale bytes at an address it never stopped owning. The console's
   `XMemMapPhysicalPages` replacement/remap keeps the reservation's bytes (MEM-A14); this
   fallback does not.

The design's own K6 says "never a per-piece PRESERVE on a committed region (error 87)", but
that is true only while a heap stands on the pages. In this tree the existing fallback does
exactly the preserve the design calls impossible: `lowprivate::back` lets the heap go
(`lowprivate.rs:272`), makes the run read-only so a title store waits (`:288`), copies the
bytes out into the pages (`:289-295`), then frees the run with
`VirtualFree(at, len, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER)` (`:304`) and re-maps views. It
is the correct, proven pattern and it preserves the bytes. The design's bare release plus
re-reserve does not. The error-87 claim is an I_Lim (heap must be let go first), not a wall.

Smallest fix: specify the fallback as `lowprivate::back` does it, per piece: let the heap go
and wait its flights, copy the piece's sub-range out into its section pages, then
`MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER`, then re-map views+guards. That requires the
placering book to retain, per substituted piece, the last map's `Slice`s and protection (see
P1-8). Named must-fail: `contract_pb12_13_a_title_write_survives_a_region_fallback` (write
V, force REGRESSED, assert V at the title address and through the views). Label: I_Lim
(scheduling/bookkeeping; a copy-out or a no-fallback policy removes it).

### P0-2. A refused-live piece on a card copy keeps the RING-PUTBACK-1 lost write, and the design's only guard does not cover GPU-writable pieces

Design text (0b): "A piece that refuses LIVE serve (bus cost) but whose coverage is proven
may keep a card copy inside the host region (hybrid, the poolfill idea)". Section 3 says any
piece that still lands "keeps the put-back guard (`VICTORY_GPU_RO_LEAVES`, max/substrate-wire,
brought over or relied on via the placed serve)".

Concrete sequence (pieces 3 and 4 are both writer classes: the title fills them through the
second allocator, transform job and record filler, and shaders write them):
1. Piece 4 is refused live serve and kept on a card copy filled from the pool (the poolfill
   shape: the card reads the title's bytes at execution).
2. The title writes V1; the copy is filled with V1; the card writes its own bytes.
3. The title writes V2 after the fill; V2 is in neither `held` nor `dirty` nor `sent`
   (`RING-PUTBACK-1`, steps 4 to 6).
4. At land the merge sees card V1 != held, title V2 != card V1, and stores V1 over V2. A title
   write is lost (MEM-7, PB-12).

`VICTORY_GPU_RO_LEAVES` cannot help: by its own design it skips only pieces whose class is
GPU_RO (`RING-PUTBACK-1`, fix item 1, "exactly memclass::leaves' GPU_RO test"). Pieces 3/4
are GPU-writable. So the design's put-back answer is valid for the served ring (P0-2 does not
touch it) and invalid for exactly the pieces the copy route must keep.

The in-region part is also unimplementable as written: the design says guards cannot stay on
a piece inside a committed private region because no views exist there, so a "card copy inside
the host region" has no view/guard to refresh it and no write watch (the design's `make` omits
`MEM_WRITE_WATCH`). A CPU copy at submit would be a copy, which the design says it wants to
avoid; a card-side fill is the live fill that produces step 4.

Smallest fix: strike the in-region hybrid for pieces 3/4. A piece that cannot be served live
stays on the old placeholder shape via 1b (views, guards, write watch), and the copy route it
keeps needs the general title-wins/no-stale-land rule, not `VICTORY_GPU_RO_LEAVES`. If the
route wants a card fill, generalize the skip to "a card copy filled from live title memory,
whatever the class" and pin it with the RING-PUTBACK-1 must-fail. Named must-fail:
`contract_pb12_14_a_title_write_after_a_live_fill_survives_the_landing` (V1, fill, V2, land;
V2 must survive). Label: I_Lim (copy-route scheduling).

### P0-3. The allocation step answers a 32-bit request with an address above 4 GiB

Design text (section 2, step 1): `placering::make`: `VirtualAlloc2(..., address requirements
(1<<32, (1<<37)-1))`. The same design says (0b, PB-14): "the pool is 32-bit graphics below
4 GiB", and the reservation flags it names are 7.

CODE: in this tree `GRAPHICS = 3` and `ADDRESS_32BIT = 4` (`xmem.rs:107,109`), so flags 7 is a
32-bit graphics request; `address_range(7)` returns `(0, u32::MAX)` (`xmem.rs:126-134`). Our
own build's pool is below 4 GiB (POOL-GATE-FIX-1 observed `0x2fb30000+0xae00000` and
`0x3fcf0000`). The design's window starts at 4 GiB. As written, the substitute returns a base
the title did not ask for, outside the 32-bit range, and the design's own PB-14 line ("below
4 GiB") is contradicted by its own step 1. The reference's window (4 GiB to 2^37) is where
this came from; the design imported it without reconciling the 32-bit request.

Concrete sequence: the title's allocator stores the pool base and computes offsets (the ring
globals, chunk bases). If any of that is 32-bit (a pointer field, a 32-bit comparison, a
`VirtualQuery` region check), a base at or above 4 GiB truncates or fails the check. The pool
also stops being the "32-bit graphics reservation" that PB-14 and the lowprivate/L0 machinery
key on.

Smallest fix: `placering::make` takes the title's `address_range(flags)` (intersected with
below 2^37 and 2 MiB alignment, see P2-3), not the reference's fixed window; the gate must
record the captured flags and refuse if they are not the expected shape. Named must-fail:
`contract_mem_07_a_32bit_request_returns_below_4gib` on the substituted reservation, and a
positive control that a non-32-bit request may land above 4 GiB. Label: I_Lim (one argument to
the allocation). If stage 1 shows the reservation was not a 32-bit request, the P0 becomes
moot; the gate must use the captured flags either way.

---

## P1 findings (answer before S2)

### P1-1. A plain release or decommit inside the substituted region is not no-oped; the records are cleared before the host call that fails

Design text (fallbacks): "a real release/decommit is counted (stage 1); if the title depends
on it, keep the region for the process (no-op + count) or release whole + re-reserve".

CODE: the design's split no-op covers only `MEM_PRESERVE_PLACEHOLDER | MEM_COALESCE_PLACEHOLDERS`
(`xmem.rs:2712`, `:2720`). A plain `MEM_RELEASE`/`MEM_DECOMMIT` falls through: `title_memory_freed`,
the write-combined release/decommit and `title_memory_protection_freed` run first
(`xmem.rs:2721-2731`), then the host `VirtualFree` (`:2737`) fails with error 87 while the heap
stands (`inplace.rs:33-36`). So the title sees a failed free (the console would succeed) and the
pool's class/GPU-RO/write-combined records are already gone while the region still stands. PROJECT
open problem 2 records that the title trims and rebuilds spare buffers, so a release during play
is plausible.

Smallest fix: extend the no-op to a plain release/decommit of any range inside a held region
(return success, keep the region, count), or implement the whole-region let-go + release +
re-reserve; never clear the records before a host call that can fail. Named must-fail:
`contract_pb11_14_a_release_inside_a_substituted_region_keeps_the_region_and_its_class` (must
fail today's order). Label: I_Lim.

### P1-2. The VirtualProtect no-op: reachability, a wrong `*old`, an unrecorded class, and an off-switch that is not byte-identical

The design adds a `VirtualProtect` export (`xmem.rs:2744-2764` exports `VirtualFree` only).
Three separate holes:
1. Reachability is U_Lim: the title's exe imports no `VirtualProtect` (WT-M2, string scan; DLLs
   unchecked). Stage 1 counts it. If a DLL calls it on the pool, the no-op is the only path
   (a host protect under the heap returns 87, `inplace.rs:33-36`).
2. `*old` is always `PAGE_READWRITE`. A guest that protects a range read-only, then restores
   the returned `*old`, gets RW where the console gives back RO. A guest that uses protection
   for write detection never faults. That is the no-op danger in its pure form.
3. The pool branch does not call `note_gpu_protection` (the design gives it only to the non-pool
   branch), so a GPU-protection change the title makes is not in the class record; the GPU-RO
   record and the landing decisions stay at the commit's ask.
4. The new export is a behavior change for every caller, including on the off path, unless it
   is installed only under the switch or its non-pool path is exactly the host call with no
   note. The design's "every new path sits behind `wanted`/`holds`" does not cover the export
   itself; MC3 as written would pass while the export is live.

Smallest fix: install the export only when `VICTORY_RING_SUB` is on (off = no export), or make
the non-pool path the plain host call with no note; track the guest's asked protection per
substituted range and return it in `*old`; record the asked GPU protection in the class record;
if a non-RW protect on a substituted range is seen, refuse the substitution (fail-closed) or
take the sign-off. Named must-fail:
`contract_mem_10_14_protect_returns_the_guests_previous_protection`, a positive control that a
non-pool protect still reaches the host, and `mc3_off_installs_no_protect_export`. Label: I_Lim.

### P1-3. 1b's piece commit is the make, but step 3 says no-op it; the map no-op precedes the make it depends on

Design text: 1b says "at the piece commit/map ... replace its placeholder sub-range with ONE
committed host region (`VirtualAlloc2(base=piece, ..., MEM_REPLACE_PLACEHOLDER, ...)`)". Step 3
says "NO-OP THE PER-PIECE COMMIT ... if `placering::holds(base, size)` -> return base ... Add
beside the garlic_holds check (`xmem.rs:203`)". Step 4 says the map is no-oped at the TOP of
`XMemMapPhysicalPages`.

CODE: the piece commit shape (`0x20406000`) hits the placeholder branch at `xmem.rs:166`; with
`MEM_REPLACE_PLACEHOLDER` set it returns at `:172` before line 203 is reached. The map no-op at
the top of `XMemMapPhysicalPages` returns before `lowprivate::make` at `:1648-1652`. So an
implementer following steps 3 and 4 literally never makes the committed region: the piece stays
a placeholder (PAGE_NOACCESS), the map is a no-op, and the first title store faults. The make
the 1b text wants must be inserted before `xmem.rs:168`, at the piece commit.

Smallest fix: give 1b its own step table: at the piece commit, if the ledger says substitutable,
make the committed sub-range (before `:168`) or refuse to the old path; the no-op applies only
to later calls on an already-substituted piece; the `:203` check is for a different call shape.
Named must-fail: `contract_pb17_14_a_store_into_a_substituted_piece_after_its_commit_succeeds`
(with the step-3 no-op applied, it faults). Label: I_Lim.

### P1-4. `CopyPageMappingsX` is not named, and it is the path that aliases pool pages into the tiled heap

CODE: `queue.rs:1312` `copy_page_mappings` maps pages of a pool (`pool + r.start * PAGE`) at the
batches' addresses; the call's own comment says "The title streams textures into pool pages and
maps them into its tiled heap this way (title+0xf2c470...)" (`queue.rs:1310-1315`). The xmem
header says the same: "the title maps a page into its pool and then has the GPU map it into its
tiled heap" (`xmem.rs:1488-1496`). Under the substitution the pool pages are a private committed
region with no section and no view; `map(at, source, len)` has no section backing for the
source, so the page-mapping copy either fails ("a page mapping failed", `queue.rs:1363-1365`) or
maps the wrong backing. The tiled heap then reads bytes different from the pool. The design's
interception list (split, commit, map, scatter, protect, free) does not include this queue call,
and its alias census (`placepool::map_event`) does not count it.

Smallest fix: count `CopyPageMappingsX` whose source or destination lies in the pool in S1; if
nonzero, refuse the substitution for the block (fail-closed to the old shape) or define a
copy-in/redirect for the aliased pool pages. Named must-fail:
`contract_mem_22_14_a_page_mapping_copy_of_a_pool_page_shows_the_pool_bytes` (the destination
must resolve to the pool's bytes, or the block must refuse). Label: U_Lim (rate in our build)
plus I_Lim (granularity).

### P1-5. The map no-op loses content-bearing pages; the in-tree `lowprivate::make` already copies in and refuses aliases

Design text (step 4): "The no-op means no views and no lowprivate runs are created inside the
pool, so the bytes stay the one committed region (zero at commit, then whatever the title
writes)." K5 defers the content question to stage 1 and allows "copy-in on map or refuse".

CODE: `lowprivate::make` already does exactly the safe version: it refuses when any page is
shown elsewhere or repeated (`lowprivate.rs:385-395`), makes the committed run by
`MEM_REPLACE_PLACEHOLDER` (`:417-428`), then copies the pages in (`:435-441`). The design's
no-op version leaves zeros. Concrete sequence: DirectStorage or an earlier mapping fills a
page; the title maps it into the pool and reads it there (MEM-A16: it may rely on its own
bytes); the pool shows zeros; the card reads zeros.

Smallest fix: copy in at map time as `lowprivate::make` does (a one-time copy per mapping, not
per frame), or refuse the block when a source page carries nonzero bytes read before rewrite.
Named must-fail: `contract_mem_14_14_a_map_shows_the_pages_it_maps` (fill the page, map it,
read it through the pool). Label: I_Lim.

### P1-6. The epoch admission is retrospective, and the observer cannot see a write to a chunk the title still holds

Design text: "The live arm requires CONFIRMED hazardous reuse = 0 and source-read-after-done =
0, WITH coverage ... OR a measured run-ahead bound (hold, sign-off)." PB-18 is explicit: admission
of (c) is prospective; "an observation that a chunk was not reused after the submission finished
is evidence for design, never a licence to submit; detecting corruption is not preventing it."
A measured run-ahead bound is a measurement, not a mechanism; the preventing options are the
honest done signal (the settle cure / the GX-A21-as-written origin hold) or a per-chunk hold.

The observer also cannot see the second half of PB-18(c)(2): a write to a chunk the title still
holds is not a take or a give-back. The ten hooked paths are allocator-level events; a title
write through a chunk's user (the reference names three users of the chunk pool,
`RING-ROUTE-REFERENCE-1` section 5 item 3) is not among them. The reference's own book misses
11-19 percent of the ring's written pages at its best (the mirror check; the reference extraction
section 11), which is exactly "zero observed is not zero". The design's "the reference line
covers ~99.9 percent" is withdrawn by the design's own source (see P2-1).

Smallest fix: the live arm requires a preventing mechanism (the honest-done cure or the
GX-A21 origin hold) before it is enabled; the count/canary only validate it. Add the remaining
chunk users to the writer set or prove they do not write, and say plainly that coverage is
measured, not proven. Named must-fail: `contract_pb18_20_an_early_origin_tick_makes_the_live_arm_refuse`
(not merely count). Label: U_Lim (the mechanism's completeness) plus I_Lim (the hold).

### P1-7. DirectStorage by page number does not land in the substituted pool

Design text (0c, PB-13 floor): "any DirectStorage/DMA-written pool page" needs "(a) the
SUBSTITUTION live host serve". That is true only if the storage destination is the pool's
virtual address. WT-A22: a destination may be given as physical page numbers plus an offset;
the title's pool pattern is "allocate pages, map them into the pool, write by page". Under the
substitution the pages are still the section pages; the pool is a different committed region,
so a page-number write lands in a section no address shows and the pool keeps zeros.

Smallest fix: count in S1 whether DirectStorage destinations over pool pages are virtual pool
addresses or page numbers; for page numbers, copy the page into the pool at completion or
refuse the block. Named must-fail: `contract_wt_22_14_a_page_number_storage_write_is_visible_at_the_pool_address`.
Label: U_Lim (which form the title uses) plus I_Lim (copy-in).

### P1-8. The fallback's re-reserve can fail or race, and the book does not retain what the re-map needs

Design text: "release the piece's host sub-region (MEM_RELEASE), re-reserve its placeholder
sub-range (MEM_RESERVE_PLACEHOLDER at the same base), re-map views+guards". Between the release
and the reserve the range is free; our own allocator or a title call can take it, and a failed
re-reserve leaves the guest's piece address gone (the next map/view there fails). The re-map
also needs the map's `Slice`s and protection; `XMemFreePhysicalPages` drops the page-table entry
(`xmem.rs:1139-1150`), so a piece whose pages the title freed cannot be re-mapped from the
current tables. The design's census counts events but does not say the book retains the slices.

Smallest fix: serialize the release/re-reserve under PHYSICAL and the allocator switches (the
prior refute's fix); retain the last map's `Slice`s, protection and class per substituted piece
in the placering book, and count a free of them; on a failed re-reserve, fail loudly and do not
hand the guest a broken address. Label: I_Lim.

### P1-9. The per-part disposition contradicts the gate

The table calls pieces 0/1/2 SUBSTITUTABLE ("graduates WITHOUT a book"), while the text gates
the live arm on S1's RelevantDone, alias and content answers. Until S1, the honest state is
UNKNOWN for every piece. This matters because the alias rate includes P1-4's
`CopyPageMappingsX` path and the prior substrate run had only one alias sample. Fix: mark all
pieces UNKNOWN until S1; a piece becomes SUBSTITUTABLE only when its alias/content/epoch
answers are in and the preventing mechanism is in. Label: U_Lim.

### P1-10. The whole-block end-state has no per-region fallback, which MC11 forbids

Design text: "The whole-block substitution has no per-piece fallback within it (one region)".
MC11's must-fail is "a global fallback that re-guards the whole pool when one piece refuses".
The end-state is exactly the whole pool as one region: a runtime alias, content map or
hazardous reuse can only be answered by keeping the region (incoherent) or releasing the whole
(it loses everything). Pick one: keep 1b (per-piece) as the only shipped shape, or define the
whole-block as pre-admission only (S1 shows zero aliases/content maps across the whole
session, which is U_Lim), and say the whole-block has no REGRESSED state. Label: I_Lim.

### P1-11. The per-piece start with the ring is inert for the registered buffer, which forces pieces 3/4 into the placement

CODE: `lookup_with` asks `placed_for(key.0, len)` for the WHOLE registered buffer
(`shadow.rs:10535-10548`), and `placed_for` refuses unless `start + len <= placement.end()`
(`placeonion.rs:398-400`). The registered buffer is `0xae00000` at pool `+0xb00000`,
i.e. ring + piece 3 + piece 4 (`0xb00000 + 0xae00000 = 0xb900000`). A placement of the ring
alone (27 MiB at `0xb00000`, end `0x2600000`) cannot serve that key; the buffer falls to the
copy path and the ring's card read does not change. The same holds for ring + piece 3 (end
`0x5500000`); the key needs piece 4 too.

Consequence: inside the pool, the smallest live unit is the registered buffer (ring + pieces
3 and 4), not the ring. There is no per-region chip-away for the registered buffer: either the
whole 174 MiB range is substituted (and pieces 3/4 are served live, with the bus cost and the
coherence questions) or the registered buffer stays on the copy path (and the ring does not
gain the direct read). Pieces 0/1 (outside the registered buffer) can be separate. This
contradicts S2's "starting with the RING (piece 2)" and the user's region-by-region hope for
the pool; it also means P0-2's GPU-writable pieces cannot be deferred while the ring is served.
The whole-block substitution (0xb900000) does cover the key, which is why the end-state works
and the per-piece start does not. Fix: state the registered buffer as the minimum live unit;
S2 either substitutes the whole registered range or ships count-only; the per-piece plan is
available only for pieces 0/1 until the registered buffer is taken whole. Label: I_Lim (the
registration granularity, not a wall). Named must-fail:
`contract_mc4_14_the_registered_buffer_resolves_placed_only_when_the_placement_covers_it`
(a ring-only placement must serve nothing; a ring+3+4 placement must serve at bias `0xb00000`).

### P1-12. The scatter gate must be per address, not one `holds(base, n*PAGE)`

`XMemMapPhysicalPagesScatter` takes n addresses, not a contiguous base (`xmem.rs:1744`). A
single span check either misses pool pages that are not first or no-ops non-pool pages. The
reference filters pool pages out per entry and returns success when all were pool pages
(`RING-ROUTE-REFERENCE-1` section 2 item 4). Concrete sequence: a scatter maps one page into a
pool address and one into a tiled-heap address; a whole-call no-op leaves the second unmapped.
Fix: filter per address as the reference does; count mixed calls. Label: I_Lim.

---

## P2 findings (notes)

- P2-1. The "~99.9 percent of guard faults" and "~60 percent of the rest" figures are
  withdrawn by the design's own sources: the reference package does not record them
  (`RING-ROUTE-REFERENCE-1` section 11), and `ZEROCOPY-COMPARE-1` corrected them. The package
  facts are: the ring is 84-85 percent of all guard faults; the book misses 4.8-6.6 percent at
  best, about 8 percent at lag 6, 11-19 percent of written pages for the mirror. The design's
  coverage bar should quote those, not the withdrawn numbers (it strengthens P1-6).
- P2-2. MEM-A17 "cached where WC asked" may be contract-correct, not SILENT: cache mode is
  fixed at reserve (MEM-A8), so if the reservation did not ask WC, cached is the console's
  answer and the SILENT label should go. S1 should read the reservation's protect (the
  `note_protection` line, `xmem.rs:311-326`) and decide. The 1.7x card cost remains real.
- P2-3. Placeholders are 2 MiB-aligned (MEM-A5); `open_at` checks 64 KiB only
  (`placeonion.rs:328`). If the guest's reservation was a placeholder, the make should request
  2 MiB alignment; a title that checks the base alignment would otherwise see a difference.
- P2-4. `XMemVirtualQuery` on the pool changes from per-piece (console) to one committed RW
  region (host). MEM-A11 is a GUARANTEE (diagnostic) and our answer is already a constant
  (`xmem.rs:342`); the substitution changes it further. Count queries on the pool in S1 and
  accept it as the MEM-A33 silence, or answer from the book.
- P2-5. The design says pieces 0+1 "may not be read through `placed_for` at all (outside the
  0xae00000 key)". `placed_for` serves any start within the placement
  (`placeonion.rs:386-409`), including a registered buffer or window in pieces 0/1. The census
  should say whether the title binds them; the statement is about the registration, not the
  lookup.
- P2-6. The canary bullet (section 1, PB-18) says the 070512 FAIL happened "WITH the put-back
  landing active", which reads as if the put-back caused it. `RING-PUTBACK-1` and
  `PB23-TITLE-SYNC-1` say the FAIL is the epoch hazard (title reuse), a different mechanism
  from the put-back. Section 3 says this correctly; fix the bullet so nobody expects the
  canary to pass once the put-back is gone.
- P2-7. `VICTORY_LOW_PRIVATE_WATCH` and `VICTORY_RING_SUB` can collide in 1b: `lowprivate::reserved`
  notes the same 32-bit reservation (`lowprivate.rs:74-94`), and `lowprivate::inside` would be
  true; the piece make and the lowprivate make would fight for the same sub-ranges. Make the two
  switches mutually exclusive by construction and count the refusal.
- P2-8. The early return at step 1 must reproduce the notes the old path makes: `title_memory_protection`
  (class), `title_memory_write_combined` for the raw WC bit, `allocclass::note`, and the
  `title_memory_allocated`/whole-region note (`xmem.rs:254-302`). The design says "note
  protection/region note"; an implementer who skips the class record loses `range_is_gpu_readonly`
  for the served buffer.
- P2-9. The fallback cost uses the L0 let-go wait (up to about 5 s, `shadow.rs:1771`) and the
  title-store wait in `came_back` (cap about 1 s, `watch.rs:6799-6818`), not the 2-3 ms copy
  bound. State both in the cost table.

---

## Answers to the seven attack questions

1. **The no-ops are the danger.** The guest's later behavior can depend on each: a protect for
   write detection (P1-2), a map for aliasing/content (P1-4/P1-5), a free for address reuse
   (P1-1), a query for state (P2-4). The protect no-op is reachable only if the export is added
   and a caller uses it (U_Lim; the exe imports none, DLLs unchecked); when it is, `*old` is
   wrong and the class is not recorded. The split no-op is reachable and necessary (error 87);
   the plain free is the one not covered.
2. **Fenced reuse.** The route survives only with a preventing mechanism in. Concrete
   interleaving: frame N writes V1 to chunk C and executes L; our origin/flip tick returns
   while L is queued (`throttle.rs:606`, default level 0); the title takes C for frame N+1,
   writes V2, executes L2; the card runs L and reads V2. The canary detects it only with the
   pause/reuse; at runtime the book counts a take/give-back, not a write to a still-held chunk,
   so it can report zero (P1-6). The reference's fenced-reuse claim is a code comment, not a
   must-fail test, and its direct-read picture check is not recorded (U_Lim).
3. **SILENT edges.** GX-A31/CP-A17: the count measures run-ahead depth and the ladder, not
   whether a specific chunk's reuse is console-legal; the ladder needs the coverage P1-6
   questions. MEM-A17: the title-visible change is card read timing (1.7x per draw) and any
   query; the design's count is the card meter, not a title-visible observation, and the
   deviation may be contract-correct (P2-2). Frame pacing: the design says sign-off; the count
   is the run-ahead depth, not "was this reuse legal on the console".
4. **Pieces 3/4.** On this host the one committed copy is coherent for card reads and CPU reads
   (DMA snoops on x86; the reference measured shaders writing the ring and the title reading it),
   so the coherency problem is not two homes; the problems are the bus write cost and, if a
   card copy is kept, the put-back (P0-2). "Refuse live, copy route with declared landings" is
   hand-waved: PB-13's declared landings are about the CPU dirty bit, not the lost write; the
   both-writers piece needs the title-wins/no-stale-land rule. A landing on a substituted piece
   has no card copy to land from, so the phrase is undefined; if a copy is kept, P0-2 applies.
5. **Put-back.** For a placed shadow the removal is real: `Shadow::placed` has `card = None`
   (`shadow.rs:6204`, `:6282`), and every copy/land/compare path returns early on `place`
   (`:6315`, `:6704`, `:6915`, `:7035`, `:7123`, `:7718`, `:7793`, `:8355`); `land_card` and
   `card_merge_relay` return 0 on `card` None (`:8984`, `:8810`); `lookup_with` consults
   `placed_for` before L0 and the copy (`:10548`), and the window path does too (`:11102`). No
   fetch/land path remains for a placed range, provided the shadow is placed from its first
   lookup (P1-7-adjacent: a copy made before the placement is never replaced; low risk because
   the first buffer registration needs the device, but the window is real and should be counted).
   The remaining land path is the refused-live piece on a card fill (P0-2).
6. **1b.** The release/re-reserve loses the piece's bytes (P0-1) and can race the address
   (P1-8); the address is the same base if the re-reserve succeeds. OP-6 is not quietly
   assumed for a piece made by `MEM_REPLACE_PLACEHOLDER`: `lowprivate::back` proves a committed
   run can go back to a placeholder with `MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER` after the
   heap is let go (`lowprivate.rs:304`). The design's K6 "never a per-piece PRESERVE" is wrong;
   its bare release + re-reserve is the wrong, lossy version of a mechanism already in tree.
7. **Aliases and views.** `placed_for` serves any address inside the placement, so the pool
   reads consistently through any registered buffer or window there; a second view at another
   address (a section view, or the tiled heap through `CopyPageMappingsX`) is a different home
   (MEM-A16). The census can see title views through `SHOWN` (the prior refute's check), but it
   does not see the page-mapping copy path (P1-4). The content-map no-op leaves the pool's
   bytes, not the mapped pages; without a copy-in it is stale (P1-5).

---

## What I tried and COULD NOT break

- The one-allocation heap and PB-6: `private_whole` requires one committed private RW region
  (`inplace.rs:737-747`) and the substitute is one; a two-allocation span still refuses.
- The placed serve's exclusion of copy/fetch/land: code-verified as in question 5; the put-back
  is removed by construction for a placed ring. The design's put-back claim for the ring holds.
- The need for the split and protect no-ops: a host `VirtualFree`/`VirtualProtect` on the pages
  under a standing heap returns error 87 (`inplace.rs:13-36`); the split is a placeholder op
  (`xmem.rs:166-172`).
- The ring's GPU-RO record surviving the split no-op: the early return does not call
  `title_memory_freed`, so the class record stands (PB-17).
- The 2^37 upper bound and PC memory (not card memory) as the home: needed by the by-address
  shader reach and the measured 814 ms CPU read of card memory.
- The alias one-home check for title views: `SHOWN` records every view, long views included; the
  `MANY_VIEWS` cut is in the guards' book, not `SHOWN`.
- The fence/label honesty: values are told only after the card ran the flight
  (`PB23-TITLE-SYNC-1`, a = no early done). The hazard is the frame events (b), which the
  design names.
- The GPU-RO class logic and `range_is_gpu_readonly` (`shadow.rs:1687`, `:1704`) as the gate for
  the served ring.

## Limitations, labelled

- I_Lim: the fallback must copy out before release (P0-1); the release/re-reserve ordering and
  the address race (P1-8); the copy route's stale-land rule for GPU-writable pieces (P0-2); the
  protect hook's old-protection and class bookkeeping (P1-2); the 32-bit window (P0-3); the
  scatter per-address filter (P1-11).
- U_Lim: the actual reservation shape and flags; the alias/content/`CopyPageMappingsX` rates;
  the pieces 3/4 access frequency; whether DirectStorage writes by address or page number; the
  run-ahead depth and the RelevantDone signal; whether a DLL calls VirtualProtect. S1 decides
  each.
- H_Lim, kept honestly: a heap span must lie in one allocation (PB-6, MEASURED); GPU DMA writes
  bypass the CPU dirty bit (PB-13, MEASURED); a heap on pages forbids decommit/release/protect
  (error 87, MEASURED); CPU reads of card memory crawl. The design handles all four; none is
  the issue here.

## Handback

Note: `RING-ROUTE-REFUTE-A-1.md` (this file). No code, no build, no run, no network write, no
edit to any worktree. Verdict: BUILD THE COUNT ONLY. S1 is safe; S2/S3 blocked on P0-1, P0-2
and P0-3, then the P1 list. The ring's own put-back removal is sound; the data-loss risk is in
the fallback, the refused-live pieces, and the address window.