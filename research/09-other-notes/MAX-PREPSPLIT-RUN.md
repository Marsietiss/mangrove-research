# MAX-PREPSPLIT-RUN: where frame preparation goes (run 20261130-142415, heavy spot, cap 256, FG off, OWN_CPUS auto, table_same 1)

Frame ~38-39 ms at ~6.1k draws: preparing 22.4-25.2 ms, GPU 2.4-2.9 ms, copying back 8.5-10.4 ms.

## prep_split=1, per frame on the submitting thread (3 consecutive 1-s lines)

| Stage | ms (non-copy) | + copies inside | Notes |
|---|---|---|---|
| front (front_spans) | 0.98-1.45 | **+8.6-9.0** | the refresh of front spans does most of the copying (55-58 MB) |
| card (card_record) | **2.6-3.0** | | recording card-side work (card copies/compares) |
| ask | **2.4-2.8** | | write-watch kernel asks: ~230 calls, ~2.0-2.1 ms on the submitting thread |
| steps | **2.3-2.5** | +1.5-1.7 | list steps: refresh ~25-32k steps/frame, fill ~11-14k |
| under (merge_under_writes) | **1.6-2.3** | | |
| tail | 0.02-1.26 | | heaps_wait spikes to 1.25 |
| gather | 0.30 | | |
| writers | 0.20-0.27 | | |
| declare | 0.14-0.15 | | |
| flush, air, placed, snapshots | ~0 | | |
| **total** | **12.1-12.8** | **+10.3-10.8** | preparing 22.4-23.5 |

## prep_split=2 (per step / per thread, 1-s line)

- Steps: refresh 25,098 steps 0.36 ms; fill 11,504 0.65 ms; host 266 0.97 ms; gpu_write 599 0.68 ms; copy 4 0.37 ms; placed 24 0.19 ms; texture 509 0.02 ms.
- Any thread, by call (submitting / helpers / others):
  - kernel_asks: 238 calls 2.34 ms / 217 0.65 ms / 340 1.80 ms
  - guards: 27 0.98 / 121 3.73 / 48 1.46
  - **refresh_ask: 165 1.60 / 692 8.69 / 0** (helpers spend 8.7 ms/frame asking)
  - stale_runs: 165 0.22 / 692 1.65
  - **take: 165 1.65 / 692 5.92** (helpers 5.9 ms)
  - faults (title threads): 562 7.69 ms
- Spreads while preparing: 40 a frame (250.7 jobs, 32.5 run by the submitting thread).

## Reading

- Copies (~10.5 ms) are almost all inside front_spans: the refresh copying ~55 MB of changed title memory.
- The largest NON-copy costs on the submitting thread: card_record ~2.8, ask ~2.5, list steps ~2.4, merge_under_writes ~2.0.
- Off the submitting thread, helpers spend ~8.7 ms/frame in refresh asking and ~5.9 ms in takes; title threads spend ~7.7 ms in write faults.
- Rewrite targets in order: (1) the refresh/copy-in volume (front spans), (2) kernel write-watch asking (~230+217+340 calls/frame), (3) card_record, (4) per-step list overhead (tens of thousands of refresh/fill steps per frame), (5) merge_under_writes.
