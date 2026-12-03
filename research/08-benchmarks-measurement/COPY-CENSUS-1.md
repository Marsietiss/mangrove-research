# COPY-CENSUS-1 (MAX-agent, 12-02)

Question: which memory classes / reservation sites carry the 52.5 MB of copies (10.9 ms) and the 7.8 ms of copy-back per frame?

## Step 1: is there already a split? NO (read only)
Run: rel045-dev2-check/substrate/bvh-runs/20261202-170455-mangrove-series-s-play/victory.log (shop run, measured frame line e.g. 15:06:50: 47.9 ms = 25.7 preparing (copies 11.1 ms 54.2 MB, textures 27.3 MB) + 12.8 GPU + 7.7 copying back 1.1 MB).
- The frame line's copies come from two code sites only (host.rs `PREPARING[0/1]`: the step loop for Copy/Fill/Placed, and `Batch::update` for refreshes); copy-back from `COPY_BACK[0/1]` at 8 sites. Neither carries class or site.
- `memclass::line` ("unified memory per frame", shader writes by class declared / back / left) is silent in this run (unified_back off, nothing declared): 0 lines.
- Read census (33058f8e8, VICTORY_READER_CLASS) is not on in this run: 0 lines; it also counts reads by kind, not copy MB/ms by class.
- Partial splits that are in the log (not the 54 MB): L0_RING (GPU-RO ring: fetch 9.77 MB, land 2.57 ms, 0.02 MB put back, ring share 41% of plan bytes), "bytes of submissions' own sent up" 14.4 MB / 1.17 ms, texture read-backs 5.14 MB / 0.88 ms, the relay "landing" 11.0 ms in all, entry_burst by allocation site (host.rs:3738 etc., that is buffer creation, not copies).
So no ranked table can be made from the log. (Sources: code graph used for `update` callers; kit and Exa skipped: host-only, nothing title-visible.)

## Step 2: VICTORY_COPY_CENSUS (count only, default off = one OnceLock read per hook)
Worktree W\build-copy-census, branch max/copy-census from 0f59631f1.
- New `crates/victory-gpu/src/copycensus.rs`; `memclass::reservation_of(addr)` gives the title reservation (base, length) = the site.
- Hooks (host.rs): step loop (copy, fill, placed: own ms and bytes by destination), gathered fills (bytes), `Batch::update` (refresh: ms, bytes), copy-back at the 5 byte sites (put back MB, scanned MB). Card landing is one sum: put-back shared over its pieces by length; scanned exact.
- One frame line after memclass: copies by class, by step kind, top 8 sites (class, reservation base + MB, MB / count / ms); copy-back by class and top 8 sites (MB put back, MB scanned, ms ESTIMATED: the frame's copy-back ms shared out by scanned bytes; the landing is not timed per range).
- Rule keeping: host-only, no title-visible change; contracts MEM/GX SILENT (nothing touched).

## Results
- Test (through the lock): `cargo test -p victory-gpu --lib -- copy_census --test-threads=1`: 2 passed. Must-fail: with `note()` made a no-op, both FAIL (a copy into GPU-RO / WC must show under that class, a range over two classes splits by length, copy-back shows scanned bytes, off counts nothing).
- Base did not compile its lib tests (send.rs test lacked `ID3D12Fence` import); one-word fix included.
- check.py: menu 150/1 (1 known: every_victory_variable_read_is_declared, fails on base), shadow 116/0, inplace 15/0, unified_back 6/0, keep_left 0/0, lock 158/0; NO NEW FAILURES (log check-logs61202-192805-build-copy-census.log).
- Commit on max/copy-census (Marsietiss), not pushed. No exe built, no game run.
- NEXT: one run with VICTORY_COPY_CENSUS=1 on the shop config gives the ranked table (the line is printed with the frame line each second); nothing else in the batch needs to change.

## Review fixes (COPY-CENSUS-REVIEW-1, commit a1a8d5095 on max/copy-census)
- P1-a: the line prints `census calls N/frame` (its own cost); P1-b: `check:` part, census copies MB and copy-back MB against the frame line's copy_mb / back_mb with the diff (nonzero = gap or double count); P1-c: copies ms labelled summed THREAD time (not wall), gathered fills 0 ms.
- Double count question: `Placed::prepare` (host/place.rs) and `Batch::fill` (host.rs) do NOT call `Batch::update` (read: fill only does copy_mapped and adds ms to PREPARING[0], no MB; gathered-fill MB is counted once at push_fill). `update` is reached only from Step::Refresh handling, flush_one/flush_all/refresh_ahead/front, once per range. No double count by code; the check line will show it per run.
- P2: tests added: top-8 cut (10 sites, 8 listed, two smallest cut), scanned = 0 (no NaN/inf), off half its own test. Hook-coverage test (step loop / Batch::update) SKIPPED: not cheap (needs a live Batch); the check line covers it at run time.
- Tests: 4 passed (through the lock). check.py: menu 150/1 (1 known), shadow 116/0, inplace 15/0, unified_back 6/0, keep_left 0/0, lock 158/0, NO NEW FAILURES (log check-logs61202-193617-build-copy-census.log).
- Diag exe (`cargo build --locked --profile diag -p victory --features diagnostics` through the lock, 19:38): W/build-copy-census/target/diag/victory.exe  sha256 1e29d0fb8f533c0294a06d3d9a2d0bcd929558b302749833f3aef72b56ddf843. Run needs `set "VICTORY_COPY_CENSUS=1"` added to the run cmd (the launcher does not set it).
