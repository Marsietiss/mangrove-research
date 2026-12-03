# RING-HOST-1: the measured fps lever is the WC upload ring in PC memory (2026-12-02, MAX)

## User correction first
The fps bar is the SHOP FRONT spot [-2029.14, -5326.99, 5.98, 0], noon, 256 lists,
save data-9376. My zero-copy A/Bs used the ROAD spot [-2292, -5547, 3] (wrong).
Fixed 13 tools-ab/exp-*.json to the shop. The onion "~14%/draw" was road scene
drift (draws unmatched >5%, ms/frame identical), NOT a win. Re-measure at the shop.

## What the contributor's package proves (ref/wt-memory-source-20261202, ideas-only)

[withheld: a contributor's unpublished plan or package]

## Our gap (CODE, measured run 171436)
placeonion.rs places ONLY the coherent class (0x22004) via title_memory_onion at
XMemVirtualAlloc. Run 171436 placement book: 5 homes / 1647 MB, ALL at site
0x21f79f (coherent + cpu-only), only 92 asks served (barely used by the card),
3 refused "not onion" (the WC class). The WC upload ring (site 1e8649f, 0x2404)
is REFUSED by the coherent-only gate (candidate(): WC & 0x2000 -> NotOnion).
So our onion never places the contributor's measured 35->25 ms ring win.

## The fix (I_Lim, implementable, the priority fps lever)
Host-place the WC upload ring reservation (site 1e8649f, ~185 MB) in PC memory
with the SAME mechanism our onion already uses (inplace::open From::Region +
one ALLOW_CROSS_ADAPTER placed buffer; card reads the title's bytes, no
guard/compare/copy/land). Gate it so it does NOT catch shader-written-many WC
pools (1e1d4db): place by SITE (the ring reservation the ringbook already knows),
not by blanket WC class. The read census confirms our code reads it (=> host, not
rebar). Behind a switch (VICTORY_PLACE_RING or extend PLACE_ONION with a site list),
default off = byte-identical. Fail-closed: not one committed private region, host
refuses, over budget, or the card reads it many times -> copy path as before.

Reference (ideas-only, never copy/merge): contributor barpool.rs make_host /
HOST_POOLS, region/book.rs home logic. Our mechanism: placeonion.rs open_at,
inplace.rs. Our ring identification: ringbook.rs (ring spans / allocators
+0x4d9f450/+0x4e32460). The ring reservation site 1e8649f is stable for this
title build (write-sites RVAs match our hooks).

## Measurement plan
ONE exe (ring-host + onion + PR457 + PR460 + garlic when handed back), ONE A/B at
the SHOP spot, arms: baseline / onion / ring-host / combined. Matched draws within
5%. Coz prep_copy + ask on/off after. The ring-host arm is the one expected to move
fps (~29% per the contributor, to be confirmed on the 5080 at the shop).

## Classification
- Ring in card memory crawl (40 MB/s CPU reads over PCIe): H_Lim (PCIe bandwidth).
- Ring in PC memory win: MEASURED by contributor, I_Lim for us (our gate misses it).
- Our onion coherent-only gate: I_Lim (a site-listed host placement fixes it).

## Implementation plan (on top of garlic commit, in build-ringbook)
xmem.rs:275 already calls title_memory_onion(at, size, asked, true) for every fresh
committed reservation (the WC ring included). address_range(flags) = [1<<32, 1<<40);
the coherent onion homes landed ~0x900000000 (36 GB < 2^37, host-openable). The ring's
VirtualAlloc2 address lands in the same arena; open_at is FAIL-CLOSED (inplace::open
From::Region -> OpenExistingHeapFromAddress; if the address is too high the host refuses
-> HostRefused -> copy path, no corruption). So the minimal change is placeonion.rs only:
1. VICTORY_PLACE_RING_SITES = comma hex RVA list (e.g. "1e8649f"), OnceLock<Vec<u64>>.
2. title_memory_onion: run if on() OR ring_sites non-empty; compute site = site_rva()
   BEFORE candidate; pass site to candidate.
3. candidate(protect, fresh, site): COHERENT -> existing fresh check; else GPU-visible
   (protect & 0x2000|0x10000): if fresh && ring_sites.contains(site) -> Ok (host-open the
   ring); else NotOnion. CPU-only -> Ok.
4. record: label ring homes "ring-host-opened" (distinct from onion) for the book.
Reuse open_at/record/placed_for/freeing/tick unchanged. placed_for (shadow.rs:10553/11107)
serves the card's ask from the placed buffer => no upload copy. Verify the guard/compare
is also skipped for the placed ring (the contributor's win removes guard+compare+copy);
if watch.rs still write-watches the placed ring, exclude placed regions from the guard.
MUST-FAIL tests: a non-ring WC reservation is NOT placed; 1e1d4db (shader-written) NOT
placed; switch off => nothing opens; ring site placed => card reads title bytes byte-exact.
If the ring's normal address is NOT host-openable (HostRefused in the run), fall back to a
make_host-style hook (like placegarlic.garlic_reservation) that allocates PC memory below
2^37 and returns it as the title VA. Measure first; only build that if needed.
Site verification: the placement book logs site rva; confirm 1e8649f appears (our build's
title image hash b99f876b74d4a77f matches the contributor's, so the RVA is stable).

## Measurement plan (SHOP spot, the fps bar)
Placement switches are LAUNCH-only (OnceLock; the ring is reserved at boot), so the A/B is
separate launches per arm, ABAB interleaved, matched draws within 5% (us/draw alone drifts).
Base launch = the exp-place-onion fox stack (UB=0, 256 lists, WC_BAR=3, ASK_FLUSH=1,
LOW_PRIVATE_WATCH=1, L0=1, EPOCH_CLASS=1), shop spot [-2029.14,-5326.99,5.98,0], clock 12,
gameplay camera, save data-9376, VICTORY_PLACEMENT_BOOK=1 + shadow/placeonion/inplace logging.
Arms (priority first):
- OFF: PLACE_ONION=0, PLACE_GARLIC=0, PLACE_RING_SITES unset, ASK_FIRST=0, WRITE_SITES unset.
- RING: PLACE_RING_SITES=1e8649f, others off. (the contributor's 35->25ms lever)
- ONION: PLACE_ONION=1, others off.
- ALL: RING + ONION + WRITE_SITES=<ref write-sites.txt> + ASK_FIRST=1 + ASK_ONCE=1.
Run OFF/RING/OFF/RING first (isolate ring-host). Confirm the book logs "ring-host-opened"
at site 1e8649f and asks served > 0; if HostRefused (address not host-openable) or site not
1e8649f, fix the address choice (make_host-style) or the site before judging. Then ONION/ALL.
Metrics: ms_per_frame, draws_per_frame, us_per_draw, preparing_ms, prep_copies_ms,
copy_back_ms, gpu_wait_ms. Coz prep_copy + ask on/off after the placement A/B.
Merged exe = host.rs(6f8a99d1f) + garlic(3377c07db) + ring-host(this). ONE exe, fresh byte
copy per launch. Recorder on for eye judging; keep footage. No push until measured + scrubbed.