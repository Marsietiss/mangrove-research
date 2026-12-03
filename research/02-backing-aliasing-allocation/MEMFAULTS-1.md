# MEMFAULTS-1: where the soft page faults come from, and what to do about them

2026-12-01, Opus, paper and existing logs only. No build, no game, no card test, no post; log reads at idle priority while a measured run held the PC.
Labels: MEASURED (number in a log, launches and spot given), CODE (read in build-wcnb 4d97b1b0d), DERIVED (arithmetic on MEASURED), EXA (web, untrusted), GUESS.
Sources: code graph (src-ondemand: `pooled`, `trim_pool`, `show`, `commit_shown`, `XMemVirtualAlloc`, `title_virtual_free`, `thin::give_back`), kit graph (one query, pointed at system-memory-details; the rest is docs\contracts\MEM.md), Exa (6 searches).
Scripts (throw-away, not in the tree) read `memory limits` (cumulative PageFaultCount, 5 s), `freeze counters` (1 s), the 5 s and 1 s frame lines, `dstorage.log` M and R rows, and `freezelog.csv`. 116 logs with at least four intervals, 11-29 21:42 to 12-01 11:34.

## 0. The premise needs a correction

**The current builds do not sit at 140k/s.** At the shop front (-2029,-5326; 20 launches tonight) and the heavy spot (-2058,-5257; 4 launches) they do **16-32k/s = 500-1,350 faults a frame** (per-launch medians). 140-170k/s is an **on/off state** that came up in some launches and scenes. It also came up tonight, while driving in the world.

MEASURED, 5 s intervals in the world (draws > 1,000):

| Runs | n | p10 / p50 / p90 faults/s | share over 100k/s |
|---|---|---|---|
| R1 214227 (0.3.0-dev.1) | 177 | 5.9k / 28k / 105k | 12 % |
| 222456, 225603, 004156, 013814, 014813, 025444 (holder, batch 1-4) | 610 | 22k / **164k** / 181k | **83 %** |
| 030451 to 054732 (batch 4 later run to batch 7) | 688 | 12k / 44k / 170k | 30 % |
| 11-30 08:30 to 19:37 (batch 8 to 11) | 2,456 | 5k / 26k / 94k | 9 % |
| dev.2 play runs (5 runs, 11-30 21:02 to 12-01 01:08) | 819 | 2.1k / 7.4k / 25k | 1 % |
| tonight, fixed spots (24 launches: 20 shop front, 4 heavy, spots read from env.txt) | 823 | 19k / 29k / 36k | **0 %** |
| tonight, user driving: 20261201-060649 (256 lists + skip) | 105 | 35k / **99k** / 192k | **49 %** |
| modmenu-4 standing (2 runs, 4.5k draws) | 275 | 1.9k / 2.6k / 10k | 0 % |

Consequences:
1. MAX-MEMORY-1's "R1 47k vs R2-R4 139-145k, so code-driven by the exp builds" (lines 95, 146) does not hold as stated. MEASURED: later exp builds are far below R1, and 222456 moved from 5.9k/s (20:26:58) to a steady 170k/s (from 20:27:59) **inside one process**. Its environment differs from R1 only by FREEZE_HOLDER and the log list; whether the exe was the same was not checked.
2. Same spot, same clock, 18 minutes apart: batch 11 run 162926 = 12-212k/s (median 133k), abharness run 164745 = 6-52k/s (median 15k). Exe differs; the environment differs by switches the older exe lacks (nearly all 0; unified_alias 1 and wc_pieces 2 act only with others), and in 162926 table_same 0 -> 1 and unified_back 0/1 were flipped live. So the plateau is a **per-launch state, not only the scene**.
3. "Page faults" in our logs do not count the guards' faults. MEASURED: modmenu-4 takes 7,400-8,060 guard write faults a second while the process's own counter runs at 2,200-2,700/s (2 runs, plus ondemand 2,148 vs 8,053, dev.2 213400 2,316 vs 7,347). DERIVED: access violations are (nearly) not in PageFaultCount. C0's 433-527 a frame are **on top of** it and are a separate cost (board: arming 2.6-2.9 ms, openings 1.2 ms thread time).

## 1. Three populations (what the counter holds)

