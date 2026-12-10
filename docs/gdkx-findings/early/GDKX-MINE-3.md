# GDKX-MINE-3 (read-only; dev.17 tree; facts only, no SDK text copied)
H = [kit-ref:bde48fb1]. T = build-0.2.0-dev.17\crates. Logs = work\bvh-runs\20261129-*\victory.log (dev.15, .16, .17 = 043421).
Docs listing (docs-listing.html) is still 0 bytes; no docs/samples members were reachable, so everything below is header + logs + our code.

## 1. DeserializeGraphics/ComputePipelineStateX (device slots 0x1c8 / 0x218)
CORRECTION to MINE-2: 0x1c8 = DeserializeGRAPHICS, 0x218 = DeserializeCOMPUTE (MINE-2 had them swapped). Order in the device table H:22354-22427
 (Serialize/DeserializeGraphics, ..., CreateComputeX 0x1f0, ..., SerializeCompute, DeserializeCompute). Shapes in the log agree: 0x1c8 words carry
 packet 0x184/0x200 B + several shader blocks; 0x218 carries packet 0x1c B + ONE shader block.
- What the title passes (H:14106-14145): graphics = {root signature, packet ptr+size, metadata ptr+size, then 7 blocks PS,VS,GS,ES,HS,LS,FS each {GPU ISA ptr,size, shader-metadata ptr,size}};
  compute = {root signature, packet, metadata, CS block}. The Serialize twin (H:14080-14100) shows it is the title's own offline cache: ISA is stored, no DXIL.
- Log facts (dev.17: 0x1c8 reaches 16384..32767 calls, 0x218 2048..4095, all inside ~1 s right after the pipeline library loads at start; dev.15/16 same). Return = E_NOTIMPL, out=null
  (device.rs:349-410 unknown_pipeline). Pure start-up burst, no calls later, so no per-frame cost.
- Fallback? Evidence for: per run only ~2.6k host pipelines / 4.3k shaders are translated via CreatePipelineState/stream vs 18-36k failed calls (most failed calls look like a speculative cache preload);
  the drops report shows ONLY "RT hits without BVH" (~700/frame), "RT builder stage" (~100/frame), 1 refused compute; 5.9k draws/frame. Blind spot: a title that "goes without" never issues a draw/dispatch
  with that PSO, so our "no pipeline set" drop counter cannot see missing draws. UNVERIFIED.
- Serving them with our translator is feasible, at least compute. victory-shader native.rs:460-500 documents the FSPX container: entry kind 0 = pipeline registers 0x1c B, kind 1 = pipeline hash (0x14 B),
  kind 6 = GFX10 code, kind 7 = program metadata (resource records). That is exactly the compute call: packet 0x1c, metadata 0x14, CS ISA ptr/size, CS metadata ptr/size (log: 0x1f9c0 B ISA, 0x1798 B meta).
  => build an FSPX part from the four buffers, wrap in a minimal container, shader("compute", bytes) + hand_out (pipeline.rs:157, 1054) -> same path as create_compute_x. ~100 lines + unit test with a logged call.
  Graphics: per-stage FSSM/XDAT path (native.rs:654 programs()) needs the stage IO tables rebuilt from packet (0x184-0x200 B register set) + metadata; larger job. The packet also carries raster/blend/depth
  registers (our GraphicsState needs them: create_graphics at pipeline.rs:1009 passes graphics=None, i.e. default state).
- MEASURE-FIRST (1 short run, ~60 s, no behaviour change): in unknown_pipeline blake3 every ISA block (+ metadata); in Shader::programs() hash the translated code bytes;
  at exit log how many failed-call ISA hashes also appear among translated programs. Overlap ~100% => the title falls back, nothing missing, impact 0 (leave E_NOTIMPL). Overlap low => the failed set is a
  distinct population (shipped as ISA only) that the title silently skips: missing draws/dispatches (compute 2-4k is the cheap first target).
- Estimated gain if served: compute 2-4k pipelines; prep = their translation cost (library cache absorbs after run 1); draws added unknown until the overlap log.
  Risk: wrong state gives visible breakage on draws that were absent before; do compute only, behind a switch, one A/B run.

## 2. Other missing/unknown lines (dev.15/16/17)
- dev.15/16: command list 0x1a8 (ClearUnorderedAccessViewUint) and pipeline state 0x58 (SetOptionX, H:18321): both IMPLEMENTED in dev.17 tree (list.rs:1555-1660, pipeline.rs set_option). dev.17 log has neither.
- command queue 0xb8 (caller +0x24900a5): only logs up to dev.12-cc0. In the older layout 0xb8 = SignalX(fence, value, flush flags) (H:21616); in the newer layout (+2) 0xb8 = SuspendX. Likely older/newer table confusion;
  gone since. Still stubs: SuspendX/ResumeX/SignalX/InvalidateGraphicsTLBX/KickoffX. Suspend/Resume -> S_OK, SignalX -> signal(fence,value) ignoring flush flags.
