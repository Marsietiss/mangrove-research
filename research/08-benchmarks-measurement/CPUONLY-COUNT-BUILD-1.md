# CPUONLY-COUNT-BUILD-1 (Sonnet build, performance track, 12-02 23:3x)
Worktree W\build-cpuonly-count, branch max/cpuonly-count (from 72741de73), commits c956c7d0a (first) and cbfbd7d06 (review fixes, REVIEW-1). Count only, no game run, no push.
Sources: code graph NOT used (snapshot behind HEAD; lines re-read in the worktree, Grep); kit graph not needed (protection question answered by CODE: memclass RECORDS fed only at xmem.rs:171/249); Exa skipped (nothing outside).
Switch VICTORY_CPUONLY_COUNT (launch, default 0, one OnceLock read per hook); line `cpuonly-count`, target victory_gpu::host, once a second, printed just before the census line.
New file crates/victory-gpu/src/cpuonlycount.rs; hooks in host.rs (defer_refresh_as, Batch::update, 3 flush walls, line), shadow.rs (refresh_as, update_free pieces, copy_stale cut), watch.rs (fault), copycensus.rs (own writes, peek), draw.rs/place.rs/memory.rs (caller kinds).

## No behaviour change (CODE)
Hooks only read: a flag, counters, title bytes via host::read_into (kernel read, may fail), memclass records. Writes go to our own memory only (tallies, one 16 MB snapshot per site allocated once, `runs.clone()` of the cut only on a site while on). Nothing copied, skipped, guarded or waited differs; the fault hook is two atomics, no lock, no allocation.

## Refute points and where answered
- B P0-1 (premise): item 1 buckets watched / guarded / NOT_WATCHED per update_free piece (`piece()` in shadow.rs update_free), then for watched/guarded the WHY of copied > changed: range = never-taken whole pages (first sight) + partial edge pages (never noted, recopied each refresh) + watch-written at 64 KiB page, cut to 4 KiB parts (`Split::of`, copy_stale). NOT_WATCHED gets a VirtualQuery WHY (cached per shadow.id, 8 queries per frame, cleared on memclass generation).
- A P0-2/P0-3 (sampling): 1/16 of the 4 KiB pages of EVERY refresh (fixed set, page number divisible by 16, whole pages only), persistent snapshot allocated once (4096 pages per site), baseline = the previous refresh of that page, exact k = refreshes covering the page since its snapshot (a frame budget of 1024 reads turns the rest into counted-only), changed fraction by k (1, 2-3, 4-8, >8), sampling rate, sample size, per-frame max compare ns printed.
- A P0-1 (GPU bits): never from VirtualQuery; field prints UNKNOWN(host VirtualQuery cannot show console GPU bits); memclass records for the site range (class pieces by MB), whether they changed since first seen, generation. CODE: title_memory_protection has two callers in production (xmem.rs:171, :249, at XMemVirtualAlloc); no VirtualProtect caller: later GPU protection = UNKNOWN(not fed), printed.
- A P1-1 key: shadow.id() (never Arc pointers) in the snapshot; slot reset on another copy or a changed generation (free/remap) -> First (UNKNOWN), not compared.
- A P1-2 cost: lock-free site test first; VirtualQuery capped; own calls and ns printed. A P1-3: own writes (Back landings, fills, copies/placed) from copycensus::note counted apart and mark sampled pages: changed pages split into "with a write of ours" and title-only. A P1-4: top 3 chosen from the last second's ranking, a site that drops out frees its snapshot; first lines print UNKNOWN(rank).
- A P2-2/P2-3, B P0-2, 3, 5, 6: defer dedup hits per kind; check line census vs mine with diff; flush wall per flush and the site share (DERIVED, wall x site thread ns / all thread ns); guard faults per frame per site (handler hook); all-refresh denominators beside each counter; hooks count only site steps for the heavy part.
- Caller kinds (item 4): root-view, vertex, index, root-uav, srv-table, heap-buf, args, readable, place, memory (calls / queued steps / MB / deduped).

