# ZEROCOPY-COZ-1: causal profiling (Coz, arXiv:1608.03676) to find the real frame levers

User supplied Coz. Our ms figures are UPPER BOUNDS (refute B: relay landing is headroom, not
frame path; asking walk cost unattributed). Coz's causal profiling tells which region's
speedup ACTUALLY moves frame time, by virtually speeding it up: pause all OTHER concurrent
threads by the region's duration, measure the change in overall progress (fps). Optimize the
highest-causal region, not the biggest ms.

## Mechanism (switch VICTORY_COZ=<region>, diag only, off = no pauses)

- Progress point: the frame present / frame-line. Overall progress = frames per second.
- Regions (selectable): ask (watch by_allocation walk), prep_copy (send CPU upload copy),
  copyback (relay fetch), land (landing merge), desc (descriptor slot scan), gpu_wait.
- When the target region executes on thread T for duration d, accumulate d into a global
  COZ_DEBT. Every OTHER worker thread, at a SAFE progress point (top of its per-frame loop,
  holding no lock), sleeps the accumulated debt once and clears it. This makes T relatively
  faster by d (virtual speedup) while total work is unchanged.
- Measure steady fps with COZ=<region> vs COZ off (same scene, matched draws). The fps delta
  converted to ms/frame = the CAUSAL frame-ms of speeding that region. Rank regions.
- Safety: sleeps only at lock-free progress points; never inside a lock or a fence wait;
  diag-only switch; a run with COZ on is a measurement run, not a perf/play config.

## Why this settles the open questions

- Is the asking walk (4.5 ms) causal or headroom? COZ=ask answers.
- Is copy-back/landing (3-7 ms) causal or relay headroom? COZ=copyback / COZ=land answer.
- Is the prepare copy (12 ms) causal? COZ=prep_copy answers.
- Is the descriptor scan (13 ms) causal? COZ=desc answers (validates the gtahub store-hook port).
The top-causal region is where the next optimization (zero-copy epoch fix, descriptor hook,
asking reduction) actually pays.

## Must-fail / controls

- COZ off: zero pauses, fps identical to baseline (positive control).
- COZ=<region> with the region never executing: no debt, fps unchanged (control).
- The pause must not deadlock (no lock held at sleep); a test asserts the sleep point is
  lock-free.
- Matched-draws comparison (scene drift flagged) so the fps delta is causal, not drift.

## Gate

Build in build-coz (max/coz) -> review -> MAX read -> run COZ per region at the road/shop spot
(matched draws) -> rank causal ms -> optimize the top lever (that is "make it good").