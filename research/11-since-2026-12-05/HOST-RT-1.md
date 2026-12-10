# HOST-RT-1: native host ray tracing (DXR / RayQuery) beside the console RT path

Written 2026-12-05 ~22:0x by the HOSTRT design agent (Opus). Steps 1-2 of CONDUCTOR, then
stage 1 built at the user's order ("do not spend another batch on documents"). A refute should follow before stage 2.
Labels: KIT (GDKX 10.0.26100.9661, own words) / MEASURED / CODE (file:line read) / EXA (web, untrusted) / GUESS.
Limits: H_Lim / I_Lim / U_Lim (CLAUDE.md). Nothing here is H_Lim.

Sources used: graphify-notes (RT / BVH / DXR: RT1b run lines, RT-REVIVE, scouts), graphify-kit + kit files
(`[kit-ref:29902493]`, `[kit-ref:f12e1abd]`, the batched-build / prebuild / rehydrate / stream-desc reference pages),
Exa (DXR 1.2 OMM/SER, build/refit cost, RT emulation cost), CNF read-only at `W\ref\cnf-20261205` (HEAD f209756), our tree
at b4ea9748c (worktree `W\build-host-rt`, branch `max/host-rt`), the shipped `XboxBvhBuilder.dll` and title exe read as
strings only (export / import names; nothing executed). graphify-code: missing during the first session (graph.json being
rebuilt; grep of the worktree instead); on resume (23:1x) used for the import-binding path (`ImportResolver`,
`WithTitleDlls::resolve`, `bind_imports`, the fidelityfx `Interpose` precedent).

## 0. Facts checked (GIMZZY-1 corrections in bold)

| fact | value | label |
|---|---|---|
| our RT today | `VICTORY_BVH_BUILDER=1` runs the console DLL's own builder compute programs (53 pipelines, all-or-none, `pipeline.rs:396-430`); walker programs run the console's inlined walks with the node test emulated in DXIL (`victory-shader/src/emit/intersect.rs:1-30`, reference `victory-shader/src/bvh.rs`); both read structures through title memory by address (page directory + arenas, `victory-gpu/src/memory.rs:1-45`). Default off: walkers answer no hit (`bvh_no_hit`, `modmenu/wired.rs:71-76`) | CODE |
| the -30% run | **RT1b, 2026-11-26 22:04-22:08** (WORKBOARD lines ~206-209): builder runs, lighting "excellent", ~-30% fps, **prep 46.9 vs 28.9 ms, card busy 47% vs 61%** = CPU-bound; lead named then: `memory.rs` bring-up refreshes ~970 MB per by-address list. Bugs in that run: water / cloud cube after a mission restart, white streaks on a face. Old code (pre ARCH-2 / twin / 256 lists): today's size of the RT penalty is **U_Lim (not re-measured)** | MEASURED (11-26) |
| CNF "156 shader replacements" | **156 FILES, 85 programs**: 83 compute + 2 pixel `.hlsl`, 64 `.views` (structure-view declarations), 5 `.interface`, 1 shared `trace_shadow_rays.hlsli`, 1 README. GIMZZY's own log says 85: the same count | CODE |
| of the 85 | **64 trace programs** (59 with `TraceRayInline` in the file + 5 `CS_TraceShadowRays_*` through the `.hlsli`) = `bvh.rs:233` "64 of them"; **21 are not RT** (decals, tile classification, water volumetrics, light atlas, cascades, the final picture pass ...) | CODE |
| automatic substitution | besides the files, 7 programs are rewritten at decode time by a site table (`larp-shader/src/emit/sites.rs`, `sites/table.rs`: hashes f607780a, 0873f80d, 32ed072b, 36f04a4e, 3592426e, b58eb3ca, f22a76fc): walk E..X replaced by a host query, checked against the code before it is replaced | CODE |
| CNF hooks | 4 import hooks on `XboxBvhBuilder.dll` (prebuild, Batched2X build, Batched2X rehydrate, copy: `apps/larp/src/run.rs:245-276`) **+ 2 detours by title offset** (`xmem_alloc_wc_256_or_break`, `xmem_free_bvh`) + the arena global (`apps/larp/src/hooks.rs:1615-1650`, `larp-game/src/hooks.rs:1148-1170`); all-or-none | CODE |
| the title's imports | the exe imports exactly those 4 plus ctor, dtor, `Set64BitMortonCodes` (decorated names in `bvhbuilder.rs` NAMES); the DLL also exports an unbatched build and two other rehydrates the title does not import | MEASURED (strings of the shipped files) |
| CNF RT visual bugs (open issues) | #121 RT local shadows above Low: square artifacts inside buildings; #122 blocky shadows on water near lights; #47/#68 flat lighting since 1.0.10; #61 black skin in sun (reporter: independent of RT); device removals #119/#92 (cause not tied to RT) | EXA (GitHub issues, read only) |

## 1. Contract map (no RT contract file exists: docs\contracts has CP GX LD MEM WT DS TX; RT is SILENT)

What the kit says the title can rely on (KIT): builds are D3D12 build descriptions plus console extra options; the prebuild
may read the CPU-side inputs and only test GPU addresses for null; sizes come only from the prebuild; a rehydrate needs no
scratch and leaves a different source untouched; the RDNA2 node formats (triangle / FP16 box / FP32 box / instance) are
documented, and the title's shaders are compiled with inline walks over that format (so the format is title-visible to
title shaders, not to title CPU code). The kit does not promise build quality, node layout of a given build, or timing.

| rule | what host DXR does | status | test |
|---|---|---|---|
| CP-A25 (CPU writes before submit are seen) | host builds read vertex / index / instance data at the list's execution from the copies the copy path keeps; same as any draw | kept (same path as draws) | stage 2: build reads a vertex written just before submit |
| GX-A10 / GX-A12 (reuse only after a fence) | host structure lifetime follows title fences: a title address reused for a new build replaces the record only after lists naming the old one ran | kept by design; unproven | stage 2: must-fail reuse-before-fence case |
| LD-A1 (GPU stores change title bytes in place) | **changed**: structure bytes the DLL builder would store into title memory are not stored (host structures live in our buffers). Title CPU never reads them (no CPU reader seen; MEM-A26 is the rule the title could use) | SILENT territory -> sign-off S1 | read observer on structure ranges (stage 3, positive control = a deliberate CPU read in a test) |
| MEM-A11 (`XMemVirtualQuery`, builder its only caller) | the DLL stops calling it when its build is skipped | VIOLATES-today stays as is | count calls per frame |
| MEM-A26 (CPU may read GPU-written WC) | the title could read a structure's bytes; we would hand back host-format bytes or nothing | SILENT (title rule) -> sign-off S1 | same read observer |
| none (SILENT): prebuild sizes | option A answers with host sizes, option B keeps the DLL's | A: changes title-visible sizes -> sign-off S2; B: kept | stage 1 counts host vs console sizes (built) |
| none (SILENT): post-build compacted size | A and B: host's compacted size written where the title asks | changes a title-visible number -> sign-off S2 | compare against the DLL's answer in count mode |
| none (SILENT): query results (hit / t / instance index / primitive index / barycentrics / front face / candidate order) | RayQuery on a host structure: same hit set within float tolerance, different tie order, different candidate order for non-opaque geometry | SILENT -> sign-off S3 (the equivalence argument, sec. 3) | per-program compare mode (stage 3) |
| none (SILENT): traversal caps | CNF stops its `Proceed()` loop at the console walk's own cap (literal or loaded) and returns the same cap flag | kept by construction (CNF method) | candidate-count test with a cap of 2 |
| none: timing | host builds and queries are faster or slower; titles may not depend on it | free | ms only |

