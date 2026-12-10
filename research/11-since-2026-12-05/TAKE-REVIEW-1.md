# TAKE-REVIEW-1: independent review of VICTORY_HEAP_HOOKS=take (Opus 5.5, 2026-12-07, read only)

## Verdict: DO NOT DEFAULT (today). OK AS EXPERIMENT for the user's opt-in play sessions.

Reason class: **insufficient measurement** (main) plus **implementation limitation**. Both are I_Lim or U_Lim. Nothing here is H_Lim.
- Insufficient measurement: no correctness observer runs in take mode itself (R45's line says "not asked (no observer)" and "reads NOT OBSERVED"). The only evidence is two frames by eye. The ~350 REALLY STALE pages a frame from check mode are not split yet (S2), and a race in check's own wait logic (F1) is enough to explain most of them.
- Implementation limitation (I_Lim): take has no healing path. A page that is written but never named stays stale on the card until something names that page again (F2). Our own writes and the kernel's writes into title memory are never named (F3).

**To make it a default, BUILD WITH CHANGES:** C1 to C4 below, then one check launch with the new counters.

Contracts:
- Take keeps CP-A25 / WT-A19 only if every write before the submit call gets named before the serve. Today that is not shown.
- Take relies on CP-A7's forbidden signal (the title's cache flush) unless the memory type of the flushed ranges says otherwise (O4).
- The user's 12:27 / 12:28 picture (speckles, blotchy glow, ghosting) is not attributed by this review. MAX's reading is that the same marks show in R19, before any heap hooks. I did not check that.

## Scope

| id | status | evidence |
|---|---|---|
| S1 | done | Diff 2a7a8859b..b08c5fede reviewed (7 files) plus share.rs, descriptor.rs, copyengine/watch chokepoints. Findings F1-F8 below, each with file:line, contract rule and the smallest fix. |
| S2 | done (split by mechanism; magnitudes are GUESS until O1-O4) | Four classes, each tied to code and to R44 numbers. One finding is that the "sent late 506 / in time 0" split carries no information (F6). The smallest observations O1-O4 are named. |
| S3 | done | DO NOT DEFAULT. Reason class above. The list of what I tried and could not break is at the end. |

Sources:
1. Code graph: `graphify explain` on heap_events::instead_of_asking (one caller, watch.rs:762) and on copyengine::ours_writing (callers kernel_will_write and ours_wrote). These led to F3. The graph is from eecde0123, so I checked every line against b08c5fede with `git show`. The harness refuses any command that names build-integration, so I read the commit through ext\VIctory's object store.
2. Contracts: CP-A25, WT-A19, LD-A1, MEM-A27, CP-A13, MEM-A16, plus CP-A7 (layer view), which turned out to be the key rule.
3. Larp (ref\larp-20261207): the heapfeed.rs header (1-50) and heap_events.rs 440-455. Larp's transient-retired code is the same as ours. Larp also has no write watch and no healing path. Larp's check states the same three-way ambiguity and adds a follower (`Follow`) that we do not have.
4. Kit / Exa: not used. Every question here is about our code and the existing contracts, and the contract rows already carry the kit's statements.

## Findings (S1)

