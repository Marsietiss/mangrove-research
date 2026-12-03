# MAX-STREAMFIX-1: the four streaming fixes of MAX-STREAM-1, each behind its own switch

2026-11-30, MAX streamfix agent. Builds on MAX-STREAM-1.md (ranked causes) and the `VICTORY_STREAM_TRACE` counter.
No game launched, nothing pushed, no exe built.

- Worktree `work\build-max-streamfix`, branch **`exp/max-streamfix`** from `exp/max-stream` (bec82db5f, on `exp/max-batch4`).
  It has `exp/max-level3` (a65226be0) as an ancestor. Own target dir: `build-max-streamfix\target`.
- Commits (author Marsietiss, no fork ports, so no Credit lines):
  - `369e45ea8` live switches and the counters on the stream trace line
  - `331814505` fix 1 `map_first`
  - `92052e08c` fix 2 `stream_first`
  - `dd70bc7b3` fix 3 `show_new_only`
  - `b742a97ae` fix 4 reserved real-time DirectStorage workers (tip)
- Every switch defaults to off, and off is the old path. The three live ones are in `crate::perf` (mod menu and
  control port `set_switch`), so on/off can be compared in one session.

## Switches to set for the next launcher

| Fix | Switch | Live? | ON value |
|---|---|---|---|
| 1 mapping calls before refreshes, same pages kept | `VICTORY_MAP_FIRST` / `map_first` | yes | `1` (or `alt`) |
| 2 streamed slots first | `VICTORY_STREAM_FIRST` / `stream_first` (+ `VICTORY_STREAM_FIRST_CAP`, default 1024) | yes | `1` (or `alt`) |
| 3 neutral only for host copies made this frame | `VICTORY_SHOW_NEW_ONLY` / `show_new_only` (needs `VICTORY_SHOW_AFTER=1`) | yes | `1` (or `alt`) |
| 4 reserved real-time DS workers | `VICTORY_DSTORAGE_RT_WORKERS` (needs `VICTORY_DSTORAGE_PRIORITY=below`) | launch only | `3` |

The run also needs `VICTORY_STREAM_TRACE=1` (and `VICTORY_DSTORAGE_LOG=<run>\dstorage.log` for the `M` mapping columns).

## Q1. The console contract for each change (GDKX 10.0.26100.9661, my words)

Doc root: `[kit-docs-root]/`.

1. **Mapping** (`[kit-ref:e9704767]`). A map call over pages that are already mapped
   replaces them. The same physical page may be shown at several addresses (with one cache attribute). Passing no page
   array decommits the range. It is a page-table edit, and nothing in the kit makes it wait for anyone. The kit gives no
   cost for it. A page mapped again over itself therefore holds exactly what it held, so leaving it alone is the same
   result. Our readers (texture refreshes) are not part of the console at all.
2. **Completion and use of the data** (`[kit-ref:ab0d5992]`, completion
   order; white paper, real-time queues). Notifications are FIFO per queue. Once a status entry is set, every earlier
   request's data is in memory and usable; the GPU reads it with no further step. So a texture whose bytes just landed
   is the one the title is about to sample: it should go first, not wait in a backlog.
3. **Neutral texture**. The kit has no such step. The engine example (`[kit-ref:82f0cb77]`)
   draws coarser data until a load is done, then shows the full data in the next frame. Showing an existing host copy
   at once matches that; a flash of neutral on a refresh does not.
4. **Real-time queues** (`[kit-ref:b64c0f08]`, Priority and Real-time
   queues; `[kit-ref:5a3510e6]`). Real-time is weighted as high, but a submit sends all
   pending requests to the hardware at once, with no heartbeat between stages, and at a higher CPU cost. All 17 of the
   title's queues are real-time (priority 2). DirectStorage work runs on cores of its own (GDKX-FREEZE-1 Q2). Workers
   below normal that only rise after taking a job are the opposite of "straight to hardware".

## What each switch does (code)

### 1. `map_first` (`VICTORY_MAP_FIRST`)
- **Readers let go** (`watch.rs`, `texture.rs`):
  - While a change of mapping waits for the mapping lock, it counts itself (`REMAP_WAITING`, `ChangeWaiting`, in both
    `title_memory_remapping` and `title_memory_remapping_in`).
  - `refresh_group` lets go of the group's take between textures while a change waits. The title's map call then waits
    for at most one texture, not a group of 8.
  - A refresh whose bytes changed (in place, and in the partly-mapped path) copies them out and lets go before it
    detiles. A copy is much quicker than detiling.
  - Not for textures with levels on demand: their detiling asks what is mapped, under the lock.
