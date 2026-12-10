# DC-SCHED-1: GPU scheduling census + the buffer-barrier narrowing (qwen4-max, 12-10; no game)

Branch `perf/larp-dc-sched-1` (worktree `W\larp-dc-sched-1`, from `perf/larp-defer-lists` c9f4408).
Track: the user's "GPU scheduling" (DECONSOLE-USER-1210 sec. 3). Reconstruct the resource dependencies
between passes, classify every barrier REQUIRED vs NARROWABLE, rank by the census, build the census,
then implement the top-ranked change behind a switch with a native differential test, a planted
must-fail case and a rejection criterion written first.

Labels: KIT (a console guarantee, rule id) / MEASURED (a named run/row) / CODE (file:line in
`W\larp-dc-sched-1` @ c9f4408 + this branch) / EXA (web, untrusted) / GUESS (method written).
Limits: H_Lim / I_Lim / U_Lim. **No H_Lim found**; every limit below is I_Lim or U_Lim.

## 0. Short answer

Larp's title records its orderings as **enhanced barrier groups only** (`BarrierX`; CODE barriers.rs
module doc L3, list.rs `barrier_groups` L2655). In that path **every title BUFFER barrier becomes a
GLOBAL barrier** with the title's sync/access but **its resource/offset/size discarded** (CODE
barriers.rs `read` GROUP_BUFFER loop: `Global { sync: r.sync, access: r.access }`, `read.take(g)`).
A global barrier's access scope is **every resource**, and `host_access()` widens any pair a global
barrier cannot carry to COMMON/COMMON (all access). The kit says this is exactly the superfluous
flush: a legacy/global UAV barrier flushes pixel+vertex+compute even when only compute is in flight
(KIT [kit-ref:9e5961b5] "[REDACTED: kit quote]" L335-370). The legacy `barrier()` path
also pushes one null-resource global UAV barrier per call that names a buffer (CODE list.rs:1098-1106),
but the title uses the enhanced path, so that one is likely inert here — **the census counts both to
prove which is exercised** (the reachability rule).

The change: name the buffer's host card resource. A title buffer whose whole range lies in the **fed
graphics heap** is held by that heap's **one** host card buffer (CODE heapfeed.rs `card_buffer` L798,
`holds` L777 "another title buffer inside the heap shares its copy"; shadow.rs `fed` L122). So a
`D3D12_BUFFER_BARRIER` on that card resource at the translated offset, with the title's **sync
unchanged** (the GX-A5 ordering edge) and the title's **access kept** (a buffer barrier takes any
access, so no COMMON widening), narrows the cache/visibility scope from every resource to that range.
Everything not uniquely nameable stays a global barrier. Default off = the old stream byte-for-byte.

**RECOVERABLE: GUESS 0..-1.0 ms card** (LARP-RQ-CARD-1 C7; COMPUTE-DECOMP-1's 5 µs/dispatch floor ×
445-623 dispatches = 2.2-3.1 ms launch+drain, U_Lim how much is drain). On NVIDIA a resource-named
barrier with SYNC_ALL still waits for all earlier work (NARROW-BARRIERS-1 sec. 6, EXA/spec): the gain
is the **cache-flush scope**, not the wait, until the census's sync distribution says otherwise. U_Lim
until MAX measures.

## 1. Rejection criterion (written BEFORE any measurement)

Reject the narrowing change if **any** of:
1. card time saved at the waterfront night spot < **0.2 ms** (A/B `LARP_CARD_TIMES=1`, 90 s/arm,
   matched draws; plain frame at matched draws is the real judge, CARD_TIMES adds ~2 ms instrument);
2. **any** picture difference in the 30-frame contact sheet + A-B-A blink (foliage/shadow/water crop);
3. the native differential test exceeds tolerance (resource-named output != global output, any element);
4. the planted missing-barrier case does **not** fail (the test cannot detect a missing ordering edge);
5. the census shows **0** nameable fed-heap buffer barriers at the spot (NOT OBSERVED, not "no gain" —
   the change is inert there; do not ship it on a vacuous zero).

## 2. Dependency reconstruction + barrier classification (CODE + KIT)

The title's ordering edges are its barrier groups' **sync** scopes (SyncBefore>SyncAfter). GX-A5
(docs/contracts/GX.md; COMPUTE-DECOMP-1 L109): without a fence/flush/barrier, producer and consumer
work may overlap and caches are not coherent. **Every sync scope is an ordering edge the title relies
on: REQUIRED, never narrowed.** What is narrowable is the **access/resource scope** (which resources'
caches are flushed/invalidated), not the sync.

