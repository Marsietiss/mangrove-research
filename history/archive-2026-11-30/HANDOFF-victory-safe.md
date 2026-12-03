# Handoff — VIctory on the RTX 5080: get through "Gone Fishing" to a save (2026-11-25 19:55 local)

Written by Claude Code (Claude Fable 5.2) for the agent taking over. It replaces `HANDOFF-victory-crit.md` and
`HANDOFF-victory-f851.md`. The team log is `work\OUR-PROGRESS.md` (entries 18:00, 18:25, 18:55 are this session's; nothing
after 18:55 is logged there yet — this file is the record). Scout: `work\SCOUT-INTEL.md`, `work\scout-applied\*.md`.

All paths below are under `W`.

## UPDATE 20:50 (taken over by another Claude Code session) — read OUR-PROGRESS.md entry "20:45" first
- **A warm shader cache makes the water flat** (same exe: waves with shaders translated anew, flat with them loaded from
  `shaders\`; four runs, cause unknown). "Its shader cache keys equal fx-0b00's, so cache-9376 is already warm" below is
  therefore bad news, not good: `Play-safe.cmd` now deletes `cache-9376\shaders` at each start and sets
  `VICTORY_RECHECK_OWN_BYTES=0`. Do not pre-warm with `translate --warm` before a picture check. Check runs use
  `AUTO_CACHE=...\bvh-runs\cache-coldshaders` with its `shaders\` folder emptied first (pipelines\ and images\ stay).
- The user is playing `Play-safe.cmd s` since 20:39 (run 203925); `watch-saves.ps1` copies the save folder on change.
- Next build: branch `fx-0b00-batch1` in worktree `victory-fx-0b00-bis` (launcher `Play-batch1.cmd`) = fx-0b00-safe +
  guard-page copy fix + FX #868 follow-ups + #1044 + UP #2694 + #1031 + #1014 + #1043 (hand-merged). Type-checked, not
  run. PR triage with pick order: `PR-TRIAGE-fx-0b00-safe.md`. **The user wants one check run per substantial batch,
  not one per change.**

## What the user wants, in their words
- "we need to get past the mission asap" — the boat mission ("Gone Fishing") and the drive after it, to the game's own
  save. "we are the farthest ahead": nobody else has a save past this point, so no borrowed save.
- "dont go backwards", "stack the findings on the build that worked": **no regressions.** Nothing goes to the user as
  "working" unless that exact exe + launcher was seen working in the boat scene.
- They are frustrated; today cost them an 84-minute session with no save. Be exact about what is verified and what is not.
- Never close their running game. One game at a time. They play Series S mode (`s`).

## State of the save (important)
- The game's save slot `bvh-runs\data-9376\7952987A\saves\...\SARC0015~...\v2` was last written **10:57 today = before the
  boat**. The 18:10–19:35 session (boat mission done, the drive done, into a plane/chase part) wrote nothing and ended in
  a crash. The game saves only at mission end; mid-mission checkpoints are in memory only.
- Whether the title tried to save and failed is unknown (the save module logged nothing). The new builds log
  `the title submitted a game save container=… result=…` (seen working: `container=Player … result=0x0`).
- Zips for others: `handoff-zips\save-before-boat.zip`, `save-current-20261125.zip` (same point).
- Watch the save folder during any play session and copy it when it changes (the user asked for this).

## Builds — what is true of each
| Worktree / launcher | What it is | Status |
|---|---|---|
| `victory-fx-0b00\Play-0b00.cmd s` | fx-0b00 a517d00c = fork 0b0074e + our base stack + boat fix | **Known good picture**: water, boat, far trees right (user, live, 18:14). No face animation. Ran 84 min into the world, then crashed (below). |
| `victory-fx-0b00-safe\Play-safe.cmd s` | branch `fx-0b00-safe` 60ce5d0 = a517d00c + 18 commits, **shader crate byte-identical to a517d00c** (`git diff a517d00c -- crates/victory-shader` is empty) | **Built 19:48/19:49 (release + diag), NEVER RUN.** This is the intended next play build. |
| `victory-fx-0b00-crit\Play-crit.cmd s` | branch `fx-0b00-crit-no976` b6d3499 (tex + #927 follow-ups + #1002 + … + 5 off switches) | **Do not give to the user.** Boat check 194229: water has waves, but the scene is dark, the white boat console is black, glitter on skin/beard/legs, blue rectangles in the sky. |
| `victory-fx-0b00-next`, `-tex`, `-wave`, `-perf`, `-nv` | everything from 5eeee64 on | Bad: flat water, green blocks for far trees, textureless particles. |

`fx-0b00-safe` commits over a517d00c (all outside the shader translator): 8 XMA/audio hang fixes (from FX #959), FX #932
(dynamic descriptor run across the search cursor, 2 commits), FX #1023 (textures with mips mapped between uncommitted
ends), FX #1005 (xmem::unmap tells the GPU side after unmapping), FX #999's guard commit (texture copy-back skips writes
into title memory that was freed/remapped) + our fix keeping the copy-back ON by default and `title_span`, a log line per
game save, upstream #2648 + #2649 (BCPack decoder), and the texture re-check own-bytes fix (hand port from FX #995).
Its shader cache keys equal fx-0b00's, so `bvh-runs\cache-9376` is already warm for it (the user's 84-min session).
Not in it on purpose: #927 (faces), #1002, #895, #907, #914, #913, #846, #837 follow-up, #976, #956, #896, #785, #860, #917.

## ADDED 19:58 — rainbow blocks on a face seen while `auto-safe-check` (195439) was running
The user sent a screenshot of a police officer's face covered in red/blue/yellow rectangles (block-compressed texture
decoded from wrong bytes), taken about when run `bvh-runs61125-195439-auto-safe-check` (fx-0b00-safe diag exe) was at
frame ~1700. I did not confirm which run it is from — ask. If it is from the safe build, its shaders equal fx-0b00's, so
it is texture data, not the face fix. Two candidates, tell them apart before the user plays:
1. **The two BCPack decoder commits I added (710e690, 1cf165f = upstream #2648/#2649) are unverified here.** If they
   mis-decode this title's data, textures come out as garbage blocks. Test: `git revert` both on fx-0b00-safe, rebuild,
   rerun the check; if the blocks are gone, leave them out.
2. Fork issue #821: a shader reads a bindless texture slot before the queue has filled it (the user saw rainbow faces
   "sometimes" on earlier builds without these commits). Then it clears within the shot; the reported workaround is
   `VICTORY_TEXTURE_STAGE_MB=768` + `VICTORY_TEXTURE_STAGE_MS=1000` (Play-safe.cmd does not set them).

## Do next, in this order
1. **Boat-scene check of `fx-0b00-safe`** (5.5 min, GPU must be free, start no build while it runs):
   ```bash
   cd <work>; W=$(pwd -W)
   AUTO_PLAY=1 AUTO_EXE="$W\\victory-fx-0b00-safe\\target\\diag\\victory.exe" AUTO_CACHE="$W\\bvh-runs\\cache-9376" \
   AUTO_WIDE="6871d6e4b3ac9a10,926c46bab3b86bd6,369cbe906ea72764,2cc4c197ee29e291" \
   AUTO_FRAMES="2200,2300,2400,2500,2600,2601,2602,2603,2604,2605,2700,2800" \
   powershell -NoProfile -File victory-fx-9376/run-timed3.ps1 -Name safe-check -Console s -Seconds 345
   ```
   It ends by being stopped at the time limit (`exit -1` in exit.txt is that, not a crash; a crash logs
   `unhandled exception`). Look at `frames\frame-2400…2800.png`: the boat console must be white and the scene sunlit like
   `bvh-runs\20261125-155447-auto-fx-0b00-nowidewater\frames\frame-2200.png` / `frame-2400.png`, water with waves, no
   glitter on skin. (The diag exe's cache key differs from release's by one byte; the first diag run may translate.)
   One start in two crashed 40 s in (run 194030, title +0x2215c35 write to 0, before the first frame; the rerun was
   fine) — if that happens, just run it again and note it.
2. If good → start `victory-fx-0b00-safe\Play-safe.cmd s` for the user (`Start-Process cmd.exe -ArgumentList '/c "…\Play-safe.cmd" s'`),
   watch `bvh-runs\<time>-fx-0b00-safe-play\victory.log` and the save folder. If not good → the user plays
   `Play-0b00.cmd s` (known picture) and you bisect the 18 commits with the same check.
3. **Speed**, only after 1–2, one switch per check run, comparing the frame line (`N fps, … copying back …`) and frames:
   `VICTORY_SKIP_WC_BACK=1` (fork reports −11…−20 %, 22.6 min clean on an RTX 5080), `VICTORY_ASYNC_SUBMIT=1` +
   `VICTORY_QUEUE2=1` (fork README: copy-back wait 125 → 7 ms; RTX 5080 report FX #921). Copy-back was 95–165 ms of
   each ~250 ms world frame. Also `VICTORY_TABLED_SKIP_FRAMES=2` is set in the launchers and the fork says it costs
   132 → 166 ms; it was set against ground blinking — test before removing. Do not add `VICTORY_INDIRECT_WINDOW=1`
   blindly (faster, but reported to cut hair and has lost the device).
4. Ask the user to free RAM before a long session (see below). Keep C: above 20 GB free.

## What the 84-minute session showed (run `bvh-runs\20261125-181040-fx-0b00-play`, Play-0b00, Series S)
- 18:15–19:08: world at 4–5.5 fps (≈45 ms preparing, 95–120 ms GPU, 70–95 ms copy-back), ~100 draws/frame dropped.
- 18:28 `no free dynamic descriptor slots: a table is not made n=22` → a draw dropped (FX #932 is in safe).
- 18:38 `textures picked by index: the card has no room for more; they wait` (card ~9.7–10 GB in use of a 13.5–15.2 GB
  budget); 12–27 thousand texture slots waiting for the rest of the run; 477 GB of textures uploaded in all.
- 18:44 `host pipeline refused … Not enough memory resources (0x8007000E)` for compute 7f61193d2c0e5f22.
- From 19:10: depth twins alive 36 → 294 in 25 min (11 for the first half hour — looks like a leak or a scene with many
  shadow maps, **not investigated**), dropped draws 100 → 2,600/frame "without a host pipeline" and ~1,000 indirect.
  The user: "game is breaking down completely".
- 19:35:09 crash: 0xC0000005 in the title, two job threads reading non-canonical pointers (VCRUNTIME140 memcpy from
  0x8855e81a4dd7995a; title +0x8f92a), callers title +0x26777d5/+0x2677819 ← +0x256fb83 ← +0x221c29c. Title crash log
  `bvh-runs\data-9376\7952987A\temp\victory-20261125-193509-40664.crash.log`: frame 18727, SRL
  `int_chase_INT_CHASE_EXT_RS1_min` in Prestream, Game Physical 1.28/1.34 GB, Pool 267/270 MB, console type Lockhart.
  Suspects, none proven: stale texture copy-back writes into freed title memory (guard now in safe), BCPack decode
  errors in streamed data (fixes now in safe), memory exhaustion.
- The 16,384 calls to device methods 0x1c8/0x218 (`a pipeline creation method that is not implemented`) are NOT the
  cause of the drops: fork issue #113 found the title falls back to its normal path.
- 461 `a texture picked by index changed after its upload … uploaded again`. Note the candidate check still logged 201
  of these in 5.5 min with the own-bytes fix, so most are probably real changes; the fix is small and stays, but do not
  credit it with fixing flicker.
- Seven compute programs never run: 5dc3b25986622949, 6f225b641c5b0708 (water volumetrics, left out of
  VICTORY_WAVE_WIDE_ONLY on purpose: they draw black rectangles), a10179ab7eda0dc3, 02384a60fda6f2d0, 6b82bc7d22016cb5,
  2da4beb386509b77 (refused E_INVALIDARG), f133e35efed2a48a (does not translate).

## Regressions between fx-0b00 and fx-0b00-next: what is established
Method: dump the emitted DXIL of the 3,487 programs the boat scene and first world area use with two exes and compare
(scripts in the old session scratchpad, see Tooling). fx-0b00 vs candidate:
- 1,060 programs differ with only `QUAD_READS=0 NAN_GUARD=stores`; 563 with `+HELPER_OWN=0 COHERENT=0`; **55** with
  `+EARLY_DEPTH=0` (face network + head program = #927, cascade shadows = #1002, two LDS programs = #913, ray-tracing
  programs = #846, light probes / ps_light_proxy / water GenerateTiles = #927 follow-up).
- With those five switches the water had waves again (check 194229) → the flat water comes from one of
  #895 (quad reads / helper lanes), #907 (early depth), #914 (coherent views), #837 follow-up 45c5924 (NaN guard off
  typed stores), or #976. **Which one is not known.**
- The same check was dark with black boat and skin glitter → comes from the 55: #1002 or #913 (lighting), #927 +
  follow-ups (glitter / "rainbow faces"). **Which one is not known.** The #927/#1002 author confirmed both on an RTX 5080
  in Series X mode; the user runs Series S.
- Glittering eyes and hair sparkle are there with fx-0b00-equal shaders too (user screenshot of the cutscene before the
  boat) → base behaviour, not from the picks. Unexplained; `ped_standard_eye:CS_RaytracingResolve` and fork issue #821
  (bindless slots read before they are filled) are the two leads.
- Earlier wrong leads, do not repeat: the #956 recheck switches do not kill the water; #976 is only a timing suspect.
- To bring faces back later: on `fx-0b00-safe`, add #927 alone, check; then its follow-ups; then #1002; one per run.

## Machine and rules
- 31 GB RAM. With a game running: game 17.8 GB, the rest ~12 GB (Game Bar background recording 2.2 GB, Photos 1.6,
  ChatGPT 1.6, Legcord 1.5, VS Code 1.0, Chrome 0.9, Antigravity 0.9, Spotify/Steam/Copilot/NVIDIA overlay 2.4);
  commit 46–56 of 56.7 GB. C: was at 0.47 GB free at 17:40 (page file could not grow → "memory allocation failed"
  aborts, Explorer hung); now ~41 GB free. `target\debug` folders are safe to delete; **never delete `work\ext` or
  `work\xcl`** (git stores; both were lost in the user's cleanup today and rebuilt — old hashes of unpushed branches in
  older notes no longer exist). Backup bundle: `victory-branches-backup-20261125.bundle` (includes fx-0b00-safe).
- VIctory and forks are GPL-3 (code may move between them, with credit); XCL is GPL-2.0-only (facts only). No game data
  in commits. Push only to Chezzuss/VIctory as `rtx5080/*`, only tested lines; nothing was pushed today.
- No cargo builds/tests during an unattended scripted run (they slow loading; the scripted keys then miss the menu).
- Keys: A = LShift/Enter, B = R/Backspace, X = Space (on-foot layout only), `G` toggles on-foot/vehicle layout,
  planes are flown in the on-foot layout (WASD = left stick, mouse buttons = triggers, Tab/Q = LB/RB).

## Tooling
- `victory-fx-9376\run-timed3.ps1` → `Run-auto3.cmd`: unattended diag run, loads `bvh-runs\saves-preboat` by scripted
  keys into `bvh-runs\data-auto`; `AUTO_PLAY=1` = the Play launchers' switches (no indirect window). Env: AUTO_EXE,
  AUTO_CACHE, AUTO_WIDE, AUTO_FRAMES, AUTO_SAVES; any VICTORY_* set before the call passes through. With a warm cache the
  cutscene before the boat is at frames ~1800–2400, the boat at ~2400–2900.
- Cache warm-up for a translator change: `victory.exe translate --warm <hash file> --jobs 6` with VICTORY_GAME_DIR,
  VICTORY_CACHE_DIR, VICTORY_HOST_WAVE=32, VICTORY_VIEW_LIMIT=999999 and the launcher's translator switches (~2 min).
- Scratchpad of this session (may be cleaned up; copy what you need):
  `%USERPROFILE%\AppData\Local\Temp\claude\8ceceadde3993202\422333e8-c2d5-4c54-a36b-4f0fef4938b7\scratchpad\` —
  `dumpdiff.sh` (shader dump of a build), `names.txt` (26,503 shader hashes → names), `warm-hashes3.txt` (3,764 hashes),
  `blink.py` (flicker between consecutive frames; a scene cut reads as flicker — 2604→2605 in check 194229 is a cut),
  `tl.py`, dumps `dump-good` / `dump-cand`.
- Launcher switches of Play-crit.cmd beyond Play-0b00's (for reference only): the five off switches,
  `VICTORY_TEXTURE_STAGE_MB=768`, `VICTORY_TEXTURE_STAGE_MS=1000` (FX issue #821; untested for effect).

## Other open items
- Chezzuss asked how the black stepped shadow at the prison window was fixed: answered "most likely FX #834
  (0ac1a8f6 on rtx5080/fx-0b00-next), not A/B'd"; the user said no prison run for now.
- XCL (`work\xcl`, `work\xcl-next`): re-cloned from the user's fork; `xcl-next` holds everything after the last push as
  uncommitted changes (47 files). Parked.
- Memory notes for Claude sessions: `…\.claude\projects\…-work-xcl\memory\` (`no-regressions-verify-first`,
  `git-stores-rebuilt-2026-11-25`).
