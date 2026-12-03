# COZ-1: causal profiling switch `VICTORY_COZ=<region>` (diagnostic only)

Built in `build-coz` on `max/coz`, one commit `34c540cfd` (parent `c98882eb2`),
no exe, no game run, no push. Design: `ZEROCOPY-COZ-1.md`. Method: Coz
(arXiv:1608.03676).

Verification (`python -I tools/check.py build-coz --base 4030004c9`, on the
committed tree):

    - 10:52 CHECK build-coz 34c540cfd vs base 4030004c9: unified_back 6/0; keep_left 0/0;
      shadow 110/0; inplace 15/0; replan 23/0; lock 158/0; smoke 334/0; foxcopyup 4/0;
      NO NEW FAILURES; log check-logs\20261202-104911-build-coz.log

The run before the commit (same tree, dirty) reported one NEW failure in
victory-hle, `modules::xmem::tests::copy_page_mappings_lets_a_title_map_run_between_ranges`
("on: behind one range, 314.529ms" against a 270 ms bound). That test asserts
on sleep timing (150 ms under a lock, three cargo builds running on the
machine); run alone it passes (1.21 s), and the full smoke group passed 334/0
on the clean rerun. It is machine load, not this change: nothing in
victory-hle reads anything this commit touches.

## What it answers

Our ms figures for the CPU stages (ask, prepare copy, copy-back, landing,
descriptor scan) are per-thread times, not frame times. A stage the frame never
waits for is free however many ms it takes; a stage the frame waits for costs
all of it. Causal profiling measures the frame's answer instead: speed the stage
up in effect and watch the frame time move. The delta, at matched draws, is the
causal frame-ms of that stage, which is what removing it would win.

## Mechanism

- `VICTORY_COZ` selects one region (unset or `""` = off, the old path with one
  relaxed atomic load, no pauses).
- While the region runs on thread T, its duration `d` goes into a global debt
  (`coz::DEBT`, ns), and `coz::OWNER` says which thread added it.
- Every other host worker thread, at the top of its loop with no lock held,
  calls `coz::pause()`: it takes the debt once (`swap 0`), sleeps it, and the
  rest find nothing. T itself does not sleep for its own debt; that would
  cancel the speedup.
- T keeps its core for `d` where it shared it before, so it is `d` faster in
  effect. Total work is unchanged: the other threads give back what T saves.
- A debt under 0.2 ms (`LEAST_NS`) is kept for a later pause, because the
  system timer rounds a sleep up to about 1 ms and would slow the others far
  more than the region was fast. One pause is capped at 100 ms (`MOST_NS`).

## Regions (switch value, code timed, thread)

