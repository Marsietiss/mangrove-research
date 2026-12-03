# WT: write tracking and guards (contract, draft 1)

Step M8 of STRUCTURE-PLAN. Status: first draft, written 2026-12-01 from the code graph (release line snapshot, lines checked in `build-rel045-dev2`) and the GDK documentation.
Owner: WT. Code: `victory-gpu` `watch.rs`, `watch/mapping.rs`, `watch/submitwait.rs`, `titlewrite.rs`, `titlewrite/decode.rs`, `faultbook.rs`, `holders.rs`, `wtaudit.rs`; the hooks in `victory-hle` (`modules/xmem.rs`, `files.rs`, `dstorage.rs`, `kernel.rs`).
Sources: citations are `page path :: section heading` of the GDK documentation (paraphrased, never quoted). Project leads checked against the documentation: ZEROCOPY-KIT-MINE.md, ZEROCOPY-KIT-MINE-2.md (the project's own import scan is cited as MEASURED, not re-run here). The project's kit-findings folder was not found in the worktree `build-rel045-dev2`.
Statement ids: `WT-An` axiom (documentation), `WT-Mn` measured/project fact, `WT-Dn` design decision of ours. Tests will be named `contract_wt_<nn>_...`.

## 1. Scope

WT answers one question for the rest of the layer: which title memory did the title's CPU (or the kernel on its behalf) write since a given host copy took it, and how do we find out without the title ever noticing. It owns the write journal (per 64 KiB block, numbered askings, 4 KiB parts), the kernel write-watch askings, the read-only guards on view memory and the vectored write-fault handler that opens them, the alias rules (one physical page at many addresses), the hooks the runtime calls when the title allocates, maps, unmaps, frees or reads files into memory (`title_memory_*`, `kernel_writing`), the store/copy emulation beside a guard (`titlewrite`), and the diagnostics of all that (`wtaudit`, `faultbook`, `holders`, `submitwait`).
Borders. **MEM** owns what the memory is (reservations, classes, sections, aliases as objects, the `title_memory_*` call sites in xmem); WT consumes MEM's facts (class, view, section) and must be told every change. **CP** owns what to do with a "written" answer (which spans are copied, refresh, frame preparation, the per-flight version rule); WT only answers "written since asking N" and guarantees the ordering of that answer (WT-A19). **LD** owns bytes going the other way (card to title memory, title-wins, copy-back); WT's border is `landing`, `landed_beside`, `lazy::land_range` before a kernel write, and the rule that our own writes into title memory are told to the journal. **GX** owns lists in flight; WT knows only "a submission asks once" (`ask_once`) and the submit-time ordering. Not WT: the card-side data, shaders, pipelines, texture decode.

## 2. Axioms

Tags: GUARANTEE (the title may rely on it, so the layer must keep it true), LIMIT (the title must not do it; the documentation's word is given), SILENT (the documentation does not say; the layer guesses), REF (stated in another contract; pointer only, not counted). Where a page is for the first console family or for a PC API shipped in the documentation, that is said.

| Id | Tag | Statement (one testable claim) | Citation |
|---|---|---|---|
| WT-A1 | GUARANTEE | A title thread may write memory it committed with a writable protection at any moment, with no fault, and no wait for any GPU activity. (The documentation says plain allocation and free behave exactly as on desktop Windows; the "never faults" reading is inherited, not stated.) | [kit-ref:d132d0a4] :: [section redacted] ; [kit-ref:0c95a724] :: [section redacted] |
| WT-A2 | REF | Committed 64 KiB and 2 MiB pages are fully backed inside the allocating call (no first-touch fault); contents are not promised and not zeroed; 4 KiB pages are charged at the call and backed at first touch. Stated in MEM. | see MEM-A1, MEM-A6 |
| WT-A3 | LIMIT (inherited, "as on desktop Windows"; the documentation never uses the word error) | A write to memory never committed, decommitted, released or unmapped raises an access violation in the title. | [kit-ref:d132d0a4] :: [section redacted] ; [kit-ref:e9704767] :: [section redacted] |
| WT-A4 | REF | The protection a query reports is the one the title set; graphics protection values may be passed to other memory calls. Stated in MEM. | see MEM-A11, MEM-A10 |
| WT-A5 | REF | What the XMem query reports (base, allocation base, protections, region size, state with page-size and write-watch bits, type, flags, tag) is MEM-A11. That nothing else about the backing is observable was an over-reading and is SILENT (MEM-A33): the stock Windows query is also there. | see MEM-A11, MEM-A33 |
| WT-A6 | GUARANTEE | The documentation presents the XMem query as a diagnostics call. The write-watch state bit is switched on by the console itself for every graphics allocation whenever PIX GPU captures are possible, so its presence does not tell a title that it asked for write watching. (Retagged from LIMIT: no page tells a title not to use the call in program logic.) | [kit-ref:d132d0a4] :: [section redacted] ; [kit-ref:09a0da96] :: [section redacted] |
| WT-A7 | GUARANTEE | The console gives titles their own page-granular write tracking on ranges allocated with write watch (get with optional reset, reset, resume). A title that uses it owns the dirty state of those ranges. | [kit-ref:e95bdd5d] :: [section redacted] ; [kit-ref:13eb0607] :: [section redacted] |
| WT-A8 | LIMIT (caller's duty) | During a PIX GPU capture the title's write tracking is suspended (get returns a "cannot complete" code until resume) and the tracking state of every watched range is unknown afterwards; the caller must re-establish its baseline. | [kit-ref:13eb0607] :: [section redacted] ; [kit-ref:f92827c8] :: [section redacted] |
| WT-A9 | REF | One physical page at several addresses with different protections; a store through any address is a store to the same bytes. Stated in MEM. | see MEM-A16 |
| WT-A10 | REF | All mappings of one physical page share one cache attribute (error otherwise), so the cache class belongs to the page. Stated in MEM. | see MEM-A17 |
| WT-A11 | REF | Physical pages map only into mappable reservations; mapping over mapped pages replaces them; a null page list unmaps. Stated in MEM. (That no other title memory has a second CPU address follows from it.) | see MEM-A13, MEM-A14 |
| WT-A12 | REF | Write-combine and no-cache are fixed at reserve (MEM-A8). The draft's wider claim, that the whole memory class is constant from reserve to free, was an over-reading: protection (including the GPU protection) may be changed later by the title's own protection call (MEM-A10). | see MEM-A8, MEM-A10 |
| WT-A13 | REF | A page-mapping copy edits GPU page tables only and leaves the CPU tables as they were. Stated in MEM. | see MEM-A22 |
| WT-A14 | SILENT | What a title thread sees (old page, new page, a fault) on an address whose page a mapping call is replacing or unmapping at that moment. The documentation gives no atomicity or visibility statement for a concurrent access. | [kit-ref:e9704767] :: [section redacted] |
| WT-A15 | REF | Cached non-coherent memory: the title flushes around every access, one writer at a time, whole cache lines. Stated in MEM. | see MEM-A27 |
| WT-A16 | REF | The title drains its own side (write barrier for write-combined memory, nothing for coherent) and the GPU caches are flushed before the GPU reads CPU writes; the driver does not do it on map/unmap (first-family paper). Stated in CP. | see CP-A7 |
| WT-A17 | REF | CPU reads of write-combined memory work but are slow, and a plain store may compile to a read-modify-write (MEM-A26). The ordering of CPU writes against GPU use ("use fences"; write before the list is executed) is ordering statement 1, CP-A25. | see MEM-A26, CP-A25 |
| WT-A18 | REF | A list may be executed before it is closed and is then submitted segment by segment (first-family page). Stated in GX. WT's consequence stays in section 3: the asking belongs to the segment's submission. | see GX-A2, GX-A3 |
| WT-A19 | REF | Draft 1 called the promise "a CPU write before a submission is seen by it" SILENT. It is stated, as the title's duty, on the PC API page for persistent mapping shipped in the documentation: ordering statement 1, CP-A25. What stays silent is the exact moment of the GPU's read (CP-A2). WT's duty (section 3, A19) is unchanged: every write that happens before the submit call is in the journal before the work reads it. | see CP-A25, CP-A2 |
| WT-A20 | GUARANTEE | A file or DirectStorage read writes the title's destination by the kernel/hardware, not by title instructions; the title sees no fault and has no hook. Destination pages in use by such hardware are pinned (never moved). The request's own text calls it the same as a Win32 read. | [kit-ref:ab0d5992] :: [section redacted] ; [kit-ref:1c3fa798] :: [section redacted] |
| WT-A21 | REF | A completion notification (fence, status array, event) is signalled only after all earlier requests of the queue are complete, and the data of all of them is then immediately available. Stated in DS; WT's consequence stays in section 3: the signal is not given before the bytes are noted written. | see DS-A3 |
| WT-A22 | GUARANTEE | A DirectStorage destination (and source) may be given as an array of 64 KiB physical page numbers plus a byte offset; the hardware works on physical addresses and a virtual destination is translated at submit. That a write so made reaches every virtual address showing those pages, with no title thread involved, follows from MEM-A16 (not a sentence of these pages). | [kit-ref:ab0d5992] :: [section redacted] ; [kit-ref:b64c0f08] :: [section redacted] |
| WT-A23 | SILENT | What the title may observe in a read destination before its completion signal (nothing, part of the bytes, the old bytes), and whether a title write into a pending destination is lost, kept or merged. | [kit-ref:ab0d5992] :: [section redacted] |
| WT-A24 | GUARANTEE | File mappings (including writable ones) are CPU-only, 4 KiB-backed, never graphics memory. | [kit-ref:6c9912dd] :: [section redacted] |
| WT-A25 | GUARANTEE | Documented title-side fault hooks include the unhandled-exception filter (used by a title to flush and close files before a dump) and an out-of-process crash handler. The pages do not say these are the only ones (see WT-A26). | [kit-ref:45195dac] :: [section redacted] ; [kit-ref:372703ef] :: [section redacted] |
| WT-A26 | SILENT | Vectored exception handlers, the order of handlers, guard-page protection, and a title applying its own protection (read-only, no-access, guard) to memory the GPU also reads. Nothing is said; the title's behaviour is a measurement (WT-M2, WT-M3). | none found (searched the debug, memory and multi-process pages) |

Axiom count by tag after the M8 review: GUARANTEE 7 (A1, A6, A7, A20, A22, A24, A25), LIMIT 2 (A3, A8), SILENT 3 (A14, A23, A26), REF 14 (A2, A4, A5, A9, A10, A11, A12, A13, A15, A16, A17, A18, A19, A21: stated in MEM, CP, GX or DS, kept here as pointers because sections 3 to 5 hang duties and tests on these ids); 26 ids in all. Draft 1 had 16 / 6 / 4. (WT-A21 moved to REF when `DS.md` was written: completion order is stated once, in DS-A3.)

Project facts used as premises (not documentation):

| Id | Source | Fact |
|---|---|---|
| WT-M1 | WORKBOARD / PRIVATE notes (project) | The title uses 64 KiB commits and physical-page mappings; guarded host copies cost 5 us per protection change and 590 faults a frame in the worst measured scene (comment in `titlewrite.rs` header). |
| WT-M2 | ZEROCOPY-KIT-MINE-2 section 0 (string scan of the title's files, not an import parse) | The exe imports VirtualAlloc, VirtualFree, VirtualQueryEx, SetUnhandledExceptionFilter and the XMem family but no VirtualProtect, no write-watch call, no file-mapping call; one of its DLLs adds a vectored handler. Confirm with a real import parse before relying on a zero. |
| WT-D1 | `watch.rs` header, decision 0007 | Tracking unit is the 64 KiB console page; the kernel's 4 KiB answer is kept as 16 parts (`VICTORY_PAGE_PARTS`). |

## 3. What the layer may do, and may not

| Axiom | Freedom or duty |
|---|---|
| A1 | The layer may never let a title thread block on or fail because of our bookkeeping on its own writable memory. Any guard must open (or emulate the store) before the thread can notice; the delay is timing only. |
| A2 | The layer may skip tracking of never-committed pages and treat their contents as undefined at allocation; it need not zero. First-touch cost is ours to hide, never the title's to meet. |
| A3 | The layer may let genuine access violations (no guard, not in a mapping change) reach the title's filter unchanged; it may not turn an unmapped-page fault into silent success. |
| A4 | The layer may add its own host protection to blocks only if every title-visible query still answers with the protection the title set. If the query is host-bound, arming must stay invisible to it, or the call must be answered by us. |
| A5 | The layer may back an address with a section, a second view or a guard; it must make the query answer as a private allocation of the title's allocation base and region size. Unobservable only if the answer is ours. |
| A6 | The layer may set the write-watch bit on any graphics allocation and may report it set or clear; it may not depend on a title reading it. |
| A7 | Our askings clear the kernel's dirty bits; if a title ever uses the console's own write tracking on the same range, ours must not consume its bits (use a separate source or answer the call from the journal). |
| A8 | The layer may return a "suspended" answer where it cannot serve tracking (e.g. while a capture runs); a title must be able to re-baseline. |
| A9 | A write through any alias is a write at all aliases: the layer must note the page written once per view that a host copy holds, and must arm or open all views of a page together (`cover`/`open`). |
| A10 | The layer may keep one memory class per physical page and decide guard policy (write-combined lazy, uncached never deferred) per page, not per address. |
| A11 | Aliasing exists only inside mappable reservations; every other block has one address and needs no alias bookkeeping, so alias work can be skipped there. |
| A12 | The cache mode is decided once at reserve and may be cached by block (MEM-A8). Protection, and with it the GPU-read-only class, may change through the title's own protection call (MEM-A10), which we must see (A4). |
| A13 | The layer need not watch GPU page-table copies as CPU events; it must still track them as map changes for its own views. |
| A14 | The layer owns this gap: during a mapping change a title thread must not see an access violation on a page it never gave up, and must see either the old or the new page. Any wait we impose must be bounded and, when exceeded, fail as the console would (old page). |
| A15 | For cached non-coherent memory the title flushes and serialises itself, so the layer may take the host copy at the title's flush or at submit, whichever is later, and may treat concurrent CPU/GPU writes to one line as the title's undefined behaviour. |
| A16 | For write-combined and coherent memory the layer may not assume a flush hook; it reads at submit. It may delay reading write-combined bytes until the title can no longer change what the submit sees (the submit's asking). |
| A17 | The layer may reorder or delay host copies of write-combined stores freely between a title barrier and the title's submit; it must keep guarded blocks readable (title reads happen, also accidentally). |
| A18 | The layer's "submission" is the segment, so an asking made at the execute call is too early for commands recorded and kicked off later; the asking must be per segment submit, not per execute call. |
| A19 | (CP-A25.) The layer owes: every write that happens-before the title's submit call is in the journal before the work reads it (asking taken after the submit begins and every writer's note made before its number). It may do the asking once per submission (`ask_once`) and early (`ask_ahead`) because later writes are the next submission's, except where the title holds the list back with a wait (GX-A17): then the asking belongs after the wait is met. |
| A20 | A kernel read must find its destination writable and unguarded for its whole duration; the layer opens the blocks first and holds them open until the call ends (`kernel_writing`), then notes them written. It may not leave a guard that makes the kernel write fail: that is a short read the title takes for the file's content. |
| A21 | The layer may defer making the bytes visible in host copies until the title's completion signal, but not past it; the data of all earlier requests must be in the journal by then. |
| A22 | A physical-page write through our own view must be told as written at every address showing those pages (`title_memory_written` with `pages`), because no title address faulted. |
| A23 | The layer may choose either answer before completion; it must choose one and never expose a half-landed block as a torn guard state. Currently: opened before, noted after. |
| A24 | Memory in a file mapping need not be tracked at all; the layer may skip it. |
| A25 | Our crash reporter may stand first but must forward to the title's filter and must not call it for faults we handled. |
| A26 | The layer may install a first-in-line vectored handler, but then owes the title that a handler it installs sees only faults the console would have raised. Open: order against a title's own vectored handler. A title that sets its own protection on guarded blocks is out of contract for us (we would clobber it); we must at least detect it. |

## 4. Code map

Lines are from the graph snapshot checked in `build-rel045-dev2` (read only). "Callers" are main ones from the graph; where the graph shows only the `lib.rs` re-export, the runtime caller was found by one grep (said in section 7).
Marks: OK (implements), ASSUMES (relies on something the documentation does not give), VIOLATES (code deviates from the axiom today), HOST (code with no axiom: a host guess).

| Axiom | Where today | Mark |
|---|---|---|
| A1 | `watch.rs::install` L6522 (handler `on_write` inside, `AddVectoredExceptionHandler(1)` L6708): continues execution after opening the block; `titlewrite::store` L334 emulates the faulting store beside the guard; `watch::guard` L3629 arms read-only after a copy. Callers of arming: `host.rs` refresh paths via `guard`/`guards`. Title never sees a protection change except through VirtualQuery (A4). | OK, with timing cost (22+ lock sample tests) |
| A2 | `watch::title_memory_allocated` L2209 (forgets holes), `look_at_holes` L2229 (a hundredth per frame, "no title we know does" fill holes silently), `absent_once` L3526 (default off). | ASSUMES: memory appearing at an address with no word from the runtime is rare |
| A3 | `on_write` returns `EXCEPTION_CONTINUE_SEARCH` for faults that are not ours (L6560 area) and for reads/other codes; `came_back` L5902 waits for a mapping change then passes the fault on. | OK, but see A14 |
| A4 | `victory-hle modules/xmem.rs::XMemVirtualQuery` L301-323: calls host `VirtualQueryEx`, flags always "graphics" for committed pages, tag 0. `VirtualQueryEx` itself is not exported by the HLE (grep: only xmem.rs L24/L310 mention it): a title's call goes to the host. Armed blocks are host read-only (`watch::guard`, `protect_here` L4397). `memclass::title_memory_protection` L134 records the title's protection, but is not used to answer queries. | VIOLATES (answers show the guard's protection, host region sizes and type "mapped" for views) |
| A5 | same as A4; `title_memory_section` / `title_memory_view` (xmem.rs L375-377, 2135, 2287) keep view facts the title must not see. | VIOLATES by the same query path; measured count of such calls does not exist |
| A6 | `XMemVirtualQuery` copies the host's State (no write-watch bit decision of ours); reservations are made with the host's write watch. | OK (any value is legal), HOST for the choice |
| A7 | Not exported: no `XMemGetWriteWatch/Reset/Resume` in the HLE (grep). Our own `watch::kernel_written` L677 uses host `GetWriteWatch` with reset on the same reservation. | VIOLATES latently (a title using the call would lose bits to our askings); the title does not import it (WT-M2) |
| A8 | None. | no code (no axiom needed while A7 holds) |
| A9 | `watch::cover` L4316, `protect_alias` L4348, `open` L4487, `open_aliased_note` L5183, `alias_note` L5266, `views_mapped` L5727 (new view re-checks others), `wrote`/`landed_beside` (our writes told at all views). | OK; ASSUMES for pages shown at more than `MANY_VIEWS` (64) places: each address for itself (L4296, header text); a write through one alias is then not told at the others |
| A10 | `wcnoback.rs title_memory_write_combined` L51 and `wtaudit::class_of` L48 keep a class per allocation, not per page. | ASSUMES the class is per allocation (true while A12 holds for mappable pool pages) |
| A11 | `watch::title_memory_view` family (xmem.rs L2135) and `Guards::aliased`; `is_view` L3838 tells views from plain reservations (plain: kernel write watch; views: guards). | OK |
| A12 | `memclass::title_memory_protection` L134 stores the class at reserve/commit; `title_memory_protection_unknown` L206. | OK |
| A13 | Not tracked by WT; the runtime's page-mapping copy ends in `title_memory_remapped` L6185 for host-visible changes. | OK |
| A14 | `title_memory_remapping` L6023, `title_memory_unmapping` L6200, `title_memory_remapped` L6185, `title_memory_freed` L6243; wait-bounded `came_back` L5902 / `again_after_change` L5836 / `change_over` L5854 (bounds: 2 ms under way, 1 s). The code comment states "the console changes one page's mapping and no other's": this is not in the documentation (A14 is SILENT). | ASSUMES; VIOLATES when the bound is exceeded (the title then receives the real access violation on a page it never gave up) |
| A15 | `host.rs refresh_front` L14564 / `flush_all` L14794 (`ask_ahead`), `submit` L11184 (`ask_once`); no hook on the title's flush. `wtaudit.rs` header: "a hook on its flush routine could stand for the guards there" (a design lead, not built). | OK (reads at submit); HOST for any use of title flushes (none) |
| A16 | Same asking path; `titlewrite::import` L95 replaces the title's memcpy/memset (`VICTORY_COPY_BESIDE`, default off). | OK |
| A17 | Guarded blocks stay readable (read-only protection); `on_write` returns `CONTINUE_SEARCH` for reads except `came_back`; reads of `READONLY` views fine. | OK |
| A18 | Askings are at refresh and at `submit` (L11184), not at an execute call as such; async execute path not examined. | ASSUMES (whether a segment kickoff reaches `submit`) |
| A19 | Journal and askings: `next_asking` L115, `Journal::note` L58, `writes` L1445 / `writes_with` L1452, `asked` L1418, `ask_ahead` L798, `ask_once` L1058 / `ask_rest` L1069 / `ask_once_end` L1274 (`VICTORY_ASK_ONCE`, default off), `epochs` (`EPOCHS` L119, `written_epochs` switch), `wrote` L1287, `owner_wrote` L452. Ordering comment at `once` L1047. Callers: `host.rs` submit/refresh, `host/place.rs prepare` L252, `memory.rs` (`owner_wrote` x4). `OWNED` arenas (L395 area) are answered by the journal alone: assumes every writer tells. | OK on paper; ASSUMES that every owner of `OWNED` memory tells every write |
| A20 | `watch::kernel_writing` L5604 (+ `KernelWrite::drop`), `kernel_will_write` L5589 (calls `lazy::land_range` L701, then `writing` L5562), `title_memory_written` L5692. Callers (grep, see section 7): `hle files.rs` ReadFile L696 / fread L734, `dstorage.rs` L2329/2349/2358, `xmem.rs` L1337, `host.rs copy_mapped` L14886, `host/modmenu/memory.rs write` L680. | OK for synchronous reads; VIOLATES for overlapped reads: the window ends at the call's return (`files.rs` comment names it: "a read that goes on after the call ... lands all the same, but a refresh that guards its blocks before it does will not see it") |
| A21 | DirectStorage path `dstorage.rs` L2329-2360 notes after copy; ordering of the completion signal against our journal not examined. | ASSUMES |
| A22 | `title_memory_written(at, len, pages)` L5692 (pages: through our own view); page_writes mode `VICTORY_PAGE_WRITES` L5660 (default bit 1: open the guarded blocks under the write). Comment names the shortcut: "no title address faulted". | OK by default (bit 1); ASSUMES for textures (bit 2 off) |
| A23 | `kernel_writing` opens before; `written_unseen` L1375 notes after. Torn states are not exposed. | OK |
| A24 | `is_view`/`guard` only for xmem views; file mappings are never given guards. | OK |
| A25 | `kernel.rs SetUnhandledExceptionFilter` L267 wraps the title's filter behind `report_unhandled`; `victory-loader crash.rs` L122 registers a vectored handler with `first = 0` (last) and an unhandled filter L123. | OK |
| A26 | Handlers of ours: `watch.rs` L6708, `lazy.rs` L927, `probe.rs` L94, all `first = 1`; loader `crash.rs` L122 `first = 0`. `watch::install` is `Once`. Order among our own handlers is registration order, not a design. | HOST (no axiom); ASSUMES no title vectored handler registered first=1 after ours sees our faults first |

Code with no axiom behind it (host guesses, kept for speed, each behind a switch or a measurement): the 4 KiB parts and `VICTORY_PAGE_PARTS` (`watch.rs` L52); `OWNED` arenas (L395-L470); `MANY_VIEWS` = 64 (L4296); `absent_once` (L3526); the asking spin and priority raise (`title_raise` call in `on_write`, `lock_spin` L2962); `titlewrite` store emulation and learned sites (`SITES`, `LEARNED`: default off, `VICTORY_STORE_BESIDE`); `throttle::probe::wrote` calls in the handler; `wtaudit`, `faultbook`, `holders`, `submitwait` (diagnostics only, no behaviour).

## 5. Conformance tests

Existing tests that pin an axiom (name, file; all in `crates/victory-gpu/src`). Names are the graph's; none has the `contract_wt_` prefix yet.

| Axiom | Existing test(s) |
|---|---|
| A1 | `stores_and_copies_of_the_title_leave_the_guard`, `what_the_title_puts_in_beside_a_guard_is_told` (watch.rs L10219, L10171); `stores_do_what_the_processor_does`, `registers_are_read_and_written_as_by_the_processor`, `stores_are_told_by_their_bytes` (titlewrite/decode.rs); `a_title_thread_below_normal_holds_the_guards_raised` (watch.rs L9607) |
| A3 | `other_memory_at_a_guarded_address_keeps_its_protection` (L7400); `nothing_is_guarded_between_our_forgetting_it_and_its_unmapping` (L7371) |
| A9 | `a_write_through_another_view_is_reported_at_the_guarded_one` (L9886), `a_write_told_at_one_view_is_reported_at_the_others` (L10068), `a_write_is_reported_at_every_checked_view` (L10090), `a_view_mapped_beside_a_guarded_one_makes_it_check_again` (L10052), `a_page_of_many_views_is_guarded_one_view_at_a_time` (L10495), `no_write_through_another_view_is_lost_between_askers` (L10671) |
| A14 | `reads_in_place_and_remappings_wait_for_each_other` (L10531), `a_change_of_mapping_and_a_free_wait_for_an_arming_with_other_views` (L8542), `no_mapping_is_lost_between_askers` (L11035), `a_view_being_split_leaves_its_pages_unguarded_elsewhere` (L10468) |
| A19 | `no_write_is_lost_between_askers` (L10611) and its 7 variants (views, resting views, faults open alone, level 3, copies open unlocked, aliased blocks protect unlocked, askings pass armings; L10654-L10748); `the_parts_of_a_page_written_since_it_was_taken` (L6729); `written_pages_are_reported_to_every_asker` (L6869); `a_take_of_now_does_not_go_by_a_standing_asking` (L7672); `an_asking_passes_another_askings_arming_and_tells_it_written` (L8589); `no_note_is_lost_under_concurrent_writers_and_readers` (L11585); host.rs `written_at_does_first_whatever_reads_the_written_bytes` (L17419), `narrow_title_write_refreshes_changed_bytes_with_the_switch_on_and_off` (L17355) |
| A20 | `kernel_reads_into_guarded_blocks_after_opening` (L6909), `a_refresh_leaves_open_what_the_kernel_is_writing` (L7280), `what_the_kernel_writes_through_is_not_guarded_for_another_view` (L10428), `what_is_left_alone_is_no_known_hole` (L7331) |
| A22 | `a_write_unseen_at_one_view_names_the_other_views` (L9874), `what_is_put_in_beside_the_guards_is_told_at_every_view` (L10453), `a_title_write_that_opens_a_guard_tells_the_texture_pass_at_every_view` (L9983) |
| lock/race sample (no axiom of its own; protects A1) | the guard-lock sample named in STRUCTURE-PLAN (22 tests x 20) includes `port_guard_races_writers_refreshers_and_mappings` (L8922), `aliased_protection_*_races_*` (L8970, L8976), `faults_opening_alone_race_askings_without_a_lost_write` (L9408), `openings_for_writing_outside_the_lock_race_askings_without_a_lost_write` (L9294) |
| diagnostics | `holders.rs` 4 tests, `wtaudit.rs` 3, `watch/mapping.rs` 3, `watch/submitwait.rs` 3: pin counters, not axioms |

Missing tests, one line each (what a test could assert; "contract_wt_nn" is the intended name prefix):

| Id | Assertion |
|---|---|
| contract_wt_04 | With a block armed read-only by us, the answer the title gets from the query call has the protection the title set, the title's allocation base and region size, and type private (needs an answer path of ours; fails today). |
| contract_wt_07 | A title's own get-write-watch on a range gets exactly the pages the title wrote since its own last reset, whatever our askings did in between (fails today: not exported). |
| contract_wt_09b | A page shown at 65 addresses: a write through the first is noted at all 65 (or, if the cut stays, a test that names the cut and a counter that proves the extra views are never written). |
| contract_wt_14 | A title thread writing a page of a view during `title_memory_remapping` either completes the write to the old page or the new one and never gets an access violation; measured over 1e6 interleavings, and the bounded wait failing must fall back to the old page. |
| contract_wt_18 | A segment kickoff of an open (asynchronously executed) command list asks the journal at kickoff, not only at close. |
| contract_wt_19b | A write by thread T1 then a release/acquire hand-off to thread T2 which calls submit: the submit's asking returns the page (writer note before the asking number), at both journal modes (map and epochs). |
| contract_wt_20b | An overlapped `ReadFile` that returns pending into a guarded block still lands all its bytes and the block is told written after completion (fails today: guard window ends at return). |
| contract_wt_21 | A completion signal for a DirectStorage request is not given before the request's bytes are noted written in the journal. |
| contract_wt_22b | A DirectStorage write by physical page into a block shown at a second address is told at that address (host-side, no title fault). |
| contract_wt_24 | A block inside a file mapping is never armed and never asked about. |
| contract_wt_25 | A title unhandled-exception filter is called for a fault we did not handle and not called for one we did. |
| contract_wt_26 | A foreign vectored handler registered `first = 1` after ours is never run for a write fault on a guarded block of ours (re-registration at the head, WT-M2 follow-up). |

## 6. Open questions

| Question | Why it matters | Cheapest measurement |
|---|---|---|
| Q1. Does the title call the XMem query or VirtualQueryEx on memory in a GPU-visible reservation or an armable view, and how often? (A4/A5) | Decides whether the query violation costs anything. | Count calls by caller module and target range in one run (hook, count only). Pass bar: 0 in-range calls over boot plus two scenes. |
| Q2. Does any title DLL register a vectored handler with `first = 1`, when, relative to our install? (A26) | A foreign head handler sees our faults first. | Log each non-own `AddVectoredExceptionHandler` with its flag and caller module. Pass bar: none with first = 1 after ours. |
| Q3. How long do real remap windows last, and how many title faults meet one (the `MET` counter), and how many exceed the 2 ms bound? (A14) | The layer's only title-visible fault. | Count `came_back` success/failure and window length during a stream-heavy scene (counters exist: `MET`, `changes`). |
| Q4. How many reads of the title go on after the call (overlapped, pending)? (A20) | Violation count of the kernel-write window. | The log line `ReadFile: a read of the title's goes on after the call` exists; count its overlapped-pending calls plus `ERROR_NOACCESS` returns (`files.rs` counter). Pass bar: 0 pending into guarded memory. |
| Q5. Is any page shown at more than 64 places written by the title through one of them? (A9) | The `MANY_VIEWS` cut assumes not. | Per such page, count title writes (wtaudit already counts faults by class) and card reads of another alias. |
| Q6. What is the title's real import list for the memory and exception families? (WT-M2) | The projects' string scan may miss indirect paths. | One import-table parse of the exe and the DLLs (no game). |
| Q7. Series: is a write that happened before an execute call guaranteed visible to the lists, per memory class? (A19) | We provide it either way; the question is whether we may weaken it for cost. | Cannot be answered on this PC; the cheap check is a count of writes arriving between our submit's asking and the list's read (writes the title made after the asking but before its flush). |
| Q8. Is the console's page-mapping call visible to a concurrent CPU access atomically per page? (A14) | Would settle whether the 2 ms wait can be dropped. | Not measurable here; the documentation pages give no statement; keep the bounded wait and test the old-page fallback (contract_wt_14). |
| Q9. What does a title see in a DirectStorage destination before the completion signal? (A23) | Allows later landing. | Not decidable from the documentation; if needed, measure whether the title ever reads a pending destination (a guard read count). |

## 7. Notes on method (where the graph failed)

- The code graph shows runtime-to-GPU calls only up to the `lib.rs` re-export (`watch::title_memory_*`, `kernel_writing` appear as `imported_from lib.rs`); the callers in `victory-hle` (`xmem.rs`, `files.rs`, `dstorage.rs`) were found with one `grep` over `crates/victory-hle/src`. The test and `host.rs` callers came from the graph.
- The kit graph answered page lookups; `query` returned mostly navigation noise for broad questions, so pages were found from the project's own leads and opened with `section`. One heading and two line checks (system-memory-porting, xmemmapphysicalpages remarks, gpu-overview cache paragraph) were read with a plain file read after `section` capped at 8000 characters.
- The project's kit-findings folder was not present in `build-rel045-dev2`; the project's own findings were taken from the two ZEROCOPY-KIT-MINE files.


## 8. Judge's review (M8, 2026-12-01)

Every axiom's page was re-opened. WT is a mechanism of the layer; most of what draft 1 listed as its axioms are facts about memory, copies or lists that MEM, CP and GX own. Those 13 rows are now REF rows: the id stays (sections 3 to 5 use it), the statement is in the owner's file.

Changes made in this file:

- WT-A19 was SILENT in draft 1 and named the most consequential axiom. The promise is stated (as the title's duty) on the persistent-map page: CP-A25. Only the read moment is silent (CP-A2). The journal's ordering duty does not change, but it is now owed to a written rule, with one written exception (a list held by a title wait).
- WT-A5: "anything else is unobservable by contract" removed (over-read; MEM-A33 holds the silence). WT-A12: "class constant from reserve to free" removed (contradicted MEM-A10). WT-A6 retagged LIMIT -> GUARANTEE and reworded. WT-A22 and WT-A25: the inferred parts are marked as inferred.
- The project folder whose name carries the kit's product name is no longer named.

Code-map entries checked against the code graph (explain) and, for bodies, the worktree:

| Entry | Graph | Verdict |
|---|---|---|
| A1 `watch.rs::install` L6522, handler first=1 L6708 | L6522; callers `guard` :3661, `prepare_remapping` :6066, `safecopy::on` :327 | right (`AddVectoredExceptionHandler(1, on_write)` at :6708) |
| A1 `titlewrite::store` L334 | L334; calls `read_into`, `put_beside`, `note` | right |
| A2 `absent_once` L3526 | L3526; called by `guard` :3664 | right |
| A7 `watch::kernel_written` L677 | L677; callers `ask_rest` :1097, `writes_with` :1483, `ask_run` :1402 | right |
| A9 `watch::cover` L4316 | `path::cover` did not resolve (ambiguous); `MANY_VIEWS = 64` confirmed at :4296 and used at :2090 | right for the 64-view cut |
| A14 `came_back` L5902 | L5902; calls `again_after_change` :5911, `readable_view` | right |
| A14 `title_memory_remapping` L6023 | L6023; called by `title_memory_remapping_in` :6049 and tests | right |
| A19 `ask_once` L1058 | L1058; called by `Host::submit` host.rs:11184 and `settle_stale` :10646; calls `ask_ahead`, `ask_rest`, `ask_once_end` | right; note the second caller (`settle_stale`), which the row does not list |
| A20 `kernel_writing` L5604 | L5604; calls `lazy::land_range` :5606, `wait_opening` | right; `files.rs` ReadFile (:689 in the worktree, the row says L696) holds the window for the call only, and its comment names the overlapped case: violation confirmed |
| A22 `title_memory_written` L5692 | L5692; calls `page_writes` :5697, `page_written` | right |
| A14 `title_memory_freed` L6243 | L6243; calls `title_memory_freed_walked_first`, `wait_opening` | right |

### Struck

- WT-A5, second sentence ("anything else is unobservable by contract"): not on the page; see MEM-A33.
- WT-A12, second half ("the memory class of an address range is constant from reserve to free"): contradicted by the page MEM-A10 cites.
- WT-A19 as a SILENT axiom: the rule is written (CP-A25).
- WT-A2, A4, A9, A10, A11, A13, A15, A16, A17, A18 as axioms of their own: duplicates of MEM / CP / GX statements with other wording or tags; rows kept as pointers.