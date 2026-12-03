> **SUPERSEDED 2026-11-25 19:55 — read `HANDOFF-victory-safe.md` instead.** Statements below may be wrong now.

# Handoff — VIctory play line `fx-f851` (2026-11-25 ~14:55 local)

Written by Claude Code (Claude Opus 5.5) for the next instance and helper agents. Read this, then the tail of
`OUR-PROGRESS.md` (team log; Codex also writes there) and the top of `SCOUT-INTEL.md` (live scout brief, ~10 min sweeps).

## Rules that still apply
- Licences: VIctory and its forks (fxceless/victory-fork, Geckomacabre/vx-layer, klbf-lab, VIcky, victory-amd, JMAN730) are
  GPL-3 → code may move between them. XCL (ivall/xcl, our xcl-frontier) is GPL-2.0-only → facts only, both directions.
- Never commit/publish game data. Nothing is pushed; all branches are local. Don't push unless the user asks.
- **Memory is tight (31 GB RAM)**: one game instance at a time. Codex (another agent) also starts unattended runs; check
  `Get-Process victory` before launching. A run of mine was killed by Claude Code for low memory while two games ran.
- Never edit a `.cmd` file while cmd.exe is executing it (cmd re-reads it; it once launched a second game on the same saves).
- The user's save folder `bvh-runs\data-9376` is backed up per launch to `bvh-runs\data-9376-backup\<time>`.
  Fixed "before the boat" save: `bvh-runs\saves-preboat` (unattended runs copy it into `bvh-runs\data-auto`).

## Where things are
- **Play line:** worktree `work\victory-fx-f851`, branch `fx-f851`, HEAD `ea1fcda`.
  Base = fxceless/victory-fork `f85101b` ("Frame rate, second night"). On top, in order:
  FX #51 #196 #702 #768 #783 #812 #188 #827 #805 #809 #154 #837, upstream #1529 (keyboard+mouse, `cd60b92`,`b4d4ac3`),
  our XGameSave fix (`104fac0` → `f70b6e8`), #695 + our `47aac6b` (VICTORY_WAVE_WIDE_ONLY reaches the cache translation),
  #834 (dispatches >65,535 groups) + `8104700` (fitted to f85101b; fixed a merge bug that ran 65,535 extra groups),
  `64c4bbd` VICTORY_HEAP_UAV_BACK (opt-in), `76cba13` VICTORY_COPY_AFTER (opt-in),
  vx-layer `0f7b2bd` (VICTORY_READ_WATCH diag) + **`eee5667` texture copy-back = THE BOAT FIX** (on by default),
  FX #868 (VICTORY_CENSUS / VICTORY_SKIP_WC_BACK, opt-in), FX #864 (indirect window lane order; resolved with #834).
  Tests on ea1fcda: victory-gpu 171 passed / 0 failed / 5 ignored (one test, warp_budget_saturates…, fails when run
  alone also on plain f85101b — order-dependent upstream), victory-shader 218/0/3, victory-hle 117/0.
- Exes: `victory-fx-f851\target\release\victory.exe` (user play), `target\diag\victory.exe` (scripted runs).
- **User launcher:** `victory-fx-f851\Play-f851.cmd [s]` (s = Series S, the fast mode). Uses data-9376 + cache-9376.
  INDIRECT_WINDOW is commented out there (untested on this build).
- **Unattended runs:** `victory-fx-9376\Run-auto2.cmd <name> <s|x>` via `victory-fx-9376\run-timed.ps1 -Name <n> -Console s -Seconds <n>`
  (starts Run-auto2.cmd hidden, waits, stops the game; refuses if a game already runs). Env it honours: AUTO_EXE, AUTO_CACHE,
  AUTO_WIDE (overrides VICTORY_WAVE_WIDE_ONLY), AUTO_FRAMES (capture list), VICTORY_KEYS (scripted keys
  `sec:Key*holdSeconds`; menus `20:Enter,35:Enter,50:Right,50.65:Enter,65:Enter,90:Enter,120:Enter` load the pre-boat save;
  then `240:G` = vehicle key layout, `W*25` = throttle). Warm cache: boat gameplay ≈ frames 2600–5600, ~5–9 min.
