# MAX-FREEZE-2: `map_decouple` built (D1 + D3 + D4), with SKY-LDS, as batch 1

Written 2026-11-29 about 22:55 PC clock by the MAX freeze agent. Design: MAX-FREEZE-LOCK-1.md section 3. No game was run. Not pushed.

## 1. Build
- Worktree `work\build-max-freeze`, branch **`exp/max-freeze`** from `8aa65deb9` (freeze holder, `VICTORY_FREEZE_HOLDER=1` still works).
  - `eac341c7e` map_decouple: frees walk before the guards' lock, copy batches range by range, urgent guards' takers
  - `6f6e1bbfe` map_decouple: a copy batch lets a waiting mapping call in for up to 5 ms between ranges; wider test margins
  - **`3b20f0cdd`** SKY-LDS cherry-pick of `5fd85e414` (exp/sky-lds). It applied with no conflicts, and the diff is the same line for line. The author is set to Marsietiss, because the original carried a personal email. "console" was taken out of 2 lines of the message, and a `(cherry picked from commit 5fd85e414)` line was added. The upstream credit lines are kept.
- `cargo build --locked --release -p victory --features diagnostics`, shared target `build-0.2.0-dev.6\target` (as the holder build), low priority, under BUILD-HOLD, 53 s.
- **Exe `play-coolfox\mangrove-max-batch1.exe`, sha256 `9EBC75BB`** (9ebc75bbd2d66c08...). **PDB `play-coolfox\mangrove-max-batch1.pdb`, sha256 `A39F1502`.**

## 2. The switch `map_decouple` (live; `VICTORY_MAP_DECOUPLE`, unset = 0)
It can be set over the control port / `set_switch map_decouple 0|1|2` and from the mod menu (`crate::perf::MAP_DECOUPLE`, in `perf::ALL` and the menu's `SWITCHES`). The level is read once per call.

| Level | What runs |
|---|---|
| **0** | The old code path. One small addition at every level: `xmem` `physical()` counts its waiters (2 atomics; no change to locks or order). `guards()` reads one thread-local and one relaxed atomic before its old path. |
| **1 = D1 + D3** | **D1**: `title_memory_freed` with no length (`XMemFree`/`VirtualFree` of a whole allocation) walks the allocation's regions **once, before** the guards' lock (`title_memory_freed_walked_first`). The old code walked under the lock to the noted block's end. The new code derives that end from the walk made before (`end_within`, tested equal to `allocation_end` for every case). **D3**: `CopyPageMappingsBatchX` (`map_aliases`, coalesced path) takes PHYSICAL **and the stripes per range**, in batch order. Between ranges it lets a waiting PHYSICAL taker (the title's map call) in first, for at most 5 ms. Without that, the batch thread took the lock straight back and the title still waited out the whole batch (seen in the test before the fix). |
| **2 = 1 + D4** | **D4**: the guards' lock takes made inside the title map calls (`XMemMapPhysicalPages`, scatter, `map_alias`, `map_aliases`: every PHYSICAL holder, because the title waits behind them) and inside kernel writes (`kernel_will_write` = `writing`, `kernel_writing`, its drop: DirectStorage and file reads) are **urgent**. An urgent waiter polls the lock: it spins for 200 us, then yields until 20 ms, then sleeps 0.2 ms between tries. Other `guards()` callers yield for up to 1 ms while an urgent one waits. |

At every level, the notices of a mapping call still run under the guards' lock before the call returns. No notice was moved or batched.

