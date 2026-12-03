# Sweep First without a submission wait, 2026-12-01

The eight-thread mode 1 run 195340 hit 250.76 ms and gave up on two claims at world entry. Mode 2 takes ready sweep passes in existing order. If an applicable pass is still pending, it leaves the whole set for a later consumer and counts the deferral. It keeps the original close-time wait and does not guarantee that the first consumer always gets the refresh.

The new build is in `build-codex-tree-sweep-ready`. The launch preset uses `VICTORY_SWEEP_FIRST=2`, `VICTORY_SECTION_MB=2`, and eight translation threads. Mode 1 retains the prior behavior. The release executable at `rel045-dev2-check/tree-sweep-ready/play-coolfox/victory.exe` passed `--version` with SHA-256 `07d085a54c4f8898f6dd6626437d97bf0358608fa4f32c3ffc3b5771797bac3c`.

`cargo build --locked --release -p victory -j 8` succeeded. `cargo test --locked -p victory-gpu --lib host::sweepfirst -- --test-threads=1` passed 24, failed 0, ignored 0, with no reported skips. Tests cover ready work behind a pending older pass and ignoring unrelated, future, or aged pending work. Both commands ran through the workspace lock. Codex (GPT-6, exact variant unavailable) implemented and verified the change.

Ready-only counter run `20261201-200133-mangrove-series-s-play` started from a fresh copy of the same save. The recorder and the documented 50 ms, give-up, and carrier-order stop conditions were active. The initial counter lines were from the menus.
