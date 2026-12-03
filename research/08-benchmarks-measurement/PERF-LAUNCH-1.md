# PERF-LAUNCH-1: copy census + settle count + pace count, shop (performance track)

Run 20261202-230323 (shop -2029.14,-5326.99,5.98 noon, 256 lists), exe max/perf-launch 72741de73 (sha256 d0709227...),
190231 switch set (UB=0, L0, GPU_RO_LEAVES, L0_RING_COUNT, PACE_COUNT, GATE_FRAMES=2) + COPY_CENSUS=1 + SETTLE_COUNT=1, level 0,
3 x 40 s identical phases. Line gate PASS (all 4 lines present). Zero-copy OPEN (3.8 MB, ~120 runs/frame). No leftover game.
All figures MEASURED, medians over the last 200 one-second lines unless noted.

## Frame
- 43.0 / 43.6 / 43.2 ms (matched draws 43.6 / 43.5 / 42.6); phase-to-phase noise floor ~0.4 ms; run drift FLAGGED (draws 5.7 %).
- vs 190231 (same set, no census/settle): ~40.5 ms. Difference ~2.5 ms is inside launch-to-launch variance (~3 ms):
  COUNT OVERHEAD = UNKNOWN. Census makes ~15,200 calls/frame (GUESS 0.3-0.5 us each = 5-8 ms thread time).

## Settle wait (UB=0)
- ~0.96 waits/frame, 7.0 ms (p90 8.4), ALL 'title wrote' with only U6 pieces (writer still in the air); replan-again ~0.
- What is waited for: ~2.7 pieces, 4.0 KB/frame. Split: card 6.7 ms (the writer flight's GPU work) + landing 0.3 ms.
- => design options (a') (landed pieces) and (b) (third plan) have NOTHING to act on here. The wait is 4 KB that need a GPU
  result still being computed.
- Critical path: UNKNOWN (title hooks saw 0 waits; fences/frame origin not hooked). Queue ~20 lists at start and end of
  each wait, never grew: the submitting thread runs ~20 lists behind the title, so this wait may not hold the title.

## Copy census (check vs frame line: diff 0.00 MB copies, 0.00 MB copy-back = full coverage)
- Copies 48.3 MB/frame, 23.7 ms SUMMED THREAD time (not wall); refresh = 40.9 MB / 23.4 ms of it.
- ONE SITE DOMINATES: reservation 0x500000000 (+16 GB), class cpu-only: 21.7 MB, 16.3 ms thread, ~220 steps/frame
  (~100 KB each) = ~69 % of copy thread time; top site in 180 of 200 lines.
- Fills: ~14,000 tiny fills/frame (7.3 MB), outside any reservation, time inside the batch (0 ms here).
- Copy-back: 1.0 MB put back of 14.0 MB scanned, ~5.4 ms (ESTIMATE: frame ms shared by scanned bytes): 93 % of the
  scan finds nothing; top 0x121c0000 (+100 MB, noncoherent) 7.9 MB scanned for 0.29 MB put back (~2.9 ms est).

## Pace (zero-copy open, first time with the filter fixed)
- Run-ahead depth at the origin 1.00 (most 2), early tokens 0, early presents 0, unmatched 0; P = 3.
- L0 runs laid out ~119/frame; in flight when a token for frame >= F+P was out: 0 (sum 0 over 200 s).
- Ladder reading: for the frame-token signal only, 0 POTENTIAL at the shop; fences not counted; relevance not established.
  Not a correctness verdict (that is the ladder launch).

## Leads (performance track; each needs its own measured A/B and a contract check)
1. 0x500000000 cpu-only: why do we refresh 21.7 MB/frame of memory classed CPU-only? Either the class is wrong (the card
   reads it) or the copy is unneeded. Biggest single copy cost. First: who reads it (read census / memclass) - count only.
2. Copy-back scan: 14 MB scanned for 1 MB put back (~5 ms est): skip scanning ranges the card cannot have written.
3. Settle wait: 4 KB waiting ~7 ms on a GPU result. If it holds the title (unknown), order the read on the GPU instead of
   the CPU (design option (c), parked for deadlock risk) - only after the critical path is shown.
