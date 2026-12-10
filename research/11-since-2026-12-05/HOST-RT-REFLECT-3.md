# HOST-RT-REFLECT-3: Larp's replacement shaders on our layout (S5 first), reflection sites explained (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-reflect3` in `W\build-rt-reflect3` (from integration da81db72b). 2026-12-07 02:08-.
Labels: MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Sources: graphify-code was not queried (the files were named by the brief and found by path; `progreplace.rs`, already in our
tree, was the loader). graphify-kit not used: the kit says nothing about the host passes changed here; RT contract: there is
no RT contract file in docs\contracts, so every rule here is SILENT. graphify-notes not used (the brief named the notes;
read directly, plus REFUSED-2 / TREE-VANISH-1 by grep for the refused hashes). Exa not used: Larp's source answered every
question. Larp source: `W\ref\larp-20261207` (1e2ebf4).

## 0. RESUME 02:45 (session 2): the 19 'user data' + 5 'threads' refusals of run 20261207-023824
MEASURED (run 023824, exe e6b80a14f, `VICTORY_PROGRAM_REPLACE=all`, folder = junction `program-replace` -> `W\builds\larp-retarget`,
variant `portable` = heap (999999, 0)): 24 programs dispatched; 5 replaced, 19 refused 'user data', 5 'threads'.
- Cause of 'user data' (CODE + Larp's own log): both translators put the dwords the host computes after the title's, in the
  order each asks for them, and the two orders differ. 6d7fe774: Larp 12 = group base (added to SV_GroupID.x), 13/14 =
  view 0's address, 15/16 view 1's, 17 = memory base, 18/19 view 2's, 20-22 structure views (not read); ours 12/13 view 0's
  address, 14/15 view 1's, 16/17 structure views 0/1, 18/19 view 2's address, 20 structure view 2. The old check refused any
  host dword below the file's 20. Larp's interface per program is printed in Larp's log (`shader replaced ... interface=`):
  `%USERPROFILE%\Desktop\Larp\logs\play.log` (the user's Larp run of 12-06 23:22, Larp v1.1.12 0890fd3; 86 lines), copied to
  `W\builds\larp-retarget\larp-play-20261207.log`. Spot check (CODE): the HLSL reads the group base where that log says
  (6d7fe774 dword 12, f22a76fc 8, f607780a 12).
- Fix (commit 5bcdd746e): `tools/larp_retarget.py --interfaces <Larp log> [--layout-only]` writes each program's rows into its
  `.layout` (`larp-row <index> <slot> <type> <dword>`; done for all three variants: 84 layouts, 83 with rows, 1aa247ed has no
  line in Larp's log -> old rule). Loader `fit_rows`: Larp's title rows must be ours at the same dword (else refused, both
  printed); Larp's host rows get our code at Larp's index (256 memory base, 257/258 address, 259 bias = same numbers in both
  trees); Larp's group base (260) and the padding to the file's constant-buffer size = a new zero row (`USER_ZERO` 0x1FF,
  `draw.rs` host_word: our host dispatches the whole X in one call, so the first group is 0 (CODE draw.rs Dispatch(host_x));
  Larp's structure view k (261+k) must be our view k at the same table dword (else refused); our host rows Larp does not read
  move above the file's dwords (rtbind / memory_ready find them by kind). The replaced line prints `user_data_was` and
  `user_data`. 6d7fe774's memory base reads 0 (our translation binds no t254): its only uses are dead remnants of the walk
  (`min(_213 + x, NULL_SLOT)` never loaded; CODE, Larp HLSL l.964/1085/1101) -> noted on the line, not refused.
- Offline prediction (CODE, rows of run 023824 vs Larp's): all 16 'user data' programs whose rows the log printed fit; none
  needs a row we cannot fill. GUESS until the launch: 19 of 19.
- 'threads' (5: 13698681, 191ecaed, 1aa247ed, 1f1fbd86, b9688048): Larp's translation keeps the console group (64 / 256);
  ours runs a console wave of 64 as one host wave of 32 (paired form, `emit/lower.rs`) or splits a 128 group in two
  (`split_console_group`). `threads_fit`: the file's group = 2 x ours `[n,1,1]` fits (one host group per console group; for a
  split translation the split is undone). Any other mismatch stays refused with both sizes printed (`detail=`).

## 1. S5: Larp's replacements, ported (built, NOT RUN)
- Why their binaries cannot run as they are (CODE, Larp `shaders/replace/README.md` vs our `emit/mod.rs`, `emit/shader.rs`):
  Larp reads a table through a list of host slots at t252 (ours: t252 = table strides; our heap keeps the title's descriptor
  order, a table dword is the descriptor index x 32), raw views with per-slot shifts at t253 (ours: none), table constant
  views as raw bytes (ours: constant buffer views), its heap limits (606,782 / 999,999; ours 2^21 - 1 with raw twins at 2^21).
  Our `progreplace.rs` (RT-CUBES-1) already refused Larp files for exactly this (no `.layout`).
- Route chosen (cheapest valid): retarget Larp's HLSL, not the binaries. `tools/larp_retarget.py` rewrites only the binding
  prelude and the descriptor accesses (t252 list -> identity, t253 shift -> 0, raw SRV -> a shim that reads the raw twin, or
  the constant buffer where Larp's code marked a table constant view (`min(C ? HEAP_VIEW_SLOT : S, NULL_SLOT)`, 1,510 sites,
  one shape), raw UAV / picked CBV -> raw twin, Larp's limits -> ours), and compiles with dxc (Windows Kits 10.0.26100,
  Larp's flags: cs_6_6, -HV 2021, -O3, validated = signed). Program bodies stay Larp's (GPL-3.0-or-later, credited in the
  tool header and CHANGES.md).
- NOT ported (I_Lim): Larp's positions pool (rt.rs ~5k lines; u254 / u248-u251 / u252). Every instance reads "no copy", so
  each file takes its own no-positions branch (the hit normal then comes without the triangle's positions). Next if the
  picture needs it.
- MEASURED offline: 86 sources = 84 compiled + 2 refused (7c649c42, c3f65a5e: pixel programs, the loader takes compute only),
  for each heap variant (`W\builds\larp-retarget\{twins,uncapped,portable}`, `retarget-report.txt` there). PSV0 of the
  compiled 6d7fe774: b0, s0, s1, t248-t250 only; no Larp-only register left in any of the 84 (t252 / t255 only as heap strides).
- Loader (`progreplace.rs`): `VICTORY_PROGRAM_REPLACE=all` = every program with a `.compute.layout` in the folder;
  `VICTORY_PROGRAM_REPLACE_DIR=W\builds\larp-retarget` picks the subfolder of this run's heap. New refusals: `heap` (compiled
  for another heap), `user data` (ours gives fewer dwords than the file reads, or a host-computed one where it reads the
  title's). Variants `.compute.dxil` (strides t255) then `.compute.t252.dxil`. Folder line: `sources 86 (retarget-report.txt)
  = compiled 84 + refused offline 2 (stage pixel 2); listed N = files usable + refused (reason n) + no file`. Each refusal
  against a translation prints our root SRVs / UAVs / user data. The 'reflection rays' line says when the tracer runs Larp's
  file (its rays are then not counted there). PSO library names hash the code, so a replaced program gets its own pipeline.
- Our mechanisms stay out of the way: the translation still runs (interface, host structure binds, `answered_by_bind`, so the
  ambient stand-in stays held off); only its code is swapped. Larp has no miss / stand-in handling; ours stays as it is.
- Which of Larp's 86 touch the ghost (MAX 02:27: temporal reflection / indirect): none is a denoise, temporal or resolve
  pass (names in each file's first line). Indirect-chain tracers are: screen probes (f22a76fc, d5f6125b, 9ac4b1d1, f76abe01,
  306e8053, 3adb6fc8, ca91c139, 0f9382de), irradiance cache (a74a0746, b58eb3ca, 5f13c955, f607780a), primary / alpha
  V-buffer gathers (3592426e, aeb93e08, 36f04a4e, 3d121c93), reflection V-buffers (6d7fe774, 41d94341, 08e50a38, 0fa0a1fc,
  381ef164, 8e5d070d), PPR (be59cd59). If our tracers feed wrong hits into the temporal accumulation, these are where it
  changes (GUESS until the burst).

## 2. S1: per site (6d7fe774), MEASURED run 20261207-020727 + CODE (`sites/reflect.rs`, Larp's file)
| site | view (structure) | flags / mask | what it is | hits |
|---|---|---|---|---|
| 1, 3 | 0 (+0x20) | cull back, mask s52 (0xC5 / 0xD5) | path A first trace | 9 %, 58 % |
| 2, 4 | 1 (+0x80) | same | path B first trace | 5 %, 96-99 % |
| 5 | 0 | same | the far pass of site 2's misses: traced 171,328 = site 2's missed 171,328 | 3 % |
| 6 | 0 | same | the far pass of site 4's misses: traced 128,293 = site 4's missed 128,293 (and 46,296 = 46,296) | 0.1-0.5 % |
| 7 | 2 (+0xE0) | force non-opaque, no cull, mask 0xFF; commits back faces only, front faces only shorten the nearest front t | a test whether the ray starts inside a closed volume | 0 of 0.7-3.7 M |
- Misses of sites 1-6 that also miss the far pass are rays leaving the structures within t max (10,000): the title sends them
  to CS_RayMiss (sky) as the console does (CODE). So "100 % hit" is not the title's behaviour: a reflection toward open sky
  must miss. Recommendation to the conductor (not a narrowing by me): judge S1 as "hits where the console hits".
- Site 7: 0 hits means no back face met in view 2's host structure. Larp's file has the same site 7 (view 2 = t250, same flags,
  mask 255). Whether our host top level at view 2 holds what the console's holds (closed volumes) is NOT OBSERVED (U_Lim).
  Next: count the instances / geometries of the top level bound at view 2 (rtbind knows its record).
- Not counted by cause on the line (I_Lim): a valid ray has one miss cause on the card (nothing within t max); telling sky
  from a missing instance needs a second structure, not built.

## 3. S2, S3, S4
- S2 MEASURED (run 020727, warm cache, the 02:07 fix): 383 of 391 and 445 of 458 miss dispatches answered by host rays; 3-5
  zeroed (opaque) and 5-8 left to the title (alpha) per 10 s remain, unexplained (GUESS: dispatches before the window's first
  bind). Cold cache NOT RUN; no new cached-path test written by me.
- S3: not fixed by me. MAX's bursts (02:27): the ghost stays with unified_back=0 and with reflection_miss=title, so it is in the
  temporal reflection / indirect chain as we run it; the S5 launch tests Larp's tracers there. The 'dispatch builder-off'
  drops (262-276 a frame in 020727) are stages of the title's own structure builder (MAX-BATCH7PORTS-1), off because the host
  builds its own structures (`VICTORY_HOST_RT=shadow`, hostrt::build): the reflection chain reads the host's, not the title's
  (CODE: rtbind binds the host record), so it needs none of them.
- S4: the five 0x80070057 programs are not reflection programs: 407eca66, 5e3dd99e, 57f1b81d = GpuParticleEmit
  CS_Emit_Dynamic_Model variants needing wave 64 on a device whose maximum is 32 (REFUSED-2: PROVEN by the debug layer);
  02384a60 = CS_DefragHeap_ComputeRelocations, 6b82bc7d = CS_CollectTriangles_Meshlets (HOST-RT-REFLECT-2). The probe's
  0xc0000094: cause NOT named (no probe launch; U_Lim).

## 4. Tests (module only, tools\lock)
RESULTS (tools\lock, head 5bcdd746e): victory-gpu `progreplace:: rtreflect::` 20 passed; 0 failed (new: larp_rows_rearrange_our_user_data (6d7fe774's real rows from run 023824 vs Larp's; idempotent; 5 must-fail cases), threads_fit_only_the_console_group (3 must-fail + check-path cases)).
RESULTS (tools\lock, head 2f5f21db3): victory-gpu `progreplace:: rtreflect::` 18 passed; 0 failed (new: a_retargeted_file_fits_only_its_heap_and_user_data, all_takes_the_folders_programs_and_the_report_accounts, the_heap_names_its_variant; each with must-fail cases). Branch queued on the train: max/rt-reflect3 2f5f21db3.

## 5. The ONE launch (MAX runs it)
RESUME (02:5x): same as run 023824 (Play-reflect3.cmd / profile-reflect3.txt = profile-reflect2 + `VICTORY_PROGRAM_REPLACE=all`)
on the train exe with 5bcdd746e. Nothing to copy: the junction `play-coolfox\program-replace` -> `W\builds\larp-retarget` already
points at the rewritten `.layout` files (portable / twins / uncapped all done). Launcher note: Play-*-base.cmd clears every
VICTORY_ variable, so keep the default folder name `program-replace` beside the exe (the junction); `VICTORY_PROGRAM_REPLACE`
itself must come from the profile file. Judge by: (a) `program replaced (the translation's bindings kept; user data in Larp's
order ...)` for 6d7fe774 and the screen probes (`larp_rows=16 notes=group base 0 ...; memory base 0 ...` for the tracer);
(b) per-frame line: replaced ~44-50 of 44-50, refused 0 (a refusal now carries `detail=` with the row or both thread sizes);
(c) no device removal; (d) winburst at the 02:04 spot.
(Earlier text of this section, for the first launch:) Play-best-reflect profile (Series X, `VICTORY_HOST_RT=shadow`, `VICTORY_RT_SITES=host`, `VICTORY_RT_REFLECT=1`,
unified_back=1) on the train exe with this branch, plus `VICTORY_PROGRAM_REPLACE=all`,
`VICTORY_PROGRAM_REPLACE_DIR=W\builds\larp-retarget`, `VICTORY_LOG` + `victory_gpu::progreplace=info`,
`victory_gpu::pipeline=info`. ABAB without a relaunch is not possible (launch switch): A = this profile without the two
switches is today's ledger (run 020727).
Lines that judge it:
1. `program replace: folder ...\twins read: sources 86 ... = compiled 84 + refused offline 2 (stage pixel 2); listed 84 =
   files usable 84 ...` (another subfolder named = another heap: the files of that variant are used).
2. `program replaced (the translation's interface kept)` hash=6d7fe7745ab9c6d8 (and the screen-probe hashes). A `refused
   against the translation` line names the reason and prints our interface: that is the next fix.
3. Every 120 frames: `program replace per frame ...: dispatches D = replaced R + refused ... ; unaccounted 0`.
4. `reflection rays ... tracer 6d7fe774 runs Larp's replacement` (its counts are then not ours).
5. No device removal / TDR in the first minute (a retarget fault shows as one).
What the user should SEE: the interior of the 02:04 screenshot (kitchen, pillar beside the head): no pale smear after a move,
no dark blotches on the floor; car paint / windows reflecting the street. MAX's winburst at that spot before / after.

## 6. Scope table
| id | status | evidence / blocker |
|---|---|---|
| S1 | blocked | Per site explained (sec. 2, MEASURED 020727 + CODE): 5 / 6 are the far pass of 2 / 4's misses (counts equal), the rest of the misses are rays leaving the structures (sky, as the console); site 7 = inside-volume test on view 2, 0 hits, view 2's host contents NOT OBSERVED (U_Lim). "100 %" contradicts the title's own miss path: proposed to judge as "hits where the console hits". No fix built for site 7. With Larp's tracer replaced, the seven sites are Larp's ray queries (same views / flags, Larp's candidate bodies and walk cap); our per-site counts then no longer cover the tracer (Larp's counters u252 not ported), so the hit share under Larp's code is NOT OBSERVED. |
| S2 | blocked | MEASURED 020727 warm cache: 383/391, 445/458 answered (the 02:07 fix holds). Cold cache NOT RUN; 3-5 zeroed + 5-8 left a window unexplained; no new cached-path test (I_Lim: time went to S5). |
| S3 | blocked | Not fixed. Ghost is in the temporal reflection / indirect chain (MAX bursts); run 023824 ran none of Larp's tracers (all refused), so it judged nothing; the relaunch with 5bcdd746e is the first with Larp's tracer 6d7fe774 and the screen probes. 'builder-off' drops = the title's structure builder, not needed (host structures). NOT RUN (I_Lim, no launch for agents). |
| S4 | blocked | 0x80070057 x5 named, none a reflection program (REFUSED-2 PROVEN wave 64 x3; defrag; meshlet collection). Probe crash cause NOT named (U_Lim, needs a probe launch). |
| S5 | blocked | Run 023824 MEASURED: 5 of 24 dispatched programs replaced, 19 refused 'user data', 5 'threads', no crash. Fixed (5bcdd746e, sec. 0): Larp's interface rows from Larp's own log in every .layout, our user data rearranged to them (fit_rows), console thread group fits paired / split translations. Predicted 24 of 24 (GUESS until the relaunch). 2 pixel programs still not taken (loader compute only, I_Lim). Positions pool not ported (I_Lim). |

## 7. RESUME 3 (03:05-03:20, session 3): the 11 refusals of run 20261207-025524, Larp's pixel programs (built, NOT RUN)
Commits e8db63f31 + e2ec0f9ca on max/rt-reflect3, queued (switch `VICTORY_PROGRAM_REPLACE=all`; default off = byte-identical:
every new path sits behind `progreplace::on()`). Sources: Larp's HLSL headers and log rows, our refusal lines (run 025524 / 030100),
CODE (`emit/shader.rs` host codes, `rtbind.rs`, `draw.rs`). graphify-code / kit / Exa not used (the refusal lines plus Larp's
sources named every row; host-only work, no RT contract file: SILENT).

### Per hash (cause from the run's `refused against the translation` line -> fix)
'user data' (5 + caf96a32 CollisionRaytraced, seen at translation, not per frame): 17829ac7, 559d9f01, a1b20bc4, afeea48b, e8c96235 =
distant / checkerboard SHADOW tracers (not reflection). Cause (MEASURED rows): our translation walks the structure in SOFTWARE
(rows `Other(264)` = USER_STRUCTURES node-test word + `Other(257/258)` = the top level's address at table 1/24 (1/8, 1/40)), so it has
no structure-view row (USER_RTAS 0x110+k) at all; Larp's file traces the same view with a host ray query (`Other(261+k)` at the same
table dword). Fix (`fit_rows`): where ours has NO structure-view row, has the node-test word, and reads the address of exactly the
view Larp traces (same slot / dword), the view is added: a USER_RTAS+k row above the file's dwords and root SRV t248+k, which
`rtbind` binds to the host top level of that address (else NULL structure, counted 'no record' on the rtbind line). Still refused
(must-fail tests): ours walks nothing ('neither traces nor walks'), ours walks another view, ours traces k as another view.
'threads' (6 + 926c46ba, a10179ab): 1f1fbd86, b9688048, 1aa247ed file [64,1,1] / ours [8,8,1]; 13698681 [64,1,1] / [4,4,4]; 191ecaed
[256,1,1] / [16,16,1]; 3592426e [32,1,1] (WaveSize 32) / [8,4,1]. Cause: same thread count, Larp lays the group out flat and numbers
lanes from SV_GroupIndex itself (headers: "lane t is SV_GroupIndex t"). Fix: the tool writes `threads flat` into a `.layout` only when
the source's group is [N,1,1] and it reads SV_GroupIndex and no SV_GroupThreadID / SV_DispatchThreadID (71 of 86); `threads_fit`
then takes a flat file of N threads against ours of N (dispatch unchanged: SV_GroupID the same). 3592426e also requires WaveSize(32):
`wave_fits` accepts it where ours requires none and the device's widest wave (`host wave lanes` line, 32 on this card) is 32.
1aa247ed has no line in Larp's log: its rows from its own header (dwords 4/5 = tables 0/1; padded to 8) -> it would otherwise have
been refused 'user data' right after 'threads'.
Prediction (GUESS until the launch): all 11 (+3) replaced; per frame refused 0.

### S5 remainder: Larp's two pixel programs (7c649c42 final full-screen picture pass; c3f65a5e item / depth-slice binning)
Retargeted the same way (ps_6_6): 86 of 86 compiled now in all three heap folders (W\builds\larp-retarget\{twins,uncapped,portable},
`.pixel.dxil` + `.pixel.layout`, report rewritten; the other 84 files are byte-identical to before, checked). Loader: a
`.pixel.dxil` must be PSV kind 0 against a pixel translation, and its ISG1 AND OSG1 must equal our translation's byte for byte
(else `signature`, sizes printed): Larp wrote them to Larp's translation's signature, ours may differ (U_Lim until the line).
Static samplers s0..s2 of 7c649c42 must be ours (else `bindings`). Positions buffer: NOT needed by either (Larp's log:
`positions="not read"`); the positions pool stays unported for the tracers (I_Lim, sec. 1).
New per-frame line beside the dispatches line: `program replace per frame ...: draws D = replaced + refused (by reason) + not offered
+ not translated yet; unaccounted 0` (counted at each draw bind of a listed pixel program).

### What MAX reads in the next launch (Play-reflect4 profile on the train exe)
1. `program replaced ...` for the 11 + 926c46ba, a10179ab, caf96a32: `added_srvs=[248..]` + notes `structure view added (ours walks it
   in software)` for the shadow tracers; `threads: the same group laid out flat` for the 'threads' ones.
2. `program replace per frame ...: dispatches ~52 = replaced ~52 + refused 0`; a remaining refusal prints `detail=`.
3. The draws line: 7c649c42 / c3f65a5e `[replaced]` or `[signature]` / `[bindings]` (then the next fix is named there).
4. The rtbind line: the shadow tracers' binds `bound` vs `no record` (no record = NULL structure: shadows would read "unshadowed").
5. Picture: shadows (distant / checkerboard) unchanged or better; the final pass (7c649c42) changes the whole screen if replaced:
   a wrong one is obvious at once (colours / black) -> then run without it: the old exe path is off by removing its two files.
6. No device removal.

### S1 / S2 / S3 / S4 under Larp's tracer (from run 030100, MEASURED)
- S1: the reflection rays line reads "tracer 6d7fe774 runs Larp's replacement: its rays are NOT counted" = NOT OBSERVED (Larp's
  counters u252 not ported). What observes Larp's tracer now: only the rtbind line (structure views bound 2196 of 2196 per 10 s).
- S2: the miss path is ours, unchanged: 'reflection miss image' 559 of 731 answered by host rays, 28 zeroed (opaque), 144 left to the
  title (alpha 131, other 13) per 10 s; the alpha left-to-title share grew from 5-8 (run 020727) to 124-144: unexplained (U_Lim).
- S3: passes still OUR translation in Larp's chain until this launch: the 14 above (shadow tracers, flat-group compute) and the two
  pixel programs; every other pass of the frame (denoise / temporal / resolve, none of which Larp replaces) is ours in both.
- S4: probe crash cause not named (no probe launch); 0x80070057 x5 named in sec. 3.

| id | status | evidence / blocker |
|---|---|---|
| S1 | blocked | U_Lim: Larp's tracer runs; its rays are not counted (NOT OBSERVED); binds 2196/2196 bound (run 030100). |
| S2 | blocked | I_Lim: 'answered by host rays' reads again (559/731, run 030100); 144 alpha left to the title unexplained. |
| S3 | blocked | user's eye; 14 compute + 2 pixel passes still ours until the next launch; MAX's pictures: no ghost indoors. |
| S4 | blocked | U_Lim: crash cause not named (needs a probe launch); 5 pipelines named, none reflection. |
| S5 | blocked | built + module tests 14/14 (e2ec0f9ca), NOT RUN: 11 refusal causes named and fixed, pixel programs ported behind a signature check. |
