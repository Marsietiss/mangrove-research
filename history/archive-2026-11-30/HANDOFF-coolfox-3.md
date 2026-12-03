# HANDOFF: native line, 2026-11-26 22:35

WORK = `W`.
Rules: `WORK\CLAUDE.md` (read first). Log: `WORKBOARD.md`, reviews `RUN-REVIEWS.md`, notes `NATIVE.md`, `STATUS.md`.
PC: RTX 5080 16 GB, Ryzen 9 9950X3D, 32 GB RAM, Series S mode.

## 1. What ships

**Branch to use: `rtx5080/native` = e8fbfc9e** (Chezzuss/VIctory). Local worktree `WORK\victory-native`. Its MEM4 run was judged clean, at 24.0 fps / 44.0 ms / 30.4 ms prep heavy.

- **Launcher:** `play-coolfox\Play-cfplay.cmd`. It runs `victory-native.exe`, a fresh copy per launch.
- **Launcher settings:**
  - tester water list
  - KEEP_ACTIVE
  - FRAME_UNCAP (60 fps; the 3rd arg `30` caps it)
  - GUARD_OUTSIDE, CARD_CHANGED_LIST, CACHE_CORES, ABSENT_ONCE, SETTLE_ROOM, CHECKS_BEFORE_HOST
  - ASK_EARLY=2, BURY_LAG=16, TITLE_PRIORITIES=0
  - AMBIENT_HUE=1, LIBRARY_STORE_LATER=1, LIBRARY_SAVE_S=300, TARGETS_ROOM_SETTLED=1, TARGET_PRIORITY=1
- **Don't use the launcher's `rt` mode:** victory-native.exe lacks the RT watchdog fix.

## 2. Open bugs, highest priority first

1. **The pace-dependent texture bug is in native itself.** CLEAN1b, run on the exact MEM4 exe, was corrupt.
   - Symptoms: neon Hawaiian shirt, rainbow or grey-mosaic beard, green counsellor skin, missing beer labels, neon-lime far trees, and the fat man's head missing on the boat.
   - It gets worse the earlier, in frames, a run reaches the scene: about 500-2700 frames before MEM4. Runs at MEM4's pace are clean.
   - A shared pipeline library is ruled out as the cause, and so is window focus.
   - **"Pace" really means a cold-compile stall (SHIRT agent, 22:55).** By frame-file times, CLEAN1b matches MEM4 until the cop-scene load. That load then ran at 2-4 fps for about 35 s, with 500-1000 pipelines being made, while 16 compile workers starved the title's streaming. That stall is the whole frame offset. A cold library is therefore the trigger, not the cause, and is the way to reproduce the bug: SHIRT1 moves `host-pipelines.bin` aside on purpose.
   - Dropped bake draws are ruled out.
   - The SHIRT agent is on it (worktree `victory-shirt`, from native). Suspected path: first use of a texture or buffer before its first fill, with frame-counted windows.
2. **VRAM sits at 95-105 % of the ~14.1 GB budget.**
   - Breakdown: texture blocks 9.4 GB with 1.6-5 GB of holes; ~1.7 GB unattributed in 64 MB heaps.
   - Eviction failed in VRAM1: it gave no saving and corrupted the shirt. The next step is compaction: a GPU copy, then replace and flip, never re-uploading from title memory.
   - The MEM agent is on it: a diagnostics counter for live card, send and readback buffers first.
3. **Beach and underwater black blocks.**
   - Cause: the refused passes 5dc3b259/6f225b64 leave transmittance at 0.
   - The wide form is dead (BE1).
   - Candidate `VICTORY_WATER_STANDIN` (branch `beach` dca60393, exe `victory-beach-capture.exe`) is built but never run. Proposed run name SI1: MEM4 set + STANDIN=1.
4. **Ray tracing (branch `rt`, worktree `victory-rt`).**
   - Done: the builder works, since 8a5ffb82 fixed the 30-s watchdog hang. Lighting looks great; a reload breaks it.
   - Cost: about -30 % fps, all CPU preparing.
   - The cut commit 53e7e241 (BVH_REFRESH_NAMED, BVH_BACK_SMALL) turned the screen WHITE from builder start in RT1c. The RT agent is fixing it: cuts default off, then tests.
   - Note: the A/B lines need `victory_gpu::ab=info` in VICTORY_LOG.
