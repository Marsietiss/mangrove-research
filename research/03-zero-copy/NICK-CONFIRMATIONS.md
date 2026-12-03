# What we most need @procotos-art to confirm

Ranked by what blocks the one-home-per-physical-page design most. Each item: the exact question, why it blocks us (which open P0), and what we do with the answer. Sanitized, no internal paths.

## 1. The alias-invalidation contract (mapping epoch + view generation)  [THE core blocker]
Question: when a physical page is remapped or shown at a new address, how does native detect that an existing view/import is stale and invalidate it? What exactly bumps the mapping epoch and the resource/view generation, and what does a reader check before trusting a view of that backing?
Why it blocks us: this is our biggest open P0. One home per page only works if every alias is brought current from the owner and a stale alias can never be read. Our per-mapping private substrate falls back to views on any alias precisely because it has no epoch/generation invalidation. Without native's exact contract we cannot answer the alias P0 with a must-fail test.
With the answer: we key the holder by physical backing, attach epoch + generation, and write the invalidation test (a remap must invalidate the old view; a read through a stale view must fail).

## 2. The last-fence-per-backing authority contract  [the "semaphore" he hinted at]
Question: for a physical backing, when is the owner's card buffer authoritative versus title memory? How does a submission that reads through alias B wait for the fence of the submission that wrote through alias A? What fence value is tracked per backing, and where is it waited?
Why it blocks us: our landing-fence-ordering P0 and the write-after-read under relay (CP-A25). Without a per-backing last fence, a refresh through one alias can overwrite bytes another alias's shaders still read. This is the synchronization procotos-art meant by "some semaphore is not attached".
With the answer: we attach a last fence per holder, gate reads on it, and write the must-fail (a read before the writing fence must wait or fail).

## 3. The actual heap-opening route and backing class that worked  [why ours opens 0 heaps]
Question: which opening did native use on the host (the equivalent of OpenExistingHeapFromAddress1 on a committed part or section view, versus OpenExistingHeapFromFileMapping on a SEC_COMMIT section)? Was the backing anonymous private or shared-memfd? Was the section SEC_COMMIT or SEC_RESERVE? How is a contiguous run formed, and how are the physical-page owner and reservation kept separate from the user-visible range?
Why it blocks us: our L0 opens 0 heaps because the gate requires MEM_PRIVATE committed-whole and our page pool is SEC_RESERVE (which FromFileMapping refuses). We need the route and backing class that actually opened, so we target the right one instead of forcing MEM_PRIVATE on the wrong allocation class.
With the answer: we point the eligibility gate at the right backing class and pick the opening route that works on our driver (we probe it on the card).

## 4. A write to a page that is currently imported/held  [data loss]
Question: how does native handle a write to a physical page that is currently imported? Specifically (a) a DirectStorage write addressed by physical page number under a held page, (b) a CPU title write, and (c) a GPU DMA landing (which the kernel write-watch does not name). How do these coexist with the import without losing bytes or double-counting?
Why it blocks us: our P0-1 (a DirectStorage write under a held page triggers a landing that puts the card's bytes over the title's), and the declared-landing requirement (GPU DMA writes name 0 pages to the watch, so landings must be declared).
With the answer: we write a must-fail for each write class under a held page.

## 5. Measured placement and net gain  [does it actually win]
Question: what memory class actually got placed/imported in native's runs, how much, and the measured net frame gain? Did the write-watch asking cost ever eat the DMA gain, and how was that avoided?
Why it blocks us: our substrate alone was a judged loss (3.74 ms asking, 3428 MB walked per frame). We need to know the one-home model nets a win, and on which memory class, before building past the count stage.
With the answer: we set the count-run bars to the memory class that actually wins, so we do not hold memory that cannot pay for itself.

## 6. The "aligned outer span, exact inner resource" rule and the three-page boundary  [we already match part of this]
Question: confirm the imported/opened home expands to whole 64 KiB pages while the D3D resource preserves the exact byte range through bias/buffer_offset. And was the "three more pages" in the boundary fixture REQUIRED padding for the opening, or only a boundary test?
Why it matters: our place_part already does exactly this (align the start down to 64 KiB, round the end up to whole 64 KiB pages, open the heap on that aligned span, and keep the exact range via bias = start - aligned_start, added to the GPU virtual address). So the aligned-outer/exact-inner rule matches native. What we need confirmed is whether the opening requires extra padding pages beyond the aligned span (the "three more pages"), because our private_whole gate checks the VirtualQuery region covers the expanded range, and required padding would change what we must commit/hold.
With the answer: we know whether to pad the opened span (and hold the padding) or whether the aligned span alone suffices, and we encode the boundary fixture as a must-fail.

## The one-line ask
Confirm the physical-backing identity contract: how a stale alias is invalidated (epoch/generation), how the last fence per backing decides owner-vs-title authority, and which opening route + backing class actually imported contiguous runs. Those three answer our hardest P0s; the write-under-import and the measured net gain tell us it is safe and worth it; the aligned-span/three-page rule we mostly already match and just need the padding requirement confirmed.
