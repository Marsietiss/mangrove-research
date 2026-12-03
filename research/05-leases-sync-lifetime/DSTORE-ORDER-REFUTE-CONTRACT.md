# DSTORE-ORDER-REFUTE-CONTRACT: independent refute of DSTORE-ORDER-1 (contract and data-loss lens)

Refuter: independent agent, 2026-12-01, contract + data loss lens. Author's hope not consulted; design judged on its merits.
Read-only: no code edited, no build, no cargo, no game. Nothing held or stored.
Design refuted: `DSTORE-ORDER-1.md` (22:41), port of ReVIctory `f49e421df` behind `VICTORY_DSTORAGE_ORDER` / `_WAKE` / `_ORDER_COST` / `_ORDER_COUNT`, default off.

Labels: **KIT** (console documentation, our words), **CODE** (read in our tree), **MEASURED** (our logs/tests), **[A]** (source author's number, one fork/one title/one machine), **SILENT** (kit says nothing), **GUESS**.

## VERDICT: **BUILD THE COUNT ONLY**

No P0. The mechanism is sound: the ordering state is single-writer under one mutex, the idle count cannot lose a wake, and DS-2 / DS-3 are genuinely untouched. But **the count stage (S1) as specified cannot be read in a normal run** (P1-1, P1-2: the summary line is `debug` and the launcher logs `info`; the age fields are `None` unless a logger is on), and that stage is the one the whole decision rests on ("if `inversions` is ~0, do not build S2/S3"). As written it would answer **zero** for a blind reason. S2 (order) also needs one contract row it does not have (queue Close, P1-5) and one residual-liveness answer (P2-1) before it is switched on in a game. S3 and S4 are blocked by their own P1/P2 items (P1-3, P1-4, P2-2).

S1 may be built **after** P1-1 and P1-2 are answered in the text with their named controls. S2/S3/S4 need the P1/P2 answers and a re-refute on the changed design.

## What I read

- `PROJECT.md`, `CLAUDE.md`, `AGENTS.md`, `CONDUCTOR.md`, `MAX-MORNING.md`, `WORKBOARD.md` tail (mandatory read).
- `DSTORE-ORDER-1.md` in full; `git -C ref/revictory-clone show f49e421df` in full (read-only; never executed); the fork's `work()` and `IDLE_WORKERS` at that commit.
- Our tree: `build-exp2-declare` = `max/exp2-declare` 2649b7f28, `crates/victory-hle/src/modules/dstorage.rs`, 3,822 lines — read 560-780, 779-958, 960-1180, 1180-1320, 1319-1428, 1670-1930, 2550-2640, 3040-3205, 3274-3300. Every line number below re-checked in that worktree (the graphs are snapshots).
- graphify-code: **first attempt failed** (`build-exp2-declare` has no `graphify-out/graph.json`); retried against `W/docs/graph/src-ondemand` and used it only to find symbols (`Scheduler` 636, `Lanes` 650, `start_in` 1091, `submit` 1136, `a_closed_queue_completes_nothing`), then read the source.
- graphify-notes: two queries; nothing new beyond `MAX-PORTS-1` item 3 and `MAX-STREAMFIX-1` item 4 (both already in the design).
- graphify-kit + the kit pages themselves (paraphrased, nothing quoted): DirectStorage overview (notification, memory-to-memory, priority, guarantee), white paper (order, queue sizing, real-time queues, notification management), `IDStorageQueueX::Close`.
- **Exa: not used.** Nothing in this lens is a web claim: the contract question is answered by the kit, and every code claim by our source. The other lens owns cost/evidence.

## Contract map: what I checked row by row

| Rule | Design says | My check | Verdict |
|---|---|---|---|
| **DS-2** FIFO completion per queue | KEPT untouched | KIT: a notification entry signals only when every earlier entry on that queue is done, and notifications are signalled in queue order; the queue is a FIFO. CODE: `Lane::flush` (1201-1232) compares **numbers** (`reads.front().0`, `running.first()`), not positions; first-failure is `failures.split_off(&seq)` (1219-1222). Reordering *starts* cannot move a number. | **KEPT** — agree. |
| **DS-3** 100:10:1 by bytes, real-time as high | KEPT | CODE: class pick `self.clock[class]` (1093), `COST` (646), `clock[class] += size*COST[class]` (1110) all untouched; the change is inside one class. | **KEPT** — agree. |
| **DS-3a** order between queues of one class | **SILENT** | KIT is **not silent**: it states plainly that completion notifications are in order while **when requests start to be processed is not guaranteed**, and draws the corollary that the title must have [REDACTED: kit text] an explicit *negative* guarantee, not silence. | **Row must be corrected** (P2-5). Legal, still not a licence. |
| **DS-4** 2 GB/s floor/ceiling, keep work in flight | AT RISK, counted | KIT: submit everything; holding requests back can starve the drive. Wake-one does **not** hold reads back (every submit wakes its own reads; busy workers re-check before sleeping, 991-994). The one place reads *are* held back is our staging rule, which S2 changes (see P2-1). | KEPT, with P2-1 caveat. |
| **DS-4a** staging short | our rule | CODE 1099-1104 / 1238-1245. S2's admission-first is a real improvement to DS-4 here (the pool keeps feeding) but introduces a starvation shape (P2-1). | see P2-1. |
| **No data dependencies between pending requests** | relied on | our `trace` level 1 already has a check for "bytes another running request writes too" (1377-1386 comment), so overlapping destinations are a known live shape, not hypothetical. | P2-6 below. |
| **Queue Close** (not in DS-1..9) | **absent from the map** | KIT `IDStorageQueueX::Close`: blocks until every enqueued request has completed **or failed**, and the queue completes nothing afterwards. CODE: `close_lane` (1257-1264) **drops** unstarted reads and clears statuses, then waits only for `running` (1265-1270); the test `a_closed_queue_completes_nothing` (3284) freezes that behaviour. | **Missing row + widened by S2** (P1-5). |
| DS-1, DS-5, DS-6, DS-7, DS-8, DS-9 | untouched / ref | agree, no change in the diff's reach. | — |

## Findings

### P1-1. The count prints nothing at the launcher's log level — S1 can answer "zero" falsely

**MEASURED + CODE.** The 5 s summary the design intends to carry the counters is `tracing::debug!` (`count`, 1056). Every baseline launcher pins `victory_hle::modules::dstorage=info` (`rel045-dev2-check/freezebatch/play-coolfox/*.cmd` line 45; the same string is in `env.txt`). In the 40-minute measured run 204548 there are **0** `dstorage: last` lines (grep of `victory.log`), while `dstorage: workers` and the INFO boost line are present.

**Sequence.** Build S1 → run the count with the current baseline launcher, `ORDER_COUNT=1 DSTORAGE_LOG=…` → no summary line ever appears → the reader following §4.3 finds no `inversions`, no `start_age_ms`, no `reads_added` → the written decision rule ("if `inversions` is ~0 … do not build S2/S3") fires against a counter that never ran.

**Smallest fix.** With `ORDER_COUNT=1`, emit the counter fields on the `info!` line (a separate `tracing::info!("dstorage: order count …")` every 5 s, not a change to the existing line), or make the run's launcher set `victory_hle::modules::dstorage=debug` and say so in §4.3. Either way the read step must treat **"no count line at all"** as a failed run, not a zero — that is the must-fail control: run the count once with the filter left at `info` and require the read to refuse the result.

### P1-2. `inversions` and `start_age_ms` are blind unless a logger or the boost switch is on

**CODE.** `Note::enqueued` is `Some` only when `trace()>0 || stream_log::on() || stream_trace::on()` (1402-1414); `Note::submitted` only when one of those or `boost_ms()>0` is true (1416-1420). The design computes `start_age_ms` from `enqueued` and `inversion_ms_max` from the two reads' `submitted` times.

**Sequence.** A count run with `ORDER_COUNT=1` but without `DSTORAGE_LOG` (an easy, plausible launcher edit; the design's own §4.3 mentions only the log for the S/P lines) → every age is 0, every gap is 0, `inversions` still counts but `inversion_ms_max` is 0 → "fairness costs us nothing" is concluded from a field that was never recorded. A run that drops `VICTORY_DSTORAGE_BOOST_MS=16` (our baseline has it — `env.txt` of 204548) removes `submitted` too.

**Smallest fix.** When `ORDER_COUNT` is on, make both `Note` initialisers record the time (`|| order_count()` in the two conditions, 1404 and 1418) — two `Instant::now()` per read only in count mode — and print `noted=<n>/<m>` on the count line so a blind count is visibly blind. **Named control:** a unit test that with the count on and no logger, `Note::enqueued(...).is_some()` and `Note::submitted(...).is_some()`.

### P1-3. S3's off path is not byte-identical, and the design says it is

The house rule is "switch off = byte-identical old path". S3 moves the workers of the real-time pool from `work` to a new `work_rt` and, with `WAKE=all`, adds a `notify_all` on `work_rt` (design §2.5). That is behaviour-equivalent only because **every** wake site is converted — verified: exactly five `work.notify_all` sites (1034, 1843, 1872, 1883, 1903; grep of the whole file) and no other path notifies `work`. It is not "same five notify_all calls on `work`, comparison for comparison" (§2.6): there are six calls on two condvars.

This is not hypothetical in our runs: `dstorage: workers workers=32 below=true boost_ms=16 reserved=3` (204548) and `VICTORY_DSTORAGE_PRIORITY=below`, `RT_WORKERS=3` in every current launcher — so the real-time pool is live and its three workers do move to the second condvar.

**Smallest fix.** Say S3's off path is *equivalent by argument*, not byte-identical, and make the argument a test: with `WAKE=all` and `reserved>0`, a real-time read completes when every normal worker is busy and asleep — that is T8's `wake_all` control today, so promote it to the off-path control too. Set `rt_started` inside the same `Once` (723-790) before `scheduler()` can return, so no submit can miss it.

### P1-4. T6/T7/T8 mutate the process-global scheduler; their must-fail control cannot be run

**CODE.** `scheduler()` is a `OnceLock` (724); `new_queue`/`status_array` (2557, 2574) go through the real factory, so every test in `victory-hle` shares one scheduler. `tools/check-groups.json` "smoke" runs `-p victory-hle` with `threads: null` (parallel).

**Sequence.** T6 sets `scheduler().lock().wake_one = true`; the control arm is "stub `notify_n` to notify nobody" or "`wake_one` with `idle` forced to 0". Either is a process-wide mutation. Any other test that submits while it is in (e.g. `submits_from_many_threads_all_complete` in the source commit, `zlib_then_bcpack`, `a_full_explicit_queue_waits_for_a_submit_from_another_thread`) hangs at its 10 s deadline. So the control does not exist as a usable test: it either proves nothing (never run) or breaks the binary. The design's own mitigation ("the real scheduler's 32 workers [are kept] out of the policy decision") does not cover the policy *fields*, which live in the shared `Lanes`.

**Smallest fix.** Give the tests their own scheduler: `Scheduler` is a plain struct and `work(&'static Scheduler, i32, bool)` is a free function (987), so a test can `Box::leak` its own instance and spawn its own workers without touching the `OnceLock`; T6-T8 use that. If that is refused, a dedicated `dstorage` group with `threads: 1` plus a serial guard, and the control as a `#[cfg(test)]` compile-time variant rather than a runtime toggle.

### P1-5. S2 widens a silent data loss at queue Close, and the contract map omits the rule

**KIT.** `IDStorageQueueX::Close` blocks until all enqueued requests have either completed or failed; after it returns the queue completes nothing. **CODE.** `close_lane` clears `lane.unsubmitted`, `lane.reads` and `lane.statuses` (1258-1262) and waits only for `lane.running` (1265-1270). Every read still unstarted is dropped: its pages are never written and its status entry never fires. `a_closed_queue_completes_nothing` (3284) freezes this. So today's engine already deviates from the Close rule — a pre-existing gap, not introduced here, and **it has no row in the design's contract map**.

**Why the design must carry it.** Oldest-first deliberately lets a newer queue's reads wait behind older batches. At any instant, more of the newest queue's reads are *unstarted* than under fair sharing, so if any title queue is closed while work is in flight, S2 increases the number of dropped reads (pages silently never written) — the exact failure mode DS-2 and the title's status polling are there to prevent.

**MEASURED, to size it.** In run 204548 the title created **17** queues, all in the same millisecond at startup (18:45:58.749, log lines 170-…, all `priority=2 capacity=4159 options=1`), and created no more in 40 minutes. So the exposure is at shutdown today — latent, not live.

**Smallest fix.** (a) Add the row to §1: Close rule, currently broken, S2 widens it. (b) Count it in S1: `close_unstarted` (queue, count) per close, logged at `warn` — zero in a game run today is itself the evidence that the row is latent. (c) Draining at Close (start the remaining reads, wait) is the contract-correct change and a blocking behaviour change on the title thread; it belongs in its own commit behind its own switch, decided with the user, not inside this port.

### P2-1. "Admit the oldest read that fits" can starve an oversize read forever

**Sequence (CODE, all line numbers today's).** Staging 32 MiB. Lane A's front is a 40 MiB-staging read (seq 100, the oldest). Lanes B..Q keep receiving reads with higher seq, each fitting. `start_in` sees A's front does not fit (`staged>0 && staged+40 MiB > 32 MiB`, 1100), picks the oldest *fitting* lane (design §2.3), starts it → `staged>0`. Each finish lowers `staged` by that read's staging, but a new fitting read starts under the same guard (the finisher loops to `start_in` without releasing the lock, 1030-1037), so `staged` never reaches 0 and A's read never becomes admissible. Today the same lane blocks the pool and the read runs as soon as `staged` hits 0 (the "alone, an oversize request still runs" rule, `staging_bounds_compressed_bytes_in_flight`, 3148); the fix removes that guarantee.

**How live is it?** At the default 32 MiB staging a request is oversize only if its `source_size` exceeds 32 MiB (`staging_bytes`, 1238-1245); the title's chunks are a few MiB [A]/GUESS, so today it is latent. It becomes live with `VICTORY_DSTORAGE_STAGING_MB` below the largest read, or a page-destination request with a large source. The design's §6 P1-1 talks about starving a *newer queue*; this is the opposite direction and is not answered.

**Smallest fix.** A bounded admission: remember the seq of the oldest refused read and the count/time of consecutive refusals; once it exceeds a bound (e.g. 20 ms or 64 refusals) stop admitting newer reads until `staged` returns to 0 (today's behaviour, bounded in time). **Named control:** T3's sibling — lane 0 oversize, lane 1 a steady stream of fitting reads; the test must show lane 0's read starting within the bound, and must fail (never starts) with the bound removed.

### P2-2. S4 breaks the key that S2 compares on

Design §2.2: "the minimum number at the front of any lane **is** the oldest submitted read still not started". True only while the front is the *first* read of its batch. S4 (`ORDER_COST=1`) sorts a batch costliest-first (source `submit`, sort over `[batch..]`), so the front becomes the batch's costliest read, whose seq can be higher than a later batch's first read. Example: lane A's batch is seqs 100,101,102 with 102 costliest → front 102; lane B's batch is 103 → `min(102,103)=102`, fine; but lane C's batch is 104,105 with 105 costliest → front 105, and A is still picked. The failure needs A's *later* batch: A submits [100..102] and then [110,111] with 111 costliest; front becomes 111 while B's [103] front is 103 → B is served first although A's oldest batch is older. Cross-lane order silently reverts to fair-ish. No data loss; the design's premise ("oldest batch first") is no longer what the code does.

**Smallest fix.** Per-lane `batch_first: u64` written in `submit` at each batch start (the seq of the batch's first read), and pick by `batch_first` instead of `reads.front().0`. **Named control:** two lanes as above, `COST=1`; A must start first; today's design starts B.

### P2-3. S1's `queued_with_idle` needs state §2.8 assigns to S3

The count table (§4.3) lists `queued_with_idle` as an S1 counter, but the `idle` accounting it needs is scheduled in S3 (§2.1/§2.8). Either move the write-only idle accounting into S1 (it changes no behaviour) or drop the field from S1 and say it is measured in S3.

### P2-4. An existing log field changes meaning under S2

`staging_waits` (`refused`, 1102, 1061) counts every refusal of the picked lane today; with admission-first it counts only "no lane fits". The line is unchanged, so its number is not comparable between the two arms. Say so where the run is read, or count both (`refused_pick`, `refused_none`).

### P2-5. DS-3a is an explicit negative guarantee, not SILENT

See the map row. The distinction matters for the sign-off: the kit does not merely leave start order unaddressed, it says there is no guarantee on when requests start and puts the burden on the title (no data dependencies between pending requests). "SILENT, therefore counted" understates it; "the console promises nothing here, and forbids the title from relying on it" is the correct row.

### P2-6. Overlapping destinations within one batch (the data-dependency rule)

S4 changes which read of a batch starts first; if two reads of one batch write the same destination page and the title means "last enqueued wins", the winner changes. I could not show this is new: reads of one queue already run concurrently on many workers today, so completion order is already unordered, and the kit's rule puts the obligation on the title. Our own `trace` level 1 already flags "another running request writes too". Recommendation, not a blocker: say in §2.4 that S4 relies on the no-data-dependency rule, and add the existing trace's overlap count to the S4 run read.

## What I tried and could NOT break

- **A lost wake.** The idle count is written only by a worker, only under the scheduler mutex, from the increment to `Condvar::wait` (which registers before releasing), and decremented after the wait returns under the same mutex. A notifier that sees `idle>0` can only have seen an increment made under the lock, so the worker is registered. The one real wrinkle is the opposite of a loss: a worker woken by an earlier notify but not yet re-acquiring the lock is still counted idle, so `n = min(added, idle)` can under-wake by that amount — and those already-woken workers each re-check `start_in` before sleeping (991-994), so they take the work. Over-wake, never loss. **Could not construct a lost read.**
- **A busy worker that finishes without a wake.** `work` loops `finish → count → start_in` under one guard with no unlock (1030-1037). Every startable read is picked up by the finisher itself.
- **The second-condvar claim.** Correct and needed: both pools wait on the one `work` condvar today (992) and a real-time worker only takes real-time lanes (1092), so a `notify_one` could land on a worker that cannot serve a normal read. Our real-time pool is live (reserved=3), so this is not hypothetical.
- **DS-2 / per-queue FIFO.** `flush` compares numbers (1201-1232); queue numbers are allocated in `submit` (1157-1159) and never renumbered; the first-failure rule splits by number (1219-1222). Reordering starts cannot leak into it. Agreed with the design.
- **The grouping invariant** (design §2.2 item 1). `submit` only appends (1156-1167) and the S4 sort starts at `before` (source diff), so batches stay grouped and in order; `reads.front()` stays inside the earliest unfinished batch. Holds for S2 and S4.
- **DS-3 weighting.** Class pick and `clock` untouched; T2's numbers should hold; the ordering key only decides *within* a class.
- **Off-path equivalence given the five converted sites.** Grep found exactly five `work.notify_all` sites and no other notifier of `work`; `finished` (1036, 1264, 1272) and its two waiters (1850, 1266-1269) are untouched by the design.
- **No deadlock from waking fewer workers.** No blocking under the lock except the condvar waits; `close_lane`'s wait on `finished` releases the lock; `starved` still notifies both pools.
- **T1's must-fail control** (design §4.1) is sound: with `oldest=false` fairness interleaves the three lanes (first pick lane 2 by seq, then lane 0 by clock), so `assert_ne!(order[..4], [2,2,2,2])` does not pass by accident.

## What I did NOT check

- Whether the title's ring order is its submit order ([A] only; I did not re-derive it and could not from our binary).
- Whether any title queue is short-lived (data says 17 at startup, none later — a 40-minute sample, one scene).
- Any ms/frame number, in either direction; any cost claim. That is the other lens.
- The `ORDER`/`WAKE` switch-declaration plumbing (`launch_var!`, `docs/switches.md`, `every_victory_variable_read_is_declared`): the design names it; I did not trace it.
- Our own exe: nothing built, nothing run, no ledger row checked beyond reading the design's `NOT SEEN` claim as a claim.