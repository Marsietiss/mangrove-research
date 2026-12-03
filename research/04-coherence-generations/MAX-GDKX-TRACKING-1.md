# MAX-GDKX-TRACKING-1: which title writes need tracking at all (question B)

Kit: **GDKX 10.0.26100.9661 (2026.10)**, text unpack `[kit-dir:52e6d8ab]`. Doc paths below are relative to
`K = ...\full\[kit-docs-root]/`. The header is `H = [kit-dir]`.
Read-only. Written 2026-11-29, late evening (PC clock). No code edits, no cargo, no game, and no kit binary run. No kit text is copied here: everything is in my own words, with a path for each claim.
Code: `work\build-max-freeze` at 3b20f0cdd (exp/max-freeze). Log: run 225603 `victory.log` (ANSI stripped, scratch copy). The class census comes from run 081633 (same title exe).
Builds on GDKX-GENERAL-FINDINGS (memory types 2.1, fences 1.x), GDKX-FREEZE-1, GDKX-FRAMETIME-1/2, MAX-HOLDER-2, and PERDRAW-REFRESH-DESIGN (hot-block rule). None of that is redone here.

Tags: **[KIT]** what the kit says · **[CODE]** what our code does · **[LOG]** what our logs or files show · **[INF]** my inference.

## 0. Short answer
- **[KIT]** On the console, CPU writes never fault. Write tracking is a kernel page-table feature (write-watch bitmaps) that the OS keeps for graphics reservations, for PIX. It is never a trap. The GPU is only entitled to see a CPU write at points the title controls: a submission, or a GPU wait on a value the title writes. Before that point the title must drain the CPU side itself: a store fence for write-combined memory, a cache write-back for CPU-cached non-coherent memory, nothing for coherent memory.
- **[CODE]** We already work the console way for all private XMem memory: `MEM_WRITE_WATCH`, plus `GetWriteWatch` at refresh time. **We trap only physical-page views** (Windows sections), because Windows cannot write-watch a mapped view.
- **[LOG]** Guard faults run at a median of **302 per frame** (p90 606), about **6,600-8,200 per second**. **99.7 % of the addresses opened lie under texture views.** Re-arms (blocks made read-only) run at a median of **429 per frame**. "Changing protections" takes a median of 4.8 ms per frame (p90 10.0, max 599.3 = the freeze).
- **[LOG, new]** The physical pools are two classes: a **3,977 MB pool that is CPU-cached, GPU-non-coherent** ("cached garlic") and a **1,795 MB write-combined pool**. **The title has its own cache write-back routine:** a leaf `clwb` loop at image RVA **0x4e4b670** (29 direct calls and 4 tail jumps), plus five inline `clwb` loops at RVA 0x532f1b1-0x532f2bb. That routine is exactly the kit's "flush after CPU write" step for cached non-coherent memory. Its arguments are the (address, size) the title just wrote for the GPU.
- **[INF]** Faults on the cached pool are needed only because we do not hook that routine. The write-combined pool has no call that carries a range (only `sfence`), so it keeps faults, but they must be lock-free. CPU-only views that no graphics view shares, and the title's CPU-read-only aliases, need no faults at all.

## 1. What the kit says (the contract)
1. **The console tracks CPU writes with the kernel, not with faults.**
   - `[kit-ref:09a0da96]` (Type and Remarks): write watching is switched on for every `XMEM_GRAPHICS` allocation whenever PIX GPU captures are possible, because PIX relies on it to catch memory changes.
   - `[kit-ref:416c7bcb]` (pool tag `Mmww`): the kernel allocates write-watch bitmaps for every graphics `MEM_RESERVE`.
   - `[kit-ref:e95bdd5d]`, `[kit-ref:13eb0607]`, `[kit-ref:f92827c8]`: these are the title's versions of `GetWriteWatch` and `ResetWriteWatch`, with a suspend and resume around PIX captures.
   - `[kit-ref:b5daa932]` (`ALLOW_WRITE_WATCH`): titles are told not to use write-watch heaps themselves, because tools need the feature.
   - **[INF]** This is the kit's own answer to the same question we face: the console's capture tool learns what the CPU wrote to GPU memory from page-table dirty bits, read at capture points. The title thread never stops.
