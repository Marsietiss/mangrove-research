# CPUONLY-COUNT-DESIGN-1: count design for the 0x500000000 refreshes (performance track, docs only, 12-02 23:2x)
Stage: COUNT ONLY, no behaviour change. Base max/perf-launch 72741de73 (W\build-perf-launch). Inputs: PERF-LAUNCH-1.md, CPUONLY-SITE-1.md.
Sources: code read in the worktree (graph snapshot is behind HEAD, so lines re-read there); kit by file ([kit-ref:0c95a724]:123; kit graph not needed for one sentence); notes by grep; Exa skipped (nothing outside).
Labels: MEASURED / CODE / GUESS. Any "cannot / not needed" below is I_Lim or U_Lim; nothing here is H_Lim.

## Judged history (grep WORKBOARD + MAX-*; no switch skips or watches this range yet)
- 18:50/18:58 CPU-REFRESH (older tree): "unwatched 21 MB private buffer copied whole 2x/frame = 41.5 MB, 60 % of refresh bytes": same size as today's 21.7 MB, probably THE SAME BUFFER (GUESS; the count settles it by address). REFRESH_ONCE gain nil, removed; WIDE_BUSY removed (rainbow); REFRESH_SPLIT never judged. Then-verdict: "guard private memory, risky".
- VICTORY_GUARD_UNWATCHED=1 (mod8 E2, 18:25): smooth image, copies 111 -> 90 MB cross-launch only; later "GUARD_UNWATCHED removed" (mod13). Never a paired A/B.
- LOW_PRIVATE_WATCH: ported twice (substrate-wire), PARKED (shadow.rs:1016: askings 3.74 ms/frame); upstream claims copies 21.8 -> 16.2 ms. Covers the low 32-bit private reservation, not this +16 GB one.
- 04:51 scout #4395 "permanent NOT_WATCHED when a range crosses a reservation": candidate reason a range is NOT_WATCHED; WORKBOARD 13:30: 244 of 541 askings refused (45 %), class (crossing vs unwatched) undecided. The count answers it here.
- RINGPOOL 18:4x: "host pool no write watch -> 164 MB/frame redundant refresh unless card-copy source" (same family, other site).
- grep for 0x500000000 / 0x801 / dirty-only: nothing judged. 'placeholder' hits concern the pool, not this site.

## Switch and cost
VICTORY_CPUONLY_COUNT=1 (launch only; default 0). One `OnceLock<bool>` read per hook, same shape as copycensus::on() (copycensus.rs:31).
Sites = reservation 0x500000000 always + the census top-3 by refresh MB of the previous line (rank from copycensus CELLS, so the first 2 lines print UNKNOWN(rank)); runs with COPY_CENSUS=1.
Budget < 0.5 ms/frame: per step two atomic adds + a lookup of the reservation base; the byte compare is sampled (item 2). The line prints its own call count and sample ns (as copycensus does).

