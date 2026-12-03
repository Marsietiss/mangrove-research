# HANDOFF: coolfox-play, 2026-11-26 17:30

Work folder: `W` (called WORK below).
Repo worktree: `WORK\victory-coolfox`, branch `coolfox-play`, pushed as `Chezzuss/VIctory rtx5080/coolfox-play` at **10a2c946**. Local only: f8f94cd1.
Test PC: RTX 5080, Ryzen 9 9950X3D, 32 GB RAM, Series S mode.

## 1. Water: the tester's list is what works (seen in run CG1)

The fix is env only, no code: the water programs that run in the wave-wide form.

```
VICTORY_WAVE_WIDE_ONLY=6871d6e4b3ac9a10,926c46bab3b86bd6,a10179ab7eda0dc3,369cbe906ea72764,2cc4c197ee29e291
```

- Source: a tester, from corgi ac521d14 / 0aa32360 and fxceless #1248.
- It is already set in `WORK\play-coolfox\Play-cfplay.cmd`, `Shaders-cfplay.cmd` and the repo copies in `scripts\coolfox-play\`. The repo copies are **not committed yet**.
- Run CG1 (`bvh-runs\*-cfauto-CG1`, sheets `bvh-runs\reviews\CG1*.png`) showed:
  - dark blue, choppy water, wake, cumulus clouds;
  - beer bottles (glass) correct.
- **What is still wrong with it:**
  - User screenshot: `%USERPROFILE%\AppData\Local\Temp\claude\09d84db95e645f93\8c69d5fd-b073-4890-ba3c-7d4786eb7311\images\39.png`.
  - There are **black blocks in the water around the boat**.
  - The **ground is see-through in stair-stepped blocks**: water shows through the sand.
- **Cause (TRANSMISSION-CAUSE.md):**
  - CS_TransmissionVolumetrics_Tiled 5dc3b259 and _LocalLights 6f225b64 compute their pixel as `(WaveReadLaneFirst(id) & ~63) + lane`.
  - Run as 32-lane waves (not wide), both waves land on rows 0-3, so rows 4-7 of every 8x8 tile are never written.
  - Run wide (our old list `5dc3b259,6f225b64,926c46ba`), they cover every pixel but produce the bright turquoise sea.
  - The turquoise is their in-scatter term. It adds a texture at binding s1+80 (0x165919a2560, 640x360 R11G11B10) that **nothing writes** in any dumped frame.
- **Do not re-run the old list or the union of both lists.** UN1 and ZV1 were both turquoise.

## 2. Next step for the water: unwritten-input test, still not done

- Branch `zeroread` (worktree `WORK\victory-zeroread`, 9b83f03e). Exe: `play-coolfox\victory-zeroread-capture.exe`.
- It adds `VICTORY_ZERO_VIEW=<hash>:<sN+D>,...`, which swaps that table entry for a null SRV (reads 0).
- Intended test: wide on both `_Tiled` programs plus zeroing their s1+80 input. That should give full coverage (no holes) and no turquoise.
  ```
  VICTORY_WAVE_WIDE_ONLY=<tester list>,5dc3b25986622949,6f225b641c5b0708
  VICTORY_ZERO_VIEW=5dc3b25986622949:s1+80,6f225b641c5b0708:s1+80
  ```
- **Run ZV1 was inconclusive.** The user saw bad water by about frame 2000, and the run was stopped there. Its log has no `VICTORY_ZERO_VIEW ... read as zeros` line, but that line is `info` in the `victory_gpu::draw` target, which the rig's `VICTORY_LOG` (`warn,victory_gpu::host=info,victory_gpu::pipeline=info,victory_gpu::queue=info`) does not print. The `nothing zeroed` warning did not appear either.
- Re-run it as ZV1b with the extra setting `VICTORY_LOG=warn,victory_gpu::host=info,victory_gpu::pipeline=info,victory_gpu::queue=info,victory_gpu::draw=info`:
  - If the switch fired and the water is still turquoise, the s1+80 input is not the cause. Then look at the raymarch part of the in-scatter.
  - If it did not fire, debug `State::tables` in draw.rs.
- Alternative if it can't fire: find the console writer of 0x165919a2560 (`who.py` in frames 4400/4801/5101 shows no writer).

## 3. Other open bugs

- **Sky rectangles, distant bridge and trees tinted green/magenta, magenta underwater plants, Hawaiian shirt flat/purple.**
  - An agent is writing `SKY-TINT.md`.
  - Tree tint handoff: `BUG-TREE-TINT.md`.
- **Rainbow tiles on clothes.**
  - FX #1156 is ported on branch `rainbow-1156` (worktree `victory-rainbow`, 6fbe7983). Exe: `victory-rainbow-capture.exe`. Switch: `VICTORY_TEXTURE_FIRST_WAIT`, on by default.
  - **Not tested yet.** BS1 had no rainbow without it, so rainbow is intermittent.
  - Its base still has the old water-skip default, so add `VICTORY_WATER_TRANSMISSION=1`.
- **Water copy-back fixes** (fxceless #1170 state restore, #1152 copy only written mips/slices; `VICTORY_TEXBACK_UNION`, on by default).
  - Branch `texback-1152` (worktree `victory-texback`, 80d1b26b and 1d771402). Exe: `victory-texback-capture.exe`.
  - **Not tested yet.**
- **Bad state** (calm mirror water, no clouds, shiny faces, boat not moving).
  - Analysis is in `BAD-STATE.md`. The best correlate is run order: the first run of a freshly copied exe was GOOD 8/8, and repeats were BAD 13/14.
  - Focus loss *after* load did not cause it (BS1). CG1 was unfocused during boot with `VICTORY_KEEP_ACTIVE=1` and was GOOD.
  - `VICTORY_KEEP_ACTIVE=1` (f8f94cd1) hides focus loss from the title.
  - **Rule:** use a fresh byte copy of the exe for each test run.
- **Performance:** heavy scenes run at about 21 fps, 49-54 ms/frame, about 34 ms of it CPU "preparing". The GPU is mostly idle.
  - `victory-perf` branch `perf-ports`: switches `VICTORY_CACHE_CORES=1` (AVZ #284; the 9950X3D core picker was a no-op without it), `ABSENT_ONCE`, `SETTLE_ROOM`, `CHECKS_BEFORE_HOST`, plus part of UP #3258. Exe: `victory-perf2-capture.exe`. **Not A/B tested yet.**
  - A perf agent is writing `PERF-PLAN.md` and may build `victory-perf3-capture.exe`.
  - Skip these: UP #3241 (reverted, unsound) and FX #1279 (device loss while driving the boat).
- **Intro:** the GPU does only video and menu work until the menus are passed (about 3 submissions per frame), and the world loads right after. So skipping the video with Enter/A is probably safe. Test FI1 (earlier VICTORY_KEYS) is queued but not run.

## 4. How to test

- Command:
  ```
  & WORK\play-coolfox\Flip-run.ps1 -Name <n> -Exe <exe in play-coolfox> -StopAt 9000 -Sets @('VAR=v',...)
  ```
- It takes about 8 minutes and writes `bvh-runs\<time>-cfauto-<n>\frames`, `victory.log` and `env.txt`. In this numbering the boat scene comes around frame 3000 and the chase from about 5500.
- Before each run, copy the exe to a new name (fresh copy) and change only ONE thing on top of the CG1 baseline.
- Never build while a `victory*` process runs. Builders create `play-coolfox\BUILD-HOLD`, and no run may start while that file exists.
- Logs:
  - `CF-ISSUES.md` (running log), `RUN-REVIEWS.md`, `WORKBOARD.md` (queue and results).
  - Scouts write to `scout-applied\*.md`.

## 5. Rules

- GPL-3.0 only; never copy XCL code.
- No game data in commits.
- Push only tested lines, as `rtx5080/*`.
- Keep C: above 20 GB free.
- Don't spend a run on a config that has already been judged.
