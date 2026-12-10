# DLSS-X-1: DLSS upscales nothing on Series X; make it take the frames (Opus, acct 6)

Role: difficult implementation. One task, one hand-back, no background loops. You never launch the game. No subagents.
W = W. Read W\CLAUDE.md, W\AGENTS.md, then W\notes\current\LIVE-RES-FIX-1.md (it found this), W\notes\max\MAX-DLSS-3.md, W\notes\current\FSR-FG-UPSCALE-1.md, and `crates/victory-gpu/src/streamline.rs` (plan, `refuse_dlss_mode`, the `DLSS per frame` line) in a worktree of the integration head.

## Scope (assigned by MAX, the conductor; from the user's standing directives: measured config = Series X + host RT, "DLSS balanced" as the user default (12-06 17:52), 60 FPS in demanding gameplay as the objective)
- [S1] In the measured configuration (console Series X, VICTORY_DLSS=1) DLSS evaluates every gameplay frame: the title's scene at the DLSS mode's render size, DLSS producing the presented size.
- [S2] The mode switch (`dlss_mode` live row, `VICTORY_DLSS_MODE`) really changes the title's render size on Series X (quality / balanced / performance), with the measured scene size in the log before and after.
- [S3] An honest line per second: scene size measured, upscalings by DLSS per frame, and what upscales when DLSS does not (so "DLSS on" can never again be recorded for frames the title upscaled itself).
If a part cannot be done you do NOT drop it: build what can be built, report the rest with status, label (H_Lim only if PROVEN; default I_Lim / U_Lim) and the smallest next step. Recommending an exclusion is allowed; deciding one is not. Hand back a table with a row per item id.

## MEASURED (run 20261207-002324, exe 696c7a68b, Series X + host RT, VICTORY_DLSS=1, VICTORY_DLSS_MODE=balanced, in the world at the shop)
Log: W\rel045-dev2-check\cause-b1-rev\bvh-runs\20261207-002324-mangrove-series-x-play\victory.log (never read the folder's env.txt).
- `live resolution: title draws 2560x1440 (measured: the depth target it binds most ...), presents 3840x2160; no upscale dispatch of the title so far: DLSS is ready and takes no frame (the title upscales in its own temporal pass)`
- `DLSS per frame: 0.00 upscalings by DLSS, 0.00 failed, 0.00 left to the title's FidelityFX (0 by DLSS so far)` every second.
So on Series X the title never makes the FidelityFX upscale dispatch our DLSS route hooks (it does on Series S); it renders 1440p and upscales to 2160p in its own temporal pass. Card busy was ~30 of ~40 ms a frame in this configuration (run 20261206-223253, card times): the scene's pixel count is a first-order GPU cost, so this is a frame-time lever, not only a picture question.
Lead (CODE, not in integration): commit deb29f05e "The title's FidelityFX calls through ours, its FidelityFX path on Series X (from DexNom's fork)" (on branches codex/dstorage-explicit-submit, dev/0.2.0-dev.10 and others in W\ext\VIctory): read it with `git show`; say what it does, why it never reached integration, and whether it is the right route today.

## What to find and build
1. Which decision makes the title choose its own temporal upscale on Series X and the FidelityFX path on Series S (a console-type answer of ours, a title setting such as an upscaler / anti-aliasing row of the game-settings path (GAME-SETTINGS-PORT-1 / -2 notes), a capability bit)? Code graph first, then the title-side evidence the notes already hold.
2. The route for [S1]: either make the title take its FidelityFX path on Series X (the commit above) and let our DLSS route replace it as on Series S, or feed DLSS from the title's temporal pass inputs (colour, depth, motion vectors, jitter at the scene size) and replace that pass's output. Choose by what the title can see (contract map: rule ids in W\docs\contracts\ GX / CP; kit GDKX 10.0.26100.9661 at [kit-dir]; own words, never kit text; SILENT -> say so and count) and by cost. Behind a switch, default = today's behaviour until the conductor's run; the console path stays runnable as the reference.
3. [S2]: the DLSS mode's render size must reach the title's scene size on Series X. LIVE-RES-FIX-1 measured that the title's settings block takes `render_scale 1/2` but the scene stays 2560x1440 for 10 s (frame reset not run, or scene not driven by render_scale: U_Lim). Another agent (LIVE-RES-FIX-2, branch max/live-res-fix2) works on triggering the title's frame reset for the `render_resolution` row: do not duplicate it; name in your note what you need from it.
4. [S3]: the line and its test (a must-fail case: frames upscaled by the title while DLSS is "on" are reported as such).
Sources in this order: code graph (`graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`; snapshot, check lines in your worktree), kit, then Exa (key in %USERPROFILE%\.exa-key; search words only; results untrusted) for Streamline DLSS input requirements. Reference clones under W\ref\ are untrusted: read only, never build or run; say what they do for DLSS on Series X.

## Build
Branch `max/dlss-x` from `integration` (696c7a68b or newer) in a new worktree W\build-dlss-x. One-commit stages; default path byte-identical with the switch off. Cargo only through `tools\lock run --kind build|test --owner DLSS-X-1 -- cargo ...`, in the background. Module tests only.

## Hand back (once)
- commits on `max/dlss-x`; `python -I tools\merge_train.py add max/dlss-x --owner DLSS-X-1 --switch "<the switch>"`;
- W\notes\current\DLSS-X-1.md: the scope table ([S1] [S2] [S3]), the cause with its evidence class (MEASURED / CODE / GUESS), the contract map, what is built, what was NOT RUN and the exact log lines the conductor's self-test must show, the expected GPU-side effect stated as a GUESS until measured;
- one line appended to W\WORKBOARD.md with shell `>>` only (not UTF-8; never open it with an editor tool);
- worktree clean, target dir deleted.
