# ZEROCOPY-KIT-MINE-2: second kit mining, judged (2026-12-01)

Everything from the kit is my own paraphrase; none of it may go into code comments, commits or public posts.

What was done: read only. No code edit, build, cargo, game, card test, post or push. One file written: this one. Four finders (allocation, coherence, mappings, everything-else) mined the kit; I re-opened the cited pages and headers, checked each claim against the text, the layer's code, the census numbers and the board's judged history, and ran one read of the title's import names (below).

Keys
- **K/** = `[kit-docs-root]/` (GDKX 10.0.26100.9661; line numbers are for this version).
- **H/** = `[kit-dir]` (`[kit-ref:f5d79124]`, `[kit-ref:a6356915]`, `XboxOne\xgmemory.h/.inl`, `xmem.h`). **KS/** = `[kit-dir]` (the kit's only source file).
- **WSDK** = `C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0\um\memoryapi.h`. This is the public Windows SDK, NOT the kit.
- **Z/** = `W\build-zerocopy\crates\victory-gpu\src\`, **HLE/** = `W\build-zerocopy\crates\victory-hle\src\modules\`.
- Labels: **KIT** (the kit says it, page named, re-opened by me), **INFERENCE** (from named KIT facts), **GUESS**, **MEASURED** (our code, log, or the import read), **THEIRS** (upstream, untrusted).
- Routes: **R1** land on touch (no-access blocks, fault handler fills), **R2** card stores its changed bytes into title memory opened in place, **R3** the same for uploads.

## 0. New measured fact from this pass: the title's import names

MEASURED (string scan of the files in `[game folder]\`, ASCII and UTF-16; not a full import-table parse, so confirm with one before relying on a "0"):

| File | Memory and exception names present |
|---|---|
| `game_scarlett_master.exe` | VirtualAlloc, VirtualFree, **VirtualQueryEx**, GetProcAddress, SetUnhandledExceptionFilter, RtlCaptureContext, XMemVirtualAlloc, XMemMapPhysicalPages, XMemMapPhysicalPagesScatter, XMemAllocatePhysicalPages, XMemFreePhysicalPages, XMemAlloc, XMemAllocDefault, XMemFree, XMemFreeDefault, XMemGetWorkingSetStatistics, XMemIsToolsMemAvailable, XMemTransferMemory, D3D12ConfigureVirtualMemoryX, DStorageGetFactory |
| `XboxBvhBuilder.dll` | XMemVirtualQuery (the only file that has it) |
| `Bink2Scarlett.dll` | **AddVectoredExceptionHandler**, RemoveVectoredExceptionHandler, RaiseException, XMemAlloc, XMemFree |

**Absent from the exe (0 occurrences of the string anywhere, so not reachable through a literal GetProcAddress name either):** VirtualProtect(Ex), VirtualQuery (plain), XMemVirtualQuery, XMemSetOption, XMemGetWriteWatch/Reset/Resume, any file-mapping call (CreateFileMapping, MapViewOfFile, UnmapViewOfFile), VirtualLock/Unlock, Offer/Reclaim/DiscardVirtualMemory, VirtualAlloc2, AddVectoredExceptionHandler.

Consequences used below: the title's own code cannot change a protection, cannot make a file mapping, cannot turn on the kit's allocator validator, and installs no vectored handler. Its only look at backing is VirtualQueryEx (bound to the host today) and, in one DLL, XMemVirtualQuery (ours).

---

## 1. Verified findings, ordered by what they change

### V1. [R2, R3: the store pass] A dword "changed in part" by value is not a partial GPU write. Where the writer's store unit is 4 bytes or wider and 4-byte aligned, storing the whole dword from the card is a console-legal outcome.

- KIT (verified):
  - The raw-address shader stores on Series write one to four whole 32-bit words: [kit-ref:adc5a007], "Global Load/Store" (L993-1003).
  - Bottom-of-pipe 32-bit values need a 4-byte-aligned address ([kit-ref:d5061a1d] L36); 32-bit fills need a size that is a multiple of 4 (…/d3d12_x/…/id3d12graphicscommandlist_fillmemorywith32bitvaluex.md L40); query resolves write 64-bit results at offsets that are multiples of 8 (…/d3d12/…/id3d12graphicscommandlist_resolvequerydata_public.md L70-71, L88).
  - Image stores carry a per-channel data mask; typed-buffer stores carry a format ([kit-ref:1425eb52] L51-73; an Xbox One paper).
  - Sub-16-byte "partial writes" are a named thing, with causes: masked render-target writes, small scattered UAV writes, low quad coverage ([kit-ref:0238014e] L398-415; Xbox One).
  - On Series, L0 is write-through and a line stays valid only when the store wrote all of it ([kit-ref:3d926824] L462).
- INFERENCE: the console GPU writes the bytes its store names, including bytes whose value did not change. Our "partly changed dwords" (22 % of changed dwords in C2, a third in the store-pass game mix; ZEROCOPY-Z1-STORES L1164, WORKBOARD 01:25) are found by comparing values, so a 32-bit float that kept its high bytes counts as partial although the console wrote all four bytes. For such a dword a CPU byte stored into the "unchanged" bytes during the flight races a GPU store of the same bytes; the console gives no order for that either (GPU bytes reach DRAM only at L2 write-back or eviction: [kit-ref:0238014e] L294-305; [kit-ref:3f277511] L148). Storing the whole dword at landing is one of the console's own outcomes.
- Permits: whole-dword stores, no load and no merge, for every piece whose writers all have a store unit of 4 bytes or more at a 4-byte-aligned address. R3-7's rule (partial = false) then has to cover only genuine sub-dword writers: 8- and 16-bit element formats (R8, R16, RG8, D16), render targets with a channel write mask, 16-bit typed buffer stores, and copies with unaligned ends.
- Forbids: classing a writer as "32-bit" by guess. The width must come from the translated shader and the bound format.
- Finder claims cut here (see the dead list): "untyped buffer stores carry dwords" (the page does not say it), "the GPU does not rewrite the untouched half of a 128-byte line" (not in the kit), "on Xbox One a partial write goes to memory as a masked write" (the page says only that encrypted memory needs a read-modify-write).
- Title could observe: only if a writer is misclassified: a CPU byte beside a genuinely narrower GPU store is overwritten.
- Cheapest test (count, loads-only level, one game run): partly changed dwords split by the narrowest declared writer of that page in that flight (element < 4 bytes or masked, against 4 bytes and up), and by memory class. **Pass bar: at least 90 % of partly changed dwords sit on pages whose writers are all 4 bytes and up**; then R3-7 stays only for the rest and the store pass's open P0 shrinks to that rest. Below 50 %: V1 gives little; keep R3-7 as it is.
- Judged history: WORKBOARD 01:25 keeps R3-7 "until a would-blend count and the user's say". V1 does not relax it for real partial writes; it removes the dwords that were never partial on the console. That is the stated difference.

### V2. [R2, R3] What the kit says about a CPU store beside a GPU write (full answer in 2b)

- KIT: one-writer and whole-line rules exist **only** for CPU-cached non-coherent memory ([kit-ref:2ab7229e] L85-94). No page gives a word, line or page rule for write-combined, coherent or uncached memory. The kit gives no promise either way that the GPU's write-back is byte-exact.
- Permits: nothing new for the WC class by contract alone. R3-7 stays for genuine sub-dword writers.
- Test: the dword-level would-blend counter of 2b.

### V3. [R1 private fill] What the title can learn about the 1.3 GB private allocation is a short, countable list; a section backing or a hidden host view is visible only through it (full answer in 2a)

- KIT (verified):
  - The query structure reports base, allocation base, protections, size, State (which may carry a write-watch bit and page-size bits) and Type (image / mapped / private): [kit-ref:09a0da96] L60-72, L82-88.
  - The write-watch bit is not stable: it is switched on for all graphics allocations whenever GPU captures are possible (same page L113), and the kit's own validator masks it and the page-size bits out (KS/heap.c L3723-3725).
  - The kit calls the query a diagnostics call ([kit-ref:d132d0a4] L48-50).
  - 64 KB / 2 MB allocations are not zeroed, prior contents are not promised, and all physical pages are assigned in the allocating call ([kit-ref:0c95a724] L166-168; [kit-ref:543a145e] L23; [kit-ref:1c3fa798] L153-166).
  - A title can alias only pages it got as page numbers, into reservations made mappable; nothing returns page numbers for memory from the virtual-allocation call ([kit-ref:e9704767] L56-60; [kit-ref:8404e421] L75).
  - The old driver's cached second view of descriptor heaps is gone in the GDK ([kit-ref:2ab7229e] L78; [kit-ref:f5d79124] L16956-16968: both pointer helpers return the same address). One kit page still describes a cached read view ([kit-ref:f1533fe9] L167): stale against the header.
  - File mappings are CPU-only, 4 KB, never graphics ([kit-ref:6c9912dd] L64, L114).
- INFERENCE: the console offers no CPU second view of this memory and no way for the title to test for one. A host view of the same pages, or a section behind the allocation, shows only as: Type "mapped" and a different allocation base / region size in a query; a no-access protection in a query while a block is armed; decommit, which a view cannot do; a missing write-watch bit (which the kit itself treats as noise).
- MEASURED: section 0. The exe has VirtualQueryEx (host-bound today, HLE/xmem.rs has no override), VirtualAlloc, VirtualFree (overridden, HLE/xmem.rs:2597). XMemVirtualQuery exists only in the BVH builder and already reports "mapped" for view-backed graphics memory (HLE/xmem.rs:301-323). The validator cannot be switched on (no XMemSetOption anywhere; note that it compares Protect with the GPU bits, KS/heap.c L3735, which our answer never carries).
- Permits: both forms of the private fill, contract-wise: (i) section backing made at allocation with our own side view; (ii) the per-2 MiB form of V4.
- Forbids: a section that is reserved and committed on demand (the console assigns all pages at allocation; use a committed section).
- Title could observe: a VirtualQueryEx or VirtualAlloc(base inside the range) call. The armed no-access protection is visible to VirtualQueryEx **whatever the backing**, so this count gates R1 on the section rows too.
- Cheapest test: count in the next run, by caller module and target range: VirtualQueryEx, XMemVirtualQuery, VirtualAlloc with a base, VirtualFree. **Pass bar: 0 calls whose target lies in a GPU-visible private allocation or an armable view, over boot plus two scenes.** If VirtualQueryEx walks the whole address space (a memory-stats walker): override it and report private / read-write for our ranges, then re-count.
- Judged history: ZEROCOPY-PRIVATE §5 and its refute judged whole-heap re-backing a loss on **cost** (guards for 49-99 MB a frame of CPU writes: 14-29 ms), not on contract. That judgment stands. The kit removes the contract doubt only. Whole-heap re-backing is revived only by V4's count.

### V4. [R1 private fill] Per-2 MiB carving is a kit-documented shape; it lets only the card-written parts trade the write watch for a second view

- KIT (verified): a placeholder may be split at 4 K / 64 K / 2 MB granularity and each piece replaced by a normal private allocation; a private allocation can be freed back to a placeholder ([kit-ref:0c95a724] L57-58). The kit's own heap builds each heap as 2 MB pieces over one placeholder and demotes a piece by free-to-placeholder plus re-reserve (KS/heap.c L3314-3363, L3410-3453). The kit states that two adjacent allocations are different allocations to the memory system ([kit-ref:d132d0a4] L44-45).
- Overread cut: the finder called swapping backing "console-native" because the memory manager moves pages silently. The kit says only 4 KB pages move, and never pages from the physical-page call ([kit-ref:1c3fa798] L76-98); 64 KB graphics pages do not move. The support for V4 is the placeholder pattern, not page moving.
- DESIGN (not kit): make the 1.3 GB allocation as 2 MiB write-watched private pieces over one placeholder at allocation time (we own that call); convert a piece to a committed section view with a host side view when the card first writes into it; keep the write watch on the rest.
- Title could observe: allocation base and region size per 2 MiB in VirtualQueryEx (V3's count); a stall while a piece converts.
- Cheapest tests: (1) host unit tests, no game: is the write watch accepted on an allocation that replaces a placeholder; does one write-watch asking span two such allocations (GUESS: no, one asking per piece, so 600+ askings a frame over 2 MiB pieces must be re-costed); convert under a writer thread with 0 lost writes. (2) One count in the game run, per 2 MiB piece of slot 1 and per frame: card-written bytes, and 4 K pages the title's CPU wrote. **Pass bar: at least 90 % of the 15.1 MB card bytes fall in pieces where the CPU writes fewer than 16 pages a frame** (then guards on those pieces cost under about 0.3 ms at 19 µs a fault). If card bytes and the 21 MB of CPU-written pages share pieces, V4 fails for the same cost reason as re-backing, and the private heap stays with route P.

### V5. [R1 fault path] A fault never has to wait for GPU work that is still running

- KIT (verified): the only failure the kit names for shared CPU/GPU data is a stale read ([kit-ref:0238014e] L294-305). A bottom-of-pipe event promises nothing about memory writes; a release that flushes before its fence write does order the flush first ([kit-ref:3f277511] L56, L122); L2 delays write-back as long as it can (L148). A bottom-of-pipe value probably lands before earlier memory writes are complete (write32bitvaluebottomofpipe2x.md L76). An unmet GPU wait hangs the GPU ([kit-ref:2e0f7eb3] L75-76).
- INFERENCE: a title thread is owed only the bytes of flights whose completion some signal of ours has already given (fence value, label with write-back, frame event). Those flights are finished on the card, so serving a fault needs a read-back and nothing else. Bytes of a flight still running may legally be older. So: land the completed flights, return, and treat a running writer as "not yet" (re-arm, or land eagerly when it completes). A write fault with a running writer: land what is complete, let the write through, and hand the block to today's merge for that flight.
- Permits: dropping the "wait for the newest fence" step of #4526 and with it the 2 s bound and the deadlock class (a faulting thread that is the one a GPU wait depends on).
- Forbids: giving any completion signal before the card has finished the flights it covers.
- Title could observe: liveness only: a thread spinning on such data with no sync faults once per spin until the flight completes.
- Cheapest test: at `LAND_ON_DEMAND=count`, per fault: writer flights of the block still running (count and the ms a wait would have cost), and write faults with a running writer. **Pass bar: "would have waited" under 1 % of faults**; if higher, the re-arm storm needs a cap before the wait is removed.

### V6. [R1 sections, R2 alias rule] Page-mapping destinations are GPU-only; only CPU-reachable addresses need arming

- KIT (verified): the page-mapping copy changes GPU page tables only ([kit-ref:bce6fe3c] L73; an Xbox One-family page, Series keeps the slot and the flags page). Physical-page mapping works only into mappable reservations and takes its protection and cache mode from the reservation ([kit-ref:8404e421] L75-76; porting guide L950-952; [kit-ref:e9704767] L56). All mappings of one page share one cache mode (L60; [kit-ref:d132d0a4] L42). A constant range repeats one pool page over many destination pages ([kit-ref:6a889ceb] L33-36): the natural source of "3+ addresses".
- MEASURED: the title's 16 GB heap is flags 0x3 (not mappable), protection 0x801; the 185 MB one is 0x7 / 0x1 (ZEROCOPY-PRIVATE §1b). The exe has no VirtualProtect.
- Correction to the finder: "three independent reasons block CPU access" is too strong. A non-mappable graphics reservation can still be **committed** through the virtual-allocation call with a CPU-readable protection. What holds: CPU access there needs a commit call, which we own and can count; mapping copies alone never give it.
- INFERENCE: a write-combined page's CPU-reachable addresses can only be inside the one write-combined mappable pool (1,790 MB). The XG layout source shows the legal way to get more than one there, and that a relinquish makes no call ([kit-ref:9785bc9f] L361-365; xgmemory.inl L372-384, L995-1003, L1389-1391). That library is Xbox One only: a pattern, not proof of use.
- Permits: arm (R1) and bar (R3-10a) by CPU-reachable address count, from the protection record memclass already keeps; map destination views no-access on the host (today `show` maps read-write, HLE/xmem.rs:2307-2321).
- Title could observe: nothing if it keeps the contract. Our own readers and landings through a destination address would fail: they must use the pool or side view.
- Cheapest test (rides census wave 2): per in-scope 3+ page, addresses by reservation (16 GB heap / 185 MB / WC pool / other), plus commits into the two GPU-only reservations. **Pass bar: 0 "other", 0 commits, exactly 1 pool address for at least 99 % of pages.** Then the probe with destination views no-access: 0 title faults and 0 failures of our own copies over two scenes. This is IDEAS row 1 (judged TEST NOW) with no-access in place of read-only; same run.

### V7. [R1, R2: shrinks the 10.8 MB row before either route] GPU-side traffic between aliases never needs the CPU on the console

- KIT (verified): Series GPU caches are physically tagged, 128-byte lines; all caches are backed by L2 and an L2 flush is never needed for sharing inside the GPU ([kit-ref:3d926824] L447, L474).
- INFERENCE: whatever part of the 3+ row is landed only so that another alias's card copy can be refreshed is traffic the console keeps inside the GPU. Card copies, twins and leases must be keyed by (section, offset), as R3-10a already wants.
- Cheapest test (count): for each landed 3+ block, what touches it next: (a) a title CPU access through the pool address, (b) an upload or refresh of ours through another alias, (c) nothing before the next landing. **(b)+(c) above 50 % of the 10.8 MB** makes alias-keyed card memory the first thing to build for that row.

### V8. [R1 class policy] Per class: write-combined lazy, GPU-uncached never deferred, coherent like the rest

- KIT (verified): the memory types the kit calls designed for CPU read-back are the cacheable coherent type and the GPU-uncached type ([kit-ref:545ca07c] L36; [kit-ref:effab67f] L52). Uncached memory makes end-of-pipe writes visible to the CPU at once, where otherwise they may stay in a GPU cache line ([kit-ref:2ab7229e] L55). CPU reads of write-combined memory are uncached, discouraged, and reported by the instruction-trace tool as warnings ([kit-ref:2ab7229e] L78; [kit-ref:5da8ee6c] L14, L47, L75, L95). A plain store can compile to an instruction that reads ([kit-ref:d6fd3e6f] L75-99; a PC page shipped in the kit).
- Finder claim cut: "GPU writes to coherent memory become CPU-visible with no write-back". The kit sentence on uncached memory implies the opposite for coherent-but-cached memory, and the Xbox One paper says a GPU flush is needed before the CPU reads coherent memory ([kit-ref:0238014e] L341). Only the **uncached** class may be polled without a sync.
- Permits: land on touch for the write-combined class. Forbids: leaving the uncached class (the 64 KB 0x42404 label block) on the card or deferring it; treating a first write as write-only (the fault-in must land the block before a write too).
- The one kit GPU writer on a timer, outside command order: sampled-LOD reports with a non-zero interval, multi-buffered, read by the CPU through a header (prt_lod_report_desc.md L57; writeprtlodstatisticsx.md L34-40). If used, its buffer must land eagerly. It is a command-list method, so the import read cannot see it: a missing-slot warning or a slot count will.
- Cheapest test: the reader probe by class over two scenes: write-combined blocks touched by the title against blocks landed. **Pass bar: touched under 5 % of landed** (THEIRS: 3-4 read and 5-16 written pages a frame of 7,500-9,500).

### V9. [R1, route P hooks] The calls that can change backing are few, and this title has fewer still

- MEASURED (section 0): VirtualAlloc, VirtualFree and the XMem calls are all the exe has. No VirtualProtect: the title VirtualProtect hook that PRIVATE refute P0-2 and IDEAS row 3 asked for has nothing to catch in the exe (hook it anyway, count-only, for the DLLs).
- KIT (verified): GPU protection values may be passed to other memory functions for graphics ranges ([kit-ref:0c95a724] L123); write-combine and no-cache are fixed at reserve time (L172); the plain virtual-allocation call behaves as on desktop Windows ([kit-ref:2ab7229e] L35). Page-pool registration locks the pool's physical pages until it is unmapped or unregistered ([kit-ref:e5c26293] L56; …unregisterpagepoolx.md L41; Xbox One-family pages, Series header keeps both slots at [kit-ref:f5d79124] L22460-22468). The kit heap asserts that a decommit succeeds (KS/heap.c L1072-1075).
- Not kit: the finder's "closed list" rests on partition guards in WSDK (verified: Offer/Reclaim/Discard, VirtualAlloc2, MapViewOfFile3, VirtualLock, GetWriteWatch are outside the games partition, L260-270, L339-384, L651-757, L989-1022). That is a public header's compile guard, not the console's export list (the umbrella library is not in our extract). The import read replaces it for this title.
- INFERENCE: a free into an open part must never fail (the console has no such state for this memory); the hook closes parts with no failure exit.
- Cheapest test: none beyond V3's count; the existing "error 87 returned" counter must stay 0.

### V10. [R1 risk] Exceptions: no kit rule; one DLL of the title installs a vectored handler

- KIT (verified): the kit points titles at an unhandled-exception filter and an out-of-process crash handler ([kit-ref:45195dac] L60; [kit-ref:372703ef] L31). Nothing on vectored handlers, handler order or guard pages.
- MEASURED: our handlers register at the head (Z/lazy.rs:927, Z/probe.rs:94, Z/watch.rs:6735); the title's filter is wrapped (HLE/kernel.rs:267). The exe has no vectored-handler import; **Bink2Scarlett.dll has one** (the finder's "none" expectation was not checked against the DLLs).
- Title could observe: a Bink handler installed at the head after ours would see our access violations first.
- Cheapest test: log each AddVectoredExceptionHandler call that does not come from us, with its "first" argument and caller module. **Pass bar: none with first = 1 after ours**; otherwise re-register ours at the head after it.

### V11. [R1 hazard] DirectStorage may write by physical page

- KIT (verified): a request can name its destination as an array of 64 KB page numbers plus an offset ([kit-ref:ab0d5992] L441-446, L473-476; [kit-ref:a6356915] L291-295, L382-393); the hardware works on physical addresses and a virtual destination is translated at submit ([kit-ref:b64c0f08] L515-527). MEASURED: the exe uses DirectStorage.
- INFERENCE: such a write into a block R1 holds hidden is legal and faults nothing on the console. Our emulation must write through the side view and mark the card copy stale.
- Cheapest test: count requests by destination kind, and completions landing in card-owned blocks. Pass bar: none faulting; any count above 0 only means the path must exist.

### V12. Insurance items (correctness, no route gain)

- MEASURED: `copy_page_mappings` ignores its flags (Z/queue.rs:1318). KIT: one flag switches the GPU page size to 2 MB ([kit-ref:ed9943fb] L34; H L15241-15246). A flagged call would map 1/32 of the range. Test: log distinct flag values once. Pass: only 0 or 1.
- Registered pools: recorded but unused (Z/resource.rs:3351-3378). Test: log each pool once with any overlap with the private allocation. Pass: no overlap.
- KIT: shaders can store to any raw GPU address with no binding ([kit-ref:adc5a007] L993-1003), so "who wrote this block" must come from the card-side diff, never from bindings alone.
- KIT: non-shader readers of memory: the prefetch parser (index buffers, indirect arguments, predication), the command processor's copy engine, memory waits ([kit-ref:3f277511] L44-50; [kit-ref:798aa357] L278-295). Use as the checklist for "our own readers" under R1 or a leave list (THEIRS: shadow spots when ranges were left on the card).
- KIT: writes to unmapped tiles are dropped by the copy engine ([kit-ref:641eaa30] L71). Test: landings whose target has no view. Pass: 0.
- KIT: copies and clears carry driver sync unless a list hint turns it off; copies under 32 KB run on the copy engine, larger ones as compute and may overlap ([kit-ref:f44d6897] L36-38; [kit-ref:9e5961b5] L256; [kit-ref:43b0400f] L181-184). Backs first-mine item 6; R3 has no upload call to hook (titles are told to write directly).

---

## 2. The two questions

### 2a. May a layer fill a hidden private block for R1, or back the allocation with a section, without the title being able to tell?

**As far as the kit goes: yes, with four observable differences, none of which the kit lets a title rely on, and all of which can be counted.**

1. KIT: the console gives no CPU second view of such memory and no call that reveals physical identity (V3). So a host-only view cannot be found by aliasing.
2. KIT: the only fields that differ are Type, allocation base / region size, the write-watch bit and (while armed) Protect in a query. The kit treats the write-watch bit as noise and calls the query diagnostic. INFERENCE: it never promises "private" for this memory in a way a title is told to test; the allocation page calls the result a normal private allocation, so "mapped" is not a console value for it.
3. KIT: uninitialised contents, no first-touch faults, all pages assigned at allocation: a committed section meets these; a reserve-and-commit-later one does not.
4. Behaviour of calls: decommit and release must be emulated on a view (VirtualFree is ours). MEASURED: the exe cannot protect, cannot query with XMemVirtualQuery, cannot validate; it can call VirtualQueryEx and VirtualAlloc.

What the kit does **not** answer: whether filling a block "while hidden" is detectable by timing (it gives no latency figure for a first touch), and nothing about PC-side mechanics (write watch on replaced placeholders, section views, card access to no-access pages).

What decides it on our side: V3's count (0 queries / allocs into the range) and, for cost, V4's count. The contract does not stand in the way; the judged cost objection to whole-heap re-backing does.

### 2b. May a title store with the CPU into the other bytes of a word, line or page the GPU is writing at the same time?

| Memory type | What the kit says | Verdict |
|---|---|---|
| CPU-cached, GPU non-coherent ("cached garlic", all three Series variants; class 0x2004) | Flush before and after access; one writer at a time under synchronisation; reason in whole 64-byte lines, because neither side can always be made to write part of a line ([kit-ref:2ab7229e] L89-94) | **Outside the contract** at line granularity. KIT. |
| Write-combined, GPU read-write (slot 1, the WC pool; 0x2404) | No word, line or page rule. Only: drain the write-combine buffers and flush GPU caches before the GPU uses CPU data ([kit-ref:0238014e] L347-352) | **Not forbidden, not promised.** |
| Coherent (0x22004) and GPU-uncached | No rule. | **Not forbidden, not promised.** |
| Any, at **page** granularity | No rule anywhere; the default allocator packs as densely as alignment allows and small graphics allocations share 64 KB pages ([kit-ref:2d2efa4f] L75-79, L111-113); buffers need no 64 KB alignment ([kit-ref:f1533fe9] L309-311) | **Allowed and normal.** INFERENCE from the packing rules. |

Further KIT evidence, both ways, for the unruled classes:
- For: partial write masks exist on the colour path ([kit-ref:f5d79124] L5007; [kit-ref:1ac442fa] L662); sub-16-byte partial writes to unencrypted memory are an ordinary case on Xbox One, and only encrypted memory forces a read-modify-write ([kit-ref:0238014e] L398-419).
- Against: the cached-garlic sentence says partial-line writes cannot always be ensured "[REDACTED: kit quote]", so not only there ([kit-ref:2ab7229e] L94). The colour cache can turn a write-allocated line into a read-modify-write line ([kit-ref:1ac442fa] L372). L2 tracks fully written 32-byte sectors and reads the rest from memory when a sector that was only partly written is read (H L6588-6589), and its writes leave as 32- or 64-byte requests (H L6616-6617, L6623-6627). No page says the write-back carries a byte mask.
- Resource level: with a persistent map the CPU must finish writing before the GPU runs a list that reads **or writes** that memory; CPU atomics are not guaranteed on shared memory; use fences (map_public.md L66, L118; a PC page shipped in the kit). The GPU timeline tool has a lane for the CPU changing a buffer the GPU uses in the current frame, described as a likely sync bug that should be empty ([kit-ref:dab5b8ef] L59-63).

**Judgment.** The finders wrote "on the console a CPU byte beside GPU bytes in write-combined memory survives". That is INFERENCE, not KIT, and the header counters cut against it for anything that passed through a partly written L2 sector. The honest statement is: for write-combined and coherent memory a concurrent CPU store into the same 32/64-byte unit is **outside what the kit guarantees and flagged by its tools, but not forbidden**; it works on the console by hardware behaviour the kit does not document.

**What that means for the store pass's partly-changed-word rule (R3-7):**
1. The contract does not license a lossy merge for the WC class. Keep partial = false for genuine sub-dword writers.
2. The contract does license V1: whole-dword stores where the writer wrote the whole dword. That is where most "partial" dwords are expected to be.
3. For class 0x2004 a merge at line granularity is contract-clean, but the census has 0 pieces of that class in scope: no gain today.
4. Never combine a load-merge-store landing with completion signals given before the landing (first-mine item 4) on the same block: after such a signal a title may legally write, and its bytes would be lost.
5. Byte-exact stores for the remaining sub-dword cases are a card question, not a kit one (GUESS: an 8-bit typed view; MAX-ZEROCOPY0 measured 16-bit stores exact and noted no 8-bit store in the shader language).

**Counter that shows whether this title does it anyway** (loads-only level, one game run, a drive and a scene change): at each landing, bytes of partly changed dwords where title memory differs from the twin (the title's CPU stored there since the take), split by memory class and by writer width (V1). **Pass bar: 0 on writers of 4 bytes and up; under 0.1 dwords a frame on sub-dword writers (the G5 bar of Z1-STORES).** Today's page-level counter (73 of 7,927 page-frames, ZEROCOPY-UPLOAD L131-132) is too coarse. A second cheap line: title CPU writes per frame into 64-byte lines the card wrote in the same flight (THEIRS: about 18 CPU writes a frame into card-owned 64 KiB blocks).

---

## 3. Dead list (do not revive without the stated difference)

| Claim | From | Why dead |
|---|---|---|
| "A CPU byte beside GPU-written bytes in WC memory survives on the console" as a contract fact | allocation F6, everything-else 2 | Not in the kit; L2 sector fill and the read-modify-write colour line cut against it. It is "unspecified", see 2b. |
| GPU writes to coherent (cached) memory are CPU-visible without a write-back | coherence F4 | The uncached-memory sentence implies cached coherent writes can stay in GPU lines; the Xbox One paper requires a GPU flush. Holds for the uncached class only. |
| A shader store with the L2 cache bit set becomes CPU-visible without write-back | everything-else 7 | The page says only that the bit "controls L2 behaviour"; nothing on CPU visibility. The raw-address-store half (attribution) holds, V12. |
| Fill a hidden private block by card copy while the block is CPU no-access; R2 with a protection window | everything-else 3 | Windows refuses protection changes inside an opened part, error 87: MEASURED (MAX-ZEROCOPY0 row e, on the card) and THEIRS (POMXARK T7); ZEROCOPY-PRIVATE refute item 4. Revive only if ZEROCOPY-PRIVATE-CARD shows a heap opening over an already no-access range. |
| Whole-heap section backing "is only a cost question" (336 blocks, about 5 ms) | everything-else 1, mappings F5 | The cost was judged: 14-29 ms of guard faults for the CPU-written share (ZEROCOPY-PRIVATE refute, tried-and-failed 1). Contract side holds (V3). Revive only through V4's per-2 MiB count. |
| "Swapping backing under a live title is console-native" | allocation F4 | Only 4 KB pages move; graphics pages never do. The placeholder pattern is the real support (V4). |
| Three independent reasons make the 16 GB heap CPU-unreachable | mappings F1 | A commit call can make pages there CPU-readable. Two reasons hold; count commits (V6). |
| "Untyped buffer stores carry dwords"; "a partial write goes to memory as a masked write on Xbox One"; "the GPU does not rewrite the untouched half of a 128-byte line" | coherence F2, everything-else 2 | Not on the cited pages. V1 stands on the dword intrinsics, the alignment rules and the channel mask only. |
| The Windows SDK partition guards prove a closed call list | allocation F1 | Not the kit, and a compile guard is not an export list. Replaced by the import read (section 0). |
| Relax R3-7 for class 0x2004 | allocation F6 | Contract-clean but 0 pieces in scope (C2, census): no gain. |
| Map's read range as a read set | coherence F9 | PC page; the title places resources on its own memory. No count proposed is worth a run. |
| Frame bounds (period, swap pool, flip) | coherence F8 | Confirmations of MAX-THROTTLE-1 and first-mine item 2. Nothing new. |
| Manual GPU TLB invalidation | mappings F12 | No behaviour documented. Count the two calls once; if 0, closed. |
| Kit heap changes backing on graphics memory | everything-else 10 | True of the kit's heap (KS/heap.c), but our layer implements those calls itself and slot 1 is a direct allocation. No action. |

---

## 4. Searched and not found; areas nobody opened

**Looked for, not found (do not search again)**
- A one-writer, word or line rule for write-combined, coherent or uncached memory. Only cached garlic has one.
- A statement that GPU L2 write-back is byte-masked, or that it is not. Only the counters cited in 2b.
- Whether write-combined memory is encrypted on Series (only "all CPU-cached graphics memory").
- A Series-specific memory-access paper; Series pages for the page-mapping, page-pool and TLB calls (header entries and flags pages only).
- Which Type the query reports for memory from the virtual-allocation call, and for physical-page views.
- Whether CPU no-access with GPU read-write is a legal pair for a mappable reservation; which GPU protection a copied mapping carries.
- Whether placeholders combine with graphics flags beyond what the kit heap does.
- What a plain Signal, or the end of ExecuteCommandLists, flushes on Series; a time bound on dirty L2 data; whether the pipeline drain of a page-mapping copy writes caches back.
- Any behaviour of reset / reset-undo on graphics memory; 4 KB protection inside 64 KB pages; whether the console write watch covers mappable views; a retail statement on the write-watch bit.
- Any kit text on vectored handlers, handler order, guard pages or access violations on graphics memory.
- Any debug-layer rule on CPU reads of GPU-written memory; any facility asserting "the CPU never touches a GPU-only mapping".
- Alignment or partial-write rules for the memory-to-memory copy; cache behaviour of the DMA engine; cache maintenance by Map/Unmap on this driver; the memory type behind READBACK/UPLOAD heaps on Series.
- Any rule keeping CPU-written and GPU-written data in separate pages or blocks; any limit on aliases per page; any title-driven defragmentation recipe.
- PC-side guidance of any kind (bus-mapped card memory, imported host memory).
- Sample source: the extract holds only heap.c and the headers (xgmemory.inl is the one other code file). Release notes (22 files): nothing on write watch, coherence, physical pages or read-back.
- The export list of the console umbrella library (the .lib is not in the extract).

**Kit areas nobody opened**
- Binaries, installers, images; the GRDK (PC) and windows folders; ExtensionLibraries; the archive folder.
- Headers: XboxOne `d3d12_x.h` beyond the pointer helpers; `d3dx12_xs.h`; `xg_xs.h` beyond a grep; `d3d12video_xs.h`, `d3d12shader_xs.h`, the traversal shader includes, audio / media / SHAPE headers, `pix3_xbox.h`, the toolKit copies; `d3d12_xs.h` outside the cited ranges (residency, tiled-resource updates).
- Docs: `[kit-ref:c8074dbe]`, `[kit-ref:345b9b62]`, `[kit-ref:33d19b2b]`; the hang-dump tool pages (a "fence hangs" section exists); most PIX pages (GPU capture, memory, counter tables beyond grep); presentations other than xdd2024 GPU debugging / performance and xfest2022 gr03; the Xbox One GPU overview, compute-unit, ESRAM and checkerboard papers; raytracing, mesh shaders, VRS, video, texture compression and decode on the DMA engine; DirectStorage beyond the cited lines; services, store, input, audio, networking.
- Public samples repository (AdvancedExceptionHandling, MemoryPlaceholders, DataBreakPoints, SimpleSFS, GpuHang): named in the kit, not in the extract, not opened.

**Not re-opened by me** (low rank, nothing rests on them): the xfest2022 gr03 / gr06 lines, the hang-dump tool lines, the samples list lines, the shader-exception page, the query pages for the other XMem calls. The findings above cite only pages I re-opened.

---

## 5. Tests to run first

1. **No game run:** a real import-table parse of the exe and DLLs to confirm section 0 (expected: same list). Host unit tests for V4 (write watch on a replaced placeholder; one asking across two pieces; convert under a writer).
2. **One count run, riding census wave 2** (opening scene plus a drive and a scene change), all counters in one build:
   - V3: VirtualQueryEx / XMemVirtualQuery / VirtualAlloc-with-base / VirtualFree by caller and target range. Bar: 0 into GPU-visible private allocations and armable views.
   - V4: per 2 MiB piece of slot 1: card-written bytes and CPU-written 4 K pages a frame. Bar: 90 % of card bytes in pieces with fewer than 16 CPU-written pages.
   - V1 / 2b: partly changed dwords by writer width and class; dword-level would-blend. Bars: 90 % on writers of 4 bytes and up; would-blend 0 there, under 0.1 a frame elsewhere.
   - V5: faults with a running writer ("would have waited"). Bar: under 1 %.
   - V6 / V7: addresses per 3+ page by reservation, commits into the GPU-only reservations, next toucher of each landed 3+ block.
   - V10-V12: foreign vectored-handler registrations; DirectStorage destination kinds; page-mapping and pool flags; landings with no view.
3. **Card tests** (after the count says they matter): byte-exact lone-byte stores through an 8-bit typed view into an opened heap with CPU threads storing the neighbours (GUESS; pass: 0 lost in 10^9); the destination-views-no-access probe (V6).
