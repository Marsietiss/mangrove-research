# DC-NATIVE-2: native replacements for GI final gather (940c2635, 2dc364df + siblings), probe temporal resolve 34fb51b8, tiled cascaded shadows be6ce5d8 (Opus 5.5, 12-10, no game)

Status: RESUMED 17:4x 12-10 on qwen4-max (claudeAgent) after the Opus 5.5 worker (acct 3) died on its
5-hour limit 17:33. Its uncommitted work (generic device harness + check include + probe) is kept and
continued; nothing started over. Worktree W\larp-dc-native-2, branch perf/larp-dc-native-2 from
perf/larp-dc-native-1 7ba8cc380. Labels: KIT / MEASURED / CODE / EXA / GUESS; limits H_Lim / I_Lim / U_Lim.

## 0. Answer first (hand-back)
INTERIM (18:1x, tests memory-queued behind MAX-COMBINED; finalized at hand-back):
- Framework extension DONE and compiling (native.rs CheckKind/Contract/indirect hook, draw.rs direct +
  indirect native dispatch, build.rs per-program variants). 34fb51b8 native port DONE: fused matches the
  translation (0 beyond tolerance, 0 class changes, max rel 0); check mode verified; planted faults fixed
  to be exercised (zero confidence / drop blend). GI gathers 940c2635 + 2dc364df ported from VODKA, all
  variants compile, device tests written, pending the queued run.
- Remaining 6 programs (8cb27ccf spatial filter + 5 tiled-shadow rasterizers): see sec. 3 shadow finding.
  The shadows are NOT a VODKA port (191ecaed is a precise ISA transcription, the slower 915ed81e class);
  a genuine algorithm-level native shadow renderer is a large recovery effort. Status + labels finalized
  at hand-back; kept in scope, MAX asked.

## 1. Recovered algorithms and data contracts per program

