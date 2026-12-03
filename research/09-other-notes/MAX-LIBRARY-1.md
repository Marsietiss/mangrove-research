# MAX-LIBRARY-1: pipeline library code audit (warm launch draws wrong)

This is a read-only audit. I made no edits and ran no cargo or game.
- Code: `build-max-batch3` (exp/max-batch3 80ec5c981), crate `victory-gpu`.
- Logs: launch 1 `bvh-runs\20261130-013814-...` (cold), launch 2 `bvh-runs\20261130-014813-...` (warm), cache `bvh-runs\cache-batch3-fresh\pipelines`.

## Verdict

**No field is missing from the library key.** A loaded pipeline cannot be a different variant from the one the draw asked for. If the library is the cause, the difference is driver state that no description holds: the static-sampler numbers of issue #1459. The current fix for #1459 keeps those numbers the same only under a condition that this pair of launches probably broke. The deciding test is one warm launch with `VICTORY_LIBRARY=0`.

## 1. Store and load: key vs description

**Name (key).** `library::name` at `pipeline/library.rs:621` is a blake3 hash of four parts, each prefixed with its length:
- the kind: `compute`, `graphics`, `graphics rectangles` or `mesh triangles`;
- the **serialised root-signature blob**;
- **every stage's DXIL bytes** (and the rectangle GS bytes, if any);
- `GraphicsState::describe()` (`pipeline/host.rs:367`).

Call sites:
- compute: `host.rs:738`
- mesh: `host.rs:793`
- graphics: `host.rs:870`

**Load.** `LoadGraphicsPipeline`, `LoadComputePipeline` and `LoadPipeline` (for the stream forms) are called with **the same desc object** that `Create*` gets (`host.rs:884-893`, `:739-745`, `:982-987`). The D3D12 runtime also compares the stored description against the one passed in. A mismatch fails with `E_INVALIDARG` (the `host.rs` comment cites debug-layer message 972) and the pipeline is made fresh (`library.rs:632-690`).

| Desc field | In the name through | Note |
|---|---|---|
| pRootSignature | root blob | Holds the params, ranges, flags and static samplers. The samplers come after `filter_for_host`, which depends on OPTIONS19. |
| VS/PS/MS/CS bytecode | the DXIL bytes themselves | Covers every translator option: the WAVE_*, LDS_* (incl. VICTORY_LDS_ONLY), BVH_* and F16 switches, and the masked "-mask" pixel translation. |
| GS (rectangles) | GS bytes plus kind | Derived from the VS/PS DXIL, so it is deterministic. |
| BlendState | `describe` (blend) | `host_blend` is a pure function of blend and targets, and both are in the name. |
| SampleMask | `describe` (sample_mask) | The sample-mask twin is a separate PS, whose DXIL and hash end in "-mask". |
| RasterizerState, incl. DepthBias, Clamp, SlopeScaled, ConservativeRaster, ForcedSampleCount | `describe` (`{:?}` of the whole struct) | |
| DepthStencilState and DEPTH_STENCIL1 bounds | `describe` (depth plus " depth-bounds") | Whether the host supports depth bounds is fixed per machine. |
| InputLayout | `describe` (name, index, format, slot, offset, class, step rate) | Formats are already converted to the PC formats. |
| IBStripCutValue, PrimitiveTopologyType | `describe` (strip_cut, topology) | RECT/QUAD map to TRIANGLE; the mesh pipeline is always TRIANGLE. |
| NumRenderTargets, RTVFormats, DSVFormat, SampleDesc | `describe` (targets, depth_format, samples) | |
| NodeMask, CachedPSO, Flags, view instancing | constant 0 or empty | |

**Fields in the desc but not in the name: none.**

**Fields computed differently at store and at load:** none. `describe` uses windows-rs `Debug` output in the same exe, the root blob comes from the deterministic serializer, and the DXIL is byte-identical (see below).

## 2. Can a loaded pipeline be a different variant? No

- **Library.** The name covers the full description and the runtime re-checks it on every load.
- **Shader cache.** The cache was empty at launch 1, so launch 2's 4,246 hits are exactly the bytes launch 1 translated, encoded and used (`shader_cache.rs:241-271`; `encode`/`decode` cover every `HostShader` field). The shader cache cannot make the two launches differ.
- **Prefetch (book).**
  - `make.rs:1920` rebuilds the key from the book's shaders and state.
  - A title pipeline adopts a prefetched job only when its key matches exactly (`make.rs:502-515`).
  - The book's encoding round-trips every state field (`known.rs` `numbers!`, `put`, `get`).
  - Launch 2 log: `described=4236 other_key=0`.
