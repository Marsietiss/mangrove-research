# EPOCH-1-REFUTE-A: lens A (contract and data loss)

Reviewed: `ZEROCOPY-EPOCH-1.md` (the design), against `ZEROCOPY-PB-CONTRACT.md`
(PB-23, PB-24), `CARD-CANARY-1.md` (the pinned flight-snapshot FAIL),
`ZEROCOPY-OWNERSHIP-ROADMAP.md`, and the code at `max/substrate-wire`
`c651a290e` in `work/build-substrate-wire`.

Sources, in this order:
- graphify-code: stats and queries; its snapshot is of a different line and has
  no `l0_dma` / `l0_source_offset` nodes (CARD-CANARY-1 says the same), so every
  code claim below was checked in the worktree. Line numbers are the worktree's.
- graphify-kit (GDKX 10.0.26100.9661): queried `XMemVirtualAlloc`, protection,
  GPU read ordering. No rule surfaced that binds a direct GPU read of title
  memory to a source epoch. PB-23 is our rule; the kit is SILENT on it.
- graphify-notes: queried for the topic (EPOCHS-1, flight, copy-back class).
- Exa is NOT connected in this session. No web fact was needed.

Documents only: no build, no cargo, no game run, no commit, no push, no subagent.

Labels used: CODE = read in the worktree at `c651a290e`; MEASURED = a run or
test cited; KIT = console doc (none load-bearing here, SILENT on PB-23);
DESIGN = the reviewed document's own claim; GUESS = title behaviour not
measured. The concrete sequences below are GUESS in their title behaviour and
CODE in every anchor they touch.

## Verdict: BUILD THE COUNT ONLY

Build the production canary as a count and diagnostic, after the P0-2 fix, and
the ring-vs-stable byte count. Do NOT build option C as an epoch authority.
Do NOT build option B until its binding identity and depth are written down.
A (snapshot) stays the only fail-closed default for any source not proven by a
runtime check, and today no source is so proven.

The reason in one line: PB-23 demands a property of the future (the bytes at
record), and C offers a property of the past (the bytes were not rewritten
recently). No amount of history is a guarantee.

## The contract point

PB-23 is a guarantee, not a class: every direct L0 copy consumes the bytes of
its submission epoch. Three mechanisms can honour it: a CPU copy of those bytes
at the epoch (A), a CPU guard that stops the title's write until the flight's
fence (this is fault plus read-back, WT-A1, and PB-21 needs the user's
sign-off), or memory that cannot change (our own upload buffer). A
classification of the source is not on that list. "GPU read-only" is a fact
about the GPU's protection, not about the title's CPU: the title's own CPU
writes the pages the write watch finds, and the L0 gate depends on exactly
those writes to have anything to send (CODE: `card_l0_dma_allows`,
`shadow.rs:7841`; `l0_run_allowed`, `shadow.rs:1385`).

Two code facts sharpen this:
- For a non-UAV copy with no declared shader writes, the gate does not ask for
  GPU-RO at all: `!allow_uav && !written` admits any in-span run (CODE,
  `l0_run_allowed`). Those are ordinary title buffers the title's CPU uploaded,
  the most likely ring shape.
- The private substrate's runs are read-write while they stand, and
  `prepare_for_l0_dma` deliberately restores read-write (CODE, `watch.rs:781-858`;
  the read-only guard exists only for a run going back to views). Nothing stops
  a title store between record and execution.

## P0 findings

### P0-1: option C cannot prevent PB-23; its classification has no trustworthy source in the tree

Sequence (GUESS title, CODE anchors):
1. The title keeps a 32 MiB staging buffer (vertex/index/material data). Its
   pages are GPU read-only in the title's protection, or it is a non-UAV copy
   with no declared writes, so the L0 gate admits it (CODE: `l0_run_allowed`).
2. The buffer is written at load and then only on a level change or a rare
   update. If C learns from history, it is "stable" for a long time.
3. At frame F the title starts the next level's data in that buffer and runs
   ahead of our queued flights. Our L0 run was laid out at F; the GPU executes
   it after the write. The flight's destination holds frame F+1's bytes.
4. The class does not fail closed: the source was stable at classification.
   The first occurrence always corrupts. After it, the watch names the pages
   and the class may flip to ring, which is too late for frame F.

