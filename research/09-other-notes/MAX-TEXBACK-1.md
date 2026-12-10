# MAX-TEXBACK-1: port of #3524 4ff3f85d (texture read-back landing)

Branch `exp/max-texback`, worktree `build-max-texback`, from `exp/max-batch9b` d81fdcd2c (as briefed; batch9c's range_memo merge de5e94e4c is not in it, and the two do not touch the same code). Upstream: [trustno1-coder/VIctory-NVIDIA PR #3524](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3524), commit 4ff3f85d (author Maverick0351a). Ported by hand. No game was run and nothing was pushed.

## 0. Headline: "copying back" is not texture read-backs

The frame line's `copying back X ms Y MB` is `COPY_BACK` in host.rs. It measures the shader-written **ranges** being merged into title memory: `hand_back`, the card merges and the relay's landing. It stops before `read_backs()` runs (late path: added at "landing: ranges done with"; sync path: added just before the `read_backs` loop). Texture read-backs (`texback::land`) are counted in neither its ms nor its MB.

The 12:07 heavy-route log (`bvh-runs/20261130-120704-max-batch9b-owncpus-series-s-play/victory.log`) has no texback lines at all, because `VICTORY_LOG` filters `victory_gpu::texback` and `victory_gpu::land` to warn. So we do not yet know what texture read-backs cost. My estimate is well under 1 ms/frame: 2-4 small water maps, each 256-512 KB.

**What to expect:** this port mostly does not touch the 8.9 ms. It makes texture read-backs cheaper and measurable. Most of the 8.9 ms is the range merge, and the next step for it is `victory_gpu::land=info` (the "landing per frame" split: fetch, scan, merge, done, read-backs).

## 1. Kit answer (GDKX 10.0.26100.9661)

Source: `[kit-ref:3f277511]`, the pipeline events and the "Cache coherency" section with its cache table, plus what MAX-GDKX-TRACKING-1 already mined. Paraphrased; no kit text is copied.

- GPU writes pass through non-coherent caches, and L2 holds them as long as it can. A bottom-of-pipe event alone does not promise that the writes are in memory. They are in memory only when an end-of-pipe release (the RELEASE_MEM kind) writes L2 back and *then* writes the fence or label value. So the title may rely on GPU results only after it has seen that value: a fence completion or a bottom-of-pipe label it polls. Before that point, the bytes under in-flight GPU writes are unspecified: old, new, or a mix.
- **What the title must see, and when:** at every point it can observe (each fence value or bottom-of-pipe write we put), every read-back of work before that point has landed, and the bytes equal what the console GPU would have left. Between two such points, no intermediate state is promised.
  - We already order it right. Sync path: each list's read-backs land, then that list's writes. Late path: `Run(flight)` lands all of its lists' read-backs, then that flight's `Write`/`Signal` items.
- **Skip the title read on full coverage: allowed.** On the console, the GPU writes the texture where it lies, so texels the work never wrote keep the title's bytes. Our host texture's copy of a subresource already holds those (as uploaded, plus GPU writes). The old path already put the host bytes over every covered byte. It read title memory only to keep bytes *outside* the copied subresources: other mips, other slices, padding and tail. When the tiling writes every byte of the allocation, the read changes nothing. (Caveat, not new: CPU writes made after the host upload are lost in both paths alike.)
- **Drop a read-back a later one in the same flight overwrites: allowed, with two conditions.**
  1. No point the title can observe lies between them (rule above).
  2. The later read-back really overwrites every byte the earlier one would put. It needs the same allocation and layout and a **superset** of the earlier one's subresources. It reads the host texture after the earlier one on the same queue, so it holds the earlier texels plus anything written since.
- **Upstream is looser.** 4ff3f85d drops on `(at, end)` equality alone, across the whole flight. With per-view unions (#1152), a later read-back that copies only mip 1 would make upstream drop mip 0's data. Our port requires the superset, and the tests prove this mutation is caught.

## 2. Design (three parts)

| part | switch | default | where |
|---|---|---|---|
| texback_whole: skip `read_into` when the read-back fills the allocation | LIVE `texback_whole` / `VICTORY_TEXBACK_WHOLE` 0/1/alt | 0 (old path, unchanged) | `texback::land_with`, `fills_whole`, `Layout::mip0_fills_whole` |
| texback_dedupe: drop overwritten same-flight read-backs | LIVE `texback_dedupe` / `VICTORY_TEXBACK_DEDUPE` 0/1/alt | 0 (old path, unchanged) | `texback::dropped`, host.rs `texback_plan`, `read_backs_flight`, sync loop |
| detile_fast: GF(2) row-XOR chunk walk for the render-XOR plane | env `VICTORY_DETILE_FAST` (kill switch) | **on**: proven byte-identical | victory-formats `RenderPipeConfig::walk_fast` |

- **whole:** `fills_whole` = the allocation is exactly `layout.size`, the read-back is mip 0 of every subresource in order, and `Layout::mip0_fills_whole()` holds. That predicate is conservative: the render-XOR 256x256 plane, or one mip with no tail, offset 0, width == pitch, height == rows, a slice of exactly pitch x rows x element bytes, and slices end to end. Off when `texback_same` is on, which needs the read.
- **dedupe:** `dropped(&[Option<Shape>])`. `None` marks a point the title can observe. A read-back is dropped if a later one before the next `None` has the same range and layout, a superset of its subresources, and a valid ticket.
  - Late paths (relay and plain): one plan per flight, with no barriers inside it, since the flight's writes and signals come after all of its lists.
  - Sync submit path: a barrier after every list with bottom-of-pipe writes.
  - `Shape` owns a layout clone, so each list's `deferred()` lock is held only briefly.
- **detile_fast:** our tiler never had upstream's `xor_offset` loop; its plan cache already makes columns once. The one per-call address walk left was the render-XOR water plane (`config.offset` per 16-byte chunk, 16k calls per 256x256). Every X bit above X1 and every Y bit maps to a multiple of 16. So a chunk's index is `block*4096 + (x part ^ y part)/16`: 64 column parts are made once and each row XORs in its own. This uses the same `as_chunks::<16>` copies as `copy_runs`.
- **Counters:** a line of its own right after the frame line, `copying back, per frame: texture read-backs N in X ms (tiling Y ms) Z MB, W not reading the title (texback_whole=v), D dropped as overwritten (texback_dedupe=v)`. It is a separate line because rig-scripts/prep.py and prepsplit.py match `copying back ([\d.]+) MB\)` exactly.

## 3. Tests (all `--test-threads=1`, pass)

- victory-formats:
  - `render_xor_fast_walk_is_the_per_chunk_walk`: both consoles, tile and detile, pitches 1024/1040/2048, random bytes on both sides. Fast equals old byte for byte, and every plane byte is put.
  - `mip0_fills_whole_only_where_every_byte_is_written`: every swizzle mode, bpe 1-16, BC and not, odd and even sizes, depth 1-8, 2D and 3D. Wherever the predicate is true, tiling into 0x00 and into 0xFF gives equal bytes, and the predicate is true for more than 100 layouts.
  - Mutation check: dropping the width/height-padding condition fails the test.
  - Old tests: 24/24 pass.
- victory-gpu texback:
  - `a_whole_read_back_lands_the_same_bytes_without_reading_the_title`: 13 layouts (water R32 on both consoles, R32G32, BC, arrays, mips, 3D, linear) x full / mip-0 / random partial coverage. On equals off byte for byte, with random title memory and junk scratch.
  - `dropped_read_backs_leave_the_same_bytes_wherever_the_title_looks`: 300 random flights of shader writes, overlapping whole and partial read-backs of 2-3 allocations, stale tickets, and title-observable points. Memory at every point and at the end equals all-landed, with more than 50 drops exercised. Mutation check: removing the superset check fails at flight 0.
  - `only_a_read_back_a_later_one_covers_before_the_title_looks_is_dropped`: unit cases for barrier, subset, other range, other layout and invalid.
  - `texback_switches_start_off`.
- Registry: the perf/modmenu/texback/read_back filters, 62 tests, pass. That covers the registry-names-every-switch test and the old-behaviour-first defaults (both new switches are "0" first) and modmenu SWITCHES == perf ALL.

## 4. Judge plan (rides the next batch; not a run of its own)

- Heavy route, cap 256, batch config plus `VICTORY_TEXBACK_WHOLE=alt VICTORY_TEXBACK_DEDUPE=alt`. The two flip together every 20 s, giving ABAB: A = both 0, B = both 1. detile_fast stays on; its effect shows directly as "tiling ms".
- Add `victory_gpu::texback=info,victory_gpu::land=info` to `VICTORY_LOG` so the "landing per frame" split shows where the 8.9 ms goes.
- Read per phase:
  - the frame line's ms/frame, "copying back" ms/MB and us/draw at matched draws;
  - the new `copying back, per frame: texture read-backs ...` line: count, ms, tiling ms, "not reading the title" (should be about the read-back count for the R32 water), dropped;
  - "landing per frame ... read-backs and lists X".
- Verdict:
  - If B's texture read-back ms is below A's with equal landed MB and no visual change on the water (boats float), keep both on in the next baseline.
  - If texture read-backs are under 0.3 ms in both phases, this line is closed as not the bottleneck, and the 8.9 ms work moves to the range merge (land split).
- End the run as soon as 2 A and 2 B phases are logged, about 90 s.
