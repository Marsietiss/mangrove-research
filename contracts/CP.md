# CP: copies and refresh, title to card = frame preparation (contract, draft 1)

Source of axioms: the GDK documentation (page paths are relative to its markdown root; every statement is a paraphrase). Code: `crates/victory-gpu/src/{shadow,host,copykeep,copystat,safecopy,fetchmem,upload,bufpool}.rs`, `host/spans.rs`, and the callers they need (`queue.rs`, `list.rs`, `draw.rs`, `watch.rs`, `throttle.rs`, `host/place.rs`, `host/card_steps.rs`). Code lines come from the graph snapshot of the release line; lines marked (w) were read in the dev2 worktree (read only) and may differ by a few dozen lines from the graph. Owner: MAX. Date: 2026-12-01. Status: draft 1. Project leads (ZEROCOPY-KIT-MINE, -2, the findings MEM-5, MEM-12, SY-1, SY-2, SY-7, SY-9, SY-10) were each re-checked against the pages named, not copied.

Page short names used in citations:

| Short | Page |
|---|---|
| ECL | [kit-ref:a0fa9fb2] |
| W32 | [kit-ref:2e0f7eb3] |
| DIFF | [kit-ref:f1533fe9] |
| GMO | [kit-ref:2ab7229e] |
| GSS | [kit-ref:3f277511] |
| EB | [kit-ref:9e5961b5] |
| CAC | [kit-ref:798aa357] (first-console-family paper; used where the Series pages say nothing, marked) |
| GPUMEM | [kit-ref:0238014e] (first-console-family paper, same caveat) |
| HEAP | [kit-ref:193d03c3] |
| MAP | [kit-ref:d6fd3e6f] |
| ALLOC | [kit-ref:dc5a620c] |
| ACA | [kit-ref:b091199c] |
| CPM | [kit-ref:bce6fe3c] |
| WFE | [kit-ref:f03dc5b6] |
| SFI | [kit-ref:d9db9f60] |
| GWP | [kit-ref:39f69e63] |

---

## 1. Scope

CP is everything that moves bytes the title's CPU wrote (or that the layer treats as CPU-written) to where the host card reads them, in time for the submission that reads them: the per-submission asking of the write watch, the host copies of title buffers ("Shadow") and their refresh, deferred title copies and fills run at submit, upload-memory arenas, staging of textures from title memory, the copy-keep rule for texture copies, and the fault-safe copy primitive. The unit of CP is one submission (`Host::submit`). Borders: **MEM** owns what memory is (classes, views, aliases, pools, page mappings) and CP only consumes its class and alias answers; **WT** owns how a title write is found (guards, epochs, `watch.rs`) and CP only calls `ask_once` and trusts its answer ("nothing was written since stamp S"); **LD** owns the other direction (card to title: copy-back, texture read-back, landing, title-wins) and CP may only read what LD has already landed; **GX** owns lists in flight, queues, fences, descriptors and the frame throttle, and CP depends on its ordering and its landing marks (the per-flight version rule is shared and stated in CP-A18/CP-A19); **CP** itself does not translate commands or decide when a flight lands. Diagnostics files (`copystat.rs`, `bufpool.rs`, `host/spans.rs`) count CP's work and belong to it only as meters.

---

## 2. Axioms

Tags: GUARANTEE = the title may rely on it; LIMIT = the title must not; SILENT = the documentation does not say, the layer guesses; REF = stated in another contract (pointer only, not counted).

### 2.1 When the card must see what the CPU wrote

