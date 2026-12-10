# LIVE-RES-2: console mode, upscaler and host RT changed in a running game (Opus 5.5, 12-07)

Branch `max/live-res2` (worktree `W\build-live-res2`, from integration 58b471e64 + the max/menu-test-fix commit cherry-picked so the modmenu test is right on this branch). No game launched. Everything below is CODE + module tests, NOT RUN in the game.
Labels: CODE, MEASURED, GUESS, NOT RUN. Limits: I_Lim / U_Lim / H_Lim (no H_Lim claimed anywhere).

Commits: 82090fc56 S1, 4bedd93ed S2, c036d471d S3, 1952cc912 S4 (on e4156182e = the menu-test fix, on 58b471e64).

Tests (00:2x, through tools\lock): `cargo test -p victory-gpu --lib -- console:: streamline:: rtlive settings_screen modmenu:: switches:: liveres`: 319 passed, 1 failed = `switches::tests::every_victory_variable_read_is_declared`, the known base failure (tools/check-groups.json; the names it lists are card_steps / heap_twin / xlate_fast ones, none of this branch); `-p victory-shader -- walks_tests`: 1 passed; `-p victory-hle -- xsystem fidelityfx xmem`: 62 passed.

## Scope table (user's items, verbatim ids; none excluded or narrowed)

| id | status | evidence or what is left |
|---|---|---|
| [S1] console mode S / X live | done (built), with one U_Lim part | `console_mode` (registry Custom + F4 Display > Console). What the title is TOLD changes at once (registry `ConsoleMode` value, analytics form, our DLAA rule); what was laid out at start stays on the start console BY DESIGN (memory budget: MEM; texture address equation: TX-A1), named in the log and the row. U_Lim: whether the title asks its device type again after start is unknown; every answer is counted, the first after a change is logged, and after 20 s with none the line says the title kept its start choice. If it never re-asks, the visible effect is nil; the restart-free route would then be the title's own renderer re-init (not built, not known to exist). Tests: `console::tests` (3, one must-fail source test). NOT RUN |
| [S2] upscaler live | done (built) | `VICTORY_UPSCALER_LIVE=1` loads DLSS and FSR at launch; `upscaler` = dlss / fsr / title taken at the title's next upscale dispatch with every history restarted (DLSS new viewport, FSR reset flag, title's own reset flag on its description for one call). Frame generation follows every route (not refused). `taa` refused with reason (I_Lim: renderer patched at image load). Tests: `streamline::route::tests` (4). NOT RUN |
| [S3] host RT on / off live | done (built) | `VICTORY_RT_LIVE=1` (+ RT_SITES=host, HOST_RT=shadow, BVH_BUILDER=1): `host_rt` = host / console, latched once a frame; listed trace programs get a walks-form twin pipeline (plain cache key); console taken only when every twin is made; both structure sets always kept (I_Lim: a set let go of cannot be rebuilt without the title). Ambient hold-off follows the latched route. Tests: `rtlive::tests` (3), `sites::walks_tests` (1). NOT RUN |
| [S4] rows in F4 and F8, greyed with reason | done (built) | F4: `console_mode` (Display/Console), `upscaler_now` (Upscaling/Upscaler), `host_rt` (Graphics/Ray tracing); F8 / port: registry Customs `console_mode`, `upscaler`, `host_rt` (index by build script). Greyed rows carry the refusal text; port `set_switch` returns the same text. Test: `settings_screen::tests::an_unavailable_row_is_greyed_with_its_reason_and_counted` (extended). NOT RUN |

## Switches

