# MAX-ABHARNESS-1 — start state, cutscene watch, background window, A/B runner

Branch `exp/max-abharness` (worktree `W\build-max-abharness`, from `exp/max-batch9d` 453b55735). Not pushed.
Exe: `victory-abharness.exe` (+pdb), lean release. sha256 and tip: see "Build" at the end.

## 1. Kit answer (GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`)

What a harness may rely on, in our words. A GDK title is a plain Win32 program. Its only launch input is its command
line (WinMain / GetCommandLine). It has no activation handler and no activation time-out. Protocol, file and invite
activations come only through events it registers for (XGameActivation*, XGameInviteRegisterForEvent), never as
launch arguments (life-cycle page "Launching"; XGameActivation.h). Suspend and resume arrive as callbacks to
RegisterAppStateChangeNotification, and the title must finish suspending within 1 s. Constrain and unconstrain arrive
through RegisterAppConstrainChangeNotification. A constrained title gets no user input ("Xbox Game Life Cycle":
states, transitions, time-out table). Input comes from GameInput as one ordered stream of readings. The newest reading
is always there, but history goes back only about 0.5 s. On console, input reaches only the focused app; an
unfocused app reads neutral values (input-fundamentals, "Application Focus").

So the kit says nothing about where the player starts, which scene plays, or what camera is used. Those are the
title's own state, so they belong in our mod layer. A harness must not rely on OS focus for input; our control-port
keys enter the title's own input path, which works without focus. A harness must also keep the title "Running"
(never constrained or suspended): `VICTORY_KEEP_ACTIVE=1` already does this, and background mode never constrains the
title. A key press must last at least one title input poll, so the F press is held 200 ms.

## 2. What is built

### 2a. Launch-time start state (`VICTORY_START_*`; all unset = off = the old behaviour)

| variable | meaning |
|---|---|
| `VICTORY_START_SPOT=x,y,z[,heading]` | player within `VICTORY_START_RADIUS` (2 m, 3-D) of the spot; heading is in radians, as `teleport` takes it |
| `VICTORY_START_CLOCK=hh[:mm]` | the title's clock, written as `time_of_day` writes it (needs `VICTORY_CONTROL_WRITE=1` and the clock line) |
| `VICTORY_START_ONFOOT=1` | out of any vehicle: F is pressed through the control port's key path, the route the user approved |
| `VICTORY_START_CAMERA=gameplay` | no cutscene camera and no script camera on screen; a script camera left on is handed back to the gameplay camera |
| `VICTORY_START_SKIP_CUTSCENE=1` / `2` | a playing cutscene is skipped through the title's own skip command (see 2b); `2` also first marks it skippable for its script |
| `VICTORY_START_TRIES` (6), `_SETTLE_MS` (2000), `_TIMEOUT_S` (300), `_MIN_DRAWS` (1000), `_RADIUS` (2) | bounds |

Driver: `crates/victory-core/src/start/driver.rs:258` (`Driver::step`). It is a pure state machine with 11 unit tests.
- Wait for the world: the player is valid, no pause or menu is up, and the frame line shows at least 1000 draws for 1 s.
- Then fix one thing at a time, re-checking before each step: skip the cutscene (asked every 1 s until the time-out),
  press F (every 2.5 s), teleport with a 60-frame hold (every 3 s), hand back the script camera (every 1.5 s), write
  the clock (every 2 s).
- Each kind of action is tried at most `TRIES` times.
- "Reached" means everything held for 2 s. After reached or gave up, the driver does nothing more.

The thread that runs it is `crates/victory-gpu/src/host/modmenu/start_state.rs:52` (observe) and `:81` (act). It starts
at the first frame line. One log line:
`start state reached in N ms (spot x,y,z at d m, seat none, camera follow, cutscene none (k skipped), clock 12:00; T s after the first frame line; F a, teleports b, camera hand-backs c, clock writes d, skips asked e)`.
If it fails: `start state NOT reached ...: <why>` (warn).
N is counted from the moment the world is shown; T is counted from the first frame line.

