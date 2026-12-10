# HOST-RT-REFLECT-2: why the reflections are not on the screen, and the fix (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-reflect2` in `W\build-rt-reflect2` (from integration 4b581d43d + max/live-res3 e3bab85ef). 2026-12-07 01:25-.
Labels: MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Sources: graphify-code (`left_out` has one caller, `Pending::new`: nothing else filters the resolve pipelines),
graphify-kit (inline ray tracing on the console: nothing about the hit-shading pass, so the contract is SILENT; there is no RT
contract file in docs\contracts), graphify-notes was not used (the brief named the notes, read directly: HOST-RT-REFLECT-1 C6,
LIVE-RES-3, RT-CUBES-1), Exa (one search, sec. 3), Larp source at `W\ref\larp-20261207` (1e2ebf4, 12-07) and CNF `W\ref\cnf-20261205`.

## 1. The cause (S1)
The reflection tracer `6d7fe7745ab9c6d8` (`RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar`) does not write colour.
It writes a buffer of hits (instance, primitive, barycentrics, record index), sorts them by material, and the title then
runs one indirect `CS_RaytracingResolve_*` dispatch per material to shade them. We found 1,000 such programs in the title's
shader book (17 families; `CS_RaytracingResolve_f21e9178` 275, `_ae7b7f3c` 245, `_b1139868` 244, ...).
- CODE: `pipeline/make.rs::left_out` leaves out every pipeline holding a `CS_RaytracingResolve` program unless
  `VICTORY_BVH_BUILDER=1` or `VICTORY_RT_RESOLVE=1`. Under LIVE-RES-3 (`VICTORY_RT_LIVE=1`, host route), `until_console`
  also left them out.
- MEASURED (run 20261207-010951, the user's session): env has neither `VICTORY_BVH_BUILDER` nor `VICTORY_RT_RESOLVE`; the
  frame lines show 247-449 draws/dispatches a frame `dropped without a host pipeline` and 800-1,024 indirect ones not run
  (reasons not split: `VICTORY_DROP_REASONS` was off).
- So the host rays found their hits, the miss program wrote the sky where rays missed, and no pass turned the hits into
  colour. Nothing reflected could appear. Every count line passed because they counted dispatches.
- EXA: the Arm talk "Mobile Ray Tracing Demystified" (Vulkanised 2026, "Ray Query Visibility Buffer") describes this same
  pattern: trace without shading, store hits, sort by shader id, then one indirect compute pass per material. Without the
  per-material passes the hits are never shaded.
- Evidence class: CODE + MEASURED (the pipelines were not made in that run) for "not shaded". That this is the ONLY cause is
  NOT proven (GUESS): it is the first break in the chain. Others are possible; S4's line names the next one.

**Fix (built, CODE):** `VICTORY_RT_REFLECT_RESOLVE` (launch; default **1** when `VICTORY_RT_REFLECT=1` acts, i.e. with
`VICTORY_RT_SITES=host`; 0 = left out as before). When it is on, `left_out` makes the resolve pipelines, and `until_console`
no longer holds them for a console ask. With `VICTORY_RT_REFLECT` off, behaviour is unchanged (`skip_rt_resolve` pure; test).
Cost (CODE / LIVE-RES-3): about 1,000 more pipelines to compile on a cold cache (a compile burst on first launch; warm after).

## 2. unified_back (S2)
- CODE: `memclass::held_off` depends only on `VICTORY_BVH_BUILDER` (and the LIVE-RES-3 row / `VICTORY_UNIFIED_RT`). This fix
  needs neither the builder nor the console route, so unified_back is **not** held off and nothing new blinks.
- Bytes the reflection path reads, and how each is kept current:
  1. Host structures: bottom levels built from the copy path's vertex and index copies, brought up to date at the list's
     submission like any draw's (CP-A25). Transforms and instance descriptions are read when the list runs (copy-path copy,
     or title memory filled at submission; HOST-RT-3 P1-5). This is the same as the plain host-RT session that already ran
     with unified_back=1.
  2. The tracer's own inputs (constant buffer, tables, material records, UV and index buffers for the alpha test, textures)
     go through the ordinary dispatch path, as every dispatch does under unified_back.
  3. The hit buffer, bin counts and indirect arguments are written by the tracer on the card and read on the card by the
     resolve dispatches in the same frame. None of these round-trips through title memory on the CPU.
  4. The resolve programs read the hit buffer plus the title's material, vertex and index data and textures, through the
     ordinary dispatch path (point 2).
