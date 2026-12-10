# LARP-SHADER-2: why Larp's translated programs run at low occupancy on the RTX 5080, and LARP_MESH_LOOP

Branch `perf/larp-shader` in `W\larp-shader`, commits **2cd49c8** (LARP_MESH_LOOP) + **141406d** (harness A/B for part C, test-only) + **8123e69** (equivalence marker inputs, test-only) on b337370 (LARP-SHADER-1). Exe `W\builds\larp-shader-2\bin\larp.exe`
(sha256 `75f0684bf15148bae3b19c40be100bf46b08aa2a64630cf73c654cc39cb1f146`, pdb `14ca97ef24eb2d13aae8d23e2dce5636b5c6bca03cc2c137e4c716eee2d70287`).
Resumed 15:49 from the dead thread (acct 3, died 15:46 on its limit); all numbers below were re-read from disk or re-measured in this session.
Data: `W\builds\larp-shader-2\data\` (regs\, logs\, tools\), traces `W\logs\ngfx\ls2\`, harness exes `W\builds\larp-shader-2\occ\`.

## First lines: what is NOT proven, with class

- **Game-frame gain of LARP_MESH_LOOP: U_Lim** until MAX's launch. The harness measures the mesh programs alone with synthetic inputs.
  On zero inputs every one of 19 timed mesh programs gets faster (mesh+pixel card time -20.9 %). On the pattern inputs the total is -6.7 %, but **df4b2c77 is
  +27 % slower** (10.1 -> 12.8 ms a call: with that pathological input one call runs for ms, latency-bound, and four warps a group hide latency better than one).
  So the game may also show a loss on some program. Only LARP_CARD_TIMES_ALL in the game decides.
- **Equivalence: all 34 mesh programs counted, 34 same as off, planted caught in 34** (second supervisor restart 16:5x: c89489af had been left uncounted as I_Lim;
  it is now counted, commit 8123e69, `data\logs\equiv-mloop-8.log`). Cause found in its DXIL (`dxc -dumpbin` of the translation): it does its vertex work only when a loaded
  dword equals the marker 0x00CDFFFF (`icmp ne i32 13500415`, else every output is the zero branch); the pattern's floats (0x3F/0xBF..) and packed indices (fields < 128)
  can never make that value, so more seeds could not help. `LARP_OCC_MAGIC=00CDFFFF` plants it in one dword in four from seed 16 on (past the seeds every other program was
  counted on, so their inputs are unchanged): c89489af seed 20, 729,773 output dwords other than zero, on = off in all, planted differs in 342,994.
- **PIX route for per-program occupancy: I_Lim.** `pixtool` export of the Larp capture (Developer Mode on) gives only timing and pipeline statistics
  (`data\pix\counters.txt`: EOP/TOP durations, CS/PS invocations, clipper counts). There is no register or occupancy counter without NVIDIA's PIX plug-in counters.
  The driver figures come from the two routes below instead.
- **D3D12 per-thread registers** come from Nsight GPU Trace per-marker counters: `tpc__sm_rf_registers_allocated` / (`warps_active` x 32).
  That is a derived figure (not a per-shader field). It agrees with the Vulkan pipeline-statistics figure within a few registers for the programs that ran long enough (table A).
- Three mesh programs get no register cut from the loop: a657e35d (255, 528 B of local memory, spills), fe660f2d (226), and db875f50 (56 -> 60, +4).
  a657e35d is still -46 % card time in the harness.

## Scope table

| item | status | evidence | class if not |
|---|---|---|---|
| A1 registers per thread, DXIL view AND driver | DONE | table A: console VGPR/SGPR, DXIL peak live values, driver regs on two routes: Vulkan pipeline-executable statistics (DXIL -> dxil-spirv -> NVIDIA 621.47 Vulkan driver, `tools\vkregs.py`) and D3D12 Nsight GPU Trace (`logs\ngfx\ls2\base`, `X-base.tsv`). Routes tried: PIX (I_Lim, above), Nsight GPU Trace (works, elevated), Vulkan statistics (works) | |
| A2 wave size handling | DONE | sec. A2 | |
| A3 SGPR emulation and its register cost | DONE | sec. A3, column "uniform at peak" | |
| A4 groupshared / group size vs limiter | DONE | sec. A4 | |
| B translator change behind a switch, driver before/after, equivalence + must-fail, harness card time | DONE | `LARP_MESH_LOOP`; sec. B | game effect U_Lim (above) |
| C driver-side effect of F16_NATIVE / LEGACY_MUL_PROVE / XLATE_LOADS | DONE on the asked method (D3D12 harness + Nsight GPU Trace), all six switch values | sec. C3 (redo after the supervisor restart 16:2x): commit 141406d, one ngfx process per switch value, off and on side by side with a barrier before each call, per-program noise band from 6+ independent off readings, byte-identical jobs as control; Vulkan route kept as a second view (sec. C) | |
| D release exe through the lock + pdb + sha256, launch arms | DONE | sec. D | |

## Switch table

| switch | values | default | live or launch | cache key |
|---|---|---|---|---|
| `LARP_MESH_LOOP` (new, 2cd49c8) | unset / `0`: off (byte-identical DXIL, test `mesh_loop_off_is_byte_identical_and_on_loops_four_waves`); `1`/on: a mesh group of N>1 host waves of 32 becomes one wave of 32 looping N times | off | launch (read once, `OnceLock`) | yes (`larp_shader::SWITCHES`, test `every_switch_is_in_the_cache_key`) |
| `LARP_F16_NATIVE` (LARP-SHADER-1) | 0 / 1 native / 2 add | off | launch | yes |
| `LARP_LEGACY_MUL_PROVE` (LARP-SHADER-1) | 0 / 1 | off | launch | yes |
| `LARP_XLATE_LOADS` (LARP-SHADER-1) | wide / dom / all | off | launch | yes |

Harness-only (test build, never in larp.exe): `LARP_OCC_JOBS, _SECS, _REPS, _GROUPS, _SIZE, _FILL=pattern, _UD=pattern, _SEEDS, _DUMP, _AB=mesh`.

## A. Why occupancy is low, per program (top programs by card ms, LARP-120-2 census `cardtimes-all-1108.tsv`)

Ranks 1-5, 8-10 and 12 of the census are not translated programs (between-list gaps, DLSS, RT builds). The table holds every translated stage of ranks 6-37.
"warps/SM" is the theoretical figure from the driver's registers (64K registers an SM, 256-register allocation granule, 48 warps).
The limiter is what caps that figure. Full table, all ranks: `data\regs\A-table.md`, `base.table.tsv`, `L-base.occ.tsv`, `X-base.tsv`.

| rank | card ms | program | stage | host group | console VGPR/SGPR | DXIL peak live 32-bit (+i1) | uniform values live at peak / all | driver regs (Vulkan, launch form) | driver regs D3D12 (Nsight) | groupshared B | warps/SM (theor. occ %) | limiter | LARP_MESH_LOOP=1: driver regs / warps/SM |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 | 0.632 | 6d7fe774 | CS | 32 | 86/92 | 128 (+33) | 39/149 | 168 | 132.3 | 2432 | 12 (25) | registers | unchanged |
| 7 | 0.600 | 915ed81e | CS | 32 | 144/94 | 183 (+67) | 89/238 | 168 | 166.3 | 4096 | 12 (25) | registers | unchanged |
| 11 | 0.435 | d1991e2e | FS | 32 | 94/95 | 129 (+37) | 55/162 | 72 | - | 0 | 28 (58) | registers | unchanged |
| 11 | 0.435 | a657e35d | MS | 128 | 206/105 | 189 (+103) | 35/226 | 255 | 240.0 | 0 | 8 (17) | registers | unchanged (255, spills) |
| 13 | 0.400 | 64ea0f34 | FS | 32 | 35/105 | 76 (+15) | 52/90 | 56 | 65.1 | 0 | 36 (75) | registers | unchanged |
| 13 | 0.400 | adc5c689 | MS | 128 | 136/96 | 155 (+60) | 74/201 | 231 | 241.7 | 0 | 8 (17) | registers | **215 / 9** |
| 15 | 0.351 | d9fcb8a4 | FS | 32 | 31/80 | 42 (+21) | 16/53 | 40 | 51.0 | 0 | 48 (100) | warp slots | unchanged |
| 15 | 0.351 | df4b2c77 | MS | 128 | 111/96 | 140 (+46) | 73/184 | 255 | 255.6 | 0 | 8 (17) | registers | **208 / 9** |
| 16 | 0.350 | 6539386a | FS | 32 | 35/105 | 76 (+15) | 52/90 | 56 | 63.5 | 0 | 36 (75) | registers | unchanged |
| 16 | 0.350 | 89a62261 | MS | 128 | 138/96 | 151 (+66) | 74/203 | 221 | 239.0 | 0 | 8 (17) | registers | **217 / 9** |
| 17 | 0.331 | 7affbd5b | VS | 32 | 10/12 | 17 (+3) | 12/14 | 28 | - | 0 | 48 (100) | warp slots | unchanged |
| 17 | 0.331 | 7c649c42 | FS | 32 | 26/96 | 54 (+15) | 47/60 | 40 | 40.7 | 0 | 48 (100) | warp slots | unchanged |
| 18 | 0.319 | 3084ebdc | FS | 32 | 4/24 | 12 (+2) | 3/6 | 16 | 18.0 | 0 | 48 (100) | warp slots | unchanged |
| 18 | 0.319 | ff2afa5e | MS | 128 | 116/96 | 123 (+49) | 43/169 | 207 | 205.7 | 0 | 8 (17) | registers | **157 / 12** |
| 19 | 0.301 | 34fb51b8 | CS | 32 | 63/96 | 54 (+61) | 24/92 | 80 | 94.9 | 768 | 25 (52) | registers | unchanged |
| 20 | 0.286 | 5cf00dc3 | CS | 32 | 87/105 | 125 (+89) | 74/209 | 168 | 94.9 | 2944 | 12 (25) | registers | unchanged (LOADS: 128 / 16) |
| 21 | 0.267 | 2dc364df | CS | 32 | 64/82 | 77 (+34) | 42/102 | 96 | 62.6 | 768 | 21 (44) | registers | unchanged |
| 22 | 0.244 | 48e74d16 | FS | 32 | 96/96 | 106 (+66) | 17/162 | 154 | 140.0 | 0 | 12 (25) | registers | unchanged (F16=1: 128 / 16) |
| 25 | 0.185 | 9b330a4c | MS | 128 | 98/95 | 116 (+42) | 39/146 | 176 | 244.1 | 0 | 8 (17) | registers | **143 / 14** |
| 27 | 0.173 | b7a81f5b | MS | 128 | 30/71 | 71 (+14) | 48/77 | 193 | 232.2 | 0 | 8 (17) | registers | **127 / 16** |
| 28 | 0.170 | 903776ba | MS | 128 | 125/96 | 146 (+48) | 50/186 | 233 | 230.4 | 0 | 8 (17) | registers | **202 / 9** |
| 29 | 0.170 | cf43bdbf | MS | 128 | 36/100 | 89 (+19) | 69/107 | 217 | 169.7 | 0 | 8 (17) | registers | **124 / 16** |
| 30/37 | 0.167 | 0a2ea81c | MS | 128 | 70/79 | 99 (+20) | 52/116 | 255 | 229.0 | 0 | 8 (17) | registers | **182 / 11** |
| 31 | 0.164 | fe660f2d | MS | 128 | 136/96 | 148 (+62) | 54/202 | 226 | 241.7 | 0 | 8 (17) | registers | unchanged |
| 32 | 0.163 | 5a51983c | CS | 32 | 114/105 | 158 (+85) | 88/226 | 168 | 92.3 | 3968 | 12 (25) | registers | unchanged |
| 35 | 0.142 | 56a84ca7 | MS | 128 | 128/82 | 112 (+117) | 67/116 | 255 | 254.2 | 0 | 8 (17) | registers | **189 / 10** |
| 36 | 0.141 | ba8d52f4 | MS | 128 | 34/51 | 57 (+18) | 29/60 | 174 | 155.4 | 0 | 8 (17) | registers | **96 / 21** |

(FS rows of mesh draws: the pixel program of that draw. D3D12 column "-": too few cycles in the trace to divide.)

**What limits occupancy: registers, in every top program but the three tiny ones.** Two classes:

1. **Mesh programs (13 of the 27 stages above, 6.88 ms of the frame's card time in 535 mesh draws incl. their pixel programs): group size, not the code.**
   Their DXIL peak is 57-189 live values, but the driver allocates 172-255 registers and holds them at 8 warps an SM (17 %).
   MEASURED in the dead thread on one program (ba8d52f4, Vulkan statistics): 64 registers at a 32-thread group, 112 at 64, 197 at 128. The driver runs a mesh group in
   one warp and keeps all 128 threads' state in each lane (NVIDIA's own meshlet samples use `WORKGROUP_SIZE = 32` and loop, nvpro-samples `drawmeshlet_nv_basic.mesh.glsl`, Exa).
   Translator construct: the host group is the console group rounded to waves, `lower.rs:2922` `s.threads = Some([ms.threads, 1, 1])` (`native.rs:287` "the HLSL group rounded up
   to waves"). The console group is 128 because the console compiler grows a mesh group to its largest output array, one export slot a thread (kit mesh page ms-scarlett.md,
   "Mesh Shader exports" fix-up step 1). The translation keeps slot = flat thread index (`lower.rs:6603` `mesh_thread`).
2. **Compute and big pixel programs: the code's own live values, with console scalars held per thread.** 168 registers (12 warps, 25 %) for 6d7fe774, 915ed81e, 5cf00dc3 and 5a51983c,
   whose console programs use 86-144 VGPRs. The DXIL peak is 125-183 live values, of which 39-89 are wave-uniform (console SGPR values, A3).

### A2. Wave size handling (wave64 on 32-lane NVIDIA)

- Host waves are 32 on the 5080 (`set_host_max_wave`, `lower.rs:2283`; harness prints "host waves 32..32 lanes"). No program gets a WaveSize attribute of 64. A console wave64 program
  runs as host waves of 32, with forms chosen per program (LARP-XLATE-COST-1 sec. 7: of 851 wave64 compute programs, 48 % need no emulation, 26 % only group-barrier meetings,
  26 % wave-wide ops in 32-lane waves).
- **The top compute programs are console wave32 code** (6d7fe774, 915ed81e, 34fb51b8, 2dc364df, 5cf00dc3, 5a51983c, 940c2635: no `v_mbcnt_hi`, LARP-XLATE-COST-1 table).
  On those, 32 is the native size and lane emulation costs nothing in registers. The groupshared bytes they carry (768-4096 B) are the translator's exchange slots
  (`exchange_halves` `lower.rs:5691`, `wave_base` `lower.rs:5611` LDS counter, `halves` slot `lower.rs:2906`) plus the console's own LDS. At 12 warps an SM that is 3-48 KB an SM,
  far below the SM's shared memory. It is not the limiter.
- **The mesh programs are console wave64 NGG** (`v_mbcnt_hi`; dis of ff2afa5e: `v_lshl_add_u32 v0, s1, 6, v0` = wave id x 64 + lane). The translator makes them one
  128-thread host group. That is where the wave size costs: not in lane-emulation instructions (6,640 of 6,685 mesh programs end with no wave-wide host op, LARP-XLATE-COST-1)
  but in the group size the NVIDIA driver serialises into one warp (A1 class 1). `LARP_MESH_LOOP` (B) is the change for this.
- ballot / readlane widening: in the top programs only readfirstlane (3-87 a program) and DPP / permlane in the wave32 compute programs. These are native-width ops on a
  32-lane host. A readlane above lane 31 in a wave64 program goes through the LDS exchange (2 barriers a round). None of the top-10 programs needs it.

### A3. Scalar-register (SGPR) emulation

- DXIL has no scalar registers: every console SGPR value becomes an ordinary SSA value, so each thread has its own copy. Whether the NVIDIA compiler keeps it in a uniform register
  is the driver's analysis. Translator constructs that defeat it: values joined at per-lane branches (`scalar_escapes` `lower.rs:1138`) and descriptors joined after a per-lane
  skip, which become `NonUniformResourceIndex` handles (`joined_alike` `lower.rs:9583`).
- **Register cost, MEASURED in the DXIL view** (column "uniform values live at peak", `tools\peak.py` over `dxc -dumpbin`): 39 of 149 (6d7fe774), 89 of 238 (915ed81e),
  74 of 209 (5cf00dc3), 88 of 226 (5a51983c) values live at the register peak are wave-uniform. That is 26-39 % of the peak.
  If the driver held all of them per lane, they would account for the gap between the console VGPRs (86-144) and the driver's 168. The driver figure does not split per-lane
  and uniform registers, so how many the driver itself moved to uniform registers is U_Lim (no per-register-class driver counter found on either route).
- Console SGPR counts (80-105 in the top programs) are not a host cost by themselves. Only the per-lane copies are.

### A4. LDS / groupshared and group size vs the limiter

- Compute: host groups are 32 threads (one host wave) for the wave32 programs, 64 for 3b471c12 / f0c91b4d. Groupshared 0-4096 B. With 168 registers the register file
  caps them at 12 warps an SM, long before shared memory (12 x 4 KB = 48 KB) or warp slots (48). Limiter: registers.
- Mesh: groupshared 0 for all 34 translated mesh programs (no LDS, no barrier: the precondition of B, checked by the pass per program). The group size (128) drives the
  registers (A1 class 1). Limiter: registers.
- Pixel / vertex: groups are 32 by definition. 7affbd5b, 7c649c42, 3084ebdc, d9fcb8a4 are at 48 warps (warp-slot limit). Nothing to gain there.

## B. LARP_MESH_LOOP (commit 2cd49c8)

**Change** (`bitcode.rs:772` `Module::mesh_loop`, called at `lower.rs:3823` when the switch is on): a mesh program of N > 1 host waves (threads a multiple of 32) is
declared 32 threads wide. Its code runs N times in a loop; pass k is the threads 32k..32k+31 (`flattenedThreadIdInGroup` = 32·pass + lane). `SetMeshOutputCounts` stays once,
before the loop in the entry block. Every return ends a pass; the last pass returns. **Refused, module unchanged** (counted in `MESH_LEFT`): groupshared memory, barriers,
`threadId` / `threadIdInGroup` other than the flat index, counts not in the entry block or set twice, no flat index read. All 34 mesh programs of the census take it (none
refused). Off is byte-identical. Prior art: [upstream PR #773](https://github.com/larpcity/larp/pull/773) (`LARP_MESH_LS32`, same idea, stricter whitelist, closed 12-07 by the maintainer; its whole-frame NVIDIA A/B
was neutral, 31.6 -> 31.7 ms, on a build that folded only meshes with <= 8 KiB of output).

**Driver registers before/after** (same method both sides, launch form, `regs\L-base.occ.tsv` vs `L-mloop.occ.tsv`, Vulkan pipeline statistics): 31 of the 34 mesh programs
drop. In the top-37 ranks: adc5c689 231->215, df4b2c77 255->208, 89a62261 221->217, ff2afa5e 207->157, 9b330a4c 176->143, b7a81f5b 193->127, 903776ba 233->202,
cf43bdbf 217->124, 0a2ea81c 255->182, 56a84ca7 255->189, ba8d52f4 174->96. Below rank 37: up to 255->125 (3002311a), 190->71 (38ad582f). Theoretical warps an SM
rise from 8 to 9-32. Unchanged: a657e35d (255), fe660f2d (226). Worse: db875f50 (56->60). No non-mesh program changes (all 161 stages compared).
D3D12 route (Nsight, same harness, arm `ab` with both forms side by side in one trace): sec. B2.

**Equivalence** (`occ_tests.rs` `occ_mesh_equivalence`, harness-4, `data\logs\equiv-mloop-7.log`, through D3D12 on the 5080): each mesh program is drawn off / on / planted.
256 groups, a probe pixel program that writes every mesh output it reads. A test-only tap stores every vertex output value and every primitive's indices each thread writes
into a sentinel-filled buffer, so a written zero counts and an unwritten slot shows. Inputs: the pattern buffer and user data, seeds 0..15 until off writes a value other
than zero. Compared: every tap dword, every target byte, depth, and the pipeline statistics (primitives, clipper in/out, pixels; mesh lanes differ by design).
Printed (harness-6, commit 8123e69, `LARP_OCC_SEEDS=24 LARP_OCC_MAGIC=00CDFFFF`, `data\logs\equiv-mloop-8.log`): `mesh loop equivalence: 34 counted (13 on a seed past 0; 4421647 output dwords other than zero compared), 34 same as off, planted caught in 34, 0 blank (not counted), 0 not run or not looped`
(before: harness-4, equiv-mloop-7.log: 33 counted, c89489af blank)
and `test result: ok`. The planted form (tests only) starts the loop at the second pass, so threads 0-31 never run. It differs from off in every counted program
(the test asserts caught == counted). An earlier planted form (stop a pass early) was caught in only 11 of 21: it is invisible where threads 96+ write nothing, so it was replaced.

**Card time in the harness** (`LARP_OCC_AB=mesh`: each mesh job twice a round, off and on, side by side in one process; a UAV barrier before each call's first timestamp;
2048 groups a call, 1024x1024 targets, the job's own pixel program; `logs\ngfx\ls2\time3\`, `tools\abcmp.py`). Cross-process ABAB (`time2\`) was discarded: programs the
switch does not touch moved by up to +-40 % between processes.

| program (rank) | zeros, 3 runs: off us | on us | delta | pattern, 2 runs: off us | on us | delta |
|---|---|---|---|---|---|---|
| a657e35d (11) | 298.2 | 162.4 | -45.5 % | 647.7 | 463.3 | -28.5 % |
| adc5c689 (13) | 142.2 | 134.9 | -5.1 % | 14525.6 | 14592.4 | +0.5 % |
| df4b2c77 (15) | 119.7 | 107.7 | -10.0 % | 10065.0 | 12765.9 | **+26.8 %** |
| 89a62261 (16) | 159.2 | 142.2 | -10.7 % | 14587.9 | 13299.8 | -8.8 % |
| ff2afa5e (18) | 41.8 | 32.9 | -21.3 % | 30.4 | 24.0 | -21.2 % |
| 9b330a4c (25) | 30.2 | 27.8 | -8.0 % | 19.7 | 18.9 | -3.9 % |
| b7a81f5b (27) | 27.2 | 20.5 | -24.7 % | 51.3 | 38.2 | -25.6 % |
| 903776ba (28) | 135.1 | 125.4 | -7.2 % | 14402.1 | 12888.3 | -10.5 % |
| cf43bdbf (29) | 33.6 | 27.4 | -18.4 % | 80.2 | 60.9 | -24.0 % |
| 0a2ea81c (30) | 72.3 | 59.5 | -17.7 % | 75.4 | 57.9 | -23.2 % |
| fe660f2d (31) | 86.2 | 83.6 | -3.0 % | 7484.0 | 7299.8 | -2.5 % |
| 56a84ca7 (35) | 242.7 | 182.8 | -24.7 % | 251.2 | 193.0 | -23.2 % |
| ba8d52f4 (36) | 35.7 | 30.1 | -15.8 % | 37.9 | 28.9 | -23.8 % |
| cf7742eb (41) | 76.4 | 51.0 | -33.3 % | 78.2 | 51.7 | -33.9 % |
| c89489af (43) | 99.4 | 77.8 | -21.7 % | 109.9 | 91.6 | -16.6 % |
| a6a6702e (44) | 111.3 | 88.6 | -20.5 % | 12911.3 | 8467.5 | -34.4 % |
| 5bd95fde (46) | 71.8 | 53.5 | -25.5 % | 152.0 | 115.8 | -23.8 % |
| 377b1b52 (49) | 13.2 | 11.1 | -16.3 % | 14.1 | 11.2 | -20.8 % |
| **total (19 jobs)** | 1868.9 | 1478.6 | **-20.9 %** | 75597.5 | 70527.0 | **-6.7 %** |

The pattern input drives five programs into calls of 7-15 ms (on the frame they take 0.16-0.4 ms a draw, mesh + pixel): these rows are latency-bound outliers, not the game's work.
GUESS for the game (not measured): mesh draws are 6.88 ms of the frame's card time incl. their pixel programs; 10-20 % of that is 0.7-1.4 ms; df4b2c77's pattern result says
it can also be worse for some program. MAX's launch decides.

### B2. D3D12 driver figures before/after (Nsight GPU Trace, elevated, harness-3)

Arm `ab` (`LARP_OCC_AB=mesh`, zeros; both forms in one trace; `data\regs\X-ab.tsv` via `tools\xcheck.py`). Registers a thread = registers allocated / (warps active x 32), per marker.
"achieved occ" = vtg warps active, % of peak sustained.

| program | D3D12 regs off -> on | achieved occ % off -> on | marker regime us off -> on |
|---|---|---|---|
| a657e35d | 256.1 -> 256.0 | 2.9 -> 2.9 | 2660 -> 1407 |
| adc5c689 | 240.0 -> 200.0 | 8.6 -> 8.7 | 710 -> 656 |
| df4b2c77 | 255.9 -> 200.1 | 8.7 -> 8.6 | 624 -> 516 |
| 89a62261 | 240.0 -> 208.0 | 8.7 -> 8.7 | 832 -> 699 |
| ff2afa5e | 207.3 -> 152.1 | **23.5 -> 33.7** | 171 -> 125 |
| 9b330a4c | 167.7 -> 136.3 | 35.5 -> 35.2 | 109 -> 102 |
| b7a81f5b | 143.6 -> 88.2 | 11.5 -> 11.3 | 190 -> 143 |
| 903776ba | 231.9 -> 168.0 | 8.5 -> 8.7 | 683 -> 617 |
| cf43bdbf | 167.5 -> 88.1 | 8.7 -> 8.5 | 250 -> 204 |
| 0a2ea81c | 231.8 -> 128.0 | 5.9 -> 5.9 | 571 -> 462 |
| fe660f2d | 239.9 -> 200.1 | 7.7 -> 8.5 | 480 -> 424 |
| 56a84ca7 | 256.0 -> 168.0 | 6.0 -> 5.8 | 2007 -> 1557 |
| ba8d52f4 | 151.5 -> 64.1 | 7.4 -> 8.6 | 313 -> 227 |
| cf7742eb | 199.9 -> 168.0 | **24.4 -> 36.1** | 492 -> 308 |
| c89489af | 255.8 -> 128.0 | 5.9 -> 5.8 | 588 -> 444 |
| a6a6702e | 255.9 -> 168.0 | 8.6 -> 8.4 | 562 -> 431 |
| 5bd95fde | 239.7 -> 112.1 | 5.9 -> 5.8 | 563 -> 414 |
| 377b1b52 | 119.5 -> 72.8 | 32.3 -> 30.2 | 65 -> 49 |

The D3D12 driver allocates fewer registers a thread for 18 of 19 mesh programs, in line with the Vulkan route (both drivers are NVIDIA 621.47). Card time falls for all 19 markers.
**Achieved occupancy stays at 6-9 % for most of them**: once registers are cut, something else caps the warps a mesh program gets. GUESS (U_Lim): the per-group mesh-output
allocation (NVIDIA: "the smaller the allocation, the more workgroups can be executed in parallel", Turing mesh-shader blog via Exa). The gain then comes from shorter
per-warp latency with fewer registers (no spills / fewer stalls), not from more warps. Only ff2afa5e and cf7742eb also gain warps. Next lever, not built: the output
allocation (max_vertices / max_primitives / attribute count the translator declares, `lower.rs:2922`-2930), U_Lim until measured.

## C. LARP-SHADER-1 switches, driver registers (Vulkan route, launch form, all 161 ranked stages vs off; `tools\ccmp.py`)

| arm | stages changed | in ranks <= 60 | notable (driver regs, warps/SM) |
|---|---|---|---|
| F16_NATIVE=1 | 19 | 5 fewer, 2 more | 48e74d16 FS 154->128 (12->16), ba8d52f4 MS 174->142 (11->14), b7a81f5b MS 193->168 (10->12), 1cd9bc63 FS 158->128 (12->16), c962201c MS 144->128 |
| F16_NATIVE=2 | 15 | 4 fewer, 0 more | b7a81f5b 193->168, ba8d52f4 174->144, 659fe9ca FS 64->56 (32->36) |
| LEGACY_MUL_PROVE=1 | 3 | 1 fewer, 1 more | 48e74d16 FS 154->128 (12->16); 511b165e CS 241->242, cf7a9d32 CS 237->240 |
| XLATE_LOADS=all | 2 | 1 fewer, 1 more | **5cf00dc3 CS (rank 20) 168->128 (12->16)**; a53a7977 205->206 |
| XLATE_LOADS=wide | 0 | 0 | none |
| XLATE_LOADS=dom | 2 | 1 fewer, 1 more | same as `all` (the effect is `dom`'s) |
| combo (MESH_LOOP + F16=1 + PROVE + LOADS=all) | 46 | 21 fewer, 2 more | mesh as B plus the rows above, e.g. b7a81f5b 193->111, cf43bdbf 217->128 |

**C2, D3D12 route (Nsight GPU Trace arms base3, mloop, f16, f16-2, prove, loads, loads-wide, loads-dom, combo; elevated, harness-3, `logs\ngfx\ls2\<arm>\`,
`data\regs\X-<arm>.tsv`, `tools\c2.sh`): ran, but the derived per-marker registers are NOT usable for these arms.** Positive control that fails: under `mloop` the stub vertex
shaders of the `fs` jobs (which no switch touches) "move" 208 -> 152, and so do compute programs the switch cannot reach (34fb51b8 98 -> 109). In these arms the calls run
back to back without a barrier, so a marker's counters include its neighbours' warps. Markers with real work also disagree between processes. Class: I_Lim of the
cross-process trace method. A barrier-separated trace (the `ab` arm's form) per C switch would fix it; the harness already has the barrier (`LARP_OCC_AB`), but only for
mesh jobs. **Superseded by C3** (barrier-separated D3D12 redo); at the time, C's driver figure was the Vulkan one above (same NVIDIA 621.47 compiler, one compile a program, no neighbours). The only D3D12 per-marker figures
taken as valid are B2's (barrier before every call, both forms in one process, and a657e35d stays at 256 on both routes as predicted).

**C3, D3D12 route redone (supervisor restart 16:2x; the asked method).** Commit **141406d** (test-only, larp.exe unchanged): `LARP_OCC_AB=f16=1|f16=2|prove|loads=wide|loads=dom|loads=all`
translates every job of `occ2.jobs` twice in ONE process, all three switches off (`<label>`) and the one switch on: `<label>~sw` when that changes some stage's DXIL,
`<label>~same` when it changes none (control). A UAV barrier before each call's first timestamp, so a marker's counters are its own call's (C2's flaw).
Harness `occ\occ-harness-5.exe`; script `logs\ngfx\ls2\run-c3.ps1` (elevated, one ngfx GPU Trace per switch value, 16:30-16:48, all exit 0); traces `logs\ngfx\ls2\c3-<arm>\`;
per marker `data\regs\X-c3-<arm>.tsv` (`tools\xcheck.py`); verdicts `data\regs\C3-band.tsv` (`tools\c3band.py`), plain pairs `data\regs\C3-summary.txt` (`tools\c3.py`).
Jobs the switch reaches (DXIL changed) / leaves byte-identical, e.g. prove 46 / 13 (printed by the harness smoke run).

Method checks, both found on these traces and handled, not hidden:
- Stages with < 1 % achieved occupancy (the 3-vertex full-target triangle VS of the `fs` jobs, the stub FS of mesh-only jobs) give nonsense (up to 159,634 "registers") and swing by
  200 between the two forms of one byte-identical job: excluded from every verdict (registers / warps of ~0 warps is not a measurement).
- Even with barriers, a few real stages swing between processes and neighbours (control ~same moves of up to 28 on 7affbd5b FS, 2dc364df CS, 5a51983c CS). A single
  pairwise tolerance would hide or invent effects. Verdict rule: each stage's **off band** = min..max of all its off-form readings over the six processes
  (6-10 readings, byte-identical DXIL); a switched reading counts only outside that band by more than 2 registers. The pairwise view (`C3-summary.txt`) had
  flagged 5a51983c / 7affbd5b / 2dc364df as `prove` drops: the band shows them as noise (they move the same way as controls).
- Positive control of the method: the mesh-stage bands are tight (e.g. b7a81f5b MS 144.0-144.1 over 7 processes), and B2 (same harness, barrier-separated) found the
  mesh-loop register cuts that the Vulkan route predicted.

Result (D3D12 driver, per-thread registers; theoretical warps/SM from them; achieved occupancy % of the regime; only stages outside their band):

| switch | program | stage | off band (n) | on | warps/SM | achieved occ % | verdict |
|---|---|---|---|---|---|---|---|
| F16_NATIVE=1 | r29-cf43bdbf | MS | 168.0-168.1 (7) | 152.0 | 12 -> 13 | 8.5 -> 7.8 | DOWN |
| F16_NATIVE=1 | r30/r37-0a2ea81c | MS | 232.0-232.1 (7) | 224.1 | 8 -> 9 | 5.9 -> 5.9 | DOWN |
| F16_NATIVE=1 | r36-ba8d52f4 | MS | 152.0-152.0 (7) | 136.0 | 13 -> 15 | 7.8 -> 8.6 | DOWN |
| F16_NATIVE=1 | r27-b7a81f5b | MS | 144.0-144.1 (7) | 152.0 | 14 -> 13 | 11.5 -> 11.4 | **UP** |
| F16_NATIVE=2 | r29-cf43bdbf | MS | 168.0-168.1 (7) | 160.1 | 12 -> 12 | 8.5 -> 8.1 | DOWN |
| F16_NATIVE=2 | r31-fe660f2d | MS | 240.0-240.1 (7) | 232.1 | 8 -> 8 | 8.2 -> 8.2 | DOWN |
| F16_NATIVE=2 | r36-ba8d52f4 | MS | 152.0-152.0 (7) | 136.0 | 13 -> 15 | 7.8 -> 8.7 | DOWN |
| F16_NATIVE=2 | r43-59b1ba49 | FS | 96.1-96.7 (10) | 73.1 | 21 -> 25 | 38.3 -> 52.1 | DOWN |
| XLATE_LOADS=dom and =all | r51-2fe07814 | CS | 157.5-164.0 (9) | 136.4 / 136.7 | 12 -> 15 / 14 | 20.1 -> 25.2 | DOWN |
| XLATE_LOADS=dom and =all | r55-be6ce5d8 | CS | 240.0-241.8 (10) | 233.1 | 8 -> 8 | 13.5 -> 13.2 | DOWN |
| XLATE_LOADS=dom and =all | r54-20b78ee1 | CS | 229.7-247.7 (10) | 254.1 | 8 -> 8 | 14.1 -> 13.6 | **UP** (noisy band) |
| LEGACY_MUL_PROVE=1 | none of 49 measured switched stages | | | | | | all within noise |
| XLATE_LOADS=wide | none of 18 | | | | | | all within noise |

Totals (switched stages measured: DOWN / UP / within noise): F16=1 4/1/15, F16=2 4/0/16, PROVE 0/0/49, LOADS=wide 0/0/18, LOADS=dom 2/1/4, LOADS=all 2/1/22.

**Where D3D12 disagrees with the Vulkan route of sec. C (the D3D12 figure is the one that counts):** 48e74d16 FS under F16=1 is 128.4 -> 128.4 on D3D12 (Vulkan 154 -> 128:
the D3D12 compile is already at 128 without the switch); 5cf00dc3 CS under LOADS=dom is 125 -> 120, within its band (Vulkan 168 -> 128: D3D12 is already near 125 off).
The D3D12 driver compiles these programs tighter than the SPIR-V route, so those Vulkan "cuts" do not exist on D3D12. The mesh-stage F16 cuts
(cf43bdbf, 0a2ea81c, ba8d52f4) are D3D12-only findings. Achieved occupancy follows registers only where the warps/SM step changes (ba8d52f4, 59b1ba49, 2fe07814).

## D. Exe and launch arms for MAX

`cargo build --release` of 2cd49c8 through `tools\lock` (`data\logs\release.log`: granted 15:59:53, Finished 1m 20s, exit 0).
`W\builds\larp-shader-2\bin\` holds larp.exe, larp.pdb, `SHA256SUMS.txt`, plus the runtime DLLs, D3D12\, shader-replace\ and shader-replace-omm\ copied from larp-shader-1\bin.

| file | sha256 |
|---|---|
| larp.exe (18,546,688 B) | 75f0684bf15148bae3b19c40be100bf46b08aa2a64630cf73c654cc39cb1f146 |
| larp.pdb | 14ca97ef24eb2d13aae8d23e2dce5636b5c6bca03cc2c137e4c716eee2d70287 |

Arms (each with `LARP_CARD_TIMES=1 LARP_CARD_TIMES_ALL=1`; switches are read at launch, so one launch an arm; first arm all off; 30-frame sheet per arm that changes the picture):
1. off (no switch);
2. `LARP_MESH_LOOP=1` (the B result);
3. `LARP_MESH_LOOP=1 LARP_XLATE_LOADS=dom LARP_F16_NATIVE=1` (C3 on D3D12: F16=1 cuts cf43bdbf / 0a2ea81c / ba8d52f4 MS and raises b7a81f5b MS 144 -> 152; LOADS=dom cuts 2fe07814 / be6ce5d8 CS and raises 20b78ee1 CS; measured without the mesh loop: the combination on the mesh stages is U_Lim until the game run's card times);
4. optional, `+ LARP_LEGACY_MUL_PROVE=1` (C3: no D3D12 register change on any of 49 measured stages).
Per the 14:26 decision, these go in one batched session with OMM-4. Answer lines: `LARP_CARD_TIMES_ALL` rows for the mesh draws (ranks 11-49 above), the total translated-program
card ms, and frame time. Translation cache: each arm has its own key (switches are in `SWITCHES`); the first frames of an arm recompile.

## Tests (as printed)

- `cargo test -p larp-shader --lib -- mesh_loop every_switch_is_in_the_cache_key xcost::` through the lock (unit-2.log, 15:59): `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 90 filtered out`
  (`mesh_loop_off_is_byte_identical_and_on_loops_four_waves`, `mesh_loop_leaves_a_group_with_a_barrier_over_shared_memory`, `every_switch_is_in_the_cache_key`, `unset_and_zero_are_off`).
- Device: `occ_mesh_equivalence` (harness-6, LARP_OCC_SEEDS=24, LARP_OCC_MAGIC=00CDFFFF): `34 counted (13 on a seed past 0; 4421647 output dwords other than zero compared), 34 same as off, planted caught in 34, 0 blank (not counted), 0 not run or not looped`, `test result: ok. 1 passed; 0 failed` (equiv-mloop-8.log).
- Unit tests after 8123e69 (harness-6, unit-3.log): `test result: ok. 4 passed; 0 failed`.
- Not run: the crate's full suite (a `--kind suite` is the conductor's per train).

## Contract (GX)

GX is SILENT on mesh group size, wave width and registers (grep of docs\contracts\GX.md; MI-1 covers only dispatch Y/Z). Kit (graphify-kit -> ms-scarlett.md "Mesh Shader
exports"): the console maps export slot = group thread index and may grow the group to the largest output array. The loop keeps each output written by the thread whose
flat index is its slot. Title-visible behaviour: the same outputs per thread (equivalence above). What changes: which threads share a host warp at once (pass order), which only
matters for cross-thread reads, and those are refused (LDS, barriers). Wave ops inside a pass see the same 32 threads as before (a host wave of consecutive flat indices).

## Sources and what each answered

- graphify-larp: mesh group size -> `emit/shader.rs` Mesh L250 / Shader L297, `emit/mod.rs` emit L511; scalar / wave64 -> by_hash.rs Lowering, structure.rs Uniform L50,
  buffer_tests wave64 join tests (A3 anchors). Lines were then checked in the worktree.
- graphify-notes: SHADER-XLATE-1/-2, LARP-XLATE-COST-1 (wave64 census, mesh programs all wave64 NGG); none had driver registers.
- graphify-kit: ms-scarlett.md "Mesh Shader exports" (group grown to the largest output array; slot = thread index). GX: SILENT.
- Exa: NVIDIA meshlet sample `drawmeshlet_nv_basic.mesh.glsl` (WORKGROUP_SIZE 32 with loops over the meshlet), NVIDIA mesh-shader blogs, forum "Mesh Shader threads beyond
  wave thread count". The one-warp mapping itself is MEASURED here (register scaling with group size), not taken from a source.
- gh larpcity/larp (read-only): #2975 (SM active 57 %, warps 12 % on the 5080), PR #773 (closed prior art, sec. B).
