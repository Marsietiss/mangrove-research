# SETTINGS-SCREEN-1: the player settings screen on F4

PRIVATE (no push, no posting). Branch `max/settings-screen` (worktree `build-settings-screen`), based on integration 7d817252e + `max/qol`.
Brief: the user, 12-06 14:25, "f4 key, settings screen"; follow-up 12-06 ~14:5x: "remove redundant options in the mods menu ... the F8 menu, the options menu is supposed to separate those 2".
First agent (acct 6) wrote the code and died on its 5-hour limit; this is the resume (Sonnet 5.5, acct 2): diff read whole, kept, finished.
Sources used: the code graph was not consulted for new symbols (everything lives in files the first agent already mapped and the tests compile against them); worktree reading and the unit tests were the check. Kit and Exa not needed (host-only UI).

## Switch
| name | values | default | when read |
|---|---|---|---|
| `VICTORY_SETTINGS_SCREEN` | `1` = F4 opens the screen; anything else off | off | launch, from the environment ONLY (never from the file: a file cannot switch itself on) |
| `VICTORY_SETTINGS_FILE` | a path | beside the exe: `victory-settings.txt` | launch, only with the screen on |
Both declared with `launch_var!`. Off = no thread, no file read or written, F4 not read, F8 menu unchanged (CODE: `settings_on()` gates every new path; `f4_action` test must-fail case).
Why default off: with it on the F8 menu changes (see "F8 separation"), so "nothing changes when never pressed" would not hold.