**Changes from the design:**
- **D3 holds the stripes per range, not for the whole batch.** Holding them across later PHYSICAL takes reverses the order (stripes then PHYSICAL), while title map calls take PHYSICAL then stripes. With overlapping stripes, that deadlocks. Per range is what the existing non-coalesced path (`map_alias` per range) already does.
- **D2 was not built (stopped at D1+D3, plus D4).** It conflicts with the code structurally:
  1. Lock order. D2 takes stripes before PHYSICAL, while level 0/1 and every other path take PHYSICAL first. A live flip with one call of each kind in flight deadlocks (A holds PHYSICAL and waits for stripe S; B holds S and waits for PHYSICAL). Making that safe needs try-and-back-off on both locks in every mapping path.
  2. Ordering of the change state. With remaps overlapping, the `CHANGES` parity and the `Guards::changing` `clear()` that `again_after_change` / `change_over` / `came_back` rely on (host.rs, land.rs, shadow.rs) no longer hold. A count-plus-generation replacement is a different protocol at every level, or two mixed protocols across a flip. Either way, a read that met a remap's gap can be taken as final (wrong bytes), or a block can stay guarded wrongly (lost writes).
  3. Small gain alone. The title call then waits for the guards' lock in its own notices (the design's stop-rule note). MAX-HOLDER-1 saw candidate 2 only small (457 ms at 20:30:35).
- D1 wants no test hook on another thread. Instead, a test-only per-thread count of held guards' takes is recorded at every walk.

