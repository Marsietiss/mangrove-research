# STORE-BESIDE-REVIEW-1: VICTORY_STORE_BESIDE and VICTORY_COPY_BESIDE before any run (Opus, independent, 2026-12-01)

Read-only: no code, cargo, game or post. Tree: build-wcnb `crates\victory-gpu\src` (4d97b1b0d; `titlewrite.rs` and `titlewrite\decode.rs` are byte-identical in build-ffast). Kit 10.0.26100.9661, rules by id of docs\contracts, own words.
Labels: MEASURED (our logs), CODE, KIT, THEIRS, GUESS. "Told" = the next asking answers "written".

## 0. Verdicts

| Switch | Verdict | Why |
|---|---|---|
| **STORE_BESIDE** | **FIX FIRST** (P0-1, P0-2, then P1-1, P1-2), count alongside (C0 needs no code) | the one that is worth one run |
| **COPY_BESIDE** | **FIX FIRST; no run of its own** (second bit of the STORE run only) | THEIRS about 0 alone; on an RTX 5080 its "full" path was slower on the guards' lock |

The refusal rule and the emulation are sound: I found no store that is duplicated, and none left undone except by the same-value rule. What is wrong is **who is told** (P0-1), **a store that is dropped on purpose** (P0-2) and **when it is told** (P1-1).

## 1. What each switch does (CODE)

Origin: upstream f19e55b8b (2026-11-25); the "leave out what changes nothing" part is a separate later commit, 83a1bcf5b. In our tree since the initial import 75e590bac, only touched since by bae0aa673 (on-demand line, another branch). MAX-PORTS-1 does not list it: nobody of ours ported or reviewed it.

| | STORE_BESIDE | COPY_BESIDE |
|---|---|---|
| Takes over | a write fault of any code but our safe copies on a block with the PROTECTED bit (watch.rs 6565), before the guards' lock, before `title_raise` | the title's imported memcpy / memmove / memset (hle host.rs 85), also our own descriptor copy (`titlewrite::put`, descriptor.rs 1739) |
| Thread | the faulting thread, inside the vectored handler | the calling thread, no handler |
| Where it stores | our own writable view of the section (`inplace::beside_page`); the title view stays read-only | same, 64 KiB block by block |
| Tells | after the bytes: BESIDE bit set at all views, then PUBLISHED cleared (`put_beside` 1917). The next asking takes the bit and answers "block written", whole 64 KiB; no protection call | same |
| Limits | 4 stores a block and taking (weight 8 of 32), learned dense code sites refused, same-value ones 32 | 32 pieces, then `opened_for_writing` |
| Refuses (opens as today) | any form not decoded; block crossing; locked and unaligned; page in over 8 views, or no section view; a mapping change under way (any of 16 stripes, or only a busy stripe mutex) | source and target meeting in a 64 KiB block; same page / mapping rules |
| Memory | section views only. Private heap (the 1.34 GB, kernel write watch, LAZY_LAND pages) is never PROTECTED, so never taken over | same |

Ordering against others:
- **Write watch:** disjoint memory. **Landings:** the merge goes by card change (now against held), not by guard bits (land.rs `piece`), and is noted at its own number; a BESIDE told later gets a higher number, so a landing's echo note does not swallow it. K9 of COPYUP-SECTION-1 answered for copies: the only landing-side reader of guard bits is `written_since_taken` (FILL_TITLE, not set in our launchers): there a beside store reads as "not written" = waits, the safe side.
- **LAZY_LAND=1:** private memory only. A COPY source may be an inaccessible lazy page: it faults inside our copy while a mapping permit is held; the lazy handler waits only for slot locks whose holders wait for nothing. No deadlock found.
- **Kernel / DirectStorage:** their blocks are opened and not PROTECTED, so refused; a write by page number through our view is not affected.
- **Remap / unmap:** the page is looked up after the mapping permit is taken, so a page swapped between fault and store gets the store where a retry would put it. Unmapped = refused, today's path.
- **Card storing in place / held blocks:** not on this line. On the on-demand line `put_beside` must land the held block first (bae0aa673 does, with a test); **never carry the switch to an exe that holds view pages without that hook**.

## 2. Findings

