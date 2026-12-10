# GAME-SETTINGS-PORT-1: the title's own graphics settings (read / write), 2026-12-06

Sonnet 5.5, acct 2. Branch `max/game-settings` (worktree `build-game-settings`, based on `integration` e01d8a089). No game launched. HANDED BACK 12-06 13:3x: commit b0a71c69e on max/game-settings, queued on the merge train (switch `VICTORY_GAME_SETTINGS=0|read|write`, default 0).
Labels: MEASURED / CODE / DISK (bytes read from the on-disk exe, no launch) / GUESS / NOT RUN.
Sources used: notes graph and code graph were not queried (MCP servers still connecting when I started; the answer came from the file tree: `ref\cnf-20261205`, `ref\darner*`, our crates, our run logs). Kit: not used (host-only tooling; the title's settings block is not a kit object). Exa: not used (nothing a local clone lacked; no network fetch).

## 1. What was there, what was missing

**The table is not from the Darner tree.** `ref\darner` (e6245bf) and `ref\darner-tyr0nsur` (e3dc83a) hold nothing about a settings block (`GameSetting`, `Storage`, `Takes`, `settings_block`, 1.0.2.1: no hits). The data IS in the community fork `ref\cnf-20261205` (gamingwithhomie/larp, GPL-3.0-or-later, HEAD f209756): `crates/larp-game/src/settings.rs` (offsets, kinds, when, choices; block 0x6F8 bytes), `crates/larp-game/src/hooks.rs:1616` (the hook places for build b99f876b) and `apps/larp/src/hooks.rs:1759-1911` + `crates/larp-hle/src/settings.rs` (the method).
Row-by-row comparison (script run today): the pasted table has 76 rows; 74 offsets are also in larp's file; **0 differences** in offset, storage kind, now/reset timing or choice list. The 2 pasted rows my script did not pair are `temporal_aa` 0x4CC and `motion_blur` 0x56C (they ARE in larp, the script's regex missed upper-case hex). larp has 13 fields the pasted table leaves out: 0x49c desired_fps, 0x4a8 global illumination, 0x4ac preset, 0x4c4 reflections, 0x4d4 texture quality, 0x4f8 BVH quality, 0x588-0x591 ray-traced shadows, 0x5b4 sharpen, 0x660/0x664 (video: frame cap, sync). We port only what was pasted.
The pasted helper shapes (`setting/quality/whole/switch/float`, `named`, `Group`, `Storage`, `Takes`, `Choice::whole/float`, GAMMA / LEVELS / SCALES) are NOT in any local clone in that shape (larp uses `Setting`, `Kind`, `When`, `c(..)`): written by us (`crates/victory-core/src/game_settings/table.rs`), the pasted table is verbatim below them.

