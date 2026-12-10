# LANE-FEED-1: who the submitting thread waits for, and the heap twin's sync moved beside it (Opus 5.5, 2026-12-07 ~03:35-04:30; no game launched)

Branch `max/lane-feed` in `W\build-lane-feed`, from integration 6bebf0d95. Labels: MEASURED (stack file / run log) / CODE (this worktree, file:line) / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim. No millisecond claims for the change: MAX measures.

## Answer in 5 lines
1. MEASURED (capture `logs\prof\reflect5-20261207-032629.stacks.txt`, thread `victory-submit`, 1,149 samples): 231 samples (20.1 %) are waits and 96 (8.4 %) are write-watch askings, but only 472 samples (41 %) are in the file (it keeps the top 25 stacks); 677 (59 %) are unlisted singletons, so nothing is known about whether they run or wait (U_Lim).
2. The largest wait is the front spread: 94 samples (8.2 %) in `shadow::wide_with` (shadow.rs:4026) under `Batch::refresh_front` (host.rs:13271), where the submitting thread waits for the `victory-wide-*` pieces. A built switch that is NOT judged already exists for exactly this: `VICTORY_COPY_ENGINE=pipe` (ARCH5-2: the spread is handed out and joined at the first step that needs it). I did not rebuild it; it belongs in the next launch (sec. 4).
3. Next come: the submitting thread idle in `Lane::serve` with nothing ready, 60 samples (5.2 %); write-watch askings for the submission, 63 + 20 waiting for another asker (7.2 %); the heap twin's sync, 46 (4.0 %); the descriptor heap round, 31 (2.7 %); the relay landing writer flights, 20 (1.7 %).
4. BUILT (S2): `VICTORY_TWIN_BESIDE=1` (launch, default off). The heap twin's per-submission sync, which ran 12 times a frame and took 3.7-4.1 ms by the twin's own line, now goes to one helper thread (`victory-twin-beside`). The submitting thread meanwhile lists the refreshes and asks the write watch (2.4-3 ms of the same frame). It joins right after the asking, before any wait for flights, before the sweep and before the lists' steps. Off = the old call, unchanged.
5. The submitting thread is not the only bound. The card's own busy time is 22-25 ms with SCRATCH_BAR (MAX's reading) against a 16.67 ms target, and the flip is held 32 ms by honest pacing `all`. Removing every wait listed here cannot by itself reach 16.67 ms (I_Lim: the card's work as translated today, not H_Lim).

## Scope table
| id | item | status | evidence |
|---|---|---|---|
| S1 | who the submitting thread waits for and why, per frame, every wait and asking with its share; unaccounted named | done (listed 41 %; unlisted 59 % named U_Lim) | table S1 below, from the capture + run 032434's lines; the two U_Lim parts and how to close them are named |
| S2 | switch-gated changes that remove the largest waits, tests that fail without them, queued | done for one change (`VICTORY_TWIN_BESIDE`); the largest wait (front spread) is covered by the existing `VICTORY_COPY_ENGINE=pipe`, which is unjudged: recommended for the next launch, not rebuilt | `twinbeside.rs` + 6 call sites in host.rs; tests below; queued on the train |

## S1: the submitting thread's 1,149 samples by step (12 s, 100 Hz, exe 6bebf0d95, run 20261207-032434)
Per-frame ms = share x 43.1 ms, the frame line inside the window (MEASURED 01:26:33Z; the window also holds a scene change to 12,881 draws at 01:26:38Z, and sampling slows the frames, so the ms figures are rough). The host.rs lines are from the capture and match this worktree before my edit.

| step | where (file:line) | waits for / why | samples | share | ms/frame |
|---|---|---|---|---|---|
| WAIT: front spread | `refresh_front` host.rs:13271 -> `wide_each_from_at` shadow.rs:4292 -> `wide_with` condvar shadow.rs:4026 | the `victory-wide-0..7` pieces (the copies of refreshed ranges: 'copies' 11-12 ms for 35-40 MB on the frame line); the submitting thread has finished its own pieces | 94 | 8.2 % | 3.5 |
| COPY: front spread on the thread | wide_with shadow.rs:4021 (9), `retain_changed` -> `nothing_new_chunk`/`nothing_new_min` shadow.rs:11370/11383, watch.rs:2681 (16) | the thread's own pieces and the journal checks before spreading | 25 | 2.2 % | 0.9 |
| IDLE | `Lane::serve` wait_timeout behind.rs:288 | nothing in the line is free: lists not yet translated, or a queue fence not met. Which of the two: U_Lim (behind.rs prints no reason) | 60 | 5.2 % | 2.3 |
| ASK: kernel | `ask_once` host.rs:13201 -> `ask_ahead` watch.rs:1273 -> `ask_run` :2316 -> `kernel_written` :723 -> GetWriteWatch (53); `ask_rest` watch.rs:1989 (10) | the kernel call (~850 askings a frame per WATCH-BOUND-1; bounding them gained nothing at 02:31) | 63 | 5.5 % | 2.4 |
| ASK: wait | `Asking::hold_spans` watch.rs:658 under `ask_ahead` :1269 | another thread asking overlapping spans: `victory-ask-early` (ASK_EARLY=2), the twin's ahead thread (TWIN_AHEAD=1), or the wide pieces' ask-ahead. Which one: U_Lim (one-thread capture) | 20 | 1.7 % | 0.75 |
| TRACK: heap twin sync | `heap_twin::sync` host.rs:13042 -> `sync_joined` heap_twin.rs:3558 -> `writes_now` watch.rs:2383 -> GetWriteWatch (33); `Asking::hold` watch.rs:636 wait (6); `journal_now` (7) | the twin's own askings over the 38 MB descriptor heap; twin line: 12 syncs a frame done by the submitting thread, 9 'covered' by the ahead thread; 'steps of ours that wrote (next sync made) 10' is why 12 are not covered | 46 | 4.0 % | 1.7 (twin line: 3.7-4.1 ms with lock waits) |
| WAIT: heap round | `SyncedHeaps::drop` descriptor.rs:444 at host.rs:13462 | `victory-heap-sync`'s round of the title's descriptor copies (begun early, HEAP_SYNC_FIRST=1, host.rs:12970), needed before the lists go | 31 | 2.7 % | 1.2 |
| WAIT: relay | `from_writers_checked` host.rs:13234 -> `wait_for_other_writers` :12591 -> `line_wait` :7654 | `victory-relay` landing flights that write under this submission's refreshes (the plan from writers fell) | 20 | 1.7 % | 0.75 |
| COPY: the lists' steps | `run_deferred` host.rs:13283: own 27, Vec realloc 9 (+7 under ntdll), `Batch::fill` pieces 14, `hostrt::build::fill_table` 7, texture `fill_plane` 6 | CPU work: fills, title buffer copies, host RT table | 63 | 5.5 % | 2.4 |
| SEND | SubmitCommandToHwQueue 14, `record_prelude_commands` host.rs:2459 7, `card_record` -> `land::Pool::each_on` host.rs:10848 8 | D3D12 / driver | 29 | 2.5 % | 1.1 |
| other listed | `refreshes_for_submit` host.rs:13114 (7), `asked_spans` :13182 (7), `prot::set_run_old` VirtualProtect under `Arming::arm` (7; caller cut off at 16 frames) | CPU | 21 | 1.8 % | 0.8 |
| NOT LISTED | 465 distinct stacks of 1-5 samples | U_Lim: running or waiting unknown | 677 | 58.9 % | 25.4 |
| sum | | | 1,149 | 100 % | |

Totals: waits = 94 + 60 + 20 + 6 + 31 + 20 = 231 (20.1 %) as MAX read; GetWriteWatch = 53 + 10 + 33 = 96 (8.4 %) as MAX read.

Run 032434 lines in the same window (MEASURED): frame 40-48 ms, preparing 26-31 ms, copies 11-12 ms 35-40 MB; card's clock: nothing of ours queued 15.6 ms, 14.6 of it while the submitting thread worked; relay: 27.9 ms waiting for the card with nothing to land; settles 0.1 a frame (0.3 ms); honest pacing FLIP held 31.9-33.2 ms; texture refreshes 6.0 ms all threads (2.2 ms asking).

Where I differ from earlier notes. FRAME-SPLIT-1's lane table (exe da81db72b) put the wide wait at 4.3 ms with no relay wait inside it; here the wait is 94 samples and the asking's own waits are separate. I add the heap twin (46) and the `Lane::serve` idle reading. CARD-IDLE-1 attributes the card's idle to the lane, which this table breaks down. I did not repeat UMA-POSITIVE-2 sec. 1 (CPU inside refresh jobs) or STALL-STACKS-1 (DLSS JIT); neither shows up in this capture.

The two unknowns, and how to close them (MAX, next launch, no code): (a) the unlisted 59 %: `stacksample.py --threads "victory-submit" --top 600` (it kept 25; 490 distinct exist); (b) who holds the spans the asking waits for, and which helpers the front spread waits for: the same sampler over `victory-submit|victory-ask-early|victory-wide-0|victory-twin-beside|victory-heap-sync`.

## S2: what was built
`VICTORY_TWIN_BESIDE=1` (launch, default 0). Module `crates/victory-gpu/src/twinbeside.rs`. Sites:
- host.rs (the old `heap_twin::sync()` site, about :13042): with the switch, the stamp the sync needs (thread-local `NEEDS`) is read on the submitting thread (`heap_twin::needs_here`) and `heap_twin::sync_needing(needed)` is handed to the helper. Without the switch, the old line runs unchanged in the `else`.
- joins (`twinbeside::join`), each counted by place: before the sweep when nothing is behind (`Sweep`); before the sweep's settle, before the wait for writers, and before the stale settle without ask-once (`FlightWait`); right after the write watch was asked (`Asked`, the main one); before the front refreshes and the lists' steps (`Steps`, the catch-all); `Drop` (early returns).
- heap_twin.rs: `sync()` = `sync_with(None)` (reads NEEDS where it used to); `sync_needing` / `needs_here` added. Off path: same calls in the same order.
- host.rs `frame()`: `twinbeside::tick()` (one load when off) prints the line every 2 s.

Why it is safe (CODE). Between the hand-out and the main join the submitting thread runs `begin_sync_heaps` (its own thread; it reads title memory in place, not the twin: descriptor.rs:602), `refreshes_for_submit`, `count_under_others`, `plan_from_writers` (which only plans), `asked_spans` and the write-watch asking. None of them writes title memory or the twin, or waits for flights. The asking and the twin's askings already run concurrently today (the twin's ahead thread, TWIN_AHEAD=1, heap_twin.rs ~:3520, takes the same `SYNC_LOCK` and askings), and overlapping spans are serialized by `Asking::hold_spans`. The helper takes the same locks in the same order as that ahead thread, and the submitting thread holds neither while the sync is pending: no new lock order (LOCK_ORDER.md lists the twin's locks; `SYNC_LOCK` is newer than the anchors). If the helper panics, the panic is re-raised at the join, as it would have been on the old path.

Contracts (docs\contracts):
| rule | what the switch does | state |
|---|---|---|
| CP-A25 | the sync still starts after the title's submit call and ends before the lists go to the card: every write before the call is in the twin the submission reads | kept |
| CP-A2 | read moment: the twin's bytes are read up to the join, which is later than before but still before our first step and before the card runs the lists, so before the title can be told the work ran | SILENT; within CP-A2's design freedom (row 82). Same class as `COPY_ENGINE=pipe` |
| CP-A13 | descriptor heap memory read by the same code (write-combined, uncached reads) | kept |
| WT (journal, CP-A25 duty "no bookkeeping of ours may lose a write") | the same askings, on another thread. Concurrent askers are already the case today (TWIN_AHEAD, ASK_EARLY) | kept (CODE); NOT OBSERVED beyond the twin's canary, which is off in the profile (VICTORY_TWIN_CANARY=0) |
| stricter rule of ours (a write of ours between two submissions = two snapshots) | every join lies before the first step of ours that writes title memory (front refreshes, run_deferred) | kept |
Correctness observer: the twin's canary (`VICTORY_TWIN_CANARY=1`, LOST must be 0) can run in the same launch. Without it the twin's bytes are NOT OBSERVED beyond the ordering above.

What the switch cannot remove: the sync's own time when the asking finishes first (the thread then waits at `Asked`), and the sync when nothing runs beside it (the `Sweep` / `FlightWait` joins come early). The line shows both.

## Tests (tools\lock, module only)
`tools\lock run --kind test --owner LANE-FEED-1 -- cargo test -p victory-gpu --lib -- twinbeside:: --test-threads=1`. On 78dd17465: `test result: ok. 7 passed; 0 failed; 0 ignored; 2477 filtered out` (exit 0, `logs\lane-feed-1-test.log`). Mutation (the join before the writers wait removed): `the_joins_in_the_submission_come_before_what_they_guard` FAILED as it must (exit 101, `logs\lane-feed-1-mutation.log`); host.rs restored before the commit. Branch `max/lane-feed` 78dd17465 queued on the train; target dir deleted.
- `the_submitting_thread_goes_on_while_the_sync_runs`: the job waits for a flag the caller sets only after `begin` returned. MUST FAIL if the sync runs in place (the old way): it times out and asserts.
- `the_join_waits_for_the_whole_sync`: nothing runs after the join (the ordering rests on it).
- `every_sync_is_accounted_and_joined`: asked = beside + inline (busy, no helper); joined by place; the drop joins; line `unaccounted 0`, `not joined 0`.
- `the_line_shows_a_lost_sync`: a lost sync reads `unaccounted 1` / `not joined 1`.
- `the_joins_in_the_submission_come_before_what_they_guard`: a check of host.rs's source order. The hand-out is made once and the old call stays in the `else`; the asking comes before the main join, then the catch-all, then the front refreshes and the lists' steps; every settle, wait for writers and sweep between the hand-out and the catch-all has a join just before it. MUST FAIL when a join is removed or moved past what it guards.
- `a_panicking_sync_panics_at_the_join_and_the_helper_lives`.
- `off_is_the_old_path`.
Not run: the full check.py (the conductor's job), or a release build without cfg(test) (the train's check covers it).

## 4. The next launch (MAX decides; exe of the next train)
Profile-reflect5 + `VICTORY_COPY_ENGINE=pipeab` (the existing join-later switch for the largest wait; add `victory_gpu::copyengine=info` to VICTORY_LOG) + `VICTORY_TWIN_BESIDE=1` (launch-only: a second launch for its A/B, or a launch with it against 032434) + optionally `VICTORY_TWIN_CANARY=1`. Lines to read:
1. `heap twin syncs beside the submitting thread per frame (VICTORY_TWIN_BESIDE=1, LANE-FEED-1)`: `asked` should be about 12 (the twin line's 'host syncs made'), `beside` about the same, `on the submitting thread` 0, `unaccounted 0`, `beside but not joined 0`. `joined ... after the asking` should carry most. Many `before a wait for flights` or `before the sweep` joins mean little overlap. `found done at the join` near `beside` together with `the submitting thread waited` near 0 ms means the sync is fully hidden: the gain is the ms in `the syncs ran X ms on the helper`. If the wait is close to the run time, nothing was gained.
2. `heap twin sync per frame`: `host syncs made` unchanged; canary `LOST 0.00` if armed.
3. `COPY ENGINE ... PIPEAB`: the piped half's frame ms against the not-piped half (ARCH5-2 sec. 5), `WRITES OF OURS WHILE PENDING 0`, `planted` = `caught`.
4. Frame line ms/frame and preparing, and 'the card's clock' line ('nothing of ours queued' ... 'while the submitting thread was working'). The aim of both switches is to bring this down.

## Not built, and why (I_Lim unless said)
- The front spread wait (largest): `VICTORY_COPY_ENGINE=pipe` already exists (ARCH5-2, review-fixed in ARCH5-2-FIX-1). It was in the 16:44 counts launch for engagement only, never judged for speed. Building a second version would break "one owner per optimization".
- The heap round wait (31): the lists index the heaps, so they cannot go before the round ends unless a list is shown not to read the slots written this round (U_Lim: no per-list slot record exists; I_Lim to build).
- The `Lane::serve` idle (60): nothing is ready to submit. The lists come from the translators (HOST-RT-POOL-1 removed their buffer-making). Which input it waits for is U_Lim until behind.rs counts the reason.
- The askings (63 kernel + 20 hold): WATCH_BOUND measured no gain. Cheaper tracking (a physical record, PREP-ASK) is the I_Lim route. `VICTORY_ASK_BESIDE` (the submission's asking on another thread) exists and is off in the profile: it is a candidate for a later A/B and is not judged on the board.

## Sources used
- Stack capture and run log 032434 (MEASURED); the env read through `session_start.py --env` (redacted).
- Code graph: `graphify explain` / `query` for heap_twin sync and submit_inner found no node (the graph snapshot is older than this code), so every file:line above was read in this worktree.
- Anchors: LOCK_ORDER.md (the twin's locks; SYNC_LOCK is not listed), VICTORY_FLAGS.md (TWIN_AHEAD sites; COPY_ENGINE is newer than the anchors), CODEBASE_MAP.md (heap_twin entry, out of date).
- Contracts: CP.md rows CP-A2, CP-A13, CP-A25 and WT.md.
- Exa: not used (no Windows or driver behaviour question remained). Kit: not used (host scheduling only; the console rules involved are already in the contracts).
