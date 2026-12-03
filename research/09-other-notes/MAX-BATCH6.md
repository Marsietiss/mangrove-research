# MAX-BATCH6 (2026-11-30)

Worktree build-max-batch6, branch exp/max-batch6 from exp/max-batch5 fe2d8e5c8 (author Marsietiss, neutral commits, not pushed, game never launched). build-max-batch5's 2 dirty files left alone.

## Commits (merges, --no-ff)
- c9a411651 exp/max-streamfix (b742a97ae)
- 62c0be59b exp/max-streamport (11fa5854d)
- 6f5337409 exp/max-drain (955f7a5b4) = **branch tip**
- **Not committed (working tree of build-max-batch6, IN the exe):** menu registry lines for the stream switches (crates/victory-gpu/src/host/modmenu.rs: map_first, stream_first, show_new_only (ON_OFF_ALT), dstorage_overwrite, dstorage_file_hold, hash_slices (0/1); SWITCHES 72 -> 78) + one blank line in perf.rs. The commit was refused by the auto-mode permission check; commit it from the main session (message suggestion: "Menu: list the stream and drain switches beside the other live switches"). Without it `host::modmenu::tests::perf_switches_match_their_module` fails at 6f5337409: streamfix and streamport registered their switches in perf only (same case as batch5's fe2d8e5c8).

## Conflicts and how resolved (contract question 1: none changes console-visible ordering)
- perf.rs `ALL` + the default-0 asserts (all three merges): kept every entry of both sides, lengths 51 -> 54 -> 57 -> 58. Registry only.
- modmenu.rs `SWITCHES` (drain): kept flight_capture etc. and present_drain, 71 -> 72 (then 78 with the uncommitted lines above). Registry only.
- dstorage.rs worker loop (streamport): HEAD `let Some(job) = lanes.start_in(realtime)` (streamfix RT workers) vs streamport `let Some(mut job) = lanes.start()` (needs `mut` for `job.file.take()`, file hold). Resolved `let Some(mut job) = lanes.start_in(realtime)`. Only the binding changed; which job a worker takes, and `lanes.finish` under the scheduler lock (completion order), are exactly streamfix's; the file drop before re-lock is streamport's own code. No ordering change from the resolution.
- Auto-merged without conflict: host.rs (drain's present path + `drain::line` inside `late_line` beside flight/stream code), lib.rs, watch.rs, xmem.rs, descriptor/host.rs. The drain + flight_capture + stream-fix combination is covered only by the targeted tests below, not by a game run.

## Tests (own target build-max-batch6\target, BUILD-HOLD around each cargo, start /low, --features diagnostics as batch5's tests; logs build-max-batch6\test6-*.log)
- victory-gpu --lib, --test-threads=1, filters perf:: host::modmenu stream_trace:: host::drain::tests queue::behind::tests host::flight:: host::late_tests host::relay_tests shadow::hash_pool_tests descriptor::host::tests:: watch::mapping_tests texture:: torn:: card_tests:: land_tests:: fence:: (timing/lock tests skipped here): **184 passed, 0 failed, 4 ignored** (incl. perf_switches_match_their_module and the_registry_names_every_switch_once_with_its_old_behaviour_first).
- Each alone with --exact: fence a_narrow x3 + a_wide_fence_wait_settles_first; behind a_held_present_lets_the_next_frame_through_after_a_while, the_title_goes_on_and_is_told_in_order, with_the_drain_the_line_and_the_landings_never_stand_for_each_other; watch a_change_waiting_for_a_reader_is_seen_with_map_first, reads_in_place_and_remappings_wait_for_each_other: **9/9 ok** (once each).
- victory-hle --lib dstorage::tests xmem::tests, --test-threads=1: **65 passed, 0 failed, 2 ignored**.
- Not run: full victory-gpu / victory-shader suites.

## Exe (LEAN)
cargo build --locked --release -p victory (no --features diagnostics; as MAX-LEAN-1), 40.7 s, 41 victory-gpu warnings (dead code), no errors. Version string `6f5337409` `exp/max-batch6`, no ", diagnostics" (tree also had the uncommitted menu lines). 13,331,456 bytes.
sha256 **bdcab43b5dabf171b2ece95f3b8a2954960ea963d0beb4ba59f9be7641789492**. Staged as victory-batch6.exe/.pdb in W\play-coolfox\ and W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\.
Note: a lean exe has its own shader cache keys (MAX-LEAN-1): its first launch translates shaders cold even in the warm cache-max-batch5.

## Launchers (both play-coolfox folders, from Play-max-batch5.cmd, CRLF/ASCII/no tabs; cache W\bvh-runs\cache-max-batch5; EXE=victory-batch6.exe, run directly like batch5 (no per-run copy))
All set after the VICTORY_ wipe (line 10), block just before `set "EXE=` (grep-verified in all 4 files):
- Play-max-batch6.cmd (RUN tag max-batch6, sha256 d4ec9545...): batch5 (a) + NEUTRAL_UNMAKE=1, PRESENT_DRAIN=0, MAP_FIRST=1, STREAM_FIRST=1, SHOW_NEW_ONLY=1, SHOW_AFTER=1 (also above), DSTORAGE_PRIORITY=below (also above), DSTORAGE_RT_WORKERS=3, DSTORAGE_OVERWRITE=1, DSTORAGE_FILE_HOLD=1, HASH_SLICES=1, STREAM_TRACE=1, DSTORAGE_LOG=%RUN%\dstorage.log.
- Play-max-batch6-flight.cmd (RUN tag max-batch6-flight, sha256 00b471a0...): the same + LATE_WAIT_LISTS_UNLOCK=1, RELAY_COPY=1, FETCH_CHECK=1, FLIGHT_CAPTURE=0, FLIGHT_CAPTURE_MB=256.
- present_drain and flight_capture 0 at launch, flipped live (menu / set_switch).

## Left out
- The menu-registry commit (above): in the exe, not on the branch.
- No sweep0 variant for batch6 (not asked).
