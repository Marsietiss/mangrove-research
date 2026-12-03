# MAX-PASSFRAME-1: once-a-frame passes keyed by their lists' frame, plus the flip/gate throttle (2026-11-30)

Branch `exp/max-passframe`, worktree `W\build-max-passframe`, from `exp/max-submitsplit` 17b1d9bab. Tip **f5b535f74** (one
commit, not pushed, no exe). Own target dir. No game run. Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`; docs root
`...\Microsoft [kit-docs-root]/` (`KIT\`). All kit points are in my own words.
S = `build-max-passframe\crates\victory-gpu\src`.

## 1. Kit answer: what is tied to the title's frame, what to submission order

**Tied to the frame token** (the identifier handed out by the origin wait):
- The CPU throttle. The origin wait gives the token, and the frame's present must carry it
  (`[kit-ref:280507b5]`, "High-level workflow"; `[kit-ref:f03dc5b6]`).
- Presentation. Planes are presented with their frames' tokens, in production order, with no drops and no reordering. One present
  ends one frame's token stream (`[kit-ref:c9a4726e]`, Remarks).
- Flip, vblank and origin scheduling, plus statistics and latency per token (`[kit-ref:bfd48dce]`,
  `[kit-ref:eddba78c]` Remarks).
- What the token is for: the frame-scheduling page's introduction says it lets the system relate throttling, input sampling,
  CPU [REDACTED: kit text] events to one frame. That is **identification and statistics**,
  not ordering.
- `ExecuteCommandLists2X` takes a token: the frame that this execute contributes to (`[kit-ref:88035654]`).
  Its flags only change how the work is kicked off (`[kit-ref:3865f3c8]`). Nothing in either page
  holds or orders work by that token.

**Tied to submission order:**
- Executing the lists, signals and waits.
- Processing the present: it goes behind the frame's work in its queue (MAX-THROTTLE-1 s1).
- Every read of memory: the card reads title memory when the list runs. The console keeps no copies and versions nothing; the
  title fences before it reuses memory (`[kit-ref:f1533fe9]`).

**The kit has no runtime pass that re-reads title memory "once per frame".** Our three passes stand in for "the card reads the
bytes when the list runs". So they belong to the frame of the lists they serve. In queue order, that frame is the present that
ends the lists, which is the frame the title would name on `ExecuteCommandLists2X`. **The origin count is the wrong key.** The
origin only throttles when the title may start a frame, and this title polls it with time-out 0 and token-on-time-out. With
UNCAP=max our origin returns at once (`S\frame.rs` `next_tick`), so the count runs ahead of the lists.

**Why I chose present order over the execute token:**
- Our `execute_x` (`S\queue.rs:761`) drops the token, and the title submits through it from one call site only.
- The heap pass is decided **before** submission (see s2), when no token exists yet.
- Present order is known for every list. It equals the token frame when the planes carry origin tokens. The new throttle line
  counts presents whose plane token is not an origin token, so this assumption is checked in the run.

## 2. Pass inventory (file:line at f5b535f74)

| Pass | Where decided, by which thread | Key at 0 (old) | Key at 1 (`lane`) | Active in batch launchers? |
|---|---|---|---|---|
| Heap pass | `S\draw.rs:2763` `heap_buffers`; gate at `:2797`. Decided where the list is **translated**: with `VICTORY_THIN=1`, on our `victory-list-*` threads, behind the title. The refreshes become steps of that list, run at its submission (`host\aside.rs`) | `frame::current()` swapped into `HostHeap::buffer_frame` | the list's own frame, `passframe::list_frame()`: presents issued when the title began recording it + 1. Set on the title thread in `Recording::new` (`S\list\thin.rs:214`) and carried to the translator (`:264`). One pass per frame per heap via `passframe::Gate` (8 frames kept), because lists of two frames are translated at once | yes (always) |
| Picked-view turn | `S\picked.rs:284` `declare`, at submission **preparation** (lane thread) | `frame::current()` | `passframe::line_frame()`: presents prepared in line order + 1 | only with `VICTORY_PICKED_WRITES=1` (off) |
| refresh_from_writers 2: frame of the marks | `S\host.rs:10918` `record_ahead_frame`; `:10940` and `:11026` `extend_ahead_for_frame`, at preparation | `frame::current()` | `line_frame()` | only with `VICTORY_REFRESH_FROM_WRITERS=2` (launchers use 1) |

**Correction to the refute.** The heap pass is not decided on victory-submit. It is decided on the translating threads, before
submission. The mechanism is the same: the title's origin count runs ahead of the lists being translated or prepared. When the
count steps in the middle of frame N's lists, the pass for "N+1" fires on N's last lists, and N+1's own lists then skip it.
The heap pass is the only one of the three that is on with the batch launchers, so **B2 tests the heap pass alone**.

**Left on the origin count on purpose.** These are windows of several frames, counters, or switches that are off:
- tabled windows: `descriptor/host.rs` `copied_tabled_in`, window 8; `descriptor.rs:478`;
- `memory.rs:978` (retry refused allocations once per frame);
- `copykeep.rs:623/663` (off by default);
- `indirect.rs:563` and `lazy.rs:977` (counters).

**Byte-identical at 0:**
- `passframe::heap_due(false, ..)` is the old `buffer_frame.swap(current) == current`. A test checks it against the old
  expression on 10,000 random inputs.
- picked and ahead keys at 0 are `frame::current()`.
- What is new at 0 is counting only: atomics, a tally mutex, and one `LINE` lock at each present for the mark.

## 3. Design

**A1 counters, one frame line, always on** (`S\passframe.rs` `line`, printed from `host.rs` `late_line`):
`passes once a frame (VICTORY_PASS_FRAME=x), per frame:`
- heap pass fired, and how many fired while the origin count was ahead of their lists' frame (and by up to how much);
- frames in line order that wanted the pass and got **none**, and frames that got it **twice or more**;
- lists prepared before their frame's pass;
- lists prepared in a frame other than the one they were begun in. This checks the `lane` key: it should be about 0;
- the same three numbers for the picked turn and for the from-writers marks;
- how far the origin count is ahead of the line at its presents (mean and most). This is the refuter's premise, measured
  directly.

The tally is taken at preparation, in `Host::submit` (`host.rs:10893`), from a per-list `passframe::Note` that is cleared at
reset. A frame ends at `present_prepared`: on the lane at `queue\behind.rs:896`, or on the title thread at `queue.rs:1203`.

**pass_frame / VICTORY_PASS_FRAME** (live, `0|1|alt`, default 0): keys as in s2. Registered in `perf::ALL` and in the mod menu's
`SWITCHES`.

**frame_throttle / VICTORY_FRAME_THROTTLE** (live, `0|flip|gate`, default 0; `S\throttle.rs`):

Hook: `frame.rs:350`, on the title's thread, before the clock. The clock still applies afterwards, and returns at once with
UNCAP=max.

- **flip (A2).** The flip wait returns once the oldest presented frame that has not landed yet has landed. With nothing to flip it
  returns at once, and that is counted.
- **gate (A3).** The origin wait that hands out token T returns once the present whose plane token was T-1 has landed.
  - Plane tokens are recorded at the title's present (`queue.rs:1075`).
  - If that present has not been called yet and the caller is on another thread, the wait first waits for the call.
  - On the presenting thread itself, or when the planes do not carry origin tokens, it waits for the newest present instead.
  - It deliberately ignores the title's 0 ms time-out.
- **A4: the mark is recorded where the present is handed to the card** (`host.rs:15360`). That is before the host Present,
  Streamline frame generation and `before_present`, so the host's pacing block is not added. A present that flew nothing
  records the line's tail instead (`host.rs:15377`, `behind.rs:895`, `queue.rs:1202`). The waiter waits on a condvar until the
  mark exists, never on the lane having handled the present.
- **A5.** Every wait is bounded at 250 ms. Give-ups are counted apart while gate_always=3 holds draws, before world entry, or
  on a loading screen (`pipeline::held_or_loading`).
- **A6.** Lane entries carry the title's frame from when they were put in the line (`behind.rs:192`). Flights raise their
  frame's mark (`host.rs:9907`), so another queue's flight of frame F that enters the line after F's present is covered. One
  recorded after F's wait has passed is counted ("late").

Lock order is LINE then BOOK. The waits never hold BOOK while they read the line.

Throttle line:
- origin waits: held ms (most), given up (+ while held or loading), nothing to wait for;
- how the target frame was found: by plane token, newest present, or waited for the present call;
- presents not landed at the origin (mean, most);
- flip waits: held ms (most), given up, nothing to flip;
- late flights; presents whose plane token was not an origin token;
- the first OS thread ids of the origin wait, the flip wait and the present.

Credit: the gate level reproduces **fever308**'s frame-event gate. They measured that holding title frame event N until the card
completed N-1 took depth from 2 to 1 and was clean at caps 64 and 512. Their gate 3 ("N-1 present fence passed") was also clean;
gate 4 ("N-1 present sent") was not (`scout-applied\2026-11-29_1820_github-relay.md`, `_2121_`).

## 4. Tests (5080 PC, no game; BUILD-HOLD around every cargo; `-j 8`; test exe `--test-threads=1`)

**pass_frame (`passframe::tests`, 5/5)**
- `passes_keyed_by_the_origin_count_fire_for_the_wrong_frame_and_lane_keys_never_do`. Two-thread timeline: 40 frames x 12
  lists, origin count ahead of the line by 0, 1, 2 or 3 frames, plus a step 3 lists before each frame's end.
  - **Old path (0) fails as predicted in every lag case:**
    - at least 40 passes fire on another frame's lists;
    - frames 2-40 never have a pass on their own lists (frame 1 does only at lag 0);
    - at least 351 lists are prepared before their frame's pass;
    - the counters show it (lag at most ahead+1).
  - **Lane (1):** every frame has exactly one pass, on its own first list. 0 wrong, 0 skipped, 0 doubled, 0 before.
- `a_mid_frame_origin_step_leaves_the_next_frames_first_lists_without_their_pass`. Lag 0 with a single mid-frame step:
  - old path: 6 of 6 passes land on the previous frame's lists, and at least 35 lists run without their own frame's pass;
  - lane: 1 per frame.
- `the_gate_gives_each_frame_one_pass_in_any_order`. Out-of-order translation across frames.
- `at_0_the_heap_decision_is_the_old_one`. 10,000 random inputs, compared with the old swap; the gate is untouched.
- `picked_turns_are_tallied_per_frame`.

**Throttle (`throttle::tests`, 8/8, each also `--exact` alone)**
- Deterministic tests:
  - the gate waits for frame T-1 and nothing newer;
  - A4: a present not yet handed to the card is waited for first;
  - A3: the call is waited for on another thread; the newest present is used on the presenting thread or with foreign tokens;
    a call that never comes gives up at the bound;
  - A2: the flip waits for the oldest unlanded frame only, and returns at once with nothing to flip;
  - A6: late flights raise the frame's mark and are counted after the frame's wait;
  - a stalled card gives up at the bound; A5 counts give-ups apart while holding or loading;
  - level 0 waits for nothing.
- **2,000 random fake-GPU timelines.** The title runs origin(gate), flip and present. The lane runs 0-3 presents behind, with
  0-3 flights per frame and late other-queue flights. The card lands in order with random delays. Watchdog 120 s.
  - 32,364 waits; **none returned before its frame landed**;
  - the gate's frame was always the previous token's;
  - **0 give-ups without a stall**; **57 give-ups counted in the 20 timelines stalled past the bound**;
  - 17 s.

**Mutations: 6 of 6 killed** (each change made, rebuilt, and the tests failed):
- lane heap key set to the origin count;
- no landing wait;
- gate waiting on the newest present instead of T-1;
- late flights ignored (killed by the A6 test; the random test alone misses it);
- an unrecorded frame treated as landed (A4);
- flip waiting on the newest frame instead of the oldest.

**Regression**
- Full `victory-gpu` lib suite: **886 passed, 0 failed, 40 ignored** (49 s).
- Groups: perf 5, modmenu 48 (registry and menu tests include the 2 new switches), frame 3, queue 17, drain 3, thin 4,
  shadow 74 (+1 ignored), picked 2.
- 36/36 of queue, throttle, passframe, drain and frame tests pass `--exact` alone.
- `cargo check` passes with and without `diagnostics`, and for `-p victory`. Clippy is clean on the new files.

## 5. Judge plan (one session; batch launcher; free-roam save; warm cache)

**Build and launcher**
- Build on the current batch tip (merge `exp/max-passframe` into exp/max-batch9). The only conflict risk is the `perf::ALL`
  and `SWITCHES` counts.
- Lean exe, fresh byte copy.
- Write these **after the wipe line**:
  - `VICTORY_PASS_FRAME=0`, `VICTORY_FRAME_THROTTLE=0`;
  - `VICTORY_LATE_WAIT_LISTS_UNLOCK=1`, `PRESENT_DRAIN=0`, `FLIGHT_CAPTURE=0`.

**Spot:** the stretch spot (-2029.14, -5326.99, 5.98), camera on the shop front, about 7.6k draws. Settle 8 s after every switch.
User's eye for the stretch. Use the walk sampler for ms at matched draws (us/draw if draws differ by more than 5%).

**Phases (live `set_switch`):**

| | cap | pass_frame | frame_throttle | Question |
|---|---|---|---|---|
| B | 64 | 0 | 0 | control: must stretch; the "passes once a frame" line should show passes fired ahead of their lists and lists before their frame's pass > 0 |
| B2 | 64 | **1** | 0 | **full-speed fix?** Clean by eye means the stretch is the misplaced heap pass; keep cap 64 |
| C | 64 | 1 | flip | only if B2 stretches: kit flip |
| D | 64 | 1 | gate | only if C stretches: fever308's gate |
| E | 256 | best of B2/C/D | same | clean at 256? ms |
| A | 32 | 0 | 0 | baseline ms, matched draws |

**Read per phase:**
- ms at matched draws, P95, and the share of frames over 50 ms (the frame pacing line; `VICTORY_TIMER_LOG=1` is already on in the batch launcher);
- FETCH_CHECK "not what their flight ended with" (about 0 when clean);
- the passes line:
  - at B2, "frames ... got none" and "lists prepared before their frame's pass" should be about 0;
  - "lists prepared in a frame other than they were begun in" should be about 0, otherwise the `lane` key misses for this title;
- the throttle line at C and D:
  - give-ups must be 0 outside holds and loading;
  - "by plane token" should be about 1 per frame, and "not an origin token" 0 (else the gate fell back to the newest present);
  - check the first thread ids;
- `tables asked, N refused` = 0.

**Readings**
- **B shows 0 passes fired ahead and 0 lists before their pass:** the refuter's premise does not hold at this spot. Skip B2 and
  go straight to C and D.
- **B2 clean:** the stretch was ours (a misplaced pass). That is the full-speed fix: default `pass_frame=1` on the next batch
  after a repeat.
- **B2 stretches, C or D clean:** a card-landing hazard remains. Keep the cheapest clean level, and use its ms against A.

**STOP-RUN** once B2 has an eye verdict, plus C/D if needed, plus E with a ms number. Stop at once if:
- the throttle gives up more than 0 times outside holds or loading for more than one line;
- the game hangs for more than 1 s;
- meshes come out black or garbage;
- it crashes.
