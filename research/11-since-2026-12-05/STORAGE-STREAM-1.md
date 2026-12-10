# STORAGE-STREAM-1 (2026-12-06): loading, textures, streaming.

Fable 5.2, architecture + implementation. Branch `max/storage` (worktree `build-storage`, off `integration` 2f08ee7f6).
Scope: everything between the game's files and a texture / model the card can use. No game launched by this agent.
Labels: KIT / MEASURED / CODE / EXA / GUESS; limits H_Lim / I_Lim / U_Lim.

## 0. Sources used (per finding below)
- Code graph (`graphify-code`): `dstorage.rs` scheduler, `Files::read_at`, `into_destination`, `texture.rs` queue, `prot.rs` VirtualQuery sites, `host.rs` `upload_buffer_once`.
- Kit graph + `docs\contracts\DS.md`, `TX.md` (kit 10.0.26100.9661, own words): DS-A3, DS-A5, DS-A10, DS-A2; TX rules for creation and residency.
- Notes graph + grep of WORKBOARD / MAX-*: `notes\gpu\DSTORE-ORDER-VERDICT.md`, `STREAM-HITCH-1.md`, `TEXTURE-WAIT-1.md`, `TREE-POPIN-1.md`, `FUN-REVIEW-1.md` (board 13:3x).
- Runs: all 48 of `rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-*` (victory.log; `env.txt` only through a grep for `^VICTORY_|^MANGROVE_`).
- Exa (search words only): Windows file cache and unbuffered reads (Microsoft Learn File Caching / File Buffering), host DirectStorage decompression formats.
- W\ref builds: not needed for what was built (no code taken from any).

## 1. Time line of one load (run 20261206-125439, exe 8630ce11b, FAST through ab.py; MEASURED from victory.log)
| t from process start | what | cost |
|---|---|---|
| 0 - 4.9 s | host start until the D3D12 device is ready | 4.9 s |
| 4.9 - 12.6 s | title boot until the first submission / swap chain (5.5 s between the 'prefetch order not read' and 'early list seed not read' lines: the rig has no `first-use-0.4.5.txt` / `early-seed-0.4.5` files) | 7.7 s |
| ~13 - 46 s | boot / logo phase, frames of 2 - 6 s each: prep `ask` stage in seconds, 'guards ... others 1 call 4805 ms', PROT LAZY `vq_ms` 1.3 - 6.1 s per line at 12 - 16 ms per VirtualQuery | ~33 s |
| 48 - 65 s | menus at 600 - 1000 fps, waiting for the harness keys (30 / 35 / 50 / 65 s) | harness, not the title |
| 65 - 88 s | the load itself: placed slots 2,379 -> 196,566, textures 888 -> 35,096 (270 -> 1,497 MB), process private 8.9 -> 17.0 GB, one 3,282 ms frame at world entry, one 585.7 ms 'resident call' for the 1024 MB upload buffer on victory-submit | 23 s |
| ~93 s | world (7,242 draws) | |