## Review fixes (CPUONLY-COUNT-REVIEW-1, commit cbfbd7d06)
- P0-1 sample read = raw ReadProcessMemory (cpuonlycount::raw_read): no lazy land_range, no probe, no safecopy; a page that fails = Unreadable (counted). Test: reads own memory, fails on 0x10.
- P1-1 queued()/ours() tallies are atomics (ATOMS); ours marks sampled pages by try_lock (miss counted); page reads and VirtualQuery outside every lock; sampler has its own lock, taken for the compare only; VirtualQuery at most 1 per frame (cached per shadow, cleared on memclass generation). STATE lock only for the short tally on refresh threads.
- P1-2 sample = hash of the page number (1/16), test: not at block offset 0 (>= 12 of 16 offsets, <25 % at offset 0).
- P1-3 no allocation per step: fixed 8-piece thread-local array (drops counted and printed), Split::pre/with_post from borrowed runs (no runs.clone()).
- P1-4 own writes noted at the host sites also with COPY_CENSUS off (host.rs sites gated by either switch).
- P1-5 line prints 'split copied X vs pieces with a cut copied Y (diff)'; shadow::landing_tests::cpuonly_count_split_adds_up_over_a_real_shadow runs copy_stale on a real Shadow: split == copied, and the two partial edge pages are copied again at a shifted range (the same range is kept by the whole-taken slot: finding).
- P2: GPU mutant is a real VirtualQuery of the site memory; landings test goes through copycensus::note; on() read at install (watch.rs); own cost = refresh hook only (stated in the line), sample-after-copy and the steps denominator stated in the line.
- check-groups.json: new group cpuonly_count (single-threaded, filter cpuonly_count).

## Tests (cpuonly_count_*, 12; each mutant runs in the same test and must fail)
bucketing (bucket_all_watched), baseline k=1 vs k=3 (baseline_first), page sampling never a whole range (whole_range, also end to end on real memory), GPU field UNKNOWN (virtualquery_gpu), landings via copycensus::note not title changes (ours_as_title), off counts nothing (off_counts); plus split cut, raw read, callers by kind, drops, real-Shadow split.

## Check
- 23:54 CHECK build-cpuonly-count cbfbd7d06 vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 158/0; ladder 0/0; smoke 334/0; settle_count 12/0; foxcopyup 4/0; cpuonly_count 12/0; NO NEW FAILURES; log check-logs61202-234855-build-cpuonly-count.log

## Exe
target\diagictory.exe built from cbfbd7d06 (diag, features diagnostics), sha256 92e5d90a0ddf70f1b62bcc0b9b2b4698b023ca4e9ca60c5687dc98bbe00ea96d. Not run.

## Judged history found (WORKBOARD / MAX-*)
- 08:05 COPY-UP CAUSE COUNT (copyup count, aab59463c): "guard 21-23 MB read (4-5 changed, helper 4.4-6.3 ms) is the biggest" = the copy-up guard-take path (card copies), a different path from Shadow::refresh; same order of unchanged share (~20 % changed). 1b (WATCH_SKIP_CARD) failed its gate (07:15, 07:38); SEND_GAP dead (0.06-0.08 MB eligible); 08:53 COPYUP-SECTION-1: guard machinery 7.5-8.7 ms thread, 430-475 faults a frame, SAMPLED BLOCKS and FAULT_BOOK suggested; 11:22 first-reader: 50 % of changed pages overwritten unread; STORE_BESIDE/COPY_BESIDE both-on broken (stall).
- Older: 18:50/18:58 CPU-REFRESH (21 MB private buffer copied whole 2x, "guard private memory, risky"); REFRESH_ONCE nil, WIDE_BUSY rainbow, GUARD_UNWATCHED never A/B'd, LOW_PRIVATE_WATCH parked (3.74 ms askings). No guard-page detector is built here.
- Not found on the board: any count of refresh bytes written vs copied at 0x500000000 by watch state; this line is the first.