## Per frame, one line a second, log target victory_gpu::host, prefix `cpuonly-count`
Every counter prints n/d with its denominator (steps of site / all refresh steps; MB of site / all refresh MB). Not observable = UNKNOWN(reason), never 0.
1. WHY LARGE. At the executed refresh (host.rs:14289, `Step::Refresh(shadow, at, len)` -> batch.add) read `shadow.watched` (shadow.rs:3076 NOT_WATCHED=2, GUARDED=3, else kernel-watched); bucket steps and MB: watched / guarded / NOT_WATCHED (whole copy, `unwatched()` shadow.rs:5976). For NOT_WATCHED add WHY by VirtualQuery of first and last byte of the range, once per (shadow, 64 KiB), cached: mapped view / private / placeholder (reserve state + our XMemMapPhysicalPages records + memclass::reservation_of) / crosses a reservation (AllocationBase differs: the #4395 case) / other. Also: step-length histogram (<=4K, <=64K, <=128K, <=1M, >1M) and step length vs shadow length (whole buffer or slice).
2. CHANGED BYTES (sampled). For 1 of N steps of the site (N=16 to start; by step counter, not by size) compare the range's current title bytes with a private snapshot of the SAME range taken at the previous sampled step (own allocation; the count never touches the shadow's data). Print: rate 1/N, steps sampled / steps of site, sampled MB, changed MB (64 B chunks differing), changed fraction, pages (4 KiB) with any change / pages sampled, frames between the compared samples, compare ns/MB and copy ns/MB. First sight of a range = UNKNOWN(first), neither changed nor unchanged. Never extrapolated in the line; a report that multiplies by N says so. Sample cost at N=16: 1.4 MB compare + 1.4 MB snapshot per frame (GUESS < 0.5 ms; the line prints measured ns). PRIZE = whole-copy MB whose sampled bytes were unchanged (4 KiB and 64 B granularity both). Limit: only changes between two samples are seen.
3. GPU BITS LATER. No VirtualProtect hook today (CODE: of_protection memclass.rs:87 reads the protection once at xmem alloc, xmem.rs:171/249). Kit: GPU protections (0x800 family) are also given to VirtualProtect on XMEM_GRAPHICS ranges ([kit-ref:0c95a724]:123), so a later change is allowed (own words). Count by observation, no hook: per census line poll 1 of 64 granules of 64 KiB of the site round robin with VirtualQuery and print the protection histogram, changes seen / granules polled, first frame of a change, whether any new value has GPU bits (memclass.rs:87 masks). If the histogram never moves print UNKNOWN(Windows view may not show console GPU bits); next count-only step = log (base, size, new protection) from the existing hook layer (timeline/hooks.rs) on VirtualProtect/NtProtectVirtualMemory for ranges of the site only.
4. CALLERS. Add a static `kind` at each `Shadow::refresh` call (shadow.rs:6022): draw.rs 1379/2235/2276/2683/2834/2913/5791-5849/6196, place.rs 418-601, memory.rs 787-802 (vertex, index, cbv, args, srv, copy-src, place, memory). defer_refresh dedups by (shadow,address,len) (host.rs:13700): print per kind calls AND executed steps and MB, so we see binds collapsing and that a list references the range (a card read is only queued from a bind).
5. DENOMINATORS: frames in line, all refresh MB/steps, lists/frame, sample counts.
Check line: item 1 buckets must equal the census MB for the site (diff printed, 0.00 expected, as in PERF-LAUNCH-1).

## Run (later, one run, count only)
Same 190231 set as PERF-LAUNCH-1, shop, 3 x 40 s; frame ms only as overhead check (prior COUNT OVERHEAD was UNKNOWN; print it). Stop when ~60 lines are in.

## CANDIDATE fix for the next stage (NOT built; I_Lim, switch VICTORY_CPUONLY_DIRTY, default off)
Build only if the count shows: sampled changed fraction low (<= 0.25, GUESS threshold), WHY known, and item 3 shows no GPU-bit change (or the change is then recorded).
Detectors (pick by item 1's WHY):
 (a) MEM_PRIVATE range: write watch / LOW_PRIVATE_WATCH-style private copy. Parked once at 3.74 ms askings; MAX-LOWPRIVATE-1: the title aliases and remaps pages, so private alone is not enough. Ask only bound ranges, not 16 GB.
 (b) guard pages (the GUARDED path) on bound ranges only, armed after each copy. Known costly on private memory (CPU-REFRESH 18:58).
 (c) compare-on-copy: copy only 4 KiB pages that differ from the shadow's last bytes. Still reads 21.7 MB, saves the host write/upload only if the copy is write-bound (GUESS; item 2's compare vs copy ns/MB answers it).
Contract rows kept: CP-A25 and WT-A19 (every title write before the submit call is in what the list reads), LD-A1 (bytes nobody stored keep the title's value; dirty-only must not later land stale host bytes), MEM-A29 (classify by the newest protection, GPU bits may arrive later), MEM-A25 (unknown stays refreshed). Ours is stricter than the kit: title wins, told after every piece.
Must-fail tests (each fails a naive "skip when cpu-only" or "skip when same as last frame"):
 1. Title writes one dword in a page between two binds of the range: next refresh includes that page (page-edge dword too).
 2. Title writes during the copy of a page (after compare/arm, before the end): a later refresh still sees it.
 3. Range protected to GPU read-write/read-only after a skip, then drawn: full refresh again, never skipped.
 4. First bind, or range freed and re-allocated at the same address (new shadow): full copy, no snapshot reuse.
 5. Page remapped by XMemMapPhysicalPages (bytes change with no store through this address): full refresh of the remapped range.
Expected ms (GUESS from the prize): thread time 16.3 ms x (1 - changed fraction) minus detector cost; (c) at equal compare/copy cost = ~0; (a)/(b) with ~3.7 ms detector (measured elsewhere) = ~8-10 ms thread time, ~2-4 ms wall (copies run on several threads; CPU-REFRESH found no ms before). Build only if the prize line shows >= 10 ms thread time unchanged; else park (I_Lim cost, not impossible).
