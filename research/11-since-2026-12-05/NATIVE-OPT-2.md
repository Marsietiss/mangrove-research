# NATIVE-OPT-2: the title's compute kinds by ms, and a translator stage for the top ones (Opus 5.5, acct 6, 2026-12-07 15:22-)

Branch `max/native-opt2` (worktree `W\build-native-opt2`, from integration 84fefc132). Switch: `VICTORY_XLATE_FAST=mul,guard` (launch; a new list value of the existing switch; unset and `1` give byte-identical DXIL with their old cache keys). Data: `notes\current\NATIVE-OPT-2.counts\`.

## Answer

- **[S1]** In run 20261207-152826 (MAX's gpustack run: exe 84fefc132, XLATE_FAST=1, FFX path, wave pairs, PROGRAM_REPLACE all, CARD_TIMES_EVERY), title dispatches average 12.56 ms a frame over 94 lines of 8 ms or more. 467 kinds share it, and the curve is flat:
  - ranks 1-10: 3.63 ms; 11-30: 2.08; 31-100: 3.44; 101-467: 2.93;
  - kinds dispatched once a frame: 9.89 ms.

  No single kind is a target the way be6ce5d8 was at 102443. The biggest kind, 191ecaed (0.93 ms), is a Larp replacement, not our translation. Translation ALU is a minority cause: XLATE_FAST=1 removed about 23 % of host ALU for about 7 % of dispatch time (COMPUTE-DECOMP-1). Where it binds, the cost is in loop-heavy programs: the Gather_Classified family, the IrradianceCache shades, and the ALU-only passes 34fb51b8 and f0c91b4d.
- **[S2]** Built: one stage, `guard`.
  - It works over the whole module: a select whose other arm no lane ever looks at becomes the arm every looking lane picks. Most of these selects are the lowering's EXEC guards, `select(exec, new, old)`.
  - It is exact by construction and checked lane by lane against the old translation on the hot programs, with planted changes caught: RESULT-BOOK = MEASURED (`NATIVE-OPT-2.counts/guard-book.txt`, lock 16:06-16:08, exit 0): 33 programs, 4,615 of 59,513 selects rewritten (4,459 to the first arm, 156 to the second), **0 programs whose lanes differ**; the untouched programs (9146291b, 04be1ad6, 93cbd0fb) give identical DXIL; planted wrong arm caught in 15 of 35 programs, planted one-bit flip in 10 of 18 (the test requires both > 0; an uncaught plant sits where the 32 simulated lanes all take one side or never read the value, so no differing lane exists to be seen) = MEASURED (`NATIVE-OPT-2.counts/guard-book.txt`, lock 16:06-16:08, exit 0): 33 programs, 4,615 of 59,513 selects rewritten (4,459 to the first arm, 156 to the second), **0 programs whose lanes differ**; the untouched programs (9146291b, 04be1ad6, 93cbd0fb) give identical DXIL; planted wrong arm caught in 15 of 35 programs, planted one-bit flip in 10 of 18 (the test requires both > 0; an uncaught plant sits where the 32 simulated lanes all take one side or never read the value, so no differing lane exists to be seen).
  - Static effect on the hot programs: RESULT-COUNT = static, from the same book run (DXIL bytes, not card ms): all 33 programs -0.9 % DXIL; the Gather family 8bbcbda6 / c7feccae / bc6ca78d / cf7a9d32 / 915ed81e / 65de113e lose 21-30 % of their selects and 2.4-3.8 % of DXIL; 2dc364df / 940c2635 20 % of selects, -1.8 %; 34fb51b8 6 %, -0.55 %; f0c91b4d 8 %, -0.9 %. Expected card effect: small, GUESS at most ~0.05 ms a frame (guard selects were 10-13 % of the Gather family's host ALU, about a quarter of them go, and the driver may already drop some); only the card arm says. The host-ALU recount (`xlate_count_book`, `1` against `mul,guard`) was NOT run: the dead session queued it, and I stopped it at 16:24 because it is static either way and would have rebuilt the deleted target dir.
  - Not built:
    - the v_cndmask_b32 extraction, `U_Lim`: NVIDIA folds i1 logic into predicate ops, so the DXIL count overstates it; deciding needs SASS;
    - tbuffer_load_format, `I_Lim`: draws and mesh shaders only, at most about 0.05 ms (GUESS).
- **[S3]** The counter is built (`VICTORY_MESH_PRIM_COUNT=1`, max/native-opt2-s3 b87a06b08, queued); the stage is not. The degenerate share is still NOT OBSERVED (`U_Lim`) until MAX runs it: see the S3 section.
- **[S4]** Module tests, through the lock: UNIT-RESULT = MEASURED (`NATIVE-OPT-2.counts/unit.txt`, lock 16:06-16:07, exit 0): `cargo test -p victory-shader --lib xlate_` 15 passed, 0 failed, 1 ignored (the book test, run separately above); `cargo check -p victory-gpu` (the log line) clean (`NATIVE-OPT-2.counts/check-gpu.txt`, exit 0). Key: `python -I tools/xlate_fast_keycheck.py 84fefc132` = "57 keyed files compared with 84fefc132: SAME" on the committed head 7bdccf478; must-fail: vs e25d97134 "3 differ". The book differential: RESULT-BOOK = MEASURED (`NATIVE-OPT-2.counts/guard-book.txt`, lock 16:06-16:08, exit 0): 33 programs, 4,615 of 59,513 selects rewritten (4,459 to the first arm, 156 to the second), **0 programs whose lanes differ**; the untouched programs (9146291b, 04be1ad6, 93cbd0fb) give identical DXIL; planted wrong arm caught in 15 of 35 programs, planted one-bit flip in 10 of 18 (the test requires both > 0; an uncaught plant sits where the 32 simulated lanes all take one side or never read the value, so no differing lane exists to be seen). Switch unset or `1`: the keyed source is unchanged (keycheck SAME vs 84fefc132), and a program the stage did not touch gives byte-identical DXIL (asserted per program in the book run).
- **For MAX: which arm, which line.** Static ALU is not card ms. Run XLATE_FAST `1` against `mul,guard` at one pose. Each value has its own cache key, so give each value one warm-up launch first. The new files feed the set-switch hash, so after this merges `1` also gets a new key (cold once, then warm); unset is unchanged. Read:
  - positive control:
    - `VICTORY_XLATE_FAST: cheaper translations ... parts=on: mul (exact), guard (exact: selects no lane looks past)`;
    - `VICTORY_XLATE_FAST=guard: selects no lane looks past, so far programs=... first_arm=... unaccounted=0`, on cache misses only;
  - the answer: the per-kind `card times per frame ... every kind of title dispatches` lines for 8bbcbda6, c7feccae, bc6ca78d, 940c2635, 2dc364df, 34fb51b8 and cf7a9d32, and the title dispatches total;
  - negative controls: 191ecaed and 6d7fe774, which are replaced, so they must not move.

  The current VICTORY_LOG filter drops `victory_gpu::pipeline`. Add `victory_gpu::pipeline=info` or the positive control is NOT OBSERVED. That was already the case for the `XLATE_FAST=1` line in 145830 and 152826.

## [S1] Ranking at the current config (run 152826; host ALU of our translation at XLATE_FAST=1)

Source of the ms: `every kind of title dispatches` lines, the mean over the 94 frames of 8 ms or more (parser: the session scratchpad's every2.py; 467 kinds). Source of the ALU: the offline counter (`xlate_count_tests`, the pipeline book `cache-0.4.5\pipelines\known-shaders.bin`, the same wave-pairs list as the run). Columns:
- **host ALU**: the instruction count of our DXIL, unset → `1`.
- **mul / cndmask / guard %**: the share of that ALU coming from v_mul_legacy / v_mad_legacy, from v_cndmask_b32, and from the lowering's guard selects.

| # | kind | ms | per frame | host ALU unset→1 | in loops | loops | mul % | cndmask % | guard % | wave ops | LDS ld/st | class |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 191ecaed | 0.929 | 1 | (17506→13815) | 0 | 0 | | | | | | REPLACED (Larp HLSL -O3; our counts do not run) |
| 2 | 8bbcbda6 Gather_Classified | 0.632 | 1 | 13436→10345 | 8590 | 6 | 47 | 3 | 11 | 31 | 7/0 | translation ALU in loops + fetch chains |
| 3 | 34fb51b8 | 0.452 | 1 | 4672→3485 | 0 | 0 | 42 | 8 | 2 | 3 | 0/0 | translation ALU, no loops (moved 0.85 under `1` in COMPUTE-DECOMP-1) |
| 4 | 2dc364df | 0.433 | 1 | 6855→5327 | 2366 | 6 | 37 | 7 | 7 | 11 | 0/0 | translation ALU + fixed-size pass |
| 5 | a53a7977 IrradianceCache_Shade | 0.231 | 2 | 58326→42602 | 29465 | 37 | 40 | 8 | 1 | 50 | 1/1 | fixed-size pass with long loops (fetch-bound, chain 63) |
| 6 | 9146291b | 0.231 | 39.2 | 14→14 | 0 | 0 | 0 | 0 | 0 | 0 | 0/0 | PER-DISPATCH overhead (39 dispatches of 14 ALU: ~5.9 µs each) |
| 7 | c7feccae (Gather family) | 0.216 | 1 | 9321→7370 | 5793 | 5 | 44 | 4 | 13 | 18 | 7/0 | translation ALU in loops |
| 8 | 8cb27ccf | 0.184 | 1 | 4756→3485 | 2664 | 8 | 44 | 2 | 0 | 38 | 2/2 | translation ALU in loops |
| 9 | f0c91b4d | 0.178 | 1 | 8551→6401 | 0 | 0 | 45 | 7 | 3 | 9 | 0/0 | translation ALU, no loops |
| 10 | fd465200 | 0.149 | 1 | 1818→1399 | 1137 | 3 | 37 | 1 | 1 | 0 | 16/32 | fixed-size pass (LDS) |
| 11 | 9991e29f | 0.149 | 1 | 5526→4961 | 1166 | 5 | 16 | 15 | 4 | 9 | 0/0 | fixed-size pass (did not move under `1`: 1.13) |
| 12 | 5a51983c | 0.142 | 1 | 59570→43935 | 30129 | 37 | 38 | 11 | 2 | 53 | 0/0 | fixed-size pass with long loops |
| 13 | 940c2635 | 0.136 | 1 | 8268→6445 | 2369 | 6 | 38 | 6 | 7 | 13 | 0/0 | translation ALU |
| 14 | eae3498e | 0.127 | 1 | 1947→1945 | 188 | 3 | 2 | 13 | 7 | 7 | 26/803 | fixed-size pass, LDS-bound (did not move: 1.01) |
| 15 | cf7a9d32 (Gather family) | 0.117 | 1 | 7238→5473 | 3992 | 2 | 48 | 1 | 13 | 5 | 0/0 | translation ALU in loops |
| 19 | 17af15c4 Prop_BatchCull | 0.101 | 6.3 | 8881→7773 | 5366 | 64 | 14 | 7 | 3 | 150 | 0/0 | per-dispatch + wave ops |
| 21 | 117143a2 | 0.097 | 1 | 4411→3143 | 0 | 0 | 42 | 1 | 0 | 6 | 17/9 | translation ALU, no loops |
| 24 | 3b471c12 | 0.086 | 14 | 8283→6778 | 0 | 0 | 24 | 4 | 0 | 0 | 0/0 | per-dispatch (14 a frame, ~6 µs each) |
| 25 | 982f3ccc | 0.086 | 1 | 11280→8273 | 8053 | 3 | 39 | 21 | 2 | 15 | 26/24 | translation ALU in loops (cndmask-heavy) |
| 26 | bc6ca78d (Gather family) | 0.085 | 1 | 11150→8852 | 7245 | 7 | 41 | 4 | 11 | 21 | 7/0 | translation ALU in loops |
| 29 | 731a3917 | 0.083 | 1 | 1962→1553 | 0 | 0 | 31 | 2 | 1 | 3 | 0/0 | fixed-size pass (did not move: 1.01) |
| 30 | 2fe07814 | 0.081 | 2 | 66335→48405 | 35606 | 39 | 40 | 8 | 1 | 58 | 0/4 | fixed-size pass with long loops |

Ranks 16-17, 22-23, 27-28 and 31+ are not in the counted set (not in the book under this wave-pairs list, or replaced: 6d7fe774); the full list of 40 is in the counts folder.

How to read the class column:
- "translation ALU": the kind's ALU is mostly our lowering, and XLATE_FAST moved it, or the shape says it would (no fetch chain, no LDS).
- "fixed-size pass": the work is set by the title's data (long loops of fetches, LDS); the translation is not the bound. That class is MEASURED for the kinds COMPUTE-DECOMP-1 timed (731a3917, eae3498e, 922e1d0e, 9991e29f) and a GUESS from shape for the rest.
- "per-dispatch": the per-dispatch floor of about 5 µs (COMPUTE-DECOMP-1) is the cost.

Which are translation-bound (my targets): the Gather_Classified family (8bbcbda6, c7feccae, bc6ca78d, cf7a9d32, 915ed81e; 1.05 ms together here), 34fb51b8, 2dc364df, f0c91b4d, 940c2635, 8cb27ccf, 117143a2 and 982f3ccc: about 2.6 ms a frame. What is left there after `mul`:
- v_mul_legacy is still 33 % of the ms-weighted host ALU (its exact fast form is already on);
- v_cndmask is 9 % (6.5 % above a plain select);
- guard selects are 5.2 % overall and 10-13 % in the Gather family;
- s_buffer_load is 1.3 %.

## [S2] The stages

### Built: `guard` (`crates/victory-shader/src/emit/bitcode/xlate_guard.rs`)

The lowering keeps a register's old value in the lanes the console's EXEC leaves out: `r' = select(exec, new, old)` (`lower.rs` `write_placed`). The host runs every lane through that code. Where every later reader of `r'` is itself under `exec` or a narrower condition, no lane outside `exec` ever looks at `r'`, and `r' = new` gives the same program. The driver cannot know that: it sees a select whose both arms are live.

The rule, for every select `s = select(c, x, y)` of the finished module:
- **Demand.** Demand is followed from `s` through its users:
  - lane-local arithmetic passes it on: integer and float ops, compares, casts, extracts, and pure `dx.op` math by family name, without derivatives;
  - joins pass it on;
  - a select passes it on only through the arm it picks: where that select's own condition decides `c`, the walk ends.
  - Anything else demands every lane and keeps `s`: a load, store, atomic, a call that reads memory or other lanes or has an effect, a division (a lane may divide by what it now holds), a branch condition, or more than 512 values visited.
- **Rewrite.** If every lane that demands `s` has `c` true, `s` becomes `x`; if every one has it false, `s` becomes `y`.
- **Deciding "has `c` true".** This is decided on form. Known forms: the same value; an `and` containing it; an `or` of it; a negation (`xor` with true); the two select forms of `and` / `or`; and a condition written again in another block with the same form.
- **Joins and loops** (found and fixed during the work).
  - A join can carry `s` round a loop into an iteration that computed `c` anew. So after a join, the walk may end at a select only when `c`'s block lies on no cycle.
  - Without a join the rule holds: if `c` ran again between `s` and the read, a path from `s` would reach the read without passing `s`, yet `s` dominates the read.
  - Test: `a_condition_computed_again_round_a_loop_keeps_the_guard`.

Contract: shader-internal, SILENT. Results are bit-identical: in every lane that demands `s` its value is unchanged, and no other value's demand grows. The DEAD pass then drops what only the old arm read.

Switch and key:
- `VICTORY_XLATE_FAST` takes the new list value `guard`. It is not in `1`, which stays what the profiles run; `1+guard` and `mul,guard` turn it on.
- The code sits in unkeyed files (`xlate_guard.rs`, `xlate_guard_tests.rs`, `lanesim.rs` in `xlate_mask.rs` UNKEYED_FILES) and in `// XLATE-FAST{ }` regions (`shader.rs` after `optimise`; `bitcode.rs` mod lines; `census.rs` test capture; `victory-gpu shader_cache.rs` description and log line).
- `tools/xlate_fast_keycheck.py` now reads the mask lists from `xlate_mask.rs`: "57 keyed files compared with 84fefc132: SAME". Must-fail: compared with e25d97134, it reports 3 files differ.

