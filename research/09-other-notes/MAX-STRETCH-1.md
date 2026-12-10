# MAX-STRETCH-1: what frame N+1's preparation rewrites under frame N's lists (2026-11-30)

Read only: tree `build-max-batch6` (exp/max-batch6 6f5337409), run log
`freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\20261130-043353-max-batch6-flight-series-s-play\victory.log` (the 30 Nov
stretch session), launcher `play-coolfox\Play-max-batch6(-flight).cmd`. No edits, no cargo, no game, no git.
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`; docs root `[kit-dir]
[kit-docs-root]/` (`KIT\` below). The kit is paraphrased in my own words; nothing is copied.

## 1. Kit contract (question 1 first)

**Who protects memory the title rewrites while the GPU still runs an earlier frame: the title, with its own fences and frame depth.
The console keeps one copy of every byte.**
1. The runtime does not version memory. Before the title frees or reuses memory the GPU may still touch, it must fence the end of that
   GPU work and wait for the fence (`[kit-ref:f1533fe9]`, General differences, the bullet on
   destroying resources). A map with no sync check gives no protection, so titles double-buffer what they update often
   (`[kit-ref:0238014e]`, the map types). Descriptor heaps are memory too: their section
   on that page only widens which heaps a descriptor copy may read from. It promises nothing about reuse.
2. Frame depth is the title's other guard. `SetFrameIntervalX` lets the CPU run at most P-1 frames ahead of the GPU
   (`[kit-ref:d9db9f60]`). The origin wait hands out
   a new frame only when the earlier frames have finished, or while they are still on time
   (`[kit-ref:f03dc5b6]`, Remarks). `PresentX` only queues (`[kit-ref:c9a4726e]`).
3. Engines and queues are ordered only by fences: an end-of-pipe or end-of-shader memory write, plus a wait that polls memory. List
   boundaries flush nothing on their own (`[kit-ref:3f277511]`, the packet list).
4. What follows for GPU-written data (bones a compute pass writes, then draws read). It lives in **one** place in memory. Every later
   reader sees exactly the bytes the last writer left, in queue order: GPU work of any frame, or the CPU once a fence says so. Nothing
   needs copying, so nothing can be torn between two copies or arrive late.
5. Kit silent: host shadow copies, two host copies of the same title bytes, when or by whom shader writes reach title memory, PC
   D3D12 queue rules.

**Where our emulator adds state the console does not have** (none of it can be guarded by the title's fences, because the title
cannot see it):
- (a) **Several host copies of the same title bytes**: a buffer's copy, the 174 MB heap's copy, and 4 MiB *windows* of the title's
  own allocator (`shadow.rs` header 1-16; windows `shadow.rs:670-700`). A shader writes through one copy, and draws read the same
  bytes through another.
- (b) **Title memory is updated late, by a CPU thread** (the relay landing, `host.rs:8926-9026`). That thread reads PC-memory copies
  *live*, while later flights may be writing them. Our own comment says so: "the card may write the mapping meanwhile"
  (`shadow.rs:4339-4341`, `land_back` `shadow.rs:6176-6195`).
- (c) **Single-sided copies are refreshed in place by the CPU.** A copy in PC memory is the very buffer the card reads, and the
  refresh `memcpy`s into it (`copy_now` `shadow.rs:5590-5609`, `take_now` `5525-5571`). Two-sided copies are safe here: SEND_OWN
  (`host/send.rs:1-20`) puts their sends in GPU order.
- (d) One host queue serializes all of the title's queues, and fence signals happen at landing (`queue/behind.rs:385-503`).
- (e) A host descriptor heap mirrored in place, and a strides table in an upload buffer (`descriptor/host.rs:1-6`, `~330`).
- (f) A once-per-title-frame heap pass for shaders that pick resources from the heap by index (`draw.rs:2710-2741`).

Our `frame.rs` origin is a clock (MAX-DRAIN-1 s1.6). Drain2 copies the console's depth rule at the present only. That is why the
title-side guard holds under drain2, and why what is left is (a) to (f).

## 2. Candidates ranked (fit to all facts)

Facts (30 Nov): 64 in the air clean, 128 stretches; drain1 clean; drain2 stretches; flight capture (256 MB, 0 overflow) stretches;
RELAY_COPY=0 stretches (#2185); within-frame overlap up to 256 clean; CARD_ALL=1+WINDOWS_OWN=1 still stretches (#2185, their tree).

**Run-log evidence used below** (`victory.log`, lines "refreshes under other copies' writes ..."). The aliasing traffic follows the
stretch matrix:

| phase (UTC) | lists in air peak | from-writers card copies/frame | marks held: copy not done / older writer | oldest held |
|---|---|---|---|---|
| 64 in air, drain0, 02:36:30 (clean) | ~95 | 17.6 (73.9 KB) | 0.0 / 0.0 | 3 subs |
| 128, drain0, 02:37:10 (stretch) | 115-133 | 35.4 (147.7 KB) | 1.4 / 1.0 | 5 subs |
| 128, drain1, 02:38:10 (clean) | 153 at entry, then drained | 2.1 (16.4 KB) | 0.0 / 0.0 | 0 |
| 128, drain2, 02:39:20 (stretch) | 141-146 | 35.4 (128.6 KB) | 1.7 / 0.5 | 5 subs |

The top pairs in every phase: **window copy #35 (title 0x98bc00000, 4 MiB)** read under small writer copies **#71 0x98be71460,
#335 0x98be72d70, #3221 0x98be74680 (each 0x1910 = 6,416 B)** and #1807 (+0x5000). In drain2 a second window #3726 appears, under
#4104 (+0x1eb0). 6,416 B = 100 x 64 B + 16: very likely per-entity **matrix palettes (bones)** written by a compute pass. That is a
guess from the size; it fits stretched peds *and* cars. These writers are under `VICTORY_CARD_BUFFERS_MIN_KB=64`, so they are
**single-sided PC copies**. Window #35 is single-sided too: no `VICTORY_CARD_WINDOWS_MB`, `WINDOWS_BAR_MB` or `WINDOWS_OWN` in the
launcher.

### #1 Writer-aliased bytes in single-sided windows, rewritten in place by the CPU under frame N's lists (REFRESH_FROM_WRITERS=1, "PR #7")
- **State:** window copy W (`#35`). Its CPU mapping is the buffer the card reads. It holds bone palettes that a compute pass writes
  through other copies (`#71`...).
