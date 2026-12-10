# HYBRID-TILE-PROOF-1: one reserved buffer, tiles from VRAM and from system memory

Opus 5.5, 2026-12-06 20:2x-20:4x. Brief `notes\process\HYBRID-TILE-PROOF-1-BRIEF.md` (the "smallest proof" of HYBRID-PLACE-2 A.4).
Worktree `W\build-hybrid-tile-proof`, branch `max/hybrid-tile-proof`, commit 23912bfa5 on integration 729103f48. No game launched;
the test opens its own device, no title, no game memory, no rig file.
Rig: NVIDIA GeForce RTX 5080 (15977 MB), driver 621.47 (UMD 32.0.16.2147), Windows 10.0.26300.9974; tiled resources tier 4,
resource heap tier 2, GPU upload heaps supported, ray tracing tier 1.2.
Labels: MEASURED (log named), EXA, CODE, GUESS. Limits: H_Lim / I_Lim / U_Lim.

## Verdict in one paragraph
**The tiled-buffer hybrid as designed (VRAM tiles + tiles of the title's memory opened in place) cannot be built on this runtime:
I_Lim (a D3D12 runtime rule), not H_Lim.** `UpdateTileMappings` into ANY heap opened over our memory (`OpenExistingHeapFromAddress`
whole, `OpenExistingHeapFromAddress1` part; reserved buffer with or without ALLOW_CROSS_ADAPTER; next to VRAM or to GPU_UPLOAD) is
refused with debug-layer `ERROR #493: UpdateTileMappings does not work with cross-adapter shared heaps` and the device is removed
(0x887A0001 DXGI_ERROR_INVALID_CALL). Same on the software adapter (WARP: with and without the debug layer) and on the RTX 5080
(debug layer on), so it is the runtime, not the NVIDIA driver (the card without the debug layer was not tried: a removal there would
have spoiled the timing run). An opened heap is always cross-adapter shared (flags 0x421 = shared + cross-adapter + shader atomics,
MEASURED earlier by the inplace probe's `describe`; the flags are not app-chosen, EXA). The card itself maps system-memory tiles fine
(custom write-back L0 tiles are accepted, bytes right, CPU stores seen without a copy), so the hardware is not the limit.
**Even if the rule went away, it would not pay for general use:** an opened heap is write-back L0 memory, and write-back L0 tiles read
**15x (cold streaming) to 88x (cold draw-like) slower than VRAM** (MEASURED with the custom-wb heap, the same memory kind; GUESS that the
opened heap costs the same). Against 4.62 ms/frame of sync for 9.66 MB: reading those 9.66 MB once per frame from system memory costs
~0.19 ms at the measured ~52 GB/s, but any reuse or scattered access multiplies it (the 69-75 ms whole-heap result fits the 51-88x rows).
**Not worth a prototype (I_Lim + cost).** What IS proven and usable is in "What this opens".

## Table: combination -> accepted -> bytes right -> ms (MEASURED)
Acceptance and bytes: `logs\hybrid-tile-proof-1-card-accept2.log` (debug layer on; fresh device per try). Each row was tried with the
reserved buffer plain and with ALLOW_CROSS_ADAPTER; both variants gave the same result in every row.
| tiles from | accepted (CreateReservedResource + UpdateTileMappings, debug layer) | bytes right across both boundaries (straddling element + 3-tile view) | CPU store, no copy, next submission | CPU store after the list was submitted, before it ran (queue wait) |
|---|---|---|---|---|
| VRAM + VRAM (control) | yes, no message | yes | n/a | n/a |
| VRAM + GPU_UPLOAD | yes, no message | yes | seen | seen |
| VRAM + CUSTOM write-combine L0 | yes, no message | yes | seen | seen |
| VRAM + CUSTOM write-back L0 | yes, no message | yes | seen | seen |
| VRAM + opened (OpenExistingHeapFromAddress, whole VirtualAlloc, as `inplace::open(From::Region)`) | **NO**: ERROR #493 "UpdateTileMappings does not work with cross-adapter shared heaps", ERROR #232 device removed, 0x887A0001 | - | - | - |
| VRAM + opened part (OpenExistingHeapFromAddress1, `From::Part`) | **NO**: same | - | - | - |
| GPU_UPLOAD + opened | **NO**: same | - | - | - |
Must-fail (MEASURED, card and WARP, VRAM + VRAM): tile 1 unmapped (NULL) -> 65,293 of 196,584 bytes differ, caught; tile 1 mapped to
the wrong heap offset -> 65,293 differ, caught; mapped right again -> 0 differ (the check is not stuck failing). The opened-heap
must-fail could not run (the mapping itself is refused). The test panics if a must-fail is not caught (blind comparison).

GPU time per pass over 16 MB, median of 9 (`logs\hybrid-tile-proof-1-card-cost2.log`, `-cost3.log`; debug layer off). Warm = after a
warm-up pass (16 MB fits the card's L2); COLD = a 128 MB VRAM read before each timed pass evicts L2 (reads used once). Ratio = against
the reserved buffer all in VRAM.
| mapping (reserved buffer, 256 tiles) | COLD streaming 16 MB once | COLD reuse 16 MB x4 | COLD draw-like (256K threads x 16 scattered 4-byte loads) | warm streaming / reuse / draw-like |
|---|---|---|---|---|
| committed DEFAULT buffer (no tiles) | 0.021 ms (x0.98) | 0.030 (x0.99) | 0.069 (x0.99) | 0.005 / 0.015 / 0.057 |
| all VRAM (reference) | 0.021 | 0.030 | 0.069 | 0.005 / 0.015 / 0.056 |
| half VRAM heap 1 / half VRAM heap 2 (control: heaps mixed, all VRAM) | 0.021 (x1.02) | 0.030 (x1.02) | **0.144 (x2.10)** | 0.005 / 0.015 / 0.138 (x2.44) |
| all GPU_UPLOAD | 0.021 (x1.00) | 0.031 (x1.02) | 0.069 (x1.00) | x1.0 |
| half VRAM / half GPU_UPLOAD | 0.021 | 0.030 | 0.143 (x2.07) | draw-like x2.47 |
| all CUSTOM write-combine L0 | 0.021 (x0.99) | 0.030 (x1.00) | 0.069 (x1.00) | x1.0 |
| half VRAM / half CUSTOM WC L0 | 0.021 | 0.030 | 0.144 (x2.08) | draw-like x2.45 |
| **all CUSTOM write-back L0** (= the opened heap's memory kind) | **0.315 (x14.98)** (~53 GB/s) | **1.533 (x51.30)** | **6.074 (x87.55)** | 0.322 / 1.588 / 6.029 (x65 / x107 / x107) |
| half VRAM / half CUSTOM WB L0 | 0.159 (x7.55) | 0.627 (x20.99) | 2.964 (x42.72) | x32 / x42 / x55 |
| opened heap | not measurable: the mapping is refused (above) | | | |
Readings:
- Write-back L0 is not cached by the card for reuse: warm = cold (MEASURED). Its reads run at PCIe speed (~53 GB/s streaming).
- Mixing heaps in one buffer costs ~2.1x on scattered loads EVEN WHEN BOTH ARE VRAM (control row, MEASURED); streaming and reuse are
  unaffected. GUESS: the per-64-KiB mix breaks the driver's large pages (more address-translation misses). Any per-tile hybrid pays it.
- U_Lim, an anomaly: the CUSTOM write-combine L0 heap is counted in SYSTEM memory by the adapter (256 MB heap: local +0 MB, non-local
  +256 MB, MEASURED with QueryVideoMemoryInfo), yet its COLD reads run at VRAM speed (16 MB in 0.021 ms = ~800 GB/s, well above PCIe 5
  x16's ~64 GB/s). Either the driver keeps those pages in VRAM while accounting them as non-local, or the L2 eviction does not reach
  them. CPU stores into it were seen by the next submission and by a held list, so it is coherent for these tests. Not resolved here.

UpdateTileMappings CPU cost (MEASURED, cost3): one tile 12-16 us (median of 64); **256 tiles in ONE call 84-193 us** (custom heaps
~85 us, VRAM / GPU_UPLOAD ~190 us); 256 calls of one tile 27-30 ms (~110 us each: never call per tile). The queue's own work: an empty
submission after ~5,200 queued tile updates waited 12.5-14.5 ms (~2.6 us per tile on the queue, GUESS by division). So moving a range's
route at run time costs ~0.3-0.8 us CPU per tile batched, plus queue time; fine per window, not per draw.

## Bindings (MEASURED, reserved buffer tiles VRAM / CUSTOM WB L0 / VRAM / CUSTOM WB L0; every input in the system-memory tile, written by the CPU, no copy)
All accepted, no debug-layer message, bytes right: root CBV (the shader read the CPU's 256 bytes); CBV, raw UAV and raw SRV descriptors
made; structured SRV across tiles (table above); root UAV store into the system-memory tile (the CPU read the card's 64 words after the
fence); vertex + index buffer (indexed draw; the vertex shader stored the vertices it fetched by indices 5, 9, 2: right);
ExecuteIndirect dispatch arguments (7 groups written by the CPU: 7 ran); ray tracing BLAS build inputs (vertices + indices in the tile;
compacted size reported and in range; the only messages were warnings about the test's own scratch buffers' initial state). No ray was
traced (FXC has no SM 6.5): ray reads of a BLAS built from such inputs are NOT VERIFIED. With an opened heap no binding could be tried
(the mapping is refused).

## What this opens (not built; for the conductor)
1. The tile mechanism itself works for every NON-shared heap: a reserved buffer can mix VRAM, GPU_UPLOAD and custom L0 tiles at 64 KiB,
   with every view, binding and pointer working across tile boundaries. So per-range placement is expressible for memory WE own.
2. The route for the title's own bytes needs the title's memory to BE a non-shared heap: a custom write-back L0 heap whose CPU mapping
   sits at the title's address (the xcl claim of 8d36887, EXA, not checked here; HYBRID-PLACE-1 sec. 5). D3D12 gives no way to choose
   where `Map` puts it (I_Lim of the API; U_Lim whether the driver's address could be made the title's, e.g. in the 32-bit reservation).
   Even then its reads cost the custom-wb rows (15-88x): only ranges the card reads about once per frame could win.
3. A cheaper twin, not a hybrid: GPU_UPLOAD tiles read at VRAM speed and take CPU stores without a copy (MEASURED). A twin whose
   CPU-written ranges are GPU_UPLOAD tiles synced by a CPU memcpy (instead of today's path) keeps one GPU address range and VRAM-speed
   reads; that is a sync-cost question for the DMA / cheaper-sync route (ARCH5-2), not placement. Mixed buffers pay ~2x on scattered
   loads (control row).
Labels: 1 MEASURED; 2 I_Lim + U_Lim; 3 MEASURED parts, design GUESS.

## Contract map
Nothing title-visible: a test-only module, no switch, nothing compiled outside `cfg(test)`. The facts bear on the rules HYBRID-PLACE-2
listed: LD-A1 / MEM-A16 / MEM-A22 (one flat GPU range at 64 KB grain: expressible with non-shared heaps, MEASURED; not with an opened
heap, I_Lim); CP-A25 KEPT by every accepted kind (CPU stores before the submit seen); CP-A2 (read moment, SILENT): stores after the
submit and before the list ran were seen for GPU_UPLOAD, WC and WB L0 tiles (MEASURED) — the same change of the read moment as
`hybrid`, needs the sign-off before any default.

## How to run (switch: none; a standalone card test)
`tools\lock run --kind test --owner <you> -- cargo test --manifest-path <worktree>\Cargo.toml -p victory-gpu --lib
tileproof::tests::card_hybrid_tiles_accept_and_read -- --ignored --exact --nocapture` (debug layer on; prints `TILEPROOF ...` lines;
`TILEPROOF_OUT=<dir>` also writes tileproof-accept.txt), then `..._cost` the same way in a process of its own with
`TILEPROOF_COST_OPENED=0` (an opened heap removes the device and would spoil the timings). `tileproof::tests::warp_hybrid_tiles_read_right`
and `the_views_straddle_the_tile_boundaries` run without `--ignored` (WARP).
Tests (MEASURED): `cargo test -p victory-gpu --lib tileproof -- --test-threads=1` -> `test result: ok. 2 passed; 0 failed; 2 ignored`
(logs\hybrid-tile-proof-1-warp2.log); both card tests `ok. 1 passed` (card-accept2.log, card-cost3.log). Raw text:
`logs\hybrid-tile-proof-1\tileproof-accept.txt`, `tileproof-cost.txt`.

## Not done / not verified
- Opened-heap read cost: not measurable (mapping refused); stated by its memory kind (custom WB L0), GUESS that they are equal.
- The WC L0 anomaly (system-memory accounting, VRAM-speed cold reads): U_Lim.
- Rays through a BLAS built from system-memory tile inputs: not traced.
- Only buffers; reserved textures not tried. `cargo fmt` not run (no cargo outside the lock for formatting).

## Sources
- Notes: grep of WORKBOARD / notes for tiled, reserved, OpenExistingHeapFromAddress, TILED-NOACCESS, card test: TILED-NOACCESS-1
  (CPU page protection, not D3D tiles: nothing to repeat), HYBRID-PLACE-1/-2 (built on), the inplace probe's heap flags 0x421.
  graphify-notes / graphify-code MCP: not used (the brief's files and the card-canary tests in `inplace.rs` named everything needed; the
  code read was `inplace.rs` Rig / probe / canaries, `tiles.rs` UpdateTileMappings call, `host/cnffix.rs` debug-layer drain).
- Kit: not used: no console guarantee in question (a host API rule).
- Spec mirror: win32-docs direct3d12/shared-heaps.md (cross-adapter heaps live in L0; only resources with ALLOW_CROSS_ADAPTER may be
  PLACED there; no word on tile mappings: the runtime's refusal is the evidence), DirectX-Specs D3D12GUIDTextureLayout.md L496.
- Exa: not used: the card and the runtime answered directly.
