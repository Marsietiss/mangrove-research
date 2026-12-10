# Pipelines, samplers, wave64 and LDS

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout.


## Pipelines

### PL-1. Creating a pipeline is cheap on the console and returns a usable object
- Claim: shaders ship as finished GPU code; creation picks the matching precompiled hardware-stage program and patches colour exports for the target formats and blend. A recompile from IL happens only on a mismatch, is slow, warns, and still happens inside the create call, which then reports a special success code. There is no "not ready yet" state a title could check, and a run-time compile pauses the game rather than skipping a draw.
- Kit: `[kit-ref:82164d29]`; `[kit-ref:8bb7b6a7]` (return value); `[kit-ref:8de7445a]`; `[kit-ref:6f009a3a]`.
- Status: **Used**. We break this rule when a cold cache drops draws past a time budget. Fixes built on it: ship and prepare the used-pipeline list early (compute first), and the load-time hold that waits for missing pipelines instead of dropping draws (bounded per FP-11).

### PL-2. The serialized pipeline set is an offline build step
- Claim: serializing is a PC-tool or instrumented-devkit step, never run by a retail title. Deserialize never compiles, may refuse a blob built for an older runtime (so a fallback is expected), and a deserialized pipeline cannot be serialized again. The GPU code of a deserialized pipeline is used in place and must stay alive and aligned. Derived pipelines make state-only variants at trivial cost.
- Kit: `[kit-ref:24e1502f]`; `[kit-ref:74ea46bc]`; `[kit-ref:c2cade09]`; `[kit-ref:63f92233]`; `[kit-ref:f1533fe9]`.
- Status: **Verified** on the title: about 25k graphics and 2.7k compute deserialize calls in the first second, all answered "not implemented", identical on every launch; the normal create path then builds every pipeline we need (no missing draws found). Left as is. The title never calls the derived-pipeline, recompile-callback or prefetch calls.
- Built: a compute deserialize bridge exists behind `VICTORY_DESERIALIZE_COMPUTE=1` (off).

### PL-3. The right join key for the serialized set is the shader hash
- Claim: serialized shaders keep only the 16-byte shader hash; on this platform with precompilation the hash covers the precompiled shader. Hashing the final GPU code instead can never match, because serialized code is already patched and de-duplicated.
- Kit: `[kit-ref:3a855339]` (shader hash); `[kit-ref:6f009a3a]`.
- Status: **Verified** in the sense that our zero-overlap result (hashed by code bytes) is now explained. Re-joining by hash: **Unverified** (diagnostic only, not built).

### PL-4. Bases and derived variants explain our pipeline counts
- Claim: the kit's plan is to find unique bases (root signature, input layout, stages, targets), ship them, and derive the rest.
- Kit: `[kit-ref:82164d29]`.
- Status: **Verified** against our own pipeline book: about 86k graphics pipelines come from about 20k bases; of the used variant pairs, about half differ only in depth-bias floats; slow compiles follow the code, not the variant. Compute is the cold critical path. Dynamic depth bias (drop bias from the key) is **Unverified** (planned).

### PL-5. What a pipeline object carries beyond its description
- Claim: a console pipeline object holds an 8-dword hardware packet right after its COM header, read inline by the title (its inline set-pipeline copies most of it into the command stream, and an inline helper tests a wave32 bit in it, which the inline dispatch forwards). Beyond that there are a compute-only set-option call (scratch, VGPR count, LDS size, exception enables), a shader-patch call and getters. Launch parameters are per-dispatch list state, not pipeline state.
- Kit: `[kit-ref:bde48fb1]` (pipeline state class and inline list methods, around lines 18230-18400 and 19480-19640); `[kit-ref:e430791a]`; `[kit-ref:66325c13]`.
- Status: **Verified** that the title calls none of the post-creation calls in our runs. Our packet was all zeros, so the wave32 test read false for every pipeline.
- Built: `VICTORY_PIPELINE_PACKET` (`crates/victory-gpu/src/pipeline/contract.rs`): fills the packet from the container's own compute packet where present, sets the wave32 bit from the program, and checks dispatches for disagreements (log only).

### PL-6. Pipeline method slots: our set-option slot was one too early
- Claim: counting the header's function tables puts the information getter at 0x58 and the set-option call at 0x60. We had set-option at 0x58.
- Kit: `[kit-ref:bde48fb1]`.
- Status: **Used** behind `VICTORY_PIPELINE_PACKET` (level 0 keeps the old table). One early call we saw at 0x58 was probably the information getter, which now gets a real blob reporting zero scratch. Whether the title was built against this exact layout: **Unverified**.

