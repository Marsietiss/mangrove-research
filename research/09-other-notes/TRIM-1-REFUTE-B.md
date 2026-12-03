# TRIM-1-REFUTE-B: independent refute of ZEROCOPY-TRIM-1 (lens B: cost, evidence, can the tests fail)

Review sub-agent, NOT the author. Documents only: no build, no cargo, no test, no game run, no commit,
no push, no subagent. Target `ZEROCOPY-TRIM-1.md` on base `max/substrate-wire 3057a2c47`, read in
`work/build-substrate-wire` (HEAD 3057a2c47, clean except untracked `graphify-out/`). Anchors:
`EPOCH-1-REFUTE-B.md` (cost), `EPOCH-COUNT-REVIEW-3.md`, the live run
`rel045-dev2-check/substrate/bvh-runs/20261202-085042-mangrove-series-s-play/victory.log`, and the
code at 3057a2c47.

Labels: CODE = read at 3057a2c47; MEASURED-HERE = a number read from the run log on disk, not
re-taken; DESIGN; THEIRS (quoted, not re-taken); KIT; GUESS.

Sources, in the required order. graphify-code (project path `work/build-substrate-wire`, 21246 nodes):
`l0_ring_count` is a node (shadow.rs L1163 in the graph, L1163 again in this tree), `relay_card_back`
is `.relay_card_back()` (host.rs L9987 in the graph, L10037 in the tree), `relay_worker` at host.rs
L7158. The graph is a snapshot and its lines are stale against the tree, so every claim below was
re-read in the worktree. graphify-kit (GDKX 10.0.26100.9661): the memory-coherence section was read;
it binds CPU-written, GPU-read memory to a write barrier and a GPU cache flush and says nothing about
a source that is rewritten after our record; KIT SILENT on the epoch and on the host heap API, as
REFUTE-B recorded. graphify-notes: `EPOCH-1-REFUTE-B`, `EPOCH-COUNT-REVIEW-3` and `RING-PUTBACK-1`
are the notes this review leans on. Exa is NOT connected in this session; no web fact was used and no
kit text is copied here.

## VERDICT: BUILD WITH CHANGES. Build the first step only (no fetch and no land of GPU-RO ring
## pieces, compare kept), and park the rest of the design. Against the brief's three words this is a
## BUILD, not a park, because the first step is the confirmed RING-PUTBACK-1 data-loss fix, whose
## correctness rests on the GPU-RO classification that already exists, not on the unproven epoch.

The design as written does not have a 1.5 ms frame case. Its saving (fetch, landing, compare) is
mostly work on the relay thread, which the same run shows 22 ms idle beside the submitter and which
no settle waited for; its new cost (the snapshot re-add) is a CPU copy on the preparing path. Netting
those two numbers mixes a thread that is not the critical path with one that is. The value may be
zero or negative. The delete list also reaches into the send/freshness path (three of nine named
functions) and deletes the compare, which is the only in-game detector of the wrong-epoch byte the
design's own precondition is about. The first step needs none of that.

## The measured base (MEASURED-HERE, `20261202-085042`, L0 on, ring count on, shop)

- Frame: `22.8 fps, 43.8 ms/frame (22.9 preparing: copies 10.3 ms 48.1 MB, textures 0.0 ms 22.8 MB;
  12.2 on the GPU; 6.9 copying back 1.0 MB)`; late frames 43.8 to 47.0 ms.
- `L0_DMA per frame`: 3.5 to 3.6 MB in 110 to 117 runs direct; one heap opened, 27 MiB, whole-buffer
  refused, per-run fallback 1 opened.
- `L0_RING per frame` (non-zero frames): hashing 80 to 82 passes over 131 to 134 pieces, comparing 7
  to 8 passes over 861 to 862 pieces; fetching 128 to 132 pieces, 7.99 to 8.25 MB, in 1.1 to 1.6
  waits holding a ring piece (0.70 to 0.93 ms whole, 0.32 to 0.43 ms scaled by ring bytes);
  landing 128 to 132 pieces of the same bytes, 0.01 to 0.06 MB put back, 1.42 to 1.97 ms merging
  (summed over land threads); all fetch waits 11.2 to 11.8, 4.09 to 4.20 ms.
