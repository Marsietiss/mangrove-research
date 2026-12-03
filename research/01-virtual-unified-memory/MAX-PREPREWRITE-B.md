# MAX-PREPREWRITE-B: design B. Work off the critical path, and work reused

Kit: GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`) is the source of truth. This note copies no kit text. Findings are cited only by their IDs in `W\build-gdkx-findings\docs\gdkx-findings\`: CL-/DV- (command-lists-and-resources), MEM- (memory-and-write-tracking), SY- (gpu-sync-and-fences), TH- (threads-and-cores) and FP- (frame-pacing-and-present).

Code: `W\build-max-batch9d` (exp/max-batch9d 453b55735), read only. File:line references point into `crates\victory-gpu\src\`. Measured inputs: `W\MAX-PREPREWRITE-MAP.md` ([M] measured, [D] batch-5 diagnostics proxy, [E] estimate). `W\MAX-PREPSPLIT-1.md`, `MAX-PORTGUARD-1.md`, `MAX-CHEAPPREP-1.md` and `MAX-EPOCHS-1.md` did not exist when this was written (30 Nov, after 14:09), so every gain below is still [E].

Out of scope here: land in place, title pages as GPU heaps, the copy-back split counters and the stage-2 pull-in-place design. The zero-copy team owns those. Nothing in B depends on them. Where B helps them later, that is noted.

---

## 0. Contract question 1, answered for design B

**Question.** What does the console guarantee the title about list recording, submission order, descriptor and constant visibility, and CPU-write visibility? That guarantee is what lets our host-side preparation be batched, run in parallel, cached across frames or moved off the critical thread without changing anything the title or the GPU observes.

| What the console guarantees | Finding | What B may do | What B must not do |
|---|---|---|---|
| A list call only appends words. Heaps, constants, upload memory and indirect arguments are read when the list *runs*. | SY-10; CL-4; the reasoning in `list/thin.rs:1-27` | Do any translation-side bookkeeping at any time before the submission reaches the queue, on any thread, in any order between lists. | Change *what* a translation derives. D3D12 reads the passed arrays and the target and depth views at the call, so those stay copied at the call. |
| Descriptor records are memory, written with plain stores, read at execution. The runtime is told nothing about changed slots. Our slots hold our own tag records (index and generation). | SY-10, DV-1; `descriptor.rs:1527` | Cache only behind a change check that reads the record words now. Today's checks are `table_same` and `fresh_tables`. | Key a cache on the handle alone. Assume a record is stable across frames. |
| Each queue is FIFO. Only fences order queues and submissions. No flush happens at an ExecuteCommandLists boundary. A command queue is not thread-safe. | SY-1, SY-2, SY-8 | Prepare out of order internally, as long as every queue is fed in the title's order by one thread at a time, and fence values stay in submission order. | Signal before the work queued ahead of it. Call one queue from two threads at once. |
| A CPU write is owed to the GPU from the next submission on (or from a list-side wait on a CPU-written value). A write made after a submission is not owed to it. "Unknown" tracking must be read as "maybe written". | MEM-5, SY-7, MEM-7 | Refresh submission N's bytes on any thread, at any moment after the title's submit call for N and before N's lists run. | Skip a range without proof that nothing wrote it since it was taken. Take N's bytes before the title's submit call for N. |
| The title owns reuse. The console versions nothing. A title may reuse per-frame memory by frame index without fences, and may write frame N+1 while N-1 and N still run. | SY-9, FP-7, FP-3 | Reuse derived work only behind a change signal that covers **every** writer: title stores, our copies and landings, and shader writes that land. | Cache anything "because it was the same last frame". |
| Bottom-of-pipe means done. Visibility comes only after the release. | SY-3 | Overlap work freely, then publish fences and bottom-of-pipe values after every piece has joined. | Publish early. (B never touches publishing.) |
| The console has one copy of each byte. Every byte we put where the card reads must be the title's or a shader's at that point. | MEM-12 | Move or overlap the making of our copies. | Change which bytes end up there. |
| The title has 7 cores, and 12 of its logical processors run title threads only. PC rules apply to priority and affinity. | TH-1, TH-2, TH-7 | Use spare processors (die 1 with `OWN_CPUS=auto`). | Count "moved to another thread" as a gain on a 6-8 core CPU. There, **total CPU ms must fall**. |
| Host-side bookkeeping: digests, thread placement, allocation reuse, the order in which lists are translated. | **Kit silent** | Correctness here is ours alone. The standard is below. | |

**B's exactness standard.** For every submission, design B must leave each of these identical to today's path:
1. the host lists, their order on each queue, and the fence values;
2. the bytes in every host-copy CPU side, every upload fill, every card copy and every descriptor slot at the moment its lists go to the queue;
3. the title-memory writes we make, at no earlier point;
4. every wait or settle decision, or a more conservative one.

Timing inside those limits is free. Two items reach "same bytes, different command layout"; they are marked where they come up.

**Correction to the brief.** List translation (156 ms of CPU per frame, all threads) is not inside "preparing". The ~11-13 ms of non-copy preparing is the submit thread's own work (map 3c). Translation is a gate: it costs 0-3 ms of critical path here and becomes a stall on weak CPUs (map 3b, 5).

---

## 1. What B can reach

**Where the time goes.** `victory-submit` is busy 34.9 ms of the 38.0 ms frame [M]. The card idles 10.9 ms behind it. The ceiling on this PC is about 26 ms (the card's work); the title needs about 23 ms between its presents. The serial non-copy chain on the submit thread is roughly:

| part | ms |
|---|---|
| planning S0-S7 | 3.5 |
| write-watch asking P1 | 3.1 |
| bytes under flights P2 | 2.8 |
| step walks and the steps loop P5/P9 | 4-4.5 |
| card send-up P10 | 3.9 |
| tail X1-X4 | 3.5-4.5 |
| **chain total** | **about 21-22 [D]** |
| copy fan-out wall P4/P6, on top | 11.5 [M] |

**What B targets.**
- (a) Passes on the submit thread that only re-read what translation already knew. B1 moves them into translation.
- (b) Serial waits where the submit thread does nothing useful. B2 overlaps the steps loop with the copy fan-out.
- (c) Rebuilt-every-submission scratch. B3 keeps it.
- (d) The translation gate. B5 translates the line's head first.

**What B does not shrink.**
- Copy bytes. Those belong to zero-copy and PORT_GUARD.
- Kernel asking cost. See B8: there is no exact cross-frame skip.
- Per-call translation cost, about 27 µs a draw. That belongs to design A (data-oriented). B6 covers only the reuse part.

---

## 2. The items: what moves where

| # | work | today: thread and path | with B: thread and path | total CPU | stage |
|---|---|---|---|---|---|
| B1 | Per-submission step walks: `asked_spans` (host.rs:4817), `stale_under_flights` gather (:4837), `collect_front_spans`/`front_spans` (:13720/:13517), `declared_writes` (:8029), texture order | victory-submit, CRIT, 4-6 passes over about 35k refresh steps and 16k fills per frame | **victory-list**: one pass per list at `HostList::close` (host.rs:11751, after `take_coming`). On victory-submit, a small merge of per-copy entries. | **falls** (about 5 passes become 1) | 1 |
| B3 | Per-submission scratch: `Batch::default()` (host.rs:10922, 4 maps and 5 Vecs), the ByCopy maps in the walks, `touches`, the `air` clone (:10999), fan-out job Vecs | victory-submit, made fresh 17× per frame | victory-submit, kept and cleared; `air` becomes a shared snapshot | falls | 1 |
| B5 | Which recording is translated first | `READY` FIFO (thin.rs:165) | the recordings the line's head waits for go first | same | 1 |
| — | `THROTTLE_PROBE=1` `prepared_ranges` (host.rs:4349; a full walk pushing about 50k ranges a frame, measurement only) | CRIT tail X2 | off in the launcher for non-throttle runs | falls | 1 (config) |
| B4 | The once-a-second log lines (`Meter::frame` → `lines`, host.rs:14861) | CRIT, a spike once a second | a `victory-meter` thread gets a snapshot (only if the prep-split shows ≥1 ms) | same | 1 (conditional) |
| B2 | The steps loop P5 (`run_deferred`, host.rs:12996) | CRIT, after the front fan-out has joined | CRIT, **beside** the front fan-out; the join moves to after the loop | same | 2 |
| B6a | Repeated identical state calls in one list (PSO, IA buffers, topology, viewports and scissors, heaps, targets by copied record) | GATE, driver calls | skipped | falls | 3 |
| B7 | Taking a card copy's changed runs into send memory, for copies whose refreshes are final | CRIT at P10 (`card_before`, host.rs:8552) | wide workers during the steps loop | same | 3 |
| B8a | Kernel askings over the hull of each copy's refreshes | CRIT P1 | askings over the union of page runs (exact superset of what is refreshed) | falls if counter c4 says so | 3 |

**Not moved, and why.**
- `ExecuteCommandLists`, `Signal` and `Present` stay on one thread in today's order (SY-2, SY-8). The sender split (`submit_split`) measured no gain here.
- `prelude()` stays on the submit thread. The state patches it records depend on the resource states left by earlier submissions, in order.
- Settles stay where they are. Copy-back belongs to the zero-copy team.

---

## 3. The items in detail

### B1. List digests: walks move into translation (stage 1, `VICTORY_PREP_DIGEST`)

**What.** Translation already knows a list's steps. After `close()` they never change: `take_coming` splices the aside refreshes in at close, host.rs:11793. So, once per list, the closing thread computes a **digest**: a pure function of `deferred.copies`. The submit thread then merges digests instead of walking every step 4-6 times per submission.

Per list, the digest holds:
- `gen`: the generation of `deferred.copies` it was made from (see invalidation).
- `copies`: entries in **first-touch order**, where a touch is a Refresh or a GpuWrite. Each entry holds:
  - `Arc<Shadow>`;
  - `hull` = (min from, max to) over all of the list's Refresh steps of that copy;
  - `pre` = the hull of the Refresh steps that come **before the list's first GpuWrite of that copy**;
  - `wrote` = whether the list has a GpuWrite of that copy.
- `writes`: per copy in **first-GpuWrite order**, its GpuWrite ranges in step order, de-duplicated by (copy, at, len).
- `textures`: the `Step::Texture` stagings in step order.
- `marks`: the step indices of Copy, Placed, Run and Host steps. These are for later consumers (B2, `late_blocked`), not used in stage 1.

**Merges.** These sit on victory-submit and are exact by construction:
- **`asked_spans`.** The union of each copy's `hull` over the lists, kept where `asked_ahead()` holds. The predicate is evaluated once per copy at merge time. The output is consumed as a set (`ask_once` builds a disjoint union), so it is compared as a set.
- **`stale_under_flights`.** Copies in merged first-touch order, each with its hull. `writes_pending()` is evaluated once per copy at its first sight, exactly as the walk does with `or_insert_with`. **Order is significant:** `merge_under_writes` shares one `runs_left` budget across the spans, so the order must match the walk.
- **`front_spans`.** Walk the lists in order, adding 1 to `part` at each list index in `parts`. For each entry of a list, in order:
  - if `given[copy] != part`, the span grows by `pre`;
  - if `wrote`, then `given[copy] = part`.
  This is the walk's rule (host.rs:13517-13557) applied per list. It is exact because a part boundary never falls inside a list, and after a list's first write of a copy, every later refresh of that copy in the same part is excluded anyway.
- **Texture order.** The concatenation in list order, de-duplicated by the `textures` map as today.
- **`declared_writes`.** The concatenation in list order, with the global `seen` set as today. The order is the same as the walk's.

**Lists without a digest.** The card-steps own list made at submit, lists closed while the switch was 0, and stale digests all get one computed on the spot by the same function. Merges never mix "walked" and "digested" semantics.

**Invalidation (exact).**
- `Deferred` gains a `copies_gen: u64`. It is bumped by every push, splice, clear or removal on `copies`: `defer_*`, `take_coming`, `clear_keep_capacity` (host.rs:3580) and `title_written` paths that touch `copies`.
- A digest is used only if `digest.gen == copies_gen`; otherwise it is recomputed.
- A list reset drops the digest.
- The digest never caches the dynamic per-copy predicates (`asked_ahead`, `writes_pending`) or the per-submission `taken` set of card steps.

**Why the title and the GPU cannot tell.** The same spans, in the same order, reach the same consumers at the same points in `Host::submit`. Only *where* the spans were computed changes, and the kit is silent on that.

**Check mode.** `prep_digest = check` (a live value) computes both on every submission. Each predicate is evaluated once and shared, so the comparison is about structure, not about the timing of a race. Results are compared: as a set for `asked_spans`, order-sensitive for the others. Mismatches are counted in a frame-line tail, `prep digest: lists N, made at close N, made on the spot N, merge µs, check mismatches M`, and the first mismatch is logged once with the list, copy id and step. **M must be 0** before `1` is judged.

**Live switch.** Values 0, 1, alt and check; default 0.
- The digest is computed at close only while the switch is not 0. When the switch is flipped on, older lists get on-the-spot digests, so the result is correct at once.
- alt alternates per frame, for an A/B inside one run.

**Gain [E].** Critical path on this rig: **-1.0 to -1.8 ms**. That is the P4 walk with its 35k-entry `touches` Vec and map, about 0.6-1.0; the P1 walk, about 0.15; the P2 gather, about 0.3; the P9 walk with its `seen` set, about 0.2.
- Total CPU falls by about 2-3 ms per frame: about 5 passes become 1 pass of about 20-40 ns per step at close, which is about 1 ms on the list threads.
- On a 6-core CPU: about -1.3 to -2.3 ms of critical path, plus the same CPU saving.
- Confidence: medium. Counter c1 gives the real pass times and the ratio of steps to digest entries.

**Effort.** About 1 day: the digest function, 5 merges, the gen counter, check mode and tests.

**Later.** The digest's per-copy spans are exactly what a pull-in-place plan (zero-copy stage 2) or B2 needs, without another walk. If design A replaces the step list with columns, B1 falls out of A's recording for free.

### B3. Kept per-submission scratch (stage 1, `VICTORY_PREP_KEEP`)

**What.**
- A `Batch` taken from a one-slot pool on victory-submit and cleared before use (`reset_keep_capacity`: clear every map and Vec, `front = false`) instead of made with `Batch::default()` (host.rs:10922).
- The same for the merge maps of B1, the `firsts` and `lists` Vecs, the fan-out job Vecs and the `Done` Arcs.
- `line().written.clone()` (host.rs:10999) becomes an `Arc` snapshot. `Line` mutates it through `Arc::make_mut`, so a copy happens only when the line changes while a submission still holds the old snapshot.

**Exactness.** A cleared container is observably the same as a new one; the code asserts that it is empty at take. The `air` snapshot holds the same contents at the same moment.

**Gain [E].** This rig: -0.4 to -1.0 ms. On a 6-core CPU: -0.5 to -1.2 ms. Total CPU falls by about the same.
- The mimalloc run (9f-mi against 9f plain, different launches) suggests allocator traffic costs about 0.5 µs per draw overall.

**Effort.** About 3 hours.

**Coordination.** Build B3 after the #3905 cheap-fixes port (its `Host::submit` linear `retain` fix touches the same function), so the two do not conflict.

### B5. The line's head is translated first (stage 1, `VICTORY_THIN_HURRY`)

**What.**
- When `Lane::step_within` (behind.rs:389) finds nothing free and the oldest head is a folded `Job::Lists` not yet translated (`Ask::Lists`, behind.rs:755), it calls `thin::hurry(&recordings)`.
- Each recording that is not done gets `urgent = true`. If it is waiting in `READY` and nobody is running it, it moves to the front of `READY` (thin.rs:165, a VecDeque of at most a few dozen entries).
- Later `hand_over`s of an urgent recording `push_front`.

**Exactness.** Chunks of one recording still run in order, on one thread at a time (`scheduled`, thin.rs:198-199). Only the order *between* recordings changes. With 8 translating threads that order is already arbitrary today, so nothing correct can depend on it. Hurrying the oldest moves translation *closer* to submission order. There is no starvation: only the line's heads (one per queue) are ever urgent.

**Gain [E].**
- This rig: 0 to -1.5 ms. The gate costs 0-3 ms [map 3b].
- On a 6-core CPU: **-1 to -4 ms**. There, 8 translators share the title's cores and the submit thread waits at folded Lists (map 5).
- Total CPU is unchanged.

**Effort.** About 3 hours. It needs counter c3 (time the submit thread waits on untranslated heads, and `READY` depth at that moment).

### Config: probe off (stage 1)
`VICTORY_THROTTLE_PROBE=0` in every launcher whose run is not about the throttle. `prepared_ranges` (host.rs:4349) walks every step and pushes about 50k ranges a frame on the critical path, for measurement only. Gain [E]: -0.4 to -0.8 ms. No code change.

### B4. Log lines aside (stage 1, only if the prep-split shows ≥1 ms per second in `Meter::lines`)
**What.** The counters keep being drained where they are; only formatting and writing go to a `victory-meter` thread.

**Caveat.** Some `line()` functions drain and format in one call, and `lines` touches the window caption and `publish_pace`. The first version moves only the `tracing` writes, through a non-blocking writer; the caption stays on the submit thread.

**Gain.** It removes a spike once a second; the average is under 0.1 ms. Effort: 2-4 hours. Low priority.

### B2. Refresh while stepping (stage 2, `VICTORY_REFRESH_OVERLAP`)

**What.** Today `Batch::refresh_front` (host.rs:13954) fans the submission's front spans and due textures out to the wide pool and **joins** before the steps loop (host.rs:11021-11028). The submit thread helps inside `wide()` (shadow.rs:2285). With B2:
- the front fan-out is **started** through a new `shadow::wide_begin`, which returns a `Ticket` with a completion flag per job index;
- the submit thread runs the steps loop at once;
- the ticket is joined after the loop, and the submit thread helps with the remaining jobs at the join;
- then `batch.fill()`, the join and `ask_ahead_done()`, then `batch.flush()` as today.

**Conflict rules.** Before the submit thread executes step i, it waits for the jobs that conflict with it. This is the whole exactness argument:

| step | what it does to shared state | wait for |
|---|---|---|
| Refresh | `Batch::add`; the bookkeeping maps belong to the submit thread | nothing |
| Fill | pushed to `batch.fills`; `batch.fill()` reads title memory and writes our upload memory | nothing (two readers of title memory commute) |
| Plane | reads a CPU-written plane, writes per-list upload | nothing |
| Texture | marks it due if it is not in the front's textures | nothing |
| GpuWrite(c) | `flush_one(c)`, then the `Shadow::writing` snapshot of c's CPU side | **c's front job** (the snapshot must come after c's refresh) |
| Copy(dst) | writes title memory, then `watch::wrote`, then `title_written_at` | **every job whose span or texture memory overlaps [dst, dst+len)**. If `inplace::has_alias(dst, end)` or `shown_bytes`, or `WRITTEN_AT` is off: **join all** (today's full flush) |
| Placed | reads src; writes dst through `title_written_at` when free; bytes are applied to the shadow after `card_before` | the jobs overlapping dst, plus p.shadow's job; join all if dst has an alias |
| Run | writes unknown title memory; `ask_once_end` | **join all** (as today: `batch.fill()` and `title_written()`) |
| Host | host-only writes; may use a texture check's result (the class of cuebert #1314) | **join all** |

**Why that is exact.**
- Refresh jobs only read title memory and the journal, write their own copy's CPU side, and mark card-dirty ranges under that copy's lock.
- Between conflict points, the steps loop only reads title memory, writes our upload memory, and changes maps that belong to the submit thread.
- Every write-after-read pair on title memory, and every read of a copy's CPU side after its refresh, keeps today's order. Every other pair commutes.
- Card-dirty sets are read only by `card_before`, after the join.

**Proof points the implementer must give**, each with a test:
- **(a) Stamps.** `Shadow::update` must take its journal stamp so that a job that finishes after a non-overlapping `watch::wrote` (which moves `ahead_asked`) still claims only pages it really read after the asking.
- **(b) No copy in two fan-outs at once.** No copy is refreshed by both the front ticket and a later `flush_all` at the same time. By construction, a non-front refresh of copy c exists only after c's job was waited for (GpuWrite, or overlap on a Copy). Add a debug counter that asserts this.
- **(c) Help order.** `wide()` callers pop from the shared queue (shadow.rs:2331), so a `batch.fill()` fan-out inside the loop may run front jobs. That is allowed, because front jobs do not depend on the steps.

**When B2 gives nothing.** If a submission's first Run, Host or aliased Copy comes early in its steps, the loop joins almost at once and nothing is saved. **Gate it on counter c2**: per submission, the front fan-out wall, the steps-loop time up to the first full join, and the waits that rules GpuWrite/Copy/Placed would add. Its "would-save ms per frame" line decides go or no-go.

**Gain [E].**
- It saves about min(loop time before the first full join, front wall) × (n-1)/n, where n is the number of wide threads plus the submit thread.
- This rig (n = 9): **-1.5 to -3.3 ms**.
- A 6-core CPU (n = 4, wide pool = 12/4 = 3, and the submit thread joins after the loop): **-1.5 to -3.5 ms**.
- Total CPU is unchanged.
- The frame line's "copies" figure will include the overlapped loop, so the judge reads preparing and submit-thread busy time, not "copies".

**Effort.** 1.5-2 days. `wide_begin`/`Ticket`, the conflict index (front spans sorted by `from`, binary search; spans per submission are in the hundreds), and tests.

**Excluded** while `upcheck::on()` and with `split_send` publishing (the switch is forced to 0 there at first).

### B6. Translation reuse: what survives and what does not (stage 3 / no-go)

**B6a. Redundant state filter (stage 3, `VICTORY_SAME_STATE`).**
- **What.** Per host list, the last argument words of PSO set, IA vertex and index buffers, topology, viewports and scissors, descriptor heaps, and render and depth targets. For targets, the words are the **copied** RTV/DSV records (thin.rs copies them at the call), never the handles. An identical call is skipped.
- **Invalidation.** List reset, `ClearState`, an executed bundle, and any root-signature or heap change, for the bindings those invalidate.
- **Never filtered.** Root-signature sets, root arguments and tables (the D3D12 rules there are subtle and the saving is small).
- **Exactness.** D3D12 defines these sets as pure state with no side effects. Identical arguments leave the same state.
- **Gain.** Only as large as the counter of identical calls says (c5b). If it is about 2 of the ~10 driver calls per draw: about -0.5 µs a draw, which is about -3 ms of CPU a frame. That is gate relief on weak CPUs, and about 0 on this rig's critical path.

**B6b. Cross-frame whole-draw cache: NO-GO.**
- **The exact key would be:** pipeline, root signature, every root word (root CBV addresses included), the record words of every table entry the shader can index, the bytes behind every root CBV and every upload fill, and the list's resource-state epoch.
- **Why it fails.** Validating that key costs the reads it would save. The title's per-frame rings change addresses and contents every frame, and it may reuse frame-indexed memory without fences (FP-7, SY-9).
- **Counter c5** (repeat rate of draw-input hashes across frames) closes this with a number. No build.

**B6c. Persistent descriptor tables across lists and frames: NO-GO for now.**
- **The exact key would be:** heap, table handle, n, the RecordHash of the n×12 tag bytes (read now), the zero mask, and the view-table generation of every index.
- **Lifetime.** The table could be dropped only after every flight that names it has landed (fence-tracked), which is a new slot pool beside the per-list dynamic ring.
- **Why no-go.** The most it saves is `alloc_dynamic` plus CopyDescriptors, and table fills are **0.79 ms of CPU a frame in total** [M]. `readable()` must still run per list. `table_same` and `fresh_tables` (draw.rs:4817, :4885) already skip the mirror and per-list rework when the record words, heap, handle, kind, tested depth and list epoch are unchanged.
- **Revisit** only if the prep-split shows L7 alloc plus copy above 2 µs a draw.

**Not B.** Decoding a view is already a tag lookup by index and generation (descriptor.rs:1527), and `find_any` already has the per-thread `FOUND` memo with a generation counter and a SeqCst re-check (shadow.rs:8041-8089). That memo is the house pattern every new cache in B copies. The per-call costs (state mutex per call, map lookups, Arc and Vec churn) belong to design A.

### B7. Early take of final card copies (stage 3 sketch, `VICTORY_CARD_TAKE_EARLY`)

**What.** P10 scans every card copy's CPU side for changed runs and copies 25.5 MB in about 600 runs plus about 130k scatter words into send memory (1.69 ms [M] of about 3.9). B7 does that taking early, on a wide worker during the steps loop, for copies whose refreshes are **final**: the B1 digest shows no refresh of the copy outside the front, and the B2 rules show no overlapping title write in the submission.

**Rules.**
- The `sent_as` number is still taken under `QUEUE_ORDER` at today's point (host.rs:8579). Only the byte movement moves earlier, into per-copy staging.
- A copy refreshed or landed into after its early take is taken again at P10. Each copy has a refresh-and-landing generation that is checked at P10.
- The #2433 shape (scout 1340) applies directly. Every async reader of `Shadow::data` is joined **before** `placed_copy` (host.rs:11093-11095), before any refresh of that copy, and before any landing merge into it. Build B7 only after the #2433 audit of today's tree is closed.

**Gain [E].** -0.8 to -1.7 ms on this rig, about the same on a 6-core CPU. The total is unchanged. It is gated on the prep-split's P10 split (scan, memcpy, record).

**Effort.** 1.5-2 days.

### B8. Write-watch asking: no exact cross-frame skip

**B8a. Tight askings (stage 3, `VICTORY_ASK_TIGHT`).**
- **What.** Ask the union of each copy's refreshed page runs, merged across gaps of at most G pages, instead of the hull per copy. The B1 digest can carry the runs.
- **Exactness.** The standing asking must cover every range the submission refreshes, and the union does. Ranges added later (the own list) are asked through `ask_also` as today. Pages outside the union are never refreshed by this submission, so not asking them hides nothing. They stay in the kernel's bitmap for whoever asks next (MEM-7).
- **Value.** Only if counter c4 (hull pages against union pages, and kernel µs split by pages found against calls) shows hull pages the title writes but nobody refreshes. Those are reset and re-found every asking today.

**B8b. Asking N at the title's submit call, while N-1 is prepared: NO-GO for now.**
- The journal holds one standing asking (`kept`/`ahead`, watch.rs:735-794).
- `ASK_BESIDE` netted about 0.5 ms and was taken out of CPU_CARD after the CC1/CC2 picture bugs. `ASK_EARLY`'s 650 askings a frame left the submissions' own askings no cheaper (watch.rs:589-593).
- It needs a per-submission journal, which is a design-A-sized change.

**"Skip re-asking unchanged pages" as such** has no exact form. The only signal for "unchanged" is the kernel bitmap itself (MEM-7), and the journal already answers about 8.5k of the 9.8k batched refreshes without the kernel [D].

---

## 4. Cache keys and invalidation (consolidated)

| cache / reuse | key | valid while | invalidated by | on a miss | check |
|---|---|---|---|---|---|
| B1 list digest | the HostList plus `copies_gen` | `gen == copies_gen` | any push, splice, clear or removal on `deferred.copies`; reset | recomputed on the spot (same function) | `prep_digest=check`: 0 mismatches |
| B1 per-copy predicates | not cached | — | — | evaluated once per copy at merge, as the walk does at first sight | shared in check mode |
| B2 front ticket | per submission | until its join | any conflict step in the table above | wait for the conflicting jobs or join all | debug counter: no copy in two fan-outs |
| B3 kept scratch | none | — | cleared before every use | — | assert empty at take |
| B3 `air` snapshot | an `Arc` of `Line::written` | while held | `Arc::make_mut` on change | — | same contents (unit test) |
| B5 urgency | none (an ordering hint) | — | — | — | per-recording chunk order unchanged (test) |
| B6a same-state | per list, the argument words (copied records for targets) | until reset, ClearState, a bundle, or a root-signature or heap change | any of those | emit the call | count skips; the picture A/B |
| B7 early take | per copy per submission, plus the refresh-and-landing generation | until P10 | a refresh, landing or `placed_copy` on the copy | take again at P10 | upcheck in a diagnostics run |
| B8a tight asking | per submission, the union of page runs | the submission's standing asking | as today (`ask_once_end`) | `writes` asks per flush, as today | journal-coverage unit test |
| B6b whole draw (rejected) | see B6b | — | rings change every frame (FP-7) | — | counter c5 |
| B6c persistent tables (rejected) | see B6c | until every naming flight lands | — | — | — |

**House rule for any new cache.** The house pattern is the `FOUND` memo (shadow.rs:8041). A generation counter is bumped under the writer's lock. A hit is re-checked after a SeqCst fence. "Unknown" means a miss.

---

## 5. Estimates

All values are [E] until the prep-split and counters c1-c5 come in. The 6-core model is 6C/12T with one L3, single-core speed 20-30 % lower, a wide pool of 3, 8 translators sharing the title's cores, and translation gating (map 5).

| item | crit. path, this rig (ms) | crit. path, 6-core (ms) | total CPU per frame | confidence |
|---|---|---|---|---|
| B1 digest | -1.0 to -1.8 | -1.3 to -2.3 | -2 to -3 ms | medium |
| probe off (config) | -0.4 to -0.8 | -0.5 to -1.0 | -0.4 to -0.8 | high |
| B3 keep | -0.4 to -1.0 | -0.5 to -1.2 | -0.5 to -1.2 | medium |
| B5 hurry | 0 to -1.5 | -1 to -4 | 0 | medium-low |
| B4 log aside | spike only (<0.1 average) | same | 0 | high, small |
| **stage 1 total** | **-1.8 to -5.1** | **-3.3 to -8.5** | **-3 to -5** | |
| B2 overlap | -1.5 to -3.3 | -1.5 to -3.5 | 0 | low until c2 |
| B7 early take | -0.8 to -1.7 | -1 to -2 | 0 | low until the P10 split |
| B6a same-state | about 0 (gate) | -0.5 to -2 | -2 to -6 (if c5b) | low |
| B8a tight asking | 0 to -1.5 | 0 to -2 | 0 to -1.5 | unknown until c4 |
| **all stages** | **-4 to -11.6** | **-6 to -18** | **-5 to -12** | |

**Reading the totals.**
- On this rig, stage 1 brings the 38 ms route toward about 33-36 ms. All stages give about 27-34 ms, bounded by the card at about 26 ms.
- On a 6-core CPU, B helps the submit thread most (B5 above all), but our threads' **270-290 ms of CPU per frame** barely moves.
  - Weak CPUs still need design A's per-call translation cut (156 ms) and the zero-copy team's copy and copy-back work.
  - B alone is not the weak-CPU fix. It is the critical-path part of one.

---

## 6. Staged plan

**Stage 0 (measure only).** Fold this into the prep-split build if `MAX-PREPSPLIT-1` lacks it; otherwise make one small counters commit.
- **c1.** Per submission, ns per walk (`asked_spans`, `stale` gather, `collect_front_spans`, `declared_writes`, `prepared_ranges`, `late_blocked`, `refreshes_for_submit`), plus refresh steps against would-be digest entries.
- **c2.** Per submission: the front fan-out wall; the steps-loop time up to the first Run, Host or aliased Copy; and the B2 waits that would be needed. Logged as a "would-save ms per frame" line.
- **c3.** The submit thread's wait on untranslated heads (ms per frame), and `READY` depth at that moment.
- **c4.** Asked pages, hull against union of page runs, plus kernel µs split by call count and pages found.
- **c5.** The repeat rate of draw-input hashes across frames (closes B6b), and **c5b**, identical state calls per list by kind.
- **c6.** P10 split into the changed-run scan, the byte copy into send memory, and recording.
- **c7.** `Meter::lines` µs per second.

**Stage 1.** Branch `exp/max-prepb1` from batch9d, or from batch9d plus the #3905 and PORT_GUARD ports if they have landed.
- **B1** `VICTORY_PREP_DIGEST` (live: 0, 1, alt, check; default 0).
- **B3** `VICTORY_PREP_KEEP` (live 0/1, default 0).
- **B5** `VICTORY_THIN_HURRY` (live 0/1, default 0).
- Probe off in the launcher. B4 only if c7 shows ≥1 ms.
- Each switch goes in `perf::ALL` and modmenu `SWITCHES` in the same order. The default-0 asserts are kept.
- Effort: about 2 days in all (B1 1, B3 0.4, B5 0.4, counters 0.3).

**Stage 2.** B2 `VICTORY_REFRESH_OVERLAP` (live: 0, 1, alt; default 0). Build only if c2 shows at least 1 ms a frame would be saved on this rig. Effort: 1.5-2 days.

**Stage 3.** Each item is gated by its counter: B6a (c5b), B7 (c6, plus the #2433 audit closed), B8a (c4). Effort: 1 to 2 days each.

---

## 7. Tests (unit and GPU, no game; `--test-threads=1`; lock samples are 20 runs each with `--exact`)

**B1.**
- **Property test.** 10k random step lists over 1-12 lists per submission, with random part boundaries, Refresh, GpuWrite, Copy, Run, Placed, Host, Texture and Fill steps, and random `asked_ahead`/`writes_pending` per copy. The merged digests must equal today's walks: as a set for `asked_spans`, and with order for `stale`, `front_spans`, textures and `declared_writes`.
- **Fixtures.** The existing `front_spans`/`written_spans` cases (host.rs:13603-13664) must pass through the digest path.
- **Invalidation.** A step pushed after close makes the generation mismatch and forces an on-the-spot digest. `take_coming` splices a refresh in and the digest sees it. A reset drops it.
- **Mutations that must fail.** Ignoring `Part`; using `hull` for `front`; dropping the order of `stale`; caching `writes_pending`.
- **Check-mode test.** An injected divergence is counted and logged once.

**B3.** A fuzz test runs the same random sequence of `Batch` operations (add, flush_one, title_written_at, refresh_front) on a fresh `Batch` and on a reused, cleared one; the outputs must be identical. The `air` snapshot is unchanged after a line change while it is held.

**B5.**
- Urgent recordings pop before others.
- A recording's chunks keep their order.
- There is no starvation: the non-urgent ones finish within a bound.
- A lane test: a folded head that waits for an untranslated list is hurried and the line proceeds in the title's order. The line's queue order is unchanged in the `split_tests` and behind tests.

**B2.**
- A slow-job injection, like `SENDER_SLOW_MS`. A Copy over a pending span must give the same final CPU side and the same journal stamps as the sequential path.
- A GpuWrite snapshot is taken only after its copy's refresh.
- Run, Host and aliased Copy join all.
- 500 random schedules compare CPU sides, journal notes, card-dirty sets and upload fills with the switch off.
- `host::refresh_tests::landings_title_writes_and_light_refreshes_at_once` passes with the switch on.
- A lock sample, plus stamp proof (a), with a test that injects a non-overlapping `wrote` mid-job.

**B7.** The #2433 reproducer shape: an async reader of `Shadow::data` against `placed_copy` and a landing. It must always be joined first, so the bytes sent equal the sequential path's.

**B6a.** For each filtered call, a WARP list recorded with and without the filter replays to the same render-target and UAV bytes. A root-signature change between two identical PSO sets is still emitted.

---

## 8. Judge plan (one run per stage; the answer comes from log lines)

**Stage 1, run 1.** Route at cap 256 with the 9d launcher, plus `VICTORY_THROTTLE_PROBE=0`; OWN_CPUS=auto, FG off. Phases of about 60 s each at matched draws:
1. A: all 0.
2. **check**: `prep_digest=check`. The mismatch tail must read 0. **STOP-RUN at once if it does not.**
3. B: `prep_digest 1`, `prep_keep 1`.
4. C: B plus `thin_hurry 1`.
5. A again.

**What to read per phase:**
- the frame line's preparing ms and µs per draw;
- the line thread's "that thread worked X ms";
- the card idle behind the submit thread;
- the thin line;
- the new tails: digest (merge µs, made on the spot, mismatches) and hurry (head waits ms, hurried N).

**Stop rules.** End the run when the four phases are read, or at once on a mismatch, a "panicked" line or a device removal.

**Expected.** B against A: preparing about -1.5 to -3.5 ms. C against B: -0 to -1.5 ms here.

**Stage 1, run 2 (6-core emulation; only if run 1 gains ≥1 ms and shows 0 mismatches).** The process is restricted to 6 cores (12 logical processors) of die 0, OWN_CPUS off (map 7). Phases A and C. This gives the weak-CPU number directly.

**Stage 2.** One run with `refresh_overlap` set to alt, plus upcheck in a diagnostics build, or the picture A/B for the user.

---

## 9. Risks and interplay

- **B1** is low risk: a pure function, with a check mode that runs in game. The main trap is a later code path that pushes steps after close without bumping `copies_gen`. Every push goes through `Deferred` methods, and a test greps for raw `copies.` pushes.
- **B2** is medium risk: the CC1/CC2 class (an asking that stands answers from older news), and the cuebert #1314 class (callbacks before a check). Both are covered by "join all" for Run, Host and aliased Copy. Proof (a) is the one subtle point. It is gated on c2, so it is not built for nothing.
- **B5** is low risk. Watch for any cross-recording assumption about the dynamic-slot ring. The current 8-thread order already breaks such an assumption, and hurrying the oldest only makes order closer to submission order.
- **B7** touches the #2433 race class. It is not built before that audit.
- **Other ports.** PORT_GUARD and #3756 WRITTEN_EPOCHS change refresh cost, not B's walks; B composes with them. #3905 touches `Host::submit`, so B3 is built after it.
- **Zero-copy.** B never touches landing or copy-back. The B1 digest's per-copy spans and B2's per-copy completion are reusable by pull in place, but nothing in B waits for it.
- **Design A.** If A replaces `Vec<Step>` with columns or per-copy runs, B1 becomes A's by-product and B2's conflict index comes from A's data. Neither design blocks the other.
