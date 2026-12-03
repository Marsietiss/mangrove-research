# WCNB-CONTRACT: results left on the card (VICTORY_WC_NO_BACK=2) and the console contract

Design agent (Opus), 2026-12-01. Documents only: no code, build, cargo, game, commit or post. Kit 10.0.26100.9661, own words, rule ids of `docs/contracts/`. **NOT REFUTED YET** (CONDUCTOR.md step 3).
Labels: KIT / MEASURED / CODE / EXA / THEIRS / DESIGN / GUESS. W: = `build-wcnb\crates\victory-gpu\src` (4d97b1b0d), O: = `build-ondemand\...` (bae0aa673). "log" = counted by me in the two value-2 run logs.

## 0. Verdict: BUILD THE COUNT

Nothing that holds a page may be built from this text.

1. **Value 2 as it is CANNOT keep the contract.** It drops the only record that the card wrote (no declare, no pending range, no compare), so no reader, the title's or ours, can be served.
2. **Page ownership on the heap as it is allocated today (private, one address) CANNOT keep it.** Ownership needs the step "make the page accessible with the new bytes already in it". That takes a second address of the same page; private memory has none (2.3: nine ways looked at).
3. **Page ownership with a section behind the heap NEEDS WORK.** Known breaks left: a store waits (WT-A1 in the letter), query answers (MEM-A11), decommit (MEM-A9), calls we do not hook. Every P0 of the section-holder refute applies. Its cost is probably about as large as what it saves (section 4).
4. **The hypothesis is half right.** Both breaks need to know who holds a page's newest bytes. But three of the ways value 2 loses bytes involve no title access at all (two host copies, a copy let go, a reader of ours). A trap on the title alone leaves them.
5. The flicker: the mixed page (title and card write different bytes of one 4 KiB page) is the likely main class, not proven (1.2). **No page-granular watch can serve a mixed page while title memory is stale** (2.6): whole pages lose card bytes, changed dwords lose same-value stores. What keeps the rules is title memory that is never stale: eager landing (today), a trap that lands first (L8), or the card storing in place.
6. **True zero copy is not dead.** R4's first blocker was a Windows rule about private memory; it does not exist on a section (MEASURED). Section 7. On paper that form serves reads and mixed pages better than a trap does.

## 1. What value 2 breaks today

