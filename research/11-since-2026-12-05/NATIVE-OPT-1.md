# NATIVE-OPT-1: the card's work, what already covers it, and what to turn on (Sonnet 5.5, 2026-12-07 ~14:3x-)

No game launched by me.
Labels: MEASURED (log, run named) / CODE (file read) / GUESS (arithmetic or expectation).
Profiler: the capture source is the card-times per-kind stamps (`VICTORY_CARD_TIMES_EVERY`). No PIX capture taken by me.

## Answer first

1. **Nothing is left to port as hand-written code.** All 86 Larp replacement programs are already in our set; CNF's 85 are a subset. `shaders/replace` of the newest Larp tree (a8d0dee) does not differ from the retarget source (1e2ebf4). (CODE: directory diff.)
2. **None of the top 20 card kinds has a replacement.** The 19 replaced programs that cost card time here sum to 0.48 ms. (MEASURED, run 102443.)
3. **WARNING: the be6ce5d8 pairs recipe of Play-reflect41/42 turns the water passes off.** `VICTORY_WAVE_PAIRS_ONLY=<names>` replaces the default water list, it does not add to it. Runs 103812 and 104546: `host pipeline refused` for `5dc3b25986622949` and `6f225b641c5b0708` (2 of 2). Runs 102443 and 141742 (unset): both made, 0 refused. (MEASURED + CODE `emit/mod.rs:730-747`.) COMPUTE-GAP-1 S3 #2 gives that recipe; do not use it as written.
4. The cost is spread: top 10 = 7.30 ms, top 20 = 10.74 ms of 29.56 ms title kinds (478 draw kinds, 440 dispatch kinds).

Table source: **run 20261207-102443** (Play-reflect40, exe eecde0123, Series X + host RT, 2560x1440 scene, reference spot), mean of **540 card-time windows 08:26:00-08:35:10Z**. Card busy 35.33 of 38.62 ms; title draws 15.18, dispatches 15.20, title RT 1.18, list starts 0.70. Stamps on (their card cost not measured, U_Lim). Differs from reflect58: stamps, HEAP_HOOKS=check, no `RT_WAVE_WIDE=chain` / `SHADOW_BACK=2`.

| # | ms/frame (count) | kind | replaced? | what covers it today |
|---|---|---|---|---|
| 1 | 1.273 (1) | cs be6ce5d849d51127 (cascade shadows) | no | **paired form MEASURED 0.60-0.65 (run 104546)**; Larp pairs it. FFX (1.29 -> 0.78, R36 -> R38). XLATE_FAST -16.6 % host ALU |
| 2 | 0.913 (25) | ms adc5c689 + ps 64ea0f34, 3rt | no | XLATE_FAST -35.1 / -35.7 % |
| 3 | 0.880 (28) | ms df4b2c77 + ps d9fcb8a4, 3rt | no | XLATE_FAST -33.9 / -31.2 % |
| 4 | 0.819 (34) | ms 0a2ea81c + ps 19acd330, 6rt | no | XLATE_FAST -15.9 / -23.7 % |
| 5 | 0.629 (1) | cs 915ed81e (Gather_Classified_3) | no | XLATE_FAST -33.3 % |
| 6 | 0.609 (1) | cs 8bbcbda6 (Gather_Classified_2) | no | XLATE_FAST -34.1 % |
| 7 | 0.600 (29) | ms a6a6702e + ps 43fc2af1, 3rt | no | XLATE_FAST -34.8 / -31.2 % |
| 8 | 0.544 (9) | ms da22b2ad + ps d4f7cbbb, 6rt | no | XLATE_FAST -20.4 / -35.5 % |
| 9 | 0.514 (17.5) | ms 29f7805f + ps 19acd330, 6rt | no | XLATE_FAST (pixel -23.7 %) |
| 10 | 0.514 (1) | cs 34fb51b8 | no | XLATE_FAST -31.5 % |