5. **Fever's corgi ports (branch `corgi`; split work on branch `split`, worktree `victory-corgi`).**
   - Merged, they regress native: CG2/CG3 add VRAM, and card_steps slot retirement goes through a global lock.
   - SP1 (+VICTORY_RETIRE_BATCH_SLOTS, REBAR=0, own cache `bvh-runs\cache-split`) prepared at 25-28 ms vs MEM4 ~29. It stuttered from cold compiles plus VRAM at budget.
   - SPLIT is writing `FEVER-SPLIT.md` for fever. Possible SP2 = +VICTORY_RETIRE_NATIVE=1.
   - Fever's ReBAR overfills VRAM on this card: its 75 % gate is checked only at creation.
6. **Relaunch bug:** the game sometimes restarts under the same rig cmd (NB2, RT1b) and truncates victory.log.
   - A repeat launch comes up in the known BAD state: wet skin, mirror water, no clouds.
   - Needs a fix: log a relaunch line and append rather than truncate, or refuse the relaunch.
7. **Smaller items:**
   - posterization: ~1/12 launches, LUT pass; FX ISS #1203
   - sky rectangles
   - refused computes 02384a60 / 6b82bc7d (VICTORY_DEFRAG port on `beach`, off)
   - pop-in at first visits
   - intermittent officer-face rainbow, which is probably bug 1

### Late results (22:40)
- **SPLIT: SP1 brings corgi back to native speed.** Over 150-400 s with no compiles, compared on heavy lines:

  | | SP1 | MEM4 | CG3 |
  |---|---|---|---|
  | fps | 25.1 | 25.5 | 21.9 |
  | frame ms | 39.8 | 39.3 | 45.7 |
  | prep ms | 28.0 | 28.8 | 30.3 |
  | card planning ms | 2.3 | 2.7 | 6.2 |
  | heaps wait ms | 3.4 | 3.0 | 7.5 |
  | VRAM | 14.1 GB | 13.6 GB | 15.1 GB |

  - SP1's VRAM is inside native's run-to-run spread (CLEAN1b had 14.3 GB).
  - SP2 (RETIRE_NATIVE) is not needed. FEVER-SPLIT.md is written for fever.
  - If corgi+split becomes the candidate for the new native, the next run is SP1 + one change on the now-warm cache-split. Corgi/split is NOT merged into native yet: it gains nothing over native while its visuals carry the same pace bug.
- **MEM: the live-buffer counter (diagnostics only) is ready.**
  - Branch `alive` 95347547 on native; exe `play-coolfox\victory-alive-capture.exe`.
  - Cherry-pick it into any run with `victory_gpu::copystat=info` to see how much of the ~1.7 GB of unattributed VRAM is our own card, send and readback buffers.
  - Compaction: picker only, on branch `compact` a6f70163. The mover is not built (about a day of work).

- **RT1c review: the white-out is not tied to either cut.**
  - It began under BACK_SMALL alone and stayed after both cuts had been off for 16 s.
  - The run was nearly cold (500-994 pipelines being made), with 40 "pages that had no copy" warnings.
  - The RT agent is checking 53e7e241 with both switches off against 02ef091d.
  - A/B runs need `victory_gpu::ab=info` in VICTORY_LOG.

- **SHIRT: likely path found by reading code and the VRAM1 log (not yet proven in a run).** Textures picked by index are never re-read after an upload in two cases:
  1. Partly mapped uploads. The looks ask only "is more mapped?", never whether the mapped bytes changed. In VRAM1, 184 of 236 bake sources were baked from such partial uploads.
  2. The 48 KiB fingerprint reads only the start, middle and end, so torn reads in the middle are missed. Cold or CPU-starved runs make torn reads likely, which is the pace link.
  - Fix on branch `shirt`:
    - partial uploads keep a fingerprint;
    - the fingerprint reads 32 × 2 KiB spread over the texture;
    - looks also run every 30 s by the clock.
    - Each part has a switch and a WARN.
  - **SHIRT1:** the CLEAN1b recipe on a cold library. **The user must NOT skip cutscenes or touch the game window.** The missing head is a buffer path and not covered.
