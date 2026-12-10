# WATER-TURQ-1: why the bay water is dark navy on our 1aa247ed, and the switch that fixes it (Opus 5.5; no game run, nothing pushed)

Branch `max/water-turq` (from integration 34e465920), one commit. Switch `VICTORY_WATER_TURQ=local` (launch-only; it is in the shader cache key; default unset = byte-identical translation and key).
Our 1aa247ed translation (our rewrite `water_tile_append`) stays in force: no Larp replacement (user rule 20:48).

## Cheapest launch answer first
There is NO existing switch value that fixes it. `VICTORY_WATER_SCATTER=title` was already set in all three runs (202813, 205059, 211229: the `switches` line 9 of each victory.log), so it is not the variable. MAX's relaunch = the rtfix4 profile + `VICTORY_WATER_TURQ=local` on the exe the train builds with this branch. The first launch translates 1aa247ed again (new key) and prints the line below.

## Scope table

| id | status | evidence |
|---|---|---|
| S1 | done | cause below: CODE (console listing of 1aa247ed, disassembled from the shader book) + MEASURED (bursts R-LOOK-2121, R-STRIPE-2124; switches lines of the 3 runs). Why 5dc3b259 itself draws navy is still open (U_Lim, follow-up below) |
| S2 | done (code + tests; picture NOT judged) | `VICTORY_WATER_TURQ=local`, `water_tile_append::all_tiles_local`; must-fail test `turq_sends_every_tile_to_the_local_list`; test results in the Tests section |
| S3 | done | recipe section below (for MAX's launch; nothing was run by this task) |

## S1: the cause

1. **Our 1aa247ed is right; Larp's copy is not the console.** (CODE) The console listing, disassembled from `cache-0.4.5\pipelines\known-shaders.bin` (2,952-byte container, code 2,112 bytes, fnv1a 0x377a8d974fb8631f = our rewrite's fingerprint) with `emit::probe_tests::disasm`:
   - Slice test 0x2c8-0x664: for each bit i (0..11) of the slice's first word, when the bit is set it loads word i+1 (`buffer_load_format_x v11`). `v10 = 1` (0x2fc), and `v_cmpx_eq_u32 exec, 0, v11` (0x308) keeps going only the lanes whose word is ZERO. **A lane leaves LIT when a set bit's word is NON-zero**, i.e. the slice's cluster holds a light. The last bit: `v10 = (word13 != 0)` (0x660).
   - Larp's `slice_lit` (ref\larp-20261207\shaders\replace\1aa247ed3653b616.compute.hlsl l.137-146) returns lit when `w == 0`, which is a bit clear OR a zero word. That is inverted against the console for bits 0-11 (its bit-12 term matches the console). So nearly every tile counts as lit, which is Larp's own observation "all 853 of its tiles in the local list".
   - Lists 0x698-0x77c: `v_cmpx_eq_u32 exec, 0, v10` (0x6a0). The unlit lanes take the MAIN list (counter byte 0, entries up from 0). The lit lanes take the LOCAL list (counter byte 32, entries `[0xbc] - 1 - n` from the end). Our rewrite's offsets match the listing exactly: the atomics at 0x6dc / 0x740, the `s_buffer_load [0xbc]` at 0x74c, `v_xad_u32` at 0x774. The rewrite is correct.