## 3. Tests (targeted; RTX 5080 PC, no game running)
New tests (switch off and on, via a per-thread test override `map_decouple_here`):
- watch: `whole_free_walks_outside_the_guards` (off: a walk under the lock; 1/2: every walk with 0 takes held). `the_walk_before_the_lock_ends_where_the_one_under_it_did` (a 3-region allocation: `end_within` == `allocation_end` before, inside, at the end and past it, and with no allocation). `freed_memory_leaves_no_notes_at_every_decouple_level` (the old test at 0/1/2). `urgent_guards_only_at_level_two` (nesting and restore). `an_urgent_taker_is_not_starved_by_spinners` (8 hammering threads; urgent p99 < 5 ms, longest < 100 ms over 1,000 takes).
- xmem: `copy_page_mappings_lets_a_title_map_run_between_ranges` (4 ranges x 150 ms under PHYSICAL; title map call at 170 ms: off waits > 300 ms, on < 270 ms; the batch's bytes are right either way). `every_decouple_level_maps_the_same` (a script of map / copy batch / scatter / unmap / alias gives the same views and bytes at 0/1/2).
- Design tests not written, because they are D2-only: batched notices, overlapping remaps, remap drop, stuck-notice PHYSICAL, stripes-first retry.

Results:
- `cargo test --locked -p victory-gpu -p victory-hle -p victory-loader --features victory-hle/diagnostics --lib -- xmem watch stacks perf shader_cache urgent`: **gpu 82 passed, hle 25 passed (1 ignored), loader stacks 2 passed.**
- The same test binaries with `VICTORY_MAP_DECOUPLE=0/1/2` in the environment (all existing watch/xmem tests on the new paths): xmem 24/24, 12 of 12 runs.
- `cargo test -p victory-shader --lib -- lds wave64 atomic paired shared`: **38 passed, 16 ignored** (as SKY-LDS-1; includes the 3 `sky_lds_tests`).
- **Known flakes, timing-dependent:**
  - `watch::ask_first_completes_uncovered_ranges_and_leaves_full_coverage_standing` fails about 1 run in 4 under `start /low`. It also fails at base `8aa65deb9` (1 of 5).
  - Seen once each: `nothing_is_asked_ahead_under_a_standing_asking`, `a_write_opens_the_view_it_goes_through`, and xmem `transfers_shrink_the_title_budget`. The last is a budget read raced by other tests freeing memory.
  - All pass alone and on reruns.
- Full suites (victory-gpu, victory-shader) were not run. Leave them for a gap with no queued runs.

## 4. Launchers (in `play-coolfox\`; byte copies of `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\Play-mangrove-holder.cmd`, CRLF, no tabs)
| File | Changes vs the holder launcher |
|---|---|
| `Play-max-batch1.cmd` | RUN `-max-batch1-`; `VICTORY_DSTORAGE_LOG=%RUN%\dstorage.log` (so the holder run's `dstorage-holder.log` is not written over); before `EXE=`: the 4 SKY-LDS lines copied from `Play-exp-skylds.cmd` (`VICTORY_LDS_LOOP_ATOMICS=1`, `VICTORY_LDS_BOUNDS=1` and their 2 rem lines), `VICTORY_WAVE_WHY=1` with a rem line, and a rem line saying map_decouple is live and unset |
| `Play-max-batch1-relay0.cmd` | the same, RUN `-max-batch1-relay0-`, `VICTORY_RELAY_COPY=1` changed to `0` (that line only) |
| `Play-max-batch1-alphaskip.cmd` | the same as batch1, RUN `-max-batch1-alphaskip-`, `VICTORY_CASCADE_ALPHA_SKIP=1` right after the `rem --- switches` heading |

- `VICTORY_MAP_DECOUPLE` is not set in any of them. The launcher clears inherited `VICTORY_*` variables, so each starts at 0.
- `VICTORY_FREEZE_HOLDER=1`, `FREEZE_COUNTERS=1` and dstorage=debug stay on.
- `VICTORY_WAVE_WHY`: stderr already goes into `%RUN%\victory.log` (`>> victory.log 2>&1`), so the WAVE64-RETRY lines land there.
- The exe has all of `VICTORY_CASCADE_ALPHA_SKIP`, `VICTORY_WAVE_WHY`, `VICTORY_LDS_*` and `map decouple=` (checked in its strings).

**How to run:**
1. These launchers use `W=%~dp0..` like the holder one, so they belong in `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\` (where bvh-runs, cache-0.3.0, data-9376 and early-seed are). Copy them there.
2. Copy fresh: `mangrove-max-batch1.exe` -> `victory.exe` (check `9EBC75BB`) and `mangrove-max-batch1.pdb` -> `victory.pdb`. The run exe name stays `victory.exe` in all three, so the shader cache is shared.
3. The first launch with the LDS switches makes about 475 pipelines (SKY-LDS-1), so allow for hitching in the first minute.
4. Not in these launchers: `VICTORY_TITLE_PREWARM_COUNT` (MAX-HOLDER-1 candidate 5: world-entry burst). MAIN decides.

## 5. What judges it (live A/B in one run: off -> `set_switch map_decouple 2` -> off, about 3 min each, same route)
**New line (map_decouple on only; at most once a second, only when something was counted; target `victory_hle::modules::dstorage`, info, in victory.log):**
`map decouple=<L> per <s> s: <n> mapping calls, the views' lock waited <ms> ms (the longest <ms> ms), held at most <ms> ms; <b> page-mapping copy batches as <r> ranges one at a time; <w> whole frees walked before the guards' lock (the longest walk <ms> ms); <u> urgent guards' takes found it held, waited <ms> ms (the longest <ms> ms)`

Grep: `grep -a "map decouple=" victory.log | sed 's/\x1b\[[0-9;]*m//g'`. The line is said by the next mapping call or free after the second is up. After a freeze, it covers the freeze.

| Question | Where | Pass with on |
|---|---|---|
| Freezes | freeze counters `0 frames` seconds | on ≤ half of off over equal time |
| D-type (copy batch) and B/C stalls | dstorage `M` lines col 4 (longest call) / col 5 (PHYSICAL wait sum); cols 7-8 vs 9-10 | longest < 200 ms and wait < 50 ms in every second |
| Did D1 hit the holder? | new line `the longest walk <ms>` | a walk in the hundreds of ms to seconds = D1 removed a real hold; walks < 1 ms all run = candidate 1 not the root |
| Does a single range still stall? | new line `held at most` | > 200 ms with on = one range or one call is itself slow (host unmap); then split ranges further |
| Starvation (D4) | new line `urgent ... (the longest <ms>)` and `guards' lock per frame, all threads: N takes waited X ms` | urgent longest < 50 ms; frame sums > 1,000 ms gone. Urgent longest in seconds = the guards' holder itself is slow (not starvation): read the freeze-holder stall lines |
| Victims of the guards' lock | `write-watch askings ... the longest asking`, `refreshes of copies ... (the longest X ms)` | < 100 ms |
| Holder (still on) | `freeze holder` long-wait and stall lines | no long waits behind `xmem.rs` mapping sites with on |

If 0-frame seconds and guards' sums stay the same with on, the root is elsewhere (for example MAX-HOLDER-1 candidate 5). The freeze-holder stacks name it.
