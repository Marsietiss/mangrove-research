# PROFILER-WIRE-1: hand-back note (Sonnet 5.5, 2026-12-06 ~21:22).

STATUS 21:28: step 1 COMMITTED and QUEUED: `max/profiler` ef480fc8f on the merge train (owner PROFILER-WIRE-1). Step 2 (harness enforcement) is DONE and LIVE.
Compiled: default `victory-core prof` test (1 pass), `victory-core --features tracy` prof test (1 pass), `victory-gpu --lib pixmark` (7 pass, incl. the must-fail
unbalanced case), `cargo check --profile tracy -p victory --features tracy` (clean, no warning in the new code). NOT built as a full exe: MAX builds the
default exe on the train; the -tracy exe is then `python -I tools\prof.py build` (checks the Tracy client is in it; the default exe must have none).
The harness files live in W\tools (W is not a git repo): nothing to commit there; they are already in force.

## What is where
- Worktree `W\build-profiler`, branch `max/profiler` (from integration 9c5ea1671), 20 files, committed as ef480fc8f: workspace deps + `[profile.tracy]` (Cargo.toml),
  `victory-core/src/prof.rs` (Tracy zones / frames / plots / thread names, no-op without the feature), `logging.rs` (layer), `victory-gpu` `timeline.rs`
  (+ `record.rs`) spans as zones, `queue.rs` frame mark at the title's present, `host.rs` plots + PIX list names + `HostList.pix`, `perf.rs` plots,
  `land.rs` / `draw.rs` / `heap_twin.rs` `lock wait:` zones, `pixmark.rs` (new), `cardzones.rs` PIX events.
- `W\tools\prof.py` (tracy, summarize, stacks, pix, wpr, build, verify-exe, status) + `test_prof.py`; `W\tools\README-profiling.md` (commands, elevation, cost, harness).
- Harness (live since 21:17, `locks\prof.json` enforce_from; older arms grandfathered): `tools\hydrate_prof.py` (new), hooks in `hydrate_ops.py`,
  `tools-ab\make_fast_arm.py` (`--profile tracy|pix|none --why`), `tools\ledger.py verdict --capture / --no-capture`, tests 4c.1-4c.16 in `test_hydrate_ops.py`.
  The live files accepted the edits: no install.py needed.
- MAX's `tools\stacksample.py` is called by `prof.py stacks` (no admin; index kind `stacks`, counted as a capture). NOT RUN against a game yet.

## Switches
| name | kind | default | note |
|---|---|---|---|
| cargo feature `tracy` | build | off | second exe `victory-integration-<c>-tracy.exe` via `prof.py build`; on demand, 127.0.0.1 only, no code / symbol upload |
| `tracy-system` | build | off | adds Tracy sampling / context switches; only works from an ELEVATED launch |
| `VICTORY_PIX_MARKERS` | launch | 0 | 1 = list + pass events; 2 = also per draw (heavy) |

## Labels
- MEASURED: default-features `prof::tests::off_by_default_means_empty` passes; `test_prof.py`, `test_hydrate_ops.py`, `test_session_start.py`, `test_harness_own.py` pass (as of 21:19); the live `--ops` prints the PROFILING line.
- CODE (compiled; behaviour not run in a game): everything under `cfg(feature = "tracy")`, `pixmark.rs` tests, the `HostList.pix` field.
- UNVERIFIED: `summarize` against a REAL Tracy capture (written from csvexport source; U_Lim whether column names match); PIX showing the legacy metadata-0
  names; PIX attach needing elevation; WPR never run (needs admin; command printed only); the cost with no viewer (estimate 0.01-0.1 ms a frame, GUESS);
  `prof.py stacks` / `stacksample.py` never run.
- Contract: host-only, nothing title-visible (zones and PIX events on host lists; no title call changes). SILENT rules: none touched.

## Next (MAX)
After the train: `python -I tools\prof.py build`, then `prof.py verify-exe <exe> --expect present` (tracy exe) and `--expect absent` (default exe).
First captures: `prof.py stacks` (needs only a running game) and `prof.py tracy <arm>` on the -prof arm.
