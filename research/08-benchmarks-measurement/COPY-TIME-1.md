# COPY-TIME-1: where the copies' time on the submitting thread goes, and the census made cheap again

Worktree `build-count-batch`, branch `max/count-batch`, base for the gate 92670e84d, started from ce2d6f27a (REFRESH-CAUSE). No game run, no push, no merge, no new environment variable. Every cargo went through `tools\lock.cmd` (owner COPY-TIME), one at a time, after checking that no game ran and no GAME-LOCK / BUILD-HOLD existed; C: stayed above 30 GB.

## Commit

| SHA | subject |
|---|---|
| `3391a11b1` | refresh: keep the refresh count's causes and sources with the judging again (the census alone is the plain census), and split the copies' time on the submitting thread into named parts summing to it (...) under the live switch prep_split |

Gate on the commit, quoted:

```
- 14:10 CHECK build-count-batch 3391a11b1 vs base 92670e84d: hostpoolcount 37/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 156/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 176/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 62/0; NO NEW FAILURES; log check-logs\20261203-140627-build-count-batch.log
```

The five NO TESTS RAN groups are modules this branch does not have; the menu failure is the known base failure (no environment variable was added). `tools/check-groups.json`: the `refreshclass` group also selects on prepsplit.rs (filter unchanged; the new tests are named `refreshclass_copytime_*`).

