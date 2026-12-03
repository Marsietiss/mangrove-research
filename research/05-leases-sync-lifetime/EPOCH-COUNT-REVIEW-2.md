# EPOCH-COUNT-REVIEW-2: independent review of 2aca166cc (CONDUCTOR step 6)

Reviewer: a second review sub-agent, not the author (a CODEX session). Documents only: no build, no cargo, no
game run, no commit, no push, no subagent. Target `max/substrate-wire` 2aca166cc on c651a290e, 4 files
(shadow.rs, host.rs, host/send.rs, inplace.rs, +670/-74), read in `work/build-substrate-wire`.

Sources, in the required order:
- graphify-code: the refreshed snapshot `work/docs/graph/src-current/graphify-out/graph.json` (c651a290e) WAS
  used: `card_l0_dma_allows` is a node at shadow.rs:7841, its neighbors are `range_is_gpu_readonly`,
  `l0_run_allowed`, `send_changed`; `l0_dma_let_go` at shadow.rs:1462. The new symbols (ring_stat, l0_ring_*,
  l0_epoch_permits, pooled) are not in the snapshot (it predates the commit), so every line was read in the
  worktree at 2aca166cc.
- graphify-kit (GDKX 10.0.26100.9661): `XMemVirtualAlloc` (degree 23) and the "Memory coherence and access
  flags" section exist; no rule surfaced binds a direct GPU read of CPU-written memory to a source epoch. KIT
  SILENT on PB-23, as the two refutes recorded. No kit text is copied here.
- graphify-notes: the notes graph has EPOCH-1-REFUTE-B; no design contradicts this review.
- Exa: NOT connected in this session. No web fact was used.

Labels: CODE = read at 2aca166cc; MEASURED-THEIRS = a number from REFUTE-B or the live log, not re-taken;
DESIGN = a document's claim; KIT; GUESS.

Note on REVIEW-1: `EPOCH-COUNT-REVIEW-1.md` (another reviewer, 08:35) already existed when this review started.
It was NOT overwritten. Where this review reaches the same finding it says so; where it adds one it says NEW.
The worktree also has uncommitted changes on top of 2aca166cc (see the last section), which are not the target.

## Verdict: RUN WITH CHANGES (count run only, VICTORY_L0_EPOCH_CLASS unset)

No P0. The count stage does what SCOPE 1 to 4 say on the off path, the epoch gate is a real explicit
declaration and admits no mutable source, and the snapshot lifetime is the existing, sound one. But three P1s
must be settled before the line is read as the trim's value: the "ring" is any opened heap (P1-1), the ms are
upper bounds printed as exact (P1-2), and the two new switches are undeclared so the repo's own switch test
fails (P1-3, NEW). Fix P1-3 first (two lines); fix P1-1/P1-2 or read the line as an upper bound.

## P1 findings

### P1-1 the attribution domain is every opened L0 heap, not the GPU-RO per-run ring (same as REVIEW-1 P1-1)

CODE. `Shadow::l0_ring_span` (shadow.rs:7936-7943 at 2aca166cc) returns `(l0.off, l0.off + l0.span_len)` for
any shadow whose `card.l0_dma` is set. It does not look at `allow_uav`, the memclass GPU-RO look, `written`,
or the span size, and it does not exclude the whole-buffer open (`off == 0 && span_len == len`). The opener
tries the whole buffer first and falls back to one run (CODE, `try_open_low_l0_dma_on`; the L0_DMA line counts
"whole-buffer refused" and "per-run fallback opened"), so a whole-buffer heap is a real state.

Sequence (GUESS title, CODE anchors): an ordinary CPU-uploaded, non-shader-writable buffer of 16 MiB or more
opens a heap whole (`off 0`), or a small non-UAV buffer opens a per-run heap. Every compare pass, fetched
piece and landing on that span is then added to L0_RING. The line says "on the opened heap's own span" and
EPOCH-COUNT-1 says "it is NOT the whole buffer", but the code has no such test; the trim's value is
over-credited by every non-ring heap that opens in the run.

Smallest fix: restrict `l0_ring_span` to the proven GPU-RO per-run heap: `allow_uav`, `span_len >= L0_DMA_MIN`
(16 MiB), and not `off == 0 && span_len >= len`. The author's uncommitted `l0_is_ring` does exactly this, but
it is not in the reviewed commit. Must-fail: the existing `ring_attribution_counts_only_the_opened_span` must
gain a second shadow with a 1 MiB span (or a whole-buffer span) whose landing adds 0; today it would add.

