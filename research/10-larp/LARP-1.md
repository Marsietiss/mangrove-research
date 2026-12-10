# LARP-1: the 'larp' VIctory fork (src.zip from the user, 12-05 20:5x)

Source: user attachment src.zip (sha256 prefix d15e4c0b2af4912a), unpacked read-only to `W\ref\larp-20261205\src`
(untrusted: never built or run here). GPL-3.0-or-later, a modified VIctory (README credits VIctory; XCL as reference only).
Crates renamed `larp-*`; larp-gpu ~93k lines; files dated 12-05 05:35-06:59. `larp_game::KNOWN_BUILDS` is EMPTY in this copy
(the per-build offsets / signatures of the title are not included): mechanisms are readable, not runnable as shipped.
Labels: CODE = read in their tree; OURS = read in exp/codex-full-arch b4ea9748c; GUESS.
Sources: code read by hand (their tree is in no graph); our side checked with grep in the worktree. Kit and Exa not needed
for this read (no console rule is interpreted here beyond the README sec 5 rows named).

## The architecture in one line
Where we watch memory (write watch, guards, snapshots, compares, copy-back of everything declared written), larp **hooks the
title's own buffer calls** (create, lock / unlock, release, ring making, pager place / free, Map for read) and decides per
buffer, from the title's own statements, who owns which bytes. Watching is left only for what no statement covers. (CODE)

## Mechanisms, by memory class (CODE)
| class | larp module | what it does | what it removes |
|---|---|---|---|
| CPU writes, GPU reads, final between title events | `finals.rs` + `wcheap.rs` (WC heap) + `streamed.rs` (pager chunks) | a range is FINAL from a write lock's unlock (or creation with data, or pager place) to the next lock / release; host copies take it once per generation and never ask the write watch or guards again | write-watch askings, guard faults, re-copies for those ranges |
| GPU writes, CPU never reads | `wcheap.rs` 'taken' buffers (UAV or copy-dest bind in the WC heap, not readback, not a ring member; plus three named ring families) | the buffer is the GPU's from creation to release: one card buffer, never refreshed, snapshotted, compared or written back; CPU initial data and each write lock go UP only | copy-back, fetch, compare for every such buffer (the census's 'declared writable, never changing' mass) |
| GPU writes, CPU reads (buffers) | `copyback/readbacks.rs` (readback rings, `gbuf_readback_*`) | only the ranges the lists DECLARE written are copied behind the submission and land at the title address; the title's read lock (2-3 frames later, no fence) finds the newest landed copy; at lock close a CPU-written member goes up whole | copy-back of everything else |
| GPU writes, CPU reads (textures) | `copyback/buffers.rs` | per texture a readback buffer; the title's read Map and its by-address readers (water, exposure, trail map) are redirected to that buffer; NOTHING is landed into title memory | landing, tiling and title-memory writes for those textures |
| graphics heap | `heapfeed.rs` | one card buffer fed from title memory at the moments the title announces a range written; nothing comes back, nothing compared; card-only ranges (frame heaps 4, 5) never a copy destination | refresh / compare of the heap |
| streamed buffers | `pieces.rs` | buffers in the streaming arena get a 'piece' of a card buffer; the title's GPU address (+0x38) is rewritten to the piece | copies of streamed geometry |
| alias pool | `poolheap.rs` | resources placed in one heap overlapping only where the title shares physical pages (1,072 -> 387 MiB measured by them) | host memory |
| remaining generic copy-back | `shadow.rs` `merge_piece` / `store_runs` | compare the card's memory now with what it held when last looked at (sends to the card numbered, `card_dirty`); store into title memory ONLY runs the card changed that title memory does not already hold; never the bytes between runs | the put-back of unchanged bytes |
| card time | `cardzones.rs` (`LARP_CARD_TIMES`) | timestamps at every change of work kind (targets, program, layer work, title render phase); sums by what ran in the frame line | the 'where do 22 ms of card time go' question |

## What it says about our open problems
1. **Face stretch / copy-back put-back.** CORRECTED 21:0x (user): their design MAY leave the stretch class less room (GPU-owned
   buffers never landed, readback objects land only declared ranges the title reads late, the generic merge stores changed runs
   only). That is a plausible architectural advantage, NOT a demonstrated result: the supplied tree has not been run (by us or,
   as far as we know, at all in this form), its ownership assumptions are unverified title analysis, and no stretch result exists.
   OURS has the same `merge_piece` / `put_changed` / `card_dirty` lineage (shared upstream base), so the difference that matters
   is WHAT is fetched and merged at all (theirs: almost nothing; ours: 10-24 MB a frame with UNIFIED_BACK=0) and the
   reference `held` against which 'the card changed' is judged. GUESS until LAND-CHANGED-1 shows which of our sites stores a
   byte the card did not change.
2. **Copy-back cost (11 ms) in the correctness arms.** Their main lever is not a cheaper detector but ownership: most declared
   GPU-writable bytes belong to buffers the CPU never reads, so they never travel. This matches the contributor's census
   (5.6% of the pool ever changes; the 27 MB ring never). The contract position (MEM-A26): a byte no CPU code ever reads can
   stay on the card without a title-visible difference; the evidence is title analysis plus their diagnostics checks
   (`LARP_WCHEAP_FINAL_CHECK`, `LARP_HEAP_CHECK`, hashes at each lock close), not the console contract. That is a TITLE rule,
   stricter evidence needed than a contract rule; say so wherever it is used.
3. **Card at ~75% busy.** `cardzones` is the instrument we lack: per-kind card time per frame. Small, self-contained, a
   direct answer to the user's 'shaders reading memory not on the card' lead (pair with `hostmem.rs`, which classifies every
   pool by where it lies: card vs PC memory).
4. **Prep (write watch / guards).** `finals` removes askings for ranges the title declares final. Our ARCH-2 / guard-hot work
   attacked the same cost by compare; this is the writer-aware route (b) of CONDUCTOR's 'redundancy is not a ceiling'.

## Cost of taking it
- Title hooks by per-build offsets / signatures (`larp_game::hooks`, 1,849 lines of descriptors; detours in `apps/larp`).
  Our tree has no title-function hook layer of this kind (we have mod addresses for the menu). Building one = a new layer,
  per title build. KNOWN_BUILDS is empty here, so the offsets for our exe would have to be found again (GUESS: signatures
  for some exist in the descriptors).
- `cardzones` and the `merge_piece`/`store_runs` reference handling need no title hooks.
- License: GPL-3.0-or-later fork of VIctory, compatible with ours. Credit 'larp' in any port; private until the user clears it.

## Proposed next steps (for the user's word)
1. Port `cardzones` (no hooks, ~1k lines) behind a switch: per-kind card time per frame -> find what the ~22 ms card time is.
2. Hand `shadow.rs` merge / `card_dirty` / `store_runs` and the 'GPU-owned at creation' classes to LAND-CHANGED-1 as the
   reference design (done 20:5x).
3. Ownership classes via title hooks: design note first (which hooks our exe needs, how many offsets), since it is a new layer.

## Direction agreed with the user (21:0x)
Do not replace the generic architecture; layer semantic ownership on it where it can be established, generic path as fallback.
Combined model to test: physical backing decides where bytes live; semantic ownership decides who may modify them;
generations decide what needs synchronising; fences decide when. Order: (1) port cardzones now, (2) semantic-ownership
experiment (explicit ownership where provable, fallback otherwise), (3) LAND-CHANGED continues (selective merge is useful
without hooks).
