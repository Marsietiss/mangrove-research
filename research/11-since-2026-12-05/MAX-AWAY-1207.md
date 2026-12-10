# While you were at the store (12-07, from 15:46): runs, recordings, MAX's eye

Newest first inside each section. "MAX's eye" = my judgement from the recording and stills, not yours; yours wins.
Kept recordings are in `W\recordings\` (never deleted).

## Recordings to watch

| run | file | what it shows | what to look for | MAX's eye |
|---|---|---|---|---|
| 20261207-165103 | `recordings\20261207-165103-mangrove-series-x-play.mkv` | Play-reflect63 (STRETCH_BACK=1, UNIFIED_BACK=0, WC_NO_BACK=1), reference spot | stretch, tree + RT flicker | stretch line clean (unaccounted 0, STALE 0, waits 0); YOUR eye 16:52: RT flicker 'same as the tree flickers' -> test Play-reflect62-notwin.cmd (HEAP_TWIN=0) |
| 20261207-164732 | `recordings\20261207-164732-mangrove-series-x-play.mkv` (145 s) | Play-reflect62 (STRETCH_BACK=1 + UNIFIED_BACK=1), reference spot | stretched triangles, blink | stretch fix PASSES every stop rule (3/3 detours, STALE 0, waits 0.000 ms); stills 30/60/90 s clean; the flicker you saw = the heap twin lead above |
| 20261207-163821 | `recordings\20261207-163821-mangrove-series-x-play.mkv` | narrow_barriers phases legacy/sync/groups/place (stopped by you) | any missing / garbled geometry under groups / place | not reviewed yet (no correctness observer for groups/all) |
| 20261207-161653 | `recordings\20261207-161653-mangrove-series-x-play.mkv` (406 s) | street spot (-560,60), occlusion queries off / real / off after 90 s warm-up | real phase = recording ~228-290 s; buildings, lamps, parked cars, trees must stay; any pop | clean: nothing missing with real (stills: scratchpad occl2\real-vs-off.png); only traffic and pedestrians differ |
| 20261207-161150 | `recordings\20261207-161150-mangrove-series-x-play.mkv` | shop pose, ASK_SPLIT=1024, add_last_key 0 / 1 | tree flicker (the one you saw), any blink | not yet reviewed frame by frame |
| 20261207-155432 | `recordings\20261207-155432-mangrove-series-x-play.mkv` | street spot, occlusion A/B/A, scene still streaming in (invalid as perf) | streaming pop-in, not occlusion | not reviewed (perf invalid) |
| 20261207-154835 | `recordings\20261207-154835-mangrove-series-x-play.mkv` | shop pose, occlusion off / real / off | geometry hidden wrongly with real | clean (stills checked at the time) |

## Results (perf; exe 84fefc132 unless said)

- MY MISTAKE, corrected: from 15:47 my perf arms carried `VICTORY_TWIN_SYNC_EXACT=count` (the tree-flicker counter). ASK-STAGE-1 measured that it makes the heap twin sync 15-37 ms instead of 4-5 and the submitting thread waits for it (the 'ask' stage: 21.6 ms at the shop, 31-32 ms on the street). So the ABSOLUTE ms of batch 1/2 (44.6 shop, ~58 street) measure the counter, not the stack. Relative A/B/A inside one launch still stands. take84 verdict corrected to invalid.
- Occlusion (OCCLUSION-1, `occlusion_queries=real`): works (17-40 queries a frame resolved, fallback 0, unaccounted 0) but NO GAIN at two spots: shop -1.4 % draws, same ms; street 58.27 vs 58.04 ms at 8,730 draws. Stays off (contract SILENT; no default change without your sign-off anyway).
- ASK_SPLIT=1024: no gain (0-2 % of bytes skipped).
- Profiler commit bug (your P0): fixed and tested (`tools\prof.py build --commit` builds exactly that commit, refuses otherwise).

## Agents (hand-backs)
- STRETCH-FIX-1 -> STRETCH-REVIEW-2: the stretch fix holds (P1-A..D fixed at the real sites; 6 P2). Play-reflect62/63 run after the next train.
- NATIVE-OPT-2: guard stage (`VICTORY_XLATE_FAST=mul,guard`) built and differential-tested (4,615 of 59,513 selects removed, 33 hot programs identical lane by lane); expected <= ~0.05 ms (GUESS). Proposed exclusions (tbuffer stage I_Lim, cndmask stage U_Lim) are awaiting YOUR call; both stay in scope.
- ASK-STAGE-1: found the counter cost above.
- Running: TWIN-EXACT-3 (the tree flicker fix, told: must cost <= ~1 ms), NARROW-BARRIERS-1.

## Next (in order)
1. Agent tests that my gate blocked, then ONE train (stretch-fix + native-opt2 + hand-backs).
2. One batch on the new exe, recorder on the eye arms: stack without the counter (unset / count / 0 live in one launch), take, ASK_FINE=1, second spot eye run, Play-reflect62 then 63, guard arm.
