# TWIN-UPLOAD-1: a GPU_UPLOAD-backed twin for CPU-written ranges, against today's twin sync

Opus 5.5, 2026-12-06 20:4x-21:3x. Brief `notes\process\TWIN-UPLOAD-1-BRIEF.md` (+ AMENDMENT 22:05; ARCH-6 role B, priority 2;
conductor's four questions of 21:00). Worktree `W\build-twin-upload`, branch `max/twin-upload` (integration 9c5ea1671 +
max/hybrid-tile-proof 23912bfa5), commits 197725859, 0c2c8f9a9. No game launched; the card test showed up as "game UP" in the
harness while it ran (about 1 s, 21:18).
Labels: MEASURED (log named), CODE (file:line on this branch), EXA (untrusted web text), GUESS. Limits: H_Lim / I_Lim / U_Lim.

## Verdict
**Not profitable as a new route: today's twin already IS the GPU_UPLOAD twin** (CODE: `heap_twin.rs::make` L2297-2316: one
`D3D12_HEAP_TYPE_GPU_UPLOAD` heap over the whole 185 MB heap, mapped once; `sync_run` stores the written 4 KiB parts straight into
the mapping with `copy_nonoverlapping`: no staging buffer, no copy list, no fence). So route U = the copy step of route T. On the
RTX 5080 (MEASURED, part A) that copy is cheap (9.5 MB in 0.34-0.40 ms), the card reads and writes GPU_UPLOAD exactly as fast as
VRAM, and mixing heaps costs nothing at >= 2 MB blocks. **The sync's milliseconds are elsewhere:** the write-watch asking (6.65
of ~8.6 ms a frame without the exact mode, run 195215), and, under `VICTORY_TWIN_SYNC_EXACT`, the byte compare and the CPU reads
of the twin (plain CPU loads of GPU_UPLOAD: 4.4 ms for 68 parts; a fence-ordered card copy to READBACK: 0.115 ms with its
wait). Built: count only (ARCH-6 role line + "overwritten whole" column in the offsets census). No new switch, no route change.

## 1. Part A: card test (MEASURED, `logs\twin-upload-1\card.log`, raw `logs\twin-upload-1\tileproof-twin.txt`)
Rig: RTX 5080, driver 621.47, ReBAR (GPU upload heaps supported). Release build, no debug layer, medians of 9. Frame = the game's
2,432 4 KiB parts (9.5 MB, run 204016: 2,428), spread over a 176 MB twin; title memory = a cached buffer.

