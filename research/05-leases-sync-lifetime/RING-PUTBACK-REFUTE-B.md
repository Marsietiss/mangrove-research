# RING-PUTBACK-REFUTE-B (independent, lens B: cost, evidence, can the tests fail). Documents only.
Code: max/substrate-wire worktree build-substrate-wire (read only). Labels: CODE / MEASURED / KIT / GUESS.
Sources: code graph MCP not used (files named in the brief, direct reads of shadow.rs/memclass.rs; graph is a snapshot 3 commits old). Kit graph not used: no console guarantee is in question beyond the PB/MEM ids already quoted. Exa not used (not expected).

## Verdict: BUILD WITH CHANGES (small, switch default off, and only after the cheap alternative is weighed, see P1-3)

## What I could not break
- Mechanism (CODE): land_card (shadow.rs:8525) has no GPU-RO or ring test; card/held/title merge rule makes a put-back on a GPU-RO run a title store, not a shader write. I found no other source either.
- Size (MEASURED, all 2291 'L0_RING per frame' lines of run 20261202-085042): ring fetched/landed mean 8.02 MB/frame, put back mean 0.019 MB, max 0.06, 130 frames at 0.00. So about 0.24% of landed ring bytes, not 1%. Real but tiny.

## What the proposal gets wrong or leaves open
P0-1 (CODE, the test can pass vacuously or not toggle). The switch is read once via launch_var!, a process static. One test process cannot run "switch ON" and "switch OFF control" in turn. Needs a seam like the L0_CLASS_IN_TEST thread-local (shadow.rs ~13120): `fn ring_noputback() -> bool` that checks a test thread-local first. Without it the OFF control is not runnable and the must-fail claim is untested.
P0-2 (CODE, vacuity of the ring setup). The title test rigs use `l0_dma: None` (unbacked_kind, shadow.rs:8470) or `allow_uav:false, off:0, span_len=bytes` (13038: that is NOT a ring: l0_is_ring needs allow_uav, span >= L0_DMA_MIN = 16 MiB (1020), and not whole-buffer). So the test must build a Card with L0Dma{allow_uav:true, off != 0 or span < len, span_len >= 16 MiB} over a real >= 16 MiB title allocation T. Cheap (no GPU: unbacked_kind with card=true, then patch `card.l0_dma` before Arc, as 13100 does with a rig; the D3D12/WARP rig is not needed for land_card, which only reads card.dirty/sent and calls land::piece). First assert in the test: `shadow.l0_ring_covers(lo,hi)` is true and `range_is_gpu_readonly(T, lo, hi)` is true; otherwise the skip never fires and ON == OFF == "V2 survives" cannot be told from a broken guard.
P0-3 (CODE, global state). range_is_gpu_readonly reads the process-global memclass RECORDS (memclass.rs:248). Parallel tests that record/free overlapping addresses race. Use a unique T (real allocation address, as test 12516 uses fixed 0x2000_0000: do NOT copy a fixed base; two tests on one base flake) and free the record at the end.

## The must-fail test (sequence, refined) - name: `ring_putback_skips_gpu_ro_ring_piece`
1. T = real 32 MiB alloc, ring span = [16 MiB, 32 MiB); record GPU_RO (0x1404) over the span. shadow.data (held) = X; T = X.
2. Title stores V1 into T, `now` buffer = V1 (what the card read). Then T = V2 (V2 != V1, != X; make dwords distinct in every dword, an aligned 64 KiB piece).
3. Switch ON: `land_card(&[(lo,hi,now_ptr)], after, ..)` returns 0 and T == V2 for the whole piece. Also assert held (shadow.data) is left X (not V1), so the next refresh still sees T != held. (The proposal says "do not touch held"; test it.)
4. Switch OFF control: T == V1 afterwards, returns > 0. Must fail on today's code for the ON case (that is the must-fail) and the OFF case must pass on both.
5. Positive control (a): same flow on a piece outside the ring span, title == held (X), now != held: lands (T == now). (b) a piece inside the ring span but the class recorded WC (0x2404) or UNKNOWN: still lands (so the GPU-RO test is the one deciding, not the span alone). (c) a piece straddling the ring edge (half GPU-RO): decide and pin it. CODE: range_is_gpu_readonly needs the WHOLE piece GPU-RO, so an edge piece is not skipped and still loses V2 (a leak of a few pieces; document, or clip parts to the RO sub-ranges instead of whole-piece).
6. Same three for `card_merge_relay` (8379) separately; it is a different entry and the proposal names it without its own test.

## In-game proof (what line, what number)
- Today's line has the figure (MEASURED): `landing N pieces X MB, 0.02 MB put back in title memory`. With the fix ON the put-back on the ring must go to 0.00 in EVERY frame (today 2161 of 2291 frames are non-zero). Count only after the 'share 0%' print bug (host.rs:7483-7515; swap(0) read twice) is fixed, else the share cannot be read, though the put-back field is unaffected.
- Must NOT change: ring fetched/landed pieces and MB (8.0 MB: this fix still fetches), `sent` per frame (~3.5 MB), non-ring put-back, frame time within noise. If the put-back drops to 0 AND the title's next-refresh dirty bytes on the ring rise by about the same 0.02-0.06 MB, that is the "V2 stays and is re-sent" signature (add one counter: ring bytes skipped by the guard; it is the proof the guard fired, not the put-back falling by chance, e.g. a quiet scene).
- Honest limit (GUESS): the counter proves the put-back stopped, not that a visible bug went away. 0.02 MB per frame is 5k dwords; no flicker is attributed to it anywhere on the board. Do not promise a visual fix.

