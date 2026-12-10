# LARP-SHADER-1: cutting the cost of Larp's shader translation on the RTX 5080

Task brief: the conductor's message of 12-09, under the user's 11:07 decision ("remove the compatibility layer",
"work autonomously"). No game was launched by this task.
Worktree `W\larp-shader`, branch `perf/larp-shader` from `d541b16`: commits `5c15623` (the three switches) and `b337370`
(device tests, the equivalence harness, the 915ed81e replacement source). Labels: MEASURED / CODE / EXA / READ / GUESS;
limits H_Lim / I_Lim / U_Lim.

## 0. First lines (what falls short of a win, with its class)

1. **The native replacement of 915ed81e works and is equivalent, but it is SLOWER: 0.93x the translation's card time**
   (MEASURED: 241.6 vs 225.5 us a dispatch of 4096 groups, median of 5 x 64, best of 8 forms). Cause (MEASURED op counts,
   reasoning on them): the translation's DXIL carries neither precise nor fast-math marks, so the NVIDIA driver may fuse
   its multiply-adds. dxc emits only two forms. With `-Gis` every operation is precise (983 marks), so nothing is fused
   and more instructions run. Without it dxc marks everything fast-math and reassociates, and about 500 texels in 9 views
   differ. Every hand-written form is between 0.88x and 0.93x: guards dropped, reads joined back to the translation's
   317, uniform values hoisted to registers or group-shared memory. **I_Lim**: two routes would remove that handicap,
   and neither was built here:
   - a DXIL-level route that gives the replacement the translation's arithmetic freedom (no precise, no fast marks);
   - a replacement written inside the translator.
2. **Item C's PIX counter part is PENDING (U_Lim: user setting).** The capture exists, but pixtool needs Windows
   Developer Mode to export its per-event times and counters. The ranking below uses `cardtimes-all-1108.tsv`
   (MEASURED per program), as the conductor directed at 12:25.
