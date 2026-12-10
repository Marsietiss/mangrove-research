# LIB-WRITE-1: does host-pipelines.bin write and load pipelines correctly?

**Does it write correctly? Yes, as far as code, the runtime's own check and today's logs can show. It is not the carrier of today's flicker.**
- **CODE:** each pipeline is stored under a name hashed from the same description it was created from. Load, create and store all use that one description object.
- **EXA:** the D3D12 runtime refuses a load whose description differs from the stored one (E_INVALIDARG).
- **MEASURED:** the flicker was also seen on a launch with a fresh, empty library (141742). The one launch without the flicker (140725) was the only one whose pipelines arrived late (12,008 draws dropped over 700 frames).
- **Not proven (U_Lim):** that the driver binary in each stored entry equals what a fresh create gives today. The file's entries are opaque and compressed. The new `VICTORY_LIBRARY_CHECK` switch measures that in game.

Branch `max/lib-write` **ac9640461** (2 commits: 232b1b941 + ac9640461), from 0fba0a84e (worktree `W\build-lib-write`). No game launched; nothing pushed.
NO CAPTURE: correctness of stored pipelines.

## Scope table
| id | status | evidence |
|---|---|---|
| S1 | done | CODE (section 1). Device test `a_stored_pipeline_loads_back_as_the_same_pipeline_and_a_wrong_one_is_refused` passed (lock 14:45, ac9640461): real store, mapped serialise, rename, mapped reopen, load. The loaded blob is byte-identical to the stored one. Must fail: the broken store (B under A's name) is refused for A's description (E_INVALIDARG) and judged Differ (265 bytes beyond the driver's varying ones) |
| S2 | done | input table (section 2). `every_input_of_a_graphics_pipeline_is_in_its_library_name` passed: 53 single-field changes each give a new name. Must fail: a describe without the sample mask is caught by name. Sampler positions MEASURED equal in all of today's runs |
| S3 | done | MEASURED logs + files, EYE from the board (section 3) |
| S4 | done | VICTORY_LIBRARY_CHECK=0\|1\|2 on max/lib-write ac9640461, queued on the train; no default change (section 4) |

**Tests (lock 14:45, ac9640461):** `cargo test -p victory-gpu --lib -- pipeline::library:: pipeline::host::tests::{every_input,variants_never,a_mesh_pipeline,a_name_the_library}`: **19 passed, 0 failed**. The first run (14:41, 232b1b941) had 18 passed and 1 failed. It failed on a plain byte compare: on this RTX 5080, two fresh makes of one pipeline give GetCachedBlob bytes that differ from byte 832 on (20 bytes, same size; MEASURED). The check now discounts exactly the bytes that two fresh makes also disagree on. Target dir deleted.

## 1. Write path (S1)
- `pipeline/host.rs` builds the name from these parts:
  - compute (:800): name("compute", root_blob, [CS], "");
  - graphics (:1020): name("graphics"/"graphics rectangles", root_blob, [VS, PS, GS], `describe()`);
  - mesh: name("mesh triangles", root_blob, [MS, PS], `describe()`).
- The name is computed before creation, from the same `desc` that both closures borrow (`LoadXPipeline(name, desc)` and `CreateXPipelineState(desc)`). Nothing changes the description between the name and the create (CODE).
  - The one rewrite: when the rectangle GS is refused, the code clears `desc.GS` and computes the name again with `name(None)`.
- `library.rs::pipeline` stores the very object `create()` returned, in two ways:
  - `store()` under a read lock of `saving`;
  - with STORE_LATER=1 (in the profile): `Later(wide, pso.clone())`, which `store_later` stores at the next save. It is the same object and the same name.
- A name is never stored twice: StorePipeline refuses an existing name ("Overwriting is not supported", EXA Learn), and the library keeps the first entry.
- **Old entries keep their names:** names are content hashes, so an entry left over from another translator is never asked for. For example, the 13:55 file has 7,485 names and 4,046 of them recur in the 14:13 file.
- `save()` steps:
  1. takes `saving` for writing (no store between GetSerializedSize and Serialize);
  2. serialises through a mapping into `.tmp`;
  3. writes the sampler mark;
  4. renames the file over the library (`NEXT_FILE` if Windows refuses);
  5. `write_atomically` writes the early and slow lists.
- One save runs at a time (`SAVING_NOW`).
- The trim (VirtualUnlock) and the rename while mapped are safe because the handle is held. The test `a_replaced_library_file_still_reads_from_the_disk` covers this.
- **Gaps:**
  - The library has no fsync, so a power cut could lose a save. A process exit or kill is safe. I_Lim, not today's issue.
  - `unlisted()` and `let_go_if_unfit` delete files. Both are guarded by the sampler mark.
- **Test** `a_stored_pipeline_loads_back_as_the_same_pipeline_and_a_wrong_one_is_refused` (device test, FXC). It stores A under A's name with the real `store()`, then runs the real save chain: `serialise` (mapped) → `replace_library` → `Blob::of` (mapped) → `open`. It asserts:
  - A loads back with its description;
  - the loaded A's driver blob equals the stored A's byte for byte;
  - A's entry is refused for B's description.
  - **Must fail:** a deliberately broken store (B under A's name) is refused at load for A's description (E_INVALIDARG), and the compare never calls B's blob "same" as A's.

## 2. Load path: what goes into a pipeline and whether it is in the name (S2)
| input to creation | in the name through |
|---|---|
| translated DXIL (every translator switch, launch switches that change code, the "-mask" twin, the rectangle GS) | the code bytes themselves |
| root signature: params, root CBV/SRV/UAV vs one-view tables (`bounded_root_srvs`), static samplers after `filter_for_host` (OPTIONS19), sampler slot tag (`VICTORY_SAMPLER_SLOT_TAG`) | the serialised root blob (`root_signature` returns the object and the blob from one serialisation) |
| blend (`host_blend` is a pure function of blend + targets), sample mask, rasterizer, depth/stencil, depth bounds, input layout (name, index, format, slot, offset, class, step rate, count), strip cut, topology, target count/formats (after `VICTORY_RT_CLEAR_UNUSED`), DSV format, samples | `GraphicsState::describe()` (windows-rs Debug of the whole structs) |
| stream defaults (`VICTORY_STREAM_DEPTH_DEFAULT`) | changes `g.depth` before describe: in it |
| static-sampler positions in the driver's per-process table (EXA: xcl #3044, Hash-0x; #1459) | not in a description; kept equal by the sampler list. **MEASURED** in all of today's runs: `seed=26 samplers=28 heap_samplers=31`, `Streamline gets the host device after 59 listed samplers`, `late_samplers=0` |
| padding bytes | not hashed: the name uses Debug text, never raw struct bytes. EXA: zeroing the stream padding changed nothing (VIctory #780). Upstream #3508 does not apply |
| NodeMask, CachedPSO, Flags | constant 0 / empty |

- **Test** `every_input_of_a_graphics_pipeline_is_in_its_library_name` changes 53 single fields one at a time, each alone, and every change gives a new name.
  - **Must fail:** a `describe` that leaves the sample mask out is caught, and the test reports the field by name.
- The existing tests still apply: `variants_never_share_a_library_name` (sampler order and state, split code) and `names_change_with_what_goes_into_the_pipeline`.

## 3. Today's evidence (S3)
| run | exe | library at start | pipelines ready | draws dropped waiting | flicker (EYE, board) |
|---|---|---|---|---|---|
| 140455 | 23994c296 | 610 MB (13:55) loaded | 4,789 in 6 s | — | yes (user 14:07) |
| 140725 | 23994c296 | **empty** | 267 by 1 min, 1,852 by 2, 3,858 by 3 (cold driver compile) | **12,008 over 700 frames** | none at first ("did not flicker after building it again"); the 14:11 live UNIFIED_BACK=0 "cured" it |
| 141251 | 23994c296 | 398 MB (from 140725) loaded | 4,806 in 5 s | 1 | yes ("its flickering") |
| 141742 | 23994c296 | **empty** | 4,806 in **6 s** (NVIDIA's own disk cache was warm) | 0 | **yes**: "rays miss for one frame then its fine" (user 14:23 while 141742 was up); also a half-black car |

- **MEASURED (files, read only):**
  - The header bytes are identical in all three libraries (same adapter and driver).
  - Names: 13:55 = 7,485 entries, 14:13 = 4,057, now = 4,120. 14:13 and now share 4,049.
  - The entry data is high-entropy (compressed). I did not decode the per-entry index, so I made no per-entry byte compare (I_Lim: format work, or the in-game check below).
- **Reading (a), wrong blobs:**
  - Against it: no sign. The runtime checks the description (EXA), the name covers every input (S2), sampler positions are kept equal (MEASURED), and a fresh library flickers too (141742, EYE).
  - For it: nothing today.
- **Reading (b), when the pass runs:** the one launch without the flicker is the one where pipelines arrived over minutes and 12,008 draws were dropped. With all pipelines present within seconds, from the library (141251) or from the driver's cache (141742), the flicker shows. The library only changes how soon the flickering pass has its pipeline. It is not the cause.
- The cause fits the board's 14:2x reading (GUESS, not mine to prove): UNIFIED_BACK=1 together with host RT. Darner ignores UNIFIED_BACK under hardware RT for "DXR lighting swapped between two states every frame". That is STRETCH-BACK-1's track.

## 4. Fix / arm (S4)
`VICTORY_LIBRARY_CHECK` (launch; default 0 = unchanged code path).
- **1:** every pipeline loaded from the library is also made fresh twice with the same description. The loaded `GetCachedBlob` bytes are judged against the first fresh make. A differing byte counts only where the two fresh makes agree, because the driver varies some bytes on every make (MEASURED: from byte 832). The loaded pipeline is handed out.
- **2:** the same compare, but the fresh pipeline is handed out.
- The line says `library check (VICTORY_LIBRARY_CHECK=n): loaded L checked C same S same_but_varying_bytes V differ D no_blob B fresh_refused F; control (two fresh makes) same x differ y`. It appears at the first check, every 512th and at each save. The first 16 differences are named (pipeline label, name, first differing byte).
- Positive control: checked = loaded whenever the switch is on.
- **Default stays 0:** the evidence says the library is not the cause.
- **Cost (GUESS from today's pace):** about 9,600 extra creates (two per loaded pipeline). With a warm driver cache that is about 1 ms each, spread over the workers. With a cold cache it is as slow as a fresh launch.
- Queued: `merge_train add max/lib-write --owner LIB-WRITE-1 --switch "VICTORY_LIBRARY_CHECK=0|1|2"`.

**Proposed launch (only if MAX still wants the library cleared by measurement; the flicker question is already answered by 141742):**
- Next time the user plays reflect58 on the saved library, add `VICTORY_LIBRARY_CHECK=1`. It is count-only, and the picture is the same as without it.
- At the first save (about 5 s in) read the `library check` line:
  - `differ 0` with checked ≈ 4,800: every stored blob equals what the driver makes today, up to its own varying bytes, and the library is cleared.
  - `differ > 0`: the library hands out other binaries. The first 16 are named (pipeline, first byte, count).
  - Control `differ` tells only how much the driver varies. It does not decide the verdict.

## Sources
- **graphify-code:** library.rs symbols (`pipeline`, `store`, `store_or_defer`, `store_later`, `serialise`, `save`, `write_atomically`, `name` and its callers host.rs:799/1066), and `known.rs::fingerprint` (book key only, not in the library name). Lines checked in the worktree.
- **graphify-notes:** 11-30 BAD STATE, the timing test (02:42 BAD, confounded by the old sampler order), and the sampler fix confirmed 02:46 (MAX-SAMPLER-1, MAX-LIBRARY-1).
- **Exa** (untrusted text):
  - Learn pages for LoadGraphicsPipeline, LoadPipeline and StorePipeline (description matched, E_INVALIDARG, no overwrite);
  - xcl #3044 (NVIDIA blobs keep static-sampler positions; graphics always, compute first load);
  - VIctory #780 (padding zeroing changed nothing);
  - o3de f5ddc66 (one PSO hash giving another library binary, suspected flicker: an outside lead, unverified here).
- **Kit:** not needed (host-only work).

## What I could not check
- Per-entry blob bytes inside the saved libraries (format undecoded, entries compressed; U_Lim/I_Lim).
- `GetCachedBlob` is not byte-deterministic on this driver (MEASURED: 20 bytes from byte 832 differ between fresh makes). In run 1 the loaded blob also differed from the stored one at byte 832; in run 2 it was byte-identical. Which bytes vary and why is the driver's (U_Lim).
- The user's eye on 141742 for the lighting flicker is taken from the board's 14:2x line, which quotes the user while 141742 was up. I did not ask the user myself.