48-run table (MEASURED, script in the scratchpad, same lines per run): two populations.
- SLOW: measured runs through ab.py's older `Play-mangrove.cmd` (neither `VICTORY_SECTION_MB=2` nor `VICTORY_ARCH1_SECTION=all`): 20 - 50 s of frames longer than 1 s before the world, load starts at 53 - 72 s, world at 77 - 116 s, PROT LAZY `vq_ms` summed 32 - 54 s.
- FAST: `SECTION_MB=2` (the user's Play-playable launches 070032 / 101620 / 122940 / 123522 / 124110) or `ARCH1_SECTION=all`: 3 - 9 s of long frames, load starts at 25 - 46 s, world at 48 - 79 s, `vq_ms` 0 - 717 ms.
- The user's launches: world at 48 - 52 s normally (about 30 s of boot + intro, 15 - 22 s of load proper); 74 - 79 s when host start took 25 - 37 s (124110, 122940: cargo builds and low memory at the time).

DirectStorage itself is NOT VISIBLE in any log of today: the profiles' `VICTORY_LOG` shows `victory_hle` at warn, and no `dstorage*.log` is on disk. Its share of the 15 - 23 s load is U_Lim until the count below runs.

## 2. Ranked costs (by what the player gets)
| # | cost | gain | cause | contract | fix | state |
|---|---|---|---|---|---|---|
| 1 | Boot phase of measured launches: 22 - 50 s of multi-second frames | 22 - 50 s per measured launch (not the user's launches, they already have it) | MEASURED (two populations by one switch; `vq_ms` sums) + CODE (PROT_LAZY guard holds ask VirtualQuery over the one multi-GB section view; the scan is per region). I_Lim | host-only (how we map is ours; MEM rules untouched) | zero build: `VICTORY_SECTION_MB=2` in the measured launcher (changes the measured config: conductor's decision). Code: the guard keeps its own protection record, no query (prot.rs; owner of prot-fix) | not built here (other owner's file); recommendation |
| 2 | Memory headroom while streaming: the game alone leaves 1.2 - 1.9 GB of 32 GB free (MAX, helipad); freezes of 1.2 - 13.7 s when something else takes memory | the freezes themselves are STALL-1's: MEASURED there = agents' cargo tests beside the game (22 of 25 inside lock grants), fixed by the lock setting, 0 gaps over 1 s in 29 cargo-free minutes. What is left for storage: the margin (how much of the missing headroom is file cache and worker buffers of ours) | MEASURED: my own reading of run 123522 agrees (stalls at 86 - 503 MB available, during builds). Storage's share of the memory: U_Lim (no number: the count prints it) | host-only for our buffers and the file cache (the console has no file cache: KIT, DS-A10 names only the destination bytes) | (a) the count says what the workers keep; (b) reads past the file cache while memory is short; (c) idle workers give their spare buffers back. Goes with STALL-1's `VICTORY_PRESSURE_WINDOWS_MB` (same idea for window copies) | (a)(b)(c) BUILT, off; gain GUESS until run, and smaller than first thought now that the freezes have another cause |
| 3 | The load proper, 15 - 23 s | unknown split: file read vs zlib vs BCPack vs landing vs texture creation (U_Lim: no line today) | CODE: 32 workers, 32 MiB of compressed source in flight, 100:10:1 lanes; MEASURED in gameplay only (DSTORE-ORDER-VERDICT: workers 0.05 - 1.5 busy of 32, backlog zero 95.9 %) | DS-A3 kept (completion order), DS-A5 SILENT (start order), DS-A10 (staging is ours) | measure first: `VICTORY_STORAGE_COUNT=1` during one load. Then, by its numbers: raise the 32 MiB staging limit if 'starts held back for staging' is large; an own decoder pool if zlib dominates | count BUILT, off |
| 4 | Texture queue: every table-referenced texture waits 8 frames (`tabled_frames=8`), 200 - 600 due, oldest 8 frames | up to 8 frames (about 240 ms at 30 ms) of late texture after a camera move | MEASURED (queue lines at the helipad) + CODE (perf.rs `tabled_frames`) | TX: when a texture's bytes become visible on the card is SILENT; title-visible only as pop-in | zero build: live switch `tabled_frames` 8 -> 2 / 0 in one launch, read 'oldest' and the pop count; fresh-first order (TEXTURE-WAIT-1 step 2) is the code change | not built (eye judgement needed; not TREE-POPIN-1's shader fix) |
| 5 | One 585.7 ms stall creating the 1024 MB upload buffer on the submitting thread, and a 3,282 ms frame at world entry | one hitch of ~0.6 s per launch (+ part of the 3.3 s frame, unsplit) | MEASURED ('resident call' line) + CODE (`host.rs` `upload_buffer_once`) | host-only | create it at device start on another thread, or grow in steps | not built (host.rs is shared with five running agents; small prize) |
| 6 | Streaming follows the PLAYER, not the free camera | pop-in / low detail at every freecam benchmark pose | user's eye (board) ; where the title keeps its streaming focus: U_Lim | title-visible, SILENT | FREECAM_PLAYER_FOLLOW (built by others, in integration) is the working route; a focus override needs live memory work | not attempted |
| 7 | Steady state: VirtualQuery ~16k / s (about 60 ms / s over all threads), texture refreshes 4.2 ms / frame over all threads (1.6 ms asking) | under 1 ms of frame wall time (GUESS: thread time, not wall) | MEASURED (prot cost + texture lines at the helipad) | host-only | folds into #1's code fix | not built |

Parked, with class (the implementation, not the idea):
- Request coalescing / oldest-first order in DirectStorage: I_Lim, cost verdict (DSTORE-ORDER-VERDICT, MEASURED no backlog to reorder in gameplay). Reopen if the count shows a backlog during LOAD.
- GPU decompression of the title's streams: I_Lim. EXA: the host library decompresses on the card only for its own two formats; the title's are zlib + BCPack, so it would take an own compute decoder. Reopen if the count shows decode time dominating the load.
- Decoded-data cache across launches: I_Lim (disk + memory cost, no measured prize yet).
- Frame cap on the load screen (menus run at 600 - 1000 fps beside the loader): GUESS that it starves the loader; pacing is title-visible SILENT. One launch with the existing F8 `frame_cap` answers it.

## 3. Built (all off by default; off = the old path, same bytes)
Files: `crates/victory-hle/src/modules/dstorage/census.rs` (new), `dstorage.rs` (hooks), `crates/victory-gpu/src/lib.rs` (`host_available_mb`).

| switch | default | kind | what |
|---|---|---|---|
| `VICTORY_STORAGE_COUNT=1` | 0 | launch, count only | every 5 s one line, target `victory_gpu::host::storage` (shown by today's profiles): requests = ok + failed; by kind raw / zlib / bcpack / zlib+bcpack; by destination address / pages in place / pages through a buffer; `unaccounted`; MB written from MB of source, MB/s; workers busy; waited for a worker (mean, most); per request ms split read / zlib / bcpack / page list / opening / telling / other; queued now; starts held back for staging; spare buffers kept by workers MB. First line when armed = the positive control. |
| `VICTORY_DSTORAGE_IO=auto` (+ `VICTORY_DSTORAGE_IO_AUTO_MB`, 4096) | `handles` | launch | per file read: past the file cache (unbuffered handle per worker) only while the PC has less than the line available, else through the cache as today. Admission line `DSTORAGE IO auto per ... s`: file reads = past the cache + through the cache [room, memory not read, no handle, read past it failed]; `unaccounted`. |
| `VICTORY_DSTORAGE_SPARE_IDLE_S=<s>` | 0 = never | launch | a worker idle for that long gives its two spare buffers back (those of 64 KiB and more). Line `DSTORAGE spare idle per ... s`: looked at = given back + empty + kept under 64 KiB; `unaccounted`; kept now MB. |

Contract: all three are host-only (file cache, worker buffers, a log line have no console counterpart: KIT silent because the thing does not exist there, not a SILENT title-visible rule). DS-A3 / DS-A10 untouched: same bytes, same completion path; shown by the same-bytes tests. Start timing changes only by the cost of an unbuffered read (DS-A5 SILENT, not title-visible beyond load time).
Cheapest valid route: file bytes -> destination has two valid host routes (through the cache = one extra copy + cache pages; past it = aligned read, no cache pages, but no re-read hits). `auto` picks by available memory; which is cheaper in ms is NOT MEASURED (U_Lim): the cache's pages may be reclaimed for free from standby, in which case `auto` buys nothing.

## 4. Tests (targeted, through the lock)
Commit ba7a13377 on `max/storage`. `cargo test -p victory-hle --lib dstorage` through the lock: 46 passed, 0 failed, 1 ignored (the old read bench), three times (13:39, 14:09, 14:13).
Mutations, each through the lock, each failed its named test: chooser stuck on 'past the cache' -> `auto_reads_past_the_cache_only_when_memory_is_short_with_the_same_bytes` + `reads_go_past_the_cache_only_while_memory_is_short`; buffers not given back -> `an_idle_worker_gives_its_spare_buffers_back`; idle path never taken -> `workers_that_went_idle_still_read_the_same_bytes`.
In the first mutation run an OLD test also failed once (`a_full_explicit_queue_waits_for_a_submit_from_another_thread`: it sleeps 150 ms and expects three enqueues; 7 cargo slots were busy): passed in the five other runs; timing under load (GUESS), not from this branch's code path (it reads with `handles`).
Not run: `every_victory_variable_read_is_declared` (victory-gpu; fails on the base for three other variables, per the board); the three new variables are declared with `launch_var!` like the others in this crate (CODE).
`git merge-tree integration max/storage` at integration 0a6384b3d: clean.
Each test has a half that must fail:
- census: every request lands in one kind and one destination (a sample outside both shows as `unaccounted`); a sample takes its own worker's phases.
- `auto`: with little memory every read goes past the cache, with room NONE does (a chooser stuck on 'past' fails), unknown memory is said as such; the bytes are the same on all three; asked = sum of the routes.
- spare idle: a kept buffer still holds the last request's bytes, a given-back one comes back zeroed; under the floor stays.
- wired: the idle path runs in the real worker loop and the workers still deliver the same bytes, with the count on.

## 5. Runs for the conductor (each is a switch on the integration exe once the train has it)
1. COUNT (first; no risk, count only): FAST + `VICTORY_STORAGE_COUNT=1`, plain launch to the world, 60 s there, one area move if scripted. Lines: `STORAGE count armed` (must be there: else the switch did not arm and nothing below counts), then `STORAGE per`. Read during the load (the seconds where 'placed slots' climbs): MB/s, workers busy, 'waited for a worker', the ms split, 'starts held back for staging', 'spare buffers kept by workers'. `unaccounted` must be 0. Decides #3 (what the load is made of) and whether (c) is worth anything (spare MB).
2. IO AUTO (memory arm, with STALL-1's count run): `VICTORY_DSTORAGE_IO=auto` + `VICTORY_STORAGE_COUNT=1`, a play-profile session that reaches low memory (area moves). Lines: `DSTORAGE IO auto per`: 'past the cache' must be above 0 once available memory is under 4096 MB (else it did not engage: say so, not 'no gain'), 'no handle' and 'failed' 0, `unaccounted` 0. Worked = fewer / shorter freezes on the same route than the ledgered session AND read ms per request not worse than the count run's by more than ~20 %. Compare with the ledgered number, no baseline launch.
3. SPARE IDLE: `VICTORY_DSTORAGE_SPARE_IDLE_S=2` + count. Lines: `DSTORAGE spare idle per`: given back MB; 'spare buffers kept by workers' in the STORAGE line falls after the load. Worked = the MB given back is worth it (hundreds of MB); if the count run already shows under ~100 MB kept, do not run it.
Zero build, same day: `VICTORY_SECTION_MB=2` in the measured launcher (#1); live `tabled_frames` 8 -> 2 at the helipad with the pop watch (#4).

## 6. Not verified
- Nothing here ran in the game. Gains of `auto` and spare idle are GUESS; the count's own cost is not measured (a few clock reads per request; no count in the frame path).
- The cause of #1 is the timing split by one switch plus the code path; no profiler stack of the boot phase was taken.
- Unbuffered reads on the game's real files (sector size, file ends) are covered only by the temp-file test and the existing `direct` mode's tests; `direct` itself was never judged on the board.
- One commit, not three stages: the three switches share one new file and the same hooks.
- The STORAGE line is said when a request finishes, so the last window of a burst shows with the next request (its seconds say so).
- With the game alone leaving under 2 GB free, `auto` at its line of 4096 MB will read past the cache nearly always in the world: that is the arm as meant, but it also means the second-launch warmth of the file cache is not used; `VICTORY_DSTORAGE_IO_AUTO_MB=1024` is the gentler arm.
- The diff has had no independent review (loop step 6). It stores nothing in game memory beyond what the old path stores.