2. **Memory classes are fixed at reservation, and aliases share them.**
   - `[kit-ref:0c95a724]`: the CPU write-combine and no-cache bits are fixed at reserve time. The GPU protection (no access, read-only, read-write, execute), coherent and GPU-no-cache can also be given to `VirtualProtect` on graphics ranges. `XMEM_CPU` memory is CPU-only. `XMEM_MAPPABLE` reservations take physical pages later.
   - `[kit-ref:e9704767]` (Remarks and example): one physical page may be mapped at several addresses, and all its mappings must use the same cache attributes. The example pairs a read-write alias with a read-only alias of the same pages.
   - `[kit-ref:2ab7229e]`: gives the class table:
     - "garlic" = CPU write-combined, GPU non-coherent;
     - "onion" = CPU cached, GPU coherent;
     - "cached garlic" = CPU cached, GPU non-coherent. Series consoles allow it with the CPU read-write or read-only and the GPU read-only or read-write;
     - command-buffer and fence-writeback memory use GPU no-cache.
   - It also says the old cached read-only alias of descriptor heaps no longer exists.
3. **What the title must do itself before the GPU may read CPU-written data.**
   - `[kit-ref:2ab7229e]` ("Cached Garlic" rules) says, for cached non-coherent memory:
     - flush caches before and after access, on whichever side wrote;
     - give one writer at a time exclusive access through synchronization;
     - think in 64-byte lines.
   - `[kit-ref:0238014e]` ("[REDACTED: kit quote]"; Xbox One era, same model):
     - write-combined memory needs a CPU write barrier, then a GPU cache flush for the range;
     - cached non-coherent memory needs a CPU cache flush, then a GPU cache flush;
     - coherent memory needs only the GPU-side flush (the GPU snoops the CPU, not the other way round);
     - the driver flushes nothing on Map or Unmap.
   - `H` lines about 4378-4405: the CPU cache flush is an inline function (fence plus a per-line flush loop), so it compiles into title code and is not an import. Only the "flush the entire CPU cache" variant is an exported call.
   - `[kit-ref:3f277511]` ("Cache coherency", the cache table): the GPU's L0/L1/K$ are non-coherent and need explicit invalidates. Ordering comes only from fences, partial flushes and cache operations. GDKX-FRAMETIME-2 already notes the related point: the kit says there is no flush at the boundary of an `ExecuteCommandLists` call (`[kit-ref:9e5961b5]`).
4. **Reuse rules** (already in GDKX-GENERAL-FINDINGS 1.x and GDKX-MINE-5 s2): the CPU may reuse memory the GPU reads only after a fence, or a bottom-of-pipe value, shows that work done. A GPU wait on a CPU-written memory value (`Wait32BitValueX`) is the only legal way for the GPU to consume a CPU write made after submission.
   - `[kit-ref:0c95a724]` adds that commits are not zeroed. GDKX-FREEZE-1 adds that pages are resident at allocation, so on the console a title write never stalls on a fault of any kind.
   - Kit silence: no page says when, within the time between submission and the GPU read, CPU-side drains must happen. **[INF]** The only safe reading is "before the submission, or before the GPU wait that guards the read".

## 2. What our code does
- **Private XMem memory is write-watched.** `victory-hle\src\modules\xmem.rs:178-186` adds `MEM_WRITE_WATCH` to every `XMemVirtualAlloc` we place (`base == null`) that is not a placeholder. `watched_reservation` (xmem.rs:401-427) does the same for large `XMemAllocDefault` blocks, but only with `VICTORY_WATCH_LARGE_XMEM=1`; this run had `watch_large_xmem=0`, so those blocks are host-heap blocks and are not watched.
- **`XMEM_MAPPABLE` reservations become placeholders** (xmem.rs:162-172). Physical pages are a pagefile-backed section, mapped into those placeholders with `MapViewOfFile3` **always `PAGE_READWRITE`** (xmem.rs:2110-2124), whatever CPU protection the title asked for. So the kit's read-only alias is writable on the host.
- **Refresh path.** `watch.rs:1058-1150` `writes_with` works in this order:
  1. the submission's standing answer;
  2. memory we own;
  3. published guard bits;
  4. `kernel_written` = `GetWriteWatch` with reset (`watch.rs:361-420`);
  5. on refusal, `guard()` (`watch.rs:2999`).
