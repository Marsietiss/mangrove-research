# STALL-1: in-world freezes and memory headroom (Opus 5.5, 2026-12-06)

No game launched. Branch `max/stall` (worktree `build-stall`), off integration 2f08ee7f6.
Labels: MEASURED (named run / log line / lock log) / CODE (read at max/stall) / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Sources used: run logs 20261206-101620, -124110, -123522; `locks\log.jsonl` (cargo grants, PC time = UTC+2); WORKBOARD tail +
`archive\workboard\` (TITLE_RAISE, 204548, FREEZE-CYCLE, #4987, SECTION_MB, MAP_TIME); notes graph (graphify-notes: memory/mirror
query); code by grep in `build-stall` (code graph query not needed: the sites were named by the log lines). Kit: not used: no
title-visible rule is changed (windows are our copies, CP-A14; thread priority on the host is SILENT, WT note row 121). Exa: not
used (the question was our own logs).

## 1. The freeze table (run 20261206-101620, the user's 43 min, exe b95f76714, FAST profile, SECTION_MB=2, MAP_DECOUPLE=3)

All 25 windows with a frame gap over 0.5 s ('frame pacing' max_ms), free RAM and working set from the nearest 'memory limits'
line, and the cargo grants of `tools\lock` that overlap [gap start - 5 s, line] (MEASURED).

| UTC | gap s | free MB | WS MB | cargo up (lock grant) |
|---|---|---|---|---|
| 08:17:12 | 2.9 | 5395 | 13362 | - (world entry, first world frames) |
| 08:19:31 | 5.7 | 1199 | 15099 | UMA-HOT-GATE-1 (test) |
| 08:19:51 | 3.6 | 503 | 13835 | UMA-HOT-GATE-1 (test) |
| 08:20:09 | 13.3 | 1316 | 13797 | UMA-HOT-GATE-1 (test) |
| 08:20:29 | 2.9 | 2114 | 13939 | UMA-HOT-GATE-1 (test) |
| 08:20:49 | 1.8 | 5094 | 13774 | UMA-HOT-GATE-1 (test) |
| 08:20:59 | 2.9 | 5217 | 13778 | UMA-HOT-GATE-1 (test) |
| 08:22:10 | 2.7 | 4690 | 13935 | UMA-HOT-GATE-1 (test, released 10:22:11 PC) |
| 08:26:15 .. 08:29:17 | 0.5-11.8 (10 gaps: 0.8, 11.8, 0.5, 6.4, 5.6, 4.5, 1.6, 4.5, 0.5, 0.6) | 1580-4003 | 11717-12007 | ARCH4-CONSUMERS-1 (3 test grants 10:24:32-10:29:32 PC) |
| 08:39:27 .. 08:41:33 | 0.8-8.7 (5 gaps: 3.0, 8.7, 0.8, 1.0, 2.0) | 2238-6042 | 10337-11156 | FREECAM-MOTION-1 (tests 10:38:28-10:41:12, build to 10:42:09 PC) |
| 08:46:49 | 0.6 | 6326 | 10588 | - |
| 08:52:30 | 0.8 | 4616 | 13081 | - |

Reading:
- **22 of 25 gaps lie inside an agent's cargo test grant; all three bursts start within 1-60 s of a test grant and end with it**
  (MEASURED, 3/3). FUN-REVIEW-1 said "a cargo test ran beside part of it": it ran beside all of it. The two 'host memory
  pressure' lines (08:18:23, 08:26:06) are the same cause: free RAM fell as rustc rose (UMA-HOT-GATE-1 was granted at 10:18:32
  PC with 2.2 GB free).
- In burst 1 free RAM was 0.5-1.3 GB and the game's working set was trimmed by Windows 18.1 -> 13.8 GB while private stayed
  ~23 GB (= pages pushed out, then faulted back): paging (MEASURED shape; hard-fault counts not logged: U_Lim). Gaps 08:20:49 /
  08:20:59 / 08:22:10 came with 4.7-5.2 GB free and cargo still up: RAM alone does not explain them; CPU or disk contention by
  rustc/link is the other candidate (GUESS, U_Lim: no stacks or CPU counters in this run).
- The two TRAIN release builds of that hour (10:31:34-10:32:54, 10:43:36-10:44:48 PC, incremental) brought no gap > 0.5 s;
  the test builds (victory-gpu with tests, the heavy compile) did (MEASURED, 2 vs 3 events: small sample).
- **Without cargo: ~29 of the 43 min, 0 gaps over 1 s, 2 gaps of 0.6 / 0.8 s** (MEASURED). The user's pass bar (no gap over 1 s
  in 20 min, builds off) was in effect already met in that part of the run, at 4.3-6.8 GB free.
- Run 124110 (exe e01d8a089, freecam-follow flights): 24 gaps > 0.5 s; all but one inside TILED-NOACCESS-1 / RT-CUBES-1 /
  MAX-FOLLOW-FIX / TRAIN grants (MEASURED). **The one outside: 10:47:40Z, 3.4 s, 5.7 GB free, no cargo grant**: every thread of
  the process stopped logging 10:47:36.55 -> 10:47:40.27 (the 1-second entry-burst thread says "per 3.7 s"), 0.95 s after a card
  memory budget change (13534 -> 13900 MB). Whole-process stall, cause unknown (U_Lim: STALL_STACKS=15 did not fire, no
  FREEZE_HOLDER / MAP_TIME in that run). Run 123522's 13.7 s gap = train 12 + TILED-NOACCESS-1 test (board 12:38), not counted.

## 2. Causes, labelled

1. **Agents' cargo tests beside the game** = the in-world freeze bursts of 101620 and 124110 (MEASURED: 22/25 and 23/24 gaps in
   grants). Fix already applied by MAX at 13:17 (`tools\lock` config: 0 slots while any game is up, floor 4 GB). Not an emulator
   or title cause; the 0.4.6 "freezes" condition must be judged on runs with the lock at 0 slots (check `locks\log.jsonl` for
   grants inside the run, not only the board).
2. **The mechanism inside the bursts**: paging when free < ~1.5 GB (MEASURED shape: working-set trim + free 0.5-1.3 GB), plus
   CPU/IO contention at 5 GB free (GUESS). U_Lim for the split (no hard-fault or CPU-ready counters in our lines).
3. **Residual whole-process stalls without cargo**: one 3.4 s (124110), two < 1 s (101620). Mechanism U_Lim. Known shapes from
   12-01 (board 17:22-19:18): priority starvation of a lock holder ended by Windows' 3-4 s boost (FREEZE-CYCLE-1, MEASURED there)
   -> TITLE_RAISE=2; slow OS mapping calls holding our views' lock (#4987 family, GUESS) -> SECTION_MB=2 (on in 101620). The
   3.4 s one is the length of the starvation shape (3-4 s), but no holder was logged: GUESS.
4. **Memory headroom** (MEASURED 101620, steady world, no cargo): process private 24-26.9 GB, working set 10.4-14.2 GB, free 4.3-6.8 GB
   of 32; system commit 57-62 of 97 GB (other processes ~20+ GB of commit: 9 agents, their node/rustc, browsers). Our known
   counters: 'shared with the card' 3.3-3.8 GB (PC RAM: upload/readback heaps and windows), buffer_mirror_span 3.6-3.7 GB
   (card copies + window copies; card part is VRAM), texture staging 52-88 MB, spare scratch 113-189 MB, heap twin heap 185 MB.
   Private minus working set (~12-14 GB) is committed but not resident: it costs page-file commit, not RAM (CODE reading of the
   counters; which allocation holds it is U_Lim: no per-allocation attribution line exists). FUN-REVIEW-1's DLSS-performance
   -2.6 GB was one confounded plate: not re-measured here.

## 3. What was built (branch max/stall)

| commit | what | switch (default) | contract |
|---|---|---|---|
| 2dd6a2fcd | merge of `max/relay-progress` d8e4833fd = `max/title-raise3` 5f8084bbc (11 commits, reviewed twice 12-01, RUN OK) + `VICTORY_RELAY_WAIT_LOG`. **Verified missing before**: `git merge-base --is-ancestor 5f8084bbc integration` = false; integration's golden said title_raise 0,1,alt. Conflicts resolved: host.rs `Flight` keeps `prelude_alloc` and `handed`; port-list golden = integration's line with 0,1,2,alt; CHANGES entry. | `VICTORY_TITLE_RAISE` 0 (choices 0,1,2,alt); `VICTORY_RELAY_WAIT_LOG` 0 | host thread priority: SILENT (no kit rule; WT note row 121 lists the raise as code with no axiom). Nothing the title can read changes. |
| 5204bb7f9 | `VICTORY_PRESSURE_WINDOWS_MB=N`: while `residency::pressured()` (free < 3 GiB, cleared at 5 GiB, or shared memory low) the window sweep holds the host copies of title-memory windows to min(WINDOW_BUDGET_MB, N), coldest first; takes only what the fixed budget may take (table-only, no slot, not shader-written/pending, unasked 500 ms + 4 frames). Per-second line `pressure windows per second (...)`: looked = let go + refused (held by a list, held by a slot, shader-written or pending, asked lately, not needed) + unaccounted 0; MB let go; since-start totals; said after the table's lock is released. | 0 = off: the old sweep path byte for byte (the new branch runs only when set) | CP-A14 kept (our copies are a layer artefact; the next read copies again from title memory). Cost = re-copies in ms: NOT MEASURED. |

Not built, with reasons:
- No new lock/stall fix (step 4): the tables name no mechanism of ours; the only no-cargo stall has no holder data (U_Lim). Building
  a fix for an unnamed stall would be guessing. The instrumentation to name it already exists (below).
- No second memory trim: existing switches already cover the cheapest RAM levers and were not in the profile:
  `VICTORY_STAGING_TRIM=1` (friend's rig -0.5 GB), `VICTORY_WINDOW_IDLE_S=10` (friend's rig -2.8 GB; ours: the 10 s rule already
  applies below 12 GB free, CODE host.rs:638), `VICTORY_LOW_RAM=1` (sheds idle windows and host texture copies only under 1.5 GB
  free; off on 32 GB PCs by default). These are I_Lim-free: zero code, run them.
- Host settings (CODE/MEASURED reading, no change made): page file is in use (commit 60 of 97 GB limit, so commit is not the
  limit); the limit is resident RAM. Large pages: not worth it here (would pin, the opposite of what helps under pressure; GUESS).

Tests (targeted, through the lock; logs `W\logs\stall1-test-1.log`, `-2.log`):
- run 1 (one slot): victory-gpu 90 passed / 1 failed: `switches::tests::every_victory_variable_read_is_declared` names
  VICTORY_FREECAM_CONSISTENT, VICTORY_SEM_ROUTE, VICTORY_STALL_STACKS: all three read sites are byte-identical to integration
  (INHERITED, not this branch; VICTORY_RELAY_WAIT_LOG / PRESSURE_WINDOWS_MB / TITLE_RAISE are declared). Every title_raise
  test incl. the level-2 starvation pair, relay_progress, window_tests and pressure_windows (4) passed.
- run 2 (7 slots busy): victory-hle freeze_holder 8/8 pass; pressure_windows pass; title_raise 21/22: the hardware
  starvation test `level_2_a_ready_holder_below_spinners_on_its_cpu_is_not_starved` failed on its CONTROL (level 0 must
  starve: only 27.8 ms) while the machine was loaded; it passed in run 1. Timing-sensitive control, flake under load (MEASURED
  twice; not a level-2 failure). Run it alone before trusting it.

## 4. Self-check for the conductor (no eyes)

Purpose: does the integration exe + this branch freeze in world with no cargo up, across area changes?

Preconditions: `tools\lock status` shows slots 0 with the game up (config since 13:17); after the run, grep `locks\log.jsonl`
for grants between start and end: any grant = run invalid for freezes. Record free RAM at start (Task Manager or the first
'memory limits' line); close agents' heavy processes if free < 8 GB before launch.

Switches (FAST profile plus, CRLF lines):
`VICTORY_STALL_STACKS=1.5` (dumps every thread at 1.5 s and 3 s of no frame; 4 dumps a run, so the first stalls are named),
`VICTORY_FREEZE_HOLDER=1`, `VICTORY_MAP_TIME=1`, `VICTORY_RELAY_WAIT_LOG=1`, `VICTORY_TITLE_RAISE=2`, `VICTORY_SECTION_MB=2`
(already in the launcher), `VICTORY_PRESSURE_WINDOWS_MB=1024`. Check `MANGROVE_SETTINGS_SKIPPED=0` and each switch in env.txt
in the first minute.

Route (control port / victory MCP `teleport`; spots from `tools-ab\pose-*.json` and the 12-06 logs; z = ground + 3 m), hold each
3 min with the free camera parked or the player standing, then go on; two laps = ~24 min:
1. helipad (-870.1, 64.0) [pose-shop.json]
2. far south (-2941.8, -6449.7) [124110 flight end, ~6.8 km away: a full streaming change]
3. (-560.0, 60.0) [124110 flight end]
4. old shop front [pose-shop-front-old.json spot]
5. back to the helipad. Repeat.
(The bursts' own positions are not in the 101620 log: U_Lim; this route crosses areas instead.)

Lines to read: 'frame pacing ... max_ms=' (every > 500 ms: time), 'memory limits:' (free, working set), 'stall stacks N' (who
held what), 'freeze holder' dump lines, 'map time' / 'relay wait' lines in the 5 s before a gap, 'host memory pressure',
'pressure windows per second' (let go MB; unaccounted must be 0; 'sweeps under pressure 0' means the switch never acted).

Pass bar (the user's): no frame gap over 1 s in 20 min of world after entry, with no cargo grant in the run. A gap over 1 s:
read its stall stack first; if it names a lock of ours held across an OS call, that is the next fix (a new agent, one task).
Must-fail control for the bar: run 101620's 08:19-08:22 stretch fails it (13.3 s), its 08:44-09:01 stretch passes.

## 5. Not verified

- Nothing here ran in a game: TITLE_RAISE=2 on integration (the 12-01 RUN OK review was on 5f8084bbc's own base), the
  pressure-windows switch (bytes saved, re-copy ms, whether the shared-memory windows are the part Windows trims), the route.
- Whether residual stalls are starvation, slow mapping or the driver's residency work after a budget change (U_Lim).
- CPU/IO contention vs paging inside the cargo bursts (U_Lim; would need hard-fault and CPU-ready counters).
- The memory split private-vs-resident by allocation (U_Lim; no attribution line).
- The merge of relay-progress also brought its `freeze_holder.rs` dump additions; their tests are in the targeted set, the full
  check.py was not run (brief: targeted only).
