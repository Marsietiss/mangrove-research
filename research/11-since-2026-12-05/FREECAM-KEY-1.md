# FREECAM-KEY-1: the camera hold from inside the game, plus the build identity line

Sonnet; first run acct 6 (stopped on its limit 03:40), resumed on acct 4 at 04:0x, 2026-12-06.
Branch `max/stack-run` (worktree `build-stats-plate`), commit 58d80ff6e on top of 420c79a9a. No game was launched and nothing was pushed.
No review rounds were run, per the user. The tests are the agent's own.

## What was built

### Camera (behind VICTORY_MOD_MENU; with the menu off nothing new runs)
- **Menu row**: Game page, `Camera (F5) · Off | Camhold | Freecam (here)`. It sits second on the page, after Teleport. Enter (or a click) steps the mode.
- **Key: F5**, read on the menu's key timer in every menu mode (hidden, passive, interactive, and the window kind). It fires only while the title or one of our windows is in front, once per press.
  - Why F5: our code already reads F3 (host panel), F6/F8 (menu), F7 (vehicle auto-center), F9 (cursor) and `[`/`]` (sensitivity). Neither default key layout (victory-hle controls, on foot and vehicle) binds any F key. F10 opens the window menu, F11 is fullscreen by habit, F12 is used by screenshot tools and the debugger break, and F1 is the frame generation menu's. A user who rebinds F5 in `[controls]` gets both actions.
- **Cycle**: Off -> Camhold -> Freecam (here) -> Off. Each step goes through the control port's own `cam_engage` / `cam_disengage` (`modmenu/control.rs`, now `pub(crate)`), so the menu, the key and the `camhold` / `freecam` commands drive one machine.
  - It does not need VICTORY_CONTROL=1. The hold is applied by the native mouse hook, which is on by default.
  - Freecam (here) never teleports.
  - With no camera observation yet, a hold is refused and nothing is written, the same as the port does.
- **Display**: the plate shows `camera: camhold` (or `camera: freecam`) on the build line's right while a hold is on. The status line says `Camera: <mode>.`

### Flight (the user's scope change): NOT built. U_Lim
The brief asked for a camera that detaches from the ped and flies with WASD and the mouse. No writer of the camera's world position is known for this build:
- The local address profile binds only camera position getters (`cam_gameplay_coord`, `cam_rendered_coord`). It binds no setter and no script-camera natives.
- The rendered-coordinate getter decodes a packed global at image+0xa02cf70. A static scan of `.text` found 22 RIP-relative references to it, all reads and no writes. Its writer is therefore indirect or outside the code section, and has not been found. (The scan was static, on `game_scarlett_master.exe` read from disk, with objdump plus a Python xref.)
- `camFirstPersonOrFreeCam::Update` (0x143220c70) applies look deltas to heading and pitch only, with no movement input. It is the first-person camera node, not a flight camera that could be switched on.

