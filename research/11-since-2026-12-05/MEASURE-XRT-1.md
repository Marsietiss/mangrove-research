# MEASURE-XRT-1: Series X + host RT is the default of every profile, launcher and measured arm

Task agent: MEASURE-XRT-1 (Sonnet). Decision it implements, user 2026-12-06 17:52 (verbatim): "i think we make rt the new default,
and we measure on series x rt on from now on". Host-only tooling (Python + launcher profiles): no kit and no Exa needed or used
(no title-visible behaviour is touched; only which switches and which launcher argument the tools write). Graphify-notes was
looked at for the three terms first (identity gate / LAUNCHER_PINNED / make_fast_arm); the tool files themselves were the source.
No cargo, no game, nothing pushed, nothing under W\build-* or W\ext touched. No git branch / merge-train entry (not product files).

## What changed

| file | change |
|---|---|
| `tools\xrt_defaults.py` (new) | the one definition of the default: RT triple, user defaults, the host-RT activation, `apply_to_experiment()`, `check_experiment()`, CLI `check <file>...` |
| `tools\make_profiles.py` | REFERENCE / FAST / AUDIT default to console x + `VICTORY_HOST_RT=shadow`, `VICTORY_RT_SITES=host`, `VICTORY_HOST_RT_BARRIER_FIRST=1`, `VICTORY_DLSS_MODE=balanced`, `VICTORY_SECTION_MB=2`, `VICTORY_KEY_PROMPTS=keys`; `victory_gpu::hostrt=info` added to VICTORY_LOG; new required_activation `hostrt_shadow`. Flags `--console s`, `--no-rt` write TAGGED files (`-s`, `-nort`) and never replace the default ones. `VICTORY_DLSS_MODE` removed from `LAUNCHER_PINNED` (it pinned `quality`; it would have overridden `balanced` in effective_config). |
| `tools-ab\make_fast_arm.py` | now a function `build_arm()` + `main()`. Forces the defaults onto the arm whatever the base file says (a base made before the decision still gives a Series X + RT arm); `--console x|s`, `--no-rt`; a `KEY=VALUE` that changes a default key is recorded as `set:<KEY>`; refuses to write an arm that does not match its own `measure_mode` block. Pose: spot AND camera from the pose file (kept; a test pins it). |
| `tools\make_best.py` (new) | port of the scratch one-off; see launchers below |
| `tools\test_xrt_defaults.py` (new) | 20 tests (see below) |
| `tools\PROFILES.md` | one paragraph on the default |

Identity gate: NOT changed and not bypassed. The new block is written exactly like the existing ones (profile -> `identity()`, arm ->
copy of the FAST block). The gate checks `effective_config` against the process, so the six new switches are checked like every other
one; `VICTORY_HOST_RT` was `null` (must be unset) in the old blocks and is `shadow` now (`null` only with `--no-rt`). All three new
RT switch names and `VICTORY_KEY_PROMPTS` occur in the exe bytes (make_profiles problems 0). `ab.load()` (the harness's own normalize
+ `identity.check_block`) accepts the stack files and the arm; `identity_plan()` shows no WOULD FAIL.

## Regenerated (exe victory-integration-20db6b328.exe, sha256 678c19ad..., problems 0)

- default: `profile-{reference,fast,audit}.txt` + `.identity.json` (rig), `tools-ab\exp-stack-{reference,fast,audit}.json`, `notes\current\FAST-MANIFEST-1.generated.md`
- opt-out (`--console s --no-rt`): `profile-*-s-nort.txt` / `.identity.json`, `exp-stack-*-s-nort.json`, `FAST-MANIFEST-1.generated-s-nort.md`
- old versions of the rig profiles, launchers and stack files saved in the session scratchpad (`...\scratchpad\backup-before-xrt`).
- Older arms `exp-arm-*.json` (fastref etc.) are NOT rewritten: they carry no `measure_mode` block, so `xrt_defaults.py check` says FAIL "made before the 12-06 17:52 decision". Regenerate with make_fast_arm.py when needed.

## The reference arm: `tools-ab\exp-arm-xrtref.json`

FAST of integration 20db6b328, Series X (`launch_args` `x - - auto`, launcher `Play-mangrove.cmd`), RT on, DLSS balanced, SECTION_MB 2, KEY_PROMPTS keys,
pose-shop.json (helipad spot `-870.149, 64.04, 153` AND the pinned free camera), 2 phases x 60 s (`xrtref-1`, `xrtref-2`), identical switches in both
phases (an A/A pair: the second answers drift). Regenerate: `python -I tools-ab\make_fast_arm.py xrtref` (add `--seconds N --phases N` as needed).