- **Same pages kept in place** (`xmem.rs` `map_kept`):
  - `XMemMapPhysicalPages` leaves the pages at the ends of the call that already show the page asked for.
  - Only the span from the first changed page to the last is unmapped and mapped, as before.
  - A call with nothing to change makes no host call and takes no lock on readers.
  - A scatter drops such addresses too.
  - Unknown page, or nothing to keep: the old path, unchanged.
- **Unmaps joined** (`xmem.rs` `change`, `joined_pages`): a batch of page changes (scatter, the GPU's side-by-side
  copies) cuts neighbouring pages out of one larger view with a single `unmap`. Before, each page had its own unmap and
  re-map of what was left of the view.
- **Level-3 rules kept** (MAX-LEVEL3-1 section 2):
  - no new lock (atomics only);
  - nothing waits under the guards' lock;
  - every page that changes still goes through `unmap`/`map` and their notices before the call returns;
  - only pages whose contents cannot change skip the notices. The GPU's `map_alias_coalesced` already skips identical
    views in the same way.
- What is not done: a reader that never blocks a writer (marking pages "going"). Readers in place would fault on the
  gap, so that needs the fault path, and it was left out.

### 2. `stream_first` (`VICTORY_STREAM_FIRST`, cap `VICTORY_STREAM_FIRST_CAP`)
- Each finished DirectStorage write calls `victory_gpu::stream_written(at, len)` for every address where the title sees
  its bytes: `xmem::pages_written` for page destinations, and `into_destination` for address destinations. It does
  nothing when the switch is off.
- At the next texture pass (`texture_slots_remapped` -> `texture_slots_streamed`), the placed textures there are marked
  streamed and are due at once.
- `TextureQueue::due_first` then hands out:
  1. up to the cap of streamed slots, the oldest write first, so none waits behind newer ones;
  2. then up to the normal `max` (4,096) of the others, in the old order.
- The cap is on top of the 4,096, not inside it. A look at a streamed slot ends its turn ahead: `later`, `partly` and
  `recheck` clear the mark.
- Not done: the optional age weighting of the "fresh" class.

### 3. `show_new_only` (`VICTORY_SHOW_NEW_ONLY`, with `VICTORY_SHOW_AFTER=1`)
- Host textures record the frame they were made in (`HostTexture::made_frame`).
- In the index-picked pass (`draw.rs`), a late (neutral) slot stays late only when its host copy does not exist yet or
  was made in this frame (`descriptor::host::neutral_wanted` / `neutral_for_new`). Otherwise it is mirrored at once,
  as with SHOW_AFTER off.
- `mirror_after`, the path for table reads, has the same rule on top of its existing `pool::fresh` test.

### 4. `VICTORY_DSTORAGE_RT_WORKERS=<n>` (1-8)
- Only with `VICTORY_DSTORAGE_PRIORITY=below`. Without it, every worker is already at normal priority; the log says the
  switch has no effect and none is reserved.
- Starts n extra workers at normal priority (`dstorage real-time i`). They take requests of real-time queues only
  (`Lanes::start_in(true)`, `Lane::realtime`).
- The 32 below-normal workers still take every queue's requests, and keep `VICTORY_DSTORAGE_BOOST_MS`.

## Counters (on the existing 5-s stream trace line, `VICTORY_STREAM_TRACE=1`)

The trace line ends with `streamfix (map_first=.. stream_first=.. show_new_only=.. rt_workers=n): ...`, with these
fields:

| Fix | Fields |
|---|---|
| 1 | mapping calls with nothing to change; pages kept in place; page unmaps joined; changes that waited for readers (and the longest, ms); refresh groups that let go for a change; refreshes copied out before detiling |
| 2 | streamed slots due at once; served first; left by the cap |
| 3 | neutral for textures made this frame; shown at once (made before) |
| 4 | requests on reserved real-time workers |

The counters count whether a switch is on or not, so an `alt` run shows both halves.

## Tests (targeted, one per fix; results below)

