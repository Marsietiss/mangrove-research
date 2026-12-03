# EXP4-SWITCH-DECLARATIONS: the 46 undeclared launch variables of the merged DLSS line declared (2026-12-03)

Branch `rel/0.4.5-exp4` in `build-rel-exp4`, commit `32e766b659615aa69c8ff37dd99ac5735c2e4dfe` (`32e766b65`)
on top of `7ff9f2548` (base `ceca2936a` = exp3). Not amended, not rebased, not pushed, not tagged, not published.
Declaration-only pass: 46 `victory_core::launch_var!` lines in 36 files, 50 insertions, 0 deletions.
No read site, no `Live`/`Custom` static, no choice list, no golden table, no launcher changed.
Clears the known exp3 failure `switches::tests::every_victory_variable_read_is_declared`
(the 46 names of the merged native-SR / TAA work; check log `check-logs\20261203-012717-build-rel-exp4.log` lines 366-411).
Precedent: EXP2-DECLARE-1 (2649b7f28, the four exp2 switches, same method).

## How each default was chosen
`launch_var!` compiles to nothing (a const name check, `victory-core/src/switches.rs:21-45`); the default
string is metadata: the value in effect with the variable unset. Every read site was read before declaring:
- 40 boolean opt-ins (`==Ok("1")`, `is_ok_and(|v| v=="1")`, or `crate::switch::on`, which is "set and not 0"):
  unset = off, declared `"0"`.
- 1 opt-out: `VICTORY_SERIES_X_DLSS_RESERVE` (xmem.rs:162, only `"0"` skips; unset holds the reservation on
  Windows, Wine always skips). Declared `"1"`, the value that reproduces the unset behaviour
  (tree precedent: `VICTORY_TEXTURE_KEEP "1"`, `VICTORY_GUARD_SPIN "1"`).
- 4 string/path variables, unset = none, declared `""`: `NATIVE_MOTION_SAMPLE_RECT` (NotPresent -> the default
  grid), `NATIVE_TAA_ARM_FILE` (var_os None -> no arm file), `NORMAL_PAN_TOKEN` (unset -> no token matches,
  study start refused), `SERIES_X_DLSS_ROUTE` (unset/empty -> the stock X route, strict preflight allowed).
- `VICTORY_PHOTO_FIXTURE_CHILD`: read inside an `#[ignore]` `#[test]` fn that is NOT cfg(test)-gated, so the
  scanner counts it as shipped. Unset fails the child-marker assert (the test refuses). Declared `"0"`,
  at module level beside the test.

## The one placement exception (declaration-only, no scanner change)
`VICTORY_SR_CACHE_KEYS` is read in `shader_cache.rs:280` (`note_sr_cache_entry`, diagnostics). `build.rs`
hashes the whole bytes of `shader_cache.rs` (plus the translator crate, Cargo.lock, rust-toolchain.toml)
into `VICTORY_TRANSLATOR`, the fingerprint prefixed to every cached shader translation. A declaration line
in that file would start every user's shader cache again; the test's own LET_BE comment
(`the_launchers_set_only_declared_variables`) records that declarations cannot go there. It is declared in
`descriptor/host/sr_provenance.rs` instead (the SR provenance/identity observer, which reads
`SR_BOUND_VIEWS` and `TAA_T146_READ`), with a comment giving the reason. The scanner takes `launch_var!`
anywhere in shipped code, and one declaration covers every read site. No scanner or made_switches
extension was needed. `shader_cache.rs` itself is untouched, so the fingerprint and every user cache survive.

## Multi-read variables (declared exactly once, beside the primary read)
| variable | declared beside | other read sites (covered) |
|---|---|---|
| VICTORY_NATIVE_PAN_SEARCH | native_pan_search.rs:6 | ab_pan_study.rs:36 |
| VICTORY_NATIVE_SELECTED_TAP | v_selected_tap.rs:3 | native_sr_bootstrap.rs:125, ab_pan_study.rs:36 |
| VICTORY_NATIVE_SR_PROVISIONAL | strict_router.rs:26 | native_sr_graphics_first.rs:14 |
| VICTORY_NATIVE_SR_STRICT | strict_router.rs:18 | strict_router.rs:51 (preflight 0/1 check); apps/mangrove/src/upscale.rs:121 is a launcher WRITE of "0", not an env read, covered by the same declaration |
| VICTORY_NATIVE_TAA_PHOTOMETRY | native_photo_observer.rs:9 | native_meter_landing.rs:25 (positive); native_temporal_trace.rs:100 and collector/mod.rs:16 are negative gates ("not 1") |
| VICTORY_NATIVE_TAA_T146_READ | sr_provenance.rs:20 (t146_on) | native_t146_read.rs:20 |

