# LIVE-RES-1: change the resolution in a running game (Opus, 12-06)

Branch `max/live-res` (worktree `W\build-live-res`, from integration 95a2e17f2), four one-commit stages:

| stage | commit | what |
|---|---|---|
| 1 observe | 2929957b0 | `liveres.rs`: one `live resolution:` line when the title's measured sizes or one of our size-keyed resources change; `SITES` table + source test |
| 2 part B | 008545465 | `output_size` live (swap chain size, picture scaled at the present) |
| 3 part A | c7d8b3a9e | `render_resolution` live (the title's own `render_scale`, through its settings manager and frame reset) |
| 4 part C | 54f64c4f3 | F4 rows "Output resolution" / "Render resolution" (Display, group Resolution), greyed with the reason |

Scope: all of A, B, C were built. Nothing excluded. Everything is CODE, NOT RUN in the game.

| id | status | evidence or what is left |
|---|---|---|
| S1 | done | A, commit c7d8b3a9e: `render_resolution` through the title's render_scale + its frame reset; measured line; DLSS history reset. Module tests pass. NOT RUN in game |
| S2 | done | B, commit 008545465: `output_size`, ResizeBuffers at the present + scaled picture. Refused while frame generation is ready (I_Lim, reason shown). Module tests pass. NOT RUN in game |
| S3 | done | C, commit 54f64c4f3 + registry Customs: F4 rows greyed with reason; F8 / port via list_switches / set_switch. Tests pass. NOT RUN in game |
| S4 | blocked (U_Lim) | console mode S/X live: not built; next = whether the title re-reads the mode at its frame reset |
| S5 | blocked (I_Lim) | upscaler choice live: not built; next = load both at launch, route per frame |
| S6 | blocked (I_Lim) | host RT on/off live: not built; next = the route's per-frame switch point (HOST-RT-1) |

Tests (23:41, `cargo test -p victory-gpu --lib -- liveres settings_screen switches::` through tools\lock): 39 passed, 1 failed = `switches::tests::every_victory_variable_read_is_declared`, a known failure of the base (tools/check-groups.json; the names it lists are in card_steps / heap_twin / shader_cache, files this branch does not touch).

## Switches (all live, default = today's path)

| name (F8 / port) | launch var | values | default | live when |
|---|---|---|---|---|
| `output_size` | `VICTORY_OUTPUT_SIZE` | title, window, 1280x720 ... 3840x2160, any WxH 320x200-7680x4320 | title (byte-for-byte the old present: swap chain = presented texture, CopyResource; one atomic load added) | not while DLSS or FSR frame generation is ready (reason given, I_Lim) |
| `render_resolution` | none (start value: `VICTORY_GAME_SETTINGS_SET=render_scale=..`) | the title's render_scale table: 1/1, 1/2, 2/3, 3/4, 4/5, 5/6, 7/8, 9/10, 11/12, 14/15, 29/30 | the title's own value | `VICTORY_GAME_SETTINGS=write` + `VICTORY_GAME_SETTINGS_RESET=1` + build 1.0.2.1 + the title's settings manager seen (else greyed with that gate's reason) |

Default path when no row is touched: behaviour identical; added cost = one atomic load per present (`back_size`, `liveres_ask::tick`) and one per DLSS evaluation (`reset_history`), plus the stage-1 line on size changes only.

## Contract map (kit GDKX 10.0.26100.9661, own words; rule ids from docs/contracts)

Question 1: what does the console promise a title about back-buffer / render-target sizes and display-mode changes, and how does a title change its own render resolution?
Answer (kit, graphics whitepapers on dynamic resolution and on the display hardware): render size is wholly the title's: it draws into its own targets at whatever size it chooses and the console's display hardware scales the presented plane to the screen. The kit gives no API by which the system changes a title's render size; there is no "display mode change while running" event that resizes the title's targets. The title's own settings block is not described by the kit at all.

