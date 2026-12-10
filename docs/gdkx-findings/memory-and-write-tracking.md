# Memory, memory types and write tracking

Kit 10.0.26100.9661 (October 2026). Paths: see the key in [README.md](README.md). Everything here is our own wording; the kit is cited, not quoted.

Status words: **Verified** (our own test or run decided it), **Used** (in our code or behind a switch), **Unverified** (read only), **Refuted** (our test went against the idea), **Kit silent** (the kit does not answer it).

## MEM-1. The memory type field is decoded correctly; one label was wrong
- Claim: the kit's allocation attributes carry a memory type next to page size, allocator id and alignment. It covers CPU-only heap memory, write-combined graphics memory (with and without GPU write), CPU-cached memory that the GPU snoops, CPU-cached memory the GPU does not snoop, command-buffer memory, physical pages, fence write-back memory, shader code and executable indirect-argument memory. Our decoder places every field where the header puts it.
- Kit: `[kit-ref:0fc521b8]`; `[kit-ref:659a9520]`; `[kit-ref:2ab7229e]`.
- Status: **Verified** (decode checked field by field against the header). A diagnostics label printed allocation type 1 as "cached" when it is write-combined; fixed when the copy-back classes were split.
- Built: `crates/victory-gpu/src/allocclass.rs` (write-combined and GPU-read-only sets), traffic counters by class.

## MEM-2. The CPU may read write-combined memory; it is slow, not forbidden
- Claim: write-combined ("garlic") memory is uncached for the CPU and not snooped by the GPU. CPU reads are legal, only slow. On the GDK the cached read-only alias for shader-visible descriptor heaps is gone, so every CPU read of such a heap is a read of write-combined memory. Several API pages advise against reading WC memory for speed reasons, none forbids it.
- Kit: `[kit-ref:2ab7229e]` (descriptor heap section); `[kit-ref:0238014e]`; `[kit-ref:39f69e63]`.
- Status: **Verified** the hard way. An idea to skip the copy-back of all write-combined and GPU-read-only memory (`attr_skip`) looked like -3.4 ms, but a read probe found title reads of GPU-written WC pages and title writes into skipped blocks every frame. "WC means write-only" was our assumption, not a kit rule. The idea is **Refuted** and closed.
- Built: `attr_skip` stays 0. A narrower switch, `VICTORY_WC_NO_BACK` (`crate::wcnoback`), only keeps large title-buffer copies on the card, sends only the dwords the title changes, and is off by default because it is not safe by contract (a CPU read of a kept range would see old bytes).

## MEM-3. The indirect-argument memory type is not stated to be GPU-read-only
- Claim: the kit calls the indirect-argument type GPU-executable, but does not say the GPU cannot write it. Our class table treats it as read-only, so a GPU-written argument block there would not be copied back.
- Kit: `[kit-ref:659a9520]`.
- Status: **Unverified** (one counter proposed, not built). Low risk so far.

## MEM-4. Cache mode is chosen at reservation, and every alias shares it
- Claim: the write-combine and no-cache choices are fixed when the range is reserved; a later commit that asks for a different mode does not change it. GPU protection and coherency bits can also be changed with a protect call on graphics ranges. One physical page may not be mapped twice with different cache modes.
- Kit: `[kit-ref:0c95a724]` (remarks); `[kit-ref:d132d0a4]`; `[kit-ref:e9704767]`.
- Status: **Unverified** for our classifier (we did not prove that `of_virtual` reads the reserve call rather than a later commit). An earlier note of ours had this backwards and was corrected after a second reading.