- dev.17 WARNs left: "host pipeline refused" compute 6b82bc7d22016cb5, 5e3dd99e0f067aee, 57f1b81de55c2842, 407eca669212d400, 02384a60fda6f2d0 (0x80070057; 02384a60 drops 1 dispatch EVERY frame) and 7f61193d2c0e5f22 (OOM 0x8007000E).
  Not header-related; likely root-signature/translation mismatch.
- "a sample mask that leaves samples out: mask=0x0000ffffffff0000" (OMSetSampleMaskX, 16 bits/pixel, H:27738): pixels 0 and 3 of the quad off, 1 and 2 on = checkerboard. We discard the masked pixels; see 3.
- "queue still stood at a wait at a present: not met": a Wait32/64BitValueX never satisfied; see MINE-1 M2 (mask/flags ignored).

## 3. Thin geometry / power-line flicker: state we ignore or could map wrong
Rasterizer (H:12814-12827) is copied verbatim to the host PSO (GraphicsState::read kind 10, pipeline/host.rs:207, 759): FillMode, Cull, DepthBias/Clamp/Slope, MultisampleEnable, AntialiasedLineEnable,
 ForcedSampleCount, ConservativeRaster all pass through unchanged and unlogged.
Ignored (host.rs:272 `_ => {}`; pipeline.rs subobject() has no size for 25-29, 100-102): console stream subobjects 25 PIXEL_SHADER_OPTIONS (H:13811-13825: PerSampleIteration, ZOrder, TexKill, ExecOnHierFail,
 DepthBeforeShader, ConservativeZExport, OutOfOrderRasterization), 26 DEPTH_STENCIL_OPTIONS (H:12699-12710), 27 GRAPHICS_SHADER_LIMITS, 28 TESSELLATION, 29 CS limits. A stream carrying them would hit
 "pipeline subobject of unknown size; the rest is ignored" and drop all later state: no such WARN in any dev.15-17 log => the title does not use them (ruled out). PSO flags (H:13703: DISABLE_RB_PLUS 0x8000,
 VS_NGG 0x100000, DISABLE_AUTO_DPBB 0x200000) are not read; RB+ only changes low-precision blend rounding, NGG culls sub-sample prims deterministically: neither is temporal flicker.
Console list state with no PC twin, not implemented and never called (no "missing" WARN): RSSetDepthBiasX (list slot 96 old / 98 new, H:19120), RSSetMSAAParametersX (82/84, H:19047, sample locations,
 centroid priorities, overrasterization H:12916-12963), SetDeferredPrimitiveBatchBinningX, SetSamplePositions (H:21104). No MSAA path seen (TAA/FSR renderers), so sample positions are not the cause.
Remaining candidates, ranked: (a) checkerboard sample mask (power lines under an alternating per-frame mask exist in half the pixels each frame; the title's temporal resolve fills it; any phase error in
 mask/jitter/frame parity shows as flicker); (b) title jitter + sub-pixel geometry resolved by TAA/FSR with stale history (MINE-2 F1 Clear UAV now done in dev.17; XG size slots M5 still open);
 (c) LINE topology PSOs with AntialiasedLineEnable/MultisampleEnable passed verbatim to the host (no evidence of use yet).
MEASURE-FIRST (zero risk, 1 diag run): in GraphicsState::read(10/14/17) count pipelines by {topology type, AntialiasedLine, Multisample, ForcedSampleCount, ConservativeRaster, DepthBias!=0, samples.Count>1};
 in sample_mask_x log distinct masks, draws/frame under each, and whether the pattern alternates per frame. If power lines are triangles under mask 0x0000ffffffff0000 the cause is checkerboard phase;
 if topology LINE, force AntialiasedLineEnable=false via a switch for an A/B.

## Ranked (impact)
1 Overlap measurement for the 0x1c8/0x218 failures (decides whether 18-36k pipelines mean silently missing draws); then FSPX-based DeserializeCompute (2-4k pipelines) if overlap is low.
2 Sample-mask frame log + rasterizer-state histogram for the power lines (cheap, names the flicker cause).
3 Compute pipelines refused every frame (02384a60fda6f2d0 etc.): real dropped dispatches today.
4 Queue SuspendX/ResumeX/SignalX stubs -> S_OK / signal (table-layout confusion).
5 Leave E_NOTIMPL alone unless the overlap test shows the title branches on it; the header documents no cache-miss code.