- NOT RUN: currency was not observed in a game. The ~1,000 indirect dispatches a frame that were not run (sec. 1) have
  unknown reasons. If a resolve dispatch is refused for its indirect arguments, `VICTORY_DROP_REASONS=1` names the reason.

## 3. Web references (S3)
What Larp (1e2ebf4) and CNF (f209756) do in the reflection chain, compared with ours:

| what they do | ours before | now |
|---|---|---|
| Make every non-builder pipeline, the resolve programs included (`larp-gpu/src/pipeline.rs`: only the builder's are "never made") | resolve left out without the builder | **ported as our own rule** behind `VICTORY_RT_REFLECT_RESOLVE` (sec. 1); no code copied |
| Per-hash lowering rules for the `CS_RaytracingResolve` programs (`larp-shader/src/emit/by_hash/rules.rs`, `Unread` edges whose values have no host form; 9 entries, the 10th mention is a comment) | none | **ported** (S5, sec. 8): `victory-shader` `emit/resolve_rules.rs`, credit Larp in the header and CHANGES.md |
| `Lower::live_edges` (Larp's walk that also carries reads through joins and drops edges no lane can take) | our default does not carry reads through joins (non-strict), so it is more permissive already | not ported: not needed for the nine edges (they are direct reads); a suspect only if the count (sec. 5) still names refused resolve programs |
| Whole replacement HLSL for the tracer, 12,074 lines (`shaders/replace/6d7fe7745ab9c6d8.compute.hlsl`) | translator table route (HOST-RT-REFLECT-1 C2) | refused: the table route already answers all 7 walks; a replacement needs a loader and a re-bound layout (C2) |
| Positions pool (36 B a triangle) for the exact face normal | the normal is taken as facing against the ray (C4) | not ported (I_Lim, cost; its one consumer is the screen-colour-or-material choice) |
| Pass cap: the query aborts at the walk's cap | never capped | not ported (only ends rays early; not a reason for missing reflections) |
| `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` (7e0a7f0, a speed-up) | not set | not ported here (a speed-up, not picture); it belongs to CNF-PORTS-2 |
| Lane counters at u252 from byte 34000 | lane counts at u247 (C6) | same idea; ours now also counts rays (S4) |

Web: one Exa search (sec. 1). It confirms the chain: tracer, then sort, then per-material indirect passes.

## 4. Result observer (S4)
- Shader (CODE, `rayquery.rs` `ray_count` / `ray_count_result`; `sites.rs` `RAY_COUNTS_AT`, `ray_count_base`): only for a
  reflection tracer's sites, with the switch on. Each lane adds 1 to its site's `traced` cell when it traces a ray. When it
  reaches the result it adds 1 to either `hit` or `missed`. The cells sit at u247 after the lane counts, 4 dwords a site; the
  4th is a spare that is never written. The cache key becomes `RT-SITES-HOST-2+REFLECT-2`, so no old translation is reused.
- Host (`rtreflect.rs`): the counts buffer grows to `REFLECT_COUNT_DWORDS` (48). `draw.rs` counts each bind of a hit-shading
  pipeline. Every 10 s, after the miss-image line:
  `reflection rays (VICTORY_RT_REFLECT=1) in the last N s, counted per lane on the card: traced T = hit H + missed M;
  unaccounted U (...); per site traced / hit / missed: site 1: ..., ...; hit-shading binds R; <verdict>`.
  The verdict reads "shaded" only with T > 0, H > 0 and R > 0. Otherwise it says which of these it is:
  - NO OBSERVATION (no buffer, or no rays)
  - OBSERVER BROKEN (the spare cell is not 0)
  - OBSERVER NOT PROVEN (rays traced, neither result cell fired)
  - EVERY RAY MISSED (the structures hold nothing the rays meet)
  - hits FOUND but NOT SHADED (no resolve bind)
- Control: `hit` and `missed` are separate cells, written apart from `traced`. T = H + M up to the lanes in flight at the
  read, so H = 0 with M = T is a real zero, not a dead observer. The spare cell catches stray writes.
- Nonzero probe: CRASHED run 20261207-015416 (MAX): 0xc0000094 integer divide by zero inside D3D12Core CopyTextureRegion, called from `rt_probe` after a hit-shading dispatch. MAX made it opt-in (`VICTORY_RT_PROBE=1`, default 0). 01163cb94 adds `probe_ok`: plain colour formats only, the driver's own layout, the footprint equal to the texture, pitch / rows / total checked. The source description is logged before each of the first 16 copies and at every refusal. Cause NOT named yet (U_Lim): the next probe launch's `reflection image probe ... the source before the copy` line shows which field it was. The two `host pipeline refused 0x80070057` in that log are not resolve programs (02384a60fda6f2d0 = `CS_DefragHeap_ComputeRelocations`, 6b82bc7d22016cb5 = `CS_CollectTriangles_Meshlets`).
- Nonzero probe (BUILT, `rtprobe.rs`): once per 10 s, right after `CS_RayMiss` and after the window's first hit-shading
  dispatch, the image each wrote (its first table UAV) is copied on the same list to a read-back buffer filled with a
  sentinel first. The next window counts texels: `probe: miss image 0x..: nonzero N of T texels (x %); hit-shading image
  0x..: nonzero ...`. A copy that never ran reads `NOT LANDED` (every texel still the sentinel); none taken reads `NO PROBE`.
  Limits: it reads the image as that pass left it (the denoised / composited image the eye sees is not probed: U_Lim
  which pass that is), and the probe is one 2D copy per image per 10 s (card time NOT MEASURED). The resolve count is of
  binds, not of threads that ran.

## 5. Tests (module only, through tools\lock; no check.py, no exe)
Status at writing: QUEUED. The lock holds a legacy GAME-LOCK `MAX ab.py user-rtreflect-play 01:09:31`. That session ended
~01:12, but the user is now playing Larp, and I do not bypass. Results are added below when the lock grants (see the
WORKBOARD line).
- `pipeline::make::tests::rt_resolve_is_made_when_the_host_answers_the_reflection_tracer` (must-fail: none of the three
  reasons -> left out; sub-switch 0 / switch off -> never).
- `rtreflect::tests::the_ray_line_claims_shading_only_with_hits_and_the_resolve` (positive control "shaded"; five must-fail
  verdicts), `ray_counts_are_the_reflection_tracers_only_and_fit_the_buffer`.
- `emit::resolve_tests::resolve_programs_translate`: the 1,000 title resolve containers (from `known-shaders.bin`; outside the
  tree, `VICTORY_RT_RESOLVE_CONTAINERS`) through `translate` + dxil.dll. Must-fail: a cut container is refused.
- The existing shader `emit::sites:: resource::` tests with the real containers, switch on and off. With the switch on the
  tracer must still plan with the counters emitted.
RESULTS (tools\lock, module tests only):
- victory-shader `emit::sites:: resource::`, real containers, switch on: `58 passed; 0 failed` (the tracer still plans: `6d7fe7745ab9c6d8: 7 sites planned and applied`, ray counters emitted); switch off: `58 passed; 0 failed`.
- victory-gpu `rtreflect:: reflection:: ambient:: rtbind:: rtcompare:: pipeline::make::`: `83 passed; 0 failed`.
- r1, Larp's rules OFF: `resolve programs: translated 1000 of 1000 (validated 1000, refused 0, invalid 0)`. MEASURED offline: our translator never refused a resolve program; translation was not the blocker.
- r2, Larp's rules ON: `translated 1000 of 1000 (validated 1000, refused 0, invalid 0)`; `resolve_rules` tests 2 passed (Larp's keys = our hashes; every rule edge exists in our IR).
- victory-gpu `rtprobe:: rtreflect:: pipeline::make::tests::rt_resolve` on 01163cb94 (with the probe guard): `13 passed; 0 failed`.

## 6. The ONE launch (MAX runs it; I launched nothing)
Use the user's play configuration (Play-best-reflect: Series X, `VICTORY_HOST_RT=shadow`, `VICTORY_RT_SITES=host`,
`VICTORY_RT_REFLECT=1`, unified_back=1), with this branch merged. `VICTORY_RT_RESOLVE=1` in the profile is now redundant and
harmless. Add `VICTORY_DROP_REASONS=1`. Log targets as in 010951, plus `victory_gpu::pipeline=info` for the resolve
translations. Expect a first-launch compile burst of about 1,000 resolve pipelines (wait it out at the first spot).
Lines that judge it, in order:
1. `VICTORY_RT_REFLECT=1: the hit-shading programs (CS_RaytracingResolve) are made and run ...` (once).
2. `RT-HOST 6d7fe7745ab9c6d8: 7 sites as host ray queries` (once).
3. `reflection rays ... traced T = hit H + missed M; ... hit-shading binds R; hits found (...) and the hit-shading pass bound
   R dispatches`. Pass needs T > 0, H > 0 and R > 0. "EVERY RAY MISSED" = the structures (next cause). "NOT SHADED" = the
   resolve pipelines are not made or are refused (read `drops by reason`: `left-out-rt-resolve` must be 0).