**F1 (P1, the check's own artefact; CODE): a naming that lands while an asking runs opens a false wait that only the page's next naming closes.**
- Where: heap_events.rs:2137-2148 `asking_begins` (ASK_SEQ becomes n), :2100-2116 `reported` (stores seq = ASK_SEQ+1 = n+1), :641-647 `found_by` (`v <= asking`, so n+1 is "not before"), :501-518 `classify` (opens the wait), :603 `name` (closes a wait only if one is already open).
- Sequence: the title writes P. Asking n begins and the kernel finds P dirty. The hook names P (pending set, seq n+1). Then `classify` runs and sees P as "unnamed", so a wait opens. That naming has already passed, so the wait stays open until P's next naming. For a page named once per life of a recycled frame heap or pool, that next naming is the next life, 2-3 frames later.
- Effect on the counts: the page counts LATE (if read), "named 2+ frames after the serve", and REALLY STALE. Simulated take ran before the naming, at :1964 → :1134, so its hash is older than the bytes now.
- It matches R44 (MEASURED): 2+ frames is 213.42 of 229.54 write-back, 159.38 of 164.50 transient released and 63.81 of 65.73 table fill.
- A second variant: concurrent askings classify out of order. `found_seq.swap` at :642 lets a lower-numbered asking judge after a higher one, which also opens a false wait.
- No test covers this. Every test names a page either before the asking begins or after `classify`; `named_before_the_asking_is_told_from_named_after` stops at the found_by result.
- Contract: SILENT (host bookkeeping only). But it makes the evidence against take unreliable in both directions.
- Smallest fix: in `classify`, re-read hook_seq / dev_seq after setting unnamed_at. If either is greater than the asking's number, close the wait at once, count it as "named while asked" by kind, and add a test that names between begin and classify.

**F2 (P1, take itself; CODE + MEASURED): no healing path.**
- Where: watch.rs:762-768. Take answers without the kernel and leaves the kernel's bits set, but nothing ever asks over those bits while take is on: the twin's askings are all taken (R45: 19.6/19.6) and no sweep runs.
- A MISSED page (R44: 1.50 a frame, 39 pages, runs at heap+0x66f0000 / +0x68d4000) stays stale on the card until its next naming. For a page written once, that is the rest of the session. R44 also shows "MISSED and read while waiting 15 / 14 / 0 pages": 14 MISSED pages were read while REALLY STALE.
- What breaks: CP-A25 duty / WT-A19 (a write before the submit call is lost to every later reader), for every such page whose write came before the call.
- Smallest fix C1: take + a rotating kernel asking with reset over 1/16 (or 1/64) of the heap per title frame, fed into the journal like any asking. It is takesafe without the late-prone set.
- Cost: one whole-heap asking costs about 0.29 ms (MEASURED: 4.98 ms / 16.9 askings in R44), so a 1/16 slice costs about 0.02-0.05 ms a frame (GUESS). Stale pages heal within 16 frames.
- takesafe's 5.10 ms comes from its late-prone set (1,278 runs), not from the sweep.

**F3 (P1; CODE): our own writes and the kernel's writes into heap pages are never named.**
- Only `descriptor.rs:1941` and `:2225` call `device_wrote`.
- Not named:
  - copy-back landings (`copyengine::ours_writing` / `ours_wrote`, copyengine.rs:875, 913);
  - kernel writes made for the title (`watch::kernel_will_write`, watch.rs:8730: file / DirectStorage-style reads, WT-A20: no fault, no hook).
- R44 S4's "46 pages written with no user-mode fault" fits this class (U_Lim which writer).
- Effect: under take the twin keeps the old bytes for those pages until a hook names them. A copy-back into a heap page whose card copy is a different resource leaves the twin behind title memory.
- Contracts: WT-A20 (these writes have no hook, so take cannot see them unless we name them), CP-A25 duty.
- Smallest fix C2: call `heap_events::device_wrote(at, len)` (or a new kind) at the end of `kernel_will_write`'s write and of each copyengine landing route. Both are existing chokepoints.

**F4 (P1 as a configuration hazard; P2 today; CODE): take answers are recorded by the share layer as real resetting askings.**
- watch.rs:725 calls `share::asked(first, last, began, …)` for the take answer too, and share.rs:422 records the range as covered (`COVER.record`).
- share.rs's rule (header, lines 12-19) assumes "a resetting asking that began after the call put every such write in the journal". A take answer does not satisfy that.
- With VICTORY_WATCH_SHARE=1, a later consumer of the same submission would be served take's partial answer from the journal, with no kernel call. That breaks CP-A25 for unnamed writes, beyond the twin.
- The R45 profile has WATCH_SHARE=check, so behaviour is unaffected, but share's check counts are polluted by take answers.
- Smallest fix C3: do not call `share::asked` for an answer from `instead_of_asking`. Or refuse take at launch when WATCH_SHARE=1, and print the refusal.

**F5 (P1, contract; U_Lim until O4): the largest naming kind is the title's cache write-back** (6,045-6,957 calls a frame, 17-18 MB).
- CP-A7 (layer view, CP.md:88): the layer "may not use the title's cache flush as the signal that bytes changed: the title does not have to call one for coherent or WC memory".
- If the named frame heaps are cached-noncoherent memory (MEM-A27), the flush is the title's duty before the GPU reads, so it is a sound signal and late write-back pages are not owed.
- If they are coherent or WC, take breaks CP-A7.
- Smallest observation O4 (one launch line): the memory type of the ranges the write-back hook names, and of the transient pool.

**F6 (P2, check labelling; CODE): the "of the submission sent late (VICTORY_TWIN_LATE) 506.35 / in time 0.00" split carries no information.**
- `late` in `submit_inner` (host.rs:13250-13300) is the normal pipelined path ("sent ahead with flights in the air").
- So the split does not separate post-call writes from anything. Do not read it as evidence either way.

**F7 (P2, reachability; MEASURED): the transient naming designed to come before the reader never executes.**
- `TransientRetired` (heap_hooks.rs:686, :698) has 0 reports in R44 and R45 (absent from "reports by kind").
- `gctx_kick_q` and `cctx_kick_async_q` (heap_hooks.rs:853, :874) are called 0.0 a frame.
- So transient pages are named only at release, after the GPU used them (transient released: 88.92 REALLY STALE a frame, 159.38 named 2+ frames after).
- Same in Larp (heap_events.rs:440-455), so this is not a porting error.
- The descriptor table fill hook names most transient descriptor records, which is likely why the picture holds. This is a GUESS: the descriptor step's own serve is not observed (F8).

**F8 (P2, observer gaps; CODE):**
- (a) `instead_of_asking` returns `None` uncounted when the book does not exist (heap_events.rs:1969, before `CANDIDATES` at :1973), yet the reason-3 label says "no book". The label is unreachable for that case.
- (b) LATE is judged only at the twin sync's serve (`served_by`). The descriptor step's use of a waiting page (host descriptors not re-made: CP-A13 layer duty, "may not skip re-reading a slot without a stamp") has no observer.
- A stale host descriptor whose old resource we have since destroyed would make the card read a freed view (device removal). That is a GUESS and the one P0 candidate. Smallest check: read whether `host.mirror` / the copied table holds its resource alive.
- (c) The take test (watch.rs:10429) would fail if its claims were false (named page only, no kernel reset, admission counts). Good. No test covers healing (none exists), the share interplay or F1.

What a late or missed naming does:
- Late: the list reads the twin's old bytes. The page is sent at the next sync after its naming, so it heals. Before C1 nothing else heals it.
- Missed: stale until the next naming, possibly forever (F2).
- Title read-back: title memory itself is not changed by take. But GPU work that read stale twin bytes writes results that copy-back puts into title memory, so the title can read results computed from stale input (LD-A1: a GPU store lands in place; CP-A25 duty).
- Who else writes the bytes between a write and its naming:
  - title threads (named by hooks, or not: F1, F7);
  - our descriptor device writes (named);
  - copy-back landings and kernel writes (not named: F3);
  - writes through another mapping (MEM-A16). R44/R45 show 0 named bytes outside the heap; unnamed alias writes are U_Lim (the 46 no-fault pages).

## S2: what the ~350 REALLY STALE pages a frame are

R44 (MEASURED) has 223.50 [the rest] + 124.81 [descriptor heaps] REALLY STALE pages a frame.
- The differing bytes come to 2,432 and 3,900 per stale page out of 4,096 read: near-whole pages.
- 339.08 of 348.31 come from syncs on the beside helper.

| class | mechanism (CODE) | evidence | share |
|---|---|---|---|
| (1) check artefact | F1: a naming during the asking leaves a false wait that closes only at the page's next naming; out-of-order concurrent askings do the same | 2+ frames dominates exactly the kinds that recycle (write-back, transient, table fill) | GUESS: the largest part |
| (2) wide view | read runs are the whole first page for root views and tables (`page_bytes`, heap_events.rs:1700-1712, 1770-1786) and whole looked-up ranges | near-whole-page differences fit a recycled page rewritten by its next user, not a list's few records | GUESS |
| (3) written for a later submission or frame | the sync runs after the title's submit call (queue::behind preparing thread, beside helper), so the kernel finds post-call writes and the compare counts them. CP-A25 freedom: not owed | 339 of 348 on the beside path | GUESS |
| (4) really stale for the list | writes before the call, named after the serve, inside bytes the list's shaders read | at least the 14 MISSED pages read while REALLY STALE (MEASURED) | unknown |

Smallest observations, in one check launch, all counters:
- **O1:** "named while asked" by kind, with the F1 fix. If late-2+ collapses, class 1 is confirmed.
- **O2:** per REALLY STALE page, which read tap brought it (root view first page / table first page / exact lookup), and whether its stale chunks touch any exact-lookup bytes. This splits off class 2.
- **O3:** at the title's put (`queue::behind::put`), reuse share-check's find-only snapshot (share.rs header) so each late page is marked dirty-at-put (owed) or dirty only after it. This splits 3 from 4.
- **O4:** one launch line with the memory type of the write-back-named ranges and of the transient pool. This settles F5.

Alternative to O2/O3: port Larp's `Follow` (does the later announcement carry the bytes the list was sent?).

## S3: what I tried and could not break

- **Pending bits shared by the twin sync and the descriptor step:** both consumers clear one bitmap. This is the same as the kernel's shared reset, because answers fan out through the journal (share.rs header, "reset by one consumer, seen by all"). Not broken. CODE, not run.
- **Ordering of naming and copy:** `name` stores pending with Release after the namer's writes, and take swaps with Acquire. Hooks name after `original` returns, except write-back, which names before the flush call but after the title's stores. Not broken.
- **Hook placement:** the admission refuses take until all 20 hooks are placed, and R45 shows 19.6/19.6 and 23.1/23.1 taken with unaccounted 0. The admission line itself holds, apart from F8a.
- **Ranges outside the heap:** `span` drops them. R44/R45 show inside-heap bytes equal to total bytes for every kind, so nothing was dropped.
- **Cost:** askings worth 6.57 ms a frame are gone in R45 (MEASURED line). The frame time (30.5-39.3 ms against the 35.4 ms ledger) has no profiler capture and is not a perf verdict (PROFILER-WIRE-1).

Changes for a default (C1-C4 must land before the next check launch):
- **C1:** the heal sweep (F2).
- **C2:** name our writes and the kernel's writes (F3).
- **C3:** keep take answers out of share's cover (F4).
- **C4:** the F1 fix plus counters O1-O4, then one check launch with take simulated.

If class 4 comes out about 0 and O4 says the write-back-named ranges are noncoherent, take + C1-C3 is a candidate default (BUILD WITH CHANGES). If class 4 stays in the tens of pages a frame, the route is Larp's feed at announcement or takesafe with the C1 sweep only. Both are I_Lim.
