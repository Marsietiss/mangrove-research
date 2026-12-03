# MAX-SUBMITSPLIT-1: SUBMIT_SPLIT + TABLE_SAME ported (2026-11-30)

Branch `exp/max-submitsplit` = **17b1d9bab** on exp/max-aliasprotect ec5e81c45, worktree `W\build-max-submitsplit`, own target dir.
Not pushed, no game run. Source: trustno1-coder #3809 (KruIN689, [T] RTX 5080 + 9950X3D, 1440p native, 2+2 A/B of 3.5 min:
30.9/30.1 -> 36.4/34.2 fps; frames >50 ms per 1000 29.2/44.1 -> 1.8/24.5; submit thread 27.6/32.6 -> 26.2/26.0 ms).

## 1. Kit answer (GDKX 10.0.26100.9661, `KIT\` = [kit-docs-root]/)
Question: what ordering does the console guarantee between a title's command-list submissions, fences and the CPU-visible state they
read, and do split submissions / skipped "same" table entries keep it?
- **One queue is FIFO.** Work given to a queue runs in the order it was given. The kit's ExecuteCommandLists page says that an
  unclosed list executed early holds back *all later work on that queue* until it is closed
  (`[kit-ref:a0fa9fb2]`, Asynchronous execution).
  A Signal goes behind the work before it on that queue (`[kit-ref:2c64e5ef]`; SignalX adds flush control).
  Between queues and engines, fences are the only ordering. There is no implicit flush at list or ExecuteCommandLists boundaries
  (already mined: MAX-GDKX-TRACKING-1, MAX-FENCE-1 s1, MAX-DRAIN-1 s1).
- **Descriptors are memory, not versions.** Shader-visible descriptor heaps are GPU memory the CPU writes directly (write-combined;
  the old cached read-only alias is gone: `[kit-ref:2ab7229e]`, "[REDACTED: kit quote]").
  The GPU reads a record when the draw *executes*, not when it is recorded. The title keeps records (and constants) of in-flight
  work unchanged by its own fences/frame period (MAX-FENCE-1 s1: "the console never versions anything").
- **What our host must keep:** (a) queue order = fence-value order = the title's submission order; (b) a host slot shows what the
  title's record says when the GPU reaches the draw, and per-list state (barriers, refreshes) is in the list before it runs.
- **SUBMIT_SPLIT keeps (a):** fence values are still given under the submission lock in submission order. Published ones go to
  the queue only from victory-send, in that order. Every other submission (present copy, sync, switch off) first waits for
  `wait_sent` under the lock. Nothing of a published submission reaches the queue early: the card sync list, the from-writers
  copies, the lists, the compare and the Signal all go from the sender, in the old order. The relay fetch is on the copy queue,
  ordered by fences. CPU-side snapshots (bytes taken, card_ahead notes, placed copies) are made before publishing, so later
  title writes cannot reach them. **Kit-consistent.** Host slots made during N+1's preparing can reach N before N runs, but
  that was already true with N on the queue and not yet executed. No new exposure.
- **TABLE_SAME keeps (b), with one caveat:** it skips the mirror/readable work only when the record words, heap, handle, kind,
  tested-depth target and the list's epoch are all unchanged. A changed record or any list change (`changed_something`, reset)
  redoes it. Mirror is idempotent per record, and slots are read at execution, so the skip changes nothing the card reads.
  Caveat (INFER, upstream has the same): suppose another thread nulls this host slot as stale (a view of overlapping texture
  memory) between two draws of the same list. With the skip, the second draw does not re-make it. Without the skip it would be
  re-made before submission. This is rare; watch for flicker/black in the A/B.

## 2. What each does (ours vs upstream)
- **submit_split** (`VICTORY_SUBMIT_SPLIT`, live 0|1|alt; `split_send()` asked once per submission in `send_late`): upstream
  #1418 = Biskwit d5bd9d8 + yeedgrthfgv's review fixes e4a9e1c60 / 290ce3d38 / b3b35639f(part) / 5b091e7cc / 608332a3e. OFF_LINE
  (680586d2f) was **not** ported: #3809 does not set it. Our differences:
  - Ours has REFRESH_FROM_WRITERS (on in our launchers, ~2.5 of 18 submissions/frame in batch8). Its list went to the queue on the
    lane, so it would have jumped ahead of unsent published ones. It is now recorded on the lane (its CPU notes are made there)
    and executed by the sender, between the card sync list and the lists.
  - Our card_before has the SEND_OVERLAP parallel path, lazy select/sweep and flight capture. It is split into
    `card_gather`, `card_whole` and `card_record`; the old path calls them in the old order. With the split, `card_take` uses
    `send::take` (no overlap) on the lane, and the sender records with the bytes already taken.
  - Copy-queue check: instead of upstream's OnceLock `relay_copying`, `RELAY_FETCH_COPY` is set when the relay makes its fetch.
    No publishing happens until the fetch is known to be on the copy queue. `make_relay_fetch` is otherwise unchanged.
  - Excluded: upcheck, flight capture, VICTORY_LEVELS_ON_DEMAND (tiles map on the drawing queue at preparing).
  - Upstream's skip of `land()` on the lane is not taken (our LAND_ON_HELPER path stays as it is).
