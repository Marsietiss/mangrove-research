# VOLFOG-REWRITE-1: exact native rewrite of the volumetric fog compute programs (branch hand-back)

Agent: VOLFOG-REWRITE-1 (qwen4-max), 2026-12-10 17:3x-18:1x (resume of 581162df). Worktree `W\larp-volfog`, branch `perf/larp-volfog` from c9f4408, now merged with DC-NATIVE-1's framework. No game launch. Cargo only through `tools\lock`.
Labels: MEASURED / CODE / KIT / EXA / READ / GUESS. Limits: H_Lim / I_Lim / U_Lim.
User 18:07 LIFTED research confidentiality (mangrove-research public; research notes/numbers may be shared). Still in force: no kit (GDKX) text/files/paths published, no personal data/credentials/local paths, no game files/exes. This hand-back is a local branch (no push asked by the task).

## 0. First lines — status against the brief (HARD RULE: nothing dropped from scope)

**The enabling tool is COMPLETE and VERIFIED, the framework is merged, the differential harness is PROVEN on the 5080, and the replace-files + switch mechanism is built. The SPEED WIN is NOT achieved: the no-marks route gives equality but is 0.92x (slower), and the identified speed lever changes title-visible edge semantics (needs a decision). Every brief item stays in scope; the open parts are labelled below with evidence.**

1. **DONE / MEASURED — the abbreviated-bitcode parser is finished** (the I_Lim item 3 of the previous session). Fixed against LLVM `BitstreamReader.cpp` / `BitcodeReader.cpp` (llvmorg-3.7.0): abbrev id is FIXED-width (not VBR); DEFINE_ABBREV=2, UNABBREV=3, user abbrevs from 4; an Array op + its element are TWO operand infos (element has its own is_literal bit); char6 map `[a-zA-Z0-9._]`; BLOCKINFO globals seed each block; LLVM 3.7 metadata codes KIND=6/NODE=3/NAME=4, instruction attachments = METADATA_ATTACHMENT=11 in block 16 (odd `[inst,(kind,node)*]`, even function attachment, NO count). Commit 4da5e95.
2. **DONE / MEASURED — the DXBC container digest is the NON-STANDARD MD5** D3D12 checks (`emit/container.rs hash()`: bit count `len<<3` FIRST, `(len<<1)|1` LAST in the tail). The previous tool used `hashlib.md5` (standard padding) → every re-serialized container was rejected by `CreateComputeShader` ("corrupt or unrecognized format") though `dxc -dumpbin` accepted it. Ported exactly; `container_hash` reproduces the original dxc digest byte for byte. Commit 95b39c6. **This was the real blocker, not the parser alone.**
3. **DONE / MEASURED — the strip route is proven on the 5080** (915ed81e, the Gather_Classified twin): `dxc -Gis` compile → strip 982 `!dx.precise` pairs → valid DXIL (dumpbin exit 0), **0 precise + 0 fast marks = the translation's exact profile**, instruction count identical (8615). The equiv harness PASSES: **19 texels differ within 2 ulp (tolerance 4), planted wrong replacement caught (512 texels)**. Evidence: sec. 3, `builds/larp-volfog/equiv915.log`.
4. **DONE / CODE — the mechanism is built**: `shaders/replace-volfog/` (the fog HLSL), `apps/larp/build.rs volfog_replacements()` compiles it `-Gis` then strips via the tool, `shader_replace.rs` loads it gated by `LARP_VOLFOG_NATIVE=1` (default off = unchanged path; identity/cache-key includes the switch; tests added). The framework merge (DC-NATIVE-1 native.rs) is in (ba03c66).
5. **OPEN / I_Lim — THE SPEED WIN.** The no-marks route is **0.92x (241.6 vs 221.8 us)**, NOT faster. Stripping precise did NOT change the speed (the -Gis form was 0.93x; stripped 0.92x). SHADER-1's "precise blocks fusion → 0.93x" hypothesis is **not the speed cause** (MEASURED: removing all 982 precise marks left the time unchanged). The hoisted forms stripped are also slower (hoisted-lds 0.91x, hoisted-reg 0.84x). The 1:1 HLSL port (decompiled FROM the translation) inherits the translation's overhead and is inherently ~9% slower than the translator's optimized output. Evidence: sec. 4.
6. **OPEN / I_Lim + a DECISION for MAX — the identified speed lever.** XLATE-COST-1 (MEASURED): the gather twins carry **477 legacy-multiply zero guards = 21% of host instructions**, + 316 bounds clamps + 158 handle ops. A native PC shader uses plain mul/max/min (the legacy 0×x=0 rule and -0 fixups are console-only conventions). Removing them is the concrete ~20% instruction lever. BUT it changes title-visible edge semantics (0×Inf/NaN, -0): the translation keeps the guards, so a guard-free replacement is NOT bit-equal in those cases. The synthetic [0,1) equiv test does NOT exercise them (a vacuous pass — forbidden by the reachability rule). Doing it right needs (a) a witness test with 0×Inf inputs showing the difference, (b) the user's sign-off that the edge change is acceptable (contracts: title-visible change needs sign-off). **Not done; needs MAX/user decision.** The equality-preserving alternative is tile-coherent load hoisting (cut the per-step descriptor/constant reloads → latency), which SHADER-1's uniform hoist did not capture; not built (I_Lim, substantial).
7. **OPEN / I_Lim — the other 6 programs** (6697dff1, 776d835d, 57724872, 9938c251, cf7a9d32, 0908c3a8) and the family derivation (87df9971 class 19, 776d835d class 18 from the 915ed81e class-3 template): containers for 6697dff1/57724872/9938c251/cf7a9d32/0908c3a8 are in `builds/larp-shader-2/occ/in/`; 87df9971/776d835d must be extracted from the book. Each needs the same route (and the same speed lever). Not built.
8. **OPEN / I_Lim — in-game `check` mode** (run both, compare on card, count differing texels with a positive control): the offline equiv harness IS the differential proof; the runtime check mode for fog TEXTURE outputs needs DC-NATIVE-1's native.rs extended past its MatMul typed-buffer contract (fog has samplers s0-s7, two tables, 3-D UAV targets). The basic replacement uses the brief's replace-folder mechanism (proven interface); native.rs per-dispatch check mode is the richer open enhancement.
9. **No H_Lim anywhere.** The fog programs run on the 5080; the cost is translation shape + occupancy/latency (READ XLATE-COST-1: SM issue 18%), I_Lim/U_Lim.

