# LARP-84K-1: why Larp "prepares 84,000 pipelines" and we prepare 5,351 (Opus 5.5, 2026-12-07 ~19:40-20:2x; no game, no build, no code change)

User (12-07 19:3x): "Explain precisely why Larp can prepare 84,000 pipelines while Victory prepares 5,351. Identify the actual memory constraint, allocation differences, pipeline lifetime policy and implementation differences."

Sources: graphify-notes (LARP-HOLD-1, PIPELINE-SPEED-RECIPES/-MEASURE, SKY-EARLY-1), graphify-code (`make.rs::early` L833, `library.rs::Library` L431, `known.rs::PIPELINES` L35; lines re-checked in `W\build-integration` @ 38e5db415), Larp source `W\ref\larp-scout-20261207` (a8d0dee; the packaged Larp run on this PC is v1.1.12 @ 0890fd3, BUILD.txt: same pipeline design, the log lines below are emitted by this code), Larp logs `W\ref\larp-run\logs\{play.log, max-ref.log.err, max-ct.log.err, max-ref-mem.txt, max-ct-mem.txt}`, our runs `rel045-dev2-check\cause-b1-rev\bvh-runs\20261207-190247-*` and `-193454-*`. Exa: one search (D3D12 PSO memory / pipeline library); the NVIDIA PSO best-practice page is quoted in sec. 2. Kit: not used (host-only, as briefed).
Labels: MEASURED = log line + file; CODE = file:line; GUESS = inference.

## Scope

| id | status | evidence |
|---|---|---|
| S1 | done | Sections 1-5: the two numbers decomposed from Larp's own counters, memory both sides from logs, caps in our code with defaults, allocation, lifetime, ranked differences with labels. |

## 0. Answer in five lines

1. **The two numbers do not count the same thing.** Larp's 84k is the number of title creations it *queues* (`listed=83,488`). In a warm run, 78,135-79,533 of them (94-95%) are **never created at all**: the worker sees the blob file already on disk and skips (`skipped_with_blob`). Only 2,692-4,109 become D3D12 objects (from their blob), 0-2,661 are compiled. Our 5,351 is the number of pipelines we **make and keep resident as live D3D12 objects** (early list = what earlier runs drew). Counted like for like ("D3D12 pipelines created at the menu of a warm run"), Larp creates **2.7k-5.4k and we create ~5.3-6.3k**: the same order.
2. What Larp really has that we lack is **coverage on disk**: one driver blob per title pipeline for all ~84k (17 GB of blobs; CODE comment), so any first use in play is a load from its blob in milliseconds. We have the ~6-7k pipelines earlier runs drew in a 1.12 GB `ID3D12PipelineLibrary` file, and everything else is compiled at its first draw.
3. **No memory cap in our code sets 5,351.** `EARLY_MAX` = 100,000. `VICTORY_PIPELINE_PRESSURE` and `VICTORY_LOW_RAM_PIPELINES` default to 0 and were unset in run 190247. The count is a selection policy (`wanted_early`): only keys a draw asked for in an earlier run. `VICTORY_EARLY_ALL=1` exists and is off.
4. **The real memory constraint is residency, not the count.** Larp releases every graphics pipeline nothing has drawn as soon as its blob is written. Its own comment gives 11.7 GB resident if ~95k are kept (≈123 KB each). We keep every pipeline we make for the whole run (`OnceLock`) and store it in a pipeline library that is saved as one file. With our current memory (11.0 GB private at the menu vs Larp 4.4 GB; 0.5-1.9 GB physical free in play vs Larp 4.7-5.8 GB), keeping 84k resident would not fit (GUESS ~+10 GB).
5. What it takes for us to work the same way: per-pipeline blobs (or a name index plus library), queue every creation (EARLY_ALL plus the hold), release after storing, rebuild from the blob at first draw, and a commit-headroom guard. All are I_Lim. The "EARLY_ALL crashed the driver compiler" note is U_Lim: an inherited comment with no run id. Larp compiled 56,370 in-process on this PC and driver (sec. 1).

## 1. The numbers (S1.1)

