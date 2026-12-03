# MAX-MODMENU-1: mod menu map, rewrite design, stages

2026-11-30, read-only design task (no code, no build, no game). Tree read: `W\build-max-batch9d` (exp/max-batch9d 453b55735). Paths below are relative to that tree unless they start with `W\`.
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`. Nothing is quoted from it; pages are named so a checker can open them.

Status words used here: **read** = seen in the code, **kit** = stated by a kit page, **assumed** = not checked by a test or a game run.

---

## 0. Contract question: what does the title get as input, and what may an overlay change?

Own words, from the kit pages listed under the paragraph.

On the console a title receives input only while it has focus. While it does, it gets every device as it is: pad, keyboard keys as scan code and virtual key, and mouse motion as a running sum of deltas plus buttons. The moment it does not have focus, every reading is the rest state, as if nobody touched the device, the mouse sum stops growing, and rumble is held back until focus returns. The title needs no code of its own for this. The life-cycle page ties the two together: Running means "has input focus and is visible"; opening the Guide or any system UI takes focus, moves the title to Constrained, and the title is told through its constrained-change routine and is expected to pause. So the contract knows exactly two states: (A) focus, everything delivered unchanged; (B) no focus, everything neutral at once, and the title told. A host overlay therefore must either be invisible to the title (state A: drawing it changes nothing the title reads) or look like a clean focus loss (state B, all devices together, with the notification). Anything in between is not a console state. The kit is silent on a host-drawn overlay inside a title's frame and on a desktop cursor clip (the console has neither), so the clip and raw-input rules in section 2.3 are host design, judged only by "the title's readings do not change".

| Kit page (under `[kit-docs-root]/`) | What it settles |
|---|---|
| `[kit-ref:87d9efba]` (Application Focus) | input only in focus; neutral readings otherwise; rumble held; no title code needed |
| `[kit-ref:d6ef44f6]` | key state list; mouse position = sum of deltas received while in focus |
| `[kit-ref:bbe32a61]` | pad state neutral when not in focus |
| `[kit-ref:1736f258]` (Running, Constrained, Responding to Constrain) | focus loss = Constrained, title notified, cannot receive input, should pause |
| `[kit-ref:06468723]` | focus policy is Windows-only; overlay apps are a PC matter |

Today's menu against this contract (read): it creates a third state. With the menu window in front, keyboard and mouse go neutral, the pad stays live (`gameinput.rs:1811`, no focus check), rumble continues, and with `VICTORY_KEEP_ACTIVE=1` (set by every launcher) the title is told it is still active (`lifecycle.rs:293-303`). No constrained-change routine runs.

---

## 1. MAP of today's menu

### 1.1 Files and size

| File | Lines | Role |
|---|---|---|
| `crates/victory-gpu/src/host/modmenu.rs` | 1514 (489 tests) | switches (`SWITCHES`, `Change`, `parse_change`, `apply`, `switch_value`), `Settings` export, stats, teleport parsing, injected keys |
| `.../modmenu/window.rs` | 1216 | the window: `Action` (73 variants), `Page` (22), `rows()`, `activate()`, `back()`, message loop |
| `.../modmenu/window/{controls,frame_overlay,spots,drive_timer,waypoint,gameplay_menu}.rs` | 263, 200, 131, 117, 113, 100 | rebinding page, frame-time overlay window, saved spots, drive timer, map waypoint, player/world rows |
| `.../modmenu/control.rs` | 800 | control port (JSON lines, 127.0.0.1:47800, protocol v3) |
| `.../modmenu/{memory,json,clock,controls}.rs` | 933, 322, 250, 32 | memory read/scan/write, JSON, title clock, controls bridge trait |
| `crates/victory-gpu/src/perf.rs` | 1818 | `Live` switch type, 74 statics, `ALL`, frame-line text |
| `crates/victory-gpu/src/host/panel.rs` | 474 | diagnostics-only numbers box drawn into the back buffer (F3) |
| `crates/victory-hle/src/modules/controls/menu.rs` | 318 | controls backend for the menu (rebind, mouse settings, save to victory.toml) |
| `crates/victory-hle/src/modules/gameinput.rs` | 2601 | focus test, cursor capture/clip, raw mouse, key/pad delivery |
| `tools/victory-mcp/server.py` | 690 | MCP server over the control port |

Menu code in victory-gpu: 5,991 lines.

### 1.2 How it opens and how it is shown (and game capture)

