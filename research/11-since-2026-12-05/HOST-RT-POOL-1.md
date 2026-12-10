# HOST-RT-POOL-1: host ray tracing's per-frame card buffers pooled (Opus 5.5, 2026-12-07; no game launched)

Branch `max/rt-pool` (worktree W\build-rt-pool, from integration e6b80a14f). Switch: `VICTORY_HOST_RT_POOL=1` (launch, read once; default `0` = old path), cap `VICTORY_HOST_RT_POOL_MB` (default 256). Only acts with `VICTORY_HOST_RT` on.
Finding acted on: FRAME-SPLIT-1 S2 b (MEASURED, run 20261207-022449): ~15 `CreateCommittedResource` a frame in `hostrt/build.rs` `card_buffer`, 13.2 ms translator CPU, ~5.8 ms of frees on the landing helper.

## Scope
| id | status | evidence |
|---|---|---|
| S1 | done (code + model tests; NOT yet measured on the card) | `hostrt/pool.rs` (new) + `build.rs` `temp_buffer` / `keep_temp`: the 4 per-frame kinds (scratch :2207, decoded inputs :2078, instances :2001, instance counts :2217) come from a pool keyed by kind and power-of-two class 64 KB..256 MB; cap in MB (oldest idle evicted, retired behind the flights). Off: `temp_buffer` = `card_buffer`, `keep_temp` = `l.keep`, line unchanged. |
| S2 | done (code + tests) | the host ray tracing line gains "; card buffer pool (...)": asked = from the pool + newly made + no buffer, by kind, misses by reason, unaccounted; gives = kept + refused by reason, evicted, unaccounted; pool MB / idle count / cap. Must-fail: `a_wrong_kind_or_too_small_buffer_is_refused` (unchecked take hands out the wrong buffers), `the_line_balances...` (an ask without outcome shows unaccounted 1). |
| S3 | done (code + model tests) | buffers go back only at their list's reset (`Deferred::clear_keep_capacity` / `Drop`, the point `list::recycle` frees them today) with ticket `host::next_flight_ticket()`; a take needs `submissions().1 >= ticket`. Tests `a_buffer_in_the_air_is_not_reused` (must-fail: without the check it is handed out), `random_use_never_hands_out_a_buffer_in_the_air`, `structure_buffers_are_never_pooled`. |

## Which buffers are which (S3)
- Per-frame TEMPORARIES (pooled): scratch, decoded inputs, instance arrays, instance counts. Each is made for one batch of one list, named only by that list's commands, held by that list until its reset.
- LIVE STRUCTURES (never pooled): `dest_buffer`'s structure buffers (records in RECORDS / RUN; later frames update them in place, 60.9 a frame, and trace / copy from them; they stay in the acceleration-structure state). Their asks are counted on the line as "live structure, never pooled"; MEASURED creations 0.01 a frame already (`dest_buffer` reuses the record's buffer).
- Not touched: the read-back buffer of the counts (`readback_buffer`), list upload memory.

## State rules used (ref/api-docs, offline D3D12 docs)
`using-resource-barriers-...-direct3d-12.md` "State decay to common": buffers decay to COMMON when their ExecuteCommandLists completes, whatever barriers they had; "Common state promotion": buffers promote from COMMON to UNORDERED_ACCESS (and every read state) on first use; a transition recorded on a COMMON resource may name any promotable state as before-state. So a reused temporary (handed out only after its last list finished) needs no new barrier; the existing ones (before = UNORDERED_ACCESS) stay valid. DXR spec (Raytracing.md): structures stay in RAYTRACING_ACCELERATION_STRUCTURE: the reason they are excluded.

## Contract
Host-only buffers the title never sees (no title memory written, no title-visible value): SILENT on every contract; the kit was not needed for this change.

## Sources used
Code graph: `graphify explain` on `card_buffer` found no node (an inner fn of `mod card`; the snapshot lists only `host.rs` look-alikes), so rg in the worktree for every site. ref/api-docs for the state rules. Exa: not used (the offline docs answered the one question). Model: `rbpool.rs` (READBACK-POOL-1).

## What MAX reads in the run
- At start: `host ray tracing: per-frame card buffers are kept by size class ... (VICTORY_HOST_RT_POOL=1, HOST-RT-POOL-1)`.
- On each `host ray tracing (shadow), over N frames` line: `our CPU ms: ... (of it making X card buffers a frame Y)` should fall from ~15 / 13.2 ms to near 0 once warm; the appended `; card buffer pool (...)`: `from the pool` ~= asked, `newly made` ~0, both `unaccounted 0`, `refused (still held elsewhere ...)` 0 (non-zero = a buffer leaked a reference and is freed as before), `pool holds` MB under the cap.
- Frame: ms/frame A/B against `VICTORY_HOST_RT_POOL=0` (wall GUESS -2 to -6 ms, FRAME-SPLIT-1); the landing helper's DestroyAllocation2 time should drop.
- Risk to watch: device removal (a reused buffer still in flight would show as corruption / TDR; the ticket check forbids it by construction).

## Tests
`tools\lock run --kind test --owner HOST-RT-POOL-1 -- cargo test -p victory-gpu --lib -- hostrt::pool hostrt::build --test-threads=1`: 40 passed, 0 failed (02:47; 11 pool tests + 29 builder tests). Run in parallel (default threads, 02:47) the process died with 0xc0000005 while `the_decode_passes_stay_inside_the_copy_on_warp` (WARP, no pool code) was running. It passes alone. GUESS: WARP tests running in parallel; NOT checked on the base: test single-threaded until it is. `cargo check -p victory-gpu` (non-test build, through the lock 02:48): clean, exit 0.
Commit 92e9935be on max/rt-pool. Not done: no card measurement (MAX's run).
