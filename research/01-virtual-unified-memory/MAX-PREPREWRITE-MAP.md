# MAX-PREPREWRITE-MAP: the per-frame preparation pipeline as it runs today (batch 9d)

Kit: GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`), the source of truth. This note has no kit text. Kit findings are cited only by their IDs in `W\build-gdkx-findings\docs\gdkx-findings\`: CL- for command-lists-and-resources, MEM- for memory-and-write-tracking, SY- for gpu-sync-and-fences and TH- for threads-and-cores.

Code: `W\build-max-batch9d` (exp/max-batch9d 453b55735), read only. All file:line references below point into `crates\victory-gpu\src\`.

## 0. Contract question 1, as it applies to each kind of restructuring

The question: what does the console promise the title about recording, submission order, descriptor and constant visibility, and CPU-write visibility? The answer decides which host-side preparation may be batched, parallelised, cached across frames, or moved off the critical thread.

| Restructuring | What the console promises (finding) | What we may do | What we may not do |
|---|---|---|---|
| Translate lists later, on other threads, or in batches | A list call only appends words. Heaps, constants, upload memory and indirect arguments are read when the list runs (SY-10; the reasoning in `list/thin.rs:1-27`). Root tables keep 32 bits (CL-4). | Translate any time before the submission goes to the queue, on any thread and in any grouping. Translations may be reused across frames when keyed on everything the GPU would read. | Read at translation time anything that D3D12 reads at the call: the arrays passed, and the target and depth views. Those must still be copied at the call, as `thin` does now. |
| Join, split or reorder host submissions | Each queue is FIFO. Only fences order engines and submissions. No flush happens at an ExecuteCommandLists boundary (SY-1, SY-2). | Use any number of host submissions, if each queue keeps its order and fence values keep submission order. | Signal a fence before the work queued ahead of it, or reorder within one queue. |
| Cache descriptor tables, constants or root state across frames | Descriptor records are memory, read when the draw runs. Nothing tells the runtime which slots changed (SY-10). | Cache when our own change check proves the record words, heap, handle, kind and list epoch are unchanged (the `table_same` rule). | Cache on the handle alone. Cache across a title write to the heap that we did not observe. |
| Refresh title bytes earlier, later, or on other threads | A CPU write is owed to the GPU from the next submission on, or from a list-side wait on a value the title writes. A write made after a submission is not owed to it (MEM-5, SY-7). The title owns reuse (SY-9). | Run submission N's refresh on any thread, at any moment after the title's submit call for N and before N's host lists run. Skip a range only with proof that nothing wrote it since (MEM-5, MEM-7: "unknown" means copy it whole). | Take N's bytes before the title's submit call for N without such proof. The title may still be writing them. |
| Land and copy back on many threads | Bottom-of-pipe means done; the values are visible after the release (SY-3). | Land in parallel, then publish fences and bottom-of-pipe writes after the join. This is already tested. | Publish "done" before every piece has landed. |
| Move work to more threads | The title gets 7 cores, and 12 of its logical processors run only title threads (TH-1). Priority and affinity follow plain Windows rules (TH-2, TH-4, TH-7). | Add threads where spare processors exist that the title does not have. With `OWN_CPUS=auto` on a 2-die CPU, that is die 1. | On a 6-8 core CPU with one cache, take the title's processors. There, extra threads only move the cost around. **Total CPU ms must fall.** |

## 1. Sources and method

**Logs.** `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\*batch9*\victory.log`. These are lean builds (no diagnostics). I took medians over steady frame lines (more than 4,000 draws and under 70 ms). The script is `prepstats.py`, in my scratchpad and not kept.

**Split of the submit thread's time.** The lean 9d build has no split of the submit thread's time. The split comes from the last diagnostics builds: batch 5 runs `20261130-040902` and `-034824`, which carry the "preparing per frame, the submitting thread" line and copystat. Their non-copy preparing was 12.9 ms, the same as 9d's 12.7 ms, so I use their shares as the 9d proxy.

**Prep-split note.** `W\MAX-PREPSPLIT-1.md` does not exist yet, and `build-max-prepsplit` has no changes at 453b55735. Section 7 lists what that build should measure to replace the estimates.

**Notation.** `[M]` is measured in a 9d or batch9 log. `[D]` is measured in a batch 5 diagnostics log and used as a proxy. `[E]` is my estimate from the code's structure.

### Per-run medians (steady frames)
| run | ms/frame | preparing | copies (MB) | non-copy | on GPU | copying back | draws | prep µs/draw | submit thread busy | title waits at present | thin calls / ms (all threads) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 9b-owncpus (121424) | 38.0 | 23.8 | 11.4 (60.7) | 12.2 | 2.0 | 9.6 | 6063 | 4.00 | 34.4 | 15.6 | 39.9k / 144.5 |
| 9c (122926) | 45.8 | 27.4 | 13.1 (61.9) | 14.4 | 0.7 | 10.8 | 5583 | 4.98 | 36.9 | 15.1 | 38.1k / 178.2 |
| **9d (123918)** | **38.0** | **24.4** | **11.5 (61.2)** | **12.7** | **1.7** | **9.5** | **5787** | **4.10** | **34.9** | **15.1** | **42.3k / 156.3** |
| 9f-mi (125250) | 37.5 | 22.9 | 10.6 (62.1) | 12.0 | 2.5 | 9.6 | 5625 | 4.07 | 32.7 | 12.9 | 41.3k / 152.3 |
| 9f plain (125754) | 42.2 | 25.3 | 11.2 (71.1) | 13.7 | 4.0 | 10.6 | 5487 | 4.64 | 36.9 | 15.4 | 42.1k / 143.2 |
| 9e (130838) | 39.7 | 26.3 | 12.0 (65.7) | 13.9 | 1.0 | 10.6 | 6306 | 4.28 | 33.3 | 14.3 | 41.5k / 157.8 |
| 9h (133201) | 38.3 | 26.4 | 13.0 (65.0) | 13.1 | 1.3 | 10.9 | 5654 | 4.75 | 35.4 | 15.0 | 41.6k / 167.0 |
| 9g-off (135606) | 37.0 | 23.6 | 11.2 (57.9) | 12.2 | 1.9 | 9.5 | 5306 | 4.39 | 33.5 | 14.5 | 38.3k / 144.8 |

More 9d lines, all [M], per frame:
- **Card's clock.** The card is idle 12.0 ms, of which **10.9 ms is idle behind the submitting thread**. The card is about 66% busy, which is about 26 ms of work.
- **Host submissions.** 17 host submissions carry the title's 35.
- **Relay thread.** It waits 17.7 ms for the card and 3.0 ms for fetches, and lands for 11.5 ms.
- **Land pool.** Merging takes 5.1 ms wall and 19.9 ms summed over 4 threads.
- **Heap-sync thread.** 5.7 ms, of which 1.8 ms is asking, 1.5 ms is reading and comparing, and 1.5 ms is making. The submitting thread waits 0.18 ms for it.
- **Table fills.** 0.79 ms in 8.0k driver calls.
- **Guards' lock.** 322 takes, waiting 3.6 ms summed over all threads.
- **Sent to card copies.** 25.5 MB in 600 runs; taking them off the CPU sides costs 1.69 ms.
- **Card-steps planning.** 0.61 ms.
- **Texture refreshes.** 4.3 ms over all threads.
- **Waits for new upload memory.** 0.98 ms.
- **Write faults.** About 12.3k per second, which is about 455 per frame; the process total is about 29k faults per second.
- **Title bytes put under flights.** 26.2k changed runs over 220 pages.
- **Lists in the air.** The peak is 141.

## 2. Threads and the critical path

Thread placement: with `OWN_CPUS=auto` on the 9950X3D, every thread of ours runs on die 1, which has 8 cores, 16 logical processors and a 32 MB L3. The title has die 0 (`cores.rs`, MAX-OWNCPUS-1).

```
title recording threads (die 0)
  list calls -> Front::put / put_with (list/thin.rs:99,111): words only
  every 1024 words -> hand_over (thin.rs:133) -> READY queue
  ExecuteCommandLists -> queue::behind::submit (queue/behind.rs:1125) -> LANE.push   (Job::Lists, folded)
  Present -> behind::present (behind.rs:1213) -> waits until the frame before has been SENT   [title waits 15.1 ms/frame here]
        |
        v