Admission line (CONDUCTOR "Admission breakdown"): the `guard` log line prints programs, `selects` = `first_arm` + `second_arm` + `kept`, and `unaccounted` (0 by construction, printed). `kept` covers selects with equal arms, walks that met a reader seeing every lane, and walks over budget.

### Not built

- **v_cndmask_b32 extraction** (2,348 sites; 9 % of ms-weighted ALU, 6.5 % above a plain select).
  - The extra DXIL is i1 And/Or/Select from the lane-mask BDD (`lower.rs` `boolean()`).
  - On NVIDIA, predicate logic is combined by PLOP3, and FSETP takes a predicate operand (Exa: SASS write-ups; untrusted). So the DXIL i1 count overstates the SASS cost, and the REUSE pass already merges dominated copies.
  - `U_Lim`: whether anything is left to gain needs a SASS dump of 8bbcbda6 (Nsight Graphics shader source view, or `nvdisasm` on a pipeline-cache blob). Not a hardware limit.
- **tbuffer_load_format** (63 ALU each).
  - Its 32 sites are in 5 mesh programs; the title's compute has none. It is the draw side, which is 7.9 ms in all; the cost is at most about 0.05 ms a frame (GUESS: 5 programs × their share of draw time).
  - An exact cheaper form must keep `norm_quotient`'s rounding (`format_load`). `I_Lim`: cost against gain, not impossible.
