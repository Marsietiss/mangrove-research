# HANDOFF-FRIEND (for Codex): GDKX-level rewrites of the biggest problems (2026-11-29, ~21:50 PC clock)

For a **Codex** instance with a large budget, working in this folder on the same PC as an existing Claude session.
**Mission (the user's words): "rewrite based on xgdk level", and "work on your own".** Don't patch symptoms. For each big problem, find what the console contract (GDKX kit) says the title expects. Then rewrite our layer's subsystem to match it, behind a switch, with our own tests. Run it in the game yourself, judge it, and keep going. Don't wait for the Claude session.

## 0. Read first
1. `work\CLAUDE.md`: the user's standing rules. They apply to Codex too.
2. `work\HOW-MAIN-WORKS.md` (section 4 = guardrails), `work\HOW-WE-MEASURE.md`.
3. `work\HANDOFF-16.md`: the latest state. Its "Numbers" section overrides older notes. Also `HANDOFF-GUARDLOCK.md`.
4. `work\GDKX-GENERAL-FINDINGS.md` (everything mined so far, status-tagged), `GDKX-INDEX.md` (where things are in the kit), `GDKX-WAVE64.md`, and `GDKX-FREEZE-1.md` when it exists.
5. The last 30 lines of `work\WORKBOARD.md` (one line per event; newest at the bottom).

## 1. Who does what: you work on your own
- **Codex (you), end to end:** research, design, rewrite, unit tests, builds, **game runs**, verdicts and next steps. Work on your own `exp/codex-*` branches in your own worktrees. Don't wait for the Claude session or ask it for anything. The user is nearby: ask the user for picture verdicts and for anything risky.
- **The Claude session** works in parallel: a scout + apply cron (`scout-applied\*` drops, `exp/scout-apply-N` builds), the freeze logger runs, and GitHub watching. Its WORKBOARD lines are prefixed `MAIN` / `SCOUT`. Read them before each batch: useful picks and results land there, and it may have judged or dropped something.
- **Shared PC, so one game at a time. GAME LOCK:**
  - Before launching, check that no `victory-mod17-run.exe` / `victory.exe` is running and that `work\play-coolfox\GAME-LOCK` is absent.
  - Then create GAME-LOCK (one line: "CODEX <run> <time>") and add a WORKBOARD line.
  - Delete GAME-LOCK when the game has fully closed.
  - If the lock is held, do builds or research meanwhile.
- **Log every deliverable and run:** a note `work\CODEX-<TOPIC>-<N>.md` (branch, commit, exe sha256 first 8, switches + defaults, tests + counts, runs + numbers + verdict, next step) plus ONE WORKBOARD line per event, prefixed `CODEX`.

### Running the game yourself (rig scripts in `work\tools-victory`, control port 127.0.0.1:47800)
- **Launch** a rig launcher from `work\play-coolfox` (e.g. `cmd /c Play-codex-<topic>.cmd s`, `s` = Series S mode, the mode we measure in).
  - For a packaged release use `cmd /c ".\Play-mangrove.cmd s"` with `VICTORY_GAME_DIR` set. The game dump is in `[game folder]`.
  - Use a fresh byte copy of the exe per run; launchers do that.
- **Get into the world:** `python wait_port.py`. At the gray screen press Enter: use the control port `press_keys` command (see how the scripts call it), never real keyboard injection outside the game. Then `python wait_world.py`.
- **Vehicle check:** read the last `vehicle seat state changed seat=` line in the run's `victory.log`.
  - `None` = on foot.
  - In a vehicle: press F, wait 6 s.
  - No line: ask the user.
- **Position and sampling:** `python tp.py` (heavy spot + clock 12), then `python sample_spot.py 12 25` (n 12 samples, J/L nudges, flags builds). Frames: `python cap.py <count> <every>` (diagnostics builds only). **Never take desktop screenshots**: they capture the user's screen.
- **Stop:** create `work\play-coolfox\STOP-RUN`, or kill only the game process. Wait until it is gone before any cargo.
- **End runs as soon as they answer their question.** Know beforehand which log lines or frames answer it. Log each run in WORKBOARD, and `python tools-victory\rundb.py ingest`.
- **Live switches** are flipped through the control port `set_switch` (see `tools-victory\stretchrun.py` / `liferun.py` for the pattern). A live A/B in one session beats two launches. After any live check, put the switches back to the launcher values.

## 2. Ground rules (the user enforces these)
- **Default off = byte-identical old path.** Every new behaviour is a switch, live (`crate::perf`, flippable in one session) where possible, launch env otherwise. A rewrite is used only after it is proven in the game.
- **Batches, not drips:** stack independent changes into one build. If a tester or PR has a working recipe, port it whole first, with credit in the commit. Never re-propose a judged or known-broken config: check WORKBOARD.
- **Counters before code:** if a cause isn't proven, first add a cheap log-only counter (switch default off) that proves or disproves it in one run. Rewrite only where the numbers say so.
- **Speed is judged** in ms/frame and CPU prep ms at matched draws, at the heavy spot (-2058.00, -5257.83, 5.99), heading 0, clock 12. Say in your run plan what you expect.
- **Stop rules:**
  - If it conflicts structurally, stop and write why.
  - If the measured share is under 30%, don't build phase B.
  - Past about 3-4 h on one item, stop at a clean commit and hand back.
- **Licence:** GPL-3.0 only. Never copy XCL code (xcl-dev/xcl). No game data in commits.

## 3. Builds on this PC (shared)
- **Worktrees:**
  - Base for new work: **`dev/0.3.0-dev.1` = `02257a00f`** (released pre-release). Find its worktree via `git worktree list` in any `work\build-*` folder.
  - Create yours as `work\build-codex-<topic>` on a branch `exp/codex-<topic>`.
  - **Never touch other worktrees.** Especially `build-exp-perfbatch2`: 11 uncommitted files, the only copy. Never reset, clean or stash it.
- **Cargo:**
  - Only when no game runs: `victory-mod17-run.exe` and `victory.exe` are both absent.
  - Only when `work\play-coolfox\BUILD-HOLD` is absent. Create it (full path; one line: "CODEX <what> <time>") around each cargo command and delete it right after.
  - If a game runs, wait. Game runs come first.
  - Keep C: above 20 GB free. The PC also runs low on RAM with game + builds, so run one cargo at a time.
  - Use a `CARGO_TARGET_DIR` of your own, or the shared `work\build-0.2.0-dev.6\target`. Release + diagnostics builds follow `work\SCOUT-APPLY-4.md`.
- **Exes:** copy to `work\play-coolfox\mangrove-codex-<topic>.exe`.
- **Launchers:** new files `Play-codex-<topic>.cmd` (and `-off.cmd`) copied from the base line's launcher. Write them as bytes (CRLF, no tab characters). Never edit an existing or running launcher.
- **Tests:** targeted unit tests (`cargo test -p <crate> <filter>`). The full `victory-shader` suite takes several minutes: run it only before a hand-back that touches shaders, and only with no game queued.

## 4. GDKX kit: use it to the fullest (the user said so repeatedly)
- **Kit version 10.0.26100.9661.** Search `[kit-dir:52e6d8ab]` (`FILES.txt`): headers, about 9k markdown docs, HLSL/shader compiler docs, tool docs.
  - Source ZIPs: `[kit-dir:0737c22d]`. The `Files\` ZIPs are zero-filled partial downloads, so don't use them.
  - Earlier header mining: `%USERPROFILE%\Downloads\gdkx-headers`.
- **Rules:**
  - Never run kit binaries.
  - **Never copy kit text** (header lines, doc sentences, sample code, struct declarations) into code, tests, commits, notes, GitHub or shared docs. Use your own words and cite kit paths.
  - Record the kit version with each finding.
  - Prove each finding with our own test.
  - Don't share, upload or re-download the kit.
- **Each finding becomes:** our own unit test, then code on your `exp/codex-*` branch behind a default-off switch, then a run plan for main.

## 5. Publishing (only tested lines; ask the user before the first push)
- **Mangrove (`Marsietiss/Mangrove`, public) gets only scrubbed commits** on its own short history (`pub/0.3.0-dev.1`). **Never push a private worktree.** Replay your tested commits onto the public base instead.
- **Before every push:**
  - Check for names (no game titles or game/console company names), kit text, local paths and emails.
  - Use the repo's noreply identity.
  - Run `git merge-base --is-ancestor <public base> HEAD`.
  - Push only as `rtx5080/*`, crediting source PRs.
  - A mistaken push of the private tree happened once already (HANDOFF-16, "Pushed by mistake").
- **Write commit messages in neutral style from the start:** "title", "console", "card", never product names.
- **Never ship `known-pipelines.bin` / `known-shaders.bin`.**
- **GitHub comments:** factual results, neutral ones too, are welcome. Never merge others' PRs without the user's OK. Read [Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7) (fever308, an active collaborator on the stretch and guardlock) before posting there.

## 6. The biggest problems, ranked, with the GDKX-level rewrite angle

### P1. Severe freezes (3-6 s frames) and see-through ground in 0.3: TOP
- **Facts (HANDOFF-16 + the user, 21:3x):**
  - Cold run, 19:02:32-47 UTC: 3.4 / 5.7 / 4.8 s frames, with prep 30-35 ms, GPU under 0.1 s and no pipelines being made. The time is outside everything we measure.
  - Free RAM 0.7-2.4 GB. The game had 17 GB in RAM and 25.3 GB committed on a 32 GB PC.
  - **During the freezes the ground and objects went see-through**: geometry or files arrived late, not pipelines.
  - 5.9k-21k textures waiting. 158k host texture copies let go (10.4 GB), 25k made again.
- **In progress on main's side; read them, don't redo them:**
  - `tools-victory\freezelog.ps1` + `freezejoin.py` (`FREEZELOG.md`): a per-second logger of hard faults, page reads, disk, commit and GPU memory, joined to `victory.log`. A freeze run with the released ZIP is about to happen; its results go to WORKBOARD.
  - `GDKX-FREEZE-1.md` (Opus agent): the kit's memory model and streaming IO vs our code. It may add `exp/freeze-counters`.
- **Rewrite angle:**
  - A console title assumes resident physical memory, no paging, and IO with bounded latency and async completion. Our layer commits about 25 GB with mirrors, guard pages and host copies.
  - Candidates:
    - (a) a title-memory backend that matches the console memory types and residency without duplicating whole reservations;
    - (b) an async streaming/IO path that follows the console queue, priority and completion contract, so the frame never blocks on a file or decompression.
  - Wait for the logger result (do hard faults or page reads rise before the freezes?) before choosing (a) vs (b). Meanwhile do the kit research and design.

### P2. Frame time about 48-50 ms at the heavy spot, CPU-bound
- **Facts:**
  - The submitting thread spends about 19 ms on copies and refreshes and 14-15 ms waiting for the card (run 184048; rough).
  - fever308's Nsight on a 5090: the card is idle about 64% of each frame; the submit lane is 66-76% busy; the 8 list threads are each under half busy.
  - Lane lock waits are 3-4 ms a frame. Guardlock fix `f0fe2213d` is unproven (`HANDOFF-GUARDLOCK.md`).
  - Designs: `PERDRAW-REFRESH-DESIGN.md`, `PERDRAW-DESCRIPTOR-DESIGN.md`.
- **The 64-lists unlock (about -6 to -8 ms, never measured clean):**
  - At cap 64, characters (NPCs) stretch. Cause narrowed with fever308 ([Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7)): at 64, title bytes are merged into host copies under writes of flights still in the air. That happens in `merge_under_writes` (host.rs ~4405), in mid-size Read-bound buffers (their ids 3631/1502/1523).
  - Gating the title's frame event on card completion of N-1 removes the stretch and the gain, so whole-frame gating is closed.
  - `VICTORY_FETCH_CHECK` ("not what their flight ended with") is a stretch meter that needs only the log.
- **Rewrite angle:**
  - Submission, fence and memory-reuse semantics exactly as the console defines them: when the title may rewrite memory the card still reads, and what it expects of CPU writes.
  - Replace merge-under-open-flights with fence-correct versioning of those buffers.
  - Move order-independent lane work onto the idle list threads.
  - Target: cap 64 clean (FETCH_CHECK low) and -6 ms or better.

### P3. Sky/cloud bug: dark rectangles and cloud holes, plus leaf/power-line flicker against the sky
- **Facts:**
  - The user says it happens only against the sky. It is also in dev.21, so it is not a recent regression.
  - Ruled out: 7f61193d, #996, copy-keep and cascade_alpha.
  - A fix is built but **not run in the game**: `exp/sky-lds` `5fd85e414` (`SKY-LDS-1.md`). Its lane test shows the bug on the 5080.
- **Rewrite angle:**
  - A principled wave64 emulation on a 32-lane card. The kit: a wave64 runs as two 32-lane halves; ballot, mbcnt and readlane span all 64 lanes; permute, DPP and swizzle stay in one half (`GDKX-WAVE64.md`).
  - The same work fixes the 6 refused pipelines: 4 are test-ready, 6b82bc7d needs a fold, 02384a60 has no safe fix yet.
  - Do NOT make upstream's VICTORY_WAVE_FOLDED (#1504) a default. Testers saw 3-5x GPU time and Xid 13 faults.
  - Extend the lane tests in `exp/wave64-tests` (`5a5d3e517`, T3/T4 planned).

### P4. Blocks around characters (16-px blocks, "light staircasing" under load)
- Not fixed. `tile_lists=both` clears them faster. The mechanism is confirmed: 15 of 23 refreshes per frame copy title bytes into GPU tile data.
- `cascade_alpha=skip` is an unproven workaround. See `SHADOW-TILES-1.md` and `STAIRCASE-1.md`. Not yet covered: the `u30` mask and 4 cloud-presence textures.
- **Angle:** how the console's tiled-lighting / culling lists are produced and consumed in a frame. Compare the pass inputs in a good frame and a bad one.

### P5. Low RAM (16 GB AMD tester: E_OUTOFMEMORY in the world load)
- Shared memory 7.7 of 7.5 GB, with 4.5 GB of it unexplained. `exp/lowram-other` (live-byte counter) is built, not run.
- See `AMD-TESTER-2.md`, `TESTER-REPORT-13.md`, `LOWRAM-OTHER-1.md`. Same root as P1: the memory-model rewrite.

### Smaller
- First starts: pipeline waits. See "Numbers" in HANDOFF-16; per-PC book for 0.3.1.
- Green far trees: #1179 `VICTORY_NEUTRAL_UNMAKE`, no verdict.
- Underwater stair steps, and the blue phone screen indoors.
- Remove local build paths from exes.

## 7. Suggested order for Codex
1. Read section 0.
2. Quick win first: run `exp/sky-lds` (`Play-exp-skylds.cmd` vs `-off`) at the heavy spot. The user judges the sky rectangles, the flicker against the sky, and cutscene faces.
3. P1: kit research + design (memory model and IO). Use the freeze logger result when it lands in WORKBOARD. Counters first, then the rewrite.
4. P3: wave64 lane tests T3/T4, then the principled wave64 emulation for the refused pipelines.
5. P2: fence-correct versioning for the merge-under-open-flights buffers (counters first, FETCH_CHECK as the meter), then lane work onto the list threads.
6. Keep going on your own: each step ends in a fix or in dropping the idea, logged.

## (WITHDRAWN 2026-12-10, kept as history) CONFIDENTIALITY (user, 2026-12-03 ~22:3x, standing, overrides earlier publishing habits)
All architectural research is STRICTLY PRIVATE until the user explicitly clears a named item for publication.
Private = zero copy / L0 direct reads / read leases / ARCH-1 canonical backing / ARCH-2 parts / physical-backing coherence and write generations / ring work / copy-back elimination / BAR / formal contracts and Lean models / benchmark results / WORKBOARD, CONDUCTOR, MAX-*, HANDOFF-*, CODEX-*, agent notes / run logs.
- No push of research branches or docs to ANY public place (GitHub Marsietiss/Mangrove and its forks, the CodeFloe Mangrove mirror, releases, gists). Public Mangrove gets only user-cleared GPL feature/fix lines.
- No PR/issue comments, Discord pastes, shared docs or artifact links carrying research or numbers. (Overrides 'upstream reports welcome' and 'git replies at will'.)
- Private places only: Chezzuss/VIctory (private), CodeFloe Marsietiss/VIctory (private), local worktrees.
- Every agent brief says: PRIVATE, no push, no posting.
- Public GPL obligations stay: anything already released keeps its source and attribution.
