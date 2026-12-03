# ZEROCOPY-PRIVATE-CARD: private title memory opened in place, on the card (P1, 2026-12-01)

These are the card tests that the PRIVATE refute asked for before anything else (P1). They target the biggest single source of copy-back in the census (run 20261201-010836): the private write-combined heap in slot 1, at 0x948a00000, 1,277 MiB, which took 15.1 MB and 11.6 ms a frame. The title made no protect, free or decommit call into it in 183 s.

- **Code:** tests only; the layer is unchanged.
  - Branch `max/zerocopy-private`, from `max/zerocopy-gate` 85cd997bc.
  - Worktree `W\build-zerocopy-private`.
  - Files `crates/victory-gpu/src/host/inplace_land/private.rs` (new) and `mix.rs` (`Title` can now be private memory; two new tests).
- **Card and timing:** RTX 5080, Windows 11 26200, Ryzen 9 9950X3D, 31 GB RAM.
  - Every card run had 0 `victory.exe` before and after. The tests refuse to start beside one.
  - Each card test ran under `play-coolfox\BUILD-HOLD`.
  - Other agents may have used the card between my holds, so all timings are rough. Timing rows that were far apart between repeats are given as a range.
- **Labels:** MEASURED is ours, by these tests; everything in the tables is MEASURED. KIT is GDKX 10.0.26100.9661, paraphrased. DESIGN and GUESS label the consequences.

## The allocation modelled

- **MEASURED (code, `victory-hle` `xmem.rs`):** `XMemVirtualAlloc` makes the title's GPU-visible private heaps as follows:
  - **The call:** one `VirtualAlloc2` with `MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH` (xmem.rs:180-189).
  - **Protection:** `protect & 0x1ff`, so the title's 0x2404 becomes `PAGE_READWRITE`. The write-combine bit 0x400 and the GPU bits are dropped (`HOST_PROTECTION`, xmem.rs:98-101, 153).
  - **Address:** address requirements of 4 GiB to 2^37 - 1, with 2 MiB alignment when 2 MiB pages are asked for (122-149).
- **The tests use this exact call, `Alloc` in private.rs.** The size is 0x4FD00000 = 1,277 MiB, the census's 0x948a00000 to 0x998700000.
- **The variants:**
  - "ww+wc": with `PAGE_WRITECOMBINE`, which is what the title asked for;
  - "rw": without the write watch;
  - "wc": without the write watch, with write-combine.
- **Parts:** each part is `OpenExistingHeapFromAddress1` at the title's own address, plus one buffer placed over it, as `inplace::place_part` does.

## Row 1: what opens (MEASURED)

### 1.1 Each variant at 1,277 MiB, cut in 64 MiB parts (20 parts; the last is 61 MiB)

The CPU wrote every page before the opens, so the working set did not grow at the opens (+0 to +1 MB).

