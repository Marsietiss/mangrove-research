# GJ-CONTROLS-PORT-1 (Sonnet 5.5; 2026-12-06)

Donor: GrapeJuice429/darner-controls-test v2026.12.04-controls.1 (GPL-3.0-or-later), read as text only, nothing run. Analysis: GRAPEJUICE-PATCHES-1.md. Worktree build-gj-controls, branch max/gj-controls, from integration 705048ca9. No game launched.
Sources used: notes + donor kit read in full; code by Read/Grep in the worktree (graphify-code MCP was still connecting; the files are small and named); Darner e6245bf `prompts.rs` read for sizing. Exa/kit graph: not used (host input mapping and host backing: no console-behaviour question). Contracts: no rule in docs/contracts mentions input -> SILENT (CP/GX/LD/MEM/WT/DS/TX searched for gameinput / gamepad / keyboard: no hit). Part 2: MEM (below).

## Commits
- 7fe16f967 part 1 controls (controls.rs, controls/menu.rs, gameinput.rs tests + comment, README, CREDITS). Mergeable alone.
- 557572758 part 2 `VICTORY_NATIVE_POOL_FILES` (xmem.rs, apps/victory/src/run.rs, CREDITS). Default off. File-disjoint from part 1 except CREDITS (non-abutting hunks).
- check.py (base 705048ca9, groups smoke + menu): `smoke 372/0; menu 181/0; NO NEW FAILURES`, log check-logs\20261206-083621-build-gj-controls.log. Not run: other groups (nothing else touched: victory-gpu unchanged).
- Exe: builds\gj-controls-557572758\victory-gj-controls-557572758.exe sha256 4347ffad...369d (head = part 1 + part 2 off), MANIFEST beside it.

## Part 1: what the README table promises, row by row
| row | state | evidence |
|---|---|---|
| W/A/S/D move | already there | test (existing `wasd_moves_the_left_stick...`) |
| I/J/K/L look on foot | NEW default | test `i_j_k_l_turn_the_right_stick...` (exact PadState each key, both layouts, must-fail control with the keys unbound) |
| I/J/K/L look in a vehicle | NEW default | same test |
| mouse looks | already there | tests (existing `mouse_counts_become_a_rate...`; native 1:1 path by reading only: needs a game) |
| vehicle W/S = pedals | already there | existing tests |
| U/O pitch bike/boat, vehicle only | NEW default | test `u_and_o_pitch...` (on foot nothing; vehicle left_y only; unbound control) |
| W+U no cross-talk | NEW | test `pedals_steering_pitch_and_look_do_not_leak...` (RT+left_y; S+O; W+O; S+U; W+D+I+U; look keys never touch pedals or left stick; on-foot and unbound controls) |
| user's own [controls] binding wins | verified | test `a_users_own_binding...` (I->A, L unbound, U->RB, O two outputs; K/J keep defaults; defaults control) |
| rebind in menu takes effect in play | verified | tests in menu.rs: live rebind of RightUp I->H changes the pad at once and the page row; saved file reloads equal; Reset restores via Settings::default (by reading) |
| F-menu rows follow the keys | verified | `rows()` extracted from `bindings`; test lists I/J/K/L on both pages, U/O on the vehicle page only |
| one-snapshot resolution of keys | by reading | one `held` list per poll under the Hub state lock feeds `Controls::feed` and the keyboard device; menu rebinds run under the same lock via `edit_controls` |
| `[controls] enabled = false` | verified | hub test: old stand-in pad I/J/K/L on the right stick, U/O nothing, W left stick; (existing test covers L/W/C). No vehicle layout there by design |
| pointer release/return, menu key, Alt+Tab | by reading + existing tests | `menu_gate::Gate::step` tests (`alt_tab_while_interactive...`, `focus_lost...`, `the_close_hands_the_cursor_back...`). Real cursor behaviour needs a game |
| prompts / key glyphs follow bound keys | NOT PRESENT, I_Lim | our tree has no prompt or glyph system at all (grep crates/apps: none; `Controls::last_used` is dead code "for prompts, once they can change"). Darner's is a 1,127-line renderer with title hook offsets (`darner_game::prompts`). The donor hunk only adds right-stick keys to a list that does not exist here. Not built: not a README-table row and beyond a defaults task. Title prompts stay pad glyphs. |

