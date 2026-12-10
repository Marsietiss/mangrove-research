# GDKX-FREEZE-1: the 3-6 s frames and the see-through ground in 0.3.0-dev.1

Kit: GDKX 10.0.26100.9661 (2026.10), text unpack at `[kit-dir:52e6d8ab]` (doc root below = `...\[kit-dir]`). Written 2026-11-29 ~21:37 PC clock. Kit rules are in our own words; only kit paths are cited. Code read at `02257a00f` (worktree `mg-0.3.0-dev.1`). Log: `coldcheck-20261129-205642\...\20261129-205644-mangrove-series-s-play\victory.log` (Series S mode).
Not redone: XMem type table, working-set struct, DirectStorage slots, frame period/origin (GDKX-GENERAL-FINDINGS 2.x, 4.1, 6.6).

## The log already says more than "time outside what we measure"
Per log window (UTC; "per frame" lines cover the window since the line before):

| Window | Longest frame | Card idle "the title had not submitted" | Mapping lock waited (all threads) | Guards' lock waited (all threads) | Submitting thread: between submissions / running |
|---|---|---|---|---|---|
| 19:02:12 | 3.0 s | 146 ms | 0.4 ms | **1,218 ms** | 9 / 3 ms |
| 19:02:18 | 5.1 s | 380 ms | 8 ms | **10,497 ms** (1,572 takes) | 18 / 6 ms |
| 19:02:32 | 6.0 s | **3,402 ms** | 90 ms | 161 ms | **434 / 6.5 ms** |
| 19:02:41 | 5.7 s | **5,705 ms** | 3 ms | 30 ms | **395 / 4.2 ms** |
| 19:02:47 | 5.3 s | **4,835 ms** | **5,252 ms** (4,105 takings) | 34 ms | **466 / 9.1 ms** |
| 19:03:00-09 (normal) | 85-87 ms | 20-35 ms | 0.1-3 ms | 26-48 ms | 9-12 / 2-5 ms |

Reading: in the long frames the card waited for the title, and the title's submitting thread ran only 1-2 % of the time between its submissions. So title threads were blocked. Two of five windows show one of our own locks waited for as long as the frame (19:02:18 guards' lock, 19:02:47 mapping lock). The two worst (19:02:32, :41) show neither, so something else held the title there. Process at 19:02:32: 25,672 MB private, only 17,933 MB in RAM, 1,411 MB free on the PC. So about 7.7 GB of what we committed was not in RAM.

## Q1. Memory model (kit rules, our words)
- The console has no page file. The title and system partitions only manage physical RAM, with paging off (`[kit-ref:543a145e]`, Memory partitions).
- `XMemVirtualAlloc` with 64 KiB or 2 MiB pages gets all its physical pages at the call, not on first touch. This is so the cost shows up at allocation, and so a later first touch can never fail. Only 4 KiB commits are filled on first touch, and their charge is still guaranteed (`[kit-ref:1c3fa798]`, "4K allocations"; `[kit-ref:543a145e]`). Conclusion: **the title never expects a page fault to stall on its own memory.** The only pages the console may drop and read again are rebuildable ones: read-only mapped files and file-cache pages, which go first (`[kit-ref:1c3fa798]`, "Page Trimming heuristic", "Cache manager").
- The budget is hard: Series S 7,998 / 8,572 MiB (standard / advanced), Series X 10,208 / 13,312 (`[kit-ref:f87a4f4d]`, table). When it is used up, allocations fail. `XMemAllocatePhysicalPages` may return fewer pages, or FALSE (`[kit-ref:edf8f017]`). Tools memory never spills into title memory (`[kit-ref:345b9b62]`). A title that wants pageable memory must build it itself, from writeable file mappings on its temp drive (`[kit-ref:6c9912dd]`). Nothing pages behind its back.
- Physical pages come in 64 KiB units, and `XMemMapPhysicalPages` remaps them in place. The kit lists two costly cases: changing a page's cache type (TLB and cache flush) and coalescing for 64 KiB / 2 MiB requests. A plain remap is not one of them (`[kit-ref:1c3fa798]`, "Expensive Operations"). Pages that are the target of file IO cannot be moved while that IO is in flight.
- What a title does over budget: fail the allocation and handle it itself. There is no "slow but works" mode.

