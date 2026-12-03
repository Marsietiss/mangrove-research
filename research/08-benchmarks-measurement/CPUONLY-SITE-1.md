# CPUONLY-SITE-1: why ~22 MB/frame of refreshes from 0x500000000 (+16 GB), class cpu-only (read-only investigation, 12-02 23:1x)
Sources: code graph NOT used (snapshot behind HEAD; lines read directly in W\build-perf-launch, Grep); kit read by file ([kit-ref:0c95a724], [kit-ref:e9704767], [kit-ref:2ab7229e]; kit graph not needed); notes by grep; Exa skipped (not expected).

## Verdict (label: class is WRONG/STALE, so the copies are most likely NEEDED; no skip is justified yet)
- Hypothesis (1) fits best; (2) is not supported. Nothing proves the card reads these bytes: that is the count to run (U_Lim, not I_Lim/H_Lim).

## 1. How a range becomes 'cpu-only' (CODE)
- memclass.rs:87-105 `of_protection`: anything with no GPU read-write bits (0x2000|0x10000) and no GPU read-only bits (0x1000|0x4000|0x8000) is CPU_ONLY. So 0x4, 0x1 AND 0x801 all land there.
- 0x800 = PAGE_GRAPHICS_NOACCESS (kit [kit-ref:0c95a724]:127): "not accessible on the GPU" at the time of reserving, not "never GPU-visible".
- The record is only made by xmem.rs:171 and :249 (-> memclass.rs:134 `title_memory_protection`) at XMemVirtualAlloc. Test memclass.rs:723-725 even names 0x4 "the page pool's CPU view".
- NO hook on the title's VirtualProtect (MAX-UNIFIEDBACK-1.md:52 "the class stays as allocated"; kit [kit-ref:0c95a724]/graphics-memory-overview: GPU protections are also given by VirtualProtect on graphics ranges; MEM A29 duty "classify by the newest protection (including VirtualProtect)", MEM.md:109; our row MEM.md:152 covers only GPU_RO).
- What the class promises (memclass.rs:25-26, 8-26): "no GPU bits: the GPU reaches the pages only through another mapping, and the CPU reads what it wrote there". A promise about the protection at allocation, not about card reads.

## 2. What lives at 0x500000000 (MEASURED in earlier notes, not in this log)
- ZEROCOPY-PRIVATE.md:120 (xmem info logs, boot allocations deterministic): `0x801 / 0x3 placeholder | 0x500000000 + 16 GB | views | GPU address-space reservation`. MAX-GDKX-TRACKING-1.md:99 agrees (0x801/0x3, 16 GB, "VA placeholders", tracking none). It is NOT the 16 GB 0x4/0x21 XMEM_CPU pool (ZEROCOPY-PRIVATE.md:130, MAX-GDKX-TRACKING-1.md:95); MAX-UNIFIEDBACK-1.md:24 mixes the two ("16 GB page-pool view").
- This log (victory.log 20261202-230323, ANSI stripped) has NO startup xmem/reservation lines for 0x5...(grep 0x500000000 outside census: none; XMemVirtualAlloc lines: 0). Only the census names it: `0x500000000+16384 MB cpu-only 19-24 MB, 190-240 steps, 16.3-17.3 ms` per line, refresh step 29-44 MB/frame total.
- GUESS: pages are mapped into this reservation (XMemMapPhysicalPages, kit: any mappable reservation) and then given GPU protection, so the card reads buffers/resources there.

## 3. Which path copies them (CODE)
- The copy is a `Step::Refresh(shadow, address, len)` (host.rs:13694 `defer_refresh`, executed host.rs:14289 -> `batch.add`). It exists only when a list REFERENCES the range: callers of `Shadow::refresh` (shadow.rs:6022) are binds/args in draw.rs:1379, 2235, 2276, 2683, 2834, 2913, 5791-5849, 6196, place.rs:418-601, memory.rs:787-802. A refresh is queued for a card read of that shadow, not for idle memory.
- Census attribution (copycensus.rs:65-83) is by the title address of the refresh, class by memclass::pieces (memclass.rs:248). So "cpu-only" is the stale class of a range a list bound. MEASURED check line matches the frame line (0.00 MB diff).
- Refresh size: shadow.rs:5976 `unwatched()` = whole range copied each time when the memory is not write-watched. GUESS: view memory behind 0x801 is unwatched; ~100 KB/step fits whole-range copies (needs the count below).

## 4. Existing counts and switches (WORKBOARD / MAX-*)
- READ-CENSUS-1 (VICTORY_READ_CENSUS, 12:57) counts OUR CPU readers of title memory, not card reads. READER_CLASS family (14:5x, VICTORY_READER_CLASS/CENSUS_PRODUCER_EXEMPT/CENSUS_PIECE_GATE) is about WC placement. Neither speaks of 0x500000000.
- VICTORY_UNIFIED_BACK_CLASSES (memclass.rs:347-353, default wc,coherent,cpu-only,unknown) and UNIFIED_BACK=ro act on COPY-BACK only. No switch skips cpu-only refreshes, none judged. grep of WORKBOARD for 0x500000000 / cpu-only: only the 23:09 PERF-LAUNCH line.

## 5. If it turns out unneeded: smallest change (I_Lim route, switch off by default)
1. Count first (one run, count only, `VICTORY_CPUONLY_COUNT`): (a) hook VirtualProtect/XMemVirtualAlloc-commit on 0x5 and log the GPU bits the title sets per 64 KiB, with the final newest-protection class (this alone may settle it: GPU_RO/RW => class wrong); (b) in `defer_refresh` for pieces of the site: count by caller kind (vertex/index/CBV/args/copy src) and whether the shadow is `unwatched()`, whole vs dirty bytes; (c) per frame: refreshed bytes that a later step of the same list actually reads (bind => dispatch/draw). Proof of "no card work reads" = (c) 0 over a full run AND no GPU bits in (a).
2. If (a) shows GPU bits: fix the class (record VirtualProtect; MEM A29 duty), no skipping. Then the copy cost is a real read, lever = make refresh dirty-only (watch) instead of whole range.
3. Only if (a)=no GPU bits and (c)=0: `VICTORY_SKIP_CPUONLY_REFRESH=1` in `Shadow::refresh` (shadow.rs:6022) drops pieces whose newest class is CPU_ONLY with no later GPU-bit record. Rows to keep: LD-A1 (bytes nobody stored keep the title's value: skipping a refresh must not leave a stale host copy that is later landed over title bytes), CP-A25 / WT-A19 (every write before the submit call is in what a list reads: any read after a later VirtualProtect to GPU bits needs a full refresh then). Test that must fail: protect to GPU RW after the skip, draw, expect refresh again.
- Expected gain (GUESS): up to ~16 ms summed thread time, ~3-8 ms wall (copies run on several threads; wall-corrected preparing is less than summed). 0 if the card reads them.

## Labels
- Class stale/wrong: CODE (no VirtualProtect hook; 0x801 -> CPU_ONLY) + MEASURED (old xmem logs) = I_Lim of ours. "Copies unneeded": U_Lim, unproven. Nothing here is H_Lim.
