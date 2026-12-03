# Handoff: guard lock (2026-11-29)

## UPDATE, 21:16 local: read this first (it replaces anything below that disagrees)
- **Now in the code:** commit `b301d6eb7`, included in Mangrove 0.3.0-dev.1 (`02257a00f`). **Off by default** (`VICTORY_GUARD_LOCK_SPLIT`, live `guard_lock_split`). No PR was opened. The port below is done, so do not port it again.
- **Bug found and fixed:** `title_memory_freed` did not wait for a block being opened outside the lock, and the runtime frees the memory right after that call. A late `VirtualProtect` could land on freed or new memory. `GUARDLOCK-1.md` wrongly says frees were covered. The free hook now waits. The new test, `freeing_waits_for_a_block_being_opened_outside_the_lock`, **fails without the wait and passes with it**.
- **Still open:** a new opening can start between the hook and the actual free (the old code has a similar gap). The 4 early test failures are **still unexplained**; nothing shows that this bug caused them.
- **Stress tests (fixed version, run before the commit):** the 3 original tests passed 500 times each, 1,500 in all. The full `victory-gpu` suite passed (804), including the new test. The new test was not looped.
- **`tile_lists` overlap checked:** `let_go` releases `RANGES` before the guard code takes its lock or waits. No deadlock found.
- **New A/B, run 203644** (build `1a0a9c1b6`, heavy spot, on foot, clock 12, n 7 a part, no build running when checked). Stopped after 5 of 6 parts because the user wanted to play:

| Part | Split | Median ms | Draws | us/draw | Summed lock wait |
|---|---|---|---|---|---|
| 1 | off | 48.9 | 5,873 | 8.33 | 38.2 ms |
| 2 | on | 48.9 | 5,926 | 8.25 | 30.9 ms |
| 3 | on | 51.6 | 6,046 | 8.53 | 31.9 ms |
| 4 | off | 47.7 | 5,716 | 8.34 | 36.9 ms |
| 5 | off | 50.4 | 6,113 | 8.25 | 38.2 ms |

- **Result: waits fell about 17% (about 6 ms, summed over all threads), but frames were not faster.** Waits went down with it on and back up with it off, so the switch is the likely cause. It fails the keep rule, and a sixth part could not have changed that. Draws varied by 6.9%, above the 5% limit, so small differences mean little. An earlier try in the same run was thrown out: main's F press had put the player in the car.
- **Free play** with it on (also with `tile_lists=both`, and `cascade_alpha=skip` for part of it): the user said it "looks okay", and the log had no crash-type lines. That does not prove it is safe.
- **Low-core CPUs: not tested.** `wait_opening` spins 64 times, then loops on `yield_now` and **never sleeps**, so it could be slower there. It needs a real wait (for example `WaitOnAddress`) and new stress tests first. `VICTORY_WIDE_THREADS` (8 in the launchers) is a separate thing to test, and needs no code change. The launcher clears outside values, so set it in a copy.
- **Keep it off.** Do not repeat this A/B as it is. Only continue if a new counter shows that the **submitting thread alone** waits at least 1 ms a frame for this lock, or if there is a real low-core PC to test on. The steps below are otherwise history.

---

## Status
- **Problem: real.** Threads wait for each other at the single guards' lock in `crates/victory-gpu/src/watch.rs`.
- **Fix `guard_lock_split`: unproven.** It is not in 0.3 and not merged. Do not ship it.
- **Next:** stress tests first, then a matched A/B. Do not re-run the old exe (its config was already judged).
- **Paused.** No agent is running on this. Get the user's OK before starting one.

## Read first
1. `GUARDLOCK-1.md`: design, safety rules, what to watch for.
2. `WORKBOARD.md`: search `exp/guard-lock f0fe2213d` (the A/B verdict), `GUARD-LOCK PROFILE 082858` (first profile) and `CONFOUND for the spawn bisect` (why time of day matters).
3. `PERDRAW-REFRESH-DESIGN.md`: line 24 (current lock cost) and change 3 (`wc_open`).

## Where things are
| What | Where |
|---|---|
| Fix | branch `exp/guard-lock`, commit `f0fe2213d`, worktree `build-exp-guardlock`, base dev.20 |
| A/B run | `bvh-runs\20261129-122148-exp-guardlock-series-s-play\victory.log` |
| Code (line numbers at `92a063ef2`, private 0.3 head) | `watch.rs`: `guard` 2756, `protect` 2985, `protect_alias` 3255, `protect_here` 3294, `open` 3381, `writing` 3475, `kernel_writing` 3514, `title_memory_freed` 4038, `title_memory_changed` 4107 |
| `wc_open` (alternative) | `build-exp-perfbatch2` at `ec2ad4a23`: **uncommitted** work (10 changed files plus untracked `perfbatch.rs`), untested. Do not reset or clean this worktree. |

## What the fix does
With the switch on (live, default 0), a write fault on one guarded block (not aliased, not being armed) updates its notes under the lock and sets the block's bit in `OPENING`. It then drops the lock before calling `VirtualProtect`. Anyone who needs that block waits for the bit to clear. All other cases keep the old path.

## Evidence

### Lock waits (read from the A/B log on 2026-11-29, after the verdict)
Medians per phase. The first 2 lines of each phase are skipped and only lines at 6,000-8,500 draws are used. "Waited" is **summed over all threads, including title write faults. It is not frame time.**

