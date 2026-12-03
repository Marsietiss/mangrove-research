# S2-CAPTURE-REFUTE-A: independent refute of ZEROCOPY-S2-CAPTURE-1 (lens A: contract + data loss)

Documents only: no build, no run, no cargo, no commit, no push, no subagent. Not the
author. Read 2026-12-02 09:4x.

## What was read

- W\ZEROCOPY-S2-CAPTURE-1.md (the design), ZEROCOPY-ADAPTIVE-1.md (S2 in the strategy
  table), ZEROCOPY-PB-CONTRACT.md, build-substrate-wire\docs\contracts\zero-copy.md,
  CARD-CANARY-1.md, ZEROCOPY-EPOCH-1.md, ZEROCOPY-TRIM-1.md, ZEROCOPY-OWNERSHIP-ROADMAP.md.
- Code in the working tree of `build-substrate-wire`: HEAD f3ba29f09 (docs/contracts)
  PLUS uncommitted work in host.rs (+5/-2) and shadow.rs (+491, the RING-PUTBACK
  GPU_RO_LEAVES fix and its tests, not mine). Line numbers below are the working tree's,
  not the graph snapshot's. The tree was not edited.
- graphify-code: docs/graph/src-current (21246 nodes, snapshot of c651a290e, older than
  this tree); used for symbol discovery, then the lines were read in the worktree.
  graphify-kit: used to reach the frame-scheduling and present pages behind GX-A21/GX-A31
  (own words only; no kit text copied). graphify-notes: used; it holds S2-BUILD-1 (an
  OLDER "S2" = the per-run L0 heap) and EPOCH-1-REFUTE-A/B, TRIM-1-REFUTE-A/B.
- Exa: NOT CONNECTED in this session. No web fact was needed for a contract and data-loss
  read; every claim below is CODE, KIT (own words, via the contract files), MEASURED
  (our notes/runs) or GUESS, and is labelled.

Numbering: the design cites PB-23 for the flight-snapshot rule. That is PB-23 in
W\ZEROCOPY-PB-CONTRACT.md and PB-18 in build-substrate-wire\docs\contracts\zero-copy.md.
This note keeps the design's PB-23 and says so.

## VERDICT: DO NOT BUILD

S2 is not a guarantee and cannot be made one on this host without becoming S5
(serialize/stall). With the guarantee removed it is a live read plus a GPU copy, a fence
and VRAM, with a detector that cannot be sound without the very snapshot it is meant to
replace. Its unique saving is the ~0.42-0.49 ms send copy (MEASURED, REFUTE-B cost
anchor); the trim it says it enables is already subsumed by the shipped default
(MEASURED + CODE, ZEROCOPY-TRIM-1 settlement). Net is ~0 or negative, and the failure mode
is the road quilt. The only measurement I would accept is a sampled counter taken from
the shadow's CPU side at the submit call, and that measurement belongs to the GX-A21
honest-origin design, not to this one.

## P0

### P0-1. "Capture executes before the title's next ring write" is not guaranteeable on a deferred host. It is a bet.

What the design offers as the ordering is a copy queue with priority. A queue priority
orders GPU work against GPU work. The title's next write is a CPU store by a title thread
(CODE: the L0 run is GPU read-only by the title's protection, so its dirty bytes are the
title's CPU stores; shadow.rs:8182-8199). No queue, fence, priority or submit point on our
side orders a CPU store by another process. KIT: CP-A2 says the read moment of a command
is at execution and is a rule only at the submit call; CP-A25 says a title write after the
submit call is "the title's race, with no promised outcome"; GX-A31(b) is SILENT on
whether frame events alone license a title to overwrite per-frame CPU-written memory an
earlier frame's lists read. The console keeps the shape only through GX-A21 (a signalled
origin implies the earlier frame presented and flipped); our host does not implement that:
CODE, `throttle::frame_wait` returns at once for level 0 (default), so origin/flip are
clock ticks (throttle.rs:610-624). So the title runs ahead of our flights.