**Why this is not a finished delivery:** the brief's goal is replacements FASTER than the translation. The mechanism + equality are delivered and proven; the speed win is open (item 5/6) pending the guard-lever decision or the load-hoist work. This is reported, not hidden.

## 1. The program set (MEASURED census m1135-ma, listed before any rewrite)

| hash | name | ms/frame | family |
|---|---|---:|---|
| 87df99711607dd60 | CS_Gather_Classified_19 | 0.9735 | Gather_Classified (255b235d) — FIRST |
| 6697dff15287e544 | CS_GatherRaymarchedLocalLightsClassified16 | 0.2210 | 0f05597d |
| 776d835da5ffa646 | CS_Gather_Classified_18 | 0.1510 | Gather_Classified |
| 577248728544d74b | CS_ApplyCombinedDeferred | 0.0710 | 1e5750b4 |
| 9938c251a313fe28 | CS_SkyRadianceCache | 0.0700 | 6349d88b |
| cf7a9d328289d2a8 | CS_SkyRadianceCache_Camera_Gather | 0.0690 | 8421f5b6 |
| 0908c3a85098c08c | CS_CloudDensityField | 0.0500 | 3821bb39 |
| 915ed81ea580a276 | CS_Gather_Classified_3 | 0.60 when present | Gather_Classified twin (the proven one) |

Sum present ≥0.05 ≈ 1.606 ms. The Gather_Classified family (0..31) shares one source; twins differ only in the class constant (XLATE-COST-1: identical 3614 console / 9144 host instr). 7c1419b5 (class 4) is the proven template in `shaders/replace/`.
**CPU readbacks (must stay exact, KIT LD-A2/A3):** 5aaa5696 / 13698681 — NOT rewrite targets; their inputs must keep updating. The rewrite changes only the gather targets, not what the readbacks read (the readback programs are untouched).

## 2. The enabler (DONE, VERIFIED) — `tools/volfog_dxil.py`

