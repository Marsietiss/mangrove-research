# DESC-TABLE-REFUTE-B-1: cost, evidence, and whether the tests can fail

Independent refute, lens (b). Author not seen working; no code, no cargo, no game, no run, no
worktree edit, no network write, no subagents. Documents only.

Target: `W\DESC-TABLE-HOOK-DESIGN-1.md` (841 lines, baseline `build-l5-pb14` at `8c2ad1e`,
base `9207eb3`). Every `file:line` below was re-read in that worktree.

Read for this refute: `PROJECT.md`, `CLAUDE.md`, `AGENTS.md`, `CONDUCTOR.md`, the
`MAX-MORNING.md` top, the `WORKBOARD.md` tail, `build-l5-pb14\docs\zero-copy-graveyard.md`
(G-1, G-6), `PERF-LAUNCH-1.md`, `SETTLE-COMPARE-COZ-1.md`,
`build-zc-public\docs\HOW-WE-MEASURE.md`, `DESC-SITES-1.md`, `DESC-SITES-REFUTE-B.md`,
`SUBMIT-DESCRIPTOR-DESIGN-1.md`, `SUBMIT-DESCRIPTOR-REFUTE-B.md`, `ZEROCOPY-COMPARE-1.md`,
and the log and `env.txt` of run 20261202-190231.

graphify-notes and graphify-code: not queried. This is a cost/evidence review of one
document; the candidate questions are answered from the baseline code and the measured log,
and the graph snapshots are of other trees. The kit graph: not walked, no console promise
changes a cost here, the contract ids are already cited by the design. Exa: not used, no
external fact decides a local ms question. Said per source.

Labels: CODE, MEASURED, THEIRS, GUESS. Limitation labels H_Lim / I_Lim / U_Lim. No
impossibility is declared anywhere in this note; every DO-NOT or PARK is cost or evidence.

---

## Verdict

**BUILD THE COUNT ONLY, and only after P0-1 to P0-5 change the counter spec. As written the
count can pass its own go bar on work that is already banked, and its two most important
numbers (the measured table-fill cost and the descriptor read census) are either not quoted
or structurally blind.**

Why not "build with changes": nothing in the live-cache stage (stamp, builder hook,
cross-list cache) is justified by today's numbers, and the design itself says count only.
Why not "do not build": the diagnosis D1-D4 is correct in code, the fail-closed posture is
right, and one shop count is cheap enough to falsify the residual. But the count must be
able to fail, and today it cannot on its headline bar.

The strongest finding is not a correctness hole. It is that the lever's genuinely new
population is small and the design's bar cannot see the difference. Details P0-1 and P0-2.

---

## What I checked in the baseline (all CODE unless labelled)

Verified as cited: `draw.rs:2436` (`State::tables` per stage), `:2438`
(`lap.part(part::TABLES)`), `:4923` `table_entry`, `:4991` `tables`, `:5106` reader key,
`:5113` `known.epoch == list.epoch()`, `:4944` `same_known(list.epoch(), key)`, `:816`
`fresh_tables`, `:970` and `:1603-1617` clear per list, `:2108` `heap_of`, `:4927-4931` handle
to heap index, `:5067-5074` root constants for `selected`, `:5093-5104` whole-table
`RecordHash`, `:5187` whole-span loop, `:1581-1587`/`:957-970` `tables_done` releases the
dynamic slots and clears `fresh_tables`; `descriptor.rs:1528-1538` `view_at` (ordinary kind
gated on `*current == generation`), `:1542` `record_at`, `:1552` `view`;
`descriptor/host.rs:4119` `mirror`, `:4135-4138` the lock-free `quick` check, `:4144` the
slot lock and re-read, `:5674-5676` `quick_mirror` default on; `host.rs:12985-12991`
`changed_something`/`epoch`; `queue/behind.rs:730-732` `settle` calls `Recording::wait`,
`:750` `wait_until`, `:759` `done`; `callhook.rs:142,164,182,281,297,309`; `ringhook.rs:29-33`;
`readcensus.rs:220` `record` and its call sites; `prepsplit.rs:199-207,330,549,782`;
`perf.rs:1817`; `l0_span.rs` exists with `cfg(verus)`.

Citations that are wrong or misleading, all P2 unless they carry a finding:
- `prepsplit.rs:665` is `take()`, not the print. The per-draw parts line, including `tables`,
  is printed at `:782` and only when `t.prep_level >= 2` (`:781`).
- `thin.rs:322/325` is the `VICTORY_THIN_THREADS` parse, not a per-thread counter. The thin
  line (`thin.rs:378`) prints one all-thread sum and has no max and no mean per thread.