Deliberate difference kept (as the note said): keys and mouse look are summed and clamped (`Controls::kbm`); the donor lets a held key win. Test `the_look_keys_and_the_mouse_add_up_and_are_clamped` pins ours (mouse half-left + L = 0.5; to the full = 1.0). Second difference, existing behaviour: left-stick keys are circle-clamped, so A/D steering with U/O pitch gives 0.707 each, not (1,1) as the donor's raw keys; a real pad cannot do (1,1) either. Not changed.
Not taken: the donor's other alternates (`C` RT, `Z` LT, `G` LS, `H` RS, `E`, `X`): ours has C=RS, G=ToggleVehicle, E=DpadRight/LS; taking them would change what users have.
README had no keyboard table (victory.example.toml pointed to a README "Input" section that did not exist): added "Keyboard and mouse". Cursor row says what the code does (F9 and the title-menu freeing only with native aiming; Esc otherwise).

## Part 2: sparse-file pool sections (I_Lim: substrate small, no stop needed)
Our substrate was smaller than the note feared: one constructor `make_physical_section`; the no-per-view-commit bypass already exists (`arch1_committed`, used for Wine). ~200 lines non-test, ~130 test. Gate (`pool_gate`): switch off -> Off (no line, no folder); Wine / GPU import on (`arch1_section_enabled()` or `VICTORY_ARCH1_SECTION` set; the only production GPU import of title sections is arch1_section.rs From::Part) / commit headroom unknown or >= `VICTORY_NATIVE_POOL_COMMIT_GIB` (40) / disk unknown or < 16 GiB -> Refused(reason), one log line with the numbers. Per request: only a request of >= 16 MiB (whole request, not each `VICTORY_SECTION_MB` piece). A file or mapping failure keeps the pagefile section (warn). Folder: `cache/page-files`, made only with the switch on.
Tests: 8 (gate: switch, headroom at/under/above/unknown/other limit, disk at/under/unknown, importable true/false, wine; size rule; switch off makes no file; file section is sparse-file-sized, aliases two views, file gone with the section; unmakeable folder keeps pagefile). Each refusal has a control that says On.
MEM: A4/A12 (64 KiB pages, alignment) and A16 (alias coherence) kept (tested for the alias); A1 as broken as lazy SEC_RESERVE; A8/A17/A25 cache attributes untested; WT/protections on file views and fault latency: unmeasured (U_Lim); LD-A1/zero copy: file sections never imported (gate), what the driver does with a file view is U_Lim.
Still true from the 12-05 note: on our rig the gate would be TRUE by default (free commit 24-35 GiB) so keep the switch off; this is for commit-limited 16-24 GB machines and for one probe. Smallest experiment: shop run with the switch on (log line `VICTORY_NATIVE_POOL_FILES: ...`), count files in cache\page-files, fault latency.

## What the user must try by hand (game, no launch by me)
1. On foot: I/J/K/L turn the view (with and without moving the mouse; together: they add).
2. Get on a bike or boat: W/S pedals, A/D steer, U/O pitch forward/back, I/J/K/L look. Car: U/O should do nothing harmful (left stick y).
3. F8 -> Controls -> On foot / In a vehicle: rows RightUp... show I/K/J/L, LeftUp/LeftDown show U/O in the vehicle page. Rebind one, play, Save, restart: kept.
4. Alt+Tab and the F8 menu: cursor free while away/open, captured on return; F9 (native aiming).
5. Optional: `enabled = false` -> old pad keys.
