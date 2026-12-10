# MAX session memory census (part 1: census)

Read-only analysis. Sources: victory.log of runs 20261129-214227 (R1), 20261129-225603 (R2, max-batch1), 20261130-004156 (R3, max-batch2-cold), 20261130-013814 (R4, max-batch3-fresh); freezelog.csv of freezerun-20261129-213123 (R1), maxrun-1 (R2), maxrun-2 (R3), maxrun-3 (R4). Times are UTC as in the logs (file names are local, UTC+2). Parsed: 225/160/127/90 "memory in brief" lines (every 5 s) and the matching copystat lines. Everything below is from log numbers; "(inf)" marks inference.

Machine: 31.6 GB RAM (queried), card 15209 MB. Idle PC before the game: about 17.9 GB free (freezelog first row of R1).

How the columns map (checked: log "PC's shared memory" total equals freezelog game_gpu_shared, log "card" equals game_gpu_dedicated within ~2 %):
- process RAM = working set, private = private bytes (both from the 'memory in brief' line); committed = "commit X of 97188 MB" (whole PC).
- host texture copies = "host copies of textures the title fills"; other host textures = "(targets, written)".
- title-memory copies = PC shared memory: windows + title stock; plus list scratch, staging, upload pools, "other" (= shared total minus the five named; the log field "other" itself is not parsed, derived).
- pipeline side = shader containers + translations (copystat). The pipeline library's file is 118 / 247 / 0 / 0 MB (R1..R4) and is a file size; the log gives no resident size for it.
- named = host texture copies + other host textures + PC shared memory + containers + translations. Unexplained = private - named.
- Descriptor heaps and readback pools: no MB figure in any log (descriptor line only gives "changed heap pages per frame", ~5.5 steady, ~250 in bursts). Upload pools are in the shared breakdown (13 to 25 MB).

Moments: entry = first memory line after "world-entry gate open" (R1 19:45:38, R3 22:42:38, R4 23:39:03; R2 has no gate line, I used its first memory-pressure warning 20:57:15); mid = middle line of the run; peak = line with the largest private.

## 1. Census table (MB)

| Run | Moment | UTC | RAM (ws) | Private | PC commit | PC free | GPU ded. | GPU shared | host tex copies | other host tex | windows | title stock | scratch | staging | upload pools | shared "other" | containers | transl. | named | unexplained |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R1 | entry | 19:45:47 | 14928 | 17227 | 49274 | 1335 | 5354 | 4203 | 1222 | 1009 | 2464 | 0 | 187 | 42 | 2 | 1508 | 189 | 127 | 6750 | 10477 |
| R1 | mid | 19:52:12 | 14913 | 26383 | 58069 | 1884 | 10647 | 5731 | 2463 | 1620 | 3672 | 0 | 117 | 52 | 16 | 1881 | 189 | 179 | 10189 | 16194 |
| R1 | peak | 20:00:16 | 13850 | 30649 | 62258 | 630 | 12146 | 7539 | 2337 | 1700 | 5460 | 0 | 81 | 57 | 18 | 1923 | 189 | 184 | 11949 | 18700 |
| R2 | entry | 20:57:18 | 18609 | 17974 | 48560 | 755 | n/a (adapter 8608) | n/a (adapter 4220) | 1736 | 1060 | 2144 | 0 | 159 | 51 | 11 | 1674 | 189 | 179 | 7203 | 10771 |
| R2 | mid | 21:03:06 | 15731 | 23128 | 53291 | 1959 | n/a (adapter 11185) | n/a (adapter 4813) | 2564 | 1331 | 2692 | 0 | 115 | 64 | 15 | 1805 | 189 | 183 | 8958 | 14170 |
| R2 | peak | 20:59:10 | 18673 | 24376 | 54960 | 557 | n/a (adapter 11799) | n/a (adapter 5962) | 3918 | 1309 | 3996 | 0 | 92 | 55 | 15 | 1829 | 189 | 180 | 11583 | 12793 |
| R3 | entry | 22:42:42 | 16936 | 19992 | 53205 | 2041 | 6359 | 3559 | 1375 | 894 | 1864 | 21 | 162 | 60 | 2 | 1449 | 189 | 69 | 6085 | 13907 |
| R3 | mid | 22:47:30 | 15088 | 23139 | 56519 | 2338 | 8636 | 4428 | 2139 | 1373 | 2484 | 0 | 104 | 65 | 13 | 1773 | 189 | 177 | 8317 | 14822 |
| R3 | peak | 22:52:53 | 15608 | 24598 | 58218 | 2026 | 9867 | 4412 | 4147 | 1383 | 2436 | 0 | 201 | 68 | 13 | 1689 | 189 | 181 | 10307 | 14291 |
| R4 | entry | 23:39:08 | 18436 | 17532 | 50345 | 640 | 5264 | 3626 | 1349 | 1032 | 1856 | 20 | 119 | 43 | 2 | 1551 | 189 | 107 | 6268 | 11264 |
| R4 | mid | 23:42:18 | 15497 | 24847 | 57818 | 2587 | 10377 | 4682 | 2470 | 1311 | 2680 | 0 | 106 | 63 | 14 | 1819 | 189 | 176 | 8828 | 16019 |
| R4 | peak | 23:41:11 | 18235 | 25765 | 58763 | 824 | 10047 | 5956 | 4619 | 1302 | 3972 | 0 | 131 | 75 | 14 | 1763 | 189 | 175 | 12240 | 13525 |

