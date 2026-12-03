# MAX-PREPREWRITE-PLAN: the final staged plan for the preparation rewrite (judge of designs A and B)

This is a design and verdict only. No code was changed, and no cargo build or game run was made for it.

- **Kit.** GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`) is the source of truth. Findings are cited by ID from `W\build-gdkx-findings\docs\gdkx-findings\`: SY- (gpu-sync-and-fences), MEM- (memory-and-write-tracking), CL-/DV- (command-lists-and-resources), TH- (threads-and-cores). Everything is in our own words; no kit text is copied.
- **Code.** `W\build-max-batch9d` (exp/max-batch9d 453b55735), read only. File:line references point into `crates\victory-gpu\src\`. Prep-split marks point into `W\build-max-prepsplit` (ad499842c).
- **Inputs.**
  - `MAX-PREPREWRITE-A.md`, `MAX-PREPREWRITE-B.md`, `MAX-PREPREWRITE-MAP.md`.
  - `MAX-PREPSPLIT-1.md`, plus `MAX-PREPSPLIT-RUN.md`.
  - `MAX-CHEAPPREP-1.md`, `MAX-PORTGUARD-1.md`.
  - **My own parse of run `20261130-142415-max-prepsplit`** (heavy spot, cap 256 and table_same 1 set live, FG off, OWN_CPUS auto). It covers the in-world lines: 85 at prep_split=1 and 22 at prep_split=2, as medians. That parse adds the "beside" entries and the per-draw parts, which the run note leaves out.
  - `MAX-EPOCHS-1.md` does not exist yet.
- **Out of scope.** These belong to the zero-copy team: land in place, title pages as GPU heaps, the copy-back split counters and the stage 2 pull-in-place design. Nothing below depends on them.

## 0. Verdict in brief

1. **Chosen approach.** B's mechanism, with A's scope added and one new item.
   - **From B:** a per-list digest sealed at close, a check mode, and scratch that is kept.
   - **From A:** the flight-side planning (S7 "under others"), and per-copy data that later stages and zero-copy can reuse.
   - **New:** finer claims in the refresh fan-out. Neither design names it, and the run data points straight at it.
2. **Stage 1** is two live switches.
   - `prep_flat` (`VICTORY_PREP_FLAT`, values `0|1|check|alt`, default 0):
     - list digests;
     - under-others planning without deep clones;
     - kept submission scratch.
   - `refresh_claim` (`VICTORY_REFRESH_CLAIM`, values `0|1|2|4`, default 0 = today's claims).

   Stage 1 also adds measure-only sub-splits and turns the throttle probe off in the batch launcher.
3. **Expected for stage 1 [E].**
   - This rig: -2.5 to -6 ms of the submit thread. The frame goes from about 38 ms to about 33-35.5 ms.
   - 6-core emulation: -2 to -5 ms of frame, and -2 to -4 ms of total CPU per frame.
4. **What the run data changed.**
   - Descriptor tables cost **14.4 µs per draw**, about 94 ms of CPU per frame. That makes them the weak-CPU target, and it refutes B's "persistent tables: no-go at 0.79 ms".
   - The front fan-out's wall is **2.5×** its ideal: 9.8 ms against 35.6 ms of jobs over 9 threads.
   - A "beside" bucket of **3.75 ms** (S5-S7 planning) is something B ignores.
   - The line holds **about 18 submissions**, so the translation gate does not bind on this rig. B5 can only pay off on weak CPUs.
5. **Dropped.**
   - A's dense slots, page-stamp floor and serial triage.
   - A's per-version FlightWriteIndex rebuild.
   - A's big-bang stage 4.
   - B5 on this rig.
   - B4.
   - B6b.
   - B3 as a switch of its own.
6. **Top risk.** The digests must reproduce **three different orders exactly**. Both designs get one order wrong (§3, F1). The digest must also see every mutation of `Deferred.copies`, including the in-place copy join at host.rs:12434, which is not a push. Either mistake gives stale or misplaced title bytes on the card, which shows as flicker or stretch. The guards are the check mode in game and tests T1-T4.
7. **Effort.** Stage 1 is about 3-3.5 agent-days. Stage 2 is 2-3 days (2a), 3-5 days (2b, after its sub-split) and 1.5-2 days (2c, only if its counter says so).

## 1. Contract question 1: what the console guarantees, and what that allows us

The console promises the title **nothing about host-side structure**. How we translate, digest, cache, parallelise or order our own bookkeeping is invisible to it. What it does promise, and what therefore binds us:

| # | Guarantee (finding) | What we may do | What we must not do |
|---|---|---|---|
| K1 | A list call only records. Heaps, constants, upload memory and indirect arguments are read when the list runs (SY-10). Root tables keep 32 bits (CL-4). | Do translation-side bookkeeping at any time before the submission reaches the queue, on any thread. | Read late what D3D12 takes at the call (passed arrays, target and depth views). `thin` copies those at the call (`list/thin.rs:1-27`), and that stays. |
| K2 | Each queue is FIFO. Only fences order queues and submissions. Nothing is flushed at an ExecuteCommandLists boundary (SY-1, SY-2, SY-8). | Prepare out of order internally. | Change the number or order of `ExecuteCommandLists`/`Signal` calls, or signal ahead of queued work. |
| K3 | Descriptor records are plain memory read at execution. Nothing tells the runtime which slots changed (SY-10, DV-1). | Reuse a table or hash only with proof from content, or from write tracking that is current. | Key reuse on the handle alone. Reuse across a title write the tracking did not see. |
| K4 | A CPU write is owed to the GPU from the next submission on (or via a list-side wait). A write made after a submission is not owed to it. Unknown tracking means "maybe written" (MEM-5, SY-7, MEM-7). | Refresh N's bytes on any thread, at any moment after the title's submit call for N and before N's lists run. | Use an asking older than N's submit call as proof for N. Treat a refused asking as clean. |
| K5 | The title owns reuse. It may rewrite per-frame memory without fences (SY-9). | Cache only behind a change signal that covers every writer. | Cache because "it was the same last frame". |
| K6 | The title has 7 cores. On 6-8 core PCs our threads share its cores (TH-1, TH-2, TH-7). | Use spare processors where they exist (OWN_CPUS die 1). | Count "moved to another thread" as a gain on weak CPUs. **Total CPU must fall.** |

**The exactness standard for every stage** (B's four points, with one sharpened).
1. Each queue gets the same host lists in the same order, with the same fence values.
2. Every host-copy CPU side, upload fill, card copy and descriptor slot holds the same bytes at the moment its lists go to the queue.
3. Our title-memory writes happen at no earlier point.
4. Every wait, settle, merge and asking decision is either the same, **in the same order where a shared budget makes order matter** (`merge_under_writes`' `runs_left`, host.rs:4868-4872), or more conservative.

Within those limits, timing is free.

## 2. What the prep-split measured (cap 256, ~5.7k draws, ~38-40 ms frames; medians per frame)

**Submit thread.** `Host::submit` takes 34.2 ms in all. "That thread worked" 37-38 ms out of 38-39. The line held 17.8-18.5 submissions whenever one was added.

| Bucket (prep-split name) | ms | What it is (code) | Targeted by A | Targeted by B |
|---|---|---|---|---|
| copies, front (+c) | **9.09** | front fan-out wall: 35.6 ms of jobs over ≤9 threads (ideal ≈4.0) | S1 triage (CPU only), S3 Wide2 | B2 (overlap) |
| card (card_record) | **3.31 (3.01)** | send-up plus about 230 hash and about 430 compare dispatches recorded (host.rs:8674) | S1 CSR (≤0.2) | B7 (memcpy, ~1.7) |
| ask | **2.82** | GetWriteWatch on the submitting thread, 2.13 ms in 237 calls | S1b | B8a |
| steps (non-copy, +1.87 c) | **2.73** | at level 2: refresh adds 0.41 (30k), fill pushes 0.77 (14k), host callbacks 1.00, gpu_write 0.33, copy 0.29, placed 0.17 | S2 lanes | B2 |
| under | **1.99** | `stale_under_flights` walk plus `merge_under_writes` | S1 (walk) | B1 (walk) |
| front non-copy (front_spans) | **1.27 (1.26)** | `collect_front_spans` walk and its 35k-entry `touches` Vec | S1 | B1 |
| gather / declare / writers / tail | 0.32 / 0.16 / 0.22 / 0.27 | `asked_spans` / `declared_writes` / from-writers / heaps wait | S1 | B1 |
| air | **0.02** | `line().written.clone()` | S1 FlightWriteIndex | B3 |
| **beside: sweep** | **3.75** | host.rs 10860→10948: `begin_sync_heaps`, `sweep()` with its settle when it runs, **`refreshes_for_submit` + `count_under_others` (deep clones of `by_copy`/`written`) + `plan_from_writers` (another walk, another deep clone)**. Writer waits are only 0.38 ms a frame (log). | S1 FlightWriteIndex (partly) | **none** |
| beside: settles / sending / card_plan | 1.52 / 1.48 / 0.67 | waits / queue calls / card-step planning | — | — |

**Helpers, any thread** (submitting / helpers / others):
- refresh_ask: 1.44 / **8.39** / 0 ms;
- take: 1.30 / **5.90** ms;
- guards: 0.88 / 3.99 / 1.42 ms;
- stale_runs: 0.19 / 1.42 ms;
- kernel asks: 2.13 / 0.61 / 1.73 ms;
- title write faults: 7.95 ms on title threads.

There are 39 spreads a frame, about 6.3 thread jobs each.

**Translation, at level 2, per draw.**
- **tables 14.40 µs**;
- root_views 1.40 µs;
- early_textures 0.51 µs;
- set 0.47 µs;
- vertex_index 0.37 µs;
- constants 0.29 µs;
- pipeline 0.06 µs.

That is 115 ms a frame in draw parts, out of 157-170 ms of thin translation.

## 3. Refutation: the designs' claims checked against the code and the run

| # | Claim (design) | Finding | Consequence |
|---|---|---|---|
| F1 | One "first sight" order per copy serves the stale merge (A §3.3 rows; B1 "first-touch order, touch = Refresh or GpuWrite") | `stale_under_flights` (host.rs:4845-4853) orders copies by their **first Refresh step** and ignores GpuWrite. `merge_under_writes` then spends one shared `runs_left` budget in that order (4868-4872). | A copy that a list writes before it refreshes it is placed earlier by both designs. Once the budget runs out, a different set of spans is merged or settled. That breaks exactness point 4. **Fix:** the digest keeps three orders: first touch (front), first Refresh (stale, asked) and first GpuWrite (declared). |
| F2 | "Every push bumps `copies_gen`" (B1). The summary is "appended at each push" (A). | `defer_copy` extends the previous `Step::Copy` in place (`last_mut`, host.rs:12434-12440) with no push. `take_coming` splices refreshes **into the middle** of the steps (11799-11802). | B's generation check misses the join. A's incremental summary must also track where each copy's first GpuWrite sits relative to the splice point, and its `CopySum` has no field for that. **Fix:** build the digest once, after `take_coming` in `close()` (11761), as a pure function. Bump the generation in every mutating path, the join included. |
| F3 | Triage before fan-out saves 2-3 ms of critical path (A S1) | Clean spans are already filtered on the helpers in parallel when there are more than 256 (host.rs:13978-14036), in 32-span chunks under one journal read (shadow.rs:6929-6988). A's pass moves about 9.8k checks per frame **onto the submit thread, serially**. The front wall is set by imbalance (2.5× ideal), not by total work. `range_memo`, which also made more spans clean, measured neutral. | It saves CPU, not wall, and may add 0.5-1.5 ms of serial time here. **Dropped.** |
| F4 | One `journal_read()` held over the whole triage pass, 0.3-0.7 ms (A §3.5) | Journal writers include the relay's `landed_beside` (watch.rs:2995), every asking's note (1161), `wrote`/`owner_wrote` (160, 961) and ask-early. The 32-span chunking exists to avoid long holds (watch.rs:213-218). | It would stall landing (the zero-copy team's path) and the helpers' notes behind the reader. **Keep 32-span reads.** |
| F5 | The page-stamp floor is kept by "whoever changes `pages[i]`" (A §3.1) | Writers of `CopiedState.pages` include the land pool's merges (the zero-copy team's in-flight area), `copy_stale` and invalidations. Missing one makes triage unsound. The gain is the `copied` lock plus a page scan per clean span: about 0.15 µs × 8.5k ≈ 1.3 ms of CPU a frame at most. | High risk, small gain, and a collision with land-in-place work. **Dropped.** |
| F6 | `check` counts "unsound U" against `nothing_new` (A) | The triage and the exact check would run at different moments, so a journal note in between gives a false U. | Any check mode must evaluate shared predicates once, on one snapshot (B does this). |
| F7 | FlightWriteIndex: an immutable snapshot rebuilt on a new `Line.version`, at most once per submission (A §3.4) | The line changes at every send_late (10038, 10220) and every landing rebuild (9726-9750), so a rebuild is due about every submission: 18 × 50-150 µs ≈ 0.9-2.7 ms. The thing it replaces, `air`, costs **0.02 ms**. | Most of the rebuild eats the gain. **Instead:** keep `by_copy`/`written` behind `Arc` and copy them only when they change; share one refresh list between count and plan; reject by hull before the per-writer binary search. Build an interval index only if the sub-split shows the scan still dominates. |
| F8 | B3 saves 0.4-1.0 ms (Batch and `air` rebuilt 17 times a frame) | `air` measured 0.02 ms. All Batch adds (30k) are 0.41 ms in total. | Real gain is ≤0.3 ms. **Fold it into `prep_flat`.** |
| F9 | B5 hurrying the head saves 0-1.5 ms here and 1-4 ms on 6 cores | The line holds about 18 submissions when one is added (behind.rs frame line), so the head is long translated. | About 0 on this rig. It is built only if counter c3 shows ≥1 ms of head waits in the 6-core run. |
| F10 | B6c "persistent tables no-go: table fills 0.79 ms" | 0.79 ms is only the CopyDescriptors driver calls. The `tables` part is **14.4 µs per draw** at level 2, about 94 ms of CPU a frame. Likely sources: the RecordHash over n records per indexed group, where n is up to the highest selected index (draw.rs:4957-4998), and `readable()` per entry on a `fresh_tables` hit (5018-5034). | The premise is refuted. Tables are the weak-CPU target (stage 2b), after a sub-split. |
| F11 | Stage 2 lanes give -15 to -25 ms of translation CPU (A) | The draw parts that hold `defer_*` (root_views + vertex_index + constants) add up to 2.06 µs per draw, about 13.5 ms a frame. Only calls outside draws (about 40-55 ms a frame) could add more. | That is the ceiling, and A's figure is above it. Lanes go to stage 3, targeting the 1.1-1.2 ms of refresh and fill bookkeeping in steps. |
| F12 | B2 overlap: -1.5 to -3.3 ms here, -1.5 to -3.5 ms on 6 cores | The submit thread is a helper: it runs 29-33 of about 247 jobs a frame. Host steps (89-266 a frame, with `CHECKS_BEFORE_HOST=1`) force a full join under B's own rule. On 6 cores, losing the submit thread costs a quarter of the pool. | It is plausible only if counter c2 shows a late first join. The 6-core gain is about 0.5-1.5 ms. Stage 2c, gated. |
| F13 | Neither design names how the front work is cut | `refresh_front` hands out 32-span jobs (`NOTHING_NEW_CHUNK`), claimed `VICTORY_WIDE_CHUNK`=8 at a time (host.rs:14005-14007, shadow.rs:2420-2443). A claim is therefore **256 spans in first-touch order**, and only `shares` threads take part. | That is a structural cause of wall ≫ jobs/threads. **Stage 1 adds a live claim knob**, which is exact: it changes only which thread runs which span. |
| F14 | A's lock and ownership invariants (I9 #2433, I11 submission order) | Both hold in the chosen plan: no new reader of `Shadow::data`, and merges walk `runs` in submission order. | Kept as invariants. |
| F15 | Lock order with map_decouple=3 / alias_protect_unlocked / title_wins / port_guard `free` | `run_deferred` holds the list's `deferred()` lock over its whole loop (host.rs:13004), inside `submitted`. Stage 1 adds no lock and no new wait under those locks. Under B2 (stage 2c), the submit thread would wait on jobs whose guard armings may be settled late (port_guard `free`, timed 500 µs waits). title_wins' fault wait (≤50 ms) holds no lock of ours. | Rule for 2c: never wait on a ticket job while holding a lock a job can take. Jobs must never take `submitted`, `deferred()`, `states` or `twins`; a debug assert enforces it. |

## 4. The chosen combination

- **B's mechanism.** The digest is computed once per list, at close, as a pure function. It is generation-checked, and a list without a valid digest gets one computed on the spot. The check mode shares its predicates, and scratch is reused. These are exact by construction, easy to test, and touch no lock order.
- **A's scope.**
  - The digest also feeds the S7 under-others planning (the 3.75 ms bucket B ignores).
  - Its per-copy hulls are the dirty set that zero-copy's pull-in-place will need.
  - A's invariants I1-I12 carry over, with I12 (total CPU must fall) as a hard rule.
- **New.**
  - Finer claims in the refresh fan-out (F13).
  - The sub-splits that decide stage 2: the `sweep` bucket, the `tables` part, the spread shape, c2, c3 and c4.

## 5. Stage 1: specification

**Base and merge order.**
- Build on `exp/max-batch9d` + prep-split (ad499842c) + cheap_prep (a425480d4) + port_guard, plus the epochs port when it exists.
- `refresh_claim` touches `wide_each_from`/`wide_each_from_at`, and cheap_prep changes that same call. Land cheap_prep first, then apply the claim override in the new `_at` path.

### 1a. List digests (`prep_flat` 1)
- **New module** `host/digest.rs`. It holds `ListDigest` and `fn digest(copies: &[Step]) -> ListDigest`, a pure function.
- **`Deferred` gains** `copies_gen: u64` and `digest: Option<(u64, Arc<ListDigest>)>`.
  - The generation is bumped in every `copies` mutation: each `defer_*` push (host.rs:12445, 12455, 12487, 12494, 12511, 12530, 12662, 12951, 12959, 12965, 12971, 12987; place.rs:458), **the join branch at 12439**, `take_coming`'s splice (11800) and `clear_keep_capacity` (3599, which also drops the digest).
- **Where it is built.** In `HostList::close()` right after `take_coming()` (host.rs:11761), only when `prep_flat` ≠ 0. That is on the closing thread, which under thin is a victory-list thread.
- **Content per list.**
  - `front`: per copy, in **first-touch order** (Refresh or GpuWrite): `(Arc<Shadow>, hull_all, pre, wrote)`. `pre` is the hull of the refreshes before that copy's first GpuWrite in the list. `textures` holds the `Step::Texture` stagings in step order.
  - `refresh_order`: indices into `front`, in **first-Refresh order**, for `stale` and `asked`.
  - `writes`: per copy in **first-GpuWrite order**, its `(address, len)` in step order, deduplicated by (copy, address, len) within the list. Cross-list deduplication stays in the merge (`seen`, as at 8034).
  - `raw_refreshes`: `(Arc<Shadow>, at, end)` for each non-in-place Refresh step (`in_place()` is static: `place` is fixed at creation, shadow.rs:4583). This one is for 1b.
- **Merges on the submit thread** (one function each, beside the old one):
  - `asked_spans_d` (host.rs:4817): a union over lists of `hull_all` for entries whose `asked_ahead()` holds. The predicate is evaluated once per copy at merge. The result is compared **as a set**.
  - `stale_under_flights_d` (4837): walk the lists in `runs` order and each list's `refresh_order`. `writes_pending()` is evaluated at a copy's first sight, then hulls grow. **Order matters** (`runs_left`).
  - `collect_front_spans_d` (13720): walk the lists in order and bump `part` at each index in `parts`. For each `front` entry: if `given[c] != part`, the span grows by `pre`; if `wrote`, then `given[c] = part`. Textures go out in step order through the same `on_texture`. Spans that stay empty are dropped, as at 13555.
  - `declared_writes_d` (8029): concatenate `writes` in list order, through the shared `seen` set.
- **Lists without a valid digest** get one computed on the spot by the same function: the card-steps `own` list (host.rs:10836), lists closed while the switch was 0, and a generation that does not match.
- **The `taken` / `own.takes` paths** (`run_deferred`, `refresh_ahead`) are unchanged. `refresh_ahead`, the path used when `refresh_front` is off, keeps the old walk.

### 1b. Under-others planning without deep clones (`prep_flat` 1)
- **Line fields.** `Line.by_copy: Vec<CopyWrites>` becomes `Arc<Vec<CopyWrites>>`, and `Line.written` becomes `Arc<Vec<(usize, usize)>>` (host.rs:4406, 4431).
  - Mutate them through `Arc::make_mut` at add_copy_writes (10039, 10221) and at the join in `Line` (4474).
  - At the relay rebuild (9726-9750), build a fresh `Vec` and swap the `Arc`.
  - At clear (10293-10294), swap in an empty `Arc`.
- **Readers clone the `Arc`** under the line lock: 6044, 10531, 10479, 10892. That makes the copy O(1), and the lock is held for less time, which also helps the relay.
- **One refresh list per submission.** With mode 1, `refreshes_for_submit` (5753) and `plan_from_writers`' `effective_refreshes_with` (10513) produce the same raw list. Build it once from the digests' `raw_refreshes` (in list order) and pass it to both. Mode 2 with `refresh_front` keeps the old path.
- **Hull pre-reject in `under_others`** (4928). `CopyWrites` gains `hull: (usize, usize)`, kept on every change of `ranges`. Skip an entry when `to <= hull.0 || hull.1 <= from` before the binary-search `touches`. Same answer, cheaper per entry.

### 1c. Kept scratch (`prep_flat` 1)
- `Batch` comes from a one-slot pool on victory-submit with `reset_keep_capacity()` (asserted empty at take), in place of `Batch::default()` (10922).
- The merge maps of 1a are kept the same way.

### 1d. Claim size of the refresh fan-out (`refresh_claim`, live, values `0|1|2|4`, default 0)
- **0:** today's `wide_chunk()`.
- **k:** claims of k jobs, each job 32 spans, in `refresh_front` (14007) and in `flush_all`'s chunked path (14229).
- The value is read once per fan-out from an atomic.
- Texture groups keep `single` claims and go first.
- **Exact:** the same spans, the same jobs, the same join (`wide()` returns only when all are done). Only which thread runs which span changes.

### 1e. Measure only (prep_split ≥1 unless noted; the probes cost about 1 ns at 0)
- **`sweep` split:** begin_sync_heaps, sweep()+settle, refresh-list build, count clone, count scan, plan, writer waits.
- **Spread shape:** for each front and flush spread, the longest job ms, the threads used, and the claims.
- **c2:** per submission, the front wall, the steps-loop time until the first Run, Host or aliased Copy, and the waits B2 would add. Logged as a "would save ms" line.
- **c3:** the submit thread's waits on untranslated heads, and `READY` depth at that moment.
- **c4:** asked pages, hull against the union of page runs.
- **`tables` split** (level 2): the RecordHash ns and its n, fresh hit or miss, the `readable` loop on a hit, alloc+copy on a miss, and the direct `table_entry`/`mirror`.

### 1f. Config
- `VICTORY_THROTTLE_PROBE=0` in the batch launcher, so the `prepared_ranges` walk (host.rs:4349) is off. It is already off in the prep-split launcher.

### Check mode (`prep_flat=check`)
- **What runs.** Every submission computes the old and the new. It **acts on the old**, and it evaluates the predicates once and shares them.
- **How each result is compared.**
  - asked: as a set.
  - front with textures, stale, declared and the raw refresh list: order-sensitive.
  - UnderOthers (`refreshes, bytes, width, first, textures, pairs`): computed both ways by the pure `refreshes_under_others`.
  - The side effects (UNDER_OTHERS counters, UNDER_PAIRS) happen once. `plan_from_writers` runs **once**, because it takes a pooled list (10578-10585); only its input list is compared.
- **Frame-line tail:** `prep flat: lists N, digests at close N, made on the spot N, merge µs; check: asked/front/stale/declared/refreshes/under same S differ D`. The first mismatch is logged once with the list, the copy id and the step. **D must be 0.**

### Tests (release lib test exe, `--test-threads=1`, no game)

| Test | What it proves | Count |
|---|---|---|
| T1 digest equality (property) | 10k random submissions: 1-12 lists, parts, the own list, lists named twice, an aside splice before and after a GpuWrite, the Copy join, in-place copies, and random `asked_ahead`/`writes_pending` per copy (evaluated once). New merges equal old walks: front+textures, stale, declared and raw refreshes ordered; asked as a set. | 10,000 cases |
| T2 fixtures | `written_spans_tests` (host.rs:13599-13665) through the digest path | 3/3 |
| T3 generation | Each `defer_*` API, the join branch and the splice change `copies_gen`. A mutation after close forces an on-the-spot digest. A reset drops it. | 1 per path (≥15) |
| T4 mutants that must fail | Stale ordered by first touch (F1); `Part` ignored; `hull` used for front; `writes_pending` cached; the join without a generation bump | 5/5 caught |
| T5 under-others equality | 2k random lines: 0-300 writers, the texel copy 0, random ranges. The `Arc` snapshot, shared list and hull reject give an identical `UnderOthers` and identical `plan_from_writers` output (planned, served, `Err` kind). The snapshot is unchanged after a line change while held. | 2,000 |
| T6 Batch reuse | Random Batch operations (add, flush_one, title_written_at incl. the cheap_prep index, refresh_front) on a fresh and on a reused Batch: identical | 500 sequences |
| T7 claims | Every job index runs once for claim 0/1/2/4 with a texture `single` prefix. Plus `all_jobs_run_before_wide_returns` with the knob at 1. | 4 modes; 20× lock sample |
| T8 registry | `perf::ALL` and `SWITCHES` counts, default-0 asserts, check-line format | 3 |
| Re-run groups with `VICTORY_PREP_FLAT=1` | host:: (251 + new), host::refresh_tests, written_spans_tests, shadow::wide_tests, watch::, the GPU submit-path ignored tests (`copy_draw_copy_draw`, `copies_stand_where_the_list_has_them_*`, `each_submission_reads_its_own_copy_on_the_card`) | The two failures already present at 453b55735 stay as they are |

### Files
- `host.rs`: Deferred, close, the four merges, Line Arcs, under_others, Batch pool, the frame line.
- New `host/digest.rs`.
- `shadow.rs`: the claim override in `wide_each_from(_at)`.
- `perf.rs`, `host/modmenu.rs`: two switches.
- `prepsplit.rs`: the sub-splits.

### Judge: run 1 (route, per draw, cap 256)
- **Setup.** The next batch exe (fresh byte copy), with the batch launcher: cap 256, FG off, `OWN_CPUS=auto`, `VICTORY_THROTTLE_PROBE=0`, `VICTORY_PREP_SPLIT=1`, and `prep_flat`/`refresh_claim` at 0 at launch. Stack cheap_prep and port_guard phases as their notes say, if they are not judged yet.
- **Phases** (`set_switch`, same route segment):
  1. `prep_flat check`, ~45 s. The answer is the check tail within about 60 s in the world. **STOP-RUN at once if D ≠ 0, or on any "panicked" line.**
  2. `prep_flat` 0 / 1 / 0 / 1, ~40 s each at matched draws. Read the frame line (ms/frame, preparing, µs/draw) and `Host::submit in all`. On the split line, read `gather`, `front` non-copy, `declare`, `under`, `beside sweep` and its new sub-split.
  3. With `prep_flat 1`: `refresh_claim` 0 / 1 / 2, ~30 s each. Read `front (+c)`, the spread wall against jobs, the longest job, and the guards'-lock "takes waited" line (finer claims mean more askings in parallel).
  4. `prep_split 2`, 20 s. Read the `tables` split, c2 and c4. Then STOP-RUN. That is about 7 minutes in the world.
- **Keep or kill.**
  - Keep `prep_flat=1` if preparing plus beside falls ≥1.0 ms with D = 0 and ms/frame does not rise.
  - Keep the best `refresh_claim` if `front (+c)` falls ≥0.5 ms and guard waits do not rise more than the gain.
  - The user's eye on `prep_flat 1` for one minute at the stretch/NPC spot answers "same picture".

### Judge: run 2 (6-core emulation; only if run 1 keeps something)
- **Why process affinity.** `VICTORY_OWN_CPUS` ranges only move our threads; they cannot make the title and us share six cores. A weak CPU is shared, so process affinity is the tool.
- **Which processors.** Twelve logical processors (6 cores with SMT) of the die with the **32 MiB L3**. That is die 1 here (the die OWN_CPUS=auto gives us; the launch line "own processors" names each die's L3). If it is logical processors 16-31, the mask is `FFF0000`.
  - The V-cache die would flatter a weak CPU.
  - The single-core speed stays this CPU's, so serial gains are understated by about 20-30 %.
- **Launcher changes.**
  - Start with `start "" /affinity FFF0000 /wait <exe>`.
  - `VICTORY_OWN_CPUS` unset.
  - `VICTORY_TITLE_AFFINITY=ignore`, so the title's own masks follow the process.
  - `VICTORY_WIDE_THREADS=3`, what 12/4 gives, because `available_parallelism` may still report 32.
  - Check the log's wide and land thread counts.
- **Phases.** `prep_flat` 0 / 1 / 0 / 1, then the best `refresh_claim`, ~40 s each.
- **Read:** frame ms, preparing, `Host::submit in all`, c3 (head waits), and process CPU per frame (copystat or Task Manager CPU-seconds over the phase).
- **Pass:** frame -1 ms or better and process CPU per frame not up (I12).

## 6. Stage 2 (outline; each item gated by a stage-1 counter)

- **2a `wide2`: balanced refresh fan-out.** From A's S3, built on cheap_prep.
  - Work:
    - claims weighted by estimated bytes, big first;
    - spans over 512 KiB on kernel-watched copies with no pending shader ranges are cut into page-aligned pieces (sub-switch);
    - per-thread counters merged at the join;
    - a serial threshold, which is cheap_prep's.
  - Gate: the spread shape shows the longest job ≥40 % of the wall even with the best `refresh_claim`.
  - Exact: the same spans; pieces of one copy hold the `copied` lock only for their own pages.
  - Tests: A's T12-T13 (the 0xCD poison byte identity).
  - Effort: 2-3 days.
- **2b `table_fast`: descriptor tables in translation**, aimed at the 14.4 µs per draw.
  - Gate: the `tables` split shows ≥5 µs per draw in a part that can be removed exactly.
  - Candidates, whichever the split points to:
    - **(i)** reuse a table's RecordHash within a list while its heap pages are still known clean by guard bits since the hash (`published`, the `watch::nothing_new` pattern; MEM-7: unknown means rehash);
    - **(ii)** widen the `once` path (draw.rs:5005-5015) so the per-entry `readable()` loop is skipped when the list epoch and the reader are unchanged;
    - **(iii)** a per-thread scratch for `selected` (draw.rs:4957).
  - Never a reuse keyed on the handle alone (K3).
  - Tests: A's T15-T17 (golden host calls, WARP descriptor bytes, `table_same` decisions after heap-sync rewrites).
  - Effort: 3-5 days.
  - This replaces A's stage 4.
- **2c `refresh_overlap`.** B2 with F15's rule and B's proof points (a)-(c).
  - Gate: c2 shows ≥1 ms a frame would be saved on this rig.
  - Excluded under upcheck and split_send.
  - Effort: 1.5-2 days.

## 7. Stage 3 (outline)
- **Step lanes.** A's S2, scoped to the steps loop: bulk fills and slot-indexed refresh rows. It targets the 1.1-1.2 ms of refresh and fill bookkeeping, about 2 days.
- **Tight askings.** A's S1b / B8a, gated on c4. They are still cut at allocation boundaries; the LOW_PRIVATE lesson applies.
- **Early take of final card copies.** B7. Only after the #2433 audit is closed, and in agreement with the zero-copy team, since card send-up sits next to their landing work.
- **Same-state filter.** B6a, gated on a count of identical calls.
- **Interval index for under-others.** Only if the `sweep` sub-split still shows the per-writer scan above 1 ms after 1b.

## 8. Expected milliseconds [E] (measured buckets as the base; the judge replaces them)

| Stage / item | This rig, submit thread | This rig, frame | 6-core emulation, frame | Total CPU / frame |
|---|---|---|---|---|
| 1a digests | -1.3 to -1.8 (walks measured 2.0-2.1, merges ~0.2-0.3) | | | -1 to -1.5 (one pass moves to the closing threads) |
| 1b under-others | -0.5 to -2.0 (inside the 3.75 sweep; the sub-split decides) | | | the same |
| 1c scratch | -0.1 to -0.3 | | | the same |
| 1d claims | 0 to -3 (wall 9.1 against an ideal of about 4.0) | | 0 to -1.5 | ~0 |
| probe off | -0.3 to -0.6 | | | the same |
| **Stage 1** | **-2.5 to -6** | **-2 to -5 (38 → ~33-35.5)** | **-2 to -5** | **-2 to -4** |
| 2a wide2 | -1.5 to -3.5 beyond 1d | -1 to -3 | -1 to -2 | -1 to -3 |
| 2b table_fast | ~0 (the gate does not bind here) | 0 to -1 | **-4 to -8** | **-30 to -60** |
| 2c refresh_overlap | -1 to -2 (if c2) | -0.5 to -1.5 | -0.5 to -1.5 | 0 |
| Stage 3, all items | -1.5 to -4 | -1 to -3 | -1 to -3 | -3 to -8 |

**Ceilings.**
- On this rig the ceiling is the card's ~26 ms and the title's ~23 ms between presents. Stages 1+2 make about 30-33 ms plausible.
- On 6 cores, total CPU decides. Only 2b and the zero-copy team's copy and copy-back work move it by tens of ms.

## 9. Dropped, and why
- **A's dense `Slot` table, `group_min` page-stamp floor and serial pre-fan-out triage.** They save CPU but not wall (F3). They hold the journal for long (F4). Their invasive upkeep reaches into the land path (F5). Their check gives false U counts (F6).
- **A's FlightWriteIndex as an immutable snapshot rebuilt per line version** (F7). It is replaced by 1b.
- **A's stage 4 `draw_batch` big-bang.** It is replaced by the targeted 2b.
- **A's `prepared_ranges` from summaries.** The probe goes off instead (1f).
- **B5 `thin_hurry` on this rig** (F9). It is built only if c3 shows waits in the 6-core run.
- **B4 log aside.** It is only a once-a-second spike.
- **B6b whole-draw cache.** The same no-go as B's.
- **B6c's "no-go at 0.79 ms".** The premise is refuted (F10); the topic moves to 2b.
- **B3 as a switch of its own.** It is folded into `prep_flat` (F8).
- **B8b early asking.** It needs a per-submission journal; the same no-go as B's.

## 10. Interplay
- **cheap_prep (#3905).** It merges first. 1d sits on its `_at` path, and T6 covers its title-write index.
- **port_guard.** It is independent. 1d's finer claims raise parallel askings, so phase 3 reads the guards' lock line.
- **Epochs (#3756).** Stage 1 does not touch `nothing_new`, so there is no conflict. A later 2a byte estimate may read its table.
- **Zero-copy.** Stage 1 touches neither landing nor copy-back. 1b holds the line lock for less time, which helps the relay. The digests' per-copy hulls are the dirty-set input pull-in-place will need. Card send-up (B7) waits for their design.
- **#2433 and #3931.** No new reader of `Shadow::data`, and every merge follows `runs` order (A's I9 and I11).
