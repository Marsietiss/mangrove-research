# FSR-FG-UPSCALE-1: AMD FSR upscaling and FSR frame generation, found and built

2026-12-06, Opus 5.5 (difficult implementation). User: "opus for the parked FSR fg and upscaling too".
Branch `max/fsr` in worktree `build-fsr`, from integration 2f08ee7f6. No game was run (agents never launch).
Labels: KIT / MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim (CLAUDE.md).

## 1. Sources used
- Notes graph (graphify-notes MCP): query "FSR frame generation FidelityFX upscaler parked" -> MAX-DLSS-1/3, fidelityfx.rs, fsr_4k.rs, MOD14FG board line. Then grep of `notes\` (recursive), WORKBOARD.md, `archive\workboard\`, AGENT-LEDGER.md, ORPHANED-TASKS.md, SCOUT-INTEL.md, `scout-applied\`, MAX-*.md for FSR / FSR3 / FSR4 / FidelityFX / framegen / XeSS / gecko.
- Kit graph (graphify-kit MCP): only "[REDACTED: kit quote]" in the xdd2024 GPU performance talk; the kit defines no upscaler, TAA, FSR or frame generation interface (KIT, already confirmed in MAX-KITCHECK-1.md rows 110-119). The title's FSR is title code. Contract: SILENT (no rule in docs/contracts covers the upscaler or our present). What the title can see does not change: its own FidelityFX context and queries are still answered by its own DLL. Only the dispatch it asks for is recorded by someone else into the same output, as DLSS already does.
- Code graph: not needed beyond the files the brief named; read by hand: streamline.rs, hle fidelityfx.rs, host.rs present path, run.rs.
- Exa: not used. The SDK facts come from the donor's fetch script (AMD's GitHub URL + tag) and the SDK's public header layouts as the donors carry them. Nothing needed a web answer that the donors did not already pin.
- git: `git branch -a`, `git log --all --grep fsr`, `git log --all -- '*fsr*'`; `merge-base --is-ancestor` against integration.

## 2. What exists, where, and why it was parked
| piece | where | in integration? | parked why (label) |
|---|---|---|---|
| DLSS SR + DLSS FG (Streamline), FG HUD tags, live framegen 2x-4x | streamline.rs (+ mod14fg content: VICTORY_FRAMEGEN_UI/X/MV) | yes | ships |
| FSR 3 frame generation (FidelityFX frame interpolation swap chain) | upstream VIctory-NVIDIA 29d8dbf7 (trustno1-coder), gurvan/trustno1 lines (c2717306a FSR4 FG on AMD, a30a8eca4 Alt+Enter, 12e9a1c9f fg_rect, de411dd3b, 2c28b27d7, 98bed0eab); donors `ref\foxhound` streamline/fsr.rs 919 + fg_rect.rs 657, `ref\darner` fsr.rs 1353 + fsr/camera.rs | NO (none of these commits are ancestors of integration) | DARNER-VISUAL-1.md "Not ported": I_Lim (size, swap chain replacement, AMD's signed DLLs at run time, the line of submissions); "on the RTX 5080 DLSS FG covers it". Never called impossible. |
| FSR PC upscaler (host FidelityFX runtime serving the title's ffxDispatch) | lobomfz-xmem de3193a VICTORY_FSR_HOST (AUDIT-LOBOMFZ-XMEM.md L46: commit read, not ported); larp/CNF `crates/larp-gpu/src/fsr.rs` + `ffx.rs` (GPL-3.0-or-later); [trustno1 #2248](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2248) "PC FSR 4 turning on for Series X" (15aef6308) | NO | never scheduled: audit listed it as unread / not ported (U_Lim: never tried). |
| CNF FSR FG without the AMD swap chain (`fsrfg.rs`) and MVFG (any-GPU motion-vector FG) | `ref\cnf-20261205` | NO | GIMZZY-1.md: "not in scope" (I_Lim). |
| `codex/fsr4-demand-readback`, `codex/fsr4-guard-unwatched` | local branches, 11-27 | n/a | NOT FSR features: memory work named after the title's FSR4 block (readback / watch of its 0x1420000 block). Nothing to port for this task. |
| `taynan/review/gecko-upscaler-123` | remote branch | n/a | not read in this task (U_Lim: content unknown); the donors above cover FSR. |
| XeSS | none found anywhere | n/a | - |

What the console title does (CODE + MEASURED from earlier logs, MAX-DLSS-1.md, fidelityfx.rs):
- Series S: renderer 7 = the title's FidelityFX path. It loads `amd_fidelityfx_upscaler_xbox.dll` itself: FSR 4, an fp8 ML model with 29 pipelines and ~20 passes a frame, run through our shader translator. The shipping tables take only 1280x720 in and 1920x1080 out (shipping_sizes in fidelityfx.rs). So the internal resolution in Series S mode is 1280x720 -> 1920x1080, a ratio of 1.5 = FSR "quality".
- Inputs at the dispatch: colour, depth, motion vectors, exposure, reactive, transparency, output; jitter, MV scale, sizes, frame time, pre-exposure, reset, near/far/FOV, flags. These are the public FidelityFX API layouts (0x1b0 bytes), the same as AMD's PC runtime. DLSS already reads them at that hook. FSR reuses them unchanged.
- No render-scale patch exists in our tree: `VICTORY_DLSS_MODE` reaches only the log (LAUNCHER-DESIGN R2). So an FSR "quality mode" switch could not change anything (I_Lim: a renderer scale patch would be needed). The log names the ratio the title asks for instead.

## 3. Built (max/fsr)
New files in crates/victory-gpu/src/streamline/:
- `choice.rs`: pure parsing. `VICTORY_UPSCALER` = unset (Legacy: VICTORY_DLSS decides, byte-identical) | dlss | fsr (fsr3/fsr4 aliases) | title / off / none | taa. `VICTORY_FSR_FRAMEGEN` = 0|1. `effective()` mapping, `quality_name()`, `sharpness()`.
- `ffx.rs`: AMD FidelityFX DX12 runtime loader. Signature check (our Streamline `verify_signature`), effect DLLs first, then the loader, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR|SYSTEM32. Also: versions / provider queries, resource description, state and format maps. Port of CNF ffx.rs + foxhound loading.
- `fsr_sr.rs`: FSR upscaling recorded through `crate::list::external` at DLSS's place, with the same input preparation as DLSS `evaluate` (prepare_input, host_texture, legal state). Contexts are made per title context from the first dispatch's sizes and the title's own create flags. A context that is outgrown is retired and destroyed only when the title's context goes, after `finish_submitted`. Live `fsr_sr_hold` (0|1) and `fsr_sharpness` (0..1, RCAS).
- `fsr_fg.rs`: port of foxhound fsr.rs (FSR 3/4 frame interpolation swap chain, prepare v2, configure, retire on resize). It uses the shared runtime. Live `fsr_fg_hold` (0|1), `VICTORY_FSR_FRAMEGEN_DEBUG`. Not ported: fg_rect (letterbox generation rectangle): the whole back buffer is generated (I_Lim, optional).
Wiring (all no-ops with the switches unset):
- streamline.rs: Asked gets upscaler / fsr / taa / fsr_framegen / fidelityfx_dir. Available gets fsr / fsr_framegen.
- `init` loads AMD's runtime only when asked.
- `serving()` and `upscaling()` also cover FSR (title imports are served; Series X context is clamped as for DLSS).
- `upscale()` diverts to `upscale_fsr` only when FSR SR is active, or FSR FG notes without DLSS taking the upscaling. With DLSS taking it, FSR FG's noting rides DLSS's path.
- `Noted` carries `frame_ms`. `fresh_inputs()` is added for FSR FG.
- `upscaler_destroyed` frees FSR contexts.
- `shown_per_frame` reports 2 under FSR FG.
- The frame-rate line gets the FSR lines.
- host.rs (4 sites): fsr_fg::resizing at ResizeBuffers; fsr_fg::before_present before copy.close; tearing off when FSR FG is loaded; the swap chain is made by FidelityFX when FSR FG is loaded and DLSS FG is not ready (Alt+Enter not taken).
- apps/victory run.rs: FSR availability counts as an upscaler for the renderer-temporal override. `taa` = VICTORY_RENDERER_TEMPORAL=1. One stdout line `upscaler VICTORY_UPSCALER=...`, printed only when a new switch is set.
- Mod menu and control port: the three new Live switches go through the switch registry (Advanced page, `set_switch` / `list_switches`). DLSS's own rows are unchanged.

Switches (defaults = today's behaviour):
| switch | values | default | live |
|---|---|---|---|
| VICTORY_UPSCALER | dlss, fsr, title/off, taa | unset (VICTORY_DLSS decides) | launch |
| VICTORY_FSR_FRAMEGEN | 0, 1 | 0 | launch |
| VICTORY_FIDELITYFX_DIR | folder | `fidelityfx` beside the exe | launch |
| VICTORY_FSR_FRAMEGEN_DEBUG | 0, 1 | 0 | launch |
| fsr_sr_hold (VICTORY_FSR_SR_HOLD) | 0, 1 | 0 | live |
| fsr_sharpness (VICTORY_FSR_SHARPNESS) | 0, 0.25, 0.5, 0.75, 1 | 0 | live |
| fsr_fg_hold (VICTORY_FSR_FRAMEGEN_HOLD) | 0, 1 | 0 | live |

AMD runtime (never committed): FidelityFX SDK **v2.4.0** (MIT), `https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/...`, as Darner's `scripts\get-amd-fsr.ps1` fetches it. Files: `amd_fidelityfx_loader_dx12.dll` (SHA-256 E2191D3C...1ECB in that script), `amd_fidelityfx_framegeneration_dx12.dll` (E6843252...7BB6), and `amd_fidelityfx_upscaler_dx12.dll` from the same tag (hash not pinned in that script: record it when fetched). On the RTX 5080 the loader offers FSR 3.1.x for upscaling and FG. FSR 4 ML upscaling/FG is offered by AMD's DLL on RDNA 4 only: I_Lim/U_Lim (AMD's packaging; other builds of the model run elsewhere), NOT H_Lim.

Credits: VIctory-NVIDIA 29d8dbf7 (trustno1-coder, GPL-3.0) via foxhound; a30a8eca4 (adwen-007); larp/CNF ffx.rs and fsr.rs (GPL-3.0-or-later); lobomfz-xmem de3193a (idea). No mandy code.

## 4. Tests (targeted, no card)
choice::tests (7: unknown upscaler / framegen value must fail; fsr never asks DLSS; Series S sizes = quality), ffx::tests (5: layouts, state map incl. an input never told writable, formats, describe, missing folder must fail), fsr_sr::tests (4: fit must-fail on larger render / other output / other flags; dispatch layout = title's; unwanted never active), fsr_fg::tests (3: layouts, flags carry-over with must-fail HDR/inverted, nothing runs unless loaded). Plus the existing switches:: and host::modmenu tests (registry must accept the new declarations). Result: see the WORKBOARD line.

## 5. Contract and standing rules
- FPS-A1 (60 FPS at <= 16.67 ms WITHOUT frame generation) is NOT met by FSR FG. FG is a play-feel feature and is reported separately. Every contract number is taken with VICTORY_FSR_FRAMEGEN unset.
- FSR SR may change GPU time (FSR 3.1 compute on the host vs the title's translated FSR 4 passes, which cost 150-250 ms/frame on wave32 cards per tarmanz, and ~2 ms console-side). That is a perf claim only after a measured run (GUESS until then).
- Picture claims need the user's eye.

## 6. The run the conductor should do (self-check, then eye)
Rig folder: put the three AMD DLLs in `<rig>\play-coolfox\fidelityfx\` (or set VICTORY_FIDELITYFX_DIR). Integration exe after the train. Profile = FAST + `VICTORY_UPSCALER=fsr` + `VICTORY_FSR_FRAMEGEN=1` (+ line of submissions, `VICTORY_ASYNC_SUBMIT=1` or THIN as FAST has it). One launch, helipad.
Log lines (in this order):
1. stdout `upscaler       VICTORY_UPSCALER=fsr: FSR upscaling on, FSR frame generation loaded ...` (else: "asked, not available" -> the log names the missing file or signature).
2. `FSR upscaling: AMD's FidelityFX runtime loaded (signatures valid)` and `FSR frame generation: AMD's FidelityFX runtime loaded`.
3. `FidelityFX: the title's import goes through ours` x5 (imports served).
4. `FSR frame generation: our swap chain is FidelityFX's frame interpolation swap chain` (with api 4.0.0 or 3.1.7).
5. ~+40-50 s: `FSR upscaling: its context was made` (render [1280,720], output [1920,1080], quality "quality", runs = "FSR 3.1.x" on the 5080) and `FSR upscaling: recorded in place of the title's FidelityFX` (dispatch 1..3).
6. `FSR frame generation: its context was made`, `first frame prepared from depth and motion vectors`, `FSR frame generation switched on=true`.
7. Per frame-rate line: `FSR per frame: 1.00 upscalings by FSR, 0.00 failed` (dispatched each frame) and `FSR frame generation per frame: ~1.00 presents with generation on (2 shown each)` = presented vs rendered. Also `get_stats` / PresentMon shown fps ~2x rendered.
Must-fail controls inside the same launch: `set_switch fsr_sr_hold 1` -> "held" rises to ~1.00, "upscalings by FSR" drops to 0, and the title's own FSR4 runs (its leaf flicker returns: positive control). `set_switch fsr_fg_hold 1` -> "plain" ~1.00, generation on 0.
Eye check (user): leaves/wires sharp and steady vs the title's own (hold 0/1 A/B), no ghosting on camera turns, the HUD does not wobble with FG on (Series S two planes = hudless given), no tearing/pacing lines (DEBUG=1 draws them on purpose), then `fsr_sharpness 0.5`.

## 7. Not verified / left
- NOTHING ran on a card: no picture, no ms, no log line from a real game. Every behaviour above is CODE.
- Compiled and tested only as stated on the board line.
- fg_rect letterbox rectangle not ported (I_Lim). Series X: FSR SR on clamped contexts untested (the context is made at the title's asked sizes on the host; fine in CODE).
- `view_space_to_meters` passed as 1.0 (GUESS). The title's own value is not carried in `Upscale`.
- Card time of FSR's dispatch is not stamped (DLSS has gpu_stamp; FSR does not yet).
- Thread safety: the FSR SR context is used under one Mutex across list-recording threads. FSR FG is used under its own lock at the present. FidelityFX contexts are not thread-safe, so both are serialized (CODE).
- The CNF no-swap-chain FG and MVFG (any GPU) were not ported (I_Lim: size). They are the route if AMD's swap chain fights our pacing.
- Upscaler DLL hash not pinned.