- The design says "the ring-backed descriptor memory" (section 1.1) and "the ring is GPU-RO"
  (S7). Descriptor tables live in the title's shader-visible heaps, registered in
  `SHADER_HEAPS` (`descriptor.rs:132`, `mirror` at `:137`, registration at `:917` and
  `:1901`). Run 190231 measures that heap span at 925.7 MiB; the L0 ring is 27 MiB. They are
  different memory. This matters for P0-4.

---

## P0 findings

### P0-1 (double count, the G-1/G-6 trap): the go bar counts reuse that two existing memos already serve

The design is honest in prose that `fresh_tables` and `table_same` exist, but its counters do
not separate banked reuse from new reuse, and its headline bar is a share of total binds.

CODE, the banked mechanisms:
1. `table_same` (`draw.rs:222-263, 4938-4951`): a per-thread vector keyed on
   `(handle, heap ptr, kind, record [u64;4], TESTED_DEPTH)`, validated by list epoch, up to 256
   entries per list. On a hit the entry returns before `mirror` and before any make.
2. `fresh_tables` (`draw.rs:5107-5156`): a per-list table memo keyed on `(table VA, n, content
   hash)`, returning the dynamic slot already made. It survives repeated binds in the list at
   the same epoch.
3. `quick` (`descriptor/host.rs:4135-4138`) is a third one the design does not mention: a
   per-heap, per-slot memo of the host descriptor keyed on `(generation << 32) | index`, on by
   default (`quick_mirror`, `:5674`), revalidated by `view_at(i, generation)`. It is ALREADY a
   cross-list, generation-validated reuse of the made descriptor. Most mirror asks hit it (the
   comment at `:4130-4134` says most of the asks).

MEASURED, run 190231, one-second lines: "table entries not made afresh per frame: 53,780,
51,218 of them left as they were (table_same)" (and 51,395/53,888, 51,502/54,016,
51,164/53,658 on adjacent seconds). That is 95.2 to 95.5 percent of direct entry binds
already served by the within-list memo. The design's `pure_reuse` (section 1.3) is defined as
"content, view generations, reader, epoch and CBV data all unchanged", which is satisfied by
exactly those 51k binds. So the bar `pure_reuse / total binds >= 0.5` is met before the
cross-list cache exists.

