# FREEZE-FIX-1: SECTION_MB=2 prepared for 0.4.6 (branch max/freeze-fix), 12-01

Status: PREPARED, NOT RUN, NOT PUSHED, NOT RELEASED. MAX reads the diff before any run.
Worktree `W\build-freeze-fix`, branch `max/freeze-fix` off `exp/exp2-patches` e9129ed77.

## Evidence this rests on (already judged; not re-run here)
Three-arm eye run 2026-12-01 (WORKBOARD 23:05, exe 97ecb9c4, 256 lists, same save, 10 min per arm):
- unset: views' lock waited 4557 ms/s, longest single 4437.84 ms (hard freeze), tree flicker seen.
- `SECTION_MB=2`: 86 ms/s at worst, longest 23.5 ms, 0 stall headlines. User: "2 is best".
- `SECTION_MB=64`: 500-789 ms/s, longest 437 ms (heavier than 2).
- Trees: flicker identical at unset / 2 / 64 => section size does NOT fix the tree flicker; it stays open.

## What the branch contains
Base `exp/exp2-patches` e9129ed77 (0.4.5-exp2 line).
1. `d99cc6bbf` merge --no-ff of `max/section-mb2` 418779c4d:
   - `0a1560986` VICTORY_SECTION_MB (physical pages in sections of n MiB, off by default) +
     VICTORY_MAP_TIME (off). `xmem.rs`: `section_plan` / `make_section` / `allocate_pages`,
     `runs()`, `follows()`, `map_kept`, `map_alias_coalesced` per section (a view never crosses a
     section). Page numbers unchanged: `first + index * FRAMES`, one run.
   - `418779c4d` review fixes P1-A / P1-B: in-place section records and whole-section views are
     BTreeMaps keyed by handle (3,000 sections; a closed section leaves the record);
     MAP_TIME splits the wait for the views' lock from the hold after it, names our GPU threads'
     page-mapping copies apart from the title's calls, counts OS map/unmap calls and DirectStorage
     destinations through a buffer over a section's end. Census merges sections of one size only
     with the switch on. New tests with injected faults (must fail).
   - `e1409835d` VICTORY_CULL_COUNT (culling-program count, off) came with that branch's chain;
     it is not enabled by anything here.
2. `fdc8b437c` merge --no-ff of `max/exp2-declare` 2649b7f28: declarations for
   VICTORY_DESC_MIRROR_CAP, VICTORY_SKIP_UNREAD_TWINS, VICTORY_THIN_PEEPHOLE(_COPIES) (each
   beside its read, default 0; no read site changed).
3. Follow-up on this branch: declarations for VICTORY_CULL_COUNT and VICTORY_CULL_COUNT_HASHES
   (cullcount.rs, beside their reads, defaults "0" / ""), so
   `switches::tests::every_victory_variable_read_is_declared` passes (owed for 0.4.6 per
   MAX-MORNING; the exp2-declare commit did not include these two).
4. Release launcher: `play-coolfox/Play-mangrove.cmd` line 254 `set "VICTORY_SECTION_MB=2"` in the
   "0.4.5-exp2 defaults" block. `Play-mangrove-fg.cmd` and `Play-mangrove-rt.cmd` call
   Play-mangrove.cmd and inherit it. NOT set in `Play-mangrove-16gb.cmd` or
   `Play-mangrove-sweep.cmd` (decision left to MAX: not measured with thousands of sections on the
   low-memory variants; their defaults keep the old path).
5. `crates/victory-gpu/src/release_defaults.rs`: new test
   `the_release_launcher_starts_with_two_mib_sections` (value 2, no argument changes it,
   launch-only). Must-fail shown: with the launcher line set to 64 the test fails
   (`left: Some("64") right: Some("2")`, release_defaults.rs:196), then reverted.
6. `CHANGES.md`: the Unreleased SECTION_MB bullet now carries the judged numbers (eye run
   2026-12-01) instead of "Not judged".

