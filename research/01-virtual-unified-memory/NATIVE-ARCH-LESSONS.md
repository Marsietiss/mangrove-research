# NATIVE-ARCH-SHARE: transferable lessons for our lanes (2026-12-02)

Source: NATIVE-ARCH-SHARE.md (a parallel native Linux/direct-Vulkan effort on the same title,
evidence-led, strict labels). NOT our Windows/D3D12 path, but the memory/ownership/sync contracts
transfer. Ideas only; no credit; re-implement behind a switch. Their result was NOT a qualified
visible frame (dark) — so treat VERIFIED_IMPLEMENTED as "mechanism exercised", not "shipped win".

## Confirms our zero-copy direction
- **Large title-owned buffer imported without a shadow copy** = VERIFIED_IMPLEMENTED (isolated
  64KiB host-import GPU read/write VERIFIED_OBSERVED). Same goal as our W4A in-place / section-holder.
  Their path proves the import is achievable; our C1 already proved byte-exact narrow stores.
- **Placed-heap ownership: exact intervals accepted; partial overlap, second writer, premature
  remap REJECTED.** Exactly our S5 P0/P1 fixes (declared-slice store, twin-from-H, per-flight close,
  #4425 sentinel). Independent confirmation the ownership strictness is required, not optional.
- **Same bytes, several lifetimes**: section / CPU view / physical page / pin / sparse binding / heap /
  resource / descriptor are separate leases. Our section-holder + pin design must keep these separate
  (the persistent-views freeze idea died because it conflated them).

## Sync / wait lessons (relay, GX-A17)
- **A guest-memory wait is NOT a GPU in-buffer primitive**: honest translation = cut the submission,
  retain state, observe the word, resume in a chained submission. Matches our relay wait handling and
  the COPYUP-PULL P-1 deadlock (a fault waiting on a list that waits on the faulting thread).
- **Wait word (8B) and marker (4B at +8) share a page but not a value**; independent semantics, shared
  pin lifetime. Relevant to our fence/marker bookkeeping.
- **Recording != submission != completion != presentation** (five separate receipts). Our evidence
  discipline (a recorded command / completed clear / dark present is not a rendered frame).

## Cautions for our dark magic
- **"All upload memory is BAR1" REFUTED**; target GPU has a SMALL BAR, not full-VRAM CPU visibility.
  => our D4 (GPU_UPLOAD heap as our card copy's memory) must respect BAR1 pressure; CPU cache-mode
  (cached/WC/uncached) policy is DESIGN_LEAD, no perf claim. Our C1 tested 0x4 vs 0x404 but not a
  production cache-mode policy. Do not assume GPU_UPLOAD is free.
- **Readback in the normal frame path REFUTED**: the direct path avoids per-submit CPU waits and
  routine GPU readback (diagnostic opt-in only). => D1's log fetch must NOT add a per-submit CPU wait;
  it must overlap the relay's existing wait (the cost refute's point) or be async.
- **Detile shader read back ZERO in an isolated fixture** (texture population unproven). Caution for
  any compute-readback path (our D1 compare, tree pop-in): a completed dispatch is not correct content.

## Method lesson (matches CONDUCTOR)
- Stop at first unimplemented/contradictory op; preserve exact operands/ownership; tiny fixture proves
  ONE invariant; smallest patch; demand monotonic advancement (old stop gone AND next op reached);
  keep the evidence ceiling. This is our design-refute-build loop, independently arrived at.

## Lane mapping
- zero-copy S5/S8: ownership contracts confirmed; keep exact-interval + reject-overlap strictness.
- D1 copy-back: readback must be async/overlapped, not per-submit CPU wait; BAR1/cache-mode caution.
- copy-up: GPU-upload-heap (D4) respect small BAR; cache-mode unproven.
- freezes/persistent-views: lifetime separation confirms why conflating leases died.