- **Written/recycled for N+1:** in the refresh of every N+1 submission whose refresh span touches W's palette page, in place.
  `Batch::refresh_front` (`host.rs:10171-10172`, `12978-13010`) refreshes **bounding spans** per copy (`front_spans` min..max,
  `host.rs:12594-12627`; on because `VICTORY_JOIN_PARTS=8`, `refresh_front()` `host.rs:12580-12583`). Then `update_around` ->
  `update_free` -> `copy_stale` -> `copy_now` (`shadow.rs:5120-5154`, `5231-5257`, `5319-5380`, `5590-5609`) copies whole 64 KiB
  pages written since: by the title, or by a landing of any writer. The palettes of several entities share one page (0x98be5c460 to
  0x98be76000). Released marks are copied again whole by `resend_ahead` (`shadow.rs:4702-4735`).
- **Guard today:**
  - Writers in the line: the under-others check plans a writer->reader card copy (`host.rs:10033-10063`, `9691`, sent behind the
    sends `host.rs:10225-10229`, `9828-9888`) and marks W's range (`card_ahead` `shadow.rs:4615-4634`).
  - CPU refresh leaves marked bytes alone (`held_in_with` `shadow.rs:4651-4700`, `from_writers_held` `host.rs:5092-5117`,
    `held_by` `4983-4994`) only while (0) the card copy's **own** submission has not finished (`done` = that submission's fence),
    or (1) an *older* writer is in the line or being landed (`LANDING_FLOOR`).
