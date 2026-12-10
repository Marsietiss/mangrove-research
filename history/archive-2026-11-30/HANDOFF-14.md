# Handoff 14 (2026-11-29, about 16:14 by the PC clock)

Newer than HANDOFF-13.

## START HERE (the user asked for this): read these before doing anything
1. This file.
2. `work\CLAUDE.md`: the standing rules, including "GDK and GDKX references".
3. `work\HOW-MAIN-WORKS.md`: how we work.
4. `work\HOW-WE-MEASURE.md`: how we measure. Use the heavy spot (-2058.00, -5257.83, 5.99), heading 0; don't compare with runs from the old spot (-2111.68, -5490.27, 5.36). The sampler is now tools-victory\sample_spot.py.
5. The last 10 lines of WORKBOARD.md, then the newest scout-applied drop.

Then: run CronList, re-arm both Monitors, check for a running game, cargo, BUILD-HOLD and STOP-RUN, and look for STRETCH-CAP-2.md.

## GDKX: use this kit to the fullest (the user said so more than once)
`[kit-dir]` (kit version 10.0.26100.9661; record it with every finding)
- **Seen at 16:14:** `Files\` holds 2026.10-[kit-dir].ZIP and [kit-dir]. They were NOT opened or checked for completeness: test them first. `complete\` has ZIPs with the same names, but also .part files, `ranges` and `torrent-staging`: don't use that folder.
- **Fullest means the whole kit:** documentation, HLSL docs, samples, headers, libraries' documented behaviour and tools, not only the headers. Earlier work used mostly headers (also Downloads\gdkx-headers), and the refused-2 agent did NOT read the kit's HLSL docs or samples.
- **First step: ONE agent makes an index.** It lists both ZIPs' contents, checks GDKX-FINDINGS.md, GDKX-MINE-1..6.md and GDKX-FRAMETIME-1/2.md so nothing is mined twice, and writes GDKX-INDEX.md: which kit files cover which topic, in our own words, and what has already been used. Check the sizes and free space, then take out only what is needed, into a new empty folder outside every repo and worktree.
- **Then one agent per question (Opus for deep work), starting where it can decide a fix:**
  a. Stretch: submission, fence and memory-reuse rules. When may the title reuse memory, and what does the title expect of CPU writes while the GPU still works? Check every suspect in STRETCH-CAP-2.md.
  b. The six refused pipelines: wave-64 lane layout, LDS/GDS, cross-lane and dispatch rules, from the headers, HLSL docs and samples. This is needed before any change that folds or narrows wave 64.
  c. Low-RAM: the title's memory types, and which of them the CPU really has to read.
  d. Frame time: anything the docs allow us to skip with the same output (only what is not already in the GDKX-FRAMETIME notes).
- **Each finding becomes** our own test and, if it holds, our own code on its own exp branch, with a switch that is off by default until it is proven. If the kit doesn't answer a question, write that down.
- **Running kit tools:** HANDOFF-12 says the user allows running kit files. Check that the file is signed by Microsoft first, run it offline on our own test data only, never on game data that would leave this PC, and never as an installer or with Windows setting changes unless the user agrees.
- **Rules:** treat the ZIPs as untrusted until checked. Don't change, share, upload or re-download the kit, and don't start or seed the torrent. Never put kit files or copied text (headers, samples, docs) into code, tests, commits, releases, write-ups, GitHub posts or the Google Doc. The public GDK is fine too. Main's limit: no downloading of more unofficial kit copies.

## How the user wants it (today)
- Agents do the work; main runs the game, decides and reports briefly. Usage is running low: few agents, short briefs, don't resume big agents (a late message restarted a 265k-token one).
- "Can we get actual results": each step must end in a fix or in dropping the idea.
- Allowed today: make/delete files (look first), git/GitHub, installing PIX (done), clearing old builds (done), agent downloads from official/original sources. Main's limits on that: GDKX = files already here + the public GDK, no unofficial kit downloads; SDK files never in code/commits/releases. No merges of others' PRs without the user's OK, push only tested lines.
- Tell PR authors OUTSIDE our fork what we found, neutral results too.
- Twice the user rejected a tool call only to get a message through ("i didnt stop you", "keep going man"). Read the message that comes with it and follow that.
- The user is studying nearby and can check the picture if really needed. Set the game up first.

## Running now
- GAME: none running. dev.23 run 161109 was closed (force) and its process was gone at 16:16. `stop_session` has needed force=true every time today; then wait until victory-mod17-run.exe is gone.
- Agents: only the stretch trace (opus) was still running when this was written. It writes STRETCH-CAP-2.md and makes exp/stretch-life (worktree build-exp-stretch-life) only if a cause is proven in code; neither existed at 16:14. If its report is lost, look for those first. If there is nothing, start ONE fresh agent with the facts under 'Work in order' item 2.
- Crons (session-only, run CronList first): scout 3da7d32d (:07/:37), doc watch 7b84280f (:22/:52). Doc watch can't run: no Drive connector in this session (doc-watch.txt still at revision 11).
- Monitors (30 min at most): scout-applied armed about 15:58, GitHub about 15:59 (Mangrove, Chezzuss/VIctory, and [trustno1 #996](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/996) #1299 #1802 #1403). Re-arm both.
- BUILD-HOLD and STOP-RUN were clear at 16:14. C: 33.65 GiB free.

## Work in order
1. **7f61193d fix (closest to shipping).** exp/refused-2, 190a4b261 on dev.23 (worktree build-exp-refused2, not pushed), mangrove-exp-refused2.exe 22c0c863, Play-exp-refused2.cmd. Notes: REFUSED-2.md.
   - Run 160712: "host pipeline shaders=[compute 7f61193d...]" is in the log = CREATED in the game. Refused 7 -> 6, none new; no crash, and no matching error lines when checked. Frames looked normal (main looked at two; no user check).
   - Speed there: 50.1 ms median, 50.3 mean @6250 draws (6037-6582), 8.04 us/draw, n 12, no build running. Today's earlier dev.23 numbers are 47.8@6656 and 48.0@6699, but its log lines go 47.2-50.8 @5.9-6.7k. UNDECIDED, see the comparison at the bottom. It was the first start after all shaders were retranslated, and the launcher also saves six shaders. NEXT: run the fix again (warm), then dev.23 again, with the same steps.
   - Not proven: that the game dispatches it, or that the picture changes.
   - Before any push: the full victory-shader suite and the new filter's unit test (neither run yet), with no game running.
   - The other six need WaveSize(64) and the card has 32 lanes (proven by the debug layer). Four of them (407eca66 5e3dd99e 57f1b81d ae0deeaf) get pipelines with VICTORY_WAVE_WIDE_ONLY, output not proven: off until our own lane tests pass. 02384a60 and 6b82bc7d: no safe fix. [trustno1-coder/VIctory-NVIDIA #1504](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1504): not ported (+3369 lines on a base we don't have).
2. **Stretch above 32 lists: ONE more step, then stop.** Read STRETCH-CAP-2.md, then do one targeted test OR one PIX capture. No fixable cause = stay at 32 and drop it. A fix must give a clean picture at 64 first, then at 512; only then measure the gain.
   - Run 155159 (exp/stretch-cap 694dc928, the user watching, stretch spot): cap 64 stretched in EVERY setup: mode 1 + fill set (2 raises), + stretch_fix 1, + stretch_fix 2, mode 2, mode 0 + waits; with all four fill/split switches off: mode 1 (2 runs, the second weaker) and mode 0 + waits (valid, switches checked at the end). Clear again about 5-10 s after going back to 32.
   - STALE stays near 0 while it stretches, so it CANNOT call a fix clean. Skipped splits, dropped marks, card plans and the fill set are not needed for the stretch. NARROW's meaning under fix 2 is not checked.
   - Frame times (counters on, stretched, few 32 samples, NOT a verdict): mode 1 about 45-47 -> 38-41 ms, also with the fill set off; mode 2 and mode 0 + waits about no gain, and they stretch too.
   - Overlap at 16:01:23-16:01:32 (main's mistake): the "waits" test raised at 16:01:38 was really MODE 1 with all four off. The mode 0 + waits + fill-set phase summary has its last 8 s at cap 32; the user's report (16:00:56) came before that. The PIX exe is dated 15:54, so a build may have overlapped the start of the run.
   - Lists in flight (32/64/512) have nothing to do with wave32. 512 was not run today.
3. **PIX is ready, NOT tried.** PIX 2611.19 installed by winget, DLL signature valid, export CaptureNextFrame exists. exp/pix-capture bb1da62b8: built, 5 PIX tests pass. mangrove-exp-pix.exe 3387cb47; Play-exp-pix.cmd (VICTORY_PIX_CAPTURE=1) and Play-exp-pix-off.cmd. See PIX-CAPTURE.md.
   - Unknown: whether it loads in the game, the function's real arguments, whether it can capture or replay our imported title memory, whether Developer Mode is needed (ask the user before changing it). It needs 25 GiB free. .wpix files hold game data: keep them on this PC.
4. **Low-RAM (AMD RX 7800 XT, 16 GB RAM tester).** AMD-TESTER-2.md (log 12), TESTER-REPORT-13.md (log 13), LOWRAM-OTHER-1.md.
   - Both runs died in the world load with E_OUTOFMEMORY. Log 13: 753 MB RAM free, shared 7747 of 7491 MB, windows 3.1 GB, unexplained 'other' 4.5 GB, card 6.3 of 15.4 GB, device alive. Exit 0x887A0005 is hardcoded in our failure path: NOT a removed device.
   - Log 13 started 15:53:52 our time, about 5 min after main gave the user the reply. Workers went 8 -> 2 and menu RAM was higher, so they probably tried our steps (not proven), and it still died. There are still 8 extra workers. The user thinks they use the 16 GB launcher. Main's newer reply (in chat only) asks just for the launcher name; the one in TESTER-REPORT-13.md is older.
   - exp/lowram-other b011d8660 (VICTORY_OTHER_COUNT=1, default off, based on exp/lowram-21 3b45cfdf0): counts live bytes. UNBUILT, tests not run. Build it, run its tests, then check it here with a sim launcher (Play-exp-lowram21-sim.cmd is the model), then plan ONE tester run. The simulation can't reproduce the crash or the AMD driver (the user's point, and LOWRAM-3.md agrees), so it is only a safety check.
   - Pipelines/driver memory as a cause: unknown. No fix yet. "Drop the frame when Close fails" is not proven safe. The fixed exit code should show the real error, and reports should name the build. [trustno1-coder/VIctory-NVIDIA #2461](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/2461): parked (its base #1226 is not in dev.23).

## GitHub
- Posted: [Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7) comment 7256761101 (waits are skipped when a card plan works, -5.8 ms not proven, PIX notes, and a question about fever308's mode). [trustno1-coder/VIctory-NVIDIA #996](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/996), #1299, #1802, #1403.
- **Owed on PR #7: run 155159's results** (we promised them even if inconclusive), including that mode 0 + waits stretches too, STALE misses it, and the overlap. We can add that CaptureNextFrame is now confirmed as an export of the installed DLL; its arguments and the version-sort note are not checked.
- Held: #1714 (texback_same flashes, cause not separated; keep it off), #1407 (no off comparison). Drafts and reasons: OUTSIDE-FINDINGS-1.md (the posted texts were reworded).
- Scout 1541 is handled. [trustno1-coder/VIctory-NVIDIA #2497](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/2497) is TEST-FIRST, later.
- Scout 2026-11-29_1614 (13:41Z-14:11Z): main read only the scout's report; its picks are NOT checked against our code. The next window starts at 14:11Z. Numbers are trustno1-coder/VIctory-NVIDIA unless another repo is named:
  - #2001 comments (RTX 3060 and 5070 Laptop, 829188e): 407eca66, 5e3dd99e and 6b82bc7d now translate with #1504's fold; 02384a60, 57f1b81d and ae0deeaf are not confirmed. Our port is still blocked by the missing base, and the picture is not proven.
  - #2499 (RTX 3070): a one-frame stretched skinned triangle in about 4 of 50 frames, no cause yet. WATCH, not shown to be our bug. #2542 (keep() on bound RT/DS textures, ours at draw.rs:1708): cheap TEST-FIRST, weak link to our stretch.
  - #1298 comment (Linux/Proton RTX 5090): COPY_BACK 5.5 -> about 23 ms between two mains. Check our own COPY_BACK numbers before porting anything.
  - Low-RAM: #2520 (157 pipelines out of memory with 7.6 GB in shared memory), #2538 (big lifetime rework, SKIP for now) and the issue [Marvisak/VIctory #1226](https://github.com/Marvisak/VIctory/issues/1226) (not the same as [trustno1-coder/VIctory-NVIDIA #1226](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1226)). Reports only, no proven fix for us.
  - No replies to our comments; fever308 has not answered our question on PR #7 yet. NOT CHECKED: avatarmanz/VIctory-7900XTX, avatarmanz/cool_fox, Vice-Tay/VIctory-NVIDIA and Fayberr/VIctory (404; Fayberr/Victory-United was checked), codec-d/cool_fox (not retried). It used the events API only, which lags, so quiet forks are not proven quiet.

## Tools (tools-victory)
- `stretchrun.py`: phases control,raise1,back32,raise2,mode2,fix,waits; `--fix 1|2`, `--set fill_on_card=0,...`, one-copy lock (port 47899), INVALID check at the end of each hold, always restores. `stretch_side.py` runs it with clips and J/L nudges.
- NEVER wait for a script by searching its output for "exit code" or "RESTORE": copied old lines matched and two copies overlapped, and the task system adds its own last line. Check the process list and the live switch values instead.
- `cap.py [count] [every 1-8]` = the game's own frame. Do NOT use the MCP screenshot tool: it copied the user's browser (both files deleted). press_keys goes only into the game.
- `wait_port.py`, `wait_world.py`, `sample_spot.py <n> <settle>` (heavy spot, J/L, stops if the player moved, flags builds), `frames.py` (its time windows are only for run 155159).
- Start: wait_port.py -> gray screen -> Enter -> wait_world.py. The stretch run was already in the world before Enter, so look at a frame first. If he is in the car: F, wait 6 s, then teleport. Set the clock to 12.
- The shell's working directory has drifted into build-exp-stretchcap: use absolute paths.

## Other
- Cleanup: about 10.3 GB of cache-coolfox shaders/images and xcl-next\target\debug deleted. Three small cache files are locked ("Access is denied"). build-0.2.0-dev.6\target is the SHARED build target: keep it.
- Run log database rows are owed for 155159, 160712 and 161109 (not checked: 150637, 152127). The Google Doc has none of today's results.

## dev.23 baseline result (run 161109)
| build (run) | median | mean @ mean draws | range of draws | us/draw | prep median |
|---|---|---|---|---|---|
| dev.23 (161109) | 51.0 ms | 51.0 @ 6642 | 6416-6976 | 7.68 | 29.3 ms |
| 7f61193d fix (160712) | 50.1 ms | 50.3 @ 6250 | 6037-6582 | 8.04 | 29.8 ms |

Same spot, clock 12, J/L before each sample, n 12 each, no build running during the samples. One launch each, the fix first.
- The fix's mean is 0.7 ms lower, but with 6% fewer draws. Per draw it is about 4.7% higher. Part of a frame's time doesn't grow with the draws, so that alone doesn't prove a slowdown.
- Today's earlier dev.23 run was about 48 ms @ 6.7k, so separate dev.23 launches differed by about 3 ms.
- In the dev.23 run he got out of a car first, so the scene may differ a little. Other agents were also working on the PC.

**VERDICT: NOT DECIDED.** No sign of a large slowdown, no proof of a gain, and a small cost is not ruled out. Run both builds again before deciding, with the scenes as alike as possible.
