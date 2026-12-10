# CAMERA-VERIFY-1 (2026-12-06) — why run 064336 read camera "unverified" in every sample

Branch `max/camera-verify-1` (worktree `build-camera-verify-1`), base `play/stack-merged` 641e4078a.

## Verdict: NOT a merge regression. The local address file was moved away, so the title bindings never loaded.

Chain (each step read in code / logs):

1. ab.py counts a sample only if the control port's `get_stats` "camera" is `follow` (ab.py:851-868, 941).
2. After the start state is reached with `VICTORY_CAMERA_KEEP` set, `start_state::hold()` (crates/victory-gpu/src/host/modmenu/start_state.rs:162-175)
   sets that field from `start::scene::now().camera_kind()` (crates/victory-core/src/start/scene.rs:73-88): `unverified` when `known == false`
   or no camera gap was ever read. (While settling, `Driver::camera()` also takes "follow" from the follow-camera updates (driver.rs:213-222): that is
   why the start-state line said `camera follow` and the settling rows said `follow`, then `unverified` at `reached` when `hold()` took over.)
3. `known` is only true once the title-thread tick publishes a read; the tick needs the cutscene watch, which needs the local bindings
   (`gameplay::configure` -> `BINDINGS`, crates/victory-loader/src/teleport/gameplay.rs:91; `cutscene::configure`, cutscene.rs:123).
4. `gameplay::configure` returns at once, setting nothing, when no address file can be read. `address_paths()` (crates/victory-core/src/teleport.rs:14)
   returned ONLY `VICTORY_MOD_ADDRESSES` when that is set. The launcher sets it to `W\mod-addresses.local.txt`
   (ab-launcher.cmd:291, env.txt:184 of both runs).
5. `W\mod-addresses.local.txt` no longer exists: the 06:22 W-root clean-up moved it to `archive\2026-12-06-root\misc\` (archive dir mtime 06:22:06;
   the file is byte-identical to `rel045-dev2-check\cause-b1-rev\play-coolfox\mod-addresses.local.txt`, sha256 prefix cee4d4e528f0bb09, 7110 bytes).

Evidence by run (victory.log, the `cutscene watch: local address lines missing ... all (no local bindings)` warning):
bindings ok: 032108, 032253, 033011, 033635 (the stack exe run, camera follow 60/60); WARN no bindings: 063242 and 064336 (both after 06:22).
So the break is in the files, not in 420c79a9 -> 641e4078a. The same cause explains the second symptom of 064336's reached line:
`clock NOT set (no clock control ...)`; the mod menu clock reads the same file (modmenu/clock.rs:64). Also 063242 (the ABORTED fast run) had it.

I checked and ruled out: start_state.rs / modmenu.rs diffs 420c79a9..641e4078a (only `press(b"F")` and the strict_primary stats member),
scene.rs / driver.rs / camera.rs (unchanged), cutscene.rs (`is_multiple_of`, same meaning), camkey.rs (F5 hold, new, not on the camera field),
launcher env diff (MOD_MENU, MENU_INPUT, MENU_FRAME, LOG filter, lazy switches: none touch the bindings).

Label: I_Lim (our launcher/code path depended on a file in a place the clean-up is allowed to move; code gave no fallback and logged nothing at the default
log level). Not hardware, not understanding.

## Fix (title-visible behaviour unchanged)

- `address_paths()` now returns the named file FIRST, then the exe folder and its parent (was: the named file alone). Every user takes the first readable
  file (loader gameplay.rs, modmenu clock.rs, waypoint.rs), so a named file that exists wins exactly as before; one that is gone falls to
  `mod-addresses.local.txt` beside the exe (the rig copy in play-coolfox is the same bytes). Pure helper `address_paths_in(named, exe_dir)`.
- `gameplay::configure` logs one warn when NO file can be read, naming the paths tried (was: silent; the only trace was the cutscene warn).
- Contracts: SILENT (this is host tooling for local trainer addresses, no XGDK rule); no title-visible change.

Tests (crates/victory-core/src/teleport.rs): `a_missing_named_address_file_falls_back_to_the_exe_folder` (the must-fail: the old code returned the missing
named path alone, so no readable file), `a_named_address_file_that_exists_wins`, `unset_gives_the_default_places_only`.

## Immediate remedy for MAX (no rebuild needed)
Either put `mod-addresses.local.txt` back into the W root (and `tools\root-allow.txt`, otherwise the next clean-up moves it again), or point the launcher
at `play-coolfox\mod-addresses.local.txt`. I did NOT touch the W root. With this branch's exe the existing launcher works as is.
Suggested ab.py guard (not done, outside my scope): refuse to start a run when the file named by VICTORY_MOD_ADDRESSES is missing.

## Sources
graphify-code: yes (driver.rs Report/Driver::camera, scene.rs, address_paths node, affected for configure/apply). graphify-kit: not used (no title-visible
kit question). graphify-notes: not used (answer came from the run folders and code). Exa: not used (no driver/D3D12 question). Hand reads were of named
ranges after the graph located them; the run logs/env.txt/ab-launcher.cmd of the two runs were compared with one-file scripts.

## Status
(filled in below after build + check)