| Item | Fact (read) | Where |
|---|---|---|
| Enabled by | `VICTORY_MOD_MENU=1`; thread `victory-mod-menu` starts at the first frame line | `modmenu.rs:92-126` |
| Kind of window | a **separate top-level popup window** of class `VIctoryModMenu`: `WS_POPUP`, `WS_EX_TOOLWINDOW`, 426x462, GDI child controls (2 STATIC, 1 owner-drawn LISTBOX, 2 STATIC) | `window.rs:999-1023` |
| Relation to the game | owned by the game window (`GWLP_HWNDPARENT`), moved to the game's client origin +28,+36 twice a second. Not a child, not layered, **not drawn into the swap chain** | `window.rs:811-823`, `773-797`, `874-881` |
| Hotkey | F8, polled with `GetAsyncKeyState` on a 35 ms timer of the menu thread, when the front window is the game or the menu | `window.rs:762-771`, `1042` |
| On open | `ShowWindow(SW_SHOW)`, **`SetForegroundWindow(menu)`**, `SetFocus(list)` | `window.rs:834-836` |
| On close | hide; `SetForegroundWindow(game)` if the menu was in front | `window.rs:799-809` |
| Frame-time overlay | a second popup: `WS_EX_TOOLWINDOW, NOACTIVATE, LAYERED, TRANSPARENT`, owned by the game, GDI text, 250 ms timer | `window/frame_overlay.rs:125-129`, `35` |
| Numbers box (F3) | the only thing of ours **inside the frame**: a CPU-painted box copied onto the swap chain's back buffer with `CopyTextureRegion`, right before the barrier to PRESENT. Diagnostics builds only (`VICTORY_PANEL=1`) | `host/panel.rs:1-9`, `353-425`; `host.rs:15531-15532` |
| **OBS game capture today** | It hooks the game's Present and copies the back buffer (assumed, OBS behaviour). The menu and the frame-time overlay are other windows, so **game capture does not see them**; only display capture does. Only the F3 box would be seen, and it is not in release builds | as above |
| Control-port pictures | `screenshot` = GDI copy of the screen (menu included if over the game); `capture_frames` = our composed image read back **before** the panel is drawn (menu never in it) | `control.rs:24-42`; `host.rs:15499-15516`, `15589-15604` |

### 1.3 Input while it is open: the cause of "mouse lock turns off while driving"

Chain (all read):

| # | What happens | Where |
|---|---|---|
| 1 | F8 shows the menu and makes it the foreground window with keyboard focus | `window.rs:834-836` |
| 2 | The input poll's focus test says "not focused" when the foreground window is the menu | `gameinput.rs:2076-2087` (the test is line 2085) |
| 3 | Every poll calls `self.cursor(focus)`; with `focus == false` it calls `cursor::release()` (log line "mouse cursor released") | `gameinput.rs:1839-1840`, `1610-1614`, `722-726` |
| 4 | Same call drops the clip: `ClipCursor(null)` | `gameinput.rs:1651-1654` |
| 5 | The game window also loses keyboard focus: `WM_KILLFOCUS` calls `cursor::release()` a second time | `lifecycle.rs:285-286` |
| 6 | Raw mouse motion and wheel are thrown away while not focused or not captured | `gameinput.rs:1783-1786` |
| 7 | Mouse buttons are read only while focused and captured | `gameinput.rs:1876` |
| 8 | Keyboard keys are read only `if focus`: every held key (W while driving) is released for the title | `gameinput.rs:1848-1862` |
| 9 | The pad is still read (no focus gate) | `gameinput.rs:1811-1836` |

**Cause in one line: `window.rs:835` takes the foreground, so `gameinput.rs:2085` reports no focus, so `gameinput.rs:1612-1613` and `1651-1654` release the capture and the clip, and `1848` stops the keyboard.** The menu cannot be shown without this: there is no "show without activating" path. It is not a race; it happens on every open and again every time the user clicks a row.

What else changes while it is open:

| Thing | Behaviour (read) |
|---|---|
| Title's own focus/pause | With `VICTORY_KEEP_ACTIVE=1` the title is told it stays active, so it does **not** pause: the car coasts with keys up and no camera |
| Raw input registration | unchanged (`RIDEV_INPUTSINK` on a message-only window, `gameinput.rs:1727-1737`); only the gate at 1783 drops the data |
| Key swallowing | none by design: keys go to the menu because it has focus. During a rebind prompt the menu eats the next key or mouse button (`window/controls.rs:223-246`) |
| Host hotkeys | F8, F3, F7, F9, `[`, `]` are read with `GetAsyncKeyState` and are **also delivered to the title** (the key loop sends every VK 0x08..0xFE, `gameinput.rs:1851-1861`) |
| After close | focus returns; capture is taken again on the first focused poll (`gameinput.rs:1614-1615`); keys pressed meanwhile are not replayed (`1847`) |
| Menu thread cost | 35 ms and 500 ms timers; the 500 ms one rebuilds all rows (79 strings on the advanced page) and compares them with the list box |

### 1.4 Categories of entry

