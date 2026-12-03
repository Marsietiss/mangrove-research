# RING-PUTBACK-1 (read only; code at max/substrate-wire 5fbeaad01, worktree build-substrate-wire)

Sources: code graph MCP not used (direct reads, files are few and I knew the symbols from the brief; the graph is 3 commits old); kit graph not used (no console guarantee needed beyond the PB rules in ZEROCOPY-PB-CONTRACT.md); Exa not used. Lines are from the worktree.

## Verdict: CONFIRMED (mechanism, CODE). That the 0.02-0.06 MB are lost title writes is an inference (below), not seen byte by byte.

## Sequence (CODE)
1. Refresh reads title memory into the CPU side `Shadow.data` and notes dirty ranges (`card_dirty`, shadow.rs:1963; `card_changed_runs`, 7911). `data` is the merge's "before" (`held`).
2. `host/send.rs:455,471` routes GPU-RO runs >= 512 B to `l0_runs`. They are NOT copied through `memory` (`moves`, send.rs:503 holds only `copy.runs`). `Own::record` (send.rs:571-581) issues `CopyBufferRegion` from the live title heap, so the card gets title bytes AT EXECUTION. `data` is not touched again. shadow.rs:1011-1015 states this trade-off in words (CP-A25 weaker).
3. After the flight, the ring piece is fetched (a declared allow_uav buffer, so whole 64 KiB pieces; host.rs:10307-10316 counts it) and landed: `land_card` (shadow.rs:8525) -> `land::piece` (land.rs:687) -> `safecopy::merge` (safecopy.rs:181). Rule: a byte where card != `held` goes to title memory if the title's byte differs (dword store), and `held` takes it.
4. Without L0 the card holds exactly `held` at execution, so card != held means a shader wrote. With L0 the card holds title bytes newer than `held` wherever the title wrote between step 1 and the copy. Those bytes read as "GPU writes".
5. Protection (`skip`, shadow.rs:8533-8544): ranges in `card.dirty` plus sends numbered after the fetch (`sent.near`). `dirty` is only filled at refresh (step 1: write-watch bits are read once per submission). A title store AFTER the last refresh is in neither list when `land_card` runs, so it is not skipped.
6. Hence: title stores V1 (before the copy), the card reads V1, the title stores V2 after the copy and before the land, and the merge writes V1 over V2 (`merge`: title != card gives a dword store). That is a lost title write. It breaks MEM-7, PB-10 and PB-23 ("a title write after the epoch belongs to a later flight and must not alter the earlier flight's destination"; here it also alters title memory, which is worse). `put_changed` does not help: it only skips equal dwords.
7. Why a nonzero put-back is nearly proof: the run is GPU-RO (`range_is_gpu_readonly`, shadow.rs:8094), so no shader writes it. A put-back byte needs card != held (true only if the title changed it, step 4) AND title != card at land (the title changed it again after the copy; the card never reads older than the title). So every put-back byte on the ring is a title write that the put-back overwrites (or an X -> Y -> X revert). I found no other source. MEASURED size: 0.02-0.06 MB per frame of ~3.5 MB sent per frame, about 1%.

## Checks asked for
- `held` refreshed for L0 runs? No (step 2). That is the cause.
- Hash/compare marking ring pieces on a GPU-RO buffer? The compare is per piece and does not know the run is GPU-RO; the whole declared buffer is compared (host.rs:9636, 10112). No exclusion. Pieces get fetched because the buffer is declared written (7.5 MB fetched per frame, about 2x what L0 sends).
- Ring excluded from copy-back anywhere? No: `land_card` and `card_merge_relay` (shadow.rs:8379) have no ring or GPU-RO test; `l0_ring_*` is counting only (diagnostic).
- Other causes: (a) rounding at run edges: `merge` stores only dwords that differ, and the sub-dword path (safecopy.rs:187-205) only when unaligned; both need card != held, so not a separate source. (b) A shader really writing: only if the title re-protected the span RW after the heap opened (the span is judged GPU-RO at open; the per-run gate re-checks `range_is_gpu_readonly` at layout, but a flight laid out before the change could still land). UNKNOWN, not measured. (c) allow_uav alone is not a cause (the gate only admits GPU-RO runs).
- Race note: the lost-write window is [last refresh read, land], about one frame. Pure CPU-path copies have it too only for real shader writes.

## Smallest fix (GUESS, not built)
Switch `VICTORY_L0_RING_NO_PUTBACK` (default off, read once, `launch_var!`). On: in `land_card` per piece (shadow.rs:8548 loop) and `card_merge_relay` entry (8393), `continue`/return 0 when `self.l0_ring_covers(lo, hi) && range_is_gpu_readonly(self.start, lo, hi)`. Do not touch `held` or title. Off: no code path changes, byte-identical. Effect: the title's later write stays; the next refresh sends it (watch bit) as a normal dirty run. Rule kept: MEM-7, PB-23. Cost: none (landing is skipped). Later step (not this fix): do not fetch these pieces at all (saves ~7.5 MB/frame of fetch, 0.3-0.7 ms scaled).
Risk: a span that went RW and a shader write on it would be dropped; the `range_is_gpu_readonly` re-check at land time covers it where memclass is current.