## MEM-5. CPU writes only become GPU-visible at points the title chooses
- Claim: before the GPU may read CPU-written data, the title drains its side: a store fence for write-combined memory, a cache write-back of the range for cached non-coherent memory, nothing extra for coherent memory. The GPU-side caches also need flushing. The driver flushes nothing on map or unmap. After that, the GPU is owed the write from the next submission, or from a GPU wait on a value the title writes. A write made after a submission is not owed to it.
- Kit: `[kit-ref:0238014e]` (coherence and access flags); `[kit-ref:2ab7229e]` (cached garlic rules); `[kit-ref:3f277511]`; `[kit-ref:2e0f7eb3]`.
- Status: **Used** as the rule every write-tracking change is checked against (range memo, page parts, unlocked opening). Tested in our own unit tests that inject writes between a refresh's decision and its copy.
- Built: `VICTORY_RANGE_MEMO` (a refresh may skip a range only if nothing wrote any page of it since the stamp it read, and "tracking unknown" means copy whole), `VICTORY_PAGE_PARTS`, the write-part naming for our own copies.

## MEM-6. Cached non-coherent memory: the title flushes the range itself
- Claim: for CPU-cached, GPU-non-coherent memory the kit asks the title to write back caches around use, to give one writer at a time exclusive access, and to think in 64-byte lines. The header's CPU cache flush is an inline helper (fence plus a per-line loop), so it compiles into title code; only the whole-cache flush is an exported call.
- Kit: `[kit-ref:2ab7229e]`; `[kit-ref:bde48fb1]` (inline CPU cache flush, around line 4380).
- Status: **Verified** on the title binary by a byte scan: it carries its own 64-byte cache-line write-back routine (one leaf called from about 30 places, plus several inline loops). It imports no write-watch calls and no flush calls. **Kit silent** on streaming (non-temporal) stores into this memory class, which only need a store fence, so a tracker built only on the write-back routine could miss writes.
- Built: nothing yet. A design that hooks the write-back routine instead of trapping writes is parked behind counters (per-class fault counts, coverage check).

## MEM-7. Console write tracking is page-table bookkeeping, never a fault
- Claim: the kernel keeps write-watch bitmaps for graphics reservations so that capture tools can see what the CPU changed. The title can read them through the write-watch query; tools suspend tracking during a capture, and the query then fails, which must be read as "unknown", not "clean". Titles are told not to use write-watch heaps themselves. The kit has no guard-page or protection-fault mechanism at all.
- Kit: `[kit-ref:09a0da96]`; `[kit-ref:416c7bcb]`; `[kit-ref:e95bdd5d]`; `[kit-ref:b5daa932]`.
- Status: **Used** as the reason our guard faults are a host artefact. Our private title memory already uses kernel write-watch; only views of physical pages need guards on Windows. Measured on a long run: about 300 guard faults per frame, 99.7 % of them under texture views.
- Built: the "unknown means copy whole" rule in the range memo; the counters that split faults by reservation class (proposed).

## MEM-8. Pages are resident from allocation; the title never expects a fault stall
- Claim: there is no page file. Allocations with 64 KiB or 2 MiB pages get their physical pages at the call, so a later first touch cannot fail or stall. Only 4 KiB commits fill on first touch, and even their charge is guaranteed. The console only trims pages it can rebuild (read-only file mappings, file cache). A title that wants pageable memory must build it from writeable file mappings, CPU-only.
- Kit: `[kit-ref:543a145e]`; `[kit-ref:1c3fa798]` (4K allocations, page trimming); `[kit-ref:6c9912dd]`.
- Status: **Used** to explain multi-second freezes (host paging of memory the title treats as RAM, plus our locks waited on by title threads). The trim helper keeps bytes, protections and write-watch bits (unit test `emptying_the_working_set_keeps_write_watch_and_protection`) but adds fault stalls, so it is a timing risk only.
- Built: `freeze_counters` (hard faults and thread wait reasons per second, log only), the working-set trim switch with a per-trim fault count.

