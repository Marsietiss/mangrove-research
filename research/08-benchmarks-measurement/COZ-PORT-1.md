# COZ-PORT-1: causal profiling (VICTORY_COZ) ported onto max/count-batch, made Coz-conformant

Worktree `build-count-batch`, branch `max/count-batch`, on top of WRITER-HOOKS stage 0 (fd2a8142a). No game run, no push, no merge. Every cargo went through `tools\lock.cmd` (owner COZ-PORT). Source read with `git -C build-coz show 34c540cfd` (read only). The histories share no commit, so this is a hand port, not a cherry-pick:
- send.rs `prepare()`: the Zone is placed after `began` (count-batch has the read-census kind guard before it);
- the `ID3D12Fence` test-import hunk is dropped (count-batch has it);
- the rest is ported, then fixed per BENCH-DESIGN-1 sec 7.2 and MAX's list.

## Commit

| SHA | subject |
|---|---|
| `684102ee1` | coz: the line's notes after the counts so the bench's reading takes them, every loop's pause pinned before its lock, the part test reads the time it was charged |
| `84c2eda0b` | coz: causal profiling (VICTORY_COZ=<region>[:<percent>] or <region>:slow:<percent>, off by default): a virtual speedup that delays every other frame-work thread of ours by its own unpaid share of a global delay count at lock-free progress points, with several threads in a region at once, waits forgiven, speedup sizes, a null region, the frame present as progress point, the copies' parts and guard fault handling as regions, and a slowdown mode; regions and progress points after 34c540cfd |

Gate, quoted:

```
- 15:05 CHECK build-count-batch 684102ee1 vs base 92670e84d: hostpoolcount 37/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 156/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 178/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 74/0; coz 15/0; NO NEW FAILURES; log check-logs\20261203-150114-build-count-batch.log
```

The menu failure is the known base failure; `VICTORY_COZ` is declared and is not in its list. New check group `coz` in `tools/check-groups.json` (filter `coz_`, one thread, paths coz.rs, coz/tests.rs, host.rs, host/send.rs, prepsplit.rs, queue.rs, land.rs, shadow.rs, descriptor.rs, watch.rs, list/thin.rs, texture/ahead.rs). That file was rewritten by a JSON dump (2-space indent): same content, new layout.

Release exe (tree clean, built 15:06 through the lock): `W\coz-exe\victory.exe` (a copy of build-count-batch\target\release\victory.exe at 684102ee1, kept aside), 15,541,248 B, SHA256 `3231DE56967AF8EACE811663DE8F0A3B93577CF9AC85CDCD3655D39B8A99C9E2`. Make a fresh byte copy for the run.

## The switch (launch, `VICTORY_COZ`, declared with `launch_var!`)

| value | meaning |
|---|---|
| unset / empty | off. Each site does one relaxed load (a `OnceLock`) and nothing else: no clock, lock, allocation, sleep or kernel call |
| `<region>` | a 100 % virtual speedup of the region |
| `<region>:<percent>` | a speedup of 0-100 %. `0` times the region and inserts nothing: the behaviour of off, with the bookkeeping only |
| `<region>:slow:<percent>` | a slowdown: the region's own thread spins `percent` of each run's time at the run's end, inside the region; no other thread is delayed |
| anything else | a warning, off |