## Code default stays off (byte-identical old path)
`VICTORY_SECTION_MB` is declared `victory_core::launch_var!("VICTORY_SECTION_MB", "0", ..)`;
unset/0/not-a-number => `section_plan` returns `[n]`, one `make_section(n, flags)` = the same
`CreateFileMappingW` with the same flags and the same page numbers as before. `VICTORY_MAP_TIME`
defaults to 0. Nothing else in the branch changes a default: all exp2 switches (CARD_STEPS,
WC_NO_BACK, UNIFIED_BACK, replan, DESC_MIRROR_CAP, SKIP_UNREAD_TWINS, THIN_PEEPHOLE(_COPIES)) and
CULL_COUNT stay as exp2-patches had them; FREEZE_HOLDER, TITLE_RAISE, MAP_TIME are diagnostics,
off unless set (the release launcher sets none of them).

## Contract view (kit 10.0.26100.9661, our contracts MEM.md; own words)
- MEM-A16 (same pages at many addresses show the same bytes): KEPT. Views of one page stay views
  of the same section page; the per-section view split does not change bytes. Test:
  `across_a_bound` (write through a, read through b).
- MEM-A22 (a page-mapping copy touches GPU tables only; the CPU sees what it saw): UNCHANGED /
  SILENT. The switch changes how many views a destination is split into, not whether we map a CPU
  view at a destination (the known VIOLATION recorded in MEM.md is untouched).
- MEM-A24 (flags no-hazard / 2 MB): UNCHANGED; the flags are dropped as before. SILENT here.
- MEM-A26 (CPU reads of write-combined memory work): UNCHANGED bytes. A title window over a
  section bound is `Cover::Scattered`, so `beside()` finds no address of ours and the landing goes
  through the title's own address (stat DIRECT) instead of our whole-section view; the direct path
  is the pre-existing one, the page-differ pass included.
- Not claimed by us: that Windows rebuilds a section's large pages under that section's lock. That
  is the tester's claim the three-arm run now supports MEASURED on this machine (one scene, one
  card, one driver); the kit is silent on it (KIT SILENT).

## Open points for MAX before a run
- The arm was measured at 256 lists (freezebatch settings). The release launcher's default is 32
  lists; SECTION_MB=2 at 32 lists was NOT measured. If the freeze verdict must hold at the shipped
  default, a paired 32-list run is owed (MAX decides).
- 16 GB / 8 GB launchers are left on the old path (see item 4).
- The tree flicker is independent of section size; this fix addresses the freezes only.

## Tests and build
- `python -I tools/check.py build-freeze-fix --base e9129ed77 --groups unified_back,keep_left,shadow,inplace,reuse,cullrb,launcher,smoke,menu`
  at HEAD fdc8b437c + the follow-up edits, then at 28ccbf1ff / 4c950a77c (same working tree):
  `unified_back 6/0; keep_left 0/0; shadow 87/0; inplace 14/0; reuse 0/0; cullrb 8/0; launcher 71/0; smoke 335/0; menu 151/0; NO NEW FAILURES`
  (log `check-logs\20261201-231015-build-freeze-fix.log`). The menu group is the one that holds
  `every_victory_variable_read_is_declared`.
- `release_defaults` tests: 5 passed (the new one included). Must-fail shown by setting the
  launcher line to 64: `release_defaults.rs:196 left: Some("64") right: Some("2")`, reverted.
- Build (through `tools\lock run --kind build --owner freeze-fix`): `cargo build --locked --release
  -p victory -p mangrove -j 8`, exit 0.
- Staged: `rel045-dev2-check/freeze-fix/play-coolfox/victory.exe` sha256
  `443068c3d75541fb010fa39a5341818ecc00e46f607da344bd2978bc25b3f088` (same as the built one);
  `--version` -> `victory 0.1.0` exit 0 (same text as the 0.4.5-dev.2 exe). `Mangrove.exe` staged
  at `rel045-dev2-check/freeze-fix/Mangrove.exe`. NO game run.

## Branch (for MAX)
`max/freeze-fix` at 4c950a77c: e9129ed77 -> d99cc6bbf (merge section-mb2) -> fdc8b437c (merge
exp2-declare) -> 28ccbf1ff (CULL_COUNT declarations) -> 4c950a77c (release launcher + test +
CHANGES). Not pushed.