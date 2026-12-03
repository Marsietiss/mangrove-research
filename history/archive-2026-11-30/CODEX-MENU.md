# Codex task: F8 mod menu improvements (VIctory RTX 5080 line)

## Base and branch
- Base: `rtx5080/mod26` (275e7547c) on the `chezzuss` remote (Chezzuss/VIctory).
- Work on your own branch, `rtx5080/menu-<topic>` (e.g. `rtx5080/menu-controls`). One topic per branch; small PRs against `rtx5080/mod26`.
- License is GPL-3.0. Never copy XCL code. Keep game data out of commits. Follow [the standing SDK research rules](CLAUDE.md#other-rules).

## Hard rules (other agents work on the perf/copy-model code in parallel)
- **Keep the `SWITCHES` table in `crates/victory-gpu/src/host/modmenu.rs` and every perf switch name exactly as they are.** You may add UI around them (grouping, labels, help text) but do not rename, reorder into new structures, or remove entries. New perf switches will keep being appended there by other branches.
- No changes to defaults, no shader changes, nothing in `watch.rs`, `shadow.rs`, `xmem.rs`, `draw.rs` or `host.rs` beyond the menu's own hooks.
- Keep the lists-in-the-air lock: `late_wait_lists` must not offer more than 32 unless `VICTORY_LATE_WAIT_LISTS_UNLOCK=1` (64/512 cause stretched meshes and a title crash).
- The game is CPU-bound (~45 ms/frame): menu code must cost nothing while the menu is closed.
- Don't launch the game yourself; the user and main test it. Tests: `modmenu` and `controls` suites must pass (`cargo test -p victory-gpu modmenu`, `-p victory-hle controls`).

## Tasks (in this order)
1. **Key rebinding in F8.** Today keyboard/mouse bindings live only in `victory.toml` `[controls]` (`crates/victory-hle/src/modules/controls.rs`: `ON_FOOT`, `VEHICLE` tables, `Binding`, `File`). Add a Controls page: list each action with its key(s), "press a key to rebind", reset to default, and save back to `[controls]` (keep the file's other sections and comments intact). Rebinding applies live.
2. **Mouse settings on the same page:** sensitivity, Y scale, invert Y, mouse capture (the `File` fields `mouse_sensitivity`, `mouse_y_scale`, `mouse_invert_y`, `mouse_capture`), saved to `[controls]`.
3. **Frame-time overlay toggle:** a small corner readout of fps / ms per frame (and frame-gen output fps when on), from the stats the host already computes; off by default; zero cost when off.
4. **Presets page:** "Quality" (frame generation off), "Smooth" (frame generation 2x, with a note that an NVIDIA Control Panel cap of 30 fps evens pacing), "RT" (shows that RT needs a relaunch with the `rt` launcher argument). Presets only flip existing live settings.
5. **Performance page safety:** group the live perf switches under an "Advanced (testing only)" heading with a one-line warning, so testers don't flip them by accident. Do not change any switch's values or defaults.

## Hand-back
Per branch: a PR against `rtx5080/mod26` with a short description, the test output, and screenshots-free notes on what to try in game. Add one line to `work\WORKBOARD.md`: `HH:MM CODEX: MENU <topic> PR #<n> ready`.
