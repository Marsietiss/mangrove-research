# LARP-OMM-2: make LARP_RT_OMM bake (Sonnet 5.5, acct 7; no push, no posting, no game launch)

Worktree `W\larp-omm-bake`, branch `perf/larp-omm-bake` from perf/larp-120 d541b16. STATUS (final, 12:3x): commit **712df10**; `tools\lock run --kind test --owner LARP-OMM-2 -- cargo test -p larp-gpu --lib omm` (log `logs\omm2-test-1.log`), printed: `test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 0.62s` (50 before + 12 new). NOT run on a card: no release build, no exe, no game (MAX launches). No kit (GDKX) rule applies (host-side D3D12). Sources: graphify-larp124 (v1.2.4 graph, no omm nodes: noise), graphify-notes (nothing on this), code read by named files; Exa not needed.

## What blocked baking (CODE evidence; the old log cannot split them)
1. `link.rs::pick()` (old): an entry with more than MAX_ITEMS=64 bake items hit `continue`: never taken, never refused, stays Wanted for ever. Count evidence: queued steady at 698-701 from 09:44:54 to 09:46:14 (the run's last line), 0 bakes submitted, 0 unread results.
2. `rt.rs` passed `seen_top` `job.instances.0`, which is the GPU address of the host's shadow copy (`copy.gpu(at)`), not title memory; `seen_top` reads it with `rt::read` (CPU read, ReadProcessMemory), which fails, and it returned at the first instance: NO entry ever became Wanted. If this is what happened in the run, the 698 were all "Kitted" and pick() was never reached. Fixed: `Job.instances_title` (the title's address `at`) is passed. The old log cannot say which of 1/2 held the 698 (U_Lim); the new line says.
3. Ruled out by code: `vet::bakes(p)` and `route()` compare the same `stage.shader.hash` string (binds "micromap top 23334" in the log show the hash matches); pending never cleared (no bake was ever submitted, but see 4); prims_per_frame (an entry's first item is always taken).
4. Extra: results were only read at the 5 s count line, so with pending busy only one batch per >=5 s could run. `wants()` now reads results itself (`collect_results`).

## Scope table
| item | state | evidence |
|---|---|---|
| 1 worktree + branch | DONE | W\larp-omm-bake, perf/larp-omm-bake |
| 2 admission breakdown in the count line | DONE (unit-tested; not seen on a card) | `stats::Admit` (23 places incl. tops seen / instance read failed / bottom levels wanted / bake dispatches / other-program dispatches while queued / bake in flight / none wanted yet / service called / pick empty / entry over the batch's items / item slots / prims cap / no bake context x3 / budget / setup failed / dispatch not recorded) + `QueueSplit` (queued = not yet seen in a top + wanted (+ over one batch) + part-baked remaining, `unexplained` shown); zeros say "events 0" or "no observer"; tests in stats.rs |
| 3 fix: entries over 64 items baked in parts | DONE (unit-tested; the card side is not run: U_Lim) | `plan()` takes ranges of items, `Progress`/`Part`/`Span` per entry, twin built from all parts' arrays (`link_geometries`, one array per part), Done only when the last part lands; the memory/accounting follows (shares) |
| 3b other blockers | seen_top address (above), results read at wants() | |
| 4 tests + must-fail control | DONE: 62 passed, 0 failed | 200 items -> batches 64,64,64,8 and Done; old pick leaves it Wanted (control); parts contiguous; prims cap; link_geometries across arrays; read_pairs (title memory ok, unreadable address fails = control of blocker 2) |
| 5 commit | DONE (sha in the WORKBOARD line) | |
| switch | `LARP_RT_OMM` unchanged, default off | no new switch |

Target dir deleted (C: was 61 GB free). Not done / open: the experiment (MAX: one launch `LARP_RT_OMM=1` + `LARP_CARD_TIMES=1`; read the `omm::link` line: `queued = not yet seen in a top ... + wanted ... + part-baked`, `admission: [...]`, `baked`/`on the card` > 0, then frame ms vs run 11:35). Untested on a card (U_Lim): arrays of earlier parts linked into a twin built in a later batch's list (same queue, in order by construction, not observed); `baked` counts micromaps baked on the card, a failed twin build of a multi-part entry is counted in the last part's items only.
