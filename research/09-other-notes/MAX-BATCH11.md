# MAX-BATCH11: the second combined build (batch 10 + buryaside + unifiedback + abharness, one exe)

**Kit:** GDKX 10.0.26100.9661 (`[kit-dir]`), read only through the three branches' notes; no kit text copied. This is an integration: no new title-visible behaviour of its own. Contract question: does every merged change stay on the old path at launch? Answer: yes for the seven new live switches (registry test and each branch's default-path tests, below) and for the launch-only variables (unset = off). `unified_back 1` is **not** the console's contract (MAX-UNIFIEDBACK-1.md section 1): it is in the exe as an opt-in and is 0 at launch. What runs without a switch is listed under "Not behind a switch".

No game launched, nothing pushed. 2026-11-30, 16:15 PC clock.

## What it is

- Branch **`exp/max-batch11`**, tip **`bd6e9a9fc`**, worktree `W\build-max-batch11` (clean; `target\` deleted), from `exp/max-batch10` d6903655a.
- Exe (LEAN, `cargo build --locked --release -j 8 -p victory`, built from the clean tree at the tip): `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\victory-batch11.exe`
  SHA256 `22D83DB3409589512F2B8356127BB36E9AF477E5AF93E5FB84A574248632C900`; `victory-batch11.pdb` SHA256 `8E2BF3F060DB9BAF5832835EE49D409B70444885A4F1E09C46F11F3B59575D3E`.
- Launcher `Play-max-batch11.cmd` beside it (329 lines, LF kept), made from `Play-max-abharness.cmd`. See "Launcher".
- Experiment file `W\tools-ab\exp-batch11-unified.json` (dry run clean). See "Experiments".
- Switch lists after the merges: `perf::ALL` **86**, mod menu `SWITCHES` **106** (batch 10: 79 / 99).

History on top of `exp/max-batch10` d6903655a (three merges, each with `cargo check` after it):

| commit | what | conflicts |
|---|---|---|
| 2c9e1c684 | merge `exp/max-buryaside` 408e15542 | `perf.rs` (switch definitions, `ALL` length and entries, registry asserts), `modmenu.rs` (`SWITCHES` length and entries): both sides kept, lengths 81 / 101 |
| 065b69635 | merge `exp/max-unifiedback` ea45e24e8 | the same places: both kept, 86 / 106. One hunk ended inside batch 10's `PREP_SPLIT` definition, whose closing line was shared with the other side; closed by hand before the unified switches begin |
| bd6e9a9fc | merge `exp/max-abharness` 3c0d1eefe | none (no live switch; `host.rs`, `modmenu.rs`, `lib.rs` merged by git) |

No branch was dropped. The frame-line list in `host.rs` merged without a conflict (burial's line after the late line, memclass's after wc_no_back's).

## Switches in the batch

All seven new switches are live (`set_switch`); every line below is at info and the launcher logs its target.

| branch | sha | switch (env) | values (first = at launch) | kind | frame line / counter that shows its effect |
|---|---|---|---|---|---|
| exp/max-buryaside | 408e15542 | `bury_aside` (`VICTORY_BURY_ASIDE`) | 0, 1, 2, alt | live | `retired objects per frame (bury_aside=..)`: `burying on the calling threads X ms where flights land` (0 against 1), `that thread was D behind at a bury, M at most` (bound 64), `by the caller in place ... (K times since the last line)`. Printed because the launcher gives the variable. Beside it: the land line's `the rest`, the relay line's `landing in all` |
| exp/max-buryaside | 408e15542 | `sweep_aside` (`VICTORY_SWEEP_ASIDE`) | 0, 1, alt | live | `sweeps since the last line (sweep_aside=..)`: `X ms each on the submitting thread, the longest Y ms`, its three longest steps, `spares trimmed: ... A of them listed with the retired objects`. Works at 0 |
| exp/max-unifiedback | ea45e24e8 | `unified_back` (`VICTORY_UNIFIED_BACK`) | 0, 1, ro, alt | live, **opt-in, not the contract** | `unified memory per frame (unified_back=.., ...; indirect mesh largest group count N)`: `left on the card [by class]`, `N of M declared ranges left whole`; the frame line's `copying back` ms and MB. The line is absent while the switch is 0 and nothing was counted; at 0 read the count on the host's `indirect mesh dispatches: the largest group count asked for` line |
| exp/max-unifiedback | ea45e24e8 | `unified_keep_stores` (`VICTORY_UNIFIED_KEEP_STORES`) | 0, 1, alt | live, only looked at while `unified_back` is not 0 | same line: header `unified_keep_stores=`, tail `R runs, K KB sent whole to card copies with writes left` (the cost of 0), `runs the title changed in card copies with writes left` (at 1), and the indirect count (1 = the control that breaks: 14,786 in run 154708) |
| exp/max-unifiedback | ea45e24e8 | `unified_noncoherent` (`VICTORY_UNIFIED_NONCOHERENT`) | 0, 1, alt | live, only under `unified_back 1` | same line: `left on the card [... noncoherent ...]` goes to 0 at 1; `copying back` rises by its share |
| exp/max-unifiedback | 8e609265c | `wc_pieces` (`VICTORY_WC_PIECES`) | **2**, 1, 0 | live, only under `unified_back 1` | same line: header `wc_pieces=`, `left on the card [wc ...]` |
| exp/max-unifiedback | 8e609265c | `unified_alias` (`VICTORY_UNIFIED_ALIAS`) | **1**, 0, 2 | live, only while `unified_back` is not 0 | same line: `copied back as another copy holds them X MB` |
| exp/max-abharness | 3c0d1eefe | `VICTORY_START_SPOT`, `_CLOCK`, `_ONFOOT`, `_CAMERA`, `_SKIP_CUTSCENE` (+ `_TRIES`, `_SETTLE_MS`, `_TIMEOUT_S`, `_MIN_DRAWS`, `_RADIUS`, `_MENU_S`) | unset = off | **launch-only** | log `start state reached in N ms (...)` / `start state NOT reached ...`; get_stats `start_state`, `start_ms`, `start_tries`, `seat`, `paused`, `camera`, `camera_gap_m` |
| exp/max-abharness | 3c0d1eefe | `VICTORY_CUTSCENE_WATCH` (on with any start state) | unset = off | launch-only | log `cutscene playing (...)` / `cutscene over (ms, skipped)`; get_stats `cutscene`, `cutscenes_seen`, `cutscene_skips`, `cutscene_skip_asks` |
| exp/max-abharness | 3c0d1eefe | `VICTORY_CAMERA_KEEP` (`LShift:8` with `VICTORY_START_CAMERA=gameplay`; `off`) | unset = off without a start camera | launch-only | get_stats `camera_keepalive_presses`, `camera_hand_backs` |
| exp/max-abharness | 3c0d1eefe | `VICTORY_WINDOW` | unset / `visible`, `background`, `background:cloak`, `background:offscreen` | launch-only | log `window mode background: presents not occluded | OCCLUDED (...)` after 600 presents; get_stats `window_mode`, `presents`, `presents_occluded` |
| exp/max-abharness | 3c0d1eefe | (no variable) picture fields | always | stats only | get_stats `render_size`, `upscaled_size`, `swap_chain_size`, `render_scale`, `console`, `dlss_mode`, `framegen_shown_per_frame`, `framegen_asked` |

Batch 10's five (`port_guard`, `cheap_prep`, `written_epochs`, `prep_split`, `stretch_route`) are unchanged: MAX-BATCH10.md has their table and lines.

`wc_pieces` and `unified_alias` have no 0 that means "old path": they are not looked at while `unified_back` is 0, and their first choices (2 and 1) are the measured set. The registry test asserts exactly that.

### Not behind a switch (always on in this exe)

- **unifiedback:** the memory-class record. Every successful `XMemVirtualAlloc`, release and decommit is noted (`memclass`), in lean builds too; nothing reads it while `unified_back` is 0 (`unified_pieces` returns after one atomic load). One store of the indirect count per frame line.
- **buryaside:** at 0, one relaxed load of the switch per bury. Because the launcher gives the variables (so that the lines print), each bury also reads the clock twice and adds a few counters, and the once-a-second sweep is timed in twelve steps. At 0 the pool's trim hands its empty blocks to its caller, which drops them at once on the same thread.
- **abharness:** every Present result is counted; the swap chain and upscale sizes are stored for get_stats; one check per title tick whether the cutscene watch is on; local address lines that do not match the running image are kept and logged as warnings (the `mod menu: local gameplay bindings` line gains `mismatched=`). In `background` mode only: no raw mouse, no controller, audio muted.
- From batch 10, as before: c136650bb (throttle line's writer flights by kind) and d6903655a (written_epochs' lean line).

## Launcher (`Play-max-batch11.cmd`)

Made from `Play-max-abharness.cmd` (which is batch 9d's plus the start-state block); LF endings kept; ASCII only.

- Run tag `max-batch11`, `EXE=victory-batch11.exe`.
- Unchanged from batch 10: `THROTTLE_PROBE=0`, `OWN_CPUS=auto`, `FRAMEGEN=0`, `GUARD_OUTSIDE=1`, `MAP_DECOUPLE=3`, `ALIAS_PROTECT_UNLOCKED=1`; also cap 32 with the unlock, `TABLE_SAME=0`, `WC_NO_BACK=0`, as in 9d.
- Batch 10's block, copied from `Play-max-batch10.cmd`: `PORT_GUARD=0`, `CHEAP_PREP=0`, `WRITTEN_EPOCHS=0`, `PREP_SPLIT=0`, `STRETCH_ROUTE=0`.
- Batch 11: `BURY_ASIDE=0`, `SWEEP_ASIDE=0` (given, so both lines print from the start), `UNIFIED_BACK=0`, `UNIFIED_KEEP_STORES=0`, `UNIFIED_NONCOHERENT=0`, `WC_PIECES=2`, `UNIFIED_ALIAS=1` (their first choices, given so that env.txt shows them).
- Kept from `Play-max-unifiedback.cmd`, the config of the 15:47 retest: `VICTORY_UNIFIED_READ_BLOCKS=%~dp0unified-read-blocks.txt` (the file is already in the folder; it only acts under `unified_back 1`) and the log target `victory_gpu::memclass=info`.
- **No `VICTORY_START_*` line is set.** The five lines of the abharness launcher are replaced by one rem line; the runner writes them per experiment in front of the EXE line. The start state's log targets stay.
- A run by hand with this launcher therefore starts exactly as a batch 10 run does.

## Experiments (`W\tools-ab\`)

**`exp-batch11-unified.json`**: exe `victory-batch11.exe`, launcher `Play-max-batch11.cmd`, branch `exp/max-batch11`; spot = the shop front `-2029.14,-5326.99,5.98` heading 0, clock 12, on foot, gameplay camera, cutscene skip 1; `launch {VICTORY_FRAMEGEN: 0}`; phases A `{late_wait_lists 256, table_same 1, unified_back 0}` / B `{late_wait_lists 256, table_same 1, unified_back 1, unified_keep_stores 0}`, 25 s each, repeat 4 (ABAB x4), warm-up 20 s, discard 5 s, teleport back and W 500 ms before each phase (the template's way), record off. About 4.7 min after the start state. `ab.py --dry-run` on it: no refusal, exe sha as above, exactly one EXE line.

- Cap 256 and `table_same 1` are **phase switches**, in both phases, not launch lines: the baseline practice is cap 32 at launch and 256 live, and the 15:47 retest ran that way. So the 20 s warm-up runs at cap 32 / `table_same 0`, and A#1 is the phase in which the cap changes: read A#1 with care, or drop it. To have them from the first frame instead, move them into `launch` as `VICTORY_LATE_WAIT_LISTS` and `VICTORY_TABLE_SAME`.
- Judged history: `unified_back 1` with the first build's guard (now `unified_keep_stores 1`) = rejected, picture breaks (run 144357). `1` with `unified_keep_stores 0` = clean by the indirect count and by the user's eye at the shop front, cap 256 (run 154708, exe 0a3763f2). This experiment is the speed ABAB of that second config on the batch exe. PROJECT.md's "Now" block still carries only the first verdict.

**`exp-batch11-route.json`: not written.** ab.py's format takes one `spot` per experiment file; a phase has no spot of its own, and `teleport_each_phase` returns to that one spot. Two ways to cover heavy `-2058.0,-5257.83,5.99`, shop front and street `-2111.68,-5490.27,5.36` today: three launches of the unified file with `spot` changed, or one open session and three MCP `run_phases` calls, which take a `spot` each (MAX-ABHARNESS-1.md 2f). A per-phase spot in ab.py would be a small change to `phase()`; not done here.

## Judge order for MAX (one launch, live flips, one at a time)

Shop front first (the ab.py file), then the heavy spot; cap 256, `table_same 1`, frame generation off. Skip the first line after each flip.

0. **All off.** Every batch 10 and batch 11 switch at 0, as launched. Note frame ms, `preparing`, `copying back`, us/draw; the sweep line's `ms each` and `the longest`; the burying line's `where flights land` ms; the host's indirect largest group count (about 425 or less here).
1. **`unified_back` 0 / 1 with `unified_keep_stores 0`**: `exp-batch11-unified.json`. Keep as an opt-in if frame ms falls clearly (run 154708 saw about 34-36 -> 28 ms), the indirect count stays at its 0 level in every B phase, and the picture is clean. Then the other spots, since one spot is all that has been judged. Optional after it: `unified_noncoherent 1` to see how much of the gain non-coherent memory is.
2. **`sweep_aside`, then `bury_aside`.** Read the sweep line at 0 for 30 s first: if the longest sweep stays under about 3 ms and nothing is trimmed, there is no hitch to remove and `sweep_aside` stays 0. Otherwise `bury_aside 1`, then `sweep_aside 0/1/0/1` at 30 s. `bury_aside 0/1/0/1` at 30 s: keep 1 if the relay's burying falls by 0.2 ms or more with 0 in-place buries and `at most` far below 64. The prize is at most about 0.8 ms; do it in this run's tail.
3. **Batch 10 again, on a quiet machine:** `port_guard`, `cheap_prep`, `written_epochs`, in MAX-BATCH10.md's order and with its rules (port_guard's prizes are read in phase 0 only). The 15:13 ABAB had cargo running inside it (15:17-15:21, MAX-BURYASIDE-1.md's last section), so its neutral verdict is disturbed.

Never flip two together; in particular not `cheap_prep` with `written_epochs` (batch 10's E1), and `unified_back` with nothing else: none of the batch 10 switches has run beside it.

## Stop at once on

- The indirect mesh largest group count climbing into the thousands under `unified_back 1`; sparkle, stale or missing geometry; anything that stays wrong after flipping back to 0.
- In-place buries that keep coming, or `at most` reaching 64 (`bury_aside`).
- Batch 10's list: `timed waits ran out` in the thousands, `refaulted` warnings growing, `title memory not written`, `waits for notes under way` ms growing.

## Known risks

- **unified_back 1:** not contract-safe; title reads of bytes left on the card are unprotected, and one spot has been judged. Flipping 1 back to 0 leaves the left bytes unlanded until shaders write them again, so the first seconds of an A phase after a B phase are not a pure 0 (the discard covers the 3 s the count took to fall in run 154708). `VirtualProtect` changes of the GPU bits are not recorded.
- **sweep_aside 1 with bury_aside 0:** the trimmed spares go to `victory-drops`, which has no bound. Judge it with `bury_aside 1`. Its hitch needs memory pressure; note the available MB with the result.
- **The merge itself:** `shadow.rs` now carries batch 10's cheap_prep / prep_split changes and the class rule in `gpu_writes`; git merged them without a conflict, and the shadow groups pass with batch 10's five on.
- **Start state:** it presses F out of a vehicle and writes the player's position and the clock; it runs only when a `VICTORY_START_*` line is given. `VICTORY_CAMERA_KEEP` (LShift every 8 s) is untested against the idle camera.

## Tests (5080 PC, no game, `--test-threads=1`, debug lib test exes, all through `tools\lock.py run`)

Logs: `W\build-max-batch11-check.log`, `-tests.log`, `-build.log`.

| set | env | result |
|---|---|---|
| registry, each `--exact` alone: `perf::tests::the_registry_names_every_switch_once_with_its_old_behaviour_first`, `host::modmenu::tests::perf_switches_match_their_module`, `perf::tests::bury_aside_is_registered_and_off_at_launch`, `perf::tests::sweep_aside_is_registered_and_off_at_launch` | default | 4/4 |
| buryaside groups: `host::burial` 9, `pool::` 14, `texture::` 8 (3 ignored), `retired_batch` 3, `relay_tests` 9, `late_tests` 22, `land::` 9 (1 ignored), `split_tests` 3 | default | all pass |
| unifiedback groups: `memclass::` 5, `shadow::` except `memo_tests` 86 (1 ignored; includes `unified_back_tests` 5), `perf::` 8, `host::modmenu` 48, `wcnoback::` 1, `texback::` 7 | default | all pass |
| lock sample, 22 tests, each `--exact` alone, 3 times (`shadow::land_tests` 13, `unified_back_tests` 5, `wc_no_back_tests` 2, the two `host::refresh_tests`) | default | 66/66 |
| `host::burial` 9 tests, each `--exact` alone, 5 times | default | 45/45 |
| batch 10's groups on the merged tree: `host::refresh_tests` 11 (3 ignored), `shadow::wide_tests` 6, `stretchroute::` 9, `epochs` 12, `watch::` 118, `host::send` 2, `host::written_spans_tests` 3 | default | all pass |
| `host::burial`, `pool::`, `texture::`, `land::`, `relay_tests`, `late_tests`, `retired_batch`, `shadow::land_tests`, `shadow::unified_back_tests`, `host::refresh_tests`, `shadow::wide_tests` | `bury_aside 1`, `sweep_aside 1` and batch 10's five on at launch | all pass |
| abharness: victory-core `start::` 25 + `window::` 1; victory-loader `teleport` 6; victory-hle `lifecycle` 12, `gameinput` 12, `mousehook` 4; victory-gpu `picture::` 1 | default | all pass |
| victory-hle `xmem` 27 (1 ignored): the file the class record hooks into | default | all pass |

156 test runs, 0 failed.

`cargo check -j 8 --locked -p victory` after each merge: rc 0 (42 warnings, as on batch 10). On the final tree `--features diagnostics`: rc 0 (20 warnings).

**Not run:** the full victory-gpu and victory-shader suites, `shadow::memo_tests` (about 154 s), the release test exe (batch 10's prep_split micro test and the burying tests' release rounds), the `--ignored` tests, any group with `unified_back` on at launch (it changes bytes by design; its own tests set it), `ab.py --self-test` and the MCP server's tests (tools, not changed here), the diagnostics exe, any game.

## Housekeeping

- `wt\MANIFEST.tsv`: refreshed with `tools\wt.py refresh`; row `build-max-batch11` set (owner MAX, active).
- Temp files of this integration: `W\batch11-tmp\` (conflict resolver, launcher maker, test plan and logs; the manifest as it was before the refresh).
- The exe sits only in the rig's `play-coolfox`; the old `W\play-coolfox` was not given a copy.
