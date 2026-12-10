# RT-CUBES-1: the character "cubes" (block light) and the road to CNF-equivalent ray tracing

2026-12-06, Opus 5.5 (architecture / difficult implementation). Worktree
`W\build-rt-cubes`, branch `max/rt-cubes` off local `integration` ca38679d9. No game launched.
Labels: MEASURED (log line or count) / CODE (file:line in build-rt-cubes) / KIT / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Re-weighted twice by MAX during the task: (1) the user's "we run with no RT, but RT is the default, and cnf fixed it, we need
that" makes the CNF route the TARGET; (2) the user's sign-off S1-S3 (experimental only, HOST-RT-1.md sec. 7a, conditions
C1-C3). So the diagnosis is short; the effort went into the step list and step 1.

Sources: notes graph (graphify-notes: STAIRCASE-1 / cubes history, board lines 11-27..12-06), the archive board, HOST-RT-1 /
STAIRCASE-1 / STAIRCASE-2 notes, the eye run's victory.log + env.txt, run 032108's log (shader lines), our code (read by hand in
the worktree: the code graph is a snapshot and every cited line was read in the worktree; graphify-code was connected but the
sites I needed were found faster by name), CNF read-only (`W\ref\cnf-20261205` f209756). Kit graph: NOT used. The kit says
what the title may rely on for structures (HOST-RT-1 sec. 1 already records it) and says nothing about why our stand-ins give
blocks. Exa: NOT used (no driver / D3D12 question came up).

## 1. Cause, for today's default (FAST / eye profile, builder off)

| # | statement | label |
|---|---|---|
| 1 | The eye run 101620 has no `VICTORY_BVH_BUILDER` and no `VICTORY_BVH_NO_HIT` (switch list, log line 8); it has `VICTORY_UNIFIED_BACK=1`, `VICTORY_REFLECTION=miss`, `VICTORY_AMBIENT=0.8`, `AMBIENT_HUE=1`. Exe b95f76714 (identity line). | MEASURED |
| 2 | With neither set, node tests read the title's structure memory: `parse_no_hit` is false without the builder (pipeline.rs:474-479), `structures_walked()` = true (pipeline.rs:599-601), the host word `USER_STRUCTURES` = 1 (draw.rs:2135-2137), and the walk then reads nodes from title memory (intersect.rs:140-146, 160-200). | CODE |
| 3 | The builder's compute stages are dropped (`BuilderOff`, draw.rs ~4460-4473) and its DLL still gets every CPU call, so the structure addresses hold whatever is there: zeroes of a fresh allocation, bytes of earlier objects in reused memory, or the PACKED bytes of streamed ("dehydrated") structures, because the rehydrate is also a builder GPU pass. A page the host has no copy of reads as zeroes (intersect.rs:242-245). | CODE (which of the three dominates: GUESS) |
| 4 | Every `CS_RaytracingResolve` pipeline is still left out without the builder (make.rs:88-105, unless `VICTORY_RT_RESOLVE=1`). Hits are therefore never shaded, and the probe chain reads whatever its hit slots held (the STAIRCASE-1 chain). Count today: NOT measured. The eye run had no `DROP_REASONS`. It logs 44-130 dropped draws/dispatches "without a host pipeline" and 45-565 indirect ones per frame, reasons not split. Sibling runs of 11-30/12-01 had 650-660/frame for this reason. | CODE; count U_Lim (needs `VICTORY_DROP_REASONS=1`) |
| 5 | Which trace programs run in this configuration, MEASURED in run 032108 (builder off; it logs shader lines; the eye run's log filter hides them): 14 of CNF's 64 get a host pipeline. Seven are exactly CNF's site-table programs: f607780a IrradianceCache_ShadowTrace, 0873f80d RaytraceShadows_Mixed, 32ed072b LaserLightShadow, 36f04a4e GatherAlphaVBuffer, 3592426e Primary_GatherVBuffer, b58eb3ca probe gather, f22a76fc ScreenProbes_TraceRays. The other seven are CNF whole-file programs: 559d9f01 TraceShadowRays_Checkerboard, 6d7fe774 RaytraceVBuffer, distant shadows 17829ac7 / a1b20bc4 / afeea48b / e8c96235, caf96a32 CollisionRaytraced. Dispatches per frame: NOT measured. The step-1 count line below gives them. | MEASURED (032108), counts U_Lim |
| 6 | Why blocks on the character: probes at 16 px (80x45, ActivateProbes 16x16) near the player trace short rays. Over garbage nodes they get "hits" at short t, the resolve that would shade them is left out, and Inject takes stale slot radiance. The ambient stand-in passes it (raise window 1x-4x, tame without a floor: STAIRCASE-1 sec. 2). Depth-edge tiles fall back to one probe, so a whole 16-px tile shows (24 px at 1080p). | CODE (STAIRCASE-1), GUESS for the probe placement |
| 7 | CONFIRMED by the user's eye at 21:0x, run 101620: `bvh_no_hit=1` live removed the blocks. (The 11-29 test "no_hit = no change" was another symptom, the f133e35e tile stairs, judged on another session.) | MEASURED (eye) |
| 8 | Why it is intermittent: what sits at the structure addresses depends on allocation reuse, streaming (dehydrated bytes) and which pages the host holds copies of at that moment (all three change per session and per load). The probe temporal history smooths open areas but not depth-edge tiles. Not memory pressure (5.4-5.6 GB free, user). | GUESS (consistent with every observation; no capture) |
| 9 | Why no-hit darkens the face: with every ray a miss, the gathers and probes see sky / miss radiance and no occlusion, and the reflection stand-in is `miss`. The dark spots are not explained. Candidates: the tamed ambient clamp `min(was, found)` with no floor (ambient.rs), or the miss path of the V-buffer / reflection on skin. | GUESS / U_Lim (a capture at the face would decide; not worth building on: no-hit is not light) |

## 2. Route table (target = CNF route, per the user)

| route | what the title sees (contract) | cost (label) | limits |
|---|---|---|---|
| (a) `VICTORY_BVH_BUILDER=1` console builder | RT SILENT; builder bytes land in title memory as on the console. Turns `unified_back` to 0 (memclass.rs:328-348) and makes the ~1000 resolve pipelines (cold compile burst). | RT1b 11-26: prep +18 ms (46.9 vs 28.9), -30% fps (MEASURED then, old code; today U_Lim) + FAST's unified_back loss (U_Lim) | Known RT1b faults: face streaks, water/cloud after relaunch (MEASURED 11-26). Removing the blocks today: U_Lim. A run must look at: the `ray-tracing structure builder runs` line, the `unified_back is held at 0` line, the face at the helipad (-906, 63) with the blocks / no blocks, prep ms vs FAST. |
| (b) no-hit made correct | A miss is sky light; the title's non-RT light term is chosen by the title's settings, not per ray. | — | I_Lim: a miss cannot become the title's non-RT term per ray (the title has no such fallback in the RT programs: CODE-level GUESS from CNF's headers). NOT built: not "clearly better than no-hit". A cheaper test that could be: the title's own RT setting off (if the Series S profile exposes one): run-only, U_Lim. |
| (c) resolve on (`VICTORY_RT_RESOLVE=1`) without structures | Resolve shades garbage hits: worse, not better. | compile burst | Only meaningful once hits are real (step S6 below). |
| (d) **CNF host RT** (target) | S1-S3 SIGNED for experiments (sec. 7a, C1-C3); default OFF; console path stays as reference. | host builds (stage 2 shadow run is in MAX's batch 3 now) + RayQuery cost vs emulated walks (EXA 2-3x for HW vs emulation: HOST-RT-1). In FAST the console builder is already off, so host RT adds host builds and replaces garbage walks; it does NOT need `unified_back` 0 (memclass holds it only under `VICTORY_BVH_BUILDER=1`). | Ordered steps below; I_Lim throughout, nothing H_Lim. |

## 3. What CNF does that we lack, and the ordered steps (sizes are GUESSES in changed lines)

CNF = (i) 4 builder import hooks + 2 title-offset detours (alloc / free, structure memory in its own buffers); (ii) host
BLAS / TLAS builds, with instances translated on the GPU (`INSTANCES`) and a positions pool per BLAS; (iii) 7 programs whose
walks are replaced at DECODE time by host ray queries (`sites.rs` + `sites/table.rs`, 4.7k lines, checked against the code
before anything is replaced); (iv) 85 whole-program replacements compiled from HLSL (`shaders/replace`, 64 trace incl. the 7 + 21 non-RT,
.views / .interface beside them) swapped in for the translation's DXIL with the PSV0 bindings checked (`shader_replace.rs`);
(v) the structure SRVs bound at t248-t251 space1 with a `USER_RTAS` word, plus counters at u252 in diagnostics builds.
No settings or driver steps are needed for RT itself (README: RT default on; HOST-RT-1 sec. 8 lists the driver-profile steps
as NOT taken).

Ours today: (i) by import name, no offsets (stage 1 count, BUILT); (ii) stage 2 shadow (BUILT, never run before today's
batch 3), with instances read on the CPU at the call (P1-5, HOST-RT-3 is fixing it); (iii) the table and the census: THIS
TASK, step S0; (iv) NOT portable as files. Our root layout diverged from CNF's: our slot 252 is `SLOT_TABLE_STRIDES`,
CNF's is `SLOT_TABLES` (table lists) with `SLOT_SHIFTS` 253; our user word 0x104 is `USER_ROOT_ADDRESS`, CNF's is
`USER_GROUP_BASE`. A CNF `.dxil` would read the wrong things (CODE: shader.rs of both trees). (v) none.

| step | what | owner / seam | size | title-visible / C1-C3 |
|---|---|---|---|---|
| S0 | CNF site table + census + `VICTORY_RT_SITES=count` (per frame: walker dispatches by located / refused / not listed, per program) | **RT-CUBES-1, BUILT** | ~800 + 1.6k table data | nothing (count only) |
| S1 | P1-5: instances and transforms read at execution (GPU instance pass), records in run order | HOST-RT-3 (hostrt) | ~600 (their estimate in HOST-RT-1 sec. 6) | C1 (lifetime, order) |
| S2 | Binding: per dispatch of a located program, the title's structure view (the site's `view` load: descriptor at table + offset) -> `Records` (exact title address) -> host TLAS SRV at a reserved slot (t248-t251 space1 as CNF does, or our own) + a `USER_RTAS`-style word; a miss = null SRV = counted refusal (R6) | RT-CUBES (draw.rs / descriptor) + HOST-RT-3's `Records` lookup (read-only seam; ask on the board) | ~500 | C1: every consumer resolves through the record or is counted |
| S3 | Translator: CNF's substitution for the 7 table programs (check 4 EXEC at X, the lane checks, memory_check, bodies; synthetic instructions; lowering to DXIL RayQuery: allocate / TraceRayInline / Proceed / candidate getters / CommitNonOpaqueTriangleHit / committed getters). Our DXIL emitter has no RayQuery ops today (U_Lim on the exact size). Must key the cache only for listed programs and only when on, so that off stays cache-identical. | RT-CUBES (victory-shader; re-keys translations when on) | ~3-4k ported + ~400 DXIL ops | S3 / C3: the 4 character-light programs are order-VISIBLE (any-hit bodies, below) |
| S4 | compare:<family> on the 7: the console walk vs the query on the same rays. Needs the console builder for the reference (`VICTORY_BVH_BUILDER=1` in the compare run only) | HOST-RT-3 (compare mode) + S3 | ~400 | C3 judged on committed results |
| S5 | host:<family> for the 7 = what lights the character (screen probes, gathers, irradiance cache) + the scene shadows (0873f80d) | both | ~200 (switch plumbing) | default OFF until visual + correctness + ms are shown |
| S6 | Resolve on when the walkers are served: `left_out` keeps `CS_RaytracingResolve` out only while no host RT serves the hits (make.rs:93-105) | RT-CUBES | ~30 + a cold compile burst (~1000 pipelines; I_Lim: compile time, warm cache after) | none |
| S7 | Per-program no-hit: walkers NOT served (the 7 whole-file programs while unported) keep `USER_STRUCTURES` 0, so they cannot read garbage while the 7 table programs read host structures | RT-CUBES (draw.rs host word per program) | ~80 | removes the garbage-hit class for the rest |
| S8 | The 7 whole-file programs that run in FAST (559d9f01, 6d7fe774, 4 distant shadows, caf96a32): either new site-table entries for our translator (per-program disassembly work, as CNF did for 7) or their HLSL rebound to our layout | later | ~2-4k HLSL each, or ~200 table lines each | collision caf96a32 exact (C3) |

