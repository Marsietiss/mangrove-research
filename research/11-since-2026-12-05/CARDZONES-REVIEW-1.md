# CARDZONES-REVIEW-1: independent review of ca72a8793 (max/cardzones, VICTORY_CARD_TIMES)

Reviewer: Sonnet, 2026-12-05 23:3x. Not the author. No game, no cargo, no push, no posting.
Diff: `git -C build-cardzones show ca72a8793` against b4ea9748c (9 files, +1613/-13). The worktree is clean at ca72a8793.
Sources: code graph (`graphify explain` on host.rs::card_clock_line and send.rs::prompt_send), then the files.
Exa: one search, on resubmitting a D3D12 command list (results below).
Kit: not opened. No console contract question arises: this is a host-side instrument that touches no title memory.
Its only title-visible effect is card timing on the host queue, which the contracts leave SILENT (frame pacing). The commit names no contract rules; see P2-7.

## VERDICT: RUN WITH CHANGES

The switch-off path is clean (Q1 below). On, nothing corrupts title memory or changes fence order. Two small fixes (P1-1, P1-2) should go in before the run.
P1-3 and P1-4 must be settled before any card-time figure is used as a RESULT. A run without them only shows that the mechanism works.

## Q1. Switch off = same behaviour (CODE)

`on()` (cardzones.rs:84-87) reads `VICTORY_CARD_TIMES` once into a `OnceLock<bool>`; only the value `"1"` turns it on. Every hook returns on that cached bool before doing any work:

| hook | early return | sites |
|---|---|---|
| `start` | cardzones.rs:605 | draw.rs:1923 (replay), list.rs:765 (title Reset) |
| `ours` | cardzones.rs:613 | host.rs:13122 (close), streamline.rs:1088 (DLSS), streamline.rs:1795 (FG hudless) |
| `work` | cardzones.rs:649-651 | draw.rs:2342 (`bind_timed`; `bind` calls it at draw.rs:2333, so it runs for every draw and dispatch) |
| `vertex_bound` | cardzones.rs:979-981 | draw.rs:2237, 2279 |
| `close` | cardzones.rs:681 (`on() && device()`) | host.rs:13133 |
| `wrap` | cardzones.rs:695-697 -> `Cow::Borrowed(lists)` | host.rs:10032, 10128, 10535, 10928, 11264, 11299, 11879, 11937, 12536, 12601; send.rs:466 |
| `wrap_copy` | cardzones.rs:708-710 -> `Cow::Borrowed(lists)` | host.rs:10523, texture/ahead.rs:278 |
| `OnList::reset` | cardzones.rs:573 | host.rs:13200 |
| `tick` | cardzones.rs:908-910 | host.rs:16814 (outside the diagnostics cfg) |
| `report` | cardzones.rs:1155-1157 | host.rs:1294 |

- **No heap and no allocation.** `OnList::default()` (host.rs:9362) is a `Mutex<State::None>` plus an `AtomicU64`. `card_name: OnceLock::new()` is in all three HostPipeline constructors (pipeline/host.rs). Neither allocates. HostList and HostPipeline do grow in size (layout only).
- **No extra D3D12 calls and no change of order.** `wrap` and `wrap_copy` hand back the caller's own slice. `ExecuteCommandLists(&Cow::Borrowed(x))` derefs to the same `&[Option<ID3D12CommandList>]` the caller passed before. The `check` sites go `check` -> `&check[..]`, the same slice.
- **What off still costs:** one inlined `OnceLock` load and branch per hook (per draw at draw.rs:2342 and on each vertex/index bind). There are no locks and no D3D12 calls. The behaviour is identical; the machine code is not byte-identical.

Q1 verdict: **holds.**

## Q2. Switch on is safe (CODE + EXA)

- **Fences and ordering: no change.** Each bracket is `[stamp-before, our lists..., stamp-after]` in the same single `ExecuteCommandLists` call, so Signals still follow the same calls. Exa (MS Learn, ExecuteCommandLists remarks): separate ECL calls finish in order, and lists within one call may be merged. Keeping one call keeps our merging and state decay as they were.
  - Queue types match. Direct-ring lists are DIRECT and go only to `self.queue`/`host.queue` (all host lists are DIRECT, host.rs:9287-9290). Copy-ring lists are COPY and go only to the relay copy queue (host.rs:10211) and the textures-ahead queue (ahead.rs:202-203), both COPY.
- **No new wait on the submitting thread.** Existing waits get slightly longer: on the copy-back copy queue (host.rs:10523-10526), the fetch by the submitting thread (10928-10931) and textures ahead (ahead.rs:278-285), the after-stamp list sits ahead of the Signal that is waited for.
  - `bracket()` does a `Vec` allocation, two volatile reads and a `PENDING` lock. At host.rs:10535 it does this while `QUEUE_ORDER` is held.