| barrier kind (site) | what it orders | class | proof / kit rule |
|---|---|---|---|
| enhanced TEXTURE entry (barriers.rs `read.texture` L777) | a host texture's layout+access, resource-specific already | REQUIRED as-is | already names the resource; GX-A5 kept; no change |
| enhanced BUFFER entry → GLOBAL (read GROUP_BUFFER) | the title's sync over **all** resources' access | **NARROWABLE** (access scope) | the buffer's bytes are in the fed heap's one card buffer (heapfeed `holds`/`card_buffer`); name it → buffer barrier, sync unchanged (GX-A5 kept), access narrowed to the range (KIT enhanced-barriers L335-370: resource-named flush avoids the superfluous global flush). Not fed-heap → REQUIRED global (several host copies may hold the bytes: shadow/heapfeed/pieces, module doc L11-15) |
| enhanced entry SyncBefore/After NONE (read.take L833-836) | nothing | already DROPPED | old path drops it; narrowing keeps the drop (test `narrow_keeps_the_drop_decision`) |
| enhanced unknown group/value → FULL (SYNC_ALL) | everything | REQUIRED | conservative full barrier; never narrowed (unknown = unsafe to name) |
| depth-twin global (read.texture twin L803) | the colour twin's writes/reads | REQUIRED | the twin is the layer's; not a title buffer; unchanged |
| legacy `barrier()` global UAV for a buffer (list.rs:1103) | all shader writes | NARROWABLE in principle, **likely inert** (title uses enhanced) | census counts `pushed-global-for-buffer`; if 0, NOT OBSERVED. Not changed this task (the enhanced path is the live one) |
| legacy transition/aliasing/resource-UAV (list.rs `host_barrier`) | texture layout / alias / UAV | REQUIRED | mapped to enhanced texture barriers or host copies; unchanged |
| title cache-flush sync 0x418 (list.rs `sync_cache`) | nothing recorded (host barriers make memory visible) | REQUIRED (no-op) | module doc L2076; counted, not changed |
| title wait sync 0x420 (barriers.rs `sync_wait` FULL) | all earlier work | REQUIRED | a wait the title relies on; GX-A5; counted, not changed |
| layer's own waits (barriers.rs `Wait`: CopyBefore/Between/After, ClampAfter, Dump) | the layer's copies/clamp/dump | REQUIRED (host-only) | no title rule; counted apart from the title's; unchanged |

**List boundaries** (CODE list.rs `close` L961, `end_at_write_with` L584 cut at a value-write a queue
waits for, `reset` L969): each is REQUIRED where a queue waits for the value (GX-A4: no flush at a
submission boundary; the write ends its ECL, host.rs `send_groups`). Joining compatible lists is a
large CPU change (LARP-RQ-CARD-1 C11, GUESS 0..-0.4, mostly instrument) — **counted, not built**.

**Small dispatches** (CODE draw.rs `State::dispatch` L4448): the census counts groups/waves and tiny
(< 84 waves = one wave/SM on the 5080). Merging tiny dispatches changes shader execution and needs a
per-program independence proof — **I_Lim, XL, counted not built**.

**Fusion candidates**: adjacent compute dispatches in one list with no barrier/draw between and
disjoint bound UAV views (census `dispatch_counted`, mirrors draw.rs `view_keys`). Fusing needs the
intermediate to have no independent consumer and compatible group sizes — **I_Lim, XL, counted not
built**. The release census cannot see heap-indexed views (draw.rs `view_keys` note), so the fusion
count is an **upper bound** (U_Lim).

**Overlap / async compute: do NOT build.** MEASURED premise false: compute queue 0.00 ms in 0 kinds in
every measured window (LARP-RQ-CARD-1 sec. 4, board 00:3x). The title's CS_* dispatches ride the
graphics queue; concurrency between queues is KIT SILENT (COMPUTE-DECOMP-1 L111), not guaranteed.

## 3. Ranking (by the census numbers MAX will read; static evidence now)

1. **Buffer-barrier narrowing** (implemented): the live enhanced path over-broadens every buffer
   barrier; GUESS 0..-1.0 ms card. Census keys: `buffer entries`, `given-any-access`, the sync/access
   `PAIRS` top-10 (how many SYNC_ALL), `narrow named vs stayed global`.
2. Tiny-dispatch merge / list joining / fusion: counted, XL, not built (lower confidence, higher risk).
3. Async compute: premise false, excluded.

