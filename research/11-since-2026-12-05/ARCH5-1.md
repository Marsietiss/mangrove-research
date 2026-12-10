# ARCH5-1: the copy engine (stages A, B, C)

2026-12-06, ARCH5-1 (Fable 5.2). Branch `max/arch5`, worktree `W\build-arch5`, switch `VICTORY_COPY_ENGINE` (default off).
User directive: keep the copies, make them cheaper; reduce WALL time, not only summed CPU; batch by submission
dependency and memory epoch, never across a title write between two submissions; no new semantics; no dependency on
any zero-copy mechanism.

Labels: MEASURED = read from a run log; CODE = read from the source; GUESS; NOT OBSERVED = no counter sees it today.
Every table has two time columns: summed CPU over all threads, and wall on the path the frame waits for (the
submitting thread).

Sources used: code graph (refresh path, fill path, callers), notes graph (UMA-POSITIVE-2, judged history of
WIDE_FILLS / JOIN_COPIES), kit graph (asked for the read moment of submitted memory: returned nothing usable, so the
contracts CP-A2 / CP-A25 / GX-A6 were used instead), Exa (GPU upload heaps, copy queues, write-combined memory).

## Stage A: attribution

### A1. The three numbers, reproduced (MEASURED)

Run 20261206-064336, exe 641e4078a, FAST, shop pose, 30.7 ms at 5,951 draws. The figures come from the existing
prep-split line (`spreads while preparing` and `any thread by call`); nothing was rebuilt.

| item | summed CPU, ms/frame | wall on the frame path, ms/frame | label |
|---|---|---|---|
| all spread jobs while preparing (260 jobs, 39.7 spreads) | 29.34 (median of the 2nd half 28.17) | 8.26 (median 7.77) | MEASURED |
| asking (refresh_ask: is this copy stale) | 10.74 = 1.27 submitting + 9.27 helpers, 742 calls | inside the 8.26; own share NOT OBSERVED | MEASURED / NOT OBSERVED |
| stale runs (building the run list) | 1.65 = 0.19 + 1.47 | inside the 8.26 | MEASURED |
| take (the bytes) | 2.87 = 0.41 + 2.40 | inside the 8.26 | MEASURED |
| unattributed | 14.08 | inside the 8.26 | MEASURED as a remainder |

The user's 2.9 / 12.4 / 14.1 are these rows (12.4 = asking + stale runs). All of them are summed thread time. The
frame waits for 8.26 ms of wall in the spreads, plus what the submitting thread does itself.

The submitting thread's own stage (MEASURED, medians): preparing 19.84 ms = copies 9.09 + rest 10.79; by stage: sweep
3.60, ask 2.91, steps 2.53, sending 1.68, card 1.60, tail 1.49, front 1.09 (the front and steps figures exclude their
copies; run 110408 shows front +8.6 ms copies, steps +1.5 ms copies). The card sat idle 12.7 ms behind the submitting
thread (run 110408), so the submitting thread's wall is what the frame pays.

### A2. The 10.74 ms of asking, split

| part | summed CPU, ms | wall | label |
|---|---|---|---|
| page guards (protect calls, 572 calls / 9,152 pages per frame in run 094335) | 6.47 total = 0.71 submitting + 5.02 helpers + 0.53 others | NOT OBSERVED | MEASURED |
| of which waiting for the guards' lock (241 takes) | 2.77 | serialises helpers: adds to wall, amount NOT OBSERVED | MEASURED |
| kernel asks made by helpers | 0.64 (others make 5.73 outside refresh) | NOT OBSERVED | MEASURED |
| the rest: journal walk, write-watch read, bookkeeping | about 3.6 to 4.3 | NOT OBSERVED | remainder |

So about 60% of asking is re-arming guards, and close to half of that is waiting on one lock. That is tracking, not
bytes, and it belongs to the records (PHYS-RECORD-1 / PREP-ASK-1); the engine does not touch it. It matters here
because it may be what bounds the front spread's wall (A4).

