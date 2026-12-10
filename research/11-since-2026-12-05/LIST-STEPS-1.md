# LIST-STEPS-1: the submitting thread's per-list work, what is order-free, and the copies of a list's steps on several threads (Opus 5.5, 2026-12-07 ~06:38-07:05; no game launched)

Branch `max/list-steps` in `W\build-list-steps`, from integration 568627aab (commit 69a4d0136; queued on the merge train). Labels: MEASURED (capture / test log) / CODE (this worktree) / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim. **No frame-time gain is claimed: nothing here was measured in the game.** Capture ms are of the TRACY exe (frame mean 62.2 ms; not comparable with a plain run).

## Answer in 8 lines
1. MEASURED (Tracy reflect16-20261207-063549, thread 9 = the submitting thread, 242 frames): busy 48.68 ms/f in zones. Full self-time table in sec. 1 (87 zones). "submit: a list's steps run" = 10.26 ms/f self, 15.30 inclusive, 267 lists/f in 24 submissions/f; its children: a copy's refresh 1.65, work spread over threads (fills) 1.56, a step of ours 1.00, a texture's refresh 0.83.
2. MEASURED, the key fact for the brief's cut: per submission ONE list dominates. Sum over submissions of the largest list = 9.94 of the 15.30 ms/f. So spreading whole lists over threads, even with no order between them, could save at most 4.85 / 5.34 / 5.36 ms/f with 2 / 4 / 8 threads (bound per submission = max(largest list, total/k)). 238 lists/f are <= 0.1 ms (2.09 ms/f in all); 27/f are 0.1-1 ms (7.01); 2.6/f are > 1 ms (6.20).
3. CODE: a list's steps are a fold over one per-submission `Batch` in list order. Copies of ours into title memory (`Step::Copy`), placed copies and code steps (`Step::Run`) write title memory that later steps' fills and refreshes read, and each flushes what is pending before it (CP-A19: a parallel result is allowed only if it equals the sequential one). So lists are NOT order-free as a whole (I_Lim, not H_Lim: the dependency is data the title gave, sec. 2).
4. CODE + derived: the steps' own (unzoned) time is mostly in the copy arms, not the bookkeeping: the plot `prep_copies_ms` 13.45 ms/f (the time inside Copy/Placed/unfolded-fill arms + fill spreads + front refresh copies) less the front (4.99 incl.) and fill spreads (1.56) leaves ~6.9 ms/f in Copy/Placed arms (GUESS-derived from MEASURED numbers; the exact split by step kind is U_Lim: the existing `VICTORY_PREP_SPLIT=2` times it, sec. 6). Each `Step::Copy` is a kernel copy (`ReadProcessMemory`) into title memory.
5. BUILT (S2): `VICTORY_LIST_STEPS_WIDE=1` (launch, default 0). A run of >= 4 consecutive copies into title memory in a list's steps whose destinations overlap no destination or source of the run, with no range shown at another address, and nothing pending after the first copy's own flush, is done on the `victory-wide-*` helpers + this thread (each copy whole on one thread). Flushes stay in list order before any byte moves; the notes (journal, heap twin, card) in list order after; the marks of our writes cover the whole run. Same lists, same order to the queue, same commands, same bytes (sec. 3).
6. Line per frame (every 2 s, target victory_gpu::host): copies = spread + on the thread as before by reason (run < 4, overlap, alias, pending after the first flush) + unaccounted (must be 0). Tests: 8 pass (incl. a device test on the 5080 with the sequential bytes and exact counts); mutation run sec. 4.
7. S3 (sec. 5): most the submitting thread can lose by this change, from the capture: bound 10.26 x 8/9 = 9.1 ms/f (all unzoned list-step time being copies in admitted runs: not the case); more realistic ceiling ~6.9 x 8/9 = 6.1 ms/f (the derived Copy+Placed arm time, if all copies were in admitted runs); the real figure depends on how many copies stand in runs, which the capture cannot show (U_Lim; the line prints it). Everything else on the thread stays serial (sec. 5 table, labelled).
8. Next cut after mine: (a) put `Step::Placed` (and runs that span list boundaries) under the same disjointness rule; (b) before that, one run with `VICTORY_PREP_SPLIT=2` (existing) to split the 10.26 ms by step kind. Existing unjudged levers for the same arm: `VICTORY_WRITTEN_AT` / `VICTORY_CHEAP_PREP` (the flush at each copy of ours; ported, never judged on the reflect profiles: not found on the board).

