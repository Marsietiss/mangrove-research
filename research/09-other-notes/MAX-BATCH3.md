# MAX batch 3

Branch exp/max-batch3 (80ec5c981), worktree build-max-batch3, from exp/max-batch2 e92e81464. Not pushed, no game run.

## Merges (in order, all three succeeded)
1. exp/max-threads (9024709be): clean.
2. exp/max-gate: conflicts in perf.rs and modmenu.rs (both sides appended a new switch; kept both, array sizes 66 -> 67 menu switches, 47 -> 48 live switches). Trivial. Commit 8e4f765d3.
3. exp/max-skyscope (80ec5c981): clean.
Do not merge with exp/scout-apply-7 (same page-recycle / small-map lines).

## Tests on the merge (single-threaded, under BUILD-HOLD)
- victory-gpu (diagnostics) pipeline:: perf:: modmenu::tests::perf_switches title_raise: 88 passed.
- victory-gpu modmenu:: watch:: holders:: 137 passed (includes the level-3 lock/timing watch tests, run one at a time).
- victory-gpu gate/hole tests (4 in pipeline::make): passed, 16 matched.
- victory-hle kernel:: affinity:: freeze_holder:: 16 passed.
- victory-shader sky_lds 5 passed.
- Not run: full victory-gpu / victory-shader suites, clippy, repeat-20 loops.

## Exes (play-coolfox\, pdb beside; staged copies byte-checked)
- mangrove-max-batch3.exe (diagnostics): fe8ec303da524674fd5d230419fbe1188e00920d86916c791534fa9a4de3ed7c; staged as victory.exe + victory.pdb (old ones: .prev-batch2).
- mangrove-max-batch3-lean.exe (no diagnostics, target-lean dir): 6b90d737938eac94f1caab16bab5ae4ae0a6a33bdb58c0ab8e9861b7b68763aa; staged as victory-lean.exe + victory-lean.pdb.
- Strings in both: VICTORY_GATE_ALWAYS, VICTORY_LDS_ONLY, VICTORY_TITLE_RAISE, VICTORY_TITLE_AFFINITY, VICTORY_THREAD_CALLS_LOG.

## Launchers (play-coolfox\ and the staged play-coolfox\; CRLF, ASCII, no tabs; from Play-max-batch2.cmd)
Common (Play-max-batch3.cmd): batch2 + MAP_DECOUPLE=3, GATE_ALWAYS=1, LDS lines kept (LOOP_ATOMICS=1, BOUNDS=1; now only the cloud sort a1bf269d changes because VICTORY_LDS_ONLY is unset), PAGE_RECYCLE=1, SMALL_MAP_OPEN=1, DSTORAGE_PRIORITY=below, DSTORAGE_BOOST_MS=16; NEUTRAL_UNMAKE removed; TITLE_RAISE and TITLE_AFFINITY unset (title_raise is live: set_switch title_raise 0/1/alt).
- Play-max-batch3-cold.cmd: cache dir bvh-runs\cache-batch3-cold-<ts> (new, empty).
- Play-max-batch3-relay0.cmd: + VICTORY_RELAY_COPY=0.
- Play-max-batch3-lean.cmd: runs victory-lean.exe.
Note: THREAD_CALLS_LOG, FREEZE_HOLDER are as in batch2 (holder on; thread calls log not set; add VICTORY_THREAD_CALLS_LOG=1 by hand if wanted).

## Run plan
1. Play-max-batch3.cmd, 10 min, warm cache, route 225603 + freezelog2 beside. Answers: level 3 + ports baseline frame time and freezes (get_stats; freeze holder stall lines, "protection changes over 50 ms ... at priority P"). Phases of ~90 s: set_switch title_raise 1 / 0 (log "title raise (...)" N>0). Also set_switch gate_always 0/1/2 at a later area; check `scene start:` lines (K near 0) and the 5 s "hole draws waited" lines. LDS: sky at -2058,-5257.83 clock 12, no 8x4 cloud rectangles, `SKY-LDS ... only=a1bf269d5b19f025` log line, shader-cache misses +1 only. White tree flashes: should be gone (no NEUTRAL_UNMAKE).
2. Play-max-batch3-cold.cmd, ~8 min (user plays; GAME-LOCK, driver-cache note in COLD-CACHE-RESTORE.md if caches are moved). Answers: world entry gate under gate_always=1: 0-90 s "dropped N/frame without a host pipeline: being made" near 0, dropped_past_budget near 0 for shadow/depth/opaque, frames <= ~310 ms, no shadow staircase; staircase on a fresh cache vs warm (is it the cache?). Try set_switch gate_always 2 in a later phase. STOP-RUN after world entry + two scene lines.
3. Play-max-batch3-relay0.cmd, ~5 min at 64 lists: relay copy off (MAX-FENCE-1.md); judge torn frames / frame time versus run 1.
4. Play-max-batch3-lean.cmd, ~5 min, same route as run 1: timing A/B diagnostics vs lean (get_stats works).
Do runs 1-2 first; 3-4 only if 1 is clean.
