# READCOUNT-1: who reads the write-combined private heap on the CPU (Opus, 2026-12-01, documents only)

Nothing built, run or posted. Kit 10.0.26100.9661 (rules by id from docs\contracts, own words). Tree: W\build-wcnb 4d97b1b0d; paths below are `crates\...` in it, `gpu` = crates\victory-gpu\src, `hle` = crates\victory-hle\src\modules.
Labels: KIT, MEASURED (our logs / tests), DERIVED (arithmetic on MEASURED), CODE (read in build-wcnb), EXA, THEIRS, DESIGN, GUESS.
**NOT REFUTED YET** (CONDUCTOR step 3). Heap = slot 1: one private allocation of 0x4fd00000 = 1,277 MiB, 326,912 pages of 4 KiB, 20,432 blocks of 64 KiB, committed whole, write-watched, one address a page (MEASURED, board 1784; CARD tests).

## 0. Verdict: BUILD THE COUNT (and its host tests first)

A read census without touching protections is possible, with named blind spots: take sampled pages out of the working set, see which come back and who brought them back. It decides only the READ question. It cannot, by itself, make the idea live: five other killers stand (section 8).

| # | What was known before any design | Label |
|---|---|---|
| F1 | 11-28: 71 code sites, 5,089 title reads of skipped write-combined pages, all in this allocation, in 75 blocks of 64 KiB (file bvh-runs\attr-learned-6.txt) | MEASURED (board 877, 881; one scene, 125 ms frames) |
| F2 | Those 75 blocks lie in **8 of 639** chunks of 2 MiB. At most 16 runs of blocks that leave them out cover 99.6 % of the addresses and 525 of 526 blocks of the file's written list (one block is in both lists). The board says 515 written blocks, the file 526: not explained | DERIVED (my script over the file) |
| F3 | F1 was **blind exactly where it matters**: it could not arm blocks under a write guard (board 883), so reads of memory the title also writes were not seen. Same for the 11-29 census: 0-1 % then 2 % of pages armed; it crashed twice (board 919, 923) | MEASURED |
| F4 | First user of a landed 4 KiB page (11-28, old build): overwritten by the card 22 %, **our own host reads 70 %**, title writes 7 % (so about 1 % is left for everything else, title reads among it) | MEASURED (board 746), remainder DERIVED |
| F5 | THEIRS (5080, RT): title reads 3-4 and writes 5-16 landed pages a frame of 7,500-9,500 watched; leaving 2 untouched low ranges still broke shadows | THEIRS (board 1798-1800) |
| F6 | The process takes **41,000-52,000 page faults a second** in play anyway (4 logs); 28,000-34,000 of them re-faults of pages Windows itself trimmed (older runs, MAX-MEMORY-1) | DERIVED, MEASURED |
| F7 | Physical memory free in play: 414-2,942 MB (same logs). WCNB-CONTRACT S1's "stop below 2 GB" would stop most runs | MEASURED |
| F8 | The working set alone cannot tell a read from a write; the write watch names written pages exactly, also after a working-set trim (our test, K32EmptyWorkingSet, no writer thread) | MEASURED |

F6 matters twice: the trim we add is what Windows already does to this process all the time, so its correctness is not new; and the fault log we want to use is a busy one.

**Prices.** CPU reads of a GPU_UPLOAD mapping: 13.3 MiB/s = 294 us for a whole 4 KiB page (MEASURED, UMA-1 5); about 1 us for one load (THEIRS). 10 MB/s THEIRS. Budget for the whole moved set: **0.5 ms a frame = 1.7 whole pages, or about 500 single loads** (DESIGN, as UMA-1 R2).

## 1. Contract map

KIT question 1: the title may read write-combined memory the card wrote; reads are legal, slow and return the bytes (MEM-A26, LD-A11). A title thread's access has no fault of its own and waits for nothing (WT-A1). The kit has no statement on host residency, host faults that the OS serves itself, or on which pages a host keeps resident (SILENT: own line below). On the console, 64 KB and 2 MB allocations get their memory inside the call (MEM-A1) and the memory manager trims only what it can rebuild (kit page cited in MAX-LANDFREE-1), so a trim has no console counterpart and can only cost time.

