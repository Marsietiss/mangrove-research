# ZEROCOPY-W4A-M1: M0 port and M1 class (Sonnet, 2026-12-01)

Count level only: nothing the title can meet changes. Branch `max/w4a-slice` (worktree `build-w4a-slice`) on 2f35691b6. Labels: CODE / MEASURED (test run) / EXA / KIT / GUESS.

## M0 (f7eba943c)
Merge of `max/w4a` 5946d6621 (carries the wire W1-W4a and the inplace_land line). Two conflicts, both in the hand-kept switch tables the registry replaced (`perf::ALL`, `modmenu::SWITCHES`): the registry's form kept, the two `Live` statics max/w4a added (`inplace_land`, `inplace_private`) stay and are indexed. One fix: `VICTORY_INPLACE_LAND_MB` had no `launch_var!` (registry test). Off = as before. check.py vs base 2f35691b6: no new failure (inplace: 3 known older failures, see the board 05:18 and the check groups; they are not compared with a base build here).

## M1
- `Class::Rmw` (between W4U and narrow). Every `buffer_atomic_*` (and `_x2`) is `Unit::Atomic` and a program with one has floor `Rmw` whatever the view, the place or a root view. Never W4A, W4G or leased. Beside narrow / unknown it stays the better of those two (narrow, unknown win). Odd atomics (tfe, lds, format) stay unknown.
- Test `an_atomic_program_is_never_w4a`: 9 atomics x 6 places x 5 views, both orders beside a plain store, narrow / unknown, positive control (plain store = W4A). **Red on the old code** (M0 tree, probe version of the same assertion: `left: W4A right: W4A`, `buffer_atomic_add` on a structured view). writer/tests.rs:421-424 (asserted atomics W4A / W4G) rewritten.
- One writer ever: `Tracked.writer` per 64 KiB block (first copy, by `Arc::as_ptr`, from the submission's declares and from candidates), another copy sets `mark::SECOND`, which keeps the block out (`KEPT_OUT`). Tests `a_second_copy_on_a_block_keeps_it_out`, `a_submissions_declare_names_each_copy_as_a_writer`.
- Straddle: out of `KEPT_OUT` (a W4A block with it is leasable; class W4G / W4U still is not leasable anyway). The mark and the per-class count are kept and printed. Test `a_straddle_does_not_keep_a_w4a_block_out_but_is_counted` (control: OTHER still keeps out).
- Descriptor proof: `victory-shader` `a_program_that_changes_a_loaded_descriptor_does_not_translate`: base moved, stride set, record count changed each fail with "a descriptor changed after loading"; the control (no change) translates. So **the proof is not killed**: such a program is never drawn.
- Line per second (new, last of the count lines): `inplace_private: count slice, a second: CPU put by class, MB a frame: W4A Rmw W4G W4U narrow unknown; candidate blocks N (one writer, a second writer), of them leasable; blocks with a second writer; straddle over the run (in W4A blocks)`. The declared-MB line carries Rmw too.

## Review of writer.rs, line by line (for a W4A store that is not whole aligned dwords by code and view)
Checked: `unit` (every encoding), `view_unit`, `place` (soffset: NULL and inline constants 128..=192 multiple of 4; registers = unknown -> W4G at best; exec / vcc-like / other constants / literals = loose -> W4U; immediate multiple of 4; offen / scalar-none -> Register), `instruction`, `Program::on` (start multiple of 4, not root; indexed needs stride multiple of 4, raw views' stride unknown -> W4U; format stores need element size multiple of 4 and a fixed place), `Target::of`, `element`, `copy`, `judge` (spilled = unknown, no store found = unknown), `bytes`.
Found:
1. **P0, fixed:** atomics were W4A (read-modify-write classed whole stores).
2. Not modelled, not checked (GUESS-level residual): a V# with SWIZZLE_ENABLE / ADD_TID. EXA (a third-party probe write-up, untrusted) says silicon addressing changes then; our translated store runs on the host view, so alignment follows the host view, but I did not read the translator for swizzle (grep: none in resource.rs).
3. Residual: the copy key is the Shadow's address; a copy freed and made again at the same address looks like the same writer (undercounts `SECOND`). The design says a copy made again is struck; not built here.
4. Residual: texture image stores are `Unit::Texture` (not a buffer's host copy); their CPU read-backs are marked (`cpu::TEXTURE`) and keep a block out, as before.
5. Everything else: no W4A path found that is not a whole dword (or wider) at an address that is a multiple of 4 by code (immediate, scalar offset constant) and view (start, stride). A declared range is the whole view, so the class is conservative for partial writes.
The straddle count is the only empirical check: not run here (no game).

## Not done / not checked
No game run. Counts per second are unit-tested only. `inplace` group's 3 known failures are the board 05:18 ones, not re-proved on the base.

## Sources
Code graph (`graphify explain declared_writes`): callers `submit` host.rs:11310 and `joinable` 6374; the snapshot predates inplace_land, so the new files are not in it. Kit graph (`query_graph`): atomics / alignment query returned only the GDKX docs on D3D12X write-value calls and a VMEM atomics whitepaper node (title "Atomics"); nothing on descriptor stores (as the design says, SILENT). Exa: AMD RDNA2 ISA reference (atomics with out-of-range VGPRs are nullified), and a third-party buffer-swizzle write-up (finding 2).
