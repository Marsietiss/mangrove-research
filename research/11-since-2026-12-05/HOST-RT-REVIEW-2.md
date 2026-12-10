# HOST-RT-REVIEW-2: independent review of 9af35c058 (max/host-rt, HOST-RT-1 stage 2, VICTORY_HOST_RT=shadow)

Reviewer: HOST-RT-REVIEW-2 (Opus 5.5, read-only). 2026-12-06 08:58. No code changed, no cargo, no game.
Sources: code read from `git -C build-host-rt show 9af35c058` and the worktree at that head (graphify-code MCP
connected; the files were read directly because the review is of one new 1.5k-line file not yet in the graph snapshot).
Kit: GDKX 10.0.26100.9661 tree `[kit-dir:853ea33f]:24670-24671` (build
flag values) and the kit graph (BuildRaytracingAccelerationStructure / Batched2X pages found, contents not needed
beyond the header). Exa: DXR functional spec ([REDACTED: kit text]: GPU memory
read at execution; PERFORM_UPDATE rules; instance descs in NON_PIXEL_SHADER_RESOURCE). Contracts: CP-A25, GX-A10/A12,
RT.md (k2, k6, RT-A5).

## Verdict: FIX FIRST

Two small fixes (P0-1 a constant and its test; P1-1 three clamps in a shader) before the first shadow run. With
them the run is worth making as a COST run; the P1s below either must be read off the run's line (P1-3, P1-4) or
block stage 3 only (P1-5).

## P0

### P0-1 `ALLOW_UPDATE` is 0x2 (that is ALLOW_COMPACTION); D3D12 and the kit say ALLOW_UPDATE = 0x1
- Site: `crates/victory-gpu/src/hostrt/build.rs:73` `pub const ALLOW_UPDATE: u32 = 0x2;` used by `signature`
  (:101), `choose` (:133), the kept flags (:1405). Kit `d3d12_xs.h:24670` `..._ALLOW_UPDATE = 0x01`,
  `:24671 ..._ALLOW_COMPACTION = 0x02`; DXR spec the same.
- Sequences:
  (a) Title builds a skinned BLAS with ALLOW_UPDATE (0x1), no compaction (the usual pairing), then asks
  PERFORM_UPDATE each frame. `choose` sees source flags & 0x2 == 0 -> `FullNotUpdatable` -> every host update is a
  full build. The line reports "source not updatable" and bottom full; the stage's one output (what building twice
  costs, update vs rebuild) is overstated and mislabelled.
  (b) Source built with ALLOW_COMPACTION (0x2) but not ALLOW_UPDATE, title asks PERFORM_UPDATE (title-illegal, but
  nothing here checks it): `choose` -> Update; prebuild (:1382) is taken with flags lacking 0x1, so
  `UpdateScratchDataSizeInBytes` may be 0 -> scratch slot of 256 bytes (:1403) and an update of a structure built
  without ALLOW_UPDATE: an invalid DXR call (UB; device-removal class on the card). Reachable only if the title
  breaks the console rule (U_Lim whether it does).
  (c) `signature` masks 0x2 out instead of 0x1: compaction changes are ignored in the update-compatibility check
  (the spec requires all flags but ALLOW_UPDATE/PERFORM_UPDATE to match), ALLOW_UPDATE differences are compared.
- Tests: `tests.rs:209-234` use the symbol, so they pass with either value: vacuous for this bug.
- Smallest fix: `ALLOW_UPDATE = 0x1`; one test that pins it to
  `D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE.0` from the windows crate (must fail at 0x2),
  and one literal-valued `choose` case (source flags 0x1 -> Update; source flags 0x2 -> FullNotUpdatable).
  Optional hardening: refuse (count) an Update whose prebuild says `UpdateScratchDataSizeInBytes == 0`.

## P1

### P1-1 Decode pass and decoded indices are unbounded: out-of-range reads on raw GPU addresses (device removal risk)
- `DECODE` (`build.rs:382-416`) reads through a ROOT SRV (no bounds) at `12 + 16*(tri>>21)` without clamping the
  record index to `blocks`, and at `at + 2*(base+corner)` without clamping to the length `packed_len` checked; its
  16-bit outputs are never clamped to `VertexCount`, so the build then reads `vertex + index*stride` unbounded.
