# ARCH3-1: versioned backing ("redirect the warehouse"), stages 1 and 2 (Fable 5.2; no game launched)

Worktree `W\build-arch3`, branch `max/arch3` (from `integration` 36ed40990). The experiment is a bin of its own,
`apps/arch3-bench`; nothing of the emulator links it and no switch was added.
Labels: KIT (GDKX 10.0.26100.9661, own words) / MEASURED / CODE / EXA (web, untrusted) / GUESS. Limits H_Lim / I_Lim / U_Lim.

## VERDICT AND TABLE

**Verdict (MEASURED on this PC, one run, commit bd0c8bd84, raw rows `W\logs\arch3-bench-run1.tsv`): NEGATIVE for rotation as a
general route, I_Lim. The card side works; the processor side is too dear at 4 KiB pages.** Parked: THIS implementation
(placeholder + `UnmapViewOfFile2` / `MapViewOfFile3` of 4 KiB-paged pagefile sections). The concept stays open, with one named
lever (below) and one niche where it already wins on paper.

- **Works, no copy, no per-submission cost on the card (CHECK lines PASS at 64 KiB, 1, 16, 256 MiB):** a buffer placed in a
  heap opened on each backing; a list recorded for version 0 and executed AFTER the processor's address was rotated to
  version 1 and rewritten read version 0's bytes, the next list version 1's. Control that had to differ did: without the
  rotation the same list read the LATER bytes. So "previously submitted commands keep their resource identity" is solved by
  binding version k's placed buffer; nothing is remapped on the card.
- **Why it loses:** every 4 KiB page of the backing that comes in costs a soft fault at its first touch, 0.55-0.7 us a page =
  **140-185 us a MiB**, whether the pool's pages are in memory or not, read or write, asked ahead or not
  (`PrefetchVirtualMemory` adds 45 us a MiB and removes nothing). A plain copy of the same MiB is **14 us** (41 us into
  write-combined memory). Plus a floor of **11-16 us a rotation** (unmap 10-14 + map 1.5) for anything up to 64 KiB, per alias.
- Stage 3 is NOT started: no break-even worth a design for the user's suggested population as measured (per-frame dynamic
  buffers that are rewritten whole touch every page).

### The one table (us per operation; median; 8 busy threads unless said; the PC ran 6 other test jobs at the time)

| operation | 64 KiB | 1 MiB | 16 MiB | 256 MiB | note |
|---|---|---|---|---|---|
| lease: RW -> RO, one call | 4.5 (1.3 alone, 6.8 at 32 busy) | 12.3 | 181 | 7300 | grows with busy threads: the shootdown |
| lease: RO -> RW, one call | 0.8 | 6.7 | 106 | 5300 | lazy: the price moves to the next row |
| first store to each page after RO -> RW | 6.5 | 111 | 1850 | 32900 | 0.4 us a page; was U_Lim in ARCH1-LEASE-COST-1 |
| lease, one call per 64 KiB, each direction | 0.8 | 12.3 | 198 | 7100-23700 | pages not rewritten between flips: cheaper than real use |
| **lease total, pages rewritten (sum of the first three)** | **11.8** | **130** | **2140** | **45500** | reference in game: 7 -> 21 us a call, plus stalls (not in this bench) |
| rotation: unmap + map, old backing mapped elsewhere | **11.3** (4.8 alone, 15.6 at 32) | **19.3** | **336** | 4500-18000 | map alone 1.5-15 us; the unmap is the cost |
| rotation: unmap + map, no other view | 13.0 | 65 | 1060 | 14500 | pages leave the working set: dearer, and the heap needs our view anyway |
| first store to each page after a rotation (pool in memory) | 9.8 | 143 | 2980 | 42400 | 0.6 us a page |
| the same after `PrefetchVirtualMemory` (+ its call) | 9.0 (+3.9) | 141 (+45) | 2820 (+990) | 40500 (+12000) | no help |
| first store, backing never touched (zeroed on demand) | 15.4 | 246 | 4220 | 66000-150000 | plus 20-1900 us to free it |
| **rotation total, every page touched** | **21.1** | **162** | **3320** | **47000** | |
| control: store to each page, no fault | 0.0 | 1.6 | 32 | 495 | 60-90x below the fault rows: the timer is not flat |
| **plain copy** | **0.5** | **14.4** | **360-600** | **12000-22000** | |
| plain copy into write-combined (mapped upload buffer) | 2.2 | 41 | 809 | 15300 | streaming stores: the same |
| control: copy byte by byte | 33 | 429 | 9290 | 260000 | 30-60x above |
| card: open a heap on a backing + place (once per pool backing) | 313 + 41 | 369 + 29 | 1380 + 28 | 19900 + 54 | not per rotation |
| card: re-import at the rotated address, per rotation (open + place, release + unmap) | 325 + 154 | 560 + 211 | 4960 + 1600 | 89000 + 31000 | never: use the pool |
| card: `UpdateTileMappings` to the other heap (ordinary heaps), call / until run | 15 / 117 | 22 / 137 | 61 / 172 | 1260 / 1460 | works (CHECK PASS); into an imported heap: refused, device removed (CHECK, on the card) |
| card: copy out of the imported backing / out of an upload buffer | 58 / 59 | 97 / 73 | 735 / 367 | 11200 / 5500 | reading the imported backing is up to 2x slower at size |

