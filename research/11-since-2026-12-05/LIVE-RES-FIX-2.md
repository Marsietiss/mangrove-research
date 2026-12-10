# LIVE-RES-FIX-2: render_resolution must really move the title's scene (Opus, 12-07)

Branch `max/live-res-fix2` (worktree `W\build-live-res-fix2`, from integration 696c7a68b). Brief: `notes\process\LIVE-RES-FIX-2-BRIEF.md`.
CODE + module tests only. NOT RUN in the game (agents never launch).

## Scope table

| id | status | evidence or what is left |
|---|---|---|
| S1 | open: built, NOT RUN | reset drive + title-global observer + scene hint built (below). Left: the conductor's run must show `game settings  render reset drive: done; ... taken: scale mode 1 -> render WxH ...` and `live resolution: asked the title render_scale 1/2 ... it now draws <smaller> -> ...`, then `1/1` back the same way |
| S2 | open: no new resource code, NOT RUN | our size-keyed resources follow by themselves (LIVE-RES-1 `liveres::SITES`; DLSS history reset on the resolved line, unchanged). Left: the same run with no hang / corruption over the reset(s); DLSS takes no frame on Series X (LIVE-RES-FIX-1), so its history reset is NOT EXERCISED there |

No item excluded; none recommended for exclusion.

## Which U_Lim branch: (b) is supported; the reset RAN (evidence class: MEASURED indirect + CODE)

CODE (title image build 1.0.2.1, disassembled with objdump from the local decrypted copy; addresses = title+rva):
- manager vtable base: slot +0x40 is a jump to `set` (0x2244BF0), confirming the base. `set` calls the restart compare (0x22448C0), which compares sub-block +0x144 = block +0x594 = `render_scale`: it IS a restart field. Restart path: flag manager+0x248B = 1, copy to manager+0x1638, then the frame-reset object's (global 0x75DE450) vtable +0x98 = 0x2473670 = `mov byte [0x75DE420], 1`: the title raises its own reset request. **Branch (a) "the reset is never asked" is false.**
- reset run (vtable +0x80 = 0x2473560): with the byte at 1 it calls every registered callback in order. Registration (0x21B7A53 onward): first 0x2247760 -> manager vtable +0xA8 = 0x22429D0 = commit of the kept block through apply (0x1D70C40); second 0x26192A0 = the size callback (larp's `frame_reset_cb_output_render_size`).
- apply always calls 0x22434A0, which does `set_scale_mode(block+0x594)` (0x5EB77A0 writes global 0x85642B4).
- size callback -> 0x1DE4030: output from block 0x654/0x658 (globals 0x8FDC560 / 0x91AC9FC); ratio(global 0x85642B4) from the tables at 0x655BC78 / 0x655BCB4 (mode 1..10 = 1/2 2/3 3/4 4/5 5/6 7/8 9/10 11/12 14/15 29/30, 0 = 1/1); render = output*num/den (idiv) into 0x99FECF8 / 0x99FECFC (66 / 136 readers).
MEASURED (run 20261207-002324): 2.0 s after the ask the reflection target of hash 06bb6e728c7c99bf was made again (a new resource, same 1280x720); that second shows 3.2 frames/s and 310 MB kept for targets; the block held 1/2 at 10 s. So a reset ran and committed. The scene line stayed 2560x1440.
Open (U_Lim) between: (b1) the measured scene is wrong (the depth observer flapped 3840x2160 / 2560x1440 at 1/1 already); (b2) the title's scene is drawn at a size other than the render-size global; (b3) the sizes were read before the mode reached the global (the drive below handles it). The run's lines settle which.

## What is built

| file | change |
|---|---|
| `victory-core/src/game_settings/frame_reset.rs` (new) | places/addresses above; `ratio`, `render_for`; `Drive::step` (done / raise / wait / give up); `arm`, `frame_begins`, `reset_ran`, `publish_render`/`render_seen`, `report()`; launch var `VICTORY_RENDER_RESET_DRIVE` (default 1, 0 = observe only) |
| `victory-hle/src/game_settings.rs` | with GAME_SETTINGS=write + _RESET=1 + build check: entry hook on the size callback (prologue compared) counts resets; `redirect_call` at the render thread's only call of `frame_post_frame_token` (title+0x2484313 -> 0x24844D0) publishes the render size global every frame and, while armed, steps the drive and writes 1 to the request byte on a raise (larp's `render_frame_begins`, credited, re-implemented); `give()` arms the drive when the manager took a render_scale change (menu row, port, F4 alike) |
| `victory-gpu/src/liveres.rs` | scene pick prefers the depth size equal to the title's render size global when bound this window; the line names the rule, the last window's top three depth sizes and the global |
| `victory-gpu/src/liveres_ask.rs` | resolved / unmoved lines carry the drive's word; unmoved line names the branch from the title's globals; `ask_scene_fraction(f)` for DLSS-X-1 |

