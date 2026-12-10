# COPYUP-PULL-1: the card pulls section memory itself (guarded dual view), judged for our build

> Credit: the results and the work this note reports are by **lxcky77** (GitHub handle). Remarks below that call them private or not to be published were withdrawn by the owner on 2026-12-10.

**The proof is lxcky77's (Chezzuss/VIctory friend/lxcky77-uploads-stage1 f5e1bdd79). Never publish or quote outside this PC. Credit lxcky77 in anything built on it.**
Opus, 2026-12-01 10:3x, paper only: no build, cargo, game, card test, post. Kit 10.0.26100.9661, own words, rule ids of docs\contracts. No second agent has refuted this.
Labels: KIT / MEASURED (our logs) / DERIVED (arithmetic on MEASURED) / CODE (build-wcnb 4d97b1b0d, `crates\victory-gpu\src`, read) / THEIRS (RTX 4090, 13900K, PCIe 4, synthetic) / EXA / GUESS.
T = title memory, B = our own whole-section view, H = a copy's CPU side, C = its card side, S = card staging, D = time from the take to the pull's end.

# VERDICT: COUNT ONLY
- **Their construction as proved (pull in the submission's own list, the fault waits for that fence): PARK.** It can deadlock where the console does not (GX-A17, P-1), its wait here is 8-32 ms, and the copies it is safe for receive **0.00-0.15 MB a frame** (MEASURED).
- **A changed form (own copy queue at prepare, H filled from the pulled bytes, section 4) is not dead by contract**, may need no wait, but its prize is small: **GUESS -0.2 to +1.0 ms on the submitting thread here**, and one P0 (P-2) can take its whole scope. Count first; the first counter (critical path) alone can end it.
- What their proof does give us: Windows and NVIDIA accept "heap on B, guard on the title's view", and a fault can wait for a fence. That is true and useful for zero-copy landing (R4-S, section holder) too. Our stage 0 had the first half (13 of 13, MAX-ZEROCOPY0).

## 1. Contract map
KIT question 1: the console has one memory; the GPU reads at execution and there is no copy-up (LD-A1, CP-A2, SILENT on the exact moment). So any pull later than the submit call is allowed, as long as the title's own ordering keeps its meaning. The kit graph (one query) gave only titles on page protection; the rules are from docs\contracts.

| Rule | V1: pull in the submission's list + fault waits | V3: own copy queue at prepare, H from S, no wait (section 4) | Test, with the case that must fail |
|---|---|---|---|
| CP-A25 bytes stored before submit are read | kept: every view armed before the pull, later store told by its fault | kept, same reason | K1: store before the asking through address 3 of 3 and 65 of 65; must fail: arm only the asked view |
| CP-A25 bytes stored after submit need not be read | kept, stricter than the kit (bytes as at the take) | **kept by the letter, weaker than V1**: a store in the first 0.5 ms may be read early, torn inside a block | K2: 8 writers into blocks being pulled: C == H always; must fail: H filled from T in a second read |
| CP-A25 (b) / **GX-A17**: a list wait may be met by a LATER CPU store | **broken as proved, P-1 (reach here not traced)**: the thread that would release the list can be stalled behind that list | kept: the pull waits for nothing on the drawing queue | K3: list waits on a word; the releasing thread first stores into a block pulled by the same list; V1 must hang (control), V3 must not |
| LD-A1 a card byte the title did not store stays | **unproven, P-2**: today unlike 4 KiB pages go up, like ones do not; a whole-block pull sends all 16 | same P-2 | K4: C newer than H in a like page of a pulled block: must be lost by the whole-block pull (control), kept by the rule chosen |
| LD-A1 a title byte is not undone by a landing | kept only if H = what C got | kept by H from S; see P-4 | K5: pull while a page-number fill runs, then a landing of the block: title bytes must stand; must fail: H := T at the open |
| LD-A13 dword unit, LD-A14 SILENT | not touched (title to card direction) | not touched | - |
| WT-A1 store never faults, never waits for the card | **wait for the card added: needs the user's sign-off** | fault as today, no new wait | count of waits over 50 us |
| MEM-A16 / WT-A9 all addresses | kept when all 2..64 views are armed; over 64 excluded (MANY_VIEWS); the state must be per section page, not per address | same | K1 |
| MEM-A14, WT-A14 remap / unmap / free | kept: the heap holds the physical page, the pull reads the page that was there; free of the section must wait for the fence | same | K6: remap and free with a pull outstanding; must fail: view B unmapped at once |
| MEM-A22 GPU page-mapping copy | CPU tables unchanged: T through B is keyed by section + offset, so a GPU-side remap is the list's business as today | same | - |
| WT-A20 kernel write fails in a read-only page | as today (writers told open first) but the told call must also deal with the pull | as today; no wait needed | K7: ReadFile into a pulled block, hook off = must fail visibly |
| WT-A22 DirectStorage by page number | **not seen**: bytes are in before we are told | not seen but harmless: C == H still (P-4) | K5 |
| WT-A26, MEM-A33 | SILENT; no new answer to a query beyond today's guards | SILENT, same | - |

## 2. Which bytes it can take
MEASURED, copy-up cause count aab59463c, runs 20261201-075341 (heavy) and -075750 (shop front), copy-all, 256 lists; bytes good, ms are shares (the count costs 9-11 ms).

| Class, per frame | Read / staged MB | Can the card pull it? |
|---|---|---|
| **guard (section views)** | 20.1-23.0 / 9.0-11.2 (3.7-4.6 changed), helper 3.9-6.3 ms, submit 0.1-0.3 ms | the only candidate, see below |
| windows | 17-20 / same, 0.24-0.4 ms | no: no card copy exists (`no_card`); the bytes live in PC memory that draws read. Binding T there = judged loss (PORT_CONSTANTS 38 -> 119 ms) |
| unchanged, dword, dirty4k | 8.3 / 2.1 | no: private write-watched memory (CODE `classify`: guard = false) |
| steps (title copies, fills) | 6.9-7.3 | no: our CPU writes the destination at prepare |
| merges under writers in the air | 142-212 thousand words = 0.57-0.85 | no: dword compare against H on the CPU |
| textures 19-25, descriptor mirror about 15 | - | no: detiled / parsed on the CPU (reading T stays fine, they lose nothing) |
| private heap (slot 1, landings) | - | no: an open heap makes protect / free fail there; no second view |
| pages at over 64 addresses, unshown pages | not split | no (not guarded together) |
| **copies the card never writes (U1's safe scope)** | **0.00-0.15 MB in 3-5 ranges, both spots** | yes, and there is nothing in it. This answers the question ZEROCOPY-UPLOAD's refute called the one that decides U1 |

**The candidate shrinks before any build.** The guard class goes through `take_landed_in`, which is entered only for copies that had landings, i.e. copies shaders write (CODE shadow.rs 6736; the 0.00-0.15 MB is the count's whole-route column, the only route a never-written copy has). A block is in scope only if no declared writer is in the air on it, no unmerged landing, nothing left on the card. Looks under declared writers: 220-235 a frame against 430-475 faults = **46-55 % already out** (DERIVED; COPYUP-SECTION-REFUTE-1's own bar for stopping on this number was 40 %). Upper limit in scope: **about 10 MB read / 5 MB staged of 53-58 MB**, before P-2 and before the left-on-card modes.
THEIRS agrees in kind: 0 MB a frame into whole read-only copies, the read-only bytes all in one mixed 174 MiB heap, and skipping landings there (RO_DIRECT) broke lighting because shaders do write pages tagged read-only.

**Do we hold the second view?** Yes (CODE inplace.rs 652): `beside()` maps one whole-section view per section at first need, unguarded, kept; landings already write through it. No heap stands on it. Our pool is SEC_RESERVE: parts over committed pages open (MEASURED stage 0), 0.18 ms per 64 KiB part once (MEASURED, 2,821 parts = 0.51 s), pages then locked. Addresses per page (census wave 2, MEASURED): 3: 274, 4: 3, 5-8: 2,005, 9-64: 416 of 2,698. `beside_page` gives up over 8 (not a limit for a pull, which needs one address).

## 3. A title store during a card read
**How long would V1 wait?** A flight is 4-15 submissions from its end, mostly 4-7 (MEASURED, R4S-3 F5), at 2.1 ms a submission = **D 8-15 ms, up to 32** at 256 lists; lists in the air peak 150 (most 212). Card-bound, cold pipelines or a hitch: the whole line, 40-250 ms and more (GUESS); a list not yet sent: no bound.
Arming to store (ZEROCOPY-HACKS-1 N4, MEASURED): population B (228-272 faults a frame) 20-22 % under 10 ms, median 28-34 ms; population A (205-226) 1.6-1.8 % under 10 ms.
- D = 10 ms: **54-58 stalled faults a frame**, about 5 ms each = up to 270-290 ms of title-thread waiting if independent; at least one 5 ms stall per writer thread and frame if chained. D = 30 ms: 114-136 a frame from B alone. (DERIVED)
- D = 0.5 ms (copy queue): about 3 a frame, at most 1.5 ms in all.
THEIRS saw 0.64 ms because one thread stored behind 256 MiB of copies.

**P-1 (P0 for V1): deadlock.** Thread X holds the job that stores the word a list waits for (GX-A17: legal on the console), and before that stores into a block pulled in that list or any later one. X's fault waits for the fence; the fence waits for the list; the list waits for X. Same with a queue wait on a fence X signals. Also: a title thread that holds a lock and stalls here stalls every thread behind that lock, so the next submission never comes. EXA: a live console emulator had exactly "stuck inside the GPU page-fault handler, waiting for the GPU thread", 11 of 12 sessions frozen. THEIRS cannot show it: no list in the test waits for the CPU. A time limit turns the hang into the leak it was meant to stop. Reach here NOT traced: if our build holds such a list back before sending it, the pull is unsent and P-3's cancel rule cures the case; V1 as proved has no cancel, and a wait already on the drawing queue stays a hang.
**P-3 (P0 for any wait):** a thread of ours that stores into T (steps, `put_changed`) may meet a pull recorded but not sent: waits for itself. Rule: only a SENT value may be waited for; unsent = the opener cancels the pull (compare-and-swap on the page's state) and the take falls back to the CPU copy. Also: no wait under the guards' lock (today `open()` runs under it for `writing`, `kernel_writing`, remap), and a bit that stops a new pull of a page with an opener waiting, or the opener can starve (the handler retries 3 times, CODE 6587).

**Copy-on-write instead of waiting, tried:**
| Form | Result |
|---|---|
| PAGE_WRITECOPY title view | the store lands in a private page: other addresses do not show it (MEM-A16 broken). DEAD |
| swap a fresh page under all 3-65 addresses | no atomic remap on Windows (R4S-3-REFUTE); another thread's store in the hole; page numbers DirectStorage holds still name the old page. DEAD |
| opener copies the block aside and redirects the pull | safe only if the pull is unsent (= cancel). Sent: the card may be mid-read; D3D12 gives no CPU-to-GPU order for a pointer patch. DEAD as a general rule |
| **let the store go, and make H from what was pulled (V3)** | section 4: the one that stands on paper |

**Today's state, so the comparison is fair (CODE):** the opener does not wait for our own copying today. `on_write` (watch.rs 6528-6673) opens at once while `take_landed_in` may still be reading the block; the fault's note makes the next submission take it again. So today's bytes are "as at some moment after the arming", not "as at submit", and V3 only moves that moment by about 0.5 ms.

## 4. The changed form (V3), if the count passes
1. The asking arms all views (as now). Scope test per 64 KiB block: one run of a section (`cover` = Run), 2..64 views, no declared writer in the air, no landing unmerged, nothing left on the card, not being opened, not under a kernel write.
2. The take of such a block stops reading T. It claims the block's state, queues a copy of the pulled bytes T (through B) -> S on **our own** copy queue (not the relay's high-priority fetch queue, host.rs 9375), sent at once, and notes the bytes as a send whose source is S.
3. The same copy list then copies **S -> H**. H holds exactly what C will get, whatever raced with the read: the pair that loses title bytes is "C and H differ", and they cannot.
4. The submission's prelude copies S -> C at its place, as it does from its upload memory today; the drawing queue waits for the copy fence on the card.
5. A store: today's fault, opens at once, told at every view, taken whole by the next submission. **No wait for the card, so no new WT-A1 question**; the price is that about 3 blocks a frame (N4 at 0.5 ms) may give the older submission bytes of a newer store, which CP-A25 allows and which our own stricter wording ("bytes as at submit", ours) does not.
6. Everybody who reads or writes H of a block with a pull outstanding waits for the copy fence first: `take_landed_in`, `merge_under_writes`, the relay's merge and `put_changed`, `refresh_check`, `card_held`, `card_differs`, resend, send. These are our threads, bound 0.5-1 ms.

**P-2 (P0, unanswered, can take the whole scope):** today a 4 KiB page alike in T and H is neither staged nor sent (`take_landed_in`), also when C holds something newer there (undeclared by-address stores, left bytes). A whole-block pull writes T over it: LD-A1 loss. Sequence: shader stores b by address (not declared); no landing yet; title stores one dword in another page of the block; the pull puts old T over b. Pulling only the unlike 4 KiB needs the CPU compare, which is the cost we wanted to remove. Two ways out, both to be counted: (a) the oracle finds C == H in all like pages of in-scope blocks; (b) S -> C as a compute pass that stores only where S differs from the H before it (T, H, S all on hand), which needs H as a card-side twin or a bus read of H.
**P-4 DirectStorage and kernel writes.** By address: `kernel_writing` opens and leaves the range alone: told before, fine. By page number (dstorage.rs 2401-2426): `into_pages` fills through our own window and tells AFTER: no fault, no wait can see it. V1 (H := T at the open) then has C old, H new: the next landing takes C's old bytes for shader stores and puts them over the new data = **LD-A1 loss, silent**. V3: C == H, the late tell makes the next submission pull again: harmless. Overlapped ReadFile keeps its old hole (WT-A20 row, window closes early), not worse. Still do the cheap thing first: call the told path before the fill as well.
**P-5 (P1):** H is written by the copy queue while a compare of an earlier flight reads H on the drawing queue. Same block: excluded by the scope. Same buffer, other bytes: the D3D12 page read says a resource is not written on one queue and used on another at once; buffers count as simultaneous-access (EXA, not re-proved). Card test T4.
**P-6 (P1):** a plan taken and dropped (plans made again 1.5-1.6 a frame, MEASURED): the claim and the "taken" stamp must go back.
**P-7 (P1):** bytes over the bus: whole blocks down (about 10 MB instead of 5) and 10 MB up for S -> H = about 0.6-0.8 ms of copy queue at 25-30 GB/s; the card waits for it only if its line is empty (it is idle behind us 11-13 ms a frame, MEASURED, so it will).

## 5. What it is worth
**Their numbers, read plainly.** M1 (8 MiB, 350 ranges, about our staged guard class): staging 0.802 / 0.699 ms, unguarded pull 0.582 / 0.591 ms: **0.22 ms cold, 0.11 ms warm**, end to end on an idle queue with a fence wait. The "persistent watch, 0 extra protection calls" column (the 1.18-1.72 x) has no test of its own in ro_pull.rs: the only ways there are staging, unguarded, guarded whole-arena / coalesced / per-range; so it reads as the unguarded row, without faults (CODE reading of their file). With guards they measured 0.97-1.23 x (whole arena) and slower per range. One CPU thread copies those 8 MiB in 0.25 ms. So **the copy itself is worth 0.1-0.3 ms here**; what else there is to win is our bookkeeping around it.
BAR: 10.8 GB/s against 50-78 GB/s memcpy + DMA: closes "upload through card memory" for us as well.

**Ours (N8, prepsplit: takes 7.6 ms thread = about 3.4 ms of frame, guard class 2-2.8 of it; sends 1.39-1.46 ms for 22.5-25 MB, MEASURED).**

| ms a frame, V3, half the guard class in scope | 16 cores (this PC) | 6 cores | Label |
|---|---|---|---|
| submitting thread: takes it no longer joins | -1.0 to -1.4 | -1.0 to -1.6 | GUESS (factor 2.2 of N8, one scene) |
| submitting thread: sends (guard share 40 %, half) | -0.3 | -0.3 | DERIVED |
| submitting thread: 160 copy records + list close + execute + signal + queue wait, up to 18 times | +0.5 to +1.1 | +0.6 to +1.3 | GUESS (EXA: a fence costs about an execute) |
| submitting thread: scope test per block, state claims | +0.1 to +0.2 | same | GUESS |
| **submitting thread, net** | **-1.1 .. +0.0, likely -0.2 (frame gain -0.2 to +1.0)** | **gain -0.2 to +1.2** | **GUESS** |
| helpers | -2.0 to -3.0 thread ms | -2.0 to -3.0, and there it may reach the frame | GUESS |
| relay / others waiting for copy fences | +0.1 to +0.3 | same | GUESS |
| title threads | 0 (V1 / H at the open: +1.5 to +2.6 copy + the stalls of section 3) | same | DERIVED / GUESS |
The submit net row is the sum of the rows above; the wide end assumes perfect scope. Unchanged: asking (3.4 ms thread), arming (2.6 ms), openings (1.1-1.3), lock waits. 6-core numbers have no run behind them (the 6-core ceiling run is queued, not done). THEIRS prep -8.8 ms heavy is another thing (1b + SKIP_VIEW_ASK + ASK_FINE, one run, ray tracing, 3.3 GiB asked against our 1.8).

**Judged history (wins).** 1b `WATCH_SKIP_CARD` here: share 40-42 % passed (bar 40), title pages changed in card-owned blocks 98-120 + 38-50 same a frame against a bar of 50: **gate FAILED at both spots** (board 07:15, 07:38); best possible 0.8 ms submit minus 110 faults. U1 (pull for never-written copies): never built; its scope is now MEASURED near zero. POMXARK patch 3 (live read): not for us (08:20). HACKS-1 idea 2 (FROZEN T) = this route with a wait and H at the open; this file replaces its H rule (P-4) and adds P-1, P-2. Sampled blocks: DEAD by C0. Not found on the board: ro_pull, "dual view" as a run of ours.

## 6. The cheapest count that can kill it
**Step 0, no build (after 11:05):** C0 books with a 40-line script: share of openings within 0.25 / 0.5 / 1 / 2 / 5 / 10 / 15 / 32 ms of the taking, folded per block, per writing thread (longest chain). Kills V1's wait for good; can only weaken V3.
**Step 1, one timer, about 150 lines on build-copyup (`VICTORY_PULL_COUNT=1`, launch only, off = one cached load):** per refresh spread the submitting thread joins: which job ended last, and how many us of it were guard-class `take_landed_in`. **Stop the whole idea if the sum is under 0.8 ms a frame at either spot** (B4 of COPYUP-SECTION-1, never counted).
**Step 2, same switch, only if step 1 passes** (about 350 lines, counts nothing the title can see, changes nothing sent):
| Counter | Hook |
|---|---|
| scope table per guard take: in scope / declared writer in the air / landing unmerged or under 64 frames / left or CARD_ONLY / over 64 views / not one run / being opened / kernel; MB each | `take_all`, `take_landed_in`, the flights' declared ranges by copy (`Line::by_copy`) |
| opener's age, and would-have-waited ms against the flight's real fence (V1) and against take + 0.5 / 1 ms (V3) | `on_write` after `open`, retired flights; fixed ring, no lock |
| P-2 oracle: 1 in 256 in-scope blocks read back from C at a quiet point: bytes unlike H in like 4 KiB pages | `upcheck` / `card_held` path (diagnostics) |
| readers of H within 1 ms of the take, by site | the seven sites of section 4 step 6 |
| writers the fault does not see while a pull would be out: `pages_written`, `kernel_writing`, `piece_at` beside | those calls |
| flights with a list wait not yet met when they hold an in-scope block (P-1's reach) | wait folding |
**Controls that must fire:** (1) a planted block under a declared writer must land in that row, and with the row's test removed must show as in scope; (2) a raw card copy clobbers one byte of a like page: oracle > 0; (3) a planted store 0.2 ms after a take: V3 column 1, after 5 ms: 0; (4) a page-number write with the note removed: "unseen writer" 1; (5) a 1 ms spin inside a guard take moves the critical-path timer by 1 ms only when that job ends last; (6) a list wait released by a planted CPU thread shows 1.
**Stop bars (fixed now; both spots, copy-all and the mode users play):** critical path under 0.8 ms; in scope under 40 % of guard-class staged bytes; oracle over 0 bytes (then only way (b) of P-2 is left, and that is a new design); V3 column over 10 blocks a frame; H readers over 30 a frame. The run's frame ms is never a baseline.

## 7. Smallest card test on this RTX 5080 (only after step 1 passes; build-zerocopy-gate, no game up)
SEC_RESERVE section, title view + two more views, B; heap parts over B; 160 blocks of 64 KiB; own copy queue; 20 ms of drawing load on the direct queue.
- T1 cost: 18 batches a frame of 9 blocks T -> S -> H: CPU us per batch (record, execute, signal, queue wait), p50 / p99 to the fence, alone and beside a relay-like 8 MB fetch. Stop: CPU over 1.0 ms a frame or p99 over 1 ms.
- T2 equality under fire: 8 threads store through three views without waiting; after the fences C == H for every byte, 10^5 batches. **Must fail:** H filled from T instead of S; heap pulled straight T -> C and T -> H.
- T3 nothing lost: every store is in C after the next pull. **Must fail:** one view left unarmed; pull sent before the last protect call returned.
- T4 (P-5): compute compare on the drawing queue reads other blocks of H meanwhile, byte-exact, debug layer clean.
- T5 (P-1): the GX-A17 sequence: V1 must hang (5 s limit = expected failure), V3 must finish.
- T6: page-number style write through B during the pull, then a landing: V3 keeps the new bytes; V1's rule must lose them.
Not repeated from THEIRS, and not covered by it: SEC_RESERVE, more than one title view, per-block state, two pulls outstanding on one block, a store between stamp and arming (their racer starts after the submit), a deep queue, kernel writers.

## 8. What the user would have to sign
- **V1 / any wait (WT-A1), text:** "A store of the title to memory it may write can fault, as today, and can then wait until the graphics card has finished reading that 64 KiB: typically 0.5 ms with a separate copy queue, 8-32 ms with the card's own order, unbounded if the card stands. While it waits, every title thread that needs a lock held by that thread waits too. If the card is waiting for that thread, the game hangs. The console never does any of this." My advice: do not sign the second half; nothing above needs it.
- **V3, text:** "A submission may read bytes the title stored up to about 0.5 ms after we prepared it, possibly half of a block old and half new. The console allows this (CP-A25: a store after the submit call is not ordered). Our own rule 'bytes as at submit' is given up for these blocks; today's code already reads a little after the arming without holding the store back." The kit is SILENT on the read moment (CP-A2): visible change in principle, so the user's call.

## 9. Sources, and what was not checked
- **lxcky77:** census sections 1-9 read whole; ro_pull.rs: guard state, handler, dual view, race test, bench ways read; BAR pool and U3 shader not read; pull_gate.rs not read.
- **Code graph** (src-ondemand): send::take (callers card_take, card_record), guard_run, beside (callers piece_at, beside_page), take_landed_in; lines then checked in build-wcnb. **Kit graph:** one query, titles only. **Exa** (generic words, two searches): the fault-handler deadlock report; D3D12 queue / buffer state pages; a vendor note that a fence costs about an execute. Untrusted.
- **Logs:** the two copy-up count runs (tail lines), board and the notes named. Books not re-read (measured runs on the PC).
- **Not checked:** every reader of H; whether the 174 MB copy's declared ranges leave any block free for long; how much of the 4.4-6.3 helper ms is on the critical path; flights per list wait met by a CPU store in this title; H's buffer as a copy-queue destination; contiguity of the 174 MB heap in the section (parts per block assumed); left-on-card modes; cards with a small bus; 6 cores; anything in game.