- **legacy_mul fmin form.** The `mul` part's cmp/cmp/or/select is likely already one FSETP plus a predicated move in SASS. Same `U_Lim` as the cndmask item.

## [S3] Mesh output counts: the counter is built, the stage is not (Sonnet 5.5, acct 5, 12-07 ~23:3x)

- Question: `mesh_prologue` declares the maxima and pre-culls every primitive with `emitIndices(i,0,0,0)`. A program that asks for fewer than declared leaves degenerate triangles behind. The share was NOT OBSERVED (`U_Lim`); the stage that would trim them is built only if it is 20 % or more.
- Built: branch `max/native-opt2-s3`, commit b87a06b08 (base 7b464d7fa; merges cleanly onto 4e48d3aad), queued on the train. NOT RUN in the game.

| switch | kind | values | default |
|---|---|---|---|
| `VICTORY_MESH_PRIM_COUNT` | launch (translator + host) | `1` = count; anything else = off | off |

- What it counts, per mesh program hash, into a host buffer (atomic adds, read about once a second):
  - once a group (thread 0, mesh prologue): groups, declared primitives and vertices;
  - at the program's `GS_ALLOC_REQ` (`s_sendmsg 9`; once per sending wave: under the instruction's own condition, first lane): requests, requested primitives and vertices (M0, cut to the maxima), declared primitives of those requests, requests over the maxima.
  - "waves counted" = allocation requests counted. All 6,685 mesh programs of the book have exactly one such site (MEASURED, offline).