Two things could order the capture ahead of the write. (a) Block the title's stores
until the capture's fence: impossible for this path, because L0 needs private
PAGE_READWRITE memory (CODE: inplace::private_whole requires MEM_COMMIT, MEM_PRIVATE,
PAGE_READWRITE, inplace.rs:727-742; PB-13 has prepare_for_l0_dma restore RW and block RO
promotion), and the write watch cannot stand in: it is asked once at open and never
reset, and opening the heap itself names every page (CODE: inplace.rs:759-793; MEASURED
in that comment), so a later write is indistinguishable from the open's own pages.
(b) Wait on the capture fence before returning to the title: that is S5, a per-frame
stall, and S2-CAPTURE-1 does not price it (its cost line says "priority ... small").

Worse, the window can already be shut when the capture is SUBMITTED. The capture is
submitted at prepare/record (design, Mechanism). The title's submit call for frame N is
before that, so frame N's writes are in (CP-A25, good), but frame N+1's CPU writes can
start while our worker is still preparing N: the host's CPU prep is 22-25 ms/frame
(PROJECT), the frame is ~43 ms, and the title is not held back (throttle 0, above). A
slot the title rewrites at the start of N+1 is rewritten before our prepare of N reaches
its capture. Promptness then buys nothing; the read is late no matter how fast the copy
queue is. GUESS on the exact per-slot pattern (see "did not check"), but the observed road
quilt under live L0 is the evidence that the window does close in game, and the board's
PB-23 cause lead already names the title running ahead as the likely cause (MEASURED
symptom, CODE mechanism).

Concrete sequence: title submits N; worker picks N up and begins its prepare; title
starts building N+1 and stores the new epoch into ring slot S; the design submits the
capture of S now (or a few hundred microseconds earlier or later; the order is not
controlled); the copy executes and reads N+1's bytes; the consuming flight N reads the
scratch; the material is wrong. The canary in the must-fail can be made to fail, but the
production path has no gate that would stop this frame.

Smallest fix: do not build. Route mutable ring sources to the snapshot (S3) and put the
effort into GX-A21 honest origin (ZEROCOPY-GX21-FAITHFUL-ORIGIN-1, already designed, test
contract_cp_02b). If a build is insisted on, it must be conditioned on a proven-empty
window and fail closed to S3 AT PREPARE, before the flight exists; that pays the S3 copy
anyway, so there is no value left.

Is S2 "just live-read with extra steps"? Not exactly. It does move the read earlier than
the consuming submission's execution. But the window it uses is created by the title's
pacing, not by the capture, so for correctness it is the same class as live L0, and for
cost it is strictly more GPU work (P0-2 in VALUE below). The design's sentence "The
earlier PB-23 failure was the CONSUMING copy executing late" also misplaces the fault:
CARD-CANARY-1 test 2 pins the violation to the SOURCE being rewritten between record and
execute, whichever copy is late. Aiming at the consumer's lateness suggests the wrong fix;
the source read time is what must be ordered.

### P0-2. Demotion on mismatch cannot be lossless: the record-time bytes are gone.

"A mismatch demotes that region to S3 (CPU snapshot)" and the must-fail "a mismatch
demotes to S3 and the road stays clean" both assume the S3 bytes can be produced after
the mismatch is known. They cannot. The epoch's bytes exist only in live title memory;
once the title rewrites the ring (which is what a mismatch proves), the record-time bytes
are unrecoverable. At the capture fence you learn the frame is wrong; you cannot rebuild
it. To demote safely you must either (a) have taken the CPU snapshot at record, which is
exactly the copy S2 exists to avoid, or (b) refuse and rebuild the submission, a stall and
a redraw (S5), or (c) drop the frame. None is the design's "no loss, just the CPU copy".
This also contradicts the design's own epoch model: a demotion is a statement about the
FUTURE of a region, so the frame in which the mismatch is found is already consumed.

Smallest fix: delete the demotion claim as written; state that any mismatch is fatal to
that frame and that S2 therefore requires the S3 snapshot for every captured run. That
ends S2.

### P0-3. The detector is unsound as designed: a live sample can be corrupted identically.