- **Guards cover view memory only.** `guard()` (`watch.rs:2999`) acts on view memory only: `is_view` (`watch.rs:3186-3220`) accepts `MEM_MAPPED` and nothing else. It makes the referenced 64 KiB blocks read-only, together with every other view of their pages (`protect`/`protect_alias`, 3228/3498; module doc `watch.rs:1-27`).
- **Fault path.** The vectored handler `install::on_write` (`watch.rs:4664-4775`):
  - it first tries a store emulation (`titlewrite::store`, 4707; 0 stores in this run);
  - it takes the guards' lock (4731), then `open` and `unguard`, which call `VirtualProtect(64 KiB, RW)` once per block and per alias, plus `lazy::keep_ahead`, **all under the lock** (3810-3844), unless `guard_lock_split` applies to an unaliased block;
  - it then tells the texture pass (4748).
- **Rest window.** A block just opened is not re-armed for 3 ms (`VICTORY_GUARD_REST`, 1991-2013).
- **No hooks on title-side cache operations.** Nothing in the tree implements or hooks the exported CPU-cache flush (grep `FlushEntireCpuCache`/`FlushCpuCache`: none). `FlushPipelineX` is also not implemented (GDKX-MINE-1 M6). Title-visible sync points we do act on are `ExecuteCommandLists` (the refresh), queue Signal and Wait, and the `Wait32BitValueX` polls (GDKX-MINE-5).

## 3. What our logs and files show
**Run 225603.** Steady part 20:58:50-21:09:53: 130 five-second `copystat` lines and 650 one-second `host` lines.

| Measure | median | p90 | max |
|---|---|---|---|
| Guard faults per frame (`copystat`, "guard faults") | 302 | 606 | 842 |
| Frames per second (`freeze counters`) | 21.8 | | |
| Blocks made read-only per frame (re-arms) | 429 | 993 | 4,017 |
| Blocks opened by ourselves per frame | 16 | 58 | 253 |
| "Changing protections" ms per frame | 4.8 | 10.0 | 599.3 |
| "Waiting for the guards" ms per frame | 4.3 | 16.4 | 600.5 |
| Write-watch askings per frame / MB walked / ms | 582 / 1,931 / 4.7 | 630 / 2,051 / 5.4 | |
| 4 KiB pages found written by write-watch per frame | 3,499 (about 14 MB) | 6,382 | 9,311 |
| Askings refused per frame / ms | 398 / 1.0 | 451 / 1.1 | |
| All watches per frame: MB checked / of them unchanged | 9,518 / 9,461 (99.4 %) | | |
| Textures per frame: hashed / changed / changes the guard missed | 35.8 / 1.2 / 0 MB | | |

- **Cumulative fault counter** ("title writes that opened a guard told"): 1,178,013 at 21:00:22 and 5,236,653 at 21:08:37, so 4.06 M in 495 s, about **8,200 faults per second**. Of 8,828,139 addresses opened up to 21:09:17, **8,800,732 (99.7 %) were under texture views**.
- **Aliasing:** 2,854,085 blocks were guarded with their other views by 21:08:37, and 508,968 ranges were opened because a view of them was mapped.
- **Soft page faults** of the whole process run at a median of 166 k/s. Most are Windows' own, not ours.
- **Not logged:** the memory class or address of each fault, so the class split below is a census, not a per-fault measurement. That includes the 4.2 s block at title code `+0x4fb05b8` (MAX-HOLDER-2).

**Class census of the title's reservations** (run 081633 `victory.log`, "title memory asked for as protection", same exe). Kinds are after our edits: 0x42000 = placeholder reserve; 0x203000 = commit plus reserve plus our `MEM_WRITE_WATCH`. Decoded with the `[kit-ref:0c95a724]` and `[kit-ref:2ab7229e]` tables.

