# DC-PROFILE-1: the GPU-profiling instrument — full program census, Nsight GPU Trace recipe, PresentMon

Agent DC-PROFILE-1 (qwen4-max), 2026-12-10 16:3x-17:xx. Research + instrument. NEVER launches the game; MAX runs every arm.
Labels: MEASURED (named log/run) / CODE (file:line in W\larp-defer-lists @ c9f4408) / EXA (web, untrusted) / READ (note on disk) / GUESS. Limits H_Lim / I_Lim / U_Lim.

## 0. Short answer

1. **The full census needs NO new code.** `LARP_CARD_TIMES_ALL=1` already exists in the play line (CODE cardzones.rs:1068-1116 @ c9f4408, 5 sites; also in 53253e4). It prints EVERY kind (default: heaviest 40) and EVERY draws-by-last-stage row (default 30). The sums are computed identically either way — the switch only widens the print (CODE :1070-1071 comment + `kinds_printed()` feeding only `heaviest_kinds(take(n))` and `draws_printed()`). **No worktree, branch or exe was built: there is nothing to change.** MAX's census arm runs the existing feature exe `larp-defer2.exe` (sha256 below).
2. **Full-census logs ALREADY EXIST and the attribution gap is CLOSED by parsing them** (MEASURED, this task, `tools\card_census.py`): m1135-ma (12-10 09:35Z, waterfront night, `LARP_CARD_TIMES=1 LARP_CARD_TIMES_ALL=1` in the launch echo): median graphics queue **21.49 ms/frame**, **1,800 distinct in-queue kinds** over 18 gameplay windows, **median closure 99.8%**, 0 truncated windows, 0 marks-not-taken. The brief's "25.29 ms / 12.34 attributed / 12.95 tail" is the **12-08 top-40-era census** (profile.log, LARP-120-1): re-parsed here, closure **48.3%** (51.7% unprinted), all 1,256 gameplay windows flagged TRUNCATED. The instrument's rejection criterion detects exactly that vacuous state.
3. **The tail's structure (the decision the other DC tracks need):** the top 45 kinds cover 49.1% of the queue; the remaining ~1,755 kinds are EACH < 0.084 ms/frame. There is no hidden heavyweight program — the "unattributed 51%" is a flat field of tiny kinds. Per-program native replacement of the tail is low-yield by construction; the levers are the top kinds (fog 87df9971 0.974, DLSS RR 2.399 native), occupancy/latency (READ SHADER-2 B2: mesh 6-9% achieved occ; #2975: SM issue 18%, long-scoreboard 34%), and the between-lists gaps (2.77 ms: CPU-late 1.12, instrument read-backs 0.84, sent-not-begun 0.70, copy-queue wait 0.63).
4. **Nsight Graphics 2026.4.1** is installed; the exact CLI is recovered from the proven SGPR kill test (`builds\larp-sgpr-uniform\kill-d3d.ps1`) and re-verified against the installed `ngfx.exe --help-all`. Recipe for one frame at the waterfront night spot: sec. 3. The classifier (`tools\ngfx_classify.py`) is validated on a REAL prior export (logs\ngfx\ls2\c3-f16-1): it reproduces the known mesh output-allocation cap (2.9-6% occ) and register-limited pixel programs (132 regs) without being told them.
5. **PresentMon is NOT installed** (where.exe, FrameView dirs checked). Recipe: `winget install Intel.PresentMon.Console` (upstream PR #664 tested 2.6.1), exact command in sec. 6, parser `tools\presentmon_stats.py` (D74's >33/>100 ms counts). Upstream `tools/measure/analyze.py` already reads PresentMon v1/v2 CSVs — the new script reuses its column and nearest-rank-percentile semantics exactly.
6. **D73 (PCIe both ways + BAR writes):** UP ≈ 62.8 MB/frame is already MEASURED (m1135-ma copy-queue lines, READ LARP-RQ-MEM-1 sec. a). DOWN per frame and CPU-over-BAR MB are the two U_Lim gaps; the Nsight export has the exact counters (`pcie__read_bytes.sum`, `pcie__write_bytes.sum`, `pcie__rx_requests_aperture_bar1_op_write.sum`), named and parsed in sec. 5.

## 1. Census: mechanism, switch table, cost (CODE unless said)

Mechanism (cardzones.rs header + report): with `LARP_CARD_TIMES` on, every host list takes a timestamp at its start and at every kind change (pipeline change for draws, program for dispatches, layer work, title render phase). Marks cap: **4095/list** with sums on (255 for profiler zones) (:144-146); marks past the cap are counted in `FULL` and their work lands in the last mark's stretch (:79-81). Nothing waits on the stamps; they are read when the flight lands. The report comes **every 5 s** (MEASURED: window timestamps 06:46:18/:23/:28 in s0855-s1; CODE host.rs:15220 beside the 5-s frame line), divides the sums by the frames presented since the last report. The **between-lists gaps are NOT in the queue sum** (CODE report doc :944-945; `between()` :971) — they are the card idle / CPU-late / wait time, told apart by how the next list came to the queue. One close in `PROBE_EVERY=8` (:374) measures the timestamp read-back cost and the report scales it (the 0.84 ms "read-backs" row). `SENT_LATE_MS=1` (:889) splits "sent long before" from "sent just ahead".

| switch | read | values | default | effect |
|---|---|---|---|---|
| `LARP_CARD_TIMES` | launch (OnceLock, :125-128) | unset/0 = off; 1 = on | off | timestamps + sums + report; ~2 ms/frame cost (MEASURED) |
| `LARP_CARD_TIMES_ALL` | launch (:1075) | unset/0 = top 40; 1 = every kind | off | print width ONLY; sums identical; also all draws-by-last-stage (:1108-1110) |
| `LARP_CARD_TIMES_TOP` | launch (:1076) | N > 0 | 40 | print N heaviest; ALL wins when both set (:1094) |
| `LARP_SHADER_NAMES` | launch (:1144) | file of `hash<TAB>name` | none | names the kinds; sums keep `[stage hash]` after the name (:1155) |
| `LARP_D3D12_DRED` | launch (host.rs:4135-4138) | 1 = on | off | release build sets a PIX `SetMarker` `"{kind} {pipeline.name}"` before EVERY title draw/dispatch (host.rs:12562-12566 note_program, draw.rs:4514/5344/6804/7104/7338, program_text draw.rs:4967-4972) — this is what names Nsight regimes per program |

**Cost.** Base instrument: ~2 ms/frame + 0.85 ms between-list read-backs (MEASURED n0610 base 24.0 vs plain 22.0; READ RQ-CARD-1 sec. 1). **ALL's incremental cost: formatting ~1,800 strings once per 5 s ≈ <0.01 ms/frame (GUESS, arithmetic; zero extra GPU stamps — CODE the sums are identical).** Criterion 4 (sec. 7) measures it: two arms, top-40 vs ALL, plain frame ms at matched draws. The base ~2 ms is disclosed, not hidden: **judge every gain on plain arms, never on census arms** (RQ-CARD-1's rule, kept).

