# LD: landing / copy-back (card to title)

Status: draft contract, step M8 of the structure rework. Owner: LD (zero-copy team works against it). Source of the axioms: the GDK documentation; page paths below are relative to the documentation root and are cited as `page :: section`. All kit statements are paraphrased. Project findings are cited by their own ids (MEM-n, SY-n, FP-n) and as leads only: every axiom here was re-checked against the page it cites. Code lines are from the release-line worktree (`build-rel045-dev2`, crate `victory-gpu`, paths relative to `src/`) unless said otherwise.

Tags: GUARANTEE (the title may rely on it) / LIMIT (the title must not; the text says how bad) / SILENT (the documentation does not say; the layer guesses) / REF (stated in another contract; pointer only, not counted).

---

## 1. Scope

LD is everything that carries what the card executed back into what the title's CPU can see, and the moment it is allowed to see it: (a) landing of shader and copy writes into title memory (`land.rs`, `land/`, the merge in `safecopy.rs`, `Shadow::card_merge_relay`, `exact_back`), including landing in parallel and in flight order (`Host::relay_land`); (b) texture and buffer read-backs of lists (`texback.rs`, `read_backs_but`); (c) bottom-of-pipe value writes, query and timestamp results and fence values, i.e. "telling the title" (`Late::Write`, `Late::Signal`, `fence::set`); (d) skipping or postponing a landing by class or on demand (`wcnoback.rs`, `memclass` unified_back, `lazy.rs`, `host/lazy.rs`); (e) capturing the card's copy as flight N left it (`host/flight.rs`). Not LD, on the borders: **MEM** owns what a range is (class, protection, alias, view) and LD only reads that class; **WT** owns knowing what the title's CPU wrote (guards, write watch, `landed_beside` is the one call LD makes into it); **CP** owns the other direction (title to card: refresh, sends, `merge_under_writes`; LD consumes its per-flight rule "title bytes the card has not received are not shader writes"); **GX** owns translating and ordering the work (queues, flights, frame events, throttle, which fence value a list signals) and decides when a flight has run; LD owns only what happens between "the card has run flight N" and "the title is told". Texture tiling math (XG layouts) is LD only as far as read-back writes it.

---

## 2. Axioms

