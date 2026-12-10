# SHADER-XLATE-2: cheaper exact translations behind `VICTORY_XLATE_FAST`, keyed only when set

Opus 5.5, 2026-12-06 (resumed twice: acct limit, parent stop). No game launch.
Branch `max/shader-xlate2` (worktree `W\build-shader-xlate2`), integration 9c5ea1671 merged in (0405364f9). Queued on the merge train.
Labels: MEASURED / CODE / GUESS; limits H_Lim / I_Lim / U_Lim.
Sources: notes graph + WORKBOARD/notes grep (SHADER-XLATE-1, NATIVE-RANK-1, CNF-SCAN-FULL-1, HOST-RT-1); code read in the worktree (lower.rs legacy_mul / legacy_fmad / max_min, both build.rs, shader_cache.rs); kit: not needed (shader-internal, results identical: SILENT for instruction sequences); Exa: not used (no host-driver fact needed; the card tests answer the host's behaviour directly).

## 0. Answer
1. `VICTORY_XLATE_FAST=1` (= `mul`) is built, EXACT (model over the f32 edge classes + must-fail; the card test on the 5080 and WARP: same bits for 1600 edge inputs in 4 forms), and cuts **host ALU of the 28 hot programs of session 201010 by 26.8%** (243,836 -> 178,383; MEASURED static count). Card ms: not known until MAX's A/B (sec. 6); SHADER-XLATE-1's GUESS stands as the prediction to beat.
2. **The cache key with the switch unset is integration's key** (MEASURED: masked source = 9c5ea1671 byte for byte), so merging this does NOT make today's warm cache cold. Only launches with the switch set translate again, under their own key; both caches coexist.
3. `maxmin-unsafe` built, NOT exact (sign of a zero; the card test shows it differs only there), -3.1% host ALU: not worth its risk; never part of `1`. `cndmask`, `fetch` NOT built (sec. 3).

## 1. Switch
| name | kind | values | default |
|---|---|---|---|
| `VICTORY_XLATE_FAST` | launch (read once; part of the shader-cache key only when set) | `mul` (exact: `v_mul_legacy_f32` on a non-RDNA host, `v_mad_legacy_f32`, `v_mac_legacy_f32` = fma_legacy); `maxmin-unsafe` (NOT exact, never in `1`); `1`/`all` = every exact part (today `mul`); `cndmask`, `fetch` accepted, NOT built (logged under "did nothing") | unset = translation byte for byte as integration, same cache key |
CODE: `crates/victory-shader/src/emit/xlate_fast.rs` (parse, bits, key_part, describe); `emit/lower.rs` `flushes_to_zero`, `legacy_mul_fast`, `legacy_fmad_fast`, max_min early return; `victory-gpu/src/shader_cache.rs` `build()` adds `key_part` + `VICTORY_XLATE_FAST_SOURCE` only when set and logs one line "VICTORY_XLATE_FAST: cheaper translations under their own shader cache key"; `emit/mod.rs translation_fingerprint` likewise. On an RDNA host the old RDNA forms win (the fast path sits after them).

## 2. Cache key: unset = today's key (solved; no cold start on merge)
Both build scripts (`victory-shader/build.rs` -> `VICTORY_SHADER_SOURCE_HASH`, `victory-gpu/build.rs` -> `VICTORY_TRANSLATOR`) skip (a) whole files in `crates/victory-shader/xlate_mask.rs` UNKEYED_FILES (`xlate_fast.rs`, `xlate_fast_tests.rs`, `xlate_count.rs`, `xlate_count_tests.rs`) and (b) every line region between `// XLATE-FAST{` and `// XLATE-FAST}` (markers whole-line; nested / unclosed = build error). The skipped text is hashed apart (`VICTORY_SHADER_XLATE_FAST_HASH`, `VICTORY_XLATE_FAST_SOURCE`) and joins the key only with the switch set, so an edit of the fast code colds only its own translations.
- MEASURED: `python -I tools/xlate_fast_keycheck.py 9c5ea1671` (from the worktree) -> "54 keyed files compared with 9c5ea1671: SAME" (before and after the integration merge).
- Side effect: SHADER-XLATE-1's test-only counter (NOT train-safe before, it changed the key) is now masked and train-safe.
- Tests: `outside_the_regions_nothing_names_the_switch` (no switch name in keyed text; positive controls >= 4 files with regions, >= 3 unkeyed files; must-fail: a leak in keyed text is seen), `bad_markers_stop_the_build`, `the_cache_key_has_no_part_while_the_switch_is_unset`.
- Limit: a LATER edit of keyed translator source colds the cache as before (I_Lim; the mask covers this switch only). The regions only add code under `xlate_fast::on(..)` or `#[cfg(test)]` (CODE, by reading; not machine-checked beyond the name rule). For the train: if another branch edits the same lowering lines, the conflict must keep the markers intact.

## 3. Exactness (contract SILENT for instruction sequences; results identical)
- `mul`, multiply: `|x| < 2^-126` (ordered, false for NaN) is true exactly where `ftz(x) == 0` (+-0, subnormals). A value times itself = the plain product (a 0 / subnormal square is +0 in both forms).
- `mul`, multiply-add: old = ftz of all three, then legacy_fmad; new = ftz of the addend only, factors unflushed: where neither factor is 0/subnormal the flush is the identity, elsewhere both give `0 + ftz(c)`.
- MEASURED (test exe of this tree, run 21:03-21:12 under the lock, `test result: ok. 12 passed`):
  - `the_cheaper_legacy_forms_give_the_same_bits_for_every_edge_class`: 40 edge values (zeros, subnormals, MIN_POSITIVE and neighbours, ones, large, max finite, infs, quiet/signalling NaNs, both signs), all mul pairs + all fmad triples, on an IEEE and a flushing host model: same bits. **Must-fail:** threshold 2^-125 and `<=` are both caught.
  - `a_square_is_the_plain_product`: > 60 M patterns, both host models.
  - `card::mul_writes_other_programs_with_the_same_results`: on the 5080 and WARP, v_mul_legacy / of itself / v_mad_legacy / v_mac_legacy, 1600 edge inputs each: programs differ (positive control: the switch reaches the lowering), results identical (NaN = NaN).
  - `card::maxmin_unsafe_differs_only_in_the_sign_of_zero`: differs only in zero signs; `mul` leaves max/min untouched.
  - Neighbours still pass: `rdna_forms_give_what_the_spelled_out_ones_give`, `max_and_min_order_negative_zero_below_positive_zero`, `f16_max_and_min_order...`, `the_magnitude_compare_is_the_flush_then_compare`.
- `maxmin-unsafe` per program: visible only where a max/min of a +0 and a -0 reaches a sign-sensitive use (1/x -> +-inf, sign tests, copysign, integer ops on the sign bit). Not traced per program (U_Lim); at -0.4..-6.9% ALU per program it is not worth the risk. Not part of `1`.
- `cndmask` (2.1-4.6 ALU each): the extra is the lane-mask bit extraction; an exact cheaper form needs a mask-bit reuse across blocks (dataflow), not a local rewrite: I_Lim, medium, not built. `fetch` (tbuffer format conversion, 32 sites in 5 mesh programs in SHADER-XLATE-1): GUESS <= 0.05 ms; bit-exact format semantics needed: I_Lim, not built. Both are worth doing only if `mul` shows that ALU counts convert into card ms.

## 4. Offline counter on the current hot list (session 201010, book cache-0.4.5 known-shaders.bin)
ms = avg card ms/frame over all 706 windows (top-10 lists only: programs absent from a window count 0, so these are lower bounds). Host ALU MEASURED static (loop bodies once). Full rows: `notes\current\SHADER-XLATE-2.counts\count-{unset,mul,maxmin-unsafe}.{tsv,ops.tsv,txt}`.
| program | stage | ms | console instr | host ALU unset | mul | maxmin-unsafe | legacy-mul uses |
|---|---|---|---|---|---|---|---|
| 1f1fbd86759b3da2 | cs w64 | 2.42 | 790 | 582 | 517 (-11.2%) | 582 (0) | 14 |
| 34fb51b8a0312e82 | cs | 1.45 | 1319 | 3261 | 2235 (-31.5%) | 3069 (-5.9%) | 214 |
| 191ecaed66eea3b1 | cs w64 pairs | 1.00 | 5460 | 12089 | 8809 (-27.1%) | 11691 (-3.3%) | 717 |
| be6ce5d849d51127 | cs pairs | 0.41 | 11622 | 21069 | 17565 (-16.6%) | 20157 (-4.3%) | 773 |
| 8bbcbda6008eaa37 | cs | 0.40 | 2959 | 8412 | 5544 (-34.1%) | 7833 (-6.9%) | 529 |
| 2dc364df5d3278b8 | cs | 0.36 | 1766 | 4714 | 3388 (-28.1%) | 4542 (-3.6%) | 282 |
| 915ed81ea580a276 | cs | 0.32 | 3286 | 9593 | 6403 (-33.3%) | 9004 (-6.1%) | 592 |
| 922e1d0ee1e19a85 | cs | 0.20 | 13449 | 24561 | 20639 (-16.0%) | 23317 (-5.1%) | 941 |
| ab5455fc6abb804f | cs | 0.10 | 6505 | 14277 | 10621 (-25.6%) | 13695 (-4.1%) | 877 |
| ms 0a2ea81c + ps 19acd330 | draw | 0.46 | 864 / 5115 | 2107 / 15797 | -15.9% / -23.7% | -0.6% / -2.2% | 73 / 761 |
| ms da22b2ad + ps d4f7cbbb | draw | 0.41 | 535 / 5117 | 1646 / 14086 | -20.4% / -35.5% | -0.5% / -3.0% | 80 / 976 |
| ms df4b2c77 + ps d9fcb8a4 | draw | 0.41 | 3715 / 358 | 10149 / 785 | -33.9% / -31.2% | -2.0% / -2.0% | 659 / 48 |
| ms 18bbb989 / fd08d25a + ps 2af15279 | draw | 0.32 | 1099 / 899 / 5592 | 2671 / 2245 / 16703 | -15.7 / -16.4 / -24.5% | ~-0.4 / -2.2% | 93 / 81 / 826 |
| vs 25ebc920 + ps 60aa3af5 | draw | 0.20 | 165 / 6903 | 168 / 19714 | -4.2% / -32.0% | 0 / -1.4% | 3 / 1293 |
| ms 674e860f + ps 3b8e20bf | draw | 0.20 | 1525 / 5680 | 3129 / 16899 | -15.1% / -24.6% | -0.4% / -2.2% | 107 / 841 |
| ms adc5c689 + ps 64ea0f34 | draw | 0.14 | 5276 / 628 | 14041 / 1587 | -35.1% / -35.7% | -1.7% / -2.9% | 920 / 100 |
| ms a6a6702e + ps 43fc2af1 | draw | 0.14 | 2415 / 358 | 6540 / 785 | -34.8% / -31.2% | -2.2% / -2.0% | 415 / 48 |
| ms 89a62261 + ps 6539386a | draw | 0.12 | 5484 / 628 | 14639 / 1587 | -34.9% / -35.7% | -1.6% / -2.9% | 964 / 100 |
| **all 28 programs** | | ~9.7 | | **243,836** | **178,383 (-26.8%)** | 236,380 (-3.1%) | |
GUESS for card ms (SHADER-XLATE-1's anchor: ALU share converts at ~5-15% where a program is not ALU-bound): -0.3 to -1.5 ms over these programs; most likely in 34fb51b8, 191ecaed, 8bbcbda6, 915ed81e and the big pixel programs. U_Lim until the A/B.

## 5. The three heaviest computes (paper; ONE next experiment each, no build)
- **1f1fbd86759b3da2** (CS_ProjDecalReduceClassification, 2.42 ms avg, 3.3 when listed; cs wave64 on host waves of 32): 790 console / 1026 host instructions, ALU 582 (`mul` -11%), ONE counter-capped loop whose body holds nearly the whole program, 45 title loads (longest dependent fetch chain 9), 14 wave ops (ballot, readfirstlane, active op) for 64 lanes over host waves of 32, LDS 8 ld / 8 st. Dominant (CODE + counts; GUESS on time): loop trips x dependent-load latency and the 64-lane reductions; not ALU. `mul` will not move it (it is the A/B's negative control). **Next experiment:** NATIVE-PROG-1 stage 1 for this one hash: CNF's hand HLSL (`ref\cnf-20261205\shaders\replace\1f1fbd86759b3da2.compute.hlsl`, credit larp/CNF) behind `VICTORY_SHADER_REPLACE=1f1fbd86759b3da2`, read its card-times line; interface fit U_Lim until the "replaced / refused" line runs (NATIVE-RANK-1 rank 1).
- **191ecaed66eea3b1** (shadow cascades, 1.00 avg, 1.81 when listed, 2.04 longest; wave64 run in the PAIRS form): 5460 console / 17506 host (3.2x), ALU 12,089, 131 texture ops, 65 loads, 0 loops, longest fetch chain 13. The most ALU in absolute terms of the hot computes (legacy multiply 6,356 of 12,089 ALU; `mul` removes 3,280, -27%). **Next experiment:** the `VICTORY_XLATE_FAST=1` A/B itself; its line is the best ALU-bound probe (if it does not drop, ALU counts do not convert on this card). After that, CNF has a replacement, BUT CNF skips it on NVIDIA 616.x because the driver's compiler runs out of memory (CNF 3df7496): check the driver version first.
- **34fb51b8a0312e82** (1.45 avg, 1.60 when listed; wave32 default form): 1319 console / 4672 host (3.5x), ALU 3,261 (`mul` -31.5%, the biggest share of the three), 20 loads, 24 stores, 29 texture ops, no loops, no wave cost. Dominant: translation ALU (legacy multiply 1,975 of 3,261), with stores. **Next experiment:** the same A/B (its line gives the cleanest ALU signal). If it drops < 0.1 ms, the next probe is memory side: whether its 24 store targets are views in PC memory (unified backing makes a store-heavy compute slow).

## 6. Run arms for MAX (card times are the judge)
- Exe: the next train exe with this branch. Same pinned freecam pose, Series X + host RT (measured config), `VICTORY_CARD_TIMES=1`: (A) switch unset = compare with the ledgered card-times row of the same exe/pose if one exists (no baseline launch, user rule 12-06), else MAX's call; (B) `VICTORY_XLATE_FAST=1`.
- Compare in "card times per frame": title dispatches, title draws, and `dispatch [compute 34fb51b8a0312e82]`, `191ecaed66eea3b1`, `8bbcbda6008eaa37`, `915ed81ea580a276`, `2dc364df5d3278b8`, `be6ce5d849d51127`, `1f1fbd86759b3da2` (negative control: should NOT move), and the draws `[mesh da22b2ad + pixel d4f7cbbb]`, `[mesh 0a2ea81c + pixel 19acd330]`, `[mesh df4b2c77 + pixel d9fcb8a4]`, `[vertex 25ebc920 + pixel 60aa3af5]`. Prediction to beat: -0.3 to -1.5 ms summed; under 0.1 ms = ALU counts do not convert here, stop translator ALU work.
- Positive control in arm B: the log line `VICTORY_XLATE_FAST: cheaper translations under their own shader cache key ...` with `parts=on: mul (exact); did nothing: none`. Without it the arm did not run the switch.
- Cold compile: arm B's first launch has no cache for its key: every program the title meets is translated and driver-compiled again (~4,600 early pipelines in `early-pipelines.txt`). Minutes on this rig NOT measured (U_Lim); GUESS several minutes of hitching. **Do a first B launch as a warm-up (unmeasured: reach the pose, sit ~2-3 min), then measure B on a second launch.** Compile over = the `shaders from the cache and translated so far (hits, misses)` line (queue.rs, every present after frame 256) shows `misses` no longer growing, and slow-pipeline writes / frame spikes stop. Arm A's cache stays warm (unset key unchanged).
- Profiler (user 22:38): one PIX GPU capture per arm with the named programs' durations backs the card-times verdict.

## 7. Not verified
- No card ms measured (sec. 6). The ALU-bound share per program is the unknown (U_Lim).
- Static counts; loop bodies counted once; the pairs form's per-opcode attribution covers lowered instructions only.
- The regions' "only adds a guarded path" rule is checked by reading and by the name test, not proven by a tool.
- Cold-compile minutes not measured.
