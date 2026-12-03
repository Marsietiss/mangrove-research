# ZEROCOPY-S6-COW-1: copy-on-write ring rename for guaranteed live zero-copy (design)

Goal: live L0 zero-copy on the MUTABLE ring that is epoch-correct BY CONSTRUCTION (not a
latency bet). Prompt-L0 (dad541dc5) is diagnostic only: record-to-execute stays ~one frame
of queue backlog vs a ~one-frame ring rewrite, so PB-23 is unchanged (L0-PROMPT-REVIEW-1
P0-1). S6 removes the race by renaming the backing instead of betting on timing.

## Mechanism (fault-intercepted copy-on-write rename)

- After flight N's direct L0 copy is RECORDED (source = ring span backing B_N), mark the ring
  span's pages READ-ONLY (guard) so the title's next write faults.
- The title's first write of epoch N+1 to the span faults. In the fault handler:
  - allocate a FRESH backing B_{N+1} (private, write-watched);
  - if the title writes the span only PARTIALLY per epoch, seed B_{N+1} with B_N's bytes
    (copy old->new) so the title's partial write sees the prior contents; if the span is FULLY
    rewritten each epoch, skip the seed (fresh zero page);
  - remap the ring VA to B_{N+1}; retain B_N (do not free) until flight N's fence retires;
  - resume the faulting write on B_{N+1}.
- Flight N's delayed L0 copy reads B_N, which the title can never write again (its writes now
  go to B_{N+1}). Epoch isolation holds regardless of GPU execution latency. GUARANTEE.
- Retain B_N to flight N fence (extend L0Dma lifetime / let_go to the renamed backing).
- The write-watch asking continues on the CURRENT backing (B_{N+1}); the guard is only the
  rename trigger, released after remap (so steady-state asking is not fault-driven).

## The load-bearing measurement

Is the ring span FULLY rewritten each epoch (no seed needed) or PARTIALLY (seed copy needed)?
If fully rewritten, S6 costs a fault + remap per span per epoch (cheap) and keeps live
zero-copy copy-free => the win. If partially, the seed copy ~= the S3 snapshot copy => S6 buys
a guarantee but not a copy saving; then S3 is cheaper and S6 is parked. MEASURE the write
coverage per epoch (write-watch named pages vs span size over N epochs).

## Cost / risk

- A guard fault per span per epoch (reintroduces fault cost the substrate avoided, but only
  the FIRST write of each epoch, then released).
- Seed copy only if partial writes.
- Remap churn: the substrate's make/back machinery handles remaps; frequent per-epoch remaps
  must not trip the alias/placeholder rules (the ring is un-aliased 32-bit reservation).
- Fault handler must not deadlock (holds mapping lock; the rename allocates + remaps; keep
  lock order acyclic; no landing takes PHYSICAL).

## Must-fail

- Flight N copy reads B_{N+1} (rename failed / guard not installed) => wrong epoch (canary).
- B_N freed before flight N fence => use-after-free / corruption.
- Seed skipped on a PARTIALLY-written span => title sees zero where it expected prior bytes.
- Guard left installed after remap => every write faults (perf collapse) / asking broken.
- Off => old path byte-identical.

## Gate

Design -> 2 refutes -> answer -> build in a SEPARATE worktree (max/s6-cow) to avoid the
uncommitted work-68 delta -> review -> MAX read -> write-coverage measurement -> road-clean +
fps A/B -> enable only if fully-rewritten (copy-free) else park for S3.
Classification (HARD rule 12-02): S6 COW rename parked = I_Lim (placed-heap GPU VA fixed at open; protect/release 87 under standing heap; per-4KiB-page guard fault cost; mandatory seed for partial writes) + U_Lim (per-epoch write coverage / a cheaper remap not yet measured). NOT H_Lim: hardware permits remap/rename; our D3D12/host implementation makes it costly. The ring-book give-back hook is the candidate cheap epoch event.