victory-list-0..7 (thin.rs:320, VICTORY_THIN_THREADS=8)      PARALLEL, but a GATE:
  Recording::run (thin.rs:249) -> translate (thin.rs:767)     the submit thread cannot take a submission
  -> real list methods -> draw.rs (per draw: bind, tables,     until all of its recordings are translated
     refresh/fill steps recorded into HostList::deferred)
        |
        v
victory-submit (behind.rs:1057, above-normal priority)       CRITICAL PATH: busy 34.9 of 38.0 ms
  Lane::serve/step/step_within (behind.rs:273/375/389)
  -> unfold (307) -> jobs_of/list::detach (1160) -> take_along joins (771)
  -> Job::go (830) -> Host::execute_parts (host.rs:9960) -> send_late (10008) -> Host::submit (10735)
       fans out to victory-wide-0..7 (shadow.rs:2247) and waits at each join   [CRIT-WIDE]
  -> Present job -> show_planes (queue.rs:1235) -> present_planes (host.rs:15267) -> execute_own -> Present
        |
        v
card: about 26 ms of work per frame; 10.9 ms idle waiting for victory-submit
        |
        v
victory-relay (host.rs:6504) + land pool x4 (land.rs:51, :406)   PARALLEL (copy-back; owned by the zero-copy team)
  relay_land (host.rs:9614), card_back (9783): merges, read-backs, bottom-of-pipe writes, fences
  coupled back to the critical path only through settles and relay_wait (1.6 ms/frame)