| | Larp | Victory |
|---|---|---|
| What the title creates | ~60,000 before its menu + ~23,500 after start (CODE comment, larp `created.rs:7-12`). Records: `created-pipelines.bin` (`created.rs:55`) | Same title, same creations: ~84,000 (CODE comment `known.rs:6-8`). Every creation reaches `known::note` + `make::early` (`pipeline.rs:1188-1190`) and gets a `Pending` (shaders + state), not a host pipeline |
| What is queued at the first creation | every creation (`make.rs:1151-1158` `created` -> `queue`) + every listed one of earlier runs (`make.rs:1171-1205` `listed`). MEASURED: `listed=83488 queued=83488` (max-ref.log.err:47), `listed=83502 queued=83502 quad_mask_variants=140` (max-ct.log.err:48), `listed=60620` on the first run with a list (play.log:73) | only `scene_input` or `wanted_early(key)` (`make.rs:868-872`), i.e. keys in the early list (`library.rs:1394-1400`). The prefetch walks the same list (`make.rs:1994-2037`). Early list `cache-0.4.5\pipelines\early-pipelines.txt` = 5,351 keys at LARP-HOLD-1's reading, **6,294 lines now** (file 19:39, MEASURED by line count). Menu queue MEASURED: `(3926 being made)` 17:02:57, `0 being made` from 17:03:28 (run 190247) |
| What "made" means | `made=83488` = `skipped_with_blob 78135` (**no D3D12 call**; blob exists: `blobs.rs:617-621` returns E_ABORT, counted `PASSED_OVER`) + `loaded_with_blob 2692` (created from its blob, then released) + `created_without_blob 2661` (compiled, blob written, released); `resident_graphics=10` (max-ref.log.err:189, 06:17:47.9 -> 06:19:19.0 = 91 s). Run max-ct: 79,533 + 4,109 + 0, `resident_graphics=1427` (max-ct.log.err:209, 23 s). First run with a list: 2,106 + 2,144 + **56,370 compiled** in 176 s (play.log:73 -> :252) | a live `ID3D12PipelineState`, loaded from our library or compiled, **kept for the run** (`make.rs:238` `made.get_or_init`) |
| Live D3D12 pipelines created at the menu of a warm run | 2.7k-5.4k (sum of loaded + created above) | ~5.3k-6.3k (the early list, less refused / left out). Our logs do not print the library's loaded / made counts at INFO (only `LOADED`/`MADE` counters, `library.rs:660-700`), so this is the list size, **not observed** per run |
| Resident after the menu | `resident_graphics` 10 / 1,427 + all compute (~2.7k, `created.rs:7` comment) | all made: ~6k graphics + compute |

So the user's "84,000 vs 5,351" compares Larp's *queued* count with our *made and kept* count. Like for like, warm-run menu creations are about equal. The real difference is what happens to the other ~78k: Larp holds a blob on disk for each one and we hold nothing.

## 2. Memory (S1.2)

