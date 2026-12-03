# MAX-LANDFREE-1: lock-free landing bits (#3753) and auto working-set trim (#3749)

Written 2026-11-30, about 08:40 PC clock (MAX agent, opus). No game was run and nothing was pushed. Kit: **GDKX 10.0.26100.9661 (2026.10)**. `K` = `[kit-docs-root]/`. All kit content below is in my own words. Tags: [KIT] [CODE] [TEST] [INF].

Branch **exp/max-landfree**, worktree `W\build-max-landfree` (own `target`), off exp/max-wcnoback a12a061a3.
- `cd6274f8c` Copies: landing bits looked at without a lock (land_free)
- `8477accf6` Host memory: the working set emptied under a line of free memory (VICTORY_AUTO_TRIM) = **tip**

## 0. Kit answers (contract question first)

### (a) GPU results landing in title memory: what must a reader of "landed" see? Does a lock-free bitmap keep it?
- [KIT] The title may read what the GPU wrote only after a fence shows that work done. The fence value has to be written after the caches are flushed. `[kit-ref:3f277511]`: a bottom-of-pipe point means the work is finished but gives no promise about its memory writes. The packet that writes a fence value can also flush and invalidate caches, and barriers use it for that. Ordering comes only from fences, partial flushes and cache operations (see also MAX-GDKX-TRACKING-1 §1.3-1.4).
- [INF] So what the title can see is "fence value N, then every byte of the work before N". In our code that is the job of the settle and wait-for-landings path: landings finish before the fence the title polls shows N. The landing bitmap plays no part in it.
- **Kit silent** on the bitmap itself. It is host bookkeeping the title never sees. It records "a landing wrote this 4 KiB since the last refresh looked", so a refresh can compare the page instead of sending it up whole (`land_echo`).
- [CODE/INF] What the bitmap needs:
  1. A refresh that sees a bit set must also see that landing's bytes, in title memory and in the copy's CPU side. A note sets the bit (release) only after `land::piece` has put the bytes in.
  2. A refresh must never clear a bit it has not read. It must read the page only after the clear, and the clear must be an acquire.
  3. A missed bit is safe. The page is copied and sent up whole, as when `land_echo` is off, so the only cost is bus traffic. A stale bit is also safe: it costs one compare, under the same rule a real bit uses.
- **Does a lock-free bitmap keep this? Yes.** It needs `fetch_or(Release)` on note, and on look a `fetch_and(!whole_pages, AcqRel)` whose **return value** decides which pages were noted. One read-modify-write both observes and clears the bit, so each set bit is taken exactly once, and the bytes of every landing whose bit was cleared are visible afterwards. A bit set after the clear stays for the next look.
- [TEST] A variant that loads the word, then clears every whole page in it, lost landings at once. The randomized test failed in round 28 ("the last landing's bytes were never read"). So the test does detect this race.
- #3753's own form loads the word and clears only the bits it saw. That is also correct, because the RMW still orders after any landing that set the same bit again. Ours uses the RMW's return value, which also keeps two lookers from both taking one bit.

### (b) Emptying OUR host process's working set, when the console title owns its memory and has no page file
- [KIT] On the console, title memory is never paged:
  - `[kit-ref:543a145e]`: 64K and 2M page allocations get their physical pages when they are allocated, not on first touch.
  - `[kit-ref:1c3fa798]` ("Page Trimming heuristic"): the console's memory manager trims working sets only of pages whose contents it can rebuild, such as read-only file mappings and file cache. A page trim can also happen inside an allocation.
  - `[kit-ref:6c9912dd]`: paging the title's own data is opt-in (a writeable file mapping used as a "page file"). It is CPU-only, and the kit says to keep it off time-sensitive threads.
  - [INF] So a title is entitled to never take a fault stall on its own memory.
- **Kit silent** on emptying a PC host process's working set. That has no console equivalent.
- [TEST/INF] **Is it safe? For correctness, yes. For timing, it is a risk.** Emptying the working set changes no title-visible meaning:
  - Bytes stay.
  - Page protections stay (the guards of `crate::watch`).
  - Kernel write-watch bits stay. A page written before the trim is still reported as written, and a page only read after it is not. `autotrim::tests::emptying_the_working_set_keeps_write_watch_and_protection` checks this on this PC.
  - What changes is timing. Every page touched again faults back in on whichever thread touches it, including title threads. That is a soft fault while the page is on the standby or modified list, and a page-file read if the page was written out and its memory reused. That breaks the "no fault stall" the title is entitled to, so it is a hitch risk, measured per trim (§2).