Sequence that shows the trap: build the counter as written; run the count; read
`pure_reuse = 0.95`; meet bar (i); `tables` lap reads some positive number because it includes
the banked memo's own lookup cost; bar (ii) can be called "material"; build a cross-list cache;
A/B shows no frame delta; the reason is that the population was already served.
That is G-1 (a win already banked by the substrate) and G-6 ("table reuse ... already
present/on; porting them again credits the same win twice") in a new dress.

Quantifying the genuinely new population, from the same line (GUESS on the split, MEASURED on
the total): at most 2,562 of 53,780 entry binds a frame are not served within a list, i.e.
4.8 percent, before subtracting the ones `quick` serves after the record read. For the
fresh-table path the make is 0.64 to 0.68 ms a frame in 7,053 to 7,168 driver calls (see
P0-2), and it CANNOT move to a cross-list cache because the dynamic slots are allocated per
list and given back at `tables_done` (`draw.rs:957-970`, `release_dynamic`). So the cross-list
value is the record read plus the hash plus the resolve, not the make. My upper bound for that
whole residual is about 0.5 to 0.8 ms all-thread (hash 0.1 to 0.5, record read and vector
scan 0.1 to 0.3), under 0.1 ms per thread. Label: U_Lim until the count, but the bound is
arithmetic on measured counts, not a guess about the mechanism.

Smallest fix: split `pure_reuse` into three fields, `reuse_same_list` (banked by
`fresh_tables`/`table_same`), `reuse_cross_list` (new), and `reuse_quick` (banked by
`quick`), and put the go bar on `reuse_cross_list` only, as a share of total binds. Report
53,780 and 51,218 on the same line as the baseline to subtract. Without this split the count
cannot answer the only question it exists for. I_Lim (measurement design).

### P0-2 (evidence): the measured cost of the target work is already printed, is 0.66 ms, and the design never quotes it

The board told the designer to read this first (WORKBOARD 23:18): "its time would show in the
frame line's 'descriptor copies per frame: table fills ... ms' - read that first; a builder
hook only pays on the frame if that time sits on the submitting thread."

MEASURED, run 190231, per frame: "table fills 0.66 ms in 7053 calls of 54267, others 0.36 ms
in 27492 calls" (0.64 to 0.68 ms over the seconds read). The descriptor heap sync beside it:
"4.87 ms (0.79 ms waited for); ... 1.78 ms asking, 0.69 reading and comparing, 1.56 making",
4.7 to 4.9 ms thread and 0.63 to 0.89 ms waited (DESC-SITES-REFUTE-B measured the same line
the same way). The thin translation total is 121.5 to 123.9 ms all-thread, about 15.2 ms per
thread over 8.

So the one measured term for the work this design targets is 0.66 ms a frame, below the
design's ~1.2 ms bar and below the 0.4 to 1.2 ms range it quotes as the noise floor. The
descriptor heap sync on its own line is
4.7 to 4.9 ms thread and 0.63 to 0.89 ms waited; the two lines are separate counters at
separate call sites, so do not add them without checking for overlap, but together they bound
the whole descriptor area at roughly 5.5 ms thread at most. The design's section 8.1 says the
population "is pure_reuse (M2/M4); the ms is the tables-stage share of that population (M1)"
and never puts a number on the page that the reader can compare with a bar. The design's
U1 says the tables share is unmeasured; true for the lap, false for the fills.

Sequence: the go bar says "the tables-stage ms/frame is a material share of the POOL". If the
tables lap reads 2 ms of a 122 ms pool, that is 1.6 percent; the word "material" is never
defined, so the bar can be declared met. The frame can still be flat, and the design's own
K2 already predicts that.

Smallest fix: put "table fills 0.66 ms; descriptor heap sync 4.7 to 4.9 ms thread, 0.63 to 0.89
ms waited (run 190231)" in section 0 and section 8.1, and replace "material" with two
numbers: tables lap at least 2.0 ms all-thread AND the lane's own descriptor CPU at least
0.5 ms in the same launch (or a frame sensitivity delta, see P0-5). Below 2.0 ms, do not
build the live cache; the count is then only for the record. Label: MEASURED, I_Lim on the
bar.

### P0-3 (attribution): the lane does not translate tables, so "the prize is on the LANE" is a hypothesis, not a measurement

The design's claim 3 and section 8.1 say the prize is on the lane. The code says the lane is
the bottleneck but table translation is not on it.

CODE: with the lane on, the title's Execute pushes recordings and returns
(`queue.rs:588-591`). The lane thread's per-submission work is `entry.what.go(forced)`
(`queue/behind.rs:497`), wrapped by `preparing_put_at` (`:495`), after it has settled on the
recordings (`:730-732`). The table translation itself runs in `State::tables` on the threads
of `VICTORY_THIN` (`draw.rs:4991`, called from `:2436`; thin line `thin.rs:378`).

MEASURED, run 190231: lane "worked 39.3 ms" (37.7 to 41.3 over the seconds read); "the
submitting thread stood waiting for the card 10.3 ms"; card "about 59% busy by this count";
thin "42,337 in 123.9 ms (all threads)" over 8 threads, about 15.5 ms each; title "waited 0.0
ms for room ..., 19.2 ms at presents"; frame 39.7 ms (21.9 preparing, 10.3 on the GPU, 4.6
copying back, 5,537 draws).

So the lane's 39.3 ms is about 29 ms of its own serial work plus 10.3 ms of card wait. The
pool's 15.5 ms per thread is not the gate unless one thread's tail gates a Recording the lane
waits on, and that is exactly what M1's per-thread max and the lane's recording wait would
show (they do not exist today, see P1-1 and P1-2). Cutting 0.66 ms of table fills spread over
8 threads removes about 0.08 ms from any one thread. A lane whose critical path is its own
`go` and the card does not shorten.

Sequence: build the stamp and cache; the pool's table ms drops; the lane's recording wait does
not move; the frame does not move. The design's own K2. The design text hedges this in
section 0.3 and 8.1, but the sections 0.3 and 8.1 sentence "THE PRIZE IS ON THE LANE" is still
read as a finding, and the brief repeats it as MEASURED. It is not: the lane is MEASURED busy,
the table share of the lane is U_Lim.

Smallest fix: say "the lane is the near-saturated thread; table translation runs on the 8 thin
threads, so the prize is the lane's wait on recordings attributable to table work, which is
unmeasured". Add the lane's own `go` CPU and recording wait to M1 (section 3.2 already asks for
the split; make it a gating number). Label: CODE plus MEASURED context, U_Lim on the prize.

### P0-4 (blind counter): M5 cannot see the descriptor reads it is meant to count, and watches the wrong memory

CODE: `readcensus::record` is called from the host read entry points only (`host.rs:15992`,
`:16114`) and from tests. The descriptor table reads are raw pointer reads that never call it:
`draw.rs:4940` (`[u64; 4]` record), `draw.rs:5097` (the whole-table hash loop, `[u32; 3]` per
entry), `descriptor.rs:1547`, `:1557`, `:1567` (`view`, `record_at`, `view_at`). So a census
count of "descriptor translation consumer reads" is zero on every build, before and after the
hook.

Second blindness: the design says "filter to the ring reservation". Descriptor tables are in
the title's shader heaps (`SHADER_HEAPS`, `descriptor.rs:132`; run 190231 asks about a 925.7
MiB heap span), not in the 27 MiB L0 ring. Filtering to the ring excludes them by
construction.