- **The holes in mode 1** (the launcher sets `VICTORY_REFRESH_FROM_WRITERS=1`):
  - (i) The under-others check uses the **raw** refreshes (`refreshes_for_submit` -> `refreshes_of`, `host.rs:5448-5458`), while
    the CPU refreshes the **front spans**. Gap bytes inside a span, under a writer in the air, are copied from title memory with no
    card copy behind them.
  - (ii) No `PLANNED_AHEAD` hold (`host.rs:5039-5060`, mode 2 only). Inside the submission that plans a card copy, the CPU first
    writes title memory's bytes into W in place, then the card copy fixes them later on the GPU timeline. In between, frame N's
    lists still on the card read the CPU's bytes.
  - (iii) Mark lifetime is the card copy's own submission (`done`). Later submissions of N whose draws read the same palette
    without a new card copy are not tracked. Once the mark is released, the CPU rewrites the bytes under them.
  - In all three, the bytes come from **title memory**. For a palette that the next frame's compute pass is rewriting at that
    moment, title memory is old or torn (#2 below).
- **Why 64 is safe and 128 not:** these holes need a writer flight of a *later* frame in the air (or landing) while the CPU
  refreshes a page that lists of an *earlier* frame still read. At ~95 lists (≈0.6-0.9 frame) the log shows **0.0 marks ever held**
  and oldest 3 submissions: the earlier frame's palette readers are done before the next frame's palette writer runs. At 115-150
  lists (more than a frame), marks are held 2.4/frame and are 5 submissions old. Two frames' palette writers overlap the readers.
  Drain1: nothing in the air when N+1 is prepared, so title memory is complete and the CPU bytes are right (card copies 2.1/frame).
  Drain2: frame N fully in the air: same as drain0 (35.4/frame).
- **Other facts:** the writers are PC copies, so their landing uses `relay_hand_back` (`host.rs:6370`, `8953-8969`), not the
  copy-queue fetch. **Flight capture and FETCH_CHECK never see them** (capture and torn checks are card-copy only), and RELAY_COPY
  is irrelevant. Within a frame, a palette is written once and read after, under its writer, so it gets the card copy, and nothing
  of an older frame is in the air: clean. CARD_ALL+WINDOWS_OWN (#2185) make the sends GPU-ordered, but bytes taken from wrong title
  memory are still sent: still stretches. This fits.
- **Data:** bone/transform palettes, so a few vertices of a mesh get wrong matrices: **stretched peds and cars**.
- **Known fix in our tree, not in our build:** `REFRESH_FROM_WRITERS=2` "PR #7 + three-part cap-512 hold and front-refresh fix"
  (`perf.rs:568-588`). It closes (i) (`effective_refreshes_with` `host.rs:5418-5446`) and (ii) (`PLANNED_AHEAD`), and extends
  same-frame marks (`extend_ahead_for_frame` `shadow.rs:3502-3528`). It does **not** close (iii) or #2. Live: `set_switch
  refresh_from_writers 2`.

### #2 Torn title memory from the PC-copy landing (the source that #1 carries to the card)
- **State:** title memory of GPU-written small buffers (palettes), as the relay writes it.
- **Written:** `RelayBack::merge` -> `land_back`/`relay_merge` (`host.rs:6404-6448`; `shadow.rs:6176-6195`, `4328-4380`). It reads
  the **live** single-sided writer buffer, which a later flight of the next frame may be writing (`shadow.rs:4339-4341`). It
  compares it against the snapshot and stores the bytes that differ. One palette can then mix frame N and N+1 values.
- **Guard today:** `Flights` keeps the range closed to *refreshes of that copy* until every declaring flight is done
  (`shadow.rs:1300-1340`). Nothing stops the merge into title memory, or other copies (#1) from reading it.
- **Why 64/128:** it needs flight N+1's writer to run on the card while flight N's landing reads the buffer, which takes more than a
  frame in the air. Drain1 makes this impossible. Drain2 allows it.
- **Data:** the same palettes. Alone it would only hurt title CPU reads. Through #1 it reaches the card.

### #3 Lane reorder across title queues (the half of drain1 that is not the settle)
- `Lane::step_within` (`queue/behind.rs:385-503`) runs the oldest queue head whose wait is met, and forces a wait when a present is
  in the line (`402-423`). Our fences are set at landing, so an N+1 entry of another queue can reach our single host queue ahead of
  N's remaining graphics. Drain1's `drain_limit` (`317-343`) stops that; drain2 does not.
- Weak in the log: "next-frame entries held behind a present" is **0 in 86 of ~100 drain1 lines, at most 8 per 3 s**. Reorders are
  rare, and a rare reorder does not explain the steady stretch. Kept as #3 because it is the only other thing drain1 changes.

### #4 Once-per-title-frame heap pass for index-picked buffers
- `heap_buffers` runs the pass once per `frame::current()` (`draw.rs:2731-2741`). It refreshes every heap-viewed copy's span in that
  frame's first bindless list, sampled from title memory as landed at that moment ("seen a frame late"). It also remakes host slots
  in place at record time on the title or aside thread (`draw.rs:1381-1384`, `host/aside.rs:1-11`) while N's lists index the same
  host heap.
- Depth-dependent like #1 (what has landed when N+1's first bindless list is prepared). Same aliasing path. Ranked under #1 because
  that refresh is a raw refresh and gets the from-writers check; the bytes it samples are still #2's.

### #5 In-place refresh of other single-sided copies under readers (title buffer copies done on the CPU)
- `Step::Copy` is done by `memcpy` at preparation (`host.rs:12103-12119`). The refreshes of its destination then rewrite single-sided
  copies in place. Our own note names the hazard (`card_all` doc, `shadow.rs:607-616`; `windows_own` `765-770`).
- Guard: SEND_OWN for two-sided copies only. Depth: fits. But #2185's CARD_ALL+WINDOWS_OWN still stretched, so it is unlikely to
  be the main one. In our tree most buffers are two-sided already (MIN_KB=64); windows are not.

### #6 Host descriptor heap / strides table rewritten in place for our own reasons
- One shader-visible heap, mirrored slot for slot (`descriptor/host.rs:1-6`), plus a strides upload buffer (`~330`). Slots are made
  late or remade because a host copy appeared or changed (`make_waiting` `descriptor.rs:1429-1461`, heap pass, early sync rounds
  every 4 ms `descriptor.rs:220-232`).
- Textures have a "flip after the upload ran" guard for exactly this reason (`descriptor/host.rs:428-436`, `2838-2970`); buffers
  have none. It would also hit within a frame: low.

### Checked and ruled out (held per flight, released at that flight's landing or later)
- Dynamic table slots (`release_tables`), scratch chunks (`release_scratch`): `host.rs:9003-9006`.
- Upload pool: kept until the list reset, `host.rs:3355-3376`.
- List, prelude and indirect-argument scratch: reset after landing + `VICTORY_BURY_LAG=16`, `list.rs:322-345`, `host.rs:6080-6089`.
- Retired objects: `host.rs:686-720`.
- Relay fetch buffer and capture arena: per landing.
- RTV/DSV rings of 1,024 (`host.rs:37`): CPU descriptors, consumed at record.
- UAV-clear ring of 512 (`list.rs:1564-1566`): textures only.
- Upscale ring of 32 (`upscale_fallback.rs:47`).
- The sweep: only with nothing in the air (`host.rs:9999-10023`).
- None of these hold vertex data with a reuse distance keyed on frames.

## 3. Top fix designs (keep cross-frame overlap)

### A (#1, no code): `refresh_from_writers 2`, live. The recipe already in the tree, not in our launcher.
- **One run, stretch spot** (-2029,-5327,6), batch6 flight launcher, warm cache. 8 s settle after each flip; the answer comes in
  10-20 s.
  - P1: cap 64 (128 in air), drain0, rfw 1. Must stretch.
  - P2: cap 64, drain0, rfw 2. User's eye.
  - P3: rfw 1. Stretch again.
  - P4: rfw 2.
  - P5: cap 32, rfw 1. Baseline ms.
- **Lines:** the from-writers line ("marks in windows left alone by refreshes": expect more held in P2/P4; "waited instead"
  refusals), "refreshes under other copies' writes" (pairs #35/#71...), frame ms at matched draws.
- **Pass:** P2 and P4 clean by eye, and ms within ~2 ms of P1 (~40 ms; cap 32 is ~46). Then set `VICTORY_REFRESH_FROM_WRITERS=2`
  in the launcher.
- **If P2 still stretches** (holes (iii) and #2 are left), go to B.

### B (#1 + #2): new live switch `VICTORY_ALIAS_ON_CARD` (`alias_on_card`, 0/1, default 0 = old path)
- **Idea:** once a range of a single-sided reader copy is known to alias a GPU writer's bytes, the CPU never writes it while
  anything is in the air. Every stale refresh of it is a writer->reader card copy in queue order. The writer's buffer holds the GPU
  truth at that point of the queue, so torn or late title memory (#2) never reaches what the card reads. Overlap stays.
- **Steps:**
  1. `ALIASED: Mutex<Vec<(reader_id, from, to, writer_id)>>`, filled in `send_from_writers` next to `card_ahead`
     (`host.rs:9883-9885`). Unlike AHEAD it is not released by fences. An entry is dropped when either copy is let go (`let_go_idle`,
     which runs only with nothing in the air).
  2. `Shadow::update_around` (`shadow.rs:5120`): with the switch on and something in the air (`flying()`, `host.rs:4233`, to be
     made `pub(crate)`), aliased ranges that meet
     `[from,to)` join `busy`, as `held_in` does. No in-place `copy_now`, no `resend_ahead` there.
  3. `refreshes_for_submit` (`host.rs:5448`): with the switch on, add every aliased range that meets a raw refresh **or a front
     span** of the submission. `plan_from_writers`/`card_refs` then serve it from its writer even when no writer flight is in the
     line. A refusal (`NotOnCard::*`) takes the old path for that range, counted.
  4. Nothing in the air (drain, sweep, synchronous submit): the old CPU refresh. Title memory is complete then.
  5. Frame line: `aliased ranges kept off the CPU N, served on the card M (KB), refused R`.
- **Cost:** today 35 card copies, ~150 KB a frame. Expect a few times that, under 0.3 ms of card time. No CPU wait added.
- **Unit tests:**
  - (a) Reader window and writer PC copy; a flight in the air; title memory torn. A front-span refresh of the reader's page leaves
    the aliased bytes and plans a card copy for them.
  - (b) Nothing in the air: a CPU refresh as before.
  - (c) Switch 0: decisions identical to today (the pattern of `from_writers_off_keeps_the_old_decision`).
  - (d) A writer let go: its aliases are gone.
- **In-game proof:** same spot. P1 rfw1/alias0 (stretch), P2 rfw2/alias1, P3 rfw2/alias0, P4 rfw2/alias1, P5 cap 32.
  - **Pass:** P2 and P4 clean; ms within 2 ms of P1; "kept off the CPU" > 0 at 128 and ~0 at drain1; refusals ~0.
  - P3 vs P4 shows whether (iii)/#2 matter beyond mode 2.

## 4. #462 (Vice-Tay / trustno1 50c15a145+2f81d0c85, `VICTORY_WC_NO_BACK`, `MIN_KB=1024`) checked against our code
- **Our analogue exists, and it is inert in the batch6 exe.** `attr_skip` (`perf.rs:715-732`, `allocclass.rs:355-379`) skips
  fetching pieces of GPU-read-only (1) or write-combined (2) title memory. It needs the allocation classes of a **diagnostics**
  build, and batch6 is **lean**. It is checked only in the card-copy fetch (`host.rs:8629`, `9124`), **not** in PC-copy landings
  (`relay_hand_back` `host.rs:6370` -> `land_back`/`relay_merge`). There is no size threshold.
- **Does our copy-back land after the title wrote N+1 there? Yes, it can.** A landing runs whenever the relay gets to it, after the
  card ran the flight, on its own thread (`host.rs:8926`).
  - Protected: bytes where the GPU did not change the copy (`merge_piece` `shadow.rs:1361-1371` keeps the title's byte), and, for
    card copies, title bytes already taken into the CPU side but not on the card yet (`card_merge_relay` skips dirty and later-sent
    runs, `shadow.rs:5974-5980`).
  - Not protected: a title write into title memory after the GPU wrote the byte and before the landing, which **no refresh has
    taken yet**. The landing then puts the older GPU byte over it (`put_changed` compares with `was`, read at landing). The same
    holds for PC copies (`relay_merge`).
  - A title that waits for our fences cannot hit this (fences are set after the landing). A title that relies on frame depth (our
    origin is a clock) can, if it rewrites bytes that shaders wrote.
- **Fit to our stretch:** low as a direct cause. WC memory is CPU-written and GPU-read, and the collision needs bytes that *both*
  wrote. As a speed item it is real: skip fetching and merging large WC ranges. It might cut #2 if the palette writers
  (0x98be7xxxx) are in WC memory: then the landing no longer writes torn palettes into title memory. Checkable with a diagnostics
  exe (`allocclass::kind_at`) or the title's `XMemAlloc` attributes in the log.
- **Verdict:** not the stretch fix. Port only as a speed item, behind its own switch, after #1 is settled.
- Side note, [trustno1 #3524](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3524) (b): our `read_backs` (`host.rs:7516`) lands every texture read-back of a flight, with no
  "a later one in the same flight overwrites it" skip. That is a speed item (texture read-backs, not vertices).

## 5. Open
- The palette reading is from the size (6,416 B) and the stretch class. Confirm with a diagnostics exe: frame capture of the
  dispatch writing 0x98be71460 and the draws reading window #35.
- Mode 2 has no in-game run yet in our tree. Its origin and test history ("cap-512") are not recorded in the notes I read.
- Hole (iii) (mark lifetime = the card copy's own submission, not every later reader) and #2 (live-buffer landing) remain under
  mode 2. Design B covers both. A torn-landing counter (pieces of a PC-copy range that a flight still in the line also declared,
  merged now) would measure #2 directly. It does not exist yet.
- #3: the lane reorder count is low but not zero. A "barrier only" drain level (`drain_limit` without the present settle) would
  separate it cleanly if A and B both fail.
- Drain2 gates only the title's **present**. Title worker threads that write N+1 data before that present are not gated, and the
  console origin would gate them (kit s1.2). Our origin is still a clock. This is a contract gap whatever A and B show.
- #2185 ran its CARD_ALL/WINDOWS_OWN test in its own tree. Whether that tree has from-writers mode 2 is unknown.

## Check (independent)

Checker, 2026-11-30. Read only: same tree, same run log, same launcher; no build, no game. Kit paths in s1 opened and checked by
keyword (own words below, nothing copied).

**Kit (s1).** Holds. `[kit-ref:f1533fe9]` (General differences, resource-destroy bullet): the title fences GPU access
before it frees. `[kit-ref:0238014e]` (map types, ~l.382-389): only the no-overwrite map skips the sync check, and the page
advises double-buffering. `[kit-ref:d9db9f60]` (PeriodInIntervals, Remarks ~l.47/87): the period is the pipeline
depth, 1-4. `[kit-ref:f03dc5b6]` (Remarks ~l.82): the origin wait is the main throttle. `[kit-ref:3f277511]`
describes ordering through fence and flush packets. I did not find a sentence that literally says "list boundaries flush nothing", so
s1.3 is a fair reading, not a quote. Our origin is still a clock: `frame::current()` counts origin waits that ended (`frame.rs:194-197`).

**Log facts the finder did not use (they change the picture):**
- About 17-18 host submissions a frame in every phase (queue line, "host submissions per frame from the line: 17.0"). The oldest held
  mark is 3-5 submissions old, and 2.8-4.5 flights are in the air per wait. Drain1 peaks at **152 lists in the air inside one
  frame, and it is clean**. So s2's "more than a frame in the air, two frames' palette writers overlap" is **wrong**. What matters is
  that the **tail of frame N is still in the air when frame N+1's first submissions are prepared**. Drain1 removes exactly that and
  drain2 does not: under drain2 the title still waits 11.85 ms at every present, yet it stretches.
- "Marks let go by that look": 0.00 in both clean phases, 0.54 (128) and 1.00 (drain2) in the two stretch phases. These are window
  marks that the submission's first fence look would have held, and that the look just before its refreshes released.
- Forced lane runs ("waits not met at a present") are 0.00 in all four phases, and nothing was taken from other queues.

### Verdicts
- **#1, mode-1 holes in single-sided windows: PLAUSIBLE, and it is the surviving top candidate, with corrections.**
  - (i) Confirmed. In mode 1 the writer check and `plan_from_writers` use raw refreshes (`host.rs:5448-5458`, `9698`, via
    `effective_refreshes_with` `5424`, which is mode 2 only). The CPU refreshes front spans (`host.rs:10171-10172`).
    - But `update_around` applies `held_in` to the **whole** span it is given (`shadow.rs:5131-5132`). Every byte under a live mark
      is therefore safe, whether it lies in a raw refresh or a gap.
    - Hole (i) only hurts gap bytes that **no live mark** covers.
  - (ii) Confirmed. `PLANNED_AHEAD` exists only in mode 2 (`host.rs:10167-10170`, `shadow.rs:4661-4665`). The CPU refresh at `10171`
    runs before `send_from_writers` records the new mark (`10224-10226` -> `9884`).
    - The previous reader's mark, if it is still in `AHEAD`, holds these bytes during that gap. So (ii) too only hurts bytes with no
      live mark.
  - (iii) Confirmed. `done` is the fence of the copy's own submission (`host.rs:10226`, `*submitted + 1`). Mode 2 widens it to the
    frame's last submission (`host.rs:10291-10293`, `shadow.rs:3499-3521`). The comment there names the reason: `heap_buffers` does
    not refresh again in later lists of the same frame.
  - Fit:
    - drain1 clean, drain2 stretches: fits. The bytes only collide when frame N's tail is in the air at N+1's start.
    - 64 clean, 128 stretches: fits. At 64 there are 2.4 cap settles a frame (13 ms waiting) against 1.0 at 128, and 0.0 marks held.
    - Flight capture and RELAY_COPY do not help: fits. These are CPU writes into PC memory, not card-copy fetches.
    - Within-frame overlap clean: fits.
  - Not proven: that the bytes the CPU writes in place actually *differ* from what the tail of N reads. With an in-order host
    queue, a mark released after its writer has landed rewrites equal bytes. Only the switch can decide it.
- **#2, torn PC-copy landing as the source: REFUTED as a cause of wrong bytes under frame N.**
  - `relay_merge` does read the live mapping (`shadow.rs:4339-4345`). But on our single in-order host queue, a later flight writes
    that mapping only after every earlier list has finished.
  - So the "torn" title memory can only be *newer* than the landing flight. It matches a moment of console memory, and every lane that
    needs the older bytes is already done.
  - The snapshot takes the torn bytes, and the next flight's merge completes the rest (`shadow.rs:4316-4327`). Title memory ends up
    right.
  - Design B is worth keeping only as the fallback for (iii) and for readers without a refresh, not for #2.
- **#3, lane reorder: REFUTED.**
  - `step_within` runs a queue head only when its title wait is met (`queue/behind.rs:399-403`). That keeps the kit's rule that
    queues are ordered by fences only.
  - Our fences signal at landing, which is later than the console. So a reorder can only delay work past a title fence, never run it
    early.
  - The one path that breaks a wait, a forced run (`behind.rs:405-418`, counted at `833-834`), was 0.00 in every phase.
  - The finder's count ("held behind a present") measures drain1's hold (`drain_limit` `316-343`), which only exists under drain1.
    It is the wrong phase for this question.
- **#4, the heap pass: folded into #1. It is the likely trigger, so it moves up.**
  - `heap_buffers` refreshes every heap-viewed copy once per **origin** (`draw.rs:2734-2741`, keyed to `frame.rs:195`). That is at
    the first bindless list of each frame: 5.7 ms a frame, all views.
  - It is the single big in-place refresh that falls exactly on the frame boundary. Lists after it in the same frame read the windows
    with no refresh of their own, which is the (iii) case.
- **#5 (`Step::Copy` memcpy) and #6 (descriptor/strides): LOW.** #6 would also hit within a frame, and drain1 at 152 lists in the air
  is clean. #5: #2185's CARD_ALL+WINDOWS_OWN still stretched.
- **#462 / attr_skip: agree.** The check is gated on `cfg!(feature = "diagnostics")` (`allocclass.rs:169-172`, `skip_back`
  `367-379`), and it is used only in the card-copy fetch (`host.rs:8629`, `9124`). It is a speed item.

**Missed by the finder:** the regime is "N's tail in the air at N+1's first submission", not "more than a frame in the air" (see the
log facts above). The frame-boundary heap pass is its concrete trigger. There is also a cheap second discriminator that needs no
mode-2 code: `refresh_from_writers 0` + `refresh_waits_writers 1` (live, `modmenu.rs:438`). Every refresh under a writer then waits
for the landing instead of taking a card copy.
- If it is clean at cap 64: the trouble is in the card-copy + mark path (#1).
- If it still stretches: the trouble is a reader without its own refresh (iii / heap pass), and the next step is design B.

**Cheapest deciding test:** one run at the stretch spot, cap 64, drain0, live `refresh_from_writers` 1 -> 2 -> 1 -> 2, 8 s each,
watching by eye.
- Lines: "marks in windows left alone by refreshes" (held should rise in mode 2), "marks let go by that look", and "waited instead".
- Mode 2 clean both times at ~40 ms: #1 is confirmed and the launcher gets `VICTORY_REFRESH_FROM_WRITERS=2`.
- Mode 2 still stretches: run the `refresh_waits_writers 1` phase in the same run, then design B.