### PL-7. Per-dispatch launch parameters can override LDS and group size
- Claim: a list call (and an indirect argument form) can override, per dispatch, the LDS size, the thread-group size and the work-group mode, until the next compute pipeline is set. System values keep the compiled group size. The set-option call can also rewrite a compute pipeline's LDS size in place, and the console ray-tracing library uses it.
- Kit: `[kit-ref:0c2e264b]`; `[kit-ref:78107635]`; `[kit-ref:2ad90582]`; `[kit-ref:20b58595]`.
- Status: **Used** partly: the launch-parameter call is decoded and checked (log only); overrides are not applied. This explains why LDS bounds taken from the program header are the wrong limit for programs whose real LDS is set elsewhere (shadow and ray-traced passes). Applying the overrides: **Unverified**, needs translation variants.

### PL-8. Precompiled stages and recompiles
- Claim: the console compiler precompiles each shader for its likely hardware stages; on this console vertex and domain shaders default to "feeds a pixel shader", other stages must be opted in. Stripping IL is advised when no mismatch can happen.
- Kit: `[kit-ref:6f009a3a]`; `[kit-ref:8de7445a]`.
- Status: **Unverified** for this title (no recompile warnings are visible to us).

### PL-9. Console stream subobjects we ignore are not used
- Claim: the console pipeline stream adds subobjects for pixel-shader options, depth options, shader limits, tessellation and compute limits, plus extra pipeline flags.
- Kit: `[kit-ref:bde48fb1]` (stream subobject types and pipeline flags).
- Status: **Verified** unused: a stream carrying an unknown subobject would log a warning and none appeared in several releases.

## Samplers and root signatures

### SM-1. A sampler descriptor holds the whole sampler; no device-wide numbering
- Claim: a console sampler descriptor is 16 opaque bytes that hold the full hardware state. Static samplers are part of the root signature description and handed over whole. The only sampler state outside a description is a per-heap border colour table.
- Kit: `[kit-ref:bde48fb1]` (descriptor sizes, sampler description, root signature description); `[kit-ref:c1743d73]`; `[kit-ref:56651555]`.
- Status: **Verified** in game. A pipeline is fully defined by its description on the console, so the PC driver's per-process numbering of static samplers, baked into a stored driver pipeline, is a host artefact. Making the order stable fixed a wrong-look-on-second-launch bug (good twice in game).
- Built: `VICTORY_SAMPLER_FIRST=1` and the kept static-sampler list (stops below the PC runtime's live static-sampler limit, which the header also carries).

## Wave64 and LDS

### WV-1. A console wave64 runs as two 32-lane halves
- Claim: each vector instruction issues once per half (a half with an all-zero exec mask is skipped); scalar instructions run once per wave; vector registers are 32 lanes wide physically. Wave64 is the compiler default; wave32 is a compile define plus a matching dispatch flag. The shader-model `WaveSize` attribute is listed as unsupported on this console, so titles never ask for a wave size in HLSL.
- Kit: `[kit-ref:6e64594d]`; `[kit-ref:3d926824]`; `[kit-ref:2b61b6cb]`; `[kit-ref:14cc3f06]`.
- Status: **Verified** as the cause of six refused compute pipelines (our own `WaveSize(64)` on a 32-lane card, debug layer). One fixed on an experimental branch.

### WV-2. Which cross-lane operations span 64 lanes
- Claim: ballot, bit-count-below-lane, read-lane, read-last-lane and first-lane span the full 64 lanes; permute, swizzle and DPP stay inside a half or smaller groups and need no fold.
- Kit: `[kit-ref:adc5a007]`.
- Status: **Used** to classify the refused programs (particle programs need no fold; one meshlet compaction program needs a full 64-lane fold).

### WV-3. LDS and group limits
- Claim: 128 KB of LDS per work-group processor; a group may take at most 64 KB; at most 32 waves per group. The host allows 32 KiB of group-shared memory, so larger console groups have no direct host form. GDS is exposed only as ordered append, compute only.
- Kit: `[kit-ref:0c2e264b]`; `[kit-ref:3d926824]`; `[kit-ref:adc5a007]`.
- Status: **Used** (one refused program needs more than the host limit in its paired form). None of the refused programs uses GDS.

### WV-4. What the kit does not answer about wave64
- Claim: the kit does not give the order in which lanes of one LDS atomic receive old values, which lane wins when lanes of one write hit the same dword, whether a single-wave group may rely on LDS order without barriers, or forward progress between waves of a group. The wave32 query page is empty.
- Kit: **Kit silent** (searched the compiler and GPU overview pages; `[kit-ref:5773bb9b]`).
- Status: **Verified** by our own lane tests on a 32-lane card: slot claims via LDS atomics give the exact slot set on two host waves (order differs from low-half-first, so only the set is provable); a claim loop with lanes leaving on different passes is exact and always finishes; a scalar spilled to a lane inside a half-only branch is not seen by lanes outside the branch (a real gap, open). A mask-as-data case is refused rather than wrong.
- Built: lane tests in `victory-shader` on branch `exp/wave64-tests` (not merged into this line), and wave-pair switches that keep one console wave inside one host wave.
