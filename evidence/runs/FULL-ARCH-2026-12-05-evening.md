# FULL-ARCH-1, 12-05 evening: twin + alias + 256 lists, matched COPY, correctness arm, pace count

Rig: RTX 5080, Ryzen 9 9950X3D, 32 GB, Series S profile, shop front, VICTORY_OWN_CPUS=off, focused.
Branch exp/codex-full-arch; patch `gpl/patches/b4ea9748c-full-arch-stack.patch` = diff 95ed9599a..b4ea9748c.
One launch per arm (exploratory, not ABAB). Medians of 5 s lines by draw bin.

## Commits in this step
- 548b5bba0 / 6b687b9c2: heap twin + Darner's sync timing under late submission (ordering O1-O4), merged.
- 50db61efc, 29ac4d11b: alias extra buffers served from the heap twin (also under late submission).
- 80044752e: twin views carry no mapping epoch and are cached across remaps (make_waiting 12.1 -> 0.02 ms).
- b4ea9748c: merge of max/pace-count 7a0b755ef (VICTORY_PACE_COUNT, count only). Exe sha256 prefix 613FB530.

## Runs
| run | exe | config | result |
|---|---|---|---|
| 191918 | 14663cd4 | twin + sync timing, late submission | prep -2.5 ms vs COPY, frame parity at +10% draws; canary LOST 0, control > 0 |
| 192627 | b310c721 | all-on + alias | structured views 0% -> 100% direct; all-on ~88-108 ms (checks) |
| 193252 | e880d933 | twinsync + alias | 100% direct but prep 30 ms: per-submission alias rebind 12.1 ms |
| 193916 | b04d3dcc | same, fix 80044752e | rebind 0.02 ms, prep 15-18 ms |
| 194339 | b04d3dcc | twinsync + alias + 256 lists + UNIFIED_BACK=1 | ~6500 draws 29.6 ms (prep 16.9, copies 7.6); ~4470 28.5 |
| 194807 | b04d3dcc | COPY + 256 lists + UNIFIED_BACK=1 (matched control) | ~6300 draws 30.3 ms (prep 22.5, copies 11.6); ~4490 29.3 |
| 200658 | 613FB530 | COPY + 256, UNIFIED_BACK=0, LAZY_LAND=0 (correctness arm) | ~3576 draws 30.8 ms, copy-back 9.9 ms / 11.7 MB (perf arm 3.2 ms / 4 MB); pace count NOT observed (log filter) |
| 201152 | 613FB530 | same + throttle log | 39-45 ms @ 3300-6200 draws, copy-back 10.7-11.6 ms / 10-24 MB (other scene); face stretch seen by the user |

## Readings
- Stack vs COPY at 256 lists: prep -4.4 to -5.6 ms, copies -3 to -4 ms, frame only ~-0.7 ms.
- Card busy ('the card's clock') 70-76% of the frame (~21-22 ms) in both; card idle behind the submitting thread
  7.2 (COPY) vs 5.6 ms (stack). The frame is close to card-bound; the fps line's 'on the GPU' is the submitting
  thread's wait, not card time.
- Pace count (201152, 269 lines): early tokens 0 in every line, run-ahead depth <= 1, period 3 (assumed), early
  presents 0, CP-A2 window 0. The face stretch appeared with UNIFIED_BACK=0 anyway: on this rig it is not explained
  by early frame events (GX-A21); lead = copy-back landing putting back bytes the card did not change over newer
  title stores.
- Contributor census (theirs, not our rig): of the ~196 MB pool about 5.6% ever changes on the card; the 27 MB ring,
  declared writable, never observed changing. Route: land only bytes the card really changed (keeps MEM-A26).

## Contract status of the three references (docs/contracts README sec 5)
None is contract-correct. Perf (UNIFIED_BACK=1, LAZY_LAND=1): rows 16, 17, 12, 1/31 and the always-on rows.
Correctness-first: rows 16 and 17 removed; landing put-back (stretch) seen; 12, 1/31 and the always-on rows remain.
Full architecture under the same rules: as correctness-first, plus twin / alias contract map pending (not yet run).