- The bounds check (`plan_geometry` :1129-1130, `c.left(at) >= len`) uses the header read from CPU memory AT THE
  CALL (`packed_len(&Safe, ...)`), while the pass reads the copy as refreshed AT SUBMISSION (CP-A25). Sequence:
  title calls Batched2X, then (legally, CP-A25 freedom up to its submit) rewrites or streams the packed index
  buffer with more blocks / other bases (or the bytes are GPU-written and not final in the copy) -> the pass reads
  past the copy's end, or emits indices up to 0xFFFF -> the BLAS build reads up to 65535*stride past the vertex
  copy -> GPU page fault -> DXGI device removed on the 5080. Class: U_Lim (whether the title ever does it is not
  known; valid console data stays in bounds).
- Smallest fix: pass `blocks_at_call`, `len` and `vertices` in the spare constants; in the shader clamp the record
  index to `blocks-1`, every byte offset to `len-2`, every output index to `vertices-1` (count nothing on the card;
  a CPU check at record time that the header still equals the call's header, else refuse `Unreadable`). Add a WARP
  case with a corrupt record index that must not read out of range (expect clamped output).

### P1-2 Shadow mode makes copy-path copies the title never asked for, and that changes title-memory paths
- `plan_geometry` -> `crate::shadow::find_any` (`shadow.rs:12213`) MAKES a copy on first use. `Shadow::new` tells
  `crate::lazy::copy_made` and `crate::wcnoback::copy_made` (`shadow.rs` ~6830; `lazy.rs:277-294` sets
  `off = "another copy holds part of its memory"`; `wcnoback.rs:314` spoils the range). Sequence: a vertex buffer
  read only by the builder (or streamed rehydrate geometry) lies in memory a lazy slot / a left-on-card copy holds;
  the shadow build's first ask makes a window over it -> that slot turns off for the launch, the left-on-card copy is
  copied back. Not a wrong byte (the eager path is the safe default), but a title-memory behaviour change the
  commit's "nothing the title can see changes" and "Contracts: SILENT" do not mention, and a confound in any
  shadow-vs-count A/B (cost lands on the copy path, not on the shadow line).
- Every such window is also refreshed at each submission (`defer_refresh`): CPU time spent in `Host::submit`, not in
  `GatherNs` / `RecordNs`. The line's "our CPU ms" therefore under-reports the cost (absence of observation).
- Smallest fix: count copies made by the shadow builder (find_any miss -> made) and the refresh bytes/ms of
  builder-only ranges on the shadow line; log a lazy-slot/wcnoback off caused by it. Optionally `peek` first and
  refuse `NoVertexCopy` when no copy exists (then the run measures builds on what draws already copy).

### P1-3 "host builds" are RECORDED builds, card cost is not observed unless VICTORY_CARD_TIMES=1
- `S::BottomFull` etc. are added at record time (`build.rs:1455-1468`), before anything executes; with
  `VICTORY_THIN=0` (the default, `list/thin.rs:55`) recording is at the title's call. A list that is reset or never
  submitted, or a device removal, still shows "N host builds". The line ends with
  "card ms: the card-times line ... (VICTORY_CARD_TIMES=1)" whether or not that switch is on: with it off the run has
  zero card evidence but the line reads as if the cost were elsewhere (vacuous-zero rule).
- Smallest fix: the line says "card ms NOT MEASURED (VICTORY_CARD_TIMES off)" when off; rename "host builds" to
  "host builds recorded"; and (cheap) a postbuild CURRENT_SIZE write for one structure per window read back at
  landing, as a positive control that a host build executed.

### P1-4 Record extent is the host size: tightly packed console arenas drop neighbours as "overlapped"
- `put` (`build.rs:625-630`) uses `[dest, dest + host buffer size)`. Known (refute A P1-2) but its stage-2 effect is
  not stated: if the 5080's structures are larger than the console's, a BLAS put drops the record of the next BLAS
  in the arena -> later TLAS instances name no host structure (mask 0, cheaper TLAS) and later updates become
  `FullNoSource`. Both distort the cost the run is for. Counted (`overlapped`, `naming no host structure`), so the
  run can see it.
- Smallest fix: overlap among builds by start only (extent = STRUCTURE_ALIGN, or the DLL's own prebuild size when the
  stage-1 counter has it for these inputs), frees by range as now. Until then: the run must read `overlapped` ~ 0.

### P1-5 (stage-3 blocker, not a stage-2 run blocker) Transforms and instance descriptions are CPU bytes at the call
- `gather` (`build.rs:742-803`) reads instance descs and 3x4 transforms with ReadProcessMemory at the call. The DXR
  spec and the console both read them on the GPU at execution; CP-A25 lets the title write them after the call and
  before its submit, and GPU-written instance buffers (culling) are never seen. The structures are wrong in exactly
  the dynamic case. Harmless while nothing reads (stage 2); before stage 3: take transforms from the copy path
  (find + refresh at submission, the geometry route) and build the instance array by a small pass that rewrites the
  BLAS address on the card from the refreshed copy.

## P2
- P2-1 `copied` (`build.rs:858-862`) sends every copy mode to a clone; the comment says "other: not built".
  SERIALIZE / VISUALIZATION modes become a host record at a blob's address, counted as `copies clone`. Fix: modes
  other than 0/1 -> count `refused: mode` and `stale(dest)`.
- P2-2 Vertex format 16 is always taken as the console's quantised format (`build.rs:1099`); a true DXGI
  R32G32_FLOAT geometry would be decoded from a "header" 32 bytes before its buffer. Count it apart (header sanity:
  mode <= 2, finite scale) or refuse.
- P2-3 `record_builds` / `record_copy` return without counting when `ready()` is Some but `host()` is None
  (:1236-1238, :1479-1481): impossible today, but it would make `Recorded` > built + refused silently.
- P2-4 Off and count are not literally zero work: `watch.rs` free/unmap hooks and `frame_tick` now call `mode()`
  (a OnceLock read) in every mode. No GPU work, no state, no title-visible change; mention it, do not fix.
- P2-5 Earlier findings still open by design (labelled in the commit): refute A P1-6 (record order != GPU order),
  refute A P1-4 / B P1-6 / RT.md k6 (title CPU / DirectStorage writes into a live record's range: records end only on
  our xmem free/unmap and on overlap; arena reuse is unseen). Harmless while nothing reads; stage 3 must close k6.

## Answers to the seven questions

1. Title memory / title-visible state. No title memory written by the new code: decode outputs, scratch, structures
   and uploads are ours (`card_buffer`, `l.scratch`). Barriers touch only our resources (global UAV barriers and the
   decoded buffer's transition). Command-list state: the passes set compute root signature, pipeline and root
   arguments; `list::external` -> `run_external` (`list.rs:191-199`) calls `State::replay` when `record` returns
   true, which zeroes `host_pipeline`, `host_roots`, `host_heaps` (`draw.rs:2050-2055`) so the title's next
   draw/dispatch sets all of them again. Every path that records returns true (checked :1265-1299, :1409-1417,
   :1469, :1513). Descriptor heaps are not touched (root descriptors only). Not broken. The one title-path change is
   P1-2 (copies made by our asks switch lazy / left-on-card off for that memory).
2. Lifetimes. Scratch, decoded buffer, structure buffers, sources and held bottom levels are `HostList::keep`'d
   (:1296, :1419, :1437-1446, :1507-1509); the host list goes with `Detached` to its execution; upload scratch is
   released at landing. Dropping a record drops our Arc only. I could not build a sequence where a buffer is freed
   while a recorded list still uses it. A record can outlive the memory it describes (P2-5: unseen arena reuse; and
   P1-4 drops valid ones); with no reader this yields wrong-but-valid structures, not invalid calls, provided the
   title keeps the console's own update/build order (GX-A10/A12). Residual U_Lim: a list the title records but never
   submits leaves a record whose buffer was never built; a later update from it / TLAS over it reads unbuilt memory.
3. Geometry bytes. Vertex/index bytes are the copy's bytes at OUR submission (CP-A25 duty kept: everything written
   before the title's submit). The DXR spec reads GPU memory at execution, the kit puts no earlier sampling point on
   the builder (CP-A2: no page gives the GPU read moment), so submission-time bytes are the right approximation.
   But the packed-index LENGTH and the transforms/instances are taken at the CALL (P1-1, P1-5).
4. Update vs rebuild: the rule set is right in shape (source ALLOW_UPDATE, same counts/formats/flags, in place only
   when source == dest, out-of-place size = source size, scratch = UpdateScratch) but uses the wrong bit (P0-1).
   Mixed 53 + 16 in one geometry: refused `Format`, counted, `stale(dest)` (:1134-1138, :1223-1226): fails closed.
   Compaction: done as a clone of the source's host size, counted `compact done as clone`: valid DXR, counted; other
   copy modes are not refused (P2-1).
5. Off and count: no new work on the GPU or in title memory; `interpose` binds only when `counts()`; build/rehydrate/
   copy/freed bodies run only for `Shadow` (hostrt.rs diff). Only a OnceLock read per free (P2-4).
6. The line: NOT EXERCISED (asks == 0), SENT, NOT RECORDED, NOTHING BUILT are right and tested
   (`the_line_says_not_exercised`, with a built case that must not say them). It can report builds that never
   executed and implies a card cost line that may not exist (P1-3). Tests: no test builds a real structure; the
   update test cannot catch P0-1; the WARP test has a must-fail (the other swap) for indices, none for positions
   (a mode swap would show as a value mismatch, so it can fail) and none for out-of-range data (P1-1).
7. Device removal on the 5080: P1-1 (unbounded reads in the decode and through unclamped indices) and P0-1(b)
   (update of a structure built without ALLOW_UPDATE, under title misuse) are the two routes found. Checked and not
   broken: 256-byte scratch and structure alignment, scratch in UAV state, structures created in
   RAYTRACING_ACCELERATION_STRUCTURE state with ALLOW_UNORDERED_ACCESS, decoded buffer UAV -> NON_PIXEL_SHADER_RESOURCE
   before the builds, transforms / instances in upload memory (GENERIC_READ, 256-aligned >= 16), bottom levels then a
   UAV barrier then top levels then a UAV barrier, no source/dest overlap out of place (:1392, :1495), null BLAS for
   unresolved instances (valid per spec), instance flags cut to 0x0F, vertex alignment per component and stride,
   R16 index output 256-aligned, prebuild taken with the same inputs as the build (minus PERFORM_UPDATE, as the
   spec asks).

## What a first shadow run must show to count as EXERCISED (after the fixes)
- The `ready (tier 1.1, both decode passes made)` line once; no "no buffer" / device-removed lines.
- Count-mode stage-1 asks and the shadow `asks` agree per window (positive control that the thunks feed shadow).
- `host builds recorded > 0` with `bottom full`, `top full`, and (if the title asks updates) `bottom update > 0`;
  `updates built full: source not updatable` near 0 after P0-1 (it is the bug's signature before).
- `VICTORY_CARD_TIMES=1` on, and the card-times line has a non-zero kind "host ray tracing (shadow)"; otherwise the
  run is NOT EXERCISED for cost.
- `overlapped`, `naming no host structure`, `refused: format/no vertex copy/no index copy` read and quoted: if any is
  a large share of asks, the cost number is a lower bound and says so.
- Copy-path line before/after (copies made, refresh bytes) so the P1-2 cost is visible.

## Earlier findings: answered / open
- HOST-RT-REVIEW-1 P1-1 (zero calls give no line): answered for shadow (NOT EXERCISED head).
- HOST-RT-REVIEW-1 P1-2 (thunk pass-through tests): `shadow_binds_the_same_four` added; pass-through unchanged.
- Refute A P1-1 / B (GPU-written inputs): geometry answered by the copy path (GPU writes in the same list are in the
  copy); transforms/instances open (P1-5).
- Refute A P1-2 (extent): open, now with a stage-2 cost effect (P1-4).
- Refute A P1-6 (record order vs GPU order): open, labelled in the commit; harmless without a reader.
- Refute A P1-4 / B P1-6 / RT.md k6 (title writes into live records): open (P2-5).
- Refute A/B P0s on readers (D4, C1/C2, representation): out of scope for stage 2 (no reader); still open for stage 3.

## Tried and could not break
Command-list state after our passes (replay), lifetimes of every buffer through Detached lists, title-memory writes
(none), off/count behaviour, barrier order bottom -> top, overlap rules for out-of-place updates and copies,
alignment of every address handed to the build, NOT EXERCISED / SENT, NOT RECORDED heads, mixed-format refusal
failing closed.
