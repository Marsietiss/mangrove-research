# WRITE-PREVENTION-ROUTES-1: routes that block a second write to a chunk while a GPU read is queued (PB-18 (c)(2))

Design only. No code, no cargo, no game. Baseline read: build-l5-pb14 at 8c2ad1e. Kit 10.0.26100.9661 via docs/contracts (rule ids only).
Labels: MEASURED (our run or probe), CODE (tree at 8c2ad1e), SPEC (offline API mirror ref/api-docs), GUESS.
Sources used: graphify-code (watch.rs guard nodes: view_guard L5150, came_back L6833, GUARDS L3299, a_page_of_many_views_is_guarded_one_view_at_a_time L12746);
the spec mirror (Memory/memory-protection-constants.md, creating-guard-pages.md; the mirror has NO page for the OpenExistingHeap* calls, toc entry only);
Exa NOT used (this pass is no network; the decisive facts are MEASURED on our card, so the web adds nothing that changes the ranking).

## 1. Error 87, root cause (decides everything below)

CAUSE: the lock is on the VIRTUAL ADDRESS RANGE handed to an open-from-address heap call, not on the physical pages, not on page granularity.
- CODE inplace.rs:33-36: while a heap opened FROM AN ADDRESS stands, VirtualFree / VirtualProtect fail with 87 on pages inside the opened part; pages outside it are free.
- MEASURED (software adapter, MAX-WAVE1-logs/sw_inplace.txt, probe `private`): one private allocation, a part opened with OpenExistingHeapFromAddress1; read-only INSIDE the part = false, decommit inside = false, decommit OUTSIDE (same allocation) = true. Same allocation, same page size, so it is not allocation-wide and not a granularity issue.
- MEASURED (RTX 5080, driver 616.56, MAX-ZEROCOPY0.md row 2): heap opened on OUR view A of a section; the TITLE's view B of the SAME physical pages could be protected, guarded, unmapped and remapped, 13/13 steps, including 200 protect/unprotect and unmap/remap rounds while a 159 ms dispatch wrote the part; result right, device alive. "Only view A's part is locked (error 87)".
- MEASURED (software adapter, probe `section`, both by-view and by-section): "the view made read-only under the heap true, and the GPU writes it all the same true". The GPU path ignores the CPU protection of other views.
Eliminated, with cite:
- not MEM_LARGE_PAGES: no large-page flag anywhere in the tree (grep at 8c2ad1e, CODE);
- not the placeholder split: the failing probe allocation is a plain VirtualAlloc(MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH), no placeholder (CODE inplace.rs `private`);
- not "section view vs private": a view opened from address is locked the same way (its own range); a different view of the same section is not.
Kernel mechanism (why the open-from-address call locks the range: pin/secure of the user range on open): GUESS, not in the mirror. It does not change the routes: the MEASURED fact is "the opened VA range is frozen, other VAs of the same pages are not".

CONSEQUENCE: per-chunk protection is blocked ONLY because the design substitutes the pool with ONE private allocation that is BOTH the title's address and the heap's opened address. That is an I_Lim of the allocation shape, not of the platform. Give the card and the title DIFFERENT views of one section and per-page protection on the title's view is open (MEASURED on our card).

## 2. Ranked routes

