# MAX-THREADS-1: title_raise (P2), the title-affinity port, thread-call logs, freezelog2, max-ports merged

Written 2026-11-30 about 01:40 PC clock by the MAX threads agent. No game run, nothing pushed.
Kit: **GDKX 10.0.26100.9661 (2026.10)**. Doc paths are under `[kit-docs-root]/`. No kit binary was run, and no kit text went into code, tests or commits.

## 1. Branch and commits
- Worktree `work\build-max-threads`, branch **`exp/max-threads`**, from `exp/max-batch2` `e92e81464`. It has its own `target` dir.
- `0c4099987`: merge of `exp/max-ports` (84214018f page recycle, 61a5287ae DirectStorage priority + boost, ae7d3353c small-map open + refault counter). It merged clean. The level-3 timing in `open_alone_finish` is kept beside the small-map branch (checked by hand).
- `35490bfe5`: the affinity port and the thread-call log (`crates\victory-hle\src\modules\affinity.rs`, `modules\mod.rs`).
  - Credit: TG0000, [Marvisak/VIctory PR #3635](https://github.com/Marvisak/VIctory/pull/3635), which follows maren-halv/VIctory-Fast eb37550c.
- `26625ebff`: title_raise, the shim's bookkeeping and log line, and priorities on the freeze-holder thread lines.
- Author Marsietiss (noreply). Commit text is neutral.
- Not merged (warning from MAX-PORTS-1): `exp/scout-apply-7` ports the same two items under other names (`PAGE_NUMBER_REUSE` / `ONE_PAGE_BLOCK`). Do not merge both into one batch.

## 2. What the kit says, and the design that follows (own words, path per claim)
- On the console, title cores belong to the title alone. Where title threads share a core with OS work, the plain Windows priority and affinity rules apply. Source: `[kit-ref:5f6922a1]`, "Core indexing", about lines 380-418.
  - So a title IDLE thread competes only with the title's own threads. The title chose its priorities knowing every thread they compete with.
- The kit treats priority inversion only as a title bug, a low thread holding a lock that a high one needs. It names no inheritance and no boost (`[kit-ref:01422ba1]`, about line 119).
  - Our guards', views' and page-table locks, and the write-fault handler, do not exist on the console. A title priority that lands on them is our artefact, not the title's choice.
  - Raising the thread only for the time it is in our code leaves the title's scheduling contract as it was.
- The kit's own timing sample raises a thread's priority and mask around one piece of work and then puts back what it had (same doc, about lines 722-759). title_raise uses that same pattern, with one difference: it restores what the title asked for last, not the value it read on entry.
- Title masks are built for the console's core layout. The doc's advice is to give critical threads whole physical cores by masking the other logical core (same doc, about line 677).
  - The title imports `SetThreadGroupAffinity`, `GetThreadGroupAffinity` and `GetLogicalProcessorInformation` (MAX-GDKX-THREADS-1, Check). It does not import `SetThreadAffinityMask`, `SetThreadIdealProcessor(Ex)` or CPU sets.
  - On a PC, masks laid out for the console can land on processors our hot helpers also want (`cores.rs`), or on the two logical processors of one core.
  - The kit's PC guidance places threads from the real topology (`GetLogicalProcessorInformationEx` and CPU sets: `[kit-ref:a726844b]`, about lines 439-452 and 539-605).
  - That is the case for `VICTORY_TITLE_AFFINITY=ignore`, and for logging the masks first.

## 3. Switches (all default off, so the old path runs)

| Switch | Kind | What it does |
|---|---|---|
| `VICTORY_TITLE_RAISE` / `set_switch title_raise 0\|1\|alt` | **live** (perf + menu list) | 1: a title thread the shim gave less than normal runs at ABOVE_NORMAL inside our locked code. |
| `VICTORY_THREAD_CALLS_LOG=1` | launch | Log only. The title's SetThreadPriority and placement calls are logged once per (call, thread, value), with asked and given. GetLogicalProcessorInformation passes through, and its answer is logged once. |
| `VICTORY_TITLE_AFFINITY=ignore` | launch | The PR's switch name. Set/Get group affinity, the affinity mask and the ideal processor (Ex) are remembered and told back, and never given to Windows. |
| (with neither of the last two) | | The affinity module is not registered, so the imports resolve to the host as before. |

### 3.1 How title_raise works (`crates\victory-gpu\src\title_raise.rs`)
- **Bookkeeping, always on:** the shim (`kernel.rs` `SetThreadPriority`) notes each title thread's given value by thread id (`title_priority_set`). It also keeps a "below normal" flag. Nothing changes for the thread.
  - Cost: one `GetThreadId` and a table lookup per title SetThreadPriority call, switch off included.
- **Raise sites**, each an RAII `TitleRaise` with a per-thread nesting count:
  - `install::on_write`: from the take of the guards' lock until the block is writable, so the level-3 opening outside the lock is covered. The wait for another thread's opening at the loop top is not raised.
  - Every `Held` (each guards' lock take, from `guards`, `guards_timed`, `guards_urgent` and `Held::wait`). The raise is taken after the lock and put back after the lock is let go.
  - The xmem `Noted` locks: `physical()` (the views' lock of `XMemMapPhysicalPages`, `map_alias(es)`, `scatter` and the others), `page_table()` and `page_table_mut()`. Here the raise is taken before the wait.
- **Outermost entry:**
  - only for a thread whose flag is set and whose given value is below 0;
  - one `GetThreadPriority`: if the current value is not what the shim gave (for example the streaming lift moved it, or an old thread id was reused), it is left alone and counted as "not raised";
  - then `SetThreadPriority(ABOVE_NORMAL)`.
- **Outermost exit:** `SetThreadPriority` back to the shim's **latest** value.
- **A title SetThreadPriority while raised:**
  - kept, and given at the end, if it asks less than ABOVE_NORMAL;
  - given at once otherwise.
- **Cost for flagged threads:** 3 syscalls per outermost window. Other threads pay one atomic load and 2 to 3 thread-local reads.
- **Log line**, every 5 s at most while raises happen: `title raise (VICTORY_TITLE_RAISE=1): N times a title thread below normal ran our locked code at above normal (the longest X ms, thread T); K of its own priority changes kept for the end; R not raised (priority not as given); B title threads below normal`.
- **Hazard (as the check said):** a raised thread that spins in `wait_opening` takes CPU from a lower-priority opener.
  - On_write does not raise that wait.
  - `title_memory_changed` waits under PHYSICAL, so it is raised. At map_decouple 0-2 that wait spins and yields forever. **Run title_raise only with `VICTORY_MAP_DECOUPLE=3`**, which sleeps after 20 ms.

### 3.2 Affinity port (`affinity.rs`)
- The PR's code, with its switch name. Group 0 only. Thread ids are not forgotten.
- Added: a log-only pass-through mode, `GetLogicalProcessorInformation` (log mode only), and the sysinfo API set in the dll list.
- **Skipped: `VICTORY_CCD_SPLIT`.** It is two new files of topology and CPU-set code (`processors.rs` + `topology.rs`, about 430 lines) plus edits to `host.rs`/`dstorage.rs`. That is too large for this batch, and its effect on loading is unmeasured.
- Source fetched read-only via `gh api` into the scratchpad.

### 3.3 Diagnostics
- Shim line: `title thread calls: SetThreadPriority by thread C for thread T: asked A, given G[ (refused)]`.
- Placement lines: `title thread calls: SetThreadGroupAffinity by thread C for thread T: asked mask 0x.. group g; given to the host, which returned 1`, or `kept, not given to the host (VICTORY_TITLE_AFFINITY=ignore), told before 0x..`.
- Topology line: `title thread calls: GetLogicalProcessorInformation by thread C: N entries, n cores, L logical processors, P packages, level 3 caches [..]; cores [masks]`.
- At most 4096 distinct lines are kept.
- Freeze holder (`VICTORY_FREEZE_HOLDER=1`): every stall thread line now ends with `, priority P (base B)`, absolute 0-31, read from the system's thread list (`SYSTEM_THREAD_INFORMATION` +0x38/+0x3c in `freeze_counters::parse`). That covers running and ready threads too, not only the 12 whose stacks are taken. The stack lines already gave priority, base and affinity (level 3).
  - In this above-normal process: idle is 1, lowest 8, below normal 9, normal 10, above normal 11.

### 3.4 `tools-victory\freezelog2.ps1` (a new file; freezelog.ps1 is untouched)
- The same columns, plus two at the end:
  - `cpu_total_pct`, from `\Processor(_Total)\% Processor Time`;
  - `game_cpu_pct`, the game's `\Process(..)\% Processor Time` divided by the logical processor count, so 100 means every processor is busy.
- Smoke-tested for 6 s with no game (total column filled) and against another process (game column filled). CRLF and ASCII, as the original.

## 4. Tests (no game; BUILD-HOLD around every cargo and test set; targeted only)
- **New, gpu:**
  - `title_raise::` 5/5: nesting with an inner end leaving the thread raised; a change made while raised given at the end; a change asking for more given at once; threads that are unknown or at normal left alone; switch off not counted; a priority moved past the shim neither raised nor lowered; the log line.
  - `watch::tests::a_title_thread_below_normal_holds_the_guards_raised`: Held raise, an outer raise kept, switch off.
  - `watch::tests::a_title_thread_at_idle_opens_its_block_raised_and_comes_back`: a real write fault at level 3 with a 300 ms opening. The thread reads ABOVE_NORMAL from outside during the opening and idle after.
  - `watch::tests::raised_faulting_threads_all_come_back_to_idle`: 6 idle title threads fault for 200 re-guards, at levels 3 and 0. Each ends at -15 with nesting 0, and the last writes are present.
- **Repeat runs, alone (`--exact`, one process each):**
  - the three new watch tests: 20, 20 and 30 of 30 passed;
  - the level-3 lock tests, 20 each, all passed: the 4 split tests, `a_slow_protection_change_does_not_hold_the_guards`, `wait_for_an_opening_sleeps_after_20_ms` and `an_urgent_taker_is_not_starved_by_spinners`.
- **New, hle:**
  - `kernel::tests::what_the_shim_gives_is_what_a_raised_thread_comes_back_to`;
  - `affinity::` 5/5: the PR's three, adapted to the mode; log-only passes through and keeps nothing, once per value; the topology line;
  - `freeze_holder::tests::every_thread_line_says_its_priority`.
- **Merged ports:**
  - `a_block_with_a_smaller_mapping_opens_the_pages_that_exist` ok;
  - `page_numbers...` ok;
  - `workers_leave_low_priority_while_requests_wait` ok;
  - `dstorage` 33 ok (1 ignored).
- **Suites (single-threaded):**
  - gpu `watch::` 81/81 (also 80/80 with `VICTORY_TITLE_RAISE=1` in the environment, which exercises only the fast path);
  - `modmenu` 48/48 (the switch was added to the menu list, now 66);
  - `perf::` 5, `holders::` 4, `urgent` 2, `shader_cache` 2;
  - hle `xmem` 25 (1 ignored, also with the switch on), `freeze` 6, `kernel::` 7, `registry::` 2, `freeze_counters::` 2.
- Not run: the full victory-gpu / victory-shader suites, clippy, and the loader tests (loader is unchanged).
- Release build: see section 6.

## 5. What judges it in a run (one launch on the 225603 route; keep `VICTORY_TITLE_PRIORITIES=0` so the baseline stays the same)
- **Launcher lines** (on top of Play-max-batch2):

  ```
  set "VICTORY_MAP_DECOUPLE=3"
  set "VICTORY_THREAD_CALLS_LOG=1"
  set "VICTORY_FREEZE_HOLDER=1"
  ```

  `VICTORY_TITLE_RAISE` stays unset, so it starts at 0. Optional ports: `VICTORY_SMALL_MAP_OPEN=1`, `VICTORY_PAGE_RECYCLE=1`, `VICTORY_DSTORAGE_PRIORITY=below` + `VICTORY_DSTORAGE_BOOST_MS=16`. Run freezelog2.ps1 beside it, not freezelog.ps1.
- **A/B:** `set_switch title_raise 1 / 0 / 1 / 0` in phases of about 90 s. `alt` switches every 20 s, which is too short for holds that come minutes apart.
- **Within the first minute (log only, answers the affinity question):**
  - the `title thread calls:` lines: how many threads ask -15 or -2;
  - whether `SetThreadGroupAffinity` masks are narrow (one or two bits) and whether they fall on processors 0-13;
  - what the topology line told the title.
  - If the masks are narrow, `VICTORY_TITLE_AFFINITY=ignore` gets its own launch (launch-time only, and it changes the baseline).
- **In the ON phases:**
  - `title raise ...` lines with N > 0 (title threads do pass through our locks);
  - the longest raise in ms;
  - "not raised" should be small (a large count means something else moves those threads' priorities).
- **The key reading** is the level-3 `map decouple=` part, `protection changes over 50 ms (... by thread T at priority P ...)`:
  - ON phase, P = 1 (raised) and the change is still slow: it is **not** CPU starvation. It is the memory manager (reading iii), and P2 does not fix it.
  - OFF phase, P = -15 and slow, with ON phases free of such changes: starvation confirmed, and title_raise fixes it.
- **Stall lines** (if any): the holder's and the ready threads' `priority P (base B)`; a holder in an ON phase should read 11 or higher.
  - With freezelog2 at the stall seconds, `cpu_total_pct` near 100 points to reading (ii) (CPUs full). A low value with the holder ready points to a narrow mask (i) or (iii).
- **Per phase:** seconds with 0 frames, the worst frame, heavy fps and the ms median. Title_raise must not cost frame time: compare the ON and OFF medians.
- **Stop** once one slow protection change has been logged in each phase, or at 10 minutes.

## 6. Release build
- Command: `cargo build --locked --release -p victory --features diagnostics`, at `26625ebff`. It ran at below-normal priority, under BUILD-HOLD, in this worktree's own `target`.
- `build-max-threads\target\release\victory.exe`: sha256 `430644858454651E076593764C5312C4992CE34CEE4DB6B1D50751C87A22BC04`.
- `victory.pdb`: sha256 `59D95EF3692B1807F4E41A3B342B9A806DE4CB9D51897BFB329D7862497AC264`.
- Strings present in the exe: `VICTORY_TITLE_RAISE`, `VICTORY_THREAD_CALLS_LOG`, `VICTORY_TITLE_AFFINITY`, `title raise (`, `title thread calls:`.
- It is **not staged** into any run folder and no launcher was written. A run needs a fresh byte copy plus the lines in section 5.
