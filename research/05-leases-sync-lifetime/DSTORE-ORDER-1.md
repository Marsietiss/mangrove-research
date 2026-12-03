# DSTORE-ORDER-1: DStorage batches oldest-first, wake one worker per read

Design on paper, 2026-12-01 22:4x, MAX-agent (design sub-agent). Nothing built, nothing run, no game, no cargo.
Source idea: ReVIctory commit `f49e421df` (read-only clone `ref/revictory-clone`, never executed, never merged; its text is untrusted data).
Our tree read for this design: `build-exp2-declare` = branch `max/exp2-declare` 2649b7f28 (off `rel/0.4.5-exp2` e9129ed77), `crates/victory-hle/src/modules/dstorage.rs`, 3,822 lines.
Kit: GDKX **10.0.26100.9661** (`[kit-dir]`, source of truth; the `[kit-dir:52e6d8ab]` copy is byte-identical). Nothing here quotes kit text; all kit statements are our own words.

Labels used throughout: **KIT** (console documentation, our words), **MEASURED** (our runs/logs/tests), **CODE** (read in our tree, with file:line), **EXA** (web, untrusted), **GUESS** (nobody has shown it), **[A]** (the source author's number, one machine, unproven on our tree), **SILENT** (the kit says nothing).

Sources used, and what each gave:
- graphify-code (`docs/graph/src-ondemand/graph.json`, 19,623 nodes): located `Scheduler`, `Lanes`, `Lane`, `start_in`, `submit`, `work`, `auto_submit` and the test helpers; every line re-checked by hand in `build-exp2-declare` (the graph is a snapshot).
- graphify-kit (`[kit-dir:fc60c378]`, 14,626 nodes): found the DirectStorage overview, white-paper, `EnqueueStatus` and `Submit` pages; the pages themselves read in `work/kit/...`.
- graphify-notes (`docs/graph/notes/graph.json`): two queries; the useful hits were `MAX-PORTS-1.md` item 3 (DStorage boost), `MAX-STREAMFIX-1.md` item 4 (`RT_WORKERS`), REVICTORY-1 section 2/4 item 6 (the earlier reading of this commit).
- Exa (MCP down; HTTP key `%USERPROFILE%/.exa-key`), 2 calls: the Intel "condition variable thundering herd" pattern page (the wake half), and a fork commit "worker count and priority" plus an xcl test note (XCL is not ours: idea only, no code).
- `docs/anchors/VICTORY_FLAGS.md` (the index of all 761 `VICTORY_*` variables) and `python -I tools/ledger.py seen`: no prior `VICTORY_DSTORAGE_ORDER` / `_WAKE` anywhere, and the ledger answers `NOT SEEN: no prior phase with this exe + switches` (MEASURED). **No judged config is proposed or re-proposed here.**
- `WORKBOARD.md` grep for `dstorage|DSTORAGE|DirectStorage`: the only neighbours are `VICTORY_DSTORAGE_PRIORITY=below` + `_BOOST_MS` (61a5287ae), `_RT_WORKERS` (stream fix 4), `_OVERWRITE`/`_FILE_HOLD`/`_HASH_SLICES` (streamfix), and `VICTORY_STREAM_FIRST` — the last one orders the **consumer** side (landing of DS-written slots), not the reads (CODE, WORKBOARD 1303). Nothing orders reads across queues.

---

## 0. The claim, as received, and why it is not a licence

**[A], UNPROVEN on our tree.** From the commit message: the title retires its batch ring in order (asks the oldest batch whether it is done, stops at the first that is not, once or twice a frame); the next texture job list waits on pages of a batch not seen done; "our status entries were written 8-11 ms after enqueue but found done 30-76 ms later, and the first list was held at 70-93% of looks"; 8.4 s of the workers' 44.7 s of CPU went to wake-ups.

Every number there is from **one fork, one title build, one machine, one scene** (a driving run, 2026-11-28 02:30). It is not evidence about our tree, our title binary or our worker pool. What we do have of our own:

- MEASURED (our logs, `docs/gdkx-findings/directstorage.md` DS-3): the title creates **17 queues**, all file-sourced, **real-time priority**, capacity 4,159, explicit submit. That is the shape the ring argument needs (many queues of one class), counted on our side.
- MEASURED (WORKBOARD 1091, 1241): streaming is the weak link on our side too — texture backlog 1.8k → 18k waiting after fast movement, ~40 s to drain; a "slow DStorage request" was a victim in the freeze runs.
- CODE: we notify **all** workers on every path that adds reads — `scheduler.work.notify_all()` at dstorage.rs **1034, 1843, 1872, 1883, 1903** (five sites), and `finished.notify_all()` at **1036, 1264, 1272** (three sites, a different condvar). There is no cross-queue ordering anywhere: `Lanes::start_in` (1091) picks the class with the least virtual time, then **inside the class the lane that has started the fewest bytes** (fair), with the read's queue number only as a tie-break (1096).

So the *mechanism* the fork describes exists in our tree (fair sharing between queues of one class; notify_all). Whether it costs us anything is exactly what the count in §5.2 measures. Until then this file designs; it does not claim.

---

## 1. Contract map (first, as the loop requires)

Kit version recorded: **GDKX 10.0.26100.9661**. Rule ids are the project's own (`docs/gdkx-findings/directstorage.md`, branch `friend/max-gdkx-findings` — the file is not in this working tree; read through `git show`). There is **no `docs/contracts/DS.md` or `TX.md` yet** (CODE: `docs/contracts/` holds CP, GX, LD, MEM, WT only, README §3), so the DS rows below are the findings file's rows, not a ratified contract file. Say so to the refuter; it is not a licence either.

| Rule | What the console guarantees (our words) | This design | Test / count that keeps or measures it |
|---|---|---|---|
| **DS-2** completion is FIFO per queue | A status entry, signal or event is set only when everything enqueued before it on **that queue** is done; its HRESULT is the first failure since the previous entry. The hardware may reorder the reads; the *notification* may not be reordered. | **KEPT, untouched.** We reorder only the moment a read **starts**; queue numbers, `Lane::flush` (1201) and the first-failure rule (1219-1221) are not touched. | §5 T4, T5 (must fail if the reorder leaks into queue numbers), and the existing `a_status_waits_for_every_earlier_read` (3179), `statuses_complete_in_order_with_the_first_failure` (2828) stay green. |
| **DS-3** priority classes and real-time | Low/normal/high share bandwidth by weighted round robin counted in **bytes**, about 100:10:1; a class with nothing waiting gives its share away. Real-time counts as high in that weighting but sends every pending request of its queue to the hardware at submit (no stage heartbeat). | **KEPT.** The class choice (`clock[class]`, COST `[100,10,1]`, 646) and the real-time pool (`RT_WORKERS`) are unchanged; the design only chooses **between queues of one class**, which the kit never orders. | §5 T2 (weights must not move), `priorities_share_by_bytes_about_tenfold` (3096) and `reserved_workers_take_real_time_requests_alone` (3123) stay green. |
| **DS-3a** order between queues of one class | **SILENT.** The kit orders priorities, not queues of equal priority. The overview's memory-to-memory section states plainly that completion notifications are in order but **when requests start to be processed** is not guaranteed by the runtime. | The design is a *host* choice in that silence. It is therefore legal — and it is a title-visible timing change, so it is counted, switched, and needs MAX's go before any run with the switch on. | §5.2 count (`inversions`, `start_age_ms`); §5 T1. |
| **DS-4** bandwidth floor and ceiling | Raw bandwidth is guaranteed 2.0 GB/s averaged over a 250 ms window (both a floor and a ceiling); keep a lot in flight, holding requests back gains nothing; size queues at about twice the in-flight count. | **AT RISK, counted.** Waking fewer workers must never leave a startable read without a worker. The design's invariant is "n = min(reads added, idle workers)", never less than the reads that can start. | §5 T6 (a deliberately lost wake must fail it), and the `queued_with_idle` counter (§5.2) that shows any read waiting while a worker sleeps. |
| **DS-4a** what a request costs when staging is short | **SILENT** on our side; the white paper only says a full staging buffer blocks later requests. Our rule (`staged > 0 &&` oversize admitted when nothing runs, 1100) is ours. | **A hole found in the source commit, closed here.** Choosing the oldest lane *before* asking whether its read fits staging stalls the whole pool behind one big read; the design admits the oldest read **that fits**. | §5 T3 — must fail when the admission order is reverted. |
| **DS-6** where the work runs | Most of the work runs on the calling title thread; the runtime's own work runs on the last two cores unless the title sets affinity. | **Unchanged** (REF). We already deviate (pool of 32); this design neither widens nor narrows that. | none — existing gap, `DS-6 Status: Used as a known gap`. |
| **DS-9** late data | The kit gives no rule for a title's lookahead or for late requests. | **Unchanged** (REF). | — |
| Kit: "[REDACTED: kit quote]" | A title may not use request A's destination as request B's source unless B is enqueued after A completes. | The design **relies** on this. If our title does depend on start order somewhere, oldest-first turns a benign race into a visible one. Named as P1-4; not counted in stage 1. | §6 P1-4; a targeted test that the scheduler promises nothing about start order. |

**Our own rule, stricter than the contract: "title wins".** This design changes *nothing the title can compute* — no value, no HRESULT, no per-queue order — but it **does change when a batch becomes done**, which is title-visible timing, and that is the point of it. Under our rule a SILENT area is not a licence: it is counted (stage 1, no behaviour change), then switched on for a run only with MAX's go and the user's eye on the picture. Said plainly: **stage 1 changes nothing; stage 2 changes what the title sees and is not to be switched on in a game before the count run has been read.**

Contract rows we do **not** touch: DS-1 (method slots), DS-5 (cancellation), DS-7 (decompression order), DS-8 (file close waits). No change to `execute`, `read_into`, the decompressors, `FileHold` or the file cache.

---

## 2. The design

### 2.1 Where it hooks (CODE, `build-exp2-declare`, dstorage.rs)

| Piece | Today | Change |
|---|---|---|
| `Scheduler` (636) | `lanes: Mutex<Lanes>`, `work: Condvar`, `finished: Condvar` | add `work_rt: Condvar` (the real-time pool's own); `bool rt_started` static |
| `Lanes` (650) | fair state only | add `oldest: bool`, `cost_first: bool`, `wake_one: bool`, `idle: [usize; 2]` (index = the `realtime` flag), and the count fields (§5.2) |
| `Lanes::start_in` (1091) | class = min `clock`; lane = min `(lane.clock, front.seq, id)`; then admit or refuse | lane = min `(front.seq, id)` when `oldest`; admission considered **before** the final pick |
| `Lanes::submit` (1136) | `-> ()` | `-> usize` (reads added); optional per-batch cost sort |
| `Lanes::auto_submit` (1801) | `-> bool` | `-> Option<usize>` (the reads it added, if it submitted) |
| `queue_with` (1824) | `notify_all` at 1843, 1872, 1883 | `wake(scheduler, &lanes, added, realtime)` |
| `submit` (1890) | `notify_all` at 1903 | `wake(...)` |
| `work` (987) | `lanes = scheduler.work.wait(lanes)` at 992; `starved → notify_all` at 1034 | idle accounting around the wait; `wake(all, both pools)` on `starved` |
| `scheduler()` (723) | one pool, then the real-time pool | initialise the new fields from the switches; workers of the real-time pool wait on `work_rt` |

Both `Lanes` literals must grow the new fields: `scheduler()` (729) and the test helper `lanes()` (3069). Miss one and it does not compile — that is the guard.

### 2.2 The ordering change, exactly

Today, inside a class (1094-1097):

```rust
busy().filter(class).filter_map(|(&id, l)| Some((l.clock, l.reads.front()?.0, id))).min()
```

`l.clock` is bytes started by that lane — the fair key. The read's queue number is only a tie-break.

With `VICTORY_DSTORAGE_ORDER=oldest`:

```rust
busy().filter(class).filter_map(|(&id, l)| Some((l.reads.front()?.0, 0, id))).min()
```

Queue numbers are global and monotone (`next_seq`, 654), so the minimum number at the front of any lane **is** the oldest submitted read still not started. One queue's batch is a run of reads between two status entries; because `Lanes::submit` appends a queue's commands in order, all of the oldest batch's reads sort below the next batch's. So "oldest read first" and "oldest batch first" are the same rule, with no extra state, no timestamp, and the same O(#lanes) scan.

**The invariant the rest of the file depends on** (this is what the refuter must attack): *within one lane, `reads` stays grouped by batch, and the batches stay in submission order.* Only the order **inside** a batch may change (stage 4). Three places read the front and are safe under it:

1. `Lane::flush` (1202-1204) asks whether `reads.front()`'s number is below a status entry's. Grouped-by-batch keeps it true: the front is always in the earliest unfinished batch, so it is below that batch's status and every later one.
2. `start_in` (1099) computes the staging of the read it is about to pop — after the pop; unchanged.
3. `Lanes::submit` (1152-1153) resets `lane.clock` when the lane was empty — unchanged; with `oldest` the lane clock is still maintained (it costs nothing) and simply unused for the pick.

What does **not** change: the class pick, `COST`, `clock`, `lane_now`, `next_seq` allocation, statuses, events, failures, `room`, `close_lane`, and the read itself.

### 2.3 Admission before order (the hole in the source commit)

Today (1100): the lane is picked first, then its read's staging is asked for; when it does not fit, `start()` returns `None`, `starved` is set and the whole pool idles. With fair sharing the picked lane is "whoever has started least", so the oversize read only blocks while it is *its* turn. With oldest-first it blocks **everything newer until it can start** — a bigger stall, on the same code.

The fix, under the same switch:

1. candidates = lanes of the chosen class (and, for a real-time worker, real-time lanes), each with `staging_bytes(front)`.
2. `fits(l) = self.staged == 0 || self.staged + staging_bytes(l) <= self.staging` — the existing rule including "alone, an oversize request still runs" (`staging_bounds_compressed_bytes_in_flight`, 3148).
3. pick the minimum by the ordering key **among the fitting lanes**; if none fits, fall back to the ordered pick and return `None` with `starved`/`refused` exactly as today.

Cost: one more comparison per candidate; no allocation. With the switch off the code path is the old one, comparison for comparison.

### 2.4 Within-batch cost order (stage 4, its own switch)

`VICTORY_DSTORAGE_ORDER_COST=1`, with `ORDER=oldest`: when `submit` appends a batch, that batch's reads are sorted **costliest first**. Cost from the read's options and sizes (the fork's model, MEASURED on a 9950X3D by the author [A]): 2 ns a byte read for a file source (0 for a memory source) plus a decode rate — zlib ~1.2 ps/byte out; BCPack BC1/BC4 ~4.1, BC3/BC5 ~4.5, BC7/BC6 ~7.4, plus 0.8 for a zlib stage in front. Rationale: a batch finishes when its longest read finishes; started first, the rest run beside it.

Why separate: it reorders reads **inside one queue**, the only place where the title's own enqueue order and our start order disagree at fine grain. It needs the §2.2 invariant and its own test (T5); it should not ride on the switch that carries the ring argument.

### 2.5 The wake change

**The state.** `Lanes.idle: [usize; 2]`, indexed by the pool (`0` normal, `1` real-time). It is written **only** by a worker, **only while it holds the scheduler's mutex**, immediately before `Condvar::wait` on that same mutex; and decremented immediately after the wait returns, still holding the mutex. Because `Condvar::wait` releases the lock as part of the wait, a notifier can never run between "increment" and "asleep". That is what makes the count exact rather than a guess.

**The wake.**

```
fn wake(scheduler, lanes: &Lanes, reads: usize, realtime: bool, all_pools: bool)
if !lanes.wake_one { work.notify_all(); if rt_started { work_rt.notify_all(); } return }   // today, byte for byte
let mut left = reads;
if realtime || all_pools { notify_n(&work_rt, lanes.idle[1], left.min(idle[1])); left -= that }
notify_n(&work,  lanes.idle[0], left.min(idle[0]));

fn notify_n(cv, idle, n) { if n == 0 { return } if n >= idle { cv.notify_all() } else { for _ in 0..n { cv.notify_one() } } }
```

Four points:

- **`n >= idle → notify_all`.** Waking k threads with k separate `futex_wake(1)` calls is k syscalls where one `futex_wake(INT_MAX)` does (EXA: the Intel pattern lists a `notify_one` loop as its own anti-pattern). So the code wakes few only when few are needed, and falls back to one syscall otherwise.
- **Why a second condvar.** Today both pools wait on `work`; a `notify_one` could hand a normal read's wake to a real-time worker, which only takes real-time lanes, finds nothing, and goes back to sleep — the read left waiting. Per-pool condvars make the count land on a pool that can serve it. With `RT_WORKERS` unset (our default, 0) `idle[1]` is always 0 and nothing changes.
- **Why no read is lost.** A worker loops: after `finish` it goes straight back to `start_in` **before** waiting (990-994), so a busy-but-finishing worker takes the next read without a wake. A read becomes startable in exactly four ways: a submit adds it (wake, above); staging frees (`starved` → the finisher wakes all, 1034); another worker finishes (it loops); a lane closes (nothing to start). Those are the five `work.notify_all` sites we have today, all converted.
- **`all_pools`** exists only for the `starved` path, where we do not know which pool needs the wake; `usize::MAX` with `min(idle)` is `notify_all`. Rare (staging-short), so the extra wake of an idle real-time worker is acceptable there and is counted like any other wasted wake.

### 2.6 The switches

| Switch | Values | Read | Default (= today) | What it changes |
|---|---|---|---|---|
| `VICTORY_DSTORAGE_ORDER` | `fair` \| `oldest` | launch (one `OnceLock`, like `PRIORITY`, `BOOST_MS`, `RT_WORKERS`) | `fair` | which lane's read starts first inside a class; implies §2.3 |
| `VICTORY_DSTORAGE_WAKE` | `all` \| `one` | launch | `all` | how many workers a submit wakes |
| `VICTORY_DSTORAGE_ORDER_COST` | `0` \| `1` | launch | `0` | costliest read of a batch first (needs `ORDER=oldest`) |
| `VICTORY_DSTORAGE_ORDER_COUNT` | `0` \| `1` | launch | `0` | **log only**, no behaviour change (§5.2) |

Unset = the left value = today's path, comparison for comparison: same picks, same five `notify_all` calls on `work`, same three on `finished`. Every switch is declared with `victory_core::launch_var!` beside its read (as at 719, 940, 956, 1684, 1698) so `switches::tests::every_victory_variable_read_is_declared` and `docs/switches.md` pick them up.

Why launch-only, when the house rule prefers live: all ten sibling DStorage knobs are launch-only (`VICTORY_FLAGS.md`: `PRIORITY`, `BOOST_MS`, `RT_WORKERS`, `HALF`, `EXPLICIT`, `EVENTS`, `STAGING_MB`, `RETRIES`, `OVERWRITE`, `FILE_HOLD`), and `Live` lives `pub(crate)` inside `victory-gpu::perf`, which `victory-hle` cannot reach (CODE). A live variant is a small follow-up (expose two flags from `victory-gpu`) if the first A/B has to be one launch; it is not needed for a count run.

**For the tests, the policies are fields of `Lanes`, not globals** — `scheduler()` copies them from the `OnceLock` reads, and the test helper `lanes()` sets them directly. That is how a test can prove both arms in one process (the fork did the same with `oldest: bool`), and it keeps the real scheduler's 32 workers out of the policy decision.

### 2.7 State between steps, and who else can write it

- **Ordering**: the only state is `Lane.reads`. Written by `Lanes::submit` (1136) alone, popped by `start_in` (1105), cleared by `close_lane` (1259). All under `scheduler.lock()`. A running `Job` carries `(lane, seq)` and `finish` (1123) only removes it from `running`; a lane cannot be removed by `close_lane` while it has running reads (1265-1272 waits for them). No other thread writes a queue.
- **Idle count**: written by workers only, under the mutex, as described. `wake` reads it under the same guard it was given. Poisoning is already handled with `into_inner()` everywhere (796).
- **Between the two stages**: stage 1 (count) adds fields and log lines only; stage 2 (order) adds a key; stage 3 (wake) adds `idle`/`work_rt`. Each is a separate switch, so any subset can be on. The one dependency is `ORDER_COST` → `ORDER=oldest`; with `COST=1` and `ORDER=fair` the sort is simply not applied (and logs a note at startup) rather than silently reordering a fair path.

### 2.8 Stages (one commit each, each switchable, each with its tests)

1. **S1 count** — fields, counters, `VICTORY_DSTORAGE_ORDER_COUNT`. No behaviour change; the whole point is §5.2. Runs in a game as a count, with `DSTORAGE_LOG`.
2. **S2 order** — `VICTORY_DSTORAGE_ORDER=oldest` + §2.3 admission. T1-T4.
3. **S3 wake** — `VICTORY_DSTORAGE_WAKE=one`, idle accounting, `work_rt`. T6-T8.
4. **S4 cost** — `VICTORY_DSTORAGE_ORDER_COST=1`. T5.

S2 and S3 are independent; S1 first because it is what decides whether either is worth a run.

---

## 3. Cost against today, in ms/frame

Nothing here is a promise; the right column is what the count measures.

| Item | Today | With the design | Label |
|---|---|---|---|
| Ordering pick | one `min` over lanes of a class, key `(clock, seq, id)` | same scan, key `(seq, 0, id)` + one `fits` test per candidate | CODE; **~0** CPU (ns) |
| Wake syscalls per submit | 1 (`notify_all`) | 1 when `n == idle`; up to `n` otherwise; ≤ 1 extra for the real-time pool | CODE/EXA |
| **Threads woken** per submit | every sleeping worker (up to 32) | `min(reads added, sleeping workers)` | CODE |
| Cost of one wasted wake (wake, re-acquire the lock, find nothing, sleep) | ~3-10 µs of CPU [GUESS] | not paid | GUESS — **the count's `woke_no_work_ns` replaces it** |
| Submits per frame | up to 17 (17 queues, once a frame, explicit submit) [MEASURED queue count; per-frame count GUESS] | same | MEASURED/GUESS |
| Worst-case CPU saved on wake-ups | 17 × 32 × ~5 µs ≈ **2.7 ms/frame** if every worker is asleep at every submit | ~0 | GUESS, upper bound; the count gives the real number |
| Title-visible prize (a frame's list no longer waits on a batch the ring has already passed) | [A] 30-76 ms per event, 70-93 % of looks | unknown on our tree | A only; our count gives `written → first look` per status (already logged) |
| Title-visible cost (a newer batch waits behind an older, slow one) | none today (fair) | up to the length of the older batch | GUESS, bounded by §2.3 and the `inversion` count |

**What is one-fork, one-card, one-title evidence**: the 30-76 ms, the 70-93 %, the 8.4 s of 44.7 s, the ring at their title's +0x65c0, the per-codec rates, and the decision to default it on. What is ours: the 17 real-time queues (MEASURED), the five `notify_all` sites (CODE), the `available_parallelism()` = 32 workers on this machine (CODE), the admission hole (CODE, found here) and the fair-then-tie-break selection (CODE).

---

## 4. Test plan

Unit tests live in `mod tests` of the same file and use the existing helpers: `lanes(staging)` (3069), `read()`, `status_in`-style status pushes, `new_queue` (2564), `wait` (2635, already fails after 10 s rather than hanging). Every test below names the case that **must fail** — the control that proves the test can see the fault.

### 4.1 Scheduler-level (no workers, deterministic)

| Test | Asserts | **Must fail when** |
|---|---|---|
| **T1 `oldest_lane_starts_first`** (the fork's own shape) | 3 lanes, real-time class; submitted in the order 2, 0, 1 with 4 reads each; with `oldest=true` the start order is `[2,2,2,2,0,0,0,0,1,1,1,1]` | run the **same scenario with `oldest=false` and `assert_ne!`** — fairness today gives a different order; the pair is the control |
| **T2 `oldest_keeps_the_class_weights`** | 3 lanes, classes low/normal/high, 400 reads each, `oldest=true`; 330 starts split `[30, 300, …]` as `priorities_share_by_bytes_about_tenfold` (3096) | set the class pick to a fixed class (or `oldest` to replace the class choice) and the split breaks; the control is that the **same numbers** come out of the old test with the switch off |
| **T3 `a_fitting_read_goes_ahead_of_an_oversize_older_one`** | staging 100; lane 0 (submitted first) has a zlib read of 200 bytes; lane 1 has a zlib read of 10; with 60 bytes already staged, `start()` returns lane 1's job | revert §2.3 (pick lane 0, refuse) → `start()` returns `None` while a fitting read waits; and `staging_bounds_compressed_bytes_in_flight` (3148) must still pass (the "alone, an oversize request runs" rule) |
| **T4 `a_status_does_not_wait_for_another_queue`** | with `oldest`, lane 1's status is written while lane 2 still has unstarted reads | make `flush` consult any queue but its own → the status stays pending; control: it is written under both switches |
| **T5 `a_batch_keeps_its_queue_numbers_when_reordered`** (S4) | one lane, batch of four reads (zlib 64 KiB, BC7 4 MiB, raw 16 KiB, BC1 256 KiB), then the status; start order is the cost order `[1,3,0,2]`; the status reports the **first failure by queue number**, not by start order; the next batch's 8 MiB read does not jump the first batch's status | assert on queue numbers only (as written above); if `submit` renumbers, or `flush` uses position instead of number, the test fails. Live control: switch `COST=0` → the start order is the queue order |

### 4.2 With the real worker pool (the wake half)

| Test | Asserts | **Must fail when** |
|---|---|---|
| **T6 `one_wake_serves_every_read`** | `scheduler().lock().wake_one = true`; 8 threads × 40 batches of 1-9 memory-source reads, each batch with a status, `Submit` per batch, `wait()` each: all complete, bytes correct | stub `notify_n` to notify **nobody** (a `#[cfg(test)]` hook, or set `wake_one` with `idle` forced to 0): the first `wait()` fails at its 10 s deadline. That is the lost-wake control, and it is the reason the idle count lives under the mutex |
| **T7 `a_read_never_waits_while_a_worker_sleeps`** | over T6, `queued_with_idle` stays 0 | make `wake` notify one fewer than the reads added **and** set `wake_one` — the counter goes up and the stream stalls |
| **T8 `the_real_time_pool_is_woken_for_a_real_time_read`** | with `RT_WORKERS=2` (test-only: reserved pool started by the test), a real-time read wakes a real-time worker; a normal read does not wake the real-time pool when `idle[0] > 0` | notify only `work` for a real-time read while all normal workers are busy → the read waits; control: with `wake_all` it completes |

### 4.3 Count mode: what it logs, and how it answers the claim without changing anything

`VICTORY_DSTORAGE_ORDER_COUNT=1` turns on counters only; every code path stays today's. Printed on the existing 5 s `dstorage: last …` line (1056-1067, **append fields, change none** — no tool parses that line: CODE, grep of `tools*/` for `dstorage: last` = 0 hits).

| Field | Meaning | Answers |
|---|---|---|
| `starts`, `start_age_ms_mean/max` | age of the read that was started, from its enqueue time (`Note::enqueued`, 1393) | how stale the work we start is |
| `inversions`, `inversion_ms_max` | a start where **another** lane of the same class had a front with an older queue number; the gap is the two reads' submit times | **the direct measure of the claim**: how often fairness starts a newer batch ahead of an older one, and by how long. Zero means the ring argument does not apply to our title |
| `woke_no_work`, `woke_no_work_ms` | wake returns that found nothing, and their wall time | the 8.4 s of 44.7 s, on our tree, in our units |
| `queued_with_idle` | a start where reads waited and a worker slept (should be 0 today too) | the DS-4 safety net, before the switch exists |
| `reads_added_mean/max` per submit | how many reads a submit adds | whether few-read submits are common (the only case wake-one helps) |

Plus the **existing** log, unchanged: `VICTORY_DSTORAGE_LOG=<file>` writes `S` (status written, with its queue number and time) and `P` (the title's first look after it was written) — the written→looked gap **is** the fork's "found done 30-76 ms later", per status, with no new code (CODE, 1223-1227, 600-609).

The count run (not a judged config, nothing held, no behaviour change): one exe from S1, `VICTORY_DSTORAGE_ORDER_COUNT=1 VICTORY_DSTORAGE_LOG=…`, otherwise the current baseline launcher, 10 min, recorder on, GAME-LOCK, one scene that streams (a fast drive through the city), read at the end: `inversions` per second, `inversion_ms_max`, `woke_no_work_ms` per worker-second, `reads_added` histogram, and the `S`/`P` gap distribution. Decision rule written before the run: if `inversions` is ~0 and `woke_no_work` is a few percent of worker time, **do not build S2/S3** — the prize is not there, and we say so.

---

## 5. What I could not prove (plain)

- The ring retirement order in **our** title binary. The 17 queues are ours (MEASURED); that the title asks "is the oldest batch done" and stops at the first not-done is **[A] only**, read off their title.
- Any ms/frame number on our tree, in either direction.
- That our workers are asleep often enough for wake-one to matter. On a 16-frame-per-second run they are; in the menus they are not.
- That no title in our build relies on start order (P1-4). The kit forbids it, which is not the same as our title not doing it.
- Which pool a wake should land on when `RT_WORKERS` is set: the design prefers the real-time pool for a real-time read, but a normal worker is also allowed to take one (1219: `!realtime || l.realtime()`), so the preference is a heuristic, not a rule.
- The per-codec cost model of §2.4 on our files: [A] rates, same CPU, different title content.

---

## 6. Findings I would raise against this design myself (the refuter's first three)

- **P1-1 starvation of a newer queue.** Oldest-first lets a lane with a long backlog hold its class until it drains. Reads always complete, so this is latency, not deadlock; the `inversion` and `start_age_ms` counters bound it, and the run's scene tells us if it hurts. If it does, the smallest fix is a per-class age cap (serve the newest when the oldest has run longer than N ms) — not designed here, and not to be built on speculation.
- **P1-2 the staging stall** (§2.3). Answered in the text, with T3 as its failing control.
- **P1-3 a lost wake.** Answered by the idle count living under the same mutex (§2.5), with T6's stubbed-notify control.
- **P2-4 the wake loop's syscall count.** `notify_one` in a loop is itself a cost (EXA, Intel pattern); the `n >= idle → notify_all` rule keeps it at one syscall in the common case.
- **P2-5 `half_submits` off by default.** The kit auto-submits at half a queue; we do not (`VICTORY_DSTORAGE_HALF`, 1679). Not this design's business, but a submit that never happens is a wake that never happens, and the count should say how many queues sit full.