| Phase (UTC) | Split | Takes/frame | Waited (ms) | Opened outside lock | Waits for an opening | Frame (ms) | Draws |
|---|---|---|---|---|---|---|---|
| 10:21:58 | off | 760 | 49.1 | 0 | 0 | 47.7 | 7,033 |
| 10:23:38 | on | 643 | 42.6 | 244 | 125 (0.99 ms) | 48.1 | 7,291 |
| 10:24:24 | off | 801 | 53.5 | 0 | 0 | 48.4 | 7,425 |
| 10:25:09 | on | 619 | 40.2 | 249 | 133 (1.04 ms) | 47.8 | 7,623 |
| 10:25:54 | off | 660 | **31.0** | 0 | 0 | 47.0 | 7,613 |

- Both "on" phases waited less than the first two "off" phases. **The last "off" phase waited least of all**, at about the same draw count as the second "on". So the drop cannot be credited to the switch.
- The plan expected waits for an opening to stay near 0.0x ms. They were **about 1 ms, 125-133 per frame**, so some contention may have moved rather than gone away.
- About 245 openings a frame left the lock. The plan expected most of about 500.
- These frame times are log medians, so they differ slightly from the recorded samples below.

### Frame time (the recorded samples behind the verdict)
| Pair | Off | On | ms change | Per-draw change |
|---|---|---|---|---|
| 1 | 47.30 @ 7,044 | 48.10 @ 7,310 | +0.80 | -2.0% |
| 2 | 48.35 @ 7,469 | 46.50 @ 7,642 | -1.85 | -6.0% |

- **Verdict: not kept.** The rule needs both "on" samples to beat both "off" samples by at least 1 ms. This result is inconclusive: it neither proves nor disproves a gain.
- Do not use the per-draw change alone. The "on" samples had more draws, so fixed costs were spread over more of them.
- The player was in a car, and the test's "W 1.5 s" nudge drove it. That added variance.
- The expected saving of 2-3.5 ms per frame was inferred, never measured.

### Which lock numbers to use
- **Current build, run 184048:** 14.5 ms a frame summed over all threads, or **42-44 ms including title write faults**. Agents were compiling during 9 of its 12 samples, so use these as rough sizes.
- **First profile, run 082858:** 49-53 ms. The profiler added its own global mutex, and the time of day was not matched. Its size is still similar to the A/B run's 31-54 ms, which includes title faults.
- Never compare a figure with title faults to one without them, and never subtract either from frame time.

## Open safety question
A missed write means a wrong picture. One early 40-loop test batch had **4 failures. Their output was not kept and the cause is unknown.** The next 100 back-to-back loops passed. Treat this as open. `nothing_is_asked_ahead_under_a_standing_asking` is a separate, known flaky test (about 1 in 20).

## Porting to the current code
A trial merge of `f0fe2213d` onto `92a063ef2` (no files changed) gave this:
- **`watch.rs` merged cleanly.** On the 0.3 side, it has changed by 12 lines since the fix's base, all from `1d83cb94c` (`tile_lists` ranges are let go with their memory).
- **Conflicts:** `host.rs`, `host/modmenu.rs` and `perf.rs`. Their contents were not reviewed. Expect switch registration and log lines, but check before resolving.
- **A clean text merge does not prove it is safe.** `1d83cb94c` adds calls in `title_memory_allocated`, `title_memory_freed` and `title_memory_changed`. Check lock order and the wait on `OPENING` there. `tile_lists::let_go` takes the `RANGES` lock, so it must never wait for an opening.

## Next steps (stop at the first failure)
1. **Port** to a new branch and worktree from `92a063ef2`, or a newer tested private head. Keep the switch live and default 0. Off must behave exactly as before.
2. **Stress test.** Run these in a loop (at least 500 passes) and save the full output of every failure:
   - `a_block_opened_outside_the_lock_is_not_guarded_again_before_it_is_writable`
   - `faults_opening_alone_race_askings_without_a_lost_write`
   - `no_write_is_lost_between_askers_when_faults_open_alone`

   Add a test that frees or remaps a block while it is being opened. Then run the full `victory-gpu` suite. **Any unexplained failure in these tests ends the work.**
3. **Add one counter:** lock wait on the submitting thread alone. The all-thread total cannot show whether a frame gets shorter. If that wait is under 1 ms a frame, **stop**: this fix cannot meet the keep rule.
4. **Run one A/B session** as part of a larger batch (see `CLAUDE.md`):
   - Confirm no build is running.
   - Get out of the car (F, wait 6 s). Teleport to (-2058.00, -5257.83, 5.99) and set the clock to 12 **before every phase**.
   - Tap J then L before every sample. Never use the W nudge.
   - Run off/on/on/off/off/on, with an 8 s settle and at least 6 samples per phase. This order helps separate drift from the switch.
   - Record frame ms, draws, submissions per frame, lock takes and waits, the new counter, and waits for an opening. Discard pairs whose draws differ by more than 5%.
   - Ask the user to watch for flicker, stale or stretched geometry, late textures and white blocks. Set the switch to 0 at once if any appear, or if the log shows `lost`.
5. **Keep it only if** every "on" phase beats every "off" phase by at least 1 ms at matched draws, the new counter drops, and the picture is clean. Otherwise, log the result and drop it.

## Alternative: `wc_open`
It aims to avoid these faults by leaving frequently rewritten write-combined blocks open. The estimated saving is 1-2 ms a frame, with the lowest confidence of the three refresh changes.
- A similar idea, `GUARD_REST=17000`, showed no gain: 51.75 ms against 49.55 ms in one unmatched sample.
- Run its `count` mode first. Continue only with at least 200 avoidable faults a frame and no more than 60 MB of compares a frame.
- Test it separately from `guard_lock_split`. Both change the same faults, so a combined result would not show which one helped.
