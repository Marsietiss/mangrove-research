# TWIN-EXACT-3: OWN-PUB (ARCH6-LEAN-1 R1-R8) in Rust behind VICTORY_TWIN_SYNC_EXACT=3

2026-12-07. Task TWIN-EXACT-3 (fix for the one-frame tree flicker the user saw at the shop 15:44, exe 84fefc132, HEAP_TWIN=1).
Session 4b5adf70 died at 15:57 on an account limit with an uncommitted switch value; session 0e1a1334 (acct 2) resumed from that worktree and its scratch draft.
Branch `max/twin-exact3` (worktree `W\build-twin-exact3`, base integration 84fefc132). Switch: `VICTORY_TWIN_SYNC_EXACT=3`, SET AT LAUNCH (see "Live change" below). 0 / count / 1 / 2 keep their behaviour; 0 stays the default and is byte-identical on the title-visible path.

## Scope table
| id | status | evidence |
|---|---|---|
| S1 | done (code; picture unproven until MAX's run) | OWN-PUB R1-R8 in `heap_twin.rs` (block "TWIN-EXACT-3"), `host.rs` (synchronous submission in the book, `SyncWriter`), `xmem.rs` (alias book feed). Map below. |
| S2 | done via the conservative-route option (A1 itself not made true: U_Lim) | R8: card bytes no flight in the air declared take the conservative whole send and are counted (UNHANDED in argument parts, sampled others), admission line with unaccounted for both the publication and the sync split; observer state words (NOT EXERCISED / NOT OBSERVED / OBSERVED); positive controls named. A1 itself is NOT made true (declarations are not completed): that is the measured gap, now counted and routed. |
| S3 | done (TEST LINE: 96 passed, the 2 failures fail on base 84fefc132 too) | 11 named tests + property check, every must-fail half in-test (planted defect bits `plant::*`, compiled into tests only, or the older value). |
| S4 | done (commit e5b5b9ab6 queued on the merge train, switch VICTORY_TWIN_SYNC_EXACT=3) | commit + merge-train entry + this note + WORKBOARD line. Run recipe below (two spots). |

## Contract map (own words)
- LD-A1 (one copy; a GPU store changes the title's bytes in place, bytes the GPU never stores keep the CPU's value): the oracle of the property check is exactly this machine. R3 keeps it on the card side (only bytes the title changed are sent where the card owns bytes); R7 keeps it on the title side (the card's bytes reach title memory at the landing).
- MEM-A16 (one physical page at several addresses shows the same bytes): R1. Records and twin copies are keyed by the lowest heap address showing the physical page (`cell_part`), sends write every twin copy, publication writes every title address. STRICTER-THAN-CODE note: xmem keeps per-address title copies (pre-existing I_Lim, TWIN-ALIAS-CONTRACT-1 U1); R1 here cannot repair the title side.
- CP-A25 (the card sees what the title wrote before its submit): R3 at the sync before each submission, R4 for the late patch (`patch_owed` -> `copy_up` -> the same exact send under 3).
- GX-A10 / GX-A12 (memory a submission uses is reused only after its fence): R5 (book before the card can run the flight), R6 (land only after the fence; host `wait_fence` sites unchanged), R7 publication before the tell.
- MEM-A29 (no GPU store into GPU read-only memory): such bytes are never published (v2.2 rule kept; counted).
- SILENT: how a title-visible byte behaves when a card write was never declared (A1 broken). Our rule: the title's byte wins (as 0 does), counted. This changes nothing vs 0 for those bytes.

## What changed vs v2.3 (`2`)
| fix | v2.3 | `3` |
|---|---|---|
| F1 / R1 | record by heap address | record by physical page (alias book from xmem; regroup drops records, counted) |
| F4 / R2 | record made lazily at the first send (unknown bytes never published, `trUnsent`) | record made WITH the twin at placement (`fill_pub`, before the span is covered) |
| R3 / R8 | exact sends everywhere (undeclared card bytes kept forever, never published) | exact sends where a flight IN THE AIR declared the byte; whole send elsewhere (undeclared card bytes: title wins, counted) |
| R4 | `patch_owed` uses `copy_up` (exact under 1/2) | same send, now OWN-PUB's (the card's in-air bytes survive) |
| R5 | IN_AIR mutex, numbered late flights only; synchronous submission published after the fact with deferral | own book `PUB_AIR` (RwLock; lock order shard -> book, book never held while taking anything); the synchronous submission is in the book from before its Execute until after its wait (`SyncWriter`) |
| F2 / R7 | deferral: bytes another flight in the air declared are skipped | no deferral |
| F3 / R7 | argument parts only | every part in the spans |

## Code sites (worktree lines at commit)
- `heap_twin.rs`: `send_part_pub` (R3/R8 + observer), `fill_pub` / `fill_pub_uncovered` (R2; called in `place` and `place_view` before `cover`), `pub_numbered` / `land_pub` / `land_pub_on` / `pub_now` / `publish_pub` / `publish_alias` (R5/R7), `heap_page_shown` / `alias_parts` / `cell_part` / `drop_records` / `mirror_aliases` (R1), `SyncWriter` (R5 synchronous), `pub_line` (admission line), `flight_numbered` and `landed` dispatch to the `3` book; `writers_in_air` counts both books; `sync_wants` and the `2` hand-back now test `Exact::Own` explicitly (identical for 2).
- `host.rs` submit (synchronous path): `SyncWriter::number` after the sent-ahead branch, before `ExecuteCommandLists`; `twin_sync.land()` right after `landed_sync`, before the bottom-of-pipe writes.
- `victory-hle xmem.rs heap_pages_mapped`: `heap_page_shown(at, new)` per changed heap page (only reached for the twin's heap).

## Tests (S3): named test -> proof item -> must-fail half
| test | item / trace | must-fail half (in the same test) |
|---|---|---|
| `t_records_made_with_the_twin` | I1 + R2, `trUnsent` | `plant::LAZY_RECORDS` -> byte lost (`ownPub_needs_creation_records`) |
| `t_card_write_without_flight_is_counted` | I3 / R8 / A1 observer | declared vs undeclared: count 1 vs 0; positive control `agree >= 1` (`ownPub_fails_undeclared`) |
| `t_sync_keeps_card_bytes` | I4 + R3 | `plant::PAGE_COPY` reverts the card byte |
| `t_late_patch_keeps_card_bytes` | R4 / S7, preP / restP | `plant::PAGE_COPY` (`pageCopy_loses_card_write`) |
| `t_land_before_fence_is_refused` | I7 / R6, `trE` | landing before the card's store loses it (guard = host `wait_fence`) |
| `t_tell_after_publication` | I8 | (positive: byte and book state at return) |
| `t_alias_reads_card_write` | R1, `trAlias` | `plant::BY_ADDRESS` (`ownPubByAddr_fails_alias`) |
| `t_overlap_publishes_at_first_landing` | R7 F2, `trD` | `plant::DEFER` (`ownPubDefer_fails_overlap`) |
| `t_no_stale_over_reset` | R7 F2, `trB` | `plant::DEFER` (`exact2v23_class_b`) |
| `t_reset_outside_args_delivered` | R7 F3, `trA` outside args | `plant::ARGS_ONLY` (`exact2v23_class_a_outside_args`) |
| `t_same_value_reset_after_card_write` | R3, `trA` | value `1` loses it (`exact1_class_a`) |
| `t_owner_is_twin_iff_card_changed` | I2 + whole guarantee: property check, 8 events (cpuStore, cpuLoad, submit with declared + actual footprint, gpuStore, gpuLoad, fence, land, tell) in random order, 300 seeds x 80 steps, oracle = one copy per cell, I2 checked after every step, watch-named sync (dirty parts only) | each plant (LAZY_RECORDS, PAGE_COPY, DEFER, ARGS_ONLY) and value `1` must be caught on >= 1 seed |
| `the_exact_switch_parses_three_and_books_apart` | switch + book separation, `SyncWriter` drop | 2 keeps its own path |
The seed traces trA..trE, trAlias, trUnsent and preP/restP are the named tests; the random check is the property.
Not covered by a test here: `t_held_list_sees_write_before_meet` / `t_write_before_put_named_late_is_owed` (S7 boundary rules belong to HEAP-HOOKS-7's owed machinery, unchanged by this branch; their existing tests `the_owed_patch_closes_the_gap` / `with_the_patch_off_the_owed_page_is_missed` stand).

TEST LINE (commit e5b5b9ab6, `python -I tools\lock.py run --kind test --owner TWIN-EXACT-3 -- cargo test -p victory-gpu --lib heap_twin -- --test-threads=1`): `test result: FAILED. 96 passed; 2 failed; ... 2620 filtered out; finished in 3.63s`. Both failures are on the base too:
- `heap_twin_admission_obeys_effective_late_submission`: known base failure (listed as fails-on-base in `logs/train-check-*.log`).
- `a_landing_accounts_for_every_declared_byte` (a `=2` test, code unchanged by this branch): order-dependent. Alone it passes on head (`2 passed`). In the `heap_twin::tests::a_` subset it fails on head AND on base 84fefc132 with the same result (`12 passed; 1 failed` both; files swapped back to base for the run, worktree clean after). Pre-existing, not this branch.
Property check output: `lazy records (R2) caught on 123 of 300 seeds`, `page copy (R3/R4) 69 of 300`, `deferral (R7 F2) 6 of 300`, `argument parts only (R7 F3) 177 of 300`, `EXACT=1 262 of 300`; OWN-PUB itself 0 violations on 300 seeds.

## Host RT inputs (MAX 16:53 addition; answered from CODE, not from a run)
(a) YES, with `VICTORY_HEAP_TWIN=1` the host RT build reads its inputs from the heap twin whenever they lie in twinned parts:
- `hostrt/build.rs` `plan_geometry` (vertex buffer, index buffer, packed indices, transform) and `instance_pass` (instance array, `InstanceSource::Array`) get the card copy from `geometry_copy` -> `shadow::existing` (`shadow.rs` ~12939). Its FIRST choice under a parts mode is `heap_twin::part_known`: the twin's part. They then call `Shadow::refresh` -> `HostList::defer_refresh` (`host.rs` ~15556). For a placed copy that is the submission's twin sync (`update_old` -> `heap_twin::refreshed`), the same sync that sends whole title-written parts.
- So a card-written byte in such a part (instance lists or counts the title's culling writes, a GPU-made vertex range) is reverted by the whole-part send exactly like the tree's argument counts. The RT build recorded in that submission then reads the stale title bytes for one frame. That is the same one-frame mechanism as the tree flicker. The lead in the 16:5x board line is supported by code; whether it is what the user saw is still GUESS until the run below shows it.
- Not through the twin (unchanged, outside this task's path): `InstanceSource::Pointers` and the no-copy `fill_scratch` fallback read title memory directly at submit.
(b) Under `=3` they are covered at the same site. `send_run` -> `send_part_pub` is the sync for EVERY placed part, not for argument parts only (F3), so declared card bytes in any part an RT input lies in are kept, not reverted. The publication lands them at the fence (R6/R7), before the next submission's RT build reads them. The book is taken before the card runs (R5), so a build in the same list as the writer sees the card's bytes in the twin. The limit is the same as for the trees: card stores nobody declared (A1, U_Lim) still take the conservative whole send and are counted (`UNHANDED`, `undeclared in other parts`). The run line says how many.
(c) Recipe: see the picture check below (RT reflections at both spots).

## Live change (I_Lim)
`twin_sync_exact` is a live switch. A change INTO 3 drops every record (LIVE-SWITCH-1 epoch) and placements already made are not refilled, so the first send of each part is the no-record path (R2 BROKEN, counted and warned, conservative). Use 3 from launch. Out of 3: as for every value.

## Run recipe for MAX (agents never launch)
Config: integration exe with this branch, Series X + RT on (standing), `VICTORY_HEAP_TWIN=1`, `VICTORY_TWIN_SYNC_EXACT=3` at launch, recorder on. No baseline arm (ledgered reference: batch 1 run 20261207-154835, same exe line, `TWIN_SYNC_EXACT=count` at the shop: 4,949 `TWIN SYNC REVERT` lines, 0.59 syncs a frame reverting ~118 card-written argument bytes).
Spots (tools-ab poses, free-fly camera): (1) `pose-shop.json` (the 15:44 flicker spot), (2) `pose-spot2.json` (trees near the helipad), optional (3) `pose-urban.json`. At each: 60 s still, then look-backs (the TREE-VANISH-3 trigger), recording kept.
Lines that answer it (grep the run's victory.log):
- `heap twin OWN-PUB per frame` must say OBSERVED; `R7 declared bytes ... + unaccounted 0.0`; `no record 0`, `never known 0`; `OBSERVER ... (must be 0) 0.0`; `CANARY (must be 0) 0.0 (positive control caught 1 of 1)`; `R3/R8 sync bytes ... + unaccounted 0.0`; `parts with no record at a send ... 0.00`.
- `heap twin hand-back reached (VICTORY_TWIN_SYNC_EXACT=3` once (site reachability); no `EXACT=3 hand-back never ran`.
- FLICKER: `TWIN SYNC REVERT` lines under 3 are ONLY undeclared card bytes (A1 broken). Expect far fewer than count's 4,949; the line `A1 observer (OBSERVED): card bytes no flight in the air declared (UNHANDED ...): argument parts X` gives the residue a frame. X = 0 with the observer OBSERVED = the flicker mechanism is gone at that spot; X > 0 = remaining undeclared writers (next work: complete their declarations, A1), still reverted one frame at a time as today.
- `card bytes kept as declared {..} (in argument parts {..})` > 0 = the positive control that the fix acted (these are the bytes count reverted).
- No `TWIN OWN-PUB R2 BROKEN`, no `OBSERVER/CANARY FIRED`, no `INDIRECT GROWTH` (lost-reset shape of run 204016).
- Picture: by eye at both spots on the look-backs: no one-frame tree vanish, AND no one-frame RT reflection flicker (host RT on, `VICTORY_HOST_RT` as in the 16:52 runs reflect62/63; look at a reflective surface, e.g. shop windows / wet ground / cars, with trees or props in the reflection); and no stretched slabs (the 2 v2.3 failure, run 004452). Stop at once on slabs or a device removal.
### Cost (MAX 16:2x constraint, ASK-STAGE-1: `count` made the sync 15-37 ms instead of 4-5 ms; the submitting thread waits for it in `twinbeside::join`)
`=3` does NOT use count's per-part path (`send_part`); it has its own `send_part_pub`:
- Hot path (no flight in the air declared a byte of the part, every byte known): one compare of title vs record by 8-byte runs (`changed_runs`), one whole copy title -> twin (what `=0` does) and one title -> record. No per-byte loop. CODE estimate (not measured): ~0.5-1 us a part on top of `=0`'s copy; at ~2,300 parts a frame (shop, run 154835) ~1-2 ms a frame. GUESS until measured.
- Per-byte work only in parts a flight in the air declared (the bytes the fix is for).
- Twin reads (card memory, slow: the cost of count): the A1 observer reads an argument part one time in 8, at most 2 a sync run, other parts one in 1024, at most 1 a run (count read up to 32 argument parts a run). The UNHANDED counts are therefore a SAMPLE; the line gives the parts read so a rate can be scaled. The publication's observer/canary second reads run on one part in 16.
- Remaining cost risk (U_Lim, not measured): R7 publishes the WHOLE declared population (F3), so every landing reads the twin over every declared byte inside the spans (`twin read at landings .. MB a frame`). v2.3 read argument parts only. This runs on the relay/settling thread, and on the submitting thread for synchronous submissions (Tracy zone "submit: the heap twin's writes published (synchronous, OWN-PUB)"). If it is large, the next step is a card-side compare (the card's own diff of declared ranges, as `card_back` does) rather than CPU reads of write-combined memory.
How to read it: the `heap twin OWN-PUB per frame` line's `cost (ASK-STAGE-1 target ...)` clause: `sends X ms a frame (N parts compared, M MB compared), observer twin reads Y ms, whole sync Z ms a frame; twin read at landings A MB a frame (...), publication B ms a frame summed, the most of one C ms`. TARGET: Z within ~1 ms a frame of the `=0` sync at the same pose (the `heap twin per frame` line's `syncs .., .. ms` with `=0`, ledgered, e.g. 4-5 ms at the shop per ASK-STAGE-1); Y well under 1 ms; B reported separately (it is off the submitting thread unless synchronous). A Tracy capture of the run settles it (profilers rule).
Also: `book wait .. ms`, `R2 records made .. (.. MB filled), parts with a record N (M MB of records)`; host RAM for records is ~1.25 x the placed bytes (5 KiB a 4 KiB part), and every placement under `3` is filled into twin + record at once (`PlaceFilledBytes`).

## Labels for what is not done
- A1 (every GPU store declared) is NOT made true: U_Lim (which writers are undeclared is not known; the observer now names the residue at runtime). The branch routes them conservatively (I_Lim: same as 0 for those bytes).
- R1 title side: I_Lim (xmem's per-address title copies).
- Live change into 3: I_Lim (no refill of existing placements at the flip).

## Sources used
graphify-code (heap_twin `landed` / `flight_numbered` / `landed_sync` / `sync_*` neighbourhood; every line then checked in the worktree), contracts `docs/contracts` (CP-A25, GX-A10/A12, LD-A1, MEM-A16, MEM-A29), ARCH6-LEAN-1 for the algorithm and test list. The kit graph was not queried: the contract rows already carry the kit citations and no title-visible rule beyond them is touched. Exa not used: no D3D12 or driver question was open.