Busy threads (64 KiB): RW -> RO 1.3 / 3.6 / 4.5 / 6.1 / 6.8 us and unmap 3.5 / 7.9 / 9.8 / 12.9 / 14.0 us at 0 / 1 / 8 / 16 / 32
busy threads. Both carry the cross-core flush; the unmap's is the dearer. The busy threads' own work rate fell to 85% during
64 KiB rotations at 8 and 32 threads (the rate printed on the `_readers` rows is not comparable: those rounds do less work).

### Break-even, in the two columns MAX asked for (user, 12-06: a semantic boundary known in advance vs found reactively)

Per MiB of buffer, f = share of its 4 KiB pages the title touches before the next boundary, a = number of addresses the pages
are mapped at (aliases), R(S) = unmap + map for one view of size S (11 us up to 64 KiB, 19 us at 1 MiB, 21 us a MiB above).

| | boundary KNOWN ahead (semantic operation; no fault, no tracking) | found REACTIVELY (trap or tracking first) |
|---|---|---|
| rotation costs | a x R(S) on the thread that meets the boundary + 150 us x f a MiB on the title's threads; + preserve (14 us x (1 - f) a MiB) unless the boundary is a true discard | the lease's first flip to arm the trap (4.5-7 us a 64 KiB) + the fault (25 us in game today) + everything in the left column + preserve always |
| copy costs (the competitor) | 14-41 us x f a MiB if the written extent is known too; 14-41 us a MiB whole if only the boundary is known. No tracking either way | today: bytes 3 ms + tracking 12 ms of thread time a frame on FAST (UMA-POSITIVE-2) |
| lease costs | not needed (nothing conflicts if the boundary is honoured) | 11.8 us a 64 KiB in this bench; 21 us a call + 17 stalls a frame in game |
| rotation beats COPY when | never against an extent-known copy (150 f > 41 f). Against a WHOLE copy: **S >= ~512 KiB and f < ~15%** (19 + 150 f < 41), true discard, a = 1. At 64 KiB never: the 11 us floor buys 270 KiB of copying | never: it pays the copy route's tracking AND the rotation |
| rotation beats LEASE when | the lease is not the competitor | only by removing the stall and the second flip: syscalls + faults are 1.3-1.8x the lease's (21 vs 12 us at 64 KiB). In game the stalls (13 ms summed a frame, 12-04) would decide; not measurable here |

Frame-equivalents at today's populations (DERIVED from the table; population figures from UMA-POSITIVE-2, ARCH1-LEASE-COST-1):

