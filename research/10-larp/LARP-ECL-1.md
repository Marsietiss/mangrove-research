# LARP-ECL-1: what Larp does inside the title's ExecuteCommandLists, and whether it holds the frame

Agent: LARP-ECL-1 (Opus 5.5), 2026-12-10 ~07:xx. Read-only research, no build, no game.
Exe `Desktop\Larp\bin\larp-ck2.exe` + `larp-ck2.pdb` (pdb matched: dbghelp `PdbUnmatched 0`); source `W\larp-cache-key2` @ 53253e4 (line numbers below are from that tree).

## 0. Short answer (read this first)

1. **The title's submit thread is tid-54360** (it calls both `queue::execute` and `queue::present`). When it is inside Larp it is mostly in **`Host::submit` → `small_and_heap_send` → `copy_send_refs` → `copy_stream::Runs::emit`**: about 9,300 `CopyBufferRegion` calls a frame for the fed graphics heap (the copy-queue line in the same window says so), half of those samples inside the NVIDIA driver. That is 10 of its 14 Larp samples (section 1).
2. **The ~5 ms is real CPU on the title's submit thread** (4.9-5.4 ms/frame at ~6,700 draws, 6.5 ms at ~8,800). It is "preparing" (3.4-4.2, MEASURED) plus ~1.2-1.5 ms that the preparing counter leaves out: lock, sweep, plan, the driver `ExecuteCommandLists` itself, the bookkeeping after it, and the queue side (section 3).
3. **But the measured windows do not show it holding the frame.** In every gameplay window with CARD_TIMES, our submissions reached the card **~10.4-11.1 ms before the list ahead of them ended** (MEASURED, cardzones "sent before that, by 10.88 ms on average"). The card stood waiting for an unsent submission only **0.09-0.34 ms a frame** (MEASURED "between lists: a submission not yet sent"; 0.66-0.99 in a few seconds after scene changes).
   At the n0610 spot (~6,700 draws) Reflex slept **10-13 ms a frame** before the game tick and the card was 97-99% busy. So the card was the limit there and the CPU had ~10 ms to spare (MEASURED).
   At the n0650 ABAB spot (~8,300 draws) Reflex slept 0 and the card was 94.5-96% busy, which leaves **~1.0-1.4 ms a frame of card idle** (MEASURED). Who caused that idle is not logged at info (U_Lim), and the section 5 experiment answers it.
   So the ECL route can buy at most that idle time at these spots, unless the submit thread's ECL also delays the title's own next work (U_Lim).
4. **Why the GPU savings did not reach frame time (correction to the premise, MEASURED from the same logs):**
   - In the n0650 ABAB the card's own time did **not** fall: by the card clock (frame × busy share) it was a1 20.7 / b1 20.7 / a2 20.5 / b2 20.4 ms. The -0.6 ms denoiser saving (seen with CARD_TIMES at the n0610 spot) did not show at the dusk waterfront spot, so that ABAB did not test whether the CPU holds the frame.
   - In the plain n0610 arms the shader switches gave about -0.3 ms by the card clock (4plain 21.8 → 5plainsh 21.5 ms), not -1.1.
