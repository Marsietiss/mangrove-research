# LARP-NIGHT-N0610: overnight arms on larp-ck2

Exe: Desktop\Larp\bin\larp-ck2.exe = builds\larp-cache-key2 7fac6c27 (play build fd625b3 + LARP_CACHE_KEY_STABLE).
Settings: Balanced, RR on. Scene: deck spawn (same pose every arm; time of day drifts between arms). One launch per arm, ~120 s gameplay each.
Logs: Desktop\Larp\logs\n0610-<arm>.log. Pictures: recordings\night\<arm>\01-30.png, <arm>-sheet.png, <arm>-blink.png.
Analyzers: scratchpad arms0610.py / sheet0610.py (copies below in the board line's run).

| arm | switches | frame ms @7000 draws (fit) | @12000 | card graphics queue ms (median, gameplay windows) |
|---|---|---|---|---|
| 1base | CARD_TIMES+ALL | 24.0 | 28.8 | 22.75 |
| 2den | + LARP_TITLE_DENOISERS=0 | 23.4 | 27.6 | 22.12 (-0.63) |
| 3shader | + MESH_LOOP, XLATE_LOADS=dom, F16_NATIVE | 23.3 | 26.9 | 21.66 (-1.09) |
| 4plain | no CARD_TIMES, FRAME_RATE=60 | 22.0 | 25.1 | - |
| 5plainsh | no CARD_TIMES + shader switches | 22.1 | 25.5 | - |

Per program (ms/frame, median): 34fb51b8 0.245 -> 0.128 with denoisers off (8cb27ccf 0.087 -> 0.110); f8425d3c (MatMul) 0.592 -> 0.204 with the shader switches; 6d7fe774 0.126 (counts VRAM, unchanged).

Reading (MEASURED, one launch each, labels):
- R2 LARP_TITLE_DENOISERS=0: -0.6 ms card and frame, as targeted (0.39 MEASURED target). Picture normal at this spot with RR on. Small vs launch spread (card windows 22.0-23.6): repeat in one session (ABAB) before any default; also needs a reflections/GI-heavy spot by eye.
- Shader switches: -1.1 ms card (MatMul f8425d3c -0.39 of it), but NO frame gain without CARD_TIMES (22.1 vs 22.0): at this spot the frame is not set by the card alone (card ~20.8 without the ~0.9 ms read-backs vs frame 22.0). U_Lim what holds the last ~1 ms (present/pacing or CPU); the card saving would show only where the card is the limit.
- CARD_TIMES itself costs ~2 ms of frame (24.0 vs 22.0).
- First shader-switch launch re-translated (~10 min on the title screen): expected, switches are in the cache key.
Picture: 30-frame sheets (whole frame + lower-middle crop) and A-B-A blink maps looked at for all five: normal, no flicker, no missing geometry; blink maps are camera motion, similar level in every arm.
Not done: STEP 0 queues=debug and D62 hostmem=debug (the LARP_LOG filter is suspected of stalling the launch at the account picker in n0345; separate launch owed).

## n0650 ABAB (06:30-06:41): LARP_TITLE_DENOISERS=0, real frame time (no CARD_TIMES, FRAME_RATE=60)
Spawn was a different spot this time (dusk, waterfront rail, ~8,300 draws; the save had moved on). Median ms/frame at ~8,300 draws:
a1 (on) 21.8, b1 (off) 21.6, a2 (on) 21.4, b2 (off) 21.6. VERDICT: no frame-time gain (within 0.4 ms, mixed order) = NEUTRAL in real frames;
the -0.6 ms is card time only and the card is not what sets the frame here. Pictures (sheets + blink): normal in all four, no difference by eye.
Keep it off by default (no gain to pay for the title's own denoise). Next frame-time question is what holds the frame at ~21-22 ms when the card needs ~20.8: U_Lim (present pacing / frame clock / CPU); a PIX or nsight timeline is the tool.

## What holds the frame (n0610-1base framewaits, CARD_TIMES on; MEASURED, reading = GUESS until a timeline)
- Title's ExecuteCommandLists: 4.9-5.1 ms a frame inside our layer (9 calls, longest 4-7 ms); present 0.6 ms; no blocking frame-event waits.
- Draw recording after each present is spread over ms 5-25 (peak at ms 12-14): the title's render thread records the frame for ~20 ms.
- Reading: the frame (~21-22 ms) follows the title's CPU recording + our ~5 ms of ExecuteCommandLists work on its thread, not the card (~20.8). So GPU-side savings won't show until that CPU path shrinks. Lead for the next task: what Larp does inside ExecuteCommandLists (5 ms/frame on the title's thread), and whether it can move off that thread (Larp host.rs submit path). U_Lim until a PIX/Tracy timeline confirms it.

## d0750-d1: diagnostics build, the card's clock (frame-holder answer)
Exe larp-ck2diag (53253e4 + --features diagnostics, sha a86ae3b9d0cc), waterfront at night, ~8,300 draws, FRAME_RATE=60, host+queue debug.
The diagnostics build itself is much slower: 34-35 ms/frame, preparing 14.5 ms (plain build 21.4-23.4 ms, preparing 4.5): debug-level work inflates our submit side ~3x.
Card's clock per frame (8 lines, steady): nothing of ours queued 11.5-12.0 ms (card ~65% busy); of that 3.4-4.0 ms while OUR submitting thread was working, the rest 7.9-8.5 ms while the TITLE had not submitted; our thread waited for the card 0.0 ms.
Reading (MEASURED in this build; transfer to plain = GUESS): even with our submit side inflated ~3x, about 70% of the card's idle is the title not having submitted yet -> the title's own CPU frame (recording on its ~11 threads, incl. Larp's per-draw translation in draw::State::bind) holds the frame, not our submitting thread. In the plain build our share shrinks further. Routes: ECL-1 R4 ([upstream #3863](https://github.com/larpcity/larp/pull/3863) LARP_DEFER_LISTS: translation off the recording threads) and cheaper per-draw translation; R2 async submit is secondary. Picture: 30-frame sheet normal (night streetlight, no flicker).
Queue debug: larp_gpu::queue lines print draw/dispatch counts per frame power of two; queue creation lines happen at boot.

## f0950 ABAB: LARP_DEFER_LISTS=1 (exe larp-defer 5efbfbd5 = perf/larp-defer-lists cb0f970; experiment, hand-back under restart)
Waterfront night, plain (FRAME_RATE=60, no CARD_TIMES), 90 s each, the fixed drive-run (all four reached gameplay in 1-2 min).
| arm | DEFER | ms/frame median | max | sd | draws median | preparing |
|---|---|---|---|---|---|---|
| fa1 | off | 22.55 | 23.7 | 0.50 | 7,317 | 4.9 |
| fb1 | on | 20.50 | 20.7 | 0.14 | 7,195 | 4.6 |
| fa2 | off | 22.30 | 23.1 | 0.27 | 7,704 | 5.3 |
| fb2 | on | 19.70 | 20.1 | 0.16 | 6,567 | 4.0 |
Reading (MEASURED, 2 pairs): ON is faster in both pairs. fa1/fb1 at matched draws (within 2%): -2.05 ms. fa2/fb2 -2.6 ms but fb2 had ~15% fewer draws (part of it is the scene; ~-0.6 ms at the earlier ~0.6 ms per 1,000 draws slope = GUESS). Frames are also more even with ON (sd 0.14-0.16 vs 0.27-0.50; max 20.7 vs 23.7).
Larger than the 1-1.5 ms card-idle ceiling predicted: the frame was also held by the title's CPU recording beyond the card idle (U_Lim why; plausible: Reflex/pacing). 
Draw counts: ON arms have fewer draws (7,195/6,567 vs 7,317/7,704). Must rule out dropped draws: sheets fa2 vs fb2 look the same (same rail, bench, fireflies, Jason; no missing geometry, no flicker); blink levels same range. Still OPEN: a matched-draw check (same camera) and the 'dropped per frame' counters.
Verdict: PROMISING WIN (~-2 ms, smoother), not yet a default: the restarted port must deliver byte-identical off + staged tests; then a longer play check (upstream reports camera jerks #3706, p99, rare device removal).
