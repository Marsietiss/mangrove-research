# S6-COW-REFUTE-A: independent refute of ZEROCOPY-S6-COW-1 (lens A: contract and data loss)

Date 2026-12-02. Reviewer not the author. Documents only: no build, no cargo, no test, no game,
no commit, no push, no subagent.

Scope: `work\ZEROCOPY-S6-COW-1.md` (read in full), `L0-PROMPT-REVIEW-1.md`, `ZEROCOPY-EPOCH-1.md`,
`build-substrate-wire\docs\contracts\zero-copy.md` (PB-18 and neighbours), and the code in
`build-substrate-wire` (worktree state: dad541dc5 plus the UNCOMMITTED work-68 delta; that delta
was not read for this review, but it lives in shadow.rs and host.rs, so shadow.rs line numbers are
the worktree's and may be off from dad541dc5):

- `crates/victory-hle/src/modules/xmem/lowprivate.rs` (make, back, clear, remap, PAGES_AT, GATE)
- `crates/victory-hle/src/modules/xmem.rs` (Physical, PHYSICAL, map, XMemMapPhysicalPages, write_physical)
- `crates/victory-gpu/src/watch.rs` (VEH on_write, came_back, guard, prepare_for_l0_dma, is_view)
- `crates/victory-gpu/src/shadow.rs` (L0Dma, l0_dma_let_go, l0_source_offset, card_l0_dma, copied_buffer)
- `crates/victory-gpu/src/inplace.rs` (place_part, private_whole, write_watch_probe, its WARP tests)
- `crates/victory-gpu/src/host/send.rs` (Own::record, the direct CopyBufferRegion, L0_IN_LAYOUT)

Sources, in the order the standing rules ask:
- graphify-code (docs/graph/src-current, 21246 nodes, snapshot c651a290e, older than this tree):
  two queries (the L0 heap/record path; lowprivate make/back and the heap-open refusal). Used to
  find the call structure and the WARP tests; every cited line was then read in the worktree.
- graphify-kit ([kit-dir:29a184b6]): one query. It confirms the guest page-mapping doc
  exists and has no bearing on a HOST protection fault; the kit is SILENT on the mechanism, so no
  kit rule is quoted and none decides this design. No kit text copied.
- graphify-notes: one query; found the EPOCH-1 refutes and the S6/S2 history. The named notes were
  then read in full.
- Exa: NOT CONNECTED in this session. No web fact was needed: the decisive facts are in-tree code,
  our measured L0 numbers, and the design's own gate.

Labels: CODE = read in this worktree; MEASURED = our notes and runs, quoted; KIT = our contract
notes, own words; GUESS = not known; THEIRS = external prior, not verified here.

## VERDICT: DO NOT BUILD

The design cannot execute its own three load-bearing steps on this substrate (`P0-1`, `P0-2`), the
cost rationale is unprovable at the granularity the copy reads and the design's own gate is
already triggered by the measured L0 numbers (`P0-3`). The count stage does not save it: the
count answers a question (write coverage) that cannot license the seed skip even if it were
clean, because the watch answers pages and the copy reads bytes. This is a HOST-LIMIT dead end,
not a contract dead end (the kit is silent); worth recording that distinction.

## P0

### P0-1. The guard and the remap cannot be done while the L0 heap stands, and the heap must stand for flight N. Error 87.

CODE: `make()` creates a private run with `VirtualAlloc2(... MEM_REPLACE_PLACEHOLDER |
MEM_WRITE_WATCH, PAGE_READWRITE)` (lowprivate.rs:417-427). The L0 heap is opened on that run
(inplace.rs:120-131), and `private_whole` requires the span to be MEM_PRIVATE, MEM_COMMIT,
PAGE_READWRITE and ONE region covering the span (inplace.rs:732-742). A buffer is then placed in
the heap.

CODE: while that heap stands, the runtime's protect and release of the pages fail with error 87.
Stated twice: where the L0 slot is declared ("a heap open on the pages makes the runtime's
protect/release fail, error 87", shadow.rs:1116-1122) and where `back()` orders its work
("while it stands, VirtualProtect/VirtualFree fail (error 87)", shadow.rs:1730-1737; see also
lowprivate.rs:268-272). MEASURED half: the WARP test pins the release: `VirtualFree(MEM_RELEASE |
MEM_PRESERVE_PLACEHOLDER)` under a standing heap returns 0 with error 87 (inplace.rs:2650-2658,
"the heap lets go" after `drop(placed)`). The protect half is comment-only; it was not run here
(label CODE, not MEASURED).

Consequence, concrete sequence:
1. Flight N's copy is recorded against the heap (send.rs:930-938).
2. The design now marks the span read-only. This is a `VirtualProtect` on a private run under a
   standing L0 heap: refused 87 (CODE above). The guard cannot be installed at the point the
   design needs it.
3. To install it you must first `l0_dma_let_go` (shadow.rs:1758-1841): mark the heap gone, wait
   for `L0_IN_LAYOUT` to 0, then wait for FINISHED to `started + queued`, up to 5 s. That is
   precisely the serialization PB-23 is about; and once it returns, flight N has retired, so the
   bytes no longer need protecting.
4. The remap has the same wall: the VA is not a placeholder while the private allocation is
   there, and `VirtualFree(MEM_PRESERVE_PLACEHOLDER)` is refused 87 under the heap. The only
   in-tree path that frees a private run is `back()`: let the heap go, wait for the flights,
   protect, copy out, free, map views (lowprivate.rs:262-373). There is no "free and keep the old
   bytes at the same VA" primitive in this tree.

Smallest fix: none inside the mechanism. Either use the snapshot the contract already asks for
(PB-18: flight-private epoch-frozen copy; S3 / UNIFIED_BACK=0 path) or change the substrate so the
copy's source is a buffer we own, which is the snapshot again. The design's phrase "rename the
backing" hides that the only legal way to keep old bytes under a new epoch on this host is to
copy them.

### P0-2. The GPU reads through the heap's GPU virtual address, fixed when the heap opens. A CPU VA rename changes nothing the GPU reads, and there is no per-epoch reopen.

CODE: the direct copy is `CopyBufferRegion(dest, a, l0_buffer, l0_source_offset(bias, off, a), n)`
(host/send.rs:930-938), where `l0_buffer` comes from `card_l0_dma()` (shadow.rs:8180-8184): the
buffer placed in the heap over the title memory at open time. `l0_source_offset` is pure
arithmetic on bias/off (shadow.rs:1570-1572).

CODE: the `L0Dma` is attached once, when the buffer's host copy is created (`copied_buffer`,
shadow.rs:10499-10527; `try_open_low_l0_dma` at 10511) and is never replaced. Every other
`l0_dma` assignment in shadow.rs is `None` or a test (six sites: 309, 8714, 9107, 10753, 11053,
and the tests), and `try_open_low_l0_dma_on` is called from exactly one production site.

Consequence, concrete sequence:
1. Epoch N is copied; the title's first N+1 store faults (assuming P0-1 were solved); the handler
   moves the title's VA to B_{N+1}.
2. The submission for epoch N+1 is recorded later. It asks `card_l0_dma()` and gets the SAME heap
   and the SAME GPU VA, over the SAME physical pages (B_N).
3. If B_N could be freed, the GPU copy reads freed pages. If it is retained (the design's
   intention), every later flight copies epoch N bytes. The byte-exact canary would pass, because
   the destination equals the record-time bytes of the OLD epoch: a false pass, exactly the
   failure mode the canary exists to catch.
4. Must-fail 1 in the design ("flight N copy reads B_{N+1}") does not cover this; the failure is
   the mirror: flight N+1 reads B_N.

Smallest fix: a per-epoch `L0Dma` swap: open a heap on B_{N+1}, replace the Shadow's
`card.l0_dma`, retain the old heap to flight N's fence. That is a new lifetime model (heaps per
epoch, with 8.6-11.5 flights in air MEASURED per S2), a new open per epoch (`private_whole` is a
VirtualQuery walk, "a millisecond in the title's big blocks", inplace.rs:727-731), and it still
hits P0-1: the old heap must be taken before its pages can be freed, and those pages are exactly
what flight N reads. It is a different design and needs its own refute.

