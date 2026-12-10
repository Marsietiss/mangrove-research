# LARP-CACHE-KEY-1: per-program shader cache key for Larp's translator switches

Status 19:0x 12-09: DONE. Branch `perf/larp-cache-key` (W\larp-cache-key, from 8123e69): 5310a87, e1cbe4c, 28daf86.
Exe W\builds\larp-cache-key\bin\larp.exe sha256 98a3aeb6c1e9556e8d31e83db624d1c23193cd91459090a490050ab679016ae1
(pdb 1e57d42da5f43e63ebc7b57cd5292297f1c240361a2710df1f8529f787943d92). Not game-run (agents never launch).

## 0. Result of the whole-book experiment (MEASURED, no game; book = copy of created-shaders.bin)
Printed: `cache key book: 19087 programs (12 jobs, 247.8 s wall for both passes); LARP_MESH_LOOP admitted 6694 + undecided 0
(in the key: per-program key misses on turning it on 6694, the key as before 19087), left out 12393 (12393 the same off and on,
0 violations), unaccounted 0; planted caught 6689 (admitted and changed), admitted the same 5; looped 6689 left 5 by the pass;
not translated off 9; translation thread-s: whole book off 1487.0 (the key as before), admitted on 39.1 (the per-program key),
as wall at 12 jobs 123.9 s vs 3.3 s; the admission over the book 1.66 thread-s`
- Misses on turning MESH_LOOP on: 6,694 instead of 19,087 (-65 %). The 6,689 looped programs are the ones whose pipelines
  (19,408) the driver must compile anew; that ~8 min stays (I_Lim, see sec. 1).
- CAVEAT on 39.1 thread-s: each "on" translation ran right after the same program's "off" translation on the same
  thread; the off time of the admitted subset alone was not printed, so the translation saving is somewhere between
  ~0.65 x 1,487 = ~970 thread-s (if mesh programs cost an average share) and 1,448 thread-s. Wall at 12 workers:
  ~1.3-2 min saved of the 660 s. Admission cost: 1.66 thread-s over the whole book (~0.09 ms a lookup).

## 1. Where the ~11 min goes (MEASURED, %USERPROFILE%\Desktop\Larp\logs\b1709-*.log, 12 pipeline workers)
"thread-s" = summed over workers (end-of-load line `pipelines: every queued one is made`).

| run | wall (queue of 88,876) | translating_s | workers_making_s | cache hits/misses | created_without_blob | blobs reused |
|---|---|---|---|---|---|---|
| 1off (warm) | ~20 s | 70.7 | 212 | 19,533 / 0 | 0 | 89,587 |
| 0warm (cold translation, blobs on disk) | 192 s (15:07:51-15:11:03) | 1,288 | 2,267 | 0 / 19,533 | 0 | 89,587 |
| 2loop (LARP_MESH_LOOP=1) | 660 s (15:20:05-15:31:05) | 1,280 | 7,869 | 0 / 19,533 | **19,408** | 70,179 |

Split of the 2loop run: translation ~1,280 thread-s (16 %); driver creation of 19,408 pipelines without a blob
~7,869 - 2,267 = ~5,600 thread-s (~71 %, ~8 min wall); the rest describing/loading.
- The "34 mesh programs" is LARP-SHADER-2's harness census, not the game's population: MESH_LOOP admits mesh
  programs of whole waves past one, and those feed 19,408 pipelines. Exact admitted count over the book: the
  whole-book test (pending).
- Driver blobs are already content addressed (`pipeline/blobs.rs`: name = hash of the host description incl.
  the translated code): only pipelines whose DXIL changed were compiled (65,209 passed over with their blob).
  So "pipelines reused only by byte-identical DXIL" holds without new code.
- RECOVERABLE with this key: the translation share (~1,280 thread-s; ~2-3 min wall, GUESS until the book test
  times it). NOT recoverable by keying: ~8 min of driver compiles of pipelines whose code really changes
  (I_Lim: the driver must compile new code; compiling only drawn pipelines first is a different route).
- The warm manifest is not on this path: manifest_skipped=0 in both runs. Left unchanged (its identity keeps
  every switch: conservative).
- The new exe's first run re-translates all once (~192 s) in any mode: the key hashes the translator sources
  and shader_cache.rs (existing design; [upstream #3310](https://github.com/larpcity/larp/pull/3310)/#3099 address that).

## 2. Design
`LARP_CACHE_KEY_PER_SHADER` (launch, read once): unset/0/off = key as before (formula unchanged, converter
version 2); 1/on = per-program key; check = per-program + every hit re-translated and compared.
- `xcost::PER_PROGRAM = ["LARP_MESH_LOOP"]`. Admission: `xcost::mesh_loop_passes(threads)` is the lowering's
  own test (lower.rs now calls it), `xcost::mesh_loop_may_change(native)` = StageIo::Ms and that test,
  `emit::per_program_admissions(container)` parses the container to the program `translate` translates;
  not found = undecided = switch stays in the key.
- Per-program identity = build hash without PER_PROGRAM switches + tag; each entry's input adds a 32-byte digest
  (name, keyed?, value if keyed). Converter version 3: never the same entry as version 2.
- F16_NATIVE, LEGACY_MUL_PROVE, XLATE_LOADS stay in every key (I_Lim: their effect is known only after lowering;
  route: record the switches a translation reads, as Ryujinx's specialization state does).
- Tally at end of load (`shader cache per-program key:`): keys, per switch in/left out/undecided/unaccounted,
  check counts (checked, differed, positive control fired).

## 3. Safety tests (all printed ok, release profile, through tools\lock 18:16-18:59)
`cargo test --release -p larp-shader -p larp-gpu --lib -- cache_key key_tests mesh_loop xcost::tests`:
larp-gpu `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 534 filtered out`;
larp-shader `test result: ok. 9 passed; 0 failed; 1 ignored; 0 measured; 90 filtered out`.
Whole book (`--ignored`): `test result: ok. 1 passed; 0 failed; ... finished in 248.02s` (line in sec. 0).
- (a) `buffer_tests::gpu::cache_key_mesh_loop_admission_holds_for_every_group_size`; whole book
  `emit::cache_key_tests::cache_key_admission_over_the_book` (ignored; LARP_CACHE_KEY_BOOK = copy of
  created-shaders.bin): violations must be 0, planted caught > 0, times off-whole-book vs on-admitted.
- (b) must fail: `cache_key_planted_admission_is_caught`; `shader_cache::key_tests::planted_key_is_caught_by_the_check_and_the_true_key_misses`.
- (c) check mode + positive control: same test.
- (d) `per_program_entries_are_apart_from_the_old_keys`.
- also `key_mode_parses`, `program_digest_takes_a_switch_only_where_admitted`, xcost tests.

## Contract
GX/PL SILENT: a host-side cache of host translations; no title-visible behaviour changes (translations
byte-identical by construction and by test (a)).

## Sources
graphify-larp (shader_cache.rs, SWITCHES, pipeline cache.rs, mesh admission in lower.rs); graphify-notes
(LARP-SHADER-2 census of 34, LARP-XLATE-COST-1 book of 19,104 incl. 6,685 MS); kit not used (SILENT);
gh larpcity/larp: #3310, #3099, #1875 stabilise the global key only, no per-program keying; Exa: Ryujinx
per-shader cache with specialization state (prior art for the read-set route).
