# ZEROCOPY-WC: write-combined destinations for the store pass, and PR #10 (2026-12-01, 01:40)

What was done: a test-only file `crates/victory-gpu/src/host/inplace_land/wc.rs` (4 `#[ignore]` tests), four helpers of `gate.rs` made `pub(super)`, one `#[cfg(test)] mod wc;` line, in worktree `W\build-pr10` on [Mangrove PR #10](https://github.com/Marsietiss/Mangrove/pull/10)'s head (by lxcky77). Commit: see §9. No game run, no push, no post, no merge. Nothing outside `cfg(test)` code changed.

Labels: MEASURED = printed by these tests on this PC. KIT = the kit's documentation (GDKX 10.0.26100.9661), page named, paraphrased. THEIRS = PR #10's text (RTX 4090 + i9-13900K). DESIGN = a proposal, not built. GUESS = my reading or an estimate, not tested.

## 1. Verdict

**No.** On this card and CPU (RTX 5080, driver 616.56, PCIe gen 5 x16; Ryzen 9 9950X3D; Windows 11 26200), a write-combined destination does **not** remove the gap cost. [MEASURED]

- One pass, 8 runs a line, 64 MiB: **320-322 ns a line write-combined, against 337-343 write-back** (0.94x). PR #10 saw 217 -> 19.5-21.5 ns (11x) on its 4090 [THEIRS]. That is not reproduced here.
- 3 runs: 85-88 ns against 112-114 (0.75x). 2 runs: 20.5-21.8 against 20.4-21.8 on private write-back memory (no change; today's section row was noisy, 28-32).
- The split (G2: one store dispatch per run, no barrier between, then the twin and counts) costs the same on every destination: 17.7-21.5 ns a line for 8 runs, 4.7-5.5 for 2 runs. It stays **about 17x cheaper than the one pass at 8 runs** whatever the pages' cache mode.
- So **the store rule does not change**: G2 with up to 8 store dispatches (ZEROCOPY-GAP "PARTS AND MIX", P9). Mapping anything write-combined buys at most 25 % on 3-run lines in one pass, and nothing once the split is used.

The table (64 MiB of card side, ns a 64-byte line, median of 20 landings; two invocations, first / second) [MEASURED]:

| destination | heap the driver reports | one pass: 1 run | 2 runs (0-3, 8-11) | 3 runs (0, 4, 8) | 8 runs (every other) | G2 split: 1 run | 2 runs | 3 runs | 8 runs | stores right |
|---|---|---|---|---|---|---|---|---|---|---|
| (1) section, our view default (today) | CUSTOM, WRITE_BACK, L0 | 2.56 / 2.55 | 28.08 / 32.26 | 114.15 / 112.32 | 342.07 / 338.43 | 2.88 / 2.88 | 5.26 / 5.25 | 7.57 / 7.58 | 19.25 / 19.88 | all |
| private memory, write-back (control) | CUSTOM, WRITE_BACK, L0 | 2.33 / 2.29 | 21.76 / 20.36 | 112.04 / 112.64 | 342.58 / 337.18 | 2.69 / 3.02 | 5.44 / 5.46 | 7.18 / 7.12 | 18.46 / 18.57 | all |
| (2) private, `VirtualAlloc(PAGE_READWRITE \| PAGE_WRITECOMBINE)`, opened in place | CUSTOM, **WRITE_COMBINE**, L0 | 2.50 / 2.25 | 21.79 / 20.52 | 84.70 / 84.55 | **319.43 / 319.84** | 2.56 / 2.57 | 4.75 / 4.73 | 6.88 / 6.89 | 17.68 / 18.48 | all |
| (3) section made `SEC_WRITECOMBINE` (every view WC), heap on our view | CUSTOM, **WRITE_COMBINE**, L0 | 2.46 / 2.86 | 20.52 / 20.63 | 84.95 / 87.56 | **322.42 / 321.16** | 2.82 / 3.06 | 5.15 / 5.15 | 7.38 / 7.43 | 18.78 / 21.49 | all |
| (4) ordinary section, our view mapped asking WC (Windows maps it cached, §3) | CUSTOM, **WRITE_COMBINE** | 2.49 / 2.47 | 20.52 / 20.97 | 85.16 / 87.17 | 322.40 / 330.97 | 2.85 / 2.80 | 5.17 / 5.18 | 7.42 / 7.31 | 18.71 / 18.83 | **NO: 8 and 7 of 16 rows read back stale** |
| committed custom heap WRITE_COMBINE L0 (the PR's M3 control) | CUSTOM, WRITE_COMBINE, L0 | 0.41 / 0.41 | 0.45 / 0.45 | 0.45 / 0.45 | 0.45 / 0.45 | 0.66 / 0.67 | 0.90 / 0.90 | 1.05 / 1.04 | 1.98 / 2.12 | all |

- 8 MiB agrees (§4).
- "Stores right" means every owned dword holds the last landing's value and every other dword still holds the 0xA5 sentinel, read through the title's view.
- The committed WRITE_COMBINE heap runs at 0.4 ns a line (156 GB/s), more than PCIe gen 5 x16 carries. So on this PC and driver it lies in the card's memory (GUESS: reached by the CPU through the resizable BAR). It is not a control for host memory here; the PR's M3 row (19.5 ns) was on its own machine [THEIRS].

What it means [MEASURED + GUESS]:
- The heaps opened on write-combined memory report WRITE_COMBINE, and in case (4) the GPU's stores did not snoop the CPU's caches (the cached view read stale bytes). So the GPU's writes into write-combined heaps here are non-snooped, and **the gap cost stays**. On this host the same-line cost is not from snooping. GUESS: the AMD host's I/O die orders partial-line writes to one line whatever their snoop attribute, where the PR's Intel host does not. Which side serializes is still not separated (ZEROCOPY-GAP §5); another host would tell.
- A one-run line costs 2.3-2.9 ns on every host-memory destination. Private memory is about 10 % cheaper than a section view (2.29-2.33 against 2.55-2.56 ns); the PR saw a larger surcharge for sections [THEIRS].

The risks, for anyone who would map title memory write-combined anyway:
1. **Conflicting cache modes: real, and it corrupts silently** [MEASURED]. Windows accepts `PAGE_WRITECOMBINE` on a view of an ordinary section but maps the pages cached (§3). `OpenExistingHeapFromAddress1` on that view still makes a WRITE_COMBINE heap. The GPU then writes around the CPU's caches, and the title's cached view reads the old bytes: 8 and 7 of 16 bus rows wrong in the two invocations, 8 MiB rows above all (a part that stays in the CPU's L3). Never open a heap on a view that asked a cache mode the section does not have.
2. **CPU read speed** [MEASURED, §5]. Through a write-combined view the CPU copies out at 0.37 GB/s, against 22-23 GB/s write-back (60x slower). A store followed by a load of the same dword costs 364-395 ns, against 55 ns. Writes run at 10 GB/s against 23. The title reads this memory, and so does the layer (refresh copies, the CPU merge of partial dwords, census and checks).
3. **What the title could observe** [KIT + DESIGN, §6]. The only legal write-combined way is a `SEC_WRITECOMBINE` section, so the title's own views go write-combined too. For its "garlic" pages that is what the console gives it (same CPU semantics, KIT). But the title's reads of those pages, and every host-side read, get 60x slower. One section backs all of the title's physical pages today (`xmem.rs:1012-1024`), and the title picks a page's cache mode only when it maps it (§6).

## 2. Setup [MEASURED]

- Card RTX 5080, driver 616.56, PCIe gen 5 x16; CPU Ryzen 9 9950X3D; Windows 11 26200. Debug test build of our crate (dependencies at opt 2), target dir `W\build-zerocopy-pub\target` (no other cargo used it: its lock was free).
- The store passes are the gate's one pass and gap.rs's G2 (`Way::SplitFree`), unchanged, through `gate::Gate` and `gap::Plan`; records written by the CPU; one heap per destination (64 MiB, `From::Part`, `inplace::place`), as in the gate.
- Destinations (`wc::Kind`): (1) SEC_COMMIT section, title's view and ours by `MapViewOfFile`, heap on ours; private WB; (2) private WC; (3) `SEC_COMMIT | SEC_WRITECOMBINE` section, heap on our view; (4) ordinary section, title's view by `MapViewOfFile` (and written first), ours by `MapViewOfFile3(PAGE_READWRITE | PAGE_WRITECOMBINE)`; committed custom heap WRITE_COMBINE L0 (`Map` for the CPU).
- Per row: the destination cleared to 0xA5 through the title's view, then a store fence; the twin set; 2 landings to warm up, then 20; GPU ms by timestamps around the dispatches (median); then every dword checked through the title's view, and with two views the dwords where they differ.
- Card rows ran under `play-coolfox\BUILD-HOLD` ("zerocopy WC tests (build-pr10): ..."), each with 0 victory.exe before and after (wrapper and `tasklist` inside the test). Bus invocations: 01:12:06-01:15:36 and 01:24:04-01:27:38; race 01:27:39-01:37:14. The wrapper waited out a user game run (00:24-01:08) and another agent's card hold before them.
- Raw output in the scratchpad `%USERPROFILE%\AppData\Local\Temp\claude\09d84db95e645f93\b1267631-3763-419f-9bce-5800fe627a14\scratchpad\`: `ways3.out`, `cpu1.out`, `bus1.out`, `bus2.out`, `race1.out`.

## 3. Windows: which calls give a write-combined view [MEASURED, `wc::ways_to_a_write_combined_view`, 16 MiB, no card]

The read rate (`copy_nonoverlapping` out of the view, median of 3) is the test of whether write-combining took effect, not what `VirtualQuery` says. An ordinary view reads at 20-26 GB/s; a view that is really write-combined reads at 0.47-0.49 GB/s.

| setup | call | result | VirtualQuery of the view | read rate |
|---|---|---|---|---|
| A: ordinary SEC_COMMIT section, title's view mapped and written | `MapViewOfFile3(PageProtection = PAGE_READWRITE \| PAGE_WRITECOMBINE)` | ok | 0x404 before any touch | **23.9 GB/s: cached** |
| A | `NtMapViewOfSection(Win32Protect = 0x404)` | STATUS_SUCCESS | 0x404 before any touch | **19.8 GB/s: cached** |
| A | `MapViewOfFile`, then `VirtualProtect(0x404)` | **refused, error 87** | 0x4 | 20.4 GB/s |
| A | placeholder (`VirtualAlloc2`) + `MapViewOfFile3(MEM_REPLACE_PLACEHOLDER, 0x404)`, the layer's way of mapping the title's pages | ok | 0x404 before any touch | **21.7 GB/s: cached** |
| A | `MapViewOfFile3` / `NtMapViewOfSection` with `PAGE_NOCACHE` (0x204) | ok | 0x204 before any touch | 21.5 / 22.8 GB/s: cached |
| A0: fresh SEC_COMMIT section, the FIRST view asks 0x404 and is written | `MapViewOfFile3(0x404)` | ok | after the write: **protect 0x4**, allocation protect 0x404 | **22.9 GB/s: cached** |
| B: SEC_RESERVE section (as `xmem` makes the page pool), title's view committed | a second view, `VirtualAlloc(MEM_COMMIT, 0x404)` on it | **refused, error 87** | 0x4 | 25.1 GB/s |
| B | `MapViewOfFile3(0x404)` / `NtMapViewOfSection(0x404)` / placeholder | ok | 0x404 before any touch | 23-24 GB/s: cached |
| B2: fresh SEC_RESERVE section, its only view | `VirtualAlloc(MEM_COMMIT, 0x404)` | **refused, error 87** | not committed | - |
| B3: fresh SEC_RESERVE section, first view asks 0x404, committed READWRITE | `MapViewOfFile3(0x404)`, `VirtualAlloc(MEM_COMMIT, PAGE_READWRITE)` | ok | after the write: protect 0x4, allocation protect 0x404 | 24.3 GB/s: cached |
| C: section made `SEC_COMMIT \| SEC_WRITECOMBINE` | `MapViewOfFile` | ok | 0x404 | **0.47 GB/s: write-combined** |
| C | a second view asking plain `PAGE_READWRITE` (`MapViewOfFile3`, `NtMapViewOfSection`) | ok | **0x404 anyway** | 0.47-0.48 GB/s |
| C | `VirtualProtect(PAGE_READWRITE)` of a view | reports ok | **0x404 anyway** | 0.49 GB/s |
| C2: `SEC_RESERVE \| SEC_WRITECOMBINE` | `MapViewOfFile`, `VirtualAlloc(MEM_COMMIT, PAGE_READWRITE)` | ok | 0x404 | 0.49 GB/s |
| D: private memory | `VirtualAlloc(MEM_RESERVE \| MEM_COMMIT, 0x404)` | ok | 0x404 | 0.49 GB/s |
| D | `VirtualAlloc(READWRITE)`, written, then `VirtualProtect(0x404)` | reports ok | **0x4, unchanged** | 22.8 GB/s |

What this says [MEASURED]:
- **A write-combined view of an ordinary pagefile-backed section cannot be had.** `MapViewOfFile3`, `NtMapViewOfSection` and the placeholder way accept `PAGE_WRITECOMBINE` (and `PAGE_NOCACHE`) and return success, but the pages are mapped cached. The view reads at write-back speed, and once touched `VirtualQuery` reports protect 0x4; only the allocation protection keeps 0x404. This holds whether another view touched the pages first (A, B) or not (A0, B3). `VirtualProtect` and `VirtualAlloc(MEM_COMMIT)` with 0x404 on a view are refused (error 87).
- **The cache mode belongs to the section.** `SEC_WRITECOMBINE` makes every view write-combined, and a view cannot opt out (C).
- Private memory takes write-combining only at allocation. A later `VirtualProtect` to 0x404 reports success and changes nothing (D).
- So **case (4) of the brief, "title's view ordinary, ours write-combined", does not exist**: two views of one section page never get two cache modes. The documented rule holds (`PAGE_WRITECOMBINE` only for private memory, `SEC_WRITECOMBINE` for shared memory: Microsoft Learn, "Memory Protection Constants" and "CreateFileMapping", read through Exa). The kernel enforces it by mapping the section's mode and ignoring the view's flag, not by refusing the call. No STATUS_CONFLICTING_ADDRESSES was seen; that status is what a 2002 driver-list answer says XP returns for conflicting `\Device\PhysicalMemory` mappings (Exa, untrusted, not reproduced).
- But D3D12 believes the view's flag (§4.1, case 4): the heap comes back WRITE_COMBINE, the GPU writes around the CPU's caches, and the cached view reads stale bytes. **The flag is ignored by the memory manager and honoured by the driver.**
- `OpenExistingHeapFromAddress1` on write-combined memory (private or a `SEC_WRITECOMBINE` view) works, and the heap reports CPU page WRITE_COMBINE; on write-back memory, WRITE_BACK. That agrees with the PR's note that the heap reflects the pages' CPU attribute [THEIRS, MEASURED here]. Heap flags 0x421 in every case.

## 4. The card

### 4.1 The bus, 8 MiB [MEASURED; ns a line, first / second invocation]

| destination | one pass: 1 run | 2 runs | 3 runs | 8 runs | G2: 1 run | 2 runs | 3 runs | 8 runs |
|---|---|---|---|---|---|---|---|---|
| (1) section (today) | 2.66 / 2.69 | 20.14 / 24.54 | 113.34 / 122.35 | 333.00 / 323.72 | 3.03 / 3.01 | 5.55 / 5.42 | 7.79 / 7.73 | 19.91 / 19.38 |
| private, write-back | 2.39 / 2.35 | 20.34 / 41.18 | 112.80 / 113.66 | 349.61 / 339.34 | 2.79 / 2.73 | 5.08 / 4.99 | 7.25 / 7.19 | 18.41 / 18.50 |
| (2) private, WC | 2.36 / 2.28 | 20.60 / 22.90 | 88.19 / 85.17 | 323.93 / 317.55 | 2.65 / 2.64 | 4.87 / 4.85 | 7.00 / 7.04 | 19.76 / 17.90 |
| (3) SEC_WRITECOMBINE section | 2.61 / 2.64 | 20.64 / 21.61 | 84.83 / 95.31 | 321.28 / 322.24 | 2.98 / 3.00 | 5.34 / 5.27 | 7.47 / 7.57 | 18.89 / 21.02 |
| (4) mixed (stale reads) | 2.62 / 2.60 | 20.65 / 20.68 | 84.77 / 87.08 | 318.75 / 335.49 | 2.99 / 2.94 | 5.32 / 5.32 | 7.60 / 7.61 | 19.29 / 19.42 |
| committed WC L0 (card memory) | 0.37 / 0.37 | 0.39 / 0.39 | 0.39 / 0.38 | 0.39 / 0.39 | 0.74 / 0.74 | 0.97 / 0.97 | 1.13 / 1.13 | 2.07 / 2.07 |

- The 2-run one-pass rows have a wide spread on write-back destinations (min-max 21-40 ms at 64 MiB); the medians of 20.4-41 ns cover the same spread. Every other row agrees within about 10 % between the invocations.
- **All 80 rows of each invocation for destinations (1), private write-back, (2), (3) and the committed heap: owned right and others untouched.** Case (4): rows read back wrong through the title's view: 8 (first invocation: all 8 MiB rows but one pass at 8 runs, and the 64 MiB one-pass 1-run row) and 7 (second: all 8 MiB rows but one pass at 8 runs). The two views never differed from each other (both are in fact cached).
- Against ZEROCOPY-GAP (same card, same ways, on (1)): one pass 2.6 / 22.5-26.5 / 116.5 / 338.1 ns and G2 2.9 / 5.3 / - / 19.5 ns then; 2.55-2.69 / 20-32 / 112-122 / 324-342 and 2.88-3.03 / 5.25-5.55 / 7.6-7.8 / 19.3-19.9 now. Reproduced.

### 4.2 The race (the gate's TEST 1 layout and CPU writers, one pass, 3 runs of 5,000 landings) [MEASURED]

| destination | run | CPU stores (beside / own lines / partial-dword bytes) | CPU stores undone | shader dwords missing | counts = layout | wall s | pass share of wall |
|---|---|---|---|---|---|---|---|
| (3) SEC_WRITECOMBINE section | 1 / 2 / 3 | 1.178 / 1.178 / 1.184 billion | **0 / 0 / 0** | **0 / 0 / 0** | yes | 84.9 / 83.4 / 86.2 | 16.5 % |
| (2) private WC | 1 / 2 / 3 | 1.167 / 1.177 / 1.170 billion | **0 / 0 / 0** | **0 / 0 / 0** | yes | 85.1 / 84.8 / 86.2 | 16.4-16.5 % |
| (4) mixed | 1 / 2 / 3 | 3.950 / 2.708 / 2.427 billion | 0 / 0 / 0 | **654,334,601 / 653,702,567 / 653,855,129 of 655,360,000** | yes | 20.3 / 21.0 / 21.2 | 65-66 % |

- Write-combined destinations are race-clean: no CPU store undone, no pass dword missing, in 6 runs and 7.05 billion CPU stores. The CPU's own write-combined stores were always read back by its next load (the writers check each before the next store).
- The pass took 16.5 % of the wall time on write-combined destinations (the main thread's check of 131,072 pass dwords a landing reads uncached memory: about 14 ms a landing in this debug build), against 64-68 % in the gate's own race. So fewer CPU stores overlapped the pass than in TEST 1 (GUESS: still about 190 M a run).
- Case (4) loses **99.8 % of the pass's stores as the title's view sees them**: the CPU writers keep the lines in its caches, and the GPU's writes go around them. Nothing is "undone" from the CPU's side because the CPU keeps reading its own cached lines; the GPU's bytes are what is lost (and a dirty line written back later would overwrite them in memory, GUESS).
- No race was run on today's section (the gate's TEST 1 and ZEROCOPY-GAP P6 did, 0 / 0), and none with G2 (`VICTORY_WC_RACE_WAY=split` exists, not run: no write-combined destination won anything to race for).

## 5. The CPU on each view [MEASURED, `wc::cpu_rates_of_the_views`, 64 MiB, no card, median of 5; run at 00:45 while the user's game was running, so absolute numbers are low]

| destination / view | VirtualQuery after use | read MB/s, memcpy out | read MB/s, u64 loads (debug loop) | read MB/s, streaming loads (debug loop) | write MB/s, memcpy in | write MB/s, every other dword (debug loop) | ns a store-then-load pair (scattered dword) | pairs read back wrong |
|---|---|---|---|---|---|---|---|---|
| (1) section, title's view | 0x4 | 21,992 | 1,070 | 2,144 | 23,372 | 1,432 | 55.8 | 0 |
| private, write-back | 0x4 | 22,975 | 1,228 | 2,195 | 24,138 | 1,529 | 55.2 | 0 |
| (2) private, WC | 0x404 | **370** | 53 | 479 | **9,956** | 876 | **394.7** | 0 |
| (3) SEC_WRITECOMBINE, title's view | 0x404 | **365** | 52 | 710 | **10,582** | 1,122 | **363.5** | 0 |
| (4) title's view | 0x4 | 16,179 | 987 | 2,101 | 10,891 | 1,250 | 99.7 | 0 |
| (4) our "write-combined" view | 0x4 (allocation 0x404) | 14,484 | 1,002 | 2,099 | 8,323 | 1,219 | 97.1 | 0 |

- memcpy reads from write-combined memory: **60x slower** (365-370 against 22,000-23,000 MB/s). Streaming loads (`movntdqa`) help 1.3-1.9x over memcpy even in this debug loop (479-710 MB/s), far from write-back speed. memcpy writes: 2.3x slower (10 against 23-24 GB/s). A store then a load of one dword: 7x slower (364-395 against 55 ns).
- 0 of 1.31 M store-then-load pairs per view read back another value than stored: the CPU always reads its own write-combined stores back.
- Case (4)'s "write-combined" view runs at cached speed: the flag did nothing on the CPU side (§3).
- Only the memcpy columns are fair rates. The loop columns are bound by our unoptimised test crate.

## 6. The contract (KIT, GDKX 10.0.26100.9661; pages named, paraphrased)

The question: what may the title rely on for memory it asked for as write-combined, so that our extra view's cache mode cannot change what it sees?

- KIT, `[kit-ref:2ab7229e]` (the translation table of memory types): the title's "garlic" type is CPU write-combined and GPU non-coherent (`PAGE_READWRITE | PAGE_WRITECOMBINE | PAGE_GRAPHICS_READWRITE`). The in-scope pieces of the count run are this class (0x2404 on a mappable reservation, 1,790 MB; ZEROCOPY-PRIVATE).
- KIT, `[kit-ref:e9704767]` (Remarks): the same physical pages may be mapped at several addresses, but every mapping of them must carry the same cache attribute (coherent cached when none is given, else no-cache or write-combine). On the console a page of this class is write-combined at every address the title maps it.
- KIT, `[kit-ref:0238014e]` ("[REDACTED: kit quote]", the write-combined non-coherent type): CPU writes are combined; before the GPU uses what the CPU wrote, the title must drain the combining buffers with a write barrier and flush the GPU caches for the range. Nothing found there or elsewhere says a write-combined CPU read returns anything but memory's current contents.
- KIT, `[kit-ref:2ab7229e]` (descriptor heap section): [REDACTED: kit text] reads of write-combined memory. Reads of this class are legal, and slow.
- So the title may rely on (KIT + the x86 rule): reading back what it wrote (a processor sees its own stores whatever the memory type; MEASURED §5: 0 of 1.31 M pairs wrong); its write-combined stores being unordered for other agents until its store fence; the GPU seeing them after that fence and a cache flush. It may not rely on fast reads.

What this means for our view [DESIGN, from §3-§5]:
- Our extra view cannot change what the title's CPU sees, because Windows never gives it another cache mode (§3). But it CAN change what the GPU does: a heap opened on a view that asked write-combining is a WRITE_COMBINE heap, and the GPU's stores then bypass the cached title view (§4, case 4). **Rule: open in place only on views mapped with the section's own mode; never pass `PAGE_WRITECOMBINE` or `PAGE_NOCACHE` for a view of a section the title also maps.** The in-place code today maps ours with plain `MapViewOfFile(FILE_MAP_WRITE)` (`inplace.rs:765`), which is right.
- How the layer maps the title's write-combined memory today [MEASURED in code]: it does not. `HOST_PROTECTION = 0x1ff` drops 0x400 from `XMemVirtualAlloc` (`xmem.rs:98-101`, used at `:153`); physical pages come from one `PAGE_READWRITE | SEC_RESERVE` section per `XMemAllocatePhysicalPages` call (`xmem.rs:1012-1024`) and are mapped with plain `PAGE_READWRITE` (`xmem.rs:2311-2321`); 0x400 is only noted for `wc_no_back` (`xmem.rs:244-249`). So "the title's views are write-combined" in the count run is what the title ASKED; on the PC they are write-back, and so is our in-place view.
- Could ours be made the same way? Only by making the section `SEC_WRITECOMBINE`, which makes the title's views write-combined too. GUESS: that would be console-faithful for the "garlic" pages. But the title picks a page's cache mode when it maps it into a reservation, not when it allocates it (the kit's example allocates the pages, then maps them into reservations made with their own protection), and one section backs a whole allocation today. Honouring it would need a section per cache mode and a copy whenever a page moves between modes. **Not worth building**: on this PC it buys nothing for the store pass (§1), and every CPU read of those pages, the title's and ours, would get 60x slower.

## 7. PR #10 review (read-only verdict; the work of lxcky77)

PR: [Marsietiss/Mangrove #10](https://github.com/Marsietiss/Mangrove/pull/10) (draft), base `rtx5080/zerocopy-gate` at cce039ea, head `zerocopy-gate-ports` 9a954c135, 3 commits, +701/-26. Every line of the diff was read before it was built. It merges cleanly onto today's base 2be48fc0f (`git merge-tree`, exit 0). Upstream originals: #4247 by vilaris and #4393 by sklzygit, both still open upstream. Line numbers below are in the PR's tree (`W\build-pr10` at 9a954c135).

| commit | verdict |
|---|---|
| ab9f146b card_bus store patterns (`VICTORY_CARD_BUS_PATTERNS=1`) | **MERGE** |
| 601fd0c9 guard first (`VICTORY_GUARD_FIRST=1`, port of #4247) | **MERGE AFTER** a paired in-game A/B, registered as a perf switch, on the perf line (not this branch), with vilaris credited |
| 9a954c13 pool sweep unlock (`VICTORY_POOL_SWEEP_UNLOCK=1`, port of #4393) | **MERGE AFTER** the same, A/B against `sweep_aside` 0 and 1, sklzygit credited |

### 7.1 Metadata (as found)

| commit | author | committer | trailers | personal data in diff or message |
|---|---|---|---|---|
| ab9f146b | lxcky <[email redacted]> | same | `Co-Authored-By: Claude Opus 5.5 <[email redacted]>` | none |
| 601fd0c9 | same | same | none | none |
| 9a954c13 | same | same | none | none |

- GitHub noreply addresses only; display name "lxcky" (the handle). No local paths, no real names, no emails in the diff or the messages. The PR text names the tester's hardware and Windows build only.
- The PR names upstream repositories and PR numbers but not the upstream authors (vilaris, sklzygit); our CREDITS.md convention names them.

### 7.2 Their tests, built and run here [MEASURED, `W\build-pr10`, debug test build]

- The 8 new CPU tests pass: 5 `watch::guard_first_tests`, 2 pool tests, `gate::the_bus_patterns_are_off_by_default_and_their_passes_compile`. `host::inplace_land` non-card tests: 14 pass (with my file added).
- Mutation check (one build, reverted after): `guard_first` without the merge of touching runs makes `guard_first_merges_touching_block_spans_and_publishes` FAIL ("expected one merged guard run"); `reclaim_outside_lock` holding the lock through the release makes both `slow_block_release_keeps_the_allocator_lock_available` and `pool_sweep_unlock_defaults_off_and_controls_lock_lifetime` FAIL. The tests are real for the merge and for the lock lifetime.
- Not run: their `card_bus` with `VICTORY_CARD_BUS_PATTERNS=1` (my bus test covers the one pass and the split on more destinations, §4). No game run, so commits 2 and 3 have no in-game number from anyone.

### 7.3 Commit 1, ab9f146b -> MERGE

- Correct: test-only (`gate.rs` and `gap.rs` are `#[cfg(test)]` modules, `inplace_land.rs:1524-1531`). `gap.rs` only gains `pub(super)` on seven items. `bus_patterns` (`gate.rs:820-931`) clears to 0xA5 (a better sentinel than the 0 that `gap.rs` uses), checks every owned dword and every other dword after each row, and asserts.
- Default off: `patterns_asked` takes only `1` (`gate.rs:781-783`); without it `card_bus` runs as before. Nothing outside tests changes, so the shipped exe is byte-identical.
- Tests: the new non-card test checks the parsing, that each way's pass compiles (FXC) and stores into title memory once and never loads it, and each pattern's run count. The card part checks itself.
- Nit: card-memory rows run right after title-memory rows per way, so they can catch a lowered clock (the code says so).

### 7.4 Commit 2, 601fd0c9 -> MERGE AFTER

- What it does: in `Batch::refresh_front` (`host.rs:14578-14584`), after `ask_ahead` and before the spans are spread over threads, `watch::guard_first` (`watch.rs:1326-1346`) keeps the spans only guarding can answer (`guarded && !published && !covers(ahead) && !owned`; empty and in-place spans out), widens each to whole 64 KiB blocks (BLOCK = PAGE, so no wider than the pages `writes` already uses), merges runs that overlap or touch (`merged`, `watch.rs:787-798`), and calls `writes(run, true)` once per run on the flushing thread.
- Correct by construction: the pre-pass is the very query each span would make (`writes` -> `guard` -> `note_found` -> `publish`, `watch.rs:1528-1605`) on the union of their pages. What it finds written is noted in the journal under a fresh asking number. The span's own `writes` then answers from the bits with `journal_now` (`watch.rs:323-342`), which returns those notes, so the copy sees a write number above its own and copies. Nothing found is lost: the journal keeps it, not the caller. With more than 256 spans, `nothing_new` (`watch.rs:1613-1641`) reads the same notes and says "changed".
- **The write-watch contract, walked.** Block b is guarded and published by the pre-pass at T0. The title writes b at T1, before the span's `writes` at T2. The store faults; the fault opening clears b's PUBLISHED bit (`open_alone_note`, `watch.rs:4766-4776`; `open_unlocked`, `watch.rs:5069-5097`). At T2 `published(span)` is false (`watch.rs:2349-2354`), so `writes` holds the range, finds nothing standing, and calls `guard`, which reports b's pages; `note_found` numbers them above the pre-pass, and the span copies b. A write during the pre-pass itself, between `guard` re-protecting b and `publish`, is the existing case of every `writes` call: `publish` sets the bit only for blocks the guards still hold clean and not arming (`watch.rs:2211-2223`). The PR's test `guard_first_keeps_coherence_when_written_before_writes` checks T0-T1-T2 on a real view with a real fault: the second `writes` takes the guards' lock again, returns a later asking, and names page b above the pre-pass's number.
- Default off: `guard_first_on` (`watch.rs:1301-1312`) is false unless the variable is `1` (or `VICTORY_AB` names it, diagnostics builds); the call site checks before it allocates. Off, the path is the old one plus one branch.
- Before merge: (1) a paired in-game A/B: the pre-pass moves guard work onto the flushing thread in series, and upstream's numbers (3x less guard CPU, up to 6x less lock contention) are from another machine; (2) register it as a perf switch (`perf::Live` and a modmenu row, as `sweep_aside`: `perf.rs:1159-1169`, `modmenu.rs:537`) so the menu and the harness can flip it live; today it is a launch-only `OnceLock`; (3) it does not belong on `rtx5080/zerocopy-gate`, the in-place landing test branch: port it onto the perf line (it is on our port queue, MAX-MORNING); (4) credit vilaris.

### 7.5 Commit 3, 9a954c13 -> MERGE AFTER

- What it does: `pool::room` (`pool.rs:45-65`) calls `sweep_pool` (`pool.rs:102-111`) for TEXTURES and STAGING. With `sweep_aside` or the new switch, `reclaim_outside_lock` (`pool.rs:87-100`) reclaims under `try_lock` and releases the lock before `host::sweep_spares` drops (or, with `sweep_aside`, retires) the blocks; otherwise the drop stays under the lock.
- Default off, byte-identical behaviour: both switches off gives the old locked drop, same order, same `try_lock` skip; `sweep_aside` on gives the old unlocked path.
- **Allocator invariants with the lock dropped, walked.** `reclaim` -> `trim` (`pool.rs:425-461`) takes only blocks whose whole range is free, sets their slots to `None` and counts them, all under the lock. A block is whole only when every piece came back and rested (`release_ready`, `pool.rs:430-442`), so no `Piece` or resting entry refers to it, and a later `add` may reuse the slot. The blocks leave the pool by value, so nothing in the pool refers to them while they drop. GPU safety never depended on the lock (pieces rest 2 s). What changes: while the driver releases the blocks, another thread may `grow` a new 64 MiB block, so both exist for that moment (a short VRAM peak of at most the trimmed blocks). `sweep_aside` already has the same window, longer.
- Before merge: as for commit 2, the A/B against `sweep_aside` 0 and 1 (it buys a shorter lock hold during a slow release: a hitch measure, not a frame-time one), a registered perf switch, the perf line, credit to sklzygit.

### 7.6 The PR's findings against ours

- Their 4090 matrix [THEIRS]: the destination's CPU page property alone decides; write-combined or not-available destinations cost +2.3-3.7 ns per extra run instead of +25-31. **Not on this 5080 + Ryzen** [MEASURED, §1]: one pass at 64 MiB, write-combined destinations cost +18 ns per extra run with 2 runs, +41 with 3, +45 with 8, against +18, +55 and +48 on write-back.
- Their note "allocations the title requests write-combined (0x400, `xmem.rs:248`) currently map write-back": **right** (§6).
- Their note "`OpenExistingHeapFromAddress[1]` reflects the backing pages' CPU attribute": right for memory whose pages really are write-combined (§3). But it follows the view's ASKED mode when the memory manager ignored it (case 4), a hazard the PR does not name.
- Their "No production-safe heap flag for write-back title memory; recommended path: split passes by run": agrees with ours.

## 8. Not verified

- Only this card, driver 616.56 and this CPU (AMD Zen 5 host). Why the PR's Intel host gains 11x and this one 1.07x is not known (§1 GUESS); another host or a bus analyzer would tell.
- The committed WRITE_COMBINE heap being in card memory is inferred from its speed (more than the bus carries), not from a residency query.
- The race on write-combined destinations ran the one pass only, not G2, and its pass held 16.5 % of the wall time (against 64-68 % in the gate's TEST 1).
- No `NOT_AVAILABLE` destination: Windows gives no such view of title memory, so it was left out (the PR's M4 rows are THEIRS).
- CPU rates were taken while the user's game ran, in a debug build; the memcpy columns are the fair ones.
- `SEC_WRITECOMBINE` for the title's real page pool was not tried in the layer (no game run): how much the title and the layer read those pages, and whether a page moves between a write-combined and a cached reservation, is not counted.
- Interlocked operations on write-combined memory (the documentation warns they may raise an illegal-instruction exception) were not tried.
- Their `card_bus` patterns (`VICTORY_CARD_BUS_PATTERNS=1`) were not run here; commits 2 and 3 have no in-game measurement from anyone.
- Exa results are untrusted text; the Windows facts used here are all reproduced by §3, except the 2002 note on STATUS_CONFLICTING_ADDRESSES.

## 9. The commit and how to rerun

- Commit **8324a54a0** on the local branch `pr/mangrove-10` in `W\build-pr10` (parent 9a954c135, the PR's head), author and committer Marsietiss <[email redacted]>. Files: `host/inplace_land/wc.rs` (new), `host/inplace_land.rs` (+2 lines, `#[cfg(test)] mod wc;`), `host/inplace_land/gate.rs` (`key`, `splat`, `store_dwords`, `store_bytes` made `pub(super)`). Not pushed.
- Since the runs above, the test reports case (4)'s stale rows instead of asserting on them (the binary that ran asserted, so those runs end "FAILED" on case 4 alone); every other destination is still asserted.
- From `W\build-pr10`, under BUILD-HOLD, no game on the card:

```
cargo test -p victory-gpu --lib host::inplace_land::wc::ways -- --ignored --nocapture --test-threads=1        (no card, 5 s)
cargo test -p victory-gpu --lib host::inplace_land::wc::cpu_rates -- --ignored --nocapture --test-threads=1   (no card, 21 s)
cargo test -p victory-gpu --lib host::inplace_land::wc::card_wc_bus -- --ignored --nocapture --test-threads=1 (about 3.5 min; VICTORY_WC_KINDS=section,private_wb,private_wc,section_wc,mixed,committed_wc)
cargo test -p victory-gpu --lib host::inplace_land::wc::card_wc_race -- --ignored --nocapture --test-threads=1 (VICTORY_WC_RACE=private_wc,section_wc by default, about 85 s a run on write-combined; VICTORY_WC_RACE_WAY=one|split; VICTORY_GATE_LANDINGS)
```
