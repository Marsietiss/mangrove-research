# WCNB-R4S-3: zero-copy store route R4-S, third text (answers refutes 2 and 3)

Opus, 2026-12-01, documents, code reading and existing logs only (no build, cargo, game, post). Kit 10.0.26100.9661, own words, rule ids of `docs/contracts/`. **NOT REFUTED YET.** Nothing here may be built but the count (section 8), and that only after a refute.
Labels: KIT / MEASURED (our run, log or card test) / DERIVED (arithmetic on MEASURED) / CODE (read) / EXA / THEIRS / DESIGN / GUESS. W: = `build-s0\crates\victory-gpu\src` (1f606af3c). Z: = `build-zerocopy-private-wire` (lease, store, slots models). LP: = `build-max-lowprivate` (7cef695f9). Logs: S0 = run 20261201-074327; 1b = 20261201-050535; CEIL = 20261201-071244 (256) and -072054 (32).
T = title memory, V = the title's address, A = our view of the same section page, H = a copy's CPU side, C = its card side, twin = the pass's reference on the card, G = a fresh section page, S = a 64 KiB snapshot of T.

## 0. What is new, in six lines

1. **The whole heap as one section is dropped.** Judged history: ZEROCOPY-PRIVATE section 5 and its refute (board 00:14, 12-01) judged whole-heap re-backing a loss on cost, "revived only by V4's per-2 MiB count" (KIT-MINE-2 V4, V3). That count was never run (I found no line). WCNB-R4S-2 and both refutes missed it. This text uses V4's carved form: only pieces that hold leased blocks become section pages.
2. **A title store never waits for the card.** The block leaves the lease by a page swap (section 4). WT-A1's GPU wait, the leaver thread, the waits on the preparing thread and the held-list question go with it.
3. **Every P0 of refutes 2 and 3 has a text answer and a test; so has every P1**, but five P1 answers end in a number only the count can give (section 3, "COUNT").
4. **S0 as built cannot carry any bar** (section 1): its lease ages time our own landings, its both-writers test does not test the real path, and up to 43 % of the taken bytes are unattributed.
5. **There is no speed case** (CEIL: -0.35 ms [-1.10, +0.40] at 256, -0.19 [-1.47, +1.21] at 32). Bars are now a cost limit against a counted correctness gain; the gain is not known either (section 7).
6. WT-A1 still changes for this heap (a store may FAULT where today it does not). **Sign-off SO-1; not assumed.**

## 1. Corrections to what stands on the board (found while writing; each was read in code or log)

| # | Finding | Label |
|---|---|---|
| F1 | **S0's "kernel/DS" lease ends are our own landings.** Private memory lands DIRECT: W:land.rs:751 `watch::landing` -> W:watch.rs:3355 `writing` -> 5563 `wccount::kernel`. Each landing stamps "kernel" and ends its own lease, and the next line of the landing starts a new one. So 242,572 of 246,006 upper ends (1 MiB floor) are landing-to-landing intervals. "Lease ages mostly tens to hundreds of submissions" (board 07:49) is **void** | CODE + log |
| F2 | **R1 B-P0-1 is not answered by the built count.** A page with a landing AND a title store in one interval has the kernel stamp of F1, so `cause_of` says Kernel, no title event, not mixed. The must-fail test (`wccount/tests.rs:103`) calls `landed` without the stamp the real path makes, so it passes. Mixed 383 pages / 33 blocks is a LOWER bound. Size of the hole: the bytes filed under kernel/DS are 0.004 MB a frame (0.03-0.05 at 256 KiB), if no stamp was lost | CODE + log |
| F3 | **Up to 43 % of the taken bytes are unattributed**: 9.3 MB a frame taken during a missed try-lock (92,600 misses a second, 22.9 fps) beside 12.5 MB counted. (The miss is counted before the copy is judged, so it holds copies the rule would not keep: upper bound.) So "5.6 MB a frame sent" (median of the last 100 lines: 5.25) is a lower bound, at most about 1.75 times it. The stamps use the same try-lock, so "title same-value 3.5-3.7" may hold lost landing stamps: **not established as title stores** | log, DERIVED |
| F4 | 170 to 204 re-arm events a frame (board: 172-205) counts only would-be-kept copies, only attributed bytes, and a piece call as an asking. For guards on slot 1 as a whole it is a lower bound | CODE |
| F5 | The stall proxy ("submissions in flight at a title-change take") is mostly 4-15 host submissions (2.21 M of 4.17 M in 4-7, 1.11 M in 8-15, 2,771 above) with 167 lists in the air at the peak and 17 host submissions a frame: **one frame or less**, against REV-2's GUESS of 20-50 ms. Same counter limits as F3; it says how deep the queue is, not whether a plan in it stores that block | log |
| F6 | Read rightly, F1's rows say something useful: 98 % of card-changed bytes lie in blocks whose landings are 16 or more submissions apart (weights 109 / 2,173 / 3,757 / 2,421 / 519 MB in the buckets 8-15 .. 128-255). Lost stamps lengthen the intervals: upper bound | DERIVED |
| F7 | `MEM_REPLACE_PLACEHOLDER` with `MEM_WRITE_WATCH` **is accepted** and reports writes exactly; freeing back to a placeholder needs the exact size (MAX-LOWPRIVATE-1 sections 3-4, test of 200-300 rounds, 0 missed). COPYUP-SECTION-1's row a1 ("refused, 87", EXA / THEIRS) concerns a VIEW and does not contradict it | MEASURED |
| F8 | Converting a write-watched private run to section views under a live title exists in the tree (LP:lowprivate.rs `back`: protect read-only, copy out, free to placeholder, map; a faulting title thread waits for the change, `watch::came_back`). Its thread test stores into a neighbour page, not the converted one | CODE |
| F9 | Today's eager merge (W:safecopy.rs:181) loses a title byte only in a dword the card changed in part, between its 32-byte load and its masked store. It is a CPU-only race; a compare-exchange or byte stores on those dwords would cure it **without any zero copy** | CODE, DESIGN |