Why C is unimplementable as stated (CODE):
- `memclass` holds the title's protection class only: GPU_RO, WC, COHERENT,
  NONCOHERENT, CPU_ONLY, UNCACHED, UNKNOWN (`memclass.rs:60-85`). GPU_RO says
  the GPU cannot write, not that the CPU will not.
- `allow_uav` is the flag of our own shadow resource (whether shaders can write
  our copy), not a property of the title's resource use.
- `written` is a sticky "a shader write was declared in this copy".
- The write watch is history (past writes), not a guarantee about the next
  record-to-fence window.
- There is no shader binding metadata (the roadmap says MISSING), no
  upload-vs-default notion for title memory (the title's memory is XMem memory,
  not a D3D12 heap we created), and no per-interval reuse record.

So with fail-closed, every source is unknown and C equals A for all of them;
any "stable" label is a heuristic, and a heuristic is not fail-closed.

Smallest fix: drop C as an epoch authority. Use A for every L0 run, or turn L0
off for any source not held by a runtime guarantee. If the count later shows a
large stable share, the only legal ways to use it are a per-flight snapshot
(A, already) or a write guard to the fence with the user's WT-A1 sign-off.

### P0-2: the production canary compares the wrong thing ("or the source")

DESIGN: "compare the destination (or the source) against the snapshot".
A source comparison cannot answer PB-23:
- False positive: a title write after the record is legitimate and belongs to
  the next flight. The source differs; the destination is correct. The canary
  would count the normal case as contamination.
- False negative: a write that returns the same bytes (X -> Y -> X, or a
  rewrite with the same material) leaves no source difference, and a source
  comparison cannot tell whether the destination got the wrong bytes.
- The destination is the only thing that decides PB-23. The existing card test
  already does exactly this: `got == recorded`, against the bytes captured
  before the copy (`inplace.rs:2424-2456`, CASE A and its control).

Smallest fix: compare the destination range [a, a+n) of the shadow's card copy
against the snapshot taken at record, at that submission's own fence, and let
that decide. Log any source difference separately, as a rewrite-window count,
never as a pass or fail.

Two sub-requirements the design does not state:
- The fence must be that submission's fence, not "the card is idle". A later
  submission's copy into the same destination is later on the queue, so a
  compare at a later fence would count it as contamination; a compare before
  the submission's own fence would be meaningless.
- The snapshot must be of the bytes actually frozen for the copy, taken in the
  same critical section as the layout (see P1-7 for prepare vs record).

### P0-3: the design excludes the one case that can fail

DESIGN: "the canary's L0 case is excluded / the snapshot control is what
runs". The card canary's L0 case is the only test that fails on the PB-23 shape
(MEASURED, CARD-CANARY-1: 4096 mismatches, two flights cross-contaminate).
With it excluded, a C that misclassifies cannot be caught, and the design's own
must-fail "a source rewritten between record and execute that L0 still routes
-> fail" has no runner.

Smallest fix: keep the case and make the gate injectable in the test:
- case 1: class says stable, source rewritten, L0 routed -> must fail (the
  destination must not hold the recording);
- case 2: class says ring, L0 must be refused, the destination holds the
  recording.
Both run on the card fixture, no production change, no game.

## P1 findings

### P1-1: option B does not name the binding identity, and one buffer per shadow is today's shape

CODE: `wc_mapped_buffer` makes one D3D12 resource per shadow (`shadow.rs:1673`,
with `Shadow::new` setting `card: None` at `shadow.rs:5746`). Descriptors are
created from `shadow.buffer` at list translation (`descriptor/host.rs:4871`,
`4887`, `5404`), and some bindings take the raw GPU virtual address
(`draw.rs:2023`, `2699`, `2731`). A per-flight ring is useful only if flight N's
descriptors and root arguments name buffer N. The design says "the GPU reads
buffer N for flight N" and stops there. Without the binding plan, every flight
binds the same single buffer and the ring changes nothing.

Smallest fix: write the binding plan (per-flight resource selection at
translation, descriptor-slot keying, every raw GVA site) and its cost, or scope
B out of this design. This is not a one-line change.

### P1-2: "depth = flights in air" is not a bound, and the ring is not counted

