# DESC-BOOK-1: the bookkeeping around the heap sync's descriptor making

2026-12-06, Fable 5.2 (role: architecture / difficult implementation). No game launched by this task.
Branch `max/desc-book` @ b80ed1fbd, one commit on integration 7d817252e (worktree `build-desc-book`); queued on the merge train 15:09. Switch `VICTORY_DESC_BOOK` (launch; default `0` = old path).
Labels: KIT / MEASURED / CODE / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Short answer

- The 16.8 ms a frame is NOT yet split by a measurement: the run that splits it is the first arm below (`VICTORY_DESC_BOOK=count`). What exists today is a reading of the code (CODE) and a synthetic measurement on a test heap (sec. 2, MEASURED on a debug build, not the game).
- CODE: for every changed record, `HostHeap::mirror` takes up to three HEAP-WIDE mutexes (the queue of textures picked by index, the spans of placed texture views, the alias slots: the last up to three times per record under FAST), mostly to remove a slot that is in none of them, plus the global view table's read lock two or three times. Seven threads do this at once (six records threads and the sync thread), and the draws' threads take the same locks. Hypothesis (GUESS until counted): the 16.8 ms is mostly threads waiting for one another on those locks, not work.
- Built, each behind its own token of the one switch, default off: `count` (the split), `bits` (a slot that is in none of the three books takes none of their locks), `shown0` (no look-up of the view of key 0), `solo` / `soloall` (a round's making on the sync thread alone), `plant` (the positive control of the bits' check).
- CP-A13 is kept: nothing here touches which records are read or compared; every changed record still goes through `mirror`.
- Expected before any run (GUESS): heaps_wait 2.3-2.75 ms -> lower by 0.4 to 1.2 ms; frame time lower by at most the same, which is under the 2.6 ms launch noise, so judge by the prep split's `heaps_wait` and the sync line's making ms, not by frame ms. That is 2-7 % of the 16.67 ms contract. Not a path to 60 FPS on its own.

## 1. Sources used (per source, as the brief asks)

- Code graph: the live graph `docs\graph\src-current\graphify-out\graph.json` is MISSING (only `graph.json.bak-*` there; the `graphify-code` MCP server answers "graph.json not found"). Used the backup `graph.json.bak-20261206-1331` with `graphify explain "crates/victory-gpu/src/descriptor.rs::sync_heaps"` for callers and callees, then read the worktree at the lines it named. Someone should rebuild the live graph.
- Kit (GDKX 10.0.26100.9661, kit graph at `[kit-dir:29a184b6]`, node "Descriptor heaps" in the differences-from-PC page): KIT: on the console any descriptor heap may be the source of a descriptor copy. The kit says nothing about how a host keeps its own descriptors or its books about them: SILENT, and nothing here is title-visible.
- Contracts (`docs\contracts`): CP-A13 (rows at CP.md L55, L94), MEM-A32 (MEM.md L69), GX-A30 (GX.md L44). Sec. 4.
- Exa: NOT used. The descriptor-copy cost question was already answered by a measurement of ours (33,742 copies in 0.81 ms = 24 ns each, prep split line of run 142523), so no web source was needed.
- Notes: `notes\current\DESC-DEDUP-1.md`, NATIVE-RANK-1 (descriptor lines), ARCH-PARKED-1 (the unequal-instrumentation lesson), ARCH4-HOME-SCOUT-1 F3; WORKBOARD lines of 14:37 and 14:39.

## 2. Where the 16.8 ms go

MEASURED (run `20261206-142523-mangrove-series-s-play`, exe 7d817252e, FAST + `DESC_BY_CONTENT=count` + `PREP_SPLIT=1`, downtown ~7.3k draws):
- 4,020 records a frame through the making jobs: no view, made null 2,013.1; view waits for a draw 1,185.0; UAVs 428.7; texture view from the store 212.9; other shader views 108.9; current 65.9; no view and showed none 5.6; unaccounted 0.
- 17.82 ms summed thread time = wait for the slot's own lock 0.65 + making (driver calls) 0.37 + everything else 16.80 (4.2 us a record).
- The round: sync 9.34 ms a frame of its own thread = asking 2.17 + reading and comparing 2.49 + making 3.46 wall + ~1.2 not attributed. So the making is 3.46 / 9.34 = 37 % of a round, and 18.25 ms summed / 3.46 ms wall = 5.3 threads busy or blocked for the whole of it.
- The submitting thread waits 2.29-2.75 ms (heaps_wait, WALL).
- A descriptor copy costs 24 ns; a clock read 24.1 ns.
- Not in the 16.8 ms and not timed at all before this task: the pass over slots that waited (1,007-1,312 records a frame through the same `mirror`), inside the ~1.2 ms not attributed. `count` now counts it as its own kind of job.

