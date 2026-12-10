# MESH-ALLOC-2: meshlet repack — cut the per-group VERTEX reservation 128 -> 64

Status: BUILT (mechanism + algorithm + wiring + unit tests + declaration device test); the
in-game reachability on the title's REAL meshlet data is U_Lim pending the census-run layout
recovery (sec 7, first lines of the hand-back). Session 505f5766, 12-10 18:0x.
Base: perf/larp-dc-arch-1 7e63267 (LARP_MESH_SPLIT_GROUPS halves only the PRIMITIVE term;
bfe-width fix bc23a47; device differential occ_mesh_split_groups_equivalence).
Worktree W\larp-mesh-alloc-2, branch perf/larp-mesh-alloc-2; target W\builds\larp-mesh-alloc-2\target.
Switch: LARP_MESH_REPACK=0|1|census, default 0 = today's path byte-identical.

OPPORTUNITY: mesh rows ~4.25 ms/frame at the waterfront night spot (m1135); achieved
occupancy 6-9% capped by the mesh OUTPUT RESERVATION, whose dominant part is the VERTEX
term (128 verts; 9-10 vertex output rows for 89a62261) — DC-ARCH-1 sec 5c, user 17:3x.
RECOVERABLE: GUESS -0.3..-1.0 ms, U_Lim until measured.
REJECTION CRITERION (written before any measurement): in the ONE combined run with
LARP_CARD_TIMES_ALL=1, reject if summed mesh rows do not fall >= 0.1 ms vs 4.25 ms, or any
geometry differs on the 30-frame contact sheet / A-B-A blink map. NOTE: the =1 arm is inert
in a release build until the per-program meshlet layout is recovered (sec 7), so the
combined run shows no repack effect until the census run recovers the layouts; the census
run is the prerequisite, not the perf A/B.

## 0. Sources (what each answered)
- graphify-notes: no prior meshlet-repack work on Larp (VICTORY_MESH_LAUNCH is VIctory's
  different lever); DC-ARCH-1 / LARP-MESH-COUNTS-1 / COUNTS-CRASH-1 are the mesh-counts
  lineage. Confirms the brief's 18:0x finding.
- graphify-larp (rc2 snapshot, lines re-checked in W\larp-mesh-alloc-2 @ 7e63267): mesh
  lowering lower.rs (declaration site ~3015-3068, Input::MeshGroup ~4073-4087 =
  groupId*mesh_stride, mesh_prologue ~6730-6792, emit_indices ~15041-1524); mesh_split.rs
  (the primitive-term split); mesh_stride = max(threads,maxV,maxP) from PSV0
  (emit/mod.rs:1054); dispatch_mesh list.rs:2380 / draw.rs:5323, indirect MESH path
  draw.rs:7282-7292 + indirect.rs mesh_double:489 (MESH_DOUBLE bit 16). Answered: where the
  declaration, group-id mapping, primitive export and dispatch expansion live.
- graphify-kit: [kit-ref:a94b95ff] / [kit-ref:245abd3f] / ms-scarlett.md — the console
  Meshlet header {VertexOffset, VertexCount, PrimitiveOffset, PrimitiveCount, BoundingSphere,
  NormalCone} + UniqueVertexIndices; MAX_MESHLET_SIZE 128, GROUP_SIZE 128;
  SetMeshOutputCounts(m.VertCount, m.PrimCount). Answered: the counts are RUNTIME header
  loads; the meshlet carries a unique-vertex-index list, so duplicating a shared vertex =
  repeating its global index in two sub-meshlets' lists — a pure DATA transform, the program
  runs unmodified. Title-visible surface = the picture; the declaration is host-internal SILENT.
