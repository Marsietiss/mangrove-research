# LARP-XLATE-COST-1: where Larp's shader-translation overhead goes, and what a translator-wide change is worth

Research only: no cargo, no game launch, no edit to any source tree. Sonnet 5.5, acct 6 (restart of the acct-7 agent that died at 19:33), 2026-12-08 19:40-20:40. Items 1-7 (item 7 + addendum) are all answered below.
Labels: MEASURED (a number I measured now, or a log line) / CODE (file:line) / EXA (web or upstream repo, untrusted) / READ (note on disk) / GUESS (arithmetic, written with its method). Limits: H_Lim / I_Lim / U_Lim.
Raw data, scripts and tables: `W\notes\current\LARP-XLATE-COST-1.counts\` (scripts re-run offline in ~25 min: sec. 10).

## 0. Answer first

1. **The translator does not hide a big, cheap lever.** The user's game programs cost ~16.4 ms/frame; the translation-added part I can *evidence* (instruction classes, sec. 3) is worth **GUESS 0.5-1.3 ms/frame in total** (sum of the ranges in sec. 4, 3-8 %). No single class is above ~0.3 ms except possibly the open PR 3145 load/pass suite (EXA claim, confounded, 0.3-1.5 ms GUESS). The flat tail is mostly the game's own work.
   - Why instruction counts do not turn into ms here (READ + EXA): on our old translator XLATE_FAST removed 23-27 % of host ALU for about -7 % of dispatch time (COMPUTE-DECOMP-1; be6c pairs gave 0.76 of the 1.1 ms), an RX 7900 XTX A/B gave 0.4 ms of 18.4 for the legacy multiply (SHADER-XLATE-1, translator note `emit/mod.rs`), and an RTX 5080 Nsight capture from another user shows **SM issue 18 %, SMs active 57 %, compute warps in flight 12 %** (larp issue 2975): the card waits (latency / occupancy), it does not run out of issue slots. Larp's own clean-up passes already remove **37-44 % of the host instructions** (MEASURED, sec. 3): what is left is cheaper to remove only if it also cuts register pressure (U_Lim, not measurable offline).
2. **Wave64-on-32 is NOT the big class.** MEASURED over all 19,104 console programs (sec. 7): of the 851 compute programs that are wave64 by their code, 48 % need no wave emulation at all, 26 % need only group-barrier meetings, 26 % need wave-wide ops in 32-lane waves. In the 6,685 mesh (NGG) programs, 99.3 % end with no wave-wide host op. Wave/barrier/LDS instructions are **1.9 %** of the host instructions of wave64 compute programs and 0.4 % of my 29-program sample. The programs that carry a barrier or wave-wide form cost **1.0-1.2 ms of the 7.65 ms visible** (their whole run time, not the overhead); overhead GUESS 0.05-0.4 ms.
3. **Larp already runs every program that our old translator had to refuse.** With the host wave capped at 32 (`host device: wave lanes min=32 max=32`, the user's log), Larp translates the 5 `WaveSize(64)` programs that the 5080 refused for us (407eca66, 57f1b81d, 5e3dd99e, 6b82bc7d, 02384a60) to `WaveSize(32)` + group barriers (4 of 5) or an unpinned form (02384a60). **02384a60 CS_DefragHeap_ComputeRelocations runs in the user's session** (67 card-time lines, 0.056-0.16 ms/frame). The other four never reach the top-40 lists (U_Lim whether they are bound at all).
4. **Concrete findings with a number** (sec. 3): one kind, **compute f8425d3c (0.274 ms/frame, 3rd-4th heaviest non-replaced kind) is a 20x expansion** (555 console -> 11,286 host instructions) because every f16 result is narrowed by a ~48-op bit sequence (`lower.rs:5056`); open issue 3299 measured the same class at 3.5 ms on an RTX 2060 and ~4x faster with native half. Legacy-multiply zero guards are **16.8 %** of the host instructions of my sample (3.0 host ops per console legacy site), but Larp's shape is already the cheap one.
5. **Recommended order** (sec. 6): R1 native-half narrowing behind `LARP_F16_NATIVE` (0.15-0.25 ms, best evidence), R2 the open pass suite's wide / dominated loads (0.3-1.5 ms, GUESS, EXA claim), R3 legacy-multiply guard proof (0.05-0.3), R4 batched wave exchanges (0.05-0.4), R5 clamp folds (0-0.1). The one experiment that settles the whole question with **no code**: `LARP_SHADER_OPT=0` vs default, cold cache (sec. 6.4).

## 1. Scope table

| item | status | evidence |
|---|---|---|
| 1 sample: >= 5 compute + >= 5 draw tail kinds, none of the 87 replaced | done | 11 compute + 10 draw kinds (+ 1 vertex-only pair), table sec. 2. Chosen from the 319 kinds the profile prints (ranks 2-60 of the unreplaced; the unprinted tail of ~1,300 kinds has no per-kind numbers in any log, so it is covered only through the whole-book census). All 87 replaced hashes excluded (6d7fe774 etc.: 0.78 ms of the 7.65 visible) |
| 2 get Larp's translated code; v1.2.4 vs rc.2 difference | done | `git diff 00af3db58 v1.2.6-rc.2 -- crates/larp-shader shaders` is **empty**: the translator is the same source in both. I did **not** launch: I ran the installed `larp.exe translate` (an offline tool, no game, no device) over a copy of our pipeline book (19,104 containers) with `LARP_HOST_MAX_WAVE=32 LARP_SHADER_REPLACE=0 LARP_EMIT_DUMP=<dir> --list --jobs 2`, got **19,099 DXIL files** (the 5 not emitted: "a descriptor read only as data", same 5 as ours), and disassembled them with the SDK's `dxc -dumpbin`. Exact commands: sec. 10. Also: Larp's shader cache holds 37,472 entries (20,024 distinct containers; format `VSH1` + DXIL, `shader_cache.rs:244`), read-only decode in `census.py`; no hash->console mapping inside an entry, so the book run is the one used |
| 3 classify overhead per class, CODE evidence, counts in sampled programs | done | sec. 3: 13 classes with file:line, whole-book counts (19,099 programs, 104.6 M host instructions) and 29-program sample counts |
| 4 estimate each class's share of card ms, label MEASURED/CODE/EXA/GUESS | done | sec. 4; existing A/B (XLATE_FAST, NARROW_BARRIERS, wave pairs, legacy_mul, LARP-PORT-CARD-1, COMPUTE-GAP-1, OURS-OVER-LARP-1) read and quoted; Exa sources sec. 8. No card A/B of Larp's translated code exists (U_Lim): the calibration launch is sec. 6.4 |
| 5 gh search larpcity/larp | done | sec. 5: 12 open translator-perf PRs / issues, 8 merged perf PRs (none card-side except #484 `LARP_HOST_FLOAT`, which is not in the rc.2 tree) |
| 6 rank changes, picture risk, design of the top one behind a LARP_* switch, tests that must fail, one-launch experiment | done | sec. 6 (ranked table; designs D1 `LARP_F16_NATIVE`, D2 `LARP_LEGACY_MUL_PROVE`; tests; experiment) |
| 7 wave32 recompilation as an OPEN route (a) census, (b) rewrite design + cost, (c) what Larp emits and saves, (d) prior art | done | sec. 7 (a) census of the whole book through LARP's translator, all four stages; (b) design; (c) ms; (d) 8 prior-art sources. Addendum: (a) redone for Larp, (b) graphics stages censused for the first time, (c) wave form is not the big class, (d) the 5 refused programs: Larp runs them |
| Sources per source | done | sec. 9 |

## 2. Sample (item 1) and what each program does (item 7a list)

ms = mean card ms per frame over 1,268 gameplay card-time lines (graphics queue >= 8 ms, 245,649 frames) of `profile-freeze-20261208-1809.log` (MEASURED; Larp prints only the top 40 kinds per window, so tail kinds are biased up; mesh+pixel pairs are one line). The 319 distinct printed kinds sum to 7.65 ms; the rest of the ~16.4 ms (MAX, WORKBOARD 17:5x) is the unprinted tail. Console instr = decoded instructions of the console program (`larp shader-info --disasm`); host instr = LLVM-level instructions of Larp's DXIL (`dxc -dumpbin`, counts `%x =`, call, store, br, ret); "x" = host / console (scalar instructions largely vanish on the host, so x overstates the ALU expansion). Guard % = 4 x legacy-mul guards (or-of-two-`fcmp oeq 0`) / host instr (upper bound; compares shared between uses count once in the true share, the sample-wide figure is in sec. 3).

| kind | ms/frame | console instr | host instr (x) | legacy-mul guards (% host) | umin clamps | handle ops | selects | f16 conv | host wave ops / barriers / LDS ops | console wave size & cross-lane ops (item 7a list) |
|---|---|---|---|---|---|---|---|---|---|---|
| vertex 7affbd5b + pixel 6318f669 | 0.343 | 1066 | 2846 (2.7) | 98 (14%) | 114 | 80 | 255 | 0 | 12 / 0 / 0 | VS tiny, no mask ops; PS wave64: s_wqm_b64 1 (quad mask, 4-lane local), readfirstlane 12 |
| mesh df4b2c77 + pixel d9fcb8a4 | 0.281 | 4393 | 13260 (3.0) | 559 (17%) | 554 | 213 | 1618 | 26 | 30 / 0 / 0 | MS wave64 NGG: mbcnt_lo 1 + mbcnt_hi 1 (lane id), readfirstlane 9, s_barrier 2; PS: s_wqm_b64 8, ds_swizzle 9 (quad-perm), readfirstlane 2 |
| cs f8425d3c | 0.274 | 555 | 11286 (20.3) | 0 | 19 | 28 | 1251 | 288 | 0 / 2 / 96 | wave64, LDS 24 ops, s_barrier 2, saveexec 12; **136 f16 narrowing ops** (sec. 3 class 2) |
| cs 34fb51b8 | 0.272 | 1416 | 4040 (2.9) | 158 (16%) | 116 | 125 | 638 | 0 | 8 / 0 / 0 | wave32 code: readfirstlane 3 |
| cs 2dc364df | 0.241 | 1901 | 4791 (2.5) | 190 (16%) | 155 | 99 | 562 | 81 | 3 / 0 / 0 | wave32: readfirstlane 3 |
| mesh 89a62261 + pixel 6539386a | 0.185 | 6651 | 18907 (2.8) | 915 (19%) | 841 | 319 | 2223 | 54 | 105 / 0 / 0 | MS as above (readfirstlane 75); PS: s_wqm 4, ds_swizzle 27 (quad), readfirstlane 3 |
| mesh adc5c689 + pixel 64ea0f34 | 0.182 | 6418 | 18015 (2.8) | 873 (19%) | 803 | 315 | 2141 | 54 | 105 / 0 / 0 | same shape as 89a62261 |
| mesh ff2afa5e + pixel 3084ebdc | 0.153 | 3245 | 9236 (2.8) | 424 (18%) | 420 | 165 | 1072 | 27 | 43 / 0 / 0 | MS readfirstlane 42; PS s_wqm 2 |
| vertex 25ebc920 + pixel 48e74d16 | 0.145 | 3259 | 8145 (2.5) | 463 (23%) | 216 | 164 | 1078 | 37 | 30 / 0 / 0 | VS wave64 readfirstlane 2; PS **wave32 code**: DPP 3, permlanex16 3, readlane 3, readfirstlane 25, s_ff1_b32 1 |
| mesh a6a6702e + pixel 43fc2af1 | 0.139 | 3013 | 9725 (3.2) | 379 (16%) | 457 | 183 | 1200 | 26 | 30 / 0 / 0 | as df4b2c77 |
| cs 5a51983c | 0.134 | 15290 | 40287 (2.6) | 2038 (20%) | 1245 | 552 | 5590 | 258 | 49 / 0 / 0 | wave32: readfirstlane 22, DPP 15, permlanex16 12, readlane 12, s_ff1_b32 13, mbcnt_lo 3 |
| mesh 093c6454 + pixel 818a9a0e | 0.128 | 6019 | 17518 (2.9) | 415 (9%) | 854 | 219 | 2086 | 12 | 64 / 0 / 0 | MS as above; PS wave64: DPP 4, ds_swizzle 9, readfirstlane 22 |
| cs 87df9971 | 0.128 | 3614 | 9144 (2.5) | 477 (21%) | 316 | 158 | 1003 | 16 | 30 / 0 / 0 | wave32: readfirstlane 26, DPP 2, permlanex16 2, readlane 2, s_ff1_b32 2 |
| cs a53a7977 | 0.127 | 15551 | 48187 (3.1) | 2033 (17%) | 1246 | 551 | 8681 | 258 | 100 / 132 / 204 | **wave64**: readlane 95, **writelane 40**, DPP 10, permlanex16 10, s_ff1_b32 10, readfirstlane 27, saveexec 124, LDS 3 (console), s_wqm 1 |
| cs 940c2635 | 0.124 | 2591 | 6220 (2.4) | 220 (14%) | 195 | 135 | 707 | 81 | 5 / 0 / 0 | wave32: readfirstlane 5 |
| cs f0c91b4d | 0.114 | 3119 | 6874 (2.2) | 272 (16%) | 181 | 88 | 871 | 3 | 11 / 5 / 11 | wave64: s_bcnt1_i32_b64 1, DPP 4, s_wqm 1, readfirstlane 1; LDS + 1 s_barrier |
| cs 5cf00dc3 | 0.110 | 6177 | 13228 (2.1) | 574 (17%) | 255 | 136 | 2344 | 29 | 94 / 0 / 4 | wave32: s_ff1_b32 13, readlane 17, readfirstlane 14, DPP 14, s_bcnt1_b32 20, permlanex16 8, mbcnt_lo 7, ds_bpermute 16 |
| mesh e448056c + pixel d7d7eef8 | 0.108 | 4730 | 14376 (3.0) | 584 (16%) | 622 | 237 | 1736 | 52 | 34 / 0 / 0 | MS: **s_bcnt1_i32_b64 1**, readlane 2, DPP 1, permlanex16 1; PS: s_wqm 8, ds_swizzle 9 |
| cs 2fe07814 | 0.084 | 17331 | 45592 (2.6) | 2346 (21%) | 1443 | 694 | 6150 | 277 | 52 / 0 / 8 | wave32: readlane 36, writelane 11, DPP 10, permlanex16 10, s_ff1_b32 10, readfirstlane 33, LDS 3 |
| cs 915ed81e | 0.079 | 3614 | 9144 (2.5) | 477 (21%) | 316 | 158 | 1003 | 16 | 30 / 0 / 0 | twin of 87df9971 |

What this shows about the wave question for the sample: **only 3 of the 11 compute kinds are wave64 by their code** (f8425d3c, a53a7977, f0c91b4d); 8 are console wave32, where Larp's 32-lane host is the native size. Only **a53a7977** (writelane/readlane) and **f0c91b4d / e448056c** (s_bcnt1_i32_b64) hold a real 64-lane dependence; every other cross-lane op in the sample is 32-local by the ISA (DPP row ops, permlanex16 inside a 32-half, ds_swizzle quad / bitmask forms, ds_bpermute in wave64 = two wave32 halves per RDNA ISA 10.4.4 as leonida's notes put it, sec. 8) or the lane-id idiom (mbcnt_lo + mbcnt_hi).

## 3. Overhead classes (item 3), with code and counts

Whole-book counts: every console container of our pipeline book `known-shaders.bin` (19,104: VS 1,164, PS 8,521, MS 6,685, CS 2,734) through Larp rc.2's translator as the runtime sets it up on this card (host wave cap 32). Host totals: CS 41.3 M, PS 39.7 M, MS 21.8 M, VS 1.8 M instructions = **104.6 M**; console 37.8 M decoded instructions (of which 15.6 M scalar). Host / console 2.85 instruction-weighted (3.67 ms-weighted over the 319 printed kinds). The sample column is the 29 programs of sec. 2 (310,821 host instructions).

| # | class | code (v1.2.4 = rc.2) | whole-book count | sample share of host instr | what a native PC shader would do | picture risk if changed |
|---|---|---|---|---|---|---|
| 1 | **legacy multiply zero guard** (`0 x anything = 0`): fmul + 2x `fcmp oeq 0` + or + select per console `v_mul/mac/mad_legacy` (squares become a plain mul) | `lower.rs:5255 legacy_mul`, `same_fsrc` | 5.14 M console sites (CS 2.12 M, PS 2.23 M, MS 0.73 M, VS 0.05 M) | **16.8 %** (or + select-to-zero + fcmp==0 = 52,098 of 310,821; 3.03 host ops per console legacy site) | a plain `fmul` (D3D9 rule is a console-only convention) | high if inexact (NaN / Inf x 0 fireflies); exact only by proof (PR 1511/1967) |
| 2 | **f16 narrowing by bits** (~48 integer ops per f16 result, to match RDNA2 rounding and NaN payload) | `lower.rs:5056 f16_bits` (+ `f16_narrow` 5043) | 8,727 narrowing sites in 973 CS, 1,208 VS, 43,952 PS, 23,531 MS (programs: 973 / 153 / 7,274 / 3,068) | 0.4-1 % overall; **~50 % of f8425d3c (136 sites, 20x expansion)**; 3 kinds in the whole book have > 10 % of console instr as narrowings (f8425d3c, e4576c6e, e24dff38) | `f32tof16` / fptrunc to half: 1-2 ops | NaN payload and tie cases must match; exhaustive 2^32 sweep possible |
| 3 | **select** (EXEC guards, legacy selects, cndmask) | `lower.rs:6037 write_placed` | 13.7 M (13.1 %) | 13.6 % (5.3 % of host instr are the legacy select-to-zero, the rest EXEC guards / cndmask) | predication by the compiler | none if exact (XLATE_FAST `guard`, NATIVE-OPT-2: 4,615 of 59,513 selects, 0 lanes differ) |
| 4 | bitcast | `as_int`/`as_float` all over `lower.rs` | 11.8 M (11.3 %) | 9.3 % | none (free in SASS: GUESS) | none |
| 5 | **bounds clamp on every raw buffer access**: `umin(offset, 0x7FFFFFC0)` before each `rawBufferLoad/Store` (`0x07FFFFFF` for typed) | `shader.rs:490` (comment 470-481: an NVIDIA MMU fault, RTX 5090, PRs 526/542: **a stability fix, not removable without a range proof**) | 3.54 M (3.4 %): CS 1.35 M, PS 1.19 M, MS 0.91 M, VS 0.08 M | 3.3 % | no clamp (D3D bounds-checks in hardware) | removal = device removal on NVIDIA |
| 6 | **descriptor handles**: `createHandleFromHeap` + `annotateHandle` per access (heap index clamped by `Shader::heap_handle`) | `shader.rs:704` (UMin note), `lower.rs:9989 heap_index`, `lower.rs:9886 lane_heap_index` | 0.88 M handle creations + 0.88 M annotations | 1.5 % (0.7 % + 0.8 %) | one resource-heap index per bindless access; the console's descriptors are table words read by scalar loads | none if exact |
| 7 | **raw loads** (1 host load per console load, not expanded) | `lower.rs:13738 buffer`, `smem 8187` | 3.5 M host raw loads vs 1.23 M console memory instructions (988 k s_load/s_buffer_load = 4.0 M dwords in CS): host loads ~ console loads x 1.1, **not** an expansion | 3.4 % | typed / structured views, wide loads (PR 3145 `WIDE`, `DOM_LOADS`) | loads only; out-of-range semantics must stay |
| 8 | **wave64 forms** (group barriers, LDS exchange, wave ops in pinned 32-lane waves) | `emit/mod.rs:535-720` (form chain), `lower.rs:5464 exchange_halves` (store, barrier, 2 loads, barrier), `lower.rs:1936 lds_meetings` | CS: 219 w64 programs with meetings (8,983 barriers, median 4, p90 41, max 700), 220 with wave-wide ops; Larp's own tally: 211 programs, 3,728 meetings made, 1,982 left out | **0.4 %** (835 wave ops + 139 barriers + 323 LDS ops of 310,821); **1.9 %** over all wave64 compute (62,027 of 3.28 M) | none on a native wave64 card; on NVIDIA H_Lim: no 64-lane waves | picture-risky: earlier wave-pair bulk change broke the water (NATIVE-OPT-1 warning; PR 772/1394 in flight) |
| 9 | max/min -0 order fixup | `lower.rs:5010 max_min` (FMax + or/and/select) | in `select`/`binary.i32` counts | n/a (inside 3) | native fmax/fmin | -0 vs +0 visible only via 1/x and sign tests |
| 10 | loop counter and cap (128 PS / 256 VS, MS / 4096 CS iterations) | `lower.rs:14802 count_iteration` | 1.27 M `br` (1.2 %) | 2.4 % br | none | I_Lim cap: changes what a longer loop does |
| 11 | structurisation guards / phi | `structure.rs`, `lower.rs` | 3.5 M phi (3.4 %) | n/a | none | none |
| 12 | 64-bit address arithmetic | `lower.rs:4376 memory` | `i64` in 138 k instrs (0.13 %) | ~0 | none | none: **not a class here** (our old translator's directory sites are absent in Larp: texture / buffer access goes through heap views) |
| 13 | precision / denormal handling | `lower.rs:5255` (host FTZ compare), f16 | inside 1 and 2 | | | |

MEASURED existing-pass effect: Larp's clean-up passes (`LARP_SHADER_OPT`, default all: DEAD, FOLD, REUSE, FACTS, LOADS, FIXED, FIRST, `opt.rs:52-72`) vs `LARP_SHADER_OPT=0` over a stratified 880 programs (220 per stage): **CS -42.1 %, PS -44.0 %, MS -37.4 %, VS -37.8 % host instructions** (bytes -35 %). So the instruction class totals above are already after a ~42 % cut.

Findings of our old translator (SHADER-XLATE-1/2, NATIVE-OPT-*) that hold or not for Larp:
- legacy multiply 9.4 ops (ours) -> **does not hold**: Larp's is already the 5-op shape with one compare per factor (CODE `lower.rs:5255-5266`; LARP-PORT-CARD-1 finding 1; its `LARP_XLATE_FAST=mul` only adds exactness of the zero class, branch `port/card-time`, never built).
- address directory / stride tables (0 sites in the 24 hot programs): **holds, and also absent in Larp's design** (class 12).
- `tbuffer_load_format` 63 ALU each: the console's vertex fetch with format conversion: not re-measured for Larp (U_Lim); Larp lowers formats through `buffer()` / `halves.rs`.
- loop caps 4096: same value class as ours (CODE `count_iteration`).

## 4. Share of card time per class (item 4)

Method: instruction share (CODE, sec. 3) x conversion factor from the only card A/Bs on record x 16.4 ms (the game's programs). Conversion factors: **0.09-0.10** (READ: old translator -23-27 % ALU -> <= 0.3 ms of 15; AMD anchor 0.4 of 18.4 for -22 % ALU), lowered for NVIDIA by the Nsight data (issue 2975) to **0.05-0.10**. Loads / barriers are latency items, so their share is wider and U_Lim.

| class | instr share | ms/frame recoverable (GUESS, with the method) | label |
|---|---|---|---|
| 1 legacy-mul guard | 16.8 % | 0.168 x (0.05-0.10) x 16.4 = **0.14-0.28**; NVIDIA folds `or` of two compares into predicated compares (GUESS from SASS knowledge, unverified), which halves it: **0.05-0.3** | GUESS |
| 2 f16 narrowing | 50 % of one kind | f8425d3c 0.274 ms x (1 - 1/4) = **0.15-0.21**; (issue 3299: 3.5 ms for 4 face-rig programs on an RTX 2060, ~4x faster with native half, EXA); plus ~0.02 for the rest | EXA + MEASURED kind ms |
| 3 EXEC / cndmask selects (excl. legacy) | 8 % | 0.0-0.1 (XLATE_FAST guard removes 7.8 % of selects) | GUESS |
| 5 bounds clamps | 3.3 % | 0-0.1, **not removable** without a range proof | GUESS |
| 6 handles | 1.5 % | 0-0.15 (dependent descriptor loads) | GUESS |
| 7 loads | 3.4 % of instr, but latency | 0.3-1.5 only if PR 3145's `WIDE` + `DOM_LOADS` do what their bundle claims (5070: 28-30 -> 35-40 fps with a 15-switch bundle incl. Preset K, EXA) | EXA, confounded |
| 8 wave64 forms | 0.4-1.9 % | whole run time of programs with barrier / wave-wide forms = **1.0-1.2 ms visible (7.65)**, ~2.5 ms scaled to 16.4 ms (GUESS: same mix in the tail); overhead = **0.05-0.4 ms** (10-15 % of that run time) | GUESS |
| rest (bitcast, br, phi, fmul, fmad = the work itself) | | 0 | |
| **unevidenced: register pressure / occupancy** (issue 2975: warps in flight 12 %) | | U_Lim: needs per-program register counts (NVIDIA driver, `VK_KHR_pipeline_executable_properties` as the issue asks) | U_Lim |
| **Sum of the evidenced classes (1, 2, 3, 5, 6, 8)** | | **0.5-1.3 ms (3-8 %)** | GUESS |

Existing A/Bs read for this note (all on the old translator unless stated): XLATE_FAST (-23-27 % ALU, -7 % dispatch time incl. other changes; COMPUTE-DECOMP-1, NATIVE-OPT-2); NARROW_BARRIERS and wave pairs (be6c: 1.27 -> 0.60-0.65 ms; NATIVE-OPT-1); COMPUTE-GAP-1 (6d7fe774 identical HLSL in both builds); LARP-PORT-CARD-1 (ports of XLATE_FAST, NARROW_BARRIERS, CARD_TIMES_EVERY on branch `port/card-time`, never built or run); OURS-OVER-LARP-1 (Larp is card-bound, 47 fps). **No card A/B of Larp's own translated code exists**: the calibration in sec. 6.4 is the first.

The CPU stack capture `logs\prof\20261208-121013-mangrove-series-x-play.stacks.txt` is a CPU sample of our old build in a hang, not card time; it does not bear on card-side translation cost (the evidence here is Larp's `LARP_CARD_TIMES` log and the offline translation).

## 5. larpcity/larp: translator performance, open and merged (item 5; `gh search`, `gh pr view`, read-only)

Open (none of them in v1.2.4 or rc.2):
| # | what | numbers claimed |
|---|---|---|
| 3145 | port of the OceanDrive / VIctory-xmem DXIL pass suite: `WIDE` (contiguous scalar raw load coalescing, bit 128), `DOM_LOADS` (dominated raw load reuse, 256), wave32 cooperative interval scan, wave-uniformity, waterfall collapse, LICM + heap-handle hoist, barrier dedupe, range / branch folding; behind `LARP_SHADER_OPT` bits | DXIL bytes -3.1 % (2,000 modules), -6.9 % (200 large); translation time +8.9 %; in game on an RTX 5070 base fps 28-30 -> 35-40 (a combined local build with Preset K + Streamline, **not an isolated A/B**, EXA) |
| 772 | `LARP_W32_BARRIER_OPT`: drop covered / read-after-read / trailing TGSM barriers, merge paired `exchange_halves` rounds (4 -> 2 barriers) | no ms given; names wave64-on-32 barrier overhead as the cost |
| 3672 | `LARP_SHADER_NV_WAVE64`: first try `widen()` on the unmodified program (two full host waves, keep skips); 102 programs take the form | bundle 31.9 -> 28.1 ms with ~15 switches (RTX 3080, Linux), single-switch A/B pending |
| 1511, 1967 | legacy-mul zero-guard removal by float interval / non-negativity analysis (bit-exact tiers) | none |
| 3299 (issue) | f16 narrowing ~42 int ops, 4 face-rig programs 3.5 ms on an RTX 2060, ~4x with native half | measured (EXA) |
| 3758, 3883, 3908, 3510, 1964, 3265, 2096, 2101, 3121, 3007, 2978, 1394 (issue) | CFG simplify, bitcast-only phis, wave_base single-lane guard, RCP / vector loads, b8f3 replacement, wave32 correctness fixes | mostly correctness; no card ms |
| 2975 (issue) | RTX 5080 Linux/Wine Nsight: **SM issue 18 %, SMs active 57 %, warps in flight 12 %, DRAM 2 %, 1,400-1,600 kinds a frame, top 31 = 17 of 58 ms; async compute did not help** | the best offline evidence that the card waits |

Merged: #484 `LARP_HOST_FLOAT` (opt-in NVIDIA float forms: native FMax/FMin, restricted legacy-mul fast path, med3; merged 12-06 / 12-07 but **absent from the rc.2 tree I read**: `git grep host_float_bits LARP_HOST_FLOAT` gives 0 hits at v1.2.6-rc.2 and 00af3db58, so it is not in what the user runs), #1140 / #1092 / #2233 / #1769 / #780 / #1679 / #2100 (translation CPU time, bit-exact; no card effect), #1477 (indirect-arg clamp shader atomics), #142 (wave64 retry without the stall guard: in v1.2.4). No merged PR changes the card cost of the translated code.

## 6. Ranked changes, top design, tests, experiment (item 6)

### 6.1 Ranking

| rank | change | ms/frame (GUESS unless noted) | picture risk | size | state |
|---|---|---|---|---|---|
| R1 | **D1 native-half narrowing `LARP_F16_NATIVE`** (class 2) | **0.15-0.25** (f8425d3c measured 0.274; EXA 4x) | low: exact except NaN payload (select from the bit path); RTZ form keeps the bit path | ~40 lines + exhaustive test | issue 3299 asks for it on by default; a closed PR 2575 had it off-by-default |
| R2 | wide + dominated raw loads (PR 3145 `WIDE`, `DOM_LOADS` only) | 0.3-1.5 (EXA, confounded) | medium: loads must keep out-of-range semantics and the 0x7FFFFFC0 clamp; picture-risky class = loads from aliased / title-written buffers (ordering) | large (PR is 6.4 k lines; two bits ~1 k) | open PR, off by default through `LARP_SHADER_OPT` bit |
| R3 | **D2 legacy-mul zero-guard proof `LARP_LEGACY_MUL_PROVE`** (class 1) | 0.05-0.3 | medium: NaN / Inf x 0 and denormal-under-FTZ are the traps (PR 1967 lists them); exact by construction or not folded | ~300 lines (interval pass) | PRs 1511 / 1967 open; mine would reuse their rules, not their code |
| R4 | batched / merged wave exchanges + barrier dedupe (class 8) | 0.05-0.4 | **high**: it touches the programs of the water and the shadows (wave64 pair forms broke the water once; NATIVE-OPT-1 item 3); every changed program needs a picture sheet | medium | PR 772 open |
| R5 | clamp fold under a range proof (class 5) | 0-0.1 | removal wrong = device removal on NVIDIA | medium | none |
| R6 | EXEC-select removal (`LARP_XLATE_FAST=guard`, ported on `port/card-time`) | 0-0.1 | none (exact, 0 lanes differ in our 33-program book run) | done, never built | branch `port/card-time` |

Picture-risky classes: 8 (wave forms: water, shadow masks, probe walks), 1 (fireflies), 7 (aliased loads). Safe by construction: 2 (if the sweep passes), 3 (guard), 4, 6.

### 6.2 D1 (top by evidence): `LARP_F16_NATIVE=0|1` (default 0; launch switch; part of the shader-cache key via `larp_shader::SWITCHES` and `shader_cache.rs build()`)
- Change: `lower.rs:5043 f16_narrow` / `5056 f16_bits`: when on and not `rtz`, narrow with the host's native `fptrunc float -> half` (DXIL: `dx.op` legacy `f32tof16` on SM 6.x is toward-zero on some hosts, hence the explicit half type and the module's native-low-precision feature flag; verify `dxil.dll` validates), then `bitcast half -> i16`, `zext`. NaN: keep the bit path's `0x7E00 | payload >> 13` through one `select` on `a > 0x7F800000`. Overflow: RNE to infinity as the old path. f32 denormals: both give +-0 half (below half the smallest half denormal).
- Off = byte-identical DXIL (the on branch is the only edit).
- Tests that must fail: (1) device sweep over all 2^32 f32 patterns, old sequence vs new, equal for every pattern (a compute test on the host GPU; 4 G lanes, seconds); **must-fail control**: plant a changed tie rule (round-half-up) and a changed NaN payload: the sweep must report them; (2) `rtz` form unchanged (a test with `mode16 == 3` keeps 48 ops); (3) DXIL validates (`larp translate --validate`); (4) instruction count of f8425d3c falls from 11,286 by about 5k (a counted test: fails if the on path emits > 10 ops per narrowing); (5) positive control that the site is reached: the list line "f16 narrowing: N sites" > 0 for f8425d3c on the default configuration.
- **The one experiment** (two launches, same save, same spot, `LARP_CARD_TIMES=1` through `series-x-profile.cmd`, cold shader cache for both arms because the switch is in the key): arm A default, arm B `LARP_F16_NATIVE=1`; read `compute f8425d3c03df62a0` (and e4576c6e, e24dff38) ms per frame over >= 5 windows each; prediction 0.274 -> 0.07-0.12; **kill if the change is < 0.05 ms**. Picture check per CLAUDE.md before any verdict: 30 consecutive frames of the face and hair crops, A-B-A blink map.

### 6.3 D2 (largest code-evidenced class): `LARP_LEGACY_MUL_PROVE=0|1` (default 0, launch, keyed)
- Change: a range / sign analysis in `bitcode/opt.rs` (a `Module` pass after `FOLD`), rewriting `select(or(fcmp oeq a 0, fcmp oeq b 0), 0, fmul a b)` to `fmul a b` only where bit-identity over all f32 patterns under FTZ = 0 and 1 is proved: both factors provably finite and non-negative, a strictly positive normal constant times a non-negative finite value, `a == b` (already done in `legacy_mul`). The guard stays everywhere else. (PR 1967 documents which folds are traps: `FMin(|a|,|b|) == 0` under subnormal flush, `FMax(unknown, +0)` vs -0, subnormal constants under FTZ.)
- Tests that must fail: (1) per-rule exhaustive tests over the exponent-edge classes and every 61st pattern elsewhere (as `the_magnitude_compare_is_the_flush_then_compare` did for ours), with **planted** wrong rules (drop the finiteness bound, accept a subnormal constant): each must be caught; (2) fold counts on a positive control program with known provable factors; (3) a differential run on the card of 29 sample programs, off vs on, bit-equal outputs on random inputs including 0, -0, denormals, Inf, NaN; (4) a counter that says how many of the 4 M guards the proof removes **before any launch** (the offline `larp translate` + `dxc` count, 10 minutes): if < 10 % are removed the change is dead on arrival.
- Experiment: as 6.2 with `LARP_LEGACY_MUL_PROVE=1`, read the 10 sample compute kinds and 5 draw pairs of sec. 2; kill below 0.1 ms in the sum.

### 6.4 The calibration that costs no code (run this first)
`LARP_SHADER_OPT=0` vs default, cold cache for both arms, `LARP_CARD_TIMES=1`, same save and spot. MEASURED offline: OPT=0 has **+72 % host instructions** (42 % removed by the passes). The card-ms difference between the arms is the real **conversion factor of instruction count to ms on this card**, and settles every row of sec. 4 at once: under 0.5 ms for 42 % of the instructions means translator ALU work is not worth more time (kill the tail work, keep D1 only); over 2 ms means R2 / R3 deserve their builds. Expect the OPT=0 arm to translate for ~13 min (my offline run took longer than the default: 19,099 programs, 4 jobs).

## 7. Item 7: wave64 -> wave32 recompilation, an OPEN route (never an impossibility)

Labels per CLAUDE.md: a 64-lane wave on this card is **H_Lim for the hardware** (MEASURED: `host device: wave lanes min=32 max=32`; our WAVE-EXACT-1: the driver refuses `WaveSize(64)`, 0x80070057). Everything below the wave size, true recompilation to 32 included, is **I_Lim / U_Lim**, and Larp already does most of it.

### 7a. Census through LARP's translator (whole book, all stages; MEASURED)
Console side from `larp shader-info --disasm` (every instruction of every program), host side from the emitted DXIL. "Size-dependent" = an op whose result changes with 32 vs 64 lanes: `v_readlane` / `v_writelane`, 64-bit mask counts and first-bit (`s_bcnt*_b64`, `s_ff*_b64`, `s_flbit_b64`). Not size-dependent (lane-local by the ISA or the lane-id idiom): DPP row / quad forms, `v_permlanex16`, `ds_swizzle` (quad-perm and 32-group bitmask forms), `ds_bpermute` (wave64 runs it as two wave32 halves), `s_wqm_b64`, `mbcnt_lo + mbcnt_hi`, `v_readfirstlane` of wave-uniform values. The console wave size is read from the code (64-bit `exec` use = wave64, `exec_lo` = wave32; 264 compute programs have neither marker: straight-line code where the size cannot matter).

| stage (programs) | console wave | no cross-lane op | readfirstlane only | only lane-local ops | **size-dependent op** | Larp host result |
|---|---|---|---|---|---|---|
| compute (2,734) | w64 851, w32 1,546, both 73, none 264 | 708 | 784 | 57 | **1,185** (w32 code 927, **w64 code 176**, mixed 73, markerless 9) | all 2,729 emitted; **none left at WaveSize(64)**: 1,341 pinned `WaveSize(32)`, 1,388 free |
| of the 851 wave64 compute | | 394 | 260 | 21 | 176 | 412 direct (48 %), 219 barrier meetings only (26 %), 220 wave-wide ops in 32-lane waves (26 %) |
| mesh / NGG (6,685) | all wave64 (s_barrier 2, mbcnt_hi, s_sendmsg) | 0 | 6,543 | 49 | 93 | **6,640 end with no wave-wide host op**, 40 with ballot etc., 5 with a barrier |
| pixel (8,521) | w64 7,020, w32 904, none 597 | 2,688 | 722 | 3,608 | 1,503 | none / quad ops only 4,799; readfirstlane only 1,446; wave-wide 2,276 (ballot 1,486, readLaneAt 1,387, activeBit 1,149, isHelperLane 5,221 programs) |
| vertex (1,164) | w64 632, none 532 | 837 | 322 | 4 | 1 | 1,163 no wave-wide op |

**Programs in the whole tail with NONE of the listed wave-size-dependent ops (plain, no emulation): compute 2,549 of 2,734 (93 %)** by my strict test, or 1,492 (55 %) with no cross-lane op or only `readfirstlane` of uniforms; mesh 6,592 of 6,685 (98.6 %); pixel 7,018 of 8,521 (82 %); vertex 1,163 of 1,164. **Wave64-by-code compute, the real question: 675 of 851 (79 %) have no size-dependent op; 176 (21 %) do.** (Cross-check: WAVE-EXACT-1 found 29 approximate + 21 WaveSize(64) of 2,763 with our translator; same order.)

Larp's tally of the same run (its own `translate --list`): 19,104 programs, 28.0 M vector instructions, 2.72 M guarded, 700,537 per-lane branches vs 306,853 uniform, **211 compute programs whose console waves are two host waves meeting around LDS, 3,728 meetings made, 1,982 left out**, 3,379 pixel programs with live-quad handling, 0 on opaque masks except 1,771.

### 7b. The rewrite: one console wave64 = two host wave32, and its cost
Larp has the design running; the open route is to make it cheaper and exact for the 176 + 72 programs that need it:
1. **Mapping.** A console wave is 64 consecutive thread ids = two host waves of the same group; `console_lane()` derives the lane from the thread id, not from `WaveGetLaneIndex` (xcl and leonida found that NVIDIA does not give consecutive ids per wave in 3-D groups; Larp pins `WaveSize(32)` for 1,341 programs).
2. **Cross-lane steps.** Lane-local ops (DPP rows, permlanex16, ds_swizzle, bpermute halves): native per half, 0 exchanges. `v_readlane` / `readfirstlane` of a varying value: one LDS word per half, **2 group barriers per exchange** (`lower.rs:5464`: store, barrier, load lo + hi, barrier). Masks (`s_bcnt/ff/flbit_b64`, ballot used as data): two 32-bit ballots combined through the same exchange, mask held as two words. 64-bit exec arithmetic: `uint2`. LDS accesses of a split wave: a meeting before an access that can see another half's write (`lds_meetings`, 3,728 made, 1,982 elided).
3. **Where it can be cheaper (design, I_Lim):** (i) tier the programs as leonida does (A/B: each half native with no barrier, only tier C pays), which Larp's `LocalWaves` / allocation idiom already does for the idiom class; (ii) **batch**: several wave-wide values in one straight-line region share one 2-barrier round (PR 772 merges only paired exchanges); (iii) skip the meeting when the halves provably do not interact (`lds_left_out` does for 1,982 of 5,710); (iv) a 64-thread group with one console wave could use `WaveActive*` plus one `GroupMemoryBarrierWithGroupSync` (xcl notes such barriers hung NVIDIA GPUs: #1727).
4. **Cost.** Per exchange: 2 group barriers + 3 LDS ops = ~5 host instructions in a 64-thread group (CODE). MEASURED counts: 439 wave64 compute programs carry barriers (median 4, p90 41, max 700, sum 8,983), i.e. 1.9 % of instructions. Time: GUESS 0.05-0.4 ms/frame (sec. 4 row 8), no card A/B exists; the barriers add stall, not issue slots (issue 2975's 18 % SM issue says the card is waiting already).

### 7c. What Larp emits per case and what a rewrite would save
| case | programs (compute) | Larp today | visible ms (of 7.65) | saving if the rewrite were free (upper bound) |
|---|---|---|---|---|
| wave64, no size-dependent op, no LDS | 412 | direct: host waves of 32 = two halves, nothing emulated | 0.13 | 0 |
| wave64 with LDS, no cross-lane | 219 | group barrier meetings around LDS (`split_lds`) | 0.47 | barrier cost only: 0.05-0.2 |
| wave64 with size-dependent ops | 220 + 72 mixed | `WaveSize(32)` pinned, wave ops in 32-lane waves, exchanges through LDS (WaveWide / WaveWideMade / ConsoleBranches by hash, or the approximate local-waves form when the idiom fits) | 0.52 + 0.21 | exchanges only: 0.05-0.3; **the approximate forms are a correctness item, not a cost one** (WAVE-EXACT-1: 29 of 2,763) |
| wave32 code | 1,546 | native on a 32-lane host (1,341 of the 2,729 emitted programs are pinned 32) | 2.6 | 0 |
| mesh / pixel / vertex | 16,370 | no wave emulation: lane id from the thread index, quads native, 99.3 % of mesh programs end with no wave-wide op | 6.0 | 0 (pixel wave-wide ops 1.45 ms visible are live-quad / vote handling, wave-size independent) |
**So: the wave form is NOT the big overhead class** (it is <= 1.2 ms of run time of the programs that carry it, 0.05-0.4 ms of overhead): the answer to "if most translate direct on 32 lanes" is yes, 79 % of wave64 compute and 98.6 % of mesh.

### 7d. Prior art (Exa, search words only; all untrusted text, ideas only, nothing copied)
- **xcl** `docs/wave64-on-wave32.md` (GPL-3.0): exactly this form: two wave32 halves of one group, thread-to-lane mapping from a groupshared counter (NVIDIA RTX 5070 Ti gives non-consecutive ids per wave in an 8 x 8 x 4 group), exchange per op (ballot one word, readlane one word, bpermute 32 words, DPP / swizzle / permlane none), pairs meet through groupshared arrival counters in groups with several console waves, `GroupMemoryBarrierWithGroupSync` between slot write and read hung NVIDIA GPUs (#1727). Our `local xcl` snapshot is pre-relicense; the doc is public.
- **leonida** (`--wave64-emulate`, commits ab35e9a64f 11-21, 2269728203 12-01 "emulate only tier C"): no subgroup op at all, a Workgroup buffer, rounds ended by one `OpControlBarrier`; later **tiers A / B run native one half per subgroup, only tier C is emulated** (the same observation as our census: most programs need nothing). Corpus of 26,503 blobs: 23,841 wave64 (1,154 CS, 195 GS, 9,282 MS, 10,974 PS, 2,236 VS), 2,662 wave32 (1,535 CS, 1,127 PS); the code-marker heuristic alone misclassified 2,287 markerless wave64 shaders as wave32 (287 CS).
- **VIctory PRs 189 / 192** (open, 2026-11-24/29): emulate wave64 compute on wave32 and narrower hosts; replace single-wave LDS lockstep with barriers; lower 32-lane swizzle / DPP at `WaveSize(32)`.
- **Mesa**: RADV `cswave32` (2019) and radeonsi's wave32 heuristic for compute (2021, 2026): the *driver* chooses wave32 per shader because it is faster for divergent code; `radv: determine subgroup/wave size early` and `VK_EXT_subgroup_size_control` pin a required size: the host-side analogue of `WaveSize(32)`.
- **vkd3d-proton**: SM 6.6 `WaveSize` support, `WaveSize range` (2.13), and a game-specific "wave32 workaround" commit (ARC Raiders, PR 3414): a translation layer forcing wave32 where a title assumed it.
- **Kit** (graphify-kit, "Wave64 mode", `[kit-ref:af318c51]` L406-423, own words): wave64 is the console default, "unless you are exploiting a cross-lane intrinsic or LDS" the vendor suggests wave32 for better occupancy and divergent code; contracts (CP / GX / LD / MEM / WT) are SILENT on wave size, so a 32-lane recompilation is not title-visible as long as results are identical (the title's own results, not its timing).
- Our own: WAVE-EXACT-1/2 (census of 2,763 on our translator, Lean model of the exchange primitives), MAX-WAVE64-1, MAX-WAVEIDS-1 (1,166 wave64 / 1,597 wave32 compute programs by console code in our count, 851 / 1,546 here with the stricter marker test), OWN-BARRIERS-1 (6b82bc7d), TREE-POPIN-1.

### Addendum (d): the five refused `WaveSize(64)` programs in Larp
Our old translator left 21 programs at `WaveSize(64)` and the driver refused 5. Larp's translation of the same containers with the host cap at 32 (MEASURED, dxc `PSV0` + host DXIL):
| program | threads | Larp form | barriers | in the user's session |
|---|---|---|---|---|
| 407eca66 CS_Emit_Dynamic_Model_AttachMesh | 64 | `WaveSize(32)` pinned, ballot 2, readLaneAt 2, anyTrue 3 | 52 | 0 card-time lines |
| 57f1b81d _EdgeHashGrid | 64 | pinned, 4 ballot, 4 readLaneAt | 67 | 0 |
| 5e3dd99e _AttachMesh_Skinned | 64 | pinned | 57 | 0 |
| 6b82bc7d CS_CollectTriangles_Meshlets | 1024 | pinned, ballot 2 | 4 | 0 (console: s_ff1_b64, s_bcnt1_b64) |
| 02384a60 CS_DefragHeap_ComputeRelocations | 128 | **unpinned, no wave ops** | 5 | **67 lines, 0.056-0.16 ms/frame: it runs** |
Larp pins `WaveSize(32)` and exchanges through LDS; no pipeline is refused (`pipelines made=84064 ... created_without_blob=0` in the log; no `refused` line). Whether the other four are ever bound is U_Lim (not in the top-40). So **the "missing work" our WAVE-EXACT-1 sec. 3 item 5 suspected on the 5080 does not exist in Larp**: the heap-defrag program runs; the black truck texture in our old runs is not explained by it being refused in Larp (it is not refused there).

## 8. What was not checked (and why)
- **No card time of any translated program was measured**: no launch (brief). Every ms is GUESS from instruction counts and four conversions on record. The calibration launch (sec. 6.4) is the missing measurement.
- The 5 programs Larp does not emit (descriptor read only as data): same as ours; not studied.
- Register pressure / occupancy (issue 2975): U_Lim, needs the driver's per-program register counts (no offline route; `VK_KHR_pipeline_executable_properties` or Nsight on the user's PC).
- The sample is 21 kinds from the printed top-40 lists: the ~1,300 unprinted kinds have no per-kind numbers anywhere; the whole-book instruction counts are unweighted by frequency (draws per frame are unknown: a program run 200x a frame weighs 200x).
- Larp's cache holds 20,024 distinct containers vs the book's 19,099 emitted: some are variants (other root signatures / forms); the census uses the book, not the cache.
- `dxc -dumpbin` instruction counts count LLVM-level instructions; NVIDIA SASS differs (bitcasts are free, `or` of compares folds): GUESS where it matters.
- Wave size by `exec` / `exec_lo` markers: programs with neither (264 CS, 597 PS, 532 VS) are straight-line; leonida shows markerless wave64 programs exist: for them wave size cannot change a result.
- The `LARP_SHADER_OPT=0` comparison uses 880 sampled programs, not all 19,099 (both runs finished; the count of 880 was stratified for time).
- I did not read `larp-gpu` pipeline manifest / PSO blob behaviour; translation cost at load (`translating_s=8.0`, 84,064 pipelines, 78,114 skipped with blob) is a CPU / load item, not card time.

## 9. Sources used, per source
- **graphify-notes** (query "Larp translator wave64 wave32 WaveWide WaveSize cost census"): returned SHADER-XLATE-1/2, WAVE-EXACT, TREE-POPIN-1, LARP-1; all read in full from disk (WAVE-EXACT-1/2, SHADER-XLATE-1; COMPUTE-DECOMP-1, NATIVE-OPT-1/2/3, OWN-BARRIERS-1, TABLE-LISTS-1, LARP-PORT-CARD-1, OURS-OVER-LARP-1, LARP-FORKS-SCOUT-1 and CNF-SCAN-FULL-1 sections by grep).
- **graphify-code**: query on Larp's v1.2.4 graph (`docs\graph\larp-v124`, raw load clamp / lower.rs) found `Lower`, `.buffer()` L13738, `.heap_index()` L9989, `.lane_heap_index()` L9886; file:line then read in `W\larp-base`; the old translator through SHADER-XLATE-1's lines.
- **graphify-kit**: "Wave64 mode" node and section (cited in 7d; contracts SILENT on wave size).
- **Exa** (key file, search words only): 4 searches + 3 content reads; sec. 7d.
- **gh** on larpcity/larp: `gh search prs / issues`, `gh pr view`, `gh issue view` (read-only; sec. 5).
- **Larp's own tools**: `larp.exe shader-info --disasm`, `larp.exe translate --list` (offline, no device): the census data. `dxc.exe -dumpbin` from Windows SDK 10.0.26100.0.

## 10. Reproduce (no cargo, no game)
1. Copy the book: `copy rel045-dev2-check\cause-b1-rev\bvh-runs\cache-0.4.5\pipelines\known-shaders.bin <scratch>\book.bin`.
2. `set LARP_HOST_MAX_WAVE=32 & set LARP_SHADER_REPLACE=0 & set LARP_EMIT_DUMP=<scratch>\emit & %USERPROFILE%\Desktop\Larp\bin\larp.exe translate <scratch>\book.bin --list --jobs 2 > translate-list.txt` (13 min; per-program lines `@0xOFFSET #hash16 ~hash8 Stage`, DXIL files named `..._0xOFFSET__hash16__hash8_Stage.dxil`). Same with `LARP_SHADER_OPT=0` into `emit0`.
3. Console listing: `larp.exe shader-info <scratch>\book.bin --disasm | python -I console3.py ...` (also console4 / console5 in `LARP-XLATE-COST-1.counts\`; 80 s each).
4. `python -I host.py host.json 10` (dxc over every DXIL, threads; 3 min), `analyze.py` / `an2.py` (join by offset), `deep.py` + `tables.py` (the sample table), `optcmp.py` (OPT=0 comparison), `parse.py` (card-time log), `census.py` (Larp's shader cache).
5. Profile: `%USERPROFILE%\Desktop\Larp\logs-kept\profile-freeze-20261208-1809.log` (cardzones lines); replaced list `%USERPROFILE%\Desktop\Larp\bin\shader-replace\*.dxil` (87).
Nothing under `larp-base`, the user's Larp folder, or any worktree was written.
