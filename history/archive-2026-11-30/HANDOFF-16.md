# Handoff 16 (2026-11-29, 21:16 local; log times are UTC, 2 hours behind)

Replaces HANDOFF-15. **START HERE:** find the cause of the severe freezes in 0.3.0-dev.1 (Next, step 1).

Read first: `CLAUDE.md`, `HOW-MAIN-WORKS.md`, `HOW-WE-MEASURE.md`, the last 25 lines of `WORKBOARD.md`. For guardlock: `HANDOFF-GUARDLOCK.md`. **Some older WORKBOARD lines and notes have wrong numbers. "Numbers" below wins.**

## State
- **Nothing is running:** no game, build or lock. Scout is off (user). C: has 231 GB free. No agents are running. Tonight's paused workflows can't be resumed from a new session: start again from the notes and worktrees below.
- **Released:** [Mangrove v0.3.0-dev.1](https://github.com/Marsietiss/Mangrove/releases/tag/v0.3.0-dev.1), a pre-release. The tag and `dev/0.3.0-dev.1` are both `02257a00f`. ZIP sha256 `ade0f823...46e3`, exe `d6959e01...ce6c`; the download was checked against the local ZIP. The user lifted the release hold ("thats why its called dev").
- **0.3 settings:** `cascade_alpha` runs, `guard_lock_split` is off, `tile_lists=both`, Discord is on by default, no `known-*.bin`.
- **Tests:** `victory-gpu` 804 passed (38 skipped) and `victory` 21. Same code as `284f0baa5`; later commits changed only launchers and text. `victory-hle` 202 (2 skipped), `victory-loader` 45 and `victory-shader` 312 (22 skipped) passed at `605d05715`; those parts have not changed since.
- **Not tested:** the exact released ZIP only had a 30-second start check. **Nobody has played it in the world.** Cold run 2 used the same code but skipped the alpha shadow pass, and it was cut short.
- **Caches:** the old NVIDIA and Windows shader caches are back (618 of 618 files). New files from the two cold runs are in `%LOCALAPPDATA%\victory-cold-caches-20261129-205354` and `-205643`. **Delete nothing there without the user's OK.**

## Standing rules from the user
- **Usage is tight:** small workflows, about 3 agents at most. The last word on agents was "dont start new ones": ask before starting any. Give agents the GDKX kit when console behaviour matters: `[kit-dir:52e6d8ab]` (search `FILES.txt`). Never put kit text in code, commits or shared docs.
- **Priority:** performance (frame time and first starts) first, then sky and clouds.
- **Mangrove only gets scrubbed commits** on its own short history, from `mg-0.3.0-dev.1` (branch `pub/0.3.0-dev.1`). **Never push a private worktree there.** Before every push: check for names, kit text, paths and emails, use the repo's noreply identity, and run `git merge-base --is-ancestor <public base> HEAD`. `cargo xtask policy` reports 3 problems (`host.rs` size and 2 Python files); all 3 were already in dev.22. Treat any other as new.
- **Never ship `known-pipelines.bin` or `known-shaders.bin`.** `pipeline/known.rs:16-19` says these files hold the title's own code.
- **Never delete the NVIDIA cache.** No PC restart for the cold check (user). Moving caches aside was approved for that check: ask again for a new one.
- **Discord stays on by default** with its current name and icon (user's decision). Its public name is the title's name. Never claim Mangrove is official. Off switch: `0` in `play-coolfox\discord-app-id.local.txt`. The user confirmed that the hover text works.
- **Quote only final counts,** and read the whole log line. Single runs under different conditions are not a ranking.
- **Before pressing F,** read the last `vehicle seat state changed seat=` line in the run's log. `None` = on foot, so do not press F. No line = unknown, so ask. In any vehicle, ask the user to get out. Do not guess.

## OPEN 1: severe freezes (cause NOT known)
Run: `coldcheck-20261129-205642\Mangrove-0.3.0-dev.1\bvh-runs\*-mangrove-*\victory.log` (build `9b8818382`: pass skipped, guardlock off, new save, empty game cache, shader caches moved aside except files in use, no PC restart). The user reported "stall, missing".

| UTC | Free RAM | Page faults/s | Log line |
|---|---|---|---|
| 18:56:51 | 13.2 GB | - | start |
| 18:57:55 | 0.7 GB | 109,000 | first game scenes, 6 fps, the burst of drops |
| 19:02:18 | 2.4 GB | 72,000 | 0.4 s a frame |
| 19:02:23 | 0.9 GB | 313,000 | about 1.5 GB less free RAM in 5 s |
| 19:02:32 / 41 / 47 | 1.3-1.4 GB | 19,000-30,000 | **3.4 / 5.7 / 4.8 s a frame** |
| 19:03:24 | 0.5 GB (lowest) | not checked | about 0.04 s a frame |

- **Not the obvious cause:** on those three lines, measured prep was 30-35 ms, measured GPU time was under 0.1 s and no pipelines were being made. Nearly all the time was outside what we measure. Only 12 draws were dropped waiting for pipelines from 19:02:25 to 19:02:50.
- **Paging is a lead, NOT proven.** Free RAM was lowest when frames were normal. The page-fault count mixes soft and hard faults. The one disk sample (about 270 MB/s read in) was taken after the freezes, and it includes mapped files.
- **At 21:03:20 local:** the game had 17.0 GB in RAM and 25.3 GB committed; 29 `claude` processes had 3.9 GB committed. `Play-mangrove.cmd` does not turn on low-RAM shedding.
- **There is no comparison run,** so nothing links this to a 0.3 change.

## OPEN 2: the ground and objects went missing for a few seconds (user)
**We don't know when this happened. Ask:** at the first scenes (18:57:45-55 UTC, 20:57:45-55 local) or during the freezes (from about 19:02:25 UTC, 21:02:25 local)? Was the ground see-through, or blurry, black or the wrong colour?
- **First scenes:** 7,913 draws dropped in 10 seconds, so unfinished pipelines are the best lead.
- **During the freezes:** late loading is a lead (textures, models or files). 5,900-21,300 textures were waiting. Since launch, 157,967 host texture copies had been let go (10.4 GB) and 25,466 made again. Not confirmed.
- **Not the cause:** the jump to 2,000+ skipped draws a frame (checked 19:03:33-49 UTC). Almost all were ray-tracing work we leave out on purpose, plus 1 known refusal.

## Numbers (final counts; single runs under different conditions, NOT a ranking)
| Run | Dropped draws | Wait until a build STARTS, p50 / p99 |
|---|---|---|
| Pipeline switches off (185731) | 76,472 | 13.5 / 44.7 s |
| pipe-speed-1, waits up to 4 s a frame (190034; 27.6 s in all) | 4,914 | 0.27 / 1.13 s |
| pipe-speed-2 **with local books** (192810; players don't have these) | 797 | 8 ms (only 2 samples) |
| 0.3 check, up to 250 ms a frame (195111) | 8,456 | 0.17 / 1.22 s |
| Cold run 2 (205644, cut short) | 9,374 | 0.15 / 0.63 s |

- **The wait is only time in the queue, for pipelines a draw asked for.** It does not include the build. It covers 1,252 pipelines with the switches off and only about 40-60 in the other runs without books, so do not compare them. The full wait, from needed to ready, has never been measured.
- **Retracted:** "1 dropped draw" (read before world entry), "3 ms" (really 304 ms, a cut-off line), the 98-99.9% improvements, and "`known-pipelines.bin` helps" (it started 0 pipelines).
- **Prefetch starts nothing on an empty cache:** it needs a local book with its shaders. Whether a player's own book helps on later starts has not been measured.
- **The driver cache was never proven cold.** For cold run 2, 23 files in use (or paired with one in use) stayed. Call it a "cold shader and game cache", not a "full cold start".
- **The "1 dropped draw" claim is still in the shared Google Doc.** It should say 797, with local books. Main has no access, and the cleanup and safety check never finished, so it should not go public yet. Tell the user.

## Other open work
| Topic | Where it stands |
|---|---|
| **Blocks around characters** | Not fixed. `tile_lists=both` clears them faster; in one live test it was also about 5% cheaper per draw. `cascade_alpha=skip` is an unproven workaround (off by default): it can bring back stair-step shadow edges and affect other shadows. Next: compare the pass's inputs in a good and a bad frame. Not covered: the `u30` mask and 4 cloud-presence textures. `SHADOW-TILES-1.md` |
| **Underwater stair steps** | For later. `STAIRCASE-SHOTS\20261129-203644-underwater-steps.png`, near (-2407.59, -2861.74, -0.19), clock about 13:12. A similar report is on WORKBOARD line 171. First compare skip and run there. |
| **Cloud holes, flicker against the sky** | Fix built, **not run in game**: `exp/sky-lds` `5fd85e414`, `Play-exp-skylds.cmd` (and `-off`). Its lane test shows the bug on the 5080. The first launch retranslates every shader. Also check cutscene faces. `SKY-LDS-1.md` |
| **Frame time** | About 48-50 ms at the heavy spot. In the per-draw run, the submitting thread spent about 19 ms on copies and refreshes and 14-15 ms waiting for the card (builds ran during 9 of 12 samples, so use these as rough sizes). Designs: `PERDRAW-REFRESH-DESIGN.md`, `PERDRAW-DESCRIPTOR-DESIGN.md`. |
| **perf-batch-2** | `build-exp-perfbatch2` has **11 uncommitted files, the only known copy, untested**. Never reset, clean or stash it. With the user's OK, the safest first step is a WIP commit there. |
| **64 lists in flight** | An earlier test gave about -6 to -8 ms, but NPCs stretch, so the cap stays 32. In one fever308 run, making the title's frame event wait for the card removed the stretch but also the gain. Wait for their repeat and narrower fix ([Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7)). |
| **Guardlock** | In 0.3, off by default. Lock waits fell, frames were not faster. `HANDOFF-GUARDLOCK.md`. The user first asked for a PR, then for it to go into 0.3, so no PR was opened. |
| **First fix against second fix** | Never compared fairly. The user has not asked for it: it needs 4 cold starts in the order 1, 2, 2, 1. |
| **Build the first scene's pipelines early** | Planned for 0.3.1: each PC makes its own book from its own game files. Not built. |
| **Phone screen indoors** | Blank blue with block noise; fine outdoors. `STAIRCASE-SHOTS\20261129-174150-phone-indoors.png`. Nobody is on it. |
| **CONTRIBUTORS.md** | Waiting for the contributors' handles, what each did, and their clean-room confirmation. |
| **Exe paths** | The 0.3 and dev.22 exes contain local build paths (Windows user name and one project folder). Remove them from future builds. |

## Pushed by mistake
Before the clean version, main pushed the private tree to Mangrove's 0.3 branch (`3f0236f68`, `5b9536bc3`, `b3d960960`), including a personal email address in commit details. It was replaced, and no fetched Mangrove branch contained those commits after that. **GitHub may still show them by direct link;** its support can be asked to clear cached copies. The Chezzuss `rtx5080/pipe-speed-1` and `-2` branches have Gmail addresses in their history. It includes many other contributors' commits, and nobody has checked whose addresses they are. **Do not rewrite anything there without the user's OK.**

## Next
1. **Find the cause of the freezes** before changing any memory setting.
   - Ask the user the two OPEN 2 questions first.
   - Write a small logger that samples every second, with UTC times: free RAM, commit, page-file use, **hard page faults and page-file reads** (not total faults), disk reads and queue length, the game's RAM and committed memory, and GPU memory (its own and shared). Join it to `victory.log` by time. Check the logger's own cost first.
   - Use the released ZIP, unchanged, in a new folder with a new save. Keep builds off. Record which other apps are open, and have the user close the ones they don't need (keep the session open). Ask before moving any caches.
   - The user plays the same route for at least 5 minutes in the world, and says when anything freezes or goes missing.
   - **If hard faults and page-file reads rise before the freezes,** paging is likely. Test only `VICTORY_LOW_RAM=1` in a copy of the launcher, with repeats in mixed order. Check the picture too: it can let go of more textures.
   - **If they don't,** find which thread is waiting during a freeze. Do not tune memory.
   - If they can be added without another run, log when each pipeline is needed and when it is ready, plus frame p99. That needs a new diagnostics build, so do not call it the released one.
2. **Play the released ZIP in the world** with its own `Play-mangrove.cmd`. Step 1 can cover this if it uses that ZIP and launcher unchanged.
3. **Test `exp/sky-lds` in game.** It is built and waiting.
4. **Then frame time.** Ask before starting agents, and protect the perf-batch-2 work first.

## Tools and traps
- **`cold-caches.ps1`:** `-Do Save` moves cache files aside and prints the folder; `-Do Restore -Root <folder>` puts them back. It never deletes a file, and it was rehearsed on made-up files. Run it only with the game closed and no builds, and only with the user's OK. Write that folder into `COLD-CACHE-RESTORE.md` **before** starting the game. That file now says there is nothing to restore.
- **`Play-rel03-guardlock-test.cmd` is not a release test:** guardlock is on, it uses the existing save and game cache, and it has none of 0.3's first-start settings.
- **Starting a packaged launcher from the agent shell:** use `cmd /c ".\Play-mangrove.cmd s"`. Without `.\`, it is not found. Set `VICTORY_GAME_DIR` first; the launcher keeps it.
- **`wait_port.py` and the MCP `launch_session` are for the rig launchers in `play-coolfox`.** For a packaged `victory.exe`, use the control port (47800) directly, and stop only the process whose path matches.
- **Wait until the game has fully closed** before a build. In build scripts, use the **full path** to `BUILD-HOLD`: a relative path left one behind tonight.
- **Build labels can be wrong** with a shared target folder: run 192810 says `d6df31684`, but its launcher used the pipe-speed-2 exe. Build releases in their own worktree, and check that the exe contains the commit.
- **Never use the MCP screenshot tool:** it copies the desktop.
