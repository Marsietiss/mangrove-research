# FREECAM-FOLLOW-1 brief (Sonnet 5.5, routine implementation). No game launch. No sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md, W\CONDUCTOR.md,
W\notes\process\RESTART-0830-COMMON.md, then W\notes\current\FREECAM-KEY-1.md whole (the free-fly camera, VICTORY_FREECAM_CONSISTENT, "Correction 2").
A predecessor died on an account limit after ~25 min: its work, if any, is in worktree W\build-freecam-follow (branch max/freecam-follow).
Look there first (git status / log / diff) and CONTINUE it; create the worktree only if it does not exist:
`git -C W\ext\VIctory worktree add W\build-freecam-follow -b max/freecam-follow integration`.

PROBLEM (user, eye, 2026-12-06): in free-fly camera mode the world streams around the PLAYER, not the camera (player 6.4 km away: 2011 draws;
player teleported to the camera: ~5.1-5.5k draws). User: "we need to make the player entity follow the freecam somehow, maybe place it
directly behind the camera?"

TASK: behind `VICTORY_FREECAM_PLAYER_FOLLOW` (default off = byte-identical; live control switch / mod-menu toggle if cheap), while the
free-fly camera is engaged, keep the player ped near the camera. Existing pieces (find through the code graph: modmenu control / camkey /
freecam / camfly modules): the control port's teleport (ped to x, y, optional z, heading, hold_frames 0..600 to pin; main game thread) and
the fly pose (fly_x/y/z, yaw, pitch).
- Placement: value `behind` = a few metres behind the camera along its view direction, at camera height, held so it neither falls nor takes
  fall damage; value `ground` = on the ground under the camera (heightmap). Recommend one and say why.
- Rate: move at engage and when the camera is more than N metres from the ped (N a parameter; say your default), not every frame.
- Disengage: by default leave the ped on the ground under the camera (fly somewhere and be there); a value returns it to the start. Never
  leave it pinned in the air. In a vehicle (existing seat state): do nothing, count as refused.
- Interaction with VICTORY_FREECAM_CONSISTENT and with tools-ab\ab.py (it teleports to `spot` and pins the fly pose): must not fight the
  harness; default off keeps benchmarks unchanged; say what happens when on.
- Per-second log line: flying frames, moves, refused (vehicle / teleport hook not valid / other), camera-ped distance; unaccounted 0.
The player's position is title state: this is a mod feature that changes gameplay state on purpose, off by default, only while flying; say so
(no contract rule claimed). Tests: own modules through the lock (placement maths, threshold, engage / disengage state machine, vehicle
refusal), each with a must-fail case. No full check.py, no release exe.
Hand-back: merge train (`python -I W\tools\merge_train.py add max/freecam-follow --owner FREECAM-FOLLOW-1 --switch "VICTORY_FREECAM_PLAYER_FOLLOW
(default off)" --worktree W\build-freecam-follow`), a section in W\notes\current\FREECAM-KEY-1.md with the user's eye check as numbered steps,
one line appended to W\WORKBOARD.md (not UTF-8: shell `>>` only). Final reply short: commit, switch values, tests, NOT verified, eye steps.