Class: U_Lim (we do not know where the final camera frame's position can be written), not H_Lim.
Next steps that could change it:
- (a) A live memory diff of the camera director while the ped moves (victory MCP `scan_memory` / `read_memory`, Play-mod2), to find the final frame's position field and its writer.
- (b) A hook after the camera update that overwrites that field. The hold machinery already corrects angles every frame and would carry the position too.

The menu and key ship for the hold only, and nothing pretends to fly.

### Build identity (the user's addition, same branch)
- `apps/victory/build.rs` adds `VICTORY_BUILD_DIRTY`: `1` when `git status --porcelain -- crates apps Cargo.toml Cargo.lock` shows anything, including untracked files.
  - The script now reruns when any of those paths change, so the mark follows the tree.
  - A launcher edit outside those paths, such as `play-coolfox\Play-mangrove.cmd`, does not count.
- `victory_core::build_identity` holds the identity. The program publishes it at start (`run.rs::publish_build_identity`).
- **Plate**: a permanent first line, 20 px, on every plate F6 shows (full and minimal; "off" draws no plate at all), reading `build <commit9> [dirty] <branch>`.
  - `dirty` sits next to the commit, so a line cut for room (for example with the camera text on) loses only the branch's end.
  - A test or tool that never publishes an identity shows `build unknown`.
  - The interactive panel keeps its own build number in the hints line, as before.
- **Start line**, printed to stdout (which the launchers send to the log) from a thread of its own once the exe's own file is hashed:
  `build identity: commit=<9> branch=<b> dirty=<0|1> exe=<full path> sha256=<64 lowercase hex>`
  - An empty commit or branch is written as `unknown`. The path comes last before ` sha256=`, so a path with spaces still parses.
  - If the hash cannot be made, the line `build identity unavailable: ...` is printed instead.
  - SHA-256 is a small in-tree implementation, checked against FIPS vectors including a million bytes and the padding edges. It adds no new crate.
  - `victory_core::build_identity::parse_line` is the reference reader for the bench runner.
- **Layout cost**: at 720p the lines of numbers now close up to 15.5 px (was 16) when room is short, so the 35 lines and two pinned rows still fit. At 1080p and above nothing else moves. The golden `main-1280x720-passive.txt` was re-blessed: the build line was added and the rows below moved down 20 px.

## Tests (own; each group has a case that must fail)
- camkey (7):
  - The cycle order.
  - The key and the row call engage or disengage with the right mode code and name.
  - Must fail: a key that does nothing, or always sets camhold, fails the check (via catch_unwind).
  - With no observation nothing is written.
  - The key fires on the press only while in front.
  - The plate text.
  - F5 is not one of our other keys.
- build_identity (4):
  - SHA-256 vectors.
  - The exact line and its parse back, with a path containing spaces.
  - Must fail: wrong lines are refused (dirty=2, an 8-hex commit, uppercase hex, a wrong key, the wrong prefix, a short hash).
  - The plate text.
- hud (1):
  - The build line is drawn first on the full and minimal plates, with and without fps and pins, with the camera text beside it.
  - Must fail: a plate without the build line fails the check.
- run (1): this build's own identity line parses, and its dirty value is the build script's 0 or 1.
- Existing tests in the same modules still pass (control, panel, frame, hud): 96 passed, 1 ignored.

## Not done / not checked
- Not run in a game: whether F5 reaches the key timer in practice, the plate line on screen, and the log line in a real `victory.log`.
- Flight (U_Lim above).

## CAMERA FOUND (MAX, 2026-12-06 07:5x, live on run 070032, exe 641e4078a; title game_scarlett_master.exe 120181760 bytes)
Flight was U_Lim; it is now I_Lim (the write point is known, the hook is not built). All RVAs are image+. MEASURED = read live or from the exe bytes.
- Final camera frame global `0xa02cf40` (0x40 bytes, MEASURED): rows right `+0x00`, forward `+0x10`, up `+0x20` (xyz f32, w 0), position `+0x30`.
  Position is packed: f32 x, y, z local, then two i16 at `+0x3c` / `+0x3e` = 32 m cell of x and of y. world x = cell_x*32 + x, world y = cell_y*32 + y,
  z plain. Decoder `0x4f2b0e0` (constant (32,32,0,0) at `0x6159c90`); `cam_rendered_coord` (0x3cd2f10) calls it. Cells are not canonical (hysteresis): any
  cell/local pair that sums right decodes right. Checked against get_position while driving (camera within a few metres of the ped).
- The game rewrites the global once per frame through a pointer (no RIP-relative store; `0x53ab014` hands the pointer out). Frame copy = `0x53af8b0(dst, src)`.
- Consumer: the tick code at `0xa81ae6..0xa81b29` copies the global into a stack frame, calls `0x4a247e0(tmp, [0x98c1580], viewport)` with
  viewport = `[0xa94d9f0]`; inside, ONE call site `0x4a24896` (`e8 e5 05 e5 fb`) calls `0x874e80(viewport, frame)`, which copies the frame to
  viewport+0x740 and builds the view matrices from it. `0x874e80` has no other caller (xref of .text). viewport+0x740 tracks the global (MEASURED).
- NOT the way: writing the global from the control port. 31 writes of z+60 over 1.5 s, our value was still there on 139 of 170 reads, 4 screenshots:
  the picture did not move. So the push to the viewport happens right after the game's own write; an asynchronous write lands too late in the frame.
- Hook to build: patch the call at `0x4a24896` (same call-site technique as the main tick hook, teleport.rs TICK_CALL_RVA `0xa811e4`) to a stub that, while
  flight is on, overwrites position (+ rows) of the frame in rdx, then calls `0x874e80`. Open (U_Lim until seen): whether streaming / culling follow
  the viewport or the ped; whether the frame in rdx is the stack copy (then cam_rendered_coord keeps the game's value) .
- Tools used: live read_memory + objdump of dumped code, xref scanner over the exe's code section (scratch). graphify/kit/Exa: not used (title-internal RE of a live process; kit has no rule here: SILENT, host mod tooling behind VICTORY_MOD_MENU).
- Side fix: `mod-addresses.local.txt` restored to the W root and to `rel045-dev2-check\cause-b1-rev\` (06:22 clean-up had moved it: CAMERA-VERIFY-1), on `tools\root-allow.txt`.

## FREECAM-FLY-1 (Opus 5.5, difficult implementation, 2026-12-06 07:1x-07:4x; no launch)
Branch `max/freecam-fly` (worktree `build-freecam-fly`, from `max/camera-verify-1` f61a91c05): 496906e5c (test-only: the `watch.rs` test
World's Journal lacked `res/flush/asking`, so victory-gpu lib tests did not compile on 641e4078a either) + **77e94c73a** (FREECAM-FLY-1).
Exe `builds\freecam-fly-77e94c73a\victory-freecam-fly-77e94c73a.exe` sha256 `3627959575a8b8134f4b0abdf59cc5d9162b5e44adfcacda257a43c788ed75a5` (MANIFEST.json beside it). Not in the rig.

### What was built (CODE; unit-tested, NOT run in a game)
- **Hook** `victory-loader/src/camfly.rs`: the call at `+0x4a24896` goes to an 85-byte stub: push rcx/rdx/r8/r9, `sub rsp,0x68`, xmm0..3 saved
  above the shadow space, `call hook(rcx=viewport, rdx=frame)` with rsp 16-aligned, all restored, `jmp 0x874e80`. Byte checks: 18 bytes ending in the
  call (`mov rcx,rsi; mov rdx,rdi; mov [rsi+0x870],rax; call`) and 24 bytes of the callee head, both read from the exe file on disk (MEASURED);
  a mismatch = one warn, nothing patched. Installed in `run.rs` only with `VICTORY_MOD_MENU` set and not 0 (log: `camera fly: hooked ...` / `skipped`).
- **State + math** `victory-core/src/freecam.rs`: pose seqlock of atomics (multi-writer by CAS on the sequence; the hook reads without lock/alloc/log,
  64 tries then leaves the frame alone once). Flight off: the hook only READS the frame and publishes the title's own pose ("seen"); the frame is
  bit-identical (test). Flight on: rows + packed position replaced (cell = round(v/32), |local| <= 16; pack refuses non-finite / beyond i16 cells).
- **Row convention** (stated in the code): Z up, yaw 0 = +Y, yaw grows counter-clockwise (the mouse hook's "mouse right = -heading");
  forward = (-sin h cos p, cos h cos p, sin p), right = (cos h, sin h, 0), up = right x forward. The row ORDER is MEASURED (this note); the SIGNS are a
  GUESS: no row sample values were recorded (the scratch `f.bin` is not a frame). Guard: the hook measures the title's rows every frame while off;
  start yaw/pitch come from the title's forward row and if `(right x forward).up < 0` the right row we write is negated (`frame_left_handed` in get_camera).
- **Mouse** (`victory-hle mousehook.rs`): while flying, the look hook's mouse deltas go to the flight (`freecam::note_look`), the title's look block gets 0
  from the mouse (the angle hold still holds the follow camera).
- **Ped stays**: reused the menu input gate's key filter (the one that keeps F6/F8 from the title): while flying W/A/S/D/Space/L+R Ctrl/L+R Shift are
  not the title's keys (`Gate::fly_keys_removed`, test with must-fail halves). NOT covered: the pad (sticks/buttons still move the ped), mouse
  buttons (the ped can still shoot), Alt/E/F etc. No new input-taking mechanism was invented.
- **Menu**: Freecam with the hook = flight (`Freecam (fly)`, plate `camera: freecam fly`) starting at the last seen frame; the title's follow camera is
  also held (mode 2) when its angles are known. Without the hook, or before a frame was seen: today's hold (test). Movement on the menu key timer
  (35 ms), keys only with the title's window in front and the menu not interactive: W/S, A/D, Space/Ctrl, Shift x4, 12 m/s on real elapsed time (dt <= 0.1 s).
- **Control port**: `freecam {"on":true,"fly":true, x?,y?,z?, yaw?,pitch?, degrees?}` (missing parts from the seen frame; refused without the hook, or
  with no frame and a part missing; no teleport). `get_camera` adds `fly_hooked`, `flying`, `fly_x/y/z/yaw/pitch`, `frame_valid`, `frame_x/y/z/yaw/pitch`,
  `frame_left_handed`, `fly_calls` (hook calls = positive control that the hook executes), `fly_written` (frames replaced). `off` stops flight.

### Tests (own; lock-run): freecam 8, camfly 4, teleport 6, menu_gate 11, victory-gpu modmenu 152 (+1 ignored): all pass. Must-fail cases: wrong packers
(truncating, cell-less), stub with rcx/rdx pops swapped / misaligned rsp / xmm restored from the wrong slot, fly-key filter always-on / no-op,
cycle that never flies with the hook or flies without it, partial pose with no frame. check.py: see the WORKBOARD line.

### NOT verified (needs a live run; nothing here was launched)
1. The hook installs (`camera fly: hooked the viewport's camera call (+0x4a24896)` in the log) and runs (`get_camera.fly_calls` grows ~fps).
2. Off = no change in the picture (bit-identical frame is a unit test, not a live check).
3. `frame_x/y/z` match `get_position` (+ camera offset) and `frame_left_handed` (expected false); yaw sign: mouse right should turn the view right.
4. Flight moves the PICTURE (the note's open question: is the frame in rdx the one the view matrices use? CODE says 0x874e80 copies it to
   viewport+0x740 and builds the views from it).
5. U_Lim: whether streaming / LOD / culling follow the viewport or the ped (far flight may show unstreamed world). `rendered_*` (cam_rendered_coord)
   will keep reporting the title's camera, not ours (it reads the global, we change the stack copy): expected, not a failure.
6. Whether anything else (audio listener, HUD minimap) reads the frame we change.

### Labels
- Detach + fly: was I_Lim (hook not built) -> built; live effect U_Lim until run.
- Ped input while flying: keys handled; pad and mouse buttons I_Lim (the same gate could take them, not done: not asked, and the interactive menu's
  whole-device neutral would also stop the look hook's mouse).
- Streaming around the flying camera: U_Lim.
- Contracts: SILENT (title-internal mod tooling behind VICTORY_MOD_MENU; no kit question). Kit and Exa not used (none needed: the addresses are
  title-internal RE, the rest is our own code); graph: the code graph was not needed beyond the named files (all named in the brief).

- 2026-12-06 10:0x (user, by eye while flying in exe 77e94c73a): flight WORKS and streaming FOLLOWS the freecam viewport. User-observed, not counted. Culling: not stated.

## FREECAM-OBSERVE-1 (Sonnet 5.5, routine implementation, 2026-12-06 07:4x-08:2x; no launch)
Why: run 20261206-074104, the user flew with FREECAM-FLY-1 during a benchmark; ab.py counted 59/59 samples as camera "follow" and an unmatched
workload went into the ledger as a headline (get_stats "camera" came from the title's own scene kind, which flight does not change).
Scope change by the user the same morning: "use freecam from now on for benchmarks": flight is not a disqualifier, it is the benchmark camera.
So the work became: the exe says exactly where the camera is, ab.py pins a fly pose and keeps only samples that are on it.
Branch `max/freecam-observe` (worktree `build-freecam-observe`, from `integration` 6a9bccb8b): commit **995fb60bb**. ab.py (not in the repo): `tools-ab\ab.py`, backup `ab.py.bak-freecamobserve`.

### Exe side (CODE; unit-tested; NOT run in a game, no exe built)
- `victory-core/src/freecam.rs`: `begin(pose)` is the one start path (pose, move count 0, start seq + 1, flight on); `is_move` / `move_pose` count moves
  made by keys or mouse; `observed_fly()` = (seen since start, moves since the last start, starts); `camera_label(kind, flying)` = `fly` while flight is on.
- `get_stats` (`start_state::fly_members`, always, also with the cutscene watch off): `camera` reads **`fly`** while flight is on (and `start_camera`);
  `fly_hooked`, `fly_active`, `fly_seen_since_start` (sticky), `fly_moved_since_set` (input moves since the pose was set; 0 = exactly the set pose),
  `fly_set_seq` (flight starts: the port again, F5 or the menu row = one more), `fly_x/y/z/yaw/pitch` (the pose the hook holds, null when off),
  `camera_mode` (off / camhold / freecam). `get_camera` carries `fly_active`, `fly_seen_since_start`, `fly_moved_since_set`, `fly_set_seq` (its other fly fields as before).
- A pose set through the port is held exactly: `camkey::fly_tick` writes nothing on a tick with no key and no look delta (before, every 35 ms tick
  re-ran `step`, wrapped the yaw and re-wrote the pose). The hook writes the frame from the stored pose every call (test: 1000 calls read back the same pose).
  Held = until keys or the mouse move it. Only the keys/mouse the menu timer and the look hook see are counted; a new `freecam fly` command changes `fly_set_seq`.
- **camhold / "Freecam (here)" (checked, not changed):** they hold ORIENTATION of the title's follow camera; `camera` is the title's scene kind, so it stays
  `follow` and a sample under them looks like a clean follow sample. They now show in `camera_mode` (`camhold` / `freecam`; `fly` flight is `freecam` + `fly_active`).
  ab.py does not filter on it (no old experiment uses them; the held view is a workload change a future filter could count).
- Tests: victory-core freecam 9 passed (new `observe_label_moves_and_exact_hold`, must-fail: label with flight off, a move that is no move, count reset);
  victory-gpu modmenu 152 passed + 1 ignored (the existing `camhold_and_freecam_commands` extended: get_stats camera `fly` / not `fly`, pose exact, moves
  1 after a `move_pose`, seq + 1 and count 0 on a second start, pose null and `seen` kept after off). check.py line: see the WORKBOARD line.

### ab.py (experiment runner; edited in place, written atomically)
- Camera spec: `"camera": {"fly": {"x":..,"y":..,"z":..,"yaw":..,"pitch":..}}` (world metres, radians; |pitch| <= 1.553, the exe's 89 degrees; exactly these five
  finite numbers). The strings (`"gameplay"`, `"follow"`) work as before, byte-identical (the self-test's old cases all still pass). A fly experiment still starts
  from the gameplay camera (VICTORY_START_CAMERA=gameplay) so the start state is reached as always.
- Before each phase: `freecam off` (the ped's teleport and walk run under the follow camera), teleport and walk as today, then `freecam {"on":true,"fly":true,x,y,z,yaw,pitch}`,
  check the exe holds it (flight on, `camera` = `fly`, pose within `fly_tol_m` 0.05 m / `fly_tol_rad` 0.002 rad, no move yet), remember `fly_set_seq`, wait
  **`fly_settle_s` (default 20)** before the discard window opens. A refused or failed pin stops the run: INCONCLUSIVE (camera).
- Every sample is re-checked (`fly_sample_reason`): kept only if flight is on AND `camera` = `fly` AND no input move since set AND the start number is ours AND the
  pose matches (yaw compared around the circle). Left out and counted by reason in the row: `dropped.fly_off` (follow camera, flight off, an exe without the fly
  fields: unverifiable = never kept), `fly_moved` (keys / mouse moved it, or someone restarted flight), `fly_pose`. Row flag "fly pin lost: ...". Row fields `camera_spec`, `fly`.
- No sample on the pin in the whole run (window started): **INCONCLUSIVE (camera)**: a ledger row `kind: inconclusive` (status, reason, detail), no analysis row (no headline),
  exit 3. A follow-camera experiment where the user flew: those samples are left out (camera reads `fly`, counted as `freecam_used`), flag "FREECAM USED: n samples" on the
  phase rows and `freecam_used` + `status` on the analysis row; if every sample saw flight: INCONCLUSIVE (workload), no headline.
- `python -I ab.py --print-camera [--port 47800]`: asks the running game, prints the snippet to paste (the flight pose held now; if flight is off, the title's own
  camera as the hook last saw it, `frame_*`; neither = refusal). Example experiment: `tools-ab\exp-example-flycam.json` (a copy of exp-archlean.json with a placeholder pose near the spot; `--dry-run` checked).
- Self-test (`python -I ab.py --self-test`): 124 ok, 1 FAIL. The FAIL is `must-fail idwrongpath` (identity gate: PROCESS_NOT_FOUND where WRONG_PATH is expected), the same
  on the untouched ab.py before my edit (85 ok, that 1 FAIL): not mine, left alone. New cases (all ok): pose held -> kept, headline written, freecam on/fly/pose sent
  before each phase, settle >= 0.3 s with no read; MUST-FAIL: pose mismatch, flight off, follow camera, refused, old exe without fly fields -> nothing kept, INCONCLUSIVE (camera), no analysis row;
  mid-run flight off / pose off / moved -> those samples left out by reason, earlier ones kept; the sample table (follow camera, off, no fields, moved, restarted, 6 cm, 3 mrad,
  null pitch -> each its reason; 4 cm / 1 mrad and yaw 3.1415 vs -3.1415 kept); follow experiment with a flying user -> flagged, headline stays; flown the whole time -> INCONCLUSIVE (workload);
  bad camera specs refused (6); print-camera (flying / flight off / nothing). Mutations of ab.py run against the self-test (camera check removed, moved/seq check removed, pose tolerance opened): each caught.

### Labels (contracts: SILENT, host tooling behind VICTORY_MOD_MENU and the control port)
- Streaming around the flying viewport: **user-observed by eye on 2026-12-06 (FOLLOWS the freecam viewport), not counted or measured by us.** That is why `fly_settle_s` exists:
  moving the camera to the pinned pose starts streaming, samples before the settle are discarded. 20 s is a GUESS; read a phase's first samples (ms and draws settling?) before trusting it.
  The ped stays at the experiment's spot (same teleport as before).
- Culling / LOD / audio listener / minimap following the viewport or the ped: still U_Lim.
- NOT verified: nothing here ran against the real exe (no exe built, no launch): the fields in a live `get_stats`, that `freecam off` + a fresh `freecam fly` before each phase leaves
  the same view (the pose is the same by construction; the picture is not looked at), that the `press_keys` walk is not eaten by the fly key filter (it runs with flight off by design),
  that the pad / mouse buttons cannot move the ped under flight (I_Lim, as FREECAM-FLY-1 said), and that a user nudging the camera is always seen (only keys and mouse look through
  the menu timer / look hook are counted; anything else that moved the pose would show as `fly_pose`).
- Sources: code graph/kit/Exa not used (own host code in the named files, no kit question, no driver behaviour); notes read: this note, RESTART-0830-COMMON.

- USER (12-06, by eye): in freecam flight Jason's hair follows the camera while the body stays. Cause NOT established (GUESS: the hair pass builds its positions from a camera frame other than the one the hook replaces at image+0x4a24896, e.g. camera-relative strand data computed from the game's own camera, so the hair is displaced by our fly offset). Cosmetic; at the pinned benchmark pose (= the follow camera's own pose, offset 0) it should not show. To find: xref other readers of the frame global 0xa02cf40 / the viewport frame +0x740 used by the hair draws.

## 12-06 eye run 101620 (exe b95f76714): foliage bends around the freecam (USER observation; cause GUESS)
USER: "the leaves like bend around you" while flying the freecam at (-2590, -6056, 6); captures shot-leaves-1.png / -2.png in
bvh-runs\20261206-101620-*: bushes pushed / stretched away from the view point, a streaked wedge up the slope. Still there with
DLSS off (so not the upscaler: MAX's first guess failed its check).
GUESS (same family as "Jason's hair follows the freecam", above): the hook replaces the camera at the viewport push only, while the
title computed its player-relative / camera-relative data (the foliage push field around the player, hair, wind origin) against its
own camera. After the hook the shaders see that data relative to the freecam, so the "player pushes the plants" field sits at the
freecam and grows with the distance flown. NOT established: check = normal camera at the same bushes (only Jason's own small push).
Consequence if true: fly-mode pictures near vegetation are not judgeable, and a pinned benchmark pose near plants draws displaced
geometry (cost may differ from real gameplay): choose benchmark poses with this in mind, or fix the hook (also replace the
camera position the title uses for its relative data, upstream of the viewport push).
CORRECTION 12-06 (user): shot-leaves-5.png shows leaves only, not ground. Only foliage is distorted in all captures; sand, sea and
skyline stay sharp with DLSS on and off. The foliage-specific cause leads; whole-frame temporal smear is not supported by the captures.
12-06 (user, eye run 101620): the title's cinematic camera does not turn the freecam, but its black borders (letterbox) and zoom
(FOV) still apply while the freecam flies. So the hook replaces position / orientation only; projection and the rest of the
title's active-camera state are not replaced (MEASURED by eye; bars visible in shot-leaves-*.png). Benchmark note: a pinned pose
does not pin the FOV: the title's camera mode at the time changes what is drawn.
CORRECTION 12-06 (user, eye run 101620): "the game LOADS around the camera": streaming follows the freecam, not Jason. MAX's "the
world is still loaded around Jason" (read off the plate's position row, which shows the PLAYER) was wrong. So the title's streamer
does consume the replaced camera; what is not replaced is narrower than "everything upstream" (so far by eye: FOV / letterbox,
hair, the foliage displacement). Fits the hitches when flying to a new area (1.9 s at 10:20:09: the title stalled = stream-in).
The plate's "position" row is the player, not the camera: label it, or add a camera row.

## FREECAM-MOTION-1 (Opus 5.5, architecture + difficult implementation, 2026-12-06 10:0x-10:4x; no launch)
Branch `max/freecam-motion` (worktree `build-freecam-motion`, from `integration` b95f76714): commit **e798a471a**, queued on the merge train.
Switch **VICTORY_FREECAM_CONSISTENT=1** (default off; off = the hook path of FREECAM-FLY-1, unchanged code path).
Sources: the title exe's own code (objdump of `game_scarlett_master.exe` + a small xref scanner in scratch: CODE below), the 101620 log and
captures (MEASURED), user observations relayed by MAX. graphify-code: not needed (our files were named; the question is title-internal);
graphify-notes: searched "foliage/leaves/smear": no earlier report of melted foliage WITHOUT the freecam (the check "normal camera at the same
bushes" is still not done). Kit / Exa: not used: title-internal camera code, the kit has no rule here (contracts: SILENT; the freecam is our
debugging tool, not console behaviour). Writes to title memory happen only with the switch AND flight on.

### 1. What the hook replaces, and what it leaves (CODE unless labelled)
- Tick `+0xa81ae6..` : copies the title's camera frame GLOBAL `+0xa02cf40` into a stack frame (`0x53af8b0` = frame copy), calls
  `0x4a247e0(stack, [0x98c1580], viewport)`, which ends in the hooked call `0x874e80(viewport, stack)`. So the hook edits the STACK COPY only.
- The camera frame is **0xb0 bytes**, not 0x40 (viewport copy and render-buffer copies are 0xb0 each). Fields read by `0x874e80`:
  rows + packed position `+0x00..0x3f`; **`+0x50` vertical FOV in degrees** (passed to the projection setter `0x51d15d0`, which multiplies
  it by pi/360 = 0.0087266 and takes tan); `+0x54` near; `+0x58` far; `+0xa0` (zeroed below 0.000999 in `0x4a247e0`); flags `+0xa4`
  (bits 0x4/0x8/0x10 select cut/compare paths). The hook replaces rows + position only, so **FOV, near/far and the flags stay the title's**
  = the user's "cinematic camera: black borders and zoom differ" (MEASURED by eye; the zoom part is now explained by CODE).
- Viewport side follows the freecam (CODE): `0x874e80` copies our frame to viewport `+0x740`, compares with LAST frame's rows kept at
  viewport `+0x830..0x86f` (stored at its end from this frame) and keeps last projection params at `+0x880..0x88c`. Then the tick copies
  the viewport's 0x730-byte matrices and the 0xb0 frame into the render buffers (`0xa94bbb0 + idx*0x730`, `+0x1cc0 + idx*0xb0`).
  => the viewport's previous-frame camera, the render thread's camera and (user, MEASURED by eye) STREAMING all follow the freecam; the
  velocity / history inputs that come from the viewport are self-consistent one frame later (no history reset needed for them). This
  fits the user's correction (sand / sea / skyline sharp; only foliage distorted) and is why candidate (b)/(c) was NOT built.
- What does NOT follow: the global `+0xa02cf40` itself. xref of `.text` (RIP-relative, verified per site): ~25 title functions read it
  directly, e.g. position `+0xa02cf70` at 0x3b073b, 0x7573c0 (getter), 0x8dfd91 (getter), 0xde492c, 0xf51e25, 0x2103bf0, 0x253463f,
  0x266b052, 0x3089cbe, 0x3150d80, 0x3ddc7d9/0x3ddcfc6, 0x416786b, 0x4226d0b, 0x439b2be, 0x520bd90, 0x5b58d0b; rows at 0x7ce5c0/0x7ce5d0
  (getters), 0xf52040, 0xf60547, 0x3089c67, 0x520bd98; FOV getter 0x53d3cd0 (`+0x50`), far getter 0x6cdfc0 (`+0x58`), other FOV readers
  0x266b394, 0x28e0752, 0x3d447c6/0x3d44920; whole-frame getter `0x41a4140` (copies the global out); setter `0x5db2bd0` (copies a frame
  in; called once, at 0xa81bee, AFTER the push, only on a flagged fix-up path). Which of these feed the foliage displacement and the hair:
  **U_Lim** (not traced to the shaders). GUESS (strong, from the user's two facts "hair follows the freecam" and "the game loads around the
  camera"): hair and foliage displacement take camera-relative data from the GLOBAL (the title's camera), while the draw uses the
  viewport (the freecam), so hair is drawn at freecam + (hair - title camera) and plant displacement / LOD / wind are evaluated for the
  wrong camera. Previous view-projection / jitter / velocity: not the cause by the CODE above (viewport-held and followed).
- Letterbox: not in the frame; where the title keeps it is U_Lim (not held).

### 2. What was built (CODE; unit-tested; NOT run in a game)
- `victory-core/src/freecam.rs`: with the switch, while flying, the hook (a) writes rows + position as before, (b) **pins the FOV** seen
  on the last frame before the flight started (`begin()` takes it; a later cinematic zoom is replaced), (c) **writes the same rows,
  position and FOV into the global** (only bytes `+0x00..0x3f` and `+0x50..0x53`; near/far/flags untouched), so readers of the title's
  camera after the push see the freecam until the title's next write. Flight off: identical to today's hook plus noting the FOV.
- `victory-loader/src/camfly.rs`: `consistent_install` at hook install reads `VICTORY_FREECAM_CONSISTENT=1` and checks the tick's
  `lea rdx,[rip+0x95ab431]` at `+0xa81b08` names `+0xa02cf40`; mismatch = FOV pin only, the global is never written. The global is read
  into a local copy and only the replaced ranges are stored back (plain stores, like the title's own).
  Log at start (stdout): `camera fly: consistent frame on (VICTORY_FREECAM_CONSISTENT=1): while flying, the title's camera global (+0xa02cf40) and the FOV follow the freecam`.
- Counter (`camkey.rs`, menu key timer, info, once a second while flying and once in the second flight ends):
  `freecam consistent: 1 s: hook calls N, flying F, global written G (address known; at the next push still ours K, rewritten by the title R), fov pinned 50.0 deg (title's replaced V frames), flying without a pin P, flight on`.
  hook calls 0 = the hook did not run (no observation); with hook calls > 0 a zero is "no such event". K vs R MEASURES how long our
  camera lives in the global: R ~= F means the title rewrites it every frame (readers between its write and our push still see the
  title's camera: then the fix is partial and the next step is hooking the writer); K ~= F means the title does not rewrite it (our value
  holds all frame; watch the title's own camera for feedback, it may read the global back).
- Plate: a `fly camera` row (x, y, z of the freecam) below `position` (= the player) while flying; nothing new when not flying.
- Tests (lock, targeted, NOT check.py): victory-core `freecam::` 13 passed (new: consistent_frame rules; MUST-FAIL mutants frame-only /
  pin ignored / whole frame over the global / lifetime never classified; fov sanity; hook state machine: off leaves all 0x60 bytes of frame
  and global untouched, pin from the last pre-flight FOV, counts kept 1 / rewritten 1 / fov replaced 1, report prints zeros);
  victory-loader `camfly::` 5 passed (new: the tick's lea names the global; must fail: other register / address / short read);
  victory-gpu `modmenu::window::hud:: modmenu::camkey:: modmenu::control::` 44 passed, 1 ignored (new: fly camera row only while flying,
  must-fail half: flight off shows no row). `cargo check -p victory`: no errors.

### 3. What the USER must check (one eye run, exe with this branch, `VICTORY_FREECAM_CONSISTENT=1`)
1. Log at start has the `consistent frame on ... global (+0xa02cf40)` line (not "FOV pin only").
2. F5 F5 (camhold -> freecam fly), fly slowly then fast (Shift) through and next to the same bushes at (-2590, -6056, 6): fixed = leaves keep
   their shape, no blobs / streaks / branch bits in the sky; bushes may still bend near the CAMERA (title behaviour for a camera in a bush).
   Turn Jason's head into view: hair stays on his head.
3. Switch the title to its cinematic camera while flying: the zoom must NOT change (letterbox bars may still appear: not held).
4. Log once a second while flying: `hook calls` ~= fps, `flying` = hook calls, `global written` = flying, and read K vs R (above).
5. F5 to off: the title's own camera returns where it was (if it jumps to the freecam's place, the title reads the global back: report it).
6. Control: same flight with the switch off must still show the defect (A/B by the same key sequence).
NOT verified: everything live. Risk (GUESS): systems that read the global for gameplay (aim, audio listener, minimap) will follow the freecam
while the switch is on; the title's own camera may read it back (step 5).

## Correction 2 (user, 2026-12-06 eye run 101620): streaming does NOT follow the freecam
User: "oh right, yeah streaming does not folow the cam". Reverses the earlier "the game LOADS around the camera" and is against
FREECAM-MOTION-1's disassembly reading (CODE, never measured in game). Measured at that moment: player -2589.8,-6056.4; fly camera
-752.6,117.2 (6.4 km away); 2011 draws. Rule for benchmarks: teleport the player to the spot first (experiment `spot`), then pin
the fly pose within a few metres of it; a fly pose far from the player shows an unloaded world. Which title systems follow the
global camera vs the viewport copy stays U_Lim until FREECAM_CONSISTENT is eye-tested (it writes the global, so it may change this).

## FREECAM-FOLLOW-1 (Sonnet 5.5, routine implementation, 2026-12-06 11:xx; no launch; continued from a predecessor killed by the acct 4 limit)
Branch max/freecam-follow (worktree W\build-freecam-follow, based on integration ca38679d9). Module: victory-core `freecam_follow` (pure placement + a state machine + a live driver on the mod menu's 35 ms key timer). Code only, NOT run in a game.
### Why / what (CODE; contracts SILENT: host mod tooling behind VICTORY_MOD_MENU, no console rule claimed)
Correction 2 above: the world streams around the PLAYER, not the camera. While the free-fly camera flies, keep the ped near it. This changes GAMEPLAY STATE (the ped's position is title state) on purpose, only while flying, off by default: with VICTORY_FREECAM_PLAYER_FOLLOW unset nothing runs and nothing is written (byte-identical; the driver returns before taking a lock).
### Switches (launch variables, read once)
- `VICTORY_FREECAM_PLAYER_FOLLOW` = off (default) | `behind` (`1`) | `ground`. The launch value arms the feature and is the mode a flight starts in; the mod menu Game page row "Player follows camera" and the control port `follow {"mode":...}` change it live (off/behind/ground), only when armed (else refused). `follow` with no mode reports the counters.
- `VICTORY_FREECAM_PLAYER_FOLLOW_M` = 25 (metres; 1..2000): the ped is moved only when farther than this from the camera.
- `VICTORY_FREECAM_PLAYER_FOLLOW_BEHIND_M` = 4 (1..50).
- `VICTORY_FREECAM_PLAYER_FOLLOW_END` = `ground` (default: a moved ped stays on the ground under the camera) | `start` (back where it stood when the flight began).
### Behaviour
- `behind`: ped = camera - 4 m along the horizontal view direction, at the camera's height, pinned (teleport hold 600 frames, renewed while the flight goes on, so it neither falls nor takes fall damage). `ground`: heightmap under the camera (teleport without z, hold 45 frames), not pinned.
- RECOMMEND `ground` for eye work and benchmarks: it never leaves a ped pinned in mid-air, the ped stands on loaded collision, and it measures distance horizontally (a camera held 30 m above a pose is not "far"). `behind` is the user's idea and is kept (put it first in the eye check: it is the one that pins).
- Rate: not per frame. Moves at engage (first tick of a flight when the ped is farther than N) and whenever the camera-ped distance exceeds N (3D for behind, horizontal for ground). A `behind` pin renews when its hold ran out (counted `re-pinned`).
- Disengage (F5 / `freecam off` / menu / mode set off): the release runs inside `cam_disengage` BEFORE the control port's reply: the ped is left on the ground under the camera (or at its start with END=start); if the release is refused the pin is cancelled, never left in the air. A flight that never moved the ped releases nothing.
- Refused and counted, never guessed: teleport hook not valid (hook), in a vehicle (seat read; vehicle), seat unreadable / paused / no pose / no ped / out of range (other). A tick with ANOTHER request's teleport queued or held is `deferred`: nobody else's request is replaced.
- Interaction with tools-ab\ab.py: it ends the flight (`freecam off`) before each phase teleport, so the ped is released first and the harness teleport comes after; then it pins the fly pose at the spot. The ped is already within N of the pose, so `ground` moves nothing. `behind` uses 3D distance: if the pinned camera is more than 25 m above the spot it WOULD move and pin the ped in the air, so A/B runs use `ground` or no follow (default off = unchanged). VICTORY_FREECAM_CONSISTENT is independent (it changes what the hook writes to the camera, not the ped).
- Log, once a second while flying: `freecam follow (mode): 1 s: flying frames F, ticks T = moved + within + re-pinned + deferred + refused (vehicle, hook, other); unaccounted 0; camera-ped D m (worst W m); releases R (refused X)`, plus a once-only armed line and a `flight ended` line. `unaccounted` must be 0.
- Plate: a "player follows" row (behind/ground) under "fly camera" only while flying with follow on.
### Tests (own modules, through the lock; targeted, NOT check.py)
victory-core `freecam_follow::` 22 + `teleport::` 8 = 30 pass (placement maths behind not front/pitched, threshold 3D vs horizontal, engage/move/hold/renew, release ground/start, refused release cancels the pin, vehicle/hook/seat/pause refusals, another request not replaced, unaccounted 0 over a scripted run + a case that must be unaccounted, mutants of the move logic caught, config values + bad values, unset = off). victory-gpu `camkey::` 9 + `follow_command_is_refused_unarmed` + `the_player_follows_row_only_with_a_follow` = 12 pass (menu row step, port command refused unarmed, plate row).
### NOT verified
Everything live: that the teleport hook honours a 600-frame hold at camera height without damage, that the title's streaming then follows the ped (the whole premise: U_Lim until eyed), the draw count at a far pose, and the menu row. Vehicle refusal is by the input layer's seat read, tested with scripted reads only.
### Eye check (exe with this branch, `VICTORY_MOD_MENU=1 VICTORY_FREECAM_PLAYER_FOLLOW=ground`)
1. Stand on foot, F5 to fly (Correction 2 setup). Fly 1-2 km away over a few seconds. Log: "freecam follow (ground)" lines, moved >= 1, unaccounted 0, camera-ped under 25 m after each move (plus a few seconds of lag).
2. At the far place, read draws (get_stats / plate): expect the full ~5k, not ~2k, and the world loaded around the camera. Report the number.
3. Mod menu > Game > "Player follows camera": step to Behind; fly on; the ped must sit about 4 m behind the camera and not fall, and not be in the picture; step to Ground, then Off.
4. F5 off: the ped stays standing on the ground under where the camera was (log "flight ended: the player is left at ...") and is not frozen in the air. Repeat with `VICTORY_FREECAM_PLAYER_FOLLOW_END=start`: the ped is back where it began.
5. Get in a car, fly: the log shows `refused (vehicle ...)` counts, the car does not move.
6. Control: launch with the switch unset: no "freecam follow" lines at all, the ped never moves (the old defect returns).

## FREECAM-NOCINE-1 (Sonnet 5.5, routine implementation, 2026-12-06 12:4x-13:0x; no launch)
Branch `max/freecam-nocine` (worktree `build-freecam-nocine`, from integration e01d8a089), commit **db6529924**, on the merge train. Switch **VICTORY_FREECAM_NO_CINEMATIC=0|1** (default 0 = nothing runs, nothing pressed, byte-identical). Extra knobs: `_S` (keep-alive seconds, 8, 2..=30), `_PRESS` (`look` default | `jump`).
User report (eye run 123522, exe 2c0d45fe9, CONSISTENT=1): "cinematic camera still activates in freecam".

### Cause (what is known, labelled)
- **MEASURED (harness, 12-02/03; WORKBOARD archive)**: the cinematic camera is the title's IDLE camera: round preset angles every 30-50 s starting ~44 s after the world is shown, with the player standing on foot with no input. User facts (BENCH-STEP-1 s4): never in a vehicle; teleport re-pins alone do not reset it.
- **CODE**: under the free-fly camera the ped stands (the fly keys are not the title's), so the idle timer runs. The hook replaces rows + position only, so the idle camera's letterbox and FOV still show (FREECAM-MOTION-1 s1).
- **CODE**: the harness already keeps it off (start/driver.rs `Holder`: keep-alive press at a cadence + hand-back press), but its thread (`start_state::hold`) runs only after a configured start state is reached (VICTORY_START_*). A plain launch has none. Same class as the follow's seat-reader bug.
- **U_Lim**: which input resets the idle timer. The notes disagree: HOW-WE-MEASURE (J/L taps keep the camera fresh), BENCH-STEP-1 (user: camera movement does not reset it, moving the player does), WORKBOARD 12-03 ("idle camera now pans despite nudges"; "nudge build expected not to work per the user"). So the default `look` press may not be enough.
- **I_Lim**: the idle timer / flag itself is not found in the title (mod-addresses has no idle-camera symbol; commands are hashed in this build, MAX-ABHARNESS-1 s5). Switching it off at its source is the real fix; not done.
- Other trigger NAMED, NOT handled (**U_Lim**): the vehicle cinematic view (hold View = V / M here, in a vehicle) is a deliberate press by the user; the fly filter does not remove V/M; nothing is pressed in a vehicle.

### What was built (CODE; unit-tested; NOT run in a game)
- `victory-core/src/freecam_nocine.rs`: a state machine around the harness's own `Holder` (no duplicate cadence / hand-back logic), driven by "the free-fly camera flies". Counters shared with the harness (`start::note_keep`).
- Driver on the mod menu's 35 ms key timer (`camkey::nocine_tick`, next to the follow tick); the press goes through the control port's key path (`modmenu::press`), like the harness's. Unarmed: returns before any lock.
- **Control pressed (`look`, default): J then L, 100 ms each = camera stick left then right**, net zero. Nothing else: no left stick, no button, no trigger (test in victory-hle controls, both layouts: `the_no_cinematic_keep_alive_presses_only_the_camera_stick`; must-fail half: the `jump` key LShift = pad A is a button and is rejected by the same check).
  - On foot: a camera nudge, undone. In a vehicle: nothing is pressed (refused `vehicle`). Paused (pause / map / frontend / modal menu): nothing (refused `paused`). Mod menu interactive, or the title not in front: nothing (refused `menu or title not in front`). Seat unreadable: nothing (fail closed). Start state's own keep-alive configured: nothing here (no double press).
  - `jump` (opt-in): the harness's own LShift = pad A (jump / climb on foot; MEASURED 12-02: the ped jumped onto a car). The upper bound of what the harness did; use only if `look` fails the eye check.
  - Nothing of the user's is changed, so nothing is restored on disengage.
- Hand-back (a cinematic camera shows anyway: press at once, at most every 2 s): needs `VICTORY_CUTSCENE_WATCH=1` and `VICTORY_FREECAM_CONSISTENT` off (with it on, the final-camera read is the freecam's own, the gap says nothing). Otherwise the ticks are `unobserved` and the line says "hand-back detection NOT observed" (a zero is never printed as "seen on 0"). Prevention by cadence always runs.
- Seat reader: `mousehook.rs` also registers it when the keep-alive is armed (the follow's fd40310a1 fix, extended).
- Menu row: Game page, "Keep cinematic camera off in freecam" (only when armed). Control port: `nocine {"on":true|false}` (report only without `on`; refused unarmed).
- Per second while flying (and the second it ends), every tick in exactly one class:
  `freecam no-cinematic (look): 1 s: ticks T = pressed P (keep-alive K + hand-back H) + waiting W + not flying N + off O + refused (paused, menu or title not in front, vehicle, seat unread, start state holds); unaccounted 0; <cinematic camera seen on C of M observed ticks | hand-back detection NOT observed ...>; presses so far S, input polls that carried a press D`.
  `D` is the positive control that the press reaches the input layer (`modmenu::delivered_polls`).
- Contracts: SILENT (host mod tooling behind VICTORY_MOD_MENU, on by switch; presses a control for the user, same class as the harness and `press_keys`). Sources: notes graph (nothing new), code read by hand in the named files (graphify-code / kit / Exa not used: no kit question, no driver behaviour).

### Tests (targeted, through the lock, NOT check.py): victory-core freecam_nocine 17 + start::driver, victory-gpu camkey 2 new (row refused unarmed; the press is J then L in the input layer's key list) + control `nocine_command_is_refused_unarmed`, victory-hle 1 new: all pass (one cargo test run over the three crates with the filters; results 53 / 13 / 1 passed, 0 failed).
Must-fail cases: 7 mutants that ignore off / not flying / harness / pause / menu / vehicle / unread seat (each rejected by "never presses"), a mutant that never presses (rejected by the cadence test), a mutant that trusts the watch under CONSISTENT, a tick lost from the tally (shows `unaccounted 1`), Jump rejected by the camera-stick check.

### Eye check (exe with this branch; launch `VICTORY_MOD_MENU=1 VICTORY_FREECAM_NO_CINEMATIC=1`, with the usual FREECAM_CONSISTENT / FOLLOW)
1. Log at start: `freecam no-cinematic: armed ... (press: camera stick left then right (keys J, L) ...)`.
2. F5 F5 to fly (or the menu); stand still, hands off, about 2 minutes (the idle camera starts ~44 s). Expect NO letterbox bars / zoom change. Log each second: `pressed` +1 about every 8 s (keep-alive), `input polls that carried a press` rising by a few per press (positive control), `unaccounted 0`, `refused` 0 on foot with the title in front.
3. If the bars still appear: the line shows pressing continued (so `look` does not reset the idle timer: the U_Lim above). Relaunch with `VICTORY_FREECAM_NO_CINEMATIC_PRESS=jump` (the ped hops every 8 s) and repeat. If that fails too, the idle timer is not input-driven: next step = find it in the title (I_Lim).
4. Control: same stand-still with the switch unset: the bars appear after ~44 s (the reported defect).
5. Sit in a car, fly: `refused (vehicle ...)` counts, nothing pressed. Open the mod menu (interactive) while flying: `menu or title not in front` counts, nothing pressed. Pause: `paused` counts.
6. Menu row off -> `off` counts, no presses; `nocine {"on":true}` on the port turns it back on.
NOT verified: everything live (nothing was launched). In particular that the camera stick resets the title's idle timer, that J/L injected through the key path reach the title in a plain launch (the 12-03 board says press_keys J/L once moved nothing; later builds changed the input layer), and the hand-back half (not observed with CONSISTENT on).

## FREECAM-CONSISTENT-2 (Sonnet 5.5, routine implementation, 2026-12-06 14:3x-; no launch)
Branch `max/freecam-consistent2` (worktree `build-freecam-consistent2`, from integration 7d817252e). Code only; NOT run in a game. Tests below.
Sources: code graph not needed (files named; the question is title-internal); the title exe (`game_scarlett_master.exe` on disk: objdump of `.text`, a `.pdata` function table and a RIP-relative xref scan in scratch); the 142523 log (MEASURED). Kit and Exa: not used (no console guarantee question: host-side camera tooling).
Contracts: **CP-A14** is the rule this touches (a write of ours into title memory is a layer artefact the title must not tell; here the title CAN tell, by design, and only while OUR free camera flies = the same class as the teleport and the follow ped's writes: broken on purpose, under the user's explicit F5 / control verb). GX, MEM, WT, LD: SILENT (no title-visible state outside a flight). Our "title wins" design rule is not in play: the camera global is rewritten by the title every frame.

### 1. Default on
- `VICTORY_FREECAM_CONSISTENT`: unset / `1` / `on` = on; `0` / `off` = the old path BYTE FOR BYTE (the hook is the FREECAM-FLY-1 one; the global and the FOV are never written; the loader still verifies the global's address, a read-only 7-byte check, so a live switch can turn it on); `2` / `near` = on + the near-player experiment (below). A bad value = on + one warning. Parser `freecam::ConsistentMode::parse`; install `camfly::decide`.
- Why it is safe as a default: the free camera is still opt-in (F5 / the `freecam` verb). With flight off the consistent hook reads the global and the frame and writes NOTHING (test: every one of the 0xb0 bytes of frame and global equal before / after); it also notes the title's FOV for the next pin. A session that never flies is unchanged. The hook is installed only with `VICTORY_MOD_MENU` as before.
- Measured numbers: while flying, the title's culling / streaming decisions that read the global now follow the freecam. **For the conductor: re-baseline, or pin `VICTORY_FREECAM_CONSISTENT=0` in every measured arm that flies a pinned pose** (tools-ab and the profiles are NOT touched by this branch; eye profiles that set `=1` keep working).
- Declared with `launch_var!` in camfly.rs (default text now `1`), plus `VICTORY_FREECAM_NEAR_M` (4.5).

### 2. Near the player: the player is not drawn, the picture defocuses
- MEASURED (142523 frames, relayed): freecam closer than ~3.5 m to the player: player not drawn + defocus; beyond ~4 m normal. The title's own follow camera sits about 4 m from the player, so "closer than the title's own camera" is the trigger.
- MEASURED (142523 log, ~600 once-a-second lines): the title REWRITES the camera global every frame (`still ours 0, rewritten by the title` = flying frames), so every reader that runs between the title's write and our push sees the title's camera, and every reader after the push sees the freecam. Also the FOV: `title's replaced` = every flying frame (the title's FOV is not the pinned 39.2 deg on any flying frame).
- CODE: 29 `.text` sites read the global (position `+0x30..0x34`: 23 sites in ~20 functions, rows `+0x00/0x10/0x20`, FOV/near/far `+0x50..0x5c`, flags `+0xa3..0xa8`, `+0xac` in `0x41a59c0` / `0x4a21e40`). Looked at by hand: `0x3ddcd30` (1005 B): a camera -> entity probe (vector from the global's position to an entity, normalised, a 5.0 constant, a ray/LOS call chain, returns whether the first hit is that entity) = the nearest thing to a "can the camera see this ped" rule; `0x439b040` has the same shape (5.0). `0x28e0440` has squared distances 40 / 105 / 205 m (LOD ring, not 3.5 m). `0x3b0180` (5 kB) builds camera-relative data into the render buffer `0xa94bbb0`. No function holds a 3.5 / 12.25 constant (the thresholds may sit in tuning data). **Which reader hides the ped and focuses the DoF: NOT established by code = U_Lim.** (GUESS, labelled: the same readers as the hair, i.e. every reader after the push; the DoF focus follows the same camera-to-player distance.)
- Built (so the cause can be settled by one eye run, not guessed):
  1. Counts in the once-a-second line: `player within 3.5 m on N frames (player position known K, unknown U; closest X m)`; the log line and the eye (ped vanishes) then line up in time. `unknown` = no observation (the player position comes from the teleport tick, which needs the teleport hook), never "far".
  2. `VICTORY_FREECAM_CONSISTENT=2` (also `consistent {"mode":"near"}` live and the menu row): within `VICTORY_FREECAM_NEAR_M` (4.5 m, 0.5 m hysteresis) of the player the global is left to the title (no rows, position or FOV written to it; the viewport frame is still ours), beyond it the full consistent frame. Counted as `global left to the title near the player N frames`.
  3. How to read the A/B (one session, live verb): fly to 2 m from the player. `on`: player gone (the defect). `near`: player drawn and sharp => some reader of the GLOBAL does it (a reader-level fix then needs the reader found: the next step is `0x3ddcd30` and `0x439b040`); player still gone => it does not come from the global but from the viewport frame (position / FOV / near plane) or from the player's own state: next try is leaving the FOV pin off (`pinned_fov` is in `consistent`'s report) and logging the frame's `+0x54` near. `off` = the old path, to confirm the defect is new (it was not reported before CONSISTENT).
  Trade-off of `near`: within 4.5 m the hair and foliage are the title's camera's again (offset = freecam vs title camera, a few metres).
- Labels: reader that hides the ped / focuses: U_Lim. Fix = switch value 2: an I_Lim workaround (code), effect not seen.

### 3. No-cinematic hand-back under CONSISTENT: observable again
- Why it was blind (CODE): the tick's `cam_rendered_coord` decodes the global (`0x4f2b0e0`), which the consistent frame had written = the freecam, so rendered-vs-gameplay gap was meaningless; the keep-alive treated every such tick as `not observed` (correct, but forever).
- Now: the hook compares the frame it is handed (a stack copy of the global taken before the push) with what it wrote at the previous push. Different => the title rewrote the global => that frame IS the title's own camera (MEASURED rewrite every frame) and is kept (`freecam::title_camera_while_flying`). The tick's `camera_gap()` (cutscene.rs) uses it instead of the rendered read while flying with the frame on, and stamps `note_title_gap`; `freecam_nocine::usable_cut` takes `title_seen` (a gap within 1.5 s of this flight) and otherwise stays `None`. So "no hand-back happened" (`seen on 0 of M observed ticks`, M > 0) is now distinct from "not observed" (`NOT observed`), and the line says how many allowed ticks were not observed. `rendered_*` in `get_camera` is unchanged (still the freecam while flying).
- Per second line: `title's own camera seen on S of F flying frames (missed M; unaccounted 0)` (S + M = F is a counter rule with a test).
- Positive control (live, for the conductor): launch `VICTORY_FREECAM_NO_CINEMATIC=1 VICTORY_CUTSCENE_WATCH=1`, fly, `nocine {"on":false}`, stand still ~60 s until the idle camera's bars show: `cinematic camera seen on C of M` must go C > 0 (and a hand-back press follow). If bars show and C stays 0 while M > 0: the gameplay-camera read (`cam_gameplay_coord`, `0x3cd1e40` -> `0x5dad6b0`) is not independent of the global (its callees were not traced): U_Lim, then the detection cannot be had this way.
- Not covered: the first flying frame of a flight is `missed` by design (the global may still hold our previous flight's write).

### 4. Live switch
- Control port: `consistent {"mode":"off"|"on"|"near"}` or `{"on":true|false}`; no argument reports (mode, address_known, near_m, pinned_fov, every hook count, `unaccounted`). Mod menu, Game page: row "Freecam: title camera follows" (Off -> On -> Near). Both refused without the camera-frame hook.
- Safe because (CODE + MEASURED): the hook already runs in every mode; it reads the mode once per call; the title rewrites the global each frame, so a global we stop writing is the title's again one frame later (no restore needed); the FOV pin is only in the frame / global we wrote. A flight in progress keeps flying. Turning it on mid-flight takes the FOV pin from the last FOV the consistent hook saw (none if the session launched with `=0` and never flew with it: `flying without a pin` counts, the title's FOV then stays).
- A/B for the user's eye in ONE session: fly near hair, `consistent off` (hair follows the camera again), `consistent on`.

### Tests (targeted, lock, NOT check.py)
RESULT_LINE_PLACEHOLDER

### Not verified / labels
- Everything live: the default's effect on a plain session, the live flip in a real flight, `near` mode's effect on the ped / DoF, the title-camera sight rate (expect ~ flying frames - 1 per flight), the positive control above.
- The near-player cause by code: U_Lim. The player position for the diagnostic needs the teleport tick's live position (control write on); unknown is counted.
- Measured arms: re-baseline or pin `=0` (conductor).