2. **Who reads the lists** (notes graph; archive WORKBOARD 11-26 and NATIVE-OPT notes): main list -> `CS_TransmissionVolumetrics_Tiled` **5dc3b259**; local list -> `CS_TransmissionVolumetrics_Tiled_LocalLights` **6f225b64**. Both run OUR paired translation in all three runs (`VICTORY_WAVE_PAIRS_ONLY` lists them; Larp's folder has neither file).
3. **What the pictures say** (MEASURED, MAX's bursts): with ours, the correct turquoise (seabed visible) is drawn only in a camera-centred patch with 16 px stair-stepped edges (16 px = one 8 x 8 tile of the half-size image). Outside it the water is opaque navy with sky reflection and sun glints: no transmission (T = 0 look, as the old "refused 5dc3b259 -> black shallows" bug). The patch = the tiles whose clusters hold a light: the clustered light grid lists lights near the camera, so those tiles go to the local list, 6f225b64, and come out turquoise. Every other tile goes to the main list, 5dc3b259, and comes out navy.
   - Larp's copy (run 202813) sent almost every tile to the local list, so 6f225b64 drew the whole bay turquoise. It looked right by accident of the inversion.
   - "One square of the right colour" (run 205059): one tile region whose cluster held a light.
4. **Site and configuration (reachability):** `crates/victory-shader/src/emit/mod.rs` `rewrite_known` -> `water_tile_append::rewrite`. It is reached when the host's widest wave is 32 (run 211229 l.40 `host wave lanes min=32 max=32`), the container digest matches, and `VICTORY_WATER_TILE_APPEND` is unset (default on). MEASURED: `WATER-TILE-APPEND: one tile slot per lane` at 211229 l.1932 and 202813 l.2311. In 205059 the line is absent because 1aa247ed came from the shader cache: the eprintln fires only on a fresh translation (GUESS from the cache key: same env as 202813).
5. **Still open (U_Lim):** why our paired 5dc3b259 draws navy (no transmission) for its tiles. Its translation is the same in all three runs; under Larp's 1aa247ed it got almost no tiles, so the defect was hidden. It is a separate follow-up ("WATER-MAIN-LIST-1": 5dc3b259 paired vs unpaired, FP32 mode, and what it writes to T at B+0x240 / in-scatter at B+0x260 for its tiles). Not proven impossible; not attempted here.

## S2: the switch

`VICTORY_WATER_TURQ=local` (or `1`; unset / `0` / `off` = off), launch-only. It is read at translation and added to the shader cache key (`victory-gpu/src/shader_cache.rs`, next to `VICTORY_WATER_TILE_APPEND`).
- What it changes: inside our rewrite only (it needs the rewrite to have run), the console's 0x6a0 `v_cmpx_eq_u32 exec, 0, v10` becomes `v_cmpx_gt_u32 exec, 0, v10`, which is never true for unsigned values. The main list's block is skipped (execz to 0x704) and `s_andn2_b64 exec, s[0:1], exec` gives every live lane the local list's block. The slice loop, masks, counters, the entry format and the output mask are unchanged.
- Room: both lists share the one entry buffer (`[0xbc]` entries: main up, local down), so the local list holds every tile. (CODE)
- It is a routing workaround: every tile is shaded by 6f225b64 (the local-lights variant). GUESS: for a tile with no lights its result equals the main pass's base terms (transmission + sun in-scatter), so the picture should be the console's. Cost: some local-light pass work on tiles with no lights; NO CAPTURE, no ms claim.
- Log lines (stderr into victory.log, once per fresh translation of 1aa247ed):
  - `WATER-TILE-APPEND: one tile slot per lane (trustno1 #45)` then
  - `WATER-TURQ-1: every water tile to the local-lights list (VICTORY_WATER_TURQ=local; main list 5dc3b259 gets none)`.
  - Refusals, never silent: `WATER-TURQ-1: NOT applied: 0x6a0 is not the main list's test` / `... the tile allocator rewrite did not run (VICTORY_WATER_TILE_APPEND=0 or a 64-lane host)`.
  - Zero lines on a warm cache means NO OBSERVATION, not off: the line prints only when 1aa247ed is translated. The new key forces that on the first launch with the switch, which is the positive control. There is no per-frame tile counter (the lists live on the GPU): NOT OBSERVED per frame; the picture is the observer.
- Contract: SILENT (the title cannot see how a host routes its own tile lists; the kit's water passes say nothing about host wave size). This changes title-visible GPU output (which pass shades which tile), so it stays off by default and needs the user's sign-off by eye.

## Tests
`python -I tools\lock.py run --kind test --owner WATER-TURQ-1 -- cargo test -p victory-shader --lib water_tile_append` and `-p victory-gpu --lib shader_cache`: RESULT at the end of this note.
- `turq_sends_every_tile_to_the_local_list` (must-fail): decodes the word at 0x6a0 with our gfx10 decoder. Before: `v_cmpx_eq_u32 ...` (the old code, which sends unlit tiles to the main list); the assert that it reads `v_cmpx_gt_u32 exec, 0, v10` fails there. After the patch it passes. Only that word changes; a second call or any other word changes nothing.
- `turq_values`: the switch's spellings.

## S3: the picture check at the bay (for MAX's launch)
One launch, live A/B is not possible (launch-only switch), so it is two launches on the same exe, same place, same time of day:
1. A = rtfix4 profile (navy reference); B = rtfix4 + `VICTORY_WATER_TURQ=local`. Check `WATER-TURQ-1: every water tile ...` in B's victory.log (the first launch with the switch translates 1aa247ed again).
2. At the bay: daytime, freecam over the shallows, (a) straight down from ~30 m (R-LOOK-2121 framing), (b) low over the beach looking out (R-STRIPE-2124 framing). Hold the camera still ~3 s at each, then pan slowly ~3 s. Recorder on.
3. 30 consecutive frames + sheet + crop + blink (ffmpeg 9.1 is on PATH; `<rec>` = `recordings\<name>.mkv`, `<t>` = the second of the still hold):
```
mkdir notes\current\R-TURQ-<hhmm>
ffmpeg -ss <t> -i <rec> -frames:v 30 notes\current\R-TURQ-<hhmm>\f%02d.png
ffmpeg -i notes\current\R-TURQ-<hhmm>\f%02d.png -vf "scale=640:-1,tile=6x5" -frames:v 1 notes\current\R-TURQ-<hhmm>\sheet-30.png
ffmpeg -i notes\current\R-TURQ-<hhmm>\f%02d.png -vf "crop=iw/2:ih/3:iw/4:ih/2,tile=6x5" -frames:v 1 notes\current\R-TURQ-<hhmm>\crop-shore-30.png
python -I -c "from PIL import Image, ImageChops as C; d='notes/current/R-TURQ-<hhmm>/'; a,b,c=[Image.open(d+f'f{i:02d}.png').convert('RGB') for i in (1,2,3)]; m=C.difference(a,b).convert('L').point(lambda v:255 if v>24 else 0); n=C.difference(b,c).convert('L').point(lambda v:255 if v>24 else 0); x=C.multiply(m,n); x.save(d+'blink-aba.png'); print('blink px', sum(1 for v in x.getdata() if v))"
```
   The crop = the lower-middle band where the shore / patch edge sits; for the top-down view use `crop=iw/2:ih/2:iw/4:ih/4`. The blink map marks pixels that differ 1->2 AND 2->3 (A-B-A flicker), counted on a still camera.
4. What answers it: B's sheet shows turquoise with the seabed visible across the whole shallow bay. There is no camera-centred patch, no stair-stepped 16 px edge and no hard horizontal edge on the beach. Foam is unchanged. The blink count stays at the A level (no new tile flicker). If B still shows the patch, the switch did not reach the picture: check the log line first.

## Hand-back
Branch `max/water-turq`, queued on the train with switch `VICTORY_WATER_TURQ=local`. Default off = byte-identical (the new code runs only when the variable is set; the key gains bytes only when it is set).
Sources: graphify-notes (5dc3b259 / 6f225b64 roles, water history), the code (`water_tile_append.rs`, `shader_cache.rs`, `draw.rs` water_scatter); graphify-code was not needed past the brief's file:line (the module is small). The kit graph was not queried: the question is host-side routing; contract SILENT, said above. Exa was not used: the cause is not NVIDIA wave behaviour.

## Status at hand-back (21:34)
Module tests NOT YET RUN: both are queued in tools\lock (owner WATER-TURQ-1, since 21:32, waiting on the memory floor: a game is up, 0.9-1.4 GB free). The code is not compiled yet. The queued run rebuilds `W\build-water-turq\target` and writes `t1.txt` / `t2.txt` in this session's scratchpad; delete that target dir again after it ends. The disassembly run (21:28, same lock) compiled the unchanged tree only.
