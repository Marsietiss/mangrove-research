# REFRESH-WAIT-1 (Opus 5.5, child; no game launched)

Branch `max/refresh-wait` (worktree `W\build-refresh-wait`, from `integration` 7d34f58bb). Switch `VICTORY_REFRESH_FAN`
(LIVE: launch variable + `set_switch refresh_fan`; values `0` (default) | `guided` | `count` | `alt`).
Labels: MEASURED (a run file or log line), CODE (read in the worktree), DERIVED (arithmetic on measured numbers), GUESS.
Limits: H_Lim / I_Lim / U_Lim. Sources: stack files `logs\prof\census-20261206-214916` (submit, base config) and
`logs\prof\late2-20261206-215505` (submit + 8 helpers, late2 config); ARCH5-1 / ARCH5-2 (run 132729 COPY ENGINE count line);
UMA-POSITIVE-2 sec. 1; code read in the worktree. Code graph: not queried (the snapshot is behind the brief's lines; every line
below was read in the worktree). Kit: not opened (no title-visible order changes, sec. 4). Exa: not used (no wake-latency
figure needed beyond our own measured "50 us and more", shadow.rs `WAKE_NS`; the new count line measures it on this PC).

## 1. One spread, decomposed

### 1a. What the spread is (CODE)
- `Host::submit_inner` (host.rs:13091) -> `Batch::refresh_front` -> `shadow::wide_each_from_at` (shadow.rs:4278). The measured
  configs have `VICTORY_CHEAP_PREP` off (stack frame shadow.rs:4286 = `return wide_each_from(..)`), `VICTORY_WIDE_CHUNK=8`,
  `VICTORY_WIDE_THREADS=8`, `VICTORY_WAIT_SPIN=50` (MEASURED: `switches` line of run 214554's victory.log).
- `wide_each_from(n, single = texture groups, chunk = 8)`: jobs = min(9, shares), shares = textures + ceil(spans / 8). Each job is
  a claim loop. `wide_with` (shadow.rs:3950) queues them, `notify_all` wakes all 8 helpers, the submitting thread pops jobs
  itself until the queue is empty, waits awake `WAIT_SPIN` (50 us), then parks on a condvar (shadow.rs:4026) until the last job ends.
- KEY (CODE + DERIVED): a front spread holds ~40 spans (ARCH5-2: 810-877 span refreshes in 21.1 spreads a frame) = 5 shares of
  8 + the texture groups, about as many shares as threads. The claim loop then becomes a STATIC split: each thread takes about
  one share, and a helper's whole share (8 spans) begins only when that helper is awake. The spread ends at the latest helper's
  (wake + whole share), then the submitting thread's own wake if it parked. Test `guided_cut_leaves_small_shares_for_the_end`
  pins this: 40 spans by 8 = 5 shares.
- The flush of refreshes (host.rs ~17360) uses the same call with single = 0.

### 1b. The submitting thread (MEASURED, shares of samples, NOT ms: the sampler suspends the threads at each pass)
| step | base config (census 214916) | late2 (215505) |
|---|---|---|
| hand-out: `notify_all` (shadow.rs:4004) | 2.2% | 1.2% |
| own items (shadow.rs:4014 -> refresh_front closure) | 4.4% | 2.8% |
| waiting awake, WAIT_SPIN (shadow.rs:4021) | 2.0% | 1.1% |
| PARKED waiting for helpers (shadow.rs:4026) | 10.9% | 4.0% |
| waiting (spin + park) per unit of own items | 2.9 | 1.8 |

The other condvar / lock waits of the submitting thread (leaf `ZwWaitForAlertByThreadId`, 28.5% in the base config): this
fan-out 10.9; descriptor drop (descriptor.rs:444 under host.rs:13282) 5.3; a driver critical section 4.1; relay `line_wait`
(host.rs:7482) 1.6; the asking's holds (watch.rs:617 / 639, WRITE-WATCH-1's) 3.3; heap_twin sync lock (heap_twin.rs:2928) 1.0;
journal rwlocks <1. In late2, `line_wait` is 41.9%: that config waits on the relay, not on refreshes.

### 1c. The helpers (MEASURED, late2, each of victory-wide-0..7)
- Parked in `Workers.more` (shadow.rs:3928) 95.7-96.8% of samples; running refresh_front items 2.9-3.5%; other work under 1%.
  Lock waits: the jobs queue's `lock_contended` 0.0% (one sample in all); journal / guard rwlock leaves 0.1-0.4%. So the helpers
  have plenty of CPU and are not stuck on locks. They are asleep, and when woken each gets one large share.
- Work split (DERIVED, late2): the helpers' refresh items are ~8 x 3.4 = 27 units against the submitting thread's 2.8. The
  submitting thread does ~9% of the items (an even share would be 11%), then waits 5.1 units (notify + spin + park).