### P1. Remap re-faults (baseline, every scene): about 13 faults per title mapping call
- MEASURED: `rate = a + b x mapping calls/s`, 5 s rows, per run. b = 14.6 (dev.2 004304, n 278, **R2 0.90**), 14.7 (211207, n 194, R2 0.90), 15.0 (194923, n 130, R2 0.92), 12.6 (modmenu-4 094912, n 90, **R2 0.96**), 12.0 (213400, n 230, R2 0.86), 11.4 (ondemand, n 24, 0.89), 11.6 (wc256, n 40, 0.89), 14.8 / 14.1 (wcnb256-kb256 / wcnb256, n 164 / 72, 0.77 / 0.70), 20.2 (batch 7, n 185, 0.64). Adding guard write faults to the fit adds nothing (R2 +0.00 to +0.01 in those runs). Shop front: b 7-22, R2 0.04-0.57 (the call rate barely varies there, so the fit is weak).
- CODE: one 64 KiB console page = 16 host pages. `XMemMapPhysicalPages` -> `unmap` (xmem.rs:2416) -> `show` (2307) `MapViewOfFile3(MEM_REPLACE_PLACEHOLDER)` -> `commit_shown`. A fresh view has no page-table entries: every 4 KiB first touched through it faults once, though the bytes are in RAM. DERIVED: b about 13 of 16.
- MEASURED (dstorage.log M rows, batch 11 shop, 147 s): 745-930 calls/s, **exactly 1 page each**, 583-621 maps and 587-648 unmaps a second, 0.1-0.3 commits/s; unmap 11 us, map 4.8 us, 18-19 ms/s in all.
- Size: shop front 1,100-1,330 calls/s x 13 = **14-17k/s = 480-650 faults a frame (2-2.6 MB)**; standing 4.5k-draw scene 405/s = about 5k/s in the model (2.6k seen); driving 2,400-4,000/s = 31-52k/s.
- Also correlated (per-run Spearman, 24 shop runs, 847 rows): guarded blocks armed outside the lock +0.75, mapping calls +0.61, RAM growth +0.58. The arming follows the same remaps.

### P2. Streaming faults (bursts)
- MEASURED (freezelog.csv, R1 and maxrun-1/2/3): seconds over 200k/s carry 80-200 MB/s of game reads, 1,000-3,100 page reads/s, 60-144k/s transition faults and 19-49k/s cache faults. Quiet seconds carry 1-2 MB/s. This is file-backed and new title memory: world entry, teleports, driving. MAX-MEMORY-1's 0.90 / 0.79 link to copies and windows made (R1) is this population.
- It is the population behind hitches, not behind the steady frame.

### P3. The plateau: +100 to +200k/s, on or off (cause NOT KNOWN)
- MEASURED (freezelog-holder, seconds at 150-200k/s, n 303): transition 9.0k, cache 0.4k, page reads 15/s, game I/O 0.9 MB/s. maxrun-1 (n 463) 19k / 4.0k / 125; maxrun-2 (n 305) 20k / 4.4k / 107. So about **150k/s are neither transition nor cache nor hard**. DERIVED: demand-zero, or valid-page faults on shared views.
- Size: 160-170k/s at 21-25 fps = **6,700-7,600 a frame = 26-30 MB of 4 KiB pages a frame, 600-680 MB/s** (if all are fresh pages). Working set and private stay flat, so as much is given back as is taken.
- It is a switch, not a slope. MEASURED at one second resolution, 222456: 154k (20:29:45) -> 14k (:46), 5-38k for 9 s -> 210k (:55) -> 5k (:57) -> 255k (20:30:00) -> 8k (:02) -> 172k from :03 on. 162926 shop, standing still: +130k/s for 2-3 s about **every 8 s** (33:25, 33:33, 33:41; 35:01, 35:09, 35:17, 35:25) with 10-20k/s between, in other minutes on without a break.
- Roughly scales with frames while on (162926, 5 s rows): 23 fps 160k, 29 fps 180-190k, 34-35 fps 200-212k (about 6,000-6,900 a frame).
- **What it does not follow** (162926, 14:33:00-14:35:27, 65 high seconds (>90k) vs 48 low (<25k)): mapping calls 836 vs 876, unmaps 587 vs 648, maps 621 vs 583, commits 0.3 vs 0.1, page-mapping copies 29 vs 31 (all |r| < 0.13); DirectStorage 112 vs 81 requests/s, 17.4 vs 14.3 MB/s out (r 0.13-0.17). Not one log event type comes or goes with it (counts per second, best r 0.17). The switch unified_back does not explain it alone (on and off in both its states; it does move the 5 s copy-back columns, r 0.57-0.69). **OLD runs: weak with everything (best r 0.36), and more free RAM goes with more faults (+0.36)** = not memory pressure.
- **What it does follow** (162926, per second, n 144): the **time the list-translating threads take, r +0.83** (about +12 ms of thread time a frame); the rest (relay landing ms +0.60, submit worker ms +0.58) is the frame being slower. 222456 (n 52): `lists reset in` +0.68 and list calls, but these move with draws too.
- In both its first appearance and its on/off switching it looks like **one thing that gives memory back to Windows and takes it again every frame, or keeps it, depending on a threshold**.

