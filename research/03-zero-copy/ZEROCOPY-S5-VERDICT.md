# ZEROCOPY-S5 verdict: in-place is stretch/contract, D1 diff-log is the copy-back frame-time lane

Two independent refutes of the S5 store-form (ZEROCOPY-XGDK-PATH §4), 2026-12-01:
- Contract (ZEROCOPY-S5-REFUTE-CONTRACT.md): BUILD WITH CHANGES. Unit rule sound, WT-A1 untouched.
  P0-1: refused dwords (~1/3 of changed) land NOWHERE (in-place pieces left out of eager merge -> permanent
  loss, LD-A2). P1: twin-exactness needs a counter/MAY condition; close_landed per-flight in a LINE section
  inside the telling loop; free-hook wait needs a counted ceiling (else freeze); `partial` needs a real
  launch refusal + stores(level) gate (Gates enum sits above Store, S4 P1-A); detached-part sentinel (#4425).
- Cost (ZEROCOPY-S5-REFUTE-COST.md): DO NOT BUILD as the copy-back PRIZE lane. Merge is PER-PIECE
  (merge_piece shadow.rs:1595 walks whole 64 KiB), so a piece with one partial dword is still fetched+merged.
  Prize = pieces with NO partial dword = MEASURED 5.1-6.4% (not 78% dword share). Honest prize 1-2.5 ms gross,
  net 0 to +1.5 ms after compare/store/twin-refill + 469 MB VRAM twins on a 13.5-14.9/16 GB card.

## Reconciliation (MAX)
The refutes agree on facts, differ on the verdict word because they judge different goals:
- S5 in-place store is CONTRACT-viable (fix P0-1 + P1s) and its value is the STRETCH / contract lane
  (NPC stretch, one-copy correctness), NOT frame-time copy-back.
- For frame-time copy-back, S5 removes the fetch for only ~5% of pieces; D1 removes it for ALL pieces.

## D1 split measured (run 20261201-234708, shop-256, BACK_SPLIT=1 + BACK_LOG=count)
- Frame line 7.17 ms "copying back" 1.0 MB; landing 7.17 ms (B1 ok). Card copies 7.01 ms = fetch 2.00 ms
  of 21.4 MB in 464 pieces + scan-beside 0.00; PC copies 0.00; ranges 0.11; plan/other 0.04; merges 13.2 ms
  on threads; notes 0.3; waiting title bytes 0.8. Count-pass overhead 5.76 ms (read split-only arms for ms).
- D1 log would carry 1.24 MB/frame (266542 differing dwords, 21494 runs, 12.4/run). B3 met (<=8 MB).
  B4 met (0% skipped for title conflict). B2 MISSED (fetch+scan 2.00 ms < 3 ms bar) at the SHOP.
- => copy-back cost is the per-piece fetch+walk (21.4 MB fetched / 8 MB walked to land 1 MB differing);
  WC_NO_BACK=2 still pays it (cullcount 181109: 7.4 ms). D1's 1.24 MB log replaces the fetch+walk, no VRAM twin.

## Decision
- Copy-back frame-time lane = D1 diff-log (BACK-SPLIT-1 / DARK-MAGIC D1), pending the HEAVY-spot split to
  confirm fetch+scan clears the >=3 ms B2 bar (shop is only 2 ms). Run exp-back-split-heavy-256 + split-only.
- S5 in-place: pursue only for stretch/contract, with P0-1 (refused-dword loss) + P1 fixes first; carry G4>=2 ms
  and a VRAM-headroom gate; not justified as a copy-back speed lane.
- C1 (host byte-exactness) still owed for any storing level; run G counts still owed.