Character light needs S1 S2 S3 S5 S6 (+ S7 for the rest). It does NOT need the console builder, S8, or `unified_back` 0.

### Traversal order visible to the program (C3), per family
From the table (`order()`, CODE: the flags, outputs, loads and bodies of each site):
- **Blind**: f607780a IrradianceCache_ShadowTrace and 0873f80d RaytraceShadows_Mixed. They accept the first hit (force opaque) and read only whether a pointer was committed.
- **Ties**: 32ed072b LaserLightShadow (closest hit, force opaque, no body).
- **Visible** (any-hit bodies: title code per non-opaque candidate, force non-opaque, closest hit): 36f04a4e GatherAlphaVBuffer (4 sites), 3592426e (8), b58eb3ca (8), f22a76fc ScreenProbes (5). This is the family that lights the character. CNF's body checks (not ported yet: no output, no LDS, no cross-lane in a body, commit by a decision register) would make each body pure. With pure bodies and a closest-hit commit, order matters only through equal-t ties. Until S3 ports those checks and S4 compares committed results, they stay marked Visible.
- Whole-file families (not in the table; GUESS from names): checkerboard / distant shadows Blind or Ties; V-buffer 6d7fe774 Ties, Visible if alpha-tested; collision caf96a32 must be exact.

## 4. Step S0 built: `VICTORY_RT_SITES=count` (default off)

- `crates/victory-gpu/src/rtsites/table.rs`: CNF's `sites/table.rs` verbatim (7 programs, 31 sites, 25 bodies) under a
  credit header (larp (CNF), GPL-3.0-or-later, f209756, author gamingwithhomie).
- `crates/victory-gpu/src/rtsites/sites.rs`: the site types (CNF `Meaning`, `Field`, `Commit`, `Body`, `Tmin`, `Site`) and
  CNF `check_site` checks 1-3 (one entry and exit; exactly the listed node tests in the listed form; the ray and t-min
  registers; no store, export or LDS atomic in the walk). `census()` returns NoWalk / NotListed / Located / Refused{site,
  reason}. `order()` gives the C3 marking. It sits in victory-gpu and not in the translator because any file under
  `victory-shader/src` re-keys every cached translation (victory-gpu build.rs:36-46). Nothing here translates.
- `crates/victory-gpu/src/rtsites.rs`: the switch (`count` or `1`), the census taken at translation (pipeline.rs, container
  at hand, compute only), and the count at both recorded-dispatch sites (direct and indirect kind 2, draw.rs, after the
  host pipeline and the cascade skip). Candidates are counted independently of the census: a dispatch whose translation asks
  the `USER_STRUCTURES` word. Each candidate lands in one bucket (located, not listed, refused by reason, no census, census
  no walk). The line every 120 frames gives `looked`, `walkers = buckets`, `unaccounted` and a per-program rate with its
  bucket. `looked 0` = NO OBSERVATION; `walkers 0` with looked > 0 = no walker dispatched. A once-per-program line
  `trace sites: a structure walker translated` gives the census and the order marking.
- Off: one relaxed `OnceLock` read per recorded compute dispatch and per frame; no translation, binding or cache change.
- Tests (own modules only): see the commit / WORKBOARD line for the result as run.
- Restart fix (2026-12-06 ~11:3x): the uncommitted port sliced the ray registers `regs[node+1..node+8]`; CNF takes
  `regs[node..node+7]` (t max, origin, direction; CNF sites.rs:1417). As left, every real program would have been
  refused `registers`. The positive control `a_walk_where_listed_is_located` failed on it and passes after the fix.
- COMMITTED 5b822a1a9 on max/rt-cubes together with step 2 (shared hunks); `cargo test -p victory-gpu --lib --
  rtsites:: progreplace::` = 15 passed (targeted, not check.py); queued on the merge train.

