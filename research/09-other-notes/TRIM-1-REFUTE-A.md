# TRIM-1-REFUTE-A: independent refute of ZEROCOPY-TRIM-1 (lens A: contract and data loss)

Reviewer: an independent review sub-agent, not the author of TRIM-1, EPOCH-1, PB-CONTRACT or
EPOCH-COUNT-REVIEW-3. Documents only: no build, no cargo, no test, no game run, no commit, no
push, no subagent. Base read: `max/substrate-wire` `3057a2c47` in `work/build-substrate-wire`
(HEAD confirmed, clean except untracked `graphify-out/`). Kit: GDKX 10.0.26100.9661. Exa NOT
connected in this session; no web fact was used.

## Verdict: DO NOT BUILD (PARK)

The trim does not have a domain it can safely be built against, and its measured value belongs
to another mechanism that already exists. The ring's 7.7 MB/frame of fetch and landing is an
artifact of `VICTORY_UNIFIED_BACK=0` in the count run plus live-read L0 drift, not a cost that
survives the PB-23 fix. The contract-safe rule the trim wants (leave GPU-read-only pieces out of
copy-back) is already implemented per piece, at declaration time, with the current memory class:
`unified_back=ro` (`memclass.rs:281-305`, `435-441`; `shadow.rs:6110-6156`). Building the trim
would add a second, coarser classifier (an open-time span) for the same rule, and it would be
gated on a state ("epoch-frozen ring") that no code sets. The count stage already exists
(`VICTORY_L0_RING_COUNT`), so the next step is one run, not a build.

Labels: CODE = read at `3057a2c47`; MEASURED-HERE = a figure read from a run log or env file on
disk, not re-taken; DESIGN; KIT; GUESS.

## P0-1: the trim's domain ("epoch-frozen CPU-owned ring") is empty in code

CODE. `L0Dma.stable` (`shadow.rs:1082`) is set only by `Shadow::declare_l0_stable`
(`shadow.rs:7987-7991`). Its only caller in the tree is a test (`shadow.rs:13182`); production
sets it nowhere. The epoch gate exists and reads it: `card_l0_dma_allows` requires
`!l0_epoch_class() || l0_epoch_permits(stable)` (`shadow.rs:8100`), and `l0_epoch_permits`
admits only `stable` (`shadow.rs:1582-1584`).

Concrete sequences:

1. `VICTORY_L0_EPOCH_CLASS=1`, no declaration (the only production state): every mutable run
   fails closed to the snapshot path at the send. `L0_DMA` "runs direct" is then 0, the ring's
   fetch/land counters are 0, and the trim applies to nothing. The 1.5 ms is not there to save.