### P0-3. "Skip the seed if fully rewritten" is not provable at the granularity the copy reads, so the seed is always needed, and the seed is the snapshot. The design's own gate is already answered.

CODE: the copy reads runs/pieces it believes changed. The write watch names 4 KiB pages, not
bytes (the askings, watch.rs:860-877 and the lowprivate asking module), and the piece compare is
against the card side, not "written this epoch" (shadow.rs:3861-3866). A 64 KiB piece or a run can
contain bytes the title did not write this epoch whose value equals the old value. A fresh zero
page would feed zeros to the GPU for those bytes; the correct bytes live in B_N.

MEASURED: to skip the seed you must prove every byte of every direct run was written this epoch.
No in-tree primitive gives byte coverage. The watch's pages are necessary, not sufficient. The
design's own load-bearing number is already in hand: L0 direct is 2.8-3.9 MB/frame in one 27 MiB
ring (EPOCH-1-REFUTE-B cost anchor; runs 070512 and 085042). The span is therefore NOT fully
rewritten per epoch; it is a rotating fraction (3.5 of 27 MiB, about 13 percent). If the whole
span had to be seeded that is 27 MiB/epoch, about 2.7-3.4 ms at 8-10 GB/s. If only the direct runs
are seeded, the copy is about 0.45 ms: the same copy S3 makes. So the design's "partial" branch is
the real one, and its own gate says park ("if partially, the seed copy ~= the S3 snapshot copy; S6
buys a guarantee but not a copy saving; then S3 is cheaper and S6 is parked").

CODE/MEASURED, the asking after a rename: a fresh write-watched allocation names nothing until a
store, but a heap open names every page of the span without a store (MEASURED, the WARP probe test
inplace.rs:2686-2745), and the old allocation's bits are lost with it. So after a rename the
asking over "the current backing" reports the whole span written: the refresh re-sends the span,
or the between-flush accounting is wrong. This is not a title byte loss by itself, but it is a
27 MiB/frame cost and it breaks the accounting the design relies on.

Smallest fix: drop the "fully rewritten" branch. With the seed always on, S6 is S3 plus a fault
and a remap; the honest comparison is S6 versus S3, and S3 wins.

## P1

### P1-1. The guard is installed after the record, so the guarantee is not by construction.

CODE: the record is one call on the title's submitting thread (Own::record, host/send.rs:890-1000;
card_record host.rs:9456). Any store to the span between the last store that belongs to the
record epoch and the guard install is not caught: a store that has already happened cannot fault.
The design has no point at which the title tells us "epoch N's bytes are final"; PB23-TITLE-SYNC-1
is exactly that our completion signals are late and the title runs ahead. The window is narrower
than prompt-L0's (L0-PROMPT-REVIEW-1 P0-1), but the claim "epoch isolation holds regardless of GPU
execution latency" reduces to "stores after our record are caught", which is another timing
narrow, not a construction. Multi-threaded ring writers widen it: other title threads can store
into the span while the record is being made, and those stores are in B_N.

