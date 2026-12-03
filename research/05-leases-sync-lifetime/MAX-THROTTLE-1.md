# MAX-THROTTLE-1: frame throttle on card completion: kit, gap, why drain 2 differs from fever's gate, design, run (2026-11-30)

Read only. Tree `W\build-max-aliasprotect` (ec5e81c45). No edits, no cargo, no game. Kit: GDKX 10.0.26100.9661,
`[kit-dir:52e6d8ab]`; docs root `[kit-docs-root]/`
(`KIT\` below). Everything is in my own words. S = `build-max-aliasprotect\crates\victory-gpu\src`.

## 1. Kit answer (question 1)

**When the origin wait may return.**
- An origin wait hands out a new token (S_OK) only when the earlier frames have finished on the GPU and reached the display, or while
  their display deadlines are still ahead (`[kit-ref:f03dc5b6]`,
  Remarks, the throttling bullet).
- The deadline comes from the period P (1-4) of `SetFrameIntervalX`. A frame that starts on one interval is due at the end of the
  interval P-1 later. If it misses that, the next frame is held until the late one has been presented and flipped
  (`[kit-ref:d9db9f60]`, Remarks, the period and deadline paragraphs).
- In practice: origin N+P cannot be signalled before frame N has finished on the GPU and been flipped. The kit's sample says it
  directly for P=2: frame n+2 is held until the GPU has finished frame n and flipped it
  (`[kit-ref:280507b5]`, the SetFrameIntervalX comment in "Example code"). The same page
  says the CPU may run P-1 frames ahead ("High-level workflow", Initialization).
- **Early start.** With `PROCESS_TOKEN_ON_TIMEOUT`, a wait that times out still hands out the token, and the title may build the frame
  early. That frame's `PresentX` then **blocks until its origin is really signalled** (`waitframeeventx.md`, Remarks, the exemption
  bullet; `[kit-ref:8bee4177]`).
- The flip event fires when presented planes are flipped (`[kit-ref:73ead628]`).
- A present is processed by the GPU in queue order, behind the frame's own work. Two places show this: the device-removed return
  ("a GPU hang prevents processing a previous PresentX") in `waitframeeventx.md`, Return value; and the GPUProcessTime vs
  GPUWriteCompleteTime check in the frame-scheduling sample. So a flip of frame F implies F's GPU work has finished. That is my
  inference from those lines; no page says it in one sentence.

**When PresentX blocks.**
- (a) Early token: until that frame's origin (above).
- (b) When a resource named in the planes is still queued for display or still being scanned out. It blocks until the earlier
  presentation is done, unless `DO_NOT_WAIT` is set, which returns WAS_STILL_DRAWING instead. This bites when the period is larger than
  the swap pool (`[kit-ref:c9a4726e]`, Return value;
  `[kit-ref:1d349b31]`, DO_NOT_WAIT).
- Otherwise it only queues. Frames must be presented in token order. The flip happens at the scheduled vblank, or at once within
  the immediate threshold (`presentx.md`, Remarks).

**What the title can assume about memory the GPU read in frame N.**
- The console keeps one copy of every byte and versions nothing. The title must fence the end of GPU access and wait for that fence
  before it reuses or frees memory (`[kit-ref:f1533fe9]`, General differences, the
  resource-destroy bullet). Frequently updated data is double-buffered (`[kit-ref:0238014e]`,
  map types; MAX-DRAIN-1 s1.4).
- Without its own fence, the title may treat frame N's memory as free only after one of these:
  - a **signalled** (not early) origin N+P;
  - the flip of N (inference above).
- Anything newer needs the title's own fence.

**This title** (run 20261129-123909, "frame event use" lines; `frame interval title=16.667ms period=3`):
- It schedules ORIGIN and FLIP at offset 0.
- It polls ORIGIN with time-out 0 and `PROCESS_TOKEN_ON_TIMEOUT`, so the origin never blocks it.
- It blocks on FLIP with an infinite wait.
- It reads statistics.
- It signals a queue fence right after each Present (timeline 20261129-092751, `timeline.140.json`: one "the title's queue Signal"
  after every Present).

So on the console, with P=3, the title may build and write frame N+1 while frames N-1 and N are still on the GPU. Its present of N+1
waits only for origin N+1, which needs N-2 finished. Whatever N-1 and N still read, the title guards with its own fence or not at all.
**The console does not promise "frame N is finished when frame N+1 starts."**

Kit silent: whether a flip event that happened before the wait is latched; which thread waits on which event; how many lists may be in
flight; host shadow copies and landings.

## 2. Ours: the path and the gaps (file:line)

| Kit point | Ours | Gap |
|---|---|---|
| Period P sets the throttle | `frame.rs:101-136` `set_interval`: the period is only logged (`:120-123`, "logged, not yet used") | period ignored |
| ScheduleFrameEventX offsets | `frame.rs:184-192` no-op | offsets ignored |
| Origin signalled on past frames' GPU completion + flip, or deadline | `frame.rs:335-403` `wait`: sleeps to the next clock tick (`next_tick` `:216-237`). With interval 0 (`VICTORY_FRAME_UNCAP=max`, `Play-max-batch8.cmd:89`) **every wait returns at once** (`:223-227`). The token is the origin count (`:382-390`), and the time-out token is honoured. | no GPU or landing condition at all |
| Flip = frame flipped (GPU done) | Same `wait`; FLIP only sets `FLIPPED` (`:370-372`). `before_present` (`:488-502`) is a clock hold, run on **victory-submit** inside `present_planes` (`host.rs:14675`) | the flip never waits for the card |
| PresentX blocks for an early token / a busy swap resource | `queue.rs:1028-1149`: tokens and flags are ignored (GDKX-MINE-5). The lane path pushes `Job::Present` (`queue/behind.rs:1203-1218`) and waits `wait_presents(frames_most())` (`behind.rs:253-258`; `frames_most` = `VICTORY_SUBMIT_FRAMES`, 1, `:1006-1012`) | present N returns once present N-1 was **handled by victory-submit** (prepared and sent), not when the card ran it |
| (none) | Drain level 2: `drain::gate` at the end of the present (`queue.rs:1141`, `host/drain.rs:124-143`) waits until frame F-1 has landed (`host.rs:6238-6252` `wait_landed`), using marks recorded when the present is sent ahead (`host.rs:14615-14622`, `execute_own_marked` `:9405-9436`) | gates the present's **return**, not the frame's start |
| Statistics | `frame.rs:505-517` returns none | - |

**Net:**
- Nothing ties the title's frame start to the card. With UNCAP=max the only brakes on the title are:
  - `wait_presents(1)` at the present;
  - `SUBMIT_DEPTH` 64 (room in the line);
  - indirectly, victory-submit's cap on lists in the air.
- Data on how far ahead it runs:
  - fever308 measured depth 2 (title frame minus the frame the card had finished) at caps 32 and 64.
  - exp/frame-origin (60d4faf7d, kit rule "origin N waits until present N-P has landed", P=3, cap 32): 0.00 ms held, at most 1 frame
    in flight (WORKBOARD 15:10, 29 Nov).
- **So for this title we are already inside the kit's period-3 bound.**

## 3. Why drain 2 still stretched and fever's gate was clean

**Where each one blocks.**
- **Drain 2** blocks the render thread **at the return of present F**, until F-1 has landed.
- **fever308's gate** ("title frame event N waits for card completion of N-1, the fence of the submission carrying N-1's present",
  `scout-applied\2026-11-29_1820_github-relay.md`) blocks **the frame event that starts the next frame**.
  - Depth went 2 -> 1.
  - Clean at 64 (4090).
  - Their gate 3 ("N-1 present fence passed") was clean too. Their fences signal at landing as ours do, so that is "landed".
  - Gate 4 ("N-1 present sent") was not clean (`2026-11-29_2121_github-relay.md`).

**What the title does between those two points** (timeline `bvh-runs\20261129-092751-...\timeline.140.json`, dev.20, cap 32,
UNCAP=max):
- The render thread (29564) is blocked inside Present for 29-36 ms each frame.
- **Inside that block, 8 title threads record 172-194 list Resets/Closes**, in the first half to three quarters of it. Another 107-121
  follow after it returns.
- The first ExecuteCommandLists of the next frame comes 5-15 ms after the Present returns.
- So the title's next-frame CPU work starts before the current present returns. The 8 workers record the next frame's lists, and
  fever's ring watch counts its per-frame buffer writes: 53-63 changed ranges between event N and N-1's completion at 64, against 1-2
  at 32.

**What each gate therefore holds back:**
- **Drain 2** holds nothing of the next frame, which is already running when its gate starts. While it waits, and after, two things
  happen while frame N's flights (sometimes also N-1's) are still on the card or not yet landed:
  - (a) the title writes frame N+1 data into title memory;
  - (b) victory-submit prepares N+1's submissions. That means refreshes, merges of title bytes under flights' writes
    (`shadow.rs:5197` `merge_under_writes`, via `stale_under_flights` `host.rs:4533-4572`), and the once-per-origin heap pass
    (`draw.rs:2734-2758`).
  - Hence "fast but stretches": 40-42 ms, with the title held 11.85 ms per present and still stretching.
- **Fever's gate** holds the frame start. No title write of N+1 and no N+1 submission exist until N has landed, so neither (a) nor (b)
  can meet N's flights. Drain 1 removes the same overlap from our side (all flights settled before N+1's first submission) and is
  clean too.
- Gate 4 failing locates the hazard between "N's present sent" and "N landed". It is the flights' execution and landing, not our
  order of preparation.

**Against the kit:**
- The console lets this title do (a): P=3, origin polled with token on time-out, its own fence after every present (s1). So fever's
  gate is **stricter than the console by about one frame**.
- The state that breaks is therefore ours, not the title's. It is something that title writes or our N+1 preparation touch while N's
  flights are unlanded.
  - Fever's pointer: title bytes merged under writes of flights in the air, in mid-size buffers bound Read (ids 3631, 1502, 1523):
    0 at cap 32, 16-22 MB/s at 64.
  - Our two "more card-side copies" switches made it worse. `PICKED_WRITES=1`, and `CARD_ALL=1 WINDOWS_OWN=1` (run 105053, worse at
    256). More bytes are taken from title memory at preparation while older flights that write the same copies are unlanded.
- Inference, not proven: it fits every row of the stretch matrix. Nothing in it is a kit rule.

**Corollary for the requested design:**
- "The title cannot start N+P-1 before N finished" with P=3 is depth 2. That is what we already run (fever: depth 2), what
  exp/frame-origin enforced (held 0.00 ms), and what drain 2 approximates.
- **A kit-literal origin throttle cannot remove the stretch.** It is a conformance fix. The design below keeps it (level 1), and adds
  the gate that the data says is clean (level 2) and a narrower one that should keep speed (level 3).

## 4. Design: `VICTORY_FRAME_THROTTLE`, live `frame_throttle` 0|1|2|3, default 0

Shared machinery, all keyed by **presents issued** (`queue.rs` `FRAMES`), never by tokens (the exp/frame-origin rule: no deadlock if
the title presents more or less often than it waits):

**Marks.**
- `drain::Marks` (`host/drain.rs:76-111`) becomes per frame and exact: `(frame, present_mark, writer_mark)`.
- `present_mark` is what `execute_own_marked` already returns. It is recorded at `host.rs:14620` whenever the present flies, at every
  drain level.
- A present done synchronously, or one with no host texture, records `Landed` (nothing to wait for).
- `writer_mark` is new: `LAST_WRITER_MARK`, the landed-items mark of the latest flight pushed with non-empty `back` or
  `texture_back_ranges`. These are flights that write title memory and land it. It is taken where flights enter the line
  (`execute_own_marked` `host.rs:9418-9430` and the `send_late` push). The value at present-sent time is stored with the frame.

**The wait.** `throttle::until(frame, which, most)`:
1. Wait until victory-submit has handled present `frame`: a timed variant of `Lane::wait_presents` (`behind.rs:253`), or immediate
   without the lane.
2. Look up the exact mark.
3. Call `host::wait_landed(mark, rest)` (`host.rs:6238`).
4. The bound is `MOST` = 250 ms; give-ups are counted.
- It waits on the title's thread and holds no lock of ours, as `drain::gate` does. Landings take neither the submission lock nor the
  title's.

**Level 1, kit literal (conformance; expected: no origin hold, full speed, stretch).**
- `set_interval` stores P (1-4, clamp; unknown = 3, the logged value).
- Origin for the title's next frame N (= presents issued + 1) is **signalled** when frame N-P has landed. When it is not:
  - a blocking wait waits, up to its time-out;
  - a poll returns S_FALSE;
  - with `TOKEN_ON_TIMEOUT` the token is still given and frame N is marked early. Its `PresentX` (`queue.rs:1028`, before the push)
    then blocks until N-P has landed: the kit's early-present rule.
- FLIP returns once the latest present issued before the wait has landed: the flip of the newest presented frame. If none is
  outstanding it returns at the clock tick as today (no deadlock; counted "flip with nothing to flip").
- The clock still applies on top when an interval is set.

**Level 2, frame start, fever308's recipe whole (expected: clean, about cap-32 speed).**
- Every ORIGIN wait first calls `until(presents_issued, present_mark)`: the newest presented frame must have landed.
- It ignores the title's 0 ms time-out (deliberately stricter than the kit), and only then hands out the token with S_OK.
- FLIP as level 0.
- Nothing else changes:
  - the present still flies;
  - victory-submit and the card keep overlapping inside the frame (cap up to 256), and N's tail beyond the title's present;
  - `wait_presents(1)` stays.

**Level 3, frame start, writers only (the speed variant; expected: clean if s3 is right).**
- Same hook, but it waits for `writer_mark` of the newest presented frame instead of its present mark.
- The title starts N+1 as soon as N's last flight that **writes title memory** has landed. N's read-only tail (post-processing into
  host textures, the present copy) keeps flying under N+1's title work and our N+1 preparation. The console allows that overlap; it
  has no landing at all.
- If every flight of N writes title memory back, level 3 equals level 2. The counter shows it.

**Live switching.**
- 0 -> 2/3 starts from the current frame. Marks are recorded at every level, so there is no catch-up stall.
- Any level -> 0 wakes waiters: they re-read the level on every 1 ms wake-up.

**Counters, one frame line, always on (atomics, lean exe too).**
`frame throttle per frame (VICTORY_FRAME_THROTTLE=x, period P): origin waits O, held H ms (most M), given up G; early presents E held
X ms; flip waits F held Y ms, with nothing to flip Z; presents issued - landed at origin mean/most; writer mark behind present mark at
origin: lists L / ms; origin waits before the previous present was called B`. Plus, once per run, the thread ids of the first origin,
flip and present calls, and the mean ms from flip return to present call. Those answer where the title's flip sits.

**Invariants.**
- I1 (levels 2/3): when an origin wait returns, for any time-out or flags, the newest present issued before it has landed (2), or its
  last title-memory writer flight has landed (3). Exception: `MOST` passed, which is counted.
- I2 (level 1): origin N is S_OK only if N-P has landed. An early token's `PresentX` does not return before that.
- I3: the throttle never waits while holding a lock of ours. It never waits on victory-submit's thread or a landing thread.
- I4: counting is by presents issued. A present not yet handled by the lane is waited for (bounded) before its mark is read. Every
  title present records exactly one mark (sent-ahead or `Landed`).
- I5: level 0 behaves exactly as today. `loading_gate`, `before_present` and the FLIP_HOLD path are unchanged.
- I6: landed marks are monotonic (the relay lands in line order), so waiting for a mark covers every earlier flight.

**Unit tests (fake GPU timeline; no Host or D3D12: the throttle takes a `Source` trait with `issued()`, `handled(frame)`,
`mark(frame) -> Option<Mark>`, `landed()`, `wait(mark, deadline)`).**
- `origin_never_returns_before_the_newest_present_landed` (level 2): presents 1..k. A time-out-0 poll with TOKEN_ON_TIMEOUT blocks
  until the fake card lands k. The token is handed out only after.
- `writers_only_waits_for_the_last_writer_flight` (level 3): flights W R W R R P per frame. The origin returns after the second W lands,
  while R R P are still in the air.
- `kit_origin_follows_the_period` (level 1, P = 1..4): S_OK if and only if N-P landed. A poll gives S_FALSE. With the flag, the
  token is early and the fake `PresentX` blocks until N-P lands.
- `flip_is_the_newest_presented_frame_landing`, and `flip_with_nothing_outstanding_falls_back_to_the_clock` (no deadlock).
- `a_present_not_yet_handled_is_waited_for_first`: the mark appears late. The origin does not use the previous frame's mark.
- `random_timelines_never_return_early`: 2,000 seeded timelines with random landing delays, title loops (poll, flip, present, worker
  writes) and lane lag. At every origin return, check I1/I2 and that no give-up happened unless the fake card stalled more than 250 ms.
  30 s watchdog.
- `a_stalled_card_gives_up_after_250_ms_and_counts_it`; `switching_live_to_0_releases_a_waiter`;
  `level_0_is_the_clock_as_before` (the existing `waits_end_on_ticks_and_count_frames` unchanged).

**Expected speed kept.** The 64 gain is A 32 -> B 64: about 46 -> 38-42 ms at ~6-7k draws, card wait 12-14 -> 1-2 ms.
- **Level 2: about 0-10% of the gain (0-1 ms), roughly cap-32 speed.**
  - fever 4090: C 64+gate was 75-79 ms against B 67-69 and A 74-75; 512+gate equalled cap 32.
  - Ours: the hold moves the in-frame cap waits (10-14 ms at 32) to the frame start. Drain 2 held 11.85 ms for N-1. Level 2 waits
    for N, which is later. Victory-submit then idles until N+1's first submission, about 5 ms after the start (timeline).
  - Drain 1 (50-56 ms, 14.3 ms drain) is the upper bound.
- **Level 3: 0-60%, central guess ~40% (about 3 ms at 64, +0-1 ms at 256).**
  - It returns the part of level 2's hold that lies after N's last title-memory writer. If the copy-back writers (skinning compute,
    read-backs) end about two thirds into the frame, about a third of an 8-12 ms hold comes back.
  - Low confidence. The "writer mark behind present mark" counter measures it directly.
- **Level 1: ~100% (no origin hold at P=3; a flip hold like drain 2's, hidden behind victory-submit). Expected to stretch.**

## 5. The deciding run (one session, ~5-6 min)

**Build.** The throttle on top of the current batch tip (exp/max-batch9 once merged, else aliasprotect ec5e81c45). Stack it with the
batch's other independent items.
- Launcher: the batch launcher with `set "VICTORY_FRAME_THROTTLE=0"` and `set "VICTORY_LATE_WAIT_LISTS_UNLOCK=1"` written **after the
  wipe line**.
- Warm cache, free-roam save, flight_capture 0, present_drain 0.

**Spot.** Stretch spot (-2029.14, -5326.99, 5.98), camera on the shop front, about 7.6k draws. Settle 8 s after every flip. ms at
matched draws with the walk sampler (`sample3.py`; use us/draw if draws differ by more than 5%).

**Phases** (live `set_switch`; caps are `late_wait_lists`, x2 in the air with SETTLE_ROOM):

| | cap | frame_throttle | Question |
|---|---|---|---|
| A | 32 | 0 | baseline ms |
| B | 64 | 0 | must stretch (proves the spot) |
| C | 64 | 2 | fever's recipe in our tree: clean? ms |
| D | 64 | 3 | writers only: clean? ms vs A/C |
| E | 256 | 3 (2 if D stretched) | clean at 256? ms |
| F | 64 | 1 | kit literal: stretch? flip held ms (where the flip sits) |
| G | 32 | 0 | baseline again |

**Lines to read.**
- The throttle line: held ms, given up (must be 0), writer-vs-present gap, B count, thread ids.
- FETCH_CHECK "not what their flight ended with" (fever's log stretch meter: ~0 in clean phases).
- Lists-in-the-air and card-wait lines; `tables asked, N refused` = 0.

**Readings.**
- D or E clean by the user's eye, and at least 2 ms under A at matched draws: **keep level 3** (at 256 if E is clean). That is the
  stretch fix with most of the speed.
- C clean, D stretches: the state needs N's read-only tail landed too. Level 2 stays diagnostic only (cap-32 speed). Next: a
  submit-side variant, where victory-submit holds N+1's refresh or merge of a copy only while an older frame's flight that writes it is
  unlanded, and the title runs free.
- C stretches: fever's result does not carry over to our tree. Keep cap 32.
- F clean: the kit flip alone is the fix (cheapest). Keep level 1.

**STOP-RUN** once C, D and E each have an eye verdict and a ms number (F only if there is time). Stop at once on give-ups above 0
for more than one line, a hang over 1 s, black or garbage meshes, or a crash.

## Refute (independent), 2026-11-30

BUILD, with the amendments below (A1-A6). Read-only check. Every kit path reread in GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`).
Every file:line reread in `build-max-aliasprotect` (ec5e81c45). Logs: 20261129-123909 (frame event use), 092751 (timeline).
WORKBOARD 04:39-04:40 (drain matrix) and 15:10 (exp/frame-origin), scout-applied 1820/2121/1111.

