# BESIDE-FIX-REVIEW-1: max/beside-fix (d14e16043, b277de7bf on 4d97b1b0d), independent review (2026-12-01)

Read-only; no cargo run, no game. Tree W\build-beside, files crates\victory-gpu\src\{watch.rs, titlewrite.rs, host.rs, copystat.rs}. Labels: CODE (read), GUESS. Rules by id of docs\contracts (CP-A25, LD-A1, LD-A13, WT-A1), own words. Tests were judged by reading, not by undoing the fix and running (read-only brief).

## Verdict: MERGEABLE OFF (switches stay off; no run until P1-A and P1-B are answered). No P0 left.

## 1. Are P0 / P1 closed, and does each test fail for the stated reason

| Finding | Closed? | Fix (file:line) | Test, fails with only the fix undone? |
|---|---|---|---|
| P0-1 texture tell | Yes | watch.rs `put_beside` ~2026 `fresh |= BESIDE.claim(..)`, `told_beside(block)` ~2043 (after bits, permit dropped); `told_beside` ~2052 | `a_title_store_beside_a_guard_tells_the_texture_pass_at_every_view` (watch.rs ~10440): undone -> TOLD empty -> `want` mismatch: fails for the stated reason. Control with tell off present. Re-tell after an asking took the bit is covered. OK |
| P0-2 same-value dropped | Yes, every route | titlewrite.rs `store` ~436-455 (same -> `put_beside` weight 1, told); `in_pieces` ~289-305 (`same` only counts, put in all the same); `nothing_put` deleted. A refused same-value store (Busy, Low, NoPage, Full, unaligned lock) falls to the old paths and opens the block: told. | `a_counter_reset_beside_the_guard_reaches_a_copy_left_on_the_card`: undone -> store and memset of the held value are skipped, block not in the asking's answer -> `card` stays 7 -> fails for the stated reason. Controls (new value, both forms) present. WEAK in what it proves, see section 5. Old test `stores_and_copies...` was changed from "tells nothing" to "told" (right) |
| P1-1 bytes before bits | Yes for `guard` single block | `InFlight` (watch.rs ~1896-1940), raised before `put`, dropped after PUBLISHED.clear; read in `published` 2387, `publish` 2251, `guard` fast path 3790, `guard` per-word `known` 3871 | `a_store_seen_by_another_thread_is_told_to_its_asking`: undone -> asker finds clean -> `Some([])` != `Some([page])`: fails for the stated reason. BUT it calls `guard()` directly on a one-block range: it hits only 3790 (fast path). Not covered: `published()` (2387, reached by `writes_with` before `guard`: undo it and the test still passes), `publish()` (2251), the multi-block `known` word (3871, in_flight_word). See P1-A |
| P1-2 low-priority permits | Yes for below-normal threads | `below_normal()` ~1960, checked before the permit in `put_beside` ~2003; COPY pieces <= 4 KiB (`PIECE`, titlewrite.rs 196, 290) | `a_thread_below_normal...`: undone -> thread enters put, holds the permit, remap not granted in 50 ms -> fails for the stated reason. It cannot tell Low from any other `Cannot` (Busy by a parallel test also gives Cannot), the Low counter test does. `a_copy_beside...four_kib`: undone -> `longest` 64 KiB -> fails. OK |
| P1-3 blind counters | Yes | `R` refusals + `line()`; `line()` printed from host.rs 15685 (lean builds too) | `what_is_not_done_beside_the_guards_is_counted` asserts exact deltas `[1,1,1]` of PROCESS-GLOBAL counters while other tests call `put_beside` in parallel: flaky (P2). The Dense check `> dense` can also pass from another test |
| P1-4 cold fill faults 5x | Yes, by policy | `sparse`: `full < 1` (titlewrite.rs ~323) | `a_site_that_filled_a_block_is_refused_at_its_next_store`: undone (old `full < 4`) -> next store still put beside -> fails for the stated reason |

Residual still true after the fixes: the permit is held by a NORMAL-priority thread through a time slice (not a freeze, bounded); a normal thread starved by higher ones holds it longer. Whole-process idle class is not seen by `GetThreadPriority` (relative).

## 2. Order and in-flight count (CODE)

