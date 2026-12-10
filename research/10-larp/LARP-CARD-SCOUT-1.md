# LARP-CARD-SCOUT-1: why Larp's card work is 7-10 ms a frame lighter than ours (Opus 5.5, 2026-12-07 ~10:2x; no game, no cargo, no code)

Labels: MEASURED (a log line, named) / CODE (file:line) / GUESS (arithmetic or expectation, not a cause until a run shows it).

## Answer in one paragraph
**On Series X our title draws its scene at 2560x1440 and upscales it to 3840x2160 with its own temporal pass (renderer 6). DLSS does no work. Larp, by default, moves the title onto its FidelityFX path (renderer 7) at 0.5 of the output. The scene is drawn at 1920x1088 and DLSS Performance upscales it to 3840x2160.**
- Pixels: 2.09 MP for Larp against 3.69 MP for us, i.e. 43 % fewer for every pixel-sized pass.
- This is the largest card-side difference found. It is the only one big enough to explain 7-10 ms (GUESS by arithmetic, below).
- **The port already exists in our exe:** `VICTORY_SERIES_X_FFX_PATH=1` (DLSS-X-1, merged at 01:53 into 28c988b15 and therefore in a29fe76cb). It has never been launched with the switch on: no run log carries the `display        Series X through the title's FidelityFX path` line. The only matches are the "without VICTORY_SERIES_X_FFX_PATH=1" text of the default stdout line.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | 13 areas compared, file:line both sides (table S1). One large difference (scene size and upscaler path). Small ones: our compare / sync-list / twin passes ~1.3-2 ms MEASURED, and the instrument. The rest is the same or U_Lim (named) |
| S2 | done | Ranked with R36 card times (table S2). Top three ports with switch, contract, launch and the line to read. Only #1 is large; #2 and #3 are a measurement and a small one |
| S3 | done | MEASURED from Larp's log: render 1920x1088 -> output 3840x2160, DLSS perf_quality 0, preset M. Card busy: Larp's own `LARP_CARD_TIMES=1` (same instrument as ours, present in v1.1.12: source 0890fd3 cardzones.rs:3/105/830, 9 string hits in `ref\larp-run\bin\larp.exe`) = one Larp launch; recipe in S3 |

No item recommended for exclusion.

## Sources used, per source
1. **Larp.**
   - `ref\larp-scout-20261207` (head a8d0dee) for the code.
   - `ref\larp-20261207` (1e2ebf4) has the same upscaler code (`crates/larp-gpu/src/dlss.rs:297` render_size, hooks.rs:343-354 UpscalerMode).
   - The packaged run is v1.1.12 = `0890fd3` (`ref\larp-run\BUILD.txt`). 0890fd3 is an ancestor of a8d0dee. The wave32 commit 3782be1 is NOT in v1.1.12 (`git merge-base --is-ancestor`), so it cannot explain Larp's measured frame.
   - `ref\larp-run\logs\max-ref.log.err` and `data\7952987A\settings.ini`: every key is `default`.
2. **Ours.** `build-integration` (a29fe76cb).
   - **The code graph failed:** `docs\graph\src-current\graphify-out\graph.json` is not on disk. The graphify-code MCP gives the same error (I_Lim: the snapshot is missing; somebody has to rebuild it). I used grep instead.
   - Run log `R\bvh-runs\20261207-094602-...\victory.log`; the card-time lines are R36-cardtimes-fresh / -after.
3. **Kit.** Kit graph queried (resolution / render scale / upscaler / device class): no rule on the renderer pick or the scene size, which matches DLSS-X-1's contract map. The renderer pick is title code. Nothing was copied from the kit.
4. **api-docs.** Not needed: no D3D12 / DLSS behaviour question arose that the two logs do not answer. DLSS Performance = 0.5 per side is Larp's own table (`dlss.rs:1399-1407` perf_quality).
5. **Exa.** Not used (private task, nothing sent outside).