## What F4 shows
Same menu machinery as F8 (one window or the in-frame panel, one thread `victory-mod-menu`), another page set and rail: Display, Upscaling, Game graphics, Key prompts, Controls (the menu's own Controls page, reused), Other. F4 again, Esc / Backspace on the first page closes. Alt+F4 is never taken. Keyboard: arrows, Enter, Backspace; Left/Right change a row (in-frame panel); the pad input the F8 panel already takes.
Every row shows its value and `[now]` / `[frame reset]` / `[restart]`; a row whose mechanism is missing is greyed with the reason (Unavailable, never hidden); using it is counted (`refused_unavailable`) and says why.

| section | row id (control port) | what | variable it saves | applies |
|---|---|---|---|---|
| Display | window_mode | windowed / borderless / exclusive-style (QOL-1 live switch `display_mode`); greyed until the title's window exists | VICTORY_DISPLAY_MODE | now |
| | monitor | monitor for full screen; refuses a monitor this PC lacks | VICTORY_DISPLAY_MONITOR | restart |
| | window_size | windowed size | VICTORY_WINDOW_SIZE | restart |
| | fit, bars | full-screen fit, black bars | VICTORY_DISPLAY_FIT, _BARS | restart |
| | vsync | live switch (pacing: SILENT, opt-in, out of measured profiles) | VICTORY_VSYNC | now |
| | alt_enter, dpi_aware, dark_title, ime_english | window behaviour | VICTORY_ALT_ENTER, _DPI_AWARE, _DARK_TITLE, _IME_ENGLISH | restart |
| Upscaling | upscaler | auto / dlss / fsr / title / taa; refuses dlss / fsr when their DLLs are not on disk (reason named) | VICTORY_UPSCALER | restart |
| | dlss_mode | live; greyed when DLSS is not running | VICTORY_DLSS_MODE (auto removes the line) | now |
| | framegen | live; greyed when frame generation is not ready | VICTORY_FRAMEGEN + _FRAMEGEN_X | now |
| | fsr_sharpness | live; greyed when FSR is not running | VICTORY_FSR_SHARPNESS | now |
| | fsr_framegen | AMD frame generation; refused with the missing DLL named | VICTORY_FSR_FRAMEGEN | restart |
| Game graphics | game_settings_access, game_settings_reset | off / read / change; allow frame-reset rows | VICTORY_GAME_SETTINGS, _RESET | restart |
| | preset_default, preset_rt_off, preset_rt_off_wide, preset_lean | the title's presets (Enter lists, Enter applies); greyed with the game-settings gate reason | VICTORY_GAME_SETTINGS_PRESET (replaces saved single pins) | now / frame reset per row |
| | the title's own rows (`gs::table()`, grouped as the F8 page groups them) | one row per setting, stepped with Left/Right | VICTORY_GAME_SETTINGS_SET=`name=value,...` (only tokens a launcher accepts) | per row: now or frame reset |
| Key prompts | key_prompts | off (Xbox pad) / keys / playstation; greyed when the hook has no places for this build (fact noted by `key_prompts::place`) | VICTORY_KEY_PROMPTS | restart |
| Other | frame_cap | live; greyed unless the launch is uncapped; NOT saved (no launch variable of its own; says so) | - | now |
| | saved_info, forget | file path / count; "forget every saved setting" removes the file (Enter twice) | - | restart |

Left to the developer menu (F8) as developer rather than player settings: switches of the registry not above (batch / copy / guard / RT / host tuning, stats plate, free camera, teleport, spawn, weather, dumps, gameplay verbs). Reason: no player has a use for them and several are measured-profile or correctness switches.

## F8 separation (user: "the options menu is supposed to separate those 2")
With `VICTORY_SETTINGS_SCREEN=1`, F8 stops listing what F4 now owns: Presets (category and rows), Frame generation, DLSS mode, Window mode, Frame cap, Game settings. With the screen off, F8 is byte-identical to before. Kept conditional because removing them unconditionally would leave no way to reach them while F4 is opt-in. Decision for the conductor/user: when F4 becomes the default, drop the `settings_on()` condition.

## Saving
`victory-settings.txt` beside the exe (`VICTORY_SETTINGS_FILE` overrides): one `#` header line, then CRLF `VICTORY_NAME=value` lines sorted by name, only letters, digits, `_ . , : = + -` in values, never a leading `=`, never an empty value (an unset choice removes the line). Same rule as the launcher's profile files (`apps/mangrove/src/presets.rs check`), so the file can also be given to a launcher as MANGROVE_SETTINGS_FILE. Whole-file write via temp file + rename. Other lines of an existing file are kept.
Read back at the start (`main`, first statement, before any thread and before logging): every line whose variable the environment does not already have is put into the environment; an environment variable wins, the line is counted shadowed and the row says "the environment wins over a saved value". The start prints one `settings` line to stdout.
Refusals: a value the launcher would skip is refused before writing (`not_saved`), with the reason; saving never silently drops anything.

## Control port (cmd `settings_screen`, JSON lines on the control port, needs VICTORY_CONTROL=1)
`{"cmd":"settings_screen","action":A}` with A:
- `state`: `enabled`, `open`, `section`, `sections`, `rows` (count), `game_settings_mode`, `counters`, `file` (path, present, entries, skipped_lines, start {applied, shadowed_by_environment, skipped_lines, error}).
- `open` / `close` / `toggle` (`page`: display, upscaling, graphics, prompts, controls, other): posts to the menu's window, waits up to `wait_ms` (default 1500) for it to follow, replies `{asked, done, state}`.
- `rows` (optional `page`): every row `{row, index, section, group, kind live|launch|preset|action|info|title, label, value, applies now|frame_reset|restart, available, reason, steps, variable, saved, source, choices}`.
- `set` `{row, value | step:"next"|"back"}`: `{row, ok, said, before, after, applies, counters}`.
- `file`, `forget` (removes the file), `key` `{keys:"up down left right enter esc back tab"}` (sent to the open screen).
With the switch off every action returns an error and counts `off_press`.
Counters: refused_unavailable, refused_value, not_saved, applied_now, saved, saved_shadowed, off_press.

## Conductor's self-test (no eyes)
Launch with `VICTORY_CONTROL=1 VICTORY_SETTINGS_SCREEN=1 VICTORY_SETTINGS_FILE=<run dir>\settings-test.txt`. Then:
1. `state`: `enabled:true`, `file.present:false`. Stdout: one `settings ...: no file yet; applied []` line.
2. `open` page `display`: `done:true`, `state.open:true`, `state.section:"display"`. `close`: `done:true`, `open:false`.
3. `rows`: `count` = 25 fixed rows + the title's rows; every row with `available:false` has a non-null `reason`; `game_settings_mode:"off"` without the game-settings switch -> the graphics presets and title rows are `available:false` with "Off. Launch with VICTORY_GAME_SETTINGS=write ...".
4. `set window_size 1280x720`: `ok:true`, `after:"1280x720 (next start)"`, `applies:"restart"`, `counters.saved` +1; `file` lists `VICTORY_WINDOW_SIZE=1280x720`.
5. `set upscaler fsr` with no AMD DLLs: `ok:false`, `said` names the missing DLL, `counters.refused_value` +1, file unchanged. `set dlss_mode quality` without DLSS: `ok:false`, `refused_unavailable` +1.
6. `set window_mode borderless` (title window up): `ok:true`, `applies:"now"`, saved; frames keep running (read `get_stats`).
7. Restart with the same file and no environment variable of that name: the `settings` start line lists `VICTORY_WINDOW_SIZE` under applied; with the variable set in the environment it is under "left to the environment" and `source` of that row is "environment or launcher".
8. Launch with `VICTORY_SETTINGS_SCREEN` unset: `settings_screen` verb errors "is off", counter `off_press` +1, F8 page lists Presets / Frame generation / DLSS mode / Window mode / Frame cap / Game settings as before.
Positive controls: step 5 (a row that must refuse) and 8 (screen off) are the cases that must fail / do nothing.

## Contract rules (docs/contracts; kit silent: host-only UI)
Display = SILENT (window concept only; the title sees the same CreateWindow size and swap chain). Upscaling = SILENT. Vsync / frame cap = pacing, SILENT, opt-in, out of measured profiles. The title's own rows = SILENT (see GAME-SETTINGS-PORT-1; title-written settings keep their gate and the build check). Key prompts = SILENT (a title UI movie).

## Tests (own modules only; check.py not run)
`tools\lock run --kind test`: `cargo test -p victory-core -p victory-gpu --lib -- settings modmenu`: core 39 passed, gpu 186 passed (1 ignored, pre-existing). Must-fail cases among them: f4_does_nothing_unless_it_is_a_fresh_press_with_the_screen_on, the_verb_refuses_with_the_switch_off_and_counts_the_ask, an_unavailable_row_is_greyed_with_its_reason_and_counted, a_refused_value_is_counted_said_and_not_written, a_value_the_launcher_would_skip_is_refused_and_nothing_is_written, an_environment_variable_beats_the_file, the_file_round_trips_and_has_no_line_a_launcher_would_skip, every_choice_of_the_title_rows_has_a_launcher_safe_spelling_that_reads_back. Logs: `logs\settings-screen-1-test-a.log`, `logs\settings-screen-1-check-b.log`.

## Not verified live (no game was run)
The drawing of the settings pages in the in-frame panel and in the window; that F4 reaches the key timer with the title in front; the control-port open/close round trip (posted message, `wait_ms`); a window-mode change from the screen on a real window; DLSS / FSR rows against real DLLs; the settings start line at boot; with `VICTORY_MOD_MENU` off the thread starts for the screen alone (CODE only: `camera_key`, F5 fly and F8 are skipped then, by design). The look is for the user's eye.
Limits: none declared impossible. I_Lim: persistence of frame cap (no launch variable) and `dlss_mode off` (live-only) are not saved, and say so on the row.