"Compare scratch bytes vs title-at-record (canary / sampled in-game)". A CPU read at
record is a live read, not a snapshot. If the title stores the next epoch after the submit
call but before the sample, the sample and the scratch both hold the newer bytes, the
comparison passes, and the flight is wrong (false negative). This is not a corner: the
window's closing is exactly a write landing before our read. The only sound reference is
the shadow's CPU side as captured at the submit call (the refresh's bytes in `data`), and
even that is a single buffer that the next refresh overwrites (the one-buffer problem
VICTORY_SEND_OWN exists to solve), so it must be copied out per flight (bytes, not
samples, to be sound), which is S3 again. The write watch cannot close the gap either:
asked once at open, never reset (CODE inplace.rs:759-793). A sampled detector has false
negatives by construction, and the design calls it fail-closed.

Smallest fix: if a detector is built, sample from the shadow's CPU side at the submit
call, key it per flight, and label it sampled with the known false-negative class. Never
call it fail-closed and never use it to license the production route.

There is a second, data-loss-shaped failure here that is not only an epoch mix: a capture
reading title memory while a title thread stores into the same cache line can see a torn
value (a structure half old, half new). The console does not have this (the GPU reads after
the writes, CP-A25); LD-A15 is SILENT on CPU/GPU races on the same byte. The canary only
catches bytes it samples.

### P0-4. Contract: the design tries to keep PB-23 by latency; PB-23 is kept only by origin honesty or by freezing the source.

PB-23 (W file; PB-18 in the repo contract) is a HOST rule, stricter than the console: the
console does not version memory for an older list (LD-A1, one copy). Its impossibility
clause is explicit: no mechanism lets the title overwrite a live ring while a delayed GPU
copy reads previous contents. S2 is an attempt to make the copy not delayed. What it can
do is shorten the delay, not establish the ordering. The contract route is GX-A21 as
written (origin N+P only after N presented and flipped), which creates the window; the
pacing route was reopened on the board at 10:0x (cost ~8-9 ms with the gate, vs 0.45 ms
for the copy). A design that keeps PB-23 for the mutable ring on a deferred host without
either the origin or a stall is claiming more than CP-A2/CP-A25/GX-A31 support. Label:
KIT/SILENT as above; the impossibility is THEIRS (Prologue) and our CARD-CANARY, as the
repo contract records.

## P0/P1: VALUE (why this is not worth a build even if the ordering were somehow given)

- "The trim applies to the SCRATCH ... no CPU copy AND no GPU-write machinery for the
  ring" is not new value. For a GPU-RO piece the shipped default already leaves it on the
  card: memclass::leaves(ReadOnly, GPU_RO) = true, so unified_back=1/ro declares no
  fetch/land for it (CODE; MEASURED settlement in ZEROCOPY-TRIM-1 "PARK"). The trim the
  design says it enables is exactly the parked one; under UNIFIED_BACK=0 (the user's
  head-fix config) the fix is the declare-level GPU_RO_LEAVES skip being built now, not a
  scratch. So S2's only unique saving is the send copy, 0.42-0.49 ms (MEASURED, REFUTE-B
  cost anchor), and REFUTE-B already concluded that the epoch fix is a WASH for L0 and
  that the trim carried the value (and that trim is parked).
- S2 adds, per frame: a capture submit (or 128 of them, see P1-4), a capture fence, a
  cross-queue wait before the second copy, a second GPU copy, and 54-108 MB VRAM. The
  design prices only "capture queue priority / a extra submit+ fence (small)". The second
  copy is omitted entirely, and on a GPU-bound scene it is not free.
- The design's "must measure" metric is the wrong quantity. "Capture submit->execute
  latency < title ring rewrite interval" does not bound the failure: if the title's write
  happened before the capture's submit, the capture is late at any latency. The right
  metric is the time from the title's SUBMIT CALL to the capture's execution, against the
  title's frame period minus its lead. Also "the title rewrites the ring ~once/frame
  (~43 ms)" is an assumption: the count run (085042) shows one 27 MiB GPU-RO per-run heap
  with 3.5-3.9 MB/frame direct, so the average slot reuse interval is longer than a frame,
  but the road quilt says some slots are reused inside the window (GUESS on the per-slot
  pattern; not measured).

## P1

### P1-1. Scratch lifetime has two fences; the capture fence is not the consuming fence.