## Per-variable table: old effective default (unset) vs declared
All 46 match. "off" = the observer/producer/trace does not run; the gate expressions are unchanged.
| # | variable | primary read | unset behaviour | declared |
|---|---|---|---|---|
| 1 | VICTORY_NATIVE_GEOMETRY_TILES | streamline/native_sr/collector/mod.rs:15 | off (needs "1" and photometry not "1") | 0 |
| 2 | VICTORY_NATIVE_INSTANCE_TRANSFER | instance_transfer.rs:11 | off | 0 |
| 3 | VICTORY_NATIVE_INSTANCE_WRITER | instance_writer.rs:9 | off | 0 |
| 4 | VICTORY_NATIVE_LUX_PRODUCER | native_lux_submit.rs:26 | off (switch::on: unset = off) | 0 |
| 5 | VICTORY_NATIVE_MOTION_OBSERVER | native_motion_observer.rs:24 | off | 0 |
| 6 | VICTORY_NATIVE_MOTION_SAMPLE_RECT | native_motion_grid.rs:62 | none: the default grid | "" |
| 7 | VICTORY_NATIVE_OBJECT_MOTION | native_object_motion.rs:13 | off | 0 |
| 8 | VICTORY_NATIVE_OBJECT_PRECOPY | native_object_precopy.rs:8 | off | 0 |
| 9 | VICTORY_NATIVE_OBJECT_SOURCE | native_object_source.rs:3 | off | 0 |
| 10 | VICTORY_NATIVE_PAN_SEARCH | native_pan_search.rs:6 | off | 0 |
| 11 | VICTORY_NATIVE_SCATTER_BASIS | native_lux_submit.rs:46 | off (switch::on) | 0 |
| 12 | VICTORY_NATIVE_SELECTED_READBACK | native_motion_observer.rs:39 | off | 0 |
| 13 | VICTORY_NATIVE_SELECTED_TAP | v_selected_tap.rs:3 | off | 0 |
| 14 | VICTORY_NATIVE_SKY_BASIS | native_sky_basis.rs:29 | off (switch::on) | 0 |
| 15 | VICTORY_NATIVE_SR_CAMERA_FRAME | native_camera_frame.rs:18 | off | 0 |
| 16 | VICTORY_NATIVE_SR_ENCODER | native_lux_submit.rs:36 | off (switch::on) | 0 |
| 17 | VICTORY_NATIVE_SR_HISTORY_VETO | native_scene_history_veto.rs:14 | off | 0 |
| 18 | VICTORY_NATIVE_SR_LATE_SELECT | native_scene_switch_live.rs:23 | off (OnceLock launch read despite the file name; not converted) | 0 |
| 19 | VICTORY_NATIVE_SR_PROVISIONAL | strict_router.rs:26 | off | 0 |
| 20 | VICTORY_NATIVE_SR_SOURCE_ADAPTER | native_sr_source_path.rs:12 | off (switch::on) | 0 |
| 21 | VICTORY_NATIVE_SR_STAGE_FILLED_LENS | strict_owner.rs:514 | off (diagnostics) | 0 |
| 22 | VICTORY_NATIVE_SR_STRICT | strict_router.rs:18 | off: the ordinary route | 0 |
| 23 | VICTORY_NATIVE_TAA_ARM_FILE | native_temporal_trace.rs:69 | none: no arm file | "" |
| 24 | VICTORY_NATIVE_TAA_CAMERA | native_camera.rs:11 | off | 0 |
| 25 | VICTORY_NATIVE_TAA_LINEAGE | native_history.rs:18 | off | 0 |
| 26 | VICTORY_NATIVE_TAA_PHOTOMETRY | native_photo_observer.rs:9 | off (the two negative gates pass when unset, as before) | 0 |
| 27 | VICTORY_NATIVE_TAA_PHOTO_BULK | native_photo_bulk.rs:17 | off | 0 |
| 28 | VICTORY_NATIVE_TAA_PHOTO_PATH | native_photo_path.rs:11 | off | 0 |
| 29 | VICTORY_NATIVE_TAA_R_BUFFER | native_r_buffer.rs:8 | off | 0 |
| 30 | VICTORY_NATIVE_TAA_SCENE_WRITERS | native_history.rs:29 | off | 0 |
| 31 | VICTORY_NATIVE_TAA_S_EXPORT | s_photo_om.rs:9 | off | 0 |
| 32 | VICTORY_NATIVE_TAA_S_HISTORY_VALUE | s_history_value.rs:7 | off | 0 |
| 33 | VICTORY_NATIVE_TAA_T146_READ | descriptor/host/sr_provenance.rs:20 | off (diagnostics) | 0 |
| 34 | VICTORY_NATIVE_TAA_TRACE | native_temporal_trace.rs:30 | off | 0 |
| 35 | VICTORY_NATIVE_TAA_T_BLEND_EXPORT | t_blend_om.rs:12 | off | 0 |
| 36 | VICTORY_NATIVE_TAA_U_BLEND_COVERAGE | list.rs:1966 | off (diagnostics) | 0 |
| 37 | VICTORY_NORMAL_PAN_STUDY | ab_pan_study.rs:36 | off (needs all three "1" and no VICTORY_KBM) | 0 |
| 38 | VICTORY_NORMAL_PAN_TOKEN | ab_pan_study.rs:43 | none: no token matches, start refused | "" |
| 39 | VICTORY_PHOTO_FIXTURE_CHILD | native_photo_fixture.rs:30 | unset: the ignored fixture test refuses | 0 |
| 40 | VICTORY_RENDER_POSE_RECEIPT | ac_pose.rs:26 | off | 0 |
| 41 | VICTORY_SERIES_X_DLSS_RESERVE | victory-hle modules/xmem.rs:162 | held on Windows (only "0" skips; Wine always skips) | 1 |
| 42 | VICTORY_SERIES_X_DLSS_ROUTE | strict_router.rs:54 | empty: the stock X route | "" |
| 43 | VICTORY_SR_ADMISSION_TIMING | strict_admission_timing.rs:18 | off (diagnostics) | 0 |
| 44 | VICTORY_SR_AUX_VARIANT | pipeline.rs:401 | off (strict SR also enables it, unchanged) | 0 |
| 45 | VICTORY_SR_BOUND_VIEWS | descriptor/host/sr_provenance.rs:16 | off | 0 |
| 46 | VICTORY_SR_CACHE_KEYS | shader_cache.rs:280 (declared in sr_provenance.rs, see above) | off (diagnostics) | 0 |

