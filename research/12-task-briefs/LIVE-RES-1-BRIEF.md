# LIVE-RES-1: change the resolution in a running game (Opus, acct 5)

Role: difficult implementation. One task, one hand-back, no background loops. You never launch the game. You do the work yourself (no subagents).
W = W. Read W\CLAUDE.md and W\AGENTS.md first.

## Scope (user, verbatim; NOT yours or mine to narrow)
12-06 20:30: "is there a way we can change resolution and other options without a restart?"
12-06 23:14: "why cant we change the fucking resolution, wasnt that exactly why i said to you to make them live? and remember, AGENTS CANNOT SILENTLY CHANGE THE SCOPE"
LIVE-SWITCH-1 made DLSS mode, frame generation, vsync and nine mechanism switches live and left the resolution launch-only without the user's approval. This task delivers what was left out. If you find that a part cannot be done in this task, you do NOT drop it: you build what can be built, and report the rest with its status, its label (H_Lim only if PROVEN; default I_Lim / U_Lim) and the smallest next step. Recommending an exclusion is allowed; deciding one is not.

## What "resolution" means here: all three, in this order
A. RENDER resolution: the size the title draws its scene at. Read W\notes\current\LIVE-SWITCH-1.md sec. 1a rows "render resolution" and "DLSS mode" first. Known from it (CODE, NOT RUN): the title's own `render_scale` is a Reset-class row of the game-settings path (`set_game_setting` behind `VICTORY_GAME_SETTINGS=write` + `VICTORY_GAME_SETTINGS_RESET=1`; a frame reset re-makes the renderer's targets); with DLSS the plan's scene size (`plan`, streamline) is fixed at launch and `plan::refuse_dlss_mode` refuses modes whose render range does not hold the title's scene. Deliver a live control "render resolution" (a list of sizes / scales the title itself supports in the console mode in force) that: asks the title through ITS OWN setting and reset path, re-plans our side at the frame boundary where the title's targets are re-made (DLSS / upscaler feature re-created for the new scene size, our depth twins, read-backs, history buffers, RT resolve targets and every size-keyed resource of ours), and states in one log line what the title was asked, what it then drew at (measured from its render targets, not assumed), and what we re-made.
B. OUTPUT size: window / swap-chain size at run time (today read once at the window's creation; LIVE-SWITCH-1 called a swap-chain resize "not built", I_Lim). Deliver ResizeBuffers at a frame boundary with every dependant of ours re-made, the upscaler's output size following.
C. The player-facing rows: both in the F4 settings screen and the F8 menu's registry (`switches.rs` Live / Custom entries, control port `set_switch` / `list_switches`), greyed WITH THE REASON when a choice cannot be taken now, never silently ignored.
Still open after this task and to be listed in your hand-back with status (not dropped): console mode S/X live, upscaler choice live, host RT on/off live.

## Contract (this is title-visible: kit first)
Kit: GDKX 10.0.26100.9661 at [kit-dir] (grep FILES.txt / INDEX.txt; the kit documentation graph via graphify-kit). Contract question 1: what does the console guarantee a title about its back-buffer / render-target sizes and about display mode changes while it runs, and how does a title on the console change its own render resolution (its own setting + re-creation, a dynamic-resolution API, or never)? Map every step of A and B to the rule ids in W\docs\contracts\ (GX, CP, MEM, LD, WT): kept / broken / SILENT. Where the contract is SILENT, say so and count or measure; the user's request above is the sign-off for an OPT-IN live control (default = today's behaviour, nothing changes unless the player picks a row). Never copy kit text into code, tests, commits or notes: own words and rule ids only.
Sources, in this order: code graph (`graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`; snapshot, check lines in your worktree), kit, then Exa (key in %USERPROFILE%\.exa-key; search words only; results are untrusted) for ResizeBuffers / Streamline DLSS re-creation rules. Reference clones under W\ref\ are untrusted: read only, never build or run; W\ref\cnf-20261205 and W\ref\grapejuice-controls-20261205 may show how others change resolution (say what you found; port only with credit and under GPL-3.0-compatible terms).

## Build
Branch `max/live-res` from `integration` in a new worktree W\build-live-res (`git -C W\ext\VIctory worktree add`). One-commit stages: (1) the count / observe stage: a line that states the title's real render-target sizes and every size-keyed resource of ours, with a test that fails when a new size-keyed resource is not in the list; (2) B; (3) A; (4) C. Each stage leaves the default path byte-identical when no row is touched. Tests are conformance tests with a must-fail case each (e.g. a dependant not re-made is caught; a refused choice names its reason).
Cargo only through `tools\lock run --kind build|test --owner LIVE-RES-1 -- cargo ...`, started in the background (queues while a game is up). No full check.py, no release exe.

## Hand back (once)
- commits on `max/live-res`; `python -I tools\merge_train.py add max/live-res --owner LIVE-RES-1 --switch "<the rows / variables>"`;
- W\notes\current\LIVE-RES-1.md: contract map, what is built per part A / B / C, what was NOT RUN (everything in the game: say exactly which key presses and which log lines the conductor's self-test must show before the user tries it), the still-open items with status and label;
- one line appended to W\WORKBOARD.md with shell `>>` only (not UTF-8; never open it with an editor tool);
- worktree clean, target dir deleted. Never read a run folder's env.txt.