The census is the ranking instrument; the change targets #1, the brief's named example and C7.

### 3a. Counted-not-built candidates (kept in scope; census design is the source of each number)

**Tiny-dispatch merge** — I_Lim (XL), counted not built.
- OPPORTUNITY: the census `dispatches ... tiny (< 84 waves = one wave/SM)` + group buckets
  [1, 2-8, ...] (CODE sched.rs `dispatch_counted`, draw.rs `State::dispatch`). COMPUTE-DECOMP-1's
  ~5 µs/dispatch launch+drain floor × 445-623 dispatches = 2.2-3.1 ms (MEASURED floor; the drain
  share is U_Lim). A tiny dispatch leaves the card mostly idle through its launch+drain.
- RECOVERABLE: GUESS 0..-0.5 ms card (the tiny share of the floor; U_Lim until the census gives
  the tiny count at the spot and Nsight separates launch from drain).
- MINIMUM: the census count is built (LARP_SCHED_CENSUS). The merge itself: batch compatible
  tiny dispatches into one launch behind a switch, with a per-program independence proof
  (disjoint UAVs, no consumer between, compatible group sizes) — I_Lim XL, not built.
- EXPERIMENT: census arm first (tiny count + buckets). If tiny > 0, rank against the narrowing
  by the census numbers; a merge arm A/Bs LARP_CARD_TIMES at matched draws, 90 s/arm, reject
  if < 0.2 ms saved or any picture difference in the 30-frame sheet.

**List join** — I_Lim, counted not built.
- OPPORTUNITY: the census `list ends: Close / cut-at-value-write / Reset` (CODE list.rs `close`
  L961, `end_at_write_with` L584, `reset` L969). LARP-RQ-CARD-1 C11: GUESS 0..-0.4 ms, mostly
  instrument. Each end is a submission boundary; joining compatible lists removes per-list cost.
- RECOVERABLE: GUESS 0..-0.4 ms (C11; mostly CPU/instrument, U_Lim).
- MINIMUM: the census counts the ends and reasons (built). Joining is a large CPU change: a
  cut-at-value-write end is REQUIRED (a queue waits for the value, GX-A4: no flush at a
  submission boundary); only Close/Reset ends are joinable, and list state must survive the
  join — I_Lim, not built.
- EXPERIMENT: census arm reads the end counts; if cut-at-value-write dominates, joining is
  blocked by the wait. A join arm A/Bs the plain frame at matched draws; reject < 0.2 ms.

**Fusion of adjacent compute passes** — I_Lim (XL), counted not built; the count is an upper
bound (U_Lim).
- OPPORTUNITY: the census `fusion: adjacent compute pairs / with a consumer / candidates
  (disjoint UAV)` (CODE sched.rs `dispatch_counted`/`with_last`, mirrors draw.rs `view_keys`).
  Adjacent passes with no independent consumer of the intermediate can fuse, removing the
  intermediate's write+read and the barrier between.
- RECOVERABLE: GUESS 0..-0.3 ms card (U_Lim; the release census cannot see heap-indexed views,
  so the candidate count is an UPPER bound — draw.rs `view_keys` note).
- MINIMUM: the census count is built. Fusing needs the intermediate to have no independent
  consumer + compatible group sizes + a per-program proof — I_Lim XL, not built.
- EXPERIMENT: census arm reads the candidate count; if > 0, a pilot on the top pair needs a
  native differential (element-exact, planted must-fail) + CARD_TIMES A/B; reject < 0.2 ms or
  any picture difference.

## 4. Switch table

| switch | read | values | default | off means |
|---|---|---|---|---|
| `LARP_SCHED_CENSUS` | launch (OnceLock) | `0`/`1` | `0` | no counter moves, no line; the recorded command stream is the old one byte-for-byte (pure instrumentation) |
| `LARP_SCHED_NARROW` | launch (OnceLock) | `0`/`1` | `0` | every kept buffer entry stays a global barrier (the old path); `read.buffers` empty |
| `LARP_SCHED_SMS` | launch | int | `84` | the SM count for the "tiny" threshold (5080 = 84); census only |

Both switches independent. The census prints at **INFO** (release-readable, no diagnostics feature).
The narrowing works without the census; run the census arm with `NARROW=0` then the change arm with
`NARROW=1` (both `CENSUS=1` to read the narrow tally).

## 5. The change (CODE)

