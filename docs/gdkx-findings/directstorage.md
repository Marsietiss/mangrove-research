# DirectStorage

Kit 10.0.26100.9661. Path key and status words: see [README.md](README.md). Our own wording throughout.


## DS-1. Factory and queue method slots
- Claim: on x64 the console factory places the plain queue-create at 0x18, statistics at 0x48, and the extended queue-create (with an options word) at 0x50. The extended queue description is 8 bytes longer than the base one, and bit 0 of its options disables auto-submit. On the queue, the set-event method sits at 0x60 and an extended query at 0x68; the query returns nothing (void) and fills a 0x28-byte record.
- Kit: `[kit-ref:106796dc]`; `[kit-ref:06542851]`; `[kit-ref:77d8d95e]`.
- Status: **Used** (dev.14, merged into dev.15). **Verified** in game logs: the title asks for the X1 queue with manual submission on every launch; it never called the set-event method in three logs; no full-queue rescue fired.

## DS-2. Completion is FIFO per queue
- Claim: a status entry, fence or event is set only when everything enqueued before it is done, even if the hardware reordered the reads. When it fires, every earlier request's data is in memory and usable at once; the GPU can wait on the fence directly. One late request holds back everything after it on that queue.
- Kit: `[kit-ref:ab0d5992]`; `[kit-ref:c3ca3a34]`; `[kit-ref:b64c0f08]`.
- Status: **Used**. Our workers keep this order. A worker writing into destination pages that Windows paged out holds back the whole queue, which fits the "see-through ground" symptom.

## DS-3. Real-time priority skips the pipeline
- Claim: low, normal and high queues share bandwidth by weight; real-time counts as high in that weighting but sends every pending request to the hardware at submit, with latency close to plain file reads, at a higher CPU cost. The normal pipeline can add several milliseconds per request.
- Kit: `[kit-ref:b64c0f08]` (priority, real-time queues); `[kit-ref:5a3510e6]`.
- Status: **Verified** on the title: all 17 of its queues are file-sourced, real-time, capacity 4,159, explicit submit. It asked for the lowest-latency class.
- Built: real-time lanes for our workers (stream fix), so real-time requests do not wait behind a worker that starts below normal.

## DS-4. Bandwidth, queue sizing and full queues
- Claim: raw read bandwidth is guaranteed at a fixed rate averaged over a short window (both a floor and a ceiling); decompression raises the delivered rate. To saturate it, keep a large amount in flight; holding requests back gains nothing; size queues at about twice the expected in-flight count. A full queue makes enqueue block or spin, which can cost milliseconds.
- Kit: `[kit-ref:b64c0f08]`; `[kit-ref:ab0d5992]`; `[kit-ref:2ad9a0a4]`.
- Status: **Used** (our enqueue on a full queue waits, as on the console, and counts it). The auto-submit threshold differs slightly between two kit pages (above half versus at half capacity): **Unverified**.

## DS-5. Cancellation completes as success
- Claim: cancelling by tag is best effort; a cancelled request still completes as success and its result must not be used.
- Kit: `[kit-ref:2e825bd4]`.
- Status: **Unverified** (not seen in our logs).

## DS-6. Storage work runs on the last two cores
- Claim: the runtime's own work runs on the last two cores with the OS, and the title can move it with the factory's CPU-affinity call. Most of the work runs on the calling title thread.
- Kit: `[kit-ref:b64c0f08]` (CPU affinity); `[kit-ref:fdb6fa2b]`.
- Status: **Used** as a known gap: our CPU-affinity handler logs the mask and does not apply it, and our worker pool runs at normal priority on every CPU. Moving it is planned behind its own A/B.

## DS-7. Decompression and shuffles
- Claim: decompression is dedicated hardware, applied in a fixed order (general-purpose first, then texture codec, then swizzle), writes in place into the title's destination, and caps one decompressed stream size. A "shuffle" mode rearranges block-compressed streams and leaves the title a compute pass to restore byte order.
- Kit: `[kit-ref:15fd6574]`; `[kit-ref:ab0d5992]`; `[kit-ref:e7477d0a]`.
- Status: **Verified** that the title does not use shuffle modes (we refuse them with a warning; zero request failures in our logs).

## DS-8. Closing a file waits for its I/O
- Claim: closing a storage file, explicitly or by the last release, blocks until all its outstanding I/O is done.
- Kit: `[kit-ref:02338412]`.
- Status: **Used** (the file hold in our streaming port).

## DS-9. What the title does with late data is its own business
- Claim: the kit gives no rule for a title's lookahead or for late requests. Its only engine example (sampler feedback streaming) draws coarser mips until a load, decode and map are all done, and then shows full detail the next frame.
- Kit: `[kit-ref:82f0cb77]`.
- Status: **Used**. A texture whose bytes just landed should go first, not wait in a backlog, and showing an existing host copy matches the console better than a neutral flash. Whether GPU caches need a flush after a storage write: **Kit silent**.
