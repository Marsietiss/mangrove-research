# Handoff 13 (2026-11-29, 15:26 by the PC clock)

Newer than HANDOFF-12, whose "15:35" and many WORKBOARD times run ahead of the PC clock. Take times from `date`.
Read this, then CLAUDE.md and the last 10 lines of WORKBOARD.md. HANDOFF-12 still holds for builds, spots and the stretch-cap details.

## How to resume (user, 15:25: "you are using agents right" / "do not work on main")
- **Main does not do the work itself.** Give each open area below to its own fresh Sonnet agent (Opus only for deep work) with a short brief. The agent reads this file itself. The last session did nearly everything in main and used only one agent (the scout): don't repeat that.
- Main only manages the game (one at a time, BUILD-HOLD protocol), starts and stops runs, and reports briefly. Agents must not touch a game the user is playing.
- The user joins running games without saying so. Check the position before pressing any key. Never run a test that can break the picture without telling the user first.

## State now
- The game is STILL RUNNING: run 20261129-152127-exp-lanewake-mt (PID 37056), at the heavy spot. Live switches checked after the last test: barrier_test 0, barrier_narrow 0, lane_wake_early 0, refresh_from_writers 1. MERGE_SUBMISSIONS=1 and HEAP_TICKET=1 are launch switches, so they stay on until it is closed. Not a build to keep playing on (slower, see below); for play use Play-0.2.0-dev.23-best.cmd.
- Tested line: **0.2.0-dev.23** (0d542aa56, pushed). Nothing new was pushed and no code changed this session.
- C: 20.3 GiB free (`df`), just above the 20 GB rule: free space before any build or capture run. Already deleted (cargo output only): victory-bvh\target-bvh, -bvh2, -bvh3, mangrove\target\debug.
  - Keep: build-0.2.0-dev.6\target (19 GB; looks like the shared build target, not confirmed), cache-0.2.0-dev.6 (the stretch-cap launcher's cache), cache-mod8 (named in current launchers).
  - Don't delete without asking: xcl-next\target (4.7 GB, also holds logs, a zip and pngs), cache-coolfox (11 GB, only old launchers name it), C:\victory-mod41-target and -mod44-target (an earlier session's safety check blocked deleting these; left for the user).
  - The white test's 9 capture folders are in run 152127 (whole run folder 86 MB).