- `our passes over copies in the card's memory per frame`: 119 to 124 hash passes over 256 to 261
  pieces, 314 to 315 compare passes. So the ring is about 66% of the hash passes and about 2% of
  the compare passes.
- The relay line, which the design does not use: `the relay per frame (VICTORY_RELAY=1): 19.0 flights
  landed in 13.0 landings by the thread that copies back, beside the submitting thread; that thread
  waited 21.9 ms for the card with nothing to land and 3.9 ms for fetches of card copies' pieces, and
  was 8.4 ms landing in all (the frame line's "copying back" is its time; "settles" above are waits
  of other threads for it)`.
- The settle line, same frames: `a synchronous submission or present 0.0 ms, the card had run them
  0.0, a wait for a memory value 0.0, title memory changed under shader writes 0.0, title memory read
  12.0, a step of ours 0.0, lists in the air 0.0, bottom-of-pipe writes 0.0, a blocking fence wait
  0.0`.

## P1-1 (cost, the load-bearing finding): the net ~1.5 ms is not a frame-time figure; the saving is
## on the relay thread, the cost is on the preparing path, and the net could be negative

The design's arithmetic is fetch 0.32 + landing 1.52 + a small compare/copy-back share, minus the
snapshot re-add 0.42 to 0.49, equals about 1.5 ms on a 43.7 ms frame. Each term has a domain problem.

