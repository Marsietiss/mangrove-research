# LARP-RC3-STACK-1: shader switches, cache key, OMM fix and mem-card switches onto rc3 (Opus 5.5, acct 7; no game launched)

Branch `perf/larp-rc3-stack` in W\larp-rc3, on perf/larp-play-rc3 **7e7a49b** (rc.3-test1 d0b5a76 + LARP_RT_COUNTS_VRAM default ON).
perf/larp-play-rc3 was not moved. There are four one-commit stages, listed below.

## 0. First lines (scope)
- All four branches are carried over: every named switch, with its tests and harness, at its default.
- **Exclusion APPROVED by MAX (20:5x, WORKBOARD): out of this task's scope; the user then asked for them, and they are now task LARP-RC3-COMBO-1.** `9b3d8db..8123e69` (the "32 commits") also holds the combo base perf/larp-shader was cut from (d541b16), and rc3 has none of it (`git cherry`):
  - DLSS Ray Reconstruction (dab82f2..e714409, 9 commits);
  - weather progression 19353fc (rc3 has its own weather fix, 58a568f/92add2a);
  - LARP_FRAME_RATE=uncap 78f981d;
  - LARP_AMORTIZE (c22147c..d541b16; rc3 already has LARP_CARD_TIMES_ALL/_TOP).

  The brief names none of them. The named shader commits touch only crates/larp-shader and apps/larp/src/translate.rs, and they need none of the combo commits (they cherry-picked with no conflict). Bringing them in would break "off = rc3 behaviour" wherever they act by default. Not carried over: **I_Lim** (a separate port, mainly RR's 1.8k lines and the clash with rc3's weather code), not a hardware limit. **Waiting for MAX's answer.**
- The two GPU tests held back while the user played (f16 every-f32, the occupancy harness) were run at 20:56-21:06 after the supervisor's restart, with no game up. All pass (sec. 5).

## 1. Commits (oldest first)
| stage | commit | source commits | conflicts and how they were resolved |
|---|---|---|---|
| 1 shader | `0247230` | 5c15623, b337370, 2cd49c8, 141406d, 8123e69 (perf/larp-shader) | No merge conflict. Compile clash: rc3's `emit/bitcode.rs` gained a `pub Module::float_k -> Option<f32>` (it reads through bitcasts). legacy.rs's private `float_k -> Option<u32>` (raw bits) is renamed `float_bits`, same body, so LEGACY_MUL_PROVE's rule is unchanged. |
| 2 cache key | `bf2359e` | 5310a87, e1cbe4c, 28daf86 (perf/larp-cache-key) | `crates/larp-gpu/src/shader_cache.rs`: both sides added tests at the end. Kept rc3's `scoped_rules_invalidation_preserves_unaffected_cache_entries` and appended `mod key_tests`. rc3's test passes `None, false` for the two arguments 5310a87 added to `cached()`. Off: `build_hash(false)` hashes the same bytes as before (converter v2). |
| 3 OMM | `1a734c4` | OMM-1 596cb52 a5c7512 6a5caed 532b7e6 7c45a74 122fb58 e0290a1 5eed996; OMM-2/3 712df10 800b0d9; OMM-4 a0cc3b0; OMM-5 cb8848e (perf/larp-omm-bake) | See the three resolutions below the table. |
| 4 mem-card | `d0ea2c3` | 2d5da90, 77183e8 (perf/larp-mem-card). 3dba4cc was skipped: it is already in 7e7a49b. | See the resolution and fix below the table. |

Stage 3 (OMM) resolutions:
- `apps/larp/build.rs` (rc3 rewrote the script): kept rc3's script and added `omm_variant();` after `replacements();`. Appended `omm_variant` and `copy_tree` as at cb8848e. `compile`, `dxc` and `modified` have the same signatures in rc3, and `6d7fe7745ab9c6d8.compute.hlsl` is unchanged between the bases.
- `crates/larp-gpu/src/draw.rs` (800b0d9): the source's context held LARP_AMORTIZE and RR (`observe_rr_dispatch`), which rc3 lacks. Took only `omm_bake`, `omm_unrecorded` and the Direct and Indirect hook calls.
- The counts readers and writer: see sec. 3.

Stage 4 (mem-card):
- `memcard.rs` merge: kept rc3's `on_by_default` and `rt_counts_vram` (ON). Added the source's `level`, `read`, `FeedDirect`, `feed_direct` and `heap_coalesce`. `NAMES` (cfg(test)) now lists 3.
- Warm-manifest `RUNTIME_ONLY` now has 18 entries (+2).
- `docs/environment-variables.md` has two new rows.
- Plus the FEED_DIRECT counter fix (sec. 4).