LLVM 3.7 bitcode parser/serialiser + DXBC container rebuild + `dx.precise` strip. Commands `marks`, `roundtrip`, `strip`, `records`.
- **Parser** handles BOTH the translator's unabbreviated form AND dxc's defined-abbreviation form (BLOCKINFO globals, char6, array/blob flatten). Fixed against the LLVM source (sec. 0.1).
- **Container digest** = the non-standard MD5 D3D12 checks (sec. 0.2). `container_hash` matches the original dxc digest byte for byte (MEASURED `45508f53...`).
- VERIFIED: translation round-trip BYTE-IDENTICAL (75164 B); dxc -Gis form round-trips to VALID DXIL; strip removes exactly 982 precise pairs, dumpbin exit 0, 0 precise + 0 fast, 8615 instr identical.

## 3. The differential proof (MEASURED on the 5080, 915ed81e)

`emit::equiv_tests::equiv_replacement_writes_what_the_translation_writes` (the reusable SHADER-1 harness), 4096 groups, median of 5×64, tolerance `LARP_EQUIV_ULP=4`:
- translation wrote 27046 texels of 90112; 0 racing texels over 4 runs.
- **replacement (stripped joined): 19 texels differ within 4 ulp, largest 2** (the translation fuses mul+add where the port has two roundings; SHADER-1's same 19).
- **planted (one constant changed, stripped): 512 texels differ → CAUGHT** (the comparison sees the outputs).
- card time: translation 221.83 us, replacement 241.63 us (**0.92x**).
Log: `builds/larp-volfog/equiv915.log`. The planted DXIL is the joined HLSL with one constant changed, compiled -Gis + stripped (same route).

## 4. The speed finding (MEASURED — the headline)

| form (915ed81e, 4096 groups) | card us | vs translation |
|---|---:|---:|
| translation | 221.8 | 1.00x |
| joined, -Gis (precise) | 241.6 | 0.93x (SHADER-1) |
| **joined, stripped (no marks)** | **241.6** | **0.92x** |
| hoisted-lds, stripped | 243.8 | 0.91x |
| hoisted-reg, stripped | 266.6 | 0.84x |

**Stripping precise did not change the speed.** The no-marks route gives the translation's mark profile and equality, but the 1:1 HLSL port is ~9% slower because it inherits the translation's overhead (decompiled from it) and lacks the translator's clean-up scheduling. The card is latency/occupancy-bound (XLATE-COST-1: SM issue 18%, warps in flight 12%), so ALU-mark freedom alone does not help.
**The lever (XLATE-COST-1 MEASURED):** 477 legacy-mul guards (21% of instr) + 316 clamps + 158 handle ops. A native PC shader drops the console-only legacy/-0 conventions. Removing the guards is the concrete ~20% lever but changes 0×Inf/NaN/-0 edge semantics → needs a witness test + user sign-off (sec. 0.6). The equality-preserving route is tile-coherent load hoisting (cut per-step reloads), not yet built.

## 5. Switch table (DELIVERED)

| switch | values | default | kind | what |
|---|---|---|---|---|
| `LARP_VOLFOG_NATIVE` | 0 / 1 / on | 0 (= exactly today's path) | launch (read once) | 1: `shader_replace` also loads `shader-replace-volfog` (the fog native replacements, built -Gis + precise-stripped). The fog hashes override the translation by hash. `check` is NOT a runtime value of this loader — the differential is the offline equiv harness (sec. 3); runtime check mode is open (sec. 0.8). |

Off: `volfog_on()` false, `open()` unchanged, identity unchanged → byte-identical recorded commands (the exe bytes differ by the module + the built fog folder). Cache key: `identity()` hashes `volfog_on()` + the fog folder identity, so a switch change rebuilds pipelines. Tests: `volfog_switch_is_off_by_default_and_only_one_or_on_turns_it_on` (must-fail: an off value read as on), `volfog_folder_is_looked_for_beside_the_exe_then_in_the_build_tree`.
**Recommendation for the combined build:** the delivered fog replacement is EQUAL but 0.92x (slower) offline. Do NOT enable `LARP_VOLFOG_NATIVE=1` for speed until the guard lever (sec. 0.6) is resolved; the switch + mechanism exist so the A/B can confirm the offline finding in game and so the faster form drops in once built. Default off is safe.

## 6. Mechanism delivered (CODE)

- `shaders/replace-volfog/915ed81ea580a276.compute.hlsl` (the joined form, SHADER-1's decompile+restore+join) + `view_heap_layout.hlsli`.
- `apps/larp/build.rs volfog_replacements()`: compiles each `-O3 -Gis` for heaps 1000000/2097152, then `python -I tools/volfog_dxil.py strip` in place → `target/shader-replace-volfog/`. Non-fatal (dxc/python failure leaves the file out → translation runs).
- `crates/larp-gpu/src/shader_replace.rs`: `volfog_on()`/`volfog_folder()`/`volfog_candidates()`, `open()` merges the fog folder when on, `identity()` includes it. The fog DXIL binds the translation's interface (proven by the equiv harness, which uses the translation's root signature).
- Framework merge: DC-NATIVE-1 `native.rs` + draw.rs hook + build.rs natives + f8425d3c pilot/tests (ba03c66). DC-NATIVE-2 owns GI/probe/cascades — untouched.

## 7. Open items (in scope, labelled) — for MAX

- **Speed win (I_Lim + decision):** guard removal (21% lever) needs a 0×Inf witness test + user sign-off for the title-visible edge change; OR tile-coherent load hoist (equality-preserving, substantial). Ask MAX which route.
- **Family + other 6 programs (I_Lim):** derive 87df9971/776d835d from the class-3 template (class constant); extract their containers from the book; the other 5 programs each need disasm→restore→native HLSL→strip→equiv. The route + mechanism are proven; the per-program work remains.
- **Runtime check mode (I_Lim):** extend native.rs past the MatMul typed-buffer contract to fog textures/samplers/two-tables + a texture compare scratch.
- **Registers/occupancy (U_Lim):** offline cannot measure; `ngfx_classify.py` on MAX's capture decides whether the port's gap is occupancy.

## 8. Sources — what each answered

- **graphify-larp** (rc2 snapshot, lines re-checked in larp-volfog): `shader_replace.rs` loader (apply L992 / interface L837 / load L742 / identity / open / candidates / file), callers `pipeline.rs:181 apply`, `manifest.rs:462 identity` (the cache key — confirmed the fog identity merge is safe), `emit/bitcode.rs` Writer (emit(3,width) fixed abbrev id, enter/exit/record — the authority for the parser fix), `emit/container.rs build()/hash()` (the non-standard MD5), `dxil.rs` (the DXIL part header layout: size@4, bitcode offset@16, bitcode size@20). Answered: the replace mechanism, the writer format, the container digest, the header.
- **graphify-notes**: LARP-SHADER-1 (the -Gis lesson, equiv harness, joined/hoisted forms, the 19-texel 2-ulp equality), LARP-XLATE-COST-1 (the gather twins 3614→9144, **477 legacy guards 21%**, 316 clamps, 158 handle ops; SM issue 18% latency-bound; the clean-up passes already cut 42%), LARP-RQ-CARD-1 C6 (the DXIL route, GUESS -0.2..-0.5), DC-NATIVE-1 (the accepted native.rs framework, MatMul 7.6x, "change the memory access not just re-express ops"), DC-ARCH-1 sec 2c/4 (readbacks LD-A2/A3, approximate reuse is THEIRS). Answered: prior results, the program semantics, the speed lever, the framework.
- **graphify-kit**: queried for LD-A2/A3 readback rules; the kit graph returned general GPU/perf pages, SILENT on the fog readback rounding (the readback programs are untouched targets; their inputs stay exact because the rewrite changes only the gather targets). The contracts LD-A2/A3 are in `docs/contracts/` (own words).
- **Exa/web**: WebFetch of the LLVM source (raw.githubusercontent.com llvm-project BitstreamReader.cpp/.h, BitcodeReader.cpp, LLVMBitCodes.h @ llvmorg-3.7.0) — the authoritative abbrev format, char6 map, metadata/function codes, METADATA_ATTACHMENT format. (Exa MCP down per AGENTS.md; WebFetch used.) Answered: the exact bitcode format the parser needed.
- **MEASURED this session**: the parser fixes (round-trip identity, dxc parse), the container digest match, the strip (982 removed, valid DXIL, 0 marks), the equiv differential (19 texels ≤2 ulp, planted 512, timing 0.92x), the hoisted-form timing.