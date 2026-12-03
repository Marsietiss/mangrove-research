# ZEROCOPY-COMPARE-1: the copy route vs the direct-read route (user, 2026-12-02 23:2x)

The user compared a contributor's zero-copy against the direct-read line. Recorded with
attribution and evidence class, because it changes two entries we published as dead.

## His route (card heap + card-side copy of dirty ring runs)
- The game's memory is opened as a card heap; the CARD copies the changed parts of the ring
  to its own memory (CopyBufferRegion), instead of our CPU copying them up.
- He still ASKS the write watch what changed.
- MEASURED (his numbers): ~3.5-3.9 MB/frame over this route; asking costs ~4.5 ms/frame.
- NO WIN YET: "placement + asking stack ~1-2 ms over the no-placement baseline (~42.4 ms)".
- A road-texture picture problem is still open.
This is the same shape as our L0 DMA route, and the same asking cost we measured.

## The route he is missing: the ring block in PC memory read by the card DIRECTLY
- `HOST_POOLS=1e8649f`, 35 -> about 25 ms (MEASURED on that line).
- His graveyard lists it as dead, quoting OUR published entries:
  - G-5: "the upload pool is a multi-allocation placeholder (5 pieces), so ... no single
    reservation matches"
  - OP-6: give-back cannot restore the placeholder.
- How that line got past it: NEVER LET THE FIVE PIECES EXIST.
  - When the game asks for the 185 MB block (the reservation at title+0x1e8649f),
    `barpool::make` answers with ONE allocation of ours: committed whole, below 2^37, opened
    as ONE card heap.
  - xmem then turns the game's own operations on that block into NO-OPS: splitting it, its
    VirtualProtect, and mapping physical pages into it.
  - So the card reads the ring where the CPU wrote it. Nothing copied, nothing asked of the
    write watch, nothing guarded.

## WHERE THIS ROUTE ACTUALLY LIVES (verified, do not overclaim)
- Present in the reference package `ref\wt-memory-source-20261202\package_wt_memory_source\wt_native`
  (barpool / ringhook / xmem / HOST_POOLS / 1e8649f hits across shadow.rs, host.rs, inplace.rs,
  ringbook.rs, watch.rs, xmem.rs, memory-at-the-source.md).
- NOT in our current build. Our tree at 9207eb3 has `placeonion.rs` with `ring_wanted` /
  `attempt_ring` for site 0x1e8649f (~185 MB), and that ring-host gate is still BLOCKED by the
  multi-allocation pool. No `HOST_POOLS`, no `barpool` in our crates.
- So: the route is DEMONSTRATED on the reference line, and NOT yet re-implemented in our build.
  Ideas-only rule applies: re-implement behind a switch, never copy or merge, credit the
  contributor for friend/* work.

## CORRECTION to our published record (G-5 and OP-6)
Both were I_Lim (implementation), never H_Lim. Our graveyard presented them as dead ends. A
route past them is now demonstrated: substitute ONE committed allocation for the five-piece
placeholder at reservation time, and no-op the game's split / protect / map operations on it.
The correct entry is "broken by single-allocation substitution + xmem no-ops on the reference
line; not yet re-implemented in our build", not "dead". This is the fourth time a declared
block has been broken, and the H_Lim/I_Lim/U_Lim rule exists precisely for this.

## Correctness implication (his G-3 / our OP-1)
His worry: a card copy reads the game's memory LIVE, so it is not a snapshot. For the
DIRECT-READ route that worry dissolves: the card reading the game's memory directly IS how the
console works, and the game's OWN FENCED REUSE of ring chunks keeps it correct. The ordering
obligation is discharged by the title's fencing, not by our snapshot.
For the COPY route (his, and our L0 DMA) the ordering obligation still stands: a queued copy
consumes at execution, so completion told before consumption is still the hazard. The Lean
model's `ContractAccepts` / `CompletionSafeL` remain the right statement for that route, and
`RelevantDone` now has a concrete candidate answer for the direct-read route: the title's own
fenced ring reuse. That is a reported mechanism, not yet verified by us.

## Lessons that came with the direct-read route (MEASURED on that line)
1. PC MEMORY, NOT CARD MEMORY. Our own code reads descriptors out of the ring on the CPU. In
   card memory those reads made frames take 800 ms or more (runs barup5 and rring7).
2. Cached pages cost the card more per draw than write-combined ones (~1.7x), but the net is
   still about 10 ms better.
3. BELOW 2^37, or shaders that read memory by address read zeros.

## Writer coverage he lacks
He hooks the bump allocators' slow paths, the chunk take and give-backs, and the per-pass
writer. He does NOT read the second allocator, the two-ended ring per buffer kind (cursors at
+0x77ae340), which held about 60% of the faults in the rest of the buffer. He does not hook the
transform-job writer either. The reference line covers about 99.9% of the guard faults in the
buffer.

## What this means for our priorities
- The direct-read route is the large prize (35 -> ~25 ms) and it removes the asking cost
  entirely, which is the ~4.5 ms/frame he pays and we pay.
- It is an I_Lim re-implementation task behind a switch, not a hardware wall.
- The PB-14 L5 pipeline in flight is unaffected: it is the span admission predicate, which
  both routes need.
- Do not conflate the road-texture picture problem (his, open) with our confirmed put-back
  lost-write mechanism. Different mechanisms, neither proven to be that picture.

## CORRECTION (2026-12-02, after the reference extraction RING-ROUTE-REFERENCE-1.md)
- The figures "~99.9% of guard faults" and "~60% of the remaining faults" in this note came
  from the user relay, NOT from the reference package. Withdrawn as package measurements.
  Package facts (MEASURED on its runs): the ring is 84-85% of ALL guard faults; with the ring
  out of guards, 247 -> 8 faults/frame (launcher) and ~15 (mover scene); the instruction book
  MISSES 4.8-6.6% at best.
- THE DIRECT-READ HOST POOL NEEDS NO INSTRUCTION BOOK AND NO GUARDS. No landing copy exists
  on that route, so the put-back hazard does not arise. The elaborate writer book belongs to
  the separate MIRROR line, which is PARKED. The two must not be conflated.
- The fenced-reuse correctness claim is NOT proven by a must-fail test and the reference
  picture check for this route is not recorded: U_Lim under our completion timing, not H_Lim.
- The VirtualProtect no-op in the reference is exported ONLY under VICTORY_SOFT_VIEWS, which
  its launcher does not set. Substitution window is [4 GiB, 2^37 - 64 KiB), gated on null
  base + size >= 64 MiB + caller RVA, intercepted BEFORE the placeholder logic.
- Caching: cached by default, WC only via HOST_POOLS_WC=1; cached costs the card ~1.7x per
  draw, accepted to keep CPU descriptor reads fast (rring7: rd.buffer 0.3 -> 69 us, ~40k
  calls/frame when the ring was in card memory).
