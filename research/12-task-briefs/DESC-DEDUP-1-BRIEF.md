# DESC-DEDUP-1 brief (native host execution track, NATIVE-RANK-1 rank 3). No game launch.
Role: routine implementation, Sonnet. One task. Do the work yourself: no sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md,
W\CONDUCTOR.md (the loop, "Reachability and vacuous zero", "PRIMARY OBJECTIVE", "Revised research priorities"), then
W\notes\process\RESTART-0830-COMMON.md (lock for cargo, merge-train hand-back, labels, output), then
W\notes\current\NATIVE-RANK-1.md (whole; rank 3 "Descriptor making by content", row E3, sec. 6 on the count stage).

## Why now (MEASURED, runs 20261206-114430 / -114933 / -115512, exe integration 658d2123e, helipad pose, W\rel045-dev2-check\cause-b1-rev\bvh-runs\)
- `descriptor records made per frame whose bytes were made before`: 3276-3527 of 3546-3843 made (about 92%; lower bound, lossy table);
  no views 1455-1640 of 1698-1957; views of objects 1677-1982 of 1705-2015.
- preparing split line: `desc_make` 58-63 calls, 16.4-17.2 ms a frame, all on "others" threads (0 on the submitting thread and helpers);
  `heaps_wait` 21 calls, 2.25-2.52 ms on the submitting thread. Frame 30.0-30.7 ms; Host::submit 27.1-28.6 ms.
- NOT OBSERVED (U_Lim): how much of the 16-17 ms the frame actually waits for. The wall bound known today is heaps_wait (about 2.3 ms).
  A frame-time claim needs that wait to fall, not the summed thread time.

## Task
1. LOOK (code graph first: graphify explain on descriptor.rs heap sync, host.mirror, nativerank.rs, prepsplit.rs `any::DESC_MAKE`;
   kit graph for "Descriptor heaps"; contracts CP-A13 and the GX rules on descriptor heaps). Say in the note which threads run the
   making jobs, what the submitting thread waits on in heaps_wait, and why 60 calls cost 17 ms (per-call cost, lock waits, driver time).
   If a clock is missing to split making into driver call / lock wait / our bookkeeping, add it under PREP_SPLIT (count only).
2. BUILD behind `VICTORY_DESC_BY_CONTENT=0|count|1` (default 0, off = byte-identical old path):
   - a content-keyed store of made host descriptors: key = the 32 record bytes PLUS the identity of the host object(s) the record
     resolves to (object id and its generation / recreate count; the count line itself warns that "the object behind an address may
     differ"). A hit serves a descriptor copy (CopyDescriptorsSimple or the cheapest valid equivalent) in place of Create*View.
   - `count` = decide hit / miss and time both, change nothing (admission-breakdown rules: every record in exactly one category,
     unaccounted 0; positive control that fires in the shipping configuration).
   - invalidation: an object freed, recreated or re-placed drops its entries; a store bound (entries / MB) with eviction counted.
   - title-visible behaviour unchanged: the record is still re-read every time it changes (CP-A13 kept). Name any SILENT rule you meet;
     do not change title-visible behaviour there.
3. TESTS in the module, with a must-fail case: same bytes over a different object must MISS; a recreated object must MISS; a stale
   entry after free must not be served. A mutation (key without object identity) must be caught.
4. Say what a run must read to judge it: heaps_wait ms, desc_make ms by thread, hits / misses / evictions per frame, frame median
   against the ledgered helipad FAST 30.5 / 30.2 ms (launch noise 2.6 ms; the prep split line is the finer instrument).
   State the number that would park it. Labels H_Lim / I_Lim / U_Lim on every limit.
Worktree: `git -C W\ext\VIctory worktree add W\build-desc-dedup -b max/desc-dedup integration`.
Cargo only through `W\tools\lock.cmd run --kind build|test --owner DESC-DEDUP-1 -- cargo ...`. Tests: `python -I W\tools\check.py` if the
queue allows, else targeted module tests (say which).
Hand-back: merge train (`python -I W\tools\merge_train.py add max/desc-dedup --owner DESC-DEDUP-1 --switch "VICTORY_DESC_BY_CONTENT=0|count|1 (default 0)" --worktree W\build-desc-dedup`),
note W\notes\current\DESC-DEDUP-1.md, one line appended to W\WORKBOARD.md (not UTF-8: shell `>>` only). Final reply short: what the
making costs and where, what was built, what a run must read, the park number, what is NOT verified.
