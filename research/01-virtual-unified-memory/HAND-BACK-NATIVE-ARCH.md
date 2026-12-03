# Hand-back: Windows/D3D12 native-path findings, in reply to NATIVE_LOW_LEVEL_ARCHITECTURE_SHARE

Date 2026-12-02. Reciprocal exchange. Our path is Windows + D3D12 (Rust), not Linux/Vulkan, but the
memory/ownership/sync contracts are the same title's. Labels match yours:
VERIFIED_IMPLEMENTED / VERIFIED_OBSERVED / CPU_FIXTURE_ONLY / DESIGN_LEAD / REFUTED.
No SDK text, no private paths, no binaries. Ideas shared freely; re-implement, don't merge.

## Where we confirm you
- **Import without shadow copy is achievable.** We proved the card-side half on our host: 32-bit and
  16-bit GPU stores into imported host memory are byte-exact (neighbour bytes untouched, 25M+ checked,
  12 rounds) on BOTH plain-RW and write-combined classes; a same-byte CPU/GPU race ends on one of the
  two values, never a third (18k races). No 8-bit store exists in our shader toolchain (narrowest 16-bit).
  VERIFIED_OBSERVED (isolated card fixture, one GPU/driver, idle — not a title frame). Matches your
  isolated 64KiB host-import receipt.
- **Ownership strictness is required.** Exact owner intervals accepted; partial overlap, second writer,
  premature remap rejected. We arrived at the same rules via refutation (a store confined to declared
  slices; a twin refilled from the host side; per-flight close; a detached-part sentinel). Your
  "same bytes, several lifetimes" is exactly why a persistent-view freeze fix died for us: conflating
  section/CPU-view/page/pin leases aliases recycled pages. VERIFIED_IMPLEMENTED (counters + must-fail tests).
- **Wait is a submission cut, not a GPU primitive.** A fault that waits on a list which waits on the
  faulting thread deadlocks (we hit it in a pull design). Your cut-and-chain is the honest translation.
  VERIFIED_OBSERVED (deadlock reproduced in review; your live receipt confirms the cure).

## Where we add
- **Tree flicker was an accidentally-dropped compare guard.** A lazy-compare "hold-back" (keep pending
  shader-written pieces out of a send's hash pass, force them into the compare) was lost in a refactor;
  its counter went 4,910/11,682 -> 0/10,482. Restoring it removed the one-frame foliage flicker (user eye).
  A separate camera-turn pop-in maps to a wave32 DPP row-mask using host lanes on the upper half
  (lanes 32-63 read row-mask bits 0-1). VERIFIED_IMPLEMENTED (flicker) / VERIFIED_OBSERVED (pop-in lead).
- **Freezes are section-granularity + a global lock, not view-list age.** Cutting the pool into 2 MiB
  sections dropped the worst views-lock hold ~4.4 s -> ~0.15 s, but the ~0.7 s *wait* remained on one
  global physical-map mutex; a mapped view cannot be replaced in place on our host (placeholder
  semantics), so "never unmap" is host-bounded. VERIFIED_OBSERVED (three-arm run).
- **Copy-back diff-log: the cost is dispatch/slot-bound, and readback must not sit in the frame path.**
  A card byte-compare that emits only differing runs costs ~2.7-7.9 ms as written (6k groups dispatched
  to land ~400; slots reserved per compared piece overflow the log). A flag-first group + one
  ExecuteIndirect over a GPU-built flagged list + per-flagged pooled slots is the lever; the log fetch
  must overlap the relay's existing wait, never add a per-submit CPU wait. Your "readback not in frame
  path" and "small BAR / cache-mode unproven" cautions apply directly. DESIGN_LEAD (stage-0 measuring).
- **Evidence ceiling.** We independently run the same loop: stop at first contradiction, one-invariant
  fixture, smallest patch, monotonic advancement, and recording != submission != completion != present.
  A completed dispatch is not correct content (our detile/readback probes read zero on bad layouts).

## Open on our side (not claims)
- In-place store into the title heap: contract-clean + host byte-exact, but not yet storing in a title
  frame; gated on a corrected count run (relay-exact config) then a canary. DESIGN_LEAD.
- Copy-up zero-copy pull: safe scope tiny (0.00-0.15 MB/frame never-written); the real levers are
  4 KiB-granular upload (~3x less waste) and lowering an 8 MiB GetWriteWatch gap bridge. DESIGN_LEAD.

## Method note
Your ladder's "a query is not an allocation", "guest footprint != host allocation", "tail words may be
padding" match our ABI refutations (descriptor width, output-pointer conventions, view-word tails).
The shared lesson: preserve identity and lifetime contracts; do not let APIs return success stand in
for GPU execution, or GPU execution for a visible frame.