CODE (worktree lines; `crates\victory-gpu\src\descriptor\host.rs` unless named), per record of the two classes that are 80 % of the records:
- "made null" (`mirror_with` L4773 -> `make_null` L4147 -> `keep` L4223; `note_buffer_with` L3769 -> `queue_texture` L3681): slot lock; alias slots lock (remove); the slot's kept lock; texture queue lock (remove); placed spans lock (forget). Three heap-wide locks, each for a removal.
- "waits for a draw": alias slots lock up to three times (stale look, `keep`, `note_alias_slot`); texture queue lock; placed spans lock; the global waiting list's lock (`descriptor.rs::wait_for` L1780); the view table's read lock two or three times (`descriptor.rs::view_at` L1908), the third for key 0, which names no view.
- The critical sections are hash map look-ups that miss (SipHash maps `pos` / `prints`, `by_slot` / `first`; a B-tree for the alias slots).

MEASURED, synthetic (test `desc_book_cost_of_a_record_by_threads`, a 65,536-slot heap on the 5080's host device, DEBUG build of victory-gpu so absolute numbers are too high; the ratio is what it shows):
| `VICTORY_DESC_BOOK` | threads | made null: wall us a record | thread time us a record | waits for a draw: wall | thread time |
|---|---|---|---|---|---|
| `0` | 1 | 1.568 | 1.568 | 1.762 | 1.762 |
| `bits+shown0` | 1 | 1.076 | 1.076 | 1.220 | 1.220 |
| `0` | 7 | 0.953 | 6.668 | 0.565 | 3.952 |
| `bits+shown0` | 7 | 0.286 | 2.005 | 0.204 | 1.427 |

Reading: on the old path a record costs 4.3 times (made null) and 2.2 times (waits) MORE thread time when seven threads work beside one another than alone: that extra is waiting for one another, the same order as the game's 4.2 us a record. With the bits, seven threads finish the same records in 3.3 and 2.8 times less wall time, and one thread alone is 31 % cheaper (the locks and map misses themselves). Limits of this number: debug build; a test heap whose books are nearly empty after the first round; no draws' threads competing; one launch.

GUESS (the run of sec. 6 measures it): most of the 16.8 ms is waiting on the three heap-wide locks and cache-line traffic on them and on the view table's reader count. Falsifiable in arm 1: if the LOCKS part of the line shows the three books' "ms waited" well under ~2 ms summed AND the stage columns `queue` + `spans` + `keep` are small, this reading is wrong and the stage columns say where the time is instead.

## 3. What was built

One switch, `VICTORY_DESC_BOOK`, tokens joined by `+`; unset, `0` or ANY unknown token = nothing runs (a typing mistake must not run half a configuration). New module `crates\victory-gpu\src\descbook.rs` (no D3D12 type in it; its rules are tested without a device).

| token | what it does | admission line | positive control | correctness observer |
|---|---|---|---|---|
| `count` | Changes nothing. Per lock of the path: asks, asks that found it held, ms waited when held. One record in 32 per thread is timed stage by stage. Per book: how many removals found nothing. | every record in exactly one class; every removal ask in exactly one end, `unaccounted` printed, must be 0 | tests: a held lock is counted and timed; an ask nobody answers shows as unaccounted | not a fast path: nothing to compare |
| `bits` | A bit per slot and book: may the book hold this slot? Set under the book's lock before an entry goes in, cleared under it when none is left. A removal of a slot whose bit is clear takes no lock. | per book, in the making jobs and elsewhere: asks = no lock taken + checked under the lock + BIT CLEAR BUT HELD + locked, held + locked, held nothing; unaccounted must be 0 | `plant` (below) in the game; tests with a bit cleared by hand | one clear answer in 64 is checked under the lock; a wrong one is counted and the removal done |
| `plant` (needs `bits`) | One setting of a bit in 256 is left out on purpose, and EVERY clear answer is checked under the lock, so the game stays as correct as the old path while the check must count wrong answers. | same line, plus "bits left unset on purpose N" | it is the control | it is the observer's control: BIT CLEAR BUT HELD must be > 0 here |
| `shown0` | A slot that shows nothing has key 0; key 0 names no view (generations start at 1 and never return to 0, `descriptor.rs` L1899). The look-up of key 0 under the view table's lock is not made. | asks = not looked up + looked up + looked up as a check + KEY 0 NAMED A VIEW; unaccounted must be 0 | test: `shown0_told(true)` adds to the wrong count | one such answer in 64 is looked up all the same; a view found is counted |
| `solo` / `soloall` | A round with at most 512 records to make (`soloall`: any) is made by the sync thread alone, in the jobs' order, instead of spread over the records' threads. | rounds = alone + spread, with records of each; unaccounted must be 0 | test: with `count` only the same round counts as spread | NOT OBSERVED as a separate path: it is the same code on one thread, no fast path to compare |

What each clock itself costs (MEASURED clock read 24.1 ns; the rest CODE):
- Locks: a `try_lock` first and no clock. A clock pair (48 ns) only around a lock that was found held. The line prints "found held" per lock, so this cost is that number x 48 ns, readable from the line itself.
- Stages: 11 clock reads on one record in 32 of each thread = about 0.26 us on about 126 of 4,020 records = about 0.03 ms a frame summed.
- Counters: thread-striped (32 cache-line-aligned stripes), about 8 adds a record, no shared line between threads.
- `bits` without `count`: one bit load per ask and the striped admission adds; no clock.
- Run BOTH arms with `count` so the instrumentation is equal (the ARCH-2 lesson), and WITHOUT `DESC_BY_CONTENT=count` (its 6-8 clock reads a record are about 0.7 ms summed).

Why a clear bit read without the lock is the old answer (CODE): the bit is set under the book's lock before the entry exists and cleared under it only when nothing of the slot is left, so "bit clear" is exactly "a removal now would find nothing". Two threads that were not under the same slot's lock were never ordered by anything but who took the book's lock first; the lock-free read is the outcome "this removal came first", which the old code could also produce.
One place where this needed care: the texture queue's "queued" hint (kept with `VICTORY_TABLED_REREAD` only) was always written under the queue's lock. A slot whose hint says queued is therefore still asked under the lock; a slot whose hint says not queued has nothing to clear, so the hint is never written without the lock.

## 4. Contracts

- CP-A13 (the layer may not skip re-reading a slot without a stamp): KEPT. Asking, reading and comparing changed records are untouched; every changed record still reaches `mirror`, which still re-reads it under the slot's lock. `bits` and `shown0` remove lock acquisitions around removals that find nothing; they remove no read of a record.
- MEM-A32 (descriptor heap memory is the title's): untouched; nothing is written to title memory.
- GX-A30 (descriptor contents carried between lists: PC rule): untouched; the host slot's content after each record is the same (test, sec. 5).
- The host's own descriptor books: SILENT in the contracts and the kit; nothing title-visible changes, so no sign-off is asked. `solo` changes which thread does the work and in which order records of DIFFERENT slots are made within a round: SILENT; records of one slot are never reordered (one record per slot per round).

## 5. Tests

`cargo test -p victory-gpu --lib -- descbook:: descriptor:: --test-threads=1` through `tools\lock.cmd` (owner DESC-BOOK-1): `test result: ok. 104 passed; 0 failed; 1 ignored` (the ignored one is the measurement, run once with `--include-ignored`: 104 passed, 0 ignored). 16 of the 104 are new.
- The device tests printed "RUN on a host heap" (they return early without a GPU; a run without one proves nothing).
- In a parallel run (no `--test-threads=1`) two EXISTING tests failed, `look_quiet_the_heap_pass_looks_quietly_only_when_on` and `records_copied_as_bytes_are_made_at_the_next_sync`: they read global counters and the global heap list, and check.py runs this group single-threaded for that reason (`tools\check-groups.json` groups 26, 38). Single-threaded both pass. NOT checked: whether they also fail in parallel on the base.
- No check.py, no release exe (as briefed).

| test | what must hold | must-fail control |
|---|---|---|
| `descbook::tests` (9) | the switch parses, unknown token = off; a bit is clear only while nothing went in; every ask ends in exactly one end; off = nothing counted, every ask locks; key 0; solo; locks counted only in a making job; classes and stages | an ask nobody answers is unaccounted; a planted bit is caught |
| `desc_book_the_queues_bit_is_set_while_it_holds_the_slot` | through every way a slot enters and leaves the texture queue, bit clear => the queue holds nothing of it | with planted bits the same walk finds a held slot with a clear bit |
| `desc_book_the_spans_bit_is_set_while_they_hold_the_slot` | the same for the placed spans | the same |
| `desc_book_bits_leave_every_book_and_slot_as_the_old_path_does` (device) | a heap with `bits` ends every step of a walk in the old path's state: queue, prints, spans, made keys, kept resources, null host slots, hints, buffer and changed sets; removals were left out AND found, unaccounted 0, wrong 0 | (1) a bit cleared by hand leaves the slot in the queue: states differ; (2) the same mistake planted with `plant` is counted wrong once and healed: states equal |
| `desc_book_the_count_reaches_every_lock_of_a_record` (device) | in a making job a record made null is counted in its class and asks each lock of its path (slot, queue, spans, kept; alias slots when alias buffers are on): a zero in the line is a count, not an unwatched lock | the same record outside a making job adds nothing |
| `desc_book_key_zero_names_no_view_and_is_not_looked_up` (device) | key 0 names no entry; 64 asks = 63 not looked up + 1 checked, wrong 0; a real key is looked up | `shown0_told(true)` counts as wrong |
| `desc_book_a_solo_round_makes_its_records_on_the_sync_thread` (device) | with `soloall` / `solo` the record is made and the round counted alone | with `count` only it counts as spread |
| `desc_book_cost_of_a_record_by_threads` (`#[ignore]`) | a measurement, not a test | - |

## 6. The run for the conductor

Pose: downtown (`tools-ab\pose-urban.json`), FAST + `VICTORY_PREP_SPLIT=1`, no `DESC_BY_CONTENT`. Same instrumentation in every arm. No baseline arm: arm 1 changes nothing and is the reference for arm 2.

| arm | `VICTORY_DESC_BOOK` | answers |
|---|---|---|
| 1 | `count` | where the 16.8 ms go (MEASURED): locks, stages, how many removals find nothing |
| 2 | `count+bits+shown0` | the gain; observer armed |
| 3 (optional, short) | `count+bits+shown0+plant` | the observer's positive control in the real configuration |
| 4 (optional) | `count+bits+shown0+solo` | whether small rounds are cheaper on one thread |

Lines (one a second, beside the descriptor sync line): `descriptor bookkeeping (DESC-BOOK-1, VICTORY_DESC_BOOK: count=.. bits=.. shown0=.. solo=.. plant=..; per frame): ...`.
- It engaged if: "making jobs of changed records" > 0 with ~4,000 records; arm 2: "no lock taken (bit clear)" > 0 for each book and "bit clear and checked under the lock" > 0 (the observer saw answers); `shown0`: "not looked up (key 0)" > 0.
- It is wrong if: any `unaccounted` is not 0; "BIT CLEAR BUT HELD" > 0 WITHOUT `plant`; "KEY 0 NAMED A VIEW" > 0. Any of these: stop, the token is off the list.
- Arm 3 must show "bits left unset on purpose" > 0 AND "BIT CLEAR BUT HELD" > 0. If the second stays 0 the planted bits were never asked about: the control did not fire, say NOT EXERCISED, not pass.
- Numbers to compare between arms 1 and 2: prep split `heaps_wait` (WALL, the judge), `desc_make` summed ms, the sync line's making ms; frame ms only as a check that nothing got worse.

Expected, stated before the run:
- Arm 1: of the removals asked in the making jobs, most end "locked, held nothing" (GUESS: over 80 % for the queue and the spans; the alias slots less, because slots draws made from pool views are in that book). If "ms waited" of the three books is a large part of 16.8 ms, arm 2 removes about that part times the "held nothing" share.
- Arm 2: `desc_make` 16.8-18.3 ms summed -> a few ms (GUESS; U_Lim until arm 1's shares are known). Making wall 3.46 -> about 1.7-2.5 ms. heaps_wait 2.3-2.75 -> 1.3-2.3 ms (GUESS: the submitting thread waits for the END of a round and the making is the round's last part, so between its 37 % share and the whole reduction). Frame ms: 0.4-1.2 ms lower at best, under the launch noise.
- Share of the 16.67 ms contract: 0.4-1.2 ms = 2-7 % of the budget, about 3-8 % of the ~15 ms gap downtown. The ceiling of ANY work on the making is heaps_wait itself, 2.3-2.75 ms (I_Lim: the round's asking and comparing, 4.7 ms of its 9.3, are untouched and are the larger part).
- Besides the wall time: up to ~14 ms a frame of the records threads' time is freed for the other work that pool does, and the draws' threads take the same three locks (the "elsewhere" columns count their asks). Whether that shows in frame time: U_Lim, not claimed.

## 7. Not verified

- Nothing ran in a game: every game-side number above is from run 142523 (before this work) or a GUESS.
- The cause of the 16.8 ms is CODE + a synthetic debug-build measurement until arm 1.
- `bits` under real concurrency is argued (sec. 3) and observed only by the 1-in-64 check; the device test is single-threaded. No stress test with seven threads against one heap compares final states (NOT OBSERVED).
- `solo`: no separate observer (same code).
- Off = the old path's behaviour, by reading the diff and by the device test's old-path heap; in machine code it is not byte-identical: each call site loads one static flag first (a few loads a record, not measured).
- One commit, not stages: the wiring in `descriptor/host.rs` could not be split into commits that each compile without more cargo runs.
- The merge with other branches on the train (other agents edit `descriptor/host.rs`): not tried.
- Full check.py: not run (as briefed).

## 8. Not built, with the class of the limit

| idea | why not now | class | what would reopen it |
|---|---|---|---|
| Batch the removals per job (one lock for 64 slots) | lock order: the job would hold a book's lock across slots while other paths take slot lock then book lock; and a removal delayed to the job's end can lose an entry a draw put in between | I_Lim | if `bits` leaves many "locked, held" removals: a per-job list applied under each slot's lock |
| A null view made without the driver call | the calls are 0.37 ms summed in all; the parked DESC_BY_CONTENT=1 already does it | I_Lim (nothing to win, MEASURED) | - |
| Lazy or left-out null (do not null a slot the title wrote garbage over) | changes what a shader reading that slot sees and how long the host resource lives; SILENT, title-adjacent | I_Lim + sign-off | a count of draws that read such slots |
| A content + object memo for "waits for a draw" records (skip the derivation when the same record waits again) | only worth it if arm 2's stage columns show classify + view >= ~1 ms summed after `bits`; needs a release epoch per resource | U_Lim | arm 2's stage columns |
| Another hasher for the books' maps | iteration order of the maps is used by passes; a change of order is a behaviour change to review | I_Lim | if arm 2 shows the critical sections, not the waits, dominate |
| Sharding the three books by slot | larger change to the queue's due order and the spans' address index; `bits` gets the removal traffic first | I_Lim | if arm 2 still shows waits on these locks from "locked, held" traffic |

Nothing here is an H_Lim: no hardware or architecture bound was met. The one hard bound stated is arithmetic, not hardware: the making cannot give back more wall time than the submitting thread waits (heaps_wait).

## 9. Files

- `crates\victory-gpu\src\descbook.rs` (new): switch, bits, counters, the line, 9 tests.
- `crates\victory-gpu\src\descriptor\host.rs`: `Made::lock_counted` L135; `BookBits` L421; bits kept in `Spans` and `TextureQueue`; `queue_texture` L3681; `note_buffer_with` L3769; `keep` L4223; `alias_slot_remove` L4264; `alias_slot_stale` L4278; `mirror_with` L4773 (class and stage marks); `old_view` L5015; tests `desc_book_*`.
- `crates\victory-gpu\src\descriptor.rs`: making jobs enter the count (L711), solo (L725), the line (L956), `wait_for` and `view_at` counted; test `desc_book_a_solo_round_...`.
- `crates\victory-gpu\src\lib.rs`: `mod descbook;`.
