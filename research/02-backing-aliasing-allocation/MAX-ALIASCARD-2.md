# MAX-ALIASCARD-2: redesign after the refute. Card bytes change only in queue order (`VICTORY_QUEUE_STORES`) (2026-11-30)

Read only: tree `W\build-max-wcnoback` (exp/max-wcnoback **a12a061a3**). All file:line below are in that tree, under
`crates\victory-gpu\src\`, unless they name a note. No edits, no cargo, no game, no git.
Notes read: MAX-ALIASCARD-1 (whole, including the refute from l.391), MAX-WCNOBACK-1, MAX-STRETCH-1 (with its check), MAX-DRAIN-1,
STRETCH-CAP-2, WORKBOARD l.936-966, l.1007, l.1311-1327, scout relay `scout-applied\2026-11-29_1820_github-relay.md`.
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]` (paths found through FILES.txt). Docs root
`[kit-docs-root]/` (`KIT\` below). The kit is
paraphrased in my own words. Nothing is copied.

**Line shift from round 1.** host.rs is unchanged in every region round 1 cited (9691, 9828, 9898, 10171, 10226, 10275, 12103).
shadow.rs moved: merge_piece 1361 -> **1365**, back_piece rule 2624-2633 -> **2637**, relay_merge 4328 -> **4413**, card_ahead 4615 ->
**4700**, held_in_with 4651 -> **4736**, resend_ahead 4702 -> **4787**, merge_under_writes 4797 -> **4882**, update_around 5120 -> **5205**,
update_free 5231 -> **5316**, copy_stale 5319 -> **5404**, take_now 5525 -> **5610**, copy_now 5590 -> **5678**, card_merge 5900 -> **5980**.
host.rs Batch::refresh_front 13030 -> **13048**, title_written_at 13006 -> **13018**.

---

## 0. Kit contract (Q1): what the redesign re-checks, and one new item

Round 1's answer stands (MAX-ALIASCARD-1 s1). There is one copy in unified memory. The title protects reuse with its own fences
**and its frame depth**. A title CPU store into GPU-written memory is visible to later GPU work once the title's own sync is done.
The redesign leans on three kit points. I re-checked each:

1. **Frame depth is a reuse guard the title may rely on without any fence.** The period set by `SetFrameIntervalX` bounds how far the
   CPU may run ahead of the GPU. The origin wait hands out a new frame only when the earlier frames have completed, or while they are
   still on schedule (`[kit-ref:d9db9f60]`, Remarks;
   `[kit-ref:f03dc5b6]`, Remarks). So a title store made right after an origin may hit memory that a frame `P-1` back
   read, with no fence of ours in between. That is legal on the console.
2. **Ours breaks that guard.** `frame.rs:335-390` (`wait`) ends every origin wait on a clock tick. Nothing in it looks at the card or at
   our landings. So the title's legal store can reach lists that, on the console, would already have finished.
3. **New item: page-mapping updates are queue work on the console.** `CopyPageMappingsX` is a command-queue method. By default it
   drains the GPU pipeline before it changes the page tables, and it flushes the TLBs after. Only a flag (`NO_HAZARD`) skips the drain
   (`[kit-ref:bce6fe3c]`, Remarks;
   `[kit-ref:9caf5c44]`). Ours applies them on the title's thread at once
   (`queue.rs:1286-1291`, the comment "every earlier submission has run"; `queue\behind.rs:35-37`). That assumption is false while
   lists are in the air. It is a contract gap of the same kind (channel M below).

What follows: **every change to what the card reads must reach the card at the queue position of the title operation that caused it.**
That covers a shader's store, a title CPU store guarded by frame depth, a title GPU copy and a page remap. Round 1 applied this rule
only to writer-shared bytes. The redesign applies it to every store of ours into memory the card is reading.

---

## 1. Round 1: what survives

| round-1 part | status | why |
|---|---|---|
| s1 kit contract, write classes A-I | **kept**, A promoted | the evidence (s2.3) puts the stretch in class A, which round 1 left out of scope |
| s2 inventory of CPU stores into card-read copies | **kept** (lines shifted, see above) | it is now the list of sites Q has to route |
| s2.4 "the pull model leaks" (a)-(c) | **kept** as a diagnosis | (a) is reproducer case (c) |
| s3.1 one home in W for writer-shared bytes | **dropped** as the core | X1: keeping the CPU off owned bytes loses title stores, and X3 shows those bytes are already right under waits |
| s3.3 learning from served pieces | **narrowed** (X1a) | now also cut by W's landing diff. It only bounds the size of the push |
| s3.4 push behind writers, fence-held lists, refusals | **kept** as part P (optional, s2.5) | the only cure for reproducer case (c) |
| s3.5 rule C (CPU keeps off owned bytes) | **dropped** | X1. It is not needed once stores are queue-ordered (s2.5) |
| s3.5 rule T, T1 settle | **dropped** | without a keep-off, nothing has to be handed back. T2's queue-ordered upload is now the normal path (Q) |
| s3.5 "both wrote keeps the title's byte" | **kept** as part L | a port of the synchronous rule at `shadow.rs:2637` into `merge_piece` (`shadow.rs:1365-1375`) |
| s3.6 drops, s3.7 caps, s3.8 interactions | kept where P is built | |
| s4 invariants 2, 3, 7, 8, 9, 10 | kept (I-P1..I-P3, I-Z) | 1, 4, 5 and 6 are rewritten in s3 |
| s5.1 headline reproducer (a)/(b) | **dropped** | X2: it passes on today's code |
| s5.1 cases (c)-(f) | (c) promoted, (e) becomes (h), (d)/(f) kept as unit cases | |
| refute: 64-byte rounding, I1 landing paths, X counter per frame | **kept** | s3 |

---

## 2. The redesign

### 2.1 Core idea
**No CPU store of ours lands in memory the card is reading while a list that may read those bytes is still in the air.** Such a store
goes to the card as a queue-ordered copy, placed ahead of the submission that caused it. Lists in the air keep the bytes they were
prepared with. Lists after them get the new bytes. This is the console's one memory at submission granularity, for **all** bytes,
title-only ones included. Two-sided copies already work this way through SEND_OWN (`host\send.rs:1-20`). Q extends it to single-sided
copies (windows and small PC copies), which today take every store in place.

Three parts, each behind its own switch:
- **Q** (`queue_stores`, live, 0/1/2/alt, default 0): queue-ordered stores into single-sided copies. This is the core.
- **L** (`both_wrote`, live, 0/1, default 0): the relay landing keeps a byte the title stored after the snapshot.
- **P** (`alias_push`, live, 0/1, default 0): the round-1 push behind writers, with X1's fixes. Optional (s2.5).

### 2.2 Q: where it hooks
- **Read stamp per copy.** New `Shadow::read_by: AtomicU64`, a host fence value, and `read_frame: AtomicU64`, a title frame. It is
  set to the submission's fence (`*submitted + 1`) and `frame::current()` for:
  - every copy that a `Step::Refresh` of the submission names (the same walk as `refreshes_of`, `host.rs:5400-5411`);
  - every heap-viewed copy, in every submission that holds a bindless list. Such a list may read any of them, and the heap pass runs
    only once a frame (`draw.rs:2736-2742`).
  - Set in `submit` beside `preparing(this_submission)` (`host.rs:10067`) and the bindless check. Cost: one atomic store per refreshed
    copy, plus one per heap-viewed copy per bindless submission. A frame epoch counter avoids walking all heap-viewed copies (4,100):
    `HEAP_READ_BY` is global, and a copy is heap-viewed through a flag.
- **The decision**, in one place: `Shadow::store_route(from, to) -> InPlace | Queued`, called at the top of `copy_now`
  (`shadow.rs:5678`, the store at `5691`). Every in-place path ends there: `copy`, `take_now`'s single-sided fall-through
  (`5617-5620`), `copy_stale` (`5404`), `update_free` (`5316`), `resend_ahead` (`4787`), `send_copied` for single-sided copies, and the
  destination refreshes after `Step::Copy` (`host.rs:12103-12122`). The rule, with `c = fence.GetCompletedValue()`, taken once per
  submission as `FENCE_FIRST` already is (`host.rs:10033-10038`):
  - level 1: Queued if `read_by > c` **and** `read_frame < frame::current()`, i.e. a reader of an earlier title frame is in the air
    (the class the evidence names, s2.3);
  - level 2: Queued if `read_by > c`, i.e. any reader is in the air (pure queue order; within-frame stores too);
  - otherwise InPlace, which is today's path, byte for byte.
- **Queued store.** The title bytes are copied into the submission's own memory (the allocator that `send::own` uses). Then
  `CopyBufferRegion(copy.buffer, off, own, at, n)` is recorded into one **store list** per submission. It is shaped like
  `send_from_writers`' list (`host.rs:9828-9888`): a UAV barrier first, `COPY_DEST -> COMMON` after. Shared buffers are write-back
  system memory that shaders and copies may write (`host.rs:14973-14980`), and `send_from_writers` already writes into them.
  - The list goes **ahead** of the submission's lists, behind `card_before`'s sends. It is put where the from-writers list goes
    (`host.rs:10220-10226`), before the pull copy, so that a pull over the same bytes still wins (the writer's bytes over title bytes,
    as today).
  - It is held in `FROM_WRITERS_LISTS`-style storage until its fence (`host.rs:5294`, `release_done` 5309).
- **Bookkeeping unchanged.** `copied.pages`, `changed()` (`shadow.rs:4577`), `card_changed`, the journal stamps and the marks are
  updated exactly as for an in-place store. Only the byte movement moves to the queue. So the next `nothing_new` / `copy_stale` decision
  is the same as today's.
- **Our own CPU readers of the mapping** see the old bytes until the store list runs. There are three:
  - the snapshot at `take_snapshots` (`shadow.rs:2306`) for copies with declared writes. It must take the queued bytes, not the
    mapping's, so the store list's entries patch `before` for those ranges;
  - `relay_merge`, which reads the live mapping (`shadow.rs:4424-4432`). That is fine: it runs after the flight, and the store list ran
    ahead of the flight;
  - `merge_under_writes` (`shadow.rs:4882`), a live store into a mapping the flight writes. Under Q it is routed too: a queued store
    under the flight's own writes is ordered ahead of the flight, which is where the title's byte belongs.
- **Rounding.** Queued ranges are rounded out to 64 B inside the copy. The title bytes of the rounded part are equal unless the title
  stored there, and then they belong in it anyway. So a CPU gap store and a card copy never share a line (refute, non-blocking).

### 2.3 X3: why Q would clean what mode 0 + waits did not, and where the evidence points
**What mode 0 + waits does.** `wait_for_other_writers` (`host.rs:9646`, called at `10058`) holds a refresh until the **writers** of
its bytes have landed. Then `refresh_front` / `run_deferred` / `batch.flush` (`host.rs:10171-10186`) store title memory **in place**
into single-sided copies (`copy_now`, `shadow.rs:5691`). That happens while up to the cap of earlier lists are still in the air:
`ExecuteCommandLists` comes later, at `host.rs:10275`. Nothing in that path looks at the **readers** in the air. `from_writers_held`
(`host.rs:5092`) and `held_by` (`4983`) are writer marks. STRETCH-CAP-2 suspect 3 says the same: waits check flights' writes, never
their reads.

**So the round-1 refute is right.** Under waits, writer-shared bytes are already correct when they are stored. B could not change
run 155159.

**Facts that place the stretch in class A** (title-only bytes, stored under the frame-depth guard):
- Fever's frame-event gate (scout relay 2026-11-29_1820, [Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7) comment 7258782856):
  - card depth is 2 frames at **both** caps;
  - gating the title's origin on the card finishing frame N-1 (depth 1) removes the stretch at cap 64;
  - so the title writes something right after its origin that frame N's tail still reads.
- Drain 2 gates only the title's **present** on frame F-1 landed (MAX-DRAIN-1 s2), and it stretches (WORKBOARD l.1312). The title's
  workers start N+1 on the clocked origin, before that present returns (MAX-STRETCH-1 s5). Drain 1 stops all overlap and is clean.
- Mode 0 + waits stretches (155159). The three proven missing waits of STRETCH-CAP-2 were closed in run 163349: stretched, with
  DIFFERS 0.0 KB. Only suspect 3 is left open, and it is class A through single-sided copies.
- Cap 32 is clean at the **same** frame depth. So the channel must become visible to the card when **we prepare a later
  submission**, not at the title's call. The cap only changes how far our preparation runs ahead of the card (at the cap
  victory-submit waits, `relay_wait(WHY_MOST)`, `host.rs:10211`).

**The mechanism by file:line.**
1. The title stores frame N+1 data right after a clocked origin (`frame.rs:335-390`).
2. That is a legal store on the console: frame N-1 is done there, and the console GPU would be past frame N's readers of the slot.
3. victory-submit prepares an N+1 submission. Its refresh of a single-sided copy (window #35, or a small PC copy under
   `CARD_BUFFERS_MIN_KB=64`) goes `refresh_front` (`host.rs:10171-10172`, `Batch::refresh_front` `13048`) -> `update_around`
   (`shadow.rs:5205`) -> `update_free` (`5316`) -> `copy_stale` (`5404`) -> `copy_now`, which stores at `5691`.
4. The store lands in the very buffer that frame N's tail, still in the air, reads.
5. The heap pass makes it wide: every heap-viewed copy, once per origin (`draw.rs:2736-2758`).

**What Q changes.** Q routes step 3 through the queue, ordered after frame N's tail. N's readers keep N's bytes, and N+1's get N+1's.
That is the one thing mode 0 + waits never did.

**Honest limit.** #2185 reported that `CARD_ALL=1 + WINDOWS_OWN=1` still stretched. That makes every copy two-sided, so every store
goes through SEND_OWN's queue order (`shadow.rs:601-613`, `765-771`). If that holds in our tree, the copy channel is not the (only)
carrier. Two facts keep Q first:
- that run was in another tree;
- our tree never ran it: STRETCH-CAP-2 l.52 lists it as untested.

The other channels with the same "visible at our preparation" timing, ranked:
- **S, host descriptor slots.** They are remade in place when a draw of a later submission finds the title's slot changed
  (`descriptor\host.rs:1-6`, `descriptor.rs:1429` `make_waiting`), and so is the strides table in an upload buffer
  (`descriptor\host.rs:325-327`, `3401-3410`).
  - Buffers have no "flip after the upload ran" guard. Textures have one (MAX-STRETCH-1 #6).
  - A slot the title rewrites for N+1 is a wrong view (base or size) for N's lists still in the air. That stretches meshes.
  - Q does not cover S. D3D12 has no queue-ordered descriptor write. The fix would be a per-frame host heap pair (s6, reading 3).
- **M, page remaps at once** (`queue.rs:1286-1291`). The title uses them for texture streaming into its tiled heap, so the bytes are
  texels, not vertices. Low for meshes. It is counted only.
- **A2, late sampling at preparation** (fills, SEND_OWN taking bytes when we prepare, not when the title submitted). This gets
  *worse* at cap 32, where preparation lags, which is the opposite of the facts. Unlikely.

So the one run (s6) measures, at cap 64 with Q off, how many bytes each channel changes **under a reader of an earlier frame**. Then it
turns Q on. If Q is clean, the copy channel was it. If Q stretches and S's count is high, the next design is the heap pair, not more
work on copies.

### 2.4 L: both-wrote on the relay path (case h)
- In `merge_piece` (`shadow.rs:1365-1375`), with `both_wrote` on: `wrote = (n != h) & (t == h)`. That is the synchronous rule of
  `back_piece` (`shadow.rs:2637`, PalmVIDev e0b70476). The relay path is the only one that lacks it.
- A byte that both the card and the title changed keeps the **title's** value, counted F. The reason is the same as in round 1: our
  fences signal after the landing, so a title store made before it did not wait for us. Under frame depth it is the later store.
- A false "title changed" can come from another copy's landing into the same bytes. It is counted apart (F2): the relay knows which
  pieces it landed this round.

### 2.5 P: the push, fixed (optional; only for case c)
- **What is learned** (X1a): only the served pull pieces (`send_from_writers`, `host.rs:9883-9885`) **cut by W's landing diff**. Those
  are the bytes where `relay_merge` saw `now != held` (`shadow.rs:4436-4456`), or `card_merge_relay` for card copies (`6042`). A byte
  is dropped after 8 landings that did not change it. So the 174 MB heap copy's "declared whole" (`host.rs:5468-5470`) no longer makes
  ownership grow.
- **What the CPU does:** nothing different. There is no keep-off (rule C is gone). A refresh of R over learned bytes follows the normal
  marks (`held_in_with`, `shadow.rs:4736`): reason 0 until the push's own submission is done, reason 1 while an older writer is in the
  line. After that it is a store like any other, and with Q on it is queue-ordered.
- **Why X1 cannot happen now.** A title store into learned bytes reaches R and W by the normal refresh (Q) once W's flights have
  landed. A store made while W is in the air is merged by L at W's landing and then refreshed. Nothing is ever kept off, so nothing is
  lost. T2's queue-ordered hand-back *is* Q's store list.
- **Push:** as round 1 s3.4. Behind every part with a `GpuWrite` of W, `CopyBufferRegion` W -> R for learned ∩ declared bytes,
  rounded to 64 B, fence-held. It also leaves a `card_ahead` mark (`shadow.rs:4700`) with `done` = the push's submission, so that the
  next refresh does not take title memory there before W lands.
- **X counter:** reads of R in a part after a newer writer part of the same frame, with no refresh of R in between. If X is ~0 in the
  game, P is not worth building beyond the test.

---

## 3. Invariants (tests must check them)
- **I-Q1 No store under the air.** With `queue_stores` = 2, no CPU store of ours writes a byte of a single-sided copy while
  `read_by > completed`. With 1, the same for `read_frame < current`. Covered sites: `copy_now`, `copy`, `take_now`'s fall-through,
  `copy_stale`, `update_free`, `resend_ahead`, `send_copied`, `merge_under_writes`, the `Step::Copy` destination refreshes.
- **I-Q2 Queue order.** A queued store of submission k is executed after every list of submissions < k and before every list of k.
  Inside k it comes before the pull copy (writer bytes win).
- **I-Q3 Same bytes as today, later.** For every store, the bytes that reach the copy equal what today's in-place store would have
  written, and the bookkeeping (pages, journal stamps, marks, `changed`) is identical. Switch 0 is byte-identical to today.
- **I-Q4 Snapshots see queued bytes.** A copy's `before` snapshot of a declared range holds the queued bytes, not the mapping's older
  ones.
- **I-Q5 Store lists are safe.** Each one is held until its fence and reused only after `release_done`. Source and destination are never
  the same buffer.
- **I-L1 Title's byte wins both-wrote.** With `both_wrote` on, a landing never puts a card byte over a byte the title changed after the
  snapshot. The synchronous path is unchanged.
- **I-P1 Push follows every writer part** (round-1 I2). **I-P2 One-copy reads** (round-1 I3): every GPU read of R in learned bytes
  after a writer part sees W's bytes at that point. **I-P3 No owned byte without card evidence:** every learned byte was changed by
  the card in at least one of the last 8 landings.
- **I-Z Live flips are clean.** Every switch value is read once per submission, from preparation to send. 1 -> 0 leaves no store list
  unreleased and no learned range used.

---

## 4. Reproducer: case (c) + (g) + (h), and why each FAILS on today's code
Harness: integration on the adapter, `shadow.rs:6561` pattern, new `qstore_tests`. The test owns the queue, a gate fence G that holds
reader lists in the air, and readback buffers. Faithful to X2:
- W's flight really in the line: `landing_floor_for_tests` (`host.rs:5011`) set below the writer's number, or a real line entry;
- every reader in a **later submission** than what it races;
- `FENCE_SEEN`/`FENCE_FIRST` taken from the real fence (`host.rs:10033-10038`), never faked.

**(c) Reader without a refresh, after a newer writer** (round-1 (c); the push case)
- **Setup:**
  - single-sided window R over title T;
  - single-sided writer copy W of `[at, +0x1910)`;
  - mode 1 (`REFRESH_FROM_WRITERS=1`).
- **Frame N:**
  - submission s1: list Wn writes v1 into W (declared);
  - submission s2: a refresh of R plans the pull, and R gets v1 with a mark.
- **Frame N+1:**
  - submission s3: list Wn1 writes v2 into W (declared);
  - submission s4: list Rn1 copies R's palette bytes to RB. Its list has **no** `Step::Refresh` of R, as a heap-indexed draw after the
    once-per-frame heap pass would have none.
- **Console:** RB = v2.
- **Today: RB = v1.** Why:
  - the pull exists only for refreshes: `refreshes_for_submit` -> `refreshes_of` (`host.rs:5448-5458`, `5400-5411`) collect
    `Step::Refresh` steps only, and `plan_from_writers` (`9691`) is fed from them;
  - s4 has none, and the heap pass does not run again in frame N+1 after its first bindless list (`draw.rs:2739-2742`);
  - so nothing copies v2 into R, and R keeps s2's v1.
- **Passes only with P.** Mutation: P off -> fails.

**(g) The title's GPU copy into a range a list in the air reads** (class D)
- **Setup:**
  - single-sided window R;
  - submission s1: list Rd copies R's bytes `[x, +256)` to RB1 after `Wait(G, 1)`, so it is in the air;
  - submission s2 (frame N+1): the title's `CopyBufferRegion` (deferred as `Step::Copy(dst = T+x, src = S, 256)`) with v_new in S,
    then a draw step that reads R there (a `Step::Refresh` of R over x).
  - Release G, and read RB1.
- **Console:** RB1 = v_old. The GPU copy is queue-ordered after s1.
- **Today: RB1 = v_new.** Why:
  - at s2's preparation, `run_deferred` does the copy on the CPU (`host.rs:12103-12122`: `copy_mapped` into title memory at `12115`,
    `watch::wrote` at `12117`);
  - `send_copied` (`shadow.rs:1012-1027`) only walks `carded_copies()`, so it does nothing for R;
  - the refresh of R then stores in place through `update_around` -> `update_free` -> `copy_stale` -> `copy_now`
    (`shadow.rs:5205`, `5316`, `5404`, `5691`), under Rd, which is still held by G;
  - no line of that path checks for a reader in the air.
- **Passes with Q** (level 1 if s2 is a later frame; level 2 in any case). Mutation: Q off -> fails.

**(h) Both wrote on the relay path** (class F; round-1 (e))
- **Setup:** single-sided writer copy W with the relay on.
  - s1: list Wn writes byte k := g (snapshot `before[k]` = o, with g != o);
  - after s1's snapshot and before its landing, the title stores T[k] := t (t != o, t != g).
  - Land s1 (`relay_land` -> `relay_merge`).
  - Then s2 refreshes a single-sided reader R over k and a list copies R[k] to RB.
- **Console:** under the frame-depth guard the title's store is the later one, so T[k] = t and RB = t.
- **Today: T[k] = g and RB = g.** Why:
  - `relay_merge` (`shadow.rs:4413`) calls `merge_piece` (`4456`);
  - `merge_piece` sets `wrote = (n != h)` (`1368`) with no title term, so `merged = g` and `put_changed` (`2990`) writes g over t;
  - the synchronous path would have kept t (`shadow.rs:2637`, `(h != o) & (t == o)`);
  - R's next refresh then takes g (`copy_now`, `5691`).
- **Passes with L.** Mutation: L off -> fails.

Unit cases kept from round 1:
- (d) a title store into learned bytes while W is in the air reaches R after the landing, with nothing lost (X1's case; P on);
- (f) a two-sided R: nothing changes under Q, because SEND_OWN already orders it;
- the switch-0 decision trace (pattern of `from_writers_off_keeps_the_old_decision`, `host.rs:6963`);
- existing `relay_tests`, `refresh_tests`, `late_tests`, `card_tests` and `wc_no_back_tests` at Q 0/1/2.

---

## 5. wc_no_back: overlap or complement
- **What it does** (MAX-WCNOBACK-1 s3, `shadow.rs:4091-4110` and `4123-4180`): for **two-sided** title-buffer copies of WC memory of at
  least 1 MiB, nothing is declared, so there is no snapshot, compare, fetch or landing. The copy switches to `keep_stores`.
- **What it refuses:** windows, PC copies, mapped or placed copies, unwatched memory, copies with physical-page views, lazy copies, and
  any copy whose bytes another copy holds (`others_hold`).
- **Overlap with L/P, and so with class F and the landing echo (C):** partial. For a kept copy nothing lands, so its bytes cannot be put
  over a newer title store, and the echo cannot carry them. That makes it "one home on the card" (round 1's idea) for **unshared** big
  WC ranges, and it is exact there. P covers only **shared** ranges, which wc_no_back refuses. So the two are disjoint by construction:
  a complement.
- **Overlap with Q:** none. wc_no_back never touches a single-sided copy, and Q touches only those. Its readers are already
  queue-ordered (SEND_OWN on the card side). The relay landing of a card copy never sends up again (`card_merge_relay`,
  `shadow.rs:6042`, doc 6026-6031), so in our tree the late copy-back cannot put old skinning bytes on the card.
- **Prediction:** wc_no_back alone does **not** remove the stretch in our tree. The tester's "late copy-back = stretch spikes" needs a
  path that sends landed bytes up over a later flight's writes, and ours refuses that. It stays a speed item (fewer compares and
  landings). Its acceptance test (eye: nothing dark or missing; spoils ~0; title-changed ~0) can ride the same run (phase P4 below).
- **Combined:** Q and wc_no_back are independent and can both be on. Q's store lists never target a kept copy (two-sided). A spoil
  (`wc_spoil`) puts the copy back on the declared path, where Q does not act either.

---

## 6. The one game run that decides it
**Exe:** batch 8 (batch7ports + wcnoback + openunlocked) + this branch: Q, L, the counters, and P (or P's X counter alone if P is not
done). Lean build, all switches default 0.

**Launcher:** copy of `Play-max-batch7-flight-nopicked.cmd`, new exe. Set these *inside* the launcher, after the VICTORY_ wipe on line 10:
- `VICTORY_QUEUE_STORES=0`, `VICTORY_BOTH_WROTE=0`, `VICTORY_ALIAS_PUSH=0`, `VICTORY_WC_NO_BACK=0`;
- `VICTORY_LATE_WAIT_LISTS_UNLOCK=1`, `REFRESH_FROM_WRITERS=1`, `PRESENT_DRAIN=0`, `PICKED_WRITES` unset, `FLIGHT_CAPTURE=0`;
- VICTORY_LOG adds `victory_gpu::qstore=info`, `victory_gpu::wcnoback=info` and `victory_gpu::alias=info`. This is the picked.rs lesson:
  a new module's line is invisible without its target.

**Spot:** stretch spot (-2029.14, -5326.99, 5.98), clock 12, warm cache-max-batch5, on foot among NPCs and cars, user's eye. Flips are
live, with 8 s settle after each.

**New frame line** (`victory_gpu::qstore`):
`stores into single-sided copies (queue_stores=x): in place N KB, under readers of an earlier frame E KB (of them changed bytes D KB),
under same-frame readers F KB, queued Q KB in L lists; descriptor slots remade under an earlier frame's lists S (buffer views Sb),
page remaps under lists in the air M pages; both-wrote kept title's B (other landings B2); push P KB, reads after a newer writer with
no refresh X`.

The question rests on **D**: bytes our stores actually changed under a reader of an earlier frame. That is suspect 3's check, with
bindless reads included through the heap stamp.

| phase | cap | queue_stores | both_wrote | wc_no_back | length | question |
|---|---|---|---|---|---|---|
| P1 | 64 | 0 | 0 | 0 | stretch, max 2.5 min (else 256, max 2 min) | control. Read D, S, M, X, B |
| P2 | 64 | 1 | 1 | 0 | 3 min | is the copy channel (plus F) the stretch? |
| P3 | 64 | 2 | 1 | 0 | 2 min, only if P2 stretched | within-frame stores too? |
| P4 | 64 | 0 | 0 | 1 | 2 min | wc_no_back's own claim, plus its acceptance |
| P5 | 64 | 0 | 0 | 0 | must stretch, max 1.5 min; only if P2/P3/P4 was clean | rules out a false clean |
| P6 | 256 | best | 1 | 0 | 2 min, only if P2 or P3 was clean | holds at 256? |
| P7 | 32 | best | 1 | 0 | 30 s | ms baseline |

**Readings:**
1. **P2 clean and P5 stretches, D > 0 in P1, Q > 0 in P2.** The stretch was class A through single-sided copies. Then:
   - keep Q 1, and L;
   - judge the speed: 64 at Q 1 against P1 at matched draws, card wait ~1-2 ms;
   - next default candidate: cap 64 + Q 1.
2. **P2 stretches, P3 clean.** Within-frame stores matter as well. Keep Q 2 if its ms holds.
3. **P2 and P3 stretch, D ~0 and Sb > 0.** The copy channel is not it, and the descriptor channel is the suspect. The next design is a
   per-frame host heap pair: lists of frame F bind heap F mod 2, and changed slots are copied forward when that heap's last frame is
   done. No more work on copies.
4. **P2 and P3 stretch, D ~0, Sb ~0.** Neither channel. Read M, then X and B. If all are ~0, the carrier is a path no counter sees
   (G picked writes, H page aliases). The next exe is the diagnostics capture at the stretched entity.
5. **P4 clean and P5 stretches.** wc_no_back removes it, against s5's prediction. Record the kept spans ("kept" lines) and read why: it
   would mean a landing path of ours does reach the card.

**Stop rule:** create `play-coolfox\STOP-RUN` as soon as the reading is fixed:
- reading 1: P1 stretch, P2 clean for 3 min, P5 stretch, then P7's 30 s;
- readings 3 or 4: at the first stretch in P3;
- at once on anything broken: dark or missing content in P4 (wc_no_back's (a)/(d)), garbage meshes, a crash.

Expected length: 6-10 min.

**Pass for shipping Q:** P2 (or P3) and P6 clean by eye, and ms at 64 within ~1 ms of P1, i.e. most of the -6..-8 ms of cap 64 kept.
If Q costs more than ~1.5 ms, the cost is Q's lists. Then level 1 with a tighter stamp (raw refreshes only, the heap stamp per
heap-viewed copy actually indexed) is the next step.

**Fallback if Q is not built in time:** one relaunch with `VICTORY_CARD_ALL=1 VICTORY_WINDOWS_OWN=1` at cap 64. It has never run in our
tree, costs ~3 GB RAM and needs no code. It answers "copy channel or not" by eye alone, without D.

---

## 7. Effort
- **Q:** read stamps; `store_route`; the store list (from `send_from_writers`' list code); the snapshot patch; the switch; the counter
  line. About 450 lines plus ~250 of tests: (g), I-Q1..Q5, switch-0 trace. About 4-5 agent hours. One `cargo build` + targeted tests
  under BUILD-HOLD.
- **L:** about 20 lines plus case (h). Under an hour.
- **S and M counters:** about 60 lines (descriptor slot remake, page-mapping call). An hour.
- **P:** learning cut by the landing diff, push lists, marks, X counter. About 350 lines plus ~200 of tests ((c), (d)). About 3 agent
  hours. Can follow in a second exe if the X counter (built in the first) is ~0.
- **Total for the deciding exe:** Q + L + counters + P's X counter, about 6 agent hours. P in full is about 9.

---

## Refute 2 (independent) (2026-11-30)

Read in `build-max-wcnoback` (a12a061a3, `crates\victory-gpu\src\`): every file:line the note cites in shadow.rs, host.rs, draw.rs,
frame.rs, queue.rs, queue\behind.rs, descriptor\host.rs, host\send.rs, plus STRETCH-CAP-2 and WORKBOARD l.1000-1012, l.1308-1327.
Kit GDKX 10.0.26100.9661: I re-opened only the page-mapping method page the note adds (FILES.txt path as in s0 item 3). It says the
GPU pipeline is flushed before the page tables change and the TLBs after, as the note paraphrases. s0 items 1-2 are unchanged from
round 1. No edits to code, no cargo, no game, no git. All citations hold at the stated lines, except where noted below.

### What holds
- **X3 reasoning.** `wait_for_other_writers` (host.rs:9646, call 10058) and the marks look only at writers. Frame origins come from a
  clock (frame.rs:335-390). In-place stores at preparation (copy_now 5691) come before `ExecuteCommandLists` (10275). Drain 2,
  fever's gate and 163349 (DIFFERS 0) fit class A, so the note's X3 answer stands.
- **X2.** (c), (g) and (h) each fail on today's code as described. `refreshes_of` collects only `Step::Refresh`. The heap pass runs
  once a frame (draw.rs:2739-2742). `send_copied` walks only `carded_copies()` and is called only with `send::own()`
  (host.rs:12118-12120). `merge_piece` has no title term (shadow.rs:1368).
- **wc_no_back vs Q.** They are disjoint. `wc_keeps` acts in `gpu_writes` (shadow.rs:4105) on two-sided copies, and
  `card_merge_relay` never sends up (6024-6031). The prediction "speed item, not the cure" is fair.
- **M.** `copy_page_mappings` maps at once and its comment assumes every earlier submission has run (queue.rs:1286-1291,
  behind.rs:35-37). That breaks the kit flush semantics. Counting it is right.

### Blocking

**Y1. X1 comes back through the relay reference: under Q the bookkeeping is ahead of the mapping, and the landing of an earlier flight
puts old bytes into title memory.**
- On single-sided copies the relay keeps **one** reference per copy, `before`, shared by every flight in the air. `relay_merge` reads
  the live mapping as `now` and treats `now != held` as a shader write (shadow.rs:4419-4456). `land_back` does the same through
  `land::piece` (6260-6283). The reference is valid only while mapping == reference, except where the card wrote.
- Q moves the byte movement to the queue but keeps the bookkeeping immediate (I-Q3). It also patches `before` with the queued bytes
  (I-Q4). And it routes `merge_under_writes`, whose single-sided branch writes the mapping **and** `held` together, under the lock, for
  exactly this reason (shadow.rs:5150-5160, doc 4866-4877).
- Failure: at cap 64, flight j (an earlier frame, which declared window range X) is in the air. Submission k queues title byte t into
  X: the merge under writes or the snapshot patch, so `held` = t. j's fence comes first. j lands **before** k's store list runs on the
  card (lists j+1..k-1 are still ahead of it). Then `now` = the old byte o and `held` = t. The relay reads o as a shader write, so
  `put_changed` writes o into **title memory** and sets `held` = o. The title's store is lost: title memory goes back under the title,
  the e0b70476 crash class. When k's list runs, the next landing reads t as a card write and puts it over any newer store t2. So stores
  are lost twice.
- If the patch is left out instead, k's own landing reads the queued t as a shader write and puts it over a newer title store t2. That
  is lost too.
- Exposure: the single-sided 4 MiB windows with declared GPU writes are exactly the stretch suspects (MAX-STRETCH-1). So this is the
  main case, not an edge.
- The three snapshot takers also read the mapping, and the note names only one of them (2306). The other two are `writing()`'s
  `keeps()` piece path (4243-4270, whose `kept` flags assume mapping == reference) and its plain path (4285-4293).
- **Fix (with precedent):** a per-copy **queued overlay** {range, bytes, store-list fence}, dropped once that fence is reached.
  - Every single-sided landing (`relay_merge`, `land_back`/`land::piece`, sync `back_piece`) treats a byte with an un-run queued store
    as "the card did not write it" and as the queued value. This is the rule `card_merge_relay` already applies to two-sided copies
    (shadow.rs:6033-6040, "title bytes the card had not received when the fetch ran").
  - All three snapshot paths take the overlay's bytes.
  - Add test (i): j declares X and is held in the air by G1; k queues t into X and is held by G2; release G1 and land j. Title memory
    must still hold t. Then release G2 and land k, after a title store t2. Title memory must hold t2. On the note's design as written,
    (i) fails.

**Y2. Level 1's frame test cannot see its target class.**
- `read_frame` and the store test both use `frame::current()` at **preparation** (frame.rs:195, a global count of origin waits).
  Preparation runs on `victory-submit` (behind.rs:1059-1068), up to 64 title submissions and one present behind the title (behind.rs
  `runs_most` 999-1004, `frames_most` 1006-1011). Line entries carry no title frame (no frame field in queue\behind.rs or queue.rs).
- Failure: frame N's tail is prepared after the title's origin N+1, so it is stamped N+1. The class-A store prepared next also sees
  N+1, so `read_frame < current` is false and the store goes InPlace. That is the very case of s2.3. P2 (level 1) can then stretch for
  this reason, and reading 2 ("within-frame stores matter") would be misread.
- **Fix:** stamp each line entry with `frame::current()` at the title's submit call (queue::behind). Use that frame both for
  `read_frame` and for the frame of the preparing submission. Or drop level 1 from the deciding run and run P2 at level 2.

**Y3. `store_route` at the top of `copy_now` does not cover the sites I-Q1 lists.**
- The single-sided branch of `merge_page_under_writes` stores with its own `copy_nonoverlapping` (shadow.rs:5157).
- The sync landing `back_piece` writes `*h = merged` into the mapping (2638-2639, called from 4355-4366).
- Neither passes through `copy_now`. With Y1's overlay in place they must be routed or counted at their own lines. Without it, they
  must stay in place.

### Sequencing (CLAUDE.md rules 2-3; not a code defect, but it decides whether to build)
- `VICTORY_CARD_ALL=1 VICTORY_WINDOWS_OWN=1` is Q level 2 already built: every copy becomes two-sided, and every store goes up in queue
  order through SEND_OWN (host\send.rs:1-20, shadow.rs:758-768). It has never run in our tree (STRETCH-CAP-2 suspect 3), so it is not a
  judged config.
- If it stretches here, Q cannot clean either, since it adds no ordering SEND_OWN lacks, and about 6 agent hours are saved. The next
  step is then S (descriptor slots and the strides table written in place, descriptor\host.rs:3400-3410), not copies.
- wc_no_back is already in a12a061a3, untested. So one zero-code run on the a12a061a3 exe answers both questions:
  - cap 64 control (must stretch);
  - wc_no_back 1 (live);
  - relaunch with CARD_ALL=1 WINDOWS_OWN=1 at cap 64;
  - STOP-RUN when answered.
- Build Q (with Y1-Y3 fixed) only if that relaunch is clean, as the low-RAM form, with D measured.

### Risks (non-blocking)
- **L false "title changed".** `t != held` is also true for title stores made **before** j's submission that no refresh had yet put
  into the copy. On the console the shader's byte won there. Gate L's title term with the watch journal: the page was written after
  j's asking number. Also specify `held` for both-wrote bytes, set to `now`, so the next landing does not detect them again. Count the
  ungated hits apart from F.
- **Volume and memory.** `copy_now` copies whole ranges and pages blindly (5691), not changed words. With a global heap stamp,
  nearly every store is queued at cap 64. Queued bytes go system to system over PCIe twice. The `send::own` allocator has no stated
  fallback when it runs out (settle, then in place, counted). Put "would queue Q KB" in P1's line, so the cost is known before P2.
- **Missing core case.** Add a plain title CPU store + `Step::Refresh` under an earlier frame's held reader (no `Step::Copy`). That is
  s2.3's main path. (g) reaches the same `copy_now` only through the CPU-done copy, which happens 0-1 times a frame.
- **mod4** was clean at 512 with a clock and the same one-sided in-place stores (STRETCH-CAP-2 suspect 3, AGAINST). The note does not
  explain it. Either it differs in preparation (async submit, heap pass), or the copy channel is not the carrier. Name the difference
  or treat it as evidence for S.
- **D's cost.** "Bytes actually changed" needs a compare of title memory against the mapping before each store. Count it in P1's ms,
  or sample it.

### Verdict: REDESIGN
Q's core is sound, and the X2 and X3 answers stand. But as written, Q loses title stores through the shared relay reference (Y1),
level 1 is blind to its target (Y2), and the one hook misses two store sites (Y3). Fix Y1 with an overlay modelled on
`card_merge_relay`, Y2 with a title-frame stamp, and Y3 by routing or counting at those lines. First run the zero-code CARD_ALL=1 +
WINDOWS_OWN=1 relaunch, with wc_no_back live on the existing exe. Then BUILD only if that relaunch is clean.
