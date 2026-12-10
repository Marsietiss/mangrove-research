# HANDOFF-FRIEND: GDKX-level rewrites of the biggest problems (2026-11-29, ~21:45 PC clock)

**Mission (the user's words): "rewrite based on xgdk level".** Don't patch symptoms. For each big problem, find what the console contract (GDKX kit) says the title expects. Then rewrite our layer's subsystem to match that contract, behind a switch, and prove it in the game.

## 0. Read first (in this order)
1. `work\CLAUDE.md`: the standing rules. They override everything here.
2. `work\HOW-MAIN-WORKS.md`: how main and agents split work. `work\HOW-WE-MEASURE.md`: how speed is judged.
3. `work\HANDOFF-16.md`: the latest state. Its "Numbers" section overrides older notes. Also `HANDOFF-GUARDLOCK.md`.
4. `work\GDKX-GENERAL-FINDINGS.md` (everything mined so far, status-tagged), `GDKX-INDEX.md` (where things are in the kit), `GDKX-WAVE64.md`.
5. The last 30 lines of `work\WORKBOARD.md` (one line per event; newest at the bottom).

## 1. How we work (non-negotiable; the user enforces these)
- **Main never does the work itself.** It does not read code, diff, port, or write tools. Main runs the game, decides (win / neutral / drop / push), talks to the user, and writes WORKBOARD lines. Every investigation, rewrite or build goes to a fresh agent with a self-contained brief. The brief gives the base commit, its own worktree, the rules, the exact task, how to build, and asks for a report of a few lines. The user was angry when main did agent work itself ("you are working on main, that is what is fucking everything up").
- **Agent models:** Opus for GDKX semantics, rewrites and deep code. Sonnet for porting, logs and sweeps. Never resume a big agent; start a fresh one with a short brief.
- **Batches, not drips.** Stack independent changes into one build and test them in one run. If a tester or PR has a working recipe, apply it whole first. Never re-run a judged config or a known-broken one.
- **Before every game run, know** which log lines or frames answer the question and when they appear. End the run as soon as it's answered (`play-coolfox\STOP-RUN`, or `stop_session force=true`).
- **Default off = byte-identical old path.** Every new behaviour is a switch, live (`crate::perf`, flippable in one session) where possible. A rewrite ships only after it is proven.
- **Measure honestly.** Judge by ms/frame and CPU prep ms at matched draws, at the heavy spot (-2058.00, -5257.83, 5.99), heading 0, clock 12, with J/L camera nudges before each sample (`tools-victory\sample_spot.py`). Run nothing else during samples: no cargo. Set `VICTORY_MEMORY_MAP=0` when timing diagnostics builds. Quote only final counts. A single run is not a ranking. A neutral result is logged and dropped.
- **Picture, feel and risk are the user's call.** The user watches and reports by eye in chat. Set the game up first, then ask.
- **Reports:** a few dense lines with numbers and the next step.

## 2. The PC and the rig (shared with the other session)
- **One game at a time.** Before launching, check `mcp__victory__session_status` and that `victory-mod17-run.exe` is not running. Write a line in WORKBOARD when you start and stop a game.
- **Builds:** create `play-coolfox\BUILD-HOLD` (full path) around every cargo command and delete it after. No cargo while a game runs. Keep C: above 20 GB free. The PC hits low RAM with game + builds + many agents, so keep about 3 heavy agents at a time even with credits.
- **Launchers:** `play-coolfox\Play-*.cmd`. Never edit a running launcher; make per-run copies (CRLF, no tabs). Packaged release: `cmd /c ".\Play-mangrove.cmd s"` with `VICTORY_GAME_DIR` set.
- **Run start:** `tools-victory\wait_port.py`, then the gray screen, then Enter, then `wait_world.py`. Before pressing F, read the last `vehicle seat state changed seat=` line: `None` means on foot, don't press F. In a vehicle, ask the user. Then `tp.py`, then `sample_spot.py 12 25`. Frames: `cap.py` (diagnostics builds only). **Never use the MCP screenshot tool**: it copies the desktop.
- **Caches:** never delete the NVIDIA cache. Moving caches aside needs the user's OK (`cold-caches.ps1`, `COLD-CACHE-RESTORE.md`).

## 3. GDKX kit: use it to the fullest (the user said so repeatedly)
- **Kit version 10.0.26100.9661.** Search `[kit-dir:52e6d8ab]` (`FILES.txt`): headers, about 9k markdown docs, HLSL/shader compiler docs, tool docs. The source ZIPs are in `[kit-dir:0737c22d]`. The ZIPs in `Files\` are zero-filled partial downloads, so don't use them. Older header mining is in `Downloads\gdkx-headers`.
- **Rules:**
  - Never run kit binaries.
  - Never copy kit text (header lines, doc sentences, sample code) into code, tests, commits, notes, GitHub or the Google Doc. Use your own words and cite kit paths.
  - Record the kit version with every finding.
  - Prove each finding with our own test before relying on it.
  - Don't share, upload or re-download the kit.
- **Each finding becomes:** our own unit test, then code on its own `exp/*` branch behind a switch that is off by default, then a game run.

## 4. The biggest problems, ranked, with a GDKX-level rewrite angle
Base for new work: **`dev/0.3.0-dev.1` = `02257a00f`** (released pre-release). Find its worktree via `git worktree list` in any `build-*` folder.

### P1. Severe freezes (3-6 s frames) and see-through ground in 0.3: TOP
- **Facts (HANDOFF-16):**
  - Cold run at 19:02:32-47 UTC: 3.4 / 5.7 / 4.8 s frames while prep was 30-35 ms, GPU under 0.1 s and no pipelines were being made. The time is outside everything we measure.
  - Free RAM 0.7-2.4 GB. The game had 17 GB in RAM and 25.3 GB committed on a 32 GB PC.
  - During the freezes the ground and objects went see-through, meaning geometry or files arrived late (user, 21:3x).
  - 5.9k-21k textures waiting. 158k host texture copies were let go (10.4 GB) and 25k made again.
- **In progress in the other session:**
  - `tools-victory\freezelog.ps1` + `freezejoin.py`: a per-second logger of hard faults, page reads, disk, commit and GPU memory, joined to `victory.log`. See `FREEZELOG.md`.
  - `GDKX-FREEZE-1.md`: Opus, the kit's memory model and streaming IO vs our code. It may add `exp/freeze-counters`.
  - Read both before starting anything. The next freeze run is the released ZIP unchanged, with the logger, the user playing 5+ min on the same route.
- **GDKX rewrite angle:**
  - A console title assumes resident physical memory, no paging and bounded IO latency. Our layer commits about 25 GB with mirrors, guard pages and host copies, so on a PC this turns into paging and stalls.
  - Candidate rewrites:
    - (a) a title-memory backend that matches the console memory types and residency without duplicating whole reservations;
    - (b) a streaming/IO path that follows the console queue, priority and completion contract asynchronously, so the frame never blocks on a file or decompression.
  - First prove the cause with the logger: do hard faults or page reads rise before the freezes? Then rewrite.

### P2. Frame time about 48-50 ms at the heavy spot, CPU-bound
- **Facts:**
  - The submitting thread spends about 19 ms on copies and refreshes and 14-15 ms waiting for the card (run 184048; rough sizes).
  - fever308's Nsight on a 5090: the card is idle about 64% of each frame; the submit lane is 66-76% busy; the 8 list threads are each under half busy.
  - Lane lock waits are 3-4 ms a frame. Guardlock fix `f0fe2213d` is unproven (`HANDOFF-GUARDLOCK.md`).
  - Designs exist: `PERDRAW-REFRESH-DESIGN.md`, `PERDRAW-DESCRIPTOR-DESIGN.md`.
  - **`build-exp-perfbatch2` has 11 uncommitted files, the only copy, untested. Never reset, clean or stash it. With the user's OK, make a WIP commit first.**
- **The 64-lists unlock (-6 to -8 ms, never measured clean):**
  - At cap 64, characters (NPCs) stretch. Cause narrowed with fever308 ([Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7)): at 64, title bytes are merged into host copies under writes of flights still in the air. That happens in `merge_under_writes` (host.rs ~4405), in mid-size Read-bound buffers (their ids 3631/1502/1523).
  - Gating the title's frame event on card completion of N-1 removes the stretch but also the gain, so whole-frame gating is closed.
  - `VICTORY_FETCH_CHECK` works as a stretch meter that needs only the log.
- **GDKX rewrite angle:**
  - Submission, fence and memory-reuse semantics exactly as the console defines them: when a title may rewrite memory the GPU still reads, and what the title expects of its CPU writes.
  - Replace merge-under-open-flights with fence-correct versioning for the buffers the title rewrites.
  - Move order-independent lane work onto the idle list threads.
  - Target: cap 64 clean and -6 ms or better.

### P3. Sky/cloud bug: dark rectangles and cloud holes, plus leaf/power-line flicker against the sky
- **Facts:**
  - The user says it happens only against the sky.
  - It is also in dev.21, so it is not a recent regression.
  - Ruled out: 7f61193d, A0 #996, copy-keep and cascade_alpha.
  - A fix is built but **not run in game**: `exp/sky-lds` `5fd85e414`, `Play-exp-skylds.cmd` / `-off`. Its lane test shows the bug on the 5080. The first launch retranslates all shaders. Check cutscene faces too (`SKY-LDS-1.md`).
- **GDKX rewrite angle:**
  - Wave64 / LDS / cross-lane semantics on a 32-lane card. The kit says a wave64 runs as two 32-lane halves; ballot, mbcnt and readlane span all 64 lanes; permute, DPP and swizzle stay within a half (`GDKX-WAVE64.md`).
  - A principled wave64 emulation would also fix the 6 refused pipelines: 4 are test-ready, 6b82bc7d needs a fold, 02384a60 has no safe fix yet.
  - Do NOT use upstream's VICTORY_WAVE_FOLDED (#1504) as a default. Testers saw 3-5x GPU time and Xid 13 faults.

### P4. Blocks around characters (16-px blocks, "light staircasing" under load)
- Not fixed. `tile_lists=both` clears them faster and was about 5% cheaper per draw in one test.
- The mechanism is confirmed in run 182352: 15 of 23 refreshes per frame copy title bytes into GPU tile data.
- `cascade_alpha=skip` is an unproven workaround. See `SHADOW-TILES-1.md` and `STAIRCASE-1.md`. Not yet covered: the `u30` mask and 4 cloud-presence textures.
- **GDKX angle:** how the console's tiled-lighting / culling lists are produced and consumed in a frame. Compare the pass inputs in a good frame and a bad one.

### P5. Low RAM (16 GB AMD tester: E_OUTOFMEMORY in the world load)
- Shared memory was 7.7 of 7.5 GB, with 4.5 GB of it unexplained. `exp/lowram-other` (live-byte counter) is built, not run.
- See `AMD-TESTER-2.md`, `TESTER-REPORT-13.md`, `LOWRAM-OTHER-1.md`. Same root as P1: the memory-model rewrite.

### Smaller (do after, or batch with the above)
- First starts: pipeline waits. See "Numbers" in HANDOFF-16. Plan for 0.3.1: each PC builds its own book from its own game files.
- Green far trees: #1179 port `VICTORY_NEUTRAL_UNMAKE` has no verdict.
- Underwater stair steps, and the blank blue phone screen indoors.
- Exe paths: remove local build paths from future builds.

## 5. Publishing and people
- **Mangrove (public, `Marsietiss/Mangrove`) gets only scrubbed commits on its own short history**, from `mg-0.3.0-dev.1` / `pub/0.3.0-dev.1`. **Never push a private worktree.**
  - Before every push, check for names (no game titles or game/console company names), kit text, local paths and emails.
  - Use the repo's noreply identity.
  - Run `git merge-base --is-ancestor <public base> HEAD`.
  - Push only tested lines as `rtx5080/*`, crediting the source PR in each commit.
- **Never ship `known-pipelines.bin` / `known-shaders.bin`**: they hold the title's code.
- **GitHub comments:** allowed without asking (factual results, neutral ones too). No merges of others' PRs without the user's OK. Never write a bare @handle unless you mean to notify that person.
- **fever308** ([Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7)) is an active collaborator on the stretch and guardlock. Read the thread before posting. They asked for `exp/guard-lock` `f0fe2213d` to be public; that is undecided (push rule: tested only).

## 6. Division of labour with the existing session
- **Existing session:**
  - scout + apply cron (:07/:37): `scout-applied\*` drops, `exp/scout-apply-N` builds on 0.3;
  - the freeze logger and GDKX-FREEZE-1;
  - GitHub watching.
  - It writes WORKBOARD lines prefixed `MAIN` / `SCOUT session`.
- **Friend instance:** the GDKX-level rewrites of P1-P5. One Opus design agent per problem, then implementation agents on separate worktrees and `exp/*` branches. Each ends in a switch-gated build plus a run plan for the user.
- **Shared:**
  - Prefix your WORKBOARD lines with `FRIEND` and read the other prefixes before every batch.
  - Agree game time via WORKBOARD: one game at a time.
  - Don't start a second scout.
  - If the other session holds BUILD-HOLD or a game, wait.