Order in `put_beside`: refusals -> `title_memory_reading_now()` (try, no wait) -> `beside_page` -> **raise** (SeqCst add per view + ANY) -> bytes -> `count` -> BESIDE claim per view (fetch_or) -> PUBLISHED.clear per view -> **lower** -> drop permit -> tell.
- Another thread reading the bytes sees the raise first (x86: the raise is a locked op before the byte stores; the asker loads ANY after reading the bytes). It answers "written" and leaves the bit; the bit comes, the next asking says written again (one extra block, safe).
- Asker sampling BEFORE the raise: its answer predates the store (fine). Asker that took an earlier bit between our claim and lowering: answers written, fine.
- Submission / remap: the permit is held until the bits are set: a remap cannot run between bytes and bits. The tell comes after the permit is dropped: window between bit and tell only costs the pass an extra late look (slots become due, then read from bytes that are already in). The asking that takes the bit re-guards before the pass reads (`arm_for_textures` goes through an asking because BESIDE.any makes `published` false), so "fresh only" cannot lose a second store: either the first tell's slots are not read yet, or the asking that re-guarded took the bit.
- Fault/panic between raise and lower: `InFlight` is a Drop guard, runs on unwind (panic=unwind, no profile override found). Thread killed (TerminateThread) or exit inside `put`: the counter leaks forever: that block (hash slot, 8192 slots, aliasing) is told written at every asking and `INFLIGHT_ANY` stays > 0 so every asking pays `in_flight_word` (64 loads per word). Cost, not data loss, not a freeze. P2.
- Nesting: put inside put on one thread cannot happen (the closure stores to our view, no fault). Two puts, same block, two threads: counts 2, both lowered. Wrap: u32 per slot and ANY, would need 4e9 puts in flight: no. Block freed / remapped while raised: the marks are stored in the guard and lowered by the same value: symmetric.
- Aliasing of the hash only adds "written" (safe side). A block hashed over 4096 blocks: `in_flight` says any (safe).

## 3. Permit and lock holds (freeze class)

- No new wait under the permit: `title_memory_reading_now()` is try; `raise`, `claim`, `clear`, `Instant` are lock-free; `below_normal` is a query. The hold is measured (`HOLD_MAX`) and printed.
- Tell is OUTSIDE the permit and the guards' lock. It is a NEW wait on the store/copy path with tells on: `pages_of` (VIEWS read lock: a writer in the runtime's view code makes us wait), `GUARD_TOLD` mutex per view (short), a Vec allocation in the fault handler. The opening handler already does the same (watch.rs ~2100), so the class is not new for COPY (`opened_for_writing`), but STORE promised "no lock of the guards'" (WT-A1): it now has two short ones. Bounded by holders I did not time (not checked: who holds VIEWS for write, how long). P1-B.
- Switches OFF: `put_beside` is not reachable (callers titlewrite.rs 298, 443, 464 are behind `stores_on()` / `copies_on()`; `put` descriptor path too). No new wait. The ANY loads take no lock.

## 4. Off = same behaviour?

Additions that run with the switches off (all one `INFLIGHT_ANY.load(SeqCst)`, a plain `mov` on x86):
1. `published()` watch.rs 2387 (hot: every asking, thousands per frame);
2. `publish()` 2251 (only reached when `BESIDE.any` is false, so on every publish);
3. `guard()` fast path 3790;
4. `guard()` per-word `known` 3871 via `in_flight_word` (one load per word per asking, 64-block words).
Other off-path changes: `host.rs` 15685 `titlewrite::line()` (5 s line, returns None off; reads `stores_on/copies_on`: cold); copystat.rs log text. `nothing_put`/`sparse`/`in_pieces` changes run only when on.
Wrong or stale value when off: `INFLIGHT_ANY` is written only by `InFlight::raise/drop`, which only `put_beside` calls, so it is 0 for the whole run: all four answers equal today's. A stale non-zero is possible only after a leak (section 2), which needs a put, so only with the switch on or after an A/B turned it off mid-run (`ab::bit`): then the answer is "written" (safe). Not byte-identical code, same behaviour.
To make off literally unchanged: gate all four on ONE cold flag that is already loaded there: `light()` is already read in `published` and `guard`; add a `static BESIDE_EVER: AtomicBool` set once by the first `put_beside` and test `BESIDE_EVER.load(Relaxed) && in_flight(..)` (a cold line, never written when off), and hoist the check out of the per-word loop at 3871 (one load per asking, not per word). `INFLIGHT_ANY` itself shares a cache line with nothing known to be hot, but is not padded: pad it (`#[repr(align(64))]`) once on.

