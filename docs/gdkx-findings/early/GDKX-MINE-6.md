# GDKX-MINE-6: documented semantics (frame pacing, sample mask, memory types, FidelityFX) -> dev.20 code
Kit: GDKX 10.0.26100.9661 (archive.org item [kit-dir]). Read-only research; facts paraphrased, no SDK text copied.
Source: Files/[kit-dir] (9041 .md members, fetched per member; the CHM form holds the same docs)
and Files/[kit-dir] (sample readmes). Local copies: [kit-dir] (doc and sample copies, outside every repo).
D = doc member (cited as [kit-ref:] markers); S = work\build-0.2.0-dev.20\crates\victory-gpu\src.
Supersedes GDKX-MINE-5 sec.3 "no depth contract in headers": the docs DO define depth (item 1.1).

## 1. Frame pacing / present / sync
1.1 SetFrameIntervalX PeriodInIntervals (D: [kit-ref:280507b5]; [kit-ref:d9db9f60])
  - Period = intervals from a frame's origin to its display = pipeline depth. Valid 1..4 (else E_INVALIDARG). The CPU may get Period-[REDACTED: kit text]. Doc example: Period 2 = record/submit frame n+1 while GPU runs n; work on n+2 is held until frame n has
    COMPLETED on the GPU AND FLIPPED.
  - Deadline: a frame not presented by the end of interval (origin + Period-1) holds the NEXT frame's origin until the late frame is presented and flipped.
  - Returns S_FALSE when the new interval waits for the next ORIGIN ScheduleFrameEventX; changes after the first apply at the next flip.
  -> S frame.rs:101-105 `set_interval` drops `_period`. Implication: the title tells us its own run-ahead budget; log it (one info field) and use it.
1.2 WaitFrameEventX(ORIGIN) (D: [kit-ref:f03dc5b6]; [kit-ref:8bee4177])
  - The origin wait is THE throttle. An origin is signalled (new token) only if [REDACTED: kit text] their
    deadlines (1.1) have not yet passed. Timeout -> S_FALSE; GPU hang -> DEVICEREMOVED (i.e. the origin depends on the GPU reaching earlier PresentX).
  - PROCESS_TOKEN_ON_TIMEOUT: token is issued early, but PresentX with that token blocks until the real origin.
  - Ancillary list: up to 63 events, any/all (WAIT_ALL).
  -> S frame.rs:332-380 `wait` releases by our clock tick only (and at once with interval 0 / UNCAP). It never looks at GPU completion or flip.
     So today the title's documented "frame N-Period done + flipped" guarantee is not given at origin.
1.3 PresentX (D: [kit-ref:c9a4726e]; [kit-ref:1d349b31])
  - Every token from WaitFrameEventX must be ended by exactly one PresentX, in order, no drops/reorder. Persisting a plane = same resource + same token again.
  - Default PresentX BLOCKS until the given resources finished their earlier presentation (still shown/queued); DO_NOT_WAIT returns
    WAS_STILL_DRAWING instead. This applies when Period exceeds the swap-pool size. Display resources cannot be freed while shown/queued.
  - IMMEDIATE flips after already-queued entries and also triggers the next origin at once; threshold flips (ImmediateThresholdPercent) only if that origin time passed.
  -> S queue.rs:914-918 `present` ignores `_parameters` (flags) and token; lane path behind.rs:1099-1112 waits `frames_most()` (behind.rs:906, default 1) presents SENT.
1.4 ScheduleFrameEventX (D: [kit-ref:c5a8bfb3]; [kit-ref:73ead628])
  - ORIGIN offset in the interval = CPU throttle point; titles tune it from GetFrameStatisticsX each frame (target offset = Period*Length - measured - margin).
    VBLANK/FLIP events are notifications only, may fire more than once per interval. Must be re-scheduled after every SetFrameIntervalX.
  -> S frame.rs:181 `schedule` no-op; frame.rs:498 `statistics` returns 0 entries. With no stats the title cannot move its origin: harmless, but a
     title that adapts would keep its initial offset. Doc sample queries the token from 2 intervals back ("flip guaranteed").
1.5 Token (D: [kit-ref:eddba78c]): opaque, system-made, 0 = null, deliberately semi-random between runs.
  -> S frame.rs:380-386 consecutive count: fine (title must not depend on value).
