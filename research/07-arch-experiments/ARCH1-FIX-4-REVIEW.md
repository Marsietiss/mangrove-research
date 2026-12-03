# ARCH1-FIX-4 review

Diff `git diff 89835ff77..6bf276c59`, `W\build-arch1`. Paths are `crates/victory-gpu/src` unless said. Review for an **experimental canary run** only. No code edit, build, test or game run by the reviewer. Rig exe hash matches the recipe pin (`89343496...56E0`).

## VERDICT: RUN WITH CHANGES (run and reading rules; no rebuild needed). No P0.

Rules for the run:
1. Fresh copied save; do not keep it.
2. End the run at the first `the title's VirtualFree failed` warn or `L0 DMA: the card did not finish` error.
3. Judge mismatches by counting `prompt L0 canary:` warn lines (and `canary could not` warns), not the per-frame figure.
4. The new route counts as exercised only with per-run opens > 0 AND ARCH1 direct well above the old 0.12-0.16 MB/frame. `CANARY_RUNS>0` alone proves nothing.
5. "0 mismatches" means no change seen between record and the prompt copy. It is not content stability. Do not say GPU-RO bytes were kept off. No ms.

## P1

**P1-1: the canary can read as a false zero, and its count does not prove the new runs were sampled (CODE).**
- `CANARY_MISMATCH` and `FALLBACK` are divided by frames and printed `{:.0}` (host.rs:7631-7648). Under half a mismatch a frame prints `0`. Each canary call with a mismatch does warn (host/send.rs:505-523).
- Compared runs are not split by heap kind. Run 210324 already shows 18-20 compared per frame, 0 mismatched, from the old heaps (MEASURED). So the recipe gate "direct > 0 and CANARY_RUNS > 0" passes with no per-run heap.
- By code, per-run runs ARE sampled: they sit in `copy.l0_runs`, and `prompt_runs` samples each at its copy offset (host/send.rs:1005-1034). A submission that falls back to the deferred list is not sampled.
- The sample is title memory at record. A rewrite between the CPU refresh and record is in both sides. FIX-3's CPU-side comparison was not added.
- Smallest fix: print since-start raw totals; count compared and mismatched for `off != 0 || span_len < len` heaps; compare the destination with `card_data()` under its own counter.

**P1-2: "GPU-RO ranges kept OFF the arch1 route" is true only for runs that are wholly GPU-RO (CODE).**
- `ro` needs every piece GPU-RO (shadow.rs `range_is_gpu_readonly`, ~:2083). Dirty runs are merged across class boundaries (`push_dirty_runs` :3027-3036, `joined` in `card_dirty` ~:2496) and the gate gets the merged run.
- A run that straddles a GPU-RO and a WC part has `ro = false`, so `arch1_admit` sends its GPU-RO bytes direct. The tests only use runs inside one half.
- The ARCH1 log line (host.rs ~:7565) and the recipe text overstate it.
- Smallest fix: refuse arch1 if ANY piece of the run is GPU-RO; must-fail run `[wc-4096, wc+4096)`.

**P1-3: carried hazards, with far more traffic if the run works.**
- Put-back on the landed subset (ARCH-1 B4 / RING-PUTBACK-1) can lose newer title writes. Expected direct traffic goes from ~0.15 to ~18 MB/frame. Whether it happens on these copies: U_Lim.
- Let-go finds heaps only through `BUFFERS`: a released title buffer is removed (`unregister`) while lists may still hold its copy and heap; `take(256)`; overlap uses the buffer range, not the 64 KiB-rounded span; `XMemFreeDefault` ALLOC_32BIT has no let-go; a second concurrent let-go returns early. Any of these gives a failed free, not a use-after-free. Whether the title hits one: U_Lim.

## Answers

**1. Off byte-identical (`VICTORY_ARCH1_DIRECT=0`): yes in victory-gpu, not quite in xmem. RUN.**
- New work is behind `arch1_direct()`: `l0_candidates` (shadow.rs:1896), the class note (`arch1_ws`), the send gate (`ro` reduces to the old `allow_uav && ...`, `arch1_admit` false), `by_address` (~:11304), the host prints.
- The new warn in `title_virtual_free` (victory-hle xmem.rs:2712-2734) is NOT gated. It runs only on a failed free. Logging after `VirtualFree` may also overwrite the last-error value the title reads next (by reading; not measured). Before any merge: restore it with `SetLastError` after the warn.