- `barriers.rs`: `Buffer` struct (D3D12_BUFFER_BARRIER layout, 40 bytes, const-asserted); `name_buffer`
  (fed-heap gate + offset translation + range check); `Read.buffers`; the GROUP_BUFFER loop names a
  kept, known, fed-heap entry as a buffer barrier (sync/access unchanged) else falls back to `take`;
  `widen()` widens buffers for the clamp's indirect read like globals; `record()` emits a BUFFER group
  alongside GLOBAL/TEXTURE; `title_groups()` passes/clears buffers. `orders_indirect` accounts for buffers.
- `sched.rs`: the census (counters, per-list fusion tracker, INFO report) + both switch gates.
- Hooks: list.rs `barrier`/`close`/`reset`/`end_at_write_with`/`sync_cache`; barriers.rs `wait`/`sync_wait`/
  `title_groups`/`read`; draw.rs `State::dispatch`/`draw`/`draw_indexed`/`dispatch_mesh` + `census_uav_keys`;
  host.rs frame report `crate::sched::report(line_frames)` (release-available, after cardzones::report).

**Proof (KIT + CODE):** the sync (ordering edge) is byte-identical to the old global barrier's sync
(GX-A5 kept). The fed heap's one card buffer uniquely holds a fed-heap title buffer's bytes
(heapfeed `holds`/`card_buffer`, shadow `fed`), so naming it covers exactly the title buffer's range;
the access scope narrows from every resource to that range (KIT enhanced-barriers L335-370). A buffer
barrier takes the title's access pair directly, so the COMMON widening (`host_access`) is avoided for
named entries. **U_Lim:** a fed-heap buffer with a second host alias outside the fed copy is not
audited (the module doc says the fed heap's truth is title memory and its copy is the one card buffer;
the differential test, the planted uncovered case, the default-off switch and MAX's 30-frame sheet are
the observers). The title's buffer access pairs are assumed valid for a buffer barrier (debug layer observes).

## 6. Tests (through tools\lock; module tests only)

- `sched::tests`: `tiny_dispatch_is_below_one_wave_per_sm`, `view_keys_meet_by_range_and_texture`,
  `fusion_candidate_needs_disjoint_uav_and_no_break` (adjacency + consumer + barrier-break).
- `barriers::tests`: `narrow_off_keeps_buffer_entries_as_globals` (default-off identity),
  `narrow_keeps_the_drop_decision`, `name_buffer_refuses_an_unnameable_resource` (planted uncovered →
  global stays), `buffer_barrier_keeps_the_title_sync_and_access` (layout + sync/access preserved).
- **Native differential (ignored, run by name on the 5080, no game):**
  `barriers::tests::narrow_resource_barrier_matches_global_and_planted_missing_fails` — a write-then-read
  dispatch pair (4096 elements) ordered by a resource-named UAV barrier gives the SAME output as a
  global UAV barrier (element-exact), and a **planted missing barrier gives stale output (MUST fail)**.
  Proves the resource-named ordering edge preserves read-after-write on the card. (Uses the legacy
  resource-UAV form for portability without the Agility runtime; the same ordering edge the enhanced
  buffer barrier carries.)
- **Results (12-10 17:24-17:25, through tools\lock, logs in W\builds\larp-dc-sched-1\):**
  - Unit (`test5.log`, `--features defer-lists`, filter `sched::tests barriers::tests`):
    **9 passed / 0 failed / 1 ignored**. The `meets` namespace fix (a texture key never meets a
    range key, mirroring draw.rs `ViewKey::meets` L279-284) closed the one unit failure of the
    first session (`test.log`: `view_keys_meet_by_range_and_texture`).
  - **Native differential on the 5080** (`test6.log`, by name `--ignored --exact`):
    **1 passed / 0 failed, 0.36 s**. Resource-named output == global output, element-exact;
    the **planted missing barrier was CAUGHT** (stale read). The first session's form could not
    catch it (`test4.log`: "the reader still saw every write"): a 4096-element writer finishes
    in µs, before the reader launches, and L2-coherent reads see every write even with no
    barrier. Fix (commit b73fb0d): the writer spins ~1M dependent iterations (`ctl[0]`,
    ms-scale) before its stores, so the reader OVERLAPS it when no barrier orders them; a
    runtime mask of 0 (`ctl[1]`) keeps the stored value exactly `id.x+1` and the compiler
    cannot fold the loop away. Lifecycle fixes: close the fresh list before allocator reset,
    increasing fence value per run, ManuallyDrop UAV pResource, HLSL reserved `out` renamed.
  - Full crate (`test7.log`, `--features defer-lists`): **649 passed / 0 failed / 35 ignored**
    vs c9f4408 base **642/0** (board 17:13 LARP-UPDATE-1) = +7 new unit tests, **no new failure**.
  - Commits: `1d94897` (census + narrowing), `b73fb0d` (the completed diff above).

