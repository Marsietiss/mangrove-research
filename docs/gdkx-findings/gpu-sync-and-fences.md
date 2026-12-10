# GPU synchronisation, fences, barriers and submission order

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout.

## SY-1. Only fences order engines; there is no flush at submit boundaries
- Claim: the console does no automatic CPU/GPU synchronisation on graphics memory. Ordering between engines and between submissions comes only from fences (an end-of-pipe or end-of-shader memory write plus a wait that polls memory), partial flushes and cache operations. Nothing is flushed at an `ExecuteCommandLists` boundary, unlike the PC rule.
- Kit: `[kit-ref:3f277511]`; `[kit-ref:9e5961b5]` (differences with the PC spec); `[kit-ref:798aa357]`.
- Status: **Used**. It is the argument that joining title submissions into fewer host submissions removes no ordering a correct title relies on. Tested once in game (fewer submissions, no frame-time gain in that run; not separated from another switch).
- Built: `VICTORY_MERGE_SUBMISSIONS` (ported, off by default), submission split with fence values still given in submission order.

## SY-2. A queue is FIFO; an open list holds back later work
- Claim: work on one queue runs in the order given. A list executed before it is closed holds back all later work on that queue until it closes. A signal goes behind the work before it on its queue.
- Kit: `[kit-ref:a0fa9fb2]`; `[kit-ref:2c64e5ef]`.
- Status: **Used** for the submission-split and table-skip switches (queue order equals fence-value order equals the title's submission order).

## SY-3. Bottom-of-pipe means done, not visible
- Claim: a bottom-of-pipe point only says the work finished. Its memory writes are visible only after an end-of-pipe release that writes back the caches and then writes the fence or label value. The top-of-pipe parameters of the console signal call are ignored by the platform; the bottom-of-pipe parameters pick which caches to flush (optionally a range).
- Kit: `[kit-ref:3f277511]`; `[kit-ref:01c00101]`; `[kit-ref:33332032]`.
- Status: **Used**. Our fences are set only after preparation, card completion and landing, which is a superset of any flush the title could ask for (conservative, safe). Landing in parallel keeps the order because "done" is published after a join of every landing job (test `the_title_is_told_only_after_every_piece_landed` on branch `exp/max-parback`, 20/20).
- Built: parallel copy-back (`parallel_copy_back`, on `exp/max-parback` and `exp/max-batch9d`), relay landing order (merges, then read-backs, then writes and signals).

## SY-4. A blocking fence wait promises only that fence
- Claim: a fence wait with a null event returns once that fence reaches its value; nothing about other queues or flights.
- Kit: `[kit-ref:c858d1b6]`.
- Status: **Used** (`VICTORY_FENCE_NARROW`: the wait no longer settles flights behind the signal; falls back to the old settle after 250 ms).

## SY-5. Fence write-back memory is GPU-uncached
- Claim: the memory class for fence values and bottom-of-pipe writes is uncached on the GPU side, so end-of-pipe writes are visible to the CPU at once; titles poll it.
- Kit: `[kit-ref:2ab7229e]` (type table and GPU no-cache note).
- Status: **Used** (bottom-of-pipe values must land promptly; they land with their flight).

## SY-6. Many barrier and sync flags are pure cache operations
- Claim: the console top/bottom-of-pipe sync calls carry flags that split into cache invalidate or write-back bits and completion bits (partial flushes, idle, command-processor DMA sync). Only completion bits order execution. The enhanced-barrier list separates buffer, texture and global groups; a buffer barrier covers the whole buffer.
- Kit: `[kit-ref:3bb613db]`; `[kit-ref:3f277511]`; `[kit-ref:9e5961b5]`.
- Status: **Refuted** as a speed lever. A census found almost every barrier group had something to wait for, and a test that dropped them changed nothing measurable and broke the picture. No barrier narrowing planned. Every logged sync named whole caches (no range), so there is no range data to use for copy-back either.

## SY-7. Title GPU waits on CPU-written values
- Claim: the list-side 32-bit wait compares against a 32-bit reference under a mask with flags; the 64-bit form has no mask. This is the only way for a CPU write made after submission to be consumed by that submission.
- Kit: `[kit-ref:bde48fb1]` (list method declarations); `[kit-ref:2e0f7eb3]`.
- Status: **Used** (dev.17: 32-bit reference and mask honoured; our waits are refresh points).

## SY-8. DMA engines are separate and ordered only by fences
- Claim: command-processor DMA can run a copy in sync or async with the engine that asked; separate DMA engines can copy any graphics memory and order themselves with their own memory waits. A DMA read beside later work reads whatever memory holds at that moment. Command queues are not thread-safe.
- Kit: `[kit-ref:3f277511]`; `[kit-ref:07f39388]`; `[kit-ref:b506c998]`; `[kit-ref:f1533fe9]`.
- Status: **Used**. Our copy-queue landing fetch reads beside later work, so it needs its own snapshot of the flight's end (flight capture), which keeps it inside the contract.

## SY-9. The title owns reuse; the console versions nothing
- Claim: before freeing or reusing memory the GPU may still touch, the title fences the end of that GPU work and waits. A map without sync check gives no protection; the synced kinds stall while the GPU uses the resource, so titles double-buffer often-updated data. A CPU write is seen by any work that runs later.
- Kit: `[kit-ref:f1533fe9]` (general differences); `[kit-ref:0238014e]` (map types).
- Status: **Used**. Inference, strong: the title's writes inside its frame window are within its contract, so stretched meshes at high list caps are our bug (host copies, late landing, in-place refreshes), not title reuse.

## SY-10. Descriptor records are memory read at execution
- Claim: shader-visible descriptor heaps are write-combined GPU memory the title writes with plain stores; the GPU reads a record when the draw executes. Copies from any heap are allowed. Nothing tells the runtime which slots changed.
- Kit: `[kit-ref:2ab7229e]` (descriptor heap memory changes); `[kit-ref:f1533fe9]` (descriptor heaps).
- Status: **Used** for the "same table" skip (skip re-mirroring only when record words, heap, handle, kind and list epoch are unchanged). A heap-ticket idea (records are the GPU's until a fence) ran only combined with another switch; **Unverified** alone.

## SY-11. Queue table slots and widths
- Claim: the newer console layout shifts list and queue slots by two (GPU and timing marker calls). The queue table reaches a live-debugging call and a queue wait beyond where our old table ended. The barrier call returns a 64-bit set. The allocator-upload call takes 32-bit size and alignment.
- Kit: `[kit-ref:bde48fb1]` (function table order).
- Status: **Used** (dev.15 and dev.17: queue table extended, 32-bit upload widths, 64-bit barrier return). Correctness fixes; no separate speed effect measured.

## SY-12. Suspend, resume and older signal slots
- Claim: in the older layout one queue slot is a signal with flush flags; in the newer layout the same offset is the suspend call. Logged calls there came from older/newer table confusion.
- Kit: `[kit-ref:bde48fb1]`.
- Status: **Used** on an experimental branch (suspend/resume answered, signal mapped to a plain signal); not on a release line.
