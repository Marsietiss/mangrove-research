# MAX-DRAIN-1: the present as a drain ([trustno1 #2185](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/2185)) for "lists in the air" (2026-11-30)

Branch **`exp/max-drain`**, worktree **`work\build-max-drain`**, from `exp/max-batch4` 9464a134c (batch4 worktree untouched). Own target dir
(`build-max-drain\target`). No game launched, no exe built, nothing pushed. Everything is behind one live switch, default 0 = old path.
Source: [trustno1-coder/VIctory-NVIDIA issue #2185](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/2185) (opened by bemfavivaEC807E52), comments read with `gh api` (read-only), last one
7262892765 (MagroDaniel, 29th 21:27Z). Scout: `scout-applied\2026-11-30_0341_scout.md` item 1.
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`; docs root `[kit-dir]
[kit-docs-root]/` (below: `KIT\`). Everything below is in my own words.

## 0. The patch, as the testers describe it (no diff was posted)
- bemfavivaEC807E52 (comment 7261417274, RTX 4090 / 9850X3D, `829188e`): an opt-in `VICTORY_PRESENT_DRAIN=1` that forces `slot = None`
  in `Host::present_placed`. Every shown present then goes through the existing synchronous `self.execute(&[copy])` path: one relay
  settle per frame, not ~17 as with `LATE_WAIT_LISTS=1`. Results at `LATE_WAIT_LISTS=256`: 0 broken polygons, with `SUBMIT_FRAMES=0` and
  with `SUBMIT_FRAMES=1` (6 min, 6,913 DLSS frames, 0 errors). Base fps: ~24 in the heavy cell, 27-33 in lighter parts. Settles 1.0-1.3 a
  frame, with ~15-18 flights a frame still overlapping freely.
- MagroDaniel (7262842161, RTX 3070 8 GB, Series S, `f72cec77`): the same, written as `&& !present_drain()` on the
  `late_free_present() && !read_now` condition. 0/100 stretched at 256, ~20-27 fps. That is slower than `LATE_WAIT_LISTS=64` there
  (0 stretched, ~24-32 fps: 3.72 settles and 13.4 ms of card waiting a frame, against 0.70 and 2.1 ms at 256).
- Other evidence in the thread: within-frame overlap up to 256 lists is clean. The title recording N+1 while N runs is clean.
  `SUBMIT_FRAMES=0` alone is not a fix. `WINDOWS_OWN=1 CARD_ALL=1` (all copies two-sided) still stretches. Merge-under-writes counts
  (60x fewer) make no difference. Nobody named the shared state.
- Our tree has no `present_placed`. The same branch is in **`Host::present_planes`** (host.rs, "Sent ahead ... unless the frame is to
  be read back at once"). PRESENT_DRAIN was absent before this branch.

## 1. Kit: the console contract for cross-frame overlap (Q1)
1. **The console allows frame N+1 to be recorded and submitted while the GPU runs frame N, up to a bound the title chooses.**
   `SetFrameIntervalX` takes a period P (1-4 intervals). It sets how many frames the CPU may run ahead of the GPU: P-1. With P=2 the
   title records and submits N+1 while the GPU still has N. A frame begun on one interval is due for display P-1 intervals later. If it
   misses that, the next frame is held until the late one has been presented and flipped.
   (`[kit-ref:d9db9f60]`, Remarks;
   `[kit-ref:280507b5]`, the SetFrameIntervalX step and the 2-interval sample.)
2. **The throttle is the origin event, and it looks at GPU completion.** A wait for the origin returns a new frame token only when the
   frames before have completed and reached the display, or while their deadlines are still ahead. A title may start a frame early, with
   the "token on time-out" flag. Its PresentX then blocks until that frame's origin has really come.
   (`[kit-ref:f03dc5b6]`, Remarks: the throttling bullet and
   the early-start exemption.)
3. **PresentX only queues.** Frames [REDACTED: kit text] made. The flip happens at the scheduled vblank, or at once
   within the immediate threshold. Nothing in it waits for the frame's GPU work, apart from point 2.
   (`[kit-ref:c9a4726e]`, Remarks.)
4. **Memory rewritten between frames is the title's to protect. The console never versions it.** The title has to fence the end of GPU
   access and wait for that fence before it frees or reuses memory (`[kit-ref:f1533fe9]`, General
   differences: the bullet on destroying resources). A no-overwrite map does no sync check, and the synced map kinds stall while the GPU
   uses the resource, so titles double-buffer what they update often (`[kit-ref:0238014e]`,
   map types). Between engines and submissions, the only order is a fence written at end of pipe or end of shader, plus a wait that
   polls memory. There is no implicit flush at list boundaries (`[kit-ref:3f277511]`, packet
   list and fences).
5. **So what the title expects:** per-frame memory (constants, bone matrices, dynamic rings) is rewritten for frame F+1 at a depth its
   period and fences allow. A frame F-k it rewrites over is finished on the console, either by its own fence or because the origin and
   PresentX would not have let it get this far ahead. Our log says period 3 (MAX-FENCE-1 s1); fever308 measured depth 2.
6. **Where we differ (code, PROVEN):** `frame.rs` is a clock. Origin, vblank and flip each tick once per interval. "The period ... is
   logged, not yet used" (`set_interval`). No origin or flip ever waits for GPU work or for our landings. With the submit lane
   (`queue::behind`), the title's present returns once the present before it has been handled by victory-submit
   (`wait_presents(SUBMIT_FRAMES=1)`). With the present sent ahead, that handling does not include the card running it or the relay
   landing it. **So nothing in our host bounds how far the title (or victory-submit) gets ahead of the GPU plus landings.** The cap on
   lists in the air is the only brake. That fits MagroDaniel's threshold (64 clean, 96 2/100, 256 4-5/100) and "faster runs stretch more".
7. **Kit silent:** host-side shadow copies and landings, PC D3D12 cross-queue rules, how many lists a title may have in flight.

**The drain is stricter than the console.** Draining at the present stops all CPU/GPU overlap across a present, and the console allows
P-1 frames of it. It cannot break the contract: running frame N to completion before N+1 is a legal schedule, and our GPU never waits on
a future submission (waits are lane entries, forced at a present as before). It costs GPU idle time at every frame boundary. That is why
level 2 below follows the console's own rule instead.

## 2. What is built (`VICTORY_PRESENT_DRAIN`, live `present_drain`: 0 / 1 / 2 / alt; default 0)
Code: `host\drain.rs` (new), `host.rs` (present_planes, execute_own, counters, `wait_landed`), `queue\behind.rs` (lane barrier),
`queue.rs` (gate call), `perf.rs` (switch). Credit in comments and commit: trustno1-coder/VIctory-NVIDIA#2185, bemfavivaEC807E52 (patch
author), MagroDaniel (reproduction, threshold table), DoubleD17 (counting method, 5070 data).

**Level 1 = the testers' recipe, whole:**
- **Present:** in `present_planes`, `drained = late_free_present() && level == 1` makes `slot = None`. The present goes through the
  synchronous `execute(&[copy])`, which runs `submit(late = false)`. That settles every flight in the air first (`settle(WHY_SYNC)`; with
  the relay, `relay_wait` until the line is empty and nothing is landing), then runs the copy and waits for it. The call is timed as the
  drain (`drain::at_present`). Deviation: the diagnostics black-frame probe (one readback buffer made per frame) is skipped on this path.
  It is a check, not ordering.
- **Lane barrier (ours, for the "no next-frame submission before the drain" rule):** without it, the lane's `step` can run a frame N+1
  entry of another queue before present N. That happens when present N is not first because an older entry of another queue stands at
  an unmet wait. `Lane::drain_limit` ends the line at its first present for each step, so nothing given after the present is prepared, or
  taken along (own queue or `MERGE_SUBMISSIONS` gathering), before it. The existing forced-wait rule still applies inside that limit, so
  the line cannot stand. If nothing before the present can go for **250 ms** (`HOLD_MS`, only possible with untranslated folded lists),
  what is behind is let through, and counted. The test `with_the_drain_nothing_of_the_next_frame_goes_before_the_present` shows the old
  order really did let frame 2 pass.
- **Cap inside the frame:** unchanged (`late_wait_lists`, `relay_wait(WHY_MOST)`). Raise it live with `VICTORY_LATE_WAIT_LISTS_UNLOCK=1`.
  **Note: our launcher has `VICTORY_SETTLE_ROOM=1`, which doubles it.** "Cap 32" = 64 lists, 64 = 128, 128 = 256 (the testers' value).

**Level 2 = ours, from the kit contract (s1 point 6), to name the shared state in the same run:**
- The card and victory-submit keep overlapping frames: the present is sent ahead as at level 0. Only the **title's** present of frame F
  returns once frame F-`VICTORY_PRESENT_GATE_FRAMES` (1 by default, 1-3) has landed. Mechanism: `execute_own` now also returns the line's
  landed-items mark of the present's flight, `drain::sent_ahead(frame, mark)` records it, and `drain::gate(frame)` (queue.rs present, both
  the lane path and the direct path) waits on `LINE_LANDED` until `landed_items >= mark`. That needs the relay; without it this is a no-op.
  It gives up after 500 ms (counted). It waits on the title's thread, which holds none of our locks at that point. Landings need neither
  the submission lock nor the title.
- **Reading it:** level 2 clean means the stretch is title memory that the title rewrites for F+1 while an older frame's flights still
  read or land it, i.e. our missing frame throttle. The real fix is then a contract fix (origin/flip tied to landings), cheaper than a
  drain. Level 2 stretching while level 1 is clean means the state is ours: what preparing N+1 on victory-submit changes while N is on the
  card (suspects from #2185: descriptor-heap slots mirrored in place, refresh/landing races).
- `alt` alternates 0 and 1 every 20 s.

**Counters (one new frame line, printed with the late line whatever the level):**
`present drain per frame (VICTORY_PRESENT_DRAIN=x): lists in the air peak P (most M; cap C), settles inside the frame S waiting W ms;
drains D of F frames, waiting X ms at the present (most Y; Z found lists in the air); next-frame entries held behind a present H, let
through after 250 ms L; title held at its present until frame -1 landed: G times waiting T ms, O let go after 500 ms`.
- "lists in the air peak": the most `Line::lists` reached in the frame (sampled in `send_late` and `execute_own`).
- "settles inside the frame": every `relay_wait` that waited (any reason: lists in the air, title memory read, a fence...) and every
  non-relay settle wait. The drain's own settle is left out (thread-local flag).
- The cap is the effective one (after SETTLE_ROOM).

## 3. Tests
Setup: debug `cargo test --locked -p victory-gpu --lib --no-run`, CARGO_TARGET_DIR = `build-max-drain\target`, `start /low`, BUILD-HOLD
only around cargo (04:18-04:20, 04:22-04:24; a game was running, so no full suite, as MAX said). Then the test exe directly, below normal
priority. Logs: `build-max-drain\drain-test-build.log`, `drain-test.log`.
- **Targeted set:** **86 passed, 0 failed.** Filters `queue::behind::tests host::drain::tests perf::tests host::modmenu host::late_tests
  host::relay_tests`, with the timing ones skipped. New tests in it:
  - (ordering) `queue::behind::tests::with_the_drain_nothing_of_the_next_frame_goes_before_the_present`. With the drain the order is
    draw, compute (its unmet wait forced as before), present 1, frame 2. Without it, frame 2's first submission of a third queue goes
    **before** present 1; the test asserts that too, so the old leak is real.
  - (ordering) `...::with_the_drain_nothing_behind_a_present_is_taken_along`. Covers own-queue take-along and the
    `MERGE_SUBMISSIONS` gathering: `a+b, present` becomes `a, present, b(+c)`.
  - `host::drain::tests::counts_are_per_frame_and_the_drain_is_apart`, `the_drains_own_settles_are_not_the_frames` (the drain's settle is
    not counted as a settle inside the frame), `the_gate_waits_for_the_latest_present_sent_at_or_before_the_frame` (level 2 marks).
  - `perf` registry (`present_drain` first choice 0) and `host::modmenu::tests::perf_switches_match_their_module` (the menu lists it).
- **Timing tests, each alone with `--exact`, 3 runs each, all ok:**
  - `a_held_present_lets_the_next_frame_through_after_a_while`: nothing goes for 250 ms, then frame 2 is let through once, then the
    rest in order.
  - (no deadlock) `with_the_drain_the_line_and_the_landings_never_stand_for_each_other`: 40 frames on two queues, about 0.16 s. Real
    `Lane` + serve thread + `wait_presents(1)`, with a model relay thread that takes a guards' lock (map_decouple 3 rule: never waited
    under) and a capture-arena lock, and sets the fence a compute wait stands at. Checks: 30 s watchdog, no flight sent across a present,
    every flight landed, overlap inside a frame >= 2.
  - The old `the_title_goes_on_and_is_told_in_order`.
- `cargo check -p victory-gpu --lib` (non-test): clean, no warnings in the touched files. The two warnings seen are old
  (`guard_lock_split` unused, `thin.rs` slot).
- **Honest limits:** relay, flight capture and map_decouple 3 are **modelled**, not the real `Host` (that needs a D3D12 device). The real
  `present_planes` and `wait_landed` paths are compile-checked only. The deadlock argument for them is in s2/s4: the drain holds only the
  submission and presenter locks, as the old synchronous present does, and landings need neither. Not run: the full victory-gpu suite,
  no exe.
- **Commit 955f7a5b4** on exp/max-drain (author Marsietiss, Credit: line). Merge check (git merge-tree): into exp/max-flight and exp/max-batch5 the only conflicts are the switch registries (`perf::ALL` length/entries and the registry test; batch5 also `modmenu::SWITCHES`). Keep both sides and bump the array lengths.
- Found on the way: `execute_own` has 24 other callers (upcheck, card_steps tests), so the present uses a new `execute_own_marked`.

## 4. How it combines with exp/max-flight (flight capture) - are both needed?
- **Different races.** Flight capture (MAX-FLIGHT-1) fixes what the copy-queue landing fetch (`RELAY_COPY=1`) reads. It versions "card
  side as flight N left it" against later flights, inside or across frames. The drain removes cross-frame overlap only. Inside a frame,
  flights still overlap, and a copy-queue fetch of flight k still runs beside flights k+1.. of the same frame.
- **Code:** disjoint. Flight capture touches shadow.rs, host/flight.rs, torn.rs, indirect.rs and the card plan/landing in host.rs. The
  drain touches present_planes, execute_own, the lane, counters and perf. Expected merge conflicts: only `perf::ALL`'s length and the
  registry test lines (both add a switch), plus maybe `late_line` (both add a line call). Mechanical.
- **Locks:** the drain waits holding the submission lock (and the presenter lock), exactly as the old synchronous present and the sweep
  settle do. Flight capture's `CARD_WORK` lock is taken in `card_before` (submit path) and in the landing's `card_done`. The drain's wait
  sits before `card_steps`/`card_before` in `submit` and holds no `CARD_WORK`, so there is no new lock order. After the drain, every plan
  has landed and released its arena room, so the arena peak per frame can only go down.
- **The #2185 evidence says the cross-frame race is not the fetch.** `RELAY_COPY=0` still stretched there (bemfaviva's table), and
  within-frame overlap at 256 was clean. MAX-FENCE-1's hypothesis (fetch version) is therefore not the first suspect for the cross-frame
  part. It may still matter inside a frame in our tree (FETCH_CHECK suspects 2.5-9.9 at 64 in our runs).
- **New in-game data (MAX, 30 Nov, batch5 exe, stretch spot):**
  - Cap 64 with `flight_capture 0` stretches (rarely). FETCH_CHECK "not what their flight ended with": 35-92 a frame.
  - `flight_capture 1` with a full 64 MB arena (overflow 25-166 pieces a frame) still stretched. Suspects: 1-15 a frame.
  - Cap 32 vs 64: 46-56 vs 42-44 ms at matched ~7.6k draws; card wait 10-14 vs ~1 ms.
  - So capture, at least at 64 MB, does not close the stretch. That fits #2185, where the cross-frame race is not the fetch. The drain is
    the next test, and capture becomes optional.
  - A bigger arena has to be set inside the launcher: line 10 wipes every VICTORY_ variable, so environment overrides are lost.
- **Verdict:** do not assume both. One run answers it (s5). If drain level 1 (or 2) at a high cap is clean with `flight_capture 0`,
  flight capture is not needed for the stretch: keep it off, since it costs whole compares and VRAM copies. If the drain at a high cap
  still stretches, and "not what their flight ended with" stays above 0.1, turn flight capture on with the drain. They compose: drain
  for across frames, capture for inside. For speed, level 2 (or capture alone) keeps cross-frame GPU overlap and level 1 does not. The
  3070 data says level 1 can lose to a plain cap of 64, so ms/frame decides.

## 5. Judge (one session, ~6-8 min; needs an exe built from a batch that has this branch)
- **Build:** a batch exe with exp/max-drain merged (batch5 + drain, or batch5-flight + drain). Launcher = that batch's, with
  **`set "VICTORY_LATE_WAIT_LISTS_UNLOCK=1"` and `set "VICTORY_PRESENT_DRAIN=0"` written inside the .cmd after line 10** (the launchers
  wipe all VICTORY_ variables there). Keep `VICTORY_FLIGHT_CAPTURE=0` if present. Warm cache. Leave the gate depth at the default of 1.
- **Spot:** (-2029.14, -5326.99, 5.98), camera held on the shop front, ~7.6k draws, 30 s to settle. Use the walk sampler for ms/frame at
  matched draws (J/L tap + 2.5 s, `sample3.py`; us/draw if draws differ by more than 5%).
- **Phases** (live `set_switch`, 8 s after each flip, ~30-40 s each; every answer comes in the first 10-20 s):

  | Phase | `late_wait_lists` (effective, SETTLE_ROOM x2) | `present_drain` | Question |
  |---|---|---|---|
  | A | 32 (64) | 0 | baseline: 46-56 ms, card wait 10-14 ms |
  | B | 64 (128) | 0 | must stretch (proves the spot); 42-44 ms |
  | C | 64 (128) | 1 | user's eye clean? ms vs A/B |
  | D | 128 (256) | 1 | testers' setting: clean? ms |
  | E | 64 (128) | 2 | clean = title-memory/frame-throttle cause; stretch = ours on victory-submit |
  | F | 32 (64) | 0 | baseline again |

  (Optional G, only if C/D stretch and the exe has capture: 64 + drain 1 + `flight_capture 1`.)
- **Lines to read:**
  - `present drain per frame`: peak lists in the air, settles inside the frame, drain ms at the present, held/let-through, gate waits.
  - `submissions sent ahead per frame ... lists in the air N`: should go to ~0 in C/D.
  - `of the waiting for the card in settles`: "a synchronous submission or present" carries the drain in C/D.
  - `tables asked, N refused`: must stay 0 at 256.
  - The frame-rate line, and FETCH_CHECK "not what their flight ended with".
- **Pass (keep level 1):**
  - C or D clean by the user's eye: no stretched NPCs, heads or sheets.
  - Its ms/frame at least 2 ms under A/F at matched draws. Cap 64 alone gains 4-12 ms; the drain should keep most of that.
  - 0 tables refused, no crash. The lock note names a title crash at 0xffffffffffffffff at 64/512: watch for it at 256.
- **Readings:**
  - C/D clean but not faster than A: keep cap 32. The drain costs what the cap costs, as on the 3070.
  - E clean and faster than C: the cause is our missing frame throttle. Next step: origin/flip tied to landings (the `frame.rs` period).
    That is cheaper than a drain and follows the contract.
  - E stretches while C is clean: the state is ours, changed while victory-submit prepares N+1 (suspect: descriptor slots mirrored in
    place).
  - C stretches: the #2185 fix does not carry over to our tree. Try G, or keep 32.
- **STOP-RUN** once C, D and E each have an eye verdict and a ms number. Stop at once on black or garbage meshes, or a crash.

## 6. Open
- The real cross-frame state is still unnamed. Level 2 splits it into "title memory vs our frame throttle" and "ours, on victory-submit".
- WaitFrameEventX/flip emulation ignoring the period (`frame.rs`, CONFORMANCE-1 item 13) is a contract gap in itself, whatever this run
  shows.
