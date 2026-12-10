# LIVE-RES-FIX-1: live resolution fails in the game; make both parts work (Opus, 12-07)

Branch `max/live-res-fix` (worktree `W\build-live-res-fix`, from integration 58b471e64). Brief: `notes\process\LIVE-RES-FIX-1-BRIEF.md`.
Everything below is CODE + module tests. NOT RUN in the game (agents never launch).

## Scope table

| id | status | evidence or what is left |
|---|---|---|
| S1 | blocked (U_Lim): built in ddf9b7bd2, tests pass, NOT RUN in the game | cause found (MEASURED + CODE + Exa, below); every list of ours reset before ResizeBuffers; refusal = one line naming the holder + back-buffer ref counts, row back to `title`, no per-frame retry. Fake-swap-chain test with a must-fail case. Left: the run must show `the swap chain's buffers were made again` after `set_switch output_size 2560x1440` |
| S2 | blocked (U_Lim): built in ddf9b7bd2, tests pass, NOT RUN in the game | the ask watcher now compares the MEASURED scene (S3) before / after; the unmoved line says whether the title's block took the value. Left: whether the title re-draws at 1/2 (U_Lim until the run; on Series X it should, see S3: no upscaler decides its size there) |
| S3 | blocked (U_Lim): built in ddf9b7bd2, tests pass, NOT RUN in the game | cause found: on Series X the title makes NO upscale dispatch, so DLSS takes no frame and the dispatch-fed observer read `-` (MEASURED). New observer: scene size from the depth target the title binds, on every route; line names the dispatch count and says when DLSS takes no frame; `get_stats` render_size / upscaled_size fall back to it. Tests incl. must-fail and a reachability test |

No item excluded; none recommended for exclusion.

## Causes (with evidence class)

**S3, the blind line.** MEASURED: run 20261207-000630 and every Series X run of 12-06 in `cause-b1-rev` (19:32 to 00:06) log `0 by DLSS so far` where the DLSS line is visible (e.g. 194434, which reached the start state); `get_stats` render_size null. CODE: `liveres::title_upscale` and `picture::upscaled` are fed only by `streamline::upscale`, whose only caller is `victory-hle/src/modules/fidelityfx.rs::ffxDispatch`. The title's renderer selection (title+0x7e9421) takes the FidelityFX path (renderer 7) only on a Series S; Series X takes renderer 6, its own temporal pass (commit deb29f05e's message; larp `hooks.rs` `UpscalerMode`: "The title picks the FidelityFX path only on a Series S"; MAX-DLSS-1.md: "On Series X the title never takes renderer 7, so DLSS does nothing there"). The detour that forces renderer 7 on Series X (deb29f05e / d11233aa2 `native_1440p::prepare_upscaler`) is NOT in integration.
=> **Consequence for the conductor (not in my scope, reported):** in the measured config (Series X + "DLSS balanced") DLSS does nothing; the scene is the title's own render_scale x output, upscaled by its temporal pass. "DLSS balanced" in the profiles is inert there.

