# Codex task 2: F8 menu, player / weapons / vehicles / world (VIctory RTX 5080 line)

The user liked the cash controls (PR #16/#17). Next round: gameplay tools, inspired by what other VIctory forks already have.

## Where to look first (and port, with credit)
Survey the mod menus / trainer features in these GPL forks and port what fits, crediting the source PR or commit in each commit message:
- trustno1-coder/VIctory-NVIDIA, TaynanGT/Vice-Tay, Marvisak/VIctory, DoubleGhosty/cool_fox, DexNom/VIctory, Biskwit/VIctory-reloaded, fxceless forks.
- Port code only from GPL-3.0(-or-later) sources. **Never copy XCL code (xcl-dev/xcl).** Follow [the standing SDK research rules](CLAUDE.md#other-rules).
- Prefer their approach (how they find the title's player/inventory/vehicle structures) over re-deriving it; if two forks differ, pick the one with tests or the clearer address resolution.

## Wanted features (one branch + PR each, small)
1. **Weapons:** give a weapon set / all weapons, infinite ammo toggle, refill ammo. (Uses the same inventory path as cash if possible.)
2. **Vehicles:** spawn a vehicle in front of the player (a short picker list), repair / clean the current vehicle, flip upright.
3. **Player:** refill health and armor, god-mode toggle, clear wanted level, never-wanted toggle.
4. **World:** weather picker (if a fork has it), traffic / pedestrian density if available.
5. **Teleport:** to the map waypoint; save and load up to 5 custom spots (stored locally next to the mod settings file).

## Rules (same as task 1, plus)
- Base: latest `rtx5080/mod26` on `chezzuss`. Branches `rtx5080/menu-<topic>`, PRs against `rtx5080/mod26`.
- Keep the `SWITCHES` table and perf switch names untouched; append only. Don't change defaults. No shader, copy-model, `watch.rs`, `shadow.rs`, `xmem.rs`, `draw.rs` or `host.rs` changes beyond menu hooks. Keep the lists-in-the-air lock (<= 32).
- **Title addresses/offsets are game-derived data:** keep them in the local, uncommitted `mod-addresses.local.txt` (or resolve them at runtime by pattern), never hard-coded in committed files.
- Every write into title memory goes through the existing control-port / menu write path (`VICTORY_CONTROL_WRITE`), and each feature must fail safely (greyed out with a reason) when its address can't be resolved.
- Zero cost while the menu is closed. Don't launch the game; `modmenu` and `controls` tests must pass.
- Hand-back per PR: what it does, which fork/PR it came from, what to try in game. One WORKBOARD line per PR.
