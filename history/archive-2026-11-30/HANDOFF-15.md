# Handoff 15 (2026-11-29, about 17:20 by the PC clock)

Newer than HANDOFF-14. For the NEW main instance. The old session (the one that wrote this) now does SCOUTING ONLY.

## How the user wants main to work (read this twice)
The user said today: "you are working on main, that is what is fucking everything up", "work according to how we work md", "do better".
- **Main does NOT read code, diff branches, read frames in depth, write tools or port anything.** Every investigation, port, build, rewrite and doc goes to a fresh Sonnet agent (Opus only for deep code/GDKX semantics), with a self-contained brief: base commit, its own worktree, rules, exact task, how to build, what to report (few lines). See HOW-MAIN-WORKS.md sections 1 and 4.
- **Main only:** runs the game (launch, Enter at the gray screen, F if in a car, teleport, clock 12, J/L, sample), decides (win / neutral / drop / push), talks to the user, keeps WORKBOARD.md lines.
- **Batch, don't drip:** stack independent changes into one build, one A/B. A tester's/PR's known recipe goes in whole first. Never re-run a judged config. Know which log lines/frames answer the question before launching; stop the run as soon as it is answered.
- **Reports:** a few dense lines, numbers + next step. The user is nearby and checks the picture (they report by eye in chat).
- **Ask the user about picture/feel/risk; everything else: act.** User allows: run anything, start/stop tests at will, make/delete files, git/GitHub (no merges of others' PRs without OK).
- Read first: CLAUDE.md, HOW-MAIN-WORKS.md, HOW-WE-MEASURE.md, last 15 lines of WORKBOARD.md.

## Split between sessions
- **Scout session (old one):** 30-min scout cron (:07/:37, ONE Sonnet scout), scout-applied + GitHub Monitors, PR sweeps; writes scout-applied\*_scout.md and gap-sweep drops. It does not run the game or build.
- **Main (new instance):** reads the newest scout-applied drop before each batch and pulls its picks into the next batch (via agents).
- Only one game at a time; BUILD-HOLD protocol for cargo (agents create/delete play-coolfox\BUILD-HOLD and never build while victory-mod17-run.exe runs).

## State at handoff
- GAME: none running (batch-25 on run 165937 closed with force at ~17:19). stop_session always needs force=true; check victory-mod17-run.exe is gone.
- C: 30 GB free.

### Decided today
- **7f61193d fix (exp/refused-2 190a4b261):** tested (shader suite 312/0/22 ignored, filter test, game runs). Speed NEUTRAL vs dev.23 (48.8 vs 48.8 ms median; 7.51 vs 7.56 us/draw). Pushed to Mangrove as rtx5080/refused-2 (on dev/0.2.0-dev.22 base, only cargo check there; dev.23 itself is not on Mangrove). BUT see the flicker suspect below.
- **Stretch above 32: DROPPED.** Run 163349 (exp/stretch-life): stretch in every 64 step incl. full_wait + placed_refresh_wait; DIFFERS 0 KB. Cap stays 32. Pushed rtx5080/stretch-life for fever308 (PR #7, replied with the A-G table, comment 7257642304). fever308 built a suspect-3 counter (VICTORY_ONESIDED_CHECK) and will post results.
- GDKX: kit ZIPs in Files\ are partial zero-filled; complete\ ZIPs are valid. GDKX-INDEX.md, GDKX-WAVE64.md (4 particle hashes test-ready, 6b82bc7d needs a fold, 02384a60 no safe fix; exp/wave64-tests 5a5d3e517 2 lane tests pass), GDKX-GENERAL-FINDINGS.md (all findings, status-tagged).

### OPEN, in order
1. **Leaf + power-line FLICKER regression (user saw it in batch-25 off run 165459).** FLICKER-REGRESS-1.md: top suspect = 7f61193d (weatherParticle CS_BeginUpdate), refused in dev.23, CREATED in refused-2/batch-25: the only pipeline difference. TAA (renderer 6) is on in every launcher/log (the launcher's old 'rem ... TEMPORAL off' comment is stale). blink.py shows 0% black flips = shimmer. NEXT RUN (user judges by eye, heavy spot): batch-25-off launcher copy + `set "VICTORY_SKIP_PIPELINES=7f61193d2c0e5f22"` (diagnostics build; VICTORY_SKIP_FRAMES unset = every frame). Flicker gone -> 7f61193d confirmed -> pull it (or keep refused) and say so on rtx5080/refused-2 before anyone uses it. Flicker stays -> dev.23-best by eye as control.
2. **batch-25 (exp/batch-25 a5eda3719, BATCH-25.md):** #2547 always on; VICTORY_BOUND_KEEP (#2542), VICTORY_RT_CLEAR_UNUSED (#2531), VICTORY_STREAM_DEPTH_DEFAULT (#2535), VICTORY_LIST_TWIN_MOVE (#2248) default off. Runs (heavy spot, n 12, no build): OFF 165459 46.5 median / 47.2 mean @6353 (7.43 us/draw); ON 165937 49.6 / 49.8 @6637 (7.51 us/draw), ON entered via F+teleport, OFF on foot (scene not matched). Per draw about the same; NOT a verdict (one launch each). **Null raw twins stayed 577/frame with LIST_TWIN_MOVE=1 (634 earlier in the same run)**, i.e. the #2248 port did not move them or the counter counts before the move: an agent must check that before any verdict. Refusals 283 lines (on) vs 504 (off): not compared per hash yet.
3. **Green far trees (GREEN-TREES-1.md + user screenshot note):** far palm crowns = flat neon-green star shapes (impostor outline right, colour wrong), long-standing; user says there was a PR for it. Agent GREEN-TREES-2 (Sonnet) is finding that PR and porting it on exp/green-trees from a5eda3719 (switch default off), writes GREEN-TREES-2.md; its report arrives in the OLD session: check GREEN-TREES-2.md / WORKBOARD for its line. **DONE (17:2x): GREEN-TREES-2.md.** Best match [trustno1-coder/VIctory-NVIDIA #1179](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1179) (merged, "green/black textures on 8 GB GPUs"; part 3 = null SRV reads 0 -> YCoCg/BC5 decode = bright green -> neutral 1x1 texture). Ours partial: only `mirror` uses the neutral view; unmake / make_at / waiting slot still write null. Port: exp/green-trees 711a53e53 (on batch-25 a5eda3719), VICTORY_NEUTRAL_UNMAKE=1 (default off), 2 tests pass, exe mangrove-exp-greentrees.exe, launcher Play-exp-greentrees.cmd (batch-25 switches on + this). NOT RUN. Medium confidence (search hit rate limit). Judge at the 165459 screenshot spot: palms still green with it on -> go to the octahedral impostor shader path. Can share a launch with the flicker A/B only if the flicker skip is added to a copy of this launcher (one question per phase). Linked by the user: intermittent LIGHT staircasing around the player/objects under heavy load (not shadow cascades).
4. Low-RAM (AMD tester, 16 GB): exp/lowram-other b011d8660 built (exe 15fe735d, 11 tests pass), Play-exp-lowramother-sim.cmd ready, NOT run. Plan ONE sim safety check, then one tester build.
5. PIX: installed, exp/pix-capture built, never tried in game (PIX-CAPTURE.md).
6. Wave64: tests T3/T4 next (GDKX-WAVE64.md), then a game run with the 4 particle hashes in VICTORY_WAVE_WIDE_ONLY. Note 7f61193d is also a weather particle shader: decide item 1 first.

## Tools
- tools-victory: wait_port.py, wait_world.py, tp.py [x y z] (teleport + clock 12), sample_spot.py <n> <settle> (heavy spot), cap.py <count> <every> (diagnostics builds only), blink.py (needs frame-N.png names), liferun.py (stretch-life steps), stretchrun.py.
- If wait_world shows player at (-2010.98, -5293.27) he is in a car: F, wait 6 s, then teleport (else it snaps back).
- Run-log ARTIFACT is not writable from this login (public artifact outside the org): use local rundb (python tools-victory\rundb.py ingest) + WORKBOARD. Rows owed there: 162636, 163015, 163349, 165459, 165937 (+ 155159, 160712, 161109).
- Never use the MCP screenshot tool (copies the desktop).

## Scout-apply line (added ~17:3x)
USER: "scout and apply". The scout session now also ports picks: exp/scout-apply-N branches stacked on exp/green-trees 711a53e53, each new item behind a switch default OFF, built, with Play-exp-scoutapplyN.cmd (on) / -off.cmd. Notes in SCOUT-APPLY-N.md + scout-applied drops. Main: test the newest scout-apply build in its batch runs (it already contains batch-25 + green-trees); if main drops 7f61193d or changes the base, tell the scout session (write it in WORKBOARD) so the next apply rebases.
