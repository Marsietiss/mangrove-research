# RT: ray-tracing structures, their representation and ownership (contract draft 2, 2026-12-06)

Author: HOST-RT-CONTRACT-1 (Opus), resumed 12-06 after the 12-05 23:35 account stop.
Draft 1 was refuted twice (RT-CONTRACT-REFUTE-A / -B, Sonnet, both BUILD WITH CHANGES, 5 P0 + 16 P1 between them); draft 2
answers every P0 / P1 once (sec. 12). No further refute cycle was run (brief: no recursive cycle).
Kit: GDKX **10.0.26100.9661** (`[kit-dir:52e6d8ab]`, documentation root `.../[kit-dir]`). Every
sentence is our own wording; citations are `page path :: section`, never quotations.
Labels on every statement: KIT / MEASURED / CODE (file:line read, **commit named**; default tree = `max/host-rt`
**54c909db1**, the stage-1 fix on top of 7bc63cdbf) / EXA (web or the offline DirectX-Specs mirror `W\ref\api-docs\`,
untrusted) / GUESS. Limits: H_Lim / I_Lim / U_Lim (CLAUDE.md). **Nothing in this file is H_Lim.**

Why this file exists (user, 12-05, binding): HOST-RT stage 4 (any replacement of a console structure or console RT
program by a native one) is BLOCKED until this contract exists and its stage gates (sec. 9) are met. Native DXR is not a
faster drop-in for the console shaders: it replaces a persistent data representation the title expects to stay valid
across frames. CRITICAL (user): (1) skipped persistent updates, (2) incomplete shader replacement, (3) untracked pool
sub-allocations. The fallback is **not assumed reversible** (sec. 6).

Sources used: graphify-kit (RT pages; kit files read where the graph pointed); graphify-code (`translate()`,
`skips_dispatch()`, `structures_walked()`, the intersect emitter); the offline DXR spec (`Raytracing.md` "Data rules",
"Acceleration structure memory restrictions") and Exa (same content on MS Learn; search words only); CNF read-only at
`W\ref\cnf-20261205` (f209756); HOST-RT-1.md; HOST-RT-REVIEW-1.md (its B-1, B-2, B-3 are answered here); both refutes.

Id scheme (README sec. 2): `RT-A<n>` axioms (documentation); `RT-D<n>` our design rules, **stricter than the kit**
wherever marked; `RT-M<n>` measured / code facts used as premises. Tests `contract_rt_<nn>_<what>`. Tests marked
**model** exercise the registry state machine (they can fail by mutation but say nothing about card bytes); tests marked
**run** need a GPU run on the RT launcher; tests marked **bytes** compare card bytes (owed per persistent kind).

## 1. Scope and borders

RT owns: every byte range that holds a ray-tracing structure the title made or loaded (bottom levels, top levels,
compacted / cloned copies, rehydrated prebuilt structures, serialized forms), the title-visible numbers about them
(prebuild sizes, post-build info), and every **representation** of such a range we keep (sec. 3.0).
Neighbours: MEM (memory, XMem frees, MEM-A11 / MEM-A26), GX (lists, fences, reuse after fence: GX-A10, GX-A12, GX-A31),
CP (title-to-card copies, CP-A25), LD (card-to-title landing, LD-A1), WT (title CPU writes), DS (dehydrated structures
streamed from disk). Not in RT: the 21 non-RT programs of CNF's 85 (HOST-RT-1 sec. 3).

## 2. Axioms (documentation, own words)

| Id | Tag | Statement (own words) | Citation (page :: section) |
|---|---|---|---|
| RT-A1 | G | A build writes the finished structure at the destination address the title gives, 256-byte aligned; the prebuild query for the same inputs gives the room it needs (at least that much must be there). | `[kit-ref:bdd51618]` :: [section redacted]) |
| RT-A2 | L (undefined behaviour) | An update (incremental build) names a source that is either exactly the destination (in place) or does not overlap it at all; every other overlap is undefined. A non-update build names no source. | same page :: Members (Source) |
| RT-A3 | G | A compacted structure never needs more room than the uncompacted one. Before compaction, prebuild sizes do not grow when the inputs shrink; the page excludes that non-growth promise for sizes after compaction. | `[kit-ref:080e5300]` :: [section redacted] |
| RT-A4 | G | Structures have a device-specific layout with pointers inside, so they are copied or transformed only through the dedicated copy call; modes: clone (self-pointers fixed, pointers to other structures kept), compact (equivalent, not larger), serialize / deserialize, a tools decode; two console compress modes are deprecated. | `.../id3d12graphicscommandlist4_copyraytracingaccelerationstructure_public.md` :: Remarks; `[kit-ref:01b5d873]` :: [section redacted] |
| RT-A4b | L | A copy's destination range must not overlap its source range (any mode). | copy page :: Parameters (destination) (refute B, KIT) |
| RT-A5 | G | A batched rehydrate turns dehydrated prebuilt structures back into usable ones on the GPU, normally **in place**; each description must match the inputs of the original offline build (built with the dehydrate build flag); geometry GPU-readable; source readable by CPU and GPU; destination GPU read-write; no scratch; a source different from the destination is left unchanged. | `[kit-ref:69feeb76]` :: [section redacted] |
| RT-A6 | G | A dehydrated structure has its geometry removed and replaced by compressible zeros; the **title** compresses, stores and may stream it back through DirectStorage. So title CPU / DirectStorage writes produce rehydrate sources. | same page :: Remarks |
| RT-A7 | G | The console stores structures as a 4-wide BVH in the layout its intersection hardware tests; node formats (triangle, FP16 box, FP32 box, instance) and the 128-bit BVH descriptor (base 256-byte aligned, node pointers relative to it in 64-byte units) are documented. | `[kit-ref:8fe56560]` :: [section redacted]; `.../rt-hardware-design.md` :: BVH descriptor, BVH node types |
| RT-A8 | G | Titles trace inline with a traversal header shipped as source and compiled into their shaders; it must match the kit the structures were built with. **Consequence (ours):** the console node layout is visible to title GPU code; a native structure is unreadable by a console program. | `.../rt-standalone.md` :: Headers, Integration |
| RT-A9 | G | The hardware node test is a distinct instruction (32- and 64-bit address forms) taking a node pointer and a BVH descriptor. **Consequence (ours):** a node-testing program is recognisable at translation. | `.../rt-hardware-design.md` :: instruction section, BVH descriptor |
| RT-A10 | G | Console structure memory is roughly 120-140 bytes per triangle. Cost model only. | `.../rt-bvhbuilders.md` :: BVH memory requirements |
| RT-A11 | G | Post-build information can be written by the build or emitted later; the title reads the compacted size to size a compacting copy's destination. | build page :: Remarks; compacted-size page :: Members |
| RT-A12 | REF | Memory the GPU uses is given up or reused only after a waited fence; whether that covers raw memory without a resource object is SILENT. | see GX-A10, GX-A31(a) |
| RT-A13 | S | Whether a title's CPU reads structure bytes (beyond post-build info through a copy) is not stated. | (absence; MEM-A26) |
| RT-A14 | S | No promise on node layout of a given build, build quality, tie order of equal-distance hits, or non-opaque candidate order. | (absence across `rt-*.md` and the build pages) |
| RT-A15 | G | Destination and source structure memory must be in the structure resource state, scratch in the unordered-access state. | build-desc page :: Members (the "Important" notes) |
| RT-A17 | S | How raw title memory (no resource object, the console path the title uses) meets RT-A15, and whether it may overlap other data, is not stated for the console. | (absence; PC rule EXA: DXR spec :: Acceleration structure memory restrictions) |
| RT-A16 | EXA (PC spec; not restated by a kit page found) | A built structure keeps no reference to its inputs; structures are self-contained except top levels pointing at bottom levels; once built a structure changes only by an update; a top level must be rebuilt or updated before use whenever a bottom level it points at was rebuilt or updated. | DXR spec :: Data rules (`Raytracing.md:2001-2021`, `:2304-2306`) |
| RT-A18 | G | Top levels may ask for instance "pull-up" (TAPU), which copies bottom-level nodes **into** the top level and needs extra nodes the title allocates; this is a title-visible size input. | `.../rt-bvhbuilders.md` :: TAPU |
| RT-A19 | G | A build flag lets the builder rescale geometry to fit FP16 boxes (smaller, different layout); k-DOP data can be added to bottom levels (extra memory). Both change sizes and layout. | `.../rt-bvhbuilders.md` :: FP16, k-DOP |

Counts: G 14 (A1, A3-A11, A15, A18, A19, and A4 as one), L 2 (A2, A4b), S 3 (A13, A14, A17), REF 1 (A12), EXA 1 (A16);
21 ids. The UAV-barrier-after-build rule (used by D13) is EXA only: no kit build page found states it (KIT checked: the
build page Remarks speak of post-build info only).
**SILENT is not a licence**: A13, A14, A17 are counted (sec. 10); title-visible change there needs S1-S4 (sec. 11).

## 3. Representation today, the structures and their life

### 3.0 Representation today (CODE, `memory.rs:1-62` @54c909db1) — RT-M1..M6
- **RT-M1** With `VICTORY_BVH_BUILDER=1` (the RT launchers; code default 0, `release_defaults.rs:261` sets it) the DLL's
  builder programs run translated on the card and store through raw addresses. Structures and scratch **stay on the
  card**: a page outside title buffers lives in an **arena page** (64 KiB, ours, card copy); "an arena page is the only
  place a structure is whole". Title memory does NOT hold built console bytes for those ranges.
- **RT-M2** Residency: a page-directory per 64 KiB; pages are made ready before builder dispatches from what the host
  can see; other pages arrive via a once-a-frame fault read-back. **A page not there when touched is a lost access: the
  read gives 0, the store is dropped** — for a walker, an empty node.
- **RT-M3** Copy-back: only builder stores into title buffers of at most `BACK` = 256 KiB return to title memory (the
  post-build sizes, possibly small records). So put-back of builder bytes into title memory is **non-zero by design** today.
- **RT-M4** Title writes go up only as changed dwords; a packed (dehydrated) structure goes up whole when the builder
  reaches it; a packed structure is **gone** when its header is absent over `SWEEP` frames (its pages released);
  re-streaming a packed structure re-takes it (run light-3: in-place rehydrate is not idempotent). This is an existing
  lifetime mechanism (k5).
- **RT-M5** The builder runs **all or none**: `builder_runs()` false (switch off, a stage without host pipeline, one
  that cannot be bound) drops dispatches; `builder_rests()` stops it for the rest of the frame and the next
  (`pipeline.rs:611-640`); `BUILT` turns true once and never back (`:660`).
- **RT-M6** Walkers get one **global** word (`USER_STRUCTURES`, read at bind, `draw.rs:2007` -> `structures_walked()`
  `pipeline.rs:572`; emitted `intersect.rs:140-143`): no-hit for every node test of the dispatch, or read nodes. It is
  baked into the recorded list's root constants.

Consequences adopted below: the console representation = **arena pages (resident + built whole)**, not title bytes
(answers both refutes' P0-1); a record can be torn **today** without any native code (RT-M5: critical risk 1 already
reachable; sec. 4.1 P0, counter c12).

### 3.1 Kinds and lifetimes
| Kind | Made by | Changed by | Read by | Ended by (sec. 5) | Persistence |
|---|---|---|---|---|---|
| K1 runtime bottom level | Batched2X build, full (import; stage-1 thunk counts it) | update in place or src->dest (RT-A2); compaction (K4) | C1/C2 walkers; the DLL's top-level build (C3: bounds, and TAPU copies of nodes, RT-A18); update / copy sources (C3) | k1-k6 | **persistent** (GUESS; c1/c3 measure) |
| K2 runtime top level | Batched2X build (TOP), likely each frame into an instance-ring block (CNF CODE) | rebuild / update; **must follow any change of a bottom level it names** (RT-A16), including pulled-up node copies (RT-A18) | walkers | ring reuse after the title's fence (GX-A10); k1-k6 | per frame (GUESS) |
| K3 rehydrated prebuilt bottom level | batched rehydrate, in place (RT-A5) from a streamed source (RT-A6) | none after rehydrate; a re-stream = a new structure (RT-M4) | as K1 | k1, k5 (header sweep), k2 | while resident |
| K4 compacted / cloned copy | copy, COMPACT / CLONE | none | as K1 | as K1 | persistent |
| K5 serialized form | copy SERIALIZE / DESERIALIZE | none | title CPU / later deserialize | title | U_Lim: not seen (c1) |
| K6 single-geometry records (cube, quad) | build into a dedicated block (CNF CODE) | U_Lim | walkers | U_Lim | persistent (GUESS) |
| K7 post-build info (a title-visible number) | build with post-build descs, or emit (RT-A11) | each build naming the slot | title CPU via copy to readback (CNF CODE `size_copied`); today via BACK copy-back (RT-M3) | title | per call |
| K8 host-only data (ours): native BLAS/TLAS, positions pools, translated instance arrays | our layer | our layer, keyed to K1-K6 | replaced programs only | after the last reader's fence (D7) | mirrors its key |

Persistent kinds (K1, K3, K4, K6): a skipped or torn console build is **cross-frame corruption** (critical risk 1).

## 4. Producers and consumers (the census)

### 4.1 Producers (who writes a structure's console representation)
| # | Producer | Seen how | Status |
|---|---|---|---|
| P0 | **our own drop / partial run of builder stages** (RT-M5: `builder_runs` false, `builder_rests`, unbindable stage) — a *negative* producer: a build call whose bytes are not (fully) written | `pipeline.rs:611-660` sites | exists today; per-record "console build dropped / partial" state (D1) and c12 |
| P1 | DLL batched build (BLAS/TLAS, full / update) | import thunk + builder dispatches (`is_builder()` `pipeline.rs:211`) | observed (count) |
| P2 | DLL batched rehydrate | import thunk | observed |
| P3 | DLL copy (clone / compact / serialize / deserialize) | import thunk | observed; per mode owed (c1) |
| P4 | DLL exports not imported (unbatched build, two rehydrates) | not reachable through the import table (MEASURED strings) | U_Lim: GetProcAddress count (c7) |
| P5 | title CPU / DirectStorage writing rehydrate sources (RT-A6) | WT / DS; up as changed dwords or whole (RT-M4) | expected class; tagged (c4) |
| P6 | title copy commands whose destination overlaps a live record | copy translation (sites owed) | unknown class: invalidates (k3) |
| P7 | non-builder title shaders storing into a record | store side of the tap (c6) | unknown class: invalidates (k3) |
| P8 | our layer putting bytes into title memory over a record (copy-back BACK, landing, twin, bring-up) | RT-M3; LAND-CHANGED probe (not on this branch) | non-zero today for ≤ BACK buffers; baseline c11 |
| P9 | **title CPU writes into a live non-rehydrate record's range** (arena reuse by plain data: the likely B-3 case) | WT range check | unobserved: invalidates (k6) |

Inputs (vertex, index, instance arrays, transforms) are read by builds; a built structure keeps no reference to them
(RT-A16). GPU-written inputs (skinning, DMA) are invisible to WT (refute A P1-1): matters for option (b).

### 4.2 Consumers (who reads a structure)
Identification is **by program class at translation** (refute B P1-1), not by a flag that does not exist yet:
- **C1 node-test program**: translated host program's `user_data` holds a `USER_STRUCTURES` entry (CODE: emitted only by
  the node-test lowering, `intersect.rs:140-143`; pinned by `intersect_tests.rs:718`).
- **C2a by-address reader**: `root_srvs` holds `SLOT_MEMORY` (CODE, `intersect_tests.rs:711`) — loads through raw
  addresses, target unknowable before it runs (RT-M2: "a pointer a shader takes out of memory cannot be known").
  A `loads_by_address` classification beside `stores_by_address` (`pipeline.rs:698`) is **owed** (stage 2).
- **C2b bound-view reader**: plain loads through a view whose range overlaps a record; root views have no size
  (`pipeline.rs:396-430` doc), so only sized views can be checked by range.

| # | Consumer | Census closable? |
|---|---|---|
| C1 | title programs with node tests (incl. 2 pixel programs) | **yes as a program set**, once every created program is translated (census mode forces pre-translation; `translated()` is lazy, `pipeline.rs:259-300`) and `created == translated` (G3). **Which records a C1 dispatch reaches is not knowable** (runtime pointers + TLAS->BLAS instance pointers): U_Lim |
| C2a | by-address readers without node test (V-buffer hit-triangle reads, header reads) | program set: yes (same as C1). Target records: U_Lim |
| C2b | bound-view readers | per dispatch, for sized views only |
| C3 | the DLL's builder programs reading sources / bottom levels for a top-level build (bounds, TAPU copies) | yes: named in calls and instance arrays |
| C4 | title CPU reads of structure ranges | **no observer exists** (CODE: no read-trap for title ranges; pages shared with other objects): design owed, U_Lim. And under RT-M1 such a read returns title bytes, not built bytes, already today |
| C5 | title copy commands with source overlapping a record | yes once every copy translation site checks (sites owed) |
| C6 | our layer moving bytes (bring-up, copy-back, twin) | yes (our code) |
| C7 | title reading post-build info | one known path (CNF `size_copied`); today BACK copy-back (RT-M3) |

**Rule (brief): unknown consumer => no replacement.** Because C1 / C2a target sets are U_Lim, "unknown" is decided per
**program**, and a replacement is admissible only in the program-set form of D4 / D10 below.

## 5. Title-pool sub-allocation and keying

Facts (CODE, CNF for *their* exe hash; ours unverified, I_Lim to check by bytes): structure memory comes from
`xmem_alloc_wc_256_or_break` for one **structure arena**, each top level's instance-ring block, and the cube / quad
records; `xmem_free_bvh` returns memory **to the arena** when it owns it, else to the WC heap. Arena frees never reach our
HLE `XMemFree` (`xmem.rs:756`, CODE): our free hook sees whole blocks only (critical risk 3; B-3).

A record is keyed by **[dest, dest + extent)**. Extent = the size actually produced where known (compacted copies: the
post-build compacted size; builds: the prebuild result as an upper bound, RT-A1; rehydrate: the description's size).
A record whose true extent is not known may **never** go native-only (refute A P1-2). A record ends at the list
position of the first of:
- **k1** an XMemFree / streamed-range release covering any byte;
- **k2** a new build, rehydrate or copy whose destination overlaps it — except (i) an update with source == dest (RT-A2),
  (ii) an update src->dest where the record is the source (ping-pong pairs are tracked by (src, dest), refute A P2-1),
  (iii) copies, which first are checked against RT-A4b (an overlapping copy is a title error, counted, not a reuse);
- **k3** a P6 / P7 write into it;
- **k4** an arena free seen through a title-offset detour (optional, CNF's way, exe hash checked);
- **k5** `memory.rs`'s own end of a packed structure (header gone over SWEEP, or re-stream re-take, RT-M4): the two
  keyings are **one registry** — a page release by RT-M4 is k1 for every record on it; RT-M4 may not release pages a
  live native-only record names (refute A P1-3, B P0-1);
- **k6** a WT-observed title CPU / DirectStorage write into a live non-rehydrate record (P9); writes into a tagged
  rehydrate source are P5 and expected.

A **false k2 drop** of a native-only record (its extent overclaimed) loses data that has no console bytes and no
inputs: it is a counted **fatal** (run void), never a silent drop. A top level naming an ended bottom level is stale
(RT-A16) for every reader until rebuilt. An arena range freed and left unused while a stale top level names it is a
host-memory leak, not a wrong read (the title may not walk it: GX-A10 is its duty); bounded by c3.

## 6. Coexistence and the fallback (the user's rulings)

Two representations of one structure: **console** = arena pages, resident and built whole (RT-M1, RT-M2), readable
by C1 / C2 / C3; **native** = a host DXR structure in our buffers, readable only by replaced programs through RayQuery.
State is **per structure, per list position** (D1), not per frame.

**The fallback is not reversible by assumption.** Before a structure's console bytes stop being produced it satisfies
one of (user, 12-05, binding):
- **(a) console representation kept alongside**: the DLL keeps building it; native is extra. Cost **MEASURED** before
  it is the plan: DLL build card ms per frame and **arena pages held** (c9; RT-A10 is a model only).
- **(b) proven reconstruction, synced before the reader**: a **full rebuild** (not a replayed update chain) of the
  console bytes, proven **walk-equal** (or byte-equal) on a test ray set, recorded **ahead of the reader in the reader's
  own list** (or a fence the reader's queue waits on), with the pages made ready first (RT-M2). Available only if every
  input range of the recorded build is untouched since the call (outside WT writes, outside the c6 store tap and DMA) or
  was captured at call time (byte cost, I_Lim). GPU-written inputs without capture: (b) unavailable.
- **(c) complete consumer census before replacement**: in the **program-set form** only (sec. 4.2): every program of
  class C1 / C2a that exists in the title is either replaced or blocked by the D4 guard **before submit** while any
  record is native-only; C2b / C3 / C5 checked per dispatch / call. Per-structure (c) for C1 / C2a readers is U_Lim (their
  targets are unknowable statically and reachable through top-level instance pointers): not admissible.

## 7. Design rules (ours; stricter than the kit unless noted), status and tests

Status: **kept** (done and pinned by a test), **unproven** (designed, no test), **open** (needs a measurement or a user
decision). None of D1-D11, D13-D16 exists in code (0 `contract_rt_*` tests, CODE git grep, refute B).

| Id | Rule | Kit rule kept / broken / SILENT | Status | Test (must-fail case in **bold**) |
|---|---|---|---|---|
| RT-D1 | **Per-structure state, list-ordered, three axes**: (i) console: {resident + built whole / dropped-or-partial (P0) / absent / unknown}; (ii) native: {absent / valid / invalid}; (iii) reachability: a top level is console-valid only if every bottom level it names (edges from its instance array, read at its build; TAPU copies included) is console-valid. "Both" requires (i) = built whole. | keeps RT-A16, RT-A18; SILENT A17 | unproven | model `contract_rt_d1_state_by_list_position`: **a TLAS naming a BLAS whose console build was dropped must read console-invalid**; bytes test owed per persistent kind |
| RT-D2 | **No skipped persistent updates.** A build / update / rehydrate / copy into a persistent kind may lack its console bytes only if the record is native-only under D3 / D10. **Today's drop paths (P0)** on a persistent-kind build set the record console-invalid and the guard (D4) treats every reader as unknown for it; a stage-4 run with any such event in its window is void. Never decided per frame or per family toggle. | keeps RT-A16; LD-A1 territory -> S1 | open | run `contract_rt_d2_rest_marks_invalid`: **force `builder_rests` during a persistent build: the record must read console-invalid and c12 > 0** (positive control on the existing path); model: **live-toggle a console family after a skipped build: the guard must act before the walk** (needs the replacement-table toggle, owed) |
| RT-D3 | **Per-structure fallback tag** (a) / (b) / (c-program-set) set before native-only; precondition checked; untagged = console bytes keep being produced. | ours | open | model `contract_rt_d3_untagged_keeps_console`: **an untagged record must refuse native-only** |
| RT-D4 | **Record-time guard, enforced before submit (option c's prevention).** Decision at the **recording** of every title dispatch, draw, mesh draw and copy into a host list — sites: compute `draw.rs:4266`, indirect `draw.rs:5731` (@54c909db1; today they gate only cascade-alpha, `pipeline.rs:544`), **plus graphics draw, mesh and copy sites, owed** — because the guard word is baked into the recorded list (RT-M6) and a recorded list cannot be repaired at submit (I_Lim of our recording model). Rule: if the program is C1 or C2a, not replaced, and **any** record is native-only (program-set form, sec. 6c), or C2b / C5 overlaps a native-only record: fail safe, by preference (i) keep / restore console bytes recorded **ahead** in the same list with pages made ready (a or b), (ii) **refuse to submit** the list until a restore is recorded in a preceding list the queue waits on, (iii) **block the whole dispatch** (no-hit word: it is per dispatch, not per structure, RT-M6) and count it, (iii) allowed **only for cosmetic readers**; for the gameplay set (collision `caf96a32` and any program whose result reaches the CPU) only (i)/(ii), else native-only is refused. **Never** run over native-only bytes; **never** only report afterwards. Native-only transitions happen only at a **quiescent point**: no host list recorded under the older state version is unsubmitted (each list carries the state version it was recorded under; a mismatch at submit is a refusal, counted). | ours (user rulings 12-05 23:34); keeps GX-A4/A5 by recording the restore in the reader's order | open (stage-4 precondition) | model `contract_rt_d4_unknown_reader_stopped_before_submit`: **a C1 program not in the replacement table, recorded while one record is native-only, must not reach submit unguarded (blocked / restored / refused)**; same for a pixel-shader walker and a copy source; run (G8): **a deliberate unreplaced walker with the guard off reads native-only pages (tap > 0); with it on, tap = 0 and the decision count > 0** |
| RT-D5 | **Invalidation** at k1-k6 (sec. 5) and at any change of a bottom level a top level names (pointers or TAPU copies). An invalid twin is never read; readers get (i)/(ii) of D4 or (iii) where allowed. | keeps RT-A2, RT-A4b, RT-A16, RT-A18, GX-A10 | unproven | model `contract_rt_d5_overlap_drops_record`: **build B at [x, x+s), build C at [x+64, x+64+s) without a free: B ended, a TLAS naming B stale**; model `contract_rt_d5_cpu_write_invalidates`: **4-byte title write into B: TLAS naming B stale** |
| RT-D6 | **Keying by range and extent, one registry** with RT-M4; native-only refused for unknown extent; false drop of native-only = fatal. | keeps RT-A1-A3; GX-A31(a) SILENT | unproven | model `contract_rt_d6_arena_free_unseen`: **free to a fake arena (no XMemFree), overlapping rebuild: old record dropped by k2; with k2 off, two live records over one byte**; model: **RT-M4 page release under a live native-only record must be refused** |
| RT-D7 | **Native release after the last reader's fence** (lists naming it, including copy-back and page release paths). | keeps GX-A10, GX-A12 | unproven | model `contract_rt_d7_release_after_fence`: **free with a naming list in flight must be deferred** |
| RT-D8 | **Title-visible numbers.** Prebuild sizes stay the DLL's. Post-build info stays the DLL's while console bytes are produced; if skipped, the number the title reads is never smaller than the console structure's need (S2). Skipping also removes what BACK copy-back carried (RT-M3): census per ≤ BACK buffer before S1 / S2. | keeps RT-A1, RT-A3; SILENT A14 -> S2 | open (S2) | model `contract_rt_d8_compacted_size_not_smaller`: **a smaller host size must be refused** |
| RT-D9 | **No native bytes in title memory.** Measured against today's baseline (RT-M3: non-zero for ≤ BACK buffers, c11), not against 0. | keeps LD-A1 for non-structure bytes; structure ranges -> S1 | unproven; probe not on this branch | run `contract_rt_d9_no_native_putback`: **native-only record in a ≤ BACK buffer: put-back of native bytes = 0, while the baseline class stays as measured; positive control: a forced landing** (needs LAND-CHANGED's probe merged) |
| RT-D10 | **Replacement completeness (program-set form).** Native-only is allowed only while every existing C1 / C2a program (by hash, over the whole title set: `created == translated`) is replaced or guard-blocked per D4, C2b / C3 / C5 per dispatch / call, and C4 is a user risk under S1 (no observer: U_Lim). Empirical tap counts never prove "does not read"; they find readers. "Every walker of the frame replaced" is not enough. | ours | open | model `contract_rt_d10_unreplaced_c2a_blocks`: **an unreplaced V-buffer (C2a) program must keep records console or be blocked** |
| RT-D11 | **Query equivalence** for replaced programs: same hit set for opaque geometry within tolerance; edge ties and non-opaque order counted apart; collision exact. | SILENT A14 -> S3 | open (S3) | run: HOST-RT-1 R1 / R2 compare mode; **mask flip in the host TLAS: disagreements > 0** |
| RT-D12 | **Off is byte-identical** (stage 1 binding only). | keeps all | kept for stage 1 (`off_binds_as_before`, bvhbuilder.rs:146, M3 caught); not extended to later stages | built |
| RT-D13 | **Ordering of native work**: host build at the DLL call's list position; UAV barrier on the structure before any reader (EXA); cross-queue readers wait on a fence. | keeps GX-A4, GX-A5; barrier rule EXA | unproven | model `contract_rt_d13_barrier_after_build`: **build then reader without barrier: refused** |
| RT-D14 | **Census frames are builder-whole frames.** c1-c3 lines carry `builder_whole_frames / builder_rest_frames`; gates count whole frames only; records from dropped frames are console-invalid (D1). | ours | unproven | run: **a forced `builder_rests` frame appears in the line** |
| RT-D15 | **Configuration named.** Every gate's evidence comes from the shipping RT launcher (`VICTORY_BVH_BUILDER=1`) with `VICTORY_HOST_RT=count` or later arms; code defaults are 0 for both (CODE `hostrt.rs parse_mode`, `release_defaults.rs:261`). | ours (reachability rule) | unproven | `contract_rt_d15_launcher_keeps_rt`: **dropping either variable from the RT launcher's lines fails** |
| RT-D16 | **Gameplay readers** (collision `caf96a32`; any program whose results reach title CPU code) are never blocked (D4 iii) and are held to exact hits (D11). | ours | open | model: **D4 on a gameplay-class program must choose (i)/(ii) or refuse native-only** |

Stricter than the kit: D1-D4, D6, D10, D14-D16 have no kit counterpart (the console never had two representations);
D2 and D5 are stricter than RT-A16 because they also cover plain loads, copies and our own drop paths.

## 8. Code map (where today's code meets each rule) — @54c909db1
| Rule | Site | Implements / assumes / violates |
|---|---|---|
| RT-M1-M4 | `crates/victory-gpu/src/memory.rs:1-62` | console representation = arena pages; BACK copy-back; header sweep |
| RT-M5, D2, D14 | `pipeline.rs:396-430` (doc), `:611` `builder_rests`, `:631` `builder_runs`, `:660` `BUILT` | **violates D2 today** for persistent builds caught in a drop/rest (no record state) |
| RT-M6, D4 (iii) | `draw.rs:2007`, `pipeline.rs:572` `structures_walked`, `intersect.rs:140-143` | global word only: D4 (iii) is per dispatch |
| D4 sites | `draw.rs:4266`, `:5731` -> `pipeline.rs:544` `skips_dispatch` | precedent only (one hash, compute / indirect kind 2); draw, mesh, copy sites absent |
| C1 / C2a ids | `intersect_tests.rs:711` (SLOT_MEMORY), `:718` (USER_STRUCTURES); `pipeline.rs:698` `stores_by_address` | ids exist; `loads_by_address` absent |
| census denominators | `pipeline.rs:259-300` `translated()` lazy | `created == translated` needs forced translation |
| k1 | `victory-hle/src/modules/xmem.rs:756` `XMemFree` | sees whole blocks; arena frees invisible |
| P1-P3, c1 | `victory-hle/src/modules/bvhbuilder.rs`, `victory-gpu/src/hostrt.rs` (54c909db1: frame line + NOT OBSERVED) | observed; HOST-RT-REVIEW-1 P1-1 answered |
| C4 | none | no observer (U_Lim) |

## 9. Stage gates: what must exist before stage 4 may start

All on the configuration of D15, builder-whole frames only (D14), each with a positive control that fired in the same
run, over the **named scene list**: shop front (matched-pair spot), driving, interior, water near lights, a cutscene,
and a mission restart (RT1b's water / cloud-cube scene), each at least 1,800 frames.

| Gate | Evidence | Counter |
|---|---|---|
| G1 structure census | calls per kind per frame; persistent vs per-frame; records alive per kind | c1, c3 |
| G2 sub-allocation | k2 overlaps without free, k1 covers, k5 releases, k6 writes, records with no end ever | c3, c4 |
| G3 C1 / C2a program set closed | `created == translated` (forced pre-translation in census mode; load CPU cost measured); hashes listed; set vs replacement table, difference named | c8 |
| G4 C2 readers found | tap (C2a programs only) per hash per scene; zero only counts with `programs_executed` beside it | c2 |
| G5 C5 / C7 / C4 | copy overlaps and post-build reads with positive controls; C4: observer **design owed** — G5 for C4 is met only by the user accepting the named risk under S1 | c5, c4 |
| G6 producers closed | P4, P6, P7, P9 counted; non-zero reopens the census | c6, c7, c4 |
| G7 cost of (a) | DLL build card ms + arena pages held; **tap off** (separate run from G4) | c9 |
| G8 guard stops | D4 model test green; run: decisions by outcome, deliberate unknown reader as positive control | c10 |
| G9 torn builds | c12 = 0 in the window, or each torn record console-invalid and guarded | c12 |
| G10 user sign-offs | S1-S4 (sec. 11) | — |

Until G1-G10 hold, stages 1-3 continue (user: authorized) and only console programs read console bytes.

## 10. What stages 2-3 must count (observer counters)

Each printed per 120 frames **and at exit, even at zero** (no line = NOT EXERCISED; 54c909db1 does this for c1), each
saying which path it covers, with a positive control on that path in the D15 configuration:
- **c1 calls by kind** (build full / update in place / src->dest, BLAS / TLAS, rehydrate, copy per mode); control:
  builder dispatches > 0 and **builder-classified pipelines = 53** printed (the `spills()` heuristic can drift).
- **c2 read tap**, C2a programs only (by-address loads; bound views go through the binding check), wave-aggregated
  atomic or 1-in-N sampling, **budget < 1 ms card per frame measured with tap on vs off**; never in the G7 run;
  prints `programs_created / translated / executed`; control: a known walker shows node-test reads > 0. A **run**
  observer, not a cargo test.
- **c3 records**: alive per kind; k1-k6 events by kind; exact-address reuse apart; records alive > N frames with no
  build; top levels naming an ended bottom level; false k2 drops of native-only records (must be 0; fatal).
- **c4 title CPU / DS writes** on record ranges (WT), rehydrate sources (P5) apart from P9; CPU **reads**: observer
  design owed (U_Lim; candidate: guard pages on structure-only pages, or sampling; cost bound first).
- **c5 copies** with source or destination overlapping a record (C5 / P6), RT-A4b overlaps, post-build reads (C7);
  control: the known post-build size copy.
- **c6 non-builder stores** into records (P7) from the tap's store side; control: builder stores counted apart, > 0.
- **c7 builder DLL entry use** (GetProcAddress names; imports bound vs called).
- **c8 programs by class** (C1 / C2a / both) by hash, `created / translated / executed`, vs the replacement table.
- **c9 option (a) cost**: DLL build card ms per frame (cardzones builder group), arena pages held for structures.
- **c10 guard decisions** (dry run, count only): would-restore / would-refuse / would-block by program class and
  record kind, evaluated at the recording site; gameplay-class programs apart.
- **c11 put-back by destination class**: builder bytes returned to title memory, > BACK buffer / ≤ BACK buffer / arena.
- **c12 torn builds**: build calls of persistent kinds in frames with `builder_runs` false or `builder_rests`.

## 11. Open decisions for the user
- **S1** May records meeting D3 + D10 stop receiving console builder bytes (arena pages) while the title CPU-read
  risk stays unobserved (C4 design owed) — or must a CPU-read observer exist first?
- **S2** May the compacted-size answer be the host's (D8: never smaller than the console's), and, only under option A,
  the prebuild sizes?
- **S3** May results differ in edge-tie order (counted apart from disagreements, bar on disagreements) and non-opaque
  candidate order, with collision exact?
- **S4** CNF code (GPL-3.0-or-later) with attribution, XCL-derived parts excluded.
- Left open as the brief asks: R1-vs-S3 tie order (S3) and the post-build compacted size (S2).

## 12. Refutes and answers (CONDUCTOR step 3-4; one round)
Both: **BUILD WITH CHANGES** (may not gate stage 4 as draft 1). Notes: `notes\current\RT-CONTRACT-REFUTE-A.md`,
`notes\current\RT-CONTRACT-REFUTE-B.md`. Neither used graphify or Exa (said so); both read code and kit directly.
| Finding | Answer in draft 2 |
|---|---|
| A P0-1 / B P0-1 representation = card arena pages, residency, BACK, header sweep | sec. 3.0 RT-M1-M6; D1 axis (i); option (a) cost in arena pages; D9 vs baseline c11; k5 one registry |
| A P0-2 per-record (c) unenforceable (runtime targets, TLAS->BLAS pointers) | sec. 4.2 classes; sec. 6 (c) program-set form only, per-structure (c) U_Lim; D1 axis (iii) reachability; D4 "any record native-only" |
| A P0-3 existing drop / rest paths tear persistent records | P0 producer; D2, D14, c12, G9; code map marks it a violation today |
| B P0-2 D4 sites are a precedent; no-hit is global | D4 rewritten record-time, sites listed with owed ones, (iii) per dispatch; refuse-to-submit + quiescent transitions |
| A P1-1 (b) with GPU-written inputs | sec. 6 (b): full rebuild, walk-equal, inputs untouched or captured, else unavailable |
| A P1-2 extent over / under claim | sec. 5 extent rule, unknown extent refused, false drop fatal |
| A P1-3 two keyings | k5, one registry, RT-M4 may not release under native-only |
| A P1-4 / B P1-6 CPU / DS writes missing | P9, k6, test |
| A P1-5 BACK copy-back carries console bytes | RT-M3, D8, D9, c11 |
| A P1-6 record vs submit order | state version per list, refusal on mismatch, quiescent transitions (D4) |
| A P1-7 block is data loss for gameplay | D4 (iii) cosmetic only; D16 |
| A P1-8 / B P1-5 blind observers, no CPU-read observer | sec. 10 path per counter; C4 U_Lim, S1 reworded |
| B P1-1 no node-test flag | ids from `user_data` / `root_srvs`; `loads_by_address` owed; forced translation |
| B P1-2 D10 vs U_Lim | D10 program-set form; tap finds, never proves |
| B P1-3 vacuous gates | denominators, named scenes, whole frames |
| B P1-4 tap cost / observer effect | budget, sampling, separate G4 / G7 runs, run test |
| B P1-7 builder whole frames | D14 |
| B P1-8 default configuration | D15 |
| P2s | A2 / A4b / A5 / A15 split (A17) / A16 re-tag / A18 / A19 / cite shas / model-test labels / code map added; Struck list: "C1 flag set on every translated program" (draft 1 sec. 4.2) and "lifetime from xmem frees" (HOST-RT-1) withdrawn |

Not answered by text alone (stay open): every "owed" item (draw / mesh / copy guard sites, `loads_by_address`, forced
translation, the tap, the CPU-read observer design) is stage 2-3 work; S1-S4 are the user's.

## 13. Not checked (plainly)
- Nothing built or run. Only c1 exists (stage 1 + 54c909db1).
- CNF's arena / offsets are for CNF's exe hash; ours not compared.
- Serialize / deserialize use, separate post-build emits, title CPU reads of structures: unobserved.
- The quiescent-point rule for native-only transitions (D4) may cost a drain per transition: unmeasured (I_Lim).
- No second refute round on draft 2 (brief: answer once, no recursive cycle); draft 2's new rules (D14-D16, quiescent
  transitions, k5 registry) are unrefuted.