### Observable correctness requirements (each with its test)
"No RT contract" is not "no requirement". What the player and the title can see:

| # | requirement | test (must-fail case) |
|---|---|---|
| R1 | every ray that hit in the console walk hits in the host query and vice versa, for opaque geometry (same t within 1e-4 relative, same instance index and primitive index) | compare mode: run both the translated walk and the RayQuery on the same rays, count disagreements; must-fail: swap two instances' masks in the host TLAS -> disagreements > 0 |
| R2 | non-opaque candidates run the title's own any-hit code and commit the same way | compare mode with a cutout leaf; must-fail: force-opaque flag on -> foliage shadows differ |
| R3 | instance mask, ray flags (cull back / front, accept-first, force opaque) honoured as in the walk's code | unit: each flag bit on a 2-triangle scene; must-fail: drop the flags word |
| R4 | instance transforms and per-geometry 3x4 transforms applied once (no double / missing transform) | unit: offset instance; must-fail: identity transform in place of the title's |
| R5 | updates (refit) reflect moved vertices the same frame | moving-character shadow vs walk in compare mode; must-fail: treat update as no-op |
| R6 | no structure used after its memory was given back (no stale TLAS naming freed BLAS) | must-fail: free a BLAS range, keep a TLAS naming it -> instance count `naming no host structure` > 0 and mask 0 |
| R7 | the console path (builder + walks) is byte-identical when the switch is off | binding test `off_binds_as_before` (built) + exe hash diff of the bind lines; must-fail: interpose ignores the switch |
| R8 | picture: RT1b's own regressions absent (water mirror / cloud cube after mission restart, face streaks) and CNF's (#121 squares with local shadows above Low, #122 blocky water shadows) checked | eye queue entry with the four scenes, recorder on |
| R9 | no extra title-memory writes (copy-back must not land host bytes on structure ranges) | put-back probe (LAND-CHANGED's) on structure ranges = 0 bytes, positive control a forced landing |

### AS semantics, bindings, synchronization, ownership (option B; what each stage must keep)
- **AS semantics** (KIT + CODE): a build turns D3D12 inputs (+ console extras: format 53 packed indices, format 16 packed
  positions, stride bit 15 = corner swap, flag bits above 0x3F) into a structure at a title GPU address; an update
  (flag 0x20) refits the source's tree in place or into a new destination; a rehydrate unpacks a streamed ("dehydrated")
  structure in place; a copy clones or compacts. Host mapping: build -> `BuildRaytracingAccelerationStructure` into our
  buffer keyed by the title's destination address; update -> host update with `ALLOW_UPDATE` kept on the source build
  (U_Lim: whether the title sets ALLOW_UPDATE on every source; stage 1 counts updates vs full builds); rehydrate -> host
  full build from the descriptions the rehydrate carries (CNF's way: `rt.rs` rehydrate builds); copy -> host copy between
  keyed records (clone) or host compaction (compact; the compacted size the title asks is S2).
- **Bindings** (CODE, CNF `structure` lookup): a trace program names its structure by a title address in a root constant
  or a buffer view; the host program gets an SRV of the host TLAS found by that address in the side table, in a slot the
  translation reserves; a missing record = a null SRV = no hit (counted, R6). Instance descriptors carry BLAS title
  addresses: the host TLAS build reads a translated instance array where each BLAS address is replaced by the host
  record's GPU address (a small compute pass per TLAS build; CNF does it on the CPU from the upload copy).
- **Synchronization** (GX-A10/A12, CP-A25): host builds are recorded into the same host list as the DLL's call position,
  so list order gives build-before-trace; a UAV barrier on the host structure follows each build (D3D12 rule); a title
  address reused for a new build replaces its record at the build's list position, and the old record is freed only after
  the fence of the last list that named it (the record holds that fence value).
- **Ownership**: host structures, scratch and translated instance arrays are ours (our heaps, not title memory); the
  side table is ours. The title's structure ranges stay title memory: while the DLL still builds (stages 1-3) its bytes
  land as today; skipping its stores (stage 4) is S1. Lifetime: our HLE `xmem` free of a range drops every record keyed
  inside it (after its fence), so no title offset is needed.

## 2. Mechanism options

| | A: CNF whole (replace) | B: host structures beside title memory (keyed by title address) | C: hybrid by pass family |
|---|---|---|---|
| how | prebuild answered with host sizes; structure memory = our card buffers via 2 title-offset detours; DLL build/rehydrate/copy never run; 64 trace programs replaced (files + site table) | DLL prebuild kept (title sizes unchanged); build/rehydrate/copy calls build host structures in our own buffers keyed by the title's destination address; walkers get the host TLAS bound by the view's address (CNF's `structure` lookup); lifetimes from our own HLE `xmem` alloc/free (we own that module: no title offsets); DLL build skipped only when every walker of the frame is replaced | B, enabled per family (`VICTORY_HOST_RT_PASSES=shadows,gather,...`); a family not listed keeps the console walk, which needs the console structures, so the DLL builder still runs until all are listed |
| title offsets | 3 (alloc, free, arena) for our exe hash: U_Lim (KNOWN_BUILDS in CNF main covers *their* hash; ours unknown) | none (imports by name: done in stage 1) | none |
| title-visible change | sizes (S2), structure bytes (S1), query results (S3) | structure bytes (S1), compacted sizes (S2), query results (S3); sizes kept | as B, per family |
| reference / fallback | the console path is gone while on | console path intact when off and in compare mode | yes, per family |
| expected win (5080) | CPU: removes builder by-address bring-up and walker page faults: on 11-26 code up to the whole RT CPU penalty (prep +18 ms, MEASURED then; today U_Lim). Card: hardware traversal vs emulated node tests, EXA 2-3x for emulation vs HW on RDNA (RADV emulate_rt); host build cost added (EXA: refit ~10x cheaper than build) -> net card win U_Lim, bounded by the walkers' card ms which cardzones will give | same as A once all families are on; until then less (DLL still runs) | grows per family |
| risk | per-build offsets; sizes differ from console; whole-or-nothing | lifetime of rehydrated structures (streamed memory freed without a new build at that address: needs the `xmem` free hook); memory for both structures while DLL still runs | most complex accounting (two structure sets per frame) |
| memory-model interactions | structures leave title memory: by-address arenas, copy-back, heap twin, LAND-CHANGED never see them | as A for host structures; while the DLL still builds, its stores stay in the copy model (`unified_back` is still held 0 under RT, memclass.rs:313-333) | as B |

**Recommendation: B, staged, with C's per-family switch as the rollout knob** (I_Lim for every reason A is not taken: offsets
and size changes are cost / risk, not impossibility). B needs no title offsets, keeps the console path as reference and
fallback, and its compare mode is the equivalence test. Once every walker family is replaced and the DLL build is skipped, B
reaches A's win; A's only extra is host-sized title allocations (memory, not ms).

## 3. The 85 programs (CNF `shaders/replace`, all hashes) and the equivalence argument

Equivalence argument for a trace replacement (CNF README "Ray tracing", `sites.rs:1-60`): everything outside the walk is
the translation's own code (decompiled DXIL with bindings restored, or the decode-time rewrite); only the walk E..X becomes
`TraceRayInline` + `Proceed()` with the walk's flags, mask and t-min read from the console code, the candidate body kept as
title code, the cap and its flag reproduced, and the committed hit's fields delivered where the walk left them. What changes
is the structure (host BVH vs console BVH): hit SET equal for watertight tests (both are watertight), order of equal-t ties
and of non-opaque candidates may differ (SILENT, S3). Per family the test is compare mode (R1/R2).

| family (pass) | programs (hash, name) | replaces | equivalence / note |
|---|---|---|---|
| Shadow rays, light structures (5, shared `.hlsli`, `.interface`: they do not translate) | 07c93bfb TraceShadowRays_Full, 96ccb14e _Eighth, 0e64f14f _Quarter, 002e93a6 _Half, dbdbf362 FullAdaptive | two (dbdb: four) walks per trace: the light record's structure, else the pass's fixed view; flags 0x14, mask 0xD5, cap 0xFFFF | candidate body = 07c9's translated code (others differ in scalar vs per-lane loads: per-lane taken, a superset) |
| Shadow rays, scene (single site, no body) | 559d9f01 _Checkerboard, 4e816e1e _Fullres, 51ada146 RaytraceShadows_Shared, 0873f80d RaytraceShadows_Mixed | one query per pixel | translation + one query; t254/u253 no longer read (the CPU lever) |
| RT shadow trace HQ (temporal / tiled / far / 1/2-1/8 rpp; 2-36 query sites each) | 1250dc06, 221925bf, 22f3f0f7, 43ce3255, 534b3645, 693d1d78, 7ec122fc, 81378347, 881646f6, 9701445d, 9ad35778, a41f0b55, a96bb7e1, b1e1f8b5, c2d3fdef, d50c03da, e9c39e7e, f656e96a, fb515ca9, ffd9788b | the shadow tracer's walks (many unrolled sites) | from translation; per-site flags/caps in each header |
| Distant shadows | 17829ac7, a1b20bc4, afeea48b, e8c96235, b0f71128 RTDistantLODLightShadow | distant / LOD light shadow walks | as above |
| V-buffer / reflections (positions declared: hit triangle read from the host pool) | 08e50a38, 0fa0a1fc, 381ef164, 41d94341, 6d7fe774, 8e5d070d | primary/reflection V-buffer walks + the hit triangle's vertices (console reads them from the triangle node; host from a positions pool built beside each BLAS) | positions pool = decoded vertices after the geometry transform (R4) |
| Gathers / irradiance cache / deferred | 3592426e, aeb93e08, 36f04a4e, 3d121c93, b58eb3ca, a74a0746, f607780a, 5f13c955, 47c46db3, 645f9200, be1e7049, c44697c4 | GI / AO gather walks | as above |
| Screen probes | 0f9382de, 306e8053, 3adb6fc8, 9ac4b1d1, ca91c139, d5f6125b, f22a76fc, f76abe01 | probe trace walks | as above |
| Other trace users | 02737aba ComputeClosestDepth, 32ed072b LaserLightShadowRaytracing, be59cd59 PPR_Raytrace, caf96a32 CollisionRaytraced | misc walks (collision: a GAMEPLAY-visible result, highest-risk equivalence) | collision: R1 tolerance must be exact-hit, not visual |
| NOT RT (21) | 07fb4c72, d72397c7 underwater facing combine; 13698681 density gather; 191ecaed shadow cascades; 1f1fbd86, b9688048, c4183d3c, e4a9f58e decals; 2561af95 light atlas; 6871d6e4, 926c46ba, a10179ab water volumetrics; 7c1419b5 gather classified; 7c649c42 final picture (pixel); c3f65a5e depth-slice binning (pixel); b1eb5db3, c0782359 (unnamed); a1bf269d SortRayTiles; b8f3f797 raster classification; d3c33084, ecbdc68c tile classify | translator wrong-shape fixes, not RT | **out of HOST-RT scope**: each is a separate translation fix; candidates for their own small ports (picture correctness), not judged here |

## 4. Matched pair (MAX runs; nothing here was run)

- Same PC (RTX 5080), Series S profile in both (CNF `series-s.cmd`), same save, shop-front spot, gameplay camera held,
  FG off, same upscaler mode and internal resolution, RT ON in the title's settings in both, frame cap off.
- Ours: REF-PERF settings + `VICTORY_BVH_BUILDER=1` (RT on via console path) + `VICTORY_HOST_RT=count` (stage 1, no change)
  -> `victory-hostrt-<sha8>.exe`. Then the same exe with `VICTORY_HOST_RT=0` as the identity check (frame times within noise,
  no `host ray tracing` lines at all).
- CNF: its own build at f209756, RT on (default), `LARP_CARD_TIMES` on.
- Draws matched: fit ms vs draws (ab.py method); CNF's frame line lacks our draws field -> compare in the same scene by
  card ms per kind (cardzones on both once CARDZONES-PORT-1 lands).
- Read: ours: `host ray tracing (count, 4/4 imports observed)` lines: builds/frame, triangles full/update, instances, host vs
  console sizes, `host larger in`; prep ms, card busy %, `the ray-tracing structure builder runs`. CNF: `the card's time ...
  ray tracing: the programs that walk structures X ms`, structure MB, frame ms.
- Answers: (1) what our RT path costs today vs RT off (RT1b's -30% re-measured on today's code); (2) CNF's walker card ms on
  the same card (the size of the card-side prize); (3) the host-build workload our title issues (triangles/frame) -> host
  build ms bound; (4) do host structures fit console sizes (B keeps sizes; A would change them).

### Acceptance criteria (matched pair; each stage passes its row before the next is built)
| stage | correctness (must hold) | performance (matched draws, same scene) |
|---|---|---|
| 1 count | `4/4 imports observed` in the log; RT picture unchanged vs `VICTORY_HOST_RT=0` (eye, same spot); 0 = off produces no `host ray tracing` line; unreadable per frame = 0 | frame ms of count vs 0 within the noise floor (counting must be free); gives builds/frame, triangles/frame, host vs console sizes |
| 2 shadow | as 1, plus host structures built for >= 99% of the title's builds (not-built counted by reason); no device removal over 10 min | host build card ms measured (cardzones); the cost of building twice is reported, not judged |
| 3 compare:<family> | R1 disagreements 0 for opaque hits (positive control: mask flip > 0); R2 for cutout families; eye check of that family's effect | none (compare runs both paths) |
| 4 host:<families> | R1-R9 green for every family on; RT1b's and CNF's known artefacts absent at their scenes | frame ms below today's console-RT path at matched draws, beyond the noise floor; target = RT cost vs RT off shrinks by at least half (the prep +18 ms of RT1b is the upper bound to win back, re-measured first) |

## 5. Stage 1 (BUILT): `VICTORY_HOST_RT=count`, default 0

- `crates/victory-hle/src/modules/bvhbuilder.rs` (new): `Interpose` resolver; with `count` the title's 4 builder imports
  (exact decorated names) bind to thunks that call the DLL with the title's arguments, return its result, then report.
  Off: returns exactly what the resolver beneath found.
- `crates/victory-gpu/src/hostrt.rs` (new): switch, decoders (inputs 24 B, geometry 56 B, build desc 48 B, batched desc2 80 B,
  array / array-of-pointers layouts, procedural), counters, a per-120-frame line, and the host device's own prebuild sizes
  for the same inputs (ID3D12Device5, no GPU address followed; console formats 53 -> R16 indices, 16 -> RGB32F as CNF maps
  them).
- `crates/victory-gpu/src/host.rs`: `existing()` (the host device if made, without making it). `lib.rs`: module.
- `apps/victory/src/run.rs`: main image binding goes through `bvhbuilder::Interpose` under the FidelityFX one; `bound()` logs
  how many of 4 imports are observed (`NOT FULLY OBSERVED` if < 4).
- Title-visible: nothing (the DLL answers every call; the counts are read after it). Off: byte-identical binding.
- Commit **7bc63cdbf** on `max/host-rt` (base b4ea9748c), local only. Tests (through the lock, MEASURED 23:1x):
  victory-gpu `hostrt` 8/8 (decoder field by field with distinct values, fixture strides as literals; pointer layout;
  unknown layout = unreadable not zero; procedural; rehydrate's 48-byte descriptions; formats; switch parse; report names
  observed imports), victory-hle `bvhbuilder` 3/3 (off binds as found; count binds exactly the 4 and not the DLL's other
  exports nor a same-name other-signature overload; thunks pass every argument and the HRESULT).
- Mutations, each applied alone and reverted, all CAUGHT: M1 batched stride 80->72, M2 top flag inverted, M3 switch
  ignored, M4 name matched by prefix, M5 rehydrate's 5th argument dropped, M6 post-build count read at +52. (M1 and M4
  survived the first session's tests; fixed on resume: the fixture used the constant under test, and no overload case.)
- check.py (23:20, vs b4ea9748c): replan 23/0, smoke 249/1 NEW, foxcopyup 4/0, arch2 71/1 (1 known), 8 groups NO TESTS
  RAN (no observation). The NEW one = `xmem::tests::copy_page_mappings_lets_a_title_map_run_between_ranges`, a wall-clock
  assert (< 270 ms, got 299 ms) in code this commit does not touch, under load (C: at 2.5 GB, 3 cargo slots busy); re-run
  alone through the lock 3/3 pass -> timing flake, not a regression (not added to known failures: that is the conductor's
  call). Log `check-logs\20261205-231735-build-host-rt.log`.
- Release exe (through the lock, `cargo build --release -p victory`, target reused from build-land-changed):
  `rel045-dev2-check\cause-b1-rev\play-coolfox\victory-hostrt-1B888750.exe` (sha256 1b888750...7dad; strings checked: the
  switch and the log text are in it). Settings: `my-settings-hostrt-count.txt` (CRLF) = CNF-MATCH-1 OURS arm + `VICTORY_HOST_RT=count`
  + `victory_gpu::hostrt=info`; the identity check is the same file with `=0`.
- Reachability: the thunks exist only if the main image imports the builder by those names (MEASURED: strings of the
  shipped exe) and binds through `run.rs` (graph: the single `bind_imports` of the main image); `bound()` logs `NOT FULLY
  OBSERVED` if fewer than 4 were placed. DLLs the title loads later bind without the interposer; none of the title folder's DLLs
  names the builder DLL (MEASURED: strings of every `*.dll` there; only the builder itself).

## 5b. Stage 2 (BUILT): `VICTORY_HOST_RT=shadow`, default 0 (HOST-RT-2, 2026-12-06)

PRIVATE. Built by HOST-RT-2 (Opus 5.5) on `max/host-rt` after a fast-forward to play/stack-merged 641e4078a (stage 1 and
HOST-RT-FIX-1 were already ancestors: no conflict to resolve). Commit 9af35c058 (on 705ffaacc = play/stack-merged 496906e5c cherry-picked: lib tests did not compile on 641e4078a). Labels as above.

**What it does** (CODE: `crates/victory-gpu/src/hostrt/build.rs`, new; `hostrt.rs`, `watch.rs`, `victory-hle` `bvhbuilder.rs`):
everything `count` does (same thunks, same count line), and after the DLL answered each build / rehydrate / copy, a host
structure is built beside the console's on the SAME title list, at the call's place (`crate::list::external`: after the
DLL's own dispatches, before the title's next command; the title's bindings are set again after it). Keyed by the title's
destination address. **No reader**: no shader and no title code is given a host structure; the console path (DLL builds,
walks, arenas, copy-back) is untouched. Off and `count`: the thunks never call into `build` (CODE: `after_*` test
`mode() == Shadow`; `freed` is a no-op unless Shadow), so both stay as today.

| piece | how | label |
|---|---|---|
| bottom level | geometry descriptions read at the call; vertex / index bytes from the buffer copies the copy path keeps (`shadow::find_any` + `refresh` at the list's submission, as a draw's vertex buffers: CP-A25 kept by the same path); transforms = the title's 48 bytes at the call, in the list's upload memory (as CNF) | CODE |
| format 53 (packed indices) | ported decode pass `DECODE` (CNF `rt.rs`), CPU twin `packed_triangle`, length `packed_len` (CNF `bvh.rs packed_indices`; one change: > 4096 block records = largest base, not the first 4096's) -> R16 indices, 3 a triangle; stride bit 15 = corner swap | CODE, tested (CPU + WARP) |
| format 16 (quantised positions) | ported pass `POSITIONS`, CPU twin `quantised`: 32-byte header before the vertices (offset, mode, scale) -> RGB32F stride 12 | CODE, tested (CPU + WARP) |
| other formats | 57/42 indices, D3D12 vertex formats as they are; anything else refused (counted `format`); a geometry with BOTH 53 and 16 refused (counted `format`; CNF decodes both, here one decode a geometry: I_Lim, cheap to add if the count is > 0) | CODE |
| top level | instance bytes read at the call (kernel read, no lazy landing); each BLAS title address -> its host structure's GPU address (`translate_instances`, CNF `INSTANCES` logic on the CPU); none -> mask 0 + null address (inactive: DXR spec "Inactive primitives and instances"); flags byte cut to D3D12's 4 bits | CODE, tested |
| update vs full | `choose`: host update only if the source has a host structure built ALLOW_UPDATE and the same signature (level, flags but ALLOW_UPDATE, count, per geometry flags / formats / counts / transform present: the DXR spec's update constraints, EXA class: `ref/api-docs` Raytracing.md); else a full build counted by why (no source / not updatable / changed). In place when source == dest. Update flags = source's + PERFORM_UPDATE | CODE, tested |
| rehydrate | full build of its descriptions (KIT, rehydrate page: descriptions match the original build inputs; no scratch given -> ours); a DLL HRESULT < 0 = nothing built, the record there ends | KIT + CODE |
| copy | host CLONE of the source's host structure; a compacting copy is also a clone (no ALLOW_COMPACTION readback here; counted `compact done as clone`); no source = counted, dest record ends | CODE |
| lifetime | `Records` (non-overlapping ranges by title address): a record ends on (a) our HLE free / decommit (`watch::title_memory_freed`) or unmapping of streamed memory (`title_memory_unmapping`: a rehydrated structure is bytes of that memory, KIT), (b) a new build / copy overlapping its range (refute B-3 / A P1-2 cheap form), (c) a build at its address that could not be made (stale never kept). Ending drops our ref only: every list that built into / copied from / built a TLAS over a buffer holds it (`HostList::keep`) until its reset, after its submission ran (GX-A10/A12 by construction); a TLAS record holds its BLAS records (R6 seam for stage 3). A destination built again reuses its host buffer when large enough (the title reuses memory only after its own fences) | CODE, tested (model) |
| memory | structures: one committed buffer each (RAYTRACING_ACCELERATION_STRUCTURE state), counted live; scratch and decoded inputs: one committed buffer per batch, held by the list. No pooling (I_Lim: committed creation per batch is part of the measured CPU cost; a slab / pool is the stage-4 seam if the cost line says so) | CODE |

**Measured by the line** (`host ray tracing (shadow), over N frames: ...`, after each count line, every 120 frames and at
exit): asks (build descs / rehydrate descs / copies), host builds by kind (bottom full / update, top full / update,
rehydrates), updates built full by reason, in-place updates, triangles and instances (naming no host structure, null),
decoded geometries, copies (clone / compact-as-clone / no source), refusals by reason, buffers made (MB) / reused, scratch
/ decoded / upload MB, records live + buffers + MB live, records ended (free / replaced / overlapped / stale) with free
calls seen, our CPU ms per frame (at the call; recording), jobs sent / recorded / no list. Card ms: the card-times line
(`VICTORY_CARD_TIMES=1`), kind `host ray tracing (shadow): decode passes and structure builds` and `... structure copies`
(cardzones `ours`; a stretch runs to the next mark: our work only, the title's next draw or dispatch marks again).
Host vs console sizes: the count line's prebuild comparison (unchanged). **Vacuous zero**: no ask in the window ->
`NOT EXERCISED` (never a zero cost); jobs sent and none recorded -> `SENT, NOT RECORDED`; asks with nothing built ->
`NOTHING BUILT` with the refusals; `free calls seen` is the free path's positive control (it fires on every title free,
with or without a structure in it).

**Refutes honoured for stage 2** (RT-CONTRACT-REFUTE-A/B, HOST-RT-REVIEW-1):
- B P1-7 / A P0-3 (builder rest frames): the count line already prints builder dispatches vs ran; a window where the
  console builder rested shows `ran < dispatched` there. Host builds do not depend on the console builder.
- A P1-2 / review B-3 (overlap without free): overlap ends records; the extent is the HOST size (the console's is not known
  at the build: GUESS whether the title packs tighter; with no reader a wrong extent costs a leak or an early end, both
  counted). Stage 4 must use the console's size (post-build / prebuild of the same inputs): open.
- A P1-6 (list order vs run order): records follow recording order. NOT fixed (no reader: the only effect is a TLAS built
  over a BLAS of a list that runs later = wrong bounds in a structure nothing reads). Stage 3 needs submit-order states.
- A P1-1 (GPU-written inputs): vertices / indices come from the copies as the GPU sees them at submission (the copy path's
  refresh), so GPU-written vertices are current; TRANSFORMS and INSTANCES are CPU bytes at the call (CNF's choice): stale if
  GPU-written. Counted only through `instances naming no host structure`. Stage 3: GPU instance pass (CNF `INSTANCES`) is
  the seam.
- A P0-1 / B P0-1 (where console bytes live): untouched here; host structures live in our buffers only, no title memory
  is written (R9 holds by construction: nothing lands).
- Review P2 VRAM: `records live ... MB` and `buffers made MB` in the line.

**Contracts**: SILENT for everything title-visible (no title memory written, no title-visible value changed, the DLL
answers every call); CP-A25 kept (inputs refreshed at submission like draws); GX-A10 / GX-A12 kept (host buffers released
only after the lists naming them were reset; records end at the title's frees). Our design rule is stricter than the
contract in one place: a build that cannot be made ends the record at its address (the contract has no host record).

**Tests** (cargo, through the lock, `victory-gpu` `hostrt::build::tests` + `hostrt::tests` + `victory-hle` `bvhbuilder`):
victory-gpu `hostrt` 25 passed / 0 failed (11 new in `hostrt::build::tests`: packed indices CPU decode + base bit 16 + length,
quantised positions CPU decode, records end on free and on overlap, buffers live while a list / top level holds them,
update or full build, instances name host structures, the line says NOT EXERCISED / SENT, NOT RECORDED / NOTHING BUILT,
a call read as jobs from real process memory, WARP decode passes equal their CPU twins); victory-hle `bvhbuilder` 6 passed
(new: shadow binds the same four, Set64BitMortonCodes untouched). Mutations, one compile: signature compare removed ->
`update_or_full_build` FAILS; free taking only an exact start -> `records_end_on_free_and_overlap` + lifetime test FAIL; corner
swap ignored -> CPU decode + WARP decode tests FAIL; restored after. WARP checks the decode passes only, NOT a DXR build
(no test builds a structure; WARP's DXR support not checked): the structure builds themselves are NOT EXERCISED until a game run.

**Sources (stage 2)**: graphify-code (list / command-list / shadow paths), graphify-kit (kit GDKX 10.0.26100.9661: rehydrate
batched + build batched pages), Exa (NVIDIA DXR best practices: refit vs rebuild cost, compaction needs a size readback),
the DXR spec mirror `ref/api-docs` Raytracing.md (inactive instances, update constraints). graphify-notes not queried again in
stage 2: the design (this note) and its refutes were the brief's named inputs and were read whole.

**Exe**: `builds\hostrt2-9af35c058\victory-hostrt2-9af35c058.exe` sha256 0fa9d5c2ce567e72dab42f7451727ebfd1353263949c9a71ed62b4df39625387
(MANIFEST.json beside it; not in any rig). check.py vs 641e4078a: NO NEW FAILURES (lock/arch2 1 known each:
arch2_round2_canary, pre-existing, FREECAM-FLY-1); its groups do not include `hostrt` (the cargo runs above are the tests).

**A game run needs**: `VICTORY_BVH_BUILDER=1` (RT on through the console path, else the title's builder calls still come but
the console builder does not run; the host builds still do), `VICTORY_HOST_RT=shadow`, `VICTORY_CARD_TIMES=1` (host build
card ms), and the log filter keeping `victory_gpu::hostrt=info` (covers its `::build` child target). Read: `host ray
tracing (count, 4/4 imports observed)` (calls reached the thunks), the `host ray tracing (shadow), over 120 frames:` line
(builds / refusals / CPU ms / MB live; `NOT EXERCISED` = no call in the window), `host ray tracing (shadow): ready` once
(tier 1.1 and both passes made; a warn instead = nothing built), the card-times line's kind `host ray tracing (shadow)`
(card ms). Compare frame ms / prep ms with the same exe at `count` (the cost of building twice; the stage-2 acceptance row
reports it, does not judge it). Device removals over 10 min: none expected; any = stop and read the log (stage 2 row).

**NOT verified**: nothing run on the game. The host builds on the 5080 (driver acceptance of the translated inputs, card
ms, CPU ms) are unmeasured; the WARP test runs the two decode passes only, not a DXR build (WARP's ray tracing tier not
asked). Whether vertex buffers lie in copies `find_any` finds (`no vertex copy` refusals) is the first number to read.

## 5c. HOST-RT-FIX-2: what each HOST-RT-REVIEW-2 finding became (2026-12-06, Opus 5.5)

One commit on `max/host-rt` over 9af35c058: **7204f1fbd**, queued on the merge train (09:43). Off and `count`: byte-identical in behaviour (the
only new call outside `shadow` mode is none: `console_prebuild` runs under `mode() == Shadow`; `shadow::existing` and
`heap_twin::part_known` are new functions only the shadow builder calls). Sources: kit header `d3d12_xs.h:24669-24676` and
the kit graph (rt-bvhbuilders page: "BVH memory requirements" = 120-140 bytes a triangle, so console structures are often
LARGER than the PC's: KIT, which makes the console-size extent the right one either way), the `windows` 0.62.2 crate's
constants, graphify-code not needed beyond the review's sites (one file + `shadow.rs` lookup read directly: the snapshot
predates stage 2), Exa not needed (the DXR rules used are the review's EXA citations: update constraints, GPU read at
execution). graphify-notes: not queried (the review and this note were the brief's inputs, read whole).

| finding | became | test that fails on 9af35c058 | label |
|---|---|---|---|
| P0-1 ALLOW_UPDATE = 0x2 | FIXED: `ALLOW_UPDATE = 0x1`, `ALLOW_COMPACTION = 0x2`, the other three named, `HOST_FLAGS` their OR; every compare re-checked: `signature` now drops 0x1 and keeps compaction (DXR: all flags but ALLOW_UPDATE must match), `choose` tests 0x1, the kept flags of an update add 0x1, prebuild for an update is taken with the source's flags (so its update scratch is the real one). Hardening: `sizes()`: a zero result, a zero scratch, or an update with zero update scratch is refused (`prebuild size zero`), never given 256 bytes | `build_flags_are_d3d12s` (each constant == the windows crate's, PERFORM_UPDATE too; literal 0x1 -> Update, 0x2 -> FullNotUpdatable), `no_size_from_a_zero` | KIT + CODE |
| P1-1 unbounded decode | FIXED: both passes take 8 root constants. DECODE: header counts = min(buffer's, call's), every dword / 16-bit read clamped inside the copy's `len` bytes (whole dwords), the block record index clamped to `blocks - 1`, every written index clamped to `vertices - 1`. POSITIONS: each vertex read clamped to `len - 8` from the header; stride not a multiple of 4 refused (`alignment`: a raw load needs it). CPU: the call's packed header is kept and compared at record time (`index header changed after the call` refusal), `len` must be 16 B .. 2 GiB, dispatches over 65535 groups refused (`too many`). The CPU twin `packed_triangle` does the same 32-bit arithmetic and clamps | `packed_decode_stays_inside_on_corrupt_input` (CPU: rewritten header, record 500 of 2, far base; the fake memory holds only the copy, a read outside = failure), `the_decode_passes_stay_inside_the_copy_on_warp` (WARP: copy followed by 4 MiB of 0xEE; new passes == CPU twins, all indices < 8; must-fail control: 9af35c058's own two shaders, kept in the test, DO read the 0xEE bytes) | CODE, WARP |
| P1-3 recorded, not executed | CHANGED (said plainly, not counted executed): the line says `N host builds and M host copies RECORDED (counted when recorded into the title's lists, not when executed)`; card ms part: with `VICTORY_CARD_TIMES` off `card ms: NO CARD EVIDENCE (VICTORY_CARD_TIMES is off: nothing on this line was seen to execute on the card)`, on: points at the card-times kind and says a zero / missing kind there = recorded work not seen on the card. Executed counting (postbuild readback as positive control) NOT built: I_Lim, the card-times kind is the run's evidence | `the_line_says_recorded_and_no_card_evidence` | CODE |
| P1-2 find_any makes copies | FIXED by the no-create route: `shadow::existing` (twin part if made, the title buffer's copy if made, else the longest window already there holding the range, the same choice `loose`/`holder` makes; no window's use noted). No copy = refused `no vertex/index copy (no draw made one)`. Why this one: only it keeps "shadow makes no copy, so lazy / wcnoback / write-watch state is what the title's own draws made" true; the count-the-copies option would still flip lazy slots off and copy back left-on-card memory (a title-memory behaviour change the line can only report, not avoid). Residual, on the line: the builder still asks EXISTING copies to be refreshed at its list's submission (`copy path: copies read N, refresh asked X MB`); that is a draw's bind of the same copy (idempotent for the copy path's bytes), its CPU ms at submission is NOT MEASURED (outside `our CPU ms`). A held copy lives until that list's reset (one frame), as a draw's does | `the_geometry_lookup_makes_no_copy` (a window in the table is found; a range no copy holds gives None and no window is made: with `find_any` on the test adapter one is made) | CODE |
| P1-4 host-size extent | FIXED: a record's range is the CONSOLE size: in `shadow` the DLL's prebuild answers are kept by `SizeKey` (the level's signature with every title flag but PERFORM_UPDATE, and whether the extra-options stream carries something: the DXR prebuild depends on counts / formats / flags only), and a build's record takes the size of its key; an update the source's; a clone the source's; none seen (or a compacting copy) = start only (256 B), counted `record extent: console size N / start only M`. Our buffer keeps the host size | `adjacent_console_structures_both_survive` (two 0x100 console structures with 0x400 host buffers both stay; control: a real overlap still ends; key: PERFORM_UPDATE aside equal, other stream / counts / ALLOW_UPDATE differ) | CODE (+ GUESS: the DLL's prebuild is deterministic in its inputs) |
| P1-5 transforms / instances read on the CPU at the call | DEFERRED (brief): first blocker of stage 3, sec. 6 item 3 | none (not built) | I_Lim |
| P2-1 copy modes | FIXED (3 lines): modes other than clone / compact refused `copy mode`, record at dest ends | (counted only) | CODE |
| P2-3 host() None uncounted | FIXED: counted `no host` in both record paths | - | CODE |
| P2-2, P2-4, P2-5 | unchanged (P2-2 format-16 header sanity, P2-4 a OnceLock read per free in every mode, P2-5 title writes into live records: stage 3) | - | I_Lim |

Not fixed and said so: raw 16/32-bit index buffers (formats 57/42) pass to the build unclamped, as the console's builder takes
them (U_Lim whether the title ever gives out-of-range ones; a clamp pass would cost one dispatch a geometry). The host DXR
builds themselves are still NOT EXERCISED by any test (WARP runs the decode passes only).

**Tests** (targeted, cargo through the lock, owner HOST-RT-FIX-2; NOT check.py: the merge-train rule of 12-06 replaced it,
my check.py run was stopped before it started a group): `cargo test -p victory-gpu --lib hostrt` 32 passed / 0 failed
(18 in `hostrt::build::tests`, 7 new); `cargo test -p victory-hle --lib bvhbuilder` 6 passed / 0 failed. Mutations, one compile,
all six reverted to 9af35c058 behaviour at once (ALLOW_UPDATE 0x2, 256-byte scratch floor, unclamped CPU twin, `find_any`
lookup, card text always "see the card-times line", host-size extent): all 7 new tests FAILED, the 11 old ones passed
(`logs\hostrt-fix2-mutants.log`); restored. Note: under `find_any` the lookup test fails at "the window there is the one
found" (find_any named and made its own window), before the "no window made" assert. The GPU must-fail control (9af35c058's
shaders read the 0xEE bytes) passed as a control in the real run. Release exe: built once in the worktree's target before the
train rule arrived; NOT packaged into builds\ (the train makes the one exe).

**First shadow run (what makes it EXERCISED)**: switches `VICTORY_BVH_BUILDER=1 VICTORY_HOST_RT=shadow VICTORY_CARD_TIMES=1`,
log filter keeping `victory_gpu::hostrt=info` and the card-times line; same exe at `VICTORY_HOST_RT=count` as the other arm.
Read, in order: (1) `host ray tracing (shadow): ready (tier 1.1, both decode passes made)` once, no `no buffer`, no device
removed; (2) `host ray tracing (count, 4/4 imports observed)` and per window count-mode asks == shadow `asks` (the thunks feed
shadow); (3) the shadow line has no `NOT EXERCISED` / `SENT, NOT RECORDED` / `NOTHING BUILT` head, `host builds ... RECORDED > 0`
with bottom full, top full and, if the title updates, `bottom update > 0`, `updates built full: source not updatable ~ 0` (it
was the P0-1 signature); (4) the card-times line has a non-zero kind `host ray tracing (shadow): decode passes and structure
builds` (without it the run is NOT EXERCISED for cost); (5) quote `refused: no vertex copy (no draw made one) / no index copy /
format / index header changed / prebuild size zero`, `record extent: console size / start only`, `overlapped`, `naming no
host structure`: a large share of asks there makes the cost a lower bound; (6) `copy path: copies read, refresh asked MB` (the
remaining P1-2 cost, CPU ms at submission not measured: read prep ms vs the count arm).

## 6. Next stages (each one commit, behind the same switch, off = byte-identical)

1. `count`: BUILT (sec. 5).
2. `shadow`: BUILT (sec. 5b): host BLAS/TLAS beside the DLL's on the same list, no reader, measures the cost.
3. `compare:<family>`: NOT BUILT (not HOST-RT-2's). Seams left: `Records` lookup by exact title address (a structure view's
   address -> host TLAS), `Structure::holds` (TLAS keeps its BLASes: R6), the instance translation (to move to a GPU pass
   for GPU-written instances: refute A P1-1), records in recording order (needs submit-order states: refute A P1-6).
   First family: 559d9f01 checkerboard shadows; positive control = a deliberate mask flip.
   **First blocker (HOST-RT-REVIEW-2 P1-5, I_Lim, deferred by HOST-RT-FIX-2):** instance descriptions and 3x4 transforms are
   read on the CPU at the call (`gather`, ReadProcessMemory). DXR and the console read them on the GPU at execution, CP-A25
   lets the title write them after the call and before its submit, and GPU-written instance buffers (culling) are never
   seen: the structures are wrong exactly in the dynamic case. Smallest fix: take both from the copy path like geometry
   (`shadow::existing` + refresh at submission; refused if no draw made a copy), point the build's Transform3x4 at the copy,
   and build the TLAS instance array with a small GPU pass (CNF `INSTANCES`) that reads the refreshed copy and rewrites each
   BLAS address through a GPU table of title address -> host address (uploaded per list), mask 0 for misses. Not H_Lim:
   nothing in the card or the kit forbids reading them at execution; it is our choice of read point.
4. `host:<families>`: NOT BUILT; needs the user's sign-offs S1..S4 first. Seams: the console-size extent (refute A P1-2),
   compaction with post-build sizes (S2), pooled structure memory, skipping the DLL build only per run (review B-1).

## 7. Sign-off questions for the user (SILENT territory)
- **S1** Structure bytes: may title memory that holds ray-tracing structures stop receiving the console builder's bytes
  (host structures kept in our own buffers instead), given no CPU reader of them is seen and a read observer with a positive
  control guards it?
- **S2** Numbers the title reads: may the compacted-size answer (and, only under option A, the prebuild sizes) be the host's?
- **S3** Query results: may ray-query results differ from the console walk in tie order and non-opaque candidate order, with
  the hit set equal (compare mode, R1/R2) and collision (caf96a32) held to exact hits?
- **S4** Taking CNF code (GPL-3.0-or-later, 68 commits on the base import with mixed authors, two marked AI-assisted) with
  attribution "larp (CNF)" + author per file; XCL-derived parts excluded (CNF says its XCL fixes were written anew; keep
  pre-relicense / GPL-2.0-only code out).

## 8. Licence
CNF = GPL-3.0-or-later (LICENSE, README): compatible; credit "larp (CNF)" and the file's author in every port (stage 1 cites
`rt.rs describe` for the format mapping and `run.rs bvh_builder` for the hooked set: names and layouts only, no code copied).
Not taken: anything marked from XCL, prebuilt exes, driver-profile steps, projectleonida/mandy material (an Exa hit,
`tuxy/Leonida xdxr_build.inc`, was seen in a search result and not opened).

## 9. Not checked (plainly)
- Nothing run. Stage 1's counts, the host-vs-console sizes and the RT penalty on today's code come only from MAX's run.
- graphify-code unavailable (graph.json missing). The kit graph was used for the RT pages only.
- The title-visible equivalence of each of the 64 replacements is CNF's claim (their headers); not verified by us.
- Whether the title reads structure bytes on the CPU (S1) is unobserved: the read observer is stage 3 work.

## 7a. USER SIGN-OFF S1-S3 (2026-12-06, verbatim; EXPERIMENTAL host RT only)
"Approved all three deviations for experimental host RT implementation, subject to the following:
1. Host-owned acceleration structures must preserve guest identity, aliasing, lifetime and synchronization. No consumer may accidentally read the obsolete console representation.
2. Host compacted sizes must not cause invalid guest allocations, overlapping resources or incorrect pool reuse.
3. Ray-hit tie ordering may differ where the console contract permits it. Equal hit sets alone are insufficient if traversal order affects committed hits or shader-visible behaviour.
Proceed with implementation and gameplay validation. Do not make host RT the default until visual stability, correctness and measurable performance improvements have been demonstrated.
Keep the console RT path available as a reference and fallback."
S4 (CNF code with credit): the user's "cnf fixed it, we need that" (same day), read by MAX as direction to port CNF's route; credit rules of sec. 8.
What each condition requires of the build (MAX's reading, to be tested, each with a must-fail case):
- C1: every consumer of a structure address resolves through the host record (title address -> host structure) or is counted as refused; a read observer with a positive control on the title memory that would have held console bytes (CPU reads and GPU binds of that range outside the trace programs); records follow title frees / reuse / fences in RUN order; aliased views of one structure name one record.
- C2: sizes answered to the title are never SMALLER than what the title must reserve for anything it places there itself; no host answer may make two title resources overlap or a pool slot be reused while a host record still names it; counted: every compacted-size answer (console vs host), every overlap / early reuse.
- C3: compare mode judges COMMITTED results and shader-visible outputs (not only hit sets): any-hit / non-opaque candidate order, closest-hit ties, first-hit-accept rays; families where order is visible stay on the console order or are excluded until shown equal; collision (caf96a32) exact.
- Default stays OFF; the console path (VICTORY_BVH_BUILDER=1, VICTORY_HOST_RT=0) stays buildable and runnable as reference and fallback.

## 5d. HOST-RT-3 (2026-12-06/07, Opus 5.5, restarted after the acct-4 limit)

Branch `max/host-rt3` (base integration ca38679d9), worktree `W\build-host-rt3`. Sources: code graph not needed beyond the
named sites (all read in the worktree: the graph snapshot predates stage 2); kit graph not used (the watchdog is title code,
not a kit contract; RT rules unchanged from sec. 1); Exa not used (no driver / DXR question arose); the title exe read with
`objdump` (disassembly only, nothing executed). Contracts: everything below is SILENT (RT) or keeps CP-A25 / GX-A10 / GX-A12
as stated; no title-visible behaviour changes in any mode the train ships (all default off).

### Crash isolation (run 20261206-110146), answers (a) (b) (c) of the brief

**(c) the watchdog's clock: CLOSED, not a clock problem (CODE, title exe).** The watchdog thread (loop at title
+0x2215a80..+0x2215dce) sleeps 1000 ms per turn (`Sleep`-like call +0x92eca0) and measures the sleep with
`QueryPerformanceCounter` (import from api-ms-win-core-profile, NOT interposed by us: it is the host's; no switch,
BVH_BUILDER or CARD_TIMES included, touches QPC/QPF). It has TWO crash paths, both ending at the same store to 0
(+0x2215c35):
- per thread: while scopes are open (counter `+0x71b6334` > 0, incremented / decremented by a scope enter / exit pair at
  +0xb5b6c0 / +0xb5b6f0 that stamps QPC), a scope older than 300.0 s (float at +0x6159e20) crashes, with `ebx` = the
  30-turn counter (1..30);
- global: while NO scope is open (`+0x71b6334` == 0), 30 consecutive 1-s turns (`ebp` = 0x1e) without a reset crash, with
  `ebx` = 0. Resets: the watchdog's own sleep overshooting 2.0 s (float at +0x6159bd4: the whole process was stopped, e.g.
  a debugger) or an event callback (+0x22159c0: event 0x24 pauses, 0x25 resumes).
The crash report of run 110146 has **rbx = 0: the GLOBAL path**. So for 30 s no title thread had a watched scope open,
while the watchdog thread itself ran normally (its sleeps did not overshoot 2 s): title worker threads stalled OUTSIDE
their scopes (blocked in a wait), not a frozen process and not a 300 s timer misread. The 98 s uptime is fully explained.

**(a) shadow-mode paths that run with zero builder calls (CODE, ca38679d9):** (1) `hostrt::freed` -> `build::freed` on every
title free / unmap (`watch.rs:8519` unmapping, `:8561` free): two relaxed counter adds and one take of the `RECORDS` mutex
(an empty map in run 110146: no build ever reached it), called with NO watch lock held (before `title_memory_changed`'s
guard in both hooks); (2) `frame_tick` -> `build::window_line` every 120 frames: counter swaps and one `RECORDS` take for
`len()`. Nothing else is shadow-only before the first call: the device / pass creation (`ready()`) and every thunk path
(`after_*`, `console_prebuild`) run only after a call (0 calls seen). `RECORDS` is taken nowhere while another of our locks is
held, and no title thread can wait on it for more than the length of a map lookup. Verdict: **no shadow path in ca38679d9 can
block a title thread for seconds** (CODE). The shadow arm's stall is therefore chance or the console builder path itself
(`VICTORY_BVH_BUILDER=1`, which the bvhonly arm loaded once): U_Lim until a rerun names the stalled threads.
New code in this branch (step 1) adds the run-order map `RUN`; a lock-order inversion found in the predecessor's draft
(`send()` held RUN while `stale()` took RECORDS, `instance_pass` took RECORDS then RUN) is FIXED: the two are never held
together anywhere now (sites listed by `grep records()\|run_records()`).

**(b) stall stacks: BUILT** (no existing facility works in the train exe: `VICTORY_STACKS` and the freeze holder's stacks are
compiled only with the `diagnostics` feature; the train builds `cargo build --release -p victory -p mangrove` without it; the
freeze holder (`VICTORY_FREEZE_HOLDER=1`) in a release exe prints its stall line and thread states but "stacks need a
diagnostics build", and only for threads holding / waiting our locks or running).
`VICTORY_STALL_STACKS` (default off; `victory-loader/src/stall.rs`, started from `victory-hle` `use_console_timers` beside the
freeze holder): `<s>` = every thread's stack (`module+rva`, the crash report's format, title frames as `<exe>+rva` as in the crash report)
when no frame has begun for `<s>` seconds, again at 2x within the same stall, at most 4 a run; `at:<s>,<s>` = also at those
seconds after launch (at most 8), because the title's watchdog watches its scopes, not our frames: load frames may keep
beginning while the scope threads stall. Lines go to the log (`stall stacks N ...`) AND to `crashes.log` directly (the
log itself may be what stalls). Off: no thread, nothing read.
**For MAX's shadow rerun:** `VICTORY_STALL_STACKS=15;at:60,75,85,95` (+ `VICTORY_FREEZE_HOLDER=1` for the lock holders).
Read: the dump nearest the last log line; a thread whose top frames are identical in two dumps 10+ s apart is the stalled
one; title threads in a wait show `ntdll` / `KERNELBASE` frames over title +rva frames; any frame in `victory`
(hostrt / build / watch) names us.

### Step 1: HOST-RT-REVIEW-2 P1-5 + refute A P1-6 (instances / transforms at execution, run order)
(predecessor's code, finished here: one test bug fixed, the lock inversion above fixed, mutation-checked)
- Transforms: the build's `Transform3x4` points at the copy path's copy of the title's 48 bytes if a draw made one
  (refreshed at the list's submission, as a draw's: CP-A25 kept by the same path; GPU writes in the copy seen), else at
  title memory filled into the list's upload memory AT THE SUBMISSION (`fill_scratch`; CP-A25: CPU writes up to the submit
  are in it). Counted `transforms from: the copy N / title memory at the submission M`.
- Instances: read on the card when the list runs by the ported pass `INSTANCES` (larp (CNF), GPL-3.0-or-later,
  `crates/larp-gpu/src/rt.rs`, author gamingwithhomie, f209756; positions-pool outputs left out), from the copy or a
  submission-time fill (pointer layout: pointers read at the call, the 64-byte descriptions they name filled at the
  submission; counted apart); each bottom level's title address looked up (binary search over 64-bit keys) in a table of
  the RUN-ORDER records written at the submission; a miss = mask 0 + null address (inactive, DXR rule) and counted ON THE
  CARD into a buffer read back after that submission finished (`drain_counts`, ticket = the submission number); a window
  whose top levels were not read back prints `NOT READ ... a zero here is no observation`.
- Run order: a second map `RUN` gets each list's puts / stale ends from steps run at its SUBMISSION; top-level tables are
  written from it; an update or copy whose source in run order differs from the one it was recorded against is marked
  `suspect` and counted (I_Lim: a recorded list cannot be re-recorded). Stage 3 reads `run_lookup` only. Multi-queue order
  = submission order, not fences (U_Lim whether the title builds and traces on two queues).
- Contract: SILENT (RT); CP-A25 kept (inputs as of the submission); GX-A10/A12 kept (a top level holds every bottom level its
  table named until it ends; lists hold buffers until reset).

### Not built (stages 2-3 of the brief) and why (labelled)
- `compare:<family>` needs the title's query to run against the host structure, i.e. RT-CUBES-1's S2 (binding) and S3
  (translator substitution of the walk by a RayQuery, DXIL RayQuery ops not yet in our emitter). I_Lim (ordering: S3 is
  RT-CUBES-1's and not built); the seam on this side is `run_lookup` + `Structure::is_suspect` + `holds`.
- `host:<family>` with C1 read observer and C2 counters: after compare (stage acceptance row 3 before 4). I_Lim.

### Commits, tests (targeted, through the lock; NOT check.py: merge-train rule), train
- `4e3a5053e` stall stacks (`VICTORY_STALL_STACKS`); `f4d9c2a0e` step 1. Queued on the train as max/host-rt3 f4d9c2a0e.
- `cargo test -p victory-gpu --lib hostrt` 38 passed / 0 failed; `-p victory-loader --lib stall` 4/0; `-p victory-hle --lib
  bvhbuilder` 6/0 (victory-hle builds with the stall start). Logs `W\logs\hostrt3-test-*.log`.
- Mutations (`W\logs\hostrt3-mutants*.log`, two rounds + one): suspect never marked, counts read before their submission
  finished, NOT READ dropped, progress ignored (stall), frames dropped (stall), top levels in the table, first put kept in
  RUN, low-dword-only match in INSTANCES: ALL CAUGHT. The last one ESCAPED the predecessor's WARP fixture (its miss searched
  past the table's end); the fixture now lands a miss on an entry with the same low dword and catches it.
- The predecessor's failing test (`a_call_is_read_as_jobs`) was a fixture bug (layout written at the flags offset).

### What a run must read (MAX; nothing here was run)
1. Shadow rerun: FAST + `VICTORY_BVH_BUILDER=1 VICTORY_HOST_RT=shadow VICTORY_CARD_TIMES=1
   VICTORY_STALL_STACKS=15;at:60,75,85,95 VICTORY_FREEZE_HOLDER=1`. If it stalls: `stall stacks N` lines (log and
   crashes.log): the threads whose stacks do not move between dumps; any `victory` frame in hostrt / build / watch = ours.
   If it loads: sec. 5c "first shadow run" list, plus the new parts of the shadow line: `instances read when the list ran
   from: copy / title memory at the submission / pointer layout`, `counted on the card for N top levels` (NOT READ = no
   observation), `run order: ... suspect N`.
2. NOT verified: no host DXR build has run anywhere (WARP runs the passes only); the instance pass's table on the card,
   the readback, run-order steps at real submissions; the stall dumper in the real process (its test reads a parked thread
   of the test process only).