### A3. The 14.08 ms unattributed, named

| candidate | summed CPU, ms | wall | label |
|---|---|---|---|
| texture refresh jobs in the front spread | 3.9 (1.4 on the asking thread); 4.0 in run 110408 | inside the front spread | figure MEASURED (own line); that these jobs sit inside the spread total is CODE |
| fill jobs (13.9k fills/frame, about 219 parts/frame over the helpers) | NOT OBSERVED: no timer covers `Batch::fill` jobs | at most about 1.5 (the steps' "+copies") | CODE that they are spread jobs; time NOT OBSERVED |
| update overhead outside the three timers (locks, lookups, landing checks, chunk "nothing new" tests) | NOT OBSERVED | NOT OBSERVED | CODE |
| page faults taken inside jobs (251 faults, 5.96 ms, booked to "others") | part of it may land in job time | NOT OBSERVED | GUESS |

Verdict: 3.9 ms is named with a measured figure. The remaining about 10.2 ms is **NOT OBSERVED** by today's
counters: the reason is that the prep-split timers sit around three calls inside `Shadow::update`, while the spread
total times whole jobs, and fill jobs have no timer at all. `VICTORY_COPY_ENGINE=count` closes this: it times every
job whole, by kind (fill, span refresh, texture refresh), so jobs by kind must sum to the spread total, and the
difference between a kind's job time and its inner timers is that kind's overhead.

### A4. Wall: what the frame waits for

| item | wall, ms/frame | label |
|---|---|---|
| front refresh spread (span chunks of 32 + texture groups) | about 8.3 to 8.7 | MEASURED (front "+copies") |
| fills, all tables of a frame | at most about 1.5 | MEASURED upper bound (steps "+copies" holds other copies too) |
| what bounds the front spread: its longest job, the guards' lock, or CPU supply | NOT OBSERVED | the count line prints the longest job and the spreading thread's own job time per spread |

### A5. Distribution (run 094335, COST COUNT line, MEASURED)

15,730 transfers per frame, 40.0 MB: 4,586 of 256 B or less, 10,542 up to 4 KiB, 564 up to 64 KiB, 38 larger.
877 refreshes take 31.0 MB; the rest, about 14.8k transfers and 9 MB, are fills (title memory into list upload
memory). Bytes move at about 10 GB/s already (2.87 ms for about 30 MB; user-space `rep movsb`, CODE), so the fills
are a per-transfer-overhead population and the refreshes are a tracking population.

What the count line adds per frame, and what it does not:

| question | counter in the `COPY ENGINE` line | state |
|---|---|---|
| size buckets of fills | `by size [le64, le256, le1k, le4k, larger]` | built |
| adjacent (coalescable) | exact continuations; pairs with an equal gap of 256 B or less on both sides (counted only) | built |
| would sorting by source help | runs if sorted by source (1 table in 8 sampled) | built, count only |
| repeats | fills with a (source, bytes) seen before in their table (1 in 8 sampled) | built |
| ask site | refreshes by place: front, ahead, flush | built |
| destination kind | refreshes by the copy's kind: card side, window, mapped buffer copy | built |
| submitting thread or helpers | spreads: wall, the spreading thread's own jobs, longest job; jobs by kind | built |
| what the submitting thread waits for | wall minus own jobs per spread; longest job against wall | built |
| destinations allocated or reused | none | NOT BUILT (owed; needs a hook in the upload pool) |
| overlapping transfers across tables | none | NOT BUILT (needs the physical record: PHYS-RECORD-1) |

Accounting rule of the line: fills = joined + alone in a run + refused (by reason); `unaccounted` is printed and must
be 0. The positive control is the shipping configuration itself: with the engine off every fill is refused with the
reason "engine off", so the sum is exercised in every run.

Cost of counting: clocks are read per job and per spread (hundreds per frame), never per fill; fill statistics are
integer adds, and the sort / repeat statistics run on 1 table in 8.

## Stage B: design

### B1. The batch class (the snapshot rule)

A batch is **one `Batch::fill()` table**: the fills one submission gathered since the last step of ours that wrote
title memory those fills read, or ran title-visible code. The existing code already flushes the table at exactly
those points and at the submission's end. The engine keeps nothing across tables. So the class key is
(submission, flush point within it); a title write between two submissions cannot fall inside a batch, because the
first submission's table was executed before the submit call returned to the title.

- CP-A25 (kept): bytes written before the submit call are what the submission reads. Every fill of a table completes
  before `Batch::fill()` returns, engine or not. Nothing trails.
- CP-A2 (read moment SILENT): not used. The engine reads at the same moment the old path reads; it claims no later
  moment.
- GX-A6 (completion order SILENT): not used. Runs are built in list order and never reordered; two fills are joined
  only when the second continues the first exactly on both sides and source and destination ranges do not overlap,
  so a joined run writes the same bytes the two fills write, in any order of execution.
- WT-A19 / MEM: the engine adds no wait, no guard and no title-visible state.
- Stricter than the contract: we do not use the CP-A2 freedom at all. Deferring fills past the submit call is a
  different design with its own sign-off; it is not in this engine.

Must complete before the submit call returns: all fills (they copy title memory that the title may rewrite the
moment the call returns). May trail: nothing in step 1. Candidates for a later step, each needing its own proof: card
side copies from upload memory we own (the source is ours, not the title's).

### B2. Violation detector

`VICTORY_COPY_ENGINE=check`: for 1 table in 16 (1 MiB or less) the destination bytes the old path would produce are
computed from the sources before the engine runs and compared after. Verdicts: Same, Moved (the source changed under
the check: not judged), Different (logged, counted). Positive control in every checked table: one byte is flipped in
a copy and the comparison must report it (`planted` must equal `caught`). Unit tests carry the must-fail cases: a
join rule that looks only at sources, a join that ignores overlap, and a table that spans two submissions with a
title write between them (the check returns Different).

### B3. Route table per population

| population | per frame | today: summed CPU / wall | with the engine: summed CPU / wall | label |
|---|---|---|---|---|
| fills (title memory to list upload memory) | about 14.8k, 9 MB | NOT OBSERVED / at most about 1.5 ms | fewer copy calls and landing checks, parts balanced by bytes, small tables inline: wall -0.2 to -0.8 ms | GUESS until the `ab` arm |
| span refreshes (front spread) | 877, 31 MB | about 24 ms incl. tracking / about 8.3 to 8.7 ms | step 2, chosen by the count line (B5) | NOT OBSERVED |
| texture refreshes | groups in the front spread | 3.9 ms / inside the front spread | step 2 together with spans | MEASURED / GUESS |
| list copies (`Step::Copy`) | 6 | negligible | none (JOIN_COPIES exists, joins 0) | MEASURED |

### B4. The six techniques, here

| technique | present already | what it can save here | order |
|---|---|---|---|
| coalesced copy ranges | stale runs inside one refresh; JOIN_COPIES for list copies | fills: one call per run instead of per fill (step 1, built) | 1 |
| pipelined preparation | refresh ahead, heap twin sync ahead (10.4 per frame in 3.94 ms) | the front spread's wall: the largest wall item | 2 |
| persistent upload buffers | upload pool, mapped cache (CODE) | unknown until allocated-or-reused is counted (owed) | 3 |
| GPU upload heaps | heap twin (opens on the 5080); ARCH-2 measured +5 to +8 ms with it on | none for the engine as such; a destination choice per population | 4, not ours |
| asynchronous DMA, copy queues | no | none now: our frame-path transfers are CPU copies, and the card idles 12.7 ms behind the submitting thread | 5 |
| SIMD / tuned memcpy | user-space `rep movsb` at about 10 GB/s | a fraction of 2.87 ms summed; wall about 0.3 ms at best (GUESS) | 6 |

D3D12 facts (Exa; untrusted until tested here):
- GPU upload heap memory is write-combined and uncached, like upload heaps, but the CPU write crosses the bus. Writes
  must be sequential (a plain memcpy from normal memory); strided or random writes are much slower than on an upload
  heap; reading it back is far slower still. Consequence: a joined run (one forward memcpy) is the right shape for
  such a destination; the check mode must never read a write-combined destination (today the checked destinations
  are list upload memory; if they are write-combined the check's read is slow but correct, and it runs on 1 table in
  16 only in the check arm).
- A copy queue is tuned for bus throughput; card-to-card copies may be slower there than on the direct queue, and a
  resource crossing between the copy class and the direct / compute class must pass through the common state with a
  fence before the other queue reads. Consequence: moving our card side copies to a copy queue adds a fence wait on
  the frame path. I_Lim (cost), not H_Lim.
- Creation needs the support bit (options 16) and resizable BAR on a discrete card; over budget it falls back to
  system memory.

### B5. Step 2 (not built): the front spread

Decision from the count line, in one run:
- longest job close to the spread's wall: split or reorder the long jobs (largest first, by bytes and guard count,
  not 32 spans per chunk);
- wall far above the longest job and the guards' lock waits high: one guards decision per spread (collect ranges in
  the jobs, re-arm once, sorted) instead of one lock take per update: this is the records' work, to be agreed with
  PHYS-RECORD-1 / PREP-ASK-1;