3. **R4 and R5 were not built.** Their exclusion was APPROVED by the assigner (MAX 11:5x, on the board).
4. **No card-ms gain of R1/R2/R3 has been measured in the game** (U_Lim until MAX's launch). This task never launches.
   Sec. 4 shows what each switch changes, weighted by measured card ms.

## 1. Scope table

| part | state | evidence | class of what is open |
|---|---|---|---|
| A. R1 `LARP_F16_NATIVE` (0/1/2) | DONE | 5c15623; tests pass (sec. 3), incl. every f32 on the 5080 | in-game card ms U_Lim (MAX's launch) |
| A. R3 `LARP_LEGACY_MUL_PROVE` (0/1) | DONE | 5c15623; proof sweep + planted wrong rules caught; device equality | in-game card ms U_Lim |
| A. R2 `LARP_XLATE_LOADS` (0/wide/dom/all; PR 3145) | DONE | 5c15623 + b337370; module-level positive control (wide joins three reads, not across a store), device equality | the wrap test blocks wide on shifted reads (I_Lim, sec. 2) |
| A. `LARP_SHADER_OPT`: what it does, should it be on | DONE | sec. 5: all passes on by default; keep on | its card ms U_Lim (MAX's `=0` arm) |
| A. R4 / R5 | EXCLUDED, approved | MAX 11:5x | |
| B. replacement procedure | DONE | `W\builds\larp-shader-1\shader-replace\PROCEDURE.md` | |
| B. native replacement of 915ed81e | DONE (works, equivalent; slower) | `...\shader-replace\install\` (+ `heap-2097152\`); Larp's loader takes it ("shader replaced", pipeline created) | speed I_Lim (sec. 0.1) |
| B. equivalence test on the card | DONE | `emit/equiv_tests.rs`; 8 forms pass on the 5080; planted wrong one caught | |
| B. timing on the card | DONE | sec. 6 | |
| C. re-rank | DONE on cardtimes; PIX counters PENDING | sec. 4 | U_Lim (Developer Mode, user) |
| D. tests through the lock | DONE | sec. 3 | |
| D. release exe + pdb + sha256 | DONE | sec. 7 | |

## 2. The switches

| name | values | default | live or launch | what it does | cache key |
|---|---|---|---|---|---|
| `LARP_F16_NATIVE` | 0 / 1 / 2 | 0 (bit-exact narrowing, unchanged) | launch | 1: f32->f16 narrowing through the native half adder and an exact truncate (#3299's form), with the bit path's NaN kept; 2: the bit form shortened (the add form). Both are bit-equal to the bit path on the 5080 for every f32 (sec. 3). WARP rounds one last place differently on its own (counted). | in SWITCHES |
| `LARP_LEGACY_MUL_PROVE` | 0 / 1 | 0 | launch | drops the legacy-multiply zero guard where an operand is proved finite and nonzero (the rule `emit/bitcode/legacy.rs`); the guard stays everywhere else | in SWITCHES |
| `LARP_XLATE_LOADS` | 0 / wide / dom / all | 0 | launch | PR 3145's two load passes added to the clean-up set as bits WIDE 128 / DOM_LOADS 256: wide joins adjacent raw reads into one; dom reuses a dominating read of the same address with no store between | in SWITCHES |

Default off gives byte-identical DXIL (tests `*_off_is_byte_identical`). On the cache key:
- every switch is hashed into SWITCHES (test `every_switch_is_in_the_cache_key`);
- `sources()` hashes the crate's files, test files included, so this branch makes **one cold shader cache** on first
  launch, whatever the switches.

R2 wide on translator output:
- CBV views are already read in 16-byte rows;
- raw reads of a shifted view carry a wrap select `(s+k<s)?k:s+k`, which becomes `umin`, so wide cannot join them
  (I_Lim: it needs the no-wrap fact);
- it still changes 7,114 of 19,095 programs in the book (sec. 4).

## 3. Tests (all through `tools\lock`)

- `cargo test -p larp-shader --lib -- xcost legacy wide_joins equiv` (equiv8.log, 13:1x): **22 passed, 0 failed,
  3 ignored**. Every equivalence run repeats it at its start, with the same result. Must-fail cases:
  - `planted_wrong_rules_are_caught`;
  - `planted_wrong_rules_are_caught_by_the_sweep`;
  - the store cases of `dom_reuses_a_dominating_read_and_not_across_a_store`;
  - the store case of `wide_joins_three_adjacent_reads_and_not_across_a_store`;
  - `f16_off_is_byte_identical_and_on_differs`.
- `f16_forms_on_the_hardware_for_every_f32` (ignored, every f32 on the 5080): **passed**, 1 of 1 in 186 s (`test-allf32.log`, 13:17). Every one of the 2^32 inputs gives,
  under both native forms, the bit path's half.
- `equiv_replacement_writes_what_the_translation_writes` (ignored, the 915ed81e forms; sec. 6): 8 of 8 pass; the planted
  must-fail is caught every time.

Logs: `W\builds\larp-shader-1\test*.log`, `equiv*.log`.

## 4. Where the card time is, and what each switch touches (item C)

Source: MAX's full per-kind ranking, run 11:08 (`W\builds\larp-120-2\cardtimes-all-1108.tsv`, 1,929 kinds). The rows are
summed per MAX's 11:5x correction: 'between lists' is the total gap and is not part of the queue sum; its other rows are
its parts.

| part of the graphics queue | ms a frame | share of 26.7 |
|---|---:|---:|
| inside translated or replaced title programs (1,903 kinds) | 20.08 | 75% |
| of which compute programs | 10.95 | 41% |
| of which draws | 9.12 | 34% |
| Larp's own passes (DLSS 2.46, RT structure builds 0.49, depth twins 0.23, ...) | 3.63 | 14% |
| list start, before the first draw or dispatch | 0.42 | 2% |
| between lists, the total gap | 2.64 | 10% |
| of which the timer's own timestamp read-backs (instrument) | 1.08 | |
| of which really idle (the other parts, which may overlap) | ~1.5 | |

So about 24 ms of the frame's card time is program work; the gaps are secondary.

Each switch was translated over the whole shader book: 19,104 programs, which hold 1,902 of the 1,903 ranked programs
(20.03 ms). The programs whose DXIL changed are weighted by their measured card ms (tools `rank.py` and `tally.py`, beside
the replacement):

| arm | book programs changed | ranked programs changed | their card ms (of 20.08) | top 30 changed | DXIL bytes of those |
|---|---:|---:|---:|---:|---:|
| `LARP_F16_NATIVE=1` | 5,950 | 792 | 6.23 | 11 | -1,516,096 |
| `LARP_F16_NATIVE=2` | 5,950 | 792 | 6.23 | 11 | -918,248 |
| `LARP_LEGACY_MUL_PROVE=1` | 9,263 | 1,291 | 14.04 | 28 | -487,724 |
| `LARP_XLATE_LOADS=wide` | 7,114 | 504 | 6.81 | 15 | -138,420 |
| `LARP_XLATE_LOADS=dom` | 816 | 209 | 2.35 | 3 | -117,532 |
| `LARP_XLATE_LOADS=all` | 7,871 | 705 | 9.07 | 18 | -255,952 |

Tables and per-program sizes and hashes: `W\builds\larp-shader-1\rank\` (`rank.txt`, `<arm>.sizes.txt`, `arms.log`).
ank\` (`rank.txt`, `<arm>.sizes.txt`, `arms.log`).

Cost lines (whole book): 81,360 f16 narrowings; 4,668,587 legacy-multiply guards seen, of which 174,025 are left out with
PROVE=1.

Re-ranked for the next work (reach MEASURED, gain GUESS):
- **R3** reaches the most: 14 ms of programs, 28 of the top 30, including 915ed81e and every top-10 draw pair. But it
  removes only 3.7% of its guards.
- **R1** reaches 6.2 ms with the biggest code cut: the face-rig class of #3299, with 6d7fe774 the top program.
- **R2** (`all`) reaches 9.1 ms, mostly through wide (the mesh/pixel pairs ranked 11-18); dom alone reaches 2.4 ms.

The MEASURED gain per program needs MAX's launch (LARP_CARD_TIMES_ALL, ABAB phases, first phase off).
The top non-replaced compute program for B is 915ed81e (0.600 ms); 6d7fe774 (0.632 ms) is already replaced in the OMM
folder.

The profiler capture the harness named, `logs\prof\20261208-121013-mangrove-series-x-play.stacks.txt`, is of the other
emulator (VIctory) and holds CPU stacks. It does not apply to Larp's card time and was not used.

## 5. LARP_SHADER_OPT: what it does and whether it should be on

CODE (graphify-larp: `emit/bitcode/opt.rs` DEAD L52, FOLD L54, LOADS L60, `optimise()` L459; `emit/mod.rs` `shader_opt()`):
`LARP_SHADER_OPT` picks which clean-up passes run on the translated module before it is written as DXIL.
- Unset = every pass (ALL: DEAD 1, FOLD 2, REUSE 4, FACTS 8, LOADS 16, FIRST 32, FIXED 64).
- `0` = none.
- A number = those bits (masked with ALL).

The code says each pass is exact (it keeps the program's results). The switch exists to tell a translator fault from a
clean-up fault and to measure the clean-up's worth. It is part of the shader cache key (SWITCHES).

MEASURED offline (no game; `larp.exe translate` on the cached containers, LARP_SHADER_REPLACE=0, dxc -dumpbin):

| program | pass set | instructions | raw loads | heap handles | DXIL bytes |
|---|---|---:|---:|---:|---:|
| 915ed81ea580a276 | none (`=0`) | 17,302 | 612 | 211 | 123,476 |
| 915ed81ea580a276 | all (default) | 9,144 | 316 | 92 | 75,672 |
| 8bbcbda6008eaa37 | none / all | 15,355 / 8,040 | 517 / 273 | 194 / 86 | 108,804 / 66,804 |
| 7c1419b5888b6d38 | none / all | 12,051 / 6,208 | 443 / 214 | 170 / 80 | 87,152 / 52,436 |

ANSWER: it is ON by default (every pass) and should stay on. It about halves the instructions, loads and handles of the
hottest programs, and its passes are exact by design. Turning it off is a fault-finding tool, not a speed setting.
- Its card-ms worth is not measured (U_Lim until MAX's `LARP_SHADER_OPT=0` arm, which needs its own pipeline cache).
- R2 adds bits WIDE 128 and DOM_LOADS 256 to the same pass set, only when `LARP_XLATE_LOADS` is set.

## 6. 915ed81e: the native replacement (item B)

Program: `scattering_transmittance_system:CS_Gather_Classified_3` (volumetric scattering gather), compute 32x1x1, wave 32,
0.600 ms a frame (rank 2 of the programs). Procedure: `W\builds\larp-shader-1\shader-replace\PROCEDURE.md`.

How it was made:
1. The translation, as a launch makes it (heap null slot and title limit set; `larp translate` sets neither).
2. dxil-spirv, then SPIRV-Cross to HLSL.
3. Bindings restored (`restore.py`).
4. Forms:
   - `lean.py`: the 2^31 address clamp and the 32-bit wrap select dropped, exact for every valid view;
   - `join.py`: 111 split 1-dword reads joined into 39, back to the translation's 317 raw reads;
   - `hoist.py`: dispatch-uniform values into registers or group-shared memory.
5. dxc with the build's flags plus `-Gis`.

Equivalence (MEASURED on the 5080, `equiv8.log`):
- Setup: one device, the translation's root signature, 4096 groups, synthetic views. Each group gets a unique tile, and
  tiles sit two apart, so no reduced-resolution cell is shared.
- 10 written views (1,441,792 bytes); the translation writes 27,046 texels.
- Four runs of the translation agree byte for byte (0 racing texels).
- Every form equals the translation in every byte except **19 texels of one view (+480), within 2 last places** (the
  driver's multiply-add fusing, sec. 0.1). The test allows 4 (`LARP_EQUIV_ULP`, counted and printed).
- The planted wrong replacement (one constant) differs in 512 texels: caught.

| form | instructions | raw loads | card us / 4096 groups (median of 5 x 64) | vs translation |
|---|---:|---:|---:|---:|
| translation (runtime form) | 9,212 | 317 | 221.2-229.6 | 1.00x |
| restored | 10,147 | 389 | 261.0 | 0.88x |
| lean | 9,461 | 389 | 241.6 | 0.92x |
| **joined (delivered)** | **9,317** | **317** | **241.6** | **0.93x** |
| lean + uniform slots | 9,520 | 406 | 242.3 | 0.91x |
| hoisted to registers | - | 390 | 253.1 | 0.91x |
| hoisted to group-shared | - | - | 255.3 | 0.89x |
| slots in registers | 10,160 | 406 | 249.4 | 0.91x |
| slots in group-shared | - | - | 245.9 | 0.90x |
| without `-Gis` (restored/lean/joined/hoisted) | 9,326-10,156 | 317-390 | (not timed) | FAIL: ~500 texels in 9 views differ |

Delivered, under `W\builds\larp-shader-1\shader-replace\`:

| file | sha256 |
|---|---|
| `install\915ed81ea580a276.compute.dxil` | `46890ae3b57a9b4a9c78a2e139b7b33f323e288bd19cbe0ac8bc8de1c415b421` |
| `install\heap-2097152\915ed81ea580a276.compute.dxil` | `ffb71e35acaed4d0860311b2e4007eefce4b2a1f9eb348dab556c704aa77bf4a` |

Also there:
- the source `915ed81ea580a276.compute.hlsl` (also in `shaders/replace-opt/` on the branch, which no build compiles);
- the planted copy in `planted\`;
- the views list;
- every intermediate in `work\`.

Checked offline with this branch's exe: `LARP_SHADER_REPLACE=...\install larp translate <container> --pipelines` gives
"shader replaced", pipeline created, 0 refused.

It is default off: nothing loads it unless a launch names the folder. **It is not recommended for a launch as a speed
change** (0.93x). It is the working template for the procedure and the base for the I_Lim route in sec. 0.1.

## 7. The exe (item D)

`cargo build --release` of `b337370` through `tools\lock` (`release2.log`, exit 0, 13:15). It is in
`W\builds\larp-shader-1\bin\`:

| file | sha256 |
|---|---|
| `larp.exe` (18,509,824 B) | `c0ab943dea19e9e992d4725e091a62ef03c10f7897c98e1bcd78a93effe15cf1` |
| `larp.pdb` | `9074889619304d3c687d11d042311706d10b1b334dfcf6234325b90c65d74bab` |

The sums are also in `bin\SHA256SUMS.txt`.

Beside the exe:
- `shader-replace\` and `shader-replace-omm\`: this build's compiled tree, byte-identical to `W\larp-120\target\shader-replace`
  (the same base, d541b16). The folder in `builds\larp-120-2\bin\` differs: it was copied at 11:14 from another source
  and holds 0aa7934094794dbf, which has no source at d541b16.
- `D3D12\` and the runtime DLLs, copied from `builds\larp-120-2\bin\`.

The 915ed81e replacement is NOT in `bin\shader-replace\`; it is loaded only by naming
`...\shader-replace\install` (it is slower, sec. 6).

Launch arms for MAX:
- first phase all off;
- then `LARP_LEGACY_MUL_PROVE=1`, `LARP_F16_NATIVE=1`, `LARP_XLATE_LOADS=all`, each with `LARP_CARD_TIMES=1` and
  `LARP_CARD_TIMES_ALL=1`, plus the 30-frame picture sheet.

All are launch switches, and each set of values is its own pipeline-cache key.

## 8. Sources and what each answered

- **graphify-larp**:
  - where `LARP_SHADER_OPT` lives and what its bits are (sec. 5);
  - the shader-replace loader (`crates/larp-gpu/src/shader_replace.rs`: file naming, `.views`, `heap-2097152`);
  - the translator's load and clamp passes that R2 hooks into (`emit/bitcode/opt.rs`).
- **graphify-notes**:
  - LARP-XLATE-COST-1: translation overhead GUESS 0.5-1.3 ms in total, no single big lever;
  - LARP-120-1: the card census;
  - SHADER-XLATE-1/2: the VIctory-side counterpart of R1/R3.
- **graphify-kit** (kit 10.0.26100.9661): GX holds no rule on a program's arithmetic rounding, f16 conversion or wave
  width; the kit's shader-compiler pages describe only wave32/wave64 modes and intrinsics. So R1, R2, R3 and the
  replacement are **GX SILENT**. The title-visible bits are kept where proved: R1 bit-equal on the 5080, R3 by its proof,
  R2 by device equality. The replacement differs only in last places that the translation itself leaves to the driver.
- **Exa** (untrusted web):
  - NVIDIA's guide for compute capability 12.0 (the 5080): 48 warps per SM, 64K registers per SM, at most 255 per
    thread, so occupancy falls as registers per thread rise;
  - DXC's DXIL docs: f16 conversion ops, precise and fast-math marks.
- **gh larpcity/larp**:
  - #3299: the bit-exact f16 narrowing makes a face-rig class of programs ~4x slower, and the native-half form is exact
    except for NaN (R1);
  - #2975: Nsight on a 5080 shows SM active 57%, warp occupancy 12% (why is U_Lim);
  - PR 3145: wide and dominated loads (R2).
- **Not used**: `logs\prof\20261208-121013-mangrove-series-x-play.stacks.txt` (VIctory CPU stacks; does not apply).
