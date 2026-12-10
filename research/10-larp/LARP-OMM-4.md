# LARP-OMM-4: OMM bake throughput, read-back overhead, queue accounting (Sonnet 5.5, acct 7 then acct 6; no push, no posting, no game launch)

Worktree `W\larp-omm-bake`, branch `perf/larp-omm-bake`, commit **a0cc3b0** on 800b0d9 (the 12-09 12:53 ON exe). Test (log `logs\omm4-test-2.log`), as printed: `test result: ok. 78 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 0.36s` (via `tools\lock run --kind test --owner LARP-OMM-4 -- cargo test -p larp-gpu --lib omm`). NOT run on a card: no release build, no exe, no game (MAX launches). Sources: graphify-larp (rc2 graph has NO omm nodes: code read by named file: omm/link.rs, stats.rs, mod.rs, rt.rs, draw.rs, shaders/omm/bake.hlsl), graphify-notes (nothing beyond the LARP-OMM-1..3 notes), no kit rule (host D3D12), Exa not needed.

## Why a bake stayed "in flight" (item 2): CODE evidence at 800b0d9 (the old run's log cannot split the causes, so U_Lim on which dominated)
1. `wants()` -> `service()` -> `pick()` had no mutual exclusion and `pick()` did not advance the entries: the registry moved only when the first thread had RECORDED its batch. The title records on several threads, each reaching `service` from its own tracer dispatch, so two that both saw "nothing pending" picked the same items, baked them twice into the same result slots (sums = 2x expected) and counted the same geometries out of the queue twice.
2. `collect_results` accepted only `o+t+u == prims*micro` (`!=` -> stay pending). A double-written slot never equals, so pending stayed non-empty for ever and `wants()` returned "bake in flight" for every one of the 17,293 later dispatches. That also fits 5 batches, 68 items, 26 unread results.
3. One batch at a time (a single result area for the whole counts region) added a wait on the result read even without 1-2.
4. The cap 8192 is not the cause (it stopped the 5 batches, but a stopped batch is followed by the next one; with 1-3 gone it is the per-frame budget).
5. The accounting `unexplained -13`: from 1 (geometries counted out of the queue twice when the structure ended between the two picks).

## What changed
- `pick()` reserves under the registry lock (progress and in-flight move there) and `service()` takes one recorder at a time (`Exclusive`, counted ServiceBusy).
- Result slots: 256 slots of 16 bytes; a batch takes a run, mailbox dword 7 = first slot (`bake.hlsl` reads it); a batch no longer waits for the result of the one before. Over-written results are counted bad and freed; results that never land in 10 s are counted lost and the slot kept out of use (a late card write cannot land in another batch).
- Per-frame budget (stated): one batch of at most `LARP_RT_OMM_BAKE_PRIMS` (8192) triangles and 64 items a frame, one a 20 ms where the frame number does not advance. The card ms of a batch is NOT measured (the old "bake on the card 2.69 ms in 42 bakes" was CPU recording time; the count line now says so; the card time is its own kind below).
- Read-back (item 3): a top is asked once in 24 frames / 500 ms, at most 2 asks a frame, a top over 16384 instances in 16384-windows round and round; counted (TopPaced, AsksRecorded, InstancesOutsideWindow, InstancesOnCard/Landed). Card time by kind under `LARP_CARD_TIMES`: "layer: opacity micromaps, top levels' instance pairs read back", "layer: opacity micromaps, bake, arrays and twins", "layer: ray-tracing instance passes".
- Accounting (item 4): geometries reserved in `pick` and counted in flight there; a failed batch refuses exactly its reserved geometries and frees its slots; a lost result is counted baked+lost.
- Also fixed the compile error the dead worker left (`Default` on `[u64; 36]`).

## Scope table
| item | state | evidence |
|---|---|---|
| 1 worktree | DONE | W\larp-omm-bake, perf/larp-omm-bake a0cc3b0 |
| 2 throughput | DONE (code + device-free tests; rate on a card NOT measured) | causes above; tests `two_picks_never_take_the_same_geometry...`, `one_recorder_at_a_time`, `a_result_that_does_not_add_up_does_not_block_the_next_batch`, `result_slots_are_runs...`, `a_batch_is_recorded_once_a_frame...`; control `the_old_pick_takes_the_same_items_for_two_threads...` |
| 3 overhead | DONE (cost cut by pacing, counted, kinds named; ms not measured) | `the_card_read_back_is_paced_and_costs_a_fraction_of_a_pass_a_build`, window and pacing tests. 34.7M instances in 3 min becomes <= 2 asks/frame x 16384 instances, each top once in 24 frames |
| 4 accounting | DONE | `two_picks_..._queue_stays_explained` (unexplained 0) and the old-pick control (shows -2 on the old arithmetic) |
| 5 tests | DONE | 78 passed; must-fail controls model the 800b0d9 behaviour (old pick, old 200-item pick, old indirect path) |
| 6 | DONE | commit a0cc3b0, this note, WORKBOARD line |

## Not covered (stated, no scope cut)
- The plain top-level build OMM ON makes beside the micromap top (`plain top` in the line) is a second per-frame build; its card time was not part of the brief and is untouched: a candidate for the rest of the +0.5 ms. U_Lim (no card measure of it).
- Experiment for MAX: one launch ON + one OFF at the same spawn: expect baked >> 42, instances with micromaps >> 56, unexplained 0, the three kinds in LARP_CARD_TIMES, graphics queue ON <= OFF.
