# MAX-DLSS-1: DLSS Super Resolution. Console contract, fork sources, our tree, port plan

This is research only. Nothing was built or run, no code was edited, no cargo ran, and gh was used for reads only. PC clock 2026-11-30 02:17.
- **Kit:** GDKX 10.0.26100.9661 (2026.10), text unpack at `[kit-dir:52e6d8ab]`.
- **Kit paths:** `DOCS` = `...\Microsoft [kit-docs-root]/`, `INC` = `...\[kit-dir]`.
- **Labels:** KIT = what the kit says, in my own words. LOG = one of our run logs. CODE = our tree, `build-max-batch3` (exp/max-batch3, 80ec5c981). FORK = a GitHub fork. [T] = a tester result.

## 0. Three corrections to WORKBOARD

1. **"DLSS SR was never ported" is wrong.** Our tree already has the whole DLSS Super Resolution path.
   - `crates/victory-gpu/src/streamline.rs` (2,251 lines, plus abi.rs and plan.rs), switch `VICTORY_DLSS=1`, default off.
   - It came in with mod14fg. Its pick list fc8b9caeb (readmet3xt-lab, "DLSS and DLSS Frame Generation through NVIDIA Streamline") is the SR code, not only FG.
   - [Vice-Tay #217](https://github.com/TaynanGT/Vice-Tay/issues/217) was skipped correctly. It is only an NGX shutdown fix for Vice-Tay's own direct-NGX module, which we don't have and don't need.
2. **"DLSS run on dev.16: 0 upscales, broken" (WORKBOARD 05:35, HANDOFF-10 item 5) is wrong.** It was read from the first ~40 s of the log.
   - LOG `bvh-runs\20261129-041515-0.2.0-dev.16-dlss-series-s-play\victory.log` (RTX 5080, Series S, VICTORY_DLSS=1, THIN=1):
     - "DLSS: upscaling recorded in place of the title's FidelityFX" at +51 s.
     - From world entry (+3 min), "DLSS per frame: 1.00 upscalings by DLSS, 0.00 failed, 0.00 left to the title's FidelityFX".
     - 13,835 upscalings by DLSS, 0 failed, about 18 min, median 21.7 fps over 216 frame lines.
   - What was misread: `getOptimalSettings 0x0` is one startup warning before the title's sizes are known. `presentCommon() was not observed` is Streamline housekeeping (fix: `VICTORY_STREAMLINE_PRESENT=1`, already in our tree). Neither one stopped DLSS.
   - **Nobody has looked at the picture of that run.** Leaf flicker under DLSS has never been judged.
3. **"Renderer 7 → leaf flicker → TAA forced" stands.**
   - DLSS needs renderer 7: it takes over the title's FidelityFX dispatch.
   - With DLSS available, run.rs ignores `VICTORY_RENDERER_TEMPORAL=1` and prints that it did.

## 1. Console contract (kit = source of truth)

**The kit defines no upscaler or temporal-AA interface.** There is no FSR, FidelityFX, DLSS, DirectSR or motion-vector API in any header.
- FILES.txt has no ffx/fsr/fidelityfx header. The `DirectSR` and `DLSS` greps over the kit return 0 files.
- Upscaling and TAA are **title shader code plus title-shipped libraries**. The kit only gives advice and samples for them.

| Topic | Kit says (own words) | Path |
|---|---|---|
| FSR on Series consoles | FSR 2 is temporal. It **takes the place of TAA** in the pipeline. It needs a per-frame projection jitter and per-pixel motion vectors. Costs are listed: Series S 720p→1440p is 2.00 ms, 960p→1440p is 2.52 ms. Don't upscale to 4K on S; 1440p is a good target. FSR also hides VRS squares on S. | DOCS `[kit-ref:382200ae]` ~l.120-160, 184 |
| ATG FSR builds | Use ATG's Xbox-tuned FSR 2.2.1 sample rather than the public one (about 0.2 ms saved). Upscale below 4K and let the display scaler do the rest. In a custom integration, its auto-exposure and dilated-velocity/previous-depth passes can go on async compute, and can start early if MVs and depth are final after the G-buffer. There is an ATG FSR3 frame-interpolation sample. | DOCS `[kit-ref:43b0400f]` ~l.506-526 |
| FSR4 | New sample: FSR4 is ML upscaling on Series X\|S, better temporal stability and less ghosting than 3.1, a starting point for titles | DOCS `[kit-ref:30b1eb98]` ~l.87-89 |
| Samples | AMDFidelityFX_SuperResolution, _FSR3FrameInterpolation, _CAS, _CACAO, _VariableShading; **TemporalAntialiasing** (TAA plus stability fixes); DynamicResolution; Antialiasing (SMAA/FXAA). The sample code itself is not in the kit unpack. | DOCS `[kit-ref:103f9f34]` ~l.92-161 |
| TAA with VRS | With TAA, bias the pixel centre toward the frame's true sample using `RSSetShadingRateX` with the PIXEL_CENTER_OFFSETS settings. Under VRS, use coarse rather than sub-pixel jitter. | gpu-performance-tips l.430; DOCS `[kit-ref:c694dc7e]` ~l.671-748; INC `d3d12_xs.h` ~l.27360-27530 (settings types, the 4-bit centre offsets, RSSetShadingRateX) |
| System scaler (the only console-side upscale) | Display planes take a source rectangle and a scale filter (Lanczos-6 by default; bilinear, SINC4, Lanczos 4/6-soft/8/10). The hardware limit is 1:16 up and 4:1 down. | INC `d3d12_xs.h` l.680-688 (DXGIX_PRESENT_UPSCALE_FILTER_*), l.17520-17601 (D3D12XBOX_PRESENT_PLANE_SCALE_FILTER / ScaleFilter); DOCS `[kit-ref:ddbd1a56]`; `[kit-ref:80ad49f6]` l.63 |
| Dynamic resolution | Change the input size when there is motion, scale horizontally, and keep headroom | DOCS `[kit-ref:51d021ec]` ~l.470-482 |
| Video "super resolution" | A video-processor auto flag only. Not for 3D. | INC `d3d12video_xs.h` l.373 |

**What this title does.** LOG dev.16-dlss, plus CODE `crates/victory-hle/src/modules/fidelityfx.rs` and trustno1 `docs/dlss.md`. Verified by our own run, not by the kit.
- **Renderer selection (title+0x7e9421):**
  - Renderer 7 is the FidelityFX path. The title picks it only on Series S (device-type test at +0x75140) when a capability bit is set.
  - Renderer 6 is the title's own temporal upscale (Series X's path, and our `VICTORY_RENDERER_TEMPORAL=1`).
