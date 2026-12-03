# Native low-level architecture: evidence-led progress brief

Date of evidence review: 2026-12-02  
Primary work window: 2026-11-28 through 2026-11-29

## Scope and confidence language

This is a technical account of a native Linux graphics/runtime experiment for a shipping title. It intentionally omits binaries, assets, private machine paths, proprietary SDK text, and secrets. Source references use the sanitized evidence IDs in **Evidence index**; the internal provenance companion maps those IDs to exact local files, lines, patches, commits, and remote receipts.

The labels are intentionally strict:

- **VERIFIED_IMPLEMENTED** — the production native path contained the mechanism and a live title run or bounded production-path receipt exercised it.
- **VERIFIED_OBSERVED** — a live title run or isolated GPU receipt directly observed the fact, but this does not establish a complete production implementation.
- **CPU_FIXTURE_ONLY** — implemented or inferred in a CPU/offline fixture, without a qualifying live-title GPU receipt.
- **DESIGN_LEAD** — a supported next design or experiment, not completed functionality.
- **REFUTED/OBSOLETE** — a once-plausible interpretation that later evidence disproved or superseded.

An isolated Vulkan/GPU fixture is labeled **VERIFIED_OBSERVED** and explicitly called out as isolated; it is never promoted to title-path implementation. The overall result was **not a qualified gameplay or Story frame**: draws and presentation advanced, but the visible result remained dark. [S1:11-15, S2:13-20]

## Executive result

The experiment progressed from “the title reserves enormous address ranges and dies before a usable GPU resource exists” to a native direct-Vulkan path that could:

- retain sparse 64 KiB physical-page identity behind huge virtual reservations;
- import a large title-owned buffer without copying it into a shadow allocation;
- construct heaps, images, views, descriptor heaps, root state, compute and graphics pipelines;
- record barriers, timestamps, markers, clears, draws, and ordered copies;
- split command work around a guest-memory wait instead of pretending a CPU wait was a GPU primitive;
- complete a live title draw on the GPU; and
- map title page-pool pages into GPU-visible sparse aliases while preserving ownership and pin lifetimes.

That is meaningful runtime progress, but not a finished renderer. Texture population, several tiled/packed layouts, late descriptor-table state, and final presentation correctness remained active blockers. [S1:79-93, S3:251-331]

## How execution was advanced

The useful method was not broad emulation. Each run was stopped at the first unimplemented or contradictory operation. The stop receipt preserved exact operands and ownership. A tiny fixture then tested only the disputed invariant. The smallest patch that made the invariant explicit was applied, and the next run had to pass the old stop and reach a new one. “The stop disappeared” counted only when the log also showed the next operation; recording a command did not count as GPU execution, and GPU execution did not count as a visible frame.

In practice the loop was:

1. **Name the first stop precisely.** Capture method slot, descriptor words, virtual range, page ownership, command-list state, and queue serial.
2. **Separate ABI from GPU behavior.** Fix wrong vtable indices, structure sizes, output-pointer conventions, and view-word interpretations before theorizing about rendering.
3. **Prove one invariant in isolation.** Examples include a 64 KiB external-host import, a sparse page alias after pool unregister, a marker at `wait_address + 8`, and a packed-mip layout query.
4. **Patch narrowly.** Keep guest identity, page pins, list lifetime, and resource ownership explicit; reject ambiguous overlaps rather than silently copying.
5. **Demand monotonic advancement.** The previous failure signature must vanish and the title must reach a later, independently identifiable operation.
6. **Keep the evidence ceiling.** A CPU layout fixture, an isolated RTX shader, a recorded command, a completed queue submission, and a visible frame are five different claims.

This is the core lesson: low-level progress came from preserving identity and lifetime contracts, not from making APIs return success. [S3:331,425-455; S4:7-31]

## Native critical-path blocker ladder

The ordering below reconstructs the causal progression rather than the reverse-chronological order of the raw handoff log.

