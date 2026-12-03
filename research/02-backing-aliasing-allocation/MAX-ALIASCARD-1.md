# MAX-ALIASCARD-1: one home for GPU-written bytes (design B, `VICTORY_ALIAS_ON_CARD`) (2026-11-30)

Read only: tree `W\build-max-batch7ports` (exp/max-batch7ports **40e1e6bc3**). All file:line below are in that tree,
`crates\victory-gpu\src\`. No edits, no cargo, no game, no git. Launcher read for the live settings:
`freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\Play-max-batch7-flight-nopicked.cmd`.
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`, docs root
`[kit-docs-root]/` (`KIT\` below).
The kit is paraphrased in my own words. Nothing is copied. Builds on MAX-STRETCH-1 (s1, s2 #1, s3B), MAX-DRAIN-1 s1,
MAX-FENCE-1 and MAX-GDKX-TRACKING-1.

Terms. **Writer-shared range**: title bytes `[a,e)` that shaders are declared to write through one host copy **W** (the
*writer*), and that another host copy **R** (the *reader*: a 4 MiB window or another buffer's copy) also holds. This is the
"aliased" of the switch name. It is not `inplace::has_alias` (one physical page shown at two title addresses). That is
called a *page alias* below.

---

## 1. Kit contract (question 1 first)

**Q1. The console keeps one copy of GPU-written bytes, and the title guards reuse with its own fences and frame depth. Which
of our refreshes and landings have no console counterpart, and so can put bytes under a GPU reader where the console never
would?**

What the kit gives (own words):
1. **One memory, one address space.** The CPU and the GPU share one virtual address space for graphics memory
   (`[kit-ref:2ab7229e]` l.21). The memory is unified, so there is no second copy
   (`[kit-ref:0238014e]` l.31).
2. **Only the title or a shader stores there, and the title arbitrates.** When the CPU and the GPU share data, the title must
   keep their caches from undoing each other's writes. A CPU write must be made visible before the GPU reads it
   (`[kit-ref:0238014e]` l.294, l.330). The title gives exclusive write access with its own sync primitives, and the
   unit of harm is a 64-byte cache line (`[kit-ref:2ab7229e]` l.87-94).
3. **Reuse waits on the title's fences.** The GPU must be done with a resource before the title destroys or reuses it
   (`[kit-ref:f1533fe9]` l.43). Only the no-overwrite map skips the sync check
   (`[kit-ref:0238014e]` l.382-389). Frame depth is the title's other guard (`[kit-ref:d9db9f60]`,
   mined in MAX-STRETCH-1 s1.2).
4. **GPU-to-GPU order comes only from barriers, fences and flush packets.** A later reader sees a writer's bytes once a pipeline
   barrier and the needed cache flush are between them (`[kit-ref:798aa357]`
   l.111-165, l.198; `[kit-ref:3f277511]`).
5. **Kit silent:** host shadow copies, copy-back, refresh granularity, PC heap types.

**What follows.** On the console a byte changes only when (a) the title's CPU stores it, at the moment the title chose, or (b) a
shader stores it, in queue order. Nothing else writes it: no runtime refresh, no copy-back, no rounding of a store out to a page.
So **every write of ours into memory the card reads, whose bytes were not stored at that moment by the title or by a shader in
queue order, has no console counterpart.** Such a write is harmless only when it puts down the very bytes the one memory would
hold at the queue position of every GPU reader that can see it.

**Our writes, classified** (inventory with lines in s2):

| class | what | console counterpart | can it put bytes under a GPU reader the console never would? |
|---|---|---|---|
| A | refresh of bytes the **title** stored (journal-named, exact) | the title's own store, made later by us | Not when the title waits on our fences (they signal after landing). It can when the title relies on frame depth (our origin is a clock, MAX-DRAIN-1 s1.6). That contract gap is outside this design |
| B | **widened** refresh: whole 64 KiB pages, front-span boxes, whole ranges of unwatched memory, whole mark resends | none for the extra bytes | **Yes.** It is in place on the CPU timeline for single-sided copies. It is benign only while title memory equals the GPU truth at the queue position of every reader in the air |
| C | **landing echo**: our landing stores W's bytes into title memory, the journal names the page, and R takes the page again | none (on the console R *is* W's memory) | **Yes**, through B. It carries title memory into R in place while R's readers are in the air |
| D | the title's **GPU copy commands done by us on the CPU** at preparation (`Step::Copy`), then their destinations refreshed | a queue-ordered GPU copy | **Yes** for single-sided destinations: it runs *earlier* than its queue place. Two-sided ones are ordered by SEND_OWN |
| E | title bytes merged **under declared shader writes** of a single-sided copy (late_exact) | only if the title stored those bytes | Yes, the store is live into the mapping the flight writes. The bytes are the title's, so this is a lower risk |
| F | **landings** into title memory (relay merge, card merge, lazy) | the shader's store, made late by us | Not into card-read memory directly. They can put an older GPU byte over a newer title store ("both wrote"), and title memory then feeds B and C |
| G | refreshes over **undeclared** GPU writes (views picked from the heap, `picked.rs:1-16`) | none | **Yes, always.** Title memory never gets those bytes, and a refresh puts the older ones back |
| H | a writer and a reader on **page aliases** (two title addresses, one page) | none | Yes, and it is never detected (s2.3) |
| I | from-writers **card copies** W->R (`send_from_writers`) | none, but they are queue-ordered and carry the GPU's bytes | **No.** This is the one kind that moves toward the contract |

**Answer:** classes **B, C, D, E and G** put bytes under GPU readers that the console never would. All of them are CPU stores
into a single-sided host copy that the card is reading, of bytes that came from title memory instead of from the last writer in
queue order. F feeds them. A is the separate frame-depth gap. Design B removes B, C, D and E for writer-shared ranges by giving
those bytes one home (W) and moving them only by queue-ordered card copies, as the console's single memory would. G and H stay
out of reach until their writers are known (s3.9).

---

## 2. Inventory (build-max-batch7ports 40e1e6bc3)

### 2.1 CPU stores that can land in a writer-shared range of a copy the card reads
Single-sided means the copy's mapping in PC memory *is* the buffer the card reads (window #35 and writers #71/#335/#3221 in the
30 Nov log are all single-sided, MAX-STRETCH-1 s2). For two-sided copies the CPU store goes to the CPU side and up by a
queue-ordered send (`host\send.rs:1-20`).

| # | site | what it stores, from where | single-sided effect | class |
|---|---|---|---|---|
| 1 | `shadow.rs:5590-5609` `copy_now` (`copy_mapped` at 5603) | title memory -> mapping, any range given | in place, CPU timeline | B/C |
| 2 | `shadow.rs:5575-5587` `copy`, `5514-5522` `take`, `5525-5571` `take_now` (single-sided falls to `copy` at 5534) | as 1 | as 1 | B/C |
| 3 | `shadow.rs:5319-5380` `copy_stale` (whole 64 KiB pages written since taken: 5333-5369; `by_parts` 5370; `take_all` 5385-5414) | title memory, **whole pages** | in place; the page holds ~9 entities' palettes (0x98be5c460-0x98be76000) | **B/C** |
| 4 | `shadow.rs:5231-5257` `update_free` (whole range when not watched, 5253) | title memory, whole range | in place | B |
| 5 | `shadow.rs:5120-5154` `update_around` (gaps around `busy`: pending + `held_in` + kept) | drives 1-4 | gaps written in place | B |
| 6 | `shadow.rs:4702-4733` `resend_ahead` (released marks copied whole, 4732) | title memory | in place, the moment a mark is released | B/C |
| 7 | `host.rs:13030-13129` `Batch::refresh_front` (`Self::update` at 13111; spans from `front_spans` 12609-12649, bounding boxes per copy; on via `refresh_front()` 12598-12601 since `JOIN_PARTS=8`) | drives 5 over **bounding spans** | gap bytes between raw refreshes copied | B |
| 8 | `draw.rs:2710-2759` heap pass (once per `frame::current()`, 2739-2742; `shadow.refresh` 2757-2758) | refreshes every heap-viewed copy at the frame's first bindless list | the frame-boundary in-place refresh (MAX-STRETCH-1 check, #4) | B/C trigger |
| 9 | `host.rs:12103-12123` `Step::Copy` (`copy_mapped` into title memory 12115; `send_copied` 12121, carded copies only, `shadow.rs:1008-1024`) | the title's buffer copy done by the CPU at preparation; the destination's refresh follows | title memory changed *ahead* of its queue place; single-sided destinations take it in place | **D** |
| 10 | `shadow.rs:4797-5013` `merge_under_writes`, page store `5066-5075` | title bytes that changed against the snapshot, under declared writes | live store into the mapping a flight writes | E |
| 11 | `shadow.rs:5435-5499` `take_landed` (CPU side, card copies only, 5490) | title memory | CPU side, then queue-ordered | - |
| 12 | `shadow.rs:5674-5690` `placed_copy` | reference only (`Step::Placed` is done on the card, `host.rs:12145-12164`) | none | - |

### 2.2 Landings (title memory, then into copies through 2.1)
| # | site | note |
|---|---|---|
| 13 | `host.rs:8926-9027` `relay_land`: `relay_hand_back` 6370-6384, `RelayBack::merge` 6404-6448, `copy_back_done` per flight 8974-8978, title told (`Late::Signal`) **after** the merges 9014-9016 | our fences signal after the landing |
| 14 | `shadow.rs:4328-4376` `relay_merge` (reads the live mapping 4342-4345, `merge_piece` 1361-1371, `put_changed` 2986-3030 with `watch::landing` 2987) | merge_piece keeps a title byte only where the card did not change it. A byte that both changed takes the card's (F, "both wrote") |
| 15 | `shadow.rs:5954` `card_merge_relay`, `6176` `land_back`, `lazy.rs:1-80` (pages ahead, land on touch) | card copies / lazy: title memory late, never card-read memory |
| 16 | `watch.rs:2871` `landing` notes landed pages, and the write journal still names them | the landing echo (C): the next refresh of any other copy of those pages takes them again |

### 2.3 How writer-shared ranges are detected today
- **Only while the writer is in the air or being landed.** `Line::by_copy` (`host.rs:4124-4126`, `CopyWrites` 4580-4605): each
  flight's declared writes per copy. `under_others` (`host.rs:4617-4657`) and `refreshes_under_others` (4685-4723) find a
  refresh's bytes under another copy's writes. `card_refs` (4851-4891) cuts them into pieces or refuses (`NotOnCard`, 4780-4843:
  TwoCopies, OwnWrites, Outside, RefreshedWritten, SameBuffer, TitleWrote, Picked, ...). `plan_from_writers` (9691-9772) joins the
  pieces per pair. `send_from_writers` (9828-9888) copies them on the card and leaves **marks** (`card_ahead`, `shadow.rs:4615-4630`;
  `mark_over` 3544-3565).
- **The marks hold** (`held_in_with` `shadow.rs:4651-4696`, `from_writers_held` `host.rs:5092-5117`, `held_by` 4983-4991,
  `older_writes` 4998-5000): (0) until the copy's own submission is done, or (1) while an older writer is in the line or below
  `LANDING_FLOOR`. Mode 2 adds `PLANNED_AHEAD` (5039-5087) and same-frame fences (`extend_ahead_for_frame`, `shadow.rs:3502-3521`).
  The raw refreshes for mode 1 come from `refreshes_for_submit` / `refreshes_of` (`host.rs:5448-5458`, 5400-5412).
- **Once the writer has landed, nothing remembers the pair.** The next refresh of R treats its bytes as plain title memory.
- **Never detected:** undeclared writes (G; `picked` stage 0, `picked.rs:58-65`), page aliases (H; `inplace.rs:478` `has_alias`,
  520 `pages_of`, consulted only by `title_written_at`/`title_wrote`, `host.rs:12976-13026`), and readers inside the same
  submission after the writer's list (R is refreshed at the submission's start).
- Related but not shared-range logic: `pending`/`Flights` (`shadow.rs:1298-1346`) keep a copy's *own* declared ranges closed.
  `tile_lists::owned_in` (`shadow.rs:5096-5105`) covers GPU-made tile lists. `lazy` holds pages ahead only for copies that no
  other copy shares (`lazy.rs:27-33`).

### 2.4 Why the pull model leaks
Today the writer's bytes are **pulled** into R when R is refreshed while W is in the air. Three gaps follow:
- (a) Readers that do not refresh after a writer (heap-indexed draws after the once-per-frame heap pass, MAX-STRETCH-1 hole iii)
  never get the pull.
- (b) Once W has landed, every CPU refresh of R (heap pass, front spans, page echoes) is an in-place store from title memory
  under whatever is still in the air. That is right only if title memory is exactly the GPU truth at those readers' queue
  positions. G, H, "both wrote" (F) and D each break that.
- (c) The judged attempts (refresh_from_writers 1/2, resend_split, card_fill_copy, fill_on_card, stretch_fix) all **refine when
  the CPU may store**. None removes the CPU store from these bytes.

Design B removes the store.

---

## 3. Design B in full: `VICTORY_ALIAS_ON_CARD` (`alias_on_card`, live, 0/1/alt, default 0 = old path)

### 3.1 Core rule
A writer-shared range has **one home: W's host buffer.** The bytes move from it only by **queue-ordered card copies W->R pushed
behind each writer**. No CPU store ever writes those bytes of R (or of W) while the range is owned. Title stores into the range
are detected and handed back (3.5). This is the console's single memory at submission granularity.

**Differences from judged configs.** resend_split skipped bytes only while their writers were in the air, then sent them whole
from title memory: same CPU store, later. refresh_from_writers 1/2 pull at the reader's refresh. B *pushes on write*, so readers
without a refresh are served. Ownership *outlives the landing*, and the CPU never stores the bytes.

### 3.2 Data structures (new `alias.rs`, ~300 lines)
```
struct Shared { reader: u64, writer: u64, from: usize, to: usize, last_declared: u64 /*frame*/, pushes: u32 }
static TABLE: RwLock<Table>;          // by_reader: HashMap<reader_id, Vec<(from,to,writer_id)>> (sorted, apart)
                                      // by_writer: HashMap<writer_id, Vec<(from,to,reader_id)>>
static ON_NOW: AtomicU8;              // the switch as the current submission saw it (one read per submission)
Shadow::shared: AtomicBool            // this copy has owned bytes (reader or writer): one relaxed load in update_around, as `ahead`
static PUSH_LISTS: Mutex<Vec<(done, Prelude, Vec<Arc<Shadow>>)>>  // as FROM_WRITERS_LISTS (host.rs:9887), released by fence
static C: [AtomicU64; 12]             // counters, s5.3
```
- The table holds ids and `Weak<Shadow>` only, so it pins nothing (`let_go_idle` `shadow.rs:3845-3905` still sees strong count 1).
- API: `learn(r, w, from, to)`, `owned_in(id, from, to) -> Vec<(usize,usize)>`, `readers_of(w, ranges) -> Vec<(Arc<R>, a, e)>`,
  `forget_copy(id)`, `forget_range(r, from, to)`, `at_rest()` (idle drops, s3.6).

### 3.3 When a range becomes card-owned
- **Learned from what was served.** In `send_from_writers` (`host.rs:9883-9885`), next to `card_ahead`, each planned
  `(to=R, from=W, at, len)` calls `alias::learn(R, W, at, at+len)`. These are exactly the pieces `card_refs` cut to the refresh
  and to W's declared ranges. They are small even when W is the 174 MB heap copy (~35 pairs, ~150 KB a frame in the 30 Nov log).
- Requires `refresh_from_writers >= 1`, the launcher's 1 (else logged once and inert).
- **Not learned:**
  - pieces refused by `card_refs`/`plan_from_writers` (TwoCopies, OwnWrites, Outside, RefreshedWritten, SameBuffer, Picked);
  - R in place;
  - R == W's buffer;
  - R declared written by shaders (`refreshed_refused`, `host.rs:5250`).
  The old path stays for those, counted.
- A newly learned range in a reader whose current bytes came from that pull copy is already right: the pull copy just put W's
  bytes there in queue order.

### 3.4 How card readers get writer bytes (push, ordered by the queue and fences)
- In `Host::submit` (`host.rs:9898`), after `declared_writes` (10220), the push for each writer part:
  - For every list part that holds a `Step::GpuWrite` of W (per list, `declared_writes` at `host.rs:7471-7493` already walks
    them), and every learned `(R, W, [a,e))` that meets those declared ranges, record
    `CopyBufferRegion(R.buffer, R.offset(x), W.buffer, W.offset(x), n)` for the intersection.
  - The list opens with a UAV barrier (earlier lists' shader writes first) and ends with the transitions of `send_from_writers`
    (`host.rs:9841-9867`: sources COPY_SOURCE->COMMON, dests COPY_DEST->COMMON).
  - It is executed right after that part's `ExecuteCommandLists` (cut loop `host.rs:10272-10277`), so behind the writer and ahead
    of the submission's later parts and of `Signal(submitted)` (10281). The synchronous path (10332+) appends it to the group.
- **Fence-ordered lifetime:** each push list goes to `PUSH_LISTS` with `done = *submitted` and holds W and R until the host fence
  reaches it, as `FROM_WRITERS_LISTS`. A list is reused only after `release_done` (5262).
- **Refusals** (counted, entry dropped at the next rest):
  - R declared written in the same submission;
  - W and R the same buffer;
  - two writers of the same bytes in one submission;
  - no list (`make_prelude`, 7700).
- Every reader in a **later submission** than the writer's part (and in later parts of the same submission) reads W's bytes
  through R, whether or not it refreshes. That covers the heap pass and hole (iii).
- **Pull stays.** `plan_from_writers` still serves refreshes under writers in the air. Its copy now only repeats the push's bytes,
  so it is harmless, and counted as "pull already pushed".
- **Same part, after the writer's draw:** not served, as today (the title's list is recorded already). Counted as a residual
  (s5.3 X).

### 3.5 How the CPU and the title still see correct bytes
- **The CPU keeps off (rule C).** With the switch on, `Shadow::update_around` (`shadow.rs:5120`) adds `alias::owned_in(self.id,
  from, to)` to `busy` for **R and W** alike, whatever is in the air.
  - So `copy_stale`, `update_free`, `take_*` and the landing echo never store owned bytes.
  - `resend_ahead` (4702) leaves marks inside owned bytes alone (they are in `busy`, `take_ahead` keeps them).
  - `send_copied` (`shadow.rs:1008`) and the carded `take_now` path skip owned bytes.
  - Two-sided R: its CPU side lags and nothing goes up for owned bytes, so its card side keeps the pushed bytes.
- **Title memory** gets W's bytes only through **W's landing**, as today (`relay_land`, 2.2 #13-15). R is never declared, so it
  is never landed. The title reads exactly what it reads today.
- **No landing over newer title stores** (learned ranges, switch on). In `relay_merge` (`shadow.rs:4328`) and the card merge, a
  byte where the card changed it (`now != held`) **and** title memory changed since the snapshot (`was != held`) keeps the
  **title's** value, counted "both wrote".
  - Why the title's: our fences signal after the landing (9014-9016). A title that stored before the landing did not wait for
    us. Under its own guard (frame depth), the console GPU is done by then, so the title's store is the later one.
  - W's reference then takes the title's byte. W and R get it by 3.5 T.
- **Title stores into an owned range (rule T).**
  - Check: when the submission's one asking (`watch::once`, `host.rs:10087-10114`) names a page of an owned range, and W has
    no declared flight over it (`pending` empty there), compare title memory with W's reference: the single-sided mapping, or
    the CPU side of a card copy.
  - Equal: it was our landing echo. Nothing is stored, and the cost is ~150 KB compare a frame at most.
  - Differs: **the title took the bytes back.**
    - **T1** (this design): drop the range (`forget_range`). If anything is in the air (`flying()`, `host.rs:4232-4240`), the
      submission settles first (`settle(.., WHY_STALE)`). The old path then refreshes R and W from title memory, with nothing
      in the air.
    - Counted. Expected ~0 for bone palettes.
    - **T2** (only if T1's count is >~1 a frame in game): the differing runs go up queue-ordered, from the submission's upload
      memory into R and W, instead of a settle.
  - With W in the air: no check yet. Title memory is older than W by construction. The push behind W keeps R right, and the
    check runs once W has landed.
- **Our own copies into owned bytes (class D, `Step::Copy`/`Placed` at `host.rs:12103`/12145):** T1 for the destination range
  (drop + settle if in the air), counted "our copies into shared ranges". Expected 0.

### 3.6 When a range stops being card-owned
- W or R let go (`host::retire`, `let_go_idle`, `shadow::unregister` 7306): `forget_copy(id)`.
- Idle: W has declared no write over the range for 8 frames. Dropped in `alias::at_rest()`, called beside `sweep()`
  (`host.rs:10009`/10021), where nothing is in the air.
- Title took it back (3.5 T1), or a refusal (3.4).
- Switch 1 -> 0: entries kept but unused. At the next rest every owned range is dropped.
- **On every drop:** R's pages of the range are marked untaken (`copied.pages[..] = 0`), and for a two-sided R `resend(from,
  to)`. The next refresh takes title memory **whole**, which is complete at rest because everything has landed.
- Switch 0 -> 1: the table starts empty and learns again.

### 3.7 Caps 32 / 64 / 256, and drain
- **The pushes scale with writer submissions, not with the cap.** Per frame that is the writer parts times their learned
  readers: of the order of today's 17-35 from-writer copies and ~150 KB, under 0.1 ms of card time at 32, 64 and 256 alike.
  No CPU wait is added.
- **At 32** frame N has mostly landed before N+1's heap pass. B changes little: the refreshes skip owned bytes, which saves CPU.
  The pull copies are fewer.
- **At 64 and 256** frame N's tail is in the air at N+1's first submission: the 2.4 marks held a frame, 5 submissions old. Today
  the CPU stores there. With B the stores are skipped, and the readers see the pushed bytes.
- **drain 1 / 2:** unchanged. Drain1 has nothing in the air at the frame boundary, and B is then only the skip and the push.
  B does not need any drain.

### 3.8 Interactions
- **map_decouple=3** (`perf.rs:981-996`): a write fault changes protection after the guards' lock is let go. A title store can
  then reach the journal one asking later. Rule T uses the submission's one asking (`watch::asked`), as the refreshes do, so a
  late store is seen one submission later. The owned bytes are not CPU-refreshed meanwhile, so that store is only late, not torn.
  Windows are write-watched private memory, so the guard path matters only for view memory.
- **gate_always=3** (`perf.rs:1026-1047`): compute writers wait for their pipelines instead of dropping, so a declared writer
  range is really written. If a writer is dropped anyway, the push copies W's unchanged bytes. R then shows what W shows, which
  matches the old R.
- **written_at** (`host.rs:13006-13026`): unchanged for unowned bytes. For owned destinations, D goes to T1 (3.5). Its own alias
  fallback (`inplace::has_alias`) stays. B's table also skips learning pairs whose range has a page alias
  (`inplace::shown_bytes(a,e-a).is_some()`). Those are counted "page-aliased, left to the old path" (H).
- **relay / landing:**
  - `relay_land` order is unchanged. The push lists belong to the writer's flight, and its landing frees nothing of B's (fences
    do).
  - RELAY_COPY and FLIGHT_CAPTURE concern card-copy fetches only. They are unaffected and stay off for the judge.
  - LAZY_LAND copies are card copies that no other copy shares (`lazy.rs:27-33`). One that becomes a W of a learned range is
    marked shared by `copy_made`. Rule: a lazy copy is never learned as a W, counted. So LAZY stays as it is.
- **picked** (stage 0): G remains. B does not make G worse (it never declares picked ranges). PICKED_WRITES stays off (judged).
- **settle_room / cap unlock:** no interaction beyond s3.7.

### 3.9 Out of scope, stated
- **G** (undeclared picked writes) and **H** (page aliases) need their writers known first.
- **Readers in the same part after the writer.**
- **A** (frame-depth gap: our origin is a clock).

The counters in s5.3 say how much of the frame each one is. If the stretch survives B with "kept off" > 0 and refusals ~0,
G or H is the next suspect, not timing.

---

## 4. Invariants (tests must check)
1. **No CPU store on owned bytes.** With the switch on, no CPU store of ours writes an owned byte of R or W. That covers
   `copy_now`, `copy`, `take_now`, `take_landed`, `copy_stale`, `update_free`, `resend_ahead`, `send_copied`,
   `merge_under_writes`, and the CPU side of two-sided copies. The only exception is a drop at rest (6).
2. **Push follows every writer part.** After every submission part whose declared writes through W meet an owned range L, the
   queue holds a W->R copy of L ∩ declared. It is behind that part's lists and ahead of the submission's later parts and of its
   fence signal.
3. **One-copy reads.** Every GPU read of R in L that comes after a writer's part in queue order sees W's bytes at that point:
   the last writer's, or the title's after T. This is the property the reproducer checks.
4. **Title memory only from W's landing.** Title memory in L changes only by W's landing or by the title itself, never from R.
5. **No landing over a newer title store.** In L, a landing never puts a card byte over a byte the title stored after the
   flight's snapshot ("both wrote" keeps the title's).
6. **Title stores are handed back before any CPU store.** A title store into L that rule T sees drops L before any CPU store of
   those bytes. If anything is in the air, the submission settles first. A drop for any other reason happens only at rest, and
   it leaves R's pages of L untaken so the next refresh takes title memory whole.
7. **Switch 0 is the old path.** Every decision and every byte is as today: the decision trace and the bytes of the existing
   refresh, relay and from-writers tests.
8. **Push lists are safe.** A push list never reads and writes the same buffer. It holds every source and destination until its
   fence, and it is reused only after `release_done`.
9. **Nothing owned is idle or dead.** No owned range has a let-go copy, and none outlives 8 frames without a declared write.
   The table never pins a copy.
10. **Live flips are clean.** 1->0 drops everything at the next rest (pages untaken). 0->1 starts empty. A submission uses one
    switch value from preparation to send (`ON_NOW`).

## 5. Test plan

### 5.1 Reproducer (integration, on the adapter, as `shadow.rs:6473` `a_window_keeps_the_writers_bytes_until_its_copy_is_done`)
`alias_tests::a_cpu_refresh_never_lands_under_a_reader_in_the_air`. The test owns the queue, a gate fence G and a readback
buffer.
- **Setup.** Title memory T (2 pages) holds palette pattern **v0** at `[at, at+0x1910)` and filler elsewhere.
  - R = single-sided window over T (`host.shared_buffer`, `Shadow::new`).
  - W = `copy_of(at, 0x1910)`, single-sided. A source buffer holds pattern v1.
- **Frame N.**
  1. List **Wn** copies v1 into W (stands for the skinning dispatch); W declares `[at,+0x1910)` (`writing`).
  2. The pull copy W->R is planned and sent, with its mark (old path) or `learn` (new path) plus push.
  3. List **Rn**: `Wait(G,1)`, then copy R's palette bytes into readback RB1. **Rn is held in the air by G.**
- **Frame N+1 preparation.**
  - Fence seen at the pull copy's `done`, so the mark is released: the hole-(iii) case.
  - Two variants: (a) W landed, T = v1; (b) W not landed, T = v0.
  - The title stores a neighbour byte in the same 64 KiB page, so the journal names the page.
  - Then `R.update(T, len)`: the heap-pass refresh.
- **Release.** Signal G, wait for the queue, read RB1.
- **Old path (switch 0, mode 1):** variant (b) shows **v0 in RB1** (the CPU's store landed under Rn). Variant (a) shows v1,
  which proves the test separates "wrong version" from "equal bytes".
- **New path (switch 1):** RB1 == v1 in both variants. R's mapping is untouched by `update`, byte for byte.

More cases in the same harness:
- **(c) Reader with no refresh after the next writer.** Frame N+1 writer **Wn1** (v2) is followed by reader **Rn1**, which does
  no refresh (heap-indexed). New: RB2 == v2, from the push. Old: v1 or v0.
- **(d) Title takes it back.** With W idle, the title stores inside the range. New: L dropped and a settle requested *before*
  any CPU store (a hook in the test). R then holds the title's bytes. With W in the air: no drop until it lands.
- **(e) Both wrote.** Wn writes byte k, and the title stores byte k after W's snapshot, before the landing. The landing keeps the
  title's byte. The counter is 1.
- **(f) Two-sided R** (`copy_of` with cards): the push goes to R's card buffer, and the CPU side sends nothing for owned bytes.
- **Mutation checks:** without the `busy` hook, (b) fails; without the push, (c) fails; without the "both wrote" rule, (e) fails.

### 5.2 Unit tests (no queue)
- Table: `learn` joins and cuts like `mark_over`. `owned_in` cuts to the ask. `forget_copy`/`forget_range` work. The idle drop
  happens at rest only. Weak entries do not pin a copy (strong count stays 1).
- `update_around` with owned ranges: owned bytes are left as they were, and the gaps are copied (CPU-only buffers).
- **Decision trace, switch 0** (pattern of `from_writers_off_keeps_the_old_decision`, `host.rs:6963`): identical plans, marks
  and bytes. Run the existing `relay_tests`, `refresh_tests` (9), `late_tests` and `card_tests` with the switch at 0 and at 1.
  At 1 they must pass unchanged, except where they assert a CPU store into a learned range (none today).
- **Push recording:** ranges are cut to the declared ∩ owned bytes. The refusal cases (R declared written, same buffer, two
  writers) are counted. Lists are held until the fence.
- **Flip:** 1->0->1 at rest leaves no owned range and the pages untaken.

### 5.3 Counters for the game (one frame line, all builds; module `victory_gpu::alias`, which **must be added to VICTORY_LOG**,
the lesson of picked.rs)
`shared ranges (VICTORY_ALIAS_ON_CARD): N owned (KB), learned +L, pushed P/frame (KB) in Q lists, kept off the CPU K (KB),
pull already pushed U, title took back T (settled S), both wrote B, our copies into them D, refused R (by reason), page-aliased H,
same-part reads after the writer X, dropped idle I`.
Existing lines to read beside it:
- "marks in windows left alone by refreshes" and "marks let go by that look" (they should fall);
- "refreshes under other copies' writes" pairs #35/#71...;
- the from-writers copies;
- card wait and frame ms.

---

## 6. Game judge plan (stretch spot -2029.14, -5326.99, 5.98, user's eye)
- **Exe:** batch8 = batch7ports + B (lean), `alias_on_card` live, default 0.
- **Launcher:** `Play-max-batch7-flight-nopicked.cmd` with the new exe. Add `VICTORY_ALIAS_ON_CARD=0` and
  `victory_gpu::alias=info` *inside* the launcher (the VICTORY_ wipe at line 10 drops outside vars). Keep the rest:
  - `LATE_WAIT_LISTS_UNLOCK=1`, `REFRESH_FROM_WRITERS=1`, `PRESENT_DRAIN=0`;
  - `PICKED_WRITES` unset, `FLIGHT_CAPTURE=0`, `WRITTEN_AT=0` (isolates B);
  - `MAP_DECOUPLE=3`, `GATE_ALWAYS=3`.
- **Setup:** warm cache-max-batch5, clock 12, free-roam save, on foot among NPCs and cars.
- **Phases** (live `late_wait_lists` and `alias_on_card`; 8 s settle after a flip; a 1->0 flip takes effect at the next rest,
  under a second at these caps). The stretch is intermittent, so phases are minutes:
  1. **P1** cap 64, alias 0: **control**, must stretch (batch5/6 did within ~1-2 min). Max 2.5 min. If none, P1b cap 256 alias 0,
     max 2 min.
  2. **P2** cap 64, alias 1: 3 min.
  3. **P3** cap 256, alias 1: 3 min.
  4. **P4** cap 64, alias 0: only if P1 needed P1b (re-check the control); max 2 min.
  5. **P5** cap 32, alias 1: 30 s, ms baseline (no regression at 32).
- **Read per phase:** user's eye; frame ms and card wait at matched draws; the alias line (P > 0 and K > 0 in alias-1 phases,
  T ~0, R ~0, X small).
- **Pass:**
  - P1 stretches and P2 + P3 (6 min) are clean by eye;
  - the speed holds: at 64, ms within ~1 ms of P1 and card wait ~1.5 ms; at 256, card wait ~1.4-2.2 ms;
  - the alias line is sane.
  - Then the batch launcher gets `VICTORY_ALIAS_ON_CARD=1`, and cap 64 becomes the next default candidate.
- **Fail readings:**
  - Stretch at alias 1 with K > 0 and R ~0: the writer is not one we know (G or H). Next is a diagnostics exe with a capture at
    the stretched entity.
  - Stretch with R or T high: the refusals or hand-backs are eating it. Read the reasons.
  - ms up: P or S too high.
- **Stop rule:** create `play-coolfox\STOP-RUN` as soon as the control has stretched and 6 alias-1 minutes are clean, at the
  first stretch in an alias-1 phase (answered: fail), or if anything is clearly broken. Then run the 30 s P5 if there is time.
  Expected length ~10 min.

---

## Refute (independent) (2026-11-30)

I read the cited code in `build-max-batch7ports` (40e1e6bc3, `crates\victory-gpu\src\`) and WORKBOARD.md. No edits, no cargo, no game.
Kit: I re-checked only the kit claims the design relies on (§1 items 1-4). They hold as paraphrased, and nothing below rests on new
kit text. Line numbers are in that tree.

### Blocking

**X1. Ownership is learned from *declared* ranges, never ends, and rule T never runs at the caps the design targets. Title stores
into owned bytes are then lost from both R and W. That is the new artifact class I6 warns about, and here it is the normal case.**
- The learned pieces are `card_refs` cuts against W's *declared* writes (`plan_from_writers` host.rs:9719-9750). The 174 MB heap
  copy is "declared written whole by the skinning passes" (host.rs:5468-5470). So the learned set is every R refresh piece served
  under the heap's declaration, not only palette bytes the card writes.
- The idle drop (§3.6: "W declared no write for 8 frames") never fires while skinning runs every frame. The existing test says so
  itself: "`pending` never empties, as with skinning every frame" (shadow.rs:6469-6470). Ownership only grows.
- Rule T checks only "when W has no declared flight over it (`pending` empty there)" (§3.5). At caps 64 and 256 that is never.
- I1 also turns off the two paths that put title stores under declared writes today: `merge_under_writes` (late_exact,
  shadow.rs:4797, page store 5066-5075) and the refresh before `gpu_writes` (shadow.rs:4075-4080). The only path left is the refusal
  `NotOnCard::TitleWrote` / `from_writers_stale` (host.rs:9695-9696, 9778-9796), and it guards the pull, not the owned bytes.
- Result: a title store into any owned byte reaches neither R nor W while skinning keeps W in the air. W is the heap copy, and most
  draws read it (shadow.rs:166-170), so this reaches far beyond the palette window.
- **Fix (design change):**
  - (a) Own only bytes the card actually changed. Learn from W's landing diff (`relay_merge` runs where `now != held`,
    shadow.rs:4351-4356, and `card_merge`, 5900-5905), intersected with the served pieces. Drop a byte after k landings that did
    not change it.
  - (b) Run rule T on every submission whose one asking names an owned page, **with W in the air too**. Compare title memory with
    W's *reference*, not its live mapping: the `before` snapshot, which `relay_merge` keeps current (shadow.rs:4350, 1368), or the
    CPU side of a card copy. It equals title memory except where the title stored, so the check works while flights are in the air.
  - (c) Make T2 the default: the differing runs go to both W and R as a queue-ordered upload. T1 (settle) is the fallback only, so
    hand-backs never become a full wait. A full wait at every hand-back is the drain-1 cost and would also tax cap 32.

**X2. The headline reproducer does not fail on today's code in the launcher's mode 1. Two of the three mutation claims are therefore
untrue.**
- In variant (b), W has not landed, so its flight is in the line or below `LANDING_FLOOR`. `held_in_with` ->
  `from_writers_held` -> `held_by`/`older_writes` (shadow.rs:4681-4693, host.rs:4983-5000, 5092-5117) then hold the mark as reason 1.
  `update_around` puts it in `busy` (shadow.rs:5134), so `R.update` skips the bytes and RB1 reads **v1** on the old path.
- The v0 result appears only because the harness of shadow.rs:6473 never puts W's flight in the line. That test leaves
  `LANDING_FLOOR` alone, so reason 1 never holds. The game has no such state in mode 1.
- Variant (a) stores bytes equal to what R holds. So on today's code (b) passes, "without the busy hook (b) fails" is false, and the
  test cannot tell the two paths apart.
- Of the listed cases, only (c) fails today: a reader with no refresh after a newer writer, served by the push.
- **Fix:**
  - Make the reproducer faithful: `landing_floor_for_tests(number - 1)`, or a real line entry for Wn.
  - Put Rn in a *later* submission than the pull copy, so that the pull's `done` can truly be reached while Rn is held by G, not
    only by faking `FENCE_SEEN`.
  - Promote (c) to the reproducer.
  - Add the cases where the old path really stores wrong bytes in place, because title memory differs from the GPU at a reader's
    queue position:
    - (g) a `Step::Copy` into the range, done on the CPU ahead of its queue place (host.rs:12103-12122);
    - (h) both-wrote on the relay path (`merge_piece` takes the card's byte, shadow.rs:1361-1371).
  - Rule C's mutation check must fail on (g) or (h). On (b) it cannot fail.

**X3. Prediction problem: a judged config already removes B's main mechanism, and it still stretched.**
- Run 155159 (WORKBOARD l.958, "valid, 8 switches checked") stretched at cap 64 in mode 0 with `refresh_waits_writers=1`. In that
  config:
  - there is no pull and no mark;
  - every refresh over bytes an in-air flight writes first waits for those writers. It "reads what a settle first would give it"
    (host.rs:5473-5475; heap-pass refreshes are `Step::Refresh` steps too, host.rs:10888-10897).
  - Everything is on one queue (host.rs:10275-10281, 9869). So every in-place CPU store into writer-shared bytes puts down the landed
    bytes, which every reader still in the air expects.
- So under waits, classes B and C on writer-shared ranges store equal bytes, and the stretch stayed. B's skip and push cannot change
  that run. What is left there is F, D, G, H and A.
- Drain 1 is clean, yet it leaves the within-frame stale reads of hole (a)/(iii) unchanged. So the push's main benefit is not the
  cure either.
- MAX-DRAIN-1 l.20 adds that #2185 still stretched with CARD_ALL=1 + WINDOWS_OWN=1 (all copies two-sided), in another tree.
- These results fit either one cause in D/F/G/H, or two causes: A (in-place stores of title-only bytes under frame N's tail;
  fever's frame-event gate, WORKBOARD l.1007) plus stale writer bytes from title memory.
- B, as designed, fixes neither "G/H" nor "A". It covers D only by settling and F only on owned bytes.
- **Fix:**
  - Keep B, with X1 fixed, but give the run a discriminating arm. WINDOWS_OWN exists and is off by default (shadow.rs:760-768). Its
    own doc rests on the assumption that frame depth breaks: the title "does not [write] while they read it".
  - Add one relaunch phase with `VICTORY_WINDOWS_OWN=1` + alias 1 at cap 64. That puts R's title-only refreshes in queue order
    (A covered) with B on the writer bytes. It is a new config: the judged one is WINDOWS_OWN+CARD_ALL without B.
  - Ship D, F, G and H counters in the same exe (§5.3 has D and B. Add G = bytes of heap-viewed copies that a picked UAV may write
    and a refresh then overwrote, and H = learned pairs skipped as page-aliased) so that the one run says which class is left.

### Non-blocking risks
- **I1 inventory is incomplete.** Two landing paths also store title bytes into W:
  - the synchronous landing: `back_piece` writes `*h = merged` into W's mapping (shadow.rs:2632-2638, via `copy_back_with`
    4267-4281);
  - `card_merge` sends the merged stretch up again (`card_changed`, shadow.rs:5916-5932).
  Name them as the hand-back path on purpose, or skip owned bytes there. Either way, I1's test needs them.
- **The both-wrote rule (I5) has precedent.** The synchronous path already keeps the title's byte: `gpu = (h != o) & (t == o)`,
  shadow.rs:2624-2633 (PalmVIDev e0b70476). Only `merge_piece` (relay) lacks it. Port it as the same rule, not a new one. A false
  "title changed" can come from another copy's landing into the same bytes. It is rare, but count it apart.
- **64-byte lines.** The kit's unit of harm is the cache line (§1 item 2). Round owned ranges out to 64 B in R and W, so that a CPU
  gap store and a card push never share a line.
- **Same part after the writer (X)** may be most of the readers: skinning and its draws often sit in one title submission, and the
  cuts are per part (host.rs:10270-10277, `JOIN_PARTS`). The counter must split X by frame. If X dominates, B cannot work.
- **written_at.** The D hook must sit in both branches of host.rs:12109-12114. The judge runs WRITTEN_AT=0, so only the second
  branch is exercised.
- **Freeze fix (map_decouple=3).** It is safe only with X1(b). With rule T deferred, a late journal entry is lost, not "one asking
  late" (§3.8).
- **T compare cost.** It reads W's mapping or reference (~150 KB/frame stated; more under X1 until fixed). Keep it in system-memory
  reads of the reference, not of the WC-mapped card-read buffer.
- **Cap 32.** With X1 fixed (T2, no settle) B adds no CPU wait at 32. Unfixed, T1 settles would fire there too.
- **Title-side reads.** These are fine: title memory still gets bytes only from W's landing, and R is never landed. The title can
  read stale bytes only through X1.

### Verdict: REDESIGN
Fix X1(a-c), X2 and X3's extra arm and counters, then BUILD. The push, the switch-0 identity, the fence-held push lists and the
both-wrote port are sound as designed.
