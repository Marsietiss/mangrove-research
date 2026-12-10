# MAX-ZEROCOPY0: zero-copy stage 0 results (probes on the card, 2026-11-30)

Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]` (paraphrased, not copied). Design: MAX-ZEROCOPY-1.md (with its "Refute").
Branch `exp/max-zerocopy0` (worktree `W\build-max-zerocopy0`, from exp/max-titlewins 0153d5750), commit **a3d274ad5**. Tests only, no runtime change.
Rig: RTX 5080, user-mode driver 32.0.16.1656 (= 616.56), 15,977 MB VRAM, Windows 11 26200. No game was run. Each test ran alone, with no game
running (checked before each one). Raw output: `W\build-max-zerocopy0\zc0-logs\q1.txt q2.txt q3.txt q4.txt`.

Run: `target\debug\deps\victory_gpu-*.exe --exact --ignored --nocapture --test-threads=1 inplace::zerocopy0::tests::<name>` (all four are `#[ignore]`).

Setup (as `xmem` makes the page pool): a pagefile section made either **SEC_RESERVE**, with pages committed through the title's view (today;
xmem.rs:1005 and `commit`), or **SEC_COMMIT** (a `VICTORY_POOL_COMMIT`). The title's view ("B") is mapped over a placeholder (`MapViewOfFile3`
with `MEM_REPLACE_PLACEHOLDER`). Our view of the whole section ("A") is `MapViewOfFile(FILE_MAP_WRITE)`, as `inplace::beside` maps it. The heap is
`inplace::open(From::Part)` (`OpenExistingHeapFromAddress1`) on a part of view A, with a placed buffer (`inplace::place`). Timings are GPU
timestamps, best of 3.

## Answers

| # | Question | Answer |
|---|---|---|
| 1a | Compute **store** into the heap on our view; does the CPU see it through view B after the fence? | **Yes**, both section kinds, every size |
| 1b | **InterlockedCompareExchange** on it: right results, CPU-visible, and does it see the CPU's own writes? | **Yes, among GPU threads**: every hit hits and every stale compare misses (counted), the CPU sees the results, and the CAS sees values the CPU wrote through B. The heap's flags are 0x421, which includes ALLOW_SHADER_ATOMICS. **Not atomic against CPU stores, though** (row 3) |
| 1c | Opening on **today's SEC_RESERVE** pool | **A part over pages already committed through the title's view opens.** A part touching any never-committed page, or the whole view (`OpenExistingHeapFromAddress`), is refused (E_INVALIDARG). With SEC_COMMIT everything opens |
| 2 | Heap open on view A: can view B be protected, guarded, unmapped and remapped? Does the heap survive? | **All yes** (13/13 steps on both kinds, table below). This includes 200 unmap/remap and protect/unprotect rounds **while a 159 ms dispatch wrote the part**; the result was right and the device stayed alive. Only view A's part is locked (error 87), as before |
| 3 | Byte race: CPU byte stores vs a GPU merge of the same dwords | **Plain store loses 41-65 % of racing CPU bytes. CAS + retry still loses ~1 %** (598-1,707 of 131,072 per run). AND+OR loses ~6 %. **A 16-bit store of only the card's bytes loses 0** (3 runs × 3 targets). GPU atomics on PC memory are atomic only among GPU threads |
| 4 | Commit / locked RAM | SEC_COMMIT charges the **whole section at creation**: +1,798 MB for 1,795 MB and +4,007 MB for 3,977 MB, so **~5.8 GB for the pool**. SEC_RESERVE charges nothing until pages are committed. An opened part makes resident **exactly its own pages**: working set +2 MB for a 2 MB part, +64 MB for a 64 MB part, in 1-16 ms. Opening a whole 256 MB view takes all of it (+190 MB more, 43 ms) |

## 1. Store and CAS throughput (heap on our view; 64 MiB part)

Mops/s = millions of dword operations a second. The SEC_RESERVE and SEC_COMMIT columns agree within noise (SEC_RESERVE shown, from q1.txt).

