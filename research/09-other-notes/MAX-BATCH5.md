# MAX-BATCH5 (2026-11-30)

Worktree build-max-batch5, branch exp/max-batch5 from exp/max-batch4 9464a134c (author Marsietiss, neutral commits, not pushed, game never launched).

## Commits (merges, --no-ff)
- 81f9fc630 exp/max-gate3b (14c8c714b), 6e6ebc4e7 exp/max-dlss2 (0ca290e67), 08b3bfc91 exp/max-perf3500 (3 commits), 88308e282 exp/max-contract (373773e2c), e85969788 exp/max-flight (bbd79e3b4), ec993eabb exp/max-stream (bec82db5f).
- Conflicts, all trivial switch lists: modmenu.rs SWITCHES (dlss2 + perf3500, 68/69 -> 70) and perf.rs ALL / default-0 asserts (perf3500 + flight, 50/49 -> 51; kept all entries).
- fe2d8e5c8 (mine): exp/max-flight had registered flight_capture only in perf.rs, so the registry test host::modmenu::tests::perf_switches_match_their_module failed on the merge ("flight_capture" not in SWITCHES). Added the Switch line (ON_OFF_ALT) and SWITCHES 71, so flight_capture is flippable live from the menu / control port.

## Tests (own target build-max-batch5\target, BUILD-HOLD around each cargo, start /low; logs in build-max-batch5\test-*.log)
- victory-gpu --lib --features diagnostics, filters pipeline:: perf:: modmenu streamline watch::parts_tests cores::tests flight:: torn:: relay_tests:: card_tests:: land_tests:: warp_card_compare warp_batched_card warp_wide_card launch_parameters the_packet_switch pipelines_keep_their_shaders every_inline_command_falls_back stream_trace: first run 223 passed / 1 failed (the flight_capture registry test above); after fe2d8e5c8: **224 passed, 0 failed**, 1 ignored (hash_costs).
- fence timing tests, each alone with --exact: a_wide_fence_wait_settles_first, a_narrow_fence_wait_waits_for_its_value_alone, a_narrow_fence_wait_settles_once_it_has_stood, a_narrow_fence_wait_is_met_by_an_earlier_value_in_order: all ok.
- victory-hle --lib fidelityfx: 5 passed, 0 failed.
- Not run: full victory-gpu / victory-shader suites.

## Exe
cargo build --locked --release -p victory --features diagnostics (55 s): W\play-coolfox\mangrove-max-batch5.exe (+pdb), sha256 3fabd2b85da7edb3ed4dd14d482c68b03cd39d1d19aa28eaa41e8d4b3a004a87. Staged as victory-batch5.exe/.pdb in W\play-coolfox\ and W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\.

## Launchers (copies of Play-max-batch4b-dlss.cmd, CRLF/ASCII/no tabs, both play-coolfox folders; RUN tag max-batch5; cache W\bvh-runs\cache-max-batch5, launch 1 cold, later warm)
- Play-max-batch5.cmd (a): DLSS on, VICTORY_FRAMEGEN unset (default on if supported), GATE_ALWAYS=3, SAMPLER_FIRST=1, + VICTORY_PIPELINE_PACKET=1 (passenger) + VICTORY_STREAM_TRACE=1 (log only). wrote_parts / fence_narrow / flight_capture unset (live A/B).
- Play-max-batch5-sweep0.cmd (b): (a) + VICTORY_TEXTURE_SWEEP=0. Code check: resource.rs let_go_idle() (called before a submission by the submitting thread) is the sweep that lets idle host texture copies go (mapped idle 4 frames, unmapped 30 s/60 frames, replaced copies with fewer levels); 0 returns at its top, so no host texture copy is ever let go (they stay until the title frees them; the UNMAPPED list stays capped at 4096). Expect more RAM/VRAM host-copy memory held, fewer re-makes and re-uploads (the [trustno1 #3512](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/3512) class: hitches from re-making dropped copies).
- Play-max-batch5-flight.cmd (c): (a) + VICTORY_LATE_WAIT_LISTS_UNLOCK=1 + VICTORY_RELAY_COPY=1 (already in the base); late_wait_lists 32->64 and flight_capture 0/1 flipped live.

## Judge
1. (a) cold launch: 'load hold:' at world entry with 0 hole draws dropped (cap hit: no), no staircase / missing heads in the first minute.
2. Frame generation default line at launch ('on by default' or 'off for this launch: why') and the 'DLSS per second: rendered / generated / shown' line; user eye on artifacts / HUD. dlss_mode live changes (auto/off/quality/balanced/performance/ultra_performance; scene stays 1280x720, ms should stay flat).
3. Heavy spot (walk sampler): live A/B of wrote_parts 0/1 x3 cycles, then fence_narrow 0/1 (judge fence by counter; wait is <=0.3 ms/frame here, MAX-PERF3500-1 s4). STREAM_TRACE counters are log-only.
4. (c) flight: cap 64 + flight_capture A32/0 B64/0 C64/1 D64/0 E64/1 F32/0, 40 s each (MAX-FLIGHT-1): pass = C/E clean by eye, 'not what their flight ended with' <=0.1, overflow 0, C/E >=4 ms under A/F at matched draws.
5. (b) sweep0 launch: frames over 150 ms per minute vs (a).