| Title protection / XMem flags | Size | Kit class | Host form | Tracking today |
|---|---|---|---|---|
| CPU RW + GPU RW, mappable (0x2004 / 0x23) | 3,977 MB (one reservation) | **cached garlic** (CPU cached, GPU non-coherent) | section views | **guards** |
| CPU RW + WC + GPU RW, mappable (0x2404 / 0x23) | 1,795 MB | garlic, write-combined | section views | **guards** |
| CPU RW, `XMEM_CPU` + mappable (0x4 / 0x21) | 16 GB reserve + 9 small groups (64 KiB-7 MB) | CPU-only (GPU cannot see it) | section views | guards only when an alias of a graphics page is guarded |
| CPU RW + GPU RW + coherent (0x22004 / 0x183) | 1,162 + 1,356 MB | onion | private | write-watch |
| CPU RW + WC + GPU RW (0x2404 / 0x283) | 1,277 MB | garlic, private | private | write-watch |
| WC + GPU no-cache (0x42404 / 0x283) | small | fence or command-buffer type | private | write-watch |
| GPU no-access / CPU no-access (0x801 / 0x3; 0x1 / 0x7) | 16 GB; 185 MB | VA placeholders | placeholders | none |

**Title code scan.** Byte patterns, not a disassembler; no code was run. Target: `[game folder]\game_scarlett_master.exe`, 120,181,760 bytes, dated 2026-11-23.
- Imports by name include `XMemVirtualAlloc`, `XMemMapPhysicalPages(Scatter)`, `XMemAllocatePhysicalPages` and `D3D12ConfigureVirtualMemoryX`. **None of `XMemGetWriteWatch`/`Reset`/`Resume` or any `D3DFlush*` appears.** So the title does no write-watch of its own and has no CPU-flush call we could take as an import.
- The `.text` section (0x5f3fa00 bytes) has:
  - a **leaf at RVA 0x4e4b670**: it aligns the address in `rcx` down to 64 bytes, sets the end to `rcx+rdx-1`, then loops `clwb [rcx]` and `add rcx,64` up to the end, then returns. It has 29 `call`s and 4 `jmp`s to it;
  - **five inline `clwb [rax]` loops** stepping 64 bytes at RVA 0x532f1b1, 0x532f1f1, 0x532f231, 0x532f281 and 0x532f2bb. Each takes its size from a call just before it (a per-item loop, likely per mip or per resource);
  - 20 `sfence` and 36 `mfence` byte matches. The three `clflush` matches are false hits (they sit inside `call` offsets).
- **[INF]** The leaf is the title's own form of the kit's CPU-cache write-back. It uses `clwb`, which keeps the line, where the kit's inline version uses a flush. It is what the cached-garlic rule (s1.3) requires of every CPU write to the 3,977 MB pool.

## 4. Which of our traps are needed, by class
| Class (host form) | Kit: what makes a CPU write GPU-visible | Title-visible signal we could use | Trap needed? |
|---|---|---|---|
| Private XMem (onion, garlic, fence/cmdbuf) | submit or wait, plus a GPU invalidate (and sfence for WC) | write-watch bits at submit (what the console itself keeps) | **No trap** (already) |
| **Cached garlic views (3,977 MB)** | title `clwb` write-back of the range, then submit or wait | **`clwb` leaf 0x4e4b670 plus inline loops**: gives (address, size) | **Not needed, if** the hook covers every write. Today: faults, because we do not hook it. |
| WC garlic views (1,795 MB) | `sfence`, then submit or wait | none with a range (`sfence` has no operand) | Needed on the host (no write-watch for sections). It must be lock-free. |
| CPU-only views aliased to a graphics page | as the graphics alias | none | Needed (a write through the CPU alias is a write of GPU data; the kit example shows such aliasing) |
| CPU-only views with no graphics alias | the GPU never reads it (`XMEM_CPU`) | none | **No**: never referenced by a list, so no copy and no guard. Check that `protect_alias` never arms them. |
| Title's CPU read-only aliases | a title write through them would fault on the console | none | **No**: we map them RW (xmem.rs:2120) and then arm and open them as aliases. Mapping them RO, as the console does, removes those protection changes. |
| Writes after submit to data the submission reads | only through a GPU wait on a CPU-written value | `Wait32BitValueX` and queue waits (already polled) | No trap: these are refresh points |

