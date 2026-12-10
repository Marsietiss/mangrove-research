# RT-CARGLASS-2: striped / wrong RT reflections on vehicles (chrome, glass, paint) (Opus 5.5; no game run, nothing pushed)

## SESSION 3 (21:57-, brief "the counted tracer hangs the GPU"): HANG CAUSE NARROWED, FILES FIXED AND VERIFIED OFFLINE, NOT RUN
Branch `max/rt-counters` in `W\build-rt-counters`: rebased onto integration **f003819b8** at 22:2x: **eedda6790** (D26: 3ff5199ea minus
f3218d32b = the GUESS 2 record check; its conflict with SHADOW-GHOST-1 in `rtbind.rs bind` resolved by keeping both independent
`if` blocks) + **3d5032181** (this fix; tool and rtcount.rs identical to 22aaad2be). QUEUED on the train as 3d5032181 (the
21:23 3ff5199ea and 22:16 22aaad2be entries are superseded). Switch unchanged: `VICTORY_RT_COUNT=1` (launch,
default 0 = off: no counted file read, buffer 48 dwords, lines as before). Labels: MEASURED / CODE / SPEC / GUESS.

### Scope table (session 3)
| id | status | evidence / what is left |
|---|---|---|
| S1 | open: fix built and verified OFFLINE; the in-game proof is MAX's launch (sec. E) | Cause (sec. B): the counted file is the only variable (MEASURED); its DXIL performs operations the plain file never does and the DXR spec makes undefined: 30 committed-hit reads on no-hit paths (MEASURED, `--count-verify`), probes at mask 0xFF outside the title's 0xC5/0xD5, unbounded probe loops with procedurals allowed, NaN-capable probe rays (CODE). Which one hangs the NVIDIA driver is GUESS (U_Lim: no GPU run allowed to me, the user's game was up). All four removed; new files pass the verifier, the 21:18 files fail it (must-fail), plain files byte-identical. |
| S2 | done (session 2) | unchanged |
| S3 | blocked (I_Lim) | needs the counters' verdict, i.e. S1's launch with probed > 0. Unblock: MAX's arm sec. E logs 'the COUNTED file runs' and a 'reflection origins' verdict other than NO OBSERVATION. |

### A. MEASURED: the hang follows the counted file
- Switch lists of runs 213009 (plain file, 10 min, no hang), 214434 (counted, hung) and 214601 (plain again, ran) are
  identical except `VICTORY_RUN_DIR` and one `VICTORY_RT_DUMP_ONLY` hash that 214601 also had (diff of line 9 of each victory.log).
- Both counted runs: `the COUNTED file runs` logged at load (the loader's PSV check passed); every 10-s ray/origin line before
  the hang says NO OBSERVATION (the tracer had not run yet: the world was loading); the hang comes ~12 s after the last line.
- DRED: the one list in flight stops at an **ExecuteIndirect** (breadcrumb op 5) in the middle of a ~290-command list in BOTH
  runs: 214031 "victory host list 635" command 139 of 286; 214434 "victory host list 23" command 142 of 293. The title
  dispatches the reflection programs indirectly (draw.rs `Recorded::Indirect`, RT-EPOCH-FIX-1). Markers were off, so the
  program at that command is not named (U_Lim; `VICTORY_D3D12_DEBUG=1` / markers would name it).

### B. The cause, narrowed (what the counted file does that the plain one never does)
Ruled out (each with its evidence):
- Binding (CODE): the counted file declares exactly one more resource, `u247 space1` raw UAV (dxc -dumpbin resource table;
  plain: cb0, s0, s1, t248-t250). The loader refuses a file whose PSV0 binding the translation lacks (`progreplace.rs`
  `why_against` / `declared`, kind 7 -> `root_uavs`); draw.rs binds `rtreflect::bind_counts` at that slot on the direct AND
  the indirect path (`bind(list, p, true)` before ExecuteIndirect, draw.rs ~7020); `RT_SITES=host` (not compare), so the
  2560-dword reflection counts buffer is bound, made with the switch at its creation (`rtreflect::counts`, `rtcount::buffer_dwords`).
- Out-of-range writes (CODE + DXIL): highest constant atomic offset 824 B (dword 206), ring counter 5136 B, ring records end
  at 9248 B, buffer 10240 B.
- Atomic volume (MEASURED, run 20261207-022449): our own translation of 6d7fe774 adds one atomic per LANE per ray into the
  same L0 write-back buffer (`emit/rayquery.rs ray_count`), 22.9 M rays / 10 s, with no hang; the counted file aggregates per
  wave (`vic_add`), far fewer.
- Loops (CODE): no counter call sits inside a loop (brace walk of the counted HLSL: the 7 calls at depth 12-16, no enclosing
  for / while); Larp's own candidate loops are capped (its header).
Found (only in the counted file):
1. SPEC + MEASURED: **committed-hit fields read with nothing committed.** DXR spec (Raytracing.md, RayQuery intrinsics,
   committed-status table): CommittedInstanceIndex / InstanceID / ContributionToHitGroupIndex / GeometryIndex /
   PrimitiveIndex / ObjectToWorld are not available with COMMITTED_NOTHING ("calling unsupported methods is invalid and
   produces undefined results"). `vic_site(...)` took them as call ARGUMENTS, so they ran on every lane. DXIL reachability
   (blocks reachable from entry with every `CommittedStatus == 1` hit edge cut): plain **0** such reads; counted **30**
   (sites 1-6 x 5 fields; the probe's own reads were guarded). Misses are the majority of rays (022449: 15.9 M of 22.9 M).
2. CODE: probes traced instance mask **0xFF**; the title's sites use `_742` = 0xC5 / 0xD5 (HLSL 592, Larp's header). The probes
   walked instance classes (mask bits 0x02 / 0x08 / 0x20, and 0x10 on path A) that the title's reflection rays never walk.
3. CODE: probe loop `while (q.Proceed()) {}` unbounded, procedural primitives not skipped (inline RT returns AABB candidates
   even when forced opaque).
4. SPEC + CODE: probe direction `Direction / length(Direction)` is NaN when a component is infinite, and its control origin
   moves by it; "no part of ray origin, direction, T range can be NaN" (Raytracing.md 'Ray extents': undefined behaviour).
Ranking (GUESS; U_Lim, no GPU evidence names the instruction): 1 > 2 > 4 > 3. An NVIDIA MMU fault on a stale instance
pointer (1) or a walk through an instance the title masks out (2) are both reported as DEVICE_HUNG on this card; Exa found no
driver report naming either (searched: committed getters with COMMITTED_NOTHING, NaN rays and TDR).

### C. The fix (tools/larp_retarget.py, commit 3d5032181)
- Call site: `{ uint vic_st = rq.CommittedStatus(); if (vic_st == COMMITTED_TRIANGLE_HIT) vic_site(..., true, <committed
  fields>); else vic_site(..., false, 0xFFFFFFFF, 0, 0, 0, 0, 0.0); }` with the query's own mask passed through.
- Probe: `RayQuery<RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES>`, the site's mask, at most 64 passes then
  `Abort()`, committed fields only inside `if (found)`.
- Only finite rays are probed (origin, direction, length, unit direction, control origin all finite, length > 0); the rest
  are counted in cell 10 'not probed, ray not finite' (was spare) and ring flag 0x1000: no silent drop. rtcount.rs reads it:
  `probed = found + lost` still holds; a region with only such rays says `NO OBSERVATION (N rays ..., none probed ...)`.
- `--count-no-probe`: same counters without any probe query (ray counts, hit samples, GUESS 2 record check; the origin line
  then reads NO OBSERVATION by construction). Staged apart as the fallback arm.
- Semantic change, labelled: origins whose instance the site's mask excludes now read 'origin lost' (before: found by the
  0xFF probe). A self-hit can only be on an instance the ray's mask includes, so the self-hit question is unchanged.

### D. Offline proof
- `python -I build-rt-counters\tools\larp_retarget.py --count-verify <files>` (dxc -dumpbin + the reachability above, probe
  flags, probe masks, query count): new `builds\larp-retarget-count\{portable,twins,uncapped}\...count.dxil` **ok** (31
  queries = 7 Larp + 24 probes, 0 committed reads on no-hit paths); `builds\larp-retarget-count-noprobe\<v>\` **ok** (7
  queries); MUST-FAIL: the 21:18 files (kept as `builds\larp-retarget-count-hung-20261207\<v>.*.hung`, never install) **FAIL**
  (30 reads, 12 extra queries not probes); plain `builds\larp-retarget\<v>\6d7fe7745ab9c6d8.compute.dxil` **ok**.
- Plain files unchanged (sha256 prefixes before and after: portable c40ab7f7, twins d817acea, uncapped f696c6bc); `--count`
  writes only `.count.dxil` into its out folder; nothing written into `builds\larp-retarget` (0 count files there).
- Bindings of the new files: cb0, s0, s1, t248-t250 space1, u247 space1 raw (the set the loader accepted at 214031 / 214434).
- `--count-test`: PASS (sites [1,2,5,3,4,6,7]; each call after its committed block; probes take each query's own mask
  {_742, 255u for site 7, which is not probed}; 0 committed reads on the no-hit branch; probe flags / cap / finite guard; 3
  must-fail cases refused).
- Rust module tests through tools\lock: `cargo test -p victory-gpu --lib -- rtcount progreplace rtreflect` on 22aaad2be:
  **58 passed; 0 failed** (exit 0, 22:1x); after the rebase `-- rtcount progreplace rtreflect rtbind` on 3d5032181: **62
  passed; 0 failed** (exit 0, 22:2x). New: `rays_not_finite_are_counted_apart` (its must-fail case: the same counts read as
  'lost' give 'GUESS 1 (host geometry)'), and the ring case with flag 0x1000.
- New sha256 prefixes: counted portable 2c93df1f, twins 9ca034d2, uncapped e5240f90; no-probe portable d2c8c91a, twins
  0ee86c37, uncapped faa56ed8.

### E. Arm for MAX (one launch; the user's game must be closed first; NO CAPTURE, no ms claim)
1. Exe: integration with max/rt-counters 3d5032181 merged (the train; it also carries eedda6790, the GUESS 2 record check).
   The fixed files also run on today's exe c9350aab6, but there cell 10 is still 'spare': any non-finite ray turns the
   origin verdict into 'OBSERVER BROKEN (the spare cells ...)' (the rays line is unaffected). Copy the FIXED files:
   `copy W\builds\larp-retarget-count\<v>\6d7fe7745ab9c6d8.compute.count.dxil W\builds\larp-retarget\<v>\` for portable,
   twins, uncapped (2c93df1f / 9ca034d2 / e5240f90). Never the `.hung` ones.
2. Launch canonical v2 + `VICTORY_RT_COUNT=1` at the 24/7 (-2017,-5344,5.98), van in view 20 s. Expect within 30 s of being
   in the world: 'program replace: the COUNTED file runs', 'reflection rays ... traced T > 0 ... WITH counters', 'reflection
   origins ... probed P > 0' with a verdict. Stop at once on the answer (STOP-RUN).
3. If it hangs again (DEVICE_HUNG within a minute of the world): remove the three copies, copy
   `W\builds\larp-retarget-count-noprobe\<v>\6d7fe7745ab9c6d8.compute.count.dxil` instead (d2c8c91a / 0ee86c37 / faa56ed8)
   and relaunch once. Runs -> the probe traversal itself (mask / geometry) is what hangs (I_Lim, probes then go to our
   translation); hangs too -> the counters' writes from Larp's file (U_Lim; next: markers on, `VICTORY_D3D12_DEBUG=1`).
   Either way remove the copies after the run (an exe without the switch never reads them).
4. Picture rule: the 30-frame sheet of the van front and car glass from the launch's recording before any picture claim.

### F. Not done / hand-back records
- The in-game proof (no hang, probed > 0) is MAX's launch (sec. E): agents never launch, and the user's game was up.
- Harness record 'the queued commit is the worktree head [head 1ab68d7e7]' reads W\build-rt-carglass (session 1's worktree,
  no commit; its head is the old integration). This session's branch is in W\build-rt-counters, whose head 3d5032181 IS the
  queued commit. I did not queue an empty branch just to satisfy the record.
- Sources: graphify-code (counts buffer, bind_counts, progreplace binding check); graphify-notes not queried again (this
  note holds the history); Exa (committed getters with COMMITTED_NOTHING, NaN rays, TDR: only the spec text, no driver
  report); public DXR spec mirror ref\api-docs (Raytracing.md); kit not needed (host-side diagnostic, per the brief).

## SESSION 2 (21:07-, brief "S1 wrong-content half: real ray counters"): COUNTERS BUILT, NOT RUN
Worktree `W\build-rt-counters`, branch `max/rt-counters` (from integration 34e465920), commit **3ff5199ea**, queued on the merge train
(owner RT-CARGLASS-2; the train's earlier entry f3218d32b is the same branch before the GUESS 2 check was added: superseded).
Switch: `VICTORY_RT_COUNT` (launch; `1` on, default `0` = off: the variants the loader tries, the counts buffer and every
line are as before, test `counted_files_only_with_the_switch`). Optional `VICTORY_RT_COUNT_AT=x,y,z,r` (default: the
`VICTORY_START_SPOT` x,y,z with r 8). Labels: MEASURED / CODE / KIT / EXA / GUESS.

### Scope table (session 2)
| id | status | evidence / what is left |
|---|---|---|
| S1 | done (built; tool test PASS, offline dxc compile; Rust module tests: sec. C; in-game NOT RUN) | CODE: 6d7fe774 is Larp's in profile-rtfix3 (in its 76-program list; not one of our fixed programs, so SHADER-FIX-GUARD-1 does not keep it ours). `tools/larp_retarget.py --count` writes `6d7fe7745ab9c6d8.compute.count.dxil` (dxc cs_6_6, validated; PSV0: u247 space1 + t248-t250): after each of the 7 sites' queries real per-lane counters into OUR reflection counts buffer (the one draw.rs binds at root UAV u247 for the tracer's translation): rays traced / hit / missed per site in our layout (the 'reflection rays' line now counts Larp's file), and for sites 1-6 an origin probe + control probe + self-hit cells + rings of hit records (sec. A). Loader: with the switch the counted file is tried first; the binding check refuses it where the translation does not declare u247 and the plain file runs (visible on the log). Positive control: the control probe (same surface from 0.02 out) must find the origin's instance again; spare cells must stay 0; probed = found + lost, found = self + other + missed = control same + other + miss (unaccounted). |
| S2 | done (both guesses' counts and must-fail cases built; the verdict is MAX's run) | GUESS 1: decided by the run from the counters; must-fail cases in `rtcount::tests` (self-hits 700/800 -> 'GUESS 1 (self-hits)'; 40 % origins lost -> 'GUESS 1 (host geometry)'; other-instance hits -> 'GUESS 1 NOT SUPPORTED'; every vacuous zero named; a broken observer named) and in the tool (`--count-test`: a site removed, two structures swapped, a committed block missing -> each refused). GUESS 2 in CODE: the host keeps every instance index (an instance whose bottom level has no host structure becomes inactive, mask 0, not dropped: `hostrt/build.rs translate_instances`) and every geometry index (a geometry that cannot be planned refuses the WHOLE bottom level, `build.rs` ~2619: none is dropped or reordered); InstanceID and contribution are the title's own bytes (+48 / +52, copied). So a wrong record can only come from the title's own values or from a different bottom level at that index; the samples line prints the hit records (InstanceID, contribution = record base, geometry, t) the resolve gets for spot rays. GUESS 2 COUNT (built after the supervisor's refusal of 'blocked'): with the switch each host top level keeps the title address and count of its instance array (`Structure::instances`, `build.rs`; a clone its source's), `rtbind::bind` keeps the top level each reflection view was last bound to (`rtcount::view_bound`), and the samples line compares every sampled hit's InstanceID and contribution with the title's own description at that index as title memory holds it at the read (`build.rs title_instance_words`): `hits = same + differ + no array + index past the count + unreadable`; >= 25 % differ -> 'GUESS 2 SUPPORTED'. Must-fail test `record_check_counts_mismatches_against_the_title` (a record that is not the title's is counted 'differ'; a no-truth zero is NO OBSERVATION). Limit (labelled, U_Lim): the title's array is read at the line, a frame or more after the sample; a title that rewrites its array every frame in another order reads as 'differ' too, which is the same failure seen from the resolve's side (it reads the current array). |
| S3 | blocked (U_Lim) | No fix: no cause proven yet. The run (sec. B) names it; the fix follows: lost origins -> host bottom level for moving / skinned vehicles (refit from the title's current positions); self-hits -> the probe-style offset (t min / origin push along the normal) behind a switch; neither -> GUESS 2 / 3 from the samples. |

### A. What the counted file adds (CODE; `tools/larp_retarget.py` COUNT_PRELUDE, `crates/victory-gpu/src/rtcount.rs`)
Buffer (dwords), the switch on (2560 long; off 48 as before): 16-47 ray counts (our `sites::RAY_COUNTS_AT`, 4 a site:
traced, hit, missed, spare 0); 60-63 the spot (x, y, z, r squared; written by the host at the buffer's creation);
64-207 origin cells: region 0 every lane, region 1 lanes whose RAY ORIGIN lies within the spot; 6 sites x 12 cells:
probed, origin found, origin lost, self-hit (committed instance index = the origin probe's), other instance, missed,
self-hit nearer than 0.1, control same / other / miss, 2 spare; 256-1283 ring 0 (every 4096th lane), 1284-2311 ring 1
(every 16th spot lane): 64 records of 16 dwords (site + flags, origin instance index, probe t, hit instance index,
InstanceID, contribution, geometry, primitive, t, ray origin xyz, origin instance's transform place xyz).
Origin probe: from the site's ray origin along -direction, t [0, 0.5], RAY_FLAG_FORCE_OPAQUE, mask 0xFF, no culling (the
surface the ray left). Larp's sites trace with t min 0 (`RayDesc rq_ray = { rq_o, 0.0f, ... }`, CODE), so a host
bottom level that is not exactly where the raster drew the surface gives hits at t ~ 0 on the origin's own instance.
Cost: two extra queries per lane per site 1-6: a diagnostics arm, never a perf arm.

### B. The arm for MAX (one launch; NO CAPTURE, no ms claim)
1. Copy the counted files beside the plain ones (adds files; an exe without the switch never reads them, `VARIANTS`):
   `copy W\builds\larp-retarget-count\<v>\6d7fe7745ab9c6d8.compute.count.dxil W\builds\larp-retarget\<v>\` for v in
   portable, twins, uncapped (sha256 prefixes: portable 6891c99c, twins 7db3b9d0, uncapped 5c1d31fa; copy all three: the loader picks the run's heap).
   Rebuild them any time: `python -I tools/larp_retarget.py W\ref\larp-20261207\shaders\replace W\builds\larp-retarget --count --only 6d7fe774`
   (writes only the `.count.dxil` files; `--count-test` checks it).
2. Launch: canonical v2 (profile-rtfix3, the 76-program list, host RT, VICTORY_RT_REFLECT=1) + `VICTORY_RT_COUNT=1`, start
   spot (-2017,-5344,5.98) = the 24/7 van (the spot defaults to VICTORY_START_SPOT, r 8). Stand so the van and a car's
   glass fill the view for >= 20 s (two 10-s windows).
3. Read (victory.log, target victory_gpu::host, every 10 s):
   - `program replace: the COUNTED file runs (VICTORY_RT_COUNT=1, RT-CARGLASS-2)` once (else look for `refused against the
     translation` for 6d7fe774: reason `bindings` = the translation does not declare u247; the plain file ran).
   - `reflection rays ... traced T = hit H + missed M; unaccounted ~0 ... tracer 6d7fe774 runs Larp's replacement WITH
     counters`: the first real hit counts of Larp's tracer (before: 'NOT counted').
   - `reflection origins ... EVERY LANE: ... || SPOT (origins within 8.0 of (-2017, -5344, 5.98)): ...; verdict: X`:
     X = `GUESS 1 (host geometry): ORIGINS OFF THE HOST GEOMETRY` (>= 25 % of probed rays start with no host triangle
     within 0.5) or `GUESS 1 (self-hits)` (>= 25 % of hits on the origin's own instance) -> GUESS 1; `GUESS 1 NOT
     SUPPORTED` -> read the samples for GUESS 2. `NO OBSERVATION (no ray origin in this region...)` while EVERY LANE has
     counts = the title's ray origins are not in world coordinates (camera-relative?): the samples line shows the frame
     (ray origins e.g. ...); re-run with VICTORY_RT_COUNT_AT in that frame, or read EVERY LANE.
   - `reflection hit samples ... SPOT: N samples = hit h + missed m; hit records (InstanceID, contribution, geometry) by
     count: ...; origin instances ...; hit records against the title's instance array (now): H hits = same S + differ D
     + no array + index past the count + unreadable; verdict`: what the hit-shading pass shades for the van's rays.
     `GUESS 2 SUPPORTED` (>= 25 % of checked hits differ) decides GUESS 2; `GUESS 2 NOT SUPPORTED` with GUESS 1 NOT
     SUPPORTED leaves GUESS 3 (title weighting) or the stripes' pass (session 1, arm A). 'no array' everywhere = the
     title builds its top levels with the pointer layout (no array to compare: then read the hit records by eye).
   - Positive control: `control ... same` > 0 wherever `origin found` > 0 (else the verdict says OBSERVER NOT PROVEN).
4. Picture (CLAUDE.md rule, before any picture claim): the 30-frame sheet of the van front + car glass from the same
   launch's recording; the counters cost GPU time, so frame time of this launch is not a perf number.

### C. Tests
- `python -I tools/larp_retarget.py W\ref\larp-20261207\shaders\replace x --count-test`: PASS (calls for sites
  [1, 2, 5, 3, 4, 6, 7]; prelude once; each call after its own committed block; 3 must-fail cases refused). Offline dxc
  of all three variants: compiled (21:18).
- Module tests through tools\lock (`cargo test -p victory-gpu --lib -- rtcount progreplace rtreflect`): RESULT: **54 passed; 0 failed** (exit 0, 21:27, on 3ff5199ea);
  queued 21:18, the lock held it for memory.
- `rtcount::tests::layout_is_the_retarget_tools`: the Rust layout equals the tool's COUNT_LAYOUT (must fail: the tool's
  ORIGIN_AT moved to 72 is caught).

### D. Kit / contract / sources
- Kit (GDKX 10.0.26100.9661): what the title sees of its reflection hits is its own V-buffer; nothing here changes a
  title-visible value with the switch off; with it on, the counted file writes only our buffer (u247), the title's outputs
  are the same code. RT contract file: none in docs\contracts: RT-A* SILENT (counted, not licensed).
- Code graph (graphify-code): hostrt instance / record nodes (`translate_instances`, `plan_geometry`, `instance_pass`).
  Notes graph (graphify-notes): VicNoCounts / larp_retarget / 6d7fe774 -> HOST-RT-REFLECT-3, RT-EPOCH-FIX-1.
  Exa: not used: the self-intersection practice it would give (t min / origin offset along the normal) is the S3 fix
  family, which waits on the run; the counters need no outside fact.
- Our translation of 6d7fe774 (when it runs instead of Larp's): it already counts traced / hit / missed per site; origin
  probes and self-hit cells exist only in the counted Larp file (I_Lim: the same probes in `emit/rayquery.rs` are not built).

## SESSION 1 (20:32-20:53): the stripes (kept as written)

Worktree `W\build-rt-carglass`, branch `max/rt-carglass` (from integration 1ab68d7e7): **no commit** (no cause proven, so no
fix to gate; see S3). New offline tool `W\tools\rt_stripes.py` (outside the repo, like the other tools).
Labels: MEASURED / CODE / GUESS. Limits: I_Lim / U_Lim.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | blocked (U_Lim) | STRIPES localised, not yet named (MEASURED, sec. 1): period 8.0 title px, one dark column per period, already in the known-good run 164732; absent from every image the 202813 dump took (G-buffer in, V-buffer out, every CS_RaytracingResolve in/out), so they are made AFTER the resolves, in passes the dump did not take (RayMiss / ResolveScreenSpace / the specular denoiser / CombinedReflections). Observer built: `tools\rt_stripes.py` (self-test 4/4) names the first stage with the pattern from the next dump (arm A, sec. 4). WRONG CONTENT (blue-white wash, no store reflection): NOT decided; the guesses of RT-EPOCH-FIX-1 sec. 3 stay open (sec. 2): the hit counters inside Larp's tracer are still a stub and the dump's tone-mapped V-buffer PNGs cannot give instance id / t. |
| S2 | blocked (U_Lim) | A must-fail test needs a proven cause. Done instead: the tool's own must-fail cases (a striped image must be found, a flat one, a one-row-parity checkerboard and an empty image must not). No Rust test written. |
| S3 | blocked (U_Lim) | No fix built: a switch for an unproven cause would be the workaround the user ruled out. Arm A (one launch, sec. 4) names the pass; the fix follows from it. |

Recommendation to the assigner (not a narrowing by me): split S1 into S1a stripes (decided by arm A) and S1b wrong content
(needs real counters in the retargeted 6d7fe774, a change to `tools\larp_retarget.py`; HOST-RT-REFLECT-3 sec. 1).

## 1. The stripes (MEASURED)
- Period. Column spectrum of the user's shots: user-roof-2033.png (2000 px wide = the 2458-px window x 0.814) peak at
  7.16 px -> 8.80 window px -> **8.0 title px** (title frame 2227 x 1252, the G-buffer's size in the dump); user-chrome.png
  (a 1:1 window crop) 8.83 px -> 8.0 title px. Both shots, both surfaces: the same 8 title pixels = 4 half-res (1114) pixels.
- Shape. Folding the chrome bumper (rows 470-580) at 8.83 px: one phase bin at 0.81, the other eight 0.96-1.05: **one dark
  column per 8**, not a ripple. The lines run straight down the screen over curved roofs and bumpers: fixed in screen space.
- Age. Recording of the known-good run 164732 (exe 48d562e1f, carry 1, t = 55 s): the same van, same blue-white chrome, same
  vertical stripes. So neither `VICTORY_RT_REFLECT_CARRY=epoch` nor 48d562e1f..1ab68d7e7 made them. Every Series X run of
  12-07 had `VICTORY_PROGRAM_REPLACE=all` (env of 141742, 164732, 172935, 175956, 193454), so whether Larp's copies are
  involved is not separated by any recording (U_Lim; the van is not in the 12-06 Series S recording).
- Where they are NOT (dump rt-dump-23522, fold of each screen image at the title period, ratio to the 3-tap row mean):
  6d7fe774 in0+528 / in1+64 / in1+72 (full-res G-buffer, 2227 wide): x mod 8 flat within +-0.2 %; tracer outputs
  out1+144 / +152 / +160 and inputs in1+80 (1114 wide) at period 4: no column of 4 differs; every CS_RaytracingResolve
  in/out: the only pattern is an x mod 2 alternation (seq 38: even rows 1.08 / 1.65, odd rows flat; seq 16 / 128 the same
  kind) = period 4 title px in one row parity, the shape of the title's own checkerboard / quarter tracing, NOT the
  8-px column (both row parities). `tools\rt_stripes.py` on the folder: `FIRST none (184 images looked at, 1 not observed)`.
- Hence: the 8-px column is made after the resolves. The passes after them in the title's chain (reflection.rs header,
  CODE): CS_RayMiss 06bb6e72 -> CS_ResolveScreenSpace (130d3d04 / GBufferSSR 4be59685) -> the specular denoiser
  CS_BilateralBlur dce085c0, CS_UpdateHistory 6fad2980, CS_BilateralBlurAndUpdateHistory 2d16a9b3 -> the full-res combine
  CS_CombinedReflections e57ca014 / HQ b8b848e6 / Fast d101b707. None of them is in Larp's list (headers of the 86, CODE);
  all are our translations. Thread groups (census, our translator): denoiser and combine passes [8,8,1], console wave64,
  'direct' form, exact; RayMiss / ResolveScreenSpace [32,1,1].
- GUESS (ranked, not proven): (1) a full-res pass with 8-wide groups that gets one column of each group wrong, i.e.
  CS_CombinedReflections (the half-res -> full-res combine; 8 title px = one group width); (2) the denoiser at half res
  with a 4-wide footprint; (3) DLSS (runs on everything; unlikely, the stripes are on glossy surfaces only).
  Not the cause (CODE): `native_r_buffer.rs` STRIPES / HALF is a read-back of 8 horizontal ROWS for an R-buffer witness,
  off by default (`VICTORY_NATIVE_TAA_R_BUFFER`); `tile_lists.rs` L727 is a log-line test. Implicit-level samples in compute
  read level 0 in our translator (`emit/lower.rs` ~12592), the same for every lane, so no column pattern from there.

## 2. Wrong content on vehicles (blue-white chrome, dark glass without the store): open
- MEASURED (202813): every tracer / resolve image the dump took is in screen or bin layout as expected; the V-buffer images
  are tone-mapped PNGs (format 34 R32G32 etc.), so instance id and t at the van pixels cannot be read from them (I_Lim of
  the dump's PNG output; a raw `.bin` beside each PNG would give them).
- The guesses of RT-EPOCH-FIX-1 sec. 3 stand: (1) self-hits on the vehicle's own host bottom level (Larp's positions pool not
  ported, so the facing test is skipped, HOST-RT-REFLECT-3 sec. 1); (2) the resolve shades vehicle hits with the wrong
  record; (3) title weighting. The 164732 recording shows the blue-white chrome there too: also old.
- Deciding it needs hit counts per site while Larp's 6d7fe774 runs (its `VicNoCounts` stub). The user forbade cutting the
  hash (20:24), and the 20:48 decision keeps 6d7fe774 a Larp copy (it is not one of our fixed programs), so the route is real
  counters in the retargeted file (I_Lim, not built).

## 3. Kit / contract
What the console guarantees to the title's reflection pass: nothing here touches a title-visible rule; the stripes are in
our translation of title passes, which must equal the console's per texel (conformance: a fixed column pattern the console
does not draw breaks it). No RT contract file in docs\contracts: RT-A* SILENT.

## 4. Arm lines for MAX (one launch; no switch of mine)
Arm A (stripes, decides S1a): canonical v2 profile (profile-rtfix3, the 76-program list) at the 24/7 (-2017,-5344), the van
in view + `VICTORY_RT_DUMP=1` + `VICTORY_RT_DUMP_ONLY=06bb6e72,130d3d04,4be59685,dce085c0,6fad2980,2d16a9b3,e57ca014,b8b848e6,d101b707`
(hash prefixes; only the post-resolve passes, so the 192-image cap is not spent on the tracer), live `rt_dump=once` with
the van on screen, then `python tools\rt_stripes.py <run>\rt-dump\rt-dump-<frame>` -> `FIRST <seq> <pass>` = the stage that
makes the stripes (the line before it = its input, clean). The dump is read-back copies only (rtdump.rs header); the water
blocks of 20:38 were not from it (MAX 20:43: they stayed after the revert). Picture: the 30-frame sheet of van front, car
roof and car glass (CLAUDE.md rule) from the same launch.
Expected answers: FIRST = e57ca014/b8b848e6 out -> GUESS 1 (combine); dce085c0 / 2d16a9b3 out -> the denoiser; none ->
after the combine (lighting composite / DLSS input), widen ONLY to the composite.

## 5. Sources
- graphify-code / graphify-notes / graphify-kit MCP: not reached in this session (their tools loaded late; I went straight to
  the named files: native_r_buffer.rs, tile_lists.rs, reflection.rs, rtdump.rs, emit/lower.rs, wavecensus.rs). Kit: no
  title-visible rule involved (sec. 3). Exa: not used (the question was which of our passes makes a fixed pattern, answered
  by measurement, not by outside text).
- Census rows: the pipeline book `cold-cache\coldhold0-1207-2008\pipelines\known-shaders.bin` through the built
  `victory_gpu` test binary `wavecensus::wave_census_book` with `WAVE_CENSUS_HASHES` (no cargo, 0.6 s).