**S1, ResizeBuffers 0x887A0001 every present.** MEASURED: log lines 3181 onward, with Streamline's `dxgiSwapchain.cpp:425 ResizeBuffers failed`. CODE: the in-frame menu's lists `keep(back)` (`host/modmenu/frame/drawer.rs`) until their next reset; a hidden menu never resets them (stage-1 line shows `menu quads 3840x2160 (made 1)`: the menu drew, so its list kept a back buffer). Exa (windows-rs #1410; a D3D12 engine commit fixing the same INVALID_CALL): a closed, not-reset command list whose commands name the back buffer also blocks the resize, so the present's own copy lists (CopyResource / barriers into `back`) are holders too (GUESS until a run: the runtime's tracking is not documented). The old code also retried the resize at every present (one warn per frame).

**S2, unknown result.** MEASURED: `given to the title's settings manager: render_scale 1/1 -> 1/2 (reset)` then the unmoved line `still ? -> ?` (blind, S3). Whether the title re-drew: NOT KNOWN from that run.

## What is built (files)

| file | change |
|---|---|
| `liveres.rs` | S3: `depth_bound` / `depth_size` / `scene_window` / `pick` / `scene()` / `shown()` / `depth_fed()`; line now `title draws <scene> (measured: the depth target it binds most at the picture's aspect, N binds counted), presents P; <upscale dispatch sizes and count, or "no upscale dispatch of the title so far: DLSS is ready and takes no frame ...">; ours: ...`. S1: `BackIds`, `BackHolder`, `resize_sequence`, `resize_refused`, `resizes_refused` |
| `liveres_ask.rs` | S2: before/after = measured scene; unmoved line names the block's value and whether the scene was observed |
| `draw.rs` `State::set_targets` | S3 feed: `liveres::depth_bound` before the bind cache's early return (every draw list, every config, no switch) |
| `host.rs` | S1: `impl BackHolder for HostList` (reset + close), `back_ids`, `back_refs`, resize branch through `resize_sequence` with holders = present copy list, lists sent ahead, menu lists; refusal -> `resize_refused` (row back to title + re-present at the title's size, or one line per size for a title-driven size) |
| `host/modmenu/frame/drawer.rs` | `Drawer::lists()` |
| `picture.rs` | `get_stats` render / upscaled fall back to the measured scene / presented size |

S3 cost on the bind path: a thread-local compare per depth bind; on a change of depth target (or first bind of a present window on a thread) one GetDesc + one relaxed add on one of 16 slots. At each present: 16 slot loads/stores. Scene taken after it wins 3 present windows in a row (no flicker lines).
Selection rule: most-bound depth size per window with the presented picture's aspect (2 %) and no larger than it. Positive control: `N binds counted` in the line (0 with a drawing title = feed not on the path). Known weak spot (GUESS): a title pass that binds an output-aspect depth target more often than the scene's would win; the line names the count so a run can tell.

Holders of a back-buffer reference (S1): present copy list (`p.copy`), present lists sent ahead (`p.ahead`), menu lists (`p.menu`), diagnostics panel (diagnostics builds only; NOT handled), strict / native SR observers (`native_*`, `v_selected_tap`, `native_sr/collector`: only with VICTORY_NATIVE_SR_STRICT=1 or diagnostics, NOT handled), Streamline's proxy itself (not ours; FG off in the measured config).

## Switches
No new switch. `output_size` / `render_resolution` rows unchanged (LIVE-RES-1). Default path changes: the depth feed (always on, read only), the resize branch (runs only when a size changes), get_stats fallback.

## Contracts
GX: SILENT on host-side sizes (the observer only reads host textures). GX-A24 kept (no present added or dropped; the refusal path re-presents the same frame at the title's size instead of the scaled one, as `scale_failed` already did). Title settings: SILENT (LIVE-RES-1 sign-off).

## Tests
`cargo test -p victory-gpu --lib -- liveres picture settings_screen` through tools\lock: 30 passed, 0 failed (log `W\logs\live-res-fix-test.log`). Must-fail cases: a stuck holder is named and the fake swap chain refuses; a square shadow map bound more often is not the scene; the resize branch must pass all three holder groups (source test); the depth feed must sit before the bind cache (reachability).

## NOT RUN: what the conductor's next self-test must show
Same arm (Series X, DLSS on, GAME_SETTINGS=write + RESET=1), log filter must include `victory_gpu::liveres=info,victory_gpu::liveres_ask=info,victory_gpu::host=info`.
1. In the world, within a few seconds: `live resolution: title draws WxH (measured: ... N binds counted), presents 3840x2160; no upscale dispatch of the title so far: DLSS is ready and takes no frame ...` with W x H a real size (expected 3840x2160 at render_scale 1/1). `get_stats` render_size = that size.
2. `set_switch output_size 2560x1440` -> `the swap chain's buffers were made again for another size or format ... released=N` + a `live resolution:` line `kind=SwapChain old=3840x2160 new=2560x1440`; picture whole, scaled. If refused instead: ONE line `output_size: the swap chain was not resized (... still held by: X / or: the holder is outside our lists; back-buffer reference counts [..])`, and `list_switches` shows `output_size title`. Then `set_switch output_size title` -> resize back.
3. `set_switch render_resolution 1/2` -> within ~10 s `live resolution: asked the title render_scale 1/2 ... it now draws 1920x1080 -> 3840x2160 (scene measured from the depth target ...)`, or the unmoved line naming the block's value (`the block took it and the scene did not move` = the reset did not run: next step larp's reset request byte, below). Then `1/1`.

## Smallest next steps if the run says no
- S1 refused with no list of ours holding: the holder is Streamline's proxy or DXGI's; next = resize with the proxy's own rules (Streamline docs: ProgrammingGuide, swap-chain resize; release tagged resources first) or make the swap chain without the proxy for a scaled output (I_Lim).
- S2 unmoved with the block holding 1/2: the title's frame reset did not run. larp raises `g_frame_reset_request` (title +0x75DE420, build 1.0.2.1) on the render thread at its frame begin and detours the reset's size callback (+0x26192A0); porting that is the next step (U_Lim -> I_Lim).
- S3 picks a wrong depth: add the presented-size filter's second rule (exclude depth sizes equal to the output when a smaller same-aspect one is bound in every window).

Sources: code graph not used (symbols located by grep in the worktree; the graph snapshot predates LIVE-RES-1's stages); kit not reread (LIVE-RES-1's contract map holds: render size is the title's, scaler SILENT; nothing new touches a title-visible rule); Exa used for the ResizeBuffers holders (results above, untrusted text); reference clone `ref/cnf-20261205` (larp `hooks.rs`, `dlss.rs`, `settings.rs`) read.