**What holds.**
- Kit: the throttling bullet, the token-on-timeout exemption and PresentX blocking until the origin (`waitframeeventx.md`) are right.
  So are the PresentX return values and the DO_NOT_WAIT text (`presentx.md`, `[kit-ref:1d349b31]`), the FLIP event
  (`[kit-ref:73ead628]`), the sample's P=2 comment and its 0-ms polling loop (`[kit-ref:280507b5]`).
- Log: origin `wait kind=0 arg=0 flags=2` (token on time-out). FLIP `wait kind=2 arg=4294967295` (infinite). Period 3. Confirmed.
- file:line: all cited lines match (frame.rs 101-136/120-123/184-192/216-237/223-227/335-403/370-372/382-390/488-502/505-517;
  queue.rs 1028-1149 and 1141; behind.rs 253-258, 1006-1012, 1203-1216; host.rs 6238-6252, 9405-9436, 14615-14622, 14675;
  drain.rs 76-111, 124-142; host.rs 4533-4572; shadow.rs 5197; draw.rs 2734-2758). The mark is one global line count, so I6
  (marks only go up) holds.
- Deadlock: none found. `wait_landed` needs no lock the title thread holds. "Waits not met at a present" is 0.00 in the
  latest log (082429). Every wait has a bound.
- Speed: level 2 at about cap-32 speed agrees with fever (64+gate 75-79 vs 32 at 74-75). It costs less than drain 1 (50-56 ms).

