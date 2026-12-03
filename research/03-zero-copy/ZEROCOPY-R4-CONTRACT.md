# REVISION 4 (write-protected leases): contract map

Date 2026-12-01. No code, build or game run; two inline host checks (section 1b). Kit 10.0.26100.9661 (kit graph + files), own words, cited `page :: heading`. Labels: KIT / MEASURED / CODE / EXA / GUESS / DESIGN.
Code lines: `build-priv-count-b` (b0d912fb1) and `build-ondemand`; the W4a working tree (`build-w4a`, uncommitted) where said.
The research was done first; R4 CHECK 1 was read before the text was written, so agreement with it is not fully independent. Where CHECK 1 has the same finding it is marked (= C1).

Standing words: **KEPT** (by construction, if the named duty is built) / **UNPROVEN** (a claim needing the test) / **BROKEN** (the sketch as written breaks it) / **SILENT** (no page; a guess) / **N/A**.

Kit pages used (short names): VA `[kit-ref:0c95a724]`; VQ `[kit-ref:70e4fcbd]`, `[kit-ref:09a0da96]`; MPP `[kit-ref:e9704767]`; GMO `[kit-ref:2ab7229e]`; SMW `[kit-ref:d132d0a4]`; SMD `[kit-ref:33d19b2b]`; VMA `[kit-ref:1c3fa798]`; DS `[kit-ref:ab0d5992]`; DSW `[kit-ref:b64c0f08]`; CPM `[kit-ref:bce6fe3c]`; MAP `[kit-ref:d6fd3e6f]`; LIFE `[kit-ref:1736f258]`; heap source `[kit-ref:525e76cb]` (a file, not a page).

---

## 0. Verdict of the map

**R4 as sketched has no host mechanism.** Its step 2 (make the pages of a leased block read-only) happens while a part over the block is open for the card; Windows refuses that call (row H1). No contract row is the reason; every row below that says KEPT assumes H1 is solved some other way.
Beside that, three places in the sketch let a byte be lost without any fault (K1 and P3, host halves MEASURED in 1b; T4) and one rule is broken in its letter (S1, WT-A1). The kit neither forbids nor permits the trick: it says nothing of protection changes under GPU work.