## Cost of the per-piece check (CODE + MEASURED)
- range_is_gpu_readonly = RECORDS RwLock read + BTreeMap range + a Vec alloc per call (memclass.rs:248). Per piece ~0.3-1 us (GUESS), x ~124 pieces/frame (MEASURED, mean 8.0 MB / 64 KiB) = 0.04-0.12 ms/frame CPU summed over land threads, vs 2.17 ms/frame merging summed (MEASURED mean). Acceptable, but needless: compute once per land_card: if !l0_ring_covers(from,to) skip the whole check; else call range_is_gpu_readonly once over [max(from,a), min(to,b)) and only fall to per-piece if it is false. One call per land, zero allocs for non-ring copies (the common case, every other shadow pays one Option check on l0_dma).
- Off path: one cached bool load per land_card; byte-identical.

## Skip the FETCH too (mirror unified_back=1)?
- It is the better change if anything is built. MEASURED means per frame: ring fetch 8.02 MB; fetch waits holding a ring piece 0.74 ms whole, 0.35 ms scaled by ring bytes (upper bounds, log's own words); land merge 2.17 ms summed over threads (CPU, wall less). So at most ~0.35-0.74 ms of fetch wait plus the merge CPU (~2 ms summed, ring share ~98% by landed bytes) per frame, and it removes the lost-write window entirely (nothing lands, nothing to protect) instead of patching its tail. Saved copy-back also frees the 8 MB PCIe/readback per frame (not measured as ms).
- Cost: it is the same decision unified_back=1 already takes through memclass::leaves(ReadOnly,GPU_RO) (CODE, board 09:2x), but under Mode::Off the declare step puts GPU-RO runs into the written set (host.rs:10307-10316). A change there is on the declare path, bigger blast radius than a landing skip, and needs the same "GPU-RO only by the title's own word" test.
- So: fix at declare (no fetch, no land) rather than at land; the land skip is then dead code. Do the land skip only as the cheap stopgap if declare is not touched.

## Is this config worth fixing, or tell users "L0 needs UNIFIED_BACK=1"?
- UNIFIED_BACK=0 is what the user's head/stretch fix runs (board 3i / 05:32 / 05:40 lines: WC_NO_BACK=2 + 256 lists + UNIFIED_BACK=0; "stretch gone, flicker reduced not gone"; copy-back 25 -> 0.5 MB). I cannot show from the documents which of its settings buys the effect: the 3i state changed WC_NO_BACK, lists and UNIFIED_BACK together, with no UNIFIED_BACK=1 arm of the same set (GUESS: the effect comes from WC_NO_BACK=2 plus lists, and UNIFIED_BACK=0 only keeps the older "everything declared" copy-back; unproven).
- Board 09:2x already says the ring traffic is an artifact of that experimental setting, and 09:4x claims this fix as a "first step only under UNIFIED_BACK=0". Building code for an experimental config whose shipped counterpart already leaves the ring on the card is cost without a user: the config is breaking MEM-A26 / LD-A11 and ships OFF.
- Cheaper decision first (P0 sequence): run the head-fix set with UNIFIED_BACK=1 (+LOW_L0_DMA=1) once, same scene, and see whether stretch/head stays gone. If yes: do not build; document "L0 needs UNIFIED_BACK=1". If no (UNIFIED_BACK=0 is truly needed): build the declare-level skip (above), not the land patch.

## Sequence
P0: (1) the UNIFIED_BACK=1 arm of the head-fix set (one eye run, already planned as the L0 ABBA on board 09:4x if it contains it; do not add a run). (2) Fix the share print bug (6 lines, host.rs:7483), count-only, so any later number is readable.
P1: (3) If P0(1) shows UNIFIED_BACK=0 needed: smallest fix = at the declare step, leave GPU-RO ring pieces out under Mode::Off when VICTORY_L0_RING_NO_BACK=1 (default off), reusing memclass::leaves(ReadOnly, GPU_RO, ..) (one call, same gate as the shipped mode). Test: declare-level, named `mode_off_ring_declares_no_gpu_ro_piece` (must fail on today's code: piece declared; positive control: a WC-class or non-ring piece still declared). (4) Else, stopgap = land skip with P0-1..3 fixed above.
P2: (5) counter "ring bytes skipped by the guard"; (6) edge-piece clipping; (7) a card_merge_relay test; (8) kit: none needed.

## Could not check
No frame times are in the L0_RING lines (no ms per frame total), so "what it saves in frame ms" is only the fetch/land figures above, not a measured frame-time gain. Whether the 2161 non-zero frames are title X->Y->X reverts or real V2 stores is unseen byte by byte (inference as in RING-PUTBACK-1).
