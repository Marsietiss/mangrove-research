# RT-SPOTTY-2: dark ceiling blotches, white specks, green wash and blocky glass with rt_tile_lists=keep (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-spotty2` (worktree `W\build-rt-spotty2`), from integration 41ebc40ad. Commits: 7bfab6c45 (S3 observer + rtprobe pointer fix),
dd5d3f38c (S1 switch + approximate-form log line), 8426bef33 (CHANGES.md, Larp credit), fcf6bdcc1 (S3 read-back location through the checked helper).
Three sessions (two died on account limits at 08:25 and earlier); this note is written by the third session.
Labels: KIT / MEASURED / CODE / EXA / GUESS.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | blocked, U_Lim | Candidate cause found and a fix built behind a switch, but it is not proven. The fix is `VICTORY_RT_WAVE_WIDE=1` (launch only, default off): Larp's exact wave-wide form for CS_IrradianceCache_Shade a53a7977, _ShadeSecondary be14e72d and CS_ClusterLightsWorldSpace d3e5b737. MEASURED: all three are translated by us (not replaced) and bound in run 081201. A new INFO line names every program translated in an APPROXIMATE wave form. Must-fail tests pass. Left: one launch (S4 rows A1, A2, A3). The full per-slot input comparison with Larp's build still needs the S3 dump images (U_Lim: not observed). |
| S2 | blocked, U_Lim | No cause found and no fix built. Ruled out by code / log: Larp's eight "reflection squares" programs from 3782be1 never bind in our runs (0 log lines in 081201, not even first bind). Larp's positions pool is already ours as HOST_RT_POOL (A/B row A5). Left: the same launch. The approximate-form line names any reflection program that runs per half-wave, and the dump (`rt_dump=two`) shows whether the blocks appear before or after the resolve and whether they change between the two frames. |
| S3 | done | `rt_dump` (live `off` / `once` / `two`; armed only by `VICTORY_RT_DUMP` set at launch; off = one `Option` read per RT dispatch). Writes PNGs plus `index.txt` with written / zero / NaN / inf / negative counts and NOT LANDED. Guarded by `rtprobe::probe_ok` and the interface-pointer fix (GUESS: the cause of crash 0xc0000094 in run 015416; test `the_copy_location_holds_the_interface_pointer` fails on the old form). Tests: 22 passed (session 2, 08:17, rtdump:: rtprobe:: perf::); rerun after fcf6bdcc1, see sec. 3. |
| S4 | done | List in sec. 4. |

## 1. [S1] What the commits establish
- CODE (Larp upstream a8d0dee, `crates/larp-shader/src/emit/by_hash/whole.rs`): Larp lists CS_IrradianceCache_Shade a53a7977fe762268 and
  _ShadeSecondary be14e72d86362031 as `Rule::WaveWide`, and CS_ClusterLightsWorldSpace d3e5b737 through its IntensityBased twin's rule. Each
  console wave covers one probe's 8 x 8 map. It ORs cell / light masks across the wave and walks the bits together. Run on its own, each host
  half-wave walks different bits. GUESS: that gives blocky, wrong indirect light per probe (ceiling blotches, green wash).
- CODE (ours): no list of ours put these three in the wave-wide form (the Play-reflect22 `VICTORY_WAVE_WIDE_ONLY` list does not hold them), so they took
  paired / local-wave / inexact-SCC forms. Which one they took is not logged: the translator's WAVE64 lines go to stderr, and run folders do not keep it (MEASURED: 0
  `WAVE64` lines in 075114's victory.log).
- MEASURED (run 081201's log): a53a7977, be14e72d and d3e5b737 each have 3 lines (`shader translated`, `host pipeline`, `first bind`,
  frame 21333). They run translated in the Series X host-RT configuration.
- Built: `VICTORY_RT_WAVE_WIDE` = `1` (the three) | `all` (also Larp's other eleven wave-wide rules; never the water's 6f225b64) | unset / 0 (old
  selection; the shader cache key changes only when set). Also an INFO line `translated in an APPROXIMATE wave form` (target
  victory_gpu::pipeline, hash, form, wave_wide_listed, wave) on every cache-miss translation that ends approximate. No line for a program
  means an exact form OR a cache hit (not observed), so start that launch with a cleared cache or a changed switch.
- Caveats found by this session (CODE, Larp history):
  - Larp's clean packaged v1.1.12 (LARP-REF-1) does NOT contain 3782be1. That commit says Shade's WaveWide rule only "translates cleanly past
    0x713c" after the new maker-aware `Alike::branches_around` (alike.rs +451). So in v1.1.12, Shade itself probably still ran in half-waves
    (GUESS from the commit text), while ShadeSecondary ("Shade's, but for the s_cbranch_vccnz at 0x9f4") probably went wide.
  - LARP-REF-1's clean picture is the opening cutscene, not the gun shop. It does not yet show that Larp is clean indoors (U_Lim).
  - Our `widen` uses plain `lower::branches_around` (no maker tracing). With `=1`, Shade may still stop at 0x9f4 and fall back. The new line then
    says `local waves (APPROXIMATE...)` with `wave_wide_listed=true`.
  - If it does, the next step is porting Larp's maker-aware widening (3782be1, alike.rs; GPL-3.0-or-later, credit aptenstudio / Larp). That is I_Lim
    (cost): our translator has no `Alike` type, so it is a re-implementation in `lower.rs`, not a copy. Not started: it is worth the cost only if
    the launch shows Shade approximate AND the picture changes with ShadeSecondary + ClusterLights wide.