- **Sample-mask twins.**
  - Hash `<h>-mask` (`pipeline.rs:301-320`).
  - Their own shader-cache key (`shader_cache.rs:156-163`).
  - They are not written to the book, so they are never prefetched.
  - Both launches queued twins (168 and 138), so they are not the difference.
- **Early list and seed.** These change only *when* a pipeline is made, never *what* is made.

## 3. Bypass switch

**`VICTORY_LIBRARY=0`** (`library.rs:478-490`, `save` returns at `:918-919`):
- opens no library and calls `Create*` for every pipeline;
- saves nothing: not `host-pipelines.bin`, the early list or the slow list. The cache folder is left exactly as it is.
- keeps the shader cache, the book, the prefetch and the seed on, so the launch is "warm minus the library";
- also makes `library::warm()` false, which changes only slow-lane scheduling.

There is **no verify switch**. `VICTORY_SAMPLER_ORDER=0` is not a bypass: it switches off the kept sampler order.

A side benefit to measure in the same run: NVIDIA's own driver disk cache, which `victory warm` already relies on, may make these creates fast. In that case the library buys little.

## Ranked suspects

1. **Static-sampler numbers baked into the stored pipelines (#1459 mechanism, `pipeline/samplers.rs:15-31`)**
   - The kept list fixes only the *relative* order of static samplers. A number matches between launches only if nothing else the driver numbers comes between them.
   - Launch 1 started an empty list at 23:38:19.893 (log line 76, `samplers=0`). It then made its 26 samplers over the following minutes, interleaved with everything else.
   - Launch 2 made all 26 at 23:48:19.399, before anything else (log line 78, `samplers=26`).
   - Candidates that may share the driver's numbering and are not in the list:
     - the title's heap samplers: `descriptor/host.rs:5025-5040` (`View::Sampler` and `ConsoleSampler`);
     - the null samplers: `descriptor/host.rs:2129-2141`;
     - `host.rs:10514`.
   - On NVIDIA, heap and static samplers plausibly come from one deduplicated pool. If they do, samplers 3 to 26 have other numbers in launch 2, and pipelines loaded from launch 1 sample with the wrong ones.
   - The list holds comparison (shadow) samplers on lines 10 and 14 (`0x95`, LESS_EQUAL). Shadow lookups losing or gaining their comparison would give the shadow staircase and the triangle edge on Lucia's face. Wrong address mode or LOD would give the triangle reflections.
   - This is the same symptom class #1459 recorded ("shadow lookups without their comparison", "wall lit in blocks").
   - It is **not proven**: nothing in these logs shows when the heap samplers were made.
2. **Other per-process driver state not in any description** (heap sizes, the driver's compile path for loaded blobs). Low. `VICTORY_LIBRARY=0` tests suspects 1 and 2 together.
3. **A gap in the key or desc.** None found. Ruled out by the table above.

## 4. Fix

**Decide first.** Run one warm launch on `cache-batch3-fresh` with `VICTORY_LIBRARY=0` and look at the water/glasses and Lucia scene once its pipelines are made.
- Fine: the cause is the library (the numbering).
- Still broken: the library is cleared, and the cause is elsewhere (warm timing, the prefetch order).

If the library is confirmed, the minimal fix is not a key field but making the numbering context the same every launch:
1. In `host.rs` near line 1447 (`streamline::device_made`), call `samplers::before(&device, &[], dir)` right after the device is made, before any descriptor heap or null sampler, so the list's samplers are the device's first.
2. Route `CreateSampler` through the list: add a `before_heap(&D3D12_SAMPLER_DESC)` with a tagged key that includes the float border colour. Call it at `descriptor/host.rs:2141`, `:5033` and `:5039`, and at `host.rs:10514`. Each new sampler is pre-made at start into a small kept shader-visible sampler heap.
3. Bump `MARK_VERSION` from `"samplers-v2"` to `"samplers-v3"` (`samplers.rs:255`). Old libraries are then let go once (`library.rs:543-566`).

Alternative: if the warm create time without the library is acceptable, make `VICTORY_LIBRARY=0` the default on NVIDIA and rely on the driver's own cache.

## Test ideas

- **Pure test.** For every number `known.rs` `numbers!` walks, plus `depth_bounds` and each input-element field, change that one value and assert that `describe()`, and so `library::name`, changes. This catches any future field added to the desc and forgotten in the key.
- **Device test, two processes.** Numbering is per device, so the test binary re-runs itself as a child with an env var.
  - Process A makes N unlike heap samplers, then a PSO whose root signature has a comparison static sampler (`0x95`, LESS_EQUAL), stores it and serialises the library.
  - Process B makes the list first, loads the PSO and draws `SampleCmpLevelZero` on a 4x4 depth ramp.
  - Assert B's pixels equal a freshly created PSO's. Point sampling against linear PCF gives visibly different fractions.