## Results this session
1. **White-out: CAUSE CONFIRMED = our diagnostic `barrier_test=groups`.** The user saw everything go white and come back during our tests in run 150637. Reproduced in run 152127 with only that switch flipped, 2 of 2 cycles, our own frames captured (centre crop, mean brightness 0-255):
   - control 119-127; after 0 -> groups: 128, 178, 212, 233, 243, 250 ... 254-255, and it stays white; after groups -> 0 it stays white for about 30 frames, then fades back to 115-127.
   - The run also had MERGE_SUBMISSIONS and HEAP_TICKET on; run 150637 had neither and the user saw white there too. The mechanism (exposure reading unfinished data) is a guess. Off by default, so normal play is not affected. Never use it while the user is watching without saying so.
   - `lane_wake_early` was NOT tested alone for white (stopped at the user's request). The user said "white" while barrier_test was being flipped.
   - The user ended run 150637 by killing the process (exit 1, not a crash) and says the white-out is not related to the kill. In that log the title's frame counter stands at 23787 from 775.3 s to the last timer line at 781.6 s: cause unknown.
2. **Barrier narrowing: closed.** Census: 1 of ~748 barrier groups per frame has nothing to wait for, and there are 0 pipeline syncs, so barrier_narrow has nothing to remove. This stands by itself. The timing (barrier_test=groups 47.6 ms @6517 vs 47.5 @6550) supports it less: by result 1, the picture was probably white during those phases.
3. **lane_wake_early: neutral, keep 0.** Set 1 (n 15 each): 1 47.8 @6407 vs 0 48.8 @6504 = -0.7 ms draw-corrected, cycle 3 reversed. Set 2, cycles 1-3: about +0.4 ms raw (weak: the user took over at an unknown time); cycle 4 void, and so is the script's "-2.93". The counter "landing start -> wake" can't be compared between on and off (LANDING_BEGAN is overwritten by the next landing).
4. **MERGE_SUBMISSIONS=1 + HEAP_TICKET=1 (run 152127, same exe 325fe118, separate launch): no gain, do not ship.** 52.8 ms median, 53.5 mean @6110 mean draws (3791-6812, n 16), 8.76 us/draw, against 7.25-7.50 for the off states of run 150637 before the user took over. Merge really was on (38-40 submissions -> 10-11). Shirt and face looked normal (user: "looks okay"). Limits: one launch, no off relaunch in the same session, draws swung, and the two switches were not separated, so neither is judged alone. A host memory pressure warning was logged (run 150637 also logged one, at 15:15:25).
5. Refused pipelines in run 150637: 7, all COMPUTE. 6x 0x80070057: 02384a60fda6f2d0 407eca669212d400 57f1b81de55c2842 5e3dd99e0f067aee 6b82bc7d22016cb5 ae0deeafe219c15c; 1x 0x8007000E: 7f61193d2c0e5f22. No root-signature failures logged.

## Open areas (one agent each)
| area | next step |
|---|---|
| **Stretch above 32 lists (worth ~6-7 ms, top priority)** | exp/stretch-cap 802811a17, Play-exp-stretchcap.cmd, STRETCH-CAP.md (with today's addition). NOT RUN; needs the user's eye at (-2029.14, -5326.99, 5.98). New from fever308 (PR #7): on their 4090 it began ~1 s after the FIRST raise 32 -> 512, lasted ~20 s, then later 512 and 64 phases were clean. On ours the first 64 looked clean, then 512/128/64 stretched. So log every flip's time, read the counters from the first second after each raise, and repeat the first raise before trying a fix. An agent can prepare the flip-and-log script now (one command at a time, see Tools); main runs it. |
| Refused compute pipelines | List above; an earlier agent was stopped with uncommitted work in build-exp-refused (look before starting again). Scouted #2398 (mesh/pixel only) and #3837 (root signature) don't match ours. |
| Low-RAM | [trustno1 #2461](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/2461) (FILE_BACKED_PAGES=large, opt-in; author measured commit +18.2 -> +11.4 GiB on a 4080S 16 GB): check its base #1226 first. Test-first, not pulled. |
| Other leads | HANDOFF-12 "Scout picks waiting" (#3835, HUMAN 141c6a18, gap sweep section 2, B1, D3). |
| Forks / PR #7 | Our reply is posted (comment 7256412977). Not told yet: anything from run 152127. Don't merge without the user. |

## Tools (saved in work\tools-victory)
- `ablive.py <switch> <A,B> <cycles> <samples>`: live A/B. Taps J/L, checks each flip in get_stats, stops if the player moves more than 1.5 m, restores the switch at the end. It does not notice camera-only input.
- `whitetest.py <switch> <on> [cycles]`: flip plus frame capture, brightness per frame. It can turn the screen white: warn the user first. It does not check the player's position (it presses no keys).
- **The control port runs one command at a time, one client after another.** A flip sent during a capture waits until the capture is done; send the flip and the capture together on one connection, as whitetest.py does.
- Don't kill either script mid-run: the restore would not happen. If one dies, check perf_switches in get_stats. `list_switches` does not show lane_wake_early, barrier_test or barrier_narrow; get_stats does.
- Don't use `sed -i` on WORKBOARD.md: it strips the mixed CRLF line endings (happened today, restored from a copy). Append only.
- The shell's working directory is now build-exp-lanewake: use absolute paths.

## Watches
- Crons (session-only; they survived the last /clear, so run CronList before making new ones): scout 3da7d32d at :07/:37 (new prompt: compares with dev.23, uses DoubleGhosty/cool_fox, takes the time window from the drop's contents), doc watch 7b84280f at :22/:52. They fire some minutes late.
- The scout cron is essential: ONE Sonnet agent each time. Newest drop: scout-applied\2026-11-29_1518_scout.md, window end 13:18Z; its picks are handled (WORKBOARD). avatarmanz/VIctory-7900XTX is 404 (not checked).
- Monitors last 30 minutes at most: scout-applied was armed about 15:00 and the git watch just after, so expect to re-arm both. The git watch covers only Mangrove + Chezzuss/VIctory issues, PRs and comments; HANDOFF-11 also wanted upstream merges and fever308 commits.
- Google Doc (HANDOFF-12): not updated this session. Still to add: fill_on_card, resend_split, stretch spot, dev.23 coast fix, plus today's barrier, lane-wake and merge/ticket results.
