# Handoff: GTA (Xbox) on RTX 5080, as of 2026-11-26 11:30

WORK = `W`.

The machine: RTX 5080 16 GB (Blackwell, 32-lane waves), Ryzen 9 9950X3D, 32 GB RAM plus a page file. C: is about 26 GB free; keep it above 20 GB.

The detailed history is at the end of `OUR-PROGRESS.md` (the 2026-11-26 sections). Picture problems are listed in `CF-ISSUES.md`.

## Where we are

**The base is codec-d/cool_fox** (GPL-3.0, f4b48ad7; an avatarmanz/VIctory-7900XTX fork made for RTX cards and 32 GB of RAM). On this PC it is 4–5x faster than our own fork line:

| Build | Heavy boat gameplay, average fps over 3,000+ draws |
|---|---|
| Pure cool_fox, warm cache | 24.2 |
| Our cool_fox play build (test 1) | 24.4 (best 31.2) |
| Our nv8 build | ~5 |

Lighter scenes sit at the game's 30 fps cap. All of these are Series S with cool_fox's launcher settings (pareto-residency).

**The play branch is `coolfox-play`** (471d1ebd). Worktree `WORK\victory-coolfox`; pushed as `Chezzuss/VIctory rtx5080/coolfox-play`. On top of cool_fox it has:
- **13338656:** the eye fix, `VICTORY_REFLECTION=miss`, which clears the ray-traced reflections while the structure builder is off.
  - 4b14bba6 adds guards so it clears only CS_RayMiss's R11G11B10 image `s1+104`, with logging.
- **b39e67d1, 5891e37e, 131a3092, fdf05fc4:** our keyboard and mouse controls, `[controls]`.
- **71943fad:** removes the XCL-derived code (GPL-2.0-only), `console_insn*.rs`.
  - `jump`, `near` and `STUBS_LEN` moved to `stubs.rs`.
  - The in-place wait and clzero patching is gone.
  - On Intel, rdpid now faults.