## 5. What a game run must look at (MAX; one launch, any FAST arm, add `VICTORY_RT_SITES=count`)
- The `trace sites: a structure walker translated` lines. Expect the 7 table programs `Located` (if any is `Refused`, the
  reason names the check: our decoder vs CNF's on the same code) and the whole-file ones `NotListed`.
- The per-frame line: walker dispatches per frame by program at the helipad with the player in view (this answers "how
  many dispatches/frame" in sec. 1), `unaccounted 0`.
- Cheap to add in the same launch: `VICTORY_DROP_REASONS=1`, for the left-out resolve count per frame today (sec. 1 row 4).
- Also in the same launch (step 2 / the 1f1fbd86 port): `VICTORY_SHADER_SAVE=<dir> VICTORY_SHADER_SAVE_ONLY=1f1fbd86759b3da2`
  (our translation of the decal program, needed for the port), and as the mechanism's real negative control
  `VICTORY_PROGRAM_REPLACE=1f1fbd86759b3da2 VICTORY_PROGRAM_REPLACE_DIR=W\cnf-rig\shader-replace` (CNF's file there has no
  `.layout`): expect `file refused ... reason=layout`, then `program replace per frame: dispatches N = replaced 0 + refused
  N (layout=N) ...; unaccounted 0` with 1f1fbd86 dispatched each frame. That run changes nothing title-visible (refused =
  the translation runs).
- Lock note: at 11:26-11:36 the lock showed 0/8 slots used with eight waiters and granted none for ~10 min
  ("granted at its next poll"); it then resumed. Reported, not investigated.

## 4b. Step 2 built (restart, 2026-12-06): `VICTORY_PROGRAM_REPLACE=<hash>,...` (default empty = off)

The ONE program-replacement mechanism (host-RT trace programs and hot non-RT programs alike), independent of
`VICTORY_HOST_RT`; no existing mode or profile sets it. `crates/victory-gpu/src/progreplace.rs`, design after CNF
`shader_replace.rs` (credit larp (CNF)): only the code is swapped, the translation's `HostShader` interface is kept, the
shader cache never holds a replacement (applied in `Shader::translated` after the cache read and after
`VICTORY_SHADER_SAVE`, so a save keeps the translation). The PSO library name hashes the code bytes (library.rs:621), so
a replaced program never loads the translation's cached pipeline or the reverse (CODE).
- Folder `VICTORY_PROGRAM_REPLACE_DIR`, else `program-replace` beside the exe; files `<hash>.compute.dxil` +
  `<hash>.compute.layout`. Compute only for now.
- Refusal reasons (each counted, each with a must-fail test): `layout` (no `.layout` naming `victory-root-layout 1`:
  a register check alone would PASS a CNF file whose t252 means table lists where ours means table strides, and our
  tables are heap byte offsets with no list or shift buffer: CODE, shader.rs / emit mod.rs vs CNF shader_replace.rs),
  `unsigned` (zero digest), `file`, `stage`, `bindings` (PSV0 register not declared by the translation), `threads`
  (PSV0 group != the translation's), `wave` (a required wave size != the translation's).
- Per-frame line every 120 frames: `program replace per frame (...): dispatches = replaced + refused (by reason) + not
  offered + not translated yet; unaccounted N; by program hash:rate[status]`. `listed 0` = switch empty; `candidates 0`
  with programs listed = none dispatched (hook at both recorded-dispatch sites, direct and indirect kind 2).
- Reference arm: the switch off, or the hash left out of the list = the translation, byte-identical.
- NOT BUILT: the output compare on sampled frames (1f1fbd86 writes title-visible results: the tile list word -1 and
  the four mask words; equality must be checked, not assumed). Design for it: on a sampled frame, snapshot the two
  written ranges, run the translation, copy its results, restore, run the replacement, compare on the card, count
  equal / differ per dispatch. Needs both pipelines alive (the mechanism keeps only one today). No default before it.
- 1f1fbd86 as first program: the only compiled file on disk (`W\cnf-rig\shader-replace\1f1fbd86759b3da2.compute.dxil`)
  is CNF's, written for CNF's layout: the mechanism REFUSES it (`layout`), which is correct and is the run's real-world
  negative control. Our own file needs CNF's HLSL (`shaders\replace\1f1fbd86759b3da2.compute.hlsl`, 437 lines) rebound:
  `table_entry(t,b)` -> heap index `(t + b) >> 5` (no t252 list), shifts 0 (no t253; our raw views start at the console
  base), the null-slot clamps to our heap cap, and every heap view typed as OUR translation types it (raw / structured /
  typed, emit mod.rs header). The typing must be read from our translation of this program, which no file holds yet:
  a run with `VICTORY_SHADER_SAVE=<dir> VICTORY_SHADER_SAVE_ONLY=1f1fbd86759b3da2` gives the `.cdxil` and `.dxil`
  (I_Lim: one launch; then the port, dxc 10.0.26100 `-T cs_6_6`, and the `.layout` file).

## 4c. Steps S2 + S3 built (restart 2, 2026-12-06 ~12:3x-12:5x): `VICTORY_RT_SITES=host` (default off)

Commit **ab278003c** on max/rt-cubes (queued on the train; 6afbff283 = S0 + step 2 + integration 2c0d45fe9 is already
merged, its first queue entry having been lost by the train tool). Sources: CNF read-only (f209756), our code read in the
worktree (graph snapshot older than these sites), Exa (DXR functional spec v1.46+: a GPU VA of 0 for an acceleration-structure
root SRV is defined and forces a miss; EXA, NOT seen on our driver). Kit graph not used: RT is SILENT in docs\contracts
(HOST-RT-1 sec. 1) and nothing here changes title-visible behaviour while the switch is off.
- **S3 (victory-shader)**: CNF's `emit/sites.rs` + `sites/table.rs` + `emit/rayquery.rs` ported (larp (CNF), GPL-3.0-or-later,
  author gamingwithhomie), with `ir::rebuilt` / `ir::inst_of` and four `Bools` helpers. With `=host`, a listed program
  whose code passes every CNF check (one entry/exit, listed node tests, EXEC kept, lane checks, memory check, body checks)
  translates with synthetic instructions lowered to DXIL RayQuery ops; any failed check keeps the walks. Each program gets
  one stderr line `RT-HOST <hash>: N sites as host ray queries ...` or `... translated with its walks: <check>`.
  Ours vs CNF: `USER_RTAS` 0x110..0x113 (CNF 0x105 collides with our USER_ROOT_ADDRESS+1), structures `t248..t251 space1`,
  NO counters buffer (`counted()` false: CNF's u252 is our SLOT_TABLE_STRIDES). Cache: a listed program's key takes the
  switch (off / unlisted keep theirs). Any victory-shader source change re-keys the whole translation cache once (build.rs).
- **S2 (victory-gpu `rtbind`)**: at each bind of `t<248+k>`: the `USER_RTAS+k` word's (slot, dword) -> the title view's
  address -> HOST-RT-3's record (`recorded_lookup`, new 3-line read-only accessor in hostrt/build.rs, then `run_lookup`) ->
  its buffer, kept (resource + bottom levels' resources + the record Arc via `HostList::hold_rt`) until the list resets;
  otherwise 0 (NULL structure = misses). Root signature: t248..251 stay root SRVs (pipeline/host.rs `ours`).
  Line every 120 frames: `host ray queries per frame (...): structure binds B = recorded + run order + no word + no view +
  no record + not top + suspect; unaccounted N; by program hash:binds/bound`. `binds 0` = NO OBSERVATION.
- C1: a substituted walk reads no console structure bytes; every bind resolves through the host record or is counted.
  KNOWN GAP (I_Lim): the record is looked up at the dispatch's RECORDING; a top level rebuilt at the same address by a list
  submitted between our recording and our run is not the one bound. Smallest fix: a descriptor written at the submission.
  C3: the 4 Visible-order programs (36f04a4e, 3592426e, b58eb3ca, f22a76fc) run CNF's body checks (pure bodies, commit by a
  decision register): committed results equal up to equal-t ties; NOT compared on our card (S4 = HOST-RT-3 compare mode).
- Tests (targeted, lock; NOT check.py): victory-shader `emit::sites::` 5/0 (switch host-only, cache key only on+listed,
  table = CNF's 7 and slots/words clear of ours, synthetic marker round-trip with must-fail plain nop, a node-test program
  under every listed hash is REFUSED and never substituted), `emit::intersect_tests::` 7/0; victory-gpu `rtbind:: rtsites::
  progreplace:: shader_cache:: hostrt::` 58/0 (rtbind: outcome per case, only found top levels bind, line accounts, must-fail
  unaccounted). `cargo check --release -p victory -p mangrove` OK. No mutation round beyond the must-fail cases.

### What a run must read (MAX; one launch; FAST + `VICTORY_HOST_RT=shadow VICTORY_RT_SITES=host`, helipad, player in view)
1. stderr/log `RT-HOST <hash>:` lines for the 7: `N sites as host ray queries` = S3 executes; `translated with its walks:
   <check>` names the check our decoder fails (compare with the `trace sites` census line, also on with =host).
2. Pipeline creation of those programs (a DXIL / PSO failure would show as the program dropped "without a host pipeline").
3. `host ray queries per frame` line: binds > 0, `recorded`/`run order` > 0 (host TLAS found), `no record` = host RT not
   built for that view (is HOST_RT=shadow building top levels at those addresses?), unaccounted 0.
4. The `host ray tracing (shadow)` line as in run 121649 (top levels built per frame).
5. Picture: the character's block light at the helipad vs run 101620 (the cubes) - the user's eye. Resolve stays left out
   (S6 not built): hits are not shaded by CS_RaytracingResolve yet, so expect occlusion/shadow terms right, GI hits unshaded.
Not with BVH_BUILDER=1 (not needed; it holds unified_back 0).

## 6. Not verified
- No game run of anything here. Row 5's set is from run 032108, not the eye run; per-frame counts are unknown.
- The census on the real containers: the tests use a built walk loop (positive) and wrong-fact variants (must fail). Whether
  our decoder's blocks / offsets match CNF's for the 7 programs is exactly what the first run shows.
- Cause rows 3, 8, 9 are GUESSES; no frame capture was made.
- S1-S8 sizes are guesses; S3's DXIL RayQuery emission in our bitcode writer is U_Lim.
- S2/S3 (ab278003c): no run. Whether our decoder's blocks/offsets meet CNF's checks on the 7 real programs; whether the
  RayQuery DXIL validates and makes pipelines on our driver; whether HOST_RT=shadow has a top level at each traced view's
  address; the NULL-structure miss on our driver (EXA only); traversal-order equality (C3) and the recording-time lookup gap.
- The "~150 ms non-card time per frame" of the console builder path (brief): NOT investigated in this restart.

## 7. RT-CUBES-2 (2026-12-06 14:0x-15:1x, Fable 5.2; no game run by this task)

Branch `max/rt-cubes` cb716f820 (worktree `build-rt-cubes`; integration 7d817252e merged in; QUEUED on the merge train).
Commits: eb40049d6 (7.1), 79aad2b8f (7.2 + build preference + line fields), cb716f820 (card times watch). Labels: KIT / MEASURED / CODE / EXA / GUESS;
limits H_Lim / I_Lim / U_Lim. Sources: Exa (DXR build and ray flags, below); the code graph (`graphify explain`, snapshot
`graph.json.bak-20261206-1331`: the current `graph.json` is ABSENT since the 13:31 rebuild, told on the board) for callers of the
loop prover; the larp (CNF) clone `ref\cnf-20261205` f209756; the title's own containers of the 7 programs (scratchpad only, never
in the repo). Kit: not used, on purpose: nothing here changes what the title can see beyond S3's signed-off query results (the kit
is silent on the walk's representation, sec. 4c); the notes graph was not searched again (RT-CUBES-1's sections above are the topic).

