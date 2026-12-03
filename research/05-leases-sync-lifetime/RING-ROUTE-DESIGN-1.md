# RING-ROUTE-DESIGN-1: the direct-read ring route (OP-9), one committed substitution

## REVISION 2 (answers refutes A and B; design only)

Design only. No code, no cargo, no game, no subagents, no network writes, no worktree edits.
Author: design reviser (OP-9), 2026-12-02. Revision 1 was refuted by two independent lenses
(RING-ROUTE-REFUTE-A-1, contract/data loss; RING-ROUTE-REFUTE-B-1, cost/evidence/can-the-tests-fail).
Both returned BUILD THE COUNT ONLY, with S2/S3 as written DO NOT BUILD. This revision answers
EVERY P0 and P1 from BOTH refutes in the text with a named FAILING test and a must-pass counterpart
(section 12), corrects the design body in place, and consumes the co-owned ledger states. Per
CONDUCTOR step 4 a second refute follows on this changed design before any build.

Route chosen by the user (ZEROCOPY-COMPARE-1, board 23:2x): the ring block in PC memory the card
reads DIRECTLY, not a card-side copy of dirty runs. Re-implemented behind our own switch, ideas-only
from the reference line, never copied or merged.

Kit: GDKX 10.0.26100.9661 (own words; no kit text reproduced). Contracts: W `docs/contracts/`
(MEM, WT, CP, GX, LD; A-numbered, kit-cited) and repo `docs/contracts/zero-copy.md` (PB-1..22).
Code baseline read-only: `build-l5-pb14` at 8c2ad1e (base 9207eb3; the PB-14 L5 commit moves only
the L0 span predicate). Every file:line below was re-verified in that worktree, not in a graph
snapshot. The pool census `placepool.rs` is NOT in `build-l5-pb14`; it lives in `build-ringbook`
(POOL-GATE-FIX-1, 182f46ffe). `VICTORY_GPU_RO_LEAVES` (32b6f0f8f) is on `max/substrate-wire`, NOT
in this baseline. S1 names the integration (section 6).

THE PRIZE, RESTATED HONESTLY (B P2-1, B P1-1): THEIRS 35 -> ~25 ms (rdma1/rdma2 vs rbase1) is at the
BEACH on the reference line, and their ~10 ms included pieces 3/4 served live UNBOOKED and UNPROVEN.
It is NOT ours and does not transfer by assertion. OUR prize is bounded by S1's measured pool share
of asking + guard + compare, minus the live bus-read cost. OUR asking is a few ms (refute B quotes
~2.0-2.2 ms median of a 4.1-4.8 ms submit wait; the board's submitting-thread medians read ~3.1-3.4 ms,
WORKBOARD 04:49 PERF and 20:05 MOD10), NOT THEIRS ~4.5 ms; the asking-batch A/B came out within noise
or about -0.5 ms at best (WORKBOARD 19:19). The POOL's share is unmeasured until S1. Do not promise
10 ms at shop. A pre-registered ms bar gates S2 (section 6, B P1-1).

Sources used before reading files by hand (holy-grail rule, per source):
- graphify-notes: topic query (direct-read ring, substitution, ledger BOOK-LIVE, graduation
  granularity, registered buffer, epoch witness). Hit RINGBOOK-1, RING-POOL-HOST-DESIGN-1,
  EPOCH-COUNT-REVIEW-2, the ringbook/ringhook nodes. Used to confirm the prior designs and that
  nothing newer overrides this brief; the load-bearing documents were then read directly.
- graphify-code: NOT re-walked for line numbers. The kept graph indexes another worktree
  (src-batch11/src-current), not build-l5-pb14; the brief requires verifying every citation in
  build-l5-pb14, so direct Read/Grep of that worktree was the grounded route (the same choice both
  refuters and RING-ROUTE-REFERENCE-1 recorded). Every line below was read there.
- graphify-kit: NOT re-walked. Every rule used here is already kit-cited in own words with rule ids
  in `docs/contracts/` (MEM, WT, CP, GX, LD) and `zero-copy.md` (PB-1..22), which were read in full.
  No kit text is reproduced; the kit's statements enter only via those paraphrased rows.
- Exa: NOT used. Every fact this revision rests on is local: our code, the kit-cited contracts, and
  the reference package's MEASURED runs. The driver behaviours it needs (a heap opened on host memory
  is cache-coherent with card reads over the bus; protect/release/decommit refuse under a STANDING
  heap, error 87; the by-address shader directory reads zeros above 2^37) are already MEASURED in
  inplace.rs's doc and the reference's runs. No web fact was needed; no network writes were made.
- Board tail + grep (RING-ROUTE/RING_SUB/RINGROUTE lines 2835-2854), MAX-MORNING.md,
  ZEROCOPY-COMPARE-1 (+ its correction), RING-ROUTE-REFERENCE-1, INSTRUCTION-BOOK-DESIGN-1 and
  INSTRUCTION-BOOK-REFUTE-1 (the co-owned ledger), RING-PUTBACK-1, PB23-TITLE-SYNC-1.

Labels: KIT (console guarantee via the contract files), MEASURED (our run/canary), CODE (this tree),
THEIRS (reference package, unverified here), GUESS (estimate). Every limitation is H_Lim / I_Lim /
U_Lim per the hard rule; default I_Lim/U_Lim, never impossibility. PER THE CONDUCTOR'S RULE FOR THIS
REVISION, PB-13 IS THE ONLY H_Lim THIS DESIGN DECLARES; the former H_Lim register entries (error 87,
PB-6 one-allocation, the 2^37 directory reach) are re-labelled I_Lim with their measured evidence and
their in-tree workaround (section 10), and the ~40 MB/s CPU read of card memory is kept as a MEASURED
PCIe cost fact the route AVOIDS by construction (PC memory), not a limitation this route meets. No em
dashes. No kit text, no personal handles, no local user paths (repo-relative code paths, W-relative
docs, worktree identifiers only; game/console names allowed).

## 0. The problem and the route, restated from the code

THEIRS (memory-at-the-source.md 636-663, rpool1) + CODE: the title builds its upload pool once at
start, in one function:
1. `XMemVirtualAlloc(0, 0xb900000, 0x42000, 7)` at title+0x1e8649f reserves a 185 MiB PLACEHOLDER.
   (The placeholder construction site is title+0x1e86440; the reservation call site is 0x1e8649f.
   Both RVAs name the same block; the book lists both.) Flags 7 = GRAPHICS(3) | ADDRESS_32BIT(4)
   (CODE xmem.rs:107,109), a 32-BIT graphics request: `address_range(7)` returns `(0, u32::MAX)`
   (xmem.rs:126-135). This is load-bearing for the corrected window (section 2 step 1, A P0-3).
2. `VirtualFree(.., 0x8002)` (MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER) at title+0x1e864cd splits it
   into FIVE pieces.
3. Each piece is committed: `XMemVirtualAlloc(piece, size, 0x20406000, 0x27, attributes)`. The kind
   0x20406000 = PAGES_64K | MEM_RESERVE | MEM_REPLACE_PLACEHOLDER, NO MEM_COMMIT, so it hits the
   placeholder branch (xmem.rs:166) and returns base at :172 BEFORE the garlic check at :200-210.
4. Each piece is filled: `XMemAllocatePhysicalPages` + `XMemMapPhysicalPages`.
5. A device call at title+0x1e8684c (vtable +0x428) registers the ring + pieces 3 and 4 as ONE range
   of 0xae00000 (174 MiB) starting at the ring's start (pool+0xb00000). That is the buffer our
   shadow/traffic sees (POOL-GATE-FIX-1 MEASURED 0x2fb30000+0xae00000; board 18:1x 0x3fcf0000, both
   BELOW 4 GiB).

Piece layout (THEIRS rpool1): pieces 0+1 [0, 0xb00000) 11 MiB cached/WC; piece 2 the RING
[0xb00000, 0x2600000) 27 MiB WC attributes 0x8404; piece 3 [0x2600000, 0x5500000) 47 MiB WC 0x2404;
piece 4 [0x5500000, 0xb900000) 100 MiB cached 0x2004. The ring globals: RING_START 0x75df138,
RING_LEN 0x75df1d0, CHUNK_SIZE 0x75df1cc (CODE ringhook.rs:35-37). The registered 0xae00000 buffer =
ring + piece3 + piece4 (0x1b00000 + 0x2f00000 + 0x6400000 = 0xae00000; pool+0xb00000 + 0xae00000 =
pool+0xb900000). This arithmetic is KEPT (both refuters could not break it).

CODE (our substrate, the G-5 block): `title_memory_onion` is called only on a fresh COMMITTED
allocation (xmem.rs:274-276, `base.is_null() && asked_kind & MEM_COMMIT != 0`). The pool reservation
is a PLACEHOLDER (xmem.rs:166, no MEM_COMMIT), so onion is never called for it; the pieces are
commits at a fixed base (base != null), so onion is never called for them either. The ring gate
(`ring_wanted`, placeonion.rs:110-112) also gates on length 0xae00000 (the REGISTERED buffer length),
which never equals the 0xb900000 RESERVATION length. And the bytes are not one allocation: each
`XMemMapPhysicalPages` makes views or one write-watched private run per call (xmem.rs:1648-1675,
lowprivate::make), so `private_whole` fails for the whole and `OpenExistingHeapFromAddress` refuses
a span crossing two allocations (PB-6, MEASURED). L0 falls back to one heap on the largest GPU-RO
run (the 27 MiB ring, whole=false). Hence the ring-host gate never fires (board 18:2x, I_Lim).

THE ROUTE (OP-9, THEIRS demonstrated, not in our build): never let the five pieces exist. Answer the
reservation with ONE allocation of ours: committed whole, BELOW 4 GiB for the 32-bit request (and so
below 2^37), opened as ONE card heap. Turn the guest's own operations on that block into NO-OPS: the
split, its VirtualProtect, and mapping physical pages into it. The card then reads the ring where the
CPU wrote it. Nothing copied, nothing asked of the write watch, nothing guarded. This is the console's
own model restored for the pool: CP-A14 (KIT) says the CPU and GPU share one address space and one
copy of graphics memory, nothing refreshes or copies back; every copy of ours is a layer artefact.

## 0b. EVERY part of the pool, the CORRECTED per-part table, and the honest graduation granularity

The piece layout is THEIRS (memory-at-the-source.md 651-663, rpool1); the class of each is computed by
OUR `memclass::of_protection` (memclass.rs:87-105: RW bits 0x2000|0x10000; RO bits 0x1000|0x4000|0x8000;
0x400 = WC, 0x20000 = coherent, 0x40000/0x200 = uncached). Creation/classification sites are OURS
(build-l5-pb14 unless noted), all re-verified:
- The 185 MiB RESERVATION: `XMemVirtualAlloc` xmem.rs:137, placeholder branch :166-179, host
  VirtualAlloc2 :216. Classified: note_protection :260/:311-326, title_memory_protection :269,
  allocclass::note :291-302. Census: placepool::reservation / reservation_candidate (build-ringbook
  placepool.rs:312/344).
- The FIVE-PIECE SPLIT: `title_virtual_free` xmem.rs:2698, the PRESERVE/COALESCE no-op :2712-2713,
  the plain release/decommit record-clearing :2721-2731, host VirtualFree :2737. Census:
  placepool::piece_split (build-ringbook placepool.rs:436-468), the Piece record built at :457-465
  (off, len, protect, class, allow_uav = protect & GPU_WRITE, gpu_ro = class == GPU_RO).
- The PER-PIECE COMMIT: the MEM_REPLACE_PLACEHOLDER branch xmem.rs:166-172 (title_memory_protection
  :171 notes the asked attrs; returns base :172). Bookkeeping only in our tree.
- The MAP FILL: xmem.rs:1040 (allocate), :1586 (map), lowprivate::make :1648-1652 (one write-watched
  private run per call, with copy-in at lowprivate.rs:435-441) or map views :1671. Census:
  placepool::map_event (build-ringbook placepool.rs:489).
- The REGISTERED GPU BUFFER (0xae00000 at pool+0xb00000): title_memory_allocated xmem.rs:255; the GPU
  buffer key resolved in shadow.rs lookup_with :10536, `len = entry.end - key.0` :10544, served by
  placed_for :10548. Pieces 0+1 are OUTSIDE this registered buffer.
- The GPU-RO RECORD: range_is_gpu_readonly shadow.rs:1687, buffer_has_gpu_ro :1704.

