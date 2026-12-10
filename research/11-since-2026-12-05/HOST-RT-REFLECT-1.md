# HOST-RT-REFLECT-1: reflection rays on the host structures (Fable 5.2; no game run, nothing pushed)

Branch `max/rt-reflect` in `W\build-rt-reflect`, from integration 9c5ea1671. 2026-12-06 21:13-.
Labels: MEASURED / CODE / CLAIM (theirs) / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Result in three lines
- **NOT FIXED: with this branch the reflection rays are still not answered.** The tracer's table entry is not built: the
  title's program needs three things our site translator does not have (sec. 3; each I_Lim, none an impossibility).
- BUILT and tested behind `VICTORY_RT_REFLECT=1` (launch, default 0): the switch and a separate reflection table (empty), the
  one rule for who owns the miss image, the two hold-offs (zero clear, screen estimate) wired to it, and the 10 s count line.
- Off, and also ON while the table is empty, the picture is today's: no program's translation changes and both stand-ins act
  as before. So D1 of CAR-RENDER-1 (flat dark paint and glass) stays until sec. 3 is built. No run arm is asked for (sec. 6).

## 1. Which program (step 1 of the brief)
- MEASURED (run 20261206-132219, `VICTORY_RT_SITES=count`, Series S; `trace sites per frame ... by program
  6d7fe774:3.02[not listed]`): the reflection tracer the title dispatches is **6d7fe7745ab9c6d8**,
  `RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar`, 3 dispatches a frame (the 3 `CS_RayMiss` dispatches follow them).
  Also `LENSES-EYES.md` (11-30) names the same program in the frame's pass list.
- NOT OBSERVED for the Series X config of run 20261206-205848 / session 201010: those logs hide the shader lines and
  `RT_SITES=count` was not on. Expected the same program (GUESS: the same `Mixed` + `WithFar` family as the seven that run).
  One line settles it: `VICTORY_LOG` with `victory_gpu::pipeline=info` shows `shader translated ... hash=6d7fe7745ab9c6d8`.
- The other five V-buffer programs of HOST-RT-1 sec. 3 (08e50a38, 0fa0a1fc, 381ef164, 41d94341, 8e5d070d) and be59cd59
  `PPR_Raytrace` are in the title's shader book (all seven containers found in `cache-0.4.5\pipelines\known-shaders.bin`,
  hashes checked) but none was seen dispatched (MEASURED in 132219: not in the by-program list). Not built for.
- CNF does NOT answer this family through the site table (CODE: `origin/main` table = the same seven hashes as ours). It
  ships whole replacement shaders (6d7fe774: 12,074 lines of HLSL) plus a positions pool in `larp-gpu\src\rt.rs` (5,123
  lines; pool default 512 MB, 36 bytes a triangle, three compute passes). HOST-RT-1 sec. 3's "positions declared" is that.

## 2. The program's seven walks (CODE, read from the real container's listing, equal to CNF's reading)
Listing made by the new dev-aid test `emit::sites::tests::listings_of_named_programs` (any container, listed or not).
Wave32, 64-bit node tests, 86 VGPRs, 878 blocks, 9,2xx listing lines.

| site | E | X | node test | ray (t max, o xyz, d xyz) | view load (table) | body |
|---|---|---|---|---|---|---|
| 1 | 0xb88 | 0x1c00 | 0xdf4 | v22 v38 v39 v41 v42 v43 v49 | 0x5fc (+0x20) | alpha test |
| 2 | 0x2530 | 0x36d0 | 0x278c | v39 v43 v44 v46 v47 v48 v55 | 0x604 (+0x80) | alpha test |
| 3 | 0x3818 | 0x47a0 | 0x3a84 | v22 v37 v39 v40 v41 v42 v48 | 0x5fc | alpha test |
| 4 | 0x50c8 | 0x6160 | 0x5324 | v38 v42 v44 v45 v46 v48 v53 | 0x604 | alpha test |
| 5 | 0x62a8 | 0x7320 | 0x6504 | v40 v42 v43 v49 v50 v51 v52 | 0x5fc | alpha test |
| 6 | 0x79d8 | 0x8970 | 0x7c34 | v40 v46 v47 v48 v49 v50 v51 | 0x5fc | alpha test |
| 7 | 0xa338 | 0xaab8 | 0xa5a4 | v12 v31 v33 v39 v30 v32 v38 | 0xa274 (+0xe0) | inline (front face keeps t, back face commits) |

