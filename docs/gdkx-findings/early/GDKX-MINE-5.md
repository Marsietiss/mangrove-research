# GDKX-MINE-5: present / frame pacing / fence semantics vs "title runs one frame ahead" (read-only; kit 10.0.26100.9661; facts only, no SDK text copied)
H = [kit-ref:bde48fb1]; S = work\build-0.2.0-dev.20\crates\victory-gpu\src; log = bvh-runs\20261129-092751-0.2.0-dev.20-timeline-series-s-play\victory.log.
CAVEAT: the header is declarations only (no prose on blocking or depth). What an API "promises" below comes from names/flags/params and our own code comments;
the real blocking contract is NOT verifiable from H. Tags: H = header, CODE = our code, LOG = run log, INFER = inference. Line numbers marked ~ are approximate.

## 1. Present / frame pacing API
| API (H line) | What the declaration says | Ours (S line) | Implication |
|---|---|---|---|
| PresentX(queue, plane count <=2, plane params, present params) H:21656; plane = token + resources + rects + colorspace (H:17595), present flags IMMEDIATE 0x1, DO_NOT_WAIT 0x2, PERSIST 0x4, no-VRR 0x8 (~H:17541) | each plane carries a frame-pipeline TOKEN | queue.rs:914 `present`: reads plane 0/1 resources only; `_parameters` (flags) and the token ignored. Lane path: queue.rs ~1004 -> behind::present (behind.rs:1099) | We never return "would block" for DO_NOT_WAIT; blocking is 100% ours. |
| FRAME_PIPELINE_TOKEN (u64, NULL=0) H:17455 | made by WaitFrameEventX, carried by ExecuteCommandLists2X(token, flags) H:21677 and by each plane | frame.rs:380-386 token = consecutive frame count; queue.rs:694 `execute_x` drops token+flags; signal2_x queue.rs:699 drops the sync params | Our token never ties a submission to a present; run-ahead is tracked only by call order in the lane (behind.rs). |
| SetFrameIntervalX(device, output, LengthUs, PeriodInIntervals, flags 60FPS_PLUS) H:22489 | PeriodInIntervals is the only parameter that can encode pipeline depth (our own comment: "how many intervals a frame may take to reach the display") | frame.rs:~106 set_interval: `_period` IGNORED | The title's requested depth is dropped. LOG: 6 "frame interval" lines, title=16.667 ms; period not logged. Add 1 log line of `_period`. |
| ScheduleFrameEventX(type ORIGIN 0 / VBLANK 1 / FLIP 2, IntervalOffsetUs, ancillary HANDLE list, flags DISABLE_SIGNAL) H:22496, 17462-17480 | offset inside the interval at which the event fires | frame.rs:181 `schedule`: returns S_OK, ignores all | No origin offset: the title's frame start is just when our WaitFrameEventX returns. |
| WaitFrameEventX(type, TimeOutMs, ancillary wait list, flags WAIT_ALL 1 / PROCESS_TOKEN_ON_TIMEOUT 2, *token) H:22503, 17483-17500 | blocks to the event or timeout, produces the token | frame.rs:332 `wait`: sleeps to the next tick of OUR clock; origin token on timeout honoured; FLIP wait lets before_present (frame.rs:485) skip its extra tick | The title's per-frame block is our clock, not our GPU. This run had interval 0 (VICTORY_FRAME_UNCAP=max, LOG "interval=0ns"): every wait returns at once, so Present is the only brake on the title. |
| GetFrameStatisticsX(token, types INTERVAL/EVENT/RENDER/PRESENT/DISPLAY/INPUT) H:22513, ~17690 | per-token render/present/display times, input origin time | frame.rs:498 returns count 0 | If the title adapts to measured latency it sees none. Not detected in log. |
| SetMaximumFrameLatency / Get... H:1481-1511 | DXGI PC swapchain latency | not on the D3D12X device path in S | PC API; the console title most likely uses token + period (INFER). |
| EnqueueSetEvent | the title's one is DStorage IDStorageQueueX1 (not a D3D12 frame/fence call) | victory-hle/src/modules/dstorage.rs:1662, honoured (LOG events_honoured=true) | Not part of run-ahead. |

### How our Present blocks today (CODE)
- Lane mode (behind::on): lists are detached at submit (behind.rs doc 1-45). Present pushes Job::Present into the lane line, then `LANE.wait_presents(frames_most())`
  (behind.rs:1109, 233). frames_most() = VICTORY_SUBMIT_FRAMES, default 1 (behind.rs:906): the frame before is SENT, this one may not be. So Present N returns when
  present N-1 was served: all of frame N-1 prepared and sent to the card, NOT finished by the card. VICTORY_SUBMIT_DEPTH default 64 (behind.rs:898, ~2 frames of submissions).
- So the title is already one frame ahead of the lane's send point. The measured 33 ms in Present (CRITPATH-1) is the lane being late (29 ms prepare + two cap waits "lists in the
  air", host.rs ~8949), not an extra "frame done" wait. A title that "runs one frame ahead" needs the LANE to start frame N's prepare earlier, not a different Present rule.
- Legacy path (no lane): Present settles all flights (host::settle_for_present, queue.rs ~930) = full sync per frame.
- LOG (level warn + a few modules): per-frame calls are not visible. Seen: 6x SetFrameIntervalX (title 16.667 ms), DStorage queue + EnqueueSetEvent. Run env: UNCAP=max, RELAY=2,
  LATE_WAIT_LISTS=32, LATE_WAIT=1 (host log). ASYNC_SUBMIT/THIN not in env.txt yet the victory-submit lane ran. GAP: no counts of WaitFrameEventX / ExecuteCommandLists2X / PresentX flags.