| `VICTORY_COZ=` | timed | thread |
|---|---|---|
| `ask` | `watch::kernel_written` (the GetWriteWatch walk, by_allocation and one-shot) | the submitting (title) thread |
| `prep_copy` | `host::send::prepare` (layout, room), `take` (pair stores, copies), `Prepared::run_job` | submitting thread, and the piece threads of the splintered path |
| `copyback` | `Host::card_back` (piece selection, copy submit, fence wait, fetch) | the relay thread (or the submitting thread without `VICTORY_RELAY`) |
| `land` | `RelayBack::merge` (scan and merge of what differs) | the relay thread |
| `desc` | `descriptor::sync_heaps` (the scan of the title's heaps) | the submitting thread, or `victory-heap-sync` with `VICTORY_HEAP_SYNC_ASIDE` |
| `gpu_wait` | `Host::settle`'s wait and `relay_wait`'s wait for the card | the submitting thread |

`prep_copy` is timed in three places so that the same byte is not counted
twice: `prepare` times the layout and the room, `take` starts after `prepare`
returns and times the pairs and copies, `run_job` times each piece of the
splintered path.

## Sleep points (all lock-free: first statement of the loop, before any lock)

| thread | where |
|---|---|
| `victory-send` | `sender()`, top of the loop, before `SENDS.lock()` |
| `victory-relay` | `relay_worker()`, top of the loop, before `line()` |
| `victory-late-wait` | `late_helper()`, top of the loop, before `line()` |
| `victory-card-clock` | `card_clock_watch()`, top of the loop, before `clock.state.lock()` |
| `victory-heap-sync` | the round loop in `descriptor::begin_sync_heaps`, before `SYNC_ROUNDS` |

No sleep is placed inside a fence wait or under a lock. The submitting thread
is not a pause point: it is the title's thread, and its wait for the card is
already where the frame spends free time.

## Frame line

With `VICTORY_COZ` set, the frame line adds:

    causal profiling per frame (VICTORY_COZ=<region>): X.XX ms in the region itself;
    other threads took N.N pauses for it, asking A.AA ms and sleeping S.SS ms
    (the system timer rounds up); D.DDD ms still owed. Its causal frame-ms = the
    frame time with this on, minus the frame time with it off, at matched draws

`asked` and `slept` are printed apart so a timer-rounded pause is visible; a
large gap means the pauses cost more than the region did.

## How to run one region (per region, matched draws)

1. Build the exe from `max/coz` (MAX builds one exe per batch).
2. Two experiment files that differ ONLY in the launch switch, as the
   substrate pair does (`tools-ab/exp-substrate-off-shop.json` /
   `-on-shop.json`):
   - off: no `VICTORY_COZ` in `launch`;
   - on: `"VICTORY_COZ": "ask"` (then `prep_copy`, `copyback`, `land`,
     `desc`, `gpu_wait`).
   Same `spot`, `clock`, `launch_args`, save, `phases` (guard, 20 s, repeat 6
   as the pair above), `warmup_s`, `teleport_each_phase`.
3. One launch per file (`python -I tools-ab/ab.py <file>`); a region per run
   pair, so this is 12 launches for all six regions. Recorder off; GAME-LOCK
   and the memory floor as usual.
4. Compare off against on at MATCHED DRAWS (the same fit as every other
   measurement, `us/draw` drift flagged). The difference in ms/frame is the
   causal frame-ms of that region. Rank the six by POSITIVE difference and
   take the top one to the real optimization (descriptor store hooks, asking
   reduction, epoch fix). A zero says the region gains nothing from our
   threads' cores, not that it is free; a negative one says the region's
   competitors include a thread the frame waits on (see the residuals).
5. Check the frame line of the on run: `ms in the region itself` must be in
   the same range as the known per-thread figure (ask about 4.5 ms/frame,
   desc about 13 ms); a zero means the region never ran and the comparison is
   meaningless.

## Tests

Run one at a time, `--test-threads=1` (the coz statics are global):

    cargo test --color never -p victory-gpu --lib -- coz:: --test-threads=1
    cargo test --color never -p victory-gpu --lib -- the_causal_pause_point_holds_no_lock --test-threads=1

| test | proves |
|---|---|
| `coz::tests::off_means_no_pauses` | off: 10,000 pauses return at once, none sleeps |
| `coz::tests::a_region_that_never_ran_leaves_no_debt_and_no_pause` | a region that did not execute leaves no debt and no pause; another region's time is not charged |
| `coz::tests::debt_is_slept_once_then_cleared` | the debt is slept once, cleared once, and a second pause finds nothing |
| `coz::tests::the_owner_does_not_sleep_for_its_own_debt_another_thread_does` | the thread that did the work keeps its core; another thread sleeps it |
| `host::split_tests::the_causal_pause_point_holds_no_lock` | with the sender's lock (and then the line's) held elsewhere, a pause still returns; the MUST-FAIL control shows the same time-out catches a point that stands on the lock |

## Residuals and limits (read a result with these)

- Only our threads pause. The title's own ~15 threads are not ours to stop, so
  a region whose competitors are title threads shows a smaller answer than Coz
  would give.
- What the pause buys the region is core time, and only where there was
  contention. If our workers already sit on cores of their own (the usual
  state with `VICTORY_OWN_CPUS`), sleeping them frees nothing the region was
  using, and the delta is about zero whatever the region costs. A zero is
  therefore NOT proof that a region is not causal; it is proof that the
  region is not gaining from our threads' cores. Read a positive delta as
  causal contention relief, and do not read a zero as a refutation.
- Coz assumes all other work is slowed equally. A pause can land on a thread
  the frame waits for (the relay landing, the sender), and then it lengthens
  the frame instead of freeing a core. That is the method's known
  approximation; it is not corrected here. A negative delta is that case
  (the region's competitors include a thread the frame waits on), not a
  region that costs the frame nothing.
- The system timer rounds a sleep up to about 1 ms. Debts under 0.2 ms are
  kept, and the line prints asked against slept, but a run with many small
  pauses still over-slows the others: read `slept` before trusting a negative
  delta.
- `gpu_wait` is the card's time, not ours. Slowing our threads cannot make the
  card faster, so its answer is the headroom of the wait (and can be
  negative). It is included because the brief names it, not because a speedup
  of it is meaningful.
- The sleep point test proves the pause takes none of the locks the loop takes
  next. It cannot prove that no other lock is held at a call site; the call
  sites were read: each pause is the loop's first statement.
- Sleeps are applied per debt, not per frame: a debt can be slept a little
  after the region's frame if no worker reaches its point in time. The line's
  "still owed" shows that backlog.
- Not measured yet: no exe was built, no game was run. The switch is
  off by default and changes nothing when unset.

## Files touched

`crates/victory-gpu/src/coz.rs` (new), `lib.rs` (module), `host.rs` (5 pause
points, copyback/land/gpu_wait timing, frame line, one test), `host/send.rs`
(prep_copy timing; plus a missing `ID3D12Fence` import in an existing test that
kept the test build from compiling at `c98882eb2`), `watch.rs` (ask timing),
`descriptor.rs` (desc timing, one pause point).