# SECTION-MB-1: VICTORY_SECTION_MB (physical pages in sections of n MiB), 12-01

Branch max/section-mb 0a1560986 on max/cull-count e1409835d, worktree build-sectionmb. Labels: CODE / KIT / EXA / MEASURED(not by us) / GUESS.
Read first: PROJECT.md (not 'Now'), CLAUDE.md, AGENTS.md, CONDUCTOR.md, top of MAX-MORNING.md, tail of WORKBOARD.md, FREEZE-CYCLE-1.md, REVICTORY-1.md.
Sources used: code graph (`graphify explain "crates/victory-hle/src/modules/xmem.rs::XMemAllocatePhysicalPages" --graph docs\graph\src-current\graphify-out\graph.json`: callees on_wine, page_table_mut, take; `explain ...inplace.rs::cover_in`: callers cover, beside, one test; `query "Cover::Run consumers beside section"`: truncated, then grep for the callers), kit graph (graphify-kit query_graph on XMemAllocatePhysicalPages / XMemMapPhysicalPages: nodes only, the function pages and "Physical memory allocation"; MEM.md of ours carries the rule text), notes graph (query: MAX-FREEZE-LOCK-1, and scout-applied/2026-12-01_1727_scout.md which already names the PR), Exa (one search, general words: file mapping / large pages: docs say a large-page section must be created and viewed with large-page flags and is nonpageable; nothing on the section lock walk. The claim [T, one 4060 laptop, one run per arm] is NOT confirmed by Exa).

## What it does (CODE)
- `VICTORY_SECTION_MB=<n>` (launch var; unset / 0 / not a number = today). A request of N pages becomes sections of n MiB (n*16 pages), last one smaller, no cap on the count. `section_plan`, `make_section`, `allocate_pages` in xmem.rs. Off: one `CreateFileMappingW`, same flags, same census call, same numbers.
- Page numbers: still `first + index * FRAMES`, one run, whatever the sections are (test).
- `follows()` is the one place that says two slices are consecutive: same section and index+k. runs(), map, map_kept, map_alias_coalesced and the batch use it, so a view never crosses a section.
- Census (`inplace.rs`): sections of one size are one line ("N sections of X MB each"); a single one reads as before.
- `VICTORY_MAP_TIME=1` (off): once a second, target victory_hle::modules::dstorage: "map time per S s: N title mapping calls, X ms in them (.. a second, summed over threads), the longest Y ms, Z over 10 ms". Timed from entry to return (lock wait included) in XMemMapPhysicalPages, Scatter, map_alias, map_aliases; nested calls count once. The older 'map decouple' line is only on with map_decouple and counts different things, so this is a separate line.

