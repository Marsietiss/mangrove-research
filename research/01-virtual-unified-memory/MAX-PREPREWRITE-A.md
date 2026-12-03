# MAX-PREPREWRITE-A: design A, a data-oriented rewrite of the hot preparation stages

This is a design only. No code was changed, and no cargo build or game run was made.

- **Kit.** GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`) is the source of truth. It is paraphrased here and nothing is copied. Kit pages re-read for this note, under `[kit-docs-root]/`:
  - `[kit-ref:f1533fe9]`
  - `[kit-ref:a0fa9fb2]`
  - `[kit-ref:7b07bc52]`
  - `[kit-ref:2ab7229e]` (descriptor heap section)
  - `[kit-ref:3f277511]`
- **Findings.** They are cited by ID from `W\build-gdkx-findings\docs\gdkx-findings\`: CL (command lists), MEM (memory and write tracking), SY (sync and fences) and TH (threads and cores).
- **Code.** `W\build-max-batch9d` (exp/max-batch9d 453b55735), read only. File:line references point into `crates\victory-gpu\src\`.
- **Numbers.** They come from `W\MAX-PREPREWRITE-MAP.md`:
  - [M] measured in a 9d log;
  - [D] from batch 5 diagnostics, used as a proxy;
  - [E] my estimate.
- **Notes not yet written.** MAX-PREPSPLIT-1, MAX-PORTGUARD-1, MAX-CHEAPPREP-1 and MAX-EPOCHS-1 did not exist when this note was written. Every [E] here is to be replaced by the prep-split numbers. Section 8 says which results would kill which stage.
- **Out of scope.** These belong to the zero-copy team: copy-back, land in place, title pages as GPU heaps, the copy-back split counters, and the stage 2 pull-in-place design. Design A neither needs them nor blocks them (section 7).

## 0. Bottom line

- **The submit thread holds the frame.** victory-submit is busy 34.9 of 38.0 ms, and the card idles 10.9 ms behind it [M]. Outside the memcpy itself, most of that time is bookkeeping, not work on bytes, repeated over the same ~51k steps per frame:
  - 8-10 separate walks over `Deferred.copies`, each hashing `Arc` pointers again;
  - per-span lock-and-scan checks that end in "nothing new" 8.5k times out of 9.8k [D];
  - 44 fan-out barriers a frame, built from `Box`, `Arc`, `Mutex` and `notify_all`;
  - per-submission hash maps rebuilt from nothing 17 times a frame.
- **Design A replaces these with flat structures, each written by one owner:**
  1. A **dense copy slot** (`Slot`, a u32 plus a generation) in place of `Arc<Shadow>` keys in hot paths, with a lock-free **page-stamp floor** per copy.
  2. A **ListSummary** per recording, built by the translating thread while it records, with no lock.
  3. A **SubmitFrame** arena per submission, filled by one merge over the summaries and indexed by generation stamps, so it needs no clearing and no hashing.
  4. A **FlightWriteIndex**, an immutable snapshot of what the flights in the air write.
  5. On top of these: a **one-pass triage** on the submit thread that drops "nothing new" spans before anything fans out, and later a **fan-out engine** with no allocation per job.
  6. In later stages, the step lanes and draw records take the `Arc` traffic, the mutexes and the hashing out of translation.
- **Contract (kit).** All of this is host bookkeeping. The title can observe only three things:
  - that its bytes reach the card after its submit call and before its lists run;
  - the order of queue work and fences;
  - the contents of descriptors and constants when the GPU runs.

  Design A keeps all three (sections 1 and 2).
- **Stage 1** is the biggest win with the least risk.
  - **Switch.** Live switch `prep_flat` (`VICTORY_PREP_FLAT` = 0 | 1 | check | alt), default 0. The `check` mode runs old and new side by side, acts on the old answers, and counts any disagreement.
  - **Contents.** Summaries, SubmitFrame, FlightWriteIndex and the triage.
  - **Estimate.** About -3 to -6 ms on the submit thread on this PC, and about -5 to -9 ms per frame on a 6-core CPU [E].
  - **Effort.** About 4 agent-days.
  - **Why the risk is low.** Every new answer is either equal to an old one (tested by equality, and counted live in `check`) or a conservative "clean" that falls back to the exact check.
- **Stages 2 to 4.**
  - Stage 2, step lanes instead of `Vec<Step>`: translation CPU -15 to -25 ms per frame.
  - Stage 3, the fan-out engine plus flat run buffers: -2 to -4 ms on the critical path.
  - Stage 4, struct-of-arrays draw records with batched table writes: translation CPU -35 to -50 ms per frame, which matters most on 6-8 cores.

## 1. Contract question 1: what the console promises, and what design A may therefore do

| # | What the console promises the title | Source (finding / kit page) | What design A relies on it for | What design A must not do |
|---|---|---|---|---|
| K1 | **A list call only records.** The GPU reads descriptor heaps, constants, upload memory and indirect arguments when the list runs, not when it is recorded. | SY-10, MEM-5; the ExecuteCommandLists page (asynchronous execution). Our side: host root signatures declare tables `DESCRIPTORS_VOLATILE \| DATA_VOLATILE` and root descriptors `DATA_VOLATILE` (`pipeline/host.rs:664-665, :689`). So on the PC, a host heap slot may also be written at any point until the list executes. | Building summaries at record time. Decoding a chunk into flat draw records and resolving or writing descriptors in batches, at any point before the submission's `ExecuteCommandLists` (stage 4). | Reading at translation anything D3D12 takes at the call and the title may rewrite right after: arrays, and render-target and depth views. `thin` copies those into the word stream (`list/thin.rs:20-27`), and that stays. **Dropping or reordering the submission-time heap sync** (`descriptor.rs:244`, `make_waiting` at `host.rs:11148`). Records read at translation are only provisional, because the title may write a record after recording the draw (SY-10). |
| K2 | **One writer per list.** The title synchronises access to queues and lists itself. Nothing protects a list that one thread records while another executes it. | `[kit-ref:f1533fe9]` (queues are not thread-safe); ExecuteCommandLists, asynchronous section. Ours: one victory-list thread runs a recording at a time (`thin.rs:249`, the `scheduled` flag). | Per-recording lanes and summaries are single-writer with no lock. They are published by the Release store of `Recording::done` and read after an Acquire. | Letting the submit thread read the summary of a recording that is not `done`. Lists executed while still open keep recording; the lane gate already waits for them. |
| K3 | **Execute before close, and executing again.** An executed open list holds back later work on its queue until it closes. A closed list may be executed again, and the title makes sure the GPU no longer reads it. | ExecuteCommandLists page; KickoffX page; SY-2. | A summary describes a recording and holds for every execution of it. | Storing in a summary anything that depends on memory state, such as a triage result or an under-flight merge. Those are recomputed for each execution. |
| K4 | **Order.** Each queue is FIFO. Only fences order queues and submissions. Nothing is flushed at an `ExecuteCommandLists` boundary. | SY-1, SY-2, SY-4. | Stages 1-3 keep the number and order of `ExecuteCommandLists` and `Signal` calls exactly as they are. Split submission measured no gain here, so A leaves it alone. | Signalling before work queued ahead. Reordering within a queue. |
| K5 | **Descriptor and constant visibility.** Records are memory that is read when the draw runs, and nothing tells the runtime which slots changed. Root tables keep 32 bits. Root constants are arguments of the call. | SY-10, CL-4, DV-1; the descriptor heap section of the graphics-memory overview (CPU reads of those heaps are reads of write-combined memory). | Batched table writes. Reuse across draws, and across frames, only under the existing `table_same` proof: record words, heap, handle, kind and list epoch all unchanged. | Keying reuse on the handle alone, or across a title write to the heap that the heap sync did not see. |
| K6 | **CPU-write visibility.** A CPU write is owed to the GPU from the next submission after it, once the title has drained and flushed it. Inside a submission it is owed only through a list-side wait on a value the title writes. A write made after a submission is not owed to that submission. Console write tracking is page bookkeeping, and a failed or suspended query means *unknown*, never *clean*. The title owns reuse. | MEM-5, SY-7, MEM-7, SY-9, MEM-12. | Triage may call a span clean only with proof: every page's last write epoch, as asked **after the title's submit call for N**, is no later than the copy's taken stamp. N's refresh may run anywhere between N's submit call and the moment N's lists reach the queue. | Using an asking older than N's submit call as proof for N. Treating a refused asking as clean. An asking across two allocations is refused, which is the LOW_PRIVATE lesson (WORKBOARD 14:20), so it must count as unknown and be copied whole. |
| K7 | **Done.** Bottom of pipe means finished; the results are visible after the release. Our fences are published after landing. | SY-3, SY-5. | Nothing. A does not touch copy-back or landing. | |
| K8 | **Threads.** The title gets 7 cores (14 logical processors), and 12 of those run only title threads. Windows priorities apply. PC guidance prefers CPU sets. | TH-1, TH-2, TH-7. | On a 6-8 core PC every ms of our CPU comes out of the title's share, so each stage reports **process CPU per frame**, not only the submit thread's time. | Adding threads to hide work on weak CPUs. **Total CPU must fall.** |

**The short answer to question 1.** The console promises the title no host-side structure at all. Preparation may be batched, run on several threads, cached across frames or moved off the critical thread, as long as four things hold:
- **(a)** N's bytes are taken after N's submit call and are on the card before N's lists run;
- **(b)** proof of "unchanged" comes from tracking newer than that call, and unknown means copy;
- **(c)** the order of queue work and fences is unchanged;
- **(d)** descriptor contents are final before execution, and reuse rests on content, not on the handle.

## 2. Invariants that keep the title-visible behaviour identical

Each invariant has a test in section 6. Every stage must hold all of them.

- **I1. Same side-effect order.** For each submission, these happen in the same order relative to one another as in today's `run_deferred` walk (`host.rs:12996`):
  - title-memory writes of ours (`Copy`, `Run`, `Placed`);
  - fills and refreshes, as they stand relative to those writes and to the hand-off of each copy to shaders;
  - `GpuWrite` declarations;
  - texture refreshes;
  - host callbacks.

  Within one flush, the order between disjoint copies is already free today, because they run wide.
- **I2. Refresh window (MEM-5, SY-7).** N's refreshes run after N's write-watch asking, which comes after the title's submit call for N. They finish before N's lists are passed to `ExecuteCommandLists`.
- **I3. "Clean" only with proof (MEM-7).** `triage(span) == Clean` implies that today's `Shadow::nothing_new(span)` (`shadow.rs:5836`) is true. Triage `Ask` or `Copy` goes to the exact path unchanged.
- **I4. Barrier rule.** Before a title-writing step, every pending fill, refresh or texture that reads its bytes is done first. After the step, our write is in the journal (`watch::wrote`), so later triage sees it. This is the existing `WRITTEN_AT` rule (`Batch::title_written_at`, host.rs:13924), the same as #3929's "flush what overlaps before the copy".
- **I5. Hand-off.** A copy's pending refresh is done before the step that gives that copy to shaders (`Batch::flush_one`, host.rs:13821).
- **I6. Keep-alive.** Every copy, staging buffer and host object that a recording names lives until that recording is reset. The change is one `Arc` per distinct copy per recording instead of one per step.
- **I7. Queue order and fences.** These are unchanged (K4).
- **I8. Descriptor authority.** The submission-time heap sync stays the last writer of mirrored slots before execution (K1, K5).
- **I9. No new asynchronous reader of `Shadow::data`.** The #2433 race exists in our tree: `placed_copy` at `host.rs:11094` (MAX-TITLEWINS v3 note). A must not add a reader that could still be running at that line.
- **I10. Single owner.** Lanes and summaries are written only by the thread that holds the recording, and are read only after `done`. They are reset only by the list's reset, after its flight has landed.
- **I11. Submission order, not record order.** Every merge goes over `runs` in the order the submission gives. This is #3931's bug class: a refresh owner taken by record order.
- **I12. Total CPU falls (TH-1).** A stage that cuts critical-path time but raises process CPU per frame fails on 6-8 cores. Such a stage stays off.

## 3. The new data structures

### 3.1 Dense copy slots and the page-stamp floor (stage 1)

```rust
/// A host copy's dense number: an index into COPY_TABLE plus a generation,
/// so that a reused slot is never taken for the copy that had it before.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Slot { index: u32, gen: u32 }