## MEM-9. The title budget is fixed and fully resident
- Claim: the title partition is a fixed budget picked by console model and the title's config: roughly 8.0 GiB (standard) or 8.6 GiB (advanced) on the smaller model, roughly 10 GiB or 13 GiB on the larger one. The partition also pays for code, stacks and page tables. Over budget, allocations fail; there is no slow-but-works mode. Physical page allocation works in 64 KiB pages, may return fewer pages than asked, and its 2 MiB mode works in groups of 32.
- Kit: `[kit-ref:f87a4f4d]`; `[kit-ref:345b9b62]`; `[kit-ref:edf8f017]`.
- Status: **Verified** that the title cannot be shrunk from our side: faking a lower limit barely moved commit. The title config asks for the advanced budget on both models. Our reported split of video memory differs from the kit figures; that is a correctness fix with no proven effect (the title does not read it in play). Partial physical allocation: **Unverified**, never tied to a failure.
- Built: memory lines that separate the title's own bytes from our duplicates (host copies, windows, host textures), which is where RAM savings have to come from.

## MEM-10. The working-set statistics record is longer than we wrote
- Claim: the kit's statistics record is 0x78 bytes on x64. We filled only the first 0x50, so the peak, page-table and storage fields held stack garbage, and "used" was the whole host process. A selector chooses which groups of fields the call fills.
- Kit: `[kit-ref:0fc521b8]`; `[kit-ref:4ea754e3]`.
- Status: **Used** (full-size record since dev.17, offsets unit-tested). As a lever for 16 GB PCs it is **Refuted**: the title does not call it during play.

## MEM-11. Expensive memory operations are specific
- Claim: the costly cases are changing a page's cache type (TLB and cache flush) and coalescing for 64 KiB or 2 MiB requests. A plain remap is not listed. Pages under file I/O cannot move while the I/O runs. Commits are not zeroed.
- Kit: `[kit-ref:1c3fa798]` (expensive operations); `[kit-ref:0c95a724]`.
- Status: **Used** as evidence that our per-page unmap and map (and our mapping lock behind texture refreshes) is far more costly than the console path. **Kit silent** on the cost in numbers.

## MEM-12. Copy-back is our own step; the console has one copy of each byte
- Claim: CPU and GPU share one address space and one copy of graphics memory. Only the title's CPU stores or the GPU's shader stores change a byte, in the order the title arranged. There is no runtime refresh, no copy-back and no rounding of a store to a page. Every write of ours into memory the card reads, with bytes the title or a shader did not store at that point, has no console counterpart.
- Kit: `[kit-ref:2ab7229e]`; `[kit-ref:0238014e]`; `[kit-ref:f1533fe9]`.
- Status: **Used** as the design rule for writer-shared ranges (queue-ordered card copies from the writer instead of CPU refreshes) and for the "landed" bitmap (a missed or stale bit only costs bus traffic; a randomized test catches the lost-landing race).
- Built: from-writers card copies, `land_echo` with a lock-free bitmap, the read-back dedupe that only drops an earlier read-back when a later one in the same flight covers a superset of its subresources.

## MEM-13. Skipping the title read on a full-coverage read-back is allowed
- Claim: the GPU writes a texture where it lies, so bytes the work never touched keep the title's values. If the tiling of a read-back covers every byte of the allocation, reading title memory first changes nothing. GPU bytes under in-flight writes are unspecified until a fence or bottom-of-pipe value says done.
- Kit: `[kit-ref:3f277511]` (cache coherency).
- Status: **Used** behind `texback_whole` and `texback_dedupe` on branch `exp/max-texback` (later merged into `exp/max-batch9d`, not into the branch these docs sit on), with tests that the superset condition catches a looser rule that drops on address equality alone.

## MEM-14. Lazy landing for private write-combined reservations
- Claim: because CPU reads of WC are legal, any deferred landing must keep a fault-in path; landing on first touch is never later than the console allows because the title must fence and write back L2 before it relies on GPU bytes.
- Kit: `[kit-ref:2ab7229e]`; `[kit-ref:33332032]`.
- Status: **Unverified** (planned, not built; expected gain below our noise floor).
