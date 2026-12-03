# MAX-LEVEL3-1: `map_decouple=3` built (no protection change under the guards' lock on the write-fault path)

Written 2026-11-30 about 00:30 PC clock. Design: MAX-HOLDER-2.md section 4. No game run, not pushed, no exe made.

## 1. Build
- Worktree `work\build-max-level3`, branch **`exp/max-level3`** from the `exp/max-freeze` tip `3b20f0cdd`.
- Commit **`a65226be0`** "map_decouple=3: write faults change protection after letting go of the guards' lock". Author Marsietiss.
- The free-hook fix from HANDOFF-GUARDLOCK (`b301d6eb7`) is already an ancestor. Both free paths (`title_memory_freed` and `_walked_first`) wait for an opening. Nothing was ported.
- Test binaries were built into a **private target dir** (`build-max-level3\target`), not the shared `build-0.2.0-dev.6\target`. See section 5.
- No release exe yet. For a run: `cargo build --locked --release -p victory --features diagnostics` in this worktree.

## 2. What level 3 does (`VICTORY_MAP_DECOUPLE=3` / `set_switch map_decouple 3`; choices are now 0-3)
Level 3 is level 2 (D1 + D3 + D4) plus the following:
1. **`install::on_write`**: the level is read once per fault. The test is `alone = (guard_lock_split() || level >= 3) && open_alone_here(..)`. The notes change under the lock (`open_alone_note`). `VirtualProtect`/`keep_ahead` run after `drop(g)` (`open_alone_finish`). Aliased blocks and blocks being armed keep the locked path.
2. **`wait_opening`**, when the waiting thread is at level 3: it spins 64 times, yields until 20 ms, then sleeps 0.2 ms between looks. The wait is noted in `holders` as a wait for the new pseudo-lock **"an opening outside the guards' lock"** (`Lock::Opening`). The faulting thread is noted as its holder from the note until the block is writable, so the freeze holder's long-wait lines name the opener. The site is the caller's (`#[track_caller]`), for example `title_memory_changed` under PHYSICAL.
3. **Counters, level 3 only**, appended to the `map decouple=` line:
   `; level 3: <o> write faults opened their block outside the guards' lock, <l> still under it (<a> aliased, <r> being armed; the longest <ms> ms); <w> waits for an opening outside the lock (the longest <ms> ms, <s> slept); <p> protection changes over 50 ms (the longest <ms> ms by thread <tid> at priority <rel>, under the guards' lock|outside it)`
   - "Protection changes" are timed at every opening and guard-side protect site: `unguard`, `open_alone_finish`, `protect_alias`, `protect_here`, and `Arming::arm`.
   - Priority is `GetThreadPriority`: -15 idle, -2 lowest, 0 normal.
   - At levels 1 and 2 the line is unchanged, byte for byte.
4. **Freeze-holder stall stack lines, all levels, `VICTORY_FREEZE_HOLDER=1`**: `... stack of thread <tid> "<name>" (<role>; priority <0-31>, base <+n> of the class, affinity 0x..): <frames>`.
   - These come from the new `victory_loader::stack_and_priority_of`. `stack_of` is unchanged.
   - Note: `THREAD_BASIC_INFORMATION.BasePriority` is relative to the process class (0 normal, -15 idle). It is not 0-31, which the old `frames_of` doc implied.
   - In a normal-class process, an idle thread shows priority 1 and base -15.
   - The stall's lock line only lists "an opening" when it has a holder or a waiter, so the line at levels 0-2 is as before.

**Must-keep rules, as kept:**
- Writes are not lost: `protected`, `clean` and `PUBLISHED` are cleared under the lock. `PROTECTED` and `OPENING` stay set until the change is done. `guard` and `protect_alias` refuse a block whose `OPENING` bit is set. Every wait site already checks `OPENING` at every level.
- No wait under the guards' lock.
- No new lock in the order. The holders tables are leaf locks as before, and the slow-change record is atomics only.
- Notices still run under the guards' lock before a map call returns.
- Level 0 is the old path. It now also reads the level once per fault and once per `unguard`, and creates an empty holder token. There is no behaviour change.

## 3. Tests (RTX 5080 PC, no game running at the time, BUILD-HOLD around every cargo and test loop)
- **500 runs each at level 3, alone (`--exact`, one per process), 2,000 of 2,000 passed:**
  - `a_block_opened_outside_the_lock_is_not_guarded_again_before_it_is_writable_at_level_3`
  - `faults_opening_alone_race_askings_without_a_lost_write_at_level_3`
  - `no_write_is_lost_between_askers_when_faults_open_alone_at_level_3`
  - `freeing_waits_for_a_block_being_opened_outside_the_lock_at_level_3`

  The old split-switch versions are kept, and now share one helper with a `level` argument. `writes_to_views_are_not_lost` passes the caller's level to its threads.
