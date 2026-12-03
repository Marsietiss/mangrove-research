# MAX-DLSS-2: DLSS batch ported (branch exp/max-dlss, no exe built)

Worktree `W\build-max-dlss`, branch `exp/max-dlss` from exp/max-batch3 (80ec5c981). Own target dir `W\target-max-dlss`. Source trustno1-coder/VIctory-NVIDIA main (41adb5516), GPL-3.0. Author Marsietiss (noreply), Credit: lines in each commit, neutral subjects. All code inactive unless `VICTORY_DLSS=1` (default off = old path). No exe built; the MAX session merges and builds once.

## Commits (oldest first)
| New | Source | What | Port |
|---|---|---|---|
| 2c203bd6d | 6bf7ecbbb (trustno1-coder line) | find the upscale description anywhere in the chain | clean |
| ecc0c46e4 | 07177e925 (trustno1-coder line) | `upscale_fallback.rs`: bilinear pass when DLSS refuses on a clamped context | clean |
| bba47f660 | 3f4c5bc86 (jhon17parizotto-byte) | range fallback for a driver override (`VICTORY_DLSS_RANGE`) | clean |
| 3b9a288bc | 374806cad (Manley.B) | result 39 (out of VRAM warning) = upscaling done; warning once; count in the per-second line | manual: our tree has no NGX_FAILED/give-up block (c1cbdc9d1, not taken), so only the OVER_BUDGET parts and the test came over; docs/dlss.md does not exist here, not added |
| 45e784bee | cd02cc3a1 (jhon17parizotto-byte) | cache raw optimal/min/max, decide range fallback per frame | applied clean after 3f4c5bc86 |
| 9409af90e | ours | jitter diagnostics | below |

Not taken: c1cbdc9d1 streamline.rs part (optional), phase 2/3 pieces (prepare_upscaler, DLAA guards, FG).

## Ours: jitter log
- `DLSS: jitter of an early dispatch` (info, target victory_gpu::streamline) for each of the first 16 DLSS dispatches: dispatch number, jitter, mvec_scale.
- The per-second line `DLSS per frame: ...` now ends with `; N.NN of them with zero jitter` (fraction per frame of dispatches with both offsets 0).
- Reading: zero jitter on the first dispatch only (title warm-up) is fine; zero for all means the title never jitters, so DLSS has no sub-pixel detail (some softness, thin-leaf shimmer not fixed by DLSS).
- Kit check: nothing changes what the title is handed; the hook only reads the title's own FidelityFX dispatch constants (kit has no upscaler interface; FSR/TAA are title code).

## Tests
`cargo test -p victory-gpu --lib streamline` with CARGO_TARGET_DIR=W\target-max-dlss, BUILD-HOLD taken around it : 14 passed, 0 failed (jitter commit included).

## Launcher
`W\play-coolfox\Play-max-dlss.cmd` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\Play-max-dlss.cmd` (identical, CRLF, ASCII, no tabs). Byte copy of Play-max-batch3-fresh.cmd with: RUN tag `max-dlss`; `VICTORY_CACHE_DIR=%W%\bvh-runs\cache-max-dlss-%TS%` (new empty folder per launch); `VICTORY_DLSS=1`, `VICTORY_DLSS_MODE=quality` (never DLAA on S), `VICTORY_STREAMLINE_PRESENT=1`, `VICTORY_STREAMLINE_DIR=%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64` (as Play-mod14fg); log targets add `victory_gpu::streamline=info,victory_hle::modules::fidelityfx=info`; `VICTORY_RENDERER_TEMPORAL=1` of the template removed (ignored under DLSS anyway). It warns if sl.interposer.dll is missing (run Get-DLSS.cmd; downloaded from NVIDIA's own release, files are on this PC already).

## Licence
No nvngx_dlss.dll, nvngx_dlssg.dll, sl.*.dll or NVIDIA licence file was added to the repo or any release folder. Streamline comes from the user's Get-DLSS download in %LOCALAPPDATA%. Release check to keep: no `sl.*.dll`, `nvngx*`, NVIDIA `*.license.txt` in Mangrove/rtx5080 zips.

## Judge (from MAX-DLSS-1, one run, ~6-7 min, Series S, cold cache)
Answer lines: +5 s "DLSS Super Resolution is supported"/"loaded"; +6 s "the title made its upscaler ... [1280,720] [1920,1080]"; ~+40 s first-dispatch line and the new jitter lines; ~+50 s "upscaling recorded in place of the title's FidelityFX"; ~+3 min (world) "DLSS per frame: 1.00 upscalings by DLSS, 0.00 failed".
Stop at once: "failed" above 0 for more than 10 s; "0.00 by DLSS" after world entry; repeated out-of-VRAM warnings (note: the single 39 warning is now expected on a 16 GB card and is not a failure).
User's eye at the tree spot where FidelityFX flickered and TAA did not: (1) leaves flicker? (2) standing still: wires and signs sharp and steady vs TAA? (3) camera turn: trails/ghosting? One frame line at the heavy spot (-2099.18, -5535.08, 5.81) against the TAA baseline at matched draws. Then STOP-RUN.
Decision: no flicker and picture at least as good as TAA -> DLSS Quality as opt-in launcher, then phase 2/3; flicker stays -> cause is in the inputs, hand to flicker work; DLSS fails -> read the log and fix.
