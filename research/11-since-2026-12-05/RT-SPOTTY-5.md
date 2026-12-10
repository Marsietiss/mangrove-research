# RT-SPOTTY-5: why the final gather writes the ghost into the probe resolve's input (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-spotty3` (worktree `W\build-rt-spotty3`; integration e80a63aa4 merged first, fast-forward), head **e565752ab** (queued on the merge train 14:07); tests ran on fa0682aed, and e565752ab only removes the unused `rtdump::after` wrapper.
Session 2 of the task (session 1 died on an account limit at 11:40Z with no code written; its measurements are reused below and marked as such).
Labels: MEASURED / CODE / EXT (outside text, untrusted) / GUESS. Limits: H_Lim / I_Lim / U_Lim. Picture task: NO CAPTURE (picture correctness, no ms claim).

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done (code + module tests; not yet run in a game) | `VICTORY_RT_DUMP_ONLY` now makes ANY program it names a pass of the dump (name part of its `_Wrapped` identifier or hash prefix; `rtdump::only_name`), so FinalGather's own `in` / `out` textures are taken and every `in` gets its writer rows (`writers.txt`, the RT-SPOTTY-4 census, unchanged). Unset ONLY = the old set exactly. New: `VICTORY_RT_DUMP_DEPTH=1` (launch, default off) takes depth / typeless textures too (run 133159 refused 12 views as "not a plain colour format": depth and hi-Z are likely among them); refusal rows now name the format; `layouts.txt` lists each taken program's whole resource layout (table, heap = textures picked by index, constants), so inputs no image shows are at least named. |
| S2 | done as a ranked cause with the proving launch (not proven: one launch decides) | Lead 1 (MEASURED + CODE + EXT): FinalGather_0's indirect dispatch asks for about 67,440 groups in x; our clamps let NVIDIA run up to 2^20 by vendor ID, which D3D12 defines only up to the device's reported `Max1DDispatchSize`; the class-0 tiles then keep old content (the ghost = an old frame's character, the streaks = old pictures). Lead 2 (GUESS): FinalGather's per-pixel noise input reads as a constant. Sec. 2. Recipe sec. 3. |
| S3 | done as a first fix behind a switch (default off), must-fail test; full fix open (I_Lim) | `VICTORY_INDIRECT_WIDE=query` (launch): the clamps run up to the device's reported `Max1DDispatchSize` (D3D12 OPTIONS25; 65,535 when not reported), not 2^20 by vendor. Defined behaviour, but a device reporting 65,535 then leaves the last ~1,905 tiles of FinalGather_0's list undone (about 1.7 % of the picture): the WHOLE list needs the dispatch folded into y with the group renumbered in the program (XCL's way; translator + clamp + command-signature change, not built: I_Lim, cost). Every mode logs one line with the reported size (the deciding number). Title-visible at a SILENT rule (which of the title's groups run): user sign-off before any default. |

## 1. What was measured (existing dumps, no new run)
Run 20261207-133159 (exe 23994c296, gun shop, chain on), dump `rt-dump-16670`, frames 16670 and 16671 (the resolve 34fb51b8's inputs, same views both frames; "changed" = grey difference > 8 of 255 between the two frames' PNGs; MEASURED, my script on the PNGs):

| view (resolve 34fb51b8) | writer (census) | changed between frames | mean diff |
|---|---|---|---|
| in0+520 (R16G16_FLOAT: motion) | draws | 3.3 % | 2.75 |
| in1+16 (material masks) | GenerateMaterialMasks | 79.5 % | 38.0 |
| **in1+24 (R11G11B10: the ghost)** | **FinalGather_0 then _1** | **0.6 %** | **0.27** |
| in1+48 | FinalGather_0 then _1 | 18.6 % | 5.8 |
| in1+88 (R11G11B10) | FinalGather_0 then _1 | 40.7 % | 19.1 |
| in1+96 (1280x720) | FinalGather_0 then _1 | 0.0 % | 0.41 |
| out1+152 (resolved lighting) | the resolve | 22.1 % | 8.5 |

- The camera hardly moved (motion texture 3.3 % changed), yet in1+88, another output of the same two dispatches, changes on 40.7 % of its pixels (per-frame noise of a stochastic gather), while in1+24 keeps 99.4 % of its pixels: what the two FinalGather dispatches leave there is close to frame-static.
- Picture (session 1 and mine, `notes\current\R50-ghost-in24-finalgather.png` and image 16670-005): the real character in the right place in a dark colour, a larger white copy of the character above-left of it, long parallel diagonal streaks, the top 7 rows of 16-px tiles 100 % zero (ceiling), 57.2 % of the texels zero (index.txt: written 42.8 %).
- Both FinalGather programs translate in the normal form (session 1, log); the `VICTORY_ZERO_VIEW` warning in the run is the water in-scatter default (5dc3b259 / 6f225b64 s1+80), not FinalGather (CODE, draw.rs `WATER_INSCATTER`). The five refused programs (0x80070057) are particles / triangle collection / heap defrag (HOST-RT-REFLECT-3), none in this chain.

## 2. S2: which input is wrong, ranked
**Lead 1: the dispatch size of FinalGather_0 (ours). MEASURED + CODE + EXT; the mechanism on the card is GUESS.**
- CODE (`indirect.rs` `widest`, inherited from the initial import): the title's final-gather tile lists are one group per 8x4 tile, 115,200 in all at 2560x1440; a captured frame had 67,440 for 2dc364df (FinalGather_0) and 47,760 for 940c2635 (FinalGather_1). The clamp lets X up to 2^20 run as asked on any NVIDIA or AMD card (by PCI vendor ID; the comment's basis for NVIDIA is the Vulkan driver's figure). FinalGather goes through the batched clamp (`VICTORY_INDIRECT_BATCH=2` in the run; draw.rs: one record, no count, not split), same WIDEST.
- EXT (DirectX-Specs "Increased 1D Dispatch Dimensions", local mirror `ref\api-docs\DirectX-Specs\d3d\D3D12IncreasedDispatchDimension.md`, and the same page found by Exa): X above 65,535 is defined only up to `Max1DDispatchSize` that the device reports (OPTIONS25); a runtime or driver without the feature reports 65,535; the runtime does not clamp or drop, the driver gets the record as is. XCL commit fe650b66 (found by Exa, "dispatches of more than 65 535 groups in X are folded into Y"): an RTX 5060 Ti hung on indirect dispatches of 72,512 / 75,072 groups. Larp (`ref\larp-scout-20261207` `crates/larp-gpu/src/indirect.rs`, GPL-3.0-or-later, credit Larp): lists 2dc364df ("FinalGather_0_1_1_0: 115,200 at 1440p") among the programs whose dispatches it splits into parts of 65,535 with a group base, and notes that clamped, the bottom tiles kept what they showed before. Larp does not replace FinalGather, screen traces or hi-Z (no replacement file; CODE, grep).
- How it fits (GUESS for the card's behaviour, MEASURED for the numbers): if the 5080 does not run X = ~67k as asked (only part of the list, or a group number that wraps), most class-0 tiles are not written that frame and keep what an earlier frame left: frame-static content (in1+24: 0.6 % changed), an old frame's character (the white copy, larger and higher: the character or camera were elsewhere then) and old streaks, while class-1 tiles (X = ~47,760 < 65,535) run normally. The 40.7 % of in1+88 that change is close to the class-1 share of the screen in the one captured frame (41.5 %), and 57.2 % zero in in1+24 close to the class-0 share (58.5 %): suggestive only (different frames, different views).
- The deciding number nobody has: what the 5080's driver reports as `Max1DDispatchSize`. This commit logs it in every mode.

**Lead 2: FinalGather's noise input reads as a constant (GUESS).** Coherent ray directions (every pixel the same random sample) give exactly a sharp shifted copy plus parallel streaks, and with a constant across frames a static picture (Exa: SSGI ray generation from a blue-noise texture plus a per-frame offset). Against it: in1+88 from the same dispatches is noisy and changes per frame. A noise texture picked through the resource heap would not show as an image: `layouts.txt` names it (`srv heap ...`). U_Lim until the dump.

**Lower (GUESS):** a wrong hi-Z / depth (streaks, but rays with per-pixel directions would give noise, not a sharp copy); a render-size vs output-size mismatch (would scale the whole picture, not only the character); not ruled out, now visible with `VICTORY_RT_DUMP_DEPTH=1`.

## 3. The one launch MAX runs (I launched nothing)
Train exe with this commit, profile = `profile-reflect50.txt` (chain on), changed ONLY in the profile file (CRLF lines; the base .cmd clears every `VICTORY_*` set outside the profile, RT-SPOTTY-4):
- `VICTORY_RT_DUMP=off` (arms; already there)
- `VICTORY_RT_DUMP_ONLY=FinalGather,34fb51b8` (replaces `34fb51b8,CacheScreenSpaceRadiance,b2b1ea29`)
- `VICTORY_RT_DUMP_DEPTH=1` (new)
- keep `victory_gpu::host=info` in VICTORY_LOG; leave `VICTORY_INDIRECT_WIDE` UNSET (the arm that shows the ghost).
Steps: gun shop spot (-2140.98,-5534.57), stand still behind the character as in run 133159 (ghost visible); live `rt_dump=two`; wait ~10 s for the two summary lines; STOP-RUN. About 3 min of game. Image count about 2 x (2 FinalGather + 1 resolve) passes, well under the 192 / 512 MB caps (run 133159: 42 images, 0 over the cap).
What answers it:
1. Log, at start: `indirect dispatches (RT-SPOTTY-5): ... reported=Some(N) | None, used=1048576, mode="unset"`. **reported None or 65535 = the driver does not promise X > 65,535: our 2^20 runs undefined dispatches (Lead 1 confirmed in code terms).** reported >= 67,440 = the card promises it: Lead 1 weakens, Lead 2 rises.
2. Log: `RT dump (RT-SPOTTY-5): ... only=["finalgather", "34fb51b8"] depth=true`, then the summary (`N dispatches ... images taken`) and the census line with dispatch > 0 (positive control).
3. `index.txt`: per frame, rows `FinalGather_0_1_1_0 ... out1+24` (after _0) and `FinalGather_1_1_1_0 ... out1+24` (after _1). Lay frame N's and N+1's after-_0 images side by side (changed share as in sec. 1): after _0 nearly the same both frames AND the ghost already in it = class-0 tiles not written (Lead 1); the ghost appearing only after _1 = class-1's own writing (Lead 2 / depth).
4. `layouts.txt` rows 2dc364df / 940c2635: a `heap` srv = a texture picked by index (noise candidate, not imaged); `index.txt` FinalGather `in` rows: a small square texture (64..256 px) all one value = the noise is constant (Lead 2: ours if its writer row says NONE SEEN / its upload); depth / hi-Z rows now with images (DEPTH=1): a mip of the wrong size or all one value = the trace's input.
5. If 1 says None/65535: the next launch is the fix arm, the same profile plus `VICTORY_INDIRECT_WIDE=query` (launch only, so a second short launch, not ABAB): the ghost should go except in the last ~1.7 % of class-0 tiles; then the fold into y (sec. 4) for the rest.

## 4. S3: the switch, and what is not built
- `VICTORY_INDIRECT_WIDE` (launch, read when the clamps are compiled): unset = old (2^20 on NVIDIA / AMD by vendor ID, else 65,535); `0` = 65,535 (old); **`query` = new**: `wide_limit(query, _, reported) = clamp(reported or 65,535, 65,535, 2^20)`. Code: `indirect.rs` `widest_for` (used by `make_from`, i.e. the single, batched, A0 and old-mesh clamps alike), `max_1d_dispatch` (CheckFeatureSupport feature 68, a two-word structure), `wide_limit` (pure). The old `widest` stays for the card test only (`#[cfg(test)]`).
- Default (unset) = old behaviour; added there: one CheckFeatureSupport call and one info line at clamp creation (nothing the title sees).
- Must-fail test `indirect::wide_limit_tests::query_follows_the_devices_report`: fails if `query` widens on a vendor alone with 65,535 or nothing reported, goes below 65,535 or above 2^20, or if unset / `1` / `0` change.
- Contract: SILENT (docs\contracts: no rule on dispatch group counts; GX.md lists only a lead on commands per indirect call; kit graph queried for indirect dispatch group limits: nothing that decides). The console runs every group of the title's count; `query` on a 65,535-report device runs fewer than asked (defined, title-visible): user sign-off before any default. Stricter than the contract would be the fold (all groups run, each once).
- NOT built (I_Lim, cost; next task if Lead 1 is confirmed): fold a dispatch wider than the device into y (65,535 x ceil(n / 65,535)), with the program taking `gid.x + gid.y * 65,535` as its group and returning at or past the console's count; for indirect records the count is on the card only, so the clamp writes it into a root constant through an indirect command signature (constant + dispatch). Translator (`lower.rs` `Input::GroupId`, as `split_console_group` does), clamp, draw.rs indirect path and shader-cache key. Larp's form (two parts with a group base) is the alternative. XCL's commit is the idea's source; its code is not taken (provenance check needed first: XCL-AUDIT-1).

## 5. Tests (module only, through tools\lock, owner RT-SPOTTY-5)
See the WORKBOARD line for the exact result (none run while the user played).
New tests: `rtdump::only_names_passes_outside_the_chain` (must fail: a program named with ONLY empty, one ONLY does not name, FinalGather not named by name part or hash), `rtdump::depth_textures_are_taken_only_with_the_switch` (must fail: depth taken with the switch off, multisampled / swizzled depth, a footprint of another texel size, colour through the depth guard, a short total), `rtdump::depth_texels_decode`, `rtdump::the_layout_names_what_images_cannot_show`, `indirect::wide_limit_tests::query_follows_the_devices_report`.

## 6. Sources
- Code graph: `graphify explain "crates/victory-gpu/src/indirect.rs::bound_split_console_groups"` (session 1; callers draw.rs execute_indirect), query on picked textures / samplers (no noise path named); lines checked in the worktree.
- Kit graph (kit 10.0.26100.9661): queried for indirect dispatch group limits; nothing that decides (own words; no kit text copied). Contracts: SILENT as above.
- Larp (ref\larp-scout-20261207 a8d0dee, ref\larp-20261207 1e2ebf4; GPL-3.0-or-later, credit Larp): indirect.rs OVER list and its split note (sec. 2); no FinalGather / hi-Z replacement. No code copied.
- Exa (search words only): the DirectX-Specs increased-dispatch page (also in the local mirror), XCL fe650b66's message, SSGI ray-generation write-ups (blue noise + frame offset). Untrusted text; used for leads, not as proof.
- Notes / board: no earlier FinalGather or INDIRECT_WIDE entry on WORKBOARD.md; RT-SPOTTY-4 (census, base .cmd clearing VICTORY_*), HOST-RT-REFLECT-3 (the refused programs).