- **What we trap that the kit says we need not:**
  1. Title writes into the cached-garlic pool. The kit makes the title announce each such range with a write-back, and this title does, through one leaf and one inline function.
  2. Protection changes on the title's read-only aliases. On the console they are not writable.
  3. Any arming of CPU-only views not aliased to graphics pages. Expected 0, unmeasured.
- **[INF] The rest needs tracking, but not as a trap held under a lock:** the WC pool, and CPU aliases of graphics pages. Windows offers write-watch only on private `VirtualAlloc` memory, so a view cannot have it. The console's equivalent (`Mmww`) never makes the title wait on another thread.
- **[INF] Share unknown.** 99.7 % of fault addresses are under texture views, and both pools hold textures. So the cached pool's share of the 302 faults per frame is open. Counter C1 below answers it.

## 5. The console-faithful design
1. **Tracking source by class, chosen at reservation** (class is fixed there, `[kit-ref:0c95a724]`):
   - private memory: write-watch at submit (as now);
   - cached-garlic views: the title's `clwb` routine marks [address, len) written in a lock-free dirty set, and the refresh at submit reads it as it reads write-watch bits;
   - WC views and CPU aliases of graphics pages: guards;
   - read-only aliases (mapped RO as on the console) and graphics-free CPU-only views: nothing.
2. **The fault path holds no shared lock.**
   - Per-block atomic state (armed, opening, open). The faulting thread notes "written" and runs `VirtualProtect` for its own block, and for its aliases from a lock-free alias snapshot, with no guards' lock held.
   - Re-arming only by our refresh threads, at submission points.
   - Waits for an opening sleep after 20 ms.
   - This is MAX-HOLDER-2's level 3 (`guard_lock_split`) extended to aliased blocks.
3. **Hot blocks stay open.** A block opened in 3 or more of the last 4 frames is not re-armed and counts as written at every refresh (the PERDRAW-REFRESH-DESIGN rule). Traps then scale with "blocks that change seldom", not with "submissions × hot blocks".

- **Freeze impact:**
  - With (1), no title thread faults on the cached pool at all.
  - With (2), a starved idle-priority title thread inside `VirtualProtect` delays only itself and whoever needs that one block. It never holds the guards' lock that the map call, `victory-aside`, heap-sync and seven other title threads queued on at 21:06:56.
  - The 4.2 s chain of MAX-HOLDER-2 then cannot form, whichever reading of its cause holds (CPU starvation or memory-manager contention).
- **Frame-time impact [INF]:**
  - Cost today is about 4.8 ms of protection changes and 4.3 ms of guard waits per frame, summed over threads, plus fault dispatch. At an assumed 3-8 µs each, 300 faults are 1-2.5 ms of title-thread time.
  - If most faults are in the cached pool, expect -2 to -6 thread-ms per frame, and probably at most about -1 to -2 ms of wall frame time.
  - A hook costs one lock-free range append per call, about 50 ns. The call rate is unknown (C2).
- **Risks:**
  - **Missed writes, giving stale GPU data:** wrong or old textures, flicker, stretched or torn meshes if vertex data lives there.
    - The cause would be a title write to the cached pool that is not written back. On the console such a slip shows only until the line is evicted; on the host it would stay until the next covered write.
    - Mitigation: a verify phase (C3) before any guard is removed, and the guards stay as fallback per class behind a switch.
  - **Patching title code:** bytes must match this exe exactly (check 16 bytes at each site and disable on mismatch). Tail jumps and inlined loops need their own hook points (the inline loops get their range from registers). The loaded `victory-image` must be this file (compare hashes).
  - **Mapping RO aliases RO:** our own writes (DirectStorage workers, landing, `writing()`) must never go through an RO alias address. Otherwise we fault or crash. Route them through an RW view, or keep RW per alias behind a switch.
  - **Hot-block rule:** more bytes copied (GUARD_REST=17000 showed no gain, WORKBOARD 13:30), so it is gated on counters.