| step | rule | status |
|---|---|---|
| A: ask the title's `render_scale` through its own settings manager `set` | title settings: SILENT (no rule; not in the kit) | SILENT; opt-in row, sign-off = user 12-06 20:30 / 23:14; nothing stored to title memory directly (the manager's own call) |
| A: the title re-makes its targets at its frame reset | GX: SILENT on host-side sizes; render size is the title's (kit, dynamic-resolution pages) | kept: we only ask; the title decides and draws |
| A: our resources follow (DLSS options per output, FSR contexts, sharpen copies, FG planes) | SILENT (host-only) | follow by construction at the next dispatch / present; counted in the stage-1 line |
| A: DLSS history reset on the first evaluation after the scene moved | SILENT (host-only upscaler) | host-only |
| B: ResizeBuffers at the present (existing frame boundary: settle, Streamline / FSR FG told) | GX-A24 (one present per token, in order) | kept: no present added or dropped; the scale pass is inside the same present |
| B: picture scaled into a swap chain of another size | display scaler: SILENT in the contracts (the console's display planes scale; kit) | SILENT; host-only, the title's sizes untouched |
| C: rows / registry | SILENT (host UI) | — |

## What is built

A. `crates/victory-gpu/src/liveres_ask.rs`. `set` checks the choice against the title's table, refuses with the game-settings gate reason (`game_settings::menu_reason`, incl. the reset gate), else `game_settings::set_choice(render_scale)` (queues to the manager exactly as the menu's game rows and `set_game_setting` do). `liveres::title_upscale` measures the title's upscale colour / output host textures; when they change while an ask waits, `seen()` logs: `live resolution: asked the title render_scale V N s ago; it now draws WxH -> WxH (measured from its upscale textures; before ...); ours made again: <site xN, ...>; DLSS history reset at its next evaluation`. After 10 s unmoved: `live resolution: asked the title render_scale V ... and its scene is still ...: ... (U_Lim ...)`. DLSS: same feature for the same output; mode re-chosen by `auto` (or a pinned `dlss_mode` falls back to the mode whose range holds the scene, existing code). Depth twins, read-backs, history buffers and RT resolve targets keyed to a title resource follow the title's re-creation by construction (stage 1 header); none of ours is keyed by scene size alone outside `SITES` (source test enforces the table).
B. `liveres.rs` part B + `host.rs` present path (stage 2 commit message has the detail).
C. F4 rows in `settings_screen.rs`; F8 / control port via the registry Customs `OUTPUT_SIZE`, `RENDER_RESOLUTION` (`host/modmenu/wired.rs`; the index picks them up, after the golden ones, by name).

Tests (module, with must-fail cases): `liveres::tests` (unlisted maker caught, silent site caught, output choice taken / refused value changes nothing / failed scale returns to title), `liveres_ask::tests` (choices = title table and reset-class, refused choice names `VICTORY_GAME_SETTINGS=write` and asks nothing, lines, history reset once), `settings_screen::tests::an_unavailable_row_is_greyed_with_its_reason_and_counted` (render row greyed + step refused with the same reason; output row open). Results: see the WORKBOARD line.

## NOT RUN: the conductor's self-test before the user tries it

Launch with `VICTORY_GAME_SETTINGS=write VICTORY_GAME_SETTINGS_RESET=1` (and the usual DLSS profile), F4 on (`VICTORY_SETTINGS_SCREEN=1`).
1. At start: one `live resolution: title draws A -> B ... presents P; ours: swap chain ..., DLSS output ...` line (stage 1). No `output_size` / `render_resolution` lines.
2. B: control port `set_switch output_size 2560x1440` (or F4 Display > Output resolution). Expect `mod menu: switch changed ... the swap chain follows at the next present`, then a `live resolution:` line with `kind=SwapChain old=1920x1080 new=2560x1440`; the window shows the full picture scaled. `set_switch output_size title` returns. With frame generation ready the row is greyed and the port answers the I_Lim reason. Watch for `output_size: the picture could not be scaled` (= went back to title, said).
3. A: `set_switch render_resolution 1/2` (or F4 Display > Render resolution). Expect `live resolution: the title's render_scale given to its settings manager`, then within ~10 s either the resolved line (`it now draws ...`, the measured scene smaller) or the U_Lim unmoved line. Picture: softer, no corruption, no hang over the title's frame reset; DLSS still running (`DLSS:` lines, no error). Then `1/1` back.
4. F4 without the game-settings switches: Render resolution greyed `Unavailable — Read only. Launch with VICTORY_GAME_SETTINGS=write ...`.

## Still open (status, label, smallest next step)

- Output size with frame generation ready: refused with the reason. I_Lim: FG tags the title's picture at the swap chain size; next step = give Streamline / FSR FG the scaled composite as the tagged buffers (or scale after FG).
- Whether the title actually re-draws at the new scale while DLSS upscales (its scene may follow the upscaler's size): U_Lim; the unmoved line answers it in the first run.
- A render size outside every DLSS mode's range: `auto` errors as before for any scene (existing handling, NOT RUN for this path); U_Lim.
- Console mode S/X live: NOT BUILT, U_Lim (title picks sizes from the mode at start; would need the title's own mode re-init). Next: find whether the title re-reads the console mode at its frame reset.
- Upscaler choice live (dlss / fsr / title / taa): NOT BUILT, I_Lim (each is chosen and loaded at launch; FSR / DLSS contexts made once). Next: load both at launch and route per frame.
- Host RT on/off live: NOT BUILT, I_Lim (RT route chosen at launch in the CNF path). Next: check the route's per-frame switch point in HOST-RT-1.
- `render_resolution` saved for the next start: not saved by the row (the title's own settings keep it); start value via `VICTORY_GAME_SETTINGS_SET`.

Sources used: code graph not needed beyond grep of the worktree (the symbols were in files the stages already touched; graph snapshot predates stages 1-2); kit graph (graphify-kit, dynamic-resolution / display-hardware pages); Exa not used (no driver-behaviour question left open that the kit and code did not answer; ResizeBuffers path is the existing one). Reference clones (cnf, grapejuice-controls) not read in this session: time spent on the build.