**How the conductor starts it** (MAX only; I did not run it):

    tools\lock wait-idle --gate 20 --owner MAX                      (once per batch; release with the token at the end)
    python -I tools-ab\ab.py tools-ab\exp-arm-xrtref.json --dry-run        (first: plan, identity lines, no WOULD REFUSE / WOULD FAIL)
    python -I tools-ab\ab.py tools-ab\exp-arm-xrtref.json

(`--keep-open` if the run should stay up for a look; end the run with `play-coolfox\STOP-RUN` as soon as the question is answered.)

**Which log lines answer it** (run folder `...\bvh-runs\<stamp>-mangrove-series-x-play\`; the folder name itself says `series-x`):
1. `host ray tracing (shadow), over 120 frames: ...` lines whose head is NOT `NOT EXERCISED` and whose `N host builds and M host copies RECORDED` has N > 0 in the measured window. This is the gate's `hostrt_shadow` activation (min 1, `when both`): a window with 0 builds makes the run VOID, not "RT on". In the user's 17:36 run the first windows said NOT EXERCISED (0 asks), so a VOID here is a real answer about the helipad spot / timing, not a tool fault.
2. `host ray tracing (shadow): ready (tier 1.1, both decode passes made)` once, no `no buffer`, no device removal (HOST-RT-1.md sec. 5b read order).
3. The frame lines (`victory_gpu::frame` per-second lines: ms, draws, preparing, copy-back, gpu wait) = the ms/frame of Series X + RT on at the helipad. Numbers are comparable only with other helipad / Series X / RT arms, not with the old shop-front or Series S ledger.
4. 0 `ERROR` lines in victory.log; identity.json verdict PASS (config 94 switches matched, all activations seen).

## Launchers (rig `play-coolfox`, by `python -I tools\make_best.py`)

- `Play-best.cmd`: double-click = Series X + host RT (no argument -> `x` is put in front; first argument `s` or `x` is respected).
- `Play-best-rt.cmd`: still works, same behaviour (own profile file `profile-best-rt.txt`, identical content).
- `Play-best-s-nort.cmd`: the explicit opt-out: console `s`, profile `profile-best-s-nort.txt` (host RT unset, DLSS balanced etc.).
- `Play-best-base.cmd` regenerated from `Play-eye-int.cmd` (EXE line -> `victory-integration-20db6b328.exe`); profiles = regenerated FAST (+ F4 settings screen + intro skip).
- Run `make_profiles.py` (default and `--console s --no-rt`) before `make_best.py`; it refuses profile files made for another exe.

## Tests (`python -I tools\test_xrt_defaults.py`: 20 of 20 ok; `test_session_start.py`, `test_hydrate_ops.py`, `test_discord_report.py` still pass)

Must fail (violators): default-declared arm with Series S; RT switch missing from launch; HOST_RT unset in effective_config; DLSS quality; no
`hostrt_shadow` activation; log without `victory_gpu::hostrt=info`; arm with no `measure_mode`; opt-out declared but not in effect (console-s
with `x`, no-rt with RT on); a generator that forgets the console is refused by `build_arm`. Must pass: stale base forced to Series X + RT;
pose spot + camera from the file; `identity.check_block` accepts default and opt-out blocks; the activation regex reads 0 on the zero-build log
line and 258 on a builds line; Series S opt-out, RT-off opt-out, both, explicit `set:` of a default key, partial RT override, extra switches
carried unchanged; the generated files on disk.

## What I did not verify

- Nothing ran on the game. That the exe really runs Series X + host RT from these profiles is shown only by the user's own run 20261206-173655 (Play-best-rt.cmd x); the arm has not been launched.
- `identity_plan` was read through `ab.load` / `identity_plan` in Python, not through `ab.py --dry-run` (the harness hook refuses shell commands that look like a run; the conductor should do the dry run first).
- **I_Lim: the console mode is not observed by the identity gate** (a launcher argument, not an env switch). It is checked in the experiment file (`launch_args[0]` + `measure_mode`) and shows in the run folder name. A gate row that reads the run folder name or the exe's start line would close it; not done (the task said not to touch the gate).
- `VICTORY_RT_SITES` / `VICTORY_HOST_RT_BARRIER_FIRST`: config-only evidence (no counter of their own that the gate requires; U_Lim).
- The `hostrt_shadow` pattern was tested on the text of the zero-build log line from the user's run and on a constructed builds line, not on a live line with builds (none exists yet in the logs I looked at). If the real line prints another wording after "host builds and", the pattern needs a look.
- DLSS balanced: the arm sets it in launch and effective_config; whether the exe's `switches` line echoes `VICTORY_DLSS_MODE=balanced` was not checked (it echoed `quality` in earlier runs, which is why the pin was removed).
- With `merge_train.py run` the profiles are regenerated by `make_profiles.py` without flags, so they come out Series X + RT. `make_best.py` is not called by the train: run it by hand after the train (or add it).
