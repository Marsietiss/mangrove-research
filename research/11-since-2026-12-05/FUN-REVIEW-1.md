# FUN-REVIEW-1: what would make this build fun to play for an hour (player's view, ranked)

Independent review, Opus 5.5, 2026-12-06. No game launched, no build, no code changed.
User's request (verbatim): "an opus to review what would atctually make it fun to play too".
Labels: MEASURED (named run / log line) / USER EYE (the user's words on the board) / CODE (read in `build-integration` @ 2f08ee7f6) / GUESS.
Sources: STATE, PROJECT, CLAUDE, AGENTS, CONDUCTOR, ORPHANED-TASKS, WORKBOARD tail + `archive\workboard\` (grep of every USER line about
eye / stutter / freeze / crash / flicker / pop / controls / audio / load), `ledger\verdicts.jsonl`, `tools\eye-queue.json`, notes graph
(graphify-notes: streaming hitch / freeze cluster), frame-pacing bands of all 24 runs of 12-06 in `bvh-runs\` (script below), the community
export `ref\discord-export-20261203` + `ref\fluxer-messages` (keyword counts, samples), PLAYABLE-2, GAME-SETTINGS-PORT-1, SKIP-INTRO-1.
Not used: kit (nothing here is a console-contract question except the frame interval, noted where it matters); code graph (switch names were
checked with grep in `build-integration\crates`, a 1-line question each); Exa (the questions are about our own runs and our players).

## 0. The headline (blunt)

1. **The thing that ruins play is not the 30 ms average, it is the multi-second freezes.** The user's longest session today (run
   20261206-101620, 43 min of play, FAST profile, SECTION_MB=2 + MAP_DECOUPLE=3 live, VERIFIED from its switches line) averaged a perfectly
   playable 39.5 fps (median window 26 ms) but had **25 freezes over 0.5 s, 9 over 3 s, worst 13.3 s** (MEASURED, frame-pacing max_ms). They
   come in three bursts (08:19-08:22, 08:26-08:29, 08:39-08:41 UTC), the first two right after a `host memory pressure` line (1526 / 1474 MB free at
   08:18:23 / 08:26:06), the third with no such line; all on moves to new areas (board 18:5x). The "freeze fix" of the release condition was on and did not hold. Nobody owns this today.
2. **Half of today's stutter was self-inflicted.** Run 124110: 20 freezes > 0.5 s in 6.8 min, gaps 2-8.7 s, with rustc + link up and 1.4 GB
   free; run 123522: one 13.7 s gap at a train build (MEASURED, board 12:38 / 12:48). Game 14-17 GB + cargo on a 32 GB PC = paging.
3. **The user has already told us what "fun" looked like**: 0.4.5-exp4 on 12-03, "closed the game, its good, very good" at **27-32 fps**
   (verdicts.jsonl, run 032026), and "20fps, but feels 60 compared to older 20fps" (11-29, after a pacing fix). Even pacing and a clean
   picture beat raw fps for this player. And "darner runs way better" (12-05) was Darner **with frame generation x2** at 32-40 ms base: the
   felt difference was mostly FG, which MAX's own note says.
4. **No measured path to 60 FPS exists** (board 12:58). The card idles ~14 of 33 ms at the helipad (MEASURED, rank runs 12:0x), so lowering
   title quality or DLSS mode will **not** buy 40 or 60 fps today (CODE + MEASURED reasoning: CPU-fed, not card-bound). It can buy RAM, and
   RAM is what the freezes follow.

## 1. Ranked top 15 (enjoyment gained per unit of work)

| # | what the player feels | evidence (label) | cause known? | smallest fix / experiment | owner today | effort |
|---|---|---|---|---|---|---|
| 1 | Builds on the same PC make the game freeze for 2-14 s | runs 124110 (20 freezes > 0.5 s / 6.8 min), 123522 (13.7 s) MEASURED; user "cant play without stuttering", "lagspike?" USER EYE | YES: RAM starvation (1.4 GB free, rustc + link) | make `tools\lock` grant **0 builds while any EYE / play lock is up**, as config, not as MAX's daily decision; also stop agents' test builds, not just cargo build | MAX (lock config) | minutes |
| 2 | Uneven frame times (15-38 ms swings) feel worse than a steady 30 | 101620 bands: 31% < 20 ms, 42% 20-28, 21% 28-38, 5% > 38 (MEASURED); the play profile runs `VICTORY_FRAME_UNCAP=max` (no interval wait at all, CODE `frame.rs:12-19`); user "feels 60" after a pacing fix, exp4 "very good" at 27-32 fps (USER EYE) | partly: uncapped run-ahead; the title is a 30 fps title (CODE comment: it keeps to its 30 with its own limiter) | play at the title's own 30: F8 menu `frame_cap` = 30 (live, CODE `wired.rs:47`), or `Play-playable.cmd ... 30` (third argument unsets UNCAP; whether the profile file then sets it back is NOT VERIFIED). One 15-min eye session | nobody | zero code |
| 3 | Area-change freezes 0.5-13 s during normal play (not builds) | 101620: 25 > 0.5 s in 43 min, three bursts after `host memory pressure` (1.5 GB free) MEASURED; a cargo test ran beside part of it (board 18:5x): confounded. 12-01 run 204548 (SECTION_MB=2 + **TITLE_RAISE=2** + UNIFIED_BACK=0 + WC_NO_BACK=2): **0 in-world stalls in 40 min** (MEASURED, unpaired). FREEZE-CYCLE-1: stalls 4-6 = title-thread starvation ended by Windows' 3-4 s lift (MEASURED holder) | lead, not proven: priority starvation + paging under memory pressure (U_Lim) | (a) one 20-min play run of the FAST profile with no cargo on the PC and RAM logged, counting freezes > 0.5 s; (b) same with the 204548 freeze recipe. **Gap found:** 204548 used TITLE_RAISE=**2** from `max/title-raise3`; integration's switch offers only `0, 1, alt` (CODE `perf.rs:1583`, menu-table row 70): level 2 is probably NOT in the play exe (port gap, verify) | **nobody** (orphan: the release condition's freeze half has no agent) | 1-2 runs, maybe a small port |
| 4 | Memory: 13.7 GB used on a 32 GB PC with 1.5 GB free; 16 GB PCs unmeasured | plates: DLSS quality 13.7 GB, performance 11.1 GB (-2.6 GB, place changed too: confounded) USER EYE + plate; `buffer_mirror_span_mib` 3.5-3.7 GB in the pressure lines MEASURED | U_Lim (what scales with render resolution) | switch DLSS mode in place via the menu, read RAM on the plate twice; if real, ship DLSS performance as the 16 GB / low-RAM default. Count where the 3.7 GB mirror goes | QOL-1 (DLSS default) partly; RAM attribution nobody | 1 run |
| 5 | Blocks / cubes on characters, dark patches on faces | user "yea bvh it was ... we need the rt fix BAD" (USER EYE, 101620); `bvh_no_hit=1` removes blocks, leaves dark patches | YES: ray results over unbuilt structures | cheapest: the title's own RT settings off. larp's settings table has 0x588-0x591 ray-traced shadows, 0x4f8 BVH quality, 0x4c4 reflections, which GAME-SETTINGS-PORT-1 did NOT port (only the pasted rows): add those rows. Real fix = host RT (RT-CUBES-1 S2/S3 built, not run) | GAME-SETTINGS-PORT-1 (extend scope: needs MAX's OK), host RT agents | small (rows) / large (host RT) |
| 6 | Keyboard prompts show pad buttons | KEY_PROMPTS=keys: "good work, the keys work, all is good" USER EYE PASS (101620) | YES, fixed | put `VICTORY_KEY_PROMPTS=keys` in the play profile (PLAYABLE-2 proposes it); exe default needs the user's word | MAX / QOL-1 | zero |
| 7 | Launch silently ignores the settings file (3 broken launches today) | runs 122940 / 123432 invalid: LF lines dropped by the launcher's `findstr /x` (MEASURED, board 12:36-12:38) | YES | launcher: accept LF and CRLF, or stop with a visible message when `MANGROVE_SETTINGS_SKIPPED` > 0. A player editing in an editor that writes LF hits this | QOL-1 (fits) | small |
| 8 | ~2 min of intro movies before play | SKIP-INTRO-1: `VICTORY_SKIP_BINK=1|all` built on `max/skip-intro`, NOT merged (0 hits in integration, CODE) | YES | merge, one launch to see the movies skip and the world come up | SKIP-INTRO-1 (waiting) | small |
| 9 | Trees pop in after camera moves; a separate "camera moving" artifact | user: tree flicker "GONE" with LAZY_HOLDBACK (USER EYE 12-02), "the camera moving is not" (USER EYE); pop-in today (USER EYE) | flicker: YES (fixed); pop-in / camera-move: no | TREE-POPIN-1 as running; first check whether pop-in correlates with `textures ... waiting` (2489 waiting at the 08:20 freeze, MEASURED) = streaming backlog, i.e. the same root as #3/#4 | TREE-POPIN-1 | medium |
| 10 | Smoothness feel (OUTSIDE the FPS contract) | Darner with FG x2 felt "way better" (USER EYE + MEASURED base 32-40 ms); FG parked 11-29 at an ~18 fps base (artifacts, latency); base is now ~26-30 ms | n/a | one eye session: frame cap 30 + `fg` launcher argument (`VICTORY_FRAMEGEN=1`) = 60 presented. Watch the hair / menu warp seen with a driver interpolator (12-01 09:47). Never counted toward FPS-A1 | nobody | zero code, 1 session |
| 11 | Game dies in the loading screen (title watchdog) | 110146 (BVH_BUILDER + HOST_RT=shadow), 122657 + 1 more with COPY_ENGINE != 0: 2 of 3 died; plain FAST ~1 of 20 (MEASURED, board 12:31) | U_Lim | play profile must hold none of COPY_ENGINE, HOST_RT, BVH_BUILDER (it holds none today, CODE profile-fast identity). For the 1-in-20: stall stacks exist (`VICTORY_STALL_STACKS`), keep them on in play runs | ARCH5 owners / HOST-RT-3 | zero for players |
| 12 | Window, resolution, fullscreen, DLSS default | plays in a 1920x1080 window with an overlay plane, Series S scale 0.667 (720p internal) (MEASURED log) | n/a | QOL-1 scope as briefed; add an "S / X" choice the player understands | QOL-1 | small-medium |
| 13 | Mouse / input latency | **no evidence either way**: lists in the air peak ~98 (MEASURED 101620), HONEST_PACING holds the flip ~15 ms (PLAYABLE-2), uncapped run-ahead; never measured. Community: "mouse look doesnt work" on other builds (export sample) | U_Lim | measure, no build: PresentMon / NVIDIA FrameView over one play session (click-to-photon not needed for a first read: present-to-display + queue depth); compare cap 30 vs uncapped | nobody | 1 session |
| 14 | Audio | **no evidence on our build** (0 audio lines in our board or logs). Community: "audio lags the game ... each time npc speaks i get stuttering", "sound cuts out" with frame drops, a crackle traced to 480- vs 512-sample blocks on another fork (export samples) | U_Lim | ask the user one question after the next session (crackle? cut-outs during freezes?); grep the export thread for the 512-block fix and check ours | nobody | minutes |
| 15 | Title graphics settings page | GAME-SETTINGS-PORT-1 (read/write of the title's block). It will NOT raise fps today (card idles ~14 of 33 ms, MEASURED) | n/a | value for players = preferences + RT off (#5) + `desired_fps` 0x49c / frame cap 0x660 (larp rows, not ported) | GAME-SETTINGS-PORT-1 | in flight |

Below the line (not top 15): freecam follow / no-cinematic. The cinematic camera is the title's normal IDLE camera after ~44 s without input
(FREECAM-NOCINE-1, MEASURED harness): a player who is playing never sees it. The follow feature killed the player (USER EYE) and the freecam
warps foliage "like wet oil paint" (USER EYE): it is a benchmark tool, keep it out of the play profile entirely.

## 2. "Play it tonight" recipe (switches that exist today)

1. Nothing else on the PC: no agents' cargo, no train. `tools\lock wait-idle --gate 90 --owner USER` before launching (holds new grants;
   release with `tools\lock release --token <gate>`). **Required**; it is the cheapest fix on this list (MEASURED cause of today's stutter).
2. `Play-playable-FAST.cmd` on the current integration exe (profile = FAST; contract limits as PLAYABLE-2 lists them). Check
   `MANGROVE_SETTINGS_SKIPPED=0` in the run's env.txt in the first minute.
3. Add to the profile (CRLF line endings!): `VICTORY_KEY_PROMPTS=keys` (USER EYE PASS).
4. In game, F8 menu: `frame_cap` = **30** (UNVERIFIED by eye; expected: even pacing at the title's own rate). `bvh_no_hit` = **1**
   (USER EYE: no cubes, some dark face patches).
5. `VICTORY_DLSS_MODE=performance` (UNVERIFIED feel; RAM -2.6 GB on one confounded plate = fewer memory-pressure freezes, GUESS).
6. Optional, OUTSIDE the FPS contract: launcher argument `fg` (`VICTORY_FRAMEGEN=1`) together with the 30 cap = 60 presented
   (UNVERIFIED on integration; watch hair / UI warps).
7. Keep OFF: FREECAM_PLAYER_FOLLOW, FREECAM_CONSISTENT, FREECAM_NO_CINEMATIC, COPY_ENGINE, BVH_BUILDER, HOST_RT, RT_SITES, SEM_ROUTE,
   any ARCH-*, any count / census / canary switch.
8. Not available on this exe (do not set): `VICTORY_SKIP_BINK` (not merged); `VICTORY_TITLE_RAISE=2` (menu offers 0/1/alt only; level 2
   probably lives only on `max/title-raise3`: verify before using).

## 3. Fund these three first

1. **STALL-1: the in-world freezes (items 1, 3, 4 as one owner).** Every freeze over a second costs more enjoyment than 5 ms of average
   frame time; the user has named freezes as half of the 0.4.6 release condition since 12-01 and no agent works on them today. Scope:
   lock config (0 builds under play), one clean 20-min count run (FAST, no cargo, RAM + stall stacks on), the 204548 recipe as the second
   arm, port TITLE_RAISE level 2 if it is missing, attribute the 3.7 GB mirror and the DLSS-mode RAM. Bar = the user's own: 2 launches of
   20 min, no stall over 1 s.
2. **FEEL-1: one eye session, three arms, zero code**: uncapped (today) / title 30 cap / 30 cap + FG. Plus PresentMon for latency and the
   user's word on audio. This is the cheapest test of what "fun" means to this player, and it decides the play profile's pacing default.
3. **Characters without cubes**: add the title's RT setting rows (0x588-0x591, 0x4f8, 0x4c4) to GAME-SETTINGS-PORT-1 and try "title RT
   off" against `bvh_no_hit=1` by eye. Hours, not days; host RT stays the real fix (primary objective) but is far from playable (console
   builder path ~5 fps, MEASURED 111602; host stages not yet run).

## 4. Effort a player would not notice (disagreements with current priorities)

- PHYS-RECORD dedup: whole prize 0.17 ms (MEASURED 120357). SEM census, tiledalias (route inert, 0 ms, run 125439), NO-COPY WARN chase
  (one page a second, no picture effect seen). These are research; a player cannot feel < 1 ms at a 26-30 ms frame.
- ARCH-5 copy engine stage 1 (bound <= 1.5 ms, GUESS -0.2..-0.8): and it is associated with 2 of 3 load deaths (lead). Today it costs
  players more than it gives.
- SHADER-XLATE legacy-mul (card ms while the card idles 14 ms): MAX already held it; correct.
- Freecam follow / no-cinematic / consistent: benchmark tooling. Fine to have, but it took eye-session time today that could have judged
  freezes and pacing.
- ARCH-2 (parked, correct), formal Lean / contract bookkeeping, train tooling: invisible to a player.
- **Where I disagree:** the FPS-A1 ordering rule ("every run and agent ranked by ms toward 16.67") puts freezes, pacing and RAM below
  sub-millisecond CPU work. There is no measured route to 16.67 ms (board 12:58); a steady 30 without freezes is reachable and is what the
  user called "very good" on 12-03. Recommend a second, player-facing bar beside FPS-A1: **no stall > 1 s in 20 min, p99 frame time
  <= 50 ms, at the title's 30 cap**, judged in the same runs. This does not lower the 60 FPS contract; it stops it starving the work players
  feel. The user decides.

## 5. Where I lack evidence

- Input latency: never measured on any build. Audio: no data on ours. 16 GB machines: never run by us (`Play-mangrove-16gb.cmd` exists).
- Whether the 101620 freeze bursts are title streaming, paging, or the cargo test beside them: the RAM lines fit all three (U_Lim).
- 204548's clean 40 min is one unpaired run on an older exe (different UNIFIED_BACK); it is a lead, not a fix.
- Frame cap 30 and FG on integration: not run. The game-clock note in `frame.rs` says the loader tells the title the matching rate; I did
  not verify how `UNCAP=max` sets the title's own rate (CODE, unread).
- Pop-in vs streaming backlog link (#9): GUESS from one log line.

## Method (reproducible)

Pacing summary: `scratchpad\pace2.py` logic = parse every `frame pacing` line, start at the first window with >= 50 frames and a mean of
18-60 ms, drop windows with mean < 15 ms (menus / loading), sum bands, count windows with max_ms > 100 / > 500. 101620: 43.1 min,
39.5 fps, bands % [1.5, 30.9, 41.7, 20.6, 4.6, 0.4, 0.2], 63 of 505 windows with a > 100 ms frame, 25 > 500 ms, worst 8.7 / 11.8 / 13.3 s.
124110: 6.8 min, 22.8 fps, 35 of 73 windows > 100 ms, 20 > 500 ms. 125439 (benchmark, no input): 3.0 min, 35.5 fps, worst 162 ms.
