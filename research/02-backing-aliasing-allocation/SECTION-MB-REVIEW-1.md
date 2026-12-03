# SECTION-MB-REVIEW-1 (independent, read-only), 12-01
Diff e1409835d..0a1560986 (build-sectionmb): xmem.rs +494, inplace.rs +71. Labels: CODE / KIT / EXA / MEASURED / GUESS. No build, no run.
Read: PROJECT.md (not Now), CLAUDE.md, AGENTS.md, CONDUCTOR.md, WORKBOARD tail (18:55-19:05), SECTION-MB-1.md, MEM.md (A12-A24), the full diff, and the xmem.rs / inplace.rs / land.rs / dstorage.rs / watch.rs call sites.
Sources: code graph (graphify explain XMemAllocatePhysicalPages: snapshot older, lines differ, callees page_table_mut/take/on_wine; page_window: callers dstorage into_pages + tests only; write_physical: caller into_pages; cover_in: callers cover, beside, one test; beside_page: caller put_beside); kit graph MCP (query XMemAllocatePhysicalPages / Physical memory allocation / Page tables: nodes only, no text; rule text from our MEM.md); notes graph MCP (VICTORY_SECTION_MB node, MAX-FREEZE-LOCK-1, freeze lines); Exa (one search, MapViewOfFile3 / section-object lock: returned the MS doc pages and NtMapViewOfSection, NOTHING on a per-section lock walk: the premise "one big section's lock is walked per view" is NOT confirmed by Exa).

## Verdict: FIX FIRST (two small fixes, about 30 lines), then RUN OK for the paired eye run.

## 1. Off = same? PASS (P2 on logs)
- allocate_pages: off -> section_plan = vec![n], one make_section with the same CreateFileMappingW args, census call once, same order (section made before page_table_mut), numbers first+index*FRAMES, same failure path. Slice {sections[index/n], index%n} = {section, index}. PASS (CODE).
- follows() = old test (ptr_eq && index == first.index+k). PASS. Free: same.
- MapTimed off: one LazyLock<bool> read at begin and drop. PASS.
- inplace title_memory_section: keep_old only under cfg(test). PASS.
- There is NO "inplace maps by handle instead of vectors" change in this diff (sections/whole stay Vec).
- P2: census_of merges equal-size sections into one line also with the switch OFF (several same-size requests used to be several lines). Log text only; nothing parses it (grep).

