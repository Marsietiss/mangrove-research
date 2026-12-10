# LARP-SGPR-UNIFORM-1: console scalars re-asserted uniform (LARP_SGPR_UNIFORM), kill test

Opus 5.5. The first worker (acct 3, 22:34-00:44) wrote the code but never compiled it: the lock's memory floor held it. Resumed on acct 7 (02:44-08:0x).
Worktree `W\larp-sgpr-uniform`, branch `perf/larp-sgpr-uniform` from 53253e4 (the user's play build), head **7360c75**. Not pushed.

**VERDICT: LIVE on the figure that counts, with mixed signs.**
- On D3D12 (Nsight, 6 readings), one hot program gains a warp step: **5a51983c CS, 158 -> 131 registers, 12 -> 15 warps/SM**. One hot program loses one: 6d7fe774 CS, 128 -> 131, 16 -> 15. Five hot mesh stages take 8-16 more registers with no step change.
- On the Vulkan route, no hot program gains a step and three lose one.
- So the net card effect cannot be read offline. Next is MAX's one launch with CARD_TIMES rows for the 12 hot programs (`LARP_SGPR_UNIFORM=1` against unset, in one launch).
- Exactness: device equivalence on the 5080 passes, and off is byte-identical over the whole book.

## 1. What it does
- Switch `LARP_SGPR_UNIFORM` (shader switch, launch-time).
  - `1` = on. Unset or `0` = the old translation, byte-identical (sec. 5).
  - It enters the shader-cache key and the warm manifest **only when set** (`larp_shader::SWITCHES_KEYED_WHEN_SET`, `switch_keyed`; test `sgpr_uniform_is_keyed_only_when_set`). Unset, the key is that of a build without it, so every cached translation is kept.
- When on, each SGPR value that an SALU or SMEM instruction writes becomes `WaveReadLaneFirst` of itself at its definition (`Lower::sgpr_after`, `crates/larp-shader/src/emit/lower.rs`). This lets the NVIDIA compiler hold it once per warp (a uniform register) instead of once per lane.
- Left out, each counted by reason (`xcost::SGPR_REASONS`). At end of load the log prints one census line: `LARP_SGPR_UNIFORM: candidates N, made uniform .., <reason> .., unaccounted U` (`crates/larp-gpu/src/pipeline/make.rs`; game path only, and the first launch shows it). The reasons:
  - lane masks and EXEC;
  - M0;
  - values that leave a per-lane region: written where only some lanes run, read where the others run too (`sgpr_left`, as `scalar_escapes`);
  - values derived from a per-lane value: a phi joined from a region's edge, waterfall first-lane reads, a host wave's own bits, a mask, EXEC or a per-lane SCC;
  - instructions that read hardware or lane state (`s_getreg`, `s_memtime`, `s_bcnt1`, `s_ff1`, saveexec/wrexec, `s_sendmsg`);
  - constants and non-i32 values (NVIDIA's uniform datapath is integer-only);
  - values lowered off the plain path: a skipped span, a synthetic site, a whole-wave section;
  - pixel programs.
- Only instruction writes are wrapped, never phis, so a joined value whose lanes may disagree is never asserted uniform.

**Kit rule kept** (graphify-kit: xbox-one-gpu-overview "[REDACTED: kit quote]"; gc-graphics-xfest-2019 "[REDACTED: kit quote]"; dxc-xbox-intrinsics "Scalar ALU"): an SGPR holds one value for the whole wave.
- Asserting that value uniform is the console's own meaning wherever the translation computes it alike in every lane of the host wave. The exclusions are exactly the places where it does not.
- On a host wave of 32 lanes, every lane belongs to one console wave, so the first lane's value is that wave's value.
- Inside a per-lane region, the lanes that run it all compute the same scalar from uniform inputs, so the first active lane's value is exact there too (unit test, sec. 4).

**Approved exclusion (MAX 02:4x, WORKBOARD):** pixel programs are left out entirely and counted as "pixel program".
- Reason: wave operations treat helper lanes as inactive, so what `WaveReadLaneFirst` returns where helper lanes are involved is not specified clearly enough to rely on (U_Lim; Exa: microsoft/hlsl-specs #280).
- None of the 12 hot programs is a pixel program.

## 2. Sources
- **graphify-larp** (rc2 snapshot; lines checked again in the worktree): `sgpr()`, `Uniform` (structure.rs), `scalar_escapes`, `lane_uniform` and `scalar_made` in lower.rs, and the per-lane-skip / wave64 join tests in buffer_tests.rs.
- **graphify-notes**:
  - LARP-SHADER-2: the hot programs; the two register routes; the C3 noise-band rule; that the D3D12 figure counts.
  - LARP-DECONSOLE-1 R1: 26-39 % of the values live at the peak are uniform.
  - LARP-RC3-STACK-1 sec. 5: how the occ, book and equivalence tests ran.
- **graphify-kit**: the SGPR rule above.
- **Exa**: the first worker's answers are reused. NVIDIA's uniform datapath is integer-only, with 64 uniform registers per warp, which is why only i32 values are wrapped. The helper-lane point is hlsl-specs #280. No new Exa search this session.
- The VIctory profiler capture the harness lists does not apply: it is VIctory's, not Larp's.

## 3. Commits and exe
- 1ac8fc2 `perf(shader): LARP_SGPR_UNIFORM=1 ...`: the implementation, the census, the tests, and the key entered only when set.
- 231f65a `test(shader): sgpr uniform tests ...`:
  - counts per thread under test, because tests running side by side had polluted each other's deltas;
  - an escaping scalar read after the join (the first test's skip is legitimately taken wave-wide);
  - the tap stores one component (the DXIL validator's rule).
- 7360c75 `test(shader): occ_sgpr_equivalence ...`: the wave-order check, a stronger planted form, jobs where the planted form cannot be caught are not counted, and a per-site report. All test-only code.
- Release exe at 7360c75 in `W\builds\larp-sgpr-uniform\bin\`:
  - `larp.exe` sha256 `74bd77bda8e3290ed7db3df6ba438f277db6d9669db5cc079bee8ac58825aa39`;
  - `larp.pdb` sha256 `cf245f941249de6be6304b7460d96bce3b0b0799f99babcd73ef5b8254089823`;
  - both in `SHA256SUMS.txt`.

## 4. Tests (through tools\lock; logs in `W\builds\larp-sgpr-uniform\logs\`)
- `cargo test --release -p larp-shader --lib` at 7360c75 (unit8.txt): `test result: FAILED. 133 passed; 1 failed; 11 ignored`. The one failure is the known base failure `ray_valid_clamps_negative_tmin_and_rejects_nan_or_negative_tmax_on_gpu` (LARP-RC3-STACK-1 sec. 5 has it on the base).
- The sgpr unit tests (unit5.txt, `--nocapture`), `test result: ok. 4 passed`:
  - `sgpr uniform: made uniform 1 (left: [0, 0, 0, 0, 0, 1, 4, 0, 0, 0]); DXIL bytes off 2484, on 2556`: unset and `0` give the same bytes, and on changes the program and validates.
  - `sgpr uniform, per-lane skip: by reason [1, 1, 0, 0, 1, 0, 1, 4, 0, 0, 0], branches taken wave-wide 0`: this is the must-fail case of the exclusions. A scalar computed after a per-lane region's join from a scalar written inside it is left out ("derives from a per-lane value"). The one value made uniform is the sum inside the region, which is exact.
  - `sgpr_uniform_planted_form_marks_vgprs_uniform ... ok` and `sgpr_uniform_is_keyed_only_when_set ... ok`.
- **Device equivalence `occ_sgpr_equivalence`** on the 5080: occ2.jobs cs+ms, `LARP_OCC_SEEDS=24 LARP_OCC_MAGIC=00CDFFFF`, at 7360c75 (equiv4.txt). Each job runs off, off again (a race control), on, and planted. Compared, every thread's: each SGPR site's value, the first 64 VGPR writes, the mesh outputs, and the root UAV. It printed:
  `sgpr uniform equivalence: 35 counted (0 on a seed past 0; 36840 definitions made uniform; 182035148 dwords compared, 644512 racing left out), 35 same as off (3 of them up to the order of the waves' records), planted caught in 35, 1 where the planted form is not caught (not counted), 0 blank (not counted), 0 with nothing made uniform, 0 not run` then `test result: ok. 1 passed`.
  - **The must-fail form:** the planted wrong form marks lane-varying VGPR values uniform (the first 128 i32 writes). It is caught in all 35 counted jobs.
  - **r48-87bf9e3f is not counted.** Even planted, nothing differs there, so the comparison cannot fail on that job, and its "same" proves nothing.
  - **The first full run** (equiv.txt, at 231f65a) failed on 3 jobs, r40-eae3498e, r54-20b78ee1 and r55-be6ce5d8: the on form's SGPR tap differed from off, while outputs and UAV were the same. Diagnosed (equiv-diag*.txt, `dis\eae-off.ll`):
    - **r40:** eae3498e hands each wave its slot itself. Lane 0 does an LDS `atomicrmw add 32` (line 85 of the off translation) and the result is read back with readfirstlane.
    - So which wave gets which slot depends on scheduling. The off-again control happened to repeat the same order, while the on code (with different timing) got another. Every differing record was off + 0x20 in all 32 lanes: the next slot.
    - The check now compares the tap as the multiset of the waves' records when only the tap differs. Outputs and UAV are still compared exactly.
    - **r54 and r55** did not differ at all with one dword per site (`LARP_OCC_TAP_DWORDS=8192`, 2 groups). At 64 groups their records also differ only in wave order.

## 5. Off = byte-identical, whole book
Script `builds\larp-sgpr-uniform\book-identity.sh`, output `ident.log`; `larp translate` of known-shaders.copy.bin with LARP_SHADER_REPLACE=0, at 231f65a. Translation code is identical at 7360c75: the later changes are test-only.
```
book identity base vs unset: base 19095 programs, unset 19095, only base 0, only unset 0, compared 19095, differ 0
book identity base vs off0: base 19095 programs, off0 19095, only base 0, only off0 0, compared 19095, differ 0
book identity base vs on: base 19095 programs, on 19095, only base 0, only on 0, compared 19095, differ 10322
```
- Base is the 53253e4 play exe (`builds\larp-cache-key2\bin\larp.exe`, sha 7fac6c27...).
- With `=1`, 10322 of 19095 programs change, and the list of programs that do not translate is identical (the summary blocks are the same).
- **Cost:** translating the whole book took 786 s on against 294-306 s off (4 jobs). This is paid only on cache misses, and the key enters only when set.

## 6. Kill test: registers and warps/SM, off vs on, per hot program
Theoretical warps/SM: 64K registers, granule 256, at most 48.

**D3D12 route, the figure that counts** (LARP-SHADER-2 C3 method):
- Nsight GPU Trace of the occ harness with `LARP_OCC_AB=sgpr`: off and on side by side, a barrier before each call.
- 6 processes (`kill-d3d.ps1`, elevated); per marker via `xcheck.py`; band rule `d3dband.py` (on mean outside the off band [min,max] by more than 2).
- Table `kill-d3d6.txt`:

| hot program | stage | D3D12 regs off band (6) | on mean (6) | warps/SM off | on | verdict |
|---|---|---|---|---|---|---|
| a657e35d | MS | 256.1-256.1 | 256.0 | 7 | 8 | within noise (the step is rounding at 256.0/256.1, not real) |
| adc5c689 | MS | 240.0-240.1 | 248.1 | 8 | 8 | UP |
| df4b2c77 | MS | 256.0-256.1 | 256.1 | 7 | 7 | within noise |
| 89a62261 | MS | 240.0-240.1 | 248.1 | 8 | 8 | UP |
| ff2afa5e | MS | 208.0-208.0 | 208.0 | 9 | 9 | within noise |
| 5cf00dc3 | CS | 121.1-123.1 | 122.0 | 16 | 16 | within noise |
| 9b330a4c | MS | 168.1-168.2 | 176.0 | 11 | 11 | UP |
| 903776ba | MS | 232.1-232.1 | 232.0 | 8 | 8 | within noise |
| 0a2ea81c (r30) | MS | 232.1-232.1 | 248.0 | 8 | 8 | UP |
| **5a51983c** | CS | 157.8-158.7 | **130.6** | 12 | **15** | **DOWN, warp step gained** |
| 0a2ea81c (r37) | MS | 232.1-232.1 | 248.0 | 8 | 8 | UP |
| 6d7fe774 | CS | 128.0-128.0 | 131.1 | 16 | 15 | UP, warp step lost |
| 915ed81e | CS | 167.5-167.8 | 168.0 | 12 | 12 | within noise |

- All stages: `{'within noise': 24, 'no band': 20, 'UP': 9, 'DOWN': 9}`. "No band" = the pixel-only fs jobs, which the switch leaves byte-identical.
- Non-hot steps gained: 2dc364df CS (21->23), f0c91b4d CS (21->25), eae3498e CS (28->32), 0a5ecfee CS (12->13), 2fe07814 CS (12->13).
- Non-hot steps lost: 34fb51b8 CS (25->21), b7a81f5b MS (13->12).
- r17's FS reads DOWN although its pixel program is unchanged: per-marker figures mix the stages of one draw (LARP-SHADER-2 sec. 1). Read single readings with that in mind.

**Vulkan route** (DXIL -> dxil-spirv -> NVIDIA Vulkan driver pipeline-executable statistics; `kill-vk.sh`, `killtable.py`, `kill-vk.txt`):
- Hot programs:
  - a657e35d MS 255->255;
  - adc5c689 MS 231->254;
  - df4b2c77 MS 255->255;
  - **89a62261 MS 221->254 (9->8)**;
  - **ff2afa5e MS 207->239 (9->8)**;
  - 5cf00dc3 CS 168->168;
  - 903776ba MS 233->255;
  - 0a2ea81c MS 255->255 (both jobs);
  - 5a51983c CS 168->168;
  - 6d7fe774 CS 168->168;
  - **915ed81e CS 168->224 (12->9)**.
- 9b330a4c had no Vulkan row.
- Summary: `# stages: 57; DXIL changed 37; registers fewer 4, more 16; warp step gained 2`. The two steps gained are not hot: f0c91b4d, 0a5ecfee.
- The routes disagree on compute programs, as LARP-SHADER-2 found (5cf00dc3 is 168 on Vulkan against about 122 on D3D12). The D3D12 figure is the one that counts.

## 7. Verdict and next
- **Live** by the brief's rule: a hot program gains a warp step on D3D12 (5a51983c CS 12->15, outside a tight 6-reading band).
- The switch is all-or-nothing, so the launch also carries the costs: 6d7fe774 CS loses a step (16->15), and five hot mesh programs grow 8-16 registers without crossing a step.
- **MAX: one launch with CARD_TIMES rows**, `LARP_SGPR_UNIFORM=1` against unset, exe above (cache: the first on-phase translates the changed programs again).
  - Watch the 12 hot rows, especially 5a51983c (gain) and 6d7fe774 (loss).
  - Watch the census line `LARP_SGPR_UNIFORM: ... unaccounted` (must be 0; it is not measured offline because the CLI does not print it).
- If the net effect is small or negative, the follow-up is a per-program admission that takes only the stages that do not grow (I_Lim: the readFirst-at-definition form applied everywhere, not a limit of the idea).

## MAX run verdict (12-10 08:4x; s0800-s0 off, s0855-s1 on; larp-sgpr.exe 74bd77bd; waterfront night, CARD_TIMES+ALL)
Card graphics queue median (gameplay windows, n=19 each): off 22.43 ms, on 22.41 ms = NEUTRAL. Rows: 5a51983c 0.181 -> 0.182, 6d7fe774 0.104 -> 0.094. Frame 24.6 vs 24.9 (CARD_TIMES on).
Picture: 30-frame sheet + blink normal. First on-launch rebuilt pipelines ~19 min (see RUN-HANG.md).
CENSUS DEFECT: in-game line 'LARP_SGPR_UNIFORM: candidates 34584, made uniform 394, ... unaccounted 30356' -> the admission breakdown is NOT closed (unaccounted must be 0); only 394 of 34,584 candidates made uniform. Either a silent refusal path or the counter misses the cached path (U_Lim). Parked as I_Lim (no card gain at this spot); if resumed: close the census first, then per-program apply (only programs whose D3D12 warps/SM step up, e.g. 5a51983c).
