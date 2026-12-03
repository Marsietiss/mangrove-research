# Zero-copy physical-backing contract (pure contract form)

Normative statements only. SHALL / MUST / MUST NOT. Each rule names the console
contract it keeps (kit GDKX 10.0.26100.9661, docs/contracts ids) and a test that
MUST FAIL if the rule is broken. No design prose. Labels: KIT = console guarantee,
MEASURED = our run/code, THEIRS = native prior (unverified here).

## A. Backing identity

PB-1. The backing identity SHALL be the tuple (section, section_generation,
64_KiB_page_offset). A guest virtual address SHALL NOT be the backing identity;
it is a view only.
Keeps: AL-1, AL-3 (one physical page shown at many addresses).
Must-fail: two guest VAs over one page resolve to two different homes -> fail.

PB-2. Every VA alias resolving to the same tuple SHALL name the same physical
page and the same canonical home.
Keeps: AL-1, AL-3, MEM-A16.
Must-fail: an alias resolves to a home whose bytes differ from the owner -> fail.

PB-3. One live physical page SHALL belong to at most one imported home. A request
contained in an existing home SHALL reuse that home. A request partially
overlapping an existing home SHALL fall back to the copy path.
Keeps: MEM-A14, MEM-A16 (one truth per page).
Must-fail: a partial overlap imports a second home over the same page -> fail.

PB-4. section_generation SHALL change on section destruction/recreation,
unmap/remap, and physical-page replacement. A changed generation SHALL invalidate
stale new lookups. Handle reuse SHALL NOT turn an old home into a new backing.
Keeps: AL-3, MEM-A14.
Must-fail: a freed section handle reused, old home resolves as the new backing -> fail.

## B. Outer span, inner resource

PB-5. The imported outer span SHALL expand to every containing 64 KiB page. The
exact resource SHALL preserve its original byte offset and length via bias
(inner bias = start - aligned_start). No padding beyond the containing-page
expansion SHALL be required.
Keeps: MEASURED (OpenExistingHeapFromAddress1 whole-page rule); THEIRS (boundary
fixture: start 128 B before a boundary, len 3*64KiB+256 -> five pages, bias
64KiB-128, no extra padding).
Must-fail: a boundary-straddling resource opens fewer than the containing pages,
or the inner bias is wrong -> fail.

## C. Lifetime and fence authority

PB-6. The canonical home SHALL stay alive until the last referencing resource,
command-list segment, and fence/landing operation retires. GPU fence completion
and CPU relay landing SHALL be separate lifecycle edges; neither alone SHALL
permit early home reuse.
Keeps: CP-A25, LD-A16, SY-3.
Must-fail: home reused after GPU fence done but before CPU landing retires (or
vice versa) -> fail.

PB-7. Fence authority SHALL be queue ordering plus ordered retirement: a new
alias extent is published only after the ordered mapping submission is constructed
on the same queue; existing borrowers retain their exact backing until the
mapping_done retirement callback. A borrower obtained before a remap SHALL remain
valid for its ordered work; a new lookup at the same VA SHALL resolve the newly
published backing. A stale object SHALL NOT be silently reinterpreted as the new
mapping.
Keeps: SY-1, SY-2, CP-A25; THEIRS (native object-lifetime contract, not a numeric
per-backing fence). A port MAY encode this as generations + per-backing fence
values; those are representations, not the contract.
Must-fail: a pre-remap borrower reads the new backing's bytes, or a new lookup
reads the retired backing -> fail.

PB-8. Mapping changes SHALL be serialized (schedule_lock). The alias extent
publication SHALL be under objects_lock after the ordered submission is built.
Lock order SHALL be acyclic against the existing GUARDS -> VIEWS(read) order;
the design MUST NOT introduce VIEWS -> GUARDS while GUARDS -> VIEWS exists.
Keeps: MEASURED (lock order, refute P0-1 ABBA).
Must-fail: a mapping change and an open take the locks in opposite orders -> fail
(deadlock control).

## D. Fail-closed

