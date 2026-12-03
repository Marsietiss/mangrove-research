# DSTORE-ORDER-REFUTE-COST: cost, evidence, and whether the tests can fail

Independent refute of `DSTORE-ORDER-1.md`, lens = **cost, evidence, test falsifiability**.
Read-only: no build, no cargo, no game, nothing switched on, nothing run. 2026-12-01 22:5x, MAX-agent.

## Verdict

**DO NOT BUILD** (not even the count, as the design stands).

Not because the mechanism is absent — it is present (11.7 % of starts are inversions on our own logs) —
but because **every number the count exists to produce is already on disk in 60 run folders**, and the
two numbers that are not (per-wake cost, oldest-mode starvation) are bounded to ≈0.1 ms/frame and
≈1 frame per large submit by the same logs. A build + a 10-minute measured run buys a decision that
these logs already give, on the machine's scarcest resource, while TREES + FREEZES are the release bar.

**Conditions under which this flips to BUILD THE COUNT ONLY** (all three):
1. the count line is printed at `info!` under `ORDER_COUNT=1`, not `debug!` (P0-1);
2. S1 records its own enqueue/submit stamps (do not read `Note::enqueued`, P1-6);
3. the go/no-go rule is rewritten with a numeric bar per stage, pre-registered (P1-2).

With those three, S1 is a cheap, honest instrument. Without them it is a blind run (P0-1) whose
verdict rule cannot fire (P1-2) — i.e. a run that cannot fail and cannot reject.

What I could not break is listed in §6; it is not nothing.

---

## 1. Sources used

- **graphify-code** (`docs/graph/src-ondemand/graph.json`, 19,623 nodes): `Scheduler`, `Lanes`,
  `start_in`, `submit`, `auto_submit`, `rt_workers`, `half_submits`, the test helpers. Snapshot;
  every line quoted below re-read in `build-exp2-declare` (branch `max/exp2-declare` 2649b7f28).
- **Kit**: GDKX 10.0.26100.9661. No `docs/contracts/DS.md`/`TX.md` exists (CODE: `docs/contracts/`
  holds CP, GX, LD, MEM, WT); the DS rows are the findings file's, read through
  `git show friend/max-gdkx-findings:docs/gdkx-findings/directstorage.md`. DS-3: **17 queues, all
  file-sourced, real-time, capacity 4159, explicit submit** — confirmed independently from our logs
  (§3.1: exactly 17 lanes seen). I raise no kit argument of my own; the contract refuter owns that.
- **Exa** (MCP down; HTTP key `%USERPROFILE%/.exa-key`), 1 call: futex/condvar wake cost. It returned
  the Intel "condition variable thundering herd" page (already cited by the design) and a benchmark
  harness — **no per-wake microsecond figure**. The design's **5 µs per wasted wake stays a GUESS**,
  and §3.4 shows the conclusion is insensitive to it up to ~50 µs.
- **Our own run logs** — the primary evidence, and the reason for the verdict:
  `freezerun-20261129-213123/Mangrove-0.3.0-dev.1/bvh-runs/*/dstorage.log` (60 folders, `VICTORY_DSTORAGE_LOG`),
  `*/victory.log` (`dstorage: last` at DEBUG on the 11-29 exes), `*/env.txt`.
- `docs/anchors/VICTORY_FLAGS.md`: 13 `VICTORY_DSTORAGE_*` flags, **no `ORDER`/`WAKE`** (the design
  is right that nothing is re-proposed).

Where the design and our logs disagree, the logs win — they are the same code the design describes.

---

## 2. Method of the log measurements (so they can be checked)

`VICTORY_DSTORAGE_LOG` writes one `R` line per finished request with **absolute epoch-ms** for
enqueued, submitted, started, done (`dstorage.rs:912-925`; field 8/9/10 is the epoch time of that
event, not a duration — verified against `stream_log::request`). From those:
per-read `start−submitted`, per-submit grouping by `(lane, submitted)`, per-10 ms backlog
(unstarted reads), and inversions.

**Inversion definition used here** (the design's, with enqueue time standing in for the queue number
because the R line carries the number but not the class): a start where another lane of the same
class had an unstarted read enqueued earlier than the read being started. Every lane in our title is
class 2 (`Lane::new` clamps priority ≥ 2 → class 2; `desc.priority >= 2` is `realtime()`), so all 17
lanes are one class and the comparison is exact. Resolution is 1 ms; a gap below 2 ms is not called.