- The host's queue is not bounded by the design: if more submissions are in
  air than the ring's depth (not measured here), a ring smaller than the
  maximum overwrites a buffer a flight still reads, which is the same PB-23
  race at a longer period.
- CODE: `WC_MAPPED_BYTES` and `CARD_BYTES` account one copy per shadow
  (`shadow.rs:1650-1666`, `4694-4701`); `wc_bar_most` is 1024 MiB, with a fifth
  of the card's budget kept free (`shadow.rs:1607`, `1642-1647`). A depth-3
  ring triples the WC footprint and will refuse placements that fit today.

Smallest fix: depth = the host's maximum submissions in air (a number, not a
phrase), or stall and fail closed to the snapshot path when the ring is full;
account every slot in both counters; test the wrap with a paused flight.

### P1-3: option B asserts the freeze but names no enforcement

The whole argument is that buffer N is written once before submission N and
never again until flight N's fence. The design does not say who allocates the
slot, who hands it out again, or which fence frees it. CODE: `Shadow::copy_now`
writes `self.data` with no per-flight identity (`shadow.rs:7658-7686`), so
today's WC path has no place to hang a slot; every refresh writes the one
mapped buffer.

Smallest fix: name the slot allocator and freer at the submission fence, and a
must-fail: depth+1 flights on one shadow, the first paused, the second
refresh must not touch slot 1; the first flight's destination still holds its
epoch.

### P1-4: classification staleness is unaddressed

Even with a source of truth, a class decided at heap open goes stale. The heap
opens on a buffer of at least 16 MiB and persists (`shadow.rs:1147-1156`); a
buffer opened as stable at frame 1 can become a ring at frame 100, or be
remapped, freed and reused. The design says "classify each L0 candidate source"
without saying when, and a class that predates a remap is exactly the staleness
hole.

Smallest fix: decide per record, keyed by (section, generation, page offset),
with the roadmap's four invalidation edges (reset, remap generation, title
write, landing), and refuse L0 for any interval whose class predates the
generation.

### P1-5: the production canary has no WC coverage, so option B's trigger cannot fire

DESIGN: "B for WC if the production canary shows WC contaminates." But the
canary snapshots "each L0 source run", and a WC_BAR shadow is `mapped = true`,
`card = None` (CODE: `wc_mapped_buffer`, `shadow.rs:1673-1684`), so it has no
L0 runs and never enters the canary. The design's own trigger is unreachable:
WC's contamination is asserted by shape and never measured.

Smallest fix: in the same canary, for a mapped shadow, snapshot the mapped
buffer's dirty runs at record and compare the same mapped bytes at that
submission's fence. That is the WC equivalent of destination vs snapshot, and
it is the measurement B needs.

### P1-6: the canary's snapshot lifetime and cost are not named

- The snapshot must live until that submission's fence and be freed after. The
  design names no owner. CODE: `Own::memory` is kept until the submission has
  run (`host/send.rs:636-639`), which is the right lifetime; a scratch outside
  it is freed early (use after free) or leaks.
- On cost: the snapshot is the same CPU copy A would make for every L0 run, so
  "Off = no cost" is true but "on" is not free. The run should report the
  copy's ms and bytes, or the count's own cost will be read as the L0 path's.

Smallest fix: put the snapshot in the submission's `Own` memory (or a retired
object with the same ticket), and count its bytes and microseconds in the
frame line.

### P1-7: the epoch is undefined (prepare vs record)

The CPU path's epoch is prepare: the dirty set and the bytes are taken at the
refresh. The design's canary snapshots "at record", after prepare. A title
write in the prepare-to-record window is in the L0 destination but not in the
CPU destination, so the canary's comparison is against a different epoch than
the path it is validating. PB-23 says "its submission epoch" without saying
which.

Smallest fix: define the epoch (recommend the record, the latest moment before
the GPU can read), state that the CPU path's epoch is prepare and that a write
in the window is a known, counted class, and add a case that writes in the
window.

### P1-8: the trim's legal domain is the highest-risk L0 domain, and the design equates two different proofs

