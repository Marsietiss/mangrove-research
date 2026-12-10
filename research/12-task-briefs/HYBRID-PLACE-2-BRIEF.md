# HYBRID-PLACE-2 (Opus): hybrid placement at the right granularity: an offset census, and whether ranges may legally be placed apart (MAX, 2026-12-06 20:05)

Task name: HYBRID-PLACE-2. One task, one hand-back, no background loops. nothing leaves this PC. You never launch the game.

Read first, in full: `W\notes\process\WHIPLASH-PORTS-BRIEF.md` (only the parts above the task sections: where, sources to use first, rules for the code, hand-back; they apply to you), `W\notes\current\HYBRID-PLACE-1.md`, `W\CONDUCTOR.md` sections "Hybrid placement per physical backing range", "Physical backing is the identity", "Cheapest valid route", "Admission breakdown". W = `W`. Integration at 729103f48. Your worktree: `git -C W\ext\VIctory worktree add W\build-hybrid-place2 -b max/hybrid-place2 integration`.

## The user's directive (2026-12-06 20:02, verbatim)
> The entire 174 MB group is simultaneously CPU-write-heavy and GPU-read-heavy. We're classifying at the wrong granularity. [...] 13 placements forming one connected group means resource-level placement cannot distinguish profitable populations.
> We need to establish:
> - Which offsets the GPU actually accesses frequently.
> - Which offsets the CPU writes frequently.
> - Where those populations overlap.
> - Whether individual ranges can legally have different backing placements without breaking aliasing and GPU address semantics.
> That last point matters. Knowing which pages belong in RAM and VRAM doesn't automatically mean D3D12 lets us independently place them.

## What is measured (run `W\rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-195215-mangrove-series-x-play\victory.log`, line `heap twin ranges per frame`; never read that folder's env.txt raw)
`VICTORY_TWIN_HOME=ranges`, Series X + host RT, shop pose: 13 placements = ONE group +0xb00000..+0xb900000, 174.0 MB, all routed to the VRAM twin; 13.3k GPU binds per frame (structured views made 10.6k, indirect args 2.3k, constant views made 238, unordered views made 107, vertex 11); CPU bytes the twin's sync copied 9.96 MB per frame, in 94% of frames; cut at 64 KiB only +0.2 MB would go in place. NOT OBSERVED by that counter: which table entries a draw reads (views are counted when made), reads by address (the ray tracing directory), copy commands. Earlier (run 20261206-163348): the whole heap in place (`TWIN_HOME=title`) cost 69-75 ms against ~30 ms.

## Part A (paper, FIRST, and the more important half): is per-range placement legal and expressible?
Answer with labels (KIT / CODE / EXA / MEASURED / GUESS; any "cannot" = H_Lim / I_Lim / U_Lim with its evidence, default I_Lim / U_Lim):
1. Console contract (contracts `W\docs\contracts\` MEM, GX, CP; the kit only where a guarantee is in question, own words): what may the title assume about one placed buffer's GPU address range and its CPU view: contiguity, aliasing between placements, address arithmetic across placements, a view spanning a range boundary?
2. Host side: which D3D12 mechanisms let ONE title-visible buffer range be backed by two host placements, and what each costs and forbids: (a) two host buffers and a split of every view / bind that crosses the boundary; (b) reserved (tiled) resources with per-tile heap mappings from a VRAM heap and from a heap over system memory (is mixing heap kinds under one reserved buffer allowed? custom heaps, `OpenExistingHeapFromAddress`, GPU_UPLOAD heaps); (c) one in-place heap for the CPU-written tiles and the twin for the rest with the views re-pointed per bind; (d) anything Whiplash-AMD / CNF do here (`W\ref\whiplash-v2.0-20261206\`, UNTRUSTED, read only). Use Exa for the D3D12 rules (search words only, never our names or numbers).
3. What breaks: views and binds that cross a boundary (count them in part B), GPU virtual addresses the title computes itself (indirect args, the ray tracing directory), copies between ranges, our own writers (copy-back landings, read-backs).
Verdict per mechanism: expressible / not, at what granularity (4 KiB, 64 KiB tile, resource), with the smallest experiment that would prove it on this card.

## Part B (code, count only): `VICTORY_TWIN_HOME=ranges` gains an offset census, switch value `ranges+offsets` (default off; nothing the title or the card can see changes)
Per 64 KiB block of the heap (and a 4 KiB variant only if it is cheap), per frame over the window:
- GPU reads: binds whose range covers the block, by kind, counted WHEN BOUND / DRAWN where a hook exists (not when the view is made); say plainly which kinds are still only counted at creation and add the table-entry-read observer if it is reachable (descriptor tables bound by a draw -> entries -> view range). Reads by address and copy commands: count if a hook exists, else NOT OBSERVED by name.
- CPU writes: bytes the sync copied from the block, frames in which it was written.
- Output: one line every ~5 s with totals and the admission identity (blocks = GPU-only + CPU-only + both + neither + unaccounted 0; a positive control that fires in the shipping build), the MB in each of the four populations, how many binds cross a block boundary between different populations, and the top ranges; plus, with `VICTORY_TWIN_OFFSETS_MAP=<file>`, the per-block table (offset, GPU binds per frame by kind, CPU KB per frame, share of frames written) written at the end of each window.
- Tests for the module only, through the lock, including one that MUST fail without the per-bind counting.

## The ONE run arm you hand back
Switches + log target + the lines that answer the user's first three questions at the shop pose, and what result would make part A's best mechanism worth a prototype (in ms per frame, against 9.96 MB per frame of sync and the 69-75 ms whole-heap result).

Hand-back as in the common brief: branch queued on the merge train (`--owner HYBRID-PLACE-2`), `W\notes\current\HYBRID-PLACE-2.md` (part A in full, part B's contract map), one WORKBOARD line (shell `>>` only), final message in plain words, target dir deleted.