### P1-2 the ms are upper bounds, the line prints them as exact (same as REVIEW-1 P1-2)

CODE. (a) FETCH_US: the whole fetch plan's wait `us` is credited to the ring when one piece is a ring piece,
and the plan carries every other buffer's pieces (host.rs:10289-10305, 10683-10700). (b) LAND_US: one Instant
per landing run or per piece; a run holding one ring piece among others is timed whole, and the `land::each`
jobs sum per-thread elapsed, so the figure is CPU time and can exceed wall time (host.rs:10332-10360,
10377-10384, 10725-10755). The merged bytes are split by byte share (shadow.rs `ring_landed`, the comment says
estimate) but the line does not. (c) COMPARE_PASSES in the batched group path adds the group's full pass count
when any range is a ring range (host.rs:9716-9735; the comment says upper bound, the line does not). (d)
HASH_PASSES counts a whole run as one pass on overlap (host.rs:9620-9628). The line has no denominator and no
byte share, so a reader cannot scale it down. Also absent: descriptor sync and the flight wait, both listed as
trim work in REFUTE-B P1-1.

Smallest fix: print the denominators and the ring byte share beside each figure (the existing CARD_STATS[2],
COPY_BACK_WAIT and landing totals are the denominators), and mark FETCH/COMPARE/LAND as upper bounds. The
author's uncommitted change adds exactly these denominators and the "EVERY ms BELOW IS AN UPPER BOUND" text;
not in the reviewed commit.

### P1-3 the two new switches are undeclared, so the repo's switch test fails (NEW)

CODE. `l0_ring_count()` reads `std::env::var_os("VICTORY_L0_RING_COUNT")` (shadow.rs:1181) and
`l0_epoch_class()` reads `"VICTORY_L0_EPOCH_CLASS"` (shadow.rs:1565), both in production code. Neither has a
`victory_core::launch_var!` declaration beside it (grep: none) and neither is on
`docs/switches-unregistered.txt` (grep: absent). `victory-gpu/src/switches/scan.rs` counts every whole
`VICTORY_*` string literal outside test code as a read, and
`switches::tests::every_victory_variable_read_is_declared` fails on an undeclared, unlisted name. So a full
`cargo test -p victory-gpu` (the menu group) fails on this commit, and on the current worktree too.

Why the quoted check missed it: `tools/check-groups.json` selects the menu group only by paths under
`crates/victory-gpu/src/switches`, `host/modmenu`, `perf.rs`, `docs/menu-look`, with filters `switches::`,
`host::modmenu`, `perf::`. The changed paths (shadow.rs, host.rs, host/send.rs, inplace.rs) select no group
whose filter matches `switches::`, and the 08:27 check line lists no menu group. "NO NEW FAILURES" is true
only for the groups it ran.

Smallest fix: `victory_core::launch_var!("VICTORY_L0_RING_COUNT", "", "...")` and
`victory_core::launch_var!("VICTORY_L0_EPOCH_CLASS", "", "...")` beside their reads, then regenerate the
switch index and its goldens (the build script writes the index and docs/switches.md). This is a gate
failure, not a data-loss path, but the branch is not "check clean" until it is fixed.

## P2 findings

1. The L0_RING line sits inside `late_line` after `if !late() { return; }` (host.rs:7333, 7481), and inside
   the `low_l0_dma()` block. So the line appears only when `late()` holds: relay on (default, off with
   `VICTORY_RELAY=0` or `VICTORY_KEEP_SNAPSHOTS=1`) or `VICTORY_LATE_WAIT=1+`, and never with
   `VICTORY_GPU_TIMING`. EPOCH-COUNT-1 says only `VICTORY_LOW_L0_DMA=1` plus `VICTORY_L0_RING_COUNT=1`. The
   substrate rig has relay on by default, so the line arrives there; a count run that turns relay off gets no
   line and no counter reset. Fix: print it from the always-on stats path, or state the relay precondition.
   (The existing L0_DMA line has the same gate, so this is precedent, not a regression.)

2. The new must-fail `host::send::tests::a_flights_snapshot_is_in_no_pool_until_its_fence` is outside every
   check group's filter: the shadow group is selected by the `host/` path but runs only `shadow::`, and no
   other group matches `host::send::`. The author's mutation claim is credible but is not backed by the quoted
   check line. Fix: add `host::send` to the shadow group's filters (or a group for host/send.rs).