Regions (all `[a-z_]+`, as the bench's regex needs):
- `null`: exists, never runs; the control.
- `ask`: `watch::kernel_written`.
- `prep_copy`: send.rs `prepare`, `take`, `run_job`.
- `copyback`: the card fetch.
- `land`: `RelayBack::merge`.
- `desc`: `descriptor::sync_heaps`.
- `gpu_wait`: `relay_wait` and the settle wait. A wait.
- `guard_fault`: the guard's write-fault handling on the title's threads, from the writers' census to whichever return.
- The 16 COPY-TIME parts of prep_split, each charged with the submitting thread's EXCLUSIVE time in that part (prepsplit.rs `switch_part`): `fan_wait`, `ask_kernel`, `ask_guards`, `ask_rest`, `stale`, `reads`, `lock_journal`, `lock_guards`, `lock_ranges`, `lock_copy`, `lock_texture`, `lock_mapping`, `buffers`, `tex_hash`, `tex_detile`, `refresh_rest`.
  - The parts are cut only with `VICTORY_PREP_SPLIT=1`. A session on a part needs `VICTORY_PREP_SPLIT=1` in EVERY arm, the OFF arm included. Without it, the line says `NOT REACHED`.
  - `fan_wait` and the `lock_*` parts are waits.

## How it is Coz (each of MAX's points)

1. **Every other thread is delayed (per-thread debt).**
   - A global count `GLOBAL` (ns) holds all delay inserted. Each thread keeps its own count (thread-local).
   - A run of the region for `d` adds `s*d` (`s` = the size) to the global count AND to the running thread's own count, so it never pays for its own run.
   - Every other frame-work thread, at its progress points (`coz::pause`, at the top of its loop, before its lock), sleeps `global - own` and adds what it REALLY slept to its own count. Oversleep is prepaid, so over a second the paid delay follows the inserted one.
   - A debt under 0.2 ms is carried; one pause sleeps at most 100 ms.
   - A thread joins the count where it stands when it first takes part.
   - A thread that waited for work from another (`coz::idle` around the wait) is forgiven the delay inserted meanwhile. This is Coz's rule: the waker has paid it.
   - Waits on the card are NOT forgiven, because the card is not delayed.
2. **Speedup sizes:** `<region>:<percent>`, so doses 0/25/50/100 give dose-response. 0 % inserts nothing: no pause, no sleep (test).
3. **Several threads in the region:** each run is credited to its own thread and paid by the others. Two threads in the region each pay the other's run, a third pays both (test). A region nested in itself on one thread is timed once, the outer run.
4. **Null region:** `VICTORY_COZ=null`. No site charges it: 0 ms, 0 pauses, no debt (test).
5. **Progress point: the frame present.** `crate::queue`'s `present` (the title's Present into our code) calls `coz::progress()` first, before anything of ours is locked. The presenting thread pays its share there, as every thread must for a true virtual speedup.
   - The frame clock (the frame line and the pacing line) is NOT altered.
   - Instead, what the presenting thread slept at its presents is printed as the line's `sleeping` value: the delay the frame clock carries. Every other thread was delayed by the same inserted amount.
   - So **virtual frame ms = frame line ms - `sleeping`**. This is the estimator the bench already applies when `all_threads_delayed` is set (`m - slept`).
6. **Regions:** the existing six, `guard_fault`, and the 16 COPY-TIME parts (above).

**Slowdown mode (small, built):** `<region>:slow:<percent>`. Built-in dose-response, and no pause anywhere. Its sensitivity is (frame ms on - off) / ms spun. The line prints 0 pauses / 0 asked / 0 slept for other threads, so the bench's speedup slope over slowdown runs reads the same sensitivity with the sign turned. Speedup equals slowdown only where the frame is locally linear, so a fix still needs its TIMING A/B.

### Progress points (threads delayed)

| thread | pause site | idle (forgiven) |
|---|---|---|
| sender (`victory-send`) | top of its loop, before `SENDS` | around the wait for a handoff |
| late helper | top, before `line()` | around its wait |
| relay worker | top, before `line()` | around its wait |
| card clock watch | top, before its state lock | around the wait for a target (not the fence wait) |
| heap sync (`victory-heap-sync`) | top, before `rounds()` | around the wait for a round |
| landing pool helpers (`land::Pool::help`) | after a job is taken, `state` dropped | from the end of a job to the next taken |
| wide helpers (`victory-wide-*`) | top, before `jobs` | around the wait for a job |
| list translators (`victory-list-*`) | top, before `READY` | around the wait |
| uploads ahead | top, before `QUEUE` | around the wait |
| the title's presenting thread | `queue::present`, first statement | none |