### 1a. CPU side
| step | runs of 16 parts | runs of 4 | single parts | note |
|---|---|---|---|---|
| store whole parts into GPU_UPLOAD (today) | 0.381 ms (26 GB/s) | 0.396 ms | 0.344 ms | |
| store into cached memory (control) | 0.174 ms | 0.300 ms | 0.304 ms | |
| store into UPLOAD staging, packed (route V's CPU half) | 0.353 ms | 0.351 ms | 0.342 ms | = GPU_UPLOAD |
| route V on the DIRECT queue: fill + record + submit + card done | 0.796 ms | 0.889 ms | 1.490 ms | bytes right; must-fail caught |
| route V on a COPY queue: record + submit (+ fill above) / submit-to-done | 0.061 / 0.213 ms | 0.121 / 0.217 | 0.445 / 0.225 | bytes right |
| exact byte runs (40% of bytes, 123,001 runs of 1-64 B) into GPU_UPLOAD | 0.334 ms (cached control 0.749) | | | WC combines fine |
| the exact mode's compare (`changed_runs`, cached, 40% scattered change) | 6.770 ms | | | synthetic worst case |
| read 68 parts of GPU_UPLOAD (the exact mode's looks): plain CPU loads | 4.430 ms (~63 MB/s) | | | game: 6.03-6.34 ms (run 204016) |
| same, CPU streaming loads (MOVNTDQA) | 0.139 ms | | | EXA's RTX 3060 saw only 1.5x: rig-dependent |
| same, card copy to READBACK + fence wait + CPU read | **0.115 ms** | | | bytes right |
| read-modify-write of one u32 in GPU_UPLOAD | 0.64 us each | | | the title never does this: its stores go to title memory |
| GetWriteWatch with reset, 2,432 / 572 / 124 pages written | 176 MB: 0.166 ms; 44 MB: 0.043; 11 MB: 0.014 | | | ~linear in range size |

### 1b. Card side (GPU timestamps, 16 MB; ratio to committed DEFAULT)
| buffer | cold streaming / reuse x4 / draw-like scattered | warm draw-like |
|---|---|---|
| committed DEFAULT (reference) | 0.021 / 0.030 / 0.069 ms | 0.057 |
| committed GPU_UPLOAD | x1.00 / x1.00 / x1.00 | x1.00 |
| reserved, all GPU_UPLOAD tiles | x1.00 / x0.99 / x1.00 | x1.00 |
| reserved, VRAM + VRAM in 2 MB blocks (control) | x1.00 / x1.00 / x0.99 | x0.99 |
| reserved, VRAM / GPU_UPLOAD in 8 MB blocks (one split) | x1.01 / x1.00 / x1.00 | x1.00 |
| reserved, VRAM / GPU_UPLOAD in 2 MB blocks | x1.00 / x0.99 / x0.99 | x0.99 |
| reserved, VRAM / GPU_UPLOAD in 512 KB blocks | x1.00 / x1.00 / **x2.10** | **x2.45** |
| reserved, VRAM / GPU_UPLOAD alternating 64 KB tiles | x1.00 / x1.00 / **x2.08** | **x2.43** |
Card WRITES (UAV, 16 MB): DEFAULT streaming 0.012 ms, scattered 0.056 ms; GPU_UPLOAD 0.012 / 0.056 (identical).
Reading: **the mixing penalty has a threshold: none at 2 MB granularity or coarser, ~2.1-2.45x on scattered loads at 512 KB or
finer** (GUESS: the driver's 2 MB pages; HYBRID-TILE-PROOF-1 measured the 64 KB case only). Streaming and reuse never pay it.
Residency: a GPU_UPLOAD heap is counted in local (VRAM) memory exactly like DEFAULT (MEASURED, HYBRID-TILE-PROOF-1 placement:
256 MB heap -> local +256, non-local +0). At 11.4 of 14 GB used: NOT MEASURED (no pressure test; U_Lim whether the driver
demotes GPU_UPLOAD differently from DEFAULT; EXA GPUOpen: it "can fall back to system RAM in some cases").
Must-fail controls (all caught, MEASURED): route V with one run not copied (3 of 3), route T with one run changed and not
stored; the layout test (`twin_layouts_are_a_frame_without_overlap`) fails if a layout repeats a slot.

### 1c. Ordering (fence requirement)
GPU_UPLOAD: a CPU store is seen by a list submitted before the store and run after it (MEASURED, HYBRID-TILE-PROOF-1). So today's
sync, which runs with flights in the air (16-22.9 syncs a frame, runs 204016 / 195215), can change bytes under a list in flight.
- For a range only the title writes (role B) this mirrors the console: one copy of each byte, the card reads what title memory
  holds when it reads (LD-A1 KEPT; CP-A25 duty KEPT: everything before the submit is stored before the list is sent; CP-A2 read
  moment SILENT, used the same way the console's own memory is).
- For a range the card ALSO writes (two writers) a whole-part store can put title bytes over card bytes under a list in flight
  (the tree-vanish case): that is role C, TWIN-EXACT-2's population, not routed here.
Route V (copies on the queue) gives queue order instead (a list submitted before the copy sees the old bytes: GX-A2 / CP-A19
queue order, CODE, not re-measured). That is what role C needs, at ~0.06-0.45 ms record + submit per frame on top of the same
fill; it buys ordering, not speed.

## 2. Today's sync without the exact mode: where the ms go (MEASURED, run 20261206-195215, HEAP_TWIN=All, AHEAD=1, JOIN=1)
15 host syncs (6 more covered) + 10.9 ahead syncs a frame; 2,473 parts = 9.66 MB copied. Host syncs 3.95 ms + ahead thread
4.62 ms = ~8.6 ms of sync work a frame; **write-watch asking 6.65 ms (25.9 askings, ~257 us each)**; ordering waits O3 / O4
0.0 ms; so copy + bookkeeping ~1.9 ms (part A: the stores alone 0.35-0.40 ms; the rest is clipping, run building, the book).
The kernel floor of one asking over the whole 176 MB with a frame's writes is 0.166 ms (part A): the game's 257 us average is
the kernel plus the journal's own work; the count (25.9 a frame) times the range is the cost. (Beside the sync, not in it:
"kernel askings touching the heap 49.3 (5.17 ms), over descriptor heaps", run 195215.)

## 3. Route table (ARCH-6 roles; per population; ms per frame, not MB)
| population (role) | owner of the latest bytes / version a submission observes / when card writes reach the CPU / reuse | routes valid | cost (MEASURED part A + runs) | chosen |
|---|---|---|---|---|
| CPU-written only (B) | title memory (A), stored into the GPU_UPLOAD twin before the submit; a submission sees at least its pre-submit bytes (CP-A25), later title bytes may show (as on the console); no card writes; overwritten in place, never versioned | U = today (watch + whole-part memcpy into GPU_UPLOAD); V = staging + copy queue (ARCH-5 engine); exact byte runs | U: stores 0.35-0.40 ms for 9.5 MB + asking; V: the same fill + 0.06-0.45 ms record/submit + queue work; exact: + compare (6.8 ms synthetic at 40% change) for NO benefit (one writer: nothing to protect) | **U (today), whole parts, no compare.** Cheapest valid. The lever is the asking (sec. 2), not the route |
| card-written only (C) | the card (the twin); returned to title memory only through D (copy-back) where the title reads it | stay in GPU_UPLOAD; or VRAM (split at >= 2 MB) | card reads / writes identical in both (x1.00); a split at >= 2 MB costs 0, finer costs x2.1-2.45 on scattered reads | **stay in the one GPU_UPLOAD heap**: moving to VRAM buys 0 ms on the card |
| two writers (C, shared) | needs explicit ownership + queue-ordered title stores (ARCH-6) | TWIN-EXACT-2 (`VICTORY_TWIN_SYNC_EXACT=2`) | its compare and twin reads (sec. 6) | **not routed here** (TWIN-EXACT-2) |
| read only this window | title memory, unchanged; still asked every submission (a write may come: CP-A25 duty) | as B | asking only | as B |
| overwritten whole every frame (rotation candidates) | could be versioned (rename on write, reuse after the last reader's fence: READBACK-POOL-1 rule) | rotate vs plain B store | rotation saves at most the store of those bytes: ~0.04 ms per MB (26 GB/s); population not measured yet | **not built**: <= ~0.4 ms/frame even if all 9.5 MB rotated; its value would be ordering (role C), not B's cost |
Coarse vs fine split: if role C ever needs VRAM for ordering, cut at 2 MB (= the twin's own CHUNK, `heap_twin::CHUNK`): MEASURED no
mixing penalty there; at 512 KB or 64 KB granularity scattered reads cost 2.1-2.45x. How much of role B's bytes a few 2 MB-aligned
ranges hold is what the role line below answers (largest 1 / 4 / 16 runs' share).

Labels: "not profitable" for a GPU_UPLOAD route change = MEASURED (part A) on the card side and the store side. The asking lever
is I_Lim (every writable placed range is asked each submission under today's tracking, CP-A25 duty; only a guard (page
protection) route could skip read-only ranges), and its size is U_Lim until the census run gives role B's MB.

## 4. What was built (count only; no new switch)
- `heap_twin.rs`: under the existing `VICTORY_TWIN_HOME=ranges+offsets` (HYBRID-PLACE-2 census) a second line
  `heap twin roles per frame (ARCH-6, TWIN-UPLOAD-1; ...)`: blocks = B CPU-writer only + C card-writer only (an unordered bind,
  root or table) + TWO WRITERS (TWIN-EXACT-2) + read only + unaccounted (must be 0), each with MB, CPU MB/frame, GPU
  block-binds/frame; role boundaries between neighbouring blocks; role B in N runs with the share of B's CPU bytes the largest
  1 / 4 / 16 runs hold (and their MB); blocks overwritten whole (all 16 parts in one frame, per the watch) in >= 90% of frames and
  in every frame (role B), and any role; observer (the census's own). Upper bound stated on the line: the watch's grain is 4 KiB
  (a part written in part counts), a frame is not a submission ("between two readers" NOT OBSERVED).
- TSV (`VICTORY_TWIN_OFFSETS_MAP`): two more columns, `role`, `share of frames overwritten whole`.
- `Book`: `parts` (frame-tagged 16-bit mask, CAS) and `whole_frames`, set in `Book::wrote` (only with `ranges` /
  `ranges+offsets`; otherwise the book does not exist: off = byte for byte today).
- `tileproof.rs` (test only): the part A test `tileproof::tests::card_twin_upload_routes` (ignored: opens the card) and
  `twin_layouts_are_a_frame_without_overlap`.
Tests (through tools\lock, MEASURED `logs\twin-upload-1\heap_twin.log`): `cargo test -p victory-gpu --release --lib -- heap_twin
tileproof:: --test-threads=1` = 63 passed, 1 failed = `heap_twin::tests::heap_twin_admission_obeys_effective_late_submission`, the
known base failure (HYBRID-PLACE-2 / UMA-PRIME-1). New: `parts_mask_names_the_4k_parts_touched`,
`a_block_is_whole_only_when_every_part_is_written_in_one_frame` (must fail if parts of two frames join or a frame counts twice),
`roles_add_up_and_two_writers_are_not_role_b` (must fail if a CPU-written block with an unordered bind is counted as B): all pass.
Card test: `ok. 1 passed` (`logs\twin-upload-1\card.log`). `cargo check -p victory` / `--features diagnostics`: not run (the lib
test build compiles victory-gpu only; the train's cargo check covers it).

## 5. The run arm MAX launches (count arm; no profiler: a count line, not a perf verdict)
The HYBRID-PLACE-2 census arm gives these lines too: Series X + host RT measured config, `VICTORY_HEAP_TWIN=All`,
`VICTORY_TWIN_HOME=ranges+offsets`, `VICTORY_TWIN_OFFSETS_MAP=<rig>\play-coolfox\offsets-shop.tsv`, log target
`victory_gpu::heap_twin=info`, shop pose. Exe check: the string `heap twin roles per frame`. ~3 lines (~15 s), then stop.
Judge by: `unaccounted 0`; role B MB and CPU MB/frame (how much of the 9.5 MB is single-writer); TWO WRITERS MB (TWIN-EXACT-2's
population); `largest 4 ... %` (coarse split capture); `overwritten whole ... in >= 90% of frames` (rotation population). If role
B is a small share of the 176 MB, the asking lever (sec. 2) is worth a design (ask role-B ranges each submission, guard the rest);
otherwise not.

## 6. For TWIN-EXACT-2 / MAX (numbers, not instructions)
- User 23:55: replace synchronous CPU reads of the twin with fence-ordered GPU copies into persistent readback buffers. Part A's
  number for that path: 68 parts copied by the card to READBACK, fence wait and CPU read = 0.115 ms (vs 4.43 ms plain CPU loads,
  0.139 ms streaming loads). This was a synchronous wait in a test with an idle card; in the game the wait sits behind the lists
  already queued (not measured).
- The byte compare is the expensive part of an exact send (6.8 ms synthetic at 40% scattered change vs 0.33 ms for its stores):
  compare only two-writer parts; single-writer (role B) parts are valid as whole-part copies.

## 7. Not verified
- No game run: the role line, the whole-frame column and every role number are unobserved.
- The card test is synthetic (random part layouts, a 40% change pattern); the game's real run lengths are not known.
- Residency under VRAM pressure: not tested.
- The page-size explanation of the mixing threshold: GUESS.
- Not reviewed independently.

## Sources
- Code graph: not used through graphify; the brief named the functions (`make`, `sync_run`, `send_part`, `Book`, census) and they
  were read in the worktree at their lines (the graph snapshot predates the census merge).
- Contracts: CP.md (CP-A2, CP-A25, CP-A19, CP-A24 / CP-A13 on WC reads), LD-A1 via HYBRID-PLACE-2's map. Kit: not opened (no new
  console question: the twin is host-only while the title sees the same bytes).
- Exa: 1 search (GPU_UPLOAD CPU read/write behaviour): GPUOpen "Effective use of D3D12_HEAP_TYPE_GPU_UPLOAD" (uncached,
  write-combined, GPU access as fast as DEFAULT), DirectX-Specs GPU upload heaps (L1 pool, WRITE_COMBINE), readback-bench
  (RTX 3060: CPU reads ~40 MB/s, MOVNTDQA ~60 MB/s).
- Runs: 20261206-195215 (no exact), 20261206-204016 (exact=1); notes HYBRID-TILE-PROOF-1, HYBRID-PLACE-2, ARCH5-2, CONDUCTOR ARCH-6.
