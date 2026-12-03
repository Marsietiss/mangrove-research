# DIAGRAM-TASKZERO-1: the task-zero cause chain (user-supplied ER diagram, 2026-12-02)

Source: user image er-diagram-20261202-162242.png ("GTA VI on Linux: where task zero
lives"). Reference context, not our measurements. Numbers are instruction counts /
weights unless labelled fps/ms; "could not verify" = the reports do not prove it.

## Task zero
+10 fps. Native 2560x1440, RT on, FG off = ~25 fps = ~40 ms GPU frame (GPU 98-100%
busy). Goal 35 fps = 28.6 ms = ~11 ms off the GPU frame. This is the GPU-BOUND config
(1440p RT, Linux/RADV). OUR measured config (Series S 720p->1080, Windows 5080) is
CPU submit-bound (OFF 42.4 ms, preparing 24 ms, GPU ~10.4 ms), a different regime.

## Memory virtualization = DONE-WIN (validates our zero-copy direction)
- In-place unified memory (fork steam, dma-buf mapped over the title ranges):
  38.7 vs 24.55 fps mean (25.65 vs 40.7 ms), 1206x680 RT off, day porch. Which
  sub-mechanism pays: COUNT NOT VERIFY.
- L0 card-runs (VICTORY_CARD_KEEP_MB): 25.35 vs 24.85 fps, GPU 98-98% busy either
  way, no delta. => the L0/card-run sub-lever is ~0 once unified memory is in.
- This matches our refutes: the pool host-open residual is small because the
  lowprivate/L0/ask_flush substrate already banks the memory win. Stage 1 census
  (building) confirms the residual; do not expect a big pool win.

## The GPU-bound cause chain (where the 40 ms comes from)
1. Title ISA: console GFX10, 86% VALU / 14% SALU, scalar loads ~7%.
2. Lowering inflation: DXIL ~3.3x console instr; RADV ~3.6x DXIL (Linux-specific);
   radv-to-ISA ~1.04x. (The DXIL 3.3x applies to our Windows DXIL too; RADV does not.)
3. DESCRIPTOR_RESOLVE: ~25.7% of DXIL (~7% of console instr => ~31%): the biggest
   single inflation source. Resolve chain ~25.7% of weighted DXIL; root+one-record
   bounds; dedup / one-record-per-descriptor is the lever.
4. More SALU + SGPR pressure: ACC_RADV SGPR 140-321 vs 108; walls ~10.6%.
5. Lane spills + hazard waits (RADV-side).
6. Longer shader + i-cache pressure.
7. GPU 98-100% busy => 40 ms = 25 fps.

## Open leads (shader side, GPU-bound config)
- RESOLVE_CHECK mismatch counter (count first).
- LEGACY_MUL: fix worth ~-0.8% RADV.
- DXIL_SPIRV: adds only ~4% in count (not the main inflation).
- DESCRIPTOR_RESOLVE dedup / one-record; root+one-record bounds.
- SCC_FLAGS: correctness, not speed.
- ALTERNATIVE_PATH: direct GFX10->SPIR-V (bypass DXIL), justified if the structure
  holds; ~1.04x radv-to-ISA.

## CPU-side (our regime) per the diagram
- HOST_LAYER: CPU 20-25% of 32 threads; memory unified (done); texture-room gates;
  panel F3/F10.
- SUBMISSION_AND_SYNC: layer-added GPU work ~3 ms; barrier merge ~1,800 host barrier
  calls/frame; execution/ring ~160 batch; queues host-direct; frame pacing; FG.
  => for our CPU-bound config the submission/barrier/asking cost is the lever, not
  the shader inflation (which bites the GPU-bound 1440p RT config).

## How this changes our priority
- Memory/zero-copy: DONE-WIN, residual small (refutes + diagram agree). Pool stage 2
  parked; stage 1 census only to confirm.
- Our Series S fps lever: submission/asking/barrier-merge (CPU), already partially
  banked (ask_flush, ask_first, write-sites ~2 ms noisy).
- The GPU-bound 1440p RT fps lever (task zero +10 fps): shader descriptor-resolve
  inflation (25.7% of DXIL) + SALU/SGPR. A different subsystem (victory-shader /
  descriptor translation), not memory. If the user wants task zero on the GPU-bound
  config, that is the next design, not more memory work.