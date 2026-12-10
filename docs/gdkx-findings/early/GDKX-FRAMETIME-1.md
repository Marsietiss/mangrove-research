# GDKX-FRAMETIME-1: frame-time plan from GDKX (memory angle), 2026-11-29

Kit: GDKX 10.0.26100.9661 (docs: [kit-ref:2ab7229e], [kit-ref:f87a4f4d], [kit-ref:0c95a724], [kit-ref:3bb613db]). Code: build-0.2.0-dev.21. Spot: heavy -2058.00,-5257.83,5.99, ~47 ms @7k, flat.
Bottom line: 1 of 4 ideas survives the skeptic. It is worth -0.3..-0.8 ms/frame, which is below ABAB noise (~1 ms). The memory angle does NOT get us out of the flat day. The 29 ms lane critical path (split_list_steps 22.4, split_refreshes 13.4; CRITPATH-1, REWRITE-PLAN-1) stays the lever.

## Ranked plan (rank = corrected gain x confidence / effort)

| # | Idea | Gain ms/frame (path) | Conf | Effort | Score |
|---|------|----------------------|------|--------|-------|
| 1 | Lazy landing for XMemVirtualAlloc private write-watched reserves (#3, 45 MB WC), stage 1 only | -0.3..-0.8 (+~0.5 thread-ms relay, off path) | medium | ~1 day | 0.55 x 0.6 / 1 = 0.33 |
| M | Counter-only add-ons in the same build (no behaviour change): see "Batch" | 0 (decides future work) | - | ~0.5 day | - |

### 1. Lazy landing for #3 (XMemVirtualAlloc private), stage 1
- Gain: #3 = 3.7-3.9 of 54 MB fetched (~7%). Landing lag 1.7 x 0.07 = ~-0.1. Refresh echo re-reads of #3 (3.4-3.7 MB/frame, per-range cost inside fan-outs) -0.2..-0.5 wall. Relay landing ~-0.5 thread-ms, off the path. Fetch and compare passes stay (stage 2 rejected), so 'MB fetched' does not drop.
- GDKX basis: [kit-ref:2ab7229e]: garlic/WC = GPU non-coherent; CPU WC reads are legal, so the fault-in path must stay (correctness, not only speed). [kit-ref:3bb613db]: GL2_WRITEBACK 0x8000 / GL2_RANGE 0x1000. The title must write back L2 and then fence before its CPU may rely on GPU-written bytes, so landing on first touch is never later than the console allows.
- Census: run 132931 #3 0x962440000+0x2d00000 (private, WC). Up 0.01 MB, fetched 3.7-3.9 MB/frame, title reads 0 / writes 0 pages at 100% armed. That came from the probe build that crashed. Its cause is now fixed in exp/uma-1 c9214c682 (watch re-guarded armed pages), so recheck it in the same run.
- Code sites:
  - victory-hle/src/modules/xmem.rs:133 XMemVirtualAlloc. :185 adds MEM_WRITE_WATCH only when `constrained && !placeholder`. :229 title_memory_allocated. NEW: call victory_gpu::title_memory_private(at, size) here when constrained, not a placeholder and write-watched. Today it is called only from :550 (XMemAllocDefault).
  - victory-gpu/src/lazy.rs:260 title_memory_private (REGIONS :212), :275 copy_made (alone rule: views/aliases stay off), :310 alone_in_region, :330 slot_for (LEAST, allowed), :701 land_range, :871 freed, MOST=64 (:95) demotes.
  - Guards NOT needed for XMemAllocDefault but needed here:
    - (a) Commit over a reserved range: XMemVirtualAlloc with base != null and MEM_COMMIT resets protection on committed pages and would expose ahead pages with stale bytes. Fix: land_range(base, size, Who::Other) before VirtualAlloc2 (xmem.rs:~190).
    - (b) The title's VirtualProtect is not exported by us (only measured, timeline/hooks.rs:189). Fix: export a title VirtualProtect that calls land_range first. Until that exists, eligibility is only safe if a counter shows 0 title protect calls in the region.
    - (c) Decommit/release is already covered: title_virtual_free xmem.rs:2246 -> title_memory_freed -> lazy::freed (watch.rs:4044). Unmap is covered by watch.rs:4002.
    - (d) Kernel/DirectStorage writes already land first (watch.rs:3498 KernelWrite, :3513 KernelFile).
- Same-output: the lazy.rs:1-80 invariant is unchanged. A page goes ahead only when the copy holds all of its bytes, checked while the page is read-only. Any first touch (title, safecopy, host read host.rs:13007, mapped write :13052, kernel) faults and lands the card's bytes before the access goes on, which is exactly what an eager landing would have left. The new guards (a) and (b) close the only two ways a page could become readable without a fault in this memory class. Views/aliases are excluded by copy_made.
- First cheap test (folded into the next substantial run, never a run of its own):
  - Build switch: live `lazy_virtual`. 0 = no new slots for virtual regions, and slots that exist are retired through the existing retire path. Launcher keeps VICTORY_LAZY_LAND=1.
  - One pair: lazy_virtual 0 / 1 at the heavy spot, re-teleport before each sample.
  - Lines to read: lazy line lazy.rs:997 (copies lazy +#3's, MB/frame landed into copies alone); pages landed on demand per second for #3 (want 0; >MOST -> demoted); the per-Who counters (OURS); relay 'landing in all' ms; the new title-protect-in-region counter (want 0); ms/frame at matched draws.
  - Keep if: on-demand landings ~0, the relay landing ms drops by >=0.3, the frame is not worse, and the picture is unchanged by eye. The expected gain is below ABAB noise, so the counters decide, not the frame time.
- Dependencies: none on UMA steering. (b) needs a new HLE export (small). The census recheck of #3 needs the c9214c682 probe fix (diag exe only).

## Batch: one build, one run
- Base: the current WORKBOARD baseline (dev.21/dev.22 tip) + idea 1 (guards a-c, live lazy_virtual, default 1 only after the pair passes).
- Counter-only add-ons (behind a diag switch, off in play launchers):
  - M1: per-copy 'pieces compared/hashed per frame' + EndQuery stamps around each record_card_passes batch (host.rs:2972, call :8033; reuse host/stamps.rs heap). This gives card ms in our compare passes, which decides whether any 'no compare' work is worth a design.
  - M2: per-copy 'uncovered fill/copy KB/frame' for #1 (GDKX-MINE-5 sec.2 class 3). This is the measured blocker for any execution-time read (Option C).
  - M3: read-fault census on #1's guarded blocks: rotate 1/16 of the blocks to NOACCESS per second, ExceptionInformation[0] 0 = read / 1 = write in the watch.rs guard handler, restore READONLY on a read. This needs the c9214c682 base and lives in the diag exe only.
- Run: <=3 min diag at the heavy spot (M1-M3 + the #3 recheck). Then the lazy_virtual 0/1 pair in the play exe, stacked with whatever other change the next batch carries. STOP-RUN after 3 census lines / after the pair.

## Refuted (do not re-propose without new data)
- Option C, #1 174 MB heap in GPU_UPLOAD at the title VA. Not same-output: the card would read at execution time, ~20-30 ms after our snapshot, while unfenced class-3 writes into fill/copy sources are measured (11-13 KB/frame at cap 32, 37-43 at cap 512). #1 is a cached physical view (likely CPU-read), yet only 0-1% was armed. Title reads of BAR run at 13.3 MiB/s (100 KB/frame = ~7 ms). There is no exact fallback: VirtualProtect on a BAR VA fails with err 87, and a remap leaves an unmapped window. Its gain was inflated by guard-lock time, which the closed guard-lock split already showed does not reach the frame. It survives only as census M2/M3.
- Option A card_bar A/B (exp/uma-1). The BAR stores replace send_own's WC memcpy byte for byte (1.70 ms for 32.13 MB vs 1.8-2.0) and run synchronously in card_before (host.rs:7797/:8045 uma1). The card-copy bucket was not lower in 132931 (5.6-8.5 vs 3.4-5.4). card_idle (:7747) ignores the RELAY_COPY queue. Gain ~0..-0.7, below threshold, so no run of its own.
- Lazy stage 2 (no fetch / no compare, synchronous GPU copy in the fault handler). It can deadlock or stall: the fault can hit lane/refresh threads holding QUEUE_ORDER or the submit lock while it waits on flights. Without the fetch, the CPU side also goes stale for later sends.
- Aliased #2/#4/#5 sharing one BAR backing. It inherits all of Option C's defects. Demotion loses title writes (err 87, no thread freeze), and a 50 MB copy in the handler would stall ~20 ms. #4/#5 are cached alias views (the classic CPU read alias). GPU-VA redirection does not exist in our tree. The doc's descriptor-heap line does not support 'one CPU view per WC heap'.
- Doc claim corrected: [kit-ref:0c95a724] has no line saying WC/NOCACHE are fixed at reserve (GDKX-MINE-6:84 marks it unverified). The 32BIT flag means auto VAs in the low 4 GB; our 0x3e7b0000 choice is ours, not the doc's.
