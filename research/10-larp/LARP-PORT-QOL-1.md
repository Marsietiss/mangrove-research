# LARP-PORT-QOL-1: teleport, time of day, free-fly camera onto Larp v1.2.4

Status: WRITTEN, NOT COMPILED, NOT TESTED. No cargo of any kind was run (the user is playing; "dont build let me play js port the code"), no game was launched, nothing was pushed or posted. Only `rustfmt --check` (a parse, no compile) was run over the new files: no syntax errors; formatting differences were left alone (the repo is not rustfmt-clean).

Worktree `W\larp-port-qol`, branch `port/qol` (from `base/v1.2.4` = 00af3db58). Source of the port: `W\build-integration` (8017e85c5), items Q1/Q2 and TAKE-3 / TAKE-5 of `notes\current\OURS-OVER-LARP-1.md`.

## Commits (4, each "port from VIctory/Mangrove (GPL-3.0)", Co-Authored-By Claude Sonnet 5.5)

| sha | what |
|---|---|
| fbd4e7d | teleport: `qol/teleport.rs` (live position, request queue, 5 spots, 4 presets, waypoint, target file, nudge, site byte checks) |
| 7a819df | time of day + time scale: `qol/clock.rs` |
| c5f824b | free-fly camera: `qol/freecam.rs` (incl. FREECAM-CONSISTENT-2 consistent / near modes), `follow.rs`, `nocine.rs`, `keys.rs`; `vehicle::play_state`; `mouse::parse_vk` / `controls_entry` made `pub(crate)` |
| cfc2030 | wiring: `qol/mod.rs`, `qol/control.rs`, F10 rows, hooks, key path, mouse look, docs |

The first three commits add files that nothing declares yet (the `pub mod qol;` is in the last), so each of them is a no-op on its own; only the last makes the tree use them. Credit: ours' headers for these files name no outside author (checked); the viper idea credited in ours' `teleport/protect.rs` is the god-mode part, which is not ported.

## Build match (retail 1.0.2.1)
Ours' offsets (image+0x4a24896 camera call, +0xa811e4 tick call, +0xa02cf40 camera global, FindLocalPlayer 0x4f8c6a0, CPed::Teleport 0x1caad90, heightmap 0x76d58d0, player handle 0x691d518, ped pool 0xabb6918) were measured on retail build 1.0.2.1. Larp's own table names the same build (blake3 `b99f876b74d4a77f...`; `vehicle.rs` BUILD_1_0_2_1). `install` refuses any other hash and installs nothing. Beyond that: the two `redirect_call` sites check their own bytes (`is_call_to`), the tick sites are compared byte-for-byte (`teleport::sites_match`), and the camera global is accepted only if the tick's `lea` (+0xa81b08) names it. The clock offsets are NOT in the source: they come from the user-private `mod-addresses.local.txt` (as in ours) and each value is range-checked before a write.

## What was ported (all three items, nothing dropped from the brief)
1. Teleport: to coordinates (`x y [z]`), saved spots (5, `larp-spots.txt`), presets (4), waypoint, a one-line target file, nudge (axis `+x:50` words, F10 nudge row, port `nudge dx dy dz`).
2. Time of day set + time scale.
3. Freecam incl. follow (off / behind / ground, end ground / start, threshold, behind distance, landing) and consistent modes (off / on / near, FOV pin, near guard) = FREECAM-CONSISTENT-2; plus the idle-camera keep-alive.
4. The local control port (Larp has no command channel): `LARP_CONTROL=1`, 127.0.0.1 only, default off.

## Switches and keys (everything default off = old behaviour exactly)

| switch (env, or the same name in controls.ini; env wins) | arms |
|---|---|
| `LARP_FREECAM=1` (`freecam`) | camera-frame hook + tick hook; F5 and the 4 camera rows |
| `LARP_TELEPORT=1` (`teleport`) | tick hook; spot keys; teleport rows |
| `LARP_TIME_TOOLS=1` (`time_tools`) | tick hook + clock; time rows (needs `mod-addresses.local.txt` or `LARP_MOD_ADDRESSES`) |
| `LARP_CONTROL=1` (`control`), `LARP_CONTROL_PORT` (`control_port`, default 47810) | the line port |
| `LARP_FREECAM_CONSISTENT` (0/1/2 or off/on/near, default on), `LARP_FREECAM_NEAR_M` (4.5) | consistent mode |
| `LARP_FREECAM_FOLLOW` (off/behind/ground), `_FOLLOW_END`, `_FOLLOW_M` (25), `_FOLLOW_BEHIND_M` (4) | follow |
| `LARP_FREECAM_NO_CINEMATIC`, `_S` (5), `_PRESS` (120 ms) | J/L taps |
| `LARP_TIME_SCALE` | time scale at start |

| key (rebind in controls.ini: `freecam_key`, `spot_save_key`, `spot_go_key`, `spot_next_key`; `none` unbinds) | does |
|---|---|
| F5 | free-fly on/off (only if LARP_FREECAM) |
| F3 / F6 / F4 | next spot / save position into the spot / teleport to it (only if LARP_TELEPORT) |
| W S A D, Space, Ctrl, Shift, arrows | while flying: move, up, down, fast, turn (withheld from the title) |