- Older lines: `victory-fx-9376` (branch fx-9376-heads, previous play line, target-next/target-diag),
  `victory-fx-2119-play` (2119b0e + mouse + save fix), `victory-jd-amd` (JoshuuDev/victory-amd, test only).

## What was found today (details in OUR-PROGRESS.md)
1. **Boat ("Gone Fishing") sinking — FIXED.** The ocean passes write a 256x256 R32_FLOAT height map and an R32G32
   displacement map that the title's CPU samples directly (console shared memory); nothing in victory-gpu copied
   GPU-written textures back (`victory_formats::texture::tile` was never called). vx-layer eee5667 copies them back.
   Verified unattended (run `bvh-runs\20261125-132509-auto-texback`) and live by Codex and by the user.
   Ruled out on the way: copy-back defaults, #834 cut dispatches, NaN in sim (FX #837), shallow-water lookups
   (`ShallowWaterSimCS_ResolveHeightLookUps`), heap-UAV write-back, submission-time buffer copies.
2. XGameSave: a newest container version without its manifest swallowed every later save (first-run screens each launch).
   Fixed + test (`104fac0`).
3. Speed (RTX 5080, Series S): ~7.3 fps in the boat scene on fx-f851 with no speed switches (diag build);
   copy-back ~65–70 ms and GPU ~70 ms per frame now. FX ISS #912: the whole README switch set together was 3× slower than
   `RELAY=2 + INDIRECT_WINDOW=1` alone — A/B switches one at a time.
4. title +0x23cf683 "write to 0" = the title's own fatal stop (FX #827: stale descriptor skip window or memory pressure) —
   also relevant to our XCL GTA runs.

## Open work, by priority (user: "boats work! now the rendering")
1. **Rebase onto fxceless main `0b0074e`** (a253706 "third session": 6.0→8.9 fps with INDIRECT_WINDOW on a 4070,
   VICTORY_DRIVER_WATCH auto-disables windows before device loss; 0b0074e copies-in-place fix, fast cores) and add
   **FX #911** (64 KiB CBV cap — RTX 50-series 0x887A0001 device removals). PRs #911 #913 #914 #916 are based on a253706,
   so they conflict with fx-f851 as a block: start a new branch from fxceless main and re-apply our stack (as fx-f851 was
   built from f85101b). Being done by a helper agent → branch `fx-0b00` in worktree `work\victory-fx-0b00`.
2. **Rendering:**
   - Water rectangles: Codex is on it (80x46 scattering/transmittance textures from clear 08055d95 + tiled volumetrics
     5dc3b259/6f225b64 — the two passes that only run because VICTORY_WAVE_WIDE_ONLY enables them; quick A/B: drop
     5dc3…/6f22… from the list). Codex also has a NaN-guard follow-up (45c5924) in `victory-fx-water-guard`.
   - Blocky skin/face shading, car paint, glass: upstream VIctory PR #2390 (quad helper lanes in all pixel shaders;
     2 files, +61/-4; upstream base, port by hand).
   - Shadows/indirect light black: ray tracing not running. Live RT exists on Xeltax/VIcky `rt` branch (3.2–3.9 fps,
     4080; note VICTORY_GPU_TIMING=1 silently disables LATE_WAIT/RELAY) and FX #156/#36/#646/#579, #914 (coherency),
     #916 (RT copy-back 12 GB/frame fix). Heavy; after the rebase.
3. Speed A/B on the new base, one switch at a time: INDIRECT_WINDOW, ASYNC_SUBMIT, QUEUE2, SKIP_WC_BACK (#868: −24% on a 5080).