| Target | Pattern | Region | Store ms | CAS ms (hit / miss) | 16-bit store ms | Store Mops/s | CAS Mops/s |
|---|---|---|---|---|---|---|---|
| imported part | every dword, scattered | 1 MB | 0.62 | 1.27 / 1.29 | 0.61 | 424 | 206 |
| imported part | every dword, scattered | 8 MB | 4.89 | 6.89 / 6.89 | 4.91 | 429 | 304 |
| imported part | every dword, scattered | 64 MB | 57.6 | 53.7 / 54.6 | 57.6 | 291 | 312 |
| imported part | 1 dword per 64 B, scattered | 1 / 8 / 64 MB | 0.036 / 0.31 / 3.66 | 0.065 / 0.41 / 3.29 | same as store | ~430 | ~250-320 |
| imported part | **every dword, in order** | 1 MB | 0.021 | 0.164 | **5.0** | 12,282 | 1,601 |
| imported part | **every dword, in order** | 8 MB | 0.169 | 1.05 | **43.8** | 12,400 | 2,003 |
| imported part | **every dword, in order** | 64 MB | 1.29 | 8.29 | **357** (600 on SEC_COMMIT) | 12,994 (~50 GB/s) | 2,024 |
| driver heap in PC memory | scattered / in order 64 MB | | 45.5 / 1.41 | 55.9 / 4.0 | 40.9 / 359 | 368 / 11,930 | 300 / 4,185 |
| VRAM | scattered / in order 64 MB | | 1.42 / 0.037 | 1.85 / 0.076 | 1.35 / 0.042 | 11,779 / 452,362 | 9,065 / 220,289 |

What it means:
- **PCIe cost is set by the transaction count, not by bytes.** Scattered dword writes run at ~430 M/s (~2.3 ns each), whatever the spacing.
  In-order writes reach ~50 GB/s, the Gen5 x16 line rate.
- **The imported heap costs the same as the driver's own heap in PC memory.** The import itself adds no penalty for writes. In-order CAS is
  half the driver heap's speed (2.0 vs 4.2 G/s), still fine.
- **16-bit stores have a cliff when they are in order** (~47 M/s): adjacent half-dword stores merge into sectors with holes. Scattered
  16-bit stores cost the same as dword stores. So emit 16-bit stores only for isolated halves, never as dense runs (dense runs are whole
  dwords anyway).
- For stage 1 (≤ 8 MB of changed dwords a frame): in-order dword stores take ~0.2 ms, CAS ~1 ms, scattered stores ~5 ms. The layout of the
  changes, not their size, decides the cost.

## 2. The title's view under the heap (q2.txt; both section kinds identical)

| Step | Result |
|---|---|
| a. GPU store, seen through view B | true |
| b. `VirtualProtect(view B, READONLY)` with the heap open on view A | **true** |
| c. CPU writes into guarded view B: one fault per page, the handler reopens the page, the byte lands (seen through A) | **true** (2 faults for 2 pages) |
| d. GPU store while view B is read-only: lands, no fault | true (0 faults) |
| d2. view B NOACCESS, then READWRITE | true |
| e. contrast: `VirtualProtect` on view A's opened part | refused, error 87 (as inplace.rs:33 says) |
| f. view B unmapped (`UnmapViewOfFile2`, placeholder kept) | **true** |
| g. GPU CAS with view B unmapped: all hit, seen through A | true |
| h. view B remapped onto other section pages (and committed) | **true** |
| i. heap's bytes unchanged by writes through the remapped view | true |
| j. view B mapped back: shows the GPU's results | true |
| k. 200 × (unmap+remap B, protect+unprotect B) **during** a running dispatch on the part (all 200 overlapped; 159 ms) | true, result right, device OK |
| l. CAS afterwards: all hit, seen through B | true |
| m. heap released: view A's part can be protected again | true |

This settles refute item 3: guards, stamps (watch.rs), unmapping and CopyPageMappings-style remaps of the title's views keep working with a
heap open on our view.

## 3. Byte race (q3.txt)

65,536 dwords. The GPU merges them ~300-400 ms: each thread writes the card's bytes 0-1 and keeps bytes 2-3 as it read them. Meanwhile the
CPU stores byte 2, then byte 3, of every dword once through the title's view (131,072 byte stores per run, paced over ~240 ms, all while the GPU
ran). Lost = CPU bytes not there at the end. The GPU's bytes 0-1 were right in every run.