## 6. Counters first (diagnostics only, no behaviour change; ride along on the next planned run, no dedicated run)
- **C1, the first counter:** each second, split guard faults, re-arms and protection-change ms **by the reservation class of the block** (cached garlic / WC / CPU-only / other), and by aliased or not.
  - It needs the allocclass gap fixed first: a view must carry its reservation's protection (GDKX-MINE-1 notes the physical note shows `flags 0x0`; `of_virtual` has the data).
  - In the stall dump, also print the faulting address, its class and the thread priority.
  - It answers what share of the about 300 faults per frame (1) removes, and which class the 4.2 s block was in.
- **C2:** count calls and bytes to the `clwb` leaf (RVA 0x4e4b670) and to the five inline loops, by class. Needs a diagnostics-only patch, or a one-run debugger-free probe.
- **C3, the verify gate for (1):** for each guard fault in a cached-garlic block, check whether a `clwb` range covered it before the next refresh that took the block. "Uncovered writes" must be 0 over two runs in different scenes before guards are dropped for that class.
- **C4:** arms and opens on RO aliases and on CPU-only views with no graphics alias. Expected to be non-zero and 0 respectively.
- Start with C1, because it decides whether (1) or (2) matters more. Then do (2) anyway: it is the freeze fix and needs no kit help.

## 7. Open
- Whether the 4.2 s block was cached garlic or WC (C1).
- Whether every CPU write the title makes to the cached pool goes through the leaf or the inline loops. Hand-written stores followed by a separate `clwb` elsewhere would be missed (C3).
- Whether DirectStorage or our own workers write into the cached pool. Those writes are told by `writing()` and are not traps; this log shows 0 DirectStorage writes into title-mapped physical pages.
- Kit silence: no doc says whether the console kernel's write-watch covers `XMEM_MAPPABLE` views of physical pages. `[kit-ref:416c7bcb]` only says "any graphics reserve". My reading is yes.

## Check (second reader, 2026-11-29/30 night; read-only, no kit binaries run; kit GDKX 10.0.26100.9661)
Each cited kit path was opened. My own words throughout. "Not proven" is the default when the support is thin.

**Kit claims**
- **K1, write-watch: the paths are confirmed, the framing over-reaches.**
  - `[kit-ref:09a0da96]` (about line 113): graphics allocations get write-watch automatically when PIX GPU capture is possible.
  - `[kit-ref:416c7bcb]` (about line 122, `Mmww`): bitmaps for graphics reserves, for PIX.
  - `[kit-ref:e95bdd5d]` (about lines 71-73): tracking is suspended during a capture.
  - `[kit-ref:b5daa932]` (line 53): titles are discouraged from the flag, so that tools can use it.
  - But the kit presents write-watch as a **tools** feature. On the console the GPU reads the same memory, so nothing has to track CPU writes for correctness. "The kit's own answer to our question" is therefore an inference.
  - The kit says nothing about faults either way. "Never with faults" rests on GDKX-FREEZE-1 (pages resident), not on these pages.
- **K2, class fixed at reservation, aliases share caching: confirmed.**
  - `[kit-ref:0c95a724]` (about line 172): WC and NOCACHE are fixed at reserve time. Line 123: the graphics protections are also accepted by VirtualProtect on graphics ranges.
  - `[kit-ref:e9704767]`:
    - The call takes **no protection argument**, so the reservation decides it.
    - The remarks (about line 60) require identical caching on every mapping of a page. No attribute means cached.
    - The example maps the same pages into a RW 64K reservation and a RO 2MB reservation, both `XMEM_CPU`.
- **K3, visibility rules: confirmed.**
  - `[kit-ref:2ab7229e]` (about lines 80-100):
    - On Series, all three cached-noncoherent combinations exist.
    - Its four rules: flush before and after, one writer at a time, think in 64-byte lines.
    - It also advises keeping a switch that swaps cached garlic for coherent memory to debug corruption. That fits our "guards per class behind a switch".
  - `[kit-ref:0238014e]` (about lines 291-357):
    - cached noncoherent: CPU flush, then GPU flush;
    - WC: a write barrier, then GPU flush;
    - coherent: GPU flush only;
    - the driver flushes nothing for you.
  - `[kit-ref:3f277511]` (the "Cache coherency" section from about line 106): the GPU caches are non-coherent.
