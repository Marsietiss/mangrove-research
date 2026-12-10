# ULTRAWIDE-1: no-stretch fullscreen and native 21:9 / 32:9 output

User, 12-07 12:37: "can we make the fullscreen not stretch? ultrawide mode?" Monitor 3440x1440.
Branch `max/ultrawide` from integration `b08c5fede`; commit `ea50115cb`. Queued on the merge train (trial merge with integration `865d64f85`: no conflict).
NO CAPTURE: picture / output-size port, no ms claim. Nothing was seen on screen: no game run by this task.

## What the user sets

| want | set | restart |
|---|---|---|
| 16:9 picture with black bars (works today, no new exe needed) | F4 → Display → Window mode = **borderless** (or exclusive), Full-screen fit = **letterbox** | yes (fit is read at launch) |
| native 21:9 picture (new exe from the train) | `VICTORY_NATIVE_OUTPUT=3440x1440` (my-settings.txt or the profile, CRLF) and Window mode = **borderless** | yes |

Env form of the first row: `VICTORY_DISPLAY_MODE=borderless`, `VICTORY_DISPLAY_FIT=letterbox`.
The user's `victory-settings.txt` (rig, saved 12:31) already has `VICTORY_DISPLAY_FIT=letterbox`, but
`VICTORY_DISPLAY_MODE=windowed`: letterbox only acts in borderless / exclusive (CODE, display.rs `placement`).
Maximising a windowed window still stretches (I_Lim: the window code places the title's window only for the
full-screen modes; resizing a window is left to Windows).

## Switches (all launch; default = old path)

| name | values | default |
|---|---|---|
| `VICTORY_NATIVE_OUTPUT` | `0`, `3440x1440`, `5120x1440` (anything else stops the launch with a message) | `0` |
| `VICTORY_HUD_PLACEMENT` | `centred`, `edges` (only with native output) | `centred` |
| `VICTORY_HUD_SCALE` | `0.5`..`1.5`, minimap size (only with native output) | `1` |

## Scope