| Stage | Stop or failure signature | Diagnostic evidence | Narrow correction / fixture | What advanced | Next blocker and invariant learned | Status |
|---|---|---|---|---|---|---|
| 1. Host runtime and address space | Early startup reserved huge ranges and appeared to consume impossible memory. | Two 16 GiB virtual reservations coexisted with about 1.1 GiB of CPU mappings. The reservations were address-space bookkeeping, not committed VRAM. [S1:19-23] | Implemented reserve/replace/release semantics and reported reservation separately from residency. | Startup reached archive reads and physical-page work. | Virtual size, physical backing, host mapping, and GPU residency are different quantities. | **VERIFIED_IMPLEMENTED** |
| 2. Streaming and physical pages | Package I/O existed, but its output was not yet usable as title GPU memory. | All twelve package containers opened and synchronous positioned reads ran; 3,520 of 4,752 64 KiB pages were backed by sparse file mappings. [S1:27] | Added bounded archive/provider handling and page-pool fixtures. | The title progressed into large placeholder replacement and resource creation. | File-section capacity is not residency; archive success is not GPU upload. | **VERIFIED_IMPLEMENTED** for reads; **CPU_FIXTURE_ONLY** for decompression/page-write fixtures |
| 3. Large placeholder replacement | A roughly 185 MiB placeholder split correctly, then a roughly 174 MiB resource failed at a host interface slot. | The log preserved the 2,960-page replacement and exact owner interval. [S1:39-45] | Added full-interval pins, remap exclusion, overlapping-pin accounting, and CPU alias snapshots; an isolated 64 KiB host-import fixture proved GPU read/write. | The old placeholder failure became a deterministic method-slot failure. | A valid backing store is necessary but does not repair an ABI call. | **VERIFIED_IMPLEMENTED** for interval ownership; isolated import **VERIFIED_OBSERVED** |
| 4. Host ABI/vtable mismatch | The large resource still failed although its backing was GPU-importable. | The hard-coded host vtable index was one slot too high. [S1:49] | Corrected the slot and retained the real title allocation. | The live roughly 174 MiB resource was created; execution moved to descriptor output handling. | Interface slot numbers are executable ABI, not documentation trivia. | **VERIFIED_IMPLEMENTED** |
| 5. Descriptor and structure ABI | Descriptor-heap creation and allocation queries returned nonsensical or empty results. | A 1,245,184-entry heap was requested; the output-pointer convention was wrong. A resource descriptor was 64 bytes, not the obsolete 72-byte interpretation; feedback lived at byte 52. [S1:53-55] | Fixed pointer/result plumbing, descriptor width, flags, and null/raw view forms. | The title reached allocator use, display resources, root signatures, and PSOs. | Padding and output conventions can look like GPU allocation failures. | **VERIFIED_IMPLEMENTED**; old 72-byte layout **REFUTED/OBSOLETE** |
| 6. Allocation info versus creation | A size/alignment query was treated as if it created or backed an image. | Slot 25 returned allocation data; slot 108 repeated the descriptor and deliberately stopped; slot 133 was the distinct creation path. [S5:7-19] | Split query, placed-resource attachment, and actual creation into separate operations. | Two live one-dimensional placements attached with a 16 KiB guest footprint over a 128 KiB host image requirement, then reached the next mip query. | “How many guest bytes?” and “can the host create/bind this image?” are independent questions. | **VERIFIED_OBSERVED** query/creation split; attachment **VERIFIED_IMPLEMENTED** |
| 7. Title allocator and display ownership | A bridge-side counter suggested allocation progress, but the title allocator had never been called. | About 82 MiB remained unused until four display images were allocated through the title allocator. [S1:57-59] | Removed the fake accounting shortcut; routed two 4K and two 1080p images through the allocator with 64 KiB alignment. | Live display image creation and exact view authoring advanced. | Resource ownership is established by the title allocator, not by a bridge counter. Guest tiled transfer was still unproved. | **VERIFIED_IMPLEMENTED**; counter shortcut **REFUTED/OBSOLETE** |
| 8. Direct-Vulkan bootstrap | The earlier native path still depended on an in-process VKD3D backend, and a clear alone did not establish the desired direct path. | A standalone Vulkan import fixture and later direct queue/device receipts established the pivot. [S3:401-425; S4:7-25] | Added direct device/queue bootstrap and external-host memory import with explicit queue ownership. | Direct heaps, images, descriptor views, root state, PSOs, lists, and queues became reachable without Wine or a Proton process. | “Native executable” and “direct Vulkan backend” are distinct claims. | **VERIFIED_IMPLEMENTED** |
| 9. Placed resources and overlap ownership | Large imported memory was usable, but partial-overlap heaps and second writers could corrupt ownership. | The large buffer supported storage, indirect, and transfer uses; all five exact heaps were created. Partial-overlap heap, second-writer alias, and premature remap were rejected. [S3:353-359] | Bound exact owner intervals; allowed safe non-exclusive frame aliases while retaining rejection for exclusive imports/destination replacement. [S1:87] | Descriptor and draw paths could reuse stable backing without ambiguous ownership. | Same address is not the same owner; alias permission is directional and lifetime-scoped. | **VERIFIED_IMPLEMENTED** |
| 10. Resource footprints and metadata | Guest layout sizes did not match host optimal-image allocation sizes. | A 4K guest layout was 33,587,200 bytes while the host image requirement was 33,423,360; metadata was accounted per large tile. [S3:353-355] A later small 1D example used 16 KiB guest versus 128 KiB host. [S5:18-25] | Kept guest footprint/layout metadata separate from host `VkImage` allocation and bound placement. | Image creation and view authoring advanced without forcing false byte identity. | Allocation-info output must not be used as the host image object or assumed byte-identical to it. | **VERIFIED_OBSERVED**, with separation **VERIFIED_IMPLEMENTED** |
| 11. Root state, pipelines, allocators, lists | GPU work could not be recorded coherently without title root flags, serialization, allocator reset, and list lifetime. | Native and PC root serialization were distinct; a first live root signature, dozens of compute PSOs, a graphics pipeline, allocators, lists, and reset/close receipts followed. [S1:61-65,91-93; S3:337-367] | Implemented backend-specific root serialization, retained heap/root state, and explicit allocator/list leases. | The first live graphics pipeline and later draw-bearing command lists were recorded. | A closed list can still retain pins; reset/close/retirement are separate lifecycle edges. | **VERIFIED_IMPLEMENTED** |
| 12. Marker, timestamp, barrier, and wait semantics | Work recorded, but a guest-memory wait could not be represented as an ordinary Vulkan command. | Wait was an unsigned `>= 1` test on an 8-byte guest word. The marker was a distinct 4-byte write at `address + 8`; both shared backing. Timeline semaphores could only order submission boundaries. [S3:427-455] | Recorded timestamp/barrier/clear/marker normally, cut the list at the wait, retained backing, and resumed with a chained submission only after the condition. | A sync-only prefix retired, the clear-bearing suffix ran, and a live 4K clear completed. [S3:321-331] | Recording is not execution; a marker is not a wait signal; a CPU timeout must not be reported as success. | **VERIFIED_IMPLEMENTED** |
| 13. First GPU-completed title draw | A guest draw call existed but did not yet prove host command emission or completion. | The same live command buffer/fence linked guest `DrawInstanced` operands to `vkCmdDraw` and GPU completion. [S3:263-275] | Completed root/descriptor/draw-state binding and preserved list/queue serial provenance through submission. | First GPU-completed direct-Vulkan title draw. | A completed draw can still sample uninitialized or wrongly laid-out content and produce a dark frame. | **VERIFIED_IMPLEMENTED** |
| 14. Page-pool GPU aliasing | Page mappings worked on CPU, but the GPU sparse buffer initially used incompatible memory types; adjacent intervals also collided at host-page granularity. | Receipts captured a first GPU page, three destination mappings, 1,063 mapped pages across 17 extents, retained PFN canaries, and the memory-type mismatch. [S3:183-195,251-257] | Added batched mapping, touching-interval handling, pin extents, and an isolated queue-copy fixture that kept the selected physical page alive after pool unregister. | Live queues mapped additional GPU pages and direct copies reached the selected physical page without modifying the released CPU destination mapping. | Page-pool registration, GPU binding, CPU mapping, and pool unregister have independent lifetimes. | Live mapping **VERIFIED_IMPLEMENTED**; post-unregister isolated copy **VERIFIED_OBSERVED** |
| 15. Tiled uploads, mip chains, and cube arrays | Images existed, but the title’s tiled texture bytes and view shapes did not match simple linear assumptions. | Exact R8 layouts, a zero-result isolated-GPU detile readback, scattered alias mappings, and later 12-layer cube-array view words were recorded. The cube-array view used dimension 10, first face 0, and two cubes. [S1:79-87; S3:539-575] | Added exact XG layout/copy paths, array upload controls, cube-array word decoding, and safe frame-alias rules. | The old cube-array rejection disappeared and execution reached the next one-dimensional allocation query. | View-word tails can be padding; layer count is not cube count; passing layout math does not prove title texture contents. | Array/cube request **VERIFIED_OBSERVED**; patch advancement **VERIFIED_IMPLEMENTED**; detile result **VERIFIED_OBSERVED** in an isolated GPU fixture only |
| 16. Packed mip tail and late compute state | After the 1D placements, the next stop was a packed mip-chain allocation query; later work reached an actual compute descriptor-table setter. | Fixture layout: 1,179,648 bytes at 64 KiB alignment, three standalone mips and five tail mips, with mip 0 beginning at 393,216. [S5:23-29] Later logs reached the descriptor setter but did not complete the live race. [S3:5-15] | Added explicit packed-tail sizing/linkage and a same-layout UAV-to-UAV barrier patch in fixtures. | The query became characterized; the native path advanced further into compute binding. | Packed tails, metadata planes, and same-layout UAV ordering are resource semantics, not generic “image size” math. | **CPU_FIXTURE_ONLY** for packed-tail/barrier patch; descriptor-table reach **VERIFIED_OBSERVED** |