| # | Route | Prevents a second write? | Contract | Title observes | Fault on title path | Cost | Class |
|---|---|---|---|---|---|---|---|
| 1 | TWO-VIEW POOL + GUARD ON THE TITLE VIEW: pool = one SEC_COMMIT section; title view B at the 32-bit reservation (MapViewOfFile3 into the title's placeholder); our view A (whole section, below 4 GiB) opened as the one heap; chunk pages of B made read-only from record to the consuming fence | YES, every path (hardware page protection on the only VA the title has) | keeps PB-18(c)(2), PB-1/PB-2 (identity becomes literally (section, gen, offset)), PB-6 (view A = one allocation, whole buffer), PB-12 (the write lands after the fence, not lost), G-12/PB-14 (B and A below 4 GiB). DEVIATES WT-A1 only when the title actually writes a held chunk (fault + wait for GPU): sign-off. Stricter than CP-A2/CP-A25 (on console that post-submit write is a legal race and does not stall): stated | nothing when write-once holds; a stall of one store when it does not | yes, only on a prevented write (zero if write-once is true) | two protect calls per held range per submit (RO set needs a TLB shootdown across title threads; GUESS 5-30 us each, UNMEASURED; coalesce adjacent chunks); +185 MB commit for SEC_COMMIT; a second 185 MiB of below-4GiB VA for A (U_Lim: room not counted); GPU bus traffic UNCHANGED (same physical pages as the private live serve) | I_Lim (build); U_Lim (protect cost, low-VA room) |
| 2 | COOPERATIVE WRITER HOLD: at hooked writer entries (WRITER 0x325b4f0, take paths, the sec 3.3 writer list), a destination overlapping a held chunk waits for the reader's fence before the store | YES on hooked paths only; inline stores are not stopped | PB-18(c)(2) only with full writer coverage; WT-A1 deviation (wait for GPU) on a prevented write, no fault; SILENT timing, counted | a delay inside a title function | no | a ledger lookup per hooked call, no syscall | I_Lim (coverage) + U_Lim (unhooked writers) |
| 3 | GPU-DMA SNAPSHOT under a SHORT guard: at submit, a copy-queue copy from heap A into a flight-private VRAM buffer; the title's list waits on it GPU-side and reads the copy; route 1's guard on B held only until the copy fence, not the consuming fence | changes the problem to PB-18(a); prevention only over the copy window | PB-18(a) (async copy legal while no done signal can have reached the title, counted per copy); WT-A1 deviation only for a write inside the short window | as route 1, much shorter exposure | only inside the copy window | no CPU memcpy (the prize); GPU copy of the read bytes (HEAP-PROBE: copy beats live host read at every m>=1, ring m=1 0.49 vs 0.73 ms, MEASURED); one cross-queue wait per flight | I_Lim; U_Lim (copy-queue latency) |
| 4 | COPY-ON-WRITE TITLE VIEW: B's chunk pages set PAGE_WRITECOPY (SPEC: valid only on mapped views) instead of RO | YES for the shared page: the title's write goes to a private copy, the card reads the section page | keeps WT-A1 literally (no user-visible exception, no GPU wait); BREAKS PB-1/PB-2 while diverted (B's page is no longer the section page); later reads of that page must go to the copy path until B is re-mapped | nothing | no user exception (kernel soft fault) | merge back needs unmap/remap of B at 64 KiB view granularity, a window where the title would fault; per-page divert detection (working-set query) | U_Lim (WRITECOPY on a FILE_MAP_WRITE view and the merge sequence not probed) |
| 5 | NO-ACCESS / RO VIEW SWAP for the window (unmap B's chunk, map RO, remap RW at the fence) | YES | as route 1, worse | as route 1 | yes | 64 KiB view granularity, two map calls per side, the unmapped gap faults too | I_Lim; dominated by route 1 |
| 6 | ALLOCATION-LEVEL HOLD (give-back held to the fence) | NO for the holder's writes; only the re-take | PB-18(c)(1) only (already in design-2 sec 4) | give-back delay | no | already designed | not a (c)(2) route |
| 7 | ELIGIBILITY: serve only chunks the title cannot re-address | only if such a class exists; the holder keeps its pointer from fill through submit to give-back | PB-18(b) if proven | nothing | no | a proof, not a mechanism | U_Lim (no such class shown) |

PB-13 (GPU writes set no CPU dirty bit) is the only H_Lim; nothing above depends on it (the ring is GPU-RO). Nothing above is declared impossible.

## 3. Recommended smallest buildable route: 1, with 2 as the fault-avoider in front of it

Why 1: it is the only route that is a barrier on EVERY write path, and its two load-bearing facts are already MEASURED on our 5080 (title view protectable under a standing heap on another view; GPU reads unaffected by that protection). The guard and fault-return machinery already exists for views (watch.rs view_guard, came_back, "a page of many views is guarded one view at a time"), so the new parts are: the pool as a SEC_COMMIT section with two views, a HOLD-guard kind in GUARDS (nested with the watch guard), and a fault handler that waits for the chunk's reader fence and then restores. Write-once (design-2 sec 4 part 3) stays, demoted from "the proof" to "why the guard costs nothing": the guard makes it safe, write-once makes it free.
Route 2 in front: a hooked writer waits cooperatively (no fault), so only unhooked stores ever reach the page guard; the fault count then measures unhooked writers directly.

Shape (stages, each one commit, switch off = byte-identical):
- S1 COUNT: pool as SEC_COMMIT section, B at the reservation, A below 4 GiB opened whole; no guard. Counts: protect-call cost (timed dry run on a scratch view, not the title's), low-VA room, commit. Kills the route early if protect cost per frame exceeds the ring prize (~0.3-0.6 ms, RING COUNT run 085042).
- S2 GUARD: hold-guard set inside the atomic admission (protect B's read range, THEN epoch check, THEN record; PB-18 "admission is atomic"); released at the consuming fence after the reader's GPU read is retired (PB-7 GPU edge).
- S3 FAULT HANDLER: a store to a hold-guarded page waits for that page's reader fences, restores RW, resumes; counts prevented_writes; holds no lock while waiting.
Required rules carried over: deadlock exclusion (a submission with a title-satisfied wait is never held; design-2 sec 4.2, GX-A17); no early release on timeout (fail loud, hold_over_bound); every layer write (landing, journal, canary) goes through A or another unguarded view, never B; GUARDS order per LOCK_ORDER (hold-guard changes under GUARDS; PB-9).

Must-fails (each distinguishes PREVENTED from NOT ATTEMPTED):
- contract_pb18_c2_second_write_prevented_by_title_view_guard: section, A heap, B title view; take C, write V1 via B, record+submit L reading C, card PAUSED, guard on; a second thread writes V2 to C via B. PASS requires ALL of: the write was ATTEMPTED (prevented_writes == 1 and the writer's resume time is after F_L), the canary shows L read V1, C holds V2 after F_L (PB-12: not lost). Control arm guard OFF: canary reads V2, the test MUST FAIL. A run where no write was attempted (prevented_writes == 0) is reported NOT EXERCISED, never PASS.
- contract_pb18_c2_guard_released_before_fence_fails: release injected before F_L -> canary V2 -> must fail.
- contract_pb18_c2_layer_write_never_hits_title_guard: a landing into a held chunk via B must be caught (fault on our own thread = fail).
- contract_pb18_c2_hold_release_keeps_watch_guard: watch guard + hold guard on one page; hold release must leave the page RO; fails if it restores RW.
- contract_pb18_c2_guard_then_check_then_record: write injected between protect and record must be seen by the epoch check; fails under check-then-protect.
- contract_pb18_c2_heap_view_stays_locked_title_view_free (environment control): VirtualProtect on A's range MUST return 87 and on B's MUST succeed while the heap stands; if A ever becomes protectable or B not, the route's premise changed.
- contract_pb18_c2_cooperative_wait_has_no_fault (route 2): a hooked-path write to a held chunk waits, prevented_writes stays 0, cooperative_waits == 1, canary V1.

## 4. What I could not establish

- U_Lim: cost of a read-only protect call on title threads under load (shootdown); the per-frame count of held ranges; whether coalescing keeps it below the ring prize. S1 measures it.
- U_Lim: whether the 32-bit VA space has a free 185 MiB for view A below 4 GiB (CODE comment inplace.rs open_section: a view above 4 GiB is refused for the by-view open; the alternative, open on the section itself, MEASURED leaves ~239 MB commit per 256 MiB after the process ends, so it is a cost, not a block).
- U_Lim: whether the title can see the pool's change from private to mapped (a query of the region type): SILENT, count the title's queries on it before S2.
- U_Lim: the chunk size (read at runtime from the title global; not in notes) and therefore how many neighbour chunks share a 4 KiB guard page (a neighbour's legal fill hitting the guard is a stall, counted as false_share_waits).
- U_Lim: PAGE_WRITECOPY on a view mapped for write, and a race-free merge back (route 4). Not probed.
- U_Lim: whether opening heap A while B carries a guard trips PB-16 (whole-region query refusal); MEASURED only guards set after the open. Order: open first, guard after, plus a test.
- The kernel reason the opened range is locked: GUESS; the measured behaviour is all the routes need.