| population | today | rotation, boundary known, every page touched | rotation, reactive | verdict |
|---|---|---|---|---|
| all FAST copies, 33-36 MB a frame (copies stage ~8 ms wall; bytes alone ~3 ms of thread time) | bytes 1.4 ms at bench rate (41 us a MiB) | 5.3 ms of faults on title threads + 0.7 ms (1 MiB pieces) to 6.3 ms (64 KiB pieces) of remaps | worse by the trap | copy wins 3-8x on thread time; rotation only moves ~0.7 ms onto the submitting thread instead of the copy's share |
| hot 64 KiB blocks, ~250 a frame, 16 MB (guard cycle ~75 us a block) | 18.8 ms of thread time | 250 x (11.3 x a + 9.8) = 5.3 ms at a = 1; + a 0.5-2 us preserve copy each | 250 x (4.5 + 25 + 21) = 12.6 ms | better than the guard cycle, but the compare route UMA-POSITIVE-2 built (~23 us a block, GUESS) is level with it, and 247 of 261 of these faults are on aliased pages (a >= 2: 8 ms) |
| ARCH-1 candidates, 9-10 MiB a frame, ~60 runs, ~190 groups | lease 6.3 ms holds + stalls (12-04); twin off costs 50.7 vs 30-32 ms (run 090627, MAX) | 60 x 15 us + 10 x 150 us = 2.4 ms + preserve 0.14 ms | + 190 flips 0.9 ms + faults | beats the lease, loses to copying the same 10 MiB (0.4 ms of bytes) |
| the 185 MB graphics heap under the twin (8.7 MB in 2250 4 KiB parts; twin 2.45 ms sync + asking) | twin + copy | whole: unmap 3-12 ms + preserve 185 MB = 2.6 ms+ a submission: no. Per 4 KiB part: 2250 x 11 us = 25 ms: no. Also the heap is private memory: it would have to be made a section first (I_Lim) | no | twin + copy wins |
| lookups, 350 to 36.8k a frame | per lookup | 0 (the version is a resource chosen at record) | 0 | not a cost of rotation |

**In a form UMA-POSITIVE-2 can paste (one more route):**
`(f) backing rotation (ARCH-3) | valid: only with a discard / full-overwrite boundary known ahead (no console flag gives one: ARCH-4 must supply it), not for lists held by a title wait, not for GPU-written memory | cost: 11-16 us a rotation a view up to 64 KiB, ~20 us a MiB above, on the boundary's thread; + 0.6 us per 4 KiB page the title then touches, on its threads; card side 0 | chosen: nowhere today. Candidate only for buffers >= 512 KiB, one view, < 15% of pages touched per boundary; and for hot 64 KiB blocks against the guard cycle if the compare route fails | observer: NOT BUILT`

### What ARCH4-SEMANTIC-1 must count for this to be decided (per population)
1. Boundary kind, and whether it is seen BEFORE the first access after it (else it is the reactive column).
2. Discard or preserve: can the title read a byte it has not rewritten after the boundary (MEM-A26 / LD-A1)? Any GPU store into it?
3. Buffer size distribution: how many buffers and bytes are >= 256 KiB, >= 512 KiB, >= 1 MiB (below 256 KiB rotation cannot win).
4. Boundaries per frame per buffer (rewrite rate) and bytes per frame.
5. Share of 4 KiB pages touched between two boundaries (f): this is the whole break-even.
6. Alias count: at how many addresses the same physical pages are mapped.
7. Memory kind: section view (rotatable) or private memory (the twin's heap: not rotatable as allocated).
8. Readers in the air per buffer at a boundary (flights deep): the pool size K = that + 1; and whether any reading list is held by a title wait (GX-A1 / GX-A17: excluded).

### Parked implementation, with its reopen budget (park the implementation, not the concept)
- Parked: rotation of 4 KiB-paged section views through placeholders. Reason 4 (economics under this implementation), **I_Lim**: 150 us a MiB of soft faults + 11-16 us a rotation a view against 14-41 us a MiB for a copy.
- Reopen when the per-page fault is gone. Budget: first touch after a rotation <= 20 us a MiB (today 150). Candidates, none tested (**U_Lim**): (1) large-page sections (`SEC_LARGE_PAGES`, 2 MiB pages: 1 fault per 2 MiB; needs the lock-memory privilege; whether a heap opens on one is unknown); (2) physical-page mapping (`AllocateUserPhysicalPages` / `MapUserPhysicalPages`: translations valid at once, no soft fault; same privilege; whether a heap opens on such a region is unknown, likely refused). The same bench with one more backing kind answers both in one run.
- Also I_Lim, to be solved by any build: no call swaps a view in place: between the unmap and the map a touch of the address faults (a handler must wait and retry); every alias needs its own rotation; a rotated-out version must never be landed over the address (RING-PUTBACK-1 class) unless LD-A1 demands a merge.
- Not H_Lim anywhere: nothing here is a property of the hardware.

## STAGE 1a. What the console promises (contract question first)

Rules by id from `W\docs\contracts`; kit pages reopened for this task: the persistent-map page, the tile-mapping page, the
page-mapping copy page, and a search of the D3D12.X reference and the graphics features pages for discard / no-overwrite /
renaming words.

| question | answer | source |
|---|---|---|
| Which bytes must a submission read? | At least every byte the title wrote before its submit call. | CP-A25 (ordering statement 1), KIT |
| A write after the submit call, before the card ran the list? | The title's race, no promised outcome, EXCEPT where the title itself held execution back: a queue wait on a fence (GX-A1) or a list wait on a memory word (GX-A17). There the later write MUST be seen. | CP-A25, CP-A1, KIT |
| When does the card read? | Not stated as a rule. The hardware description says at execution (command packets, index data, indirect arguments, constants, wait words). | CP-A2, SILENT |
| So which version: record, submit, execution, or "any"? | For a list no title wait holds: any moment from the submit call to the execution is valid, because a conforming title writes nothing in between. For a held list: the bytes at the moment the wait is met. Never the bytes at record time (writes between record and submit are owed). | CP-A2 + CP-A25 |
| When may the title write the memory again? | After a fence it waited for, placed after the last GPU access, was crossed. | GX-A10 (ordering statement 4) |
| Frame events as a reuse bound? | Origin of frame N+P implies frame N presented and flipped; "completed" is about the display, the pages do not say every list finished. | GX-A21..A25; partly SILENT |
| GPU stores | One copy, in place: a GPU store changes the title's bytes; untouched bytes keep the CPU's. | LD-A1 |
| CPU reads of write-combined memory | Legal, slow, discouraged. | MEM-A26 |
| Is there a discard / no-overwrite / orphan call or flag? | NO. The console's Map has no flags and returns a persistent pointer. The only hits for discard / no-overwrite are a first-family D3D11 sample in a whitepaper. | KIT (searched), so the API gives NO explicit discard boundary |
| What explicit boundaries can we observe then? | (1) the title's own fence waits and signals (GX-A10 / A12); (2) the page-mapping copy calls on the queue (the console's own GPU-side remap: the pipeline is flushed before, the GPU's translation caches after; the CPU's page tables are not changed; MEM-A23); (3) the title's XMem map / unmap / free of physical pages (its own CPU-side remap); (4) frame events. None of them says "these bytes will be overwritten whole". | KIT |