**Not delayed:**
- the title's other threads (D4: not ours to stop);
- the async submit lane (`VICTORY_ASYNC_SUBMIT`, its loop is inside `LANE.serve`);
- threads doing no frame work (menu, timeline, pipeline makers, trims).

Regions competing with those show a smaller answer than Coz would.

## Log (target `victory_gpu::host`, info, once a second, after the send line)

Speedup:
```
causal profiling per frame (VICTORY_COZ=<region>, speedup <pct>%): X ms in the region itself; other threads took P pauses for it, asking A ms and sleeping S ms (at the frame present, the progress point: the delay the frame clock carries, so the virtual frame ms is the frame line's minus it); our frame-work threads (T so far) took P2 pauses, asking A2 ms and sleeping S2 ms; delay inserted I ms (the speedup size times the region's time)[; note]; O ms still owed
```
Slowdown:
```
causal profiling per frame (VICTORY_COZ=<region>, slowdown <pct>%): X ms in the region itself; other threads took 0.0 pauses for it, asking 0.00 ms and sleeping 0.00 ms (a slowdown delays no other thread); inserted into the region on its own thread N times a frame, asking A ms and spinning S ms (...)[; note]; O ms still owed
```
Notes in brackets:
- `null`: "it never runs, so it must read 0";
- waits: "read it as a control, never as a ranking";
- parts without prep_split: `NOT REACHED: the copies' parts are cut only with VICTORY_PREP_SPLIT=1, in every arm`.

`O` = what the presenting thread still owes (global count minus its count after its last present).

What `tools\bench\bench.py` reads (its `COZ` regex, unchanged):
- `^causal profiling per frame \(VICTORY_COZ=([a-z_]+)(?:, (speedup|slowdown) (\d+)%)?\): ([\d.]+) ms in the region itself; other threads took ([\d.]+) pauses for it, asking ([\d.]+) ms and sleeping ([\d.]+) ms.*?; ([\d.]+) ms still owed`.
- The line matches it: region, mode, dose, charged, pauses, asked, slept, owed. In the first build (84c2eda0b) the note sat right after "in the region itself", which the regex's literal `itself; other threads` does not take. It is now after the counts (684102ee1). Checked two ways: the real regex in Python against the four forms (speedup, null with its note, slowdown, a part NOT REACHED), all parsed; and a test (`coz::tests::bench`, the regex by hand) run on the lines the tests make.

The bench's `COZ_IMPL` table needs an entry for this commit (bench.py ~:56). Proposed: `'684102ee1': all_threads_delayed=True (our frame-work threads and the presenting thread), speedup_sizes=True, per_thread_debt=True, null_region=True, title_threads_delayed=False, progress_thread_never_pauses=False`. Its C4 then needs a new rule: the presenting thread pauses, and its pause is the printed `sleeping` that the estimator subtracts. Today `progress_thread_never_pauses=False` refuses the ranking ("the implementation may pause the presenting thread"). Proposed flag: `progress_pause_subtracted=True`, treated as passing C4.

The recipe `recipes\coz-still-loadin.json` must also change:
- its `commit` and `exe_sha256` to this exe;
- `null_region` to `null` (not `copyback`, which charges here);
- `doses` to at least two (e.g. `[50, 100]`, with arms `VICTORY_COZ=ask:50` …);
- any part region needs `VICTORY_PREP_SPLIT=1` in every arm.

## Must-fail (each single-change plant failed the named tests; tree restored after each)