## 5. What the same-value test does not show

`a_counter_reset...` models the copy-back as "a block said written is read whole from title memory": `card = if told { held() } else { was_card }` with `was_card = 7` a local. It would pass with any told block, whatever Shadow does. Not shown:
- that a REAL Shadow with `ub_left` / `unified_back` / `fastcopy` / WC_NO_BACK=2 (shadow.rs 6734-6863) copies a told block whole when title memory equals what the Shadow last copied: its own compare (`nothing_new`, `ahead_in`, fingerprint, range memo, `copy_stale`) may skip bytes equal to its snapshot: the counter we fear (title memory 0, snapshot 0, card 7) is exactly "compares against something already changed". Needs a test through `Shadow` with the card at 7.
- the order against landings (merge by card change, land.rs) and `written_since_taken`;
- 8 views / aliases, multi-block, kernel-written pages; locked or xchg forms of same-value (never dropped, not asked);
- the memset path is a model too (`real_set` writes in the test; real import `memset` bound via `import`, not a title call).

## 6. Cost per store with the switch on (GUESS, no measurement)

Same-value store now: decode + `same` read (as before) + full put: `GetThreadPriority` (a syscall in the fault handler, ~0.3 to 1 us), try-take of the permit stripes, `beside_page` (VIEWS read lock + map lookup), 2 SeqCst adds per view plus ANY (shared line, contended across title threads), `Instant::now` x3 (QPC, ~25 ns each), fetch_or + fetch_and per view, then the tell when the bit is new: `pages_of` (BTreeMap range + Vec clone), `guard_told` per view (mutex), 4 atomics. About 1 to 2 us over the old skip, on top of the fault itself (several us). Before, same-value cost one atomic.
Downstream cost is larger: the told block makes the next asking say written (a 64 KiB block re-read and compared or copied, texture slots made due: measured 573,720 slots from 3.5M title writes in run 072054, 6.9M addresses under texture views; same-value stores were about 66 % of S0's re-send). So the S0 gain from skipping same-value stores is gone by design; only the per-store protection change is saved. COPY: a 64 KiB memcpy is now 16 puts (16 x permit take, bits, ANY) and each piece counts weight 1 against 32 (two block copies per taking, then `opened_for_writing`).

## Findings

- **P1-A** In-flight test covers one of four read sites (`guard` fast path). Add: (a) through `writes()` / `published()`, (b) a two-block range for `known`, (c) `publish`. Each must fail with its own line undone. Also the test spawns a thread that calls `guard` while the putter holds the mapping permit: if `guard` needs a permit and another test queues a remap, ticket order can deadlock the test (not checked).
- **P1-B** Tell adds VIEWS read lock, GUARD_TOLD mutex and a Vec allocation to STORE's handler path (WT-A1 wording "no wait in a store" no longer true with tells on). Time the holders, count the longest wait in `TELL[3]` (it records ns total only: add a max).
- **P1-C** (test truth) the same-value test models the copy (section 5): add a Shadow-level case with the card ahead before any run in WC_NO_BACK=2 / fastcopy.
- **P2** `sparse` threshold `full < 1` is unmeasured policy: one full block poisons a hash bucket (1024 buckets) for up to 4096 refusals. Collisions of rare sites get refused; count and watch. `store` same-value path falls through to a second `put_beside` when refused, so Busy/Low are counted twice per store and Full weights twice. A `put` that did nothing (`done == false`, locked unaligned) is told for nothing, still. Counter leak on thread death (section 2). `what_is_not_done...` flaky on global counters. `same()` still reads the title address in the handler before the permit (P2 of the first review, not touched). SAME_RECORDS descriptor skip (titlewrite.rs 259) untouched, still drops same-value descriptor copies.
- Not broken by me: the order bytes -> bits -> published clear -> lower; no new wait under a permit; refusals of the same-value store all fall to opening; off-path equivalence; `fresh` re-tell after an asking took the bit; hash/aliasing is the safe side; wrap.
- Not checked: no test was run or undone (read-only), so "fails for the stated reason" is by reading; Windows hardware shadow stack; holders of VIEWS write; real Shadow copy-back rules for told-but-equal blocks (section 5); whether `guard` takes a mapping permit; the on-demand branch (bae0aa673) interplay (the `put_beside` hook for held blocks is not on this branch: never carry the switch to an exe with held view pages); cost numbers are GUESS.
