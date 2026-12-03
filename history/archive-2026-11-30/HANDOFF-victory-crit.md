> **SUPERSEDED 2026-11-25 19:55 — read `HANDOFF-victory-safe.md` instead.** Statements below may be wrong now.

# Handoff — VIctory play line, candidate `fx-0b00-crit-no976` (2026-11-25 ~19:00 local)

Written by Claude Code (Claude Fable 5.2). Replaces `HANDOFF-victory-f851.md` (stale). Read this, then the tail of
`OUR-PROGRESS.md` (entries 18:00, 18:25, 18:55) and the top of `SCOUT-INTEL.md` / newest `scout-applied\*.md`.

## Rules that still apply
- VIctory and its forks are GPL-3 (code may move between them, with credit); XCL is GPL-2.0-only (facts only).
- Never commit or publish game data. Push only to Chezzuss/VIctory as `rtx5080/*` branches, and only tested lines.
- **One game at a time** (31 GB RAM; commit reaches ~56 GB). Check `tasklist | grep -i victory` first. Never close the
  user's game. No builds or tests while an *unattended scripted* run is going (they slow loading and the scripted keys
  miss the save menu — run 175820).
- **Disk: keep C: above ~20 GB free while a game runs.** At 0.5 GB free the game aborted with "memory allocation of N
  bytes failed", Explorer hung and cargo failed (17:40–17:50). `target\debug` folders of old worktrees are safe to delete.
- **Never delete `work\ext` or `work\xcl`** (the git stores; both were lost in the cleanup and rebuilt — memory note
  `git-stores-rebuilt-2026-11-25`). Backup bundle: `work\victory-branches-backup-20261125.bundle` (stale for crit-no976).
- The user's rule after today: **no regressions.** Nothing goes to the user until it was seen working in the boat scene.

## Builds
- **Good baseline: `victory-fx-0b00\Play-0b00.cmd s`** (fx-0b00 a517d00c): water, boat and far trees right (user, live,
  18:14). No face animation. The user is playing this toward the open world.
- **Bad: everything from fx-0b00-next 5eeee64 on** (next, tex, wave, perf, nv, crit 820291b): flat water, green blocks
  for far trees, textureless particles.
- **Candidate: worktree `victory-fx-0b00-crit`, branch `fx-0b00-crit-no976`**, launcher `Play-crit.cmd [s]`. = fx-0b00-tex
  cff082d + FX #927 follow-ups (rainbow skin) + FX #1002 (cascade shadow stair-steps) + 820291b (texture re-check own
  bytes) + reverts of FX #976 and its fit + FX #1005 + FX #917 (VICTORY_AMBIENT, off) + FX #932 + FX #1023 + four off
  switches. **Not yet run in the game.** Release and diag exes built; cache `bvh-runs\cache-9376` warmed for its switches.
- Launcher switches that make its shaders equal fx-0b00's (3,432 of 3,487 programs byte-identical; the 55 others are the
  intended face / shadow / sync fixes): `VICTORY_QUAD_READS=0`, `VICTORY_HELPER_OWN=0` (FX #895), `VICTORY_NAN_GUARD=stores`
  (FX #837 before 45c5924), `VICTORY_COHERENT=0` (FX #914), `VICTORY_EARLY_DEPTH=0` (FX #907). Plus
  `VICTORY_TEXTURE_STAGE_MB=768`, `_MS=1000` (FX issue #821).

## Next steps, in order
1. When the user's game is closed: boat-scene check of the candidate, exactly as the launcher runs it:
   `AUTO_PLAY=1 AUTO_EXE=...\victory-fx-0b00-crit\target\diag\victory.exe AUTO_CACHE=...\bvh-runs\cache-9376
   AUTO_WIDE=<the four water_shading hashes> AUTO_FRAMES="2300,2400,2500,2600,2601,2602,2603,2604,2605,2700,2800"`
   plus the seven switches above, `powershell -File victory-fx-9376\run-timed3.ps1 -Name crit-check -Console s -Seconds 330`.
   Look at the frames: waves on the water (compare `bvh-runs\20261125-155447-auto-fx-0b00-nowidewater\frames\frame-2200.png`),
   far trees not green blocks, and `scratchpad\blink.py <frames> 2600 2605` for the ground flicker.
2. If good: start `Play-crit.cmd s` for the user. If the water is still flat: the cause is in the GPU/HLE crates
   (list in OUR-PROGRESS 18:55 method; commits a517d00c..HEAD touching victory-gpu), bisect those.
3. Then turn the five switches back on one at a time (warm the cache for each with `translate --warm`, one boat run
   each), EARLY_DEPTH first. Whatever breaks the water or trees stays off and gets reported on its fork PR.
4. Open: glowing eyes (probe with `VICTORY_AMBIENT=0.6`), ground flicker (also on fx-0b00; "no free dynamic descriptor
   slots" drops at 18:28 → FX #932 is in the candidate), speed (fork main 465b94f: 10.3 fps; FX #995, #868).
5. Push the candidate to Chezzuss as `rtx5080/fx-0b00-crit` once the user has played it; refresh the bundle.

## Tooling
- Unattended runs: `victory-fx-9376\run-timed3.ps1` → `Run-auto3.cmd` (as Run-auto2 plus `AUTO_PLAY=1` = no indirect
  window/keep, like the Play launchers). Default keys load `bvh-runs\saves-preboat`; boat scene ≈ frames 2200–2800 with a
  warm cache. Env passes through (set the VICTORY_* switches before calling).
- Cache warm-up: `victory.exe translate --warm <hash file> --jobs 6` with VICTORY_GAME_DIR, VICTORY_CACHE_DIR,
  VICTORY_HOST_WAVE=32, VICTORY_VIEW_LIMIT=999999 and the launcher's translator switches (~2 min for 3,500 shaders).
  Hash file: `grep -o "hash=[0-9a-f]\{16\}"` over the runs' logs.
- Shader comparison between two builds: session scratchpad `dumpdiff.sh` (VICTORY_EMIT_DUMP + VICTORY_TRANSLATE_ONLY +
  `translate --list`), then byte compare and `dxc -dumpbin`. `names.txt` there maps all 26,503 shader hashes to names.
- Save zips for others: `work\handoff-zips\save-before-boat.zip`, `save-current-20261125.zip`.
- Keys: B = R / Backspace; X = Space (on foot only; G toggles the vehicle layout); A = LShift / Enter.

## Other state
- XCL: `work\xcl` re-cloned from the user's fork; `xcl-next` holds everything after the last push as uncommitted changes
  (47 files). Parked.
- Chezzuss asked how the black stepped shadow at the prison window was fixed: answered FX #834 (0ac1a8f6), unproven; the
  user said no prison run for now.