Consequences per route of the user's table:

| route | valid by contract? | what it needs here | label |
|---|---|---|---|
| No outstanding GPU readers: direct writes | YES (CP-A25 freedom 3, GX-A10). | Nothing; it is the state after the reader's fence. | KIT |
| CPU and GPU touch disjoint ranges at once | YES on the console at byte grain (LD-A1: one memory). | On the PC only protection is page-grained (4 KiB, and our holds 64 KiB); the bytes themselves may be shared with no harm. Knowing that the writes ARE disjoint without trapping them is the open part. | I_Lim (grain of our observer), not H_Lim |
| Proven full overwrite or discard: fresh backing | YES, if proven. A fresh backing is valid only where the title cannot read a byte it has not rewritten (LD-A1 says the old bytes are still there; MEM-A26 says even write-combined memory may be read back). | The console API offers NO proof (no discard flag). A proof has to come from us: a learned pattern (a per-frame linear allocator that restarts) is a prediction, and a wrong prediction returns stale or zero bytes to a title read = MEM-A26 / LD-A1 broken. SILENT is not a licence: needs a count first and the user's sign-off, like UNIFIED_BACK=1's known limit. | U_Lim (is there such a population in this title?), then I_Lim |
| Conflicting partial overwrite: preserve the needed bytes or wait | YES. Preserve = copy the bytes the title did not rewrite into the new backing (copy on write); wait = the lease (ARCH-1). | Preserve copies the COMPLEMENT of what the title writes; today's copy takes only what it wrote. Preserve wins only where the buffer is rewritten nearly whole. | I_Lim |
| Cold, read-only memory: ARCH1_HOT | YES (CP-A25 kept; idle pages widen WT-A4 / MEM-A11, sign-off pending). | Exists (max/arch1-lease). | CODE |
| Unprofitable or ambiguous: conventional copy | YES, always (our stricter rule: read at the submit call, CP-A2). | Today. | CODE |

The user's caution, made exact: **versioning blindly at submission is wrong in exactly two places.** (1) A list held by a title
wait (GX-A1, GX-A17): the store that meets the wait comes after the submit call and must reach the version the list reads; a
rotation at submit would send that store to the next backing. (2) Memory the card stores into (LD-A1): the card's stores land
in the version the list was bound to, and the title must read them at its address, so the processor's address must still (or
again) show that version when the fence is told: a rotation there needs a merge back or must not happen.
Everywhere else a version taken at the submit call is what we already do by copying (CP-A2, our design choice).