## 7. Run recipe (MAX; this task never launches)

Spot: waterfront night, plain + `LARP_DEFER_LISTS=1` (the best config, ~20.2 ms card-bound).
- **Census arm (60 s):** `LARP_SCHED_CENSUS=1 LARP_SCHED_NARROW=0`, `LARP_CARD_TIMES=1 _ALL=1`.
  Read the `SCHED CENSUS` INFO lines: barrier kinds (legacy vs enhanced, pushed-global-for-buffer),
  syncs (title 0x418/0x420 vs layer waits), list ends, dispatch groups/waves/tiny/buckets, fusion
  adjacent/consumer/candidates, the sync/access top-10. This ranks the opportunities and proves which
  barrier path is live.
- **Change A/B (90 s/arm):** arm A `LARP_SCHED_NARROW=0`, arm B `LARP_SCHED_NARROW=1`, both
  `LARP_SCHED_CENSUS=1 LARP_CARD_TIMES=1`, ABAB in one launch (first phase off). Read graphics queue ms
  + the floor kinds (55679a05 Tree_BatchCull, 3b471c12 BatchCullMeshlets) + `SCHED CENSUS narrow named
  vs stayed global` + plain frame at matched draws. 30-frame sheet + foliage/shadow/water crop + blink.
- Kill per the rejection criterion (sec. 1). If `narrow named` = 0 at the spot → NOT OBSERVED, inert.
- **User 17:2x 12-10 (board): no separate test runs.** MAX merges the handed-back branches into
  ONE Larp branch, one exe with every new switch on, ONE run (deck spawn per MAX's 17:2x plan;
  the waterfront night spot above is this task's named spot — MAX picks). The A/B arms become
  switch-bisect phases inside that run (live switches) or launches; the census lines and the
  `narrow named vs stayed global` tally still answer the ranking and the inert check.

## 8. Sources (what each answered)

- **graphify-larp** (rc2 snapshot, re-checked in the worktree): located barriers.rs (`read`/`title_groups`/
  `record`/`Global`/`stats`), list.rs `barrier()` L1087 / `barrier_groups` L2655, draw.rs `Uav`/dispatch,
  queues.rs. Answered: the title's barrier path is enhanced groups; buffer entries become globals.
- **graphify-notes**: NARROW-BARRIERS-1 (VIctory's `VICTORY_NARROW_BARRIERS`, UNVERIFIED in the state db;
  sec. 6 the SYNC_ALL-still-waits-for-all caveat → the gain is cache scope, not the wait);
  COMPUTE-DECOMP-1 (5 µs/dispatch floor, 2.2-3.1 ms launch+drain, global UAV drain, GX-A5/A11, async
  SILENT, the release count NOT OBSERVED); LARP-RQ-CARD-1 C7 (the narrowing opportunity, GUESS 0..-1.0).
- **graphify-code** (VIctory): list.rs `Barrier`/`UAV_BARRIER`/`barrier_groups`, replay/edit.rs
  `no_uav_barriers`/`merge_barriers` (an offline replay experiment that measures barrier cost on a
  recorded frame). Answered: the prior-art narrowing shape and that VIctory's is unmeasured.
- **graphify-kit**: [kit-ref:9e5961b5] "[REDACTED: kit quote]" L335-370 (legacy/global UAV
  barriers cause superfluous pixel+vertex+compute partial flushes; a resource-named enhanced barrier
  with the right sync scope makes them vanish) + "Global Barriers" (a global barrier changes no layout)
  + [kit-ref:f1533fe9] (resource barriers on usage transitions). Answered: the console
  guarantee that grounds the narrowing (GX-A5 ordering edge kept; access scope narrowable).
- **Exa** (API, search words only, untrusted): NVIDIA "Advanced API Performance: Barriers"
  (developer.nvidia.com/blog/advanced-api-performance-barriers), Microsoft Learn "D3D12 Enhanced
  Barriers", the DirectX dev blog enhanced-barriers preview, DirectX-Specs D3D12EnhancedBarriers.html.
  Answered: global UAV barriers are full pipeline flushes; resource/scope-named barriers reduce bubbles.
- **n0700-q1.stacks.txt** (CPU context, re-read 17:2x): the render threads mostly wait
  (NtWaitForSingleObject), driver submission (nvwgf2umx, 175 stack lines) appears; consistent
  with the card being the limit (LARP-ECL-1). No CPU cause proposed; no card numbers in it.
- **Resume-session re-queries (17:2x):** graphify-larp confirmed the barriers.rs
  `read`/`GROUP_BUFFER`/`title_groups`/`record` sites and list.rs `barrier` L1087 (rc2 snapshot;
  `barrier_groups` rc2 L2607 vs worktree L2655 — re-checked in the worktree). graphify-notes
  confirmed NARROW-BARRIERS-1 / VICTORY_NARROW_BARRIERS and COMPUTE-GAP-1 (the narrowing is
  UNVERIFIED in the state db, board 17:2x). graphify-kit confirmed [kit-ref:9e5961b5] L335
  "Unordered Access Resource Barriers" + d3d12x-differences L230/L284 (the console guarantee).
- **Exa API (this session, search words only, untrusted):** NVIDIA "Advanced API Performance:
  Barriers" (redundant barriers + wait-for-idle are a major perf problem; group barriers in one
  ResourceBarrier call; split barriers), "Synchronization" (no tiny async tasks < 0.2 ms —
  supports the async-compute exclusion), "Async Compute and Overlap".
