## 20261126-153608-cfauto-T0-baseline  (reviewed 2026-11-26 15:44)
Settings: play settings, capture9.exe, series-s, VICTORY_WAVE_WIDE_ONLY=5dc3...,6f22...,926c... (= P-batch settings; no TYPED_BIT_EXACT=uav, unlike R1). Reference for this batch. Reached frame 9000 (exit -1, as P/R1).

| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | Faces | OK | Lucia matte skin, smooth soft shadows, no staircase, no sweat (2500, 2900, 3000); officer 3300 fine; Jason 5500 matte. Much closer to R1/console than P (P glossy/sweaty). |
| 2 | Sun/sky | OK | White sun disc + rays (7800, 8700), no black specks in glints (2x crops), blue sky, cumulus clouds OK. |
| 3 | Water | BAD | Turquoise/light (vs console dark blue), dark rectangular blocks near horizon and across the surface (7800, 8100, 8700, 8800), also underwater bridge shot 3900 (dark blue there, blocks). Foam only in wake, not snow (whiteness <=16% except 7500 35.7% = pale sky glare, not snow). Waves/ripples visible. Same as P. |
| 4 | Foliage | OK | Green mangroves/trees, no reddish-brown, stable within shots (4100-4400, 5500-5800, 6500). |
| 5 | Rainbow/noise | OK | None seen. Officer at 2048/2100 = dark backlit face with sky-mirror lenses (also in P; lenses normal pink at 3300). |
| 6 | New/regressed | minor | Faces better than P (matte); water unchanged vs P. 3900 shows untextured low-poly mannequin falling into water (P had white-out at that frame, so not directly comparable). |

Perf (heavy >=3000 draws): n=38, 22.2 fps, 48.9 ms/frame, 33.4 ms preparing (P-batch, capture7: n=29, 20.4 fps, 57.9 ms, 35.3 prep).
Telling frames: 2900 (matte face), 7800/8700 (white sun, turquoise water + dark blocks), 3900 (underwater blocks). Sheet: bvh-runs/reviews/20261126-153608-cfauto-T0-baseline.png (2048 2900 3900 / 5700 7800 8700).
Note: all runs use CONSOLE=series-s (memory notes X mode renders better).

## 20261126-154244-cfauto-T1-lightrefresh  (reviewed 2026-11-26 15:55) - PARTIAL
Settings: T0 + VICTORY_LIGHT_REFRESH=1 (same capture9.exe, series-s). Run ENDED EARLY: last frame 4900, log stops at 13:46:48 with no panic, no exit.txt, no process left (T0 reached 9000). The boat-driving/sun section (~7400-9000) was never reached. T1 runs ~300-400 frames ahead of T0 in the cutscenes (match by subtitle: T1 2300 = T0 2600, T1 2600 = T0 3000, T1 4100 = T0 4400, T1 4800 = T0 5200).

| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | Faces | BAD | Lucia glossy/wet again: specular streaks on nose, cheek, lips, frosted-white eyebrows, harder light (2200, 2300, 2600, 2900 vs matte T0 2600/3000). Hair looks greyish/blond at 2200. Like P, not R1/console. Boat-scene men (4100, 4800) look about like T0. |
| 2 | Sun/sky | BAD (partial) | Clouds gone: flat clear blue sky (3700, 4100 vs cumulus in T0 4400), white haze at the horizon (3600, 4000). Sun not in shot; sun/glint section not reached. |
| 3 | Water | BAD | Pale mint, flat, mirror-like with no visible waves (3600, 4000, 4100); dark-blue rectangular blocks (4000) and dark strips at the far shore (4800). Not snow (whiteness <=23%; 3800 33.9% = white shirt close-up). Further from the console's dark wavy blue than T0. |
| 4 | Foliage | OK | Green mangroves/palms (3700, 4100, 4800), no shift within shots. |
| 5 | Rainbow/noise | minor | Cyan-green/white speckle on Lucia's eyebrows (2900, 2200) and glitter on the orange jumpsuit (2200). Officer with dark face and mirrored lenses at 3000, same as T0 2048. |
| 6 | New/regressed | BAD | Regressions vs T0: glossy faces, clouds missing, glassy waveless water, run died at 4900. |

Perf (heavy >=3000 draws): n=13, 20.3 fps, 56.1 ms/frame, 36.0 ms preparing. T0 over the same first 46 log lines: n=15, 21.8 fps, 48.6 ms, 34.7 prep, so T1 is about 7 ms/frame slower.
Telling frames: 2600 (glossy face vs T0 3000), 4100 (no clouds, mirror water vs T0 4400), 4000 (mint water + blocks), 2200 (hair/eyebrow/jumpsuit noise). Sheet: bvh-runs/reviews/20261126-154244-cfauto-T1-lightrefresh.png (2200 2600 2900 / 3600 4000 4100).

## 20261126 cfauto-T2-inplace: not run (cancelled by coordinator), nothing to review.


## 20261126-160252-cfauto-W1-pairs  (reviewed 2026-11-26 16:15) - PARTIAL, superseded
Settings: victory-pairs-capture.exe, series-s, VICTORY_WAVE_WIDE_ONLY=926c46ba only (T0 also had 5dc3b259,6f225b64 wide); paired form applied to all wave64 programs. Run stopped at frame 3800 (last log line 14:05:35, no ERROR/panic/device removed, no exit.txt); no heavy (>=3000 draw) perf lines, no boat section. W2 cancelled.

| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | Faces | BAD | Grey salt-and-pepper "mask" over Lucia's cheeks, nose and eye area (forehead clean): 2500, 2700, 2800, 2900, 3100, 3200, 3300, 3700, 3800; at 3400 the lower face is dark and hairy-looking. Counsellor 3000/3500 OK. Not in T0 (matched by subtitle: W1 runs ~200 frames behind T0, e.g. W1 3200 = T0 3000 "father's address"). |
| 2 | Other | minor | 2100 full white-out frame. |
| 3 | Water | n/a | Not reached. |

## 20261126-160851-cfauto-W3-pairs2  (reviewed 2026-11-26 16:15) - PARTIAL, stopped by coordinator
Settings: victory-pairs2-capture.exe, series-s, VICTORY_WAVE_PAIRS_ONLY=5dc3b259,6f225b64 (paired form only for the two water programs), VICTORY_WAVE_WIDE_ONLY=926c46ba. Stopped at frame 5400. Log: two "host pipeline refused (0x80070057)" WARNs at startup (compute 02384a60..., 6b82bc7d...), no ERROR.

| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | Faces | OK | W1's grey face noise is GONE. Matte skin, same as T0 on matched 1:1 crops: W3 3000 = T0 2500 ("Department of Children..."), W3 3500 = T0 3000 ("father's address"), W3 3700 = T0 3200. W3 runs ~500 frames behind T0. |
| 2 | Water | BAD (unchanged) | Still light turquoise with dark rectangular tiles, same as T0: 4800, 4900, 5100, 5200 (left side), 4700 (dark strip at shore). Paired form did not change the water colour. |
| 3 | Other | minor | 4500 pool scene with untextured/flat mannequin-like people and blocky sky behind (not seen in T0's frames, T0 was at a different shot); 4400 large flat green polygon. |

Perf (heavy, only n=8 by 5400, cold start): 18.5 fps, 65.5 ms/frame, 40.6 ms preparing (T0 full run 22.2 / 48.9 / 33.4; not comparable, too few and too early).

## 20261126-161256-cfauto-X1-reflwater  (reviewed 2026-11-26 16:25) - PARTIAL
Settings: T0 build (victory-play-capture9.exe, series-s, same WAVE_WIDE_ONLY) + VICTORY_REFLECTION=miss,water (T0: miss) = water's reflection image cleared. Run ENDED at frame 6500 (exit.txt "exit 0", last log line 14:17:39 = WARN method not implemented object="command queue" slot=0xb8; no ERROR/panic/device removed). Boat chase (7100-9000) never reached. X1 runs ~700 frames behind T0 in the boat cutscene (X1 5100 = T0 4400 "billionaires", X1 5500 = T0 4800 "freak club", X1 5900 = T0 5200 "psychopaths", X1 6000 = T0 5300, X1 6200 = T0 5500); ~300 behind in the counsellor scene.

| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | Water | BAD (worse) | Not fixed. The light turquoise turns into a flat, opaque mint/jade green with almost no wave or sky-reflection detail (5500 vs T0 4800, 6000 vs T0 5300; mean water RGB 98,114,88 vs T0 111,128,113 and 50,71,53 vs 69,88,78, so darker but greener, not the console's dark blue). The rectangular tiles are still there and are now near-BLACK holes instead of T0's darker-blue textured patches: 5200, 5300, 5600, 6100, 6300-6500 (dark strip + tiles along the far shore). Not uniform, so the tiles are not caused by the reflection image alone. |
| 2 | Faces | OK | Matte, no grey noise (2800, 2900, 3000, 3300, 3400, 3500 = T0 2500-3200). Jason/boat men 4800, 5600, 6200 normal. |
| 3 | Sun/sky | OK (partial) | Clouds present (4700-6100), no black specks (black_sky <=0.3%). Sun section not reached. |
| 4 | New/regressed | minor | 4200 "CHAPTER I" aerial hazy/whitish (white_low 67.5% vs T0 3600 29.3%), but the camera is at a different moment of the pan, so not proven; 4600 full white-out frame; 4400 blocky dark rectangles in a car-crash shot; Hawaiian shirt looks more saturated/purple than T0 (5500, 5900). Run ended at 6500. |

Perf (heavy >=3000 draws): n=14, 19.6 fps, 55.1 ms/frame, 34.6 ms preparing. T0 over its first 14 heavy samples: 21.6 fps, 49.1 ms, 34.9 prep, so X1 is ~6 ms/frame slower (GPU side; preparing equal).
Telling frames: 5600 vs T0 4900 (flat green + black tiles), 5500 vs T0 4800, 6000 vs T0 5300.

Note for W3 (above): perf vs T0 over its first 8 heavy samples (19.8 fps / 54.6 ms / 37.0 prep): W3 18.5 / 65.5 / 40.6, ~11 ms slower.

## 20261126-161748-cfauto-X2-rtresolve  (checked 2026-11-26 16:22) - NO DATA
Settings: T0 build + VICTORY_RT_RESOLVE=1. Stopped at game frame ~1636 (last capture frame-1024; exit.txt "exit -1"; log ends 14:21:11 mid shader translation, no ERROR/panic/device removed). It was still translating new compute shaders when it ended; cfauto-Y-waterdump started at 16:21:28, so it was probably stopped for that rather than crashing. Nothing to review (no faces/water frames).

Sheet for W3/X1 water: bvh-runs/reviews/X-water.png, columns T0 | W3-pairs2 | X1-reflwater, rows matched by subtitle (T0 4400/4500/4800/4900/5300 = W3 5100/5200 = X1 5100/5200/5500/5600/6000; magenta = W3 stopped at 5400). X2 has no column (no data).
Summary W1/W3/X1/X2: no variant fixed the water. Paired form (W3) = unchanged vs T0. Clearing the reflection image (X1) = worse (flat opaque green, tiles go black). Faces: W1's grey noise is gone in W3 and X1.

## 20261126-163916-cfauto-Z-skiptransmission  (reviewed 2026-11-26 16:55) - PARTIAL
Settings: T0 build/settings (capture9.exe, series-s, same WAVE_WIDE_ONLY) + VICTORY_SKIP_PIPELINES=cad2edef5ecea3ba (water_shading:CS_Transmission skipped). Run ENDED at frame 7650 (exit.txt "exit 0", last log line = WARN method not implemented object="command queue" slot=0xb8, like X1; no ERROR/panic/device removed). Z runs ~700 frames behind T0 in the boat cutscene (Z 4800 = T0 4100 "Every yacht", Z 5100 = T0 4400 "billionaires", Z 5500 = T0 4800 "freak club", Z 5800 = T0 5200 "psychopaths", Z 7200 = T0 6600 "Manatee One"; = T1 3700/4100/4500/4800) and ~500 behind in the counsellor scene (Z 3000 = T0 2500). "Stay close behind me" and the boat chase (T0 7100-9000) were NOT reached; pairs 7800/8400 not captured.
Run state: Z landed in the same state as T1 (glossy faces, mostly clear sky, calm mirror water), not T0's (matte, cumulus, wavy). Compare water against T1 as the like-for-like control.

| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | Water | GOOD (partial) | Tiles GONE: no 16x16 tiles, no black holes, no leftovers/garbage/silhouettes anywhere (4600-7650). Colour is now dark blue/slate with sharp reflections of trees/boat/sky (5100, 5500, 7200), close to the console's dark blue. T1 at the same shots (4100, 4500, 4800, same calm/clear state, transmission on) = pale mint mirror + dark blocks; T0 = turquoise + tiles. No flicker: water-only crop diffs of pairs 4800/4801, 5100/5101, 7200/7201 = mean 4.2 / 3.3 / 7.0 (7200 crop includes the moving boat hull), nothing tile-shaped. No visible waves, but T1 (transmission on) had no waves in this state either, so whether the skip removes wave/glitter shading is UNPROVEN; needs a run in the T0-like state that reaches the chase (7400+). Splash particle still draws (4650); no wake foam seen (boat slow at 7200), open-water chase not reached. Z 4650 (= approx. T0 3900, different moment: splash vs diver mid-air) is a uniform near-black navy (raw crop mean RGB 14,19,28, stddev ~4 vs T0 27,49,75, stddev ~7), darker than Z's boat-scene water. |
| 2 | Sky/lighting | state | Far fewer clouds: mostly clear blue sky (5100, 5500, 7200 vs cumulus in T0 4400, 4800, 6600; one cloud at 4800); warmer, harder sunlight. Same as T1, so a run state, not attributed to the skip. Green glowing bushes of T0 (4800, 6600) not seen. |
| 3 | Faces | SHINY | Counsellor scene: Lucia has specular highlights on nose tip, eyelids and a white streak on the cheek (3000, 3500, 3900, 4000) vs matte T0 2500/3000. The known intermittent issue (T1 had it too); boat men (4800-7100) look normal. |
| 4 | Other | same as T0 | Untextured mannequins at 4600 (bridge jump) as in T0/W3; 4550 dark garbled frame during a cut. |

Perf (heavy >=3000 draws): n=23, 20.3 fps, 53.3 ms/frame, 36.3 ms preparing. T0 over its first 23 heavy samples: 22.8 fps, 45.9 ms, 33.4 prep (full run 22.2 / 48.9 / 33.4). No gain from the skip; the ~7 ms slowdown matches other post-T0 runs on the same build (T1 +7 ms, X1 +6 ms), so it is not attributable to the skip.
Telling frames: Z 5100 vs T0 4400 / T1 4100, Z 5500 vs T0 4800 / T1 4500, Z 7200 vs T0 6600 (dark mirror, no tiles vs turquoise/mint + tiles). Sheet: bvh-runs/reviews/Z-water.png (rows T0 | Z: 3900/4650 approx., 4400/5100, 4800/5500, 6600/7200; last row Z pair 4800/4801).
Summary: skipping CS_Transmission removes the light turquoise/mint AND the tiles, gives a stable dark blue with no garbage or flicker. Its effect on waves/glitter/wake foam is open: this run was in the calm/no-cloud state and exited at 7650 before the chase.

## 20261126-165355-cfauto-AA1 + 20261126-170034-cfauto-AA2  (reviewed 2026-11-26 17:20) - BOTH BAD STATE, chase question still OPEN
Settings: = Z (capture9.exe, same WAVE_WIDE_ONLY, VICTORY_SKIP_PIPELINES=cad2edef5ecea3ba = CS_Transmission skipped = released play build), StopAt 9000. AA3 not run (coordinator stopped the series: Z, AA1, AA2 all landed in the bad state; skip being reverted).

AA1 (exit -1 after StopAt, last frame 9100; timing ~+700 behind T0 like Z: AA1 5500 = T0 4800, AA1 7200 = T0 6600, AA1 8400 ~ T0 8000 chase):
| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | State | BAD | Hazy whitish cloudless sky (4500 aerial, 4800/4850 title), clear blue sky in the boat scene (5000-6600), calm mirror water. "Cloud cube": a box-shaped white cloud block with straight edges (7200 behind Jason, 7800 left edge). |
| 2 | Chase water | uniform, NO waves | Chase reached (8200-9100): water uniform dark slate/blue-grey with a sharp sun glint, no tiles, no turquoise, no black holes. But flat mirror: no waves, no glitter, NO wake foam. The boat does not move in the chase (8200-9100 nearly identical framing, "Accelerate / Brake and reverse" hint on screen), so no wake could appear anyway. T0 8000/8600 (good state, transmission on) = moving boat, wake foam, waves, glitter, but turquoise + tiles; console f15/f17 = dark blue choppy water + big wake. So waves/glitter/wake with the skip remain UNPROVEN (no good-state run). |
| 3 | Flicker | OK | 8400/8401 water crop diff mean 1.4 (max 32px block 2.1). 7800/7801 is a trees/plane shot (diff 17.6 from camera/plane motion, no water in crop). |
| 4 | Faces | shiny-ish | Lucia 3500/4000 with specular on nose/forehead (bad-state look). Boat men normal. |

AA2 (killed by coordinator at ~6200; timing ~600-700 AHEAD of T0: boat talk already at 3500, AA2 4800 ~ T0 5300 dialogue, "Manatee One" at 5700 vs T0 6600; chase not reached):
| # | Check | Score | Notes (frames) |
|---|-------|-------|----------------|
| 1 | State | BAD | Mostly clear sky, calm dark mirror water (3500-5800); "cloud cube" again (5400 box-shaped cloud behind the boat, 3500 too). |
| 2 | Water | uniform dark, no tiles | Dark blue mirror, no tiles/turquoise (4400-5800). 4800/4801 crop diff 9.6 is the face/shirt (talking), not water. |
| 3 | NEW | regression? | Dark/black blotches on Jason's grey shirt and cap (4800, 4900, 5000, 5450) - not seen in T0/AA1 (clean white shirt). Hawaiian shirt neon/oversaturated (4000-5500). |
| 4 | Faces | OK | Boat men look normal/matte. Counsellor scene too short to judge (2500). |

Perf (heavy >=3000 draws): AA1 n=32 21.7 fps, 48.8 ms/frame, 34.3 prep; AA2 n=25 20.8 / 52.7 / 34.4; T0 n=38 22.2 / 48.9 / 33.4; Z n=23 20.3 / 53.3 / 36.3. No meaningful change from the skip.
Sheet: bvh-runs/reviews/AA-waves.png (rows: T0 4800 | AA1 5500 | AA2 4800 | AA2 5450 blotches; T0 6600 | AA1 7200 cloud cube | AA2 5700 | AA2 5400 cloud cube; T0 8000 | AA1 8400/8401 | console f15; T0 8600 | AA1 9000 | AA1 7800 | console f17).
Summary: 3/3 skip runs (Z, AA1, AA2) in the bad state vs T0 good; with the skip the chase water is uniform dark and stable without tiles, but waves/glitter/wake foam could not be checked (bad-state mirror water + boat not moving in AA1's chase).

## 20261126-170756-cfauto-BS1-firstcopy  (reviewed 2026-11-26 17:15, manager) - PARTIAL, GOOD state
Settings: victory-play-capture10.exe = fresh byte-identical copy of capture9 (first run of that file), series-s, WAVE_WIDE_ONLY base only, NO skip (= T0 settings). User closed it at frame 6000 (exit 0). cargo build ~17:12 overlapped (CPU-perturbed).
State: GOOD - cumulus clouds (3500, 4800, 5100, 5800), rippled water; water = turquoise + dark tiles as T0 (transmission on, expected). Faces: counsellor 2500 fine (Lucia not in sampled frames).
Focus log (from 17:10, boot 17:08-17:10 not logged): 10 samples game foreground, 29 not (user switched to WindowsTerminal/Discord from 17:10:26).
Perf (heavy): n=19, 20.2 fps, 55.6 ms, 35.2 prep (short run, cold-ish).
Sheet: bvh-runs/reviews/BS1.png (2500 3000 3500 / 4400 4800 5100 / 5500 5800 6000).

## 20261126-171256-cfauto-CG1  (reviewed 2026-11-26 17:24, manager) - PARTIAL, GOOD state
Settings: victory-t-cg1.exe = fresh copy of victory-keepactive-capture.exe (10a2c946 + KEEP_ACTIVE), series-s, transmission ON, VICTORY_KEEP_ACTIVE=1, VICTORY_WAVE_WIDE_ONLY=6871d6e4b3ac9a10,926c46bab3b86bd6,a10179ab7eda0dc3,369cbe906ea72764,2cc4c197ee29e291 (tester list: 5dc3b259/6f225b64 NOT wide). User closed it in the chase at 7850 (exit 0). Timeline ran far ahead (chase already at 5100-7850).
State: GOOD - cumulus clouds (5500, 6600, 7700, 7850), choppy dark-blue water with glitter and white wake, very close to console f15/f17. No turquoise tiles in sampled frames.
Defects: user saw (top-down chase view, not in captures) BLACK rectangular blocks around the boat + stair-stepped shorelines, Hawaiian shirt wrong -> matches TRANSMISSION-CAUSE (rows 4-7 of 8x8 tiles unwritten with 5dc3b259/6f225b64 narrow). Captured 960x540 chase crops (reviews/CG1-chase-crops.png) show no obvious blocks behind the boat. 7500 = mission FAILED screen (boat could not be driven).
Focus: game foreground only 17:12:58-17:13:08, then Discord/WindowsTerminal for most of the run (31 yes / 47 no) -> unfocused DURING boot, yet GOOD (KEEP_ACTIVE=1 hides focus loss; consistent with the focus hypothesis, not proof).
Perf (heavy): n=37, 21.0 fps, 54.2 ms, 33.8 prep.
Sheet: bvh-runs/reviews/CG1.png (3100 4400 5100 / 5500 6600 7200 / 7500 7700 7850).

## 20261126-171944-cfauto-UN1  (2026-11-26 17:28, manager) - PARTIAL, closed by main at frame 3500
Settings: fresh copy of victory-keepactive-capture.exe, VICTORY_KEEP_ACTIVE=1, transmission ON, VICTORY_WAVE_WIDE_ONLY = union (5dc3b259,6f225b64,926c46ba + 6871d6e4,a10179ab,369cbe90,2cc4c197).
Result: union list = old turquoise water (user saw it live; captures stop at 3500, before the boat). The 4 extra programs do not fix the sea. Faces matte at 2500/3000. Focus: 15 yes / 21 no. Sheet: bvh-runs/reviews/UN1.png.

## 20261126-205008-cfauto-MEM4  (frame reviewer, 2026-11-26 20:58) - GOOD, no regressions vs NX1
Exe: play-coolfox\victory-t-mem4.exe, series-s. Switches (AUTO_SET): NX1's set (WAVE_WIDE_ONLY tester list, KEEP_ACTIVE, FRAME_UNCAP, GUARD_OUTSIDE, CARD_CHANGED_LIST, CACHE_CORES, ABSENT_ONCE, SETTLE_ROOM, CHECKS_BEFORE_HOST, ASK_EARLY=2, BURY_LAG=16, TITLE_PRIORITIES=0) + NEW: AMBIENT_HUE=1, LIBRARY_STORE_LATER=1, LIBRARY_SAVE_S=300, TARGETS_ROOM_SETTLED=1, TARGET_PRIORITY=1 (+ residency/copystat logging).
Timing: MEM4 runs ~+900-1250 frames behind NX1 (logo/title screens to 3600). Matches: officer 3850=NX1 2600; "I see on your form" 4950=3900; "father's address" 5000-5100=3950-4000; "Are you sure" 5250-5300=4200; counsellor 5350=4250; "billionaires" 6750=5850; "when they're like" 6950=6050; "freak club" 7150=6250; "psychopaths" 7450-7500=6600-6650; "VPN" 8350=7400; "Stay close behind me" 9750=8850; "you drive" 9850=9000. Captures to 12000.

| # | Check | Result | Frames |
|---|---|---|---|
| 1 | Lucia / counsellor faces | PASS | 4950, 5050, 5350: matte, clean skin, same as NX1 (blocky shadow edge on Lucia's face is in NX1 too) |
| 2 | Officer face | PASS | 3850: clean. The man behind her is lit (glasses, face); in NX1 2600 he is a black silhouette |
| 3 | Hawaiian shirt | PASS | 6950, 7500, 8350: floral red/white/yellow on navy, same as NX1 |
| 4 | Beer labels | PASS | 7150, 8350: white/red labels |
| 5 | Far trees / bridge | PASS | 9750, 9850, 10400, 10650: shore green, no magenta patches (NX1 9000 has a faint purple far shore). AMBIENT_HUE=1 is set |
| 6 | Water | PASS (wake not checkable) | 9850-10950: dark blue rippled water, sun glitter, no turquoise/black blocks. The player's boat barely moves in the ride (circles the other boat), so no wake to judge; this is the input, not rendering |
| 7 | Sky | note | No missing-cloud rectangles seen in the ride frames |
| 8 | Other | pre-existing | 6050 (Chapter 1 montage, first visit): pixelated low-detail trees, blank billboard, dark road; 6150 blocky; NX1 5200 has the same kind of blocks. Pop-in, bug 7 |

Perf (heavy >=3000 draws): n=42, 24.0 fps, 44.0 ms, 30.4 prep. NX1 first 41 heavy samples: 22.7 / 48.4 / 32.6 (full NX1 23.7 / 45.2 / 30.4) -> about 4 ms/frame faster on the same stretch. Log: residency "host memory pressure" at frame 3727 (2.9 GB free) and 5746 (2.5 GB free), cleared between. Only the 4 usual refused computes (02384a60, 6b82bc7d, 5dc3b259, 6f225b64).
Crops: bvh-runs/reviews/MEM4-faces.png, MEM4-shirt.png, MEM4-beer.png, MEM4-ride.png, MEM4-shore.png, MEM4-montage-popin.png (left NX1, right MEM4).

### Reference frame table (NX1 = 20261126-183621-cfauto-NX1, MEM4 = 20261126-205008-cfauto-MEM4, both uncapped series-s)
| Scene / subtitle | NX1 | MEM4 |
|---|---|---|
| Title art screens end | 2350 | 3600 |
| Cop scene: "Oh fuck! You gotta let me out" | 2450 | 3700 |
| Officer: "Yeah, we have the baby" | 2600 | 3850 |
| "In the meantime ... hold tight" | 2800 | 3950 |
| "I see on your form" (Lucia) | 3900 | 4950 |
| "you've put the father's address" | 3950-4000 | 5000-5100 |
| "Are you sure that's the best place for you?" | 4200 | 5250-5300 |
| Counsellor face "To start your new life?" | 4250-4300 | 5350 |
| Chapter 1 montage (pop-in) | 4950-5250 | 5950-6200 |
| "Just Like Paradise" title | 5400 | 6300-6350 |
| "y'know, billionaires" | 5800-5850 | 6750 |
| "when they're like" (shirt close-up) | 6050-6100 | 6950-7000 |
| "freak club" (beer labels) | 6250 | 7150 |
| "The psychopaths are in charge" (shirt) | 6600-6650 | 7450-7500 |
| "I use a VPN!" (beer) | 7400 | 8350 |
| "Manatee One" (wide boat shot) | 8000-8100 | 8900-9000 |
| Plane cabin | 8150-8550 | 9050-9450 |
| "Stay close behind me, boys" (bridge) | 8850 | 9750 |
| "Okay, you drive" (bridge, water) | 9000 | 9850 |
| Boat ride with wake | 9200-12450 (player drives) | 9850-11000 (boat barely moves), wake 11450-11550 |
| Swamp / shallows | 11200-11250, 12500-12850 | 11600-12000 |
Cop-scene fps (copfps.py, window "Oh fuck" -> "hold tight"): NX1 2450-2800 median 11.8 fps / 84.7 ms / prep 43.7 (n=5); MEM4 3650-3950 median 13.5 fps / 73.9 ms / prep 45.2 (n=7).

## 20261126-211719-cfauto-CG2  (frame reviewer, 2026-11-26 21:32) - FAIL: perf/VRAM (visuals OK)
Exe: play-coolfox\victory-t-cg2.exe (fever's corgi ports merged on native), series-s. Switches: MEM4's full set + FRAMETIME_DUMP=1, FPS_COUNTER=0. Ended exit -1 at frame 9650 (boat beached -> "FAILED, the boat couldn't be driven" 8900-9050, mission restarted 9300).
Timing: ~100 frames AHEAD of MEM4 in the cop scene (officer 3750 = MEM4 3850). The game SKIPPED cutscenes ("SKIP" prompt at 5150, pure-black frames 5200/5250 with subtitle, 6150/6200): the end of the prison scene (MEM4 5400-5800) and the boat dialogue "billionaires" to "Manatee One" (MEM4 6750-9000) are missing; 6100 "All of them, man" cuts straight to 6250 "A-okay". Input reaching cutscenes, not rendering.

| # | Check | Result | Frames |
|---|---|---|---|
| 1 | Lucia / counsellor faces | PASS | Lucia 4850, 4950, 5150; counsellor 4700, 3950 (dim, same as MEM4) |
| 2 | Officer face | PASS | 3750, clean; background man lit like MEM4 |
| 3 | Hawaiian shirt | PASS (only one shot) | 6000 floral. Close-ups ("when they're like", "psychopaths") not reached (skipped) |
| 4 | Beer labels | PASS (only one shot) | 6000 white label. "freak club"/"VPN" shots not reached |
| 5 | Far trees / bridge | PASS | 6450-7050 green, no magenta (AMBIENT_HUE=1) |
| 6 | Water | PASS | 6850-7400, 9350-9650: dark blue choppy water, full white wake, glitter |
| 7 | Sky | note | No missing-cloud rectangles seen |
| 8 | Other | pre-existing / notes | 7550 top-down beach: black stair-stepped strips around the sand; 8300 dark tilted slab by the sand (open bug 2, beach; no top-down beach shot in NX1/MEM4 to compare). 5650 white blocks on a roof (bridge jump, same as MEM4 6150 / NX1 5200). 5700 near-white frame (jump/dive transition). 3900 near-white frame on "In the meantime, hold tight" (MEM4 3950 shows the baby) = probably a fade |

Perf (heavy >=3000 draws): n=33, 19.7 fps, 78.2 ms, 33.2 prep (MEM4 24.0 / 44.0 / 30.4). Medians 22.7 fps / 44.1 ms / 29.6 prep (MEM4 23.8 / 42.1 / 30.7): the loss is stalls, 4 of 32 heavy samples >100 ms (MEM4 1 of 67).
Cop scene (copfps.py, CG2 3700-3900 vs MEM4 3700-3950): CG2 median 3.5 fps / 283 ms / prep 39.8 (range 2.9-14.3) vs MEM4 13.9 fps / 71.8 ms.
VRAM: card's own memory OVER budget from about frame 6000 to the end: 15.3-15.5 GB in use vs about 14.1 GB budget (max 15488 MB); MEM4 stayed at about budget (13.9 GB at the same stage). Shared peak 8684 MB (MEM4 6437). Consistent with ReBAR moving buffers into VRAM past the budget. Host memory pressure once (frame 3665, 2.7 GB free). Refused computes: the usual 4.
Crops: bvh-runs/reviews/CG2-cop.png (MEM4 | CG2), CG2-faces-shirt.png (MEM4 | CG2), CG2-ride.png (NX1 | CG2), CG2-shore.png (NX1 | CG2), CG2-beach-blocks.png, CG2-skip-black-white.png.

## 20261126-212405-cfauto-BE1  (frame reviewer, 2026-11-26 21:35) - FAIL: turquoise water, black blocks, rainbow face + shirt
Exe: play-coolfox\victory-t-be1.exe (beach agent), series-s. Switches: MEM4's set + WATER_VOLUMETRICS=1, ZERO_VIEW=5dc3b25986622949:s1+80,6f225b641c5b0708:s1+80. Ended exit -1 at frame 5050 (21:27, 3 min in).
Timing: ~1400 frames AHEAD of MEM4 (officer 2450 = MEM4 3850). Cutscenes skipped again: SKIP prompts, black frames 3350 and 3500-3850. "I see on your form"/"father's address"/"Are you sure", the "billionaires"/"psychopaths" dialogue and the beer close-ups are missing.

| # | Check | Result | Frames |
|---|---|---|---|
| 1 | Lucia / counsellor faces | PASS (other lines) | Lucia 2950, 3150 clean; counsellor 2700-2750 (glasses/dim like NX1). The matched subtitles were skipped |
| 2 | Officer face | FAIL | 2450: rainbow noise over her whole face, speckled hand/forearm (MEM4 3850 clean) |
| 3 | Hawaiian shirt | FAIL | 4150 ("Of course I want a fucking beer"): neon pink/yellow/green/cyan blocks instead of floral |
| 4 | Beer labels | PASS (one shot) | 4150 white label |
| 5 | Far trees / bridge | PASS | 4600-4750 bridge and far shore normal (AMBIENT_HUE=1) |
| 6 | Water | FAIL | 4700-5050 bright mint/turquoise open water (turquoise share 19-69% of the water band vs 0-1% in MEM4/CG2/NX1, 16% in T0's chase); black horizontal strips/blocks on the water around the boat 4750-4950 |
| 7 | Sky | note | Not judged (short run) |
| 8 | Shore / shallows / underwater | not reached | Run ended in the shallows approach (4850-5050 = turquoise shallows with black dashes); no top-down beaching shot or underwater |

Perf (heavy >=3000 draws): n=7 only, 21.4 fps, 54.3 ms, 34.5 prep (MEM4 24.0 / 44.0 / 30.4). Cop scene (copfps.py, BE1 2350-2600): median 12.3 fps / 81.4 ms / prep 53.0 (MEM4 3700-3950: 13.9).
Crops: bvh-runs/reviews/BE1-water-face-shirt.png (MEM4 | BE1: 9850/4750 water, 6750/4150 shirt, 3850/2450 officer), BE1-officer.png, BE1-shirt.png, BE1-blocks.png.
Summary: both BE1 changes together bring back the old turquoise water + black blocks AND the rainbow face/shirt, which MEM4 (same switches minus these two) does not have. ZERO_VIEW on 5dc3b259/6f225b64 (the two refused water-transmission programs) or the exe's changes are the suspects.

## 20261126-213125-cfauto-RT1  (frame reviewer, 2026-11-26 21:40) - FAIL: crash (access violation) before any 3D frame; RT not judged
Exe: play-coolfox\victory-t-rt1.exe (victory-rt, diagnostics build), series-s. Switches: NX1's set + AMBIENT_HUE=1 + BVH_BUILDER=1, BVH_TRACE=1, REFLECTION= (empty; the variable is simply unset in env.txt, which reflection.rs reads as off = no `miss`, as intended). No MEM4 library/target switches.
End: exit -1073741819 (0xC0000005) at 21:32:40 local, ~75 s after start. Last capture frame-2300 at 21:32:09; frame 2350 never came, so the frame loop made <50 frames in the last 31 s (a load stall), then the crash. That is the end of the title-art screens (NX1 2350 / MEM4 3600) where the cop scene loads; NX1 needed 8 s for 2350->2400 and MEM4 6 s for 3600->3650 there, so RT1's stall was much longer. Log tail = mass mesh/pixel shader translation + FSR4 "DeserializeComputePipelineStateX FAILED ... falling back to NewBE" (normal); no non-FSR4 "title said" line, no reason printed.
Crash: "unhandled exception 0xc0000005 at victory-image-b99f876b74d4a77f.dll+0x23cf683 (write 0x0)", stack #1 (return address) +0x2215c35. victory-image-b99f... is the cached TITLE image (game code), not the emulator. Cause UNDETERMINED: this looks like the title's generic abort path (null write), which earlier experimental runs also hit at many different points: +0x23cf683 faulted in 20261126-011130-auto-avz (frame 3400, builder off: "a stage of the ray-tracing structure builder, which is off") and 20261126-033616-auto-nv5 (frame 512, REFLECTION=miss, no builder lines); +0x2215c35 was the FAULTING address in 10 runs on 25-26 Nov (crit-check, rD2, rD3, lensW2, hybA, avz2/4/5, b10, b10n; died anywhere from before frame 1 to 3400; none logs a builder line, but 6 have no env.txt). Against "unrelated to RT": RT1 is the only cfauto/NX1-set run to hit it (NX1, MEM4, CG2, BE1 did not), and the RT walker programs were already bound (no-hit line 27 s before the crash). WARN diff RT1 vs MEM4/NX1 (message types): nothing RT1-only; "a GPU address above 40 bits" is in all three.
Structure builder: did NOT run. Only BVH line: "ray node tests answer no hit until the structure builder has run whole (VICTORY_BVH_NO_HIT)" (19:32:13Z, line 7003). Neither "the ray-tracing structure builder runs" nor "... stays off" nor any "bvh trace:" / "structures' sizes" line was logged, i.e. no builder dispatch happened before the crash. No device removed / TDR / DEVICE_REMOVED. Refused computes: the usual 4 (02384a60, 6b82bc7d, 6f225b64, 5dc3b259).

| # | Check | Result | Frames |
|---|---|---|---|
| 1 | Faces (Lucia, counsellor, officer) | not reached | only 2D title art (Jason 2000-2200, Lucia art 2250-2300) |
| 2 | Shirt / beer / far trees / water / sky | not reached | - |
| 3 | RT: eyes glow / wet skin / lighting / reflections / garbage hits | not judgeable | no 3D world frame; the builder never ran, so all rays answered no hit anyway |
| 4 | Garbage on what exists | PASS | 256 account-picker UI, 512 logo art, 1024 blurred loading art (intended blur), 2000-2300 title art: clean, no speckle; 2250 is a fade (darker) |
| 5 | Cutscene skips | n/a | ended before the cop scene |

Perf: no "host: N fps" lines at all (n=0 heavy samples; crashed before gameplay). Cop scene not reached. VRAM: only one memory line, frame 2226: budget changed 15209 -> 13833 MB, 9892 MB card + 2265 MB shared in use (well under budget).
Crop: bvh-runs/reviews/RT1-frames.png (256, 512, 1024 / 2000, 2250, 2300).
Open question for the coordinator: is the crash RT-induced (walkers bound with NO_HIT, BVH_TRACE/COPY_AFTER on via BVH_BUILDER) or the intermittent title abort seen in older non-RT runs? The log does not settle it. One more RT1 run tells: a second crash at the same cop-scene load = RT-related; getting past it = intermittent.

## 20261126-214024-cfauto-VRAM1  (frame reviewer, 2026-11-26 21:55) - FAIL: rainbow shirt + beard; no VRAM gain
Exe: play-coolfox\victory-t-vram1.exe (branch vram 49e2ff34 on native e8fbfc9e), series-s. Switches: MEM4's 17 sets + VICTORY_VRAM_BATCH=1; the log's expansion line confirms it took effect: VRAM_LINE=85 SWEEP_SPARSE=1 POOL_BLOCK_MB=16 RECLAIM_DYNAMIC=1 UNMAPPED_GO=1. LOG adds draw=info. Stopped by the MEM agent at frame 6050 (exit -1, 21:44:05, 3.5 min in; the log ends on a normal stats block, no ERROR/panic/unhandled exception/device removed).
Timing: ~1150-1400 frames AHEAD of MEM4. Matches: "Oh fuck" 2300 = MEM4 3700; officer 2450 = 3850; "I see on your form" 3800 = 4950; "father's address" 3850-3950 = 5000-5100; "Are you sure" 4100-4150 = 5250-5300; counsellor 4200 = 5350; montage 4800-5050 = 5950-6250; "Just Like Paradise" 5150 = 6300; "Every yacht files" 5200-5250 = 6400; "No, I don't want a beer" 5350 = 6550; "billionaires" 5550 = 6750; "Stay close behind me" 5900 = 9750; "you drive" 6050 = 9850. SKIPPED: 5600-5700 are pure black (SKIP prompt at 5550), so the shirt close-ups ("when they're like", "psychopaths"), "freak club"/"VPN" beer shots, "Manatee One" and the plane cabin are missing (rig KBM 200:W*700). The prison scene was NOT skipped.

| # | Check | Result | Frames |
|---|---|---|---|
| 1 | Lucia / counsellor faces | PASS | Lucia 3800, 3900 = MEM4 4950/5050 at 1:1, same matte skin and detail; counsellor 4200 = 5350 |
| 2 | Officer face | PASS | 2300, 2450 clean (no rainbow, unlike BE1). The man in pink behind her is a black silhouette, as in NX1 2600 (MEM4 3850 has him lit): pre-existing |
| 3 | Jason skin (MEM3's broken shot) | PASS | "Every yacht files" 5200/5250 vs MEM4 6400: clean, no pale skin or blotches |
| 4 | Hawaiian shirt + his face | FAIL | 5350, 5550: neon pink/yellow/green/cyan blocks instead of the floral print (MEM4 6550/6750 floral). 3x head crop 5350 vs MEM4 6550: blue/pink blocks in the beard by the mouth and a rainbow block patch on the neck where MEM4 has smooth skin/tattoos. Same look as BE1 4150 |
| 5 | Skin elsewhere | SUSPECT | 4950 pool montage: the woman's upper back and arms are multicolour speckle. No clean reference for that area: CG2 5550 shows her only from the waist down (smooth there), NX1 5150 / MEM4 6150 are mannequins/blocks at that moment |
| 6 | Beer labels | PASS (one shot) | 5550 Jason's bottle: white label with red/blue bands, readable script. The "freak club"/"VPN" close-ups were skipped |
| 7 | Far trees / bridge / sky | PASS | 5900, 6050 vs MEM4 9750/9850: green shore, clean bridge, cumulus, no magenta, no cloud rectangles |
| 8 | Water | PASS (wake not reached) | 5900-6050: dark blue rippled water with glitter, turquoise 0-1% (MEM4 0-1%) |
| 9 | Texture quality / pop-in | PASS | Foliage 5350/5400 1:1 as sharp as MEM4 6550/6600; boat decals ("BORN TO FISH", "BROOKS") sharp. Montage BETTER than MEM4: truck 4900 fully textured (MEM4 6100 untextured mannequin), pool 4950 fully textured (MEM4 6150 blocks). No blurry or missing textures seen |

VRAM (brief.py "memory in brief", 40 of 40 lines parsed; "memory line" 110 lines): the card stays at about budget, no gain. Prison scene 11.4 GB / 82.5 % (MEM4 11.84 GB / 84.3 %, -0.4 GB). Boat scene from 5150 on: 13.5-14.5 GB, 96-104 % of budget (MEM4 6300-6750: 13.6-14.6 GB, 95-103 %). Matched bridge point: VRAM1 6050 13887/13983 MB vs MEM4 9850 13918/13964 MB. Logs cut at "billionaires" (VRAM1 5550, 191 s; MEM4 6750, 210 s): peak 14525 vs 14647 MB; >100 % of budget 3/37 vs 4/41 brief lines; over budget 5 vs 5 memory lines. Shared peak 7348 MB (MEM4 6437), median 5192 (4682). The batch evicts copies but the space stays in our texture blocks: last ~35 s before the cut, filled textures 4.1-7.3 GB (4.1-4.9 after the big let-go at 19:43:25) vs MEM4 5.6-6.2 GB; free inside blocks 4.6-5.4 GB in the last four lines (MEM4 3.2-4.2). Re-upload cost to "billionaires": let go 22.2 GB (MEM4 16.9), made again 7259 copies / 3.30 GB (4737 / 2.36 GB, +40 % MB), waits for card memory 4253 ms (3828). VRAM1 had no skip before 5550, so this window has the same scenes (the skipped part is after it). RAM: PC free min 728 MB (MEM4 646), private max 28.8 GB (28.5). Host memory pressure once (frame 2292, 2.9 GB free). "Card has no room for more" WARN once at 19:41:11 (in MEM4 too).
Perf (heavy >=3000 draws): n=8, 19.2 fps / 58.7 ms / 35.3 prep, medians 23.0 / 43.5 / 29.4, 0 samples >100 ms (max 98). MEM4 over the same elapsed time (to frame 7250, 230 s): n=7, 20.5 / 60.1 / 36.0, medians 24.0 / 41.7 / 29.8, 1 >100 ms. MEM4 full run (perf.py): n=67, 23.8 / 43.5 / 30.8, 1 >100 ms (the 24.0/44.0/30.4 in its block was mid-run). Cop scene (copfps.py, VRAM1 2300-2650 vs MEM4 3700-3950): 15.7 fps / 63.9 ms / prep 38.2 (n=5) vs 13.9 / 71.8 / 39.7 (n=6). Prison 3800-4200: 32.9 vs 32.6 fps. Boat dialogue 5200-5550 vs MEM4 6400-6750: 23.1 fps / 43.2 ms (n=4) vs 25.6 / 39.1 (n=3). Logs cut at "billionaires": VRAM1 heavy n=7 medians 22.8 / 43.9 / 29.5, 0 >100 ms (max 98); MEM4 n=5 medians 23.3 / 43.0 / 31.8, 1 >100 ms (max 128). Perf neutral within noise (the boat dialogue is ~3-4 ms slower on n=3-4).
Log: no crash lines; WARN types = MEM4's (texture changed after upload 219 vs 230, decoration bake 4 vs 4); refused computes are the usual 4 (02384a60, 6b82bc7d, 5dc3b259, 6f225b64).
Crops (left MEM4 unless noted, right VRAM1): bvh-runs/reviews/VRAM1-shirt.png (6550/5350, 6750/5550), VRAM1-shirt-full.png, VRAM1-pool-skin.png (left CG2 5550), VRAM1-faces.png, VRAM1-officer.png, VRAM1-jason.png, VRAM1-ride.png, VRAM1-montage-popin.png, VRAM1-beard.png (3x head, MEM4 6550 | VRAM1 5350), VRAM1-beer.png (MEM4 6750 | VRAM1 5550 bottle).
Summary: FAIL. Rainbow blocks on the Hawaiian shirt and on that man's beard/neck (confirmed), plus suspect speckle on the pool woman's back. This fits the risk named for #332 slot retirement (RECLAIM_DYNAMIC) and SWEEP_SPARSE, but this run cannot separate the batch from its newer base (native e8fbfc9e): BE1 had the same rainbow shirt on a different new exe, and both runs ran ~1400 frames ahead of MEM4. A VRAM1 run with VRAM_BATCH=0 on the same exe settles it. No VRAM gain: evicted copies turn into free space inside our texture blocks, the card stays at 96-104 % in the boat scene, and re-uploads are +40 %. Faces (Lucia, counsellor, officer, Jason), water, far trees and textures/pop-in are fine.

## 20261126-214739-cfauto-CG3  (frame reviewer, 2026-11-26 21:56) - FAIL: rainbow faces (officer, counsellor); cop scene still 3.6 fps; VRAM still over budget with ReBAR off
Exe: play-coolfox\victory-t-cg3.exe (native + fever's 28 corgi ports), series-s. Switches: MEM4's full set + REBAR=0, PIPELINE_BOOK=1, FPS_COUNTER=0 (no FRAMETIME_DUMP); KBM 360:W*500 (CG2/MEM4: 200:W*700). Startup line confirms ReBAR OFF: "Hybrid ReBAR policy ... allow_rebar=false rebar_scratch_mb=0 rebar_ro_mb=0 windows_bar_mb=0 max_vram_pct=0" (CG2: allow_rebar=true, 64/512/1024, 75 %); every memory line shows GPU_UPLOAD (ReBAR) 0 MB. No log line mentions PIPELINE_BOOK, so the log does not show whether it took effect.
End: exit -1 at 21:52:12 (~272 s in), last frame 6850, before the 360 s W hold. Log ends on a normal stats block; no ERROR, panic, unhandled exception or device removed. Probably stopped from outside, not a crash.
Timing: ~650-800 frames AHEAD of MEM4 in the prison scene ("Honey" 3350 = MEM4 4050; "I see on your form" 4150 = 4950; "father's address" 4200-4250 = 5000-5100), ~1450 ahead on the boat ("Of course I want a beer" 5200 = 6550; "billionaires" 5350 = 6750), ~4050 ahead in the ride ("Stay close behind me" 5700 = 9750; "you drive" 5800 = 9850). The cop scene runs 3150 (black) to 3300; "Oh fuck" was not captured.
CUTSCENES SKIPPED AGAIN (2):
- Prison end: "SKIP" prompt at 4300 ("A Jason Duval"), 4400 black, then the montage at 4450. "Are you sure" and the counsellor's "new life" close-up (MEM4 5250-5350) are missing.
- Boat dialogue: 5350 "billionaires", then 5400-5500 pure black, then 5550 "A-okay" plane. Missing: "when they're like", "freak club", "psychopaths", "VPN", "Manatee One", plane cabin.
Both skips happened long before the 360 s W hold (4300->4400 at 21:49:57-59 = ~138 s; 5350->5400 at 21:51:00-01 = ~201 s). focus.txt shows the game losing focus to WindowsTerminal at exactly those moments (game "yes" 21:49:56 -> WindowsTerminal 21:50:01; "yes" 21:50:56 -> WindowsTerminal 21:51:02). focus.txt cannot tell whether a person or a tool moved the focus. The second skip falls at about 200 s, which is the OLD KBM start time (200:W*700), although env.txt says 360. It matches no VICTORY_KEYS time. A focus loss at 21:50:31 (SearchHost, during the montage) produced no skip.
Cross-check of the earlier skips against focus.txt (frame mtimes, ±10 s):
- CG2 6150: focus went to Discord at 21:20:46.
- CG2 5150: the game was in the foreground throughout, with no focus change.
- VRAM1 5600: the game regained focus about 8 s before, from WindowsTerminal, and went Idle right after.
- BE1 3350-3850: focus toggled between the game and WindowsTerminal every 5-10 s.
- MEM4 (no skips): the game was in the background for most of the run.
So a focus change is not the consistent marker. What all 6 skips share is that the game was in the foreground at or just before the skip. Likely trigger: input reaching the focused game window (keys, alt-tab), not the scripted KBM. Not proven. The boat dialogue is still not covered.

| # | Check | Result | Frames |
|---|---|---|---|
| 1 | Officer face | **FAIL** | 3200 ("She just walked out and left it here"): rainbow speckle over the officer's whole face (side view). NX1 2650 has the same angle and is clean; MEM4 3850 and CG2 3750 are clean. Same look as BE1 2450 |
| 2 | Counsellor face | **FAIL** | 4000, 4050 ("those are steps in the right direction"): rainbow block corruption on chin, neck and choker, plus a flat white wedge over her forehead/glasses. The same shot is clean in MEM4 4850 and CG2 4700/4750. Her earlier shot 3550-3600 looks OK (dim) |
| 3 | Lucia | PASS | 3400-3500, 3650-4350: matte, clean, same as MEM4 4950/5050 (blocky shadow edge as in MEM4/NX1) |
| 4 | Pool woman's skin | PASS | 4650 smooth, fully textured, same as CG2 5550 (VRAM1's speckle not present) |
| 5 | Hawaiian-shirt man: face, beard, shirt | PASS (early lines only) | 5150-5350 floral red/white/yellow on navy, beard and face clean, the same at 1:1 as MEM4 6550/6600/6750. The "when they're like" and "psychopaths" close-ups were skipped |
| 6 | Beer labels | PASS (one shot) | 5200: white/red label, same as MEM4 6550. "freak club"/"VPN" shots were skipped |
| 7 | Far trees / shore / bridge | PASS | 5700-6850: green shore, sand, clean bridge, no magenta (AMBIENT_HUE=1) |
| 8 | Water | PASS | 5650-6850: dark blue choppy water with glitter and a full white wake (the boat moves before the W hold); turquoise 0-1 % (MEM4 0-1 %); no blocks around the boat |
| 9 | Sky | PASS | Cumulus clouds; no cloud rectangles seen in 5550-6850 |
| 10 | Other | regression (minor) / pre-existing | 3350 ("Honey, you don't know how many beds"): the counsellor is a flat low-poly untextured stand-in (no hair, block hands); MEM4 4050 has the full model. This is the first frame after the white 3300 frame, so it is probably pop-in. 3300 near-white frame, like CG2 3900 (fade) |

Perf (perf.py, heavy >=3000 draws): n=19, 17.9 fps / 93.1 ms / 34.9 prep; medians 21.8 / 45.9 / 30.7; 4 of 19 samples over 100 ms (max 381). MEM4 full run: n=67, 23.8 / 43.5 / 30.8, 1 over 100 ms. CG2: n=33, 19.7 / 78.2 / 33.2, 4 over 100 ms. The four CG3 stalls: 2 in the cop scene (283 and 381 ms) and 2 in the montage (267 and 108 ms). Without the cop scene: n=17, 19.7 / 65.0 / 32.4.
Cop scene (copfps.py, CG3 3150-3300): median 3.6 fps / 276 ms / prep 53.4 (range 2.6-9.5, n=7). MEM4 13.9 / 71.8; CG2 3.5 / 283. **Turning ReBAR off did not fix the cop-scene slowdown**, so ReBAR is not its cause.
Other scenes (CG3 vs MEM4 medians): prison 32.8 vs 28.1 fps; montage 14.0 vs 15.9 (CG3 range 3.7-40); boat dialogue 23.2 vs 25.6; ride 22.8 / 44.0 ms vs 26.6 / 37.6 ms (about 6 ms per frame slower).
VRAM (fr_vram.py): the card's own memory is **over budget from about frame 5000 to the end even with ReBAR off**: 15.0-15.4 GB in use vs about 14.2 GB budget (peak 15478 MB, 107 %); CG2 peak 15488 with ReBAR on; MEM4 peak 14647 and about 13.5-13.9 GB at the same scenes. Shared peak 6657 MB (MEM4 6437, CG2 8684). The memory lines show where the extra goes. Texture blocks (filled + free inside the blocks) stay at about 10.3 GB in the boat/ride section (for example filled 6653 + free 3650 MB), vs about 9.4 GB in MEM4 (7215 + 2256). Card copies of title memory: 992 MB, the same as MEM4. In CG2 (ReBAR on) they were about 1540 MB. So CG3 keeps about 1 GB more free space inside our texture blocks than MEM4, and the rest of the gap is not itemised. ReBAR off removes about 550 MB of card copies but does not bring the card under budget (peak still 15.48 GB). The rest of the overrun comes with the corgi ports, or with PIPELINE_BOOK/exe differences. Host memory pressure once (frame 3208, 3.1 GB free), cleared at 21:51:51.
Log: refused computes are the usual 4 (02384a60, 6b82bc7d, 5dc3b259, 6f225b64). WARN types vs MEM4 add only "retired host resource queue grew past threshold" (also in CG2) and a GPU-address-above-40-bits variant.
Crops (left MEM4 unless noted): bvh-runs/reviews/CG3-officer.png (left NX1 2650, brightened; right CG3 3200), CG3-counsellor.png (MEM4 4850, CG2 4700/4750, CG3 4000/4050), CG3-cop.png (MEM4 3700-3950 | CG3 3150-3300), CG3-lowpoly-3350.png, CG3-lucia.png, CG3-pool.png (left CG2 5550), CG3-shirt.png, CG3-ride.png, CG3-shore-wake.png (CG3 only), CG3-skips.png (CG3 4250-5600 sheet).
Summary: with ReBAR off, the cop-scene slowdown (3.6 fps) and the VRAM overrun (about 15.4 GB vs 14.2 budget) are unchanged from CG2, so neither comes mainly from ReBAR. New in CG3: rainbow corruption on two faces (officer 3200, counsellor 4000/4050) that CG2 and MEM4 did not have. Per the run descriptions, CG2 had the same ports with ReBAR on. Untested differences: REBAR=0, PIPELINE_BOOK=1, CG2's FRAMETIME_DUMP=1, and the exes themselves (both deleted, so their identity cannot be checked). Another suspect is the intermittent rainbow seen in BE1/VRAM1. Both rainbow shots fall in the cop-scene stall and host-memory-pressure stretch (pressure from frame 3208 until 21:51:51). The boat dialogue was skipped again before the W hold, so the scripted W cannot be the trigger.

## 20261126-220425-cfauto-CLEAN1  (frame reviewer, 2026-11-26 22:10) - NO DATA: killed 1 s after launch; library question NOT answered (neither CLEAN nor CORRUPT)
Purpose: the exact MEM4 exe (victory-mem-safe-capture.exe, copied as victory-t-clean1.exe), MEM4's launcher set + PIPELINE_BOOK=1, KBM 360:W*500, with cache-coolfox\pipelines\host-pipelines.bin moved aside, to tell a damaged shared pipeline library apart from corruption in the native build itself.
- exit.txt "exit -1" at 22:04:26, 1 s after the start (22:04:25). victory.log (1060 bytes) stops after the "frame rate: our clock 16.667 ms" line. MEM4's next line was "host wave lanes" / "host D3D12 device ready", so the game died before the D3D12 device was created. frames\ is empty (0 frames). No Windows System/Application events in that window (no TDR, no crash report).
- Cause: RT1b's own runner killed it. Flip-run.ps1 spends 20 s after its own kill killing any victory* process it finds. RT1b was killed at about 22:04:12 (exit.txt 22:04:17), so that loop ran until about 22:04:37. CLEAN1 started during it because clean1.ps1 did `New-Item RUN-CLAIM -Force` and then `Remove-Item RUN-CLAIM`. That overwrote and deleted RT1b's claim, which was still held (queue-run keeps it through run-test2's 25 s tail). CLEAN1's queue-run then saw the PC as free.
- No relaunch or second process: last-auto-run.txt still points at CLEAN1, no later run folder, no victory process afterwards, focus.txt is only the focus logger still ticking ("no WindowsTerminal").
- The test can still be redone as planned: host-pipelines.bin is still absent (only host-pipelines.bin.suspect-2132, 452 MB, 21:59:59). known-pipelines.bin (21:48) and known-shaders.bin are untouched. The dead process wrote nothing.
- Launcher difference vs MEM4 to fix before the rerun: Run-cf-auto.cmd (edited 21:54:56) now sets VICTORY_LIBRARY_SAVE_S=60 after the AUTO_SETs, so CLEAN1's env.txt has 60 where MEM4 had 300. The only other env differences vs MEM4 are the intended ones (PIPELINE_BOOK=1, KBM 360:W*500, frames to 16000). A 60 s library save also bears on the library-damage hypothesis itself: the library is written mid-run 5x as often.
- Checks 1-10 and perf (abc.py): not possible, no frames. No crops written.
- Note: the coordinator put CLEAN1's death down to a stale STOP-RUN after 35 s. The files don't fit that: exit.txt was written at 22:04:26, 1 s after the start. Flip-run only checks STOP-RUN after its first 15 s sleep, so a STOP-RUN kill could not come before about 22:04:40. The rerun is CLEAN1b, below.

## 20261126-215343-cfauto-RT1b  (frame reviewer, 2026-11-26 22:15) - FAIL: two processes, both broken in different ways; builder STARTED, no hang
Exe: play-coolfox\victory-t-rt1b.exe (branch rt = native e8fbfc9e + RT fixes incl. 8a5ffb82), series-s. Switches: MEM4's 17 sets + BVH_BUILDER=1, BVH_TRACE=1, REFLECTION= (empty), LOG adds reflection=info.
**Two processes in one folder.** Process 1 (P1) ran 21:53:43 to about 21:59:54: last capture frame-8500 at 21:59:54, frame 8550 never came. A second process of the same exe (P2) started at 22:00:06 under the same rig cmd. Nobody relaunched it; NB2 did the same at 20:47. P2 TRUNCATED victory.log and overwrote frames 2000-6700. Main stopped P2 at 22:04:17 with exit -1 (exit.txt). So the log, abc.py and the P2 copfps below are P2's. P1's log facts were read live before the overwrite, up to 19:56:58Z. P1's frames 5900-8500 are kept in scratchpad rt1b\p1run\frames. All P1 crops were made before their frames were overwritten (checked by file times).
**The run folder is now a HYBRID:** frames 2000-6700 are P2 and 6750-8500 are P1. Don't run sheet.py on it as one run. P1's exit code is UNKNOWN; the "exit -1" in exit.txt is P2's. Windows has nothing on P1's end: the Application/System logs have no events at all from 21:50 on (log readable, 18450 records), and there is no new dump in %LOCALAPPDATA%\CrashDumps.

### Log
- **P1 builder STARTED:** "the ray-tracing structure builder runs: all of its programs have host pipelines pipelines=53 from=2549 dropped_before=0 again=false" at 19:54:34.198Z (21:54:34 local, frame 2548/2549, the first 3D frame of the cop scene). "ray node tests answer no hit until ... (VICTORY_BVH_NO_HIT)" came at 19:54:34.016.
- **No "waits for its programs" line:** all 53 were made by the first dispatch (8a5ffb82 works: no 30-s stall, no watchdog).
- **One "dropped 368.2/frame ... a stage of the ray-tracing structure builder, which is off" (19:54:35.43), not repeated.** Per pipeline.rs builder_runs, the deciding dispatch returns false and sets rests = frame+1, so the rest of frame 2548's builder stages are dropped under that label. That is expected, not a contradiction with dropped_before=0. BUILT (no-hit lifted) is set at the first builder dispatch from 2549 on; there is no log line for it.
- **P1 builder kept running:** no "rests for this frame" or "stays off" warnings. "the structure builder may store in a title buffer" lines continued. The bvh trace ends at frame 2676 after 5999 lines; that is the 6000-line cap (memory.rs:1103), not the builder stopping.
- **P2 builder:** started the same way at 20:01:06.40Z, from=3222, dropped_before=0, no waits. It produced output: all 1308 "size of" trace lines go from 0x0 to a nonzero size (e.g. frame 3224: 0x0 -> 0x20e00, 0x0 -> 0x133900).
- **No crash lines in either process:** no watchdog, unhandled exception or device removed in P1 (to 19:56:58Z) or in all of P2.
- **P1's end reason is unknown (log overwritten).** Its last frames, 8150-8500, are a normal boat ride (wake, bridge, subtitles "whatever happens, I am not diving in there" to "pokin' around for that brick"), with capture spacing 2-6 s per 50 frames. The new process was up 12 s after the last capture, which is too short for a 30-s hang watchdog, so the end was quick (crash or title exit). Memory hint: at 19:56:58Z P1 had the card at 15170 of 14298 MB (106.1 %) and the PC at 1992 MB free "under pressure". P2 reached 639 MB PC free and the card at 108 %.
- **Refused computes:** the usual 4 (02384a60, 6b82bc7d, 5dc3b259, 6f225b64).
- **P2 WARN types vs MEM4/VRAM1:** the same set, plus three that only RT1b has:
  - 50x "title memory by address: shaders touched pages that had no copy (those accesses read 0 or were dropped)", frames 3224-5300 (first one 378 pages, 2 frames after the builder started). This is a LEAD for P2's shiny skin, not a cause: pipeline.rs:384-389 names "shiny, sweaty skin" as what walkers show when they read bytes that are not structures;
  - 1x "a dispatch without a host pipeline dropped" (20:01:03, at the builder start);
  - 2x "method not implemented" (pipeline state slot 0x58, command list slot 0x1a8, 20:01:03).
- **Pipelines "being made":**
  - P1: 544 -> 287 -> 163 -> 59 -> 1 on the title screens (19:53:50-19:54:10), 224/343/144 at the cop-scene load, 46 in the builder-start window, then 0, except one "dropped 10.0/frame ... being made" at 19:56:14.
  - P2 (warm cache from P1): 367 -> 0 by 20:00:32, 92/60 at the load, then 0 (2 twice).
  - Cold-cache confound: P1 only.

### Timing
- **P1 (~1000-1650 frames AHEAD of MEM4):** cop car 2550 (MEM4 3650-3700); officer 2750 = 3850; "hold tight" 2950 = 3950; "father's address" 4000 = 5050; "Are you sure" 4200 = 5300; counsellor 4250 = 5350; montage 4650-4950 = 5900-6200; "Just Like Paradise" 5050-5100 = 6300-6350; "Every yacht files" 5150 = 6400; "when they're like" 5600 = 6950; "freak club" 5750 = 7150; "psychopaths" 6000 = 7450; "VPN" 6700 = 8350; "Manatee One" 7200-7250 = 8950-9000; plane cabin 7350-7600 = 9200-9450; "Stay close" 7850 = 9750; "you drive" 7950 = 9850; boat ride with wake 8000-8500.
- **P2 (~450-700 frames ahead):** "Oh fuck" 3250 = 3700; officer 3450 = 3850; "hold tight" 3650 = 3950; "I see on your form" 4600 = 4950; "father's address" 4650 = 5050; "Are you sure" 4850 = 5300; counsellor 4900 = 5350; montage 5400-5600; "Just Like Paradise" 5750-5800 = 6300; "Every yacht" 5850 = 6400; "when they're like" 6300 = 6950; "freak club" 6450 = 7150; ended 6700 ("Fuckin' cluckin'").
- **No cutscene skips in either process:** no SKIP prompt, no black gaps. P2's frame-3200 is black: its own load.

### Checks
| # | Check | P1 (21:53-21:59, frames 2000-8500) | P2 (22:00-22:04, frames 2000-6700) |
|---|---|---|---|
| 1 | Builder start / crash | STARTED at 2549, ran on; process gone within ~12 s after frame 8500 (reason lost) | STARTED at 3222; stopped by main |
| 2 | Eyes glow | PASS: Lucia 3000-4250, Jason 5150, pilot 7400 normal | PASS: Lucia 4650/4850, Jason 5850 normal |
| 3 | Wet / shiny skin | PASS: Lucia 4200 matte, pilot 7400/7450 matte (crops p1-faces-2x, p1-cabin-skin) | **FAIL**: Lucia 4650/4850 glossy white highlights on the nostrils, under the nose and on the lips (MEM4 5050/5300 matte). Jason 5850: white specks on his cap and a white blob on his eyebrow and lip corner |
| 4 | Garbage hits | **FAIL**: the Hawaiian-shirt man's whole face is a grey/white tile mosaic at 5450-5600 (texture collage over skin and glasses); rainbow speckle in his beard at 6700. Blue instead of black hinges on the console (5600/6000). Cyan outline along the treeline against the sky at 5150. Floating foliage clumps and a smeared streak in the sky at 2600 | white specks on Jason's cap/face 5850 (row 3) |
| 5 | Lighting vs MEM4 | Prison much DARKER: mean luminance 23-39 vs 46-58, near-black 48-77 % vs 7-19 % (4000/4200/4250 vs 5050/5300/5350). Lucia's shadow edge is SMOOTH where MEM4 has a blocky staircase edge, with a red cast on her shadow side (3000/3050/4000). Outdoors about MEM4's level (mean within ±7); shadow sides a bit more filled (5600: 3 % near-black vs 16 %; backlit Jason at 7850 lit where MEM4 9750 is a silhouette). Sky deeper blue | Prison much BRIGHTER: mean 59-76 vs 46-47; room walls/props visible. Cop car at night is lit (3250 mean 41 vs MEM4 3700 mean 12, near-black 22 % vs 95 %). Outdoors: hazy pale sky, nearly cloudless |
| 6 | Cop scene content | **ODD**: 2550 daylit car with the woman being put in (MEM4/NX1: dark night car). 2600/2650 show Jason standing in a sunlit swamp, under the cop-scene subtitles "I gotta get back to the coffee shop!" / "Something about a coffee shop. She left something behind." NX1 2400 shows the dark car under that subtitle. So the shots differ, and lighting there is not like-for-like | shots as in MEM4 (car, police station). The night car is LIT in both processes (P2 3250 mean 41 vs MEM4 3700 mean 12). That is the one lighting change common to both processes; the swamp shots are P1 only |
| 7 | Officer / counsellor | PASS: officer 2750 clean, no rainbow (the man behind her is a black silhouette, as in NX1); counsellor 4250 clean, darker lenses | PASS: officer 3450, counsellor 4900 no speckle |
| 8 | Hawaiian shirt | **FAIL**: neon green/cyan/pink at 5300-6700 (MEM4 floral). Same class as BE1/VRAM1 (pink/yellow there), crop p1-shirt-vs-VRAM1. NOT simply "the base": P2 (same exe and env) is floral. Correlation in RUN-REVIEWS: runs ~1000-1650 frames ahead of MEM4 (BE1, VRAM1, P1) have the rainbow shirt; runs at or near MEM4's timing (P2 at 450-700 ahead, CG2, MEM4) are clean | PASS: floral at 5950-6700 |
| 9 | Beer labels | PASS: 5750, 6700 white/red labels | PASS: 6450 |
| 10 | Far trees / bridge | PASS: 7850-8500 green shore, bridge clean | not reached (bridge) |
| 11 | Water | PASS: 7850-8500 dark blue, choppy, sun glitter, full white wake (the player drives this time), turquoise 0-5 %, no black blocks (p1-water-2x) | **FAIL**: flat MIRROR water with no waves or ripples and perfect reflections of the shore/boats (5700, 5750, 5850, 6450 vs MEM4 6300/6400/7150). The sky is nearly empty, with lone puffy cloud blobs (5850/5900) where MEM4 has full cumulus/cloud banks. **Cloud cube** = probably 6400: two blurred dark-grey RECTANGULAR bars in the clear sky, upper right (crop p2-cloudcube-6400); not in 6450/6500 |
| 12 | Montage pop-in | pre-existing (blank billboard 4800, mannequins 4850, grey slabs 4900) | same (5500/5550) |

### Perf
- **P1 log gone:** abc.py is impossible for P1. Lines read live:
  - builder-start window 4.5 fps / 224 ms (prep 59);
  - then 8.4/118, 11.8/85, 4.5/221, 10.9/91 (19:54:35-56).
- **P1 cop scene** (copfps.py 2550-2950, read before the overwrite): median 10.9 fps / 91.4 ms / prep 55.5 (n=7), vs MEM4 3700-3950 13.9 / 71.8 / 39.7.
- **P1 frame counts over matched subtitles:** "Every yacht" -> "VPN" took 1550 frames vs 1950 in MEM4, so about 20 % fewer frames per second.
- **abc.py 60 400:**
  - RT1b = P2, which only reaches 246 s: 36 lines; heavy n=9, median 18.4 fps / 54.3 ms / prep 40.4 (mean 59.5 ms), 0 >100 ms; VRAM median 93.9 % max 108.5 % of budget, shared median 5668 MB; submitting thread worked 46.2 ms/frame.
  - MEM4 over the same 60-250 s: heavy n=7, 24.0 / 41.7 / 29.8, 1 >100 ms.
  - MEM4 over 60-400 s: heavy 25.4 / 39.5 / 28.9; VRAM median 95.6 % max 103.2 %, shared 4724; thread 36.8 ms.
- **P2 scene-matched (copfps.py):**

  | Scene | P2 frames | P2 fps / ms / prep | MEM4 frames | MEM4 fps / ms / prep |
  |---|---|---|---|---|
  | Cop scene | 3250-3650 | 16.9 / 59.2 / 45.5 | 3700-3950 | 13.9 / 71.8 |
  | Prison | 3700-5300 | 26.5 / 37.8 / 31.5 | 4000-5650 | 32.5 / 30.7 / 25.2 |
  | Boat dialogue | 5850-6700 | 19.5 / 51.3 / 37.4 | 6400-7250 | 25.1 / 39.9 / 29.0 |

  So P2 was 7-11 ms/frame slower than MEM4 in the prison and boat scenes. That is not cleanly the cost of RT: P2 also had flat water, an empty sky and memory pressure. P2's cop scene was faster.
- **VRAM:** over budget in the boat scene in both processes (P1 106 % at about frame 5100; P2 103-108 % from about 5700). "Under pressure" brief lines: P2 34 in 4 min; MEM4 99 over its whole run.

### Summary
- **The builder fix works.** It started at the first 3D frame in both processes, with no 30-s stall and no watchdog.
- **The visuals are not consistent between the two processes of the same exe and env:**
  - P1: dark prison with a smooth soft shadow edge, wrong cop-scene shots, mosaic face, neon shirt, good water.
  - P2: bright prison with wet-looking lips/nose, white specks on Jason, correct shirt, flat mirror water, a nearly cloudless sky.
- **P2's flat water may be the known warm-cache flat-water bug** (FLATWATER-CAUSE.md). That bug is not tied to RT; P2 was the first warm-cache start of this exe.
- **The neon shirt follows the timing, not the exe:** it appears in runs far ahead of MEM4, and P2 on the same exe is clean.
- **P1's end and the automatic relaunch are unexplained,** because the relaunch truncates victory.log. The rig should append, or write each process to its own log.

Crops (bvh-runs/reviews/, left MEM4 unless noted):
- P1:
  - RT1b-p1-cop-swamp.png (3750/2600, 3800/2650, 3650/2550), RT1b-p1-swamp-full.png;
  - RT1b-p1-officer.png (left MEM4 3850 crop shows the man in red);
  - RT1b-p1-prison-faces.png, RT1b-p1-faces-2x.png;
  - RT1b-p1-outdoor.png, RT1b-p1-treeline-halo.png;
  - RT1b-p1-shirt.png, RT1b-p1-face-mosaic.png, RT1b-p1-face-series.png (5300, 5450, 6700, 6250), RT1b-p1-mosaic-5600.png (RT1b only), RT1b-p1-shirt-vs-VRAM1.png (left VRAM1);
  - RT1b-p1-beer.png, RT1b-p1-manatee.png, RT1b-p1-cabin.png, RT1b-p1-cabin-skin.png;
  - RT1b-p1-ride.png, RT1b-p1-water-2x.png (RT1b only), RT1b-p1-last-frames.png (8150-8500).
- P2:
  - RT1b-p2-prison.png, RT1b-p2-lucia-skin.png (MEM4 5300 | P2 4850 | P2 4650);
  - RT1b-p2-jason-skin.png, RT1b-p2-water-cloud.png, RT1b-p2-cloudcube.png (P2 5850, 5900, 5700), RT1b-p2-cloudcube-6400.png (3x).

## 20261126-220833-cfauto-CLEAN1b  (frame reviewer, 2026-11-26 22:30) - CORRUPT: rainbow shirt + beard speckle with a freshly built host pipeline library -> the library is NOT the cause
Exe: victory-t-clean1b.exe, a copy of victory-mem-safe-capture.exe (the MEM4 exe), series-s. The log says "no host pipeline library yet; starting an empty one", so it was a true cold start. env vs MEM4: + PIPELINE_BOOK=1 (reads known-pipelines.bin, 83593 pipelines, file written 21:48:45 during the CG3 era), KBM 360:W*500, **LIBRARY_SAVE_S=60** (forced by Run-cf-auto.cmd; MEM4 had 300).
Cache now: the run wrote a new cache-coolfox\pipelines\host-pipelines.bin (156.6 MB, saves at 22:10:35 and 22:11:41) next to host-pipelines.bin.suspect-2132 (452 MB, 21:59:59). Both left alone. The next run will load the 157 MB CLEAN1b library unless it is moved.
Run: 22:08:33-22:13:45, auto-stopped at about 300 s (exit -1 = runner kill), last frame 8150 (boat dialogue, "I'm a picture of health"). The ride, bridge and swamp were not reached. One process: one "D3D12 device ready", log continuous from 20:08:34Z to 20:13:40Z, no relaunch, no overwritten frames. Cutscenes played through: the whole boat dialogue is present 6000-8150. Focus (focus.txt): the game was mostly in the background (Discord/WindowsTerminal) with short foreground spells: 22:10:25-40, 22:11:21-41, 22:12:16-26. The shirt is already broken at 6050 (about 22:12:0x), so the corruption does not follow focus.
Matches (CLEAN1b = MEM4): "they're gonna send someone" 3700 = about 3900; "those all are steps" 4400 = 4850; "I see on your form" 4500 = 4950; "father's address" 4550-4600 = 5000-5100; "To start your new life?" 4800 = 5350; Just Like Paradise 5800 = 6300; "No, I don't want a beer" 6050 = about 6550; "All of them, man!" 6100 = 6600; "billionaires" 6250-6300 = 6700-6750; "when they're like" 6450-6500 = 6950-7000; "freak club" 6650 = 7150; "psychopaths" 7000-7050 = 7450-7500; "I use a VPN" 7850 = 8350.

| # | Check | Result | Frames |
|---|---|---|---|
| 1 | Officer face | NOT CAPTURED | The cold start ran the cop scene at 1.8-3.7 fps (500-770 pipelines being made), so 50 frames took about 20 s. 3600 is fully black and 3650 is black with only the subtitle "Something about a coffee shop" (no 3D drawn; cold-start stall). 3700 (baby, grandmother) is clean. No officer close-up |
| 2 | Counsellor face | PASS | 4400 ("those all are steps"), 4800 ("To start your new life?"): clean skin, glasses and hair at 3x, same as MEM4 4850/5350. No speckle, no white wedge |
| 3 | Lucia | PASS | 4500, 4550-4600 ("father's address"): matte and clean. The stepped shadow edge on her face is pre-existing (MEM4 4950). No white streaks |
| 4 | Pool woman | PASS (other moment) | 5600: a different moment of the montage from CG2 5550, but the bathers' skin is smooth, no speckle |
| 5 | Hawaiian shirt | **FAIL** | Broken in **every shirt frame, 6050-8100**. Neon lime-green, cyan and blue/purple blocks are mixed into the floral pattern, on the sleeves, collar and shoulders: 6100 (large blue/green block on the left front), 6450/6500 (left sleeve, right chest), 6650 (sleeve), 6800-6950, 7000-7100 (collar), 7300 (lime left collar, cyan/purple right shoulder, 3x), 7550-7700, 8100. MEM4 6550-7500: only olive leaves and red/white/yellow flowers on navy. The colours are the same as BE1 4150 and VRAM1 5350/5550, but the shirt there was a whole pastel checkerboard; here the floral print survives and the neon is in patches (partial / milder) |
| 6 | Hawaiian-shirt man: face / beard | **FAIL (one shot)** | 6100 ("All of them, man!"): grey-black speckle blotches on his right jaw, beard and neck (2.5x crop). MEM4 6600, the same shot, is clean. 6450, 7000 and 7300 at 3x are clean. No grey tile mosaic like RT1b 5600 |
| 7 | Beer labels | PASS | 6650 ("freak club") and 7850 ("VPN"): white/red labels, same as MEM4 7150/8350 |
| 8 | Far trees / shore | PASS (boat-dialogue backdrops only) | 6050-8150: green trees and sand, no magenta |
| 9 | Water | PASS (no ride) | 6050-8150: dark blue choppy water with glitter. No turquoise, no blocks. Wake not reached |
| 10 | Other | difference vs MEM4 | 6450: a stair-stepped blue-grey patch on the white boat panel and across the top of the cap (3x); MEM4 6950 doesn't have it (different hand pose; maybe a blocky shadow, unconfirmed). The small pale-blue squares in the sky at 6100/6550/6600/7200 also appear in MEM4 7050/7100 (pre-existing) |

Cold start ruled out as the shirt cause: in the shirt window (20:12:12-20:13:18Z) there were **0 pipelines being made**. Draws dropped without a host pipeline were 100-197 per frame (mostly 120-145), against MEM4's 104-123 at its shirt frames (18:53:34-18:54:25Z) and VRAM1's 68-293 at its corrupt shirt. Comparable, so these are not missing draws from compilation.
Perf (abc.py 60 400; the run only lasted to about 300 s): CLEAN1b n=47, fps median 23.5, 42.5 ms (mean 94.4), prep 31.6, 8 five-second lines over 100 ms, **17 lines with pipelines being made** (cold). MEM4 n=66, 25.2 / 39.7 (mean 55.0) / 28.3, 4 over 100 ms, 2 making lines. Over the same 60-300 s window: CLEAN1b 23.5 / 42.5 / 31.6 vs MEM4 23.9 / 41.8 / 29.5. Cop scene (copfps.py): CLEAN1b 3550-3750 median 3.1 fps / 325 ms / prep 62.3 vs MEM4 13.5 / 73.9 (1019 pipelines being made at 20:09:31, 33 by 20:10:58). VRAM: CLEAN1b card in-use median 101.7 % of budget, max 107.8 % (median 14266 MB) vs MEM4 95.6 % / 103.2 % (13500 MB). The "card has no room for more" and "host memory pressure" warnings come once per run in every run (MEM4 included). In CLEAN1b they were at 20:09:44 and 20:09:56 (cop scene), not at the shirt, so they don't separate clean runs from corrupt ones. Log: the usual 4 refused host pipelines; "texture picked by index changed after its upload" 219 (all runs 200-230).
Library evidence across runs (env.txt + log, by byte size only): MEM4, CG2 and BE1 all loaded a 416,119,348-byte host library, and BE1 was corrupt (but BE1 was a different exe, the beach one, with WATER_VOLUMETRICS/ZERO_VIEW). The library first grew at VRAM1 (441 MB), then RT1b (452 MB). PIPELINE_BOOK=1 is only in CG3 and CLEAN1b; BE1, VRAM1 and RT1b had it off and were corrupt, so it is not needed for the corruption.
Crops (left MEM4 unless noted), bvh-runs/reviews/: CLEAN1-shirt-beard-6100.png (6600:6100, 6550:6050, 2.5x), CLEAN1-shirt.png (6950:6450, 7450:7000), CLEAN1-shirt-beer.png (7000:6500, 7500:7300, 7150:6650), CLEAN1-shirt-sleeve-3x.png (6950:6450), CLEAN1-shirt-shoulder-3x.png (7500:7300), CLEAN1-shirt-chest-3x.png (7450:7000), CLEAN1-shirt-6800-7250.png (CLEAN1b only), CLEAN1-man-face-3x.png (7500:7300), CLEAN1-cap-shadow-3x.png (6950:6450), CLEAN1-counsellor.png / -3x.png, CLEAN1-lucia.png / -2x.png, CLEAN1-cop.png (3850:3700, 3950:3650 black), CLEAN1-pool.png (left CG2 5550), CLEAN1-end-sheet.png (CLEAN1b 7650-8150).
**Verdict: CORRUPT.** The exact MEM4 exe, with no host pipeline library (built fresh in this run), shows the rainbow/neon shirt in every shirt frame and beard speckle at 6100. So the shared host-pipelines.bin is not the cause; the base native build has it, intermittently (MEM4 with the same exe was clean). Remaining differences from MEM4 that were not isolated: PIPELINE_BOOK=1 (known-pipelines.bin from 21:48, not moved aside), LIBRARY_SAVE_S=60, cold start (ruled out above), and run-to-run variation. The face corruptions (officer, counsellor) did not reproduce: the officer was not captured, and the counsellor and Lucia were clean.

## 20261126-221735-cfauto-SP1  (frame reviewer, 2026-11-26 22:28) - PERF: the slots fix works (planning and heaps wait at or below MEM4, ride faster than MEM4), BUT the montage stalled at 4.6 fps while warm (open risk); VISUALS FAIL: green counsellor skin, neon shirt + rainbow beard, no beer labels, neon-lime far trees. Pace was +2450-2700 vs MEM4 (confound), but three of these are new artifact types in the first run with the fix, so the fix is an untested suspect
Exe: play-coolfox\victory-t-sp1.exe = victory-split-capture.exe (victory-corgi tree, built 22:17:23: native + fever's corgi ports + the SPLIT agent's batched retirement in card_steps/sync_heaps + a "retirement in brief" log line), series-s. VICTORY_RETIRE_BATCH_SLOTS is not in env.txt, but retire.rs:758 turns it on unless it is "0", so the fix WAS active. Switches: MEM4's set + REBAR=0 (log: allow_rebar=false, GPU_UPLOAD 0 MB throughout), PIPELINE_BOOK=1, FPS_COUNTER=0, CACHE_DIR=bvh-runs\cache-split, KBM 360:W*500. As in CLEAN1, Run-cf-auto.cmd forced **LIBRARY_SAVE_S=60** (MEM4 300).
**Cold start**: "title pipelines known from earlier runs pipelines=0 shaders=0". cache-split\pipelines started empty; images and shaders are links to cache-coolfox. 947 pipelines were being made at 20:18:21, falling to 109 at 20:19:23, then 0 apart from 1-28 in the montage.
End: exit -1 at 22:23:59, about 384 s in, last frame 8250 (the ride, under the bridge). The log stops in mid-stream at 20:23:52.99 with normal "first bind" lines. There is no ERROR, panic, device removed or relaunch (one "D3D12 device ready"); a Windows Application/System event query for 22:23-22:25 found none. Disk is 38 GB free, so it was not the low-disk stop, and Flip-run's own limit is 660 s. Exit -1 is the same code as earlier outside kills (CG3, CLEAN1b), and focus went to WindowsTerminal at 22:23:49. Most likely stopped from outside (inferred, e.g. STOP-RUN, which leaves no trace), not a crash.
Timing vs MEM4: title art ends 2150 (MEM4 3600, +1450). The cold cop scene ran at 3 fps, so it took only about 150 frames, and the prison was **about +2450**: "visitation" 2350 = 4600; "steps in the right direction" 2400 = 4850; "I see on your form" 2500 = 4950; "father's address" 2550-2600 = 5000-5100; "Are you sure" 2800 = 5250; "new life" 2900 = 5350; counsellor with white lenses 3250 = 5700; "No more stupid shit" 3350 = 5800. The montage stall added about 250 more, so the boat was **about +2700**: "Just Like Paradise" 3700 = 6300-6350; "Every yacht" 3750 = 6400-6450; "All of them, man" 3900 = 6600; "when they're like" 4250-4300 = 6950-7000; "freak club" 4450 = 7150; "psychopaths" 4750-4800 = 7450-7500. **Cutscene skipped**: 5350 "key bumps", then 5400-5450 black, then 5500 "A-okay" (VPN, Manatee One and the plane cabin are missing). Frame 5400 was at 22:21:54, and focus.txt shows the game came to the FOREGROUND at 22:21:48 after 15 s in the background. This is the same pattern as CG3's skips (~258 s in, not at the 360 s KBM). Ride: "Stay close behind me" 5600 = 9750; "you drive" 5750 = 9850.

| # | Check | Result | Frames (SP1 = MEM4) |
|---|---|---|---|
| 1 | Officer face | NOT CAPTURED | Cold-start cop scene: 2150-2300 are black, subtitle-only frames (no 3D drawn), as in CLEAN1b. MEM4 3700/3850/3950 for reference |
| 2 | Counsellor face | **FAIL (green/yellow skin), offset +2450** | 2400 = 4850, 2900 = 5350, 3250 = 5700. Only the skin of the face and neck is green-yellow ("Shrek"), and it looks lit where MEM4 has it in shadow (3250: lit green face vs MEM4 5700, a dark silhouette with white lenses). The "skin only" claim rests on 2900 (wall and cardigan match MEM4); at 2400 the hair (38 vs 31) and haze are also a little brighter. Skin B/R 0.61 / 0.56 / 0.76 (MEM4 0.78 / 0.73 / 0.80; CLEAN1b 0.72 / 0.67; CG2 4750 0.73), and 30-45 % brighter (mean 108/103/97 vs MEM4 81/71/66). Control patches in the same shots: wall 31 vs 30, cardigan 30 vs 31 (2900 = 5350), cardigan 54 vs 48 (2400). The haze in 2400 is a little lighter (wall 67 vs 54). Not the rainbow speckle of CG3/BE1: smooth, a wrong tint. No speckle at 1.2x |
| 3 | Lucia | PASS | 2500 = 4950, 2600 = 5050, 2800 = 5250: B/R 0.47 / 0.51 / 0.51 vs MEM4 0.44 / 0.51 / 0.51; stepped shadow edge as in MEM4. 2350 ("visitation") is a different, brighter camera moment (lit doorway at left, lum 152 vs 36) from MEM4 4600, so not judged |
| 4 | Jason | mild shift, inconclusive | 3750 = 6400: G/R 0.82, B/R 0.54 vs MEM4 0.76 / 0.48, slightly yellower; looks normal by eye. CLEAN1b 0.88 / 0.53 is itself a corrupt run, so not a clean reference. 4500 = 7200 the same as MEM4 (G/R 0.955 vs 0.947, box includes his shirt). Same direction as the shirt man at 3900 (+0.10) |
| 5 | Hawaiian shirt | **FAIL (known bake corruption), offset +2700** | 3850-5350: the whole shirt is neon lime/cyan in every boat-dialogue shot (worse than CLEAN1b's patches, like VRAM1's whole-shirt look). MEM4 6550-7500 is floral on navy. Pace is 2700 frames ahead, far outside the known 500-1650 range, so it does not show the ports are at fault. In the ride (6300, 8150) his shirt is normal brown floral again |
| 6 | Shirt man: face / beard | **FAIL (rainbow beard), offset +2700** | 3900 = 6600, 3x: rainbow speckle over the chin/beard (as VRAM1). Skin hue: 3900 G/R 0.77 vs 0.67 (slightly yellower), 4300 = 7000 0.74 vs 0.71 (normal) |
| 7 | Beer labels | **FAIL, offset +2700** | 4450 = 7150 ("freak club"), 4500 = 7200: the bottles are dark/clear with no white/red label (MEM4: white/red labels). First time seen; CG3 (+1350) and CLEAN1b (+500) had labels. Probably the same pace effect (label texture not ready yet), not proven |
| 8 | Far trees / shore | **FAIL (neon-lime canopies)** | 6300 (beach shore) and 8150 (under the bridge): far tree canopies are flat neon lime. 332 lime pixels in 8150 and 105 in 6300 (G>=150, G-R>=60, G-B>=90). Ride frames elsewhere: NX1 <=5, CG2 <=11, **CG3 0 (same ports, no fix)**, MEM4 <=104 (11800, the same neon hue but in small patches on near swamp foliage at the top edge, not whole far canopies). No magenta (AMBIENT_HUE=1). This is gameplay, not a cutscene. The ride is at +4100 (after the skip), so pace is unclear |
| 9 | Water | PASS | 5600-8250: dark blue choppy water, sun glitter, full white wake (the player drives under the bridge), no turquoise, no blocks |
| 10 | Sky | PASS | Cumulus clouds, no cloud rectangles, 5500-8250 |
| 11 | Other | pre-existing | 3550 pure white frame (bridge-jump transition, as CG2 5700). 6150 a dark camera-down frame |

Perf (abc.py 60 400; plan.py = the "ahead of these" fields of the prep line):
| | SP1 | MEM4 | CG3 | CLEAN1b (cold, MEM4 exe) |
|---|---|---|---|---|
| heavy n / fps med / ms med / ms mean / prep med | 31 / 24.7 / 40.5 / 61.0 / 28.3 | 32 / 25.4 / 39.5 / 44.1 / 28.9 | 19 / 21.8 / 45.9 / 93.1 / 30.7 | 19 / 23.5 / 42.6 / 107.0 / 30.9 |
| all lines >100 ms / making>0 lines | 16 / 13 | 4 / 2 | 12 / 10 | 8 / 17 |
| heavy >100 ms | 3 (montage 20:20:16, 20:20:21; 20:20:49) | 1 | 4 | 4 |
| submitting thread worked (ms/frame) | 36.1 | 36.8 | 39.8 | 38.7 |
| **card-step planning ("the slots")** med/mean/max | **1.80 / 1.77 / 9.4** | 2.00 / 2.02 / 5.8 | **3.60 / 3.71 / 15.2** | 1.90 / 1.95 / 5.7 |
| heaps wait at the end med/mean | **3.80 / 4.00** | 3.30 / 3.52 | **6.80 / 7.24** | 3.90 / 4.21 |
| VRAM card in-use/budget med / max | 99.2 % / 106.5 % (max 14860 MB vs 14078) | 95.6 % / 103.2 % (14647) | 105.2 % / 110.5 % (15478) | 101.7 % / 107.8 % |

After the cold stretch (SP1 115-400 s): all lines 25.2 fps / 39.6 ms med, 7 lines >100 ms; planning 2.00 / 1.96; heaps wait 3.8.
Same scene only (plan.py on each run's ride window): **planning SP1 2.30 | MEM4 3.00 | CG3 6.10 ms med; heaps wait at the end 3.50 | 3.10 | 7.55**. In the montage: planning 1.20 | 1.45 | 2.20 (CLEAN1b 1.50); heaps wait 4.40 | 2.20 | 4.60 (4.10); submission lock mean 1.74 (max 27.4) | 0.17 | 0.56 (0.15).
By scene (copfps.py by frame range, SP1 | MEM4 | CG3): prison 33.2 / 30.1 ms | 32.5 / 30.7 | 32.7 / 30.6. Boat dialogue 25.3 / 39.5 | 24.4 / 40.9 | 23.4 / 42.7 (CG3 n=2). **Ride 27.5 fps / 36.3 ms | 26.6 / 37.6 | 23.5 / 42.6**: CG3's ~6 ms per frame ride loss is gone. Montage 4.6 / 217 ms | 13.8 / 74.7 | 14.0 / 71.5 (CLEAN1b 19.9 / 50.3).
Cop scene (copfps.py 2150-2300): median 3.3 fps / 306 ms / prep 40.1 (0.4-3.6). **Cold, so not judged**: 947 -> 109 pipelines were being made over exactly these frames, the same as CLEAN1b's cold 3.1 fps. MEM4 13.5 / 73.9; CG3 3.6 / 276 (warm library). The cop-scene question needs a rerun on the now-warm cache-split.
Second stall, the montage (frames 3350-3500, 20:20:04-20:20:27, ~23 s): 2.1-4.6 fps, 217-469 ms, prep 26-89 ms, only 0-28 pipelines being made. The card was over budget (frame 3450: 14283 / 14139 MB, shared 5752). The retirement backlog peaked here (6871 objects waiting at 20:20:10, 594-863 MB of let-go texture copies not yet dropped). This is inside the warm window (pipelines are not the cause), and it is much slower than MEM4 13.8, CG3 14.0 and cold CLEAN1b 19.9 fps. **It is not VRAM churn**: the "memory in brief" lines over each run's montage look alike (SP1: let go 1.3-9.9 k copies / 0.3-2.5 GB per 5 s, made again 85-775, 370-536 waits for new card memory 44-108 ms; MEM4, CG3 and CLEAN1b: 0-8.8 k / 0-2.7 GB, 65-865 made again, 289-881 waits 38-332 ms). Only 26-89 ms of the 217-469 ms frame is prep, so the time goes elsewhere (GPU, or waits not itemised). In this window SP1 has the retirement backlog peak (6871 waiting), 11.8 ms of retirement lock per frame, and submission-lock spikes up to 27 ms (mean 1.74 vs MEM4 0.17). **Open risk, possibly tied to the fix**, not proven.
Retirement in brief (only SP1 has this line, so there is no baseline): after 115 s, objects waiting med ~4800 (max 7178), active epochs ~210-260, the oldest execution ~50 ms, let-go textures max 863 MB, VICTORY_RETIRE_NATIVE 0. **Lock held med 8.5 ms per frame (max 19.5), 21 % of wall time (max 30.5 %), enlisted ~55,000 times per frame** (7-8 M per 5 s; 200-290 k retirements per 5 s). It does not keep growing: it is low while fps is low (cold cop scene, 55-400 ms per 5 s), steps up when fps recovers, then holds at 8-10 ms per frame (1.1-1.5 s per 5 s) with the waiting objects steady around 5000. Frame time did not suffer (the ride is the fastest of the three runs), so the lock time is probably spread over threads, off the submitting path. Question for the SPLIT agent: is 8-10 ms of lock per frame and ~55 k enlistments per frame expected?
Log: refused computes are the usual 4 (02384a60, 5dc3b259, 6f225b64, 6b82bc7d); 29 "pipeline creation method not implemented" as in every run; 221 "texture picked by index changed" (MEM4 230); 1 host-memory-pressure (frame 2213, 2.98 GB free, cleared 20:21:19); 1 "no room for more", 1 dropped dispatch, 1 "retired host resource queue grew past threshold" (also in CG2/CG3): all as in MEM4/CG3/CLEAN1b.
Crops (left MEM4, right SP1 unless noted): bvh-runs/reviews/SP1-counsellor.png (5350:2900, 4850:2400, 5700:3250), SP1-lucia.png (4950:2500, 5050:2600, 5250:2800), SP1-lucia-visitation.png (4600:2350), SP1-jason.png (6400:3750, 7200:4500), SP1-shirt.png (6600:3900, 6550:3850), SP1-man-face-3x.png (6600:3900), SP1-beer.png (7150:4450, 7000:4300), SP1-cop.png (3700:2200, 3850:2250, 3950:2300), SP1-ride.png (9750:5600, 9850:5750, 10500:6250), SP1-shore.png (10650:8150, 10400:6300), SP1-lime-trees-3x.png (SP1 6300 only), SP1-lime-trees-8150-3x.png (top MEM4 11800 = MEM4's most-lime frame, bottom SP1 8150).
**Summary**:
- **Perf: the slots fix works on steady scenes.** Card-step planning and the heaps wait are back to MEM4's level or below. On the same ride scene: planning 2.3 ms vs MEM4 3.0 and CG3 6.1; heaps wait 3.5 vs 3.1 and 7.55. Ride fps beats MEM4 (27.5 vs 26.6; CG3 23.5), and VRAM is nearer budget than CG3 (99 % med, 106.5 % peak vs CG3 105 / 110.5 %).
- **Exception (open risk):** the montage stalled at 4.6 fps while warm (MEM4 13.8, CG3 14.0, cold CLEAN1b 19.9). This is not VRAM churn and not pipelines. It coincides with the retirement backlog peak and submission-lock spikes. The retirement lock holds at 8-10 ms per frame (about 21 % of wall time) with about 55 k enlistments per frame, so it needs a look by the SPLIT agent.
- **Cop scene:** not judged (cold library).
- **Visuals: FAIL on four items.** Green counsellor skin (+2450), neon shirt with rainbow beard (+2700, the known bake corruption), missing beer labels (+2700), and neon-lime far-tree canopies (ride, gameplay).
- **Pace is a confound:** +2450-2700 frames vs MEM4 is far beyond the known 500-1650 range, so these do not prove that fever's ports are at fault.
- **But the fix is an untested suspect.** The pace rule does not clear it. Smooth green skin, missing labels and lime canopies are artifact types no earlier fast run showed, and CG3 (same ports, no fix) had 0 lime pixels in its ride.
- **Confounds:** cold pipeline library, LIBRARY_SAVE_S=60, pace.
- **Next runs that would settle it:** (1) the same exe on the now-warm cache-split, which should land near MEM4's pace; (2) if the artifacts persist, the same exe with VICTORY_RETIRE_BATCH_SLOTS=0.

## 20261126-222747-cfauto-RT1c  (frame reviewer, 2026-11-26 22:33) - FAIL: the 3D picture is solid white from the builder start (frame 2300) on; the user closed the run at about 2450; no A/B data
Exe: play-coolfox\victory-t-rt1c.exe (from victory-rt-capture.exe, rt 53e7e241), series-s. Switches: MEM4's 17 sets + BVH_BUILDER=1, REFLECTION= (empty), AB=20,VICTORY_BVH_REFRESH_NAMED,VICTORY_BVH_BACK_SMALL (LIBRARY_SAVE_S=60 forced by the runner). Run 22:27:47 to about 22:29:32 (last log line 20:29:32.43Z, a library save); exit.txt "exit 0" (closed by the user). One process: one "D3D12 device ready", no relaunch.
- **No A/B phase lines.** ab.rs logs "A/B phase ..." at info under target victory_gpu::ab, and VICTORY_LOG is "warn,victory_gpu::host=info,..." with no victory_gpu::ab=info, so the lines are filtered out (0 in the log). The next A/B run needs `victory_gpu::ab=info` in VICTORY_LOG. Rebuilt phases: ab::presented starts at the first present (frame 1, 20:27:49.22-.26Z), so phase k = [T0+20k, T0+20k+20), bits = k % 4.
- **Builder:** "ray node tests answer no hit ..." 20:28:35.19Z, then "the ray-tracing structure builder runs: ... pipelines=53 from=2299 dropped_before=0 again=false" 20:28:35.27Z. That is 46 s in, phase 2 (bits 2: BACK_SMALL only). No "waits for its programs" line. One "dropped 169.5/frame ... a stage of the ray-tracing structure builder, which is off" (20:28:36), as in RT1b. No crash lines (no panic, watchdog, unhandled exception or device removed).
- **Picture:** 2000-2250: normal title art (Jason, Lucia). **2300, 2350, 2400, 2450: the whole 3D area is pure white** (RGB 253-255 everywhere between the letterbox bars, 87-89 % of the frame >= 240; the rest is the black letterbox). Subtitles still draw ("She just walked out and left it here." 2350, "In the meantime, you're just gonna have to hold tight." 2400), so this is the cop scene / police station, with nothing of the 3D picture left. RT1b P1 drew this stretch normally (cop scene 2550-2950, no white).
- **White by rebuilt phase:** 2300 at 48 s = phase 2 (bits 2, BACK_SMALL); 2350 at 65 s = phase 3 (bits 3, both); 2400 at 81 s = phase 4 (bits 0, none: 1 s in); **2450 at 96 s = phase 4 (bits 0, none: 16 s in), still white.** Phases 0-1 (bits 0, 1) were on the title screens, before the builder ran, so REFRESH_NAMED alone never ran in 3D. The white began under BACK_SMALL and stayed after both cuts were off for 16 s. So it is not shown to be tied to one cut. It could be state left from the earlier phases (structures or exposure history) or something else in the 53e7e241 builder path. Not attributed.
- **Pipelines being made the whole time:** 674-994 on the title screens and 498-589 through the white stretch (the library said loaded=2206, made=364 at the 20:29:32 save). This is near cold, while RT1b P1 was at 0 after the load. Perf is meaningless: 2.4-3.7 fps, 271-424 ms, prep 57-87 (heavy only at 20:28:47 and 20:29:05: 392 and 424 ms). Note that CLEAN1b's cold cop scene was BLACK, not white, so a cold cache alone does not obviously give this picture.
- **WARN types:** 40x "title memory by address: shaders touched pages that had no copy" (RT1b P2 had 50, from 2 frames after the builder start); 29 "pipeline creation method not implemented", 3 "method not implemented object", the usual refused compute 02384a60, 1 host memory pressure, 1 card has no room, 1 dispatch without host pipeline dropped.
- **Not judgeable:** A/B perf (no phase lines, cold cache, white picture, only about 50 s of 3D), RT lighting vs RT1b P1, the texture-bug frame offset (the run did not reach the prison; the builder started at 2299 vs RT1b P1 2549, so it was about 250 frames earlier than P1 and about 1350 ahead of MEM4's 3650).
Crops: bvh-runs/reviews/RT1c-sheet.png (2000-2450).