### P0-1 A beside write does not tell the texture pass (both switches, every mode played)
Our launchers set `VICTORY_GUARD_TELLS_TEXTURES=1`. The only two callers of `tell_textures` (graph and tree) are the handler after an opening and `opened_for_writing`. `titlewrite::store` returns before the first; `in_pieces` Done never reaches the second.
Sequence: the pass guards a picked texture's block; the title stores new texels beside; nothing is due; the old picture stays until a fingerprint look (watch.rs 1998: median 18, up to 14,690 frames).
MEASURED how much hangs on it: run 20261201-072054 (ceil2 e1-32 exe, 32 lists, about 457 s): 3,524,586 title writes told, 6,875,863 of 6,899,110 addresses under texture views, 573,720 slots made due. Upstream has no such tell, so **THEIRS cannot show this**. Rules: CP-A25 (the submission reads an old texel), WT-A9.
Fix (about 5 lines): `put_beside` calls `tell_textures(block)` when `BESIDE.set` turned the bit from 0 to 1 at any view (an asking that takes the bit re-arms the tell), after the bits are set and the permit is dropped.
Must fail first: `a_title_store_beside_a_guard_tells_the_texture_pass_at_every_view` (copy of the test at watch.rs 9987 with `ON_IN_TEST`): today `TOLD` is empty.

### P0-2 A same-value store is dropped and not told (both): CP-A25 / LD-A1 broken wherever title memory is stale
`store`: equal bytes = skipped, RIP moved on, nothing told. `copied`, `set`: equal pieces left out.
- **WC_NO_BACK=2 (the 256-list mode played) and `fastcopy` (unified_back 1):** the card counts 0 -> 7, not copied back, title memory holds 0. The title stores 0 (or memset 0): T equals the store: dropped. The card keeps 7. Today the fault opens the block, the page goes up whole, the card gets 0. This is the class of `keep_stores 1` (board 1577: mesh group count 294 -> 14,786, broken picture; WCNB-CONTRACT 2.6, B7). Reachability MEASURED: today's played run (togg-on, 08:47) has 107 copies left on the card, **7 of them in views** (views = guarded memory). The rest are private memory, untouched by the switch. Whether the title resets a counter in those 7: not known.
- **Copy-all:** once the card write has been told, title memory holds the card's byte, so equal = no change on the console either: exact. Not exact where we tell too early (null-event give-up, LD-A7, known) or under a race that is the title's own (LD-A15 SILENT).
- The brief's question (S0's 66 % same-value): these are what today re-sends. Dropping them would remove most of S0's re-send by breaking CP-A25 there. **Part of any gain with the switch on in WC_NO_BACK=2 would be this bug**; an A/B in that mode would reward it.
Fix (about 6 lines): same-value may skip the write but is told: BESIDE set and PUBLISHED cleared for its views (weight 1), the guard stays. Plain skipping only if every mode is eager.
Must fail first: `a_counter_reset_beside_the_guard_reaches_a_copy_left_on_the_card` (view copy, `ub_left` / wcnb 3, store 0 over 0, card at 7, then take): today not sent; plus the memset form.
Aside, not this switch: `VICTORY_SAME_RECORDS` (on by default) already drops same-value descriptor copies in every build; same rule, card-written descriptors are not expected; should be counted once.

### P1-1 The bytes are visible before they are told (STORE)
`put` runs, then the bits. An opened block is told BEFORE the write can be seen. The tree's comment argues only for the storing thread.
- (a) Thread A stores x beside, is preempted before the bit. Thread B reads x (it is the flag, count or pointer both use), records and submits: PUBLISHED still set, BESIDE not: "nothing new"; the submission reads the old x although the store happened before the submit call.
- (b) Same, without synchronising on x: A stores 6, preempted; B stores the same 6: today's rule drops B's own store (P0-2), so B's submit misses **its own** store. The sites that `or` a flag bit are this shape (THEIRS list).
- Lost for one submission only (the bit then comes); the window is tens of ns, or a whole time slice if preempted. COPY: whole piece, but nobody may synchronise on memcpy bytes.
Fix (about 8 lines): a per-hash count of puts in flight, raised (locked) before the bytes, lowered after the bits; `published`, the early-out and the `known` word in `guard` treat a block with a put in flight as written without taking its bit. Setting the bit earlier instead does NOT work (an asker can take it before the bytes land).
Must fail first: `a_store_seen_by_another_thread_is_told_to_its_asking`: test hook between bytes and bits, second thread reads, asks: today `Some([])`.

### P1-2 An idle-priority title thread can be descheduled holding all 16 mapping permits (both)
`put_beside` takes every stripe, in the handler, outside `title_raise` (off in our launchers anyway). A queued remap then waits, later readers queue behind it (ticket lock), for as long as that thread waits for a processor: the freeze class of STREAM-HITCH-1. COPY holds them across up to 64 KiB plus page-ins of the source. Today's opening holds no mapping permit.
Fix: refuse (open as today) when the thread is below normal priority; COPY also when the piece exceeds 4 KiB. Must fail first: a low-priority thread paused inside `put`, a remap must be granted in 50 ms. Count the longest hold.