- **Pages that must never be trimmed.** Windows does not trim locked pages anyway. In this tree:
  - [CODE] **Nothing of ours is locked.** A grep for VirtualLock, SetProcessWorkingSetSize, MEM_LARGE_PAGES, AWE and SEC_LARGE_PAGES finds nothing (`pipeline/library.rs:421` uses VirtualUnlock only to *drop* the library view's pages).
  - [CODE/INF] **Kernel-locked, so left alone:**
    - D3D12 heaps in PC memory (upload, readback, custom L0).
    - Title memory opened as a card heap (`inplace.rs` header: opening it locks every page).
    - Buffers with I/O in flight.
  - [INF] **Mapped views:**
    - Views of the title's pagefile-backed sections (xmem page pool, physical-page views). A trim drops only this view's entries. The page stays in the section, and other views of it are not affected.
    - The pipeline library file view is already let go on purpose.
    - Card memory mapped into our address space (write-combined private, mostly not in RAM per MAX-MEMORY-1 P0.1) only loses its CPU mappings. It refaults cheaply.
  - [CODE] **Readers that get slower after a trim:**
    - `texture.rs readable()` (only with `VICTORY_COMMITTED_QUERY=1`). It trusts the QueryWorkingSetEx valid bit, then falls back to a kernel read for each page. After a trim almost every page takes the slow path.
    - `copystat`'s memory map (diagnostics). It counts trimmed pages as not in RAM, so its "in RAM" numbers after a trim are not comparable with the ones before.
  - [INF] **Pages that would hurt most:** the hot per-frame set (copies' CPU sides, descriptor mirrors, title command and constant memory). These come back in the first frames after a trim. The 2 s fault count in the trim line measures exactly that.

## 1. Item 1: #3753 lock-free take_landed, `land_free` (LIVE)
**Both paths coexist cleanly, so the switch is live.** It is `land_free` / `VICTORY_LAND_FREE`, with choices `0`, `1` and `alt`, and the default `0`.
- **Data structure.** `landings: Mutex<Vec<u64>>` became `landings: LandBits` (`shadow.rs`, beside `land_echo`). It holds `OnceLock<Box<[AtomicU64]>>` plus `lock: Mutex<()>`. Both modes use the same words, so flipping loses nothing and leaves nothing behind.
- **land_free 0 (`take_locked`)** behaves exactly as before. The lock is held for every note and look, it goes page by page, and unnoted runs are cut to 64 KiB. The only change: what clears a bit (`fetch_and`) now also says whether it was set. Under the lock that always agrees with the load.
- **land_free 1 (`take_free`)** takes no lock:
  - A note does `fetch_or` per word (release).
  - A look first scans the words of its range. If no bit is set, it makes **one `copy(from, to)`**, which is the #3753 win: no lock, no allocation, no 64 KiB split.
  - Otherwise, a word with no bit set becomes one unnoted run (and adjacent ones join, uncapped). In a word with bits set, whole pages are read and cleared with one `fetch_and(AcqRel)` and decided by its return value. Partial pages are only loaded and keep their bit. Noted runs stay at 64 KiB or less (TITLE scratch).
- **Dirty and sent ranges** are the same set of bytes as mode 0, only joined differently.
- **Frame line (diagnostics builds only, `host/traffic.rs`):** "landings in title memory looked at… ; take_landed (land_free=N): X MB given, Y MB gone through page by page, Z ms". The MB are per frame; the ms is the time spent in take_landed per frame, copies included.
- **Files touched:** `shadow.rs` (struct, note_landing and take_landed bodies, tests), `perf.rs` (+1 Live, ALL 61), `host/modmenu.rs` (+1 Switch, 81), `host/traffic.rs` (line).
- **Overlap with aliascard2:** in shadow.rs this touches only the `landings` field and its constructor line, `note_landing`/`take_landed`, a new block after `ECHO`, and `landing_tests`. The perf.rs and modmenu.rs list counts will give a trivial conflict if both add a switch.

## 2. Item 2: #3749 automatic K32EmptyWorkingSet, `VICTORY_AUTO_TRIM`
- **No existing trim to reuse.** fxceless #1286 "ram_trim" (`3eb0ba79c`, in mod39, which was rejected) is **not in our base**. It is MEM_DECOMMIT of dead shadow pages, pool and DXIL trimming, with no EmptyWorkingSet. Our tree has **no F7 flush** (F7 is the vehicle-camera key in `gameinput.rs`). The "F7 empty_working_set in resource.rs" that #3749 mentions is the upstream tree's, not ours. So the trim is new (`autotrim.rs`). It reuses `residency::memory_status`, which means `VICTORY_SIMULATE_RAM_MB` applies to it.
- **Switches** (launch-time):
  - `VICTORY_AUTO_TRIM=1` turns it on (default 0, and then not even the thread starts).
  - `VICTORY_AUTO_TRIM_MB` sets the line (2560).
  - `VICTORY_AUTO_TRIM_EVERY_S` sets the least time between trims (8).
- **How it runs:** on its own thread `victory-auto-trim`, started by the once-a-second sweep. It samples every 250 ms while free memory is under twice the line, else every second.
- **One line per trim:** `working set trimmed (VICTORY_AUTO_TRIM, n): free A MB under L MB; B MB out of the working set (W -> W' MB) in T ms, free F MB after it; in the 2 s after: P page faults (R/s, R0/s before), working set back to W2 MB`. The fault-ins come from PageFaultCount, which is cheap and needs no ETW.
- **Risk.** Trimming and then faulting back in is where the hitches come from. On this PC (31 GB) free memory during play is 0.3-2.6 GB (MAX-MEMORY-1), so **at the 2560 default it would trim every 8 s nearly all the time.** Do not judge it with the default line here.

## 3. Tests (targeted, `--test-threads=1`, each new one `--exact` alone)
- New, all pass:
  - `shadow::landing_tests::landing_bits_lose_and_double_nothing_with_landers_and_a_looker`: 600 rounds of 3 landers × 150 notes and 1 looker. Each call randomly takes the lock or not, so the switch is effectively flipping throughout. It checks the last bytes of every page are read after the bit is cleared, the bit is taken no more often than it was noted, no bits are left, and that the looks really overlapped the landers. It passed 3 of 3 times, and it fails on the racy variant (§0a).
  - `shadow::landing_tests::both_ways_of_looking_at_landing_bits_agree`: 2000 random cases. Both modes report the same pages noted and leave the same bits. Runs are contiguous and cover the range, and noted runs are 64 KiB or less.
  - `shadow::landing_tests::what_a_landing_wrote_is_not_sent_up_again` (mode 0) and `…_without_the_lock` (mode 1). This is the existing test, now run through `take_landed_in`.
  - `autotrim::tests::trims_come_under_the_line_and_not_too_often`.
  - `autotrim::tests::emptying_the_working_set_keeps_write_watch_and_protection`: a real EmptyWorkingSet on this PC.
- Existing tests:
  - With `VICTORY_LAND_FREE` unset: `shadow::` 74 ok (1 ignored), `land::` 7 ok, `lazy` 10 ok, `perf::tests` 5 ok, `host::modmenu::tests` 19 ok.
  - With `VICTORY_LAND_FREE=1`: `shadow::` 74 ok, `land::` 7 ok, `lazy` 10 ok, `host::modmenu::tests` 19 ok.
- Clippy on victory-gpu `--lib --tests` reports no warning in the changed lines (all its warnings are older).

## 4. Judge plan
1. **land_free (one diagnostics session, live, no restart).** The build is the tip plus whatever batch it rides in.
   - At the heavy spot where take_landed was high (the one with the 174 MiB title buffer, which #3753 measured at 17.45 MB/frame), stand still with a matched view and set `land_free=alt` (20 s halves). Alternatively use set_switch 0 → 1 → 0 at about 30 s each.
   - Read each half's frame lines:
     - (i) the `take_landed (land_free=N)` part: MB given, MB page by page (expect a large drop with 1) and ms per frame;
     - (ii) **matched-draw prep ms** and frame ms from the usual frame lines, compared only between halves with matching draw counts (the alt line marks MIXED halves, so drop those);
     - (iii) the ECHO MB ("held already and left" and "the title's too") should be about the same in both halves. With 1 it must not rise: a rise means pages are being missed and sent up.
   - Answered in about 2 min (3 alt cycles). Stop the run then (`STOP-RUN`).
   - Pass: page-by-page MB down and prep ms not worse, with no visual change.
2. **AUTO_TRIM only one of these two ways:**
   - (A) a real 16 GB-class PC (`VICTORY_AUTO_TRIM=1`, default line);
   - (B) here with a **lowered** line, so it trims only in the deep dips and not every 8 s: `VICTORY_AUTO_TRIM=1 VICTORY_AUTO_TRIM_MB=1024 VICTORY_AUTO_TRIM_EVERY_S=20`.
   - For a 16 GB rehearsal here, add `VICTORY_SIMULATE_RAM_MB=16384` and keep the default line.
   - Watch the trim lines: MB out, ms, the 2 s fault count and rate against the rate before, and the working set it grows back to. Also watch the frame-time spikes in the 2 s after each trim and the free-RAM floor.
   - Pass: the floor rises (#3749 [T] 4080: 72 MB → 2438 MiB) with no visible hitch at the trims.
   - Do not run it in the same session as the land_free A/B: the faults would skew the prep ms.