| the table needs | present locally? | what we did |
|---|---|---|
| helper constructors, Group/Storage/Takes/Choice, GAMMA / LEVELS / SCALES / QUALITY / SWITCH | no (larp's are differently shaped) | written by us, const fns, to the pasted shape |
| the block's base address | larp: the manager is rcx of `frame_settings_mgr_needs_update` (RVA 0x4F6C90), the current block is `manager+0x848`, size 0x6F8; learned at the first call. No fixed address exists | hook the same function (`callhook::hook_entry`, prologue compared first), `victory_hle::game_settings` |
| a title-code hook facility | ours has `victory_loader::callhook` (used by `mousehook`) | reused |
| the apply-on-reset path | larp: change = copy of the current block + new value -> the manager's own `set` (vtable +0x40); `set` itself puts a restart-list field in the restart-pending block and asks for the frame reset. We do not trigger the reset ourselves | same route; reset rows gated (below) |
| the build check | our log prints `build unknown (<blake3>)` (our `KNOWN_BUILDS` is empty) | explicit check against the hash |

## 2. Build check (item 2)

- Our title: run `20261206-124110` (today, exe e01d8a089), `victory.log` line 6: `build unknown (b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93)` (MEASURED: the BLAKE3 of the original exe, printed by `run.rs`). That is exactly larp's `blake3` for "Series X 1.0.2.1" (`larp-game/src/hooks.rs:1210`, `apps/larp/src/hooks.rs:58`) and `RETAIL_BUILD` in our own `renderer_temporal.rs:13`. Our own code comments call the same image 1.0.2.1 (mousehook, camfly, teleport, frame_rate).
- DISK: the first bytes of the on-disk `[game folder]\game_scarlett_master.exe` at the three RVAs the hooks use match larp's table byte for byte: apply 0x1D70C40 `41 57 41 56 41 55 41 54 56 57 55 53`, update 0xCAB420 `56 48 83 EC 20`, needs_update 0x4F6C90 `8B 91 40 08 00 00 B0 01`. (I did not recompute the BLAKE3 of the file: no tool here; the run log's hash is the evidence.)
- What is NOT verified: that the OFFSETS 0x490..0x620 mean what the names say in OUR running title. They come from larp's reading of the title's code; larp itself marks all but ~10 of them "untested". The runtime check is: every value read must be in its row's choice list; a row outside it is shown raw and flagged (`in_list:false`). A first `read` run answers this (see section 6).
- Address and block checks added at the restart (12-06 13:1x), so a write is never a blind write: (1) the manager pointer the hook is handed must be non-null, 8-aligned, user-mode, and committed readable memory over `READ_SPAN` (0x248C bytes, `VirtualQuery`); in `write` mode its vtable and the `set` slot's target must also lie inside the title image (`SizeOfImage` from the PE header); a refusal is counted (`bad_address`), the reason kept (`list_game_settings.bad_address`), the manager is not recorded, nothing is read or written. (2) The block read from the title must fit the table (`block_verified`: every row reachable and at most 12 rows outside their choice lists; the 12 is a GUESS, a wrong or shifted block reads garbage far outside the lists); a write is refused (`block_unverified`) otherwise, both in the verb (a fresh snapshot) and again on the title thread's copy before the give. (3) Every refusal is counted by reason: `list_game_settings` -> `refused` {not_write, build, no_manager, unknown_name, not_in_list, needs_reset, block_unverified, bad_address, manager_busy}. A zero there means no refusal happened, not that the gate was off: `mode`, `build`, `manager`, `block_verified` are printed beside it.
- In the code: `game_settings::check_build(hash)` is called by `install` with the original hash; mismatch -> no hook, no read, no write, a log line says every offset is unverified. `plan()` refuses any write unless the check passed (must-fail test `gates_refuse_and_the_open_gate_writes`).

## 3. What was built (all behind `VICTORY_GAME_SETTINGS=0|read|write`, default 0)

| piece | file |
|---|---|
| table + helpers + pasted rows (76) | `crates/victory-core/src/game_settings/table.rs` |
| gates, decode/encode, plan, patch, queue, boot spec | `crates/victory-core/src/game_settings.rs` (+ `tests.rs`, 14 tests) |
| the two entry hooks and the give | `crates/victory-hle/src/game_settings.rs`; call in `apps/victory/src/run.rs` after `mousehook::install` |
| control verbs `list_game_settings`, `set_game_setting`; `hello.game_settings` | `crates/victory-gpu/src/host/modmenu/game_settings.rs`, `control.rs` |
| mod menu: Game > "Game settings ›" page, grouped, rows cycle the value | `window.rs` (`Page::GameSettings`, `Action::GameSetting(i)`), `window/panel.rs` |