### P1-3 Blind counters
`Beside::Cannot` and the "dense site" refusal in `store` are counted nowhere; so is put_beside's reason. `full` and "not understood" are. Lean exes print none of it (diagnostics only). Without the missing ones, "few stores done" cannot be told from "permits busy". Fix: 4 counters.

### P1-4 STORE without COPY makes a fill dearer before it learns
The vector stores of the runtime's memcpy are decoded, so a cold fill faults up to 5 times where today it faults once, until its site is learned (4 full blocks; forgotten every 4,096 refusals). Cold code and scene changes pay. Count it (full / done); it is in the bar below.

### P2
- The 4 to 32 byte stores that are not 1 / 2 / 4 / 8 aligned go through a library copy with a run-time size: one move in practice, no promise. Use explicit unaligned 16 / 32 byte moves (an aligned 16-byte store is single-copy on these processors; a title may lean on it).
- `same()` reads the title address in the handler before the mapping permit: an unmapped page is a read fault nested in the handler, and the title's own handler sees a fault in our code (WT-A3 wording). Use a safe read.
- `learn` asks the environment and may start a thread inside a fault (once per site at 256).
- memmove between two addresses of one page: overlap judged by address only. The runtime itself has the same limit.
- A copy whose source truly faults unwinds through our frames with permits held; not tested.
- 32-byte stores rest on the saved upper halves of the context; no test.

## 3. The other sequences asked for

| Sequence | Result |
|---|---|
| store partly applied while a landing is in flight | one store instruction of ours; the landing's read-then-store of a dword can lose a neighbour byte as it does today with an open block: not worse (LD-A14, A15) |
| remap / free / reset mid-store | page looked up under the permit; stale BESIDE bits only cause an extra take. Decommit inside a section view is not possible for the host |
| reader between store and note | P1-1 |
| two threads, one dword | locked forms are locked on the same physical bytes (compare-exchange loop on our view): coherent with native ones. Non-locked read-modify-write: same race as native, window a little wider |
| fault in the middle | store runs on our always committed view; nothing half done: the instruction pointer moves only after Done; refused = untouched. A locked unaligned one is told for nothing, then opened |
| REP MOVS / STOS, adc, shifts, setcc, bts, cmpxchg8b/16b, masked and EVEX stores, gs / fs | not decoded: open, as today. Resume of REP unaffected |
| movnti, movntdq | done as ordinary stores: stronger order; the title's fence still comes (CP-A7) |
| lock-prefixed store as release | emulated with full order, in program order on the same thread; stores before it are done (and told) before it. Order is kept; only its telling is late (P1-1) |
| xchg / xadd / cmpxchg of the same value | never dropped (not asked) |
| 256 lists | nothing new; more submissions ask, so P1-1 and P0-2 have more chances |

## 4. Contract map

| Rule | Standing with the switch on |
|---|---|
| WT-A1 (no wait in a store) | better: no protection change, no guards' lock; but P1-2 |
| CP-A25 | BROKEN by P0-2 (stale modes) and P0-1; for one submission by P1-1; else kept |
| LD-A1, LD-A13 | as CP-A25 in stale modes; kept in copy-all |
| MEM-A16 / WT-A9 | kept (all views told, up to 8; more = refused) |
| MEM-A14, WT-A14 (SILENT) | kept (permit) |
| WT-A20, A22, A23 | kept |
| MEM-A28 / CP-A7 | kept |
| WT-A26 (SILENT) | unchanged: as with opening, a title's own read-only view would be written through |

## 5. Tests that exist, and what is missing
Exist: `what_the_title_puts_in_beside_a_guard_is_told`, `stores_and_copies_of_the_title_leave_the_guard`, the `no_write_is_lost_between_askers` family (views, resting, aliases, level 3, open unlocked: one write in three by `put_beside`), `stores_are_told_by_their_bytes`, `stores_do_what_the_processor_does`, `registers_are_read_and_written_as_by_the_processor`, `sites_that_fill_blocks_are_told_from_others`, `copies_that_meet_are_left_to_the_runtime`. Other branch: `warp_bytes_put_in_beside_a_held_block_are_not_landed_over`.
All are single-writer-asks-itself: none can see P1-1; none runs with the texture tell on; none has a copy whose card side is ahead. `stores_and_copies...` even asserts that a same-value store tells nothing, so **it pins P0-2 as right**.
Missing, each must fail today: the four named under P0-1, P0-2, P1-1, P1-2. Missing as plain cover: unknown form (rep movsb) into a guarded block is made and told; 9 views = refused and told; remap held = refused and told; 32-byte store with the upper half; 16-byte store read by a second thread (no tear); locked unaligned; two threads 10^6 locked adds, one beside and one native, exact sum; landing and beside store in one block at random, byte-exact against a model.