**Problems, worst first.**
1. **A confound: frame-keyed passes on victory-submit (top problem).** Several once-per-frame passes run while victory-submit
   prepares submissions. They are keyed by the title's origin count `frame::current()`, not by the frame being prepared:
   - the heap pass, `draw.rs:2739-2742`. Its own shortcut note says title writes between lists of a frame are seen a frame late;
   - the picked-view turn, `picked.rs:282-287` (`PICKED_WRITES`, which made the stretch WORSE);
   - refresh_from_writers 2, `host.rs:10229` and `:10293` (stretched).

   With UNCAP=max the origin returns at once (`frame.rs:223-227`, token `:382-390`). Victory-submit runs at least one present behind
   (`behind.rs:1214`), and more at higher caps. So "frame N+1"'s pass can fire on frame N's last lists, and N+1's own lists then skip
   it. The title's N+1 bytes then reach the card one frame late: a one-frame stretch. At cap 32 the in-frame cap waits keep the title
   from running ahead, which would explain why 32 is clean. Fever's gate and levels 2/3 hold the origin until N has landed, and by
   then all of N has been prepared, so they **realign these passes as a side effect**. Drain 2 does not hold the origin.

   This fits the stretch matrix as well as s3 does. A clean C/D would then not show a card-landing hazard, and we would keep a gate
   that costs the 64/256 gain while a full-speed fix exists.