- **SP1 reviewer, full report (RUN-REVIEWS.md; crops `bvh-runs\reviews\SP1-*.png`).** It adds caveats to SPLIT's verdict:
  - **Montage stall while warm (frames 3350-3500):** 4.6 fps against MEM4's 13.8. It lines up with the retirement backlog peak (6,871 objects waiting, 863 MB) and submission-lock spikes up to 27 ms. The batching fix may cause it; not proven.
  - **The retirement lock is held 8-10 ms a frame** (about 21 % of wall time, ~55k enlistments a frame), steady, not growing.
  - **Visual faults:** green counsellor, neon shirt with beard speckle, missing beer labels, lime far canopies (332 lime pixels vs ≤104 in other runs).
    - SP1 was +2450-2700 frames ahead of MEM4, so pace can explain them. Three of them are new kinds, though, and they first appeared in the first run with the fix.
    - To settle it, run the split exe on the now-warm cache-split. If the faults persist, rerun with `VICTORY_RETIRE_BATCH_SLOTS=0`. Better still, run this after SHIRT1 proves the texture fix.
  - The cop scene was cold (3.3 fps, not judged). A cutscene was skipped at 5350→5500.
  - New helper scripts in WORK\rig-scripts: lime.py, skin.py, patch.py, retlock.py, plan.py, memwin.py.
- **FEVER-SPLIT.md** is written for fever (per-group keep/drop, retirement tuning suggestion). Branch `split` 99837814, exe `victory-split-capture.exe`.

- **RT (final): rt 1eb47d88, both cuts now default OFF, built.**
  - RT1c white-out suspects:
    - **BACK_SMALL (prime):** undeclared builder writes leave title memory stale, and the damage persists. Marked unsafe.
    - **Cold library (alternative):** 500-1,226 pipelines were being made all run, so the RT resolve and probe passes could be dropped.
  - Next run RT1d: script `WORK\play-coolfox\RT1d-run.ps1` (both cuts off, MEM4 set + builder, `ab=info`, stop at 8250). It needs a warm pipeline library: cache-coolfox now has a fresh 157 MB library from CLEAN1b. Run one normal native launch first, or accept it as warm enough.

## 3. Rig (`play-coolfox`)

- **Queue:** `WORK\rig-scripts\queue-run.ps1 -Who X -Name N -Src <exe> -StopAt 99999 -Frames <list> -Kbm '360:W*500' -Sets @(...)`
  - It waits for no victory process, no BUILD-HOLD, no cargo and no RUN-CLAIM, then claims.
  - Never touch RUN-CLAIM by hand.
- **Run-cf-auto.cmd:**
  - takes AUTO_SET1..24;
  - forces `VICTORY_LIBRARY_SAVE_S=60` after the sets, so the next run starts warm.
- **Flip-run.ps1:**
  - `play-coolfox\STOP-RUN` stops a run within 5 s;
  - after a kill it sweeps victory processes for 20 s;
  - a stale STOP-RUN kills the next run, so delete leftovers.
- **Scripts:** run-test2.ps1, abc.py (time-window perf, 60 400), copfps.py (cop scene by frames), perf.py, sheet/grid/fr_* (all in WORK\rig-scripts; copied there 22:55 since the session scratchpad is temporary).
- **The user skips cutscenes to save time.** Reviews must judge gameplay shots then, or ask the user not to skip.
- **Window focus causes skips:** a focused game window receives the user's key presses.
- **Disk:** C: ~45-50 GB free. Old caches were deleted. `cache-coolfox\pipelines\host-pipelines.bin.suspect-2132` (452 MB) can be deleted: CLEAN1b showed the library was innocent.

## 4. Agents last seen (background)

| Agent | State |
|---|---|
| SHIRT | Fix committed: branch `shirt` edcf044a, exe `play-coolfox\victory-shirt-capture.exe`; its 6 unit tests were still compiling at handoff (check that BUILD-HOLD is gone); SHIRT1 recipe in NATIVE.md (SHIRT section). **Run SHIRT1 first** in the new session. |
| MEM | Done: `alive` counter ready; `compact` needs the mover (about a day) |
| SPLIT | Done: FEVER-SPLIT.md (forward to fever). SP2 not needed. |
| BEACH | SI1 ready, needs a run |
| RT | Done for now: rt 1eb47d88 with cuts off; RT1d script ready |

**Suggested order in the new session:**
1. SHIRT1, with the user not skipping cutscenes.
2. If it's clean, SI1 (beach) on top of the shirt fix, with the `alive` counter riding along.
3. RT1d.
4. Split on a warm cache.

Each needs fresh agents: the old ones end with this session.
| CPU-CARD, CPU-REFRESH, DEXNOM, POSTER, TINT, CORGI, FACES | Done; findings are in NATIVE.md |

## 5. Lessons from today

- Speed changes kept exposing timing bugs. Every run must judge faces, shirt, beer label and far trees against MEM4, and report its frame offset against MEM4.
- Run each experiment's switches whole-run on, not only toggled with VICTORY_AB, when they touch load-time state.
- Same exe, same settings, same route; one change per comparison. A cold cache confounds early scenes.