## Scope table
| id | item | status | evidence |
|---|---|---|---|
| S1 | which per-list work is order-free, between lists and between submissions, with rule ids, from the full zone table | done | sec. 1 (full table of thread 9 with a verdict per zone and rule id), sec. 2 (the list-steps fold in detail); measured per-list skew (answer line 2) |
| S2 | the largest cut behind a switch, default off, admission line with unaccounted 0, must-fail tests | done (built; game effect NOT MEASURED) | `VICTORY_LIST_STEPS_WIDE=1`; `logs\list-steps-1-test2.log` 8 passed; mutation `logs\list-steps-1-mutation.log` (sec. 4). The cut is the copies of a list's steps, not whole lists: whole lists are bound by data order (I_Lim, sec. 2) and would win <= 5.4 ms/f even if free (MEASURED bound) |
| S3 | ms/f the thread can lose, what stays serial (labelled), the next cut | done | sec. 5 |

## 1. The submitting thread (thread 9), every zone, self time (MEASURED) with the order-free verdict
Busy 48.68 ms/f. 'between lists' = lists of one submission; 'between submissions' = consecutive line entries.

| self ms/f | calls/f | us each | incl ms/f | zone | where | order-free? (rule) |
|---|---|---|---|---|---|---|
| 10.263 | 267.2 | 38.4 | 15.303 | submit: a list's steps run (copies, fills, refreshes) | host.rs:13594 | PARTLY. Between lists of one submission: NO as a whole (one Batch fold in list order; copies/placed/code steps write title memory later lists' fills/refreshes read: CP-A19 allows a parallel result only if it equals the sequential one). YES for a run of consecutive copies into title memory that are disjoint, unaliased, with nothing pending after the first flush (BUILT: VICTORY_LIST_STEPS_WIDE). Between submissions: NO (per-copy host state, title memory our steps wrote: CP-A25 for our writes) |
| 4.913 | 24.0 | 204.4 | 7.241 | submit: the write watch asked | host.rs:13474 | between lists: n/a (one asking per submission); between submissions: YES given the stamp (WT-A19, CP-A25, CP-A2 sec. 3) = LANE-PAR-1, BUILT (VICTORY_LANE_PAR + VICTORY_WATCH_SHARE=1); reflect16 runs WATCH_SHARE=check, so nothing is shared yet |
| 3.663 | 24.0 | 152.4 | 4.992 | submit: the refreshes made first (front) | host.rs:13552 | between submissions: YES under claims (LANE-PAR-2/3, BUILT, reflect16 PAR2=check); per-copy state otherwise (CP-A25, user's two-snapshot rule) |
| 2.489 | 327.5 | 7.6 | 2.489 | write watch: GetWriteWatch | watch.rs:782 | inside the askings above; same verdict (WT-A19) |
| 2.473 | 49.9 | 49.6 | 2.860 | work spread over threads | shadow.rs:3982 | already spread (fills: wide fills; front spread wait); its own part is the wait for the helpers |
| 1.923 | 67.9 | 28.3 | 1.923 | submit: the lists given to the queue (ExecuteCommandLists, sent ahead) | host.rs:13867 | NO: the queue order is what the card and the title observe (GX-A2, GX-A6 SILENT on completion, CP-A19 send in order); could move whole to ONE other thread in order (I_Lim) |
| 1.836 | 20.2 | 90.7 | 45.976 | the line: submissions joined | behind.rs:1195 | NO: the line's own serve/join (behind.rs), serial by design (I_Lim) |
| 1.334 | 26.7 | 49.9 | 1.360 | refreshes of copies | host.rs:17929 | per-copy state (flush at end of steps): between lists NO unless disjoint copies (already spread over helpers inside flush_all) |
| 1.316 | 234.9 | 5.6 | 1.470 | write watch: point asking (writes) | shadow.rs:9304 | texture/copy refresh askings (WT-A19); already on several threads where refreshes are spread |
| 1.310 | 22.9 | 57.2 | 1.310 | submit: the refreshes this submission makes, listed | host.rs:13379 | depends on k-1's declared writes: NO between submissions today (LANE-PAR-1 stage 2, I_Lim) |
| 1.168 | 14.3 | 81.8 | 1.169 | landing: spread over threads | land.rs:328 | landing helped on the lane (LD); its own ordering (LD rules), not list work |
| 1.074 | 24.0 | 44.7 | 2.691 | submit: the copies in the card's memory sent ahead | host.rs:13730 | NO: queue order of card-memory copies (CP-A19 / GX-A6) |
| 1.017 | 24.0 | 42.3 | 3.857 | submit: the sweep | host.rs:13335 | waits on the card (LD), not list work |
| 0.998 | 309.4 | 3.2 | 0.998 | a step of ours | host.rs:16193 | Run steps write title memory at places not told: a barrier (CP-A19). Host steps write host memory only: SILENT/unproven between each other, not built |
| 0.940 | 5.6 | 166.6 | 0.940 | steps on the card: chosen | card_steps.rs:1605 | per submission plan of card steps (reads the line's flights): NO |
| 0.879 | 24.0 | 36.6 | 8.119 | submit: asking the write watch | host.rs:13457 | stage zone of the asking (WT-A19), see above |
| 0.731 | 22.9 | 32.0 | 0.731 | submit: what to do about refreshes under other copies' writes | host.rs:13381 | k-1's declared writes: NO (I_Lim stage 2) |
| 0.652 | 22.9 | 28.5 | 0.686 | submit: title bytes under flights' writes looked for | host.rs:13496 | flights (LD): NO |
| 0.591 | 24.0 | 24.6 | 0.591 | submit: the spans to ask about | host.rs:13452 | pure on k's lists: YES (LANE-PAR-1 moved it ahead, BUILT) |
| 0.562 | 43.4 | 13.0 | 0.840 | a texture's refresh | texture.rs:1528 | per texture own buffer (TX); spread where wide textures on |
| 0.534 | 24.0 | 22.2 | 0.776 | submit: the submission lock | host.rs:13164 | by design (one submission prepared at a time: per-copy snapshot state), I_Lim |
| 0.507 | 13.3 | 38.2 | 0.507 | submit: a list's prelude recorded | host.rs:13639 | record order-free (GX-A8): BUILT VICTORY_PRELUDE_SPREAD (these are the 'few' kept on the lane) |
| 0.469 | 87.0 | 5.4 | 1.673 | a copy's refresh | host.rs:17380 | GpuWrite flush_one / per copy: NO between lists (per-copy snapshot before shaders write) |
| 0.446 | 22.9 | 19.5 | 0.446 | submit: refreshes under other copies' writes counted | host.rs:13380 | as 'listed' |
| 0.418 | 24.0 | 17.4 | 1.707 | submit: steps planned for the card | host.rs:13245 | flights of the line: NO |
| 0.397 | 1.0 | 395.3 | 0.397 | the host's Present | host.rs:19782 | the flip: NO (FPS/pacing; title-visible) |
| 0.386 | 7.5 | 51.4 | 0.386 | a prelude recorded (spread) | host.rs:2477 | the lane's share of PRELUDE_SPREAD |
| 0.354 | 1.1 | 316.6 | 0.355 | submit: the sweep of what lists let go of | host.rs:13347 | landing state: NO |
| 0.320 | 20.8 | 15.4 | 1.488 | copies in the card's memory: taken | host.rs:11014 | queue order: NO |
| 0.319 | 0.1 | 5519.0 | 0.319 | waiting for landings: title memory read | host.rs:7912 | LD: NO |
| 0.311 | 24.0 | 12.9 | 0.311 | submit wait: the heaps' records, made by another thread, done | host.rs:13816 | already beside (CP-A13) |
| 0.307 | 2.3 | 131.0 | 0.627 | submit: the card's plan for the writers' bytes checked (may wait for flights) | host.rs:13511 | flights: NO |
| 0.297 | 268.5 | 1.1 | 0.297 | submit: a list's prelude planned (spread) | host.rs:13621 | plan moves texture states in list order: NO (CHAIN-1) |
| 0.295 | 24.0 | 12.3 | 2.458 | submit: sending | host.rs:13830 | stage zone of the send: NO |
| 0.257 | 24.0 | 10.7 | 17.873 | submit: the lists' steps | host.rs:13578 | stage zone (the loop's own) |
| 0.250 | 24.0 | 10.4 | 0.250 | submit: the writes the lists declare gathered | host.rs:13722 | pure on k's lists (could be ahead, I_Lim, small) |
| 0.197 | 24.0 | 8.2 | 0.519 | submit: the steps ended | host.rs:13673 | per submission: NO |
| 0.150 | 18.4 | 8.2 | 0.150 | submit: looking whether the flights block the reads | host.rs:13260 | small (< 0.15 ms/f), not classed |
| 0.148 | 2.2 | 68.8 | 0.148 | submit: the writers' bytes sent | host.rs:13741 | small (< 0.15 ms/f), not classed |
| 0.146 | 24.0 | 6.1 | 0.200 | submit: noting what is in the air | host.rs:13894 | small (< 0.15 ms/f), not classed |
| 0.146 | 24.0 | 6.1 | 0.146 | submit: the fence signalled (sent ahead) | host.rs:13885 | small (< 0.15 ms/f), not classed |
| 0.140 | 24.0 | 5.8 | 5.141 | submit: refreshes ahead of writes | host.rs:13535 | small (< 0.15 ms/f), not classed |
| 0.136 | 6.6 | 20.4 | 0.136 | resetting a host list | host.rs:14620 | small (< 0.15 ms/f), not classed |
| 0.131 | 24.0 | 5.4 | 0.131 | submit wait: an early front refresh on its ranges (LANE-PAR-2) | host.rs:13182 | small (< 0.15 ms/f), not classed |
| 0.130 | 24.0 | 5.4 | 0.130 | submit: the heap twin's ordering before its sync | host.rs:13288 | small (< 0.15 ms/f), not classed |
| 0.129 | 24.0 | 5.4 | 0.129 | copies in the card's memory: what changed | host.rs:10492 | small (< 0.15 ms/f), not classed |
| 0.108 | 24.0 | 4.5 | 0.388 | submit: waiting for flights it reads from | host.rs:13256 | small (< 0.15 ms/f), not classed |
| 0.090 | 24.0 | 3.7 | 0.090 | submit: the sent submission noted (sent ahead) | host.rs:13893 | small (< 0.15 ms/f), not classed |
| 0.076 | 5.6 | 13.5 | 0.230 | steps on the card: the list | card_steps.rs:1835 | small (< 0.15 ms/f), not classed |
| 0.073 | 24.0 | 3.1 | 0.073 | submit: the heaps' records begun early | host.rs:13218 | small (< 0.15 ms/f), not classed |
| 0.065 | 0.2 | 343.7 | 0.138 | submit: the write watch asked again (the plan fell) | host.rs:13514 | small (< 0.15 ms/f), not classed |
| 0.065 | 5.6 | 11.6 | 0.065 | steps on the card: the slots | card_steps.rs:1898 | small (< 0.15 ms/f), not classed |
| 0.064 | 53.1 | 1.2 | 0.064 | write watch: waiting to hold the range | watch.rs:2586 | small (< 0.15 ms/f), not classed |
| 0.064 | 24.0 | 2.7 | 0.064 | submit: the placed copies handed to their references | host.rs:13752 | small (< 0.15 ms/f), not classed |
| 0.054 | 7.7 | 7.0 | 0.054 | closing a host list | host.rs:14513 | 0.054 here: VICTORY_LIST_KEEP_OPEN is on; the 3.84 ms/f of the summary are other threads (recorders) |
| 0.053 | 5.6 | 9.4 | 0.053 | steps on the card: what holds their bytes | card_steps.rs:1690 | small (< 0.15 ms/f), not classed |
| 0.051 | 1.0 | 50.5 | 0.662 | the line: a present | behind.rs:1195 | small (< 0.15 ms/f), not classed |
| 0.042 | 24.0 | 1.7 | 0.042 | submit: the write-watch asking ended | host.rs:13679 | small (< 0.15 ms/f), not classed |
| 0.042 | 24.0 | 1.7 | 1.492 | submit: title bytes under flights' writes | host.rs:13483 | small (< 0.15 ms/f), not classed |
| 0.040 | 2.8 | 14.3 | 2.014 | the line: a submission | behind.rs:1195 | small (< 0.15 ms/f), not classed |
| 0.040 | 24.0 | 1.6 | 0.040 | submit: the written values listed | host.rs:13909 | small (< 0.15 ms/f), not classed |
| 0.037 | 1.0 | 36.7 | 0.037 | the frame meter | host.rs:19842 | small (< 0.15 ms/f), not classed |
| 0.033 | 24.0 | 1.4 | 3.192 | submit: copies in the card's memory | host.rs:13702 | small (< 0.15 ms/f), not classed |
| 0.031 | 266.3 | 0.1 | 0.031 | submit: the strict router warmed after the fills | host.rs:13600 | small (< 0.15 ms/f), not classed |
| 0.031 | 24.0 | 1.3 | 0.031 | submit: the slots that waited for a texture made ready | host.rs:13823 | small (< 0.15 ms/f), not classed |
| 0.027 | 24.0 | 1.1 | 0.618 | submit: gathering what to ask about | host.rs:13404 | small (< 0.15 ms/f), not classed |
| 0.020 | 23.5 | 0.9 | 0.020 | submit wait: the submission lock, held by another submission | host.rs:13178 | small (< 0.15 ms/f), not classed |
| 0.014 | 24.0 | 0.6 | 0.014 | submit: the texture read-backs and written values listed | host.rs:13906 | small (< 0.15 ms/f), not classed |
| 0.013 | 8.4 | 1.6 | 0.944 | submit: the preludes recorded, spread over threads | host.rs:2474 | small (< 0.15 ms/f), not classed |
| 0.013 | 242.1 | 0.1 | 0.013 | submit: a list's prelude uploads | host.rs:13604 | small (< 0.15 ms/f), not classed |
| 0.013 | 24.0 | 0.5 | 0.013 | submit: the strict router looks at the lists | host.rs:13190 | small (< 0.15 ms/f), not classed |
| 0.012 | 24.0 | 0.5 | 0.042 | submit: the batch of refreshes flushed | host.rs:13675 | small (< 0.15 ms/f), not classed |
| 0.010 | 24.0 | 0.4 | 0.353 | submit: waiting for the heaps' records | host.rs:13813 | small (< 0.15 ms/f), not classed |
| 0.008 | 24.0 | 0.3 | 0.091 | submit: the last refreshes | host.rs:13674 | small (< 0.15 ms/f), not classed |
| 0.006 | 24.0 | 0.2 | 0.006 | submit: the snapshots taken | host.rs:13695 | small (< 0.15 ms/f), not classed |
| 0.006 | 23.8 | 0.2 | 0.006 | submit: what shaders write through picked views declared | host.rs:13718 | small (< 0.15 ms/f), not classed |
| 0.006 | 24.0 | 0.2 | 0.006 | submit: the card told a submission was sent | host.rs:13890 | small (< 0.15 ms/f), not classed |
| 0.005 | 23.8 | 0.2 | 0.005 | submit wait: published submissions to be sent first | host.rs:13194 | small (< 0.15 ms/f), not classed |
| 0.004 | 24.0 | 0.2 | 1.711 | submit: steps given to the card | host.rs:13237 | small (< 0.15 ms/f), not classed |
| 0.004 | 1.0 | 3.7 | 0.004 | the line: a signal | behind.rs:1195 | small (< 0.15 ms/f), not classed |
| 0.003 | 24.0 | 0.1 | 0.009 | submit: snapshots | host.rs:13688 | small (< 0.15 ms/f), not classed |
| 0.003 | 13.9 | 0.2 | 0.003 | the line: a wait that is met | behind.rs:1195 | small (< 0.15 ms/f), not classed |
| 0.002 | 23.7 | 0.1 | 0.002 | submit: the pool views' aliasing mapped | host.rs:13818 | small (< 0.15 ms/f), not classed |
| 0.001 | 14.0 | 0.1 | 0.001 | lock wait: land::Pool turn (views / records / twin-sync pools) | land.rs:329 | small (< 0.15 ms/f), not classed |
| 0.000 | 3.8 | 0.1 | 0.000 | a fault looked at | watch.rs:9864 | small (< 0.15 ms/f), not classed |
| 0.000 | 0.1 | 0.1 | 0.000 | lock wait: heap_twin parts cache (read) | heap_twin.rs:5435 | small (< 0.15 ms/f), not classed |

Contract ids used: CP-A19 (design freedom: host work inside one submission may be reordered or parallel only if the result equals the sequential result in list order), CP-A25 (a submission reads every title write before its submit call; our writes are noted), CP-A2 sec. 3, WT-A19 (the journal), GX-A2 / GX-A6 (queue order; FIFO completion SILENT), GX-A8 / GX-A9 / CP-A5 (list and allocator resets), CP-A13 (descriptor heaps), LD (landings). "n/a" where a zone is not per-list work.

## 2. The list-steps fold, step by step (CODE, host.rs `run_deferred`, this worktree)
| step kind | what it does on the submitting thread | reads / writes | order-free between lists? |
|---|---|---|---|
| Refresh | `Batch::add` (ahead check, per-copy hull) | batch only | in effect yes (no title byte read until a flush), but cheap per step (GUESS ~20-50 ns, mostly hits in `ahead` with the front refresh on) |
| Fill | gathered (`wide_fills` default on): `push_fill`; done later spread | reads title memory at the flush | already spread at the flush |
| Texture | `texture_due_at` (dedupe), refreshed at a flush | batch | per texture buffer; spread at the flush |
| GpuWrite | `flush_one(copy)` then the copy's snapshot | per-copy host state | NO across lists for the same copy (snapshot before shaders write) |
| Copy | flush everything pending (`fill` + `title_wrote` / `title_written_at`), then a kernel copy into title memory, then journal / twin / card notes | WRITES title memory | NO in general (later fills/refreshes read it, CP-A19); YES for a run of consecutive copies that are disjoint, unaliased and have nothing pending after the first flush: BUILT |
| Placed | flush, `prepare` (bytes of the copy), twin note | reads and may write title memory | same rule could apply (next cut, I_Lim) |
| Run | flush, our code, ends the asking, twin | writes title memory where not told | NO (barrier): I_Lim (a run that told its range, WATCH-BOUND's `run_told`, could relax it) |
| Host | our code writing host memory only | reads a told title range | SILENT / unproven, not built |
| Plane | movie plane into own upload memory | reads title memory now | NO before earlier copies of the submission ran (it reads now) |

Why the cut is copies, not whole lists: (MEASURED) one list per submission holds 65 % of the time, so a list spread wins <= 5.4 ms/f even if lists were free; (CODE) lists are not free (rows above). Copies are the part of the heavy lists' unzoned time that is both large (answer line 4, GUESS-derived) and order-free under a test that needs no guess.

## 3. The change (branch max/list-steps 69a4d0136)
| switch | what | default | live? |
|---|---|---|---|
| `VICTORY_LIST_STEPS_WIDE=1` | sec. 2 row Copy: a run of >= 4 consecutive copies into title memory, not done on the card, destinations disjoint from every other destination and from every source of the run, no range shown at another address (`inplace::has_alias`), and nothing pending (fills, refreshes, textures, front spread) after the FIRST copy's own flush: the later copies' flushes run in list order (they read no title memory then: they only forget kept ranges), every write is marked (`copyengine::ours_writing_at`) before any byte moves, the copies run on `shadow::wide_each` (helpers + this thread, each copy whole on one thread), then the notes (`watch::wrote`, `heap_twin::wrote_through`, `shadow::send_copied`) in list order, then the marks end | 0 | launch |
Sites (CODE): `crates/victory-gpu/src/liststeps.rs` (switch, `plan`, `copy_spread`, counters, line); host.rs `run_deferred` (loop top: candidate, skip, plan; Copy arm: `admit_after_flush`, the spread; old copy in the `else`), `Batch::nothing_pending`; queue/behind.rs present: `liststeps::tick()`.
Off: `on()` is one cached load per list; the copy arm takes the `else` (the old statements unchanged); the loop now binds the `deferred()` guard to a name and drops it right after the loop (the old code held it as the loop's temporary: same span).
Title-visible: nothing moves out of the preparing of the same submission. No fence value, signal, flip, landing, list, or order given to the queue changes; every title-memory write is still made after the same flush and before the same ExecuteCommandLists. The bytes are the sequential ones (test). What differs inside the window: the copies of one run finish in any order among themselves (each writes bytes no other copy of the run reads or writes), the marks of our writes are wider (WT-A19 safe direction: a share is refused more, never less), and the journal notes come after the whole run instead of after each copy (concurrent askers on other threads could already see our pages dirty between a copy and its note in the old path; same class of window). Rules: CP-A19 KEPT (result = sequential), CP-A25 KEPT (no title write lost: the notes still all happen before the next step), GX-A2 / GX-A6 not touched, GX-A8 / GX-A9 / CP-A5 not touched (no D3D12 call moves). Copies with a title destination already run off this thread today (CODE: texback.rs:564 landing read-backs, queue.rs:984), so `copy_mapped`'s state (prot pins, journal, arch2) is global, not per thread.
Cost side (GUESS): a spread is one hand-out and a wake (~10-20 us, CHAIN-1's figure); `RUN_MIN` = 4 for that reason. EXA: no source states a global lock on concurrent `ReadProcessMemory` of one process (search: none decisive); how well 9 threads of kernel copies scale is U_Lim until the line's ms.

## 4. Tests (tools\lock, module only: `cargo test -p victory-gpu --lib -- liststeps --test-threads=1`)
- `logs\list-steps-1-test1.log`: 7 passed, 1 failed: `plan_admits_only_order_free_runs`, the test's brute-force oracle counted an empty copy as overlapping (the plan was right); oracle fixed.
- `logs\list-steps-1-test2.log`: **8 passed, 0 failed**: `liststeps::tests::off_by_default`, `plan_names_every_reason`, `plan_admits_only_order_free_runs` (4,000 random runs against brute force), `the_line_accounts_for_every_copy` (unaccounted 0; one more candidate shows 1), `a_spread_does_every_copy_once`, `a_wide_run_gives_the_sequential_bytes_and_is_counted` (DEVICE, RTX 5080, no NOT EXERCISED: a host list's steps = 40 disjoint copies, host step, 2 copies, host step, a chain of 5 each reading the one before; bytes equal the sequential result on and off; on: candidates 47 = spread 40 + few 2 + overlap 5, 1 spread, unaccounted 0; off: nothing counted), `the_sites_are_on_the_path` (source order in run_deferred + the line's caller), `host::refresh_tests::liststeps_a_ranged_flush_can_leave_work_pending` (the Pending refusal's reason exists: with WRITTEN_AT's ranged flush a fill stays pending).
- Must fail, `logs\list-steps-1-mutation.log` (source restored, the commit has no MUTATION line): M1 the wide path disabled in run_deferred (= the old code) + M2 the plan's source-over-destination check removed: **4 FAILED as required**: `a_wide_run_gives_the_sequential_bytes_and_is_counted` (M1: candidates 0, expected 47), `plan_admits_only_order_free_runs` and `plan_names_every_reason` (M2: a run whose source reads another copy's destination admitted), `the_sites_are_on_the_path` (M1: the site text changed).
- Not run: check.py (the conductor's), a release build. Target folder deleted at hand-back.

## 5. S3: what the thread can lose, what stays serial (ms/f from the capture, Tracy exe)
- Most it can lose by this change: upper bound 9.1 ms/f (= the 10.26 unzoned list-step time x 8/9, if all of it were copies in admitted runs spread over 9 threads; it is not: bookkeeping is in it too). Realistic ceiling ~6.1 ms/f (the derived ~6.9 ms/f in Copy+Placed arms x 8/9, Placed not covered by this switch). Expected: the share of copies that stand in admitted runs, unknown from the capture (U_Lim): the line's `done spread over threads` / `copies` and `the submitting thread stood X ms` answer it in one launch. For comparison: whole-list spreading is bounded at 5.4 ms/f (MEASURED, answer line 2).
- Stays serial after it (labelled):
  | what | ms/f (self, capture) | why serial | label |
  |---|---|---|---|
  | list steps other than admitted copy runs (lone / overlapping copies, Run, Placed, GpuWrite, bookkeeping) | rest of 10.26 | data order (CP-A19); a chain of copies is data-dependent (could be rewritten as copies from the first source: I_Lim) | I_Lim |
  | the write-watch asking | 4.91 + GetWriteWatch 2.49 | built ahead (LANE-PAR-1) but reflect16 runs WATCH_SHARE=check (shares nothing) | I_Lim (built, unjudged) |
  | front refresh | 3.66 | per-copy host state across submissions; LANE-PAR-2/3 built, PAR2=check in reflect16 | I_Lim |
  | ExecuteCommandLists + signal + noted | 1.92 + 0.15 + 0.09 | the order card and title observe (GX-A2, CP-A19); could move whole to one other thread in order | I_Lim |
  | the line's serve/join | 1.84 | the line itself | I_Lim |
  | refreshes listed / under others / counted | 1.31 + 0.73 + 0.45 | k-1's declared writes (LANE-PAR-1 stage 2) | I_Lim |
  | card-memory copies sent, sweep, card steps chosen | 1.07 + 1.02 + 0.94 | queue order / flights (CP-A19, LD) | I_Lim |
  | the host's Present | 0.40 | the flip (title-visible) | by design |
  None of these is shown to be a hardware wall (no H_Lim).
- Next cut after mine: `Step::Placed` and copy runs across list boundaries under the same disjointness plan (same test pattern), after one `VICTORY_PREP_SPLIT=2` run splits the 10.26 ms by step kind (existing instrument, MAX-PREPSPLIT-1: "list steps (count; ms with prep_split=2): copy n, placed n, ..."). In parallel, the existing unjudged `VICTORY_WRITTEN_AT=1` / `VICTORY_CHEAP_PREP=1` cut the flush at each copy of ours (never judged on the reflect profiles: no verdict found on the board; note they turn some admitted runs into `pending after the first flush`).

## 6. The next launch (MAX decides; exe of the next train). Lines to read
Arm: reflect16 + `VICTORY_LIST_STEPS_WIDE=1` (launch; A/B = one launch with it, one without, same scene). Nothing title-visible changes, so no check arm is needed; picture: no change expected.
- `a list's copies into title memory per frame (VICTORY_LIST_STEPS_WIDE=1, LIST-STEPS-1, N frames): copies C = done spread over threads S + on the submitting thread as before: in a run of fewer than 4 F, overlapping another copy of the run O, shown at another address A, something pending after the first copy's flush P + unaccounted U (must be 0); K spreads of M MB, the submitting thread stood W ms in them` (target victory_gpu::host, info, every 2 s).
  - PASS (engaged): U = 0 and C > 0 (C = 0 means NOT EXERCISED: no Step::Copy reached, or the switch not read). S/C is the covered share. S = 0 with F large = copies come one at a time (then the next cut is across lists/kinds); O large = chains; P large = WRITTEN_AT/KEEP_AHEAD in the profile.
  - The gain: W against the time those copies took before. A plain-run proxy: the frame line's `preparing` and `copies ... ms` (prep_copies_ms) should fall by about (copies' own time) - W; LANE_SPLIT's `working` likewise. Frame falls only if the lane stays the bound (CHAIN-1 model).
- Device / picture: no device removal; no "a copy of the title's" lost lines more than before.

## 7. Sources used (per source)
- Tracy: `tracy-csvexport -u -e` / `-u` of reflect16-20261207-063549 via tools\prof.py helpers; scripts `logs\list-steps-1-t9.py` (thread table), `-nest.py` (thread 9 events), `-an.py` (children, per-submission skew, k-thread bounds), `-an2.py` (lists by size). The summary .txt for the plots (`prep_copies_ms`).
- Code graph: `graphify explain run_deferred` and `copy_mapped` (snapshot): callers of `copy_mapped` with a title destination on other threads (texback landing, queue writes) confirmed by rg in the worktree; every line of run_deferred / Batch read in the worktree (the graph's lines are older).
- Contracts: CP.md (CP-A2, CP-A5, CP-A13, CP-A19 rows 66 and 100, CP-A25), GX.md (GX-A2, GX-A6, GX-A8, GX-A9). Kit: not opened (the rules needed are clear in the contracts; nothing title-visible changes).
- Exa: one search (search words only) on concurrent ReadProcessMemory in one process: nothing decisive (results untrusted); scaling is U_Lim until the line's W.
- Notes: CHAIN-1, SUBMIT-ZONES-1, LANE-FEED-1/2, LANE-PAR-1/2/3, MAX-PREPSPLIT-1, MAX-BATCH7/10 (WRITTEN_AT / CHEAP_PREP), read for consistency. Where I differ: the brief's framing "the lists' steps of a submission on several threads": whole lists are data-bound and their gain is capped at 5.4 ms/f by one dominant list (MEASURED), so the cut is inside the lists. "closing host lists 3.84": only 0.054 ms/f is on the submitting thread (LIST_KEEP_OPEN on); the rest is other threads.