| Rule | The COUNT | Moving the heap later (what the count must feed) | Test (must fail) |
|---|---|---|---|
| WT-A1 no fault, no wait | KEPT as seen by the title: the OS serves the soft fault, no exception. Time only | better than today (no guards), but a read costs 1 us-294 us | HT4; stop bars 7.2 |
| WT-A3 true faults reach the title | KEPT: no handler, no protection | GPU_UPLOAD: OPEN | HT1 (planted no-access page still faults, once) |
| WT-A4 / MEM-A10 / A11 query and protect answers | KEPT: VirtualQuery unchanged by a trim (our test, protection kept) | **BROKEN**: protect and write-watch calls fail 87, query shows 0x404 / private of the driver | HT1 |
| MEM-A1 / A6 / A9 backing, contents, decommit | KEPT: bytes unchanged; a trimmed page may be written to the page file | OPEN (the driver owns the memory; title made no such call in 183 s, MEASURED) | HT1 byte compare |
| MEM-A8 / A25 cache mode fixed at reserve, write-combined type | KEPT (host mapping stays write-back as today; hle xmem.rs:98-101 drops the bit) | closer to the console than today for the CPU (write-combined), far slower | none |
| MEM-A26 / LD-A11 reads return the bytes | KEPT | KEPT in value, price in section 9. This row is why the count exists | CT2, K1 |
| LD-A1 one copy; LD-A16 title's bytes survive | KEPT: no byte moves | nearer the console (one copy); title and card in one page need nothing from us | HT1 under writers |
| LD-A2 / A3 told = visible | KEPT | OPEN: told-early paths (GX-A21, GX-A12) become worse, not better | not this count |
| CP-A25 every store before the submit is read | KEPT: the write watch must lose nothing to the trim | **OPEN, see section 8 (2)**: the card reads at execution; legal only if no tell comes early (CP-A2 note) | HT1 (8 writers) |
| CP-A7 title drains its write combining | SILENT to us; counted: title's fences not needed for the count | the title's own barrier then really matters | none |
| CP-A20 GPU copies we run on the CPU | KEPT, counted as our reads | must become card copies | C4 |
| LD-A8 uncached labels, LD-A21 query results | not in this heap's class; counted if seen | same | C4 |
| LD-A27 kernel reads SILENT, WT-A20 / A21 kernel writes | KEPT: a kernel access to a trimmed page is served (EXA: kernel reads make it resident too) | a kernel read of device memory: slow or refused, UNPROVEN | CT3 |
| WT-A22 page-number writes | cannot name this heap (MEM-A12 / A13) | same | none |
| WT-A26 / MEM-A33 handler order, what a title can learn of backing | SILENT; nothing new: no handler, no changed query answer. XMemGetWorkingSetStatistics is computed by us (hle xmem.rs:2506), not from the working set (CODE) | SILENT, sign-off | a unit test: the struct is byte-equal before / after a trim |
| **(no rule)** residency of title memory on a PC | **SILENT.** Not a licence: it changes time only; counted (hard faults), bars in 7.2 | - | K5 |

Stricter than the contract, ours: the count may take time only within 7.2; no protection call, ever, on title memory.

## 2. What is judged already (not re-proposed)

Read probe by no-access pages (11-28, crash 070559, 125 ms frames), attr_skip by learned blocks (closed, board 883), uma_census with no-access arming (crashed twice, parked), GUARD pages for rows 2 of ZEROCOPY-IDEAS (kernel calls into a guard page fail = the title gets a short read; excluded by this brief), first-reader count on max/first-reader (in progress: it answers "who reads a page after OUR landing, by our own copies"; it has no way to see a title load, so it is the sibling of C4, not of C1-C3; **share its tags, do not build C4 twice**), WCNB-CONTRACT S1 (the seed of this: same trick, less detail).

## 3. How a read is separated from a write