## 2. Fence semantics and memory reuse
- H: Signal2X(fence, value, bottom-of-pipe params, top-of-pipe params) H:~21665; WaitX(fence, value, top-of-pipe params) H:~21700; list-side Wait32BitValueX(address, comparison,
  reference, mask, flags) H:18984, Wait64BitValueX; Write32/64BitValueBottomOfPipeX(address, value, FLUSH, flags) ~H:18970. "Bottom of pipe" = the value lands after earlier work
  completed and the named flush was done (name-level; the FLUSH enum is the only precision). On console "fence/value seen" = GPU finished that work, CPU may reuse its memory.
- Ours: fences are counters (fence.rs:85 completed, :95 set_event_on_completion).
  * Queue Signal (lane): behind::signal (behind.rs:1081) = a job in the same line behind that queue's lists. When reached, those lists were PREPARED (refresh/copy of title memory read)
    and handed to the card; then host::late_signal (host.rs:5788) parks the fence behind the flights in the air and sets it when they are settled (card done + landed), or at once if
    none are in the air. => title-visible fence = prep done AND card done (a bit later than console, never earlier). behind.rs doc 20-33 states the invariant.
  * Wait32/64BitValueX: list.rs:2462 wait_for -> VALUE_WAITS; the queue holds the submission (queue.rs ~597-610) or host::late_met (host.rs:5813) when a flight's bottom-of-pipe write
    meets it. Values are written by the flights when the card ran them.
  * Queue Wait: behind::wait (behind.rs:1092) job in the line; CPU-written fence values are re-polled by the lane every ms.
  * Signal2X / execute_x ignore sync params and token: signal always = full completion. Conservative, safe.
  * SetEventOnCompletion with a null event settles first (fence.rs:106-110).
- Could the title running ahead overwrite memory our pending prep still reads? By class:
  1. Ring/slot reuse guarded by the title's own fence (upload rings, constants, descriptor heaps, allocators): SAFE at any run-ahead; the fence is set only after prep and card.
  2. Reuse guarded by frame token / flip count / "N frames later" with no fence: UNSAFE once the lane lags the title by more than the title assumes. Our origin/flip waits release
     by clock, not landing (frame.rs:332-371), and with interval 0 they never block. Today at most 1 present + 64 submissions (~2 frames) separate them: keep frames_most <= 1.
  3. Title CPU writes with no fence to memory our prep reads at prepare time (refresh fan-outs 4.7+3.5 ms/frame in the lane, CRITPATH-1; WC "alloc type 0x1" ~21 MB/frame, MINE-1):
     an overwrite between submit and prep is a lost update/tear. Only real overwrite hazard; detector = host "uncovered fill/copy" line, must stay ~11-13 KB/frame (CRITPATH-1 sec.2).
  4. GPU results the title reads back (queries, timestamps, readback heaps): fenced, fine; deeper pipeline only adds visual latency (streaming/exposure), INFER.

## 3. Latency/pipelining the title expects
- H has no global "frames in flight" constant. Count-like fields only: SetFrameIntervalX.PeriodInIntervals (H:22489), DXGI SetMaximumFrameLatency (PC, H:1481), PRESENT_PLANES_MAX 2 /
  VIEWS_MAX 8 (not latency), FRAME_STATISTICS (RENDER/PRESENT/DISPLAY/INPUT, with input OriginTime) which a title can use to measure its own latency.
- The title's own ring depth is not in H. Measure it: log (fence value - frame number) at each queue Wait/GetCompletedValue for one run (needs victory_gpu::queue/fence at debug).
- No default pipeline depth is stated anywhere in the header. Console norm (INFER): CPU frame N+1 starts at the origin event while the GPU still renders N, i.e. one frame ahead.

## Key facts for "title runs one frame ahead" (<=8 lines)
1. Headers give signatures only; depth lives in the title's fence rings + SetFrameIntervalX period, which we ignore (frame.rs ~106). Log `_period` first.
2. Present already returns when the PREVIOUS present was sent (behind.rs:906/1109, VICTORY_SUBMIT_FRAMES=1), not when the card finished; the 33 ms Present wait is lane lateness, so run-ahead means starting the lane's prepare earlier.
3. Fences/Wait32/bottom-of-pipe writes are set strictly after prep AND card (behind.rs:1081 + host.rs:5788): any fence-guarded reuse stays safe at any run-ahead; Signal2X/execute_x params ignored = conservative.
4. Unsafe class = reuse without a fence (frame-token/flip based): our WaitFrameEventX/flip release by clock (frame.rs:332), ScheduleFrameEventX no-op (frame.rs:181), GetFrameStatisticsX empty (frame.rs:498); beyond 1 frame ahead these must be tied to landing.
5. Only real overwrite hazard: title CPU writes without a fence between submit and the lane's refresh/copy read (8.2 ms/frame of refreshes); watch "uncovered fill/copy" (<=13 KB/frame).
6. Existing knobs: VICTORY_SUBMIT_FRAMES (default 1) and VICTORY_SUBMIT_DEPTH (64); 2 is the first value beyond today and is class-2 risk; judge by ms/frame, uncovered-bytes line, water/mesh frames.
7. Gap: no log evidence of the title's WaitFrameEventX/ExecuteCommandLists2X/PresentX flags or its period; one short run with frame=debug plus a period log line answers it.