- the spreading thread's own jobs close to the wall: the helpers are short of CPU; fewer, larger parts.

### B6. Limits

- Gap joins (two fills separated by an equal small gap on both sides): counted, not built. I_Lim: we have not shown
  who owns the padding bytes in the destination.
- Sorting fills by source: counted, not built. I_Lim: order is kept so that GX-A6 is not relied on.
- Joins across tables or submissions: not built by rule (B1), not by a hardware limit. I_Lim by design; U_Lim whether
  any exist that would be legal (needs the physical record).
- The kernel copy path (`VICTORY_SAFE_COPY=0`), hot guards and copy statistics refuse the engine per table (I_Lim).

## Stage C: prototype (step 1, the fill engine)

`crates/victory-gpu/src/copyengine.rs` plus hooks in `host.rs` (`Batch::fill`, `Batch::update`, `refresh_front`,
`refresh_ahead`, `flush_all`, the frame line), `shadow.rs` (`engine_kind`), `lib.rs`.

| `VICTORY_COPY_ENGINE` | effect |
|---|---|
| unset or `0` | nothing; the old paths run; no line |
| `count` | counters and whole-job clocks only; copies unchanged |
| `fills` | fill tables are executed as joined runs; counters on |
| `check` | `fills` plus the byte-exact check with its planted control |
| `ab` | the engine turns on and off every 8 frame lines in one launch; the line prints both halves |

A run must read, from the `COPY ENGINE` line:
1. `ADMISSION ... unaccounted` = 0.0 on every line; the refusal reasons.
2. `count` arm (with `VICTORY_PREP_SPLIT=1`): jobs by kind against the prep-split spread total (splits the 14.08);
   spreads' wall, own jobs, longest job (answers B5); joined share and runs per table.
3. `ab` arm: frame ms and fills' wall for engine off and engine on, same launch, same pose. Judged on these two
   pairs, not on summed CPU.
4. `check` arm: `Different` = 0, `planted` = `caught`, `Moved` small.

Expected: fills' wall -0.2 to -0.8 ms/frame, frame time the same or less by that amount (GUESS). Launch-to-launch
noise is about 2 ms, which is why the comparison is inside one launch.

## Not verified

- No game run: every "with the engine" figure is a GUESS; the share of fills that join is unknown.
- The roughly 10.2 ms remainder of the unattributed part is NOT OBSERVED until a `count` run.
- What bounds the front spread's wall: NOT OBSERVED.
- Allocated-or-reused destinations and cross-table overlap: not counted.
- Whether list upload memory is write-combined on this card: not checked.
- The D3D12 facts above come from public pages, not from our own tests.