2. `VICTORY_L0_EPOCH_CLASS` unset (today's route): the ring is live-read. PB-23 is violated at
   the GPU read, which is where the road quilt is born. Trimming the return path stops stale
   bytes from being written back over title memory (RING-PUTBACK-1), but it does not make the
   earlier flight's draw read its epoch, so the quilt stays. The trim treats a symptom of the
   bug it is supposed to run after fixing.

So the design's precondition is either already satisfied in a way that makes it a no-op, or it
is not satisfied and the trim would run on the unproven case. The ~1.5 ms net is not additive to
EPOCH-1; on the correct gate it is zero, and on the wrong gate it is the cost of the bug.

Smallest fix: do not build. First make one ring source epoch-correct in code (a snapshot the
return path can see), then measure the ring's *remaining* compare/fetch/land work under that
source. If it is nonzero, that machine is the trim target, and the trim must be gated on the
same proof that produced it, not on the span.

## P0-2: the rule is already built, per piece and with the current class: `unified_back=ro`

CODE. `gpu_writes` (`shadow.rs:5954-5982`) declares shader writes through
`unified_pieces` (`shadow.rs:6110`). `unified_pieces` cuts the range by memory class and, in
`Mode::ReadOnly`, leaves every `GPU_RO` piece undeclared (`memclass.rs:435-441`); it also does
not re-add the guard for `GPU_RO` (`shadow.rs:6138`). `Mode::Set` (the release default `1`)
leaves `GPU_RO` pieces too, because `GPU_RO` is not in the default class list
(`memclass.rs:339-374`, `435-441`).

MEASURED-HERE: the ring count run `20261202-085042` ran with `VICTORY_UNIFIED_BACK=0`
(`env.txt`). That is exactly the mode where every declared write is copied back and a declared
range covering the 27 MiB ring span brings its pieces to the compare. The board's own notes say
the GPU-RO rule buys about nothing for this title: MAX-UNIFIEDBACK-1 line 41 ("contract-safe,
buys roughly nothing"), line 264; ZEROCOPY-KIT-MINE line 197 ("GPU-RO copy-back is 0 MB a
frame"; "gain for this title: about 0").

Concrete sequence (no build, one run): the same exe, `VICTORY_LOW_L0_DMA=1`,
`VICTORY_L0_RING_COUNT=1`, `VICTORY_UNIFIED_BACK=ro` (or `1`), everything else as the count run.
Read `L0_RING` next to `L0_DMA opened`. Expected: ring fetch and landing near 0. If they stay
high, the declaring path for those pieces is not `gpu_writes`/`unified_pieces` (a copy
destination or texture-back path), and that path is the bug to fix, per piece, not a reason for
a span trim.

A corollary for the board: RING-PUTBACK-1's "any L0-on run can corrupt title memory" is
config-specific. With `UNIFIED_BACK=1` (the shipped default) the GPU-RO pieces are not declared,
so the put-back has no path there. The count run's 0.02 to 0.06 MB came with
`UNIFIED_BACK=0`. This is CODE plus MEASURED-HERE and should be confirmed in the run above,
not assumed.

Smallest fix: use the existing mechanism. If a path still declares GPU-RO pieces, clip that
path with `memclass::pieces` (the current class, the same cut `unified_pieces` uses). Do not add
`VICTORY_L0_TRIM`.

## P1-1: the trim predicate is a stale span; it ignores the current class and the gone flag

CODE. `l0_ring_span` (`shadow.rs:7997-8004`) returns the heap's `(off, off+span_len)` from the
moment it was opened, via `l0_is_ring` (`shadow.rs:1549-1551`). It does not consult `memclass`
now and does not check `l0.gone`; `card_l0_dma_allows` checks `gone` (`shadow.rs:8090`) but the
span helper does not.

Concrete sequence: the heap opens on a 27 MiB GPU-RO intersection (`l0_candidates`,
`shadow.rs:1458-1489`). Later the title changes protection of part of that run to a writable
class without freeing it. `l0_dma_let_go` is called only from the lowprivate "run goes back to
views" path (`watch/lowprivate.rs:167`), not on a plain protection change, so the heap and its
span remain. A shader write there is declared and routed through the shadow. A trim keyed on
`l0_ring_span` skips the return, and the title never sees the GPU bytes.

Second sequence: a timed-out let-go retires the heap (`shadow.rs:1702-1707`) and sets `gone`
(`shadow.rs:1660`). `l0_ring_span` still returns the span after that, so the trim keeps trimming
a heap that no longer feeds direct runs and whose pages the runtime may now hand to something
else.

Smallest fix: gate each piece on the current `memclass` (all `GPU_RO` over the piece), and on
`!gone`; re-ask at declaration or merge time, not at open. `l0_ring_span` is a counter helper
(REVIEW-3 P2-2 warns it is a class, not the ring instance); it is not trim eligibility.

## P1-2: overlap is not containment

CODE. `l0_ring_covers` is `from < b && a < to` (`shadow.rs:8010`), an overlap test. The count
line is allowed to over-credit a straddling piece (REVIEW-3 P2-5). A trim cannot: a declared
range that ends inside a 64 KiB piece at the span boundary would have the whole piece dropped,
including the bytes outside the GPU-RO run. If the GPU wrote the outside part, those bytes are
lost.

Smallest fix: trim only pieces with `a <= lo && hi <= b`; split a straddling piece at `a` and
`b` and keep the outside parts in the fetch and merge. The class cut in `unified_pieces` already
produces pieces at class boundaries, so reuse that cut rather than inventing a second one.

## P1-3: the target list is mis-scoped and does not name the write

DESIGN and CODE. Of the nine names:

- `refresh_from_writers` (`host.rs:5445`) is a refresh (CPU to GPU) path, not GPU-write return.
  Bypassing it for the ring would drop title CPU stores for bytes a writer copy holds.
- `read_back_buffer` (`host.rs:16175`) is a generic readback allocation; nothing in it is ring
  specific.
- `card_steps::compare` (`host/card_steps.rs:303`) is the card fill check (`fill_check`,
  `card_steps.rs:200`), not the piece compare that finds GPU writes.
- The functions that actually write fetched bytes into title memory are `Shadow::card_merge`
  (`shadow.rs:8317`), `Shadow::card_merge_relay` (`shadow.rs:8379`), `Shadow::land_card`
  (`shadow.rs:8525`) and `land::piece` (`land.rs:687`). Only `piece` is listed; `land_card` is
  not. Deleting `relay_land` (`host.rs:10457`) would not stop the merge; deleting `piece` or
  `compare` would break other copies.

Smallest fix: name the filter, not the functions. The filter points are the piece collection in
`relay_card_back` (`host.rs:10037`, pieces built at 10121-10144) and `card_back`
(`host.rs:10636`, pieces at 10658-10679), plus the merge inputs at `land_card` and
`card_merge_relay`; clip each piece, keep the functions for everyone else.

## P1-4: "flight-wait" is ambiguous against the heap lifetime

CODE. There are two waits in play. The fetch wait (`host.rs:10308`, `10323`, `10713`) is the
trim's target: with no ring pieces it is not needed. The let-go wait (`l0_dma_let_go`,
`shadow.rs:1674-1691`) is what keeps the placed L0 buffer alive until the card finishes
submissions that read it. PB-7 says a borrower obtained before a remap stays valid until the
mapping_done retirement. An implementer reading "delete the flight-wait" could remove the
let-go wait, and a remap or free of the ring's pages during a trimmed flight would then free
pages the GPU still reads.

Smallest fix: say "the fetch's WaitForSingleObject only"; keep the let-go steps; add a must-fail
that remaps the ring during a trimmed flight and shows no use-after-free.

## P1-5: the PB-23 gate is a process promise, not a code gate; the must-fail cannot fail

DESIGN. TRIM-1 says the snapshot must be proven epoch-correct before its machinery is deleted,
but the switch `VICTORY_L0_TRIM` has no runtime condition naming that proof. Nothing stops it
being turned on with `L0_EPOCH_CLASS` unset, which is sequence 2 of P0-1. The must-fail "trim on
but snapshot not epoch-frozen => road quilt" also cannot fail through the trimmed code: the
comparison that would show the wrong-epoch bytes is what was deleted, and the design does not
name the separate canary as the detector.

Smallest fix: make the switch a no-op unless the same predicate that produced the snapshot says
"proven" (not the span), and write the must-fail as a card canary case that runs with the trim
on and asserts the destination against the epoch snapshot at its own fence.

## P2 findings

1. The compare saving is an upper bound. A group that contains any ring range is hashed and
   compared whole (`host.rs:9716-9787`; the count times whole groups, REVIEW-3 P1-2). Deleting
   the ring's share needs a range split, which the design does not specify. P2 until the split
   is designed.
2. The 0.03 MB put-back does not prove "no GPU writes". It is consistent with live drift, but
   it is not a per-piece class reading. One per-piece class log on the merge path would settle
   whether any put-back is a real GPU write.
3. "The ring ms counters drop when on" is a measurement, not a must-fail. A wrong trim would
   also drop them.
4. There is no positive control that injects a GPU write into a GPU-RO piece and requires either
   a landing or a loud refusal. Without it, the trim's fail-closed claim is untested.
5. The design states no interaction with `UNIFIED_BACK` modes or with hardware ray tracing,
   where `unified_back` is held at `0` (`memclass.rs:307-327`). Under RT the trim would be the
   only GPU-RO skip, and it is unmeasured there.

## Contract rows (PB-CONTRACT, PB-23/PB-24)

- PB-23: the trim does not keep it. It removes the bytes that would have been written back, but
  the flight's read stays live in sequence 2, so the earlier flight still consumes later bytes.
  The trim is not a substitute for the snapshot and must not be described as one.
- PB-24: the ring span is one backing identity; nothing in the design overlaps descriptor and
  buffer views there, but the "descriptor dirty-sync" bullet in the target list conflates
  descriptor updating with GPU-write return, which PB-24 keeps separate.
- PB-12: GPU-RO is necessary, not sufficient, for a direct send. The design reads "GPU-RO" as
  sufficient for skipping the return. That is a different rule (the memclass rule, MEM-A29/A30
  in WCNB-CONTRACT line 223), and it is applied there per piece, not per opened span.
- PB-7: the let-go wait is the borrower lifetime rule; see P1-4.
- KIT: the section read (memory coherence and access flags) is about cache coherence and
  allocation types. It is SILENT on whether a GPU read-only protection forbids shader writes and
  SILENT on PB-23. No kit text is used or copied here.

## What I could not break

- Off path: a per-piece filter added where pieces are collected (before `total` is assigned)
  would keep the off path byte-identical; the offsets and the `check`/copies arrays stay
  consistent (CODE, `host.rs:10121-10144`, `10658-10679`).
- Lock order: the filter itself needs no lock. The existing locks (`merging`, `before`,
  `card.dirty`, `card.sent`) are unchanged; no new edge is introduced (CODE).
- The claim that a *currently* GPU-RO piece has nothing to return: I could not construct a
  legitimate GPU write to a piece whose class is GPU_RO now. The risk is in the classifier and
  its lifetime (P1-1), not in the rule.
- The direct-send gate's per-run look: `card_l0_dma_allows` does re-ask `range_is_gpu_readonly`
  on every send (`shadow.rs:8094`). That is the right shape; the return path has no equivalent.

## What I did not check

- No build, cargo, test or game run. The count figures are read from the board and
  EPOCH-COUNT-REVIEW-3, not re-taken.
- Whether the title can change protection inside the ring span while the heap stands without a
  let-go. I found no revalidation on the return path but did not prove a class change is
  reachable in the game; P1-1 is a leak by omission, not a seen corruption.
- Whether copy destinations into a shadowed buffer go through `gpu_writes` and
  `unified_pieces`, or through a separate declaration path. I traced the declaration entry
  points only, not the command translation. This decides whether `unified_back=ro` alone closes
  the ring (P0-2's run will answer it).
- The exact contract id for "shaders cannot write GPU read-only memory". The notes cite
  MEM-A29/A30; the kit section read does not state it.
- Whether a second per-run heap can open in another scene or config (REVIEW-3 P2-2).
- The `#[ignore]` card canary and the `host::send` test were not run.
- Exa (not connected).

## Payoff against risk

The design's own number is an upper bound: 0.32 ms scaled fetch, 1.52 ms summed landing CPU, an
unmeasured compare and copy-back share, against a 43.7 ms frame, and the snapshot re-adds
0.42-0.49 ms, for about 1.5 ms net. Two things remove most of that bound before any code: the
epoch snapshot removes the live drift that creates the ring's diffs, and `unified_back=ro`
already removes the declarations that produce them. The risk side is real: the trim deletes the
only per-piece detector that a contract-violating GPU write ever happened, and it replaces a
current-class, per-piece rule with an open-time span. A modest, likely zero, gain does not
justify that trade.

## Smallest next step

One run, no build: `VICTORY_LOW_L0_DMA=1 VICTORY_L0_RING_COUNT=1 VICTORY_UNIFIED_BACK=ro`
(other switches as run 085042). Read `L0_RING` against `L0_DMA opened`. If ring fetch and
landing are near zero, TRIM-1 is closed as subsumed. If not, the counter's own numbers name the
path that still declares or returns ring pieces, and that path gets a per-piece `memclass` clip
(a small change) rather than a new span trim. Then PB-23 is decided on its own: snapshot or no
L0 for mutable sources, with the road quilt as the acceptance test.