| Target | Plain load/store | CAS + retry | Atomic AND then OR | 16-bit store of the card's bytes (SM 6.2, dxc) |
|---|---|---|---|---|
| imported part, SEC_COMMIT | 53,700-55,958 (41-43 %) | **598-1,707 (~0.9 %)**, ~62k retries | 8,213-8,950 (~6.5 %) | **0** |
| imported part, SEC_RESERVE (today) | 83,941-86,979 (~65 %) | **1,433-1,477 (~1.1 %)** | 7,337-8,246 (~6 %) | **0** |
| driver heap in PC memory (control) | 124,032 (95 %) | 104,988-105,508 (80 %) | ~117,500 (90 %) | **0** |
| (first run, CAS only) | 47-87k | 1,157-1,517 | - | - |

Reading:
- **CAS + retry does not make the merge safe against the title's CPU stores.** The CAS catches most collisions (~62k retries per run), but ~1 % of
  racing CPU bytes are still overwritten. The GPU's atomics on PC memory are carried out by the GPU (atomic among GPU threads), not as one
  indivisible operation that the CPU's caches respect. The driver's own PC-memory heap is far worse (80 %), which fits the GPU caching those
  lines. *Inferred from the numbers; no kit or driver document read for this.* **Refute fix 1 as written (CAS on the imported heap) fails.**
- **Byte-masked writes are exact.** A 16-bit store never touched the neighbouring CPU bytes in 9 runs (PCIe writes carry byte enables). That
  makes "write only the bytes the card changed" race-free by construction, with no read of title memory, as the console behaves (a GPU write
  lands only the bytes the shader wrote). HLSL has no 8-bit store, so a lone changed byte whose pair-neighbour is the title's cannot be landed
  exactly by the card.

## 4. Commit and locked RAM (q4.txt)

| Item | Measured |
|---|---|
| SEC_COMMIT creation | +445 MB for 256 MB (noise), **+1,798 MB for 1,795 MB, +4,007 MB for 3,977 MB**: the whole section, at once |
| SEC_RESERVE creation | ~0 (+11 MB for 3,977 MB) |
| Part opened, 2 MB / 64 MB | 0.9-1.5 ms / 14-16 ms; **working set +2 MB / +64 MB**: exactly the part becomes resident and locked |
| Whole 256 MB view opened (`OpenExistingHeapFromAddress`) | 43.5 ms, working set +190 MB on top of the 64 MB already open: all of it locked |
| System at the test | commit 30.5 GB of 97 GB, 19.6 GB RAM available |

The system-wide RAM and commit deltas beyond these rows are noise: a game run started during the test, and commit grew by GB independently.
Only the creation deltas and the process working set are attributable. **Pool commit cost = 5.8 GB of commit charge (no RAM until touched).**
Locked RAM = the opened parts only.

## 5. Naming the hot blocks (log-read agent, checked against code; L = logged, I = inferred)

The source is the 9c probe run (`freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\20261130-122926-max-batch9c-series-s-play\victory.log`),
the only run that names blocks (hits / lines): 0x47ff0000 2399/142, 0x477a0000 2210/128, 0x47780000 2174/127, 0x48010000 1495/89,
**0x48030000 1129/67 (a fifth, missing from MAX-ZEROCOPY-1)**, 0x47fc0000 532/33 (L).

| Item | Answer | L/I |
|---|---|---|
| Enclosing allocation | The 174 MB heap (size 0xae00000) at the top of the 185 MB placeholder reservation (protection 0x1, kind 0x42000, flags 0x7). In run 081633 the two end at the same address (`0x3b080000+0xb900000`, `0x3bb80000+0xae00000`). The base moves per run (diagc `0x3d710000+0xae00000`); 9c's base is not logged | reservation **L**; blocks inside it **I** (all of 9c's addresses fit one 185 MB placeholder) |
| Kit class | Flags 0x7 = 32-bit graphics address memory (kit, `[kit-ref:0c95a724]`, flags table; `[kit-ref:2ab7229e]`: the low 4 GB is kept for graphics allocations that need 32-bit addresses) | **L** (flags) + kit |
| Onion/garlic/WC/GPU attributes of the mapped part | **not logged.** `XMemVirtualAlloc` with MEM_REPLACE_PLACEHOLDER returns at xmem.rs:164-166 before any class note, so `note_physical` copies the placeholder's empty class (diagc l.4774 `physical flags 0x0 ... gpu 0x0`). A recording gap, verified in code | gap **L** |
| Pool view or private | **Section views** (physical pages mapped with `MapViewOfFile3`, xmem.rs ~2296). Guards act only on MEM_MAPPED (watch.rs ~3188-3214; the comment there names the 174 MB heap), and the probe counts only writes that opened a guarded block | **I, strong** |
| Buffer kind | Per-draw constants (the CBV warning at 0x406626e0, 9c l.12647) mixed with other dynamic data in the same heap | **I** |
| GPU writer | **Unknown.** "Skinning" comes only from scout notes. The probe's hot list counts reads as well as landing writes (probe.rs:175-177), and the heap's card copy is declared written whole (host.rs:5777), so "GPU-written" is **not shown** | - |
| 0x3cfa0000 refault | Cannot sit in the 174 MB heap together with 0x48040000 (a 176.6 MB span). It lies in the same 185 MB placeholder | I |

