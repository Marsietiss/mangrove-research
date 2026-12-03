# MAX-BATCH4: sampler + gate3 + DLSS merged and built (no game run, not pushed)

Written 2026-11-30 02:55 PC clock by the max batch4 merge agent.

## Commits
Worktree `W\build-max-batch4`, branch `exp/max-batch4` from `exp/max-batch3` 80ec5c981. All merges clean, no conflicts (perf.rs / modmenu.rs switch lists merged by git).
- merge exp/max-sampler (1dc0374fa)
- merge exp/max-gate3 (a03641cf8)
- merge exp/max-dlss (6 commits, tip 9409af90e)
- **9464a134c** extra fix: the DLSS `upscale_fallback.rs` made a root signature directly, which the sampler test `every_root_signature_goes_through_the_list` rejects; now routed through `crate::pipeline::create_root_signature`.
Author Marsietiss (noreply). Head = 9464a134c.

## Tests (own target dir W\build-max-batch4\target, BUILD-HOLD around each cargo)
`cargo test --locked -p victory-gpu --lib -- samplers pipeline:: perf:: modmenu::tests::perf_switches streamline`: before the fix 106 passed / 1 failed (the root-signature test above); after: all pass. `pipeline::tests::a_container_let_go_keeps_what_was_asked_of_it` failed once in a parallel run, passes `--exact` alone and on the rerun (timing flake).

## Exe
`cargo build --locked --release -p victory --features diagnostics` (52 s).
sha256 **6e2b64dc71a15fd4683d1aaabb9a740d07e832fced4a3233609bcc01e568e0dd**
- `W\play-coolfox\mangrove-max-batch4.exe` (+ .pdb); also `W\play-coolfox\victory-batch4.exe` so the launchers work there
- `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\victory-batch4.exe` (+ .pdb)
victory.exe and victory-sampler.exe untouched.

## Launchers (both play-coolfox folders, identical; CRLF, ASCII, 0 lone LF, 0 tabs)
Byte copies of Play-max-sampler.cmd with: RUN tag `max-batch4`, EXE `victory-batch4.exe`, `VICTORY_GATE_ALWAYS=3`, `VICTORY_SAMPLER_FIRST=1`, `VICTORY_CACHE_DIR=%W%\bvh-runs\cache-max-batch4` (fixed), `VICTORY_TEXTURE_KEEP=1` removed.
- `Play-max-batch4.cmd`: (a).
- `Play-max-batch4-dlss.cmd`: (a) + VICTORY_DLSS=1, VICTORY_DLSS_MODE=quality, VICTORY_STREAMLINE_PRESENT=1, VICTORY_STREAMLINE_DIR, sl.interposer.dll check, log targets streamline + fidelityfx; VICTORY_RENDERER_TEMPORAL removed. Same cache dir as (a).
Note: cache-max-batch4 does not exist yet: launch 1 may print the early "list of samplers was not written" warning (seen in the sampler run); the list was still saved then.

## Judge
- (a) launch 1, cold: a `load hold:` line at entry with `cap hit: no` and 0 hole draws dropped; no staircase / missing heads in the first minute.
- (a) launch 2, warm (same cache): `host pipeline library loaded`, GOOD at the boat scene.
- (b) (after (a) has made the cache, same folder): `upscalings by DLSS` > 0 and 0 failed in the `DLSS per frame` line; user judges sharpness and leaves. Stop at once if failed stays above 0 for more than 10 s.