## 2. MEASURED numbers from existing logs (parsed this task; run ids named)

**m1135-ma (12-10 09:35Z, larp-mesh.exe 13d2ce88 = 3622523 on 53253e4, waterfront night, CARD_TIMES+ALL, ~7,606 draws median, frame 24.30 ms with instrument):** 106 report windows, 18 gameplay (>= 5 ms, >= 100 kinds). Median queue 21.49 ms; closure 99.8%; FULL 0.00. Full ranked TSV: `W\logs\prof\dc1-census-m1135-ma.tsv` (1,800 rows). Top 30 (ms/frame, share, cumulative):

| # | kind | ms | share | cum |
|---|---|---|---|---|
| 1 | layer: DLSS upscaling (RR, native) | 2.399 | 11.2% | 11.2% |
| 2 | compute 87df9971 (fog CS_Gather_Classified_19) | 0.974 | 4.5% | 15.7% |
| 3 | list start (210.7 stretches) | 0.449 | 2.1% | 17.8% |
| 4 | layer: ray-tracing structure builds | 0.396 | 1.8% | 19.6% |
| 5 | draws vertex 7affbd5b + pixel 7c649c42 (composite) | 0.341 | 1.6% | 21.2% |
| 6 | draws mesh c89489af + 59b1ba49 (tree SLOD) | 0.278 | 1.3% | 22.5% |
| 7 | draws mesh b7a81f5b + 43e24028 (TransformD, 136 stretches) | 0.266 | 1.2% | 23.7% |
| 8 | compute 940c2635 (GI FinalGather_1) | 0.255 | 1.2% | 24.9% |
| 9 | compute 34fb51b8 (ScreenProbes TemporalResolve) | 0.247 | 1.1% | 26.1% |
| 10 | draws mesh fe660f2d + b0e293b1 (skinned) | 0.237 | 1.1% | 27.2% |
| 11 | draws mesh 89a62261 + 6539386a (foliage) | 0.224 | 1.0% | 28.2% |
| 12 | compute 6697dff1 (fog raymarched lights) | 0.221 | 1.0% | 29.2% |
| 13 | draws mesh d27a28b2 + 939cfeb9 | 0.217 | 1.0% | 30.3% |
| 14 | draws vertex 25ebc920 + 1cd9bc63 (TiledLighting) | 0.216 | 1.0% | 31.3% |
| 15 | compute 5a51983c (IrradianceCache ShadeVerify) | 0.182 | 0.8% | 32.1% |
| 16 | layer: depth textures and their twins | 0.172 | 0.8% | 32.9% |
| 17 | compute 55679a05 (Tree_BatchCull, 9.8 stretches) | 0.168 | 0.8% | 33.7% |
| 18 | compute b74ef432 (RaytracingResolve, 4) | 0.167 | 0.8% | 34.5% |
| 19 | draws mesh ff2afa5e + 3084ebdc (cascade shadows) | 0.163 | 0.8% | 35.2% |
| 20 | draws mesh df4b2c77 + d9fcb8a4 (terrain) | 0.158 | 0.7% | 36.0% |
| 21 | compute 776d835d (fog Gather_Classified_18) | 0.151 | 0.7% | 36.7% |
| 22 | draws vertex 25ebc920 + a9a0b814 | 0.148 | 0.7% | 37.3% |
| 23 | draws mesh 56a84ca7 + 02ff1207 | 0.148 | 0.7% | 38.0% |
| 24 | draws mesh adc5c689 + 64ea0f34 (foliage) | 0.147 | 0.7% | 38.7% |
| 25 | compute 5cf00dc3 (shadow masks) | 0.146 | 0.7% | 39.4% |
| 26 | compute a53a7977 (IrradianceCache Shade) | 0.136 | 0.6% | 40.0% |
| 27 | compute f0c91b4d (material masks) | 0.127 | 0.6% | 40.6% |
| 28 | compute eae3498e | 0.122 | 0.6% | 41.2% |
| 29 | compute fd465200 | 0.121 | 0.6% | 41.7% |
| 30 | compute 2dc364df (FinalGather_0) | 0.119 | 0.6% | 42.3% |