| Id | Statement (one testable claim) | Cited | Tag |
|---|---|---|---|
| CP-A1 | A list may wait on a 32-bit memory value (masked, with a compare); the wait is met when the compare is true and hangs the GPU if it never is. Stated in GX. That a CPU store made after submission can meet it follows from shared memory and polling; the page does not say who writes the word. CP's consequence stays in section 3: a wait is a refresh point. | see GX-A17, GX-A16 | REF |
| CP-A2 | No page gives, as a rule, the moment at which the GPU reads the bytes behind an address in a command (vertex, constant, root descriptor, descriptor record, upload data). What is written (Series hardware overview: a description, not a promise): the command processor fetches command packets from memory as it runs; its prefetch parser fetches index-buffer data and handles indirect arguments; the constant engine copies a draw's constants into the GPU's last-level cache before the draw starts; a wait polls its memory word until it compares true. All of these are at execution; none is at the submit call. CP-A25 bounds what the title may do in between. Owner of this silence for GX-A19, WT-A19, LD-A16. | GSS :: [section redacted] ; ECL :: [section redacted] | SILENT |
| CP-A25 | **Ordering statement 1** (stated here and nowhere else; cited by WT-A19, LD-A16, GX-A10). The title must have finished its CPU writes to memory that a list reads or writes before the GPU executes that list. In the common case that means writing before the call that submits the list; holding the list's execution back with a fence works as well. So: bytes written before the submit call are the bytes that submission reads; bytes written after the call are read by it only where the title itself held execution back (a queue wait, GX-A1, or a list wait on a memory value, GX-A17); any other write after the call is the title's race, with no promised outcome. The sentence is on the PC API page for persistent mapping shipped in the documentation; no console page restates or withdraws it, and the console pages fit it (GX-A4: nothing is flushed at the submit boundary; CP-A7: the title drains its own caches first). Added by the M8 review. | MAP :: [section redacted] | LIMIT (the title's duty; the layer's duty follows from it) |
| CP-A3 | A list may be executed before it is closed; later commands go to the GPU segment by segment (first-family page). Stated in GX. | see GX-A2, GX-A3 | REF |
| CP-A4 | A closed list may be executed again only when the GPU no longer reads it from an earlier execution. Stated in GX. | see GX-A7 | REF |
| CP-A5 | Allocator memory is reused (Reset) only when the GPU finished every list recorded from it; discouraged otherwise, debug-layer warning, unchecked in retail. Stated in GX. | see GX-A9 | REF |
| CP-A6 | Nothing is flushed at the submit boundary on this console. Stated in GX. | see GX-A4 | REF |
| CP-A7 | Before the GPU may read CPU-written data the title must have drained its own side (a write barrier for write-combined memory, a CPU cache flush of the range for cached non-coherent memory, nothing for coherent) and the GPU caches that may hold the old data must be flushed or invalidated; that driver does not flush on Map or Unmap. The rule is from the first-console-family papers; the Series pages give only the cache model (GSS) and the cached-garlic rules (MEM-A27). The PC API page for Map says Map invalidates the CPU cache where needed: the two pages disagree, and the stricter (the title drains) is taken. Owner of this fact for WT-A16, MEM-A28. | GPUMEM :: [section redacted] ; CAC :: [section redacted] ; GSS :: [section redacted] ; MAP :: [section redacted] | LIMIT (not called an error; breaking it reads old bytes) |
| CP-A8 | Whether the GPU is owed a CPU write only after a top-of-pipe invalidate, or only after the next submission, is not said: the pages describe the invalidate as what the title does (once per kickoff for constants), not as the moment from which the GPU is entitled to see the data. | CAC :: [section redacted] ; GSS :: [section redacted] | SILENT |
| CP-A9 | Cached non-coherent memory: flush around every access, one writer at a time, whole cache lines; corruption or hangs otherwise. Stated in MEM. | see MEM-A27 | REF |
| CP-A10 | Non-temporal CPU stores into cached-garlic memory (store barrier, no line flush) are not mentioned by the flush rule. | GMO :: [section redacted] | SILENT |
| CP-A11 | Upload-type heap memory is meant [REDACTED: kit text] (reading it again from the GPU's cache is acceptable); its resources stay in the generic-read state; its CPU address is commonly slow to read; re-initialising a resource every frame is named a likely poor use. All of this is advice on a PC API page shipped in the documentation: none of it is an error, and a title may do otherwise. | HEAP :: [section redacted] | GUARANTEE (what the heap type is; the advice binds nobody) |
| CP-A12 | Memory from the command-allocator allocation call is a valid GPU pointer that the CPU writes and the GPU reads at that address, with the lifetime of the associated command list; it may be write-combined and the CPU should not read it. "Lifetime of the list" is all the page says: whether that ends at the list's Reset, at the allocator's Reset, or when the GPU finished the list is open question 3. | ACA :: [section redacted] | GUARANTEE (address, same-address use, list lifetime) |
| CP-A13 | GPU-visible descriptor heaps are write-combined memory the title writes with plain stores; CPU reads of them are uncached and slow (the cached read-only alias of the older console is gone; RTV and DSV heaps are always CPU-cached); descriptor copies may take any heap as source. When the GPU reads a descriptor record is part of CP-A2; whether the title may rewrite a slot after submit falls under CP-A25. | GMO :: [section redacted] ; DIFF :: [section redacted] ; GWP :: [section redacted] | GUARANTEE |
| CP-A14 | The CPU and the GPU share one virtual address space and one copy of graphics memory; nothing refreshes, copies back or widens a store. Stated in LD (ordering statement 3). CP's consequence stays in section 3: every copy of ours is a layer artefact. | see LD-A1 | REF |

### 2.2 Reuse, lifetimes, ordering

| Id | Statement | Cited | Tag |
|---|---|---|---|
| CP-A15 | The title fences the end of GPU work on a resource and waits before the last release (GX-A10). That the same holds for raw memory it frees or remaps was marked "follows, not said" in draft 1: it is SILENT (GX-A31). | see GX-A10, GX-A31 | REF |
| CP-A16 | The origin wait is the throttle on how far the CPU runs ahead; the period is 1 to 4 intervals; an early token makes the present block until the real origin. Stated in GX. | see GX-A21, GX-A22, GX-A23 | REF |
| CP-A17 | Whether the frame throttle alone licenses the title to overwrite per-frame CPU-written memory an earlier frame's list reads is SILENT: stated once, in GX-A31. No limit on lists in flight: GX-A20. | see GX-A31, GX-A20 | REF |
| CP-A18 | Queues are not thread-safe; the title serialises its threads; one graphics queue. Stated in GX. | see GX-A11 | REF |
| CP-A19 | A list executed open holds back later work on its queue (GX-A2). The wider "queues are FIFO" is not written anywhere as a completion order (GX-A6, SILENT). The per-flight version rule rests on GX-A6 plus CP-A25, not on a stated guarantee. | see GX-A2, GX-A6 | REF |
| CP-A20 | Copies done by the GPU (memory-to-memory copies, the command processor's DMA) are carried out by the command processor when their packet is processed, on request of its prefetch parser or its micro engine, not at the title's call. They are producers like shaders: their order against draws and their results' visibility need the same fences and flushes. (Draft 1 said "in list order": the page says which engine triggers the copy, not that it keeps list order against draws.) Page-mapping copies: MEM-A22. | GSS :: [section redacted] ; CAC :: [section redacted] ; first-family paper) | GUARANTEE |
| CP-A21 | A page-mapping copy changes GPU page tables only; no-hazard skips the GPU idle. Stated in MEM. | see MEM-A22, MEM-A24 | REF |
| CP-A22 | Sync flags can name a range (range and margin variants for the instruction cache, the level-1 and the level-2 caches). A title is not obliged to use them; the measured build issues whole-memory syncs (project measurement), so no range names a refresh set. | [kit-ref:3bb613db] :: [section redacted] | GUARANTEE (ranges exist) |
| CP-A23 | GPU read-only memory: a GPU write there is a documented violation whose outcome is not promised. Draft 1's "the bytes do not change" as a GUARANTEE rested on one report; MEM-A30 is tagged LIMIT. The consequence (no copy-back, nothing to protect from a refresh) holds for a conforming title. | see MEM-A29, MEM-A30 | REF |
| CP-A24 | The title may read write-combined memory with the CPU (slow, discouraged, legal). Stated in MEM. | see MEM-A26 | REF |

Tag counts: section 7.

---

## 3. What the layer may do, and may not

| Axiom | Freedom or duty for the layer |
|---|---|
| CP-A1 | The layer may hold a submission whose list waits for a value not yet there and read title memory only after the value is met; a CPU write after submit is owed to the list only through such a wait. Duty: a wait is a refresh point, so refresh after it, not at the Execute call. |
| CP-A2 | Reading at the Execute call is legal for every list that no title wait holds back (CP-A25: the bytes are final by then) and is a DESIGN choice of ours. For a list or queue held by a title wait, the read must come after the wait is met (GX-A17, GX-A1). Reading later, up to the card's execution, is equally legal as long as the title cannot have been told (fence value, frame event) that the work was done before the read happened (GX-A12, GX-A21). |
| CP-A25 | Duty: what a submission reads is at least everything the title wrote before its submit call; no bookkeeping of ours may lose such a write (WT's journal order). Freedom: a write after the call need not be seen unless a title wait held the list. Freedom: once every reader of a range has read it, and not before, the title's next bytes may replace ours. |
| CP-A3 | Duty (open): a list executed before Close must not be snapshotted as closed. Freedom: none known; the layer needs a way to submit segments. Unhandled today (see section 4). |
| CP-A4 | The layer may re-run a list's refresh at every execution (and must, because bytes may have changed); it may not assume a re-executed list reads the same bytes. |
| CP-A5 | The layer may free per-list host memory (scratch, upload blocks, kept copies) at the list's reset only if the card has finished the flights that read it; the title cannot reuse command memory earlier, but the host copy is ours, so we hold it until landing. |
| CP-A6 | The layer may not add ordering the title lacks nor rely on a flush at submit boundaries; it may join or split the title's submissions as long as queue order and fences are kept (SY-1). |
| CP-A7 | The layer may assume the title's own drain and flush are done before the Execute call, so a plain CPU read of the bytes at submit returns what the GPU would be shown. It may not use the title's cache flush as the signal that bytes changed: the title does not have to call one for coherent or WC memory. |
| CP-A8 | The layer may not tie refresh to the title's top-of-pipe invalidates (it does not know they are required); a refresh per submission (A2) is the safe grain. A count may show whether per-invalidate refresh is legal later. |
| CP-A9 | The layer may rely on single-writer discipline for this class (the title does not write a line the GPU writes at the same time) and may take a page-granular refresh over a line only when no card write of its own is under it. Duty: do not write the title's 64-byte lines with stale data. |
| CP-A10 | No freedom: a tracker built only on the title's flush routine may miss writes; the layer must keep a path that does not depend on it. |
| CP-A11 | The layer may treat an upload-class buffer as written once and read once per use, and may skip re-reading it between submissions only when the write watch proves no write. It may not read it back to find what shaders wrote (CPU read slow, A24). |
| CP-A12 | The layer may serve this memory from its own arena at the address it returns, provided the address is a valid GPU address, stays valid at least until the list's Reset, and the bytes the title wrote are what a draw reads. It may not free it before the allocator could be reset. |
| CP-A13 | The layer may read descriptor records at submit (it reads write-combined memory, slowly); the layer may not skip re-reading a slot without a stamp, because nothing tells it which slots the title changed. |
| CP-A14 | Every CPU copy of title bytes into host memory, and every write of ours into title memory, is a layer artefact: it may be delayed, merged or dropped as long as the title cannot tell. The duty: never write a byte into title memory that neither the title nor a shader stored (bytes under a title store win; masks). |
| CP-A15 | The layer may assume the title has fenced before it frees or remaps pages under GPU work, so a refresh need not settle flights at unmap beyond a check; it must still survive a title that did not (fault-safe copy). |
| CP-A16 | The layer may hold the title's origin and flip returns until the card has landed the frames' flights, because the console does the same through frame events; it may not hand out a frame event earlier than the console would (else a legal reuse is read as a race). |
| CP-A17 | The layer must not assume the throttle licenses reuse: a refresh that overwrites a host copy an older flight still reads is a layer fault unless the older flight has landed. The safe route is a version per flight (copy-on-refresh) or a wait for the older flight. |
| CP-A18 | The layer may assume one thread submits to a queue at a time and that refresh need not lock against a second submitter; it still locks against its own helpers. |
| CP-A19 | The layer may reorder host work freely inside one submission (e.g. refresh in parallel) as long as the result equals the sequential result in list order, and it may send submissions behind each other with fences given in submission order. |
| CP-A20 | The layer may run a GPU-timeline copy on the card in queue order (no CPU involvement); doing it on the CPU at submit has no console counterpart (hazard class: the copy happens earlier than the console would). |
| CP-A21 | The layer may treat a page-mapping destination as invisible to the CPU: no refresh or guard is needed through that address. It may keep views in GPU tables only. |
| CP-A22 | The layer may use ranged syncs as a refresh or fetch set only if the title issues them; today it may not (whole-memory). |
| CP-A23 | The layer may skip refresh-protection and copy-back for GPU-read-only ranges. |
| CP-A24 | The layer may not skip landing or reading of WC memory by class alone (the "WC means write-only" assumption was refuted by a probe, MEM-2). |

---

## 4. Code map

Legend: **OK** = implements it; **ASSUMES** = relies on it without a test or switch; **VIOLATES** = contradicts it; **GUESS** = host rule with no axiom behind it.

### 4.1 Flow today (the one path every axiom hangs on)

`ExecuteCommandLists` (title slot, vtable: the graph cannot follow it) -> `queue.rs::execute` L575 (w) -> `submit_split` L213 when a list waits for a value -> `Host::execute` host.rs ~L10131 (w) -> `Host::submit` host.rs L10946 -> in order: `watch::ask_once` watch.rs L1058 (called host.rs L11184) -> `Batch::refresh_front` L14510 / `refresh_ahead` L14629 (L11254, L11256) -> `HostList::run_deferred` L13256 (L11261; runs recorded `Step::Copy/Fill/Refresh/Texture/Placed/Run`) -> `HostList::prelude` L12450 (L11263) -> `shadow::take_snapshots` shadow.rs L2714 (L11283) -> send to the card. Other callers of `Host::submit`: `send_late` L10218, `execute_own_marked` L10414, `execute_sync_internal` L10144. So **the layer reads title memory at the title's Execute call**, once per submission, plus a second asking for flights that landed meanwhile (`redo`).

### 4.2 Per axiom

| Axiom | Where the code implements or relies on it (file:line symbol; main callers) | Mark |
|---|---|---|
| CP-A1 | `list.rs` L2566 `wait_value` / L2570 `wait_value64` (title slots; graph shows no caller: vtable) -> L2548 `wait_for` stores a `ValueWait` in `VALUE_WAITS` L2493 -> `waits_by_list` L2521 <- `queue.rs::submit_split` L213 (caller L217): a list whose wait is not yet met is held (`Held::Value`) and runs when the value is there; `list.rs` L2577 `cut` splits the host list at the wait when `queue::cuts()`. Test: `a_wait_compares_the_masked_bits` list.rs L2854. | OK, with a flaw: the doc of `submit_split` says a wait holds its whole list, not only the commands after it. A title that writes the value only after it observes a fence signalled by commands earlier in that same list would deadlock. VIOLATES progress of CP-A1/CP-A19 in that shape (no occurrence known). |
| CP-A2 | The whole of 4.1: `Host::submit` host.rs L10946. Header of `shadow.rs` L1-L16 states the model: ranges "each submission reads" are brought up to date "before it runs". `HostList::defer_refresh` host.rs L12760 (<- `Shadow::refresh` shadow.rs L4923 <- `draw.rs` `set` L1375 (w), `prepare_for` L2102, `bind_timed` L2265, `root_uav` L2579, `heap_buffers` L2857 (w), `flush_for_bake` L2875, `execute_indirect` L5562, `zero_views` L6193) records the range at record time and the copy runs at submit. | ASSUMES (decision: read at the Execute call; no test pins it, no switch) |
| CP-A25 | Same path as CP-A2: `watch::ask_once` (host.rs L11184) is taken inside `Host::submit`, before `refresh_front` / `refresh_ahead` and `take_snapshots`, so every write before the title's call is in the refresh. The written exception (a list held by a title wait) is `queue.rs::submit_split` L213: the held list is submitted, and so refreshed, when its wait is met. | OK for writes before the call; ASSUMES for a wait met by a CPU store while the list is held whole (see CP-A1 row) |
| CP-A3 | `queue.rs::execute` L575 and `execute_x` L761 (token and flags dropped, `_token`, `_flags`) treat every list as closed. No code path or comment for execute-before-close found by the graph or by grep of queue.rs, list.rs, host.rs. | ASSUMES closed; unknown if the title uses it (open question 1) |
| CP-A4 | `run_deferred` L13256 loops `self.deferred().copies` at every submit, so each execution re-refreshes; `defer_refresh` dedupes only per record (`refreshed` set, key (copy, address, len)). | ASSUMES (no test of a list executed twice with a write between) |
| CP-A5 | `list.rs::reset` L738 <- `reset_x` L1932; `HostList::reset` host.rs L12082; `Shadow::refresh` doc "keeps the copy alive until the list is reset"; `upload.rs` `Upload` L32 "given back when dropped"; test `a_landed_list_gives_its_scratch_back_before_its_reset` host.rs L1787. | OK (host memory held until landing) |
| CP-A6 | No flush is added at submit boundaries; the host queue is ordered by fences in submission order (`Host::submit`, `Sent`, `wait_sent`). `VICTORY_MERGE_SUBMISSIONS` relies on it. | OK |
| CP-A7 | The layer reads title memory with plain loads (`copy_mapped` host.rs L14857; `safecopy::copy` safecopy.rs L340, one `rep movsb` with fault exit) and never flushes or fences the title's CPU caches. `list.rs::sync` L1896 turns SyncTop/BottomOfPipeX into a host UAV barrier and drops flags, address and size. | ASSUMES the title drained; correct for coherent/WC; untested for cached garlic (CP-A9) |
| CP-A8 | `list.rs::sync` L1896 does not trigger a refresh. Refresh is per submission (4.1). | OK (never uses the invalidate as a signal) |
| CP-A9 | Cached-garlic memory is handled like any other class by the write watch (`watch.rs`, guards). No flush-routine hook (finding MEM-6: nothing built). | ASSUMES; Non-temporal stores unmeasured (CP-A10) |
| CP-A10 | none | GUESS (no axiom; hole named in MEM-6) |
| CP-A11 | `list.rs` `allocate_upload` L1957 + `upload.rs` `reserve` L138, `reserve_early` L74, `Arena` L23 (arenas of 4 MiB in [4 GiB, 2^37), live for the process; reason: host shaders have 40-bit addresses). The arena is a title buffer to `shadow.rs`, refreshed like any other copy. Callers of `reserve`: `Upload::new` upload.rs L172. | OK for use; the arena placement is GUESS (a host address-width limit, no console axiom) |
| CP-A12 | `list.rs` `allocate_upload` L1957 (slot 0x4a0 "newer lists", (size, alignment) -> pointer, block pushed to the list's `uploads`, freed when the list is reset). | ASSUMES lifetime = list Reset; the documentation may mean allocator Reset (open question 3). Titles reset lists right after Execute; if a flight still reads the block the host holds it until landing (Upload dropped with the list: check). |
| CP-A13 | `descriptor.rs::title_submitted` L371 (called at Execute, `queue.rs` L575 (w)) mirrors heap records of the submitted lists to host descriptors (`VICTORY_HEAP_TICKET`). `draw.rs::heap_buffers` L2857 (w) makes every buffer view of a heap ready for a shader that indexes by a computed index (all views refreshed once per list). `shadow.rs` header L13-L16 still says such buffers "keep what their first use copied": stale doc. | ASSUMES records are read at submit; heap_buffers doc: "title writes recorded later in the same list are not seen" (a recorded CPU copy after the first use) |
| CP-A14 | The whole design is host artefact: `shadow.rs` Shadow L195; `take_now` L6670 (<- `take` L6657 <- `take_all` L6531); `merge_under_writes` L5904 and `card_merge` L7071 (store only what the card changed); `copy_stale` L6504; `safecopy::merge` L181, `put_changed` L289, `differ` L251 (tests `a_merge_puts_what_the_card_changed_and_nothing_else` L468, `merges_undo_no_write_of_other_threads` L563, `a_merge_into_missing_memory_fails` L527). | OK (the masking duty is built and tested); every copy is HOST-ONLY by A14 |
| CP-A15 | `safecopy.rs` L1-L12 (module doc): title memory may be unmapped, remapped or made read-only by other threads while we copy; `safecopy::copy` L340 reports instead of faulting (callers: `host.rs` `read` L15069, `write_mapped` L15116, `lazy.rs` `land` L550, `land_ahead` L668, `merge` L195, `put_changed` L310). `fetchmem.rs` `buffer` L54 steps a fetch buffer down when the PC has no room (module doc L1-L20). | OK for fault safety (HOST rule: a title that kept A15 would not need it); the settle at unmap is MEM/WT |
| CP-A16 | `throttle.rs` (module doc L1-L40; modes 0, flip, gate, writer, writer_n; default 0; test `level_0_is_the_default_and_waits_for_nothing` L898). Mode 0 hands out origin and flip by the clock of `frame.rs`, not by the card's landings. | VIOLATES by default: at level 0 the origin is not held on the card's work, so a title legally reusing per-frame memory via frame events can write over bytes an older flight has not read. OK at `writer`/`gate` (tests `the_gate_waits_for_the_previous_tokens_frame_and_no_more` L736, `random_writer_timelines_never_return_before_the_writers_landed` L1224). |
| CP-A17 | Per-flight version rule: `stale_under_flights` host.rs L4981, `refreshes_under_others` L5134, `under_others` L5066, `fence_before_refreshes` L5642, `flights_to_land` L5865 (`Flights` L7936), `Shadow::stale_under_writes` L5859, `take_snapshots` L2714. They make a refresh wait for older flights of the same range (tests: `a_refresh_under_another_copys_flight_waits_for_that_flight` host.rs L7859, `refreshes_under_other_copies_writes_are_found` L7830, `a_range_stays_closed_until_every_flight_that_declared_it_is_done` shadow.rs L1634, `ranges_of_more_than_one_flight_in_the_air_are_shared` L1663). The host copy itself is one buffer per title buffer: no per-flight copy of the bytes a draw reads. | ASSUMES: an older flight still reading a copy sees bytes refreshed for a later submission (the structure-plan "N+1 is given bytes an older flight will still change" is the writer half; the reader half is covered only behind throttle modes). Needs the version test (section 5). |
| CP-A18 | `Host::submit` takes one submission lock (`submitted` host.rs L10985 (w), "One submission at a time from preparation to copy-back"). Helpers: `wide_run` shadow.rs (parallel refresh). | OK |
| CP-A19 | `Step` order in `run_deferred` (host.rs L3405-L3440, Step enum): a Refresh is "once per submission... until a Copy or Run intervenes"; tests `what_is_written_is_refreshed_ahead_up_to_its_write_and_to_title_writes` host.rs L14068, `everything_is_refreshed_in_front_but_what_a_part_gave_its_shaders` L14028, `steps_that_depend_on_one_another_are_taken_in_order` card_steps.rs L2187, `placed_redirects_match_sequential_order` L2374, `retry_never_skips_the_earlier_write_to_the_recorded_source` L2072. `Batch::refresh_front` reads spans in front of the steps (parallel). | OK |
| CP-A20 | `list.rs::copy_memory` L1775 (slot 60) pushes `Step::Copy`; `run_deferred` L13256 does the CPU copy at submit (`copy_mapped` L14857 <- `run_deferred` L13295); `host/place.rs` `place_copy` L395 and `host/card_steps.rs` do some on the card in queue order (`Step::Placed`). The CPU form has no console counterpart: it happens before the earlier list's work. | VIOLATES (known): early-write class "W2"; guarded by `card_steps` read-through and tests `read_through_still_waits_for_an_untaken_cpu_reader_of_a_pending_copy` L2089, `a_copy_behind_a_flight_reads_what_the_flight_wrote` L2757, `a_copy_behind_the_list_takes_its_source` queue.rs L1552 |
| CP-A21 | `inplace.rs` (MEM) `Views`, `copy_page_mappings` queue.rs L1312-L1370 (graph snapshot of zerocopy line): `_flags` ignored, destinations registered as CPU views like a second mapping. CP asks through `watch` for those views. | ASSUMES nothing about origin; VIOLATES the axiom's content (destination is not a CPU view) in effect; MEM-owned fix |
| CP-A22 | `list.rs::sync` L1896 drops flags and range. | OK (nothing uses it) |
| CP-A23 | `memclass` GPU_RO class (MEM) says "no copy-back"; CP's refresh protects card writes only where `Flights` say shaders write. | OK by MEM; CP relies on it |
| CP-A24 | `wcnoback.rs` (LD, switch `VICTORY_WC_NO_BACK`, off by default: "not safe by contract"). CP's `take_now` L6670 reads title memory whatever its class. | OK |
| none | Code with no axiom behind it (host guesses): the 64 KiB page unit of refresh (`watch::PAGE`, shadow.rs `CopiedState` L33), windows of 4 MiB (`shadow.rs` L8941), the range memo (`memo_slot` L52, `MEMO_SLOTS` 64, `MEMO_MIN_LEN` 4096), `cheap_prep_*` (host.rs L13521 `cheap_prep_line`), `asked_spans` L4961 / `ASK_FIRST` / `ask_beside`, hashing of copies (`hash_take` L761), `copykeep.rs` (whole module: a host rule for copies of texture on the card; ported from an upstream tester: a console copy writes memory, ours writes the host copy; no axiom, it is the layer's side of CP-A14/CP-A20), `bufpool.rs`, `copystat.rs`, `host/spans.rs` (meters), `fetchmem.rs` (PC memory pressure). | GUESS (each is a performance or host-safety rule; none may change what a draw reads) |

Where the graph failed: queue slot entry points (vtable) were not linked to `execute`/`wait_value`/`copy_memory`/`allocate_upload`; `Shadow::refresh` has no callers in the graph (callers found by `grep "\.refresh(list"` in draw.rs); `HostList::run_deferred`/`submit` node ids differ from path::symbol names (`explain` by node id worked).

---

## 5. Conformance tests

Test names to use: `contract_cp_<nn>_<what>`; run with `cargo test contract_cp_` (plan 2.2). "Pins" = an existing test that already asserts the axiom.

| Axiom | Existing tests that pin it (name, file:line) | Missing tests (one assertion each) |
|---|---|---|
| CP-A1 | `a_wait_compares_the_masked_bits` list.rs L2854 | `contract_cp_01_write_after_submit_is_seen_by_the_wait`: a list waits for a value, the title writes data then the value after submit; the draw reads the data. `..._unmet_wait_holds_only_what_follows` (the commands before the wait run first) |
| CP-A2 | none | `contract_cp_02_read_moment`: assert the single named moment (submit call) so a change is deliberate: a title write before Execute is seen; a write after Execute returns is not seen by that submission. |
| CP-A25 | `no_write_is_lost_between_askers` and its variants watch.rs L10611 (the journal half); `written_at_does_first_whatever_reads_the_written_bytes` host.rs L17419 | `contract_cp_25_write_before_submit`: a title store that returns before the submit call is in the bytes that submission's draw reads, on every refresh path (front, ahead, deferred, memo). `contract_cp_25b_write_while_held`: a store made while the list is held by an unmet title wait is read once the wait is met. |
| CP-A3 | none | `contract_cp_03_execute_before_close`: a list executed open, then 3 commands appended and closed, runs all 3 in order, or the layer refuses loudly |
| CP-A4 | none | `contract_cp_04_list_executed_twice_rereads`: write A, execute, wait, write B, execute again; the second run reads B |
| CP-A5 | `a_landed_list_gives_its_scratch_back_before_its_reset` host.rs L1787 | `contract_cp_05_reset_with_flight_in_air_keeps_bytes`: reset the list right after Execute; the flight still reads the old bytes |
| CP-A6 | none (SY-1 tested once in game) | `contract_cp_06_merged_submissions_equal_split`: two submissions merged and split give the same frame |
| CP-A7 | `the_memo_never_serves_stale_bytes_under_random_title_writes` shadow.rs L10132; `any_write_in_a_memoized_range_has_it_taken_again` L10158; `switching_the_memo_while_the_title_runs_serves_no_stale_bytes` L10147; `with_the_memo_off_the_refresh_decides_as_before` L10140; `pages_never_taken_are_stale_written_or_not` L4563; `narrow_title_write_refreshes_changed_bytes_with_the_switch_on_and_off` host.rs L17344; `narrow_title_write_keeps_only_unaffected_refreshes` L17323; `written_at_does_first_whatever_reads_the_written_bytes` L17419 | `contract_cp_07_write_between_decision_and_copy`: a title write landing between the refresh's decision and its copy is seen by this or the next submission and never lost (MEM-5 claim) |
| CP-A8 | none | `contract_cp_08_sync_flags_do_not_refresh`: a SyncTopOfPipeX with the invalidate flags causes no extra title read |
| CP-A9 | none | `contract_cp_09_cached_garlic_partial_line`: a title write of 8 bytes in a 64-byte line the card also writes: bytes of the card kept, bytes of the title kept |
| CP-A10 | none | `contract_cp_10_non_temporal_store_seen` (probe, ignored, needs the card) |
| CP-A11 | `an_upload_into_a_copy_destination_is_refused` copykeep.rs L791 (related) | `contract_cp_11_upload_written_once_read_once`: arena block written, refreshed once, no second read without a write |
| CP-A12 | `every_inline_command_falls_back_to_the_table` list.rs L2891 (reaches `allocate_upload`) | `contract_cp_12_command_allocator_memory`: address valid for GPU reads, same address after the draw, survives the list's Reset while a flight reads it |
| CP-A13 | none | `contract_cp_13_descriptor_rewrite_after_submit`: rewrite slot after Execute and fence; the next submission reads the new record |
| CP-A14 | `the_merge_stores_only_what_the_card_changed` shadow.rs L1683; `a_merge_puts_what_the_card_changed_and_nothing_else` safecopy.rs L468; `merges_undo_no_write_of_other_threads` L563; `pieces_land_as_the_merge_one_by_one_lands_them` shadow.rs L8069; `bytes_copied_on_the_card_go_up_whole_at_the_next_refresh` L7576; `title_bytes_not_yet_on_the_card_are_not_taken_for_shader_writes` L1832; `two_flights_overlapping_ranges_and_a_cpu_write_in_between` L1744 | `contract_cp_14_no_stored_byte_but_theirs`: after any refresh and landing, every byte differing from the title's last store equals a shader's store (byte-level diff) |
| CP-A15 | `a_merge_into_missing_memory_fails` safecopy.rs L527; `a_refused_size_steps_down_to_the_one_that_fits` fetchmem.rs L135; `fetch_buffers_shrink_in_steps_and_always_hold_the_bytes` L111; `a_skip_is_counted_by_its_bytes` L163; `the_least_is_tried_once_more_after_a_pause_and_then_the_fetch_is_skipped` L148 | `contract_cp_15_remap_under_refresh_does_not_fault` |
| CP-A16 | `level_0_is_the_default_and_waits_for_nothing` throttle.rs L898 (pins the violation as a default); `the_gate_waits_for_the_previous_tokens_frame_and_no_more` L736; `the_flip_waits_for_the_oldest_unlanded_frame_and_nothing_else` L828; `writer_*` L1116-L1192; `random_writer_timelines_never_return_before_the_writers_landed` L1224 | `contract_cp_16_origin_not_before_flight_landed`: with the faithful mode on, origin T is never returned before frame T-1's flights landed |
| CP-A17 | `a_refresh_under_another_copys_flight_waits_for_that_flight` host.rs L7859; `refreshes_under_other_copies_writes_are_found` L7830; `a_mark_holds_for_its_copy_and_older_flights_only` L7480; `a_range_stays_closed_until_every_flight_that_declared_it_is_done` shadow.rs L1634; `sent_under_others_is_compared_after_the_landing` host.rs L7393 | `contract_cp_17_older_flight_reads_its_own_bytes`: submit N reads range R; before N runs, the title writes R for N+1 under the throttle level 0; N still reads its bytes (fails today: the one-buffer copy); the same with throttle writer must pass |
| CP-A18 | none | `contract_cp_18_two_threads_one_queue_are_serialised_by_the_title` (documents that the layer takes the title's word) |
| CP-A19 | `what_is_written_is_refreshed_ahead_up_to_its_write_and_to_title_writes` host.rs L14068; `everything_is_refreshed_in_front_but_what_a_part_gave_its_shaders` L14028; `steps_that_depend_on_one_another_are_taken_in_order` card_steps.rs L2187; `placed_redirects_match_sequential_order` L2374; `levels_do_what_the_order_does` L2467; `flights_land_in_the_order_they_were_sent` host.rs L4083; `refreshed_ranges_hold_title_memory` L17695 | `contract_cp_19_parallel_refresh_equals_sequential` (random lists, byte-equal) |
| CP-A20 | `a_copy_behind_the_list_takes_its_source` queue.rs L1552; `a_copy_behind_a_flight_reads_what_the_flight_wrote` card_steps.rs L2757; `what_no_host_copy_holds_is_refused` L2570; `a_fill_is_compared_with_title_memory` L2650; `a_refresh_of_another_host_copy_is_seen` L2560; `a_late_texture_readback_blocks_a_following_cpu_copy` host.rs L7777 | `contract_cp_20_gpu_copy_runs_in_queue_order`: a draw in submission 1 reads the old bytes of a range that a copy in submission 2 overwrites |
| CP-A21 | none in CP | `contract_cp_21_page_mapping_destination_not_asked` (MEM test, CP consumer) |
| CP-A22 | none | `contract_cp_22_whole_range_sync_names_no_set` |
| CP-A23 | `kept_tile_lists_take_no_title_bytes` shadow.rs L7545 (related) | `contract_cp_23_gpu_ro_never_overwritten_by_refresh` |
| CP-A24 | none | `contract_cp_24_wc_read_by_title_sees_card_bytes` (MEM-2 probe, ignored) |
| texture staging | `texture_checks_per_submission` host.rs L18441; `copykeep` tests L779-L898 (`an_upload_submitted_after_the_copy_is_undone` L814, `an_upload_submitted_before_the_copy_is_no_fault` L836, `a_dropped_upload_is_no_fault` L851, `every_late_upload_is_undone_and_only_whole_copies_back_settle` L865) | `contract_cp_xx_texture_refresh_reads_at_submit`: a title write to a texture's source after Execute is not seen by that submission |
| frame preparation shape | `frame_of_refreshes` host.rs L18245; `known_unchanged_refreshes_cost` L18047; `landings_title_writes_and_light_refreshes_at_once` L17816; `cheap_prep_index_finds_every_item_a_write_overlaps` L17547; `cheap_prep_title_writes_forget_the_same_as_the_walk` L17602; `bytes_under_overlapping_ranges` L18015; `submissions_add_up_without_counting_anything_twice` spans.rs L218 | none (performance counters, not axioms) |

---

## 6. Open questions

| # | Question | Cheapest measurement |
|---|---|---|
| 1 | Does the title execute a list before closing it (CP-A3)? No handling exists. | Log in `queue.rs::execute` whether a submitted list is still open (needs the open flag in `list.rs`); count over two scenes. A count of 0 settles it. |
| 2 | At which moment does the console GPU read a title-written constant or vertex byte (CP-A2): when the GPU runs the draw. The pages do not say. | WARP-free card test: on the card, write a constant after Execute and before the GPU runs the draw (hold the queue with a wait), and see which value the draw reads. Console behaviour itself cannot be measured here; the answer is the kit's wait semantics (W32) plus the title's own synchronisation. A paired A/B of the throttle writer vs 0 on the stretch bug is the practical test. |
| 3 | Does the lifetime of AllocateFromCommandAllocatorX memory end at the list's Reset or at the allocator's (CP-A12)? | Count, in the title, calls of list Reset with a different allocator while a flight reads a block: log `allocate_upload` block ids at Reset and at landing. |
| 4 | Does the frame throttle alone license reuse of per-frame memory (CP-A17)? | Per-frame census in the title: write ranges of frame N+1 that overlap read ranges of frame N-0 before frame N's fence; if 0 across a scene the layer does not need the version rule at level 0. |
| 5 | Does the console GPU see a CPU write only after a top-of-pipe invalidate (CP-A8)? | Count per frame: top invalidates (`sync` flags) against submissions, and the title's writes between an invalidate and the next submission that reads them (diagnostics in `list.rs::sync`). |
| 6 | Non-temporal stores into cached garlic (CP-A10)? | Disassemble the title's store sites in its flush routine callers; count `movnt*` outside the routine's loops. |
| 7 | Does plain `Signal` flush the GPU caches on Series (borders CP-A7)? | Not measurable here; tag only. |
| 8 | Is a descriptor record read at the draw's execution and may the title rewrite it after Execute (CP-A13)? | Probe: log descriptor writes between Execute and the next fence on the title's heaps; count 0 or not. |
| 9 | Does a wait hold the whole list on the console (CP-A1 flaw)? | Search the title's lists for a value wait that is not the first command and for a CPU write of its value after a fence of earlier commands of the same list; count shapes. |

---

## 7. Summary line

After the M8 review: 25 ids. GUARANTEE 5 (A11, A12, A13, A20, A22), LIMIT 2 (A7, A25), SILENT 3 (A2, A8, A10), REF 15 (A1, A3, A4, A5, A6, A9, A14, A15, A16, A17, A18, A19, A21, A23, A24: stated in GX, MEM or LD, kept here as pointers because sections 3 to 5 hang duties and tests on these ids). Every row has one tag now (draft 1 had five rows with two). Draft 1 counted 24 axioms, 15 / 5 / 4 by first tag.


---

## 8. Judge's review (M8, 2026-12-01)

Every axiom's page was re-opened. CP's own subject is short: when the card must have the title's bytes (CP-A25, CP-A2, CP-A7, CP-A8, CP-A10) and what the title's upload-like memory is (CP-A11, A12, A13, A20, A22). The other 15 rows were facts about lists, frames and memory that GX, MEM and LD own; they are REF rows now.

Changes made in this file:

- CP-A25 added: the persistent-map page states the ordering rule that draft 1 (here and in WT, GX, LD) called unstated. It is ordering statement 1.
- CP-A2 stays SILENT but now lists what the hardware overview does say (commands, index data, indirect arguments, constants and wait words are read at execution).
- CP-A1: the page (first-family) defines the wait; that a CPU write after submission meets it is an inference, marked. CP-A20: "in list order" removed. CP-A7: generation and a conflict between two pages noted. CP-A23: the GUARANTEE that bytes do not change is withdrawn (one report). CP-A11, A12, A13, A22: one tag each.
- Section 3 CP-A2 rewritten to the two cases (list not held: read at submit is legal; list held by a title wait: read after the wait).

Code-map entries checked against the code graph (explain) and, for bodies, the worktree:

| Entry | Graph | Verdict |
|---|---|---|
| CP-A1 `queue.rs::submit_split` L213 | L213; called by `execute` :597; calls `release_held` :288 | right; body comment confirms "a wait still holds its whole list" when cuts are off (`cuts()` is on by default with waits + split) |
| CP-A1 `list.rs::wait_value` L2566 | L2566; calls `wait_for` :2568 | right |
| CP-A2 `watch::ask_once` called at host.rs L11184 | caller `Host::submit` host.rs:11184 | right |
| CP-A2 `shadow::take_snapshots` L2714 | L2714; called by `Host::submit` :11283 | right |
| CP-A3 `queue.rs::execute` L575 | L575; calls `title_submitted` :587, `detach` :617, `release_held` :646 | right: no test for an open list |
| CP-A12 `list.rs::allocate_upload` L1957 | L1957; reached by the table test :2891 | right |
| CP-A13 `descriptor.rs::title_submitted` L371 | L371; called by `execute` queue.rs:587 | right |
| CP-A14 `safecopy::merge` L181 | L181; called by `land::piece_at` :765 and three tests | right |
| CP-A15 `safecopy::copy` L340 | L340; callers `host.rs read` :15069, `write_mapped` :15116, `lazy land` :550, `land_ahead` :668 | right |
| CP-A17 `host.rs::stale_under_flights` L4981 | L4981; called by `submit` :11202 and `settle_stale` :10647 | right |
| CP-A20 `list.rs::copy_memory` L1775 | L1775 | right |
| CP-A21 `queue.rs::copy_page_mappings` L1312 | L1312 | the row says "graph snapshot of zerocopy line": wrong, it is the release line; the rest is right |

### Struck

- CP-A23 as a GUARANTEE ("the bytes do not change"): one developer report; see MEM-A30.
- CP-A19's bracket "queues are FIFO" as a guarantee: not written (GX-A6).
- CP-A15's "same duty for raw memory (follows)": not written (GX-A31).
- CP-A1, A3, A4, A5, A6, A9, A14, A16, A17, A18, A21, A24 as axioms of their own: duplicates of GX / MEM / LD statements; rows kept as pointers.
- The second tags of CP-A11, A12, A13, A22.