- **Locks when on (no cycle).** The lock order is QUEUE_ORDER -> PENDING, TOTALS -> PENDING (tick:936), TOTALS -> FREE (Recording drop), list.zones.state -> FREE/PENDING. Nothing takes them the other way.
  - Hot-path costs: a per-list mutex on each kind change and on each vertex bind in PC memory, `FREE` once per 128 marks, and `PENDING` per list close and per bracket.
  - `work()` calls `crate::resource::host_resource()` and `GetDesc()` on every kind change; they are not cached (see P2-4).
  - None of these new locks are in docs/anchors/LOCK_ORDER.md (P2-6).
- **Ring sizing and indexing with 3+ frames in flight: correct.** Readiness is decided by whether the value changed, not by the lag. A recording still in flight at LAG=3 goes back to Wait and is read later (`due`, cardzones.rs:779-789). Frames in PENDING stay in increasing order: `register` loads FRAME under the lock, and the waiting items are spliced back at the front.
  - The bracket ring holds 1024. A slot is busy from `bracket()` until it is read, which is LAG plus card latency, about 4-5 frames. Above about 200-250 brackets a frame, `take()` returns None and the call goes out untimed, counted in `NO_MEMORY` (which is shared with marks; see P2-2).
  - Block indexing checks out: mark i -> block i/128, slot i%128; close stamp at index n; resolve `used = min(128, n+1-k*128)` at `first*8`.
- **Give-up and leak paths:** see P1-2 (bracket slot reused after give-up), P2-3 (PENDING and slabs grow while there are no presents), and P2-1 (blocks reused after a list give-up). Slabs and rings are never freed (an `Arc` held from FREE, and a static `OnceLock`), so the GPU never writes to freed memory. **No resource lifetime bug found.**
- **Copy-queue timestamps fail cleanly.** The code checks `D3D12_FEATURE_D3D12_OPTIONS3.CopyQueueTimestampQueriesSupported`, then that `GetTimestampFrequency` is not 0, then that `Ring::new` succeeds. Any failure gives None -> `Cow::Borrowed`, with one info or warn line at startup (cardzones.rs:483-514).
  - The heap type is `COPY_QUEUE_TIMESTAMP` with `QUERY_TYPE_TIMESTAMP` on COPY lists, which is correct.
  - Residual: the frequency is taken from the first copy queue that calls in, and both copy queues share it (P2-5).
- **No EndQuery into a closed list.** I tried to find a mark made after `close_now`. It can't happen:
  - `close()` runs its `ours` before the other close work, and `cardzones::close` runs just before `list.Close()` (host.rs:13122-13133).
  - DLSS goes through `list::external` -> `run_external` on the current open host list (list.rs:174-197).
  - The `replay` callers run on fresh lists (list.rs:386-400, 2680-2697) that were reset before they went idle (list.rs:333-340).
  - Defensive gap: `mark_now` opens a Recording on any list "whatever the switch says" (P2-8).

## Q3. Vacuous zero

- **Whole line: correct.** When no recording or bracket was read (`spans` and `kinds` both empty), the line says `NOT OBSERVED` with the counts of unreadable and given-up recordings, and LAST = None (cardzones.rs:1069-1078). Test: `unwritten_or_backward_stamps_are_never_summed`.
- **Partial observation: not covered.** This is P1-1. The `our own lists`, `copy queue` and direct-queue `attributed` figures each print `0.00` when their own observer was never armed. In that case `UNATTRIBUTED` equals busy only because nothing on the direct queue was read.
- **The offered must-fail tests:**
  - **WARP 128 MiB copy:** a real positive and negative control *for the bracket primitive* on a software device. But the test builds `[before, work, after]` by hand (cardzones.rs:1513). It never calls `bracket()`/`wrap()`, `register`, `Item::finished`, `sum` or `release`. If `bracket()` pushed both stamps before the work (swap lines 729-731), this test still passes. **It does not qualify as the must-fail for the production wiring** (P1-3).
  - **Ordering test** (`the_cards_stamps_come_back_in_order`): a positive control for multi-block resolve offsets on the host device. It would fail on a wrong `first*8` or block split. But:
    - It passes vacuously with no host device (`eprintln!` + return, line 1541).
    - With fresh slabs, `olds` are all 0, so a `times()` that dropped the `!= old` check still passes. The block-reuse path, which is the double-count guard, has no test (P2-1).
    - It drives `mark_now`/`finish` directly, not `close()` -> `register` -> `tick`.
  - **Off test:** `wrap("x", &[])` is `Borrowed` even with the switch on (the `lists.is_empty()` guard), so that assertion proves nothing (P2-9).
  - **Gate:** `tools/check-groups.json` has no group for these tests. The 23:23 CHECK line ran hostcopy, shadow, arch2 and others, but none of the 12 cardzones tests. "12/12" is the author's report, with no log or output in W (P1-4).