Rows 11-20: 89a62261+6539386a 0.480 (-35 %) | fe660f2d+b0e293b1 0.387 | cs 2dc364df FinalGather 0.358 (-28 %) | vs 25ebc920+ps 60aa3af5 0.354 (ps -32 %) | cs df11dcd0 0.352 | cs c7feccae Gather_Classified_0 0.348 | cs 922e1d0e cascade shadows alpha 0.306 (**paired form available**; -16 %) | 867e5203+8866d7d1 0.294 | cs 9146291b BatchCullInitArgs 0.285 (45) | ff2afa5e+3084ebdc shadow 1024x4096 0.279.
Percentages are static host-ALU counts (SHADER-XLATE-2), not card time; rows without one were not counted.

By target (draws): 6rt 6.18, 3rt 4.01, 1rt 1.35, shadow 1024x4096 1.07, 2rt 1.07.
**The draws are mostly not pixel-bound** (MEASURED): the 44 % smaller scene of R38 moved title draws only from 14.6-15.6 to 13.6-13.8 ms.
**Replaced today** (`program replace per frame`, run 104546, 86 listed): dispatches 29.12 = replaced 29.12 + refused 0 + not offered 0; draws 1.00 replaced. None of rows 1-20.
**Class bit** (rows 5, 6): MAX's compare run 103812 shows classes 2/3 also with the console walks answering; MAX closed it as not ours. Why Larp shows only 0/1: U_Lim.

## S2. What would remove time, per uncovered kind

**Ported / implemented: nothing.** There is no hand-written file we lack, and Larp's only per-hash rule among the top kinds is `LanePairs` for be6c/922e, which our existing switch covers. No worktree, branch or train entry: nothing to put on it.

### OPUS STAGE 1: pass the mesh program's own output counts (all mesh draws, ~10 ms)
- **What:** `mesh_prologue` (`victory-shader/src/emit/lower.rs:5660-5734`) calls `setMeshOutputCounts` with the DECLARED maxima and writes every primitive as degenerate first; culled primitives (bit 31) are also emitted degenerate (`emit_indices`, `:13644-13699`). The code says: "Pass the program's own counts if that shows in frame time." Larp has the same shortcut (`larp-shader/src/emit/lower.rs:6173`).
- **Facts (Exa, vendor pages, untrusted):** D3D12 mesh spec: one call, dominating every output write, not in divergent flow, first active thread's values used, writes past the counts undefined. NVIDIA recommends index compaction over degenerate triangles.
- **Design:** the console's counts come from one lane's `s_sendmsg GS_ALLOC_REQ`; find that site, prove the value is the group's at a uniform point dominating all exports, call there, guard exports and pre-fill by the counts, else keep the maxima. Larp already finds those blocks (`emit/lower.rs:2765-2793`).
- **Expected:** GUESS 0.2-1.5 ms. Share of empty slots NOT OBSERVED (U_Lim). First: one PIX capture (draws of adc5c689 / 0a2ea81c: mesh primitives emitted vs reaching the rasterizer); under ~20 % degenerate = do not build.
- **Must-fail test:** a mesh program asking for fewer primitives than declared: the drawn primitive count equals the request (fails today). Divergent request keeps the maxima. Switch off = byte-identical DXIL.
- **Switch:** new launch switch, in the shader-cache key only when set. Contract: shader-internal, SILENT; results must match.