## 6. Count first, no change in behaviour
**C0, no code:** `VICTORY_FAULT_BOOK` on the ffast `victory.exe` (diagnostics: has both the book and the line; lean has neither), switches off, both spots. An offline script with the decoder's rules gives: share of faults of known forms, share in the runtime's memcpy, aliased share, sites, top blocks.
**Blind spot, say it:** once a block opens, its further stores do not fault, so the book cannot say how many blocks would hit the 4-store limit. Only a live run can (`full`).
**C1, about 60 lines, `VICTORY_BESIDE_COUNT=1` (launch only, after the P0 fixes are built):** at the same point in the handler decode, compare, try the permit and look up the page, then open as today. Counts: known / unknown form, same value (by copy kind: card side ahead or not), page in over 8 views, permit busy, block crossing, low-priority thread, would-be tell to a texture span, ns. Nothing stored, skipped or told.
Controls that must fire: planted rep movsb (unknown), same-value store (same), page shown 9 times (views), held remap (permit), texture-guarded block (tell). All zero with the planted thread off.
**Bar (both spots, 20 s medians):** takeable faults (known, in reach, permit free) >= 60 %; permit busy <= 5 %; memcpy share reported; cost <= 0.3 ms a frame. Under 40 % at either spot: stop. Same-value over card-ahead copies > 0 makes P0-2 live, not theory.

## 7. Is an A/B meaningful here
Yes, cheaply: both switches can be named in `VICTORY_AB=<s>,VICTORY_STORE_BESIDE,VICTORY_COPY_BESIDE` (diagnostics exe): four combinations turn inside one run, no second launch; COPY's import is bound if named.
- Time it can move (THREAD ms a frame, MEASURED ceilings in COPYUP-SECTION-1 F3): other views armed 2.6-2.9, opens 1.1-1.3 + notes 0.4-0.5, lock waits 2.2-2.7, opening waits 1.06: 7.4-8.5 in all, times the takeable share that stays under 4 stores. With 40-60 %: 3-5 thread ms minus the handler's work; the fault itself (dispatch) stays. The 64 KiB re-read stays.
- Frame: GUESS 0-1 ms. Title threads already wait 18 ms at presents. THEIRS: -2.1 (least squares) / -0.9 (pair mean) STORE, about 0 COPY (3090); -0.56 to -2.36 STORE (4060 Ti); fewer faults did not move their frame. MEASURED noise floor here 0.75-1.2 ms: a frame verdict below 1 ms cannot be had from one run.
- So: verdict on thread ms (arming, opens, lock waits: the printed lines) >= 2.5 and no worse frame (CI upper end <= +0.3); frame only as a bonus. Longest guards' lock and remap wait reported (freeze surface).
- Mode: **copy-all first** (WC_NO_BACK=0, 32 lists), after the fixes. Not in WC_NO_BACK=2 before P0-2 is fixed: that mode would reward the bug.
- Eye: one texture check (signs, clothing, streaming) with STORE on, since P0-1 is the likely visible one.
- COPY: against it on our card, THEIRS (RTX 5080, mstrmoos): opening blocks from copies waited 346 ms on the guards' lock over three frames; only the second bit of this run, no run of its own.

## 8. Order
1. C0 on the next diagnostics run (free). 2. P0-1 + P0-2 + counters of P1-3 (about 25 lines, one commit, tests first, behind the same switches). 3. P1-1, P1-2 (about 20 lines). 4. Independent review of the diff. 5. One in-run A/B in copy-all, stacked on another run. Stop after 1 if under 40 % takeable.

## 9. Sources
- Code graph (src-ondemand): callers of `put_beside`, `store`, `tell_textures`, `nothing_put` (that the texture tell has two callers came from it; a third tree showed the on-demand hook). Confirmed in build-wcnb.
- Kit graph: nothing on write tracking beyond the mapping call page; rules from docs\contracts. Notes graph: the two switch nodes and the titlewins / stretch notes, no verdict; history by grep (board 1133, 1335, 1336, 2022: never run by us; a launcher with both was made for scout-apply-7 (Play-exp-scoutapply7-quasi), no result found).
- Exa: not used (nothing open needs it). Logs read: proof run 072054, togg-on 084745, copyup 075750 env.
- **Not checked:** Windows' check of a moved instruction pointer under hardware shadow stacks; the title's import table for memcpy (how much of its copying is inline); the true rate of P1-1; which 7 view copies WC_NO_BACK=2 keeps; permit-busy rate; other cards. Nothing was run; P0-1's sequence is by code, its size by log.
