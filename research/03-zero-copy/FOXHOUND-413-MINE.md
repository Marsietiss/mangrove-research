# [FOXHOUND #413](https://github.com/readmet3xt-lab/foxhound/issues/413) mine (2026-12-02): MIT-0 measured stack, same RTX 5080

Source: FOXHOUND-413.md (readmet3xt-lab/foxhound#413, procotos-art). **MIT-0 / public domain — open
reuse, copy/adapt/integrate with or without attribution.** Measured Ryzen 7 5700X + RTX 5080 16GB
(ReBAR ON, 1440p DLSS Q, warm, 3-4k draws): +48-59% FPS, frame 76.3->47.8-51.5ms, refreshes -53-59%,
ww_ask -59-68%, VAD spikes 23/40->0/41, worst hitch 156-358->62.7-73.1ms, 0 visual regressions,
139/139 tests. Base e1251c31 (NVIDIA D3D12.X branch). Patches 05/06 are hardening FROM OUR REVIEWS.

## Have vs missing (our exp2 tree)
HAVE: DESC_MIRROR_CAP, D3D12_BACKGROUND, WIDE_FILLS, COPY_BESIDE, STORE_BESIDE.
MISSING (the big wins): GUARD_SHARDED(01), STEPS_FAST/LISTED_TWINS(02), LOW_L0_DMA(03), SOFT_BATCH(04),
PRELUDE_SHARED_ALLOC(07), SOFT_FAST(08), LOCK_TRIM(09), ASK_FLUSH(10), PROCESS_MEMORY, WC_BAR.

## Map to our lanes
- FREEZES (0.4.6 blocker): 01 GUARD_SHARDED (64-stripe VP_STRIPE outside global GUARDS lock,
  refreshes -41.6%, ww_ask -45.5%) + 09 LOCK_TRIM (PROTECTED||ARMING fast-path + 64 RETIRED shards,
  sub_lock -50%, max_fms -53%) + PROCESS_MEMORY=0 (kill 5s VirtualQuery VAD storms) +
  D3D12_BACKGROUND=0 (8-core law). This is the per-section lock sharding the persistent-views agent
  recommended; VAD spikes -> 0. BEYOND SECTION_MB=2.
- COPY-UP: 10 ASK_FLUSH (single ask_more per flush, +12% FPS, max_fms -74%) + 04 SOFT_BATCH +
  08 SOFT_FAST (batched Fill, 1 QPC vs 20k) + 02 STEPS_FAST (O(log N) ranges). ww_ask -60%.
- ZERO-COPY: 03 LOW_L0_DMA (MEM_PRIVATE|MEM_WRITE_WATCH + OpenExistingHeapFromAddress1 L0->L1 DMA,
  card 2.8->0.9ms 3.1x) + WC_BAR=3 (smart ReBAR: !allow_uav WC buffers into GPU_UPLOAD heap,
  card 6.6->0.8ms). Validates our D4 GPU_UPLOAD idea.
- RECONCILE beside2: their COPY_BESIDE+STORE_BESIDE = -13.9ms, VAD spikes 0; OUR both-on = 21s stall.
  Our beside impl has a bug theirs lacks (their 05/06 hardening = our review fixes). Investigate our
  stall vs their working path BEFORE shipping beside.

## Port order (behind switches, off=byte-identical, review + must-fail, MIT-0 adapt gists)
1. Freeze/VAD stack: 01 + 09 + PROCESS_MEMORY=0 (+ D3D12_BACKGROUND=0 already have, set 0 on 8-core).
2. Copy-up: 10 + 08 + 02.
3. Zero-copy: 03 + WC_BAR=3.
Gists (sanitized, base e1251c31): 01=1dd2cdb5..., 09=ad6d247c..., 10=4997d1c7..., 03=7d6e170d...,
02=59f4eb09..., 08=2ce36563..., 07=f843222e..., 04=83008639.... Fetch + adapt + test, do not blind-merge.

## Caution
Their rig 8C/16T 5700X; ours 9950X3D 16C — the 8-core background-thread law may differ (verify per-flag
A/B on OUR rig). ReBAR ON both. Numbers are theirs [T]; re-measure here. MIT-0 so no credit needed,
but keep our switch-gating + review + must-fail discipline.