| plant | failed |
|---|---|
| C1 a region timed with COZ off (or another region chosen) | `coz_off_means_no_pauses`, `coz_the_null_region_charges_nothing` |
| C2 the null region charged (any part charges) | `coz_the_null_region_charges_nothing`, `coz_a_part_of_the_copies_is_a_region` |
| C3 one sleeper takes the whole debt (34c540cfd's model) | `coz_a_new_thread_joins_where_the_count_stands`, `coz_every_other_thread_pays_the_debt_once`, `coz_several_threads_in_the_region_each_owe_the_others` |
| C4 the thread that ran the region pays for it | `coz_every_other_thread_pays_the_debt_once`, `coz_several_threads_in_the_region_each_owe_the_others` |
| C5 the speedup size not applied (0 % pauses) | `coz_a_dose_inserts_its_share`, `coz_size_zero_never_pauses`, `coz_the_progress_point_and_the_line` |
| C6 a wait not forgiven | `coz_an_idle_thread_is_forgiven_what_came_while_it_waited` |
| C7 a pause moved inside the sender's lock | `coz_the_sites`. Its first run was caught only by a timing-flaky part test, because the pin asked for one well-placed pause per file. The pin now counts every loop's (host 4, wide 1, lists 1), and the part test reads the charged ms with a tolerance. Re-run: caught by `coz_the_sites` |
| C8 the progress point's pause not kept apart | `coz_the_progress_point_and_the_line` |
| C9 a nested run charged again | `coz_a_nested_run_is_timed_once` |
| C10 a slowdown put on the other threads | `coz_a_slowdown_is_inserted_in_the_region`, `coz_a_part_of_the_copies_is_a_region` |
| C11 the copies' parts not charged | `coz_a_part_of_the_copies_is_a_region` |
| C12 a new thread pays the debt from before it took part | `coz_a_new_thread_joins_where_the_count_stands` |

MAX's required must-fails map to these:
- COZ off = no pause: C1.
- Null region = no debt: C1, C2.
- No sleep while a lock is held: C7, plus `coz_the_pause_point_holds_no_lock` with its control.
- Per-thread debt sums correctly: C3, C4, C12, and the asked-total assertion.
- Size 0 = no pause: C5.

C2, C7, C10 and C11 were re-run on 684102ee1.

Tests (the new `coz` check group, filter `coz_`, one thread):
- `coz::tests`: `the_values`, `off_means_no_pauses`, `the_null_region_charges_nothing`, `size_zero_never_pauses`, `every_other_thread_pays_the_debt_once`, `several_threads_in_the_region_each_owe_the_others`, `a_dose_inserts_its_share`, `an_idle_thread_is_forgiven_what_came_while_it_waited`, `a_new_thread_joins_where_the_count_stands`, `a_slowdown_is_inserted_in_the_region`, `a_nested_run_is_timed_once`, `the_progress_point_and_the_line`, `the_sites`;
- `host::split_tests::coz_the_pause_point_holds_no_lock`: ported and reworked. With `SENDS` and then `line()` held by the test, a pause pays a real 3 ms debt and returns. A control thread that takes the held lock is caught by the same time-out;
- `prepsplit::copytime_tests::coz_a_part_of_the_copies_is_a_region`: exclusive time, a nested part not charged, a slowdown spun inside the part and booked to it;
- `the_sites` also pins that every loop's pause comes before the block that takes the loop's lock (no lock taken just before it).

## What a Coz session can and cannot tell

**Can:** at one fixture and draw band, for each region, the frame-ms a speedup of that region would save (causal fraction × region ms), with dose-response (≥2 sizes) and the controls:
- OFF between runs;
- `null` reading 0 and within the A/A floor;
- the presenting thread's `sleeping` ≈ `asking`;
- `owed` small.

Ranking guard, asking (`ask`, `ask_guards`, `ask_rest`), refresh reads (`reads`, `stale`, `buffers`) and texture hashing/detiling against each other decides whether JOB 3 stage 1 (hooks) is worth building. `guard_fault` asks it from the title threads' side.

**Cannot:**
- What waits would save (`gpu_wait`, `fan_wait`, `lock_*` are controls). A wait is shortened by speeding what it waits for, which is another region.
- The effect of competing with the title's own threads (D4: they are not delayed, so contention with them is under-read).
- Anything at another fixture or draw band.
- A ms credit by itself: the fix's TIMING A/B is still required.
- Timer rounding below ~1 ms makes small regions (< 0.2 ms a frame) noisy. Their debt is carried and paid in larger sleeps, which is right on average and coarse per frame.