Where our choices turn into host paging:
- `xmem.rs:133-233`: `XMemVirtualAlloc` becomes `VirtualAlloc2` with host 4 KiB pages: demand-zero, pageable, not locked, `MEM_WRITE_WATCH` on every allocation we place (`:181-186`). The console pre-commits these pages; we commit lazily, and Windows may trim them.
- `xmem.rs:880-897`: "physical pages" are a pagefile-backed `SEC_RESERVE` section, committed when first mapped or written. The title asks for about 6.1 GiB of it at once (a land-grab the console keeps in RAM). On the host it is pageable shared memory.
- Mirrors: in that window, 4,110 MB of host copies of title memory, 2,388 MB of host texture copies, 4,736 MB in texture blocks, plus upload/staging. That is about 25.7 GB private for a title that may use at most about 8.4 GiB in S mode. **About 3x the console budget, on a 32 GB PC with 1.3 GB free, means Windows must page part of what the title believes is RAM.**
- `files.rs:264-293`: synchronous read-only opens lose `FILE_FLAG_NO_BUFFERING`, so the host file cache holds their data. The kit's cache-manager notes say such memory is evicted first, so this is low risk. It does add RAM pressure.

## Q2. Streaming IO (kit rules, our words)
- The title uses DirectStorage queues. The log shows 17 queues, all file-sourced, **real-time priority (2)**, capacity 4,159, explicit submit. Real-time skips the pipeline steps, with latency like Win32 (`[kit-ref:b64c0f08]`, Real-time; `[kit-ref:5a3510e6]`). The normal pipeline has up to about 8 ms of latency per request. Bandwidth is guaranteed at 2 GB/s, averaged over 250 ms (white paper). **The title is built for completions within milliseconds.**
- Completion is strictly first-in first-out per queue. A status entry, signal or event is set only when everything enqueued before it is done, even if the hardware reordered the work (`[kit-ref:ab0d5992]`; `[kit-ref:c3ca3a34]`). One late request holds back everything after it on that queue.
- A full queue blocks or spins the caller until a slot frees (white paper; `[kit-ref:2ad9a0a4]`). Cancellation is best effort, and a cancelled request completes as "success" whose result the title must not use (`[kit-ref:2e825bd4]`).
- On the console, DirectStorage work runs on the last two cores (white paper, CPU affinity). Our `set_cpu_affinity` does not apply it (`dstorage.rs:341-347`).
- What the title does when a request is late: **not in the kit** (the engine decides). Its streaming thread maps the destination pages and submits the batch (`xmem.rs:1303-1305`, `dstorage.rs:7-9`). If that thread or the FIFO stalls, models and terrain that are not loaded are simply not drawn, which matches "see-through ground and objects for a few seconds". That is our inference; the kit does not say it.

Our implementation, and where a stall would block:
- `dstorage.rs:11-20, 889-916`: 32 host worker threads read, inflate or unpack, and write to the destination, an address or physical pages. Order is kept as the kit says. If a worker writes into destination pages that Windows has paged out, each 4 KiB page is first read back from the page file and then overwritten, and that request holds back every later one on its queue.
- `dstorage.rs:1620-1689`: enqueue on a full queue waits on a condition variable (kit behaviour). It counts `capacity_waits`, but only at debug level.
- `xmem.rs:1349-1403` `XMemMapPhysicalPages` takes the physical table lock, then the **mapping lock as writer** (`watch.rs:3996-4023`, ticket lock in `watch/mapping.rs`). Writers wait for every reader, and our texture refreshes are readers while they hash or detile title memory in place. Under paging a reader can take seconds, and **the title's streaming thread waits behind it.** This matches the 5,252 ms window at 19:02:47. Our remap also unmaps the whole view and maps it again (`watch.rs:3829-3838`); the console remaps one page.
- `watch.rs:2135/2144`: the guards' lock, one process-wide lock taken by every guarded title write (fault handler). Matches the 19:02:18 window (10.5 s waited).

## Q3. Frame events and timeouts
- No kit rule turns a late IO or memory stall into a multi-second frame by itself. The title is throttled by `WaitFrameEventX(origin)`, which it may poll with a zero timeout. Origin N implies frame N-Period flipped (`[kit-ref:280507b5]`; `[kit-ref:f03dc5b6]`; covered in MINE-6). There is no watchdog or timeout in those pages. The only documented spin waits are a full DirectStorage queue and the fence `SetEventOnCompletion` spin (white paper, closing notes).
- So a multi-second frame needs a title thread that waits that long: on its own job or streaming results, on our locks, or in page faults. Our frame clock (origin released by our clock) does not wait for IO.