**2. Crash / corruption. RUN WITH CHANGES.**
- Across a region boundary: no. `place_part` asks again over the 64 KiB-rounded span and needs one committed private RW region (inplace.rs:120-126, :732-741), else fail-closed. Only the largest candidate is tried; if its rounding leaves the region, the copy gets no heap (`run gone` in the L0_DMA line).
- Decommit or free under a standing heap: the host refuses it (87), so the pages stay. No use-after-free found.
- Let-go on free: `title_memory_freed` (watch.rs:7103-7120) overlaps on the whole buffer range, which contains the sub-region, so a per-run heap is covered, within the P1-3 gaps. `lowprivate::back` uses the same function; `LOW_PRIVATE_WATCH` is off here.
- Error 87 on the title's free: the title gets 0 and the memory stays committed. Our notes were already dropped before the call (xmem.rs ~2690-2707). It is only warned (first 8, then every 1024th), with no periodic line. The message blames a heap whatever the cause. How the title reacts: U_Lim. A title `VirtualProtect` failure is not counted at all.

**3. Lifetime: yes, inherited from the ring path. RUN.**
- Same `L0Dma` in `Card.l0_dma`; `has_l0_dma` takes `L0InLayout` (host/send.rs:791-795). Let-go: gone -> layouts 0 -> prompt fence VALUE -> `FINISHED >= started+queued` (shadow.rs ~:2190-2218); a 5 s timeout retires the slot. The relay stores `FINISHED` after `card_done` (host.rs ~:10665-10672); its value check is taken from the FIX-3 review, not re-read.
- Test gap: `arch1_per_run_heap_is_not_let_go_while_a_layout_is_in_flight` holds only `L0_IN_LAYOUT`. No unfinished flight or prompt value is set up, so the fence-value half has no must-fail on this path.

**4. Reachability: the path executes; its yield is U_Lim. RUN.**
- Run 210324 with these switches: `fallback tried 133 (0 opened)`. Those 133 now enter the walk. Whether any has a committed private RW sub-region is not known; `~17-18 MB/frame` is a prediction. If they are mapped views, direct stays ~0.15 and the class line is the result.

| counter | nonzero possible on this config? |
|---|---|
| per-run opens / bytes | yes, if a sub-region opens |
| class: mapped / reserve / protect / region | yes; their sum should match the not-private refusals (~133), which is the control |
| class: query failed | practically never |
| by-address never tried / skip never tried | only if `by_address` runs (memory.rs:228, :365, :431); not shown for this run: U_Lim. The skip one also takes any heapless `changes_only` copy |
| SKIP_SPAN | yes, for multi-region buffers |
| failed-free warn | yes, only on a failure; no test fires it |

- Canary on the new runs: sampled by code, not separately visible (P1-1).

**5. Lease: I_Lim is the right label, but the claim is too wide and one cite is wrong.**
- Right for private memory under an address-opened heap: inplace.rs:33-35; software adapter, read-only inside the part = false (`WRITE-PREVENTION-ROUTES-1.md:13`); 5080 per `ARCH-2.md:69`.
- The cited test at inplace.rs ~2658 asserts that a **VirtualFree** release fails 87, not a VirtualProtect.
- "Cannot protect the pages the card reads" does not hold for section-backed memory: on the 5080, with the heap on our view A, the title's view B of the same pages could be protected (13/13, `WRITE-PREVENTION-ROUTES-1.md:14`, MAX-ZEROCOPY0 row 2).
- Protect-before-open is weaker than the board says: restoring RW under the heap would be expected to fail too (inferred, unmeasured), so each release would need the heap closed.
- Smallest flipping experiment: card test with one `SEC_COMMIT` section and two views; heap on A; guard B from record to the fence VALUE; a second thread stores into B. Pass: the store faults and waits, the card reads the old value, RW restores with the heap standing. Broken arm without guard must read the new value. It applies to the 133 only if they are, or become, section views (the class line says which).

## Not checked, and sources
`merge_piece`, landing code, relay fence wait and the check log beyond the two new tests' `ok` lines were not re-read. One run's log (210324). graphify-code used first (snapshot is stale; lines checked in the worktree). GDKX kit / graphify-kit not used: host-code questions. graphify-notes not used: grep of the board and design notes instead. Exa not used: no question was settled from outside sources.
