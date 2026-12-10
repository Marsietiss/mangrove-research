# ARCH4-SEMANTIC-1 (Opus 5.5, architecture; no game launched)

Continues SEMANTIC-OWN-1. Worktree `W\build-semantic-own`, branch `max/semantic-own`.
Labels: CODE (read in the worktree), KIT (GDKX 10.0.26100.9661), CONTRACT (W\docs\contracts rule id), MEASURED, GUESS.
Limits: H_Lim / I_Lim / U_Lim (default I_Lim / U_Lim).

## 0. Commits

| commit | what |
|---|---|
| 46456e379, 3dd6a20ed, 1d96c9fb4, dd36688c3 | SEMANTIC-OWN-1 (predecessor): `VICTORY_GPU_OWNED`, its merges, observer-first ordering + `placed` refusal |
| 94de743b0 | merge of local `integration` 36ed40990 into max/semantic-own (clean, no conflicts) |
| 8d4984a08 | `VICTORY_SEM_CENSUS` (stage 2: count only, default 0) |
| 83888eca6 | merge of `integration` 5806fb068 (MAX 12-06: the base to use; check base 5806fb068) |
| acad02e20 | census: discard / reuse boundaries for ARCH3-1; `VICTORY_GPU_OWNED` marked OBSERVER-ONLY in its switch text and header |

## Status (user 12-06: implemented / exercised in a game / correct under unexpected access, separately)

