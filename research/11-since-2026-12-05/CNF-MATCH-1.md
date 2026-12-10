# CNF-MATCH-1: run kit for one matched pair, CNF (larp f209756) vs ours, RT on, FG off

PRIVATE (no push, no posting). Written 2026-12-05 by CNF-MATCH-1 (Sonnet), resumed after an account-limit stop.
Nothing was launched or built for this note; every "UNTESTED" below is untested in a game.

## 0. Verdict in five lines

- Run it with the bench runner (section 4): `python -I tools\bench\bench.py tools-ab\bench-cnf-match.json`, ONE UAC prompt for the whole session. Blocker on 12-06 01:05: **C: free 11 GB** (the spec's gate is 20.5; both launchers refuse below 20). The runner is tested with fakes only; no real session yet.
- Matched: title build, save, console mode (Series S), output 1920x1080, internal 1280x720 (DLSS quality 0.667), DLSS DLL 310.9.16 and preset M, FG off, Reflex off, 60 fps cap, RT on, warm-up 120 s, window 240 s, the external keep-alive, the external meter.
- NOT matched (I_Lim each, section 8): the RT implementation itself (that is the question), the scene pin (CNF has no teleport or clock write: both sides use the post-skip standstill from the same save, checked by draws and a still), our 32 lists + copy-back under RT (the exe forces them) vs the ~30 ms COPY baseline (which is RT off).
- RT OFF on CNF is NOT cheap: f209756 has no switch; host RT is on whenever the card has DXR tier 1.1 (`crates/larp-gpu/src/rt.rs:232-238`). I_Lim (a one-line env gate in rt.rs would do it; not ours to patch for a matched pair). So no RT-off pair; ours RT off = REF-PERF, already measured (27.8 ms @ 3312, run 194807).
- Session: 1 CNF warm-up launch (not measured) + 4 measured launches ABBA (ours, CNF, CNF, ours); about 112 min if every wait runs to its timeout (dry run), less when launches are ready sooner.

## 1. CNF: launch, config, logs (ref\cnf-20261205 @ f209756)

| what | where | value for the kit |
|---|---|---|
| command | `apps/larp/src/main.rs:110-133` (`run`): `--execute`, `--console` (default **Series X**, main.rs:117; clap value `series-s` from the enum at main.rs:164-167), `--stream-budget`, `--card-budget` | `larp run "<title>\game_scarlett_master.exe" --execute --console series-s` |
| title found by | the exe path given; manifest `MicrosoftGame.config` beside it (`apps/larp/src/run.rs`, `Title::from_manifest`) | `[game folder]\game_scarlett_master.exe` |
| build check | `crates/larp-game/src/lib.rs:24-31` KNOWN_BUILDS blake3 `b99f876b...e93` "Xbox Series master" | our title prints the same hash (`build unknown (b99f876b...)` in our run 194807): CNF should print `build Xbox Series master (b99f876b...)` |
| folders | `crates/larp-core/src/config.rs:26-29`: `LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_GAME_DIR`; default `%LOCALAPPDATA%\larp\cache|data` | set to `W\cnf-rig\cache` and `W\cnf-rig\data` (nothing in %LOCALAPPDATA%\larp) |
| settings file | `crates/larp-hle/src/runtime.rs:117`: `<data>\<titleid>\settings.ini`; keys `crates/larp-game/src/settings.rs:213-486` | `W\cnf-rig\data\7952987A\settings.ini`, written fresh from `settings-master.ini` each run |
| resolution | settings.rs:233-253 `resolution` / `LARP_RESOLUTION` (When::Start) | not set: Series S preset 1920x1080 |
| fps cap | settings.rs:256-266 `frame_rate` / `LARP_FRAME_RATE` (30/40/60, the title's own cap field) | 60 (our launcher's 3rd arg `-` = 60 too) |
| upscaler | settings.rs:269-291 `upscaler`, `upscaler_mode` (quality 0.667, rounded to 16 px) / `LARP_UPSCALER`, `LARP_UPSCALER_SCALE` | dlss, quality -> 1280x720 |
| DLSS preset | `crates/larp-gpu/src/dlss.rs:619-630` `LARP_DLSS_PRESET`, default M | M (explicit) |
| DLSS DLL | dlss.rs:679 `LARP_DLSS_PATH` | `%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64` (nvngx_dlss.dll 310.9.16, the one ours loads; read only) |
| FG, Reflex | settings.rs:340-367 `frame_generation`, `reflex` / `LARP_FRAME_GENERATION`, `LARP_REFLEX` | off, off |
| RT | rt.rs:225-250: on if DXR tier >= 1.1; pool `LARP_RT_POSITIONS_MB` default 512 MiB (rt.rs:116-127) | on (RTX 5080 = tier 1.2); 512 MiB pool on the card |
| replaced shaders | `crates/larp-gpu/src/shader_replace.rs:205` `LARP_SHADER_REPLACE` | `W\cnf-rig\shader-replace` (154 files = `ref\cnf-20261205\target\shader-replace`) |
| mods | `apps/larp/src/mods.rs:97` `LARP_NO_MODS`; host_name.rs (only renames the module while mods load) | `LARP_NO_MODS=1` |
| advisor | `apps/larp/src/advisor.rs` read-only checks, `LARP_NO_ADVISOR` | 1 (same log each run) |
| input hold | `crates/larp-gpu/src/pipeline/make.rs:990-1000`: the title gets no input until `pipelines: every queued one is made, the title gets its input` | the scene clock starts there |
| scripted pad | `crates/larp-hle/src/modules/gameinput/script.rs:1-24, 306` `LARP_INPUT_SCRIPT` (seconds since process start, press A/RIGHT...) | `cnf-rig\menu-keys.txt` = our `auto` keys (Play-mangrove.cmd:52), `-MenuScript`, warm cache only |
| frame line | `crates/larp-gpu/src/host.rs:12241-12246`, about once a second (host.rs:11972): `N fps, X ms/frame (C ms preparing: copies ...; G ms on the GPU; B ms copying back M MB), D draws/frame; dropped per frame: ... (K being made)` | same shape as ours (inherited); parsed by `cnf_match_pm.py` |
| present intervals | host.rs:11926-11945, every 5 s (host.rs:12138-12140): `times between presents over N frames: shortest, median, 95th, 99th, longest; change ...` | CNF only; ours has no such line |
| DLSS line | dlss.rs:1167-1174 `DLSS: feature made` render=..., output=..., preset=... | must say render=1280x720 output=1920x1080 preset=M |
| NOT run | `apps/larp/src/nvprofile.rs` writes an NVIDIA driver profile (shader heap 0x001ABC0F) only under the separate `larp nv-profile` command | never run it: it changes the driver for both sides |

Writes outside its own folder during `run`: none found besides the cache/data folders above and its stdout. The title folder is read only; `Run-cnf-match.ps1` checks it by a name+size+time manifest before and after (a full byte copy of a 130 GB folder does not fit on C:). The exe is the fresh byte copy `cnf-rig\larp-FB940BE5.exe` (sha256 FB940BE5...; original in `build-cnf-target\release`).

## 2. Ours

- Exe `rel045-dev2-check\cause-b1-rev\play-coolfox\victory-fa-full-613FB530.exe` (exp/codex-full-arch b4ea9748c), launcher `Play-mangrove.cmd s rt - auto` through ab.py (fresh exe copy per run, GAME-LOCK, closes the game, ledger row).
- Settings: `play-coolfox\my-settings-cnf-match-ours.txt` (CRLF, checked: no LF-only line, every line passes the launcher's filter) = REF-PERF + `VICTORY_BVH_BUILDER=1` (RT) + DLSS quality / preset m + FG 0 + `VICTORY_CAMERA_KEEP=off` + start state on foot / skip cutscene / gameplay camera. Under BVH builder the `rt` arg sets 32 lists + `UNIFIED_BACK=0` (Play-mangrove.cmd:170-171, 280-281) and the exe holds unified_back at 0 (`victory-gpu/src/memclass.rs:333`, log `unified_back is held at 0 for this run`): the ours-RT arm is the shipping RT pair, **not** the 30 ms REF-PERF config (that one is RT off).
- RT is real: rays answer "no hit" only until the builder has run whole (`victory-gpu/src/pipeline.rs:461-488, 620`), log line `ray node tests answer no hit until the structure builder has run whole`.
- Experiment `tools-ab\exp-cnf-match-ours.json`: pinned save `bvh-runs\data-9376-pristine` (tree sha256 c93f3c5147bd78d8, the same save as `cnf-rig\data-master`, diff -rq clean but crashes.log/temp), no spot, no clock, warm-up 120 s, one 240 s phase, min 120 samples. `ab.py --dry-run` passes on a scratch copy of the rig (launcher lines and EXE line ok).
- TRAP: the rig's live `my-settings.txt` (ARCH-1 ON, 12-04, no named copy) overrides the launch values, so ab.py refuses (`VICTORY_LOW_L0_DMA`, `ARCH1_DIRECT`, `L0_PROMPT`, `LOG`, `UNIFIED_BACK`). Step 2 below moves it aside and restores it.

## 3. Matched conditions

| item | CNF | ours | matched |
|---|---|---|---|
| title | [game folder] b99f876b | same folder | yes |
| save | data-master = data-9376-pristine, fresh copy each run | pinned_save, fresh copy | yes |
| console | `--console series-s` | `s` | yes |
| output / internal | 1920x1080 / 1280x720 | 1920x1080 / quality 0.6667 = 1280x720 | yes (check both DLSS lines) |
| DLSS | 310.9.16, preset M, quality, sharpening off | 310.9.16, preset m, quality | yes |
| FG / Reflex | off / off | 0 / not on | yes |
| fps cap | 60 | 60 | yes |
| RT | host DXR, 156 replaced shaders, 512 MiB pool | console builder + console RT shaders | the subject |
| scene | post-skip standstill, by hand / menu script | start state: on foot, cutscene skipped, gameplay camera | draws and a still (section 6) |
| keep-alive | `cnf-rig\keepalive.ps1` (mouse +3/-3 every 8 s) | same script, `VICTORY_CAMERA_KEEP=off` | yes (UNTESTED) |
| warm-up / window | 120 s / 240 s | 120 s / 240 s | yes |
| meter | PresentMon `--v1_metrics` | same | yes |
| clock of day | not pinned | not pinned | both free-running from the same save; recorded by the still |

## 4. Steps for MAX (bench runner, BENCH-RUNNER-1; how it works: `tools\bench\README.md`)

1. C: > 20.5 GB free. CLAUDE.md run rules hold.
2. From W, normal (not elevated) shell: `python -I tools\bench\bench.py tools-ab\bench-cnf-match.json --dry-run`; clear every `WOULD REFUSE` / `VOID`.
3. Start it in its own console: `Start-Process python -ArgumentList '-I','tools\bench\bench.py','tools-ab\bench-cnf-match.json' -WorkingDirectory <W>`.
4. The user approves the ONE UAC prompt (it comes after the lock gate is granted; log line `asking for elevation`). Then nobody types anything. The runner takes and releases the lock gates and GAME-LOCK, swaps and restores `my-settings.txt`, launches, starts keep-alive and menu keys, runs PresentMon, closes the games, cools down, and writes `tools\bench\abba-sessions\cnf-match-<time>\RESULT.md`.
5. Stop early: create `play-coolfox\STOP-RUN`.

Watch in the warm-up launch (it is not counted, and it is the cheap place to stop):
- **CNF's opening cutscene is not skipped by anything** (the by-hand step below is gone and the menu script ends at 120 s): U_Lim. If CNF stands in a cutscene, STOP-RUN: the measured CNF windows would be void on draws.
- the cold CNF cache may need more than the 900 s ready timeout (the warm run is then void, the cache is still filled further);
- `build Xbox Series master`, `host ray tracing: on`, the DLSS line (render 1280x720, output 1920x1080, preset M), and whether the game gets the foreground.

Manual fallback (superseded; each PresentMon start then needs its own elevation), one game at a time:
0. **CNF warm-up launch (not measured)**: `powershell -NoProfile -File W\cnf-rig\Run-cnf-match.ps1 -Arm cnf-warm` (take GAME-LOCK first: `echo MAX CNF-MATCH-1 <time> > play-coolfox\GAME-LOCK`). Menu by hand. Fills `cnf-rig\cache` (images, shaders, dstorage, pipelines). Check: `build Xbox Series master`, `host ray tracing: on`, `DLSS: feature made render=1280x720 output=1920x1080 ... preset=M`, the time from start to `pipelines: every queued one is made`. Watch C: during it (stop if < 20.5 GB). Close the game, delete GAME-LOCK. If it crashes: section 9.
1. **ours-1**: `python -I tools-ab\ab.py tools-ab\exp-cnf-match-ours.json`. When ab.py logs the start of phase `ours-rt` (start state reached + 120 s warm-up), in the elevated shell:
   `PresentMon_x64.exe --process_name victory-t-cnf-match-ours-rt.exe --v1_metrics --timed 240 --terminate_after_timed --no_console_stats --output_file W\cnf-rig\pm\ours-1.csv` and note the UTC start (`(Get-Date).ToUniversalTime().ToString('s')+'Z'`). Start `cnf-rig\keepalive.ps1 -ProcessName victory-t-cnf-match-ours-rt -ForSec 900` right after the start state is reached (before the warm-up). Take one still (F12 / the recorder) at the window start.
2. **cnf-1**: GAME-LOCK, `Run-cnf-match.ps1 -Arm cnf-rt-1 -MenuScript` (or menu by hand). Skip the opening cutscene the way the title offers; stand still, gameplay camera. Start `keepalive.ps1 -ProcessName larp-FB940BE5`. Warm-up 120 s counted from the later of `pipelines: every queued one is made` and standing still; then PresentMon with `--process_name larp-FB940BE5.exe ... --output_file W\cnf-rig\pm\cnf-1.csv`, still at the window start. After the 240 s: STOP (close the game window), keepalive Ctrl+C, delete GAME-LOCK.
3. **cnf-2**: as 2 (`-Arm cnf-rt-2`).
4. **ours-2**: as 1 (`pm\ours-2.csv`).
5. Restore my-settings.txt; release the lock gate; `python -I tools\ledger.py ingest-run` for the CNF run folders is not possible (not our log format): the board line carries the CNF numbers.

STOP condition per launch: the 240 s PresentMon window has ended (it exits by itself), or at once if: DLSS line shows another render size/preset, `being made` > 0 in the frame lines during the window, a cutscene plays in the window, draws differ > 5 % from the other side's first run, or the game crashes (section 9). Create `play-coolfox\STOP-RUN` for ab.py; close the CNF window by hand.

## 5. Analysis

The runner does this itself (section 7's rule, n runs per arm; `bench.py --analyze <session>` repeats it). By hand: `python -I tools-ab\cnf_match_pm.py report cnf-rig\pm\ours-1.csv --log <run>\victory.log --pm-start-utc <UTC> --skip 0 --len 240` per run (frames, mean, p50, p90, p99, p99.9, max, share > 2x median; with the log: draws/frame mean/min/max, pipelines being made, log ms/frame).
`python -I tools-ab\cnf_match_pm.py compare ours:pm\ours-1.csv@<log> cnf:pm\cnf-1.csv@<log> cnf:pm\cnf-2.csv@<log> ours:pm\ours-2.csv@<log> --pm-start-utc ...` (one `--pm-start-utc` per call: run `report` per file for the draws, `compare` without logs for the verdict). Self-test: `python -I tools-ab\cnf_match_pm.py --self-test` = PASS (8 checks, 3 must-fail controls) on 12-05 23:1x.

## 6. Which lines answer it, and what is not comparable

Answer (both sides): PresentMon `MsBetweenPresents` over the same 240 s window = frame time p50/p90/p99/max, the common meter.
Cross-checks: the frame line (same shape on both: ms/frame, draws/frame, preparing, copies, GPU, copying back, `being made`); the DLSS line (render/output/preset); the still at window start (same place and light).
CNF only: `times between presents` (5 s windows) = a second check of its PresentMon median/p99.
Ours only: pace count (throttle), prep split, card busy %; no CNF equivalent.
NOT comparable:
- `preparing` / `copies` / `copying back` split: the same words, but CNF's ownership model skips fetch/land for GPU-owned buffers (LARP-1.md), so the parts measure different work; only the total frame time compares.
- draws/frame: the title's draws, but CNF's replaced RT shaders may add or remove passes; a draw gap < 5 % is "same scene", above it the pair is VOID, not a result.
- `on the GPU`: each side's own card clock. A common card-busy meter MAY be in the PresentMon CSV: GPU work is tracked by default (`--no_track_gpu` turns it off), but which column `--v1_metrics` writes for it (e.g. `msGPUActive`) was not seen without a capture: U_Lim. Read the first CSV's header; if a GPU column is there, compare it too (the script reads only the frame time now).
- time of day: not pinned on either side; the still shows it.

## 7. Reproducibility rule (as coded in cnf_match_pm.py; change it there and here together)

- Two runs of one side AGREE if p50 differs <= max(1.2 ms, 3 %) and p99 <= 10 %, and mean draws <= 5 % (1.2 ms = this rig's A/A noise floor, HOW-WE-MEASURE / ab.py 0.78-1.2 ms).
- A side whose two runs disagree: no cross-side verdict (rc 2); one more pair, not a reinterpretation.
- Cross-side: RESOLVED only if |p50 ours - p50 CNF| > max(1.2 ms, 2 x the larger same-side spread) and the sign holds in all four ours x CNF pairs; else UNRESOLVED (not "equal").

## 8. Limits, labelled

- CNF RT off: I_Lim (no switch in f209756, rt.rs:235 gate only).
- Scene pin on CNF (teleport, clock): I_Lim (no control port; an external memory write at the title's clock/position addresses would do it, the position address is not in our list: U_Lim for that address).
- Our RT arm at 256 lists / copy-back off: I_Lim (the exe forces 32 + UNIFIED_BACK 0 under the builder; never judged at 256, not tried here).
- Common GPU-busy meter: U_Lim (PresentMon's GPU column under `--v1_metrics` not seen yet; nvidia-smi sampling at 1 s would be coarse).
- PresentMon without admin: I_Lim (Windows ETW rights; Performance Log Users fixes it; `--restart_as_admin` asks UAC each time).

## 9. Risks

- CNF on our title: the hash matches its only known build (good). Never run before on this PC: first launch may crash; `cnf-rig\data\7952987A\crashes.log` and `play.log` say why. One crash = report, no retry loop.
- Shader/pipeline warm-up: a cold CNF cache makes pipelines for minutes and holds input (make.rs:990-1000); the warm-up launch is there for that. Ours uses its warm `cache-0.4.5`. Any window with `being made` > 0 is VOID.
- Disk: CNF's cache size is unknown (ours: 0.71 GB). C: is already below the floor; watch it during the warm-up launch.
- 8 GB crash FAQ (Device Lost 0x887A0005 with the driver's 512 MiB shader heap, advisor.rs / nvprofile.rs): a 16 GB 5080 is less exposed; do NOT run `larp nv-profile` (it changes the driver profile for both sides). A Device Lost on either side voids that run.
- Card memory: CNF adds a 512 MiB RT positions pool and its own heap feed; ours runs alone (one game at a time), so no shared budget; `--card-budget` is not set. "UMA default": CNF's default memory path is its own (not set by us); it does not touch ours, which runs in its own process with its own settings.
- Input: the keep-alive mouse nudge and the menu script are UNTESTED in a game; check once per side that the idle camera stays off for 60 s and the player does not move (else stop and note it).
- Saves: both sides start from fresh copies of the pristine save; neither writes the master.

## 10. Contracts and sources

No title-visible behaviour is changed: this kit measures two existing builds (contracts: not applicable; no rule kept or broken; the 60 fps cap and DLSS choices are the same title-visible settings on both sides).
Sources: code read in `ref\cnf-20261205` (not in the code graph: the graph holds our tree only) and `build-codex-full-arch` (b4ea9748c) by grep at file:line; kit not used (no console guarantee involved in a measurement kit); Exa not used (PresentMon's options read from its own `--help` on this PC; nothing downloaded).

## 11. Files

- `W\cnf-rig\Run-cnf-match.ps1` (checks, fresh data, env, title manifest, launch; `-DryRun`, `-MenuScript`), `settings-master.ini` (CRLF), `menu-keys.txt`, `keepalive.ps1`, `data-master\7952987A\{saves,storage}`, `shader-replace\` (154), `larp-FB940BE5.exe`, `cache\`, `logs\`.
- `W\rel045-dev2-check\cause-b1-rev\play-coolfox\my-settings-cnf-match-ours.txt` (CRLF).
- `W\tools-ab\exp-cnf-match-ours.json`, `W\tools-ab\cnf_match_pm.py`.

## Decision (user, 12-05 23:3x)
PresentMon: approve the UAC prompt per launch (no Performance Log Users group change). The user must be at the PC for each of the 5 launches.

Superseded by the user's later instruction (BENCH-RUNNER-1): keep the full mirrored A/B/B/A, one elevated runner, at most one UAC approval for the whole sequence, no interaction between runs. Still no group change. Spec: `tools-ab\bench-cnf-match.json`.