4. `drops by reason`: `dispatch left-out-rt-resolve` 0, and what the indirect ones are.
Picture (the user's eye): car paint, glass, wet roads and water should show reflected buildings and cars, not only sky
and dark patches. Best spots are the CAR-RENDER-1 poses (a car side next to buildings) and a puddle or window facing the
street. If line 3 says "shaded" and the eye still sees nothing, the next suspects are the resolve's composite pass and the
denoiser inputs (not observed).

## 8. S5: Larp's translation rules (ported)
- `crates/victory-shader/src/emit/resolve_rules.rs` (new): Larp's nine `Unread` entries (programs 0ae69044bfd15035,
  be85f65a58656cec, 4e69dc8770bf27fc, a73284b60aa303ed, f018c205b5199d39 of `CS_RaytracingResolve_ae7b7f3c`;
  203f78efece5bbdf, 52ab310c43b9f99c, a1266cc7391ae0d6, 3d10c5ac254b9a3d of `_b1139868`), keyed by our container hash (and
  Larp's code key kept beside it, checked equal on the real containers by a test). In force only when
  `VICTORY_RT_REFLECT=1` + `VICTORY_RT_SITES=host` + `VICTORY_RT_REFLECT_RESOLVE`!=0 (`active`). `translate` sets them
  per program on its thread (`with`).
- `lower.rs` `fill_phis`: per edge, `read = join read AND NOT unread(join, from, reg)`; an unread edge brings 0. With no
  rules in force `read` is the old `read_phis.contains` (the default path is the same expression).
- `shader_cache.rs`: a listed program takes the tag `RESOLVE-RULES-LARP-1` in its key while active; every other key is
  unchanged.
- Contract: SILENT (no RT contract file). Title-visible change: none intended; the rule says that no lane reads those
  registers on that edge (Larp's reading of the code; ours is the edge check in the test, not a re-proof of the claim).
- Tests: `resolve_rules::tests::the_rules_are_larps_nine_and_only_where_asked` (must-fail: unlisted hash, outside `with`,
  another register / edge, switch off); `the_rules_name_edges_of_the_real_programs` (each rule's edge exists in our IR of
  the real program, and Larp's key names the same program; must-fail: a rule against another program finds no edge);
  `resolve_tests::resolve_programs_translate` with the rules on: names every refused hash with its reason and whether
  Larp's rules list it. Run r1 (queued before the port, rules off) is the comparison.

## 7. Scope table
| id | status | evidence / blocker |
|---|---|---|
| S1 | blocked | Cause found: hits are traced but the hit-shading (resolve) pipelines were never made (CODE `make.rs::left_out` + MEASURED in run 010951's env; EXA pattern). Fixed in code behind `VICTORY_RT_REFLECT_RESOLVE` (default on under the switch). NOT RUN in a game, so the picture is not seen (I_Lim: no launch for agents; the lock holds). That it is the only cause is a GUESS until line 3 of sec. 6 and the eye agree. |
| S2 | blocked | CODE: no hold-off (held_off is builder-only, and the fix needs no builder); the bytes the path reads are listed with how each is kept current (sec. 2). NOT RUN: currency and no blink are not observed. |
| S3 | done | Larp 1e2ebf4 (fresh clone `W\ref\larp-20261207`), CNF f209756 and one Exa search used. The table in sec. 3 marks each difference ported, pending the translation count, or refused with a reason. |
| S4 | blocked | Built: per-site traced / hit / missed counted on the card, resolve binds counted, nonzero probe of the miss image and of the hit-shading image (sentinel control, NOT LANDED / NO PROBE said), one line with a verdict. Tests queued (sec. 5), NOT RUN on a card (I_Lim). |
| S5 | blocked | Ported: Larp's nine unread-edge rules in `emit/resolve_rules.rs`, used by `fill_phis`, own cache tag, off = today's lowering; credit in header + CHANGES.md; module tests with must-fail cases written. Tests QUEUED behind the lock (legacy GAME-LOCK), not run; whether all 1,000 resolve programs then translate is not yet counted (I_Lim). |