| Root page | Sub-pages | Entries | Backed by |
|---|---|---|---|
| Game | Teleport (position, waypoint, clipboard, surprise, map waypoint, saved spots x5, 4 presets, 5 nudges), Vehicles (stock spawn x3, repair, flip), World (weather x7, traffic x6), Drive timer | frame cap, time -1/+1 h, 4 hour presets, time scale, 2 speed presets | `Change::Cap30/Time/Scale`, `victory_core::teleport`, `gameplay::Command` |
| Graphics | Presets (Quality, Smooth, RT note) | ambient, frame generation, DLSS mode, reflection misses, ray no-hit, cascade skip, water in-scatter, transmission in-scatter | 8 hand-wired switches |
| Performance | Advanced (testing only) | lists in the air, guards tell textures, refresh waits writers, indirect batch, indirect window, then all 74 of `perf::ALL` | 5 hand-wired + `Perf(i)` |
| Dev | - | pause log stats, dump next frame, copy stats, frame-time overlay, export launcher settings | 2 switches + 3 menu-only actions |
| Controls | On foot, Vehicle, Rebind | bindings, mouse sensitivity, Y scale, invert, capture, reset, save | `ControlsMenu` trait into victory-hle |
| Player (only if hooks) | Vitals and wanted, Weapons | cash read / +1,000 / +10,000 / from clipboard, heal, armour, god mode, wanted, weapons, ammo | `cash::Command`, `gameplay::Command` |

### 1.5 Where state lives, persistence

| State | Lives in | Persisted? |
|---|---|---|
| 74 perf switches | `static X: Live` with an `AtomicU8`, read lazily from its env variable on first use | no |
| 20 hand-wired switches | atomics in their own modules (`host`, `watch`, `pipeline`, `ambient`, `streamline`, `draw`, `reflection`, `indirect`, `clock`, `capture`), each with its own parse/set/text functions | no |
| Menu page, selection | window user data, list box | no |
| Frame-time overlay on/off, drive timer, surprise pick | `thread_local!` in the menu thread | no |
| "Export launcher settings" | `mod-menu-settings.txt` (`VICTORY_MOD_SETTINGS`), `set "VICTORY_..."` lines for **10 of the 94** switches | **write-only**: nothing ever reads it (`modmenu.rs:395-412`) |
| Saved spots | `mod-menu-spots.txt` beside it | yes, read and written (`window/spots.rs`) |
| Key bindings, mouse settings | `victory.toml` `[controls]` through `toml_edit` | yes, on "Save" only |
| Clock offsets, memory allow-list | `mod-addresses.local.txt`, `memory-write-allow.txt` | local input files |

So: there is no settings file for switches. Every launch starts from the launcher's env lines; frame generation chosen in the menu is forgotten at exit.

### 1.6 Switch counts (batch9d)

| Count | Value | Note |
|---|---|---|
| Menu/port list `SWITCHES` | **94** (`modmenu.rs:422`) | 20 hand-wired + 74 perf |
| Registry `perf::ALL` | **74** (`perf.rs:1503`) | |
| Rows with a switch in F8 | 92 | `framegen_ui` and `mesh_yz_old_only` are port-only |
| Live always | 88 | |
| Live with a condition | 6 | `frame_cap` (uncapped launch), `framegen` and `dlss_mode` (made ready at launch), `time_of_day`, `time_scale` (CONTROL_WRITE + address file), `dump_next_frame` (diagnostics + capture folder) |
| Launch-only | **about 600** | 700 distinct quoted `VICTORY_*` names in `crates` + `apps`, 582 on a direct env-read call; 91 have a menu entry. None of the rest is listed anywhere; the release launcher sets about 150 of them |
| Array-length spread | **28 different (menu/registry) length pairs** in the 51 `build-max-*` worktrees, from 63/44 to 99/79 | this is the merge conflict the brief names (97/77 is one of them) |

### 1.7 Defects and mess

