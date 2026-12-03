# WCNB-R4S-2: answers to both refutes of WCNB-CONTRACT.md (S0 final text; R4-S lease life)

Opus, 2026-12-01, documents only (no code, cargo, game, post). Kit 10.0.26100.9661, own words, rule ids of `docs/contracts/`. I wrote neither refute. **The R4-S half is a design: NOT REFUTED YET.**
Labels: KIT / MEASURED / CODE / EXA / THEIRS / DESIGN / GUESS. W: = `build-wcnb\crates\victory-gpu\src` (4d97b1b0d). Z: = `build-zerocopy-private-wire\...\src` (e9a651480). T = title memory, H = a copy's CPU side, C = its card side, twin = the store pass's reference on the card. "R1-x" = REFUTE 1 (contract), "R2-x" = WCNB-REFUTE-2; "REV 2" = REVISION 2 of ZEROCOPY-PRIVATE-WIRING.

## 0. What I checked before accepting, and where a finding is wrong

| Finding | Result |
|---|---|
| R1 A-P0-1..6, B-P0-1..3, T1-T5 | accepted. CODE checked in W:shadow.rs: `merge_page_under_writes` 6186 sends every T / H difference; `update_around` 6342 leaves declared ranges out; `title_wrote_in` 5685, `same_as_reference` 5709; `gpu_writes` asks `unified_pieces` before the write-combined rule; the opener list in watch.rs |
| R2 P0-1, P0-2 | accepted (`wc_card_only` settles `wcnb` with one floor; `others_hold` 8712 takes two tables by try-read) |
| **R2 P1-3 "3-4 ms is the measured guard price for a heap of this size"** | **rejected.** Board 1507 / 1529: 3.74 ms is the **write watch's asking** of a 185 MB slice AFTER it was made private (guards gone); 2.6-3.4 ms is lock waiting over ALL guarded memory of arm A. Neither is a price per guarded block of slot 1, and 2.6-3.4 ms / 440 is not a protect's cost. "L8 net about zero" falls with it. The number of written blocks W is unknown: S0 counts it |
| **R2 P1-3 "slot 1's asking 3.4 ms is all copies"** | **rejected for the 3.4.** Board 01:12 (census): "of it slot 1 alone: 526 askings, 1,871 MB walked, 3.4 ms". R2's 3.5 ms (log 042630) is another number, all copies |
| **R2 "keep bar 3" (5 % title-written blocks)** | **rejected as a stop.** Its only source is V8, a design bar. It would stop a route that keeps 90 % of a large saving. It becomes a printed number (A.6) |
| **R1 A-P1-2 "MEM-A11 changes for the whole heap"** | **half wrong.** MEM-A11 is about `XMemVirtualQuery`, which is our own function: the answer is ours to give. One section mapped as one view is one allocation, so "2 MiB pieces make many" does not arise. What changes by itself is the stock query = MEM-A33 (SILENT) with the WT-A4 / WT-A5 duty (B.6) |
| R1 A-P1-6, R4 map K3 "import table not parsed" | **closed: MEASURED now**, real import and delay-import directories of all 19 modules in the title's folder (B.6) |
| R1 A-P1-7 (refuse blocks of narrow / read-modify-write / atomic programs) | accepted as safe, **shown not needed** under an exclusive lease (B.4) |
| WCNB-CONTRACT "5.3 / 2.4 / 2.16 MB sent up" | WCNB-REVIEW-1 (board 06:32) is right: CODE `take_now` counts `to - from` at entry, i.e. bytes **taken**, sent or not. Everything both refutes derived from "sent" is an upper bound. S0 prints taken and sent apart |

## 1. Protect, fault and byte-store prices (coordinator's question)

- **The 0.33 / 0.50 us are a floor, not the unit.** CODE (`protect.rs`, 272ab80f4): `cpu_fill` touches 4 MiB of a 64 MiB private allocation; the protected slots run over 32 MiB, so **7 of 8 protected slots were never touched**: no valid page entry to change, nothing to flush on another core. The 4 threads store only into the gaps, never into a range that is protected, so no other core holds its translation. Private, not a view; no lock of ours; the fault row is one thread with 4 KiB lifts. "No contention from neighbours" is what this setup can show and no more.
- **In the game:** 8.1 us a fault (aliased, several views) and 11 us a view armed (ZEROCOPY-PRIVATE section 3). Fresh, MEASURED by me (world run 20261201-060649, 902 "guards' lock" lines, medians): 5.2 us protection changes + 1.9 us notes per aliased fault (last third 5.9 + 2.2); last line: 1.590 ms for 204 views armed = 7.8 us each; lock waits 6.6 ms a frame over all threads (last third 12.4).
- **Which applies to a section view with guards in a busy game: the game's figure.** Same memory kind (a view), touched pages, 16 busy cores holding translations, our lock. Reservation: those faults change several views, a one-address heap one, so 8-11 is on the high side for the change itself and silent about lock waits. Neither is right; C.S9 measures it. Both are carried.

| 450-760 blocks, own protect + lift, ms a frame | N = 1 | N = 8 | N = 60 |
|---|---|---|---|
| floor (2 x 0.50 us) | 0.45-0.76 | 0.06-0.10 | 0.008-0.013 |
| game (2 x 8.1 to 2 x 11 us) | 7.3-16.7 | 0.9-2.1 | 0.12-0.28 |