### OPUS STAGE 2: Gather_Classified 915ed81e / 8bbcbda6 (~1.2 ms)
No hand-written file exists (Larp's class-4 replacement is by its header a decompile of the translation). Candidates: guard selects (634 / 618 static) and `v_cndmask` extraction. GUESS 0-0.4 ms beyond XLATE_FAST; drop if XLATE_FAST moves them under 0.1 ms. Must-fail: differential old/new run with a planted one-bit change caught.

### OPUS STAGE 3 (only if XLATE_FAST converts)
`v_cndmask_b32` (2,348 sites), `tbuffer_load_format` (63 ALU each; 19 % of mesh 0a2ea81c). SHADER-XLATE-1 sec. 4.

## S4. Audit: every card-side optimization in exe 23994c296

Switch names without the `VICTORY_` prefix. "Play" = Play-reflect58 + the launcher. Defaults CODE; verdicts from WORKBOARD / archive / `ledger\verdicts.jsonl`.

### A. On today (qualified, or already in the play configuration)
| switch=value | what it cuts | correctness status | card-ms evidence | in the generator? |
|---|---|---|---|---|
| PROGRAM_REPLACE=all, _SIG=rows | hand-written programs instead of translations | interface check, refused = translation; in play since 12-07; no separate eye sign-off per program | 104546: 29.12 of 29.12 listed dispatches replaced; 19 of them cost 0.48 ms at the spot | **no** (rows below) |
| WAVE_PAIRS_ONLY unset (water pairs 5dc3b259, 6f225b64) | water passes run at all on 32-lane hosts | user "water is FINE" 12-01 (the 28-hash tester set, Series S, `archive` 18:03) | correctness | default |
| WAVE_WIDE_ONLY (launcher, 5 hashes) | exact wave64 form | launcher setting; 6871d6e4, 926c46ba, a10179ab are now replaced anyway | none | launcher |
| RT_WAVE_WIDE=chain | exact form for the probe chain | RT-SPOTTY-3, run 124745 (correctness) | no saving claimed | yes |
| SHADER_OPT unset (= 63) | exact clean-up passes of translations | exact by design | AMD figures only | default |
| DLSS=1, DLSS_MODE=balanced | upscaling | user's choice | already counted | yes |
| CNF_BARRIER_FIX=1, TILE_LISTS=both, LDS_BOUNDS=1, LDS_LOOP_ATOMICS=1 | fixes (cost, not save) | judged fixes | none | yes / launcher |
| CARD_STEPS=2, CARD_PASS_BATCH=1, CARD_CHANGED_LIST, CARD_REHASH_RUNS, COMPARE_WIDE=1, INDIRECT_BATCH=2, INDIRECT_WINDOW=1, JOIN_PARTS=8 | our own passes and sends (mostly CPU) | in base for days; **open**: CARD_STEPS=2 without LEARN is a suspect in the 14:2x van picture (CAR-RENDER-1 D2) | our work ~1.3 ms of card | pinned |

### B. Qualified and compatible, was off: now ON in the generator
| XLATE_FAST=1 | -26.8 % host ALU on 28 hot programs (static), all translations | exact: model over f32 edge classes, card test 5080 + WARP, must-fail (SHADER-XLATE-2). Compatible with PROGRAM_REPLACE (run 143717: 29.52 of 29.52 replaced) | **none matched yet**: 223253 (12-06) invalid, two changes; 143717 today not like for like | **yes (this task)** |

### C. Not qualified: test (arms in S6)
| switch=value | what it would cut | what is missing | evidence |
|---|---|---|---|
| WAVE_PAIRS_ONLY=water+be6c+922e, _FP32=non-ieee-rne-ftz | cascade shadow programs | user's eye on shadows (SILENT). The R42 one-frame look had the water passes off | be6c 1.28 -> 0.60-0.65 ms (102443 / 104546) |
| WAVE_PAIRS_ONLY=tester (28) | the same plus others | shadows and sky unjudged; rankB 12-06 not a win (card busy +0.5, one launch each) | 191ecaed 0.46 -> 0.25 |
| SERIES_X_FFX_PATH=1 | scene at the DLSS scale | picture changes: user sign-off | R38: card -2.5..-3.5 ms (performance) |
| SHADER_OPT=127 | adds exact pass 64: the dwords of one console load read four per call | has a unit test; never run in the game on this card; new cache key | none on NVIDIA ("worth nothing" for a like idea on AMD, code comment) |
| OCCLUSION_QUERIES=real (live) | title may skip what it asks about (13 queries a frame at the spot) | its WARP must-fail test was not rerun after the fix; SILENT: sign-off | none; GUESS ~0 ms |

### D. Not enabled, with the reason (not optimizations, or disqualified)
| switch | reason |
|---|---|
| XLATE_FAST=maxmin-unsafe | NOT exact (sign of zero); -3.1 % ALU |
| CASCADE_ALPHA_SKIP=1 | removes the title's alpha shadow pass: fewer results, not a faster way to the same ones |
| ROOT_SRV_DIRECT=1 | takes back a device-removal fix (upstream PR #493, code comment) |
| TREE_CULL_WIDE=1 | tree pop-in fix, a correctness item; was only run combined with TWIN_HOME=title (batch 10), so unjudged alone. Needs its own eye check, not a card-ms arm |
| RDNA_FLOAT | AMD hosts only; nothing on this card |
| WAVE_WIDE, WAVE_PAIRS (global), WAVE_LOCAL and the other translator form switches | experiment / diagnosis forms of correctness paths; no card-saving claim found. Not individually traced (U_Lim) |
| INDIRECT_WIDE=query | a fix, queued (max/rt-spotty3), not in this exe |

### E. Judged broken (kept out)
| config | what broke | citation |
|---|---|---|
| WAVE_PAIRS_ONLY=<names without the water two> | water pipelines refused | runs 103812, 104546 (this note) |
| water programs 5dc3b259 / 6f225b64 in the wave-wide form | black / turquoise rectangles | tester report, code comment `emit/mod.rs` |
| 926c46ba (Submerged) in the wave-wide form, not paired | black 16 px steps under water | user picture 12-01 17:13 (`archive\workboard`; it is replaced by Larp's file today) |

### Compatible with
| switch | together with | status |
|---|---|---|
| XLATE_FAST | PROGRAM_REPLACE, RT set | run 143717 (replaced 29.52, refused 0) |
| XLATE_FAST | pairs list, SHADER_OPT=127, FFX | by construction (translator part and cache key); **not run together** |
| pairs list | PROGRAM_REPLACE | be6c and 922e are not replaced; 104546 ran be6c paired beside it (water off in that run) |
| pairs list | XLATE_FAST | be6c's counted translation is already the pairs form (SHADER-XLATE-1/-2) |
| FFX path | host RT set | R38 (reflect36 base); not run on reflect58/59 |
| SHADER_OPT=127, OCCLUSION=real | any of the above | never run: U_Lim |

## S5. Profile rows

SILENT picture changes that wait for the user's eye and are therefore NOT in the generator: the shadow pairs, SERIES_X_FFX_PATH, OCCLUSION_QUERIES=real.

**Done in `tools\make_profiles.py`:** new `GPU_ROWS` (FAST and AUDIT, not REFERENCE) = `VICTORY_XLATE_FAST=1`. Checked: `make_profiles.py --exe ...23994c296 --commit 23994c296 --check` exit 0, row present in the exe. Profiles NOT regenerated (rig is MAX's; the user is playing). MAX's play launcher reflect59 already has it.

**For MAX to decide (not added by me):** the generator does not carry the play profile's replacement set. These have only ever run together, and RT_REFLECT changes the picture and adds card work, so they are a feature choice for the default, not an optimization row I should flip:
```
('VICTORY_PROGRAM_REPLACE', 'all', 'perf', 'Larp/CNF replacements, junction program-replace beside the exe'),
('VICTORY_PROGRAM_REPLACE_SIG', 'rows', 'perf', 'replacement rows matched by signature'),
('VICTORY_RT_REFLECT', '1', 'host-rt', 'host reflections, as the user plays'),
('VICTORY_RT_REFLECT_RESOLVE', '1', 'host-rt', 'with RT_REFLECT'),
('VICTORY_HOST_RT_POOL', '1', 'host-rt', 'pooled per-frame RT buffers'),
```
`make_best.py` builds the double-click play profile from profile-fast, so without these rows a regenerated "best" launcher has no replacements.

## S6 (and S3). Arms: one gate, judged by card busy, independent of frame time

Measure: `card times per frame ... TOTAL card busy X of Y ms` (stamps), or without stamps `the card's clock per frame: nothing of ours queued N ms (card about P% busy)`. No baseline arm: compare with run 102443 (busy 35.33; draws 15.18; dispatches 15.20; be6c 1.273; 922e 0.306), same spot, noon.

**Warm-up first, per distinct environment.** XLATE_FAST, SHADER_OPT and the pairs list each change the translation, so a first launch is cold and is not a measurement.

| arm | = | answers | expected card busy (GUESS) |
|---|---|---|---|
| P | reflect59 + `VICTORY_CARD_TIMES=1`, `VICTORY_CARD_TIMES_EVERY=dispatches,draws` | XLATE_FAST at the same pose (the verdict still owed) | -0.3..-1.5 |
| X | P + the pairs lines below + `VICTORY_SHADER_OPT=127` | pairs by the be6c / 922e rows; pass 64 by the other rows (stacked, attributed per hash) | a further -0.8 pairs; pass 64 unknown |
| Y | X + `VICTORY_SERIES_X_FFX_PATH=1`; then live `occlusion_queries` off/real ABAB in the same launch | FFX; occlusion (queries line + draw count) | a further -1..-2 (balanced); occlusion ~0 |
| Z | the config that passed the eye checks, `VICTORY_CARD_TIMES=0` | card busy without stamps, and frame ms | |

```
VICTORY_WAVE_PAIRS_ONLY=5dc3b25986622949,6f225b641c5b0708,be6ce5d849d51127,922e1d0ee1e19a85
VICTORY_WAVE_PAIRS_FP32=non-ieee-rne-ftz
```
(Profile files are CRLF. The water two must stay in the list.)

Stop each arm after 3 steady windows. Negative control for XLATE_FAST: 1f1fbd86 (replaced) must not move.

Lines that must be there: `VICTORY_XLATE_FAST: cheaper translations`; `WAVE64-PAIRS-ONLY translated with paired Wave64` for be6c and 922e (none = fell back); NO `host pipeline refused` naming 5dc3b25986622949 or 6f225b641c5b0708.

After each arm: `python -I tools\ledger.py ingest-run <run folder>`, then one `ledger.py verdict --run <id> --kind perf ...` per arm with `--no-capture "card-times per-kind stamps are the capture"` (or the PIX file).

Picture checks (user's eye, sign-off before any default): pairs = cascade shadows (16x16 black or lit blocks) and shallow / under water; FFX = sharpness, thin geometry, ghosting, HUD; SHADER_OPT=127 and XLATE_FAST = should be identical; occlusion = coronas, flares, popping.

## Sources, per source
- graphify-notes: first call. graphify-code: progreplace, cardzones, mesh emission, xlate_fast; exact lines read in `build-integration`.
- Logs: 102443 (main), 104546, 103812, 141742, 143717, 094602, 095712. env.txt not read.
- WORKBOARD + `archive\workboard`, `ledger\verdicts.jsonl`, `make_profiles.py`, `xrt_defaults.py`, profile-reflect58, the switch index `docs\anchors\VICTORY_FLAGS.md`.
- Exa: one search (mesh output counts). Kit: not opened (no title-visible change made).
- Larp / CNF trees: directory diffs and greps.

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | top-20 table, run 102443, 540 windows |
| S2 | blocked (I_Lim), partial | expected ms written; nothing portable. Open: OPUS STAGE 1-3. No code port, no branch, no train entry |
| S3 | done | arms folded into S6 |
| S4 | done | tables A-D. The audit covers card-side switches found by name and by the translator's reads; the ~800 other VICTORY_ names (CPU, diagnostics) were not traced one by one |
| S5 | blocked (I_Lim), partial | XLATE_FAST row in the generator; the replacement + reflection rows handed to MAX; profiles not regenerated |
| S6 | done | arms P / X / Y / Z above (not run: MAX runs) |

No item recommended for exclusion.

## Not checked
- No new card measurement by me. The 4-hash pairs list has not been run.
- Share of empty mesh slots (U_Lim; PIX capture named in stage 1).
- Rows 9, 12, 15, 16, 18-20 have no static ALU count.
- What df11dcd0 and 34fb51b8 are.