### 7.1 Item 1: programs 3592426e3e9142d8 and b58eb3ca6ee46427 kept their walks: FIXED (offline), commit eb40049d6
- There was no silent seventh program: run 20261206-132219 (and 142523, exe 7d817252e) printed TWO refusals: `3592426e...: site 0
  (E 0xe60): live out: V(33)` and `b58eb3ca...: site 1 (E 0x1b38): live out: V(20)`. 5 of 7 ran host queries (MEASURED, log).
- Cause (MEASURED offline on the two containers under the run's shader switches, `VICTORY_WAVE_SCC` unset as in the game):
  the register is not an output of the walk. It is written anew after the walk (0x71c8 `v_lshlrev_b32 v33, 5, v28`) and read by the
  first-lane read of a per-lane texture loop (0x71d0 `v_readfirstlane_b32 s12, v33`; for b58eb3ca 0x6a88 on v20). Check 4 counts a
  first-lane read as a read of ALL lanes that no later write ends, unless resource tracking proved the loop per lane. In these two
  programs NONE of the table-offset loops was proven (32 in 3592426e, reason SELECT): the lane-condition search ran out of its
  65,536-split budget on the program's reach (per-lane conditions of a long program) and then answers "may meet", even for a mask
  against itself. So the walk's own write of the register stayed "live" at X. I_Lim (search budget), not a property of the program.
- Fix: inside the substitution only (`sites::substituted`, `sites::translated`), the loop proof asks the loop's own masks first,
  without the block's reach (if two masks cannot meet without the reach they cannot meet with it; the full question is still asked
  whenever the local one can meet). Check 4 itself is unchanged, and nothing changes for a program translated with its walks.
- The protecting check still refuses (must-fail, on the real containers): 32ed072b with its output v4 taken off the list is refused
  `live out: V(4)`; without the new scope both programs are refused exactly as in the run.
- Result (MEASURED offline, test `emit::sites::`, game switches): all 7 plan and apply, 2+3+1+4+8+8+5 = 31 sites, and translate to
  DXIL with queries: f607780a 6,256 bytes (29,468 with walks), 0873f80d 10,388 (45,516), 32ed072b 4,004 (20,128), 36f04a4e 23,972
  (80,688), 3592426e 54,480 (178,864), b58eb3ca 49,868 (172,596), f22a76fc 26,872 (94,856).
- NOT verified: DXIL validation and pipeline creation of the two new programs on the driver; the picture; `VICTORY_WAVE_SCC=1`
  (the crate's test default): there 4 programs are refused for real per-lane reads (36f04a4e V(37), 3592426e V(43).., b58eb3ca
  V(47).., f22a76fc V(46)..), so RT_SITES=host and WAVE_SCC=1 do not go together yet (I_Lim).
- Cache: victory-shader sources changed, so the translation cache re-keys once (cold compile on the first launch of the new exe);
  the 7 listed programs under the switch take the key `RT-SITES-HOST-2` (the 5 already substituted may translate differently too:
  more of their loops are proven per lane now).
- Title-visible: nothing new. S3's sign-off covers it (query results in place of the walk's: SILENT in docs\contracts; conditions
  C1-C3 of HOST-RT-1 sec. 7a unchanged). Off (unset / count / 1): proofs, translations and keys as before.

### 7.2 Item 2: the shadow line of run 132219, number by number (120 frames, steady, helipad)
`1328 asks (1327 build descs, 1 rehydrate descs, 0 copies), 1320 host builds ... 8 refused`: 11.07 asks a frame, 11.00 built.
- `bottom full 0.26 / update 5.74` and `updates in place 5.74`: the animated bottom levels, refit in place every frame (CODE).
  `top full 5.00 / update 0.00`: the title rebuilds its 5 top levels every frame. 600 top levels = 5 x 120.