Smallest fix: no guard timing point exists without a title-told completion. Name the window, keep
a canary that writes into the span from a second thread inside the window, and do not call it a
guarantee.

### P1-2. Lock order: a new cycle and a multi-second wait on the render path.

CODE, the layering: the guard install must run from `record` (victory-gpu) but the private-run
tables (PHYSICAL, PAGES_AT, `physical.private`) live in victory-hle's xmem. victory-gpu does not
depend on victory-hle; the existing direction is victory-hle into victory-gpu (for example
`victory_gpu::title_memory_remapping_in(|| ...)`, lowprivate.rs:275, xmem.rs:1610). The design
names no callback surface for a GPU-side record or a GPU-side fault handler to run HLE code. As
written, the code cannot be placed.

CODE, the cycle: if the guard install takes PHYSICAL while a layout is open, and a mapping call
holds PHYSICAL and runs `l0_dma_let_go`, which waits for `L0_IN_LAYOUT` to reach 0
(shadow.rs:1792), and `record` is what decrements it (host/send.rs:211-236), then the record
thread waits for PHYSICAL while the mapping thread holds PHYSICAL and waits for the record. Today
this cycle cannot exist because `record` takes no PHYSICAL. The design's "keep lock order acyclic"
does not address it.

CODE/MEASURED, the wait: the fault handler runs on a title thread. A mapping call can hold
PHYSICAL for 56/457 ms with waits of 600/839 ms (the freeze notes), and `l0_dma_let_go` can hold
it up to 5 s (shadow.rs:1788). A title store fault queued behind that is a frame stall, not a
diagnostic. The design's line "no landing takes PHYSICAL" is true but not the hazard: the wait
inside PHYSICAL is already in the tree (shadow.rs:1750-1757).

CODE, self-deadlocks:
- GATE: `make()` takes GATE write to exclude DirectStorage writes (lowprivate.rs:136, 400-412); the
  DS write path holds GATE read and memcpy's into the private run (xmem.rs:1232-1243;
  lowprivate.rs:490-526). A fault raised by our own DS write on the same thread, with the handler
  asking for GATE write, is a self-deadlock; if the handler skips it, the DS write loses.
- PHYSICAL: a fault inside a runtime call that already holds PHYSICAL (Mutex, non-reentrant) is a
  self-deadlock for a handler that takes it again.

Smallest fix: the rename must not be done in the fault handler at all. Move the work off the
faulting thread (resume the store only after a rename thread has finished), and state the lock
order with the new GATE/PHYSICAL/MAPPING edges. Any design that runs VirtualAlloc/VirtualFree plus
a seed copy inside a VEH handler needs its own refute.

