# LIVE-SWITCH-1: change resolution and the base's mechanisms in a running game, no restart

PRIVATE (no push, no posting). Sonnet 5.5, acct 2 (resume: the first agent, acct 6, died on its 5-hour limit after ~7 minutes with an uncommitted diff in `perf.rs`, `rbpool.rs`, `stale_scan.rs`; that diff was read whole, kept and finished). Branch `max/live-switch` (worktree `build-live-switch`), cut from integration 5af7ee4a4, merged with integration 9c5ea1671 before hand-back. No game launched.
Labels: CODE (read in the code), MEASURED, GUESS, NOT RUN. Limits: I_Lim / H_Lim / U_Lim as CLAUDE.md asks (default I_Lim; no H_Lim is claimed anywhere below).
Sources used: code graph and notes graph not consulted (MCP servers were still connecting at the start; everything lay in files the dead agent's diff and the brief named; `grep` on the worktree and unit tests were the check). Kit: not used (host-only mechanisms). Exa: not needed.
The user's question (12-06 20:30): "is there a way we can change resolution and other options without a restart?" Short answer: the upscale quality (DLSS mode), frame generation, vsync, frame cap, window mode, the title's own "now" graphics rows and, as of this task, nine of the base's mechanism switches change live. The title's own render-target size, console mode, upscaler choice, window size and host RT stay launch-only, each with its reason in section 1.

## 0. What was built (switch table)

All of these are now `Live` / `Custom` entries of the existing live-switch registry (`switches.rs`), so F4 / F8, the control port's `set_switch` / `list_switches` and `ab.py` phases (`"switches": {"name": "value"}`) all reach them with no more work. The launch variable keeps its name and its meaning (`strict()`: only the choices themselves are values; `on` / `off` / `true` are NOT taken for `1` / `0`, as these mechanisms' own parsers never did). Default (variable unset, never flipped) = the old default byte for byte (tests).

