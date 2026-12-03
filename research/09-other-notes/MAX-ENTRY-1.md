# MAX-ENTRY-1: `entry_burst` switch for the world-entry memory burst (candidate 5)

Written 2026-11-29 about 23:30 PC clock by the MAX entry agent. Design input: MAX-HOLDER-1.md and its `## Check` (the checker's corrections were followed). No game was run, no exe was built, nothing was pushed.

## 1. Branch
- Worktree `work\build-max-entry`, branch **`exp/max-entry`** from `exp/max-freeze` tip `3b20f0cdd` (map_decouple D1+D3+D4 and SKY-LDS are in it). Commit **`0ca85f023`** (author Marsietiss, not pushed).
- Files: `host.rs` (`mapped`, `resident`, `shared_buffer`, `uav_buffer`, sweep), new `host/entry_burst.rs`, `host/title_stock.rs`, `shadow.rs` (`loose`), `perf.rs` + `host/modmenu.rs` (live switch).
- Not done, as asked: no batching of `shared_buffer_once` (the checker says it is not small).

## 2. The switch `entry_burst` (live; `VICTORY_ENTRY_BURST`, unset = 0)
It can be set over the control port (`set_switch entry_burst 0|1|2`) and from the mod menu (`crate::perf::ENTRY_BURST`, in `perf::ALL` and the menu's `SWITCHES`). The level is read on every call.

| Level | What runs |
|---|---|
| **0** | The old code. The only changes on this path: `resident()`/`mapped()` read the level (one atomic), `mapped()` takes the same first queue lock (now `ASIDES[0]`) and counts in `MAPPED_BEGUN[0]`, and the window-making code of `loose` moved into `new_window()` with nothing changed in it (same order: buffer, card side, `note_carded`, note, insert, all under `LOOSE.write()`). `resident()`/`mapped()`/`uav_buffer()` have `#[track_caller]`. |
| **1** | **Keep the prewarmed title stock.** The sweep's `trim_title_stock` (each second, `host.rs` sweep) and the shared-memory trim step `drop_title_stock` (`Step::TitleStock`) never drop it. The prewarm's own stop on pressure or failed allocation (`halt`) stops making more but keeps what it made. When one of them would have trimmed, a line says it, with available MB. A line says when the stock runs out. **Counter on:** every `resident()`/`mapped()` call is summed by caller site (`#[track_caller]` site plus the outer `shared_buffer`/`uav_buffer` caller). Each call of 50 ms or more gets its own line (at most 40 a second), and a sums line comes at most once a second. |
| **2** | Level 1, plus: **(a)** a new window of title memory (`loose`, 4 MiB) and its card side (`window_card_for`) are made **outside `LOOSE.write()`**. This uses a per-window ticket, the same pattern as `lookup_with`'s `VICTORY_SHADOW_TICKETS`. Under the writer: lookup, in-place, BAR window, shedding and `ensure_shared_room` as before, then a ticket for the key; the writer is let go. Holding only the ticket, `new_window()` runs (Create + MakeResident + mapped, twice with a card side). Under the writer again, the window is published, unless one was published meanwhile: then ours is dropped unseen. A thread that waited on the ticket takes what its maker published. If the maker made none, the next ticket holder makes it, or, when its ticket is stale, the lookup starts over. **(b)** `mapped()` spreads its fence waits over **4 queues** (`MAPPED_LANES`), each with its own lock, list, fence and event. It takes the first free one, or round-robin when all are busy. |

**Why not "release the ASIDE mutex across the fence wait" literally (b):** that is not safe with the current code, so it was skipped in that form.
1. One auto-reset event is shared. Two waiters on it can lose a wake, which is a hang, because `SetEventOnCompletion` on one event for two values gives one signal per value and either waiter can eat it.
2. `mapping_fence::Progress` keeps `pending`/`value` state that says "do not resubmit the reusable list while it could still be in flight". A second holder would resubmit the same list while the first copy runs.
3. `VICTORY_MAPPED_SHARE` relies on "every holder waits for its copy before letting go".

Lanes keep all three per queue: each lane is the old queue, serialized as before. The share rule becomes per lane: a copy begun on *this* lane after my `seen`, and it has ended because its holder waited before letting go. The guarantee it stands on is that the system starts a copy only after the mappings asked for before it. That is the same rule the single queue relied on, applied to every queue of the device. This is an assumption, as in the old note, and it is not proven by a test beyond "all succeed".

### Log lines (all `info`, target `victory_gpu::host::entry_burst` or `victory_gpu::host::title_stock`; only at level >= 1)
- `entry burst: a resident|mapped call took <ms> ms at <site>[ for <outer site>] on <thread> (<id>), <MB> MB|size unknown, <MB> MB of the PC's memory available`. Calls of 50 ms or more; `mapped` gets the size last made resident on that thread.
- `entry burst per <s> s (<MB> MB available): resident <n> calls <ms> ms (the longest <ms> ms), mapped <n> calls <ms> ms (the longest <ms> ms), <n> calls over 50 ms (<n> not said), mapped's queue locks waited <ms> ms (the longest <ms> ms), <n> windows made off the table lock and <n> taken from their maker, tickets waited <ms> ms (the longest <ms> ms); by site: resident <site> for <outer> x<n> <ms> ms (the longest <ms> ms); ...`. This is the top 10 sites by time. It is said by the next call after a second is up, and by the sweep. After a stall it covers the stall.
- `entry burst: the title stock is kept (<n> buffers, <MB> MB) though the sweep|the shared-memory trim asked to trim it (<n> such asks since the last line); <MB> MB of the PC's memory available`. At most once every 5 s.
- `entry burst: title prewarm ended (<reason>) with <n> buffers in stock, kept until taken; <MB> MB ...`. This comes after the old `title prewarm finished count= made= reason= elapsed_ms=` line.
- `entry burst: the prewarmed title stock ran out; the next 64 KiB title copies are made one at a time; <MB> MB ...`. Said once.

Grep: `grep -a "entry burst" victory.log | sed 's/\x1b\[[0-9;]*m//g'`.

## 3. Tests (targeted; RTX 5080 PC, no game running, under BUILD-HOLD)
`cargo test --locked -p victory-gpu --features diagnostics --lib`, shared target `build-0.2.0-dev.6\target`.
- title_stock (no device): `trims_drop_the_stock_when_off_and_keep_it_when_on`, `the_shared_trim_step_gives_the_stock_only_when_off`, `a_prewarm_halted_under_pressure_keeps_its_stock_only_when_on`, `the_run_out_line_is_said_once_when_empty`.
- entry_burst: `the_level_follows_this_threads_override`, `making_for_names_the_site_only_when_on`, `slow_calls_are_summed_by_site`, `the_line_has_totals_and_sites_by_time`; device-backed:
  - `residency_waits_are_noted_only_when_on`: at 0 nothing is noted; at 1/2 there is one resident and one mapped, with the caller site, the outer site and 64 KiB.
  - `mapped_waits_spread_over_queues_only_at_level_two`: with queue 0 held, a `mapped()` waits at 0/1 and finishes on another queue at 2. Then 16 threads x 20 calls at 2 all succeed.
- shadow `entry_window_tests` (device-backed):
  - `a_window_is_made_alike_off_and_on_and_only_on_through_a_ticket`: levels 0/1/2 give the same key, the same window on a second ask, a ticket only at 2, and none left.
  - `makers_of_one_window_make_it_once`: 6 racing threads, 1 make, one `Arc`.
  - `the_table_is_free_while_a_window_is_made`: `LOOSE.try_write()` succeeds during a 600 ms make.
  - `a_maker_that_made_none_leaves_the_window_to_the_next`.
- Results: `shadow:: title_stock entry_burst mapping_fence host::tests perf::tests modmenu`, 207 tests (1 ignored), with `VICTORY_ENTRY_BURST` unset, `1` and `2` in the environment, so the existing shadow/host tests also run on the new paths. **All pass.** In the 9 first runs there were two one-off failures: `shadow::lazy_tests::lazy_landings_and_reads_on_several_threads` with the switch unset (timing, an old test the switch does not reach), and `descriptor::host::tests::views_off_their_elements_get_a_copy_of_their_bytes` once at 2. A rerun of 8 + 8 runs (unset and 2) had **0 failures**. Both passed in every rerun. I count them as timing flakes (not run alone, and not checked at the base). One test of mine (`the_table_is_free...`) first measured a read-lock time and failed under level-1 contention from other tests holding the writer on the old path. It now polls `try_write` during the make.
- Not run: full suites (victory-gpu, victory-shader). Leave them for a gap with no queued runs.

## 4. `VICTORY_MAPPED_SHARE=1` in the test launcher: **yes, safe**
- Code (`host.rs` `mapped`): `seen` is read after the caller's `MakeResident` returned. The count is raised before `ExecuteCommandLists`. Every lock holder waits for its own copy before letting go. So `BEGUN > seen` after taking the lock means a copy submitted after the caller's memory was made has ended, which by the queue's rule means the caller's mapping is done. The early return skips only the caller's own copy.
- One edge: with `VICTORY_MAPPED_CONFIRM` (on), a holder whose confirm *fails* (device removed, failed event wait) lets go with its copy unconfirmed, and a sharer could return Ok. That is already device-lost territory.
- At `entry_burst` 2 the rule is per lane (above), so the two switches combine correctly.
- Notes: NATIVE.md MEMORY ("no effect: 0-6 waits shared in the whole run; new-memory waits come one at a time") and WORKBOARD 18:55 ("~0"). It was run in MEM1 under `VICTORY_AB` with no fault reported. That was steady play. At world entry, at least two creators were at it at once (Check, phase a), so some sharing is possible. The gain is at most part of the 0.65 s of fence waits, and nothing in phase (b). Low value, no known risk. The line `... {n} more covered by a wait another thread began after them (VICTORY_MAPPED_SHARE)` (every 200 mapped calls) says what it did.

## 5. What judges it (one run; the world entry is a single event, so not a live A/B)
Launcher additions: `VICTORY_TITLE_PREWARM_COUNT=3584`, `VICTORY_ENTRY_BURST=2`, optionally `VICTORY_MAPPED_SHARE=1`, and keep `VICTORY_FREEZE_HOLDER=1` (`VICTORY_FREEZE_HOLDER_STALLS=5`). Compare with runs 222456 and 225603 (3.3 s world-entry frame).

| Question | Line | Pass |
|---|---|---|
| Was the stock there at world entry? | `title prewarm finished ... made=` + `entry burst: title prewarm ended ... with N buffers`, `title stock is kept` lines, then `stock ran out` after world entry | made about 3584; kept lines instead of a drop; `ran out` comes at or after the world-entry frame; the host buffers line's `title_stock.rs:...` fallback count stays small until then (it was x3433 in 222456) |
| World-entry stall | `frame pacing ... max_ms=` and freeze counters `0 frames` at world entry; freeze-holder `stall` line | max_ms well under 3,268; no `stall 1` at entry |
| Where the remaining time went | the `entry burst per` lines over world entry: resident/mapped sums and longest, by site | the slow sites named; `calls over 50 ms` and the longest show whether phase (b) (a few 0.6 s `MakeResident` under about 0.4 GB free) remains |
| Windows off the table lock | `<n> windows made off the table lock and <n> taken from their maker, tickets waited <ms>` | about 450 windows made at entry; ticket waits small |
| Fence queue lock | `mapped's queue locks waited <ms> ms` | small at level 2 (it was serial before) |

If phase (b) remains (slow single `MakeResident` calls at under 0.5 GB free, named by site in the slow lines), the lever is less new memory at entry (checker item 4: `VICTORY_WINDOW_KB`, windows 1.9 GB), not fewer calls.
