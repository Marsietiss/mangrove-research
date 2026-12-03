# Zero-copy status handoff (2026-12-02, MAX)

## Ready deliverable (verified)
- `Play-zerocopy-ready.cmd` + `my-settings-zerocopy-ready.txt` in rel045-dev2-check/substrate/play-coolfox
  (user my-settings untouched): unified_back=1, EPOCH_CLASS=1 (mutable -> epoch-frozen snapshot),
  LOW_L0_DMA=1 (live only provably-immutable), LOW_PRIVATE_WATCH=1, ASK_FLUSH=1, WC_BAR=3, fox stack, 256 lists.
- Verified run 095849: road CLEAN, 22.5 fps / 44.5 ms @10518 draws = 4.23 us/draw vs UB=0 baseline
  20.3 fps / 49 ms @9150 = 5.36 us/draw; copy-back 7.7 -> 3.0 ms.
- Exe backup: victory-ready-backup.exe in the rig.

## Contracts / rules
- docs/contracts/zero-copy.md (branch rtx5080/substrate-wire): PB-1..22, each labelled + must-fail.
- HARD rule (CLAUDE.md): classify H_Lim / I_Lim / U_Lim; never declare impossibility.
  PB-13 GPU-DMA-blind = H_Lim. PB-18 wrong-epoch live read = I_Lim + U_Lim (NOT H_Lim).
  S2 prompt-capture and S6 COW-rename parked for I_Lim cost / U_Lim unknown, not hardware impossibility.
- Causal profiling (Coz, arXiv:1608.03676) is the standing perf method (memory + CLAUDE.md).

## Coz causal ranking (matched us/draw, road spot)
- prep_copy CAUSAL (on 5.4 vs off 6.05 us/draw): the prepare/submit-thread CPU upload copies.
- ask HEADROOM (on ~5.5 vs off ~5.33); desc HEADROOM (~6.1 both).
- => the frame lever is removing prepare-thread CPU upload copies = rebar / CPU-mapped-VRAM home
  for CPU-writes/GPU-reads portions (memory-at-the-source homes, ring-book stage 2 / WC_BAR).

## Ring-book stage 1 (branch rtx5080/ringbook, 606e4e3fe)
- ringhook (allocator +0x4d9f450/+0x4e32460, take +0x5c280, give-backs +0x1f75eb0/+0x24749d0,
  writer +0x325b4f0) + ringbook spans; =live uses book pages for clean booked chunks; safety net
  (miss/degradation/partial-page/arming -> watch); give-back/reuse-before-fence counted.
- REVIEW-1 P0-1/P0-2 fixed (arming excluded from guarded_all; inside-span fault marks missed;
  partial pages refused). live run 121341: 21.0 fps/47.6 ms vs off 121833 20.7/48.3 = ~0.7 ms
  (the Coz ask headroom). Stage 1 value modest; stage 2 homes = the causal lever.

## Parked (I_Lim/U_Lim, not impossibility)
- S2 prompt-L0/capture: record-to-execute stays ~1 frame backlog vs ~1 frame ring rewrite (I_Lim).
- S6 COW rename: placed-heap GPU VA fixed at open; protect/release 87 under standing heap;
  per-4KiB-page guard faults; mandatory seed for partial writes (I_Lim + U_Lim).
- Trim (delete GPU-write machinery): subsumed by unified_back=1/ro leaves(ReadOnly,GPU_RO)=true.

## Next (stage 2)
- Homes/realloc per access profile (memory-at-the-source): place CPU-w/GPU-r ring portions in
  rebar/CPU-mapped VRAM (no upload copy) using the ring-book profile; keep watch safety net until
  coverage complete (doc: 15-21% misses, TLS-array writers not all taken over).
- Target the prep_copy causal lever; re-measure with Coz prep_copy on/off after.

## Branches pushed (private chezzuss)
- rtx5080/substrate-wire (496b189a8): substrate + L0 + prompt(diag) + epoch class + contracts.
- rtx5080/ringbook (606e4e3fe): ring-book stage 1 + P0 fixes.
- rtx5080/zero-copy-findings: scrubbed notes.
- max/coz (34c540cfd, worktree build-coz): Coz profiler (not yet pushed).
## Update (13:5x): WC_BAR second arm + read census
- GPU_UPLOAD canary PASS on 5080 (CPU store into mapping reaches card, both directions, every byte): mapped-copy semantics PROVEN (GPU-UPLOAD-CANARY-1).
- WC_BAR=3 placed 0 historically because wc_bar_allowed=mode3&&!allow_uav and all WC copies are shader-written; second arm (VICTORY_WC_BAR_MIN_KB, len>=cutoff any flag) restored c620c3311 (pushed rtx5080/ringbook).
- Second arm run 134817 placed 0: read census shows OUR translation reads ~96MB/frame of the WC copies => Read => rebar refused (fail-closed correct). arm vs baseline fps ~equal.
- => the prep_copy/rebar lever needs OUR readers redirected to the PC side (memory-at-source Way1 step3): list translation / fills / copies / descriptor reads must read the PC copy, not the placed mapping. That is the next I_Lim step (substantial).
- Read census ab93ada59 + per-reservation/lock fixes 83fd60b77 (pushed). Coz ranking: prep_copy causal; ask/desc headroom.
- Ready config (Play-zerocopy-ready.cmd) stands verified: road clean, 22.5fps/4.23us/draw.

## Update (17:5x): SPOT CORRECTION + the ring-host lever (contributor package)
- USER: the fps bar is the SHOP FRONT [-2029.14,-5326.99,5.98,0] noon 256 lists data-9376,
  NOT the road [-2292,-5547,3] my zero-copy A/Bs used. Fixed 13 tools-ab/exp-*.json to shop.
  The onion "~14%/draw" was road scene drift (draws unmatched >5%, ms/frame identical), NOT a win.
[withheld: a contributor's unpublished plan or package]

- OUR GAP (run 171436): placeonion gates COHERENT-only (0x22004), placed 5 homes site 0x21f79f,
  92 asks served (barely used), REFUSED the WC ring ("3 not onion"). So we miss the 35->25ms ring win.
- FIX (I_Lim, delegated/peers): host-place the WC ring BY SITE (1e8649f) with placeonion's mechanism,
  gated so shader-written-many WC (1e1d4db) stays copy. See RING-HOST-1.md.
- PEERS busy in build-ringbook: garlic stage2 [eb1196] (rebar at VA; messaged the ring-host finding,
  gate rebar by read census), PR460 [d533e0] (skip redundant guard_ahead). MAX merges + ONE A/B at SHOP.
- Ring-host delegate worktree provision FAILED (W is not a git repo; repo is ext/VIctory). Implement
  on top of garlic in build-ringbook when it hands back, or own worktree from ext/VIctory.