Consequences for zero-copy:
- These blocks are pool view pages already committed through the title's view, which q1 shows **can be opened today without POOL_COMMIT**.
- Scout 13:11 LOW_PRIVATE_WATCH ([trustno1 #3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556)) makes the 185 MiB reservation private + write-watch. If ported (exp/max-lowprivate), they
  become private memory, and `inplace::place_part` opens them directly (OpenExistingHeapFromAddress1 on private memory, inplace.rs:120).
- Logs to add before stage 1 (no behaviour change): (1) at xmem.rs:164 `placeholder part replaced {base}+{size} protect kind flags`, plus an
  allocclass note. (2) Per top block, once: `hot {blk}: in {alloc}+{len} off, section/page, copy #, landing-changed bytes vs declared, writer
  pipeline hash + UAV slot`.

## Stage 1: GO, with three changes to the design

**GO**, because the three things that could kill it are measured fine:
- A heap opens on the title's pool pages through our view, **already on today's SEC_RESERVE pool** for committed pages.
- GPU writes and atomics into it are correct and CPU-visible.
- The title's guards, unmapping and remapping keep working beside it, even during a dispatch.
- In-order writes reach ~50 GB/s.

**Changes (these replace refute fix 1 and simplify the design):**
1. **No CAS merge. Use byte-masked stores of only the card's changed bytes.**
   - Dwords with all 4 bytes changed → 32-bit stores, in order, so runs coalesce.
   - A fully changed 16-bit half → a 16-bit store (SM 6.2 via dxc). Use these only for isolated halves, never as dense runs: the in-order
     16-bit cliff is 47 M/s.
   - A lone changed byte whose neighbour is unchanged → leave the piece to the CPU landing (CPU byte stores are exact). Alternatively use a
     16-bit store that rewrites the neighbour, a residual race on that one byte only.
   - Measured: CAS loses ~1 % of racing title bytes, 16-bit masked stores 0 %. The pass no longer needs to read title memory at all (only
     card and reference). Blocks with a title stamp after the put stay on the CPU path (titlewins rule).
2. **`VICTORY_POOL_COMMIT` becomes optional, not a prerequisite.**
   - Open 64 KiB-granular parts only over pages the section already has committed (xmem's per-section `committed` bitmap), or commit just
     the part through our view first.
   - The full POOL_COMMIT costs 5.8 GB of commit and removes the refusal case. Keep it as a launch switch for the "not openable" remainder
     only.
3. **First, a measuring step (counters only, no game change).** In the CPU merge (`merge_piece`, shadow.rs ~1522), count changed dwords per
   frame by class: whole dword / whole 16-bit half only / lone byte, plus their run lengths. This sizes the GPU pass (in-order stores ~0.2 ms
   for 8 MB, scattered ~5 ms) and the CPU remainder. Add the two naming logs above in the same build. If lone bytes dominate the hot blocks,
   stage 1 helps them little.

Not measured here: GPU **reads** of title and reference memory for the pass (refute item 2 puts `held` in place, at +16 MB of PCIe reads a
frame). In-place reads were already a measured loss for shaders. A stage-1 test should time an in-order read of 16-31 MB from an imported part
(a copy-engine `CopyBufferRegion` to VRAM first is likely faster).

Stage-1 gain estimate unchanged from the refute: -3 to -5 ms realistic (34 → ~30 ms at cap 256), -6 as the ceiling. It depends on the share
of whole-dword and whole-half changes (step 3).
