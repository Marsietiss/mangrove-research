# RT-SPOTTY-1: spotty ceilings and blocky glass with host RT + Larp's programs (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-spotty` (worktree W\build-rt-spotty, from integration 0ce95f9e8). Evidence run: 20261207-073029
(exe 0ce95f9e8, Series X, host RT shadow, RT_SITES=host, RT_REFLECT=1 (+RESOLVE), PROGRAM_REPLACE=all, SIG=rows,
HOST_RT_POOL=1, TILE_LISTS=both, unified_back=1). Labels: MEASURED / CODE / KIT / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. What the pictures show (MEASURED by eye on the saved pictures)
- Ceiling (R19-user-spotty-ceiling-0734): large soft dark patches near the top, small white dots everywhere, also on the red
  soffits. Probe-sized blotches plus single-ray specks.
- Glass (R19-user-spotty-glass-0734, R19-miss-title-0737, R19-user-frames-0744-1..4): the reflection is made of blocks about
  8-16 output pixels wide with stair-stepped edges (sky, tree line, the character's silhouette). With the camera still, the
  blocks CHANGE between frames 1.5 s apart. The frames, sign and wall are sharp: only the reflection signal is broken.
  Switching reflection_miss from black to title did not remove it.
- Both are temporally unstable patterns the size of a bin, tile or probe. A missed object would give a hole with the
  object's shape, and a denoiser fault would give a smooth smear. Neither gives blocks that change with the camera still.
  (Reading: GUESS, from shape.)

## 1. What is ruled out, and how
| candidate | evidence | label |
|---|---|---|
| missed instances | 99.99-100.00 % of ~5,800-6,900 answered, unaccounted 0, pooled counts zeroed 120/120 (hostrt line, run 073029) | MEASURED |
| Larp's pixel programs refused | c3f65a5e 1.00 replaced; 7c649c42 0.39 replaced later; dispatches 21.8 of 21.8 replaced (progreplace line) | MEASURED |
| ambient stand-in | `ambient stand-in (VICTORY_AMBIENT): held off: the host answers the screen probes' rays` (05:31:01) | MEASURED (once per run; held for f22a76fc only) |
| miss image zeroed | 0-22 of ~500 miss dispatches per 10 s 'zeroed', and the blocks stay with reflection_miss=title (picture 0737) | MEASURED; not the main cause |
| structure flags / winding | instance flags cut `& 0x0F`, geometry flags `& 3`, same as Larp's rt.rs (CODE, hostrt/build.rs `INSTANCES`, l.2009; Larp rt.rs l.2621) | CODE |
| the pool (HOST_RT_POOL=1) | the blotches were already seen at 02:09 in run 020727, before the pool was in any profile (WORKBOARD 02:14; first pool run 025524) | MEASURED (by eye + profile history); the pool can still add to it |

## 2. [S1] + [S2]: the cause found by code (one cause for both)
**The RT chains write small lists on the card each frame, and nothing keeps the title's stale bytes out of them.**
- CODE (Larp's replacement headers, ref/larp-20261207/shaders/replace, the console programs' own reading): every tracer of the
  reflection chain (`RaytraceVBuffer_RayBinning_ShaderBinning_*`), the screen probes
  (`ScreenProbes_TraceRays_*_ShaderBinning`) and the irradiance cache sorts its rays by material. Once a wave it adds each
  bin's lane count to a buffer (`buffer_atomic_add` from the first lane). Those bins, the ray / probe lists and the indirect
  arguments of the per-material hit-shading passes (`CS_RaytracingResolve_*`) are written by the card and read by the card
  in the same frame. `CS_SortRayTiles` (a1bf269d) sorts the classified ray-tile lists.
- CODE (`tile_lists.rs` module doc, SHADOW-TILES-1): in our emulator such bytes still have host copies that are title
  buffers. They are refreshed from title memory where the write watch says the page changed, and title bytes are put in
  under a flight's shader writes. Title memory there holds only what our copy-back left (an older frame's), or the CPU's
  bytes sharing the page. The module names the result for the shadow chain: "16-pixel tiles of another frame's shading,
  which come and go with the load". For the shadow and fog chains we keep those bytes out (`VICTORY_TILE_LISTS=both`).
  The RT chains are not in its MAKERS list, so their lists get no protection.
