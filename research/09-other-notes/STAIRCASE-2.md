# STAIRCASE-2: counselor cutscene, square steps on another character's shirt and face (read-only, 2026-12-01)

Run: rel045-dev2-check\wcnb256-kb256\bvh-runs\20261201-055020-mangrove-series-s-play (exe ad223dcc, 256 lists, WC_NO_BACK=2 MIN_KB 256, TILE_LISTS=both, UNIFIED_BACK=0). Recording ...-kb256.mkv, scene about 796-830 s (04:03:36-04:04:10 UTC). No code, no game, no posts.
Sources used: notes graph (found MAX-STAIRCASE-1, WORKBOARD 1148/1149/1663/1221 hits, SCOUT lines), code graph + grep in build-wcnb (found drop reasons, left_out, typed_view_format, LDS_ONLY), kit graph (only Wave64 mode / barrier pages; nothing deciding for this bug, GUESS-level), Exa (call DENIED by the permission classifier, not worked around: no web evidence, and the upstream fix answer below comes from SCOUT-INTEL only).

## Evidence table
| Item | Evidence | Label |
|---|---|---|
| Lanes | log "host wave lanes min=32 max=32"; f133e35e translated and first bound (frame 20019); CASCADE_SPLIT_WAVE unset = split on (emit/mod.rs:872); WAVE_WIDE_ONLY lists 5 other hashes, not f133e35e | MEASURED, CODE |
| LDS | VICTORY_LDS_ONLY unset -> log "apply to these programs only only=a1bf269d5b19f025"; lower.rs:1154-1202 gates both switches by it | MEASURED, CODE |
| Tile chain bound | 0c028454 9991e29f 7b2c3c1d eae3498e 1b665832 b8f3f797 f133e35e fa0bd10a b4b04272 abd7a221 07f451a1 240cb516 1d44a723 6a00f3f2 022eb453 all have a first-bind line; 6 "host pipeline refused" = 02384a60 6b82bc7d 407eca66 5e3dd99e 57f1b81d ae0deeaf (particles/defrag/collect, none shadow/tile) | MEASURED |
| Drops ~250/frame (0 being made), 560-600 indirect | VICTORY_DROP_REASONS was off, so NO per-hash list exists for this run. Same exe family with reasons on (bvh-runs 20261130-021007, -002325): 650-660/frame "shades ray-tracing hits without BVH, left out" (make.rs:88, CS_RaytracingResolve, default skip), 77-96 "ray-tracing structure builder, which is off", 1.0 "refused 02384a60". Copy-all run 004304 (no staircase judged) drops the same or more (400/frame, 591 indirect). So drops do not discriminate | MEASURED (sibling logs), CODE |
| Tile-list counters | this run: f133e35e 1.00/frame, 21 other tile passes, 16 refreshes all left out, 0 copied, put-in-under-flights 0.00 left out 5-8, waits 96/frame. Copy-all 004304: identical except under-flights left out 0.00 | MEASURED |
| WC_NO_BACK=2 and tile data | rule only keeps copies of >=256 KB (and upstream's looser test: views/shared allowed). Tile buffers are 58 KB (u17), 800 B (records), 1 KiB (ray tiles): below the floor, so they are still copied back. Log: "0.0 ranges below MIN_KB copied back" per frame is not a tile statement. Not new for tile data by size; new only for >=256 KB card copies (110 left on card, 472 MB, 13 of which our rule would refuse as views, 4 shared) -- which of these are the u31/u30 1280x720 mask or cloud-presence textures is NOT in the log | MEASURED + CODE, tile membership UNKNOWN |
| bit_exact_format (Xeltax 33eba00b) | already in tree (descriptor/host.rs:4712); default is UAV views only; SRV views stay the title's format because bit-exact shader views made the counsellor faces glisten (run R2 vs R1). The tiled-lighting draws read u17 through SRVs | CODE |
| Picture | stills at 799/804/812/820 s: light/shadow edge on shirt and pocket shows steps; compression makes block size unmeasurable | MEASURED (weak) |

## Ranked causes
1. **(b') Tile/mask data touched by title bytes or late landings while 256-list flights are in the air, in a range TILE_LISTS does not hold.** The only counter that differs from the copy-all run is "put in under flights' writes, left out 5-8" (0.00 there): the flight-timing path is active only at 256 lists. keep drops those bytes for the 6 held ranges, which is correct for them. Not held (HANDOFF-FRIEND P4, SHADOW-TILES-1): the u30 mask and the 4 cloud-presence textures; u31 sun mask is a texture the card writes and the lighting reads. Fits per-16-px-tile steps on lit/shadow edges and "for many seconds". Label: CODE + GUESS.
2. **(a) f133e35e still approximate on 32 lanes.** Split is on; scout probes (WORKBOARD 09:05/09:40, cubes-probe) found the three mask idioms exact on the 5080. Copy-all run uses the same translation and was not judged staircased, so the translation alone cannot explain it. Label: MEASURED (same translation both runs), weak.
3. **(e) Temporal/denoise history.** Steps hold for seconds while the camera is a locked cutscene shot: a history that keeps a wrong tile fits, but nothing in the log tests it; same renderer switch as copy-all. GUESS.
4. **(c) Dropped pipelines.** Same drops in copy-all; list is RT resolve/builder + 1 refused 02384a60. Not tile/cascade. MEASURED/CODE: ruled out.
5. **(d) Shadow-map draws dropped.** No shadow draw class in any drop reason seen; 0 being made. Ruled out for this run (no per-hash list: stated).
Already judged, not re-proposed: cold-cache/gate (MAX-STAIRCASE-1), LDS switches beyond a1bf269d, tile_lists keep/fence, cascade_alpha skip, bit_exact UAV.

## The one cheapest decisive test
Launch-only A/B, same exe ad223dcc, same save, same cutscene, change ONE value: `VICTORY_LATE_WAIT_LISTS=32` (everything else kept: WC_NO_BACK=2, MIN_KB 256, TILE_LISTS=both). Do not change anything else; late_wait_lists is not a live switch here (perf.rs has no entry), so it is a second launch, about the scene start of the first cutscene.
- See in the log: tile-lists line "put in under flights' writes, left out" must go to 0.00 (this proves the arm took); steps on shirt/face gone for the whole scene -> cause is the 256-list flight path (cause 1), and the fix lies in holding u30/u31 and the cloud-presence textures like tile data (extend tile_lists owned ranges), or keeping flights off those writes.
- Steps still present at 32 -> not flights; the next single test is `VICTORY_WC_NO_BACK=0` with 256 (separates the 256 kB floor copies), after that only translation/history remain.
- Control (must fail/succeed): 256 lists reproduces the steps in the same scene (this run); the counter at 32 must read 0.00 or the test did not change the path.

## Upstream fix?
Found none for this exact case. Known items: FX #1002 (f133e35e 32-lane alpha cascade, already ported; FX ISS #1356 reports heads vanishing on Blackwell with it), Xeltax/VIcky@33eba00b (bit_exact_format; in our tree, UAV-only by default; SRV side was rejected by our own A/B). No PR found that holds u30/u31 or flight-timing stale tile masks; Exa was refused, so this is from SCOUT-INTEL only and unverified online.

## Not checked
Which of the 110 card-left copies are the mask textures; whether copy-all shows this scene without steps (004304 is 136 s and the bar cutscene recording 230454 is another scene); block size in pixels.
