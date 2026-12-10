# LARP-RQ-STUTTER-1: Larp frame-time SPIKES (p99, hitches, stutter), not the average

Agent: LARP-RQ-STUTTER-1 (qwen4-max), 2026-12-10 ~16:2x-17:xx. Read-only research: NO cargo, NO game launch, no edits except this note. Owns no worktree.
Test build: perf/larp-defer-lists c9f4408 (source W\larp-defer-lists, read-only). Rig: RTX 5080 + 9950X3D, 32 GB.
Labels per CLAUDE.md: MEASURED / CODE / EXA / GUESS; limits H_Lim / I_Lim / U_Lim. Every experiment below is a PROPOSAL for MAX (agents never launch).

## 0. Ranked table + short verdict (TOP, per brief)

### 0a. Ranked causes of hitches in normal play (compact; full OPPORTUNITY/RECOVERABLE/MINIMUM/EXPERIMENT in sec. 5)

Ranked by spike ms × frequency in the normal-play population, then evidence strength. Code sites in W\larp-defer-lists (graphify-larp rc2, lines re-verified in tree).

| # | cause | spike opportunity (source) | recoverable | code site |
|---|---|---|---|---|
| 1 | **NVIDIA driver DXCache `.nvph` page-in at first-use PSO** | play.log 4 >1 s + 27 >500 ms isolated, all made=0; #3977 driver_ms 6-14 s (EXA, 4090) | **I_Lim** (relocate into menu hold / pre-fault; driver I/O, not H_Lim) | `pipeline/blobs.rs`, `make.rs`; SLOW_MAKE log ≥250 ms |
| 2 | **Memory pressure / paging on area change** | FUN-REVIEW-1: 25 freezes >0.5 s, 9 >3 s, worst 13.3 s / 43 min after `host memory pressure` 1.5 GB free (VIctory MEASURED) | **I_Lim** (RAM headroom; no cargo while play; DLSS performance −2.6 GB) | host `memory pressure` line; `tools\lock` 0 builds while play |
| 3 | **Title range-allocator infinite loop (deferred destroy)** | FREEZE-1: v1.2.4 froze twice ~2 h, 20 s+; profile.log 1 stall 16:08Z (CODE+MEASURED) | **I_Lim/U_Lim** (bounded-walk patchable; root cycle U_Lim) | title image +0xad5100; `hooks.rs ingame_ticking`; `stall.rs` |
| 4 | **Texture streaming / traversal / tile-mapping** | play.log 100-1000 ms at area changes; XEL sparse multi-min tile-mapping (load-time); xcl zone-border hitch (EXA) | **I_Lim** (NVMe/DirectStorage/BypassIO; prefetch; async) | `pieces.rs:668`, `mips.rs:452`, `pager.rs`, `dstorage/store.rs:1054` |
| 5 | **First-time PSO/shader compile (boot/menu, NOT in-play)** | bootL 1-10.9 s every run; cold translating_s 1288 (~21 min); CACHE-KEY-1: translation ~16% recoverable by key, driver compile ~71% I_Lim | **I_Lim** (warm manifest, menu hold, per-program key) | `pipeline.rs:672 making()`, `shader_cache.rs:42 MISSES`, `manifest.rs` |
| 6 | **Defer-lists ECL translation wait / worker contention** | upstream p99 worse, 8-core uneven 3.6→7.3 ms; our steady idle MIXED (gb1 76.7 ms vs ga1 33.0), U_Lim | **I_Lim** (translator priority HIGHEST not in PR; `auto` scores hitches) | `queue.rs execute`→`list/thin.rs wait`; `adapt.rs:23-27`; 8 workers |
| 7 | **Present / Reflex / FG pacing** | play.log FG2x median present 27.5 ms, Reflex 0.0 ms, max step 1921 ms | **I_Lim/U_Lim** | `reflex.rs:229`, `host.rs:16960/17484/2177`, `dlssfg.rs:2016` |
| 8 | **RT OMM device removal (separate from defer)** | b1709-5ommon 284 ERROR + `device removed` 0x887A0006; XEL QUEUE_NO_TIMEOUT made for a retail DEVICE_HUNG | **I_Lim** (4 defects fixed behind LARP_RT_OMM) | `omm/link.rs`, `rt.rs`; `LARP_RT_OMM=1`+DRED |
| 9 | **NVIDIA shader heap 512 MiB → 0x887A0005** | advisor warning in every test run; upstream defer 1 device removal 1 h 40 / 3080 | **I_Lim** (raise heap ≥1024 MiB) | `advisor.rs:4-19`, `nvprofile.rs:13`, `main.rs:291` |

#1-#4 are the normal-play hitch population; #5 is load-time; #6 is defer's own risk; #7-#9 pacing/RT/driver-config. Causes #1/#2/#3/#4 are **independent of defer** — on this evidence defer neither fixes nor worsens them.

### 0b. Short verdict

**The spike measurement already exists at INFO in every log**: `larp_gpu::host` prints, every 5 s, `times between presents over N frames: shortest … median … 95th percentile … 99th … longest …; change from one to the next: median … 95th … largest …` (CODE `host.rs:14868 intervals_line`, intervals taken where Present returned, sorted per window then discarded). No new instrument is needed to see spikes; only an exact `>33 ms` counter and a session-cumulative percentile are missing (sec. 6).

