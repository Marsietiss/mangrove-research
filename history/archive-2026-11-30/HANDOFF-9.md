# Handoff 9 (2026-11-29, about 02:30)

Read this first, then `CLAUDE.md`, `VERSIONING.md` and the last 30 lines of `WORKBOARD.md`. Where they disagree, this file is newer. WORKBOARD times from about 01:50-02:20 on 11-29 are partly wrong, so use file and run-folder times instead.

## Hard limits
- **Never use the old `screenshot` command while the user is at the PC.** It copies the desktop. Use `capture_frames` (dev.11 or later), which reads only our own frame.
- Public Mangrove docs, comments and strings must not name the game, its publisher or Microsoft, except in functional names. Commit as `Marsietiss <[email redacted]>` using `-c` flags.
- Run no cargo and no heavy CPU work during frame-time sampling. The mod48 agent ignored its "no cargo while a game is open" rule, so **main does all compiling**, with checks in the script.

## Builds (names are in VERSIONING.md)
| build | state |
|---|---|
| 0.1.0 (mod43) | Controls confirmed by the user on the private build. Tag `v0.1.0` on Mangrove `67705ff7`, source only, no zip |
| mod44 | Faster in one live A/B (11.02 vs 11.75 ms per 1k draws). **Picture not confirmed** |
| mod45b | Shared-memory work. **Doesn't fix the AMD 16 GB crash** |
| dev.6 `0b5f2a402` | mod47 (#1407 port) + mod48 (flip hold, video textures). Still flickers. Intro not judged |
| dev.7 `7a335c95f` | Independent DirectStorage rewrite. 30 tests pass, 1 ignored. **Both switches do nothing in game**: no allowed source links our slot to `CreateQueue1`, and `EnqueueSetEvent` has no known method-table slot |
| dev.10 `d7591b7a3` | **Rejected** (#336). We already had most of it, and it breaks a shader test |
| **dev.11 `db33decf4`** | **Current diagnostic build.** dev.6 + dev.8 (`393d740e4`: own-frame capture, flicker counters) + dev.9 (`f2d2849c4`: out-of-memory records, upload test fix). 190 filtered tests pass, 0 fail, 4 ignored. sha256 `d2118ae1...aab36`. Not pushed |

- dev.11 launchers: `Play-0.2.0-dev.11.cmd` (`UNDER_OTHERS_COUNT=0`) and `-count1.cmd` (=1). Both use `cache-0.2.0-dev.6`, a copy. **Don't change `cache-mod8` or rename `victory-mod17-run.exe`.**
- The worktrees are `work\build-0.2.0-dev.N`. Their shared cargo target is `build-0.2.0-dev.6\target`; set `CARGO_TARGET_DIR` with `cygpath -w`.
- The next new build is `0.2.0-dev.12`.

## Flicker: first captured evidence
Run: `bvh-runs\20261129-022110-0.2.0-dev.11-series-s-play`. Live capture folders: `flicker-live-sets.txt` (8 sets, 16 consecutive presents each, full 1920x1080). The user pointed the camera at a tree and typed "now". The player was at about (-2110.1, -5490.4, 5.4). The camera direction wasn't saved.

**Seen:** at about x84-204, y470-550, leaves switch between solid dark green and pale, sky-coloured, see-through. **The user confirmed that this pale, see-through look is the leaf flicker they see.** **Power-line flicker has not been found in the captures yet.**

**Measured:** the share of dark pixels (luma < 75) in x96-150, y505-550, with a linear trend removed in each set:
- A 4-frame cycle is strong in sets 2, 3 and 4 (shuffle p = 0.008, 0.001, 0.001; R2 0.64-0.76). Sets 0, 1 and 5 are weaker (p = 0.16, 0.23, 0.12).
- **In all of sets 0-5 the lowest average is at present frame % 4 = 1.** Set 6 hardly changes. Set 7 has a scene change, so leave it out.
- A control area in the same tree (x700-800, y150-230) changes by only 0.5-1.4 points and shows no cycle.
- Caveats: the area was chosen BECAUSE it flickered, each set has only 16 frames, and many periods were compared. An 8-frame cycle also fits, but fitting more groups raises R2 by itself. Repeat with new, longer captures and an area chosen beforehand. `every` up to 8 covers a longer time, but it can hide or fake a cycle, so use `every=1` for this.
- Most of the meter's highest scores are passing cars. Always look at the images.

**Counters, usable frames only:**
- Sets 0-6: every counted masked draw used its twin; none were pending or refused. No skips were counted for missing pipelines, failed binds or missing index data. No missing vertex data was counted. `plain_no_twin` = 0.
- So **the leaf flicker in these captures (now confirmed by the user) doesn't need those counted failures or the 7 `plain_no_twin` draws per frame seen at the fixed spot.** The counters don't cover GPU-side clamps or indirect mesh dispatches, and they don't rule out wrong masks, depth, shading or upscaler inputs.
- `THIN=1`: per-frame counts can belong to a slightly later frame. Treat a match as correlation only.
- Set 7 had up to 31 draws waiting for their twin during the scene change. Keep that separate.
- Six earlier sets at `time_scale` 0.1 at the fixed spot, with a different view: the meter found no flicker in the five whose output was read. Slowing the game may hide it. Don't use those sets to rule out a cause.

**Pipeline facts:** the log has no DLSS lines, and env.txt has no DLSS or frame-generation settings. The title loads its own FidelityFX upscaler. The capture comes **after** its temporal AA and upscaling, and before frame generation. The log doesn't prove which upscaling mode ran.

**Ideas, all UNPROVEN:**
1. A temporal upscaler or AA problem: a 4-phase jitter sequence, wrong jitter, motion vectors, depth or reactive mask, or bad history. Pale leaves could be blended with sky, but that hasn't been shown.
2. A 4-phase LOD dither or sample-mask pattern that our #1407 port or the temporal pass handles wrongly. Counting masked draws doesn't prove that each mask is RIGHT.
3. Depth and colour disagree on those leaf pixels, so later passes treat them as sky.
4. Something of ours repeats every 4 presents (for example a ring or a history resource picked by the wrong index). `SWAP_BUFFERS=3` doesn't explain a 4-frame cycle by itself.

**Next steps, cheapest first. Have a separate agent check the code while main does the runs:**
1. Find every 4-phase or 8-phase sequence: the title's jitter, LOD dither or mask phase, and our rings and indexes. Compare it with present frame % 4, not only with recording order.
2. Capture again with the same view, several sets, `every=1`. Ask the user to point at the same tree. Pick the area first, and test whether the dip is again at frame % 4 = 1. The phase can change between launches.
3. Run `VICTORY_COVERAGE_FIX=0` against `1` on the **same dev.11 exe**. Make the launcher as a copy and change only that setting and the run tag. Use the same view, two runs each, and compare the cycle's size and phase. The earlier rule against re-running dev.6 with the fix on was about asking whether it was fixed. This A/B asks whether the masks cause the CYCLE.
4. If the masks don't matter, swap only the upscaler: the title's own against `VICTORY_DLSS=1`. Check first that Streamline is installed, and that the log shows DLSS really recorded the upscale. If the pale leaves go away, the upscaler path is a strong lead, but that doesn't prove which input is wrong.
5. If both tests still show the cycle, capture depth, colour and motion vectors BEFORE the upscaler for the same frames. That needs a new diagnostic.

## Other open work
- **AMD 16 GB crash:** see `LOWRAM-AMD-2.md`. Low physical RAM or a driver limit is the leading idea, not proven. dev.11 logs `allocation failed #`, `state at failure` and a memory-line tail with commit and pipelines. A tester experiment that needs no new build: put `VICTORY_PIPELINE_WORKERS=2` and `VICTORY_PIPELINE_PRESSURE=1` just before the `copy /b` line, then send `victory.log` and `env.txt`. No result yet. The NVIDIA laptop log only covers warm-up. `Report-Log.ps1` is updated locally (backup `.bak-20261129`), but **not** in the tester zips or on public Mangrove.
- **`UNDER_OTHERS_COUNT=1`** is a diagnostic. It is on in the old play launchers and in the four public Mangrove launchers that were checked. Planned: a relaunch A/B on dev.11, off/on/off/on, with normal time and no captures. Expect about 1 ms or less. Then turn it off in the public launchers, after the user agrees.
- **fever:** Reply 3 is in `%USERPROFILE%\Downloads\HEAPREC-card512-REPLY3.md`, **not posted**. The user can send it, or ask for it to be posted on [Mangrove #1](https://github.com/Marsietiss/Mangrove/issues/1). It suggests timing the fill/copy search first, then two UNTESTED ideas. Don't merge [Mangrove PR #2](https://github.com/Marsietiss/Mangrove/pull/2) for performance (72 -> 128 ms on an RTX 5090).
- **Night crowd scene** (low-detail people, cold cache): frame 33277 fits the 23:55 cold Mangrove run by frame number only, and the recording's time doesn't match. In that part of the log, the PC had 537-978 MB of RAM free, about 8-23k indexed textures were waiting, and hundreds to about 2,500 draws per frame were dropped without a pipeline. Those dropped-draw reasons include ray-tracing passes that are off on purpose. Cause not known. Green textures: the user hasn't said which run or where.
- **Cold-start speed of Codex's build:** there is no fair comparison, so don't credit DirectStorage. In 32 checked logs of our own builds, the "full queue submits itself" warning never appeared.
- **Six refused compute pipelines in the dev.6 log:** one is 0x8007000E on the RTX 5080 (`7f61193d2c0e5f22`), the other five are 0x80070057. dev.11 also refused six, but those hashes weren't compared. Not investigated.
- **mod44 and mod46 changes** still need the user's picture check before they go on Mangrove `main`. The intro and video fixes from mod48 haven't been checked in game.
- **The run log artifact** (memory: `run-log-db`) is missing the dev.11 run 20261129-0221. It also lacks the cold Mangrove run, the 11-28 23:39 mod46 runs and the Codex DirectStorage runs. Don't publish implementation details from the DirectStorage builds.
- `C:\victory-mod41-target` and `C:\victory-mod44-target`: deleting them was blocked, so the user has to do it. Not checked recently. C: had about 44 GB free.

## Scouts and watches (they stop when the session closes; set them up again)
- Watches to restart: 7 forks plus upstream merges and matching PR titles (every 5 min), ScarLight commits and releases, replies on #1184, #1038, #1264 and Chezzuss #7, all Mangrove issues and PRs, and new files in `scout-applied`. Each lasts at most 30 minutes.
- Scheduled scout (cron `17 */2 * * *`, next run was 02:47): one small read-only Sonnet agent reads real diffs changed since the newest report, checks our WHOLE matching function and launcher settings, and picks 3 at most or none. It also re-arms the watches. Recreate it with the limits above in its prompt.
- `scout-applied\2026-11-29_0202_general.md` and `_0200_scarlight.md` have been read and checked. Wrong in them: #1173 and most of #336 were already in our tree, and #1587 does nothing because `CARD_BUFFERS_MIN_KB=64` overrides it. #1571 doesn't look relevant.
- **A deep PR review agent was still running.** If it finished, its report is `scout-applied\2026-11-29_<time>_pr-deep.md`. If there is no such file, start a new agent. Its most useful question: what does the current #1407, including its review comments, do that our port doesn't, especially for masks, dither phases and depth-only pipelines? Check its picks against our code before porting.
- Candidates, none proven: ScarLight #322 (early depth; changes the picture, so test alone), ScarLight `66138740` (D16/mixed heap formats) and upstream #1651 (about 50 MB less at warm-up).

## Process lessons
- Read our whole function before calling something missing. A search for the other fork's names missed code we already had.
- Agent reports can be wrong: "no game open" (mod48), "cannot explain the flicker" (#336), "upscaler after the capture" (dev.8). Check them against logs and code.
- A script that stops early can look like a failed build, so check that the program it reports on actually ran.
- The user allows opening, closing and testing the game, but asks to be told what is happening. If they are playing or checking the picture, don't compile or send input.

## Game state when this was written
dev.11 was still open with `time_scale` back at 1. The last input from us was before the live captures. `time_of_day` had been set to 12 and the clock kept running. Check `session_status` before launching anything.
- 02:29 MAIN: Upstream merged a batch of at least 18 PRs (watch alert), incl. #1285 (CBV load width/signedness), #1111 (depth-plane twin SRVs), #1062 (its earlier version is in our mod34+; compare with the merged one), #971, #1103, #1413. NOT reviewed yet, only titles read; the deep PR agent is being asked to add them. Port single PRs only; don't rebase onto upstream main.
- 02:30 MAIN: USER CONFIRMED the pale, see-through leaves in the dev.11 live captures ARE the leaf flicker they see. The cause and the power-line flicker are still open. Code-search agent started: 4/8-frame sequences and upscaler inputs -> FLICKER-3.md (read-only; if the file isn't there, start the agent again).