The design names the CONSUMING fence, which is right, but the natural implementation is
to give the scratch back when the capture's own fence signals (it is the fence the
implementation holds), and that is early. The consuming submission can be behind a frame
of relay and a queue of lists. A pool that hands out on the capture fence corrupts a live
flight silently. Also, the scratch must survive a demotion or a fallback of its
submission. Smallest fix: one pool, the `send::SPARE` discipline exactly (CODE send.rs:
150-154 pooled, 183-190 give_back; the test `a_flights_snapshot_is_in_no_pool_until_its_fence`
send.rs:793-827), keyed to the consuming submission's fence, with a must-fail that a
scratch held by a live flight is never handed out.

### P1-2. The let-go accounting does not see a capture; the heap can be dropped under it.

`l0_dma_let_go` marks the heap gone, waits L0_IN_LAYOUT to 0, samples the target and
waits for the card (CODE shadow.rs:1674-1725). The target is the host's submissions
(`crate::host::submissions()`, `queue::queued()`). A capture submitted on a separate copy
queue with its own fence is not in that count unless it is wired in. A run that goes back
to views while a capture is in flight would then drop the heap under the copy: error 87
at best, a read of released private memory at worst. Smallest fix: the capture takes the
same layout hold (L0_IN_LAYOUT) and its fence is part of the let-go target, or the heap
stays until the capture fence; add a must-fail that a let-go during a capture waits.

### P1-3. "The consumer reads the SCRATCH (card->card or bound)": the draw cannot be bound to it.

A draw binds the title buffer's GPU VA. The scratch is a different resource at a
different VA. The only workable form is capture(title -> scratch) then
copy(scratch -> shadow.buffer) on the frame queue, so the up-copy still happens, now
from the scratch, and the draw reads the buffer as today. That is the second GPU copy
P0/VALUE mentions. Smallest fix: state the two copies and the second copy's queue, state
and ordering; drop "bound".

### P1-4. Capture granularity is unspecified: per run (128 copies/frame) or per ring span (27 MiB/frame).

The count run shows ~128 direct runs and 3.5-3.9 MB/frame in ONE 27 MiB ring. A
per-span capture is ~7x the dirty bytes and 27 MiB of scratch per flight; a per-run
capture is ~128 capture commands and 128 fence waits per frame. The design says "ring
span". Say which, and price both the GPU bytes and the command count.

### P1-5. The "GPU-RO/CPU-owned" scratch must not be created with the title's GPU read-only protection.

A GPU copy that writes GPU read-only memory is a documented memory violation whose
outcome is not promised (MEM-A30, LD-A12). The scratch is ours and the capture writes it;
create it as an ordinary copy-dest/copy-source buffer. The trim is legal for it because
no shader writes it and the CPU never reads it, but that is "GPU-not-shader-written,
never CPU-read", not the title's GPU-RO protection. Say that, or the first implementer
may set the protection from the name and make the capture itself a violation.

### P1-6. The capture queue: the existing HIGH-priority COPY queue is the relay fetch's, and it is used with a CPU wait.

CODE: `make_relay_fetch` creates a COPY queue at D3D12_COMMAND_QUEUE_PRIORITY_HIGH
(host.rs:9988-9996) and the fetch runs with Signal, SetEventOnCompletion and
WaitForSingleObject on the CPU (host.rs:10710-10716). A capture sharing that queue can be
ordered behind a fetch that waits on an older flight, which is the opposite of prompt;
and a CPU wait for the capture's fence on the submitting thread is a per-frame stall.
Smallest fix: a queue of its own, and the frame queue waits on the capture's fence with a
GPU-side wait before the second copy.

## P2

- Locks: `card_l0_dma()` takes `L0Dma::slot` (shadow.rs:8086-8090). Allocate the scratch
  before that lock and never hold the pool lock across it. A pool -> slot path while
  `l0_dma_let_go` (slot -> wait) or a landing holds something else would be a new cycle;
  the contracts' proven order is GUARDS -> VIEWS (PB-9), and this is a new leaf that must
  not be inserted between them. Keep it a leaf.
- Naming: `CardPlan::capture` is the compare's capture gear (host.rs:3622) and
  `flight::capture_bind/clear` is the compare's (host.rs:9700-9706); "S2" already names
  the per-run L0 heap build (S2-BUILD-1.md). Use distinct names (e.g. `epoch_capture`,
  `l0_freeze`) or the integration will read the wrong switch.
- Demotion counters: a mismatch per frame x 128 runs is a log storm. One sticky
  demotion per (source, generation) and a counter; re-prove only on a new generation.