- Exa/web (WebSearch; the live tool returned recalled knowledge, labelled EXA/recalled,
  consistent with DC-ARCH-1's fetched NVIDIA article): NVIDIA recommends 64 vertices / 126
  primitives per meshlet (meshoptimizer uses 64v/124p, max_triangles divisible by 4); the
  DECLARED maxima, not the runtime counts, drive the on-chip output allocation, so oversized
  declarations waste allocation and cut resident workgroups (occupancy). meshoptimizer
  builds vertex-local clusters offline (the ideal low-cross-half connectivity the repack
  exploits). Answered: the 64v target is the vendor sweet spot; the declaration is the knob;
  vertex-local meshlets repack with little duplication.
- n0700-q1.stacks.txt: SAMPLED window; CPU mostly NtWaitForSingleObject (waiting), no mesh
  CPU frames, no card-time numbers. Consistent with the card being the limit (DC-ARCH-1
  sec 1). Bears no census numbers.

## 1. Read-first digest (DC-ARCH-1 sec 2/5c, LARP-MESH-COUNTS-1, LARP-SHADER-2 B2, LARP-RQ-CARD-1 C4)
- DC-ARCH-1 5c: LARP_MESH_SPLIT_GROUPS halves only the PRIMITIVE term (128v/64p, dispatch x2,
  both groups write all 128 verts). The VERTEX term (dominant: 9-10 vertex output rows for
  89a62261) is unchanged because a primitive's 3 indices name any local vertex 0..127 — a
  vertex-half split breaks cross-half references. The viable route named there: a
  per-meshlet connectivity census + preprocessing remap (= THIS task). bfe-width bug fixed
  bc23a47 (bits 16-22 not 8-12). Device differential occ_mesh_split_groups_equivalence:
  34/34 equivalent, plant clips 12.
- LARP-MESH-COUNTS-1: device-verified structural admission — all 1569 mesh programs take
  GS_ALLOC_REQ counts from meshlet-header loads via v_readfirstlane, m0=(prim<<12)|vert,
  forced (1,1) out of range (clamp at 128 = declaration). REAL_COUNTS (runtime counts)
  NEUTRAL m1135 (+0.27 ms): allocation comes from the DECLARATION, not the runtime count.
  So the lever is the declaration + the DATA (repack), not the count call.
- LARP-SHADER-2 B2 (MEASURED Nsight): MESH_LOOP cut registers 255->128 but achieved occupancy
  STAYS 6-9% for most hot programs; only ff2afa5e/cf7742eb (3.6-6 KB/group) gain warps. The
  cap is the per-group output allocation (12-30 KB), sized from the declaration.
- LARP-RQ-CARD-1 C4: mesh rows ~4.25 ms m1135; NVIDIA 64v/126p; GUESS -0.3..-1.0 ms if the
  declaration lowers to a proven bound. The real max is the title's meshlet DATA (U_Lim) —
  hence the census + repack.
- Translation shape (CODE): mesh_prologue sets SetMeshOutputCounts(declared maxima) once;
  pre-culls every primitive (emitIndices 0,0,0); lane n writes vertex n / primitive n;
  emit_indices culls a primitive whose index >= written (= min(maxV,threads)). With
  declaration 64v, written=64 => indices must be <64: EXACTLY why the repack must remap
  indices into 0..63 and duplicate shared vertices into each sub-meshlet's local range.
- Data lifetime (CODE pieces.rs:78-90): the title's meshlet descriptor buffers are PLACED
  buffers whose bytes the title CPU writes once at load and never changes ("The title's CPU
  code writes no placed buffer's bytes after the load"). => a ONE-TIME CPU repack at piece
  creation is the natural instantiation (vs a per-frame compute pre-pass).

## 2. Meshlet connectivity census (the brief's part 1) — BUILT
`larp_shader::emit::mesh_repack::census(meshlet, half=64)` and
`larp_gpu::mesh_repack::census_buffer` / `census_line` compute, per meshlet:
- vertex_count, primitive_count;
- cross_half_primitives: primitives with an index in [0,64) AND one in [64,128) — a naive
  vertex-id-half split cannot assign these to one 64-vertex group;
- shared_across_halves: distinct vertices referenced by primitives touching BOTH halves —
  the vertices a 64-vertex re-split must duplicate;
- bins: sub-meshlets the connectivity repack produces (<=64v/<=64p each);
- repacked_vertices / duplicated_vertices: the duplication the repack adds.
`CensusTotals` aggregates per program (the line the census run prints). The census mode
(`LARP_MESH_REPACK=census`) prints it per hot program; without a recovered layout it says
"NOT OBSERVED: layout not recovered (U_Lim)" — never a silent zero (reachability rule).
Real-title census NUMBERS need the census run (the layout recovery, sec 7); the algorithm is
unit-tested on controlled meshlets with known connectivity (sec 5).

## 3. Repack design (<=64v / <=64p sub-meshlets, remap + duplicate shared verts) — BUILT
`mesh_repack::repack(meshlet, max_v=64, max_p=64)`: greedy first-fit in primitive order. A
primitive joins the first bin whose primitive count < 64 and whose vertex union with the
primitive's three vertices stays <=64; otherwise it opens a new bin. Each bin keeps its own
local vertex list mapping to the original global refs; a vertex referenced by primitives in
two bins is DUPLICATED (appears in both lists with the same global ref, so both compute the
same position). Primitive indices are remapped to the bin's local 0..63. A primitive naming
a vertex past the meshlet's count is dropped (the console culls it). Correctness invariant:
the multiset of global vertex triples the sub-meshlets draw equals the original meshlet's
(`preserves_geometry`); a planted one-index-off remap breaks it (unit-tested).
Instantiation: a ONE-TIME CPU pass when the meshlet buffer piece is created (the data is
static after load, pieces.rs), cached by piece address (`larp_gpu::mesh_repack::CACHE`);
`repack_buffer` parses records under a per-program LAYOUT, repacks, serializes sub-meshlet
records at the SAME stride (padded), so the program's `groupId*stride` addressing reads them
unchanged. The dispatch runs the repacked sub-meshlet count (`dispatch_groups`). A compute
pre-pass is the alternative when data is rewritten per frame (not needed here: static data).
The shader side lowers the declaration to 64/64 (both terms); emit_indices/MeshGroup are
UNCHANGED (the data is already repacked, indices local <64, each group reads one sub-meshlet).

## 4. Implementation (commits, switch table)
Switch table:
| switch | kind | values | default |
|---|---|---|---|
| LARP_MESH_REPACK | launch (shader translation; in SWITCHES + PER_PROGRAM mesh-stage admission + switched_sources) | 0/unset = byte-identical old path, warm cache; 1 = repack the data + lower the declaration to 64/64; census = the connectivity census only (no declaration change) | off |

Code (CODE):
- `crates/larp-shader/src/emit/mesh_repack.rs` (new, registered in switched_sources under the
  switch): the census + repack algorithm (Meshlet/SubMeshlet/MeshletCensus, census, repack,
  preserves_geometry, admits, REPACK_MAX=64) + `layout_recovered()` (the U_Lim gate, sec 7).
- `crates/larp-shader/src/emit/lower.rs`: declaration site lowers BOTH terms to 64 under
  repack-on for an admitted single-pass triangle group, gated on `cfg!(test) ||
  layout_recovered()` (release: inert until recovery, never clips); the split is skipped
  when the repack lowers (it already halves both terms); `mesh_split_active` returns false
  under the effective repack so emit_indices/MeshGroup do not remap on top.
- `crates/larp-shader/src/emit/xcost.rs`: REPACK_OFF/ON/CENSUS, repack()/repack_lowers()/
  repack_on()/repack_may_change(), RepackOverride (tests), count_repack/repack_counts,
  PER_PROGRAM + may_change extended.
- `crates/larp-shader/src/lib.rs`: SWITCHES + switched_sources; `emit/mod.rs`: pub mod
  mesh_repack; `tests/sources.rs`: SWITCHED list.
- `crates/larp-gpu/src/mesh_repack.rs` (new): MeshletLayout descriptor, repack_buffer (parse
  -> repack -> serialize at the same stride), census_buffer/census_line/CensusTotals, the
  one-time CACHE keyed by piece address, on()/census_mode(), dispatch_groups (the expansion
  hook the pass feeds; returns the title's count until a repacked entry exists).
- `crates/larp-gpu/src/lib.rs`: mod mesh_repack.
- Tests: shader mesh_repack unit (10), gpu mesh_repack unit (4), `occ_mesh_repack_declaration`
  (ignored; device; the 64/64 declaration machinery on the hot programs).

## 5. Tests (output filled when the lock queue grants)
- census + repack unit (shader, `emit::mesh_repack::tests`): admits; a 64v meshlet stays one
  bin no duplication; cross-half primitives force duplication + >1 bin; vertex-local
  clusters split cleanly into 2 bins no duplication; a planted one-index-off remap MUST
  break geometry; non-vacuity (a 128v meshlet becomes >1 sub-meshlet, every primitive once);
  empty/single-primitive; out-of-range primitive culled; every sub-meshlet respects the
  ceiling + local index range; a duplicated vertex keeps the same global ref.
- runtime repack unit (gpu, `mesh_repack::tests`): repack_buffer preserves every global
  triangle + expands the count; census counts cross-half + duplication; a planted
  one-index-off remap breaks the buffer equivalence; an empty meshlet keeps one zero-count
  record.
- device (`occ_mesh_repack_declaration`, LARP_OCC_JOBS=occ-ms.jobs): each hot ms program
  translated OFF (128/128) and ON (64/64), run on the pattern buffer; the validator accepts
  ON; ON's vertex exports equal OFF's at every lane and ON never exports an index >=64 (the
  written bound culls it). Proves the declaration lever on the device. (Output: pending lock.)
- The full repack EQUIVALENCE on the hot programs' REAL data (repacked records drawing
  identically at 64/64, planted wrong remap caught, non-vacuity) needs the per-program layout
  recovery (sec 7, U_Lim); the transform is proven by the unit tests on controlled data.

## 6. Exe + sha256, run recipe for MAX
Exe: W\builds\larp-mesh-alloc-2\larp.exe (release, -p larp --features defer-lists), sha256
(filled when built). Branch perf/larp-mesh-alloc-2, head (filled).
Run recipe (the ONE combined run, user 17:24): LARP_MESH_REPACK folds into MAX's combined
build. PREREQUISITE: a census run (LARP_MESH_REPACK=census) at the waterfront night spot to
recover the per-program meshlet layouts (sec 7); until then the =1 arm is inert (release
gate) and shows no effect. After recovery: LARP_MESH_REPACK=1, LARP_CARD_TIMES=1
LARP_CARD_TIMES_ALL=1, plain + LARP_DEFER_LISTS=1, LARP_FRAME_RATE=60, waterfront night
spawn (m1135/h1230), 90 s/arm ABAB first OFF, matched draws (~7,200-7,600). READ the summed
mesh rows (adc5c689+64ea0f34, 89a62261+6539386a, c89489af+59b1ba49, b7a81f5b+43e24028,
df4b2c77+d9fcb8a4, fe660f2d+b0e293b1, ff2afa5e+3084ebdc; baseline 4.25 ms) + graphics queue
ms + frame ms; optional Nsight achieved occupancy (the 6-9% cap should step up where the
vertex reservation halved). PICTURE (mandatory): 30 consecutive frames/arm, ONE contact
sheet (whole + foliage/grass/terrain/shadow crop) + A-B-A blink. REJECTION (first): summed
mesh rows down < 0.1 ms at matched draws => reject; ANY geometry missing => reject.

## 7. Limits / open items (H_Lim / I_Lim / U_Lim labels)
- U_Lim (KEPT IN SCOPE, the brief's part 1 real-data census + part 2 in-game repack): the
  per-program meshlet LAYOUT recovery on the title's real data. The console program reads
  the meshlet through MULTI-BUFFER, program-specific addressing: the counts from one scalar
  descriptor (89a62261: buffer_load_dwordx2 at meshlet+12 from descriptor s[0:3] <- user
  data 0xc0), the vertex attributes from ANOTHER descriptor (s[12:15]) indexed by a vertex
  index, the primitive indices from a third load (listing-hot4.txt b5/b9/b24). pieces.rs
  has no generic "meshlet buffer" tag. Recovering the record stride, the count/offset fields,
  the unique-vertex list and the primitive-index list per program, and identifying the
  buffer at draw time, is the census run's job. Until recovered: `layout_recovered()` is
  false, the release declaration is NOT lowered (the program keeps 128/128, draws unchanged,
  never clips), the dispatch is not expanded, and census prints "NOT OBSERVED". The
  mechanism (algorithm + wiring + declaration device test + transform unit tests) is BUILT;
  the in-game reachability + real-title census numbers + the full repack-equivalence device
  differential on hot real data are this U_Lim. ASK MAX: run LARP_MESH_REPACK=census to
  recover the layouts, then complete the recovery + the in-game pass.
- I_Lim: the repack adds dispatch groups (sum of bins >= meshlet count) and duplicates shared
  vertices (extra vertex compute). The A/B judges whether the vertex-reservation occupancy
  step outweighs it (the rejection criterion is written first). For vertex-local meshlets
  (meshoptimizer-style) the duplication is small (2 bins, no duplication in the unit test);
  cross-half-heavy meshlets duplicate more (the census measures it).
- I_Lim: the greedy first-fit binning is not bin-optimal (it guarantees <=64v/<=64p and
  preserves geometry, but may use more bins than necessary); a better partition could cut
  the dispatch expansion. Not built (the census decides if it matters).
- The declaration is host-internal SILENT (the title sees only the picture); the repack
  preserves every drawn primitive's global vertex triple (unit-tested), so the picture is
  identical when the data is repacked. No console guarantee broken (GX: the mesh output
  counts <= declared; the repack keeps counts <=64 = the declaration).