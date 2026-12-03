# S6-COW-REFUTE-B: independent refute of ZEROCOPY-S6-COW-1 (lens B: cost, evidence, can the tests fail)

Review sub-agent, NOT the author. Documents only: no build, no cargo, no game, no commit, no push, no subagent.
Target: `ZEROCOPY-S6-COW-1.md` (50 lines, copy-on-write ring rename). Cost anchor: `EPOCH-1-REFUTE-B.md`
and the board 09:50 S2 refute (L0 saves 0.27-0.49 ms CPU copy, below the 0.8-1.2 ms noise floor).
Code: `build-substrate-wire` at `c98882eb2` (watch.rs guards/faults, xmem/lowprivate.rs make/back,
shadow.rs l0_dma_let_go, host.rs L0 lines). The worktree's uncommitted work-68 GPU_RO_LEAVES delta was
not read and is out of scope.

Sources, in the order the standing rules ask:
- graphify-code (docs/graph/src-current): queried guard, fault handler, install, title_memory_remapping,
  xmem/lowprivate.rs. The snapshot has nodes for `guard()`, `install()`, `on_write`,
  `title_memory_remapping`, `begin_remapping`, and the xmem file; the line numbers differ from the tree,
  so every cited line was read in `c98882eb2`.
- graphify-kit: queried copy-on-write, remap, write watch, page guard, physical page mapping. It has the
  console write watch (XMemGetWriteWatch / Reset / Resume) and the memory pages, and NOTHING on a host
  remapping backing under a live D3D12 heap; the epoch question is host-side, not a console guarantee
  (KIT SILENT). The relevant rules are our contract notes (CP-A2, CP-A25, WT-A1, WT-A26, MEM-A16), cited
  by id from `docs/contracts`; no kit text is copied here.
- graphify-notes: queried for the ring, fault cost, epoch, snapshot. Hits read in full:
  `COPYUP-SECTION-1.md` (the measured fault anchor), `EPOCH-1-REFUTE-B.md` (cost), `L0-PROMPT-REVIEW-1.md`
  (canary), `GTAHUB-SCOUT-1.md` (plaincopy memo).
- Exa: NOT CONNECTED in this session. No web fact was needed.
- Runs read: `20261202-085042` (L0_RING_COUNT=1, UNIFIED_BACK=0, 2291 L0_DMA lines), `20261202-070512`
  (UNIFIED_BACK=0, 2099 L0_DMA lines, no ring count), `20261202-095849` (UNIFIED_BACK=1, EPOCH_CLASS=1,
  NO L0_DMA per-frame line). All under `rel045-dev2-check/substrate/bvh-runs/`.

Labels: CODE = read in c98882eb2; MEASURED = the live logs or a quoted number from this PC; DERIVED =
arithmetic on MEASURED; THEIRS = quoted from the gtahub memo, not re-taken; KIT = contract notes, own
words; GUESS = not known.

## VERDICT: DO NOT BUILD

The epoch guarantee on paper is sound, and I could not break it. The cost is not: the design's cheap case
does not exist on this substrate. The guard's unit is the 4 KiB page (`BLOCK: usize = PAGE`,
watch.rs:2165), so a guarded ring faults once per page written, not once per span: the ring's measured
2.6-3.8 MB/frame of writes is 666-973 faults a frame. That is the same class as the gtahub plaincopy
memo's 1000-1300 faults/frame that erased the guarded-copy win (THEIRS), and 1.5-2.3x the 430-475
faults/frame measured at 7.5-8.7 ms thread a frame (MEASURED, COPYUP-SECTION-1 F3/F4). The prize is
0.27-0.49 ms. The design's single-fault case requires the whole 27 MiB heap to be remapped at once, and
then the seed is mandatory (the title writes 10-14% of the ring a frame), which costs 23.6 MiB a frame
(about 3 ms), that is S3's cost plus faults plus a remap. The remap itself cannot be done under the open
L0 heap: the code lets the heap go and waits for the card before protect/release (error 87 while the heap
stands), so each epoch pays a flight wait, the exact wait the epoch fix exists to delete.

