# OVERNIGHT 2026-12-06 (user away; autonomous loop).
Goal: closer to 60 FPS rendered (16.7 ms), no frame generation. Newest entries last.

## Starting point (MEASURED, run 20261206-032253, stack exe 420c79a9, shop, canary ON so not a speed number)
- Frame 40.9-43.8 ms. CPU prep 22.0 ms = copies 9.1 + ask 4.4 + card 2.8 + steps 2.1 + tail 1.5.
- GPU busy 24.1 of 39.8 ms: title dispatches 11.7, title draws 7.7, our lists 1.75, our passes 0.71.
- Best earlier fast config: 27-31 ms (run 194339, twin+alias+256 lists). Both CPU prep and GPU busy exceed 16.7 ms.

## Workstreams started 04:2x
| id | target | model/acct |
|---|---|---|
| BENCH-IDENTITY-GATE-1 | runner aborts on exe/sha/commit/config/activation mismatch | Sonnet/4 |
| FREECAM-KEY-1 | + F6 permanent commit, startup identity line | Sonnet/4 |
| FAST-MANIFEST-1 | REFERENCE/FAST/AUDIT profiles with identity blocks | Sonnet/4 |
| SEMANTIC-OWN-1 | remove copies: GPU-owned buffers from creation flags | Opus/3 |
| GPU-DISPATCH-1 | title compute dispatches 11.7 ms GPU | Opus/3 |
| UMA-HOTSPOTS-1 | rank + implement unified-memory costs | Sonnet/5 |
| PREP-ASK-1 | the 4.4 ms 'ask' + repeated lookups in prep | Sonnet/5 |
| PROT-LAZY-3 fixes | review P1s on exp/prot-lazy | Sonnet/4 |
| PLAYABLE finish | playable exe, validated wins list | Sonnet/5 |

## Ledger (commits / exes / before-after / limits / failed hypotheses / needs-user)
- 04:4x last run 033635 (stack-fast v0, likely exe 420c79a9 built 03:19): 35.4-40.3 ms/frame @ 6000-7150 draws, prep 17.5-20.7 ms (copies 7.4-9.5). Not identity-verified (copy deleted, no commit embedded).