## 2. On, title-visible: PASS (no P0)
- Page numbers: first+index*FRAMES, one run (test with fault NUMBERS_BY_SECTION). MEM-A12 opaque numbers: KEPT.
- Large pages: sections have no SEC_LARGE_PAGES; the 2 MiB bit exists only for XMemVirtualAlloc; XMemAllocatePhysicalPages never reads the cluster flag (MEM-A12 VIOLATES today per MEM.md). A 2 MiB section gives the title no 2 MiB page and takes none away. MEM-A24 SILENT/unchanged. With MB=2 sections align to 32-page clusters from the request start; other n do not (irrelevant while the flag is ignored).
- XMemVirtualQuery / working set: host state / PAGES.len(); unchanged.
- MEM-A16: key (section, offset) is per physical page and stable; a page is in exactly one section. KEPT; test writes via a, reads via b across the bound.
- Remap/unmap over a bound: unmap() walks views; splits stay inside one section; test unmaps across the bound and checks MEM_RESERVE both sides. MEM-A14: our remapping guard covers the whole range; a crossing call does more MapViewOfFile3 inside the gap (longer, P2, GUESS; same class as today's multi-run case).
- Partial free across sections: table.remove per number, Arc drop per section. NOT tested (only whole free): P2.
- Page-mapping copy: map_alias_coalesced per run via follows; test covers a span across the bound.

## 3. Ours on the switch
- write_physical: per run, one window per section. page_window: None when the destination crosses a bound -> dstorage into_pages uses vec![0;len] + fill + write_physical (dstorage.rs ~2403-2418). Ordering vs completion: pages_written and the return come after the write on both paths: same. PASS. Cost P2: every DirectStorage destination over 2 MiB (and about len/2 MiB of smaller ones) gets an extra zeroed allocation + memcpy; not counted. Add a counter.
- inplace (VICTORY_INPLACE): place_for refuses all view memory (Cover != None); heap-on-section is probe-only. Unaffected. PASS.
- land.rs piece_at: pieces are <= BLOCK (64 KiB; differing[BLOCK/PAGE+1]); beside(title,end) is Scattered only for a piece straddling two 64 KiB pages on a section bound (about 1 in 32 straddlers at MB=2). Fallback is the ordinary direct route (landing guard + differ pass + merge by title address) that Scattered memory already takes; guarded/WC/ondemand classes use it today. PASS. The author's worry is much smaller than stated. Unified back / wc_no_back / texback key by address or (section, offset), not by window. Real card: not run (GUESS).
- Shown::long never used (views <= 32 pages): removes the linear `long` scan in Shown::at (small gain).

## 4. Resource cost
- About 3,100 handles, up to 3,100 kept whole views (<= 6.1 GiB total, same address space as the one big view before), VAD count +3,100: fine (GUESS, not counted).
- P1-A (hot path, linear): inplace.rs beside() and beside_page() do `v.whole.iter().find(|w| w.0 == section)` per call; `whole` held 1-5 entries before, now up to ~3,100 (one per section ever landed on). beside() runs per landing piece (VICTORY_LAND_BESIDE default on); beside_page() per guarded store in put_beside (very many a second at world entry per WORKBOARD). A 3,100-entry scan is a few us per call under the VIEWS read lock: plausibly ms per frame, and it would blur the paired frame-time compare. Same for v.sections.iter().find (once per section) and the two retains in title_memory_section (3,124 writer-lock takes, O(n^2) ~10M compares per big allocation: acceptable). Fix: `whole` and `sections` as HashMap<usize,..> (or sorted Vec + binary search); test: 3,000 sections, lookup of the last finds the right one.
- title_memory_section_gone never removes the entry from `sections` (old behaviour); stale entries grow by 3,100 per alloc/free cycle until handles repeat. P2.
- Mapping call: calls and per-page work unchanged; only a run that crosses a bound adds a MapViewOfFile3 + a VIEWS write lock + Shown notes. take()/first-fit unchanged. We add cost to a slow call in proportion to bounds crossed; unmeasured (item 7).

## 5. Locks
- Allocation: 3,124 CreateFileMappingW + title_memory_section calls with no lock held across the loop; page_table_mut only for the inserts. Free: drops outside the table lock. Mapping call: same locks (PHYSICAL, PAGES read, SHOWN, VIEWS per view), none added; PHYSICAL hold longer by the extra views of a crossing call. PASS.

## 6. Tests (judged by reading)
- Each xmem test has a fault whose check panics and a no-fault pass: cap, unset, numbers, default calls, across_a_bound (fault: view count 2 -> 1), free leak, map-time line. Good. Weak: default_makes_the_same_calls counts sections, not CreateFileMapping flags/size; no partial-free test; the 3,124-section allocation is a plan only; tests share global PHYSICAL/PAGES (single-thread, check.py does). inplace window test has a no-fault positive control (Run inside one section, Scattered across): discriminating.

## 7. MAP_TIME does NOT split what the freeze needs (P1-B)
- MapTimed spans entry to return: lock wait and hold together. The freeze evidence is that split (waited 458-600 ms/s, held 18-56 ms). Smallest change: after `physical()` returns stamp a second Instant (a `took()` as in Decoupled::took), record wait = took - start and hold = end - took as separate sums, plus longest hold, holds over 10 ms, and the count of MapViewOfFile3/unmap calls (views). Also rename: it counts map_alias(es) from our GPU threads as "title mapping calls".
- Sound: nested calls once (depth counter), line emitted after the lock is released (declared first, dropped last), threshold test has a must-fail fault.

## Run (after the two fixes)
Paired SECTION_MB=2 vs unset, MAP_TIME=1, FREEZE_HOLDER=1, same scene, ABBA if possible (one run per arm is one tester's evidence again).
Stop lines: (1) any `a physical page the title does not own`, `physical pages not mapped|committed`, `XMemAllocatePhysicalPages failed`, or commit error 1450; (2) the big request takes > 5 s to allocate; (3) frame time > +10 % vs the unset arm at the same spot, or the land DIRECT share up by more than a few percent; (4) a map-time hold > 1 s, or a stall with the views' lock held > 1 s in the ON arm; (5) dstorage `could not be written` or retry lines; (6) new picture damage (trees/textures) by eye. Answer lines: MAP_TIME wait / hold / longest / over-10-ms ON vs OFF, stall dumps. End once one stall is captured or 10 stall-free minutes in each arm.

## What I could not break
Page numbers, the off path, MEM-A16 aliasing, free/close, unmap/remap across a bound, DirectStorage ordering, the in-place and land routes (by reading only; no run). Exa did not confirm the section-lock mechanism.
