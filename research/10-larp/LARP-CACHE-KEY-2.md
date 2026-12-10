# LARP-CACHE-KEY-2: a shader cache key that follows only the code a translation runs

Status 00:2x 12-10: DONE. Branch `perf/larp-cache-key2` (W\larp-cache-key2, from fd625b3 = the user's play build): **53253e4**.
Exe W\builds\larp-cache-key2\bin\larp.exe sha256 `7fac6c27d1ca6ec7f3b34e4b2a27dbf4d53a3fcb16c86116c1b3e5548f7685fd`
(pdb `c785c5557569bc1a4e076e4689961ef47a8b8a36a144aee0f41e6706e1bdb04c`; SHA256SUMS.txt beside them). Not game-run (agents never launch).
Switch: `LARP_CACHE_KEY_STABLE` (launch, read once): unset/1/on = new key (DEFAULT, test (b) passes); 0/off = the formula as before.
Nothing pushed or posted.

## 0. Why a new exe re-translated: MEASURED, and it is not "every new exe"
From the 22 Larp logs of 12-08/09 (%USERPROFILE%\Desktop\Larp\logs, end-of-load line `pipelines: every queued one is made`):

| log | exe | cache hits / misses | translating_s |
|---|---|---|---|
| larp120-ab / -omm / -pix | larp-120.exe | 19,533 / 0 | 103 / 101 / 101 |
| larpomm2, larpomm3(-off) | larp-omm2.exe, larp-omm3.exe (new exes) | 19,533 / 0 | 39-86 |
| b1709-0warm | larp-ls2.exe (W\larp-cache-key, 28daf86) | **0 / 19,533** | 1,288 |
| b1709-1off, 4ommoff, 5ommon, 6native | same exe | 19,533 / 0 | 55-116 |
| b1709-2loop | same exe, LARP_MESH_LOOP=1 (switch in key, by design) | 0 / 19,533 | 1,280 |
| b1900-memcard | larp-memcard.exe (W\larp-mem-card, 77183e8) | **0 / 19,533** | 1,292 |
| b1910-memcard, b1925-omm5on/off | larp-memcard, larp-omm5.exe (new exe) | 19,533 / 0 | 55-100 |

New exes whose translator code was the same HIT fully (omm2, omm3, omm5). The two full misses are branch hops where the
key's inputs really differed. Replaying the key over git (sha256 proxy of the same inputs, `keyhist2.py` in the session scratchpad):

```
== our rc3 stack, in build order
7e7a49b legacy 04ec3b210694       stable fe2a36b72231
0247230 legacy 3ff148ac5b65 MISS  stable c7edf537747c MISS   (F16_NATIVE/LEGACY_MUL/XLATE_LOADS/MESH_LOOP code)
bf2359e legacy 75e362a32e91 MISS  stable 87c479cdc33d MISS   (LARP-CACHE-KEY-1: lower.rs, mod.rs, xcost.rs + tests + shader_cache.rs)
1a734c4 .. fd625b3 (OMM, heapfeed, RR, weather, FRAME_RATE, AMORTIZE): legacy and stable both unchanged
== the 12-09 run order of exes
5eed996 legacy 0c3f3c6043ae       stable 412a80b67c1c          (omm3)
8123e69 legacy 5b511824bcb9 MISS  stable 1e970b5f8e57 MISS
28daf86 legacy dd8827f024e0 MISS  stable d24730ba53c7 MISS     (ls2 = b1709-0warm)
77183e8 legacy 5b511824bcb9 MISS  stable 1e970b5f8e57 MISS     (memcard = b1900)
cb8848e legacy 750e29b12f7c MISS  stable 5ff0c98d7da6 MISS     (omm5; hit in the log: that key was cached by larp-120/omm-bake)
```
What changed the key between 8123e69 and 28daf86 (legacy inputs): emit/buffer_tests.rs, emit/cache_key_tests.rs (TESTS),
larp-gpu shader_cache.rs (437 lines: key modes, counters, report, tests), lib.rs, and translator code emit/lower.rs, emit/mod.rs, emit/xcost.rs.
- No exe hash, timestamp or git hash is in the translation key (rc3 already hashes sources, #3099/#3683/#3875). The exe-keyed
  part is the WARM MANIFEST (`pipeline/manifest.rs` Parts::exe = BLAKE3 of larp.exe): every new exe threw it away (the rc3
  note's "keyed to the exe"). Driver blobs were NOT exe-keyed: name = kind + root signature + DXIL + state, folder = adapter +
  driver + PIX (`pipeline/blobs.rs`).
- Over-broad inputs found (legacy key): 3 test-only modules in `sources()` (xcost_tests, cache_key_tests, equiv_tests; occ_tests
  was in no list, so `tests/sources.rs` could not have passed), and the WHOLE of shader_cache.rs (counters, report, tests).
- Line endings: checked, NOT a cause here (`.gitattributes` eol=lf for these files; every worktree LF). Normalised anyway.
- Honest remainder (I_Lim): a build that edits translator code whose output happens to be identical (KEY-1's refactor of
  lower.rs/mod.rs/xcost.rs) still misses: equality of output is unknown without translating. Routes: switch-gated code as a
  switched source (done for legacy.rs, below); more marked regions; a verify-and-adopt mode (translate a sample, compare with
  the old key's entries). The 19,408 driver compiles of b1709-2loop are real new DXIL (I_Lim: the driver must compile it).

## 1. What changed (53253e4)
- larp-shader `translator_digest()` = BLAKE3 over `sources()`, each `key_text()` (CR dropped; inline `#[cfg(test)]` /
  `#[cfg(all(test,..))] mod x {..}` dropped), tag `...key text v1`. Test modules moved to `aux_sources()` (+occ_tests).
- `switched_sources()`: `emit/bitcode/legacy.rs` (reached only by `prove_legacy_muls()` under `xcost::legacy_mul_prove()`):
  its name and on/off are in the digest, its text only when the switch runs it (VIctory's "code of switched-off features left out").
- larp-gpu shader_cache: stable key = `code_identity(translator_digest, keyed region)`: only the marked part of the file
  (`// CACHE-KEY{` .. `}`: host_shader, translation, Translate/Converter, VERSION, KEYED, cached, encode/decode, MAGIC, STAGES)
  enters. Settings, host facts (view limits, wave32, float bits, NVIDIA), SWITCHES values, shader_opt, rules by hash, per-program
  key: unchanged. Log line at first use: `shader cache: the translator's identity in the key (LARP_CACHE_KEY_STABLE...) stable=true translator=<hex> entry_code=<hex>`.
- Warm manifest (stable on): `Parts::exe` = `code_part(LARP_DESCRIPTION_CODE, translator_digest)`; `LARP_DESCRIPTION_CODE` from
  larp-gpu build.rs = BLAKE3 of larp-gpu, larp-shader, larp-pipeline, larp-core, larp-formats, larp-tracy (all files but tests/,
  key_text'd), Cargo.lock, Cargo.toml, rust-toolchain.toml, shaders/omm, PROFILE/OPT_LEVEL/DEBUG/TARGET/RUSTFLAGS/features.
  All other parts (blob folder, translation settings, replacements, NVIDIA driver, sampler places + GENERATION #2206, d3d12 modules,
  env) as before. A stale manifest name can only skip a prewarm (the pipeline is described and made when drawn): perf, not picture.
- Driver blobs: unchanged (already keyed right); a test pins it. Exa (learn.microsoft.com D3D12_CACHED_PIPELINE_STATE): a cached PSO
  is valid only for the same description and adapter/driver; else E_INVALIDARG / D3D12_ERROR_DRIVER_VERSION_MISMATCH / ADAPTER_NOT_FOUND.

## 2. Keys printed, before/after (offline, two builds differing only outside the translator)
Build A = 53253e4. Build B = A + a comment in crates/larp-gpu/src/rt.rs, apps/larp/src/main.rs and shader_cache.rs outside the
keyed region (reverted after). Printed by `the_key_follows_translator_code_only` / `the_code_part_follows...`:
```
A: LARP-CACHE-KEY-2 code identity (this build): 91d286f5fde39331f85ceeb56065b1a01defaf426949f4e7cfd65ff4469acf31
A: LARP-CACHE-KEY-2 legacy code identity (this build, LARP_CACHE_KEY_STABLE=0): e9d36e37be742dd7053aa6d5169b523fa049d791e33702cfe2fa8249052ab875
A: LARP-CACHE-KEY-2 description code (this build): 2aeda9fadf30650b12eff6f7e0fcbe42219817c3449e0d156d65460a75599ffc
B: LARP-CACHE-KEY-2 code identity (this build): 91d286f5fde39331f85ceeb56065b1a01defaf426949f4e7cfd65ff4469acf31   (same: translations kept)
B: LARP-CACHE-KEY-2 legacy code identity (this build, LARP_CACHE_KEY_STABLE=0): 6bbb9fb6b6bb859f786cb6cb146b7ebd1e226a32611a2bd5d60bf355d7bd5e4f   (changed: legacy re-translates)
B: LARP-CACHE-KEY-2 description code (this build): e719902a0d4672ef3a17fee466794629b2f639106645598e3e70cd0f9166da9a   (changed: rt.rs is larp-gpu; only the warm manifest is rebuilt)
planted translator edit:  code identity cf47a3feb7079ac9b7535c3c989d5bf23bcc78f4d31c7703c2a3491b3693df16   (changed)
```
Also live: between two test builds I edited a test inside shader_cache.rs; the stable identity stayed 91d286f5.

## 3. Tests (through tools\lock, release profile; quoted)
`cargo test --release --no-fail-fast -p larp-shader --test sources --lib -- key sources cache_key only_modules core_reaches switched by_hash::tests`:
lib `test result: ok. 14 passed; 0 failed; 1 ignored` (ignored = KEY-1 whole-book test, by hand); sources `test result: ok. 6 passed; 0 failed`.
`cargo test --release -p larp-gpu --lib -- shader_cache pipeline::manifest pipeline::blobs::tests`: `test result: ok. 38 passed; 0 failed; 2 ignored` (ignored: hardware D3D12 tests).
- (a) `translator_digest_follows_translator_code_only`, `the_key_follows_translator_code_only`: planted `fn `->`fn  ` changes the key.
- (b) `a_stale_entry_is_never_served_after_a_translation_change`, printed:
  `LARP-CACHE-KEY-2 stale-entry test: key A 91d286f5fde39331 stored translation 1; key B cf47a3feb7079ac9 (translator changed) got translation 2 with 2 translations made`;
  must-fail control in it: the changed translator under the OLD key is served the stale entry (asserted), so the test can see staleness.
- (c) same tests: an edit outside the keyed region, CRLF/LF, an inline test module, aux files: key unchanged; an edit of the
  entry encoding (MAGIC) changes it; legacy formula shown to change on the outside edit and on CRLF.
- (d) `key_sources_are_complete_and_a_file_left_out_is_named`: must fail with emit/lower.rs left out (named) and xcost_tests put in (named);
  `sources_holds_every_source_but_the_data_entries_once` (now with the switched bucket); `switched_code_is_reached_only_under_its_switch`
  (legacy.rs reached only at 3 known sites, the call under its gate; a planted reach from lower.rs is named);
  `a_switched_file_is_in_the_key_only_when_its_switch_runs_it`; `the_keyed_region_holds_the_entry_code_and_only_it` (must fail: marks gone = whole file).
- Pipelines: `a_blob_is_keyed_by_what_decides_it_not_by_the_executable`, `the_code_part_follows_the_code_not_the_executable`.

## 4. What MAX's two-exe experiment should see
1. First launch of THIS exe: the key formula is new, so ONE full re-translation (~19,533 misses, ~3 min as b1709-0warm) and the
   warm manifest rewritten. Not a defect: the cost of switching formula, once.
2. Build a second exe from 53253e4 + any change outside larp-shader/src and outside shader_cache.rs's keyed region (e.g. a
   comment in apps/larp or larp-hle), copy under another name, launch: log line `stable=true translator=<same hex as exe 1> entry_code=<same>`,
   end-of-load `cache_hits=19533 cache_misses=0`, load ~20-26 s like b1709-1off (15:16:30 -> 15:16:56). If the change is inside a
   larp-gpu/-core/-pipeline/-formats/-tracy file, translations still hit; only the manifest is rebuilt (manifest_skipped=0 that run).
3. Not expected to hit: a build that changes translator code (larp-shader/src core files, the keyed region), or a different value of
   any LARP_ switch in `larp_shader::SWITCHES`, or LARP_LEGACY_MUL_PROVE set when it was unset (its file enters the key).

## Contract
GX/PL: SILENT (a host-side cache of host translations and driver blobs; no title-visible behaviour). Stricter than needed by design:
any doubt keeps more in the key (missing marks = whole file; an unmatched test-module pattern = kept).

## Sources
- graphify-larp: located shader_cache.rs (build, cached, encode/decode), larp-pipeline cache.rs (CacheKey = converter id+version+input),
  sources()/SWITCHES, build_support; it is the rc2 snapshot (no legacy.rs/xcost.rs), so the switched-file reach check is by grep + test.
- graphify-code: VIctory shader_cache.rs::build and victory-gpu build.rs (VICTORY_TRANSLATOR: BLAKE3 of victory-shader/src + Cargo.toml +
  shader_cache.rs + Cargo.lock + toolchain, CR stripped, masked switch regions keyed only when set) = the design ported.
- graphify-notes: LARP-CACHE-KEY-1 (b1709 split: translation ~1,280 thread-s + 19,408 driver compiles; "blobs already content addressed").
- Exa: D3D12_CACHED_PIPELINE_STATE / GetCachedBlob rules (above).
- The profiler capture the harness lists (logs\prof\20261208-121013-mangrove-series-x-play.stacks.txt) is of the VIctory exe and does not apply to this Larp cache-key task.
- Kit: not used (SILENT: host-only cache).
