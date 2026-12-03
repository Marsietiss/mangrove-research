# ZEROCOPY-HACKS-1: hacky user-mode zero copy, what is left (Opus, 2026-12-01, paper only)

No build, cargo, game, card test or post. Existing logs and the C0 fault books were re-read with my own offline script (nothing of it is in the tree).
Labels: KIT (docs\contracts, kit 10.0.26100.9661, own words) / MEASURED (our logs) / DERIVED (arithmetic on MEASURED) / CODE (build-wcnb `crates\victory-gpu\src`) / EXA (web, untrusted) / THEIRS / GUESS.
Frame ms = what the submitting thread stops paying. Helper ms are named as such. T = title memory, H = a copy's CPU side, C = its card side.
Not designed here (not allowed): drivers, hypervisors, settings, masked atomics on title memory.

## 0. New facts found while looking (they decide the ranking)

| # | Fact | Label |
|---|---|---|
| N1 | **Our own plan race makes a copy-back hold the frame.** `REFRESH_FROM_WRITERS` serves refreshes under another copy's in-air writes by a card copy. Its plan is dropped if the global `LINE_MOVES` changed; it is made again **once**; a second change = `wait_for_other_writers` (host.rs 5691, 5716, 10840). One relay landing changes the counter **twice** (taken 6883, rebuilt 9940-10502). Last 100 lines of run 20261201-084745 (256 lists, WC_NO_BACK=2, 34.5 ms): 0.32 waits a frame, **2.13 ms a frame**, a wait has about 5-7 flights to land; "the submitting thread stood waiting for the card" = 2.1 ms, i.e. **all of it**. Reasons printed: "flights landed after the plan, again" equals the waits; the ten other reasons are 0.00 | MEASURED + CODE |
| N2 | The same wait in most other 256-list runs with that switch (median of the last 60 lines): c0 2.31 / 2.69, census 2.46 / 2.71, copy-up count 2.78 / 2.66, s0 2.22 / 2.32, ffast 1.68 / 1.33, togg-on 1.18 / 2.16, wc256 1.43. Lower: wcnb256 0.73, wcnb256-kb256 0.34, world 0.40, run 071244 0.41. Two more at 0.00-0.03 (modmenu-4, modmenu: 32 lists). At 32 lists 0.00-0.04 (there the thread stands 5-14 ms otherwise) | MEASURED |
| N3 | **So much of the toggle's -10..-13 ms is probably the list cap, not the skipped bytes**: stood waiting 13.3-13.6 ms (togg-off, 32 lists) against 1.2-2.1 (togg-on, 256). Copy-all at 256 lists ran 37.0-37.5 ms (census builds), fast mode at 256 lists 31.6-34.8. Different exes and count builds: the skip itself looks like 0-5 ms and was never measured alone | DERIVED, cross-exe |
| N4 | **The guard faults are two populations** (C0 books heavy.0 / shop.2, 40 frames each). A = blocks that fault in under 3/4 of the frames: 205 / 226 faults a frame; mostly at the address the copies are taken from (the low 32-bit heap, GUESS from the regions); many return every 2-3 frames; arming to the next title store: p1 5.6 / 5.1 ms, median 78 / 98 ms; under 0.5 ms 0.1-0.2 %, under 10 ms 1.6-1.8 %. B = almost every frame: 228 / 272 faults, **88-90 % of those blocks are only ever armed as "another view"**: the title writes at one address, the copies read the same pages at another; arming to store: median 28 / 34 ms, under 0.5 ms 1.2 / 0.9 %, under 1 ms 2.5 / 1.6 %, under 10 ms 22 / 20 % | MEASURED by me |
| N5 | Two instructions (0x573 bytes apart) are 43-46 % of all faults, about 82-84 % of population B | MEASURED |
| N6 | A block of the 174 MB copy is asked about about 17-20 times a frame (once a submission). So "sample instead of guard" stays dead at B's 229-273 blocks even after folding by physical page (229 x 18 x 64 KiB = 270 MB read a frame) | DERIVED |
| N7 | Slot 1 starts at 0x948a00000 in every log my search matched; the hot window 0x98bc00000 and its four writer copies have the **same addresses in 33 of 33 runs** that name any. The private heap's layout repeats between launches (these pieces; not shown for all) | MEASURED |
| N8 | Copy-up's frame ceiling: copies 9.9 ms on the submitting thread for about 19.7 ms of thread time (prepsplit: take 7.6, asking 10.3, stale runs 1.9) = factor 2.2. Takes are about 3.4 ms of frame, the guard class about 2-2.8 of that; its sends about 0.6 | DERIVED (one scene, another run) |