- **New tests, 50 runs each alone, all passed:**
  - `a_slow_protection_change_does_not_hold_the_guards`:
    - Level 3, a 500 ms test delay in the opening: `guards()` takes under 50 ms, and an asking of other blocks takes under 100 ms while the block is still opening.
    - A second writer and `title_memory_changed` both wait. The latter returns only once the block is writable.
    - Both writers' bytes are present.
    - Level 0 (split forced off on that thread) makes `guards()` wait more than 200 ms.
  - `wait_for_an_opening_sleeps_after_20_ms`: a 300 ms opener. The waiter's CPU time is under half its wall time, and `holders::long_waits` names the wait, with the opener as holder in the `wait_line`.
- Also new: `the_level_three_line_says_what_still_waits` (gpu), `a_stack_line_says_the_threads_priority` (hle), and the loader stack test now checks priority, base and affinity.
- xmem `every_decouple_level_maps_the_same` now runs 0/1/2/3 and passed.
- Targeted set (`xmem watch stacks perf shader_cache urgent holders`, plus `freeze_holder` in hle):
  - gpu 93 passed; 92 + 1 known flake (`ask_first_completes...`) on a second run.
  - hle 29 passed, 1 ignored.
  - loader 2 passed.
- With `VICTORY_MAP_DECOUPLE=3` in the environment (every existing test on level 3), 3 runs:
  - gpu watch 80/80 twice; once `nothing_is_asked_ahead...` (known flake).
  - hle xmem 10 runs each at env 0/2/3: the same three flakes at every level (`transfers_shrink_the_title_budget`, `large_default_allocations_may_be_write_watched`, `copy_page_mappings_lets_a_title_map_run_between_ranges`), 1-2 each. Not tied to level 3.
- Full victory-gpu / victory-shader suites not run (left for a gap with no queued runs).

## 4. Whole watch suite at 8 threads: cross-test flakes (read this before trusting a red run)
- **Base (`3b20f0cdd`), 20 runs:** 17 ok, 2 failed, **1 hang** (killed). The failures were `what_the_kernel_writes_through_is_not_guarded_for_another_view` and `nothing_is_asked_ahead...`.
- **This branch, 20 runs:** 14 ok. The failures were 3 x the free-wait test (old or level-3 copy) at its *second* `guard` of a fresh view, and 3 x `ask_first_completes...`. A 30-run repeat gave 22 ok, 1 hang, and old tests failing at levels 0-2 (`freed_memory_leaves_no_notes...`, `guarding_outside_the_lock...`, `one_take_of_the_guards...`, `kernel_reads_into_guarded_blocks...`).
- **Cause, caught with a temporary dump (not committed):**
  - The block was `left_alone` because `Guards::changing` held `(b, b+1)`. Another test's `writes_to_views_are_not_lost::<3>` thread had unmapped a one-block view at that address under `title_memory_remapping()`.
  - The test's fresh `MapViewOfFile` got the same address before that `Remapping` was dropped.
  - So the guard tells the block as written. That is over-reporting, the safe side, not a lost write.
  - The pattern is pre-existing. The level-3 copy of the views race runs that helper a second time and adds to the address churn. Every such failure passes alone (500/500 above).
- The hang (1 in 20-30, base too) is not explained. Nobody looked at its stack.

## 5. Skipped / notes
- **Shared target dir is unsafe across worktrees.** A test build in a temporary base worktree (since removed) wrote artifacts with the same hashes into `build-0.2.0-dev.6\target`. The next build of this tree then took the stale loader rlib as fresh (E0425 on the new function) until the sources were touched.
  - Other agents sharing that target dir can get artifacts built from another tree's sources.
  - This tree now builds into its own `target`.
- Not done (MAX-HOLDER-2 "next-run logging" extras, outside the level-3 brief): repeated stall dumps during one stall, the 50 ms check of the freeze holder near 500 ms, and a thread-priority column in the stall's thread lines.
- An aliased opening outside the lock (the next step if the "still under it" counter shows long holds) is not done. It is the riskier one (Biskwit 7dfa5eb9).
- What judges it in a run: the `level 3:` part of `map decouple=` lines.
  - `still under it ... the longest` should be small.
  - `protection changes over 50 ms ... outside it` with `priority -15` confirms the starvation reading, and the freeze should be gone.
  - With the holder on, any long wait now names "an opening" and its opener, not the guards' lock.
  - Stall stack lines give the holder's priority.
  - The zero-code follow-up stays as MAX-HOLDER-2 says (`VICTORY_TITLE_PRIORITIES` unset, its own A/B).
