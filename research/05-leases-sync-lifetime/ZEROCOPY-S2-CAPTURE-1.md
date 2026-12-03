# ZEROCOPY-S2-CAPTURE-1: prompt GPU-capture into flight-private card scratch (design)

Goal: real zero-copy on the MUTABLE ring (no CPU shuttle) that is epoch-correct, by freezing
the epoch in CARD memory with a capture copy that executes BEFORE the title's next write.
This is strategy S2 of ZEROCOPY-ADAPTIVE-1. The earlier PB-23 failure was the CONSUMING copy
executing late (after reuse); a PROMPT capture executes this frame, before the next-frame
rewrite, so the frozen scratch is the right epoch and the later consumer reads it safely.

## Mechanism

- At prepare/record, for a mutable GPU-RO ring span eligible for L0: submit a capture
  CopyBufferRegion(title ring span -> flight-private CARD scratch) IMMEDIATELY on a
  dedicated/copy queue with priority, NOT deferred with the frame's lists. Signal a capture
  fence. The consuming submission's copy/draw reads the SCRATCH (card->card or bound), never
  live title memory.
- Scratch is flight-private: taken from a pool at capture, in no pool until the CONSUMING
  fence retires (same discipline as the snapshot pool). Depth = flights in air.
- Epoch detection: compare scratch bytes vs title-at-record (canary / sampled in-game); if
  the capture executed after a reuse (mismatch), DEMOTE that region to S3 (CPU snapshot) and
  count. Fail-closed.
- The trim (delete copy-back/compare/landing/merge) applies to the SCRATCH (GPU-RO,
  CPU-owned, epoch-frozen), which is what makes S2 carry value: no CPU copy AND no GPU-write
  machinery for the ring.

## The load-bearing assumption (must measure)

Capture submit->execute latency < title ring rewrite interval, with margin, on THIS host.
The title rewrites the ring ~once/frame (~43 ms); a promptly-submitted capture on an idle-ish
copy queue should execute in ~1-5 ms. MEASURE it (capture fence timestamp vs next title write
to the span). If not reliable, S2 demotes to S3 (no loss, just the CPU copy).

## Cost

- No CPU shuttle for the ring (GPU does the capture): saves the ~0.42-0.49 ms CPU copy.
- Scratch VRAM = ring span x flights-in-air (27 MiB x ~2-4 = ~54-108 MB; affordable).
- Capture queue priority / a extra submit+ fence per frame (small).
- Trim on scratch removes ring fetch/land/compare (the ~2 ms upper bounds, relay headroom).

## Must-fail

- Capture executed after a ring reuse => scratch holds newer epoch => consumer wrong (canary
  dest-vs-scratch-at-record). FAIL pins PB-18 for S2.
- Scratch handed out again before the consuming fence => corruption (pool discipline).
- Capture not prompt (deferred) => PB-23 violation (the canary).
- Off => old path byte-identical.
- Demotion: a mismatch demotes to S3 and the road stays clean.

## Gate

Design -> 2 refutes -> answer -> build switch-gated (VICTORY_L0_CAPTURE) -> review -> MAX read
-> capture-before-reuse canary on the card -> road-clean + fps A/B -> ready config.
Classification (HARD rule 12-02): S2 prompt-capture parked = I_Lim (queue scheduling / latency bet), NOT H_Lim; a guaranteed freeze/rename is possible in hardware but our mechanisms cost (see S6).