1.6 ExecuteCommandLists2X(token, flags) (D: [kit-ref:9abd9f6e])
  - Token = the frame this submission contributes to; flags alter kickoff only; graphics queues only.
  -> S queue.rs:694 `execute_x` drops token. Implication: free, exact frame attribution of every submission for the lane (no guessing frame ends).
1.7 Signal2X (D: [kit-ref:01c00101]; [kit-ref:33332032]; [kit-ref:3f277511])
  - Top-of-pipe params are IGNORED by the platform itself (use WaitX). Bottom-of-pipe params = which caches/engines to flush (+ optional L2 range) when
    the fence is written; "none" is allowed. Whitepaper: bottom-of-pipe alone means work done, NOT memory writes visible; flushes make them visible.
  -> S queue.rs:699 `signal2_x` drops both: correct for top-of-pipe; for bottom-of-pipe our signal (behind.rs:1081 + host.rs:5788 late_signal = prep + card
     done + landed) is a superset of any flush mask. Keep.
1.8 SetMaximumFrameLatency (D: [kit-ref:462c974b]): DXGI queue depth, default 3, 1..16.
  Not the D3D12X present path (no swap chains on Game OS per 1.1 doc). Not needed.

### Memory-reuse contract based on frames (answers GDKX-MINE-5 item 4 "unsafe class")
- YES, documented: the origin throttle + PresentX blocking are the platform's frame-based reuse guarantee. At origin N (Period P) the title is entitled
  to assume frame N-P has finished on the GPU and flipped (1.1/1.2), and that a swap resource it passes to PresentX is no longer shown/queued (1.3).
  A title may therefore reuse per-frame buffers indexed by frame%P (CPU writes into memory frame N-P's GPU work read, or CPU reads of frame N-P's GPU
  output) with NO fence. Our side:
  - CPU overwrite of N-P inputs: safe while the lane has PREPARED (snapshotted) frame N-P before origin N. Today Present N returns once N-1 is sent
    (frames_most=1), so with P>=2 inputs are covered.
  - CPU read of N-P GPU outputs (readback/exposure/occlusion/streaming feedback): NOT guaranteed today: with frames_most=1 the title can start frame
    N+1 while N-1 is still on the card (sent != landed). On console with P=2 it could not. Same class gets worse at frames_most=2.
- Design rule for frame-ahead: release WaitFrameEventX(ORIGIN) for frame N only when present N-P has LANDED (card done + copy-back), P = title's
  PeriodInIntervals; deadline miss -> hold origin until the late present landed (1.1). Then frames_most may be raised to P-1 "landed" safely; any
  depth beyond P-1 is outside the title's contract.

## 2. OMSetSampleMaskX (D: [kit-ref:a166f269])
- 64-bit mask = 16 sample bits for each of the 4 pixels of a 2x2 quad; overrides the PSO's sample mask (PSO mask applies the same to all 4 pixels).
- Binding a new GRAPHICS PSO with SetPipelineState resets the mask to the PSO's; the doc tells titles to call it after every SetPipelineState.
  Nothing about compute PSOs resetting it.
-> S draw.rs:1537-1539 set_sample_mask, 1555-1566 bind_pipeline (graphics bind clears override, compute keeps), test draw.rs:6405: CONFIRMED (dev.17 assumption right).
   draw.rs:1545-1552 pixel_mask reads sample-0 bit per pixel: right for 1x targets; an MSAA target would need all 16 bits per pixel.

## 3. Memory types (D: [kit-ref:659a9520]; [kit-ref:2ab7229e];
##    [kit-ref:0238014e]; [kit-ref:0c95a724])
- XALLOC memtypes: 0 heap cached (no GPU); 1 graphics WC; 2 WC GPU-read-only; 3 cached + GPU coherent ("onion"); 4 cached, GPU non-coherent,
  GPU-read-only ("cached garlic"); 5 command buffer WC; 6 command buffer cached coherent; 7 physical cached; 8 physical WC; 9 physical uncached;
  0xA GPU-uncached ("fence writeback memory", CPU cached + GPU coherent); 0xB shader code read-only; 0xC indirect-args WC, GPU executable.
  -> S allocclass.rs:91-103: is_wc {1,2,5,8,0xC} matches. is_gpu_read_only {2,4,5,6,0xB,0xC}: 2/4/0xB explicit; 5/6 from the Xbox One era table
     (command buffers GPU-read-only); 0xC is only "GPU executable", not stated read-only -> if the title writes indirect args from the GPU into 0xC,
     our copy-back skips them (stale args). Low risk, worth one counter.
