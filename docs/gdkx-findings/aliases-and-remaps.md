# Aliases, physical pages and remaps

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout.

## AL-1. One physical page, several addresses, one cache mode
- Claim: a physical page may be mapped at more than one title address, as long as every mapping uses the same cache attributes (no attribute means cached and coherent). The kit's own example fills one mapping and checks the other at once, with no fence or flush in between, so a write through one alias is a write at every alias. The map call takes no protection of its own; the reservation decides it.
- Kit: `[kit-ref:e9704767]` (remarks and example).
- Status: **Used**. This is the rule (G1 "no lost write", G2 "no window where one view is writable while another is noted clean", G3 "no protection change lands on remapped memory") that every unlocked guard-opening change is tested against.
- Built: level-3 opening outside the guards' lock for unaliased blocks (`map_decouple=3` default), the aliased-open design that changes only the notes of the other views; `VICTORY_OPEN_ONE_VIEW`.

## AL-2. Aliasing adds no GPU rule
- Claim: a CPU write through alias A and a GPU read through alias B follow the same rule as any CPU write: the title drains its side and then orders it by a submission or a GPU wait. The GPU reads physical bytes whatever address it uses.
- Kit: same page as AL-1; `[kit-ref:2ab7229e]`; `[kit-ref:0238014e]`.
- Status: **Used**. Our consequence: the other views of a written page only need their notes changed before the next refresh, not a protection change at fault time.

## AL-3. A map over mapped pages replaces them; no page list decommits
- Claim: mapping over pages that are already mapped is an implicit unmap; passing no page list decommits the range. The call is a synchronous page-table edit that waits on nobody. Freed physical pages go back to the memory manager with no state kept.
- Kit: `[kit-ref:e9704767]`; `[kit-ref:9ab2a59d]`.
- Status: **Used**. A page mapped again over itself holds exactly what it held, so leaving it alone gives the same result; this backs the streaming fix that skips no-op remaps.

## AL-4. Scatter mapping batches per 2 MiB window
- Claim: the scatter form takes parallel arrays (a null entry unmaps that address) and the OS defers its per-page work to the end of a group when addresses inside one 2 MiB window come in ascending order.
- Kit: `[kit-ref:c3d7fb71]`.
- Status: **Unverified** as a lever. We make one host view per page, with several host calls each; the console's batching is a hint that our per-page cost is the outlier.

## AL-5. Page-mapping copies change only GPU page tables, on the queue
- Claim: `CopyPageMappingsX` and its batch form copy 64 KiB GPU mappings from a pool into a destination range on the GPU timeline, on graphics and DMA queues. They drain the GPU before the change and flush GPU TLBs after (a flag can skip the drain). The CPU page tables are not touched, so the title has no CPU mapping at a destination address; it writes through the pool address. The pool must stay mapped while copies are in use. The calling thread only queues work.
- Kit: `[kit-ref:bce6fe3c]`; `[kit-ref:6bc794da]`; `[kit-ref:9caf5c44]`.
- Status: **Used** as a known gap. We apply these on the title's thread at once under our physical-page lock and map the destinations CPU-visible. That is a CPU stall the console cannot have, and it is wrong while lists are in flight. Fix direction: queue-ordered application; no CPU traps on destinations.

## AL-6. This title has no read-only alias reservations
- Claim: from the kit's same-attributes rule, cached CPU-only reservations may only alias pages with the same (cached) attributes, so they can alias the cached pool but not the write-combined pool.
- Kit: `[kit-ref:e9704767]`.
- Status: **Verified** by a census of the title's reservation calls in one run: no read-only reservation exists, so mapping read-only aliases read-only would remove nothing for this title. Which pools the CPU-only views actually alias: **Unverified**.

## AL-7. Picked-from-heap stores are ordinary GPU writes
- Claim: shaders that store through views picked from the descriptor heap by a computed index have no separate rule; they are GPU writes to unified memory.
- Kit: **Kit silent** (checked `[kit-ref:798aa357]` and the map page).
- Status: **Used**. Declaring found buffers with each submission moves our ordering toward the console (no refresh puts older title bytes over what the GPU wrote). Landing those bytes is a later stage.

## AL-8. Host-side state with no console counterpart
- Claim: the console keeps exactly one copy, so the kit says nothing about host shadow copies, two host copies of one title range, late landings by a CPU thread, in-place CPU refreshes of copies the card reads, or one host queue for all title queues.
- Kit: **Kit silent**; the one-copy rule is from `[kit-ref:2ab7229e]` and `[kit-ref:f1533fe9]`.
- Status: **Used** to classify our writes into those with and without a console counterpart. Widened refreshes, landing echoes, CPU-side execution of title GPU copies, and refreshes over undeclared GPU writes are the classes that can put bytes under a GPU reader where the console never would.