(Names from READ RQ-CARD-1 / tools-victory names; hashes are the log's own.) Gaps outside the queue sum: between lists **2.771** total = not-yet-sent 1.118 (CPU-late) + lists-of-one-submission 0.909 + read-backs 0.844 (instrument) + sent-not-begun 0.704 + copy-queue wait 0.629 + after-list-start 0.651 + smaller. Compute queue 0.00 ms in 0 kinds in every window (MEASURED; the title puts no compute-kind work on its compute queues here — READ RQ-CARD-1 sec. 4, board 00:3x).

**s0800-s0 / s0855-s1 (12-10 06:0x/06:4xZ, larp-sgpr.exe 74bd77bd, waterfront night, CARD_TIMES+ALL; SGPR off/on):** 19 gameplay windows each; queue medians **22.43 / 22.41 ms**; closure 99.8% both; FULL 0.00; 1,880 / 1,895 kinds. TSVs: `logs\prof\dc1-census-s0800-s0.tsv`, `dc1-census-s0855-s1.tsv`. Reproduce the SGPR verdict's numbers exactly (READ LARP-SGPR-UNIFORM-1 MAX verdict).

**profile.log (12-08 14:18-16:08Z, the LARP-120-1 census, top-40 era, FG on, old spot):** 1,304 windows, 1,256 gameplay at 120-1's filter (>= 15 ms, >= 500 kinds): queue median **25.57 ms** (120-1 quotes 25.29 — window-median vs their aggregate, same population), **closure 48.3%, 1,256/1,256 TRUNCATED**, only 316 distinct kinds ever printed. This is the brief's 51% gap, reproduced and flagged by the instrument's own criterion.

**LARP-cardtimes-1007.txt (12-07 08:05Z, heavy spot, v1.1.12-era, top-40):** queue 27.97 ms, closure 51.2%, TRUNCATED; mesh rows 1.158/0.925/0.875/0.776 match RQ-CARD-1's quotes exactly.

**Positive controls (criterion 5):** 5a51983c steady windows 0.180-0.183 (s0800) vs 0.181-0.183 (s0855) — the SGPR note's 0.181→0.182 within 0.6%; DLSS 2.399 vs RQ-CARD-1's quoted 2.401 (0.08%); 87df9971 median 0.974 vs the quoted single window 0.938 (3.8%, window-vs-median); heavy-spot mesh rows exact. **The parser observes what the report says, within 10%.**

## 3. Nsight GPU Trace recipe for one frame at the waterfront night spot (for MAX)

Tool: `C:\Program Files\NVIDIA Corporation\Nsight Graphics 2026.4.1\host\windows-desktop-nomad-x64\ngfx.exe` (installed; CLI verified via `--help-all` this task). **Elevated PowerShell required** (GPU Trace needs it; the SGPR kill test ran elevated). Blackwell GB20x has exactly ONE metric set: **0 = Top-Level Triage** (help-all). `--hes-enabled` defaults 1 on GB20x: exact compute-range start/end timestamps → per-queue overlap visibility. Default `--set-gpu-clocks base` locks clocks during the trace: **regime ms are base-clock ms, not gameplay ms** — compare shares/ratios, and join to the census by hash, not by absolute ms (or pass `--set-gpu-clocks unaltered` for boost-clock representativeness at the cost of noise).

**Capture A (primary: per-program registers, occupancy, warp stalls, PCIe/BAR, throughput):**
```powershell
$L = '%USERPROFILE%\Desktop\Larp'
$out = 'W\logs\ngfx\dc-profile-1\rtsp'
& 'C:\Program Files\NVIDIA Corporation\Nsight Graphics 2026.4.1\host\windows-desktop-nomad-x64\ngfx.exe' `
  --activity "GPU Trace Profiler" `
  --exe "$L\bin\larp-defer2.exe" --dir $L `
  --args "run `"[game folder]\game_scarlett_master.exe`" --execute -- -skipToIIS" `
  --env "LARP_CACHE_DIR=$L\cache;LARP_DATA_DIR=$L\data;LARP_FRAME_RATE=60;LARP_DLSS_PATH=$L\bin\dlss;LARP_FSR_PATH=$L\bin\fsr;LARP_DS_TRIGGERS=1;LARP_PROMPTS=auto;LARP_TRAINER=1;LARP_WEATHER_FIX=1;LARP_DEFER_LISTS=1;LARP_D3D12_DRED=1;LARP_CARD_TIMES=0;" `
  --output-dir $out --auto-export `
  --architecture "Blackwell GB20x" --metric-set-id 0 --real-time-shader-profiler `
  --start-after-hotkey --limit-to-frames 2 --max-duration-ms 10000 --no-timeout `
  --allocated-event-buffer-memory-kb 200000 --allocated-timestamps 400000
```
This launches larp-defer2.exe exactly the way `series-x-defer.cmd` → `bin\launch-defer.ps1` does (same exe, args `run "<title>" --execute -- -skipToIIS`, working dir Desktop\Larp, same env incl. `LARP_DEFER_LISTS=1`), plus `LARP_D3D12_DRED=1` so every title draw/dispatch carries a PIX marker naming its programs (CODE host.rs:12562/draw.rs:4967) — that is what maps regimes to census kinds. `LARP_CARD_TIMES=0`: no double instrumentation; the census arm (sec. 8) supplies the ms table. DRED's breadcrumb cost is CPU-side and acceptable for a classification capture (never for a perf arm).

**Trigger:** `--start-after-hotkey` = the trace starts when MAX presses **F11** (default hotkey, help-all) on the running game. Drive to the waterfront night spot (the usual fixed route; the account picker takes the same key drive-run.ps1 presses), wait for steady gameplay (window title >= ~7,000 draws/frame), press F11. Two presents are traced (`--limit-to-frames 2`), auto-exported, the game keeps running; close it when done. Buffers raised (200 MB events / 400k timestamps) because one frame carries ~7,600 draws + ~1,555 dispatch kinds + DRED markers; the 20 MB default was sized for the 10-submit harness.

**Capture B (optional second frame: detailed SM/L1TEX counters):** identical command WITHOUT `--real-time-shader-profiler`, `--output-dir ...\sm-l1tex`. Help-all: with RTSP off, "a more detailed list of SM and L1TEX perf counters will be collected"; with RTSP on, the SM sampling profiler gives per-source shader performance at ~10 µs with no shader-execution overhead (it consumes PCIe TX — one more reason D73's PCIe numbers belong to capture A's own frame, not to a perf arm). `--multi-pass-metrics` adds counters over replayed frames; optional, heavier.

**Exports** (verified on the prior captures, logs\ngfx\ls2\c3-f16-1\BASE): `GPUTRACE_REGIMES.xls` (TSV, 877 columns, one row per regime/marker), `GPUTRACE_FRAME.xls` (TSV, metric→value for the whole capture — the authoritative per-frame totals), `FRAME.xls` (GPU frame time), `D3DPERF_EVENTS.xls` (event_text, time_ms — the DRED/title markers), `REPRO_INFO.xls`.

## 4. Nsight parser + classification of the top 30 programs

`W\tools\ngfx_classify.py` (stdlib, `python -I`, `--self-test` ALL PASS):
```
python -I tools\ngfx_classify.py <out>\BASE\GPUTRACE_REGIMES.xls `
  --frame-table <out>\BASE\GPUTRACE_FRAME.xls --frames 2 --top 30 `
  --census logs\prof\dc1-census-m1135-ma.tsv --tsv logs\prof\dc1-ngfx-classes.tsv
```
Per regime group (flattened_event_name, cycle-weighted): ms from `gpc__cycles_elapsed.avg` / its `.avg.per_second` rate (fallback `--clock-ghz 2.6`); registers/thread = `tpc__sm_rf_registers_allocated_shader_<stage>...` / (warps_active × 32); theoretical warps/SM = min(48, 65536 / (ceil(regs×32/256)×256)) (the C3/d3dband.py method, READ SHADER-2); achieved occ % from `tpc__warps_active_shader_<stage>...pct_of_peak`; the full PCSampler warp-stall distribution (drain, barrier, membar, sleeping, branch_resolving, wait, long_scoreboard rtcore/l1tex, short_scoreboard, no_instruction, math_pipe_throttle, tex_throttle, mio_throttle rtcore/mio, lg_throttle, dispatch_stall, selected, not_selected, misc); SM/L1/L2/DRAM % of peak; SM issue/FMA/ALU; PCIe read/write bytes; BAR0/BAR1 read/write requests; queue activity (gr sync/async, fe 3d/2d, copy engines) and **barrier/idle gap counters** (`fe__cycles_stalled_cmd_wfi_queue_sync.sum`, `...semacquire.sum`, `go_idle` bundles, `fe__pixel_shader_barriers.sum`) — DC-SCHED's direct observers.

**Classification (thresholds written before measurement; every row prints its evidence):**
1. `BARRIER (drains)`: barrier+membar+drain >= 25% of warp-stall cycles.
2. `OCC-OTHER`: achieved occ < 55% of the register-theoretical occ AND < 20% — the cap is NOT registers; vtg/mesh stages say "mesh output-allocation cap suspected" (READ SHADER-2 B2 / XEL sec. 1), others "insufficient parallel work".
3. `REGISTERS (low occupancy)`: regs >= 128 AND achieved occ within 1.15× theoretical AND < 30%.
4. `MEMORY (dependency stalls)`: long/short scoreboard + lg/tex/mio throttle >= 40% of stalls; "(bandwidth)" variant when DRAM >= 50% of peak.
5. `ARITHMETIC (throughput)`: math_pipe_throttle >= 25% OR SM issue >= 60% of peak.
6. `PARALLEL (too little work)`: occ < 12.5% and < 100 warps launched per ms.
7. `MIXED`: none fires; the top stall reason is printed. Thresholds tunable (`--barrier/--memory/--math`).

**Validation on a real prior export** (c3-f16-1, the SGPR harness capture): a657e35d/56a84ca7 mesh → OCC-OTHER mesh cap at 2.9-6.0% occ (matches SHADER-2 B2's 6-9%); 4b3d2c8f/02ff1207 PS at 130-132 regs → REGISTERS; 19acd330 PS at SM 72-84% → ARITHMETIC. The classifier reproduces the known findings without being told them. **U_Lim until MAX's game capture:** regime naming/mapping in a live game frame (DRED markers + title BeginEvent scopes) is verified only on the harness so far; nested parent scopes can double-count regime sums — that is why per-frame totals come from `GPUTRACE_FRAME.xls` (`--frame-table`), and the join to census kinds is by 8-hex hash prefix found in the regime/marker text.

## 5. PCIe bytes/frame each way + CPU writes over BAR (D73, owed to LARP-RQ-MEM-1)

**Counter semantics (EXA, untrusted):** NVIDIA staff (forums.developer.nvidia.com/t/248502): `pcie__read_bytes` / `pcie__write_bytes` measure the same thing in Nsight Compute/Graphics/Systems and **include PCIe protocol overhead** (TLP headers etc.). Direction convention: read = GPU reads system memory (host→device data), write = GPU writes system memory (device→host). The export also carries **`pcie__rx_requests_aperture_bar0/bar1/bar2_op_read/op_write.sum`** — incoming PCIe requests targeting the BAR apertures: **BAR1 writes = CPU writes into CPU-visible VRAM (GPU_UPLOAD heaps: list scratch, binds, RT counts)**; BAR0 = register aperture. These are REQUEST counts, not bytes; bytes ≈ requests × 64 is a GUESS (WC posting granularity), labelled as such. `syslts__t_sectors_aperture_sysmem_realtime.sum` counts L2 lookups targeting sysmem (32 B sectors) — **not PCIe bytes** (L2 hits included; the harness capture shows 77 GB of lookups against 2.6 GB of PCIe writes).

**What EXISTING logs already give (READ LARP-RQ-MEM-1 sec. a, MEASURED m1135-ma):** UP ≈ **62.8 MB/frame** (fed heap 8,426 copies/32.95 MB + buffer objects 88/19.7-20.3 MB + taken 10/8.23 MB + pieces 34-44/1.4-1.9 MB), 9.5 copy lists/fence signals. The host headline's own "copies" field is a different population (median 0.3 MB in m1135-ma, re-parsed this task) — do not confuse them. DOWN per frame: **U_Lim** (landed read-back MB is DEBUG-only, not in any existing run). CPU-over-BAR MB: **U_Lim** (not logged). Bandwidth context: ~63 MB up at 30 fps ≈ 1.9 GB/s ≈ 3% of PCIe 5.0 x16; #2975 measured RX 2.4 GB/s, DRAM 2.3% — latency-bound, not bandwidth-bound (READ MEM-1).

**What the capture adds:** capture A's frame table gives `pcie__read_bytes.sum` / `pcie__write_bytes.sum` per frame (both directions, protocol overhead included) and BAR1/BAR0 write+read request counts per frame; the regimes table attributes them per program/marker. Positive control for the direction labels: enable `larp_gpu::copyback=debug` in the same arm (readbacks.rs:811-816) and check `pcie__write_bytes` >= the landed read-back MB; check `pcie__read_bytes` against the fed-heap UP MB when the source lies in sysmem. **The instrument's own PCIe TX (RTSP sampling) is part of capture A's write bytes** — disclose it, and prefer capture B's frame table for the cleanest D73 totals if RTSP TX is material (help-all says RTSP consumes PCIe TX; magnitude U_Lim until measured).

## 6. PresentMon recipe (D74, owed to LARP-RQ-STUTTER-1)

**Reuse check (asked by the brief):** upstream `tools/measure/` exists in c9f4408 — `analyze.py` already reads PresentMon v1/v2 CSVs (`MsBetweenPresents` authoritative, first-row NA skipped, nearest-rank percentiles) and computes median/p95/p99/max + >250/500/1000 ms. It does NOT compute D74's >33/>100 counts or the mean, and `Measure-Scene.ps1` (the launcher that records the CSV) is in **OPEN upstream PR #664**, not in the tree. So: reuse the CSV semantics, add the missing stats in `W\tools\presentmon_stats.py` (stdlib, `--self-test` ALL PASS; identical column handling and nearest-rank percentile as analyze.py).

**Install (once, MAX):** `winget install Intel.PresentMon.Console` (PR #664 tested 2.6.1). **Not installed on this PC now** (checked). The 1.x build inside NVIDIA FrameView does NOT take the 2.x arguments — make sure it is not first on PATH. PresentMon needs ETW: **elevated shell** (or Performance Log Users group).

**Record every frame of an arm (start right after the arm's launch):**
```powershell
PresentMon.exe --process_name larp-defer2.exe --output_file <runfolder>\presentmon.csv `
               --timed <seconds> --terminate_after_timed --no_console_stats
```
`--process_name` must be the rig exe's real name (`larp-defer2.exe` for the defer line; `larp.exe` for plain builds); `--process_id <pid>` once the game is up is the precise alternative (PR #664's Measure-Scene uses it). One CSV per arm beside the run log. If a capture is force-killed, stop its ETW session first (`logman stop PresentMon -ets`, elevated) or the next capture gets nothing (PR #664's lesson).

**Stats:**
```
python -I tools\presentmon_stats.py armA=<run>\presentmon.csv armB=... [--thresholds 33,100,16.67]
```
prints per arm: frames, mean, median, p95, p99, max, **count > 33 ms, count > 100 ms** (+ > 16.67 ms, the 60 fps budget), span, CSV axis version. **Past runs: I_Lim** — no PresentMon CSVs exist; the substitute is Larp's own INFO "times between presents" p95/p99/longest line (host.rs:14868), already mined across 60 logs by LARP-RQ-STUTTER-1. From the next batch on, every arm gets a CSV (supervisor D74).

## 7. Rejection criteria + positive control for the instrument (written before measurement)

A census window is **untrustworthy** when any of:
1. **Closure < 95%**: sum(in-queue kind ms) / graphics-queue ms < 0.95 → vacuous (the top-40 era reads 48.3%).
2. **Truncation**: printed in-queue count < the line's own "in N kinds" count → a top-N report, not a census.
3. **Marks-not-taken > 0.05/frame** (FULL): work piled into the last mark's stretch; attribution coarsens (4095-mark cap, CODE :144).
4. **ALL's incremental overhead > 0.5 ms/frame** vs top-40 at matched draws (two arms; expected ~0, print-only — GUESS until measured).
5. **Positive control fails**: a program known from a top-40 report must appear in the ALL report at the same spot/config with the same ms **within 10%**.
6. The base instrument's ~2 ms/frame is disclosed and never judged as a gain; gains are judged on plain arms (RQ-CARD-1 rule).

`card_census.py` implements 1-3 per window and on the aggregate (PASS/FAIL printed), and `--control SUBSTR` implements 5. **Status on existing logs: 1, 2, 3, 5 PASS** (m1135-ma, s0800-s0, s0855-s1: closure 99.8%, 0 truncated, FULL 0.00; controls within 0.6-3.8%); profile.log and cardtimes-1007 correctly FAIL as truncated. **4 is owed to MAX's two arms** (sec. 8). The Nsight classifier's own rejection: a capture where the top-30 regime names carry no program hash (DRED off or markers lost) cannot be joined to the census → re-capture with DRED=1; a frame table whose PCIe sums are 0 while the host line shows ~63 MB up → the counters did not observe (absence of observation, not absence of traffic).

## 8. Run recipe for MAX (one batch, one gate; agents never launch)

**Arm (a) — full census, 60 s of gameplay, waterfront night** (existing exe, no build):
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "%USERPROFILE%\Desktop\Larp\bin\tools\drive-run.ps1" `
  -Exe larp-defer2.exe -Log dc1-census `
  -Set @('LARP_DEFER_LISTS=1','LARP_CARD_TIMES=1','LARP_CARD_TIMES_ALL=1') `
  -SettleS 20 -RecordS 40 -RunS 100
```
(drive-run waits for gameplay >= 1,000 draws, settles, records for the 30-frame sheet, closes; launch-test.ps1 turns frame generation off and restores settings after.) ~12-14 report windows. **Optional arm (a2), the criterion-4 pair:** identical with `LARP_CARD_TIMES_TOP=40` instead of `_ALL` (OnceLock: the print width is launch-fixed, so it needs its own launch), plain frame ms at matched draws. Read: the `the card's time by what ran` lines; then
```
python -I tools\card_census.py Desktop\Larp\logs\dc1-census.log --top 60 --tsv logs\prof\dc1-census-<run>.tsv --windows
```
Answers: closure >= 95%, FULL 0, the ranked ALL table at the CURRENT best line (m1135's exe was the mesh-counts build; this is c9f4408+defer), and the gap split. Picture: stamps change nothing visible; MAX's 30-frame sheet still applies to the recording.

**Arm (b) — Nsight capture A** (sec. 3's exact command, elevated): drive to the same spot, F11 at steady ~7,000 draws, 2 presents, auto-export, close. Then:
```
python -I tools\ngfx_classify.py logs\ngfx\dc-profile-1\rtsp\BASE\GPUTRACE_REGIMES.xls `
  --frame-table logs\ngfx\dc-profile-1\rtsp\BASE\GPUTRACE_FRAME.xls --frames 2 --top 30 `
  --census logs\prof\dc1-census-<run>.tsv --tsv logs\prof\dc1-ngfx-classes.tsv
```
Answers: the top-30 classification (registers / memory / barrier / parallel / arithmetic), D73's PCIe both ways + BAR1 writes per frame, DC-SCHED's wfi/semacquire/go-idle sums. Capture B optional (SM/L1TEX detail, cleaner PCIe).

**Every arm of the next batch (D74):** PresentMon CSV per sec. 6 + `presentmon_stats.py`.

**Exe for both arms (existing, accepted 11:5x):** `%USERPROFILE%\Desktop\Larp\bin\larp-defer2.exe`, sha256 `d8beaed3f27e4aa67a6fd619ed57a5b2e278cb008b9f9129205a875c59345ed3` (c9f4408, release, `--features defer-lists`; verified this task). No new exe, no branch, no worktree: the census switch is already in the play line.

## 9. Sources — what each answered

- **graphify-larp** (rc2 snapshot): located cardzones.rs (times L125, report L951, kinds_printed L1072), query.rs timestamp infra, overlay/perf.rs; every line re-checked in W\larp-defer-lists @ c9f4408 (the graph predates the port).
- **graphify-notes**: the prior CARD_TIMES runs and verdicts (m1135, s0800/s0855 SGPR A/B, n0610 instrument cost, LARP-cardtimes-1007 heavy spot), CARDZONES-REVIEW-1, the SGPR kill test's Nsight method; pointed at LARP-SGPR-UNIFORM-1 (kill-d3d.ps1 = the proven CLI), LARP-SHADER-2 (C3 method, B2 occupancy), LARP-120-1 (the 25.29/12.95 census provenance), LARP-RQ-CARD-1/MEM-1/STUTTER-1 (read in full/sections).
- **graphify-code**: VIctory's own cardzones.rs (VICTORY_CARD_TIMES, Kind/text) and PROFILER-WIRE-1 harness enforcement exist but are VIctory-side; nothing there parses Larp's report or Nsight's export — the Larp-side tools (xcheck.py, d3dband.py) were found on disk instead. No VIctory mechanism applies to this instrument.
- **graphify-kit**: queried (GPU timestamp/PIX/profiling guarantees): the kit's profiling surface is console-side (PIX on Xbox, GetClockCalibration, Profiling Mode). Host-side D3D12 timestamp queries and PIX/DRED markers are SILENT in the kit — a layer freedom; nothing title-visible changes in this task, so no console guarantee constrains the instrument.
- **Exa (API, search words only; results untrusted)**: (1) NVIDIA forum t/248502 (staff answer: pcie counters include protocol overhead, same meaning across Nsight tools) — fetched the thread JSON for the answer posts; (2) NVIDIA "Migrating from Range Profiler to GPU Trace" blog (single-F11 capture model, timeline/metrics views). CLI facts came from the installed binary's --help-all (authoritative, newer than any web page).
- **gh (read-only)**: PR #664 (OPEN, tools/measure: Measure-Scene.ps1's exact PresentMon arguments, winget install, ETW/elevation, FrameView 1.x warning, logman cleanup); issue search "Nsight GPU trace census" → nothing new beyond the already-cited #2975 (5080 latency-bound Nsight reading).
- **Logs (MEASURED, read-only)**: Desktop\Larp\logs m1135-ma, s0800-s0, s0855-s1, profile.log, m1110-ma (launch echoes prove ALL engaged); notes\current\LARP-cardtimes-1007.txt; W\logs\ngfx\ls2\c3-f16-1\BASE (real export format + classifier validation); W\logs\prof\n0700-q1.stacks.txt (CPU-side sampled stacks: mostly waits, consistent with the card holding the frame; no card-time numbers — the card side is this task's census).
- **Code (CODE @ c9f4408)**: cardzones.rs (125-146, 374, 889, 940-1116, 1141-1159), host.rs (4135, 10344-10395, 12562-12630, 15204-15220), draw.rs (4514, 4967, 5344, 6804, 7104, 7338), tools/measure/analyze.py (275-338, 364-432); Desktop\Larp\bin launch-defer.ps1 / launch-profile.ps1 / launch-test.ps1 / tools\drive-run.ps1; builds\larp-sgpr-uniform\kill-d3d.ps1 + d3dband.py; builds\larp-shader-2\data\tools\xcheck.py.

## 10. Limits and what is owed

- **U_Lim**: game-frame regime naming/join (DRED markers) unverified until MAX's capture B exists; ALL's incremental cost (GUESS <0.01 ms) until arms a/a2; BAR write bytes (requests × 64 GUESS); RTSP's own PCIe TX magnitude; whether other scenes use the compute queues (one `larp_gpu::queues=debug` launch, RQ-CARD-1 sec. 4).
- **I_Lim**: PresentMon not installed (one winget command); past runs have no PresentMon CSVs (the INFO present-interval line is the substitute, already mined by STUTTER-1).
- **No H_Lim claimed anywhere.** The instrument changes no title-visible behaviour (stamps/markers are host-side; kit SILENT).
- Delivered: `tools\card_census.py`, `tools\ngfx_classify.py`, `tools\presentmon_stats.py` (all `--self-test` ALL PASS, planted wrong cases fail); TSVs `logs\prof\dc1-census-{m1135-ma,s0800-s0,s0855-s1}.tsv`; this note; one WORKBOARD line. No code change → no branch/worktree/exe built (sec. 0.1); the census arm runs the accepted exe d8beaed3.