## Architecture findings by subsystem

### Memory, buffers, heaps, and allocators

| Finding | Status | Evidence-bound conclusion |
|---|---|---|
| Huge virtual reservations / placeholders | **VERIFIED_IMPLEMENTED** | Two huge reservations, later split/replaced, were address-space objects rather than committed memory. [S1:19-23,39-45] |
| 64 KiB XMem physical pages | **VERIFIED_IMPLEMENTED** | Sparse file-backed pages, pin extents, replacement exclusion, batched GPU mappings, and PFN identity were exercised. [S1:27,43-45; S3:183-195] |
| Section/view lifecycle | **VERIFIED_IMPLEMENTED** | Section capacity, mapped views, GPU pins, and unregister/unmap were tracked separately; bulk scatter unmap was rejected while live pins existed. [S1:27,43-45; S3:183-195] |
| Large externally imported buffer | **VERIFIED_IMPLEMENTED** | The title-owned large buffer was imported for storage/indirect/transfer use and survived into draw/copy work. [S3:353-359] |
| Placed heap/resource ownership | **VERIFIED_IMPLEMENTED** | Exact heaps were accepted; partial overlaps, second writers, and premature replacement were rejected. [S3:359] |
| Frame aliases | **VERIFIED_IMPLEMENTED** | Non-exclusive frame aliases were allowed after the aliasing-pin correction; exclusive imports and destination replacement remained guarded. [S1:87] |
| Uniform/cache-mode/BAR1 optimization | **DESIGN_LEAD** | The current README places BAR1 pressure relief and long-lived allocation policy in a later phase; the target GPU exposes a small BAR rather than full-VRAM CPU visibility. [S2:18-20; S6:7-16] |
| CPU cache-mode selection | **DESIGN_LEAD** | The receipts prove compatible coherent host import, not a production policy for cached, write-combined, or uncached mappings. No cache-mode performance claim is supported. [S3:315-317; S4:37] |
| “All upload memory is BAR1” | **REFUTED/OBSOLETE** | Host external-memory import and split heap behavior invalidate that simplifying assumption. [S6:7-16] |