F1-F4 reach a public post ([#4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515), 08:05, S0 figures). Correction owed (CONDUCTOR "After a verdict"); not posted by me.

## 2. Contract map (question 1: the kit)

KIT, question 1: the console has one copy; a card store changes the title's bytes in place and nothing else (LD-A1); what is told is there (LD-A2); every store made before a submit reaches it, whatever its value (CP-A25); a decommit, query, protect and kernel write work as on Windows (MEM-A5 / A9 / A10 / A11, WT-A20). It is SILENT on the type a query reports (MEM-A33), on the same byte written by both sides in flight (LD-A15), on completion order (GX-A6), on an access during a mapping change (WT-A14), on handler order (WT-A26).

| Rule | What the design does | Standing | Test (its control must fail) |
|---|---|---|---|
| **LD-A1** | in a lease one agent writes the block, C's pass; after a swap the older sent plans are landed from T against S into G | kept on paper | T1 `lease_stress_8_writers` (entry compare left out: > 0 lost); T2 `swap_lands_exactly_the_sent_plans` (merge against H instead of S: a title byte is put back, section 4 N1) |
| **LD-A2** | leased: bytes are in T at the fence, before the tell. Swapped: the relay lands plan k <= A into G before k's tell | kept for tells the relay orders; early tells as today | T3 `two_readers_after_the_fence_across_a_swap` (tell before the landing from T: an old byte) |
| LD-A3 | nothing owed before the tell; G may be older than T until then | kept | `contract_ld_03` |
| LD-A5, A20 / GX-A21, A31 | as eager, never later than eager | SILENT, unchanged | `contract_ld_20`, counted (C3) |
| LD-A7 / GX-A12 | null-event give-up: broken today, not fixed here | broken today | `contract_ld_07` |
| **LD-A8** / A21 | our own tells into a leased block: leave first (no GPU wait, so the relay and the sender may), then write and note | kept | T4 `a_label_first_seen_on_the_relay_arrives_and_the_process_lives` (REV-2's `fail()`: the process ends; snapshot after the write: the card never gets the label) |
| LD-A11 / MEM-A26 | one copy, loads untouched | kept | `contract_ld_11` |
| LD-A13 / A14 | not leaned on while the lease is exclusive | - / SILENT | T5 `a_narrow_writer_under_a_lease_keeps_its_neighbours` (no lease: loses) |
| LD-A15 | same byte, both, in flight: either value; our stricter rule (dirty ranges skipped) as eager | SILENT | `contract_ld_15` |
| LD-A16 / **CP-A25** | a same-value store faults (guard or lease) and is noted; S, not H, is the reference of late landings; H takes S before any compare | kept on paper; same-value stores are owed the fault's note | T6 `a_same_value_store_reaches_the_card_from_a_left_block` (note left out: lost) |
| LD-A17 / GX-A6 | our order: plan numbers; no landing of any copy pending at entry | SILENT, stricter | T7 `an_older_piece_never_ends_on_an_in_place_store` (entry without `cpu_until`) |
| LD-A23 | placed texture: refused at entry, made later = leave first | kept | T8 |
| LD-A27 | kernel reads see T; only a mapping change is in their way (N3) | SILENT + WT-A20 | T9 |
| MEM-A1, A6 | pages committed before the private ones go; a refused commit = no conversion | kept | `contract_mem_01` |
| MEM-A5 / A9 | private pieces: Windows does it. Section pieces: emulated (release unmaps at the call; decommit = no-access + recorded) | kept by emulation, unproven | `contract_mem_09`; T10 `an_old_pass_never_writes_a_recommitted_page` (no serial) |
| MEM-A8 / A17 / A25 / A27 | one class per page; only plain write-combined blocks in scope | kept | `contract_mem_25` |
| MEM-A10 | recorded protection; the title's own read-only is never ours | kept; no importer found | T11 |
| **MEM-A11 / A33** | `XMemVirtualQuery` answered by us; the stock query would now see pieces, views, guards | A11 kept by our answer; **A33 SILENT: SO-2 unless the count of calls into the heap is 0** | T12 `the_query_is_equal_before_during_after` (host answer) |
| MEM-A12 / A13 / A16 / A22 / A24 | own registry; a page-mapping copy naming it is refused and counted | kept / SILENT | T13 |
| MEM-A14 / WT-A14 | conversion and swap keep the bytes; a user-mode access during the change waits and is made again | SILENT; our duty "no lost store, no stale told byte" | T14, T2 |
| MEM-A29 / A30 | never leased | kept | `contract_ld_12` |
| CP-A1 / GX-A17 | **no wait on any card work at a title access**, sent or held | kept | T15 `the_flag_word_of_a_held_list_lies_in_a_leased_block` (a GPU wait in the handler: hang) |
| CP-A2 / A7, GX-A4 / A10 | as eager | kept | `contract_gx_10` |
| CP-A14 / A20 | our CPU-run copies: leave first | kept | T16 |
| GX-A1, A16 | no card-side wait is added | kept | a counter stays 0 |
| **WT-A1** | no GPU wait. A first store to a guarded or leased block of a converted piece FAULTS; a leave costs CPU time only | **no-GPU-wait half kept; "no fault" half broken for this heap (today it is kept there): SO-1** | T17 `a_store_returns_with_the_card_stopped` (a fence that never completes; REV-2's wait: hang) |
| WT-A3 | a true fault reaches the title | kept | T18 |
| WT-A4 / A5 | as MEM-A11 | as MEM-A11 | T12 |
| **WT-A20 / A21** | no conversion before the kernel writers that exist are hooked; rows until completion | kept for hooked calls; unhooked = UNPROVEN, counted | T9, T19 |
| WT-A22 | cannot name this heap | kept | none |
| WT-A25 / A26 | as today | SILENT | `contract_wt_26` |

**Sign-offs, marked, none assumed.** SO-1: WT-A1 "no fault" on this heap (our letter; KIT silent on the reading). SO-2: MEM-A33 answers. SO-3: how much slower correctness may be (the 1.0 ms budget of section 8). REV-2's GPU wait is withdrawn, so its sign-off is no longer asked.

## 3. Every P0 and P1 of refutes 2 and 3

"COUNT" = the rule and the test are in the text, the number it needs is one of section 8's counters.

| Id | Answer | Test that must fail first | State |
|---|---|---|---|
| **R2 P0-1** one cached decision, two floors | floors dropped (section 8 counts every block of slot 1); own state only | `a_512_kib_copy_is_two_answers` (S0's test stays) | ANSWERED |
| **R2 P0-2** "side-effect free" | fixed arrays of atomics: no lock at all, not even a try-lock; bytes unchanged claimed, time not | `the_count_takes_no_lock` (lock counter 0 at level 1; one planted try-lock fails it); coverage >= 99 % or VOID (S0's run must come out VOID) | ANSWERED |
| **X-P0-1** E1 inflated by our own check | rerun without it (CEIL): -0.35 [-1.10, +0.40]; speed case gone | the cross-check figure must print 0.00 in both arms, else VOID (run 064010 trips it) | ANSWERED, MEASURED |
| **X-P0-2** bars that cannot decide | one rule, two ends, three outcomes, section 8 | fed S0's whole-heap events it must say STOP, fed a clean set GO, fed 83-1,326 PARTIAL naming E (8.4) | ANSWERED |
| R2 P1-1 dead counter | title change computed from T against H at the take, both paths | planted changed dword >= 1 (hook on one path only: 0) | ANSWERED |
| R2 P1-2 blind "never mixed" | F2; pages named outside a landing's interval are the title's whatever the value; the rest in two bounds; "always inside a landing interval" pages printed, void above 10 % of card bytes | `an_own_direct_landing_is_not_a_kernel_write` (**fails on 1f606af3c today**); `landing_and_title_store_through_the_real_path` drives `piece_at`, not `landed` | ANSWERED / COUNT |
| R2 P1-3 cost mix-ups | no figure of section 4 of the contract file is used; -5.17 ms not used | none (text) | ANSWERED |
| R2 P1-4 protect price, N | no per-frame protect: a lease holds an armed guard; leaves are once a block a run | leaves a frame after the first minute (C2) | COUNT |
| R2 P1-5 stop bars | replaced, section 8 | 8.4 | ANSWERED |
| R2 P1-6 32 lists | 256 lists, world and drive, and the settings users run (LAZY_LAND=1: the lazy blocks are not slot 1, CODE via ZEROCOPY-IDEAS 3.1) | void if lists not 256 | ANSWERED |
| X-P1-1 W 83 to 1,326, wrong unit, whole heap | guards exist only in converted pieces; unit = (block, asking) events; counted for every block of slot 1, every copy | store, ask, store, ask in one block = 2 (distinct-block form: 1) | COUNT |
| X-P1-2 64 KiB for 4 KiB | same confinement; growth counted as pages against blocks per asking in the convertible set | one dword stored: 1 page, 16 pages taken (page form: 1) | COUNT |
| X-P1-3 3.4 ms credit | credit 0. Unconverted pieces keep the write watch; piecing makes the asking DEARER, counted as "asks that cross a piece edge" | a 5 MiB asking over 2 MiB pieces = 3 or 4 asks, not 1 | COUNT |
| X-P1-4 E1 and the preparing thread | no balance uses E1 | none | ANSWERED |
| "left out" list (notes, pass, commit mutex, settles, leaves, twins) | section 6, each line with its source | - | ANSWERED / COUNT |
| **B-P1-0** plan taken, then dropped | state PROV until m is COMMITTED; m closed uncommitted: OPEN, generation + 1, H marked unknown for the block (next take sends it whole) | T20 `a_dropped_entry_plan_leaves_the_title_bytes` (no undo: n dwords lost) | ANSWERED |
| B-P1-1 eligibility lost two conditions | section 4.2 list, with "undeclared change" and the writer marks back; the entry compare of C against H, through the twin refill, is NOT trusted to find them | T21 `an_undeclared_write_in_the_air_keeps_the_block_out` (mark left out) | ANSWERED |
| B-P1-2 protects under the mutex | the ledger is a leaf: state words only, no Windows call and no other lock inside; ARMING / LEAVING are states | T22 `a_commit_passes_a_sleeping_protect` (2 s sleep in the call; call under the mutex: the commit stalls) | ANSWERED |
| B-P1-3 preparing thread waits for the leave | no waiting state exists; a take in LEAVING acts as leased for the sends and BAR for the store (V still read-only: no title byte can exist) | T23 `a_take_in_leaving_returns_at_once` (fence held back) | ANSWERED |
| B-P1-4 hot blocks enter only by a settle | settles by time, not by part: at most one per 10 s, only if eligible waiting blocks carry >= 1 MB a frame; a settle lets every waiting block of every piece in. The wait is the preparing thread's (as today's `relay_wait`). F5: one frame or less | T24 `one_settle_lets_all_waiting_blocks_enter` (per-part form: 1 of 2) | COUNT (settles a minute) |
| B-P1-5 kernel writers, whole heap | confined to converted pieces; and no piece converts until recv / recvfrom / WinHttpReadData and the CRT streams are hooked by range, with overlapped receives in the row table until completion; a process without the hooks = route off, one line | T9 `a_receive_into_a_guard_block_succeeds` (no hook: error); T19 pending receive across entry and conversion (no row: bytes lost) | ANSWERED as a rule; that no OTHER kernel writer exists is UNPROVEN (count in C4) |
| B-P1-6 `fail()` for legal acts | gone: T4's order. `fail()` is left only for device loss, a landing that meets LEASED (T7's bug check) and a failed follow of m | T4 | ANSWERED |
| B-P1-7 1.34 GB locked | parts only over converted pieces, cap 256 MB (DESIGN) and refuse below 3 GB available, printed | T25 `the_cap_refuses_and_prints` | ANSWERED / COUNT (pieces needed) |
| B P2: exit, suspend, release, generation, WBI | 4.6 | T26-T28 | ANSWERED |
| B state rows missing | 4.5 | per row | ANSWERED |
| B card test S2, S3, S4, S7, S8, S9 | section 9 | per step | ANSWERED |

R1 (refute 1) is re-checked against the new leave, because the hand-back changed: A-P0-1 (S and N1, T2, and `a_title_byte_sends_only_itself`), A-P0-2 (pending kept to consumption), A-P0-3 (T7), A-P0-4 (notes at V after the landing from T; `a_texture_shows_the_stores_next_submission`), A-P0-5 (ledger; `every_opener_ends_the_lease_first`), A-P0-6 (4.2 order; `no_store_lands_after_the_entry_compare`). No R1 P0 is reopened by my reading.

**Can not be answered on paper (and why):** (a) the five COUNT rows: a number, no log holds it (1b's own table stops at 64 MiB parts). (b) "No other kernel writer": absence, only bounded by the import parse plus C4. (c) LD-A7 / GX-A21 early tells: today's break, outside this route. (d) SO-1..3: the user's. (e) the in-game price of one guard event on one-address memory: no such memory exists in any build yet, so 8 to 22 us stays a band (section 6).

## 4. The protocol

### 4.1 Objects (DESIGN unless marked)
- **Pieces.** At `XMemVirtualAlloc` of slot 1 (hooked today, one site) a placeholder is made, split into 2 MiB pieces, each replaced by write-watched committed private memory (F7, KIT V4: the shape is the kit's own). The title sees one range. Nothing converts at that moment: until then today's behaviour, but askings and the release by piece.
- **Conversion**, once, one way, per piece: private -> 32 views of 64 KiB of a section, at the same address.
- **Parts**: the piece opened on A (MAX-ZEROCOPY0: A-side opens, V free to protect, unmap, remap with the heap open, 200 rounds under a dispatch, 13 of 13: MEASURED, probe sections, one driver).
- **Ledger**: leaf mutex, per block {state, generation, A = last committed plan that may store it, S, recorded protection}. Only transitions inside.
- **Plan word** STORE / BAR, written at commit under the ledger (REV-2 B.1, kept). A barred pass moves neither T nor the twin.
- **Rows**: hooked kernel and DirectStorage ranges, issue to completion.
- **Spill section** for G pages, committed page by page through A.

### 4.2 Conversion and entry
Conversion (worker thread; a mapping change of the existing kind, range pins, GUARDS never taken inside the hole):
1. Piece quiet by the count's rule (section 8), no row over it, no texture / arena / other opening of it, hooks present, cap not reached.
2. Commit the section pages, map A, place pins on the range (readers finish first).
3. V read-only (allowed: no heap is open on private memory here). 4. `FlushProcessWriteBuffers` (EXA: interrupts the process's processors and makes their writes visible; no such promise found for a protect call). 5. Copy V -> A. 6. Rows again: a row that came since = undo (read-write, nothing lost). 7. Free to placeholder, map 32 views, GUARD for taken blocks, OPEN else. 8. Journal: all blocks written, at a number drawn after the mapping. 9. Pins off.
A store in 3-7 faults, waits (CPU time only), is made again on the view. A load in the hole of 7 does the same.

Entry at the take of plan m (REV-2 order kept): eligible -> `cpu_until <= consumed` -> no row -> ENTER (generation g) -> V read-only if not already -> flush once a batch -> compare T and H through A under `merging`, differences into H and m's sends -> twin refilled in m's follow -> **PROV**. At m's commit: PROV and generation still g -> LEASED, m's word STORE. Else BAR.
Eligible: whole block in the copy; one holder, live or released; **no undeclared change; a known writer class, none narrower excluded by B.4 but unknown ones out; no CPUW mark**; no texture / arena; class plain write-combined; recorded protection plain read-write; part open and sentinel seen; not left before in this run; follow list in hand.

### 4.3 Hold
As REV-2 B.3, with: `pending` kept to consumption; A is the only address our own code uses for a converted piece (**rule R-A**: never V, so our readers never stand in a hole holding a lock); the pass: C against twin, changed dwords to T, twin in the same group; no atomics on title memory (dense masked compare-exchange hung the card twice: MEASURED, never again).

### 4.4 Leave (title store, our write, kernel or DirectStorage begin, second writer, texture, memory call, C going, switch off, exit)
Runs on the thread that met it, its priority raised (`title_raise`), no lock of ours held on entry, **no wait for card, fence, relay or any other title thread's progress**.
1. Ledger: LEASED -> LEAVING, generation + 1, read A. Later commits: BAR and `Want::Cpu`.
2. S := T, 64 KiB through A, into a pooled buffer.
3. **Lift** if the card's completed value >= A: no store can come. Journal note, V to the recorded protection, -> OPEN; twin stale. Consumption of plans <= A does nothing but their notes.
4. **Swap** else: G := S (through G's A address); mapping change: V's 64 KiB view -> G, at the recorded protection; registry V -> A_G; journal note; -> OPEN, flag SWAPPED(A). The heap keeps the old T page; sent stores go there, seen by nobody else.
5. **H adopts S** before any other use of the block: whoever next holds `merging` (take, relay, hash) does it first. Not done by the leaving thread, so it needs no lock of a copy.
6. Consumption of plan k <= A of a SWAPPED block (relay, in plan order, after k's fence, before k's tell): bytes where T (through A) differs from S go, as BYTE stores, into G and into H, except in `card.dirty` ranges and newer sends (as today's merge), and S takes them. Then notes as an eager landing. After A: S freed, T page idle until its part retires.
7. Plans after A: BAR, eager, against H: exactly their own changes. The first one fetches the whole block (its hash baseline is from before the lease).
A block that left does not enter again in the run.

Why nothing waits: the title's bytes and the still running stores are in different pages. Why it is legal: before k's tell the title is owed nothing of k (LD-A3), and k's tell comes after step 6 (LD-A2). What the two sides both wrote in flight is LD-A15 (SILENT; as eager).

**The four traps in this, with their answers:**
- **N1, the reference.** Landing against H instead of S puts an old byte over a title byte that a take has already moved into H. So S, frozen but for step 6. T2's control is exactly that.
- **N2, our readers in a hole.** R-A plus adoption (step 5). T29 `a_take_holding_merging_meets_a_swap` (reader through V: deadlock within 5 s).
- **N3, the kernel in a hole.** A mapping change has a moment with no page: a kernel access there fails, in user mode it only waits. Hooked calls: the row is asked before the change and the change before the call; they exclude each other. Unhooked: a one-off window per block (swap) and per piece (conversion), length unmeasured (GUESS 20-100 us), instead of REV-2's permanent read-only. T9; counted C4.
- **N4, a transfer issued before the conversion** (K1: its pages are the old private ones; EXA: a lock can land on the old page). Bytes would be lost without an error. Rows until completion, else no conversion: T19, control = row left out, must lose bytes.
- **N5, change notices.** `title_memory_unmapping` / `remapped` forget copies and placed resources (CODE W:watch.rs 6188-6220). A conversion or swap is a SAME-BYTES change: needs its own notice that drops only views and protections. T30 `a_swap_drops_no_copy` (today's notice: copy made again).

### 4.5 Per state: who may write T, who else can write in between, what each event does

| State | Who writes title bytes of the block | Who else can, and why it cannot hurt | Title store | Commit of a plan | Consumption | Take |
|---|---|---|---|---|---|---|
| PRIV (not converted) | title, kernel, relay (eager) | today's set | free | eager | merge | as today |
| CONV | nobody (V read-only; hole) | unhooked kernel / pending DMA: N3, N4 | waits for the change (CPU) | eager | pins: before or after | before or after |
| OPEN | title, kernel, relay through A | as a title's section view today | free | eager | merge through A | arm -> GUARD |
| ARMING | as OPEN until the protect returns | another opener: generation moves, arming abandoned | waits for the call or finds it open | eager | merge through A | treated as OPEN |
| GUARD | relay through A (noted) | kernel: row opens first | fault: note, -> OPEN | eager | merge through A | clean |
| ENTER | nobody: no pending landing, no row | unhooked kernel write in progress: N3 | cancel (gen + 1) -> OPEN | BAR | none pending (T7) | same thread |
| PROV | nobody | dropped m: undo | cancel -> OPEN; m BAR | m: LEASED + STORE if gen equal | - | BAR |
| LEASED | C's pass only | a GPU writer outside C (undeclared, other queue, texture): eligibility + marks + leave; kernel: row leaves first | -> LEAVING | STORE, A := plan | STORE: notes only. An older CPU landing = `fail()` (bug) | nothing but the store's own bookkeeping |
| LEAVING | C's sent plans into T; nobody at V (read-only) | second leaver: idempotent (state word), waits for the first | waits for the change (CPU) | BAR | waits for nothing: k's landing is done after the state, by 4.4.6 or 3 | as LEASED, BAR |
| SWAPPED(A) | at V (= G): title, kernel, relay by bytes (step 6); at T: sent plans | two landings of one byte: plan order | free, noted | BAR, eager | step 6 for k <= A, then eager | as OPEN; pending kept |

Other events: **plan dropped**: PROV undo; LEASED: its word was never STORE (uncommitted), nothing. **C let go**: leave first; sent plans hold C. **C made again larger / joined**: leave first. **Held list released**: take now, its word at its commit. **Follow failure**: no list = no PROV; recorded failure = `fail()` (as today's sync list). **Null-event give-up**: as today (LD-A7), counted in C3. **Device removed**: `fail()`. **Title thread ends or is suspended inside a change**: the pins stay, as in every mapping change today (GAP, not worse); counted.
Named tests not spelled out above (control in brackets): T8 `a_texture_made_over_a_leased_block_shows_the_stores` (no leave); T9 `a_receive_into_a_guard_block_succeeds` (no hook); T10 `an_old_pass_never_writes_a_recommitted_page` (no serial); T11 `a_protect_on_a_leased_block_leaves_first` (forwarded at once: store lost); T13 `a_page_list_never_resolves_into_the_section_heap` (entry put in xmem's tables); T14 `a_conversion_under_storing_and_loading_threads` (protect skipped: lost); T16 `a_cpu_run_copy_from_a_leased_block` (no leave: old source); T18 `a_free_under_a_faulting_store_passes_it_on` (handler retries for ever); T19 `a_pending_transfer_bars_entry_and_conversion` (no row: bytes lost); T26 `a_detach_store_does_not_hang_the_exit` (a helper thread: 5 s); T27 `suspend_owes_nothing` (a leave that waits for the card: hang); T28 `a_release_frees_the_address_at_once` (unmap delayed to consumption: re-reserve fails).
One invariant test with faults injected at every step: the card writes T's page only for a block in LEASED / LEAVING / SWAPPED; a CPU writes a page the title can see only in OPEN, GUARD, SWAPPED, PRIV.

### 4.6 P2 rows
Exit: leave runs on the thread that met it, so no thread of ours is needed (T26: a detach routine stores into a leased block and the process ends in time). Suspend: the kit keeps memory and stops title CPU and GPU (KIT, life-cycle and suspend pages); the title must call the queue's suspend first, our layer sees that call; no lease action is owed, none is taken (T27). Release: V and all pieces unmapped at the call, A and the section retired after the newest plan; addresses usable at return (T28). ENTER carries its generation. Stores of unknown target (write-immediate class): their block is CPUW from the first sight, else T4.

## 5. What is dropped
Whole-heap section; whole-heap guards; the GPU wait in a title store and its leaver thread; "the title waits, then hand-back"; `fail()` on our own late writes; entry settle once per opened part, 40 a run; the -2.0 ms bars, kind / harsh, E1 as an input; S0's lease ages, end causes, same-value split, never-mixed share as evidence; the 3 us floor (untouched pages, refute 3); "mixed pages cured" (a mixed block still goes eager after its first store); byte stores by the CARD (17-21 ms: dead by cost); sentinel only at open: kept.

## 6. Cost, no credit taken

| Item | Figure | Label |
|---|---|---|
| Unit of a guard event, thread time | band 8-22 us. 15.8-20.2 from F3 of COPYUP-SECTION-1 (7.5-8.7 ms for 430-475 faults, many-view memory, dispatch not in it); 8.1 / 11 (ZEROCOPY-PRIVATE). One-address memory may be at the low end | MEASURED, reading GUESS |
| REV-2's form (all of slot 1) | 83 to 1,326 events = 0.7 to 29 ms, less 2.2-2.6 asking: **-1.9 to +27 ms**: dropped | DERIVED |
| Guards in converted pieces | the count's E; budget 45 events a frame = 1.0 ms at 22 us | DESIGN |
| Asking split at piece edges | 435-526 askings, 1,700-1,900 MB and 1,006-1,097 2 MiB-chunk walks a frame (1b, CEIL logs): up to +600 calls x 2-14 us = **+1.2 to +8 ms if pieces are 2 MiB everywhere**. 16 MiB pieces: about +100 = 0.2-1.4. Piece size is a counted choice | DERIVED, unit from COPYUP-SECTION-1 i1 |
| Pass, commit words, notes per leased block | 0.44 ms card for 8 MiB dense (MEASURED); up to 5 scattered; notes = the same calls an eager landing makes today | MEASURED / CODE |
| Leave | 64 KiB copy 7-10 us, one unmap + map, pins: GUESS 40-150 us, once a block a run | GUESS |
| Conversion | 2 MiB copy about 0.2-0.4 ms, once a piece, title threads that touch it wait that long | GUESS |
| Twins | 807-881 MB on the card for the count's whole set (logs); leased set only: less | MEASURED |
| Prize in time | none shown (CEIL) | MEASURED |

## 7. The correctness case, and the strongest argument against

R4-S keeps, for leased blocks, against **value 2 (the shipped experimental head fix)**: LD-A1, LD-A2, LD-A11 / MEM-A26, CP-A25 neighbours. Against **eager at 256 lists (the contract-safe setting)** only: the relay lag (bytes at the fence instead of at consumption), the merge race (F9), kernel reads before consumption. F9's race has a cheaper cure, kernel reads have S3. So what only R4-S gives is the lag, and that shows only where the title is told before the landing: the early-tell paths of LD-A7 and GX-A21, and only for work whose fence has passed. **Nobody has counted one such event.** 256 against 32 lists was 43.4 against 51.8 ms in two separate launches of CEIL (unpaired): that is what a contract-safe 256 would be worth, but the stretch that forbids 256 is not shown to be this lag.
**Strongest argument against:** if C3 below is near 0, this route costs up to 1 ms and about 2,000 lines (GUESS) to change nothing a title can see against eager; then it should be parked on that number, not on speed.

## 8. Cheapest next step: count R4C (no pages held, protected or converted)

Base: max/s0-count with `wccount` replaced for slot 1. `VICTORY_R4C_COUNT=1`, launch only, off = one load. Estimated 250-350 lines, one commit (Sonnet), independent review, MAX reads it; one run, 256 lists, shop, world standing, drive, LAZY_LAND as users run it.

### 8.1 Counters (arrays of atomics: 342,784 pages, 20,432 blocks, 639 pieces: no lock, no miss)
- **C1, V4's join, per piece and per block, per frame:** card-changed bytes (from `done.new` / `done.dwords` in `piece_at`); title events = (block, asking) with a named page, in three classes: `outside` (the page had no landing of ours since it was last named: the title's, any value), `value` (T against H differs at the take, both take paths), `inside` (named, only landings explain it). lo = outside + value; hi = lo + inside for pages that had an outside or value event in the last 600 frames. Landings mark pages through an explicit call in `piece_at` and `put_changed`, and a thread flag keeps `watch::landing` -> `writing` from counting as kernel (F1).
- Printed for piece sizes 2, 4, 8, 16 MiB: pieces sorted by card bytes; cumulative card share, E_lo, E_hi; pages against blocks (growth); asks that cross an edge; pieces needed for 90 % and their MB (locked RAM); blocks whose pages are all `inside` (blind share).
- **C2, the leave:** at each title event in a block that meets 4.2's eligibility: newest declared plan of the block, fence passed or not (lift / swap), depth; first event of the block or a later one; settles wanted a minute (eligible and never `cpu_until <= consumed`).
- **C3, the correctness gain:** at each told-early site (null-event give-up, frame origin, flip; map 04:55): bytes of blocks with a pending landing that later CHANGES title memory, split: fence passed (R4-S cures) / not passed (it does not). Beside it: dwords merged with a partly changed mask while T differed from H in the same dword (F9's exposure).
- **C4:** kernel and network calls by hook: range in slot 1 yes / no, pending at return; `VirtualAlloc`, `VirtualFree`, `VirtualQueryEx`, `XMemVirtualQuery` by range, launch to exit; suspend calls.
- Coverage: bytes taken in slot 1 = bytes classed, within 1 %.

### 8.2 Controls that must fail
| Counter | Control |
|---|---|
| C1 landing | `an_own_direct_landing_is_not_a_kernel_write`: a direct landing through `piece_at`: kernel 0, card > 0. **Fails on 1f606af3c.** |
| C1 both writers | landing and title store of another dword of one page, one interval, through `piece_at` and `copy_now`: value = 1 (S0's form: 0) |
| C1 same value | a same-value store with an asking before the next landing: outside = 1 (by-value form: 0) |
| C1 unit | store, ask, store, ask: 2 |
| C1 join | card bytes in piece p, title pages in piece q: share 100 %, E 0; both in p: E 1 (a 64 MiB join says the same for both and fails) |
| C2 | fence held back: swap 1, lift 0; released first: lift 1 |
| C3 | a give-up with a pending changing landing: 1 in the right column; the landing first: 0 |
| C4 | a planted `ReadFile` and a planted `recv` into slot 1 each count once; hook removed: 0 |
| coverage | the S0 run's log shape (a try-lock with a planted 43 % miss): VOID |
| off / on | same replay: equal T, notes, sends, order; 0 extra askings |
| cost | relay and preparing ms, off / on; printed, not a bar |

### 8.3 The rule (one, both ends, three outcomes)
For the best piece size: the greedy set of pieces (by card bytes) whose E_hi x 22 us + edge asks x 14 us <= **1.0 ms** a frame (SO-3) gives share_lo; the same with E_lo x 8 us + edge asks x 2 us gives share_hi. World AND drive.
- **GO to the host test (9.1) and the next refute:** share_lo >= 90 % (V4's bar) and locked RAM <= 256 MB and blind share <= 10 %.
- **STOP R4-S (parked by cost, number on the board):** share_hi < 50 % in both scenes; or C3 "fence passed" = 0 bytes in all scenes with its control seen firing (nothing to cure; parked by value, said as such).
- Else **PARTIAL**: the line prints which input (E_lo / E_hi, edge asks, RAM, blind share) carries the spread; nothing is built; the user decides.
- VOID: coverage below 99 %, lists not 256, unified_back or wc_no_back not 0, "blocking fence wait timed out" from the count's own cost (count off / on differ over 5 %: ms void, shares stand).

### 8.4 The rule's own test
Fed (a) REV-2's whole heap as one piece (E 83 to 1,326): share_lo = 0 (29 ms over the budget) and share_hi = 0 or 100 as E_lo is 1,326 or 83: **PARTIAL, input E**; with S0's 170-204 events as E_lo: 1.4 ms over 1.0 = STOP. (b) 10 % of the pieces, 90 % of the bytes, E 20: GO. (c) the same bytes and E 400 everywhere: STOP. The old pair (kind, harsh) must print "undecided" on all three.

## 9. Card and host tests

### 9.1 Host test H1, first and cheapest after a GO (no card, no game, under 64 MiB)
Conversion and swap under 8 storing + 8 loading threads **of the same blocks**: 10,000 rounds, 0 lost stores, 0 loads older than a told value; pending unbuffered 32 MB read and a pending receive across both. Controls: protect skipped = lost > 0; flush skipped = report only; row skipped = lost > 0; swap merge against H = lost > 0; reader through V = deadlock found in 5 s; notice of today = copy dropped. Prints unmap + map, hole length, leave and conversion times (p50 / p99 / max), one-address arm / fault / lift with **touched** pages and all 16 threads, beside the untouched form that must be cheaper.

### 9.2 Card test K1 (1 to 4 pieces, 8 MiB), only after H1
Sent-plan depth 4, a dispatch held over 20 ms; title stores from 8 threads; lift and swap both forced; a minimum of lost bytes REQUIRED in each control (no S: > 1,000; no BAR at commit: > 0; V never protected: > 0); in the same step a CPU store that MUST fault (so "read-only" is shown, not assumed) and a protect whose effect is read back by a faulting probe; the dropped entry plan (T20); two copies; pass + twin + pending from Z's lease / slots; R8 byte stores not used. No atomics on title memory. `0x887A0005 / 6` = stop everything, never repeated.

### 9.3 What a 1.3 GB card test would and would not show
Would: that 640 parts open on A, what they lock and how long (1.34 GB, seconds), that 20,400 protects over open parts return no 87 (control: the same on A = 87), the address stability of V, the detach sentinel at that scale, the driver's limit on the number of heaps.
Would not: whether the title writes there (E), the in-game unit, unhooked kernel writers, erosion over a drive, the bookkeeping (pass, twin, pending, dropped plan: no title, no copies), correctness against eager, any other driver or Wine, or memory pressure: it refuses below 3 GB free where the game runs at 0.2-1.4. With the carved form it also tests the wrong object. **Not next, and maybe never.**

## 10. Verdict and open points

**READY FOR REFUTE** (the design and the count; not a build of either). Open, by id: the COUNT rows (R2 P1-2 / P1-4, X-P1-1 / 2 / 3, B-P1-4 / 7: E, edge asks, growth, settles, pieces), B-P1-5's "no other kernel writer", SO-1, SO-2, SO-3, LD-A7 / GX-A21 (today's).
Attack first: (1) 4.4 step 6 against a title store and a take between two plans <= A (N1); (2) the mapping change inside a vectored handler while our threads hold range pins (N2, rule R-A: is there ONE reader of ours left that uses V?); (3) step 3's lift: is "completed value >= A" seen by the CPU enough for the bytes on A to be there before the tell (LD-A2, host side)?; (4) C1's `hi` (title stores that always fall inside landing intervals); (5) whether piecing the allocation changes anything the title's own allocator or our 22 users of "one region" rely on (asks, `VirtualQuery` walks, GetWriteWatch refusal across allocations: board 11-30 14:15).

## 11. Sources, and what each gave
- **Kit graph** (`[kit-dir:d744c3b3]`): the allocation page (placeholder and replace rows: opened, confirms V4's shape), the life-cycle and suspend sections (memory kept, no title CPU / GPU), the winsock section (overlapped receives into title buffers are the recommended way: B-P1-5 real); a query on free / decommit returned only titles. Nothing on store latency. The rest rests on docs/contracts (rows re-read for every id above).
- **Code graph** (src-ondemand): callers of `watch::landing` (land `piece_at`, shadow `put_changed`) which led to F1; callers of `safecopy::merge`, `again_after_change`, `reading_range_now`, `kernel_writing`, `came_back`, `title_virtual_free` (only `untrack_virtual`), `merge_under_writes`, `update_around`, `ask_once`. Ambiguous names retried with path. Bodies then read in W and LP. The MCP graph servers did not answer for me; the command line did.
- **Notes graph:** node "V4 [R1 private fill]" of KIT-MINE-2 and the private / section tester lines: the judged history REV-2 missed. Grep of WORKBOARD / MAX-*: whole-heap re-backing judged (00:14), LOW_PRIVATE judged (14:15-14:34 on 11-30), S0, CEIL, census, COPYUP-C0.
- **Exa** (generic words only): process write-buffer flush; placeholder replace / preserve pages and one walk-through (exact size; a view comes back by the unmap call, private memory by the free call); asynchronous receive buffers; a kernel source comment that a page lock racing a change lands on the old or the new page (N4). No promise found on a protect call or on an atomic remap.
- **Logs:** S0 (medians by a throw-away script, last 60 / 100 / 150 of 244 lines), CEIL 256 and 32, 1b's per-64 MiB table (put-into blocks by part: 522 / 261 / 142 / 71 / 52 / 42 / 38 / 38 / 26 / 17 / 6 ... of 1,223; "met by our CPU writes" 315; "might be leased" 88, where 907 are refused only for unaligned neighbours, which B.4 does not need).
- **Not checked:** every byte of REV 2's B.6 table against the carved form; GetWriteWatch cost across pieces (unit from another bench); whether slot 1's address rules (MEM-A7) hold for a placeholder of 1.3 GB; the number of views Windows bears here (20,000 at worst); `title_raise` inside a handler; frame generation's proxy queue; other drivers, Wine. Nothing was built or run; nobody has refuted this file.
