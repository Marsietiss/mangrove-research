# COMPUTE-GAP-1: which title compute programs make our card gap to Larp, and why (Opus 5.5, 2026-12-07 ~10:1x-10:4x; no game, no Larp launched)

Labels: MEASURED (a log line, named) / CODE (file:line) / GUESS (arithmetic or expectation, not a cause until a run shows it).

## Answer in one paragraph

**MAX's reading ("the gap is in the title's compute") is not shown by the two logs. It is also not refuted.**

What the logs do show:
- **Larp's 27.97 ms does not contain its "between lists" kinds.** CODE: Larp 0890fd3 `crates/larp-gpu/src/cardzones.rs:852` sums the queue from the stretches only. The between-lists kinds are pushed to the list after that sum (`:869` on). The doc comment at `:819-829` says "among them but not in the queue's sum".
  - So Larp's card ran ~25.4 ms of stretches a frame standing at ~6,650 draws (and 26-31 walking).
  - Ours ran 31.3 attributed of 32.9 busy at ~6,400 draws.
  - The like-for-like gap is about **6 ms**, not the ~14 that "27.97 minus 9.8" suggests.
- **The per-hash differences visible on both sides net to about zero:**
  - Ours costs more on three programs: `be6ce5d8` **+0.55**, Gather_Classified_3 `915ed81e` **≥ +0.57**, Gather_Classified_2 `8bbcbda6` **≥ +0.41**. That is ≥ 1.5 ms.
  - Larp costs more on one: `6d7fe774` (RaytraceVBuffer, both of us run Larp's HLSL replacement) costs **2.16 ms** in Larp standing and **< 0.56** in ours.
- **The rest is in each side's unprinted tail.** That is ~10 ms of our title dispatches (every kind < 0.44-0.56 ms) and ~13 ms of Larp's stretches (every kind < 0.14 ms, draws and compute mixed). Neither log can split it by program.
- **I added the print for our side:** `VICTORY_CARD_TIMES_EVERY=dispatches` (branch max/compute-gap 8631a02a6, queued). Larp's side is cut at forty kinds in its code (`cardzones.rs:907`, `take(40)`). There is no switch for more (I_Lim, see S1).

**The largest named cause is a GUESS with strong MEASURED correlation.** Our volumetric-scattering tile classes carry one extra bit whenever our host ray queries answer:
- With answering queries the tiles go to Gather_Classified_2/3/18/19. Without them they go to 0/1/16/17. This holds across 17 card-time runs, including the same helipad pose (114430/114933 against 132219).
- Larp, also answering rays, shows only classes 0/1.

## S1 build side: what MAX runs (Sonnet 5.5, 2026-12-07 ~23:0x; no game or Larp launched)
The two blockers of the morning are gone: a Larp exe that prints every kind, and our every-kind print is in the integration exe (8631a02a6 is in 7b464d7fa). **The complete table does not exist yet: it needs the two launches below.**

All commands from W, PowerShell.

**1. Larp** (run twice: first is warm-up, the second is the measured one; 300 s each, standing, no walk):
```
powershell -NoProfile -ExecutionPolicy Bypass -File builds\larp-allkinds\run-allkinds.ps1
```
Card log: `builds\larp-allkinds\logs\allkinds-<stamp>.log.err`. Exe `builds\larp-allkinds\larp-allkinds.exe` (sha256 1b0e2c981d59...), with its own `shader-replace\`, a copy of the reference run's save (`data\`) and shader cache (`cache\`, 4.3 GB). `ref\larp-run` is not written.

**2. Ours** (the rig is the conductor's: I wrote nothing there):
```
python -I tools\canon.py profile cgap-ours VICTORY_CARD_TIMES=1 VICTORY_CARD_TIMES_EVERY=dispatches,rt VICTORY_DLSS_MODE=performance --why "COMPUTE-GAP-1 S1: per-program card ms, every dispatch; Larp draws 1920x1088 DLSS performance"
$b = (Resolve-Path 'rel045-dev2-check\cause-b1-rev\play-coolfox\Play-cgap-ours-base.cmd').Path
$t = [IO.File]::ReadAllText($b) -replace 'set "EXE=%~dp0(victory-integration-[0-9a-f]{9}\.exe)"', "copy /y `"%~dp0`$1`" `"%~dp0victory-play.exe`" >nul || exit /b 4`r`nset `"EXE=%~dp0victory-play.exe`""
[IO.File]::WriteAllText($b, $t)
rel045-dev2-check\cause-b1-rev\play-coolfox\Play-cgap-ours.cmd x - - auto
```
The middle three lines make it start as `victory-play.exe` (NV 2048 MB shader heap); tested on a stand-in file, not on the rig. Close after warm-up + 60 s steady at the spot: the script reads the last 60 s.

**3. Table:**
```
python -I tools\compute_gap_table.py rel045-dev2-check\cause-b1-rev\bvh-runs\<run>\victory.log builds\larp-allkinds\logs\allkinds-<stamp>.log.err --out notes\current\COMPUTE-GAP-1-table.md
```
Exit 0 = both logs complete; 2 = INCOMPLETE (a program one side did not print is shown as NOT PRINTED with the most it could cost, never 0); 1 = no card lines. Other windows: `--last S`, `--ours-from/--ours-to`, `--larp-from/--larp-to HH:MM:SS` (UTC). Check the printed time range and per-line min-max before reading rows.

**Differences from the brief's wording (MAX decides):**
- `EVERY=dispatches,rt`, not `dispatches`: our title ray-tracing dispatches are a separate group (`cardzones.rs:359`), and without it the table is INCOMPLETE on our side.
- `VICTORY_DLSS_MODE=performance` added: canonical v2 is balanced (2227x1252, MEASURED run 223117); Larp makes DLSS at render 1920x1088 (max-ct log). Drop it from the command if you want the play configuration instead.
- Larp launcher is its own `run-allkinds.ps1` (from `max-run-ct.ps1`; input = `max-input.txt` without the walk), outside `ref\larp-run`.

**Limits of the comparison:**
- **Not the morning's Larp.** The brief's source `ref\larp-20261207` is 1e2ebf4 = v1.1.12 (0890fd3) + 76 commits. Its replacement shaders differ (1aa247ed added, 0aa79340 gone, two `.interface` files gone). Only change of ours: `take(40)` removed (`builds\larp-allkinds\allkinds.patch`).
- **The new exe has never been started** (U_Lim). Plain `cargo build --release -p larp`, 2m54s, exit 0.
- **Not the same place:** ours teleports to the canonical spot (-2029,-5327, noon); Larp stands where its save loads, with its own clock (U_Lim: no Larp teleport looked for).
- **No dispatch counts:** both logs give timed stretches a frame (consecutive dispatches of one program = one), so the table shows stretches.
- Larp's own structure builds are under `layer:` and are not in its compute column; our title builder dispatches are in ours.
- Ours is canonical v2, so be6c and others are no longer in the morning's forms: its numbers will differ from the tables below by design.

**Self-test** (`python -I tools\compute_gap_table.py --self-test`, exit 0):
```
PASS every kind printed: complete, and a program Larp did not list did not run there
PASS ray-tracing dispatches of ours are matched by program hash
PASS MUST FAIL: forty of sixty kinds is INCOMPLETE with exit 2
PASS MUST FAIL: the missing program is NOT PRINTED with a bound, never zero or a plain difference
PASS ours without the every-kind list is INCOMPLETE too
PASS no card lines is not a comparison
PASS only the last 60 s are read
0 failed
```
On real logs (ours 102443 + Larp max-ct standing): all 82 Larp lines parse; it says INCOMPLETE on both sides (Larp "printed 35 of 1460 kinds"; ours had no `rt` list), exit 2.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | build side done 23:0x (section above); table open until MAX's two launches. Morning state: | **Done from what the logs print:** per-hash table below. It covers all 122 steady windows of ours and 65 gameplay windows of Larp, with stretches a frame and each side's print floor. Our title dispatches by hash from the log: 3 programs = **2.04 of 12.2 ms (17 %)**; the other ~10.2 ms is in kinds each under the top-ten floor (0.44-0.56 ms). **Print for ours added:** `VICTORY_CARD_TIMES_EVERY=dispatches` (8631a02a6; 19/19 cardzones tests through tools\lock 10:20; queued on the train). Until the train builds, the existing `VICTORY_CARD_TIMES_WATCH=<hash parts>` gives named hashes at any rank. **Blocked part:** Larp's line stops at its heaviest forty kinds (Larp 0890fd3 `cardzones.rs:907`). A complete Larp column needs a Larp build that prints more: I_Lim (one-line change, GPL; not ours to build or launch without MAX) |
| S2 | done (labels per statement) | Three programs explained from code on both sides plus the cross-run history (S2 below). be6ce5d8: different translated form (Larp LanePairs vs our default whole-wave form), MEASURED cost ratio ~3.4x. Gather_Classified_2/3: same program family, Larp runs it as the title made it. Our cost comes from WHICH classes the title's classifier picks, correlated with host ray queries (MEASURED over 17 runs). Mechanism GUESS. Switches that differ: listed |
| S3 | done | Ranked below: (1) Gather class bit, 1.0-1.3 ms; (2) be6ce5d8 paired form, ≤ 0.55 ms; (3) the unprinted tail, the instrument first. Each with switch, contract and one launch with the line MAX reads. The two existing-switch launches need no build |

No item recommended for exclusion.

## Sources, per source
1. **The two logs (used, main source).**
   - Ours: `R\bvh-runs\20261207-095712-...\victory.log`, 170 card-time lines, 122 of them steady at the start scene (07:58:13-08:00:16 UTC).
   - Larp: `ref\larp-run\logs\max-ct.log.err`, 82 lines. Standing 08:02:24-08:04:30: 26 windows at 6,630-6,711 draws, frame 26.3-27.1 ms. Walking 08:04:35-08:07:49: 39 windows at 7,571-11,329 draws.
   - Also the card-time lines of all 17 of our runs that have them (`rel045-dev2-check\*\bvh-runs`, newest 300 logs searched), for the class history.
   - env.txt not read.
2. **Larp source (used).**
   - v1.1.12 = 0890fd3 (`ref\larp-run\BUILD.txt`, per LARP-CARD-SCOUT-1), read with `git show 0890fd3:` in `ref\larp-scout-20261207`.
   - Files: `cardzones.rs` (what the line sums); `indirect.rs` (program names; how indirect dispatches run); `larp-shader/src/emit/by_hash/whole.rs`, `by_hash.rs` (be6c form); `shaders/replace/` (which programs are replaced).
   - The Gather header text is from `7c1419b5888b6d38.compute.hlsl` at the scout head. Its file history begins 12-05, which is before 0890fd3; the program family's description does not depend on the build.
3. **Ours (used, by grep).**
   - `build-integration` 6f17570f8. **The code graph is missing:** `docs\graph\src-current\graphify-out\graph.json` is not on disk (GRAPH-REBUILD-FIX-1 is on it since 10:24). I_Lim, so grep instead.
   - Files: `cardzones.rs`, `victory-shader/src/emit/mod.rs`, `tile_lists.rs`, `rtsites.rs`, `progreplace.rs`, the rig's `profile-reflect38.txt`.
4. **Kit.** Not opened. The two title-visible questions are both silent in our contracts:
   - Which tile class the title computes from its ray answers: RT-A8/A9 say inline tracing is title code; RT-A14 is SILENT on build quality, hit ties and non-opaque candidate order.
   - Translation form: no rule in CP/GX/RT/WT. The console runs wave64 as hardware.
   - Nothing to look up without a concrete rule question.
5. **api-docs.** Not needed: no D3D12 behaviour question arose.
6. **Notes used:** LARP-CARD-SCOUT-1, NATIVE-RANK-1 (rank 5, wave forms), SHADER-XLATE-1/-2 (static counts of be6c / 8bbc / 915e), RT-CUBES-1 (8bbcbda6 = Gather_Classified_2), MAX-SKYSCOPE-1 (a1bf269d sorts the classified tile lists), the WORKBOARD lines of 10:05 / 10:14 and 12:0x / 13:33 of 12-06.
7. **Exa.** Not used: private task, nothing sent outside.

## S1. Per compute program: ours against Larp (ms a frame; mean (min-max, stretches a frame))
MEASURED, all steady windows.
- **Ours:** 122 windows. Title dispatches 11.9-14.5 (steady 12.0-12.6). Busy 31.9-34.2. Our top-ten floor 0.44-0.56.
- **Larp standing:** 26 windows. Stretches 25.19-25.58. Of that, listed kinds 12.43-12.59 and tail 12.75-13.11 ms in ~1,450 kinds. Floor 0.123-0.136. Listed compute 3.85-4.07.
- **Larp walking:** 39 windows. Stretches 26.17-30.86. Floor 0.124-0.182. Listed compute 2.86-4.66.
- "< x" = under that side's print floor in every window, so it is not printed.
- Names are Larp's comments (`indirect.rs:477-561`, `bvh.rs:277`, `whole.rs:72`).

| program | name (Larp's) | ours, start scene | Larp, standing | Larp, walking | ours minus Larp standing |
|---|---|---|---|---|---|
| 915ed81ea580a276 | Gather_Classified_3 | 0.71 (0.53-0.75, 1.0) | < 0.14 | < 0.18 | **≥ +0.57** |
| be6ce5d849d51127 | CS_ShadowRenderTiledCascadesCB | 0.78 (0.73-0.84, 1.0) | 0.23 (0.23-0.24, 1.0) | 0.33 (0.27-0.47, 1.0) | **+0.55** |
| 8bbcbda6008eaa37 | Gather_Classified_2 | 0.55 (0.52-0.58, 1.0) | < 0.14 | < 0.18 | **≥ +0.41** |
| 3a79195f06d3ed85 | - | 0.55 in 1 window (2.9) | < 0.14 | < 0.18 | transitional |
| eae3498e6553afa8 | - | < 0.56 | 0.12 in 1 window | < 0.18 | ≤ +0.44 |
| 55679a0547649d0b | - | < 0.56 | 0.13-0.15 in 14 (7.0) | 0.13-0.16 in 14 (7.1) | ≤ +0.42 |
| 5a51983c7d66607b | - | < 0.56 | 0.14 (1.0) | 0.14-0.15 in 26 | ≤ +0.42 |
| f0c91b4d2578f5bf | - | < 0.56 | 0.16 (1.0) | 0.18 (0.17-0.19) | ≤ +0.40 |
| 940c2635dc1312f4 | - | < 0.56 | 0.16 (1.0) | 0.23 (0.17-0.38) | ≤ +0.40 |
| fd46520032208bed | - | < 0.56 | 0.20 (1.0) | 0.20 | ≤ +0.36 |
| 71883e40620a567a | (tester diffusion list) | < 0.56 | 0.28 (1.0) | 0.15-0.27 in 36 | ≤ +0.28 |
| 34fb51b8a0312e82 | - | < 0.56 | 0.28 (1.0) | 0.32 (0.30-0.32) | ≤ +0.28 |
| 2dc364df5d3278b8 | - | < 0.56 | 0.29 (1.0) | 0.14-0.35 in 38 | ≤ +0.27 |
| 6d7fe7745ab9c6d8 | RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar (replaced by Larp's HLSL on both sides) | < 0.56 | 2.16 (2.11-2.27, 3.0) | 1.17 (0.43-1.88, 3.0) | **≤ -1.60** |
| bc6ca78d5425c179 | Gather_Classified_1 | < 0.56 | < 0.14 | 0.63 (0.29-0.75, 1.0) | n/a (walking only) |
| 2fe078146e7045ff, 3e28ebd6128bd351, 3b471c122be79b3e (BatchCullMeshlets) | - | < 0.56 | < 0.14 | 0.13-0.17 in 1-6 windows | n/a |

**How much of our 12.2 ms the table covers:** 2.04 ms (be6c 0.78 + 915e 0.71 + 8bbc 0.55) = **17 %**. The other ~10.2 ms is in kinds each < 0.44-0.56 ms.

**How to print all of ours.**
- **Today (exe 6f17570f8):** no switch prints every kind. `VICTORY_CARD_TIMES_WATCH=<parts>` (`cardzones.rs:96-151`) prints named hash parts at any rank, as a sum per part. A part `compute` would give one sum of all dispatches, not one per hash.
- **Added:** `VICTORY_CARD_TIMES_EVERY=dispatches` (also `rt`, `draws`; comma list; launch; default empty = the card-times line byte-identical).
  - Branch max/compute-gap 8631a02a6.
  - It appends `; every kind of title dispatches (VICTORY_CARD_TIMES_EVERY), N kinds, X ms a frame, as name ms (...): dispatch [compute <hash>] ms (stretches, longest); ...; M kinds under 0.005 ms, Y ms together; unaccounted 0.000 ms`.
  - Test `cardzones::tests::every_kind_of_an_asked_group_is_given`. It fails if a light kind is dropped instead of summed, if another group's kind leaks in, or if an unread second prints 0 instead of NOT OBSERVED.
  - Tests run: `tools\lock run --kind test --owner COMPUTE-GAP-1 -- cargo test -p victory-gpu --lib -- cardzones --test-threads=1`: 19 passed, 0 failed (10:20). The first attempt failed on my test's zero stamp, which the instrument rightly reads as unread; the test data was fixed.

**Larp's side.** No complete column can come from this log: Larp prints its heaviest 40 kinds of all sorts (`cardzones.rs:907`).
- Larp standing total compute is somewhere between 3.9 ms (listed) and 3.9 + 13.0 ms (if the whole tail were compute). That cannot be compared with our 12.2.
- To close it, a Larp build with `take(40)` raised, or a compute-only list, plus one Larp launch: I_Lim. It is a GPL one-liner, but a Larp build is outside our tooling. MAX's call.

## S2. The three programs (and the one that goes the other way)

### Gather_Classified_3 (915ed81e) and _2 (8bbcbda6)
- **What they are (CODE, Larp):**
  - CS_Gather_Classified_0..31 are 32 programs from one source, the scattering chain's volumetric raymarch. A frame dispatches about seven of them, **each indirect over the tiles of its class** (Larp `shaders/replace/7c1419b5888b6d38.compute.hlsl:1-2`).
  - A group is 8 x 4 pixels = **one console wave of 32**, with no wave operation (same header, ":36-37": "No wave operation ... Nothing here depends on the host's wave width").
  - Per pixel it marches the view ray through five 3-D volumes with shadow compares. It writes two 3-D targets at a third of the resolution and eight 2-D targets (":4-14").
  - So **there is no wave-form difference to fix in these programs.** Their cost is the number of tiles in the class times the march length.
- **Dispatch count and size:**
  - MEASURED: 1.0 stretch a frame each, ours.
  - CODE: indirect, args written by the classifier and sorted per class by CS_SortRayTiles a1bf269d (Larp `a1bf269d5b19f025.compute.hlsl:1-2`; replaced by Larp's HLSL on BOTH sides: our log `program replaced ... hash="a1bf269d5b19f025"`, 07:57:19.926).
  - Larp executes these records **as the title made them** (`indirect.rs:565-569` `bounded()`: every program not in `OVER` returns Some; `:519/:523` mark both as `Bound::Writer`).
  - Ours: how our indirect clamp treats them was not read (U_Lim; our clamp pass is in `our pass: list close: ... indirect and budget passes 0.52`).
- **Resources:** title textures and volumes (header). Where ours live: NOT OBSERVED (the card-times "views bound" count covers vertex/index views only).
- **Whether Larp replaces or skips them:** neither. They run translated in v1.1.12: no `915ed81e` / `8bbcbda6` in `0890fd3:shaders/replace/`. Larp simply has **no tiles in classes 2/3**, so these programs print < 0.14 ms in every Larp window (MEASURED). Larp's classes are 0 (loading, 0.42-0.51) and 1 (walking, 0.29-0.75).
- **The cross-run history (MEASURED, our 17 card-time runs; windows where the hash is in our top ten):**
  - Runs **without** host ray queries:
    - 032253 / 033011 / 111602 / 114430 / 114933 (FAST, helipad) and 121649 (HOST_RT=shadow, no RT_SITES=host).
    - Classes **0, 1, 16, 17**: `c7feccae`, `bc6ca78d`, `84eafa50`, `8a7b6807`. Never 2/3.
  - Runs **with** host ray queries (RT_SITES=host):
    - 132219 (helipad, the same pose as 114430/114933), 135513, 142523, 201010, 223253, 010629, 025209, 025524, 094602, 095712.
    - Classes **2, 3, 18, 19** dominate: `8bbcbda6`, `915ed81e`, `776d835d`, `87df9971`. 132219 and 142523 still show some class 0.
  - Classes 2, 3, 18 and 19 are 0, 1, 16 and 17 plus one bit (value 2).
- **Reading (GUESS):**
  - One input of the title's tile classifier turns on in most tiles when our host ray queries answer, and it selects the costlier gather variants.
  - Larp answers rays too and never shows the bit in these windows. Either our answers differ from Larp's where the classifier looks, or Larp's scenes never meet the condition.
  - The condition is unknown (U_Lim): the classifier was not read. Scene differs (start scene vs Larp's own save spot and walk).
  - **This is not proof that ours is wrong:** the console with real RT may set the bit too. The launch in S3 #1 splits it.
- **Switches that differ** (ours: rig `profile-reflect38.txt`):
  - `VICTORY_HOST_RT=shadow`, `VICTORY_RT_SITES=host`, `VICTORY_RT_REFLECT=1`, `VICTORY_RT_REFLECT_RESOLVE=1`, `VICTORY_PROGRAM_REPLACE=all` (+`_SIG=rows`), `VICTORY_HOST_RT_POOL=1`, `VICTORY_HOST_RT_BARRIER_FIRST=1`, `VICTORY_HOST_RT_SWEEP=1`, `VICTORY_HOST_RT_ARENA_FREE=1`.
  - `VICTORY_START_CLOCK=12` (noon) and `START_SPOT` -2029,-5327.
  - Larp: all settings default (LARP-CARD-SCOUT-1 row 11). Its clock and spot are unknown.

### be6ce5d849d51127 (CS_ShadowRenderTiledCascadesCB)
- **Larp form (CODE):** `Rule::LanePairs` (0890fd3 `larp-shader/src/emit/by_hash/whole.rs:72`). Meaning (`by_hash.rs:197-203`): every host thread carries **two console lanes**, so a 32-lane host wave is a whole console wave. Wave-wide values come from the host wave itself, with no group barrier and no group memory but a counting dword.
  - The entry comment (`whole.rs:52-71`): 8 x 16 threads = two console waves, each lane two pixels of the tile, no LDS, no `s_barrier`.
- **Our form (CODE):** not paired by default.
  - `wave_pairs_only()` (`victory-shader/src/emit/mod.rs:733-751`) returns `(false, true)` for be6c: it is in the tester list (`:715`), but with `VICTORY_WAVE_PAIRS_ONLY` unset only the water hashes pair.
  - So be6c takes our default wave64-on-32 form for the shadow programs. The doc comment above the tester list says "here the shadow programs already translate exactly (471d1ebd, ... fedad73b)". That is the whole-wave form, where the two host waves exchange through group memory (NATIVE-RANK-1 rank 5, "the simulated whole-wave form").
  - SHADER-XLATE-1 row 47 calls be6c "w64 pairs". That conflicts with the code read here: U_Lim until a `shader translated` line names the form, and our log line does not.
- **Dispatch:** MEASURED 1.0 a frame. CODE: one of the cascade tile passes (`victory-gpu/src/tile_lists.rs:528`), dispatched over the cascade tile list.
- **Cost:**
  - MEASURED: ours 0.78 at 1080p (1.18-1.37 at 1440p, runs 094602/R36).
  - Larp 0.23 standing / 0.33 walking at 1088p.
  - Ratio ~2.4-3.4x on the same program and about the same pixel count. Scenes differ, so the tile count differs too (GUESS that the form is most of it).
- **Larp:** runs it translated in LanePairs form (not replaced: no be6c in `0890fd3:shaders/replace/`).

### 6d7fe7745ab9c6d8 (RaytraceVBuffer ... WithFar): the other way
- Both run Larp's HLSL replacement: CODE `0890fd3:shaders/replace/6d7fe7745ab9c6d8.compute.hlsl`; MEASURED our `program replaced ... hash="6d7fe7745ab9c6d8"` at 07:57:20.685.
- Larp 2.16 standing (3 dispatches a frame); ours under 0.56.
- GUESS: fewer rays reach it in ours (binning by what our reflection rays hit), or Larp's scene has more reflective surface.
- It offsets the +1.5 ms above. Not a fix for us. It says the table's visible part does not explain the gap.

## S3. Fixes ranked by card ms a frame
Non-compute items of ours, for completeness and not ranked here: list close passes 0.52, compare 0.21, sync list 0.32, list starts 0.67 vs Larp 0.52 (MEASURED). These are owned by HEAP-HOOKS / the scout's port 3.

### 1. The Gather class bit: 1.0-1.3 ms (MEASURED cost in ours: 915e 0.71 + 8bbc 0.55; Larp < 0.14 each)
What is saved is ours minus what classes 0/1 would cost. Larp walking pays 0.29-0.75 for class 1, so the net is GUESS 0.5-1.3.
- **Switch:** no fix switch exists yet: the cause is not known. The step is a diagnostic launch with existing switches.
  - `VICTORY_RT_SITES=compare` (`rtsites.rs:27-29`, launch): the console walks stay and answer, and the host query runs beside them, counted.
  - Same exe 6f17570f8, Play-reflect38 profile otherwise.
  - Plus `VICTORY_CARD_TIMES_WATCH=c7feccae,bc6ca78d,8bbcbda6,915ed81e,84eafa50,8a7b6807,776d835d,87df9971` (classes 0-3 and 16-19).
  - Ledger: `seen --exe 6f17570f8 --switch VICTORY_RT_SITES=compare` = NOT SEEN.
- **Read:** the watched part of `card times per frame`.
  - Classes 2/3/18/19 fall to NOT SEEN or near 0 and 0/1/16/17 appear: the bit follows our host answers. Next: compare our answers with the walks' for the classifier's ray program (RT-SPOTTY-2 / RT-CUBES owners; the RT-CUBES-3 compare counters are in the same line set).
  - The bit stays: the class is the scene's, and the gap is not ours to fix there.
  - Stop after 3 steady windows at the start spot.
- **Title-visible:** with compare, the title sees the console walks' answers, as it did before RT_SITES=host. A fix would change the answers of the title's own inline ray queries.
  - RT-A8/A9: tracing is title code, and the answers must be what the console's hardware gives for its structures.
  - RT-A14 is SILENT on build quality, ties and non-opaque order.
  - Any answer change needs a correctness observer and the user's sign-off (SILENT is no licence).

### 2. be6ce5d8 in Larp's lane-pair form: ≤ 0.55 ms (MEASURED ours 0.78 vs Larp 0.23 standing)
- **Existing switches, exact values (launch; the translation is cached by program, so this is a separate launch and a cold compile for be6c):**
  - `VICTORY_WAVE_PAIRS_ONLY=be6ce5d849d51127` and `VICTORY_WAVE_PAIRS_FP32=non-ieee-rne-ftz`.
  - CODE `mod.rs:733-751`: a named hash gets `(true, false)`, so its FP32 reductions need the mode confirmed (`paired_fp32.rs:255-262`). be6c's mode writes were checked as part of the tester list, which is why the confirmed mode is the one to name.
  - The wider existing alternative is `=tester` (28 programs, water and diffusion included). rankB on 12-06 measured it: 191ecaed 0.46 -> 0.25, but card busy +0.5 and frame +2.8 at the noise edge. Too broad for this question.
  - Ledger: tester on 6f17570f8 NOT SEEN.
- **Title-visible:** the shadow mask picture. The form is ours (no contract rule: SILENT; console wave64 semantics are the reference). NATIVE-RANK-1 rank 5: the user's eye is needed. The failure looks like 16x16 tile blocks black or lit.
- **Launch:** Play-reflect38 profile + the two switches + `VICTORY_CARD_TIMES_WATCH=be6ce5d849d51127`. Read `be6ce5d849d51127 X` in the watched part against 0.78 (this run) and Larp's 0.23, the title dispatches group against 12.0-12.6, and the user's eye on cascade shadows. Whether our paired form is Larp's LanePairs line for line: GUESS (same idea, two console lanes a host thread; not compared line by line).

### 3. The unprinted tail: up to ~5 ms, location unknown (U_Lim)
- **Instrument (new, queued):**
  - After the train: `VICTORY_CARD_TIMES_EVERY=dispatches,draws` in the next measured run, any run with `VICTORY_CARD_TIMES=1`. No launch of its own is needed.
  - Read `every kind of title dispatches ... unaccounted 0.000 ms` and the same for draws. Rank our programs over ~0.05 ms and set them against Larp's printed forty.
  - Default empty = byte-identical line. Title-visible: nothing (our log only): SILENT n/a.
- **Larp side:** a complete Larp column needs Larp's `take(40)` raised (I_Lim, MAX's call; one Larp launch).
- With both, the ~6 ms like-for-like gap (31.3 attributed vs 25.4 stretches) can be split into draws vs dispatches by hash. Today the visible part nets to ~0.

## Not checked / limits
- One launch each, different scenes and draw counts. Larp's standing window is the closest match (6,650 vs 6,400 draws), not the same place.
- Larp's stretch sum vs ours: the same design, but our "unattributed" 1.66 has no exact Larp twin (Larp puts list-boundary time in its between-lists kinds). The like-for-like figure uses our attributed 31.3.
- The classifier's inputs and the meaning of the class bit were not read (U_Lim). The 17-run correlation also changes exe and scene in most pairs. The cleanest pair is 114430/114933 vs 132219: same helipad pose, different exe AND host queries.
- Our indirect clamp's handling of the Gather records was not read (U_Lim).
- No independent review of 8631a02a6 (CONDUCTOR step 6). It holds and stores no game memory: an instrument only.