3. The classifier test's "outside the heap's span, refused" case uses a run that is also past the copy's end
   (`card_l0_dma_allows(MIB, MIB + 4096)` with `len = MIB`), and the class is on with a mutable source, so the
   epoch gate refuses it before the span rule is reached. The assertion is vacuous as a span test; the span
   rule is covered by `l0_run_allowed_refuses_a_run_outside_the_opened_span`, kept. Fix: use a declared shadow
   with `len > span` for the span case.

4. The canary docstring still says "The A FAIL is the finding" and describes A as the direct copy from a
   reused ring, while A now runs the snapshot path and passes; A3 is the pin. Fix the text (no code change).

5. The snapshot test constructs a Memory by hand and its first assert compares `spare_held()` with itself, so
   it does not prove that a prepared submission's memory is absent from the pool; it proves the `pooled`
   helper. It also assumes no other 4096-byte memory is in the global SPARE (any test that leaves one breaks
   `absent`) and it silently returns when `warp()` gives no device. The groups are single-threaded today, so
   it is a latent flake and a vacuous pass, not a failure seen. Fix: assert the pointer identity of `taken`
   and guard with the same turn/serial helper the shadow tests use.

6. `declare_l0_stable` is silently lost if called before the heap is opened (it writes through
   `card.l0_dma`, which may be None) and `stable` dies with the heap. Fail-closed (safe), but a trap for the
   future WT-A1 caller. Fix: keep the declaration on the Shadow and carry it into each open, or say in the
   doc that it must follow the open.

7. "Off = zero overhead" is not literal: with the count off, `ring_of` is still called per landing run and
   `l0_ring_begin` per landing piece (a call plus a OnceLock read each), and `l0_epoch_class()` is read per
   gate look. No atomics, no line, no alloc (the Vec in `pieces_of` is inside the on path only). Negligible,
   but the doc should say "no counting, no line, same output", not "zero overhead".

## The classifier (SCOPE 2): holds

CODE. The gate is `epoch_ok = !l0_epoch_class() || l0_epoch_permits(stable)` in `card_l0_dma_allows`
(shadow.rs:8047), and with the switch off it short-circuits to the same `l0_run_allowed` call with the same
arguments as before, so the route is today's, byte for byte. Every L0 layout decision goes through
`card_l0_dma_allows`: send.rs:455 (the `l0` closure, both the one-pass and the normal layout) and
`laid_out_with`; `chunk_layout` passes `|_,_| false`, so it never admits. The only writer of `stable` is
`declare_l0_stable`, and no production code calls it (CODE, grep). So with the class on no mutable source is
admitted; the only admitted sources are ones a future WT-A1 caller declares, and that is an explicit
declaration, not a past heuristic. The unit test drives `card_l0_dma_allows` itself with a mutable negative,
a declared positive, the class-off case and a span case. The canary uses `l0_epoch_permits` directly (a
parallel call of the same predicate), so a broken wiring inside `card_l0_dma_allows` is caught only by the
shadow test, not by the canary (P2-3 above; REVIEW-1 P2-1 said the same).

## Snapshot lifetime (SCOPE 3): holds

CODE. The only functional change is `send::pooled` (send.rs:144-154), extracted from `memory()` with the same
filter, min_by_key and swap_remove, and the same lock scope. A submission's Memory is taken in `prepare` and
stays in `Own`; it is in no pool, so no other prepare can find it; it comes back only in `give_back` from
`Host::card_done` (host.rs:9904-9910), which runs after the plan has run and its results were read. The copy
into it is `take`/`run_work`, before `Own::record`, so the bytes are frozen at prepare, not at record. No
other handout path exists (`pooled` is called only from `memory`). I found no early reuse and no leak (a
dropped plan leaks rather than returning the memory, which is safe). The doc's "no recheck-before-submit in
tree" is CODE-true: `Own::record` copies from the snapshot, there is no source re-read.

## Ring counters: pairing and double counting (SCOPE 1)

CODE. Begin/note are paired: `l0_ring_note` is called only after `l0_ring_begin` returned Some, and the
chunked path's `ring_of`/`began`/`ring_landed` is the same shape. The two COMPARE_PIECES sites
(host.rs:10097, 10628) sit beside the two CARD_STATS[2] adds in the two exclusive back paths (card_back and
relay_card_back), same ranges; the two COMPARE_PASSES sites (9695, 9718) sit beside the two CARD_PASSES[2]
adds in exclusive branches of the record path; FETCH_* sits beside COPY_BACK_WAIT at both sites. I found no
double count. The span test pins the span, the pieces and the off case.