Run-wide extremes (log + freezelog):

| Run | length (min) | max private | max RAM | max PC commit | min PC free | page-fault samples >150k/s (of) | bursts |
|---|---|---|---|---|---|---|---|
| R1 | 19.3 | 30649 | 17858 (freezelog), 17483 (log) | 62258 | 256 | 91 of 1177 (7.7 %) | 37 |
| R2 | 13.6 | 24455 | 19507 | 55032 | 428 | 531 of 806 (66 %) | 53 |
| R3 | 10.8 | 24599 | 18859 | 58277 | 604 | 345 of 632 (55 %) | 71 |
| R4 | 7.6 | 25842 | 20578 | 58823 | 300 | 364 of 590 (62 %) | 49 |

Context facts:
- Start of every run (first line, nothing loaded): private 8.8 to 10.5 GB with only about 1.9 GB named (R4: 10437 private, named 278+298+823+87+17 = 1503). So about 8.9 GB of "unexplained" exists before any VICTORY copy (inf: the title's own heap / address-space commit). Real unexplained growth above that: R4 +2.3 GB at entry, +7.1 GB mid, +4.6 GB at peak line.
- Private is 6 to 8 GB above RAM all through play (freezelog average private minus working set: R1 8.0, R2 6.1, R3 7.8, R4 7.7 GB). With PC free at 0.3 to 2.5 GB (avg 2.2 to 2.5 GB), the OS trims the process (inf: it keeps 7 GB of private pages out of the working set; compressed/standby).
- Pagefile use stays at 1.9 to 3.1 %; hard reads are small (avg 400 to 550 page reads/s, 15 to 28 MB/s disk). Soft faults dominate: avg transition faults 28k to 34k/s, game page faults avg 47k/s (R1) vs 139k to 145k/s (R2 to R4).
- "host memory pressure" warning fired only 1, 1, 2, 2 times per run (R4: 23:38:56 with physical_free 1326 MB, and 23:41:06 with 1535 MB free, texture_staging 110 MB).
- Card: 11.9 GB at end R1, 9.0 GB R2, 9.8 GB R3, 10.4 GB R4 of 15.2 GB; "free in our texture blocks" 0.8 GB at entry, 4.1 GB at the end of R4.

## 2. Churn

Sum over the whole run of the 5 s lines ("since the line before"); "again" = host copy made again after it was let go.

| Run | host copies let go (count / MB) | made again (count / MB) | host copies made (count) | windows made, cumulative MB (alive at end) | title stock made | list scratch made | staging blocks made | upload pools made | page-fault rows >150k/s in the 5 s lines |
|---|---|---|---|---|---|---|---|---|---|
| R1 | 378159 / 27082 | 92441 / 8848 | 490090 | 34252 (4.6 GB) | 1386 | 6955 | 6912 | 5045 | 11 of 225 |
| R2 | 95679 / 11464 | 21402 / 3359 | 240458 | 17804 (4.7 GB) | 1081 | 5172 | 2176 | 3729 | 110 of 160 |
| R3 | 52024 / 6398 | 13013 / 2089 | 159925 | 12060 (2.4 GB) | 767 | 1975 | 2112 | 2868 | 74 of 127 |
| R4 | 104633 / 7990 | 10552 / 1056 | 136402 | 11404 (2.6 GB) | 778 | 1082 | 1984 | 2225 | 56 of 90 |

Reading (facts): R4 let go 8.0 GB of copies and remade only 1.1 GB (13 % remade); R1 let go 27 GB and remade 8.8 GB (33 %). Cumulative windows made exceeds windows alive by 6 to 30 GB, yet the log's "shared churn per frame" always shows frees 0.00 and creates 3.0 to 4.8 per frame (inf: windows are dropped by a path the "frees" counter does not count, so the churn is invisible in that field). bufpool shows steady ~70 to 78 new host buffers a second in every run, biggest site "shared host.rs:3329" (the list-upload buffer, x24k to x39k by the end; R1/R2 build had it at host.rs:3259 x51k to x69k) and shadow.rs:7769 (window buffers, x2.5k), ~1900 to 2200 reused a second.

Page-fault bursts and what was being made (5 s lines; the freezelog second-resolution bursts are listed by run in the table above; sampled correlation of log page faults vs the same 5 s):
- R1: strong link to making. Correlation of page faults/s with host copies made 0.90 and windows made 0.79. Rows >150k/s averaged 832 MB of windows and 10124 host copies made per 5 s, vs 118 MB / 1778 in the quiet rows. Top seconds: 19:50:08 (288k/s, windows +1524 MB, 13552 copies made), 19:45:47 (223k/s, windows +2544 MB, entry), 19:50:29 (222k/s, 14596 made, 911 made again).
- R2: 20:57:18 347k/s (windows +2208 MB, 6943 made, entry); 20:59:05 223k/s (windows +996 MB, 15058 made); 20:56:22 257k/s with 0 windows and 462 made (first-line start, loading the title: private 2.2 GB in 5 s).
- R3: 22:44:46 211k/s (windows +596 MB, 14078 copies made, private +1866 MB); 22:47:45 202k/s (2033 made, 280 windows MB).
- R4: 23:41:06 245k/s (windows +864 MB, 10461 made, private +598 MB, one of the two pressure warnings); 23:39:19 230k/s (windows +1180 MB, 7697 made, private +2341 MB, entry); 23:40:56 228k/s (136 windows MB, 4066 made).
- Steady state (R2 to R4, after the first minutes): page faults sit at 140k to 190k/s almost all the time with only 100 to 140 MB of windows per 5 s and ~1.2k to 1.7k copies made; correlation falls to 0.2 to 0.3. A 25 MB/s allocation rate cannot cause 150k faults/s (150k x 4 KB = 600 MB/s) (inf: the steady faults are re-touching trimmed pages of the 7 GB private-above-RAM, i.e. memory pressure, not new allocation).

### The "white tree flash" moments

R3 (run 20261130-004156), about 22:51:47 (capture-1 at 22:51:49, f22992):
- 22:51:16 to 22:51:42: five quiet seconds-blocks: made 0 to 10 per 5 s, let go 0, host copies 3350 MB (77.2k alive), PC free 2.0 to 2.2 GB, private 24.0 GB flat, page faults 134k to 145k/s.
- 22:51:47 line: made 576 (was 6), made again 119, host copies 3350 to 3393 MB, "free in texture blocks" 1193 to 1150. 22:51:52 line: made 631; 22:51:57 line: made 1794, windows 2508 to 2544 MB, card 9281 to 9297. Freezelog per second: page faults 142k at :42 rising to 163k at :43, 181k at :49 and :50; free RAM 2025 to 1922 MB; no private drop.
- So in R3 the flash coincides with a sudden burst of host copies being made (from ~0 to 600 to 1800 per 5 s) after a quiet half-minute; nothing was let go in this window (no let-go at all in 22:51:01 to 22:52:33; first let-go 1617 copies at 22:52:38). Host copies kept growing here (3326 to 3996 MB in 100 s). No memory-pressure warning near (R3 warnings at 22:42:43 and 22:44:48 only).

R4 (run 20261130-013814), 23:44:48 (capture-3 at 23:44:48, f taken at that second):
- 23:44:39 to 23:44:40 (8 s before the capture): freezelog shows private falling 25031 to 24548 MB (-483 MB) and working set 15566 to 15113 MB in one second, PC free 2293 to 2755 MB (+460 MB), page faults peaking 237k/s, hard reads 387/s, 243 hard faults/s in the freeze_counters line. The named categories did not move in that second (card 10373 to 10399, windows 2616 to 2652 MB, shared 4610 to 4649). That 480 MB came out of the unnamed part (inf: the OS trimmed the process or the title released memory).
- 23:44:41 line: let go 1198 copies (110 MB), made again 384 (22 MB), made 946. 23:44:46 line: let go 267 (22 MB), made again 674 (39 MB), made 1537; 23:44:51 line: let go 597 (51 MB), made again 455 (45 MB), made 1062. So in the five seconds around the flash 674 copies were made again that had just been let go.
- Host copies 1558 to 1604 MB (14.3k to 14.6k alive); this is the shrinking phase: from 3 GB (61k alive at 23:43:19, 2995 MB) down to 1276 MB by 23:45:52, i.e. R4's new let-go is cutting copies while the scene still needs some (inf: let-go then re-make explains a texture showing the white placeholder for a few frames).
- Page faults 155k to 205k/s per second (freezelog 23:44:48: 205k/s); no pressure warning at that time (warnings 23:38:56, 23:41:06).

## 3. What scales with play time and what is fixed

Method: first third vs last third of the part of the run from entry + 2 min (MB/min over the gap between the two third-midpoints). Spans: R1 9.6 min, R2 7.4, R3 5.5, R4 3.4 (R4 too short for a trend, R1 the only long run).

| Category | R1 | R2 | R3 | R4 | Verdict |
|---|---|---|---|---|---|
| Private | 24.0 to 28.5 GB (+468/min), peak 30.6 | 22.9 to 24.0 (+156/min) | 23.1 to 24.1 (+182/min) | 24.7 to 24.7 (+9/min) | grows in R1 to R3, flat in R4 |
| PC commit | +455/min | +136 | +194 | -22 | follows private |
| Host texture copies | 2.45 to 2.92 GB (+48/min) | 2.55 to 3.55 (+135) | 2.36 to 3.46 (+201) | 3.0 to 1.5 (-442) | grows when not let go (R2, R3); R4 let-go reverses it |
| Windows (title copies) | 3.1 to 4.6 GB (+157/min), 5.5 GB max | flat (+13) | flat (-18) | 2.9 to 2.6 (-80) | R1 grows (first 0 to 3.7 GB in the first 6 min in all runs: entry fill), then fixed 2.5 to 2.9 GB in R2 to R4 |
| Other host textures | 1.55 to 1.68 (+12) | +5 | +7 | +13 | fixed, 1.3 to 1.7 GB |
| Title stock | 0 (224 MB seen only at start) | 0 | 0 to 21 | 0 | fixed small |
| List scratch / staging / upload pools | 80 to 190 / 40 to 60 / 2 to 18 MB | same | same | same | fixed (tens to ~200 MB), cumulative made keeps rising |
| Shader containers | 87 to 189 MB, flat after ~2 min | same | same | same | fixed 189 MB |
| Translations | 92 to 184 MB (fill during first minutes) | 59 to 185 | 11 to 181 | 17 to 177 | fixed ~180 MB after warm-up |
| Pipeline library file | 118 MB | 247 MB | 0 | 0 | not resident, file size |
| Card (VRAM) | 9.3 to 11.1 GB (+192/min) | +18 | +135 | +147 | grows slowly, 15.2 GB budget |
| Unexplained (private - named) | 14.5 to 16.9 GB (+244/min) | +2/min | -9/min | +521/min | R1/R4 grow, R2/R3 flat |
| PC free | 1.37 to 1.21 GB | 1.6 to 2.0 | 1.9 to 2.1 | 2.1 to 2.5 | always 0.3 to 2.6 GB |

Summary (facts then inference):
- Fixed after warm-up: containers+translations ~370 MB, scratch+staging+upload pools ~200 to 260 MB, other host textures ~1.4 GB, windows 2.5 to 2.9 GB (R2 to R4), PC shared total 4.4 to 4.8 GB.
- Scales with time or scene: host texture copies (up to 4.6 GB, R4 peak line 23:41:11), card, and in R1 windows (5.5 GB) and private (+468 MB/min, 30.6 GB peak).
- R4: copies fell 1.5 GB by let-go yet private stayed at 24.6 to 25.1 GB and "unexplained" rose 1.8 GB; PC free rose only +0.4 GB (inf: freed copy memory is not handed back to the OS, or the title's own growth took it).
- The big block is "unexplained": 11 to 18.7 GB at all moments, of which ~8.9 GB is present at the first line (title memory before our copies, inf). Our named copies (host texture copies + other textures + PC shared + pipeline side) are 6.1 to 12.2 GB.

## 4. Does reducing memory look like the lever? (user's question)
Facts: PC free is 0.3 to 2.6 GB for the whole play, private is 6 to 8 GB above the working set, and game page faults average 47k/s in R1 but 139k to 145k/s in R2 to R4 (55 to 66 % of seconds above 150k/s vs 7.7 % in R1). PC free was no higher in R1 (avg 2.5 GB vs 2.2 to 2.5 GB), so free RAM alone does not explain the R1 vs R2-R4 gap; the faults in R2 to R4 are not tied to allocation (steady state allocation ~25 MB/s). Inference: cutting named copies by 2 to 3 GB (host texture copies up to 4.6 GB, windows 2.5 to 4 GB) would lift PC free from ~2 GB to ~4 to 5 GB, which may reduce trimming, but these logs do not prove it. The 480 MB single-second private drop in R4 at 23:44:40 shows the OS reclaims in jumps of that size.

## Plan

Part 2, written 2026-11-30 about 02:10 PC clock (MAX, opus). This part only reads files. Nothing was edited in code, nothing was built, and no game was run. Kit: **GDKX 10.0.26100.9661 (2026.10)**. `K` is `[kit-docs-root]/`. All kit content is in my own words. Code: `build-max-batch3` at `80ec5c981`. Logs: the four `victory.log` files above (ANSI stripped). Tags: [KIT] [CODE] [LOG] [INF].

### P0. Three corrections to read before part 1
1. **Private is commit, not RAM** [CODE/LOG]. Every byte of card memory shows up in our address space as committed write-combined private memory, and only about 10 % of it is in RAM (MEMORY-CUT.md §2: 9.7 GB of WC private, 0.93 GB in RAM). So the host texture copies (2.3-4.6 GB) and the targets (0.9-1.7 GB) in part 1's "named" column are **card memory** (`copystat.rs:833` prints them inside "the card X of Y MB"; `pool.rs:631` uses DEFAULT heaps). They count toward private, but cost almost no RAM. The same holds for part of "unexplained": card use minus textures is 4.1 GB at R4 peak and 8.1 GB at R1 peak (texture-block holes 2.6-4.1 GB, card copies, BVH, card buffers). [INF] Therefore "private is 6-8 GB above the working set" is mostly that mirror. It does not show that 7 GB is being trimmed.
2. **The pressure flag was on far more often than the warnings suggest** [CODE/LOG]. The warning prints only when the flag changes (`residency.rs:667-678`). With `VICTORY_PRESSURE_PHYSICAL=1` (all four launchers), the flag goes on at ≤1,536 MB free and off at ≥2,560 MB (`residency.rs:605-611`). Memory lines that say "under pressure": R1 178 of 225, R2 148/160, R3 72/127, R4 30/111.
3. **The fault gap between R1 and R2-R4 does not look like memory pressure** [LOG/INF]. Transition faults (re-faults of trimmed pages) are about the same in every run, 28-34k/s. Total faults are 47k/s in R1 and 139-145k/s in R2-R4, with the same free RAM. R1 ran the 0.3.0-dev.1 release and R2-R4 ran exp/max builds (map_decouple, page recycling). The extra ~95k/s is more likely code-driven: demand-zero touches, view remaps re-faulting through the section, or guards. That is not proven.

### P1. Contract vs what we allocate
[KIT]:
- **Size.** A Series S title gets 7,998 MiB (standard) or 8,572 MiB (advanced); Series X gets 10,208 / 13,312 MiB (`[kit-ref:f87a4f4d]`, table). The title partition also pays for its code, copy-on-write data, stacks, page tables and heap metadata (same page, "[REDACTED: kit text]").
- **Residency.** There is no page file. 64K and 2M pages are physical at allocation (GDKX-FREEZE-1). A full title therefore never sees a fault stall on its own memory, and a failed allocation is the only way to go over budget.
- **Who owns texture memory.** The title owns all of it. Graphics memory is one CPU+GPU address space allocated by the title (`XMemVirtualAlloc` / `XMemAlloc` types: garlic, onion, cached garlic; `[kit-ref:2ab7229e]`, introduction and type table). The driver's own long-lived allocations (descriptor heaps, pipeline memory) come from the same title allocator. Resources are placed at title addresses (`[kit-ref:0fd6bc7f]`). Nothing evicts them: a texture stays valid while its pages stay mapped.
- **CPU-visible GPU memory.** The GPU reads the title's bytes where they are. There is no upload copy and no second copy. Visibility is made by the title's own flushes and fences (MAX-GDKX-TRACKING-1 §1).

| Category (census) | Size | Verdict | Why |
|---|---|---|---|
| Title heaps + physical pages + title files (most of the ~8.9 GB "unexplained" at the first line) | ≤ ~8.4 GiB by contract in S | **needed by the contract** | It is the title's own budget. What we could change is the form (pageable 4 KiB host commit and a pagefile section), not the size. |
| Windows (PC shared, 1.9-5.5 GB, 2.5-2.9 GB steady) | duplicate of title memory | **emulation overhead, cuttable** | On the console the GPU reads title memory in place. The windows live in RAM (~85 % resident, MEMORY-CUT §1) and are the biggest RAM item we own. |
| Host texture copies (card, 1.3-4.6 GB) | card + commit, ~10 % RAM | overhead, **needed by our design** | Host layout and format need their own copy. Cutting it saves almost no RAM and causes the re-makes (P3). Do not cut it for RAM. |
| Other host textures (targets, card, 0.9-1.7 GB) | fixed | overhead, needed | Render targets and written textures. They are never let go. |
| PC shared "other" (1.4-1.9 GB) | fixed | **unknown** | Derived as a leftover (LOWRAM-OTHER-1 §1). `VICTORY_OTHER_COUNT=1` would name it, but that counter (exp/lowram-other) is not in batch3. |
| List scratch, staging, upload pools, title stock (0.2-0.3 GB) | fixed | overhead, small | Not worth a run. |
| Shader containers + translations (~0.37 GB) | fixed | overhead, small | The console runs native code. Dropping them is not worth it (MEMORY-CUT §3). |
| Process heap / driver (~1.8 GB non-Rust heap in MEMORY-CUT §1, inside "unexplained") | | **unknown** | Pipelines, lists, CPU descriptor heaps (inferred). |
| Card memory beyond textures (holes in 64 MiB blocks 2.6-4.1 GB, card copies, BVH) | card + commit | overhead | It is not RAM. The holes are VRAM waste (MEM6). |

### P2. Ranked cuts (PC RAM freed, not private)
| # | Cut | RAM saved (census) | Risk | Change | One-run proof |
|---|---|---|---|---|---|
| 1 | **Windows into card memory the CPU writes**, `VICTORY_WINDOWS_BAR_MB=1536..2048` (`shadow.rs:598-640`, GPU_UPLOAD heap with no PC-side copy; it refuses past 80 % of the card) | **-1.3 to -1.7 GB** RAM, and -1.5 to -2 GB of PC shared memory. +1.5-2 GB of card. | CPU reads of WC VRAM are slow, but no shader is declared to write a window. It raises card % (see the 68 % cliff in P3). A tester's set that included it showed T-poses and black textures, with no bisect done (SCOUT-INTEL l.589). Our own one sample on dev.20: frame time neutral, no picture complaint (WORKBOARD l.909). [Vice-Tay #278](https://github.com/TaynanGT/Vice-Tay/pull/278) (4070 Ti S, 32 GB, 55 min): RAM -5.8 GB, free 0.7→3.6 GB, same fps (author's numbers). | env only | Shared line `windows N MB` falls. `card copies of title memory` rises by the cap. PC free +1.3 GB or more. |
| 2 | **Window grid** `VICTORY_WINDOW_KB=256` + `VICTORY_WINDOW_TAILS=1` (`shadow.rs:7299-7355`) | -0.8 to -1.1 GB (only 1.29-1.32 GB of the 2.1-2.7 GB is ever asked for, MEMORY-CUT §3) | Never run in a game. The same memory can sit in two windows, so refreshes change, and stretch or garbage vertices are possible. More CPU refresh work. | env only | Windows MB ≤ ~1.6 GB. Frame time within ±5 %. Picture at walls, interface and boat. |
| 3 | **Other programs on the PC** (no code) | the idle PC had only 17.9 GB free before R1: ~13.7 GB in use by the OS and others (HANDOFF-16: 29 `claude` processes, 3.9 GB committed) | none for the game | none | PC free at the menu |
| 4 | Texture-block holes (VRAM 2.6-4.1 GB), CPU sides of card copies (0.66 GB, MEMORY-CUT R5.1), `VICTORY_INPLACE` probe for windows | holes: VRAM/commit only. Card-copy sides: -0.66 GB RAM. INPLACE: up to all windows | large code (card_merge rewrite) or untested (INPLACE locks pages, error 87 on the title's VirtualFree) | code | later |
| 5 | **Not recommended: `VICTORY_LOW_RAM=1`** (`residency.rs:58-130`) | measured 24 MB and 132 MB freed in two tester logs (TESTER-REPORT-13, AMD-TESTER-2). Windows are used every frame, so the 4-frame/500 ms idle rule finds few. | Below 1,536 MB free (we sit at 0.3-2.6 GB) it sheds idle host texture copies, stops staging growth, and moves the host-texture idle to 1.5 s (`residency.rs:653`): **more let-go and re-make, so more flashes**. About +2 ms a frame while shedding (WORKBOARD l.912). | env | would show more "let go"/"made again" |

Not cuts, but on the same lines: `VICTORY_TEXTURE_HELD_CAP=128`, `VICTORY_SHARED_BUDGET_MB` (a cap that makes allocations fail like a 16 GB PC: testing only), and `VICTORY_CARD_WINDOWS_MB` (keeps the PC side as well, so it saves no RAM; it adds VRAM, MEMORY-CUT §2).

### P3. Does memory pressure explain the user's symptoms?
- **White tree flashes: mostly no. It is our own let-go policy, mostly driven by card %, not by PC RAM.** [LOG/CODE]
  - **R4.** The launcher sets `VICTORY_TEXTURE_KEEP=1`. In `resource.rs:2306-2316` that value turns the 88 % `vram_keep` rule off. The tiered `vram_idle_for` (`host.rs:228-252`) applies instead: 600 s idle below 68 % of the card, **30 s at ≥68 %**, 2.5 s at ≥75 %, 1 s at ≥85 %.
    - At 23:43:19 the card was 68.0 % (10,337 of 15,209 MB). At **23:43:24 it was 68.1 %, and 46,741 copies (1,335 MB) were let go in one line**. Copies then went at 0.3-3k per 5 s, and host copies fell from 3.0 to 1.5 GB.
    - The pressure flag was **off** from 23:42:13 (free 2.2-2.7 GB).
    - At the flash (23:44:41-46), 384 and 674 copies were made again (of them 66 within 5 s, 275 within 30 s, 326 later; `texture blocks in brief`).
    - So R4's flash is the 68 % cliff, with 4.8 GB of the card still free.
  - **R3.** The card was at 61 %, so the limit was 600 s. Nothing was let go from 22:49:28 to 22:52:33.
    - At the flash, 119 + 86 + 483 copies were made again, **all "later" (more than 30 s after their let-go)**.
    - The last let-go before it ran 22:44:52-22:49:28 **under the pressure flag** (free 1.4-2.5 GB). With `HOST_TEXTURE_SCOPE=1` that let-go is limited to placed copies whose title memory was unmapped (`resource.rs:2394-2401`).
    - [INF] So R3's flash is copies dropped while the title had unmapped them, and re-made when it mapped them back. RAM pressure changed only when they were dropped. The white is our first fill arriving late, not memory running out.
  - Contract: the console never lets a texture go while its pages are mapped, so every let-go plus re-make is an emulation artefact.
- **World-entry stop: plausibly yes, in part.** PC free at entry was R1 1,335, R2 755, R3 2,041 → 715, and R4 640 → **301 MB** (23:39:19). Entry makes 1.9-2.5 GB of windows and about 1.3 GB of host copies within about 10 s. MAX-ENTRY-1's phase (b) is single `MakeResident` calls of about 0.6 s under ~0.4 GB free. Cold pipelines add to it on a cold cache (R3: 3,577 ms). Not proven.
- **Black labels** (R4, ~23:42Z): they fall inside R4's pressure window (23:41:06-23:42:08, 6,295 copies let go at 23:41:22). The more likely cause is the known "slot shows empty until the copy is made" family (WORKBOARD l.1186). Weak link.
- **Missing textures:** same family as the black labels. Linked to churn, not to RAM size.
- **Freezes / faults:** P0.3. FREEZE-RUN-214227 already found 0 hard faults in the frozen seconds.

### P4. The one-run test (it answers both hypotheses; the log says which rule let each copy go)
- **Build:** the current baseline exe, no new code (`mangrove-max-batch3.exe` fe8ec303 or its successor). Use a fresh byte copy and the **warm** `cache-batch3-fresh`, so that cold pipelines do not mix into the world entry.
- **Launcher:** a copy of `Play-max-batch3-fresh.cmd` (never edit the original) with two changes:
  - **remove `VICTORY_TEXTURE_KEEP=1`** (unset = the 88 % `vram_keep` rule: 600 s keep, then the longest idle down to 85 %);
  - **add `VICTORY_WINDOWS_BAR_MB=1536`**.
  - Everything else stays the same. Note PC free at the menu; the R4 run is the reference, with the same other programs open.
- **Expected:** PC free +1.3 GB (windows at ~85 % in RAM). Card: +1.5 GB of windows, plus 1.5-3 GB of copies kept, for **12.5-14.5 GB at 8 min (82-95 %)**. The 88 % line (13.4 GB) can be reached late in the run. Its let-go then shows as "N sweeps with a limit asked for X MB" in `texture blocks in brief`, so it is still attributable.
- **Route:** the same as R4. Prison start, world entry (about 1 min), open play through the tree area and the boat scene, about 8 min. End early once the answer is in (`STOP-RUN`).

| Question | Lines | Answered when |
|---|---|---|
| Flashes = let-go then re-make? | user's count of white-tree flashes (R4: 1 noted in 8 min); per 5 s: `host copies let go`, `made again` + the age split in `texture blocks in brief`, `sweeps with a limit`, "under pressure" | **Yes** if let-go stays ~0 (apart from unmapped copies) and no flash comes in the tree area before 88 %. **No** if a flash comes with let-go 0 and made-again 0. Then the cause is the first fill of **new** copies (R3 22:51:47 also had made 6→576→1794), and the next step is the stand-in / first-fill path, not memory. |
| Entry stop = RAM? | `frame pacing … max_ms` at world entry (R4: 3,045-3,577 ms), `entry burst per` lines (calls >50 ms, MB available), PC free at 23:39-type entry lines (R4 min 301 MB) | **Yes** if free stays above ~1.5 GB and max_ms falls clearly. **No** if free rises and the entry frame is the same. |
| Pressure and faults | number of "under pressure" lines (R4 30/111), PC free median (R4 ~2.2 GB), share of seconds with faults >150k/s (R4 62 %), transition faults (freezelog) | Free +1.3 GB with the fault share unchanged confirms P0.3 (code-driven faults) |
| Windows really moved | shared line `windows N MB` (R4 2.6-2.9 GB) falls by about 1.5 GB; `card copies of title memory` +1.5 GB | Read in the first 2 min; if windows did not move, stop |
| Black labels | user, boat scene | seen or not |

- **Stop at once if:**
  - T-poses, black or missing geometry appear (the SCOUT-INTEL l.589 guardrail);
  - the card passes 90 % with 1-1.5 s sweeps;
  - frame time is clearly worse than R4.
- **If the flash answer is "yes":** the code fix is small. Drop the 68 %/75 % tiers in `vram_idle_for` for an LRU let-go "down to N %", as `vram_keep` does, with N chosen so that windows in BAR memory fit. Then make `WINDOWS_BAR` the default on cards with ReBAR, behind the switch.