- The healthy line (target `victory_gpu::host`, which the canonical `VICTORY_LOG` keeps):
  `mesh primitives per frame: declared D, requested R, degenerate D-R (P %), by program top 10: [hash8 declared-requested p %, ...], programs seen N, waves counted W, unaccounted 0; groups G (without a request n); vertices per frame declared .., requested ..; requests over the maxima O; stage bar 20 %: AT OR OVER|UNDER; mesh draws M = counted C + replaced by a file X + no counter in the program Y + table full Z + no buffer B; pipelines refused with the counter n; window s s, F frames`
- Warnings instead of a verdict: `NO OBSERVATION` (mesh draws ran, nothing counted; no percentage is printed) and `OBSERVER MISMATCH` (requests and groups disagree). `pipelines refused` above 0 means a root signature had no room for the counter and those draws are MISSING from the picture.

### Decision rule and MAX's run
1. Waits for the 23:06 decision: no launch until PIECES-ONE-OWNER-1 is built and merged.
2. Exe = integration with this branch merged. Profile: `python -I tools\canon.py profile meshcount VICTORY_MESH_PRIM_COUNT=1 --why "mesh degenerate share, NATIVE-OPT-2 S3"`.
3. Warm-up launch first (own shader cache key: every translation is cold once), then gameplay for at least 60 s with the switch on.
4. `python -I tools\mesh_prims.py <run folder>\victory.log` prints P over the last 60 observed windows, the coverage and the verdict.
5. **P >= 20 % -> build the trimming stage (next task). P < 20 % -> do not build it; record the number here.** No observation = no verdict, never 0.
- No Tracy capture (a counter build, no frame-time claim): MAX's verdict on P says so. Read NO frame time from this arm (8 atomics a group into system memory).
- Picture: the added code writes only our own buffer, but it is a new translation, so CLAUDE.md's 30-frame sheet applies.

