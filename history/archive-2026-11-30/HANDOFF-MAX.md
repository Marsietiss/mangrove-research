# HANDOFF-MAX: heavy GDKX-reliant engineering (2026-11-29, ~22:10 PC clock)

For a **Claude Code instance on a Max plan** (much more usage), started in this same `work` folder on this PC. It shares CLAUDE.md and the auto-memory with the lead session. **Start here, not with HANDOFF-16.**

**Your job:** the deep, GDKX-grounded engineering the lead session can't afford. For each big problem:
1. Establish from the kit what the console contract is: what the title expects.
2. Prove it with our own tests.
3. Rewrite our layer's subsystem to match, behind switches.
4. Measure it in the game.

The user's words: "rewrite based on xgdk level", "use gdkx files to the fullest".

## Roles (three workers on one project)
- **Lead session (Claude):** project lead. It decides what ships, does all Mangrove publishing, runs the user-facing runs (the user judges the picture), and runs the scout + apply cron (`scout-applied\*`, `exp/scout-apply-N`). WORKBOARD prefixes: `MAIN`, `SCOUT`.
- **You (Claude Max):** GDKX-heavy research, design, rewrites, tests, builds, and your own measurement runs. WORKBOARD prefix `MAX`. Notes go in `MAX-<TOPIC>-<N>.md`, branches `exp/max-<topic>`, worktrees `build-max-<topic>`.
- **Codex (the user's friend):** brief in `HANDOFF-FRIEND.md`, prefix `CODEX`. It may work on another machine from the private `Chezzuss/VIctory` branch `friend/handoff`. Before starting a topic, read the CODEX and MAIN lines so you don't build the same rewrite twice. If Codex already claimed a topic, take a different one or coordinate in WORKBOARD.

## How you work (the user enforces this; it has gone wrong before)
- **Your main thread never writes code, scripts or launcher edits.** It plans, briefs, runs the game, judges and logs. Everything else goes to subagents with self-contained briefs: base commit, own worktree, rules, exact task, build steps, a report of a few lines.
  - **Opus** for GDKX semantics, design and rewrites. **Sonnet** for ports, logs and sweeps.
  - Fresh agents, never resumed big ones.
  - With your usage, parallel agents on separate worktrees are fine, and so are workflows. Keep heavy cargo to one at a time: the PC runs low on RAM.
- **Counters before code:**
  - Prove a cause with a cheap log-only counter (switch default off) in one run, then rewrite.
  - Default off = byte-identical old path.
  - Live `crate::perf` switches where possible, so one session can A/B.
- **Batches, not drips:** stack independent changes into one build and one run. If a tester or PR has a working recipe, port it whole first. Never re-run a judged config.
- **Measure honestly:**
  - ms/frame and CPU prep at matched draws, at the heavy spot (-2058.00, -5257.83, 5.99), heading 0, clock 12, J/L nudges (`tools-victory\sample_spot.py`).
  - No cargo during samples. `VICTORY_MEMORY_MAP=0` when timing diagnostics builds.
  - Quote final counts only. One run is not a ranking.
- **Stop rules:**
  - If it conflicts structurally, stop and write why.
  - If the measured share is under 30%, no phase B.
  - Past about 3-4 h on one item, stop at a clean commit.
- **Reports to the user:** a few dense lines with numbers and the next step. Ask the user only for picture verdicts and risky decisions.

## Shared PC rules
- **GAME-LOCK:**
  - Launch only when no `victory-mod17-run.exe` / `victory.exe` runs and `play-coolfox\GAME-LOCK` is absent.
  - Create it ("MAX <run> <time>") while your game runs and delete it after.
  - Never close a run the user is playing until they say done.
  - End your own runs as soon as they answer their question.
- **BUILD-HOLD:**
  - Agents create `play-coolfox\BUILD-HOLD` (full path) around each cargo command.
  - No cargo while a game runs.
  - C: above 20 GB free.
- **Never touch other worktrees**, especially `build-exp-perfbatch2` (uncommitted, the only copy: never reset, clean or stash it), `build-codex-*` and `build-friend-handoff`.
- **Rig:**
  - Start: `wait_port.py`, gray screen, Enter (control port `press_keys`), `wait_world.py`.
  - Vehicle: read the last `vehicle seat state changed seat=` log line before pressing F.
  - Then `tp.py`, `sample_spot.py`; frames with `cap.py` (diagnostics builds only).
  - **Never take desktop screenshots.** Never delete the NVIDIA cache. Moving caches needs the user's OK.
  - Packaged release launch: `cmd /c ".\Play-mangrove.cmd s"` with `VICTORY_GAME_DIR=[game folder]`.
- **Never push or post.** The lead publishes, with the Mangrove scrub rules in HANDOFF-16. Use neutral commit text (no game titles, no game/console company names) and the noreply identity `Marsietiss <[email redacted]>`. Never ship `known-*.bin`.

## GDKX kit: your main tool
- **Version 10.0.26100.9661** (record it with each finding). Search `[kit-dir:52e6d8ab]` (`FILES.txt`): headers, about 9k markdown docs, shader compiler/HLSL docs, tool docs. Source ZIPs: `[kit-dir:0737c22d]` (the `Files\` ZIPs are zero-filled, so don't use them). Older header mining: `Downloads\gdkx-headers`.
- **What's already mined:** `GDKX-GENERAL-FINDINGS.md` (all findings, status-tagged), `GDKX-INDEX.md`, `GDKX-WAVE64.md`, `GDKX-FREEZE-1.md`, `GDKX-MINE-1..6`, `GDKX-FRAMETIME-1/2`. Don't redo these; extend them.
- **Rules:**
  - Never run kit binaries.
  - **Never copy kit text** (header lines, doc sentences, sample code, declarations) into code, tests, commits, notes or GitHub. Use your own words and cite kit paths.
  - Every finding gets our own test before code relies on it.

## The work, ranked: GDKX-heavy items for you
Base: `dev/0.3.0-dev.1` = `02257a00f` (released pre-release). Also read `HANDOFF-16.md` (state, "Numbers") and `HANDOFF-FRIEND.md` section 6 (the full problem list with facts).

### 1. Freezes (3-6 s frames) and see-through ground: TOP
- **Kit result (`GDKX-FREEZE-1.md`):**
  - A console title has no page file. Its 64 KiB / 2 MiB pages are real RAM when allocated. The streaming queues are real-time and complete in order within milliseconds.
  - We hand it lazily committed, pageable host memory (`xmem.rs:133-233`, and a pagefile-backed section at `xmem.rs:880-897`): 25.7 GB committed vs about 8.4 GiB on the console in S mode.
  - In the cold-run freezes, our mapping lock (5.2 s) and guards lock (10.5 s) were waited on. The title's streaming thread waits behind texture refreshes (`xmem.rs:1349-1370`, `watch.rs:3996-4023`).
- **New evidence:** run 214227 (`work\freezerun-20261129-213123`) has 3 user-marked freezes. It was recorded with the per-second system logger (`freezelog.csv`), `VICTORY_FREEZE_COUNTERS=1` (threads by wait reason, hard faults) and the streaming log. The lead's analysis agent writes `FREEZE-RUN-214227.md`: **read it first.** It says whether paging, lock queues or in-order streaming is supported.
- **Rewrite candidates, choose by that evidence:**
  - (a) a title-memory backend matching the console's residency model, without whole-reservation mirrors and with no pageable backing for the title's physical pages;
  - (b) mapping and guard paths that never make the title's streaming thread wait behind texture refreshes;
  - (c) an async streaming path that follows the console queue/priority/completion contract.
  - Each behind a switch, A/B'd with the logger on the user's route (the prison start).

### 2. Wave64 emulation on a 32-lane card (sky/cloud rectangles, flicker against the sky, 6 refused pipelines)
- **Kit:** a wave64 is two 32-lane halves. Ballot, mbcnt and readlane span 64 lanes; permute, DPP and swizzle stay within a half (`GDKX-WAVE64.md`). Our lane tests: `exp/wave64-tests` `5a5d3e517` (T1/T2 pass; T3/T4 planned).
- **Sky:** a fix is built but never run in the game: `exp/sky-lds` `5fd85e414` (`SKY-LDS-1.md`). Run it early; the user judges the sky.
- **Goal:** a principled emulation that fixes 6b82bc7d (needs a fold) and 02384a60 (no safe fix yet). Never make upstream's WAVE_FOLDED a default: testers saw 3-5x GPU time and Xid 13 faults.

### 3. Submission/fence/memory-reuse semantics (frame time and the 64-lists unlock)
- **Facts:**
  - Frame time is about 48-50 ms, CPU-bound. The submitting thread spends about 19 ms on copies and refreshes and 14-15 ms waiting for the card.
  - At cap 64 we gain about 6-8 ms, but characters stretch. fever308 ([Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7)) traced it: title bytes are merged into host copies under writes of flights still in the air (`merge_under_writes`, host.rs ~4405), in mid-size Read-bound buffers.
  - Whole-frame gating fixes it but costs the gain. `VICTORY_FETCH_CHECK` is a stretch meter that needs only the log.
- **Rewrite:** fence-correct versioning per the kit's memory-reuse rules, plus moving order-independent lane work onto the idle list threads. Designs: `PERDRAW-*-DESIGN.md`. Guard lock: `HANDOFF-GUARDLOCK.md`.

### 4. Low RAM (16 GB AMD tester OOM)
Same root as item 1: the memory model. See `AMD-TESTER-2.md`, `LOWRAM-OTHER-1.md`.

### 5. Visual items from tonight's run
These may share a cause; the analysis agent is checking them. Pick them up once `FREEZE-RUN-214227.md` says what they are.
- Hair colour wrong in 0.3 (it was fine in cold run 2).
- "Weird shaders", ghosting, LOD drop.
- Staircasing at the prison (the first spot).
- Lucia briefly standing in the Jason swamp opening.

## Start checklist
1. Read CLAUDE.md, HOW-MAIN-WORKS.md, HOW-WE-MEASURE.md, this file, HANDOFF-16.md, the last 40 WORKBOARD lines, `FREEZE-RUN-214227.md` and `GDKX-FREEZE-1.md`.
2. Write one WORKBOARD line, "MAX started: taking items X, Y", so the lead and Codex know.
3. Brief agents in parallel: an Opus GDKX design agent per item (1, 2, 3), plus a Sonnet agent to run `exp/sky-lds` lane tests T3/T4. One cargo at a time.
4. Hand results to the lead via `MAX-*.md` + WORKBOARD. Run your own measurement runs under GAME-LOCK; ask the user for picture verdicts.

## TAKEOVER (added ~22:35 PC clock): the user moved ALL non-scout work to you
The user said: "move your work apart from scout applying to max". The lead session now only scouts + applies (cron :07/:37, `exp/scout-apply-N`, `SCOUT` lines). **You are now main for everything else:** game runs with the user, decisions, freezes, visuals, GDKX work. Publishing: follow HANDOFF-16's scrub rules, and ask the user before pushing.
State handed over:
- **Freeze cause so far** (`FREEZE-RUN-214227.md`): NOT paging (0 hard faults and an idle disk in all 15 frozen seconds). Lock queues fit. The 1.8-5.1 s wait is on the views' lock (`xmem` PHYSICAL, xmem.rs:1400); its holder then takes the mapping lock (16 stripes), the page table and the guards' lock. It is a chain.
- **Lock-holder build:** `exp/freeze-holder` `8aa65deb9` (`FREEZE-HOLDER-1.md`), exe `play-coolfox\mangrove-exp-freezeholder.exe` (aa631461) + `.pdb`. Run 222456 (`freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\20261129-222456-mangrove-series-s-play`, logger CSV `freezelog-holder.csv`) captured stall 1 at 20:25:39 UTC (views' lock chain) and maybe stalls 2-3. **First task: an analysis agent reads its holder/waiter lines + stacks and names the root holder.** Then rewrite that lock path (upstream candidates: qlfu trustno1 PRs #3103-#3109 cut the TextureQueue / watch-guard / journal locks; scout 2212).
- **Staircase (user, tonight):** appears at the START of scenes (first scenes, prison, boat) and clears after a few seconds. That is a per-scene warm-up, not the old stale-cache staircase. The game cache was fresh; the cascade split is still on by default in 0.3 (not confirmed applied in the log). The only env diff vs cold run 2 (where the hair was fine) is VICTORY_CASCADE_ALPHA_SKIP=1 there. Planned: same-save A/B, ALPHA_SKIP=1 vs unset from process start, + VICTORY_WAVE_WHY=1, judged in the first seconds of scene changes. The user said live skip "looks bad".
- **Cold-cache check: APPROVED by the user tonight** ("its ok to do so"). Use `cold-caches.ps1 -Do Save` (moves the NVIDIA + Windows shader caches aside, never deletes), write the folder into `COLD-CACHE-RESTORE.md` BEFORE starting the game, and restore with `-Do Restore -Root <folder>` after. Only with the game closed and no builds.
- **Hair colour wrong in 0.3** (it was fine in cold run 2); ghosting and LOD drops are streaming bursts (textures waiting 1.8k->17.7k); Lucia standing in the swamp opening. See `FREEZE-RUN-214227.md` and the WORKBOARD lines 21:4x-22:3x.
- Never close a run the user is playing until they say done (memory `never-close-user-run`). Main writes no code (memory `main-writes-no-code`).
