# MAX-SAMPLER-1: the BAD state (pipelines loaded from the host library draw wrong): sampler fix, probe, next run

Written 2026-11-30, about 02:40 PC clock, by the MAX sampler agent. I launched no game and pushed nothing.
- **Code:** branch `exp/max-sampler`, commit **1dc0374fa**, worktree `W\build-max-sampler`. It is based on `exp/max-batch3` 80ec5c981.
- **Exe:** `W\play-coolfox\mangrove-max-sampler.exe`. It was built with `--release -p victory --features diagnostics`.
  - The exe's sha256 is `a539294938c18787114f06fbab7f8d2590fe3113866e39bf1ad560dde2a1e28d` (17,970,176 bytes).
  - The pdb's sha256 is `dc050e1724156f4618b1a3837d5efb875e9301dfc4e1118abb1fc211b804fbdd`.
  - The same bytes are staged as `victory-sampler.exe` and `.pdb` in the release `play-coolfox` folder. `victory.exe` is untouched.

**F** = shown (code, log or test output). **G** = inferred.

## 0. Short answer

- **F, this machine:** on the RTX 5080 with driver 616.56, the #1459 numbering mechanism does **not** reproduce, so it may not be the BAD cause here.
  - **The probe:** a new two-process device test (section 4) stores a pipeline in one process. Another process then loads it after making its samplers in another order.
  - **What the storing process made first:** another static sampler, 40 other static samplers, 24 heap samplers, or an empty sampler heap.
  - **Forms tested:** compute, graphics, FXC 5.1 code, and DXIL 6.6 with both heaps directly indexed (including a heap sampler read through `SamplerDescriptorHeap`).
  - **Result:** in all 15 combinations the loaded pipeline sampled exactly like a pipeline made in that process.
  - **Context:** #1459 itself was measured on an RTX 3090 Ti with driver 616.92.
- **F, logs:** the two 30 Nov launches did make the 26 list samplers at different moments, as MAX-LIBRARY-1 says (section 2). The library's sampler mark was the same in both, so the guard let the library through.
- **Built anyway: the fix MAX-LIBRARY-1 asked for.** It closes the numbering hole on drivers that have it.
  - Every sampler (static and heap) goes through one list.
  - The listed samplers are made right after the device, before anything else.
  - The mark is bumped to `samplers-v3`.
  - It sits behind `VICTORY_SAMPLER_FIRST`. It is **on by default**: it only changes when samplers are made, plus a one-time discard of the old library. `=0` gives exactly the old behaviour.
- **Added: a timing arm, `VICTORY_LIBRARY_LOAD_DELAY_MS`.** It tells the two remaining readings apart:
  - **(a)** the loaded blobs are wrong in a way the probe misses;
  - **(b) timing:** with the library, about 4,100 pipelines are ready at once. Passes then run in the first frames that a launch which makes its pipelines drops for about 90 s. That could leave lasting state wrong (history or accumulation buffers, the water and cloud simulations).
  - G: (b) fits every GOOD/BAD fact we have just as well as (a). The probe result makes (b) the stronger reading now.

## 1. Kit (GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`): static samplers and root signatures on the console

