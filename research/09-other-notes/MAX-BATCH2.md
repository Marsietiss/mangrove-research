# MAX-BATCH2: map_decouple 0-3 + entry burst + neutral unmake, built

Written 2026-11-30 about 00:45 by the MAX batch2 agent. No game run, not pushed.

## Commits
Branch `exp/max-batch2` in `build-max-freeze`, from `exp/max-freeze` 3b20f0cdd. All three merges clean (no conflicts, none skipped):
- `edf82b380` merge exp/max-level3 (a65226be0, map_decouple=3)
- `78f2c9f6f` merge exp/max-entry (0ca85f023, VICTORY_ENTRY_BURST 0/1/2)
- `e92e81464` merge exp/max-green (383c11423, VICTORY_NEUTRAL_UNMAKE=1)
Author Marsietiss (noreply). Tree clean.

## Tests (targeted, no game; filter: xmem watch stacks perf shader_cache urgent neutral title_stock entry_burst entry_window decouple)
- gpu 108 passed, hle 25 passed (1 ignored), loader 2 passed.
- First run had 1 failure, `watch::tests::what_the_kernel_writes_through_is_not_guarded_for_another_view` (watch test isolation flake, the type MAX-LEVEL3-1 describes); it passed alone and on the full rerun.
- Full victory-gpu / victory-shader suites not run.

## Build
`cargo build --locked --release -p victory --features diagnostics`, low priority, under BUILD-HOLD, 1m05s. Note: it built into `build-max-freeze\target` (own target dir), not the shared one.
- `play-coolfox\mangrove-max-batch2.exe` sha256 `32C3F6F3AB1D0BBE291718719E973178DA5ABA9BEEFECA566F20331C4BD11FEE`
- `play-coolfox\mangrove-max-batch2.pdb` sha256 `926DA90BF82F1BB25A4AF5CEFB9F94D0F067BDC27AA2D68B47EAE26C85E30D7B`
- Strings in exe: VICTORY_ENTRY_BURST, VICTORY_NEUTRAL_UNMAKE, `map decouple=`, `entry burst`.

## Staged
In `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`: exe as victory.exe, pdb as victory.pdb (previous ones renamed `.prev-batch1`), the 4 launchers copied. Byte check on all 4: 0 lone LF, 0 tabs, ASCII.

## Launchers (byte copies of Play-max-batch1.cmd; all keep PREWARM_COUNT=3584, HOLDER_STALLS=5, WAVE_WHY; VICTORY_MAP_DECOUPLE unset = live A/B 0-3)
All add VICTORY_ENTRY_BURST=2 and VICTORY_NEUTRAL_UNMAKE=1.
| File | LDS lines | Cache dir | Answers |
|---|---|---|---|
| Play-max-batch2-cold.cmd | none (release shaders) | new empty `bvh-runs\cache-batch2-cold-%TS%` | cold-cache entry with burst fix: stock kept, pacing max at entry, pipelines made cold; are the far palm crowns no longer green |
| Play-max-batch2-ldsA.cmd | LOOP_ATOMICS=1 only | cache-0.3.0 | does the atomics fence alone fix the cloud ray-tile sort |
| Play-max-batch2-ldsB.cmd | BOUNDS=1 only | cache-0.3.0 | does the LDS bounds alone fix it |
| Play-max-batch2.cmd | both | cache-0.3.0 | the full batch: batch1 + entry burst + neutral unmake |

## What judges a run
- Entry: grep `entry burst` and `title prewarm finished` in victory.log; "ran out" at or after world-entry frame; `frame pacing max_ms` at entry well under 3,268; no `stall 1`.
- Freeze: live A/B `set_switch map_decouple 0 / 2 / 3 / 0` (about 3 min each); `map decouple=` line at level 3 shows faults opened outside the lock, waits for an opening, protection changes over 50 ms.
- Green trees: far palm crowns no longer green with NEUTRAL_UNMAKE=1.
