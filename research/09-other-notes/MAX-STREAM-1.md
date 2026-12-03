# MAX-STREAM-1: why a warm cache still pops in (streaming latency, kit first)

2026-11-30, MAX stream agent. Read-only analysis of `exp/max-batch4` (9464a134c) plus log-only counters on `exp/max-stream`
(worktree `build-max-stream`). No game launched, nothing pushed.
Kit: GDKX 10.0.26100.9661, `[kit-docs-root]/`
(paths below are relative to that folder: `DS\` = `[kit-dir:6293b636]\`, `REF\` = `[kit-dir:a01514bb]\`).
Logs: `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\20261130-030041-max-batch4-series-s-play` (WARM, 90 s of streaming)
and `...\20261130-025444-max-batch4-series-s-play` (COLD, 333 s). Both have `dstorage.log` (`VICTORY_DSTORAGE_LOG`), dstorage debug lines, `VICTORY_SHOW_AFTER=1`,
`VICTORY_DSTORAGE_PRIORITY=below`, `VICTORY_DSTORAGE_BOOST_MS=16`.

## Short answer

Yes, the title knows what to load and asks for it in time; the console would finish its requests within milliseconds and the GPU would read
the bytes straight from memory. On our side, the request itself is fast (median 5 ms from enqueue to done). The time goes in three places:
1. **The title's own page-mapping calls into us** (unmap + map per 64 KiB page, about 1 ms each, half of it waiting for our mapping lock).
   In the warm run's pop-in window they took 1.3-1.6 s of title thread time per second. The title's streaming thread then submits late
   (enqueue->submit p99 up to 415 ms) and polls completion late (average 0.23-0.67 s, longest 2.27 s). Its request rate fell from about
   100 statuses/s to 3-6/s, and DirectStorage dropped to 38-57 MB/s while the texture queue grew to 15,000 slots.
2. **Our texture side after the data is there**: the queue of textures picked by index holds 3,000-19,000 slots. Some due slots waited
   20-140 s (the "oldest written N frames ago" was 444-3,532 frames). Uploads come out of one pass on the recording thread, with a per-frame
   budget and a 4,096-slot cap.
3. **`VICTORY_SHOW_AFTER=1`**: every slot that gets a new texture shows the neutral texture until its upload's submission finishes. That is
   2,000-3,500 slots a second in steady free-roam, about 0.4-0.7 frame each. This is a deliberate one-frame flash and does not depend on
   streaming at all.

Our DirectStorage worker queue is the fourth item. In bursts, submit->start reaches p99 30-130 ms (longest 246 ms), where the kit's
real-time class says "straight to hardware". It is real, but smaller than items 1-3.

## Q1. The console contract (kit, in my words, with paths)

- **Priority classes** (`DS\directstorage-white-paper.md` "Priority", lines ~213-239; `[kit-ref:5a3510e6]`): low, normal and
  high share bandwidth by bytes, about 100:10:1. Real-time (value 2) counts as high in that weighting but skips the heartbeat pipeline: a
  submit sends every pending request to the hardware at once, with latency like Win32 or better, at about twice the CPU cost
  (white paper "Real-time queues", ~553-577). The normal pipeline's heartbeats add up to about 8 ms per single request (white paper ~78).
  **The title creates 17 file-sourced queues, all real-time (priority 2), capacity 4,159, auto-submit off (options=1)** (warm victory.log,
  `dstorage: queue source=0 capacity=4159 priority=2`). So the title asked for the lowest-latency class there is.
- **Completion order** (`DS\directstorage-overview.md` ~150-160, ~484-505; white paper ~84, ~176-195): notifications are FIFO per queue.
  A status, fence or event fires only when every earlier entry has finished, even though the hardware may reorder the reads. When it fires,
  **the data of every earlier request is immediately available**. The GPU can wait on the fence directly. There is no copy step between
  "status complete" and "GPU may sample it": console memory is shared.
- **Bandwidth** (white paper "Bandwidth" ~128-134; overview ~236-239): 2 GB/s of raw reads guaranteed over a 250 ms window, as both a lower
  and an upper bound. Decompression raises the delivered rate further. To saturate it, keep at least 16 MB in flight and enqueue about
  2 MB per ms (white paper ~537). Holding requests back has no benefit (white paper ~159). Size queues at about 2x the expected in-flight
  count. A full queue makes enqueue spin, which can cost several ms (white paper ~342, ~639).
- **Decompression** (overview "Decompression" ~93-101, ~510-530; `DS\directstorage-compression.md` ~78-120): dedicated hardware, applied
  zlib first, then BCPack, then swizzle. It uses a fixed internal work buffer and writes in place into the title's destination. A
  decompressed stream is at most 32 MiB. Memory-sourced real-time requests use the decoder before disk-sourced ones (overview ~180-186).
- **CPU**: DirectStorage work runs on the last two cores (white paper, CPU affinity; GDKX-FREEZE-1 Q2).
- **How titles request ahead**: the kit has no rule for the title's lookahead; the engine decides. Its only example engine is the SFS
  sample (`[kit-ref:82f0cb77]` ~108-118). There, a tile load takes "several frames". A tile is exposed to
  rendering (MinMip map update) only after load, decode and map are all complete, and until then the sample draws coarser mips. So the
  console design expects **title-side fallback to lower detail while a request is in flight**, and **full detail in the first frame after
  the title sees completion**.
- **What the title expects between "request" and "usable"**: a few ms of IO, then FIFO completion, then (its own choice) one or a few
  frames before it writes the descriptor or LOD that uses the data. After that, the GPU reads the bytes with no further step.
- **Kit silent**: what GTA's streamer does when a request is late; whether GPU caches need a flush after a DirectStorage write (no
  cache/coherency text in any `DS\` page); and the cost of `XMemMapPhysicalPages` (`[kit-ref:e9704767]`
  gives rules only: mapping over mapped pages unmaps them, and pages may be mapped several times with the same cache attribute).

## Q2. Our chain, step by step (`build-max-batch4` @ 9464a134c)

| # | Step | Where | What can delay it |
|---|------|-------|-------------------|
| 1 | Title `EnqueueRequest` / `EnqueueStatus` | `victory-hle\src\modules\dstorage.rs:1515`, `:1524` -> `queue_with` `:1691` | Full queue waits `:1712` (0 in both runs: `capacity_waits=0`) |
| 1b | Title maps the batch's pages (inside its submit, before ours) | `xmem.rs` `XMemMapPhysicalPages` (GDKX-FREEZE-1: `xmem.rs:1349-1403`, mapping lock as writer `watch.rs:3996-4023`, whole-view unmap+map `watch.rs:3829-3838`) | Windows unmap/map syscalls plus the **mapping lock, waiting for texture-refresh readers** (`M` lines) |
| 2 | Title `Submit` | `dstorage.rs:1757` -> `Lanes::submit` `:1063` | none (enqueue->submit is the title's own time, mostly step 1b) |
| 3 | Scheduler picks a read | `Lanes::start` `:1018`; weights `COST=[100,10,1]` `:647`; class `priority.clamp(-1,1)+1` `:1102` (real-time is handled as high, which suits this title: every queue is real-time); staging 32 MiB `:649`, `:1028` | `staging_waits` (0 in both runs) |
| 4 | A worker takes it | 32 workers = `available_parallelism` `:746`; `VICTORY_DSTORAGE_PRIORITY=below` -> BELOW_NORMAL `:750-764`; `VICTORY_DSTORAGE_BOOST_MS` `:913-922`, applied `:940-953` **only after a worker has taken a job** | Below-normal threads not scheduled while the frame's threads run (the queue waits ~100 ms while `busy_workers` is 1-10 of 32) |
| 5 | Read / inflate / BCPack | `execute` `:1907`; `read_into` `:2073` (8 retries); `inflate` `:1968` (zlib-rs); `bcpack::decode` `:1951` | BCPack p99 27-28 ms, longest 364 ms (cold) |
| 6 | Write into title memory | `into_destination` `:2125`: an address opens its guards first (`kernel_writing` `:2134`); pages go through `page_list` `:2269` (up to 1.5 s for unknown pages) and `into_pages` `:2176` (`page_window`, or `write_physical` with 12 retries, about 1.5 s) | Faults on paged-out pages; retries |
| 7 | Write tracking sees it | pages: `xmem::pages_written` `xmem.rs:1311` -> `kernel_will_write` `watch.rs:4105` -> `writing` -> `written_unseen` `watch.rs:992` -> `descriptor::host::remapped` `host.rs:1049` (range kept for the next pass); address: `dstorage.rs:2142-2145` likewise | Immediate (one mutex push); `VICTORY_STREAM_NOTICE` default on |
| 8 | Status written (FIFO) | `Lane::flush` `:1122` (kit-correct: waits for every earlier read) | One slow read holds the rest of its batch |
| 9 | Title sees completion | `is_complete` `:601` (the title polls; it uses no events: `events_queued=0`) | **How often the title's streaming thread gets to poll** |
| 10a | Texture read through a table | the draw -> `texture::upload_from` `texture.rs:767` -> staging refresh at list submission `refresh_in` `texture.rs:1311` / `refresh_timed` `:1343` (write watch / guards say what changed) | Frame-time cost on the recording/submit thread (texture refreshes 30-157 ms per frame at peaks) |
| 10b | Texture picked by index | heap pass `draw.rs:3374`, once a frame; takes the step-7 ranges `texture_slots_remapped` `host.rs:2326` -> due at frame+1; budget `staging_budget_per_frame` `draw.rs:6385` (256 MiB on 16 GB) x `prefetch_limit`, 250 ms `:3545`, catch-up x3 at >=1024 due `:3552`, **at most 4,096 slots** `:3483`; order `TextureQueue::due` `host.rs:1320` (looked-before first, then newest/oldest in turns); unmapped memory backs off 1, 2, 4 ... up to about 4 s `host.rs:1366`, `draw.rs:3527` | Backlog; LIFO-ish order starves the middle; one thread |
| 11 | Shown | `VICTORY_SHOW_AFTER=1` `host.rs:430-438`, `texture_slot_show_after` `:2691`: neutral texture until the upload's submission has finished | >= 1 frame of neutral on every newly shown texture |
| 12 | Present | `frame::before_present` `frame.rs:488` | frame time |

## Q3. Measured, step by step (tonight's two runs)

DirectStorage, from `dstorage.log` (`R`/`S`/`P`/`M` lines; my parser is in the scratchpad, not committed):

| Step | WARM p50 / p99 / max (ms) | COLD p50 / p99 / max (ms) | Console |
|------|------|------|------|
| enqueue -> submit (title; mostly its map calls) | 0 / 256 / 415 | 0 / 92 / 229 | title's choice; maps are cheap (kit silent on cost) |
| submit -> worker start (our queue) | 2 / 85 / 128 | 2 / 115 / 246 | ~0 (real-time: straight to hardware) |
| start -> done (read, inflate, write) | 0 / 6 / 180 | 0 / 8 / 364 | ms (2 GB/s raw) |
| enqueue -> done | 5 / 277 / 438 | 5 / 163 / 417 | a few ms |
| status entry enqueued -> written | 1 / 42 / 189 | 1 / 76 / 403 | a few ms |
| status written -> title looked | 0 / 320 / **2,269** | 1 / 116 / 531 | the title's poll |

Requests: WARM 130,699 (9.1 GB written) in 90 s; COLD 332,586 (24.7 GB) in 333 s. Batches: p50 6 commands, p90 156, longest 3,677.
Peak 5-s throughput was 615 MB/s (warm) and 412 MB/s (cold), against the kit's 2 GB/s raw plus decompression. The backlog of submitted
but not started requests peaked at 3,619 (start) and 2,276 (world entry), with all 32 workers running.

Timeline, WARM (5 s windows from the first request; fps = freeze-counter min-max; map = title mapping call ms per 5 s, of it lock wait):

| t (s) | fps | DS MB/s | sub p99 | queue p99 | map ms (lock) | statuses seen (poll avg / max ms) | tex queue slots / due / waiting for memory / oldest due (frames) | neutral slots |
|---|---|---|---|---|---|---|---|---|
| 25 | 146-480 | 615 | 24 | 65 | 599 (92) | 518 (4 / 43) | 1,748 / 5 / 1,732 / 18 | +12,749 |
| 30 | 0-12 | 161 | 102 | 37 | 860 (258) | 77 (27 / 223) | 2,999 / 1,530 / 1,337 / 1 | +3,931 |
| 35 | 14-18 | 96 | 111 | 8 | **4,379 (2,039)** | 122 (23 / 433) | 11,567 / 444 / 8,809 / 58 | +4,848 |
| 40 | 16-22 | 100 | 315 | 30 | **4,551 (2,377)** | 31 (234 / 874) | 11,954 / 531 / 8,943 / 176 | +9,479 |
| 45 | 10-22 | 38 | 1 | 28 | **6,652 (3,720)** | 13 (668 / 2,269) | 9,151 / 561 / 7,659 / 177 | - |
| 50 | 17-25 | 57 | 325 | 22 | **5,835 (3,292)** | 17 (490 / 963) | 9,630 / 867 / 8,345 / 177 | +11,500 |
| 55 | 2-28 | 182 | 415 | 24 | 2,805 (1,349) | 99 (36 / 385) | 15,484 / 3,601 / 10,454 / 444 | +14,049 |
| 60 | 12-25 | 118 | 161 | 23 | 3,427 (1,643) | 165 (12 / 320) | 14,827 / 1,534 / 11,934 / 17 | +5,960 |
| 65-90 | 27-40 | 17-66 | 4-35 | 2-12 | 78-1,055 | normal | 8,004 -> 3,403, oldest due 137-537 | +17k-33k per 5 s |

- In the heaviest mapping seconds (warm t+46..55) each second had about 1,600 calls and 1.3-1.6 s of mapping time. Of that, 0.6-0.9 s was
  lock wait, and 1,500-1,900 Windows unmaps took 0.7-0.8 s (about 0.45 ms each). Cold t+140..153 is the same pattern (1.1 s/s, about
  0.5 s lock wait).
- The windows with heavy mapping are exactly the windows where the title submits late, polls late and requests little. Outside them,
  enqueue->submit p99 is 1-35 ms.
- Texture side in steady free-roam (cold t=160-330, fps 20-27, DirectStorage only 1-60 MB/s): the queue still holds 3,000-7,600 slots, of
  them 400-4,000 waiting for their memory. The oldest due slot is often 137-537 frames old and reached 1,843 and 3,532 frames.
  `SHOW_AFTER` put about 11,000-18,000 slots per 5 s on the neutral texture (0.4-0.7 frame each, longest 4 frames). **This is pop-in with
  a warm cache and no streaming pressure.**
- Texture refresh time per frame (all threads) peaked at 30-44 ms (warm) and 50-158 ms (cold, world entry), against 3-8 ms in steady
  play.

## Ranking: what breaks the console contract most

1. **The title's mapping calls are slow (unmap + map per page, and our mapping lock behind texture refreshes).** This is the biggest
   lever in the warm run. It slows the title's whole streaming loop: late submits, late polls, few requests, and the texture queue swells
   at the same moment. The kit states no cost but treats a map as a page-table edit; the title maps a whole batch inside its submit
   (`dstorage.rs:1541-1549`). Evidence: warm 35-60 s table; GDKX-FREEZE-1 Q2/rank 2 (same lock, freeze run).
2. **Index-picked texture queue: backlog, LIFO-ish order, 4,096-slot cap, one pass a frame on the recording thread.** Slots due for
   20-140 s; 3,000-19,000 queued. The console has no such step.
3. **`VICTORY_SHOW_AFTER=1` neutral flash**: 2,000-3,500 slots a second, at least 1 frame each, even in calm play. It is a safety switch
   (page faults on textures shown while being made, `host.rs:430-434`). The console has no such step.
4. **Our worker queue for real-time lanes**: p99 30-130 ms in bursts, peak 615 MB/s, because the workers start below normal and the boost
   only lifts a worker after it has taken a job. The kit says real-time requests go straight through.
5. Read/decode itself: fine (p99 4-11 ms; BCPack p99 28 ms, longest 364 ms). Not a lever.

Not measured here: the idle let-go of staging buffers (`texture.rs:546`, re-upload plus `SHOW_AFTER` when you come back to an area), and
the keep rule from WORKBOARD 02:39 (fix queued elsewhere).

## Fixes proposed (each behind a switch, default off)

1. **Map calls**:
   (a) Replace a mapped page in place instead of unmap + map of the whole view (`watch.rs:3829-3838`): split the placeholder once and
   remap only the changed 64 KiB.
   (b) Join adjacent unmaps into one `UnmapViewOfFile2` per run.
   (c) Make the title's map call not wait for texture-refresh readers. Readers already copy through `copy_mapped`, which tolerates
   unmapped pages, so the writer can mark the pages "going" and let readers that see the mark drop the look. Alternatively, release the
   read lock between texture refreshes in `refresh_group` (`texture.rs:1213` holds one take for the whole group, `VICTORY_REFRESH_BATCH`).
   Judge with the `M` lock-wait column and enqueue->submit p99.
2. **Streamed-in slots first**: in `texture_slots_remapped` (`host.rs:2326`), slots whose memory a DirectStorage write just covered
   become a class served before "looked before" and "fresh", due at once (not frame+1). Add a separate cap so the 4,096 cap cannot starve
   them. Optionally age-weight the fresh class, so a due slot older than N frames goes first.
3. **`SHOW_AFTER` only where it protects**: show neutral only when the host texture object was created in this frame (the fault case
   n08/n11/n15). When it is an existing host copy being refreshed, or `keep_old_view` holds, keep the old view. Count both cases.
4. **Real-time lanes at normal priority from the start**: with `PRIORITY=below`, run lanes of class "real-time/high" on 2-4 reserved
   normal-priority workers (the console also dedicates 2 cores), or boost when the submitted backlog exceeds N rather than after a job has
   waited. Judge with submit->start p99 < 16 ms.

## The counter (implemented, log-only): `VICTORY_STREAM_TRACE=1`

Branch `exp/max-stream` (worktree `build-max-stream`), commit **bec82db5f** on top of `exp/max-batch4` 9464a134c. Targeted tests pass
(`victory-gpu` `stream_trace::` 2/2, `victory-hle` `statuses_complete_in_order_with_the_first_failure` 1/1). No exe built. Unset = old path (every hook first checks a `OnceLock`
bool).
- `victory-gpu\src\stream_trace.rs` (new): pending done-requests in an interval map by destination address.
  - `request_done` (hle side, after a successful `execute`): records enqueue->submit, submit->start, start->done and enqueue->done, and
    keeps the destination ranges (an address, or every title address showing the destination pages, via `xmem::shown_at`).
  - `covered(at,len)`: called from `Staging::refresh_in` (`texture.rs`) when a refresh read or hashed the texture's memory. It closes the
    pending requests under it (done->refresh). A refresh runs when the first list that samples the texture is submitted, or in the
    index-picked pass, so this stands for "the first draw that samples it was submitted".
  - `presented()`: called from `frame::before_present`. It closes the refreshed requests of this frame or earlier
    (refresh->present, enqueue->present).
- Every 5 s, one info line at target `victory_gpu::host` (already enabled in the launchers): `stream trace (VICTORY_STREAM_TRACE=1), last
  5.0 s, ms: enqueue->submit n.. p50.. p99.. max..; ...; refresh->present ...; enqueue->present ...; requests done N (M ranges),
  refreshes that covered one K, pending P (not seen by a texture in 10 s: A, dropped D), waiting for a present W`.
- Caps: 262,144 pending (the rest are counted as dropped); 131,072 samples per step per window; pending requests age out after 10 s.
  Those are meshes, buffers or textures nothing drew, and the "not seen" count says how many.
- Caveat: any refresh that looks at the bytes counts, including a hash that found them unchanged. Textures filled on the card
  (`card_steps`) or by copies never pass `refresh_in`; they show up as "not seen".
- hle side: `dstorage.rs` `stream_trace_done` (new), `Note::enqueued` / `Note::submitted` keep their `Instant`s when the trace is on.

**Run to answer it** (for main to batch; not a run of its own): any launcher that loads free-roam, with `VICTORY_STREAM_TRACE=1` and
`VICTORY_DSTORAGE_LOG=<run>\dstorage.log`. Drive fast for about 60 s after world entry. The answer is in the first 6-12 lines after the
world appears: done->refresh p99 (our texture side) against enqueue->done p99 (our IO side), the share "not seen in 10 s", and
refresh->present.