## Ranked hypotheses
1. **Host paging of title memory the title treats as RAM** (25.7 GB private, 17.9 GB in RAM, 1.3-1.4 GB free). Title threads, and our lock holders, take hard faults, which the console never has. Fits 19:02:32 and :41 (title blocked, our locks quiet).
2. **Our lock queues, made long by paging:** the mapping lock (title map call behind texture-refresh readers) and the guards' lock. Measured in 2 of 5 windows. This is the most direct link to the **see-through ground**: the streaming thread that maps pages is the one that waits.
3. **DirectStorage FIFO held back** by one slow request (a worker faulting on paged-out destination pages, or waiting for staging room), so later model/terrain loads complete late. Fits see-through ground. Not measured in this run (its log was off).
4. **Address-space / working-set lock contention:** our write-watch asks (1.2-3.3 GB a frame), guard protection changes, view map/unmap and the system's own trimming of our working set all serialize on the process memory lock.
5. **CPU starvation:** 32 DirectStorage workers plus pipeline workers at above-normal process priority, while the title's threads wait in "ready". Least likely: CPU work was low in the windows.

## Cheapest counters for the next freeze run
| Hyp. | What | Log line | In 0.3? |
|---|---|---|---|
| 1, 2, 4, 5 | Each second: frames begun, the process's **hard faults/s** and all faults/s, threads by state and wait reason, and how many did not run since the last line | `freeze counters (VICTORY_FREEZE_COUNTERS=1): N frames in M ms; X hard faults/s, Y faults/s; threads T: running a, ready b, stack out c, waiting d by reason (all/not run since the last line): page_in(9)=../.. alert_by_id(37)=../.. push_lock(28)=.. ...` | **NEW**, exp/freeze-counters `627caf6c5` (below). How to read it: in seconds with 0 frames, many `page_in`/`free_page` threads that did not run means 1 is true. Many `alert_by_id` threads that did not run, with page_in low, means 2. `push_lock`/`virtual_memory` means 4. High `ready` means 5. |
| 2, 3 | Every DirectStorage request with enqueue / submit / start / done times (`R`), and each second the cost of the title's mapping calls: calls, pages, ms, longest, **lock wait**, unmap/map/commit calls (`M`) | separate file | **Exists**, switch `VICTORY_DSTORAGE_LOG=<file>` (`dstorage.rs:812-887`, `xmem.rs:1211-1231`) |
| 3 | DirectStorage every 5 s: MB/s, busy workers, requests waiting, staging waits; full-queue waits and rescues | `dstorage: last 5.0 s ...`, `dstorage: explicit submit and event counters` | **Exists, debug level only**: `VICTORY_LOG=victory_hle::modules::dstorage=debug,info` (diagnostics builds, which 0.3 is) |
| 2 | Mapping and guards' lock waits; card idle while the title had not submitted; submitting thread's run time | `mapping lock: ...`, `guards' lock per frame ...`, `the card's clock per frame ...`, `thread N submitted ...` | **Exists, always on** |
| 1 | Hard faults and page-file reads, system-wide | the FREEZELOG agent's external logger | in progress (other agent) |

Missing and not built: the longest single mapping-lock wait, and whether a writer or a reader waited. The current line sums all waits. About 10 lines in `watch/mapping.rs` and `bufpool.rs`, but it changes an always-on line, so it was left out under the switch rule.

## What was built
- Branch `exp/freeze-counters` from `02257a00f`, commit `627caf6c5`, worktree `work\build-exp-freezecounters`. New `crates/victory-hle/src/freeze_counters.rs` (one sampler thread at highest priority, `NtQuerySystemInformation` process list, x64 layout); started from `runtime.rs` `use_console_timers`. **Default OFF, log only**: nothing changes unless `VICTORY_FREEZE_COUNTERS=1`.
- Tests: `cargo test -p victory-hle --lib freeze_counters`: 2 passed. One parses a hand-built list; one reads this process live and checks its faults against `GetProcessMemoryInfo` and that the test thread shows as running.
- Build: `--locked --release -p victory --features diagnostics` (same features as 0.3), shared target `build-0.2.0-dev.6\target`, 44 s. The exe contains the switch string and `02257a00f`. Copy: `play-coolfox\mangrove-exp-freezecounters.exe` (sha256 starts `BC34DF40`). **Not a release, not pushed, not run in game.**
- Suggested freeze run (for main to decide): the same as the released ZIP, plus `VICTORY_FREEZE_COUNTERS=1`, `VICTORY_DSTORAGE_LOG=<run folder>\stream.tsv` and `VICTORY_LOG=victory_hle::modules::dstorage=debug,info`, with the FREEZELOG logger. Read only the seconds with 0-1 frames.
