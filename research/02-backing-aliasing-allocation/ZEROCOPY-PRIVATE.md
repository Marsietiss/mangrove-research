# ZEROCOPY-PRIVATE: bring the title's non-view memory into in-place landing (design, 2026-11-30)

What was done: design only. No code edit, no build, no cargo, no game, no card test, no post, no push. Worktrees were read, not touched.

Sources, in the order used:
- The code graph `W\docs\graph\src-current\graphify-out\graph.json` (snapshot), for callers and callees. Every line cited below was checked in the worktree.
- Z/ = `W\build-zerocopy\crates\victory-gpu\src\` (branch `max/zerocopy-z1`, head bfed02242). H/ = `W\build-zerocopy\crates\victory-hle\src\`.
- The kit, GDKX 10.0.26100.9661. Pages were found through the kit graph and read in `[kit-dir:52e6d8ab]`. The kit text is given in my own words only; nothing from it is copied here.
- Exa web search. Results are untrusted, and each one is cited by URL.
- Logs:
  - C2 = count run 2, `W\rel045-dev2-check\Mangrove-0.4.5-dev.2-proof\bvh-runs\20261130-225710-mangrove-series-s-play\victory.log` (in play from 20:58:12 to 21:00:05 UTC).
  - Census logs (xmem at info): run 142909 (`W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\20261130-142909-max-batch9g-series-s-play\victory.log`) and run lowram7000 (`W\bvh-runs\20261129-081633-exp-lowram7000-series-s-play\victory.log`).

Labels:
- KIT: what the kit says, with the page named.
- MEASURED: on this PC, by us. The source is named: a log, a test, or a code comment that records a measurement.
- THEIRS: a tester or another project, not checked by us.
- DESIGN: a proposal.
- GUESS: my reading, not tested.
- A named blank looks like {NAME}: a number that has not been measured yet, followed by the count that fills it.

---

## 0. Verdict

**Do not re-back all title memory. Take the other route first: open the title's own `XMemVirtualAlloc` heaps in place where they are, as private memory, and keep the kernel's write watch on them.** Re-backing with sections is kept for two narrow uses. It is not the main route.

What goes where:
- **Route P (pick).** The 5 large `XMemVirtualAlloc` heaps, called **class A** below.
  - They are private, write-watched and committed whole at boot: about 2.64 GB of GPU-visible memory [MEASURED, census].
  - Each is opened in place in 2 MiB parts at the title's own address. The opening is the existing `inplace::place_part` / `private_whole` path, Z/inplace.rs:120-131 and 842-852.
  - The testers' rules apply (fully committed, plain, a check after each open, close before any call that changes backing). Two changes for Windows:
    - The check after open must not store into title memory (R3-8). It is replaced by a read check at open and a read-back of the first landing (section 4, P2).
    - The title's `VirtualFree` and `VirtualProtect` (and `VirtualAlloc` over the range) are taken over, so a part is closed before the call reaches Windows.
  - First stage: the write-combined GPU-optimal heap (1,277 MB), behind a launch switch, default off.
- **Re-backing, use 1.** Later and only after a count: the `XMemAllocDefault` blocks that have no write tracking at all today, called **class B**.
  - This widens the existing `VICTORY_GUARD_UNWATCHED` path (H/modules/xmem.rs:350-410).
  - It brings risk: moving such blocks below 2^37 was the suspect of the ground flicker under `VICTORY_WATCH_LARGE_XMEM=1` [MEASURED, WORKBOARD 11-28 16:24-19:18].
- **Re-backing, use 2.** A Wine/Proton route, if one is wanted. There, write watch is itself fault-based (section 3), so re-backing costs little extra.
  - Re-backing is also the Windows fallback, if count P0 shows that the title protects or frees inside class A often.

Why not re-back everything:
1. **[MEASURED + Exa] The write watch would be lost.**
   - Views cannot be write-watched. GetWriteWatch takes only memory reserved by `VirtualAlloc` with `MEM_WRITE_WATCH` (https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-getwritewatch). Our layer meets the same refusal (Z/watch.rs:9-15, 1506-1510).
   - Re-backed heaps would therefore move to our 64 KiB guards: one fault, one opening and one re-arm per written block per frame, about 19 µs of thread time per block (section 3).
   - Tracking would also get 16 times coarser than the write watch's 4 KiB parts. With the coarser unit, 29 MB written a frame made most of 114 MB copied [MEASURED, Z/watch.rs:45-51].
   - The coherent heaps are what the title's CPU writes, and they would pay that on every block it writes.
2. **[MEASURED code + THEIRS] The split the testers found does not happen silently on Windows.**
   - On Windows, the OS refuses to decommit, release or protect pages inside an open part, with error 87 [MEASURED with the software adapter, Z/inplace.rs:33-36; THEIRS POMXARK T7].
   - The silent split (card and CPU on different pages) was seen on Proton only [THEIRS, gabrielecabrini #4425, 23:25 and 23:34].
   - On Windows the danger is a title call that fails, and our own hook can close the part first.
3. **[MEASURED] Private heaps have one address per page.**
   - C2: every in-scope view block (4,329 of 4,329) sits on a section page that more than one title address shows.
   - REVISION 3's R3-10a says that such a block is not leased.
   - Class A has none of this.
4. **[MEASURED] The write watch keeps working with a part open, and does not see the card's stores.**
   - With a heap open on write-watched private memory, the card test found 3,163 pages written, 0 missed and 0 named that were not written.
   - It named 0 pages for the card's own write (MAX-LOWPRIVATE-1 §4b, RTX 5080).
5. **[KIT] Re-backing changes what the title can see; route P does not.**
   - `XMemVirtualQuery` and `VirtualQuery` would report `MEM_MAPPED` (kit page xmem_basic_information).
   - A decommit would have to be faked, because Windows cannot decommit pages of a view.

**Expected share brought into scope (MEASURED inputs, GUESS reading):**
- In C2 (256 lists, 94 count lines in play), flagged pieces a frame:
  - in scope: 651 (455-840);
  - not view memory: 525 (359-704);
  - class: 103;
  - lazy: 97.
- In scope is therefore 47 % of flagged pieces, and not view memory 38 %.
- CPU merges a frame: 927, of which 504 (54 %) are not through a view.
- Route P can bring in at most the not-view share:
  - scope rises from about 47 % to at most about 85 % of flagged pieces;
  - at most about 54 % of the CPU-merged pieces, which at 256 lists is about 11-15 ms of the 20-27 ms copy-back, if copy-back time follows pieces [GUESS];
  - all of this before the stores design's {BAR} and its other gates.

**Confidence:**
- In the route: medium-high. It rests on code, the kit and measured card behaviour.
- In the share: low-medium.
  - C2 does not split the not-view pieces by what backs them; that is count P0 (section 4).
  - The only evidence on where they lie: 882 of 888 copy addresses in C2's "refreshes under other copies' writes" lines fall in the 1,277 MB write-combined private heap, and 6 in the coherent heap [MEASURED, C2]. Those lines list the top 4 copies each, so they are not a census.

**Flag for the stores design (not mine to settle):**
- R3-10a, taken literally, leases no view block in this scene, because C2 shows every in-scope view block shown twice [MEASURED].
- The WORKBOARD (23:00) reads the same number as "lease by section page is mandatory".
- One of the two has to give. If R3-10a stands, the private heaps of route P are the only leasable memory in C2.

---

## 1. Today's backing (code, then sizes)

### 1a. Every allocation path, and what it ends as

| Path (H/modules/xmem.rs) | Backing on the host | Write tracking | Seen by victory-gpu as |
|---|---|---|---|
| `XMemVirtualAlloc`, base null, not a 64K placeholder (133-263) | `VirtualAlloc2` with `MEM_RESERVE` (+ `MEM_COMMIT` as asked) and **`MEM_WRITE_WATCH`** (180-189), address within 4 GiB..2^37 (122-131) | kernel write watch | `title_memory_allocated` (231), memory class (242), not view memory |
| `XMemVirtualAlloc`, base given (a commit into a reservation) | `VirtualAlloc2` commit; the reservation's watch carries over | same | same |
| `XMemVirtualAlloc`, `MEM_64K_PAGES` reserve with no commit (162-175) | **placeholder** reservation; `XMemMapPhysicalPages` fills it with views of pagefile sections made `SEC_RESERVE` (994-1071; `SEC_COMMIT` on Wine, 1019) | our guards (Z/watch.rs:9-27) | **view memory** (`title_memory_view`) |
| `XMemAllocDefault` with the 32-bit bit (530-544) | through `XMemVirtualAlloc`: private and watched | write watch | class unknown (`title_memory_protection_unknown`) |
| `XMemAllocDefault`, other (553-589) | **the Rust global allocator (process heap)**; private, **not watched**, no notice to victory-gpu. With `watch_large_xmem` on (off in C2) and 1 MiB or more: its own watched private reservation (421-445, 557-572). The FidelityFX block of 0x1420000 with `VICTORY_GUARD_UNWATCHED=1` (off in C2): a view of its own section (350-383) | none (refused: `writes` returns `None`, Z/watch.rs:1510-1516) | not view memory |
| `XMemAlloc` (488-499) | the title's own hook (`xmem allocation hooks found=true` in run 142909) | that of the memory it carves from | — |
| The title's own kernel32 `VirtualAlloc`, `VirtualProtect`, `VirtualQuery` | the host's own functions, bound directly (H/lib.rs:65-81, H/host.rs:77-96; xmem overrides `VirtualFree` only, xmem.rs:2592-2597) | none | — |
| The title's `VirtualFree` | `title_virtual_free` (2575-2590): tells victory-gpu (freed, write-combined released, protection freed), then the host's `VirtualFree` | — | — |

- KIT: memory from `VirtualAlloc` reports `XMEM_CPU` (kit page xmem_basic_information, *XMemFlags*). So the title's own `VirtualAlloc` memory is not graphics memory by contract.

### 1b. Sizes

C2 does not log these: its `VICTORY_LOG` leaves xmem at warn (C2 env.txt) [MEASURED]. The census below comes from the two runs that logged xmem at info. Both give the same boot allocations at the same addresses, so the layout is deterministic at boot. Only the 1st, 2nd, 4th... call of each kind is logged, so counts are lower bounds.

| Allocation (protection / XMem flags) | Address + size | Backing | Kit class (in my words, from MAX-GDKX-TRACKING-1 §2) |
|---|---|---|---|
| 0x22004 / 0x183 | 0x900000000 + 1,162 MB | private, watched | CPU+GPU read-write, coherent ("onion") |
| 0x2404 / 0x283 | 0x948a00000 + 1,277 MB | private, watched | write-combined, GPU read-write, GPU-optimal bandwidth ("garlic") |
| 0x22004 / 0x183 (2nd) | 0x998800000 + 194 MB | private, watched | coherent |
| 0x2004 / 0x283 | 0x9b6000000 (run 142909) or 0xaaea00000 (run lowram7000) + 4.7 MB | private, watched | cached non-coherent |
| 0x42404 / 0x283 | 0x998700000 + 64 KB | private, watched | write-combined, GPU no-cache (fences and labels: uncached class, out) |
| 0x4 / 0x181 (x2+) | 20 + 13 MB | private, watched | CPU only |
| 0x2404 / 0x23 placeholder | 0x18f8900000 + 1,790 MB | views | write-combined, mappable (**the in-scope pieces of C2 are all this class**) |
| 0x2004 / 0x23 placeholder | 0x1800000000 + 3,977 MB | views | cached non-coherent, mappable |
| 0x801 / 0x3 placeholder | 0x500000000 + 16 GB | views | GPU address-space reservation |
| 0x1 / 0x7 placeholder | 0x2fbe0000 + 185 MB | views | 32-bit graphics |
| 0x4 / 0x21 placeholder (x256+) | 16 GB + small ones | views | CPU only, mappable |

- MEASURED: class A = 1,162 + 1,277 + 194 + 4.7 + 0.06 ≈ **2,638 MB in 5 GPU-visible private allocations**, all made at boot and committed in the same call that reserved them. No commit into an existing reservation was logged: no line has host kind 0x1000.
- MEASURED: class B (`XMemAllocDefault` blocks on the process heap) is not logged anywhere. Its size and count are blank: {B_BLOCKS}, filled by P0-5.

### 1c. The count build's "not view memory" class

- Code [MEASURED]:
  - `why::NOT_VIEW` means "not a page that a view of the title's sections shows: private memory, or nothing mapped" (Z/host/inplace_land.rs:166-170).
  - It is set when `ensure_twin` finds no view bytes (876-893), or when `page_sections_shown` returns `None` for the piece's title page (1570-1607, from Z/inplace.rs:499-512).
  - Class and lazy are decided before it (1544-1567). So **every not-view piece already passed the class rule**: it is neither uncached nor all GPU read-only.
- C2 per frame, 94 lines from 20:58:30 [MEASURED]:
  - flagged / declared, not view memory: 525 / 2,462 (flagged 359-704). The 690 in the brief is the peak window, 20:58:37-51.
  - CPU merges: 927 pieces, 423 of them "view memory" (the landing went beside, Z/land.rs:793).
  - So 504 (54 %) were not. Some of these are merges whose place is unknown and are counted as "not view" (Z/shadow.rs:1537-1543), so 54 % is an upper bound for private memory.
- C2 copy-back [MEASURED]:
  - 17.3-29.1 ms and 16.8-39.9 MB a frame, over the 23 frame lines in play;
  - copies up 8.5-18.3 ms, 48.8-99.2 MB.

---

## 2. What the layer relies on that private memory gives and views do not

Consumers are from the graph and were checked in the worktree. "Route P" means private memory opened in place; "re-back" means a section view.

| Mechanism | What relies on it now (graph; Z/ or H/ lines) | Private (route P) | View (re-back): how, and at what cost | What the title could notice (kit page) |
|---|---|---|---|---|
| **Write watch, asked with reset** | Kernel asking: `watch::kernel_written` (Z/watch.rs:677 in the graph), called by `writes_with` (1479-1543), `ask_rest` and `ask_run`. The journal, through `watch::writes` (1472), is read by: `texture::refresh_timed`; `shadow::merge_under_writes`, `update_free` and `stale_pages`; `memory::bring` and `possible`; `watch::track` and `ask_early`. The flag is set at H/xmem.rs:186-188 and 439 | **kept**. The watch still names title writes with a part open, and names nothing for card stores [MEASURED, MAX-LOWPRIVATE-1 §4b] | **lost**. GetWriteWatch takes only `VirtualAlloc` write-watched memory (Exa, learn.microsoft.com getwritewatch), and Windows refuses an asking on a view (Z/watch.rs:1506-1510). Replaced by our guards, which the consumers do not notice: `writes(…, guarded=true)` falls back to `guard()` (1512-1519). Cost: section 3 | None. The title imports no `XMemGetWriteWatch`/`Reset`/`Resume` [MEASURED by another agent, MAX-GDKX-TRACKING-1 §3, not re-derived]. The kit's write tracking is the title's own API (kit page xmemgetwritewatch), so nothing here has to be emulated |
| **Our guards** (read-only plus our exception handler) | `watch::guard` (Z/watch.rs:3629 in the graph; 77 edges), cover and open across every view, `faultbook`, `titlewrite`, texture guards (Z/watch.rs:2141) | not used on class A | used, as for every view today. The title's view would be guarded at 64 KiB | The title's own `PAGE_GUARD` passes through (H/xmem.rs:98-101). On a view the protection must fit the view's access (Exa, learn.microsoft.com virtualprotect) [GUESS: map with full access, then it does] |
| **Large pages** | none: the 2 MiB and 64 KiB bits are dropped (H/xmem.rs:91-97, 172), and only the 2 MiB alignment is kept (144-148) | no change | no change: the alignment comes from the address requirements of `MapViewOfFile3` (Exa, learn.microsoft.com mapviewoffile3 and mem_address_requirements), or from a placeholder replaced by the view, as xmem does now for physical pages | KIT: on the console, 64 KiB and 2 MiB pages are given at allocation time and not zeroed (kit page system-memory-details, "Memory partitions"). Timing only: the host faults pages in at first touch in both cases |
| **Decommit by page** | `title_virtual_free` → `title_memory_freed`, `_write_combined_released`, `_protection_freed` (H/xmem.rs:2575-2590), then `inplace::title_memory_freeing` through `title_memory_changed` (Z/watch.rs:6490-6500) | Windows refuses it inside an open part (error 87, Z/inplace.rs:33-36). Route P closes the part first (section 4) | Windows refuses it on a view: committed pages of a view cannot be decommitted with `VirtualFree` (Exa, the MapViewOfFile remarks quoted at forum.odin-lang.org/t/601). **It must be faked**: keep the pages, answer success, and make the range no-access on the title's view [DESIGN]. Commit is then not given back | KIT: the title may decommit (kit page xmemvirtualalloc, remarks on `VirtualFree`); content after a recommit is not promised (same page: neither zeroed nor kept). A faked decommit keeps the bytes, which the contract allows. `VirtualQuery` would show committed where the console shows reserved |
| **Release** | the same path | refused inside an open part; route P closes it first | `UnmapViewOfFile` of the title's view. The section stays alive while our view or our parts hold it, so a card store into freed memory goes to old pages the title no longer sees [DESIGN; the "cannot split" property] | KIT: freed memory may be reused at the same address (kit page xmemvirtualalloc). Covered by a lease key with a serial (R3-10a) |
| **Protection changes** | the title's `VirtualProtect` goes to the host directly (H/host.rs:77-96); our own calls are in watch, lazy and the probe | Windows refuses them inside an open part (error 87) unless closed first. A part also needs the range read-write to open (`private_whole`, Z/inplace.rs:842-852): a CPU read-only range cannot be landed in place by route P | Allowed on the title's view while a part is open on our view ("pages outside the opened part are free to change", Z/inplace.rs:35-36 [MEASURED with the software adapter]). The card goes on storing through our view, as the console's GPU protection is separate from the CPU's | KIT: the title may change protection of graphics memory, including the GPU bits (kit page xmemvirtualalloc, *PageProtection*) |
| **Reserve, then commit** | `XMemVirtualAlloc` with a base; none logged for private memory (section 1b) | as now | a `SEC_RESERVE` section with its views committed on demand: the pattern xmem already uses for physical pages (`Section::window`, `commit_shown`, H/xmem.rs:660-722). The cost is one commit call per run | none |
| **Address reuse** | `VIRTUAL_BLOCKS` (H/xmem.rs:60, 75-89); section handles are reused (Z/inplace.rs:398-421) | the lease key is (allocation serial, offset >> 16) [DESIGN]; one address per page | the key is (section serial, offset >> 16), as R3-10a | none |
| **Working set and commit** | `XMemGetWorkingSetStatistics` uses our own counters, not the process's (H/xmem.rs:2497-2550). Parts lock their pages (C2: 230 MB locked) | an open part locks its pages at the title's address | an open part locks our view's pages. A `SEC_COMMIT` section charges commit when made, as `MEM_COMMIT` does today. A heap opened on the section itself left 239 MB of commit per 256 MiB after the process ended (Z/inplace.rs:242-251, [MEASURED]), so it must be opened on a view, as today | KIT: the statistics are the title's own figures (kit page system-memory-working, XMemVirtualQuery/XMemGetWorkingSetStatistics). None, since ours do not change |
| **Type in queries** | our `XMemVirtualQuery` forwards the host's answer (H/xmem.rs:297-323); its only caller is the BVH builder, which reads flags and state (code comment) | `MEM_PRIVATE`, as now | `MEM_MAPPED`, which `XMemVirtualQuery` would fake to `MEM_PRIVATE` [DESIGN]. The title's own `VirtualQuery` would show `MEM_MAPPED` unless we take that call over too | KIT: the query reports Type (`MEM_PRIVATE` / `MEM_MAPPED`) and an allocation base (kit page xmem_basic_information); the query is a diagnostic (kit page system-memory-working) [GUESS: unused by this title beyond flags and state] |
| **One address per page** | lazy landing relies on it (`title_memory_private`, Z/lazy.rs:27-33; only `XMemAllocDefault` watched blocks), and R3-10a | yes | yes for the title (one title view), plus our view, which is not counted among the title's views (Z/inplace.rs:769-807) | — |
| **Contents at first use** | — | zero (host) | zero (a pagefile section) | KIT: not promised either way (kit page xmemvirtualalloc, note at the top and remarks) |

Summary of the table:
- Re-backing has one real Windows advantage: the title's protect and free calls never meet an open part. Route P must close the part first, and a title thread then waits for its fence (section 4, risk R-P1).
- Re-backing gives up the write watch, gives 64 KiB tracking, and must fake decommit and the query type.

---

## 3. Write tracking on views: what it would use, and what it costs a frame

What the stores design needs: every title CPU write into a card block becomes a pull-list page before the next take (R3-1, R3-2 W1/W2). The journal supplies this for every kind of memory. Only its source differs: write watch or guards.

| Option for re-backed memory | How | Cost a frame (MEASURED units, DESIGN sums) |
|---|---|---|
| **Guards** (what views use now) | A copy leaves each 64 KiB block it took read-only. The title's first write faults; the block is noted and opened. The next copy that takes it arms it again (Z/watch.rs:9-27) | From C2's guard line (medians of 94 in-play lines): 358 protection changes outside the lock; the guards' lock waited 3.17 ms over 256 takes; waits for an opening 1.92 ms over 103; aliased faults 175.5, costing 0.43 ms of notes plus 0.99 ms of changes (**about 8.1 µs a fault**); arming 213 views took 2.35 ms (**about 11 µs a view**). **So each 64 KiB block the title writes in a frame costs about 19 µs of thread time, plus lock waits.** Re-backed class A would add {W_A} × 19 µs, where {W_A} = distinct 64 KiB blocks of class A the title writes a frame (P0-4). At 500 blocks that is about 10 ms of thread time [GUESS for the 500] |
| ...and a 16 times coarser unit | A guard opens 64 KiB; the write watch names 4 KiB parts (Z/watch.rs:45-55) | MEASURED (code comment, run cpu-2 of session play-1125-0203): at 64 KiB, "29 MB written" a frame meant most of 114 MB copied. Re-backing would bring that back for class A's writes: {COPY_UP_A} grows by up to 4 times |
| **A journal of declared writes** | Only writes we make or see are declared now (`writing`, `landed_beside`, DirectStorage). The title's plain stores give no call to hook. The `clwb` routine found in the title's code (MAX-GDKX-TRACKING-1 §3) gives ranges for cached-garlic writes only | Not available for class A's coherent and write-combined heaps [GUESS: those writes go through no `clwb`] |
| **Nothing for card-owned blocks** | Skip tracking. Either snapshot every page of every card block at each take, or let the card compare the title's block in place against the twin | Snapshot: about 700 candidate pieces × 64 KiB ≈ 45 MB a take, and C2 has 6 counted plans a frame, so ≈ 270 MB a frame of CPU copying [DESIGN arithmetic from MEASURED counts]. No. In-place compare on the card: 45 MB at 45 GB/s (GATE TEST 2) ≈ 1 ms a take, about 6 ms of GPU a frame, and it reads at execute time rather than at the take, which breaks R3-1's tests 1 and 2. No |
| **Keep the write watch (route P)** | class A stays private | **No change** from today. For scale, the only asking cost printed in a game: 3.74 ms a frame for 3,428 MB walked over the 185 MB slice (run 142909) [MEASURED]. Bench: about 0.5-0.6 µs a MB idle and 3.5-4.7 µs a MB with busy cores, plus about 15 µs a call (MAX-LOWPRIVATE-1 §7) [MEASURED]. Class A's asking cost today is not printed: {WW_A_MS}, P0-4 |

- MEASURED: the same trade was tried in the other direction on the 185 MB 32-bit slice (`VICTORY_LOW_PRIVATE_WATCH`, from views to private).
  - In run 141539, protection changes fell from about 440 to 168 a frame, and guard waits from 2.6-3.4 to 1.86 ms.
  - The asking cost 3.74 ms a frame, over the 2 ms bar, and the switch was parked (WORKBOARD 14:34).
  - The route times are not a matched pair: on, 43.2 ms at 6.9k draws (6.27 µs a draw); off, 35.7-36.6 ms at 5.05-5.5k draws (6.62-7.07 µs a draw) (WORKBOARD 13:59 and 14:34).
  - THEIRS (tikD1337, [#3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556)): a second rig saw no frame-time gain from the same switch.
  - On that slice guards and the write watch were within a few ms of each other. That slice is mostly title-written views of constants; class A is larger and its write rate is unknown. So the answer for class A is {W_A} against {WW_A_MS}, and P0-4 prints both.
- GUESS, Wine: Wine implements the write watch with page protection, faulting writes to clear a flag (Exa, https://www.winehq.org/pipermail/wine-cvs/2009-January/052359.html). So on Wine the write watch already costs a fault per page, and re-backing loses little there.
  - This also explains THEIRS: "2,854 MB private not committed whole or guarded" and parts that silently "detach" on Proton (gabrielecabrini #4425, 23:09 and 23:34). Under Wine, write-watched heaps look guarded.
  - So route P must stay off on Wine (`on_wine()`, H/xmem.rs:37-48).

---

## 4. Staged plan

Nothing moves before the count. Every stage is behind a launch switch, default off. With the switch off the code is unchanged; this has to be checked byte for byte (a test that the off path makes no new call).

### P0. A count-only build (no behaviour change) [DESIGN]

- Basis: a small branch from bfed02242. Counters print only at `VICTORY_INPLACE_LAND=count`.
- xmem tells victory-gpu each allocation with a serial number, its kind and its flags. The `allocclass` registry is off outside diagnostics builds (Z/allocclass.rs:14-15), so a light registry of our own is needed.

| # | Counter (a frame unless said) | Answers |
|---|---|---|
| P0-1 | Not-view flagged / declared pieces and bytes, **by backing**: class A per allocation (the 5, by serial, with class wc / coherent / non-coherent / uncached); class B by block size (< 64 KiB, 64 KiB-1 MiB, ≥ 1 MiB) and by above or below 2^37; other private (no record); nothing mapped | how much of the 38 % each route can reach |
| P0-2 | The same split for **CPU-merged pieces, their bytes and their landing ms** (the relay looks each piece up once) | the copy-back ms each route can reach ({SHARE_A_MS}, {SHARE_B_MS}) |
| P0-3 | For class A: the distinct 2 MiB parts the flagged pieces need, and how many pass `private_whole` (asked once per allocation per second, or after the title changes it) | route P's coverage ceiling and locked MB |
| P0-4 | Per class A allocation: 4 KiB pages the write watch names a frame, **distinct 64 KiB blocks named** ({W_A}), asking ms and MB walked ({WW_A_MS}); printed with "re-backing would add about {W_A} × 19 µs" | re-backing's tracking cost against today's |
| P0-5 | Class B registry: every `XMemAllocDefault` block of 64 KiB or more (count, MB, by attribute memory type); the flagged pieces in them | {B_BLOCKS}, and whether class B matters |
| P0-6 | Title calls into class A, by kind: `VirtualFree` decommit / release (already through `title_virtual_free`); `VirtualProtect` and `VirtualAlloc` (new kernel32 overrides in the xmem module that count and forward unchanged); `XMemVirtualAlloc` with a base inside. Also our own protection calls into class A | how often route P's hook would have to close a part (risk R-P1) |

- **The run that reads it:**
  - Count run 3 is eye-free and can ride in a batch.
  - Settings as C2: 256 lists, `UNIFIED_BACK=0`, `INPLACE_LAND=count`, the shop front, `alt` for a minute.
  - The line is "not view memory by backing" (P0-1/2), read about 60 s into the world, together with P0-4/6 (once a second).
  - The question is answered when P0-1 and P0-2 have held for 30 s; STOP-RUN then.

### P1. Card tests (`build-zerocopy-gate`, ignored tests, no game on the card) [DESIGN]

Memory for all tests: `VirtualAlloc2(MEM_RESERVE|MEM_COMMIT|MEM_WRITE_WATCH)`, 512 MiB, read-write, the kind class A has. Parts are opened at the title's address with `OpenExistingHeapFromAddress1` (`From::Part`), 2 MiB and 64 KiB.

| Test | Pass |
|---|---|
| T1 gate race (TEST 1) and the mix race (G2, 8 parts) over private parts | 0 CPU stores undone, 0 owned dwords missing, 3 × 5,000 landings |
| T2 bus rows (1 run, 2 runs, 8 runs, mix) | within about 10 % of the section rows (ZEROCOPY-GAP §P3) |
| T3 write watch with parts open and the store pass running | title writes named exactly; card stores named 0 |
| T4 inside an open part: `VirtualProtect`, `VirtualFree(MEM_DECOMMIT)`, `VirtualFree(MEM_RELEASE)` | error 87. After the heap is released (after its fence): success. A page outside the part: success with the part open |
| T5 decommit, recommit, reopen after a close | card and CPU see the same page (no split on Windows) |
| T6 open cost per 2 MiB and per 64 KiB part, 256 parts; working-set growth | numbers for the budget |
| T7 the checks of P2 (read at open; read-back of the first landing) | pass on Windows. Under Wine they must catch a detached part (THEIRS case) |

### P2. Route P, stage 1: the write-combined GPU-optimal heap (1,277 MB) [DESIGN]

Switch `VICTORY_INPLACE_PRIVATE=wc` (launch only; default unset = 0; off on Wine). Changes on top of the stores design (REVISION 3):

1. **Scope.** A not-view piece in a class A allocation of class write-combined is a candidate. `ensure_twin` accepts it (Z/host/inplace_land.rs:876-893), and the scope pass resolves it through the allocation registry instead of `page_sections` (1570-1607).
2. **Key.** (allocation serial, offset >> 16). A page has one address, so "shown twice" never applies.
3. **Parts.** `place_part` at the title's address (Z/inplace.rs:120-131), with `private_whole` asked at open; bound through the slot table as in ZEROCOPY-GAP §P9. A part over a range that is not read-write is not opened, and that is counted.
4. **Checks after open.** None of them stores into title memory; R3-8 forbids a store of our own into a title page.
   - (a) At open, the card reads 64 dwords of the part and the CPU reads the same ones. They must agree, with one retry, else the part is barred.
   - (b) After the first landing into a part, the CPU reads back the dwords the pass stored and compares them with the twin, leaving out pages the write watch names since the take.
   - A mismatch merges those pieces on the CPU, closes the part, bars it, and counts.
5. **Hook.** This is R3-4's pre-hook, extended to the calls the title makes on class A:
   - Sites: `title_virtual_free` (H/xmem.rs:2575, before 2578), and new kernel32 overrides of `VirtualProtect` and `VirtualAlloc` in the xmem module, plus `XMemVirtualAlloc` with a base inside class A.
   - For a range touching open parts: mark the blocks CHANGING, wait with no lock of ours held for the passes queued into those parts (250 ms limit), release the parts' heaps after their fence, then forward the call.
   - Counters: "title calls that closed parts", and "error 87 returned to the title", which must stay 0.
   - Our own protection calls never go through the override, because they call the host directly.
6. **Write tracking.** Unchanged: the write watch. The card's stores are already declared to the journal (R3-2 W8 and `wrote`). T3 shows they need no masking.
7. **Classes.** Write-combined uses R3-9's row: "store as is", and 2d for partial dwords.

- **The run that judges it:**
  - The stores design's run (its section 7, with F6 and R3-5e), plus phases with `VICTORY_INPLACE_PRIVATE` off and `wc`.
  - The answer lines: copy-back ms and MB; "not view memory" flagged out of scope (should fall by P0-1's class A wc share); title calls that closed parts; error 87 returned (must be 0); check failures (must be 0 on Windows).
  - STOP-RUN as soon as two A/B pairs agree.

### P3. Route P, stage 2: the coherent heaps (1,162 + 194 MB)
- Only after P2 passes, and only if P0-1 shows flagged pieces there.
- Coherent takes R3-9's "store as is" row. GUESS: the title's CPU writes these heaps heavily, so watch R-P1 (P0-6) and the pull volume.

### P4. Class B, only if P0-5 shows a real share
- Re-back blocks of 1 MiB or more as views of their own `SEC_COMMIT` section below 2^37, using the `alloc_guarded_unwatched` path widened (H/xmem.rs:350-410). Switch: `VICTORY_XMEM_SECTION_BLOCKS`, default 0.
- MEASURED precedent, cross-launch and not a pair: the one FidelityFX block re-backed this way.
  - It removed a shadow staircase.
  - Prep went 40.1 to 34.5 ms and copies 111 to 90 MB (WORKBOARD 18:25, run 20261127-181936).
- MEASURED risk: putting such blocks below 2^37 another way (`watch_large_xmem`) gave ground flicker and was turned off. An eye test is needed.

### R. Re-backing class A, only as a fallback
- When: if P0-6 shows the title's protect or free calls into class A often enough that closing parts costs more than in-place landing saves, or for Wine.
- Form: at `XMemVirtualAlloc` time, a `SEC_COMMIT` section and the title's view at the same address requirements (a placeholder replaced by the view). Our own view is used for parts. Tracking by guards; decommit faked; release = unmap the title's view; `XMemVirtualQuery` Type faked to `MEM_PRIVATE`.
- The decision rests on {W_A} × 19 µs against {WW_A_MS}, and on the copy-up growth ({COPY_UP_A}).

### What could make the title behave differently, and the test for each

| # | Route | Risk | Test |
|---|---|---|---|
| R-P1 | P | The title's `VirtualFree` or `VirtualProtect` inside an open part fails with error 87 (KIT allows the call: page xmemvirtualalloc), or its thread waits for a fence | P1-T4, the P2 counter "error 87 returned" = 0, P0-6 rates; ms waited in the hook on the frame line |
| R-P2 | P | The title protects a range read-only, so the part cannot be opened there (on the console the GPU may still write it) | counted as "not read-write at open"; those pieces stay on the CPU path, as today |
| R-P3 | P | A part detaches and the card stores go nowhere (THEIRS, Proton) | P2 checks 4a and 4b; off on Wine |
| R-P4 | P | Locked pages raise the working set | the "memory limits" line, and the parts' locked MB against the budget |
| R-P5 | P | The title frees a heap and reuses the address | serial key; a WARP test: release and allocate again at the same address, and the old part is never used |
| R-R1 | re-back | `VirtualQuery` reports `MEM_MAPPED` (kit page xmem_basic_information) | count the title's `VirtualQuery` calls into re-backed ranges (override); fake the Type in `XMemVirtualQuery` |
| R-R2 | re-back | A decommit is faked, and the pages stay committed | WARP test: decommit, recommit, the title writes; commit growth counted |
| R-R3 | re-back | 64 KiB guards instead of 4 KiB parts increase copies | A/B of copy MB, with P0-4's estimate |
| R-R4 | re-back | Guard faults on heaps the CPU writes heavily | the guards line (protection changes, waits) in A/B |
| R-R5 | both | `PAGE_GUARD` or execute protection asked by the title | count by protection in the override; map views with full access |

---

## 5. Route P against re-backing (the brief's alternative, worked out)

**Coverage ceiling** [MEASURED inputs; the split by backing is {P0-1}]:

- Route P can reach class A only: not-view pieces in `XMemVirtualAlloc` heaps whose 2 MiB parts are read-write and committed whole.
  - All of class A is committed whole at boot, and our layer does not protect it (guards are views only; lazy uses `XMemAllocDefault` blocks only).
  - So the ceiling is class A's share of the 525 a frame (38 % of flagged pieces) and of the 504 non-view CPU merges a frame (≤ 54 % of merged pieces).
  - GUESS: most of it lies in class A, since 882 of 888 C2 copy addresses fall in the 1,277 MB write-combined heap.
  - At 256 lists that is up to about 11-15 ms of the 20-27 ms copy-back [GUESS: time follows pieces].
- Re-backing can reach class A **and** class B. Its ceiling is higher by class B's share ({B_BLOCKS}, unknown). Nothing in C2 says class B is large; the lazy-landed buffer is one such block, and its pieces are counted as "lazy" (97 a frame), not "not view".
- In the second console mode with ray tracing (30-35 ms back, 68-79 MB) no count run exists, so the share there is blank: {SHARE_X}.

**Better or worse:**

| | Route P (open private in place) | Re-backing (section views) |
|---|---|---|
| Write tracking | write watch at 4 KiB, cost as today | guards at 64 KiB: about 19 µs per written block a frame, plus coarser copies |
| Title calls that change backing | must close the part first (sync wait on the title's thread); refused with error 87 if missed | free on the title's view; never meet a part |
| Silent split | not on Windows (refused); possible on Wine, so route P is off there | impossible (views cannot decommit) |
| What the title sees | nothing new | Type `MEM_MAPPED`; a decommit that does not decommit |
| Aliases (R3-10a) | none | none (one title view) |
| Code | parts exist (`place_part`, stage 1); new: registry, hook overrides, checks | the `alloc_guarded_unwatched` pattern exists; new: decommit and query fakes, all sizes, address requirements |
| Wine | off | works with section views (THEIRS: section views do not split) |
| Reach | class A | classes A and B |

On Windows, route P is better for class A. It keeps the cheaper and finer tracker and changes nothing the title can see. Its one cost, closing parts on the title's backing calls, P0-6 measures before any build.

Re-backing is better only where there is no tracker to lose (class B), or where the write watch is itself fault-based (Wine).

---

## 6. Statements I could not verify

1. That most not-view pieces lie in class A. Only the top-4 copy lists of C2's "refreshes under other copies' writes" lines locate any; P0-1 is the census.
2. That copy-back time follows pieces, which the 11-15 ms figure needs. The relay's per-piece ms by backing is P0-2.
3. That the 54 % non-view share of CPU merges is not inflated by merges whose place is unknown (Z/shadow.rs:1537-1543 counts them as "not view").
4. That C2's allocation layout equals runs 142909 and lowram7000. C2 does not log xmem. The first five private allocations matched exactly between those two runs; the 4.7 MB one moved.
5. That the title never calls `VirtualProtect` or `VirtualFree` inside class A. The stage-1 comment says nothing of the kind was seen (Z/inplace.rs:82-86), but no counter exists. P0-6.
6. That the write watch stays exact with a part open on a `VirtualAlloc2` reservation of class A's kind at 1.3 GB. MEASURED only on a placeholder-replaced allocation of test size (MAX-LOWPRIVATE-1 §4b). P1-T3.
7. That Windows refuses `VirtualFree` and `VirtualProtect` inside a part opened on private memory on the RTX 5080 driver. MEASURED with the software adapter (Z/inplace.rs:33-36) and THEIRS (POMXARK T7); not with our card. P1-T4.
8. That `PAGE_GUARD` and execute protections work on a pagefile-section view as the title would ask them. Only the docs' general rule was seen (Exa, VirtualProtect; Creating Guard Pages).
9. The per-block guard cost (about 19 µs). It is computed from aliased faults and arming in C2. A plain fault on a single-view block may cost less; the kernel's own fault entry is not in those numbers.
10. That Wine's write watch is protection-based in the Proton version the testers use. Wine sources from 2009 and 2014 only (Exa).
11. The import-scan result (no `XMemGetWriteWatch*`) is another agent's, not re-derived (MAX-GDKX-TRACKING-1 §3).
12. Which of class A's heaps the title's `XMemAlloc` hook carves from, and where our D3D layer's committed resources land (through the title's hook, H/modules/d3d12x.rs:20). Not traced.
13. Whether `OpenExistingHeapFromAddress1` locks pages of a 2 MiB private part at the same cost as a view part (0.18 ms per 64 KiB part, S2 probe). P1-T6.
14. The kit page xmemmapphysicalpages and the cached-garlic rules were not reread for this document; they are cited from MAX-LOWPRIVATE-1 and REVISION 3.
15. The reading of R3-10a (that no shown-twice block is leased) rests on its text and C2's count. I did not check whether a later edit changed R3-10a.

---

## REFUTE (independent)

What was done: read only (2026-12-01). No code edit, no build, no cargo, no game, no card test, no post, no push. Nothing above this heading was changed.

Sources: the code graph first, then the worktree `W\build-zerocopy` at bfed02242 (Z/ and H/ as above) and `W\build-zerocopy-store` (read only); the kit, GDKX 10.0.26100.9661 (pages named, in my own words); Exa (URLs given, untrusted); C2 = the count run 2 log named in the header. Labels as in the header.

### Verdict: BUILD WITH CHANGES

- P0 (the count build) and P1 (the card tests): build, with the additions below.
- P2 (the launch switch for the 1,277 MB heap): not before objections 1 and 2 are answered in the design and P0 has printed the share.
- The choice "open in place, do not re-back" survives: I tried to turn it over and could not (see "tried and failed").

### Objections, ranked

**P0-1. The hook has no defined outcome when its wait runs out, and on private memory every outcome is bad.**
- DESIGN (P2 item 5): wait up to 250 ms, release the heaps after their fence, then forward the call. What happens at 250 ms is not said.
- R3-4's bound was written for views: at 250 ms the part's "gone" word is set and the pass skips its stores (REVISION 3, R3-4 table, first row). That is safe there because the title's call on its own view is never refused and a view cannot split.
- MEASURED: on private memory Windows refuses the title's call while the heap stands (Z/inplace.rs:33-36; MAX-ZEROCOPY0.md row e; THEIRS POMXARK T7). A heap cannot be released under queued work. So at the limit the design must either forward the call and hand the title the failure, or wait without bound.
- KIT: memory from this call is expected to be freed with `VirtualFree`, and a committed page may be decommitted (kit page xmemvirtualalloc, Remarks). A failed free is a contract break; "error 87 returned must stay 0" is a counter, not a mechanism.
- R3-4 also sends a hook on the relay or sender thread to the time-out path at once. For private memory that path is the failure.
- Length of the wait: the passes queued into the part sit behind every list in the air. MEASURED C2: 115.7 lists at the peak, most 125 (C2:19447). So one title call can stall its thread for about a frame.
- GUESS, a cycle: a queue stands at a wait for a memory value (late point 4, Z/host.rs:3767-3769) that the stalled title thread, or a thread behind its allocator lock, would write.
- Change: pick one rule and write it down. The safe one: the first title call that changes backing inside a class A heap closes every part of that heap with an unbounded wait, and bars the heap for the rest of the run (counted). P0-6 then says whether that ever fires.

**P0-2. "No silent split on Windows" is shown for three calls only, and the hook misses entry points.**
- MEASURED so far: read-only protect, decommit and release inside a part are refused (Z/inplace.rs:1165-1170 is the probe; P1-T4 repeats these three).
- Not tested: calls that neither free nor tighten protection: `VirtualAlloc(MEM_RESET)` and `MEM_RESET_UNDO`, `DiscardVirtualMemory`, `OfferVirtualMemory`, a commit over committed pages, `VirtualUnlock`.
- GUESS on the mechanism: the refusal looks like the kernel securing a user range. Exa (https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-mmsecurevirtualmemory): a secured range cannot be freed and its protection cannot be made more restrictive. That page promises nothing about reset or discard. A reset or discarded page can come back as a new page while the driver keeps the old one: the testers' split, on Windows.
- MEASURED (code): the title's `VirtualAlloc` and `VirtualProtect` reach the host unhooked today (section 1a, row 7), and only `VirtualFree` is overridden (H/xmem.rs:2592-2597).
- KIT: the allocation types listed for `XMemVirtualAlloc` are commit, reserve, the two placeholder kinds and the page-size bits (kit page xmemvirtualalloc, *AllocationType*). Reset is not among them, so it can only arrive through the plain Win32 call.
- Missed site 1, MEASURED (code): `title_virtual_free` tells victory-gpu nothing when the call keeps a placeholder (H/xmem.rs:2578). KIT: freeing a private allocation back to a placeholder is a documented use (same kit page, the replace-placeholder row). A hook placed inside that test never sees it.
- Missed site 2, KIT: the console's GPU protection values may be passed to other memory functions such as `VirtualProtect` for graphics ranges (same kit page, *PageProtection*). The host does not know those bits (H/xmem.rs:98-101 strips them only in `XMemVirtualAlloc`). GUESS: such a call fails on the host today already. So the override must strip the bits, must not close a part for a change of GPU bits alone, and "error 87 returned" needs a baseline with the switch off.
- Missed site 3: `VirtualFreeEx`, `VirtualProtectEx`, `VirtualAllocEx`, `VirtualAlloc2`. An import scan of the title answers which exist; no run needed.
- Change: P1-T4 gets one row per call above, each followed by a card read and a card store checked from the CPU. P0-6 counts by exact call and flags. The hook list is written from the import scan.

**P1-3. The share rests on numbers that do not say what the design needs.**
- "882 of 888 copy addresses" (verdict, confidence): MEASURED by me in C2, those 888 mentions are 32 distinct copies in 20 distinct 64 KiB blocks. Copy #173, a 4 MiB window at 0x98bc00000, is 247 of them. The lines are refreshes (copy up) under writers, not copy-back pieces. It locates one hot spot, not the 525 pieces a frame.
- "11-15 ms" is 54 % of 20-27 ms. It stacks three upper bounds: the 54 % counts merges of unknown place (section 6 item 3); it takes every not-view piece as class A, plain and leased; it takes time as following pieces. MEASURED (REVISION 3, R3-5a): 41 % of in-scope flagged pieces were equal to the twin. If not-view pieces behave alike, flagged pieces overstate the work again. P0-1 should print "flagged but equal" for not-view pieces too.
- "Committed whole at boot": from logs that print only the 1st, 2nd, 4th... call of each kind (section 1b). An absent line is not an absent call. THEIRS (WORKBOARD 23:09): on Proton 2,854 MB of private memory was not openable as is. P0-3 is the answer; until then "2.64 GB openable" is a GUESS.
- "Keeps the cheaper tracker": MEASURED in-house, the only paired trial of write watch against guards (the 185 MB slice, MAX-LOWPRIVATE-1 section 7) went to the guards: asking 3.74 ms a frame, route 74-77 against about 36 ms. Route P keeps today's cost; it is unchanged, not shown cheaper. The verdict should say so until {WW_A_MS} and {W_A} exist.

**P1-4. Locked memory has no number and no stop rule.**
- MEASURED: an open part locks its pages into the working set (Z/inplace.rs:15-17). C2 ended with 2,450 MB of physical memory free and 230 MB of parts (C2:19484; WORKBOARD 23:00); run 215509 had 0.55-0.78 GB free (R3-5b).
- THEIRS: opening private memory cost 0.15-0.19 ms per MiB (WORKBOARD 23:09), so a 2 MiB part is 0.3-0.4 ms each time the hook closes it and a take reopens it.
- Change: a budget in MB for class A parts, taken from P0-3, and a rule that refuses new parts below a free-memory floor. R-P4 as written only watches a line.

**P2-5. Check 4(a) cannot see a detached part over zero pages.** THEIRS: a detached part reads zero (WORKBOARD 23:34). A heap page the title has not written yet is zero too, so card and CPU agree. Pick dwords that are not zero, or leave the verdict to 4(b). Check 4(b) skips every page the write watch names since the take, so the hottest pages are never checked: count "parts never confirmed".

**P2-6. Small points.**
- GUESS: locking pages for write may mark them written in the write watch. One line in P1-T3 settles it: the pages named right after an open, before any store.
- `VICTORY_LAZY_LAND` turns itself off for `VICTORY_INPLACE` only (Z/lazy.rs:60-66). The new switch has another name. Lazy copies are class B today (H/xmem.rs:570), so there is no clash now; say so in the switch's text and add the exclusion.
- The reader probe makes title pages inaccessible (Z/probe.rs:60-80). It must refuse to start with the new switch.

**Flag confirmed (for the stores design, not this one).** REVISION 3 says a block shown at two title addresses is never the card's (R3-0 item 1, R3-10a). MEASURED C2: 4,329 of 4,329 in-scope blocks are shown twice (C2:19470). GUESS: the 16 GB GPU address reservation of the census gives every graphics page a second address by design. As written, the stores stage leases no view block. This must be settled before any share in this document or in ZEROCOPY-UPLOAD is trusted.

### Objections I tried and that failed

1. **Re-backing would be cheaper because the asking goes.** It does not hold. MEASURED C2: 49-99 MB a frame are copied up in 4 KiB parts, over 16 submissions a frame (C2:19446). Even at one fault per 64 KiB block per frame that is about 750-1,500 blocks, 14-29 ms of thread time at 19 µs, on the title's writing threads, before re-arming per take and the 4 times coarser copies. The design's 500 blocks was low, in its own favour.
2. **Views can be write-watched some other way.** No. Exa (https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-getwritewatch): only `VirtualAlloc` memory reserved with the flag. The write-up at https://github.com/gsuberland/Windows-Reverse-Engineering/blob/main/MEM_WRITE_WATCH.md describes a bitmap hung on a private region's record.
3. **A consumer of private-only behaviour was missed.** I searched the worktree for the write-watch calls, guard pages, reset, protect and free. Our guards arm views only (Z/watch.rs:3685; `arm_for_textures` leaves watched memory alone, 2141-2158). Lazy landing protects only `XMemAllocDefault` watched blocks (H/xmem.rs:570). The rest are tests and diagnostics. Section 2's table is right, apart from the sites in P0-2.
4. **Error 87 is only a software-adapter result.** Weaker than the design's own item 7 fears: MAX-ZEROCOPY0 row e (the card, a view part) and THEIRS POMXARK T7 (private memory) agree with it.
5. **The title sees a difference with a part open.** Queries, type, contents and our working-set figures are unchanged. Only a slow or failed call can show, which is P0-1.
6. **Commit charge.** Route P adds none. Re-backing class A would add 2.6 GB against 64.4 of 97.2 GB in C2: room enough, so commit is not a reason either way.

### The one measurement that would most change the verdict

P0-2 of the plan, read per heap: **the CPU-merged copy-back ms a frame that lie in class A parts passing `private_whole`**, at 256 lists and in the second console mode. Under about 3 ms in both, route P is not worth its hook. Next to it, P0-6's count of title calls into class A by exact call: any steady rate above zero turns P0-1 from a corner case into the main cost.
