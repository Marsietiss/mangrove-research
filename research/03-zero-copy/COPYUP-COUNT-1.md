# COPYUP-COUNT-1: the two copy-up counters (walked vs asked; dirty 4 KiB share)

MAX-agent, 2026-12-02. Count only: `VICTORY_COPYUP_COUNT=1` (launch only, default off = one
cached load per site). Branch `max/copyup-count2` off `exp/exp2-patches` e9129ed77, worktree
`W/build-copyup-count`. No public push. Community ideas only (the ~31 % 4 KiB share and the
1.1 ms/GiB `GetWriteWatch` micro are a sibling's numbers, not ours; nothing here is copied).

Sources used, as the brief names them: graphify-code (src-current: `watch.rs` `ASKS`, `ask_ahead`,
`ask_run`, `ask_rest`, `kernel_written`; `shadow.rs` `copy_stale`, `stale_runs`, `by_parts`,
`take_all`), graphify-notes (GAP / copy-up notes), CODEBASE_MAP / VICTORY_FLAGS (read), the
WORKBOARD tail and the copy-up lines (11:3x-13:0x CRIT-OTHER; 00:5x D1 split; line 1790's older
walked figures), and one current run log (`rel045-dev2-check/s5-g/...20261202-010855`: 2,192 MB
walked a frame, 1,114 MB asked before joining, 4.57 ms asking; slot 1 alone 1,847 MB walked for
10.6 MB named). Kit: nothing new (host-side, CP-A25 kept; the kit is silent on copy-up
granularity, LD-A1 one copy). Exa: not used - no host/driver claim here needed one.

## What is counted (and where)

### (a) walked vs asked - `watch.rs` `kernel_written_tight`
Every successful kernel asking adds: the 64 KiB pages its span walked (the same bytes `ASKS[1]`
counts), the pages in the union of the ranges it really needs (before `AHEAD_GAP`, 8 MiB, is
bridged; `ask_run` passes `copyupcount::merged_pages(pieces)`, `ask_rest` and the single-range
`writes` asks pass their own range), and the 4 KiB addresses the kernel found written (`count`).
Line, once per frame line: walked KiB, asked KiB, ratio, gap bridged KiB and its % of walked, the
askings where a gap was bridged, found-written KiB.

### (b) dirty 4 KiB share - `shadow.rs` `copy_stale` -> `copyup_blocks`
For every 64 KiB block a refresh takes again (`again_at`: taken before and written since) the
count reads title memory once more into thread-local scratch and compares it with the CPU side,
4 KiB part by 4 KiB part. Reported: blocks, parts differing of 16 (the share), how many blocks the
guards answered whole (`WHOLE`, no 4 KiB detail), the kernel masks' own part count, bytes at
64 KiB granularity (`blocks x 64 KiB`) beside 4 KiB (`parts x 4 KiB`), bytes of first fills (no
4 KiB choice) and bytes the takes really sent. The take itself is unchanged (`by_parts` still cuts
kernel-answered runs to their parts).

Off: `on()` is one cached load; no read, no counter, byte-identical path. Diagnostics builds only
(`--features diagnostics`), as the ask counters are.

## Must-fail controls
- `copyupcount::tests::a_planted_dirty_4k_reads_one_of_sixteen`: one changed 4 KiB part in a
  64 KiB block -> 1 of 16, and `assert_ne!(.., 16)`. With `dirty_parts` made block-level (16 when
  any byte differs) it fails; shown below.
- `watch::tests::a_clean_walk_finds_nothing_and_one_dirty_4k_is_one_of_sixteen`: a real
  write-watched 64 KiB block, a clean asking -> no pages found (the "clean walk reads asked/dirty
  0" control), then one byte in the sixth 4 KiB part -> exactly `1 << 5`, one of sixteen.
- `copyupcount::tests::a_clean_walk_reads_no_dirty_kib`: walked 256 KiB, dirty 0 (a counter that
  took walked for dirty would read 256).
- `a_bridged_gap_is_walked_not_asked`: ranges (0,1) and (3,4) -> union 2 pages, span 4.

Failing-before, shown (then restored, green): with `dirty_parts` made block-level (16 if any
byte differs) `a_planted_dirty_4k_reads_one_of_sixteen` FAILED (assertion left == right);
with the watch's parts made `WHOLE` `a_clean_walk_finds_nothing_and_one_dirty_4k_is_one_of_sixteen`
FAILED ("one of sixteen parts, not the whole block"). After restoring: 6/6 and 1/1 passed.

## Results

### Shop front, 256 lists, WC_NO_BACK=2, UNIFIED_BACK=0 (run 20261202-020605, exe 36c268d6;
  recorded, marked keep)
194 frame lines, medians:

| (a) asked vs walked, per frame | value |
|---|---|
| walked | 1,808,189 KiB (1.72 GiB) |
| asked (union of the ranges, before the 8 MiB bridge) | 1,470,233 KiB (1.40 GiB) |
| ratio walked/asked | 1.23 |
| gap bridged | 339,394 KiB (19.0 % of walked) |
| askings with a gap bridged | 73 of 492 (14.8 %) |
| 4 KiB the kernel found written | 9,737 KiB |

| (b) 4 KiB share, per frame | value |
|---|---|
| 64 KiB blocks taken again | 1,293 (707 a frame reported whole: 54.7 %) |
| parts dirty, of 16 | 2.39 (15.0 %) |
| kernel masks' own parts | 3.60 of 16 |
| upload at 64 KiB granularity (blocks x 64 KiB) | 82,762 KiB |
| upload at 4 KiB granularity (parts x 4 KiB) | 12,360 KiB |
| first fill (no 4 KiB choice) | 91 KiB |
| taken now (the runs' bytes) | 45,661 KiB |

An earlier shop run with the same exe logic (20261202-012548, pre-label-fix) read walked
1,789,937 KiB / asked 1,436,230 KiB (ratio 1.25, gap 20.0 %, 75 of 491 joined), parts 2.24
of 16 (14.0 %), taken 43,990 KiB - the same shape within a few %. Its whole-block share was
99.8 % against this run's 54.7 % (loading/cache state changes how much the guards answer vs
the kernel, whose parts `by_parts` already cuts), so read the whole share as scene-dependent;
the dirty share and the sent bytes are stable.

The blocks x 64 KiB figure overstates the rounding lever (many re-taken pages are only
partly inside a refresh range, so the run sends a slice); the real today-to-4KiB ratio is
45,661 / 12,360 = 3.7x, and if only the differing parts inside the sent slices go up, ~7x.

Asking cost in the same run: 3.0 ms a frame on the submitting thread for 1.75 GiB walked
(about 1.7 us a MB, matching the census's per-allocation 1.73 us a MB). So the 345 MiB of
gap is about 0.6 ms of that 3.0 ms; a tighter gap also adds kernel calls (75 joined askings
a frame, at about 6 us a call average = 0.5-1.8 ms more), so lowering AHEAD_GAP alone is
NOT a clear win at this config - the ratio is 1.25, not >>1.

The 4 KiB lever is the bigger one: 42-46 MB a frame is sent for re-taken blocks of which
14-15 % of parts differ; at ~0.22 ms/MB of staging (census 8.43 ms for 39 MB) that is
~9-10 ms of thread time, so sending only the differing parts could save ~6-7 ms of thread
time (frame gain smaller - helpers carry most of it; the submitting thread waits ~4 ms a
frame on copy jobs). The cost is knowing the 4 KiB: the guards give WHOLE, so a compare
against the CPU side (like this count's own read, but leaner) or a finer guard is needed;
the count's read+compare of those blocks is the ceiling on that cost.

### Heavy, 256 lists, WC_NO_BACK=2, UNIFIED_BACK=0 (run 20261202-020048, exe 36c268d6;
  recorded, marked keep)
195 frame lines, medians:

| (a) asked vs walked, per frame | value |
|---|---|
| walked | 1,809,046 KiB (1.73 GiB) |
| asked | 1,451,212 KiB (1.38 GiB) |
| ratio | 1.25 |
| gap bridged | 356,956 KiB (20.0 %) |
| askings with a gap bridged | 76 of 504 (15.1 %) |
| 4 KiB the kernel found written | 8,902 KiB |

| (b) 4 KiB share, per frame | value |
|---|---|
| 64 KiB blocks taken again | 1,211 (653 a frame reported whole: 54 %) |
| parts dirty, of 16 | 2.48 (16.0 %) |
| kernel masks' own parts | 3.57 of 16 (the kernel over-reports: a page written with the same bytes still flagged) |
| upload at 64 KiB | 77,531 KiB |
| upload at 4 KiB | 12,117 KiB |
| first fill | 145 KiB |
| taken now | 42,362 KiB |

Heavy confirms the shop shape: the same 1.25 walked/asked ratio and 20 % gap (the join is
the same 8 MiB bridge), the true dirty share 16 % (2.48 parts of 16), and the same ~42 MB
a frame sent for re-taken blocks. The whole-block share is lower here (54 % vs 99.8 %) -
the heavy spot's kernel-answered blocks are already cut to their parts by `by_parts`
(kmask 3.57 parts, and the take sends them that way), so the 4 KiB lever on the whole half
is ~3-7x on that half, ~4x overall.

### Prize sizing, both spots

- **Gap bridge (lower `AHEAD_GAP`)**: walked/asked = 1.25 at both spots; 345-357 MiB of
  every 1.73-1.75 GiB walked is gap pages, 20 % of the asking. At the run's own ~1.7 us a
  MB, that is **~0.6 ms a frame of the 3.0 ms asking**. But a tighter gap turns each joined
  asking into more kernel calls (75 of 491 askings a frame joined; ~6 us a call on average),
  which can cost 0.5-1.8 ms: **not a clear win; at most a ~0.5 ms lever and plausibly
  negative.** Do not build it without counting the call count a tighter gap actually makes.
- **4 KiB upload**: 42-44 MB a frame is sent for re-taken blocks of which 14-16 % of 4 KiB
  parts differ; the 4 KiB send of the same blocks is 11-12 MB (3.5-4x less), and of the same
  sent slices about 6 MB (7x less). At ~0.22 ms/MB of staging that is **~6-8 ms of thread
  time saved** (frame gain smaller: helpers carry most of it and the submitting thread waits
  ~4 ms a frame on copy jobs). The cost is knowing the 4 KiB: the guards report WHOLE, so a
  compare against the CPU side (this count's own read is its ceiling, ~2-4 ms for the blocks)
  or a finer guard is needed. **This is the bigger of the two levers and worth a design
  stage; C2's direction holds, at a lower share than the sibling's 31 %, so a bigger cut.**