- **Offline spec mirror** (ref/api-docs/DirectX-Specs/d3d/CPUEfficiency.md L1232-1242, reference
  text): a UAV barrier orders all UAV accesses to a resource before future UAV accesses; NULL
  resource = any UAV. The ordering semantics the differential test proves on the card.
- **Upstream gh (read-only, this session):** PR #1303 (LARP_SCOPED_BARRIERS, opt-in scoped
  enhanced barriers) and #645 (scope UAV barriers) both CLOSED unmerged; #5513 open (emit
  compute UAVMemoryFence only on barriers bridging UAV writes); issue #2975 (RTX 5080
  Linux/Wine GPU-bound data, async A/B). Prior art attempted upstream, not landed.

## 9. Hand-back (resume completed 12-10 17:27)

- **Branch** `perf/larp-dc-sched-1` (worktree W\larp-dc-sched-1, from c9f4408).
  **Commits:** `1d94897` (census LARP_SCHED_CENSUS + narrowing LARP_SCHED_NARROW),
  `b73fb0d` (the completed diff: `sched::meets` namespace fix mirroring draw.rs `ViewKey::meets`;
  device-test overlap fix so the planted missing barrier is caught; lifecycle fixes).
- **Switches:** sec. 4 (LARP_SCHED_CENSUS=0, LARP_SCHED_NARROW=0, LARP_SCHED_SMS=84; both
  independent, default off = old stream byte-for-byte).
- **Exe:** `W\builds\larp-dc-sched-1\larp.exe` (release, `--features defer-lists`, 20,940,800 B),
  sha256 `b038c1458c3993a31e05b39a284bd593a8dd3bfaec530d7a579817f6627aec6a`.
- **Tests (sec. 6, logs in W\builds\larp-dc-sched-1\):** unit 9/0/1-ignored (test5.log);
  native differential on the 5080 **1/0, planted missing barrier CAUGHT** (test6.log);
  full crate `--features defer-lists` **649/0/35-ignored vs base 642/0** (test7.log), no new failure.
- **Run recipe:** sec. 7 (census arm + narrowing A/B; user 17:2x: ONE combined run, bisect by
  switches). Census lines: `SCHED CENSUS` INFO (barriers/syncs/list ends/dispatches/fusion/narrow/
  top-10 pairs); judge: graphics queue ms + floor kinds + `narrow named vs stayed global`.
- **Counted-not-built (kept in scope):** sec. 3a cards (tiny-dispatch merge, list join, fusion),
  each OPPORTUNITY/RECOVERABLE/MINIMUM/EXPERIMENT, labelled.
- **Limits:** no H_Lim. The gain is U_Lim until MAX measures (GUESS 0..-1.0 ms card). The fed-heap
  alias audit and the title's buffer access validity are U_Lim (observers: differential test,
  planted must-fail, default-off switch, MAX's 30-frame sheet). Tiny-merge/list-join/fusion are
  I_Lim (XL, counted not built). Async compute excluded (MEASURED premise false: compute queue
  0.00 ms in every measured window).
- **Disk:** target dir deleted at hand-back; the kept exe is `builds\larp-dc-sched-1\larp.exe`.