Reading: at most about 3 ms of frame is in the copied bytes of copy-up; the asking (3.4 ms thread, 1.9 submit) is judged (1b gate failed, board 07:15 / 07:38). 2.1 ms is N1.

## 1. Ranked ideas

### 1. PLAN AGAIN UNTIL IT HOLDS (our own read never waits for a landing)
Trick: `checked_flow` tries 2 plans; make it up to N (4), then wait as today. Second step if needed: compare only the line changes that touch the planned writers instead of one global counter. It is "the card holds its bytes, our own reads never force a landing" for the one case where today that costs frame time.
- **Bytes / ms:** a copy-back forced by our read: 0.3 a frame. GUESS frame **1.0-2.0 ms** (N1 ceiling 2.1; minus re-plans: MAX-PREPREWRITE-A 226 puts one at 50-150 us, 0.3-0.5 more a frame; some of the wait may reappear at another wait). Not a large share of bytes: ranked first by ms per hour.
- **Contract:** CP-A25, LD-A1, LD-A16 as today: every plan sent has passed the same title-wrote test and the same line test (the comment at 5385-5396 says the stale test is the safety, the move only asks for a new plan). WT-A1 untouched. Nothing title-visible.
- **Breakers:** second address: refused today (in place / same buffer), unchanged. CPU read, same-value store, kernel write: the stale test, unchanged, asked again each round. Remap: as today. Late list: the submission lock is held, no flight joins meanwhile (CODE comment). New only: up to 2 more askings of `title_wrote_in` (about 88 KB compared a frame today). Open for a refuter: the comment says the relay merges and empties `pending` without the line's lock: does a wait today accidentally cover that window?
- **Judged before?** Not found. Grep of all notes: only MAX-PREPREWRITE-A.md:226 (cost of one rebuild) and MAX-RESENDFIX-1.md:180 ("plans dropped after the line moved").
- **Kill test (about 2 h):** live switch FROM_WRITERS_TRIES, 2 (today, default) / 4, unit tests, then ab.py ABAB at the shop front, 256 lists. Must fail first: `checked_flow` given [Moved, Moved, Holds] returns Wait on today's code and must Send with 4; [Moved x 4] must still Wait; [Moved, Stale] must Wait at every N. In-game control: value 1 (never again) must raise the waits to about today's "plans made again" (1.0-1.3 a frame). **Stop:** "stood waiting" falls by less than 1.0 ms, or the paired frame CI contains 0, or a "title wrote the bytes" wait appears.

