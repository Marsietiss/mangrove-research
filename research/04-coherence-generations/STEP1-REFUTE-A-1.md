# STEP1-REFUTE-A-1: independent refute of the step-1 count-by-block design

Lens (a): COUNTER VALIDITY, BLINDNESS, AND CAN THE CONTROLS FAIL. Not the author. Documents
only: no code, no cargo, no game, no network writes, no worktree edits. Author: independent
refuter, 2026-12-03.

Target: `STEP1-COUNT-BY-BLOCK-DESIGN-1.md` (1037 lines, revised). Read with it:
`ZEROCOPY-MASTER-PLAN-1.md`, `CONDUCTOR.md`, `CLAUDE.md`, `PROJECT.md`, `PERF-LAUNCH-1.md`,
`DESC-TABLE-REFUTE-B-1.md`, `INSTRUCTION-BOOK-REFUTE-1.md`, `SETTLE-COUNT-1.md`,
`BACK-SPLIT-1.md`, `COPY-CENSUS-1.md`, `ALLOC-VERSION-WAIT-DESIGN-1.md` sec 5.3-5.6 and 6,
`GUARD-WRITTEN-1.md`, the `MAX-MORNING.md` top, and the `WORKBOARD.md` tail.

Code baseline: read-only `build-l5-pb14` at `8c2ad1e`. Every `file:line` below was read in
that worktree. Where the design cites a line that is right, I say so in the per-counter table;
where the line number or the meaning is off, it is a finding. No kit text is reproduced; the
console rules enter only through the kit-cited contract ids the design already uses (CP, GX,
LD, MEM, WT, PB-1..22). No personal handles, no local user paths, no em dashes.

Labels: CODE (re-read at 8c2ad1e), MEASURED (our run or log), THEIRS (reference line),
GUESS. Limits: H_Lim / I_Lim / U_Lim. PB-13 stays the only H_Lim. Nothing here is declared
impossible; every "does not hold" is a measurement or implementation statement.

---

## VERDICT

**BUILD THE COUNT ONLY, and only after P0-1 to P0-3 change the counter spec.** No behaviour
stage is approved by this document. The count is the right first step and its direction is
sound: it is byte-identical off, it changes no plan or wait, and it names the two blind spots
that made earlier counters fail (open-page writes, raw descriptor reads). But as written it
cannot produce three of the numbers its own job statement lists, and two of its numbers can
read zero because the population was never in its lane.

The three P0s are measurement-design failures (I_Lim), each fixable inside the count:

1. The guard-fault count is blind to the guard's actual cost population: blocks reported
   written from BIT STATE with no fault at all. On the very block the plan targets
   (0x500000000, 21 MB/frame), the fault count is a real 0 (GUARD-WRITTEN-1, MEASURED and
   CODE). Step 2/3 read a guard-fault zero as "nothing to remove" when the bit-state
   re-copies are the cost.
2. The count has no per-block COPY-UP (bytes and time) for the refresh population, which is
   the dominant copy cost (MEASURED: refresh 40.9 MB / 23.4 ms of 48.3 MB / 23.7 ms summed
   thread; one site 21.7 MB / 16.3 ms). The existing per-site instrument is not consumed.
3. The copy-back "waiting for the card" split is specified per block, but the wait is taken
   once per FETCH, which can cover pieces of several blocks, so the per-block wait number is
   undefined as written. The timed span also includes the fetch list's CPU submit, not only
   the wait.

Why not "do not build": every P0 is a spec change inside a count that is otherwise the right
shape, the frame-line decomposition it relies on is verified in code, and the correction
window and blind spots it consumes from the instruction-book refute are faithfully restated.
Why not "build with changes" without qualification: no behaviour stage is in scope here, and
the word would blur that.

---

## WHAT I CHECKED IN THE BASELINE (and where the design is right)

Verified as cited at 8c2ad1e:

- Frame line counters: `COPY_BACK` at `host.rs:1160`, `COPY_BACK_WAIT` at `:1166`, the
  "copying back" text at `:16890-16896`. The `COPY_BACK_WAIT` doc says it is "of COPY_BACK's
  time" (`:1163-1166`).
- The relay path: `relay_land` starts at `:10522`, its span includes `relay_card_back`
  (`COPY_BACK_WAIT` add at `:10405`) and `hand_back.merge`, and `COPY_BACK[0]` is added at
  `:10581` over the whole span. In the non-relay `settle` (`:11220`) the card wait is
  `WaitForSingleObject` at `:11263-11279`, counted in `LATE_WAITED` / `SUBMISSION_US[1]`
  (`:11282-11283`) and NOT in `COPY_BACK[0]`, which starts at the `copying` clock around
  `:11303` and is added at `:11330`. The synchronous submit adds at `:12466`. The design's
  section 2.5 asymmetry is correct in code, and the relay line (`:7446-7452`) really does say
  the frame line's "copying back" is the relay's landing time and that "settles" are waits of
  other threads for it.
- `relay_wait` at `:7079` records its own start and end and adds the settle counts; the relay
  thread only TAKES flights whose fence is completed (`relay_worker` at `:7217`, `landable`),
  so the take follows card execution.