Three corrections to the sketch's own text:
1. "LD-A15 kept" is the wrong word. LD-A15 is SILENT: there is nothing to keep. What R4 tries to keep are the section 3 duties of LD-A15 and LD-A16 (the title's late bytes survive), and it keeps them only against **title user-mode stores**.
2. "the title's own write-combined attribute kept as the query shows it": the host page has no such attribute. The host strips the bit and allocates plain read-write, write-watched memory (CODE `xmem.rs` HOST_PROTECTION = 0x1ff; MEASURED CARD section 1, variant ww = 0x4). So the query already differs from the console today (MEM-A11, README violation 18), and the race that killed R3 was run on the wrong memory kind (= C1 P1-5).
3. The write watch survives a protection change: MEASURED here (section 1b) and EXA (a Wine test of native behaviour, MR 7871). The store after the lift is named too. What the watch does **not** see is a kernel transfer already issued (K1).

---

## 1. Host mechanism rows (no rule id; the base of everything)

| # | What R4 does | Fact | Standing | Test that must fail without it |
|---|---|---|---|---|
| H1 | protects pages read-only under an open part | MEASURED, CARD row 4: read-only, no-access and guard are refused with error 87 inside an open part on both variants; taken outside it and after the close. EXA (Microsoft, kernel graphics DDI, creation flags for existing system memory): the kernel secures the memory until the allocation is freed, so it cannot change behind it. So this is documented host behaviour, not a driver accident | **BROKEN** (= C1 P0-1) | T1 as in CHECK 1, with control "open then protect = 87" |
| H2 | escape a: protect first, then open | Unmeasured. EXA: the secure call's write probe, and the matching open-source guest driver asking for write access to the user pages unless the allocation is marked read-only, both point to a refusal (or a card side that cannot write). Loosening later is allowed by the same documentation. One-way even if it works: a lifted block can never be leased again while the part is open. That happens to equal R4's own "demoted for the run", but the leased set is then fixed **at the open** of a 64 MiB part (1,024 blocks), before most blocks were judged, and reopening costs 3-18 ms plus a refresh of the whole part (CARD row 3) | UNPROVEN | T1 step by step; plus `a_block_lifted_under_an_open_part_is_never_leased_again` |
| H3 | escape b: back this heap by a section, protect the title's view, open ours | MEASURED (MAX-ZEROCOPY0 section 2 rows b-m): all of it works with the part on the other view. EXA / THEIRS: no write watch on mapped views; Microsoft's mapping page: committed pages of a view cannot be decommitted. So the 1.3 GB heap would lose the watch (guards at about 5 us a change for every tracked block), and MEM-A9 (decommit, release), MEM-A33 (type and allocation base in queries) have to be answered by hooks. This is the section-holder problem taken on voluntarily | needs its own design | the MEM-A9 / A11 / A33 tests below, run on the section-backed heap |
| H4 | "protect returns, so no title store is in flight" | x86 + Windows: the protection change interrupts other cores; EXA (runtime write-barrier discussions) assumes that drains their store buffers, but no Microsoft page promises it for this call. Use the process-wide write-buffer flush after the protect | UNPROVEN | `no_store_lands_after_the_protect_returned`: N threads store counters, protect, snapshot, compare 10 ms later; control: snapshot before the protect |
| H5 | the fault finds our handler | CODE `watch.rs on_write`: an address that is not a guarded block ends in "opened = 0", then `writable()` (exactly PAGE_READWRITE), then `came_back`, then search continues = the title's crash path. A leased private block is not in the guard sets | **BROKEN** until a branch exists in front | `a_write_to_a_leased_block_never_reaches_the_titles_filter`; control: branch off = the filter is called |
| H6 | our own copies fault too | CODE same handler: for a fault inside `safecopy` it takes the failing exit: **the bytes are dropped**, only the census counts it. `write_mapped` with safe copy off uses the kernel write, which fails without a fault; it retries once and then counts "lost" | **BROKEN**: see K11 | `an_own_write_into_a_leased_block_bars_it_first`; control: no bar = the byte is missing |

## 1b. Host facts measured for this map (this PC, Windows 11 26200; plain read-write private memory with write watch, no card, no part open; inline scripts, not kept as tests)

| Fact | Result |
|---|---|
| a page stored, then made read-only | still named once at the next asking; the protect alone names nothing |
| lift without a store / store after the lift | named 0 / named 1 |
| protect call on a page we made read-only | hands back read-only as the old protection (P4) |
| commit over committed pages, plain read-write, over a read-only page | succeeds; that page is **read-write again**, its neighbours stay read-only (P3) |
| query | the region splits at the protected block (P2) |
| ReadFile into a read-only page | fails, error 998 (K2) |
| overlapped unbuffered 32 MB read issued, then protect read-only, then ask the watch with reset, then wait (6 of 6 runs) | the protect **succeeds** with the read pending; **7,673 to 7,863 of 8,192 pages changed after the asking**, in read-only memory, no fault; the asking had named all 8,192 (at the issue), and after completion **0 were named** |

The last row is the important one: the watch names the destination when the transfer is issued, so an asking with reset in between eats the only notice. Bytes land later, unfaulted and unnamed. This also holds for today's code (WT-A20, README violation 26): a refresh that asks between issue and completion never hears of the rest. Whether this title issues overlapped reads at all is a count (the existing ReadFile log line).

---

## 2. The map

### Question 1: what the title may see of protection

| # | Rule | What R4 does | Standing | Conformance test (must fail without the duty) |
|---|---|---|---|---|
| P1 | MEM-A11 (query gives the full CPU and GPU protection), WT-A4 (our own protection only if every query still answers the title's). VQ :: [section redacted] ; SMW :: [section redacted] ; GMO :: [section redacted] | a leased page answers read-only | **BROKEN**, and already wrong today (answers host 0x4, not 0x2404, flags constant) | `contract_wt_04` extended: query equal before, during and after a lease; control: host query passes through |
| P2 | VQ :: [section redacted] ; SMD :: Compute memory used by XMemAllocDefault (walk that adds up region sizes) | protecting a 64 KiB block splits the regions a walk sees | **BROKEN** (sum of sizes stays right, number and size of regions change, and change over time) | `a_query_walk_sees_one_region_over_a_half_leased_allocation` |
| P3 | MEM-A5 (a commit over committed pages succeeds), VA :: [section redacted] ; MEM-A10 (GPU bits may be passed to the protect call), VA :: [section redacted] | both are legal calls that end in a host call with plain read-write. They **lift the lease silently**. W4a's table passes exactly these kinds (CODE `own_hook.rs` Kind: same protection; other GPU or cache bits; commit over committed keeping read-write). That the host commit rewrites the protection: MEASURED (1b) | **BROKEN**: title stores no longer fault, stores by the card go on | `a_commit_over_a_leased_block_ends_the_lease_first`, `a_gpu_bits_only_protect_ends_the_lease_first`; control: W4a's pass verdict = a title byte is lost |
| P4 | MEM-A10 + SILENT (what the call returns as the old protection: no kit page; inherited from Windows) | the title's protect call on a leased page is handed our read-only (MEASURED 1b); a save-and-restore then makes the page read-only for ever | **BROKEN** | `the_old_protection_returned_is_the_titles` |
| P5 | Title makes its own range read-only. GMO :: [section redacted] | the state "CPU may not write, GPU may" exists on the console, so the GPU store under it is console-normal. A title write fault in **its own** read-only range is the title's: it must reach it | KEPT only if the handler asks the recorded title protection before it lifts anything; VIOLATED today for views (MEM-A15) | `a_write_to_a_page_the_title_made_read_only_reaches_the_title`; control: handler lifts every leased page |
| P6 | Title no-access or guard pages (its own). WT-A26 SILENT; MEM-A10 covers only the GPU values by name | a guard fault is one-shot; a lease over it would eat it | SILENT: do not lease a block whose recorded CPU protection is not plain read-write; a later protect = bar | `a_guard_page_of_the_titles_is_never_leased` |
| P7 | Page heap / debug heaps: no console page describes one for this memory; the nearest is the allocator's own use-after-free trap, which turns heap blocks into separate allocations and decommits them on free (`[kit-ref:872fd4f9]` :: [section redacted] | default-allocator blocks are out of scope (W0/W1 ONE-FEED) | KEPT (scope) | the existing default-block test |
| P8 | The only kit code that reads protection back: the development-time validator of the title's allocator hook compares the protection **for equality**, masks the page-size and write-watch bits of the state, and walks region by region (`[kit-ref:525e76cb]`, XmpVerifyXMemAllocRoutine; option in xmemsetoption :: Remarks). Off unless the title asks | it would report an error on a leased block; it would report one today too | UNPROVEN that the title never turns it on | count: option set? (P1's hook also answers) |
| P9 | WT-A6: the write-watch bit may appear unasked (VQ :: [section redacted] | unchanged | KEPT | none |
| P10 | WT-A7 / A8: the title's own write tracking; after a capture the state is unknown | the title imports none (WT-M2, string scan). If it did, our lift plus its store would still mark the page | KEPT for now | `contract_wt_07` |
| P11 | Physical page numbers come only from the physical-page allocator; no call returns the numbers of committed memory (`[kit-ref:927e385f]`; the layout call gives two boundaries only) | a private heap page cannot be named by number | KEPT (follows; not a sentence) | `a_page_list_never_resolves_into_a_private_allocation` |
| P12 | MEM-A33 SILENT (what else a title can learn of its backing) | lease adds a time-varying fact | SILENT | counts Q1 / Q2 of MEM and WT |

Does protecting a private range break a documented behaviour by itself? Only through P1 to P4 (answers) and WT-A1 (S1). No page says a protection may not change under GPU work, and none says what happens to a store that races the change.

### Question 2: CPU writes

| # | Rule | What R4 does | Standing | Test |
|---|---|---|---|---|
| S1 | WT-A1 GUARANTEE (inherited reading): a title thread may write committed writable memory at any moment with no fault and **no wait for GPU activity** | faults, then waits for a card fence | **BROKEN in the letter.** Defensible as timing (section 3 of WT: "the delay is timing only") on three conditions: the wait ends **without any title progress**; nothing but time differs; the thread resumes exactly at its store. A console thread can lose its processor between any two instructions, so a finite hold is an outcome it could meet (our reasoning; no page) | `a_held_title_store_needs_no_title_thread_to_go_on` (all other title threads stopped; the store completes); control: wait on a fence behind a held list = never ends |
| S2 | Bound on a store's time | **SILENT.** The only deadlines found are about other things: one second to return from the suspend routines and to have saved (LIFE :: Suspend time-out, XGameSave APIs), and GX-A16 (a GPU wait never met hangs) | SILENT: pick a bound, count, and say what happens past it. "Bounded, then let the write go" **loses a byte**; past the bound the run must fail(), never go on (= C1 P1-2) | `the_bound_expiring_stops_the_run_and_lifts_nothing` |
| S3 | What may be waited for | The sketch waits for "the plan's fence". A plan not yet sent has no fence that moves by itself; a list held by a title wait moves only when the title moves (GX-A17, GX-A1), perhaps by the very store being held: **deadlock** | **BROKEN as written**. Duty: wait only for fences of plans already on the card; an unsent plan's stores into the block are cancelled (bar first), never waited for | `the_flag_word_of_a_held_list_lies_in_a_leased_block` (title stores data, then the flag; list then runs); control: wait on the plan = hang |
| S4 | CP-A25 / CP-A2, LD-A15, LD-A16 section 3 duty: a title byte written after the submit survives a card store that did not change it | while leased, no user-mode title store reaches the page, so whole-dword stores cannot overwrite one | KEPT for a block whose twin equals title memory **at the first protected moment**; BROKEN in the window take -> protect (T4) | the test of T4 |
| S5 | Write-combined (the heap's class): one-writer rule? **None** on any page. The cache-line and one-writer rules are for cached non-coherent memory only (MEM-A27). Partial-write read-modify-write text is for encrypted = CPU-cached memory (LD-A14). CP-A7: the title drains its write-combining buffer before the GPU reads | host memory is ordinary cached memory, stores are stronger ordered than on the console | KEPT (stricter is legal); it gives R4 **no freedom**: no page lets the layer lose a write-combined byte | `contract_ld_14`, `contract_ld_15` |
| S6 | Coherent / uncached: MEM-A25, LD-A26 SILENT, LD-A8 | never leased (UNCACHED-NEVER; coherent out of scope) | KEPT (scope) | existing class tests |
| S7 | A store instruction that covers a leased and an unleased page, string copies, interlocked operations | the fault restarts the instruction; pages before it in a string copy are already visible (as at a preemption). PC API page (MAP :: [section redacted] | KEPT (processor rule, not kit) | `a_string_copy_across_a_lease_edge_is_exact`, `a_locked_add_on_a_leased_dword_counts_once` |
| S8 | What else the fault leaves behind: the thread's last-error value, its stack (the exception frame runs on the title's stack), thread priority | existing guards have the same exposure | UNPROVEN | `last_error_survives_a_lease_fault`; count faults by stack headroom |
| S9 | WT-A26 SILENT + WT-A25: handler order; the title's DLL has a vectored handler (WT-M2) | a head handler of the title's would see our faults | SILENT | `contract_wt_26` |
| S10 | The store emulators (`titlewrite::store`, `put_beside`) | off by default; with them on, a store reaches the page without opening it | N/A while off; refuse to lease when on | `a_lease_refuses_to_start_with_store_beside_on` |

### Question 3: other writers of a title page

| # | Writer | Rule | Reaches a leased page without a fault? | Standing / duty | Test |
|---|---|---|---|---|---|
| K1 | Kernel read **issued before** the lease (overlapped) | WT-A20 (kernel / hardware writes; pages in use are pinned: DS :: EnqueueRequest, VMA :: [section redacted] | **Yes, MEASURED (1b): no fault, and no name from the watch either.** EXA (Microsoft, page locking for DMA): locking pins the physical pages and promises nothing about the address; a later protect does not stop the transfer. CODE `files.rs ReadFile` says so for overlapped reads and drops its window at the call's return. Then the card's whole-dword store writes the take-time bytes over the file's | **BROKEN, bytes lost** (= C1 P0-3; CHECK 1's own cure for P0-2, "protect, ask with reset, pull", does not cover it: the asking eats the name). Duty: an outstanding-transfer table (entry at issue, exit at completion); no lease while one covers the block; issuing one bars first | `contract_wt_20b` + `an_overlapped_read_pending_at_the_lease_keeps_its_bytes`; control: lease without the table |
| K2 | Kernel read issued **during** the lease | WT-A20 duty: must find its destination writable | No fault: the call **fails** (no-access). CODE comment at `files.rs`: the title retries such a read for ever. `kernel_writing` opens guards; it knows no lease | **BROKEN**. Duty: `kernel_writing` / `kernel_will_write` bar, wait for sent stores, lift, and hold the bar until completion | `a_read_into_a_leased_block_succeeds`; control: no bar = error 998 |
| K3 | Any other system call with an out pointer into the heap (sockets, waits, game input, save API reading straight to the title's buffer) | no rule; on the console it simply works (WT-A1, VMA) | fails with no-access (as K2, MEASURED), only for calls we do not hook | UNPROVEN: needs the real import table; a counter cannot see an unhooked call | `import parse: every buffer-taking import is hooked or cannot name the heap` |
| K4 | Save API (`[kit-ref:a0edb999]`) | title-supplied buffer; nothing on how it is written | our runtime's own store = ordinary fault; a file read straight into it = K2 | duty: copy beside, then user-mode store, or bar | `a_save_blob_read_into_a_leased_block` |
| K5 | DirectStorage, virtual destination | WT-A20, A21, A22 (translated at submit: DSW :: Memory) | CODE `dstorage.rs into_destination`: opens, fills, notes; the fill may be a kernel read | as K2, from enqueue on (the title may enqueue long before) | `a_directstorage_read_into_a_leased_block`; `contract_wt_21` |
| K6 | DirectStorage, **cancelled** request | DS :: Cancellation / CancelRequestsWithTag: best effort; may still be carried out until its completion | yes, as K1 | duty: the bar ends at the completion, not at the cancel | `a_cancelled_request_still_bars` |
| K7 | DirectStorage, physical pages | WT-A22 | only pages from the physical-page allocator (P11): never this heap. The section half of copy-back: yes, faults nowhere | KEPT here; BROKEN if R4 is ever used for section pages | `contract_wt_22b` |
| K8 | Second CPU mappings | MEM-A16, WT-A11: only inside mappable reservations | none for a private allocation | KEPT. With H3 (section-backed) our own view becomes one: see K13 | `a_private_allocation_has_one_address` |
| K9 | Page-mapping copy with this heap as the **source** pool | MEM-A22, A23. CPM :: [section redacted] ; that other committed graphics memory may be a source is neither said nor forbidden = **SILENT** | on the console: a second **GPU** address for the same pages, stores through it are unfaulted GPU stores. CODE `xmem.rs map_alias`: the source must be a physical slice, else it returns false (warned once): no alias here, but the title's mapping is missing | SILENT; count | `contract_mem_22` + counter "page mapping from a private source" = 0 |
| K10 | GPU writers of the same bytes not seen as the leased class: another queue, DMA copies, query resolve, counters, stream output, render targets or textures placed over the block | LD-A1, CP-A20, LD-A13 (resolve = 8 bytes), LD-A14 SILENT | never fault; they change title memory or another copy of ours under the twin | class must be **undeclared = barred**, CLASS-ONLY-WORSENS; second holder = refused (R3-3). MEASURED run 1b: 301,439 second-copy events in 35 leasable blocks, so this is live | `two_queues_store_one_block`, `a_dma_copy_into_a_leased_block_bars`; control: second holder allowed |
| K11 | Our tells: bottom-of-pipe values, labels, query results, timestamps (CPU stores of ours) | LD-A8, A13, A21; told-paths map item 5 | fault inside our copy = **dropped** (H6). A dropped label is a title hang | **BROKEN**. Duty: declared targets bar at the take (CPUW kinds) and `is_card` at the write, and a refused write is fail(), never "lost" | `a_label_into_a_leased_block_arrives`; control = H6's drop |
| K12 | Texture read-back, placed copies run on the CPU, mod-menu memory writes, DirectStorage decompression | LD-A23, CP-A20 | as K11 | as K11; list every caller of `write_mapped`, `safecopy::copy/merge/put_changed/zero`, `copy_mapped` | `every_own_writer_asks_the_lease` (table test) |
| K13 | With H3 only: anything of ours or the kernel's through our own view | MEM-A16 | writes with no fault and no watch | must be told (journal) **and** bar | `a_write_through_our_view_is_told_and_bars` |
| K14 | Memory-mapped files | WT-A24: CPU-only, 4 KiB, never graphics memory | cannot overlap | KEPT | `contract_wt_24` |
| K15 | Audio hardware (DMA, decoders) | buffers come from the audio heap's own allocator (`[kit-ref:385ca483]`; `[kit-ref:10cb059b]`) | cannot name this heap by the documented route | KEPT (follows) | none; scope |
| K16 | Video decode | not found on a page that names a destination rule; a decoder target is a GPU resource | as K10 | SILENT | count video decode calls |
| K17 | Debugger, capture, crash-dump process | multi-process page: a crash process reads | reads only | KEPT | none |

### Question 4: submission and completion

No title action **needs** to end a lease: stores finish before the tell, so after a correct wait the title's store faults and finds nothing in flight. What each action gives:

| # | Title action | Rule | What R4 must do | Standing | Test |
|---|---|---|---|---|---|
| T1 | Fence signal, wait, completed value | LD-A2, A4, A5 (SILENT: plain signal), A7, GX-A12 | stores lie in the plan's lists before its fence; the value is told after. Same flight ordered (told-paths map). Coherence after the fence MEASURED (CARD row 2, 0 wrong) | KEPT for the same flight; a **later** flight may still be storing: a write then faults and waits (S3) | `the_title_reads_the_stores_once_the_fence_is_told` |
| T2 | Label / bottom-of-pipe value polled | LD-A3 (the event alone promises nothing), LD-A8 | reads never fault, so polling is free; the label itself is K11 | UNPROVEN | `contract_ld_08`, K11's |
| T3 | Flags without write-back | LD-A4 | we land earlier than owed: legal | KEPT | `contract_ld_04` |
| T4 | Submit; title write after the submit, or between our take and our protect | CP-A25, LD-A16 duty | **window**: the twin is the bytes at the take; a title byte stored after the take and before the protect is under no fault and is overwritten by a whole-dword store. Order: protect, flush write buffers, ask the watch with reset, pull, and only takes that begin after that may store whole (= C1 P0-2) | **BROKEN** as sketched | `a_title_write_between_the_take_and_the_protect_survives`; control: take first |
| T5 | List held by a memory wait or queue wait | GX-A17, GX-A1, CP-A25 (a write made while held is owed to the list) | no lease effect until the list is sent; the take must be after the release. A write while held into a leased block bars and must reach both title memory and the shader | UNPROVEN (CHECK 3 P1-2); S3 for the deadlock half | `a_title_write_while_the_list_is_held_survives_the_pass`, `..._is_read_by_the_shader` |
| T6 | List executed before close; list executed again | GX-A2, A3, GX-A7, CP-A4 | each execution re-judges the lease | UNPROVEN (layer ignores open lists) | `contract_gx_02`, `contract_cp_04` with a write between |
| T7 | Present, origin, flip | GX-A21 to A26, GX-A31 SILENT, LD-A19, LD-A20 | throttle 0 tells early. A **write** on the strength of it now faults and waits: safer than today. A **read** does not fault: stale as today | better than today for writes; LD-A20 still the guess | `contract_gx_21`, `contract_ld_20`; count faults whose last tell was a frame event (a storm = per-frame reuse) |
| T8 | Null-event wait that gives up (README violation 8) | GX-A12, LD-A7 | the title is told before the stores; its write is held by the fault, its read is stale | BROKEN today, R4 does not fix reads. Duty: settle or fail() | `contract_ld_07` |
| T9 | Suspend: one second, GPU state saved by the queue call; all later API calls forbidden until resume (`[kit-ref:da2ee023]` :: [section redacted] ; LIFE) | no row | no thread may sit in the handler across it; on this host a pause of the process only | SILENT on this host | `a_suspend_call_finds_no_held_store` |
| T10 | Shader-written flag polled inside one flight | LD-A3, GX-A5 | pieces of one pass have no order | title's limit, as today | none |
| LD-A1 | one copy, in place | a byte no one stored must keep its value; whole-dword stores rewrite unchanged bytes with the twin's value, equal to title memory only if **every** writer above barred | UNPROVEN: rests on K1-K12 and T4 | `contract_ld_01` stress over a lease life |
| LD-A13 | dword-naming writers | W4A proven; W4G by measurement on this host, console alignment SILENT. Under a true lease W4G needs no A13 licence for **title** bytes (none can arrive); it still needs it for bytes of **other GPU writers** of the same dword | UNPROVEN | `contract_ld_13` |
| LD-A6, A9, A26 | nothing at submit; coherent memory | unchanged / out of scope | KEPT | none |

### Question 5: frees, decommits, remaps, protections inside a lease

| # | Call | Rule | What happens | Standing | Test |
|---|---|---|---|---|---|
| F1 | Release / decommit | MEM-A9, A5; reuse GX-A10, SILENT half GX-A31 | refused 87 with a part open (CARD row 4): W4a / W5a's bar first. A thread sitting in the fault handler over that range must re-check, not spin: after the free its store is a true access violation and must reach the title (WT-A3) | UNPROVEN | `a_free_under_a_held_store_passes_the_fault_on`; `contract_mem_09` |
| F2 | Commit again after decommit | MEM-A6 (contents not promised), A5 | new pages, no lease | KEPT if the bar forgets the block | `contract_mem_05` |
| F3 | Commit over committed | MEM-A5 | = P3: must bar, not pass | **BROKEN** | P3's |
| F4 | Protect, any kind | MEM-A10, A29 (GPU read-only: never store there, newest protection counts) | tightening = bar (W4a); loosening and GPU-only = must bar too under R4 (P3), and answer the old value (P4); GPU-read-only = class change | **BROKEN** for the passes | P3, P4, `contract_mem_10` |
| F5 | Physical map / unmap / remap over it | MEM-A13, A14, A18: only mappable reservations | refused by the title's own rules; not this heap | KEPT (scope) | `contract_mem_13` |
| F6 | Page-mapping copy **to** an address in it | MEM-A22, A24: GPU tables only, CPU tables untouched, GPU pipeline flushed first | the card address then shows other pages while the CPU address keeps the old: the block's "one copy" is no longer one | SILENT whether the destination may be committed memory; duty: bar the destination too | `contract_mem_22`: destination in a leased block |
| F7 | Placeholder split / replace | MEM-A5 | not in the registry (ONE-FEED) | KEPT (scope) | existing |
| F8 | Reset / discard / offer of pages | not in the kit (CARD: no hit) | taken with a part open; contents kept | SILENT; count | existing W4a count |
| F9 | Another private allocation freed and reused at the address | GX-A31 | serial number per allocation | KEPT | `a_reused_address_gets_a_new_serial` |
| F10 | Pages moved by the console's defragmenter (VMA :: [section redacted] | MEM-A12, A1 | not a title action, no host counterpart | N/A | none |

---

## 3. Rules R4 cannot keep, and what would

| # | Rule / fact | Why not | What would |
|---|---|---|---|
| 1 | H1 (host) | the open part locks the protection | T1 (protect, then open) if it passes, accepting a lease set fixed per open; else H3 (section-backed heap, a new design with MEM-A9 / A11 / A33 and tracking cost); else byte-exact stores without a lease. Run 1b says changes are clustered (2,227 of 12,503 runs alone) so the byte-exact cost should be re-timed **with that pattern and on the host's own memory kind** before R4 is worth more work |
| 2 | WT-A1 in the letter | a lease is a wait on the GPU by definition | only S1's timing reading, with S3 built; or no lease |
| 3 | MEM-A11 / WT-A4 (queries) | host protection shows | our own answer for both query families and for the old protection, from the recorded title word; first the count (MEM Q2, WT Q1: expected 0) |
| 4 | WT-A20 for transfers and calls we do not hook | no fault exists to catch | real import parse + outstanding-transfer table; a block ever named by an unknown kernel write leaves for the run. A call that bypasses the hooks **cannot** be kept |
| 5 | LD-A7 / T8 and LD-A20 reads | a read-only page does not fault on reads | settle or fail() in the give-up path; the frame-event guess stays |
| 6 | LD-A14 (narrow GPU writers) | SILENT; a lease proves only that no title store comes | not leased; byte-exact |
| 7 | K10 second holders | GPU stores never fault | one-holder rule (35 blocks out in run 1b) |
| 8 | A bound on the hold (S2) | no page gives one | fail() past the bound |

---

## 4. Missing rows in the contract files (proposed text; next free ids, not added)

| Id | Tag | Proposed statement | Citation |
|---|---|---|---|
| MEM-A35 | G | On Series consoles a cached non-coherent mapping may be read-only for the CPU and read-write for the GPU at the same time; the older family refuses it. The CPU protection of a page does not limit the GPU. For write-combined memory the combination is neither listed nor refused. | GMO :: [section redacted] ; GMO :: [section redacted] |
| MEM-A36 | S | What a protection change does to a CPU store or a GPU access that overlaps it in time; what the protect call reports as the previous value for console bits; whether it may run while the GPU uses the range. The call itself is named only as one of the other memory calls that take the GPU values. | VA :: [section redacted] ; a text search of all pages finds the call on this page only) |
| MEM-A37 | S | Which protection and GPU bits a page has after a commit over an already committed page with other values (the cache bits stay the reservation's, MEM-A8; the rest is not said). | VA :: [section redacted] |
| MEM-A38 | G | Physical page numbers exist only for pages of the physical-page allocator; no call gives the numbers behind committed memory. (Second half follows from the member list.) | `[kit-ref:927e385f]`; DS :: EnqueueRequest |
| MEM-A39 | G | A query answers for a maximal run of pages with identical attributes; documented uses walk the address space run by run and add the sizes. The platform's own allocator validator (development option) compares the protection for equality. | VQ :: [section redacted] ; SMD; xmemsetoption :: Remarks |
| MEM-A40 | S | Whether a page-mapping copy may take committed (not mappable) graphics memory as its source or its destination. | CPM :: [section redacted] |
| WT-A27 | S | Any bound on how long a CPU store, or any instruction, of a title thread may take; any promise that a thread is not stopped between two instructions. | (no page; nearest LIFE, the one-second suspend limit) |
| WT-A28 | S | What a file or DirectStorage transfer already issued does when the title changes the protection of its destination, or frees it, before completion. | DS (silent); VMA says only that the pages are not moved |
| WT-A29 | L | A cancelled DirectStorage request may still be carried out; the title waits for its completion before it reuses the memory, and may not use the result. | DS :: Cancellation, :: CancelRequestsWithTag |
| WT-A30 | S | System calls other than file and DirectStorage reads that write through a title pointer into graphics memory. | (no page) |
| GX-A32 | S (duty in section 3) | That a CPU store on which a queued GPU wait depends always makes progress without the GPU. Follows from GX-A17 and WT-A1; no page says it. Duty: the layer never makes a title store wait for work that itself waits for the title. | derived |
| LD-A28 | S | Whether a GPU store into a page whose CPU protection is read-only differs in any way from one into a writable page (expected no: MEM-A35). | (no page for write-combined) |

Section 3 text to add: MEM A5 / A10 ("a layer that protects pages itself must see every call that rewrites a protection, also those that leave it as it is"); WT A20 ("from issue to completion, not for the call"). WT-A1's tag note: "no wait for GPU activity" has no page of its own (inherited); say so if R4 leans on S1.

---

## 5. Tests in the order they can kill R4 (cheapest first)

1. **T1 / H1-H2** card test, Var::Host, with its control. Fail = R4 has no mechanism on private memory.
2. `a_commit_over_a_leased_block...` (P3): plain unit test, no card. The host half is already MEASURED (1b); the test is about our hook.
3. `a_read_into_a_leased_block...` (K2) and `an_overlapped_read_pending_at_the_lease...` (K1): plain unit tests, no card. K1's control (lease without the table) must lose the bytes; 1b shows the host does its part.
4. T4 (take to protect) and H4.
5. S3 (flag word in a leased block) on WARP, with the hanging control under a timeout.
6. H6 / K11 (own label), K12 table test.
7. P1, P4 (answers).
8. Counts in a game, before any lease: queries by caller (MEM Q2), transfers pending over candidate blocks, title writes by bytes after N quiet frames (with a planted write that must count), second holders, page mappings from a private source, the allocator validator option.

---

## 6. Questions for the two refuters

**(a) contract and data loss**
1. Is the preemption argument in S1 enough to call a GPU-dependent hold "timing only" under WT-A1? Find a title-visible difference that is not time (last error, handler order, stack, thread priority, a thread stopped by another at that point, the one-second suspend).
2. Find a writer of private-heap bytes missing from section 2 question 3. Start from every caller of the safe-copy family and every import that takes a buffer.
3. Show a sequence where the twin differs from title memory in a byte the card did not store, with every duty here built (two holders, a cancelled transfer, a placed copy, a page mapping onto the block).
4. W4G: with no title store possible, is there still a byte (another GPU writer's narrow store in the same dword) that a whole-dword store destroys?
5. Is P3 complete: which other call rewrites protection (another commit form, an exception of the runtime, our own openers, the low-memory trims)?
6. Is any row marked KEPT (scope) only kept because today's registry is small?

**(b) cost, evidence, can the tests fail**
1. Does each control above really fail on the current code, and is the failure the one named (K1: lost bytes, not an error code)?
2. The lease set: if H2 works, how many of run 1b's 761 B blocks would qualify at the open, how fast does the set decay (54-120 named pages a frame), and when is it empty?
3. H3's price: guards for every tracked block of 1.3 GB against today's watch; and the protection calls per lease.
4. Byte-exact stores timed on Var::Host with run 1b's clustered pattern: if under about 3 ms, is R4 needed at all?
5. Are the two counts (pages named, title bytes under flights = 0 in one standing scene) able to see a title write into a candidate block at all? Plant one.
6. One card, one driver, Windows only: which rows change on another driver where a read-only page under an open part breaks submissions (EXA: the open-source AMD path fails every later submission)?

---

## 7. What the kit says nothing about

Protection changes under GPU work (MEM-A36); read-only plus write-combined plus GPU read-write (MEM-A35's rest); protection after a re-commit (MEM-A37); any bound on a store (WT-A27); transfers in flight against a protection change (WT-A28); out-pointer calls (WT-A30); handler order and the title's own guard pages (WT-A26); CPU and GPU in one write-combined dword (LD-A15); sub-dword GPU writers (LD-A14); what a plain signal writes back (LD-A5); frame events as a licence (GX-A31, LD-A20); page mappings of committed memory (MEM-A40); video decode destinations.

## 8. Sources used and not checked

Kit graph: `section` on the pages above (xmem, graphics memory, page-mapping copy, audio heap, cancelled requests); body searches over the kit files where the graph matches only titles (the protect call, read-only, write watch, write-combined, suspend limits). Kit file read: `heap.c` (the validator), `xmem.h`. Code graph: `kernel_writing`, `kernel_will_write`, `copy_page_mappings`, `safecopy::copy`, `write_mapped` (src-ondemand); `on_write` and `owner_wrote` did not resolve there, so bodies were read. Exa: write watch and protection, query regions, page locking, secured memory of existing-heap allocations, mapped views, write-buffer flush, card access to read-only pages.
Not checked: the title's import table; T1; 1b with a part open, with buffered reads, and with write-combined pages; the W4a tree beyond its kind list; Linux / other drivers; REVISION 2's pull and settle text beyond its invariants list; the LD + GX test plan of the parallel agent. Console behaviour of a store racing a protection change cannot be tested here.