## Q4. Attribution

- **No double counting found.** Every wrapped call holds only our lists (sync, from-writers, prompt, check, fetch) and never a title host list. Title stretches and brackets cover different lists. Stretches inside a list follow one another and do not overlap.
  - The card can overlap work across list boundaries, so the sum can exceed busy. The line says this ("signed") and a test shows a negative UNATTRIBUTED.
- **Copy queue: kept out of the sum.** `all = groups.iter().take(COPY_GROUP)` (cardzones.rs:1089), and copy brackets are left out of `spans` (`direct = !b.copy`, 891). The test `the_line_gives_ms_a_frame_beside_the_cards_clock` checks this.
- **Denominator: matches the clock line.** `busy = ms - idle` uses the same `frames`, `ms` and `idle` values that `card_clock_line` turns into its "% busy" (host.rs:1292-1301). Both are per frame of the same second.
  - Two caveats, neither a bug:
    - The sums come from recordings registered 3 or more frames earlier, so the window is offset by about 3 of about 30-60 frames.
    - The card-clock "busy" means *our host queue had work queued*. It includes the queue's waits on other queues, which go to UNATTRIBUTED (the line says so). The tiles and indirect queues are in neither number.

## Findings

### P1-1 Group zeros that were never observed
**Sequence:**
1. Creating the direct ring fails (one warn line at startup).
2. Or every bracket finds its ring slot busy (`NO_MEMORY`).
3. Or the card does not support copy-queue timestamps.
4. The line then prints `our own lists 0.00` / `copy queue (beside, not in the sum) 0.00`, and "our work: none seen".
5. Our lists' time silently goes to UNATTRIBUTED.

The commit names the "our own lists" figure as the answer to "what do we cost", so a vacuous 0.00 is exactly the reading the rule warns about.

Similarly: if only copy brackets were read (no direct recording), the line prints `0 direct-queue recordings read`, `attributed 0.00`, `UNATTRIBUTED = busy`.

**Smallest fix:**
- Count what was read per group (lists read, direct brackets read, copy brackets read; `Totals` already has the data).
- Print `NOT OBSERVED` instead of a number for a group whose observer was absent (ring None, or 0 items read) and for attributed/unattributed when `spans` is empty.
- Test: totals with one copy bracket only -> the line has no `UNATTRIBUTED <number>` and says `NOT OBSERVED` for the direct queue.

### P1-2 A given-up bracket slot is resubmitted while it may still be pending
`Item::give_up` (cardzones.rs:898-901) releases the slot after 30 frames without the stamps being seen. The next turn of the ring (at most 1024 brackets later) executes the same pre-recorded list again.

**Sequence:** the host queue stalls for 30+ presents on a queue wait (or the card is slow during a hitch) -> the bracket is given up -> the slot is reused -> `ExecuteCommandLists` on a list whose earlier execution has not finished.

EXA (MS Learn, "Creating and recording command lists" and ExecuteCommandLists remarks): the app must make sure earlier executions have finished before it submits a list again, and the driver may patch submitted lists. Breaking this is undefined behaviour, a possible device removal.

Normal releases are safe in practice: the resolve is the list's last command, and a slot comes round again only 1024 brackets later.

**Smallest fix:** in `give_up`, do not release a Bracket slot. Retire it and count it (`RETIRED`, shown in the line). The ring shrinks only in a pathological stall.

### P1-3 The WARP must-fail does not test the production bracket
See Q3. **Smallest fix:**
- Build the sent array with `bracket(Some(Box::leak(Box::new(ring))), false, "known work", &[Some(list)])`.
- Assert the order of the returned `Cow::Owned` (first = `lists[2k]`, last = `lists[2k+1]`).
- Then run `tick()`-equivalent logic on the registered `Item::Bracket`: `finished()` is false before it runs and true after, and `sum` gives a `Kind::Own` with nonzero ns.

Mutation to confirm it is caught: swap cardzones.rs:729/731.

### P1-4 The tests are not in the gate, and the device tests can pass without a device
**Sequence:** a later change breaks `times()` or `bracket()` -> `tools/check.py` reports NO NEW FAILURES, because no group runs `cardzones::`.
Separately, on a machine with no device, both device tests print and return, so they report ok.