- The deferred step loop at `:14153` and its steps: `Step::Copy` `:14179`, `Fill` `:14205`,
  `Placed` `:14226`, `Refresh` `:14253`, `GpuWrite` `:14295`, `Texture` `:14317`,
  `Plane` `:14326`, with `PREPARING[0/1]` added at `:14337-14338`.
- The ask path: `kernel_written` `watch.rs:702`, `kernel_written_in` `:718`, `ask_ahead`
  `:927`, `ask_once` `:1521` (default ON, comment `:1515`), `ask_rest` `:1535`,
  `ask_more` `:1202`, `ask_also` `:1619`, `ask_uncovered` `:1631`, `writes` `:1918`, the
  early asker thread `ask_early` `:1430`.
- The guard: `install`/`on_write` at `:7465`/`:7471`, `What::Open` `:7539`, `What::Fault`
  `:7639`, `What::Site` `:7640`, all inside the `#[cfg(feature = "diagnostics")]` block
  (`faultbook.rs` is diagnostics-only). `What::Asked` is noted at `:4659` from `guard()`.
- `guard()` at `watch.rs:4458`: `known = clean & !(BESIDE | in_air) | absent` (`:4601`),
  `written.extend(!known ...)` (`:4606`). This is the bit-state path GUARD-WRITTEN-1
  describes, at these line numbers in this commit.