| | Larp | Victory |
|---|---|---|
| Per pipeline, live | CODE comment `make.rs:20-24`: ~95,000 kept alive = **11.7 GB resident** in one run ≈ 123 KB each ("its own cache of the driver's code and its SPIR-V": the vkd3d-proton case; native Windows not stated) | not measured. GUESS: the same order on native NVIDIA (a live PSO holds its driver code in system memory) |
| Per pipeline, on disk | 102,687 blobs = 17 GB (`make.rs:150-153`) ≈ 166 KB each | `host-pipelines.bin` **1,123 MB** (MEASURED file size, 19:36). GUESS ≈ 6-7k pipelines at Larp's per-blob size |
| Shader code kept | containers and translations kept for the run, "None of them is ever let go" (larp `pipeline.rs:77-79`) | containers kept unless `VICTORY_MEM_TRIM=1` (`pipeline.rs:150-153`, default 0, unset in run 190247); translations kept (`OnceLock`, `pipeline.rs:91`) |
| Library | none: replaced by per-pipeline files because the library "is written whole at every save: 5.35 GB ... over 79 s" (larp `blobs.rs:10-14`) | `ID3D12PipelineLibrary1`, file **mapped** (pages in memory only as read, `library.rs:26-33`), saved whole: "a save holds the library alone while it ... writes out all of it (1.3 to 1.5 GB)" (`library.rs:50-53`). NVIDIA (Exa, developer.nvidia.com "Advanced API Performance: Pipeline State Objects", 2023): serializing hundreds of thousands of PSOs in libraries "may significantly bloat the usage of system memory", use "miss and update" |
| Process, menu | MEASURED private 4,418 MB, 14,159 MB physical free (max-ref-mem.txt 08:17:46); shadow line 3,284 MB (max-ref.log.err:86) | MEASURED **11,042 MB private**, 10,655 MB physical free (190247 `memory limits` 17:02:57); 10,943 MB (193454 17:35:07) |
| Process, play | MEASURED 21.4-21.8 GB private, ws 10.8-11.4 GB, **4.7-5.8 GB physical free** (max-ref-mem.txt 08:20-08:24) | MEASURED 24.9-26.0 GB private, ws 15.8-17.2 GB, **0.9-1.9 GB physical free** (190247 17:04:20-17:06:47); 29.7-30.2 GB, **0.5-3.2 GB** (193454 17:36-17:37); `host memory pressure` WARN at 1,532 / 946 MB free (190247 log:3878; 193454 log:1330) |
| A cap on the count | memory guard on *retention*, not on the count: `DRAWN_LOW_COMMIT_HEADROOM_BYTES` = 4 GiB (`make.rs:334`, checked every 64 kept, `:361-380`) pauses keeping drawn and quad pipelines | **none on the count.** `EARLY_MAX` = 100,000 (`library.rs:474`). `VICTORY_PIPELINE_PRESSURE` default 0 (`residency.rs:769-776`): with it off, `pipeline_limits` returns (unlimited, prewarm allowed) (`residency.rs:822-825`). `VICTORY_LOW_RAM_PIPELINES` default 0 (`residency.rs:778-783`). Neither is in run 190247's switch line. `VICTORY_EARLY_ALL` default off (`library.rs:1394-1397`). Workers 2/3 of logical, 2-16 (`make.rs:1655-1660`), + `VICTORY_PSO_EXTRA_WORKERS=8` in the run |

The actual memory constraint: Larp makes 84k in one process only because it does **not keep** them. Its kept set is the drawn ones plus compute, and the 4 GiB commit guard pauses even that. If we made all 84k under our lifetime policy (kept for the run, stored into one library), we would add ~10 GB resident (GUESS from Larp's 11.7 GB / 95k) and a ~14 GB library saved whole (GUESS, 84k × ~166 KB). That would go on top of a process that already leaves 0.5-1.9 GB physical free in play. Most of our extra private memory (11 GB at the menu vs Larp's 4.4) is not pipelines. The library is mapped, and ~6k PSOs at ~123 KB ≈ 0.7 GB (GUESS). It belongs to the memory track (twins, mirrors), not to this question.

## 3. Allocation (S1.3)

| aspect | Larp (file:line) | Victory (file:line) | effect on count | label |
|---|---|---|---|---|
| Who creates | workers, raised while held (`make.rs:1527-1727`) | workers 2/3 logical (`make.rs:1655-1660`) + extra 8 + 2 screen (`make.rs:1566`, `:1671-1700`) | none: both use all cores at the menu | CODE |
| Cache store | one file per pipeline: `GetCachedBlob` written once by one writer thread, temp + rename (`blobs.rs:1-26`, `:591-724`); fed back as `D3D12_CACHED_PIPELINE_STATE` | one `ID3D12PipelineLibrary1`: `LoadGraphicsPipeline`/`LoadComputePipeline`, `StorePipeline` (`library.rs:660-762`, `:1535`), whole-file save every 300 s in the run (`VICTORY_LIBRARY_SAVE_S=300`, `STORE_LATER=1`) | decides it: a per-file store allows "exists?" without creating, and a write that does not grow with the set | CODE |
| Warm skip | `unless_on_disk` + `pipeline_in`: blob present -> no D3D12 call (`blobs.rs:408-413`, `:617-621`) | none: a library hit is `LoadGraphicsPipeline` = a live object | decides it: Larp's 78-79k "made" cost a file check each | CODE + MEASURED |
| Shader code | containers + translations kept (larp `pipeline.rs:77-79`) | kept by default (`pipeline.rs:150-153`) | none | CODE |

## 4. Lifetime (S1.4)