### Target set (nine programs; MEASURED m1135-ma census, logs\prof\dc1-census-m1135-ma.tsv)
| family | hash | name | ms/frame | VODKA replacement? |
|---|---|---|---|---|
| GI gather | 940c2635dc1312f4 | CS_FinalGather_1_1_1_0 | 0.255 | yes (885 lines) |
| GI gather | 2dc364df5d3278b8 | CS_FinalGather_0_1_1_0 | 0.1195 | yes (746 lines) |
| GI gather | 8cb27ccf2d50c606 | ScreenProbes sibling (denoiser family, VODKA-SCOUT-1 item 3) | 0.075 | NO |
| probe resolve | 34fb51b8a0312e82 | CS_ScreenProbes_TemporalResolve_ReflectiveCaustics | 0.247 | yes (593 lines) |
| tiled shadows | be6ce5d849d51127 | CS_ShadowRenderTiledCascadesCB | 0.107 | NO |
| tiled shadows | 922e1d0ee1e19a85 | ShadowRenderTiledCascades variant | 0.017 | NO |
| tiled shadows | 191ecaed66eea3b1 | ShadowRenderTiledCascades variant | 0.042 | yes (6548 lines) |
| tiled shadows | ab5455fc6abb804f | ShadowRenderTiledCascades variant | 0.025 | NO |
| tiled shadows | 804b342cb4b9d1e9 | ShadowRenderTiledCascades variant | 0.027 | NO |
GI 0.4495 + probe 0.247 + shadows 0.218 = 0.915 ms opportunity (brief's GUESS recoverable -0.3..-0.6).
NOT in scope: fog (VOLFOG-REWRITE-1 owns), 5a51983c/a53a7977 (irradiance cache, not named by the brief;
their containers were cut by the previous worker and stay in cont\ for reference).

### Translated interfaces (CODE: probe native_dc2_interfaces, builds\larp-dc-native-2\iface.log, 17:27)
All nine: user data = dword 4 Table (root param 0), dword 5 Table (root param 1); GI gathers + shadows
also dword 6 (GI) / 7 (shadows) = Other(260) = USER_GROUP_BASE (the indirect parts loop's base).
34fb51b8 reads ONLY dwords 4,5 -> free check dword 6. GI: free dword 7. Shadows: free dword 6.
Root SRVs [252 (table lists), 253 (raw byte shifts)]; no root CBV/UAV, no indexed views, no half views.
Samplers: GI 2, 8cb27ccf 1, 34fb51b8 2, shadows 5 (804b342c 3). Typed entries + constant reads per
program in iface.log (the harness's typed_entries parses them from the translation's own DXIL).

### Dispatch paths (CODE, re-checked in this worktree)
- 34fb51b8: DIRECT dispatch (State::dispatch, draw.rs:4518 hook exists from DC-NATIVE-1).
- 940c2635 + 2dc364df: INDIRECT, in OVER (indirect.rs:503): executed in SPLIT=2 parts of PART=65,535
  groups via bound_split clamp + ExecuteIndirect (draw.rs:7461-7468), group base dword set per part.
  The DC-NATIVE-1 hook in State::dispatch NEVER sees them -> the framework MUST hook the indirect path
  too (draw.rs ~7420, after bind), else the GI switches are vacuous in game (reachability rule).
- shadows: dispatched over the cascade tile list (COMPUTE-GAP-1: tile_lists.rs:528) - indirect; same hook.
- Native indirect = bind the native PSO (same root signature) and ExecuteIndirect with the SAME
  signature/records/parts/group-base loop: the record's group count stays the title's, on the card.

### 34fb51b8 history behaviour (READ SHADOW-GHOST-1 S1, required before replacing)
The title's resolve DROPS its history at disocclusion (normal/depth/motion rejection -> wSum <= 0 ->
fresh value, no history blend). The shadow-ghost mechanism S1 passes THROUGH this reset value. The
native port must keep the disocclusion test and the reset path exactly: VODKA's replacement keeps them
("skips 5 history/AO gathers + HDR blend when disoccluded (wSum <= 0)" - the same condition, the same
fresh value). The device differential includes disoccluded cases (normal flip, depth step, motion) and
the planted fault drops the depth penalty -> MUST fail.

## 2. Framework extension (native.rs) - DONE (CODE, compiles)
Contract gains: `samplers: &'static [[u32;4]]` (the immediate sampler words, exact match),
`tables: &'static [u8]` (root slots that must hold a bound indexed table at the dispatch),
`check: CheckKind` (Half { tol_ulp } = pilot scratch+compare; Texel { dword, tol_rel, tol_abs } =
translation first, then the native CHECK variant recomputes and compares each stored value against
the translation's texel in place, restoring it - native_check.hlsli). interface_holds now matches
samplers exactly. NATIVES is a slice; COUNTS sized by NATIVES.len(). check_number CLEARS the record
(the texel check accumulates with atomics). read_records: groups=0 sentinel for indirect (count on the
card, unknown here; requires r[1]>0); r[7] is max-ulp (Half) or max-rel f32 bits (Texel). report prints
a per-kind line. build.rs: per-program variant sets via `// native: texel-check` (no compare variant)
and `// native: exact-gis` (exact variants compile -Gis).
DISPATCH PATHS (draw.rs): the direct hook (State::dispatch -> native_dispatch) branches on CheckKind;
Texel check = translation Dispatch, UAV barrier, check-variant Dispatch (check word in the free dword).
NEW indirect hook (native_indirect + the exec closure in the indirect path): the GI gathers and shadows
are ExecuteIndirect (940c2635/2dc364df in indirect.rs OVER, run in 2 parts of 65,535 groups with the
group base in dword 6/7). The native PSO is bound under the SAME root signature and the SAME records /
parts / group-base loop runs; check mode runs the translation's execution first, then the check
variant's. Without this hook the GI switches would be VACUOUS in game (the DC-NATIVE-1 direct hook
never sees an indirect dispatch) - the reachability rule.

## 3. Native implementations
- 34fb51b8 (probe resolve): DONE, ported from VODKA (593 lines) + check/planted/no-early-return.
  Fused matches the translation: 0 beyond tolerance, 0 class changes, max rel 0 (most texels bit-equal).
- 940c2635 / 2dc364df (GI gathers): ported from VODKA (885/746 lines) + check/planted/no-early-return,
  group base added to SV_GroupID.x (indirect parts). In staging, device test written, pending run.
- 8cb27ccf, be6ce5d8, 922e1d0e, 191ecaed, ab5455fc, 804b342c: pending (see sec. 0 status).

## 4. Device differential tests (tolerance, planted fault, card time)
Harness (native_dc2_tests.rs, the previous worker's + this task's fixes): binds what the translation
binds. The IR parser (typed_entries) had TWO bugs the dead worker identified but died before fixing:
the annotateHandle operand was read as the return type, and rawBufferLoad's index used nth(2) not
nth(1) - both fixed; it now recovers every typed entry. Added: constant-view (CBV top-bit-set) words
via Case.heap_consts (a 4 KiB region each in the heap's raw constant view), set_tex/set_raw fills.
34fb51b8 test: 5 cases (base/packed/disoccluded/clear/reproj-off), tolerance rel/abs 2^-7, planted 1
(zero reprojection confidence) + planted 2 (drop temporal blend) MUST fail, check-mode record verified
(groups, values, beyond=0, classes=0; check-exact sees bit differences = observer not blind), timing.
GI test (gi_on_the_device, shared): 4 cases, reservoir + SH + cone paths exercised, same structure.

### Shadow family finding (CODE: VODKA 191ecaed header read 18:1x)
VODKA's 191ecaed66eea3b1 replacement (6548 lines) is NOT an algorithm-level rewrite: its own header
says "Each console instruction is one statement, with its address" and "every float value is precise" -
a line-by-line ISA transcription with precise marks. That is exactly the instruction-translation the
user's 16:31 direction rules out, and the LARP-SHADER-1 / 915ed81e lesson says precise-mark hand HLSL
runs ~0.93x (SLOWER). Porting it would fail the >= 25% rejection criterion. The other four shadow
programs (be6ce5d8, 922e1d0e, ab5455fc, 804b342c) have NO VODKA replacement; be6ce5d8's console code is
71 KB of ISA (a tile-based cascaded-shadow rasterizer: per pixel read G-buffer/depth, rebuild
position+normal, pick cascade, 3 shadow-map compares + a depth march, write 2 targets, wave-count
epilogue). A genuine algorithm-level native form (efficient wave32, no wave64 simulation) is a large
design+implementation effort, not a port. COMPUTE-GAP-1's measured fix for be6ce5d8 is the TRANSLATION
FORM (Larp LanePairs 0.23 vs our whole-wave 0.78), an existing switch owned by another track.
8cb27ccf = CS_ScreenProbes_RadianceSpatialFilter (a bilateral denoiser, wave64 8x8, 7.8 KB console code,
no VODKA): tractable algorithm recovery, attempted after the GI gathers.

## 5. Rejection criteria (written before any game measurement)
Per program (brief): REJECT if its CARD_TIMES row at the waterfront night spot does not fall by >= 25%
A vs B, OR the check arm exceeds tolerance / changes value classes / reads 0 records, OR unaccounted != 0,
OR the 30-frame sheet changes (GI/shadow crops). Written here BEFORE any measurement (17:5x 12-10).

## 6. Switch table, exe + sha256, run recipe
| switch | values | default | what |
|---|---|---|---|
| LARP_NATIVE_34FB51B8 | 0 / 1 / exact / check / check-exact | 0 | probe temporal resolve (direct dispatch) |
| LARP_NATIVE_940C2635 | 0 / 1 / exact / check / check-exact | 0 | GI FinalGather_1 (indirect, parts) |
| LARP_NATIVE_2DC364DF | 0 / 1 / exact / check / check-exact | 0 | GI FinalGather_0 (indirect, parts) |
| LARP_NATIVE_F8425D3C | (DC-NATIVE-1's, unchanged) | 0 | pilot |
Off = byte-identical old path: any_on() false -> the dispatch sites take the old code (one cached bool
read). `1` = fused (-O3); `exact` = -Gis precise control; `check`/`check-exact` = translation first
(title keeps its result) + native check variant compares in place, one `native compute <hash>` line a
frame with the admission breakdown (candidates = native + checked + translation[reasons], unaccounted 0).
EXE + sha256: pending the release build (--features defer-lists).
RUN RECIPE (MAX; one combined build, user 17:2x): waterfront night spot, LARP_DEFER_LISTS=1
LARP_CARD_TIMES=1 LARP_CARD_TIMES_ALL=1. Arms: A = all new switches off; B = the GI/probe switches =1;
C (correctness, not timed) = =check. Judge per-hash CARD_TIMES rows A vs B (>= 25% fall to keep), the
`native compute <hash> (Check)` line (beyond 0, class changes 0, records read > 0, unaccounted 0), and
the 30-frame sheet + GI/shadow crops + A-B-A blink. Reject a program whose row does not fall >= 25%,
or whose check exceeds tolerance / changes value classes / reads 0 records, or a sheet change.
One warm-up launch first (build.rs hashes the crate files into the digest -> cold host-pipeline manifest).

## 7. Sources: what each answered
- graphify-notes (17:38, this session): pointed at COMPUTE-GAP-1, NATIVE-RANK-1, SHADOW-SHIFT-1,
  VICTORY_RENDERER_TEMPORAL / native_temporal_trace nodes, the 940c2635/34fb51b8/be6ce5d8 hash nodes;
  the named notes then read (census rows, shadow form analysis, ghost S1).
- graphify-larp (17:38): located shader_cache translation()/host_shader, pipeline/host.rs HostPipeline
  (Fallback/Made/Refused/PassedOver), emit/shader.rs Shader, larp-shader/src/native.rs; rc2 snapshot,
  every line re-checked in this worktree (draw.rs:4518/4553/7461, indirect.rs:447-515, pipeline.rs:434).
- graphify-kit: (pending - GI/shadow output guarantees)
- Exa/web: (pending - Blackwell occupancy / texture gather)
- Previous worker's thread (read 17:39): its last state = harness written, check include written,
  VODKA 34fb51b8 body read, port about to start. Containers + disasm + translated DXIL/LL recovered
  from its temp scratchpad to W\builds\larp-dc-native-2\cont\ (stable, private, outside the tree).