**Verdict on making LARP_DEFER_LISTS the default, from the stutter side: NOT YET — the idle ABABs do not demonstrate a stutter win, and the spikes that ruin normal play are not defer's to fix.**
1. The average gain is real and repeated (MEASURED f0950 −2.05 ms matched-draw, g1155 −1.7 ms with more draws ON). But the board's "smoother (sd 1.52→0.36)" is **transition-driven, not steady-state**: ga1's sd was inflated by a 7.5 s *spawn load* window. In STEADY idle (first 3 play windows dropped), g1155 **OFF** ga1/ga2 had **zero** frames >33 ms and max frame-to-frame step 9-10 ms, while **ON** gb1 had a 76.7 ms frame / 62.8 ms step (sec. 3). Defer's steady-state spike benefit is **U_Lim** (90 s idle, ~3.6k frames/arm, one 60-76 ms event each, idle-sway/scene confound).
2. The normal-play hitch population (play.log, 8 h, defer OFF, 1.03 M frames) is **124 isolated ≥100 ms single frames + 4 >1 s**, ALL with `being made = 0` → **not Larp PSO compilation**. The best-evidenced cause is **driver-side**: larpcity/larp **#3977** (EXA, upstream MEASURED on a 4090) — the NVIDIA driver pages in its own memory-mapped DXCache `.nvph` (8 GiB view, ~160 k pages/s, `driver_ms=8820`, larp translate 0 ms) at the first creation of each PSO kind. Defer moves *Larp's translation* off the title thread; it does **not** touch driver I/O, memory-pressure paging, streaming, or the title's own loops (sec. 4-5).
3. Upstream-known defer risks are untested here: p99 worse on some boxes even where the mean gains; uneven frame-to-frame on 8-core boxes (3.6→7.3 ms; the translator-priority-HIGHEST fix is NOT in the PR); tables 32/33 written outside a rewrite, unlocked; 1 device removal at 1 h 40 on a 3080. Our 4×90 s idle runs: 0 ERROR, 0 device removal, 0 dropped draws — but they cannot see any of these (hours of play, driving, menus).
4. **Pre-conditions before any default** (sec. 5-6): raise the NVIDIA shader heap (advisor.rs already warns 512 MiB → 0x887A0005); one ≥1 h play check (driving/downtown/area changes) ABAB defer with step95/p99/longest **plus driver_ms attribution** (SLOW_MAKE-style log or WPA hard-fault split) so defer is neither blamed nor credited for the driver hitches; confirm tables 32/33 (U_Lim); consider `auto` (it scores hitches, adapt.rs) or translator priority. Keep default OFF until p99/longest are shown not-worse on that check.

## 1. Sources — what each answered (brief order)

