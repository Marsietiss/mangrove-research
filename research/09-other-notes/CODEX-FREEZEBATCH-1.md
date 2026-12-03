# Freeze-batch local build, 2026-12-01

Claude's handoff selected this build to compare mapping stalls with 2 MiB sections and with the section size unset. The combined build was pending when Claude hit its usage limit. This build uses relay progress `d8e4833fd` with Title Raise 3 `5f8084bbc` and section-mapping revision `418779c4d`. The only merge conflict was in `CHANGES.md`, where both entries were kept. The combined sources are staged in `build-codex-freezebatch` on `codex/freezebatch`.

`cargo build --locked --release -p victory -j 8` succeeded through `tools/lock.py`. The staged `rel045-dev2-check/freezebatch/play-coolfox/victory.exe` matches the built executable and passed `--version`. SHA-256 `97ecb9c4e6b4bc2d7cbd623de68a5fbc40fc94c863f5e86d32357a9a3991cab6`.

The local launcher uses `my-settings.txt` by default. `section-control` selects `my-settings-control.txt`, with the section size unset. Both enable map timing, freeze-holder reporting, title raise level 2, and relay progress. Both retain the tester water fix and use card steps 2 and present drain 0. The launcher's settings parser loaded both arms with zero skipped settings in a command-line probe.

- `python -I tools/check.py build-codex-freezebatch --base 2f35691b6 --groups inplace,lock,smoke,menu` reported inplace 14 passed and 2 ignored, lock 127 passed, smoke 251 passed and 1 failed with 2 ignored, and menu 150 passed and 1 failed. The menu failure is the existing undeclared-switch test for the six exp2-line variables. Log `check-logs/20261201-192404-build-codex-freezebatch.log`.
- The XMem timing test failed again with parallel smoke tests and passed alone. The smoke group with `RUST_TEST_THREADS=1` finished with 339 passed, 0 failed, and 2 ignored. No tests reported a `SKIPPED` diagnostic. Logs `check-logs/20261201-192651-build-codex-freezebatch.log` and `check-logs/20261201-192708-build-codex-freezebatch.log`.

The paired gameplay comparison is pending. No game was launched. Build and verification by Codex (GPT-6, exact variant unavailable).