Behaviour:
- `0` (default): nothing installed, no row, the verbs answer "off". Byte-identical.
- `read`: hook on `needs_update` only (passes through; learns the manager). Page and `list_game_settings` show each current value from the block via the host's safe copy. Writes refused.
- `write`: rows editable. A change is queued and given on a title thread at the next `needs_update` call, as a copy of the current block with the new value passed to the manager's `set` (never a store into the live block: that would skip the restart list and listeners). Log line per change: `game settings  given to the title's settings manager: <name> <old> -> <new> (now|reset)`. Only values from the row's choice list. If the manager has a pending or restart-pending flag set, the change waits (counted).
- `Takes::Reset` rows ("needs the game's reset"): listed, read-only while running, unless `VICTORY_GAME_SETTINGS_RESET=1` (a second switch, default 0; my addition: the frame reset re-makes the renderer's targets, pools and passes in OUR emulator, NOT RUN). The shown route is the title's own (the manager keeps the field apart and asks for the reset; larp ships it as `When::Reset`).
- `VICTORY_GAME_SETTINGS_SET=name=value,name=value` (write only): hooks the manager's apply (RVA 0x1D70C40, rdx = block) and PINS those fields at every apply (the boot's and the title's own profile load, or the title's saved profile would overwrite a one-time boot value). Reset rows are fine here (nothing exists yet to reset). Refused entries are logged (`VICTORY_GAME_SETTINGS_SET: refused ...`), never dropped silently. A live change of a pinned row moves the pin. This is the scriptable arm route for reset rows.
- Control lines: `{"cmd":"list_game_settings"}` (all, grouped, `outside_list` count), `{"cmd":"list_game_settings","group":"Water"}`, `{"cmd":"list_game_settings","name":"volumetrics"}` (adds the choices), `{"cmd":"set_game_setting","name":"volumetrics","value":"low","wait_ms":2000}` (reply: old, new, `applied`, now). `value` = a choice's text, or its number if no text equals it (render_scale: use the text `"2/3"`).

## 4. Tests (targeted, through the lock; NOT check.py)

Run through `tools\lock.cmd run --kind test --owner GAME-SETTINGS-PORT-1` (no check.py, no exe, no game). All pass on max/game-settings (13:1x, 12-06):

| crate / filter | tests | what |
|---|---|---|
| `victory-core --lib game_settings` | 18 | table layout (+ mutants: duplicate / out-of-block / unaligned / bad default / repeated name), pinned offsets, value round trip, raw-and-flagged outside the list, gates (build / mode / manager / reset), out-of-range refused for every row, patch touches only its field, boot spec lists what it refuses, queue, build check, **`bad_manager_addresses_are_refused`**, **`refusals_are_counted`**, **`block_verification_refuses_what_the_table_does_not_fit`**, **`off_plans_nothing_and_queues_nothing`** |
| `victory-hle --lib game_settings` | 2 | **`real_addresses_are_validated`** on real memory (positive control: committed span + vtable + set slot inside the image; MUST FAIL: null, misaligned, reserved-only, unmapped low memory, span running into an uncommitted page, vtable outside the image, vtable that is not a pointer), `image_size_reads_the_pe_header_or_nothing` |
| `victory-gpu --lib modmenu::game_settings` | 3 | `off_refuses_and_queues_nothing` (switch off: both verbs refuse, nothing queued), `menu_rows_cover_the_table`, `row_json_flags_a_raw_value` |
| `cargo check -p victory` | - | the app crate with the install call (see the board line) |

Must-fail cases, by name: bad address refused (core + hle tests above); out of range refused (`values_outside_the_list_are_refused`, 14 hand cases + every row's own choices accepted and a foreign token refused); switch off touches nothing (`off_plans_nothing_and_queues_nothing`, `off_refuses_and_queues_nothing`); block that does not fit the table refused (`block_verification_...`: garbage, all ones, the right values four bytes off, a block too short, too many rows outside their lists). NOT tested in a process: the hook itself (needs the title); the real vtable call (`set`).

## 5. Why it matters, and the ten levers (GUESS, labelled)

Frame ~30 ms at the helipad against 16.67 (FPS-A1, status BROKEN); card busy ~26 ms (translated compute ~12, translated graphics ~9, ours 3.3, unattributed 1.7; MEASURED, NATIVE-RANK-1) and the card is also fed late (28 ms in `Host::submit`). These switches are the title's own quality levers: lowering one removes work from BOTH the translated programs and the draw count, which no translation work can. They also give MAX scriptable A/B arms with no menu. Ranking is a GUESS from the setting's name and the title's load; none was measured. Each needs ONE arm with the ledgered number as the reference (no baseline run).

Arm = launch settings `VICTORY_GAME_SETTINGS=write` + the `SET` line (works for every row, reset rows included), or, for `now` rows, the control line in a running game (`{"cmd":"set_game_setting","name":..,"value":..}`).

| # | lever (GUESS: why) | takes | arm SET line | control line (now rows) |
|---|---|---|---|---|
| 1 | `object_distance` 0.5: fewer detailed models drawn -> fewer draws (5.2k), CPU submit and card | now | `VICTORY_GAME_SETTINGS_SET=object_distance=0.5` | `{"cmd":"set_game_setting","name":"object_distance","value":"0.5"}` |
| 2 | `volumetrics` low: fog/light-shaft ray march is compute (the 12 ms bucket) | now | `volumetrics=low` | `{"cmd":"set_game_setting","name":"volumetrics","value":"low"}` |
| 3 | `sun_shadows` low (+ `soft_shadows` low): cascade shadow draws are a large part of the 9 ms of draws | RESET | `sun_shadows=low,soft_shadows=low` | needs `VICTORY_GAME_SETTINGS_RESET=1`: `{"cmd":"set_game_setting","name":"sun_shadows","value":"low"}` |
| 4 | `trees` low + `tree_tessellation` off + `grass_distance` 0.5: dense foliage draws and tessellation | now | `trees=low,tree_tessellation=off,grass_distance=0.5` | `{"cmd":"set_game_setting","name":"trees","value":"low"}` |
| 5 | `screen_samples` 1: rays a pixel of the screen-space reflection/shading, compute | now | `screen_samples=1` | `{"cmd":"set_game_setting","name":"screen_samples","value":"1"}` |
| 6 | `lighting` low: the world lighting quality, likely the compute lighting/probe programs | now | `lighting=low` | `{"cmd":"set_game_setting","name":"lighting","value":"low"}` |
| 7 | `particles` low + `particle_shadows` off: particle sim/draw and their shadow pass | now | `particles=low,particle_shadows=off` | `{"cmd":"set_game_setting","name":"particles","value":"low"}` |
| 8 | `water` low + `water_reflection_width` 256 + `water_reflection_height` 128 + `water_screen_reflection` off (`water_simulation` low is RESET); the helipad has little water, so small there (GUESS) | now | `water=low,water_reflection_width=256,water_reflection_height=128,water_screen_reflection=off` | `{"cmd":"set_game_setting","name":"water","value":"low"}` |
| 9 | `texture_upgrades` 1 + `texture_streaming` low: fewer texture refreshes (4.4 ms all-thread CPU in the last census) | now | `texture_upgrades=1,texture_streaming=low` | `{"cmd":"set_game_setting","name":"texture_upgrades","value":"1"}` |
| 10 | `small_cull` 2 + `detailed_vehicles` 1: fewer small objects and detailed vehicles in a street scene | now | `small_cull=2,detailed_vehicles=1` | `{"cmd":"set_game_setting","name":"small_cull","value":"2"}` |

Not in the top ten, and why: `render_scale` (RESET, `render_scale=2/3`): with DLSS on, OUR upscaler sets the scene size (1280x720 in the helipad profile; larp: "while DLSS or FSR upscales its size is used instead"), so the title's own render scale is probably moot there (GUESS; the first read arm shows it: if the log's scene size does not move, it is moot); it is the biggest lever in a DLSS-off arm. `async_compute` off probably costs time (it removes overlap) and `variable_rate` on needs host support (GUESS): both are one-line arms if wanted (`async_compute=off`, `variable_rate=on`). `motion_blur` off and `temporal_aa` are RESET rows with a small pass each.

**Title-visible behaviour.** SILENT in the contracts (the kit does not describe the title's own settings; no rule is kept or broken). These are the title's own quality fields set as its menu sets them (through its manager), so the title's code runs as it would at that setting; but WHICH of the 76 rows the title's real settings menu offers on the console build is NOT verified (no run, and the kit is silent). Larp's own labels: gamma, TAA, motion blur (+limit, scale), render scale, frame cap, sync interval were "read in the title's code" (menu-level, plausibly exposed); every other row is "untested / effect on this host not known". Treat the rest as NOT exposed on the console build. Consequence: as opt-in benchmark arms (switch on, explicit values) no further sign-off is needed; **making any of them a DEFAULT, or shipping a lower preset, is a user sign-off item** (it changes what the title draws). Also not decided: lowering these changes the picture, so a speed win here is a quality trade, not an equal-output win; the 60 FPS target (FPS-A1) does not say which quality is representative.

## 6. What is NOT verified / what a run should look at

- NOT RUN in the game: hook placement, manager capture, the give through `set`, reset path, boot pins. All code-reviewed against larp's working method only.
- First run (read, no risk beyond the pass-through hook): `VICTORY_CONTROL=1 VICTORY_GAME_SETTINGS=read`, then `{"cmd":"list_game_settings"}`. Look for: log `game settings  Read: build 1.0.2.1 verified; hooked...`, `the settings manager is at 0x...`, `outside_list` = 0 (else the offsets / build are wrong: stop), `gamma` = 15, `async_compute` on, `render_scale` = whatever the Series-S preset gives, `texture_distance` etc. at their defaults (table defaults are the title's). Then ONE write arm.
- The hook runs every frame on a title thread (a register-saving thunk and an atomic swap; NOT measured, expected well under 1 us).
- larp ships this route; whether OUR emulator keeps the frame reset healthy for reset rows is the open point (U_Lim, not a hardware limit).
- Not done: the MCP tool wrapper (`tools\victory-mcp`) does not list the two new verbs (send the raw JSON line); the pasted fields the table omits; localisation.

Credit: Marvisak/VIctory; the Darner line; gamingwithhomie/larp (GPL-3.0-or-later) for the field offsets, choice lists, the hook places for this build and the method (hook the manager's per-frame condition, give a copy to the manager's `set`); the table's shape and rows from the user's paste of 2026-12-06 (its upstream tree is not known to me).

---

# GAME-SETTINGS-2 (2026-12-06, Sonnet 5.5, no game): ray-tracing rows, presets, verbs, arm list

Branch `max/game-settings` (worktree `build-game-settings`), integration 2f08ee7f6 merged in first (two trivial conflicts: `victory-core/src/lib.rs` module list and the control port's unknown-cmd text; both sides kept). Labels: CODE / DISK / MEASURED / GUESS / NOT RUN. Sources: the local larp / CNF clones (`ref\cnf-20261205` HEAD f209756, `ref\larp-20261205` = an older unversioned snapshot with the same rows at settings.rs:415-463) and our code. Code graph / notes graph / kit / Exa: not used (host-only tooling, the answer was in two files; the kit is silent on the title's settings block).

## A. The ray-tracing rows (CODE; from larp, GPL-3.0-or-later, credit gamingwithhomie/larp, commit f209756 `crates/larp-game/src/settings.rs`)

The pasted table has none of the title's ray-tracing fields. larp has them, all marked "untested" there (its own words: "effect on this host not known"). Added to `victory-core/src/game_settings/table.rs`, in block order, each with a source comment; storage, timing and the low..ultra / off,on lists are larp's (`QUALITY`, `SWITCH`), names / labels / texts ours, defaults not known (`None`):

| our row | offset | storage | takes | larp name (line in f209756) | group |
|---|---|---|---|---|---|
| `global_illumination` | 0x4A8 | i32 quality | RESET | `global_illumination_quality` (498) | Lighting |
| `reflections` | 0x4C4 | i32 quality | RESET | `reflection_quality` (504) | Reflections |
| `rt_structures` | 0x4F8 | i32 quality | now | `bvh_quality` (512) | Ray tracing |
| `rt_sun_shadows` | 0x588 | i32 quality | now | `rt_directional_shadows` (543) | Ray tracing |
| `rt_local_shadows` | 0x58C | i32 quality | now | `rt_local_shadows` (544) | Ray tracing |
| `rt_distant_light_shadows` | 0x590 | u8 switch | now | `rt_lod_light_shadows` (545) | Ray tracing |
| `rt_moving_shadows` | 0x591 | u8 switch | now | `rt_dynamic_shadows` (546) | Ray tracing |

83 rows now (76 pasted + 7), 16 reset rows; new menu group "Ray tracing". Same validation as every row (value must be in the row's list, raw value flagged, layout and offset-pin tests; `block_verified` tolerance 12 rows is unchanged: seven more untested rows are seven more places for a wrong offset to show up as `in_list:false`).
Also in larp's file and still NOT ported: 0x49c desired_fps, 0x4ac preset, 0x4d4 texture_quality, 0x5b4 sharpen, 0x660 frame cap, 0x664 sync interval (a frame cap / desired_fps row would be the next candidates for the pacing question of FUN-REVIEW-1 #2).
**NOT known (U_Lim):** (1) there is no "off" in the title's list for the quality rows (low is the lowest value the menu list has; the title's enum may have more, larp says Custom 4 and Special 5 exist but are not offered). Whether the title still builds structures and traces at `low` is unanswered; `rt_off` pins the lowest values, it is not a proven "RT off". The first launch answers it from the log (below). (2) Whether `reflections` / `global_illumination` are ray traced at all (names only): that is why they are not in `rt_off`. (3) That the offsets mean in OUR running title what larp's reading says: the `read` launch's `outside_list` = 0 check from section 6 above comes first.

## B. Presets (`VICTORY_GAME_SETTINGS_PRESET=<name>`, default unset = none; `write` only)

Code: `victory-core/src/game_settings/preset.rs`, `boot_pins`, `victory-hle/src/game_settings.rs` (install / first apply).

| preset | sets |
|---|---|
| `default` | nothing (nothing pinned; the title's own values stand). Live: plans nothing. To undo a preset live use `set_game_setting` per row (`diff_game_settings` shows what differs and the default) |
| `rt_off` | `rt_structures=low rt_sun_shadows=low rt_local_shadows=low rt_distant_light_shadows=off rt_moving_shadows=off`; nothing else; all five take effect at once |
| `rt_off_wide` | `rt_off` + `reflections=low global_illumination=low` (the last two are RESET rows: skipped unless `VICTORY_GAME_SETTINGS_RESET=1`) |
| `lean` | the ten levers of section 5 at the cheaper values: `object_distance=0.5 volumetrics=low sun_shadows=low soft_shadows=low trees=low tree_tessellation=off grass_distance=0.5 screen_samples=1 lighting=low particles=low particle_shadows=off water=low water_reflection_width=256 water_reflection_height=128 water_screen_reflection=off water_simulation=low texture_upgrades=1 texture_streaming=low small_cull=2 detailed_vehicles=1`; the RESET rows in it (`sun_shadows soft_shadows water_simulation`) only with the reset switch |

Rules (each with a must-fail test in `game_settings/tests.rs`):
1. Unknown name (also wrong case, trailing words, empty): refused whole, the reply / log names the valid names, counted (`unknown_preset` in `refused`), nothing pinned from it (explicit `_SET` entries still are). Test `unknown_preset_is_refused_and_said`.
2. A preset never plans a RESET row without `VICTORY_GAME_SETTINGS_RESET=1`, live or at boot; each such row is listed as not applied with the reason. (An explicit `_SET` entry for a reset row at boot is the user's own entry and works as before.) Test `a_preset_never_touches_a_reset_row_without_the_reset_switch`.
3. An explicit `VICTORY_GAME_SETTINGS_SET` entry wins: one pin for the row, the explicit value; the preset's entry is listed as not applied ("an explicit ... entry wins"). A later live preset skips those rows too. Test `explicit_set_beats_the_preset`.
4. Switch off or `read` plans nothing (all presets refused at the gate, at boot and live; `boot_pins` empty). Test `off_plans_no_preset_and_pins_nothing`; end to end `off_refuses_and_queues_nothing` now also covers the new verbs.
5. Same gates as every write (build check, manager seen and block verified live), and every entry must be one of its row's values (test `every_preset_entry_is_a_valid_row_and_value`).

Log line at the title's FIRST apply (one line, from `victory-hle`): `game settings  apply 1: preset rt_off; pinned 5 rows: rt_structures <old> -> low [preset rt_off], ..., <row> <value> (already) [explicit]; not pinned: <row>=<value> (<reason>), ...; refused: <...>`. Install-time lines also say refusals as they happen (`boot pins: refused ...`); if nothing at all is pinned the apply hook is not placed and the install line says `nothing pinned; not pinned: ...`. NOT RUN in a game (the hook and the title's apply are only reachable there).

## C. Control verbs and MCP tools

Control port (the game launched with `VICTORY_CONTROL=1`, `VICTORY_GAME_SETTINGS=write`):
- `{"cmd":"apply_game_settings_preset","name":"rt_off"}`: plans against a fresh snapshot of the block, queues the rows (one `set` to the manager, as `set_game_setting`), waits up to `wait_ms` (2000) and replies `queued` [{name, takes, old, new, in_block}], `not_applied` [{name, value, why}], `applied`. Without `name` it lists the presets and their rows; queues nothing.
- `{"cmd":"diff_game_settings"}`: `differs` (rows whose default the table knows and whose value is not it; a raw value counts), `same_as_default`, `no_known_default` (name + value; 41 of the 83 rows: not compared, never reported as "same"), `unreadable`, `block_verified`, `boot` (the launch's preset, pinned rows, not pinned rows, refusals).

MCP (`tools-victory\victory-mcp\server.py`, four tools appended; restart the `victory` MCP server to see them): `game_settings_list {name?, group?, choices?}`, `game_settings_set {name, value, wait_ms?}` (older verb `set_game_setting`), `game_settings_preset {name?, wait_ms?}`, `game_settings_diff`. Arguments are validated (names `[a-z][a-z0-9_]*`, wait_ms 0..8000) and refused before anything is sent; `test_server.py` has `GameSettingsTools` (verbs sent as expected; 12 bad argument sets refused with nothing sent). Backups `server.py.bak-gs2`, `test_server.py.bak-gs2`.

## D. Arm list for the conductor (one launch each, against the ledgered FAST number; no baseline run)

Common launch: FAST profile + `VICTORY_CONTROL=1 VICTORY_CARD_TIMES=1 VICTORY_GAME_SETTINGS=write` + the arm's line. Pins are given at the title's first apply, so the whole run has the value (no menu step). Read from `victory.log` / `get_frame`: the line `card times per frame (VICTORY_CARD_TIMES=1)`: **card busy**, **title draws** (ms and count), **title dispatches** (ms and count); the frame line **frame ms** and **draws**; first check the line `game settings  apply 1: ...` names the pin old -> new (else the arm was not applied: no result) and that `list_game_settings` shows `outside_list` 0. Reference: the ledgered FAST number at the same pose (helipad 30.5 / 30.2 ms, card busy ~26 ms). Order = the GUESS ranking of section 5; every effect is a GUESS until measured. Reset rows need `VICTORY_GAME_SETTINGS_RESET=1` for the PRESET route; the explicit `_SET` route below sets them at boot without it.

| arm | launch settings (after the common ones) | what it should move (GUESS) | read |
|---|---|---|---|
| rt_off | `VICTORY_GAME_SETTINGS_PRESET=rt_off` | the cubes on characters / dark faces; maybe card dispatch ms (RT programs) | eye: cubes; card dispatches ms; with `VICTORY_HOST_RT` unset the title's own RT path: its structure-build lines (`bvh`) and per-program dispatch names in card times; frame ms |
| rt_off_wide | `VICTORY_GAME_SETTINGS_PRESET=rt_off_wide VICTORY_GAME_SETTINGS_RESET=1` | as rt_off, plus reflection / GI programs | as above; first run in a game that the frame reset is healthy |
| 1 | `VICTORY_GAME_SETTINGS_SET=object_distance=0.5` | draws (5.2k) and card draws ms | title draws count + ms, frame ms |
| 2 | `VICTORY_GAME_SETTINGS_SET=volumetrics=low` | compute (fog / light shafts) | title dispatches ms |
| 3 | `VICTORY_GAME_SETTINGS_SET=sun_shadows=low,soft_shadows=low` (RESET rows; explicit route) | cascade shadow draws | title draws ms + count |
| 4 | `VICTORY_GAME_SETTINGS_SET=trees=low,tree_tessellation=off,grass_distance=0.5` | foliage draws, tessellation | title draws count + ms |
| 5 | `VICTORY_GAME_SETTINGS_SET=screen_samples=1` | screen-space reflection / shading compute | title dispatches ms |
| 6 | `VICTORY_GAME_SETTINGS_SET=lighting=low` | lighting / probe compute | title dispatches ms |
| 7 | `VICTORY_GAME_SETTINGS_SET=particles=low,particle_shadows=off` | particle sim / draw and shadow pass | draws + dispatches ms |
| 8 | `VICTORY_GAME_SETTINGS_SET=water=low,water_reflection_width=256,water_reflection_height=128,water_screen_reflection=off,water_simulation=low` | water (little at the helipad) | draws ms; pick a water pose |
| 9 | `VICTORY_GAME_SETTINGS_SET=texture_upgrades=1,texture_streaming=low` | texture refresh CPU (4.4 ms all-thread) | refresh / texture ms, frame ms |
| 10 | `VICTORY_GAME_SETTINGS_SET=small_cull=2,detailed_vehicles=1` | small objects, detailed vehicles (street scene) | draws count, frame ms |
| all | `VICTORY_GAME_SETTINGS_PRESET=lean VICTORY_GAME_SETTINGS_RESET=1` | the sum of 1-10 | the same lines; then subtract arms to see what is additive |
| live | no relaunch: `{"cmd":"apply_game_settings_preset","name":"lean"}` (or MCP `game_settings_preset`) in one running game, then `diff_game_settings` | same, now rows only | card times window before and after in ONE run (pairs with the same pose) |

Each arm is a quality trade (the picture changes); FUN-REVIEW-1 item 4 says the card idles ~14 of 33 ms at the helipad (CPU-fed), so expect `card busy` to fall without the frame ms following; read both. Measured frame ms alone is not "the lever works".

## E. Contract note

CONTRACTS: SILENT. The kit does not describe the title's own settings block; which of these rows the console build's own menu exposes is SILENT (larp marks all seven new rows "untested"; the pasted table, which may be the console menu's, leaves them out, so treat them as NOT exposed). As opt-in switches (`VICTORY_GAME_SETTINGS=write`, `_PRESET`, `_SET`, `_RESET` all default off) no sign-off is needed; making any preset a DEFAULT (play profile or exe) changes what the title draws and needs the user's sign-off.

## F. Tests (targeted, through `tools\lock.cmd run --kind test --owner GAME-SETTINGS-2`; no check.py, no release exe, no game)

All pass on max/game-settings 7bd2cc087 (14:0x, 12-06), exit 0 each, through the lock:

| crate / filter | tests | result |
|---|---|---|
| `victory-core --lib game_settings` | 27 (18 of PORT-1 + 9 new; table / pin tests updated: 83 rows, 16 reset rows, 10 refusal reasons) | ok (run twice: the second after dropping a shared-queue assertion from a new test that other tests' parallel use of the queue could trip) |
| `victory-hle --lib game_settings` | 2 | ok (unchanged; the install / first-apply path itself needs the title: NOT RUN) |
| `victory-gpu --lib modmenu::game_settings` | 3 | ok (`off_refuses_and_queues_nothing` now also refuses `apply_game_settings_preset` with / without a name, with an unknown name, and `diff_game_settings`) |
| `cargo check -p victory` (build lock) | - | ok (warnings only, none new from this change) |
| `tools-victoryictory-mcp	est_server.py Protocol GameSettingsTools` | 5 | ok (the other classes of that file start sessions and were not run) |

New core tests and what each must fail on (a plan that would have passed with the claim false is not a pass): `ray_tracing_rows_are_in_the_table` (offsets / storage / group / lists pinned in `pinned_offsets` too), `every_preset_entry_is_a_valid_row_and_value` (positive control: all entries plan with every gate open; `rt_off` is only Ray tracing rows, all "now"), `unknown_preset_is_refused_and_said` (five bad names, counted +5, message holds the valid names, boot refuses and still pins explicit entries), `a_preset_never_touches_a_reset_row_without_the_reset_switch` (every preset, live and boot, no reset row; each listed with the reason; with the switch the same rows ARE planned), `explicit_set_beats_the_preset` (one pin for the row with the explicit value, preset alone pins its own, live preset skips explicit rows), `off_plans_no_preset_and_pins_nothing` (off / read / wrong build; positive control on the open gate), `check_gate_matches_plan` (the whole-preset gate says what a row's plan says, 8 gates x boot / live), `live_plan_skips_rows_already_there`, `diff_lists_what_differs_from_the_defaults` (all-defaults block differs nowhere; gamma 14 and a raw object_distance 3 differ; a row with no known default is listed apart). NOT tested in a process: the hook, the first-apply line text, `apply_game_settings_preset` end to end (needs a manager).

## G. Not verified live

Everything that needs the game: the hook, the first-apply line, the title taking the pinned / given values, `rt_off` actually reducing ray tracing at `low` (U_Lim, see A), the frame reset for the RESET rows, whether card time or frame ms move for any lever. The `victory` MCP server must be restarted to list the new tools; the four tools are tested only with the control call faked.