| variant | allocation | 64 MiB parts open at once | open + place ms per part, median (min-max), all 20 | whole allocation as one more part (`...Address1`), beside the 20 | whole allocation by its base (`OpenExistingHeapFromAddress`), beside | a 64 MiB part over two open parts | what the heap reports | parts closed, then released |
|---|---|---|---|---|---|---|---|---|
| ww (the host's today) | yes, protection 0x4 | **20 of 20** | 4.5 (2.4-13.4), 116 | ok, 70 ms | ok, 69 ms (flags 0x621: write-watch bit set) | ok, 14 ms | custom, **CPU pages write-back**, L0 | 29 ms; 61 ms |
| ww+wc | **yes, protection 0x404** (write watch and write-combine together are allowed) | **20 of 20** | 9.3 (5.1-17.2), 190 | ok, 181 ms | ok, 178 ms (0x621) | ok, 14 ms | custom, **CPU pages write-combine**, L0 | 21 ms; 75 ms |
| rw | yes, 0x4 | 20 of 20 | 7.0 (2.7-13.8), 144 | ok, 56 ms | ok, 51 ms (0x421) | ok, 10 ms | write-back | 20 ms; 35 ms |
| wc | yes, 0x404 | 20 of 20 | 12.0 (5.3-19.5), 227 | ok, 176 ms | ok, 179 ms (0x421) | ok, 13 ms | write-combine | 19 ms; 33 ms |

- The heap takes its CPU page property from the pages: write-combined memory gives a write-combine custom heap.
- Overlapping heaps open: one byte can lie in a 64 MiB part, the whole-allocation part and the base heap at once.

### 1.2 Parts that start or end inside the allocation; alignment (host's variant)

| part (offset, length) | open | buffer placed | the card's byte 0 is |
|---|---|---|---|
| 0, 64 KiB | ok | ok | the title's byte at the part's address |
| 4 KiB, 64 KiB | ok | **refused 0x80070057** | - |
| 32 KiB, 32 KiB | ok | **refused 0x80070057** | - |
| 60 KiB, 8 KiB (across a 64 KiB edge) | ok | **refused 0x80070057** | - |
| 100 MiB + 4 KiB, 64 MiB | ok | **refused 0x80070057** | - |
| 64 KiB, **4 KiB** | ok | ok (heap 4 KiB) | the part's address |
| 64 KiB, **68 KiB** | ok | ok (heap 68 KiB) | the part's address |
| 1 MiB, 1 MiB | ok | ok | the part's address |
| 2 MiB - 64 KiB, 128 KiB (across a 2 MiB edge) | ok | ok | the part's address |
| 700 MiB, 2 MiB | ok | ok | the part's address |
| last 64 KiB (ends at the end) | ok | ok | the part's address |
| last 64 KiB + 64 KiB past the end | **refused 0x80070057** | - | - |
| last 64 KiB + 4 KiB past the end | **refused 0x80070057** | - | - |

- The start must be 64 KiB aligned. An unaligned start opens a heap, but no buffer can be placed in it.
- The length may be any multiple of 4 KiB.
- The part must lie inside the allocation.
- A part maps the title's own bytes from its first byte on.

### 1.3 How many parts open at once (host's variant, every page in use)

| parts | open at once | open + place ms per part, median | all | working set | closing all |
|---|---|---|---|---|---|
| 2 MiB over all 1,277 MiB | **638 of 638** | 4.16 | 2.7 s | +5 MB | 70 ms |
| 64 KiB over all 1,277 MiB | **20,432 of 20,432** | 2.84 | 77 s | +158 MB | 4.4 s |

- No limit was found: 20,432 heaps stood at once, and the last one still read the title's bytes.

### 1.4 What one open costs (host's variant, every page in use; 40 opens per row, 3 runs)

Each row opened the heap, placed the buffer, and closed both, timing the three apart.

| part | other parts open | open ms, median (90th), three runs | place ms, median | close ms, median |
|---|---|---|---|---|
| 64 KiB | 0 | 17.2 (22.4) / 18.2 (22.4) / 14.2 (22.9) | 0.02-0.03 | 0.14-0.15 |
| 2 MiB | 0 | 8.9 (18.9) / 12.2 (19.4) / 17.5 (22.0) | 0.02-0.03 | 0.16-0.21 |
| 64 MiB | 0 | 15.9 (22.7) / 15.4 (20.4) / 14.2 (22.5) | 0.03 | 0.89-0.96 |
| 64 KiB | 256 of 2 MiB | 14.4 (20.2) / 7.5 (13.4) / 8.9 (21.5) | 0.01-0.02 | 0.14-0.15 |
| 2 MiB | 256 of 2 MiB | 15.2 (22.3) / 7.4 (9.8) / 7.6 (9.3) | 0.01-0.03 | 0.14-0.16 |
| 64 MiB | 256 of 2 MiB | 17.2 (23.3) / 9.3 (15.7) / 9.7 (18.5) | 0.01-0.03 | 0.87-0.89 |

- An open costs milliseconds, and the size does not matter: 64 KiB costs the same as 64 MiB.
- The cost depends on what came before it:
  - opens back to back, with nothing closed between them, cost 2.8-4.5 ms median (tables 1.1 and 1.3);
  - opens that alternate with closes cost 7-18 ms median, up to 23 ms.
- The whole 1,277 MiB as one heap took 51-70 ms write-back and 176-181 ms write-combined.
- Placing the buffer and closing are cheap: 0.01-0.03 ms to place, 0.14-0.96 ms to close.

## Row 2: coherence on every part, both ways (MEASURED)

On each of the 20 parts of each variant (all 1,277 MiB), three checks ran:
- the CPU's bytes from before the open, read by the card;
- a fresh CPU store with the part open, read by the card;
- the card's shader stores (one 32-bit store per dword), read by the CPU.

The card reads by a copy of the whole part; the CPU reads by memcpy.

| variant | dwords wrong: before the open, CPU to card | CPU stores with the part open, CPU to card | card stores, card to CPU | card copy out of the part | CPU read of the card's bytes |
|---|---|---|---|---|---|
| ww | 0 | 0 | 0 | 25.3 GB/s | 8.75 GB/s |
| ww+wc | 0 | 0 | 0 | 25.1 GB/s | 0.46 GB/s |
| rw | 0 | 0 | 0 | 25.3 GB/s | 9.04 GB/s |
| wc | 0 | 0 | 0 | 25.5 GB/s | 0.46 GB/s |

That is 0 wrong of 4 × 1,277 MiB on each side.

## Row 3: the write watch with parts open (MEASURED; 3 runs, the same answers)

Host's variant and ww+wc, 1,277 MiB, all 20 parts of 64 MiB open.

| question | ww (host's) | ww+wc |
|---|---|---|
| asking memory that is not watched | refused, error 87 | - |
| fresh allocation: pages named | 0 | 0 |
| every page written: named | 326,912 of 326,912 | 326,912 of 326,912 |
| **pages named by opening the 20 parts alone (no store)** | **326,912, all of them** | **326,912** |
| one at a time: a 64 MiB part closed | 0 | 0 |
| one at a time: a 2 MiB part opened | **512, all inside it** | 512, all inside |
| one at a time: that part closed | 0 | 0 |
| one at a time: the whole allocation opened by its base | 326,912 | 326,912 |
| CPU stores into 4,096 random pages with parts open | **named 4,096, missed 0, named not written 0** | 4,096 / 0 / 0 |
| card shader stores into 256 pages | **named 0**; the CPU reads the card's bytes in 256 of 256 | 0; 256 of 256 |
| CPU stores into those 256 pages afterwards | named 256, exactly those | 256, exactly those |
| `ResetWriteWatch` after 4,096 stores | returns 0; then 0 named | 0; 0 named |
| first CPU store into a page after a reset (16,384 pages, median of 5), no part open | 384-417 ns, against **7-10 ns** without a reset | 451-631 ns against 7-10 ns |
| the same with the parts open | 439-471 ns against 16-20 ns | 509-521 ns against 14-15 ns |
| asking all 1,277 MiB with reset, idle, no part open: nothing written / 4,096 pages written | 0.60-0.61 / 0.82-0.84 ms | 0.60-0.81 / 0.81-2.06 ms |
| the same with the parts open | 0.60-0.63 / 0.83-0.85 ms | **0.63-1.26 / 0.89-1.54 ms** |
| the same, 16 threads storing elsewhere, no part open | 0.67-0.71 / 4.9-5.6 ms | 0.66-1.77 / 5.1-6.8 ms |
| the same, 16 threads busy, parts open | 0.65-0.68 / 4.7-5.5 ms | 1.41-1.60 / 6.0-7.2 ms |

Reading of the timing rows:
- An asking over clean memory costs about 0.47 µs a MB, parts or not.
- With busy cores, each written page costs about 1.0-1.2 µs to reset: (5.5 - 0.7 ms) / 4,096.
- In one run of three, the write-combined variant's idle asking with parts open did not double: 0.63 ms against 1.25 ms in the other two.

## Row 4: every call that protects or changes the backing of a page inside an open part (MEASURED)

**Setup.** Each call ran on a fresh 64 MiB allocation, made as the host makes the title's. One 2 MiB part was open from 16 MiB, and the page under test was at 17 MiB.

**What was looked at, after the call and again after its undo:**
- the whole part, CPU bytes against card bytes;
- a CPU store into the page, read by the card;
- a card store into the page, read by the CPU.

**Controls.** The same call ran on a page outside the part (at 40 MiB), and on the page after the part was closed.

**Device.** The device stayed fine in every row. **No call split the page**: wherever the CPU could look, CPU and card agreed.

| call | ww (host's): inside the open part | ww+wc: inside | outside the part / after the part closed | what CPU and card see afterwards |
|---|---|---|---|---|
| VirtualProtect read-only, then back | **refused, error 87** | **refused, 87** | taken / taken | unchanged, agree |
| VirtualProtect no-access, then back | **refused, 87** | **refused, 87** | taken / taken | agree |
| VirtualProtect read-write + PAGE_GUARD, then back | **refused, 87** | **refused, 87** | taken / taken | agree |
| VirtualProtect to the protection it has | taken | taken | taken / taken | agree |
| VirtualProtect plain read-write (no write-combine bit), then back | taken | taken (the page still reports 0x404) | taken / taken | agree |
| VirtualProtect read-write + write-combine, then back | taken (page still reports 0x4) | taken | taken / taken | agree |
| VirtualFree MEM_DECOMMIT, then commit again | **refused, 87** | **refused, 87** | taken / taken | agree |
| VirtualAlloc MEM_COMMIT over committed pages | taken | taken | taken / taken | agree |
| VirtualAlloc MEM_RESET, then MEM_RESET_UNDO | reset taken; **undo refused, error 170** | the same | taken, undo taken / taken, undo taken | agree; the bytes are kept |
| MEM_RESET, working set emptied, MEM_RESET_UNDO | reset taken (9 ms with the trim); undo refused, 170 | the same (3.5 ms) | taken / taken | agree; the bytes are kept |
| DiscardVirtualMemory | taken | **refused, 87** (also outside and after close: never on write-combined memory) | taken / taken (ww+wc: refused / refused) | agree; the bytes are kept |
| DiscardVirtualMemory, then working set emptied | taken | refused, 87 | the same | agree; the bytes are kept |
| OfferVirtualMemory, then ReclaimVirtualMemory | offer taken; **reclaim refused, 87**; the page stays readable and writable and agrees | offer refused, 87 (also outside and after close) | taken, reclaim taken / taken, taken | ww: the card kept its store; after the refused reclaim CPU and card agree |
| VirtualLock, then VirtualUnlock | taken | taken | taken / taken | agree |
| working set trimmed (SetProcessWorkingSetSize -1, EmptyWorkingSet) | taken (3.5-6.7 ms) | taken | - / taken | agree; the bytes are kept |
| VirtualFree MEM_RELEASE of the whole allocation | **refused, 87** | **refused, 87** | - / taken (4-5 ms) | agree |

- Calls take 2-10 µs; the trims and resets take ms.
- Error 87 is ERROR_INVALID_PARAMETER and 170 is ERROR_BUSY.
- Two runs gave the same verdict in every row. The second run added the plain read-write row.
- A protection that changes only the cache bit is taken, but the page keeps its cache mode: 0x4 stays 0x4, and 0x404 stays 0x404.

## Row 5: the store pass of mix.rs on such parts (MEASURED)

### 5.1 Race: the split stores while CPU threads store the neighbouring dwords

**Setup:**
- The store is `mix.rs` `race_parts`: G2, one store dispatch per run of each 64-byte line, binding (b), the slot table.
- The title memory is 16 pieces of 64 KiB scattered over 8 parts of 2 MiB, from 640 MiB of a 1,277 MiB private allocation. Each part is a heap at the title's own address.
- Three CPU threads store all the while at the same addresses:
  - plain 32-bit stores into the dwords beside the pass's;
  - stores into lines of their own;
  - 8-bit stores into the bytes of the dwords changed only in part.

| memory | layout | landings | CPU stores | undone | owned dwords missing | left unstored | counts = layout | wall s | pass GPU ms a landing | CPU stores a second |
|---|---|---|---|---|---|---|---|---|---|---|
| ww (host's) | 8-run lines | 5,000 | 1,203,601,408 | **0 / 0 / 0** | **0** | 0 | yes | 6.5 | 0.217 | 185 M |
| ww+wc | 8-run lines | 5,000 | 989,528,064 | **0 / 0 / 0** | **0** | 0 | yes | 70.6 | 0.215 | 14 M |
| ww+wc | 2-run lines | 2,000 | 517,300,224 | **0 / 0 / 0** | **0** | 0 | yes | 37.8 | 0.087 | 14 M |

- In all: **1.20 billion CPU stores into write-back parts and 1.51 billion into write-combined parts, 0 undone, 0 missing.**
- The CPU threads are 13 times slower on write-combined memory. Each of them reads its last value before every store, and those reads are uncached.
- The pass takes the same card time on both: 0.215 against 0.217 ms a landing.

### 5.2 Bus: ns a line into each kind of title memory

**Setup:** 32 parts of 2 MiB (64 MiB), all 1,024 pieces listed, binding (b). GPU ms is the median of 20 landings; the ns figure is per listed line of 64 bytes (1,048,576 lines).

**Checks:** every row stored right, left every other dword untouched, and counted as the layout says.

| title memory | 1 run, one pass | 2 runs, one pass | 2 runs, G2 | **8 runs, one pass** | **8 runs, G2** |
|---|---|---|---|---|---|
| committed section (today's rig) | 2.76 ms, 2.6 ns | 34.7 ms (22.0-51.6), 33.1 ns | 5.62 ms, 5.4 ns | **362 ms, 346 ns** | **20.3 ms, 19.4 ns** |
| private ww (host's), heap at the title's address | 2.68 ms, 2.6 ns | 26.8 ms (21.2-42.1), 25.5 ns | 5.59 ms, 5.3 ns | **430 ms (393-468), 410 ns** | **20.7 ms, 19.8 ns** |
| private ww+wc, heap at the title's address | 2.78 ms, 2.6 ns | 21.6 ms, 20.6 ns | 5.57 ms, 5.3 ns | **356 ms (338-414), 339 ns** | **19.7 ms, 18.8 ns** |

- The THEIRS claim (pull request #10, on another card) was 217 ns a line into write-back memory against 19.5-21 ns into write-combined memory, for one pass over 8-run lines.
- **That claim does not hold on this card for private memory made write-combined and opened in place.**
  - The one pass over 8-run lines costs 339 ns write-combined against 410 ns write-back. That is a 17 % difference, and the write-back figure also varies by 17 % (393-468).
  - G2 costs 18.8-19.8 ns on all three kinds of memory.
- Private memory at the title's address costs what the section costs, in every row the design uses.

## Row 6: CPU reads of the allocation (MEASURED)

**What was measured:** 32 memcpys of 1 MiB out, at offsets spread over the 1,277 MiB, plus 4,096 single 4-byte reads, one a page, spread.

| variant | 1 MiB memcpy out, no part open: MB/s median (min-max) | with 20 parts open | single 4-byte read, no part / parts |
|---|---|---|---|
| ww (host's) | 39,347 (4,333-47,233) | 51,150 (6,164-57,932) | 21 / 16 ns |
| ww+wc | **599 (549-604)** | **595 (538-600)** | **117 / 118 ns** |
| rw | 39,794 (6,818-43,330) | 33,186 (6,201-41,121) | 22 / 24 ns |
| wc | **585 (552-592)** | **580 (535-592)** | **122 / 120 ns** |

- **Write-back:** the numbers are partly cache-warm, because the pages had just been written. The minimum, 4-7 GB/s, is the cold figure.
- **Card-written data:** the CPU reads it at 8.8-9.0 GB/s write-back and 0.46 GB/s write-combined (row 2).
- **Parts:** an open part changes neither rate.

## What it means for the design

### Which variant to open

- **Open the host's allocation as it is made today:** watched, read-write, write-back. MEASURED:
  - it opens in any 64 KiB-aligned part, any number of parts at once;
  - it is coherent both ways on every byte;
  - its write watch stays exact.
- **Write-combine is not needed for any of that.**
  - What it would change: the heap becomes a write-combine heap, which the card side handles the same (row 2).
  - What it would cost: every CPU read of the heap gets about 65 times slower (600 MB/s against 40 GB/s; 118 ns against 16-22 ns a read).
  - That cost includes our own readers. Copy-up of slot 1 reads about 21 MB a frame out of this heap (census), which is about 35 ms at 0.6 GB/s.
- **KIT:** on the console the title's own CPU reads of this heap are uncached and slow too. A write-combined mapping is therefore faithful for the title.
  - DESIGN: it is affordable only once none of our CPU readers touches the heap.
- **The store pass is not cheaper into write-combined memory** (row 5.2). The one pass over 8-run lines is 339 ns against 410 ns a line; G2 is 18.8 against 19.8 ns. The THEIRS 217 against about 20 ns was not reproduced.
- **Variants that cannot be used:** `DiscardVirtualMemory` and `OfferVirtualMemory` are refused on write-combined memory everywhere, with or without parts. That is harmless for the title (KIT: neither call is in the kit documentation), but a write-combined variant cannot use them for our own housekeeping.

### Which calls must close a part first

- **Refused with error 87 while a part covers the page, and taken once the part is closed (MEASURED, card and driver):**
  - VirtualProtect to read-only, no-access or with PAGE_GUARD (any tightening);
  - VirtualFree decommit;
  - VirtualFree release of the allocation.
- The hook of PRIVATE P2 item 5 must close the parts that overlap the range before these calls. Only those parts: a page outside an open part takes every call.
- **Taken with the part open, and harmless:** no split, CPU and card agree, the device is fine. The hook may pass these through:
  - VirtualProtect to the protection the page already has. After the GPU bits are stripped, that is the usual case of a title protect that changes GPU bits only;
  - commit over committed pages (KIT: the title may do this, xmemvirtualalloc Remarks);
  - VirtualLock and VirtualUnlock;
  - a working-set trim;
  - MEM_RESET;
  - DiscardVirtualMemory (write-back);
  - OfferVirtualMemory (write-back).
- **Taken but failing the title afterwards (title-visible errors):**
  - MEM_RESET_UNDO after a MEM_RESET in a part fails with 170;
  - ReclaimVirtualMemory after an offer in a part fails with 87.
  - KIT: none of these calls appears in the kit documentation (no hit for MEM_RESET, DiscardVirtualMemory, OfferVirtualMemory, VirtualLock, SetProcessWorkingSetSize or EmptyWorkingSet). GUESS: the title does not use them. An import scan settles it.
- **On Windows no call produced a silent split.** The page stays the same physical page while a part is open, because the part locks it.
  - The danger is a refused call, not stale bytes. This confirms PRIVATE §0 point 2 for this card and driver, and widens it from three calls to sixteen.
  - The refute's GUESS that reset or discard "can come back as a new page" did not happen: the bytes were kept even after the working set was emptied.

### Whether the write watch survives

- **Yes, exactly** (MEASURED, both write-back and write-combined):
  - CPU stores into 4,096 pages are named 4,096, with 0 missed and 0 extra;
  - the card's stores are never named (0 of 256 pages);
  - resets work.
- **New: opening a part names every page of it.** Opening a 2 MiB part names exactly its 512 pages; opening all 20 parts named all 326,912 pages. Closing a part names nothing.
  - DESIGN consequence: an open counts as a write of the whole part, so the next asking refreshes it once (2 MiB a part).
  - Two rules follow:
    1. Never close and reopen a part per frame: each reopen costs a whole-part refresh on top of the 3-4 ms open.
    2. Do not reset the watch right after an open to hide it: a title store between the open and that reset would be lost.
  - With parts that stay open (the census saw no title call into the heap in 183 s), it is a one-time cost.
- **Parts do not change the asking cost on the host's variant** (0.60-0.63 ms over 1,277 MiB idle).
  - The first CPU store into a page after a reset costs about 0.4-0.5 µs, against 0.01-0.02 µs without one, parts or not.
  - That cost already exists today and is not added by parts.

### Whether a write-combined mapping is worth it

**No (MEASURED).** On this card it buys nothing and costs a lot.

What it buys:
- **The store pass:** G2 is 18.8 ns a line write-combined against 19.8 write-back, which is within the noise.
- **The race:** 0 undone either way.
- **Coherence and the write watch:** the same either way.

What it costs:
- **CPU reads 65 times slower:** 0.6 against 40 GB/s, and 118 against 16-22 ns a single read.
- **Store-after-read loops of our own about 13 times slower.**
- **Opens about 2.5 times slower:** 176-181 ms against 51-70 ms for the whole heap.
- **The asking with parts open up to twice as long:** 0.63-1.26 against 0.60-0.63 ms idle.
- **Calls refused:** DiscardVirtualMemory and OfferVirtualMemory are refused everywhere.

The only argument for it is faithfulness to the title's own uncached reads. The kit says nothing that makes faster CPU reads visible to the title. So keep the host's write-back mapping.

### Other consequences (DESIGN, from the measurements)

- **Open rarely, off the submitting thread, in few large parts.**
  - An open costs 3-18 ms whatever its size: 20 × 64 MiB parts take 0.12-0.23 s, and 638 × 2 MiB parts take 2.7 s. The whole heap as one part takes 51-70 ms.
  - The design's 2 MiB parts (ZEROCOPY-GAP §P9, the slot table packs `slot << 21`) therefore cost about 32 times what a 64 MiB part costs per byte opened.
  - Either the slot encoding takes larger parts, or the record carries the part's address (binding (c), measured equal to (b) in ZEROCOPY-GAP).
  - THEIRS' 0.15-0.19 ms a MiB does not describe this driver: here the cost is per open, not per MiB.
- **A part closed for a title call costs a reopen of at least 7 ms, plus one whole-part refresh** (row 3: an open names every page).
  - With the census's 0 calls in 183 s, PRIVATE refute P0-1's rule fits: close the heap's parts once and bar the heap.
- **Locked memory:** the parts lock what they cover. Opening the whole 1,277 MiB heap keeps 1.3 GB resident (31 GB RAM here).
  - With pages already in use the working set did not grow. A count of how much of slot 1 is resident in a game was not made.
- **Error 87 is the only failure mode seen on Windows:** no device removal, no silent split.
  - A missed hook costs the title a failed call, as the PRIVATE design said. It never costs stale bytes on the card.

## How to run

- **Commits:** eda8b7e31 and e06b6e31a on `max/zerocopy-private`. Not pushed.
- **Where:** in `W\build-zerocopy-private`, one at a time.
- **Conditions:** take BUILD-HOLD first, with no `victory.exe` running. Each card test refuses to start beside one.

```text
cargo test -p victory-gpu --lib host::inplace_land::private::card_private_open_parts -- --ignored --nocapture --test-threads=1   (rows 1, 2, 6; about 2.5 min with the 64 KiB-part count; VICTORY_PRIVATE_SMALL=0 skips it)
cargo test -p victory-gpu --lib host::inplace_land::private::card_private_open_cost -- --ignored --nocapture --test-threads=1    (row 1.4; 5 s)
cargo test -p victory-gpu --lib host::inplace_land::private::card_private_watch -- --ignored --nocapture --test-threads=1        (row 3; 5 s)
cargo test -p victory-gpu --lib host::inplace_land::private::card_private_calls -- --ignored --nocapture --test-threads=1        (row 4; 9 s)
cargo test -p victory-gpu --lib host::inplace_land::mix::card_private_parts_race -- --ignored --nocapture --test-threads=1       (row 5.1; about 2 min; VICTORY_PRIVATE_RACE_STORES, VICTORY_GATE_LANDINGS)
cargo test -p victory-gpu --lib host::inplace_land::mix::card_private_parts_bus -- --ignored --nocapture --test-threads=1        (row 5.2; 50 s)
cargo test -p victory-gpu --lib host::inplace_land::private::the_private_rig -- --nocapture                                       (no card)
```

- **Raw output:** `W\ZEROCOPY-PRIVATE-CARD-logs\`. The files are open1, watch1-2, calls1-2, race1, bus1 and cost1-2. The lines that carry the results start with ROW.

## What was not run, and why

- **Under Wine / Proton (PRIVATE T7, the testers' detached part):** not run, because this PC runs Windows only. Everything above is Windows with this driver.
- **The gate's TEST 1 race (`gate.rs`) over private parts:** only the mix race (row 5) ran. It is the same race logic with G2 over 8 parts.
- **The title's own call pattern into class A** (which calls, how often, with which flags): not a card question. That is the census (none in 183 s) plus an import scan, which was not done here.
- **`VirtualProtectEx`, `VirtualAllocEx`, `VirtualFreeEx`, `VirtualAlloc2` on a page inside a part:** not run. GUESS: they enter the same kernel paths as the calls tested.
- **A protect call over a range that straddles a part's edge:** not run.
- **Decommit or release after a part is closed, then a reopen at the same address** (PRIVATE T5, R-P5): partly run. The calls are taken after close, but no part was reopened over the recommitted page and checked.
- **Open cost under a running game:** not measured. The open and close times here are from an idle card, single thread.
  - Why one open costs 3-18 ms whatever its size is not known.
- **The section-backed mix tests** (`card_parts_bus`, `card_mix_bus`, `card_parts_race`) were not run again after `Title` changed.
  - The section rows of 5.2 did go through the changed code.
- **How much of slot 1 the title keeps resident in a game** (what a whole-heap part would lock): not measured.