| Fix | Test | Checks |
|---|---|---|
| 1 | `victory-hle` `xmem::tests::map_first_keeps_pages_in_place_and_maps_the_same_without_a_lost_write` | no lost writes |
| 1 | `victory-hle` `xmem::tests::joined_pages_follow_page_after_page_inside_the_view` | joined unmaps |
| 1 | `victory-gpu` `watch::mapping_tests::a_change_waiting_for_a_reader_is_seen_with_map_first` | waiting change is seen |
| 2 | `victory-gpu` `descriptor::host::tests::streamed_slots_go_first_oldest_first_within_their_cap` | order |
| 3 | `victory-gpu` `descriptor::host::tests::neutral_only_for_a_host_copy_made_this_frame` | neutral rule |
| 4 | `victory-hle` `dstorage::tests::reserved_workers_take_real_time_requests_alone` | worker reservation |
| all | `victory-gpu` `stream_trace::tests::the_fix_counters_go_back_to_zero_but_the_gauge_stays`, `perf::tests::the_registry_names_every_switch_once_with_its_old_behaviour_first`, plus the old neighbours (`every_decouple_level_maps_the_same`, `a_scatter_of_many_pages_is_what_one_after_the_other_is`, `priorities_share_by_bytes_about_tenfold`, ...) | counters, switch registry, old behaviour |

Test 1 in detail:
- maps the same pages again and again while a thread writes to one of them, and checks the last write is there;
- changes one page of four, and the others keep their bytes;
- a scatter changes two pages of a four-page view (joined unmap), and a scatter of pages that are already shown
  changes nothing;
- checks the views made are identical with the switch off and on.

Results, 04:22-04:24 PC clock: RTX 5080 PC, no game running, BUILD-HOLD held, low priority, own target dir.
- gpu, 8 grouped tests: 8/8 passed.
- gpu, `--exact` alone: the waiting-change test and `reads_in_place_and_remappings_wait_for_each_other`, both passed.
- hle xmem, each `--exact` alone: 7/7 passed.
- hle `dstorage::tests::`: 34 passed, 1 ignored.
- hle whole `xmem::tests::` at 1 thread: 27 passed, 1 ignored.
- gpu `descriptor::host::tests::`, `texture::`, `stream_trace::`, `perf::`: 68 + 1 + 1 passed.
- `cargo build -p victory-gpu -p victory-hle` is clean: no new warnings.

Not run: the full victory-gpu and victory-shader suites (left for a gap with no queued runs). No exe was built. For a
run, build it in this worktree: `cargo build --locked --release -p victory --features diagnostics`.

## Judge (for main to batch; not a run of its own)

**Setup.** Warm cache: a second launch of the same save, so the pipelines and files are warm. Drive a fast route for
about 60-90 s after world entry. Use the same route for on and off.

**Switches, best in one session.** At launch: `VICTORY_STREAM_TRACE=1`, `VICTORY_DSTORAGE_LOG=<run>\dstorage.log`,
`VICTORY_SHOW_AFTER=1`, `VICTORY_DSTORAGE_PRIORITY=below`, `VICTORY_DSTORAGE_BOOST_MS=16`.
Then either:
- `VICTORY_MAP_FIRST=alt VICTORY_STREAM_FIRST=alt VICTORY_SHOW_NEW_ONLY=alt`: they flip together every 20 s, and the
  frame line says which half;
- or flip them one at a time with `set_switch`, for a clean attribution.

Fix 4 is launch-only: `VICTORY_DSTORAGE_RT_WORKERS=3` in one run, unset in the other (or compare with tonight's warm
run, 20261130-030041).

**What to read.**
1. The stream trace line, every 5 s, from world entry:
   - p50/p99 of enqueue->submit (fix 1 should cut its p99: 256 ms before);
   - submit->start (fix 4: p99 < 16 ms is the goal, 85 ms before);
   - enqueue->done, done->refresh (fix 2) and refresh->present;
   - the streamfix counters: each switch's own counters must move when it is on (pages kept, groups let go, streamed
     served, neutral vs at once, rt requests).
2. The `M` lines of dstorage.log: mapping ms per second and its lock-wait column (fix 1). Before: 1.3-1.6 s/s, of it
   0.6-0.9 s waiting.
3. The texture queue (frame line `HEAP_TEXTURES_QUEUE` census): peak slots, due, "oldest due (frames)", and how many
   seconds it takes to drain after the burst. Before: peak 15,484, oldest due 444-3,532 frames.
4. The SHOW_AFTER line `slots shown after their texture's upload ... the neutral texture meanwhile in N` (fix 3: N per
   5 s should fall from 11-18 k to the share made this frame).
5. The user's eye: pop-in of road, building and car textures on the fast route, and any neutral or grey flash, with
   each half named.

**Stop the run when answered.** About 60 s of driving per half is enough, then `play-coolfox\STOP-RUN`.

**Risks to watch.**
- Fix 1: `title memory not written` warnings, `accesses of title threads that waited` going up, any fault. The views
  are the old path's (tested), and kept pages are never unmapped.
- Fix 3: a page fault or device removal in a texture just made: neutral still applies to those.
- Fix 4: frame time, since 3 more normal-priority threads compete with the frame.