- **#3103 (qlfu; ghptc's comment)**: they found unlocked relay waits changing the lock holder's telemetry, and WHY_SYNC
  racing the sender's tail. Ours: the sender uses `sender_wait` (no counts). Once anything was published, `settle_now(WHY_SYNC)`
  never takes the unlocked path: it takes the lock, settles, then calls `wait_sent()`. Other unlocked settles use
  `relay_wait_unlocked`. Their `settle_for_sync_fence` changes in draw.rs are not ported: that is a SETTLE_UNLOCKED issue and
  not a split one (SETTLE_UNLOCKED is unset = 0 in our launchers). In ours, a published flight is in LINE before the lock is let go.
- **table_same** (`VICTORY_TABLE_SAME`, live 0|1|alt): 101Leafy 426f5764a, in `State::table_entry`. A thread-local cache of 256
  entries per list epoch; UAVs are excluded. Counts go to the live-switch line ("table entries not made afresh per frame: N, M of
  them left as they were"), in batches of 1024 per thread. Our READY_ONCE (fresh tables) is the same idea, kept as is.
- **LAZY_COMPARE_MB=64 + LAZY_NARROW=1** are already on in our batch launchers (Play-max-batch8.cmd), so #3809's "on" adds only
  the two new switches. Its "off" must turn those two lazy switches off too.

## 3. Tests (victory-gpu lib, --test-threads=1, debug, RTX 5080)
- New: `host::split_tests::published_submissions_reach_the_card_in_their_order`. 24 lists each copy the head into a trail, then
  write their number. Run all published, mixed (every 3rd under the lock), and with a fast and a slow (3 ms) sender: the trail
  equals the old path's [0..23], and fences rise by 1. `wait_sent_returns_when_the_sender_is_done`,
  `waits_without_the_submission_lock_leave_its_counts` (#3103 port). `draw::tests::table_same_leaves_what_the_card_reads_as_it_was`
  uses a placed heap and two title textures, with 6 draws (record rewrite at 2, list change at 4). On vs off: the same host-slot
  record key and depth double read; on skips 3 of 6.
- Each new test passed 30/30 alone with --exact. Mutations: dropping `wait_sent` for unpublished submissions makes the order test
  hang (the fence goes backwards, and the test timed out); dropping the record from the key, or the depth flag on skip, fails the
  table test.
- Targeted groups all pass: split_tests 3, perf:: 5, modmenu 48, late_tests 22, draw::tests 6, descriptor::tests 15, send 2,
  stamps 2, a_late_texture 1, card_steps 24 (+1 ignored), flight 15, lazy 10. `cargo check` passes with and without `diagnostics`.
  The full suite was not run (the game-run priority rule).

## 4. Judge plan (one run; heavy spot walk, ABAB at matched draws, cap as batch8)
- Exe: release build of 17b1d9bab (not built yet). Launcher = Play-max-batch8.cmd + nothing new at launch; flip live via `set_switch`.
- **A** = #3809 off: `submit_split 0`, `table_same 0`. The two LAZY switches are launch-time, not live, so the four-way A/B needs
  launches: run 1 with the batch8 env minus VICTORY_LAZY_COMPARE_MB / VICTORY_LAZY_NARROW (= #3809 "before"), run 2 with batch8
  env + VICTORY_SUBMIT_SPLIT=1 + VICTORY_TABLE_SAME=1 (= "after"). Inside run 2, the two live switches alone are checked ABAB
  (`submit_split alt` / `table_same alt`, 20 s halves) at matched draws.
- Read per phase: fps, us/draw, prep ms, **frames over 50 ms per 1000**, and the line "the thread that sends prepared submissions,
  per frame: sent / worked ms / waiting for landings / other submissions waited", plus "table entries ... left as they were".
- Stop early (STOP-RUN) if any of: a "published submission is not in the line" fail, a device removal, or "the thread that sends
  ... panicked". Picture checks for the user: shirt rainbow and texture flicker (TABLE_SAME caveat), skin/face pops (split order).
- Expected on our hardware, from #3809: about +4-5 fps native, long frames down sharply; batch8's lane is about 24 ms prep.
