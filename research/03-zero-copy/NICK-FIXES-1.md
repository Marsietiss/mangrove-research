# NICK-FIXES-1: implement procotos-art's L0 DMA / WC_BAR / asking fixes (build sub-agent, 2026-12-02)

Branch `max/substrate-wire`, worktree `build-substrate-wire`, base `4030004c9` (fox-all), head was `5e81405fd` (LOW_PRIVATE_WATCH substrate + P1-A). Source of truth: `NICK-413-REPLY.md` (@procotos-art, [foxhound #413](https://github.com/readmet3xt-lab/foxhound/issues/413), THEIRS until measured here). No game run, no subagents, no push. Exa NOT connected this session (driver facts taken from the tree + WARP card tests, labelled).

## VERDICT UP FRONT (read this)
FIX 2 (WC registration) and FIX 3 (asking coalescing) are implemented, switch-gated and unit-tested; they should engage. **FIX 1's gates are implemented and correct, but L0 DMA still cannot open on the 174 MiB Card buffer on OUR substrate, for a reason that is NOT a gate.** MEASURED here (WARP, software adapter, not a game run):

- `private_whole` over two adjacent private write-watched runs of one reservation = **false** (one `VirtualQuery` does not merge separate allocations). Test `inplace::tests::private_whole_over_two_adjacent_private_runs`.
- `OpenExistingHeapFromAddress1` over two adjacent private runs = **REFUSED, 0x80070057 "The parameter is incorrect"**. Test `inplace::tests::warp_opens_a_heap_over_two_adjacent_private_runs`.

Our `xmem::lowprivate::make` replaces a placeholder sub-range with a NEW private allocation PER `XMemMapPhysicalPages` call. The Card buffer is the last three commits (27+47+100 MiB), contiguous in address but THREE separate allocations. D3D12's `OpenExistingHeapFromAddress1` requires the span to lie in ONE allocation. So the heap open refuses regardless of the gate, and generalizing `private_whole` would not help (the host itself refuses). This corrects the brief's assumption that L0 opens 0 "for fixable gate reasons": the allow_uav gate WAS a real blocker (now fixed), but behind it is a structural one. procotos-art's substrate must make the buffer one private allocation (their reply does not mention multi-allocation splitting, only stale-RO splitting). NOT fixed here (a substrate rewrite or a per-run heap open holds memory and needs design + independent refute + review + a card test before any run; the brief says stop and report rather than guess).

## FIX 1 - L0 DMA gate + prepare (DONE, gated; engagement blocked by the above)
- `shadow.rs try_open_low_l0_dma`: dropped the blanket `allow_uav` refusal; added `start >= (1<<32)` skip (L0 only on the 32-bit reservation, never the 64-bit copy-back heaps); kept `L0_DMA_MIN = 16 MiB`. A shader-writable buffer opens only if some part is GPU-RO (`buffer_has_gpu_ro`), so no heap is locked into RAM for a buffer no run of which could take the path.
- `range_is_gpu_readonly(start, from, to)`: reads the title's own protection via `crate::memclass::pieces` (the GPU-RO range table; `GPU_RO` class = console protection 0x1000/0x4000/0x8000). Whole run GPU-RO -> true; UNKNOWN or any non-RO part -> false. CODE: memclass records every `XMemVirtualAlloc` protection unconditionally (`xmem.rs:249`), so the table is populated regardless of `unified_back`.
- Per-run gate `l0_run_allowed`: `has_heap && !changes_only && !send_changed && (gpu_ro || (!allow_uav && !written)) && from < to && to <= len`. A GPU-RO run of an `allow_uav` buffer goes straight even with a shader write declared elsewhere in the copy (shaders cannot write GPU-RO memory by the console contract, MEM class). `changes_only`/`send_changed` refuse either way (page-level write watch cannot tell X->Y->X). This is stricter than procotos-art's formula in keeping `!written` for non-GPU-RO runs; our design rule, told here.
- `watch::prepare_for_l0_dma(start, len)` + `prepare_rw`: restores PAGE_READWRITE on committed PRIVATE read-only regions inside the range (per region, never across allocations), right before `place_part`. Leaves MEM_MAPPED views and guarded memory alone (write tracking intact). In OUR tree the private runs are already read-write and nothing promotes them to RO while they stand (the guards act on views only; a run going back to views is let go first via `l0_dma_let_go`), so this is a defensive no-op here; it is procotos-art's fix for THEIR stale cold-WW-RO pass. VirtualProtect to RW keeps the write watch (only GetWriteWatch/ResetWriteWatch reset its bits).
- `xmem.rs title_virtual_free`: a PRESERVE_PLACEHOLDER | COALESCE_PLACEHOLDERS call that meets a private run now returns 1 (no-op success) instead of 0, gated `lowprivate::any()` (procotos-art: keeps the title's coalesce from failing and splitting the buffer). The run's GPU-RO record is KEPT (the run still stands; `range_is_gpu_readonly` needs it) - a divergence from procotos-art's whole-private reservation, told here. A plain release/decommit of a private run is still refused. Normal placeholder splits (before mapping, no private run yet) are untouched.
- P1-A fix intact (`by_allocation` unchanged).
- Tests (pass): `l0_dma_routes_the_gpu_ro_subrange_of_a_shader_writable_buffer` (MUST FAIL with the blanket allow_uav refusal), `range_is_gpu_readonly_reads_the_titles_protection`, `l0_dma_refuses_anything_a_shader_writes` (updated), `prepare_for_l0_dma_restores_a_stale_read_only_private_page` (MUST FAIL without the restore), `prepare_for_l0_dma_leaves_a_read_only_view_alone` (MUST FAIL if the MEM_PRIVATE check is dropped).

## FIX 2 - WC registration (DONE, gated; should engage WC_BAR)
- `xmem.rs:254`: the condition was `asked & 0x400 != 0 && (base.is_null() || asked_kind & MEM_RESERVE != 0)` - it skipped a COMMIT at a fixed base. Now `asked & 0x400 != 0` registers any allocation (reservation OR commit). MASKING ORDER VERIFIED: `asked` is captured raw at `xmem.rs:154` BEFORE `protect` is masked to `HOST_PROTECTION` (0x1ff) at :157, so the console WC bit is seen. The bug was purely the reserve-only clause, not the masking.
- The title's ~4.6 GB of WC buffers are COMMITTED with protect 0x2404 (PAGE_READWRITE|WC|GPU_READ_WRITE); a commit at a fixed base now registers, so `wcnoback::write_combined` / `is_write_combined` returns true for them.
- `wcnoback::title_memory_write_combined_decommitted(at, len)`: on MEM_DECOMMIT, forgets registrations FULLY INSIDE the range (committed allocations); a reservation covering it keeps its cache mode. Never leaves a WC note over decommitted memory a later commit could reuse. Wired in `title_virtual_free`.
- `wcnoback::is_write_combined(at, len)` public query (exported) for the cross-crate test/diagnostics.
- Pure bookkeeping: with WC_BAR / WC_NO_BACK / unified_back OFF no consumer reads REGIONS (verified: `wc_bar_wants_mode` needs mode 3, `wc_upstream_keeps` needs WC_NO_BACK=2, `wc_card_only` needs WC_NO_BACK=1), so off = byte-identical title-visible path.
- GPUUploadHeapSupported VERIFIED present in code: `host.rs:228` checks D3D12_FEATURE_D3D12_OPTIONS16.GPUUploadHeapSupported; `mapped_card_buffer` creates a D3D12_HEAP_TYPE_GPU_UPLOAD committed resource. Runtime confirmation is the log line "card memory the CPU maps supported=true" + the Agility D3D12\D3D12Core.dll beside the exe (brief says present in the rig). NOT re-verified at runtime (no game run).
- WC_BAR=3 creates a NEW card buffer (CreateCommittedResource), NOT a heap on title memory, so the FIX 1 multi-allocation limit does NOT apply to WC_BAR. Mode 3 gate (`wc_bar_allowed`: mode 3 && !allow_uav) already admits no-UAV WC buffers of any size (under the BAR1/card caps). Our mode 3 is stricter than procotos-art's (no allow_uav-with-cutoff branch); the WC buffers are no-UAV, so admitted. Not changed.
- Test (pass): `xmem::tests::a_committed_write_combined_allocation_registers` (MUST FAIL with the reserve-only bug; positive control: the reservation is not WC, the commit is; decommit forgets it).

## FIX 3 - asking coalescing (DONE, gated; reduces walks)
- `watch::lowprivate::coalesce_by_res(pieces)`: merges the page-ranges touching the same noted reservation into one span (their union), leaves the rest. `ask_by_res() = ask_flush() && lowprivate::any()` gates it in `ask_ahead` and `ask_more`. A coalesced reservation span is one piece, asked whole once (the lone-span branch), so ONE `by_allocation` walk of the reservation's runs per asking instead of one per span; the journal's `ahead` covers the union, so the flush's copies answer from it (the dirty caching) instead of re-walking per copy.
- Re-asked each flush: `ask_more` filters only published/owned, NOT ahead-covered, so a write between two flushes is still found (the cache does not span flushes). The union of the ASKED pieces is walked, not the whole reservation when nothing asks its far end; a straddling piece is handled run by run (P1-A).
- Off (ASK_FLUSH=0 default, or no reservation noted): the old span-by-span asking, byte for byte (the lone-span branch is gated `by_res`).
- Tests (pass): `ask_by_res_coalesces_one_reservation_and_a_later_write_is_still_found` (MUST FAIL (a) without coalescing: two lone spans left to writes, 0 walks, ask_more false; (b) if the cache skipped the re-ask: between-flush write lost; positive control: the existing `ask_flush_asks_a_flush_once_and_a_later_write_is_still_found`), `coalesce_by_res_merges_one_reservations_ranges`.
- `ASK_FLUSH_IN_TEST` thread-local override added (cfg(test)) so the coalesced path is testable without the env OnceLock.

## Switch table (all launch-only unless noted; off = byte-identical old path)
| switch | default | what it gates here |
|---|---|---|
| VICTORY_LOW_L0_DMA | unset (off) | FIX 1 open gate, per-run GPU-RO gate, prepare_for_l0_dma |
| VICTORY_LOW_PRIVATE_WATCH | 0 | the substrate; FIX 1 coalesce/split no-op in title_virtual_free |
| VICTORY_WC_BAR | unset (off) | FIX 2 placement (mode 3). WC registration is unconditional bookkeeping; consumers gated |
| VICTORY_ASK_FLUSH | 0 | FIX 3 coalescing (also needs a reservation noted) |

## What was NOT done
- No substrate rewrite and no per-GPU-RO-run L0 heap open (the FIX 1 engagement blocker). Recommended next step, needs design + independent refute + review + a WARP/card test before any run: open the L0 heap on the GPU-RO private RUN (the first 27 MiB GPU-RO run is ONE allocation >= 16 MiB, so it opens), with the per-run gate bounded to the opened heap's span and the bias relative to it; OR make the substrate allocate each L0-eligible buffer as one private region. The current L0Dma model assumes the heap covers the whole buffer (bias = page alignment only); a sub-span heap needs the gate to bound runs to the heap span.
- `private_whole` NOT generalized to multi-run (pointless: the host refuses multi-allocation spans anyway, MEASURED).
- No game run, no exe, no push (forbidden by the brief).
- WC_BAR mode 3 allow_uav-with-cutoff branch NOT added (stricter !allow_uav kept; WC buffers are no-UAV).
- Runtime FPS / SEND_OWN / card_mem / refr NOT measured (no game run; procotos-art's prize is THEIRS).

## Runtime fields to measure in the A/B (when MAX runs it)
- L0_DMA: `L0_DMA_STATS` MB/runs and `L0_OPENED` buffers/bytes opened. EXPECT 0 buffers opened until the FIX 1 structural blocker is addressed (the gate fix alone does not open the multi-allocation Card buffer).
- lowprivate frame line: "X ms in them, Y MB walked, N askings made run by run". EXPECT walks/askings to drop with VICTORY_ASK_FLUSH=1 (FIX 3).
- WC_BAR: `WC_MAPPED_BYTES` and the "mapped on the card" log lines (placed buffers/MB). EXPECT > 0 with FIX 2 + VICTORY_WC_BAR=3, if GPUUploadHeapSupported.
- "card memory the CPU maps supported=true/false" (GPUUploadHeapSupported at startup).
- Frame line: SEND_OWN, card_mem, refr ms (procotos-art's prize: SEND_OWN 2.37->0.93, card_mem 2.60->1.15, refr 15.4->11.25, FPS 16.50->19.55 - THEIRS, to re-measure).

## Commits (max/substrate-wire, base 4030004c9, head 5afef8ef9; each stage builds)
- `e1900cd4a` FIX 3 ask_once_by_res coalescing + FIX 1 prepare_for_l0_dma definition + inplace diagnostics (watch.rs, watch/lowprivate.rs, watch/lowprivate/tests.rs, inplace.rs).
- `eb0dc6bec` FIX 1 L0 per-range GPU-RO gate (shadow.rs).
- `5afef8ef9` FIX 2 committed WC registration + decommit clearing + is_write_combined + FIX 1 free-path coalesce no-op (wcnoback.rs, lib.rs, xmem.rs).

## check.py (run ALONE, quoted verbatim)
`- 05:33 CHECK build-substrate-wire 5e81405fd+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 93/0; inplace 12/0; replan 23/0; lock 150/0; smoke 334/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-053012-build-substrate-wire.log`

(The check ran on the working tree before the commits; HEAD 5afef8ef9 is that same tree. New tests also run individually and pass: 9 victory-gpu + 1 victory-hle. The two inplace diagnostics are counted in inplace 12/0.)

## Disk
C: was 13 GB free (below the 20 GB rule). Freed regenerable build cache only: own `build-substrate-wire/target/debug/incremental` (3.9 GB), `build-beside2/target` (3.6 GB, clean handed-back), `build-cullcount/target` (1.0 GB, clean), and after the check build `build-s5-fix/target` (1.1 GB, clean). No source touched, no builds running (verified each). Now 21 GB free. Built with CARGO_INCREMENTAL=0 to avoid regrowing the incremental cache. The dirty `build-codex-tree-sweep*` worktrees (active CODEX agent) were left alone. `build-substrate-wire/target/deps` kept for MAX's exe rebuild.