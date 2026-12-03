# COPY-CENSUS-REVIEW-1 (Sonnet, read-only; f1075878e on max/copy-census)
Sources: code graph not queried (snapshot; read the worktree lines directly, 5 hook sites + 2 files small enough); kit graph, Exa: not used (host-only, nothing title-visible). No build/run: tests read, not executed.

## Verdict: RUN WITH CHANGES (P1 is a label/self-cost fix, small)

## 1. Off = identical: yes
Every hook goes through `copycensus::note()` -> `on()` (one OnceLock get, atomic load) and returns; the step loop (host.rs ~14328) and the card landing (~10496) are guarded by `if on()`. No lock, no alloc, no title-visible write. Arguments are cheap (`us * 1000`, `to - from`; the same subtraction copystat already does). On: hooks only read `started`/`written`; nothing copied/landed/waited changes. The `ns` is taken after `us += ...`, so the hook's own cost is not in the frame line's ms of the step loop.

## 2. Cost when ON (estimate, not measured)
Per `note()`: `memclass::pieces` (RwLock read + BTreeMap range + a Vec alloc) + per piece `reservation_of` (second RwLock read + BTreeMap) + global `CELLS` Mutex + HashMap entry (SipHash). About 0.3-0.5 us uncontended, 1 piece. Refresh hooks run on the wide_each worker threads, so the one Mutex is shared: contention adds, held ~100 ns. 10k calls/frame = 3-5 ms/frame; the 313 ms case needed ~1e6 calls. Calls/frame is not known to me.
- P1 (copycensus.rs `line`/`render`): print the hook count per frame in the line ("census calls N/frame") so the run itself shows its self-cost. Smallest fix: a `static CALLS: AtomicU64` bumped in `note`, drained in `line`.
- P2: take `pieces` and `reservation_of` under one RECORDS read (one lock, no second walk) if the count shows > ~20k/frame.

## 3. Coverage: complete, no double count found
- COPY_BACK[1] fetch_add sites in host.rs: 7365, 9009, 9042, 10495, 10871 = 5 (not 8; none in other files). All 5 have a hook (relay, hand_back x2, card landing, plan.ranges). Card landing: `shadow.span().0 + lo` is right (lo is a shadow offset, cf. `at + gpu.len() > self.len` in card_merge_relay).
- PREPARING[1] adders: step loop (14341) and Batch::update (15400) only. Hooks: Copy/Fill/Placed after `bytes += copied`, gathered Fill at push_fill (bytes only), Refresh in update. Step::Refresh itself is `continue` (counted later in update, once). No other adder, so the sum should equal the frame line's copies MB minus textures (PREPARING[2/3], not in the census).
- P1: no check line. Smallest fix: pass `copy_mb`/`back_mb` (already in the Meter at 16601) into `line()` and print "frame line says X MB; census Y MB" for both; the author's claim of a match is then visible per run. (Back total already prints frame `back_ms`.)
- P2: unverified whether `Placed::prepare` or `Batch::fill` call `Batch::update` internally (would double count the refresh); the check line above settles it.

## 4. Labels
Copy-back ms: header says "an estimate", rows carry "~": fine. Copies ms are NOT the frame line's ms: PREPARING[0] is corrected to wall time after parallel refresh (host.rs 15696-15701, 15754), the census sums thread time; gathered fills show 0 ms (their time is in Batch::fill). 
- P1 (copycensus.rs render, `copies total` text): label "ms = summed thread time, gathered fills 0 (in the batch)"; otherwise the total will not match the frame line and look like a bug.
Class split by length is proportional (`share`), right for bytes scanned; bytes written/ns of a range that crosses classes are an approximation (label "split by length", already in the module doc, add to the line: P2). Count goes to the first piece: ok.

## 5. Log target
`tracing::info!(target: "victory_gpu::host", ...)`; Play-mangrove.cmd line 45 has `victory_gpu::host=info`: it reaches the log. (Contrast `memclass::line`, logged without a target, module path victory_gpu::memclass, not in the list.) Note the launcher never sets VICTORY_COPY_CENSUS: the run cmd must add `set "VICTORY_COPY_CENSUS=1"` (P2, not in the diff).

## 6. Tests (read only)
Test 1 asserts exact class counts/bytes/ns, the split 0x8000/0x8000, count on the first piece, Back scanned, reservation base/size: a no-op `note` leaves `rows` empty and fails every assertion; a single-class bug fails the Copy/Fill/WC=0 asserts. Test 2 asserts line text (2.00 ms, ~6.00 ms, base) and off = no line and empty drain: a no-op fails the first half. The off half alone would pass with a no-op (covered by the on half). Missing must-fail cases (P2): TOP=8 cut; scanned = 0 (back_share 0 not NaN); a hook-coverage test (none: step loop and Batch::update are untested; the check line in item 3 is the substitute).

## 7. send.rs import
Adds `ID3D12Fence` to the test's function-local `use`; the type is used at 1266 as turbofish. An explicit import beside `use super::*`/the existing top-level import is legal (explicit shadows glob). Harmless, test-only.

## Do before running
P1 x3 above (call count, MB check line, ms label); add VICTORY_COPY_CENSUS=1 to the run cmd. Then RUN once, read the line with calls/frame first: if census calls cost > 2 ms/frame, ms of the census are suspect.