5. **Routes, ranked by expected effect at the frame (section 4):**
   - **R1:** make the fed-heap copy recording cheaper: `LARP_HEAP_COALESCE=1` is already in ck2 (needs the user's word, see below), or port [upstream #2456](https://github.com/larpcity/larp/pull/2456)'s GPU scatter.
   - **R2:** take `Host::submit` off the title's thread: upstream [larpcity/larp #1959](https://github.com/larpcity/larp/pull/1959) `LARP_ASYNC_SUBMIT`, or the same mechanism as our `VICTORY_ASYNC_SUBMIT` (`crates/victory-gpu/src/queue/behind.rs`, in our tree since the import 1b2678649 / 75e590bac, origin fxceless/victory-fork f85101b6).
   - **R4:** deferred list translation ([upstream #3863](https://github.com/larpcity/larp/pull/3863) `LARP_DEFER_LISTS`): Larp's record-time translation is most of the non-waiting samples on the title's recording workers.
   - **VIctory's "1.6 ms, was 25 ms" is not portable as a new mechanism.** In run 20261208-104122 the title's wait at presents fell because our submitting thread got faster after we ported Larp's own path (VICTORY_LARP_PATH). VIctory already had the async lane, and Larp ck2 already has Larp's path.
6. **Queue log target:** the line is `tracing::debug!` in `crates/larp-gpu/src/queue.rs:678` (and `:717` for the console-queue variant), module `larp_gpu::queue`. The filter must be **`larp_gpu::queue=debug`**. `larp_gpu::queues` is not a prefix of `larp_gpu::queue`, so EnvFilter matched nothing: n0700-q1.log has 0 DEBUG lines. The queues are made at boot, so the lines come before the title screen.

## 1. The stack capture, symbolized (n0700-q1)

**How it was done:** `dbghelp.dll` from `C:\Program Files (x86)\Windows Kits\10\Debuggers\x64`, loaded by Python ctypes as in STALL-STACKS-1.
- The Debuggers folder is added with `os.add_dll_directory`; without it dbghelp could not load its helper DLLs and every lookup failed (error 126).
- The exe was loaded at 0x140000000 with a read-only copy of the pdb named `larp.pdb` (the CodeView name inside the exe) in the session scratchpad. All 343 distinct `larp-ck2+0x…` frames resolved to function + file:line.
- The title image `larp-image-b99f876b74d4a77f`, NVIDIA and system DLLs have no pdb and stay as module+offset.

**Files written:**
- `logs\prof\n0700-q1.symbolized.txt`: the capture, each larp frame followed by `= function [file:line]`.
- `logs\prof\n0700-q1.by-thread.txt`: per thread, samples split into Larp running / Larp waiting / title-or-other running / title-or-other waiting, Larp entry points and innermost functions.
- `logs\prof\n0700-symbolize.py` and `logs\prof\n0700-aggregate.py`: the scripts.

**SAMPLED WINDOW.** 100 passes over 149 threads in 10 s, each pass suspending threads ~40 ms. Stacks are cut at 16 frames. Shares below are proportions of samples, not ms; they do not replace the log's timers.
On tid-54360 the sampled Larp share (14%) is below the framewaits timer for the same window: ECL 6.5 of 24.4 ms = 27%. The sampler under-counts short busy stretches between long waits. U_Lim which share is right; the timer is the measurement.

### The busy threads, rewritten (MEASURED samples; "wait" = top frame is a kernel wait or sleep)

| thread | role | samples | when not waiting, in Larp: |
|---|---|---|---|
| **tid-54360** | **title's submit/present thread** (title image +0x24821e3 calls `queue::execute`, +0x24824c7 calls `queue::present`) | title-wait 78 (WaitForSingleObject at title +0x4e7f358, waiting for work), **Larp running 14** | `queue::execute` (queue.rs:779) → `release_held` (:558) → `drain_held` (:383) → `Host::execute_late` (host.rs:10800) → `Host::submit`, then:<br>- **10** at `submit:11350 small_and_heap_send` → `copy_send_refs` (8511) → `copy_stream::Runs::emit` (copy_stream.rs:56). Of these, 7 inside `D3D12Core`→`nvwgf2umx` (the `CopyBufferRegion` calls) and 2 in the sort of `emit`.<br>- 2 at `submit:11335 shadow::object_written` → `owned_upload` → `safecopy::read` (copying title bytes of buffer objects).<br>- 1 at `submit:11312 texture_send` (driver).<br>- 1 at `queue::present` → `Host::present` (host.rs:17486) → OptiScaler/FSR in WINMM. |
| tid-42228, 26752, 52408, 17796, 25380, 48508, 14324, 27956, 43956, 54960, 40288 | title render **recording workers** (`list::execute_indirect` and friends called from the title image) | title-wait 55-65, title running 0-6, **Larp running 3-9 each** | Record-time translation: `list::execute_indirect` (list.rs:2463) → `draw::State::execute_indirect` (draw.rs:7311) → `prepare_for` (:3182) → `bind` (:3446/:3560) → `stage_lists` (:5684) → `list_entry` (:6449) → `readable` (:7777) → `HostList::hold_copy` (host.rs:13385); `list::state::dispatch` (list.rs:2371) → `draw::State::dispatch` (draw.rs:4490); `heap_events::written_back` (heap_events.rs:187) → `heapfeed::written` (heapfeed.rs:995), including **`Mutex::lock_contended`** waits (heapfeed lock). On these threads Larp is most of the time that is not a title wait. |
| title-main | title's main/game thread | 93 waiting | waits inside the title (+0x23cf735) under `hooks::ingame_ticking` (hooks.rs:1299); not in Larp work |
| tid-25828 | Larp subrender | 79 Larp-wait, 10 running | `subrender::run_phases` |
| larp-land | Larp lander | 90 wait, 10 running | resets landed lists: `Built::reuse`, `RawTable::clear`, `list::recycle`; **already off the title thread** |
| larp-relay | Larp relay | 97 wait, 3 running | lands flights; off the title thread |
| tid-27828 / 29796 / 43348 / 37976 | title sleepers | 87-100 asleep | `framewaits::title_sleep` (framewaits.rs:265) under `waits::sleep_from` = the title's own Sleep calls: asleep, not working |
| tid-38904 | audio | | `XApuEnqueueCommand` / `XDspSubmitCommand` (opus, convolution) |
| tid-49596 | streaming | | `pieces::create`, `mips::init_loaded`, `pager::decommit_at` |

Across all threads, running (not waiting) Larp samples by entry point:
- **Recording translation** (`execute_indirect` 30, `dispatch` 7, `graphics_table` 3, `drawpacket_built` 10, `table_filled_gfx` 3, …): ≈ 60 samples ≈ 0.6 of a thread's time summed over the workers.
- **The submit path** (`queue::execute` / `release_held` / `execute_late` / `submit` / `present`): 14.

## 2. The path from the title's ExecuteCommandLists to the host submit (CODE, larp-cache-key2 @ 53253e4)

| # | stage | file:line | per call / per list / per draw work | thread |
|---|---|---|---|---|
| 0 | **Recording** (not in ECL): each title draw/dispatch is translated as recorded: state bind, descriptor staging, host-list commands | list.rs:2463 `execute_indirect`, :2371 `dispatch`; draw.rs:3182/3446/5684/7311; list.rs:961 `close` | per draw: bind, table staging, readable checks, `hold_copy` of copies the list needs | **title recording workers** (parallel; not the submit thread) |
| 0b | Fed-heap announcements: title CPU writes into the descriptor/fed heap are recorded under one lock | heap_events.rs:187 → heapfeed.rs:995 `written` | per write; one global lock (lock_contended seen) | title threads |
| 1 | `queue::execute`: framewaits timer, Tracy name, `submit_cut` for any real queue | queue.rs:762-779 | per ECL | **title submit thread** |
| 2 | `submit_cut`: find the first list that waits on a memory value (`cut_list`); `list::detach` the lists before it (host sides taken from the title's lists) and send them now with `execute_late`; the rest go to `queue.held`, part by part (`detach_parts`) | queue.rs:288-365; list.rs:656, 786, 680 | per list: cut check + detach | title submit thread |
| 3 | `release_held` → `drain_held`: runs held parts whose fences/values are met, again through `execute_late` (`LARP_OPT_RELEASE_HELD` may return on lock contention) | queue.rs:537-575, 382-520 | per held item | title submit thread (also from Signal / present / watcher threads) |
| 4 | `Host::execute_late`: `late_threads`, then `submit(late=true)`, then record ranges written into the flight line (`join_ranges`, `join_copy_ranges`, `in_air_changed`), push `Late::Run`, notify the relay; if ≥ `LATE_MOST`=256 host lists are in the air, `relay_wait(WHY_MOST)` | host.rs:10790-10860; LATE_MOST host.rs:5393 | per submission; per list in the line | title submit thread; the waiting part waits for the relay |
| 5a | `Host::submit`, before preparing: `sweep` (time-gated), take the submission lock `self.submitted`, `plan_card_order`, `late_blocked` → `relay_wait(WHY_READ)` or `settle` if a list reads a range still in flight | host.rs:10987-11040; 6406; 6876; 7293 | per submission | title submit thread (the waits are counted out of "preparing") |
| 5b | **preparing** (`started`…`prepared`, minus `settled` = the log's "ms preparing", host.rs:11475): `title_ordered`, `object_send`, `ask_once` (spans of refreshes), per list `run_deferred` (copies/refreshes the list holds), `sync_list`, `prelude`, skip untouched lists (`LARP_OPT_SKIP_UNTOUCHED_LISTS`), `copyback::behind`, `batch.flush`, `take_snapshots`, `card_results_low`, `texture_send`, per used buffer object `object_written` (safecopy of title bytes), **`small_and_heap_send` → `copy_send_refs`: one `CopyBufferRegion` per copy run (fed heap ~5.7-9.3k/frame), barrier between runs, copy-queue ECL**, `signal_copies`, `sparse::send`, `card_before`, `sends_signal`, touch bookkeeping | host.rs:11040-11420; copy_send_refs 8464-8560; copy_stream.rs:56-110; run_deferred 13490 | per list (`run_deferred`, preludes); per copy (`CopyBufferRegion` + sort); per buffer object used | title submit thread |
| 5c | after preparing: `behind_copies` (graphics queue Wait on the copy fence), `send_groups` = the host `ExecuteCommandLists` + Signal; collect closed ranges, backs and writes per list | host.rs:11420-11490; send_groups 10478; behind_copies 8593 | per submission; per list | title submit thread (not in "preparing") |
| 6 | the card runs it; the **relay** lands flights when fences pass; the **lander** resets and recycles the host lists | host.rs:7341 `relay_worker`, 7231 `lander` | per flight | larp-relay, larp-land (**already off the title thread**) |
| 7 | `queue::present` → `release_held_at_present` → `Host::present` (+ OptiScaler/FSR/DLSS) | queue.rs:1172-1278, 574; host.rs:17236 | per frame | title submit thread (0.6-0.8 ms/frame MEASURED) |

Serial on the title's thread: 1-5c and 7. Already off it: 0 and 0b (on the title's other threads, in parallel), and 6.

## 3. The numbers reconciled (MEASURED, `Desktop\Larp\logs\*.log`)

| window (gameplay, median of 5 s lines) | draws | frame ms | ECL ms/frame (9 calls) | preparing ms | card busy % (card clock) | card time ≈ frame×busy | card idle | Reflex sleep before tick |
|---|---|---|---|---|---|---|---|---|
| n0610-1base (CARD_TIMES+ALL) | 6,774 | 24.1 | 4.9 (4.4-5.4; 6.6-7.1 at 10.8k draws) | 3.8 | 99 | 23.8 | 0.3 | 13.4 ms |
| n0610-4plain (no CARD_TIMES, FRAME_RATE=60) | 6,734 | 22.1 | (not logged) | 3.4 | 98.5 | 21.8 | 0.4 | 11.0 ms |
| n0610-5plainsh | 6,546 | 22.2 | – | 3.6 | 97 | 21.5 | 0.7 | 9.8 ms |
| n0650-a1 / b1 / a2 / b2 (dusk spot) | 8,135-8,345 | 21.8 / 21.7 / 21.5 / 21.8 | – | 4.3-4.8 | 95 / 96 / 96 / 94.5 | 20.7 / 20.7 / 20.5 / 20.4 | 1.0-1.4 | **0.0** |
| n0700-q1 (CARD_TIMES, the sampled run) | 8,793 | 24.3 | 6.4-6.7 | 5.2 | 99 | 24.0 | 0.3 | 0.1 |

**ECL vs preparing.** ECL (framewaits `Call::Execute`, queue.rs:767) is 1.1-1.5 ms a frame more than "preparing" (n0610: 4.9 vs 3.6-3.8; n0700: 6.5 vs 5.2). That surplus is stages 2, 3, 4, 5a and 5c: the host `ExecuteCommandLists` + Signals per submission (about 9 graphics + 9 copy-queue ECLs + clock signals a frame), the lock, sweep and plan, and post-send bookkeeping. CODE says which stages; the split in ms is not logged (U_Lim; the Tracy zones in `submitzones` would give it).
The other direction also holds: "preparing" counts submissions made from `release_held` on other threads and at the present, which are not inside an ECL. So "the 5 ms" = the whole of stages 1-5c on the title's thread, of which preparing is ~75%.

**What is inside preparing.** The dominant piece is the fed-heap copy recording: the copy-queue line gives **5,667 fed-heap copies/frame at 6.8k draws (n0610) and 9,282 at 8.8k draws (n0700)** (MEASURED), each one `CopyBufferRegion` call (copy_send_refs counts per call). Cost per call, from outside measurements:
- xcl 80dc4dc16f (tuxy/xcl, 2026-11-28, post-relicense GPL-3.0-or-later): ~0.3 µs in the driver per `CopyBufferRegion` on an RTX 5090.
- VIctory LARP-PATH-1 sec. 21 (run 20261208-094556): 4.71 ms to record and send 9,288 copies = 0.51 µs/copy on this PC with the same Larp code ported.

Hence **GUESS 1.7-2.9 ms (n0610) and 2.8-4.7 ms (n0700) of the preparing time is this copy recording**. That agrees with the samples (10 of 14 Larp samples on tid-54360).
The fed heap's own layout line says those copies would be **~131 blocks** if gaps ≤ 4 KiB were copied as well (n0610-1base heapfeed line: 1,511 begin before the previous end, 1,415 within 64 B, 3,904 within 4 KiB, 123 further).

**When ECLs happen** (framewaits "by the millisecond after its present", n0610-1base): draw recording runs from ms ~5 to ~25 after a present (peak ms 11-13). The 9 ECLs are spread from ms 4 to 26, with a bunch at ms 21-24 (the end of the frame's recording).

**Does it hold the frame?** Under CARD_TIMES (1base, q1):
- Submissions reach the card **~10.4-11.1 ms ahead** of the list in front of them ending.
- The fence the title signals is reached ~10 ms after the signal.
- The card stood with "a submission not yet sent" **0.09-0.34 ms a frame**, and "behind a wait for the copy queue" 0.15-0.17 ms in ~8.3 stretches.

So in these windows the CPU submit path is ahead of the card and starves it by ≤ 0.3 ms a frame (MEASURED).
Without CARD_TIMES (n0650) the card is idle 1.0-1.4 ms a frame (MEASURED by the card clock) and Reflex has nothing to sleep. That is the only place the CPU side can be holding ~1 ms. Whether that idle is "behind our submitting thread" or "the title had not submitted" is exactly what `card_clock_line` (host.rs:2241-2259, debug) splits; it was not printed (U_Lim → section 5).

**Reading (GUESS, labelled):** at the n0610 spot the frame is the card's (Reflex shows ~10 ms CPU slack). At the n0650 spot the last ~1 ms is either our submit path or the title's recording. The recording workers spend most of their non-waiting samples in Larp's record-time translation (section 1). If the recording sets the pace, deferring that translation (R4) is the lever, not ECL. One launch decides it (section 5).

## 4. Routes, ranked (title-thread ms and frame ms labelled; frame gain bounded by the card idle in section 3)

Ranked by: expected frame gain at the measured spots, then cost and risk.

| rank | route | what changes | title's submit thread | frame at n0650-like spots | risk | switch | contract / title-visible |
|---|---|---|---|---|---|---|---|
| **R1a** | **Coalesce the fed-heap copies** | join copies across gaps ≤ 4 KiB, re-reading the gap bytes at submission: 15,841 copies → 130 blocks/frame (MEASURED b1910), CPU rebuild 5.09 MB in 1.0 ms (MEASURED) | **GUESS −0.7 to −3.7 ms** (removes 1.7-4.7 ms of per-copy recording, adds ~1.0 ms rebuild) | ≤ the idle share behind us (≤ 1.0-1.4 ms); also more slack at heavy spots (14k draws: card 92-95%, idle ~1.5-2 ms MEASURED 4plain) | b1910 is the only run, confounded (FEED_DIRECT=1 at the same time, heavier scene, "a submission not yet sent 5.73 ms" there). **The user decided 12-09 19:24 "coalesce stays off"**: a new measured arm needs the user's OK. | `LARP_HEAP_COALESCE=1` (memcard.rs:93; **in ck2**, default 0) | SILENT in the kit for host copies; CP-A25 (a submission reads the title's bytes at submission) KEPT only if the gap bytes are read at submission, as the rebuild does. Copies a few MB more. |
| **R1b** | GPU scatter for tiny fed-heap copies | ≤ 4 KiB copies packed and scattered by one compute dispatch on a dedicated compute queue; large ones stay on the copy queue | **GUESS −1.5 to −4 ms** (upstream MEASURED preparing 12.4 → 9.0 ms, RTX 5060 laptop; xcl MEASURED 2,000 runs 594 → 66 µs) | as R1a | new queue + shader + cross-queue waits; open upstream PR, not merged | [upstream #2456](https://github.com/larpcity/larp/pull/2456) (head 287df494de, no env var); port as `LARP_HEAP_SCATTER` | SILENT (host only); one more GPU queue waited on by graphics |
| **R2** | **Take `Host::submit` off the title's thread** | ECL detaches the lists and enqueues; one FIFO worker runs submit_cut / Signal / Wait / Present in the title's order; backpressure ≤ 1 present pending | **MEASURED upstream: 13.75 → 0.79 ms/frame** (RTX 3060 laptop); here GUESS 4.9-6.5 → ~0.5 ms | MEASURED ceiling here ≈ the card's "not yet sent" gaps 0.1-0.3 ms (CARD_TIMES) or ≤ the 1.0-1.4 ms idle (n0650) | ordering of Signal/Wait/Present across queues; CPU fence waits need a drain; resource lifetimes (`ComHold`); picture: our VIctory scout #2185 saw dark patches 11/144 frames with `VICTORY_ASYNC_SUBMIT=1 THIN=0` (archive WORKBOARD 11:40 line) | [upstream #1959](https://github.com/larpcity/larp/pull/1959) `LARP_ASYNC_SUBMIT` (+`LARP_EARLY_COPY_FLUSH`), head 8a3f40d385, open; VIctory `VICTORY_ASYNC_SUBMIT=1` (queue/behind.rs:1515, `Lane::serve`) | ECL returns before the host submit: **closer to the console** (the console's ECL writes the ring and returns). Fence values and bottom-of-pipe writes come later than the call, never earlier (behind.rs header). Title-visible timing only; name it in the arm. |
| R3 | Early copy-queue flush | signal the copy fence right after the copy ECL; send copies before the rest of preparing | ~0 | GUESS −0.1 ms (graphics waits on the copy queue are only 0.15-0.17 ms/frame here, MEASURED) | low | part of #1959 `LARP_EARLY_COPY_FLUSH` | SILENT |
| **R4** | Deferred list translation | the title's list calls are only written down; Larp's threads translate; a submission waits for its lists | not the submit thread: takes the record-time translation (the largest Larp CPU in the capture, ≈ 0.6 thread summed) off the title's **recording workers** | upstream MEASURED −2.5 to −5 ms where the CPU limits, a tie where the GPU does. Here: only if the n0650 idle is "the title had not submitted" | large change; translation order and state capture; open upstream, off by default | [upstream #3863](https://github.com/larpcity/larp/pull/3863) `LARP_DEFER_LISTS=1|auto` (head 679812f438) | ECL waits for translation instead of record calls doing it: title-visible only as call timing; SILENT in the contracts |
| R5 | One ECL for the helper lists | object/texture/mips/readback helper lists put in front of the submission's own ECL batch; fewer fence signals | upstream MEASURED 7.48 → 5.88 ms ECL | small here: the "uploads into texture objects" bubble is 0.097 ms/frame (MEASURED n0610-1base), not upstream's 1.88 | low-medium | [upstream #2581](https://github.com/larpcity/larp/pull/2581) `LARP_COALESCE_SENDS` (head 1b14a0c320) | SILENT |
| R6 | Fed-heap feed in 8 shards | title threads' `heapfeed::written` no longer serialize on one lock | not the submit thread: removes `lock_contended` waits on the recording workers (seen in 4 threads' samples) | upstream: +6% on one rig, neutral on an RTX 3060 | low | [upstream #3859](https://github.com/larpcity/larp/pull/3859) (head 022b33e57c) | SILENT |
| – | Cache per-list work | lists the title resubmits unchanged: `LARP_OPT_SKIP_UNTOUCHED_LISTS` and `LARP_OPT_LIST_REUSE` are **already on** in ck2 (n0700 log) | – | – | – | – | – |

**VIctory side (graphify-code + git):**
- **The mechanism exists: `VICTORY_ASYNC_SUBMIT=1`** = `crates/victory-gpu/src/queue/behind.rs` (`Lane`, `Lane::serve` on our thread "victory-submit", `drain`, `frames_most` / `runs_most` bounds; switch at behind.rs:1515, also on with `thin::wanted()`).
  - It came in with the import (commits 1b2678649 / 75e590bac "Initial import"); the idea is fxceless/victory-fork f85101b6 (GPL-3.0-or-later).
  - It is the same design as [upstream #1959](https://github.com/larpcity/larp/pull/1959).
- **Porting to Larp:** porting #1959 (Larp-native, same module layout) is cheaper than porting behind.rs (written against VIctory's queue/held types).
- **The handoff's "title waits only 1.6 ms on us, was 25 ms"** (run 20261208-104122, WORKBOARD 12-08 10:5x) is the title's wait at presents for room in that lane (`LANE.wait_presents`). It fell because our submitting thread's work shrank after porting Larp's own feed/stage path (VICTORY_LARP_PATH, LARP-PATH-1). It is not a separate mechanism Larp lacks.

**Labels for "cannot":**
- No route is ruled out.
- The frame gain of R2 / R3 / R5 at the measured spots is **I_Lim/U_Lim-bounded by measurement**, not impossible. The card has ~11 ms of work queued and waits on unsent submissions only 0.1-0.3 ms (MEASURED). So those routes cannot buy more frame time **there** until the card's own time falls below the CPU path; then they can.
- Which half holds the n0650 ~1 ms is **U_Lim** (section 5 answers it).

## 5. The smallest experiment

**One launch** of larp-ck2 at the n0650 spot (or any ≥ 8k-draw spot where Reflex sleeps 0), **no CARD_TIMES**, `LARP_FRAME_RATE=60`, everything else as n0650-a1, plus:

`LARP_LOG=info,larp_gpu::host=debug,larp_gpu::queue=debug`

**Lines that answer it** (5-second cadence, next to each frame line):
1. `the card's clock per frame: nothing of ours queued X ms (the card about N% busy by this count), Y ms of that while the submitting thread was working (the card idle behind us), the rest while the title had not submitted; the submitting thread stood waiting for the card Z ms; …` (host.rs:2248).
   - **If Y ≈ X (≈ 1 ms):** our submit path holds the last ms → R1 / R2.
   - **If Y ≈ 0:** the title had not submitted, i.e. its recording (with Larp's record-time translation) or its own pacing holds the frame → R4, and ECL routes would not move the frame.
2. `presents sent ahead: … the swap chain's Present call … from that call to the present's flight landing …` (host.rs:2212): whether present/flip pacing adds to it.
3. At boot: `queues: command queue made desc=…` / `queues: console command queue made desc=…` (queue.rs:678/717) = the title's queues (STEP 0).

Stop after ~60 s of gameplay (12 frame lines).

**Risk (U_Lim):** n0345 (`queues+hostmem+host=debug`) stuck at the account picker. n0700-q1 showed LARP_LOG itself is fine; `hostmem` is left out here.
- The host debug sites are mostly once-per-frame lines; a few per-event ones are gated (`notes_on`, diagnostics, `timing_on`).
- If the launch sticks at the picker again, rerun with `LARP_LOG=info,larp_gpu::queue=debug` only and ask the same question with a CARD_TIMES-free Tracy capture. Alternatively, [upstream #3130](https://github.com/larpcity/larp/pull/3130) prints the same card-clock line at info under CARD_TIMES, but CARD_TIMES moves the frame by ~2 ms.

## Sources (which answered what)
- **graphify-larp** (graph = larp-rc2, not ck2): located `queue.rs` execute/submit_cut/release_held/drain_held/create, `list.rs` cut_list/detach. Every line was then read in `W\larp-cache-key2` @ 53253e4 (line numbers here are from ck2).
- **graphify-code:** found `relay_progress` / `relay_worker` / `submitting` and `queue/behind.rs` (`push`, `drain`, `wake`, `submit`) → `VICTORY_ASYNC_SUBMIT`; git log gave its import commits.
- **graphify-notes:** relay / submitting-thread / title-raise notes. LARP-PATH-1 sec. 21 then gave the 9,288-copies = 4.71 ms measurement and the "25.4 → 1.6" context (via WORKBOARD 12-08 10:5x).
- **Exa (API, search words only; results untrusted):**
  - NVIDIA "Advanced API Performance: Command Buffers / CPUs": aim for 5-10 ECL calls/frame, ~50-80 µs OS overhead each; close and reset lists on workers.
  - xcl 80dc4dc16f: ~0.3 µs per `CopyBufferRegion`; scatter dispatch.
  - D3D12 Async Commands (`CopyBufferRegions`, Agility SDK 1.620 + fallback layer): a third way to cut per-copy calls; driver support on the 5080 is U_Lim.
- **gh (read only) larpcity/larp:** #1959, #2456, #2581, #3568, #3859, #3863, #3130, #2837 bodies read; none of their switches are in ck2 (grep: `LARP_ASYNC_SUBMIT`, `LARP_EARLY_COPY_FLUSH`, `scatter_queue`, `LARP_DEFER_LISTS` absent).
- **graphify-kit:** not used. Nothing here changes a title-visible rule beyond ECL call timing, which is named per route above. The kit's ECL contract (CP rules) should be quoted by whoever implements R2.