2. **Kit: level 1 misses the deadline rule.** `setframeintervalx.md` (Remarks, deadline paragraph): a frame that misses its deadline
   holds the **next** frame (N+1, not N+P) until it is flipped.
   - At the stretch spot, frames take 38-46 ms. At depth 2, the time from a frame's origin until it has landed is about 80 ms, past
     the 50 ms deadline (3 x 16.667). So every frame misses its deadline.
   - The kit then holds origin N+1 until N has flipped. With token-on-timeout, that means PresentX(N+1) blocks until N has flipped,
     which is what **drain 2 already does** (judged: stretched).
   - So s1 l.56 ("N-1 and N still on the GPU") is wrong here. "Fever's gate is a frame stricter than the console" holds only for the
     title's early CPU writes.
   - Level 1's "origin N needs N-P landed" is weaker than a config already judged. Phase F as written repeats a judged run, which
     CLAUDE.md forbids. The one kit element never tested is the title's **infinite FLIP wait**, and our flip is a clock tick. Nothing
     backs the forecast "level 1 stretches like drain 2": drain 2 never touched FLIP.
3. **Level 2 is not fever's gate whenever B > 0.** It is keyed by presents issued. If the title asks for origin N before it calls
   present N-1 (on another thread), level 2 waits only for N-2. That is one frame weaker than fever's "event N waits for N-1", and it
   gives no sign of this except the B counter.