- Larp's newer upstream vs our port's sources (asked by the brief): rt.rs differs from v1.1.12 only by 8a84753 (#1278, transform loads
  hoisted out of the TRIANGLES loop: speed, same result; CODE). No newer RT program differs that matters here. The wave rules are taken from
  a8d0dee (newest).
- Contracts: SILENT (translation form of the title's own programs; the console's wave64 semantics are what the exact form keeps. GX rule on
  wave size if any: not checked in this session, U_Lim).

## 2. [S2] Glass
- MEASURED: Larp's 3782be1 names its "coarse reflection squares" as CS_DeferredFallback_Fallback / _BVH / _Voxels, CS_Gather / _Reference,
  CS_ResolveVBuffer_Voxels, CS_GenerateShadowMasks / _Raytraced and ClusterLightsIntensityBased. None of the nine hashes appears in 081201's log,
  and none is in Larp's replace folder. They do not run here, so they are not our glass blocks.
- RT-SPOTTY-1 sec. 5 leads still open: view 2 (structure for the "inside a volume" test: what is bound is not observed, U_Lim), and our
  translations of the denoise / temporal / hit-shading passes (the approximate-form line now names any that run per half-wave).
- No switch built for S2. GUESS for the next step: if the launch names reflection or resolve programs in an approximate form, put their hashes
  in `VICTORY_WAVE_WIDE_ONLY` (no code).

## 3. Tests (module only, tools\lock, owner RT-SPOTTY-2)
- Session 2, 08:17: `cargo test -p victory-gpu --lib -- rtdump:: rtprobe:: perf::` = 22 passed, 0 failed.
- Session 2, 08:25: `cargo test -p victory-shader --lib -- rt_wave_wide the_approximate_marker tree_cull_wide` = 3 passed, 0 failed.
- Session 3: `cargo test -p victory-gpu --lib -- shader_cache:: rtdump:: rtprobe:: perf::` after fcf6bdcc1: NOT RUN. Queued 08:29, not granted: a game was up and memory was 2.5 GB free, under the 6 GB floor. I stopped the queue entry instead of waiting. The change is one line (the same helper the passing test checks). The train's cargo check covers compile; the module tests above still stand for everything else.
- Must-fail cases: `rt_wave_wide_lists_larps_lighting_programs_only_when_on` (switch ignored or always on),
  `the_approximate_marker_is_taken_once`, `the_copy_location_holds_the_interface_pointer` (old pointer form),
  `no_pass_seen_is_not_a_clean_dump` (0 passes reported as clean), `the_picture_counts_nan_infinity_zero_and_not_landed`.

## 4. [S4] Launch-only A/B list at the pinned indoor spot (MAX runs it; I launched nothing)
Base for every row: the 075114 profile with `VICTORY_RT_TILE_LISTS=keep`, plus `VICTORY_START_SPOT=-2140.98,-5534.57,5.07,0`,
`VICTORY_START_CLOCK=12`, `VICTORY_START_ONFOOT=1`, `VICTORY_START_SKIP_CUTSCENE=1`, `VICTORY_START_CAMERA=gameplay`, `VICTORY_RT_DUMP=off`
(this only arms the dump). First launch with the shader cache cleared, or the approximate-form lines name only cache misses.

| row | change from base | how | what answers it |
|---|---|---|---|
| A0 | none; live `rt_dump=two` once the room is up | live | log `RT dump (rt_dump, RT-SPOTTY-2): ...` = images taken, NOT LANDED, first image with a NaN or an infinity. In `<run>\rt-dump\rt-dump-<n>\`, the first pass whose `out` shows the blotches / specks / green; `index.txt` nan/inf columns for the specks. `NO RT PASS SEEN` = no observation, not clean |
| A1 | log only (same launch as A0) | - | lines `translated in an APPROXIMATE wave form`: which programs (Shade a53a7977? reflection / resolve / denoise?) run per half-wave |
| A2 | `VICTORY_RT_WAVE_WIDE=1` | launch | same lines: a53a / be14 / d3e5 now absent, or still there with `wave_wide_listed=true` (= our widen refuses: port 3782be1). Picture at the spot vs R20-user-keep-0805-1.png; `rt_dump=two` again |
| A3 | `VICTORY_RT_WAVE_WIDE=all` | launch | only if A2 changes part of the picture |
| A4 | `VICTORY_WAVE_WIDE_ONLY` + the hashes A1 names for reflection / resolve | launch | glass: blocks gone or stable between the two `rt_dump=two` frames |
| A5 | `VICTORY_HOST_RT_POOL=0` | launch | glass and ceiling vs base |
| A6 | `VICTORY_UNIFIED_BACK=0` (drop UNIFIED_READ_BLOCKS too) | launch | same picture = not a memory-coherence input |
| A7 | `VICTORY_PROGRAM_REPLACE` unset | launch | our translations instead of Larp's programs: same artefacts = not Larp's programs' input |
| A8 | `VICTORY_HOST_RT` unset (console path) | launch | artefacts gone = host-RT-specific input; still there = the lighting programs (A2) |
| A9 | `VICTORY_DLSS=0` | launch | specks / blocks that only show after the upscaler (compare the dump's resolve `out` with the screen) |

## 5. Sources
- Code graph: not used in this session (session 3 read the two commits and the files they touch directly; the graph is older than the hostrt code). Kit: not
  used (no console-guarantee question was decided here; history buffers are left for the dump launch). Exa: not used (the cause question
  is about our translator vs Larp's, answered from both codebases). Larp: snapshot `ref\larp-20261207`, upstream clone `ref\larp-scout-20261207`
  (v1.1.12 = 0890fd3, a8d0dee), packaged `ref\larp-run\bin\shader-replace` (159 files; none of the twelve hashes above). Scout note
  LARP-FORKS-SCOUT-1.md (L1 lead).