## S1. Card-side differences, Larp v1.1.12 vs ours a29fe76cb
| # | area | Larp | ours (run 094602 config) | evidence |
|---|---|---|---|---|
| 1 | **Scene (render) size and upscaler path** | Title on renderer 7 (FidelityFX), scene = 0.5 x output on a 16-pixel grid = **1920x1088**. DLSS Performance, preset M, output 3840x2160 | Title on renderer 6, its own TAA2 temporal pass, scene = 2/3 x output = **2560x1440**, output 3840x2160. DLSS loaded but **takes no frame** | MEASURED Larp: log l.80 `max_render=1920x1088 max_upscale=3840x2160`, l.219 `DLSS: feature made render=1920x1088 output=3840x2160 perf_quality=0 preset="M"`. MEASURED ours: stdout l.6 `balanced asked; the scene is the title's own (renderer 6 ...; DLSS takes no frame without VICTORY_SERIES_X_FFX_PATH=1)`; R36 `draws by targets: 2560x1440 ...`; DLSS-X-1 run 002324 `0.00 upscalings by DLSS`. CODE Larp: on by default `crates/larp-gpu/src/dlss.rs:60-62` (`LARP_UPSCALER`, off only when asked), default scale 0.5 `dlss.rs:101` (`ASKED_SCALE = 0x3F00_0000`), settings default `crates/larp-game/src/settings.rs:77` ("performance"), `:298`; pick detour (6 -> 7 on a non-Series-S device when DLSS/FSR answers) `apps/larp/src/hooks.rs:1612-1630`; render-size detour `hooks.rs:1744-1766`, grid `dlss.rs:316-323`; placement `hooks.rs:1799-1812`. CODE ours: `apps/victory/src/run.rs:47-54` (default path text), `run.rs:116-191` (switch decision, patch), `apps/victory/src/upscaler_path.rs:1,49-60` (switch, default 0), DLAA on X -> Quality `upscaler_path.rs:~66-68` |
| 2 | Output resolution / present | 3840x2160 | 3840x2160, 3 buffers | MEASURED both: Larp l.80/219; ours log l.450 `source_rect 0,0 to 3840,2160`, l.461 `presenting to a window buffers=3 width=3840 height=2160`. **Same** |
| 3 | Our own card work inside / beside title lists | No compare pass, no sync-list copies of the heap (heapfeed: one card buffer fed at the title's announcements, copy queue). Depth / target twins exist (`crates/larp-gpu/src/halves.rs:54`, `host.rs:11020-11078` twin_copy/in/out) | our passes in title lists 0.78 (list close: depth twins, read-backs, indirect, budget 0.38; host RT decode + builds 0.39), our own lists 0.48 (sync list 0.24, card hashes 0.22, other flights 0.02) | MEASURED ours: R36 fresh / after. CODE Larp: LARP-FORKS-SCOUT-1 S2-A (`heapfeed.rs:1-50`). CODE ours zone: `crates/victory-gpu/src/host.rs:14554`. Twins **same in kind**. Compare + sync list (~0.46 ms) **ours only** |
| 4 | List starts / unattributed | not measured | 0.69 (216 list starts a frame) + 2.19 unattributed | MEASURED ours only. Larp U_Lim until its card-times line (S3) |
| 5 | Timing instrument during the measurement | Larp's 24-29 ms frame was taken **without** `LARP_CARD_TIMES` | 35.7 ms card busy taken **with** `VICTORY_CARD_TIMES=1` (4,298 stamps, 36.1 brackets with 2 extra lists each, hooks 3.9 ms CPU). The line itself says the card cost of a stamp is NOT measured | MEASURED R36 line. Earlier MEASURED: run 025209 card times on 54-56 ms vs 47-50 off (frame, same switches): the instrument costs frame time. The 7-10 ms gap is therefore partly (unknown part) a measurement difference: U_Lim |
| 6 | Ray tracing | Host RT on (tier 1.2); the title's structure builder hooked; positions copied into a 512 MB pool | Host RT on: `VICTORY_HOST_RT=shadow`, `RT_REFLECT=1`, `RT_SITES=host`, `PROGRAM_REPLACE=all` (Larp's 86 tracer programs retargeted, HOST-RT-REFLECT-3), `HOST_RT_POOL=1`. Title RT dispatches 1.34 + our builds 0.39 ms | MEASURED Larp log l.13/89/91 (`larp_gpu::bvh`, `larp_gpu::rt ... pool mb=512`). MEASURED ours R36 + run switches. **Same in kind**, both host-traced with the same tracer programs; cost difference ≤ ~1 ms GUESS, U_Lim without Larp's card times. Note: ray counts scale with the scene size, so #1 also lowers these |
| 7 | Compute translation form (wave / lane, 16x16 blocks) | v1.1.12 = 0890fd3: generic wave rules. The exact wave32 rules for 9 programs + Shade (3782be1) are NOT in v1.1.12 | `VICTORY_WAVE_WIDE_ONLY` list of 5 hashes, otherwise paired / wave-local / WaveSize(64) / per-lane split (`crates/victory-shader/src/emit/mod.rs:555-596, 714-756`, per LARP-FORKS-SCOUT-1) | CODE. Per-program card cost cannot be compared yet: U_Lim. Larp's card-times line prints its heaviest kinds by **the same program hashes** (`[compute be6ce5d849d51127]` style), so one Larp launch with `LARP_CARD_TIMES=1` gives a per-hash comparison (S3) |
| 8 | Shader compile options | `-Od` only for program 191ecaed on Blackwell (#1265, 56d48d4; an out-of-memory workaround), `-O3` otherwise | ours: not compared line by line (U_Lim). One program at -Od makes Larp slower, not faster | CODE (commit text 56d48d4). Not a lead for the gap |
| 9 | Constant-buffer / scratch memory | Card memory the CPU maps, `way="GPU_UPLOAD"` (log; `host.rs:14826-14854`) | `VICTORY_SCRATCH_BAR=1` = GPU_UPLOAD for list scratch (CARD-IDLE-1; measured busy ~33 -> ~22 ms on 12-07 03:27) | MEASURED both logs / board 03:27. **Same** now |
| 10 | MSAA | title's choice; Larp settings all default (101 keys, none set) | title's choice; no MSAA switch of ours in the run | CODE / settings. **Same** (same title, same defaults). No sample count is printed by either: U_Lim, small |
| 11 | Title graphics settings | all `default` (`data\7952987A\settings.ini`). TAA key: under DLSS the title already takes its FidelityFX path instead of TAA2 (`settings.rs:454-458`) | defaults + our `VICTORY_AMBIENT*` look switches (picture, not card work) | **Same**, except that #1 changes which anti-aliasing pass runs |
| 12 | Frame cap / pacing / latency | cap 60 (`LARP_FRAME_RATE=60`, options.ini); Reflex low-latency on, boost=false (log l.34) | `VICTORY_FRAME_UNCAP=max`, `HONEST_PACING=all`, no Reflex | Both run well below 60 here, so the cap does no work. Reflex without boost does not change card work (GUESS). **No card-work difference** |
| 13 | Frame generation | off (default) | off (`VICTORY_FRAMEGEN=0`) | **Same** |

## S2. Ranked by expected card ms a frame (R36 card times; NATIVE-RANK-1 has the earlier, larger frame)
| rank | difference | expected card ms a frame | label |
|---|---|---|---|
| 1 | Scene 2560x1440 -> 1920x1088 through renderer 7 + DLSS Performance | **-4 to -11 ms** (see the arithmetic below) | GUESS (arithmetic on MEASURED parts) |
| 2 | Instrument: our 35.7 ms measured with stamps on, Larp's frame without | 0 to a few ms of the "gap" is not card work at all | MEASURED that it costs frame time (025209); card part U_Lim |
| 3 | Our compare + sync-list lists (0.46) and part of list starts / unattributed | -0.5 to -1.5 ms | MEASURED (ours), GUESS (that Larp has ~0 there) |
| 4 | Host RT build / trace differences | ±1 ms | GUESS, U_Lim |
| 5 | Program translation forms | unknown | U_Lim until Larp's per-hash card times |

**Arithmetic for #1 (GUESS):**
- MEASURED, R36 fresh: draws into 2560x1440 targets = 6.32 + 3.32 + 1.64 + 1.14 + 0.42 = **12.84 ms** of the 14.56 ms of draws. The 1024x4096 shadow target (0.80 ms) does not scale with the scene.
- At 0.566 of the pixels, if all of that time scaled with pixels: -5.6 ms. Mesh / geometry work does not scale, so the real figure is lower: about -3 to -5.6 ms.
- Title dispatches 15.68 ms: the share that is per-pixel (lighting, post, the RT resolve, the probes) is unknown. Taking 40-80 % of it as per-pixel gives -2.7 to -5.4 ms.
- The title's own TAA2 pass (it writes 3840x2160) goes away: + an unknown saving, GUESS 0.5-1.5 ms.
- DLSS Performance at 4K on this card is added: GUESS ~1-1.5 ms. Our existing `DLSS ... ms on the card` counter measures it.
- Net: **about -4 to -11 ms**, which covers the 7-10 ms gap. This is not a cause until the launch below shows it.

### Port 1 (the big one): `VICTORY_SERIES_X_FFX_PATH=1` + `VICTORY_DLSS_MODE=performance`. Already built, in a29fe76cb.
- **Switch:**
  - `VICTORY_SERIES_X_FFX_PATH` (launch; 0 / 1; default 0 = stock renderer 6, image byte-identical, `upscaler_path.rs:57-60`).
  - Mode: `VICTORY_DLSS_MODE=performance` gives 1920x1080 (DLSS-X-1 S2 table). Larp's grid gives 1920x1088; the 8-line difference is GUESS-irrelevant.
  - The DLSS-X-1 note warns that DLAA on X is forced to Quality (memory fault at title+0x2219650 above 2560x1440).
  - Neither Performance nor Balanced is above 2560x1440, so neither is at risk.
- **What the title can see:**
  - It runs its own shipped renderer 7 on a console where it would pick 6.
  - Its scene size changes.
  - Contract: **SILENT** (docs/contracts GX / CP / FPS have no upscaler or renderer-pick rule; kit graph has none either). GX-A24 (one PresentX per token) is kept.
  - Per CLAUDE.md, SILENT is no licence: making it a default needs the user's sign-off. The measuring launch does not.
- **The single launch MAX runs:**
  - Play-reflect36 profile (reflect32 + `VICTORY_CARD_TIMES=1`) + `VICTORY_SERIES_X_FFX_PATH=1` + `VICTORY_DLSS_MODE=performance`.
  - Same reference spot, same hops; log filter + `victory_gpu::streamline=info`.
  - Compare with run 094602, already in the ledger; no baseline arm.
  - Lines to read:
    - (a) stdout `display        Series X through the title's FidelityFX path (renderer 7), scene at the performance scale (0.5) ...`. If it says `the FidelityFX path was not patched in`, the run answers nothing: stop.
    - (b) `DLSS frames: DLSS on, takes 1.00 of every frame; scene 1920x1080 (measured) -> picture 3840x2160 ...; unaccounted 0`.
    - (c) The card-times line: `TOTAL card busy X of Y ms` against 35.72 / 39.51, and `draws by targets: 1920x1080 ...` against the 2560x1440 rows.
    - (d) The frame line ms against 094602 at matched draws (~6,200).
  - Stop at once on 0x80000003 at +0x2219650, `failed` > 0 for 10 s, or `unaccounted` != 0.
  - To separate the instrument (#2), a second phase is not needed: Larp's own card-times line (S3) is the comparison.
- A Balanced arm (2227x1252, -24 % pixels) is the quality-closer alternative. The user picks the default mode; Larp ships Performance.

### Port 2 (measurement, no code): Larp's card busy on this PC with the same instrument
- **Switch:** none of ours. On Larp: `LARP_CARD_TIMES=1`. Title-visible: nothing of ours. SILENT is not applicable: it is Larp's process.
- **Launch:** one Larp launch, S3 recipe. It turns the "7-10 ms lighter" (U_Lim) into per-kind numbers by the same program hashes, which ranks #4 / #5 directly.

### Port 3 (small): our compare and sync-list lists
- Larp has neither: heapfeed + hooks (LARP-FORKS-SCOUT-1 S2-A, `heapfeed.rs:1-50`).
- This belongs to the HEAP-HOOKS-1 / -2 track (`VICTORY_HEAP_HOOKS`, now `count` in a29fe76cb). It is not a new port; ≤ ~0.5 ms card, GUESS.
- **Contract:**
  - CP rules on the title's memory are kept when the hooks name the ranges (HEAP-HOOKS-2 owns that map).
  - The card-side part only drops our own lists: SILENT to the title.
- **Launch:** the HEAP-HOOKS-2 check-mode launch already planned; read `our list: compare: ...` and `our list: copies up: card copies brought up to date (the sync list)` in the card-times line, which should fall towards 0.

## S3. Reading Larp's card busy and render size on this PC
- **Render size: already MEASURED, no run needed.**
  - `ref\larp-run\logs\max-ref.log.err` l.80 `upscaler: the title made its FidelityFX context upscaler="DLSS" ... max_render=1920x1088 max_upscale=3840x2160`.
  - l.219 `DLSS: feature made render=1920x1088 output=3840x2160 perf_quality=0 preset="M"`.
  - perf_quality 0 = MaxPerf = Performance (`dlss.rs:1399-1407`).
  - Larp's per-frame upscaler line, `upscaler (LARP_UPSCALER) per frame: ... last render WxH, output WxH` (`dlss.rs:1856-1861`), is at **debug** level. It would show a dynamic change below max_render; the info log does not show it.
- **Card busy: one Larp launch with `LARP_CARD_TIMES=1`.**
  - Present in v1.1.12: source 0890fd3 `crates/larp-gpu/src/cardzones.rs:3, 57, 105, 830`; the string appears 9 times in `ref\larp-run\bin\larp.exe`.
  - It prints, with the frame line, card time summed by what ran. Our `VICTORY_CARD_TIMES` line is the same design (our cardzones derives from Larp's).
  - Recipe (MAX; read only on the user's Desktop\Larp, use `ref\larp-run`):
    1. Copy `ref\larp-run\max-run.ps1` to a new file.
    2. Add `$env:LARP_CARD_TIMES='1'` after the `LARP_INPUT_SCRIPT` line.
    3. Change the log name to `logs\max-cardtimes.log`.
    4. Run it once (Series X default, the same scripted input).
    5. Read the line that `cardzones::report` prints near each `larp_gpu::host: ... ms/frame` line in the 6,250-7,000-draw windows: total busy, title draws / dispatches, heaviest kinds by program hash, draws by targets (expect `1920x1088`).
    6. Compare kind by kind with R36 (e.g. `compute be6ce5d849d51127` 1.37 ms in ours).
  - The frame line's `ms on the GPU` is the submitting side's wait, not card busy (both layers).
  - Larp's F9 overlay row `GPU <busy %>  <MB/frame>` (`crates/larp-gpu/src/overlay/perf.rs:168-180, 518-531`, `LARP_PERF_OVERLAY=1`) gives busy % by eye only. That code is from the scout head; it is not checked in 0890fd3.
- Not run by me: agents never launch.

## Not checked / limits
- No per-pass list of which title passes run under renderer 7 vs 6 beyond the upscaler itself: U_Lim. Card times by target / program in the Port 1 launch answer it.
- Dynamic resolution inside Larp below 1920x1088: U_Lim (needs its debug line).
- Code graph snapshot missing: I_Lim (rebuild needed; `python -I tools/rebuild_notes_graph.py` covers only the notes graph).