CORRECTED PER-PART TABLE (A P1-9: every piece is UNKNOWN until S1; a piece becomes SUBSTITUTABLE only
when its alias/content/epoch answers are in AND the preventing mechanism is in AND, for a GPU-writable
piece, the bus-cost probe admits it. The old table's unconditional SUBSTITUTABLE is WITHDRAWN):

| Part | Offset / len | Attrs -> OUR class | In registered 0xae00000? | CPU reads it? | GPU writes it? | Live-serve disposition (S1 gates) | Fallback unit | Book needed? |
|---|---|---|---|---|---|---|---|---|
| Reservation whole | 0 / 0xb900000 (185 MiB) | placeholder kind 0x42000, flags 7 (32-bit) | n/a | n/a | n/a | UNKNOWN; end-state single region iff every piece admitted | whole block | no (shape only) |
| Pieces 0+1 | 0 / 0xb00000 (11 MiB) | 0x1004 -> GPU_RO cached; 0x1404 -> GPU_RO WC | NO | piece0 cached: YES | NO (GPU_RO) | UNKNOWN until census maps their readers/writers and whether the title binds them (P2-5); separate live unit | pieces 0/1 region | no (epoch observer only) |
| Piece 2 RING | 0xb00000 / 0x1b00000 (27 MiB) | 0x8404 -> GPU_RO (WC asked) | YES | YES (descriptor translation, THEIRS rring7) | NO (GPU_RO) | UNKNOWN; NOT a live unit alone (B P0-1): live only inside the registered-buffer placement | registered buffer | no (epoch observer only) |
| Piece 3 | 0x2600000 / 0x2f00000 (47 MiB) | 0x2404 -> WC (GPU-writable) | YES | WC: CPU does not read | YES | UNKNOWN, default REFUSED for live until the GPU-side bus probe admits it (B P1-5); inside the registered-buffer unit | registered buffer | no if live; copy route + title-wins merge if refused (PB-13, not book alone) |
| Piece 4 | 0x5500000 / 0x6400000 (100 MiB) | 0x2004 -> NONCOHERENT (cached, GPU-writable) | YES | cached: YES | YES | UNKNOWN, default REFUSED for live until the bus probe; the largest bus-cost risk | registered buffer | as piece 3 |

THE HONEST GRADUATION GRANULARITY (B P0-1, A P1-11; both refuters confirmed independently, KEPT as a
correction not a wall): through the EXISTING placed serve, the smallest LIVE unit inside the pool is
the REGISTERED BUFFER (ring + pieces 3/4, 174 MiB), NOT the ring. CODE: `lookup_with` asks
`placed_for(key.0, len)` with `len = entry.end - key.0` for the WHOLE registered buffer
(shadow.rs:10544-10548), and `placed_for` refuses unless `start + len <= placement.end()`
(placeonion.rs:398-400). A ring-only placement (end pool+0x2600000) cannot serve the key (start
pool+0xb00000, len 0xae00000, end pool+0xb900000); the buffer falls to the copy path and the ring's
card read does not change. Therefore:
- Pieces 0/1 (outside the registered buffer) may be substituted as their own region(s); placed_for
  serves any start within a placement (placeonion.rs:386-409), including a window there (P2-5). The
  census says whether the title binds them.
- The registered buffer (ring+3+4) is ONE live unit: either all three are served live (one host region
  covering the whole key) or the buffer stays on the copy path and the ring does NOT gain the direct
  read. Pieces 3/4 CANNOT be deferred inside a substituted registered buffer (the no-ops leave no
  views and no guards there), and a card-copy hybrid inside it is STRUCK (A P0-2, section 2).
- The whole-block substitution (0xb900000) covers the key AND pieces 0/1; it is the end-state single
  region once every piece is admitted.
- The user's region-by-region chip-away INSIDE the registered buffer is NOT achievable through the
  existing serve. Finer granularity (the ring live while 3/4 copied) requires a NEW per-range serve
  (a lookup keyed by the run's range, not the buffer key), a real code change with its own correctness
  burden, NAMED and DESCOPED to S3 research (section 6, I_Lim, not a wall).
- The ledger regions for the pool are therefore {pieces 0/1} and {registered buffer}, or the whole
  {reservation} at the end-state. MC11's "per-region, never global" is at THIS granularity (section 7).

WHAT REFUSES THE SUBSTITUTION ITSELF (whole block, fail-closed to the old placeholder path): not the
gated site/length/shape; host commit/open refused; the region lands outside address_range(flags) or
>= 2^37; over budget; any piece aliased / unmapped / remapped with content / a content-bearing map
(MC8/MC10); a CopyPageMappingsX pool hit (A P1-4); a DirectStorage page-number write into pool pages
(A P1-7); a release/decommit the title depends on; OR the writer coverage / epoch preventing mechanism
unproven. The substitution is all-or-nothing for the ONE live unit (the registered buffer or the whole
reservation): guards cannot stay on a piece inside a committed private region (no views exist there).

The 174 MiB vs 185 MiB distinction (U_Lim, S1 resolves): the RESERVATION is 0xb900000 (185 MiB); the
REGISTERED GPU buffer is 0xae00000 (174 MiB). POOL-GATE-FIX-1 observed 0xae00000; the reference rpool1
observed the 0xb900000 reservation. The gate matches the CAPTURED reservation shape (S1), expecting
0xb900000 at 1e8649f; the old PLACE_RING_LEN=ae00000 gate matched the wrong length.

## 0c. END-STATE: per-region dispositions, the CO-OWNED learning ledger, PB-13 floor, honest bound

TARGET (user): do this for EVERY part so the submit-thread guarding can eventually be removed entirely;
best case the submit thread is nearly idle. The plan is INCREMENTAL: keep guarding and watching the
parts not yet learned, chip away region by region. This route COEXISTS with the instruction-book route
through the CO-OWNED region-level learning ledger (INSTRUCTION-BOOK-DESIGN-1 revision 2, written in
parallel). This design CONSUMES the ledger's authoritative states; it does NOT invent a parallel set.

THE CO-OWNED LEDGER STATES (consumed verbatim; INSTRUCTION-BOOK-REFUTE-1 A-P1-3 adds BOOK-LIVE, the
safer intermediate the existing ringbook already implements, ringbook.rs:8-13):
- UNLEARNED: guards and watch stay, exactly as today. The default for every region.
- BOOK-LIVE: guards ARMED, the book REPLACES asking for a refresh wholly inside one booked chunk with
  no miss; a miss falls back to asking (the safety net). "Nothing owned by the book is unguarded"
  (ringbook.rs:13). This is the practical, cheaper graduation for a region that STAYS on the copy
  route: the asking prize is captured, the guard cost remains, the guard fault is the net. ALREADY
  IMPLEMENTED (Mode::Live, ringbook.rs:564-598).
- SHADOW: book and guards run side by side; disagreements counted both ways; an independent byte-canary
  runs alongside. Nothing functional changes.
- LEARNED: coverage proven to the ledger's bar; guards removed FOR THAT REGION ONLY. Two DISTINCT
  graduation paths, never conflated: by=Book (the book is the dirty-set source, copy route) OR
  by=Substitution (the region is served live, no book, no guards, no asking). The ledger records which.
- REGRESSED: a disagreement or missed writer observed; guards AUTOMATICALLY restored for that region;
  counted. For a SUBSTITUTED region the recovery is the COPY-OUT fallback (section 2, A P0-1), not a
  bare release. A region can re-enter SHADOW after a fix.
- LEARNED is NOT config-settable (the ledger's A-P0-3 fix): the launch registry and inspector accept
  only UNLEARNED/SHADOW/REGRESSED; LEARNED is reachable only by the runtime graduation gate. A
  substitution graduation likewise requires the runtime gate (epoch + coverage + bus probe), never a
  config edit. This route reports GRADUATED-BY-SUBSTITUTION (a LEARNED transition, by=Substitution).

THIS ROUTE'S LEDGER INTERFACE:
- Region id schema = placepool::piece_split's Piece record (build-ringbook placepool.rs:457-465):
  (reservation base, piece offset, len, protect, class, allow_uav, gpu_ro). The registered-buffer
  region id is the reservation base + offset 0xb00000 + len 0xae00000; the pieces-0/1 region id is
  offset 0 + len 0xb00000. The ledger keys on these; the book and this route share them.
- This route CONSUMES the per-region state to decide whether to substitute: only an admitted
  SUBSTITUTABLE unit is substituted; a REFUSED/UNKNOWN unit stays UNLEARNED (old shape) or BOOK-LIVE
  (the book route's intermediate). A region already LEARNED by=Book may still be substituted for the
  direct-read prize (no asking), gated on the epoch witness.
- This route REPORTS, per region, GRADUATED-BY-SUBSTITUTION with the region id, the epoch-observer
  status (epoch_violations / write_before_fence / canary), and every refusal.
- REGRESSED / PER-REGION fallback (never global): on any refusal the route falls back for THAT LEDGER
  REGION ONLY via the copy-out sequence (section 2), reports REGRESSED, and the OTHER regions keep
  their state. The fallback unit is the registered buffer (or pieces 0/1, or the whole reservation at
  the end-state), NOT a single piece inside a live-served registered buffer (B P0-1, A P1-10).

PB-13 FLOOR (the ONLY H_Lim this design declares; MEASURED: GPU DMA writes bypass the CPU dirty bit,
GetWriteWatch names 0; a CPU guard faults only on CPU stores; a CPU instruction book hooks only CPU
instructions): DMA-written and shader-written parts are INVISIBLE to both a CPU guard and a CPU
instruction book. They CANNOT graduate by either CPU route alone. Named: piece 3, piece 4
(shader-writable), any DirectStorage/DMA-written pool page, the shader-written WC pool 1e1d4db, the
BVH/RT-written regions. What they need: (a) the SUBSTITUTION live host serve (one coherent copy, GPU
stores land in host, no guard/book needed, bus cost measured by a GPU-side probe), OR (b) the copy
route with DECLARED landings + compare AND the general title-wins/no-stale-land merge (PB-13 + LD-A1/
A16; NOT VICTORY_GPU_RO_LEAVES, which skips only GPU_RO), OR (c) a GPU-side write detection. The
instruction book alone never graduates them.

SUBSTITUTION GRADUATES WITHOUT A BOOK (explicit per part): an admitted GPU-RO unit (pieces 0/1, and
the ring inside the registered buffer) graduates by=Substitution with NO instruction book, NO guards,
NO asking. The direct read is the console's own model (CP-A14), correct by the title's fenced reuse
(GX-A10) + honest done signals + the epoch witness, NOT by knowing every writer instruction. Pieces
3/4 graduate by=Substitution ONLY if the bus probe admits them (then also no book, one coherent host
copy); if refused they stay on the copy route (declared landings + title-wins merge), and the book
alone cannot graduate them. The instruction-book route (BOOK-LIVE -> SHADOW -> LEARNED by=Book) is for
the CPU-written regions that STAY guarded (refused, or outside the pool).

HONEST BOUND (MEASURED, PROJECT.md; KEPT, both refuters agreed): removing guards and asking on the pool
does NOT make the whole submit thread idle. At the end-state it STILL does descriptor translation
(~14.4 us/draw; the non-copy ~12.5 ms/frame of CPU prep) and the remaining copies/asking of the OTHER
blocks (the texture block 1e1d03e ~10 ms/frame for ~2 MB, the shader-written WC 1e1d4db ~12 ms for
~30 MB, the title's own copies ~8 ms for <0.5 MB; copies ~10.5 ms/frame total). The pool's guard/asking/
copy removal saves the POOL's share only (S1 counts it). An idle submit thread needs EVERY region to
graduate AND the other levers (descriptor pack/prune, the settle cure); do not promise it from the ring
substitution.

## 1. CONTRACT MAP (rule -> what the design does -> KEPT / SILENT / UNPROVEN + its test)

The console contract is question 1. Kit 10.0.26100.9661. Where the kit is silent it is named SILENT
and counted/measured, not treated as licence; a title-visible change there needs the user's sign-off.

### A. Backing identity, sharing, one allocation
- PB-6 / host one-allocation rule (SILENT in kit, MEASURED software+card; re-labelled I_Lim, section
  10): a heap span must lie in ONE allocation. The substitution makes the live unit ONE MEM_COMMIT
  region by construction, so it opens as one heap. KEPT. Test MC4 (a two-allocation span still refuses,
  inplace.rs:1625; the substituted region passes private_whole, inplace.rs:737-747, and the card reads
  it byte-exact at bias via the LIVE-READ canary, B P2-2).
- PB-1/2/3, MEM-A16 (KIT: one physical page at many addresses shows the same bytes), AL-1/3: the pool
  region is private memory, not a view of a section. REFUSE sharing (fail-closed). S1 counts the alias
  rate INCLUDING the CopyPageMappingsX path (A P1-4). KEPT by refusal. Test MC10.
- PB-4 (generation on destroy/recreate/unmap/remap): the unit lives for the process; the book entry is
  dropped on give-back/free, a later lookup sees the old path. KEPT. Test MC3 + a free/reuse control.
- PB-5/PB-19 (outer span expands to containing 64 KiB pages, exact inner range by bias): the registered
  0xae00000 buffer is served at bias 0xb00000 by placed_for (placeonion.rs:386-409) ONLY when the
  placement covers the whole key (B P0-1). KEPT. Test MC4 sub-range bias fixture + the registered-buffer
  coverage test.
- MEM-A14 (KIT: map over mapped replaces, NULL unmaps, reservation stays): the map no-op keeps the
  region's bytes ONLY if the source pages carry no content read before rewrite; else COPY IN (A P1-5,
  lowprivate.rs:435-441) or refuse. UNPROVEN until S1 counts content-bearing maps. Test MC8.
- MEM-A17 (KIT: all mappings of one page identical cache attributes): the region is private cached
  write-back (one attribute). The title asked WC for the ring; it gets cached. MAY BE CONTRACT-CORRECT,
  not SILENT (A P2-2): cache mode is fixed at reserve (MEM-A8), so if the reservation did not ask WC,
  cached is the console's answer. S1 reads the reservation's reserve-time protect (note_protection,
  xmem.rs:311-326) and decides the label. The ~1.7x card cost is real (THEIRS) and moves to the
  judgement plan's card-meter A/B (B P1-10). Test MC9 (PROPERTY only).

### B. Lifetime, fence authority, locks
- PB-7/PB-8 (home alive until last referencing resource/fence/landing retires): the placement heap/
  buffer are held by the book and every Shadow/list referencing them; the copy-out fallback lets the
  heap go and waits its flights first (shadow.rs:10407 in_place_let_go, the ~5 s bound :1766). KEPT.
- PB-9 (mapping changes serialized, lock order acyclic): the substitution book is a leaf RwLock; the
  no-ops return before physical() for the pool; the fallback serializes release/re-reserve under
  PHYSICAL (A P1-8). KEPT. Test: the opposite-order deadlock control (existing lock suite).
- PB-10 (going-back lease): the copy-out fallback takes the going-back note before the run leaves RUNS
  (the lowprivate::back pattern, lowprivate.rs:280). KEPT.
- GX-A10 (KIT: the title fences the end of GPU work and waits before the last release): the guest's OWN
  FENCED REUSE, the mechanism that keeps the live read correct. KEPT if our completion signals are
  honest. SILENT edge GX-A31 below.
- CP-A15/CP-A17/GX-A31 (SILENT: whether the frame throttle alone licenses the title to overwrite
  per-frame CPU-written memory an earlier frame's list reads): the live read rests on this silence.
  Counted (run-ahead depth, event ladder); a title-visible pacing change needs sign-off. UNPROVEN on
  our build until measured. Test MC6 (the epoch witness, section 3).

### C. Fail-closed and writes
- PB-11 (holes/scattered/multi-section/ambiguous/unresolved fail closed to copy): every refusal leaves
  the old path byte-identical and is counted. KEPT. Test MC3 + the refusal suite.
- PB-12 / MEM-7 / WT-A19 (a write to a held page loses no bytes): the live read consumes the title's
  bytes at execution; CP-A25's duty holds because the card reads the actual memory. The put-back hazard
  is REMOVED for a genuinely placed range (no copy, no landing). The copy-out fallback preserves the
  bytes (A P0-1). KEPT. Test MC7 + the fallback byte-survival test.
- PB-13 (the ONLY H_Lim, MEASURED): the served GPU-RO ring has no GPU store, so no landing arises. Any
  shader-written piece that still lands keeps declared landings + compare AND the title-wins merge.
  KEPT. Test: existing land suite; MC7 positive (a non-RO piece still lands a real shader write); the
  GPU-written-piece admission test (B P1-5).
- MEM-A29/A30 (KIT: GPU read-only = no GPU store for a conforming title), LD-A12: the live serve is only
  for a GPU-RO unit (or an admitted GPU-writable unit on the coherent host copy). The ring is GPU-RO
  (range_is_gpu_readonly, shadow.rs:1687). KEPT. Test MC6/MC7.
- WT-A1 (KIT GUARANTEE: a title thread may write writable committed memory at any moment, no fault, no
  wait): the pool region is RW private, no guards, so title writes never fault while it stands. The
  no-op protect keeps it RW and returns the guest's previous protection (A P1-2). KEPT (stricter than
  today's guarded substrate). Test: a title store during the live serve is not lost and does not fault.

### D. L0 eligibility, epoch, consumption ordering (the central gate)
- PB-14 (L0 only on the 32-bit graphics reservation, WHOLE span exclusive end <= 4 GiB, len >= 16 MiB;
  machine-verified, l0_span.rs:100-108): the pool is a 32-bit request (flags 7). CORRECTED (A P0-3):
  the substitution's allocation uses address_range(flags) = (0, u32::MAX) for flags 7, intersected with
  below 2^37 and 2 MiB alignment, so it lands BELOW 4 GiB. The old (1<<32, (1<<37)-1) window is
  WITHDRAWN. KEPT. Test MC1 + contract_mem_07_a_32bit_request_returns_below_4gib.
- PB-15 (a run goes direct only if !send_changed && !changes_only && (!allow_uav || GPU-RO) && inside
  the opened span && PB-18-legal source): the placed serve bypasses the per-run copy gate; the GPU-RO
  record is kept through the substitution (PB-17). KEPT for GPU-RO. Test MC6.
- PB-16 (restore RW before opening): the region is committed RW from the start, no RO views inside.
  KEPT by construction. Test private_whole passes (MC4).
- PB-17 (placeholder coalesce inside the reservation is a no-op that KEEPS the standing run's GPU-RO
  record): the split no-op keeps the ring's GPU-RO record (the early return does not call
  title_memory_freed). KEPT (both refuters could not break it). Test: a split that clears the record
  must fail.
- PB-18 (FLIGHT-SNAPSHOT / source-epoch, revised; TEXT FROZEN, changes only from a measured ladder
  outcome): THIS IS THE ROUTE'S CORRECTNESS GATE. For the DIRECT-read route the live read IS how the
  console works (CP-A14, CP-A2), legal as long as the title cannot have been told done before the card
  read. The obligation is discharged by the title's OWN FENCED REUSE (GX-A10) PROVIDED every done
  signal we deliver (fence value GX-A12, frame origin GX-A21, flip) is honest.
  - The (c) EPOCH route is the admission: PROSPECTIVE, a MECHANISM guarantees no give-back-and-retake
    and no title write to the read bytes from record to the consuming fence. The book is an OBSERVER
    until COVERAGE is established. A retrospective count is evidence, never a licence (A P1-6).
  - Our hazard (CODE, PB23-TITLE-SYNC-1): completion signals are told only after the card ran (a = no
    early done, KEPT), BUT frame origin/flip are clock ticks by default (throttle level 0,
    throttle.rs:606), so the title can run ahead and reuse ring slots (b). I_Lim (our pacing/signal
    honesty) + U_Lim (run-ahead depth unmeasured), NOT H_Lim. The cure is honest done signals (settle
    3a8d5de23 / done-ladder) or a run-ahead bound (GX-A23 hold, sign-off), NOT a per-flight snapshot.
  - THE WITNESS (B P0-2, section 3): the live route has NO destination, so the L0 prompt canary
    (shadow.rs:1075-1088/8393, a COPY-route destination compare that stalls submit) cannot witness it.
    The book's epoch_violations rises only on take/give-back (ringbook.rs:315-317/360-362), so an
    IN-PLACE REWRITE OF A HELD CHUNK reads 0; and on the live route `reader` is set only by live_pages
    (ringbook.rs:595, the copy-route path), so it stays 0 and even take/give-back cannot fire. The
    revision adds a live-route reader-recording point, a write-before-fence counter, and a GPU-side
    readback canary arm, each with an injected positive control.
  - CORRECTED (A P2-6): the MEASURED card canary FAIL for live L0 (run 070512, road quilt) is the EPOCH
    hazard (title reuse), NOT caused by the put-back. Removing the put-back does NOT make that canary
    pass; the epoch witness + honest done signals must. The old bullet's "WITH the put-back landing
    active" misattribution is WITHDRAWN.
- PB-20/21/22 (WC registration raw bit; WC_BAR=3; asking coalesces per reservation): the direct read
  asks NOTHING for the served unit. The WC raw bit is still noted (xmem.rs:288). KEPT / not-applicable.
  Test: asking ms for the unit = 0 (S1 counter, with its instrument-live positive).

### SILENT rules counted (title-visible change needs sign-off)
1. GX-A31/CP-A2/CP-A17: the live read at execution; legal only if no early done licenses reuse. Counted
   by the event ladder + PACE_COUNT; sign-off before any pacing default change.
2. MEM-A17 cache deviation: may be MEM-A8-correct (A P2-2); S1 reads the reserve-time protect.
3. WT-A14 give-back RO window: the copy-out fallback makes the sub-range RO for the copy window (a
   title store waits via came_back, bounded ~1 s, watch.rs:6799-6817); counted, SILENT.
4. Frame pacing (GX-A23 hold): SILENT; user sign-off before any default change.
5. The map/protect/split/release no-ops: a host implementation choice (SILENT), counted (S1 counts
   every such call with a calls-seen positive), and the bytes must still be what the title expects.

## 2. Interception points in OUR tree (file:line), the switch, every refusal fallback

Switch: `VICTORY_RING_SUB` (launch only, read once; unset or 0 = the old path byte for byte). Value 1
= the substitution + no-ops + one heap + live serve for the admitted unit. S1 census:
`VICTORY_RING_SUB_COUNT` plus the existing `VICTORY_RING_BOOK` and `VICTORY_POOL_COUNT` (brought from
build-ringbook). `VICTORY_LOW_PRIVATE_WATCH` and `VICTORY_RING_SUB` are MUTUALLY EXCLUSIVE by
construction (A P2-7: lowprivate::reserved notes the same 32-bit reservation, lowprivate.rs:74-94, and
the two makes would fight for the same sub-ranges); the refusal is counted. New module
`crates/victory-gpu/src/placering.rs` (the substitution book + make + holds + no-op helpers + the
retained per-piece Slices/protection/class), reusing inplace::open/place/private_whole and the
placeonion book/serve pattern. All lines verified in build-l5-pb14.

1. ANSWER THE RESERVATION WITH ONE COMMITTED ALLOCATION (CORRECTED WINDOW, A P0-3).
   `xmem.rs:137` XMemVirtualAlloc. Gate at the TOP, before address_range (:144) and the placeholder
   logic (:166): if `base.is_null() && size >= 64 MiB && placering::wanted(caller_rva, size, kind,
   flags)` then `if let Some(at) = placering::make(size, flags) { <the old path's notes>; return at }`.
   Precedent: garlic_reservation (xmem.rs:200-210). The caller-RVA helper is PINNED (B P2-4):
   `placeonion::site_rva` (the stack walk at placeonion.rs:270/289) or `victory_gpu::region::caller_rva`;
   S1 confirms which reaches the reservation site and its stack-walk cost. `address_range(flags)` is
   computed FIRST (make needs the highest address).
   `placering::make`: `VirtualAlloc2(GetCurrentProcess(), null, size_rounded_64K, MEM_RESERVE |
   MEM_COMMIT, PAGE_READWRITE, address requirements = address_range(flags) INTERSECT (0, 2^37-1),
   Alignment 2 MiB)`. For flags 7 this is (0, u32::MAX) (BELOW 4 GiB), NOT the reference's
   (1<<32, (1<<37)-1). The below-2^37 constraint and the 32-bit request COEXIST because below-4-GiB is
   strictly inside below-2^37: the intersection is the tighter 32-bit range. The last-64-KiB-page clamp
   below 2^37 (the reference's directory clamp) is moot for a below-4-GiB region, kept as a belt for
   any non-32-bit shape. NO MEM_WRITE_WATCH (the watch is what the route removes; upload::reserve
   always adds it, upload.rs:162, and must NOT be reused). Then `inplace::open(device, From::Region(at))`
   (inplace.rs:230-240) + `inplace::place(device, heap, 0, size)` (inplace.rs:353-360,
   ALLOW_CROSS_ADAPTER | ALLOW_UNORDERED_ACCESS :356). `private_whole(at, size)` must pass first
   (inplace.rs:737-747). Book the placement so placed_for serves it; if the device is not up, book
   Waiting and open at first use (placeonion.rs:414-445). The returned `at` IS the title VA (nothing
   patched). Gate `wanted`: site in {1e8649f, 1e86440} OR the captured reservation length 0xb900000,
   AND the captured shape (S1 records raw kind/flags/protect/base-null/placeholder; expects kind
   0x42000, flags 7). Fail-closed if the shape does not match.
   THE EARLY RETURN MUST REPRODUCE THE OLD PATH'S NOTES (A P2-8): title_memory_allocated (xmem.rs:255),
   note_protection (:260), title_memory_protection (:269, the class record range_is_gpu_readonly needs),
   title_memory_write_combined for the raw WC bit (:288), allocclass::note (:291-302). Skipping the
   class record loses the GPU-RO gate for the served buffer.

1b. THE LIVE UNIT IS THE REGISTERED BUFFER, NOT THE RING (B P0-1). The shipped substitution answers
   the reservation with ONE region covering at least the registered key [pool+0xb00000,
   pool+0xb900000) (ring+3+4), or the whole 0xb900000 (also pieces 0/1). The per-piece incremental
   make (MEM_REPLACE_PLACEHOLDER over a piece sub-range) is available ONLY for pieces 0/1 (outside the
   key) and as a memory-shape step; it does NOT graduate the ring alone to live serve.
   MAKE-BEFORE-NO-OP ORDERING (A P1-3): for a piece being substituted, the MAKE happens at the piece
   commit, INSERTED BEFORE xmem.rs:168 (the top of the placeholder branch, before the early return at
   :172), NOT at the :203 garlic_holds check (a different call shape: fresh committed, base null). The
   step-3 no-op (return base) applies ONLY to LATER calls on an ALREADY-substituted piece. The map
   no-op (step 4) applies only to an already-made range; for a piece being made, the make ran at the
   commit and the map is then a no-op on the made region. A literal step-3 no-op on the FIRST commit
   would leave the piece a PAGE_NOACCESS placeholder and fault the first store (the named failing test).
   PER-REGION FALLBACK = THE COPY-OUT SEQUENCE (A P0-1, section 2 fallbacks), never a bare release.

2. NO-OP THE SPLIT. `xmem.rs:2698` title_virtual_free: at the TOP, if `placering::holds(address,
   size.max(1)) && kind & (MEM_PRESERVE_PLACEHOLDER | MEM_COALESCE_PLACEHOLDERS) != 0` -> return 1 (no
   host call). Precedent: the lowprivate coalesce no-op (xmem.rs:2712-2713). Without it the host
   VirtualFree PRESERVE_PLACEHOLDER on a committed region fails (error 87 WHILE the heap stands,
   inplace.rs:33-36; I_Lim, let the heap go first). The early return does NOT call title_memory_freed,
   so the GPU-RO record stands (PB-17, KEPT).

3. NO-OP THE PER-PIECE COMMIT (only an ALREADY-substituted piece). For the pool gate, return base and
   note protection (asked attrs). The MAKE for a new substitution is at 1b (before :168), not here.

4. NO-OP MAPPING PHYSICAL PAGES INTO THE BLOCK, WITH COPY-IN (A P1-5). `xmem.rs:1586`
   XMemMapPhysicalPages: at the TOP, before physical() (:1602), if `placering::holds(base, n*PAGE)`:
   if the source pages carry non-zero committed bytes read before rewrite, COPY IN (the
   lowprivate::make copy-in pattern, lowprivate.rs:435-441, a one-time copy per mapping) then return
   address; else return address (no-op). If a content-bearing map cannot be copied in, REFUSE the
   block (K5/MC8). `XMemMapPhysicalPagesScatter` (xmem.rs:1744) filters pool pages PER ADDRESS (A
   P1-12), not one holds(base, n*PAGE) span check; returns success when all were pool pages; counts
   mixed calls. `XMemAllocatePhysicalPages` (xmem.rs:1040) still allocates the title's physical pages
   (never shown into the pool); counted. The no-op means no views and no lowprivate runs inside the
   pool, so the bytes stay the one committed region (zero at commit, then the title's writes, plus any
   copy-in).

5. NO-OP VirtualProtect ON THE BLOCK (a NEW export, ONLY WHEN ON; A P1-2). Our module()
   (xmem.rs:2744-2764) exports VirtualFree but NOT VirtualProtect. ADD a VirtualProtect export
   INSTALLED ONLY WHEN VICTORY_RING_SUB IS ON (off = no export, byte-identical; MC3 covers the export
   itself). `title_virtual_protect`: if `placering::holds(address, size.max(1))` -> set `*old` to the
   GUEST'S PREVIOUS ASKED PROTECTION tracked per substituted range (NOT always PAGE_READWRITE), note
   the asked GPU protection in the class record (title_memory_protection / note_gpu_protection), keep
   the region RW, return 1. A NON-RW protect on a substituted range -> REFUSE the substitution
   (fail-closed) or take sign-off (the no-op danger in its pure form: a guest using protection for
   write detection never faults). Else host VirtualProtect + note. Reachability is U_Lim (the exe
   imports no VirtualProtect, WT-M2; DLLs unchecked); S1 counts it. Also gate XMemProtectVirtualMemory
   if the title uses it (S1 counts). A host VirtualProtect under a standing heap refuses (error 87),
   so the no-op is the only path when reached.

6. OPEN IT AS ONE CARD HEAP, SERVE IT LIVE (the GPU side, KEPT). The serve is ALREADY wired:
   shadow.rs:10548 lookup_with calls placeonion::placed_for(key.0, len) -> Shadow::placed (no copy/
   send/compare/land); the window path too (:11102). The placement must cover the WHOLE registered key
   (B P0-1). Shadow::placed has card = None (shadow.rs:6282), NOT_WATCHED (:6211), and every copy/land/
   compare path returns early on place (:6320, :6704, :6920, :7041, :7123, :7724, :7799, :8361);
   land_card (:8984) and card_merge_relay (:8810) return 0 on card None. The placed serve takes
   PRECEDENCE over L0 and the copy: try_open_low_l0_dma (shadow.rs:1356/1382) must NOT also open the
   unit (one heap). THE CACHED-SHADOW WINDOW (A, question 5): lookup_with returns entry.shadow first
   (:10541-10543) and the quick_find/buffers_read fast paths (:10511-10526) return a cached copy; a
   copy made BEFORE the placement is never replaced. The substitution must be booked BEFORE the first
   buffer lookup (the registration needs the device, so the window is small but real); S1 counts it.
   VICTORY_GPU_RO_LEAVES is MOOT for a placed range (no landing) and is NOT the put-back answer for a
   GPU-writable landed piece (A P0-2); the general title-wins merge is.

7. RECORD THE WRITERS (the epoch observer, not a dirty-set driver). ringhook.rs:309 install (behind
   VICTORY_RING_BOOK) hooks SLOW_PATHS [0x4d9f450, 0x4e32460], TAKE 0x5c280, GIVE_BACKS
   [0x1f75eb0, 0x24749d0], WRITER 0x325b4f0 (ringhook.rs:30-33), feeding ringbook.rs. EXTEND to the
   full reference writer set (section 4). The book observes take/write/give-back/reuse for the
   PB-18(c) epoch coverage; it drives NOTHING functional in the direct-read route. A missed writer = a
   blind epoch guarantee. callhook::hook_entry_scan refuses a prologue it cannot copy whole
   (ringhook.rs:19).

REFUSAL FALLBACKS (each counted, each leaves the old path exactly as it was):
- NotRing / HostRefused / Above2^37 / OutsideAddressRange / NotWhole / OverBudget: make returns None ->
  the OLD path answers the reservation (placeholder as before), never null to the title.
- Aliased / Unmap / Remap / ContentMap / CopyPageMappingsX-pool-hit / DirectStorage-page-number: refuse
  the block (old path) or copy-in (K5/MC8, A P1-4/P1-5/P1-7), counted.
- Plain MEM_RELEASE / MEM_DECOMMIT inside a held region (A P1-1): NO-OP (return success, KEEP the
  region and its class/GPU-RO/WC records, count). NEVER run the record-clearing order
  (xmem.rs:2721-2731) before a host call that can fail with 87. If the title depends on a real free,
  the COPY-OUT fallback below (whole unit), never a bare release.
- Protect on the pool: no-oped (step 5), *old = the guest's previous protection, class noted.
- EpochUnproven / BusCostRefused: the live arm is refused/counted, not shipped blind (section 3).

THE COPY-OUT FALLBACK (A P0-1, A P1-8; the REGRESSED recovery, per ledger region, never global).
The in-tree lowprivate::back (lowprivate.rs:262-373) is the PROVEN pattern; the design's bare
release+re-reserve is WITHDRAWN (it loses the live bytes). Per substituted unit:
1. Retain, in the placering book, the last map's Slices + protection + class per piece (A P1-8:
   XMemFreePhysicalPages drops the page-table entry, xmem.rs:1139-1150, so the retained slices are the
   recovery; count a free of them).
2. LET THE HEAP GO and wait its flights (in_place_let_go, shadow.rs:10407; the ~5 s bound :1766),
   under PHYSICAL, no landing lock held while waiting (the lowprivate::back comment, :267-272).
3. Make the sub-range READ-ONLY for the copy-out window (a title store waits via came_back/change_done,
   bounded ~1 s, watch.rs:6799-6817), so no write is lost during the copy (lowprivate.rs:288).
4. COPY the unit's bytes OUT into its section pages (copy_page out=true, lowprivate.rs:184-209/
   289-295). The pages exist (XMemAllocatePhysicalPages is not no-oped).
5. `VirtualFree(at, len, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER)` (lowprivate.rs:304) -- now LEGAL
   because the heap is gone. This DISPROVES the old "per-piece preserve is error 87" claim (W1).
6. Re-map the pages as views + re-arm guards (the old shape), serialized under PHYSICAL and the
   allocator switches so the re-reserve cannot race (A P1-8). On a failed re-reserve, fail LOUDLY,
   never hand the guest a broken address.
7. Report REGRESSED to the ledger for THAT region only; the other regions keep their state.
COST (A P2-9): the let-go wait up to ~5 s + the title-store wait up to ~1 s, NOT a 2-3 ms copy bound;
both stated in the cost table (section 5). The fallback is rare (a refusal/regression), not per frame.

## 3. CORRECTNESS: fenced reuse, the put-back, and THE EPOCH WITNESS PLAN

THE MECHANISM (KIT CP-A14/CP-A2/GX-A10, THEIRS reported, not yet verified by us): the card reads the
title's memory directly; the title reuses a ring chunk only after the GPU work that read it completed
(it fences and waits, GX-A10). The live read is correct because the title's OWN FENCED REUSE bounds it.
The reference's fenced-reuse claim is a CODE comment + reported behavior, NOT a must-fail in the
package, and its direct-read picture check is not recorded (U_Lim under our timing).

WHAT WE MUST NOT BREAK (KEPT): honesty of every done signal (fence value GX-A12, frame origin GX-A21,
flip); the title's fence waits map to REAL GPU fences (fence.rs; LD-A7/GX-A12); the ring bytes stay
coherent host PC memory (cached write-back, one attribute, MEASURED byte-exact run 070512); the
substitution does not move the ring or patch globals; no landing/put-back/fetch writes into the served
unit.

THE PUT-BACK HAZARD (RING-PUTBACK-1, CODE+MEASURED, MEM-7/PB-12; KEPT for a genuinely placed range):
with L0 on and UNIFIED_BACK=0 the landing writes stale card bytes over newer title writes. The placed
serve REMOVES it (Shadow::placed has no copy/fetch/landing). Requirements: the placed serve takes
precedence; any piece that STILL lands keeps the GENERAL title-wins/no-stale-land merge
(safecopy::merge / card_merge_relay / merge_under_writes, LD-A1/A16), NOT VICTORY_GPU_RO_LEAVES (which
skips only GPU_RO and cannot cover the GPU-writable pieces 3/4, A P0-2). The in-region card-copy hybrid
is STRUCK (no view, no guard, no write watch inside a committed private region; a card fill reintroduces
the put-back over a larger range). A refused-live registered buffer stays WHOLLY on the old guarded
copy path, where the existing title-wins merge already protects the newer write. The put-back is NOT
the road quilt (different mechanisms; the quilt is the epoch hazard, A P2-6 corrected).

THE EPOCH WITNESS PLAN (B P0-2, A P1-6; the live arm's correctness gate, each detector with an injected
positive control):
1. PRIMARY counter: the book's epoch_violations (ringbook.rs:105-106), raised on chunk_taken
   (:315-317) and chunk_given_back (:360-362) when reader > finished_now(). The existing unit tests
   a_give_back_before_the_readers_fence_is_counted (:714-727) and
   a_reuse_before_the_reading_submission_finished_is_counted (:729-743) are the MODEL. Injected positive:
   set reader=9, finished=8, give back / retake -> epoch_violations MUST rise (proves the counter live).
2. LIVE-ROUTE READER-RECORDING POINT (NEW, the verified subtlety): on the direct-read route the refresh
   is removed, so live_pages (ringbook.rs:564-598, the ONLY setter of `reader`, :595) is never called
   for the substituted unit and reader stays 0 -> epoch_violations can NEVER fire even on take/give-back.
   The observer MUST record the reading submission when a submission REFERENCES a chunk range (at the
   placed-serve / list-record point), not via live_pages. Without this the whole epoch gate is inert on
   the live route.
3. WRITE-BEFORE-FENCE counter (NEW, closes the in-place-rewrite hole): for every told write span
   (writer_left / observe_top / the extended hooks), if the chunk's current reader is still unfinished
   (reader > finished_now()) and the span overlaps the chunk, count it. A write to a still-held chunk is
   neither a take nor a give-back, so epoch_violations stays 0 today (B P0-2 step 2). This counter sees it.
4. GPU-SIDE READBACK CANARY ARM (NEW, the independent detector for the live route): a diagnostic compute
   pass reads a small known part of each chunk at execution into a readback buffer; the CPU compares it
   with the EXPECTED bytes the title wrote before submit (the wrong-material lesson, zero-copy.md G: a
   valid-looking wrong value is only caught with expected bytes supplied). Run in a SEPARATE canary arm,
   NEVER the measured arm (it adds card work + a readback). The L0 prompt canary (shadow.rs:1075-1088/
   8393) tests the COPY route's destination and stalls submit; it cannot witness the live read.
5. THE GATE: epoch_violations = 0 AND write_before_fence = 0 AND the canary arm clean, EACH with its
   injected control. Canary FAIL while the book reports 0 = coverage gap, route closed (PB-18(c)).
6. PROSPECTIVE ADMISSION (A P1-6): the live arm requires a PREVENTING mechanism (the honest-done cure /
   settle / done-ladder, or the GX-A21 origin hold with sign-off) BEFORE it is enabled. The count/canary
   VALIDATE the mechanism; they do not license submit. A measured run-ahead bound is evidence, not a
   mechanism. RelevantDone is IDENTIFIED, not presumed (B P1-7): for every give-back record the latest
   done signal delivered before it and the earliest after; if one signal always separates give-back from
   reuse with no others intervening, it is the candidate; validate with the injected early-done control;
   if the procedure cannot separate candidates, the honest disposition is the hold or a refused live arm.
7. COVERAGE is MEASURED, not proven (A P1-6): add the remaining chunk users (THEIRS names three users of
   the chunk pool: the bump allocators, +0x517a480, +0x50b8970, RING-ROUTE-REFERENCE-1 section 5 item 3)
   or prove they do not write. The bar quotes the PACKAGE figures (ring 84-85% of ALL guard faults; book
   misses 4.8-6.6% at best rclass2, ~8% at lag 6 rab2, 11-19% of written pages for the mirror rtold4/5),
   NOT the withdrawn 99.9% (W2). The reference's coverage is guard-fault-based (an UPPER bound, blind to
   open-page writes); our canary-based target is strictly harder (B P1-9).

THE EVENT LADDER (PB-18, with coverage): source read completes before done = legal; consuming fence
retires before done = proven safe; done before the consuming fence = POTENTIAL violation only; source
read after the relevant done = CONFIRMED violation; title reuses after done before the read = CONFIRMED
hazardous reuse. The live arm requires CONFIRMED hazardous reuse = 0 and source-read-after-done = 0 WITH
coverage AND the preventing mechanism. The run-ahead depth (PACE_COUNT) MEASURED once at shop: at most
1 present ahead, no early tokens; ROAD not measured (the quilt is a road phenomenon; a ROAD ladder run
gates S2, B P1-8).

## 4. Writer coverage: every writer the design must record, and a missed writer

The pool buffer is shared by several allocators/writers (THEIRS ringbook.rs; the site census put 84-85%
of ALL guard write faults in this CPU-only region, PACKAGE fact). The full set the design must record
(THEIRS ringhook.rs:17-47 + ringbook.rs:249-301; our current coverage in parens):
1. Bump allocator slow path title+0x4d9f450 (ctx+0x12780). (OUR ringhook.rs:30 SLOW_PATHS[0]: HOOKED.)
2. Second slow path title+0x4e32460 (ctx+0x12300). (OUR SLOW_PATHS[1]: HOOKED.)
3. Chunk pool take title+0x5c280 (node base +0x10, len = chunk size less the 0x18 tail). (OUR TAKE: HOOKED.)
4. Chunk give-backs title+0x1f75eb0 and +0x24749d0 (r8 chains nodes through +0x38). (OUR GIVE_BACKS: HOOKED.)
5. Per-pass writer title+0x325b4f0 (the three TLS arrays: records +0x8f0/+0x910, words +0x8f8/+0x918,
   transforms +0x900/+0x91c). (OUR WRITER: HOOKED.)
6. Transform job title+0x4e333f0 (dest [job+8], count = u16 [job+0x20] if an index list [job+0x18] else
   u32 [[job]+0x1d4]; reading only the u16 left it the top kind writer, THEIRS rclass1). (NOT HOOKED. ADD.)
7. Record filler title+0x4e4af00 (a 0x5c-byte record at [r8+0x60]). (NOT HOOKED. ADD.)
8. The SECOND ALLOCATOR (title+0x31e30): six kinds, bases +0x77ae310, a word each at +0x77ae340 (low
   half bottom cursor growing up, high half top growing down). Read via the cursors at tell, not a call
   hook. (NOT COVERED. ADD; the largest miss class. The "~60% of the rest" figure is OUR note's summary,
   NOT a package measurement, W2; the package's rclass1 kind misses were 30,527 of the non-chunk misses.)
9. Per-frame arrays (R0c, THEIRS ringbook.rs:288-295): two double-buffered arrays, parity flipped at
   frame start title+0x3d0d80, AREA_BASE 0x8f23700; writers +0x4f3fc40 (lock xadd on the count, 28/2
   bytes). (NOT COVERED. ADD.)
10. Lock-free slot pools (THEIRS ringbook.rs:296-301): alloc +0x4f3fad0/+0x4f3f960, free at frame start
    +0x5244d50; two tables of 24 (POOL_TABLES 0x8f23608/0x8f23798). (NOT COVERED. ADD.)
11. The remaining chunk-pool USERS (THEIRS: +0x517a480, +0x50b8970) and the kinds' in-place rewrites:
    the residual class the reference's own book missed (MEASURED stale skinned meshes, rhyb1). ADD or
    prove they do not write (A P1-6). The write-before-fence counter (section 3) is the detector for an
    in-place rewrite of a held chunk that no allocator event names.

WHAT HAPPENS TO A MISSED WRITER: in the direct-read route the book is an OBSERVER for the PB-18(c) epoch
guarantee (nothing is copied). A missed writer means the epoch coverage is incomplete, so "zero observed
premature reuses" is NOT zero premature reuses, and the live arm's correctness is UNPROVEN. The live arm
is GATED on coverage: every path hooked, each with a positive control (an injected premature reuse/write
MUST be reported), cross-checked against the independent GPU-side readback canary. Canary FAIL while
book 0 = coverage gap, route closed (MC2). The bar is the PACKAGE's measured misses (4.8-6.6% best,
11-19% mirror written pages), NOT the withdrawn ~99.9% (W2). Our partial set (1-5 only) is not enough.

## 4.1 The instruction-book interface (the co-owned ledger; this route names what it needs)

The instruction-book route (a SEPARATE design, INSTRUCTION-BOOK-DESIGN-1 revision 2 in parallel) builds
the book for regions the substitution REFUSES. This design does NOT design the book or the ledger; it
CONSUMES the co-owned states (section 0c) and names the interface.
- THE REGIONS: the pool reservation and every piece, the Piece record (placepool.rs:457-465), plus the
  map_event classification. The registered-buffer and pieces-0/1 region ids (section 0b). S1 produces them.
- THE WRITERS: the paths of section 4 with their title RVAs and ranges. The book refines these coarse
  allocator events to per-INSTRUCTION writes/reads for the regions that STAY guarded. Our census
  machinery the book builds on: readcensus.rs (OUR reads), watch.rs (guard-fault classification),
  ringbook.rs (the span book + epoch counters), ringhook.rs (the writer hooks), host.rs (the inspector).
- THE PB-13 FLOOR bounds the book: it never graduates a GPU/DMA-written region alone (MC12, co-owned).
- THE DEPENDENCY: an admitted GPU-RO unit graduates by=Substitution WITHOUT a book (section 0c). A
  region that STAYS guarded (refused, or outside the pool) goes UNLEARNED -> BOOK-LIVE (guards armed,
  book replaces asking, miss falls back to asking, ringbook.rs:8-13) -> SHADOW -> LEARNED by=Book, with
  REGRESSED auto-restoring guards. This route reports its epoch-observer detections to the ledger so a
  substituted region that sees a hazardous reuse falls back PER REGION via the copy-out sequence.
- CO-OWNED MUST-FAILS (B P1-6): the ledger gate assertions this route needs are named in section 7
  (MC12/MC13) and co-owned with the ledger design; neither duplicates the other.

## 5. What the route REMOVES and ADDS, cost in ms against today's measured baseline

Today's measured shop baseline (MEASURED, board 18:2x): OFF 42.39 ms matched @5594 draws (7.59 us/draw).
THEIRS 35 -> ~25 ms is at the BEACH, not our shop; do not promise it transfers (W9). The ring's CPU
copy-up is already ~0 (L0 DMAs the GPU-RO run direct, MEASURED 070512/085042). The win is NOT ring copy
bytes.

REMOVES (for the served unit): ASKING entirely (no write watch, no GetWriteWatch walk; OUR asking is a
few ms total, the pool's share unmeasured, S1); GUARD faults inside the unit (private RW, no RO views;
THEIRS census put 84-85% of ALL guard faults here, our share unmeasured); COMPARE / land-echo / put-back
for the served unit (no copy/fetch/landing; with unified_back=1 GPU-RO already leaves, so this part is
SUBSUMED, do not double count, KEPT); the per-run split / multi-allocation overhead.

ADDS: writer recording hooks (THEIRS tell ~15.8 ms/frame in the hybrid rhyb1 WITH guard classification;
pure observer hooks cheaper; S1 measures OUR hook cost, GUESS sub-ms to a few ms); the substitution
(one-time open ~50 ms + ~185 MB resident, MEASURED per-MiB inplace cost 70 ms/256 MB; the process is
~15 GB on a 32 GB PC with ~2 GB free, +185 MB affordable but counted, budget refusal exists); the no-ops
(negligible); Card BUS reads for the live unit (THEIRS lists took 20-25 ms of the card a frame with the
ring read in place vs 15 ms copied; cached pages ~1.7x per draw vs WC, THEIRS rhost5/8/9; the ring is
read ~once/frame so the bus cost is bounded, but pieces 3/4 many-times access is the risk, B P1-5). This
is a REAL added card-time cost; the net frame win is the CPU-side asking/guard/compare removal minus this
bus cost. THE FALLBACK COST (A P2-9): the copy-out let-go wait up to ~5 s (shadow.rs:1766) + the
title-store wait up to ~1 s (watch.rs:6799-6817), rare (a refusal/regression), not per frame.

CACHING CHOICE: CACHED (PAGE_READWRITE) default, because OUR translation reads the ring on the CPU
(descriptor translation, THEIRS rring7; WC CPU reads crawl ~40 MB/s, a MEASURED PCIe cost fact the route
avoids by keeping the pool in PC memory). Cached costs the card ~1.7x per draw (THEIRS); the net is still
better on their line. The ~1.7x on OUR card is U_Lim until the card-meter A/B (B P1-10). A WC option is
counted, NOT default (only viable if every CPU reader of the ring is redirected off it, a separate
I_Lim step). MEM-A17 may be MEM-A8-correct (A P2-2); S1 reads the reserve-time protect.

THE MS BAR (B P1-1, pre-registered before S2): the pool's asking + guard + compare share measured by S1
must EXCEED 1.5 ms before S2 is worth a run (against the ~1.2 ms noise floor; a 25-40 s x4 ABAB resolves
~0.8-1.2 ms, WORKBOARD 16:53). If the pool's share is under ~1 ms, one shop A/B cannot resolve it and S2
is not worth a run on the shop alone. HONEST PAYOFF: UNMEASURED; S1 + the resolved A/B decide.

## 6. STAGES (one commit each, behind the switch, count-only first; S2/S3 REVISED)

S1 COUNT ONLY (BUILDABLE; `VICTORY_RING_SUB_COUNT=1` + `VICTORY_RING_BOOK=1` + `VICTORY_POOL_COUNT`
brought from build-ringbook 182f46ffe). No behaviour change.
- Files: xmem.rs (reservation candidate capture + diag; split/commit/map/protect/free census hooks,
  count only), placering.rs (census book, counters, line), ringhook.rs + ringbook.rs (extend writer
  coverage, count only; the live-route reader-recording point + the write-before-fence counter,
  count-only), shadow.rs/host.rs (pool share of guard/asking/compare/copy, read census), pace-count +
  event ladder (run-ahead, done-signal honesty).
- Counts (the original set PLUS the revision's additions): the ACTUAL reservation shape/site/size at
  1e8649f/1e86440 (raw kind/flags/protect/base-null/placeholder; resolves the 0xb900000-vs-0xae00000
  U_Lim); the reserve-time cache protect (decides the MEM-A17 label, A P2-2); the five-piece split
  offsets/protects; map/remap/unmap/alias rates + content-bearing source pages; CopyPageMappingsX whose
  source/destination lies in the pool (A P1-4, the tiled-heap alias path placepool::map_event misses);
  DirectStorage destinations over pool pages: virtual address vs page number (A P1-7); VirtualProtect
  reachability on the pool by caller module (A P1-2); XMemVirtualQuery on the pool (A P2-4);
  protect/release/decommit calls; the pool's share of guard faults / asking ms / compare ms / copy MB;
  OUR CPU reads of the pool by kind; writer coverage (book vs guard faults, per-path positive controls);
  run-ahead depth + event ladder rungs; the hook cost; the cached-shadow window (a copy made before the
  placement, section 2 step 6).
- THE INSTRUMENT-LIVE MATRIX (B P1-3): every zero counter needs a positive at the same spot (the OFF arm
  shows it above 0, or a calls-seen counter above 0). Named per counter in section 7.
- THE ROAD LADDER RUN (B P1-8): a road count run (ladder + run-ahead, recorder on, live arm OFF) is an
  S1 output / S2 gate. A shop-only ladder cannot clear S2.
- THE RelevantDone IDENTIFICATION PROCEDURE (B P1-7): run it; output a candidate signal validated by the
  injected early-done control, or an honest refusal.
- S1 DOES NOT decide pieces 3/4 (B P1-5): the CPU census (readcensus counts OUR reads; guard faults count
  the title's CPU writes; PB-13 hides GPU traffic) CANNOT see a many-times shader access. S1 defaults
  them REFUSED and NAMES the GPU-side probe (a diagnostic compute pass counting accesses, or a card-meter
  A/B of one live piece against a copied piece) with a numeric threshold (the piece's live access must
  cost the card less than X ms/frame at the measured cost per access, else refuse). That probe is a
  separate diagnostic arm, not the CPU census.
- Must-fail: MC2 (coverage: SYNTHETIC injected events fed to the book or a separate canary arm, NEVER a
  live guest write in the count arm, B's "is S1 count-only" exception 1), MC3 (off inert). Positive: a
  deliberately aliased page counted; a known write booked; each counter's instrument-live positive.
- Exports: the ledger region ids (Piece records) + the writer/region map the book needs (4.1).
- Integration scheduled (B P2-6): placepool.rs brought from build-ringbook (182f46ffe) for the census;
  VICTORY_GPU_RO_LEAVES (max/substrate-wire 32b6f0f8f) is MOOT for a placed range and NOT relied on for
  the GPU-writable put-back answer (the general title-wins merge is); name the branch + conflict risk
  when joining. check.py NO NEW FAILURES; one commit; MAX reads; independent review before any run.

S2 THE SMALLEST BEHAVIOUR CHANGE, REDESIGNED (`VICTORY_RING_SUB=1`): the live unit is the REGISTERED
BUFFER (ring+3+4) as ONE committed host region (or the whole 0xb900000 reservation), NOT the ring alone
(B P0-1). Replace the unit's placeholder sub-range(s) with one committed host region (the make at the
reservation, or the per-piece make-before-no-op for pieces 0/1), no-op its split/commit/map/protect/
plain-release, open one heap, serve it live; guards/asking/copy/land removed for THAT UNIT ONLY. Report
GRADUATED-BY-SUBSTITUTION (LEARNED by=Substitution, no book). The copy-out fallback (section 2) + retained
slices + per-region REGRESSED at the registered-buffer granularity (MC11).
- GATED on S1: alias/content/CopyPageMappingsX/DirectStorage answers safe (else refuse/copy-in); the
  PREVENTING mechanism (honest-done cure/hold) in; the EPOCH WITNESS (epoch_violations=0 +
  write_before_fence=0 + the GPU readback canary arm clean, each with its injected control, section 3);
  the ROAD ladder 0 confirmed hazardous reuse; the pieces 3/4 BUS-COST PROBE admitting live serve (else
  the registered buffer is NOT substituted, stays old-shape, and the ring does not gain the direct read);
  the MS BAR (pool asking+guard+compare > 1.5 ms). NOT built blind.
- If the bus probe refuses 3/4, or the epoch is dishonest with no cure, or the share is below the bar,
  S2 ships COUNT-ONLY / refused live serve (I_Lim cost verdict, NOT impossibility).
- Files: xmem.rs (the corrected window step 1, split no-op step 2, make-before-no-op 1b/step 3, map
  no-op + copy-in step 4, VirtualProtect export only-on step 5, plain release/decommit no-op, scatter
  per-address), placering.rs (make/holds/book/wanted/retained slices/refusals/copy-out fallback),
  inplace.rs (reused), shadow.rs (placed serve precedence over the whole key, L0 skips the placed range,
  the cached-shadow window counted), ringhook.rs/ringbook.rs (the observer hooks + the live-route reader
  point + write-before-fence the coverage gate reads).
- Must-fail: MC1 (window), MC3 (off byte-identical incl the export), MC4 (registered-buffer coverage +
  one allocation + the LIVE-READ canary), MC5 (no-ops + calls-seen + wrong-export), MC6 (the epoch
  witness), MC7 (put-back, the UB=0 arm), MC8 (content map), MC9 (cache property), MC10 (alias), MC11
  (per-region fallback), MC12/MC13 (co-owned ledger gates). Positive: the card reads the title's bytes
  live byte-exact at bias (the GPU readback canary); asking ms for the unit = 0; guard faults in the
  unit = 0; put-back 0.00 MB/frame; each zero's instrument-live positive.
- check.py NO NEW FAILURES; one commit; independent review of the joined diff; MAX reads before run.

S3 DESCOPED / RESEARCH (NOT built until S2's whole-buffer serve is judged):
- THE PER-RANGE SERVE (the finer granularity the user's chip-away hope needs): a lookup keyed by the
  RUN's range, not the buffer key, so a run inside the substituted range is served live while a run
  crossing it still copies. A REAL code change with its own correctness burden (I_Lim): the cached
  shadow (entry.shadow / quick_find / buffers_read) must become range-aware (never reused for a range it
  does not cover); a crossing run copies; partial overlap fails closed (PB-3/PB-11). NAMED tests:
  contract_pb15_14_a_run_inside_the_substituted_range_is_served_live,
  contract_pb15_15_a_run_crossing_the_range_still_copies,
  contract_pb15_16_a_cached_shadow_is_not_reused_for_a_range_it_does_not_cover. DESCOPED from S2; it is
  the only route to ring-alone-live-while-3/4-copied, and it is NOT a wall, just unbuilt.
- THE WHOLE-BLOCK END-STATE (0xb900000 one region) once every piece is admitted; its fallback is the
  whole block (one ledger region), stated honestly (no per-piece fallback inside it, A P1-10).
- Graduate pieces 0/1 (GPU-RO, separate region); the instruction-book route learns the regions that STAY
  guarded (refused registered buffer, non-pool CPU-written) through BOOK-LIVE -> SHADOW -> LEARNED
  by=Book; the PB-13 floor bounds it. The ROAD picture check (user eye, recorder) and the resolved A/B at
  shop AND a card-bound spot gate each graduation. The submit thread is NOT idle at this end-state (0c).
- One commit per stage; switch-gated; default off; check.py; independent review; MAX read.

## 7. MUST-FAIL CONTROLS (at least one per claim; the instrument-live matrix; co-owned ledger gates)

Every zero counter has a positive at the same spot (B P1-3): the OFF arm shows it above 0, or a
calls-seen counter above 0. A zero without one proves nothing.

- MC1 (the CORRECTED window enforced): a flags-7 32-bit request returns a base with exclusive end
  <= 2^32 (contract_mem_07_a_32bit_request_returns_below_4gib; FAILS under the old (1<<32) floor). A
  forced-high allocation is refused + freed. Positive: a non-32-bit request may land above 4 GiB but
  below 2^37 (the window is flags-driven); l0_span_allowed admits the substituted span (l0_span.rs:
  100-108). The card-side by-address half (above 2^37 reads zeros) is THEIRS/U_Lim; the local must-fail
  is the address-bound predicate + the LIVE-READ canary (B P2-2), not a claimed local by-address probe.
- MC2 (writer coverage REAL): inject a premature reuse / write on EACH hooked path (SYNTHETIC events in
  the count arm) -> the book MUST report it. A neutered hook -> the independent GPU readback canary FAILS
  while the book reports 0 = coverage gap. Positive: a known write/alias counted; the calls-seen matrix.
- MC3 (old path byte-identical, switch off): nothing substituted/opened/no-oped/counted; the reservation
  is a placeholder, the five pieces split, map creates views/private runs, protect/free go to the host.
  INCLUDING: no VirtualProtect export installed off (mc3_off_installs_no_protect_export, A P1-2).
  Must-fail if the gate is gone (the placeonion off-test pattern, placeonion.rs:736).
- MC4 (one allocation + the REGISTERED-BUFFER coverage + the live read): private_whole passes; a
  two-allocation span refuses (inplace.rs:1625).
  contract_mc4_14_the_registered_buffer_resolves_placed_only_when_the_placement_covers_it: a ring-only
  placement serves NOTHING for the registered key (FAILS the old "start with the ring" S2); a ring+3+4
  placement serves at bias 0xb00000. The LIVE-READ canary (title writes a known pattern, a shader reads
  it into a readback buffer, the CPU compares EXPECTED bytes) proves the card reads the title's bytes
  live (B P2-2; the existing inplace.rs:2207 card canary is a COPY canary, not this).
- MC5 (no-op split/protect/map/release): the split returns success with NO host call; protect returns
  the guest's previous protection; map returns address with no views/private runs; a plain release keeps
  the region + class. Must-fail: a real host VirtualFree PRESERVE / VirtualProtect / release on the
  committed region under the STANDING heap fails (error 87) -> proves the no-op is needed. ADD a
  calls-seen counter (the no-op was REACHED, not just "0 host calls") and a wrong-export control (the
  title calls VirtualProtect; OUR export answers, B P2-3).
- MC6 (the EPOCH WITNESS, section 3): contract_pb18_20_an_early_origin_tick_makes_the_live_arm_refuse
  (FAILS under retrospective-count admission); contract_pb18_21_an_in_place_rewrite_of_a_held_chunk_is_
  counted (FAILS today, the write-before-fence counter is new); contract_pb18_22_the_live_route_records_
  its_reader (FAILS with reader=0 on the live route); contract_pb18_23_the_gpu_readback_canary_sees_a_
  stale_live_read (FAILS on an injected reuse, PASSES with honest done);
  contract_pb18_24_relevant_done_is_identified_not_presumed (FAILS if the ladder assumes the consuming
  fence). The injected early-done take/give-back positive (model ringbook.rs:714/729) MUST raise
  epoch_violations. Must-fail: (c) admitted on a retrospective count without a preventing mechanism; a
  re-take before the reader's fence; a title write to a read byte while held; a check-then-protect gap.
- MC7 (put-back removed): a GPU-RO unit served live is never fetched/landed; put-back 0.00 MB/frame.
  SPECIFY THE ARM (B table): the must-fail needs UNIFIED_BACK=0 (with unified_back=1 the put-back is
  already absent, so a 0 proves nothing). The OFF/UB=0 arm shows the put-back (title V1 sent, V2 after
  execution, land leaves V1 = lost write). Positive: a non-RO piece outside the pool still lands a real
  shader write via the title-wins merge.
- MC8 (content-bearing map): a map whose source pages hold non-zero committed bytes read before rewrite
  -> the bare no-op loses them (FAILS). Copy-in (lowprivate.rs:435-441) or refuse fixes it. Positive: a
  fresh zero page map no-ops safely; the maps-seen count above 0.
- MC9 (cache attribute, PROPERTY ONLY, B P1-10): the region has ONE cache attribute (cached default); no
  section view opened in place. The ~1.7x card COST is NOT a unit test; it moves to the judgement plan's
  card-meter A/B (cached vs WC on OUR card), THEIRS/U_Lim until measured.
- MC10 (alias refusal, PB-2/MEM-A16): a pool page shown at a second address (INCLUDING a CopyPageMappingsX
  destination, A P1-4) forces refuse/give-back; no second live home resolves. Must-fail if an aliased
  page stays in the private pool. Positive: the alias count above 0 on the injection.
- MC11 (PER-REGION fallback at the LEDGER granularity, never global; A P1-10, B P1-6):
  contract_mc11_14_a_refusal_on_one_region_leaves_the_others_substituted: a refusal on the registered-
  buffer region falls back THAT region (copy-out + release + re-reserve + re-map), reports REGRESSED,
  and pieces 0/1 + non-pool regions keep their state. Must-fail: a global fallback re-guarding other
  regions. The fallback unit is the registered buffer (one region), NOT a single piece inside it (B
  P0-1); the whole-block end-state is one region whose fallback is the whole block, stated honestly.
  contract_pb12_13_a_title_write_survives_a_region_fallback (A P0-1): write V, force REGRESSED, assert V
  at the title address AND through the re-mapped views (FAILS under the bare release; PASSES under
  copy-out). contract_pb11_15_a_fallback_re_reserve_is_serialized_and_retains_its_slices (A P1-8): FAILS
  if the re-reserve races or the slices are dropped.
- MC12 (PB-13 floor, CO-OWNED with the ledger): contract_ledger_gpu_written_region_refuses_book_
  graduation: a graduate call refuses by=Book when gpu_written(region). contract_pb13_14_a_gpu_written_
  piece_is_not_admitted_by_the_cpu_census (B P1-5): FAILS if readcensus/guard faults alone admit pieces
  3/4. Must-fail: a book-only graduation of a shader-written region; an undeclared landing.
- MC13 (substitution graduates WITHOUT a book, CO-OWNED): contract_ledger_substitution_refuses_non_gpu_ro_
  without_bus_probe: a graduate call refuses by=Substitution when gpu_ro(region) is false AND the bus
  probe has not admitted it; refuses by=Substitution for the registered buffer unless the placement
  covers the whole key. contract_ledger_config_learned_without_proof_is_refused (the ledger's A-P0-3):
  a config-set LEARNED/SUBSTITUTABLE without the runtime gate is refused (A P1-9). Must-fail: a book
  demanded for a region the substitution graduates; guards left armed on a substituted GPU-RO region.
- THE GPU-WRITABLE PIECE PUT-BACK (A P0-2): contract_pb12_14_a_title_write_after_a_live_fill_survives_
  the_landing: V1, fill, V2 after fill, land; V2 MUST survive. FAILS under the struck hybrid card-fill +
  GPU_RO_LEAVES-only guard (3/4 are GPU-writable, not skipped). PASSES under the general title-wins merge;
  and the chosen disposition (no hybrid: all-live or all-old-shape) means the live-fill premise never
  occurs, the refused buffer stays on the old guarded copy path where the existing merge protects V2.
- THE MAKE-BEFORE-NO-OP (A P1-3): contract_pb17_14_a_store_into_a_substituted_piece_after_its_commit_
  succeeds: FAILS under the literal step-3 no-op (the piece stays PAGE_NOACCESS, the first store faults);
  PASSES when the make ran at the commit (before xmem.rs:168).
- THE PLAIN RELEASE (A P1-1): contract_pb11_14_a_release_inside_a_substituted_region_keeps_the_region_
  and_its_class: FAILS today's order (records cleared at xmem.rs:2721-2731, host 87 at :2737, title sees
  a failed free); PASSES when the no-op keeps the region + class + counts.
- THE PROTECT *old (A P1-2): contract_mem_10_14_protect_returns_the_guests_previous_protection: FAILS
  with *old always RW; PASSES with the tracked asked protection. Positive: a non-pool protect reaches host.
- THE SCATTER (A P1-12): contract_mem_19_14_a_scatter_filters_pool_pages_per_address: a scatter mapping
  one pool page + one tiled-heap page no-ops ONLY the pool entry; FAILS under a whole-call no-op (the
  second page unmapped).
- THE CONTENT MAP (A P1-5): contract_mem_14_14_a_map_shows_the_pages_it_maps: fill the page, map it, read
  it through the pool; FAILS under the bare no-op (zeros); PASSES with copy-in.
- THE PAGE-MAPPING COPY (A P1-4): contract_mem_22_14_a_page_mapping_copy_of_a_pool_page_shows_the_pool_
  bytes: the destination resolves to the pool's bytes or the block refuses; FAILS if the tiled heap shows
  zeros/wrong backing.
- THE STORAGE PAGE NUMBER (A P1-7): contract_wt_22_14_a_page_number_storage_write_is_visible_at_the_pool_
  address: FAILS under the bare no-op (the pool keeps zeros); PASSES with the completion copy-in
  (lowprivate::write pattern, lowprivate.rs:490-526). Positive: a virtual-address destination already lands.
- THE AB ARMS (B P1-2): mc_ab_arms_differ_only_by_the_route_switch: env.txt of every arm differs ONLY by
  VICTORY_RING_SUB (my-settings.txt aside for BOTH, the same substrate switches explicit in both, the
  diagnostic switches identical). FAILS if the OFF arm lacks the substrate the ON arm has.
- THE CARD-BOUND SPOT (B P1-4): mc_ab_includes_a_card_bound_spot: the judgement plan runs a matched-draws
  A/B at the shop (CPU-bound) AND a heavy/card-bound spot, plus the card meter. FAILS if only the shop is
  run and the route is declared shippable.
- THE S2 BAR (B P1-1): contract_s2_bar_pool_share_below_threshold_refuses_the_run: a run queued with the
  pool's asking+guard+compare share below 1.5 ms is refused/void.
- THE ROAD GATE (B P1-8): mc_s2_gate_requires_a_road_ladder: S2 is refused without a road ladder run
  showing 0 confirmed hazardous reuse.

## 8. WHAT COULD KILL IT (concrete sequences, smallest fix, limitation class; re-labelled)

- K1 CPU reads the ring in CARD memory -> 800+ ms frames (THEIRS barup5/rring7). A MEASURED PCIe cost
  fact (~40 MB/s CPU-mapped VRAM read), hardware in nature; NOT a limitation this route meets (the pool
  is HOST PC memory). Handled by construction.
- K2 Allocation outside address_range(flags) or >= 2^37 -> a 32-bit request truncated, or shaders read
  zeros above the directory reach (THEIRS rhost2/3). I_Lim (one argument to the allocation; the directory
  reach is OUR shader emit's limit, TITLE_TOP_BITS=37, widen-able at cost). Fix: address_range(flags) ∩
  below-2^37 ∩ 2 MiB alignment, refuse + free if outside (MC1). Handled.
- K3 Title runs ahead (clock-tick origin/flip, throttle 0) -> reuses a ring slot before the card reads it
  -> road quilt. I_Lim (our pacing/done-signal honesty) + U_Lim (run-ahead depth unmeasured). Fix: honest
  done signals (settle/done-ladder) OR a run-ahead bound (GX-A23 hold, sign-off) OR prove the reuse is
  keyed on a fence we honor. Gate the live arm on the witness + road check (MC6). NOT H_Lim; keep attempting.
- K4 A missed writer (second allocator, transform job, record filler, areas, slot pools, chunk users) ->
  book blind -> epoch unproven. I_Lim (hook coverage). Fix: the full set + per-path positive control +
  the GPU readback canary cross-check + the write-before-fence counter (MC2/MC6).
- K5 A map no-op loses content-bearing pages. U_Lim (whether pool pages carry content at map; THEIRS
  mapped once). Fix: S1 counts; copy-in (lowprivate.rs:435-441) or refuse (MC8). Not a wall.
- K6 VirtualProtect / release / decommit on the pool under a STANDING heap -> error 87. I_Lim (RE-LABELLED
  from H_Lim: lowprivate::back PROVES the pages can go back to a placeholder after the heap is let go,
  lowprivate.rs:272/304; error 87 holds only WHILE the heap stands). Fix: no-op protect (step 5); no-op
  plain release/decommit keeping the region + records (A P1-1); the copy-out fallback lets the heap go
  first (A P0-1). The old "never a per-piece PRESERVE" claim is WITHDRAWN (W1).
- K7 Put-back landing overwrites newer title writes (RING-PUTBACK-1). I_Lim. Fix: the placed serve removes
  fetch/land for the served unit; a refused-live unit stays old-shape with the GENERAL title-wins merge
  (NOT GPU_RO_LEAVES, A P0-2); the in-region hybrid is STRUCK. Removed by construction for a placed range.
- K8 Double heap (L0 opens the unit too). I_Lim. Fix: the placed serve takes precedence; try_open_low_l0_dma
  skips the placed range; the cached-shadow window counted (section 2 step 6).
- K9 An aliased pool page (shown elsewhere, INCLUDING CopyPageMappingsX). I_Lim/U_Lim (alias rate
  unproven). Fix: S1 counts (incl the page-mapping copy path); refuse/give-back if any (MC10).
- K10 The substitution answers the reservation but the registration/commit expects a placeholder. U_Lim.
  Fix: S1 confirms; the make-before-no-op ordering (A P1-3); the commit no-op returns base; refuse on a
  shape mismatch.
- K11 One-time open cost / resident memory over budget. I_Lim. Fix: budget refusal, counted; ~50 ms open.
- K12 The watch silent at whole-pool scale (only for a residual copy arm). U_Lim. The direct read needs no
  watch. Not a wall for this route.
- K13 A GPU-writable piece (3/4) served live in host is read/written MANY times a frame -> bus crawl
  (THEIRS 1e1d4db in host 91-100 ms). I_Lim/U_Lim (access frequency unmeasured; the CPU census CANNOT see
  it, B P1-5). Fix: the GPU-side bus probe measures it; REFUSE live serve for a many-times piece (the
  registered buffer then stays old-shape, the ring does not gain the direct read); the copy route keeps
  declared landings + the title-wins merge (PB-13). Per-region refusal (MC11).
- K14 The ledger/book interface mismatches. I_Lim. Fix: the shared Piece-record region id, the co-owned
  states (0c), per-region fallback at the registered-buffer granularity (MC11), the co-owned gate
  assertions (MC12/MC13), substitution graduates only after the epoch witness (MC6).
- K15 (NEW) The epoch gate is INERT on the live route: reader is set only by live_pages (the copy path),
  so on a substituted unit reader=0 and epoch_violations never fires; an in-place rewrite of a held chunk
  is neither take nor give-back. I_Lim. Fix: the live-route reader-recording point + the write-before-fence
  counter + the GPU readback canary (section 3, MC6). Without it the gate is a blind zero.
Every limit is I_Lim or U_Lim except PB-13 (the ONLY H_Lim, handled by exclusion). None declared
impossible; parked branches are parked for cost/risk/unknown (the hard rule; G-5/OP-6 were I_Lim and are
broken by this route).

## 9. In-game judgement plan for MAX (agents never launch or wait on a run)

ONE exe (the substrate + placering substitution + the extended writer hooks + pace-count + the done-signal
cure/done-ladder as available), ONE A/B per graduated unit. MAX builds the joined exe after the
independent review and reads the diff; agents hand back switch-gated branches, never launch or wait.
- SPOTS (B P1-4): SHOP FRONT [-2029.14, -5326.99, 5.98, 0], noon, 256 lists, save data-9376 (the CPU-side
  fps bar) AND a HEAVY/card-bound spot at matched draws (the route's cost is card-side; a shop win can
  become a loss in a card-bound scene). Matched draws within 5%. ABAB interleaved, first phase = all new
  switches off. Recorder on, save backed up, fresh byte copy of the exe per launch. Stop when answered.
- ARMS (B P1-2): OFF (VICTORY_RING_SUB unset) vs RING (=1). MOVE my-settings.txt ASIDE FOR BOTH ARMS and
  set the SAME substrate switches explicitly in both, so the ONLY difference is VICTORY_RING_SUB; check
  env.txt of every arm. Stack the diagnostic switches IDENTICALLY in both (RING_BOOK, PACE_COUNT,
  POOL_COUNT, PLACEMENT_BOOK). Measure the hook cost separately (hooks off vs on). The GPU readback canary
  is a SEPARATE arm, never the measured arm.
- LOG LINES / COUNTERS that answer it (each with its instrument-live positive, B P1-3):
  * placement book: the unit substituted (site 1e8649f), asks served > 0, whole=true, one heap; refusals
    counted (NotRing/HostRefused/OutsideAddressRange/Aliased/EpochUnproven/BusCostRefused).
  * pool census: guard faults in the unit = 0 (OFF arm > 0); asking ms for the unit = 0 (OFF arm > 0);
    map/split/protect/release no-ops calls-seen > 0; alias/unmap/remap/CopyPageMappingsX/DirectStorage
    counted; content-bearing maps = 0 (maps-seen > 0).
  * ring book coverage: missed = 0 with every per-path positive fired; epoch_violations = 0 +
    write_before_fence = 0 (the injected early-done positive fired); the GPU readback canary clean (the
    injected stale-read control fired); canary FAIL while book 0 = coverage gap, route closed.
  * event ladder: CONFIRMED hazardous reuse = 0, source-read-after-done = 0; run-ahead depth; the ROAD
    ladder run present (B P1-8); RelevantDone identified or the arm refused.
  * L0_RING: put-back 0.00 MB every frame (the UB=0 OFF arm shows it > 0), ring fetched ~0; the 'share 0%'
    print bug (host.rs:7483-7515) fixed first.
  * ledger: per-region state (the co-owned UNLEARNED/BOOK-LIVE/SHADOW/LEARNED/REGRESSED); which units
    graduated by=Substitution vs by=Book; REGRESSED events (copy-out fallback, per region); the per-unit
    bus cost (the GPU probe) for 3/4; the submit-thread ms breakdown (the honest bound).
  * frame line: ms_per_frame, draws_per_frame, us_per_draw, preparing_ms, prep_copies_ms, copy_back_ms,
    gpu_wait_ms; the CARD METER (bus read time for the live unit) at BOTH spots.
- ROAD picture check MANDATORY (the quilt is a road phenomenon; shop speed cannot show it): user eye,
  recorder, the road spot, live arm on. The put-back removal is not a picture claim by itself.
- DECISION: a resolved win = the matched-draws CI excludes 0 at the shop AND no card-bound regression at
  the heavy spot, the road picture clean, coverage 0 missed with positives, put-back 0, the epoch witness
  clean. The ms bar (pool share > 1.5 ms) gates whether S2 is worth a run at all. If the epoch is
  dishonest or the bus probe refuses 3/4, the live arm is GATED/refused, not shipped; the count + substrate
  stages still hand back. Coz prep_copy + ask on/off for the causal lever; Coz cannot speed a card-bound
  wait, so the bus-read cost needs an intervene A/B, not a Coz null.
- THE MISSING-LINE GATE: the exp json carries the log filter + each count's target; the run script greps
  the first 60 s for each expected line and STOP-RUNs (void) if one is missing.

## 10. Limitations register (RE-LABELLED per the conductor's rule: PB-13 the ONLY H_Lim)

- H_Lim (the ONLY one): GPU DMA writes bypass the CPU dirty bit (PB-13, MEASURED). Handled: GPU-RO served
  live, no landing; a GPU-writable landed piece keeps declared landings + compare + the title-wins merge;
  a GPU-written region never graduates by CPU book alone (MC12).
- I_Lim (RE-LABELLED from H_Lim): a host heap span must lie in ONE allocation (PB-6, MEASURED software+
  card). A host API-shape rule, satisfied by construction (one committed region); OpenExistingHeapFrom-
  Address1 takes parts (inplace.rs:18-22), so a different open shape exists. Handled.
- I_Lim (RE-LABELLED from H_Lim): a heap open on pages forbids decommit/release/protect WHILE IT STANDS
  (error 87, MEASURED). lowprivate::back PROVES the pages go back to a placeholder after the heap is let
  go (lowprivate.rs:272/304). Handled: no-ops + the copy-out fallback lets the heap go first.
- I_Lim (RE-LABELLED from H_Lim): the by-address shader directory reads zeros above 2^37 (THEIRS rhost2/3;
  OUR TITLE_TOP_BITS=37 emit limit, xmem.rs:117). A host choice widen-able at cost. Handled: the corrected
  window keeps the 32-bit pool below 4 GiB < 2^37.
- MEASURED PCIe cost fact (NOT a route limitation, avoided by construction): CPU reads of card memory
  crawl (~40 MB/s, THEIRS 814 ms). The pool is HOST PC memory, so the route never meets it. Kept honest as
  a hardware cost fact, not declared a route H_Lim.
- I_Lim: our substrate makes the pool a placeholder + per-map allocations (the G-5 root cause). This design
  changes it. G-5/OP-6 were I_Lim, broken by this route, never H_Lim.
- I_Lim: our completion signals (clock-tick origin/flip at throttle 0) let the title run ahead. The settle
  cure / done-ladder / hold removes it; sign-off for a pacing default change.
- I_Lim: our writer hooks are partial (paths 1-5); the full set (6-11) must be added for coverage.
- I_Lim: the put-back landing (RING-PUTBACK-1). Removed by the placed serve; the title-wins merge for any
  landed piece.
- I_Lim: the epoch gate is inert on the live route without the reader-recording point + write-before-fence
  counter + GPU readback canary (K15). Added by this revision.
- I_Lim: the per-range serve (finer granularity) is unbuilt; the smallest live unit is the registered
  buffer. Descoped to S3 research, not a wall.
- U_Lim: the actual reservation shape/site/size in OUR build (0xb900000 vs 0xae00000). S1 resolves.
- U_Lim: the pool's alias/unmap/remap/content-map/CopyPageMappingsX/DirectStorage-form rates. S1 counts.
- U_Lim: the title's run-ahead depth on the ROAD and which done signal authorizes reuse (RelevantDone).
  S1's road ladder + identification procedure.
- U_Lim: the pieces 3/4 GPU bus cost (the CPU census cannot see it). The GPU-side probe.
- U_Lim: the pool's exact asking/guard/compare ms share and the live bus-read cost at shop AND a card-bound
  spot; the ~1.7x cached cost on OUR card. S1 + the resolved A/B + the card meter.
- U_Lim: whether OpenExistingHeapFromAddress on the substituted block behaves identically on OUR driver/
  adapter; whether a DLL calls VirtualProtect on the pool. A probe / S1 counts.

## 11. What this design does NOT do
- It does not move the ring or patch title globals; it does not put the pool in card memory.
- It does not build a per-flight snapshot (a copy defeats the win); the epoch is discharged by fenced
  reuse + honest done signals + the witness, gated on the ladder/coverage/road check.
- It does not make aliased pages coherent in a private pool (PB-2 refusal).
- It does not build the live serve blind: S2 is gated on S1's coverage + epoch witness + bus probe + ms bar.
- It does not graduate the RING ALONE through the existing placed serve (the smallest live unit is the
  registered buffer, B P0-1); the per-range serve that would allow it is DESCOPED to S3 research.
- It does not keep a card-copy hybrid inside a substituted region (STRUCK, A P0-2); a refused-live unit
  stays WHOLLY on the old guarded copy path with the title-wins merge.
- It does not use a bare release+re-reserve fallback (WITHDRAWN, A P0-1); the copy-out sequence preserves
  the bytes.
- It does not answer a 32-bit request above 4 GiB (the old window WITHDRAWN, A P0-3).
- It does not remove the existing placeonion/ring-host/garlic gates (kept default off, harmless).
- It does not touch the 1e1d03e texture block or the 1e1d4db shader-written-many WC pool (separate levers).
- It does not copy, merge or credit the reference code (IDEAS-ONLY, re-implemented behind our switch).
- It does not design the learning ledger or the instruction book; it CONSUMES the co-owned states and
  names the interfaces (0c, 4.1), co-owning the MC12/MC13 gate assertions.
- It does not promise an idle submit thread (0c honest bound).
- It does not graduate a GPU/DMA-written region by the instruction book alone (PB-13 floor).
- It does not declare anything impossible; PB-13 is the only H_Lim, every other limit I_Lim/U_Lim.
- It does not build, run, push or create an exe. Design only; a second refute, then MAX reads, then stages.

## 12. ANSWERS TO REFUTES A AND B (the closure table: every P0/P1 -> answer -> named FAILING test + must-pass)

This section is the audit trail. Each row names the finding, the answer (with the body section that
carries it), the named test that FAILS under the old design, and its must-pass counterpart. "Co-owned"
marks a test shared with the ledger design (INSTRUCTION-BOOK-DESIGN-1 revision 2).

### The five P0s

| # | Finding | Answer (body) | Named FAILING test (fails under the old design) | Must-pass counterpart |
|---|---|---|---|---|
| A P0-1 | REGRESSED fallback releases the sub-region with NO copy-out, losing live bytes; the "per-piece preserve is error 87" claim is wrong | The copy-out sequence (S2 fallbacks): let heap go + wait flights, RO window, COPY OUT into the section pages, MEM_RELEASE\|PRESERVE, re-map views+guards, retained slices, serialized under PHYSICAL; error-87 claim WITHDRAWN (W1) | contract_pb12_13_a_title_write_survives_a_region_fallback (write V, force REGRESSED, V lost under bare release) | Same test PASSES under copy-out (V at the title address AND through the views); positive: COPIED_OUT > 0, heap let go before release (no 87) |
| A P0-2 | A refused-live piece on a card fill keeps the RING-PUTBACK-1 lost write; GPU_RO_LEAVES skips only GPU_RO so 3/4 uncovered; the in-region hybrid has no view/guard/watch | STRIKE the in-region hybrid (S0b, S2 step 6, S3 put-back): a refused-live registered buffer stays WHOLLY old-shape (views+guards+watch+the GENERAL title-wins merge); an admitted unit serves 3/4 live (one coherent copy, no landing); GPU_RO_LEAVES moot for placed, insufficient for GPU-writable landed | contract_pb12_14_a_title_write_after_a_live_fill_survives_the_landing (V1, fill, V2, land; V1 over V2 under hybrid+GPU_RO_LEAVES) | V2 survives under the title-wins merge; the no-hybrid disposition means the live-fill premise never occurs (the refused buffer is old-shape, existing land suite protects V2) |
| A P0-3 | The make window (1<<32,(1<<37)-1) answers a flags-7 32-bit request ABOVE 4 GiB, breaking MEM-A7 and the design's own PB-14 line | make uses address_range(flags) ∩ below-2^37 ∩ 2 MiB alignment (S2 step 1); for flags 7 = (0,u32::MAX), BELOW 4 GiB; below-4-GiB is strictly inside below-2^37 so they coexist (the 32-bit bound is tighter); old window WITHDRAWN (W3) | contract_mem_07_a_32bit_request_returns_below_4gib (base >= 4 GiB under the old floor) | Exclusive end <= 2^32; positive: a non-32-bit request may land above 4 GiB below 2^37; l0_span_allowed admits the span |
| B P0-1 (=A P1-11) | The ring-only substitution is INERT: lookup_with asks placed_for for the WHOLE registered buffer; placed_for needs start+len <= end; pieces 3/4 cannot be deferred inside it | Accept WHOLE-REGISTERED-BUFFER granularity (S0b honest granularity, S6 S2): the live unit is ring+3+4 (or the whole reservation); pieces 0/1 separate; the per-range serve is NAMED + DESCOPED to S3 research (I_Lim); the ring-alone S2 WITHDRAWN (W4) | contract_mc4_14_the_registered_buffer_resolves_placed_only_when_the_placement_covers_it (a ring-only placement serves nothing, asks served = 0) | A ring+3+4 placement resolves placed_for at bias 0xb00000, Shadow::placed made (card None, NOT_WATCHED), asks served > 0; per-range tests (descoped): contract_pb15_14/15/16 |
| B P0-2 | The epoch gate has NO witness on the live route: MC6's canary needs a destination direct-read lacks; the L0 prompt canary tests COPY + stalls submit; epoch_violations rises only on take/give-back so an in-place rewrite reads 0; (verified) reader is set only by live_pages so it stays 0 on the live route | The witness plan (S3): epoch_violations PRIMARY + injected early-done positive; the LIVE-ROUTE reader-recording point; the write-before-fence counter; the GPU-side readback canary arm (expected bytes, separate arm); PROSPECTIVE admission (a preventing mechanism, not a count) | contract_pb18_21_an_in_place_rewrite_of_a_held_chunk_is_counted (counter 0 today); contract_pb18_22_the_live_route_records_its_reader (reader=0 on live); contract_pb18_23_the_gpu_readback_canary_sees_a_stale_live_read | Each counter fires on its injection; the canary FAILS on an injected reuse and PASSES with honest done; the early-done take/give-back positive raises epoch_violations (model ringbook.rs:714/729) |

### A's twelve P1s

| # | Finding | Answer (body) | Named FAILING test | Must-pass counterpart |
|---|---|---|---|---|
| A P1-1 | Plain MEM_RELEASE/DECOMMIT not no-oped; records cleared (xmem.rs:2721-2731) BEFORE the host call fails 87 (:2737) | No-op a plain release/decommit inside a held region: return success, KEEP region + class/GPU-RO/WC records, count; never clear records before a host call that can fail (S2 fallbacks) | contract_pb11_14_a_release_inside_a_substituted_region_keeps_the_region_and_its_class (records gone, host 87, failed free) | Region stands, class stands, title sees success, counted |
| A P1-2 | VirtualProtect export: reachability U_Lim; *old always RW; class not noted; not byte-identical off | Export ONLY when ON; *old = the guest's tracked previous protection; note the asked GPU protection; non-RW protect -> refuse/sign-off; S1 counts reachability (S2 step 5) | contract_mem_10_14_protect_returns_the_guests_previous_protection (*old always RW); mc3_off_installs_no_protect_export (export live off) | *old = tracked protection; off = no export; positive: a non-pool protect reaches host |
| A P1-3 | 1b step 3 no-ops the piece commit that must MAKE the region; the map no-op precedes lowprivate::make so the first store faults | MAKE at the piece commit BEFORE xmem.rs:168 (the placeholder branch top), not at :203; step-3 no-op only for an ALREADY-substituted piece; map no-op only on a made range (S2 1b) | contract_pb17_14_a_store_into_a_substituted_piece_after_its_commit_succeeds (piece stays PAGE_NOACCESS, store faults) | The make ran at the commit, the store succeeds |
| A P1-4 | CopyPageMappingsX (queue.rs:1312, the tiled-heap streaming path) not intercepted/censused; the pool source has no section backing | S1 counts CopyPageMappingsX pool hits; if nonzero REFUSE the block or define a copy-in/redirect (S2 step 4, S6 S1, MC10) | contract_mem_22_14_a_page_mapping_copy_of_a_pool_page_shows_the_pool_bytes (destination shows zeros/wrong backing) | The destination resolves to the pool bytes or the refusal fires (counted) |
| A P1-5 | Content-bearing maps have no copy-in; the no-op leaves zeros | Copy in at map time (lowprivate.rs:435-441, one-time per mapping) or refuse when a source page carries nonzero bytes read before rewrite (S2 step 4, MC8) | contract_mem_14_14_a_map_shows_the_pages_it_maps (pool shows zeros) | Copy-in shows the page bytes; positive: a fresh zero map no-ops safely, maps-seen > 0 |
| A P1-6 | Epoch admission retrospective; observer blind to a write on a still-held chunk; the 99.9% bar withdrawn | PROSPECTIVE admission (a preventing mechanism required); the write-before-fence counter; add the chunk users or prove they do not write; coverage MEASURED not proven; bar = package 4.8-6.6%/11-19% (S3, S4) | contract_pb18_20_an_early_origin_tick_makes_the_live_arm_refuse (ships on a retrospective count) | With the cure/hold in the arm is admitted AND the injected early-done control still fires the counter |
| A P1-7 | DirectStorage by page number lands in the section, not the substituted pool (keeps zeros) | S1 counts the destination form (address vs page number); for page numbers copy the page into the pool at completion (lowprivate::write, lowprivate.rs:490-526) or refuse (S6 S1, MC table) | contract_wt_22_14_a_page_number_storage_write_is_visible_at_the_pool_address (pool keeps zeros) | The completion copy-in shows the bytes at the pool address; positive: a virtual-address destination already lands |
| A P1-8 | Fallback re-reserve races; slices not retained (XMemFreePhysicalPages drops the table entry) | Serialize release/re-reserve under PHYSICAL + allocator switches; retain the last map's Slices/protection/class per piece; count a free; on a failed re-reserve fail LOUDLY (S2 fallbacks) | contract_pb11_15_a_fallback_re_reserve_is_serialized_and_retains_its_slices (race takes the freed range; dropped slices leave nothing to re-map) | Under PHYSICAL the re-reserve succeeds at the same base, retained slices re-map, bytes survive (with copy-out) |
| A P1-9 | Per-part table says SUBSTITUTABLE while the text gates | All pieces UNKNOWN until S1; SUBSTITUTABLE only when alias/content/epoch answers in AND the preventing mechanism in AND (GPU-writable) the bus probe admits; config-set disposition without proof refused (S0b table, co-owned ledger A-P0-3) | contract_ledger_config_learned_without_proof_is_refused (co-owned; a config SUBSTITUTABLE/LEARNED removes guards without the gate) | The runtime gate alone graduates; S1's disposition output starts every piece UNKNOWN |
| A P1-10 | Whole-block end-state has no per-region fallback, contradicting MC11 | State the fallback granularity per stage: the live unit is the registered buffer (one ledger region); its fallback is whole-unit copy-out; pieces 0/1 separate; "never global" = never re-guard OTHER ledger regions; the whole-block end-state is one region (no per-piece fallback inside, stated honestly) (S0b, S0c, MC11) | contract_mc11_14_a_refusal_on_one_region_leaves_the_others_substituted (a registered-buffer refusal re-guards pieces 0/1 / non-pool) | Only the refusing region falls back; the others keep their state |
| A P1-11 | Ring-only 1b inert for the registered buffer (= B P0-1) | See B P0-1: whole-registered-buffer granularity; per-range serve descoped | contract_mc4_14_the_registered_buffer_resolves_placed_only_when_the_placement_covers_it | A ring+3+4 placement serves at bias 0xb00000 |
| A P1-12 | Scatter gate must be per address, not one holds(base, n*PAGE) | Filter pool pages PER ENTRY (xmem.rs:1744 takes n addresses), return success when all were pool pages, count mixed calls (S2 step 4) | contract_mem_19_14_a_scatter_filters_pool_pages_per_address (a whole-call no-op leaves the non-pool page unmapped) | Per-address filter: the pool entry no-ops, the tiled-heap entry maps, counted |

### B's ten P1s

| # | Finding | Answer (body) | Named FAILING test / assertion | Must-pass counterpart |
|---|---|---|---|---|
| B P1-1 | No pre-registered ms bar; the quoted asking ~4.5 is THEIRS not ours | Bar before S2: pool asking+guard+compare share > 1.5 ms (vs ~1.2 ms noise floor); quote OUR asking (~2.0-2.2 ms per refute B; board medians ~3.1-3.4 ms) next to THEIRS 4.5; the pool share unmeasured until S1 (S0 header, S5, S6) | contract_s2_bar_pool_share_below_threshold_refuses_the_run (a run queued below the bar) | S1 emits the pool share; the S2 gate compares it to 1.5 ms; a below-bar run is void |
| B P1-2 | OFF arm confounds the substrate (my-settings aside only for OFF) | Move my-settings aside for BOTH arms; same substrate switches explicit in both; only difference VICTORY_RING_SUB; check env.txt; hook cost measured separately; diagnostics identical (S9) | mc_ab_arms_differ_only_by_the_route_switch (OFF lacks the substrate ON has) | env.txt diff = only VICTORY_RING_SUB |
| B P1-3 | Several blind-zero counters | The instrument-live matrix: every zero counter has a positive at the same spot (OFF arm > 0, or calls-seen > 0) (S7, S9) | Each counter's positive (guard faults/asking/put-back OFF arm > 0; maps/splits/protects/alias-checks/book-takes/submissions calls-seen > 0) | A zero is read only with its positive fired |
| B P1-4 | Shop is CPU-bound; the route costs CARD time | Add a heavy/card-bound spot at matched draws + the card meter; the shop verdict is CPU-side only, not shippable alone; the bus cost needs an intervene A/B (Coz cannot speed a card-bound wait) (S5, S9) | mc_ab_includes_a_card_bound_spot (only the shop run, route declared shippable) | Both spots run; no card-bound regression; the card meter reads the bus cost |
| B P1-5 | Pieces 3/4 bus cost NOT measurable by the CPU census (readcensus = OUR reads; PB-13 hides GPU traffic) | Default 3/4 REFUSED for live; name the GPU-side probe (a diagnostic compute pass counting accesses, or a card-meter A/B live vs copied) with a numeric threshold (X ms/frame); S1 cannot decide them (S0b, S6 S1, MC12) | contract_pb13_14_a_gpu_written_piece_is_not_admitted_by_the_cpu_census (readcensus/guard faults alone admit 3/4) | The GPU probe (or REFUSED) decides; the CPU census reports it cannot see GPU traffic |
| B P1-6 | MC11/12/13 partly ledger-level; MC11 contradicts S3 | Fallback granularity per stage (A P1-10); MC12/MC13 name the exact co-owned ledger gate assertions: refuse by=Book when gpu_written; refuse by=Substitution when !gpu_ro AND no bus probe; refuse by=Substitution for the registered buffer unless the placement covers the key; LEARNED not config-settable (S0c, S7, co-owned) | contract_ledger_gpu_written_region_refuses_book_graduation; contract_ledger_substitution_refuses_non_gpu_ro_without_bus_probe; contract_ledger_config_learned_without_proof_is_refused (co-owned) | The ledger gate refuses each; the route reports GRADUATED-BY-SUBSTITUTION only after the runtime gate |
| B P1-7 | RelevantDone PRESUMED by the ladder meant to establish it | The identification procedure: per give-back record the latest done before / earliest after; a signal that always separates give-back from reuse with none intervening is the candidate; validate with the injected early-done control; if it cannot separate, the hold or a refused arm (S3) | contract_pb18_24_relevant_done_is_identified_not_presumed (the ladder built against an assumed consuming fence) | The procedure names a validated candidate or refuses the arm |
| B P1-8 | S2's epoch gate needs a ROAD run, not just S1 shop | A road count run (ladder + run-ahead, recorder on, live arm off) is an S1 output / S2 gate; a shop-only ladder cannot clear S2 (S6, S9) | mc_s2_gate_requires_a_road_ladder (S2 cleared on a shop-only ladder) | A road ladder run with 0 confirmed hazardous reuse gates S2 |
| B P1-9 | The 99.9% bar is a WITHDRAWN figure | Bar from the package measured misses (4.8-6.6% best, ~8% lag 6, 11-19% mirror written pages) or our own target; label the 60% as our summary; the reference coverage is guard-fault-based (an upper bound), our canary target strictly harder (S3, S4, W2) | The coverage gate quotes 99.9% or compares a guard-fault number to a canary target as equals (design-assertion must-fail) | The gate quotes the package figures and labels the metric |
| B P1-10 | MC9 tests the property, not the 1.7x cost | MC9 restated as a PROPERTY check (one cache attribute, no section view); the 1.7x cost moves to the judgement plan's card-meter A/B (cached vs WC on OUR card), THEIRS/U_Lim until measured (S1 MEM-A17, S7 MC9, S9) | MC9 claimed as a cost test (passes while the card pays 1.7x) | MC9 asserts the property; the cost is a separate card-meter measurement |

### The P2s (noted, answered briefly)
- A P2-1 / B P1-9: the 99.9%/60% figures WITHDRAWN (W2); package facts used.
- A P2-2: MEM-A17 cached-where-WC may be MEM-A8-correct; S1 reads the reserve-time protect (xmem.rs:311-326) and decides the SILENT label; the 1.7x cost stays real.
- A P2-3: the make requests 2 MiB alignment (MEM-A5 placeholder); open_at checks 64 KiB only (placeonion.rs:328), so the make adds the alignment.
- A P2-4: XMemVirtualQuery on the pool changes to one committed RW region; MEM-A11 diagnostic, our answer already a constant (xmem.rs:342); S1 counts queries, accept as MEM-A33 silence or answer from the book.
- A P2-5: placed_for serves ANY start within a placement (placeonion.rs:386-409), incl a window in pieces 0/1; the "outside the key" statement is about the REGISTRATION, not the lookup; the census says whether the title binds them.
- A P2-6: the canary-FAIL misattribution corrected (W6); the 070512 FAIL is the epoch hazard, not the put-back.
- A P2-7: VICTORY_LOW_PRIVATE_WATCH and VICTORY_RING_SUB MUTUALLY EXCLUSIVE by construction (lowprivate.rs:74-94 notes the same reservation); refusal counted.
- A P2-8: the step-1 early return reproduces the old notes (title_memory_allocated/protection/write_combined/allocclass::note, xmem.rs:254-302); skipping the class record loses range_is_gpu_readonly.
- A P2-9: the fallback cost = the let-go wait ~5 s (shadow.rs:1766) + the title-store wait ~1 s (watch.rs:6799-6817), not a 2-3 ms copy bound; both in the cost table (S5).
- B P2-1: the header prize restated (W9): THEIRS 10 ms at the beach incl unbooked 3/4; ours bounded by S1.
- B P2-2: MC1/MC4's positive half needs the end-to-end LIVE-READ canary (title pattern -> shader -> readback -> CPU compares expected bytes); the existing inplace.rs:2207 card canary is a COPY canary.
- B P2-3: MC5 adds a calls-seen counter + a wrong-export control (our VirtualProtect export answers).
- B P2-4: the caller-RVA helper pinned (site_rva vs region::caller_rva), its stack-walk cost, address_range(flags) computed before make.
- B P2-5: teardown/leak: the pool lives for the process, 185 MB held to exit; a plain title release at exit is no-op + count, region held; the exit cost stated.
- B P2-6: integration scheduled (S6 S1): placepool.rs from build-ringbook 182f46ffe; GPU_RO_LEAVES (max/substrate-wire 32b6f0f8f) moot for placed, NOT the GPU-writable put-back answer; branch + conflict risk named at join.

### WITHDRAWN claims (explicit, not silently closed)
- W1: "a per-piece PRESERVE on a committed region is error 87 / impossible" -> WITHDRAWN. lowprivate::back (lowprivate.rs:262-304) proves the sequence (let heap go, copy out, MEM_RELEASE|PRESERVE, re-map). Error 87 holds only WHILE the heap stands; I_Lim, re-labelled (S10).
- W2: "~99.9% of guard faults covered" and "~60% of the rest" as PACKAGE facts -> WITHDRAWN (RING-ROUTE-REFERENCE-1 S11, ZEROCOPY-COMPARE-1 correction). Package: ring 84-85% of ALL guard faults; misses 4.8-6.6% best, ~8% lag 6, 11-19% mirror written pages. The 60% is OUR note's summary.
- W3: the make window (1<<32, (1<<37)-1) for a flags-7 32-bit request -> WITHDRAWN, corrected to address_range(flags) ∩ below-2^37 ∩ 2 MiB (A P0-3).
- W4: the ring-only per-piece S2 as a live-serve graduation -> WITHDRAWN as inert; the smallest live unit is the registered buffer (B P0-1).
- W5: the in-region card-copy hybrid (poolfill) for a refused-live piece -> STRUCK; no view/guard/watch inside a committed private region, a card fill reintroduces the put-back (A P0-2).
- W6: "the 070512 canary FAIL happened WITH the put-back active" (read as put-back-caused) -> WITHDRAWN; the FAIL is the epoch hazard (A P2-6).
- W7: "the reference's ~99.9% is the bar" -> WITHDRAWN; the bar is the package's measured misses / our target (B P1-9).
- W8: MC9 as a 1.7x COST test -> restated as a PROPERTY check; the cost moves to the card-meter A/B (B P1-10).
- W9: the header "35 -> 25 ms" read as OURS -> restated THEIRS at the beach incl unbooked 3/4; ours bounded by S1 (B P2-1).
- W10: "asking ~4.5 ms/frame" quoted as OURS -> corrected; OURS is a few ms (~2.0-2.2 per refute B; board medians ~3.1-3.4), THEIRS ~4.5 (B P1-1).
- W11: the former H_Lim labels on error 87 / PB-6 / the 2^37 reach -> RE-LABELLED I_Lim per the conductor's rule (PB-13 the only H_Lim), with their measured evidence and in-tree workaround (S10). The ~40 MB/s card-memory CPU read kept as a MEASURED PCIe cost fact avoided by construction, not a route H_Lim.

### What S1 can NOW measure that it could not before
- The CopyPageMappingsX pool-hit rate (the tiled-heap alias path placepool::map_event misses, A P1-4).
- The DirectStorage destination form over pool pages (address vs page number, A P1-7).
- VirtualProtect reachability on the pool by caller module (DLL calls, A P1-2).
- The reservation's reserve-time cache protect (decides the MEM-A17 SILENT label, A P2-2).
- XMemVirtualQuery calls on the pool (A P2-4).
- The instrument-live matrix (every zero counter's positive, B P1-3).
- The write-before-fence counter + the live-route reader-recording point (the epoch observer can now witness an in-place rewrite of a held chunk and fire on take/give-back, which the old book read as 0 on the live route, B P0-2/K15).
- The ROAD ladder (run-ahead + done-signal honesty on the road, not just shop, B P1-8).
- The RelevantDone identification procedure output (a validated candidate or an honest refusal, B P1-7).
- The pool's asking+guard+compare ms share against the 1.5 ms bar (OUR asking, not THEIRS 4.5, B P1-1).
- The cached-shadow window (a copy made before the placement, A question 5).
S1 STILL CANNOT measure the pieces 3/4 GPU bus cost (PB-13 hides GPU traffic from the CPU census); that needs the GPU-side probe, named and run as a separate diagnostic arm (B P1-5). S1 does NOT establish RelevantDone by itself nor clear the road epoch; those are S2 gates fed by S1's road run + procedure.

### What remains UNKNOWN (never guessed)
- The actual reservation shape/site/size in OUR build (0xb900000 placeholder per THEIRS vs the 0xae00000 POOL-GATE-FIX observed). S1 resolves.
- The pool's alias/unmap/remap/content-map/CopyPageMappingsX rates; the DirectStorage destination form; whether a DLL calls VirtualProtect on the pool. S1 counts.
- The title's run-ahead depth on the ROAD and which done signal authorizes ring reuse (RelevantDone). S1's road ladder + identification procedure; the reference's fenced-reuse claim is a CODE comment + reported behavior, not a package must-fail (U_Lim under our timing).
- The pieces 3/4 GPU bus cost (many-times access). The GPU-side probe, NOT the CPU census.
- The pool's exact asking/guard/compare ms share; the live bus-read cost at shop AND a card-bound spot; the ~1.7x cached cost on OUR card. S1 + the resolved A/B + the card meter.
- Whether OpenExistingHeapFromAddress on the substituted block behaves identically on OUR driver/adapter (the reference's rules were measured on its PC, partly software adapter). A probe (U_Lim).
- The per-range serve's correctness (if built): the range-aware cached shadow, the crossing-run copy, the partial-overlap refusal. Descoped S3 research.
- The exact split offset between pieces 0 and 1 (THEIRS doc: not measured). The census.

## 13. Handback
Note: W\RING-ROUTE-DESIGN-1.md (this file), REVISION 2. Answers EVERY P0 (A: 3, B: 2) and EVERY P1
(A: 12, B: 10) from both refutes in section 12 with a named FAILING test and a must-pass counterpart;
the P2s noted; 11 WITHDRAWN/re-labelled claims explicit. The corrected per-part table (all UNKNOWN until
S1), the honest graduation granularity (the registered buffer is the smallest live unit, the per-range
serve descoped), the corrected window (address_range(flags), below 4 GiB for the 32-bit request), the
copy-out fallback (lowprivate::back's sequence, retained slices, serialized), the struck in-region
hybrid (a refused-live unit stays wholly old-shape with the title-wins merge), the epoch witness plan
(the primary counter + injected positive, the live-route reader point, the write-before-fence counter,
the GPU readback canary arm, prospective admission), and the revised stages (S1 count-only BUILDABLE
with the added census; S2 the whole-registered-buffer live unit gated on the witness + bus probe + ms
bar + road ladder; S3 the per-range serve + whole-block end-state DESCOPED to research) are in the body.
The co-owned ledger states (UNLEARNED -> BOOK-LIVE -> SHADOW -> LEARNED + REGRESSED, by=Book vs
by=Substitution, LEARNED not config-settable) are CONSUMED, not duplicated; MC12/MC13 co-owned.
Everything both refuters could NOT break is KEPT (the placed serve's removal of copy/fetch/land, the
split/protect no-op necessity, one-allocation PB-6 via private_whole, the ring GPU-RO record surviving
the split no-op, the 2^37 + PC-memory choices, alias SHOWN completeness, fence/label honesty, the GPU-RO
class logic, off-by-default gating, the address arithmetic, put-back removal for a genuinely placed
range, the absence of the prior mode-S double count). PB-13 is the ONLY H_Lim; every other limit I_Lim/
U_Lim; nothing declared impossible. Next per CONDUCTOR: a second independent refute on this changed
design (step 3 repeated), then MAX reads, then S1 count only behind VICTORY_RING_SUB_COUNT. One WORKBOARD
line prefixed MAX-RINGROUTE-DESIGN (appended ASCII via shell, the legacy-encoding rule). No code, no
cargo, no game, no network writes, no subagents, no worktree edits.