# Zero-copy ownership roadmap: the win is DELETING WORK, not moving bytes

Adopted 2026-12-02 from the reviewer/nick suggestion (user concurs). The FPS win does not
come from forcing L0 to copy 27 MiB. It comes from using the 27 MiB ownership PROOF to
delete work. L0 direct (3.5 MiB/frame today) removes the CPU shuttle but still pays the
watch walk (~4.5 ms / ~4.9 GiB), dirty classification/run construction, repeated ring
refreshes, descriptor sync, and any erroneous GPU-write declaration/compare/landing/flight
wait, plus 127 individual copy regions. The high-leverage progression below deletes those.

Winning objective (three conjuncts, all required):
  all eligible changed bytes use L0
+ the entire proven CPU-owned interval avoids GPU-write machinery
+ write-watch is performed once per epoch

## The progression (reviewer's, mapped to our tree)

1. MEASURE FIRST: L0 OFF -> ON -> OFF on the same WARM scene. Record frame p50/p95,
   preparation, send::take, card-copy, write-watch, landing, GPU idle gaps. Establish
   whether today's 3.5 MiB already saves critical-path time. (Staged exp-substrate-on/off
   -shop pair is the start; add the OFF->ON->OFF ordering and the per-stage ms fields.)
   GATE: the road-quilt picture bug (run 20261202-070512) must be settled first; a faster
   path that misses writes is worthless. Correctness before delta.

2. PROVE the exact interval CPU-owned / GPU-read-only: shader binding metadata + actual
   writer declarations. Every unresolved shader/address write FAILS CLOSED. We have the
   memclass GPU_RO record (title's XMemVirtualAlloc protection) + the PB-12 per-run gate;
   MISSING: cross-check against shader binding metadata (which shaders actually bind the
   interval as UAV/writable) and the writer declarations (gpu_writes/writing), so a
   mis-declared GPU-RO interval (the road-quilt suspect) is caught, not trusted.

3. TRIM that interval from GPU-write ownership. Once proven, it requires: NO GPU copy-back
   or landing; NO card-side comparison; NO dword merge; NO descriptor dirty sync caused
   solely by presumed GPU writes; NO flight wait for returning its bytes. THIS is the
   donor's large-gain mechanism. Today we still run compare/landing for declared GPU writes
   (PB-19); for a PROVEN GPU-RO interval there are none, so all of it is deletable. This is
   PB-12 + PB-19 taken to their conclusion: GPU-RO => watch complete => no GPU-write machinery.
   MISSING: the trim itself (skip copy-back/compare/merge/descriptor-sync/flight-wait for the
   proven interval), behind a switch, fail-closed on any unresolved writer.

4. QUERY THE RING ONCE PER EPOCH: cache the write-watch result for the submission epoch;
   every user in that epoch consumes the SAME immutable dirty-page set; invalidate on reset,
   remap generation, title write, or landing. Kills the ~4.9 GiB walked tax. S3 (in flight)
   is the per-flush step (ask_reservation_once); this extends it to an epoch-level immutable
   set shared by all consumers, with the four invalidation edges. MISSING: epoch-level
   sharing + invalidation (S3 is per-flush, per-asking journal today).

5. BATCH the direct copies: coalesce adjacent eligible dirty pages in the same
   backing/generation into fewer CopyBufferRegion commands. Copying a small unchanged gap is
   worthwhile ONLY when the entire gap is CPU-owned and the copy stays bound to the same
   flight snapshot. Today 127 individual regions. MISSING: the coalescing of l0_runs.

## Expected payoff (reviewer's, to verify by measurement not belief)

- L0 alone: modest (3.5 MiB avoided CPU copy is not large).
- L0 + eliminating the ~4.5 ms repeated watch: several ms.
- Full ownership trimming: the meaningful FPS gain (removes landing/compare/descriptor/sync
  work, not DMA volume).

## Stages

- S3 (building): every asking in the per-flush per-reservation loop (step 4's first half).
- S4: epoch-level immutable dirty set + the four invalidation edges (step 4 complete).
- S5: ownership proof cross-check (shader bindings + writer declarations, fail-closed) then
  the trim (step 2+3): skip GPU-write machinery for the proven interval.
- S6: batched direct copies (step 5).
- Each: switch-gated, off=byte-identical, must-fail (a missed write / a wrongly-trimmed
  GPU-written interval must fail), independent review, MAX reads, then the warm-scene
  OFF->ON->OFF measurement. The road-quilt correctness gate precedes S5's trim.

## 8. Flight-snapshot / source-epoch authority (PB-23): the road-quilt corrupter

The patchy road tile is a PB-23 violation, not an offset bug. The old CPU path snapshotted
bytes into the submission's upload memory at PREPARE; L0 direct reads LIVE title memory at
GPU EXECUTION. The title runs ahead of our queued flights and reuses the ring slot between
record and execution, so the earlier flight's destination receives the LATER flight's bytes
(wrong material tiles). S2-REVIEW-1 P2-6 flagged this shape as unproven; the road quilt is it.

BEFORE broadening L0 or the ownership trim, PB-23 must hold: a direct copy consumes its
submission-epoch bytes. Options: (a) epoch snapshot of the L0 source at record (partially
defeats zero-copy for reused rings); (b) prove the source is not reused before execution
(flight/epoch bound; the title's own reuse timing makes this hard on a deferred host);
(c) EXCLUDE reused-ring memory from L0 (fall back to the CPU snapshot path for it), keeping
L0 for proven-stable intervals. The ownership proof (roadmap 2) must include not-reused-
before-execution, not merely GPU-RO.

Missing canary fixtures to add (reviewer): flight-snapshot (record, pause, reuse ring,
resume, earlier dest must not hold later bytes); descriptor heap overlapping the L0
interval; two consecutive flights reusing one ring slot; source/dest byte compare after the
exact GPU fence; guard canaries immediately outside the copied range; same-byte CPU/GPU
collision with a defined winner; wrong-material expected-bytes (a valid descriptor index
selecting the wrong material is only caught with expected bytes supplied).

## Contract anchors

PB-12 (GPU-RO necessary + in-span), PB-19 (declared landings + compare), PB-7 (fence
authority = queue order + retirement), PB-9 (fail-closed), MEM-7 (write tracking),
AL-1/AL-3 (aliases stay views). The trim is only legal where the watch is provably complete
(GPU-RO, no unresolved writer); anywhere else the GPU-write machinery stays.