**The design does not pay this line.** On a section view the write tracking is already a read-only guard; a lease is taken over a block whose guard is armed (B.2), so it adds no protect call. The price is per TITLE-WRITTEN block: W x (arm + fault + lift): about 3 us floor (0.5 + 2 + 0.5, the 2 is GUESS), 16-22 us game. W = 42.5-53 (11-28 count, run 1b, if each is its own block): 0.13-0.16 or 0.7-1.2 ms. W = 600: 1.8 or 10-13 ms. Arming 1.34 GB once: 20,400 blocks x 8-11 us = 0.16-0.22 s, spread.

**Byte-exact R8 stores.** 0 lost on Var::Host in three rows with control rows that lose 140,729-604,907 per million: a must-fail control exists (the modes are in `condrace.rs`; rows not re-run by me).
- They remove **no P0**: all six are order and bookkeeping, not bytes of a dword.
- They remove **P1-8** (neighbour bytes) and the narrow half of **P1-7**, for blocks NOT exclusively leased: they serve R2 / R6, where no protection exists. In R4-S both already fall by B.4.
- What they could buy R4-S is **no wait in the title's store** (B.7): whole stores where all four bytes changed, byte stores elsewhere, open the page at once, wait at our next take instead. Price: 0.88-1.11 M partly changed dwords a frame x 18.9 ns = **17-21 ms of card time** (one store each): dead by cost. About 92 k narrow + unknown dwords = about 2 ms: fits only there. Not measured on a section (C.S3b).
- Dense masked CAS hung the card twice: no test below uses an atomic on title memory.
- R4 on private memory is closed for good. R4-S rests on sections.

---

# A. S0: FINAL TEXT (buildable)

## A.1 What it is
`VICTORY_WCNB_COUNT`, launch only. Unset or `0` = byte-identical (one static load per hook; no table, field or thread). `1` = count, in a run with `VICTORY_WC_NO_BACK=0` and `VICTORY_UNIFIED_BACK=0`, **256 lists** (the fault was seen there; R2 P1-6). Shop front, open world standing, drive, scene change.
**Enforced, not asked (R1 B-P0-3):** at launch with `unified_back` not `0` or `wc_no_back` not `0` the module refuses (one ERROR line). While running, each second: the same two, plus lists not 256, `LAZY_LAND` / `LAND_ON_DEMAND` / `AB_CEIL` on, the landing not going through `land::piece` (`VICTORY_LAND=0`), "blocking fence wait timed out" seen, unknown above 5 %: the counters stop and the line says `VOID <why>`.

## A.2 State (R2 P0-1; R1 B-P1-2, B-P1-3)
New `W:wccount.rs`. It never calls or writes `wc_card_only`, `wc_keeps`, `wc_upstream_keeps`, `keep_stores`, `wcnb`, `wcnb_up`, `changes_only`, SPANS.
- The shadow decision is a **pure function** `would_keep(facts, floor_kb) -> Keep | Small | NotWc | NoCard` with `facts` = (card copy, length, whole inside one write-combined region): value 2's rule and nothing else. **Two result bytes per copy, one per floor (256, 1024)**, in the module's own table keyed by copy id.
- Holder facts are counted beside it, never part of it: window, mapped, unwatched, lazy, shown elsewhere, second copy, texture. "Second copy" = `others_hold` (**try-locks only**; None = `busy`, counted), at most once per copy per floor per 60 frames, at the take or the let-go, never on the relay, never under a copy's lock.
- Per 4 KiB page of the write-combined regions: 4 `AtomicU32` (5.2 MB for 1.3 GB): clock of the last own landing, other copy's landing (+ lander), kernel / DirectStorage window, tell of ours. Clock = +1 a submission. Per kept copy and page: clock of its last take. Per 64 KiB block: lease-age record.