- `triangles 18290, instances 1907`: per frame, in what was built that frame (not the scene's size).
- `counted on the card for 600 top levels: naming no host structure 687.4 / null 0.0 per frame (1 still waiting ...)`: our
  instance pass looks every instance's bottom-level address up in the table of host records and counts the misses on the card;
  687.4 of 1907 instances a frame (36 %) name a bottom level we never built: those instances are inactive in the host top level
  (rays pass through them). null 0.0 = no instance with a zero address. "1 still waiting" = the last list's count was not read
  back when the line was printed. Not an accounting gap; a REAL gap in what the host structures hold.
- Which bottom levels: the streamed world's. MEASURED in the load windows of the same run: 784 / 9 / 212 / 1467 / 489 / 26 rehydrate
  descriptions, `rehydrates built 0.00` and `quantised positions 0.00` in every window, 864 / 25 / 260 / 1788 / 988 / 72 refused, all
  `format`. CODE: the only `format` exit a rehydrate with readable formats reaches is "packed indices (53) AND quantised
  positions (16) in one geometry" (one decode per geometry; the other form was refused). Since no quantised position was ever
  decoded, every format-16 geometry came with packed indices. (Inference from CODE + MEASURED counts; the new census names the
  pairs, so the next run confirms or denies it.)
- `refused: ... format 0.07`: the 8 of the steady window (8 / 120), same exit, on build descriptions.
- `decoded geometries: packed indices 29.00`: per frame, geometries with packed indices and plain positions.
- `copy path: copies read 79.13 ... refresh asked 0.554 MB`: inputs taken from the copy path's copies (none made by us).
- `record extent: console size 11.00`, `buffers made 0.00 / reused 5.26`, `records live 482 in 482 buffers, 51.8 MB`,
  `ended: ... replaced 11.00`: 482 host structures, 51.8 MB, steady (no growth in this window).
- `our CPU ms: at the call 0.077, recording 4.079`: per frame. 4.08 ms of CPU a frame on the thread that records the title's
  lists, for 11 jobs. CODE: every recording makes fresh committed buffers (scratch, decoded inputs, one instance table per top
  level, instance counts). GUESS: that is most of the 4 ms. The line now says it (`of it making N card buffers a frame X`).
- Card: kind `host ray tracing (shadow)` 0.21-0.22 ms a frame (decode + builds), MEASURED.

Fix (victory-gpu `hostrt/build.rs`, commit 79aad2b8f): a geometry with both forms gets BOTH
decode passes (positions into one range of the decoded buffer, indices into another; ported from larp (CNF) `rt.rs` `geometry`,
GPL-3.0-or-later, f209756, author gamingwithhomie). `VICTORY_HOST_RT_BOTH_FORMS=0` refuses them as before (one exe, two arms).
New in the line: `(both forms in one geometry N)`, and after the line `geometries refused as format in this window, by console
formats: index I / vertex V: N` (absent when none). Title-visible: nothing (host structures only; the console's bytes and sizes are
not made from them).
CONSEQUENCE (must be read with every number so far): the +3 ms, the frame +0.8 ms and the picture of run 132219 are of a host
scene WITHOUT the streamed world (36 % of the instances). With it: more host builds during load, more host memory (U_Lim how much;
the line's `records live ... MB` is the number; the game leaves 1.2-1.9 GB free), and rays that now hit the world (query cost up or
down: U_Lim).

### 7.3 Item 4: the +3 ms of card time
MEASURED (card-times lines): card busy 19.1 ms (run 114430 rankA, exe 658d2123e, no host RT) vs 22.1-22.2 (run 132219, shadow +
sites). Title dispatches 10.1 -> 13.1-13.2 ms. The difference is in two programs that are NOT ray programs:
`1f1fbd86759b3da2` (larp's name: ProjDecalReduceClassification_Scalarized) 2.14-2.16 ms, absent from rankA's top ten (< 0.23 ms
there), and `8bbcbda6008eaa37` (Gather_Classified_2) 0.86-0.93 ms; `c7feccae` 0.39 gives way to `c4183d3c` 0.38. But NATIVE-RANK-1
measured 1f1fbd86 at 2.18-2.29 ms with NO host RT. So the same program costs 2.2 ms or < 0.23 ms in two launches without host RT:
the +3 ms is NOT established as a cost of host RT (U_Lim: scene / state / exe differ between the launches).
No substituted program is in the top ten of run 132219: each < 0.27 ms, the five together <= 1.35 ms (upper bound). For
comparison the console walks under the builder (run 121649): b58eb3ca 0.67, f22a76fc 0.60, 3592426e 0.50, 36f04a4e 0.47 ms.
The host builds themselves: 0.21-0.22 ms card. So on the card, host RT as run cost at most ~1.6 ms, of a scene without the world.
New: `VICTORY_CARD_TIMES_WATCH=<parts of names>` (with `VICTORY_CARD_TIMES=1`): the ms of each watched kind whatever its rank,
`NOT SEEN` where none ran (never 0). It answers "where does it go" in one launch.

Reductions, cheapest first:
| reduction | label | state |
|---|---|---|
| Top levels and never-updated bottom levels built PREFER_FAST_TRACE | EXA (vendor best practices: top level = fast trace, rebuilt each frame; static bottom = fast trace, built once, 2-3x slower build; dynamic bottom = fast build + refit) | BUILT: `VICTORY_HOST_RT_BUILD=trace` (default `title` = the title's flags). Updatable bottom levels and every update keep their flags. Gain GUESS <= 0.1 ms at today's < 1.35 ms of queries; the build side pays (5 top levels a frame). |
| Opaque flags | CODE: the 6 body-less sites already trace FORCE_OPAQUE (5 of them ACCEPT_FIRST_HIT): nothing left. 21 sites trace FORCE_NON_OPAQUE because the title's body decides every candidate; 4 sites cull back faces only | no change possible without reading what the body's record says per geometry (U_Lim); marking geometry opaque blind would change committed hits (C3) |
| Any-hit avoidance | same: the candidate body IS the title's any-hit code | I_Lim: per-geometry opaque bit from the title's record, needs the compare stage first |
| Culling flags, instance masks | CODE: the title's own constants per site (masks 0x40 / 0x48 / 0x58 / 0x80 / 0xd5 / 0xda / 0xff) are passed as the query's template flags and mask already | nothing to add; `SKIP_PROCEDURAL_PRIMITIVES` (host structures hold triangles only) is a GUESS of a few % of < 1.35 ms: not built |
| Refit vs rebuild | MEASURED: bottom levels refit in place (5.74 of 6.00 a frame); top levels full (5.00), which is what EXA recommends | none |
| Compaction | EXA: saves memory, not ms. CODE: compaction is done as a clone | not built; becomes relevant for MEMORY once the world's bottom levels build (7.2) |
| Recording CPU 4.08 ms a frame | CODE + GUESS: fresh committed buffers per recording | counter built (`making N card buffers a frame X`); if X is most of it: pool the transient buffers (next task, GUESS -3 ms CPU on the recording thread, frame gain unknown) |
Expected card ms after the reductions: no measurable change from the switches built (GUESS <= 0.1 ms); the big unknown is the
world entering the host scene (7.2), direction not known.

### 7.4 Item 3: S4 compare stage: NOT BUILT (status, design, what must be waived)
Not built in this task. Reason (I_Lim, size): it needs (a) a translator mode that keeps the walk AND runs the query on the same
rays: ray inputs saved at E in spare registers, the query emitted at X into spare registers, hit / t compared with the walk's
outputs, counts added to a root buffer `u247` (`SLOT_RT_COUNTS`; larp's `body_count` / `body_sample` emitters are ported but
`sites::counted()` is false and nothing binds the buffer); (b) on the card side the buffer, its bind per program, a read-back and
a line with `unaccounted`; (c) for the 25 body sites of the 4 "Visible" programs a renamed second copy of the candidate body
(the body's registers are the walk's). Order to build: the 6 body-less sites first (f607780a 2, 0873f80d 3, 32ed072b 1: hit /
no hit and t only), positive control = the same compare with the query's instance mask flipped (must count > 0), then the body
sites. Recommended as its own task (RT-CUBES-3); it stays owed until the conductor decides.
What the conductor must waive for the compare RUN (not a speed number): `VICTORY_BVH_BUILDER=1` for the reference walk, which
holds `unified_back` at 0 (memclass.rs: "unified_back is held at 0 for this run") while the FAST profile and the identity block
say 1, so the harness identity gate (tools\bench\identity.py through ab.py) refuses the arm. Either an identity block that names
the builder arm's real config, or `"identity": "none-diagnostic"` (results stamped UNVERIFIED), and no frame time taken from it.
Interim check with no build (weaker, GUESS quality): two launches at the pinned free camera, walks under the builder vs host
queries, and the eye on the same frame; it compares pictures, not rays, and has no positive control.

### 7.5 Item 5: what stands between this and `VICTORY_RT_SITES=host` in a play profile (the user signs off any default)
1. A run of this exe: 7 `N sites as host ray queries` lines, pipelines made for 3592426e and b58eb3ca (U_Lim until run).
2. The world in the host scene (7.2): `naming no host structure` near 0, and its memory and load-time cost read and accepted.
3. S4 compare (7.4): C3 judged on committed results, per family, with a positive control. Not built.
4. C1: the recording-time lookup gap (a bind recorded before its top level's build in the same list takes the earlier record).
5. S6: `CS_RaytracingResolve` is still left out, so GI hits are unshaded; S7: walkers not served must read no structure.
6. The walkers not on the list: 8 dispatches a frame still walk console structures that do not exist without the builder
   (6d7fe774 x3, 17829ac7, 559d9f01, a1b20bc4, afeea48b, e8c96235): S8.
7. Picture: the user's eye at the helipad (the cubes) and in a drive; nobody has judged a frame of it.
8. Cost at the urban pose with the world in (card ms by watched kind, recording CPU, RAM), against FAST there.
9. `VICTORY_WAVE_SCC=1` and RT_SITES=host do not go together (7.1).
10. The sign-off itself: host RT is experimental (S1-S3 with 3 conditions), not a default.

### 7.6 The run for the conductor (one launch; helipad pinned pose; eye-free)
FAST + `VICTORY_HOST_RT=shadow VICTORY_RT_SITES=host VICTORY_CARD_TIMES=1
VICTORY_CARD_TIMES_WATCH=f607780a,0873f80d,32ed072b,36f04a4e,3592426e,b58eb3ca,f22a76fc,1f1fbd86,8bbcbda6,c4183d3c,c7feccae,6d7fe774`
(first launch compiles cold: the cache re-keys).
| read | correct | wrong |
|---|---|---|
| `RT-HOST <hash>:` lines | 7 x `N sites as host ray queries`, N = 2, 3, 1, 4, 8, 8, 5 | any `translated with its walks: <check>` (it names the check); a program dropped for want of a pipeline |
| `host ray queries per frame` | all 7 hashes under `by program`, `unaccounted 0`, `no record 0.00` | `no record` > 0 (no host top level at that view's address) |
| shadow line, load windows | `rehydrates built` > 0, `quantised positions` > 0, `(both forms in one geometry N)` > 0 | still 0 with `format` refusals: the census after the line names the format pairs; other reasons (`no vertex copy` / `no index copy`) are named in `refused:` |
| shadow line, steady | `naming no host structure` far below 687 a frame | still hundreds |
| shadow line, memory | `records live N ..., M MB` (was 482, 51.8 MB): the world's cost; watch free RAM | growth without end over minutes |
| shadow line, CPU | `recording X (of it making N card buffers a frame Y)`: Y near X = pool the buffers | - |
| card times | each watched kind's ms; `NOT SEEN` = did not run this second (not 0); card busy against 19.1 (no RT, run 114430) and 22.1 (run 132219) | - |
Second arm, own launch (launch variable): add `VICTORY_HOST_RT_BUILD=trace`: `built for the fastest trace` about 5 a frame or
more; compare the watched query kinds and the kind `host ray tracing (shadow)`. Third, only if the world's cost must be split:
`VICTORY_HOST_RT_BOTH_FORMS=0` = the scene as in run 132219.

### 7.7 Not verified (RT-CUBES-2)
No game run and no card: nothing above was seen on the driver. The both-forms cause is an inference until the census line is
read. The both-forms decode on real geometry (bounds of the two passes together) is covered by the existing per-pass card
tests only, not by a both-forms card test. The cause of the 1f1fbd86 / 8bbcbda6 difference: U_Lim. The 4 ms of recording CPU:
the buffers are a GUESS until the counter is read. `VICTORY_HOST_RT_BUILD=trace`: effect not measured. No independent review of
this diff (CONDUCTOR step 6).

### 7.8 Tests as run (through tools\lock, on the merged head)
- `cargo test -p victory-shader --lib -- emit::sites:: --test-threads=1` with the 7 containers and the game's shader switches
  (`VICTORY_WAVE_SCC=0 VICTORY_LDS_BOUNDS=1 VICTORY_LDS_LOOP_ATOMICS=1`): 8 passed, 0 failed. Without the containers the three
  real-program tests print NOT EXERCISED and pass empty: they are evidence only where the containers are.
- `cargo test -p victory-gpu --lib -- hostrt:: cardzones:: rtbind:: rtsites:: switches:: --test-threads=1`: 92 passed, 1 failed.
  The failure is NOT this branch's: `switches::tests::every_victory_variable_read_is_declared` names VICTORY_GAME_SETTINGS,
  _PRESET, _RESET, _SET (victory-core/src/game_settings.rs, in integration 7d817252e without declarations). None of this task's
  four variables is named. New tests, all ok: a_geometry_with_both_console_forms_is_decoded_not_refused,
  the_trace_preference_changes_only_what_nothing_updates, a_format_refusal_names_its_formats,
  the_line_gives_the_card_buffers_made_while_recording, a_watched_kind_is_given_below_the_heaviest_ten.
- `cargo check -p victory`: ok. No check.py, no release exe (as briefed).

## 8. RT-CUBES-3 (2026-12-06 16:47-, Opus 5.5; no game run by this task): the S4 compare stage, BUILT for the body-less sites

Branch `max/rt-cubes3` f3d890e4b (+ 0d5719c2e: a test-only fix, see 8.6) (worktree `build-rt-cubes3`, from integration f07c947d4; queued on the merge train). Switch
`VICTORY_RT_SITES=compare` (launch; read once; default unset). Labels: KIT / MEASURED / CODE / EXA / GUESS; H_Lim / I_Lim / U_Lim.
Sources: code graph (graphify-code, snapshot 12-05: callers of the bind sites; every line re-read in the worktree), the
contracts (`docs\contracts\RT.md` draft 2: RT-A14 SILENT, RT-D11, RT-D14, RT-D15; HOST-RT-1 sec. 1 still says "no RT contract
file": it is stale since RT.md), the kit (kit graph + the XDXR page: the console's inline queries are a traversal header that
mimics RayQuery; nothing on tie order or candidate order, i.e. RT-A14 SILENT; own words), Exa (DXR spec / RAY_FLAG page: an
instance is visited only where its mask and the ray's inclusion mask share a bit, so a query with mask 0 misses everything,
EXA; untrusted). The notes graph was not searched again (RT-CUBES-1 sec. 7 and HOST-RT-1 sec. 7a are the topic, read whole).

### 8.1 What is built (CODE)
- **victory-shader `emit/sites.rs`**: `compare()` / `parse_compare` (`compare` only; never turns `host` on), `active()`
  (host or compare). Two synthetic kinds: `Save` (the ray's registers, t min's register included, copied to the site's spare
  VGPRs above every register the program names) and `Compare` (writes NO register). `compared_here`: only programs whose
  sites all lack a candidate body (`compare_refusal`); the full S3 plan (`check_all`) must pass; `apply_compare` keeps every
  block of the walk and adds S (Save) on the edges into E from outside W (or at E's start when nothing in W jumps back to
  E), X' (Compare) on every edge from W to X, and Init (spares 0) at the program's start; `loops_kept` as for `host`. Log:
  `RT-HOST <hash>: compare: N sites compared (walks kept; ...)` or `compare: translated with its walks, not compared: <why>`.
  Cache key of the listed programs under compare: `RT-SITES-COMPARE-1` (off / host: keys as before).
- **victory-shader `emit/rayquery.rs`** `ray_compare` (at X', under X's lane guard): the saved ray; `valid` as the host
  form (no NaN, t min <= t max); the host query with the site's own flags and mask (the same query `host` would run), then
  a control query of the same ray with mask 0. Walk hit = the walk's hit output (its committed node pointer) != 0; walk t =
  the `CommittedTOrEntry` output where the site has one (32ed072b only). One kind per lane (`COMPARE_KINDS` 0-7) and one
  control kind (8-12), each an atomic add at `(site x 16 + kind) x 4` of root UAV `u247` (`SLOT_RT_COUNTS`).
  t: |walk t - query t| <= 1e-4 x max(1, |query t|) agree; <= 1e-2 near; else far; a NaN takes none and lands in
  `unaccounted` (kind 7). The same conditions as a pure function: `sites::compare_kind` / `control_kind` (tested).
- **victory-gpu `rtcompare.rs`** (new): a CPU-mapped write-back buffer (2 regions x 64 sites x 16 dwords, zeroed at
  creation, kept by each list); `bind(list, all_bound)`: region 0 where every structure view of the dispatch bound a host top
  level, region 1 where one bound 0 (NULL structure: rays there are `no host structure`, not differences). Every 120 frames the
  difference of two reads (wrapping, never cleared) gives the lines below. `draw.rs`: the rtas SRV loop notes an unbound view,
  the root-UAV loop binds u247 (and the shadow-back loop skips it); `pipeline/host.rs`: u247 stays a root UAV (ours);
  `rtbind::frame_tick` and the translation gate run for `active()`; `rtsites::parse` counts with `compare` too (the census).

### 8.2 The line (the answer to "do host queries agree with the title's walk")
`host query vs title walk per frame (VICTORY_RT_SITES=compare, RT-CUBES-3, 120 frames): <VERDICT>; dispatches bound: all
views A, a view without host structure B, no buffer C; rays sampled R = agree (hit, miss) + differ (walk hit/query miss, walk
miss/query hit, both hit t near, t far) + not comparable (ray invalid, no host structure); unaccounted U (shader kind K);
control: walk hits W, control differ D (fires; equals walk hits up to lanes in flight), control hits H (must be 0), control
unaccounted`, then `  compare by program: <hash> (n sites): <VERDICT>: ...` for the three, and `not compared (candidate-body
sites; not built)` for the four.
VERDICT: `NOT OBSERVED (no ray compared ...)` when agree + differ = 0; `NOT OBSERVED (the control did not fire ...)` when D =
0 (a zero difference without the control is never AGREE); `BROKEN` when unaccounted != 0, a mask-0 control hit, or a control
unaccounted; else `AGREE` (differ 0) or `DIFFER` (by kind).
Admission: each lane adds ONE ray kind, so `rays sampled = parts` holds exactly in any read; `unaccounted` = sampled minus the
parts the host sums (0 unless a kind is in no part: tested) plus the shader's explicit fall-through kind. Sampling: ALL rays
of the six sites on ALL frames (the arm is diagnostic, no frame time is taken from it); the control is a second atomic, so
control vs walk hits match only up to lanes in flight at the read.

### 8.3 What this establishes and what it does not (C3 / RT-D11)
- Judged: the COMMITTED result the code after X reads, per site family (program) and per kind: hit / miss for all six sites;
  t for 32ed072b's site (the only one whose t is an output). The other outputs of those sites carry no information (the
  `Zero` iteration count of 32ed072b). Five of the six sites trace ACCEPT_FIRST_HIT: their committed result is hit / miss
  only, which no traversal order changes (any hit in [t min, t max] ends the search either way): C3 is met by construction
  there; the compare tests the hit SET. 32ed072b (closest hit, opaque) is where t and closest-hit ties can show.
- NOT judged: the 25 candidate-body sites (36f04a4e, 3592426e, b58eb3ca, f22a76fc), where traversal order is title-visible
  (C3's hard case). Needs a renamed second copy of the body (the body's registers are the walk's), I_Lim (size), the next
  step. Instance index / primitive index / barycentrics equality (R1's stricter form): none of the six sites outputs them.
- Positive control: query with instance mask 0 (must miss) on every compared ray: `control differ` > 0 proves the compare
  path ran, read the walk's output, and counted, in the SHIPPING translation (not cfg(test)); `control hits` > 0 would mean
  the query ignores its mask. It does not prove the host top level holds the scene: `agree hit` > 0 (query hits that the walk
  also has) does.

### 8.4 The arm for the conductor (one launch, eye-free; helipad pinned pose or a drive)
FAST + `VICTORY_BVH_BUILDER=1 VICTORY_HOST_RT=shadow VICTORY_RT_SITES=compare VICTORY_CARD_TIMES=1
VICTORY_CARD_TIMES_WATCH=f607780a,0873f80d,32ed072b,host ray tracing`
(first launch compiles the three programs cold: their key changes). Run 121649 (MEASURED) already ran BVH_BUILDER=1 with
HOST_RT=shadow and loaded.
| read | correct | wrong |
|---|---|---|
| `RT-HOST f607780a..`, `0873f80d..`, `32ed072b..` | `compare: 2 / 3 / 1 sites compared` | `compare: translated with its walks, not compared: <why>` (names the check); the other four say `not compared ... candidate body` (expected) |
| `host query vs title walk` | verdict AGREE (or DIFFER with kinds), `control differ` > 0 and close to `walk hits`, `control hits 0`, `unaccounted 0`, `no buffer 0` | NOT OBSERVED (no rays, or no control), BROKEN |
| `host ray queries per frame` (rtbind) | the three hashes `bound` near their binds | `no record` > 0 = no host top level at those views: those rays land in `no host structure` |
| shadow line | `naming no host structure` small (the world in the host scene, 7.2) | hundreds: expect `walk hit/query miss` from instances the host top level lacks |
The question is answered after 2-3 windows at a steady pose: STOP-RUN then.
Not from this arm: frame time (two queries per compared ray + atomics, plus the builder: not the cost of `host`).

### 8.5 Waiver / questions for the user (contract rule each)
1. The compare run needs the console structures: `VICTORY_BVH_BUILDER=1`. Contract: this is RT-D15 (the configuration
   named: gate evidence from the shipping RT launcher with BVH_BUILDER=1) and RT-D14 (census frames = builder-whole frames),
   so the arm KEEPS the contract's own rules; what it breaks is our harness identity gate (FAST's identity block says
   unified_back 1; memclass holds it at 0 under the builder). Question: run it with `"identity": "none-diagnostic"`
   (results stamped UNVERIFIED for frame time; the compare counts are not frame-time numbers), or write an identity block for
   the builder arm? No build waiver was needed.
2. S3 / RT-A14 (SILENT): the tolerance. Agree = 1e-4 x max(1, |t|) (HOST-RT-1 R1 said 1e-4 relative); near band to 1e-2.
   Is a `t near` count acceptable as tie-order / precision noise, or must it be 0 for C3 on 32ed072b?
3. RT-D11's must-fail is "mask flip in the host TLAS"; built is "mask 0 on the query" (same effect on the counting path,
   cheaper, needs no second TLAS). Accept as the RT-D11 control, or build the TLAS-side flip as well?

### 8.6 Tests as run (through tools\lock, module tests only; no check.py, no release exe)
- `cargo test -p victory-shader --lib -- emit::sites:: --test-threads=1` with the 7 containers and the game's shader switches
  (`VICTORY_WAVE_SCC=0 VICTORY_LDS_BOUNDS=1 VICTORY_LDS_LOOP_ATOMICS=1`): **13 passed, 0 failed** (MEASURED). New:
  compare_switch_is_its_own (must-fail: host/count are not compare), compare_takes_the_body_less_programs_only (exactly the 3;
  the 4 body programs refused by name), compare_kinds_write_nothing_of_the_title (Compare writes no register; Save writes
  only spares; must-fail: an unsaved register has no copy), screen_probes_are_answered_only_once_substituted, and
  the_real_programs_translate_with_the_compare: on the title's own programs each of the 3 plans, keeps every node test
  (walks kept), gains 1 Compare per site, declares u247 and translates to DXIL: f607780a 31,248 bytes (29,468 walks only),
  0873f80d 47,748 (45,516), 32ed072b 21,524 (20,128); must-fail: the host form of the same plan drops the walks; a body
  program is not compared. The earlier S3 tests still pass (the host forms' sizes as in 7.1).
- `cargo test -p victory-gpu --lib -- rtcompare:: rtbind:: rtsites:: hostrt:: switches:: ambient:: heap_twin::tests::an_in_place
  --test-threads=1`: **88 passed, 0 failed** (MEASURED). New: the_shaders_kinds_are_the_hosts (every input in exactly one
  kind; must-fail: a NaN t lands in `unaccounted`), the_line_accounts_and_needs_the_control (must-fail: no control -> NOT
  OBSERVED, nothing compared -> NOT OBSERVED, an unaccounted kind or a control hit -> BROKEN), a_kind_in_no_part_is_unaccounted
  (must-fail: a kind dropped from the parts shows as unaccounted 5), regions_split_bound_from_unbound,
  the_barrier_before_builds_is_off_unless_asked. `switches::` passes (the 4 undeclared game-settings variables of 7.8 are
  declared now in integration).
- Integration f07c947d4 did NOT compile victory-gpu's lib tests (E0063, `heap_twin.rs:3862`: a test's `Twin` lacks the new
  `sent` field, a merge of two branches): fixed test-only in 0d5719c2e on this branch (told on the board).
- Not run: check.py (merge-train rule), a release exe, any game. The DXIL of the compare translations was not run through
  pipeline creation on the driver (U_Lim until the arm runs: the RT-HOST line and "without a host pipeline" say it).

### 8.7 The +3 ms (frame-time reading that would establish host RT cost; RT-CUBES-2 could not)
Not from the compare arm. One launch, `VICTORY_HOST_RT=shadow VICTORY_RT_SITES=host`, ABAB by LIVE switch is not possible
(both are launch switches), so: two launches back to back, same exe, same pinned pose and time of day, the same
`VICTORY_CARD_TIMES=1 VICTORY_CARD_TIMES_WATCH=f607780a,0873f80d,32ed072b,36f04a4e,3592426e,b58eb3ca,f22a76fc,host ray tracing,1f1fbd86,8bbcbda6`:
arm A = FAST (no host RT, walkers answer no hit), arm B = A + shadow + host. Host RT cost = (B - A) card busy, split by
the watched kinds: the seven programs' ms (the queries) + `host ray tracing (shadow)` (builds) must add up to the difference;
1f1fbd86 / 8bbcbda6 must be EQUAL in A and B (if not, the difference is scene/state, not host RT: the U_Lim of 7.3). Plus the
recording CPU (`recording X ms, making N card buffers`) on the CPU side. 7.3 compared runs of different exes and poses; this is
the same exe and pose. GUESS: the queries <= 1.35 ms + builds 0.21 ms card, before the world enters the host scene.

### 8.8 The 16:56 device hang (run 20261206-165544, Play-best-rt = FAST + HOST_RT=shadow + RT_SITES=host; 1 of 2 launches)
Read from the log (MEASURED): `RT-HOST` lines: all 7 programs `N sites as host ray queries` (first run of the host forms of
3592426e and b58eb3ca on the card: their fix, 7.1, is in this exe). The shadow builder was busy loading the world: 2,527 then
2,307 asks a window, rehydrates built 6.62 / 1.79 a frame, `both forms in one geometry` 20.74 / 3.30 (the streamed world now
enters the host scene: 7.2's fix works), `naming no host structure 0.0`, records live 1,033 -> 1,386 (116.7 -> 142.4 MB),
`ended: by free 0.00 (free calls seen 21.2)`; the last two windows built nothing. The rtbind line `host ray queries per frame`
NEVER printed (0 lines; run 132219 printed 256): no world frame had run its trace programs' binds when the card hung; the
last frame line (14:56:24) is a 174 fps loading screen; the hang 5 s later (14:56:29, frame 5254) = at, or right after, the first
world frames, i.e. the first dispatches of the 7 query programs over a host scene that now holds the world. Free RAM 1.9 GB,
card memory 9.0 of 15.2 GB budget. The second launch (170159, MAX) ran past 3 min with the same switches: intermittent.
The user's two candidates, checked against the code (CODE; driver behaviour EXA):
1. A `Proceed` loop on a NULL / empty structure: NOT supported by the code. A bind without a host top level binds GPU VA 0
   (`rtbind::bind`), which the DXR spec (v1.46+) defines as a NULL structure: every query misses, `Proceed` returns false at
   once (EXA, not seen on our driver: U_Lim). An instance naming no host structure gets mask 0 and a null address in the
   instance pass (`build.rs:408/528`: inactive by the spec). The body-less loop is `while Proceed {}` over FORCE_OPAQUE rays (no
   candidate stops it), the body loops step `Proceed` once per iteration in lanes that traced. No unbounded loop of ours.
2. A stale / freed record read by a query: records are kept by every list that built, copied or bound them (`HostList::keep`,
   `hold_rt`), so a freed BUFFER is not read. But a buffer can be WRITTEN while read: `dest_buffer` (`build.rs`) rebuilds into
   the record's existing buffer when the title builds at the same address (justified by the title's own GX-A10/A12 fence
   order), and a batch's builds get a barrier before them ONLY when the batch decoded geometry (`:2081`) or has top levels
   (`:2228`). A batch of plain-format bottom-level builds into a reused buffer therefore follows the same list's earlier
   dispatches with no barrier: a trace still traversing that bottom level may read it half rebuilt (write after read; D3D12
   asks a barrier; the title's own barriers name title resources, not our buffers). A torn traversal can run long enough for a
   TDR: GUESS. It fits "intermittent" (a race) and "at the first world frames" (the first traces while the world's bottom
   levels are still being built). Not proven: U_Lim.
   Also open (U_Lim): two lists in one submission (34 lists in the hung one) are ordered by our barriers only inside a list;
   whether the driver serialises lists of one ExecuteCommandLists for structure reads is EXA-unclear.
Built for the next run (commit of 8.6, default off = as before): `VICTORY_HOST_RT_BARRIER_FIRST=1`: a UAV barrier before
every batch's builds; the shadow line says `(barriers before builds, BARRIER_FIRST N)` (N > 0 = it ran: the control).
Next experiments, cheapest first (each one launch, Play-best-rt, eye-free, 5 min or the hang):
- E1 `+ VICTORY_HOST_RT_BARRIER_FIRST=1`. A hang with N > 0 rules the in-list write-after-read out.
- E2 `VICTORY_HOST_RT_BOTH_FORMS=0` (the scene of run 132219, which never hung, with the two new programs on): no hang in
  several launches = the world's bottom levels (their decode or their build) are involved; a hang = the two new programs or memory.
- E3 a diagnostics exe with `VICTORY_D3D12_DEBUG=1` (the log's own advice; DRED breadcrumbs name the command that hung).
Being intermittent (1 of 2), one clean launch proves nothing: count launches per arm (GUESS: 3 clean launches before calling one
clean).

### 8.9 The ambient stand-in under host rays (conductor notice 17:18, user 17:2x "not needed with rt")
CODE: `ambient::on()` held the stand-in on unless the CONSOLE builder runs, so `HOST_RT=shadow + RT_SITES=host` left it on
(run 170159: AMBIENT=0.8, AIR=1.5, HUE=1 with host rays). The rays it stands in for are the screen probes' (its doc:
`CS_ScreenProbes_TemporalResolve` resolves what they found), and their tracer f22a76fc ScreenProbes (5 sites) is one of the 7
the host answers. So with `RT_SITES=host` its own precondition ("the title's rays find nothing") is false; its estimate has no
occlusion and lags a frame, a candidate for the bright disoccluded ghost (GUESS until seen).
Built (this branch): `ambient::on()` = set AND the builder off AND the host does NOT answer the probes, where "answers" =
f22a76fc was translated with host ray queries in this process (`sites::answered`, set at its translation; a refused or
compare-mode translation keeps its walks and keeps the stand-in). One log line when held off: `ambient stand-in
(VICTORY_AMBIENT): held off: the host answers the screen probes' rays ...`. The whole stand-in follows `on()` (resolve,
air, alpha, march parts): AIR / ALPHA / MARCH stand in for the transparency probes, whose tracer is GUESSED to be among the
Visible programs (36f04a4e GatherAlphaVBuffer, 3592426e, b58eb3ca); not verified, so they go off with it.
Not changed: unset RT_SITES, `count`, `compare` (walks kept), and the builder arm: as before.
Not built: S6 (CS_RaytracingResolve left out), so probe HITS are found but not shaded by the title's resolve: indoors may
read darker than with the stand-in. That is the title's own answer with half its resolve, not a stand-in's guess; the eye
judges it (one launch, Play-best-rt as is: the held-off line must print).