- WC ("garlic"): CPU uncached + write-combined, GPU non-coherent (fast bus). CPU writes need a write barrier and the GPU range flushed before GPU use.
  CPU READS of WC are legal, just uncached/slow. The docs say outright that on GDK every CPU read of a GPU-visible descriptor heap is an uncached
  WC read (the old cached read-only alias was removed); RTV/DSV heaps are always CPU-cached.
  -> Our measured title WC reads are EXPECTED behaviour (descriptor heaps first suspect). Implication: WC ranges are not write-only; any copy-back into
     WC must stay readable/correct; and GPU writes to WC need only be visible to the CPU by the fence/flush the title waits on (late_signal, host.rs:5788).
- Onion/coherent (3, 6, 0xA): GPU snoops CPU caches one-way; GPU caches still need flushing for either side's writes. 0xA is where fence/bottom-of-pipe
  values land for the CPU to poll -> copy-back of these must be prompt (host.rs ~5813 late_met path).
- Cached non-coherent (Series supports 3 variants): title must flush CPU+GPU caches around use; docs warn of corruption if misused.
- PAGE_WRITECOMBINE / PAGE_NOCACHE fixed at reserve, ignored on later commit ([kit-ref:0c95a724]). PAGE_GRAPHICS_COHERENT 0x20000,
  PAGE_GRAPHICS_NOCACHE 0x40000 (Series only). -> check that allocclass.rs:121 of_virtual takes wc/nocache from the RESERVE call, not a later commit (not verified here).

## 4. FidelityFX / upscaler (D: the sample readmes of the FSR super-resolution, AMD_FSR and FSR3 frame-interpolation
##    samples in the kit's samples archive; no platform-requirement page in the docs zip)
- On Xbox FFX ships as amd_fidelityfx_loader_xbox.dll with a custom D3D12X backend; FSR3.1.4 / FSR4 (Full/Lite) samples; FSR4 needs GDK Oct 2025+.
- Temporal requirements: jitter every frame from GetJitterPhaseCount(render, display) applied to projection; MVs unjittered (or jitter-cancellation flag);
  reset on camera cut / scale change; sampler LOD bias set for the ratio (FSR4 sample: -log2(scale) - 1.0; FSR2: own formula); reactive and
  transparency & composition masks recommended for particles/transparent/alpha content (FSR4 does not require them).
- Frame generation on Xbox: title sets frame interval AND period for FI, presents through ffxPresentX callback, and calls ffxWaitForPresentX before
  WaitFrameEventX(ORIGIN); frame ID must step by exactly 1 per frame or FI resets.
-> S streamline/plan.rs:243 (jitter), :258 (reset), :261 (MV jittered flag), streamline.rs:1072 (reactive -> DLSS bias-current-colour),
   streamline.rs:987 (transparency mask not passed). Leaf-flicker implications: (a) the title's LOD bias is tuned for ITS FFX ratio; if our DLSS mode's
   ratio differs, foliage mips are off -> shimmer; (b) the title's T&C mask (alpha-tested/transparent foliage) is dropped; (c) a reset/jitter phase
   mismatch also shows as flicker. Check (a) and (b) first; all are code reads, no run needed to confirm the inputs.

## Key facts that change designs
1. Depth is documented: PeriodInIntervals (1..4) = title's run-ahead budget, CPU <= Period-1 frames ahead; we drop it (frame.rs:105). Log it first.
2. Origin wait is the platform throttle and implies frame N-Period done on GPU + flipped; ours releases by clock (frame.rs:332). Frame-ahead must gate
   ORIGIN on "present N-Period landed", not raise frames_most blindly.
3. MINE-5 "unsafe class" is real and documented: frame%Period buffer reuse without fences is legal for titles. Today frames_most=1 "sent" lets the
   title start N+1 while N-1 is on the card: stale GPU readbacks possible even now.
4. ExecuteCommandLists2X token marks each submission's frame (queue.rs:694 drops it): exact lane frame boundaries for free.
5. Signal2X top-of-pipe ignored by the platform; our full-completion signal is a valid superset. OMSetSampleMaskX graphics-PSO reset: confirmed.
6. CPU reads of WC are expected (descriptor heaps are WC on GDK); WC must stay readable; memtype table confirms allocclass except 0xC read-only guess.
7. Upscaler: title LOD bias for its FFX ratio + dropped transparency mask are the documented flicker-relevant inputs on our DLSS path.