Release exe (tree clean, built 14:11 through the lock, `cargo build --release -p victory`):
`W\copytime-exe\victory.exe` (a copy of build-count-batch\target\release\victory.exe at 3391a11b1, kept aside: the worktree's target is rebuilt for TEX-GEN), 15,486,976 B, SHA256 `B222771932886C704652DC249C7B885090B994384C4D1D5138B4B9F7DAFEB8EA`. Make a fresh byte copy for the run.

## 1. The census cost (~8 ms a frame at ce2d6f27a): moved back behind VICTORY_READER_CLASS

What ce2d6f27a did with `VICTORY_READ_CENSUS=1` alone that 08b35f3eb did not (all of it REFRESH-WHO / REFRESH-CAUSE bookkeeping, gated by `refreshclass::cause_on`, which was `readcensus::on()`):
- every journal note (whole and, new in REFRESH-CAUSE, every 4 KiB part note) took the `WHOLE_BY` leaf lock and a BTreeMap insert, under the journal's write lock (the kernel's askings note thousands of pages a frame);
- every guard report and every guard opening inserted into `Guards::why_open` under the guards' lock, every fault in the handler included;
- every refresh of a page taken again looked up its sources (`whole_sources`, a lock) and its generation (`generation_since`, a lock per page);
- every list refresh step recorded its reader (`declared_read`: a lock, a range walk and two small allocations, thousands a frame);
- every copy read was cut into runs of one cause (a readers' lock and per-page mark lookups), timed (two clock reads) and booked (a census range lookup under a shared lock, five atomic adds);
- the byte counters (CPU writes per asking, texture stability per hash, generation bytes).
None of these was timed one by one (the run gives the sum: 39.33 against 31.51 ms a frame).

What was done: `refreshclass::cause_on()` is `classify_on()` again (refreshclass.rs), so ALL of the above runs only with `VICTORY_READER_CLASS=1` as well. With the census alone the refresh path does what 08b35f3eb did plus one look at the class switch per site. The number: with the census alone, zero cause, source, reader or generation records are made (asserted by `refreshclass_cause_with_the_census_alone_and_off`, which drives the same refreshes with the judging, with the census alone and with the census off, and checks that the bytes taken are the same in all three and that the census-alone arm kept no source and timed no read). The expected census-only cost is 08b35f3eb's (31.51 ms a frame in the same view); the run confirms it or not. The host-pool count's generation records stay with that count (`VICTORY_HOST_POOL_COUNT`).

Consequence: the REFRESH-CAUSE time-by-cause line now needs `VICTORY_READER_CLASS=1` (its absolute ms then include the judging's cost too; use its shares, not its ms). The copy time is split cheaply by the switch below.

## 2. The copies split (`prep_split`, an existing live switch, no census)

Switch: the existing live switch `prep_split` (`VICTORY_PREP_SPLIT`, perf.rs; 0 by default: nothing timed, no clock read anywhere; settable live from the menu or the port). At 1 (and 2) it now also cuts the frame line's `copies` into named parts. It works with `VICTORY_READ_CENSUS` unset.

How (prepsplit.rs `COPY_PARTS`, `copies_site`, `copy_part`, `switch_part`): on the submitting thread while it prepares (the role `prep_split` already gives it), each site that adds to `PREPARING[0]` (the frame line's copies) is a section; inside it, named parts take their own time (EXCLUSIVE time: entering a part books the time since the last switch to the part it leaves; one clock read per switch). So the parts of one site sum to the site's wall exactly. Sites (host.rs): `Batch::update` (a copy's refresh), the step copies, placed copies and fills (`run_deferred`), `fill`, `retain_changed`, the flush's asking ahead, and the three fanned-out sites counted as their wall (the front flush, `refresh_ahead`, the wide flush). Parts inside (by the timers `prep_split` already had, `any`, plus new ones):

| part (log name) | where it comes from |
|---|---|
| `waiting on fanned-out work` | the fanned-out sites' own time: the submitting thread waiting for the kept threads (its own jobs are booked to their parts) |
| `journal askings: the kernel's write watch` | `any(KERNEL_ASKS)`: `GetWriteWatch` (watch.rs `kernel_written_in`) |
| `journal askings: the guards` | `any(GUARDS)`: the guards asked and armed again (watch.rs `guard`) |
| `journal askings: the rest (answers from the journal, asking ahead)` | `any(REFRESH_ASK)` (shadow.rs `update_free`), the flush's `ask_ahead` / `ask_more`, a texture's `writes` asking |
| `stale lookups (nothing new, stale runs)` | `any(STALE_RUNS)` (shadow.rs `copy_stale`), `retain_changed` |
| `copy reads (bytes taken from title memory)` | `any(TAKE)` (shadow.rs `copy_stale`'s take) |
| `lock waits: the journal` | watch.rs `waited(1|2)`: the journal's read or write lock when `try_*` failed |
| `lock waits: the guards` | watch.rs `waited(3)`: the guards' lock when `try_lock` failed (the urgent path included) |
| `lock waits: the ranges being asked about` | watch.rs `waited(0)`: `ASKING`'s ranges held |
| `lock waits: a copy's taken pages` | shadow.rs `copy_stale`: `Shadow::copied` when `try_lock` failed (with the switch off: taken as before, no try) |
| `lock waits: a texture's last read` | texture.rs `waited(0)`: a texture's `last` lock |
| `lock waits: title memory's mapping (a texture's read)` | texture.rs `waited(2)`: the mapping lock for a texture's read |
| `buffer copies and fills` | the step copies, placed copies and fills, `fill` |
| `texture hashing` | texture.rs `digest` |
| `texture detiling` | texture.rs `detile` |
| `refresh bookkeeping (the rest of a copy's refresh)` | the rest of `Batch::update`: marks, `took_whole`, the census, the shadow's own work |

Log (target `victory_gpu::host`, info), on the `preparing split per frame (prep_split=1, ...)` line, search `; copies split (COPY-TIME`:
```
; copies split (COPY-TIME, the submitting thread's copies, ms a frame, each part's own time): waiting on fanned-out work X, journal askings: the kernel's write watch X, ..., refresh bookkeeping (the rest of a copy's refresh) X; the parts sum to S of the frame line's copies C (remainder R: copies counted outside a timed site, and microsecond rounding); beside the waits, the helpers' busy time in the same spreads H (jobs on the other threads; J of jobs on the submitting thread are in the parts above); clock reads of the split K a frame
```
and at the line's end `clock reads N a frame (M ms at x ns), n on the submitting thread (m ms)`, which now include the split's reads.

What `copies` is (reconciliation): `PREPARING[0]` (host.rs) adds each site's microseconds; at the fanned-out sites the threads' sum is taken out and the wall put in. So `copies` is the submitting thread's view: its own work plus the walls it waited for. The parts are measured on the submitting thread only, so S should equal C up to rounding. Two known reasons for a remainder:
- `copies` counts a refresh flushed inside a step copy TWICE: `run_deferred`'s step time (host.rs, `us += started.elapsed()`) includes a `Batch::update` that a `title_written_at` / `fill` inside the step called, and that update also adds its own time. The split counts it once (exclusive parts), so the remainder shows that double count.
- microsecond rounding of `PREPARING[0]` (each site adds whole microseconds; the split adds nanoseconds).
Helpers' busy time is printed BESIDE the parts (it is not on the submitting thread): the spreads' summed job time less the jobs the submitting thread ran itself.

Which the 9.6 ms is: the frame line's `copies`, the submitting thread's view (wall where fanned out). REFRESH-CAUSE's 8.42 ms summed over threads with 0.91 ms on the submitting thread says most refresh reads ran on helpers; the 9.29 ms outside the timed reads should now show up mostly as `waiting on fanned-out work` (and texture hashing / detiling when textures are refreshed in the front flush).

## Cost of the split

Clock reads: one per part switch on the submitting thread inside copies, printed per frame (`clock reads of the split K a frame`); `prep_split`'s line already prints the clock's cost (`x ns` a read, measured at the first line: `clock_ns`) and totals for all its reads. The `any` timers' calls now also enter a part: about 11 ns more per timed call in a debug test build (`prepsplit::tests::a_frames_probes_cost_under_one_percent` prints 80 -> 91 ns a timed call; that test's own `off < 5 ns` bound fails on the unchanged head too, 11.9 ns in a debug build, and is in no gate group). With the switch off: one atomic load per site and per lock wait (no clock read; asserted by `the_switch_off_reads_no_clock`, whose probes now include a copies site and a part).

## Must-fail (each single-change plant failed the named tests; tree restored after each and checked clean)

| plant | failed |
|---|---|
| T1 `any`'s timers are not parts of the copies | 2: `prepsplit::copytime_tests::refreshclass_copytime_parts_are_exclusive_and_sum_to_the_site`, `shadow::refreshclass_tests::refreshclass_copytime_a_refresh_split_through_the_refresh` |
| T2 a switch books the time before it to the new part | 1: `..parts_are_exclusive_and_sum_to_the_site` |
| T3 a copies site cut on any thread | 2: both |
| T4 a nested part does not give the time back | 1: `..parts_are_exclusive_and_sum_to_the_site` |
| T5 the causes kept with the census alone again | 1: `shadow::refreshclass_tests::refreshclass_cause_with_the_census_alone_and_off` |
| T6 the cut made with the switch off | 2: both |

Tests: `refreshclass_copytime_parts_are_exclusive_and_sum_to_the_site` (sleeps in nested parts: each part's own time, sum equals the site's wall within 0.3 ms, another thread not cut, the line's text), `refreshclass_copytime_the_parts_named`, `refreshclass_copytime_a_refresh_split_through_the_refresh` (a real refresh over write-watched memory inside a site: the kernel's asking, the stale runs and the reads are parts; the parts sum to the wall; with the switch off nothing is cut). Not driven: the host.rs sites themselves (no device in tests), the lock-wait parts (they need a contended lock; their mapping is pinned in `refreshclass_copytime_the_parts_named` only for `any`).

## What the run will and will not tell

Will: per frame, the submitting thread's copies time split into the parts above, their sum against the frame line's copies, the remainder, and the helpers' busy time beside the waits; with the census alone, a census whose cost should be back to 08b35f3eb's.
Will not: which helper did what (only the submitting thread is split; the helpers' total is beside it); the lock waits on helper threads; time spent outside `copies` (the other stages of `prep_split` say that); per-cause times (those need the judging arm now).