PB-9. Holes, scattered or multi-section runs, ambiguous aliases, and unresolved
late writable flights SHALL fail closed to the established copy path.
Keeps: MEM-A14, CP-A25.
Must-fail: any of those cases imports a home instead of copying -> fail.

PB-10. A write to a currently-imported page (DirectStorage by physical page
number, CPU title write, GPU DMA landing) SHALL NOT lose bytes. A DirectStorage
pre-write SHALL land before the notice; kernel_gate SHALL close the bar.
Keeps: MEM-7, MEM-A14, LD-A16, KIT-MINE-2 V11.
Must-fail: a DirectStorage write under a held page is overwritten by the landing
-> fail.

## E. L0 DMA eligibility

PB-11. L0 DMA SHALL open only on the 32-bit graphics reservation: start < (1<<32)
and len >= 16 MiB. It SHALL NOT open on the 64-bit copy-back heaps.
Keeps: MEASURED (procotos-art L0 scope); AL-1 (aliased 64-bit pages stay views).
Must-fail: L0 opens on start >= 4GB or len < 16MiB -> fail.

PB-12. A dirty run SHALL go direct (CopyBufferRegion L0->L1) only when
!send_changed && !changes_only && (!allow_uav || range_is_gpu_readonly(run)) AND the
run lies inside the opened heap span [off, off+span_len). GPU-RO is NECESSARY, NOT
SUFFICIENT: a GPU-RO run OUTSIDE the opened span SHALL go as pairs (copy path), and
refusing it is NOT a violation. A UAV-writable (non-GPU-RO) subrange SHALL NOT go direct.
Keeps: LD-A1, CP-A25; THEIRS (l0_dma_range_safe); MEASURED (S2 per-run heap span).
Must-fail: a UAV-writable run goes direct, a run outside the opened span goes direct,
or a GPU-RO run INSIDE the opened span is refused -> fail.

PB-13. Before place_part, prepare_for_l0_dma(start, len) SHALL restore
PAGE_READWRITE and block future RO promotion on the range, so a stale
write-guard PAGE_READONLY does not split VirtualQuery and refuse private_whole.
This SHALL NOT break write tracking.
Keeps: MEASURED (private_whole VirtualQuery whole-region rule); MEM-7.
Must-fail: a guard-RO page inside the range makes private_whole refuse -> fail.

PB-14. title_virtual_free SHALL treat MEM_PRESERVE_PLACEHOLDER |
MEM_COALESCE_PLACEHOLDERS inside the private low reservation as a no-op (return 1). The
run's GPU-RO record SHALL be KEPT while the run still stands (the per-run L0 RO spans
depend on it); it is NOT cleared by the coalesce no-op. The 174 MiB buffer SHALL reach the
Card creation path, not be split into <16 MiB pieces or intercepted earlier.
Keeps: MEASURED (placeholder coalesce, xmem.rs:2678-2682 keeps the record); MEM-A1.
Must-fail: the buffer is split below 16 MiB, coalesce frees the home, or coalesce clears
the GPU-RO record of a standing run (emptying the L0 RO spans) -> fail.

## F. Write-combined registration

PB-15. title_memory_write_combined SHALL register from the raw asked & 0x400
BEFORE masking console protection bits for Win32, for committed WC allocations
as well as reserve. is_write_combined SHALL return true for them.
Keeps: MEASURED (xmem WC bit 0x400, protect 0x2404 committed); MEM-9.
Must-fail: a committed WC allocation (asked & 0x400) does not register -> fail.

PB-16. WC_BAR=3 placement SHALL require GPUUploadHeapSupported == true (ReBAR +
Agility SDK D3D12Core.dll >= 1.610 beside the binary). The smart gate
(!allow_uav || cutoff len) SHALL admit no-UAV WC buffers of any size.
Keeps: MEASURED (GPU_UPLOAD heap support); DS-1.
Must-fail: GPUUploadHeapSupported false yet a buffer is placed, or a no-UAV WC
buffer is refused under mode 3 -> fail.

## G. Write-watch asking