Drive rules (each tested, must-fail named): done when global mode = asked and render = output x ratio and no block kept; wait while a request is up; raise when the block is kept and nobody asked, or when committed with sizes behind; never again until a reset ran after our raise (must fail: no raise per frame); at most 3; give up named when the global holds another mode after a reset.

## For DLSS-X-1 (one function)
`crate::liveres_ask::ask_scene_fraction(fraction: f64) -> Result<&'static str, String>`: asks the title for the `render_scale` choice nearest `fraction` of its output (ties to larger; 0.58 -> 1/2) through the row's route (manager set, then the reset drive until the title's render size global = output x ratio). Ok = the choice; the move is said by the `live resolution: asked ...` line and `render reset drive: done`. Err = the gate's reason, nothing asked. Exact ratio: `victory_core::game_settings::frame_reset::ratio`.

## Switches
No new row. New launch var `VICTORY_RENDER_RESET_DRIVE` (default 1; only acts under the two existing opt-in launch switches GAME_SETTINGS=write and GAME_SETTINGS_RESET=1; 0 = hooks observe, no byte written). Default path (those switches off): byte-identical (no hook placed, observer hint None).

## Contracts
SILENT (title settings; kit 10.0.26100.9661 has no title settings block; render size is the title's per the kit's dynamic-resolution pages: we ask, the title decides). Title memory written: one byte, the title's own reset request, to the value its own `set` writes, on the thread its reset is tested on. Sign-off: the user's 12-06 20:30 / 23:14 request.

## Tests
`cargo test -p victory-core -p victory-hle -p victory-gpu --lib -- game_settings liveres frame_reset` through tools\lock (owner LIVE-RES-FIX-2), log `W\logs\live-res-fix2-test.log`. Result 00:42: victory-core 35 passed 0 failed, victory-gpu 19 passed 0 failed, victory-hle 2 passed 0 failed (exit 0).

## NOT RUN: what the conductor's self-test must show
Arm: Series X, `VICTORY_GAME_SETTINGS=write`, `VICTORY_GAME_SETTINGS_RESET=1` (drive on by default). Log filter incl. `victory_gpu::liveres=info,victory_gpu::liveres_ask=info`.
1. Boot: `game settings  render reset drive: resets counted at title+0x26192a0, frame begins at title+0x2484313; ... driven until the title's sizes hold it (VICTORY_RENDER_RESET_DRIVE=1)`. A `NOT placed` line = stop, report it.
2. In the world: `live resolution: title draws WxH (measured: the depth target of the title's render size when bound ...; depth sizes bound last window: ...; the title's render size global WxH)`.
3. `set_switch render_resolution 1/2` -> `game settings  the title's frame reset runs (reset N ...)`; then either `render reset drive: done; ... taken: scale mode 1 -> render ...` (after 0..3 raises) and `live resolution: asked the title render_scale 1/2 ... it now draws <half> -> ...`; or the unmoved line naming the branch (b2: render global moved, scene did not; give-up reason). Then `1/1` the same way. Answer is in within ~10 s; stop the run then.
4. S2: no hang across the reset(s), picture whole after it.

## Next if the run says no
- b2 (render global = asked, depth sizes listed show no such target): the title's own temporal path draws at another size; find the reader of 0x99FECF8 used by the scene passes (66 readers) or the 0x1492D7924 path (I_Lim).
- drive `NOT placed`: bytes differ; recheck the build hash.

Sources: code graph not used (the title's code is not in it; our symbols located by grep in the worktree); kit: no new title-visible rule (LIVE-RES-1 contract map holds); Exa not used (no driver / D3D question; the answer was in the title image); reference larp `ref/cnf-20261205` (`larp-gpu/src/dlss.rs`, `apps/larp/src/hooks.rs`, `larp-game/src/hooks.rs`) read only.