/// Chunks of 4096 slots that never move, so readers index them without a
/// lock. The free list and growth are under one mutex, taken only when a
/// copy is made or dropped (about 86 a second).
struct CopyTable {
    chunks: [AtomicPtr<SlotChunk>; 256],   // up to 1M slots
    free: Mutex<Vec<u32>>,
    high: AtomicU32,                       // high-water mark: size of the stamp arrays
}
struct SlotChunk {
    gen:   [AtomicU32; 4096],
    floor: [AtomicU64; 4096],  // <= every page's taken stamp of the copy; 0 = unknown
}
```

- **The Shadow side.** `Shadow` gets a `slot: Slot` (assigned in `Shadow::new`, shadow.rs:4622; freed in `Drop`). `CopiedState` (shadow.rs:27) gets `group_min: Box<[AtomicU64]>`, one entry per 64 journal pages (4 MiB).
  - The rule: `group_min[g]` ≤ the stamp of every page in group g, at all times.
  - Whoever changes `pages[i]` updates the group under the `copied` lock that it already holds. Lowering a stamp: `min`. Raising one: recompute the group, which is 64 loads.
  - `floor` is the minimum of the copy's `group_min` values. It is kept by the same writer.
- **Readers.** Triage reads `floor`, or the groups a span touches, and never takes `copied`.
- **What it removes.**
  - The `Arc::as_ptr as usize` hashing in every `ByCopy` map (`host.rs:13168`). It is replaced by array indexing on `slot.index`.
  - The `copied` lock plus page scan in `nothing_new_snap` for spans that turn out clean.

### 3.2 ListSummary, built while recording (stage 1)

Today every per-submission question walks `Deferred.copies` again. The answers can instead be added up step by step by the one thread that records the list. Stage 1 adds the summary next to the existing `Vec<Step>` push, under the `deferred()` lock that the push already holds, so it adds no new lock. Stage 2 makes that lock unnecessary.

```rust
struct ListSummary {
    copies: Vec<CopySum>,                 // one per distinct copy, in order of first sight
    local: SmallMap<Slot, u32>,           // slot -> index in `copies`; per-thread stamp array in stage 2
    refresh_ranges: Vec<(u32, u32)>,      // CSR pool: per-copy refreshed ranges, sorted and joined
    write_ranges: Vec<(u32, u32)>,        // CSR pool: per-copy declared shader-write ranges, sorted and joined
    title_reads: Vec<(usize, usize)>,     // joined: fill sources, Copy sources, Host reads, Placed sources
    title_writes: Vec<(usize, usize)>,    // joined: Copy and Placed destinations
    first_title_write: u32,               // ordinal of the first Copy/Run/Placed step, or u32::MAX
    flags: u32,                           // HAS_COPY_OR_RUN | HAS_PLACED | HAS_HOST | HAS_PLANE | HAS_TEXTURE
    textures: Vec<Arc<Staging>>,          // distinct (stage 2: the only Arc per texture)
}
struct CopySum {
    shadow: Arc<Shadow>,                  // the recording's one Arc of this copy (I6)
    slot: Slot,
    all: (u32, u32),                      // union of every refresh (offsets in the copy)
    pre_write: (u32, u32),                // union of refreshes before this list's first GpuWrite of the copy
    wrote: bool,                          // the list gives the copy to shaders
    refreshes: Range<u32>, writes: Range<u32>,   // into the CSR pools
}
```

The aside's late refreshes (`refreshes_coming`, host.rs:11785) are folded in at close, at their recorded position. They are refreshes that come before any write recorded after that position, which `pre_write` handles because the position is known.

**Which walks it replaces**, when `prep_flat` = 1. "Walk" means a pass over every step of every list in the submission.

| Walk today | file:line | Answered from |
|---|---|---|
| `asked_spans` (what the submission's asking covers) | host.rs:4817 | `all` for each row whose copy is `asked_ahead()` (one check per distinct copy) |
| `stale_under_flights` span building | host.rs:4837 | `all` for each row with `writes_pending()`. The merge itself (`merge_under_writes`) is unchanged. |
| `refreshes_for_submit` / `effective_refreshes_with` / `refreshes_of` | host.rs:5753, :5730, :5708 | rows `all`, or `pre_write` with parts (below) |
| `collect_front_spans` → `front_spans` (the 35k-entry `touches` Vec) | host.rs:13720, :13517 | merge rule below |
| `declared_writes` (and `card_gather`'s clone and sort for each copy) | host.rs:8029, :8681 | `writes` CSR, already sorted and joined |
| `prepared_ranges` (throttle probe) | host.rs:4349 | `title_reads ∪ refresh rows` |
| `blocked_by` / `late_blocked` | host.rs:4736, :4552 | `title_reads`, `title_writes` and `writes` against the FlightWriteIndex |
| `joinable`, `copied_read`, "has Placed" scans | host.rs:6184, card_steps.rs:446, :1032 | `flags`, `title_reads` |

**The front-span merge, exactly as `front_spans` does it.** Go over the lists in `runs` order, with `part` advanced at each index in `parts`. For each `CopySum` c:
- skip it if `given[c] == part`;
- otherwise add `c.pre_write` to `front[c]`;
- then, if `c.wrote`, set `given[c] = part`.

This reproduces `front_spans` step for step. Inside one list, refreshes after that list's own first write of c are left out. Across the lists of a part, refreshes of a copy that an earlier list of the part wrote are left out.

`refresh_front` is on in 9d, because `JOIN_PARTS=8` turns it on. With `refresh_front` off, `prep_flat` falls back to the old walks: the non-front `refresh_ahead` path stays as it is.

### 3.3 SubmitFrame, one arena per submission (stage 1)

```rust
struct SubmitFrame {                      // kept on the submit thread, reused (clear keeps capacity)
    no: u32,                              // submission number; a stamp, never cleared
    stamp: Vec<u32>, row_of: Vec<u32>,    // indexed by slot.index; a row is valid iff stamp == no
    // one row per distinct copy of the submission (struct of arrays):
    shadow: Vec<*const Shadow>,           // borrowed: the lists' summaries hold the Arcs (I6)
    slot: Vec<Slot>,
    all: Vec<(usize, usize)>,             // title addresses
    front: Vec<(usize, usize)>,           // (MAX, 0) = none
    given: Vec<u32>,
    writes: Vec<Range<u32>>, write_ranges: Vec<(usize, usize)>,
    triage: Vec<Triage>,
    reads: Vec<(usize, usize)>,           // joined title reads of all lists
}
```

- **How it is built.** It is built by one merge over the K summaries, in `runs` order (I11). A list named twice is merged twice, as the walks do. The cost is O(distinct copies × lists that name them). Today's cost is O(steps × walks).
- **What it replaces.**
  - The per-submission maps: `Batch.index` and `ahead` (host.rs:13451), the `ByCopy` maps of `asked_spans`, `stale_under_flights` and `front_spans`, `places` and `seen` in `declared_writes`, and the `touches` Vec.
  - In stage 2, also `Batch.refreshes` and `gpu_writes_seen` (the Batch keys rows by slot).
- **Size.** The stamp arrays are sized to the slot high-water mark: about 10k slots → 80 KB.

### 3.4 FlightWriteIndex: what the flights in the air write, as one immutable snapshot (stage 1)

```rust
struct FlightWriteIndex {
    version: u64,                          // Line.version it was built from
    written: Vec<(usize, usize)>,          // = Line.written (sorted, joined)
    seg: Vec<(usize, usize)>,              // disjoint segments of every writer's ranges, sorted
    seg_writers: Vec<Range<u32>>,          // CSR into `writers`: who writes each segment
    writers: Vec<u64>,                     // copy ids (Shadow::id), 0 = texels copied back
    own: Vec<(u64, Range<u32>)>,           // sorted by copy id: its own ranges (for "less own")
}
// Line (host.rs:4402) gets `version: u64`, bumped when `written` / `by_copy` change.
// FLIGHT_INDEX: a Mutex<Arc<FlightWriteIndex>>. Readers clone the Arc (one
// lock take, no copy). The first reader to see a newer Line.version rebuilds,
// from one clone of `written`/`by_copy`, outside the line lock.
```

- **The queries, with no allocation.**
  - `touches(from, to)`: O(log n).
  - `under_others(copy, from, to) -> (bytes, writers)`: O(log n + k).
  - `card_refs` and `line_writes` from the same segments.
- **What it replaces.**
  - `line().written.clone()` per submission (`air`, host.rs:10999).
  - `line.by_copy.clone()` plus `written.clone()` in `count_under_others` (host.rs:6033) and `plan_from_writers` (host.rs:10506). Those are 2-4 clones per submission, each under the line lock that the relay also takes.
  - The O(|by_copy|) loop with a Vec allocation in `under_others` (host.rs:4922), which runs once per refresh that touches `written`.
- **Cost.** The rebuild is about 50-150 µs when the line moved. It happens at most once per submission.

### 3.5 Triage: one pass on the submit thread before any fan-out (stage 1)

```rust
enum Triage { Clean, Exact }   // Exact = today's path, unchanged

