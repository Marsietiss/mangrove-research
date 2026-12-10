# RT-SPOTTY-4: what draws the white specks; who writes the ghost input of the probe resolve (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-spotty3` (worktree `W\build-rt-spotty3`, integration 8e3ae956c merged first: fast-forward), commit **508573a84**, queued on the merge train.
Labels: MEASURED / CODE / KIT / GUESS. Limits: H_Lim / I_Lim / U_Lim. Picture task: NO CAPTURE (picture correctness, no ms claim).
Brief amended twice by MAX (12:56, 12:57): S1 = name the pass that draws the specks, no wave-form changes (the approximate wave census moved to WAVE-EXACT-1).

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done (normal: the title's floating dust; nothing to fix) | MEASURED in run 20261207-124745's dump (frame 24859): the specks are in the scene colour the scene TAA reads (`CS_SceneColorTemporalResolveDualOutputWithLumaDOFAware` b2b1ea29 in1+48, image 039) and not in the resolved probe lighting (34fb51b8 out1+152, image 087): 358 vs 5 isolated bright pixels in the same top-left quarter (pictures `notes\current\RT-SPOTTY-4-scenecolor-vs-probe.png`, `...-zoom.png`). They are 1-3 px, cross object edges (drawn over the banner's edge and the sign), float in mid-air and move between pictures 1.5 s apart (MAX's R46-specks-crop-pair.png). Larp shows the same: its interior picture (HOST-RT-REFLECT-3-larp-interior-0258.png, bottom row) has the same small white dots in the air in front of the ceiling and walls, at other places in adjacent frames (`notes\current\RT-SPOTTY-4-larp-dust-crop.png`). So they are drawn after the RT lighting into the scene colour: the title's own indoor dust particles. The exact draw (pixel program name) is named by the census of S2 in the next dump (draw rows writing b2b1ea29's in1+48); not needed for the verdict. |
| S2 | blocked, U_Lim (one launch, no new code needed after this commit) | Built: the dump's WRITER CENSUS (below) + `VICTORY_RT_DUMP_ONLY`. Why run 124745 could not name the writer (MEASURED, its summary line): the dump took 91 images and then hit its 512 MB cap (`3294 over the cap`): the rest of frame 24859 and all of frame 24860 were not taken, so "no dumped pass writes it" is NOT evidence that no pass writes it (absence of observation). Strongest lead (CODE + GUESS): in1+24 (R11G11B10, 2560x1440) is the title's screen-space radiance cache, written by `CS_CacheScreenSpaceRadiance` later in the frame (ambient.rs: "the light the visible surfaces send out, the title keeps it for its own screen traces, the frame before"); its name holds "Radiance", so the dump takes it, but only before the cap. Its picture (a smeared, repeated copy of the character, shelves without their textures) fits a buffer that keeps old frames where it is not rewritten, or accumulates with a reprojection that does not move it. Which of the two, and whether we feed it a stale input (motion / previous depth), is what the launch below answers. No fix built: a clear of a title input whose writer is not named would change title-visible behaviour at a SILENT rule on a guess (I_Lim by choice, sign-off needed). |

