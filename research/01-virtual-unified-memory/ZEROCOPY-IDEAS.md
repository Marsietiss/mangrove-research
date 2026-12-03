# ZEROCOPY-IDEAS: judged list (12-01, judge of the dark-magic-ideas workflow)

Names kit pages; paraphrased only. Research only: nothing built, run or posted.
Code read in `W\build-zerocopy` at bfed02242. Kit = GDKX 10.0.26100.9661. Labels: MEASURED (ours), THEIRS, GUESS.

Three finder lists (memory manager = MM, API and bus = API, title and contract = T), 9 ideas in. Out: 5 survivors (2 are merges), 4 dead.

## 1. Survivors, ordered by (ms saved x chance) / hours to the kill test

| # | Idea (source) | Cost it removes, bound | Chance (GUESS) | Kill test, hours | Pass bar | Score | Verdict |
|---|---|---|---|---|---|---|---|
| 1 | Copy-destination views read-only, guarded by nobody (MM-4 = ALIASFAULT D2 + C1', never built) | Arming of other views 2.6 ms + aliased-fault protection changes 1.2-1.8 ms + notes 0.5-0.6 ms a frame (C2). About 2 of 3 other views are destinations: 2.9-3.3 ms of thread time | 0.6 | Count only, C1' + two extra counts, 2-3 h, rides the census run | Title faults through a destination view = 0 in two scenes incl. driving; destination armings >= 30 % of the 228 other-view armings a frame | 0.6 | TEST NOW |
| 2 | Read census of landed pages by one-shot guard pages, plus the take-to-execution lag count (T-1 + API K1b + K1c) | Decides landing on demand for what Z1 cannot reach (not-view pieces: 441 of 864 merges a frame): d x up to 13 ms (S); after Z1 + PRIVATE d x 3-5 ms. Also decides idea 4 and U1 | 0.3 | Count only, about 8 h (less if it rides VICTORY_LAND_ON_DEMAND=count) | Out-of-scope classes: title + our reads < 5 % of samples and < 10 demanded pieces a frame; censored samples < 50 %; lag p99 <= 2 presents | 0.35 | TEST NOW |
| 3 | Quiet 2 MiB chunks of write-watched private memory answer from a bit (MM-1) | The asking walk on the submitting thread: 3.8-6.9 ms a frame x quiet share; realistic 1-3 ms | 0.35 | Count only 2-3 h, then API probe 1.5-2 h (no game, no card) | (MB walked in chunks quiet >= 4 askings x 2.5 us) - (streak ends x 50 us) >= 1 ms a frame; probe: 0 missed pages in 10^6 writes | 0.3 | TEST NOW (count first) |
| 4 | Class A heaps as steered driver heaps: GPU_UPLOAD where nobody reads, CUSTOM + write watch elsewhere (API-1 + API-2 merged) | Copy-back and copy-up of buffers in the 1,277 MB heap. Finder says up to 13 ms (S); the heap's share of copy-back is NOT measured (see 3.4) | 0.08 | Card + Windows probe K1a+K2, 3-4 h, no game; then the census numbers of row 2 | Steering >= 4 of 5 at 1,280 MB; mixed reserved buffer accepted; card reads >= 5x bus rate; stores into CUSTOM < 2x imported; census: title reads outside <= 16 segments <= 8 KB a frame, our reads <= 1 MB a frame | 0.2 | TEST LATER (after row 2's census and the WC_BAR paired A/B) |
| 5 | Guard generation as ownership token for the store pass: no title load on one-run lines (MM-3) | 0.5-1.5 ms of card time (card 43 % busy: frame gain only through fewer barred blocks); closes the 42-48 us load-to-store window | 0.4 | Count only, 2-4 h, on the store-pass count build | Clean share of P+B+C lines >= 70 %; P lines >= 20k a frame; would-be stalls <= 1 a second | 0.07 | TEST LATER (after Z1 wiring and row 1's result) |

Scores are rough: ms and chance are my guesses from the measured numbers; the order is what matters.

## 2. Dead list (do not re-propose without the stated difference)

- **MM-2, hold back write-watch resets on hot pages.** DEAD: a held page is "written" at every asking that covers it, and a submission-heavy frame asks the same memory about 18 times, so each held page is copied per asking instead of once a frame. This is the judged "learned hot blocks" failure (copies x10) by another route. What it saves lands on title threads, which already wait 37-67 ms a frame. Keep only its 30-minute timing row inside row 3's probe (cost of the first write after a reset).
- **T-2, hot CPU-written blocks pulled by the card, guards and asking dropped.** DEAD: hot blocks are by definition rewritten every frame, the pull reads at execution, and card lag is unbounded today (present_drain=0, 32-256 lists in the air), so the pull reads a later frame's bytes; bindless and raw-address reads are invisible, with no fault and no counter. The finder's own prior ("Refresh steps sum to 19.9 GB a frame") agrees. Reopens only if row 2's lag count shows p99 <= 1 present AND U0 shows unbounded bindings < 1 %.
- **T-3, round trips through the title's memcpy.** DEAD by bound: the title reads card-written write-combined memory in 75 blocks = 4.8 MB at most; at 0.2 ms per MB that is under 1 ms even if every read block were a round trip every frame. The memset half has no volume number: a 1-hour count rider only (MB a frame of title memset into card copies; bar 10 MB a frame), not an idea yet.
- **API-2 as a separate idea (steered CUSTOM heaps as the in-place target).** Merged into row 4. Alone it removes no per-frame cost that is measured (part opens are not per frame), and its own source reports plain stores 4-7x slower on the driver heap, which is the store pass's operation. Its rows ride K1a.
- **Dropped by the finders themselves, agreed:** ask without reset then reset dirty spans; parallel askings; large pages; AWE; PAGE_GUARD as a write detector; QueryWorkingSetEx; PFN state; copy-on-write views as a detector; dropping the twin; integrated GPU; card-side change detection over the bus (76 ms); bus compression; landing on other queues; tile-remapped copy versions; GPU_UPLOAD for CPU sides; heap from file mapping for the 174 MB view; ranged L2 writeback as a filter (the title only issues whole-range syncs); coalescing landings across flights; predicting card writes from lists.

## 3. Per-idea judgement

### 3.1 Row 1: copy-destination views read-only (MM-4)

- **Not new.** It is MAX-ALIASFAULT-1 D2 with its gate C1' (sections 4 and 5.5) and KIT-MINE (1) (board 00:42). I checked: no `title_memory_view_copied` or `gpu_only_views` in the tree, no C1' line on the board. Never built, never judged. It ranks first because it is the cheapest test and it gates row 5 and the alias rule's P0 (writers at the GPU address, title CPU at the pool address).
- **Key claim checked (kit):** `[kit-ref:bce6fe3c]`, Remarks: the call copies 64 KB mappings inside the GPU page tables and leaves the CPU page tables alone. So on the console a destination has no CPU mapping from this call; a title store there would fault.
- **Code checked:** `xmem.rs:2307-2321` `show` maps with PAGE_READWRITE; `map_alias_coalesced` 1706, `map_alias` 1771, `map_aliases` 1801; `watch.rs:4323` MANY_VIEWS = 64.
- **Arithmetic:** the finder's 3.5-5 ms assumes every other view is a destination. ALIASFAULT says about 2 of 3: 2.9-3.3 ms. Thread time; how much of it is on the submitting thread is not split.
- **What the title could see:** nothing the console would not show (a CPU store there is a fault on the console too). The reverse case is the risk: a destination the title later CPU-maps itself must come back read-write.
- **Corruption timeline:** our own landing writes through a destination address. `watch.rs:6561-6563` and `6722-6729` hand a write fault of our safecopy to its failing exit: the copy stops, nothing crashes, the landing is lost. With read-only destinations the probe would then read "0 title faults" while dropping our writes. The count must include safecopy failures at destination views, and our writes must go through the pool view first.
- **Second finding to keep:** above 64 views a page is guarded view by view, so a write through one view is not seen at the others (test at watch.rs:10544). With destinations read-only the pool view is the only writable address and that cap can count writable views only.

### 3.2 Row 2: read census by one-shot guard pages, plus the lag count (T-1 + API K1b + K1c)

- **Overlap, said plainly:** the land-on-demand port (workflow started 00:51, `W\build-ondemand`, mode `count`) and the zero-copyback census (00:18) are both in progress. This row is not a third build: it is the list of what those two counts must contain so one run decides three ideas.
- **What is different from the judged attempts:** the 11-28 read probe could not arm blocks the title writes (16.2 MB a frame) and never counted our own readers; LAZY_LAND read stale bytes. The census guards pages after they are landed, so no byte can be stale, and it counts by origin, including ours.
- **Key claims checked (code):** `lazy.rs:783-814` `keep_ahead` closes ahead pages again after each watch protect; between the watch's VirtualProtect and that call an ahead page is readable, and after an unguard writable. `lazy.rs:664-668` copies the CPU side over the page with no check; `lazy.rs:22-25` the refresh skips ahead pages. So a title write in that window is lost in title memory and never reaches the card. Confirmed by reading; not reachable today (the one lazy copy is never touched). **This is a P0 for the land-on-demand port: protect around ahead pages (`lazy::not_ahead`, lazy.rs:606), never re-close afterwards.** Pass it to that workflow's breaker.
- **Guard-page facts (web, from memory of the Microsoft page, not re-fetched: https://learn.microsoft.com/en-us/windows/win32/Memory/memory-protection-constants):** a guard page raises 0x80000001 once and the system clears it; kernel calls into a guard page fail instead of faulting; PAGE_GUARD cannot be combined with PAGE_WRITECOMBINE or PAGE_NOACCESS. Our host drops the write-combine bit (xmem.rs:98-101), so title pages take a guard today; the census must still read the protection first and skip what it cannot arm.
- **Hazards the finder missed:**
  - A page inside an open in-place part must never be sampled: THEIRS (#4425) a guard page inside an opened part detaches the whole part. Count builds open nothing; say so in the switch's exclusion.
  - The handler must sit ahead of the watch's handler (safecopy.rs:340), or a guard exception inside our own copy goes to the failing exit and a landing is lost.
  - Every kernel-write path must open sampled pages first (`lazy::land_range` sites, watch.rs:5616/5631). The comment at `kernel_writing` says a failed kernel write is a short read "which the title takes for what the file holds": that is silent, not loud.
- **Arithmetic:** "1.0-5.5 us a page" pairs the lowest time with the highest page count. Paired properly (20 ms for 26 MB, 35 ms for 80 MB) it is 1.8-3.1 us a page. The break-even of 5-10 demanded pieces a frame stands.
- **Contract:** `[kit-ref:3f277511]` (Cache coherency): the CPU may rely on card writes only after the release and the fence. `[kit-ref:0238014e]` (Memory coherence and access flags): CPU reads of write-combined memory are legal and uncached. So only "nobody touched it", proven per page by a fault, is a legal skip. The census itself adds fault time only.
- **Risk of silent corruption:** census none if the three hazards above are handled; landing on demand carries the A2 window until protect-around is built.

### 3.3 Row 3: quiet chunks (MM-1)

- **Key claim checked (code):** `watch.rs:777-781` states the fit (2.5 us per MB asked, R2 0.96, next to nothing per page found). `watch.rs:942-944` still says "1.4 microseconds per page found": stale, contradicts the fit, and ZEROCOPY-KIT-MINE quotes it. Retire that comment. Arithmetic: 3.8-4.0 ms over 1,728-1,757 MB = 2.2-2.3 us/MB, consistent.
- **Code checked:** views already have the free answer (`watch.rs:1490-1498`, published bits); private write-watched memory has none and always reaches `kernel_written` (704-763). The title's VirtualProtect and VirtualQuery are only timed (`timeline/hooks.rs:189-195`) and go to the host: the hook is a real prerequisite. `xmem.rs:187` and `439` are the write-watch sites.
- **Board:** nothing judged under quiet/cold chunk. Nearest: learned hot blocks (copies x10: copied whole blocks), REFRESH_NAMED (no trigger), block_gate (14:39 on 11-30: 1.3-1.7 s a frame of protection changes because 35-40k blocks were "new" every frame). The difference claimed: 4 KiB tracking stays, nothing is copied whole, and a chunk is armed only after K quiet askings. block_gate is the warning: K and the arm rate must be capped, and the count must show it before any protect call exists.
- **Why it can pay even for chunks written once a frame:** the walk is on the submitting thread (the wall: card idle behind it 27.7 of 30.6 ms); the fault lands on a title thread, which has slack. A chunk walked 18 times a frame costs about 90 us of wall time; arming costs 15-40 us (GUESS), so arming pays after 4-8 skipped askings.
- **Why it may die:** 3.5-11k written pages a frame can touch most of the 50-175 distinct chunks; our own landings into the class A heaps are found by the watch too, so a chunk the card writes every frame is never quiet. The count answers both.
- **Contract:** `[kit-ref:543a145e]`: 64 KB and 2 MB allocations get physical memory at allocation, so a title write never faults on the console; our fault is timing only. `[kit-ref:09a0da96]`: a query reports protection, so the title could see read-only on an armed chunk unless the query is hooked too.
- **Corruption timelines:**
  1. Title VirtualProtect makes an armed chunk writable: writes are never asked, card copies go stale, silent. Needs the hook.
  2. A kernel write into an armed chunk that does not pass `kernel_writing`: the call fails and, per the code comment, the title takes the short read as file content. Silent. The finder called this loud; it is not. Count failed kernel writes; must be 0.
  3. Overlapped file reads that complete after an asking reset the page: exists today, not new, but arming widens nothing here.
  4. Our own writers (`writing`, `landed_beside`) must disarm before writing or the safecopy failing exit drops the landing (same mechanism as 3.1).
  5. Order in the handler: clear the quiet bit before making the chunk writable; order at arming: read-only, then one RESET asking, then publish.

### 3.4 Row 4: steered driver heaps for class A (API-1 + API-2)

- **Family already known** (title memory in CPU-mapped card memory; WC_BAR port queued; UMA-1 option C parked 11-29). What is different: the target is private class A memory (one address per page), split by reader with mixed segments, and the title's own pages move instead of a host copy.
- **Facts it rests on are THEIRS** (xcl PRs #2844, #2938, #2977, #3005; untrusted) except UMA-1 section 5 (MEASURED: GPU_UPLOAD steering 2/2 only when created inside the steering window; VirtualProtect and GetWriteWatch fail with error 87 on it; CPU reads 13.3 MiB/s). Code checked: `shadow.rs:6229-6233` a placed copy returns 0 from `update`; `inplace.rs:31-32` tile mappings onto imported heaps remove the device.
- **Arithmetic I do not accept:**
  - "Up to 13 ms of 25.7" = the not-view share of merges (441 of 864). That the pieces sit in this heap rests on "882 of 888 copy mentions", which the PRIVATE refute already identified as copy-UP refresh lines. The heap's share of copy-back is unmeasured; the census (00:18) gives it.
  - The added title write cost (2.2 / 6.2 ms) assumes all upload bytes go to this heap while the gain side assumes 77 % are elsewhere. Both cannot hold.
  - xcl's 10x is at one group (latency); at 65,536 groups it is 2x, and our card already reads title memory at 45 GB/s, near the link. Bulk gain from "driver heap instead of import" is small; the row that matters for Z1 is stores, where their own table shows the driver heap 4-7x slower.
- **Four independent killers, none answered:**
  1. No change detection on GPU_UPLOAD segments (no write watch, no protect): textures and anything else we transform out of the heap have no trigger. Needs a card-side compare of those ranges (about 1.4 ms of card time for the whole heap at 930 GB/s; a separate build).
  2. Card reads happen at execution, not at the take; lag is unbounded today. Same P0 as U1.
  3. Title reads in blocks the title writes were never counted (the 16.2 MB a frame the probe could not arm). One read-modify-write of 1 MB costs 75 ms at 13.3 MiB/s.
  4. Our own CPU readers of the heap (texture hashing and detile; THEIRS #4530: 36 MB read a frame before their fix).
- **Contract:** `[kit-ref:2ab7229e]` (protection table): 0x2404 is write-combined for the CPU, noncoherent for the card. `[kit-ref:0c95a724]`: the title may protect and decommit; on a GPU_UPLOAD mapping those calls fail with 87 and the title would see the failure.
- **Verdict:** TEST LATER. Killers 2, 3 and 4 are answered by row 2's counts at no extra cost; the WC_BAR paired A/B measures the same bus physics with this title. Only then spend 3-4 h on the card probe.

### 3.5 Row 5: guard generation as ownership token (MM-3)

- **New** (board has nothing under it). It depends on the store pass being wired (still in build) and on R4's leases.
- **Arithmetic:** 240k one-run lines x (2.6 - 1.4 ns) = 0.29 ms, as the finder says. Total 0.5-1.5 ms of card time on a card that is 43 % busy: little frame time. Its real value is correctness (no load-to-store window), not speed.
- **Corruption timeline that kills it if true:** a title write through an address the guards do not know. THEIRS (#4507): the title maps the same 185 MB section a second time outside the layer's views book and writes through it. Our count run 2 shows every in-scope block shown twice. If any second view is CPU-written and unguarded, quiet mode stores twin bytes over a fresh title write: silent. Row 1's count (title faults through destinations = 0, who made each second view) is the gate.
- **Title-visible:** a write that faults during the landing window waits for the pass's fence; on the console writes never stall (`[kit-ref:543a145e]`). Timing only, bounded by the pass.
- **Contract:** `[kit-ref:2ab7229e]`: in write-combined memory the card has no right over dwords it did not write. Quiet mode stores only bytes proven equal to the title's.

## 4. Test plan for the top three

All three are count-only and belong in ONE count run (the zero-copyback census run that is already owed, branch `max/zerocopy-census` off bfed02242), so the game is started once. Eye-free. Answer lines come within 2-3 minutes in the world; stop the run when read. Scenes: shop front, a drive, the stretch spot.

### 4.1 Row 1: C1' plus two counts (2-3 h to write)

Build (counts only, no behaviour change):
- `victory-hle/src/modules/xmem.rs`: in `map_alias_coalesced` (1706), `map_alias` (1771), `map_aliases` (1801) mark each mapped view as a copy destination through a new `victory_gpu::title_memory_view_copied(at, len)`.
- `victory-gpu/src/inplace.rs`: one origin bit in the views record (`Views::pages` 368, `title_memory_view` 537).
- `victory-gpu/src/watch.rs` `on_write` (6555-6730): per fault, whether the faulting view is a destination and whether all its other views are.
- `watch.rs` `cover` (4343) / `protect_alias` (4375): armings and microseconds, destination against not.
- `safecopy.rs:348` and the failing exit in `on_write`: our own write faults whose address is a destination view.
- Per block: who made each second view (page-mapping copy, XMemMapPhysicalPages, other), and shader writers per address (for the alias rule's P0).

Line: `aliased faults by view: <p> pool or title mapping (<d> with only destinations beside), <x> through a destination; armings <a_dest>/<a_other> in <us>; our writes at destinations <s>`.

Decides:
- x = 0 in both scenes and a_dest >= 30 % of other-view armings: build D2 / read-only destinations behind a switch next.
- x > 0: DEAD, and row 5 dies with it for those blocks.
- s is not a kill: it is the number of our write sites that must be rerouted through the pool view before the switch exists.

### 4.2 Row 2: census additions (about 8 h; less on the land-on-demand count mode)

Build (counts only):
- Sampling: after a CPU landing (`land.rs:687` `piece`) and at the notes flush (`land.rs:586-677`), 1 landed 4 KiB page in 64, hashed by page and frame, gets PAGE_GUARD on top of its current protection. Skip pages that are no-access, write-combined on the host, or inside an open in-place part.
- Handler: registered ahead of the watch's; on 0x80000001 it classifies with `probe/class.rs` `origin()` (title / via system / runtime / ours by caller / other), counts read or write, continues.
- End states: touched; overwritten unread (next landing or stored plan finds the sample armed: `host.rs:9419` `relay_card_back`); censored (a watch protect replaced it: count at watch.rs 4062, 4192, 4232, 4408, 4449, 4814, 5573); freed.
- Kernel calls: sampled pages are opened first at the `lazy::land_range` sites (lazy.rs:701; watch.rs:5616, 5631). Count failed kernel writes: must be 0.
- Split every count by memory class (write-combined / cached / coherent), by Z1 scope (in scope / not view / class / lazy / no twin), and by 64 KiB block for the 1,277 MB class A heap, including blocks the title writes.
- Lag count (1 h): for plans that read title-backed copies, presents between the take and the card executing them, p50 and p99.
- Optional rider (1 h): MB a frame of title memset into card copies (`titlewrite.rs:157-180`), calling the real function at once.

Decides:
- Landing on demand for out-of-scope pieces lives if (title + our reads) < 5 % of samples there and demanded pieces < 10 a frame. Void if censored > 50 %.
- If our reads exceed title reads at the stretch spot, the class-skip breakage was our own data flow: only in-place landing removes it.
- Row 4 stays alive only if title reads outside <= 16 blocks-segments of the heap are <= 8 KB a frame and our own reads of it <= 1 MB a frame.
- Lag p99 <= 2 presents: U1 and row 4 may read at execution; otherwise only behind a present throttle.

### 4.3 Row 3: quiet-chunk count, then the probe (2-3 h, then 1.5-2 h)

Step A, count only, in `kernel_written` (`watch.rs:704-763`), using the 2 MiB piece size already defined (`EARLY_PIECE`, 970):
- per chunk, the streak of askings that found nothing (pages found from our own writes end the streak and are counted apart);
- per frame: MB walked in chunks with streak >= 2, >= 4, >= 16; streaks ended by a title write (would-be faults); streaks ended by our writes (would-be disarms); distinct chunks walked; MB walked in total (must match `tally(1)`).

Decides: gain = (MB in streak >= 4) x 2.5 us - (ended streaks) x 50 us. Under 1 ms a frame: DEAD. Otherwise step B.

Step B, Windows API probe, an ignored test, no game, no card (run in a gap; under BUILD-HOLD only for the build):
- 256 MiB MEM_WRITE_WATCH, armed read-only per 2 MiB, 8 writer threads faulting into a vectored handler that clears the bit then reopens; arm / RESET-ask / publish in a loop.
- Pass: 0 missed pages over 10^6 writes; VirtualProtect of 2 MiB <= 40 us with 12 busy threads.
- Free rows in the same probe: cost of the first store to a page after a RESET against no RESET (settles the dead MM-2 number); GetWriteWatch flags 0 against RESET; 4 threads on quarters.

Only after both: the title VirtualProtect/VirtualQuery hook, then the switch.

## 5. Notes to pass on

- `watch.rs:942-944` (1.4 us per page found) is stale against 777-781; KIT-MINE line 252 quotes it.
- Land-on-demand port: the protect-around requirement in 3.2 is a P0 for its breaker.
- A failed kernel write into protected title memory is a silent short read (comment at `kernel_writing`), not a hang.
- THEIRS: VBS with HVCI is on; a reset flushes TLBs on 32 logical CPUs under the hypervisor (possible reason for 3.5-4.7 us/MB busy against 0.5 idle). Row 3's probe shows it for free if run idle and busy.
