# KEY-PROMPTS-1: key caps in the title's button prompts

Branch `max/key-prompts` (worktree `build-key-prompts`), from integration 705048ca9, fast-forwarded onto
GJ-CONTROLS-PORT-1's 7fe16f967 (default I/J/K/L look, U/O vehicle pitch; not reviewed by me beyond reading it),
then one commit **ea5bfd926**. Agent: Opus, 2026-12-06. No game launched. Labels: CODE / TEST / KIT / GUESS.

## 0. Answer to the user's question
Before this commit: no, the controls port did not bring the icons (CODE: our victory-game had lib.rs + sgd5.rs only).
Now: `VICTORY_KEY_PROMPTS=keys` draws key caps of OUR bound keys into the title's prompt icon movie. Default off.
Not yet seen in the game (no launch): the eye test is open.

Earlier attempts (notes graph): KB-GLYPHS-SPIKE route A (title's own keyboard prompts via the keyboard reading) failed
11-28 (pause legend kept the pad glyphs); GLYPHS-ROUTE-B scoped replacing texture regions. This port is a third route
(redraw the UI movie before the title gets it), the donor's, with a recorded working history in that tree.

## 1. Map (donor = ref\darner\repo e6245bf, GPL-3.0-or-later; ours = build-key-prompts)
| donor | what it does | ours before | ported to |
|---|---|---|---|
| darner-formats `gfx.rs` (1035) | GFx/SWF movie reader (classes, sprites, placements, shape counts) + writer (`shape`, `replace_shapes`), std only | none | `victory-formats/src/gfx.rs` (verbatim, doc line) |
| darner-game `prompts.rs` | `ICONS` (icon number -> pad controls), `read_icons` (recognise by structure: >= 20 known icon class numbers incl. A/B/X/Y, >= 20 icons of >= 2 still shapes, no buttons, every shape used once), `key_caps` (back shape -> white cap, next -> black label from font outlines), `key_label`, `label` layout | none | `victory-game/src/prompts.rs`; key choice rewritten (below) |
| `prompts/hook.rs` | replaces the pointer the UI runtime calls to build a movie's address (`movie_address_builder` 0x62f3388, `string_assign` 0xebba60, build b99f876b = our retail hash). Kind 0 (store handed a movie over, `memory:$addr,len,0:tag`): copy, recognise, redraw. Kind 3 (a movie loads it by name): answer `memory:$<our copy>,len,0:victory:<name>` | none | `prompts/hook.rs`; caching rewritten (below) |
| `prompts/font.rs` | glyph outlines via GDI (Segoe UI bold, Segoe UI Symbol) | none | verbatim (test now covers every labelable key) |
| `prompts/playstation.rs` | the other pad's symbols in the title's frames | none | verbatim (came along cheaply: no key logic) |
| darner-core `pad.rs` | `PadControl`, `fallback_key` stand-in pad, AZERTY letter places | `controls.rs` OUTPUTS/layouts (different design) | `prompts/pad.rs`: `PadControl` + OUTPUTS names only; no fallback, no letter places (our binds are virtual keys = printed letters) |
| darner-loader `code_address/read_pointer/write_pointer`, `SlotError` | checked pointer-slot write before the title runs | none | `victory-loader/src/windows.rs` |
| apps run.rs `redraw_prompts`, `DARNER_PROMPTS` | wiring | `run.rs` | `apps/victory/src/key_prompts.rs`, one call after the exe's imports are bound |
Nothing of the title's movie is in the repo: tests use hand-built movies (`prompts::fixtures`), as in the donor (checked: donor has no movie file).

## 2. What is ours
- **Key source** = our controls: `controls::prompt_keys()` = the hub's live `Controls` layout (on foot / vehicle, as rebound in
  the F8 page); before the input hub runs, the configured on-foot layout (new `HUB_STARTED` flag so the prompts never start the
  hub early). `None` with `[controls] enabled = false` -> hook not placed, log line says so.
- **Which key a cap names** when a control has several: play keys (letters, digits, Space, modifiers, Esc, Tab) before mouse
  buttons before the menu stand-ins (arrows, Enter, Backspace); ties keep vk order. Defaults give, on foot: A=Shift B=R X=Space Y=F
  LB=Tab RB=Q LT=RMB RT=LMB LS=Ctrl RS=C View=M Menu=Esc, dpad arrows (right = E), sticks W/A/S/D and I/J/K/L. Vehicle: RT=W LT=S
  RB=Space LB=Tab LS=E, left stick U/A/O/D, look I/J/K/L, X none (pad picture stays). Keys without a cap (wheel, F-keys, numpad,
  signs): that control keeps its pad picture.