- **Libraries:** the title imports AMD's FFX API from its own package, `amd_fidelityfx_loader_xbox.dll`.
  - It uses five functions: ffxCreateContext, ffxDestroyContext, ffxConfigure, ffxQuery and ffxDispatch.
  - It loads `amd_fidelityfx_upscaler_xbox.dll` itself. That is FSR4, an fp8 ML model with 29 pipelines in an FSPX/ACCC container, about 20 passes a frame.
  - Its shipping tables accept only 1280x720 (or 1920x1080) in and 1920x1080 out.
- **Context:** flags 0x29 = HDR, inverted depth, auto-exposure. Motion vectors are at render size and not jittered. Max render 1280x720, max output 1920x1080.
- **Dispatch (one a frame):**
  - Inputs: colour R16G16B16A16F, depth R32G8X24 (D32 float with stencil), motion vectors R16G16F, output R16G16B16A16F.
  - No reactive mask (`reactive=false`). No exposure texture (auto).
  - Constants: jitter, MV scale (vectors are in render pixels; normalised 1/1280, 1/720 for Streamline), near 10000 / far 0.15 (inverted), vertical FOV 0.866 rad, reset, frame time, pre-exposure.
  - The first dispatch had **jitter (-0, -0)**. Later values are not logged.
  - The title asks one query, kind 0x10004 (jitter phase count), and its own DLL answers it.
  - No camera matrices are passed.
- **So:** every input DLSS needs is in the title's FidelityFX dispatch.
  - DLSS replaces exactly the title's FSR4 call, in its command list, at the same place.
  - No title shader is touched. The title's TAA (renderer 6) is not used on that path.

## 2. Working DLSS SR implementations in the forks