Consequence: M5 reports zero descriptor reads and the design reads that as "descriptor
translation is not the last substantial consumer reader", or as "nothing remains", when the
census never saw the reads at all. That is the missing-pace-line lesson (a zero without a
control is UNKNOWN) applied to the deciding number of section 8.3.

Sequence: run the census; line shows consumer reads only from constants/lists/textures; the
descriptor reads are absent; section 8.3 is declared clean; the ring is placed in card memory;
the 925 MiB heap is still read on the CPU, unchanged, and the GPU-local premise was never
about this heap.

Smallest fix: instrument the descriptor read sites (`draw.rs:4940, 5097`,
`descriptor.rs:1547, 1557, 1567`) with `readcensus::record` under the census switch, and
report two separate censuses: the shader-heap reads (the descriptor question) and the ring
reads (the placement question). `census_live` must mark a descriptor page in the shader-heap
reservation, not the ring. Label: I_Lim (measurement design).

### P0-5 (evidence): the gating bar needs a number that only exists after building the cache

Bar (ii) is "the tables-stage ms/frame is a material share of the POOL, AND the lane's wait on
recordings (or the lane's own descriptor CPU) moves with it, OR Coz/intervene shows a causal
frame delta >= ~1.2 ms". The "lane wait moves with it" and the causal delta are properties of
the built cache, not of the count. Coz cannot stand in: `VICTORY_COZ` and `coz.rs` are absent
from `build-l5-pb14` (the port lives on `max/coz` / `max/settle-count`), and
SETTLE-COMPARE-COZ-1 records that "the submitting thread is not a pause point", so the lane's
table-adjacent wait is outside Coz's pause set even after a merge. The "desc" region that
exists is the heap-sync loop, not `State::tables`.

So stage 1 as specified cannot settle the bar it is gated by. It can only report the pool
share and hope.

Smallest fix: add a count-arm sensitivity control that needs no cache: a diagnostic switch
that adds a fixed delay per table bind or per fresh-table hash (for example 2 us and 5 us per
call, two phases), and read the frame/lane delta. If the frame does not grow when table work
grows by 10 to 40 ms all-thread, the lever is off the critical path (I_Lim) and no cache can
help. If it grows, the count has a measured sensitivity and bar (ii) becomes answerable. Also
state which noise floor applies: same-launch live flips resolve 0.4 to 0.8 ms, launch to
launch is about 3 ms (PERF-LAUNCH-1: 43.0 to 43.6 vs 40.5 on the same switch set, "inside
launch-to-launch variance (~3 ms)"). A 1.2 ms bar is only valid inside one launch.

---

## P1 findings

### P1-1 (can-fail): M1's source is not in the arm and is a separate instrument with its own cost

`lap.part(part::TABLES)` records only when the prep-split level is on (`prepsplit.rs:252-275`,
`Lap::begin_at` with `level != 0`), and the per-draw `tables` field prints only at level 2
(`:781-787`). Run 190231 has `prep_split=0` in its live switch line and no `VICTORY_PREP_SPLIT`
in `env.txt`. Level 2 reads the clock once per draw part, about 7 reads per draw, 5,537 draws,
so roughly 39,000 clock reads a frame; the line itself prints the cost as `clock_ns`. That
cost lands on the recording threads and is not covered by the design's "+0.5 ms count
overhead" bar, which is about `VICTORY_DESC_TABLE_COUNT`. The paired off arm would then be a
different instrument.

Smallest fix: measure the tables lap with one dedicated atomic pair (start/end around
`State::tables`) behind `VICTORY_DESC_TABLE_COUNT`, not with `PREP_SPLIT=2`; or run
`PREP_SPLIT=2` in both arms and count its delta separately. Name the clock-read cost in the
same line. I_Lim.

### P1-2 (can-fail): the per-thread max and mean M1 asks for do not exist

`thin.rs:322-325` starts 8 threads; the line (`:378`) prints one sum. There is no per-thread
time array. M1's "per-thread max and mean in the 8-thread pool" is new code, not a reuse, and
the max is the number that decides whether the lane's wait is gated by one thread's tail.
Smallest fix: add a per-thread `[AtomicU64; 32]` of table ms (and of whole list translation),
printed as max/mean/argmax, behind the count switch. I_Lim.

### P1-3 (evidence): builder coverage is not a stage-1 metric, so the bar can pass with a low covered share

The design says an un-stamped table is a miss (fail closed) and that the builder is only
partially identified (9 byte-verified windows plus one per-pass writer; HEAP_HOOKS 340 are not
in this baseline, confirmed: no `HEAP_HOOKS` under `build-l5-pb14\crates`). It then puts no
coverage number in M1 to M5 or in the go bar. `pure_reuse` measures the POPULATION, not the
population whose writers are all byte-verified. DESC-SITES-1 measured that six stores alone
leave 150 to 300 records a frame on 16 of about 290 pages unattributed (THEIRS), so coverage
is per page and per range, not global.

Sequence: count says pure_reuse 0.9; stage 2 discovers only 20 percent of table ranges have a
fully hooked writer set; the cache serves 20 percent; no frame delta.

Smallest fix: add M6 `stampable share of cross-list reuse`, computed from the read-to-writer
census (section 4.3) plus the exact-byte windows: for each table range, are all writers
byte-verified-hookable? Go only if M6 >= 0.8 of the cross-list reuse. I_Lim.

### P1-4 (bar definition): `dep_context` is a miss, not an invalidation, and the bar mixes them

Section 5.2 S8 says a reader or root-constant change is "a cache miss (re-translate), not a
stale serve. This is not a correctness hazard; it is a prize reduction." Bar (iii) then says
"`dep_viewgen` + `dep_context` are small enough that the full-tuple cache invalidates rarely".
A context change does not invalidate any entry; it just does not hit for that reader. Summing
them makes the bar sensitive to the number of distinct readers, which is large (each list has
a new plan pointer and reader key), so bar (iii) can fail for a reason that costs nothing, and
can hide real invalidation behind a low-context scene.

Smallest fix: bar (iii) counts only invalidation events that destroy or re-key an entry:
content-generation moves (S1), stamp moves on an unhooked writer (C10), alias writes (S3),
ring or heap reuse (S6), GPU landings (S7). Report `dep_context` separately as misses. I_Lim.

### P1-5 (evidence): `dep_cbv` is not measurable "via the existing deferred-constant path"

The design says the CBV data change is "counted via the existing deferred-constant path, not a
new read". The submit path copies the constants (`draw.rs:5258-5272`), but it does not keep a
previous copy or a hash to compare against the last bind, so "changed since the last bind"
needs a new per-address hash and a map. Hashing the copied bytes is cheaper than a second
read, but it is still new work in the copy path, and the copy path is 10.2 ms of the frame
already.

Smallest fix: hash the CBV bytes during the existing copy (incremental, no second read),
keep a small per-address last-hash map, and count field `dep_cbv` plus the hash cost. State
that the map is the same size class as the cache. I_Lim.

### P1-6 (mechanism gap): S4's "completion stamp on the builder's return" needs a single builder

The design says the builder is "the guest function (or set)" (section 4.2) and S4 detects an
incremental build by stamping a generation "only when the builder's write window completes
(the return catch, `after_stub`)" (section 5.2). With a set of writers and no single entry and
return, there is no completion edge, so "a bind before completion re-reads" has no flag to
test. The whole-span hash (`draw.rs:5187`) protects the fresh-table path, but `table_entry`
hashes one 32-byte record (`:4940`), not the span, so a partial table in the non-fresh path is
not detected by the hash.

Smallest fix: either identify one builder function with a verified entry and return (then S4
works), or define completion per range as "no write to the range since the bind's begin", with
a per-range last-write stamp read at bind; if neither, drop the serve for ranges built by more
than one writer and say so. I_Lim / U_Lim.

### P1-7 (can-fail): C11 has no positive mechanism in the cached path

The existing check-then-protect guard is `host.mirror`: it re-reads the record under
`self.made.lock(index)` (`descriptor/host.rs:4144-4163`) exactly because the quick path may
have read an older record. A cached bind would skip `mirror` entirely, and the design's
validation (content hash at `draw.rs:5093` and the record reads at `:4940, 5097`) is done
with no slot lock. So "the bind must validate the generation UNDER the same lock/order that
makes the record read consistent" describes an obligation the design does not say how to meet,
and the existing mechanism it cites (`:4153-4163`) is inside the function the cache bypasses.

Smallest fix: name the lock: the cache validation takes `self.made.lock(index)` (or the
heap's slot-stripe lock) before reading the record and validating, for every served bind. If
that lock is too expensive, the cache cannot serve the non-fresh path; say so and restrict the
cache to the fresh-table path where the whole-span hash is the check. I_Lim.

### P1-8 (instrument): Coz is absent, and the lane is not a pause point

`coz.rs` and `VICTORY_COZ` are not in `build-l5-pb14`. SETTLE-COMPARE-COZ-1 lists the pause
points (`sender`, `relay_worker`, `late_helper`, `card_clock`, `descriptor loop tops`) and
says "the submitting thread is not a pause point". The design's section 3.2 makes Coz one of
the deciding instruments. It cannot attribute the lane or `State::tables`.

Smallest fix: drop Coz from the go path; use the P0-5 sensitivity control plus the per-thread
timers (P1-1, P1-2). If Coz is kept, merge it explicitly and label the residual. I_Lim.

### P1-9 (label): the contributor's figure is stated in two units

The design uses "12-16 ms" at lines 69 and 835 and "12-16 us" at 209, 524 and 762. The
difference is about 7,000 binds. The brief says it is labelled GUESS/illustrative throughout;
it is labelled THEIRS at 209 and 524 and GUESS at 69 and 835. One unit, one label, everywhere.
I_Lim (wording), but a reader sizing the prize from line 69 gets a 1,000x error.

### P1-10 (evidence): run 190231 is a diagnostics count build, not the design's baseline, and is not matched draws

The log header says `emulator 0f59631f1 (max/count-launch)`; `env.txt` names
`victory-t-countlaunch-shop.exe` and sets `VICTORY_PACE_COUNT=1`, `VICTORY_L0_RING_COUNT=1`,
`VICTORY_GPU_RO_LEAVES=1`, plus throttle phases. The design's baseline is `build-l5-pb14` at
`8c2ad1e`, a different tree. Our own rule (`HOW-WE-MEASURE.md`, "Counters before code"):
"Diagnostics counters can slow the exe; their frame times are not used for perf verdicts."
Draws across the phases are 5,400 to 5,537, not matched.

The lane/pool ratio is structural and probably survives; the 39.7 ms frame and the 12-16 ms
attribution do not. Smallest fix: label 190231 as a diagnostics arm, quote only ratios from
it, and re-read the lane split on the count run itself (same exe, both arms). I_Lim.

### P1-11 (mechanism cost): the cache value cannot carry host slot indices across lists

The design's cache value includes "the pre-made host descriptor slot indices (where the host
heap slot is still valid)". Fresh-table slots are dynamic, allocated per list
(`alloc_dynamic`, `draw.rs:930-945`), released at `tables_done` (`:957-970`,
`release_dynamic`), and `fresh_tables` is cleared with them. A cross-list serve therefore
cannot reuse the slot; it must allocate and re-copy, which is the 0.66 ms table-fill cost and
is not saved. The same is true of the `root_srv_slots`/`root_uav_slots` per list.

Smallest fix: state the cross-list value as the resolved view tuple plus span plus record hash,
explicitly excluding the make; add the re-make cost to the estimate; correct section 5.1.
I_Lim.

### P1-12 (a cheaper first experiment the design misses)

`same_known` is a linear scan over a per-thread vector capped at 256 (`draw.rs:226-248`), and
`table_entry` runs it on 53,780 entries a frame. At an average scan near half the cap that is
about 6.9 million 5-tuple comparisons a frame across 8 threads. That cost is inside the tables
lap (M1) and is exactly the kind of thing a hash set removes in one commit, with no builder
hook, no stamp, and no coverage question. The design's own U8 asks whether the cross-list cache
beats the within-list memo; this is the within-list memo's own cost, and it may be the cheaper
lever.

Smallest fix: give M1 a split `tables_same_lookup` versus `tables_make`; if the lookup
dominates, build the hash set first (default off, one commit) and A/B it. If it wins, the
builder hook starts from a smaller base and the count's prize shrinks further. I_Lim. Not a
claim that it wins; a measurement the count should include.

---

## P2 findings

- P2-1: `prepsplit.rs:665` is `take()`, not the print; the print is `:782` at level 2. Cite
  both. `thin.rs:322/325` is the thread count, not per-thread time.
- P2-2: the plan contradicts itself the way SUBMIT-DESCRIPTOR P2-7 did: section 3 says count
  first, section 12 says ONE merged exe with all new switches off then the count. Choose: one
  count exe, one shop launch, then a separate cache exe and its own A/B.
- P2-3: cache memory is bounded by distinct generations (M2) times entry size, but the design
  gives no cap, no eviction rule and no sweep. `SAME_ENTRIES` silently stops noting after 256
  entries a list (`draw.rs:244`), which is a degradation the count should print (how many
  `same_note` calls were dropped), or the hit rate 95 percent is measured on a truncated
  vector.
- P2-4: "the title waited 0.0 ms for room" is the room wait only; the same line has 18.4 to
  19.4 ms at presents. Quote both wherever the 0.0 is used, or a reader concludes the title is
  not waiting.
- P2-5: the 9 stale cases S1 to S9 are good, but S6 (ring reuse) is filed against memory the
  table does not live in (see P0-4). Re-file S6 as heap reuse/remap (PB-4) unless a table
  range is shown to sit in the ring.
- P2-6: the L5 obligation is correctly stated as not verified; the note should also say the
  four mutants live in a module that does not exist yet, so "machine-checkable" is a plan, not
  a property of this change.

---

## Per-counter table

| Counter | Can it fail? | Positive control | Blind to |
|---|---|---|---|
| M1 tables lap ms/frame | Yes, with a lap-live test (a synthetic `State::tables` inflation must raise it). Today the lap is absent from the arm (`prep_split=0`) and level 2 adds about 39k clock reads a frame on the recording threads. | Unit test that inflates the tables body and reads the lap; live assert `tables > 0` and the parts sum to the draw total. | Non-draw table work; its own clock-read cost; the banked memo's lookup cost is inside it but not split (P1-12). |
| M2 generations / binds | Yes on a fixture, but the ratio is inflated by within-list re-binds that `fresh_tables`/`table_same` already serve; putting VA in the key also counts the same content in two heaps as two generations. | `counter_live`: a table bound twice unchanged raises the unchanged count; a table rewritten between binds raises the changed count. | The banked versus new split (P0-1); `quick` hits (P0-1). |
| M3 post-construction modification | Yes on a fixture. | Rewrite a table after its first bind; the count must rise. | Mid-build writes (S4) without a builder entry; "construction ends" is undefined for a set of writers (P1-6). |
| M4 dep_viewgen / dep_context / dep_epoch / dep_cbv / pure_reuse | Yes with the injections named. | `dep_viewgen_live` (recreate a view at the same index under unchanged bytes), `dep_context_live` (two root-constant values), plus a CBV-data change. | `pure_reuse` includes banked reuse (P0-1); `dep_viewgen` must read `views.list[i].current`, not just `view_at` returning None (which also means never-valid); `dep_context` is a miss, not invalidation (P1-4); `dep_cbv` has no previous hash today (P1-5). |
| M5 remaining ring reads | The `record` unit tests fail correctly, but for this design the counter is dead: descriptor reads are raw `read_unaligned` (`draw.rs:4940, 5097`; `descriptor.rs:1547-1567`) and call no `record`; the descriptor heaps are `SHADER_HEAPS` (925.7 MiB), not the 27 MiB ring. | `census_live` as written MUST fail, and that is the point: it proves the blindness. After instrumenting, a known table bind must mark a shader-heap page. | All descriptor reads (P0-4); aliases; GPU-side reads. |
| Lane-wait split (3.2) | Not yet printed; new code. | A synthetic stall in one Recording must raise the lane's wait on recordings. | Whether the lane's own `go` or the card is the gate; the 10.3 ms card wait is printed but not split per submission. |
| Coz | Cannot be the control: absent from the baseline; the submitting thread is not a pause point. | None available without a merge and a pause point. | The lane and `State::tables` (P1-8). |

---

## Per-control ruling, C1 to C12

| Control | Ruling |
|---|---|
| C1 stale cache, in-place rewrite | Unit test on a pure module can fail (remove the content-generation check). Real mechanism: stamp plus hash. No live counterpart in stage 1; the runtime canary is deferred. CAN FAIL as a unit; UNTESTED as an integration. It also passes if the writer is unhooked, which is C10. |
| C2 stale cache, heap generation | Unit test can fail (drop the generation tuple from the key). Real (`view_at`, `descriptor.rs:1533`). The live injection ("destroy and recreate at the same index") is not specified; a unit fixture can do it. CAN FAIL; live control needs a way to make the title recreate a view. |
| C3 ring reuse | Mutant can fail, but the premise is mis-filed: tables are in shader heaps, not ring chunks (P0-4). An unobserved reuse site (OP-9) cannot be exercised, so the test passes while the real hazard is untested. PARTIAL; add a fail-closed test for an unobserved reuse, or drop S6. |
| C4 alias invalidation | Unit test with a registered alias can fail. An alias the watch does not report (MEM-A16 SILENT) is not exercised. CAN FAIL as stated; blind to the unknown alias (counted, fail closed, but say the control does not prove the blind case). |
| C5 byte-check refusal | The primitive is real and already tested (`callhook.rs:142,164,297`). In stage 1 there is no builder entry to byte-check, so the control is vacuous for this design: it passes because it tests a function the design does not yet call. NOT A CONTROL until the builder is identified; keep the existing callhook tests, do not count C5 as design evidence. |
| C6 counter-live | CAN FAIL, and should: `census_live` fails today (descriptor reads unrecorded), which is the finding. `counter_live` and `dep_context_live` are real. `dep_viewgen_live` needs the injection. |
| C7 off-path byte-identical | CAN FAIL, but the paired arms are not identical if M1 uses `PREP_SPLIT=2`: the off arm must then carry the same instrumentation, or the delta mixes two switches. Fix: one dedicated table timer under the count switch (P1-1). |
| C8 partial build / partial bind | Unit test can fail. S4 has no completion edge for a set of builders (P1-6); the non-fresh path hashes one record, not the span, so a partial table there is not caught. GAP; see P1-6. |
| C9 GPU landing | CAN FAIL if the refusal is removed. But the refusal's target (ring GPU-RO) is the wrong memory for tables (P0-4), and the truly GPU-writable descriptor heap is not named. Name the reservation class and test against a real one. |
| C10 unhooked writer | CAN FAIL, real (the DESC-SITES T1 shape). Positive counterpart: the same writer hooked must hit. Keep. The empirical coverage is M6 (P1-3), not the unit test. |
| C11 check-then-protect | CAN FAIL if the write is injected between check and read, but there is no positive mechanism: the existing slot lock is inside `mirror`, which the cached path skips, and the record reads are unlocked (P1-7). Needs the lock named first. |
| C12 WT-A1 no block | CAN FAIL (watchdog), but no bound is stated, and a shared atomic counter on the guest path would contend across title threads. Make the stamp cell per-thread, state the bound (stores, no RMW, no syscall), and test a title store completing under the hook. |

---

## What I tried and could not break

- D1 to D4 as a diagnosis: `view_at` gating on `*current == generation`, the reader key, the
  epoch gate, and the CBV copy at submit are all real in `8c2ad1e`. The conclusion that a
  contents-only key is invalid is correct for the cache as proposed.
- The fail-closed posture (a miss re-reads; an uncovered writer means no serve; a refused
  build means no patch) is the right shape and is consistent with CP-A13 and CP-A25.
- The exact-byte versus shape-only rule (`hook_entry`/`patch_bytes` versus
  `hook_entry_scan`, `callhook.rs:164,297,281`; `PROLOGUE_MAX` at `:182`) is right and is a
  genuine improvement over DESC-SITES' earlier drafts.
- The stale-cache enumeration S1 to S9 is thorough; I found no missing case other than the
  mis-filing of S6 (P0-4) and the S4 completion gap (P1-6).
- The kill sequences K1 to K8 are correctly classified I_Lim/U_Lim with PB-13 the only H_Lim,
  and none declares impossibility.
- The ledger co-ownership (UNLEARNED / BOOK-LIVE / SHADOW / LEARNED / REGRESSED, BOOK-LIVE the
  target, LEARNED not proposed) is consistent with INSTRUCTION-BOOK-DESIGN-1 and adds no
  parallel state set.
- The contributor's 12-16 figure is correctly refused as a prize, and the pool average of
  about 2.9 us/call is correctly derived from 123.9 ms / 42,337.
- Count first, then a live cache only if the count answers: the discipline is right; my
  findings are about making the count able to say no.

## What I could not check

- No build, no run, no game, no exe, no push, no subagents. All numbers are from run 190231's
  log and `env.txt`, and `PERF-LAUNCH-1.md`.
- No per-thread translation split and no lane CPU versus blocked split exist in the log, so the
  lane and pool attribution in P0-3 is arithmetic on the printed sums, not a measured split.
- The cross-list residual in P0-1 is an upper bound on measured counts with a GUESS on the per-
  entry cost; the count's split fields decide it.
- The builder coverage fraction and the read-to-writer census are unmeasured; M6 is the fix.
- The kit graph was not walked and Exa was not used, for the reasons at the top. No console
  guarantee changes a cost or a can-fail question here.

## Handback

- Note: `W\DESC-TABLE-REFUTE-B-1.md` (this file).
- Verdict: BUILD THE COUNT ONLY, conditional on P0-1 to P0-5.
- P0-1 double count: the bar counts the 95.2 to 95.5 percent already served by
  `table_same`/`fresh_tables`, and `quick` is a third banked cross-list memo; split
  `reuse_same_list` / `reuse_cross_list` / `reuse_quick` and bar the new one only.
- P0-2: the measured target work is 0.66 ms a frame (table fills) and the whole descriptor area
  is 4.7 to 4.9 ms thread and 0.63 to 0.89 ms waited; quote it and set numeric bars.
- P0-3: the lane does not translate tables (`behind.rs:495-497`); the prize is the lane's
  recording wait attributable to table work, unmeasured.
- P0-4: M5 is blind (descriptor reads bypass `readcensus::record`) and watches the wrong
  memory (shader heaps, 925.7 MiB, not the 27 MiB ring).
- P0-5: bar (ii) cannot be answered in stage 1; add a per-bind inflation sensitivity control
  and state which noise floor (0.4 to 0.8 same launch, about 3 launch to launch).
- P1: M1 needs its own timer and per-thread max; coverage M6; `dep_context` is a miss; `dep_cbv`
  needs a previous hash; S4 needs a single builder; C11 needs a named lock; Coz is absent and
  the lane is not a pause point; units; 190231 is a diagnostics arm; the cache cannot carry
  slots across lists; the `SAME_ENTRIES` scan may be the cheaper lever.
- All findings are I_Lim or U_Lim. Nothing is declared impossible.