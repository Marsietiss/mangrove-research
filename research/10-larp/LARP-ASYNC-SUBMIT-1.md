# LARP-ASYNC-SUBMIT-1: upstream [larpcity/larp #1959](https://github.com/larpcity/larp/pull/1959) on our deferred-lists line

12-10, Sonnet 5.5. No push, no posting, no game launch.

## Result

Ported behind the cargo feature `async-submit`, runtime switches default off. Not run in a game: no frame
time, picture or stability result exists yet. The gain is unknown (up to ~3.4-4.0 ms of card idle, GUESS;
the upstream tester freed 28.7 -> 0.08 ms on the title's thread and saw no median change).

- Worktree `W\larp-async-submit`, branch `perf/larp-async-submit`, head **683366f**, 8 commits on c9f4408.
- Experiment exe `W\builds\larp-async-submit\feature\larp.exe`, sha256
  **abf9fffa6b19b01264487542f060b5d5305ded77822f0991ff23a69d84bf754d**.
- Same code with diagnostics (for the card-clock split line only): `W\builds\larp-async-submit\feature-diag\larp.exe`,
  sha256 f3c53b9fdb61f43f141bd0133a594e385bc7afd0d1bfdd2cfdf213a94b253a12.

## Switches

| name | kind | values | default |
|---|---|---|---|
| `async-submit` | cargo feature (larp -> larp-hle -> larp-gpu) | build time | absent |
| `LARP_ASYNC_SUBMIT` | env, read once at launch, not live | unset / empty / `0` / `off` / `false` / `no` = off; `1` / `on` / `true` / `yes` = on; any other word = on, with a warning | **off** |
| `LARP_EARLY_COPY_FLUSH` | env, read once at launch, not live | same | **off** |

Upstream has both on by default. `LARP_ASYNC_SUBMIT` puts the title's `ExecuteCommandLists`, `Signal`, `Wait`
and `PresentX` on one first-in first-out line made by the thread `larp-queue`. `LARP_EARLY_COPY_FLUSH` signals
the copy queue's fence as the copies are sent.

## Stages

`cargo test -p larp-gpu --lib` at every commit, off and with `--features defer-lists,async-submit`
(34 ignored in each; logs `W\builds\larp-async-submit\stages\`).

| commit | what | off | on |
|---|---|---|---|
| c9f4408 | base (`defer-lists` only for "on") | 625/0 | 642/0 |
| eebf1fd | cargo feature `async-submit` | 625/0 | 642/0 |
| 1a21b9a | `LARP_EARLY_COPY_FLUSH` (upstream, half 1) | 625/0 | 642/0 |
| 7c18fad | `LARP_ASYNC_SUBMIT` worker (upstream, half 2) | 625/0 | 644/0 |
| 5dd2b63 | no wait for the line inside a settle; bounded line; stays synchronous if the thread cannot start | 625/0 | 647/0 |
| 7e976cf | frame-begin wait, Reflex frame, heap feed, PIX marker, frame-wait counting | 625/0 | 650/0 |
| 2c7a4cb | ordering tests with a planted reorder | 625/0 | 654/0 |
| d040f6e | test: what the title releases stays while a submission is queued | 625/0 | 655/0 |
| 683366f | two test fixes (below) | 625/0 | 655/0 |

683366f: the experiment runs with `LARP_DEFER_LISTS=1`, and with that set the three tests that submit real lists
died (the test helper closed the title's list with the immediate list's `Close`; a deferred list has another).
It also fixes a race in the bounded-line test (read 255 of 256 once). After it, the 13 async tests passed 6 of 6
runs with `LARP_DEFER_LISTS=1` and 6 of 6 with it unset (`stages\worker-repeat.log`). Test code only.

## Ordering tests

| asked | test (`queue::worker::tests`) |
|---|---|
| submissions reach the queue in the title's order | `submissions_and_signals_are_made_in_the_titles_order` (12 submissions on a direct and a compute queue, 4 signals) |
| a fence the title waits on is not signalled before its lists were sent | `a_fence_the_title_waits_on_is_not_signalled_before_its_list_is_sent` |
| copy fence signalled on send | `the_copy_fence_is_signalled_on_send_only_with_the_switch` (1 and 3 copies; off: not signalled) |
| a planted reorder is caught | `a_planted_reorder_is_caught` (the order check fails at call 1) |

Three tests were also seen to fail on a deliberately broken source (restored afterwards, run at d040f6e):

- upstream's wait put back inside `settle_now` -> `only_the_titles_own_waits_wait_for_the_line` fails (the deadlock).
- the line taken last-in first-out -> the order test fails.
- no registration held by a queued submission -> `what_is_let_go_stays_while_a_submission_is_on_the_line` fails.

## Plain build = old code

- Source: the 13 changed files with the marked code removed are byte-identical to c9f4408 (12 identical, 1 new file
  not compiled without the feature, 0 differing; `offtext_as.py`).
- Expanded source: larp-gpu (154,150 lines) 0 differing lines against c9f4408 expanded in the same checkout.
  Against the defer-lists agent's saved expansion 2 lines differ: the pipeline-cache digest literal only, with all
  255 hashed files identical after stripping, so it comes from the checkout, not the source. larp-hle: 0 differing.
  larp: the commit stamp only.
- Exe (`builds\larp-async-submit\plain\larp.exe`, sha256
  8a2fa211bffe08a7408f5296f82d4292b09ce7f5bc68e2f155cc1c0c1f0d344d, against `builds\larp-defer-lists\plain\larp.exe`,
  ee92b02d675b): `.text` `.data` `.pdata` `.reloc` identical. `.rdata` differs in 33 bytes: 12 of the commit stamp,
  6 in the three debug-directory time stamps, 15 of the PDB GUID, none elsewhere.

## Where this differs from [upstream #1959](https://github.com/larpcity/larp/pull/1959)

1. **Deadlock fixed.** Upstream waits for the line inside `settle_now`. In our tree a thread releasing held work
   settles for a memory value while it holds what the worker needs. The wait is now only in the title's own waits
   (a fence, a suspend), a queue release and a PIX marker.
2. **Released objects.** Upstream's retire rule covers one queued call. Here every queued submission and present
   holds a registration until it is made.
3. **Line bounded** at 256 calls (the registrations are a 12-bit count).
4. **No thread, no queue.** If `larp-queue` cannot be started the title's calls stay synchronous (upstream queues
   anyway and would hang; an upstream reviewer asked for this).
5. **Frame-begin wait** (not upstream, may cost part of the gain): the title's wait for a frame origin returns only
   when the submissions it gave before are made, not the present. Our code counts the title's frames to decide when
   its per-frame memory is free.
6. A present takes the Reflex frame current at the title's call; the heap feed does not write straight while a
   submission is queued; the worker's waits are not counted as the title's.
7. Early copy flush keeps the later sends that upstream drops.

## Contract rules (`docs\contracts`)

- CP-A2, CP-A25: kept. The title cannot be told a submission is done before its memory has been read: the fence
  signal is on the line behind the submission, and a new frame waits for earlier submissions. With the switch on,
  our own stricter choice "title memory is read at the Execute call" no longer holds.
- GX-A1, GX-A11, GX-A12: kept (one line in call order over all queues; the held-work logic is unchanged).
- GX-A21: the frame-origin wait still throttles the title, now also on the line (5 above).
- GX-A31: SILENT (whether frame events alone allow overwriting per-frame memory). Flip and vblank events are not
  gated one by one; at most one present is on the line. A default-on needs the user's sign-off.

## The run (MAX)

- Exe: `feature\larp.exe`. A = `LARP_DEFER_LISTS=1`. B = `LARP_DEFER_LISTS=1` + `LARP_ASYNC_SUBMIT=1`.
  Leave `LARP_EARLY_COPY_FLUSH` unset.
- The switch is read at launch, so ABAB is four launches, as in g1155. Do one warm-up launch first: this exe's
  pipeline-cache key differs from d8beaed3's.
- Proof that B is engaged, both lines: `perf: queue submission on the thread larp-queue (LARP_ASYNC_SUBMIT)` with
  `on=true`, and `queues: the title's submissions, signals, waits and presents are made by the thread larp-queue`.
- Read: frame ms at matched draws; card idle = frame ms x (1 - N/100) from the frame line's `the card about N% busy`.
  The split `... ms of that while the submitting thread was working` is a debug line: only `feature-diag\larp.exe`
  prints it (`LARP_LOG=info,larp_gpu::host=debug`; about 3x heavier on our side, so not for frame times).
  With the switch on, "the submitting thread" there is `larp-queue`.
- Watch: ERROR lines, `a wait for a memory value was not met at a present`, device removal. 30-frame sheet, crop and
  blink map before any verdict.
- Kill if within noise.

## Not checked (U_Lim)

- Anything in a game: frame time, picture, stability.
- What the frame-begin wait costs (no counter).
- `LARP_EARLY_COPY_FLUSH` ordering against the prelude and deferred sends (an upstream reviewer's doubt).
- The heap-feed change has no test of its own (only the `pending()` it asks).
- Frame-wait counting and Reflex markers with a real Reflex device; DLSS frame generation with the switch on; the
  present and its hook running on `larp-queue` in the game; `LARP_DEFER_LISTS=auto`.
- The full suite with `LARP_DEFER_LISTS=1` set in the environment (the 13 async tests only).
- The deferred lists' translation wait stays on the title's thread: this port does not move it.

## Sources

- graphify-larp: located `execute` (queue.rs:762), `submit_cut`, `drain_held`, `release_held`, `late`.
- graphify-notes: LARP-ECL-1 R2, LARP-FORKS-SCOUT-1, VIctory's own `VICTORY_ASYNC_SUBMIT`; no earlier measurement
  of #1959 on Larp.
- graphify-kit: located the ExecuteCommandLists and Signal pages; the rules were read from `docs\contracts` CP and GX.
- graphify-code: not used, it graphs VIctory, not Larp. Exa: not used, no D3D12 ordering question stayed open.
- gh, read-only: the PR, its diff and comments.
- Not queued on the merge train: that merges VIctory's integration, and this is a Larp branch.

## MAX run h1230 (12-10 12:3x): ABAB in the game
- Exe Desktop\Larp\bin\larp-async.exe = builds\larp-async-submit\feature\larp.exe, sha256 abf9fffa (683366f). Waterfront night, LARP_FRAME_RATE=60, no CARD_TIMES, 90 s per arm, 30 window shots per arm. All arms LARP_DEFER_LISTS=1.
- A (worker off): ha1 20.25 ms @ 7,072 draws (sd 1.12), ha2 20.20 ms @ 7,069 (sd 0.34).
- B (+LARP_ASYNC_SUBMIT=1; log: "the title's submissions ... are made by the thread larp-queue" in B only): hb1 20.20 ms @ 7,153 (sd 0.34), hb2 20.15 ms @ 7,527 (sd 0.12).
- MEASURED: NEUTRAL (-0.05 ms median, within noise; B a little steadier). Same as the upstream tester: the title's thread is freed but with deferred lists the frame is not held by submission at this scene. The ~3.4-4.0 ms card idle "while our submitting thread worked" (d0750, without deferred lists) is evidently already taken back by LARP_DEFER_LISTS.
- Correctness observers: 0 ERROR, no device removal, 0 draws without a host pipeline. Picture: sheets + crop + blink of all four normal.
- Verdict: switch stays default off; parked for cost at this scene (I_Lim), not for correctness. GX-A31 SILENT would need the user's sign-off before any default anyway.