## Where "a window is one run of one section" is assumed (CODE) and what the switch does
1. xmem.rs `runs()` (~1250) feeds `write_physical` and `page_window` (DirectStorage destination). A destination crossing a bound: `runs` returns 2+ runs; write_physical goes run by run (correct, one window per section); `page_window` returns None (it needs `[(slice,n)]` of one run), so dstorage.rs:2413 falls to the buffer + write_physical path (dstorage.rs:2428): one extra copy of that request, same bytes. Test: across_a_bound.
2. xmem.rs XMemMapPhysicalPages (~1860) and `map_kept`: "one view per run of consecutive slices of one section". Across a bound: two views at adjacent addresses (more MapViewOfFile3 calls, one per section touched; fewer per call than before). Title sees the same bytes (MEM-A16).
3. `map_alias_coalesced` / `view_matches` (~1795): a copy source spanning a bound is mapped in two runs; the exact-match reuse works per run. Test: map_alias across a bound.
4. `Section::window` (whole-section view kept, `index + n > pages` -> None): now per small section; each section keeps its own whole view when first written. More views of ours (one per section written to), 2 MiB each. GUESS: address space is fine; not counted.
5. inplace.rs `cover_in` (~622) and `beside` (~655): "Run" needs the same section id and consecutive offsets. A title window across a bound is Scattered, not Run: `beside()` returns None, land.rs:728 then lands through the title's own address (`stat::DIRECT`, with the page-differ pass) instead of our view. `place_for` (inplace.rs:141) already refuses any view memory (Cover != None). Census kinds shift from "one run of a section" to "scattered pages" for windows over a bound. Test a_window_across_two_sections_is_not_one_run. Cost: landings over bounds take the direct route; not measured. In-place / ondemand / unified code reads only these (grep: Cover::Run users are inplace.rs only; consumers shown_bytes/shown_runs/has_alias/shown_elsewhere/pages_of are by address and by (section, offset) keys, not by window).
6. `Shown` / VIEWS keys are (section, page index): a section-local index, now smaller numbers; keys stay unique per section (handle / Arc pointer). A handle number given again after close: `title_memory_section` replaces its entry (test a_handle_given_again_is_one_section); with thousands of sections this happens more often, so it matters. `title_memory_section_gone` per section on Drop (free closes every section: test).
7. The `Shown::long` / SHORT=64 split: a view of more than 64 pages is "long". With 2 MiB sections a view is at most 32 pages, so every view is short: more per-page entries, no long list. Cost not measured (GUESS: small).
8. Held-lock spans: PHYSICAL (views') lock spans per call are unchanged in code; a call over a bound does 2 maps under it instead of 1 (longer span by one MapViewOfFile3). The claim is that each call gets cheaper in the kernel. Not shown by us.
9. Allocation: thousands of CreateFileMappingW under `page_table_mut()`? No: sections are made before the page-table lock is taken; only the inserts are under it (same inserts as before). A failed section drops the ones made (handles closed, census told) and returns 0 with count 0, as the old failure did.

## Contract map (kit 10.0.26100.9661; own words; KIT = MEM.md of ours + kit graph function pages)
- MEM-A16 (same pages at many addresses show the same bytes): KEPT. Aliases are views of the same section pages; the aliasing pages share a section, so views of one page stay views of one section page. Test: across_a_bound (write through a, read through b).
- MEM-A22 (page-mapping copy touches GPU tables only; CPU sees what it saw): UNCHANGED/SILENT. We already map a CPU view at a destination (known VIOLATION noted in MEM.md); the switch changes how many views, not whether.
- MEM-A24 (flags no-hazard / 2 MB): UNCHANGED (flags dropped as before); SILENT here.
- MEM-A26 (CPU reads of write-combined memory work): UNCHANGED; the landing route for windows over a bound changes (item 5) but not the bytes read.
- Page-number contiguity the title relies on: the kit page for XMemAllocatePhysicalPages was only seen as a graph node (no text read here). Our own contract line is "page numbers are opaque; 21-bit number>>4" (xmem.rs FRAMES). KEPT by test: numbers identical run, FRAMES apart, with and without sections. Whether the console hands out contiguous numbers: SILENT in what we read (GUESS; not re-read in the kit). No numbering or mapping answer differs for the title, so no stop at a design note.
- Visible to the title with the switch ON: nothing by contract. Timing only (mapping calls, DirectStorage destination writes over a bound take the buffer path, landings over a bound take the direct route). Memory: committed per section as before; 2 MiB sections' commit accounting differs slightly (GUESS).

## Tests (xmem.rs, inplace.rs); each has a fault injected (test_break) and asserts the check panics
| test | fault | failure seen |
|---|---|---|
| section_mb_has_no_cap_on_the_sections | plan truncated to 4 | every page is in a section: [8,8,8,8] |
| section_mb_is_off_when_unset | on when unset | None: one section as before |
| page_numbers_ignore_the_sections | numbers jump per section | one run of numbers, FRAMES apart |
| default_makes_the_same_calls | default splits | off: one CreateFileMapping for a request |
| section_bounds_map_write_copy_and_unmap_as_one_section_does | runs ignore sections | assertion failed (view count) |
| free_closes_every_section | free leaks one | every section closed |
| the_map_time_line_counts_calls_over_ten_ms | slow from 1 ms | calls, ns, longest, over 10 ms |
| inplace a_handle_given_again_is_one_section | old entry kept | one entry for a handle |
| inplace a_window_across_two_sections_is_not_one_run | (positive; Scattered vs Run asserted) | n/a |
Not covered: the real card, the real kernel cost, 99,942-page request memory use (only the plan, not the allocation of 3124 sections, is tested), the Wine path (SEC_COMMIT per small section).

## Not claimed
Whether it removes the freezes. The 16:14:14Z stall (run 181109) with no lock of ours held remains a GUESS candidate. The numbers (55.5 -> 7.3 s etc.) are one tester's. A run: VICTORY_MAP_TIME=1 with SECTION_MB=2 vs unset, paired, then the freeze counters.
