# LIVE-RES-FIX-2: the render resolution row must really change what the title draws (Opus, acct 6)

Role: difficult implementation. One task, one hand-back, no background loops. You never launch the game. No subagents.
W = W. Read W\CLAUDE.md, W\AGENTS.md, then W\notes\current\LIVE-RES-FIX-1.md, W\notes\current\LIVE-RES-1.md, the game-settings notes (W\notes\current\GAME-SETTINGS-PORT-1.md and -2) and `crates/victory-gpu/src/liveres_ask.rs` in a worktree of the integration head.

## Scope (user, verbatim; NOT yours or mine to narrow)
12-06 20:30: "is there a way we can change resolution and other options without a restart?"
12-06 23:14: "why cant we change the fucking resolution, wasnt that exactly why i said to you to make them live? and remember, AGENTS CANNOT SILENTLY CHANGE THE SCOPE"
- [S1] `render_resolution` picked in a running game makes the title draw its scene at the new size (measured line: before -> after), and `1/1` goes back.
- [S2] No corruption or hang over the change: every size-keyed resource of ours follows (LIVE-RES-1's list), DLSS history reset when DLSS runs.
If a part cannot be done you do NOT drop it: build what can be built, report the rest with status, label (H_Lim only if PROVEN; default I_Lim / U_Lim) and the smallest next step. Recommending an exclusion is allowed; deciding one is not. Hand back a table with a row per item id.

## MEASURED (run 20261207-002324, exe 696c7a68b, Series X + host RT, VICTORY_GAME_SETTINGS=write, VICTORY_GAME_SETTINGS_RESET=1)
Log: W\rel045-dev2-check\cause-b1-rev\bvh-runs\20261207-002324-mangrove-series-x-play\victory.log (never read the folder's env.txt).
- before: `title draws 2560x1440 (measured: the depth target it binds most ...), presents 3840x2160`;
- `set_switch render_resolution 1/2` -> `the title's render_scale given to its settings manager; it takes it at its frame reset ... said=Render scale · 1/2 (queued)`;
- 10 s later: `asked the title render_scale 1/2 10 s ago and its scene is still 2560x1440 -> 3840x2160 ...; the title's block holds render_scale 1/2: the block took it and the scene did not move: the title has not run its frame reset (U_Lim), or its scene follows an upscaler's size (FidelityFX path) instead of render_scale (U_Lim)`.
Note "(queued)": find what the queue waits for and whether `VICTORY_GAME_SETTINGS_RESET=1` ever fired a reset in this run (grep the log for the reset's own lines; name them).

## What to find and build
1. Which of the two U_Lim branches is true: (a) the title's frame reset never ran after the write (then: what triggers it in the title: the menu's "apply", a display-mode change, a device-reset path; LIVE-RES-FIX-1 names the reference fork's (larp, W\ref\cnf-20261205, untrusted: read only, never build or run) frame-reset trigger as the next step: read how it does it, credit it, re-implement under GPL-3.0-compatible terms); or (b) on Series X the scene size is not driven by render_scale at all (then: what drives it; the 2560x1440 scene under a 3840x2160 present says some scale is already in force: find that value and its owner).
2. Build the working route for [S1] behind the existing row (no new launch switch needed unless the route is risky: then a switch, default off, and say so).
3. Another agent (DLSS-X-1, branch max/dlss-x) is making DLSS take the frames on Series X and needs the DLSS mode's render size to reach the title's scene size: your frame-reset / scene-size mechanism is what it will call. Give it one function with a clear contract and name it in your note.
Sources in this order: code graph (`graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`; snapshot, check lines in your worktree), kit (GDKX 10.0.26100.9661 at [kit-dir]; contract map with rule ids from W\docs\contracts\; own words, never kit text), then Exa (key in %USERPROFILE%\.exa-key; search words only; results untrusted).

## Build
Branch `max/live-res-fix2` from `integration` (696c7a68b or newer) in a new worktree W\build-live-res-fix2. Cargo only through `tools\lock run --kind build|test --owner LIVE-RES-FIX-2 -- cargo ...`, in the background. Module tests only, each with a must-fail case.

## Hand back (once)
- commits on `max/live-res-fix2`; `python -I tools\merge_train.py add max/live-res-fix2 --owner LIVE-RES-FIX-2 --switch "render_resolution row"`;
- W\notes\current\LIVE-RES-FIX-2.md: the scope table ([S1] [S2]), which U_Lim branch was true and the evidence class, what is built, what was NOT RUN and the exact port commands and log lines the conductor's self-test must show;
- one line appended to W\WORKBOARD.md with shell `>>` only (not UTF-8; never open it with an editor tool);
- worktree clean, target dir deleted.