- **K4, inline CPU flush: confirmed.** In `[kit-ref:bde48fb1]` about lines 4378-4405, `D3DFlushCpuCache` is inline: a fence, a per-line flush loop, then a fence. Only the whole-cache variant is an exported declaration (about line 4417).
- **Kit silence, new.** No doc covers non-temporal stores into cached-noncoherent memory. The only hits are intrinsics tables and a bandwidth table. A title that fills cached garlic with streaming stores needs only a store fence, with no clwb. **[INF]** That is a real hole in the clwb-only design.

**Title code claims**
- **Confirmed by my own byte scan** of `game_scarlett_master.exe`; no code was run.
  - The leaf at RVA 0x4e4b670 aligns rcx down to 64, takes the end as rcx+rdx-1, loops `clwb [rcx]` by 64, then returns.
  - It has exactly 29 direct calls and 4 direct jumps.
  - The five `clwb [rax]` sites are present; their 0x66 prefix sits one byte before each listed RVA.
- The import list contains no `XMemGetWriteWatch*` or `D3DFlush*`. I did not re-derive this.

**Census claims (re-counted from run 081633's "asked for as protection" lines)**
- The protections are: 0x1 ×1, 0x2004 ×2, 0x22004 ×2, 0x2404 ×2, 0x4 ×11, 0x42404 ×1, 0x801 ×1.
- **There is no read-only reservation.** That would be 0x2 for CPU RO, or a graphics RO without CPU RW.
- **The "title's read-only aliases" item is refuted for this title.** There are none to map RO, so that item removes nothing. Drop it, or keep it only behind C4.
- **Partly refuted, kit-based [INF]: CPU-only aliases of graphics pages.**
  - The CPU-only reservations (0x4) are cached. The kit's identical-caching rule therefore lets them alias only **cached** pages, which is the 3,977 MB pool. It never lets them alias the WC pool.
  - So the "CPU alias, title signal is only a store fence" row is wrong if the title follows the kit. Those writes fall under the clwb rule, possibly flushed through the CPU alias address.
  - Our map logs were not checked to confirm which pools the 0x4 views alias.

**Log claims** (302 faults per frame, 99.7 % under texture views, 429 re-arms, 4.8 ms of protection changes): not re-derived. They are consistent with MAX-HOLDER-2's counters.

**Code claims** (checked at `3b20f0cdd`)
- `show` maps every view `PAGE_READWRITE` (xmem.rs:2110-2124): **confirmed.**
- `on_write` (watch.rs:4670-4775), the guards' take at 4731, `open` (3624) and `unguard` (3810-3844, all `VirtualProtect` calls under the lock): **confirmed.**
- `open_alone_here` (3761) excludes aliased and arming blocks: **confirmed.** So today's split does not cover aliased faults.
- **`VICTORY_OPEN_ONE_VIEW`** (watch.rs:1988; not set in 225603) already lets an aliased fault open only the faulting view, after clearing the aliases' notes. The design should name it as an existing step toward (2).

**Does the design stop the 4.2 s freeze?**
- **(1) clwb tracking:** only if the 36700 block was cached garlic **and** every write to it is written back by the leaf or the inline loops. Both are unknown (C1, C3).
  - Risk of missed writes: streaming stores, title writes that rely on natural eviction on the console, and patching title code.
  - **Verdict: not a freeze fix. It is a perf lever gated on C1-C3.**
- **(2) lock-free fault path including aliases:** stops the convoy whatever the cause, so it is **the** freeze fix.
  - The aliased half is not built, and it has a lost-write precedent (Biskwit 7dfa5eb9).
  - The unaliased half exists today as `guard_lock_split` (MAX-HOLDER-2 level 3).
  - **Verdict: right direction. Proven only for unaliased blocks, by the existing split tests.**
- **(3) hot blocks stay open:** cost unknown, and GUARD_REST=17000 gave nothing (WORKBOARD 13:30). **Not proven.**