fn triage(row) -> Triage {
    let s = row.shadow;
    if s.in_place() { return Clean }                                // update() returns 0
    if !matches!(s.watched(), KERNEL | GUARDED) || s.ahead_flag() { return Exact }
    if s.has_pending() { return Exact }                             // refreshed around shader ranges
    let min = group_min_over(s, row.from, row.to);                  // lock-free, <= every page's stamp
    if min == 0 { return Exact }
    if journal.nothing_new_min(row.from, row.to, min) { Clean } else { Exact }
}
```

- **Lock-free reads.** The flags are atomics `Shadow` already has (`watched`, `has_pending`, `ahead`). They are read through the row's pointer with no lock, exactly as `nothing_new_snap` (shadow.rs:5873) reads them before taking any lock.
- **Under one journal read.** `nothing_new_min` (watch.rs:1229, with its own agreement test at :10173) already accepts a lower bound: "false means ask the exact one". In stage 1 the whole pass runs under **one** `watch::journal_read()` taken by the submit thread. Holding it delays journal writers (the ask-early thread, notes by the relay) by at most the length of the pass, about 0.3-0.7 ms. When MAX-EPOCHS-1 (#3756, a lock-free radix of page epochs) lands, the same check reads that table with a per-leaf maximum, and takes no lock at all.
- **Why it is sound (I3).** If min ≤ each page's stamp and every page write is ≤ min, then every write is ≤ its page's stamp, which is exactly `taken_holds` (watch.rs:1206). The coverage test is the same one: published guard bits, or owned pages, or the submission's asking covers the range.
- **Where it is used.** In `Batch::refresh_front` (host.rs:13954) and `flush_all` (:14180), in place of `retain_changed` / `nothing_new_chunk` when `prep_flat` = 1. Only `Exact` rows go to the threads.
- **What it removes.** For about 8.5k of about 9.8k spans a frame [D]:
  - the hand-off to a wide thread;
  - `nothing_new_snap`'s pending and `copied` locks and its page scan;
  - one journal read per 32 spans.

  It also removes the barrier altogether for flushes left with fewer than 2 rows.
- **The asking (P1) can shrink too.** Asks can use each copy's **exact** joined refresh ranges (the CSR) instead of its min..max span. This is stage 1b, enabled only after a counter (asked bytes, span against exact) shows the saving. GetWriteWatch cost grows with the range asked. #3905 saw 99.4% of 8.8 GB asked come back unchanged. Every exact ask is still cut at allocation boundaries (K6).

### 3.6 Step lanes and the list context (stage 2)

```rust
struct Lanes {                              // replaces Deferred.copies: Vec<Step> (host.rs:3470)
    refresh: Vec<Refresh>,                  // { local: u32, from: u32, len: u32 }, 12 bytes; no Arc
    write:   Vec<Write>,                    // { local: u32, from: u32, len: u32 }
    fill:    Vec<Fill>,                     // { dst: usize, src: usize, len: u32, to: u32 }  FillTo in a side Vec
    texture: Vec<u32>,                      // index into summary.textures
    ordered: Vec<Ordered>,                  // Copy / Run / Host / Placed / Plane: rare (Copy 7 a frame [M])
    marks:   Vec<Mark>,                     // before each ordered step: lane lengths {refresh, write, fill, texture}
    spliced: Vec<(u32, Vec<Refresh>)>,      // the aside's refreshes at their mark
}
```

- **Order.** Total order can be rebuilt from `marks`, and every lane keeps its own order, so I1 holds by construction. `card_steps` names steps by (list, ordinal) (card_steps.rs:923, :1259). The ordinal of the k-th fill is its lane index plus the ordered steps before it, read from `marks`.
- **Deduplication without hashing.** A per-thread array `seen[slot.index] = (recording_no, local, last_from, last_to)` drops exact repeats, as the `refreshed` and `gpu_written` HashSets (host.rs:3488, :3492) do today. Everything else is appended, which is also what happens today.
- **`run_deferred` (host.rs:12996) works segment by segment** between marks:
  - it adds the fills in bulk to `batch.fills` (`extend_from_slice`);
  - it adds the refresh rows to the Batch by slot (SubmitFrame stamp, no `ByCopy`);
  - it handles the writes (`flush_one` by row);
  - it handles the textures;
  - then it runs the ordered step.
- **List context instead of per-call mutexes (thin path only).**
  - `with_state` (list.rs:152) and `deferred()` take a mutex on every call and every view.
  - Under the thin path the recording has one owner (K2), so `State` and `Lanes` sit behind an owner-checked cell: a debug assert on the translating thread's id, and release-mode reliance on the `scheduled` hand-off. The submit thread reads them after `done` (Acquire).
  - The non-thin path keeps the Mutex.
- **Lookups.**
  - The per-thread `FOUND` cache (shadow.rs:8048, :8067) does a `Weak::upgrade` (CAS on the hot copy's strong count, shared by 8 threads) plus SeqCst fences on every lookup.
  - Under lanes it keeps `(addr, len, changed) → Slot`. An Arc is taken only on first sight of the copy in the recording, through the existing `found`/`lookup`. Later sights touch no refcount.
- **Allocations.**
  - `selected: Vec<u32>` per indexed table group (draw.rs:4957) becomes a per-thread scratch Vec that is cleared, not allocated.
  - The `Step` enum, 40-48 bytes with an `Arc`, becomes a 12-byte row.
  - The late-wait reset (host.rs:6399) drops one Arc per distinct copy instead of one per step.

### 3.7 Fan-out engine and flat run buffers (stage 3)

```rust
struct Wide2 {                         // for refresh, fill and texture fan-outs (replaces wide()'s Box/Arc/Condvar)
    gen: AtomicU32,                    // a new plan published: gen + 1, WakeByAddressAll
    plan: AtomicPtr<Plan>,
    cursor: AtomicU32,                 // next item (claims are byte-balanced, not count-balanced)
    left: AtomicU32,                   // items not finished; join = help, spin, WaitOnAddress
}
struct Plan { items: Vec<Item> }       // reused; Item { row: u32, from: usize, to: usize, est: u32 }
```

- **Items.**
  - Items are ordered big-first by estimated bytes (dirty pages × 64 KiB, from triage).
  - Spans over 512 KiB with no pending shader ranges and kernel watching are split into page-aligned pieces. This is behind its own sub-switch, because it lets two threads take pages of one copy; each piece's `copy_stale` holds the copy's `copied` lock only for its own pages.
  - A plan with < 8 items or < 256 KiB of estimated copying runs on the submit thread alone. #3905 measured a fan-out of 4.7 ms of work as 6.6 ms on the critical path.
- **Per-thread accumulation, merged once at the join:**
  - the `PREPARING` counters (atomic adds from every thread today);
  - card dirty runs, pushed today under `card.dirty`'s mutex (shadow.rs ~5608);
  - the `CHANGED` list;
  - the bytes copied and the timings.
- **The under-flight merge (P2, `merge_under_writes`, shadow.rs:5474).**
  - Workers write runs into a flat per-worker buffer `(page, off, len)` with no `Vec` per page. One `push_dirty_runs` follows the join.
  - The 64 KiB page compare becomes an AVX2 XOR-movemask scan (the 9d texback uses an XOR chunk walk already; commit b8da74eeb).
  - Runs are **never** joined across gaps. Gap bytes may be under a flight's shader writes, and sending the title's bytes there would overwrite them.
- **Card copies (P10, `card_before`, host.rs:8552).** The declared ranges come from the SubmitFrame CSR, already joined, so the clone and sort per copy per submission (host.rs:8681-8690) goes away. Dispatch recording stays batched (`CARD_PASS_BATCH`).

### 3.8 Draw records: translation in passes per chunk (stage 4)

```rust
struct DrawBatch {                          // per translating thread, reused; one 1024-word chunk at a time
    // decode pass: one row per draw or dispatch in the chunk, in call order
    kind: Vec<u8>, pipeline: Vec<u32>,
    vb: Vec<Range<u32>>, ib: Vec<u32>,      // into `ranges`
    tables: Vec<Range<u32>>,                // into `table_keys`
    roots: Vec<Range<u32>>,                 // into `root_words`
    ranges: Vec<(u64, u32)>, range_local: Vec<u32>,
    table_keys: Vec<(u64, u32, u64)>,       // (table, n, record hash): the table_same key
    table_first: Vec<u32>,
    copy_dst: Vec<D3D12_CPU_DESCRIPTOR_HANDLE>, copy_src: Vec<D3D12_CPU_DESCRIPTOR_HANDLE>, copy_n: Vec<u32>,
    barriers: Vec<(u32, Transition)>,       // ensure_state / readable transitions, by draw
    root_words: Vec<u32>,
}
```

Each chunk goes through four passes:
1. **Decode.**
2. **Resolve buffers.** Sort and deduplicate the ranges, then do one sweep against the copy map under a single read, or through the per-thread Slot cache.
3. **Resolve tables.** Hash the records, apply `table_same` (`fresh_tables`), allocate dynamic slots (the slab exists, draw.rs:906), collect the transitions, and gather every descriptor copy of the chunk into **one** `CopyDescriptors` call, which K1 allows.
4. **Emit.** Make the host list calls in exactly today's order (transitions, sets, the draw), with the existing filters that skip redundant state.

- **Batch boundaries.** Title barriers, externals (DLSS), heap changes and closes end a batch.
- **The order invariant.** The host-list call sequence is identical, which a golden test checks. Only device-level descriptor copies and submission-time steps move, and K1 and K5 allow both.

## 4. Hot spots: what each change removes, with estimates

Method [E]:
- **This PC.** The removed share of each stage's measured cost.
- **6-core** (6C/12T, one 32 MB L3, single-core speed about 0.8× this CPU's, our threads on the title's cores, wide pool 3, from MAP section 5):
  - serial parts ×1.25;
  - wide parts recomputed for 3 workers;
  - when CPU-bound, frame gain ≈ CPU saved / 8.

| # | Hot spot (MAP section 6) | Critical path now | Change (stage) | What it removes | Critical path after, this PC | CPU saved per frame | 6-core frame |
|---|---|---|---|---|---|---|---|
| 1 | Copies fan-out (P4/P6) | 11.5 [M] wall; ~30 ms CPU over 9 threads [D]; 44 barriers | Triage (S1); Wide2, splits, per-thread merges (S3) | Locks and page scans for ~8.5k known-nothing spans; most barriers (empty or serial flushes); Box/Arc/notify per fan-out; longest-piece stalls | 8.5-9.5 (S1) → 7-8 (S3) | 10-15 (S1) + 3-6 (S3) | -4 to -7 (S1), -2 to -4 more (S3). The wide pool of 3 suffers most from known-nothing work and imbalance. |
| 2 | List translation (L1-L16) | gate 0-3; **156 ms CPU** [M] | Lanes and list context (S2); draw records (S4) | Per-call `State` mutex, per-view `deferred` mutex, Arc clone and HashSet insert per step, Weak upgrade per lookup, `selected` Vec per group (S2); per-draw BTreeMap probes, per-table descriptor copies, scattered resolution (S4) | gate 0-1 | 15-25 (S2), 35-50 (S4) | -2 to -3 (S2), -4 to -6 (S4): less contention with the title's recorders, fewer gate stalls |
| 3 | Step walks and bookkeeping (P5 non-copy, P9 walk) | 4-4.5 [D] | Summaries and SubmitFrame (S1); lanes in `run_deferred` (S2) | 6-8 walks and their maps; Batch maps rebuilt 17×/frame; per-step pointer chasing | 2.5-3 (S1), 1.5-2 (S2) | 2-3 | -2 to -3 |
| 4 | Card copies (P10) | 3.9 [D] | CSR declared ranges (S1); per-thread dirty runs (S3) | Clone and sort of declared ranges per copy per submission; dirty-run mutex pushes | 3.4-3.6 (S1), 3.0-3.3 (S3) | 0.5-1 | -0.5 to -1 |
| 5 | Submit-thread tail (X1-X4) | 3.5-4.5 | FlightWriteIndex (S1); `prepared_ranges` from summaries (S1) | Line clones in send_late paths; the probe's walk. Driver calls (`ExecuteCommandLists`, Present) stay; moving them is design B's | 3.2-4.2 | 0.3-0.5 | -0.3 to -0.6 |
| 6 | Planning before preparing (S0-S7) | ~3.5 [D] | FlightWriteIndex and SubmitFrame for `count_under_others` / `plan_from_writers` (S1) | 2-4 `by_copy`/`written` clones per submission; O(\|by_copy\|) `under_others` per refresh; the `effective_refreshes_with` walk | 2.0-2.5 | 1-1.5 | -1.2 to -2 (it grows with lists in the air) |
| 7 | Write-watch asking (P1) | 3.1 [D] (+3 on ask-early) | Spans from summaries (S1); exact-range asks (S1b, after a counter) | The walk (~0.2); kernel page walks over span gaps (S1b) | 2.9 (S1), 2.0-2.6 (S1b) | 0.2-1.5 (+ the same share on ask-early) | -0.3 to -1.5 |
| 8 | Title bytes under flights (P2) | 2.8 [D] | Spans from SubmitFrame (S1); flat runs and SIMD diff (S3) | The span walk; a Vec per page; per-page dirty pushes | 2.6 (S1), 2.0-2.3 (S3) | 0.5-1 | -0.5 to -1 |

**Stage totals on this PC, critical path [E]:**
- S1: -3 to -6 ms.
- S2: -1 to -1.5 ms.
- S3: -2 to -4 ms.
- S4: 0 to -1 ms.

The ceiling on this PC is the card's ~26 ms and the title's ~23 ms between presents (MAP section 2). From a 38 ms frame, S1+S3 together make about 30-33 ms plausible.

**Process CPU per frame [E]:**
- S1: -12 to -18 ms;
- S2: -15 to -25 ms;
- S3: -3 to -6 ms;
- S4: -35 to -50 ms.

Weak CPUs feel these through the CPU budget (MAP section 5: 270-290 ms of our CPU per 38 ms frame).

**Overlap with ports in flight.** S1's triage gain overlaps #3756 (the journal lock) and range_memo. S3's serial threshold overlaps #3905's small fan-out skip. The judge must measure each on top of the ports, not alone.

## 5. Staged plan

Every new behaviour sits behind a switch whose default 0 is byte-identical. Live switches go through the usual places: `perf.rs` (`Live`, `ON_OFF_ALT` plus `check`), `perf::ALL` and `modmenu.rs` SWITCHES, with the registry test counts updated.

### Stage 0: measure, half a day, no change in behaviour (it can ride with the prep-split build)
Use MAX-PREPSPLIT-1 when it lands. If it lacks them, add three counters to the frame line, lean build:
- walks per submission, and their ns;
- distinct copies per recording and per submission;
- asked bytes, span against exact.

Stage 1's `check` mode supplies the rest (triage classes, equality).

### Stage 1: `prep_flat`, flat summaries, submission arena, flight index and triage. About 4 agent-days
- **Switch.** `VICTORY_PREP_FLAT` = `0` (default, old path) | `1` | `check` | `alt`.
  - `check` builds everything and computes both answers, but **acts on the old ones**. It counts the following on a frame line: `prep_flat check: subs N; spans same/differ; front same/differ; declared same/differ; blocked same/differ; triage clean new/old, unsound U`.
  - U must be 0. An unsound case is one where triage says Clean and `nothing_new` says no.
- **New modules.**
  - `prep/slots.rs`: `CopyTable`, `Slot`, `group_min`/`floor` upkeep.
  - `prep/summary.rs`: the `ListSummary` builder.
  - `prep/frame.rs`: the SubmitFrame merge and the triage.
  - `host/flightindex.rs`: FlightWriteIndex and the Line `version`.
- **Hooks for the summary**, appended under the lock each push already holds:
  - `defer_copy` (host.rs:12428/12445);
  - `defer_fill`, `fill_scratch`, `defer_constants`, `defer_fill_buffer` (12452-12495);
  - `defer_refresh` (12500);
  - `defer_gpu_write` (12520);
  - `defer_host`, `defer_host_read`, `defer_texture` (12959-12971);
  - the `Run` and `Placed` pushes (`place.rs`);
  - the aside splice (11785).

  `Deferred::clear_keep_capacity` (3580) resets the summary.
- **Slot and group upkeep.**
  - `Shadow::new` and `Drop`.
  - Every write of `CopiedState.pages`: `copy_stale`, the merge in `merge_under_writes` (shadow.rs ~5650), invalidations, and landing notes.

  Missing one of these is the main risk. It is caught by test T4 and by the `check` counter U.
- **Consumers switched when the value is 1:**
  - host.rs:4817, 4837 (span building only), 5753/5730, 6033, 10506, 10999;
  - 13720 (front), 13954 and 14180 (triage in place of `retain_changed`);
  - 8029 and 8681, 4349, 4736/4552, 6184; card_steps.rs:446, :1032.

  `refresh_front` off, or `upcheck` on, → old path.
- **Tests.** T1-T7 (section 6).
- **Judge plan.** It follows CLAUDE.md: one run, stacked with other independent switches where possible.
  1. A self-run with `check`, 2 min on the route. The answer is in the `prep_flat check` line within about 60 s: U = 0 and differ = 0, or the run ends.
  2. A route ABAB of 0 against 1, live, n=4 per arm, cap 256, OWN_CPUS=auto, FG off. Answer lines: preparing; copies ms; non-copy; submit thread busy; card idle behind us; prep µs per draw; process CPU (copystat).
  3. The same ABAB in a 6-core emulation (affinity on 12 logical processors of die 0, OWN_CPUS off).
  4. The user's eye on arm 1 at the stretch/NPC spot for 1 minute. A stale-byte bug would look like flicker or stretch, so this phase answers "same picture".

### Stage 2: `step_lanes`, lanes and the list context. 4-5 agent-days
- **Switch.** `VICTORY_STEP_LANES`, live, **latched per recording at reset**: a flip takes effect from the next recording, and a submission mixes old and new lists freely, because SubmitFrame reads summaries, which both kinds have. Default 0.
- **Work.**
  - `Deferred.copies` gives way to `Lanes`, and every `defer_*` writes lanes.
  - `run_deferred` works by segment, and Batch rows are indexed by slot.
  - `card_steps` maps ordinals.
  - The owner-checked cell replaces the `State` and `Deferred` mutexes on the thin path.
  - The FOUND cache holds Slots.
  - `selected` becomes per-thread scratch.
- **Needs.** Stage 1 (summaries, slots).
- **Tests.** T8-T11.
- **Judge plan.** ABAB of µs per draw, list-thread CPU (the `thin calls / ms` frame line), the submit thread, process CPU, plus the 6-core emulation.

### Stage 3: `wide2`, the fan-out engine and flat runs. 3-4 agent-days
- **Switch.** `VICTORY_WIDE2` = 0 | 1 | alt. Splitting big spans is a separate sub-switch, `VICTORY_WIDE2_SPLIT`, default 0.
- **Work.**
  - The `Wide2` plan, cursor and WaitOnAddress, with a serial threshold.
  - Byte-balanced items.
  - Per-thread counters, dirty runs and CHANGED, merged at the join.
  - P2 flat runs with a SIMD diff.
  - `card_gather` from the CSR.
- **Needs.** Stage 1 (triage estimates).
- **Tests.** T12-T14.
- **Judge plan.** Fan-out shape counters (flushes, items, longest piece, join wait) and the copies wall, here and in the 6-core emulation.

### Stage 4: `draw_batch`, struct-of-arrays draw records. 7-10 agent-days, highest risk
- **Switch.** `VICTORY_DRAW_BATCH`, latched per recording. Default 0.
- **Start condition.** Start only after the prep-split shows that L3, L7, L9 and L10 together are at least 8 µs per draw, and after stage 2.
- **Work.** Decode, resolve and emit passes per chunk; one `CopyDescriptors` per chunk; a sorted resolution sweep.
- **Tests.** T15-T17, plus a golden check of the host call sequence on captured streams.

## 6. Tests (unit and WARP; 5080 tests ignored by default)

**Stage 1**
- **T1 Summary equality** (property test, 2,000 random step sequences: 1-40 lists, 1-8 parts, lists named twice, title writes, aside splices, GpuWrites before and after refreshes). Each of these, computed from summaries, equals the old walk's output after sorting: `asked_spans`, `front_spans`, `written_spans`, `declared_writes`, `refreshes_of` / `effective_refreshes_with`, `prepared_ranges`, `blocked_by`, `joinable`, `copied_read`.
- **T2 FlightWriteIndex against the linear code** (1,000 random lines; version bumps on push and land): `touches`, `under_others` (bytes and writers), `card_refs`, `line_writes`.
- **T3 Triage soundness** (5,000 random copies: page stamps, memo, journal epochs, coverage, guard bits, pending, ahead, all watch kinds, PORT_GUARD guarded copies).
  - Clean ⇒ old `nothing_new` is true: **0 violations required**.
  - Completeness is reported as the share of the old Clean cases that the new triage also catches.
- **T4 Floor upkeep** (random take, invalidate, merge and land sequences, 8 threads): `group_min[g]` ≤ min(pages of g) after every operation, checked under the `copied` lock.
- **T5 MEM-5 injection.** In the style of the existing tests that inject writes between a refresh's decision and its copy, with `prep_flat` = 1:
  - a write before N's submit call is always copied for N;
  - a write after N's asking is never claimed as part of N;
  - a refused asking (a range across two allocations) gives Exact.
- **T6 The stamp arena.** No row is reused across submissions, including when the u32 submission number wraps around.
- **T7 Registry.** Switch counts and the `check` frame line format.

**Stage 2**
- **T8 Lane replay equality.** Random sequences are recorded both ways. A fake Batch logs the effects (fills, flush points with their spans, writings, texture refreshes, runs, host callbacks), and the two logs must be identical (I1, I4, I5).
- **T9 No allocation per draw** on the thin path in steady state (counting allocator, 10k synthetic draws, 0 allocations after warm-up).
- **T10 Keep-alive.** A copy that the map lets go stays alive until the recording is reset (I6).
- **T11 Ordinal mapping** for `card_steps` and the aside splice.

**Stage 3**
- **T12 Wide2 stress.** 10^5 plans with random item counts and sizes, 1-8 workers: no lost wake, and the join returns only after every item is done.
- **T13 Byte identity.** Copies refreshed serially and with `wide2` (with and without split) are identical. The upload memory is poison-filled with 0xCD first (#3929's idea), so any byte not written shows up.
- **T14 Runs.** The SIMD and scalar diffs give identical runs on random 64 KiB pages, and no run is ever joined across a gap.

**Stage 4**
- **T15 Golden host calls.** For captured or synthetic streams, the same host list calls in the same order with the same arguments.
- **T16 Descriptor contents.** Descriptor slot contents are identical on WARP.
- **T17 `table_same`.** Reuse decisions are identical, including after heap-sync rewrites (I8).

## 7. How design A fits with other work

- **#3756 lock-free WRITTEN_EPOCHS (MAX-EPOCHS-1).** Triage uses `JournalRead` until it lands, then the lock-free table with a per-leaf maximum. It is not a dependency.
- **PORT_GUARD (MAX-PORTGUARD-1).** It changes how view memory's guards answer. Triage reads guard coverage through the same `published` and `owned` checks, so the two compose, and T3 covers guarded copies.
- **#3905 cheap fixes (MAX-CHEAPPREP-1).** Stage 3's serial threshold takes over their small fan-out skip. The `available_parallelism` cache they add is elsewhere: `wide_threads` already caches its own (shadow.rs:2241). No conflict.
- **range_memo.** Triage ignores the memo, which only makes it more conservative. The memo still helps on the exact path.
- **Zero-copy.** Triage's output, the rows that really copy and their dirty pages, is exactly the dirty set that a later pull in place needs. So A feeds stage 2 of zero-copy, but does not wait for it. Land in place changes copy-back, not preparation. P2 stays needed until it lands. There is no dependency either way.
- **Design B (off the critical path, reuse).**
  - Summaries are immutable once `done`, and the FlightWriteIndex is an Arc snapshot. So the SubmitFrame merge and the triage could run on another thread ahead of the submit thread. That is B's decision.
  - A also leaves `ExecuteCommandLists`, Present and the per-second log lines to B.
- **Open races.** The #2433 race (`placed_copy`, host.rs:11094) and the #3931 class (owner by record order) are not changed: I9 and I11 keep A out of both.
- **Free win outside A.** The throttle probe's `prepared_ranges` (measurement only) is still on in 9d. It should be turned off in the next batch whatever happens to A.

## 8. What the prep-split must show, and what would kill a stage

- **Stage 1's walk part.** If P5 non-copy, the S7 walks and the P1, P2 and P9 walks together come to < 1.5 ms, the walk part of stage 1 is not worth it. Keep the triage and FlightWriteIndex only.
- **Triage.** If known-nothing spans cost < 0.3 µs each on the wide threads, and the flushes are already serial, the triage gain is small: do stage 3 first.
- **Stage 4.** If L3 + L7 + L9 + L10 < 8 µs per draw, or if the 6-core emulation shows translation is not starving the title, stage 4 stays parked.
- **Any stage.** Any stage that raises process CPU per frame in the 6-core emulation stays off (I12).