## P0

### P0-1. The guard faults per 4 KiB page, so the ring costs 666-973 faults a frame, 5-19 ms, against a 0.27-0.49 ms prize.

CODE: the guards' block is one page (`const BLOCK: usize = PAGE`, watch.rs:2165); a fault opens the whole
block (watch.rs:7398-7565). `PAGE` is 4096, so a guarded span of N pages faults N times, once per page
written, not once per span.

MEASURED: the ring's own direct volume is 3.5-3.8 MB/frame in 141-147 runs (070512) and 2.6-3.2 MB/frame
in 119-127 runs (085042), the later board figure 3.5-3.9 MB/frame. At 4 KiB a page that is 666-973 pages
a frame (2.6 MB = 666 pages, 3.8 MB = 973 pages). The ring is one 27 MiB heap (28311552 bytes, the
L0_DMA line's "a heap opened on 1 card copies"), that is 6912 pages.

DERIVED cost, two measured per-fault rates:
- The per-page arithmetic of COPYUP-SECTION-1 b1: 2-4 us dispatch plus about 5 us, so 7-9 us a page.
  666-973 pages = 4.7-8.8 ms.
- The all-in guard machinery of COPYUP-SECTION-1 F3/F4: 7.5-8.7 ms a frame for 430-475 faults, so 16-20
  us an event. 666-973 pages = 11-19 ms. The ring's pages are claimed un-aliased, so the alias share may
  not apply; but S6 adds allocation, remap and seed per fault, which the section guards do not have, so
  the order holds and the floor is the 4.7-8.8 ms above.

THEIRS: the gtahub plaincopy memo ("1,000 to 1,300 faults a frame, nearly all such askings, took back
most of what the copies in place had won", GTAHUB-SCOUT-1 section 3 P2-a). S6's 666-973 is the same class
at the high end, and above it if the ring is fully re-armed each epoch.

Prize: 0.27-0.49 ms (EPOCH-1-REFUTE-B; S2-CAPTURE-REFUTE-B gives 0.44-0.49 for 070512 and 0.29-0.39 for
085042), below the 0.8-1.2 ms noise floor that already withdrew the L0 ABBA. The design's cost line "a
guard fault per span per epoch ... only the FIRST write of each epoch (cheap)" (S6 lines 33-36) is wrong
by 2 to 3 orders against the measured fault cost unless span means the whole heap, and that reading is
P0-2.

Smallest fix: none that keeps the mechanism. Write the count (pages/frame x per-fault, both measured) into
the doc and park. If any stage survives it is a coverage counter only (P0-2).

### P0-2. The cheap case does not exist: on the measured coverage, "one fault per epoch" and "no seed" are mutually exclusive.

MEASURED: the ring is 27 MiB and the title writes 2.6-3.8 MB/frame of it, 10-14% a frame. The design's
epoch is the next frame's writes (S6 line 12, "the title's first write of epoch N+1 to the span faults"),
so a per-frame span is PARTIAL. The design's own rule then makes the seed mandatory (S6 lines 14-16, 31):
the pages the title does not rewrite this frame must carry the prior bytes, 27 MiB minus 3.4 MiB = 23.6
MiB a frame, about 2.9-3.3 ms at our measured 3.4 MB / 0.42-0.49 ms (EPOCH-1-REFUTE-B). That is S3's
snapshot cost (3.4 MB, 0.42-0.49 ms) multiplied by seven, before the fault and the remap.

If instead the epoch is the ring's reuse cycle (about 7 frames, EPOCH-1-REFUTE-B), the seed can be skipped
only if the guard is armed per page for the whole cycle: then each page written in the cycle faults once,
6912 faults a cycle, about 990 a frame, back to P0-1. One whole-span fault and no seed cannot both hold
on a partially written span: the first write of the epoch remaps the whole span, and the pages not yet
rewritten would read zero, which is the design's own must-fail 3.

No existing line reports write coverage. The 085042 L0_RING line reports compare, fetch and landing work
on the ring (139-141 fetched pieces, 8.66-8.81 MB, landing 8.66-8.81 MB, 0.00-0.03 MB put back, 2.49-2.75
ms merging; host.rs:7509-7555, shadow.rs:1197-1256) and counts a group with a ring range whole, so its
8.66-8.81 MB is an upper bound, not coverage. L0_DMA gives bytes a frame only. The coverage count needs a
new per-block, per-epoch counter in a diagnostics build and a run; it cannot be built from today's logs.

Smallest fix: define span and epoch in the doc; state the measured 10-14% per-frame coverage and take the
doc's own park branch (S3) unless a cycle-epoch design is written, with its per-page fault count and its
guard lifetime.

### P0-3. The rename cannot run under the open L0 heap: the substrate lets the heap go and waits for the card, so each epoch pays the flight wait.

CODE: `xmem/lowprivate::back` (lowprivate.rs:262-288) is explicit: a heap the card opened on the run
"makes the protect and release below fail (error 87) while it stands. Let it go and wait for the flights
that read it first". It calls `title_memory_low_private_let_go`, and only then protects, copies out and
releases. `l0_dma_let_go` (shadow.rs:1735-1840) marks the heaps gone, waits `L0_IN_LAYOUT` to 0, then
waits for the card to finish every submission begun or queued, up to 5 s; on timeout the heaps are
retired and the title's mapping call fails 87 and is retried. Today the ring's heap is opened once and
the L0_DMA line reads "heaps let go 0" (MEASURED, 085042, 070512).

S6 says "remap the ring VA to B_{N+1}; retain B_N (do not free) until flight N's fence retires" (S6 lines
17-18). With the heap open on that span, the remap is a let-go plus a card wait per epoch: the flight
wait the epoch fix exists to delete. The board already rejected the pacing route on exactly this shape
(about 43 ms hold against a 0.45 ms prize, PB23-TITLE-SYNC-1). The alternative, a fresh heap on B_{N+1}
each epoch, is an open plus a fence per epoch, and the design does not cost either.

The design's "GUARANTEE" sentence (S6 line 20) is still true, but it is bought with a periodic drain, not
with a page-table rename. GUESS: whether the driver would even allow a placeholder replace under a
standing OpenExistingHeapFromAddress1 heap; the code's own 87 note is the evidence against, not a test.

Smallest fix: state the let-go and fence cost per epoch and count it; if it is a pipeline drain, the
guarantee is a hitch and S6 is dead as a speed route. If it can be done without the let-go, name the
mechanism and the driver result that permits it.

## P1

### P1-1. The guard is not integrated with the existing handler, and it re-adds the cost the ring's write watch exists to avoid.

CODE: the ring is private memory made with `MEM_WRITE_WATCH` (lowprivate.rs:415-427); its own header
says the point is that the GPU side asks the kernel "instead of guarding it (read-only views, a fault per
first write, the guards' lock)" (lowprivate.rs:1-10). S6 puts the guards back on those pages.

The existing handler only knows view memory: it checks `PROTECTED`/`is_view` and `writable`, then opens
the block with the view bookkeeping, else `EXCEPTION_CONTINUE_SEARCH` (watch.rs:7398-7575, 7588-7597,
4662). A foreign read-only page in the ring is not a view, so it would be opened by view logic or fall
through. S6 must name its handler, register its pages in the guards' bookkeeping, and say what
`GetWriteWatch` and the L0 dirty-page discovery do on those pages. The design says only "mark the ring
span's pages READ-ONLY (guard)" (S6 line 11).

Smallest fix: name the handler and the bookkeeping (the same `PROTECTED`/`opened` sets, or a second
range), and say whether the write watch is kept, replaced, or asked as today. If the write watch is
replaced, L0's dirty-page discovery changes too and that is a separate design.

### P1-2. The must-fails are the right list, but as written none of them can be trusted to fail.

- "Flight N copy reads B_{N+1}" (S6 line 45): needs a positive control that the copy reads B_N when B_N
  and B_{N+1} differ. The existing canary compares a record-time sample with the destination, stalls the
  submitter and biases the window open; its zero proves nothing (L0-PROMPT-REVIEW-1 P1-2). No positive
  control is named.
- "B_N freed before flight N fence" (line 46): needs an injected early free and the bytes checked after
  it; no test is named.
- "Seed skipped on a PARTIALLY-written span" (line 47): cannot be written until P0-2 defines span,
  epoch and coverage; the test's own precondition is the unmeasured number.
- "Guard left installed after remap" (line 48): a byte-equality test passes with the guard left
  installed; it needs a protection-state check plus a fault-count bound (the perf collapse the line
  names), which is a positive control on the cost, not on the bytes.
- "Off => old path byte-identical" (line 49): the mechanism names no switch or default; name the launch
  switch and an off test, as L0-PROMPT did.

Smallest fix: one named test per must-fail with its positive control; the seed test waits on P0-2, and
the guard test must assert the protection state and a fault bound, not only bytes.

### P1-3. The prize exists only in the config the release does not use, and that config is the one that loses title writes.

MEASURED: 095849 is the ready config (UNIFIED_BACK=1, EPOCH_CLASS=1, LOW_L0_DMA=1) and has NO L0_DMA
per-frame line: L0 routes 0 bytes, so S6 has nothing to save there. The ring's fetch and landing work is
already gone with unified_back=1 (board 09:2x TRIM PARKED). The saving exists only at UNIFIED_BACK=0
(070512, 085042), which is the arm where the L0 landing writes stale bytes over newer title writes
(RING-PUTBACK-1, board 08:5x). So S6 is a guarantee for a saving the release does not take, in the arm
that corrupts title memory.

Smallest fix: state in the doc that the prize is 0 in the shipped config and 0.27-0.49 ms only at
UNIFIED_BACK=0; if the user wants live zero-copy for the ring, the first question is the config, not the
rename.

### P1-4. The remap is not a pointer swap in this substrate: the make/back machinery copies the run out and in.

CODE: `back` copies every page out into the section before releasing (lowprivate.rs:289-296), and `make`
copies every page in (lowprivate.rs:435-441). A whole-span remap of 27 MiB is therefore up to 54 MiB of
copies (27 out, 27 in) plus the seed, not a page-table rename; the design's "the substrate's make/back
machinery handles remaps" (S6 line 38) treats this as free. At 7.5-8.2 GB/s that is 6.6-7.2 ms a frame
for the copies alone at a per-frame epoch, or about 0.9-1.0 ms a frame at a 7-frame cycle, before the
seed and the drain. If S6 keeps B_N without copying it out, it needs a second live mapping of B_N, which
the substrate refuses (one copy per address, lowprivate's shown-elsewhere refusal, lowprivate.rs:385-394)
or a separate copy (which is S3).

Smallest fix: cost the make/back copies, or name the non-copying rename and show it passes the
placeholder and alias rules.

## P2

- P2-1: the design does not cite the gtahub plaincopy fault memo (GTAHUB-SCOUT-1 section 3 P2-a), the
  closest measured evidence against its cost line. Add it to the cost section.
- P2-2: "the ring is un-aliased 32-bit reservation" (S6 line 39) is assumed. `make` refuses a page shown
  elsewhere (lowprivate.rs:385-394); the L0 heap open proves write-watch mappability, not un-aliasing.
  Count the ring's aliases before relying on it.
- P2-3: the fault handler is said to hold the mapping lock and allocate plus remap (S6 line 41). The
  pool mutex leaf / L0Dma slot order (S2-CAPTURE-REFUTE-A P2) and the landing locks (FOX-ALL-REVIEW-1
  P2-4) are not mentioned; a per-epoch allocation under the mapping lock needs a lock-order note.
- P2-4: the off path is in the must-fails but not in the mechanism. The L0 prompt's off path still
  allocates one `vec![false; ...]` per record (L0-PROMPT-REVIEW-1 P2-2); say what S6 allocates when off.

## The five attacks, answered

1. COST. A guard fault per page written: 666-973 faults a frame (2.6-3.8 MB/frame / 4 KiB), one per page
   per epoch, not one per span. That is at or above the plaincopy 1000-1300 class at the high end and
   1.5-2.3x the 430-475 measured at 7.5-8.7 ms; 4.7-8.8 ms at 7-9 us/page, 11-19 ms at the measured
   16-20 us all-in, against a 0.27-0.49 ms prize. The single-fault reading requires the whole heap and
   the seed (P0-2), plus the let-go drain (P0-3).
2. LOAD-BEARING MEASUREMENT. The ring is PARTIAL per frame: 10-14% (MEASURED). No line reports pages
   written per block per epoch; 085042's ring line is compare/fetch/landing, not coverage, and its
   byte figures are upper bounds by whole groups. The count needs a diagnostics counter and a run; it is
   not constructible from today's logs. Under the doc's own rule, partial => seed => S3 cost => park.
3. DOES S6 BEAT S3 + unified_back. No. At unified_back=1, L0 routes 0 (095849) and the ring's
   fetch/landing work is already gone; S6 saves nothing. At UNIFIED_BACK=0 the prize is 0.27-0.49 ms,
   below the 0.8-1.2 ms floor, and S6 adds 4.7-19 ms of faults plus remap/drain. S3's snapshot is
   0.42-0.49 ms, already a wash, and S3 + unified_back=1 + EPOCH_CLASS=1 is the ready config.
4. CAN THE MUST-FAILS FAIL. The list is right; as written, no. The canary's zero proves nothing, there
   are no positive controls, the seed test is blocked on the coverage, the guard test has no protection
   or perf assertion, and the off switch is not named (P1-2).
5. WRITE COVERAGE WITHOUT A GAME RUN. No. The fault count is constructible offline (measured bytes /
   PAGE x measured per-fault) and it decides the verdict. The per-epoch coverage is not: it needs a new
   counter and a run.

## What I could not break

- The epoch guarantee on paper: if the rename is atomic for the title's writers and B_N is retained to
  flight N's fence, the copy reads a backing the title can never write again. The idea is sound; the
  cost and the substrate mechanics are the problems.
- The must-fail list: the four modes are the right ones.
- The off path: if gated, the old path can be byte-identical (no off-path allocation is described, so
  this is a statement to check at build, not a defect found).
- The seed correctness: seeding before the title's write preserves the prior bytes.
- The doc's own kill switch (full vs partial) is honest; on the measured numbers it fires against the
  design.

## What I did not check

- No build, no cargo, no run, no game. All numbers are the live logs and the quoted notes; the per-fault
  cost on private, un-aliased ring pages is not measured (the COPYUP numbers are section views; a
  private page could be cheaper, but the floor stays above the prize).
- Whether the ring span is un-aliased and placeholder-capable for per-epoch remaps (assumed; the L0
  open is evidence of write-watch mappability, not of remap-ability).
- The write coverage per block per epoch (the design's missing count).
- The 5080 driver's behavior for a placeholder replace under a standing D3D12 heap. The code's 87 note
  is the evidence; no test was made.
- The guard fault count on the ring specifically: no line attributes faults to the ring (the guard
  lines are section/texture totals).
- graphify-code's snapshot is older than the tree; every cited line was read in `c98882eb2`.

## Smallest fix, one line

Park S6; keep S3 and the ready config (unified_back=1, EPOCH_CLASS=1, L0 on but routing 0 mutable) as the
answer; if the coverage question is wanted for the record, add a diagnostics counter for pages written
per 4 KiB block per epoch, but do not build the COW: 666-973 faults a frame at 4.7-19 ms is already 10
to 40 times the 0.27-0.49 ms prize, and the single-fault case pays a 23.6 MiB seed or a per-epoch drain.