1. The landing 1.52 ms is, by the design's own words and by the counter (`crates/victory-gpu/src/
   shadow.rs:1221`, `ring_landed`), CPU time summed over landing calls; the run's line says "summed
   over land threads ... may exceed wall". The land pool is `available_parallelism()/4`, clamped to
   1..4 (CODE `land.rs:50-56`), so 4 threads on this 32-thread PC. A sum over 4 threads is at most
   about 0.4 ms of wall if the jobs balance, and less if the lands overlap. The design labels the
   sum honestly and then uses it as if it were wall.
2. The landing and the fetch wait are on the relay thread, beside the submitting thread (MEASURED
   relay line; CODE `host.rs:7023` spawns `victory-relay`, `relay_worker` lands flights). The frame
   line's "copying back" is that thread's time, not a serial step of the submitter. In this run the
   relay was 21.9 to 22.4 ms idle waiting for the card, 3.9 to 4.0 ms in fetch waits and 8.4 to 8.7
   ms landing, against a 43.8 ms frame and a submitter busy about 22.9 + 12.2 ms. The settle line
   shows no wait for the relay (only "title memory read" 12.0 to 12.8 ms, which a GPU-RO span does
   not feed, because no shader writes it). So the relay is not the frame's bottleneck on this scene.
3. The ring's share of the relay's work is bounded above by the relay's own landing time (8.4 ms,
   and the ring is 98% of the bytes of the runs that are timed), not by the 1.52 merge-call sum.
   Whichever bound is used, it is relay headroom, not frame time. The realized frame value is
   unproven and plausibly 0 ms here.
4. The snapshot re-add (0.42 to 0.49 ms for 3.4 MB at 7.5 GB/s, REFUTE-B) is a CPU copy at record or
   take, i.e. on the preparing path, which is on the frame path (22.9 ms of the 43.8). If the copy
   lands there, the change pays its cost on the critical path and takes its saving on a thread with
   22 ms of idle. Net negative is a real outcome.

What the trim removes on this scene, stated as what is measured: the ring's share of the relay's fetch
wait (0.32 to 0.43 ms scaled, 0.70 to 0.93 ms whole, upper bounds) and the merge calls that touch ring
pieces (1.42 to 1.97 ms CPU summed over 4 threads), plus 82 of 124 hash passes and 7 of 315 compare
passes. That is relay headroom of roughly 0.7 to 1.5 ms of summed work, not a 1.5 ms cut of the 43.7
ms frame.

Smallest fix: restate the value as "the ring's share of the relay's fetch wait and landing, upper
bounds, on a thread beside the submitter"; do not add it to a frame-time claim; and make the
must-have measurement a paired A/B on frame time at matched draws (trim off/on, same scene, same
camera), not a counter drop. If the A/B is not affordable, the honest case for the first step is
correctness (RING-PUTBACK-1), not speed.

## P1-2 (evidence/scope): three of the nine named deletions are send/freshness machinery, not the
## return path the count measures, and deleting them would break the CPU-rewrite path the trim assumes

The design names `relay_card_back` (host.rs:10037), `relay_land` (CODE: the landing inside
`relay_worker`, host.rs:10412 area), `card_back` (host.rs:10636), `landing_from` (host.rs:5693),
`compare` (host/card_steps.rs:303), `piece` (land.rs:687) and then, in the same list,
`refresh_from_writers` (host.rs:5441/5460 area), `defer_gpu_write` (host.rs:13595) and
`read_back_buffer` (host.rs:16175). The count attributes work only to the first group: fetch waits,
landing merges, compare passes. It attributes nothing to the last three, so their deletion has no
measured saving.

Their deletion is also not implied by "the ring is GPU-read-only". `refresh_from_writers` is about a
refresh of a host copy under other copies' writes (CODE host.rs:5417-5475): those are title CPU copies,
not shader writes. The ring is rewritten by the title every frame (REFUTE-B: 3.4 MB a frame dirty),
so the CPU-write ordering this path provides is exactly what a GPU-RO ring still needs. Deleting it
for the ring either costs the wait it avoids or, without a fallback, breaks the ordering.
`defer_gpu_write` declares shader writes to a host copy (CODE host.rs:13595-13610); for a GPU-RO span
it should never fire, so deleting it is a no-op, not a saving. `read_back_buffer` is a generic
readback allocation (CODE host.rs:16175) used by other features; it is not ring return-path work.

Smallest fix: restrict the trim to the return path (`relay_card_back`, `card_back`'s fetch and land,
`relay_land`/`landing_from` merge, `piece`), leave `refresh_from_writers`, `defer_gpu_write` and
`read_back_buffer` alone, and say in the text that the send side stays because the ring is CPU-
rewritten, not GPU-written.

## P1-3 (can the tests fail): the trim deletes its own fail-closed detector, so must-fail 3 cannot
## fail with the trim on; keep the compare

The design's must-fail 3 is "trim on but snapshot not epoch-frozen => road-quilt class (fail)". The
only instrument that can see a wrong-epoch byte in place is the compare (and the landing that acts on
it). The trim deletes `compare` for the ring, and the canary REFUTE-A/REFUTE-B require compares the
destination. With the trim on, the wrong-epoch byte has no detector: the must-fail is vacuous, and
the precondition "the snapshot must be epoch-correct before its machinery is deleted" has no runtime
guard after the deletion.

The compare is cheap here: 7 to 8 ring passes of 315 compare passes a frame (2%), against 82 of 124
hash passes (66%) that are also not in the deletable list. Keeping it costs little and buys the
in-game proof. This is also the shape `attr_skipped` already uses: it leaves out only the fetch and
keeps "the write guard and the watch of the copy" (CODE host.rs:4271-4276), and ATTR_SKIP mode 3
verifies fetched pieces against the CPU side.

Smallest fix: for ring pieces, skip the fetch and the land but keep the compare, and count ring
pieces whose compare says "differs" (a mismatch counter). Must-fail 3 then fails: any ring piece the
compare reports differs while the skip is on means the GPU-RO premise is wrong, so the skip must
disable itself and the run is a fail. That keeps the data-loss fix (no landing of stale bytes) while
keeping the detector, and it removes the need to prove the epoch in-game before the first step.

## P1-4 (evidence): the "ring ms counters drop" must-fail is circular, not a realized-value check

The design's must-fail "the ring ms counters drop by the trimmed amount when on" cannot measure value
as written. `ring_landed` is called only when `began` is Some, which is only when `ring_pieces > 0`
(CODE host.rs:10412-10422 area; shadow.rs:1193-1235); with the fetch removed, no call happens and the
counter is 0 by construction. `FETCH_US` is the whole wait of a plan that may hold non-ring pieces;
`FETCH_SCALED_US` is an attribution by bytes (CODE shadow.rs:1239-1256). Both are upper bounds and
both go quiet when the path is not entered, which proves absence, not a saving. A counter that drops
because the code no longer runs says nothing about the frame time; the positive control "off =>
identical machinery" is necessary but also cannot show a gain.

Smallest fix: keep the counter as a path-absence check and add the A/B arm from P1-1 as the
realized-value check. For the tests that can fail: make must-fail 1 and 2 pure-predicate tests with an
injected writer state and a mutable live-read source (the design does not say how the injection
reaches the gate; the EPOCH review already asked for this for `card_l0_dma_allows`), and add the
positive control that a shader-writable span in the same frame still fetches and lands.

## Answers to the brief's questions

1. Is the net ~1.5 ms real? No as a frame figure. The landing 1.52 is a 4-thread CPU sum on the
   relay thread, the fetch wait is a whole-plan upper bound scaled by bytes, and the snapshot cost is
   on the preparing path; the run's relay line shows 22 ms idle and no settle on it. True critical-
   path removal on this evidence: unproven, plausibly 0 to 0.7 ms; the summed relay work is 0.7 to
   1.5 ms, upper bound. The A/B decides.
2. Worth the risk vs parking? The full design, no: it deletes send/freshness machinery and the
   compare on an unproven precondition for an unproven frame gain. The first step, yes: it is the
   confirmed RING-PUTBACK-1 fix, it needs only the existing GPU-RO classification, and it pays no
   snapshot cost. The epoch authority gates the L0 live-read of mutable sources, which is a separate
   change (the snapshot), not this step.
3. Can the must-fails fail? Must-fail 1 and 2 only if the classifier is a pure predicate with an
   injectable writer state (not specified). Must-fail 3 cannot, with the trim on, because the trim
   deletes the detector; keep the compare and make it a mismatch counter. Off => identical is a
   necessary positive control; add "on, non-ring pieces still fetch and land".
4. Does the counter drop measure the realized value? No. It is path absence plus upper bounds
   (P1-4). Only an off/on frame-time A/B measures the value.
5. Is the ring the right domain, and is the snapshot epoch-correct in-game? The domain is right on
   this run: one per-run 27 MiB heap, whole-buffer refused, `l0_is_ring` true, counters non-zero
   (REVIEW-3 P1-1, re-confirmed here). The snapshot is NOT proven in-game: CARD-CANARY-1 measured the
   primitive only, the in-game contamination is unmeasured (REFUTE-B P1-4), and no road run with the
   epoch canary has been read here. So the design's precondition is unmet, which is the reason to
   build only the step that does not need it.

## P2 findings

1. Domain mismatch in the net: the snapshot re-add is 3.4 to 3.5 MB (the L0 direct bytes) while the
   fetch and landing credited to the trim are 8.0 to 8.25 MB of ring-span pieces. Subtracting one
   from the other assumes the saving and the cost scale with the same bytes; they do not (the
   snapshot covers the direct runs, the fetch covers every ring-span piece). State the two domains,
   or the arithmetic reads as tighter than it is.
2. Hashing is not in the delete list but the ring is 82 of 124 hash passes a frame. Either the hash
   stays (and the text should say why the ring is hashed every frame for no GPU write) or it is
   deleted too (and then the count should measure its ms, which it does not). No ms is printed for
   hash or compare passes; "no GPU ms" is not "no ms".
3. The compare cost is unmeasured: 7 to 8 passes over 861 pieces is small but no ms is given, and the
   design's "compare/copy-back share" of the ~2 ms is an allocation, not a measurement. The
   copy-back share (0.02 to 0.06 MB of 1.0 MB) is a byte share of a wait-bound 6.9 to 7.9 ms line,
   so scaling it by bytes is an upper bound, not a cost.
4. The road count run launched at 09:0x (`e6841f3110d7482d`, `exp-epoch-count-road.json`, board
   09:0x) is not read here. The relay/prepare balance on the road spot can differ from the shop, and
   the cost verdict should be re-checked against it before the design is final. The design quotes
   the shop run only.
5. No test that the predicate admits the live ring shape (off 0, span_len < len) for the trim
   predicate, and REVIEW-3 P2-1 already asked for that assert for `l0_is_ring`. No positive control
   that the trim leaves non-ring pieces of the same frame untouched (the off arm is a whole-switch
   control, not a per-piece one).
6. The precondition is a manual gate ("the canary passes before its machinery is deleted"), not a
   runtime check. With the compare kept it becomes one (P1-3); without it, the text should say the
   gate is a release step, not a test.

## What I tried and could NOT break

- The ring domain: `l0_is_ring` admits the live per-run heap (whole-buffer refused, 1 opened, 27 MiB,
  non-zero ring counters), and excludes the whole-buffer, small and non-shader-writable shapes
  (REVIEW-3 P1-1; the code predicates at `shadow.rs:1549` and the asserts at 13307 to 13314 hold in
  this tree).
- The landing attribution: the ring is 98 to 99% of the bytes of the runs that are timed, so the
  1.42 to 1.97 ms is mostly ring work; the defect is the parallel sum used as wall, not the
  attribution to the ring.
- The scaled fetch: `FETCH_SCALED_US` is computed in the counter from ring/plan bytes (shadow.rs:
  1239 to 1256), not from the broken printed share, so 0.32 to 0.43 ms is a sound upper bound.
- The snapshot lifetime: the upload memory is held until `card_done` (REFUTE-B, CODE), so a snapshot
  into it is a real snapshot; not re-opened.
- The off path: the design says switch-gated and the delta style is `launch_var!` off by default; no
  evidence against byte-identity, though I did not verify a switch for `VICTORY_L0_TRIM` exists (it
  does not exist yet).

## What I did NOT check

- No build, no cargo, no test, no game run. All numbers are MEASURED-HERE from the log on disk, not
  re-taken.
- `allow_uav` for the 174 MiB Card buffer: inferred from the non-zero ring count and REFUTE-B, not
  re-derived from the resource flags.
- The compare and hash CPU ms: not printed, not measured.
- The road run and any other scene: the frame/relay balance there is unread.
- The in-game epoch canary (primitive only; the road contamination unmeasured).
- procotos-art's and Prologue's numbers (THEIRS, not re-taken).
- Exa (not connected). The kit section on coherence was read; it states no epoch rule (KIT SILENT).

## Smallest buildable step (recommended)

1. Predicate: for a piece inside `l0_ring_covers` on a GPU-RO run, skip the fetch and the land (the
   `attr_skipped` shape), keep the compare, and count "ring pieces the compare reports differs".
2. Must-fail: inject a shader writer into an admitted ring span and show the fetch/land still happen
   (predicate false), or the compare reports differs and the skip disables itself; a mutable
   live-read source is never admitted; a shader-writable span in the same frame still fetches and
   lands (positive control); off is byte-identical.
3. Measure: an off/on A/B at matched draws on the same scene (the frame value), read next to the
   relay line and the settle line; the ring counters are the path-absence check.
4. Park: the snapshot, the `refresh_from_writers`/`defer_gpu_write`/`read_back_buffer` deletion and
   any live-read change until the epoch canary passes in-game over a long road session.

This is the RING-PUTBACK-1 fix and nothing more. It removes the confirmed stale landing (data loss),
needs no unproven epoch, and costs nothing on the preparing path.