## 1. S1: the specks are the title's dust (MEASURED + Larp picture)
- Dump of run 124745, frame 24859 (`rel045-dev2-check\cause-b1-rev\bvh-runs\20261207-124745-mangrove-series-x-play\rt-dump\rt-dump-24859\`):
  image 039 = `CS_SceneColorTemporalResolveDualOutputWithLumaDOFAware_ecd3fb1f` (b2b1ea29bc3987db) in1+48, 2560x1440 R16G16B16A16_FLOAT (format 10), mean 0.4921: the scene colour (lit, textured, particles drawn) before the scene TAA. White dots everywhere in front of the dark ceiling.
  image 087 = `CS_ScreenProbes_TemporalResolve_ReflectiveCaustics_a911b49c` (34fb51b8a0312e82) out1+152: the resolved probe lighting. No dots (its grain is a dither pattern near edges, not dots).
  Count (pixels at least 2.5x brighter than every neighbour 2 px away, sum of RGB >= 300, x < 1280, y < 700): scene colour 358, probe lighting 5.
- Shape: 1-3 px dots with no relation to the surface behind them (they sit over the banner's edge and over the sign's letters: `RT-SPOTTY-4-scenecolor-vs-probe-zoom.png`, left half).
- Larp (the reference that the user judged right) shows the same dots in the air of an interior, moving between adjacent pictures.
- Not ours to fix. The particles' light atlas program `ptfx_CS_lightAtlas_Sprite` 2561af95 runs Larp's replacement file in this run (MEASURED: `program replaced ... hash="2561af9577c47289"` line 2002; per-frame `2561af95:0.03[replaced]`), so its APPROXIMATE translation (line 1994) is not what runs. Its list stays with WAVE-EXACT-1.
- The eight programs of the original S1 list, for WAVE-EXACT-1 (names from Larp's by_hash tables, CODE; none is in the probe / irradiance chain): f0aa2b1e / f7982472 / acf14a70 / 3c196d81 = CS_ScanMip3/2/1/0 (Larp: idle-LDS-reads rule only, no wave-wide rule); 2561af95 = ptfx_CS_lightAtlas_Sprite (Larp WaveWideMade; runs Larp's file here); 13698681 = CS_GatherDensityAreaForReadBack (Larp ConsoleBranches; replaced by Larp's file); c06aa621, 2e92491c = no name in Larp, containers not on disk (U_Lim).

### Why VICTORY_SHADER_SAVE did not reach the exe (MEASURED, CODE)
`Play-reflect46.cmd` sets it (line 4) and then calls `Play-reflect46-base.cmd`, whose line 12 is `for /f "delims==" %%v in ('set VICTORY_ 2^>nul') do set "%%v="`: every `VICTORY_*` set before the base is erased. `VICTORY_SHADER_SAVE_ONLY` arrived because it is in `profile-reflect46.txt` (line 142, read through `MANGROVE_SETTINGS_FILE`). The same cause voided run 20261207-023631 (board 02:43, VICTORY_PROGRAM_REPLACE_DIR). How MAX sets it next time: a line `VICTORY_SHADER_SAVE=<run folder or W\logs\...>\shaders` in the profile file (CRLF line, as every line there), never in the outer .cmd.

## 2. S2: the writer census (CODE, commit 508573a84)
`crates/victory-gpu/src/rtdump.rs` (+ hooks in `draw.rs`, `list.rs`, `pipeline.rs`):
- While a dump takes its frames (the live `rt_dump=once|two` with `VICTORY_RT_DUMP` armed at launch), every write the title records is noted, without a copy and without touching the image cap: a dispatch of ANY program (named or not) with its table UAVs (`draw.rs` `rt_dump` -> `rtdump::wrote_dispatch`, direct and indirect dispatches: both call sites), a draw with its render targets (`draw.rs` `bind_timed` -> `wrote_draw`, noted at bind), `CopyResource` / `CopyTextureRegion` / `ResolveSubresource` destinations, `ClearRenderTargetView` / `ClearUnorderedAccessView` (`list.rs`, the title's call before any host check). Each write names the program (the container's `<name>_<8 hex>_Wrapped` identifier, remembered at shader creation when the dump is armed; `unnamed` + hash otherwise) and its recording order.
- `index.txt` gets a last column `writer` for every `in` row: the last write to that texture recorded before the read (`<kind> <who> (frame N)`), or `none before the read; written after it by ... : read as a history`, or `NONE SEEN in the frames taken (kept from before the dump, or written by a path the census does not hook)`. `writers.txt` lists, per input taken, every write of its texture in the frames taken (kind, frame, order, who; up to 24) and ends with the census line.
- The census line (log, `victory_gpu::host`, info, after the dump's summary): calls per kind (dispatch / draw / copy / clear-rtv / clear-uav / resolve), writes noted, over its own cap (400,000), inputs with a writer seen `k of n`. All kinds 0 = `WRITER CENSUS SAW NOTHING ... no observation`, never "no writer".
- `VICTORY_RT_DUMP_ONLY=<pass name part or hash prefix>,...` (launch, read once): images of those passes only (the census still sees everything); the line says how many pass dispatches it left out.
- Off = old path: no `VICTORY_RT_DUMP` at launch or no dump taking: `wrote` is one atomic load (`BUSY`) and returns; `remember` one `OnceLock` read; the draw hook two atomic loads (`wanted()`). The index has one more column (dump folders only).
- Not hooked (I_Lim, cost only): writes by the copy engine outside the title's list calls (`copyengine.rs`), and console metadata clears that do not come through `ClearRenderTargetView`. The `NONE SEEN` verdict says so in its own words.
- Recording order is the order in which our lists were recorded: across lists recorded on other threads it is not the card's order (said in the doc comment); `two` frames settle "this frame's write" against "last frame's".
- Contract: SILENT (no RT / dump contract file); nothing the title can see changes (notes in our memory only).

## 3. The one launch MAX runs (S2; I launched nothing)
Profile = `profile-reflect46.txt` on the train exe with this commit, changed only by (all in the PROFILE file, CRLF, not in the .cmd):
- `VICTORY_RT_DUMP=off` (arms the dump; already there in 46)
- `VICTORY_RT_DUMP_ONLY=34fb51b8,CacheScreenSpaceRadiance,b2b1ea29` (the resolve, the radiance cache, the scene TAA: the cap is then not spent before frame 2)
- keep `VICTORY_RT_DUMP_HASHES` as in 46 (harmless); keep `victory_gpu::host=info` in VICTORY_LOG.
Steps: gun shop as in run 124745 (the R46 view; ghost seen by the user in the garage too); pan the camera left-right 3 s so the character moves on screen, then hold still; set live `rt_dump=two`; wait 10 s for the writer; STOP-RUN.
What answers it (run folder `rt-dump\rt-dump-<n>\`):
1. Log: `RT dump (rt_dump): writer census (RT-SPOTTY-4): ... calls (dispatch D, draw R, ...)`: D > 0 and R > 0 = the census observed (positive control). `SAW NOTHING` = not observed: the launch did not answer.
2. `writers.txt`, the rows of `34fb51b8` `in1+24` (one per frame):
   - `dispatch <hash> CS_CacheScreenSpaceRadiance_..._Wrapped (frame N)` = written this frame before the read: the smear is in what that program writes; look at its own images (taken by ONLY) and at ITS `in` rows' writers (its previous output = it accumulates; a motion / depth input with `NONE SEEN` or an old frame = a stale input of ours).
   - `none before the read; written after it by ... (frame N)` in frame N and the frame N+1 row naming the frame-N write = the resolve reads last frame's cache by design (a history): then the ghost is in the cache's own output: same next step.
   - another program / a draw / a copy = that is the writer (the lead was wrong; its name is in the row).
   - `NONE SEEN` in both frames with D, R > 0 = written by a path not hooked (copy engine) or kept from before: then the cause is a missing clear / write of ours (next task: hook the copy engine; I_Lim).
3. Pictures: the resolve's in1+24 in both frames and the cache's outputs (`hash ... out`), side by side: repeated copies that stay put while the camera pans = kept old content; copies that trail the motion = accumulation without reprojection.
Then a fix behind a new switch (default off) on the named writer's input, with a must-fail test; changing what the title sees there needs the user's sign-off (SILENT rule).

## 4. Tests (module only, through tools\lock, owner RT-SPOTTY-4)
`tools\lock.cmd run --kind test --owner RT-SPOTTY-4 -- cargo test -p victory-gpu --lib -- rtdump:: rtchain:: --test-threads=1` (VICTORY_LDS_BOUNDS=1, VICTORY_LDS_LOOP_ATOMICS=1; log `W\logs\rt-spotty-4-test1.log`): **17 passed; 0 failed; exit 0** (lock granted 13:08:06, released 13:09:41; tests compiled after the two self-review fixes).
New tests and their must-fail cases:
- `rtdump::program_names_are_the_wrapped_identifier`: fails if a longer identifier (`x_WrappedMore`) is taken, if a container without `_Wrapped` is named, or an empty name passes.
- `rtdump::only_takes_the_passes_listed`: fails if an unlisted pass is taken or a listed one (by hash prefix or name part) is left out; unset takes all.
- `rtdump::the_writer_is_the_last_write_before_the_read`: fails if a write after the read is named as the writer, if another resource's write is counted, or if the none case reads as clean.
- `rtdump::a_census_that_saw_nothing_is_not_an_answer`: fails if all-zero kinds read as "0 of N inputs have a writer".
- `rtdump::the_census_notes_only_while_a_dump_takes_frames`: fails if a write is noted with the dump idle (off path) or after its phase ended, or none is noted while taking.
- `rtdump::the_census_hooks_are_in_place`: fails if a hook named in sec. 2 is removed from list.rs / draw.rs / pipeline.rs (reachability).
Not run: check.py, a release exe, any game (merge-train rule).

## 5. Sources
- Code graph: `graphify explain "crates/victory-gpu/src/rtdump.rs::wanted"` (graph.json): callers `draw.rs` `rt_dump` (:5622) and `rtdump::after`; lines verified in the worktree after the merge. Other sites (draw.rs `bind_timed`, list.rs copy / clear / resolve entries, pipeline.rs `shader`) read in the worktree.
- Notes graph: board 02:43 (the base .cmd clears every VICTORY_ variable: same cause as the SHADER_SAVE loss), SHADOW-GHOST-1 (CS_CacheScreenSpaceRadiance as the previous frame's screen radiance; earlier ghost ranking).
- Kit graph (kit 10.0.26100.9661): queried for render-target clears / metadata clears / history; nothing that decides S2 (the hits are compression and CMASK decoding overviews; no rule on a title's own history buffers). Contracts in docs\contracts: SILENT on RT, dumps and history buffers. The wave64 question left with S1's amendment (WAVE-EXACT-1).
- Larp (ref\larp-scout-20261207 a8d0dee, ref\larp-20261207; GPL-3.0-or-later, credit Larp): by_hash tables for the program names (sec. 1); no rule or file for CS_CacheScreenSpaceRadiance or 34fb51b8; its interior picture as the reference for the dust. No code copied.
- Exa: not used (the dump images and Larp's picture decided S1; S2 needs the launch, not the web).