- MEASURED (run 073029, tile_lists line): this happens all the time. For the shadow chain alone, 15.85-16.00 refreshes a
  frame asked title bytes over card-made tile data (all left out by `keep`), plus 6.5-6.9 a frame put in under flights'
  writes (left out). The RT chains' lists live in the same kind of memory. No line counts what happens to them: NOT
  OBSERVED until the new switch's `count` mode.
- What it does to the picture (GUESS, from the mechanism; matches all five pictures): a bin count, offset or argument from
  another frame makes whole bins or tiles of rays shade with another frame's list. In the reflection (half resolution, then
  upscaled), bins and tiles map to blocks of screen pixels: sky in one block, dark or wrong in the next, changing every frame
  with the load. In the screen probes, a probe's rays shade with the wrong records or are skipped. Blotches come from
  probe-sized patches after the probe interpolation. Specks come from single rays that take another frame's hit (sky).
- Why Larp does not show it (GUESS): Larp's memory model does not refresh card-made buffers from title memory. Its tracers,
  the same programs we now run (replaced 21.8 of 21.8), see only the card's bytes.
- Contract: CP-A19 / CP-A25 (submission order, title bytes made current at submission) are kept for every byte the title's
  CPU writes. `keep` leaves title bytes out only of ranges a maker's shaders wrote. The title's own memory is never written
  by this mechanism. The open risk is that a CPU write inside such a range is dropped from the host copy while kept. It is
  the same risk the shadow chain's `keep` took (SHADOW-TILES-1, reviewed as TILE-LISTS-REVIEW). So this needs an
  independent review before `keep` becomes a default. SILENT on RT (no RT contract file).
- Label: the mechanism is CODE. That it is THE cause of the pictures is a GUESS until the count line in sec. 4 reads
  nonzero and the picture changes on `count` -> `keep`. If the count line reads 0 refreshes with ranges held (observed),
  this cause is ruled out, and the next candidates are in sec. 5.

### The fix (built): `VICTORY_RT_TILE_LISTS` (LIVE, launch default `off`)
- `crate::tile_lists::RT_MAKERS`: 24 programs (6 reflection V-buffer tracers, 8 screen-probe tracers, 4 irradiance-cache
  programs, 4 primary / alpha V-buffer gathers, PPR, CS_SortRayTiles). Names and hashes are from Larp's replacement
  headers (credit: Larp, GPL-3.0-or-later). No code was copied.
- `off`: nothing noted, nothing counted. Every new path is one atomic load and then the old code; the shadow chain's line is
  unchanged.