### Images, footprints, metadata, mip tails, and views

| Finding | Status | Evidence-bound conclusion |
|---|---|---|
| Allocation-info query equals resource creation | **REFUTED/OBSOLETE** | Query, placed attachment, and creation were separate slots and separate failure points. [S5:7-19] |
| Guest footprint equals host image allocation | **REFUTED/OBSOLETE** | Both 4K and small 1D receipts showed materially different guest and host sizes. [S3:353-355; S5:18-25] |
| Packed mip tail layout | **CPU_FIXTURE_ONLY** | Exact offsets/sizes were reproduced, but the live title stopped at the query before a complete content/result receipt. [S5:23-29] |
| Metadata-plane accounting | **VERIFIED_OBSERVED** | Display layout receipts included per-large-tile metadata and a guest/host size delta. [S3:353-355] |
| Cube-array view words | **VERIFIED_IMPLEMENTED** | Correcting 12 layers into two cubes removed the prior rejection and exposed the next stop; no claim is made that final sampling was visually correct. [S3:539-575] |
| Buffer-view word 9 as flags | **REFUTED/OBSOLETE** | Word 8 carried the meaningful flags; word 9 was tail padding in the observed ABI. [S3:497-501] |
| Resource-local image-view cache | **VERIFIED_IMPLEMENTED** | New CPU descriptor handles could reuse an existing compatible image view; a new handle did not imply a new `VkImageView`. [S3:441-445] |

