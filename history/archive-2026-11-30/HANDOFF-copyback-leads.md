# Copy-back leads found but not implemented (hand-off notes)

Scope: the path that brings card-side bytes back to the CPU (read-back buffers, relay fetch, landing/merge into title
memory) and the steps that feed it. The FSR4 21 MB buffer echo is left out on purpose (already fixed on your side).

## Where these numbers come from (read this first)
- Tree: the "corgi" line of Chezzuss/VIctory (`fever+native` plus our integration branch; commits 2a6d755b, e9da8595,
  029e084f). File:line references are for those commits and will have moved elsewhere.
- Machine: RTX 5090 32 GB, Ryzen 7 7800X3D, Windows 11; GTA VI Xbox build in Series S mode; same scripted route each run.
  World at about 24-26 fps, steady frame about 38 ms, CPU-bound on the layer's submitting thread.
- Tags: MEASURED = from our run logs. CODE = read from source, not measured. GUESS = an estimate nobody tested.
- Most copy-back work runs on relay/land/helper threads, NOT on the submitting thread that bounds the frame. On this
  machine the title had about 20 ms of slack, so off-thread savings did not shorten the frame. They matter where the CPU
  is oversubscribed (we measured the process at 7.7 of 16 logical CPUs) or once the submitting thread is no longer the limit.
  Check which thread a cost sits on before building anything.

## 1. Read-back buffers are created per copy-back
- MEASURED: `read_back_buffer` = one `CreateCommittedResource(READBACK)` per call (host.rs:9586; callers texback.rs:283,
  list.rs:1247). In the world, per ~1.1 s: 459 buffers made (405 automatic texture read-backs + 54 explicit; 162 <= 64 KiB,
  243 <= 256 KiB, 54 <= 1 MiB; 92 MB). Creation 0.66 ms each (peak 8.2 ms), 302 ms summed; release 185 ms summed.
  All creations were on helper threads; of the releases, 15.8 ms per 1.1 s were on the submitting thread (about 0.6 ms a frame).