- `count`: at each bind of an RT maker, its table UAV views of at most 1 MiB are noted as RT tile data (their own list, 256
  ranges, apart from the shadow chain's 64). Every refresh of a shader-written copy that asks title bytes over them is
  counted (refreshes, of them copied, put in under flights' writes). Nothing is kept: the same bytes as `off`.
- `keep`: those title bytes are left out of the RT ranges (refresh and under-flight paths), whatever `VICTORY_TILE_LISTS`
  says. With `VICTORY_TILE_LISTS=fence|both`, a UAV barrier is recorded before each RT maker and before each dispatch
  whose indirect arguments lie in RT tile data (the hit-shading passes). This also covers a missing barrier between the
  bin counts and the indirect dispatches that read them.
- The ranges go with their memory (free / unmap / remap / reserve hooks, `let_go`, `held_any`).
- New clause on the `GPU tile lists` line (target `victory_gpu::host`, every frame line), shown only when something RT was
  counted: `RT chains' tile data (VICTORY_RT_TILE_LISTS=<mode>, fencing by VICTORY_TILE_LISTS=<mode>, RT-SPOTTY-1), per
  frame: B binds of the RT makers; title bytes over RT tile data: R refreshes (C of them copied, K left out), U put in under
  flights' writes; N RT ranges held (...); <verdict>`. Verdicts: `NOT OBSERVED` (binds but no range taken: 0 here is no
  observation), `no title bytes asked` (observed zero), `went IN (count only)`, `LEFT OUT (keep)`.
- Files: `tile_lists.rs`, `perf.rs` (the live switch; registered by the build's scan, menu name `rt_tile_lists`),
  `draw.rs` (`tile_lists()` noting + fence), `shadow.rs` (`update_inner`, the under-flight check, `tile_lists_kept`),
  `watch.rs` (`held_any`).
- Not done: the golden switch tables (`tests/golden/switches/*`) were not regenerated
  (`VICTORY_SWITCH_GOLDEN_OUT`). The new row is `rt_tile_lists VICTORY_RT_TILE_LISTS off,count,keep`.

## 3. Tests (module only, through tools\lock, owner RT-SPOTTY-1)
- `tile_lists::tests::the_rt_makers_are_the_tracers`: 16-hex, unique, apart from the shadow makers, default `off`.
- `tile_lists::tests::rt_ranges_are_kept_only_with_keep`. Must fail if `off` notes, if `count` keeps or fences, or if `keep`
  does not keep or fence the arguments. Also checks that a freed range goes.
- `tile_lists::tests::the_rt_clause_says_what_happened_to_the_bins`: none when nothing was counted, NOT OBSERVED, observed
  zero, went IN, LEFT OUT.
- `shadow::land_tests::rt_tile_data_takes_title_bytes_only_when_not_kept` (D3D12 device, the 5080). In `count`, a refresh
  puts the title's bytes over the bins: the defect is reproduced. In `keep`, the refresh copies everything but the
  256-byte range, and the bytes at its edges are the title's.
- The existing `kept_tile_lists_take_no_title_bytes` and the other `tile_lists` tests are run beside them to check the
  shadow path is unchanged.
- RESULT (tools\lock, exit 0): `12 passed; 0 failed`, the D3D12 device test on the 5080 included (`W\logs\rt-spotty-1-test1.log`). Commit 0f652d0cc.

## 4. [S3] The ONE launch (MAX runs it; I launched nothing)
Profile: the 073029 one (Play-reflect19: Series X, VICTORY_HOST_RT=shadow, RT_SITES=host, RT_REFLECT=1, RT_REFLECT_RESOLVE=1,
PROGRAM_REPLACE=all, PROGRAM_REPLACE_SIG=rows, HOST_RT_POOL=1, TILE_LISTS=both) on the train exe with max/rt-spotty, plus
**`VICTORY_RT_TILE_LISTS=count`**. Spot: the user's glass doors from R19-user-frames-0744 (character still, facing the four
doors), then indoors under the diner ceiling (R19-user-spotty-ceiling-0734). Log targets as in 073029
(`victory_gpu::host=info` is enough for the line). Steps, each about 20 s, camera still:
1. A = `rt_tile_lists=count` (launch value). Read the frame line's `RT chains' tile data` clause and take 2 screenshots
   1.5 s apart at the doors.
   - `NOT OBSERVED` -> the views were not found (the noting failed): no verdict; tell me the line.
   - `no title bytes asked ... (ranges held: observed)` -> this cause is RULED OUT (MEASURED); go to step 4.
   - `R refreshes (C of them copied ...)`, `went IN` with C > 0 or U > 0 -> the card's lists were overwritten in the window
     (MEASURED that the hazard fires on RT data).
2. B = set live `rt_tile_lists=keep` (control port / menu). Same two screenshots. Line: `LEFT OUT (keep)`, waits before the
   chains' passes rise by about the RT binds. Judge: the blocks in the glass stop changing and the reflection is whole =
   cause confirmed for S2. Then walk inside: blotches and specks gone = cause confirmed for S1.
3. A again (`count`), B again (`keep`): ABAB, same spot, so the picture difference is the switch alone.
4. Same launch, other candidates, each a live switch and its own A/B at the same spot (only if 1-3 leave something):
   - `reflection_miss` title <-> black: only the miss-image share (picture 0737 already says it is not the main part).
   - `ambient` off <-> estimate: the log already says held off; a change on screen would mean the hold-off misses a
     role (new finding).
   - `tile_lists` both <-> off (with rt_tile_lists=keep, keep still acts; only the fences go): with `off` the RT barriers
     go, so a change here = a missing barrier rather than stale bytes.
   - `indirect_batch` launch <-> 0 and `indirect_window` launch <-> 0: a change = our batching / windowing of the indirect
     hit-shading dispatches (their argument reads).
   - Launch-only (not separable in this launch, next one): `VICTORY_HOST_RT_POOL` 0 vs 1 (pool reuse);
     `VICTORY_PROGRAM_REPLACE` off (our translated tracers: blotches were there too at 02:09); unified_back 0.
5. Frame dumps: `dump_next_frame=1` needs `VICTORY_CAPTURE=<folder>` at launch AND a diagnostics build (`modmenu.rs`
   Change::DumpNext; otherwise it says so). It saves the PRESENTED frame only, as PNG (half size), plus the draws of
   that frame at debug level for frames in `VICTORY_CAPTURE_FRAMES`. There is no dump of the denoiser's or the
   resolve's own inputs and outputs (I_Lim: `capture.rs` writes the swap chain image only). The nearest observer of an
   intermediate image is `VICTORY_RT_PROBE=1` (rtprobe.rs: nonzero texels of the miss image and of the first hit-shading
   image every 10 s). It crashed once (0xc0000094, run 015416) and is guarded since 01163cb94. It shows whether a
   hit-shading image is filled, not where it is wrong. For the eye: screenshots (`screenshot` / the recorder) 1.5 s apart
   at each A/B phase are the evidence.

## 5. Other differences from Larp still open (not fixed here)
- Positions pool (Larp `rt.rs`, ~5k lines): Larp's 6 reflection V-buffer tracers read the hit triangle's positions for
  their facing test (console 0x9B4C-0x9B60). Ours bind none, so every hit takes the no-copy branch and the facing test is
  skipped (CODE: 6d7fe774.compute.hlsl l.1784-2070, `_15883`). This can let back-face hits (rays inside geometry) stand in
  the reflection V-buffer. That gives a dark or interior colour where Larp's build rejects the hit, but in an object's
  shape, not in blocks. I_Lim (cost: the port), next after the A/B above if dark patches stay in the glass.
- View 2 (site 7, the "ray starts inside a closed volume" test): 0 hits of 0.7-3.7 M rays (HOST-RT-REFLECT-3, run 020727).
  If the host top level at view 2 is empty where the console's holds volumes, an indoor probe may be taken for an
  outdoor one (sky -> white specks). U_Lim: what is bound at view 2 is not observed. Next: an instance count per structure
  view on the rtbind line.
- Our translations of the denoise / temporal / hit-shading passes (Larp runs its own). Nothing points at them yet. U_Lim.

## 6. Sources
- Code graph: not used for the new code (the snapshot predates tonight's hostrt / tile code). Lines were read in the
  worktree: tile_lists.rs, draw.rs `tile_lists`, shadow.rs `update_inner` / `tile_lists_kept`, rtreflect.rs,
  reflection.rs, hostrt/build.rs `INSTANCES`.
- Kit graph: not queried. Nothing here changes what the title can see: host copies of card-made bytes, never title
  memory. Kit 10.0.26100.9661 not opened.
- Exa: not used. The cause is in our own memory mechanism, which the web does not describe; D3D12 behaviour is not in
  question (a UAV barrier is the documented order between dispatches).
- Larp source (ref/larp-20261207 1e2ebf4): replacement headers (program names and what each writes), rt.rs flags
  handling, README "Ray tracing" (positions pool).

## 7. Scope table
| id | status | evidence / blocker |
|---|---|---|
| S1 | blocked | Cause named by CODE: the screen-probe / irradiance-cache tracers' card-made bins and lists get stale title bytes (the tile_lists hazard, MEASURED firing 16 refreshes a frame on the shadow chain), unprotected for the RT chains. Fixed behind live `VICTORY_RT_TILE_LISTS` (off/count/keep) with must-fail tests. That it is THE cause of the ceiling picture is a GUESS until the sec. 4 launch (U_Lim; agents do not launch). Positions pool and view 2 remain as next candidates. |
| S2 | blocked | Same cause for the reflection V-buffer tracers' bins and the hit-shading passes' indirect arguments (blocks that change frame to frame match a stale bin list). Same switch; `keep` + `fence` also fences the indirect hit-shading dispatches. Picture unconfirmed until the launch (U_Lim). |
| S3 | done | Sec. 4: one launch, `VICTORY_RT_TILE_LISTS=count` then live count/keep ABAB at the doors and under the ceiling, with the line's verdicts; then the live candidates (reflection_miss, ambient, tile_lists fences, indirect_batch/window); the launch-only ones named. Frame dumps: presented frame only (I_Lim); RT_PROBE for intermediate images. |