### Residency, tile pools, copies, upload, and readback

| Finding | Status | Evidence-bound conclusion |
|---|---|---|
| Sparse page-pool GPU mappings | **VERIFIED_IMPLEMENTED** | Live page mappings and batched extents were exercised, with retained ownership canaries. [S3:183-195,251-257] |
| Eviction / budgeted residency manager | **DESIGN_LEAD** | No receipt establishes production eviction, migration, or a full residency policy. It remains later-phase work. [S2:18-20] |
| Copy/upload path | **VERIFIED_IMPLEMENTED** | Ordered buffer/image copies and upload resources advanced live execution, but not every tiled format was content-qualified. [S1:79-87; S3:275-305,539-575] |
| Detile shader output | **VERIFIED_OBSERVED** | An isolated GPU compute path read back zero for the tested texture; it characterized a failed content result and did not prove title image population. [S1:79-87] |
| Readback in the normal frame path | **REFUTED/OBSOLETE** | The intended direct path explicitly avoided per-submit CPU waits and routine GPU readback; diagnostic readback was opt-in only. [S2:13; S7:7-27] |

### Queues, synchronization, markers, and waits

| Finding | Status | Evidence-bound conclusion |
|---|---|---|
| Queue/list/allocator lifecycle | **VERIFIED_IMPLEMENTED** | Allocator reset, close, retained heaps, delayed submit, and serial retirement were individually represented. [S3:321-367] |
| Timestamp and marker recording | **VERIFIED_IMPLEMENTED** | Timestamp and immediate marker writes targeted separate retained pages/offsets. [S3:449-455] |
| Marker recorded means marker executed | **REFUTED/OBSOLETE** | A receipt explicitly showed a recorded marker that had not executed. [S3:455] |
| Guest-memory wait as a Vulkan in-buffer primitive | **REFUTED/OBSOLETE** | The wait had to become a submission cut and CPU-observed scheduling boundary. [S3:427-439] |
| Wait-list cutting and chained submit | **VERIFIED_IMPLEMENTED** | Sync-only prefix and clear-bearing suffix completed in order around the progress word. [S3:321-331] |
| Per-submit CPU wait as normal synchronization | **REFUTED/OBSOLETE** | The architecture used asynchronous fence retirement; CPU waiting was diagnostic/scheduling control, not the frame model. [S2:13] |