| registry name (F8 / port) | F4 row | launch var | values | default | live when (else greyed with) |
|---|---|---|---|---|---|
| `console_mode` | Display > Console > Console mode | none (start = launcher argument x / s) | x, s | the start console | always |
| `upscaler` | Upscaling > Upscaler > Upscaler now | `VICTORY_UPSCALER_LIVE` (0 / 1, default 0) | dlss, fsr, title | the launch's route (`VICTORY_UPSCALER`, unset: `VICTORY_DLSS`) | `VICTORY_UPSCALER_LIVE=1`, not a `taa` launch, at least one runtime up; a route whose runtime did not come up is refused by name |
| `host_rt` | Graphics > Ray tracing > Host ray tracing | `VICTORY_RT_LIVE` (0 / 1, default 0) | host, console | host (the launch form) | `VICTORY_RT_LIVE=1` with `VICTORY_RT_SITES=host`, `VICTORY_HOST_RT=shadow`, `VICTORY_BVH_BUILDER=1` (each missing one named) |

Default path (nothing set, no row touched): byte-identical behaviour. Added cost: S1 one relaxed load per device-type answer + one per present; S2 one relaxed load per upscale dispatch; S3 one OnceLock read per draw / dispatch lookup + one per frame.

## Contract map (kit GDKX 10.0.26100.9661, own words; rule ids from docs/contracts)

Q1 (S1): what may a title assume about the console type staying fixed? The kit's device-type query returns the console MODE (a dev kit can pose as another model); the console-mode note says a mode change takes a restart. So on hardware the mode never changes under a running title: a title may latch it. Nothing in docs/contracts names the device type.

| step | rule | status |
|---|---|---|
| S1 tell the title another mode on its next question | SILENT (no contract rule on the device type; kit: mode fixed for a run) | SILENT, outside what hardware ever does; opt-in row, sign-off = user 12-06 20:30 / 23:14; counted (answers, first after change, U_Lim line) |
| S1 memory budget stays the start console's | MEM (budget rules: a title holding more than a smaller new limit) | kept: `start()` feeds XMem / DXGI |
| S1 texture address equation stays the start console's | TX-A1 (block size and layout differ by model) | kept: `start()` feeds `resource::title_texture`; must-fail source test |
| S2 route change at the upscale dispatch | SILENT (host-only upscaler) | host-only; GX-A24 kept (no present added or dropped) |
| S2 title's own reset flag set for one call | SILENT (title's FidelityFX call argument, put back after) | host-side argument of a call we interpose; counted in the log |
| S3 program form chosen per frame | SILENT (no RT contract file; HOST-RT-1 sec. 1) | sign-off HOST-RT-1 sec. 7a: console route kept as reference (it is the `console` value); C1 no obsolete representation read: both sets kept current, each read only by its own form |

## What is built (CODE)

S1 `crates/victory-gpu/src/console.rs`: `start()` (latched) vs `current()` (told); `set_live`, `answered`, `tick` (from `liveres::title_presents`); `CONSOLE_MODE` Custom. Readers moved to `start()`: `dxgi.rs` adapter memory, `xmem.rs` working-set / transfer, `resource.rs` render pipe config. `xsystem.rs` counts both answers.
S2 `crates/victory-gpu/src/streamline/route.rs` (route, refusals, `at_dispatch`, `UPSCALER` Custom); `streamline.rs`: `Asked.live/start_route` (both runtimes asked), `init` calls `route::begin`, `upscale` routes FSR / DLSS / title by the route, FSR reset on entry; `victory-hle/.../fidelityfx.rs`: title reset flag for one call on entry.
S3 `crates/victory-gpu/src/rtlive.rs`; `victory-shader/.../sites.rs` `with_walks` (thread-local; `active()` false and plain cache key inside); `shader_cache::host_shader_walks`; `pipeline.rs` `Shader::walks` twin, `Pipeline.walks`, `host_pipeline_routed`, container kept under MEM_TRIM for listed programs; `make::settled`; `draw.rs` draw / dispatch / indirect lookups routed; `frame.rs` tick; `ambient.rs` hold-off follows the route.
S4 `settings_screen.rs` three rows + gates; `modmenu.rs` test exclusion for the three Customs; tests extended.

## Costs at launch