## A.3 Attribution by value (R1 B-P0-1, T4)
In eager mode H takes each landing of its own copy with T, under one lock. So **a dword where T differs from H at a take is not this copy's landing**; equal dwords of a taken page are `own echo`. Each differing dword gets one cause, first match: 1 first fill (page never taken by this copy); 2 tell of ours; 3 kernel / DirectStorage; 4 other copy's landing (2-4: the page's stamp is at or after the copy's last take); 5 **title**; 6 unknown (page unreadable, or two of 2-4 tie).
`mixed` = card-changed (`done.new > 0` in `piece_at`) and title-changed within 60 frames, per page and per block.
Blind, printed in the line: same-value title stores (harmless in eager mode; **not** harmless in value 2 or for a lease's fault count); unhooked kernel writes count as title; a title store lost in the merge's own check-then-store race; a page with stamp 4 and a title store counts as other copy (bounded: such pages printed). So "never mixed" is an upper bound.

## A.4 Hooks (W:, both paths)

| Where | What | Rule |
|---|---|---|
| `shadow.rs` `copy_now` 6801 | the eager take that copies whole: H kept aside per piece, T copied as today, then compared (the existing `upcheck` seam in this function does exactly this) | T read once, as today |
| `take_landed_in` 6633 | the compare it makes; its `!noted` runs go through `copy` -> `copy_now` | no new read |
| `take_now` 6723, run path | the runs it has | none |
| `merge_page_under_writes` 6186 (**merge_under_writes' path**, R1 B-P0-2) | the runs it has, at the `stretch_route` seam, both branches | no second read of T |
| `update_around` 6342 | bytes left out under flights | add only |
| `land.rs` `piece_at` 704, after `merge` | page card-changed, lander id | one store a page, **no lock** |
| `watch.rs` `writing` 5562, `kernel_writing` 5604, `title_memory_written` 5692 | stamp 3 | store |
| `host.rs` `Late::Write` 9897, 10604; `texback.rs` `land` 405 | stamp 2 | store |
| `let_go_idle` 4650, `let_go_for_room_after` 9229, `let_go_idle_windows` 9263, `Drop` 3948 | card-changed pages gone with a copy (B5) | at the let-go |
| `shadow.rs` 4948, `texture.rs` 1344 (beside the existing `wcnoback` calls) | second copy, texture | store |
| `host.rs` 15562; `perf.rs`; `lib.rs` | line; switch; module | - |

At level 1: **0 askings of the write watch, 0 protects, 0 trims, 0 blocking locks** (counted and asserted with count = 1, R2 P0-2; R1 B-P1-4). "Nothing changes" is claimed for bytes; time is measured.

## A.5 Output, in this order
1. **The split by cause, per floor, a frame: `taken <MB>, sent <MB> = title + other copy + tell + kernel/DS + first fill + own echo + unknown; left out under flights <MB>`.** Taken and sent apart. First fill with the age of the copy, in no bar.
2. Title dwords against page bytes (what B2 takes back), per path (take / under writes).
3. Blocks and bytes: card-changed, title-changed, mixed, never mixed and single holder. Two forms: **upper** (by value) and **lower** (also no page of the block named by an asking without a stamp of ours). **Blind share** = pages with an own landing in the interval, where the lower form cannot tell.
4. **How long a block could be leased:** submissions from eligible (one holder, whole block in the copy, no stamp 2-4 open, no other copy's landing to come, plain read-write) to the first of **title store / landing by another copy / tell / kernel / reader (second copy, texture) / let-go / end of scene (censored)**. Buckets 0, 1, 2-3, 4-7, ... 128-255, 256+, one row per end cause, upper and lower form, in submissions and frames, weighted by card-changed bytes.
5. W: distinct title-written 64 KiB blocks a frame (both forms).
6. Time today on eligible blocks: relay ms of their pieces; **preparing-thread ms of their takes and under-writes merges** (a lease removes these too; E1 does not see them).
7. Flight age p50 / p95 (the stall a held store would meet), busy, let-go losses, relay and preparing ms, void state.

## A.6 Bars, in time, each with its source (T1; R2 P1-5)
Two estimates. A stop needs the **kind** one to fail; a go needs the **harsh** one to pass. Between them nothing is decided.
- **Kind** = item 6 (both, thread time as if it were frame time) + 3.4 ms (slot 1's asking, MEASURED, census) - W(lower) x 3 us (floor).
- **Harsh** = E1's frame-time gain at the CI end nearer zero x never-mixed single-holder share (lower) - W(upper) x 22 us (game) - leaves a frame (lower ages) x p95 flight age; asking 0.
- **STOP R4-S: kind < 2.0 ms in all scenes.** (2.0 = R6 CHECK's E1 bar = 1.7 x the rig's 1.20 ms noise floor. Not passable by a hopeless route: every optimistic input is already in.) Caveat: a route whose only benefit is lateness (the stretch), not speed, is not judged by this bar; that is the user's question.
- **GO to the card test and the next refute: kind >= 2.0 ms in the open world.**
- **GO to building the lease (after that refute): harsh >= 2.0 ms in the open world and the drive.**
- Printed, stop nothing: other copy + let-go share (says which holder problem comes first), title-written blocks over 5 % (design number), 180 blocks (3.4 / 19 us, mixed inputs), lease age below 8 (a fact about leases that pay their own protects; this design does not).
- T1 resolved: a low never-mixed share hurts the trap **and** R4-S; it sends nothing to section 7.

## A.7 Controls that must fail, one per counter

| Counter | Test; what must fail |
|---|---|
| sum of causes | adds up to bytes taken, unknown <= 5 %; with attribution forced to "title" the other-copy test fails |
| **mixed (both writers)** | `a_landing_and_a_title_store_in_one_page_one_interval_is_mixed` = 1; the page-stamp form gives 0 |
| title | changed dword = 1; same-value store = 0 (asserted blindness) |
| **under writes** | title store into a declared range = 1; hook in `take_now` only = 0 |
| other copy / tell / kernel | planted second-copy landing, label, `ReadFile`: each in its cause, title 0; stamp left out = lands in title |
| first fill | first take all first fill, second take 0; "never taken" forced = fails |
| floors | a 512 KiB copy: Keep at 256, Small at 1024, in one run; one shared byte = fails |
| taken / sent | a taken page with equal bytes: taken 4096, sent 0; one counter for both = fails |
| busy | table write-locked by another thread: busy +1, returns at once; a blocking lock hangs the test |
| lease age, each end cause | planted title store at +5 = bucket 4-7, cause title; end ignored = 256+ |
| let-go | a window let go with card-changed pages = counted; re-taken first = 0 |
| W | two stores in one block, one in another = 2; counting stores gives 3 |
| void | `unified_back=1` at launch: refused; set live: VOID within a second |
| on against eager | same replay, count 0 / 1: equal T, journal notes, sent runs, told order; `wcnb`, `wcnb_up`, SPANS, `changes_only` equal; 0 extra askings; an injected extra asking fails it |
| off | one load; no allocation |
| time | relay and preparing ms, count off / on, two runs: over 5 % apart = item 6 is void, items 1-5 stand |

Not seen by S0: title reads, kernel reads of T, card reads through textures.

---

# B. R4-S: the life of a lease (one design)

**Chosen:** guard-armed read-only lease; compare after the protect; a title store waits for plans already sent; whole-block hand-back before the lift; one protection ledger. **Dropped:** "M6 cures mixed pages" (T2: a mixed block is right for its first store and then eager, M5); a lease "only while stores are in flight" (T3); landings ordered by fence over a live lease; a hand-back from the twin on the card queue (needless: fenced and read-only, T is the truth).

## B.1 Objects
- **Section**: one SEC_COMMIT section for slot 1, one title view V at the address `XMemVirtualAlloc` returns, our view A, parts of 64 MiB opened on A. In its own registry (Z:`own.rs` serial per commit), never in xmem's pool tables, so `map_alias`, `beside`, `is_view`, `Why::Private` do not see it (R1 A-P1-3).
- **Ledger**: one leaf mutex, per 64 KiB block: OPEN / GUARD / ENTER / LEASED / LEAVE, plus the title's own recorded protection. **Only the ledger calls VirtualProtect on V.** A page the title made read-only or guard is never ours (A-P1-9).
- **Plan word** per leased candidate: STORE or BAR, in the plan's own upload record, written at **commit** under the ledger mutex, never after. Commit is the sender's last act before `ExecuteCommandLists` + `Signal`: every lock already held, nothing between but those two calls. The pass reads only its own plan's word: a later bar cannot cancel a sent store; a barred pass moves **neither T nor the twin**. (REV 2's shared slot generation could do the first.)
- `last_sent[B]`: the newest committed plan that may store B.
- **Wants**: every declare by ANY copy, live or released, every texture read-back, late write and CPU-run placed copy over the heap is `Want::Cpu` in Z:`lease.rs`' plan order, so `cpu_until[B]` covers all landings (A-P0-3). Every plan number is closed on every path.
- **Transfer table**: hooked `ReadFile` / `fread` / DirectStorage ranges from issue (enqueue) to **completion**, not to the call's return (K1, K6).

## B.2 Enter (take of plan m, preparing thread, batches of at most 64 blocks)
1. Eligible: C covers the whole block; the only holder (live, or released with a flight); no placed texture, no by-address arena; no CPUW mark (REV 2 P1-8); not uncached; recorded protection plain read-write; its part open and its sentinel seen (A-P1-10); not demoted; quiet N frames.
2. `cpu_until[B] <= consumed`: no landing of any copy is still to come. A block stored by every submission gets there only by an **entry settle** (REV 2 P1-7: once per opened part, at most 40 a run).
3. No row of the transfer table over B.
4. Ledger -> ENTER; V read-only (normally already, GUARD: no call). A fault or hook meeting ENTER cancels it (-> OPEN).
5. **`FlushProcessWriteBuffers`, once per batch** (EXA, Microsoft: interrupts every processor of the process's affinity and makes writes visible to the others; no such promise found for a protect call). A store already past translation on another CPU is in memory now; any other faults.
6. Under C's `merging` write lock: T against H, all 64 KiB, through A; differences into H and into m's sends (a take of the whole block: holder P0-6). Twin refilled in m's follow; no list for the follow = no lease (REV 2 P1-6).
7. -> LEASED. Only m and later may carry STORE.
Order: **eligible, no pending landing, no transfer, protect, flush, compare, take.** (A-P0-6, R4 T4, K1.)

## B.3 Hold

| Who | Rule |
|---|---|
| card | C read and written; each committed plan's pass: C against twin, changed dwords to T, twin in the same group |
| **`pending`** | **kept**: the declared range stays from the take to consumption, marked LEASED. `update_around`, `stale_under_flights`, `refresh_from_writers`, `nothing_new` act as for an eager range in the air, so nothing is ever sent up from a T with stores in the air (A-P0-2); a reader is filled card to card from C |
| `merge_under_writes` | skips LEASED blocks (asked under `merging`): no title byte can be in T. After the leave H = T, so it finds the title's bytes and only those |
| refresh of C (`take*`, `copy_now`, dirty runs), hash baseline of H | not over LEASED blocks (REV 2 NO-CPU-TOUCH). The card's own compare goes on, so the baseline does not jump at the leave |
| `title_wrote_in` / `same_as_reference` | `Untouched` for LEASED (H is behind T on purpose; today's compare would say "the title wrote") |
| relay | STORE word read back after the fence: no fetch, no merge. **BAR word: that plan's piece is fetched and merged as today** (REV 2: a dropped store was landed by nobody) |
| other copies, hashes, textures | after the plan's fence, before its ranges are let go and before its tell: `watch::stored` (journal + `remapped`); the holder alone is stamped, only if it had taken the block after its last noted write (REV 2 P0-1) (A-P0-4) |
| a copy made later, reading only | allowed: from C while pending, else from T. **Writing** = leave |
| placed texture / arena | refused at entry; made later = leave first |
| title loads | free. LD-A3 before the tell, right after it |
| our own CPU write into B | CPUW keeps such blocks out. One that still meets LEASED: leave first, on a thread holding no lock; on the sender or the relay = `fail()`, never a dropped byte (A-P1-5) |

## B.4 Why width, read-modify-write, straddle and G-A drop out
While LEASED exactly one agent writes the block's bytes: C's pass. C holds every title byte up to the entry compare and every card store since; nobody else stores. So each byte of C is the console's byte whatever the shader's store width, and a whole dword rewrites neighbours with the bytes T already has. An atomic loads C, which has every title byte its list is owed. LD-A13 / LD-A14 are not leaned on; run 1b's straddle mark (12.62 of 12.66 MB) and licence G-A do not gate R4-S. **Attack this first in the refute:** it fails if any second GPU writer of the block's bytes exists outside C (another queue's copy, a resolve, stream output, a texture write), which is what wants, CPUW and "one holder" must cover.

## B.5 Leave (title store, our write, kernel / DirectStorage, second writer, texture, memory call, C going, class of memory changed, switch off)
1. Ledger: LEASED -> LEAVE; `A = last_sent[B]`; every later commit gives BAR and `Want::Cpu`. Later takes of B wait for step 5, on the preparing thread, holding nothing.
2. A faulting thread only waits on an event, holding no lock of ours. **One `leaver` thread of ours, at raised priority, does steps 3-5** (a title thread at idle priority must not own the hand-back; seconds-long precedent: HOLDER-2, title_raise).
3. Wait for the card's fence >= A. No clock; device removed = `fail()` (A-P1-4 c). Only sent plans: an unsent or held list is BAR, never waited for (GX-A17). No card-side queue wait exists in W (my grep finds none), so a sent plan needs no title progress; a counter asserts it stays so.
4. Under `merging` (write) and the ledger: **T -> H, all 64 KiB, through A.** V still read-only, no store in flight, no transfer open: T = twin = H. C's page stamps = the journal's number now. Twin piece marked not current (refilled at the next entry; used by nobody between).
5. Journal note of the block (the title's store is coming); V to the recorded protection, never looser (title's own read-only = pass the fault on, WT-A3); -> OPEN, demoted for the run; wake.
Then the next send finds exactly the title's bytes in T against H (A-P0-1, first sequence); a BAR plan's landing merges against H = T, i.e. exactly its own changes (second sequence); an older STORE plan not yet consumed fetches nothing.

## B.6 Every other opener of the protection, and the title's calls

| Opener / call (W:) | Rule |
|---|---|
| `on_write` 6528, `open` 4487, `open_alone_note` / `_finish` 4690 / 4771, `open_aliased_note` 5183, `open_unlocked` 4993, `unguard` 5510, `opened_for_writing` 1961 | ledger first; LEASED = leave, waiting outside the guards' lock |
| `came_back` 5902, `writable` | ledger first; never "it looks committed, go on" for this heap |
| `settle_arming` 4126 (disturbed blocks), `protect_alias` 4348, `protect_here` 4397 (roll-backs), re-arming | ledger only; a roll-back never opens LEASED, an arming never counts as a new lease |
| `writing` 5562, `kernel_will_write` 5589, `kernel_writing` 5604, DirectStorage | transfer row, leave, open; row off at completion |
| `titlewrite::store` 334 (stores beside the guard without opening) | refused for ENTER / LEASED; R4-S does not start with that switch on |
| `open_small_map` 4739, `lazy.rs` `keep_ahead` / 466, `probe.rs`, auto-trim, mod-menu memory writes | never on this heap; counted |
| title `VirtualFree` (hooked, `title_virtual_free`) | **release**: forget leases after the serial's newest plan is consumed, retire parts, unmap V. **decommit**: leave, V no-access, recorded RESERVED. Windows itself refuses both on a view (EXA: Microsoft, committed section pages cannot be freed or decommitted; a measured post: 87) |
| title `VirtualAlloc` (**imported by the exe and not hooked today**), `XMemVirtualAlloc` with a base | hook by address; commit again = read-write, serial + 1 (contents free: MEM-A6); **commit over committed = leave first** (Windows would lift our read-only silently, R4 map P3); an old serial's pass is dropped by its serial word |
| GPU-bits protect, title protect | none imported (below); if one appears: leave, keep the title's old value as the answer |
| `VirtualQueryEx`, `XMemVirtualQuery` | answered from the record |

**MEM-A9, decided: KEPT as far as the title can see, by emulation, over the heap's whole life.** Today's host calls would break it always (R1 is right). With the rows above: state, faults (no-access reaches the title's filter), release, re-commit, contents (undefined after a decommit) are as on the console. Different and not cured: a decommit gives the PC no commit and no RAM back; the title can see that only in totals (`GlobalMemoryStatusEx`, `XMemGetWorkingSetStatistics`, the latter ours). **Does a title call meet it today: none seen**: census, 0 protect / decommit / free / reset calls into its 6 private allocations in 183 s (board 01:12; one scene, no shutdown, no plain `VirtualAlloc` hook: not a life). The count that tells: the three entry points by range, from launch to exit.

**MEM-A11, decided: KEPT once two answers are ours; today already VIOLATES** (constant flags, host protection; README 18). For the title's view over the heap's life, unanswered, the title would see: type mapped for private (always), regions split at every guard and lease, read-only where it set read-write, changing over time. KIT: the structure lists the types but no page says which one this memory reports; we keep answering what the host answers today (private, one region, the title's protection). `XMemVirtualQuery` = MEM-A11, GUARANTEE, our function. The stock query = MEM-A33, SILENT, kept equal by WT-A4 / A5.
**Who can call them (MEASURED, import parse):** `XMemVirtualQuery`: **XboxBvhBuilder.dll only**. `VirtualQueryEx`: **the exe only** (its whole memory import is VirtualAlloc, VirtualFree, VirtualQueryEx). **No module imports** VirtualProtect(Ex), VirtualQuery, VirtualAlloc2, any write-watch, mapping, Offer / Reclaim / Discard call. The exe and others import GetProcAddress; the string scan found none of those names as text. Not counted: whether either query ever names this heap. Pass = 0 outside the builder. Test: both queries equal before / during / after a lease; control = host query passed through.

**Kernel writers (same parse):** `ReadFile` (exe, Bink, libHttpClient), `fread` (exe): hooked. `ReadFileEx`, `ReadFileScatter`, `GetOverlappedResult`, completion ports: **no module imports them**. The line "a read of the title's goes on after the call" (a pending overlapped read) is in **0 of 36 run logs**; no positive control was ever seen, so plant one. DirectStorage: hooked. **Unhooked out-pointers that exist:** winsock `recv` / `recvfrom` / `select` (ordinals), `WinHttpReadData`, CRT streams with `setvbuf` / `fgetc`, libHttpClient body copies (user mode: would simply fault and wait). Hook the kernel ones by range; until then K3 is UNPROVEN, small.

## B.7 WT-A1: the one break in the letter
WT-A1 says a title store meets no fault and no wait for GPU activity. Our own note on it: "inherited, not stated". KIT re-opened (memory-manager page): plain allocation equals desktop Windows; no page bounds or forbids a slow store. So the kit is SILENT and our axiom is the stricter text; section 3 of WT allows delay as timing only. Conditions met by B.5: needs no title progress, ends without a clock, resumes at the store, changes only time. **Not a kill by contract; it needs the user's sign-off in those words before any build.**
Length: the sent queue's remaining depth: GUESS 20-50 ms at 256 lists (MEASURED beside it: the relay waits 16-17 ms a frame for the card). First touches come in bursts (515 blocks written, 11-28): the first waits, the rest mostly find the fence passed.

## B.8 State table (each event in each state)

| Event | OPEN | GUARD | ENTER | LEASED | LEAVE |
|---|---|---|---|---|---|
| take, C stores | CPU; if eligible arm -> GUARD | eligible -> ENTER; else CPU | (same thread) | word open, joins plan | waits for OPEN, then CPU |
| commit of a plan | eager | eager | BAR | STORE, `last_sent` | BAR + Want::Cpu |
| fence of a plan | eager | eager | eager | note, stamp C | note if STORE; leaver checks A |
| consumption | fetch, merge | fetch, merge | cannot be pending (B.2.2) | STORE: nothing; BAR: fetch | STORE: nothing; BAR: fetch after hand-back |
| title store | free | fault: note, OPEN | cancel -> OPEN, note | -> LEAVE, thread waits | thread waits on the event |
| title load | free | free | free | free | free |
| our CPU write | as today | open first | cancel | leave first; sender / relay `fail()` | wait; sender / relay `fail()` |
| kernel / DS begin | row | row, open | row, cancel | row, leave, then the call | row, wait, then the call |
| kernel / DS complete | row off, note | row off, note | cannot (refused) | cannot (entry refuses a row) | row off, note |
| second copy reads | T | T | T after compare | C while pending, else T | waits for OPEN |
| second copy writes, texture, arena | CPU | CPU | cancel | leave, SECOND mark | wait |
| older landing of any copy | lands | lands | cannot | **cannot; seen = `fail()`** | cannot for B; seen = `fail()` |
| any guard opener | opens | opens | cancel, opens | leave first | waits |
| whole send / first fill from T | yes | yes | no (under `merging`) | no: pending | no: pending |
| release | forward by emulation | same | cancel, same | forget after newest plan consumed | finish, same |
| decommit, commit, protect | emulate | open, emulate | cancel, emulate | leave, emulate | finish, emulate |
| query | record | record | record | record | record |
| C let go / retired | as today | as today | cancel | leave, then go | finish, then go |
| held list released | take now | take now | take waits | take now, STORE possible | take waits |
| record failure in pass / follow | as today | as today | no lease | `fail()` | `fail()` |
| device removed | `fail()` | `fail()` | `fail()` | `fail()` | `fail()` |
| switch off / exit | nothing | nothing | cancel | leave all | finish |

One invariant test with faults injected at every step: **the card writes T's bytes of a block only in LEASED (and LEAVE up to A); a CPU writes them only in OPEN or GUARD-by-fault.**

## B.9 Contract map, R4-S column

| Rule | R4-S | Test (its control must fail) |
|---|---|---|
| LD-A1 | kept on paper (B.4) | `contract_ld_01_lease_stress` (compare left out) |
| LD-A2 | kept for the same flight; unproven for a BAR plan's tell | `two_readers_of_a_leased_block_after_the_fence` (tell before the BAR fetch) |
| LD-A3 | kept | `contract_ld_03` |
| LD-A5 | SILENT: as eager, earlier | `contract_ld_05` |
| LD-A7 / GX-A12 null-event give-up | broken today, not fixed | `contract_ld_07`: settle or `fail()` |
| LD-A8 | kept: uncached out, labels CPUW | `a_label_into_a_leased_block_arrives` (no bar = dropped) |
| LD-A11 / MEM-A26 | kept | `contract_ld_11` |
| LD-A13 / LD-A14 | not leaned on / SILENT | `a_narrow_writer_under_a_lease_keeps_its_neighbours` (no lease) |
| LD-A15 | SILENT; title waits, its value stands | `contract_ld_15` |
| LD-A16 / CP-A25 | unproven: same-value stores fault and are noted; hand-back before any later take | `a_same_value_store_reaches_the_card_from_a_leased_block` (note left out) |
| LD-A17 / GX-A6 | SILENT; our order: plan numbers | `an_older_piece_never_ends_on_an_in_place_store` (B.2.2 left out) |
| LD-A20 / GX-A21 / GX-A31 | SILENT; bytes there at the card's finish, earlier than eager; not cured at throttle 0 | `contract_ld_20`, counted |
| LD-A21 | kept (CPUW) | `a_resolve_into_a_leased_block` |
| LD-A23 | kept (refused / leave) | `a_texture_over_a_leased_block_shows_the_stores_in_the_next_submission` (no note) |
| LD-A27 | SILENT; hooked readers settle | S3's test |
| MEM-A1 / A6 / A8 / A17 / A25 / A27 | kept | `contract_mem_01`, `_25` |
| MEM-A5 / A9 | kept by emulation, unproven | `contract_mem_09` (release, part, recommit); `an_old_pass_never_writes_a_recommitted_page` (no serial) |
| MEM-A10 | kept; no importer | `a_protect_on_a_leased_block` |
| MEM-A11 / A33 | kept by our answers / SILENT kept equal | `the_query_is_equal_before_during_after` (host answer) |
| MEM-A12 / A13 / A16 / A22 / A24 | kept by own registry; a page-mapping copy naming it refused, counted (SILENT) | `a_page_list_never_resolves_into_the_section_heap` |
| MEM-A29 / A30 | never leased | `contract_ld_12` |
| CP-A1 / GX-A17 | unproven | `the_flag_word_of_a_held_list_lies_in_a_leased_block` (wait for an unsent plan = hang) |
| CP-A2 / CP-A7 / GX-A4 / GX-A10 | kept | `contract_gx_10` |
| CP-A14 / CP-A20 | leave first | `a_cpu_run_copy_from_a_leased_block` |
| **WT-A1** | **broken in our letter, kit SILENT: sign-off** | `a_held_store_needs_no_title_thread` (fence that needs the title = hang) |
| WT-A3 / A25 / A26 | kept / kept / SILENT (Bink imports a vectored handler) | `a_free_under_a_held_store_passes_it_on`, `contract_wt_26` |
| WT-A4 / A5 | duty met by the answers | as MEM-A11 |
| WT-A20 / A21 | kept for hooked; unproven K3 | `a_read_into_a_leased_block_succeeds` (no bar = 998); pending read across entry (no row) |
| WT-A22 | cannot name this heap | none |

No row is a contract kill. Open: WT-A1 sign-off, K3 hooks, LD-A7 (today's).

## B.10 Every P0 / P1, answered

| Finding | Answer, test |
|---|---|
| A-P0-1 | B.1 plan word, B.5.4. `a_title_byte_in_a_leased_block_sends_only_itself` (no hand-back: n dwords); `a_barred_plan_lands_exactly_its_own_changes` |
| A-P0-2 | B.3 pending. `a_whole_send_waits_for_the_stores_in_the_air` (no pending) |
| A-P0-3 | B.1 wants, B.2.2. `an_older_piece_never_ends_on_an_in_place_store` |
| A-P0-4 | B.3 notes. LD-A23's test |
| A-P0-5 | ledger, B.6. `every_opener_ends_the_lease_first` (each row left out once = a lost byte) |
| A-P0-6 | B.2 order. `no_store_lands_after_the_entry_compare` (compare before protect) |
| A-P1-1..3 | B.6, B.1 registry |
| A-P1-4 | B.5.1-3, commit window in B.1 |
| A-P1-5, 6, 9, 10 | CPUW + `fail()`; B.6 parse + transfer table; ledger; eligibility 1 |
| A-P1-7, 8 | B.4 |
| T1..T5 | A.6; B "dropped"; B one design; "likely main class" withdrawn to GUESS; B.9 |
| B-P0-1 / 2 / 3 | A.3 / A.4 / A.1 |
| B-P1-1..6 | A.1 void + A.7 time / A.2 / A.2 / A.4 / A.3 / A.7 |
| R2 P0-1 / P0-2 | A.2 / A.4, A.7 |
| R2 P1-1 | A.5.2, computed by S0 in eager mode | 
| R2 P1-2 | A.3 (by value), A.5.3 two forms; page watch only in the lower form |
| R2 P1-3 | -5.17 relabelled (unified_back 1 + keep 0, shop front, cap 256, ABAB x4, noise 1.20, mostly the preparing thread): accepted; thread and frame time apart: A.6; two parts rejected (section 0) |
| R2 P1-4 | A.5.4 measures N; section 1 |
| R2 P1-5 / P1-6 / P2 | A.6 / A.1 / A.7 |

---

# C. The card test on a 1.3 GB committed section (tests only)

**It must not run beside the user's game.** 1.34 GB commit, all of it locked as 21 parts open, seconds of card work. `tools\lock run --kind test`, no GAME-LOCK, no `victory*.exe` (checked at the start of each step), refuses below 3 GB free RAM; each step alone, `--ignored --exact --test-threads=1`; every dispatch under 100 ms; no atomics on title memory. Base: Z:`private.rs` `Alloc` / `open_part` with a `sec` variant, `condrace.rs` helpers. Run time GUESS 6-8 minutes; opening 21 parts about 0.3 s (14-16 ms each, MEASURED).

| Step | Must show | Control that must fail; expected error |
|---|---|---|
| S1 open | 21 of 21 parts on A, buffer placed, flags as in MAX-ZEROCOPY0, locked RAM = the parts | never-committed part: `0x80070057` |
| S2 protect V | all 20,400 blocks: read-only, read-write, no-access, read-write, with every part open: no error | the same on A inside a part: **87** |
| S3 stores | whole dwords through A under read-only V: every dword through V after the fence, 0 faults | verifier against a wrong seed: must report |
| S3b byte stores | R8 typed stores into the section beside CPU stores through V: 0 lost, 0 neighbour changed | whole-dword mode loses |
| S4 leave | 4 plans deep, 8 threads storing other bytes of stored dwords: fault, wait for sent, hand-back, lift: both sides' bytes there | (a) lift with no wait: loses; (b) V never protected: loses; (c) hand-back skipped: the H model sends n dwords, not 1 |
| S5 enter | 15 threads storing: protect, flush, compare, look again after 20 ms: 0 changes in 10,000 rounds | compare before protect: > 0. Without the flush: report only (0 does not clear it) |
| S6 pending transfer | overlapped unbuffered 32 MB read into V, then protect: changes after it are seen; with the table row entry is refused and 0 change | no row: > 0; `ReadFile` issued into read-only V: 998 |
| S7 orders | 200 rounds each, half under a running dispatch: unmap / remap V with parts open; heap released then A unmapped; device alive, bytes right | A unmapped under an open part: recorded, whatever it does (a silent detach is what the sentinel is for) |
| S8 free | decommit and release of V: expected 87; unmap: works; commit again + serial: an old pass writes nothing | serial check off: the old pass writes |
| S9 price | on V, **touched** pages, 0 / 4 / 15 threads reading and writing **the same** blocks: protect, lift, fault; 1 / 450 / 760 blocks; median, p99, max; flush cost | the untouched-page form beside it must be clearly cheaper, else section 1's reading is wrong |
| S10 sentinel | one dword per part, card writes, V reads, after open and after each remap | a part open over replaced pages: sentinel must miss |

Stop rules: `0x887A0005` / `0006` = stop the whole test, never repeat that step; any other code than the ones named = stop the step and print it.

---

# D. Verdicts

**A. S0: BUILD.** One commit: new `wccount.rs`, seams in `shadow.rs`, `land.rs`, `watch.rs`, `host.rs`, `texback.rs`, `texture.rs`, `perf.rs`, `lib.rs`; off = byte-identical. Independent review of the diff, MAX reads it, then the 256-list run. E1 is separate (started 06:31 at 32 lists; result not in when this was written).
Strongest argument against: compares on the preparing thread and the relay move the very lateness that is being studied (A.7's time rule voids the ms figures, not the byte split), and same-value title stores stay invisible, so lease ages and "never mixed" are upper bounds.

**B. R4-S: REFUTE AGAIN.** Not dead by contract: every P0 / P1 has a text answer and a named failing test; MEM-A9 and MEM-A11 are keepable and no title call seen meets them; WT-A1 is kit-SILENT and needs the user's words. Not dead by cost: E1, W and the lease ages are unmeasured.
Strongest argument against: a lease ends at the title's first store, for the run, and that store stalls a title thread for the depth of the sent queue (GUESS 20-50 ms at 256 lists); the title's own allocator reuses this heap without a call, so the set erodes over a drive; against that stands a relay saving whose ceiling was put at about 2.8 ms of wall (R5 CHECK, arithmetic) on a thread that waits 8.4 ms a frame, and the write watch of 1.3 GB traded for guards at 64 KiB. **It becomes DEAD BY COST** if S0's kind estimate is under 2.0 ms in all scenes, or E1's CI does not reach -2.0 ms and the preparing-thread part of A.5.6 does not make up the difference. If it dies, the user's lateness question (stretch) goes to the told-early paths, not to a Windows limit.

## Sources, and what each gave
- **Code graph** (src-ondemand): callers and places of `merge_under_writes`, `same_as_reference`, `wc_card_only`, `others_hold`, `update_around`, `kernel_writing`, `came_back`, the openers, `keep_ahead`, `landed_beside`, `titlewrite::store`. `take_into` is no node (none exists in W either; the take functions are `take`, `take_now`, `take_landed(_in)`, `copy`, `copy_now`). Bodies read in W and Z.
- **Kit graph:** query page, its structure page, memory-manager page re-opened; a query about store latency gave only titles. Other rules rest on docs/contracts.
- **Notes graph:** pointed at KIT-MINE-2 2a (hidden section backing) and the store designs; nothing on lease waits beyond the refutes.
- **Exa** (search words only): Microsoft on the process write-buffer flush; Microsoft, a kernel specification and one measured post on freeing committed section pages. No promise found for a protect call.
- **Files read on this PC:** import directories of the title's 19 modules (inline script, removed); 902 guard lines of the world run; 36 run logs for the pending-read line; `protect.rs` and `condrace.rs` of 272ab80f4.
- **Not checked:** whether `VirtualQueryEx` / `XMemVirtualQuery` ever name the heap; `setvbuf` targets; the rows of 272ab80f4 and 0e3bb85b5; that every late write's target is known at the take (REV 2 "not settled" 2, still open); that every declare reaches the lease's wants; whether a single 1.3 GB view keeps the address rules of MEM-A7; E1; other drivers, Wine. Nothing was built or run; nobody has refuted this file.
