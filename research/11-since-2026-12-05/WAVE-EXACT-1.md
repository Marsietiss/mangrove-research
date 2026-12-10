# WAVE-EXACT-1: which wave64 programs really depend on 64 lanes, and their exact forms

2026-12-07, Opus 5.5 (session 096f8bf9; it resumes the Fable launch f8243acb that died at
start). No game was launched by this task. Worktree `W\build-wave-exact`, branch `max/wave-exact`, from integration
8e3ae956c. **Commit 21b443516** (the worktree is clean).
Labels: MEASURED / CODE / KIT / READ (Larp) / GUESS. Limits: H_Lim / I_Lim / U_Lim.

Switch: **`VICTORY_RT_WAVE_WIDE=dependent`** (launch only; unset = the old selection; `chain` unchanged; `dependent`
is `chain` plus the analysis). The value is part of the shader cache key, so the first launch with it re-translates
every program once (cold).

## Scope table

| id | status | evidence |
|---|---|---|
| S1 | done | Offline census (`victory-gpu` `wavecensus`, an ignored test over the pipeline book `cache-0.4.5\pipelines\known-shaders.bin`). It covers all 2763 compute programs the title ever created, cached ones included, with the play profile's switches. MEASURED: **29 APPROXIMATE** (21 `local waves (APPROXIMATE)`, 8 `(APPROXIMATE, any mask)`) and **21 asking for WaveSize(64)**; every other program is exact (counts in sec. 1). Positive control passed: c06aa621 approximate, 8dd8d739 not (under `chain`). Each approximate program gets a class from its own code (`victory-shader` `emit::wave_dep`), with per-site reasons (sec. 2). |
| S2 | done | Bug map in sec. 3, labelled and ranked. Several bugs have NO dependent program near them: trees, the truck turning black, green wash, Darner flicker, specks, shadow shift, glass blocks in our runs. |
| S3 | done (code + tests; the picture is for the launch) | `dependent`: each DEPENDENT / UNKNOWN approximate program is translated wave-wide and kept only if exact and 32-lane; EQUIVALENT ones keep their form. A WaveSize(64) translation (refused by the driver) is translated wave-wide too. One log line per program. Cost: DXIL x1.03-x1.49; card ms NO CAPTURE (sec. 4). Queued on the train. Exception: e4a9f58e has no exact form (I_Lim; Larp's replacement file covers it in the play profile). |
| S4 | done | `W\lean\Wave64\Primitives.lean` (+ `Audit.lean`), Lean v4.36.0, core only, `lake build Wave64` clean (no warnings). 25 results checked, axioms only propext / Quot.sound / Classical.choice or none, no sorryAx, no native_decide (`archive\wave-exact-1\lean-audit.txt`). L1 + L3 for the model; L5 NOT claimed (sec. 5). |

## 1. Census (S1)

Tool: `WAVE_CENSUS_BOOK=<known-shaders.bin> WAVE_CENSUS_OUT=<tsv> [WAVE_CENSUS_HASHES=..] [WAVE_CENSUS_LISTINGS=<dir
outside git>] VICTORY_LDS_BOUNDS=1 VICTORY_LDS_LOOP_ATOMICS=1 VICTORY_RT_WAVE_WIDE=chain VICTORY_LANE_SPLIT=1
VICTORY_WAVE_WIDE_ONLY=<profile list> cargo test -p victory-gpu --lib wavecensus -- --ignored --nocapture`. It calls the
same translation function the game uses (`shader_cache::translate_form`), with a 32-lane host. Outputs, outside git:
`W\archive\wave-exact-1\census-compute.tsv` (all 2763), `census-approx3.tsv` / `census-approx4.tsv` (the 50 of interest),
and `listings2\` (title code, local only; never in the repo or notes).

MEASURED forms over 2763 compute programs (run 13:15-13:22, log `W\logs\wave-exact-1-census1.log`):
2546 direct, 84 without skips, 29 without early-outs, 27 local waves (idiom; exact), 26 without skips + scalars
followed, 10 wave-wide branches, 3 wave-wide branches (driver loop), 6 threaded edges, 2 paired (listed), 1 one console
wave per host group, **21 local waves (APPROXIMATE), 8 local waves (APPROXIMATE, any mask)**. 5 refused by the
translator (CS_TraceShadowRays_Eighth / Full / Quarter / Half / FullAdaptive: "a descriptor read only as data"; not a
wave form). Host wave of the result: 1298 [32,32], 1439 free, **21 [64,64]**, 5 none.

The run logs name only cold compiles. 15 of the 29 never appeared in a log today, which was the point of S1. "Bound"
below = runs with a `first bind ... hash=` line, out of the 75 run logs of 2026-12-07. That line is printed on every
first bind, cache hit or not: 3388 lines in run 124745, so the observer is armed and 0 means not bound. Card ms per
frame = median `VICTORY_CARD_TIMES` in today's runs, in the APPROXIMATE form (MEASURED); `-` = in no top list.

| hash | program | threads, LDS | form now | class | why (first dependent site; Larp) | bound | card ms/frame | wide form |
|---|---|---|---|---|---|---|---|---|
| 0a5ecfee | CS_GenerateShadowMasks_HairOnly | 8x8, 512 | APPROX any mask | DEPENDENT | count / first-lane / prefix of masks outside the idiom (34 sites), lane reads of varying values (Larp: WaveWide) | 64/75 | 0.157 | exact x1.41 |
| 71883e40 | CS_TemporalResolve2_Opaque_FrameStatistics | 8x8, 1536 | APPROX | DEPENDENT in census 3; expected EQUIVALENT with the idiom rule through the join (committed, unit-tested; NOT EXERCISED on this program offline: census 4 not run, the user was playing) | its one lane read is the allocation idiom's base (sec. 2); mask uses are the idiom | 64/75 | 0.113 (max 0.46) | exact x1.13 |
| b7953a05 | CS_DeferredFallbacksAlpha_SkyProbe | 8x8 | APPROX | DEPENDENT | lane reads of the wave's OR of probe-mask words, then walked (Larp: WaveWideMade) | 64/75 | 0.068 | exact x1.26 |
| ce2378e5 | CS_GatherDiffusion | 4x4x4 | APPROX | DEPENDENT | wave-wide OR (DPP + permlanex16 inside 32, `readlane 32` joins the halves) gates the probe walk (Larp: ConsoleBranches) | 64/75 | 0.023 | exact x1.03 |
| f0aa2b1e / f7982472 / acf14a70 / 3c196d81 | CS_ScanMip3 / 2 / 1 / 0 | 8x8, 4608 | APPROX | DEPENDENT (conservative) | masks as numbers outside the idiom (8); first-lane reads of node words loaded through a descriptor the program also stores to (Larp lists them only for idle-lane LDS reads) | 63-64/75 | 0.011 / - / 0.005 / - | exact x1.10-1.11 |
| c06aa621 | (no name in the container) | 64 | APPROX | DEPENDENT | 13 lane reads of varying values; same site pattern as 2561af95 (GUESS: its sibling) | 12/75 | - | exact x1.31 |
| 2561af95 | (ptfx_CS_lightAtlas_Sprite per Larp) | 64 | APPROX; Larp file in the play profile | DEPENDENT | 13 lane reads (Larp: WaveWideMade) | 63/75 | 0.006 x3.7 | exact x1.31 |
| 13698681 | CS_GatherDensityAreaForReadBack | 4x4x4 | APPROX; Larp file | DEPENDENT | lane reads (Larp: ConsoleBranches) | 64/75 | 0.007 | exact x1.20 |
| e4a9f58e | CS_ProjDecalResolve_Scalarized | 64 | APPROX any mask; Larp file | DEPENDENT | first-lane read; masks (Larp: ConsoleBranches) | 64/75 | 0.050 | **APPROXIMATE too** (I_Lim) |
| c4183d3c | CS_ProjDecalResolve_Vectorized | 64 | APPROX any mask; Larp file | DEPENDENT | count / first of masks (Larp: ConsoleBranches) | 64/75 | 0.014 | exact x1.49 |
| 2e92491c | CS_EntityFireResolve_Scalarized | 64 | APPROX any mask | DEPENDENT | s_ff1 of the mask: the tile goes by its first lane | 0/75 (made, never bound) | - | exact x1.77 |
| 40bc5fd0 / f8f71293 / 294e7cdd | CS_DeferredFallback_Fallback / BVH / Voxels | 8x8 | APPROX | DEPENDENT | lane reads of the probe-mask OR (Larp: WaveWideMade) | 0/75 | - | exact x1.26 |
| b2711644 / 09038027 | CS_Gather / _Reference | 8x8 | APPROX | DEPENDENT | 12 lane reads (Larp: WaveWideMade) | 0/75 | - | exact x1.11-1.12 |
| bc76c37f / 12b0005a | CS_GenerateShadowMasks / _Raytraced | 8x8, 512 | APPROX any mask | DEPENDENT | as HairOnly (Larp: WaveWide) | 0/75 | - | exact x1.41 |
| 26206188 | CS_RTConstantCostShadowsTileClassificationNormalCones | 8x8 | APPROX | DEPENDENT | 28 mask sites outside the idiom | 0/75 | - | exact x1.19 |
| eb9a057a | CS_TraceShadowRays_ScreenSpaceOnlyFullRes | 8x8, 512 | APPROX | DEPENDENT | 18 mask sites | 0/75 | - | exact x1.04 |
| 4e816e1e | CS_TraceShadowRays_Fullres | 8x8, 4608 | APPROX any mask | DEPENDENT | 17 mask sites (on the program-replace list, no file) | 0/75 | - | exact x1.11 |
| 89ed0b98 | CS_ResolveVolumetrics | 8x8 | APPROX | DEPENDENT | 3 lane reads | 0/75 | - | exact x1.23 |
| 4031c6c0 / 0ffd3b91 / 3c9d23fa | CS_TemporalResolveOpaque_FrameStatistics / 1_Opaque_FrameStatistics / Opaque2 | 8x8 | APPROX | as 71883e40 (0ffd3b91 has 3 such reads: expected equivalent only if all three are the idiom base) | lane reads; mask uses are the idiom | 0/75 | - | exact x1.10-1.15 |
| 55d2bce9 | CS_ClusterLightsWorldSpaceIntensityBased | 4x4x4 | APPROX any mask | DEPENDENT | 7 lane reads (the lights' test answers); twin of d3e5b737 (exact under chain) | 0/75 | - | exact x1.41 |

Already exact under the play profile (not in the 29): the chain five (8dd8d739, 0a5d4f90, a53a7977, be14e72d,
d3e5b737), the tree culls 55679a05 / 89d08e56 (`local waves (idiom)`, [32,32] with the profile's switches).

**WaveSize(64) (a second wave-form fault, found by the census).** 21 programs translate in the "direct" form with
WaveSize(64). The 5080's waves are 32 lanes (H_Lim: NVIDIA has no 64-lane waves), so the driver refuses them.
MEASURED over today's 75 logs: `host pipeline refused ... 0x80070057` 75-76 times each for
407eca66 CS_Emit_Dynamic_Model_AttachMesh, 57f1b81d _EdgeHashGrid, 5e3dd99e _AttachMesh_Skinned,
6b82bc7d CS_CollectTriangles_Meshlets and 02384a60 CS_DefragHeap_ComputeRelocations (which the title binds). These five
never run on the 5080. The other 16 (CS_Emit_Dynamic_Model, Skinned, Edge, EmitCounts; the hair
SampleHairScreenSpace pair; seven ProjDecalTrail / LiquidTrail programs; the other DefragHeap; CS_CollectTriangles) were
not made in today's runs. `dependent` translates these wave-wide as well (sec. 4). Whether the wide form gives each of them an exact 32-lane form is NOT EXERCISED offline (census 4 not run); the tree culls, the same fault, did get one (TREE-POPIN-1), and the launch line `taken=` answers it per program.

## 2. How the class is decided (S1, CODE)

`victory-shader/src/emit/wave_dep.rs` reads the console program as the translator does (spill build, structure) and
lists every cross-lane site: `v_readfirstlane` / `v_readlane` / `v_writelane`, a lane mask read as a number (the
translator's own `reads_mask_as_data`: counts, first bit, prefix, SCC branches), `ds_permute` / `ds_bpermute`, and an LDS
read reached by another lane's write with no barrier. A site is NEUTRAL only when one of these rules shows it gives the
console's result per half-wave:
- the value read is alike in every lane: the translator's `lane_uniform`, extended to loads at an alike address through
  a descriptor the program never stores to, and to vector ALU ops of alike operands (Lean `readlane_half_alike`);
- a waterfall step: the scalar read is compared at once with its own source (`v_cmp(x)_eq`), so only lanes holding that
  value use it;
- the mask uses are the allocation idiom (`lower::wave_local` passes), and the read is the reservation's base (an
  atomic's return, also through the join after the reserving branch). Lean `idiom_*`: one slot per lane inside the
  console's reservation, equivalent up to slot order; slot for slot only when the lo half reserves first.
- an LDS read after a write with no barrier: same lane's own address, or ordered by the translation's group barrier
  before every LDS access of a split console wave (`lower.rs` `split_lds` / `lds_meetings`).
Anything else is DEPENDENT (correctness first: unproven = dependent). An analysis error = UNKNOWN, treated as dependent.
The analysis shows a site may change a result. It does not show that real data makes the halves differ (that is the
launch's job).

Over-flagging found by reading the listings and fixed (each with a test): ScanMip LDS reads (ordered by the
translation), descriptor words loaded at an alike index, waterfall loops, the idiom's base read (the four
TemporalResolve FrameStatistics programs had only this one dependent read).

Tests (`wave_dep_tests`, 2 tests, both with must-fail cases):
- the classes of ten synthetic programs: count, first lane, alike, LDS other / own slot / barrier, alike load, per-lane
  load, stored descriptor, waterfall with and without the compare, the idiom and the idiom leaked;
- on the card, MEASURED: the half-wave form gives **16** where the console gives 48 (count), **32** where it gives 0 (first
  lane's id), and 77 = 77 (alike); the exact form gives 48. 3 of 3 cases ran on the card.

## 3. Bug map (S2), ranked by likely picture impact

1. **Brown blotchy ceiling (RT-SPOTTY-3): fixed** by `chain` (MEASURED, run 124745, the user's "beautiful"). The four
   chain programs are dependent by this analysis too; `dependent` keeps them exact.
2. **Sky / haze / halo against the sky: ce2378e5 CS_GatherDiffusion and b7953a05 CS_DeferredFallbacksAlpha_SkyProbe.**
   CODE: both dependent through a wave-wide OR that gates a probe walk; per half-wave each half walks only its own
   probes. MEASURED: bound in 64 of 75 runs, card 0.023 + 0.068 ms. Picture link GUESS, from the names and the tester's
   list "atmospheric diffusion / halo around dark silhouettes against sky". The cloud-sort fix (a1bf269d, LDS_ONLY) is
   not a wave-form program.
3. **Shadow ghost / smear and reflection ghosting: 71883e40 TemporalResolve2_Opaque_FrameStatistics** (READ:
   DARNER-VISUAL-1 and COMMUNITY-EXPORT-ANALYSIS-1 name it among the wave64 resolves behind reflection smear).
   If the launch says `kept its form` for it (equivalent), it is not this bug's cause; if `translated`, its exact form runs. SHADOW-GHOST-1's ranked cause is CS_ScreenProbes_TemporalResolve plus our ambient raise; that
   program is not in the 29 (CODE).
4. **Hair shadows: 0a5ecfee CS_GenerateShadowMasks_HairOnly**, dependent (34 mask sites), bound 64/75, 0.157 ms. GUESS
   for any open shadow complaint on characters. SHADOW-SHIFT-1 (whole shadows jumping) has its cause in the UNIFIED_BACK
   copy-back, already fixed in integration: NO dependent program near it.
5. **Missing work (WaveSize(64) refusals): DefragHeap_ComputeRelocations, Emit_Dynamic_Model x3,
   CollectTriangles_Meshlets.** MEASURED: never run. Picture effect U_Lim: what the title loses when its heap
   defragmentation or dynamic-model emission never runs is not known. GUESS: streaming or texture faults, or missing
   dynamic geometry in console-side RT data (host RT builds its own).
6. **Particles' light atlas: 2561af95 / c06aa621.** 2561af95 is replaced by Larp's file in the play profile; c06aa621
   (bound 12/75) is not. GUESS: particle lighting.
7. **Decals: e4a9f58e / c4183d3c** are replaced by Larp's files in the play profile: no effect there.

No dependent program near these bugs:
- **Tree flicker / vanish / pop-in.** The culls are exact under the profile. TREE-POPIN-1's WaveSize(64) fix is now
  also covered by `dependent`'s general rule.
- **The user's 13:39-13:41 truck** (run 20261207-133533: the truck's texture turns black, recovers, turns black again;
  seen in older builds too; the white trees went away). A texture or descriptor fault; no approximate program is near it.
  GUESS, unproven: item 5's refused DefragHeap_ComputeRelocations is the only wave-side candidate (a heap whose
  relocations are never computed).
- **Green wash.** MAX-GREEN-1: texture stand-ins.
- **Darner flicker.** Present-order switches.
- **Specks.** The title's dust, RT-SPOTTY-4: normal.
- **Shadow shift.** See 4.
- **Blocky glass reflections in our runs.** Larp's "reflection squares" programs (DeferredFallback x3, CS_Gather x2,
  GenerateShadowMasks x2, ClusterLightsIntensityBased) are all DEPENDENT, but were bound in 0 of 75 runs today
  (MEASURED, armed observer). They would matter only in a mode that binds them.

## 4. Exact forms (S3) and their cost

`VICTORY_RT_WAVE_WIDE=dependent`, in `crates/victory-gpu/src/wavedep.rs` `retake`, called from
`shader_cache::translate_one` (cache misses only):
- **Approximate program:** run the analysis. EQUIVALENT keeps its form (log line `... kept its form`). DEPENDENT or
  UNKNOWN is translated again with the wave-wide form (`with_wave_wide`, the same form `chain` uses); it is kept only if
  exact and in waves the device runs. Log line `... translated` with class, old form, verdict, host wave and the reason.
- **WaveSize wider than the device (`too_wide`):** translated again wave-wide, kept if exact and fitting. Log line
  `... wider waves than the device: translated again`, with `taken=`.
- **Unset:** `retake` returns at once. The selection is unchanged and only one `OnceLock` is read (CODE). The emit change
  only records the form's name in a thread-local. `chain`: unchanged (`rtchain::parse` accepts `chain` or `dependent`;
  test).

Correction cost, CODE + MEASURED:
- DXIL size of the wide form over the approximate one: x1.03 (ce2378e5) to x1.49 (c4183d3c), x1.77 for 2e92491c (never
  bound).
- Card time NO CAPTURE: no run has used the wide forms with `VICTORY_CARD_TIMES` (the chain run had none). Upper bound
  for scale, MEASURED approximate forms: the dependent programs that are bound and not replaced cost 0.157 + 0.113 +
  0.068 + 0.023 + 0.011 + 0.005 ms ≈ 0.38 ms/frame today. The wide form adds two group barriers per widened branch, so
  expect a fraction of that, not a multiple of the frame. The launch below measures it.
- Translation: one cold pass of every program on the first launch (new cache key).

I_Lim: e4a9f58e CS_ProjDecalResolve_Scalarized. Our wave-wide form is approximate too. In the play profile Larp's
replacement file runs instead (MEASURED: `program replaced` in run 124745), so nothing changes there. Without the
replacement it stays approximate until the wave-wide lowering handles its any-mask sites.

**Tests: MEASURED, lines in `W\logs\wave-exact-1-tests4.log` / `-tests3.log` / `-census*.log`:**

| suite | result |
|---|---|
| victory-shader `wave_dep` | 2 passed |
| victory-shader `wave64_tests` (regression) | 25 passed, 17 ignored |
| victory-gpu `wavedep` / `rtchain` / `shader_cache` | 8 passed |
| census (all compute programs, positive control) | 1 passed |
| census on the 50 | NOT RUN: the user was playing (13:32 on); no cargo while the user plays. The census-3 classes above are from before the last rule |

The full `check.py` is the conductor's, once per train.

### The ONE launch for MAX

- Today's play profile (as run 124745: take + RT, Series X, host RT) with **`VICTORY_RT_WAVE_WIDE=dependent`**
  (replacing `chain`) and **`VICTORY_CARD_TIMES=1`**. Fresh cache key: one cold translation pass at load.
- Lines that prove it took, in the first minutes of `victory.log`:
  - `wave dependence (VICTORY_RT_WAVE_WIDE=dependent, WAVE-EXACT-1): translated`, with `form=exact (the wave-wide form
    took)` for 0a5ecfee, b7953a05, ce2378e5, the four ScanMips and c06aa621 (and the rest as bound);
  - `... kept its form` for the EQUIVALENT ones (expected: the TemporalResolve FrameStatistics programs; any other is worth reporting);
  - `... wider waves than the device: translated again ... taken=true` for 02384a60, 407eca66, 57f1b81d, 5e3dd99e,
    6b82bc7d, and then NO `host pipeline refused` line for them;
  - `RT chain wave-wide ... form=exact` for the chain five (unchanged);
  - none of the dependent hashes in `translated in an APPROXIMATE wave form` except e4a9f58e (replaced).
  - Stop at once if a `translated` line says the wide form did not translate for a bound program, or if a device
    removal follows a newly made pipeline.
- Spots and pictures:
  - the gun shop ceiling (-2140.98, -5534.57, 5.07), to confirm the chain result holds;
  - outdoors at dusk against the sky (haze and halo around silhouettes: GatherDiffusion / SkyProbe), with the picture
    compared with today's runs;
  - a character in sun shadow (hair shadow masks);
  - glass and windows (reflection resolve);
  - the truck from run 133533 (does the black texture still come and go once DefragHeap runs? a control for the
    guess in sec. 3).
- Numbers: `VICTORY_CARD_TIMES` per program for the 9 bound dependent hashes, against the approximate medians above. If a
  difference is real, a profiler capture (PIX or Tracy) is needed before any ms claim.

## 5. Lean (S4): `W\lean\Wave64\` (ARCH-7, Department of Applied Runic Mathematics)

Model: lanes 0..63, a console 64-lane result per lane, the host EXACT form (halves exchange what the other holds), and the
host APPROXIMATE form (each half alone). Each primitive the dependent programs use has three theorems:
- exact = console for every input (L1);
- a concrete 64-lane counterexample where half ≠ console (L3 must-fail);
- where the analysis keeps a site neutral, the rule as a theorem.

| primitive (used by) | exact (L1) | must-fail (L3) | neutral rule |
|---|---|---|---|
| mask count `s_bcnt1` (ScanMip, shadow masks, TraceShadowRays) | count_exact | count_half_wrong (all set: 32 vs 64) | - |
| mask any / SCC branch (all any-mask programs) | any_exact | any_half_wrong (only lane 40) | - |
| prefix `v_mbcnt` (ScanMip, shadow masks, RTConstantCost) | prefix_exact | prefix_half_wrong (lane 32: 0 vs 32) | - |
| lane read `v_readlane` (GatherDiffusion, DeferredFallback, CS_Gather, SkyProbe) | readlane_exact | readlane_half_wrong | readlane_half_alike |
| first lane `v_readfirstlane` / `s_ff1` (all) | first_exact | first_half_wrong | - |
| reductions (DPP + permlanex16 + readlane 32/0: GatherDiffusion) | tree_exact (any operation, in the console's tree order) | tree_half_wrong | - |
| permute / LDS exchange | permute_exact | permute_half_wrong | permute_half_local (own half / own slot) |
| allocation idiom (TemporalResolve FrameStatistics) | idiom_lo_first (slot for slot) | idiom_hi_first_differs | idiom_hi_first_injective + idiom_hi_first_in_range (one slot per lane inside the console's range) |

Float reductions: `tree_exact` needs no associativity when the host combines in the console's tree order (lo tree, hi
tree, then the two). In any other order, equality needs associativity, which IEEE addition lacks: **U_Lim** for a host
form whose order differs, such as the driver's own wave sum. Limit: the proofs cover the primitives' semantics. They do
not show that our Rust / SPIR-V / DXIL emission implements `exact*` (**L5 not claimed**); that rests on the GPU tests
(the card numbers in sec. 2). Values are Nat: mod-2^32 wrap is a homomorphism for +, so the integer results carry over
(stated in the file header, not proved).

## 6. Sources used, per source

- **Code graph** (graphify-code, src-current): `emit_forms`, `widen`, `wave_local`, `lane_uniform`, `split_lds` and
  callers; lines re-read in the worktree.
- **Kit** (graphify-kit, GDKX 10.0.26100.9661, "Wave64 mode"; own words): compute waves are 64 lanes by default on the
  console, kept where cross-lane ops or LDS are used. Contracts: SILENT on wave size (no CP / GX / LD / MEM / WT rule).
  The exact form keeps the console's 64-lane semantics; the equivalent class changes nothing the title can see.
- **Larp** (`W\ref\larp-scout-20261207` a8d0dee, GPL-3.0-or-later, credit Larp / aptenstudio): `by_hash` rules as the
  reference list. Agreement: every Larp whole-wave hash among the 29 is DEPENDENT here too, with no code copied. Ours
  also classes programs Larp has no rule for (c06aa621, 2e92491c, RTConstantCost, TraceShadowRays, ResolveVolumetrics,
  TemporalResolve).
- **Exa**: not used. The question is about the title's own code and our translator; the kit, the code and the card
  test answered it.

## 7. Recommendations (the assigner's decision)

- After the launch, if the lines and the pictures hold: make `dependent` the play-profile value in
  `tools\xrt_defaults.py`, replacing `chain`.
- TREE-POPIN-1's `VICTORY_TREE_CULL_WIDE` lists four hashes; `dependent`'s too-wide rule is the general case and could
  retire it once the launch shows the culls' line.