**Smallest fix:**
- Add a `cardzones` group to `tools/check-groups.json` (`cardzones::tests`, single-threaded because of `warp_turn`).
- Have the device tests panic with "NOT EXERCISED" when the rig is expected to have a device, or have check.py count them as not run.
- Keep the `--nocapture` output line `known work X ms, no work Y ms` as the evidence.

### P2
1. **Block reuse after a give-up, and a missing reuse test.**
   - A given-up title-list Recording (closed, never run, or run more than 30 frames late) returns its blocks to FREE. If that list runs later, its EndQuery and resolve write into blocks another recording now owns. The result is wrong numbers, caught only if the stamps run backwards. There is no memory hazard (slabs are never freed).
   - The `!= old` check that guards against re-summing a reused block's old stamps (a double count) has no test. **Fix:** a test that takes a reused block with nonzero olds and does not run it, then asserts `finished == false`.
2. **`NO_MEMORY` mixes dropped marks and skipped brackets.** **Fix:** a separate `BRACKETS_SKIPPED` counter in the line.
3. **PENDING and slab growth without presents.** `tick` runs once per present. With no presents (a load or a hitch) while lists keep closing, PENDING and the slab count grow (one 128 KiB slab per 128 recordings) until presents resume. The growth is bounded only by how long presents stop. **Fix:** cap PENDING, for example give up the oldest past N items and count them.
4. **Hook cost not fully counted.** On each kind change, `work()` calls `host_resource()` (possibly a lock) and `GetDesc()`. That is inside `Hook`, so it is counted. `vertex_bound`'s per-bind map lookup and state lock are not counted (Hook covers only a miss). **Fix:** cache the target size per pipeline+targets key, and widen the Hook.
5. **One frequency for two copy queues.** The copy ring takes its frequency from the first copy queue that calls `wrap_copy`, and both copy queues use it. On one adapter they are normally equal (GUESS). **Fix:** keep the frequency per queue in the Bracket.
6. **Lock order not recorded, and a first-call stall.**
   - The new locks (PENDING, TOTALS, FREE, OnList.state) are not in LOCK_ORDER.md.
   - The first `bracket()` creates 2048 command lists inline. That may happen on the relay path under `QUEUE_ORDER` (host.rs:10534-10535): a one-time stall at the first fetch, so the first seconds of a run are skewed. **Fix:** make the rings when the host starts with the switch on.
7. **No contract map.** The commit names no contract rules. This is a host-side instrument and the contracts are SILENT on it, but it adds card work on the queue the title's lists run on (timing only). **Fix:** one line in the note: SILENT, timing only, the off arm is the control.
8. **`mark_now` opens a Recording on any list.** It does so "whatever the switch says", including a list that is already closed if some future hook fires after `close_now`; it would then EndQuery into a closed list. No such path exists today (Q2). **Fix:** have `close_now` set the key to a sentinel, and have `mark` refuse to open on a closed list (or `debug_assert!`).
9. **The off test's `wrap` assertion is vacuous.** It uses an empty slice. **Fix:** use `[None]`.

## For the run (when it is allowed)
- The card's cost of the stamps is not measured. With a stamp at every PSO or target change (likely thousands a frame, up to 4095 per list), the instrument may change what it measures.
  - The switch is read once, so the control is the existing off run at the same spot. Compare its clock-line "% busy" and ms/frame with the on run.
  - If on is heavier by more than the noise floor, treat the per-kind split as skewed.
- Lines that answer the question:
  - `card times per frame ... TOTAL card busy ... attributed ... UNATTRIBUTED`
  - `marks dropped`, `given up`, `stamp slabs`
  - the startup line `the device supports / does NOT support timestamps on copy queues`
- After P1-1 is fixed: no group figure without its observer count.

## What I tried to break and could not
- Off path: any allocation, any changed call order, a missed early return. None found; all 10 hooks return first.
- Queue-type mismatch (COPY lists on a DIRECT queue or the reverse): none.
- EndQuery into a closed or reset list on the DLSS, hudless, list-cut, replay and idle-reuse paths: none.
- Lock-order cycle among the new locks and QUEUE_ORDER: none.
- Use-after-free of the query heap or read-back memory: slabs and rings are immortal.
- Monotone frames in PENDING under concurrent register and tick: holds.
- Block and resolve indexing at LIMIT=4095 (32 blocks, close stamp at 4095 -> block 31, slot 127): holds.
- Copy group leaking into the direct sum or the gaps: it doesn't.
- Denominator mismatch with the clock line: none (same `frames`, `ms`, `idle`).
- Draw marks unreachable in the default draw path: reachable (`bind` -> `bind_timed`).

Not checked: the card's behaviour of timestamps on the RTX 5080 (when a stamp lands relative to overlapping draws), and how many brackets a frame a real run sends (decides whether the ring overflows). Both need a run. I ran no code.