### Descriptors, root state, pipelines, and runtime machinery

| Finding | Status | Evidence-bound conclusion |
|---|---|---|
| Large descriptor heap and range copy | **VERIFIED_IMPLEMENTED** | The live heap and null/raw/typed view paths were exercised; descriptor copy was range-scoped rather than duplicating the whole heap. [S1:53,65,71] |
| Backend-specific root serialization | **VERIFIED_IMPLEMENTED** | Native and PC root forms were deliberately separate; a live root and later graphics work followed. [S1:61] |
| Compute/graphics PSOs | **VERIFIED_IMPLEMENTED** | Dozens of compute PSOs and a live graphics pipeline were created; PSO creation alone is not dispatch/draw proof. [S1:63,91-93; S3:337-343] |
| Indirect signatures and query resources | **VERIFIED_IMPLEMENTED** | Command signatures, query buffers/pools, and a readback resource were created in the direct path. [S1:69; S3:343-349] |
| Slot/vtable and struct layouts | **VERIFIED_IMPLEMENTED** | Correcting slot index, descriptor width, feedback offset, and output semantics directly unlocked later execution. [S1:49-55] |
| Cache contains complete title shaders/pipelines | **REFUTED/OBSOLETE** | Evidence only supports partial reuse. Cache presence was not treated as pipeline completeness. [S8:7-13] |
| Win64-ABI host runtime bridge | **VERIFIED_IMPLEMENTED** | TLS callbacks, provider initialization, package/file services, window/input setup, and the graphics-device bridge advanced live native execution. The service surface was still incomplete and was implemented incrementally at each first stop. [S1:19-35] |
| X Present completion as a pixel witness | **REFUTED/OBSOLETE** | Event/token completion established window-system progress, not the contents of the selected source planes or visible pixels. [S7:7-23] |

### DirectStorage and streaming

| Finding | Status | Evidence-bound conclusion |
|---|---|---|
| Native package open and positioned reads | **VERIFIED_IMPLEMENTED** | All package containers opened and synchronous positioned reads ran through the native provider. [S1:27] |
| BCPack decode and physical-page writes | **CPU_FIXTURE_ONLY** | Decoder/page-write fixtures existed, but no receipt proves the title initiated that route in the direct renderer. [S1:33; S9:7-12] |
| DirectStorage-to-GPU sparse upload pipeline | **DESIGN_LEAD** | Archive reads, decompression, physical-page backing, GPU mapping, and image population were not yet one qualified end-to-end title path. [S1:27,33; S9:7-12] |

## “Dark magic” that turned out to be ordinary contracts

- **A query is not an allocation.** Allocation-info returned guest placement requirements; actual host creation came later and could demand eight times the bytes in the small 1D case. **VERIFIED_OBSERVED**. [S5:7-25]
- **Packed mips are not a smaller loop.** Three standalone mips and five tail mips occupied non-obvious offsets, with metadata/layout mode participating in the answer. **CPU_FIXTURE_ONLY**. [S5:23-29]
- **Cube-array dimensions are encoded semantics.** Twelve faces meant two cubes, not twelve cubes; the wrong view-word interpretation failed at the host boundary. **VERIFIED_IMPLEMENTED**. [S3:539-575]
- **Tail words may be padding.** Treating buffer-view word 9 as flags rejected valid input; word 8 was the meaningful field. **REFUTED/OBSOLETE** interpretation. [S3:497-501]
- **A wait and its marker can share a page without sharing a value.** The 8-byte wait word and the 4-byte marker at `+8` required independent semantics and a shared pin lifetime. **VERIFIED_IMPLEMENTED**. [S3:433-455]
- **A Vulkan command buffer cannot pause on arbitrary guest memory.** The honest translation was to end a submission, retain state, observe the word, and continue in another submission. **VERIFIED_IMPLEMENTED**. [S3:427-439]
- **Placed-resource ownership is stricter than overlapping addresses.** Exact aliases could be legal while partial overlap, a second writer, or premature remap had to fail. **VERIFIED_IMPLEMENTED**. [S3:359]
- **The same bytes can have several lifetimes.** Section, CPU view, physical page, pin, sparse binding, heap, resource, and descriptor were separate leases. **VERIFIED_IMPLEMENTED**. [S1:43-45; S3:183-195]
- **Recording, submission, completion, and presentation are separate receipts.** This prevented a recorded marker, a completed clear, or a dark present from being mislabeled as a rendered frame. **VERIFIED_OBSERVED**. [S3:263-331,455]