**Caveats, stated up front:** this is not the design's counter bit-for-bit (enqueue time vs. queue
number; ms resolution; assumes a lane's unstarted reads are ordered by enqueue, which §2.2's own
invariant guarantees). It is far too large to be noise, which is all P1-2 needs.

Two runs are used throughout, both with the **plain storage switches** (`Play-mangrove.cmd` sets only
`EXPLICIT` + `EVENTS`; no `PRIORITY`, no `RT_WORKERS`, no `BOOST_MS`):

| run | span | reads | submits | mean reads/submit |
|---|---|---|---|---|
| `20261129-225603-max-batch1` | 827 s | 768,813 | 35,815 (43.3/s) | 21.5 (p90 52, max 2312) |
| `20261130-004156-max-batch2-cold` | 658 s | 534,023 | 26,437 (40.2/s) | 20.2 (p90 48) |

---

## 3. Findings

### P0-1. The count run would print nothing. *(run-wasting; must fix before any build of S1)*

S1's whole output is appended to `tracing::debug!("dstorage: last …")` (`dstorage.rs:1049-1065`).
`victory-core/src/logging.rs:14-17`:

```rust
const CAP: LevelFilter = if cfg!(feature = "diagnostics") { TRACE } else { INFO };
```

Debug and trace **do not exist in a plain release build, whatever the filter asks for** (the module
doc says so in words). Concretely: `20261130-193118-max-batch11ts0` ran with
`VICTORY_LOG=…,victory_hle::modules::dstorage=debug` and produced **0** `dstorage: last` lines and
**0 DEBUG lines from that module at all** (227 INFO lines). The last ~60 runs from the shipped exes
are the same. Only the 11-29 exes (diagnostics) ever printed it.

Sequence: S1 merged → exe built by the normal path → 10-minute count run → the log has no count line →
the run answered nothing and the 10 minutes are gone. That is exactly the failure mode the project's
gate list calls out ("know which log lines answer the question").

**Smallest fix:** emit the count line at `info!` when `ORDER_COUNT=1` (one line per 5 s; the existing
INFO lines already write ~100 lines/s under `map decouple`), and make "no count line in the log" =
failed run in the run's notes. Do **not** solve it by building with `diagnostics`: that changes other
stated code paths (e.g. POP_WATCH is `cfg(diagnostics)` per `TREE-LEADS-1.md`) and would make the
"cost against today" numbers come from a different binary than the baseline.

*The contract refuter's line (appended at 22:49, after my analysis was done) reports the same defect
independently as its P1-1. Two lenses, same finding.*

### P1-1. The 2.7 ms/frame wake figure is ~20× what our own logs imply, and it is CPU-seconds, not frame time.

The design's upper bound is `17 submits × 32 workers × ~5 µs = 2.7 ms/frame`. Measured on our
submits (`R` lines grouped by `(lane, submitted)`):