## The canary (SCOPE 4): the fixes are there

CODE. Every comparison is destination versus the recording/snapshot at that submission's own fence (the A,
A2, A3, B and B2 cases; each case records, rewrites only in A3, executes and waits, then fetches). The "or the
source" criterion is gone. A (mutable) takes the snapshot path; A2 (immutable) routes direct and is the
positive control; A3 (labelled stable, rewritten) reaches the newer epoch and is kept as the PB-23 pin; B
(two mutable flights) holds one snapshot each; B2 (two direct flights on one slot) cross-contaminates and is
kept as the two-flight pin. The class is injectable through a local bool and the same predicate. The test is
`#[ignore]`, opens its own card device and is outside every perf arm; no in-game readback was added. B2 is
deterministic (both direct copies execute after the rewrite, per the rig's record/execute split). The
real-card PASS is the author's claim (MEASURED-THEIRS), not re-run here.

## Must-fails (read, not executed)

Statically, each claimed mutation fails the stated assertion: `l0_epoch_permits -> true` fails
`!l0_epoch_permits(false)`; `-> false` fails the immutable positive and the declared `card_l0_dma_allows`;
`pooled` handing out without removing fails `flying[0] < pooled[0]` or `absent`; CASE A copying from the live
source fails `a_recording`; an `l0_ring_span` returning the whole buffer fails the span asserts; ignoring the
count switch fails the off assert. I could not execute them (documents only). The `#[ignore]` canary was run
by the author on the card; that PASS is not re-taken.

## What I could not break

- The classifier gate: no mutable source can be admitted with the class on (all layout goes through
  `card_l0_dma_allows`, `stable`'s only writer has no production caller); the class-off path is the same call
  with the same arguments.
- The offset and containment: `l0_source_offset` and `l0_run_allowed` are untouched; `l0_ring_pieces` clamps
  `to` to the span and returns 0 past `len`, so no panic and no out-of-span count (it can over-count a piece
  that straddles the span edge only if the span is not 64 KiB aligned; the live ring is aligned).
- The snapshot lifetime: pooled memory is unreachable until `card_done`; the refactor is behavior-identical.
- The off path: no routing, trim or WC-ring change; no new lock; SPARE's order unchanged; the frame line and
  the atomics exist only when the count switch is on.
- Double counting: each counter mirrors an existing counter at the same event; the back paths are exclusive.

## What I did not check

- No build, cargo, test or game run. The check line, the mutation results and the card PASS are the author's
  (MEASURED-THEIRS). The switch-test failure is read from scan.rs and the test source, not run.
- The count line's magnitude: whether the 27 MiB ring really carries the 489 compare passes, 11,786 pieces,
  6.9 ms fetch waits, 10.2 ms copy-back and 14.3 ms landing of the live run; unmeasured until the count run.
- The 27 MiB heap's `off` and `allow_uav` (REFUTE-B says off 0 and GPU-RO; not re-derived), and whether any
  run opens a whole-buffer or non-UAV heap (P1-1's premise).
- The uncommitted worktree changes (below) beyond reading them.
- Descriptor sync and the flight wait, which the trim also deletes and the line does not count.
- Exa (not connected). The kit section on memory coherence was located but not used as a rule; KIT SILENT.

## The worktree is ahead of the commit (not reviewed here)

At this review the worktree had uncommitted changes on top of 2aca166cc: host.rs (+20/-15) and shadow.rs
(+121/-3) as of the last read, and the author is still editing. They add `l0_is_ring` (P1-1's fix shape),
`ring_fetched`, the denominator counters (FETCH_PLAN_BYTES, FETCH_SCALED_US, FETCH_ALL_WAITS/US,
LAND_ALL_BYTES/MERGED), and the "EVERY ms BELOW IS AN UPPER BOUND" wording (P1-2). They do NOT add the
`launch_var!` declarations (P1-3), so the switch test still fails there. Review the commit and the worktree
separately before any build; do not treat this review as covering the uncommitted delta.

## Run recipe if MAX accepts

`VICTORY_LOW_L0_DMA=1 VICTORY_L0_RING_COUNT=1`, `VICTORY_L0_EPOCH_CLASS` unset, relay on (the rig default;
do not set `VICTORY_RELAY=0`, `VICTORY_KEEP_SNAPSHOTS=1` or `VICTORY_GPU_TIMING`), and read "L0_RING per frame"
next to the L0_DMA line's opened count and bytes. With P1-1 unfixed, read every figure as an upper bound over
all opened heaps, not as the ring's own.