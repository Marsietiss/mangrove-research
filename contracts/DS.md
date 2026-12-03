# DS: DirectStorage (contract draft 1, 2026-12-01)

Source of axioms: the documentation set the other contracts cite (page paths below are relative to its markdown root; version recorded in `PROJECT.md`). Every statement is our own wording, never a quotation. Code refs: `crates/victory-hle/src/modules/dstorage.rs` on the release line (`build-rel045-dev2`, commit cd665af9c), lines read there; the code graph snapshot (`docs/graph/src-current`) supplied callers and test names and agreed on every line used unless said otherwise. Owner: DS (storage team). Leads from the project's own findings file (its storage page, ids DS-1 to DS-9, on the findings branch) were each re-checked against the pages named here; where a lead is not a page statement it is marked LEAD. This is the first contract file for DS: `DSTORE-ORDER-1.md` cited DS-2, DS-3 and DS-4 before any such file existed, and section 2 now replaces those citations with axiom ids.

Page short names used in citations:

| Short | Page |
|---|---|
| DSO | [kit-ref:ab0d5992] |
| DSP | [kit-ref:b64c0f08] |
| DSC | [kit-ref:15fd6574] |
| GETF | [kit-ref:9ba91fe8] |
| FACT | [kit-ref:f83d47d8] |
| FILE | [kit-ref:af4e77f4] |
| QUE | [kit-ref:d37ed367] |
| STAT | [kit-ref:91f54230] |
| REQ | [kit-ref:d16e20d2] |
| ROPT | [kit-ref:396a6f12] |
| QOPT | [kit-ref:07b30651] |
| PRIO | [kit-ref:5a3510e6] |
| STAGE | [kit-ref:173f1c5c] |

Tags: GUARANTEE (G: the title may rely on it), LIMIT (L: the title must not do it, or must do something first), SILENT (S: the documentation does not say; the layer guesses), REF (stated in another contract; pointer only, not counted).

---

## 1. Scope

DS is the console's own storage API from the title's side: the singleton factory, files opened by it, request queues and status arrays, a read request's source and destination (virtual address or 64 KB physical pages), the submission and auto-submission model, completion notification by status array, fence or event, queue priority and the real-time class, the bandwidth promise, cancellation, error reporting, decompression and shuffle modes, staging memory, and where the runtime's own work runs. Borders: **WT** owns the fact that a storage read writes the title's destination without a title instruction, no fault and no hook, and what a title may observe in a pending destination (WT-A20, WT-A23); **MEM** owns physical-page numbers, mappability and the several views of one page (MEM-A12, MEM-A16); **LD** owns after which observation a CPU or GPU sees those bytes and what a plain fence publishes (LD-A2, LD-A5, LD-A8); **GX** owns fence objects and the generic queue model (GX-A12); **TX** owns the tile and swizzle layout a swizzled read writes into, and the tile systems a streamed texture is mapped through; **CP** owns copies the title asks the GPU to do. Not DS: Win32 file I/O, the host file cache, the title's own loaders and asset databases.

---

## 2. Axioms

Generation: every page below is an Xbox Series page or a PC API page shipped in the documentation set (the reference pages carry the console header and name Series consoles as supported). No page of an older console is used. Where a PC API page's body keeps PC wording (eviction to disk), the console consequence is marked SILENT, not assumed.