| component | implemented | exercised in a game | correct under an unexpected access |
|---|---|---|---|
| census `VICTORY_SEM_CENSUS=1` (count only) | YES (8d4984a08, acad02e20; unit tests 10/10) | NO (never run) | n/a: changes nothing. Its unpredicted-CPU-access figure is NOT OBSERVED unless the gpu-owned observer is armed |
| GPU-owned leave-out `VICTORY_GPU_OWNED=1` | YES (SEMANTIC-OWN-1 commits; unit tests ran for the first time 12-06: 25/25 with the census) | NO (never run) | **NO. OBSERVER-ONLY**: the first unexpected CPU read completes with stale bytes, then demotes (MEM-A26 broken for that read). Not for FAST or any playable profile |
| gpu-owned observer + positive control | YES | NO | detects CPU reads/writes by address on armed pages; BLIND to kernel writes (they fail, not fault), to other views (such spans are refused), to protection changes between two verifies (found up to 1 s later) |
| synchronous demotion (hold the read, land the GPU's bytes, then let it go) | NO (design, s.4a) | NO | the acceptance test is written as the target (s.4a) |
| G1 (observer replaces write tracking) | NO (design only, BLOCKED: s.4b) | NO | NO: its safety cannot rest on the periodic verify |

**Priority (user 12-06): the census comes first.** G1 stays design-only until census numbers exist. The GPU-owned run is an observer experiment (does the title read these buffers?), not a speed arm.

## 1. Stage 1: SEMANTIC-OWN-1 made real (hand-back)

- Check: see section 6 (quoted line). The groups that test this work: `gpuowned` (12 tests: `gpuowned::` + `shadow::gpu_owned_wired_tests::`) and `semcensus` (8 tests).
- Exe: section 6 (built from 8d4984a08: stage 1 and the census, both off by default; one exe so one run can read both).

### Switch set for a game run (MAX runs it; on top of the FAST profile)
- **OBSERVER-ONLY (user 12-06)**: the GPU-owned arm answers "does the title read these buffers?"; it is not eligible for FAST
  or any playable profile (first unexpected read sees stale bytes, s.4a). The census arm (`VICTORY_SEM_CENSUS=1` alone, or with
  `VICTORY_GPU_OWNED=count`) changes nothing and is the priority run.
- `VICTORY_GPU_OWNED=1` (launch): left out on the card + no-access read observer + demote on any CPU access + positive control.
  `count` = classify and count only (no behaviour change, observer NOT armed). `0` (default) = nothing looked at.
- `VICTORY_GPU_OWNED_MIN_KB` = 64 (default; the least buffer).
- `VICTORY_SEM_CENSUS=1` (launch, count only): can ride along in the same run (it reads the gpu-owned observer).
- Do NOT combine with `VICTORY_READER_PROBE_LEN` / `_CLASS` (the class refuses all as `probe`).

### Log lines a run must read (target `victory_gpu::host`, once a second with the frame lines)
1. At start: `gpu-owned buffers (SEMANTIC-OWN-1) on` with `mode=Check min_kb=64`. Missing = the switch did not reach the exe.
2. The report: `gpu-owned buffers (VICTORY_GPU_OWNED=1, min 64 KiB): owned now N (X MB); per frame D declarations left out Y MB (repeats included), M met a span and declared it; since start: title buffers T (... MB), owned O (... MB), refused [not-uav .., unaligned .., small .., class .., overlap .., not-card .., lazy .., shared .., views .., not-inside .., protection .., probe .., placed ..], CPU faults on owned pages F, demoted [cpu-read .., cpu-write .., foreign-hold .., memory-changed .., other-copy .., observer-lost ..], landed after demotion L, released while owned R (.. MB), made over a released owned one G; observer armed on A, verified V, lost Lo; positive control FIRED (since start planted P, fired Q, re-armed Ra)`
   - **Positive control**: `positive control FIRED` with `fired == planted` every report. `DID NOT FIRE` = the observer is not live: every zero on that line means nothing.
   - `observer: nothing armed now, CPU reads NOT OBSERVED this report` = no buffer owned at that moment (not a zero).
   - **Exercised**: `owned now` > 0 and `left out Y MB` > 0. Both 0 = NOT EXERCISED; read `refused [...]` for why (e.g. all `placed` or `not-card`).
3. **What "demoted on read" looks like**: one line per fault (first 16 only):
   `gpu-owned: CPU read of a GPU-owned buffer at 0x... by title|system|ours code 0x... (thread N): demoted to the generic path`
   and in the report `demoted [cpu-read 1, ...]`, `CPU faults on owned pages` +1, then `landed after demotion` +1 at that buffer's next shader write (the card's bytes reach title memory then, not at the title's fence: LD-A2, I_Lim).
   `by title` = the title reads a buffer the class said it never reads: the class's title-behaviour rule is broken for that buffer (the read saw older bytes: MEM-A26 not kept for that one access).
   `by ours` = our own refresh / landing touched it (a wiring hole: report it).
4. Census line (if `VICTORY_SEM_CENSUS=1`): section 3.

### Contract (unchanged from SEMANTIC-OWN-1, restated)
- LD-A1 (one copy): NOT kept for owned bytes. MEM-A26 (CPU reads of WC see GPU writes, GUARANTEE) and MEM-A27: kept only while the title never reads: a TITLE-BEHAVIOUR rule, not a console guarantee; the observer is evidence for that scene, not proof.
- LD-A2: after a demotion the card's bytes land at the next landing of the buffer, not at the title's fence (I_Lim).
- Not seen by the observer (stated in gpuowned.rs): kernel calls into owned pages (fail instead of fault: title-visible, U_Lim how often), another view of the same physical pages (refused at first write: `views`), protection changed by another owner between verifies (counted `observer-lost`).

## 2. Existing semantic ownership boundaries (inventory before any new hook; user directive 12-06)

| record | what it knows | where it is fed | consumed by |
|---|---|---|---|
| `memclass` (memclass.rs) | per title range, the console protection of `XMemVirtualAlloc` / re-protect: gpu-ro, wc, coherent, noncoherent, cpu-only, uncached, unknown; a generation count | `title_memory_protection*` from the HLE XMem calls (unconditional) | unified_back class rules (`Shadow::declare_by_class`), `gpuowned::by_creation`, heap twin part admission, read-blocks file, **census** |
| `allocclass` (allocclass.rs) | `XMemAlloc` attributes (memtype, allocator id, page size), virtual / physical flags | HLE XMem (diagnostics builds only) | traffic accounting, `attr_skip`, reader probe classes. NOT in release builds (I_Lim: feature gate) |
| shadow `BUFFERS` registry (shadow.rs) | every title D3D12 buffer: start, length, `ALLOW_UNORDERED_ACCESS` | `resource.rs` buffer creation (placed at the title address) -> `shadow::register` / `unregister` | copy lookup, WC_BAR / LOW_L0_DMA refusal of UAV buffers, `gpuowned`, **census** (`buffer_cover`) |
| `gpuowned` spans (SEMANTIC-OWN-1) | per UAV buffer in WC/NC: candidate / owned / refused(why) / demoted(why), observer state | `shadow::register`, first shader write (`gpu_owned_split`), memory hooks, prot arbiter | declare path (leave out), landing (`note_left_out`), **census** (`observed`) |
| heap twin discovery (heap_twin.rs) | the 32-bit graphics heap by the request shape (MEM-A7, MEM-A13), its parts' classes | `heap_twin::asked` from XMemVirtualAlloc | twin sync, placed copies, `gpu_wrote` |
| `inplace` views (inplace.rs) | views of physical pages (`XMemMapPhysicalPages`): which addresses show mapped pages | the runtime's own map records | gpuowned `views` refusal, in-place / W4A, **census** (alias bytes) |
| `wcnoback` | big WC title buffers keep shader writes on the card (superseded by unified_back when on) | copy creation | declare path when unified_back = 0 |
| watch memory hooks (watch.rs) | remap / unmapping / virtual free of title memory | HLE map / free calls | guards, prot forget, gpuowned demote, L0 let-go, **census** (map / unmap counts) |
| textures registry (resource.rs `textures()`, `TARGETS_AT`) | every title texture, render-target / fill kind | resource creation | texture copies, texback |
| `epochs` (epochs.rs) / write watch journal | per page, the asking that saw it written (whole) | write-watch askings | refresh / stale runs (a change record, not an ownership one) |
| read-blocks file (`VICTORY_UNIFIED_READ_BLOCKS`) | 64 KiB blocks the title was SEEN reading (reader probe) | a learned file | unified_back copy-back keep. Learned behaviour, not an operation |

**New hooks added by this task: none.** The census adds count calls inside existing hook functions only
(`shadow::register`/`unregister`, `memclass::title_memory_protection*`, `watch::title_memory_remapped`/`_unmapping`,
`Shadow::copy`/`take_now`, `Shadow::gpu_writes`, the relay fetch). Facts no existing record gives (so NOT counted, not hooked):
`DiscardResource` / explicit full overwrite (U_Lim: the title's list call is not an operation the release path sees; only the
diagnostics replay recorder hooks the PC-side list), the heap type of a buffer at creation (I_Lim: `resource.rs` has `heap` but
`register` does not keep it), page-mapping copies (MEM-A22: GPU page tables only; U_Lim whether we see them as an operation).

## 3. Stage 2: the census (`VICTORY_SEM_CENSUS=1`, built, count only)

### Contract first: what each of the user's six operation kinds means on the console
| operation kind | where we see it | what the console guarantees it means | rule | KIT / SILENT |
|---|---|---|---|---|
| buffer allocation / destruction | XMem alloc/free (memclass), D3D12 buffer create/release (registry) | one GPU protection per allocation, fixed cache mode; fresh memory has no defined contents; free with VirtualFree; title fences GPU use before release | MEM-A3, MEM-A8, MEM-A6, MEM-A9, GX-A10 | KIT. Raw-memory free under GPU work: GX-A31 SILENT |
| map / unmap | `XMemMapPhysicalPages` (watch hooks, inplace views) | a page may show at many addresses with one cache mode; mapping takes the reservation's protection | MEM-A13..A17 | KIT. Views of freed pages: MEM-A21 SILENT. Page-mapping copies change GPU page tables only (MEM-A22): a GPU-side alias the CPU cannot see |
| explicit full overwrite | NOT SEEN (DiscardResource not on the release path) | discard: contents need not be preserved (KIT, DiscardResource page); fresh allocation: no prior contents (MEM-A6) | MEM-A6 | U_Lim (not intercepted) |
| temporary allocation reuse | a buffer made at a released buffer's start (census `made-where-a-released-one-was`) | reuse after the fence of the last GPU use | GX-A10, CP-A5/GX-A9 (allocators) | frame-throttle as licence: CP-A17 / GX-A31 SILENT |
| GPU-only resource usage | UAV flag + WC/NC class (gpuowned) | NONE: CPU reads of WC are legal (MEM-A26 GUARANTEE), NC after flushes (MEM-A27). "Never read by the CPU" is a TITLE-BEHAVIOUR rule. GPU read-only memory is the contract-backed opposite: the GPU must not write it (MEM-A30) | MEM-A26, MEM-A27, MEM-A30 | the class is title behaviour, not KIT |
| CPU readback request | coherent / GPU-uncached class (memclass) | memory made for the CPU to see GPU writes (at once for uncached coherent; after flush for cached coherent) | MEM-A25, LD-A8, LD-A9, LD-A2 | readback HEAP type not recorded (I_Lim) |

### What it counts (lines once a second, target `victory_gpu::host`, after the gpu-owned line)
`semantic census (VICTORY_SEM_CENSUS=1, count only): <way>: X MB/frame, told before the access Y (Z%), [gpu-ro, uav-buffer, buffer-no-uav, readback, cpu-only, gpu-writable-no-buffer, no-record], under views of physical pages V (an address observer is blind there); ...; GPU writes the creation did not predict per frame: into gpu-ro A MB (MEM-A30), into buffers made without UAV B MB, into cpu-only C MB; CPU accesses to GPU-owned buffers ...; operations per frame: [xmem-alloc, xmem-protect, free, decommit, map, unmap, buffer-create, of-them-uav, buffer-release, made-where-a-released-one-was]; not intercepted: ...`
- Ways: `refresh title->copy` (Shadow::copy + the card path of take_now: the title-memory reads of the "copies" figure), `fetch of shader writes` (relay fetch), `shader-write declarations` (what lists say shaders may write).
- "told before the access" = bytes in memory some operation classified (all classes but `no-record`). The class is read at the access, from records made by operations that happened before it (a buffer is created before its first use).
- **Unpredicted accesses**: (a) GPU writes outside what creation predicted: into gpu-ro, into memory under buffers made WITHOUT unordered access (and under no UAV buffer), into cpu-only memory. These are seen without protection (declarations), so their zero is real when the `shader-write declarations` way is reached (its calls > 0). (b) CPU accesses to GPU-owned buffers: ONLY from SEMANTIC-OWN-1's observer at `VICTORY_GPU_OWNED=1`, with its positive control; otherwise the line prints `NOT OBSERVED`, never 0. (c) Aliases: `under views of physical pages` per way: a VA observer is blind to those bytes (MEM-A16).
- **Vacuous-zero rules kept**: a way whose site never ran prints `NEVER reached`; the CPU-access count prints `NOT OBSERVED` without the observer, `MISSED` if the control did not fire, `nothing armed yet` if planted = 0.
- **Coverage (stated)**: NOT in the census: the heap twin's sync (P3, 8.7 MB/frame on FAST: its own copy loops in heap_twin.rs), card sends (P4), descriptor mirror (P5), textures (P7), landings. So `refresh title->copy` MB is compared with the frame line's copies MB minus the twin's; a large gap = a refresh site not covered (report it, do not read it as "no traffic").
- **Cost**: one OnceLock load per hook when off; on: a cached classification per range (memclass + registry + views locks on a miss). A census run is NOT a speed number.

Tests (group `semcensus`, 8): off counts nothing + the same calls on count (must-fail: drop the gate or the count); every byte in exactly one class, by the title's operations (must-fail: misroute a class); a cover larger than its piece is cut; union counts overlaps once; real buffers found through `shadow::register` (UAV vs not) and gone after `unregister`; temporary reuse counted only at a released start; the line says NEVER / NOT OBSERVED instead of 0; unrecorded memory counts as no-record.

### What a census run answers (for MAX)
- PRIORITY arm (census, changes nothing): FAST + `VICTORY_SEM_CENSUS=1`, nothing else. Pinned freecam pose (`tools-ab\pose-shop.json`), 10-20 steady seconds, then stop. The frame time is NOT a speed number (classification costs CPU on the census arm).
- Optional second arm, later (observer experiment, NOT a speed or playable arm): + `VICTORY_GPU_OWNED=1`; it fills the census's CPU-access figure with the observer's positive control.
- Q1: of `refresh title->copy` MB, how much is `told before the access` and in which class. Today's FAST copies ~33-36 MB/frame: expect most in `no-record`/`gpu-writable-no-buffer` (view memory, P1) if the hot blocks are section views (GUESS).
- Q2: `GPU writes the creation did not predict`: into gpu-ro must be 0 (MEM-A30); into buffers made without UAV = writes through other views (textures / render targets / copies over buffer memory): >0 means a buffer's creation flags do NOT cover every GPU writer of its bytes, so a route keyed on "non-UAV buffer = GPU never writes" is invalid for that population.
- Q3: `under views of physical pages` per way: the bytes no address observer can cover.
- Q4: operations per frame: allocs / frees / maps / buffer creations per frame, and reuse at released starts (temporary allocation reuse, how common).

## 3b. ARCH3-1 inputs (user 12-06: "ARCH-4 might make ARCH-3 profitable")

What the census can and cannot prove about discard / full overwrite (the precondition for backing rotation without preserving
old bytes; ARCH3-1.md row "Proven full overwrite or discard"):
| boundary | proves the old bytes are dead? | rule | census figure |
|---|---|---|---|
| fresh `XMemVirtualAlloc` (reserve / commit) | YES for its pages until the title first writes them (no prior contents guaranteed) | MEM-A6 (KIT) | `fresh XMem allocations MB/frame [by class], sizes [...]` |
| `XMemAllocDefault` blocks we make for the title | as above (our own fresh memory) | MEM-A32 | `xmemalloc-default` op count / MB |
| a buffer made at a released buffer's start | NO: the GPU's use ended (GX-A10, title fenced it) but the bytes stay and the title may read them through the new buffer (LD-A1, one copy) | GX-A10 / LD-A1 | `buffers made at a released buffer's start MB/frame (UAV), sizes, under views` = how often temporary reuse happens, not a licence |
| `DiscardResource` | would be YES for the discarded subresources (KIT page: contents need not be preserved; RT / DS / UAV states only) | KIT (DiscardResource), no rule id yet | NOT REACHED: no handler; its slot (0x1b8) is the logging stub. MEASURED: no `method not implemented` line in runs 082826 and 090627 (stub logs once per slot), so the title made no such call through the list there. U_Lim: whether a discard is folded into packets the title writes itself |
| full overwrite by the CPU | no record proves one: the write watch notes a page WRITTEN, not rewritten whole (epochs `whole` = noted at 64 KiB granularity) | - | U_Lim; a compare of every byte would be a prediction, not a proof (same-value stores) |
| rewrite rate per population | - | - | the refresh way's MB/frame per class (bytes written and copied per frame) |
| buffer sizes, alias count | - | MEM-A16 | `all buffers made: sizes [...], under views N` and the reuse sizes / views |
So under today's records ARCH-3's "fresh backing without preserve" is licensed ONLY for fresh allocations before their first
write (MEM-A6). Everything else needs preserve (copy the complement) or a lease. The census run gives the MB/frame of each.

## 4. Stage 3: the next selective route, DESIGN ONLY (to independent refute before any build)

### 4a. Synchronous demotion (user Problem 1: detection is not correct handling)
Today (CODE, gpuowned.rs `fault`): a CPU read of an owned page faults, the handler demotes (pages read-write) and the read
completes at once with title memory's OLDER bytes; the card's bytes land only at the buffer's next shader write. Correct
handling: the faulting read is held, the GPU-written bytes it is entitled to are brought into title memory, then it completes.
- What the read is entitled to (contract): GPU writes whose release the title has observed (LD-A2: visible after the release event
  that wrote back the cache; MEM-A26: a CPU read of WC returns them). Writes of work still in flight that the title has not
  waited for: races, LD-A15 SILENT. So the handler needs the bytes of COMPLETED work only, and our completion signals are told
  only after the card ran (MAX-MORNING 12-02 PB-23 lead), so every write the title can legally expect is already on the card.
- Path: (1) in the handler, find the span's copy and the range (the faulting page, or the whole span: one fetch); (2) record a
  card-to-readback copy of that range on a dedicated queue and context that takes none of the locks a title or host thread can
  hold at a fault (the relay's fetch takes the copy's locks: NOT usable from the handler); (3) wait its fence; (4) open the pages,
  write the fetched bytes into title memory (we own the pages while they are no-access: no title store can interleave); (5)
  demote (generic from now on), return CONTINUE_EXECUTION so the read re-executes and sees the GPU's bytes.
- Hazards for the refute: a fault on OUR thread holding a host lock (refresh / landing): it must not wait on a queue that
  needs that lock: such faults keep today's behaviour and are counted as `ours, not recovered` (a wiring hole to fix, not a title
  read); a fault while the card copy is being written by a flight in progress (wait for that flight's fence first, bounded);
  device removed (fall back to stale + loud count).
- Cost per demotion (GUESS until measured): a copy-queue round trip ~0.1-0.5 ms + bytes / ~4-10 GB/s + any wait for a flight in
  progress (up to one frame's GPU time, ~20 ms, worst case) on the faulting title thread, once per span (it is generic after).
  How often: the stage-1 observer run's `demoted [cpu-read N]` per minute (NOT MEASURED yet). If N is a handful per session the
  cost is irrelevant; if the title reads a buffer every frame the class is wrong for it and the demotion happens once anyway.
- Contract: MEM-A26 / MEM-A27 KEPT for every CPU read (the first one included); LD-A1 still not kept for owned bytes while owned
  (the title cannot observe that without a read, which now recovers first). MEM-A10/A11 (protection a query reports) still
  broken while owned (unchanged).
- Must-fail acceptance test: own a span, put bytes B on its card copy that differ from title memory's A (a declared shader write
  through the test card fixture), complete the flight, then read the first word of the span from a second thread: it must read B.
  Today's code reads A, so the test fails on max/semantic-own as it stands (it is the gate, not a regression).
  Second case: the same with the read on the thread that holds the copy's lock: must not deadlock (timeout = fail), counted
  `ours, not recovered`.

### 4b. G1: what its safety needs (user Problem 2)
The periodic verify is NOT a safety argument: between two verifies (up to 1 s) another owner can change the protection, the
title can write unobserved, and a submission can consume stale bytes. G1 may be built only if every event that ends the
observer's coverage is seen AT the event:
1. every protection change of title pages goes through the arbiter (`prot::hold`), which calls `gpuowned::foreign` first (exists).
   Title-side changes reach us through the HLE (memclass / watch hooks, exist). Our own sites must all be arbiter calls: to be
   listed and proven by a test that greps / wires each `VirtualProtect` caller (PROT-OWNER lineage). Until then: BLOCKED.
2. every kernel write into title memory is pinned or routed before the call (`watch::kernel_will_write` for our copies exists;
   the title's file / socket reads into its own buffers: PROT-LAZY-REVIEW-3 P1-2, `kernel_writing` does not call
   `arch1_lease::host_write` today; PROT-FIX-4 in `W\build-prot-fix` fixes that path). G1 needs the same call to demote an owned
   span BEFORE the kernel writes it. Until PROT-FIX-4 lands: BLOCKED.
**G1-b replaced** (the old one checked protection afterwards, which a failed kernel write need not change): the test issues the
title-side file read (the HLE `ReadFile` path, files.rs) into an owned span and asserts on THE CALL'S OWN RESULT: success and
bytes-read == requested, and the span's bytes equal the file's. Negative control (must fail): with the pre-call routing removed,
the same call returns failure or a short count (the kernel's "could not be written" / access error into a no-access page) and the
test fails on that result, not on any protection state. A third case asserts the span was demoted (generic) after the read.
G1-c (protection change between verifies) is replaced by: every arbiter `hold` over an owned span demotes it first (test exists
as `foreign hold demotes`); the periodic verify stays only as a counter of holes (`observer-lost` must be 0; >0 = a protector
outside the arbiter, a defect).

### Choice: route G1, "the observer is the write tracker" for the GPU-owned population
Population: SEMANTIC-OWN-1's owned spans (UAV buffers, WC/NC memory, whole pages, >= 64 KiB, own card copy, no views, no other copy).
Why this one: it is the only population where an armed observer covers EVERY CPU access (read and write) at page granularity
(no-access protection), with a positive control already live. Today the owned span still pays the generic change tracking of
its copy (write-watch askings walk it, guards may sit on it); the operations + observer make that tracking redundant: no CPU
write can happen without a fault that demotes first. ARCH-4 then routes this population to ONE owner (the GPU-owned route);
the write tracker (ARCH-2 / watch) is "not offered" these pages.

What it removes (machinery, then ms): the write-watch asking / guard re-arm over owned pages each submission. Cost today:
asking ~2-17 us per MB walked (bench 12-01, UMA-POSITIVE-2 P2); owned MB per frame unknown until the stage-1 run reads
`owned now X MB` (GUESS: tens of MB -> 0.1-0.6 ms). Small: it is chosen because it is the one population where coverage is
provable, so it is the template for the next ones, not for its ms. If the stage-1 run shows `owned now` < ~10 MB, G1 is not
worth building (I_Lim economics, class 4) and the census picks the next population.

### Contract map
| rule | what G1 does | status | test (must fail) |
|---|---|---|---|
| WT-A19 / CP-A25 (every CPU write before the submit is in what the work reads) | owned pages skip the asking; a CPU write faults first, the handler demotes AND marks the whole span stale in the copy before the write proceeds | KEPT if the mark precedes the write | G1-a: plant a CPU write to an owned span after arming, then refresh: the copy must hold the new bytes (fails if the demotion does not mark stale) |
| WT-A1 (a title write costs time only) | one fault on the first write after arming, then the generic path | KEPT | - |
| MEM-A10 / MEM-A11 (protection a query reports) | owned pages show no-access to a title query (as in stage 1) | BROKEN while owned (inherited from SEMANTIC-OWN-1; counted, title-visible only via VirtualQuery) | existing gpuowned tests |
| MEM-A26 / MEM-A27 (CPU reads see GPU writes) | as stage 1: a read demotes and sees older bytes once | title-behaviour rule, observer + control | existing `gpuowned` positive control |
| kernel writes into owned pages (file / socket reads) | fail instead of fault (no demotion) | U_Lim how often; G1 must refuse spans the title passes to kernel calls: NOT KNOWABLE from operations (no hook) | G1-b: a kernel write (NtWriteVirtualMemory into the span) must be counted as `observer-lost` at the next verify and force a whole-span refresh |
| MEM-A16 aliases | spans with views are refused (stage 1 `views`) | KEPT | existing |
| re-protection by another owner | verify each report; lost -> demote + whole-span stale | KEPT at report granularity (a gap of up to 1 s where a write could be unseen: P0 candidate for the refute) | G1-c: re-protect an owned span read-write, write, refresh before verify: must fail today -> needs the prot arbiter's `foreign` (exists) to cover every protector, or the asking kept for spans not verified this submission |

### Fallback
First unpredicted access (fault, lost, foreign, memory changed, other copy) = demote: pages restored, the whole span marked stale in
its copy (refresh) AND declared once at its next shader write (landing, as stage 1). From then the generic path owns it for good
(no re-promotion in G1).

### Open for the refute (asked explicitly)
1. Is every protector of title pages routed through `prot::hold` (so `foreign` demotes first)? If not, G1-c is a lost-write window.
2. Kernel writes: is there any title-to-kernel write path into UAV WC buffers in this title (file streaming into GPU buffers is plausible: DirectStorage-like reads into WC memory)? If yes, G1 must keep the asking for those spans.
3. Cost: is the asking over owned pages actually paid today (or already skipped because the pages are never dirty)? If the asking cost per clean MB is ~0, G1 saves nothing: measure first with `VICTORY_COST_COUNT` (ARCH2-V2-1) on the stage-1 run.

## 5. Route-table rows for UMA-POSITIVE-2 (paste-ready; ARCH-4 owns the "owner" column for rows decided by an operation record)

| population (by the title's operations) | operations that tell it | valid owners | chosen owner | correctness observer | state |
|---|---|---|---|---|---|
| GPU read-only memory (memclass gpu-ro) | XMemVirtualAlloc GPU protection RO (MEM-A3, MEM-A30) | fetch/land: none needed (contract); refresh: generic copy, ARCH-1 portal, heap twin (inside the heap) | fetch side: unified_back `ro`/`1` (no fetch); refresh: generic (ARCH-1 not offered below 256 KiB runs, UMA-POSITIVE-2 s.2) | census `GPU writes into gpu-ro` must be 0 (seen without protection) | built (unified_back); census built |
| UAV buffers in WC/NC, whole pages, own card copy, no views | D3D12 buffer create with UAV + XMem class | unified_back class rule, GPU-owned (SEMANTIC-OWN-1), generic | on FAST: unified_back's class rule (already leaves big WC card copies and NC; s.6). GPU-owned = OBSERVER-ONLY of that rule's assumption (not an owner until demotion is synchronous, s.4a) | gpuowned observer + positive control (`FIRED`, planted == fired) | built, unit tests 25/25, in the merge train, not run |
| same, refresh/tracking side | as above + observer | G1 (observer as tracker), generic tracking | not decided: G1 to refute | G1-a/b/c | design only |
| readback memory (coherent / GPU-uncached) | XMem protection coherent / uncached (MEM-A25, LD-A8, LD-A9) | fetch + land (required: the CPU reads by declaration) | generic fetch + land | none needed (contract) | today |
| buffers made without UAV in GPU-writable memory | D3D12 buffer create without UAV | if census Q2 = 0: no shader-write declaration expected there; else generic | generic (undecided until census Q2) | census `GPU writes into buffers made without UAV` | census built |
| memory under views of physical pages (aliases) | XMemMapPhysicalPages views (MEM-A16) | generic only (no address observer is valid) | generic | NOT OBSERVABLE by address (I_Lim) | today |
| graphics heap (32-bit placeholder reservation) | heap twin discovery (MEM-A7, MEM-A13) | heap twin, ARCH-1 sections, in place | heap twin (P3, UMA-HOTSPOTS-1 owns cost) | twin canary | today |
| no record (memory no operation classified) | none | generic, GUARD_HOT for hot view blocks (UMA-POSITIVE-2 P1) | ARCH-4: not offered (no ownership fact); UMA-POSITIVE-2 decides | per its row | - |

## 6. Hand-back (merge train, user rule 12-06 16:5x: no own check.py, no own exe)

- Branch max/semantic-own @ **e1fa8add9** (= integration 5806fb068 + SEMANTIC-OWN-1 + census + test fix), queued:
  `merge_train.py add max/semantic-own` -> "queued: max/semantic-own e1fa8add9 (owner ARCH4-SEMANTIC-1)". MAX's train builds the
  one exe and runs the one check.py. Both switches default off (byte-identical; off = one load per hook).
- Targeted tests through the lock (NOT check.py), `cargo test -p victory-gpu --lib -- gpuowned:: gpu_owned_wired_tests:: semcensus:: --test-threads=1`:
  **`test result: ok. 25 passed; 0 failed`** (gpuowned 9, shadow::gpu_owned_wired_tests 6, semcensus 10), log `W\logs\arch4-tests.log`, 09:55.  
- First real run of SEMANTIC-OWN-1's tests (they had never compiled on 641e4078a). One FAILED on the first run:
  `check_is_reached_with_unified_back_on`: its off-control expected unified_back 1 to copy an all-WC card copy back; the class rule
  never does (WC floor: `floor_takes`, any `wc_pieces` on an all-WC card copy). Test defect, not code: the control now uses a
  mixed-class copy with `wc_pieces` 0. A new test pins the fact (below). Mutation runs: not done (the census tests carry their own
  positive controls: off-vs-on on the same call, NEVER / NOT OBSERVED text).
- **Routing fact (CODE + test)**: with FAST's class rules (`UNIFIED_BACK=1`, `WC_PIECES=2`, classes `wc,coherent,cpu-only,unknown`
  kept), a big all-WC card copy's shader writes, and every noncoherent piece (not in the kept classes), are ALREADY left on the card
  by unified_back alone, with no observer. So on FAST the GPU-owned mechanism saves ~no bytes on those copies; it only adds the
  observer that tests unified_back's own title-behaviour assumption (MEM-A26). Its byte saving exists only where unified_back
  copies back (small copies under the floor, alias rule, read blocks, mixed copies with wc_pieces 0/1). Route-table consequence:
  population "UAV buffers in WC/NC" is owned by unified_back's class rule on FAST; GPU-owned = its observer, not its owner.
- Run asks for MAX (no exe of mine; the train's integration exe): (1) PRIORITY census arm: FAST + `VICTORY_SEM_CENSUS=1` only,
  pinned pose, 10-20 s, read the `semantic census` line (s.3); (2) later, observer arm: + `VICTORY_GPU_OWNED=1` (OBSERVER-ONLY):
  read the gpu-owned line's positive control and `demoted [cpu-read ..]` / `by title` lines (s.1). On FAST that arm measures
  whether the title reads what unified_back already leaves on the card.

## Sources used
graphify-code (copy-byte counting sites; refresh / fetch nodes), graphify-kit (DiscardResource, placed resources: the kit page
read for discard's meaning, own words), graphify-notes / notes: UMA-POSITIVE-2, SEMANTIC-OWN-1 brief, CONDUCTOR (divisions),
contracts MEM / LD / GX / CP by rule id. Exa: not used (no driver / D3D12-on-PC behaviour question in this stage).