4. **Hitches with DLSS frame generation.** Step 1 of `until` waits for the lane to *handle* present N. Handling includes the host's
   `swap_chain.Present`, the Streamline/frame-generation begin and end calls, and `before_present` (`host.rs:14664-14683`). The mark
   already exists at `host.rs:14621`, before all of that. So levels 2/3 add the host present's pacing block to every title frame.
5. **False stops.** gate_always=3 holds draws with no frame budget, up to 20 s (`perf.rs:1096-1099`), and loading or a cold shader
   cache can also stall the lane. Each such stall makes the origin give up after 250 ms, and the stop rule ("give-ups above 0 for
   more than one line") ends the run for nothing.
6. **The frame marks miss some flights.** Frame N's flights from another queue, held at an unmet wait, can enter the line after the
   present (MAX-DRAIN-1, lane barrier). Neither the present mark nor the writer mark covers them.
7. **Average ms hides sawtooth pacing.** Scout 1111 pick 1 showed a frame gate making pacing jagged that the mean did not show.

**Amendments (build all; one run).**
- **A1 (top).** Add a counter: per-frame passes that fired while victory-submit was still preparing an earlier present than
  `frame::current()`. Add a live switch `pass_frame=lane` that keys the heap pass, the picked turn and refresh_from_writers 2 by
  victory-submit's own frame (presents handled + 1; or the ExecuteCommandListsX token, `queue.rs:761`). New phase **B2 = 64,
  throttle 0, pass_frame=lane**, right after B. If B2 is clean, it is the full-speed fix and the gate is not needed.
- **A2.** Level 1 = FLIP only. The flip wait returns when the oldest presented frame not yet landed has landed (the console's next
  flip), and is logged with its thread. Drop the N-P origin, which is weaker than drain 2. Move F ahead of E and make it required.
- **A3.** Level 2: origin token T waits for the present whose plane token (`queue.rs:658-659`) is T-1. If that present has not been
  called and the present thread is not the caller, it waits for the call, with a bound. On the caller's own thread it falls back to
  the newest present issued.
- **A4.** Wait on the frame's mark being recorded (a condvar on Marks), not on the lane having handled the present.
- **A5.** Count give-ups during a pipeline hold or before LOADING_OVER apart from the others, and keep them out of the stop rule.
  Read FETCH_CHECK, P95 and the share of frames over 50 ms next to the mean ms.
- **A6.** Mark per frame token where ExecuteCommandListsX gives one, so another queue's late flights are covered.
