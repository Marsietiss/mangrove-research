# GDKX-MINE-2 (read-only; dev.16 tree; facts only, no SDK text copied)
H = [kit-ref:bde48fb1] (D). T = build-0.2.0-dev.16\crates\victory-gpu\src. Log = bvh-runs\20261129-033634/034301-dev.15-series-s-play (FSR path), 035111 (TAA).
Docs zip listing fetch returned empty (not retried; no docs facts used). Everything below is header + our logs.

## 1. LEAF FLICKER (renderer 7 / FidelityFX)
Checked and OK: OMSetSampleMaskX (D:27738, list slot 142) is `UINT64 QuadSampleMask`; ours list.rs:1745 + draw.rs:1535-1570 take u64, 16 bits/pixel, and a graphics
 SetPipelineState resets it (draw.rs:1561, per learn.microsoft.com note) -> semantics match what we know. Header has no text on it. Nothing to change without a log of masks.
Not found in header: any 4-entry rotating D3D12.X state. Programmable sample positions are a D3D12 tier only (D:14398-14446), not a command-list call here.
Leaf "pale, see-through" with a ~4-frame cycle = alpha-to-coverage / stochastic-transparency or sample-mask dither (LOD crossfade is the title's use of the mask) that
 FSR/TAA resolves over frames; the 4-cycle is the title's own jitter/dither pattern. TAA (renderer 6) accumulates it; the FSR upscaler needs correct reactive/transparency inputs.
F1 (new, concrete). ClearUnorderedAccessViewUint (command list slot 0x1a8 = 53, D:18871 area, between ClearRenderTargetView 52 and ClearUnorderedAccessViewFloat 54)
   is NOT implemented: list.rs table has entries up to (52, clear_rtv) 0x1a0 and then nothing at 53/54; logs: "method not implemented object=command list slot=0x1a8 caller=+0x72f4"
   (both FSR runs, once per slot). The title calls it: a UAV the title clears each frame (FSR-style reactive / transparency&composition mask, lock/history, or a counter) keeps last
   frame's contents. Stale reactive mask = leaves treated wrongly in a cycle. Float variant (0x1b0) not reported in these logs but is the same gap.
   ACTION: implement both Clear UAV Uint/Float (host ClearUnorderedAccessViewUint/Float need a GPU+CPU handle pair: we have both descriptor heaps; resolve the CPU handle from
   the title's GPU handle's heap). MEASURE-FIRST: add a call counter + resource dimension/format of the cleared view (1 diag run of the FSR path; end when the first 5 s of frames are logged).
   Risk: needs a shader-visible heap with copy of the descriptor (D3D12 requires both handles); host heap must be bound at call time.
F2. PSO option call: pipeline state slot 0x58 = SetOptionX (D:18321: type, extraFlags u64, optionSize, pData; option types D:18279-18285: private scratch, VGPR count, LDS size, EXCP_EN)
   not implemented (caller +0x5870, once). VGPR/LDS/scratch tuning is performance-only on the console; return S_OK (log type). No visual effect expected; cheap to stub correctly.
F3. D:18900-18906 InsertGpuMarker/InsertTimingMarker (list ~59/60): confirm we no-op them (they are CPU-free markers); if we split the host list per marker, drop that.
F4. Depth/HTILE: HTILE only as resource flags FORCE_HTILE_TEXTURE_COMPATIBILITY 0x100 / DENY_DEPTH_STENCIL_HTILE 0x80000000 (D:15009-15014) and a GPU VA field HTile (D:15082,15087). The
   title reading depth as a texture for the upscaler has no extra contract beyond those flags; we have no evidence of misuse. Do not chase.
F5. Swizzle: motion-vector/depth texture layouts go through [kit-ref:cf10e0c2]; our XG GetResourceSizeBytes/GetResourceBaseAlignmentBytes/GetMipLevelOffsetBytes slots (xg.rs:588-590) return HRESULT
   instead of UINT64 (MINE-1 M5). If the FSR dll sizes the history/MV textures with these, a garbage size can alias neighbouring resources: a 4-frame-looking flicker is plausible
   if two same-size history buffers (ping-pong) alias. Already queued as dev.17 item 5 (MINE-1 M5): prioritise it for this bug.

## 2. FRAME TIME
P1 (big, not in MINE-1). Device methods 0x1c8 (compute) and 0x218 (graphics) in device.rs:349-460 ("unknown_pipeline", f[57]/f[67]) are
   DeserializeComputePipelineStateX / DeserializeGraphicsPipelineStateX (D:22360-22366, :22421-22427 area; structs D:14106-14145). The logged "description" words are exactly that layout:
   (root signature, packet ptr, packet size 0x1c/0x18c, metadata ptr/size, then per stage {GPU ISA ptr, size, metadata ptr, size}: PS first, VS, ... CS). Args = (this, desc, riid, out). OK.
   Counts in the dev.15 FSR log: graphics 8+64+512+4+32+3+256+2048+2+16+128+1024 ~ 4100 calls, compute 8192+8 ... all fail -> out=null. Title "goes without this pipeline silently".
   => Pre-cooked GPU ISA pipeline cache load always fails at launch; the title then (presumably) compiles through CreateGraphicsPipelineStateX/CreateComputePipelineStateX
   (D:22377/22390), which we do translate. Cost: every pipeline compiled cold at runtime -> hitching/prep time, plus whether the 4100 failed pipelines ever get a fallback is UNVERIFIED.
   MEASURE-FIRST: from the log, count Create*PipelineStateX calls with the same root-sig/hash after the failures; if far fewer than 4100, draws are missing (also a flicker candidate).
   ACTION (if confirmed): fail with the specific error the SDK documents for "cache miss" rather than leaving out=null/E_FAIL (check which HRESULT we return, device.rs:372+) so the title
   takes its documented compile path without spending 4100 log calls; the ISA is AMD GCN/RDNA code we cannot run, so deserializing for real is not possible. Risk: low (behaviour same).
P2. Wait32BitValueX/Write32BitValueBottomOfPipeX (D:18984, slots 71-74,137/138): MINE-1 covers signature; add: the title's fence-in-GPU-memory polling is the console's replacement for
   CPU fences; every Wait we turn into a host wait + flush costs a copy-back (traffic.rs). Count waits per frame next to the sync counters before changing anything.
P3. CreateCommandQueueX priority / ExecuteCommandListsX (slot 89, still a stub): confirm the title does not rely on it for its main submission (log shows no 0x2d0-style warning, so it uses
   queue slot 35 ExecuteCommandLists2X which exists). No action.
P4. Memory coherency: no D3D12.X call that "avoids a copy" exists beyond memory types already analysed in MINE-1 section 1; nothing new.

## 3. MISSING / UNKNOWN IN dev.15 LOGS (all runs; hle modules show "0 missing")
- title-side: only 4 distinct warnings: pipeline state slot 0x58 (F2), command list slot 0x1a8 (F1), device 0x1c8/0x218 (P1). victory.log module summaries: game 94 hle/421 host/72 title/0 missing;
  amd_fidelityfx_upscaler_xbox 7 hle/79 host/0 missing (so the FSR dll's own imports are all resolved). Nothing else flagged.
- Not logged because it is not routed through missing(): queue slots 36/37 (WaitX, EnableLiveDebuggingX) -> MINE-1 M1.

## Ranked by expected impact
1 Clear UAV Uint/Float (list 0x1a8/0x1b0): only unimplemented list call that the title actually makes; direct flicker suspect (stale mask/history). Count first in a 60 s FSR run.
2 XG size/alignment/mip-offset returning HRESULT (xg.rs:588): possible texture aliasing of FSR history buffers; same dev.17 batch (MINE-1 item 5).
3 Deserialize*PipelineStateX always fail (~12k calls): verify the title's fallback compiles each pipeline; wrong failure code or missing fallback = missing draws and long prep.
4 SetOptionX stub -> S_OK (harmless). 5 sample mask: no change.
