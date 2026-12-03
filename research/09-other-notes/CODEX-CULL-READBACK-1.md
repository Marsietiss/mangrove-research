# Repaired cull readback playtest, 2026-12-01

Claude's local readback repair keys each recording by a stable ID that moves with the list. The patch also stamps the fence on the publish path and reports copies recorded, entries read, misses, and items waiting for a fence. The source worktree `build-cullrb` was retained. The repair was applied to the ready-only Sweep First and 2 MiB freeze-batch source in `build-codex-cull-readback`.

`cargo build --locked --release -p victory -j 8` and the executable's `--version` passed. `cargo test --locked -p victory-gpu --lib -- cullreadback:: cullcount:: --test-threads=1` passed 22, failed 0, ignored 0, with no reported skips. Both used the workspace lock. SHA-256 `58e8d70697789a0475d8bd500f7676539325640f2fd1d9d88fd5baaea022602d`. Build and verification by Codex (GPT-6, exact variant unavailable).

Run `20261201-201851-mangrove-series-s-play` is in `rel045-dev2-check/cull-readback-fixed/bvh-runs`. Fresh copy of the same free-roam save, copied cache, recorder on, `VICTORY_CULL_READBACK=1`, `VICTORY_CULL_COUNT=1`, `VICTORY_SUBMIT_SPLIT=0`, `VICTORY_SECTION_MB=2`, `VICTORY_SWEEP_FIRST=2`. Match the user's flicker time to the recording and cull log before interpreting source vs. clamped records. The prior Sweep First recording was marked keep.