**How a rotation is triggered decides its cost** (design fact, not measured):
- "When a genuine conflict occurs" means the title's store has to be noticed: that is a trap, and a trap is a protection
  change per submission (the lease's first flip) plus a fault. Rotation then replaces only the STALL and the second flip.
- Rotating ahead, at a boundary, needs no trap but pays for every buffer at every boundary, and needs preserve or a proof.
- Windows' own copy-on-write view (PAGE_WRITECOPY) is not this: the written page becomes private to the view, the section
  (what the card's heap shows) never sees the new bytes, and re-arming needs a remap. I_Lim of that API, EXA + GUESS, not tested.

## STAGE 1b. Prior art

| what | finding | label |
|---|---|---|
| D3D11 drivers and translation layers on a discard map | Renaming: the discard hands out new backing storage for the buffer and recycles the old once the GPU is done; the layer keeps reference-counted allocations and a per-context cache so a discard costs well under a microsecond. For a plain write map with pending GPU reads only, one layer promotes to a discard and copies the old bytes forward (preserve) to avoid waiting. A no-overwrite map returns the same pointer with no check. | EXA (DXVK buffer rewrite PR 4293, d3d11_context_imm.cpp) |
| Why it is cheap there and not here | The API hands the layer a NEW POINTER at each map, so nothing is remapped: the application follows the pointer. Our title holds a persistent address, so the same idea needs the address itself to change backing: a page-table operation per rotation, in every alias. | derived; this is the whole difficulty |
| Other console emulators | Buffer caches keyed by guest address with written-region tracking; small or stream-like ranges are simply copied into a host stream buffer every use ("cache management is a big overhead, so only cache entries with a given size"). No emulator found that rotates guest backing under a fixed guest address. | EXA (a Switch emulator's buffer cache; a PS3 emulator's deferred allocations); absence = not found, U_Lim |
| Windows placeholders | Reserve with a placeholder, replace it by a section view (`MapViewOfFile3`, exact base and size, 4 KiB grain allowed), give it back as a placeholder (`UnmapViewOfFile2`). Used by emulators for fastmem mirrors and for wrapping ring buffers. There is NO single call that swaps one view for another: between the unmap and the map the address is a placeholder and a touch faults (access violation). | EXA (Microsoft pages, DuckStation memmap); the gap: I_Lim of the Win32 API |
| Does an unmap shoot down other cores' translations? | Yes by construction: removing a mapping must flush every core that runs the process (the same reason a permission removal does). No Windows measurement found: this is what stage 2 measures. | EXA (general) + stage 2 |
| Reserved resources | `UpdateTileMappings` maps 64 KiB tiles of a reserved resource to heap tiles, on a queue; the specs place it "on the same queue as 3D and compute" (ordered with the lists there). The GPU-driven successor flushes the pipeline before and the translation caches after, and says work on other queues must not depend on what is being remapped. The same shape as the console's page-mapping copy. | `W\ref\api-docs` DirectX-Specs ResourceHeaps.md, D3D12ExecuteTileMappings; KIT for the console call |
| Tile mappings INTO a heap opened on process memory | Refused, and the refusal removes the device (measured earlier on the software adapter; inplace.rs header). Stage 2 repeats it on the card, last. | CODE, stage 2 |
| Vendor guidance | Residency and tile-mapping calls have "significant" CPU and GPU cost: batch them. | EXA (vendor slides) |

## STAGE 1c. What our tree already has of this (graphify-code located the nodes; lines read in the worktree)

| mechanism | what it is, as a form of ARCH-3 | gap to ARCH-3 |
|---|---|---|
| Section import (`inplace.rs open / open_section / place`, `shadow/arch1_section.rs`) | The card reads a section's pages through a heap opened on a view of OURS; the title's views stay free to be protected, unmapped or mapped elsewhere. This is the "GPU keeps version k" half, built. | Pool sections are made reserved, so only the address opening works (LEASEFIX). One backing per address: no second version. |
| Heap twin (`heap_twin.rs`) | Redirects the READER: the card reads a twin, the title keeps writing its heap; sync copies the changed 4 KiB parts. | It is a copy (8.7 MB, about 11 ms of thread time a frame on FAST). Rotation would redirect the WRITER instead. |
| L0 ring + PB-23 snapshot | Direct read at execution; the snapshot is versioning by copy. RING-PUTBACK-1 is what happens when a version the card read is merged back over newer title bytes. | The lesson for ARCH-3: a rotated-out version must never be put back over the address (no landing from an old version unless LD-A1 demands it, and then as a merge). |
| ARCH-1 lease (`arch1_lease.rs`, `prot.rs`) | Lock the warehouse: flip read-only until the reader's fence, stall the store. | 7 -> 21 us a call and 17 stalls a frame (ARCH1-LEASE-COST-1). |
| UNIFIED_BACK / alias extra buffers | Class rules that skip a copy-back; extra host buffers aliased to one copy. | Not versioning. |
| xmem placeholders (`victory-hle xmem.rs`) | The title's own remaps already go through `MapViewOfFile3` / `UnmapViewOfFile2`; the plumbing for a rotation exists. | The title maps one physical page at several addresses (247 of 261 guard faults a frame are on aliased pages, UMA-POSITIVE-2): a rotation must be done in EVERY alias or the aliases stop being one memory (LD-A1). |

Constraint found in our own header (CODE, measured earlier): while a heap opened from an address stands, the pages of THAT
view cannot be unmapped or protected. So the card's view of each backing must be ours and permanent, and the address the
title uses is a second view: "old backing still mapped elsewhere" is the only buildable variant, and the benchmark's main case.

## STAGE 2b (MAX's follow-up, 12-06): backing kinds that could remove the per-page fault; repeat runs

**Answer: no backing kind available on this account moves the break-even. Verdict CONFIRMED (negative, I_Lim).** The two kinds
that could (large pages, physical-page windows) are refused for want of one privilege: U_Lim until the user enables it.
Commit da13e2c43 (bench tries both and reports); rows `W\logs\arch3-bench-run2.tsv`, `-run3.tsv`.

| kind | first-touch fault removed? | can the card open a heap on it (RTX 5080)? | status |
|---|---|---|---|
| (a) large-page section (`SEC_LARGE_PAGES`, 2 MiB pages) | NOT MEASURED | NOT MEASURED | **Not available on this account**: `CreateFileMapping` fails with error 1314 (privilege not held). `whoami /priv` lists no lock-memory privilege (medium-integrity token; the Administrators group is deny-only). Nothing was changed. |
| (b) physical pages (`AllocateUserPhysicalPages` + `MapUserPhysicalPages` at a fixed window) | NOT MEASURED | NOT MEASURED | **Not available**: same error 1314. |
| (c) pre-faulted pool, the same few backings round-robin | **NO: the fault is paid per MAP, not per backing.** The stage 2 rotation rows ARE this case: 4 backings (2 at 256 MiB), every page touched before, each kept mapped at a second address, rotated 300 / 150 / 24 / 4 times; every rotation's first store costs 0.5-0.6 us a page (8-10 us a 64 KiB, 127-149 us a MiB, three runs). A new view has empty translations whatever state the pages are in. `PrefetchVirtualMemory` does not fill them. | yes (stage 2, CHECK PASS) | MEASURED, three runs |
| (d) all N backings mapped permanently at N addresses, nothing rotated on the processor | yes by construction: 0 us, no fault, no shootdown | yes: this is exactly the card-side test that passed (each backing has its own permanent view and heap) | Valid only where the TITLE's address may change. KIT: the console's Map states the address may differ between maps unless the map is kept nested, so a full unmap -> map of a resource is such a point; an allocation (the XMem calls returning a new address) is another. A persistent map, a placed resource at an address the title chose, and any stored pointer are not. Whether this title ever unmaps and maps again per frame: for ARCH4-SEMANTIC-1's census (fact 1, boundary kind). GUESS: rare; engines keep persistent maps. |

What the user would have to enable for (a) and (b), if wanted (not done, not asked of the system): the Windows policy "Lock pages
in memory" for this account (Local Security Policy -> User Rights Assignment), then sign out and in. With it, the same bench
prints the rows (`large_page_*`, `physical_pages_*`) and the two heap CHECK lines with no further change. Even then two things
are open (U_Lim): whether a heap opens on such memory, and whether a large-page view can replace a placeholder at a fixed address.
Cost to weigh: both kinds lock their memory in RAM (not pageable), on a 32 GB PC that already runs short.

**Repeat runs.** `tools\lock wait-idle --wait 1800` did NOT reach idle: after 30 min four test jobs were still up (no gate was
used, as told). Runs 2 and 3 were then made back to back with 3-4 other test jobs running (run 1: 6). So there is still no
quiet-machine run; what exists is three runs under varying load. Spread, median of run 1 / 2 / 3, 8 busy threads:

| row | 64 KiB | 1 MiB | 16 MiB | 256 MiB |
|---|---|---|---|---|
| lease RW -> RO, one call | 4.5 / 4.1 / 4.7 | 12.3 / 9.0 / 9.6 | 181 / 117 / 119 | 7300 / 5600 / 6900 |
| first store per page after RO -> RW | 6.5 / 6.6 / 5.8 | 111 / 98 / 95 | 1850 / 1560 / 1510 | 32900 / 29700 / 27100 |
| rotation unmap + map | 11.3 / 6.7 / 6.7 | 19.3 / 23.7 / 18.3 | 336 / 192 / 206 | 4500 / 9900 / 8100 |
| first store per page after a rotation | 9.8 / 9.0 / 8.0 | 143 / 149 / 127 | 2980 / 2230 / 2050 | 42400 / 47700 / 47000 |
| plain copy | 0.5 / 0.6 / 0.6 | 14.4 / 14.2 / 13.5 | 606 / 239 / 522 | 22200 / 16800 / 10600 |
| copy into write-combined (no busy threads) | 2.2 / 2.2 / 2.1 | 41 / 42 / 38 | 809 / 894 / 638 | 15300 / 12100 / 10800 |

Reading: up to 1 MiB the runs agree within ~20% except the rotation floor at 64 KiB (11.3 vs 6.7 us: 6.7-9.3 us is the better
figure; 3.2 us with no other thread busy). At 16 MiB the spread is up to 2.5x, at 256 MiB up to 5x: use those rows for order
of magnitude only. Every CHECK line repeated (PASS / refused) in all three runs. The verdict's ratios hold in each run: first
touch after a rotation 127-149 us a MiB against 14 us (plain) and 38-42 us (write-combined) for the copy.
Correction to the stage 2 text from the better runs: the rotation floor is **7-9 us** a view (not 11-16), so the size below
which rotation cannot beat a whole copy even with no page touched is ~200 KiB (not 270); the break-even line (>= 512 KiB,
< 15% of pages touched) stands.

## STAGE 2. How it was measured, and what is NOT verified
- Bin `apps/arch3-bench` (commit bd0c8bd84 on `max/arch3`), built and run through `tools\lock` (build, then test kind). One run,
  29 s, medians of 300 / 150 / 24 / 4 samples by size; busy threads 0, 1, 8, 16, 32 (xorshift loops; for the protection rows also
  a variant where they read the region). Card: RTX 5080, no busy threads.
- NOT a quiet machine: 6 other test jobs held lock slots during the run, so rows at 16 and 32 busy threads and all 256 MiB rows
  are noisy (factor ~2 between neighbours). The verdict rests on ratios of 3-10x seen at every thread count, not on those rows.
- One run only; not repeated. No in-game number: nothing here was wired into the emulator.
- NOT measured: the lease's stalls (a title store blocked until a fence); the cost of the fault a touch takes in the gap between
  unmap and map; rotation with busy threads that hold translations of the rotated address (they would fault in the gap; the
  protection rows show readers add 0-40%); aliases (a > 1); large pages; physical-page mapping; a heap opened on the section
  itself beyond "it opens" at 64 KiB (it kept commit after process end in an earlier measurement, so it was not used).
- The check.py suite was not run: no existing crate was touched (a new workspace member and its Cargo.lock entries only).

## Sources used
Kit graph (graphify-kit MCP, three queries: they located the pages; the text was then read in the kit folder) and
`W\docs\contracts`. Code graph (graphify-code MCP: located inplace / heap_twin / place nodes; the snapshot predates arch1_lease,
so lines are from the worktree). Notes graph (prior remap / placeholder verdicts: PERSISTENT-VIEWS, SECTION-HOLDER refutes).
Exa (three searches, search words only). `W\ref\api-docs` DirectX-Specs. Run logs: population sizes are taken from
UMA-POSITIVE-2 / ARCH1-LEASE-COST-1 / ARCH-PARKED-1 (their quoted lines), not re-mined.