`H` = `[kit-dir]`. `Dx` = `[kit-docs-root]/[kit-dir:a2a7d8de]\`. The text below is my own wording.

- **A console sampler descriptor holds the sampler's whole hardware state in itself.** It is 16 bytes (4 dwords).
  - Sources: H 12858-12861 (the size defines), H 13068-13077 (the opaque struct), H 22585-22593 (the size per heap type, the same for the unbounded sampler heap), and Dx `[kit-ref:501d506b]`.
  - So there is no device-wide table of sampler numbers that a shader would name by index.
- **The console sampler description (`CreateSamplerX`) spells out every field.** These include filters per axis, address modes, LOD and bias, anisotropy, comparison, the four border floats, and the min/max-mip slopes.
  - Sources: H 16286-16312 and Dx `[kit-ref:c1743d73]`.
- **Static samplers are part of the root signature description.** They are handed over whole at creation (H 16712-16734 and H 16799-16800).
  - A root signature has a hardware form of its own, which the title can read (`GetComputeDescriptorX`; Dx `[kit-ref:e4c73d89]`).
  - So a console pipeline is fully defined by its creation description, root signature included.
- **The only sampler state the title can see that is not in a description is the border colour table.** Each sampler heap has one, and `GetSamplerBorderColorTableX` reads it.
  - Sources: H 18456-18507 and Dx `[kit-ref:56651555]`.
  - It belongs to a heap, not to a process or a pipeline. Our logs show no use of it (G: we would log a missing method).
- **The header carries the PC limit of 2,032 live static samplers** (H 11966). It is the PC runtime's constant, and it is also why our list stops at 1,900.
- **Conclusion (G):** numbering per process is purely a PC host artifact. The title can neither see it nor depend on it. Any such state that a stored driver blob bakes in breaks the console rule that a pipeline is fully defined at creation, so our layer must make it the same in every launch or not store it.

## 2. Mechanism check in the logs (when were the 26 list samplers made?)

Runs are under `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\`. Times are the logs' UTC (PC clock = Z+2).

| | L1 `20261130-013814` (stored the library) | L2 `20261130-014813` (loaded, BAD) | nolib `20261130-020541` (GOOD) |
|---|---|---|---|
| device ready | 23:38:19.826 | 23:48:18.917 | 00:05:46.852 |
| library | `no host pipeline library yet` 19.879 | `loaded bytes=241150082` 19.397 | `VICTORY_LIBRARY=0` 47.314 |
| list made | 19.893, **samplers=0** (empty list) | 19.399, **samplers=26** | 47.320, **samplers=26** |
| first title heap | view heap 20.575 (title heaps and null samplers from then on) | view heap 20.236 | (same order as L2) |
| 26 list samplers | made one by one from 20.18 (first shader with samplers=1) over minutes, between heap samplers | all before any heap sampler | all before any heap sampler |
| pipelines | saved: made 3,499, loaded 488 (repeats within the launch) | first save: loaded 4,087, made 360; last save: 4,221 / 366 | made 4,506 by 00:07:17 (about 90 s) |

- F: the mark `samplers-v2 26 30efa43b5391af40` fits both launches' list. No "does not fit" line and no "static sampler made outside the kept list" WARN appear in either run, so the guard passed. The mark checks only the relative order of the static samplers.
- **Scout 0215, item 2 ([trustno1 #3050](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/3050)):**
  - F: the "did not load it" text goes to the crash trail, not to `victory.log`, so it has 0 hits in all three logs.
  - F: `0x80070057` appears 6 times in each of the three runs. Every one is `host pipeline refused` on *creating* a compute pipeline (the driver refusing it, the same in every run). None is a library refusal.
  - F: no DEVICE_HUNG appears in any of the three runs.
- **Scout 0215, item 1 (upstream #1114):** its lut3d probe (64/64 vs 0/64 with a shifted sampler table) shaped my probe. On this card the shift did **not** change the result (section 4).

## 3. The fix (commit 1dc0374fa)

- **`VICTORY_SAMPLER_FIRST`.** It applies when `VICTORY_SAMPLER_ORDER` is not 0. The switch values are:
  - **1 = default:** the one list described below.
  - **0 = exactly as before:** static samplers alone in `static-samplers.txt`, made at the first root signature, mark `samplers-v2`. A unit test pins the 30 Nov mark: `a_list_of_static_samplers_alone_keeps_its_old_mark`.
  - **2 = strict:** a pipeline whose root signature holds a static sampler added in this launch is **not stored** in the library (`late_samplers=` in the save line). The next launch makes that sampler first and stores the pipeline. This is for a host that numbers samplers some other way, and it costs one more launch to fill the library.
- **What mode 1 does:**
  - **One list.** `pipelines\host-samplers.txt` lists every sampler the layer makes, in first-made order. Lines are `s` plus 10 words for static samplers and `h` plus 13 words for heap samplers (the full `D3D12_SAMPLER_DESC`, border floats included).
  - **Static samplers** keep their path: `before()` from the title's root signatures, and `create_root` for the layer passes.
  - **Heap samplers** now all go through `crate::pipeline::create_sampler`: the title's `View::Sampler` and `ConsoleSampler` (`descriptor/host.rs` 5033 and 5039), the null samplers (`descriptor/host.rs` 2141), and the fallback heap (`host.rs` 10514). A source-scan test (`every_sampler_goes_through_the_list`) fails on any new direct `CreateSampler` call.
  - **At device creation** (`host.rs`, right after `record::from_env`, before Streamline, queues, heaps and root signatures), `crate::pipeline::device_made` makes every listed sampler again in list order:
    - static samplers alone in a root signature kept for the run;
    - heap samplers in shader-visible sampler heaps of ours (128 slots each, kept).
  - **A sampler not yet listed** is appended and made under the lock before the call that asked for it. So the n-th different sampler the device sees is the same in every launch, whatever the title makes in between.
  - **Cap.** At most 1,900 samplers are listed. A heap sampler past the cap is made unlisted (one WARN), and static samplers that are new after that point are treated as strict mode treats them.
  - **Mark.** The mark becomes `samplers-v3` (`samplers-v3-strict` for mode 2). Its hash covers kind and words in list order. A library of before is let go once:
    - on a cache with no `host-samplers.txt`, by the "before the kept order" path;
    - otherwise by the version mismatch.
- **`VICTORY_LIBRARY_LOAD_DELAY_MS=N`** is off by default. A pipeline loaded from the library is handed out N ms late, after the library's locks are released.
  - At 400 ms on 20 workers, about 4,500 pipelines become ready over about 90 s, which is the nolib launch's pace.
- **Hot path:** each heap sampler create takes one uncontended mutex plus a hash lookup. The title writes few new descriptor records per frame (0.4 to 24 per frame in the sync lines of L1 and L2), and only the sampler ones take this path.

## 4. Tests (targeted; 28/28 pass)

The run was `cargo test --locked -p victory-gpu --lib -- pipeline::samplers:: pipeline::library:: variants_never_share a_mesh_pipeline_loads a_name_the_library_lacks`.

- **Pure tests:**
  - switch values;
  - a mixed list keeps its order and both kinds round-trip;
  - the old v2 mark is unchanged;
  - a v3 mark fits only the same interleaving of the two kinds;
  - a late root signature is known by its bytes.
- **Device tests:**
  - `heap_and_static_samplers_share_one_list`: list order, the replay on the next start, the heap slot count, strict late marking, and the full-list rule;
  - the old `a_new_sampler_goes_to_the_end_of_the_file`, in mode 0;
  - the library's mark test against the active list file.
- **Source scans:** every root signature goes through the list (unchanged), and every `CreateSampler` call does too (new).
- **Two-process probe `a_loaded_pipeline_samples_as_a_made_one_in_another_process`:**
  - **Setup:** the test binary re-runs itself as a child.
    - The child stores a pipeline with a comparison static sampler (`0x95`, LESS_EQUAL) in a `ID3D12PipelineLibrary` and serializes it.
    - A second child loads it after making its samplers in another order, then runs it on an 8-texel depth ramp with `SampleCmpLevelZero` (32 results).
    - It compares the loaded pipeline with the same pipeline made in that child.
  - **Schemes:** `raw-static` (#1459), `raw-many` (40 static plus 24 heap samplers first), `raw-heap`, `raw-heaponly`, and `kept` (through the new list).
  - **Forms:** `plain` (compute, FXC 5.1), `graphics` (a full-screen triangle with the pixel shader doing the compare), and `direct` (DXIL 6.6, version 1.1 root signature with both heaps directly indexed, the sampler heap bound, and a `SamplerDescriptorHeap[0]` read added).
  - **Result (F, 02:33):** all 15 combinations gave loaded = made. A typical run gave `[0 x14, 0.125, 0.375, 0.625, 0.875, 1 x14]`; the direct form, with its added heap sampler read, gave `[0,..,4.5,4.625,4.875,6.125,6.375,..,11]`.
  - **What is asserted:** only `kept`. The raw schemes are reported, because they describe the driver.
  - **G:** on driver 616.56 the library either does not bake sampler numbers or re-resolves them at load.

## 5. Next run (the judge), within the CLAUDE.md rules

I propose the cheapest decisive step first. Both of these are one launch each, and every launcher is a byte copy of `Play-max-batch3-fresh.cmd` with only the lines named here changed (CRLF, ASCII, no tabs), in both `play-coolfox` folders:

1. **`Play-max-sampler-delay-old.cmd`:** one launch, about 5 minutes, and the most decisive.
   - It runs on `bvh-runs\cache-sampler-delay-old`, a copy I made at 02:36 of `cache-batch3-fresh` (its library is L1+L2's, the one that loaded BAD).
   - It sets `VICTORY_SAMPLER_FIRST=0` so that this library is used, and `VICTORY_LIBRARY_LOAD_DELAY_MS=400`.
   - **What proves the setup:** `host pipeline library loaded bytes=245725120`, `pipelines loaded from the host pipeline library are handed out late ... ms=400`, `static samplers are made ... samplers=26`, and at exit a save line with loaded≈4,000.
   - **GOOD at the counsellor glasses and the boat scene ⇒ timing (reading b).** The blobs are fine and the sampler fix does not matter here. The next work is to find the pass that leaves lasting state wrong when it runs in the first frames.
   - **BAD ⇒ the blobs (reading a).** Then run item 2.
2. **`Play-max-sampler.cmd` (the asked-for judge):** RUN tag `max-sampler`, `VICTORY_CACHE_DIR=%W%\bvh-runs\cache-max-sampler` (new and empty), `VICTORY_SAMPLER_FIRST=1`, `EXE=%~dp0victory-sampler.exe`. Launch it **twice**.
   - **Launch 1** stores. Its log shows `host samplers, static and heap ones, are made in the order of this cache's list before any other sampler ... samplers=0 heap_samplers=0`, then `no host pipeline library yet`.
   - **Launch 2** must show `host pipeline library loaded`, the same line with `samplers≈26` and `heap_samplers>0` (made before the first `host view heaps` line), and loaded≈4,000 at the save.
   - **It must be GOOD at the boat scene** (water detail, clouds, glasses, faces).
   - **If launch 2 is still BAD,** the sampler numbering is refuted in-game too.
   - `Play-max-sampler-delay.cmd` is launch 2 of the same cache with `LOAD_DELAY_MS=400`, if item 1 was not run.
- **Stop early:** as soon as the glasses (about 3 minutes in) and the water are judged, create `play-coolfox\STOP-RUN`.