F10 rows (Picture page; the 4 camera rows sit in the Camera section of the Controls tab, the other 5 under "Other"): `freecam`, `freecam_follow`, `freecam_consistent`, `freecam_nocine` (kept in settings.ini like any row); `time_scale` (kept); `time_of_day`, `teleport_to`, `teleport_save`, `teleport_nudge` (actions: run once when picked, never written, never exported/imported, never run at start; not in the generated default settings.ini).

Control-port commands: `ping status help | freecam on|off|toggle|pose X Y Z [YAW PITCH] | follow off|behind|ground | consistent off|on|near | nocine on|off | teleport <place> | nudge DX DY DZ | spot save N|go N|next | waypoint save | time HH[:MM] | timescale X`.

## Files touched
New: `crates/larp-hle/src/qol/{mod,freecam,follow,nocine,keys,teleport,clock,control}.rs` (about 5,000 lines with tests).
Edited: `crates/larp-game/src/settings.rs` (Target::Qol, enum Qol, 9 rows, choice tables); `crates/larp-hle/src/settings.rs` (env / ours / ours_status / get / put arms, `beside_settings`, action rows skipped at load); `settings/menu.rs` (action rows run once, no file write); `settings/file.rs` (default file omits action rows); `settings/share.rs` (export omits, import skips action rows); `settings/look.rs` (4 keys in the Camera section); `modules/gameinput.rs` (`qol_keys` after `perf_key`); `modules/gameinput/mouse.rs` (`parse_vk` pub(crate), `controls_entry`); `mousehook.rs` (freecam look branch); `vehicle.rs` (`play_state`); `lib.rs`; `apps/larp/src/run.rs` (`qol::install` after `vehicle::install`); docs: `environment-variables.md`, `controls.example.ini`, `controls-and-input.md` (section 5).
No locale file touched: the new rows use the English label / about / choice text (the menu falls back to it when no `setting.<key>.label` exists).

## Tests (written, NOT run)
51 `#[test]` fns in the qol files. Must-fail cases: `teleport` (bad coordinates, range limits, empty slot, damaged spots file, build-bytes mismatch), `freecam` (`check_hook` with mutants, lea check, near guard, pack range), `follow` (refusal mutant, unavailable), `keys` (unbound key takes nothing, no repeat while held), `control` (20 refused lines), `mod` (bad PE header, out-of-row values, switch precedence, every SETTINGS choice maps to an action), `nocine` (bad variables keep defaults). The existing share / file round-trip tests were read against the new rows (see risk 5).

## Riskiest spots for MAX's first `cargo check` / test
1. `qol/mod.rs::install`: `env` / `ini` / `read` are Copy closures / fn items passed more than once; `unsafe_op_in_unsafe_fn` blocks. Most likely spot for a trivial compile error.
2. `qol/follow.rs`: copied from ours then re-seated on `super::base()` and `crate::vehicle::play_state` (`PlayerRead`); its types came from `victory-core` and may need an import fix.
3. `qol/control.rs::client`: `(&mut lines).take(N).read_line(...)` (BufRead for `Take<&mut BufReader>`).
4. `qol/keys.rs`: `if cond && let Some(..)` chain; `f32::from(i8::from(bool) - ...)`; the `FLIGHT_KEYS` fold closures.
5. Settings tests: `share::a_choice_of_every_option_round_trips` runs over the new rows (texts like `00:00`, `0.25`, `50 m north`, `preset 1`); `the_export_never_has_a_machine_specific_key`; `file` default text. I read them and expect them to pass, not run. `look.rs` has its own tests over LAYOUT.
6. `larp-game/src/settings.rs`: `Qol::is_action` / `default_text` are `const fn` using `matches!` (should be fine).
7. Run-time, first launch (not compile): start with only `LARP_TELEPORT=1` or only `LARP_FREECAM=1 LARP_FREECAM_CONSISTENT=0`, as the consistent mode writes the title's camera global. Mouse look sign (`mousehook` freecam branch, derived from ours) is unverified on Larp; arrows are the fallback. Injected J/L taps use scan code 0; if a Classic PC profile binds J/L the taps would do that instead.

## Not ported / known limits (labelled)
- Gameplay, cash, god mode, camhold, the mod menu window itself, the per-second tally / report diagnostics: outside the three items (kept out on purpose; say so if wanted).
- Nocine hand-back of the title's camera and the cutscene watch: I_Lim (needs the title's camera / cutscene observation, not in Larp; the simplified keep-alive is ported). Ask before treating as final.
- The F5 key and the control port change the flight without moving the F10 `freecam` row (U_Lim: no menu-refresh hook was found; the row shows the state at the next change).
- The mouse look works with `LARP_MOUSE_CAMERA=direct`; otherwise the arrow keys turn the view.
- Time tools need the user's local address file; without it the rows say so and write nothing.
