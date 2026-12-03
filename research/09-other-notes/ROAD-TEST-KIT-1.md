# ROAD-TEST-KIT-1: the road save and coordinates EXIST (research sub-agent, 2026-12-02)

Task: check the parallel-session claim "no road save to test the artefact and no coords too"
against the actual record, and add the artifacts to the zero-copy branch. Verdict: the claim
is WRONG about the coordinates and WRONG about the save in the practical sense. Both exist,
are recorded, and were used 16 times today. OP-10 rewritten; kit doc added; pushed to
mangrove zero-copy.

W = W

## 1. Road coordinates (CONFIRMED, primary records)

Spot: x=-2292, y=-5547, z=3, heading 0. Clock 12:00 noon, on foot, gameplay/follow camera,
256 lists (VICTORY_LATE_WAIT_LISTS=256). Series S, render 1280x720 -> 1920x1080, DLSS quality,
FG off. The brief's lead [-2292,-5547,3] is EXACT, not approximate.

Primary evidence (substrate rig W\rel045-dev2-check\substrate\bvh-runs\):
- Run 20261202-094222-mangrove-series-s-play:
  - env.txt: VICTORY_START_SPOT=-2292,-5547,3,0; VICTORY_START_CLOCK=12; VICTORY_START_ONFOOT=1;
    VICTORY_START_CAMERA=gameplay; VICTORY_DATA_DIR=...\bvh-runs\data-9376.
  - victory.log:1670 start state asked Spot{x:-2292,y:-5547,z:3,heading:0} clock(12,0).
  - victory.log:14424 teleport x=-2292 y=-5547 z=3 heading=0 from=(-2006.5444,-5337.0645,6.2451744).
  - victory.log:14942 start state reached, spot -2292.00,-5547.00,3.00, clock 12:01.
  - ab-launcher.cmd: VICTORY_START_SPOT=-2292,-5547,3,0.
- W\ledger\runs.jsonl: spot [-2292,-5547,3,0] on 16 runs 2026-12-02 (epoch-road-substrate,
  coz-ask/prep_copy/desc on/off, ringbook-live/off, wcbar-arm, r1r2, place-onion). Run dirs:
  094222, 110953, 111451, 112040, 112531, 113025, 113518, 121341, 121833, 134817, 135310,
  144950, 145441, 170455, 170950, 171436.
- Corroborating notes: W\RING-HOST-1.md:5, W\MAX-ZEROCOPY-STATUS.md:59,
  memory measurement-spot-shop-front.md:19, WORKBOARD.md:2621 (09:0x) and :2712 (17:4x).

NOTE: the tools-ab/exp-*.json files were later EDITED to the shop spot (the 17:4x fps-bar
correction). The ledger rows and the run env.txt files preserve the original road spot. Do not
read the current JSONs as evidence the road spot was never used.

Distinct spots (do not conflate):
- ROAD artifact spot: (-2292, -5547, 3, 0).
- SHOP fps bar: (-2029.14, -5326.99, 5.98, 0) (the canonical perf bar, memory + RING-HOST-1).
- HOW-WE-MEASURE.md fixed spot: (-2111.68, -5490.27, 5.36) (an older measurement point).
Only the ROAD spot is the artifact scene.

## 2. The save (EXISTS; live load point moves; stable road-era backup found)

Title 7952987A. Live data dir: W\rel045-dev2-check\substrate\bvh-runs\data-9376.
The save is written on run exit, so its load point moved during the day:
- 094222 (09:42) loaded near SHOP: from=(-2006.5444,-5337.0645,6.2451744) (log:14424).
- 110953 (11:09) loaded in ROAD area: from=(-2353.7434,-5515.719,2.961578) (log:14575).
- 121341/134817/144950/170455/171436 loaded from=(-2352.7126,-5522.367,7.017975) (~66 m from spot).
- 180920 (18:09) loaded from=(-2352.7126,-5522.367,7.017975) (log:5208) then teleported to SHOP.
- 181819 (18:18) loaded near SHOP again (from=(-2006.5444,-5337.0645,6.2451754)): the 180920
  shop run saved over the road position. 204513 loaded ROAD again, 205906 SHOP again.
=> The LIVE save oscillates; at the time of writing a run (230323) is active and the live
   progress save is v1510 (23:06). The live save is NOT a stable artifact.