## 2. Switch table (all launch switches, read once)
| name | values | default | cache key |
|---|---|---|---|
| LARP_RT_COUNTS_VRAM | `0`/`off`/`false`/`no` = system memory; anything else = card memory the CPU maps (falls back to system memory, logged) | **ON** (7e7a49b, user 19:24) | runtime-only |
| LARP_F16_NATIVE | 0 / 1 / 2 | 0 | in SWITCHES |
| LARP_LEGACY_MUL_PROVE | 0 / 1 | 0 | in SWITCHES |
| LARP_XLATE_LOADS | 0 / wide / dom / all | 0 | in SWITCHES |
| LARP_MESH_LOOP | 0 / 1 | 0 | in SWITCHES (per-program only with CACHE_KEY_PER_SHADER) |
| LARP_SHADER_OPT | unset = every pass / 0 / bit mask | every pass (upstream's own, unchanged) | in SWITCHES + `shader_opt()` |
| LARP_CACHE_KEY_PER_SHADER | 0 / 1 / check | 0 (the key as before) | the key's mode |
| LARP_RT_OMM | 0 / 1 / 2 (+ _LEVEL, _MB, _BAKE_PRIMS) | 0 | n/a (micromap pipelines only when on) |
| LARP_FEED_DIRECT | 0 / 1 / 2 | 0 | runtime-only |
| LARP_HEAP_COALESCE | 0 / 1 | 0 (stays off, user 19:24) | runtime-only |

SWITCHES (larp-shader lib.rs) is rc3's four entries plus F16_NATIVE, LEGACY_MUL_PROVE, XLATE_LOADS and MESH_LOOP, exactly as on the source branches. This makes the shader cache cold once on the first launch of this exe, because `sources()` hashes the new files.

## 3. OMM with LARP_RT_COUNTS_VRAM ON
7e7a49b had dropped `counts_dword`, `counts_clear` and `COUNTS_IN_CARD`, because rc3 had no OMM. The OMM commits bring the reader and the writer back (`omm/link.rs`: `counts_clear(r.at + 4, 3)`, `finish_with(&rt::counts_dword)`, the instance counters). What changed:
- `COUNTS_IN_CARD` is restored as in 3dba4cc. `make_ready` sets it on `CountsRoute::CardMapped`, and `counts_clear` fences its write-combined zeros with `fence(SeqCst)`.
- The writer and the reader go through `clear_mapped` and `dword_mapped`. These are bounds-checked, overflow included.
- The GPU_UPLOAD buffer stays CPU-mapped on every route (`counts_buffer` returns the mapping), so the OMM mailbox at `OMM_AT_BYTES` and the result slots are read and cleared through it.

Reads are uncached on write-combined memory. They are slow per read but correct. OMM reads each result once, after its list was reset (cb8848e's `Flight`), so the card's writes have landed.

Tests:
- `rt::counts_route_tests::omm_clear_and_read_stay_in_range` (device-free; must-fail: out-of-range and overflowing clears and reads);
- the s1 device test `card_mapped_counts_read_fresh_on_the_card`, extended: on a GPU_UPLOAD+UAV buffer it clears through `clear_mapped(in_card=true)`, runs 4,096 atomics, and reads 4,096 through `dword_mapped` (sec. 5).

Unconditional with OMM off (as on the source branch, note LARP-OMM-5):
- the counts buffer is larger by the OMM dwords;
- `rt::Holds` carries an empty `twins` vec;
- `host::removal_data` appends an empty string.

None of these is title-visible. The shader-replace-omm folder is made by build.rs beside `target/shader-replace` and loaded only with LARP_RT_OMM. The cargo check warns about about 25 dead-code items in `omm/classify.rs`, `curve.rs` and `stats.rs`; that code was written "unused until wired" on the source branch.

## 4. LARP_FEED_DIRECT counter bug (found and fixed; the switch stays OFF)
Run b1910-memcard printed `written straight with submissions running 22173890.9 (0.000 MB)` under =1, where it must be 0.
- Cause (CODE, heapfeed.rs at 2d5da90): every count takes two slots (`direct_count`: pieces at `at`, bytes at `at + 1`), but `D_COPIED = 11` and `D_UNORDERED = 12` overlapped. `direct_count(D_COPIED, 0, bytes)` therefore added the **bytes copied** to D_UNORDERED's pieces. The 22.17 M "pieces" were ~22 MB a frame of copies, not straight writes, which is why the MB column read 0.000.
- The line's "copied as before ... MB copied" read slot 12 too, a sum of the copied bytes and the unordered count.
- Fix in stage 4: `D_COPIED = 12`, `D_UNORDERED = 14`, `D_PIECES = 16`, `DIRECT_SLOTS = 18`. Test `direct_counts_take_slots_of_their_own`; its must-fail case is the 2d5da90 layout.
- The line prints only with the switch on, so off is untouched.
- The other finding of b1910 stands: FEED_DIRECT=1 was ineffective, with 52.6 of 16,099 pieces a frame written straight. This is **I_Lim**: copies over the pages are not landed yet (`a copy over it unlanded` 14,914). It stays OFF.

## 5. Tests (through tools\lock; logs in W\builds\larp-rc3-stack\)
All of these went through `tools\lock`. The printed lines are copied as they appeared.

**Module and unit tests** (`test1.log`, `cargo test -p larp-shader -p larp-gpu --lib`):
- larp-gpu: `test result: ok. 590 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out`. This covers rc3's own tests plus the moved ones:
  - omm:: 81 of 81 (the source's 81 module tests);
  - rt:: 10;
  - memcard:: 3;
  - heapfeed:: 6;
  - heapmirror:: 9;
  - pipeline::manifest 11;
  - shader_cache:: 5, including `key_tests`;
  - the new `omm_clear_and_read_stay_in_range` and `direct_counts_take_slots_of_their_own`.
- larp-shader: `test result: FAILED. 129 passed; 1 failed; 10 ignored`. The one failure is `emit::lower::rayquery::tests::ray_valid_clamps_negative_tmin_and_rejects_nan_or_negative_tmax_on_gpu` (`hardware/positive_denorm_tmin_zero_tmax: valid ray got out-of-range clamped tmin 0x1`).
  - **rc3 alone fails it the same way.** Base worktree at 7e7a49b, `test-base-rayquery.log`: `test result: FAILED. 3 passed; 1 failed`, same panic.
  - So it is not new. It is upstream's f6cfbcc test of denormal TMin on this card, and the stack does not touch rayquery.
  - Everything that moved passes: xcost 21 (including every `*_off_is_byte_identical`, the planted rules, and the `gpu::` device forms), mesh_loop 5, cache_key 4.

**Device and ignored tests:**
- `rt::counts_route_tests::card_mapped_counts_read_fresh_on_the_card`, extended to run counts_clear/counts_dword on GPU_UPLOAD (`test-device-counts.log`): `test result: ok. 1 passed; 0 failed`.
- `equiv_replacement_writes_what_the_translation_writes`, the 915ed81e joined form on the 5080 (`test-equiv-joined.log`), passed. It printed:
  - `compared 10 written views, 1441792 bytes, 0 racing texels left out; 19 texels differ within 4 last places (largest 2)`;
  - the planted wrong copy was caught (512 texels);
  - `translation 247.57 us, replacement 254.70 us (0.97x)`;
  - `test result: ok. 1 passed`.
- Release run of `cache_key key_tests mesh_loop xcost::tests` with the book included (`test-cachekey-release.log`): larp-gpu `ok. 4 passed`; larp-shader `ok. 10 passed; 0 failed`.
- The whole-book test again, with `--nocapture` (`test-cachekey-book.log`, a copy of `created-shaders.bin`, 6 jobs), printed:
  `cache key book: 19087 programs (6 jobs, 326.9 s wall for both passes); LARP_MESH_LOOP admitted 6694 + undecided 0 (in the key: per-program key misses on turning it on 6694, the key as before 19087), left out 12393 (12393 the same off and on, 0 violations), unaccounted 0; planted caught 6689 (admitted and changed), admitted the same 5; looped 6689 left 5 by the pass; not translated off 9; translation thread-s: whole book off 979.8 (the key as before), admitted on 26.9 (the per-program key), as wall at 6 jobs 163.3 s vs 4.5 s; the admission over the book 0.95 thread-s`
  - Then: `test result: ok. 1 passed`. These are the same counts as on the source branch.

**Whole-book identity, switches off vs the 7e7a49b exe** (`ident.log`, `book-identity.sh`):
- Method: `larp translate <known-shaders copy> --list --jobs 6`, with `LARP_SHADER_REPLACE=0` and `LARP_EMIT_DUMP`, run once with `builds\larp-rc3-play\bin\larp.exe` and once with this exe. Every new switch was unset.
- Printed: `book identity: base 19095 programs, stack 19095, only base 0, only stack 0, compared 19095, differ 0`.
- **The off DXIL is byte-identical to rc3+RT_COUNTS_VRAM for every program.**

**cargo check** (`check2.log`, `--tests`, larp-gpu, larp-shader, larp): 0 errors. 25 warnings, all dead code in omm/ (sec. 3).

**GPU tests run after the restart** (20:56-21:06, no game up, through tools\lock; the test binary is the stack's, 140 tests):
- `f16_forms_on_the_hardware_for_every_f32`, every f32 on the 5080 (`test-f16-allf32.log`): `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 180.66s`.
- `occ_mesh_equivalence`, LARP-SHADER-2's harness-6 inputs (`builds\larp-shader-2\data\occ-ms.jobs`, `LARP_OCC_SEEDS=24 LARP_OCC_MAGIC=00CDFFFF`; `test-occ-mesh-equiv.log`). It printed `mesh loop equivalence: 34 counted (13 on a seed past 0; 4421647 output dwords other than zero compared), 34 same as off, planted caught in 34, 0 blank (not counted), 0 not run or not looped`, then `test result: ok. 1 passed; 0 failed`. These are the same counts as at 8123e69 (equiv-mloop-8.log).
- `occ_programs`, the occupancy harness over 59 programs (`occ.jobs`, `LARP_OCC_SECS=1`; `test-occ-programs.log`): `test result: ok. 1 passed; 0 failed`.
- The same harness as an A/B, `LARP_OCC_AB=f16=1` (`test-occ-ab-f16.log`): it printed `ab f16=1: jobs the switch reaches 18, jobs it leaves byte-identical 41`, then `test result: ok. 1 passed; 0 failed`.

## 6. Exe
`W\builds\larp-rc3-stack\bin\larp.exe`, sha256 **`ce411f1a1f9871668f56690b0d155065bd595a1913c4a29e2107524e58e2e6f9`**, 18,962,432 bytes.
- Built 20:34 with `cargo build --release -p larp` (LARP-RC3-PLAY-1's command, from upstream CI) from d0ea2c3: `Finished release profile [optimized + debuginfo] in 51.95s` (`release.log`).
- pdb sha256: `e420d913f486ec610dd88137f7eac1aa45ef2d71148db6ab6223e640e091b0fd`.
- `SHA256SUMS.txt` and `larp.exe.sha256` sit beside the exe.
- The switch names are present in the exe as strings.
- MAX installed it at 20:5x as Desktop\Larp131\Larp\bin\larp.exe.
- The `target\shader-replace-omm\` folder (LARP_RT_OMM) is made by build.rs in W\larp-rc3\target. Copy it beside the exe only for an OMM launch.

## 7. Sources, and what each answered
- **graphify-larp** (first call; the graph is `docs/graph/larp-rc2`, older than rc3): no nodes for counts_dword, counts_clear or omm, as LARP-RC3-PLAY-1 and LARP-OMM-5 also found. rc3's code was therefore read by name: rt.rs, memcard.rs, shader_cache.rs, build.rs, draw.rs, heapfeed.rs.
- **graphify-notes**: LARP-RC3-PLAY-1 (what 7e7a49b dropped and why), LARP-SHADER-1/2 (switches, tests, harness), LARP-CACHE-KEY-1 (book test), LARP-OMM-4/5 (the fix and its 81 module tests), LARP-MEM-CARD-2 plus WORKBOARD b1910 (the FEED_DIRECT counter).
- **graphify-kit**: SILENT. No contract question came up. Everything here is host-side: translation, cache key, host D3D12 structures and memory routes. LARP-SHADER-1 already recorded the shader switches as GX SILENT.
- **git**: `git cherry` against 7e7a49b for all four ranges, `git show --stat` and `-w` diffs of every source commit, and conflict diffs.
- **Not used**: Exa (no web question); `logs\prof\20261208-121013-...` (the other emulator).

## 8. For MAX (EXPERIMENT, not run here)
1. Launch this exe with every new switch unset: it must match the 7e7a49b exe's frame and card times and its picture (the 30-frame sheet). Expect one cold shader-cache translation on the first launch (`sources()` changed).
2. Launch `LARP_MESH_LOOP=1 LARP_XLATE_LOADS=dom LARP_F16_NATIVE=1` with `LARP_CARD_TIMES=1 LARP_CARD_TIMES_ALL=1` and compare card time at matched draws. MESH_LOOP recompiles about 19.4k pipelines (~8-11 min). Add `LARP_CACHE_KEY_PER_SHADER=1` to save ~1.3-2 min of that, and do so on both arms so that they stay comparable.