## No behaviour change: the argument
1. The macro expands to `const _: () = victory_core::switches::declared(var, default, what)`: a compile-time
   name check that keeps nothing and runs nothing. The code still reads every variable exactly as before.
2. The diff is additions only (50 lines: 46 declarations, 3 reason-comment lines, 1 blank). Verified with
   `git diff --numstat`: 36 files, 0 deletions. No read site, no OnceLock/LazyLock, no `Live`/`Custom` static,
   no choice list touched. `perf.rs` untouched, so `map_decouple` index = level and every exp4 default kept.
3. The hashed inputs (shader_cache.rs, victory-shader/src, Cargo.lock, rust-toolchain.toml) are untouched:
   `VICTORY_TRANSLATOR` is unchanged, every user's shader cache survives.
4. The only generated change is metadata: the `LAUNCH` index table (build.rs writes it from the declarations),
   the control port's `list_registry` launch list, and `docs/switches.md` when asked. Launch-only variables
   enter neither `PORT`, `perf::ALL` nor the menu table, so every golden table
   (menu-table, perf-registry, port-list, switch-order) is unchanged.
5. The let-be list (`docs/switches-unregistered.txt`) was not touched: nothing added, nothing removed.

## Verification
All through `tools\lock.py`, shared external `CARGO_TARGET_DIR=target-rel-exp4` (the previous engineer's).

1. Registration test (the gate that failed on exp3):
```
test switches::tests::every_victory_variable_read_is_declared ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1325 filtered out; finished in 0.38s
lock: released test at 01:53:59 after 1m03s; exit 0
```
2. `python -I tools\check.py build-rel-exp4 --base ceca2936a` (groups selected by the diff vs the base,
   which includes the exp4 commit; base results cached from the 01:27 run):
```
group          passed  failed  new  known
unified_back   6       0       0    0
shadow         93      0       0    0
menu           154     0       0    0
launcher       78      0       0    0
replan         23      0       0    0
lock           119     0       0    0
ladder         0       0       0    0
smoke          327     0       0    0
foxcopyup      0       0       0    0
cpuonly_count  0       0       0    0
```
WORKBOARD line (quoted as printed; "+dirty" = the tested uncommitted tree, committed exactly afterwards,
the EXP2-DECLARE-1 precedent):
```
- 01:59 CHECK build-rel-exp4 7ff9f2548+dirty vs base ceca2936a: unified_back 6/0; shadow 93/0; menu 154/0; launcher 78/0; replan 23/0; lock 119/0; ladder 0/0; smoke 327/0; foxcopyup 0/0; cpuonly_count 0/0; NO NEW FAILURES; log check-logs\20261203-015423-build-rel-exp4.log
```
The menu group is fully green on the branch (154/0): the one exp3 menu failure WAS the registration
test, now fixed. The base ceca2936a still carries it (cached base result); nothing was let be or weakened.
3. Release build: `python -I tools\lock.py run --kind build --owner EXP4-DECL -- cargo build --release
   -p victory -p mangrove` (run in build-rel-exp4 with the shared target dir):
   `Finished release profile [optimized + debuginfo] target(s) in 47.50s`, lock released build at 02:00:38,
   exit 0. victory.exe rebuilt (15,592,448 bytes, 02:00:38; the LAUNCH index grew by the 45 new victory-gpu
   entries); mangrove.exe unchanged (its dependency graph did not change, cargo skipped it). Only
   pre-existing dead-code warnings. The commit contains exactly the tested tree (git status clean after).

## Disk
C: was 20.2 GB free at this session's start and 17.4 GB before this pass's builds: another session's
`build-count-batch` target (3.33 GB) and shared base-target growth landed between 01:42 and 01:48.
Nothing shared or shipped was pruned. After the test phase this worktree's own debug test target
(`target-rel-exp4\debug`, 6.55 GB) was removed, as the previous engineer did: free space back to
20.66 GB, above the 20 GB floor. The release artifacts (the exp4 exes and the rebuilt ones) are kept.