### 1d. In ms (MEASURED, run 132729, ARCH5-2 sec. 2, COPY ENGINE count, not sampled)
Per front spread: wall 250 us = own items 118 + waiting 131; longest single item 104 us; items summed 1044 us, so an even split
on 9 threads is 116 us. The wall is 2.15x the even split and 2.4x the longest item: ~130 us a spread is neither work nor the
longest piece. With one share per thread (1a), that excess is helper wake latency (W) + uneven whole shares + the submitting
thread's own wake after a park (it waits awake 50 us; the tail is longer). The samples cannot split those three (U_Lim). The
new count line does (2a).

Ruled out, with evidence: lock contention inside jobs (1c: ~0); helpers descheduled for lack of CPU (96% idle; 32 logical CPUs
on this PC); the submitting thread's own share being the last to finish (it does less than its even share, 1c); too many spreads
to merge (one front spread per submission, with the submission's steps between two of them: none adjacent, CODE).

## 2. What was built (one switch, `VICTORY_REFRESH_FAN`, live)

| value | effect |
|---|---|
| `0` (default) | old path. Cost when off: one atomic load (`Live::chosen`) per refresh spread in `wide_each_from_at`; the schedule is unchanged |
| `count` | the OLD schedule (same cut, same `notify_all`, same `WAIT_SPIN`) through a counted copy of `wide_with` (`shadow::wide_fan`) |
| `guided` | the cut in 2b, counted |
| `alt` | `0` and `guided` in turns of 20 s (perf `ALT_SECONDS`); the `0` turns are counted as `count`, so one launch gives both rows |
With `VICTORY_CHEAP_PREP` on, the switch does nothing (that path keeps its own sizing).

### 2a. The count line (on every frame line while the switch is not 0)
`refresh fan per frame (VICTORY_REFRESH_FAN x; REFRESH-WAIT-1): [old] ...; [guided] ...`, one part per schedule:
- spreads (+ inline), jobs (on helpers, found nothing), helpers woken, items;
- **WALL = hand-out + own phase (own items) + tail after own + wake back** (times parked, ms in the park, ms spun);
- `unaccounted` = the wall less those four. It is 0 by construction, so it only checks the clock order;
- per spread: helpers' first start after hand-out (= W); when the last-finishing job's last item began after hand-out, and how
  long it took; the longest item (and how many were textures / single pieces);
- items summed, the even split, longest items summed; an item-time histogram (<10 / <25 / <50 / <100 / <200 / <500 / more us);
- spreads ordered largest first; panics.

Positive control: every spread is counted while the switch is on, so spreads > 0 on every line in play.

### 2b. The cut: `guided`
1. **Shrinking shares.** `claim_guided` gives ceil(remaining / (2 x parties)), between 1 and the old chunk (never above today's 8).
   Textures (single pieces) go one at a time first; the old chunk-1 path ignored them. The submitting thread starts at once and
   keeps claiming while helpers wake, so a late helper gets a small share, not a whole eighth.
2. **Largest first.** The front's spans are handed out largest first: one sort of ~40 handles, the same order as ARCH5-2's
   reviewed `order` (one span per copy: `front_spans` keys by copy). Bytes as the proxy of cost is a GUESS (asking and guards
   scale with the range).
3. **Wake.** All helpers in one call when each has a job (as today); `notify_one` per job only when fewer do.
4. **Spin before parking.** The submitting thread waits awake up to max(`WAIT_SPIN`, 150 us) before it parks. With shrinking
   shares, the tail is at most one item in flight (~25 us mean, longest ~104 us MEASURED above), so most spreads should end
   without a park and its wake.
5. **Panic safety** (both counted modes). Each job runs under `catch_unwind` and counts the spread down whatever happens; the
   helper thread survives; the first panic is raised again on the submitting thread once the others are done. On the old path,
   a panic on a helper kills that helper and leaves the submitting thread parked for good (its doc says jobs do not panic).

Refused candidates:
- The submitting thread takes the longest job itself: it cannot know which one before running it; largest first plus shrinking
  shares gets the same effect without a guess.
- Merge spreads: none are adjacent (1d).
- Keep helpers hot all frame: `VICTORY_WIDE_SPIN` already does that, at the price of 8 cores spinning against the title's
  threads. The count line's W shows whether it is needed.
- Batch journal / guard work outside the lock: helpers' lock waits are ~0 (1c), so the wall is not there; also watch.rs is
  WRITE-WATCH-1's.
- Inline below a size threshold: CHEAP_PREP already does that on its own path, and a 40-span spread is ~1 ms of work.

## 3. Predicted saving (GUESS, with the arithmetic)
Per spread, with S = 1044 us of items and 8 helpers joining after W, balanced to within one item:
T = (S + 8 W) / 9 + about half an item. With W = 50-100 us, T = 160-205 us, against 250 us MEASURED (ARCH5-2). The 150 us spin
removes most of the wake back.

Saving ~45-90 us a spread x 21 (helipad) to ~40 (shop, UMA-POSITIVE-2) spreads a frame = **~1.0 to 3.6 ms a frame on the
submitting thread**. In the base config that thread bounds the frame (UMA-POSITIVE-2 sec. 1: `Host::submit` 27.0 of 30.7 ms;
card idle 7.7 ms behind the submitting thread). In late2 the submitting thread waits on the relay (41.9% `line_wait`), so less
of the saving reaches the frame.

CPU: more claims (~15 a spread instead of ~5, one CAS each) and up to 150 us of spin a spread on the submitting thread's own
core. Summed CPU goes up, wall goes down; the wall is the measure. If W turns out small (<20 us), the excess in 1d is uneven
whole shares and the cut still applies.

## 4. Ordering and correctness
What the items read and write (CODE):
- A span item reads title memory (the copy's range) and the write-watch journal / guards, and writes ONE host copy
  (`Self::update`, or `nothing_new` and skip; `update_changed_chunk` for 32 spans).
- A texture item reads title memory and writes its staging upload.
- One span per copy (`front_spans` keys by copy) and distinct textures: no item reads what another writes. Order inside a
  spread is free; today it is already any order across 9 threads.

Orders the code guarantees, all kept:
- **Every item is done before `wide_each_from_at` returns,** so before the submission's steps are recorded and sent. This is
  the snapshot of CP-A25 (ordering statement 1: the title's CPU writes before the submit are what the list reads) and WT-A19.
  KEPT (test 1).
- **No item of a spread runs after it returns.** The count-down counts jobs, and a job's claims end before it counts down.
  KEPT (test 2).
- **A panic in an item releases the submitting thread.** New; the old path hangs (test 3).
- **Merged spreads:** none built.

Title-visible: nothing. This is host scheduling inside one call on the submitting thread. The moment title memory is read stays
inside the same `submit` call (CP-A2: the read moment is SILENT, and it does not leave the window). No kit rule is touched
beyond CP-A25 / WT-A19, both kept.

Tests (module tests only: shadow.rs `refresh_fan_tests`, refreshfan.rs `tests`), each with a case that must fail:
1. `every_item_is_done_once_before_the_spread_returns`: both schedules x 5 cuts, items of uneven length, the split adds up.
   Must-fail: the checker rejects a planted undone item.
2. `no_item_runs_after_the_spread_is_done`: a flag is closed at return, and items that run after it are counted (expect 0).
   Must-fail: the same detector catches work handed out without a join (`wide_spawn`).
3. `a_panicking_item_still_releases_the_spreading_thread`: the panic comes back within 20 s, each item runs at most once, and
   the pool still serves a spread afterwards. Must-fail: the old wrapper (counts down only after the job returns) leaves the
   spread counted up.
4. `guided_claims_cover_each_number_once_and_shrink` (with must-fail checker cases), `guided_cut_leaves_small_shares_for_the_end`,
   `split_parts_add_up_and_a_bad_order_is_caught`, `the_switch_is_off_by_default_and_count_is_the_old_schedule`, plus the
   existing `wide_chunk_tests`, `perf::` and `switches::` tests.

RESULT: in the WORKBOARD line (log `W\logs\refresh-wait-1-test.log`).

## 5. The ONE arm MAX launches
Base config of the census arm (Series X + host RT + STALE_SCAN=1 / PAUSE=critical + MIP_FOOTPRINT=1 + READBACK_POOL=1;
WIDE_CHUNK=8, WAIT_SPIN=50, CHEAP_PREP off) + `VICTORY_REFRESH_FAN=alt`, shop pose, no sampler, at least 2 x 20 s of each half.

Lines that judge it, per half (`[old]` vs `[guided]` on the `refresh fan per frame` line, plus the frame ms of the perf line that
names the half):
- `WALL` ms a frame (the critical path): guided must be lower. GUESS -1 to -3.6 ms.
- Frame ms median of the guided halves against the old halves, same pose.
- `unaccounted` 0.0000 on every line, `panics 0`, and spreads > 0 on every line (the observer is armed).
- The old row's split answers 1d: helpers' first start (W), tail after own, wake back.

Stop once 2 halves of each are in. There is no correctness observer beyond the tests: the schedule changes no data, and the
items are the same calls (NOT OBSERVED in a run).

## 6. Not verified
- No run. Every ms figure in sec. 3 is a GUESS. Sample shares come from a sampler that suspends the threads.
- Largest first by bytes as the proxy of an item's cost (GUESS). The count line's "last-finishing item" shows whether a long
  item still ends last.
- The flush spreads also go through the switch; they are not sorted.
- With `VICTORY_COPY_ENGINE=pipe` (ARCH5-2), the front spread does not go through `wide_each_from_at` at all. The two do not
  combine: the pipe's join is its own wait, not judged.
