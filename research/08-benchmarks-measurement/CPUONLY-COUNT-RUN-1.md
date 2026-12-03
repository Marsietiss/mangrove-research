# CPUONLY-COUNT-RUN-1: what the 0x500000000 refresh copies (performance track, count only)

Run 20261203-001312 (shop, 190231 set level 0 + COPY_CENSUS + CPUONLY_COUNT, 2 x 45 s, ran to the end), exe
max/cpuonly-count cbfbd7d06 (92E5D90A). Line gate PASS, no leftover game. Frame 47.5 / 47.3 ms (matched draws) vs
44.1 in LADDER-LAUNCH-2 and 43-43.6 in PERF-LAUNCH-1: the count's own compare+snapshot is ~4.6-6.7 ms/frame per
site, so this launch's frame ms is NOT a baseline. Medians over the last 60 one-second lines, MEASURED unless noted.

## Site 0x500000000 (+16 GB, memclass cpu-only)
- Copied 21.0 MB/frame (17.6-23.0), 14.8 ms THREAD; flush wall all sites 12.6 ms, site share 12.1 ms (DERIVED:
  wall x thread share; upper-bound reading, not a measured wall). Census check diff 0.00 MB (all 60 lines).
- Bucket: ALL GUARDED (watched 0, NOT_WATCHED 0). Range 585 MB merged per frame; copied = 'watch-written at 64 KiB
  page' 20.6 MB cut to 4 KiB parts (the cut removes ~nothing); partial edge pages 0.1 MB; never-taken 0.
- CHANGED, sampled (1/16 of 4 KiB pages, baseline = previous refresh): 13 of 8,403 compared pages per frame (0.15 %),
  64-byte chunks 289 of 537,792 (0.05 %). Our own writes into it 0.
  => ~99.8 % of the ~21 MB copied per frame is byte-identical to the previous refresh, IN THE SAMPLE.
  Sample caveats: it compares ~0.3 % of the covered pages; 'snapshot full' and 'over frame budget' pages are
  UNKNOWN (not counted as unchanged); the snapshot keeps its first 4,096 pages, which may favour stable pages.
- Who asks: srv-table binds, ~4,900 calls/frame (queued ~4,160 steps, 8,977 MB asked before dedupe). The site is
  refreshed by SRV descriptor-table binds (GUESS: descriptor heap / table memory of the title).
- GUARD FAULTS in the site: 0.0/frame, yet the guarded path reports 20.6 MB 'written' per frame. OPEN (U_Lim): either
  the written signal does not come from faults (re-arm / taken state) or the fault count is not wired for this path.
- GPU bits: UNKNOWN (records fed by XMemVirtualAlloc only).

## Other sites (for comparison)
- 0xf630000 +27 MB gpu-ro (the ring this launch): watched, 11.2 MB copied, 8 % of sampled pages changed. CHECK
  FAILS: census refresh 1.71 MB vs count 11.2 MB (diff +9.48 MB): the count over-attributes on this site (P1 to fix
  before using its numbers).
- 0x948a00000 +1277 MB wc: watched, 5.1 MB copied, 3 % pages changed (2 % title-only, rest our landings).
- 0x18f8900000 +1790 MB wc: guarded, 2.5 MB copied, 0.1 % pages changed.

## What it means (performance track; GUESS where marked)
- The biggest copy cost is not data the title changes: ~21 MB/frame is re-copied because the guarded path marks
  whole 64 KiB pages written although ~0.15 % of sampled pages changed.
- Compare-on-copy (candidate c) would still READ the 21 MB (and the shadow): GUESS small saving. The real prize is
  not marking the pages written in the first place: find WHY the guarded path calls 20.6 MB written with 0 faults
  (first question), then whether srv-table binds re-ask memory nobody wrote.
- Gate for any fix (refute B): unchanged share x site wall >= 3 ms, then a paired A/B on frame ms; plus the
  correctness check against LD-A1 / CP-A25 / WT-A19 (two tracks: a perf change is not accepted because it still runs).
- Cross-lane: the site is driven by SRV descriptor-table binds = the other MAX's descriptor-table lever and master
  plan step 2 (the descriptor heap's guard). Shared on the board.