`get_stats` gains these fields (nothing is added when the start state and the watch are off):
- `start_state` (`pending`/`waiting`/`working`/`settling`/`reached`/`gave_up`/`refused`)
- `start_ms`, `start_launch_ms`, `start_tries`, `start_camera`, `start_detail`
- `seat`, `paused`
- with the watch on: `cutscene` (0/1), `cutscene_known`, `cutscenes_seen`, `cutscene_skips`, `cutscene_skip_asks`,
  `camera_hand_backs`, `script_camera`, and while one plays `cutscene_scene`, `cutscene_time_s`,
  `cutscene_duration_s`, `cutscene_skippable`
- with background mode: `window_mode`, `presents`, `presents_occluded`

**Scripts wait for `start_state == "reached"`, not for a draw count.**

### 2b. Signals used (file:line)

- **Player valid and position:** the existing title-thread tick, which reads the ped through FindLocalPlayer and
  `CPed+0x70` (`crates/victory-loader/src/teleport.rs:217`, `set_live_pos`).
- **Seat and pause:** the existing pure-memory read `mousehook::vehicle_seat` (`crates/victory-hle/src/mousehook.rs:694`,
  the same code behind the log's `vehicle seat state changed seat=`) and `is_menu_or_paused` (`:424`). These are
  registered for the start state at `:724`/`:759`, only when a start state is asked for. "Paused" counts as not on
  foot, because the seat reads None while a menu is up.
- **Cutscene playing** — `crates/victory-loader/src/teleport/gameplay/cutscene.rs`:
  - (1) Every tick, the three camera directors that show animated scenes: render state at +0x258 is not 3, and the
    suspended byte at +0x25e is 0 (`rendering` `:169`).
  - (2) Every 10 ticks, and whenever (1) fires or a skip is asked: the anim-scene manager walk under the manager's
    reader lock (`scenes` `:193`). This is the same walk as **the title's own "is a cutscene running" query at
    image+0x3145333**, which we disassembled: a scene in state 6–9 whose definition has flag 0x40 at +0x158. We
    widen it to definitions with the skippable flag 4.
  - It counts as over after 500 ms with neither sign (`crates/victory-core/src/start/scene.rs`), so a cut between
    two cameras is not counted as an end.
  - Log lines `cutscene playing (scene, time, duration, skippable)` and `cutscene over (ms, skipped)` (`:376`/`:378`).
- **Skip:** the title's own skip command, the one the mission scripts run when the player holds skip
  (`AnimScene_TriggerSkipById`, image+0x31602A0). It is used only after the title's can-skip command (image+0x3160340)
  says yes. We disassembled that command: it checks scene+0x49 & 0x18, then script-skippable +0x496 & 0x20,
  definition +0x158 & 4, and the last 2 s via +0x480. `skip` is at `:294`. Skips are counted (`cutscene_skips`).
- **Camera:** "cutscene" = (1) above. "script" = the script camera director's render state is not 3. Hand-back is
  done through the base director's StopRendering(dir, 0, 1) (`release_camera` `:329`). "follow" = the follow
  camera's auto-center update was seen in the last 1.5 s (the existing hook `mousehook.rs:275`,
  `victory_core::camera::observed().seq`). "unverified" = none of these.