CLAIM (CNF's header, not re-read by me instruction by instruction): sites 1-6 cull back faces (multiplier 1), no force flag
(the instance's and the triangle's opacity bits decide), t min 0, t max 10000 or what is left of it; instance mask 0xC5 on
path A and 0xD5 on path B (a wave-uniform word); site 7 force non-opaque, no culling, mask 0xFF; every walk has a pass cap
(constant buffer +0x1AC). These go into the entry only after they are read from our listing (the table is trusted data).

## 3. Why no table entry yet, and the smallest next steps (each I_Lim)
`sites\reflect.rs` (the reflection table, empty) carries the table above and this list.
1. **Candidate bodies with per-lane resource loops.** CODE (listing): the bodies of sites 1-6 hold the candidate's alpha test,
   which the console code does in waterfall loops: in site 1 alone eleven `s_load_dwordx4/8` and eleven `readfirstlane`
   between 0x1500 and 0x1a18 (83 first-lane reads in the program). `check_body` refuses a body with a scalar load or a
   cross-lane operation. NEXT: let a body hold the loops `resource::with_local_meets` already proves per lane outside
   walks (RT-CUBES-2 did this for the code after X); must-fail case: a body loop that is not proven stays refused.
2. **Two more committed fields.** CODE: after sites 1-6 the title reads (a) the committed instance's object-to-world rows
   (instance +0..+47) and (b) the hit triangle's three vertices from the triangle node, to form the world geometric normal,
   turned to the ray's side by the hit kind, kept as a vector (not only a sign). `memory_check` refuses any such load that is
   not a listed `Field`. (a) is free: `CommittedObjectToWorld3x4` (12 more field registers). (b) is sec. 4.
3. **The pass cap.** The code after X reads the cap flag (sites 1, 3, 7) or compares the count with the cap (2, 4, 5, 6).
   `Meaning::Zero` ("never capped") is valid only one way: the host never ends a ray the console would not have ended.
   NEXT: decide with compare mode whether a host count (candidates) is wanted; `Zero` is the cheap first version.
4. Then the entry itself (7 sites, ~40 data points each, from the listing) and `the_real_programs_plan` with
   `VICTORY_RT_REFLECT=1` in the test's environment; `plan` names the first check that still refuses.
Alternative (not chosen, CLAIM of cost only): CNF's whole-file HLSL rebound to our binding layout. It skips steps 1-3 but
needs a replacement-shader loader, the layout diff (their u252 is our strides slot) and the same hit data of sec. 4; the
file is 12k lines of someone else's decompile to keep in step with our translator. RT-CUBES-1 S8 named both routes.

## 4. The hit triangle's data: route table (step 3 of the brief; nothing built)
What the title code does with the three vertices (CODE, CNF's file lines 1855-2153, same code as ours by the offsets): only
edge differences v1-v0 and v2-v0, normalised, crossed, normalised: the object-space geometric normal; then the instance
transform and the front sign. It reads no position as a position there.

| route | valid? | cost | chosen |
|---|---|---|---|
| committed barycentrics / primitive / instance ids + buffers the title binds | NO for the normal (CODE): the title's records give index and UV buffers for the alpha test, no positions; ids and barycentrics are already delivered (`Field`, `Meaning`) | 0 | for ids / barycentrics only |
| hit kind alone (front / back) | NO: the normal is used as a vector | 0 | no |
| positions copy beside each bottom level (CNF) | yes | 36 B a triangle; 3 loads + 2 normalises + cross a hit | fallback |
| **face normal copy beside each bottom level** (ours, not built): 12 B a triangle, object space, index order; the shader hands the title code a triangle (0, a, b) with a x b along it | yes IF sec. 4's reading holds for all four position blocks (to be checked on the listing; must-fail test: a constructed hit whose three "vertices" give the stored normal through the title's own arithmetic at the offsets it reads) | 12 B a triangle; 1 load a hit | recommended, cheapest valid |
| a ray-query getter for triangle positions | U_Lim: not in the shader model our DXC / driver pair is known to take; not looked up (Exa not used: nothing here needed it yet) | 0 | no |

Bound (MEASURED inputs, run 205848 hostrt line): 2,209 host structures live in 325 MB; builds touch 15-18k triangles per
120 frames (about 150 a frame: refits of skinned meshes). So the per-frame refresh of a copy is small (GUESS: under
0.05 ms of card time; one small compute pass per rebuilt bottom level, same refresh rule as the geometry). The pool's size
is NOT MEASURED (live triangle count is not logged): GUESS 3-6 M triangles = 40-80 MB at 12 B, 110-220 MB at 36 B. Bound it
by a cap in MB with a counted refusal (an instance with no copy takes the title's "no positions" branch, as CNF does).

## 5. BUILT: the miss image's owner (step 4), switch (step 5), tests (step 6)
Switch: `VICTORY_RT_REFLECT=1`, launch, default 0, acts only with `VICTORY_RT_SITES=host`.
- `victory-shader` `emit\sites.rs`: `REFLECT` = `include!("sites/reflect.rs")`, a second table after the seven, in force only
  with the switch (`entries()`); `sites\table.rs` is untouched (git), `PROGRAMS` stays 7, the seven keep ordinals, view slots
  and cache key; a reflection tracer in force gets its own cache key (`RT-SITES-HOST-2+REFLECT-1`). `REFLECTION_TRACERS`
  (six hashes), `is_reflection_tracer`, `reflect`, `programs`.
- `victory-gpu` `rtreflect.rs` (new): the rule `owner` = console builder whole -> title; else host answers -> host rays; else
  estimate on -> stand-in; else clear on -> zeroed; else title. `answers` = switch AND a tracer translated with host queries
  (`sites::answered`) AND in the miss dispatch's frame at least one structure view of a tracer bound and every one of them
  to a host top level (`rtbind`). One view on a NULL structure and the stand-ins act as before (skipping the clear there
  would bring the smears back).
- `reflection::after`: `CS_RayMiss`'s image is not cleared where the host answers (one info line the first time).
- `ambient` / `draw::follow_ambient`: the estimate holds off there too (`MissOutcome::HostRays`, counted in its own line as
  `held off under the host's reflection rays`), the same rule the diffuse stand-in has under host screen-probe rays, asked
  per dispatch. `ambient::tests::no_host_program_answers_reflection_rays` is replaced by
  `reflection_rays_are_answered_only_with_the_switch`.
- Count line, target `victory_gpu::host`, every 10 s, printed with or without dispatches:
  `reflection miss image (VICTORY_RT_REFLECT=1) in the last N s: S dispatches of the miss program seen = H answered by host
  rays (opaque, alpha, other) + T stand-in (...) + Z zeroed (...) + L left to the title (...); unaccounted U; tracer: <hash>
  translated with host ray queries | none translated ... (NOT ANSWERED ...); its structure views bound B of V binds; rays
  traced / hit / missed: NOT COUNTED`. U must be 0 (a stand-in acting over the host's rays shows as unaccounted). 0 seen is
  said as NO OBSERVATION. Rays traced / hit / missed: not built (this tree binds no counters buffer, `sites::counted()`).
- Contract: SILENT (no RT contract). Nothing written to title memory; only a host clear / estimate of a host texture the
  title reads on the card is withheld: GX rules untouched. Sign-off S1-S3 (HOST-RT-1 sec. 7a) is not widened: no new
  consumer of a structure address exists yet (C1), no size answer (C2); C3 (tie and candidate order) becomes this family's
  question when the entry is built: its alpha-tested candidates make order visible, so compare mode for body sites
  (RT-CUBES-3 "NOT built") is owed before it is believed.

Tests (module, through the lock; each with a must-fail case):
- `emit::sites::tests::the_reflection_table_is_in_force_only_with_its_switch`: on a constructed table the tracer gets its
  sites with the switch and after the seven; off, or with the entry removed, it is not in force; off = `table.rs` entry for
  entry, keys kept. Says on stderr that the REAL table is empty.
- `rtreflect::tests::*` (7): the rule, `the_host_answers_only_with_its_structures` (fails if answered with a view unbound,
  no bind, a tracer with walks, switch off), per-frame binds, every dispatch accounted (rule broken -> unaccounted), zero
  named, off answers nothing.
- `reflection::tests::the_clear_is_skipped_only_where_the_host_answers`; `ambient::tests::reflection_rays_are_answered_only_with_the_switch`.
- NOT BUILT (brief step 6): "the hit data delivered equals the console walk's layout for a constructed hit": there is no
  hit-data delivery yet (sec. 4).
Results: see the WORKBOARD line (quoted from the lock's logs).

## 6. Run arm
None of its own: a launch for this branch would buy only the count line. If MAX wants that line, add
`VICTORY_RT_REFLECT=1` to any run of the measured config (it changes no picture while the table is empty) and read
`reflection miss image (VICTORY_RT_REFLECT=1) ...`: expected `S` about 3 a frame, `answered by host rays 0`,
`tracer: none translated ... NOT ANSWERED`, the opaque layer under `stand-in` (with `VICTORY_AMBIENT_SPECULAR=1`) or
`zeroed`, alpha / other as the title or the estimate has them, `unaccounted 0`. That confirms the layers and the owner per
layer on Series X (NOT OBSERVED so far). The fixed / not fixed test of CAR-RENDER-1 sec. 4 (poses a, b, c) belongs to the
branch that builds sec. 3.

## 7. Performance (nothing measured here)
- Today's card cost of the tracer and the miss program: NOT MEASURED (`VICTORY_CARD_TIMES=0` in session 201010 and run
  205848). Lines to read in a run with `VICTORY_CARD_TIMES=1 VICTORY_CARD_TIMES_WATCH=6d7fe774,06bb6e72`: `card times per
  frame (VICTORY_CARD_TIMES=1) over ...; watched kinds (VICTORY_CARD_TIMES_WATCH), as name ms (stretches a frame, longest
  ms): ...`.
- Is the fix added work? CODE + GUESS: yes. With host RT on the console structures are not built, the walks read whatever
  lies there and mostly leave early, and the ~60 per-material resolves shade few or no hits. Answered rays mean up to three
  queries a ray with alpha-tested candidates on three half-resolution layers, and the resolves then run on real hits. GUESS
  2-6 ms of card time at the shop pose; it saves the estimate's pass (`VICTORY_AMBIENT_SPECULAR`) and nothing else. Against
  FPS-A1 this is a cost bought for a correct picture: measure with the lines above, both arms in one launch.

## 8. Sources used
- Code graph: not used (the files were named by the brief; the translator's own header says what each check does).
- Kit (GDKX): not used: the question is host-side (which host structure answers a title program); nothing title-visible in
  memory changes. Kit graph: not used, same reason.
- Notes / board: CAR-RENDER-1, HOST-RT-1 (sec. 3, 7a, requirements R1-R9), RT-CUBES-1 / -3, LENSES-EYES, run logs 132219,
  123432, 205848.
- CNF (`ref\cnf-20261205`, `origin/main` 8a84753, read with git only): `shaders/replace/*.hlsl` + `.views` of the seven
  hashes, `emit/sites/table.rs`, `larp-gpu/src/rt.rs` (outline). GPL-3.0-or-later; nothing of it is copied into this branch.
- Exa: not used (no DXR behaviour question came up that the code and CNF's files did not answer; the positions getter of
  sec. 4 is the one open item it could settle).

## 9. Not verified / not done
- Everything on the card (no run). The reflection program on Series X (sec. 1). CNF's flags / masks / cap for our entry
  (sec. 2, CLAIM). The face-normal route's premise for all four position blocks (sec. 4). Pool size and card time (GUESS).
- No table entry, no hit-data pool, no body-site compare mode. be59cd59 and the five other V-buffer programs: not built.

---

# CONTINUATION (MAX 00:55, "so fix it"): the tracer answered by the translator route

State line (updated last): see C6.

## C1. Which tracers (MEASURED)
- Series X, run 20261206-214554 (log with `victory_gpu::pipeline=info`, 3,758 translated shaders): `6d7fe7745ab9c6d8` translated, host pipeline made, first bound at frame 32879. None of the other six family hashes (41d94341, 08e50a38, 0fa0a1fc, 381ef164, 8e5d070d, be59cd59) is in that log. Series S (run 132219): the same one, 3 dispatches a frame.
- So the table holds 6d7fe774 only. The other five named in `sites::REFLECTION_TRACERS` are NOT OBSERVED on either console setting in the places MAX has run; they stay unanswered if the title ever dispatches them (the count line names the tracer it saw).

## C2. Route decision, with costs
| | (a) CNF's whole replacement shader | (b) table entry + translator additions (CHOSEN) |
|---|---|---|
| what exists | `progreplace.rs` (`VICTORY_PROGRAM_REPLACE`; `VICTORY_SHADER_REPLACE` is only a plan name in NATIVE-RANK-1) | the site translator with host ray queries, proven on seven programs |
| what blocks it | the mechanism REFUSES CNF's files (CODE: layout check `victory-root-layout 1`; CNF's t252 is table lists, ours table strides; our tables are heap byte offsets); a replacement may bind only what the translation binds, and the translation has no structure or pool slot; needs signed DXIL from a 12,074-line decompile re-bound by hand | three additions (below), each small |
| checkable without a game run | no (nothing compares a replacement with the title's code) | yes: `plan` checks every site against the real container, with must-fail cases |
| pool needed for a first picture | yes (CNF: 36 B a triangle, default 512 MB, three compute passes) | no (C3) |
| estimate | days, and unverified until a run (CLAIM) | this hand-back |
(a) is not days shorter; it is longer and blind. I_Lim, not a dead end: if (b) is refused by a run, (a) stays open at the cost above.

## C3. What was added (CODE; credit larp (CNF) for the site model and for the reading of this program, read as a reference, nothing copied)
- `sites/reflect.rs`: the entry, seven sites (E, X, node test, ray, view, root, flags, mask, outputs, loads after X, body C / J / decision / candidates / loads). From OUR listing: mask = low byte of s52 (`s_lshl_b32 s3, s52, 24` then AND with instance +48) for sites 1-6, any mask bit for site 7 (0xa6e4); cull multiplier 1 times the instance's flags = back faces culled, sites 1-6 (0x1088-0x10a8, 0x1130); site 7 multiplier 0 and opacity constant 8 = no cull, force non-opaque (0xa850, 0xa854); t in [0, t max).
- Candidate bodies with per-lane resource loops: `check_body` lets a scalar descriptor load and a first-lane read through only where the existing loop proof (`resource::Waterfall`) holds for that very instruction; `loops_kept` must prove them again on the substituted program or the program keeps its walks.
- Instance mask from a register (`MASK_SCALAR | reg`): checked not written and read by the walk.
- Fields `Plain` (triangle +60, bottom level header +60: 0), `Corner(k)` (the three vertex loads: the unit triangle), `Row(k)` (the instance matrix rows: (n, n, n, 0)), with wide loads replaced dword by dword. The title's own code then computes normalize(cross) = (0, 0, 1) and its matrix multiply gives n.
- The facing registers (3 a site, inside the 16 spare registers a site already had): n = front sign times the unit vector against the ray's world direction; the title multiplies by the front sign again.
- `unknown_bits`: a shift that moves the unknown bits is accepted where every use of the shifted value masks them (instance +48 `>> 23 & 1`).
- Pass cap: flag / count outputs are 0 (never capped). I_Lim: a ray the console ends at the cap goes on; CNF's bound says the host never ends one the console would not.
- RayQuery emit lines touched (for CNF-PORTS-2): `rayquery.rs` `site_mask` (new fn before `ray_valid`), one `let mask = self.site_mask(inst, site)?;` in `ray_query` and one in `ray_trace` replacing `self.s.m.i32(site.mask)`, and the `facing` block in `ray_committed` after `let kind = ...`. The `flags` value is untouched: `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` goes on `let flags = self.s.m.i32(site.flags)` in those two functions.

## C4. Hit data: what the first picture gives and what it does not
- Title use of the hit triangle's vertices (CODE, all four position blocks read: after site 1, after site 3, after site 5 (sites 2+5), after site 6 (sites 4+6); same code shape: first load minus second, third minus second, normalise, cross, normalise, rows, front sign): ONE consumer, the test at 0x9B4C-0x9B60, dot(normal, v14..v16) >= 0.1, run only for lanes whose screen probe already matched depth; it chooses between "take the screen's colour for this hit" and "shade the traced material".
- First picture: the normal is taken as exactly against the ray. NOT EXACT: for those lanes the choice can differ from the console's (both colours are of the same surface point). Population: NOT MEASURED.
- Exact follow-up (b2), smallest first step: fill the same three registers with the true world face normal (12 B a triangle copy written where `hostrt/build.rs` already decodes positions, or SM 6.9 triangle positions if the driver has them: U_Lim, not looked up); nothing on the title side changes. Positions (36 B) are not needed: the proof asked for (all four blocks use only edge differences) is the reading above.
- Pool cost now: 0 MB, 0 build ms (no pool). So no once-a-minute pool line exists.

## C5. Not done / not verified
- Rays traced / hit / missed: NOT COUNTED (I_Lim: `sites::counted()` is false in our tree, no counters buffer is bound in host mode; not cheap). The mask-flipped control is therefore not built; the run's own control is the picture (D1 dark paint gone) plus the count line.
- Compare mode (C3 of the sign-off) does not take programs with bodies: candidate / tie order for this tracer is NOT OBSERVED.
- No game run by me. Card time of the tracer with queries: NOT MEASURED (`VICTORY_CARD_TIMES=1 VICTORY_CARD_TIMES_WATCH=6d7fe774,06bb6e72`).

## C6. State at hand-back (12-06 23:06; branch max/rt-reflect 4eced7fb1, queued on the merge train) (replaces the state lines above where they differ)

**What exists (CODE, tested as below; no game run by me).** With `VICTORY_RT_REFLECT=1` and `VICTORY_RT_SITES=host`, the reflection tracer `6d7fe7745ab9c6d8` (the one Series X and Series S dispatch: MEASURED, C1) has a table entry of its seven walks, and the planner accepts all seven on the title's real code: `the_reflection_tracer_plans` prints `6d7fe7745ab9c6d8: 7 sites planned and applied`, `RT-HOST 6d7fe7745ab9c6d8: 7 sites as host ray queries, in place of the walks`, `DXIL 78020 bytes with host queries`. Off (the default): the reflection table is not in force, the new planner rules are not applied (`reflect()` gates each), the seven older programs plan as before (`the_real_programs_plan`, same run).

**Route:** (b), the translator, as C2. No file of CNF is in the tree; larp (CNF)'s replacement source was read as a reference for where the walks are; every site constant now in the entry is CODE from our own listing (cull, mask and opacity of all seven sites included: the two CLAIM marks of the entry comment are gone).

**Planner rules added (all only with the switch; each is a statement about the title's code, with its reason in the code comment):**
1. `OWN_FIRST_LANE` (sites.rs) / `with_own_first_lane` (resource.rs): the six UV-buffer descriptor reads (0x1768, 0x3228, 0x4288, 0x5b30, 0x6e78, 0x8438) are DECLARED each lane's own. Not proven: see "Sign-off needed".
2. `guarded_first_lane`: a first-lane read whose next instruction narrows EXEC to the lanes holding that same value, and whose results stay in the block, is a per-lane function (the title's texture-size loops, which resource tracking does not follow). Accepted by form, in the body check and in the lane analysis.
3. `kind_test`: `4 > (pointer & 7)` is the bit-2 form of the committed-status test (same truth for a triangle's pointer, the miss value 0 and the query's 1 / 0). Refused when the value tested is not the pointer itself.
4. `flag_joins`: a `v_cmpx_eq_u32` of a register joined from constants set by the predecessors is false over the edges that bring another constant. This is how the title skips its normal code on a miss (v28 = 0 / -1 at 0x20f4 and its three twins), so the stale address halves of the miss path are provably not read as numbers.
5. `masked_everywhere`: `(InstanceId word >> 23) & 1` keeps none of the bits the query does not give; an overwrite of the register in the same block with EXEC unchanged is not a use.
6. A second `Hit` candidate register (v69 in walk 2, v68 in walk 4: the walk's copy of the candidate pointer, which the body reads).
7. Site data: `MASK_SCALAR | 52` (instance mask = low byte of s52 at E), `Field::Plain / Corner / Row`, three facing registers (C4).

**RayQuery emit lines touched (for CNF-PORTS-2):** `rayquery.rs` only: `site_mask()` (new fn) and its two call lines `let mask = self.site_mask(inst, site)?;` in `ray_query` and `ray_trace`; the `facing` block in `ray_committed` after `let kind = self.hit_kind(j, front);`. The `let flags = self.s.m.i32(site.flags)` lines are untouched. Also `lower.rs`: `own_count()` (new fn) and three lines in the `v_readfirstlane_b32` arm of a proven loop's read.

**The lane count MAX asked for (CODE):** at each of the six declared reads every lane adds 1 to `same` or `differ` (its own descriptor offset against the host wave's first live lane's), and 1 to a control (`thread number` against the first live lane's, which differs in every lane but one a wave). Buffer: 14 dwords, CPU-mapped, bound at `u247` for the tracer in host mode (`rtreflect::bind_counts`; compare mode keeps `rtcompare`'s). Line every 60 s on `victory_gpu::host`: `reflection tracer lanes (VICTORY_RT_REFLECT=1) in the last 60 s: ... lane reads N = same A + differ D (per place) ; control: same, differ ... unaccounted U ...`. It reads `observed: D of N lane reads (x %)` only with N > 0 AND a control that saw lanes differ; otherwise `NO OBSERVATION (...)` or `OBSERVER NOT PROVEN (...)` (test `a_lane_zero_needs_reads_and_a_control`, with the positive control and four must-fail cases). Limits, said in the line: counted over HOST waves; whether a host wave holds the same lanes as a console wave is not verified (U_Lim), so D is the measured difference on the host, an estimate of the console's. Cost: two atomics per lane per read that runs (only in candidate bodies of non-opaque geometry); card time NOT MEASURED.

**Sign-off needed before any default (user):** the six UV-buffer descriptor reads. On the console the title's code takes the descriptor of the wave's FIRST lane for every lane (no loop over the lanes); with the switch each lane takes its OWN. Where the lanes of a wave hold different descriptors the alpha test of those lanes reads another UV buffer than on the console: title-visible. Contract: SILENT (no RT contract file; GX rules do not say which lane's descriptor a hoisted read takes). It stays behind `VICTORY_RT_REFLECT=1`; the lane line gives the measured rate.

**Not exact, by design of the first picture (C4):** the hit face's normal is taken as exactly against the ray. Its one consumer is the test `dot(normal, v14..v16) >= 0.1` for lanes whose screen probe matched depth (screen colour or traced material for the same surface point). Population NOT MEASURED. Exact follow-up: fill the same three registers with the true face normal (I_Lim, cost 12 B a triangle).
Also I_Lim, as the entry comment says: no ray cap (cap flag / pass counts are 0); candidate and tie order against the console NOT OBSERVED (compare mode takes no program with a body: sign-off condition C3 is still owed for this tracer).

**The ONE arm (MAX runs it; I launched nothing):** measured config, Series X, `VICTORY_HOST_RT=shadow`, `VICTORY_RT_SITES=host`, `VICTORY_RT_REFLECT=1`, `VICTORY_CARD_TIMES=1`, `VICTORY_CARD_TIMES_WATCH=6d7fe774,06bb6e72`, log targets `victory_gpu::host=info`, `victory_gpu::pipeline=info`. Leave `VICTORY_REFLECTION=miss` and the specular stand-in as they are in the measured config: the ownership rule holds them off only where the host answers.
Judging lines, in order:
1. `RT-HOST 6d7fe7745ab9c6d8: 7 sites as host ray queries, in place of the walks` (once, at translation). If the RT-HOST line of this hash names a refusal instead (exact wording not checked by me) the rest is void: the tracer was refused on that build's code and the stand-ins act as before.
2. rtbind's per-program line for `6d7fe774`: its three structure views bound to host top levels (a view with no host structure = NULL = every ray misses; the miss image is then still zeroed, by rule).
3. `reflection miss image (VICTORY_RT_REFLECT=1) in the last 10 s: N dispatches ... = A answered by host rays (...) + ...; unaccounted 0`: pass = A > 0 and unaccounted 0. `0 seen = NO OBSERVATION` is not a pass.
4. `reflection tracer lanes ...` (every 60 s): the D / N of the sign-off question.
5. Card time lines of `6d7fe774` and `06bb6e72` against the ledgered Series X + RT number (no baseline arm).
Picture, at the CAR-RENDER-1 poses (EXPECTED, not seen by me): D1 (dark car paint / glass where the miss image was zeroed) should show the sky's and the probes' light on rays that really miss, and traced material on rays that hit; where a structure view is unbound in a frame nothing changes. A wrong normal choice would show as screen-colour patches on reflected surfaces near grazing angles; a wrong descriptor choice as alpha-tested reflections (foliage, fences) with wrong cut-outs.

**Tests (module tests through tools\lock, lines in the WORKBOARD entry):** shader `emit::sites::` + `resource::` with the real containers, switch on and switch off; gpu `rtreflect:: reflection:: ambient:: rtbind:: rtcompare::`. New must-fail cases: the tracer without its declared reads is refused at 0x1768; an empty reflection table fails the planner test; the corners the other way round turn the normal; a pointer of another kind fails the kind test; four non-observations of the lane line never read "observed". NOT tested: the rules 2, 4 and 5 have no synthetic negative program of their own (their must-fail is only that the real tracer was refused at those exact places before each rule: 0x1908, 0x2144, 0x2e70); the lane counts and the facing registers were never executed on a card.

**Rays traced / hit / missed:** still NOT COUNTED (I_Lim: the sites' ray counters are not emitted in host mode; a buffer now exists at u247 for this tracer, so adding them is small: two atomics a site).

**Test lines on 4eced7fb1 (tools\lock, module tests only; no check.py, no exe):** victory-shader `emit::sites:: resource::` with the real containers: switch on `57 passed; 0 failed`, switch off `57 passed; 0 failed` (off: the two reflection tests print NOT EXERCISED; the seven older programs give the same DXIL sizes on and off); victory-gpu `rtreflect:: reflection:: ambient:: rtbind:: rtcompare::`: `35 passed; 0 failed`. With the switch on, the pin `a_missing_output_is_refused_on_the_real_program` (a) still refuses 3592426e / b58eb3ca without their loop proofs, but by a later check than "live out" (rule 2 lets the lane check pass); the test accepts either reason only when the switch is set.
