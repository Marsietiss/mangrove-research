# TREE-POPIN-1 (2026-12-06): camera-turn tree pop-in -> the DPP row-mask fix, behind a switch

Branch `max/tree-popin` (worktree `build-tree-popin`, off `integration` c14ded53c). Switch `VICTORY_DPP_ROW_CONSOLE=1` (launch only, default off).

## Cause (what we hold)
- CODE + MEASURED (unit test on hardware): the contributor's DPP row-mask bug is still in integration.
  `crates/victory-shader/src/emit/lower.rs` (DPP write masks, `row_lane`): in a console wave64 program split
  over host waves of 32 (`halves`, the default form on the 5080 for every wave64 compute program not in the paired
  form), the row index comes from the HOST lane, so the host wave holding console lanes 32-63 reads row-mask bits 0-1.
  `row_mask 0xC` writes nothing there. The fix was written and tested by a contributor on `chezzuss/fix/dpp-rowmask`
  (3b21ea72f test, 1ad4a4cb9 fix, DPP-ROWMASK-1: "Wave32, row_mask=0xC, console lane 32: actual 17, expected 42"
  before, 768 lane checks pass after) and was never merged (`git merge-base --is-ancestor 1ad4a4cb9 integration` = no).
  The pop-in lead list of 12-02 01:1x named it first (archive WORKBOARD L2512); CONTRIB-DPP-ROWMASK.md.
- CODE (why it hits culling): `row_mask 0xC` is how a GFX10 wave64 scan adds the lower half's total (lane 31) into
  rows 2-3. Without it the upper 32 lanes' prefix sums omit the lower half: stream-compaction offsets of a cull
  (WavePrefixSum -> output slot) collide and the wave total is short, so visible instances are lost from the list.
- GUESS (not shown): that the title's tree/foliage cull (CS_Tree_BatchCull*, TREE-VANISH-2) uses such a scan, and that
  the loss shows as late appearance on a turn (newly visible instances go through the compaction; ones visible last
  frame may come from a kept list). No shader dump checked; the run below decides.
- Checked and NOT the cause (existing evidence): two-copy read (TREE-TWOCOPY-1: 0 DIFFER over 200k records); lost
  shader writes = the FLICKER, fixed by LAZY_HOLDBACK (separate symptom by the user's eye). MAX's late-landing guess
  (visibility read back through copy-back/lazy landing): TREE-VANISH-2 sec. 8 found a fixed 2-frame delay independent
  of lists in flight and of look-down length (n=2) and no host field moving at the events; not ruled out, not fixed here.

## Fix
`lower.rs` `row_lane`: when `halves` is set, the mask's halves differ (`rows & 3 != rows >> 2`) and the switch is on,
the row comes from `console_thread()` (bits 4-5), as in the contributor's commit. Symmetric masks, the paired form and
native wave64 are untouched. `shader_cache.rs`: the switch enters the cache key only when set (off keeps every old key).
Declared with `launch_var!` beside it. Cost: 0 ms off; on = one extra add for the affected DPP ops only (none measured).
On = new cache key: the first ON launch translates every shader again (cold pipelines = their own hitches; warm first).

## Tests (targeted, through the lock)
`emit::wave64_tests::dpp_row_mask_selects_console_rows_on_wave64_and_split_wave32`: on = all 6 masks x 64 lanes
correct on the split Wave32 form on hardware (5080); off = asserts the OLD wrong answer (0xC leaves console lanes
32-63 at the sentinel) = the must-fail case pinned (the on-case fails without the fix: shown by the contributor and by the
off half). Result line: see WORKBOARD.

## Contract
TX/CP wave rules: keeps the console's DPP semantics (row mask per console row of 16 lanes, wave64) - the fix restores
the console behaviour; off path breaks it as before. Shader cache key: SILENT (host-only).

## Validation arm for MAX (one launch per arm; switch is launch only)
Same exe, FAST profile, helipad pose (`tools-ab\pose-shop.json` spot + fly camera), warm cache for BOTH arms (an ON arm's
first launch re-translates: run it once to warm, or drop the first 2 min).
Script (control port): at the pose, `set_camera` yaw = pose yaw; every 4 s alternate yaw +180 deg (look away) and back
(look at the trees), 6 cycles, also 2 cycles of pitch -60 deg and back (the "horizon, down, horizon" the user named).
`VICTORY_POP_WATCH=<window covering the cycles>`, `VICTORY_POP_FOLDER=<run>\pop`.
Arms: A = `VICTORY_DPP_ROW_CONSOLE` unset, B = `VICTORY_DPP_ROW_CONSOLE=1`.
Read: popwatch blips / steps / lone blocks per return-to-trees (first 5 frames after each return), and the saved
pictures at the returns; user eye on B if counts drop. Also look for any NEW wrongness on B (water, shadows: the fix
changes every split-wave64 program with an asymmetric row mask).

> SUPERSEDED 12-06 14:1x by notes\current\TREE-POPIN-1.md: the DPP row-mask lead does not reach the tree culls (they use row_mask 0xF only); cause and fix there.