| Id | Tag | Statement (own words) | Citation (page :: section) |
|---|---|---|---|
| DS-A1 | G | The factory is one static object; queues, status arrays and files are made from it, and the staging buffer is taken from the title's memory when the factory is first obtained (32 MiB by default; 0, 16, 20, 24, 28 or 32 MiB may be set). The staging size may be changed only while no queue and no file object exists; otherwise the call fails. Owner of this fact for CP's host arenas only as a border: the staging bytes are ours to place. | GETF :: [section redacted] ; FACT :: [section redacted] ; DSO :: [section redacted] ; STAGE :: [section redacted] |
| DS-A2 | G | Requests wait in the queue and do not go to the device until the title submits, or an enqueue call has filled enough of the queue since the last submission to trigger an automatic submission. The title controls when the CPU cost of the title-to-kernel transition happens. | QUE :: [section redacted] ; DSO :: [section redacted] ; [kit-ref:e3f7bb57] :: [section redacted] |
| DS-A3 | G | **Completion order is the queue's enqueue order.** Every entry of one queue completes in the order it was enqueued; a notification entry (status, fence value or event) is marked only when every request enqueued before it on that queue has completed, and its data is then in the destination and usable at once. The hardware may reorder the reads; it may not reorder the notifications. Which requests a notification covers is decided by where the entry sits in the queue, not by how many submissions were made. One slow request holds back every later notification on its queue. Owner of this fact for WT-A21. | QUE :: [section redacted] ; DSO :: [section redacted] ; DSP :: [section redacted] ; [kit-ref:c3ca3a34] :: [section redacted] |
| DS-A4 | L (no promised data; the page says only what must not be relied on) | **No data dependencies between pending requests.** Because start order is not promised (A5), one request's destination may not be another pending request's source unless the second is enqueued after the first has completed. A title that chains assets this way has no promised result; the page's advice is to avoid the shape, and its only engine example takes the dependency only across a completion. | DSO :: [section redacted] ; DSP :: [section redacted] |
| DS-A5 | S | **Which request starts first.** The documentation orders completion (A3) and gives priority weights (A6, A7), but says nothing that fixes start order: not within a queue, not between queues of one class, not between classes beyond their weighted share. A layer may choose any start order that keeps the weights and the completion order; the title may not compute one. This is the owner of the silence `DSTORE-ORDER-1.md` called DS-3a. | (absence; checked DSO :: [section redacted] ; DSP :: [section redacted] ; PRIO :: [section redacted] |
| DS-A6 | G | Each queue has one priority and its entries inherit it. Low, normal and high are served by a weighted round-robin counted in request bytes, about one order of magnitude between neighbouring levels (roughly 100:10:1); a class with nothing outstanding gives its share to the classes that have work, and the ratios between the classes stay as they were. Win32 reads go through the same weights as normal. | DSO :: [section redacted] ; DSP :: [section redacted] ; PRIO :: [section redacted] |
| DS-A7 | G | Real-time is a separate class. It weighs as high against the other classes, but bypasses the pipeline stages: once a submission is requested, every pending request of that queue goes straight on, with no heartbeat between stages. It trades CPU for latency (about the latency of a plain read, at a higher CPU cost than the other classes). Memory-sourced queues must be real-time; memory-sourced real-time decompression is served before disk-sourced decompression. | DSO :: [section redacted] ; DSP :: [section redacted] ; PRIO :: [section redacted] |
| DS-A8 | G | Raw read bandwidth from the internal SSD is promised at 2.0 GB/s averaged over a 250 ms window; the page calls it both a floor and a ceiling for a title that follows the guidelines. Decompression raises the delivered rate. The same promise is made for the user-installable NVMe drive. An unaligned read is rounded out to 4 KiB boundaries and its rounded size (up to 8 KiB more) counts against the promise. | DSO :: [section redacted] ; DSP :: [section redacted] |
| DS-A9 | L (the caller stalls) | A queue holds at most its capacity in entries and slots, counting notifications. Enqueueing into a full queue suspends the calling thread until an entry completes; with auto-submit disabled the thread stalls until the title submits from another thread. The page says the console's automatic submission prevents a deadlock in the default case. | DSP :: [section redacted] ; QOPT :: [section redacted] ; QUE :: [section redacted] |
| DS-A10 | G | On completion the request's final bytes are in the destination the title named: a virtual address, or an array of 64 KB page numbers plus a byte offset into the first page. The hardware writes the final stage straight into the title's buffer; no CPU is involved in decryption, decompression or the copy. The destination must have room for DestinationSize; without decompression the sizes are equal, with it the destination is the larger; a compressed source [REDACTED: kit text] write's mechanism and its effect on the title's memory are WT's (WT-A20, WT-A22); this row owns what the destination must hold and the size rules. | DSO :: [section redacted] ; DSP :: [section redacted] ; DSC :: [section redacted] ; REQ :: [section redacted] ; ROPT :: [section redacted] |
| DS-A11 | REF | A storage write into the title's memory is made by the kernel/hardware, not by title instructions; the title sees no fault and has no hook, and what it may observe in the destination before the completion notification is not stated. Stated in WT. | see WT-A20, WT-A23 |
| DS-A12 | G | Cancellation is by a 64-bit title tag, matched as `tag & mask == value`. It is best effort: a request the hardware is already processing cannot be stopped, the call returns without waiting, and a cancelled request still completes, and completes as a success, so its result must not be used. A title must wait for a later notification in the queue before freeing resources of a cancelled request. Requests enqueued after the call returns are not cancelled. Enqueueing while the call runs is undefined. | DSO :: [section redacted] ; DSP :: [section redacted] ; [kit-ref:2e825bd4] :: [section redacted] |
| DS-A13 | G | A read that fails counts as completed and does not hold back later notifications. A status entry holds the code of the first failure [REDACTED: kit text]: E_PENDING while anything before it is unfinished, the first failure code when all have finished, S_OK when all succeeded. A fence notification cannot carry that code; the error event and error record are the other route, and the record describes the first failed request since the previous retrieval (undefined when the event was not set or the record was already taken). | DSO :: [section redacted] ; DSP :: [section redacted] ; [kit-ref:50f625c6] :: [section redacted] |
| DS-A14 | G | Status entries are polled by the title. `IsComplete(i)` means `GetHResult(i) != E_PENDING`; an entry may be enqueued again only after the entry's previous enqueue has completed, and the enqueue resets it to not-complete. A status entry enqueued into a queue that also holds a fence does not change the fence's current value; the value the title asked for is written when the entry is reached. | STAT :: [section redacted] ; [kit-ref:207203da] :: [section redacted] ; DSP :: [section redacted] |
| DS-A15 | G | A set-event entry signals a Windows event, auto- or manual-reset, when every request enqueued before it has completed; the title may then wait on it with the ordinary wait calls. It exists to let a thread suspend rather than spin. | [kit-ref:77d8d95e] :: [section redacted] ; DSO :: [section redacted] ; DSP :: [section redacted] |
| DS-A16 | G | A file is opened by the factory for reading with a shared-read mode. Closing it, explicitly or by releasing the last reference, blocks until every outstanding read of that file has completed; the Win32 handle the factory can hand out is reference-counted and does not close the storage file by itself. The title may also open the same file with Win32 while it is open here, with the same sharing; it may not have it open for writing. | DSO :: [section redacted] ; DSP :: [section redacted] ; FILE :: [section redacted] ; [kit-ref:02338412] :: [section redacted] |
| DS-A17 | G | Most work runs in the title's calling thread; work that cannot runs in the runtime's own threads, which are placed on the last two cores by default and can be moved with a mask passed to the factory. A submit is the one kernel transition of the loading path (the page puts it at about 30 µs of CPU). | DSO :: [section redacted] ; DSP :: [section redacted] ; [kit-ref:fdb6fa2b] :: [section redacted] |
| DS-A18 | S | Whether a GPU read of a storage destination after its completion notification needs any cache operation, or whether the notification alone makes the bytes visible to the GPU. The notification may be a fence the GPU waits on; the documentation says the data is available, and says nothing about GPU caches or a write-back that a fence signal would carry (LD-A5 is silent for plain fences). | (absence; DSO :: [section redacted] ; DSP :: [section redacted] |
| DS-A19 | G | Decompression is done by dedicated hardware, in place, into the title's destination (decompression works through shared internal buffers and can be treated as in place). The modes are RFC 1950 zlib, BCPack (texture block codecs), and a swizzle of the result; they are not exclusive and apply in that order. Decompression may not shrink data: a title must not send high-entropy data through a compressor that grows it. When zlib and BCPack are both used, the intermediate size names the size between the two stages. | DSO :: [section redacted] ; DSC :: [section redacted] |
| DS-A20 | L (limits enforced when the request is enqueued) | One request may not exceed 1 GiB in all (source plus destination; the earlier limit was 32 MiB of destination); for a decompressing request the compressed size must be smaller than the decompressed size. | DSC :: [section redacted] ; DSO :: [section redacted] |
| DS-A21 | G | A queue is created for one source kind: file-sourced requests only, or memory-sourced requests only. A memory-sourced queue with no decompression option acts as a copy engine. Memory-sourced queues must be real-time. | DSO :: [section redacted] ; DSP :: [section redacted] ; [kit-ref:12fa09ab] :: [section redacted] |
| DS-A22 | G | Source and destination may be given as arrays of 64 KB page numbers (from the physical-page allocator) plus a 16-bit byte offset into the first page; the hardware works on physical addresses, and a virtual address is translated when the title submits, at a cost that grows with the number of pages. Using page arrays skips that translation. | DSO :: [section redacted] ; DSP :: [section redacted] ; REQ :: [section redacted] ; ROPT :: [section redacted] |
| DS-A23 | G | Closing a queue blocks until every enqueued request has completed or failed, closes it regardless of its reference count, and after the call returns the queue completes nothing further even if something was submitted. | [kit-ref:f0d5ddf9] :: [section redacted] |
| DS-A24 | S | The automatic-submission threshold, and the exact meaning of "empty slots" a query reports. Three pages word the threshold differently: [REDACTED: kit text], exactly half, and more than the number of free slots. Whether the count of empty slots keeps one slot back is not said. | DSO :: [section redacted] ; DSP :: [section redacted] ; QUE :: [section redacted] ; [kit-ref:e3f7bb57] :: [section redacted] |
| DS-A25 | S | How long the title's event handle must stay open after a set-event entry is enqueued: the page says an event is signalled and that it may be auto- or manual-reset, nothing about the handle's lifetime after the call. A layer that keeps the title's handle beyond the call guesses. | [kit-ref:77d8d95e] :: [section redacted] |
| DS-A26 | REF | Fence-object semantics (a 64-bit value; a wait ends at or above it; the current value) and what a told fence publishes to a CPU or GPU observer. Stated in GX and LD. | see GX-A12, LD-A2, LD-A5 |
| DS-A27 | REF | A request's source, destination and page list are CPU-written memory that the runtime reads when the request is submitted; the title must have finished those writes before the submit call, and a write after it is not ordered (a list wait is the exception). Stated in CP. This is the rule a page list filled after Submit breaks. | see CP-A25, GX-A17 |

Counts: GUARANTEE 17 (A1, A2, A3, A6, A7, A8, A10, A12, A13, A14, A15, A16, A17, A19, A21, A22, A23), LIMIT 3 (A4, A9, A20), SILENT 4 (A5, A18, A24, A25), REF 3 (A11, A26, A27). Total 27 ids.

LEAD, not axioms (from the findings file, not re-confirmed as page statements): the queue method-slot offsets (DS-1: plain create at 0x18, statistics at 0x48, extended create at 0x50, set-event at 0x60, extended query at 0x68) come from the console headers; the title's own use of them is measured (17 queues, file-sourced, real-time, capacity 4,159, explicit submit; no set-event call in three logs). Those are code and measurement facts, not documentation rows: they appear in section 4.

---

## 3. What the layer may do, and must do

| Id | Freedom or duty |
|---|---|
| A1 | Duty: take the staging bytes from the title partition at first factory use, and honour a legal size change; refuse (or at least never apply) a size change while a queue or file exists. Freedom: the staging size above the title's request is ours on the host (see V1). |
| A2 | Duty: a request may start only after Submit or an auto-submit; auto-submission must happen when the queue has filled the threshold, because a title may rely on it for latency and bandwidth. Freedom: the exact moment of the start, within A5. A layer that never auto-submits must say so: it delays every start to the title's submit (V2). |
| A3 | Duty: notifications in enqueue order, each after every earlier request on that queue; the first-failure rule; the data of every earlier request in place when a notification fires; a request completed out of order may be counted done but may not let a later notification fire before the earlier entries. |
| A4 | Freedom: nothing is owed to a title that chains pending requests; the layer may start them in any order and may take the race (it is the title's). Duty: the layer must not itself create the dependency by reading a request's source before its own submit (A27). |
| A5 | Freedom: choose start order (the owner of this silence is this row). Duty: the choice must not change completion order or the weights, and it is title-visible timing: under the project's "title wins" rule it is counted before it is switched on. |
| A6 | Duty: keep the class weights and the byte-counted fair share between lanes of one class; never let a small request be starved by a large one of the same class beyond the weight. Freedom: an idle class's share goes to the others, as stated. |
| A7 | Duty: a real-time request must not wait behind the ordinary pipeline; it should start as soon as it is submitted. Freedom: the layer may give real-time queues their own workers (V6 notes ours are conditional). |
| A8 | Duty: the layer must not make a conforming title fall below the promised average (for example by holding requests back while workers sleep, or by using the staging buffer in a way that stalls the pipe). The ceiling is not ours to exceed visibly: it is the drive's. Host measurement is in Q7. |
| A9 | Duty: enqueue into a full queue blocks and loses nothing; the count of slots must never let a request overwrite an unfinished entry. Freedom: with auto-submit disabled, a host rescue after a long stall (V4) keeps the emulator alive; it is not the console's behaviour and must be logged. |
| A10 | Duty: the final bytes land in the destination the title named, in the size and alignment rules of the page; a 16-byte-unaligned compressed file offset must be refused or made to work (V8). Freedom: any internal staging and any number of internal buffers. |
| A11 | (REF) Duty: tell the WT journal what the hardware wrote, at every view of the pages; see WT-A20 to WT-A23. |
| A12 | Duty: a cancelled request still completes and is not reported as a failure; resources are not freed until a later notification; requests enqueued after the call are not candidates. Freedom: run every request to its end (the page's allowed outcome), but then the cancellation saves no work and that must be counted. |
| A13 | Duty: status entries carry E_PENDING until every earlier request is done, then the first failure or S_OK; the error event is set when a read fails and the record describes the first failure since the last retrieval. A layer that never sets the event is not implementing this row (V5). |
| A14 | Duty: an entry re-enqueued before its previous completion must not be silently overwritten; `IsComplete` is the negation of `E_PENDING`. |
| A15 | Duty: an event entry signals when every earlier request is done; a title waiting on it may suspend. A layer that ignores the call leaves a waiting title blocked (V7). |
| A16 | Duty: closing a file waits for its outstanding reads; the handle the title obtains is reference-counted. A layer that has no Close hook must implement the wait at the last release (V9). |
| A17 | Duty: the CPU cost of the title's own submits happens in its calling thread (that is the point of the model); the runtime's own work may be placed on the cores the title names. A host worker pool is a freedom only as long as the title's calls still return in the calling thread. |
| A18 | Duty (the guess): the fence the title waits on is told after the bytes are in memory (A3), and a GPU that waits on the fence may then read them; until a card test says otherwise, do not add a flush and do not rely on its absence (Q6). |
| A19 | Duty: zlib first, then BCPack, then swizzle; decompress in place; refuse a mode we do not implement rather than produce wrong bytes. Freedom: a short zlib stream that underfills the destination is a title bug; whether to pass it is our choice (V10). |
| A20 | Duty: enforce the size limits at enqueue, as the page says the console does; refuse an over-size request loudly. |
| A21 | Duty: a request whose source kind does not match its queue is refused; memory-sourced queues are real-time. |
| A22 | Duty: page-array destinations address exactly the pages named, at the offset; the page list is read at submit (A27), and a page-list update after submit is the title's race. Freedom: any internal buffer for decompression. |
| A23 | Duty: Close drains every enqueued request (completed or failed) before returning and then completes nothing; dropping unstarted requests leaves destinations unwritten and notifications unfired (V3). |
| A24 | Freedom: pick one reading of the threshold (ours is half, only with a switch); document it; do not let the choice change completion order. |
| A25 | Freedom: copy the handle and close the copy; that is safer than keeping the title's handle (our choice). |
| A26 | (REF) Duty: a value is told only after the requests behind it completed (A3); the fence's own semantics are GX's. |
| A27 | Duty: read every request's source, destination and page list no earlier than the submit that makes them valid, and never after the title could have rewritten them for a later submission without its own ordering. |

---

## 4. Code map

`F` = `crates/victory-hle/src/modules/dstorage.rs` on the release line. Marks: OK = implements the axiom, ASSUMES = relies without a check or a switch, VIOLATES = contradicts it, HOST = host design with no page behind it, GAP = the axiom has no code. Callers are the title's imports through the object tables (`FACTORY_VTABLE` F:364, `STATUS_VTABLE` F:612, `QUEUE_VTABLE` F:2491, `FILE_VTABLE` F:566); the title reaches them through the vtable slots, so the graph shows no static callers.

| Axiom | Where today | Mark |
|---|---|---|
| A1 | `F:63` static factory object; `DStorageGetFactory` export (module `exports`); `create_queue` F:240; `create_status_array` F:172; `open_file` F:129. Staging: `set_staging_buffer_size` F:280 takes any `size`, applies `max(256 MiB)` and does not check whether a queue or file exists; `STAGING` F:648 is the default for the pool. | VIOLATES the legal-moment rule and the size (V1); HOST for the 256 MiB floor. |
| A2 | `queue_with` F:1814 pushes into `Lane::unsubmitted`; `submit` F:1880 moves them; `auto_submit` F:1791 submits only when `half_submits()` (F:1673, `VICTORY_DSTORAGE_HALF=1`, default off) says so. `room` F:1767. | VIOLATES: no automatic submission by default (V2). The reason is in F:1662-1672: the title fills its page lists in its own submit; an early start ran 2,079 requests on stale or page-0 lists. That makes the deviation a correctness measure, not a licence; it is counted (`held`). |
| A3 | `Lane::flush` F:1195 writes a status or signals an event only when no earlier read is queued or running (`waiting`/`running` compared by sequence); `finish` F:1117 records failures by sequence; `status` first-failure split F:1213-1224. `DS-A14`'s entry reset at `enqueue_status` F:1656. | OK; tests section 5. |
| A4 | No check for a destination used as a later source; `Traced::start` F:1481-1507 warns only when two *running* requests write the same bytes of a page. | ASSUMES (the title's duty); HOST trace. |
| A5 | `Lanes::start_in` F:1085 picks the class with the least virtual time, then the lane of that class with the fewest started bytes; queue id is only a tie-break. No cross-queue order exists. | OK (host choice in the silence); it is what `DSTORE-ORDER-1.md` proposes to change, counted there. |
| A6 | `COST` F:646 = 100:10:1; class clock F:1103-1106; lane clock F:1106; a class with nothing waiting restarts from `now` F:1134-1142. | OK. |
| A7 | `Lane::realtime` F:1185 (priority >= 2); `start_in(realtime)` F:1085 filters to real-time lanes for reserved workers; reserved workers are started only when `VICTORY_DSTORAGE_PRIORITY=below` and `VICTORY_DSTORAGE_RT_WORKERS > 0` (F:772-786). Normal workers also serve real-time lanes. The "every pending request at submit, no heartbeat" shape is not modelled. | ASSUMES / partial (V6). |
| A8 | No bandwidth accounting. `staging_bytes` F:1232 bounds compressed source in flight at `staging` (F:1094); throughput is printed every 5 s (`count` F:1036-1061). | HOST: the 2 GB/s promise is not modelled; the log can measure it (Q7). |
| A9 | `room` F:1767 and `queue_with` F:1814 wait on `finished`; `capacity_waits` counted; `STALL_RESCUE` F:1701 = 30 s then submit itself with an error line (F:1855-1864). One slot stays free: F:1771-1772. | OK for the stall; VIOLATES for the rescue shape (V4); HOST for "one slot". |
| A10 | `execute` F:2030; `read_into` F:2288; `into_destination` F:2340 (virtual copy F:2345; page window F:2403; `write_physical` F:2418); source/destination size check F:2054-2060; request layout `Request` F:1272 checked by `request_layout_is_the_titles`. The 16-byte compressed file offset is not checked (V8). | OK for the destination and sizes; GAP for alignment and for the 1 GiB limit (A20). |
| A11 | `into_destination` F:2340 opens the destination for a kernel-style write first (`victory_gpu::kernel_writing` F:2347) and tells the journal afterwards (`title_memory_written`, or `kernel_will_write` when streaming wants the texture first, F:2358-2363); the physical-page path tells `xmem::pages_written` F:2405 and F:2426. | OK (border WT-A20 to A23): the write is told at every view, and the guard window covers it. |
| A12 | `cancel_with_tag` F:1988 logs once and does nothing; requests run to their end. | GAP: allowed outcome, no work saved; not counted beyond one line. |
| A13 | `status_result` F:590; `Lane::flush` F:1213-1224 writes the first failure by sequence; `error_event` F:2002 returns an event that is never set; `error_record` F:2014 writes 0. | VIOLATES the error-event/record half (V5); OK for status arrays. |
| A14 | `enqueue_status` F:1647 stores E_PENDING and overwrites any earlier value; `is_complete` F:600 = result != E_PENDING; `status_result` F:590. | OK for polling; ASSUMES the title waits before re-enqueue (an early re-enqueue loses the pending entry silently). |
| A15 | `enqueue_event` F:1903; `Event::copy_of` F:1602; off unless `VICTORY_DSTORAGE_EVENTS=1` (`events_on` F:1692), in which case the entry is queued and signalled by `Lane::flush` F:1208. | VIOLATES while off: the call is logged and ignored (V7); the title never called it in three measured logs. |
| A16 | `open_file` F:129; `FILE_VTABLE` F:566 has slots 3 and 4 (`Close`, `GetHandle`) as `missing`; `FileHold` F:1335 keeps a reference on the file for a read, gated by `victory_gpu::dstorage_file_hold()` (`VICTORY_DSTORAGE_FILE_HOLD`); the file's last release drops the host handle. | VIOLATES: `Close` does not block for outstanding reads, `GetHandle` is missing (V9). The hold covers the read-after-last-release case only when the switch is on. |
| A17 | `set_cpu_affinity` F:341 logs the mask and returns S_OK; workers are a host pool of `available_parallelism` threads F:748-771, optionally below normal; the title's calls still return in its thread. | VIOLATES the affinity duty (V11); OK for "most work in the calling thread" (the enqueue itself is a memory write). |
| A18 | No cache operation after a write; nothing claims one is needed. | HOST guess; a card test is the only answer (Q6). |
| A19 | `execute` F:2030: zlib then BCPack F:2064-2077; `inflate` F:2091; `bcpack` decode F:2074; options outside the four implemented bits are refused F:2046. Swizzle modes are refused (same check). In-place into the destination buffer. A short zlib stream passes (`inflate` F:2091-2133). | OK for order and in-place; GAP for swizzle (V12, the title does not use it); ASSUMES for short streams. |
| A20 | No 1 GiB check and no 16-byte check; `intermediate_size` used only as scratch for zlib+BCPack F:2066. | GAP / VIOLATES (V8). |
| A21 | `create_queue` F:240 stores the source type in the description but `execute` accepts `MEMORY_SOURCE` per request regardless of the queue's type; a file source on a memory queue works. | ASSUMES (no check). |
| A22 | Page destinations: `into_pages` F:2395 through `xmem::page_window` F:2403, or `write_physical` F:2418 with a retry loop (F:2409-2424); source physical pages (`bit 23`) are outside the accepted options F:2046 and fail with E_NOTIMPL. | OK for destinations; VIOLATES the source-page half (V13). |
| A23 | `close` F:2024 -> `close_lane` F:1243: clears `unsubmitted`, clears `reads` (unstarted included), drops status entries and events, waits only for `running`. | VIOLATES: the page requires every enqueued request to complete or fail before the call returns (V3). Test `a_closed_queue_completes_nothing` F:3274 pins our reading. |
| A24 | `query1` F:1925 / `query` F:1962 report `capacity - 1 - entries` empty slots and `capacity/2 - unsubmitted` until auto-submit; `half_submits` F:1673 uses `held >= capacity/2`. | HOST choice in a documented conflict (V14). |
| A25 | `Event::copy_of` F:1602 duplicates the handle; our copy is closed when the entry is signalled or dropped. | HOST choice in a silence; test `an_event_keeps_its_own_handle_after_the_title_closes_theirs` F:3731. |
| A26 | A notification is written after every earlier read finished (`Lane::flush` F:1195); no fence-object code of our own. | OK (border GX-A12). |
| A27 | Requests read their fields when the worker starts (`execute` F:2030). A virtual destination is written at its address; a physical destination's page list is read at the start (`page_list` F:2368) and re-read after the write, up to three times, with the new pages written too (F:2374-2392, warning "a destination's page list changed during the write"). The trace counts `list_changed_late` (F:1538-1561). | ASSUMES that a page list is final before Submit (no check); the re-read is stricter than the console and repairs a list that moved during the write. This is the shape of the 2,079-request bug. |

Violations found, with the short ids used above:

- V1 (A1): staging is a host size (256 MiB floor) and a size change is applied at any time; the page allows it only with no queue or file.
- V2 (A2): automatic submission is not implemented (default); starts wait for the title's Submit.
- V3 (A23): Close drops unstarted requests instead of completing them; a notification after them never fires.
- V4 (A9): a full queue with auto-submit disabled is force-submitted after 30 s; the console waits for the title's Submit.
- V5 (A13): the error event is never set and the error record is always "no failures"; failures are visible only through status entries.
- V6 (A7): a real-time lane has reserved workers only with the priority switch on; otherwise it shares the ordinary pool and can wait behind normal work.
- V7 (A15): `EnqueueSetEvent` is ignored unless a switch is on; a title that waits on the event blocks for ever.
- V8 (A20, A10): the 1 GiB request limit and the 16-byte compressed-offset rule are not enforced.
- V9 (A16): `Close` and `GetHandle` on a storage file are unimplemented; the file hold is a switch.
- V10 (A19): a short zlib stream is accepted as a success; the page gives no rule for it (the title's bug passes silently).
- V11 (A17): `SetCpuAffinity` is logged and not applied.
- V12 (A19): swizzle and shuffle modes are refused with E_NOTIMPL; the title does not use them.
- V13 (A22): source physical pages are refused; the title uses them only for destinations (measurement, DS-4/Q3).
- V14 (A24): the threshold is ours in a page conflict; "one slot stays free" is ours.

Code with no axiom behind it (host guesses): the worker pool of one thread per CPU (F:748), below-normal priority and the boost (`boost_ms` F:947, F:993-1006), the 30 s rescue (F:1701), the 256 MiB staging floor (F:280), the file cache and direct reads (`Io` F:391, `read_direct` F:541), the streaming log and trace (`stream_log` F:852, `traced` F:1474), the walls trace (F:802), and the `VICTORY_DSTORAGE_HALF`, `_EXPLICIT`, `_EVENTS`, `_FILE_HOLD` switches. None of them may change the bytes a request writes or what a notification reports.

---

## 5. Conformance tests

Existing tests (all in `F`, `cargo test -p victory-hle dstorage`):

| Axiom | Test |
|---|---|
| A3, A13 | `a_status_waits_for_every_earlier_read` F:3169; `statuses_complete_in_order_with_the_first_failure` F:2818 |
| A15, A3 | `an_event_signals_after_every_earlier_read_and_not_before` F:3700; `an_event_waits_for_submit_then_signals_with_the_bytes_in_place` F:3759; `a_closed_queue_never_signals_its_events` F:3781 |
| A9, A23 | `a_waiting_enqueue_returns_when_its_queue_closes` F:3795; `a_closed_queue_completes_nothing` F:3274 |
| A2, A9 | `half_a_queue_waits_for_the_submit` F:2850 (pins V2); `a_full_queue_submits_itself` F:2888; `explicit_queues_start_nothing_before_submit` F:3521; `a_full_explicit_queue_waits_for_a_submit_from_another_thread` F:3657; `room_follows_capacity_and_the_option` F:3494 |
| A6 | `priorities_share_by_bytes_about_tenfold` F:3086 |
| A7 | `reserved_workers_take_real_time_requests_alone` F:3113 |
| A8 | `staging_bounds_compressed_bytes_in_flight` F:3138; `workers_leave_low_priority_while_requests_wait` F:3160 |
| A10 | `request_layout_is_the_titles` F:2645; `raw_and_zlib_reads_from_a_file` F:2669; `a_buffer_to_write_over_is_reused_without_zeroing` F:2747; `requests_through_reused_buffers_give_the_same_bytes` F:2777; `every_way_of_reading_gives_the_same_bytes` F:3034 |
| A16 | `a_file_released_with_reads_in_flight_is_read` F:2704; `a_read_holds_its_file_only_with_the_switch` F:2727 |
| A19 | `zlib_then_bcpack` F:3198; `bcpack_requests_unpack_into_the_destination` F:3259; `zlib_inflate_handles_short_exact_empty_and_bad_streams` F:3389; `memory_sources_inflate_too` F:2796 |
| A22 | `physical_page_destinations` F:3288; `zlib_into_pages_in_place_and_across_allocations` F:3330 |
| A25 | `an_event_keeps_its_own_handle_after_the_title_closes_theirs` F:3731; `a_bad_handle_is_refused_without_a_slot` F:3749 |
| A1 slots | `the_first_factory_and_queue_slots_answer` F:3598; `create_queue_reads_the_option_bit` F:3584; `the_queue_table_reaches_enqueue_set_event_at_0x60` F:3638 |
| A27 | `a_list_that_changes_during_the_write_has_its_new_pages_written` F:2919 (the page list is re-read at start) |

Missing tests, one assertion each, with the case that must fail (names follow `contract_ds_<nn>_`):

| Id | Assertion, and the must-fail control |
|---|---|
| contract_ds_01 | Staging is taken at first factory use at the documented size, a legal size change is applied, and a change with a queue or file open is refused; a title that asks for 32 MiB and stops on failure never sees one. Must fail if the size is applied at any time (V1). |
| contract_ds_02 | A queue of 128 with 100 requests enqueued and no Submit: the requests start and complete within a bounded time. Must fail today (V2); must fail if the threshold is raised past half. |
| contract_ds_03 | A slow early read and a fast later one, then a status entry: the status is not written until the early one is done. Must fail if `flush` keys on completion count instead of enqueue sequence. |
| contract_ds_04 | A destination used as a later request's source, both pending: the layer promises nothing and does not serialise them into a false guarantee; the trace names the overlap. Must fail if the layer starts the second only after the first (that would hide a title bug). |
| contract_ds_06 | Sizes chosen so a low-priority queue and a normal queue of the same total bytes get about 1:10 share. Must fail if `COST` changes. |
| contract_ds_07 | A real-time queue's pending batch starts before a large normal backlog after Submit. Must fail if real-time requests are served only by the general pool; skips with the switch off, so the test must assert the switch's effect, not today's default. |
| contract_ds_08 | A 32 KB-read load with 64 requests in flight, 250 ms: measured bytes/s is at least the promise. Host disk speed decides; the test is a measurement, and a slow host must fail it loudly (not pass vacuously). |
| contract_ds_09 | Enqueue into a full queue: the call blocks until a slot frees, and no entry is lost or overwritten. Must fail if the layer drops or reuses an unfinished slot. |
| contract_ds_10 | A successful read's destination holds exactly the decompressed bytes; a failed read's destination is not asserted. Must fail if a successful read leaves a gap. |
| contract_ds_12 | Cancel by tag a pending request: it still completes as success, later notifications fire, and the resources are not freed early. Must fail if the layer reports a failure or frees before a later notification. |
| contract_ds_13 | A failing read sets the error event and `RetrieveErrorRecord` returns its file and offset. Must fail today (V5). |
| contract_ds_14 | Re-enqueue a status entry while it is pending: the pending value is not overwritten (or the layer refuses). Must fail today (silent overwrite). |
| contract_ds_15 | With the events switch off, an enqueued set-event entry must be refused loudly, not ignored; with it on, the event signals after every earlier read. Must fail today (V7) if the title waits. |
| contract_ds_16 | Close (and last release) with an outstanding read returns only after the read is done; `GetHandle` returns a usable reference-counted handle. Must fail today (V9). |
| contract_ds_17 | `SetCpuAffinity(mask)` places the runtime's own threads inside the mask. Must fail today (V11). |
| contract_ds_18 | A GPU read of a destination after the fence notification returns the bytes with no extra flush by us; a flush added by us must fail the timing half. Card test. |
| contract_ds_19 | ZLIB+BCPack: the intermediate size is the zlib output size and the decode order is zlib then BCPack. Must fail if the order is reversed or the intermediate is ignored. |
| contract_ds_20 | A request over 1 GiB, and a compressed file offset not 16-byte aligned, are refused at enqueue. Must fail today (V8). |
| contract_ds_21 | A file-source request on a memory queue (and the reverse) is refused. Must fail today. |
| contract_ds_22 | `SourcePageArray` with `SourceIsPhysicalPages` reads from the named pages. Must fail today (V13). |
| contract_ds_23 | Close returns only after every enqueued request completed or failed, and its status entry is written. Must fail today (V3). |
| contract_ds_24 | `Query` reports the threshold the layer actually uses and never a negative or zero count of empty slots. Must fail if the two numbers disagree with `half_submits`. |
| contract_ds_25 | An event whose title handle is closed immediately after the enqueue still signals. Must fail if the layer keeps the title's handle. |
| contract_ds_27 | A page list written after Submit is not used by that request (the old list is), and the trace counts it. Must fail if the layer re-reads the list at start and the test expects the new page (the 2,079-request bug). |

---

## 6. Open questions and the cheapest measurement

| # | Question | Cheapest measurement |
|---|---|---|
| Q1 | Does the title rely on automatic submission before its own Submit (A2, A24)? | Count, per queue, entries enqueued over half and the time from that point to the title's Submit (the counters `held` and the stream log already date both). Pass: the title always submits at once; then V2 costs latency only. |
| Q2 | What staging size does the title set, and when (A1)? | The `dstorage: staging buffer size` line already logs size and floor; count calls before any queue/file exists. |
| Q3 | Does the title call `EnqueueSignal` (queue slot 0x28), `EnqueueSetEvent` (0x60), source physical pages, shuffle modes, or `GetStats`? | Missing-slot warnings and the one-line logs already exist; one run over a load and two scenes. Today: no set-event call in three logs; source pages only as destinations. |
| Q4 | Does the title use cancellation or error records (A12, A13)? | `cancel_with_tag` logs once; `error_event`/`error_record` can be counted. Pass: 0 over two scenes. |
| Q5 | What does one submit, one wake and one completion cost on this host (A8, A17)? | The 5 s line (`count` F:1036) gives requests, bytes/s, busy workers and staging waits; the DSTORE-ORDER refutes already priced wakes from 60 run folders. |
| Q6 | Does a GPU read of a loaded texture need a cache operation after the notification (A18)? | Only a console capture or a card race test with and without a flush would settle it; on the host, a WARP test proves bytes, never the bus. Until then, no flush and no reliance. |
| Q7 | Is the 2 GB/s promise met by our host path (A8)? | The 5 s line's MB/s against the window; a load run with the stream log. Host disk and page cache make it a lower bound, not the console's number. |
| Q8 | What does a title observe in a destination before completion (A11)? | WT-A23's question: count title reads of a destination between Submit and its notification (guards or a probe); pass 0. |
| Q9 | Does the title close queues or files with work outstanding (A16, A23)? | Count Close with unstarted reads (`close_lane` can count them), and last releases with a read running; pass 0 over a full session. |

---

## 7. Judge's review and method (author, 2026-12-01)

No independent refuter has read this file; it is the author's own review, unlike the M8 review of the five earlier contracts. Every axiom's page was re-opened through the kit graph (`section` by heading, then a whole-page read where the graph's 8000-character cap cut a section). The project's findings file was read from its branch and every lead re-checked; no lead was copied as an axiom.

Decisions and what was checked:

- DS-A3 is the owner of completion order; DS-A5 is the owner of start order, and it is SILENT, not a negative guarantee on the title. The distinction matters to `DSTORE-ORDER-1.md`: its DS-3a row is this row, and its DS-2 and DS-3 rows are DS-A3 and DS-A6/A7.
- DS-A4 is the title's duty (no data dependencies between pending requests) and was separated from DS-A5 (the layer's freedom). The findings file's DS-2 sentence "one late request holds back everything after it on that queue" is A3's consequence, kept.
- DS-A10 and A22 split the destination forms; WT keeps the observation half (WT-A20 to A23) and is cited, not restated.
- DS-A20's "1 GiB" is the October 2022 limit stated in the compression page; the overview's 32 MiB figure is older and is named as superseded in the row, not used.
- The auto-submit threshold conflict (half, more than half, more free slots) is recorded as DS-A24 SILENT rather than resolved by picking a page.
- The error event and record (A13) and the file Close/GetHandle (A16) are the two places where the kit states a duty the code does not meet at all; both are marked VIOLATES with the code line.
- The page's PC wording for Evict/MakeResident is not used here; TX owns residency, and this file cites nothing from those pages.

Code-map entries re-read in the worktree (`build-rel045-dev2`, cd665af9c):

| Entry | Checked | Verdict |
|---|---|---|
| `FACTORY_VTABLE` F:364 and `create_queue` F:240 | body and table | right: slots 0x18/0x20/0x28/0x30/0x38/0x40/0x48/0x50 |
| `set_staging_buffer_size` F:280 | body | right: any size, `max(256 MiB)`, no queue/file check |
| `QUEUE_VTABLE` F:2491 | table | right: slot 0x28 is `missing`, 0x60 is `enqueue_event`, 0x68 is `query1` |
| `FILE_VTABLE` F:566 | table | right: slots 3 and 4 (`Close`, `GetHandle`) are `missing` |
| `Lane::flush` F:1195, `finish` F:1117 | bodies | right: sequence compare, first failure split |
| `auto_submit` F:1791, `half_submits` F:1673 | bodies | right: switch-only, half of capacity |
| `queue_with` F:1814, `room` F:1767 | bodies | right: blocks, `SubmitSelf`, `WaitSubmit`, one slot free |
| `submit` F:1880 | body | right: moves unsubmitted to reads/statuses in sequence |
| `close_lane` F:1243 | body | right: clears unstarted, waits only for `running` |
| `execute` F:2030, `into_destination` F:2340 | bodies | right: options check, zlib then BCPack, page window |
| `cancel_with_tag` F:1988, `error_event` F:2002, `error_record` F:2014 | bodies | right: log only / never set / zero record |
| `set_cpu_affinity` F:341 | body | right: logs, S_OK, no effect |
| `scheduler` F:721, `work` F:981 | bodies | right: one worker per CPU, optional below-normal, optional reserved real-time pool |

Where the graph failed: the title's imports reach every method through the vtable, so the graph has no caller edges into `F` at all; test names and line numbers came from the graph and were confirmed in the file. `dstorage.rs` is 3,812 lines; bodies, not the graph, decided every VIOLATES row.

### Struck

- "A late request holds back everything after it on its queue" as a separate axiom: it is DS-A3's consequence (a notification covers everything enqueued before it).
- "Start order is guaranteed" in any form: no page says it; the overview says the opposite (DS-A4, DS-A5).
- "The 2 GB/s promise is a floor only": the white paper calls it both bounds; the row keeps both.
- "Staging is the title's 32 MiB": our floor is 256 MiB; the axiom states the page's sizes and the deviation is V1.

The subsystems still without a contract are PL, TH, PR and HLE; `TX.md` section 8 names what each of them owes and which rows it would take over.