State of one armed page p: TRIM at t0 by `VirtualUnlock` (EXA: on an unlocked range it removes the pages from the working set and returns FALSE with error 158 = success for us; the contents stay). Before it, `GetWriteWatch(flags 0)` on the block (no reset: nothing of the game's own asking is eaten); p is taken only if its bit is **clear**. After it, `QueryWorkingSetEx` must say not resident, else p was touched inside the gap and is dropped.

At a poll (every 20 ms, and at once when the fault log names p):
- not resident: p armed on.
- resident: **touched**. Write bit set, or named by any asking of the game since t0 (hook on every answer of `kernel_written`): **written (W)**. Neither: **read only (R)**. If an asking overlapped the look (begin / end counters), decided one poll later.
- Fault log record for p (`GetWsChangesEx`: PC, address, thread): origin by PC; for W the first access is decoded at PC: plain load first (R-then-W), store, or read-modify-write / locked (**counted as R**).
- no record for p (lost, or kernel path): origin **unknown = counted as a title read** in every bar (upper bound).

| Who | Told by |
|---|---|
| title | PC in no module of ours or Windows, or thread is a title thread and PC in a runtime DLL (memcpy: whole-page price) |
| ours | PC in our image; inside the safecopy assembly (gpu safecopy.rs `victory_safe_copy`, one PC range) the site comes from C4's thread tag |
| kernel | PC in the kernel range, or no record and no exact counter of ours moved |
| card | never: the card does not go through our page tables at this stage (no part open: `VICTORY_INPLACE_LAND` unset is a void rule) |

**Guard faults are no help here**: they cover section views; this heap has none, the write watch is the writer's record (CODE watch.rs:677).

## 4. Counter list and hook points

Switch `VICTORY_READ_COUNT` (launch only): unset / 0 = no thread, no table, one relaxed load per hook, byte-identical (test: 0 calls of VirtualUnlock / GetWsChangesEx / SetProcessInformation counted by a shim). `1` = count. Live sub-switch `read_count_arm` (0 / 1) for the paired cost measurement: 0 stops arming, hooks stay. New module `gpu\readcount.rs` (about 700 lines + tests).

| Id | Counter | Hook (file:line in 4d97b1b0d) |
|---|---|---|
| H0 | heap found: exactly one write-combined private reservation >= 1 GiB, else VOID | gpu wcnoback.rs:51 `title_memory_write_combined` (from hle xmem.rs:248); drop at wcnoback.rs:61 (from xmem.rs:2581) and watch.rs:6243 `title_memory_freed` |
| H1 | any protect / decommit / free into the heap: VOID from there | hle xmem.rs:2579; watch.rs:6243 |
| C1 | page samples: trims, not-resident confirmed, touched by (title R, title W, title R-then-W, title RMW / locked, ours, kernel, unknown), armed time per page (competing risks: read rate = reads first / armed time) | own thread (below) |
| C2 | per touching **code address**: count, R / W / RMW, size class of the instruction, runtime memcpy or not, 128 bytes of code after the PC (for the offline store-then-load look) | own thread, from `GetWsChangesEx` |
| C3 | per 64 KiB block and 2 MiB chunk: C1's classes, pages written (title / ours / card landing), first and last time seen | own thread; landing pages: gpu land.rs:687 `piece` -> 751 (title range per piece); written: every `Some(pages)` of `kernel_written` at watch.rs 1097, 1402, 1483, 1511 (or inside it beside `wtaudit::watch_written`) |
| C4 | **our own CPU reads of the heap, exact**: bytes, calls, per kind, per frame | gpu host.rs:15061 `read` (under 14859 `copy_mapped`, 14990 `read_into`), safecopy.rs:181 `merge`, :251 `differ`, :289 `put_changed`, :340 `copy` (address filter on the title side, thread-local kind tag) |
| | kinds that **vanish** if the pages move | take / refresh: shadow.rs:6633 `take_landed_in`, 6723 `take_now`, 6801 `copy_now`, 5957 `merge_under_writes`; landing: land.rs:687, shadow.rs:5379 `copy_back_with`, 7189 `card_merge_relay` |
| | kinds that must be **converted** | texture staging / detile (texture.rs 495, 1042-1052, 1410, 1476, 1541, **1585 raw slice**, 1622, 1771), descriptor mirror (descriptor.rs:569), indirect / draw constants (draw.rs 3321, 3330, 4654, 4712, 5498, 6453; indirect.rs:2440), by-address arena (memory.rs 476, 581, 607, 695), CPU-run copies and fills (host.rs:13258 `run_deferred`, 13297, 13325, 14701), placed steps (place.rs:243; card_steps.rs 335, 1652, 1718), list.rs:2457, FETCH_CHECK (torn.rs:30) |
| | DirectStorage memory source (plain loads of ours) | hle dstorage.rs:2181 (borrowed slice, read later by the decoder), 2291 |
| C4x | **completeness check of C4**: fault-log records with PC in our image but outside safecopy and outside the listed sites: PCs printed, must be explained or C4 is not exact | own thread |
| C5 | kernel reads: `WriteFile` has no export in hle files.rs (the title's call goes straight to Windows); sends hle net.rs:456, 492 (pointer ranges); DirectStorage writes into the heap hle dstorage.rs:2349, file reads files.rs 696, 734 (writes: they end an armed page as W, by us tagged kernel) | as listed; the rest shows as kernel / unknown in C1 |
| C6 | known-read set: the 75 blocks of attr-learned-6 (offsets from the start), armed in every round (boost), own line | own thread |
| C7 | best coverage: **M16** = share of the written MB (title + card, page-MB a frame) inside at most 16 runs of 64 KiB blocks, chosen on odd passes and scored on even passes; printed at grain 4 KiB, 64 KiB, 2 MiB, 16 runs | at each 20 s line and at the end |
| C8 | price: upper (294 us a touched-read page, 1 us a single load only where C2 proves a scalar), lower (1 us a first touch) for the M16 set, ms a frame, with a 95 % upper bound | end line |
| C9 | cost: own thread ms, VirtualUnlock calls / ns, faults brought back, **lost records**, hard faults of the process (NtQuerySystemInformation), physical free | 5 s line |
| R1 (rider, no bar) | title rewrites a block while a flight that named it is in the air: per block last reading submission (store at the span list of each asking), compared at the asking that names the page | watch.rs:852 / 1069 callers; upper bound, bindings name whole buffers |

**Thread.** One, TIME_CRITICAL, on a core the title does not own (`crate::cores`): 1 ms loop: `GetWsChangesEx`, 20 ms: resident look, 500 ms: new round. No lock of the game is waited for (try-lock only; misses counted). The hooks write to fixed rings (lossy, counted).

**Sampling.** Round = 64 blocks of the rotating permutation (4 MiB) at free < 1.5 GB, 256 blocks (16 MiB, 1.25 % of the heap) at free >= 1.5 GB, plus C6's 75 blocks. Rounds of 500 ms at random phase (a fixed phase against the frame would always find the same first toucher). After a first touch by ours or by a store: re-arm that page at once (chase, up to 4 times a round, at most 4,000 brought-back faults a second in total): this is what lets a title load after our landing or after a store be seen. Second stream: 16 landed 4 KiB pages a frame, hashed, trimmed at the end of `piece` on the relay thread **before** the tell (land.rs:751), so the window "told -> next landing" starts with a clean page.

**Data sets the run must not have open:** `VICTORY_AUTO_TRIM=0`, `VICTORY_COMMITTED_QUERY=0` (texture.rs:1902 takes "not resident" for a slow path and its one-byte read would count as our read: harmless for correctness, noisy), memory map off.

## 5. Controls

**Host tests first, no game, no card (about 1 day; the gate for any game run):**
- HT1 `VirtualUnlock` on 64 KiB pieces of MEM_WRITE_WATCH memory with 8 writer threads, 10^7 writes, 2,000 rounds, with askings (RESET) on another thread in parallel: every written page is named by exactly one asking or is still set; bytes equal a reference; VirtualQuery equal before / during / after; a planted no-access page still raises once. Control that must fail: the same test with the asking's answer discarded must report lost pages (shows the oracle sees losses). **A lost write = the count is NOT COUNTABLE by this route.** (Extends autotrim.rs:181, which empties the whole set and has no writers.)
- HT2 neighbours: read one page of a trimmed 64 KiB block; the other 15 must stay out. If not: grain is the block, said on every line.
- HT3 residency after a kernel touch: `WriteFile` (cached and unbuffered), `ReadProcessMemory`, a socket send, from trimmed pages: each must show as touched; note for each whether the fault log names it (GUESS: pinned paths are not logged: EXA old source logs in the trap path only). This decides what "unknown" means.
- HT4 cost: VirtualUnlock 64 KiB, the soft fault, QueryWorkingSetEx of 4,096 entries, GetWriteWatch flags 0, GetWsChangesEx at 50,000 faults a second with a 1 ms poll: lost records (EXA: buffer size undocumented; the old source has one fixed array, its size about 8 KiB FROM MEMORY, not in the excerpt I read; lost count reported in the last record). Pass: lost <= 5 %.
- HT5 decode: the planted accesses below are classed right (table of 40 instruction forms, incl. rep movs, non-temporal and streaming loads, locked, masked vector stores = unknown = R).

**In the game, planted (a test thread with its own write-watched 64 KiB pieces beside the heap, never title memory; same trims and looks):**
| Control | Must show |
|---|---|
| K1 positive: thread reads set P (64 pages) by one 8-byte load every round | >= 99 % touched, R, PC = ours, right page numbers |
| K1b: same by memcpy, and by a kernel WriteFile from set Q | R by memcpy; touched / kernel or unknown |
| K2 set N never touched | 0 |
| **K3 must fail: the same build with the trim call left out** (`read_count_arm=0` for the planted sets) | K1 = 0 reads; if K1 still fires, the counter reports residency noise and everything is void |
| K4 writer only: `mov [m],x` | W, never R |
| K4b RMW: `lock xadd` and `add [m],1` | R (RMW) |
| K4c **store then load, 100 ns apart**, then 1 ms apart, then 50 ms apart | 100 ns: shown as W only (blind, printed as the known miss rate); 50 ms: R-then-W / chase must see it >= 80 % |
| K5 (hard faults): 64 trimmed pages, memory pressure made by the count's own committed 512 MB, only in a separate host test | hard-fault line fires |
| K6 the thread tag: a listed host read (`read_into` over P) | C4 equals the bytes to the byte; a copy of `read_into`'s body without the tag shows up in C4x |
| **K7 in-heap positive: C6, the 75 blocks known read** | >= 1 of them shows a title read in each spot. If none: scene or offsets moved: the verdict cannot be LIVE |

The run is void (no verdict) when: K1 < 99 %, K2 > 0, K3 fails to go to 0, lost records > 10 %, unknown > 30 % of touches, or H0 / H1.

## 6. Blind spots, each with its control or its bound

| # | Blind | What bounds it |
|---|---|---|
| B1 | A load that comes right after a store of the same page (store, then read back, within microseconds) | K4c gives the miss rate; C2's code bytes are disassembled offline: loads through the same base within 64 instructions of a storing PC; what stays unproven -> the later write-combined price run (9.4) |
| B2 | Our own reader or the landing touches first and hides the title | chase + the pre-tell stream; pages where we are first in > 80 % of rounds are "unknown", counted read |
| B3 | Reads by our helper threads are not title reads | exact C4 + C4x; they count for the killer "our reads <= 1 MB a frame", not for the title bar |
| B4 | Kernel paths that pin pages before our trim (overlapped file reads / DirectStorage in flight) read by physical address: no fault | issue-time ranges C5; outstanding pieces end the armed page as "unknown"; a source range in the heap is listed by name |
| B5 | Address outside the working-set view: large pages, locked pages | the trim does not evict them: they read "resident, not trimmed" = not armed, listed; title cannot lock (no VirtualLock import, MEASURED string scan) |
| B6 | Speculative loads and prefetch of a trimmed page: no fault, no read counted; on device memory they cost nothing either | none needed |
| B7 | Rare bursts: in 360 s at 1.25 % duty a burst that touches k blocks once is caught with 1 - 0.9875^k: 16 blocks 18 %, 100 blocks 72 % | rule of three on the average only; **a burst bar cannot be proven by this count**; more minutes or the standing set (only if free >= 4 GB) |
| B8 | Scenes not visited (menus, cutscene, save, photo mode, weather change): no claim | spot list 7.1; the moved set stays a list that can be taken back per segment |
| B9 | Windows trims pages itself (28-34k re-faults a second): an armed page may be out already; "touched" may be a re-fault of a page we did not trim | both count as the same event: first touch of a page that was not resident; that is what the rate is built on |
| B10 | Two pages of one page table, AMD page coalescing: a fault may bring nothing else, HT2 says | HT2 |
| B11 | A trim drops TLB entries: title sees nothing, timing only | 7.2 |
| B12 | Address-space layout: the 75 blocks' offsets may move between runs | K7 |

## 7. Run plan

**Config:** release s, 32 lists, copy-all (`UNIFIED_BACK=0`, `WC_NO_BACK` unset, `LAND_ON_DEMAND` unset), **`VICTORY_LAZY_LAND=0`** (1 holds pages no-access, so touches become our own access violations and the wait is lazy's; it also voids S0, board 1995), `STORE_BESIDE=0`, `COPY_BESIDE=0`, `INPLACE_LAND` unset, `AUTO_TRIM=0`, no diagnostics, no `READER_PROBE`. `FETCH_CHECK` as shipped (1) but tagged. Copied save, recorder on, GAME-LOCK, reviewer read the diff first. The count's frame time is **not** a baseline; only the in-run on / off pair is used for cost.

**7.1 Spots and minutes (one run, about 16 min incl. load; two runs if a bar is near):**
1. Shop front 5 min: 30 s off / 60 s on, four times (cost pair) + 60 s on.
2. Drive, player on foot first, 3 min (streaming, the title's own allocator reuses memory: new blocks).
3. Heavy spot (-2058.00, -5257.83, 5.99), 4 min.
4. If it fits: menu in / out and one cutscene skip, 2 min.
Answer lines: every 20 s; final lines at spot change. Stop as soon as C7 / C8 / the voids are stable for 3 lines at a spot. Nothing is judged by eye; a picture fault ends the run.

**7.2 Stop and cost bars (fixed now; no second tuning):**
- on minus off > 1.0 ms or > 3 % at matched draws: rates void for that spot, counts (never-read) stay usable if K1 / K2 hold;
- on minus off > 3 ms, a visible hitch, or the process' hard faults > 20 a second over the off phase: stop arming;
- physical free < 800 MB: no new rounds (pause); < 500 MB: run ends;
- lost records > 10 %, or the count thread > 25 % of a core: stop.

**7.3 The single number: M16** (C7) = the share of written MB (title-written pages + pages our landings changed, per frame, whole heap) that lies in at most 16 runs of 64 KiB blocks with the C8 upper price, at 95 %, <= 0.5 ms a frame in total. Worst of spots 1 and 3 counts; spot 2 must not fall under half of it.

| M16 | Verdict |
|---|---|
| >= 80 % | reads do not kill it; go to 9.4 and section 8 (independent refute first) |
| 50-80 % | PARK: not enough ms left (section 9) |
| < 50 %, or the upper price above 0.5 ms with the set at its best | **DEAD BY READS** |
| K7 silent, or B1 miss rate > 20 % | no verdict LIVE; only DEAD can be given |

Also printed, no bar: our converted-kind reads (C4) MB a frame; must be <= 1 MB a frame for the build to be worth a thought (ZEROCOPY-IDEAS killer 4).

## 8. Killers the count does NOT answer (so M16 alone never says build)

1. **Change detection** (ZEROCOPY-IDEAS 3.4 killer 1): nothing can watch writes in a GPU_UPLOAD mapping; textures, descriptor mirror and second holders that watch the heap need a trigger. The count gives C4's bytes by kind, no mechanism.
2. **Card reads at execution** while the title may be told early (GX-A21, frame origin; the old stretch): CP-A25 needs honest tells; the title rewrites while flights are in the air. R1 is an upper bound only; ZEROCOPY-IDEAS K1c lag count owed.
3. **The calls that fail (87) on a driver mapping**: VirtualProtect, GetWriteWatch, commit / decommit, query shape (MEM-A9, A10, A11). Title made none into this allocation in 183 s (MEASURED); the kit offers the title a write-watch reset call (kit graph: the page name; not read further): check imports.
4. **Steering**: 16 heaps into holes, 2 of 2 only when created inside the window, 80 ms each (MEASURED), residency up to 1.3 GB of card memory, fallback to PC memory if card memory is short (EXA spec text).
5. **Locked instructions by the title into such memory**: cross-bus atomic not defined (EXA: not visible to the bus); counted by C2 as RMW. One RMW site in the moved set = not movable.

## 9. Milliseconds (GUESS, and what it would not remove)

**9.1 What the heap costs today.** Asking: 1,806-1,871 MiB walked a frame, 3.3-3.5 ms thread, 1.9 ms of it on the submit thread (MEASURED, board 1790, 07:15). Takes: 21 MB named of 49.1 MB refreshed, 9.6 ms helper time in all: about 4 ms helper thread time here (DERIVED; our own landings are in it). Copy back: 15.1 MB, 11.6 ms relay thread (MEASURED, count run). Frame: the store-in-place ceiling e1 = **-0.35 ms, CI [-1.10, +0.40]** at 256 lists, noise floor 0.75 (MEASURED; 32 lists void); the -5.17 ms class skip (whole write-combined class incl. section memory) bounds from above what dropping the declares too could give; 59 % of it would be about 3 ms (GUESS, an upper bound).

**9.2 Frame gain (GUESS).** Scale: the asking part by address moved, the takes and landings by written MB moved, all times 0.7 for the parts that do not go (askings of neighbours, steps, lists).
| M16 really moved | Frame ms saved, low / middle / high | Basis |
|---|---|---|
| 50 % | 0.2 / 0.9 / 2 | half of submit asking (1 ms) + part of copy back; the store cost below already taken |
| 80 % | 0.5 / 1.6 / 3.5 | |
| 95 % | 0.7 / 2.0 / 4.5 | |
Against it: the title's stores go over the bus write-combined: write rate 11-25 GB/s (THEIRS 11.4, MEASURED 25.5) for perhaps 4-6 MB of title-written pages a frame (S0's 908 page-events = 3.7 MB, MEASURED) = 0.2-0.5 ms of title-thread time, more where scattered (strided writes 0.5x THEIRS). Middle of the table is under the noise floor for 50 %: that is why 50 % is not a pass.

**9.3 What it would not remove.** The section memory: 41 % of copy-back bytes and 10.4 ms relay thread (MEASURED), the guard machinery 7.5-8.7 ms thread a frame, the guard-read 21-23 MB, window staging of section memory, steps 7-8 MB; the told-early waits; textures' detile from the heap; the 174 MiB section heap; any page the title reads (F1's 75 blocks plus what the count finds). "Zero copy" is still not reached.

**9.4 The stage after a pass (its own OK, not this run):** give the heap the cache mode the title asked (PAGE_WRITECOMBINE, MEM-A8 / A25; MEASURED reads 365-370 MB/s, about 27 times faster than the card mapping's). Host test first: does Windows take PAGE_WRITECOMBINE with MEM_WRITE_WATCH at all (UNPROVEN)? Run only when our own reads are converted, else our 21 MB a frame at 370 MB/s swamp it (57 ms). It is the only check that sees B1 (store-then-load 364-395 ns, MEASURED). Once any of it is on the card: a capture tool's PCIe read requests to BAR1 (EXA) is the final truth counter.

## 10. Cost estimate of the count per frame (GUESS from units marked)

At 30 fps, 16 MiB rounds: trims 512 calls/s x 5-20 us = 0.1-0.35 ms a frame of the count's own thread; brought-back faults capped 4,000/s x 1-3 us = 0.13-0.4 ms a frame of victims' thread time (8-10 % more than today's 41-52k a second, MEASURED base); resident look 4,096 entries x 50/s = 10-40 ms/s on the own thread (0.4-1.3 ms a frame); GetWriteWatch flags 0 1,024 calls/s x 2-14 us = 2-14 ms/s; fault log poll 1 ms = 10-30 ms/s plus a process-wide spin lock taken at every fault (**not measurable on paper**: HT4); landing trims 16 a frame x 5-20 us = 0.1-0.3 ms relay; hooks 5 ns x 15,000 = 0.1 ms thread. Frame: expected 0.3-0.8 ms, bar 1.0 (7.2). Memory: rings and tables 8 MB, no big arena.

## 11. Build and order

1. HT1-HT5 (host tests, 1 Sonnet agent, no game). **HT1 loses a write, or HT4 loses > 5 % of the records, or HT3 kernel touches stay invisible to the resident bit: NOT COUNTABLE, stop.**
2. Share the read tags with max/first-reader (C4); build readcount.rs on 4d97b1b0d, 600-700 lines, one commit, off = byte-identical.
3. Independent refute of THIS text (two Sonnet, different lenses, conductor step 3), then review of the diff, MAX reads it, run.
Effort: about 2-3 agent days; runs 1-2.

## 12. Strongest reasons against building it

- The frame prize after the E1 ceiling is small (middle 1-2 ms GUESS) and the count costs days; a pass only opens killers 1-5. The route dies later, probably on 1 (no change detection) or 2 (early tells).
- The 7 % / 1 % figures of F4 are old, other scene. THEIRS F5 (3-4 pages read a frame) is already 2x the 0.5 ms budget if whole pages: the moved set will be shaped by those reads.
- B1 (store then load) and B7 (bursts) cannot be closed by this count; the price run 9.4 can, at real cost.
- It does not reach the section memory, where the larger guard costs are.

## 13. Sources and what each gave; not checked

- **Code graph (src-ondemand):** callers of `kernel_written` (ask_run, ask_rest, writes_with), `read_into` (42 connections: texture, descriptor, draw, indirect, book, texback, titlewrite), `copy_mapped` (35), `merge` (land `piece_at`, ondemand `read_merge`), `land_range` callers (`read`, `write_mapped`, `kernel_writing`). Its line numbers are another tree: all hooks above were re-found in build-wcnb by grep. It does not know the raw slices (texture.rs:1585, dstorage.rs:2181 / 2291): found by grep.
- **Kit graph:** the memory-coherence section of the first-family access whitepaper (the types, the drain duties; same as in the contracts); searches for atomics on write-combined memory, working-set statistics and memory-source reads returned titles only, no rule. All rules above come from docs\contracts. No text of the kit is here.
- **Exa (generic words only):** VirtualUnlock on unlocked pages removes them from the working set and returns ERROR_NOT_LOCKED; Windows docs for working set, transition and dirty pages; GetWsChangesEx / WsWatch (one buffer per process, lost count, concurrent queries refused; EX record has PC, address, thread); an old kernel source of the watch buffer (fixed array, spin lock); write-watch bits captured at working-set removal (reverse-engineering note); residency as a read detector incl. kernel reads (trap-page write-ups, anti-cheat discussion); page-fault ETW events need the kernel logger: administrators or Performance Log Users, so **not usable here**; GPU upload heaps: reads guaranteed to work and extremely slow, fall back to PC memory when card memory is short, capture tool metric for PCIe reads of BAR1; atomics over the bus not visible to devices.
- **Notes graph:** board 746, ZEROCOPY-IDEAS row 2, LAND_READS lines. **Logs and grep:** boards 877-883, 919-925, 1774-1811, 1995-2005, 07:12-07:44; MAX-WCNOBACK-1, MAX-LANDFREE-1, WCNB-CONTRACT S1, ZEROCOPY-WC, ZEROCOPY-POMXARK, UMA-1, COPYUP-SECTION-1 (its C0 is MEASURED DEAD: its own question, not this one).
- **Not checked:** lost-record rate at 50k faults a second; what Windows 11 26200 logs for kernel-mode faults; whether neighbours come back; whether PAGE_WRITECOMBINE and the write watch combine; the title's import table beyond the string scan; whether the 75 blocks keep their offsets; frame effect of anything; other cards.
