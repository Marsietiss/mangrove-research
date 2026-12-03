# HANDOFF: native line, 2026-11-26 ~23:25 (session 4)

WORK = `W`. Rules: `WORK\CLAUDE.md`. Log: WORKBOARD.md (all of tonight's lines from 22:41), NATIVE.md (SHIRT / SHIRT30 result / RT sections), VICE-TAY.md.

## Ships (unchanged)
`rtx5080/native` e8fbfc9e (MEM4). Launcher `play-coolfox\Play-cfplay.cmd`. Nothing adopted tonight.

## Standing rules learned tonight (user, angry when broken)
- Baseline + ONE change per run. Never stack fork PRs into a fix test (SHIRT30 did: counsellor rainbow, unattributable).
- No deliberate cold-library runs (moving `cache-coolfox\pipelines\host-pipelines.bin` aside) without the user's OK. Warm library is the normal state. It is now the 462 MB one (23:18). Spare copies: `.suspect-2132` (452 MB, RT1b-P1 era), `.warm-2252/.warm-2259`, `.cold-shirt30/.cold-shirt1` (can delete the cold ones).
- RT verdicts: judge water waves, clouds, faces/halo, white-out by eye; dumps lag the screen. Ask before stopping a run the user watches.
- Never edit a .cmd while a run uses it.

## Results tonight
| Run | What | Result |
|---|---|---|
| RT1d | rt 1eb47d88 cuts off, half-warm library | BAD: compile stall through boat load -> mirror water, no clouds, white-out |
| SHIRT30 | shirt edcf044a + DoubleGhosty PR #30 whole, cold | shirt/labels/trees/head CLEAN; counsellor RAINBOW (4550) |
| SHIRT1 | shirt edcf044a alone, cold | shirt NEON; counsellor clean |
| RT1e | rt 1eb47d88, WARM 452 MB library | clouds + waves, no white-out; BUT shirt neon + beard speckle, counsellor scene haloed/faded, flamingos stretch |

Conclusions:
1. **Shirt bug**: our edcf044a does NOT fix it. PR #30's sparse commit 6ad1eff1 (makes `VICTORY_LEVELS_ON_DEMAND` actually live: tiles 0 MB -> 887 MB) DOES, but likely causes the counsellor rainbow (stale tile-heap bytes). Trigger = CPU starvation: cold start OR RT's extra ~30 % prep (RT1e warm still broke). SHIRT agent building branch `sparse` = native + 6ad1eff1 + stale-tile fix (+ maybe Vice-Tay 4d6a7449 slot-flip fix), and an rt+sparse exe. Judge on shirt AND counsellor.
2. **RT**: RT1b-P1 (02ef091d, 21:54) was the best RT picture (user). Halo/fade appeared in every run after it -> code regression in 53e7e241/1eb47d88 (memory.rs +110; always-on `Shadow::update` in take() with the builder). RT agent rebuilt 02ef091d exactly -> `play-coolfox\victory-rtp1-capture.exe` (worktree victory-rt-p1) and is gating all ungated memory.rs changes. Next RT run **RTP1** = that exe + RT1b's exact sets (MEM4 17 + LOG incl. memory/reflection=info + BVH_BUILDER=1 + REFLECTION= + BVH_TRACE=1), warm library. Still open with RT: stretched flamingos (builder writes landing on vertex memory?), CPU cost (AVZ #364 write journal port).
3. **Relaunch bug (6) = rig bug, FIXED**: cmd.exe re-reads a running .cmd by offset; an edit mid-run relaunched the game. Flip-run.ps1 now runs a per-run copy `Run-cf-auto-live-*.cmd`; exe lines in Run-cf-auto.cmd and Play-cfplay.cmd append (`>>`). Backups `*.bak-2306`.
4. **Beach**: STANDIN (beach2 de7399bf, exe victory-beach2-capture.exe) only helps the Chapter-1 aerial sea; the sand/swamp black blocks are another pass. beach2 rekeys shaders -> pre-translate before any run. Parked.

## Queue / in flight at handoff
- **TAY1** queued (`play-coolfox\TAY1-run.ps1`): Vice-Tay ports (branch `tay` 7a04842e, exe victory-tay-capture.exe), MEM4 set + `VICTORY_PLACED_PADDING=1` only, warm, StopAt 12000. Judge: VRAM + placed-view shape count over time vs MEM4 (MEM4 had 1.9M shapes at ~10 min; fork hit 16.7 GB at the ~4.2M cap ~20 min), plus faces/shirt.
- Then **RTP1** (script to make: copy RT1e-run.ps1, Src victory-rtp1-capture.exe, Name RTP1, add 'VICTORY_BVH_TRACE=1'; LOG as RT1b).
- Agents (fresh ones needed in a new session): SHIRT (`sparse`), RT (rtp1 + gating + #364), CPU (`cpu2` on native, switches off: HUMAN #13-18, AVZ #372/#376, UP #3356/#3379, Tay #41/#58, compile-worker throttle), MEM (mem2 + compaction mover `compact` 1a68fe72, VICTORY_COMPACT=1).
- Scripts: rig-scripts\white.py (whiteness per frame; does NOT judge mirror water/clouds), SHIRT30-run.ps1 (generic cold-shirt script: -Src -Name; it MOVES the library aside).

## Update 23:48 (usage limit hit)
- PUSHED rtx5080/rt = 02ef091d (RTP1: good to the end: no halo, shirt right, clouds/waves, no white-out).
- RT halo cause = take-now (53e7e241); gated off in rt 30056fe1. rt2 exe (390fa544, + AVZ #364 port off) = victory-rt2-capture.exe. Golden RT library bvh-runs\rt-library-golden (from RTP1); queue RT runs with rig-scripts\rt-queue-run.ps1.
- RT2a (rt2, no switches) RUNNING at handoff: counsellor dark like RTP1 (gating holds); one 3.5 fps dip at ~5800; boat frames bvh-runs\*RT2a\sheet-boat.png NOT yet judged. If it matches RTP1 -> RT2b = RT2a-run.ps1 + 'VICTORY_PORT_BVH_ARENA_WRITES=1' (judge prep vs RTP1, expect -6..7 ms).
- SPARSE1 QUEUED behind RT2a (play-coolfox\SPARSE1-run.ps1, warm): sparse 085700b0 = native + 6ad1eff1 + Vice-Tay 4d6a7449. Judge shirt/counsellor/labels/VRAM. Its targeted tests not run yet; rt-sparse not built (needs own target dir).
- TAY1: leak fix works (placed-view shapes 24x fewer), counsellor clean, shirt neon (native pace bug), heavy 23.8 fps vs MEM4 25.4 (time window not scene-aligned).
- cpu2 36f82ca2 built (9 ports, VICTORY_CPU2=1, all off); CPU2A-run.ps1 ready, low priority. MEM agent stopped at usage limit (compact mover build state: see WORKBOARD MEM lines).