STABLE ROAD-ERA SNAPSHOT: W\rel045-dev2-check\substrate\bvh-runs\data-9376-backup-ringhost
(taken 18:09 PC before run 180920; run 180920's from-position proves it loads in the road scene).
- SARC0015~f3ad35e1a05a7da0\v1480\0: 307904 B,
  sha256 bcdfc2bbd4be42da0c16d74348e9ff9bdbf5a1a39ff1a3e1559dc5f4499f1ea7.
- SARC0000~f3a9b4e1a0576c96\v1\0: 280048 B,
  sha256 6126e3cfc969ab45f35bbde9d574ebf34f65c17c64027073c1235245220519ef.
- Player~333dc56ddffd8ea0\v400\0: 2012 B,
  sha256 43a6427e66413963a81ac01a532a8208c5f70e3009ed4eef22001ffcb61aa8b8.
Whole data-9376-backup-ringhost dir = 204 MB (storage container + temp crash dumps).

Other saves checked:
- Old rig W\bvh-runs\data-9376: SARC0015 v1363, 308144 B, mtime 2026-11-30 02:12 = shop era,
  NOT the road save (this is the "shop save" the brief names).
- W\rel045-dev2-check\substrate\bvh-runs\data-9376-backup: refreshed 23:03 by the active run's
  pre-launch backup = current (shop-loading) state, not road-era.
- W\save-keep\exp2-1642, W\handoff-zips\save-before-boat.zip / save-current-20261125.zip:
  older-era keeps, not road-scene; not needed (the substrate backup is the road artifact).
- W\ref\ contributor packages (wt-memory-source-20261202 etc.): contain save CODE
  (save_share.rs, xgamesave.rs), no road save; their bench uses "beach", not our road.

Committing the save binary: NOT appropriate. Personal game progress; live/moving; 204 MB dir
with crash dumps. Deliverable = path + sha256 + provenance in the kit doc. Obtain by copying
data-9376-backup-ringhost to a fresh dir; never modify the rig backup. No binary committed.

## 3. Artifact observation vs clean control

- Artifact seen BY EYE in run 070512 (user-driven, no teleport, no recording): config
  LOW_L0_DMA=1, UNIFIED_BACK=0, CARD_STEPS=2, 256 lists, L0_EPOCH_CLASS unset. Board 07:4x +
  MAX-MORNING 08:3x call it the road quilt / PB-23 flight-snapshot class; card canary FAIL.
- CLEAN at the road spot with L0_EPOCH_CLASS=1 (mutable -> epoch-frozen snapshot):
  run 094222 (board 09:5x "runs clean at road spot"), run 095849 (ready config
  Play-zerocopy-ready.cmd + my-settings-zerocopy-ready.txt, MAX-ZEROCOPY-STATUS "road CLEAN,
  22.5 fps / 44.5 ms @10518 draws"). 095849 loaded at road already (no teleport needed).
- The 16 recorded teleport road runs ALL used L0_EPOCH_CLASS=1 (clean). No recorded teleport
  run yet shows the artifact config at the spot. That is the next run.

## 4. Recorder capture: MISSING (evidenced)

W\recordings\.rec.log:
- 07:43:39Z (= PC 09:43, during run 094222) "start refused/failed: 20.2 GB free, below 25 GB".
- 16:10-16:22Z more disk refusals; 18:14-19:00Z "already recording 20261202-022934".
- The only active capture 20261202-022934 (started 00:31:12Z, exe victory-t-s32off-shop.exe,
  pid 69300) is WINDOW-PINNED (rec.py: one window capture, that exe/title). It does not follow
  later road runs (different exe names). Its mkv grew to 510 MB (mtime 23:04) but is pinned to
  a dead shop-run window; road footage in it is unverified and unlikely.
- Run 070512 (the artifact observation) has NO recording at all.
=> No dedicated recorder capture of the road artifact exists. This is the main missing piece.

## 5. What changed on the zero-copy branch

Worktree W\build-zc-public, branch zero-copy (remote mangrove = Marsietiss/Mangrove,
identity Marsietiss noreply). Base HEAD f87e103d7 (the old OP-10 commit).
- NEW docs/road-artifact-test-kit.md: coordinates, save + provenance + hashes, recipe,
  what is missing. Scrubbed: project-relative paths only, no user paths/handles/kit text.
- REWRITTEN OP-10 in docs/zero-copy-open-problems.md: withdraws "no save/no coords", points
  at the kit, narrows the open part to the capture + the attribution run. Class I_Lim.
- Commit + push to mangrove zero-copy (SHA in the WORKBOARD line / handback).

## 6. Still missing to test the artifact (handback summary)

1. A recorder capture of the artifact at the road spot (recorder ON, >25 GB free).
2. A recorded teleport run with the artifact config (L0_EPOCH_CLASS off) at the spot, paired
   with the clean control (L0_EPOCH_CLASS=1), to attribute put-back lost-write vs
   premature-completion in game.
3. The mechanism attribution itself (OP-1 / PB-23 stays open until that A/B lands).

Sources used: graphify-notes (road/quilt query), ledger/runs.jsonl, run env.txt + victory.log
(primary), WORKBOARD.md, MAX-ZEROCOPY-STATUS.md, RING-HOST-1.md, memory, recordings/.rec.log,
tools-rec/rec.py, tools-ab experiment JSONs. graphify-code/kit not needed (no code/symbol
question; the kit is silent on host save/teleport). Exa not needed (all facts local).
No game launched, no run waited on, no save modified, no cargo, no subagents.