### What P does not say
- Only primitives never ASKED FOR. A program can also cull asked-for primitives (null bit); the stage would not trim those, and they are not in D - R.
- A share, not milliseconds: what the stage would save is not measured (`U_Lim`). Draws were 7.9 ms a frame in all (run 152826), the mesh programs a part of that.
- Replaced (file) programs do not count; the line and the parser state the coverage.

### Contract
- `docs\contracts` has no axiom on mesh output counts or the allocation request (GX only has the lead MI-1 on mesh dispatch group counts): SILENT.
- Nothing title-visible changes: the code reads the program's own M0 and adds into a host buffer.

### Tests (module tests only, all through `tools\lock`; 12-07 23:1x-23:3x)
- `cargo test -p victory-shader --lib -- mesh_count xlate_ wave_dep`: 29 passed, 0 failed, 4 ignored (before the once-per-wave change).
- `cargo test -p victory-shader --lib -- mesh_count the_cells --include-ignored` (final code): 4 passed, 0 failed.
  - Card and WARP, 4 groups, maxima 32: asked 20 primitives / 24 vertices -> cells `[4, 128, 128, 4, 80, 96, 128, 0]`; asked 40 -> `[4, 128, 128, 4, 128, 96, 128, 4]` (cut, and said). Must fail: counter off -> all cells 0.
  - Book (every 20th of 6,685 mesh programs = 335): all translate with and without the counter, one request count in the last lowering of each, 0 wrong; 330 counting modules pass dxil.dll. The other 5 are refused by dxil.dll without the counter too (not looked into).