### P1-3. The existing guard machinery refuses private memory, and the fault handler has no branch for a read-only private page.

CODE: `guard()` returns `None` for memory that is not MEM_MAPPED (`!is_view(start, end)`,
watch.rs:4441-4472; is_view 4662-4682). Private runs are MEM_PRIVATE. S6 needs a new guard path
and a new table; the design does not say so.

CODE: the VEH `on_write` handles our safecopy failures, guarded view blocks, then `came_back`
(watch.rs:7398-7575). A read-only private page matches none of these: `writable(at)` is false,
`open(guards)` finds no block, `came_back(at, true)` is false (watch.rs:6760-6776), so the result
is EXCEPTION_CONTINUE_SEARCH. Consequences:
- Our own copy-back/landing into the ring, when safecopy is on, fails the piece and continues
  (host.rs:16103/16150 route through `safecopy::copy`); card-written bytes are silently not
  landed. With UNIFIED_BACK=0, landings into the ring do happen (RING-PUTBACK-1, the rig's all-on
  settings and the user's 070512 run), so this is live.
- A DirectStorage write into the span is a raw memcpy through `lowprivate::write` (xmem.rs:1232,
  lowprivate.rs:490-526) with no safecopy: the fault would not be caught and the process would
  crash.

The design adds no handler table, no branch, and no DirectStorage exclusion. Smallest fix: either
prove no write of ours ever lands in the span (it does with UNIFIED_BACK=0), or add a real guard
table for private runs and a handler branch, plus a DS exclusion, which is a large new stress
surface on the hottest title path.

### P1-4. WT-A1 sign-off, and generation consequences of the remap.

KIT (our contract notes): zero-copy.md section G says WT-A1 is a GUARANTEE; a fault+read-back
deviation needs sign-off, not tagged kept. The design introduces both a fault on the title's store
and a read-back (the seed). Its gate has no sign-off. The kit graph was queried and is SILENT on a
host protection fault, so SILENT is the honest label: it must be counted or measured, and changing
title-visible behaviour there needs the user's OK.

CODE/CONTRACT: a rename is an unmap/remap. PB-4 requires generation changes on unmap/remap and
stale lookups invalidated; PB-8 says a pre-remap borrower keeps its backing and a new lookup sees
the new one. The GPU side is told through `title_memory_low_private_run`, `remapped`, `allocated`
(lowprivate.rs:272-283, 458-461); the design does not say how a rename keeps memclass, runs, the
watch and `L0Dma.gone` coherent, and `L0Dma` is per-shadow, not per-epoch (shadow.rs:1116-1150).

### P1-5. The write watch after a rename.

The design's question 6: a title write between flushes is found because flags 0 never resets the
bits (inplace.rs:771-784; its test at 2686-2745 asserts the second ask is unchanged). That part is
fine. But a rename replaces the allocation: the new allocation names every page on open (MEASURED
in the probe test), and the old allocation's bits are gone. So "asking continues on B_{N+1}" needs
a fresh watch baseline and a rule for the B_N bits; it is not a drop-in. The first flush after a
rename would re-send the whole span (see P0-3).

### P1-6. No test plan, and the must-fails cannot be run as written.

CONDUCTOR step 4 requires a named failing test per P0/P1 before code. The design's must-fail list
names no tests and no positive controls. Two bullets are not observable: "guard left installed
after remap" (what counts it? the design says the guard is released right after the remap) and
"B_N freed before flight N fence" (there is no free path that could be called; P0-1 says it would
fail). The one real must-fail, "flight N copy reads B_{N+1}", cannot be built without P0-2's
per-epoch heap, and would then need a card-level record-pause-rewrite-execute case, which the
design does not specify. This is below the bar to build, independent of the P0s.

## P2

- The design's "backing B_N" is not a PB-1 backing (section, generation, 64 KiB offset); it is a
  private copy. Calling it a backing hides that S6 is PB-18's snapshot with a lazy trigger.
- Cost of the open path per epoch: `private_whole` is a VirtualQuery walk, about a millisecond in
  the title's big blocks (inplace.rs:727-731); the post-open watch probe is another ask. Both
  would land in the fault handler or in the next record.
- The "un-aliased 32-bit reservation" note is correct (make refuses a page shown elsewhere,
  lowprivate.rs:385-395) but irrelevant to P0-2: the GPU sees a heap GPU VA, not the CPU VA.
- Off path: fine. The design keeps the old path behind a switch and nothing here touches it.
- The 27 MiB ring is the per-run fallback heap (`l0_is_ring` needs allow_uav, off > 0, span >= 16
  MiB, shadow.rs:1643-1646); a whole-buffer open is not the ring. The design's ring language is
  consistent with the code.

## The seven attack questions, answered

1. Fault-handler rename and deadlock: yes, it can deadlock and cannot be layered. New cycle
   record -> PHYSICAL vs mapping -> PHYSICAL -> wait for record's L0_IN_LAYOUT (P1-2); self-
   deadlocks on GATE and PHYSICAL (P1-2); and the work cannot run from victory-gpu into
   victory-hle at all as written. Lock order is not acyclic with the new edge.
2. Guard before the title's first N+1 write: no. The guard can be installed at record at the
   earliest, and any store before it cannot fault (P1-1). It is a timing narrow, not a
   construction. It cannot even be installed at record while the heap stands (P0-1).
3. Seed correctness and partial vs full: detecting partial vs full at byte granularity is not
   possible with in-tree primitives; the watch is pages, the compare is against the card side.
   The measured L0 numbers say the epochs are partial, so the seed is always needed and equals the
   S3 copy (P0-3). If a seed were taken, concurrent faults on other pages of the span (each
   thread's first write) have no generation/serialization: two handlers can allocate twice or
   lose the earlier handler's resumed store. Not designed.
4. B_N retention vs let_go/remap/alias: B_N cannot be retained at the same VA while the heap
   stands, and freeing the VA is refused 87 (P0-1). Even if retained elsewhere, the GPU VA still
   points at the old pages (P0-2). So the retention is either impossible or useless. No use after
   free is reachable because the free itself is refused; the failure is stale bytes, which is
   silent.
5. Per-epoch remap churn vs alias/placeholder rules and the write watch: the alias rule survives
   (the pages are shown nowhere else), but the remap is a PB-4 generation change with no design
   for the GPU-side tables (P1-4), and the write watch loses the old allocation's bits while the
   new one names the whole span on open (P1-5, P0-3).
6. Asking on the current backing after a remap: found in principle (flags 0 never reset), but the
   baseline is wrong after a rename and the old bits are gone (P1-5). Between-flush writes into
   B_{N+1} are not lost by the watch; writes into B_N around the rename are outside the current
   backing's answer.
7. WT-A1: a fault plus a read-back is introduced and needs the sign-off the design's gate omits
   (P1-4). Read as SILENT in the kit, counted or measured, not tagged kept.

## What I could not break

- The lifetime idea itself: retaining the old bytes until the consuming fence is what PB-8 and
  PB-18 ask for, and if the GPU could be pointed at a per-epoch buffer the guarantee would be
  real. Every failure above is the host mechanism, not the goal.
- Fail-closed walls: `make` refuses an aliased page (lowprivate.rs:385-395), `private_whole`
  refuses a read-only or multi-allocation span (inplace.rs:732-742), `place_part` fails closed on
  a refused heap (inplace.rs:120-131), and `l0_watch_probe` drops a silent heap
  (shadow.rs:1389-1393). A half-built S6 would mostly fall back to the copy path; the exceptions
  are P0-2's silent stale reads and P1-3's lost landing or crash.
- The off path: untouched.
- The seed argument: if byte coverage were proven, seeding the direct runs would preserve the
  carried bytes.
- The kit gives no rule that forbids a fault plus remap, so this dies by host limit, not by
  contract; the user's 06:1x rule asks us to record which.

## What I did not check

- No build, no test, no run. The VirtualProtect-under-a-standing-heap refusal is comment-only in
  the tree; only the release half is pinned by a WARP test (inplace.rs:2650-2658).
- The uncommitted work-68 GPU_RO_LEAVES delta (out of scope). shadow.rs line numbers are the
  worktree's, and dad541dc5 shifts some of them.
- The title's real ring writer thread count and whether any store to the span lands before our
  record (P1-1 rate unmeasured).
- The exact byte granularity of `copy.runs` in production, traced only to the piece/pair level
  (P0-3 uses the piece argument; the end-to-end path was not traced).
- The cost of a VEH round trip and a reopen per epoch on this title (GUESS: 5-20 us per fault,
  plus the seed, plus a VirtualQuery walk per open).
- Whether a D3D12 buffer can be placed on a non-write-watched allocation and still take the direct
  path (would change P1-5; moot while P0-1 stands).
- Exa (not connected): no web confirmation of the Windows behaviour.

## Smallest fix, in one line

DO NOT BUILD: park S6; keep PB-18's snapshot for mutable rings (EPOCH_CLASS=1, L0 live only for a
source the runtime proves immutable), and if the fault idea is kept, rebuild it as a per-epoch
owned buffer plus a per-epoch L0Dma swap, which is a new design that needs its own refute.