| registry name | launch variable | values (default first) | takes effect | state under the old value |
|---|---|---|---|---|
| `readback_pool` | `VICTORY_READBACK_POOL` | `0`, `count`, `1` | next read-back buffer taken / given (and the frame line) | leaving `1`: idle buffers drained and retired behind the submission that may still name them; a list holding buffers keeps them and gives them back under the value then |
| `readback_pool_mb` | `VICTORY_READBACK_POOL_MB` | 64 128 256 512 1024 (any 1-4096 by the port) | next take / give / line | a lower cap evicts the oldest idle (retired behind the submission) until it holds |
| `stale_scan` | `VICTORY_STALE_SCAN` | `0`, `count`, `1` | next registration / dirty range / old look; the frame step reads it once a frame | to `0`: registry (entries, baselines, round robin, hints) dropped once at that frame step; `count` <-> `1` keep it; from `0` it starts empty (every slice baselined before a change can be found) |
| `stale_scan_pause` | `VICTORY_STALE_SCAN_PAUSE` | `pressure`, `critical`, `never` | next frame step | none kept |
| `mip_footprint` | `VICTORY_MIP_FOOTPRINT` | `0`, `1` | next footprint recorded / read-back mapped | none kept (a footprint is made and used by the one copy; whole blocks are the same rows and bytes) |
| `texback_mark` | `VICTORY_TEXBACK_MARK` | `0`, `1` | next landing group (a flight's read-backs, a submission's); each reads it once | none kept past a group (every held read-back is let go or landed inside the same call) |
| `twin_sync_exact` | `VICTORY_TWIN_SYNC_EXACT` | `0`, `count`, `1` | next sync run (each piece of a joined sync) | the record of each part as last sent is dropped at EVERY change (each shard under its lock) and while the value is `0`, so every part is a first send, whole, as at launch |
| `host_rt_waves` | `VICTORY_HOST_RT_WAVES` | `0`, `count`, `1` | next batch classified; a barrier decision by the next build | none kept (the planner lives through one batch's recording) |
| `dlss_calls_narrow` | `VICTORY_DLSS_CALLS_NARROW` | `0`, `1` | next holder of the DLSS state lock | none kept; EVERY holder now takes the sequence lock (a not-narrowed one just never lets go of the state) so a flip cannot put two Streamline calls side by side |

Each one's line says which value was in force: the frame line "live perf switches" prints every `Live` value and, new, `CHANGED during this line's frames: name -> value` when one changed since the last line; the pool's, the twin's exact-sync and the scan's own lines add a `LIVE:` / `live_changes` part (the window ran under more than one value).

## 1. Inventory: every option and mechanism of the base profile

Base profile read: `rel045-dev2-check\cause-b1-rev\play-coolfox\profile-best.txt` (its switch lines; no run folder's env.txt).

### 1a. What a player would want to change

| option | live today? | how | if launch-only: why (class) and what live would take |
|---|---|---|---|
| render resolution (the title's own render-target / scene size) | NO | launch | The title is told its size at start and draws its render targets at the size its renderer chose from the console mode, its own `render_scale` row and, with DLSS, the plan's scene size (1280x720 in the helipad profile). Title-visible, so NOT made live (contract: kit silent on the title's own settings; changing what the title was told is a sign-off item). I_Lim: the title's `render_scale` is a Reset-class row (`set_game_setting` behind `VICTORY_GAME_SETTINGS=write` + `_RESET=1`, a frame reset re-makes the renderer's targets in our emulator; NOT RUN). |
| DLSS mode (quality / balanced / performance / ultra performance / DLAA / off) | YES (F4 row `dlss_mode`, `set_switch dlss_mode`) | now | CODE (`streamline::set_dlss_mode`, `plan::refuse_dlss_mode`): it changes DLSS's QUALITY MODE from the next upscaling (`DLSS_LIVE_GEN` is read at the upscaling); it does NOT change the scene size the title draws. It is refused when DLSS does not run, for DLAA in Series S mode or with a scene smaller than the output, for `off` where the title's own upscaler could not run, and for a mode whose render range does not hold the title's scene ("the scene's size is the title's"). So it is an upscale-quality choice inside the title's resolution, not a render-resolution change. |
| console mode (Series S / X) | NO | launcher argument (`s` / `x`) | `console::set` is called once at start; it sets the memory budget and what the title is told about the hardware (title-visible). I_Lim; whether the title tolerates a mid-run change is U_Lim (not proven impossible, not tried). Not made live (brief point 4). |
| output / window size, window mode | window mode YES (`window_mode` / `display_mode`, F4), size NO | now / restart | Size, monitor, fit, bars are read once at the window's creation (restart, SETTINGS-SCREEN-1). I_Lim: a swap-chain resize at run time is not built. |
| upscaler choice (auto / DLSS / FSR / title / TAA) | NO | restart | `VICTORY_UPSCALER` picks which context is created at start (Streamline vs FidelityFX; the plan and pipelines depend on it). I_Lim: needs both stacks created and a switch at a frame boundary. |
| frame generation | YES (`framegen`) | now | live when ready at launch (DLSS on, a supporting GPU and driver); not ready = greyed with the reason |
| vsync | YES (`vsync`) | now | QOL-1 |
| frame cap | YES (`frame_cap`) | now, only after an uncapped launch | greyed "Locked: the frame cap follows the launcher" otherwise |
| host RT on / off (`VICTORY_HOST_RT`, `VICTORY_RT_SITES`) | NO | launch | CODE: changes the shaders the ray programs are translated to (`RT_SITES=host`: pipeline key) and whether the title's structure-builder thunks run on the host (`HOST_RT`): every acceleration structure the title built before a flip would be missing or built by the other path. I_Lim; live would take: the mode in the pipeline key plus a rebuild of every structure at a frame boundary. |
| the title's own graphics rows | YES, "now" rows via `set_game_setting` / F4 Graphics; Reset rows behind `VICTORY_GAME_SETTINGS_RESET=1` | now / frame reset | GAME-SETTINGS-PORT-1 (gated by `VICTORY_GAME_SETTINGS=write`, itself a launch switch because it installs hooks) |
| free camera, player follow (`VICTORY_FREECAM_PLAYER_FOLLOW`) | YES between `off` / `behind` / `ground` (`freecam_follow::set_mode`, menu row, port) once the launch armed it (the base profile arms it with `ground`) | now | arming itself is launch-only (it installs the teleport hook) |

### 1b. The base profile's mechanisms the brief names

| switch | status after this task | why not live, if not (class) and what it would take |
|---|---|---|
| `VICTORY_READBACK_POOL` (+ `_MB`) | LIVE (`readback_pool`, `readback_pool_mb`) | |
| `VICTORY_STALE_SCAN` (+ `_PAUSE`) | LIVE (`stale_scan`, `stale_scan_pause`) | |
| `VICTORY_MIP_FOOTPRINT` | LIVE (`mip_footprint`) | |
| `VICTORY_TEXBACK_MARK` | LIVE (`texback_mark`) | |
| `VICTORY_TWIN_SYNC_EXACT` | LIVE (`twin_sync_exact`) | |
| `VICTORY_HOST_RT_WAVES` | LIVE (`host_rt_waves`; only has an effect with `VICTORY_HOST_RT` on) | |
| `VICTORY_DLSS_CALLS_NARROW` | LIVE (`dlss_calls_narrow`) | |
| `VICTORY_FREECAM_PLAYER_FOLLOW` | already live between its modes (see above) | arming is launch (I_Lim: installs a hook) |
| `VICTORY_HEAP_TWIN` (`1` / `ro` / `count`) | NOT live | read once where the title's 32-bit graphics heap is allocated: the title is given private memory with a twin on the card, or not. Title-visible allocation made at creation (I_Lim, and the title keeps pointers into it). Live would take: a second path for the allocation that can be torn down under a running title: not a flip. |
| `VICTORY_TWIN_LATE`, `_TWIN_AHEAD`, `_TWIN_JOIN`, `VICTORY_HEAP_SYNC_FIRST`, `VICTORY_SYNC_FINE`, `VICTORY_SYNC_IN_PLACE`, `VICTORY_TWIN_CANARY` | NOT live (not forced) | each is read once into a static and the sync keeps state across its flights that depends on the combination: the cover / writer count (`COVER`, `WRITERS`), the ahead thread's rounds in the air, joined pieces beside one another, in-place page reads. A flip needs a drain point: stop the ahead thread, wait its rounds, reset `COVER`, then flip at a frame boundary. I_Lim (cost, no new proof needed). `TWIN_JOIN` is the cheapest to make live later but only matters with `AHEAD`, so they would go together. |
| `VICTORY_ALIAS_EXTRA_BUFFERS`, `VICTORY_LAND_CHANGED` | NOT live | the first creates buffer views at resource creation; the second keeps per-piece masks planted with the writes (a mask made under one value is wrong under the other). I_Lim. |
| `VICTORY_HOST_RT`, `VICTORY_RT_SITES` | NOT live | see 1a. |

## 2. How to flip each one

From F4 (`VICTORY_SETTINGS_SCREEN=1`): page "Other", heading "Mechanisms", row id = the registry name above (applies "now"; not saved to the settings file: they belong to the launch profile). The brief asked for a "Mechanisms section": a new rail entry touches the panel's category enum, the window's section map and their tests, so the rows are a heading inside "Other" (I_Lim, cheap to promote later). From F8: the Advanced page lists every registry entry. From the control port: `{"cmd":"set_switch","name":"readback_pool","value":"0"}`; `list_switches` shows the value in force. In an `ab.py` experiment: a phase's `"switches": {"readback_pool": "0"}` (first phase = the new switch OFF, second = ON, as MAX's rule). Names and values are in section 0.

## 3. Contract

Host-only mechanisms: SILENT in the contracts (none of them is something the title can see; each one's old/new rule is the one its own note records: READBACK-POOL-1, TREE-VANISH-3, READBACK-MARK-1, MIP-FOOTPRINT-1, RT-WAVES-1, DLSS-STALL). `twin_sync_exact` = 1 keeps the card's bytes where the title did not change them: a flip to `count` / `0` returns to the old revert rule (title bytes win), and a flip never leaves a stale record deciding what reaches the card. A change of what the title was told (console mode, title render size) is title-visible and NOT made live.

## 4. Merge with max/twin-exact2 (DONE, 12-07 ~00:55)

Integration 989510c2a (with twin-exact2 step A a524ef5cf) is merged into `max/live-switch`; `heap_twin.rs` had 6 conflict hunks, resolved by the plan of this note's earlier version and TWIN-EXACT-2 sec. 8.5 (all nine places):
- `TWIN_SYNC_EXACT` is the `Live` with `&["0", "count", "1", "2"]` (strict), description from twin-exact2 (names `2`); `exact_mode()` = `exact_of(&TWIN_SYNC_EXACT)`; `parse_exact` keeps `Some("2") => Exact::Own`. So `2` parses and is live-settable (`set_switch twin_sync_exact 2`, an `ab.py` phase). Nothing refuses it live: the sites of step A (relay, settle, synchronous) already read `exact_mode()` at each landing.
- `Sent` = this branch's `epochs` / `held` / `index` / `shard_for(part, now)` / `drop_all` over twin-exact2's `Rec` (`Box<Rec>`, with the handed-back bit mask); `send_part` keeps twin-exact2's read order (under the lock for `Own`) with `shard_for` as the lock; `hand_back` locks through `shard_for(part, TWIN_SYNC_EXACT.flips())`; the first send inserts a `Rec` and sets `held`; `exact_line` keeps both the `hand_line` call and the "changed N time(s)" line.
- A live change (to or from `2`, or any other) drops every record at its next use; the parts become first sends, whole (the same revert of card bytes as the launch-time first send, counted as `first sends`). The drop touches records only: the writers in the air (`WRITERS_IN_AIR`) are never reset, and `landed` still takes its writers out whatever the value is at landing time (twin-exact2 sec. 8.4). A flight sent under `1` and landed under `2` is not handed back (it was not flagged a writer): the change takes effect from the next flight.
- Test added: `heap_twin::tests::a_live_change_keeps_the_hand_back_accounted_and_reachable`: after a change the dropped part is `no record`, the landing accounting stays `unaccounted 0`, the writers in the air are unchanged and the synchronous site still hands back under `2` (positive control of step A's guard; the must-fail half: before the drop the part is read, after it is not). The existing step A tests (`exact_two_without_late_wait_does_not_act_as_one`, `the_never_ran_check_fires_only_when_unreached`, `the_unhanded_observer_fires_...`) pass unchanged. The record test of this branch uses a `Rec`.
- Not touched: the twin-exact2 worktree (step B, value 3). When step B adds `3`, its choices line is the one place to add it to the `Live`.

## 5. Tests

Run through `tools\lock run --kind test` (module filters, no check.py, no exe, no game): `cargo test -p victory-gpu --lib -- live_switch_1 rbpool stale_scan texback mipfoot hostrt::waves dlss_stall heap_twin switches settings_screen modmenu perf::` = 351 passed, 2 failed, 1 ignored after the merge with integration 989510c2a (before it: 336 / 3; the third, a parallel-run flake of a HUD test, did not recur). The failures are NOT from this branch:
- `heap_twin::tests::heap_twin_admission_obeys_effective_late_submission`: fails the same way on integration (WORKBOARD 20:30 HYBRID-PLACE-2b line: "heap_twin 57 passed, 1 failed").
- `switches::tests::every_victory_variable_read_is_declared`: lists `VICTORY_CARD_STEPS_COUNT`, `_LEARN`, `VICTORY_LEARN_FORGET`, `VICTORY_LATE_FILLS` (card_steps/learn.rs, CAR-RENDER-1) and `VICTORY_TWIN_HYBRID_MAP`, `_OFFSETS_MAP`, `_RANGES_RULE` (heap_twin.rs, HYBRID-PLACE-2): variables merged into integration without a declaration. None of them is declared by this branch; they need `launch_var!` lines or entries in `docs/switches-unregistered.txt` (not done here: not this task's variables).
- `host::modmenu::window::hud::tests::looking_without_a_frame_line_finds_no_frame_numbers`: fails once under the parallel run (it reads a process-wide frame-line timestamp another test publishes; its own comment says so); run alone it passes.
New tests (all pass): `perf::live_switch_1_tests` (4: strict parse, flip counted once, the old cached read does NOT see a flip [the must-fail control], never flipped = launch default), `rbpool` (trim/drain oldest first; mode and cap flip, `on` refused), `stale_scan` (flip, off drops the entries at the frame step, count again starts empty; pause rule), `texback` (flip, `on` refused), `mipfoot` (flip), `hostrt::waves` (flip; a barrier only under `1`), `streamline::dlss_stall` (flip; `a_flip_keeps_streamline_calls_one_at_a_time` with the old guard as the control), `heap_twin` (records dropped on a change, kept without one; the mode mapping on a copy of the switch so the other tests' records are not touched). `cargo check -p victory-gpu --tests`: no new warnings.
NOT RUN: the whole workspace test suite and check.py (the conductor's, once per train); any game run (agents never launch); a real flip in a running title (the first live ABAB is MAX's).
