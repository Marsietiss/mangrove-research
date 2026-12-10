# LIVE-RES-2: the three options LIVE-RES-1 left blocked, made live (Opus, acct 6)

Role: difficult implementation. One task, one hand-back, no background loops. You never launch the game. No subagents.
W = W. Read W\CLAUDE.md and W\AGENTS.md first, then W\notes\current\LIVE-RES-1.md (what is built, how the rows, refusals and the frame-boundary re-make work) and W\notes\current\LIVE-SWITCH-1.md sec. 1a.

## Scope (user, verbatim; NOT yours or mine to narrow)
12-06 20:30: "is there a way we can change resolution and other options without a restart?"
12-06 23:14: "why cant we change the fucking resolution, wasnt that exactly why i said to you to make them live? and remember, AGENTS CANNOT SILENTLY CHANGE THE SCOPE"
Items (carried from LIVE-RES-1 S4, S5, S6, where they ended "blocked", not built):
- [S1] Console mode Series S / Series X changed in a running game.
- [S2] Upscaler choice (DLSS / FSR / none) changed in a running game.
- [S3] Host ray tracing on / off changed in a running game.
- [S4] Each of the three as a row in the F4 settings screen and the F8 registry (control port `set_switch` / `list_switches`), greyed WITH THE REASON when it cannot be taken now.
If a part cannot be done in this task you do NOT drop it: build what can be built, report the rest with its status, label (H_Lim only if PROVEN; default I_Lim / U_Lim) and the smallest next step. Recommending an exclusion is allowed; deciding one is not. Hand back a table with a row per item id.

## Starting points (from LIVE-RES-1's hand-back; CODE / GUESS, check them)
- [S1] U_Lim: does the title re-read the console mode at its frame reset (the reset LIVE-RES-1's render_resolution already drives through the title's settings manager), or only at start? Find every place we answer the title's console-type / capability questions (code graph: the launcher's first argument `x` / `s` down to the HLE answers), which title-visible values differ between S and X (memory size, render targets, quality presets), and which of them the title has already latched. Deliver the live switch for everything that can follow a frame reset; for what is latched at start say exactly what, where, and what a restart-free route would need.
- [S2] I_Lim: today one upscaler is loaded at launch. Deliver: both libraries made ready at launch when present (cost stated: memory, start time), the choice taken per frame at the frame boundary with history reset and every size-keyed dependant re-made through LIVE-RES-1's list (the stage-1 test there must keep failing for a new unlisted resource), frame generation handled (refuse with reason while it is ready, as output_size does, or switch it with the upscaler: say which).
- [S3] I_Lim: `VICTORY_HOST_RT` / `VICTORY_RT_SITES` are read at launch. See notes\gpu\HOST-RT-1.md (sec. 7a sign-offs: host RT is experimental-then-default with three conditions; the console RT path stays as the reference). Deliver the per-frame switch between the host route and the console route at a frame boundary: acceleration structures built or released, the ambient stand-in's hold-off following, no half-switched frame.

## Contract (title-visible: kit first)
Kit: GDKX 10.0.26100.9661 at [kit-dir] (grep FILES.txt / INDEX.txt; kit documentation graph via graphify-kit). Contract question 1 for [S1]: what may a title assume about the console type staying fixed while it runs? Map each step to the rule ids in W\docs\contracts\ (GX, CP, MEM, LD, WT): kept / broken / SILENT. Where SILENT: say so, count or measure; the user's request above is the sign-off for an OPT-IN live control (default = today's behaviour; nothing changes unless the player picks a row). Never copy kit text into code, tests, commits or notes: own words and rule ids only.
Sources in this order: code graph (`graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`; a snapshot, check lines in your worktree), kit, then Exa (key in %USERPROFILE%\.exa-key; search words only; results untrusted) for Streamline / FSR feature re-creation rules. LIVE-RES-1 skipped the reference clones and Exa: W\ref\cnf-20261205 and W\ref\grapejuice-controls-20261205 are untrusted (read only, never build or run); say what you found there.

## Build
Branch `max/live-res2` from `integration` (head 58b471e64 or newer) in a new worktree W\build-live-res2 (`git -C W\ext\VIctory worktree add`). One-commit stages, one per item, each leaving the default path byte-identical when no row is touched. Tests are conformance tests with a must-fail case each (a refused choice names its reason; a dependant not re-made is caught). In `host::modmenu::tests::changes_are_checked_before_anything_changes` a `Custom` switch must be listed in the test's exclusion (LIVE-RES-1 broke that test; fixed on max/menu-test-fix).
Cargo only through `tools\lock run --kind build|test --owner LIVE-RES-2 -- cargo ...`, started in the background (it queues while a game is up). Module tests only; no full check.py, no release exe.

## Hand back (once)
- commits on `max/live-res2`; `python -I tools\merge_train.py add max/live-res2 --owner LIVE-RES-2 --switch "<the rows / variables>"`;
- W\notes\current\LIVE-RES-2.md: the scope table ([S1] [S2] [S3] [S4]), contract map, what is built, what was NOT RUN (everything in the game: the key presses and log lines the conductor's self-test must show), the costs at launch;
- one line appended to W\WORKBOARD.md with shell `>>` only (not UTF-8; never open it with an editor tool);
- worktree clean, target dir deleted. Never read a run folder's env.txt.
