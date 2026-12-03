# MEM: memory, views, aliases, pools (contract, draft 1)

Source of axioms: the GDK documentation (page paths below are relative to its markdown root). Code: `crates/victory-hle/src/modules/xmem.rs`; `crates/victory-gpu/src/{memclass,allocclass,inplace,memory,pool,shared}.rs` and the hooks `watch.rs`, `wcnoback.rs`, `queue.rs` that these call. Code lines are from the graph snapshot of the release line and were checked in the dev2 worktree (read only). Owner: MAX. Date: 2026-12-01. Status: axioms checked against the documentation by the author; project leads (ZEROCOPY-KIT-MINE, -2) were each re-read, not copied.

Page short names used in citations:

| Short | Page |
|---|---|
| VA | [kit-ref:0c95a724] |
| MPP | [kit-ref:e9704767] |
| MPPS | [kit-ref:c3d7fb71] |
| APP | [kit-ref:edf8f017] |
| FPP | [kit-ref:9ab2a59d] |
| VQ | [kit-ref:70e4fcbd] (+ [kit-ref:09a0da96]) |
| XA | [kit-ref:8cb8215a], [kit-ref:659a9520] |
| GMO | [kit-ref:2ab7229e] |
| SMW | [kit-ref:d132d0a4] |
| SMP | [kit-ref:8404e421] |
| VMA | [kit-ref:1c3fa798] |
| CPM | [kit-ref:bce6fe3c] (page labelled for the first console family; the Series flags page is [kit-ref:ed9943fb]) |
| GPUMEM | [kit-ref:0238014e] (first-console-family paper; used only for coherence rules) |
| DIFF | [kit-ref:f1533fe9] |

Tags: GUARANTEE (G), LIMIT (L), SILENT (S), REF (stated in another contract; pointer only, not counted).

---

## 1. Scope

MEM is the title-visible model of memory: what `XMemVirtualAlloc`, `XMemAlloc*`, `XMemAllocatePhysicalPages` / `Map` / `Free`, `VirtualFree`/`VirtualProtect`, `XMemVirtualQuery` and the D3D12 page-mapping copies promise about address ranges, page sizes, protection and cache classes, physical pages and several addresses showing the same pages ("views"/"aliases"); and the host bookkeeping that follows from it: the table of reservations, sections and views (`xmem.rs`), the memory-class record (`memclass.rs`, `allocclass.rs`), the census of what can be opened as card memory in place (`inplace.rs`), the by-address page directory for shaders (`memory.rs`), and the host pools that are our own (`pool.rs`, `shared.rs`). Borders: **WT** owns noticing and guarding title CPU writes (arming, faults, epochs); MEM only tells it which addresses show the same pages and what class they are. **CP** owns copying title bytes to the card (refresh); MEM gives it class, alias and page-run facts but never moves bytes. **LD** owns putting card writes back into title memory; MEM gives it the class (GPU-read-only needs no landing) and the in-place opening of title memory. **GX** owns command lists, fences and resource objects; MEM only states what the title may do with memory the GPU uses (free order, page-mapping copies as queue operations). `pool.rs` and `shared.rs` are host-only memory (no console counterpart): they are MEM by file but carry no axiom (section 4, host guesses).

---

## 2. Axioms