| Id | Tag | Statement (one testable claim) | Citation |
|---|---|---|---|
| LD-A1 | GUARANTEE | **Ordering statement 3, first part** (which bytes a GPU store changes; with LD-A13 and LD-A14; stated here and nowhere else). CPU and GPU share one virtual address space for graphics memory, so there is one copy of it: a GPU store changes the title's bytes in place, and bytes the GPU never stores keep whatever the CPU left. There is no copy-back step on the console. (The address space is the page's statement; "one copy, in place" follows from it.) Owner of this fact for CP-A14. | [kit-ref:2ab7229e] :: [section redacted] ; [kit-ref:0238014e] :: [section redacted] |
| LD-A2 | GUARANTEE | **Ordering statement 2** (after which event a GPU write is visible to the CPU; with LD-A3 and LD-A8; stated here and nowhere else). A release event that carries cache operations performs them before it stores its fence or label value; so when that release includes a write-back of the last-level cache, a title that sees the value sees the data written before the event. Series page. Cited by MEM-A28, GX-A15. | [kit-ref:3f277511] :: [section redacted] |
| LD-A3 | LIMIT (stale read; the pages name the hazard, not "error" or "undefined") | The title must not read GPU-written data on the strength of a bottom-of-pipe or end-of-shader event alone, or without a write-back it asked for: the event only says the shaders finished, the value can be stored before earlier memory writes complete, and L2 holds GPU writes as long as it can. | [kit-ref:3f277511] :: [section redacted] ; [kit-ref:e2719064] :: [section redacted] ; [kit-ref:798aa357] :: [section redacted] |
| LD-A4 | GUARANTEE | The title chooses the cache operations done at a signal or a bottom-of-pipe value write (any set of write-backs/invalidates, including none); the bottom-of-pipe set is honoured, the top-of-pipe set of Signal2X is ignored. The documentation tells titles to use these in place of plain Signal. (The older flush-flag signal form is a first-family page.) Owner of this fact for GX-A13. | [kit-ref:01c00101] :: [section redacted] ; [kit-ref:3bb613db] :: [section redacted] |
| LD-A5 | SILENT | (Owner of this silence for GX-A14.) What a plain Signal, a fence completing, the end of ExecuteCommandLists or a drained queue promises about the visibility of earlier data writes (which caches it writes back). | (no page; closest: [kit-ref:01c00101] :: [section redacted] |
| LD-A6 | REF | Nothing is flushed at a submit boundary, so the end of a submission publishes nothing. Stated in GX. | see GX-A4 |
| LD-A7 | REF | The fence's CPU side (current value; a null-event wait returns only when the value is reached; the event call is safe from several threads). Stated in GX. LD's duty stays in section 3: a value is shown only after its landing. | see GX-A12 |
| LD-A8 | GUARANTEE | Memory of the GPU-uncached coherent type exists so that end-of-pipe write-backs (fence values, labels) are visible to the CPU at once instead of staying in a GPU cache line. That a title may therefore poll a label there without a further flush is the purpose the page gives, not a separate promise. Series only. Cited by MEM-A28, GX-A15. | [kit-ref:2ab7229e] :: [section redacted] |
| LD-A9 | GUARANTEE (text is for the older console; see LD-A26) | For cached coherent memory the CPU may read GPU-written data after the GPU caches are flushed for the range; coherence spares the CPU-side flush only. | [kit-ref:0238014e] :: [section redacted] |
| LD-A10 | REF | Cached non-coherent memory: the title flushes around each access, one writer at a time, whole cache lines. Stated in MEM. (The first-family paper adds that GPU-write / CPU-read use of it is not recommended.) | see MEM-A27 |
| LD-A11 | REF | CPU reads of write-combined memory are legal, slow and discouraged; nothing forbids reading GPU-written write-combined pages. Stated in MEM, tagged GUARANTEE there. | see MEM-A26 |
| LD-A12 | REF | The GPU must not write GPU-read-only memory (a documented memory violation; the outcome is not promised). Stated in MEM. Hence such memory never needs landing for a conforming title. | see MEM-A29, MEM-A30 |
| LD-A13 | GUARANTEE | **Ordering statement 3, second part.** The raw shader store writes 1 to 4 whole 32-bit words; 32-bit and 64-bit bottom-of-pipe value writes need a 4-byte-aligned address; ResolveQueryData writes 64-bit results at offsets that are multiples of 8. For these writers the unit the GPU names is the dword. Two limits of this axiom: the raw store takes a signed byte offset, so its address is not stated to be 4-byte aligned (alignment must be proven from the shader); and the 32-bit-fill size rule of draft 1 was not found on the pages cited and is dropped. | [kit-ref:adc5a007] :: [section redacted] ; [kit-ref:e2719064] :: [section redacted] ; [kit-ref:aec75e26] :: [section redacted] |
| LD-A14 | SILENT | **Ordering statement 3, silent part.** Whether the GPU's write-back is byte-exact for writers narrower than a dword (8/16-bit formats, masked render targets, typed stores, unaligned copy ends): which bytes of a word or line it changes besides the ones its store names. What is written: on the older console partial writes to encrypted memory are read-modify-writes of 16-byte blocks; on this console all CPU-cached graphics memory is encrypted and partial-line writes cannot always be ensured. So for CPU-cached classes a neighbour byte rewritten by the GPU is a possible console outcome; for write-combined (not CPU-cached) memory nothing is said. | [kit-ref:0238014e] :: [section redacted] ; [kit-ref:2ab7229e] :: [section redacted] |
| LD-A15 | SILENT | What the bytes hold when the title's CPU and a GPU store write the same byte (or a byte of the same dword/line) while the work is in flight, in write-combined, coherent and uncached memory (one-writer rule exists only for cached garlic, LD-A10). | (no page) |
| LD-A16 | REF | Draft 1 had this as a GUARANTEE ("the GPU reads and writes at execution time, not at submission"). The read moment is SILENT as a rule (CP-A2); what the title may write after a submission is CP-A25 (ordering statement 1); a list wait met by a later CPU store is GX-A17. That nothing versions memory for an older list is LD-A1 (one copy). | see CP-A2, CP-A25, GX-A17 |
| LD-A17 | REF | Draft 1 had "work on one queue runs in order" as a GUARANTEE. The pages give the order in which packets are processed, and say that without a fence, a partial flush or a barrier work overlaps: completion order on one queue is SILENT (GX-A6), overlap is GX-A5. Ordering against other engines only by fences or memory waits: GX-A5, GX-A17. | see GX-A6, GX-A5 |
| LD-A18 | REF | The title fences the end of its GPU use of a resource and waits before releasing it. Stated in GX (ordering statement 4). | see GX-A10 |
| LD-A19 | REF | The frame origin is handed out only when earlier frames finished and reached the display or their deadlines are still ahead; the period bounds the run-ahead; an early token makes the present wait. Stated in GX. | see GX-A21, GX-A22, GX-A23 |
| LD-A20 | SILENT | Whether a frame event or flip also publishes the data the frame's GPU work wrote (so the title may read back last frame's exposure, occlusion or feedback after the origin without a fence). | (frame-pacing pages say reuse, not visibility; FP-7 is the project's reading) |
| LD-A21 | GUARANTEE | ResolveQueryData stores each query's result in the destination when the list executes: occlusion = samples passed, binary occlusion = 0 or 1, timestamp = a tick count to compare with the queue's timestamp frequency; a bottom-of-pipe write can store the GPU or the system clock counter. | ...id3d12graphicscommandlist_resolvequerydata_public.md :: Remarks; ...write64bitvaluebottomofpipe2x.md :: Parameters |
| LD-A22 | LIMIT (the page says "undefined behavior") | Resolving a query that was begun but not ended, or never initialised, is undefined (driver data inside the heap; page fault or hang). | ...id3d12graphicscommandlist_resolvequerydata_public.md :: Remarks |
| LD-A23 | GUARANTEE | A texture the GPU wrote lies in the texture's swizzle layout (block size, microtiling, mip padding per swizzle mode), computable from the resource's layout; a CPU reader sees those bytes in that layout and nothing else. | [kit-ref:65584ff1] :: [section redacted] |
| LD-A24 | REF | A page-mapping copy changes the GPU's page tables only, on the GPU timeline; the CPU's mapping at the destination is as it was. Stated in MEM. | see MEM-A22 |
| LD-A25 | REF | Write-combine and no-cache are fixed at reserve (MEM-A8); every mapping of one physical page uses one cache mode (MEM-A17). So the cache mode of any title address is known from its reservation. The GPU protection is not fixed: the title may change it (MEM-A10), so "the class is known from the reservation" holds for the cache mode only. | see MEM-A8, MEM-A17, MEM-A10 |
| LD-A26 | SILENT | Whether GPU writes into coherent memory on this console stay in L2 until written back, as non-coherent ones do (the page that says so is for the older console; the newer cache page is silent on coherent memory). | [kit-ref:3f277511] :: [section redacted] |
| LD-A27 | SILENT | Whether calls that make the kernel read title memory (file writes, sends, DirectStorage sources) need the title's own flush/fence of GPU-written bytes, or the platform does it. | (no page) |

Counts after the M8 review: GUARANTEE 8 (A1, A2, A4, A8, A9, A13, A21, A23), LIMIT 2 (A3, A22), SILENT 6 (A5, A14, A15, A20, A26, A27), REF 11 (A6, A7, A10, A11, A12, A16, A17, A18, A19, A24, A25: stated in GX, MEM or CP, kept here as pointers because sections 3 to 5 hang duties and tests on these ids); 27 ids. Draft 1 had 15 / 6 / 6.

---

## 3. What the layer may do, and may not

| Axiom | Freedom / duty for the layer |
|---|---|
| A1 | Duty: the title never needs to know landing exists; a byte nobody stored must keep the title's value (merge stores only what the card changed). Freedom: where the card's bytes live meanwhile is ours, as long as an observer sees A2. |
| A2 | Freedom: land late, up to the moment a write-back-carrying value is given. Duty: when the layer gives such a value (fence, label), every byte of the work before it is already in title memory. |
| A3 | Freedom: before a write-back-carrying observation, the title is owed nothing; landing may be postponed, merged across flights, or never done for data nobody observes. Duty: never claim more early than we have (no value before landing it covers). |
| A4 | Freedom: a Signal2X/SignalX/label whose bottom flags carry no L2 write-back does not owe landing; landing may merge up to the next observable write-back point. Duty: read the flags (today dropped, so the layer lands for all of them: safe, costly). |
| A5 | Duty (the guess): treat plain Signal and fence completion as a full write-back. This is the one place we must be conservative. |
| A6 | Freedom: joining or splitting submissions changes nothing a correct title relies on; nothing is owed at a submission end. |
| A7 | Duty: GetCompletedValue only ever shows a value after its landing; a null-event wait must not give up. Freedom: a wait may be answered without settling flights that are not behind that value (fence_narrow). |
| A8 | Duty: label/fence words in GPU-uncached coherent memory land promptly, with their flight, never lazily (the CPU polls them). |
| A9 | Freedom: in coherent memory a landing owed at the fence is all that is owed; no extra flush by us. |
| A10 | Freedom: a title that keeps the flush rules of cached garlic cannot see unlanded GPU bytes before its own flush point, but a missed flush is the title's bug and works on the console by luck: do not rely on luck, land at the fence anyway. |
| A11 | Duty: write-combined GPU-written pages may be read by the title after the observation; any postponement (lazy, no-back) must keep a fault-in or land-before-read for them. Freedom: the read is allowed to be slow. |
| A12 | Freedom: GPU-read-only memory is never declared, hashed, fetched or landed. Duty: the class must come from the protection the title passed, including a later protect. |
| A13 | Freedom: where every writer of a dword stores whole dwords at 4-byte-aligned addresses, storing the whole dword at landing is a console-legal outcome, so "changed in part" by value is not a partial write. Duty: width and alignment must both come from the translated shader and the bound format, never a guess (the raw store's address is not aligned by rule). |
| A14 | Duty: for sub-dword and masked writers, store only the bytes proven changed (bytes, not dwords) and never read-modify-write a neighbour in write-combined memory. In CPU-cached classes a rewritten neighbour is a console-possible outcome (the text of LD-A14), which may be used only with the class proven per page (MEM-A17) and a count of how often it happens. This is the layer's guess; keep it as narrow as the evidence allows. |
| A15 | Duty (the guess): the title's bytes written after submit win over card bytes the card did not change; for bytes both wrote, order is undefined on the console too, so any outcome that is one of the two values is legal. |
| A16 | Duty: a landing must never store a byte the card did not change over title bytes the title wrote after the submission (so never "the card's whole page"). Freedom: the card may see newer title bytes than at submit (it does on the console). |
| A17 | Duty: the copy-queue fetch of flight N reads memory ordered only by N's fence; later flights' bytes seen early are legal but must not be landed as N's under a wrong fence. Freedom: a snapshot of the flight's end (flight capture) is the exact way, not a requirement. |
| A18 | Freedom: at free, decommit or remap of memory the title fenced, landings of earlier flights are already done; a check replaces a settle. Duty: still guard the frame-event reuse case (A19/A20). |
| A19 | Freedom: the throttle may withhold the origin until the frames it covers are landed; once the events are faithful, an execution-time view of title memory is indistinguishable from the console's. Duty: never hand an origin, flip or PresentX return earlier than the frames they cover have landed. |
| A20 | Duty (the guess): land a frame's read-backs before the next frame token is handed out. |
| A21 | Duty: query and timestamp results the title reads must be real GPU results (or values a real GPU could have produced), stored when the list has run, in the 8-byte unit. |
| A22 | Freedom: any value for an unresolvable query is legal; no landing is owed for it. |
| A23 | Duty: a texture read-back writes the console's layout into title memory, only the subresources the work wrote (untouched bytes keep the title's, A1). Freedom: a write that covers every byte of the allocation need not read the title first. |
| A24 | Freedom: no landing, guard or CPU-side tracking is owed through a destination address of a page-mapping copy; only the CPU-reachable address of the page needs landing. Duty: our own readers must use that address. |
| A25 | Freedom: policy by cache mode is sound (it never changes under a range). Duty: take the cache mode from the reserve call, not from a later commit; take the GPU protection from the newest protection call. |
| A26 | Duty (the guess): treat coherent memory like the rest: landing at the fence; do not poll it without a sync. |
| A27 | Duty (the guess): land pages before any host call that reads title memory for the title (file writes, sends). |

---

## 4. Code map

`Calls` shows main callers. VIOLATES = the code does something an axiom forbids the layer. ASSUMES = relies on a SILENT axiom or on a switch. NO AXIOM = host design, nothing in the kit behind it.

| Axiom | Where the code implements or relies on it | Status |
|---|---|---|
| A1, A16 | `safecopy::merge` safecopy.rs:181 (called by `land::piece_at` land.rs:704): compares card bytes with `held`, reads title 32 bytes at a time just before the store, stores only dwords that changed. `Shadow::card_merge_relay` shadow.rs:7133 (leaves out bytes where the CPU side holds title bytes the card had not received), `merge_under_writes` shadow.rs:5904, `put_changed` safecopy.rs:289, `exact_back` shadow.rs:3505. Calls: `Host::relay_land` host.rs:9806 -> `hand_back.merge()`; `Host::settle` host.rs:10475 (`hand_back` host.rs:8349). | holds; the "title wins" rule lives in the three functions together |
| A2, A3, A5, A7, A20 | `Host::relay_land` host.rs:9806: all merges, then `copy_back_done` per flight, then in line order read-backs (`read_backs_flight` host.rs:8297), `Late::Write` (host.rs:9897), `Late::Signal` -> `fence::set` fence.rs:211 (host.rs:9901). Test: shadow.rs:8026. Same order in `settle` host.rs:10604-10605. `fence::completed` fence.rs:83 shows only values set after landing. Calls of relay_land: `relay_worker` host.rs:6844. | holds; conservative by design (a fence is given after landing = superset of any flush, A5 guess) |
| A4 | `queue::signal2_x` queue.rs:766 and `signal_x` queue.rs:916 drop the flush arguments; `list::write32/write64` list.rs:2628/2632 drop `_flush`; `Written` values stored by `defer_write` list.rs:2702 -> `Late::Write`. | ASSUMES: every signal and label is treated as write-back; the freedom of A4 is unused. The newer-console forms `Write32/64BitValueBottomOfPipe2X` are not in the list tables (not verified on this line; the zero-copy notes say so for their branch). |
| A6 | `late()` host.rs:3830 and its list of observation points 1-6 (host.rs:3790-3825); `relay_wait` host.rs:6706 with `WHY_*` host.rs:4638; `late_blocked` host.rs:4698, `stale_under_flights` host.rs:4983, `late_met` host.rs:6486. | holds (these are where the layer decides the title can observe) |
| A7 | `fence::set_event_on_completion` fence.rs:95, `block_until` / `stand_for` fence.rs:~120-180 with `STAND` = 250 ms, `settle_for_fence` host.rs:6573, `fence_narrow`. | **VIOLATES**: a null-event wait gives up after at most about 2 x 250 ms and returns `E_NOTIMPL`; with `late()` off it returns `E_NOTIMPL` at once. The kit says it returns only when the value is reached. |
| A8 | Labels are `Late::Write` after their flight; no class check. | ASSUMES: lands with its flight in all classes (right, nothing postpones a label); no axiom test pins it |
| A9, A26 | no coherent special case; `memclass` class COHERENT, landed like all. | ASSUMES (A26 silent) |
| A10 | `memclass` cached-garlic class, landed like all; `unified_back` classes list. | ASSUMES (no flush tracking) |
| A11 | `lazy.rs`: `on_fault` lazy.rs:933, `land_range` lazy.rs:701, `land_ahead` lazy.rs:650, `slot_for` lazy.rs:330 (fault-in keeps A11). `wcnoback::card_only` wcnoback.rs:154 and `memclass::leaves` memclass.rs:435 (no landing at all). Switches: LAZY_LAND off; WC_NO_BACK 0; unified_back 0 (defaults). | lazy: holds with gaps (see A27). wcnoback and unified_back=1: **VIOLATE** when on (the file headers say "not the console's contract"); off by default |
| A12 | `memclass` `GPU_RO` memclass.rs:~67, `of_protection` memclass.rs:87, `unified_back=ro`. | holds for protections given at allocation; a later protect call is not seen (zero-copy notes, unverified here) |
| A13, A14 | `safecopy::merge` stores whole dwords that differ (bytes only at unaligned ends); `Shadow::keep_stores` shadow.rs:6783 (sends only dwords the title changed) for the opposite direction. | ASSUMES: "differs in value" is not "was stored"; the dword merge is console-legal only for dword writers, and the layer never learns the writer width |
| A15 | merge reads title just before store (safecopy.rs:181 doc); `late_exact` host.rs:3871 (title's if shader wrote first, shader's if later); `merges_undo_no_write_of_other_threads` test. | ASSUMES (silent); a title byte stored into a changed dword between the read and the store is lost, a small window |
| A17 | `host/flight.rs`: `on()` flight.rs:30, `make_capture_gear` flight.rs:468, `capture_pass` flight.rs:551 (copy-queue fetch reads the flight's end, not the live card side); `relay_card_back` host.rs:9422, `card_done` host.rs:9339. Default `VICTORY_FLIGHT_CAPTURE=0`. | ASSUMES with capture off: the fetch reads the live card side and later flights' bytes may land under flight N (legal by A3, repaired by `host/torn.rs`) |
| A18, A19 | `throttle.rs` (`gate`, `writer`, `writer_n`), `throttle::probe::landed` called at the end of `relay_land` host.rs:~9955; `title_virtual_free` in the hle crate (border: MEM/GX). | border; LD supplies `landed_items` |
| A21, A22 | `list::resolve_queries` list.rs:1830, `list::value_written` list.rs:2655, `Written` queue.rs (GpuTimestamp, SystemTimestamp). | **VIOLATES A21**: results are made up (occlusion always 1<<20 samples, binary always visible, pipeline statistics 0, timestamps = our own clock; comment "shortcut"). The title is told "visible" for everything |
| A23 | `texback.rs`: `kinds` texback.rs:42 (default 4 kinds), `record` :306, `land` :405, `land_with` :413, `tile_all` :526, `differing` :658, `dropped` :591 (read-back dedupe), `texback_plan` host.rs:8272, `read_backs_but` host.rs:8309. Tests below. | holds for the kinds it covers. **VIOLATES A1/A23** for any other GPU-written texture the title reads (no read-back at all), and for layouts without an address equation (skipped); NO AXIOM for "by kind, not by texture" (copies textures the title never reads: `shortcut` in the file header) |
| A24, A25 | `inplace::beside` inplace.rs:652 and `watch::landed_beside` watch.rs:3376 (land through our own view of the same pages, tell the guards); `land::beside_on`. `memclass::title_memory_protection` and `allocclass` for the class. | holds |
| A27 | `lazy.rs` header "Not seen": kernel reads of lazy pages (`WriteFile`, `send` passed to the host) would fail. `texback`/merge need no such path. | ASSUMES (silent); lazy only |
| (no axiom) | Landing threads and job size (`land::Pool` land.rs:199, `JOB` land.rs:40, `threads` land.rs:51); one landing thread, flights land in line order (`relay_worker`, `landable`, host.rs:4083 test); lazy compare (`host/lazy.rs` narrow :68, hold_back :177, sweep :229: loses shader bytes in a page the CPU sends up before the piece's compare, per its header); `FINISHED`/`bury`; 250 ms bound in A7. These are host guesses or performance design; none follows from a console statement. | host guess |
| (not in this tree) | `inplace_land.rs` (landing in place with masked stores) is on the zero-copy branch only; the release-line graph has no node for it. Its class_out (zero-copy notes: lines 868-871) is a lead, not checked here. | not mapped |

---

## 5. Conformance tests

### Existing tests that pin an axiom (found through the graph; name, file)

| Axiom | Test | File |
|---|---|---|
| A1, A16 | `the_merge_stores_only_what_the_card_changed` | shadow.rs:1683 |
| A1 | `a_merge_puts_what_the_card_changed_and_nothing_else`; `merges_undo_no_write_of_other_threads` | safecopy.rs:468; :563 |
| A1 | `a_merge_into_missing_memory_fails` (title memory unmapped: no fault, no loss) | safecopy.rs:527 |
| A1, A15, A16 | `landings_and_title_bytes_going_in_keep_each_others_bytes`; `two_flights_overlapping_ranges_and_a_cpu_write_in_between`; `a_capture_merged_behind_its_sends_changes_only_what_its_flight_wrote` | shadow.rs:8135; :1744; :7871 |
| A1, A16 | `landings_beside_the_title_and_its_refreshes_lose_nothing`; `only_what_a_fetch_behind_the_flight_brought_is_left_out`; `a_piece_lands_what_the_card_wrote_in_its_parts`; `ordered_pieces_hold_the_same_bytes` | land/tests.rs:259; :133; :150; :90 |
| A1 | `a_landing_leaves_the_same_bytes_on_any_count_of_threads`; `pieces_land_as_the_merge_one_by_one_lands_them` | shadow.rs:8004; :8069 |
| A2, A3 | `the_title_is_told_only_after_every_piece_landed` (value stored after the landing join is never seen before any piece) | shadow.rs:8026 |
| A2, A17 | `flights_land_in_the_order_they_were_sent`; `a_piece_flagged_under_one_range_is_fetched_under_all` | host.rs:4083; :4102 |
| A2, A7 | `the_title_goes_on_and_is_told_in_order`; `with_the_drain_the_line_and_the_landings_never_stand_for_each_other` | queue/behind.rs:1519; :1732 |
| A7 | `a_wide_fence_wait_settles_first`; `a_narrow_fence_wait_settles_once_it_has_stood` | fence.rs:315; :367 |
| A16, A17 | `a_range_stays_closed_until_every_flight_that_declared_it_is_done`; `ranges_of_more_than_one_flight_in_the_air_are_shared`; `a_landing_fetches_the_newest_end_it_has`; `parts_come_from_their_slot_or_the_live_side_in_order`; `the_arena_gives_room_in_order_and_takes_it_back_only_at_release` | shadow.rs:1634; :1663; host/flight.rs:672; :694; :603 |
| A16 | `a_card_copy_lands_after_the_give`; `a_copy_behind_a_flight_reads_what_the_flight_wrote`; `a_refresh_under_another_copys_flight_waits_for_that_flight`; `the_writer_wait_lands_only_up_to_the_last_writer` | tiles.rs:1164; host/card_steps.rs:2757; host.rs:7859; :7979 |
| A19 | `random_writer_timelines_never_return_before_the_writers_landed`; `the_flip_waits_for_the_oldest_unlanded_frame_and_nothing_else`; `writer_covers_older_frames_writers_and_needs_no_landing_without_writers` | throttle.rs:1224; :828; :1143 |
| A11 | `a_lazy_landing_is_put_in_title_memory_when_the_cpu_reads_it`; `lazy_landings_and_reads_on_several_threads`; `what_is_left_behind_is_told_as_written`; `a_copy_read_too_often_backs_off`; `which_copies_may_be_lazy` | shadow.rs:8271; :8366; :8467; lazy.rs:1036; :1081 |
| A11, A12 | `the_class_rule_never_skips_a_copy_back_the_title_can_read` (it documents that the class rule is not the contract); `wc_no_back_keeps_only_big_write_combined_card_copies`; `write_combined_regions_are_whole_and_go_on_release` | shadow.rs:10823; :10595; wcnoback.rs:283 |
| A23 | `a_texback_view_exposes_its_mip_and_slices`; `only_readbacks_for_changed_allocations_are_invalidated`; `differing_finds_the_first_and_the_end_of_the_last_changed_byte`; `a_whole_read_back_lands_the_same_bytes_without_reading_the_title`; `only_a_read_back_a_later_one_covers_before_the_title_looks_is_dropped`; `dropped_read_backs_leave_the_same_bytes_wherever_the_title_looks`; `texback_switches_start_off`; `a_late_texture_readback_blocks_a_following_cpu_copy` | texback.rs:741; :708; :686; :904; :952; :992; :942; host.rs:7755 |
| A24 | `what_is_put_in_beside_the_guards_is_told_at_every_view`; `a_write_told_at_one_view_is_reported_at_the_others` | watch.rs:10453; :10068 |
| A13 | `changed_runs_are_exactly_the_bytes_that_differ` | shadow.rs:3917 |

### Missing tests (each one line a test could assert; names to start `contract_ld_<nn>_`)

| Axiom | Assertion |
|---|---|
| A1 | After a landing, every byte of title memory outside the card's changed bytes equals its value before the landing, for random title writes on other threads (stress version of the merge test over a whole `relay_land`). |
| A2/A3 | A fence value read through `GetCompletedValue` on thread B never precedes the last byte of every flight it covers in title memory (the shadow test, but through `Host::relay_land` and `fence::set`, not a stand-in). |
| A3 | With flight N not yet run, title memory holds none of N's changed bytes and no fence/label of N is stored (WARP host). |
| A4 | A Signal2X whose bottom flags carry no write-back is answered after landing today; test pins current behaviour, and a second test (when freedom is used) asserts that its fence may be set before landing yet no label with write-back ever is. |
| A5 | A plain Signal is never set before the landing of all flights ahead of it on its queue. |
| A7 | A blocking `SetEventOnCompletion(value, null)` returns only with `S_OK` once the value is reached, however long the flights take (fails today after about 500 ms: pins the violation). |
| A8 | A label stored in a GPU-uncached coherent range is stored with its flight, never held by lazy/no-back. |
| A11 | For a write-combined range with landing postponed, a title read, a title write to another byte of the page, and a host call reading the page all see the card's bytes. |
| A12 | A range whose protection is GPU-read-only is never declared, hashed, fetched or landed, also after a later protect to writable (second half expected to fail today). |
| A13 | A dword the card stores whole with the same high bytes lands as the card's four bytes (whole-dword rule) only for writers proven 4 bytes wide. |
| A14 | For a byte-wide writer (R8 target, masked target) only the changed bytes are stored; the neighbouring byte written by the title in flight survives. |
| A15 | A byte both written by title (after submit) and by the card ends as one of the two values, never a third, and a title byte beside a changed dword is not undone except in the documented window. |
| A16 | A title write made after submission and before landing survives the landing of a flight that did not write that byte (any page-whole or range-whole path). |
| A17 | With flight capture on and off, flight N's landing never stores a byte only flight N+1 wrote under N's fence. |
| A19 | The origin, flip and PresentX returns are never given before the landing of the frames they cover (throttle with gate on, random timelines). |
| A20 | Read-backs (buffer and texture) of frame N are in title memory before the origin of frame N+P is handed out. |
| A21 | A timestamp resolved twice in order reads non-decreasing ticks; an occlusion query over an empty draw reads 0 (fails today: pins the violation). |
| A22 | Resolving an unended query writes nothing and cannot hang the host. |
| A23 | For every default read-back kind, tiling then untiling through the layout reproduces the card's texels; a texture of another format that shaders write and the title reads is landed (fails today). |
| A24 | A landing for a block addressed through a page-mapping destination writes through the pool view and the destination view reads the same bytes. |
| A25 | Classifying a range from its reserve call is unchanged by a later commit with other flags. |
| A27 | A host file write from a lazy-ahead page lands the page first (fails today if the runtime passes the call straight to the host). |

---

## 6. Open questions

| # | Question (axiom) | Cheapest measurement |
|---|---|---|
| Q1 | What does a plain `Signal` / fence completion flush on this console? (A5) | Disassemble the kit's own sample or the title's signal path once; or one PIX capture of a plain signal: read the release packet's cache bits. |
| Q2 | Do GPU writes into coherent memory stay in L2 until written back on this console? (A26) | Small WARP-free card test is impossible here; one console-side or documentation-side check: PIX capture of a dispatch into coherent memory and look for the write-back flag in the release packet. Until then land at the fence. |
| Q3 | Is the GPU's write-back byte-exact for partial writers? (A14) | Count, per flight, partly changed dwords split by the narrowest declared writer width (zero-copy note V1 pass bar: at least 90 percent of partly changed dwords on pages whose writers are all 4 bytes or wider). |
| Q4 | What does a byte written by both sides in flight hold? (A15) | Count would-blend events per run: dwords where the title's CPU side differs from the card's and both differ from `held` (shadow, loads only). |
| Q5 | Does the title ever read GPU-written write-combined pages after an observation, and how many? (A11) | Reader probe by class over two scenes plus driving (`probe/class.rs`): touched write-combined blocks per frame against landed blocks (earlier probe: 5,089 reads in 75 blocks of 64 KiB). |
| Q6 | Do frame events publish data? (A20) | Count title reads of read-back buffers (exposure, occlusion) against the fence or frame event that precedes them; fail if a read has no fence in between and the buffer is GPU-written. |
| Q7 | Which textures does the title read on the CPU after the GPU wrote them? (A23) | Read-watch run (`VICTORY_READ_WATCH=1`) listing read textures by width, height and format; compare with the four default kinds. |
| Q8 | Does the title ever issue Write32/64BitValueBottomOfPipe2X, SignalX with flush flags, or ranged syncs? (A4) | Missing-slot warning plus a count of syncs by flag shape (the earlier census: only whole-memory shapes). |
| Q9 | Which host calls read title memory for the title while lazy pages are ahead? (A27) | Count the runtime's passthrough calls (`WriteFile`, `send`) whose buffer lies in a lazy slot; pass bar 0 in two scenes. |
| Q10 | May a layer return invented query results? (A21) | None needed: the documentation defines the values; measure only which queries the title actually resolves and reads (occlusion, binary, timestamps) to see what the invented values are costing. |

---

Graph notes (for the rework, not part of the contract): `titlewins` and `inplace_land.rs` are not nodes in the release-line graph; the title-wins rule is implemented across `safecopy::merge`, `card_merge_relay` and `merge_under_writes`.


---

## 7. Judge's review (M8, 2026-12-01)

Every axiom's page was re-opened. LD owns two of the four shared ordering statements: statement 2 (after which event a GPU write is visible to the CPU: LD-A2, LD-A3, LD-A8, with LD-A5 and LD-A20 as its silent edges) and statement 3 (which bytes a GPU store changes: LD-A1, LD-A13, LD-A14, with LD-A15 for a byte both sides write).

Changes made in this file:

- LD-A16 and LD-A17 were GUARANTEEs that contradicted SILENT axioms in CP and GX (CP-A2, GX-A6, GX-A19). The pages support the SILENT reading; both are REF rows now.
- LD-A13: the raw store's byte offset means alignment is not given by rule; the fill-size clause was not found and is dropped. Section 3 A13 now asks for proof of alignment as well as width.
- LD-A14: what the pages say about partial writes in CPU-cached (encrypted) memory is spelled out; it gives a narrow, class-bound lead and leaves write-combined memory silent.
- LD-A2 reworded to the page's sentence (cache operations of a release are done before its value is stored). LD-A8 and LD-A1: the inferred halves are marked.
- LD-A25: the class is not fixed by the reservation, only the cache mode is. LD-A7: only the event call is stated thread-safe.
- Nine more rows (A6, A7, A10, A11, A12, A18, A19, A24, A25) are REF rows to their owners.

Code-map entries checked against the code graph (explain) and, for bodies, the worktree:

| Entry | Graph | Verdict |
|---|---|---|
| A1 `safecopy::merge` safecopy.rs:181, called by `land::piece_at` land.rs:704 | L181; caller `piece_at` (call at :765); `piece_at` L704 | right |
| A4 `queue::signal2_x` queue.rs:766 | L766; calls `signal` :773 | right: both sync parameter blocks dropped |
| A4 `list::write32/write64` list.rs:2628/2632 | graph snapshot says `write64` L2611; worktree has :2628 and :2632 | right in the worktree (the snapshot is 21 lines behind here); `_flush` unused confirmed |
| A7 `fence::set_event_on_completion` fence.rs:95 | L95; calls `late` :111, `before_sync` :114, `block_until` :121 | right; body: `E_NOTIMPL` after an unmet `block_until`, and at once when `late()` is off: violation of GX-A12 confirmed |
| A7 `block_until` fence.rs:~120-180 | L150 | right (function is :150 to :180) |
| A11 `lazy::on_fault` lazy.rs:933, `land_range` :701 | L933 (calls `land_ahead` :961); L701 (callers `kernel_writing` watch.rs:5606, host.rs `read` :15063, `write_mapped` :15108) | right |
| A11 `wcnoback::card_only` wcnoback.rs:154 | `path::card_only` did not resolve; grep: defined at :154 | right |
| A21 `list::resolve_queries` list.rs:1830 | L1830; calls `defer_write` :1865 | right; body: occlusion 1<<20, binary 1, statistics 0, timestamp = the list's run time on our clock; comment says "shortcut" |
| A23 `texback::kinds` texback.rs:42 | L42; called by `wanted` :67 | right: four default kinds by (width, height, format) |
| A24 `inplace::beside` inplace.rs:652, `watch::landed_beside` watch.rs:3376 | L652 (called by `piece_at` land.rs:728); L3376 | right |

### Struck

- LD-A16 as a GUARANTEE: over-read (the cited pages describe execution-time fetches for some data and a wait's polling; no rule for all reads). See CP-A2, CP-A25.
- LD-A17 as a GUARANTEE: contradicted by the same page's overlap statement. See GX-A6.
- From LD-A13: "32-bit fills need a size multiple of 4" (not found on the cited pages).
- From LD-A7: "both may be called from several threads" (stated for the event call only).
- LD-A6, A10, A11, A12, A18, A19, A24, A25 as axioms of their own: duplicates; rows kept as pointers.