- **Follows layout and rebinding** (step 3): the hook keeps the original icon movie and draws one copy per key set (max 32),
  chosen with the keys of the moment each time the title loads the icon movie (kind 3). Cost: one parse + glyph draw per NEW key
  set on the loading thread (donor pays one at start). U_Lim: whether the title loads the icon movie more than once (if only once
  per session, prompts show the layout of that moment = on foot, and a layout switch in a vehicle does not reach them). The log
  answers it: `prompts: the title loads the icon movie from our copy served=N movie=0x..` (first 16 logged) and
  `prompts: key caps drawn into the icon movie ... variants=N keys=A=Shift ...`. If it is once: I_Lim, would need a second hook
  (re-serve on a seat change = make the title reload the movie, unknown how) or drawing both keys in one cap.

## 3. Switch
`VICTORY_KEY_PROMPTS` declared with `victory_core::launch_var!` in `apps/victory/src/key_prompts.rs`: `off` (default; also unset,
empty, `0`) | `keys` (also `1`) | `playstation`. Typos refused with a log line, treated as off. Off: `place` returns before
reading any title memory; no pointer written (CODE; no run).

## 4. Contract (step 5)
SILENT. No rule in CP/GX/LD/MEM/WT/DS/TX/RT covers the content of the title's own UI movies; DS.md's scope line names "the title's
own loaders and asset databases" as outside it. Kit (graphify-kit, GDKX 10.0.26100.9661): GameInput keyboard pages only; the
console promises nothing about a title's prompt pictures (KIT: silent). **Title-visible change behind a switch**: with `keys` /
`playstation` the title (a) has one pointer in its image data replaced before it runs, (b) receives a different address text
(`...:victory:<name>`) and different movie bytes for the icon movie. Our design rule "title wins" is stricter than the contract
here: this needs the user's sign-off for any default other than off.

## 5. Tests (TEST, `python -I tools/check.py`, line in WORKBOARD)
New/ported: victory-game 63 + 1 pad test, victory-formats gfx 19, app `key_prompts` 3.
- `the_prompts_name_the_keys_our_layout_binds_on_foot_and_in_a_vehicle` (must fail: other layout's table)
- `the_redrawn_movie_carries_the_vehicle_keys_in_a_vehicle_only` (U/O icons 12/13/18 only in vehicle; W = RT icon 37 in vehicle, icon 12 on foot; I/J/K/L both)
- `a_control_without_a_bound_key_keeps_its_picture`, `play_keys_are_named_before_mouse_buttons_and_menu_keys` (must fail: layout order)
- hook `a_movie_loaded_by_name_is_answered_...`: unrecognised movie -> title's own answer; key change -> new copy, back -> first copy, no keys -> title's answer
- app: every OUTPUTS pad output maps to a prompt control (only Walk/ToggleVehicle/ReleaseCursor do not); switch parse refuses typos
- Mutations run by hand: preference ignored -> 2 tests fail; per-keys cache ignoring keys -> hook test fails. Restored.
- Not tested: off = byte-identical at run level (CODE only: early return); the GDI font test runs on this host only.

## 6. Check and exe
- check.py (base 705048ca9): smoke 364/0 (09:17); keyprompts 164/0, menu 181/0, NO NEW FAILURES (09:28, log check-logs/20261206-091812-build-key-prompts.log).
  New check group `keyprompts` in tools/check-groups.json (no group ran victory-game, victory-formats or the victory bin tests before).
- Exe: builds/key-prompts-ea5bfd926/victory-key-prompts-ea5bfd926.exe sha256 22df0ac826103efe6c1f429103892702245deb082ca59fc0bc1e2853de5ae422
  (+ mangrove-ea5bfd926.exe 129c77df..., MANIFEST.json). Not copied to the rig.

## 7. What the eye test must look at (MAX runs it)
`VICTORY_KEY_PROMPTS=keys`, keyboard controls on. Log: `prompts ... hook placed`, then `key caps drawn into the icon movie`
(if instead `the icon movie keeps its gamepad pictures` with Unreadable/NothingDrawn: the recognition failed on our build).
On foot: help/context prompts (e.g. sprint/jump = Shift, interact Y = F, phone/map prompts, pause-menu legend A/B = Shift/R?
note: menus may use Enter/Backspace keys but caps show the play key). Enter a vehicle: does the throttle prompt show W (RT) and
the `served=` count rise? If served stays 1, layout following is the U_Lim of section 2. Also: the title's animated prompts keep
their pictures (donor says so); look for black screens at the first screen (donor saw one with a wrong fill style; fixed there).
