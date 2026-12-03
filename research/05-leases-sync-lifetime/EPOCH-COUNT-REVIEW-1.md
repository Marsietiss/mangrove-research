# EPOCH-COUNT-REVIEW-1: independent review of 2aca166cc (CONDUCTOR step 6)

Reviewer: Sonnet agent, read-only. Author: Codex session. Parent c651a290e. Nothing built or run.
Sources: code graph NOT used as a tool (git show/grep at 2aca166cc; the graph is a snapshot at the parent and every
changed function here is a leaf with one or two call sites, read directly). Kit graph skipped: nothing title-visible
is claimed (all new paths are diag counters or a default-off switch). Exa skipped: no D3D12 behaviour question.
Labels: CODE read in the diff or tree, KIT, MEASURED, EXA, GUESS.

## Verdict: RUN WITH CHANGES (count run only, VICTORY_L0_EPOCH_CLASS unset)

The off paths are byte-identical and the counters are cheap. But the "ring" the counters read is any opened L0 heap,
not the 27 MiB GPU-RO ring, and the ms are upper bounds with no label. Fix P1-1/P1-2 first (about 30 lines, no routing),
or read the line knowing it over-credits the ring. The commit does not build the in-game PB-23 canary the board asked
for (P1-3); it is not a PB-23 count.

## Off = byte-identical (CODE): holds
- host.rs: every new block is behind `l0_ring_count()` (OnceLock bool: `low_l0_dma() && VICTORY_L0_RING_COUNT==1`).
  `ring_of` returns (0,0,0) first; `l0_ring_begin` short-circuits on the count; `l0_ring_add` re-checks. No lock, walk
  or alloc when off. The land refactor (`let merged = ...; put.fetch_add(merged)`) is the same call order.
- shadow.rs:8039 gate: `!l0_epoch_class() || ...` short-circuits when off, `stable` is not even loaded.
  `L0Dma` gains one AtomicBool (not title-visible).
- send.rs `pooled()`: same lock, same filter/min_by_key/swap_remove as the old inline block; `memory()` unchanged
  otherwise. Same lock scope, so SPARE order is unchanged.
- Lock order (CODE): the new code takes no lock. `l0_ring_span` reads `self.card.l0_dma` (plain Option). Nothing is
  added to the frame-path hold times. When on: a Vec alloc in `pieces_of` per ring run/range and an `Instant::now` per
  ring landing, GUESS under 0.05 ms/frame (115-147 runs).
- Nothing title-visible changes; with the class switch off the route is today's.

## P1 findings

### P1-1 "ring" = every opened heap, not the GPU-RO ring (shadow.rs:7932-7943 `l0_ring_span/covers`, used at all 9 host.rs sites)
CODE: `l0_ring_covers` is true for any shadow with `card.l0_dma.is_some()` and any overlap with `[off, off+span_len)`.
It does not look at `allow_uav`/`range_is_gpu_readonly`/`written`/`changes_only` (the inputs of `l0_run_allowed`), nor at
the span size. The line header says "the opened heap's own span", the board and REFUTE-B P1-1 mean the 27 MiB GPU-RO ring.
Sequence: a small CPU-uploaded buffer opens a heap (whole-buffer path, `off 0`), its compares/fetches/landings are all
credited to "ring"; the trim's value is overstated, and nothing in the line says how many buffers contributed.
Smallest fix: in `l0_ring_span` (or one new `l0_ring_counts(from,to)`) also require `span_len >= 16 MiB` and, when
`allow_uav`, `range_is_gpu_readonly(start,from,to)`; or add `span_len` MiB to the L0_DMA "opened" log so the reader can
tell. Must-fail: extend `ring_attribution_counts_only_the_opened_span` with a second shadow of span 1 MiB that has a
heap: its landing must add 0 to L0_RING (today it adds).

### P1-2 the ms are upper bounds, the line prints them as exact (host.rs:10289-10296, 10683-10700, 10332-10360, 10377-10384)
CODE. (a) FETCH_US: the whole plan's fetch wait `us` is credited to the ring if ONE ring piece is in the fetch; the
fetch also carries every other buffer's pieces. (b) LAND_US: one `Instant` per landing run, and a run holding one ring
piece and ten others is timed whole; in the `land::each` jobs the per-thread elapsed are summed, so the figure is CPU
time and can exceed wall time. The merged bytes are split by byte share (`ring_landed`): the comment says estimate, the
line does not. (c) COMPARE_PASSES (batched): a group with any ring range adds the group's full pass count (comment
says upper bound; the line does not). (d) HASH_PASSES counts a whole run as one pass when it merely overlaps. (e) No ms
at all for the compare/hash passes (GPU), descriptor-sync or the flight wait, which REFUTE-B P1-1 listed as part of the
trim's prize (14.3 ms landing, 10.2 ms copy-back, 6.9 ms fetch waits were the unattributed totals).
Smallest fix: print the denominators beside each figure (total fetch pieces/bytes/waits, total landed bytes: the
existing CARD_STATS/COPY_BACK_WAIT numbers) and the ring byte share, and add "(upper bound)" to FETCH/COMPARE; prefer
FETCH_US scaled by ring_bytes/total_bytes. Must-fail: a unit test of `ring_landed` with ring 1 MiB of an 8 MiB run
and merged 800: LAND_MERGED must be 100 (the arithmetic is right today; the test pins it).