PB-17. Write-watch queries SHALL coalesce per reservation (ask_once_by_res): one
GetWriteWatch walk per reservation per flush. Dirty results SHALL cache in the
per-submission Journal; ask_more (ASK_FLUSH=1) SHALL batch once per flush, not per
copy. A title write between two flushes SHALL still be found.
Keeps: MEM-7; MEASURED (asking cost 3.74 ms / 3428 MB walked without coalescing).
Must-fail: the reservation is walked more than once per flush, or a write between
flushes is lost from the cache -> fail.

PB-18. An asking whose range reaches outside the noted reservation SHALL ask the
outside part and refuse on None; it SHALL NOT skip it as an empty hole. Only a
hole wholly inside a noted reservation MAY be skipped.
Keeps: MEM-7, MEM-A14 (P1-A fix).
Must-fail: a straddling range skips the outside part and returns a partial answer
as the whole written set -> fail.

## H. GPU DMA landing declaration

PB-19. A GPU->CPU landing into imported/write-watched memory SHALL explicitly
notify tracking (Journal::note / write epoch), because GPU DMA writes bypass the
CPU MMU dirty bit and GetWriteWatch names 0 pages for them. The refresh SHALL
compare landed pages against title bytes and send only what differs.
Keeps: MEM-7, MEASURED (card test: GPU write names 0 pages); LD-A16.
Must-fail: a GPU landing is not declared and the refresh sends the card's bytes
over the title's, or a title store in a landed page is lost -> fail.

## I. Aliased 64-bit pages (scope boundary)

PB-20. Aliased 64-bit section pages (3-60+ VAs) SHALL stay MEM_MAPPED views with
sharded VP_STRIPE + ARMING + COPY_BESIDE + STORE_BESIDE, coherent across aliases
without copying. They SHALL NOT be backed MEM_PRIVATE one-home. The private pool
SHALL be only for un-aliased regions (the 32-bit reservation).
Keeps: AL-1, AL-3 (CPU write through one alias immediately coherent at the others);
THEIRS (native keeps aliased pages as views).
Must-fail: an aliased 64-bit page is made MEM_PRIVATE one-home and a write through
one alias is not seen at another -> fail.

## J. Deviation needing sign-off

PB-21. WT-A1 is a GUARANTEE in the contract, not SILENT. Any fault + read-back
deviation SHALL require the user's sign-off; it SHALL NOT be tagged stricter/KEPT.
Keeps: WT-A1 (GUARANTEE).
Must-fail: a fault+read-back path ships tagged KEPT without sign-off -> fail.

PB-22. (Preparing lease) A run going back to views SHALL hold a going-back note from
before the RUNS drop until after the free/restore; prepare SHALL NOT remove its read-only
guard. Keeps: MEM-7, PB-9. Must-fail: prepare restores RW on a mid-back run -> fail.

PB-23. (Flight-snapshot / source-epoch authority; reviewer's PB-22) Every direct L0 copy
SHALL consume bytes belonging to its submission epoch. A title write after that epoch
SHALL belong to a later flight and SHALL NOT alter the earlier flight's destination. A
live-memory source read at GPU execution time violates this when the source ring slot is
reused between record and execution; the copy MUST be bound to an epoch snapshot (or the
source proven not-reused before execution, or excluded from L0). Keeps: MEM-7, CP-A25,
SY-3. Must-fail: record an L0 copy, pause before execution, reuse the source ring slot,
resume; the earlier destination contains later-flight bytes -> fail.

PB-24. (Overlap backing identity; reviewer's PB-23) Descriptor/table and buffer views
sharing physical backing SHALL use one backing identity and generation while preserving
their exact inner offsets. Keeps: AL-1, AL-3, MEM-A16, PB-1/2/5. Must-fail: overlapping
descriptor and buffer views resolve different bytes, or one invalidates the other
incorrectly -> fail.

Wrong-material note: the contracts catch wrong BYTES; a valid-looking descriptor index
selecting the wrong material is only caught when expected bytes are supplied (a canary
must assert expected material bytes, not merely self-consistency).