- **graphify-notes** (freeze/stall/hitch/p99 query): pointed at STALL-1, STALL-STACKS-1, FREEZE-CYCLE-1, STREAM-HITCH-1, LARP-CARD-SCOUT-1; scout leads #3512 HOST_TEXTURE_SWEEP=0 removed ~650 ms once-a-second stalls (RX 7800 XT), VICTORY_MEMORY_MAP=0 for judging (address-space walk = 220-270 ms spikes), #3838 copy-back-by-class P99 55.8→48.8 (5070 Ti). These are VIctory-side patterns; the Larp-specific causes came from the LARP-* notes + logs + #3977.
- **graphify-larp** (rc2 graph; lines re-verified in W\larp-defer-lists): located `frame.rs` (Clock/wait/stall::start), `stall.rs` (the stall watcher + Doing slots), `host.rs intervals_line/frame line/present`, `shader_cache.rs` HITS/MISSES, `pipeline.rs making()`, `pieces.rs/pager.rs/mips.rs/allocators.rs` (streaming), `reflex.rs` sleep, `list/thin/adapt.rs` (auto hitch score), `advisor.rs`+`nvprofile.rs` (NVIDIA shader heap). Answered "where is each cause in the code".
- **Logs** (%USERPROFILE%\Desktop\Larp\logs, all 60 .log): the per-run spike table (sec. 2), the defer on/off steady comparison (sec. 3), the 8 h normal-play census (sec. 4). This is the bulk of the MEASURED evidence.
- **Exa API** (key from file, search words only, results untrusted): NVIDIA "Advanced API Performance: PSOs" (create on worker threads, cache); UE shader-stutter tech blog (compile before use); MS D3D12 PSO-cache sample; xcl.info stutter guide (streaming/traversal hitch at zone borders → NVMe/DirectStorage/BypassIO); and the decisive **[larpcity/larp #3977](https://github.com/larpcity/larp/issues/3977)** (driver DXCache page-in, fetched in full). WebSearch tool returned only model knowledge (no live hits) — Exa carried the web step.
- **Existing notes read**: LARP-ECL-1 sec 0-5 (submit path, card-idle ceiling), LARP-DEFER-LISTS-1 (port, switch, upstream bugs, g1155), LARP-NIGHT-N0610 (f0950/d0750), LARP-FREEZE-1 (title range-allocator loop), LARP-STALL-1 (VIctory pieces WC-read 3 s frames), LARP-HOLD-1 (menu compile wall, drops≠pending), LARP-THREADS-1 (cores/subrender), LARP-CACHE-KEY-2 (warm manifest exe-keyed, cold re-translate), LARP-OMM-5 (RT device removal), FUN-REVIEW-1 (multi-second freezes = RAM/area-change, not average), RUN-HANG (drive-run press cap), **LARP-CACHE-KEY-1 and XEL-STUDY-1 read THEMSELVES this restart** (sec. 5b): CACHE-KEY-1 = per-program key whole-book MEASURED (MESH_LOOP misses 6,694/19,087 = −65%; translation ~16% of the cold wall recoverable by keying vs driver compile ~71% I_Lim; cold re-translate ~192 s); XEL-STUDY-1 = ranked XEL-vs-Larp card-ms table (compute queue 0.00 ms in 0 kinds U_Lim, fed-scatter card ceiling 0.18-0.21 ms MEASURED, sparse multi-min tile-mapping load stalls, `submit_cost.rs` per-submit CPU diagnostic Larp lacks, QUEUE_NO_TIMEOUT/ASYNC_GATE stability for a retail DEVICE_HUNG).
- **Profiler** logs\prof\n0700-q1.stacks.txt (raw, SAMPLED WINDOW — frame times NOT comparable) + ECL-1's symbolized interpretation: submit thread ~5 ms fed-heap copies; recording workers in record-time translation; card the limit at idle. Used for cause ranking, not for spike ms.
- **graphify-kit**: not used — nothing here changes a title-visible console rule beyond ECL call timing (defer) and menu dwell (hold), both SILENT per DEFER-LISTS-1/HOLD-1; named there.

## 2. Spike picture per run (MEASURED, all 60 logs; method + limits below)

Method: parsed every `times between presents` window + its paired `X fps, Y ms/frame` line. "play" = draws ≥ 500 (menu/picker = 11 draws). maxL/max99/max95 = max over play windows of the window's longest/p99/p95 present interval. `>33`/`>100` = count of play windows whose longest exceeds that. **lb33/ub33 = lower/upper bound on frames >33 ms** (from p99/p95/longest vs 33; exact count not logged — I_Lim, sec. 6). bootL = longest over ALL windows (boot/menu/load). W/E = WARN/ERROR line counts; stall = `stall:`/`no frame begun` lines; **real device removals = 0 in every log** (the `dr=1` my first pass flagged is the boot *advisor* warning "NVIDIA shader heap … 512 MiB … can cause 0x887A0005", not a removal). df = LARP_DEFER_LISTS (1=on, ?=off/unset), as = async-submit worker engaged, ct = CARD_TIMES lines.

| run | play win | frames | med ms | maxL | max99 | >33 | >100 | lb33 | ub33 | bootL | df | W | E | stall |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **play** (8 h, dev, FG2x RR) | 5572 | 1026797 | 27.6 | **3918** | 3918 | 2895 | 187 | 4754 | 13516 | 3918 | ? | 27 | 0 | 0 |
| **profile** (v1.2.4 CARD_TIMES) | 1271 | 246464 | 27.0 | 1688 | 190.6 | 721 | 30 | 1235 | 3188 | 1688 | ? | 6 | 0 | **1** |
| f0950-fa1 (off) | 19 | 3948 | 22.9 | 4693* | 4693* | 5 | 3 | 8 | 26 | 4693 | ? | 3 | 0 | 0 |
| f0950-fb1 (on) | 17 | 4098 | 20.5 | 121 | 50.3 | 2 | 1 | 5 | 5 | 1200 | 1 | 4 | 0 | 0 |
| f0950-fa2 (off) | 18 | 3893 | 22.4 | 1597* | 1025* | 5 | 3 | 9 | 24 | 1597 | ? | 3 | 0 | 0 |
| f0950-fb2 (on) | 18 | 4422 | 19.8 | 1199* | 67.2 | 5 | 1 | 7 | 13 | 1199 | 1 | 16 | 0 | 0 |
| g1155-ga1 (off) | 19 | 3986 | 22.4 | 7498* | 7498* | 3 | 2 | 5 | 19 | 7498 | ? | 5 | 0 | 0 |
| g1155-gb1 (on) | 18 | 4352 | 20.3 | 291 | 62.7 | 5 | 2 | 8 | 21 | 1277 | 1 | 6 | 0 | 0 |
| g1155-ga2 (off) | 18 | 4027 | 21.9 | 855* | 102.7 | 3 | 1 | 7 | 20 | 1381 | ? | 3 | 0 | 0 |
| g1155-gb2 (on) | 18 | 4266 | 20.5 | 1117* | 751.5 | 4 | 3 | 8 | 10 | 1117 | 1 | 4 | 0 | 0 |
| h1230-ha1 (defer) | 18 | 4223 | 20.3 | 1653* | 1276* | 5 | 3 | 8 | 23 | 1653 | 1 | 4 | 0 | 0 |
| h1230-hb1 (+async) | 18 | 4407 | 20.2 | 151 | 62.9 | 3 | 1 | 6 | 15 | 1120 | 1 | 4 | 0 | 0 |
| h1230-ha2 (defer) | 18 | 4335 | 20.2 | 1129* | 613* | 3 | 2 | 7 | 7 | 1129 | 1 | 4 | 0 | 0 |
| h1230-hb2 (+async) | 19 | 4567 | 20.2 | 1153* | 809* | 4 | 3 | 8 | 17 | 1153 | 1 | 21 | 0 | 0 |
| n0650-a1 (plain ref) | 24 | 5436 | 21.8 | 1361* | 74.2 | 3 | 2 | 5 | 13 | 1361 | ? | 3 | 0 | 0 |
| n0650-b1 | 24 | 5485 | 21.7 | 1326* | 116.6 | 3 | 2 | 6 | 22 | 1326 | ? | 3 | 0 | 0 |
| n0610-4plain | 24 | 5345 | 22.1 | 1370* | 98.6 | 5 | 2 | 10 | 20 | 1370 | ? | 3 | 0 | 0 |
| n0610-1base (CARD_TIMES) | 24 | 4946 | 24.1 | 1449 | 92.4 | 6 | 2 | 11 | 37 | 1449 | ? | 3 | 0 | 0 |
| n0700-q1 (SAMPLED) | 17 | 3458 | 24.3 | 102 | 46.4 | 3 | 1 | 5 | 20 | 1464 | ? | 5 | 0 | 0 |
| d0750-d1 (diagnostics) | 18 | 2577 | 34.4 | 1903 | 871.7 | 18 | 2 | 34 | 138 | 1903 | ? | 14 | 36 | 0 |
| e0710-e1 | 19 | 4004 | 23.5 | 1645 | 41.7 | 3 | 2 | 7 | 30 | 1645 | ? | 3 | 0 | 0 |
| e0710-c1 (COALESCE) | 18 | 3494 | 25.1 | 888 | 99.8 | 6 | 3 | 9 | 24 | 1729 | ? | 5 | 0 | 0 |
| m1135-ma (mesh off) | 18 | 3621 | 24.3 | 380 | 184.9 | 3 | 3 | 6 | 18 | **10940** | ? | 3 | 0 | 0 |
| m1135-mb (mesh on) | 18 | 3670 | 23.6 | 3404 | 348.6 | 5 | 2 | 8 | 30 | 3404 | ? | 3 | 0 | 0 |
| s0800-s0 (SGPR off) | 19 | 3808 | 24.6 | 1963 | 62.4 | 9 | 4 | 15 | 44 | 1963 | ? | 3 | 0 | 0 |
| s0855-s1 (SGPR on) | 19 | 3655 | 24.9 | 1740 | 957.6 | 7 | 3 | 10 | 31 | 1740 | ? | 3 | 0 | 0 |
| b1709-0warm (cold) | 30 | 5464 | 25.9 | 2140 | 2037 | 27 | 6 | 42 | 90 | 2140 | ? | 4 | 36 | 0 |
| b1709-1off | 24 | 4764 | 25.0 | 122 | 74.2 | 17 | 3 | 33 | 58 | 4568 | ? | 3 | 0 | 0 |
| b1709-2loop | 25 | 5033 | 25.0 | 1353 | 45.0 | 13 | 3 | 20 | 47 | 1353 | ? | 3 | 0 | 0 |
| b1709-4ommoff | 25 | 6015 | 22.0 | 1644 | 55.3 | 16 | 4 | 28 | 65 | 1644 | ? | 5 | 0 | 0 |
| b1709-5ommon | 9 | 1635 | 26.7 | 1441 | 112.8 | 8 | 2 | 14 | 44 | 1441 | ? | 4 | **284** | 0 |
| b1709-6native | 24 | 3056 | 40.9 | 849 | 98.5 | 24 | 4 | 47 | 167 | 1441 | ? | 3 | 0 | 0 |
| b1900-memcard (cold) | 18 | 3750 | 23.6 | 1894 | 150.5 | 8 | 3 | 13 | 42 | 1894 | ? | 3 | 0 | 0 |
| b1910-memcard | 22 | 3754 | 28.6 | 1449 | 103.3 | 19 | 2 | 33 | 87 | 1449 | ? | 22 | 0 | 0 |
| b1925-omm5off | 23 | 4572 | 26.0 | 1516 | 73.9 | 16 | 2 | 28 | 56 | 1516 | ? | 4 | 0 | 0 |
| b1925-omm5on | 22 | 3632 | 29.9 | 1637 | 121.6 | 19 | 4 | 35 | 133 | 1637 | ? | 4 | 28 | 0 |
| larp120-ab | 17 | 3229 | 25.8 | 1958 | 161.2 | 14 | 4 | 27 | 52 | 1958 | ? | 4 | 0 | 0 |
| larp120-omm | 21 | 4143 | 25.6 | 1724 | 1012 | 13 | 2 | 19 | 41 | 1724 | ? | 4 | 0 | 0 |
| larp120-pix | 13 | 2677 | 20.8 | 1526 | 1422 | 9 | 6 | 15 | 40 | 1526 | ? | 4 | 0 | 0 |
| larpomm2 | 30 | 5903 | 24.8 | 1633 | 1128 | 16 | 2 | 24 | 56 | 1633 | ? | 4 | 37 | 0 |
| larpomm3 | 30 | 5887 | 25.6 | 150 | 84.2 | 24 | 2 | 35 | 69 | 1778 | ? | 4 | 0 | 0 |
| larpomm3-off | 30 | 6001 | 24.7 | 1373 | 88.1 | 16 | 2 | 23 | 60 | 1373 | ? | 4 | 0 | 0 |
| n0410-1base | 24 | 4937 | 23.6 | 115 | 46.5 | 10 | 1 | 16 | 38 | 2785 | ? | 5 | 0 | 0 |
| n0610-2den | 24 | 4950 | 23.6 | 1423 | 94.9 | 8 | 2 | 11 | 33 | 1423 | ? | 3 | 0 | 0 |
| n0610-3shader | 24 | 5067 | 23.4 | 1475 | 87.4 | 7 | 2 | 13 | 38 | 1901 | ? | 3 | 0 | 0 |
| n0610-5plainsh | 24 | 5309 | 22.2 | 1368 | 96.6 | 7 | 2 | 12 | 25 | 1368 | ? | 3 | 0 | 0 |
| n0650-a2 | 24 | 5550 | 21.5 | 1367 | 51.8 | 3 | 2 | 5 | 21 | 1367 | ? | 3 | 0 | 0 |
| n0650-b2 | 24 | 5433 | 21.8 | 1323 | 40.9 | 3 | 2 | 5 | 14 | 1323 | ? | 3 | 0 | 0 |

No gameplay windows (picker/hang/menu-only; RUN-HANG): m1110-ma/mb, m1130-ma/mb (gave up at 4 min, building read 0 while 56k made — RUN-HANG fix 2), n0345-1base (picker stall), s0800-s1 (SGPR 19-min rebuild hang), b1709-3all/3all-r/7allsw/7allsw-r, omm. Their bootL still shows the compile wall (614-4790 ms).

`*` = the run's maxL/max99 is a **spawn/scene-transition load window** (draws jumps menu→world, n small, fps<10), NOT steady gameplay — see sec. 3. Every arm has one at first world entry; they are not a defer effect.

**Limits of this table (I_Lim/U_Lim):** 5 s windows, so a spike is localized only to ±5 s; exact per-frame >33 ms count is bounded, not counted (intervals discarded after percentiles, host.rs:14869); "play" threshold draws≥500 includes the first transition windows (sec. 3 separates them); play.log/profile.log are merged OptiScaler+tracing files (timestamps normalized, tracing block contiguous). n0700-q1 is a SAMPLED window (threads suspended ~40 ms/pass) — its frame times are not comparable (brief).

## 3. Defer ON vs OFF — transition vs steady (MEASURED, the correction)

Steady = play windows after the first 3, with fps≥10 and draws≥2000 (drops spawn/load). medSt95 = median window's frame-to-frame step p95; maxStMx = largest single step.

| arm | defer | steady win | med ms | maxL | max99 | medSt95 | maxStMx | win L>33 | lb33 |
|---|---|---|---|---|---|---|---|---|---|
| f0950-fa1 | off | 16 | 22.6 | 75.5 | 29.6 | 3.25 | 58.6 | 2 | 2 |
| f0950-fb1 | **on** | 14 | 20.5 | **27.3** | 25.0 | 2.95 | **11.8** | **0** | 0 |
| f0950-fa2 | off | 15 | 22.3 | 46.6 | 27.6 | 3.40 | 33.4 | 2 | 2 |
| f0950-fb2 | **on** | 15 | 19.7 | 79.0 | 29.4 | 2.70 | 62.3 | 2 | 2 |
| g1155-ga1 | off | 16 | 22.2 | **33.0** | 29.2 | 2.90 | **10.4** | **0** | 0 |
| g1155-gb1 | **on** | 15 | 20.2 | 76.7 | 25.6 | 2.90 | 62.8 | 2 | 2 |
| g1155-ga2 | off | 15 | 21.8 | **29.2** | 27.3 | 3.40 | **9.0** | **0** | 0 |
| g1155-gb2 | **on** | 15 | 20.4 | 37.2 | 29.2 | 3.50 | 19.1 | 1 | 1 |
| h1230-ha1 | on | 15 | 20.2 | 90.4 | 27.4 | 4.00 | 72.4 | 2 | 2 |
| h1230-hb1 | on+async | 15 | 20.2 | 42.5 | 25.6 | 3.30 | 25.4 | 1 | 1 |
| h1230-ha2 | on | 15 | 20.2 | 30.4 | 23.9 | 2.80 | 13.9 | 0 | 0 |
| h1230-hb2 | on+async | 16 | 20.1 | 38.5 | 28.9 | 2.85 | 21.1 | 1 | 1 |
| n0650-a1 (plain ref) | off | 21 | 21.8 | 30.7 | 27.8 | 3.20 | 11.0 | 0 | 0 |
| n0610-4plain (ref) | off | 21 | 22.1 | 44.5 | 33.0 | 4.40 | 25.0 | 2 | 2 |

Reading (MEASURED, labels):
- **Average**: ON faster in every pair (−1.7 to −2.6 ms), prep 5.0→4.0-4.2. Repeats f0950 on the restarted build. This is the real, repeated win.
- **Steady spikes**: MIXED, noise-level. f0950 fb1 cleaner than fa1/fa2; but g1155 **OFF ga1/ga2 had zero >33 ms frames and the smallest steps (9-10 ms)**, while ON gb1 had a 76.7 ms frame / 62.8 ms step. h1230 ha1 (defer, no async) had a 90.4 ms; +async hb1/hb2 steadier (42.5/38.5). No consistent ON<OFF spike ordering. medSt95 ≈ 2.7-4.0 ms in ALL arms (defer does not change steady frame-to-frame jitter at idle).
- **The board's "sd 1.52→0.36 smoother" is a transition artifact**: ga1's 5 s-average sd was dominated by its 7.5 s spawn window (n=4, fps 0.5) and the 4.7 s load window; the steady windows are even in both arms. The f0950 "max 23.7 vs 20.7" likewise = max of 5 s averages including transitions.
- **U_Lim**: 90 s idle, ~3.6 k steady frames/arm, one 60-90 ms event per arm — cannot resolve a defer spike effect, and idle sway/fireflies/scene drift confound. Upstream's p99-worse and 8-core unevenness need load (driving/downtown) + hours, not idle.
- Correctness observers in all 12 arms: 0 ERROR, 0 real device removal, 0 draws without a host pipeline, 0 indirect dropped (board 1238/1248/1253). Pictures normal (sheets+blink). The ON arms' fewer draws = scene/idle pose, not drops.

## 4. Normal play: play.log census + attribution (MEASURED + EXA)

play.log = our dev build (warm manifest 89,559 entries, LIST_REUSE on, KEEP_DRAWN_PIPELINES 5109), **defer OFF**, 3440x1440 DLSS-balanced + RR + **FG 2x**, sync_interval=2, FRAME_RATE=60, 12-09 01:01Z→08:58Z (~8 h, 1,046,543 frames). Median present interval 27.5 ms (36.2 fps presented; FG2x → base ~18 fps). 27 WARN (boot noise + one heap_events burst 01:43Z + queue wait-not-met 01:07Z + window recreate 08:58Z), **0 ERROR, 0 stall, 0 device removal**.

Hitch census (5572 play windows):
| threshold | windows | % | note |
|---|---|---|---|
| >33 ms | 2895 | 52.0% | near-normal: median present 27.5, so 33 is only 1.2× median |
| >50 ms | 506 | 9.1% | ~2× median |
| >100 ms | **187** | 3.4% | ≈ one per 2.5 min |
| >200 ms | 80 | 1.4% | |
| >500 ms | 27 | 0.5% | |
| >1000 ms | 4 | 0.1% | worst 3918 ms (08:53, near session end) |

- **124 of the 187 ≥100 ms spikes are ISOLATED single frames** (window p99<50, rest normal) = true hitches; 63 are whole-window slowdowns (p99≥50) = heavy scene/load.
- **ALL 187 have `being made = 0`** → not Larp PSO compilation. 185/187 have draws≥2000 and fps≥10 (mid-play, not transitions).
- Isolated ≥200 ms hitches by hour(UTC): 01:9, 02:10, 03:4, 04:3, 05:9, 06:5, 07:5, 08:4 — **even across 8 h** (~6/h), not clustering at start (not cold cache) nor growing (not a worsening leak).
- step95 median 2.5 ms, p90 4.9 ms (normal jitter small); max step 1921 ms (the big hitch).
- Context before the 8 worst spikes: **nothing** but the previous normal window + `Reflex: … 0.0 ms` sleeps. The cause is invisible at INFO (U_Lim).
- Reflex sleeps 0.0 ms (GPU-bound at FG2x), vs n0610 idle 10-13 ms — so a CPU-side stall shows as a present gap only if it starves the GPU; a 1.5 s gap with the GPU busy is either one heavy GPU frame or the CPU not submitting.

**Attribution (EXA #3977, upstream MEASURED on RTX 4090 / driver 621.14 / 32 GB; transfer to this 5080 build = U_Lim):** the multi-second isolated in-play freezes are the **NVIDIA driver faulting in its own memory-mapped DXCache** `%LOCALAPPDATA%\NVIDIA\DXCache\<hash>.nvph` (8 GiB read-write view) at the **first creation of each PSO kind** per session: ~5 GB page-ins, ~160 k pages/s, private bytes flat (file-backed, not allocations), `translate 0 ms, blob read 1 ms`, nearly all `driver_ms`. Signature `pipeline: slow creation how=from its blob kind=mesh driver_ms=8820 working_set_grew_mb=5227 page_faults=1423720`. **Bigger driver cache (Unlimited, #2512) makes it longer.** A one-time external pre-read did NOT fix it (gameplay streaming evicted it; returned ~25 min in). This matches play.log's `made=0` isolated >1 s frames (Larp's "being made" samples 0 at the 5 s report; a synchronous driver page-in inside a creation, or at first draw of a blob PSO, between reports). It is **driver-side I/O — defer lists does not touch it.** Related upstream: #1500 (1-3 s compute pipeline waits in play), #3943 (blob-backed PSO wait). FUN-REVIEW-1 (VIctory MEASURED) independently: multi-second freezes follow `host memory pressure` (1.5 GB free) on area changes + RAM paging (game 14-17 GB + cargo on 32 GB). The 100-1000 ms isolated hitches are consistent with driver page-in bursts and/or streaming/traversal (xcl guide: zone-border hitch) — **U_Lim which, without driver_ms / WPA hard-fault attribution.**

## 5. Ranked causes of hitches in normal play (code sites in W\larp-defer-lists; OPPORTUNITY / RECOVERABLE / MINIMUM / EXPERIMENT)

Ranked by spike ms × frequency in the normal-play population, then evidence strength. "Recoverable" labels are about removing the hitch, not about impossibility.

| # | cause | OPPORTUNITY (spike ms / count, source) | RECOVERABLE | MINIMUM (switch / file:line) | EXPERIMENT (one launch) |
|---|---|---|---|---|---|
| 1 | **NVIDIA driver DXCache `.nvph` page-in at first-use PSO** | 4 >1 s + 27 >500 ms isolated, play.log made=0; #3977 driver_ms 6-14 s (EXA, 4090) | **I_Lim** (driver I/O; relocatable into the menu hold / pre-fault, not H_Lim) | `pipeline/blobs.rs`+`make.rs` creation; SLOW_MAKE info line ≥250 ms with kind/driver_ms/blob ([upstream #3977](https://github.com/larpcity/larp/issues/3977) diff); menu-hold first graphics+mesh from blob then release; `PrefetchVirtualMemory`/`QueryWorkingSetEx` | ≥1 h play, driving+area changes, SLOW_MAKE driver_ms log ON + WPA Hard Faults split (pagefile vs .nvph, PR #4204 `analyze_hardfaults.py`); read `driver_ms`/`page_faults` at each >1 s gap |
| 2 | **Memory pressure / paging on area change** | FUN-REVIEW-1: 25 freezes >0.5 s, 9 >3 s, worst 13.3 s / 43 min after `host memory pressure` 1.5 GB free (VIctory MEASURED); play.log no >20 s (RAM freer) | **I_Lim** (RAM headroom; no cargo while play; DLSS performance −2.6 GB) | `tools\lock` 0 builds while EYE/play; host `memory pressure` line; shadow mirror span | 20-min play, no cargo, RAM logged, count freezes >0.5 s + the pressure line; A/B DLSS balanced vs performance |
| 3 | **Title range-allocator infinite loop (deferred destroy)** | FREEZE-1: v1.2.4 froze twice ~2 h, 20 s+ "no frame begun", thread spinning +0xad5100 (CODE+MEASURED); profile.log 1 stall 16:08Z | **I_Lim/U_Lim** (title bug; bounded-walk patchable; root cycle U_Lim) | title image +0xad5100; `apps/larp/src/hooks.rs ingame_ticking`; `LARP_STALL_S=7`+`LARP_TITLE_WATCHDOG=0`+stacks; bounded-walk patch (FREEZE-1 sec.7) | long play with stall dumper (2 samples 9 s apart) + MiniDump; name the cycle |
| 4 | **Texture streaming / traversal hitch** | play.log 100-1000 ms isolated at area changes; xcl guide zone-border hitch (EXA); ECL capture tid-49596 pieces/mips/pager | **I_Lim** (NVMe/DirectStorage/BypassIO; prefetch; async) | `pieces.rs:668 make`, `mips.rs:452`, `pager.rs`, `larp-hle/.../dstorage/store.rs:1054` | drive fast across zone borders, count hitches at borders vs steady; streaming log target ON |
| 5 | **First-time PSO/shader compile (boot/menu, NOT in-play)** | bootL 1-10.9 s every run; m1135-ma 10.9 s, b1709-0warm cold 19,533 misses translating_s 1288 (~21 min); play spikes made=0 | **I_Lim** (warm manifest, menu hold, pre-build) | `pipeline.rs:672 making()`, `shader_cache.rs:42 MISSES`, `pipeline/manifest.rs` (exe-keyed warm manifest); `LARP_CACHE_KEY_STABLE`; HOLD-1 menu hold | cold vs warm boot time-to-world; keep warm cache between exes (KEY-2) |
| 6 | **Defer-lists ECL translation wait / worker contention** | upstream p99 worse, 8-core uneven 3.6→7.3 ms; our steady idle MIXED (gb1 76.7 ms vs ga1 33.0), U_Lim | **I_Lim** (translator priority HIGHEST not in PR; `auto` scores hitches) | `queue.rs execute`→`list/thin.rs wait(true)`; `list/thin/adapt.rs:23-27` score = mean + UNEVEN·change + TAIL·(longest−mean); 8 workers (logical−2, max 8) | ≥1 h play ABAB `LARP_DEFER_LISTS=1` vs unset (and `auto`), step95/p99/longest + driver_ms; load not idle |
| 7 | **Present / Reflex / FG pacing** | play.log FG2x median present 27.5, Reflex 0.0 ms; sync_interval=2; max step 1921 ms | **I_Lim/U_Lim** | `reflex.rs:229` sleep before tick, `host.rs:16960 present`/`17484 presented`/`2177 present_ahead`, `dlssfg.rs:2016` | FG off vs on, cap 30 vs 60; read Reflex sleep + present-ahead lines |
| 8 | **RT OMM device removal (separate from defer)** | b1709-5ommon 284 ERROR + `host GPU device removed` 0x887A0006; b1925-omm5on 28 ERR (OMM-5 MEASURED) | **I_Lim** (4 defects fixed behind LARP_RT_OMM) | `omm/link.rs`, `rt.rs`; `LARP_RT_OMM=1`+`LARP_D3D12_DRED=1` | OMM on/off long run; removal_state + DRED page-fault line |
| 9 | **NVIDIA shader heap 512 MiB → 0x887A0005** | advisor warning in every test run (dr=1); upstream defer 1 device removal 1h40/3080 (cause unknown) | **I_Lim** (raise heap ≥1024 MiB) | `apps/larp/src/advisor.rs:4-19`, `nvprofile.rs:13 SHADER_HEAP_SETTING 0x001ABC0F`, `main.rs:291 shader_heap_is` | run the advisor's nv_heap_fix command (admin), then long soak; removal count |

Notes: #1-#4 are the normal-play hitch population; #5 is load-time; #6 is defer's own risk; #7-#9 are pacing/RT/driver-config. Causes #1/#2/#3/#4 are **independent of defer** — defer neither fixes nor (on this evidence) worsens them. The title's submit-thread ~5 ms fed-heap copies (ECL-1) are an *average* cost, not a spike cause (card the limit at idle; submissions ~11 ms ahead).

## 5b. What the existing research adds (read THEMSELVES; per cause)

- **LARP-CACHE-KEY-1** (per-program key, perf/larp-cache-key 28daf86; whole-book MEASURED, no game): turning MESH_LOOP on misses **6,694 of 19,087** programs (−65%) instead of all; translation thread-s 1,487 (old key) → 39.1 admitted (caveat: true saving ~970-1,448 thread-s, ~1.3-2 min wall of 660 s); admission 1.66 thread-s (~0.09 ms/lookup). The cold-load wall splits (b1709 logs): **translation ~1,280 thread-s (16%, RECOVERABLE by keying)** vs **driver creation of 19,408 new-DXIL pipelines ~5,600 thread-s (71%, ~8 min, I_Lim — the driver must compile new code; keying cannot recover it)**. Driver blobs content-addressed (blobs.rs name = hash incl. translated code) → only changed DXIL recompiles; a new exe re-translates all once (~192 s) in any mode. **Bears on #5**: the boot/menu compile wall is part recoverable (translation, `LARP_CACHE_KEY_PER_SHADER`) and part I_Lim (driver compile of genuinely new code); it is NOT the in-play hitch (play spikes made=0). The driver-compile I_Lim is the same driver-side wall #3977's page-in sits on.
- **XEL-STUDY-1** (Prime1997/xel 8a467cf, ranked by card ms on the 5080; no MEASURED port gain, all GUESS/ceiling):
  - Row 1 compute queues: Larp runs the title's 4 compute queues on a 2nd **DIRECT** queue (`queues.rs:82 COMPUTE_TYPE=DIRECT`), not ASYNC_COMPUTE; the card-time line reads **`compute queue 0.00 ms in 0 kinds` in every window of b1709-1off/b1910/b1925 (NOT timing runs)** → U_Lim whether the title sends compute work here. For SPIKES: compute-queue overlap is not a demonstrated hitch cause in these scenes; E1 step 0 (`larp_gpu::queues=debug`) settles it (#7 scheduling, not a spike source on this evidence).
  - Row 3 fed scatter: card ceiling **0.18-0.21 ms MEASURED** (copy-queue waits), likely a card LOSS; CPU GUESS −1.9 ms off the critical path while the card is 98% busy. Confirms ECL-1: fed-heap copies are an average CPU cost, not a spike cause.
  - Sec 3 sparse/tiled: XEL caps sparse windows to avoid **multi-minute tile-mapping stalls** (`uma.rs:30-40`) — load-time; DirectStorage (XEL `hle/dstorage.rs` vs Larp `larp-hle/.../dstorage.rs`) NOT compared (load time, not frame time). **Bears on #4**: tile-mapping/streaming can stall minutes at load; the in-play 100-1000 ms traversal hitches are the milder end.
  - Sec 4 stability (not ms): **`XCL_QUEUE_NO_TIMEOUT` (DISABLE_GPU_TIMEOUT on title queues) and `XCL_ASYNC_GATE` (bounded async-compute backlog while VRAM over budget)** were made by XEL for a retail title's DXGI_ERROR_DEVICE_HUNG with direct+3 async compute queues stuck on one frame; "possibly relevant to our 17:45 GPU hang in arm 5ommon, cause unknown (U_Lim)". **Bears on #8/#9 and the defer device-removal question**: a hung queue with no timeout = device removal; this is the hang/removal class, distinct from frame-time spikes, and a reason the defer 1 h 40 / 3080 removal cannot be cleared by idle runs.
  - Sec 4 diagnostics: **`submit_cost.rs` (where ExecuteCommandLists time goes, averaged over 1,024 submits) and `async_refresh.rs`** — Larp has the card side (cardzones) but **no per-submit CPU breakdown**. Added as instrument proposal sec. 6.5.
- **LARP-FREEZE-1** (#3): the ~2 h freeze is the title's own range-allocator free (+0xad5100) walking a cyclic node list with no step bound; title-main blocks on the job-group flush marker every tick; no Larp frame on the stuck stack. I_Lim/U_Lim (patchable bounded walk; root cycle U_Lim). Independent of defer.
- **LARP-STALL-1** (VIctory pieces): the 3 s frames were hashing write-combined UPLOAD memory by reading it back (~13.4 ms/MB uncached) × demoted pieces re-sent every submission; fixed by staging in cached memory + resend-only-when-asked (`VICTORY_LARP_PIECES`). VIctory-side; the mechanism class (uncached read of WC memory) is a general hitch cause, Larp-side equivalent U_Lim (not found in ck2).
- **LARP-HOLD-1** (#5): Larp makes every created pipeline at the menu (84k queued, 102,687 graphics for blobs in 43-47 s, 17 GB blobs), holds input until the queue is empty 3 s; the ~180/frame "dropped without a host pipeline" in play are builder-off/refused/not-implemented, NOT pending (0 being made). Confirms in-play drops/hitches ≠ compile wait.
- **LARP-THREADS-1** (#6): `LARP_CORES=fast` (affinity to best cores) + `LARP_SUBRENDER=8` (8 recording threads vs 5). Defer adds 8 translator workers (logical−2, max 8) on top of the title's ~11 recording + 8 subrender threads; on 32 logical at idle no contention shown (step95 equal), under load U_Lim (upstream 8-core unevenness).
- **LARP-OMM-5** (#8): RT OMM device removal 0x887A0006 = twins named before built / parts out of order / arrays freed under live tops / result slots leaked; 4 defects fixed behind `LARP_RT_OMM`. b1709-5ommon 284 ERROR. Separate from defer; test defer with OMM off (default) to isolate.
- **FUN-REVIEW-1** (#2): "the thing that ruins play is not the 30 ms average, it is the multi-second freezes" — 25 >0.5 s, 9 >3 s, worst 13.3 s / 43 min, bursts after `host memory pressure` (1.5 GB free), on area moves; half self-inflicted (cargo beside play → paging). VIctory MEASURED; the platform mechanism (RAM pressure → paging → freeze) applies to Larp when RAM is tight. play.log (8 h) had no >20 s stall → RAM was freer that session.
- **LARP-CACHE-KEY-2 / LARP-NIGHT-N0610 / LARP-DEFER-LISTS-1 / LARP-ECL-1 / RUN-HANG**: as cited in sec. 1-4 (warm manifest exe-keyed; f0950/d0750; the port + upstream bugs + g1155; submit path + card-idle ceiling; drive-run press cap).

## 6. Cheap stutter instrumentation for a longer play session (objective c)

Already present, use as-is (no code):
- **`times between presents … p95/p99/longest … change … step95/largest`** (host.rs:14868, INFO, every 5 s) — the per-window spike + uneven-motion measure. Grep it; pair with the fps line for draws/made/prep. This is what sec. 2-4 used.
- **`stall:` watcher** (stall.rs:270 start, :359 say, `LARP_STALL_S` default 20 s, 0=off): at 20 s without a new frame prints every non-idle thread slot (Doing: PipelineMake/PipelineWait/CardWait/LineWait/ReadingWait/ChangeWait/GuardsLock/JournalLock/Handler/WideWait) + lock state + held queues, to `stalls.log` in LARP_DATA_DIR and the log; at 3× it dumps all stacks. **Lower `LARP_STALL_S=3..7`** to catch the 2-5 s freezes (FREEZE-1/FREEZE-CYCLE-1) with the wait census; pair with `LARP_TITLE_WATCHDOG=0` + `LARP_STACKS_AT_KILL=1` (series-x-stacks.cmd) to keep the process alive for a dump.
- **`dropped per frame: N without a host pipeline (M being made)`** (fps line) — M>0 = compile wall; N with M=0 = builder-off/refused, not compile (HOLD-1).
- **Reflex line** (reflex.rs, host.rs:15219): sleeps before tick, avg/longest — CPU slack vs GPU-bound.
- **`host memory pressure`** + shadow memory line (host.rs:15221): RAM headroom at freezes (FUN-REVIEW-1).
- **CARD_TIMES** (`LARP_CARD_TIMES=1`) cardzones per-program ms + longest stretch — but costs ~2 ms/frame and serializes submissions (NIGHT-N0610), so NOT for a play-soak stutter verdict; use for attribution only.

Missing, cheap to add (proposals, behind a switch / diagnostics; I_Lim of current logging):
1. **Exact `>33 ms` (and `>50/>100`) frame counter per window + session-cumulative**, appended to the existing intervals line. The intervals Vec is already collected (host.rs:14869) and sorted; count over threshold before clearing, and keep a running session histogram. Turns the lb33/ub33 bounds into exact counts and gives a true session p99/p99.9. ~10 lines, no new hot-path work (one pass over the window's times).
2. **SLOW_MAKE driver_ms attribution** ([upstream #3977](https://github.com/larpcity/larp/issues/3977) diff): one INFO line per PSO creation ≥250 ms with kind/key/how-made/total ms/driver_ms/blob-read ms/thread/title-waiting. This is the single highest-value addition — it separates driver page-in (#1) from Larp translation (#5/#6) at each spike. Pair with WPA Hard Faults CSV split (PR #4204) for pagefile vs .nvph.
3. **A per-spike context tag**: when a window's longest > 100 ms, print the nearest preceding streaming/pieces/pressure/queue event (the sec. 4 context was empty at INFO). A debug-level "last event before the gap" line would attribute #1/#2/#4 without a profiler.
4. **Session-cumulative percentile line at exit** (runinfo): p50/p95/p99/p99.9/max of present intervals + count>33/50/100 over the whole run, so a 1 h soak yields one verdict line instead of 720 windows.
5. **Per-submit CPU breakdown** (XEL-STUDY-1 sec. 4 `submit_cost.rs`, averaged over 1,024 submits; `async_refresh.rs` counts before moving work off the submit): Larp has the card side (cardzones) but no per-submit CPU split of ECL / prepare / send / wait. Adding it (diagnostics-gated) attributes the CPU side of a spike — defer ECL translation wait (#6) vs fed-heap copy recording vs driver — without a profiler. GUESS cost; the zones already exist (submitzones/framewaits), this is a per-submit aggregate line.

For the defer play-check specifically: `LARP_DEFER_LISTS=1` vs unset (launch env, latched), `LARP_STALL_S=5`, SLOW_MAKE ON, RAM logged, no cargo (lock 0 builds while play), ≥1 h driving/downtown/area changes/menu. Read: step95/p99/longest ABAB, count>100, driver_ms at each big gap, 0 device removal, 0 ERROR, tables 32/33 (U_Lim), 30-frame picture check (CLAUDE.md first rule) before any verdict.

## 7. Limits / blocked parts (kept in scope, labelled)

- **Exact per-frame >33 ms count**: I_Lim of current logging (percentiles only; intervals discarded host.rs:14869). Bounds lb33/ub33 given per run; counter proposed (sec. 6.1). NOT a substitute delivery — the bound is the honest current answer.
- **Attribution of play.log's isolated hitches** to #3977 driver page-in vs streaming vs present: **U_Lim** — this dev build lacks SLOW_MAKE driver_ms, no WPA capture, no per-frame dump; made=0 at the 5 s report does not by itself prove the mechanism. #3977 is upstream MEASURED on a 4090; transfer to this 5080 build is GUESS until the driver_ms log runs.
- **Defer steady-state spike effect**: **U_Lim** — 90 s idle, ~3.6 k frames/arm, mixed/noise (sec. 3). Needs the ≥1 h load play-check. The average win is MEASURED and repeated; the stutter win is NOT demonstrated.
- **Tables 32/33 unlocked writes** (defer, upstream-known): **U_Lim** whether this title does it at the waterfront/downtown; not observed in 4×90 s. Named in DEFER-LISTS-1 sec. 2 point 6.
- **Defer device removal at 1 h 40** (upstream 3080): not reproduced here (0 in 4×90 s); **U_Lim** cause (shader heap #9? tables 32/33? worker ordering?). Cannot be cleared by idle runs.
- **No game launch / no cargo** (brief): every EXPERIMENT above is a proposal for MAX, not run. No worktree owned, no branch handed back (research-only task); deliverable = this note + one WORKBOARD line.
- graphify-kit not used (no title-visible rule change beyond ECL timing/menu dwell, SILENT per DEFER-LISTS-1/HOLD-1); WebSearch returned no live hits (Exa carried the web step). Said per source.