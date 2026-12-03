# DSTORAGE-CENSUS-REFUTE-B: independent refute, lens COST / EVIDENCE / TESTS

2026-12-03 ~17:5x PC clock. Refuter B (T3 thread 8e462611). Read-only: no cargo, no game, no commit, no switch. I did not write the design and was not told what its author hopes.

Sources used:
- Read: CONDUCTOR.md, CLAUDE.md, PROJECT.md, AGENTS.md, MAX-MORNING.md, WORKBOARD tail, DSTORAGE-CENSUS-1.md, STREAM-HITCH-1.md, MAX-STREAM-1.md, MAX-STREAMFIX-1.md.
- Code graph first: `graphify explain "dstorage.rs::execute"` (src-current graph) gave execute -> into_destination / read_source / inflate. Lines then re-read in `build-cbcount` (max/cbcount eb03fef6e), the design's tree. The graph is a snapshot; every line below is the worktree.
- Existing logs: the named route run `rel045-dev2-check\cause-texcheck\bvh-runs\20261203-170200-mangrove-series-s-play\victory.log` (ANSI stripped, frame pacing and card-clock lines), and the `dstorage.log` files from the 11-30 batch11-class runs (same save class), parsed for codec, bytes and request execute time.
- Not used: kit pages directly (the design's contract map was taken as given for cost; this lens is not the contract lens), Exa.

Labels: MEASURED (I parsed the logs), CODE (read in build-cbcount), GIVEN (the task's frame numbers), GUESS.

## Verdict for S0

**BUILD WITH CHANGES.** Not "build the count only as written", and not "do not build".

The decode-and-hitch half of the idea is already answered by existing logs and by MAX-STREAM-1: decode CPU is small, per request sub-millisecond typically, and the route hitches are 10x to 20x larger than any decode saving. Building C1 and C5 to chase the hitch would be **DO NOT BUILD (existing logs already answer it)**.

What is genuinely unanswered, and is worth a count, is the **eligibility** question (C6 with its C3a/C3b inputs, and C4 as the sizing of the detile prize). That decides whether a GPU-delivery PoC can exist at all. So: build S0 narrowed to C6 + C3a/C3b + C4 first, keep C1/C2 only as the denominator (with rewritten units), and gate C5 behind an unperturbed control arm. C3c stays deferred until C6 shows a large eligible share.

Two P0s must be answered in the text before any code (both are concrete and small).

## Answer to the five lens questions

### Q1. What do existing logs already say the census would show? Is that enough to kill or support it?

**The named route log cannot show decode at all.** Run 20261203-170200 sets `VICTORY_LOG=warn,victory_gpu::host=info,victory_gpu::frame=info,victory_gpu::ringbook=info`, no `VICTORY_DSTORAGE_LOG`, no `VICTORY_STREAM_TRACE`. The 5 s "dstorage: last" line is `tracing::debug!` on target `victory_hle::modules::dstorage` (CODE dstorage.rs:1056), which that filter does not enable. I grepped it: zero "dstorage: last" and zero "stream trace" lines. The line is reachable only in runs that set `victory_hle::modules::dstorage=debug` (the 11-29 runs did). So the brief's premise that this log carries the 5 s count lines is false, and the design's "already counted, do not re-invent" table overstates what a normal run shows (see P1-5).

**Decode CPU (from the 11-30 dstorage.log runs, same save class).** These runs record enqueue/submit/start/done per request (R lines). start->done is the worker's whole `execute`: file read + inflate/BCPack + destination write + page waits, so it is an upper bound on pure decode, not decode itself.

| run | span | dest bytes | avg | peak | codec by bytes (zlib / bcpack / none) |
|---|---|---|---|---|---|
| 20261130-164745 abharness | 272 s | 9,738 MB | 35.8 MB/s | 620 MB/s | 89.9% / 3.5% / 6.5% |
| 20261130-192234 relscene | 248 s | 17,928 MB | 72.2 MB/s | 865 MB/s | 92.4% / 4.3% / 3.3% |
| 20261130-190539 cold | 812 s | 33,163 MB | 40.8 MB/s | 543 MB/s | 90.6% / 6.1% / 3.3% |

Request execute (ms), per codec (abharness): all p50 0, p90 2, p99 8, max 158; zlib p99 7, max 92; bcpack p99 33, max 158; none p99 5, max 32. That is the whole request, disk read included. Pure decode is a fraction of a millisecond at p50 for a 64 KB zlib destination.

Worker occupancy of the whole execute over all 32 workers (fraction of the 32-worker pool busy, 5 s windows): p50 ~0.00, p90 0.02 to 0.05, max 0.17 to 0.34. Even at world entry the 32-worker pool is at most about a third busy, and typically idle.

Thread-summed execute per frame at 30 fps (the number a naive "decode ms/frame" would quote): p50 2.0 to 5.6 ms, p90 19 to 56 ms, p99 46 to 131 ms, max 167 to 365 ms. This is summed across 17 to 36 requests per frame spread over 32 workers. It is **not** frame time and must not be read as a prize (see P1-1).

**Bytes by codec.** The conversion pool is large and it is zlib: 90% to 92% of destination bytes are zlib-only, 3% to 6% BCPack, 3% to 6% plain. So the design's C2 kill ("most bytes already none") will not fire; C2 is nearly pre-answered as a denominator. The BCPack slice, which our existing `bcpack::decode` already covers, is the smallest part, so an offline converter's real work is zlib to plain (or zlib to GDeflate), not BCPack.

**Route frame spikes (named route log).** With `VICTORY_TIMER_LOG=1` the existing "frame pacing" line reports times between frame beginnings every 5 s. In gameplay windows it shows real, frequent, large spikes, for example 15:04:32: frames=127, mean 39.4 ms, max 505.1 ms, bands [<12:0, <20:11, <28:70, <38:19, <55:12, <70:1, >70:14] (14 frames over 70 ms in 5 s); 15:04:07: frames=84, mean 59.9 ms, max 222.7 ms, 21 frames over 70 ms. The card-clock line puts the GPU 10% to 35% busy in those windows. So spikes exist and are 2x to 15x the 30 to 35 ms frame, while the whole DS decode is sub-millisecond per request. MAX-STREAM-1 already ranked the levers (title mapping calls, texture queue, SHOW_AFTER) above decode and called decode "fine, not a lever".

**Conclusion.** Existing evidence supports the eligibility count and kills the hitch claim. C1's magnitude (small) and C2's mix (90% zlib) are essentially pre-answered. C5's likely verdict (spikes not decode) is strongly indicated but not proven, because the one missing join (spikes vs in-flight) has never been logged on the route.

### Q2. Does each counter's on-cost distort the spike measurement it is meant to make?

- C1 timers: 2 `Instant` reads per decode call, about 15 to 36 calls a frame at 23 ns a read (the log's own "clock reads ... 23.0 ns"), so under 1 to 2 us a frame. Not a distortion.
- C2 atomics and the C6 ledger insert: one per landing, 17 to 36 a frame on worker threads. Small in isolation.
- C5's own gauge: 2 atomics per request, about 500 to 1,100 requests/s across 32 workers on one cache line. Small.
- **The real distortion is lock scope, not cost.** The natural landing hook sits under the DS scheduler mutex (P0-1), and the final decode call sits inside `into_destination`'s page window / guard hold (P0-1 and P1-6). If the census classification runs there, it lengthens the same critical section whose waits C5 is supposed to explain: the observation can create the submit latency it attributes to DS.
- C5 also records frame_ms with the census ON, while the design says the census run's ms is not creditable. That is internally inconsistent (P1-2). The census must sample the same instant the existing pacing line uses and compare against a census-off arm.

### Q3. Would each counter's test pass if the claim were false? Where are the controls?

- C1 positive asserts decode_ms[zlib] > 0 and [bcpack] > 0 and [none] == 0. That proves the timer fires, but it also passes if the "decode" timer charges wall time (source read + destination write), because both make decode_ms larger. It cannot catch the one error that matters: charging the hold or the read to decode (P1-3).
- C2 bucket-sum test is adequate for bucketing.
- C3a/C3b positive controls (known GPU_RO vs CPU_ONLY, readcensus-marked = not clean) are real. The join itself is tested by flipping each gate. Acceptable.
- C3c probe positive (deliberately read a probed page, expect a fault) is a genuine positive control, and pages_sampled separate from faults is the right no-observation guard. Good, but it is deferred and out of S0.
- C4 has no control that the timer is even armed: the reused timer is off unless the read census is on (P0-2). A zero would pass silently.
- C5's positive is a synthetic frame; it does not prove the in-flight gauge counts real requests. It needs a start-K-real-requests, tick, assert in_flight==K test (P1-4).
- Kills are mostly stated so a result can kill the idea, with two exceptions: C1's kill bar is miscalibrated (P1-1), and C2's kill cannot fire (P2-1).

### Q4. Is decode on the critical path, and what is the honest upper bound of frame-ms to win?

Decode is not on the submitting thread. It runs on 32 below-normal workers (plus 3 real-time workers at normal with the current launcher). So the direct frame cost of decode is zero; the prize can only be (i) CPU contention from workers on a 16-core CPU, or (ii) shortening a hold the title's mapping/submit waits on.

The second one is real and is the honest reason to build anything: the final decode call runs **inside** `into_destination`. For page destinations, `fill` (bcpack::decode at :2084 or inflate at :2087) runs while `page_window` is held, and the code's own comment says that window holds off a change of mapping (CODE victory-hle dstorage.rs:2413-2418). For address destinations, `fill` runs while `kernel_writing` holds the guards (:2359-2364). The intermediate zlib inflate at :2077 runs before `into_destination`, outside the hold. So decode under the hold is partial and must be tagged by site.

Given frame ~30 to 35 ms, preparing 20 to 24 ms, GPU < 1 ms (GIVEN; card-clock lines agree, GPU 10% to 35% busy), the honest upper bound is small:
- Direct decode saving: 0 ms.
- Contention/hold saving: bounded by the share of the title's mapping and guard waits whose owner is a decoding DS worker. STREAM-HITCH-1 attributes the big holds (2.8 s, 7.4 s) to single Windows calls under PHYSICAL, and MAX-STREAM-1 attributes the 1.3 to 1.6 s/s of mapping time to texture refreshes, not DS windows. So the likely share is small. Upper bound: roughly 0 to 2 ms, only in burst windows, and plausibly 0.
- The measured per-request decode (sub-ms p50, 7 ms p99 for zlib including read and write) is far below the 20 to 24 ms preparing. GPU decompress would remove a small CPU slice and add GPU ms and a staging copy; with GPU headroom it may be net-neutral, not a win.

So the frame-ms prize is small and must be measured as causal (Coz / intervene), never as thread-summed decode. This agrees with the design's own statement; the problem is that the design's C1 units and kill bar do not enforce it (P1-1).

### Q5. What is only measurable on a moving route vs the still spot?

- C1 decode magnitude, C2 bytes/s, C5 spike correlation, C6 eligibility, C4 detile-streamed share: all route-only. At the shop, DS is 1 to 60 MB/s in steady play (MAX-STREAM-1), so decode is near zero and every one of these counters would read a near-vacuous low. The still arm is useful only as a denominator check and to confirm the counters are armed (requests_observed > 0), not to answer the question.
- C3c title reads: route-dependent (which destinations stream), and perturbing, so its own arm.
- A/B on the route cannot be matched by draws; it must be a fixed route with a fixed window, both arms passing the picture first (memory compare-correct-work-against-correct-work).

## Findings

### P0-1. The landing classification runs under the DS scheduler mutex, which the title's enqueue and submit also take

**Sequence (CODE).** The worker ends with `lanes = scheduler.lock(); lanes.finish(&job, result); lanes.count(&job, started);` (dstorage.rs:1030-1032). The title's `enqueue_request` and `submit` take the same `scheduler.lock()` (dstorage.rs:1830 and :1897). The design's `landed` hook is naturally placed in `count`/`finish`, so it would run under that mutex. `landed` calls `memclass::pieces` (returns a `Vec`, so an allocation per landing, memclass.rs:273), `readcensus` (locks), and the C6 ledger (its own lock). At 17 to 36 landings a frame, the census would hold the title's enqueue/submit mutex across classification and allocation. That both lengthens the title's submit path and can create the submit latency that C5 then attributes to DS. It also contradicts the design's claim "no new lock the title can meet".

**Smallest fix.** Capture a small descriptor (destination range, codec, decode ns, worker id) in `execute`/the worker; do memclass/readcensus/ledger classification after `drop(lanes)`, on the worker, outside the scheduler mutex. Keep only atomics inside `count`.

**Must-fail test.** A unit test that lands a request and asserts classification happened with the scheduler mutex released (a flag set in `landed` only when a `try_lock` on the scheduler succeeds); it fails today if the hook is placed in `count`.

### P0-2. C4's reused detile timer is off unless the read census is on, so detile_ms reads a vacuous zero

**Sequence (CODE).** `Staging::detile` times only when `refreshcause::on()` is true, else it calls `detile_now` untimed (texture.rs:1812-1822). `refreshcause::on()` is `refreshclass::cause_on()` which is `readcensus::on() && readcensus::class_on()` (refreshcause.rs:39-41, refreshclass.rs:104-106). The census switch alone does not turn these on. So with only `VICTORY_DSTORAGE_CENSUS=1`, `detile_ms_streamed` and `detile_ms_other` are structurally 0, and a 0 reads as "detile is free", which is the opposite of the decision C4 is meant to make. The design says "the total detile time is ALREADY counted", which is only true when the read census is also on.

**Smallest fix.** Take the census's own detile timer under the census switch (2 `Instant` reads around the existing `detile_now`/`fill_plane` call), independent of `refreshcause::on()`, and report `detiles_observed` beside `detile_ms` so 0 ms with 0 detiles is read as no-observation. Or, if reusing the read-census timer, name the dependency and pin `VICTORY_READ_CENSUS` in the arm.

**Must-fail test.** Census on, read census off, one detile: assert `detile_ms > 0` and `detiles_observed == 1`. Today this fails (reads 0), which is exactly the vacuous zero the rule forbids.

### P1-1. C1's reported unit and kill bar are miscalibrated against what the counter will print

**Sequence (MEASURED).** Thread-summed execute per frame at 30 fps is p50 2 to 6 ms, p90 19 to 56 ms, p99 46 to 131 ms. The design's kill ("decode ms/frame small, say < 1 ms thread-summed") will therefore **not fire**, and the heading "decode ms/frame" will print numbers that look like a prize while being spread over 32 idle workers. Pure decode is smaller than execute, but the design offers no normalization to make that visible.

**Smallest fix.** Report decode as (a) per-worker wall ms in the window (the max worker's share) and (b) worker-busy fraction (decode ns / (32 x window ns)), not only a thread sum. State the kill in causal terms: kill if Coz/intervene shows ~0 frame-ms, and treat the thread sum as an upper bound only.

**Must-fail test.** A test that spreads many small decodes over K simulated workers and asserts the busy-fraction and per-worker fields are not the thread sum; a regression that prints the sum as the headline fails.

### P1-2. C5 measures frame_ms with the census on, while the design says the census run's ms is not creditable

**Sequence.** C5's output is frame_ms on the census arm. The design simultaneously says "the census run's frame ms is NOT a performance measure". There is no unperturbed arm to compare spike rate against, and C5 samples at `before_present` (frame.rs:498-514), while the existing pacing line samples at `pace::begun` (frame.rs:394, present-origin). The two clocks differ, so C5's spikes cannot be checked against the off-run's bands/max.

**Smallest fix.** Sample the same instant as `pace::begun` (or fold into it), and add either a census-off control arm or a C5-only sub-switch so spike rate and in-flight correlation are compared against a run with no census work. Report the added per-frame cost of C5.

**Must-fail test.** A test that runs the sample with the census on and off on the same synthetic frame sequence and asserts the frame_ms values agree within the cost budget; if the on value differs materially, the counter fails its own control.

### P1-3. C1's positive test cannot catch charging wall time instead of decode

**Sequence.** The test asserts `decode_ms[zlib] > 0`; a timer wrapped around `read_source` + decode, or around the whole `execute`, also passes. The claim is pure decode.

**Smallest fix.** One test where the source read or the destination write is artificially slowed (a pipe or a sleep in a test-only read), asserting `decode_ms` stays near the same while total execute rises. A wall-charging timer fails it.

### P1-4. C5's in-flight gauge has no test that it counts real requests

**Sequence.** The stated positive control "injects a frame_ms over threshold with known in-flight requests" can be satisfied with a synthetic record and never exercise `start_in`/`finish`. Then a calm run reading `in_flight == 0` could mean the gauge was never incremented (the vacuous-zero class).

**Smallest fix.** A unit test through the real `start_in`/`finish` that starts K requests, ticks a frame, and asserts the sampled `in_flight == K`, then asserts it falls to 0 after finish.

### P1-5. "Already counted" overstates observability: the 5 s DS count is debug-level on a target the launchers do not enable

**Sequence (CODE + MEASURED).** `Lanes::count` emits `tracing::debug!` on `victory_hle::modules::dstorage` (dstorage.rs:1056). The current launcher filter (route run, env line) enables only `victory_gpu::host`, `victory_gpu::frame`, `victory_gpu::ringbook` at info and warns otherwise. No recent log carries the count line; only the 11-29 runs that set `victory_hle::modules::dstorage=debug` do. So "reuse the existing counts" is not true of a normal run without a filter change.

**Smallest fix.** The census's own lines are at `victory_gpu::host` info (already enabled), which is fine; drop or qualify the "already counted" claims so the report does not promise numbers a run cannot show unless the filter is set.

### P1-6. The contention counter should tag "owner is decoding", not "owner is a DS worker", and should separate the two decode sites

**Sequence (CODE).** The final decode call is inside `into_destination`: page destinations decode under `page_window` (:2413-2418, holds off a mapping change), address destinations decode under `kernel_writing` guards (:2359-2364). The intermediate zlib inflate at :2077 is outside. The design's contention (a) tags a wait as `held_by_ds` when the lock owner is any DS worker. File reads, destination writes and page waits also make a worker a DS owner, and GPU decompress removes none of those. So `held_by_ds` overstates the prize.

**Smallest fix.** Set a per-worker "decoding" flag around the decode timer and tag the wait `held_by_decode` separately from `held_by_ds_write`; record which decode site (intermediate :2077 vs final :2084/:2087) was inside the hold. Drop the boost-window proxy (C1b) or keep it explicitly GUESS and secondary.

## P2

- **P2-1. C2's kill cannot fire.** 90% of destination bytes are zlib, so "most bytes are already none" is false. Keep C2 only as the denominator for C6, not as a kill.
- **P2-2. C1b boost proxy.** CPU-priority boosting is a weaker proxy than the hold/contention story; keep it GUESS and secondary, or drop it.
- **P2-3. C6 ledger caps.** State the cap and age-out, and keep `title_read_unknown`, `layout_unknown`, `cpu_read_by_us`, `dest_cpu_only`, `codec_unconvertible` as separate buckets; never fold unknown into eligible.
- **P2-4. Still arm is near-vacuous.** If the S0 plan keeps the shop arm, label it a counter-armed check (requests_observed > 0), not an answer. The answer is the route.
- **P2-5. C3c probe deferral.** Defer until C6 shows a large eligible share, as designed; keep it out of S0.

## What I tried and could not break

- The decode hook line numbers are correct in build-cbcount: inflate :2077, bcpack::decode :2084, inflate :2087, fill_plane :1063/:1084, detile wrapper :1812.
- The codec split (zlib / bcpack / none) is derivable from `request.options` exactly as designed (ZLIB=1, BCPACK=0x1e), and the logs bucketed cleanly.
- Thread-local per-worker decode accumulation is correct for these workers; they are real threads, not a fanout pool, so the earlier thread-local-inheritance trap does not apply here.
- Off byte-identical: every hook is a `OnceLock` bool check, and nothing in the design touches `execute`'s bytes, `into_destination`'s writes, flush order, or the journal tells. I found no off-path change.

## What was not checked

- Pure decode CPU was not measured directly; every number above is whole-request execute (an upper bound), because no log times decode separately.
- The kit contract map was taken as given; this lens is not the contract lens.
- No run was made, so the actual held_by_decode share and the C5 correlation are unknown; the estimate that it is small comes from MAX-STREAM-1 and STREAM-HITCH-1.
- Whether `memclass::pieces` and `readcensus` can be called outside the scheduler lock without touching a lock the title meets was not proven by reading all of their lock usage; the smallest fix assumes a leaf lock, which must be verified in the build review.

## Bottom line

Build the eligibility part of S0 (C6 with C3a/C3b, and C4 with its own timer) after fixing P0-1 and P0-2; keep C1/C2 as the denominator with the units and kill bar rewritten (P1-1, P1-3); gate C5 behind an unperturbed control and the same-site sample (P1-2, P1-4); defer C3c. Do not build this to chase decode CPU or the streaming hitch: existing logs already show decode is sub-millisecond per request and the route hitches are 2x to 15x the frame and much larger than any decode saving.