# DSTORE-ORDER verdict: DO NOT BUILD (measured, no prize on our tree)

Design: DSTORE-ORDER-1.md (port of ReVIctory f49e421df, DStorage oldest-batch-first + wake-one-worker).
Two independent refutes (deepseek), 2026-12-01:
- Contract lens (DSTORE-ORDER-REFUTE-CONTRACT.md): BUILD THE COUNT ONLY. Mechanism sound, no P0;
  5 P1s (count line debug-level/blind, ages None without ORDER_COUNT, off-path not byte-identical,
  tests mutate the global scheduler, no queue-Close row). Could not break lost-wake/DS-2/DS-3/off-equiv.
- Cost lens (DSTORE-ORDER-REFUTE-COST.md): DO NOT BUILD. Reconstructed the count's numbers from 60
  bvh-runs/*/dstorage.log folders (R/S/P absolute epoch-ms lines) already on disk.

## Why the cost lens decides (MEASURED, our tree)
- Submits 43.3/s and 40.2/s in two runs — NOT ~510/s ("17 per frame" was wrong).
- Mean 21.5 reads/submit (p90 52, max 2312); 17.9% of submits add >=32 reads, where the design's own
  n>=idle -> notify_all saves nothing.
- Modelled wake saving 814 wasted wakes/s -> 4.07 ms CPU/s -> **0.14 ms/frame at 30 fps** (2nd run 802,
  4.01). The design's 2.7 ms/frame row is ~20x high AND is CPU on idle worker threads, not frame time.
- Inversions 11.7% of 768,813 starts (gap p50 3 / p90 38 / p99 115 / max 270 ms): the go/no-go
  "inversions ~0" kill branch can never fire.
- Our written->seen p50 1 ms / p90 19 / p99 50 (56% within 1 ms) — the fork's 30-76 ms does not transfer.
- busy_workers 0.05-1.5 of 32 in gameplay (6.1 in bursts); backlog zero in 95.9% of 10 ms samples.

## Resolution (MAX)
The refutes disagree on the verdict word but not on facts: the contract lens assessed mechanism +
count readability, the cost lens measured the prize. The prize is negligible on our tree (0.14 ms
CPU/frame on idle threads, latency already p50 1 ms). No build, no count run — the numbers are
already on disk. Died by MEASURED no-prize (host/tree limit), NOT by contract. The ordering change
also risks starving an oversize read (admission-first) for no gain.

If ever revisited: only for tail-latency correctness (>=200-read submits at 28/85/336 ms head-of-line
block), as a SEPARATE design with its own bar — not as this speed port. Flip condition the cost lens
named (info-level count line + S1 own timestamps + pre-registered numeric bar) is necessary but not
sufficient: even a readable count would confirm ~0.14 ms CPU/frame.

ReVIctory's real lead for us remains PR #3's section sizing (the SECTION_MB unset/2/64 eye run),
not this DStorage commit.