- **e66c7b25:** the wave64 fallback. All 26 wave64 programs translate (`VICTORY_WAVE64_REFUSE=1` refuses them). The driver still refuses 5 of them at pipeline creation: 926c46ba, 6f225b64, 5dc3b259, 6b82bc7d, 02384a60.
- **c5c25050 (avatarmanz #66), 73d42596 (avatarmanz #142):** builder fixes for 32-lane GPUs. The builder's 3 prefix-scan kernels already translated before these.
- **d8dd95cf:** XDAT kind 0x0c.
- **471d1ebd:** avatarmanz #82, exact cascade shadows on wave32. The new test file was dropped in a conflict.

**Exes in `WORK\play-coolfox\`:**
- `victory-play.exe`: coolfox-play, release.
- `victory-coolfox-pure.exe`: the untouched cool_fox build. A copy is staged as `WORK\victory-coolfox\victory-3d-rtx-pareto-residency.exe`, so `Play-coolfox.cmd` runs pure cool_fox.
- `victory-cf2.exe`: cool_fox, eye fix and controls only.
- `victory-cf-rt.exe`: the coolfox-rt worktree build.

**Launchers:**
- `Play-cfplay.cmd [s|x] [rt]`: the play build.
  - Uses cool_fox's settings plus `REFLECTION=miss`, `FETCH_CHECK=1` and `PIPELINE_BOOK=1`.
  - `rt` sets `BVH_BUILDER=1` and drops the eye fix.
  - The cache is `bvh-runs\cache-coolfox`.
- `Play-cfplay-noref.cmd`: the same, with the eye fix off.
- `Shaders-cfplay.cmd [warm]`: translates every shader ahead of time; `warm` also builds the pipelines the earlier runs recorded.

**Capture-capable build (done, 11:28):** `WORK\play-coolfox\victory-play-capture.exe` is the same code (coolfox-play), built with `--features diagnostics` (target `WORK\victory-coolfox\target-diag`; log `play-coolfox\build-diag.log`).
- About 9% slower than release.
- The cache can't carry one build's bugs into another:
  - shader translations are keyed by a hash of the translator source;
  - the pipeline library is keyed by a hash of the full host description, translated code included;
  - the patched title image is rewritten whenever its bytes differ.
- Release builds ignore `VICTORY_CAPTURE` and `VICTORY_DUMP_TARGETS`; this build supports them.

## Open picture problems: cool_fox's own

This was verified: pure cool_fox on a warm cache shows the same problems. The first pure run looked clean only because its cache was cold, so passes weren't drawn yet.
1. **Water turns snow-white:** foam builds up and spreads, worst when the boat speeds up into new water.
2. **Black sun:** the sun is a black blob with a blue fringe, and black speck pixels sit in the sun glint. That points to NaN/Inf in an HDR pass.
3. **Black sky with halos:** black sky and bright halos around silhouettes against the sky, in some cutscenes.
4. **Staircase shadows:** blocky shadow edges, mostly hair shadows on faces. Pure cool_fox has them milder; our build makes them worse.
5. **Pixelated engine splashes.**

**Evidence that these come from the fast settings path:** our nv8 (avatarmanz base) on the safe settings (RELAY=1, CARD_STEPS=0, no THIN, Series X) had correct water and sky in the same boat scene. On cool_fox's settings, nv8 broke too (orange haze, boat). The suspects:
- THIN=1, which avatarmanz issues #62 and #112 report causing whiteout on Blackwell;
- RELAY=2 together with CARD_STEPS=2;
- UPLOAD_AHEAD;
- CARD_BUFFERS_MIN_KB=64, which FX issue #1268 reports causing black shards.

avatarmanz PR #150 (tracking pending texture-to-buffer readbacks for exposure targets) is a related candidate.

**Next step, agreed with the user:** no more guessing. Run the capture exe once with the play settings, capturing the snow and black-sun frames with `VICTORY_CAPTURE`, `VICTORY_CAPTURE_FRAMES` and `VICTORY_DUMP_TARGETS=1`. Then, offline, find the first pass whose output goes bad, and fix that code path. The fast settings should stay.

To see the screen without asking the user: `tools-victory\screen-watch.ps1 -Out <dir> -Every 10` saves a JPEG of the desktop every 10 s while a `victory*` process runs. A test capture worked: 3440x1440, downscaled.

## Other lines (archived, not the base)

- **nv7 and nv8** (`victory-avz-nv7`, `victory-avz-nv8`): avatarmanz main plus our 43 commits. nv8 also has cool_fox merged in.
  - `NV8-COSTS.md` lists why they're slow: PORT_DESCRIPTORS CPU cost, a TABLES_AT_LANDING regression, AVZ #105 and others.
  - Proven bad on this card:
    - PORT_CONSTANTS=1 (GPU time 45 → 170 ms);
    - TABLE_LAYOUTS=1 (flat water);
    - TABLES_AT_FENCE=1;
    - BARRIER_BALANCE=1;
    - AVZ #96 DYNAMIC_SIZING (title view slots cut to 249,999, giving banding and rainbow tiles);
    - HALF_FRESH=1 (collapsed faces).
- **Earlier zips** in `WORK\zips\`: nv4r and nv5 (fork based, about 4.4 fps heavy).
  - Their source archives contain the XCL-derived file.
- **Reports in WORK:** `FLAMINGO-PICKS.md` (Flamingo's CPU picks, small gains on cool_fox) and `NVIDIA-STACK.md` (the RTX 4080 27 fps stack: Series S at 0.667 render scale plus about 20 PRs; env-only candidates listed).

## Waiting on the user

1. **Old pushed branches.** `rtx5080/fx-avz-nv`, `rtx5080/fx-avz-nv4r` and `rtx5080/fx-avz-nv5` on Chezzuss/VIctory contain XCL-derived code (GPL-2.0-only). Options: delete them, push cleaned versions over them, or leave them. Recommended: delete.
2. **rtx5080/coolfox-play history.** Its tip has no XCL code, but older commits from cool_fox and avatarmanz upstream do. Rewriting the history would drop the authors' history.
3. **Packaging.** The user said not to package yet; first fix the water and sky. When it's packaged, include the source (git archive) and STATUS.md.

## Rules from the user

- Show nothing as working unless it has been seen working. Test sparingly: at most 2 test runs at a time, and the user wants to play past the first boat scene ("Gone Fishing" → drive → chase → save).
- Never build or run tests while a game process runs (`victory*`): it slows the game.
- Keep C: above 20 GB. Never delete `WORK\ext` or `WORK\xcl`.
- XCL is GPL-2.0-only: facts only, never its code.
- No game data in commits.
- Push only tested lines, as `rtx5080/*` on Chezzuss/VIctory.
- Zip builds with STATUS.md and source.
- Scouts write `SCOUT-INTEL.md` and `scout-applied\*.md`. Read each new drop.
- Batch changes; don't spend a test run on each single switch.