victory-late-wait (host.rs:6419): resets landed lists (land() 6399 -> list::recycle) [D] about 10-11 ms CPU/frame
victory-heap-sync (descriptor.rs:252): mirrors title heap records, 5.7 ms; the submit thread waits 0.18 ms
victory-aside (host/aside.rs:67): pass over heap buffer views, 3.3 ms; the list close waits 0.3-0.6 ms [D]
victory-ask-early (watch.rs:649, ASK_EARLY=2): [D] about 3 ms of write-watch asking ahead
victory-pipelines-N, victory-pipeline-prefetch, DirectStorage workers: not per frame at steady state
```

**What holds the frame.** The frame is held by `victory-submit`. It is busy 34.9 ms of a 38.0 ms frame, the card stands idle 10.9 ms behind it, and the title waits 15.1 ms at its presents.

**Ceiling on this PC.** The card does about 26 ms of work, and the title takes about 23 ms between presents (38.0 minus 15.1). Removing all of the submit thread's time would bring this PC from 38 ms to about 26 ms per frame.

**Weaker CPUs.** They lose more, for two reasons:
- The submit thread's serial work scales 1:1 with single-core speed.
- Our total CPU is large, and on a CPU with one cache it runs on the title's cores. The batch 5 copystat shows the process at 474 ms user plus 58 ms kernel per 43.8 ms frame, which is about 12 cores busy. Our own threads alone are about 7 cores (section 5).

## 3. Stage map

Path: **CRIT** runs serially on victory-submit. **CRIT-WIDE** fans out, and the submit thread waits at the join. **GATE** runs in parallel but can stall the submit thread. **PAR** runs off the path. **TITLE** is title-thread time.

### 3a. Title threads: recording, submit and present
| # | stage | file:line | data | locks | allocations | ms/frame | path |
|---|---|---|---|---|---|---|---|
| T1 | Writing a list call down: opcode, arguments and copies of pointed-to arrays | thin.rs:99 `put`, :111 `put_with` | per-list word Vec | none (the title gives one thread per list) | none; the Vec grows within its pooled chunk | about 0.3 µs/call × 42k calls ≈ 10-15 [E] | TITLE |
| T2 | Handing over 1024 words | thin.rs:133 | READY queue, WORDS pool | WORDS, READY and Recording.inner mutexes; WORK condvar | pooled Vec | 333 hand-overs/frame, small | TITLE |
| T3 | `allocate_upload` and external work (DLSS) | thin.rs:562, :500 | upload block | none | a Box per upload or external | small | TITLE |
| T4 | Submit: `thin::submitted` and `LANE.push` | behind.rs:1125, thin.rs:353, behind.rs:197 | `Arc<[Arc<Recording>]>` | LANE mutex | one Arc slice per submission | about 35/frame, small | TITLE |
| T5 | Present waits until the frame before has been sent | behind.rs:1213, :1224 (`SUBMIT_FRAMES=1`) | | LANE mutex and condvar | | **waits 15.1** [M] | TITLE (this is how the submit thread holds the frame) |
| T6 | Guard write faults (exception, open or protect) on title stores into guarded host-copy views | watch.rs (level-3 opening), map decouple | guard bits, views | GUARDS (mostly outside it with level 3 and `alias_protect_unlocked`) | none | about 455 opened faults/frame; at roughly 5-15 µs each, **≈ 3-7 ms of title CPU** [E] | TITLE |

### 3b. victory-list-0..7: translation, per call and per draw (GATE)

**Measured totals [M].** 42.3k calls in 156.3 ms per frame over all threads. That is 3.7 µs per call, about **27 µs per draw** at 5.8k draws, and about 7.3 calls per draw. In batch 5 the per-thread spread was even: about 25 ms in about 6.5k calls on each of 8 threads [D].

| # | stage | file:line | data | locks | allocations | share [E] | path |
|---|---|---|---|---|---|---|---|
| L1 | Recording::run: take a chunk, then decode the stream | thin.rs:249, :767 | the chunk | Recording.inner per chunk; BACKS, WORDS | none per call | about 0.1 µs/call | GATE |
| L2 | Every call: `with_state` | list.rs:152 | the list's draw State | **per-list State mutex, per call** | | about 0.05 µs/call | GATE |
| L3 | State calls: constants, tables, views, targets, viewports, heaps, barriers, all stored in State; `ensure_state`; title barriers | thin.rs:592-752, list.rs | State, the resource state map | State mutex; the list's `states` map | Vec growth for roots | about 6 calls/draw × about 1-2 µs ≈ **6-10 µs/draw** | GATE |
| L4 | Pipeline lookup | draw.rs:2128, pipeline.rs:761 (`make::ready`) | pipeline table | lock-free ready check | | <0.5 µs/draw | GATE |
| L5 | Textures picked by index, checked early | draw.rs:2257 → :3006 (and `heap_textures` :3453) | heap texture queue | heap and texture queues | | unknown; 0-3 µs/draw | GATE |
| L6 | Heaps, root signature and PSO set; `bind_pipeline` keeps the PSO | draw.rs:2272-2342, host.rs:12411 | the list's deferred `bound` and `kept` | deferred mutex; pipelines mutex on first use | COM AddRef; a String the first time per list | about 1 µs/draw | GATE |
| L7 | **Descriptor tables**: `tables()` hashes the table's record words (RecordHash over n×12 bytes of title heap memory), `fresh_tables` lookup, `alloc_dynamic`, CopyDescriptors | draw.rs:2350 → :4885-5100 | title heap slots, host heap, fresh_tables map | per-heap host slots; descriptor view table | a **`selected: Vec<u32>` per indexed group, per draw**; fresh_tables insert on a miss; ListCopies | table fills 0.79 ms per 8k calls [M]; the whole stage is about **4-7 µs/draw** | GATE |
| L8 | User data and root constants assembled; `host_word` | draw.rs:2381-2419 | State roots | | a `more` Vec only above 64 dwords | about 0.5-1 µs/draw | GATE |
| L9 | Root CBV, SRV and UAV views → `shadow::find`/`find_any` + `defer_refresh` / `defer_gpu_write`; memory directory | draw.rs:2420-2543, :2562 `root_uav`; shadow.rs:8204/8224 `lookup_with` | buffers BTreeMap; the list's deferred `copies`, `refreshed`, `gpu_written` | **`buffers_read` RwLock**, quick-find cache; **deferred mutex per view** | an Arc clone plus a Vec push plus a HashSet insert per step | about 2-4 µs/draw | GATE |
| L10 | Vertex and index buffers → `find_any` + `Shadow::refresh` → `defer_refresh` | draw.rs:2155-2212, shadow.rs:4611, host.rs:12500 | same as L9 | same as L9 | same as L9 | about 1-2 µs/draw | GATE |
| L11 | Targets and depth state, `twin_use` | draw.rs:2213-2243, host.rs:11972 | resource states, twins | twins and states mutexes | | about 0.5 µs/draw | GATE |
| L12 | Driver calls into the NVIDIA list (about 8-12 per draw, including the draw itself) | draw.rs:2194, 2211, 2308-2338, 2414, 5450 | | the driver's own | | about **2-4 µs/draw** | GATE |
| L13 | Constant and fill steps (`fill_scratch`, `defer_constants`, `defer_fill`) | host.rs:12452-12495 | deferred `copies` and `filled` | deferred mutex | a Vec push plus a map insert | [D] about 16k fills/frame | GATE |
| L14 | Heap-buffer pass, handed off to victory-aside | draw.rs:2763-2828 → host.rs:11785 | heap views | aside queue | a closure Box | 3.3 ms [M], aside; close waits 0.3-0.6 [D] | PAR → GATE at close |
| L15 | New host copies or windows and their memory (MakeResident) | host.rs:3385, shadow.rs:8897 | bufpool | mapping stripes (29k takes/s); entry burst | CreateCommittedResource about 86/s | waits for new memory 0.98 ms/frame [M]; MakeResident about 1 ms/frame [M] | GATE |
| L16 | Retire flush after each recording | thin.rs:341 `flush_retired` | the retired list | retire mutex | | small | GATE |

Rows L3 to L12 add up to about 15-30 µs/draw [E], against the 27 µs/draw measured. The prep-split build must measure this division (section 7).

### 3c. victory-submit: queue work, then `Host::submit` (CRIT)

Busy time is 34.9 ms per frame [M]. The batch 5 diagnostics split [D] gives the following; the 9d values are scaled by non-copy prep, which is 12.7 against 12.9.

**Before `started`** (not counted as "preparing"; about 4-5 ms in copystat's "waiting for the submission lock" [D])

| # | stage | file:line | data | locks | allocations | ms/frame | path |
|---|---|---|---|---|---|---|---|
| S0 | Lane: `step_within` heads, `unfold` → `jobs_of` → `list::detach`/`detach_parts`; take-along joins (`JOIN_PARTS=8`); `descriptor::preparing_put_at` | behind.rs:389, :307, :1160, :771, :495 | line entries | **LANE mutex, taken several times per step** | Vec heads; Detached Vecs | about 0.5-1 [E] | CRIT |
| S1 | `execute_parts`: `card_steps::cut_or_plan`, `free_cut`, `split` (recursive) | host.rs:9960-10006, host/card_steps.rs | the steps of every run | line() | `runs` Vec, part Vecs | part of 0.61 [M] | CRIT |
| S2 | The submission lock; streamline tags; AskBeside start | host.rs:10751, :10759, :10779 | | **`Host.submitted` mutex, held until the send** | | about 0 [D] | CRIT |
| S3 | `card_steps(...)`: plan which steps the card does | host.rs:10794 → card_steps.rs:1481 | steps, line | line() | plan Vecs | 0.61 [M] | CRIT |
| S4 | settle, `late_blocked`, `relay_wait` | host.rs:10805-10826, :4552 | line blocking set | line(); condvars | `blocking().clone()` | about 0.1 [D] (waits) | CRIT (wait) |
| S5 | `descriptor::begin_sync_heaps`: ticket to victory-heap-sync | host.rs:10831, descriptor.rs:244 | | SYNC_ROUNDS | | small | CRIT |
| S6 | `sweep()`, when nothing is in the air or on a timer | host.rs:10849-10867, :613 | residency | residency locks | | rare; spikes | CRIT |
| S7 | Fence read; **under-others planning**: `refreshes_for_submit` (a walk of every step) + `count_under_others` + `plan_from_writers` (REFRESH_FROM_WRITERS=1) | host.rs:10877-10907, :5753, :10506 | every refresh step; line `by_copy` | line(), shadow locks | Refreshed Vec; plan Vecs | **S5-S7 together ≈ 2.8 [D]** | CRIT |

**Between `started` and `prepared`** (SUBMISSION_US[0], the frame line's "preparing", 24.4 ms [M])

| # | stage | file:line | data | locks | allocations | ms/frame | path |
|---|---|---|---|---|---|---|---|
| P1 | `shadow::preparing`; **write-watch asking**: `asked_spans` (a walk of every refresh step with a ByCopy map), then `watch::ask_once` (kernel GetWriteWatch over the spans; guard answers for view memory) | host.rs:10911, :10931-10958, :4817; watch.rs:735, :361, :3188 | every refresh step; journal; guard bits | `list.deferred()` per list; Asking range holds; journal; GUARDS | ByCopy map plus a Vec per submission | **≈ 3.1** [D] (the walk about 0.2) | CRIT |
| P2 | **Title bytes under flights' writes**: `stale_under_flights` (a walk of every refresh step) → `merge_under_writes` (LATE_WAIT=2); `settle_stale`; `from_writers_checked` | host.rs:10972-10990, :4837 | refresh steps; pages under flights | shadow pending, flights and copied locks; line() | spans Vec plus a ByCopy map | **≈ 2.8** [D]; [M] 220 pages, 26.2k runs, 1.85 MB | CRIT |
| P3 | `air = line().written.clone()`; `fence_before_refreshes` | host.rs:10999-11007 | what flights write (about 140 lists in the air) | line() | **a clone of the flights' write set per submission** | small to 0.3 [E] | CRIT |
| P4 | **refresh_front**: `collect_front_spans` (a walk plus a ByCopy map plus a `touches` Vec of about 35k entries per frame) → `retain_changed` → `ask_ahead` → `wide_each_from` over spans and due textures → join | host.rs:11015-11016, :13954, :13720, :13759; shadow.rs:2420/2285 | Shadow `copied`, `pending`; journal; title memory; upload heap | per-copy locks; journal; GUARDS; wide jobs mutex | jobs Vec<Box>, Arc Done, Arc counters per fan-out | part of "copies" | **CRIT-WIDE** |
| P5 | **Steps loop**, `run_deferred` per list: Copy (7/frame [M]), Fill (deferred to `batch.fill`), Placed, Refresh → `Batch::add` (map), Run or Host callbacks, GpuWrite → `flush_one` + `writing`, Texture due, Plane fills; plus `list.prelude()` (records a state-patch list per run) | host.rs:11021-11028, :12996, :13801, :13821, :12190 | all steps; Batch maps; list `states`, `twins` | deferred mutex per list; states and twins mutexes | Batch: `refreshes` Vec, `index`, `textures`, `ahead`, `gpu_writes_seen` maps, all fresh per submission; prelude lists from a pool | non-copy part **≈ 3.7** [D] | CRIT |
| P6 | `batch.fill` (fills fanned out at 96 or more); `batch.flush` → `flush_all` (retain_changed ≤256 inline, `ask_ahead`, wide fan-out); `ask_once_end` | host.rs:11029-11032, :14113, :14162, :14180 | upload scratch; title memory | as P4 | as P4 | part of "copies" | **CRIT-WIDE** |
| P4+P6 | **"copies" in total**: the refresh fan-out (about 44 flushes/frame, about 9.8k batched refreshes, about 8.5k known to copy nothing, about 1.3-1.4k that copy or ask [D]) plus about 16k fills, 8 MB [D] | Shadow::update shadow.rs:5760 → `update_around` :5797; `nothing_new` :5836; `nothing_new_chunk` :6929; `copy_mapped` host.rs:14273 | 61.2 MB/frame copied [M] | | | **11.5 wall** [M]; about 26-38 ms summed over threads, plus about 5 ms of texture checks [D] | **CRIT-WIDE** |
| P7 | `take_snapshots` (wide_back off) | host.rs:11042, shadow.rs:2477 | | SNAPS | | 0.0 [D] | CRIT |
| P8 | `card_results_low` settle | host.rs:11054 | | | | in settles | CRIT (wait) |
| P9 | `passframe::prepared`; `picked::declare` + `writing`; `declared_writes` (a walk) | host.rs:11061-11066, :8029 | steps; picked ranges | picked locks | Declared Vec | part of P10 [D] | CRIT |
| P10 | **Copies in the card's memory**: `card_before` (or `card_take`); changed-run scan of CPU sides, 25.5 MB in about 600 runs plus about 130k scatter words into upload (1.69 ms [M]); about 227 hash and about 433 compare dispatches recorded; from-writers list sent; `placed_copy` | host.rs:11070-11095, :8552, :8602, :8650 | card copies; upload; plan | shadow and card locks | CardPlan; recorded lists | **≈ 3.9** [D] | CRIT |
| P11 | `drop(heaps_synced)` (waits for the heap-sync round); `descriptor::make_waiting` | host.rs:11145-11148 | waiting slots | SYNC_ROUNDS | | 0.18-0.5 [M]/[D] | CRIT (wait) |

**After `prepared`** (not counted as "preparing")

| # | stage | file:line | data | locks | allocations | ms/frame | path |
|---|---|---|---|---|---|---|---|
| X1 | **Send**: `ExecuteCommandLists` per part and for the compare, then `Signal`; `card_sent`; `readback_ranges`; `writes` clone | host.rs:11164-11205 | lists Vec | the submission lock (held) | `cuts`, `texture_back_ranges`, writes Vec | **≈ 1.5** [D] (17 host submissions) | CRIT |
| X2 | send_late tail: `memory::asked_sizes`, `writes_title`, **`prepared_ranges` (THROTTLE_PROBE=1, measurement only)**, line() push of the Flight, `joined`, `add_copy_writes`, throttle and probe flights with `card_steps::writers`; settle WHY_WRITES/READ/MOST; notify; land_on_helper poke | host.rs:10021-10104 | line; steps again | **line() mutex**; submission lock until 10084 | Flight; Vec clones; probe ranges | about 1-2 [E] | CRIT |
| X3 | Settles on this thread (waiting for the card and the relay) | host.rs:10268 | | | | **1.6** [M] | CRIT (wait) |
| X4 | **Present job**: `show_planes` → `present_planes` → copy list → `execute_own_marked` (a full `submit` of one list) → swap-chain Present; `Meter::frame` (the per-second log lines are written on this thread) | behind.rs:882, queue.rs:1235, host.rs:15267, :10208, :14861 | | all of the above | | about 0.5-1.5 [E], with a spike once a second | CRIT |

**Totals for victory-submit.**
- Preparing: 24.4 [M].
- Before `started`: S0-S7 ≈ 3.5-4.5.
- After `prepared`: X1-X4 ≈ 4.5-6.5, settles included.

Together that is about 34-35 ms, against **34.9 busy [M]**.

### 3d. Off the critical path (PAR); this is total CPU, which is what decides weak CPUs
| thread | stage | file:line | ms of CPU per frame | notes |
|---|---|---|---|---|
| victory-list ×8 | translation | 3b | **156** [M] | about 4 cores at 38 ms |
| victory-wide ×8 (plus submit) | refreshes, fills, textures | P4/P6 | about 26-38 [D] | wall on the critical path is 11.5 |
| land pool ×4 | merging what was fetched | land.rs:406 | 19.9 [M] | copy-back (zero-copy team) |
| victory-relay | fetches and landing | host.rs:9614 | 11.5 landing + 3.0 fetch [M] | copy-back (zero-copy team) |
| victory-late-wait | landed lists reset (`list::recycle`) | host.rs:6399, :6419 | about 10-11 [D] | driver Reset calls, COM releases, deferred clears |
| victory-heap-sync | title heap records mirrored | descriptor.rs:244 | 5.7 [M] | asking 1.8, reading and comparing 1.5, making 1.5 |
| victory-aside | heap-buffer view pass | host/aside.rs | 3.3 [M] | |
| victory-ask-early | write-watch ahead (ASK_EARLY=2) | watch.rs:649 | about 3 [D] | |
| title threads | guard faults (T6) | watch.rs | about 3-7 [E] | |
| texture refreshes (all threads) | read, hash, detile | texture.rs:1321 | 4.3 [M] | asking 1.1 |

**Our threads come to about 270-290 ms of CPU per 38 ms frame, which is about 7-7.5 cores of die 1's 8.** This number, more than the critical path, is why a 6-8 core CPU with one cache collapses. There, `OWN_CPUS=auto` asks nothing and these threads share the title's cores (TH-1, TH-7).

## 4. Allocation hot spots (per frame) [E]
- **Per draw, in translation.**
  - An Arc clone plus a Vec push plus a HashSet insert for each `defer_refresh` or `defer_gpu_write` (L9, L10, L13).
  - A `selected: Vec<u32>` per indexed table group (L7).
  - A `fresh_tables` insert on a miss.
  - A Box per upload and per external.
- **Per submission, 17 host submissions per frame.** These are all built fresh each time:
  - `lists`, `firsts` and `parts`;
  - the whole `Batch`, with 4 hash maps and 5 Vecs grown to about 10k entries;
  - the ByCopy maps of `asked_spans`, `stale_under_flights`, `collect_front_spans`/`front_spans` and `refreshes_for_submit`;
  - the `touches` Vec of about 35k entries per frame;
  - the `air` clone and `declared` Vec;
  - `Sent`'s `back`, `texture_back_ranges` and `writes` clones;
  - the throttle-probe ranges;
  - for each of about 44 fan-outs, a jobs Vec of Box closures plus Arcs.
- **Allocator effect.** 9f-mi (mimalloc) against 9f plain: prep 22.9 against 25.3 ms, and **4.07 against 4.64 µs/draw**. These come from different launches, so the comparison is suggestive, not judged.

## 5. Weak-CPU projection [E]
- **Floor from total CPU.** The process used about 12 cores-worth of CPU per frame in batch 5 [D], and our threads alone use about 7-7.5 (section 3d). On 6C/12T or 8C/16T with one cache, the title and our threads share about 7.5-10 core-equivalents. At this PC's per-core speed the CPU budget alone allows no better than about **45-60 ms per frame**. Per-core speed 20-30% lower pushes that higher.
- **The submit thread.** Its 34.9 ms of serial work becomes about 42-45 ms at 20-30% lower single-core speed, plus contention.
- **Wide pools shrink with the CPU.** The wide pool is `available_parallelism/4`, clamped to 2-8 (shadow.rs:2231). The land pool is the same divided by 4, clamped to 1-4 (land.rs:51). On a 12-thread CPU that is 3 wide workers, so the "copies" wall grows from 11.5 toward about 20 ms.
- **Translation.** 156 ms of CPU per frame cannot fit beside the title's own recording threads. The submit thread then waits at folded Lists, and the gate turns into a stall.

## 6. Top 8 hot spots

**Ranking.** By expected ms on the critical path at this PC (5.8k draws), with CPU ms where that matters.

**Overlap.** The critical-path figures do not overlap. Together with 1.6 ms of settles they sum to about the 34.9 ms busy time.

1. **The "copies" fan-out (P4/P6 refreshes plus about 16k fills): 11.5 ms wall, CRIT-WIDE.** It costs about 30 ms of CPU over 9 threads, with about 44 join barriers per frame.
   - Why it scales: every copying refresh pays a kernel write-watch asking or a guard answer, then a compare and a memcpy into the upload heap. That is bounded by syscalls and memory bandwidth.
   - The wall equals the longest piece per flush plus a wake-up per barrier.
   - The pool shrinks to 2-4 threads on 6-8 core CPUs.
2. **List translation per draw (L1-L16): 156 ms of CPU per frame, 3.7 µs per call, about 27 µs per draw.** Today it is a GATE costing about 0-3 ms of critical path.
   - It is the largest CPU consumer by far, about 4 cores.
   - It is pure single-thread work: per-call mutexes, hash and BTreeMap lookups, Arc and Vec traffic, and about 10 driver calls per draw.
   - Without spare cores it starves the title's recorders and the submit thread.
3. **Step walks and bookkeeping (P5 non-copy, plus P9's walks): about 4-4.5 ms, CRIT.**
   - Six to eight separate passes run over about 35k refresh steps and about 16k fills per frame. Each pass touches a hash map per step and rebuilds Batch and ByCopy maps per submission.
   - The walks inside P1, P2, S7 and X2 are counted in those items, not here.
   - P5 also includes `prelude()`, a state-patch list per run.
   - Why it scales: the work is bound by cache misses and allocations, so it scales with single-core speed and L3 size.
4. **Card-copy send-up (P10): about 3.9 ms, CRIT.**
   - It scans the CPU sides for changed runs, then moves 25.5 MB in about 600 runs plus about 130k scatter words into upload memory (1.7 ms).
   - It records about 230 hash and about 430 compare dispatches.
   - Why it scales: memory bandwidth, plus the per-run and per-driver-call overhead on one thread.
5. **The submit thread's tail (X1, X2, X4): about 3.5-4.5 ms, CRIT.**
   - ExecuteCommandLists and Signal for 17 host submissions (about 1.5 ms).
   - The send_late line and Flight bookkeeping, plus the measurement-only throttle probe.
   - The present job, including a full `submit`, the swap-chain Present and the per-second log lines.
   - Why it scales: serial driver and bookkeeping work, 1:1 with single-core speed.
6. **Pre-start planning (S0-S7): about 3.5 ms, CRIT.**
   - Lane unfold and detach, `cut_or_plan`/`card_steps` (0.61 ms), and the refresh-from-writers plan, which walks every refresh step against the flights' write map.
   - Why it scales: single-thread work that grows with lists in the air (cap 256) as well as with steps.
7. **Write-watch asking for the submission (P1): about 3.1 ms, CRIT,** plus about 3 ms ahead on victory-ask-early.
   - About 570 kernel askings over about 1.9 GB per frame [D], plus guard answers for view memory.
   - Why it scales: kernel transitions and page-table walks over gigabytes. These cost more on slower cores, and they depend on how much title memory is in use, not on draws.
8. **Title bytes under flights' writes (P2): about 2.8 ms, CRIT.**
   - About 220 pages compared and about 26k changed runs put into card copies per frame.
   - Why it scales: a fixed cost per run, about 0.1 µs, on one thread, which grows with lists in the air.

## 7. What the prep-split build (MAX-PREPSPLIT-1) must measure to replace the estimates
- **victory-submit busy, split by stage.** S0-S7, P1-P11 (P5 split into steps, `prelude` and `Batch` work) and X1-X4.
- **Translation per draw.** L2/L3 state calls, L7 tables (hash, lookup, CopyDescriptors), L9/L10 shadow lookups plus `defer_*`, L5 early textures, and L12 driver calls, each as µs per draw.
- **Fan-out shape.** Flushes per frame, pieces per flush, the longest piece per flush and the join wait. Do this for P4 and P6 separately.
- **The number of step walks per submission,** with their ns.
- **Allocation counts** per frame on victory-submit and on victory-list.
- **Process CPU per frame,** user and kernel, per thread group: title, list, wide, land, relay, late-wait, heap-sync, aside, ask-early. This makes section 5 a measurement.
- **One 6-core emulation run.** Our threads on 6C/12T including the title's: affinity on die 0 only, `OWN_CPUS` off. It gives the weak-CPU numbers directly.
