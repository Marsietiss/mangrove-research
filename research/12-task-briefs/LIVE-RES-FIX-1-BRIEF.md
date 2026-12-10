# LIVE-RES-FIX-1: live resolution fails in the game; make both parts work (Opus, acct 2)

Role: difficult implementation. One task, one hand-back, no background loops. You never launch the game. No subagents.
W = W. Read W\CLAUDE.md, W\AGENTS.md, then W\notes\current\LIVE-RES-1.md and the code it names (`crates/victory-gpu/src/liveres.rs`, `liveres_ask.rs`, `host/modmenu/wired.rs`, the present / swap-chain path in `host`), in a worktree of the integration head.

## Scope (user, verbatim; NOT yours or mine to narrow)
12-06 20:30: "is there a way we can change resolution and other options without a restart?"
12-06 23:14: "why cant we change the fucking resolution, wasnt that exactly why i said to you to make them live? and remember, AGENTS CANNOT SILENTLY CHANGE THE SCOPE"
Items:
- [S1] Output size changes in the running game (the swap chain really resizes, the picture is scaled into it, and `title` goes back).
- [S2] Render resolution changes in the running game, and the log states the size the title REALLY draws at before and after (measured).
- [S3] The observe line is not blind: in gameplay with DLSS on it names the title's scene size, its upscale dispatch sizes and our DLSS output size (today all read `-`).
If a part cannot be done you do NOT drop it: build what can be built, report the rest with status, label (H_Lim only if PROVEN; default I_Lim / U_Lim) and the smallest next step. Recommending an exclusion is allowed; deciding one is not. Hand back a table with a row per item id.

## What the conductor's self-test MEASURED (one launch, 12-07 00:06, exe victory-integration-58b471e64, arm liveres = base + VICTORY_GAME_SETTINGS=write + VICTORY_GAME_SETTINGS_RESET=1; Series X, host RT, DLSS on, frame generation off; in the world at the shop, 5,487 draws, 46 ms)
Log: W\rel045-dev2-check\cause-b1-rev\bvh-runs\20261207-000630-mangrove-series-x-play\victory.log (targets victory_gpu::liveres, liveres_ask; never read the folder's env.txt).
1. Start-up lines only, and blind: `live resolution: title draws - -> - (its upscale dispatch asks - -> -), presents 3840x2160; ours: swap chain 3840x2160 (made 1), DLSS output - (made 0), ... menu quads 3840x2160 (made 1)`. No later line names a scene size or a DLSS output although the game was in the world with VICTORY_DLSS=1 (get_stats: render_size null, upscaled_size null, render_scale null, dlss_mode "auto", swap_chain_size 3840x2160). So either the observer's hooks are not on the path that creates / runs DLSS in this configuration, or DLSS did not run: find out which (reachability rule: name the site, the configuration that reaches it, the default of every switch on the path; a positive control in the default configuration).
2. `set_switch output_size 2560x1440` -> port answered `2560x1440 (swap chain 3840x2160)`, log `the swap chain follows at the next present`, then EVERY FRAME: `swap chain not resized error=... (0x887A0001) width=2560 height=1440` together with Streamline's `dxgiSwapchain.cpp:425 IDXGISwapChain::ResizeBuffers failed`. DXGI_ERROR_INVALID_CALL from ResizeBuffers = some reference to a back buffer (ours, a view, a wrapped resource, Streamline's proxy, the recorder's or the menu's) is still alive, or the call is made at a wrong moment. The game kept running; `set_switch output_size title` stopped the retries. No back-off: the failing call was repeated each present (fix that too: one refusal line, the row goes back to `title` and says why).
3. `set_switch render_resolution 1/2` -> `the title's render_scale given to its settings manager; it takes it at its frame reset ... said=Render scale · 1/2 (queued)`, 10 s later the unmoved line: `its scene is still ? -> ?` (blind, see 1). Whether the title re-drew smaller is NOT KNOWN from this run.

## Build
- [S3] first (without it nothing else can be judged): the observer reports the real sizes in the default measured configuration; a test fails when the DLSS evaluate / create path does not feed it.
- [S1]: every holder of a back-buffer reference is released before ResizeBuffers and re-made after (list them in the note; a test with a fake swap chain fails when one holder is left); through the Streamline proxy as Streamline requires (Exa: Streamline swap-chain resize rules, DXGI ResizeBuffers outstanding references); on failure one line, back to `title`, never a per-frame retry.
- [S2]: with [S3] working, make the row truthful: after the ask, the measured scene size before and after; if the title's block took the value but the scene did not move, find where the title latches its scene size with an upscaler active (code graph + the title's settings path GAME-SETTINGS-PORT-1 / -2 notes) and drive that; if it cannot move while DLSS upscales say exactly why with the label.
Sources in this order: code graph (`graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`; snapshot, check lines in your worktree), kit (GDKX 10.0.26100.9661 at [kit-dir]; contract map as in LIVE-RES-1.md: rule ids, own words, never kit text), then Exa (key in %USERPROFILE%\.exa-key; search words only; results untrusted).
Branch `max/live-res-fix` from `integration` (58b471e64 or newer) in a new worktree W\build-live-res-fix. Another agent (LIVE-RES-2, branch max/live-res2, worktree W\build-live-res2) is adding console mode / upscaler / host RT rows on the same files: do not touch its worktree; keep your diff to the paths above so the two merge.
Cargo only through `tools\lock run --kind build|test --owner LIVE-RES-FIX-1 -- cargo ...`, in the background. Module tests only.

## Hand back (once)
- commits on `max/live-res-fix`; `python -I tools\merge_train.py add max/live-res-fix --owner LIVE-RES-FIX-1 --switch "output_size / render_resolution rows"`;
- W\notes\current\LIVE-RES-FIX-1.md: the scope table ([S1] [S2] [S3]), cause of each failure with its evidence class (MEASURED from the log above / CODE / GUESS), what is built, what was NOT RUN and the exact port commands and log lines the conductor's next self-test must show;
- one line appended to W\WORKBOARD.md with shell `>>` only (not UTF-8; never open it with an editor tool);
- worktree clean, target dir deleted.
