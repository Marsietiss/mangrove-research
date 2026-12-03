# ZEROCOPY-ADAPTIVE-1: an adaptive memory-virtualisation layer (design sketch)

User direction: once every strategy exists, add a layer that picks, per memory / resource /
flight, the CHEAPEST correctness-preserving strategy. Zero-copy is then one strategy the
layer chooses when safe and cheap, not a global mode. This subsumes unified_back, L0,
snapshot, GPU-capture, copy-back and blocking into one policy selector.

## The strategy set (cost ascending, correctness constraints noted)

- S0 LEAVE-ON-CARD (unified_back ro/1): GPU-RO piece, no CPU read needed. No copy at all.
  Correct iff GPU-RO and the CPU never reads it. Cheapest. (memclass::leaves.)
- S1 LIVE-L0 ZERO-COPY: provably-IMMUTABLE (never rewritten) + single allocation + GPU-RO.
  No CPU copy; epoch-safe because nothing changes between record and execution. (PB-14/15/18.)
- S2 GPU-CAPTURE INTO FLIGHT-PRIVATE CARD SCRATCH, executed promptly: mutable, but the
  capture copy is guaranteed to execute before the title's next write to the slot
  (serialized/prioritized capture). No CPU copy; epoch frozen in card memory. Cost = the
  capture-ordering guarantee (stall/priority) + scratch VRAM. Needs a measured
  capture-before-reuse reliability canary; demote on any miss.
- S3 CPU EPOCH-FROZEN SNAPSHOT at prepare (Prologue hybrid): mutable, no ordering guarantee.
  CPU reads now, freezes now; epoch-correct by construction. Cost = the CPU copy (~0.45 ms
  for the ring). Exact offsets, retain to consuming fence, recheck/refuse/rebuild, never
  refresh while active. (PB-18.)
- S4 FULL GPU-WRITE MACHINERY (copy-back + compare + landing + merge): GPU-WRITTEN memory
  (UAV/RT) that the CPU reads. Must return bytes; compare/landing are the correctness
  detector. Cost = fetch/land/compare ms. (PB-13.)
- S5 BLOCK/SERIALIZE guest writes during consumption: mutable + want live read. Stalls the
  title. Last resort. (Prologue stricter L0.)

## Policy key and objective

Key: (backing identity, generation, class {GPU-RO, GPU-W, WC}, mutability {immutable,
mutable-ring, mutable-other}, CPU-read-needed, flight epoch, reuse-before-execute evidence).
Objective: minimize total ms (CPU copy + fetch/land/compare + stall + VRAM pressure) subject
to PB-18 (epoch), PB-13 (declared landings), PB-11 (fail-closed). Default/fail-closed:
S0/S1 for GPU-RO (immutable), S3 for mutable, S4 for GPU-written. Never pick S1/S2 for a
region without positive immutability / capture-before-reuse evidence.

## Adaptive promotion / demotion (measurement-driven)

- Per-region counters (ring_stat attribution, epoch-canary mismatch counts, write-watch
  history over N epochs, capture-before-reuse hits) feed the cost model.
- Promote S3->S1 when a region shows no writes over N epochs (provably immutable in window);
  S3->S2 when captures reliably land before reuse; S3/S4->S0 when GPU-RO and no CPU read.
- Demote immediately on any epoch mismatch / wrong-material canary hit / capture miss
  (fail-closed to S3/S4). The road quilt is the demotion trigger.
- The layer is a policy table + counters, not new DMA machinery; it reuses the existing
  paths (unified_back, L0, snapshot pool, copy-back) and selects among them per region/flight.

## Why this is the right shape

Every mechanism we built/proved is a point in this space; the impossibility (mutable ring +
delayed live read) is just the constraint that forbids S1/S2 without evidence. The layer
makes the trade explicit and per-region instead of a global switch, and it degrades safely.
The frame win comes from picking S0/S1/S2 where legal (no copy) and S3 elsewhere (small exact
copy, GPU-write machinery deleted), i.e. the cheapest safe point per region.

## Gate

Design -> refute -> build the policy table + counters (no new DMA) -> review -> measure per
strategy on the warm scene -> enable promotion only with positive evidence. The epoch canary
and the road picture are the demotion triggers.