| # | Break | Evidence |
|---|---|---|
| B1 | The title's CPU reads the old bytes | CODE: nothing lands. MEASURED history (board 881, 11-28): 5,089 title reads of skipped write-combined memory, all in the 1.3 GB allocation, 75 blocks of 64 KiB; probe frames 125 ms, one scene. Whether those blocks lie in copies above the floor: unknown |
| B2 | The title writes a page the card also wrote: the refresh sends the whole 4 KiB page from title memory over the card's other bytes | CODE W:shadow.rs `take_now` :6724; value 2 does not set `keep_stores`. MEASURED history (board 883): 42.5 title writes a frame into skipped blocks, 515 blocks |
| B3 | A second host copy of the same bytes (window, small buffer, by-address arena) or a placed texture reads title memory | CODE W:shadow.rs `wc_upstream_keeps` :5039: shared, views and windows accepted, no spoiling. Log: our own rule would refuse 11 of 66 copies (7 views, 4 shared) at 1 MiB, 17 of 110 (13, 4) at 256 KiB. The pending range that `refresh_from_writers` and `stale_under_flights` rest on does not exist for a skipped write |
| B4 | A smaller copy (below the floor, so eager) lands in a page of the skipped copy; the landing is noted as a write; the skipped copy then takes the page from title memory, which lacks its own card bytes | CODE: `landed_beside` (W:watch.rs:3376) and the write watch name our landing to every other copy. Log, line "refreshes under other copies' writes": every mention whose reader is a 4 MiB window (1,223 of 1,614 and 3,054 of 3,438) has an eager writer below 1 MiB, 1,185 and 2,618 of them below 256 KiB. Limits: that line is a top list, not a census: the mentions are 15 windows / 36 pairs and 22 / 43 (open-world run: 1,025 of 1,043 mentions, 6 / 17); the window 0x98bc00000 is in the write-combined heap (same address as in ZEROCOPY-PRIVATE), the 256 KiB run's main pair at 0x7c6000000 is not in that heap; that the reader is itself a SKIPPED copy is not printed |
| B5 | The copy is let go (idle window, room, title releases the buffer): its card results are gone; the next copy is filled from old title memory | CODE W:shadow.rs `let_go_idle` :4650 takes windows past the idle time whatever was written; `shed_keeps` guards only the low-RAM and over-budget passes; `let_go_for_room` passes shed = false; `Drop` lands nothing unless lazy |
| B6 | The kernel reads it for a file write or send; DirectStorage reads it as a source | CODE: no hook on this line (S3, c8e9b098a, is on another branch) |
| B7 | A title store of the SAME value title memory already held | whole pages (value 2): reaches the card. Changed-dword sends (`keep_stores`, the #4340 idea): **lost** (CP-A25, LD-A1); CODE: test `a_counter_reset_reaches_the_card_only_without_keep_stores` pins it |

**B2 and B7 together: neither "whole page" nor "only changed dwords" is right on the write side.** Whole pages take back card bytes; changed dwords lose a legal store. Only "the card's bytes are in title memory before the store happens" is right. So the #4340 port is not a contract answer.

### 1.1 Numbers that do not mean what they seem to
- "MB not copied back" (43,000-122,000 MB a frame in the rows I read) is declared bytes: 1,800-4,300 ranges of about 24-28 MB, the same ranges again and again. It says that a rule "hold what is declared" holds nearly whole copies: 447 MB (66 copies) / 472 MB (110), about 7,200-7,500 blocks.
- "1,700-2,300 skipped ranges" are declarations, not blocks.
- Sent up over skipped copies, log medians: 5.3 MB (1 MiB floor, 404 lines) / 2.4 MB (256 KiB, 861 lines, max 68). First fills are in it.
- The port's "private 35 %" is decided BEFORE "shared" and "written" are asked (O:ondemand.rs:1017, then :1020). How much of it a second view would free is unknown; it is not 35 %.
- Board 883's "16.2 MB a frame in title-written blocks" is an inference: the probe could not arm blocks under a write guard, and a guarded block is one that is CLEAN since its copy. The measured part is 42.5 writes a frame in 515 blocks.

### 1.2 The flicker: two candidates with one signature
(a) B2, the title's sub-page writes. (b) B3 / B4 / B5, our own copies. Both send whole pages of stale title memory. Both can fall when the floor goes from 1,024 to 256 KiB; (b) does by construction, because the copies between stop landing eagerly inside the windows.
For (a): log, "the title wrote the writer's page but not its bytes" 8.4 and 10.2 a frame (medians of 594 and 893 lines), "its bytes" 0.00 (max 0.04). Title and card do share pages; that these are skipped copies is not shown. For (b): the pair mentions above. 
New evidence (06:13): the user still sees the refresh flicker in the open world at 256 KiB, run 20261201-060649 (coordinator: 2.89 MB a frame sent up, 110 copies; my read of the same log, still growing or paused: 110 copies, 468 MB, 7 views + 11 shared; median 1.15 MB over the last 120 lines, max 170, last lines 0.04, so no one figure stands for the run). THEIRS, not checked at its source (#4340's author, head 72b3a2448): their cover fired 11 times in 6 minutes, and about 1,300 refreshes a second send title bytes over shader writes on pages the title ALSO wrote, which the PR does not change. At 30 fps that is about 40 a frame, beside our 42.5 title writes a frame into skipped blocks (11-28) and 8-10 page shares a frame in the logs: different counters, one size. **So (a), the mixed page, is the likely main class; (b) is live but may be small.** Against (a) as the whole story: unified_back=1 with whole-page sends put 23-25 MB a frame over left copies at the shop front and the user called it clean (board 1585-1586), so a whole-page send is not always visible. **S0 decides.**

## 2. Design

### 2.1 What ownership has to be
One record per 64 KiB block of the **page** (this heap has one address per page): EAGER / CARD (one holder, fences of its writers) / LANDING / DEMOTED. CARD = exactly one host copy has the newest bytes, every title address is no-access, and **every** reader and writer, the title's and ours, meets the record before it meets title memory.
- Enter CARD at the send, only if: one holder (no other copy, live or released with a flight in the air; no placed texture; no by-address arena); the holder took the WHOLE block at or after its last note (holder refute P0-6); class not uncached (LD-A8); no transfer outstanding; recorded title protection plain read-write; handler installed.
- Entered once, never per range. Later writes add a fence value only.
- A title read or write, kernel read or write, CPU-run copy of ours, texture, second holder, let-go of the copy: land, then go on. A free: drop.
- A landed block is DEMOTED (eager: compare, fetch, merge). Its hash baseline is made anew at that moment.
- While CARD no per-submission compare is needed: the landing compares the read-back with the copy's CPU side (as O:`read_merge`). This is the one place it can beat today's LAND_ON_DEMAND.

### 2.2 What a faulting read may see when flights are not done
KIT LD-A3: before a write-back the title asked for has been told, it is owed nothing; the old byte or the newer byte are both console outcomes. LD-A2: afterwards, every byte of the work before. Our tells come after the landing of their flight (told-paths map), so whatever the title was told, the card has finished; a read-back at the fault holds it and **the title thread never waits for the direct queue** (O:ondemand.rs header). Writers still running land at their own landings, before their tell. Holes ownership does not close:
- Told early: the null-event wait that gives up (GX-A12, LD-A7), frame origin / flip at throttle 0 (GX-A21; LD-A20 SILENT). Same as eager; at 256 lists worse. A title reading on the origin's word gets old bytes, and that block is then eager at 256 lists: the stretch mechanism comes back for exactly the blocks it reads.
- WaitX is a stub (GX-A1).
- The read-back times out (2 s, O: `OUR_WAIT_MS`): today "late" = old bytes after the tell. Must be fail().
- Data then flag inside one flight: the title's limit (LD-A3).

### 2.3 Landing with no half-landed page visible: nine ways

| # | Way | Judgement | Evidence |
|---|---|---|---|
| L1 | Make it read-write, copy in, go on (`lazy.rs` does) | **BROKEN**: another thread that was told reads old bytes (LD-A2, MEM-A26); another thread's store is overwritten (LD-A16). Short, not zero; the comment at W:lazy.rs `land_ahead` says so | CODE |
| L2 | Let the kernel write the no-access page | Refused | CODE (same comment); MEASURED 998 for ReadFile into read-only (R4 map 1b) |
| L3 | Suspend the title's other threads for the copy | **Do not.** Stops user code only; misses new threads, kernel writes, DMA; Microsoft says not for synchronisation, deadlock if the suspended thread owns a lock we need; a runtime's source rejects it for that reason | EXA; cost per fault GUESS (tens of threads) |
| L4 | Open the heap in place, the card stores | Dead: protection under an open part is refused (87) | MEASURED (CARD row 4); R4 / R5 |
| L5 | Protection keys (per-thread access) | The processor has them (Ryzen 9 9950X3D); I found no Windows user call to tag a page. Absence of evidence only | EXA |
| L6 | Serve the faulting load from a side buffer by emulation, never open | Needs a decoder for every load form, one fault an instruction, kernel calls still fail | DESIGN (`titlewrite/decode.rs` has stores) |
| L7 | Free the private piece to a placeholder and map a filled view | The fill is invisible, the swap is not: a hole, and a race with stores between the copy-out and the free; needs a pieced heap and one asking per piece | EXA (exact placeholder size, pagefile-backed views allowed); KIT-MINE-2 V4 |
| L8 | Section behind the heap (or each 2 MiB piece) **at allocation**; title's view no-access while CARD; filled through our view; then opened | **The only correct one found** | MEASURED on section views (MAX-ZEROCOPY0; the port's tests) |
| L9 | Never trap; leave out blocks seen read before | no promise for the first read of a new block; judged 11-28, line closed | MEASURED history |

**What L8 costs this heap:** the kernel write watch (EXA: only memory made by VirtualAlloc with the flag) becomes 64 KiB guards, about 19 us a written block; decommit of a view is not possible (MEM-A9 must be answered by us); Type and allocation base change in queries (MEM-A11, A33); the section is committed whole (MEM-A1). In its favour: the title made no protect / decommit / free / reset call into its 6 private allocations in 183 s (MEASURED, board 1784), and slot 1's asking, 3.4 ms a frame, goes.

### 2.4 The other holes
- **Kernel access to a no-access page** fails, it does not fault (EXA: probe-and-lock raises inside the I/O path; MEASURED 998). Hooked calls land first; the title's real import table has not been parsed, so unhooked calls **cannot be claimed kept**.
- **Transfers issued before the close** hold the physical pages (EXA; MEASURED: 7.7-7.9 k of 8,192 pages changed after a protect, unnamed). A later landing puts older card bytes over newer file bytes. Needs an outstanding-transfer table.
- **DirectStorage by page number** cannot name this heap (MEM-A12 / A13). It can name section pages (holder P0-1).
- **Two host copies:** refuse. Run 1b: 301,439 second-copy events in 35 of 761 leasable private blocks (declared writes only, reads not counted). A later second holder: land, demote, tell it, in the same submission.
- **A page both sides write** (LD-A15 SILENT for the same byte): land first, then the store wins over finished flights; for a running flight either value per byte. Not silent: a title byte the card did not write survives (LD-A16, CP-A25). The late path must therefore take the title's store into the CPU side before it compares. UNPROVEN.
- **Free / decommit:** contents undefined (MEM-A6, A9): drop the record, land nothing. But the title's own allocator reuses this heap without any call: reuse shows as a first store into a CARD block: a wasted landing and a demotion. **Over a drive the owned set erodes to nothing** unless blocks are taken again after N quiet frames; the port has no such path. Remap: only mappable reservations (MEM-A13), not this heap.
- **A page the title touches every frame must be demoted.** One touch costs about 0.1-0.3 ms of a title thread (GUESS; THEIRS 0.08), an eager piece about 0.026 ms of relay time (MEASURED: 11.6 ms / 450): a touch a frame is several times dearer than eager. So: demote at the first touch, as the port.
- **Device removed or a read-back failure** = fail(), never go on.

### 2.5 The count: yes, one exists that changes nothing the title sees

**S0, the write side and the holders** (no protection, no trim). Run EAGER (value 0: the picture is right) with value 2's test as a shadow decision. "Would be owned" = the 4 KiB pages our landing really CHANGED in a copy value 2 would keep; that is the card's true write set (declarations are useless, 1.1). Per frame: those pages and blocks; of them, what refreshes take **by cause**: title (watch or fault, no note of ours), the copy's own landing, another copy's landing, kernel / DirectStorage, our tells, first fill, unknown; for the title's: changed dwords against page bytes (the rest is what B2 would take back); **mixed pages and blocks (card-changed and title-written within 60 frames), and the share of the card's changed bytes in blocks never mixed**; pages with a second holder (copy, texture, arena); copies let go with such pages (B5).
Limit: the write watch names pages, not writers; a page both a landing and the title wrote since the last asking is "unknown", printed, never added to either side.
Controls: causes add up to bytes taken (misses printed); unit test: a planted landing of a second copy counts "other copy", and the same test with attribution forced to "title" must FAIL; a planted title store counts "title".

**S1, touches (the reads).** A read cannot be seen without a page-table event. The existing no-access probe (`probe/class.rs`) is no answer: kernel calls fail while armed, and a run with it crashed (070559). Invisible and cheaper: **take sampled pages out of the working set and see whether they came back.** `VirtualUnlock` on unlocked pages removes them (EXA, documented); the next access by anyone, the kernel included, is a soft fault Windows serves itself: no exception, no protection change, no handler, no failed call. `QueryWorkingSetEx` says whether the page is back; `InitializeProcessForWsWatch` + `GetWsChangesEx` give address, faulting PC and thread id (EXA), so title, our readers and the kernel can be told apart. The write watch names writes; came back and not named = read.
- Write-watch notes survive: EXA (a reverse-engineering note: working-set removal itself captures the dirty bit); MEASURED on this PC by our test `emptying_the_working_set_keeps_write_watch_and_protection` (MAX-LANDFREE-1). That test empties the whole set and has no writer thread: repeat with `VirtualUnlock` on a range under a writer before any game run. A lost note there = S1 is dead (it would change what the card sees).
- Window: after the block's landing, until the card's next declared write. 1 block in 16, at most 64 blocks a round, rounds of 100 ms; stop below 2 GB free (removed dirty pages may go to the page file, EXA).
- The title sees only time. (The console does not trim title memory, KIT via MAX-LANDFREE-1: the run is not for timing.)
- **Controls that must fail:** (i) a planted thread reads page set P every round: at least 99 % counted, under our PC; (ii) set Q, never read: 0 (neighbours brought in by a fault would show here; then only block numbers count, or none); (iii) the same build with the trim left out: 0; (iv) records lost by the WsWatch buffer (the API reports them) = 0, else the round is thrown away. The buffer takes every fault of the process (313,000 a second were seen in loading), so loss is likely there; count in the world only. If it always overflows, only touched / not touched by QueryWorkingSetEx is left, without who, and "our readers" must be subtracted by notes.
- Blind: a second touch in a round; a page our own reader brought back first (printed "unknown", never "not read"); scenes not visited. A zero says "not here", never "never".

### 2.6 The mixed page: which bytes must survive, and can a page watch tell them apart

**Rules.** LD-A1 (GUARANTEE): one copy, in place; the card's stored bytes stand, every byte the card did not store keeps the title's. CP-A25: a submission sees every title store made before it, **whatever the value**. LD-A13: for raw stores and end-of-pipe values the card's unit is the dword (alignment not stated), so inside a card-stored dword all four bytes are the card's. LD-A14 SILENT for narrower writers (our duty: bytes only). LD-A15 is SILENT only for a byte (or its dword / line) both write while the work is in flight; after the tell a title store is ordinary. So two disjoint sets of bytes must both survive, and a same-value store counts as a store.

**A page watch cannot do it while title memory is stale.** Known: title page T, what the copy last took H, the card's page C, and the bit "written". One dword with T = H = 0, C = 7. History 1: the title stored 0 again after the card's 7 (a reset): the console holds 0. History 2: the title stored elsewhere in the page: the console holds 7. T, H, C and the bit are equal in both. No rule on them is right in both. This is missing information, not a race: sending only READS title memory, and a store during the read is named at the next asking. (A finer watch does not help unless it sees every store.)
**It becomes exact when title memory holds the card's bytes at the moment of the store** (T = H = C before it): a same-value store then changes nothing on the console either, and T against H finds every other store.
**The other direction has the check-then-store race:** our landing puts card bytes into a live mixed page by reading the title's dword and storing the dword (W:safecopy.rs `merge`), so a title byte stored into it in between is lost. LD's code map lists it; it is in eager today (R3 was the same on the card). On the CPU a cure without a read exists: store only the changed BYTES; cost not measured. It does not cure P0-1 (the stale read).

| | What is done | Card's bytes (LD-A1) | Title's same-value store (CP-A25) | Verdict |
|---|---|---|---|---|
| M1 | whole page (value 2; unified keep 0) | lost | kept | BROKEN |
| M2 | changed dwords (`keep_stores` 1, the #4340 idea) | kept for whole dwords; a changed byte sends its dword with stale bytes beside it (CODE `word_runs`) | lost | BROKEN |
| M3 | learn: the first title write into a block of a left copy makes the block eager for good | lost once a block | lost once a block | BROKEN once: a better EXPERIMENTAL switch than M1 / M2, not the contract |
| M4 | trap, land first (L8) | kept | kept | UNPROVEN; the block is eager afterwards |
| M5 | eager landing of mixed blocks (today) | kept but for the merge race | kept | today's standing |
| M6 | the card stores in place; title stores trapped while stores are in flight (section 7) | kept | kept | UNPROVEN; title memory is never stale |
| M7 | replay every title store into a log | kept | kept | a fault a store; THEIRS 590 faults a frame 69 ms, about 6 with their replay |

**Why keep_stores 1 was a broken picture.** MEASURED (board 1577, 1585; runs 144357, 154708): the largest indirect mesh group count goes from 294 to 14,786 (256 lists) and 14,803 (32 lists) with it, and stays 293-294 with whole pages. CODE: the pinned counter-reset test shows the shape: the title stores 0, the value the copy's CPU side already holds, while the card counted up; equal, never sent, the counter runs on. That is CP-A25 broken by M2; not lateness (same at 32 and 256). More breaks of the same form, from code, not shown in a picture: the dword around a changed byte; A-B-A between two askings; sends that bypass the switch (`copy_now`, first fill; MAX-UNIFIEDBACK-1 section 6).

**What it does to this design:** every contract-keeping form leaves a mixed block eager (M4 after the first touch, M5) or in place (M6). A trap helps only blocks the title never touches. Their share of the card's changed bytes is THE number; S0 prints it.

## 3. Contract map

"Private" = the design on today's heap (L1). "L8" = section-backed. All "KEPT" in the L8 column are claims for the refuters.

| Rule | Value 2 today | Design L8 | Private L1 | Test (control must fail) |
|---|---|---|---|---|
| LD-A1 one copy; unstored bytes keep the CPU's value | BROKEN (B2-B5) | UNPROVEN: one holder, every path asks | BROKEN | `contract_ld_01_owned_stress`; control: landing on an open page loses |
| LD-A2 told = visible | BROKEN (never lands) | KEPT for the same flight | BROKEN (window) | `two_readers_of_an_owned_page_after_the_fence`; control L1 shows an old byte |
| LD-A3 nothing owed before | KEPT | KEPT | KEPT | `contract_ld_03` |
| LD-A4 signal flags | unused | unused (stricter) | same | `contract_ld_04` |
| LD-A5 plain signal SILENT | our guess (write-back) is not served | guess served | window | `contract_ld_05` |
| LD-A7 / GX-A12 null-event wait | BROKEN | BROKEN, not fixed here | same | `contract_ld_07` |
| LD-A8 uncached labels | not write-combined, so not skipped; a tell of ours INTO a skipped copy is B4 | KEPT if the class is refused and tells land first | same | `a_tell_into_an_owned_block` |
| LD-A11 / MEM-A26 write-combined reads return the bytes | **BROKEN** | KEPT for user-mode reads | BROKEN (window) | `contract_ld_11` (read, write beside, host call) |
| LD-A14 narrow writers SILENT | whole pages take back neighbours | changed bytes only | same | `contract_ld_14` |
| LD-A15 same byte, both write SILENT | the title wins a whole page | one of two values, per byte | same | `contract_ld_15` |
| LD-A16 / CP-A25 title's bytes survive; every store before the submit reaches the card | same-value store KEPT; neighbours taken back | UNPROVEN (late path) | BROKEN (lost store) | `a_same_value_store_reaches_the_card_from_an_owned_block`; control: changed-dword send fails |
| LD-A17 / GX-A6 order SILENT | n/a | fence order per page (holder P0-2) | same | `an_older_piece_never_ends_on_a_newer_one` |
| LD-A20 / GX-A21 / GX-A31 frame events | old for ever | as eager: guess | same | `contract_ld_20`; count touches whose last tell is a frame event |
| LD-A21 query results into the heap | B4 | tell lands first | same | `a_resolve_into_an_owned_block` |
| LD-A23 texture over the block | B3 | hold refused | same | holder P0-3's test |
| LD-A27 kernel reads SILENT | BROKEN by our own duty | KEPT hooked, UNPROVEN unhooked | same | import parse; S3's test |
| MEM-A1 / A6 backing, contents | KEPT | KEPT if committed at once | KEPT | `contract_mem_01` |
| MEM-A5 / A9 states, decommit, free | KEPT | **BROKEN** until we answer decommit | KEPT | `contract_mem_09` on the section heap |
| MEM-A8 / A17 cache mode | KEPT | KEPT | KEPT | none |
| MEM-A10 protect calls | KEPT | must end CARD first, return the title's old value | same | `a_protect_on_an_owned_block` |
| MEM-A11 query (GUARANTEE) / A33 SILENT | wrong as today | **BROKEN** more: no-access, mapped | BROKEN: no-access | MEM Q2; query equal before / during / after |
| MEM-A12 / A13 / A16 aliases | n/a | KEPT (our view cannot be named) | KEPT | `a_private_allocation_has_one_address` |
| MEM-A14 atomic replace | n/a | n/a (L7 would break it) | n/a | none |
| MEM-A22 / A24 page-mapping copy naming the heap | not carried out today | SILENT; refuse, count | same | counter = 0 |
| MEM-A25 / A27 classes | by reservation | same; uncached refused | same | `contract_mem_25` |
| MEM-A29 / A30 GPU read-only | n/a | never owned | same | `contract_ld_12` |
| CP-A1 / GX-A17 held lists | write while held: B2 | UNPROVEN: no wait on the held flight | same | `a_title_write_while_held_into_an_owned_block` |
| CP-A2 read moment SILENT, CP-A7 drain | KEPT | KEPT | KEPT | none |
| CP-A14 / A20 GPU copies we run on the CPU | BROKEN (source is old title memory) | land first | same | `a_cpu_run_copy_from_an_owned_block` |
| WT-A1 a store never faults or waits for the GPU | KEPT | **BROKEN in the letter**; timing only, if no title progress is needed | same | `a_held_store_needs_no_title_thread` |
| WT-A3 true faults reach the title | KEPT | UNPROVEN (freed under a fault) | same | `a_free_under_a_fault_passes_it_on` |
| WT-A20 / A21 kernel writes, completion | B2 | **BROKEN** until the transfer table exists | same | overlapped read across the close |
| WT-A22 page-number writes | cannot name this heap | same | same | none |
| WT-A25 / A26 filters; handler order SILENT | KEPT | SILENT (a title DLL has a vectored handler) | same | `contract_wt_26` |
| GX-A4 submit flushes nothing | KEPT | KEPT | KEPT | none |
| GX-A10 reuse after a fence | KEPT | KEPT (drop the record) | same | `contract_gx_10` |

SILENT rows give no freedom: they are counted or go to the user. Stricter than the contract, ours: no torn block at all; land before every store.

## 4. Cost in ms against today

Today (eager): 13-25 ms of **relay thread** time a frame for about 25 MB; private heap 11.6 ms, 450 pieces, 59 % of bytes; slot 1's asking 3.4 ms (MEASURED). Full skip by class: 34.82 -> 29.65 ms a frame at matched draws, **-5.17** (MEASURED), about 3.6 of it on the preparing thread (R6 check, arithmetic). Value 2 (log, unpaired): 29-30 ms a frame, 6.4-6.7 ms copying back for 1.0-1.1 MB at 1 MiB; 4.5-4.8 ms for 0.5 MB at 256 KiB, other scene.

| Item | ms | Label |
|---|---|---|
| Protect at every skipped range: 1,700-2,300 x 8.1-11 us | +14 to +25 a frame: impossible; hold once | arithmetic on MEASURED units |
| Close once: 7,200-7,500 blocks x 8-11 us | 58-83, once, spread | arithmetic; blocks = all declared, upper bound |
| A fault (read back 64 KiB, merge, open) | 0.08 / 0.1-0.3 | THEIRS (RTX 3060) / GUESS |
| First touches: 75 + 515 blocks | 60-180, once, on title threads, in bursts | MEASURED counts (11-28), GUESS unit |
| Touches a frame before demotion | 3-4 read, 5-16 written pages / 42.5 writes | THEIRS / MEASURED (11-28) |
| Owned set left after demotion | about half: (1,223 put blocks - 590) / 1,223 | GUESS: two runs, two scenes, may not be the same blocks |
| L8 guards: 19 us a block; 2.4 MB = 36-581 blocks, 5.3 MB = 81-1,295 | +0.7 to +11, or +1.5 to +25 thread time | bounds from MEASURED unit and bytes; bytes include first fills |
| L8: 64 KiB taken instead of 4 KiB parts | up to 16 times those bytes; older run: 29 MB became most of 114 | CODE comment |
| L8: slot 1's asking gone | -3.4 | MEASURED |
| Fetch + merge + compare saved on the owned half | about -1.5 (59 % x half x 5.17) | GUESS |
| **Net** | **about -4 to +23 thread time; frame time unknown, likely near zero** | GUESS |

**The strongest reason against:** the form that keeps the contract gives up the write watch of a heap in which 2.4-5.3 MB a frame is sent up, and loses every block the title touches once, to save roughly half of 59 % of a 5 ms gain. The gain of value 2 comes largely from not knowing what the card wrote; the contract is exactly the duty to know it.

## 5. P0 / P1

**P0**
- **P0-1 Half-landed page (private).** T1 and T2 were told F. T1 reads page p: fault, opened, copy under way. T2 reads p's end: old bytes after F; no fault, no line. Only L8 closes it.
- **P0-2 Lost store (private).** In the same gap T2 stores a dword; the copy puts the card's older byte over it.
- **P0-3 Two holders.** Window W holds p; the card then writes p through small buffer B (eager); B lands in title memory under W's hold; W's later landing overwrites B's bytes wherever W's card side differs from W's CPU side. Needs: refuse; in-air by page over all copies, live and released; fence order.
- **P0-4 Copy let go.** Idle window retired while CARD: the only copy of the bytes is gone (live in value 2 today, B5). CARD keeps the copy alive, or lands before the retire.
- **P0-5 Readers that work by notice.** Nothing is written in title memory, so a texture or a second copy (`nothing_new`) never looks: old with no bound (holder P0-3, P0-4).
- **P0-6 Outstanding transfer.** Overlapped read issued into p; submission sent; p closed (succeeds); bytes arrive unseen; the title touches p; the landing writes older card bytes over the file's.
- **P0-7 Unhooked kernel call** with a pointer into a CARD block: an error the console never gives; a short save is silent. Import parse first.
- **P0-8 The holder did not take the whole block** (holder P0-6): refresh of 4 KiB, 64 KiB held, the card reads another 4 KiB: the title's bytes never get there.
- **P0-9 Read-back timeout** = old bytes after the tell. fail().
- **P0-10 Deadlock on a held list.** A handler that waits for anything which needs the faulting thread's own store (GX-A17). The port does not wait in the title's order; any change that does re-opens this.

**P1**
- P1-1 Declared is not written: 447-472 MB held, data no shader wrote faults too.
- P1-2 Erosion by the title's own allocator; re-taking after N quiet frames needs its own storm bound.
- P1-3 Hash baseline after a demotion, or the first compare lands everything.
- P1-4 Told-early paths + demotion = eager at 256 lists for the read blocks (the stretch again).
- P1-5 64 KiB grain: one title dword beside card results demotes the block (8-10 page shares a frame in the logs).
- P1-6 The guards must go through the holder's table; the LAZY_LAND failure (stretched geometry) was the watch reopening closed pages.
- P1-7 A commit over committed pages or a GPU-bits protect reopens a closed page silently (R4 map P3).
- P1-8 Query answers change over time (MEM-A11).
- P1-9 Handler order against the title's DLL (WT-A26).
- P1-10 A copy queue reads a buffer the direct queue may be writing: driver answer untested.
- P1-11 Live switch-off must land every block first.

## 6. Smallest first stage

**S0 only** (2.5). `VICTORY_WCNB_COUNT`: unset or `0` = byte-identical (one load; a test asserts 0 protect, 0 trim, 0 new lock), `1` = count. Value 0 (eager), 32 lists, shadow decision at floors 1024 and 256 in one run. `wcnoback.rs` plus the call sites in `take_now`, the landing note and the let-go paths. Scenes: bar, a drive, a scene change.
Bars (DESIGN, to be refuted before the run):
- other copy + first fill + let-go at or above 50 % of the taken bytes: the holders are the first thing to fix; title traps would not cure it: **stop the trap design**.
- the card's changed bytes in never-mixed, single-holder blocks under 50 %: a trap has too little to own: **stop the trap design, go to section 7**.
- title-touched (written) blocks above 5 % of the blocks the card wrote (V8's bar): the owned set is small: **stop**.
- distinct title-written blocks of slot 1 above 180 a frame (3.4 ms / 19 us, the asking it replaces): L8 costs more than it frees: **stop**.
Only if all pass: S1's host test (no game), S1 in the game, then an independent refute of L8.

Today, contract-safe: no skip of landing except `unified_back=ro` (MEM-A29 / A30, for a conforming title). WC_NO_BACK=2 may stay an experimental switch, off by default; its text should name LD-A1, LD-A2, CP-A25 (neighbour bytes) beside MEM-A26 / LD-A11.

## 7. True zero copy: what died of what, and what a section behind the private heap reopens

| Route | Died of | Kind | What would have to be true again | Reopened by a section (second view)? |
|---|---|---|---|---|
| R3: check, then store, on the card | between the card's load and its store a CPU store is undone (1 per about 194 spaced stores); plain loads stale; the compare-exchange control loses 2.8 % (MEASURED, on HostWc / PlainWc, not the heap's Var::Host) | **hardware / driver** (no read-modify-write that is atomic against CPU stores over the bus); the duty broken is LD-A16 | card atomics coherent with CPU stores (the PC Map page shipped in the kit does not promise that) | No. But the check is then not needed (next row) |
| R4: write protection, so no title store is in flight | P0-1: Windows refuses a protect inside an open part (87, MEASURED). Beside it: take-to-protect window (P0-2), pending transfers (K1), kernel calls (K2, K3), commits that reopen (P3, P4), held-list deadlock (S3), our own writers (K11) | P0-1 **Windows, private memory only**. K1-K3 Windows + WT-A20. The rest **contract / design**: LD-A16, GX-A17, MEM-A5, A10 | P0-1 gone; each other row answered with a test | **Yes: P0-1 is gone.** MEASURED (MAX-ZEROCOPY0 section 2, rows b-d2, f-m, probe sections): the heap open on OUR view, the TITLE's view made read-only / no-access and back, card stores landing under it, the CPU write faulting and landing, unmap and remap during a running dispatch. All other rows stand; K11 changes form (our writes through our view do not fault, so they must bar first) |
| R5: store only dwords whose four bytes all changed | four data-loss sequences (an unfetched store landed again over a title write; our own store taken for the title's; an older CPU landing over a newer card store; a card store nobody notes); prize 0.5-0.6 ms, ceiling about 2.8 relay wall (reviewer's arithmetic) | **contract + bookkeeping** (LD-A1, LD-A16, CP-A25: the twin and the copy's CPU side did not move together); value | block-exclusive landing, which is R2 / R6 | No |
| R6: R2's lease, whole-word stores, no check | NOT dead: A/B first. Open: sign-off (LD-A13 alignment, LD-A15), read-modify-write class, two holders, straddles | contract (sign-off), value | E1 at or below -2.0 ms; the sign-off | **Partly:** with the write trap no title byte is in flight under the stores, so the LD-A15 half of the sign-off goes. LD-A13 stays, for other GPU writers of the dword |
| Section holder (land on demand, the 41 %) | P0-1..6: landing after a page-number write; order of two landings; readers by notice; second copy in the same submission; port holes; holder did not take the whole block | **contract + bookkeeping**; none is a Windows refusal (a page-number write faults nowhere on the console either, WT-A22) | its six P0 answered with tests | Not needed there. The same mechanism on a section-backed private heap is simpler: one title address, no page-number writes |

**What a section would give (R4-S, DESIGN, not refuted):** slot 1, or 2 MiB pieces of it, backed by a committed section at allocation; parts opened on our view; the store pass puts the changed dwords into the real pages; the title's view read-only, for leased blocks only.
- Reads never trap and are right after the tell (LD-A1, LD-A2, MEM-A26: one copy, as on the console). Nothing half-landed to hide: the bytes are there before the tell, and before it LD-A3 owes nothing.
- Mixed pages are right by construction: a title store into a leased block waits for the card's sent stores into that block, the block leaves the lease, and the store goes into memory that holds the card's bytes. T is never stale, so whole-page sends and same-value stores are both right (M6).
- Breaks left: WT-A1 in the letter (bounded; only fences of work already on the queue, else fail()); MEM-A9 decommit and MEM-A11 / A33 query answers (views); WT-A20 pending transfers; unhooked kernel writes into a read-only page; GX-A17. Second holders refused (35 of 761 blocks in run 1b). Narrow writers (LD-A14) and read-modify-write stay on the CPU landing.
- Cost: guards for the write watch as in section 4 (+0.7 to +25 ms thread time by its bounds, -3.4 asking), the store pass (8 MiB of dwords 0.44 ms, MEASURED), and the lease. Protecting and lifting 450-760 blocks every landing would be 2 x 8-11 us each = **7-17 ms a frame of thread time** (arithmetic on MEASURED units): so a lease must be held over many frames, or it does not pay. Runs joined into one call make it cheaper (not measured for blocks).
- A mixed block leaves the lease at the title's first store: the same never-mixed share (S0) decides how much stays in place.

**What must be true for it to live:** (1) E1's A/B shows at least 2 ms of frame time in the private half; (2) S0: never-mixed share and title-written blocks inside the bars; or V4's carving passes; (3) the import table shows no unhooked kernel write into this heap, and the count of overlapped reads into it is 0; (4) a card test on a committed section of 1.3 GB with parts on our view: open, protect the title's view over open parts, store, fault, lift, free order; control "protect the opened view = 87". THEIRS (EXA, two testers): a partly committed section is refused as a heap, and one opened from its mapping must be under 4 GiB; 1.3 GB committed is inside both; (5) an independent refute of R4-S.
Not settled by any backing: the told-early paths, LD-A14, the read-modify-write class.

**Which first:** E1 (the A/B build exists) and S0, because both can end it cheaply; then the card test (4); then the refute. If E1 misses its bar, the section does not help: the prize is missing, not the mechanism.

## 8. Sources, and what each gave

- **Code graph** (src-ondemand): callers of `land`, `decide`, `beside_page`, `landed`, the readers behind `touching`. It has no `wc_upstream_keeps` (another tree): that, and all bodies, read in the worktrees.
- **Kit graph:** re-opened the descriptor-heap section (write-combined reads uncached, not forbidden) and the Series cache section (flushes done before the fence value). An open question returned only titles. Everything else rests on `docs/contracts`, not re-opened.
- **Notes graph:** ZEROCOPY-PRIVATE re-backing, KIT-MINE section 5. Grep gave what the brief did not name and what matters most: MAX-WCNOBACK-1, MAX-LANDFREE-1, board 870-883 (`attr_skip`: the same question, judged 11-28).
- **Exa:** VirtualUnlock, working set, QueryWorkingSetEx, WsWatch; GetWriteWatch and the trim note; SuspendThread; placeholders and mapped views; probe-and-lock; protection keys. Search words only.
- **Second round (coordinator's message):** MAX-ZEROCOPY0 section 2 re-read (rows a-m), the keep_stores board lines and test, `word_runs`, `merge`; Exa on heaps opened from an address or a file mapping (Microsoft pages, two tester posts). The world run and #4340's claim: as stated in 1.2.
- **Logs:** the two value-2 runs, then the world run; one area, warm cache, unpaired.
- **Not checked:** the title's import table; L8 on 1.3 GB; `VirtualUnlock` on a range under a writer; neighbour fault-in; WsWatch overflow in the game; whether the 75 and 515 blocks lie in copies above the floor; whether the page-share counts are of skipped copies; frame time of anything; `memory.rs` arena; the told-paths map line by line; other cards, Wine. Nobody has refuted this file.

---

## REFUTE 1 (contract), 2026-12-01 (Opus, independent; documents and code reading only; file read at 40,896 bytes)

**Verdict A (R4-S, section 7): DO NOT BUILD.** The Windows refusal is gone; the bookkeeping that killed R5 is not answered, and section 7 does not name it for R4-S. Six P0. The committed-section card test and a written lease life may follow; nothing that stores or holds.
**Verdict B (S0): BUILD WITH CHANGES.** Nothing it does is title-visible in itself except time, and time can change an answer on rules this tree already breaks (B-P1-1). As specified it cannot see the number it exists for (B-P0-1, B-P0-2).
Lines: W = build-wcnb, O = build-ondemand. A sequence is an interleaving the code or the design permits, not one seen in a run. Labels as in the header.

### The text against itself
- **T1.** Section 6 bar 2 (never-mixed share under 50 %) says "go to section 7"; section 7 condition (2) needs the same share inside the bar. The bar sends R4-S the case that kills it. One outcome, one sentence.
- **T2.** M6 and "mixed pages are right by construction": the block leaves the lease at the title's FIRST store, so a mixed block is M6 for one store and M5 (eager, with its merge race) for the rest of the run. R4-S cures mixed pages only in blocks that are not mixed. Say M5. (Section 7 admits the leaving, then keeps the claim.)
- **T3.** M6 traps "while stores are in flight"; section 7 is read-only over many frames. Two designs with two fault counts; only the second is costed.
- **T4.** 1.2(a) and P1-5 read "wrote the writer's page but not its bytes, 8.4 / 10.2" as title and card sharing pages. CODE (W shadow.rs:4197-4227, 5685-5733): that answer is given when the journal names the page **or cannot say**, and the bytes EQUAL the copy's reference. On this heap our own landing is a store the kernel watch names, and the reference takes the landing: an echo of a landing gives exactly this answer. So the figure is no evidence for (a). "Likely main class" then rests on the 11-28 counts and on another tester's counter: GUESS.
- **T5.** "The title thread never waits for the direct queue" (2.2) and "waits for the card's sent stores" (7) are different designs; the contract map has no R4-S column. Every row must be answered for R4-S before a verdict can stand on it.

### A. P0
- **A-P0-1. In-place stores leave the copy's CPU side behind; one title byte then sends old card bytes over new ones.** CODE: `merge_under_writes` (W shadow.rs:5941-6110) takes "T differs from the CPU side" as the title's write and sends those runs up. An in-place store moves T and not the CPU side. Sequence: leased block, dwords X1..Xn stored 7 in place by S10 (CPU side still 0). The title, told of S10, stores one byte elsewhere in the block: fault, wait, lift, the 64 KiB block noted. S12's refresh runs while S11 (sent, writes X1 = 8) is in the air and declared: T against the CPU side differs in X1..Xn; the 7s go up behind S11, over the 8. The card reads 7 (LD-A1, CP-A25). Same root after leaving: an eager landing of S11's declared range compares its read-back with the 0s and lands 7 over a 9 the title stored after the lift (LD-A16 duty). This is R5's first reason; a section does not touch it. Fix: R2's hand-back of the whole block, per byte, into the CPU side BEFORE the lift; twin and CPU side move together with each store pass that was really sent (a barred pass moves neither; a twin not moved loses a later store of the old value). Test first: `a_title_byte_in_a_leased_block_sends_only_itself`; control, no hand-back: n dwords go up.
- **A-P0-2. T is stale while stores are in the air, so "whole-page sends are right" is false.** S10 sent, not run: T has the old bytes. A whole send of that page now (first fill, a copy made again, an unknown note, an opening by someone else) goes up behind S10 and over its bytes. Today `pending` stops this (`update_around` leaves declared ranges out, W shadow.rs:6343; `stale_under_flights`). If R4-S stops declaring, that guard is gone; if it keeps declaring, A-P0-1's path runs. Fix: pending kept for leased stores until their fence. Test: `a_whole_send_waits_for_the_stores_in_the_air`; control, no pending.
- **A-P0-3. An older landing over a newer in-place store** (the lease over many frames). The lease begins at S12 while S10's eager landing of the block is still to come on the relay (same copy, a released copy, another copy, a tile read-back). It writes through our view or bars nothing: no fault. S12's store is in T; S10's piece puts its older value over it; everyone told after that reads it (LD-A2). Holder P0-2 in this form. Fix: entry only when no flight of ANY copy, live or released, has the section page declared; a piece that meets a leased page is ordered by fence or refused. Test: `an_older_piece_never_ends_on_an_in_place_store`.
- **A-P0-4. Readers that work by notice are not told.** An in-place store is no CPU write: no watch, no guard, no `landed_beside` (graph: called by land's flush and ondemand's `tend` only), so no `descriptor::remapped`. Placed textures, hash / fingerprint readers, a copy made later stay old with no bound (holder P0-3; section 7 has no row). "Second holders refused" was counted from declared WRITES; readers were never counted. The plain cure, a note after the fence, makes the copy itself take its own block (A-P0-2). Fix: a note at every address after the store's fence and before its tell, "already in copy C"; or refuse blocks with a placed slot or arena use. Test: `a_texture_over_a_leased_block_shows_the_stores_in_the_next_submission`; control, no note.
- **A-P0-5. Two owners of one protection.** A section view has no kernel watch, so the title's writes are found by 64 KiB read-only guards: the SAME protection on the SAME view as the lease. CODE: `on_write` (W watch.rs:6528-6685), `came_back` (opens by itself), `kernel_writing`, `open_aliased_note`, level-3 openings outside the lock, a re-arm after a copy: none knows a lease; any of them makes a leased block writable with stores in the air and no fault afterwards. So do a commit over committed pages and a GPU-bits protect (R4 map P3; the title's VirtualProtect is not hooked, MEM-A10 GAP). P1-6 says it for L8 only. Fix: one table, one lock, one opener. Test: a table test over every opener, `every_opener_ends_the_lease_first`; control, one left out loses a byte.
- **A-P0-6. Lease entry is not described.** Take then protect: a title store between is overwritten by a whole dword (R4 T4). A transfer issued before (R4 K1, MEASURED, no fault, no name) lands after. A store already past translation on another CPU: EXA gives no Microsoft promise for the protect call (the broadcast TLB form is described as not serialising; the process-wide write-buffer flush is the documented call). And the R4 cure "ask the watch with reset" does not exist on a section. Order: refuse if a transfer or kernel window covers the block; protect; flush; compare the block byte for byte with the CPU side and send what differs; only submissions taken after that may store. Test: `no_store_lands_after_the_entry_compare` (N threads; control, compare before protect) and the K1 test.

### A. P1
- **A-P1-1. Free, decommit, release.** CODE: `title_virtual_free` (xmem.rs:2575) hands the title's arguments to the host free. EXA (Microsoft): pages of a pagefile mapping cannot be freed or decommitted by it. So MEM-A9 is BROKEN for release too, always, not only while leased. Answer needed: release = end leases, drop, unmap, close; decommit = no-access and shown as reserved (WT-A3, MEM-A11); commit again = restored. A store in flight at a free is the title's fault for resources (GX-A10), SILENT for raw memory (GX-A31); here it lands in the new owner of the same section page. Serial per commit, checked in the pass. Tests: `contract_mem_09` on the section heap (release, part, recommit), `an_old_pass_never_writes_a_recommitted_page`.
- **A-P1-2. Queries.** KIT (query structure page): the type field tells mapped from private, so MEM-A11 (GUARANTEE) changes for the whole heap for its whole life; 2 MiB pieces also make many allocations where the title made one (worse than one view). The title's import is the stock query, which is not ours (HLE exports `XMemVirtualQuery` only; MEM-A33). Answer both families, or count 0 callers first. Test: the query equal before, during, after.
- **A-P1-3. The heap turns into "a view" for our own code.** `is_view`, `beside`, `beside_page`, `map_alias`'s slice lookup, `unified_alias`, the strict refusal "views" and land on demand's `Why::Private` all key on it; `private_whole` (O inplace.rs:717) refuses it. Put in xmem's tables it becomes a legal source of a page-mapping copy (R4 K9: refused today, which is the only reason the MEM-A12 row says KEPT) and land on demand starts to hold it. Own table. Test: `a_page_list_never_resolves_into_the_section_heap`.
- **A-P1-4. GX-A17.** Title queue waits are held on the CPU (W queue.rs:808-847) and I found no card-side wait on a title fence, so "sent" work does run. Left: (a) work given but unsent must be barred, never waited for (R4 S3); (b) a thread of ours, or a title thread inside a call of ours with a lock of ours, faults and waits for a fence whose sender needs that lock (R4 check 2 P0-3); (c) "else fail()" turns a slow flight into a kill (a 4.24 s protect stall is on record). Own writers bar first; the bound is device removal, not a clock. Test: `the_flag_word_of_a_held_list_lies_in_a_leased_block`.
- **A-P1-5. Own writers.** A label, query result or read-back by the title's address into a leased block fails inside safecopy and is DROPPED (R4 H6 / K11); through our view it passes unseen. Both need the bar first; a dropped label hangs the title (LD-A8).
- **A-P1-6. Kernel writes** into a read-only page fail (998) where the console just works (WT-A20); the import condition must include the title's DLLs, and the window must last from issue to completion.
- **A-P1-7. Narrow, read-modify-write and atomic programs** "stay on the CPU landing": if they touch a leased block, one dword lands by two routes in one flight (A-P0-3 inside a flight). Refuse the BLOCK, not the program. Straddling stores (LD-A13's alignment limit): the same.
- **A-P1-8. Neighbour bytes of a dword.** Under a true lease no title byte arrives, so whole dwords are safe against the title. The neighbours stored are the copy's, so right only while T = twin = CPU side (A-P0-1) and only one GPU writer (LD-A14). Same byte (LD-A15): the title waits and its value stands; legal, SILENT, not "kept".
- **A-P1-9. Handler** may lift only what the lease table holds AND the recorded title protection allows (title's own read-only or guard pages, WT-A3 / A26).
- **A-P1-10. Every opened part** needs a sentinel round trip (THEIRS, another driver: an open that says OK can be detached).

### A. P2
64 KiB taken for one dword; the fault leaves last-error, stack and thread-priority traces (R4 S8); the whole commit at once is no more than today's.

### B. S0
- **B-P0-1. The attribution is blind to a mixed page by construction.** A page both a landing and the title wrote since the last asking is "unknown". A page the card writes every frame is landed every frame, and the kernel watch names landings (private memory lands DIRECT, W land.rs:727). So a mixed block's pages come out "unknown", never "title", and the never-mixed share is too high: the bar passes when it should stop. Neither planted test has both writers. Fix: attribute by VALUE, as `same_as_reference` (W shadow.rs:5709) does: in eager mode the CPU side takes each landing, so T against the CPU side at the take is not this copy's landing; the landing note with the copy's id separates another copy's. A same-value title store is invisible to it and changes nothing in eager mode (T already holds the card's byte): say so. Must-fail test: landing AND title store in different dwords of one page in one interval = 1 mixed; the page form counts 0.
- **B-P0-2. The call sites miss the title's writes under flights.** `take_now` is value 2's path (nothing declared, nothing pending). In the eager run the copies are declared nearly whole and in the air; `update_around` leaves those ranges out and the title's bytes go through `merge_under_writes` / `merge_page_under_writes`. S0 names `take_now`, the landing note, the let-go. Hook both; causes add up over both, pending bytes left out printed. Test: a title store into a range under a flight counts 1; control, hook in `take_now` only: 0.
- **B-P0-3. `unified_back` decides first** (W shadow.rs:5012-5030): while it is not 0 the wc rule is not looked at and pieces stay on the card; the release launchers start it at 1. The count must refuse to run unless it is 0, and print it; else "pages the landing changed" is near 0 and the bars pass. (Run folder 06:06 has 0; the text does not require it.)
- **B-P1-1. "Only time" is not "nothing".** The count runs on the relay and the preparing thread. A null-event wait gives up after about 2 x 250 ms with an error (fence.rs; GX-A12 VIOLATED today), and frame events at throttle 0 tell early (GX-A21 / A31): a slower relay can change a return value or the age of bytes read. Bound: hand over bits the merge already has, no second read of T, no new lock in the merge; the run is void if "blocking fence wait timed out" appears; print relay ms count off / on.
- **B-P1-2. Locks.** "Second holder" needs the tables: only try-reads (`others_hold`, W shadow.rs:8712), busy counted, asked at the take or let-go, never on the relay under the copy's locks.
- **B-P1-3. Reusing the rule's code changes behaviour.** `wc_card_only` calls `keep_stores()` and writes `wcnb` and SPANS (which spoil); `wcnb_up` = 3 makes takes count as upstream's. Pure function, own state. Test: after a counted run `wcnb`, `wcnb_up`, SPANS, `changes_only` are as at value 0.
- **B-P1-4. No asking of its own.** An extra kernel asking with reset eats a note: the card misses a title store (CP-A25). Assert 0 extra askings at level 1, not only when off.
- **B-P1-5. Denominator.** Bar 1 divides by the taken bytes of an eager run, which hold our own landings' echoes; value 2 has none. Divide by taken minus own echo.
- **B-P1-6. On must be compared, not asserted:** the same replay with count 0 / 1 gives equal title memory, journal notes, sent runs, told order. The stated test covers off only.
- **B-P2.** 32 lists only, the fault was seen at 256 (as was the picture complaint); three scenes. S1 not examined further.

### Tried and could not break
A second CPU address by the title's own calls (no page numbers for it, MEM-A12 / A13, while A-P1-3 holds); the write-to-own-process call lifting read-only for a moment (EXA: only executable pages are lifted, read-only data pages are refused); polling and reads on leased pages (no fault; before the tell LD-A3 owes nothing; data-then-flag in one flight and a later flight's bytes early are the title's limit, GX-A6); large pages (an ordinary section has none); a card-side wait on a title fence (none found); unmap / protect of the title's view under a running dispatch (rows b-m re-read: hold as said, but parts of 2 and 64 MiB, one driver, no guards beside, no second CPU storing during the protect, byte results only); S0 off = byte-identical.

### Sources and not checked
Code graph (src-ondemand): `merge_under_writes`, `landed_beside`, `kernel_writing`, `stale_under_flights`, `refresh_from_writers`, `beside_page`, `came_back`, `map_alias` with callers; `on_write` is not a node, body read in W. Kit graph: gave the pages for allocation, query, write watch; the query structure's type field and the allocation page's cache-flag paragraph opened; the rest rests on docs/contracts. Notes graph: tester lines on sections (board 1734-1755). Exa: write-to-process, freeing mapped pages, protect against stores in flight.
Not checked: title DLL imports, the by-address arena, R2's text line by line, W4a's hook table, whether a commit call on a committed section view succeeds, any number, any other driver. No code was run.