- What we did: a pool for the AUTOMATIC texture read-backs only (returned at list reset, reused only after the fence passed;
  default off). Result, quiet A B B A, 480 s each: steady median 38.61 -> 38.04 ms (-0.57, inside the 0.83 ms baseline
  spread, so not established); first world minute 44.1 -> 41.9 ms (-2.2, no overlap between arms). No picture or
  stability difference attributed to it. Never merged. cool_fox has its own version (67028e21, from PR #27).
- NOT done:
  - a. The EXPLICIT read-back path is not pooled (list.rs:1247, about 48-54 a second), nor texture/ahead.rs:408 and
    host/spans.rs:120. Reference design: Marvisak/VIctory#2818 (512-byte aligned sub-allocation from per-list
    64 KiB-4 MiB chunks; its own micro-benchmark 335 ms -> 1.6 ms for 2000 x 4 KiB on an RX 6700 XT; no game number).
    Bound here: 54 of 459 buffers, so small.
  - b. Coalescing several read-back copies into one buffer ([fxceless/victory-fork #1230](https://github.com/fxceless/victory-fork/issues/1230)): named in our backlog, never studied.
  - c. Without a pool: keep final releases of read-back buffers off the submitting thread (the 0.6 ms above).

## 2. Buffers made for fetches and uploads, with a synchronous MakeResident each
- MEASURED (log counters): about 150 new resources a second even in a static scene: upload buffers 65-76/s
  (send.rs:152 `upload_buffer`), shared buffers for fetches 76-85/s (host.rs:4859 / 5182 `shared_buffer`). Each create plus
  synchronous MakeResident cost 0.7-0.9 ms: 5-6.7 ms a frame summed over threads (8-11 in the load burst).
- NOT measured: which thread pays. It shortens the frame only if these are made on the submitting thread.
- Idea: recycle them (fence-gated, like the read-back pool). Upstream reference 6cc6aa35 (exact copies share 16 MiB
  buffers; cited there as 0.5-2 ms of heap-sync time and up to 300 MB more VRAM; not verified by us). Not started.

## 3. Deciding what to fetch: the card-side hash/compare passes
- MEASURED: "copies in the card's memory" 6.6-6.9 ms a frame ON THE SUBMITTING THREAD: 248 hash + 476 compare passes over
  840 pieces, 13.3k pieces compared, about 1,066 pieces (60 MB) fetched a frame.
- GUESS: 2-3 ms by batching the passes per submission. Not started, not analysed further. This is the largest copy-back
  related cost we saw on the frame-bounding thread.

## 4. Fetch granularity
- MEASURED (phases with FSR4's passes skipped, so without the big buffer): 501 pieces / 22.9 MB fetched a frame, of which
  only 13.2 MB landed with a new byte. Pieces are 64 KiB; landing compares and stores only bytes that differ.
- Not analysed: whether the roughly 10 MB a frame of unchanged bytes come from coarse pieces (a few changed bytes pull
  64 KiB) or from whole pieces that hash differently and compare equal. A per-copy counter would tell. No design exists.

## 5. Deferring fetches nobody reads (`VICTORY_LAZY_BACK`)
- CODE: opt-in exists (lazy_back.rs:71-74; `try_defer_piece` host.rs:5178). Internal reads count as faults
  (`VICTORY_LAZY_INTERNAL_PROMOTE` default 1) and two fault frames promote a block to hot (`VICTORY_LAZY_PROMOTE_FRAMES` 2).
- We never ran it. Our reading was that the layer's own whole-buffer refresh would promote the big FSR4 buffer within two
  frames. If your fix stops that refresh from reading the buffer, lazy-back may now be able to defer its 21 MB-a-frame
  fetch. MEASURED size of that fetch (off the submitting thread): relay landing -2.27 ms, merging -1.13 ms,
  fetch waits -0.64 ms a frame when it is absent.

## 6. Relay / landing in general
- MEASURED: about 19 ms a frame on the relay thread, 14 of it waiting for the card; merging 3.3-4.6 ms (8.5-14.4 summed
  over land threads). Not frame-bounding in our runs (settles 0, flight waits 0.1 ms). It would gate frames only if flight
  latency grows. No optimisation designed.

## 7. Neighbouring refresh-side items from our backlog (all "not started" on our tree, none measured by us)
| Idea | Source | Where (our tree) | Claimed size |
|---|---|---|---|
| `Shadow::take` with AVX2 `word_runs` instead of scalar `dword_runs` | XaviFortes 6072c374 | shadow.rs:4612 | small, unquantified |
| `changed_runs` 64 bytes at a time with SSE masks | fxceless c36971b2 and others | shadow.rs `changed_runs` | upstream: -3.8 ms submit-thread work, frame within noise |
| Cut refresh spans over ~1.5 pieces into ~2 MB pieces so one 20 MB copy does not hold one worker | NitricAcidDev 3615e6fb | host.rs `wide_each`, shadow.rs:1947 | 1-4 ms, a guess |
| Atomic "has pending" early-out before the `copied`/`ranged` locks | XaviFortes fdfb306d | shadow.rs:47/:52 | 0.3-1 ms, a guess |
| Widen a guard fault's opening to an aligned run unless GPU-written | Xenia's invalidation callback (idea only) | watch.rs handler | 1-2 ms summed over threads, a guess |
- Related MEASURED cost: changing page protections for the existing guards was about 4.6 ms a frame.

## 8. Counters we wanted and never added
- Per copy: bytes fetched that equal the CPU side (echo/unchanged bytes), ranges per copy in the `traffic` line.
- On "large buffer copied to the host": which resource/heap it is and why its memory is unwatched.
- Thread attribution for buffer creation and MakeResident (decides whether item 2 is worth anything).

## Things we tried around this path that did not pay (so you can skip them)
- Compare-then-copy as two passes over a buffer costs more than one plain copy; a win needs a single fault-safe pass.
- Guarding private (non-view) memory to track CPU writes: landings would need hundreds of VirtualProtect calls a frame.
- `VICTORY_SEND_CHANGED` (compare and send dwords) broke the image once on our tree; cause never recorded.