- **Address source:** the VIper 4d25e17d same-build layout (GPL-3.0-or-later), the same source the menu trainer uses.
  - 11 sites and 20 offsets are added to the local `mod-addresses.local.txt` (W and Mangrove copies; never committed;
    backups in the scratchpad `addr-backup\`).
  - The data globals are taken from the checked rip-relative instruction (`rip_global` `:85`).
  - Missing lines make the watch report `cutscene_known: false` and the start state report "cutscene unverified".
  - Checked without the game: `python -I W\tools-ab\check_addresses.py <address file> <title exe>` gives
    **49 sites match, 0 bad** (all menu lines included).

### 2c. Pinned save (the cheapest start state; checked first, as the user asked)

- The title's saves live in our runtime's data folder `VICTORY_DATA_DIR`. Today that is
  `freezerun...\bvh-runs\data-9376\7952987A\saves\...\SARC0015~...\v1503\{0,1,manifest}`: plain files, about 600 KB.
  The launcher already backs them up each launch.
- They can be copied fresh for every run, like the exe: ab.py `"pinned_save": "<folder>"` copies the folder (minus
  `temp\`, dumps and crash logs) to `bvh-runs\data-ab-<name>-<ts>`. That copy becomes the run's `VICTORY_DATA_DIR`,
  and the tree's sha256 goes into each ledger row.
- **This is the default path once a pinned save exists.** The memory-writing start state stays on as the check and
  fallback; it acts only on what does not already hold.
- **No such save exists yet.** Today's save is the rig free-roam save, which loaded in a car once.
- Whether a save brings back the exact spot, on foot, with no mission or cutscene can only be seen in a run.
- To make one: run `exp-abharness-selfcheck.json` with `--keep-open`. After "start state reached", let the title
  autosave (its saves version on its own), close it, then run `python -I ab.py --pin-save <that run's data-ab
  folder> shopfront`. Point `"pinned_save"` at `W\saves-pinned\shopfront`, and check the next run's `start_tries`:
  0 F presses and 0 teleports means the save alone did it.

### 2d. Background run mode (`VICTORY_WINDOW=background`; unset/`visible` = today's window)

The title's top-level window is created with no activation (WS_EX_NOACTIVATE) and is never topmost:
WS_WINDOWPOSCHANGING forces NOACTIVATE and drops TOPMOST, and WM_MOUSEACTIVATE answers no-activate. **Fix round 1:**
it no longer uses WS_EX_TOOLWINDOW, because OBS's window search skips tool windows and recordings were black (see
MAX-RECORDING-1.md 8.1). Its taskbar button is removed instead with the shell's ITaskbarList::DeleteTab, called on
a thread of ours at creation, again 0.5–60 s later, and on each WM_SHOWWINDOW; the hle test checks that the call
succeeds. Side effect: a cloaked window stays out of Alt-Tab, but `background:offscreen` can appear there.
It stays shown, but out of sight. `background` = `background:cloak` (DWM cloak); `background:offscreen` places it past
the right edge of the virtual screen. See `crates/victory-hle/src/modules/lifecycle.rs:331`.

Other effects:
- No raw mouse is registered.
- The cursor is never clipped: clipping only ever happens for a focused window, and this one is never focused.
- Desktop keys never reach the title: keys are read only while our window is the foreground window, and a
  background window never becomes the foreground window. A connected controller is not read (see below).
- The process's audio sessions are muted on every output (`crates/victory-gpu/src/background.rs`).
- Every Present result is counted. After 600 presents, one line: `window mode background: presents not occluded |
  OCCLUDED (mode, presents, occluded, per_s)`; also `window_mode`/`presents`/`presents_occluded` in get_stats.
- Harness input still works: press_keys and the start state go through the title's own input path, and teleport
  goes through the tick.

**Probe on this PC** (no game; invisible windows only; flip-discard, sync 0, as the exe presents):

| window (WS_EX_NOACTIVATE + TOOLWINDOW, 640x360; the shipped mode no longer uses TOOLWINDOW) | presents/s | occluded | foreground |
|---|---|---|---|
| cloaked, on screen, shown no-activate (**default**) | 14,952 | 0 / 29,905 | no |
| off screen, shown no-activate | 13,755 | 0 / 27,511 | no |
| off screen + cloaked | 11,887 | 0 / 23,774 | no |
| never shown (hidden) | 11,520 | 0 / 23,041 | no |
| minimized, no-activate | 9,282 | 0 / 18,564 | no |

On this PC (Windows 11 26200, RTX 5080), no mode made Present return DXGI_STATUS_OCCLUDED or throttled it; the rate
differences are run-order noise for empty frames. Cloak is the default: the window keeps its normal size and place,
IsWindowVisible stays true, and nothing can be seen or clicked. The probe cannot show whether Windows gives a
non-foreground process less GPU or CPU priority with real load. That is what the in-game visible-vs-background check
in the test plan is for. The probe source is in the scratchpad `bgprobe\`; it is not in the repo.

Controllers: in background mode a connected XInput pad is not read and gets no rumble. The title reads the stand-in
pad of the keys instead, and that includes the control port's keys.

**What the user still notices:** GPU and CPU load (fans, heat, a slower desktop), VRAM and RAM in use, and the
process in Task Manager. They do not get a window, a taskbar button, focus changes, a clipped cursor, sound, or the
game taking their keys or mouse.

### 2e. The runner `W\tools-ab\ab.py` (python -I)

One experiment file (JSON or TOML) — see `W\tools-ab\exp-abharness-selfcheck.json`. Fields:

| field | meaning |
|---|---|
| `name` | run name |
| `folder` | rig play-coolfox |
| `launcher`, `exe` | base launcher and exe |
| `launch_args`, `game_dir` | arguments to the launcher, default `["s","-","-","auto"]`: "auto" makes the launcher press the menu keys, and without it the title waits at its menu; the game folder |
| `launch` | `{VICTORY_*: value}` written into the per-run launcher copy before its EXE line, so the line-10 wipe cannot drop them |
| `spot`, `clock`, `on_foot`, `camera`, `skip_cutscene` | become `VICTORY_START_*` |
| `background` | becomes `VICTORY_WINDOW=background` |
| `pinned_save` | see 2c |
| `phases` `[{name, switches, seconds}]` + `repeat` | ABAB |
| `warmup_s`, `discard_s`, `teleport_each_phase`, `walk_ms` | timing and placement per phase |
| `metrics` | get_stats names plus `us_per_draw` |
| `stop` | `max_minutes`, `start_timeout_s`, `on_cutscene` mark/abort, `on_gave_up`, `min_draws`, `max_sample_ms`, `min_samples`, `close` |
| `branch`, `notes` | for the ledger |

What a run does:
- Refuses on GAME-LOCK, a running game exe, or C: < 20 GB. Waits for BUILD-HOLD and cargo/rustc.
- Takes GAME-LOCK. Makes a fresh byte copy of the exe (`victory-t-<name>.exe` + pdb) and a per-run launcher copy
  (line endings kept).
- Waits for `start_state reached`, then samples one row per frame line. Samples taken while a cutscene plays, with
  too few draws, or over max ms are dropped and counted.
- Honours STOP-RUN (consumes it). Closes only its own process tree and exe name, then frees GAME-LOCK and deletes the
  copies.
- Appends one row per phase to `W\ledger\runs.jsonl`: date, experiment, exe, exe_sha256, branch, launch, start_vars,
  switches, spot, background, pinned_save(+sha), phase, repeat, samples, dropped, metrics (mean/median/p95/min/max per
  metric + us_per_draw_of_means + fps), run_dir, start (state, ms, detail), flags, notes.
- `--dry-run` prints the checks, the exe sha256, the launcher lines and the plan, and writes nothing.
- `--self-test` runs the whole thing against a fake control port and a stand-in process: launcher LF/CRLF, refusals,
  an ABAB run with ledger rows, the lock released, the copies deleted, STOP-RUN mid-run, cutscene mark/abort, pinned
  save copy, background line. It ends **SELF-TEST PASSED**.
- `--keep-open` leaves the game open (GAME-LOCK stays). `--pin-save DATA_DIR NAME`.

### 2f. MCP tools (W\tools-victory\victory-mcp\server.py)

server.py v1.2.0: 25 tools. The old ones keep working, and `launch_session` now also refuses while GAME-LOCK is
held. **New tools appear only after the server restarts: in Claude Code, `/mcp`, then reconnect `victory` (or
restart the session).** Tests: `python -I -B W\tools-victory\victory-mcp\test_server.py` gives 25 OK (7 new, with
log-line fixtures copied from the 11-30 runs).

- **launch**(launcher, exe, switches{VICTORY_*}, spot, clock, on_foot, camera, skip_cutscene, background,
  pinned_save, launch_args, game_dir, name, branch, notes, user_watched)
  - Goes through ab.py: a fresh exe copy, then a per-run launcher with the switches and start state written before
    its EXE line, then GAME-LOCK is taken.
  - Refuses, and names the holder, while GAME-LOCK or BUILD-HOLD is held, a game or cargo/rustc runs, or C: is under
    20 GB.
- **wait_ready**(timeout_s) blocks until the start state is reached, gave up, was refused, the game exited,
  STOP-RUN appeared, or the time-out passed. It returns start_ms, detail, camera, cutscene and seat.
- **set_switches**({name: value}) flips several switches at once and returns old and new for each.
- **get_frame**(frames, counters[prefixes]) parses the newest frame line(s): ms, fps, draws, us/draw, preparing,
  copies ms+MB, copy-back ms+MB, GPU ms and more. For each prefix (e.g. "stretch route L", "block gate per frame",
  "preparing split") it returns the newest matching line raw plus its numbers. Dense lines come out with some
  generic names, so read the raw text for those.
- **run_phases**(phases, repeat, discard_s, metrics, spot, ...) runs ABAB on the open session through ab.py's phase
  code and returns per-phase means and medians plus the difference to the first phase. Rows go to
  `W\ledger\runs.jsonl`.
- **game_state**() returns cutscene, seat, camera and the start-state fields. It is read-only: a skip happens only
  at launch through `VICTORY_START_SKIP_CUTSCENE`, because there is no "skip now" port command.
- **stop**(force) closes the game politely (taskkill without /F, 10 s), then kills it. It frees GAME-LOCK only if
  the lock is ours and deletes the copies. A `user_watched` session needs `force`.
- **lock_status**() shows GAME-LOCK, BUILD-HOLD and STOP-RUN, the game/cargo/rustc processes, and C: free space.
- **ledger_query**(exe_sha256, exe, branch, experiment, switches, grep) returns ledger rows plus the WORKBOARD.md
  lines that name the switches, so you can see whether a config was already judged.

How the server behaves:
- The session is saved in `W\ledger\mcp-session.json`, and a restarted server picks it up again.
- A watcher acts on STOP-RUN every 2 s, but never closes a `user_watched` session; in that case STOP-RUN is left in
  place.
- When the game exits on its own, the watcher frees our GAME-LOCK.
- run_phases and wait_ready block while they run. If the client times them out, raise `MCP_TOOL_TIMEOUT`.
- Untested on the real game: the polite close, the leftover sweep, background mode and the pinned-save copy.

## 2g. Fix round 1 (after runs 20261130-152349 and -153353)

1. **Title menu.** Run 152349 had `launch_args ["s"]` with no "auto", so the title sat at its menu (617 fps, 11
   draws) until the 420 s time-out.
   - "auto" is now the default in ab.py and in the MCP launch tool, and all experiment files carry it.
   - The start state gives up after `VICTORY_START_MENU_S` (120 s). The clock starts after the last scripted key
     (`VICTORY_KEYS`), or at the first frame line when there are no keys. The message is `still at the title menu
     (draws < 1000 for 120 s, player not seen); no scripted menu keys (the launcher's 4th argument auto)`.
     Driver test: `sitting_at_the_title_menu_gives_up_after_menu_ms`.
   - ab.py's dry-run warns when the 4th argument is missing.
2. **Cutscene watch off.** The cause was `scene_read_unlock`: the function holds a `mov rax, gs:[0x58]` at +16.
   victory-loader's tls.rs rewrites every such read at load, so the running image never matches the file's bytes
   past +15. The disk file still matched, which is why check_addresses passed.
   - Fix: the line checks only the first 16 bytes. It is the same function, and the hash, rva and build are still
     checked.
   - Every mismatching line is now kept with the bytes found and logged (`local address line does not match the
     running title ... expected ... found ...`). The cutscene warning lists them.
   - `check_addresses.py` now flags any line whose bytes include a gs:[0x58] read (it flags the old line at +16).
     Result: 53/53 sites match.
3. **Resolution.**
   - get_stats now has: `render_size`, `upscaled_size` (the last upscale the title asked for, DLSS or its own),
     `swap_chain_size`, `render_scale`, `console`, `dlss_mode`, `framegen_shown_per_frame`, `framegen_asked`.
   - The reached and NOT-reached lines end with `render WxH -> upscaled WxH (scale s), swap chain WxH, <console>, DLSS
     <mode>, frame generation off|on (Nx)`.
   - MCP get_frame returns them as `picture`.
   - Source: `crates/victory-gpu/src/picture.rs`.
4. **Recording** (MAX-RECORDING-1.md section 6; tools-rec was not edited).
   - ab.py: `"record": true` (default false) runs `rec.py start --run <run folder> --exe <exe copy>` after
     `start_state == "reached"`, before the warm-up (timeout 90 s). It runs `rec.py stop` (timeout 120 s) inside
     close(), before the game is closed, whatever ended the run.
   - A recorder failure is logged and the run goes on.
   - Ledger rows carry `recording` and `record` {run_id, file, hooked, warnings, stop stats}.
   - Phases with `"record": "on"/"off"` switch it at the phase start, only for the cost check.
   - MCP: `launch(record=true)` starts recording when wait_ready sees reached. `stop` and `stop_session` stop the
     recorder first. Thin tools: `record_start/stop/status/keep/list`.
5. **A/A drift (run 153353) and camera hold.** The user's cause: the title's idle cinematic camera starts when no
   input comes in.
   - **Detection** uses the title's own commands GET_GAMEPLAY_CAM_COORD (image+0x3cd1e40) and
     GET_FINAL_RENDERED_CAM_COORD (image+0x3cd2f10). Both were checked in the exe together with their own hash
     stores (`movabs rcx, <hash>` at +0x4a), and they take the script lock as the title's scripts do. They are read
     every 5 ticks.
   - When the frame's camera is more than 0.5 m from the gameplay camera, another camera draws it. get_stats
     `camera` is `follow` / `cinematic` / `script` / `cutscene` / `unverified`, plus `camera_gap_m`.
   - **No clean way to reset the title's idle timer was found.** Neither the VIper layout nor our code has the idle
     camera's state or timer. In this build the commands are hashed differently (e.g. PLAYER_PED_ID), so a known
     "invalidate idle cam" command cannot be found by hash.
   - So the **fallback is a minimal input at a fixed cadence**. Fix round 1 used LShift, and that was wrong: LShift
     is pad A in our own on-foot layout (controls.rs `ON_FOOT`), i.e. jump/climb, and in the idle A/A run of exe
     c00daf97 the player jumped onto a car. **Replaced in fix round 2**: see 2h.
   - `VICTORY_START_CAMERA=gameplay` now means "gameplay camera for the whole run" (`Holder`,
     `crates/victory-core/src/start/driver.rs`, after reached).
   - get_stats adds `camera_hand_backs` and `camera_keepalive_presses`.
   - ab.py records `camera` per sample. Samples not on the follow camera are left out and counted
     (`dropped.camera`). Each row adds `camera` {kind: samples}, `camera_hand_backs` and `camera_keepalive_presses`
     (deltas over the phase), and a flag when samples were dropped.
6. **Run analysis** (ab.py `analyze`, also in MCP run_phases). It is an extra ledger row with `kind: "analysis"`.
   - Each arm (phase name) gets: raw ms, draws_mean, us/draw, and **ms at matched draws**. The fit is
     ms = a_arm + b·draws, with one slope inside the arms over all samples. Each arm is read at the run's median draw
     count, with a 95 % interval from a bootstrap that resamples phases, then samples inside them.
   - Each arm is compared against the first: difference, interval, **noise floor** (the interval's half-width, ms
     and %), and a verdict: `resolved win`, `resolved loss`, or `within noise (needs N more repeats)`.
   - **Drift**: the slope of ms and of draws over time per arm and over the run. It is flagged above 3 % (ms) or
     5 % (draws) across the span.
   - Phase rows now carry `samples_raw` [t, ms, draws] for re-analysis.
   - Self-test on synthetic samples (draws 6500→5000, ms = 12 + 0.0045·draws, B 3 % faster, ABAB x4 x 25): B
     comes out −3.3 %, "resolved win"; the draw drift is flagged; the slope is found (4.4 vs 4.5 ms per 1000 draws).
     The A/A version comes out "within noise" with a floor of about 0.5 %.
7. **Defaults** (ab.py): `repeat` 4. `walk_ms` 500 with `teleport_each_phase`, as route.py did (teleport back, W
   500 ms, 1.2 s settle, only on foot). **Not tried in the game.** With the camera hold the walk may not be needed;
   the A/A run below shows that.
   - `exp-ab-template.json` is ABAB x4 at 25 s with teleport + walk.
   - The A/A self-check (and the two window files) is 4 x 40 s with no input but the keep-alive.

## 2h. Fix round 2: the camera keep-alive no longer moves the player

- **What it is now.** `VICTORY_CAMERA_KEEP=look[:<s>[:<deflection>[:<reads>]]]`, default `look:8:0.3:3`. It is
  a **camera-stick nudge** in our own input layer.
  - The deflection is added to the right stick x of the pad the title reads (`gameinput.rs` `publish` →
    `nudge_pad`; the plan is `crates/victory-core/src/start/nudge.rs`).
  - Sequence: +0.3 for 3 title pad reads, nothing for 3 reads, then −0.3 for 3 reads. The first direction
    alternates on each keep-alive.
  - It is counted in the title's own reads, not in time, so both halves see the same frames. Without our controls
    layer, host polls are counted instead.
  - Only the camera stick is touched: left stick, buttons and triggers are not.
  - To the title it looks like a player touching the camera stick, which is what its idle timer should count.
  - The cadence is the same in every phase.
- **Heading restore.** About 300 ms after each nudge, if the follow camera's heading or pitch moved by more than
  0.1° from before the nudge, it is put back exactly through the mouse hook's look block (`camera::set`, the
  `set_camera` path). Counted in `camera_restores`.
- **Why 0.3.** It is just above the common pad dead zone of 0.24 (XInput's default). The title's own dead zone
  is unknown. The turn rate at 0.3 is about (0.3 − 0.24)/0.76 ≈ 8 % of full speed for 3 reads, a fraction of a
  degree, and it is undone.
- **Not verified in the game:** that this stops the idle camera. The A/A run (step 2b) answers it: the camera
  kinds per sample and the draw drift.
- **Keys** stay possible only as `key:<name>:<s>`, and never a bound key.
  - `KEEP_DENY` in `crates/victory-core/src/start.rs` lists them: movement, jump/climb, vehicle, attack/aim,
    weapons and the wheel, phone and d-pad, views, the camera keys IJKL, menus, digits, mouse buttons, and our own
    F7/F8/F9/[ ].
  - Tests in `controls` and `gameinput` check that every key of the on-foot and vehicle layouts and of the
    stand-in pad is on it.
  - The old form `LShift:8` is refused with the reason.
- **Logged and recorded:**
  - the reached line: keep-alive kind, count, hand-backs and restores;
  - get_stats: `camera_keepalive` (kind), `camera_keepalive_presses`, `camera_restores`, and `spot_dist_m` (the
    player's distance from the start spot, m);
  - ab.py per phase, in the log line and the row: `camera_keepalive`, presses and restores over the phase,
    `spot_dist_m` {max, mean}, the per-sample distance in `samples_raw` (4th field), and `dropped.moved` (samples
    past `stop.max_spot_dist_m`, 1 m, left out and flagged).
- **Batch 11.** The fix is one commit, `de2940889`, on top of 3c0d1eefe. `git merge-tree exp/max-batch11
  exp/max-abharness` merges cleanly, and it is the only commit exp/max-batch11 (bd6e9a9fc) lacks.

## 3. Test plan for MAX's first run (one game at a time; about 10 min)

1. `python -I W\tools-ab\ab.py W\tools-ab\exp-abharness-selfcheck.json --dry-run`: no refusals.
2. Run it (visible window). Answers wanted, in order:
   - (a) log `start state asked for` at the first frame line;
   - (b) `cutscene watch: scene manager, camera directors and the skip command found`;
   - (c) if the save spawns into a cutscene: `cutscene playing (scene ..., skippable ...)`, then `cutscene skip asked
     ... skipped=1`, then `cutscene over`. That proves the skip path. `cutscene_skippable` false with skips asked and
     0 done means the script had not yet offered the skip; try `VICTORY_START_SKIP_CUTSCENE=2` once;
   - (d) in a car: `start state: in a vehicle: F pressed` followed by `vehicle seat state changed seat=None`;
   - (e) `start state reached in N ms (...)`, with camera `follow` (or `unverified` if the follow hook saw nothing)
     and `dist` < 2 m;
   - (f) four A/A rows in the ledger. A vs A2 means should match within noise; that is the harness's own noise
     floor.
   - Stop as soon as (e) and two rows are in: create STOP-RUN.
2b. **A/A camera check** (fix round 1; exe c00daf97): `exp-abharness-selfcheck.json` = A/A 4 x 40 s with no
   input but the keep-alive, teleport and walk off. Pass if all of these hold:
   - the analysis row's run drift is within **5 % for draws and 3 % for ms**, with `drift_flagged` false;
   - `dropped.camera` is 0 (at most 2 % of samples) in every phase;
   - A vs A2 is "within noise" with a noise floor below about 1.5 %.

   Also read from the log: `camera check: ... found`, `cutscene watch: ... found` (no more `missing=1`), and the
   reached line's resolution part. **Since fix round 2 (exe 49ab2f50):**
   - The reached line ends with `camera keep-alive look nudge 0.30 x 3 reads each way, every 8 s: N so far, ...`.
   - Each phase row has `spot_dist_m` (max/mean) and `dropped.moved` = 0. Any sample with the player more than 1 m
     from the spot is left out and flagged.
   - `camera_restores` stays small. A heading put back after most nudges means the halves do not cancel (frame
     quantisation or stick acceleration).
   - If `camera` still shows `cinematic`, the nudge is below the title's dead zone. Raise the deflection, e.g.
     `launch: {"VICTORY_CAMERA_KEEP": "look:8:0.4:3"}`, and repeat. Never use a key from the deny list (2h).
3. Window validity (only after 2 and 2b pass; the user's eyes are not needed):
   - Run `exp-window-visible.json`, then `exp-window-background.json`: same exe, same spot, A/A.
   - Recording check in the same pair: set `"record": true` in both files. On each arm, `rec.py start` must say
     "capture has frames", and the background arm shows whether OBS hooks a cloaked window, which is untested. If it
     does not, retry the background arm with `launch: {"VICTORY_WINDOW": "background:offscreen"}`.
   - Compare ms/frame, us/draw, gpu_wait_ms, and presents a second (`presents` over time in get_stats; the frame
     line's fps).
   - The background line must say `presents not occluded`.
   - Background results count only if they match the visible arm within the A/A noise from step 2(f).
   - Runs the user watches stay visible.
4. Pinned save (optional, see 2c).

Judged history: none of these switches is new to WORKBOARD. VICTORY_START_*, VICTORY_WINDOW and
VICTORY_CUTSCENE_WATCH did not exist before. The A/A selfcheck changes no perf switch.

## Build

**Current (fix round 2):**
- Tip **de2940889** on `exp/max-abharness` (3c0d1eefe + the keep-alive fix). It merges cleanly into
  exp/max-batch11. Not pushed.
- `victory-abharness.exe` sha256 `49ab2f50a2ef7def5b0a4a544cc7d9ed18d112d15b2e2b9d141294bdd8bfb01e`.
- pdb sha256 `846cada5d2979f5997d8839a5ec882887aed2f5efe00307337a91f77b08468f6`.
- Both folders hold the same bytes. The launcher `Play-max-abharness.cmd` is unchanged.
- Tests (cargo through `tools\lock.py run`): victory-core 28, victory-loader 6, victory-hle 48 (lifecycle,
  gameinput, mousehook, controls), the ab.py self-test (incl. the moved-off-the-spot case) and MCP 26 OK.
- The target dir was deleted.

**Fix round 1 (superseded):**
- Tip **3c0d1eefe** on `exp/max-abharness` (a70f31acd + the fix round).
- `victory-abharness.exe` sha256 `c00daf977f2fe56a23ee9077ed563bf51885dc31d385863c0c2ef170f8f78073`.
- pdb sha256 `5858a037e9c29b465cde4b5cd6ae57a42fee2acb45a0e55aea914b25c2bcb92b`.
- Tests:
  - victory-core start+window 26 passed;
  - victory-loader teleport 6 passed (incl. the mismatch record);
  - victory-hle lifecycle/gameinput/mousehook 28 passed (incl. the taskbar DeleteTab call);
  - `ab.py --self-test` PASSED: camera exclusion, recorder order and failure, analysis synthetic;
  - MCP `test_server.py` 26 OK (incl. the recorder test).
- Local address files: 4 more camera lines and the shortened unlock line, in both copies. check_addresses: 53/53.
- BUILD-HOLD was taken only around cargo. The target dir was deleted.

**First build (superseded):** a70f31acd, exe `4d7cad0d...1933`, pdb `d07e3c0f...970c`.
- Tests at the time: core 20, loader 6, hle 27. Not run: the full victory-gpu and victory-shader suites.