Candidates for P3 (all GUESS, best first):
1. **The process heap decommitting freed blocks and committing them again** (NT heap, shared by our Rust code, the D3D12 runtime and the driver; the title's `XMemAllocDefault` blocks come from the same one, xmem.rs:510-571). EXA: NT heap defaults are decommit at a free block of 1 page once 64 KiB are free in total (RTL_HEAP_PARAMETERS); google/mozc 3dec806 (Win 11 26200) measured 80k -> 9.2k faults and -4.9 % wall for the same work by switching to the segment heap, and names exactly this mechanism. For: on/off with fragmentation state, per-launch, per-frame size, seen in the allocation-heavy list threads, no system call of ours moves. Against: not shown; MEASURED 9f-mi (mimalloc for our Rust blocks) 769 faults a frame vs 9f plain 734, but neither run was in the plateau.
2. The driver's or runtime's command-list memory (freed at allocator reset, taken again). Same signs; a heap change would not touch it if it is VirtualAlloc.
3. The title's own private memory: its `VirtualAlloc` / `VirtualFree(DECOMMIT)` is forwarded and counted by nobody (xmem.rs:2575-2590), and `XMemAllocDefault` above about 0.5 MB becomes a host VirtualAlloc, freed for real on each free. The 8 s cycle standing still speaks for a title cause.
4. A big per-frame Vec of ours. CODE: the snapshot pool (shadow.rs:1889-1999: 1,024 buffers, the largest + 512 MiB) covers the old 2.3 M faults a frame; staging, upload pool, list scratch and thin streams are pooled (thin 1,024 x 10 KiB; 341 pieces a frame = at most 3.4 MB). Found no per-frame allocation of 26 MB by reading; not exhaustive (the graph was not walked over every `vec![0; n]`).

**Sources the logs rule out for the counted faults** (standing scenes; MEASURED + DERIVED, 5 runs at 2-3k/s): copy-back 20-26 MB a frame, 26 fps = 130-170k pages/s written into title memory, and 30 MB a frame sent up, at 2.2-2.7k faults/s in all. So write watch re-arming, landings, staging and upload fills are **not** demand-zero sources there. (Their cost elsewhere is unchanged.)

### Ranked sources (faults a frame; MB = 4 KiB pages)
| # | Source | Size | Label |
|---|---|---|---|
| 1 | P3 plateau, when on | 4,000-7,500 a frame = 16-30 MB | MEASURED size, cause GUESS |
| 2 | P1 remap re-faults | 480-650 a frame shop front, 100-200 standing, 1,300-2,000 driving (2-8 MB) | MEASURED slope, DERIVED size |
| 3 | Shop front rest (rate - 13 x calls) | 1-18k/s = 40-700 a frame, differs per launch (e.g. 1.1k to 14.7k/s for the same settings) | MEASURED |
| 4 | P2 streaming | 0 steady; 200-350k/s in bursts | MEASURED |
| 5 | Trim re-faults (transition) | 7-20k/s **system wide**, so under 300-800 a frame, mostly not ours | MEASURED |
| - | Guard write faults (not in the counter) | 300-530 a frame | MEASURED |

## 2. Cost and who pays

- EXA (Dawson 2014, zeux 2014, both old CPUs): about 0.68 us per fault + about 0.6 us of zeroing in System + about 0.3 us at free = 400 us/MB = 1.6 us a page; two threads faulting at once serialise in part; zeroing in System can cost whole cores on many-core PCs (Dawson 2022: 8.6 GB in 15 s used four cores).
- MEASURED here: 222456, two neighbouring 5 s lines (20:29:42-20:29:55, 145k -> 9.7k/s): process kernel time 73 -> 65 ms a frame, but list calls also fell 19 %. DERIVED **at most about 1.5 us of kernel time a fault** (one pair of lines). 162926: list threads +12.5 ms for about +3,700 faults = 3.4 us (upper: holds other slowdown too).
- MEASURED **frame, P3 on vs off, same spot, same switch, same launch**: +0.60 ms (n 14/10, 33.5 ms), +0.81 (19/6), +1.72 (18/4), +0.61 (17/4) ms, i.e. **0.6-1.7 ms (2-5 %)** for about 4,000 faults a frame. One launch, one spot, few high seconds; whatever makes the faults may cost time itself.
- Who pays: P1 = whoever touches the remapped page first (title threads, texture pass; DirectStorage writes go through the kept window, xmem.rs:650, and do not re-fault). P3 = the list-translating threads at least (r 0.83); the submitting thread not shown.
- 16-core PC: P1 at the shop front 500-650 x 1.5 us = 0.8-1 ms of thread time across threads, frame effect GUESS 0-0.3 ms. P3 6-20 ms of thread time, frame MEASURED 0.6-1.7 ms.
- 6-8 cores (GUESS from the same numbers): 130-170k/s x 1.5 us = 0.2-0.25 core in the process + 0.1-0.3 core zeroing. Where the list threads already fill the cores that is 3-5 % of the CPU, so 1-3 ms when the plateau is on.

Contract if we change it: P1, P3.3 touch title pages. MEM-A1 (64 KiB / 2 MB commits are fully backed at return, duty; 4 KiB pages may be backed on first touch, freedom): pre-faulting is **kept**, and is closer to the console than today. MEM-A6 (contents not promised zero): keeps any reuse. MEM-A14 / A16 (replacement atomic, every address shows the same bytes): a lever that remaps less must keep both. MEM-A15: view protection must follow the reservation (pre-touch must **read**, never write, a view, and must not touch a read-only or armed page's protection). MEM-A9: decommit keeps the reservation; holding the pages back after a title decommit is SILENT (the console would free the physical page, the title would see a fault on touch). P3.1 / 3.2 / 3.4 are host memory: no rule (SILENT, not visible), except `XMemAllocDefault` blocks, whose address range and alignment are visible (A7, A32): a heap change must keep both.

## 3. Levers, ranked

Frame effects are GUESS unless said; "16" = this PC, "6-8" = six to eight cores.

| # | Lever | 16 / 6-8 | Effort, risk |
|---|---|---|---|
| L1 | **Process heap: segment heap by manifest** (`<heapType>SegmentHeap</heapType>` in a copy of the exe; covers Rust, D3D runtime, driver, and title default blocks) | plateau off: -0.6..-1.7 ms if candidate 1 is right, 0 otherwise / -1..-3 | 1 h, no code; a manifest edit of an exe copy. EXA: 5-12 % wall in mozc, but Chromium measured +13 % CPU in some cases and reverted. Memory may rise. Alignment of title blocks must be checked. |
| L2 | **mimalloc / snmalloc** (our Rust blocks and `XMemAllocDefault` only; the runtime and driver keep the NT heap) | 0..-1 / 0..-2 | built (opt-mi); mimalloc gives freed pages back after a delay by default, so it can fault too: test with purging off (its purge-delay option, GUESS from memory) as a second arm. 9f-mi: no change outside the plateau. |
| L3 | Pre-fault remapped views: touch (read) 16 pages once, in one call, on the mapping thread or a helper | P1 moved, not removed: 0..-0.3 / 0..-0.5 | 1 day. `PrefetchVirtualMemory` does **not** do it (EXA, Microsoft: it fills the standby list, not the working set, so the soft fault stays). VirtualLock / unlock or a read loop would. Contract: MEM-A1 kept. Adds work for pages nobody reads. |
| L4 | Fewer remaps: `map_first` (on) and joining single-page calls; keep the old view until the new one is wanted | P1 halved if half the calls are no-ops: -0.2 / -0.4 | M rows (hi / lo means): 836-876 calls of one page a second against 583-621 maps and 587-648 unmaps; calls that only unmap are in there, so how many skip is not known. Needs MEM-A14 proof. |
| L5 | Fault-ahead by large pages or 2 MB views for title sections | P1 to 1/16th, frame 0..-0.5 | High: 2 MB sections are locked memory (EXA: not pageable), 64 KiB console remaps break them, privilege needed. Not for title pages. For **staging / upload**: they are not a source (above). **Drop.** |
| L6 | Reuse or pin staging, snapshots, upload pools | 0 | Already pooled; not a source today (section 1). |
| L7 | Pin a minimum working set / memory priority | 0 | P3 is not trim (transition 9k/s, more free RAM goes with more faults). Only helps after alt-tab or on 16 GB PCs. Risk: starves others on 32 GB (0.3-2.6 GB free). |
| L8 | Reduce private memory (windows in card memory, WINDOW_KB) | 0 on faults shown | Judged separately (MAX-MEMORY-1 P2). |
| L9 | Fewer guards | 0 on this counter | Guard faults are not in it (section 0). Zero-copy work owns it. |

Order by expected gain per hour: L1, then L2 (already built) in the same plateau-capable run, then the count of section 4, then L3 only if P1 is shown to sit on the submitting thread.

## 4. Cheapest count that names the sources (no build, no admin)

**WsWatch from outside.** `K32InitializeProcessForWsWatch` and `K32GetWsChangesEx` need only PROCESS_QUERY_INFORMATION (EXA, Microsoft) and return, for each page added to the working set, the **faulting instruction, the address and the thread id**, with a count of lost records. A small Python (ctypes) tool beside the game, reading 100-200 ms every second, gives:
- per fault: thread (GetThreadDescription) and address class (VirtualQueryEx: private / mapped / image, protection, allocation base and size, write-combined), module of the PC (ntdll heap code, d3d12, nvwgf2umx / driver, victory, title);
- top 20 allocation bases and top 20 PC modules, share of each, on a plateau second and on a quiet second (by PageFaultCount delta in the same tool).
- **Answer**: heap addresses with ntdll / any PC in list threads = candidate 1; driver image PC = 2; title PC in private title memory = 3; a single big private region in our thread = 4. Mapped 64 KiB views = P1.
- **Must-fail control** (first, on the tool itself, no game): a test process that (a) touches 16,384 fresh pages: the tool must report about 16,384 records in that range, by that thread; (b) does 1,000 unmap + map + touch of one 64 KiB view: about 16,000 (proves P1 is visible); (c) makes 1,000 access violations on a read-only page and 1,000 writes after a write-watch reset: says whether they appear at all (settles section 0.3); (d) does nothing: must be 0. If (a) is short by more than the lost count, the tool is not used.
- Cost and limits: the kernel keeps one buffer per process and drops records when it is full (the lost count says so), so sampling, not a total; overhead on faults unknown (GUESS small), therefore **never in a frame-time run**. It names working-set adds only: a page first seen through a view counts, an access violation does not (control c). Once on, there is no documented "off" call: use a throw-away run.

**Per-phase deltas inside the process** (if a build is wanted later; 60 lines, off by default): `GetProcessMemoryInfo` PageFaultCount is process-wide, so a per-site counter cannot use it. Use `QueryThreadCycleTime` + `GetThreadTimes` kernel time around five suspects (list reset, list translate, snapshot put, refresh, submit) and `NtQuerySystemInformation` as freeze_counters already does. Control: one suspect made to touch 8 MB of fresh memory a frame must raise its own line by about 2,048 faults and nobody else's.

**Live switches that can be alternated for free** (the fault counter is in `memory limits` and, better, in `freeze counters` with VICTORY_FREEZE_COUNTERS=1 and `victory_hle::freeze_counters=info`; 20 s a side is enough for P1 and for P3 while it is on):

| Switch | Answers |
|---|---|
| upload_pool 1 -> 0 | **positive control in the game**: fresh upload buffers every time must raise the rate (bufpool made 72-105/s now). If it does not, the counter is blind to driver memory. |
| list_pool_big, mapped_cache 1 -> 0 | whether list scratch and mapped blocks feed the plateau (candidate 2) |
| map_decouple 3 / 0, map_first 1 / 0 | P1 (expect the rate to move by about 13 x the change of calls; map_first 0 gives the calls back) |
| hash_slices, skip_view_ask, window_idle_s, staging_trim, texture_held_cap | expected no change (sanity, do not spend a run on them) |
| watch_large_xmem | do not flip: linked to ground flicker (WORKBOARD:785, 812) |

Run proposal **R-FAULT-1 (one launch, 10 min, 32 lists, no head fix, pinned save)**: go to (-2029,-5326,5.98) as in exp-opt, then walk or drive as in the world run, with VICTORY_FREEZE_COUNTERS=1, until `freeze counters` shows over 100k faults/s with no I/O (the plateau). Standing still in the plateau for 60 s run WsWatch (20 s), then the switches above, 20 s a side. It is an eye / count run, not a frame-time run. Then the **same thing in the four opt exes** (plain, mi, fat, mi+fat; exp-opt-1..8 stand at this very spot) with freeze counters on: their frame numbers decide L1 / L2 only in launches where the plateau is on, so log its share of seconds with every result and compare only pairs where both launches were in the same state. A launch that never enters the plateau says **nothing** about P3 (none of tonight's 20 shop-front launches entered it).

Micro-test on paper (a 40-line script in the test process above, run when no measured run holds the PC): cost per fault by kind on this CPU, 1 and 8 threads: (i) first touch of VirtualAlloc'd pages, (ii) re-touch after decommit + commit, (iii) after remap of a 64 KiB section view, (iv) after EmptyWorkingSet (transition), (v) heap alloc / free of 64 KiB blocks under NT heap vs segment heap. Bar: if (ii) and (iii) come out under 0.5 us each and scale to 8 threads, the whole topic is worth at most 2-3 ms of thread time, and P1 is parked.

## 5. Already judged: do not repeat

- Snapshots fresh from the kernel: fixed by the pool (shadow.rs:1916-1927 comment; 2.3 M faults a frame before, 5257-5258).
- mimalloc alone: 9f-mi vs 9f plain, 39.0-41.1 vs 41.4 / 41.2 ms, different launches, inconclusive (WORKBOARD:1476, 1480; MAX-FASTALLOC-1.md); earlier "0 ms on RTX 5080" (scout-applied\2026-11-26_2156.md:28, 81), "-5.6 ms" elsewhere (SCOUT-INTEL.md:834-902): never with plateau state known.
- STAGING_POOL: page faults unchanged (THEIRS, SCOUT-INTEL.md:2279).
- LOW_PRIVATE (write-watched 32-bit slice): asking cost 3.7 ms, parked (WORKBOARD:1507-1529).
- LOW_RAM / shedding, snapshot pool to 0, trims: more re-faults (MAX-MEMORY-1 P2 row 5; scout-applied\2026-11-26_1826.md:26). AUTO_TRIM exists, never judged on (MAX-LANDFREE-1 section 2). TARGETS_ROOM_SETTLED doubled faults 36k -> 75k (scout-applied\2026-11-26_1856.md:21).
- "95k/s extra come from the exp builds": not shown by these logs (section 0).
- Copy-back, staging, upload volume as the fault source: not in standing scenes (section 1).

## NOT CHECKED
What creates P3 (no stack, no address); whether PageFaultCount includes write-watch first writes (control c decides); whether 222456 and R1 used the same exe; the 222456 / 162926 launch state before the plateau; DLSS / Streamline / Smooth Motion DLLs as makers of faults (NvPresent64.dll loaded tonight, unverified); the share of P1 paid on the submitting thread; titles' own VirtualFree decommit counts (uncounted); per-copy `MapViewOfFile3` pages beyond the M rows; any 6-8 core measurement (all GUESS); the two-stage spread of the shop-front residual (1-18k/s by launch) is unexplained; tonight's shop-front fits (b 7-22, R2 0.04-0.57) are weak. Where a per-run fact rests on one launch or one spot it says so above. No line here closes a lead.
