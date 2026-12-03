# EPOCH-COUNT-1: the epoch count stage (built)

Worktree `build-substrate-wire`, branch `max/substrate-wire`, one commit
`2aca166cc` on base `c651a290e`. No routing change, no trim, no WC ring, no exe,
no game run, no push, no subagent. Scope from `ZEROCOPY-EPOCH-1.md` (count
stage only) and the two refutes (BUILD THE COUNT ONLY / WITH CHANGES).

## 1. Per-ring attribution counters (SCOPE 1)

The opened L0 heap's OWN span is the ring (`L0Dma.off .. off + span_len`); it is
NOT the whole buffer. New counters in `victory-gpu::shadow`:

- `ring_stat`: HASH_PASSES/PIECES, COMPARE_PASSES/PIECES, FETCH_PIECES/BYTES/
  WAITS/US, LAND_PIECES/BYTES/MERGED/US (12 `AtomicU64`).
- `VICTORY_L0_RING_COUNT=1` (default off; needs `VICTORY_LOW_L0_DMA=1`). Off:
  no atomics, no line, the old path byte-identical.
- Instrumented paths, all keyed by "the range lies in that copy's ring span":
  - compare: the rehash passes and compare passes in `Host`'s check recording,
    and the "pieces compared on the card" counter in `card_back` /
    `relay_card_back`;
  - fetch: pieces and bytes fetched back from the card, and the fetch waits
    (whole wait of a fetch that included ring pieces);
  - landing/copy-back: `card_merge`, `card_merge_relay`, `land_card`, with the
    microseconds around each merge.
- Frame line: `L0_RING per frame (VICTORY_L0_RING_COUNT=1), on the opened heap's
  own span: ...`, printed only when the count is on.

Limits, stated in the code: batched compare passes are attributed by the
group's pass count (an upper bound); a landing run's merged bytes are split by
the ring's byte share (the merge is one call per run); a fetch wait is counted
whole when the fetch included ring pieces.

## 2. The epoch classifier (SCOPE 2)

- `L0Dma.stable: AtomicBool`, false at every open. `Shadow::declare_l0_stable`
  is the only way to set it. Nothing in tree is declared stable: `memclass` is
  protection, `allow_uav`/`written` are our copy's flags, the write watch is
  history (REFUTE A P0-1).
- `l0_epoch_permits(stable) -> bool` is the pure rule (stable only).
  `card_l0_dma_allows` uses it: with `VICTORY_L0_EPOCH_CLASS=1` a mutable or
  unknown source is refused, so it fails closed to the snapshot path. With the
  switch off (default) the route is exactly today's.
- The test drives `card_l0_dma_allows` itself (not a parallel predicate):
  mutable refused, declared-immutable admitted, outside the span refused, and
  with the class off the mutable source still goes straight.
- NOT wired: no heuristic past-stability. The classifier's only input is an
  explicit declaration.

## 3. Card canary fixes (SCOPE 3)

`inplace::tests::card_l0_flight_snapshot_canary`, reworked:

- Every comparison is DESTINATION versus the snapshot/recording at that
  submission's OWN fence (each case has its own rig and fence). The old
  "the rewrite's bytes" source comparison is gone as a criterion.
- A (mutable, class on): excluded from L0, the prepare-time snapshot holds the
  recording through a source rewrite. PASS, this is the fail-closed shape.
- A2 (immutable, declared): routed direct by the same predicate, not rewritten,
  destination holds the recording. PASS, the positive control that L0 still
  works.
- A3 (pin): LABELLED stable but rewritten between record and execute reaches
  the newer epoch. Kept as the PB-23 pin: the gate, not history, is what makes
  L0 legal.
- B: two mutable flights, one snapshot each, both hold their epoch.
- B2 (pin): two direct flights on one slot, both recorded before either ran:
  flight N reads the next flight's bytes (contaminated), N+1 holds. As measured
  in CARD-CANARY-1.
- F: the ordered CPU/GPU collision, unchanged.
- No in-game readback was added. The canary is `#[ignore]`, runs in its own
  process and device, and is outside every perf arm.

Real card (RTX 5080, the test's own device): CANARY PASS, all cases as listed.

## 4. Snapshot discipline (SCOPE 4)

The in-tree snapshot path is the submission's own send memory (`send::Memory`
in `Own`): copied at prepare (`take`, before the record, which holds locks),
moved into the plan, and given back only at `card_done` (the consuming fence).
There is no recheck-before-submit in tree, so none was dropped; no live-read
bytes keep one, so there is no refusal count to add. The one change: the pool
lookup is now one function (`send::pooled`), so a memory a flight holds is in
no pool and cannot be handed to another prepare (no refresh while active). A
test pins it, and fails if the pool hands out without taking.

## What is NOT changed

- Routing: `card_l0_dma_allows` returns today's answer with the class switch
  off; L0 live-read stays as it was.
- No trim, no deletion of compare/fetch/copy-back/landing machinery.
- No WC ring (option B), parked.
- No production epoch canary (`VICTORY_L0_EPOCH_CANARY`) was added; this stage
  only attributes the existing work and gates the classifier.

## Tests and must-fail (each verified by mutation, then restored)

- `shadow::l0_dma_tests::epoch_classifier_admits_only_a_stable_source` (PASS).
  Mutation `l0_epoch_permits -> true`: FAIL at the mutable assertion.
  Mutation `-> false`: FAIL at the immutable positive.
- `shadow::l0_dma_tests::ring_attribution_counts_only_the_opened_span` (PASS):
  span, pieces, begin/note, and no counting when off.
- `host::send::tests::a_flights_snapshot_is_in_no_pool_until_its_fence` (PASS).
  Mutation `pooled` hands out without removing: FAIL ("a held snapshot stays in
  the pool").
- `inplace::tests::card_l0_flight_snapshot_canary` (real card, PASS). Mutation
  CASE A copies from the live source instead of the snapshot: FAIL ("a mutable
  source left out of L0 did not keep its recording"), the wrong-epoch case.

## Check

Run alone from the worktree, `python -I tools/check.py . --base 4030004c9`:

- 08:15 run: smoke 246/1, `modules::xmem::tests::copy_page_mappings_lets_a_title_map_run_between_ranges`
  failed at 326 ms (a load-timing bound, 270 ms) while the machine was busy; it
  passed alone on an idle machine and in the clean rerun. Not caused by this
  diff (victory-hle timing, no L0 code).
- 08:27 run (idle):
  `- 08:27 CHECK build-substrate-wire c651a290e+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 106/0; inplace 15/0; replan 23/0; lock 158/0; smoke 334/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-082313-build-substrate-wire.log`

## Sources

- graphify-code: queried; the `src-current` snapshot (18383 nodes) has no node
  for `card_l0_dma_allows`, `l0_run_allowed`, `L0Dma` or the ring state (its
  `card_merge_relay` is also at a different line), so every code claim was read
  in this worktree.
- graphify-kit (GDKX 10.0.26100.9661): queried memory coherence, the write
  watch and execution ordering; no rule binds a direct GPU read of CPU-written
  memory to a source epoch. The epoch rule is ours (PB-23); the kit is SILENT.
- graphify-notes: queried for the epoch/flight topic; no contradicting design.
- Exa: NOT connected in this session. No web fact was used.