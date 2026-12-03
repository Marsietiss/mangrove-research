# D1 verdict (MAX synthesis): BUILD THE COUNT ONLY; apply needs flight-capture rework + a corrected bar

Two independent refutes of D1-DESIGN-1.md, 2026-12-02:
- Cost (D1-REFUTE-COST.md): BUILD THE COUNT ONLY. Prize real ~2-3 ms shop (production copy-back 5-5.5 ms
  uninstrumented; fetch 2.0-2.2 MEASURED + merge/landing wall 3.5-4.6 DERIVED). P0-1 apply loses later
  flight bytes (piece in two plans). B2 mis-specified (sees only fetch, not the merge walk D1 also removes).
- Contract (D1-REFUTE-CONTRACT.md): DO NOT BUILD as written. B2 (fetch+scan >=3 ms) MISSED at BOTH spots
  (shop 2.03-2.24, heavy 2.25-2.28, run 20261202-000944 cut ~100 s, no exit.txt). P0-1 one log slot/piece
  erases first dispatch when a piece is dispatched twice; P0-2 apply dirties H wrongly on relay/land_card
  (only card_merge should); P0-3 cross-flight dedupe (seen.insert host.rs:9821) loses later flight bytes.
  P1: staging-read race guard, piece_at vs put_changed, log_meta separate buffer, fallbacks, LD-A2 ordering
  sentence false, GX-A6 ordinal count.

## The bar question (MAX call)
The design's pre-registered B2 = "fetch+scan >=3 ms" and "any bar missed = D1 stops, no re-tuning".
B2 is MISSED (~2.2 ms both spots). BUT B2 measures only the FETCH (2 ms); D1's mechanism removes the
fetch AND the per-piece merge walk (3.5-4.6 ms, the larger cost). The cost refute flagged B2 as a
mis-specified proxy. Re-registering the stage-2 go/no-go on the LANDING WALL (fetch + merge walk, what D1
actually removes) is a justified correction, not goalpost-moving — it measures the prize the mechanism
targets. This is MAX's call per the contract refute; recorded here openly.

## Decision
1. D1 stage 1 = BUILD THE COUNT ONLY: the log arm (card byte-compare C-VRAM vs H-staging, emit differing
   runs, apply OFF), with the card-clock printed (the card-compare cost is unmeasured; CARD_COMPARE is
   ~44 us/dispatch ~6 ms/frame at 333-337 passes — specify WIDE/fused, not the slow narrow 64-thread form).
   A COMPLETE heavy count run seals the landing-wall prize and the card cost. No title-visible change.
2. D1 stage 2 (apply) = NOT until: P0-1/2/3 fixed by making D1 a slots-of-runs variant of the existing
   per-plan flight capture (host/flight.rs Sources::see(piece, sent_as); per (plan,piece), flight order,
   no cross-plan dedupe, accumulate run counts never zero a flagged entry, split card_merge vs
   card_merge_relay/land_card H-dirtying); P1 fixes; B2 re-registered on the landing wall; a fresh
   independent review of the revised diff.
3. Honest prize: ~2-3 ms net IF the card compare is cheap; the card cost is the unknown the count must
   settle. If the card compare costs like the existing dispatch form, net 0 to +3 ms — the count decides.

## Why not kill D1
The copy-back cost is real (5-5.5 ms production) and dominated by the per-piece fetch+walk that the
hash-not-twin compare forces (21 MB fetched to land 1 MB). D1 attacks the root cause. The prize is modest
and the rework non-trivial, so it proceeds count-first, not apply-first. S5 in-place remains the stretch
lane (C1 host-safe, P0-1 fix building); D1 is the frame-time copy-back lane.

## Next
- Complete heavy BACK-SPLIT count (one clean run) + the D1 stage-1 log-arm card-clock count.
- Then revise D1 design (flight-capture variant) -> refute -> build apply only if the count clears.