| | batch1 run | batch2-cold run |
|---|---|---|
| submits that added reads | **43.3/s** (≈1.5/frame at 30 fps, not 17) | **40.2/s** |
| mean reads per submit | 21.5 | 20.2 |
| reads/submit p90 / max | 52 / 2312 | 48 |
| submits adding ≥ 32 reads (design's `n ≥ idle → notify_all`, *no* saving) | 17.9 % | 15.1 % |
| modelled wasted wakes/s at 31 idle workers | 814 | 802 |
| **modelled saving at 5 µs/wake** | **4.07 ms CPU/s** | **4.01 ms CPU/s** |
| **as ms/frame at 30 fps** | **0.14 ms** | **0.13 ms** |

Two separate errors compound: (a) submits are ~12× rarer than "17 per frame"; (b) `wake_one` wakes
`min(reads, idle) ≈ 21`, not 1, so only ~10 of 31 wakes are saved, and on the 15-18 % of submits that
add ≥ 32 reads the design's own fallback does *notify_all*, saving zero. Even at 50 µs per wake the
saving is 1.4 ms/frame of **CPU on idle worker threads**; the frame threads are not among them, so the
translation to frame time is one more unproven step the design does not take.

**Smallest fix:** delete the 2.7 ms row; put the measured submit/reads histogram in §3 and state the
saving as CPU-seconds. The only counter that would turn this into frame time is the **title thread's
wait to acquire `scheduler.lock()` inside `submit()`** — which the design does not measure at all. Add
it to S1 (two `Instant`s around `Scheduler::lock`, `dstorage.rs:796-800`). That is one field, and it
is the number the reader will otherwise invent.

### P1-2. The go/no-go rule cannot reject, and the counter it is written on is not the prize.

The rule: *"if `inversions` is ~0 and `woke_no_work` is a few percent of worker time, do not build S2/S3."*

- It has **no numeric bar** ("~0", "a few percent"), so two readers get two verdicts.
- It is **conjunctive**: one large statistic forces the build. My measured `inversions` is
  **11.7 % of 768,813 starts** (gap to the older front p50 3 ms, p90 38, p99 115, max 270) — so the
  first clause is already false on our own logs and **the kill branch can never fire**. That alone
  makes the rule decorative.
- `inversions` measures *"fair sharing reorders"*, which is true by construction of fair sharing
  (`start_in` picks min `lane.clock`, `dstorage.rs:1093-1097`). It is a proxy for the mechanism, not
  for the prize. The prize is "the title's ring is blocked behind a batch that finished out of
  order", and nothing in S1 counts that.

**Smallest fix:** the deciding counter is the ring proxy, not inversions: *at the moment a status is
written, does another queue have an unstarted read numbered below that batch's last read?* — plus its
age. Log it per status (join-able to the existing `S` line by adding the lane, see P2-5). Bar,
pre-registered: **build S2 only if ≥ 5 % of statuses are written while an older batch is still
unstarted, or the p90 of that age exceeds 5 ms** — otherwise stop. Give the counter a must-fail case
(a synthetic schedule where the newest batch's status is written first while two older batches are
unstarted must be counted; the same schedule with oldest-first must not). Two stages, two bars:
wake-one can be decided on `woke_no_work` alone and should not be hostage to the ring question.

### P1-3. Scene sensitivity: the same statistic moves by two orders of magnitude within one run.

From the 5 s `dstorage: last` lines of the batch1 run (DEBUG exe):

| window | `busy_workers` | `waiting` | `mb_per_s` |
|---|---|---|---|
| gameplay blocks | 0.05 – 1.5 | 0 | 8 – 34 |
| streaming burst | **6.10** | 0 | 338 |
| streaming burst | 4.97 | **339** | 243 |
| streaming burst | 5.42 | 115 | 286 |

Of 32 workers, peak occupancy is **6**. Backlog: **0 in 95.9 % of 10 ms samples**, p99 177, max 3491.
So "the workers are contended between 17 queues" is a **burst** phenomenon, not a steady state — the
design's premise. A 10-minute "fast drive through the city" that spends most of its time in gameplay
will report `inversions` and `queued_with_idle` near zero for reasons that have nothing to do with
the title's ring, and the rule would (correctly by its own text, wrongly in fact) kill the build.

**Smallest fix:** the run spec must name the phase (loading burst vs. gameplay) and the analysis must
be reported **per phase**, from the same log, not from one aggregate. With the existing `S`/`P`/`M`
lines this is free.

### P1-4. `queued_with_idle` is not a safety net: it has no threshold, and the failure it protects against cannot happen.

- As written ("a start where reads waited and a worker slept") it fires on ordinary wake latency
  (~5 µs–1 ms), so its value is dominated by noise and its "should be 0" is unachievable.
- More fundamentally, **under-waking cannot lose a read** in this code: a worker that finds nothing
  sleeps; one that finds work loops straight back to `start_in` before waiting (`dstorage.rs:991-994`),
  so *any* awake worker drains the queue until empty. Waking `n−1` of `n` needed workers is therefore
  harmless; only waking **zero** stalls. The elaborate idle arithmetic buys latency, not safety — and
  DS-4's "AT RISK" row should say that.
- The idle count is also not "exact" as §2.5 claims: the decrement happens after the lock is
  re-acquired, so already-woken-but-not-yet-running workers are still counted (the fork's
  `IDLE_WORKERS`, `f49e421df`, does the same). Over-count → over-wake → harmless, but the text
  should say "sleeping or already woken", not "exact".

**Smallest fix:** count reads that waited **more than 1 ms while a worker slept**, and log the max
age, not a boolean instant. Reuse `MOST_WAITED` (`dstorage.rs:990-1006`), which already measures
"most a request waited for a worker", instead of adding a third wait counter (P2-3).

### P1-5. T7 and T8's must-fail mutations cannot fail.

- **T7** ("notify one fewer than reads added → the counter goes up and the stream stalls"): it does
  not stall. With 32 workers and 8 test threads, the woken workers loop and consume the remaining
  reads, so the "one fewer" mutation is invisible except as a `queued_with_idle` blip — which is
  exactly P1-4's noise, so the assertion is unfalsifiable in the good direction and flaky in the bad.
- **T8** ("notify only `work` for a real-time read while all normal workers are busy → the read
  waits"): normal workers take real-time lanes too (`start_in`: `!realtime || l.realtime()`), so as
  soon as any normal worker finishes it takes the read. The test only hangs if the normal workers can
  be held busy for the whole 10 s window, which the design does not arrange.

So the wake half has **one** real failing control (T6's stubbed notify = total loss) and it tests
total loss, not the arithmetic it claims to guard. That is the answer to "would the test pass if the
claim were false": yes.

**Smallest fix:** make the failing control *targeted* — hold 31 workers on a barrier inside `execute`
so exactly one worker is the intended wakee, then make `wake` skip it; T6's 10 s deadline is then the
failing control for the idle arithmetic itself. Same shape for T8: reserve all normal workers behind
the barrier, leave only `idle[1] = 1`.

### P1-6. S1's counters would read empty timestamps in a normal count run.

`Note::enqueued` is `Some` **only** when `trace() > 0 || stream_log::on() || stream_trace::on()`
(`dstorage.rs:1396-1403`); `Note::submitted` adds `boost_ms() > 0` (`1408-1413`). A count run that
sets only `VICTORY_DSTORAGE_ORDER_COUNT=1` gets `None` for both, so `start_age_ms` and the inversion
gap are 0 by construction — a counter that reports a perfect world. The design's §4.3 run recipe sets
`VICTORY_DSTORAGE_LOG`, which *does* populate them, but then the measurement carries the log's own
cost (P1-7). **Smallest fix:** stamp both under `ORDER_COUNT` as well, and print `noted=n/m` so a
zero is provably a zero and not a missing stamp.

*(Same defect as the contract refuter's P1-2; found independently.)*

### P1-7. The count run measures wake cost through a per-request global mutex.

The §4.3 run sets `VICTORY_DSTORAGE_LOG`, which takes a `Mutex<BufWriter>` and formats a line **for
every request** (`930/s` measured) on the worker path — the same path whose wake latency
`woke_no_work_ms` is meant to price. Measured log volume: 45 MB in 827 s. This inflates exactly the
quantity under test.

**Smallest fix:** two arms, or drop the S/P log from the counter arm — the S/P distributions already
exist in 60 run folders (§3.5), so nothing is lost.

### P1-8. §3's starvation bound "bounded by the inversion count" is wrong, and the real bound is one frame per large submit.

Oldest-first lets the oldest lane hold the class until it drains (the design's own P1-1). The text
says this cost is "bounded by §2.3 and the inversion count" — but the inversion count measures
**fair**-mode behaviour and says nothing about longest-first. Measured bound from our logs:

| | p50 | p90 | p99 | max |
|---|---|---|---|---|
| per-submit drain (first start → last done) | 1 ms | 8 ms | 45 ms | 336 ms |
| submits with ≥ 200 reads (n = 372) | 28 ms | 85 ms | — | 336 ms |
| reads per submit | 8 | 52 | 201 | 2312 |

At 30 fps (33 ms/frame) a single one of those submits holds every other queue for **1–3 frames**, and
they are concentrated exactly in the streaming bursts where the title cares (backlog non-zero). That
is a real title-visible cost the design currently writes off as "GUESS, bounded".

**Smallest fix:** state the bound from this histogram, and add to S2 a counter for the **newest**
unstarted read's wait (age of the front of the youngest lane). S1 cannot see this by construction: it
never enables oldest.

---

## 4. What the design gets right (checked, not assumed)

- **The staging-admission hole is real in our tree.** `start_in` picks the lane *first*
  (`dstorage.rs:1093-1097`) and only then asks whether its read fits (`1100-1106`), returning `None`
  with `starved`. Under oldest-first that would idle the whole pool behind the oldest big read.
  §2.3's "admit before order" is the correct fix and T3 is the right shape of control. (Minor: §2.2
  item 2 says the staging is computed "after the pop"; it is computed **before** the pop. Text fix
  only.)
- **The second condvar is necessary.** With `RT_WORKERS > 0` and a single `work` condvar, a
  `notify_one` can land on an RT worker that cannot serve a normal read. `lane.realtime()` is priority
  ≥ 2 and the RT pool is a real, separate set of threads (`rt_workers()`, `dstorage.rs:961-968`).
- **The `n ≥ idle → notify_all` fallback** is the right shape (EXA: a `notify_one` loop is the Intel
  anti-pattern the design already cites).
- **The five `work` sites are the right five** (`1034, 1843, 1872, 1883, 1903`) and the three
  `finished` sites (`1036, 1264, 1272`) are genuinely a different condvar.

---

## 5. The measured tables (so MAX does not need to re-run anything)

**5.1 Submits and reads** (batch1 / batch2-cold): 43.3 / 40.2 submits per second; mean reads per
submit 21.5 / 20.2; p90 52 / 48; max 2312; 17.9 % / 15.1 % of submits add ≥ 32 reads.

**5.2 Inversions** (batch1, 768,813 starts): 89,615 = **11.66 %**; gap to the older front p50 **3 ms**,
p90 **38**, p99 **115**, max **270**.

**5.3 Backlog** (batch1, 10 ms samples): **zero in 95.9 %**; p99 177; max 3491.

**5.4 Per-submit drain** (batch1): p50 1 ms / p90 8 / p99 45 / max 336; ≥200-read submits
(n = 372) p50 28 / p90 85 / max 336.

**5.5 The title's own status line** (`S` = written, `P` = first look after) — both runs:

| run | enqueue→written (p50/p90/p99) | written→seen (p50/p90/p99) | seen ≤ 1 ms |
|---|---|---|---|
| batch1 (plain storage switches) | 1 / 7 / 42 ms | **1 / 19 / 50 ms** | 55.6 % |
| ts0 (`PRIORITY=below`, `RT_WORKERS=3`, `BOOST=16`) | 1 / 15 / 59 ms | **1 / 16 / 79 ms** | 60 % |

The fork's headline — *"written 8-11 ms after enqueue but found done 30-76 ms later, the first list
held at 70-93 % of looks"* — **does not transfer**: our p50 written→seen is **1 ms** and 56 % are seen
within 1 ms. There **is** a tail (p90 19 ms, p99 50 ms, max 4153 ms) that is a plausible ring symptom,
but it is roughly half the fork's, on one title build of theirs and a different worker pool.

**5.6 The 8.4 s of 44.7 s** does not transfer either: our `busy_workers` is 0.05–6.1 of 32, and the
modelled wasted-wake CPU is 4.0 ms/s, not 19 % of worker time.

---

## 6. What I tried and could NOT break

- **DS-2 FIFO per queue.** `Lane::flush` (`dstorage.rs:1201-1232`) compares `reads.front()` and
  `running.first()` against the status's number. Grouped-by-batch keeps the front of the earliest
  unfinished batch, so it stays below that batch's status; the stage-4 sort only permutes reads
  inside `reads[from..]` up to the next status, whose numbers are all below the status's own. I could
  not construct a status written early or a failure reported out of number order.
- **The lost-wake invariant, as a *loss*.** Any awake worker loops and drains. I could not build a
  stall with `n ≥ 1`; under-waking is latency only (§P1-4). With the second condvar, a normal read's
  wake cannot land on an RT-only worker; with `RT_WORKERS = 0` all workers share `work` again.
- **The guard is held at every `wake` call site**, so `wake(scheduler, &lanes, …)` compiles and reads
  `idle` under the same mutex (`queue_with` `1824-1890`; `extern "system" fn submit` `1890-1906`).
  No deadlock: `notify_one`/`notify_all` under the mutex is legal, and `Condvar::wait` releases it.
- **The switch-off path.** All five `work` sites are the five the design names; unset = same
  comparisons, same `notify_all`s. (The contract refuter notes the *structural* difference — workers
  move to `work_rt` — which is behaviour-equal, not byte-identical; I agree and it is theirs to own.)
- **T1's control.** Fair (no skew) gives 2,0,1,2,… against oldest's 2,2,2,2,…, so the `assert_ne!`
  control is real; the test would fail if the key still used `lane.clock`.
- **The ordering key itself** `(front_seq, 0, id)` is unique and monotone; `next_seq` is global
  (`dstorage.rs:654,1155`), so "lowest front = oldest" holds across all 17 lanes.

## 7. What I did not check

- The ring at +0x65c0 in **our** title binary — unproven here, as the design says. My `S`/`P`
  evidence is the closest proxy and it is the title's own polling, not the ring.
- The **actual per-wake cost on Windows** (EXA gave no figure; no measurement exists). Everything in
  P1-1 is a model whose conclusion holds from 5 µs to ~50 µs per wake.
- The kit text itself beyond DS-2/3/4 as summarised in the findings file (contract refuter's lane).
- Whether the `diagnostics` build's other changes matter — I only establish that the count line needs
  it, and recommend not taking it.
- I read the WORKBOARD tail as the session rule requires. The contract refuter's line appeared there
  at 22:49, **after** my measurements were complete; P0-1 and the `Note::enqueued` finding (its P1-1,
  P1-2) converge **independently**. Nothing else of mine is derived from it.