- The design calls the scratch "epoch-frozen" while the only thing that freezes it is
  the capture's timing. "Epoch-frozen" should be reserved for the S3 snapshot; S2's
  scratch is "epoch-assumed", and the prose should not let the two blur.

## The five questions, answered

1. Guaranteeable? No. Only probabilistic on a deferred host. What orders the capture
   ahead of the next write: nothing on the CPU side. A priority queue orders GPU work.
   The alternatives are a title-store block (impossible for L0: private RW, no usable
   watch) or a fence wait (S5, not priced). The window can be shut before the capture is
   even submitted, because the title runs ahead (throttle 0, prep 22-25 ms vs frame 43
   ms). So S2 is live-read plus a copy and a bet, not a guarantee; it narrows the window,
   it does not create it.
2. Scratch lifetime: two fences, and the capture fence is not the consuming fence; the
   natural early give-back and the let-go blind spot are both concrete. Fix: the send
   pool discipline keyed to the consuming fence, and the capture counted in L0_IN_LAYOUT
   and the let-go target.
3. The consumer card->card: yes, it reintroduces a GPU copy, and the draw cannot be
   "bound" to the scratch. The return-path trim it claims is already subsumed by
   unified_back=1/ro for GPU-RO pieces (PARK). The scratch is legal to trim because it is
   ours, but it must be an ordinary buffer, not GPU-RO-protected (MEM-A30/LD-A12).
4. Detection: unsound as designed. A live sample can be corrupted identically (false
   pass); the shadow CPU side is one buffer overwritten by the next refresh; the write
   watch asks once and never resets; a sound reference costs the S3 copy. title-at-record
   is a valid idea only if it is the shadow CPU side captured at the submit call, and
   even then it is a detector with false negatives, not a gate. Demotion cannot be
   lossless (P0-2).
5. Lock order / queue ordering: the pool mutex must be a leaf taken before the L0 slot;
   the relay's HIGH-priority COPY queue is occupied by fetch waits, so "dedicated" means
   a new queue; the frame queue needs a GPU-side wait on the capture fence before the
   second copy; the capture must be in the let-go accounting; names collide with
   CardPlan::capture / flight::capture_* and with the older S2.

## What I could not break

- The copy primitive: a CopyBufferRegion from the L0 heap is byte exact on this card
  (MEASURED, CARD-CANARY-1 test 1: 200,704 bytes, 0 mismatches, off = 16 MiB and 0; the
  old offset formula is out of range 3/3; a one-page shift differs). A capture copy would
  read the right bytes at the moment it executes.
- The snapshot pool discipline: the existing `send::SPARE` and its test prove one hand-out
  and no refresh under a live flight (CODE + TEST). A scratch pool copying it is sound.
- Off-path byte identity: a switch-gated build with off = the old path is implementable;
  nothing in my read makes it hard.
- The design's instinct that the consumer must not read live title memory is right; it is
  the ordering that fails, not that sentence.
- That S2 narrows the window: I could not break that. I could break that narrowing is a
  guarantee.

## What I did not check

- No run, no build, no cargo, no game. The capture-before-reuse rate, the title's lead,
  and the per-slot rewrite interval are NOT measured.
- The driver behaviour of a COPY queue reading a placed heap over private title memory is
  not tested; CARD-CANARY used a DIRECT queue (inplace.rs Rig::new, line 829). The
  byte-exactness result does not automatically extend to the copy-queue path (GUESS).
- The cost of a capture submit + fence + cross-queue wait on this host (no measurement);
  the GPU copy's cost (bandwidth is small, the state/queue plumbing is unmeasured).
- WC_BAR as an S2 analogue (not claimed by the design; not checked).
- The GX-A21 origin design's own cost and effect (read only as the competing route).
- The uncommitted host.rs/shadow.rs work in the tree is not mine and was not reviewed
  here; it shifts line numbers but not the paths cited.

## Smallest fix, in one line

Park S2; route mutable ring sources to the S3 snapshot; if a number is wanted, take a
sampled reference from the shadow's CPU side at the submit call and count mismatches at
the flight's own fence (sampled, not fail-closed), and attribute that measurement to the
GX-A21 honest-origin design, which is the only mechanism here that can create the window.