### P1-3 the PB-23 count is not in this commit (scope check, CODE)
fence.rs and queue.rs are untouched: no destination-vs-snapshot compare at the flight's own fence, no hook at the
single signal sink (fence.rs signal() ~L231 + set_event), nothing counting 4096-mismatch contamination in game. The
design's COUNT scope says "classifier/canary fixes" (the card test canary), which is what was done, and the commit
message does not claim more. So the run of this commit answers the trim-value question only; it cannot say whether
the road quilt is L0 contamination. Do not read a zero in the ring line as "no contamination".

## P2 findings

### P2-1 the card canary no longer exercises the production gate (inplace.rs:~2432-2434)
CODE: `class_on = true; routes_l0 = |s| !class_on || l0_epoch_permits(s)` is a local copy of the predicate, and the
rig records from `up_a` or `placed.buffer` by hand. Case A (mutable) passes by construction; it would pass if the
production gate were deleted (`!routes_l0(false)` only tests `l0_epoch_permits`, a one-line `stable`). The real gate
test is `epoch_classifier_admits_only_a_stable_source` (shadow.rs): good, it drives `card_l0_dma_allows` with a
positive (declared) and a knock-out (mutable) and the class-off case. Hence the canary's value is the pins A3/B2 only.
Also the mismatch count (`compare_bytes`, board must-have "4096 mismatches") was dropped from the pin: A3 asserts
`got3 != recorded3 && got3 == rewritten`, a boolean. Fix: keep `compare_bytes(&recorded3,&got3,..)` and assert it is
> 0 and print it. Must-fail: delete the epoch_ok term in shadow.rs:8039; only the shadow.rs test fails, so keep both.

### P2-2 `a_flights_snapshot_is_in_no_pool_until_its_fence` (send.rs:~790-833) proves the pool, not the lifetime
CODE: it constructs a Memory by hand and walks `give_back`/`pooled`; the first assert compares `spare_held()` with
itself. It would pass if `card_done` gave memory back early (give_back at host.rs:9909 is the real fence point, called
after `looks.read()`; I checked it is the only caller and that a dropped plan leaks instead of returning, which is
safe). It also uses the process-global `SPARE`: any parallel test that gives back or takes memory moves the counts, and
`absent` (no pooled 4096) breaks if another test left a 4096 buffer. Flaky under `cargo test` threads, GUESS. Fix:
`#[serial]`/the `warp_turn()` guard used by the shadow tests, and assert on the pointer identity of `taken`. The design
claim itself (snapshot copied in `take`/`run_job` before record; no recheck-before-submit exists: grep "recheck" finds
only the new comment) is CODE-true.

### P2-3 class switch = L0 off, not a classification (shadow.rs:7945 `declare_l0_stable`, dead_code)
CODE: nothing in tree calls it outside tests, so `VICTORY_L0_EPOCH_CLASS=1` admits no run at all. That is a routing
change (REFUTE-A said "equals A for every source") and costs the snapshot copy, about 0.45 ms/frame for 2.8-3.8 MB
(THEIRS/MEASURED in REFUTE-B). Fine as a switch; but the count run must NOT set it (the compare/fetch/landing work in
the span would then be counted on a different route than the one the trim removes). `stable` is permanent once
declared, never reset (REFUTE-A P1-4 staleness): acceptable while it has no caller.

### P2-4 heap-less ring reads as zero (CODE)
If the whole-buffer and per-run opens fail (`no_candidate`, `host_refused`), `l0_dma` is None, the ring's work is
uncounted and the line shows zeros. Read the L0_DMA line's "opened" count before trusting a zero.

## What I tried and could not break
- Off path: grepped every new call for an unguarded alloc/lock/Instant: none. `l0_epoch_class()` and
  `l0_ring_count()` are OnceLock-cached; the thread-local test override is `cfg(test)` only.
- Overflow in `ring_landed` (`merged * bytes / all`): u64, GB-scale, no overflow.
- `l0_ring_pieces` with `card_run(0, usize::MAX)`: `to.min(b)` clamps and `to > len` returns 0; no panic.
- Double counting of COMPARE_PIECES at the two sites: they sit beside the existing CARD_STATS[2] adds, same ranges.
- `pooled()` vs old `memory()`: identical selection; no new window where a held snapshot is visible to a prepare.
- Classifier gate: knock-out of `l0_epoch_permits` or of the `epoch_ok &&` term makes
  `epoch_classifier_admits_only_a_stable_source` fail on the stated assert.

## Tests for MAX (run, not run by me)
`python -I tools/check.py <W>\build-substrate-wire --base C` with the groups holding `l0_dma_tests`, `send::tests`
and the inplace card canary (WARP); expect new failures only if the P2-2 test is flaky. Quote its WORKBOARD line.

## Run recipe if MAX accepts
VICTORY_LOW_L0_DMA=1 VICTORY_L0_RING_COUNT=1, VICTORY_L0_EPOCH_CLASS unset; apply P1-1 first or divide the line's
figures by the buffer share; read the "L0_RING per frame" line next to the L0_DMA line (opened count, bytes).

---

NOTE (second reviewer, 08:3x, independent): this review was kept as written. The second independent review is
`EPOCH-COUNT-REVIEW-2.md`; it reaches P1-1 and P1-2 above independently and adds a NEW P1-3: the two new switches
(`VICTORY_L0_RING_COUNT`, `VICTORY_L0_EPOCH_CLASS`) are read in production code with no launch_var! declaration and
are not on docs/switches-unregistered.txt, so switches::tests::every_victory_variable_read_is_declared fails (the menu
group was not run by the 08:27 check). The worktree is also ahead of 2aca166cc and is not covered by either file.