### 2. FROZEN T: the write guard is also the copy-on-write fence
Trick: an armed block cannot change, so T **is** H until somebody opens it. The take stops copying: it arms (as now) and queues a copy-queue DMA of the 64 KiB block from our own view of the section into card staging; the plan's queue waits for it on the card. Whoever opens the block (fault, kernel hook, our landing, remap) first waits for that DMA (bounded: our fetches measure 0.35-0.5 ms for 8-10 MB) and, only if the block can be compared later, copies T to H: on a title thread, which has 12 ms of slack at presents.
- **Bytes:** guard class: 20-23 MB read, 9.5-11.4 MB staged and noted, of the 24-26 MB sent. In scope only blocks not under a declared writer in the air and never left on the card: the refute counted 220-235 page-looks under writers against 430-475 faults, so GUESS **half: 10-12 MB read, 5 MB staged**. The rest needs a card-side twin (idea 5).
- **Frame GUESS 0.3-1.2 ms** (N8's 2.6-3.4 ceiling x half, minus about 0.1-0.3 ms to record 150-200 copies and the queue wait). Bus: 10-12 MB whole blocks instead of 5 MB = about 0.4 ms of copy queue.
- **Why it is not U1 / patch 3 / 1c:** those read live or stall on the prelude. Here the read is at the take, on an idle queue, with the block already read-only. N4 says how often an opener would meet an unfinished DMA: under 0.5 ms = 0.1-0.2 % (A) and 0.9-1.2 % (B) of openings = **about 3 a frame**.
- **Contract:** CP-A25 kept, and "bytes as at submit" (ours, stricter) kept. LD-A1 / LD-A13: kept only inside the scope rule (whole blocks may go over C only where C == H == T). WT-A1: timing only, as today's guards, plus up to 0.5 ms on about 3 stores a frame: **needs the user's sign-off** (same class as R4-S). MEM-A16 kept if every view is armed (over 64 views excluded, MANY_VIEWS). MEM-A14 / A9: opener row. WT-A26, MEM-A33 SILENT, no new answer (heap on our own view; protect / unmap / remap of the title's view 13 of 13, MEASURED stage 0).
- **Breakers:** DirectStorage by page number fills before it tells us (SECTION-HOLDER P0-1): needs a hook **before** the fill, or it is dead. Kernel write into an armed page: today's hook, must wait first. Our own landing through the second view does not fault: it must materialise H first (K9 of COPYUP-SECTION-1). Same-value store: opens the block, so it is told (better than any compare). A plan taken and dropped: the "taken" stamp must go back (UPLOAD P1-4). Every reader of H in an armed block must be given T instead: merge, resend, refresh_check, card_differs (UPLOAD P1-3's list) = the real work.
- **Judged before?** In pieces. ZEROCOPY-UPLOAD.md:152 rejected "copy only what is rewritten" because it added a protection change per page per plan: **here the protection already exists as the write tracking**. COPYUP-SECTION-1 f2 (copy queue at prepare, NOT NOW) died on 18 fence round trips to bring H back: here H is not brought back. f1 / POMXARK-P3-1 P0-1 (live read): not this. "H lazily = T" not found.
- [withheld: a contributor's unpublished results]

### 3. CARVE THE LEFT SET AT BIRTH (makes the fast mode legal; no speed of its own)
Trick: slot 1 is one 1,339 MB private block: it cannot be filled under a no-access page (nine ways, WCNB-CONTRACT 2.3), and as one section it loses the write watch (14-29 ms, judged). But the copies left on the card are 107 copies, 458 MB, and N7 says their places may repeat. So at the title's allocation, before any pointer exists, map only the **learned** 2 MiB pieces as a committed section (title view + our view) and keep the rest private and watched. A left page goes no-access; the title's first touch lands it through our view, then opens (RPCS3's second view).
- **Bytes:** copy-back stays 1.0 MB (fast mode) instead of 8-9 (copy-all, 256, lazy), but the title's read gets the right bytes. **Frame GUESS -3 to +1 ms against today's fast mode** (a cost): S0 counted 172-205 re-arm events a frame in that family (1 MiB floor, a model) x 16-22 us = 2.7-4.5 ms thread. Value = the skip could become the default without breaking MEM-A26 / LD-A11.
- **Contract:** MEM-A26, LD-A2, LD-A11, LD-A16 kept (land before the touch goes on). WT-A1 sign-off. WT-A20: kernel reads and writes of a no-access page fail; recv, recvfrom, WinHttpReadData are unhooked (REFUTE-3 B-P1-5): hook first. MEM-A11 answered by us; MEM-A33 SILENT (piece boundaries, type). MEM-A9: decommit of a view emulated.
- **Breakers:** a left piece outside the learned list (falls back to copy-back: safe, must be counted); 2 MiB pieces = several askings (one watch asking does not span allocations: MEASURED on the 32-bit heap, board 14:20 11-30); a copy that crosses piece kinds; an overlapped transfer issued before the close; textures over the piece (SECTION-HOLDER P0-3).
- **Judged before?** Whole-heap form and live conversion: KIT-MINE-2.md:73-79 (V4, its count never run), WCNB-CONTRACT.md:71 (L8 "the only correct one found"), R4-S (card stores in place; here the card keeps its copy). New: learned pieces **at birth**, no live conversion; not found.
- **Kill test (half a day, rides the read count):** per 2 MiB piece of slot 1: left bytes, title-written 4 KiB pages and re-arm events a frame, title reads; the piece list of launch 1 against launches 2 and 3. Control: shift one launch's list by one piece: the match must collapse. **Stop:** under 90 % of left bytes inside pieces that repeat, or over 120 re-arm events a frame inside them, or any unhooked kernel destination in them.

### 4. ONE HOME PER BYTE (EMUS-1 hypothesis): COUNT ONLY
Judged in section 2. Frame GUESS 0-1 ms after idea 1.

### 5. CARD TWIN FOR THE BYTES UNDER FLIGHTS (the part ideas 1-2 cannot reach)
Trick: for pages the title wrote under a declared writer, stop the dword compare on the CPU. Copy the page once into the submission's upload memory (and into H), and let one dispatch on the card do: where the page differs from the card's twin of H, store it into C and the twin (plain stores into card memory, no atomics).
- **Bytes:** 115-118 pages a frame, 0.85 MB in 29-32 thousand runs (fast mode); 201-254 pages (copy-up runs). Upload grows to 7-15 MB. **Frame GUESS 0-1.0 ms** (merge_under_writes 1.6-2.3 ms on the submitting thread in prepsplit, minus 0.6-1.2 of page copies).
- **Contract:** same rule as today by dword (LD-A1, LD-A13); LD-A14 / A15 SILENT as today. Same-value store over a card byte: lost as today (keep_stores class): no worse, no better.
- **Breakers:** **P0: every change of H that is not a send (landings) must reach the twin before the next compare, in queue order; a landing with a stale twin would put v over a newer card store.** Order it as a prelude fill, or it is dead. 174 MB of card memory.
- **Judged before?** Rule proposed for CARD blocks only (ZEROCOPY-UPLOAD section 4, not to be built on yet per its refute; U4 not designed). Not found for this path.
- **Kill test (4 h):** unit: [send, landing, card store in the air, compare] with the twin fill late must lose the store (control), in order must not. Count: ms inside merge_under_writes today (timer only). **Stop:** under 1.2 ms of submitting thread at the two spots in the fast mode.

### 6. STEP COPIES AND FILLS PULLED FROM FROZEN OR CARD BYTES
Trick: the 27-29 big steps a frame (6.9-8.1 MB) are title-memory copies made by our CPU at prepare. Where the source block is frozen (idea 2) or its bytes are in a current card copy, record a card copy at the step's place instead.
- **Bytes:** up to 7-8 MB; **frame GUESS 0.2-0.4 ms** (steps 0.40-0.55 ms submitting thread, MEASURED in a count build).
- **Contract:** CP-A25 kept; nearer the console than today (the copy runs at its queue place, not early: class D of MAX-ALIASCARD-1).
- **Breakers:** a destination the title's CPU reads, or a wait needs; a source changed between take and execution (hence idea 2's freeze); destination shown elsewhere.
- **Judged before?** CARD_STEPS=2 does 107-123 fills and 0.00 buffer copies a frame, 119-126 KB (MEASURED); U3 of ZEROCOPY-UPLOAD names the big ones, not built. COPIES_FILLS_FAST (a CPU route) judged 09:30: no gain.
- **Kill test:** count the source kind of the 28 (frozen / card copy current / neither) and who reads the destination. Control: a planted step whose source is written after submit must count as "neither". **Stop:** under 60 % servable.

### 7. ANNOUNCE THE TWO HOT STORE ROUTINES (patch or detour)
Trick: N5: two instructions make 82-84 % of population B. Detour their routine to mark blocks written before storing, and stop guarding B's blocks.
- **Bytes:** about 14 MB of guarded blocks a frame lose guard, fault and other-view arming: up to 2.76 ms arming + 1.3 + 0.45 openings (thread). **Frame GUESS 0-0.7 ms.**
- **Contract:** CP-A25 **broken for any other writer of those blocks**: a fault book sees only the first store after arming, so "only these two write there" cannot be shown from it. Title code is changed: WT-A26 SILENT.
- **Breakers:** any third writer, kernel write, inlined copy of the routine: silent loss. Only a guard kept on as a checker is safe, and that is the cost we wanted to lose.
- **Judged before?** COPYUP-SECTION-1.md:66 i3 (DEAD; THEIRS 1,000 faults removed, frame unchanged). Difference: none that helps. **DEAD**, closed with N5 named.
- **Kill test:** none worth a run.

### 8. ASK ONCE A FRAME FOR POPULATION A ("ring" rule)
Trick: A's blocks return after 78-98 ms (median). Re-arm such a block only at the last submission of a frame that reads it; until then treat it as open and compare it against H.
- **Bytes:** none removed; armings move. It saves only where the title stores twice between two askings, and the books show **1.02 faults per block and frame** (425 block-frames of 433 faults). Frame GUESS 0. Contract unchanged. Listed because it looks tempting: **DEAD on that number** (all faults of the book, A and B together).
- **Judged before?** GUARD_REST variants, worse (COPYUP-SECTION-1 b3). No test.

## 2. ONE HOME PER BYTE, judged (coordinator's question; tried to kill on paper)

**Judged before: yes, in three forms, none counted in ms.** MAX-ALIASCARD-1.md:135 (one home = the writer's buffer, push copies): refuted X1-X3 (391-491, REDESIGN); MAX-ALIASCARD-2.md:52 dropped it as the core, 298 keeps it only for unshared big copies. ZEROCOPY-SECTION-HOLDER.md:144 option A (one copy per physical range: "not a first step") and :195 option D (reserved buffers sharing tiles: end state, needs a card test). KIT-MINE-2.md:100 V7 (alias traffic stays in the GPU, bar (b)+(c) over 50 %: never run). #4750 read by a scout only (TEST-FIRST later, 0953).

| Attack | Result |
|---|---|
| **Is there frame time in it?** | Strongest attack. In the fast mode copy-back is 1.0 MB and 4.8-6 ms on the relay, which itself waits 20.6 ms for the card. What reaches the submitting thread is N1 (2.1 ms: idea 1 takes it without one home), plus the refreshes under others: 17.8 a frame, 0.27 MB, of which 14.5 are **already served by a card-to-card copy** and the reasons "two copies write", "outside", "own flights", "same buffer" are all 0.00. So per-pair copies already give most of what one home would give here. Left: the planning (not timed) and an echo of 0.84 MB (S0). **GUESS 0-1 ms.** In copy-all it would remove relay work, and the one honest A/B of relay work at 256 lists was -0.35 ms [-1.10, +0.40] (slot 1's landings) |
| Is 70 % / 37 % still true? | Board 746 is 11-28, 40 MB a frame, another build; today copy-all lands 8-9 MB (256 lists, lazy). "Our own reads" there include the descriptor mirror and the textures, which one home does not remove. 1822's "shared 37 %" is a share of block decisions of a probe that held 0 |
| Mixed 4 KiB pages | 383 pages in 33 blocks (S0): not a killer. One home does not change the merge (title dwords into card bytes), it only has one reference instead of several |
| 3 to 65 addresses | Half a killer. Card buffers at different title addresses over one page need shared tiles. EXA (Microsoft, data inheritance): for buffers every state is compatible and reserved resources inherit per 64 KiB tile, but an **aliasing barrier between uses is still required**; about 44 thousand list calls a frame, no bookkeeping of ours knows the pairs. The title's remaps become tile-mapping calls in queue order. N4 helps: B's second address is a **CPU** address, so card addresses per page may be fewer than 3: **nobody has counted them** |
| Private heap "unprotectable" | **Wrong as stated in EMUS-1.** Error 87 is only while a D3D12 heap is open over it. One home opens nothing, so it can be protected. What fails is the fill under no-access (half-landed page, no second view): WCNB-CONTRACT L1-L8. So one home alone does **not** give the private heap a legal "land on touch": that is idea 3 |
| Texture paths | Not removed: tiled formats are separate host objects; a placed texture over a home must still be told (SECTION-HOLDER P0-3) |
| `Shadow.data` users | Tiled windows have no linear CPU side: 13+ sites (scout 0953). For slot 1 (one address a page) avoidable: one reserved buffer of 1,339 MB, its CPU side linear too |
| Residency | Folding the windows moves 1.3-1.7 GB (MAX-MEMORY-1) from PC memory onto the card; heavy spots ran 13.5-14.9 GB on old builds (board 200). On demand by tile, capped |
| Barriers / states | One buffer is then written and read by neighbours in one list; today different copies are different resources and stay in the common state. Each unordered-access barrier covers more. Not costed anywhere |
| Contract | CP-A25 same duty. LD-A1, LD-A13, MEM-A16, MEM-A22: **nearer** than today. LD-A2, LD-A11, MEM-A26 not touched: after the tell the bytes are owed to the CPU, so "only on touch" is legal only with a trap that fills hidden. WT-A1 as today unless such a trap is added. GX-A31 SILENT |

**Verdict: not killed as an end state, killed as the next build.** Only the count below, and only after idea 1 (which removes the one frame cost that argued for it).

### First-reader count (`VICTORY_FIRST_READER=1`, launch only, off = one cached load; no protection except the sample row, no skip, no change of what anyone gets)
- **State:** per 4 KiB page a landing changed (hook `land::piece_at` after `done.new > 0`, and `put_changed`): generation, fence, bytes, writing copy id, heap class (slot 1 / other private / section by number of addresses), **card addresses per page**; fixed table, overflow counted.
- **First reader, first match after that landing:** (1) copy-up of the SAME copy (echo): `take_landed_in`, `take_now`, `merge_page_under_writes`, `update_around`, reader id = writer id; (2) copy-up of ANOTHER copy: same sites, other id, split by same title address / another address of the page; (3) texture path: refresh, fingerprint look, detile; (4) descriptor mirror; (5) steps, fills and small buffers (`memory.rs`); (6) kernel / DirectStorage (`kernel_writing`, and `pages_written` with a note before the fill); (7) title CPU: no hook sees it, so one landed page in 64 gets PAGE_GUARD (rules of ZEROCOPY-IDEAS 3.2: skip no-access, open parts, armed blocks; own handler first; kernel paths open samples first), switchable alone; (8) overwritten by a later landing unread; (9) freed / remapped; (10) censored (a guard replaced the sample).
- **Printed:** MB, pieces and landing ms a frame per row and heap class, and whether the submitting thread waited for that landing (`UNDER_OTHERS[6]`, settles for WHY_READ): the ms column decides, not the MB.
- **Runs:** two spots, 256 lists, LAZY_LAND 1 (shipping) and 0, copy-all and fast mode, 60 s each.
- **Controls that must fire:** a planted landing read (a) by its own copy, (b) by a second copy at the same and at another address, (c) by a texture, (d) by a title-side thread, (e) by a hooked file write, (f) by nobody: each in its own row; a build with the (b) hook taken out must show (b) as 0 while the plant ran (the zero means something); rows sum to landed pages within 1 %.
- **Stop bars:** rows 1 + 2 under **30 %** of landed bytes at either spot: stop. Also stop if row 2 alone (the one a home removes; an echo needs only a stamp) is under 15 %, or if the submitting thread's wait tied to rows 1-2 is under 1.0 ms a frame **with idea 1 on**, or censored over 50 % (title row void then, the rest stands).

## 3. Build first
**Idea 1.** One loop bound, a live switch, three unit cases, one ABAB: 2 hours, no contract change, and it is the only place found today where a copy-back holds the frame in the mode the user plays. CONDUCTOR steps 3 and 6 still apply (it has had no refute). Then the counts of 2(a), 3 and the first-reader count in **one** count build (they share the hooks at opener, landing and take). Idea 2's card test (b) can run beside it. Honest size: nothing found here takes a large share of copy-up off the frame; ideas 1 + 2 together are GUESS 1.3-3.2 ms of 32-35, and zero copy for copy-up stays capped by N8 unless the asking goes too.

## 4. Thrown out (one line each)
- Title allocations born in card memory the CPU can write (GPU_UPLOAD / steered): no protect, no write watch, CPU reads 0.01-0.06 GB/s (POMXARK T6, EXA two benches); IDEAS row 4 unchanged.
- "CUSTOM write-combine L0" that seems to land in card memory here (ZEROCOPY-WC): same read speed, not a title backing; as upload memory it saves card time, the card is not the limit.
- Read shadow over such memory: the mapping cannot be protected, so reads cannot be trapped.
- Draws reading title RAM in place: PORT_CONSTANTS 38 -> 119 ms, T54, xcl: judged.
- Fresh page under the title's address (i2), copy-on-write views (a3): alias and mapping cost; judged.
- Samples instead of guards, folded by physical page: N6.
- Opening a predicted cohort at one fault: precision 0.76, recall 0.72, but neighbour runs average 1.5 blocks, so no fewer protect calls; saves title-thread time only.
- Scatter lists written by the store path (STORE_BESIDE records): fixes are in max/beside-fix; whole-block telling, 4-store limit; frame 0-1 (STORE-BESIDE-REVIEW-1).
- Load emulation (L6) and stopping all threads (L3) for a hidden private fill: WCNB-CONTRACT:66, 69; one fault an instruction, deadlock class.
- Second GPU / iGPU DMA, AWE, large pages, PAGE_GUARD as detector, working-set queries, ETW, protection keys: dropped or dead already (IDEAS:26, COPYUP-SECTION-1 h1-h4).
- Heap over the whole pool section: pins 4 GB (THEIRS); parts are enough.
- Same-content filter for "unchanged 8 MB": 0.8-1.3 ms helper, about 0.3 frame; a stamp rider, not a route.
- Descriptor-heap mirror (19.3 MB read, 5.8 ms a frame in the fast-mode log, thread not named in the line): not copy-up of buffers, but if it is on the submitting thread it is **bigger than anything in 4-8**: name its thread first.

## 5. Sources
- **Kit graph:** two broad queries gave only page titles (tile mappings, memory coherence, system memory), and the page-mapping copy node; nothing on a host guard. Rules come from docs\contracts (page-mapping copy = GPU page tables only, MEM-A22).
- **Code graph** (src-ondemand): callers and callees of `from_writers_checked` (only caller `submit`), `merge_under_writes`, `take_landed_in`; lines confirmed in build-wcnb.
- **Exa** (generic words, three searches): Microsoft data-inheritance page (tiles, buffers), GPU upload heap spec and two public benches (CPU reads 0.04-0.06 GB/s, writes about 20), emulator write-ups (protect + dirty upload; none found uses the guard as a copy-on-write snapshot; one notes kernel reads into protected pages fail and touches the pages first). Untrusted.
- **Logs:** c0 books, copyup, togg-on / off, census, ffast, s0, wcnb runs of 12-01. EMUS-1.md read.
- **Not read whole:** ZEROCOPY-SECTION-HOLDER (options + refute), WCNB-R4S-2, WCNB-REFUTE-3, ALIASCARD-1 / 2 (refutes + cores), PRIVATE, Z1-STORES (grep only).
- **Not checked:** the wait probability per extra try; whether N1 hides behind another wait; N3 in one exe; card addresses per page; every reader of H; the modules of the two hot instructions; private-heap layout beyond the named pieces; anything on another card. Nothing was run; no idea here has been refuted by a second agent.