- S2 on: Streamline (DLSS) and FidelityFX runtime both loaded; DLSS frame generation made ready (off) where it can be, as `VICTORY_DLSS=1` alone does. Side effect to know: frame generation READY makes LIVE-RES-1's `output_size` refuse (its I_Lim). Nothing is made on the card for an unused route until its first dispatch. Memory and start time: NOT MEASURED (expected: the two DLL sets' footprint, as a DLSS launch plus an FSR launch).
- S3 on: two structure builds per title build (the shadow arm's cost, HOST-RT-2), walks twins translated and made (one more pipeline per listed program, ~7 programs + reflection tracers), containers of listed programs kept under MEM_TRIM.

## NOT RUN: the conductor's self-test (log lines that answer each item)

S1 (any launch): at start `console mode: the title's first device-type question answered` (positive control; if absent the observer is blind). `set_switch console_mode s` -> `console mode: the title is told Xbox Series S from its next device-type question; ...`. Then within 20 s either `console mode: the title asked its device type after the change` (then watch the `live resolution:` lines for its sizes) or the WARN `... has not asked its device type in 20 s ... (U_Lim ...)`. Game must stay up (memory and textures unchanged). `set_switch console_mode x` back.
S2 (`VICTORY_UPSCALER_LIVE=1`, VICTORY_DLSS=1, FSR DLLs present): start line `upscaler (VICTORY_UPSCALER_LIVE=1): ... start=dlss dlss_ready=true fsr_ready=true`. `set_switch upscaler fsr` -> `upscaler: chosen` then `upscaler: the choice taken at this upscale dispatch: fsr ...` and `FSR upscaling: its context was made`. `title` -> `FidelityFX: the title's own upscaling serves again ... history restarted`. `dlss` -> `DLSS:` lines resume (new viewport). Picture: no smear burst longer than a few frames after each change. With frame generation on, FG lines continue across changes.
S3 (`VICTORY_RT_LIVE=1 VICTORY_RT_SITES=host VICTORY_HOST_RT=shadow VICTORY_BVH_BUILDER=1`): start `host_rt (VICTORY_RT_LIVE=1): both structure sets kept ...`; `host_rt: a walks twin queued ...` lines as RT pipelines are first used. `set_switch host_rt console` -> possibly `still the host route until every walks twin is made`, then `host_rt: route taken at this frame boundary: ... walks (console structures) form`. Picture: RT reflections / probes as the console route draws them; `host_rt host` back. Watch `host_form_draws` lines (pipelines seen after the change). Without the four switches: the row is greyed naming the missing ones.
S4: F4 shows the three rows; without the launch switches `Upscaler now` and `Host ray tracing` read `Unavailable · <reason>`; F8 Advanced lists `console_mode`, `upscaler`, `host_rt`.

## Still open (label, smallest next step)

- S1: whether the title re-reads the mode after start: U_Lim; the first run's 20 s line answers it. If it does not, a live effect needs the title's own renderer re-initialisation (unknown whether one exists; next = look in the title's settings reset path for a device-type re-query).
- S2: `taa` live: I_Lim (renderer patched at image load; next = keep both renderer paths and re-choose at the title's frame reset). Launch-cost numbers NOT MEASURED.
- S3: dropping the unused structure set to save its cost: I_Lim (title builds bottom levels once); twins of pipelines first seen after a change to console run the host form until made (counted, not dropped).

## Sources

Code graph (graphify-code: upscaler / FidelityFX nodes) then grep in the worktree; kit (graphify-kit + the device-type and console-mode pages: mode fixed per run, restart to change) and docs/contracts (TX-A1, MEM); Exa not used (no driver / Streamline question left open: route changes reuse the existing DLSS viewport-renewal and FSR context paths). Reference clones (read only): CNF readies DLSS and FSR together and takes the upscaler choice at the title's frame reset hook (same idea as S2; nothing copied); its console mode is set once at start; no live RT toggle found. grapejuice-controls: nothing on these three.