## Direct native versus portable ideas

### Native direct-Vulkan findings

Everything in the blocker ladder from the direct bootstrap onward refers to the dedicated direct-Vulkan backend unless explicitly marked fixture-only. The strongest direct receipts are the large external-host import, exact heap ownership, live resource/view construction, wait-split submission, completed clear, first GPU-completed title draw, and sparse page mappings. **VERIFIED_IMPLEMENTED**. [S3:251-425]

### Native in-process VKD3D / portable backend

A separate native ELF path loaded an in-process VKD3D-derived backend without Wine or a Proton process. It created a live device earlier in the work and later recorded timestamp, barrier, and clear operations, but stopped at guest-memory wait handling and tiled XMem transfer. It is a useful portability/control path, not evidence that the direct backend was complete. **VERIFIED_IMPLEMENTED** for bootstrap/recording; later transfer path **VERIFIED_OBSERVED** as a blocker. [S1:31-33; S3:3]

A replay of 47 command lists / 2,357 commands reached the expected buffer and image endpoints through the native VKD3D library. It was still a replay, not live-title gameplay. **VERIFIED_OBSERVED**. [S1:11-15]

### Proton/VKD3D comparison ideas, not native claims

- Descriptor-heap retirement by fence and guest-heap copy semantics are useful upstream design references, not receipts for this direct backend. **DESIGN_LEAD**. [S10:23-33]
- A matched placement microbenchmark suggested copying could lose for one scan and win across two, but it was neither the title resource nor a frame-time result. **VERIFIED_OBSERVED** as a microbenchmark only. [S6:23-32]
- Mixing direct-Vulkan resource handles into an existing VKD3D queue was rejected as an architectural shortcut; resource, queue, and synchronization ownership must stay inside one backend. **REFUTED/OBSOLETE**. [S4:23-31]

## Remaining boundaries

The evidence does **not** establish a qualified visible gameplay frame, complete texture population, a full eviction/residency manager, BAR1-backed uniform strategy, title-initiated GPU decompression, or correctness for all packed/tiled formats. The nearest technically credible continuation was to finish the packed-mip/metadata path, validate the compute descriptor-table state, and then require a content-qualified draw/present receipt—not merely another API success.

## Evidence index

- **S1** — `reboot-20261128/RESUME.md`, especially lines 5, 11-93.
- **S2** — native repository `README.md`, especially lines 13-27.
- **S3** — `reboot-20261128/native-team.md`, especially lines 3-25, 179-203, 251-367, 401-575.
- **S4** — `prologue-profile/direct-vulkan-first-draw.md`, lines 3-37.
- **S5** — native repository `NATIVE-PROLOGUE-RESOURCE-QUIRKS.md`, lines 7-42, plus the packed-layout receipt named in the provenance appendix.
- **S6** — `prologue-profile/turing-memory-placement.md`, lines 7-32.
- **S7** — native repository `FIRST-PRESENT-OBSERVATION.md`, lines 7-27.
- **S8** — `prologue-profile/native-driver-config-audit.md`, lines 7-13.
- **S9** — `prologue-profile/NVIDIA-FRAME-STABILITY-MAP.md`, DirectStorage/page-write cautions.
- **S10** — `prologue-profile/archive-draw-binding.md`, lines 23-33.

Exact absolute locations, session-database receipt, commit/patch names, and remote artifact paths are intentionally confined to `NATIVE_LOW_LEVEL_PROVENANCE.md`.