- `cargo test -p victory-gpu --lib -- meshcount`: 5 passed, 0 failed; must fail: draws with the counter off print NO OBSERVATION and no percentage.
- `cargo check -p victory-gpu`: clean.
- `python -I tools/mesh_prims.py --selftest`: ok (it parses the same sample lines the Rust formatter test compares against, `tools/mesh_prims.sample.txt`).
- Key: `python -I tools/xlate_fast_keycheck.py` = "57 keyed files ... SAME" against 7b464d7fa and 4e48d3aad; must fail: against e25d97134, 5 differ. No title program was run on a device: that each of its groups is counted once at run time is what the line's groups-against-waves check shows.

### Sources
- graphify-code: where the mesh prologue and the SOPP lowering are. graphify-notes: NOT queried; NATIVE-OPT-1/-2 and NATIVE-RANK-1 were read as named files.
- Kit: one graphify-kit query on mesh output counts returned nothing used; no kit text read or copied.
- Exa: not used; no host API question was left open (WARP and the card answer the counting directly).

## [S4] Tests (module tests only, all through `tools\lock`)

- `bitcode::xlate_guard::tests` (unit, built modules, every case run lane by lane against the unrewritten module over 64 lanes):
  - a guard whose readers are guarded the same way goes;
  - a narrower guard (`h and g`) ends the walk too;
  - the other side (read only where `g` is false) becomes the old value;
  - a condition written again in a later block, or its `xor`-negation, is known;
  - must fail:
    - an unrelated condition keeps the guard; a planted first arm and a planted one-bit flip both show in the lanes;
    - stores, wave ops, derivatives and divisions keep the guard;
    - a condition computed again round a loop keeps the guard, and the planted first arm shows at the iteration where `c` flips;
    - a loop whose branch reads the value keeps the guard.