| # | Defect | Where | Class |
|---|---|---|---|
| D1 | Showing the menu takes the foreground: capture, clip, mouse and keyboard all drop; pad stays; title not told. A state the console contract does not have | 1.3 | bug (the user's report) |
| D2 | Menu and frame-time overlay are separate windows: game capture cannot record them | 1.2 | new requirement |
| D3 | Two hand-kept arrays with literal lengths, appended at the tail: `[Switch; 94]`, `[&Live; 74]`. Adding one switch edits 5 places (static, accessor, `ALL` + length, `SWITCHES` + length, default-assert test) | `modmenu.rs:422-525`, `perf.rs:1503-1578`, `perf.rs:1735-1816` | merge conflicts |
| D4 | The same switch names are listed in 6 more places by hand: module doc (`modmenu.rs:16-41`), `Settings` (10 fields, `286-311`), `Change` (22 variants), four `match name` blocks (`shown`, `switch_value`, `parse_change`, `apply`), the error text that names 19 switches (`703-706`, already missing `mesh_yz_old_only`), `control.rs` doc, `server.py:502` tool text | as cited | duplication |
| D5 | Lists row: `SWITCHES` advertises 64 and 512 always (`modmenu.rs:423`), the port overrides that list (`control.rs:386`), the MCP text still says 16/32/64/512, and with `VICTORY_LATE_WAIT_LISTS_UNLOCK=1` the F8 row **does step to 64 and 512** (`window.rs:687-695`). With `fast` (256) the row shows 256, the next press goes to 16 and 256 cannot be set again live | as cited | unsafe value |
| D6 | Every perf row steps through `alt` (20 s auto-alternation): two presses on an on/off row leave the build alternating. Known-bad values are plain choices with no mark: `texback_same=1` (white/black flashes, `perf.rs:723`), `attr_skip` 1-3 ("unsafe", `763-764`), `show_new_only=1`, lists 64 | `perf.rs:94-96` | unsafe values |
| D7 | Frame generation default differs by branch: batch line = **on at 2x** when DLSS is on (`streamline/plan.rs:112-121`, `streamline.rs:2141-2146`); only the release branch has "ready but off". WORKBOARD 12:14 already caught batch numbers that included FG cost | as cited | release rule not in one place |
| D8 | Menu-only things the port cannot do: frame-time overlay, presets, cash, heal/god/wanted/weapons/vehicles/weather/traffic, saved spots, rebinding, mouse settings, export. Port-only: `framegen_ui`, `mesh_yz_old_only`, memory, camera. The rule "the port can do everything the menu can" does not hold | `control.rs:158-222` vs `window.rs:556-760` | gap |
| D9 | "Export launcher settings" writes 10 of 94 switches and is never read back | 1.5 | dead feature |
| D10 | Naming and values are inconsistent: pseudo variables `(none)`, `(title clock)`; `frame_cap` points at `VICTORY_FRAME_UNCAP` (inverse); `framegen` points at `VICTORY_FRAMEGEN_X` while on/off is `VICTORY_FRAMEGEN`; vocabularies `0/1`, `run/skip`, `null/title`, `launch/30`, `off/on/3/4`, `1/0/alt`; choice lists ordered default-first, so stepping goes 1024, 128, 256 and 0, 30, 10, 5, 2 | `modmenu.rs:423-525` | mess |
| D11 | `Page` has hand-numbered discriminants (0, 12, 1, 14, 2, 10, ...) repeated in `Page::current`; `back()` computes the root row as `previous as usize - 1` with special cases; a greyed row is detected by its text starting with "Unavailable" | `window.rs:134-185`, `976`, `856-857` | fragile |
| D12 | Host hotkeys leak into the title's key state (F8, F3, F7, F9, brackets) | `gameinput.rs:1851-1861` | contract |
| D13 | Stale names: title "VICTORY / MOD8", "F1 menu" in comments, launcher names Play-mod1..3 in the MCP text | `window.rs:191`, `streamline.rs:2164`, `server.py:489-490` | mess |
| D14 | `switch_value` builds the whole `Settings` (2 env reads, a String) for every single switch; `list_switches` does it 94 times | `modmenu.rs:562-563` | waste |
| D15 | Tests pin row counts and array positions (`count() == 5 + perf::ALL.len()`, `rows(Page::Dev)[2]`) | `window.rs:1136-1162` | every menu edit breaks tests |

---

## 2. DESIGN of the rewrite

### 2.1 One declarative registry

| Field of a `Switch` | Meaning | Feeds |
|---|---|---|
| `name` | port/menu name, snake case | all |
| `env` | `VICTORY_*` launch variable (none = menu-only state, said as such) | launcher parsing, docs, export |
| `values` | list of `{text, safety}` or a numeric range `{min, max, step}`; `safety` = Safe / Test (known artefact, reason) / Locked (crash or corruption, reason) | menu stepping, port checks, docs |
| `default` | the value with nothing set. Stated, not "first in the list" | all; "changed from default" view |
| `apply` | Live / LiveNew (only objects made afterwards) / Launch / LiveIf(condition fn) | menu badge, port `live` field |
| `category` | Graphics, Frame pacing, Copies, Guards, Pipelines, Streaming, Input, HUD, Debug ... | menu tree, docs sections |
| `help` | one line | menu detail line, port, docs |
| `shows` | names of the frame-line / `get_stats` counters that show its effect | menu detail pane (value now and since the change), docs, A/B runner |
| `visibility` | Public / Tester / Dev | what a release shows |
| `persist` | whether the settings file keeps it | persistence |
| backing | `Choice(AtomicU8)` (today's `Live`), or `Custom { get, set, shown }` for the 20 hand-wired ones | get/set |

Also declared the same way: **actions** (`name`, category, help, argument spec, `run` fn, `available` fn: teleport, heal, weather, cash, export, rebinding ...), **presets** (`name`, help, launcher argument, list of `(switch, value)`), **host hotkeys** (`name`, default key, what it claims).

How the list is collected (the point of the exercise):

| Option | How | Verdict |
|---|---|---|
| **A (chosen)**: generated index | `crates/victory-gpu/build.rs` (already there for the shader fingerprint) scans `src/**/*.rs` for column-0 `pub(crate) static NAME: Live = Live::new(` / `switch!{}` / `action!{}` / `preset!{}` and writes `$OUT_DIR/switch_index.rs` = one sorted slice of references. No central file is edited by a branch. No new dependency. Order is deterministic | chosen |
| B: `linkme` distributed slice | one attribute per switch, also works across crates | new dependency, link-order not stable (must sort anyway); fallback if the scanner proves fragile |
| C: one sorted central list | a slice without a length, kept alphabetically | still one file every branch edits |

Rules that make A safe: a declaration must be at the top level of its file (the scanner derives the module path from the file path and fails the build otherwise); a unit test counts `Live::new(` in the sources and compares with the index; switches of victory-hle (mouse capture, native mouse, keep-active) register their own generated slice at start-up the way `register_controls` does today.

Generated from the registry, nothing else:

| Output | Generated how | Replaces |
|---|---|---|
| F8 menu tree | categories, rows, values, badges | `SWITCHES`, `rows()` switch arms, `Action::{Lists,Tells,...,Perf}` |
| `list_switches` / `set_switch` / new `list_actions` / `run_action` / `list_presets` / `apply_preset` | port v4; the v3 fields (`name`, `var`, `value`, `choices`, `live`) stay so `server.py` and old agents keep working | `control::switches()`, the hand lists |
| MCP tool descriptions | `server.py` asks the port once and builds the text | `server.py:500-514` |
| Launch parsing | one `registry::load(env, settings_file, presets)` at start-up; each switch still reads its own variable, through one function | the per-module `OnceLock` env reads (moved over time) |
| Launcher block | `victory switches --cmd [--preset fast]` prints the `set "..."` lines | hand-written launcher lines (later) |
| Docs table | `cargo xtask switches` writes `docs/switches.md`; `--check` fails when it is stale | nothing exists today |
| Frame-line text | "live perf switches" line iterates the registry | `perf::line` over `ALL` |
| Not-yet-declared variables | the scanner also lists every env-read `VICTORY_*` literal without a declaration into `docs/switches-unregistered.txt`; a test lets that count only go down | the ~600 unlisted names |

Safety rules enforced by the registry, with tests:

| Rule | Mechanism |
|---|---|
| The lists row never steps to 512 | `late_wait_lists` values: 16 Safe, 32 Safe, 256 Test (preset `fast` only: rare stretched meshes), 64 Locked (stretches), 512 Locked (title crash). Menu stepping walks **Safe values only**. Test: for every switch, no stepping sequence contains a Locked value; plus the named case |
| Locked values | port only, dev build only, `set_switch` with `force: true`; refused with the reason otherwise. `VICTORY_LATE_WAIT_LISTS_UNLOCK` keeps working as the dev gate |
| `alt` | not a value any more: a separate "A/B alternate (20 s)" action on a row in Dev builds, and `set_switch ... alt` on the port. Stepping never lands on it |
| Frame generation | declared once: `default: off`, `apply: LiveIf(ready)`, `visibility: Public`. Unset at launch = made ready but off; the menu, a preset (`smooth`, launcher argument `fg`) or the settings file switch it on. The branch difference of D7 disappears |
| `fast` | a preset: `late_wait_lists=256, wrote_parts=1, fence_narrow=1`, launcher argument `fast`, marked Test with its one-line warning; applicable live and removable live (back to the three defaults) |

### 2.2 Drawn in the game's own frame (so game capture records it)

Present path today (read, `host.rs:15376-15626`): title frame (+ interface plane on Series S, blended by `compose`) is copied or composed into the swap chain's back buffer; the F3 box is copied on top (`15531-15532`); barrier to PRESENT; the list is executed (directly, or sent ahead on the line); `streamline::present_begins` gives frame generation its markers, constants and tags (`15610-15617`); `swap_chain.Present` (`15620`). DLSS Super Resolution runs much earlier, inside the title's own command list (`control.rs:35-42`). Frame generation's extra frames are made **inside** `Present` by Streamline's proxy swap chain.

| Design point | Decision |
|---|---|
| Where it is drawn | In the present list, at the place of today's `panel.draw` (`host.rs:15531`): **after** the title's frame and interface plane are in the back buffer, so after upscaling and composition, **immediately before** the barrier to PRESENT. One code path for both the direct and the sent-ahead present list |
| "After frame generation" | **Not reachable** with the way we use Streamline: generated frames are produced and shown inside the proxy's `Present`; there is no draw hook after them (read: `streamline.rs` uses tags and options only). So the menu goes in **before** `Present` and is protected by the interface tags instead (next rows) |
| FG on, two planes (Series S) | Frame generation already gets "colour without interface" = the scene and "interface colour + alpha" = the interface plane (`streamline.rs:1915-1949`). The menu box is copied with alpha 1 into the back-buffer-sized converted interface plane too (`ui_plane`, the ring of 4 RGBA8 textures, `streamline.rs:1610-1637`). While the menu or HUD is shown and FG is on, the present uses the converted plane (`scaled`), never the title's own resource (`premul`), because we must not write into the title's texture |
| FG on, one plane (Series X) | Frame generation gets the interface-free copy taken before the title's interface (`hudless`, `streamline.rs:1950-1957`). The menu is only in the back buffer, so it differs from that copy exactly like the title's HUD does and is treated as interface |
| FG on, no tag available (`framegen_ui=off`, hudless missing) | The box is opaque and identical in both real frames; expected stable inside, possible shimmer on its edge over moving scenery. Fallback if the game check shows it: while the **interactive** menu is open, ask frame generation off and restore on close (never for the passive HUD). **Assumed, needs the stage 3a game check** |
| Doubling | none: `enable_user_interface_recomposition` stays off (`streamline/abi.rs:491`), so the interface is not drawn a second time by frame generation |
| How it is drawn | The panel's proven method: a CPU-painted picture in a ring of upload buffers, one `CopyResource` into a card buffer when the picture changed, one `CopyTextureRegion` onto the back buffer per frame (`panel.rs:353-425`). Opaque box, so no blend pipeline and no render-target state change. Colours per back-buffer format as `panel::colours` (RGBA8, BGRA8, RGB10A2, RGBA16F). A larger glyph set than the 5x7 capitals is needed (lower case, arrows) |
| Who paints | The menu thread paints the picture when a row or number changes and hands it over (generation counter + the upload ring). The presenting thread never formats text (today `panel.frame` does, `panel.rs:318-349`) |
| No extra top-level window | The `VIctoryModMenu` popup and the frame-time overlay popup are removed in stage 3a. No window, so nothing can take the foreground |
| On-screen counters | The frame-time readout, pinned switch rows and the F3 numbers become HUD lines of the same painter, in release builds too. Everything OBS should record is in the back buffer |
| `capture_frames` | keeps reading back **before** the menu is drawn (agents' frame comparisons stay clean); new optional `overlay: true` reads after |
| Frame recorder | the draw is wrapped in `replay::record::unrecorded()` as the panel's is (`panel.rs:366`) |
| OBS with FG | The hook sits on the real swap chain's Present, which Streamline calls for real and generated frames, so both are recorded with the menu in them. **Assumed; first item of the 3a game check** |

Cost per frame (estimates until measured; the panel already times itself, `panel.rs:289-290`, `423`, and the menu footer will show the same counter):

| State | Presenting thread | GPU |
|---|---|---|
| Hidden, HUD off | one atomic load | nothing |
| Shown, nothing changed | record one `CopyTextureRegion` (a few microseconds, estimate) | copy of the box: a 480x600 box is 1.2 MB of RGBA8 per frame (tens of microseconds, estimate) |
| Shown, picture changed (key press, or numbers at 2 Hz) | + one 1.2 MB memcpy into the upload ring (about 0.1 ms, estimate), + one `CopyResource` | + one buffer copy |
| With FG and a converted interface plane | + one more `CopyTextureRegion` and two barriers | + the same box again |

### 2.3 Input model: two explicit modes, and exact cursor rules

Principle: the overlay never owns focus. It only **claims keys** from the input poll. `gameinput::cursor` stays the single owner of capture, clip and raw input.

| Mode | Shown | Title receives | Menu receives | Cursor clip / raw input / capture |
|---|---|---|---|---|
| Hidden | nothing | everything | only the toggle hotkeys | untouched |
| **Passive** (HUD: counters, pinned rows; toggled by F6) | yes | **everything**, including mouse lock and all keys | only the toggle hotkeys | untouched |
| **Interactive** (F8 toggles; option `hold`: only while F8 is held) | yes, with the row cursor | everything **except the claimed navigation keys**: Up, Down, Left, Right, Enter, Backspace, PgUp, PgDn (or a numpad set, user choice). WASD, mouse motion, mouse buttons and the pad keep driving the car | the claimed keys, as edges | untouched |
| Interactive, text entry (filter box, a number, a rebind prompt) | yes | pad and mouse; the **keyboard reads as no keys down** until Enter/Esc | every key (a rebind prompt also takes one mouse button) | untouched |

Exact rules:

| # | Rule |
|---|---|
| R1 | The overlay code never calls `SetForegroundWindow`, `SetFocus`, `ClipCursor`, `ShowCursor`, `SetCapture` or `RegisterRawInputDevices`. A test greps the menu modules for these names |
| R2 | `focused()` no longer has a menu case: there is no menu window. Capture and clip change only for the reasons they have today without a menu: real focus loss, F9, the title's own pause/map, the release key |
| R3 | Claims are a 256-bit set of virtual keys published by the menu (atomics). The key poll removes claimed keys from what the title sees and sends their press edges to the menu (`gameinput.rs:1848-1862` is the one place) |
| R4 | A key that is down when it becomes claimed reads as released for the title from that poll on. A key that is still down when its claim ends is not delivered until it has been released once (the rule `swallowed` already applies to the click that captures, `gameinput.rs:1884-1891`). So Enter on a row never also presses A in the game |
| R5 | Host hotkeys (F6, F8, and the existing F3, F7, F9, brackets) are permanent claims: the title never sees them (fixes D12). Declared in the registry, rebindable, listed by the port |
| R6 | Mouse: the menu is keyboard-driven. Mouse deltas and buttons always go to the title while it is captured. No mode frees the cursor |
| R7 | The pad always goes to the title. (Pad navigation of the menu, if wanted later, is a claimed chord and the same rules R3-R4) |
| R8 | Port keys (`press_keys`) keep bypassing focus and claims, as today |
| R9 | Contract check: in every mode the title is in state A of section 0 (focus, readings unchanged) for every device and key that is not claimed, and a claimed key is simply "not pressed", which is a legal reading. State B is never produced by the menu |

### 2.4 Layout

| Element | Design |
|---|---|
| Frame | one box, left side: header (page path, build), 3 number lines (fps, ms, preparing, GPU wait, VRAM), row list, detail line, key hints |
| Root | Favourites, Changed from default (count), Presets, then the registry categories: Game, Player, Graphics, Frame pacing, Controls, HUD, and (Tester/Dev only) Copies, Guards, Pipelines, Streaming, Debug |
| Row | `name   value   [badge]`; badges: `restart` (Launch), `new objects` (LiveNew), `test` (Test value active), `!` (changed from default) |
| Stepping | Left/Right steps Safe values; Enter on a numeric row opens text entry; Backspace = back; a row with a Launch switch queues the value for the next start (Dev builds) |
| Detail line | the switch's `help`, its env name, default, and its `shows` counters: value now and the mean since the last change |
| Filter | `/` opens text entry; rows of all categories whose name, env or help contains the text |
| Favourites | `F` on a row; kept in the settings file; also the rows the passive HUD can pin (`P`) |
| Changed view | every switch not at its default, with "reset this" and "reset all" |
| Presets | `quality` (frame generation off), `smooth` (frame generation 2x), `fast` (Test, warning line), `rt` (needs a relaunch: shows the launcher argument); each lists what it will change before it is applied |
| Unsafe marking | Test values are shown with their reason and need a second Enter; Locked values are not shown |
| Actions | same rows, `run` on Enter; greyed with the reason from `available()` (no text-prefix test) |

### 2.5 Persistence

| Item | Design |
|---|---|
| File | `victory-settings.toml` at the path of `VICTORY_MOD_SETTINGS` (default beside the exe); sections `[switches]`, `[favourites]`, `[hud]`, `[hotkeys]`; written with `toml_edit` (already a dependency) to a temp file and renamed, 1 s after the last change |
| What is kept | only switches with `persist` (Public ones: graphics, frame generation, HUD, input) and only when not at default. Tester/Dev switches are kept only in dev builds and only when marked "keep" in the menu |
| Order at launch | built-in default, then presets from launcher arguments, then the settings file, then an **explicit environment variable (wins)**, then live changes |
| Measured runs | `VICTORY_SETTINGS=0` ignores the file. The A/B runner sets it, so "A0 = all switches off" (STRUCTURE-PLAN 3.2 step 6) stays true whatever the user saved |
| Export | "Export launcher settings" becomes `victory switches --cmd` over all changed switches (fixes D9) |
| Spots, bindings | stay where they are (`mod-menu-spots.txt`, `victory.toml [controls]`) |

### 2.6 Public release vs dev builds

| | Public release | Dev / tester build (`VICTORY_MENU_DEV=1` or the diagnostics feature) |
|---|---|---|
| Categories | Game, Player (if hooks), Graphics, Frame pacing, Controls, HUD, Presets, Favourites, Changed | all |
| Switches shown | `visibility: Public` (about 15: frame generation, DLSS mode, frame cap, ambient, reflection misses, HUD lines, mouse settings ...) | all, Launch ones as queued-for-restart rows |
| Values | Safe only; `fast` preset with its warning | Safe + Test; Locked through the port with `force` |
| A/B alternate, memory, capture | hidden | shown |
| Control port | lists **everything** with its `visibility` and `safety` (agents need it); writes follow the same safety rules | same |

---

## 3. STAGES

| Stage | Content | Switch | Tests (no game unless said) | Effort (agent hours) | Risks |
|---|---|---|---|---|---|
| **1** registry + generated lists, old window draws from it | `crate::switches` types; build-script index; the 74 `Live` statics picked up **unedited**; 20 `Custom` wrappers around today's parse/apply/text functions; `SWITCHES` and `perf::ALL` become generated views with the **old order frozen** from a golden file (new switches after, by name); port v4 fields added beside v3; `xtask switches` docs + unregistered list | none (pure refactor) | (a) golden `tests/golden/switches-9d.tsv`: every one of the 94 exists with the same name, env, choices in the same order, default, and position; (b) `list_switches` JSON equals a golden taken from batch9d; (c) the "live perf switches" frame-line text equals golden; (d) existing 48 modmenu tests unchanged and green; (e) index count = count of declarations in source; (f) no stepping sequence reaches a Locked value | **5-7** (about 600 changed lines, mostly mechanical) | scanner misses a declaration that is not at column 0 (build fails loudly, by rule); order drift (golden catches); other branches' tail edits to the two arrays conflict once at integration (see below) |
| **2** input model | claims set + edges in the key poll; rules R1-R9; the old window shown with `SW_SHOWNOACTIVATE` + `WS_EX_NOACTIVATE`, never activated, driven by claimed keys; EDIT control and rebind prompt replaced by claimed text entry; host hotkeys claimed | live `menu_input` 0 = old (takes focus), 1 = claims; default 0 until judged | unit: cursor state machine with a fake port: three menu toggles while focused give zero `release` and zero `ClipCursor(null)`; claim filter and release-once rule (R3, R4); two-states property: for a random key/pad/mouse sequence with the menu toggling, the title's readings equal the no-menu readings on every unclaimed input; native window test: after `toggle` the foreground window is not the menu. **Game check (one 5 min run, stacked with 3a)**: drive, F8 open/close 3 times, step 2 switches; answer = log has no "mouse cursor released" between the menu's open and close lines, and W stays held (speed keeps rising in the seat/position lines) | **3-5** | a title-side reaction to F8 no longer arriving (it never should have); keyboards that ghost arrow keys with WASD (numpad set as option) |
| **3a** in-frame painter | glyph set, picture hand-over, draw at `host.rs:15531` in release builds, interface-plane copy under frame generation, HUD lines (frame time, pinned rows), popup windows removed | live `menu_draw` = window / frame; default window until judged | unit: painter golden pictures per back-buffer format; box inside both extents; picture generation changes only on change; `unrecorded` guard; with a fake presenter the hidden path records zero commands. **Game check (same run as stage 2, plus one FG pair)**: OBS game capture shows menu and HUD; frame generation off and on 2x on Series S and X: box stable on generated frames; frame-line cost of the draw (the self-timing counter) hidden and shown | **6-8** | frame generation edge shimmer when no interface tag (fallback in 2.2); HDR formats' colours; a present list sent ahead holds the upload ring one frame longer (ring of 4 as the panel) |
| **3b** new layout | registry-driven tree, filter, favourites, changed view, presets, safety marks, detail pane with `shows` counters, settings file, public/dev split, port actions and presets, `server.py` generated text; `Change`, `Action` switch arms, `Settings`, hand lists deleted | `menu_layout` old / new (old removed one batch after the flip) | every menu row resolves to a registry switch or action that the port also lists (the "port can do everything" rule as a test); settings round trip and precedence (env wins, `VICTORY_SETTINGS=0`); FG default off with DLSS on; `fast` preset apply/remove restores the three defaults; lists row cannot show 64/512 | **8-10** | scope creep; public/dev classification of 94 switches needs one review by MAX |

Total about 22-30 agent hours, two game runs (one stacked run for 2 + 3a, one FG/OBS pair), no run for stages 1 and 3b beyond a normal batch run.

### 3.1 How it lands in the one-combined-build flow (`W\STRUCTURE-PLAN.md` 3.2)

| Step of 3.2 | For this work |
|---|---|
| 1 branch, behind a switch, check mode | `wip/menu-registry`, `wip/menu-input`, `wip/menu-frame`, `wip/menu-layout` from `line/base`. Stage 1 has no switch: its "default off = byte-identical" proof is the golden set (a)-(c), which is also its check mode (old lists vs generated lists compared in a test). Stages 2, 3a, 3b each have a live switch, default = old path |
| 2 hand-back | switch table (`menu_input`, `menu_draw`, `menu_layout`: live, values, default), tests run, contract ids (input focus, section 0) |
| 3-4 merge one at a time, eject rule | **Stage 1 merges first and alone in its batch position**, because it removes the two arrays every other branch appends to. For the branches merged after it the conflict is always the same and trivial: drop the branch's added `ALL` / `SWITCHES` lines and length edits, keep its new `static X: Live` (the index picks it up). `cargo xtask switches migrate` does that edit, so it counts as a trivial conflict, not an eject. From then on a new switch touches one place and branches stop conflicting |
| 5 one release build | nothing special |
| 6 A0 + ABAB | A0 has `menu_input=0, menu_draw=window, menu_layout=old`: identical to BASELINE by construction. `menu_input` and `menu_draw` are judged by the checks in the table above, not by frame time; the draw's cost is read from its own counter with the menu hidden and shown. The runner sets `VICTORY_SETTINGS=0` |
| 7 defaults flip | after the user has judged the stacked run: `menu_input=1`, `menu_draw=frame`; one batch later `menu_layout=new` and the old window code is deleted |

### 3.2 Open points for MAX / the user

| # | Question | Default taken here |
|---|---|---|
| Q1 | Is the frame-generation choice remembered between launches, or must it be switched on every time? | remembered in the settings file (it is the user's own choice); `VICTORY_SETTINGS=0` for measured runs |
| Q2 | Navigation keys: arrows + Enter + Backspace (they are the D-pad and A in both layouts, claimed only while interactive) or numpad? | arrows, numpad as an option |
| Q3 | Opaque box or see-through? | opaque (simplest, safest with frame generation, readable in recordings) |
| Q4 | Which of the 94 are Public? | the Graphics page of today + frame cap + HUD + mouse settings; MAX reviews the list in stage 3b |

Not verified in this task: OBS hooking with Streamline's proxy, frame generation's handling of our box on generated frames, all cost figures in 2.2. They are the named answers of the stage 2 + 3a game run.