## Must-fail unit test (to write; shadow.rs l0_dma_tests, using the `Shadow::unbacked_kind(card=true)` + `L0Dma{off,span_len,allow_uav:true}` setup at 13038/13107)
1. Title memory `T` (real allocation), copy `held` = X, GPU-RO class recorded via `memclass::title_memory_protection(..0x1404..)` (as test 12516).
2. Title stores V1 (card read it: `now` buffer = V1), then stores V2 into `T` (after execution, no refresh).
3. `land_card(&[(lo,hi,now_ptr)], after, &mut notes)` with the switch ON must leave `T == V2` and return 0; with the switch OFF it leaves `T == V1` (the lost write; this is the control that must fail the old code).
4. Positive control: the same piece outside the ring span (or not GPU-RO) still merges a real shader write (`now` != held, title == held) into `T`.
Needs L0_RING span: `l0_is_ring(allow_uav=true, off!=0 or span<len, span>=16 MiB)`.

## 'ring share 0%' print: BUG (CODE), host.rs:7483-7515
`n(i)` is `L0_RING[i].swap(0, ..)` (7483): reading a counter zeroes it. `FETCH_BYTES` (7501 then 7506), `FETCH_PLAN_BYTES` (7505 then 7506), `LAND_BYTES` (7510 then 7515), `LAND_ALL_BYTES` (7513 then 7515) are each read twice, so the second read in `share(..)` is 0 and prints 0%. The real shares are ~47% (7.57/16.21 MB) and ~98% of landed bytes. Fix: read each into a local once, then print and divide. The scaled-ms figures are computed at record time (`ring_fetched`, shadow.rs:1253) and are correct.

## FIX AS BUILT-TO-BE (MAX, 10:1x 2026-12-02), answering RING-PUTBACK-REFUTE-A + -B (both BUILD WITH CHANGES, no P0)
Contract map: keeps LD-A1 (statement 3: bytes the GPU never stores keep the CPU's value) on MEM-A29/A30 (GPU-read-only memory is not GPU-written by a conforming title); README section 5 row 30 closed by it; does NOT take unified_back=1's write-combined skip (README row 16, MEM-A26 break). Stricter than unified_back=1 nowhere except the land-time recheck (safe side). SILENT: DirectStorage / copy-queue / resolve writes into GPU-RO cannot be told from CPU writes (GUESS, refute A 6): they are not shader stores, so the GPU-RO protection still holds for them per MEM-A29; recorded, not tested.
Switch VICTORY_GPU_RO_LEAVES=1 (launch, default off = byte-identical: the new check sits ahead of existing statements, no reorder).
1. DECLARE time (refute A P1-1, refute B 5): in Mode::Off (UNIFIED_BACK=0), a piece whose memclass class is GPU_RO is not declared for fetch/land, exactly memclass::leaves' GPU_RO test, for every shadow (refute A P1-2: not only l0_is_ring; whole-buffer and small L0 heaps and non-L0 copies alike; without L0 it only saves the useless fetch).
2. LAND-time recheck kept: land_card / card_merge_relay skip a piece only if it was declared left at layout (carry the decision, not a new class read: a protection flip RW->GPU_RO between layout and land must still land the shader write; refute A P1-1 must-fail).
3. Mixed 64 KiB blocks (refute A P2-1): GPU_RO sub-ranges go on the existing skip list, held set to the card bytes for them; a block with any non-RO page still lands its non-RO bytes.
4. Counter: skipped pieces/bytes per frame in the L0_RING/land line; FIX the L0_RING print bug first (host.rs ~7483-7515: n() swap(0) reads FETCH_BYTES/PLAN_BYTES/LAND_BYTES/LAND_ALL_BYTES twice -> 'share 0%').
Tests (refute B 2-3), via a thread-local seam like L0_CLASS_IN_TEST (launch_var! is a process static):
- contract_ld_01d_a_live_sent_byte_is_not_stored_back: real >=16 MiB allocation at a unique address, L0Dma{allow_uav:true, off!=0}, assert l0_ring_covers && range_is_gpu_readonly first (not vacuous); title 1 at refresh, 2 sent live, 3 after execution; land leaves 3, held stays the card bytes; switch-off control leaves 2 (MUST FAIL off).
- contract_ld_01d_b_flip_to_gpu_ro_after_layout_still_lands (refute A P1-1 must-fail: a land-time class read would drop it).
- contract_ld_01d_c_positive_controls: a piece outside GPU_RO lands; a WC or UNKNOWN class piece lands; card_merge_relay path tested separately; a piece straddling the GPU_RO edge: RO part skipped, rest lands (pin it).
- mode_off_ring_declares_no_gpu_ro_piece (refute B 6).
In-game proof (one count launch, same scene as 085042): ring put-back 0.00 MB every frame (today 2161/2291 frames non-zero), ring fetched MB ~8 -> ~0, sent MB ~3.5 unchanged, skipped counter ~8 MB. Shows the put-back stopped; claims no picture fix by itself.
