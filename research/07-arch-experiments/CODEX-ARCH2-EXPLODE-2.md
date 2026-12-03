# ARCH2-EXPLODE round 2

Continuation of `262946d03` on `exp/arch2-writer-aware` in `build-arch2`. The launch switch is `VICTORY_ARCH2_PARTS`, default 0. No game launch.

- New aliases join an existing backing even when the legacy mapping notification sees no protected views. Re-arm also checks for mappings that arrived while Windows was changing protection.
- A backing take samples protection and consumed generations on both sides of the canary read. The observer tests clean zero-byte takes, counts open or unstable parts as unjudged, and includes a planted writer that bypasses notification.
- The journal's clean state is invalidated on every backing generation change. Protected pages publish once per relevant legacy asking, and Shadow records its legacy page stamp after a fully current take.
- Sub-part requests only register interest in parts fully covered within the copy. A consumer that has been idle for eight frames leaves the backing and returns with a whole take due. Eligible re-arms happen before the snapshot. The lookup index avoids walking every unshared 64 KiB block, and groups above 64 views use whole Shadow takes. Frame counters report shared and unshared bytes taken, view lookups, view re-arms, and unjudged parts.

Nine assertions failed on `262946d03` with the test-only overlay in a real bench-settings Shadow refresh, including the second consumer's idle return and the write injected after copying bytes from a newly mapped alias. The red command exited 101 after compiling and running all nine tests. See `check-logs\arch2-round2-red.log`.

The generations track which bytes each copy owes. Synchronization of overlapping CPU and GPU accesses is a separate contract. Runtime acceptance still requires judged samples to grow with flat divergences, and no lines or stretched geometry as cars pass. Compare timing only at matched draws after the visual check.

Release commit `f46c3199f09fdf62971a6b9c0e57bf3971a5f92c`. Release SHA256 `FC5ECD900B7999937B3CD364BEE02CC21151148A8D1377B8C922C66EF1954527`. The embedded commit and matching hashes were checked at the build output and both destinations. The recipe is pinned.

```text
- 22:04 CHECK build-arch2 262946d03+dirty vs base 7f8478c02: hostpoolcount 37/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 160/0; inplace 15/0; replan 23/0; lock 197/0; ladder 13/0; foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; lowroom 0/0 (NO TESTS RAN); refreshclass 85/0; coz 15/0; arch2 25/0; NO NEW FAILURES; log check-logs\20261203-220043-build-arch2.log
```