- `readcensus::record` at `readcensus.rs:220`; its callers are `host.rs:15992`, `:16114`,
  `texture.rs:1590` and tests. The census doc (`readcensus.rs:1-2`) says it counts "the title
  memory OUR OWN code reads". Descriptor raw reads at `descriptor.rs:995, 1547, 1557, 1567,
  1646-1647, 1844, 1865` never call it (verified one by one).
- `memclass::pieces` at `memclass.rs:263`; the `Records` struct at `:113-119` holds a
  `reservations` map (base -> end) and `ranges` (protection); there is NO
  `reservation_of(addr)` helper in this baseline (the design's section 1 cites it as the
  side-branch COPY_CENSUS helper).
- `perf.rs:1817` prints the table fills line; `prepsplit` step kinds exist; `ASK_FLUSH` is
  present at `watch.rs:1045-1089` (default 0), not only on the perf-launch side branch.

Citations that are wrong or misleading (each carried into a finding where it matters):
- Section 1 lists `VICTORY_ASK_FLUSH / ask_by_res` as a side-branch instrument "NOT in
  8c2ad1e". It is in 8c2ad1e at `watch.rs:1045-1089`. The branch commit may be where it was
  measured, but the baseline already carries it.
- Section 2.4: "PREPARING[0/1] (:14337-14338) is the sum this splits". Those two lines are
  the deferred loop's contribution only. The frame line's "copies" is the sum of at least six
  `PREPARING[0]` sites: `:14337` (deferred inline), `:15421` (per-range refresh copy,
  `shadow.update`), `:15726` (batch spread, thread sum replaced by wall), `:15817` (gathered
  fills), `:15890` (`retain_changed` in `flush_all`), `:15912` (the `ask_ahead` span inside
  `flush_all`). A split that covers only `:14337` will not reconcile with the frame line.
- Section 2.1: "reservation base+len via memclass::pieces". `pieces` returns class cuts
  clipped to the queried range, with `UNKNOWN` where no record covers it; it does not return
  the reservation base. The reservation base lives in `Records.reservations`.
- Section 2.5: "the settle 'card' component ... partly overlaps `COPY_BACK_WAIT`". In the
  relay path the relay takes a flight only once its fence is complete, then the fetch
  (`COPY_BACK_WAIT`) runs inside the landing span. For one landing the two are sequential,
  not overlapping. The claim does not change the union rule, but the design says it
  established the overlap from code; it did not.

---

## P0 FINDINGS

### P0-1 (blind population): the guard-fault counter cannot see the guard's cost, because the guard's "written" answer is a BIT, not a fault

The design's section 2.2 counts guard faults per block and names one blind spot (a write to an
already-open page never faults). Code and the newest measurement say there is a second, larger
blind spot: a block that is not clean (never armed, or not re-armable, or armed with aliases)
is reported WRITTEN at every asking from the bit test, with no fault, and is re-copied.

CODE: `guard()` (`watch.rs:4458`) builds `written` from `!known` bits (`:4601-4606`), where
`known = clean & !(BESIDE | in_air) | absent`. It returns those blocks to the refresh, which
copies them (`Batch::update` -> `shadow.update`, `host.rs:15421`). No fault handler runs for
that path. MEASURED (GUARD-WRITTEN-1, run 20261203-001312 and the code read that followed):
site 0x500000000 shows 0 guard faults and still has 20.6 MB/frame called written from watch
bits, 21.0 MB/frame copied, 14.8 ms thread. The 0 is real; the population is elsewhere.

Concrete sequence: build the design's line as specified. Run the shop count. The block row for
0x500000000 reads `faults 0, open-page faults 0`, which the design says is "NON evidence of no
writes"; the canary arm is not scoped to this block yet (2.7 scopes it to graduated regions,
and this block is the step-2/3 graduation candidate, not a graduated region). Step 2's gate
("when the guard finds nothing the hooks missed, drop the guard") and step 2's MS bar ("the
pool's asking+guard+compare share") are then read from a table where the guard's largest cost
does not appear. The guard is dropped or the block is declared cheap on a false zero. This is
the same class as the descriptor go bar met by the wrong population (DESC-TABLE-REFUTE-B
P0-1) and the missing-pace-line lesson.

Smallest fix, count only: add, per block per frame, the population the guard actually costs,
counted where it is produced:
- at `watch.rs:4606` (after `written` is extended), a per-guard-block tally of "reported
  written without a fault", classified at least as GUARD-WRITTEN-1's six classes (BESIDE,
  in_air, foreign, left_alone, protected-not-clean, not-protected/arm-failed), plus a repeat
  bit (block also reported in the previous asking with no fault and no BESIDE between);
- print `faults (all)`, `faults that opened a block`, `open-page faults`, and `reported
  written without a fault` side by side, and never print a bare `faults 0` as the guard row.
The existing `What::Asked` record (`watch.rs:4663`, `c = written.len()`) is the cheapest
per-asking count of the same population at range granularity; extend it per reservation.

Must-fail (must be able to fail): `block_count_guard_written_without_fault` plants, in a
test, a block that is not clean and is reported at two consecutive askings with no fault; the
"reported written without a fault" tally must be 2 and the fault tally 0; the test FAILS if
the design reports the block as quiet. Twin: a block opened by a fault increments the fault
tally and the opened tally, not the bit-state tally.

Class: I_Lim (measurement design).

### P0-2 (missing deliverable): there is no per-block COPY-UP count for refreshes, the dominant copy population

The design's job statement (and the brief's): count per block per frame asks, guard faults,
BYTES AND TIME COPIED UP, and copy-back. Sections 2.1 to 2.4 deliver asks, faults, inline
small copies and copy-back. They do not deliver bytes/time copied up per block for REFRESHES.

CODE: refreshes are `Step::Refresh` (`host.rs:14253`), which only adds to `batch` and
continues; the copy happens per range in `Batch::update` (`host.rs:15421`,
`shadow.update(from, to - from)`), and that is where `PREPARING[0]` gains the refresh time.
The design's section 2.4 splits only the inline steps at `:14337` (Copy, Fill, Placed, Plane).
MEASURED (PERF-LAUNCH-1, run 230323): copies 48.3 MB / 23.7 ms summed thread, of which
refresh is 40.9 MB / 23.4 ms and one site (0x500000000, +16 GB, class cpu-only) is 21.7 MB /
16.3 ms. THEIRS rcopy2 attributes 11.9-12.7 ms to the 1.3 GB block's refreshes. None of that
appears in step 1's spec.

Concrete sequence: step 5 (shrink what stays copied, 1e1d4db) needs "how many ms per block
does refreshing this block cost". Step 1's line shows the inline copies only; 1e1d4db's row
reads a small number or 0 for copy-up, because its cost is in `Batch::update`. The step-5
prize is then taken from THEIRS' 11.9-12.7 ms, which the design itself says must not transfer
across scenes. The user's one-baseline rule is broken at the first number.

Smallest fix: consume the existing per-site copy census rather than re-derive it. COPY_CENSUS
(`max/copy-census a1a8d5095`, `build-copy-census/copycensus.rs`, COPY-CENSUS-1) already hooks
the step loop (copy/fill/placed by destination), `Batch::update` (refresh: ms, bytes), gathered
fills, and the five copy-back byte sites, keys by `memclass::reservation_of(addr)`, prints a
ranked top-8 per site with MB/count/ms, labels copies ms as SUMMED THREAD time (its P1-c),
and prints a check line against the frame line's `copy_mb` / `back_mb`. Join it in step 1's
exe (it is count-only, default off), or port its `Batch::update` hook and check line. Do not
write a second, unreconciled copy counter.

Must-fail: `block_count_copies_reconcile_with_frame_line`. The sum of the per-block copy-up
and copy-back numbers plus the named residual must equal the frame line's `copies MB` and
`back MB` within a stated bar (the BACK-SPLIT B1 pattern, 10 percent), on every printed line;
the test FAILS if the split's parts do not add up or if the refresh population is absent
(today they cannot add up, because the refresh site is not in the spec).

Class: I_Lim.

### P0-3 (undefined attribution): the copy-back wait is taken once per FETCH, which can cover several blocks, so "the block's waiting-for-card ms" has no definition

The design's section 2.3 wants, per block, `waiting-for-card ms = COPY_BACK_WAIT
attributable to the block's fetch` and `moving = COPY_BACK[0] - COPY_BACK_WAIT attributable to
the block's merge/scan/done`. The code times one `waiting` span per fetch, over a `pieces`
vector that is collected across flights and shadows.

CODE: the fetch path in `relay_card_back` (`host.rs:10358-10405`) builds one `pieces` vector
from all the flight's card-memory declarations, submits ONE fetch list for all of them, and
adds the whole `waiting.elapsed()` to `COPY_BACK_WAIT[0]` at `:10405`. `card_back` at `:10794`
does the same per flight. `total` is the sum of all pieces. There is no per-piece or per-shadow wait.