| id | status | evidence / what is left |
|---|---|---|
| S1 | done (code + tests; not seen on screen) | Reachable: settings screen rows "Window mode" and "Full-screen fit" (`settings_screen.rs`), any `VICTORY_` line in the launcher's my-settings.txt, env. Found and fixed: the letterbox kept the shape of the title window's client area AFTER the window was shrunk to the work area, which is up to 2.3 % off 16:9, so the picture was a bit wider than 2560. Now a client within 3 % of 16:9 is exactly 16:9: 2560x1440 at x=440 on 3440x1440, borderless and exclusive (`a_shrunk_window_still_letterboxes_to_16_by_9_on_3440x1440`, with the must-fail case). |
| S2 | done (code + tests; picture NOT judged) | Port of Larp `ultrawide_output` (Darner's native output profile, GPL-3.0-or-later): `apps/victory/src/native_output.rs`. Five sites checked, then written, in the prepared image before it is mapped; one wrong byte writes nothing and the 16:9 output runs (said in the log). Series X and Series S pools (64 → 106 MiB and 82 → 106 MiB at 3440x1440; 124 MiB at 5120x1440). Retail exe test: both consoles x both sizes patch, a flipped byte at each site refuses (MEASURED on the file, no launch). Display mode reported to the title = the wide size; the swap chain takes the presented plane's size; the window takes the output's shape (windowed too); Larp's frontend-projection viewport fix ported (`draw_wide.rs`). |
| S3 | done for centred + minimap; the full wide HUD is NOT ported | Default: the title's 16:9 interface plane sits centred over the wide picture at its own shape (`compose.rs`, GPU readback test). `VICTORY_HUD_PLACEMENT=edges` / `VICTORY_HUD_SCALE` move / size the radar group (Larp `hud_layout`; it matches shader hashes and a 994x624 radar surface Larp saw on Series X). Left: Larp's `hud_virtual.rs` (the whole HUD laid out on a wider stage: 66 code references, live resize; experimental in Larp, Series X only) — I_Lim: not ported, a different implementation job, not a hardware limit. |
| S4 | done: the answer is **unknown (U_Lim)** until the eye run | What it is (CODE, Darner `native_1440p.rs`): with output 3440x1440 "the title's upscaler and window stay 2560 wide": a seam at 74.4 % of the width and a ghosted half-head to its right. Darner's profile there keeps the SDR display mode stock and the UI targets 2560x1440. Larp's profile (ported here) also patches the SDR mode, reports the wide mode, sets the temporal scale to 1 and sizes the pool for wide targets. Nothing in the code proves that removes the seam. |

## Launch lines MAX reads (victory.log)

- `ultrawide      native output 3440x1440 (...), Series X pool, minimap centred at scale 1` — patched.
- `ultrawide      VICTORY_NATIVE_OUTPUT refused, nothing patched: ...` — stock 16:9; stop the run.
- `ultrawide      the title presents a 3440x1440 picture plane (...) and a 3840x2160 interface plane` — the proof the title
  renders wide. A 3840x2160 or 2560x1440 picture plane here means the patch did not take.
- `ultrawide      the frontend's legacy 4K projection drawn on its own canvas` — the menu fix fired. Absent while the
  menu looks right: fine; absent with a broken menu: NOT EXERCISED (hashes did not match).

Run line: `set VICTORY_NATIVE_OUTPUT=3440x1440` + `set VICTORY_DISPLAY_MODE=borderless` (the environment wins over the
saved settings file).

## What to look at by eye

1. **Seam (S4):** a gameplay frame (not a menu), on foot, character on screen. Look at column **x=2560** (74.4 % from the
   left) for a vertical line or brightness step, and to its right for a ghost of the character; then pan the camera
   sideways and look again. Screenshot that frame either way.
2. Shape: round wheels stay round; more to the left and right than at 16:9 (not the same view stretched).
3. Menus, loading screens, fades, cutscenes: they live in the centred 16:9 interface plane, so a fade may leave the wide
   picture visible at the sides (GUESS from the composite; Larp does the same).
4. Minimap and HUD inside the middle 2560 columns by default.
5. Reflections / screen effects at the far left and right edges.

## Cost (no measurement)

Series X: the scene goes from 2560x1440 to 3440x1440 (+34 % pixels), the output from 3840x2160 to 3440x1440. With
`VICTORY_SERIES_X_FFX_PATH=1` the DLSS mode's scale applies to the wide output instead (CODE). Series S: the output goes
from 1920x1080 to 3440x1440 (2.4 x), so expect a clearly higher cost there (GUESS). Net frame time: not known.

## Contracts and kit (what the title sees of the output size)

- `docs/contracts` (CP, GX, LD, MEM, WT): SILENT on display size and aspect. GX-A24 (present order): unchanged.
- Kit 10.0.26100.9661 (own words): on Series consoles the reported output aspect is always 16:9, and the mode list serves
  refresh-rate checks. **Reporting a 43:18 or 32:9 mode deviates from that** (the user asked; only behind the switch).
- Two display planes of different sizes are a console feature: the centred composite scales each plane, it does not
  change what the title presents.
- The title image is patched (as for `VICTORY_SERIES_X_FFX_PATH`): contract SILENT; every site verified first.

## Not covered

- `VICTORY_OUTPUT_SIZE` set to another aspect with native output: not handled (the swap chain takes that size).
- A title that resizes its own window later is not intercepted (U_Lim: not seen without a run).
- Frame generation's interface plane uses the centred programs too (CODE); not tried.
- Mouse on the world map: Larp's `mapmouse` feature is not in our tree, so there is nothing to adjust.

## Sources

1. Code graph (graphify-code snapshot): `upscaler_path::prepare` has one caller (`run.rs`), `dxgi::display_size` one
   (`modes`): one place each to change. Lines checked in the worktree.
2. Contracts + kit graph: as above. graphify-notes: QOL-1 row 19 and the earlier display work.
3. Larp (`hooks.rs`, `run.rs`, `draw.rs`, `planes.rs`, `hud_layout.rs`, commits 8e0097f, 9002b0d, 1558f09, 0271a2a),
   foxhound (`native_1440p.rs`, same frontend fix), Darner (`native_1440p.rs`, the seam). Nothing from projectleonida/mandy.
4. Exa: not needed (all questions were answered by code and kit).

## Differences from Larp

- Patches the prepared image file bytes before mapping, not the mapped image.
- A refused patch runs the stock 16:9 output and says so (Larp stops the launch).
- The overlay centring is a shader that keeps the plane's shape, not a narrowed viewport (our composite is one draw).

## Tests

All through `tools\lock` (MEASURED; logs in the session scratchpad, not kept).

| run | what | result | exit |
|---|---|---|---|
| 1 | victory, victory-core, victory-hle, victory-gpu, module filters, `--test-threads=1` | victory 9/9; victory-core 20/20; victory-gpu 64 passed, 1 failed; victory-hle 18 passed, 1 failed | 101 |
| 2a | the failed victory-hle test alone | 1/1 | 0 |
| 2b | victory-gpu `modmenu compose draw_wide` | 190 passed, 1 ignored | 0 |
| 2c | victory-gpu `--features diagnostics compose::` (GPU readback) | 4/4 | 0 |
| 3 | victory `native_output` with the retail exe (`VICTORY_DISPLAY_PROFILE_TEST_IMAGE`), `--nocapture` | 4/4: "2 consoles x 2 sizes patched, 10 wrong-byte cases refused" | 0 |

The two failures of run 1:
- `switches::tests::every_victory_variable_read_is_declared`: names ten undeclared variables (card_steps, heap_twin,
  rtdump, shader cache) and one stale line, none from this branch. QOL-1 recorded the same kind of failure before.
- `window_mode::tests::with_no_switch_the_window_is_made_as_before`: order-dependent (passes alone). It trips on
  "a main window is already recorded", a guard this branch does not change (CODE); the base was not run with this filter.

No `check.py`, no release exe (merge train rules).