The roadmap's trim is legal where the interval is GPU-RO (the GPU does not
write it) and CPU-owned. CPU-owned means the title's CPU writes it, which is
exactly the write that can cross a flight. The design says "L0 stays for
proven-stable intervals (the ownership trim's legal domain)", equating the
trim's proof (GPU-RO, watch complete) with not-reused. They are different
properties. The trim's proof must add not-reused-before-execution, and no
source for that exists (P0-1).

Smallest fix: say in the design that S5's trim cannot rest on C until the count
has data, and that GPU-RO is necessary for the trim but not sufficient for L0.

## P2 findings

- The count should report bytes and buffers by class (ring, stable, unknown)
  and by L0 open shape (whole buffer, per-run heap), so the loss from A is
  sized before any fix. The design leaves "are the rings the minority of
  bytes? measure" open.
- PB-23's text names "a title write". Our own CPU writes to title memory
  (deferred copies, `Step::Copy` / `Step::Fill` at `host.rs:13938` / `13966`,
  and landings through `put_changed`, `shadow.rs:4336`) can also change an L0
  source between record and execute. The contract and the canary should say
  "any CPU write, the title's or ours".
- `card_l0_again` (`shadow.rs:7811`) re-queues a run for the next refresh when
  the heap was let go between layout and record. That is a one-frame stale byte
  path, counted as L0_NO_SLOT and not silent. The design's fail-closed list
  should name it as accepted.
- The 5 s let-go timeout (`shadow.rs:1492-1529`) is title-visible: the
  mapping call fails with error 87 and is retried, counted. It is not a lost
  write, but the design should state it as the accepted fail-closed cost.

## What I could not break

- The offset: `l0_source_offset(bias, off, a) = bias + a - off` with the
  containment in `l0_run_allowed` (`from >= off`, `to <= off + span_len`,
  `to <= len`). I could not build an in-span run that reads outside the placed
  buffer. The card canary's one-page shift control also differs (MEASURED,
  CARD-CANARY-1).
- The heap lifetime: `l0_dma_let_go` marks `gone` before sampling, waits
  `L0_IN_LAYOUT` to 0, then waits `STARTED + queued`; a timeout retires the
  heap rather than freeing it under a flight (CODE, `shadow.rs:1462-1534`).
  `prepare` takes the layout hold before its first gate look (`host/send.rs:438-447`),
  and `card_l0_dma_allows` refuses once `gone` is set, so I found no window
  where a flight names a heap after the target sample.
- The watch-silent stop: `l0_watch_probe` plus `l0_watch_silent` drops the heap
  when the watch names no page or refuses the span (`shadow.rs:1292-1314`).
- A's epoch: the old path's upload memory is kept until the submission has run,
  so its bytes are frozen at prepare. I could not make the CPU path read
  changed title bytes at execution.
- B's freeze concept itself: if buffer N is written once and not touched until
  flight N's fence, the GPU read is epoch-correct. The concept is sound; the
  implementation plan is what is missing.

## What I did not check

- No build, no cargo, no game run (documents only), so no test or measurement
  was added here.
- The host's actual maximum submissions in air, and whether the queue can ever
  hold more than a small fixed number. B's depth number needs it.
- The full descriptor path (UAV, twins, root descriptors, indirect); I read
  three SRV sites and three raw GVA sites, so the B binding cost is a lower
  bound.
- Whether WC_BAR contaminates in the game. No measurement, and the design's
  canary does not cover it.
- The kit for a console rule on a GPU read of CPU-written memory at execution:
  graphify-kit was searched and no load-bearing rule surfaced (SILENT). Exa is
  not connected.
- PB-24 beyond the card canary's two overlapping heaps; not re-derived here.
- Whether the main queue is single for copies and landings in every
  configuration; the "later submission is later on the queue" argument assumes
  it.

## If the design is revised

1. Answer P0-1: drop C, or add a runtime guarantee (a fault guard with the
   user's WT-A1 sign-off). Do not call a heuristic "fail-closed".
2. Answer P0-2: destination vs snapshot only, at that submission's fence.
3. Answer P0-3: keep the failing case; add the two injectable-class cases.
4. Answer P1-1 to P1-3 before B is built: binding identity, a depth number,
   the slot free at the fence, and the three must-fails.
5. Answer P1-5 for WC (a mapped-buffer canary), P1-6 (snapshot owner and
   cost), P1-7 (the epoch definition).
6. Build the count first: the fixed canary plus ring-vs-stable bytes, no
   production change. The count is what tells us whether A costs much.

Verdict once more: BUILD THE COUNT ONLY.