| Id | Tag | Statement (own words) | Citation (page :: section) |
|---|---|---|---|
| MEM-A1 | G | Memory committed with the graphics flag (or its 32-bit form) is in the GPU's page tables at once. Commits of 64 KB and 2 MB pages take all their physical pages inside the call, so the memory is usable at return; a 4 KB commit is charged at the call and guaranteed to be backed, and populated on first touch. | VA :: [section redacted] ; VMA :: [section redacted] |
| MEM-A2 | L | Graphics memory must not be requested before the graphics memory system is set up (D3D12 device created, or the configure-virtual-memory call made). The documentation says it "cannot" be allocated; the failure code is not given. | VA :: [section redacted] ; GMO :: [section redacted] |
| MEM-A3 | L | A graphics allocation must carry exactly one GPU protection (no-access, read-only, read-write, execute, execute-read, execute-read-write), optionally with coherent and (Series only) no-cache. There is no default taken from the CPU protection. Outcome of omitting it: not stated (the call is "required" to carry it). | VA :: [section redacted] ; GMO :: [section redacted] |
| MEM-A4 | G | Page sizes are 4 KB (default), 64 KB (`MEM_64K_PAGES`) and 2 MB (`MEM_2MB_PAGES`). 4 MB pages and the old large-pages flag no longer exist. A reservation's base rounds down to the allocation granularity (4 KB, 64 KB or 2 MB). | VA :: [section redacted] ; GMO :: [section redacted] ; SMP :: [section redacted] |
| MEM-A5 | G | State rules as on Windows: a reserved page cannot be reserved again; committing a committed page succeeds; committing at a given base without reserving needs the whole range reserved (else ERROR_INVALID_ADDRESS); a call whose range is in an incompatible state allocates none of it. A placeholder (reserve + placeholder, no-access) returns 2 MB-aligned addresses and may be split at 4 KB, 64 KB or 2 MB with a preserve-placeholder release; replacing a placeholder needs the exact base and size. | VA :: [section redacted] |
| MEM-A6 | L | Memory from `XMemVirtualAlloc` is not guaranteed zero and does not keep prior contents. A title must not rely on zeros (documented as a deliberate difference from VirtualAlloc). | VA :: [section redacted] |
| MEM-A7 | G | Auto-assigned addresses: with the 32-bit flag, in the low 4 GB; without, [REDACTED: kit text] graphics page-table range (159 GB by default, adjustable once before the first graphics allocation). The address-bit flags (40..46) promise that the high bits are not used. | VA :: [section redacted] ; GMO :: [section redacted] |
| MEM-A8 | G | `PAGE_WRITECOMBINE` and `PAGE_NOCACHE` are fixed when memory is reserved. A later commit that asks for a different value succeeds and silently keeps the original. | VA :: [section redacted] |
| MEM-A9 | G | Memory from `XMemVirtualAlloc` is released or decommitted with `VirtualFree`; decommit keeps the reservation. Plain `VirtualAlloc`/`HeapAlloc` are stock Windows and no longer take title/graphics/tool flags. | VA :: [section redacted] ; SMW :: [section redacted] ; GMO :: [section redacted] |
| MEM-A10 | G | The GPU protection values may be passed to `VirtualProtect` and other memory functions for ranges that were allocated as graphics memory. | VA :: [section redacted] |
| MEM-A11 | G | `XMemVirtualQuery` reports, for a region, the full CPU and GPU protection, page size and owner, the XMem flags and the tag (tags only on committed memory). The documentation presents it as a diagnostic call. | VQ :: [section redacted] ; SMW :: [section redacted] ; GMO :: [section redacted] |
| MEM-A12 | G | `XMemAllocatePhysicalPages` returns numbers of 64 KB pages; it may return fewer than asked (the count is updated); on failure it returns FALSE and allocates none. With the 2 MB-cluster flag the pages come in groups of 32 on 2 MB physical alignment and the count must be a multiple of 32. The page numbers are opaque OS data (never to be altered). Such pages are never moved by defragmentation. | APP :: [section redacted] ; VMA :: [section redacted] |
| MEM-A13 | L | Physical pages map only into a reservation made with reserve + 64 KB or 2 MB pages + the mappable flag, with commit not set. Other reservations (including the PC-style physical flag) are not usable for it; a failed mapping returns NULL (the page does not name the error). Owner of this fact for WT-A11. | MPP :: [section redacted] ; VA :: [section redacted] ; SMP :: [section redacted] |
| MEM-A14 | G | `XMemMapPhysicalPages` over a mapped range replaces the old mapping; a NULL page list unmaps (the replacement for decommit); the address reservation stays. | MPP :: [section redacted] ; SMP :: [section redacted] |
| MEM-A15 | G | A mapping takes its CPU protection and cache mode from the reservation it lands in; the call has no protection or cache argument. | SMP :: [section redacted] |
| MEM-A16 | G | The same physical pages may be mapped many times, at several addresses, with different CPU protections (one read-write, one read-only); all addresses show the same bytes (the page's own example compares two addresses after a fill through one). Owner of this fact for WT-A9. | MPP :: [section redacted] ; SMW :: [section redacted] |
| MEM-A17 | L | All mappings of one physical page must have identical cache attributes (default cached-coherent, or no-cache, or write-combine). A mismatch returns an error (the older OS silently did nothing). Owner of this fact for WT-A10, LD-A25. | MPP :: [section redacted] ; SMW :: [section redacted] |
| MEM-A18 | L | One map or unmap call must not span two separately allocated reservations even if their addresses are adjacent: documented as undefined. | SMW :: [section redacted] |
| MEM-A19 | G | Forms: a 64 KB reservation accepts any pages; a 2 MB reservation accepts only 2 MB clusters, with one entry (the first page) per cluster; the scatter form works on 64 KB reservations only and takes one address per page, with NULL entries (or a NULL array) unmapping. | MPP :: [section redacted] ; MPPS :: [section redacted] ; APP :: [section redacted] |
| MEM-A20 | G | `XMemFreePhysicalPages` returns TRUE when all pages are freed; otherwise FALSE with the count of pages actually freed. | FPP :: [section redacted] |
| MEM-A21 | S | What happens to views still mapped when their pages are freed, and to a CPU access through such a view. | (none; FPP and MPP are silent) |
| MEM-A22 | G | A page-mapping copy (single or batch) copies 64 KB [REDACTED: kit text] inside the GPU page tables only. The CPU page tables are not modified: the call gives the destination no CPU mapping and takes none away, so what the CPU sees at a destination address is whatever the CPU tables held before the call. It works on the GPU timeline: the GPU pipeline is flushed before the update and the GPU TLB after. Valid on graphics and DMA queues, not compute. Intended use per the page: the source is a page pool prepared ahead, the destination the reserved address range of a placed resource (the page does not name the reservation flags). (Page labelled for the first console family; the Series reference has no page of its own for it and links to this one, so it is taken as in force.) Owner of this fact for WT-A13, CP-A21, LD-A24. | CPM :: [section redacted] |
| MEM-A23 | L | The title must keep the pool's pages mapped, and not free them, for as long as the copied mappings are in use: the copy holds no reference. Unmapping the source "wouldn't be valid" (consequence not stated). | CPM :: [section redacted] |
| MEM-A24 | G | Flags of a page-mapping copy, per the constants table: no-hazard = no GPU idle is issued before the update; 2 MB pages = a 2 MB page size in the GPU page tables. That no-hazard is the title's promise that no work in flight uses the old mapping is our reading, not the page's words. The same page's remarks say that no flag is defined yet (conflict, MEM-A34c). | [kit-ref:ed9943fb] :: [section redacted] |
| MEM-A25 | G | The graphics memory types are fixed combinations: write-combined noncoherent ("garlic"), cacheable coherent ("onion"), GPU-uncached coherent (fence write-back memory), cached noncoherent GPU-read-only, and command buffer types (execute protection; no-cache on Series). Series supports all three cached noncoherent CPU/GPU read-write combinations. | GMO :: [section redacted] |
| MEM-A26 | G | CPU reads of write-combined memory work. They are uncached and slow and the documentation discourages them (descriptor heaps, map pointers, the descriptor write pointer), but nothing forbids a title from reading GPU-written write-combined pages. Tagged GUARANTEE, not LIMIT: the title may rely on the read returning the bytes, and the discouragement gives the layer no freedom. For GPU-write / CPU-read data the documentation points to coherent or GPU-uncached memory. Owner of this fact for WT-A17, CP-A24, LD-A11. | GMO :: [section redacted] ; [kit-ref:d6fd3e6f] :: [section redacted] ; [kit-ref:39f69e63] :: [section redacted] |
| MEM-A27 | L | Cached noncoherent ("cached garlic") memory: flush caches before and after any CPU or GPU access, one writer at a time, think in whole 64-byte cache lines (partial-line writes cannot always be ensured). Breaking it risks corrupted data or GPU hangs (so: undefined). The 64 bytes are that page's number; the Series GPU caches use 128-byte lines ([kit-ref:3d926824] :: [section redacted] | GMO :: [section redacted] |
| MEM-A28 | REF | Not an axiom of MEM any more. When a GPU write is visible to the CPU is stated once, in LD (LD-A2, LD-A3, LD-A8, LD-A9: ordering statement 2); the title's own drain before the GPU reads CPU writes is CP-A7. MEM keeps only the class fact that a GPU-uncached coherent type exists (MEM-A25). | see LD-A2, LD-A8, CP-A7 |
| MEM-A29 | G | A GPU read-only protection means the memory is read-only on the GPU. A conforming title therefore has no GPU store there; that the bytes never change through the GPU follows only together with MEM-A30. Owner of this fact for CP-A23, LD-A12. | VA :: [section redacted] |
| MEM-A30 | L | The GPU must not write GPU-read-only memory: a conference page lists a write to a read-only resource among the memory violations (a shader exception class; exceptions are masked by default on this console and may surface later as artefacts or GPU hangs). What happens to the bytes is not promised; one developer report on the same page says a texture copy into such memory did not land and returned no error. Informal source (a presentation), Series. Retagged from SILENT: the violation is documented, only its outcome is not. | [kit-ref:60e83ae6] :: [section redacted] |
| MEM-A31 | REF | Not an axiom of MEM any more. When a title may free, decommit or remap memory the GPU still uses is stated once, in GX (ordering statement 4): GX-A10 (stated: resources, fence then wait) and GX-A31 (SILENT: raw memory, per-frame memory). MEM-A23 keeps the one memory-specific rule (pool pages of a page-mapping copy). | see GX-A10, GX-A31 |
| MEM-A32 | G | `XMemAlloc`/`XMemFree` keep their old behaviour; the attributes word carries object type, page size, allocator id, alignment, memory type and a 32-bit-address bit (descriptor heaps and pipeline-state memory use it). A title's own allocator hook must not call into the D3D12 driver (the driver may re-enter it with no protection). | XA :: [section redacted] ; GMO :: [section redacted] |
| MEM-A33 | S | What a title can learn of how its memory is backed (type reported by a query, allocation base, region size, a second view of the same pages) other than through the calls above. The query structure has the fields; nothing says a layer may not differ in them. | VQ :: [section redacted] |
| MEM-A34 | S | Documentation conflicts: (a) the 32-bit flag gives "[REDACTED: kit quote]" on one page and "2 GB to 4 GB" on another; (b) the physical-page allocation takes the 2 MB-cluster flag on its reference page but the 64 KB-page flag in the porting table; (c) the page-mapping flags page says both that flags exist and that none are defined. | VA :: [section redacted] ; APP :: [section redacted] ; [kit-ref:ed9943fb] |

Counts after the M8 review: GUARANTEE 20 (A1, 4, 5, 7, 8, 9, 10, 11, 12, 14, 15, 16, 19, 20, 22, 24, 25, 26, 29, 32), LIMIT 9 (A2, 3, 6, 13, 17, 18, 23, 27, 30), SILENT 3 (A21, 33, 34), REF 2 (A28, A31: stated in another contract, kept here as a pointer). Total 34 ids. Draft 1 had 20 / 9 / 5.

---

## 3. What the layer may do, and must do

| Axiom | Freedom or duty |
|---|---|
| A1 | Duty: a 64 KB / 2 MB commit must be fully backed when the call returns (no lazy failure later). Freedom: 4 KB pages may be backed on first touch. |
| A2 | Freedom: refusing or accepting graphics allocations before device creation is invisible to a conforming title; accepting is simpler. |
| A3 | Freedom: the GPU bits are free of CPU meaning, so a host protection of the CPU bits alone is enough; the GPU bits only feed the class record. Duty: never invent a default class from CPU bits for graphics memory. |
| A4 | Freedom: host page size is ours; the title sees only alignment of returned bases. Duty: honour 2 MB alignment for 2 MB and placeholder reservations. |
| A5 | Duty: reproduce Windows state errors; all-or-nothing on a bad range. |
| A6 | Freedom: leave memory zeroed or not; no check on contents. |
| A7 | Duty: 32-bit requests low 4 GB (A34a decides the floor); others above 4 GB. Freedom: lowering the top of the range is allowed as long as it stays inside the graphics range (we cap at 2^37 for the shader directory, Decision 0001). |
| A8 | Freedom: the cache mode is a no-op on the host, but the class record must freeze it at reserve time. |
| A9 | Duty: the free hook must run in front of the host free. Freedom: the host may delay or merge notes. |
| A10 | Duty: when the title protects graphics ranges, update the class record; the host call must not see the GPU bits. |
| A11 | Duty: a query returns the console fields. Freedom: nothing in a normal title relies on them, so a cheap truthful table is allowed. |
| A12 | Freedom: page numbers are ours (21-bit numbers measured). Duty: fewer-than-asked is legal, failure frees nothing, page numbers stay valid until freed. |
| A13 | Duty: refuse (NULL) a map into a non-mappable reservation. Freedom: a placeholder is a legal host form of "mappable". |
| A14 | Duty: replacement is atomic from the title's view (a CPU reader never sees a hole). Freedom: "map what stays the same, change only the rest" is invisible. |
| A15 | Duty: view protection must follow the reservation (read-only stays read-only). |
| A16 | Duty: every address of a page shows the same bytes at every moment the title can observe. Freedom: the host may hold a section view per address. |
| A17 | Freedom: cache-attribute mismatch can be an error return; the title cannot make host views differ in cache. Duty: aliases of WC pages are WC pages only (so the layer may key aliases by section + offset). |
| A18 | Freedom: behaviour for such calls is ours. |
| A19 | Duty: support 64 KB, 2 MB and scatter forms with exact per-entry semantics. |
| A20 | Duty: report partial frees honestly. |
| A21 | The layer guesses here (A21 row of section 4). Choose the console-safe behaviour (keep views readable) and count occurrences. |
| A22 | Freedom: the copy itself creates no CPU view, so a layer view at a destination needs write tracking only where the title separately gave that address a CPU mapping (count it: Q8); otherwise it may be a GPU-only view. Duty: the copy takes effect in queue order, not before earlier work. |
| A23 | Freedom: the layer may rely on the source pool staying mapped while destinations are used, and settle later work at unmap time as a check, not a wait. |
| A24 | Duty: honour 2 MB pages and the no-hazard promise (without it the copy waits for the queue to drain). |
| A25 | Duty: classify every graphics range into these types; unknown stays copied back. |
| A26 | Freedom: the layer may land WC data lazily (on first CPU touch) because reads are uncached and discouraged, but must land before the first CPU read or write. |
| A27 | Freedom: for cached noncoherent memory the title owns the sync; the layer may delay landing to the title's flush points. |
| A28 | (REF; see LD-A8.) Duty: the GPU-uncached class is never deferred (the title polls it); freedom: other classes may be landed at the next write-back point the title can observe (LD-A2, LD-A3). |
| A29 | Freedom: pieces of GPU read-only memory never need landing (the title cannot tell). Duty: classify by the newest protection (including VirtualProtect). |
| A30 | Freedom: any outcome of a GPU write into read-only memory is console-compatible (the title is in violation); dropping it is allowed, faulting is not required. |
| A31 | (REF; see GX-A10, GX-A31.) The layer guesses for raw memory; today it fences on its side (a flight's fence value is given only after landing) so a free after the title's fence is safe. |
| A32 | Duty: XMemAlloc* alignment, 32-bit option and hook replacement as on the console. |
| A33 | Freedom: until a title is seen to inspect it, a view-backed page may report as a private commit; count calls. |
| A34 | Choose the intersection when it costs nothing (32-bit range: 2 to 4 GB satisfies both statements). |

---

## 4. Code map

Status: IMPL (code implements it), ASSUMED (code relies on the title behaving; no check), VIOLATES (code contradicts the axiom), GAP (axiom has no code), plus host guesses with no axiom at the end. All files below are in the release line.

| Axiom | Where today (file:line symbol; main callers) | Status |
|---|---|---|
| A1 | `xmem.rs:133 XMemVirtualAlloc` -> `VirtualAlloc2` (:194), `track_virtual` :75; `commit` :2347 for physical pages. Callers: the title's import; `XMemAllocDefault` :530; tests. Host memory is committed at the call. | IMPL (the 4 KB lazy form: host default) |
| A2 | none (no check that a device exists) | GAP, harmless |
| A3 | `xmem.rs:133` takes `protect & HOST_PROTECTION` (0x1ff) and keeps the raw `asked` word for the class record; `memclass.rs:134 title_memory_protection`. No check that exactly one GPU protection is present. | ASSUMED |
| A4 | `xmem.rs:94-97` page constants; `xmem.rs:143-148` alignment 2 MB for 2 MB pages; placeholder path for 64 KB reservations (:157-170). Host page size is not the console's. | IMPL for alignment; 4 MB flag not rejected |
| A5 | `xmem.rs:133` passes state rules to the host; `MEM_REPLACE_PLACEHOLDER` returns `base` at once (:160-166) and only records the class. | IMPL (host does the state rules). VIOLATES for plain 64 KB-page reservations: every `MEM_64K_PAGES` reserve without commit is made a placeholder (:155), so a later `MEM_COMMIT` on part of it fails (comment "shortcut" at :150). The documentation's own example (reserve 1 GB of 64 KB pages, commit part later) does not work. |
| A6 | host pages are zero | IMPL (stricter than needed) |
| A7 | `xmem.rs:122 address_range`: 32-bit -> `(0, u32::MAX)`; else 4 GB to 2^37 (`TITLE_TOP_BITS` :113, Decision 0001), bit field honoured (:127). `XMemAllocDefault` :530 (32-bit attribute). | IMPL; top cap 2^37 is a host choice (below the 159 GB range) |
| A8 | `memclass.rs:84 CACHE_BITS`, `:134` keeps a reservation's cache bits on commit; `wcnoback.rs:51 title_memory_write_combined` (reserve only). Host side drops the bits (`HOST_PROTECTION` :101): no host effect. | IMPL (record only) |
| A9 | `xmem.rs:2575 title_virtual_free` (the only title memory import overridden; export table :2597) -> `watch.rs:6243 title_memory_freed`, `memclass.rs:173 title_memory_protection_freed`, `wcnoback` release, `untrack_virtual` :85, then host `VirtualFree`. | IMPL for free. Decommit of physical views goes through `XMemMapPhysicalPages` NULL (A14) |
| A10 | none: the title's `VirtualProtect` is not hooked (project finding: the exe imports none; DLLs unchecked). Class record is then stale after a protection change. | GAP / ASSUMED |
| A11 | `xmem.rs:301 XMemVirtualQuery`: host `VirtualQueryEx`, then `flags` = 3 for any committed page, tag 0, no page-size bits, host protection. Comment :296-300 "shortcut". Callers: the title's BVH builder only. | VIOLATES (reports a constant); harmless while only one caller is known |
| A12 | `xmem.rs:994 XMemAllocatePhysicalPages`: one section (`CreateFileMappingW`, reserve or commit) per call, a `Slice` per page, numbers from `PAGES` (`page_table_mut` :983, 21-bit `FRAMES` :1090). The 2 MB-cluster flag is read nowhere; the count is never reduced; no multiple-of-32 check; `flags` kept for the class (`note_physical` :1075). | IMPL for 64 KB; VIOLATES for 2 MB clusters (flag ignored) |
| A13 | `xmem.rs:1522 XMemMapPhysicalPages`: no check that the range is a mappable reservation; works on any placeholder (and, via `map`/`show`, over any range the title names). | ASSUMED (title obeys) |
| A14 | `xmem.rs:1522` (unmap :2416 `unmap`, then `map` :2275); `map_first` shortcut 1604 `map_kept`; `title_memory_remapping_in` (`watch.rs:6023/6047`) guards readers across the gap; test `a_read_in_place_never_meets_the_gap_of_a_remapping` :2993. Callers: title, `XMemMapPhysicalPagesScatter` :1654. | IMPL |
| A15 | `xmem.rs:2275 map`/`show` map every view read-write (comment "New contents, read-write", :2285); the reservation's protection is not applied. | VIOLATES (a read-only reservation is writable; a write that would fault on the console succeeds) |
| A16 | `xmem.rs:2275 map` creates one section view per run; `inplace.rs:425 title_memory_view` records (section, offset) -> addresses; `inplace.rs:478 has_alias`, `:497 shown_elsewhere`, `:520 pages_of`, `:570 shown_bytes`; WT consumers: `watch.rs` `protect_alias` :4348, `alias_sides` :5136. Tests: `physical_pages_map_alias_and_unmap` :2892, `pages_mapped_again_hold_what_they_held` :3375, `map_aliases_coalesces_...` :3349. | IMPL |
| A17 | no per-page cache attribute is tracked on the host; `map_alias` ( :1771) and `note_physical` (:1075) copy the view's class bits only. | ASSUMED |
| A18 | `xmem.rs:1522` handles runs per section; adjacent reservations are not told apart. | ASSUMED / n.a. |
| A19 | 64 KB and scatter: `xmem.rs:1522`, `1654 XMemMapPhysicalPagesScatter` (run coalescing `page_map_coalesce` :1694, `map_alias_coalesced` :1706, `scatter` :1883). 2 MB reservation form: the `n` entries are each mapped as one 64 KB page (`n * PAGE`); `PAGES_2M` is read only in the alloc path. | IMPL for 64 KB / scatter; VIOLATES for 2 MB reservations (title measured not to use them: "23 calls") |
| A20 | `xmem.rs:1093 XMemFreePhysicalPages`: removes known numbers, ignores unknown, always returns 1 and never writes the count. | VIOLATES (partial-free report), low risk |
| A21 | `xmem.rs:1093` drops the slices from the table only; mapped views stay readable until unmapped (comment :1089). | host guess (A21 is SILENT) |
| A22 | `queue.rs:1312 copy_page_mappings` (vtable slot; no static callers in the graph) -> `resource::page_mapper`/`many_page_mapper` -> `xmem.rs:1771 map_alias` / `map_aliases :1801` -> `title_memory_view`. Runs at call time on the CPU timeline. `_flags` is dropped (:1318). Range kinds 0..3 handled (:1350). Test: `copy_page_mappings_lets_a_title_map_run_between_ranges` (xmem.rs:3156). Destination views are CPU-reachable read-write host views, counted like title mappings in `inplace.rs:541 pages_twice`. | IMPL of the mapping; VIOLATES the timeline (immediate, not in queue order) and the "no CPU view" side (not recorded as GPU-origin) |
| A23 | no check; settle at unmap is `title_memory_remapping` (`watch.rs:6023`). | ASSUMED |
| A24 | `queue.rs:1318` ignores flags. | VIOLATES (flags dropped: no-hazard and 2 MB pages never seen) |
| A25 | `memclass.rs:87 of_protection` (classes UNKNOWN, GPU_RO, WC, COHERENT, NONCOHERENT, CPU_ONLY, UNCACHED :65-79); `allocclass.rs:42 Attrs` (`of_virtual` :122, `of_alloc` :64, `of_xmem_flags` :84). Callers: `memclass::pieces` :248 (copy-back decision), `xmem.rs:268` diagnostics. Class priority: GPU no-cache or CPU uncached -> UNCACHED; coherent; WC; else NONCOHERENT. | IMPL; GPU-execute protections (0x4000, 0x8000) are classed read-only by name (an assumption: the documentation says "executable", not "read-only") |
| A26 | `memclass.rs` doc :14-17 (reads allowed, slow); lazy landing: `lazy.rs` (WT/LD). No MEM code. | IMPL by neighbour |
| A27 | `memclass.rs` NONCOHERENT class; default copy-back as before. | IMPL (conservative) |
| A28 | `memclass.rs:87` UNCACHED = always copied back, never deferred; `wcnoback.rs:51`. | IMPL (conservative) |
| A29 | `memclass.rs:87` GPU_RO; `unified_back=ro` option (doc :30-31) leaves such pieces undeclared. Measured 0 MB a frame. | IMPL (switch default 0) |
| A30 | `memclass.rs`: no handling; a shader write into GPU_RO is simply not declared. | host guess |
| A31 | `xmem.rs:2575 title_virtual_free` -> `watch.rs:6243 title_memory_freed` (waits for an opening in progress; test `freeing_waits_for_an_opening` watch.rs:8294); fence values given after landing (`host.rs` per MINE; not re-read here); `inplace.rs:183 title_memory_freeing` lets go in-place heaps first. In-place heaps otherwise block the title's `VirtualFree`/`VirtualProtect` with error 87 (inplace.rs header :33-36). | host guess; violates A9 if the let-go fails |
| A32 | `xmem.rs:488 XMemAlloc`, `515 XMemFree`, `530 XMemAllocDefault`, `593 XMemFreeDefault`, `460 hooks`, `layout` :447 (alignment from the attribute bits), `ALLOC_32BIT` :328, `note_alloc` :504. Test `alloc_honours_alignment_and_frees` :2641. | IMPL |
| A33 | `XMemVirtualQuery` reports a host type (see A11); the title's `VirtualQueryEx` is the host's own. Views show as "mapped" with other allocation bases. | host guess |
| A34 | `xmem.rs:122 address_range` (32-bit floor 0). | ASSUMED (floor lower than the stricter 2 GB reading) |

Host guesses with no axiom behind them (all DESIGN/host, candidates for `docs/decisions/`):

| Code | What it decides | Note |
|---|---|---|
| `xmem.rs:107,185 MEM_WRITE_WATCH` | every reservation at a chosen address is write-watched on the host | WT mechanism; invisible to the title |
| `xmem.rs:113 TITLE_TOP_BITS = 37` | top of title memory (shader by-address directory 128 GiB) | Decision 0001 |
| `xmem.rs:994-1075` section per allocation, `SEC_RESERVE` vs `SEC_COMMIT` (Wine), 21-bit page numbers | host realisation of physical pages | |
| `xmem.rs:1354 map_costs`, `1465 Decoupled`, `1604 map_kept`, `1953 side_by_side`, `1983 Busy` | map-call cost shaping, `map_decouple`, `map_first` | perf switches, no console meaning |
| `xmem.rs:2554 XMemTransferMemory`, `2473 WorkingSet`, `2506 XMemGetWorkingSetStatistics` | title/system memory budget model | MEM-adjacent; kit pages for these not checked here |
| `xmem.rs:336-414 guarded_unwatched`, `FIDELITYFX_ALLOC_BYTES` | a writable alias for one library's allocation | host workaround |
| `inplace.rs` (whole) | open title memory as card heap; parts, sections, census, probe | zero-copy mechanism; depends on A9/A16/A31 |
| `memory.rs:146 Memory`, arena/directory, faults | by-address page directory for the ray-tracing builder | the console GPU just reads virtual addresses; the layer needs this because a PC GPU cannot |
| `pool.rs:235 Pool` (staging/texture blocks, 2 s rest time :13) | host upload and texture memory | no console counterpart |
| `shared.rs:68 BUDGET` / trim order | PC shared-memory budget and the order of giving back | no console counterpart |

---

## 5. Conformance tests

### 5.1 Existing tests that pin an axiom (name, file)

| Axiom | Test |
|---|---|
| A1, A5, A7 | `virtual_alloc_meets_console_constraints` (xmem.rs:2750); `title_memory_stays_within_the_by_address_directory` (:2629); `commit_limit_report_includes_request_and_system_commit` (:2845) |
| A7 | `title_memory_stays_within_the_by_address_directory` (xmem.rs:2629) |
| A12 | `page_numbers_freed_are_given_again_past_the_title_s_21_bits` (xmem.rs:2866) |
| A14, A16 | `physical_pages_map_alias_and_unmap` (:2892), `mapping_stripes_partial_remap_preserves_every_byte` (:2969), `a_read_in_place_never_meets_the_gap_of_a_remapping` (:2993), `pages_mapped_again_hold_what_they_held` (:3375), `mapping_no_pages_changes_nothing` (:3412), `every_decouple_level_maps_the_same` (:3213), `map_first_keeps_pages_in_place_and_maps_the_same_without_a_lost_write` (:3253) (all xmem.rs) |
| A16 | `a_title_thread_goes_on_using_the_rest_of_a_view` (:3043), `joined_pages_follow_page_after_page_inside_the_view` (:3340), `pages_say_where_they_are_mapped` (:3580) (xmem.rs); `the_views_say_how_much_of_a_range_is_there`, `views_say_what_one_placed_buffer_could_show`, `remapped_memory_forgets_its_views` (inplace.rs:1409/1437/1457); WT-side alias tests `an_aliased_block_opens_for_writing_under_the_lock`, `an_aliased_fault_notes_every_view_and_opens_outside_the_lock` (watch.rs:8381, 8413), `aliased_race_ported` (watch.rs:8988) |
| A19 | `a_scatter_of_many_pages_is_what_one_after_the_other_is` (xmem.rs:3093), `map_aliases_coalesces_contiguous_runs_and_reuses_exact_views` (:3349), `runs_group_consecutive_pages_of_one_allocation` (:3530) |
| A22 | `copy_page_mappings_lets_a_title_map_run_between_ranges` (xmem.rs:3156) |
| A25, A29 | memclass.rs: `classes_follow_the_newest_protection_and_the_reservations_cache_mode` (:668), `the_titles_protections_fall_in_the_kits_classes` (:708), `each_choice_leaves_only_its_classes` (:727); allocclass.rs: `attributes_are_decoded_from_their_bits` (:479), `kinds_follow_the_memory_types` (:491), `modes_leave_out_their_kinds` (:511), `runs_follow_the_innermost_kind` (:523) |
| A31 | `freeing_waits_for_an_opening`, `freed_memory_leaves_no_notes_at_every_decouple_level` (watch.rs:8294, 7505); inplace `only_private_memory_committed_whole_is_a_part`, `census_tells_private_memory_from_views` (inplace.rs:1473, 1683) |
| A32 | `alloc_honours_alignment_and_frees` (xmem.rs:2641), `guarded_unwatched_allocation_has_a_writable_alias` (:2657), `large_default_allocations_may_be_write_watched` (:2698) |
| host | pool.rs and shared.rs tests (`pieces_never_overlap_and_rest_before_they_are_used_again` pool.rs:866, `trims_cheapest_first_and_stops_when_enough` shared.rs:335, etc.): DESIGN, not contract |

Gap in the plan's list: the "range_memo alias-view test" and "zerocopy0 card probes (ignored)" were not found through the graph under those names; `perf.rs:1049 range_memo` is a function, and `host.rs:17511 written_at_does_all_first_for_pages_shown_twice` is the nearest alias test in host.

### 5.2 Missing tests (one assertion each; suggested names `contract_mem_<nn>_...`)

| Axiom | Assertion |
|---|---|
| A1 | After `XMemVirtualAlloc(64K pages, commit)` every byte of the range is readable and writable with no fault. |
| A3 | A graphics allocation without a GPU protection is recorded UNKNOWN (not CPU_ONLY): copied back like unknown memory. |
| A5 | Reserve with 64 KB pages (no mappable flag, CPU), then commit its first 64 KB: returns the address (today: fails). Reserving a reserved range fails; committing twice succeeds; commit at a base without reserve fails with ERROR_INVALID_ADDRESS. |
| A7 | A 32-bit request returns an address below 4 GB; with the stricter reading, at or above 2 GB; a non-32-bit request returns an address at or above 4 GB. |
| A8 | Commit with a different write-combine bit than the reservation leaves the class record on the reservation's cache bits (`memclass` test; extend the :668 test to the WC bit). |
| A9 | `VirtualFree` of a range clears class, write-combined and alloc-class records in one call (no record outlives the range). |
| A10 | A title `VirtualProtect` with a GPU read-only bit moves the range to class GPU_RO (needs the hook; today GAP). |
| A11 | `XMemVirtualQuery` of a read-only graphics commit returns its XMem flags (graphics) and, for a CPU-only commit, the CPU-only flag; tag round-trips. |
| A12 | `XMemAllocatePhysicalPages(2 MB clusters, 33 pages)` fails; with 64 pages returns numbers where each group of 32 is consecutive. |
| A13 | `XMemMapPhysicalPages` into a reservation made without the mappable flag returns NULL. |
| A14 | A reader thread running while a mapped range is remapped never sees a zero page (extend :2993 to many interleavings). |
| A15 | A page mapped into a read-only reservation faults on a CPU write (test must run in a child process). |
| A16 | A write through one address is read through every other address of the page, at 2, 3 and 16 addresses. |
| A17 | Mapping a WC page into a cached-class reservation returns an error and changes nothing. |
| A19 | A 2 MB reservation mapped with entries `{first page of each cluster}` shows 32 pages per entry (today: 1 page per entry). A scatter with a NULL entry unmaps only that page. |
| A20 | `XMemFreePhysicalPages` with one unknown number returns FALSE and `n` is the count freed. |
| A22 | A page-mapping copy changes no CPU-visible byte at any CPU address of the destination; a copy queued after a list does not alter what that list read (needs queue-order mapping). |
| A24 | A copy with the 2 MB flag maps 32 pages per range page; a copy without no-hazard waits for earlier lists. |
| A25 | Every protection combination in the documentation's table maps to its named class (extend :708 with the Series no-cache rows and the command-buffer rows). |
| A28 | A block of class UNCACHED is landed before any fence or label that follows its writer, with deferral switches on. |
| A29 | With `unified_back=ro`, a piece in GPU_RO memory is not declared; a piece in any other class is. |
| A31 | A free of a range that a flight in progress writes returns only after that flight has landed, or counts a violation (counter 0 across a scene). |
| A32 | `XMemAlloc` with the 32-bit attribute returns an address below 4 GB and `XMemFree` accepts it. |
| A33 | A query across a view-backed range reports one allocation, not one per view (decide first, see section 6). |

---

## 6. Open questions

| # | Question (axiom) | Cheapest measurement |
|---|---|---|
| Q1 | 32-bit floor: 2 GB or 0 (A34a) | Log the base of the title's two 32-bit allocations (the 185 MB one is flags 0x7); take the intersection (2 to 4 GB) if the host allows; check that no title code branches on the value. |
| Q2 | Does the title ever call `XMemVirtualQuery`, `VirtualQueryEx` or `VirtualProtect` on graphics memory (A10, A11, A33)? | Count calls by caller module and target range over boot plus two scenes (the project finding says the exe has no VirtualProtect; DLLs unchecked). Pass: 0 outside the BVH builder. |
| Q3 | GPU write into read-only memory (A30): faults, drops or hangs? | In a probe, count declared shader writes that land in class GPU_RO per frame (measured 0 MB so far). If 0 in every scene the question has no consumer. |
| Q4 | Free or remap of raw memory while GPU work is in flight (A31) | Existing counter of "views moved before the fence touched their pages", over a drive, a scene change and a load screen. Pass: 0. |
| Q5 | Pages freed while still mapped (A21) | Count `XMemFreePhysicalPages` calls whose numbers are still in a view. |
| Q6 | Does the title use 2 MB clusters or 2 MB reservations (A12, A19, A34b)? | Log flags of `XMemAllocatePhysicalPages` and the page-size bits of mappable reservations (already in `note_protection`/`note_physical` lines). Pass: none, then the 2 MB gaps stay a documented limitation. |
| Q7 | Page-mapping copy flags (A24, A34c): does the title pass no-hazard or 2 MB pages? | Log the flags word in `copy_page_mappings` (queue.rs:1318); one run. |
| Q8 | Is a page-mapping destination ever read or written by the title's CPU (A22)? | Map destination views no-access in a probe build; count title faults (project test 2 in ZEROCOPY-KIT-MINE section 1). Pass: 0 over two scenes. |
| Q9 | Cache attribute per mapping (A17): can the title map one page with two attributes? | Per mapping call, log the reservation's cache bits; count pages seen with two different values. |
| Q10 | Is a plain 64 KB-page reservation ever committed later (A5, the placeholder shortcut)? | Count `XMemVirtualAlloc` calls with `MEM_COMMIT` and a base inside a placeholder (the code comment says the title's 23 calls never do; the count makes it a measured fact). |

---

Process notes. Look-up order followed: code graph first (explain on `XMemVirtualAlloc`, `title_virtual_free`, `XMemMapPhysicalPages`, `map_alias`, `XMemAllocatePhysicalPages`, `copy_page_mappings`, `title_memory_view`, `title_memory_protection`, `title_memory_freed`, `of_protection`, `title_memory_freeing`; node lists of the nine files); kit graph `section`/`query` for the pages above. Plain reads were needed (a) for function bodies in `xmem.rs`, `memclass.rs`, `inplace.rs`, `queue.rs` (the graph holds callers, not bodies), (b) for kit pages the graph names but whose body is cut by its 8000-character cap (VA remarks), and (c) one grep over the kit for the sentence on GPU writes into read-only memory (A30), which the kit graph's titles do not reach. The graph shows no static callers for exports called by the title (the title's import) or for `copy_page_mappings` (vtable slot), and it misses cross-crate calls written as `victory_gpu::name(..)` from `xmem.rs`.


---

## 7. Judge's review (M8, 2026-12-01)

Every axiom's page was re-opened (documentation graph `section`; the DirectStorage and persistent-map paragraphs by heading). Changes made in this file:

- MEM-A26 retagged LIMIT -> GUARANTEE (reads of write-combined memory are legal; four files had four different tags for it; MEM owns it now).
- MEM-A30 retagged SILENT -> LIMIT (the write is a documented violation; only its outcome is unstated).
- MEM-A22 reworded: the page does not say the destination is a graphics + mappable 64 KB reservation, and "no CPU view" was an over-reading. The page says the CPU tables are not modified, nothing more. Section 3 A22 corrected to match. Generation note added.
- MEM-A24: the no-hazard "promise" marked as our reading. MEM-A13: the NULL return tied to the stated return value. MEM-A27: 64-byte line marked as that page's number (Series GPU lines are 128 bytes). MEM-A29 cut down to what the protection table says.
- MEM-A28 and MEM-A31 became REF rows (the facts live in LD and GX).
- MEM is the owner of: aliases (A16), cache attribute per page (A17), mappable reservations (A13, A14), cache mode fixed at reserve (A8), protection calls (A10), query fields (A11, A33), page-mapping copies (A22, A24), write-combined reads (A26), cached garlic (A27), GPU read-only (A29, A30). The other four cite these ids.

Code-map entries checked against the code graph (explain) and, for bodies, the worktree:

| Entry | Graph | Verdict |
|---|---|---|
| A1 `xmem.rs:133 XMemVirtualAlloc` | L133; callers `XMemAllocDefault` :532 and tests | right |
| A5 placeholder shortcut `xmem.rs:155` | body read: `placeholder = 64 KB pages and no commit` at :162 | right (line is :162 in the worktree) |
| A11 `xmem.rs:301 XMemVirtualQuery` | L301, no callers (title import) | right: host query, flags = graphics for any committed page, tag 0 |
| A12 `xmem.rs:994 XMemAllocatePhysicalPages` | L994; calls `page_table_mut` | right: the flags word is never tested for the 2 MB-cluster bit |
| A14/A19 `xmem.rs:1522 XMemMapPhysicalPages` | L1522; calls `unmap`, `map_kept`, `changing_ranges`; caller scatter :1685 | right |
| A15 `xmem.rs:2275 map` | `path::map` did not resolve (ambiguous name); body read at :2275 | right: comment "New contents, read-write"; no protection applied |
| A20 `xmem.rs:1093 XMemFreePhysicalPages` | L1093 | right: returns 1 always, the count is never written |
| A22/A24 `queue.rs:1312 copy_page_mappings` | L1312; calls `page_mapper`, `many_page_mapper` | right, with two corrections: it is the batch form's slot, and its own comment claims "done at once: every earlier submission has run", which is false with flights in the air (late / relay / behind): the violation is real only then. `_flags` unused: confirmed |
| A25 `memclass.rs:87 of_protection` | L87; called by `pieces` :267 | right |
| A31 `inplace.rs:183 title_memory_freeing` | L183; called from `watch.rs:6473 title_memory_changed` | right |
| A9 `xmem.rs:2575 title_virtual_free` | L2575; calls `untrack_virtual` :2586 (cross-crate calls not in the graph) | right |

### Struck

- MEM-A28 as an axiom of its own: duplicate of LD-A8 / LD-A9 / CP-A7 with different wording; row kept as a pointer.
- MEM-A31 as an axiom of its own: the reuse rule is stated once in GX (GX-A10, GX-A31); row kept as a pointer.
- From MEM-A22: "destinations are reservations made as graphics + mappable 64 KB" and (section 3) "a destination has no CPU view on the console": not on the page.