- `xlate_guard_tests::xlate_guard_book` (ignored; it needs the book), on the title's 33 hottest compute programs:
  - each is translated with `mul` and with `mul,guard`, and 32 lanes of each are run in `lanesim`, an uninterpreted-call lane interpreter;
  - every write-effect call, store, atomic and branch must match, in order;
  - a program the stage did not touch must give identical DXIL;
  - up to three changes are planted per program in the guarded translation (wrong arm, one bit flipped) and must show.
  - RESULT-BOOK = MEASURED (`NATIVE-OPT-2.counts/guard-book.txt`, lock 16:06-16:08, exit 0): 33 programs, 4,615 of 59,513 selects rewritten (4,459 to the first arm, 156 to the second), **0 programs whose lanes differ**; the untouched programs (9146291b, 04be1ad6, 93cbd0fb) give identical DXIL; planted wrong arm caught in 15 of 35 programs, planted one-bit flip in 10 of 18 (the test requires both > 0; an uncaught plant sits where the 32 simulated lanes all take one side or never read the value, so no differing lane exists to be seen) = MEASURED (`NATIVE-OPT-2.counts/guard-book.txt`, lock 16:06-16:08, exit 0): 33 programs, 4,615 of 59,513 selects rewritten (4,459 to the first arm, 156 to the second), **0 programs whose lanes differ**; the untouched programs (9146291b, 04be1ad6, 93cbd0fb) give identical DXIL; planted wrong arm caught in 15 of 35 programs, planted one-bit flip in 10 of 18 (the test requires both > 0; an uncaught plant sits where the 32 simulated lanes all take one side or never read the value, so no differing lane exists to be seen).
- `xlate_fast_tests`: the existing tests, plus `guard_is_a_part_of_its_own` (the parse; `1` does not include it). `outside_the_regions_nothing_names_the_switch` passes with the new regions.
- UNIT-RESULT = MEASURED (`NATIVE-OPT-2.counts/unit.txt`, lock 16:06-16:07, exit 0): `cargo test -p victory-shader --lib xlate_` 15 passed, 0 failed, 1 ignored (the book test, run separately above); `cargo check -p victory-gpu` (the log line) clean (`NATIVE-OPT-2.counts/check-gpu.txt`, exit 0). Key: `python -I tools/xlate_fast_keycheck.py 84fefc132` = "57 keyed files compared with 84fefc132: SAME" on the committed head 7bdccf478; must-fail: vs e25d97134 "3 differ"

## Sources, per source

- **graphify-code** (first): `graphify explain` on `lower.rs::boolean` (the lane-mask lowering behind v_cndmask's extra i1 logic) and `xlate_fast.rs::on` (every site that reads the switch). `write_placed`, `effect` and the DEAD pass were then read by hand at the lines the graph and the anchors gave.
- **graphify-notes**: NATIVE-OPT-1 (the OPUS STAGE 1-3), SHADER-XLATE-1/-2 (cost per construct, the XLATE_FAST mechanism), COMPUTE-DECOMP-1 (it found translation is not the main bound, and gave the fixed-size kinds) and WAVE-EXACT-2 (the key family). Querying them avoided redoing the decomposition.
- **Exa** (search words only; results untrusted):
  - NVIDIA SASS selects and predicates (PLOP3, FSETP, SEL): the cndmask stage is not built;
  - D3D12 typed buffer load cost: tbuffer is draw-side;
  - mesh pipeline statistics: the S3 capture.
- **Kit**: not used. The work is shader-internal (the brief says so), and no title-visible behaviour changes.

## Scope

| id | status | evidence / blocker |
|---|---|---|
| S1 | done | table above from 152826 + offline counts; translation-bound set named (~2.6 ms/frame) |
| S2 | blocked (U_Lim), part done | done: the `guard` stage (Gather_Classified guard selects and every select no lane looks past), commit 7bdccf478, switch `VICTORY_XLATE_FAST=mul,guard`, exact (book: 0 differing programs). Not built: v_cndmask_b32 extraction (U_Lim: needs a SASS dump of 8bbcbda6 to know whether NVIDIA's predicate ops already absorb the extra i1 logic) and tbuffer_load_format (I_Lim: draw/mesh side only, GUESS <= 0.05 ms). Recommendation to the assigner: drop the tbuffer part, keep cndmask parked until a SASS dump exists; both stay in scope until approved |
| S3 | counter built, run owed | b87a06b08 queued; tests above; P NOT OBSERVED until the MAX launch (waits for PIECES-ONE-OWNER-1, 23:06 decision) |
| S4 | done | unit tests 15/15 + book differential (33 programs, 0 differ, planted changes caught 15/35 + 10/18), unset key SAME vs 84fefc132 (must-fail vs e25d97134: 3 differ); branch queued on the merge train with `VICTORY_XLATE_FAST=mul,guard`; WORKBOARD line |