| aspect | Larp | Victory | effect | label |
|---|---|---|---|---|
| Graphics, nothing asked | released once made and its blob queued (`make.rs:159-190`, `release_if_unasked` `:210-221`); stands `warmed`, and the first draw re-makes it from the blob (`queue` `:1139-1149`, `claim` `:988`) | kept (`make.rs:238`) | Larp can create any number. Ours grows resident memory with each one | CODE |
| Graphics drawn in earlier runs | kept (`keep_drawn_pipeline` `make.rs:404-406`, `drawn-pipelines.txt` `created.rs:64`), on by default, paused below 4 GiB commit headroom (`:334`, `:361-380`). MEASURED `count=1427` kept (max-ct.log.err:31) | kept (the early list is exactly this set) | same policy for the drawn set | CODE + MEASURED |
| Compute | kept (`make.rs:27-31`, `:159`, `:168`) | kept | same | CODE |
| Library / blobs | blob files never rewritten (`blobs.rs:7-8`) | library DB holds every stored PSO and is saved whole (`library.rs:50-53`) | store cost grows with the count | CODE |

## 5. Differences ranked by effect on the count, and what our doing it would take (S1.5)

| # | difference | Larp | Victory | effect | to do it here | label |
|---|---|---|---|---|---|---|
| 1 | Selection | every creation + list (`make.rs:1151-1205`) | early list only (`make.rs:868-872`, `library.rs:1394-1400`) | 84k queued vs ~6k | `VICTORY_EARLY_ALL=1` exists, plus the hold (`VICTORY_LARP_HOLD=1`, 38e5db415). Alone it is unsafe because of #3 | I_Lim |
| 2 | Skip if stored | file check, no D3D12 call (`blobs.rs:617-621`) | none; a library hit creates the object | Larp's warm 84k cost ~23-91 s. Ours would load or create all 84k | a stored-name index (the library has no "contains" call without loading) or per-pipeline blob files | I_Lim |
| 3 | Release after store | graphics unasked released (`make.rs:180-190`) | `OnceLock`, kept (`make.rs:238`) | ~123 KB × 78k ≈ +9.6 GB resident (GUESS from Larp's figure) | make `Pending::made` resettable (state back to not-queued under the queue lock as Larp does), re-make from blob at first ask on the asking thread | I_Lim |
| 4 | Store shape | blob per file, written once | one library, saved whole (1.3-1.5 GB now; ~14 GB at 84k, GUESS); NVIDIA warns against it | save time and memory grow with the set | per-pipeline `GetCachedBlob` files (Larp `blobs.rs`), or several libraries by group | I_Lim |
| 5 | Memory headroom | 4.7-5.8 GB physical free in play | 0.5-1.9 GB | any extra retention pushes us into the residency pressure path | memory track (not pipelines) + a commit guard like Larp's `make.rs:334` | I_Lim |
| 6 | Driver compile of all 84k in-process | done on this PC: 56,370 compiled in 176 s (play.log:73->252) | "ended it inside the driver's compiler" (`known.rs:10-13`): an inherited upstream comment (initial import 75e590bac), **no local run id** | none known for our translator's code | one held-menu run with EARLY_ALL + hold, compiles counted. `victory warm` (child processes, `known.rs:1-13`) is the crash-safe route already present | U_Lim |

Not H_Lim anywhere: nothing here is a proven hardware limit. Larp does it on the same PC, card and driver.

Functional point (for FIRSTUSE-OBS-1 and the user, not new research): what makes Larp's first uses in play cheap is #2 + #4. Every title pipeline has a blob on disk, so a first draw costs a blob load (ms), not a compile. Making the 84k resident is not the mechanism. Our equivalent coverage today is `victory warm` into the driver's own cache (`known.rs:1-4`), which nobody has measured on the current translator.

## 6. Corrections to earlier notes

- LARP-HOLD-1 sec. 1 says Larp "makes every created pipeline (graphics ones only for their blob, then released ... 102,687 in 43-47 s with blobs on disk)". Correct as code, but "makes" in a warm run means **verified on disk and not created** for 94-95% (`skipped_with_blob`, MEASURED above). The 102,687 is Larp's own comment from another rig; on this PC the runs show 83,488-83,642.
- LARP-HOLD-1 sec. 5 says "`VICTORY_EARLY_ALL=1` together with the hold makes every creation, but the memory is unmeasured (Larp: 11.7 GB if all kept)". It stands. The memory follows from our keep-forever lifetime (#3), not from the count itself.
- PIPELINE-SPEED-RECIPES: "only the early list tells which; a cold user has no list". Larp makes that moot by storing all of them (#2/#4), not by knowing which.