| Source | How it works | Licence | [T] results | Known problems |
|---|---|---|---|---|
| **readmet3xt-lab/foxhound → trustno1-coder/VIctory-NVIDIA (Streamline route, ours)**. Base: fc8b9caeb, d11233aa2, 4fcaebdb5 (11-26). Fixes on trustno1 main up to 41adb5516 (11-29). | **Hook:** the title's ffxDispatch of an upscale. The HLE binds its imports of the FFX loader to ours, and DLSS takes only the upscale. **Recording:** DLSS SR is recorded as a `list::external` step in the title's command list, in place of FSR4 (in-stream under THIN). **Inputs:** colour, depth, MVs, exposure, reactive (if given) and output come from the dispatch; jitter, MV scale, near/far/FOV and reset from its constants; HDR, inverted depth and auto-exposure from the context flags. **Loading:** Streamline 2.14.16 (manual hooking) from a user folder, after an Authenticode check; it fails soft. **Scale:** `native_1440p::prepare_upscaler` (from DexNom) forces renderer 7 and the mode's scale. | GPL-3.0 (repo). DexNom parts GPL-3.0-or-later. The ABI is hand-written from the Streamline headers (MIT). No NVIDIA file is in the repo. | readmet3xt 4070 SUPER, Series X 1706x960→1440p Quality: 1.00/frame, gameplay 43.8→38.1 ms, cutscene 50.3→41.3 ms. trustno1 5070, Series X 1440p Quality: 26-30 fps. RedLynx22 4080S, Series S 1440p Performance + FG 2x: 1 h 43, median 20.1 fps, no crash (#1605). TuckNasty 4080: 2.5 h stable, 18.9-20 fps. **Ours: RTX 5080, Series S, Quality 720→1080: 13,835 upscalings, 0 failed, 21.7 fps median, 18 min, picture not judged.** | Series S DLAA (1080p scene) stops the title at start (#663/#710/#1512 → 8d520acf7). Result 39 "out of VRAM" was taken as a failure, so list state was not replayed (#788 → 374806cad). A driver DLSS override shrinks the optimal size and every upscale is dropped (black) (#558 → 3f4c5bc86/cd02cc3a1). Exit crash 0xC0000005 after Streamline shut down. 5080 v2026.11.29.01 red/green squares on glass at 4K Ultra Perf, not isolated to DLSS (#2275). "Trees disappear for a frame" on v.29.02/.03 with DLSS on Series X (#3142/#2943), a build regression not shown to be DLSS. |
| **TaynanGT/Vice-Tay (direct NGX)**: `fidelityfx/dlss.rs` 2,912 lines (3236af669, 11-27) and #186/#217/#227 | Same hook point: the FidelityFX create/query/dispatch. It answers the title's queries with FidelityFX formulas. It calls NGX directly: loads the driver's `_nvngx.dll` and calls the parameter object's C++ vtable. Inputs are mapped one to one, with jitter in render pixels and the reactive mask as BIAS_CURRENT_COLOR. Switch `VICTORY_DLSS_4K` / Series S. | GPL-3.0 | 4070 Ti SUPER, Series S Quality + FG: 1,000+ frames, clean exit after #217. 5070 Series S Quality. | NGX crashes in Init without an application copy of nvngx_dlss.dll (#186: required). Exit fault in Shutdown1 (#217/#227). The NGX ABI is hand-made from NGX header facts. A different module from ours: a rewrite, not a port. |
| [Marvisak/VIctory #1704](https://github.com/Marvisak/VIctory/issues/1704) / #1715 (marquezinii) | FidelityFX → DLSS through Streamline (#1868 stacked) | GPL-3.0 | none found | OPEN since 11-24, not merged ("loading external code is the maintainer's call") |
| avatarmanz AVZ #203 (scout note; repo no longer resolves) | DLSS or a stretch in place of the title's 10 ACCC/FSPX passes | GPL-3.0 | 3070 Ti: FSR4 passes cost 150-250 ms a frame on wave32 | not checkable now |
| Derivatives: OtavMacedo/VItoria-Spark #63, valouddsite/VIctory-Belobug-Nvidia #63 | Streamline SR (VICTORY_DLSS), the same lineage | GPL | none read | none read |

**XCL:** nothing was taken. The XCL FSR4 notes in `xcl-next` are excluded by the XCL rule. cool_fox and coolfox: no DLSS code.

## 3. Our tree (build-max-batch3), read only

**Present** (CODE, all default off, nothing changes unless `VICTORY_DLSS=1` or `VICTORY_FRAMEGEN=1`):
- **`victory-gpu/src/streamline.rs` + `abi.rs` + `plan.rs`:**
  - SR and FG.
  - Switches: DLSS_MODE/PRESET/JITTER/MV/REACTIVE, STREAMLINE_DIR/LOG/PRESENT, FRAMEGEN_HUDLESS.
  - Authenticode check (`verify_signature`, l.485).
  - `upscale` (l.784) → `record` (l.1016).
  - A per-second DLSS line.
  - `victory upscaler-check`.
- **`victory-gpu/src/external.rs`:** the external-work helpers.
- **`victory-hle/src/modules/fidelityfx.rs`:**
  - The `Interpose` of the five FFX imports.
  - The shipping-size clamp, so the context is made at 1280x720→1080p.
  - A first-dispatch log.
- **`apps/victory/src/run.rs` l.60-110:** loads Streamline first. `VICTORY_RENDERER_TEMPORAL` is ignored when DLSS or FG is available.
- **`apps/victory/src/renderer_temporal.rs`:** the renderer 6 patch (#1299).
- **`play-coolfox/Get-DLSS.cmd/.ps1`:** downloads from NVIDIA-RTX/Streamline only, into `%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64`, with the licences saved beside the files. **They are already there on this PC:** 8 DLLs plus license.txt, nvngx_dlss.license.txt, reflex/nis licences.
- **`Play-mangrove-fg.cmd`:** sets STREAMLINE_DIR.

**Missing** (trustno1 main):
- **`native_1440p::prepare_upscaler`** (from d11233aa2, which mod14fg took only partly).
  - Without it the scene size can't be changed, so `VICTORY_DLSS_MODE` only names the mode. On Series S the title's own 1280x720→1080p is already exactly Quality.
  - On Series X the title never takes renderer 7, so DLSS does nothing there.
  - It also explains why our FG "at the dlaa scale" never hit the Series S DLAA crash: the scene stayed 720p.
- **SR fixes**, with how each would apply here (from a `git apply --check` simulation):
  - 6bf7ecbbb, find the upscale description anywhere in the chain: **clean**.
  - 07177e925, `upscale_fallback.rs`, a bilinear pass when DLSS refuses on a clamped context, so the picture is not frozen: **clean**.
  - 3f4c5bc86, range fallback for a driver override, `VICTORY_DLSS_RANGE`: **clean**.
  - cd02cc3a1, its per-frame cache fix: conflict.
  - **374806cad**, result 39 counted as done: conflict, small. **This matters on our 16 GB card**, which runs at 13.6-14.3 GB of a 14.1 GB budget.
  - c1cbdc9d1 streamline.rs part, DLSS off for the run when the driver refuses nearly all upscales: conflict, about 76 lines.
  - Not needed without prepare_upscaler: 8d520acf7/de218156b/e221b34c3 (the DLAA guards), 3cde852dd, 36171a2f6.
  - Optional: dbb16fe1b (preset auto).
  - FG-only, later: 553020f8c and #2938.
- **Diagnostics gap:** jitter is logged only at the first dispatch, which read (-0, -0). A title that never jitters would starve DLSS (and FSR4) of sub-pixel detail on thin leaves. This needs a log line.

## 4. Port plan (rule 3: the working recipe whole)

The recipe is the trustno1 Streamline route, and it is already in our tree and ran 18 min on our card. So the plan is two parts:
- **(A)** finish the recipe with its SR fixes;
- **(B)** the one judge run the user never had.

All of it is active only under `VICTORY_DLSS=1` (default off). There are no victory-shader changes, so no shader-cache change.

**Batch DLSS-1** (one branch off the current baseline, `cargo build` only; source trustno1-coder/VIctory-NVIDIA main, GPL-3.0, `cherry-pick -x`):
1. 6bf7ecbbb (clean).
2. 07177e925 (clean: new `upscale_fallback.rs`, plus lib.rs and fidelityfx.rs).
3. 374806cad (manual: one match arm and the warning in `record`'s result handling).
4. 3f4c5bc86 (clean) followed by cd02cc3a1 (manual).
5. The c1cbdc9d1 streamline.rs part (manual, optional).
6. Ours, small:
   - jitter of the first 16 dispatches, and a per-second count of dispatches with zero jitter, in the DLSS line;
   - launcher `Play-<baseline>-dlss.cmd` with `VICTORY_DLSS=1`, `VICTORY_DLSS_MODE=quality`, `VICTORY_STREAMLINE_DIR=%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64`, `VICTORY_STREAMLINE_PRESENT=1`, and the log targets `victory_gpu::streamline=info,victory_hle::modules::fidelityfx=info`. `RENDERER_TEMPORAL` stays unset; it is ignored anyway.

About 450 lines, mostly clean picks. Pass the frames/log hints to the flicker agents.

**Later, only if the judge is good:**
- **Phase 2, scene scale** (Performance on S, or Series X): prepare_upscaler from d11233aa2 together with 3cde852dd, 8d520acf7, de218156b, e221b34c3 and 36171a2f6, ported whole. It is byte-checked against the stock bytes.
- **Phase 3, FG:** our FG pieces plus #2938 (re-arm) and 553020f8c, once the base is at least about 30 fps. At an 18 fps base, FG artefacts and stutter are expected (#3200 is the same report).

**Expected effect** (CPU-bound game):
- **fps about flat against TAA:**
  - The render size is the same (Quality on S = the title's own 720p).
  - FSR4's passes and their copy-back go away under DLSS, as under TAA. dev.16-dlss copied back 9-12 ms and 8-12 MB, against 13.6-13.9 ms on FidelityFX; ba360f5f2 measured 21.6→0.8 MB.
  - So DLSS is better than renderer 7, and about equal to renderer 6.
- **Picture:** DLSS (NGX 310.9.16, default preset) instead of the title's TAA. Expect sharper and steadier fine detail if the title jitters, and some softness if jitter is really 0.
- **Leaf flicker:** this is the open split from WORKBOARD 02:58, which this run answers.
  - Gone under DLSS: the flicker lives in our run of FSR4, its translated passes (UP #3401/#3402 class).
  - Still there: it lives in the inputs (depth twin, masks, MVs) → hand to the flicker work.

**Risks:**
- **Licensing:** **never ship NVIDIA binaries in Mangrove or rtx5080 zips.**
  - `nvngx_dlss.dll` / `nvngx_dlssg.dll` are under the NVIDIA RTX SDKs License (local copy `%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64\nvngx_dlss.license.txt`):
    - §1c and §2c: distribution only inside an application, under terms at least as protective as NVIDIA's;
    - §4e: the SDK may not be made subject to an open-source licence.
    - That cannot be met in a GPL-3.0 release.
  - The Streamline `sl.*.dll` files are MIT (license.txt) and could legally be shipped with the notice, but there is no need.
  - Keep the user download (Get-DLSS.cmd from NVIDIA's own GitHub release, licences saved beside the files). Add a release check: no `sl.*.dll`, `nvngx*`, or `*.license.txt` from NVIDIA in the zip.
  - Our code (hand-written Streamline ABI, MIT headers) is GPL-compatible.
  - Don't adopt Vice-Tay's NGX-header-derived ABI.
  - `DEFAULT_DIR` (`C:\dev\sdk\...`) is a dev path. Public launchers must set STREAMLINE_DIR.
- **VRAM near the budget:** result 39 without 374806cad gives broken lists → port it first.
- **BAD state:** picture verdicts on a warm launch can be library artefacts (WORKBOARD 02:07). **Judge on a cold cache, or with the sampler fix, or with `VICTORY_LIBRARY=0`.**
- **Never set DLAA on S.**
- **Others:** an exit crash at close; and STREAMLINE_PRESENT=1 proxies our swap chain (two-plane Series S present untested in our tree). Drop it if the present fails.

**One-run judge** (about 6-7 min, Series S, same exe hash as the baseline plus batch DLSS-1, cold or GOOD state):
- **Answer lines, timed from LOG dev.16:**
  - +5 s: "DLSS Super Resolution is supported" and "loaded".
  - +6 s: "the title made its upscaler … [1280,720] [1920,1080]".
  - About +40 s: the first-dispatch line with jitter. The new jitter lines follow.
  - About +50 s: "upscaling recorded in place of the title's FidelityFX".
  - About +3 min (world): "DLSS per frame: 1.00 upscalings by DLSS, 0.00 failed".
- **Stop at once** if "failed" is above 0 for more than 10 s, "0.00 by DLSS" continues after world entry, or out-of-VRAM warnings repeat.
- **User's eye**, at the tree spot where FidelityFX flickered and TAA did not (dev.11/dev.12 runs):
  1. Do the leaves flicker?
  2. Standing still: wires and signs, sharp and steady against TAA?
  3. Camera turn: trails or ghosting?
- **One frame line** at the heavy spot (-2099.18, -5535.08, 5.81), against the TAA baseline at matched draws.
- Then STOP-RUN.
- **Decision:**
  - No flicker and a picture at least as good as TAA → DLSS Quality as an opt-in launcher (TAA stays the default), then phase 2/3.
  - Flicker stays → the cause is in the inputs; hand it to the flicker work.
  - DLSS fails → read the log and fix.