Concrete sequence: one fetch covers 3 pieces, 2 KB in block A and 6 KB in block B. The count
must produce a per-block wait. Option 1 (assign the whole wait to each block) makes the block
column sum to more than the frame's 7 ms and double-counts. Option 2 (split by bytes) is a
DERIVED guess, not a measurement, and the design does not label it. Option 3 (one fetch per
block) is a behaviour change (more fetch submissions), which the count arm must not do. The
line as specified cannot be filled without one of these, and the design states none.

Second part: the timed span is wider than its label. `waiting` starts before `Reset`,
`CopyBufferRegion` loop, `Close`, `ExecuteCommandLists`, `Signal` and the
`WaitForSingleObject` (`:10358-10398`), so `COPY_BACK_WAIT` includes the fetch list's CPU
submit. "Waiting for the card" (the code comment's phrase) is a superset. A decider that
means to cut card wait will partly be cutting CPU submit cost (I_Lim, removable by batching),
not card time.

Smallest fix: report copy-back at FETCH granularity: one row per fetch with its block set,
bytes, wait span, and merge span, plus per-block BYTES (put back and scanned) which are
attributable per piece. If a per-block ms column is wanted, define it explicitly as DERIVED
(proportional to bytes) and print the residual, and rename the two parts `fetch span (submit
plus wait)` and `merge span`. Carry the coverage bar: per-block parts plus residual reconcile
to `COPY_BACK[0]` and `COPY_BACK_WAIT[0]` per frame.

Must-fail: `block_count_back_wait_not_multiplied`. A fetch covering blocks A and B must not
add its whole wait to both; the per-block column plus residual must sum to the frame's
`COPY_BACK_WAIT[0]`; the test FAILS if a two-block fetch doubles the wait or leaves the frame
total unreconciled. Twin: a fetch covering one block reproduces the fetch's own span exactly.

Class: I_Lim.

---

## P1 FINDINGS

### P1-1 (population tagging): the ask split has no tag on the per-copy population it exists to measure

Section 2.1 hooks `kernel_written`, `ask_once`, `ask_ahead`, `ask_rest`. In this baseline the
per-copy, per-flush asks come from `writes` (`watch.rs:1918`) and `ask_run` (`:1868`), which
`ask_once`/`ask_ahead` leave to the copies; the flush path also has `ask_more` (`:1202`),
`ask_also` (`:1619`) and `ask_uncovered` (`:1631`); the early thread (`ask_early`, `:1430`)
calls `writes` directly every round. The design's own cited comment (`:1047-1055`) records
"492-504 askings a frame, 73-76 of them made by ask_ahead, the rest per copy". So the
population step 3/7's ASK_FLUSH removes (per copy) is the one the hook list does not label.

Concrete sequence: implement the four hooks. `kernel_written` sees every kernel ask, but the
population field is set only at `ask_once`/`ask_ahead`/`ask_rest`; the ~400 per-copy asks
arrive from `writes` with no tag, so they fall into "other" or are attributed to whichever
tag is thread-local at the time. The fold test (`a per-buffer ask and a per-reservation ask
land in different tallies`) passes because it calls the fold directly. The game line reports
a per-buffer share that excludes the per-copy population, and the step 3/7 prize is computed
from the wrong denominator.

Smallest fix: a thread-local population kind set at EVERY caller before the ask: `writes`
(per copy), `ask_rest` (per range), `ask_ahead`/`ask_once` (per submission, grouped),
`ask_more` (per flush), `reservation_walk_pages` (per reservation), `ask_early` (early), read
inside `kernel_written`. A lane per kind, plus an `untagged` lane that must read 0. The
must-fail must drive a real `watch::writes` call, not the fold.

### P1-2 (units): the design compares a summed thread time to a submitting-thread wall wait

Section 2.1 says "sum wall-ms" per ask and then compares the block's "asking share of the
frame's total asking" to "our measured write-watch asking ~2.0-2.2 ms median" (board 13:0x).
MEASURED: PERF-LAUNCH-1 says the copies are "23.7 ms SUMMED THREAD time (not wall)" and the
2.0-2.2 ms figure is a median of what the SUBMITTING THREAD waits. Asks run on flush threads
and on the early thread as well as the submitting thread. Mixing the two is the PACE-COUNT
units P0 in a new place.

Smallest fix: every time column says `thread-sum` or `wall (thread)`; a thread-sum column
carries a per-thread max beside it (SETTLE-COUNT's review already added per-thread max and a
per-thread labelling for the same reason); a frame-time budget is compared only to wall on
the named thread, never to a thread-sum.

### P1-3 (instrument-live): a run zero can still mean "not installed", and the run env is not specified

The design's positive controls are unit/harness tests. Several counters exist only in a
diagnostics build or behind a separate switch: `faultbook` is `#[cfg(feature =
"diagnostics")]` (module-level in `faultbook.rs`, handler block at `watch.rs:7634-7641`);
`ASK_FLUSH` is off by default; `readcensus` needs `VICTORY_READ_CENSUS=1`; the early-thread
and ASKS[14] tallies are diagnostics. If the count exe is the normal release, or a launcher
forgets one variable, the game zeros are indistinguishable from quiet blocks. The design
names the "instrument-live matrix" as a principle but does not make it a per-run requirement
for this line.

Smallest fix: the block line prints, once per run, `installed:` for each counter (switch on,
feature present, hook compiled) and the env var it needed; a run whose line lacks any
`installed: yes` is VOID, not a zero. One injected event per counter in a warm-up or a
separate diagnostic arm (a planted ask, a planted fault, a planted landing, a planted
descriptor read), so the proof is in the shipped exe, not only in `cargo test`.

### P1-4 (`block` is three different things): guard block, allocation, reservation, THEIRS RVA

The design uses "block" for a title allocation (1e8649f, 5eb1fc2), for a guard block (the
fault handler's `at / BLOCK` at `watch.rs:7510`, 64 KiB), for a reservation (memclass), and
for THEIRS' title RVA. Section 2.2 says "per fault, record (block, frame, open-page flag)" and
then "per block per frame", without a rule from one to the other. A fault block can straddle
two reservations (the guard is per 64 KiB; a reservation boundary need not be 64 KiB
aligned), and one allocation has thousands of guard blocks.

Smallest fix: define the key chain in the spec: guard block (64 KiB) -> containing
protection range -> containing reservation (from `Records.reservations`) -> THEIRS title RVA
(via the crosswalk). Print the allocation row and, under it, the guard-block counts; a guard
block with no containing reservation is its own `UNKNOWN` row. State the aggregation rule for
a guard block that spans two reservations (split by bytes and count in both, or refuse and
count an `unmapped` lane).

### P1-5 (a zero row is not evidence): "any block gets a row automatically" does not hold for 5eb1fc2

Section 2.6 says the counters key by reservation, so any block, including one never tracked,
gets a row automatically. `memclass::pieces` (`:263`) cuts by class records and returns
`UNKNOWN` for uncovered ranges; the reservation base is in `Records.reservations` (`:113`),
not in `pieces`. 5eb1fc2 is described in the design's own table as a block "never tracked by
us": if nothing watches, guards or copies it, its ask/fault/copy/copy-back lane is zero or the
row is absent, and that zero is BY CONSTRUCTION, not evidence of quiet. The census read is
the real evidence for the shared-card target; the block row is not.

Smallest fix: each row carries a coverage word per counter: `tracked` (in a reservation and
in at least one watched/guarded/copied range), `known-clean` (asked and found nothing),
`not-tracked`. A `not-tracked` zero is printed as `n/a`, never `0`. For 5eb1fc2 specifically,
admission stays on the CPU-read census, and the block row says `copy-up n/a (no PC copy)`.

### P1-6 (census scope and population): the read census is not the ring's reader census, and producer reads pollute it

Two separate problems, both about the counter that decides step 4 (5eb1fc2 shared card) and
step 8 (the ring).

(a) Producer reads. `readcensus::record` is called by the copy paths (`host.rs:15992`,
`:16114`, `texture.rs:1590`) as well as consumer reads. Its kinds (`readcensus.rs:82`) include
refresh/send/compare/land/copy-run. So a block that we copy shows CPU reads from OUR OWN
copies, and the design's observation "CPU reads > 0 of GPU-written data" (2.3 (c)) is true for
every copied block even when no title reader exists. The tree already has
`VICTORY_CENSUS_PRODUCER_EXEMPT=1` and `asked_consumers` / `census_read_consumers`; the design
does not name them. The positive control "a GPU-RO piece counts 0 CPU reads" will fail if the
piece is refreshed.

(b) The ring's actual readers. The design's fix targets `descriptor.rs` (view_at/record and
bind-time table reads) and says the ring is read by "our descriptor translation". Prior code
reading (DESC-TABLE-REFUTE-B P0-4, re-verified here) puts descriptor tables in the title's
shader heaps (`SHADER_HEAPS`), not the 27 MiB ring. The ring's command stream is read by raw
reads in `list.rs` (`:863`, `:874`, `:1526`, `:1653`, `:1660`, `:1995`, `:2047`) and table
reads in `draw.rs:4940` and `:5097`; none of those are in the design's instrument list. So the
census meant to decide "can the ring leave the CPU" can still read zero while `list.rs` reads
the ring every list.

Smallest fix: split the census by reservation as the design's own P0-4 fix from the
descriptor refute already asked: the shader-heap census (descriptor tables) and the ring
census (command stream, `list.rs` sites). Instrument the enumerated raw reads. Require
`VICTORY_CENSUS_PRODUCER_EXEMPT=1` for the consumer-read columns, or print producer and
consumer reads in separate columns. Positive control: a known ring page read by a command list
and a known descriptor read each increment; with either helper removed they read 0.

Class: I_Lim for the instrumentation; U_Lim for the title's own native loads (below).

### P1-7 (a limit the design does not name): the census counts OUR code's reads, not the title's CPU loads

`readcensus.rs:1-2` scopes itself to "the title memory OUR OWN code reads". The 5eb1fc2
shared-card admission question is whether the CPU (which includes the title's own code
executing native loads) reads the block. The census cannot see the title's loads; the guard
census sees writes, not reads. The design's 3.4 says the census must prove "zero CPU reads on
OUR tree", which is true as written but is not the same proposition as "no CPU reader", and
the THEIRS audit (rbarreads1) is offered as evidence for the latter. Whether the title's own
loads can be observed without a mechanism (a read guard, an access-checked mapping) is
U_Lim, not an impossibility, but the design must say the census proves our code's reads only
and name the missing half.

Smallest fix: one sentence in 2.6/3.4: the census is our code's reads; the title's native
loads are outside it; 5eb1fc2's admission needs both halves, and the title half is U_Lim until
a read-observing mechanism exists. Add a positive control for a title-side read if one is
built.

### P1-8 (scope of the must-fails): step 1's tests need instruments that are in stage 2

Step 1's must-fail list includes `block_count_open_page_write_not_faulted` (needs the
instruction-book canary), `block_count_wait_removable_vs_necessary` (needs ALLOC C0's W2), and
`block_count_back_settle_overlap_counted_once` (needs settle C5's common-clock intervals).
Section 4.1 puts the instruction-book, ALLOC and settle counts in stage 2, joining "in ONE
batch". A single-commit step 1 cannot carry those tests; the design must either state that
step 1's commit is the batch (and title the commit accordingly) or move those must-fails to
the batch and make step 1 print `not joined (switch off)` for each, so the absence is visible
instead of zero.

Concrete sequence: build step 1 alone. The three tests have no implementation to call; an
implementer may fake them as folds against stubs, which proves nothing about the game line.
Or the implementer waits for the whole batch, and "step 1 first" loses its point.

Smallest fix: define step 1's commit as the BATCH of count stages, one switch each, all off
byte-identical, with the must-fails grouped by stage; or keep the single commit and move the
three tests. Do not leave tests in a stage that cannot run them.

### P1-9 (overhead is asserted, and partly inside the interval it measures)

Section 2.8 budgets `<= +0.5 ms/frame`, measured by the printed self-cost plus an A/B. Three
problems. (i) The per-event reservation lookup is `memclass::pieces`/`Records`, which takes
`RECORDS.read()` (`memclass.rs:265`); at the census's ~15,200 calls/frame plus asks, that is a
shared lock per event, not "one atomic add + a lookup". `RECORDS.write()` is taken on every
protection change (`:139`, `:188`, `:226`), so contention is real. (ii) Per-piece timers added
inside `relay_land`'s span (to get per-block merge/scan ms) inflate `COPY_BACK[0]` itself,
exactly the BACK-SPLIT lesson ("the count pass sits inside the landing's span ... read the
timings from a split-only arm"). The design does not say the ON frame line is inflated. (iii)
+0.5 ms is below the A/B noise floor (0.8-1.2 ms), so the A/B cannot resolve it.

Smallest fix: a thread-local last-reservation cache (or key by the reserve call's returned
range) so the hot path takes no `RECORDS` lock; print self-cost AND call count; state that
absolute per-block timings come from a split-only arm with the per-piece timers off, and the
ON-arm frame line is only for the A/B delta; per-thread max on every thread-sum column.

### P1-10 (does the count answer the later steps): three claimed answers are not in the spec

Checked against sections 2.1 to 2.7:
- Step 2's MS bar "the pool's asking+guard+compare share" (3.2) needs guard TIME (re-arm,
  protect changes) and compare time, not fault events. Step 1 counts faults; the time lives in
  ASKS[7]/[8] (guard lock, protection change, `watch.rs:3018-3026`, diagnostics) and in
  RING-ROUTE S1 / POOL_COUNT. 4.3 lists this share among step 1's answers. Not produced.
- Step 3's "step 1 measures the hook/tell cost per region" (3.3): the 340 hooks are not built
  until step 3, so their tell cost cannot be measured in step 1. Move the claim.
- Step 7's "the first-fill-vs-refill rate" (3.7): 2.1 splits ask populations, not buffer
  generations; a first-fill/refill rate needs a per-buffer fill/gen count, which is not in the
  spec. Without it the quiet prize cannot be sized.
Fix: for each "step 1 answers" sentence, name the line and column that produces it; move
anything needing a later stage's code to that stage.

---

## PER-COUNTER TABLE

`can it fail` = a positive control exists that must make it nonzero (and a must-fail if the
mechanism is off). `control independent` = the injection goes through a path other than the
mechanism it certifies. `blind` = a population it claims that its lanes cannot see.

| # | counter (design sec) | hook, verified | can it fail | control independent | blind |
|---|---|---|---|---|---|
| 1 | asks per block, once-per-buffer vs once-per-reservation (2.1) | `watch.rs:702/718`, `:927`, `:1521`, `:1535` | yes, injected dirty page; fold test | NO: injection through the same watch; no control per entry point | per-copy asks (`writes` `:1918`, `ask_more` `:1202`, `ask_also`, `ask_uncovered`), early thread (`:1430`); guarded/view ranges never reach the kernel (0 by construction); `flush id` absent in the default path (`j.flush` bumps only under `ask_by_res`) |
| 2 | guard faults per block, open-page flag (2.2) | `watch.rs:7471`, `:7539`, `:7639`, `:7640`; `faultbook` diagnostics-only | yes, guarded-write vs open-write injection | YES for the open-page control (canary sees what the fault cannot) | bit-state written with NO fault (`guard` `:4601-4606`), the dominant population; faults handled by the titlewrite store-beside branch return before `What::Fault`; canary scoped to graduated regions, so not over this block yet; faultbook 40-frame windows |
| 3 | copy-up bytes/time per block (implied by the job; not in 2.x) | NONE specified; refresh lives at `host.rs:15421` | no | n/a | the refresh population (40.9 of 48.3 MB, 23.4 of 23.7 ms summed thread) is absent; COPY_CENSUS exists and is not consumed |
| 4 | inline small copies and placed, by kind (2.4) | `host.rs:14153-14343`; PREPARING at `:14337` | yes, tiny Copy vs Placed (fold) | no | covers 1 of 6 `PREPARING[0]` sites (`:15421`, `:15726`, `:15817`, `:15890`, `:15912`); gathered Fill bypasses the timer (`gather_fills` -> `continue`); no residual printed |
| 5 | copy-back wait vs move per block (2.3) | `COPY_BACK` `:10581/:11330/:12466`; `COPY_BACK_WAIT` `:10405/:10794` | yes, GPU-RO 0 reads/0 back vs shader-written read piece > 0 | partly: the two populations are real, not injected | one wait per FETCH across several blocks (no per-block rule); the wait span includes the fetch submit; per-piece timers inflate `COPY_BACK[0]`; the `moving = total - wait` subtraction is per landing, not per block |
| 6 | block crosswalk (2.6) | new XMem RVA capture, or base+len match | yes, a known block must join | yes (RVA vs our reservation) | `pieces` is not the reservation map; our own (non-title) allocations are not in `Records.reservations` |
| 7 | 5eb1fc2 row (2.6) | automatic by reservation | no control named | n/a | never tracked means absent or all-zero by construction; no coverage word; `pieces` does not give the reservation base |
| 8 | CPU-read census incl. descriptor reads (2.6) | `readcensus.rs:220`; `host.rs:15992/:16114`; `texture.rs:1590`; descriptor sites | yes, helper removed reads 0 | yes (the helper is the instrument; a raw read is the event) | producer reads pollute unless exempt; `list.rs` ring reads and `draw.rs:4940/:5097` not listed; descriptor tables are in SHADER_HEAPS, not the ring; scope is our code only, not the title's loads |
| 9 | settle/copy-back intersection (2.5) | `relay_wait` `:7079`, `relay_land` span `:10522-10581` | yes, a wait through a landing reports intersection > 0 | n/a (a real interval, not injected) | relay path only; non-relay is sequential (union = sum, correct but must be stated); title-blocked ms and queue growth are C5, not in this spec |
| 10 | removable vs necessary wait (2.5) | consumes ALLOC C0 W2 (`ALLOC-VERSION-WAIT` sec 6) | yes, T13 fold | yes (planted waits) | not in step 1's commit; own-card vs earlier-unrelated derivation depends on per-flight card-done times and the needed-writer identification from ALLOC, not step 1; without C0 the test is a stub |

---

## DOES THE COUNT ANSWER STEPS 2-8

| later step | number it needs | produced by this spec? |
|---|---|---|
| 2 (185 MB direct read) | pool share of asking+guard+compare ms; bus cost probe | asking: partly (P1-1, P1-2); guard TIME: no (faults are events); compare: no; bus cost: no (PB-13, a GPU-side probe) |
| 3 (heap hooks, guard off) | tell cost; canary coverage; guard cost removed | tell cost: no (hooks not built); canary: consumed, not built (P1-8); guard cost: no (P0-1) |
| 4 (5eb1fc2 shared card) | zero CPU reads incl. raw reads; GPU writes | read census: partly (P1-6, P1-7); GPU writes (PB-13): no instrument (declared landings only) |
| 5 (1e1d4db) | per-block refresh copy ms; ask split; quiet/refill | refresh copy: NO (P0-2); ask split: partly (P1-1); quiet/refill: no (P1-10) |
| 6 (copy-back answers) | per-block copy-back wait/move; overlap; removable split | wait/move: spec undefined (P0-3); overlap: yes (2.5); removable: only with ALLOC C0 (P1-8) |
| 7 (textures) | asking population; first-fill vs refill | population: partly (P1-1); refill rate: no (P1-10) |
| 8 (card-side tuning) | ring CPU reads; WC per-draw cost | ring reads: NO until `list.rs` is instrumented (P1-6); WC meter: not step 1 |

---

## THE COPY-BACK DOUBLE-COUNT RESOLUTION (lens 5), JUDGED

The design does the right thing in three respects and one thing wrongly:
- Right: it does not compare the 10 ms to the 8-9 ms across runs; it states the scenes,
  configs and draw counts differ and forbids the transfer.
- Right: it establishes the relay-path concurrency from code (`relay_wait` returns only when
  the line is empty and not settling; `relay_land`'s span is the landing) and correctly says
  the non-relay path counts the wait separately (`LATE_WAITED`/`SUBMISSION_US[1]`). So it does
  NOT assume disjointness; it measures the intersection on one run.
- Right: the union is the correct ceiling, and the removable-vs-necessary split then applies.
- Wrong: "the settle card component ... partly overlaps `COPY_BACK_WAIT`". The relay takes a
  flight only at fence completion (`relay_worker` `:7217`, `landable`), and the fetch runs
  after the take. For one landing they are sequential. This does not change the union rule,
  but the design presents it as established identity and should either derive it per
  occurrence or drop it.
- Missing: the frame cost. The wait is a measured cost, not necessarily frame time. PERF-LAUNCH-1
  (run 230323) records "title hooks saw 0 waits; queue ~20 lists at start and end of each
  wait, never grew", so the submitting thread may not hold the title. SETTLE-COUNT C5 has
  title-blocked ms and queue growth per wait. The design lists the wait total but not the
  critical-path columns; without them a later "prize" from this number can be real cost and
  zero frame gain. Add them to step 1's join list and make them a gate on any claim.

Class of the whole item: I_Lim (measurement), with the removable fraction U_Lim until counted.

---

## WHAT I COULD NOT BREAK

- The frame line's copy-back decomposition and the relay/non-relay asymmetry: verified line by
  line; the design's 2.5 description matches the code, including the relay line's own words.
- The open-page blind spot: real (a write to an open page never faults, `on_write` only runs
  on an access violation), and correctly named.
- The raw-read blindness of the read census: verified at eight descriptor sites; the census
  callers are only the host/texture read paths and tests.
- The canary window correction: the design's 2.7 faithfully restates A-P0-1 (baseline at the
  previous submit/consume, diff at the current submit, net-change limit, our-landing
  attribution) and does not smuggle the old window back in as coverage.
- The `faultbook` diagnostics-only gating: the design labels it correctly at section 1; the
  finding is only that the run/live proof is missing (P1-3).
- The no-behaviour-change posture: every hook named is a read or a counter; I found no counter
  that requires changing a plan, wait, copy or landing to produce its number. The per-block
  copy-back timing does inflate the number it reports (P1-9), but it does not change behaviour.
- The rpart3 classification: I_Lim is right on the evidence given; nothing in this design
  declares an impossibility, and PB-13 remains the only H_Lim. I did not re-open the OP-9 or
  late-write designs; I verified only that step 1 consumes them rather than duplicating them.
- The per-counter must-fail tests themselves: as folds they can fail. The weakness is that
  several test the fold, not the production tag or installation (P1-1, P1-3, P1-8).

---

## WHAT I DID NOT CHECK

- I did not re-refute OP-9, the late-upload CAS, or ALLOC's record semantics; this lens is the
  step-1 counters. Where those designs are consumed, I checked only that the consumption is
  named and that its count stage exists.
- I did not run anything, so no number above is a new measurement. The refresh/ask/copy-back
  figures are quotes from PERF-LAUNCH-1, COPY-CENSUS-1 and GUARD-WRITTEN-1.
- I did not verify the side-branch commits (`max/copy-census a1a8d5095`, `max/settle-count
  68dfdf19d`, `max/back-split 5717ac1cf`, `max/perf-launch 72741de73`) beyond their own notes;
  their line numbers are their notes' and must be re-read in the worktree that builds the
  batch.
- I did not verify the 340 heap hooks or the reference package (THEIRS), per the brief's
  documents-only scope and because step 1 does not build them.
- The launcher log filter (`victory_gpu::host`) was verified in SETTLE-COUNT-1's note, not in
  the rig this count would use; check it per rig before the run.

---

## SMALLEST CHANGES, IN ORDER

1. Add the bit-state "reported written without a fault" population and the six classes to the
   guard counter; print faults, opened faults, open-page faults and bit-state writes side by
   side (P0-1).
2. Consume COPY_CENSUS for per-block refresh copy-up; add its reconciliation check line; print
   the residual against the six `PREPARING[0]` sites (P0-2).
3. Redefine copy-back output at fetch granularity (block set, bytes, fetch span, merge span),
   with a derived per-block option labelled DERIVED and a reconciliation bar (P0-3).
4. Tag the ask population at every caller including `writes`/`ask_more`/`ask_also`/
   `ask_uncovered`/`ask_early`, with an `untagged` lane that must read 0 (P1-1).
5. Label every time column thread-sum or wall, add per-thread max, and never compare a
   thread-sum to a wall budget (P1-2).
6. Make each counter print `installed: yes/no` per run and require one injected event per
   counter in the shipped exe (P1-3).
7. Define the block key chain and the coverage word per row; `not-tracked` zeros print `n/a`
   (P1-4, P1-5).
8. Split the read census into shader-heap and ring, instrument `list.rs` and
   `draw.rs:4940/:5097`, and run consumer-only or print producer and consumer apart (P1-6,
   P1-7).
9. Move the must-fails that need stage 2 into the batch, or make step 1's commit the batch
   (P1-8).
10. Add the critical-path columns (title-blocked ms, queue growth) to the copy-back questions
    and gate any prize on them (P1-9, lens 5).

No behaviour stage is approved. Step 1 remains the first buildable, count only, off
byte-identical, with the P0 changes above answered in the text and each carrying its failing
test before any code.