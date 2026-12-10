# GDKX-MINE-1 (read-only research; dev.16 tree; facts only, no SDK text copied)
Paths: H = [kit-dir]; T = build-0.2.0-dev.16\crates. Headers: [kit-ref:bde48fb1] (D), [kit-ref:0fc521b8] (X), [kit-ref:cf10e0c2] (G).

## 1. COPY-BACK  (top finding: ~65% of the fetch-back traffic is write-combined memory)
- Header: X:428-439 memory types of XMemAlloc. 0 cacheable CPU heap; 1 graphics WRITE-COMBINE; 2 WC + GPU-read-only;
  3 graphics cacheable; 4 cacheable non-coherent GPU-read-only; 5/6 command buffer (WC/cacheable); 7-9 physical (cached/WC/uncached);
  0xA GPU-uncached; 0xB shader-cacheable non-coherent; 0xC executable WC. Attribute bit layout X:464-475 (type 14b, page 2b at 14, allocator 8b at 16,
  alignment 5b at 24, memtype 4b at 29, 32-bit-map bit 33) == our decode (allocclass.rs of_alloc, xmem.rs ALIGNMENT_SHIFT 24). Decode is correct.
- Header: XMemAllocatePhysicalPages takes XMEM flags (X:59-89, low byte = CPU/GRAPHICS/..., bandwidth class), NOT the XALLOC layout (X:107-113).
  The CPU cache mode of physical pages comes from the PageProtection of the VIEW (XMemVirtualAlloc, X:95-106), mapped later (XMemMapPhysicalPages).
- Ours: xmem.rs:445-455 note_alloc, 195-205 virtual, 892-905 note_physical (inherits wc/nocache/gpu from the view: right idea), allocclass.rs, counted at host/traffic.rs:41.
  BUG in the diag only: note_physical calls Attrs::of_alloc(PHYSICAL, flags) which reads XMEM flags as XALLOC bits (page size/memtype bogus). Harmless to behaviour, wrong labels.
- FINDING: WORKBOARD 11-27 21:05 judged "attribute lead modest (WC ~12 of 51 MB fetched)". The label hides that "alloc type 0x1" (FSR4, 21.0 MB fetched/frame)
  IS memtype 1 = graphics WRITE-COMBINE per header; label() prints WC only for virtual/physical, so it read as "cached". Re-count:
  alloc type 0x1 WC 21.0 + WC virtual 10.1 + WC phys 2.0 = 33.1 of ~51 MB fetched/frame (65%) is memory the CPU maps write-combined (CPU reads ~uncached-slow; a title does not read it).
  Cached page pool (14.2 MB fetched) must stay.
- Would let us: skip the fetch-back (not the refresh-up) for ranges whose class is WC (memtype 1,2,5,0xC; virtual/physical with protect WC bit 0x400) and
  for GPU-read-only types (2,4,5,6,0xB,0xC: the GPU cannot write them at all, so any fetch is pure waste; also skip watch). Memtype 0 (CPU heap) never needs either direction.
  At ~0.25 ms/MB equivalent of the 12-14 ms copy cost, 33 of 51 MB is the biggest single lever we have found.
- MEASURE-FIRST (no behaviour change, 1 run, the counter exists = victory-gpu allocclass + traffic line, get_stats alloc_class_1..4):
  (a) fix label: print memtype name + WC for ALLOC source (memtype 1,2,5,0xC => WC); (b) split bytes by {WC, GPU-RO type, cached, unknown(None)} and report unknown share;
  (c) add a per-class "title CPU wrote this range last frame" bit (write-watch hit) to prove WC ranges are never CPU-read: count CPU read faults is impossible
  without a read guard, so use sampled verify: every 600th frame fetch a WC range anyway, compare with the host copy, log mismatches/class (the fetched bytes themselves are the proof of GPU writes; the
  question is whether any CPU code reads them: check by zeroing the WC range's CPU copy for one frame in a debug switch and watch for visual change = no).
  Then VICTORY_ATTR_SKIP=fetch-wc A/B on ms/frame.
- Risk: a title may read WC memory legally (slow). Keep the write guard armed; on first suspected CPU read (verify mismatch, crash-free) demote that range to full inference.
  Never trust our own guessed attributes (resource.rs resource_attributes() is a guess); only title-given ones. Placed resources in WC heaps: D:14702-14708 CPUPageProperty
  (1 not-available, 2 write-combine, 3 write-back) on heap desc (D:14720) is the D3D12 twin; CreateHeap/OpenExistingHeapFromAddress (D:23616) could classify heap-placed ranges the same way (not linked to copy registration today: ALLOC-INTENT.md item 2).
- Also: XMemVirtualQuery (xmem.rs:245-268) reports GRAPHICS for every committed page and drops the real XMemFlags/tag the title gave (header struct X:150-161 carries both). Store flags per range (allocclass already has it) and return them.

## 2. BARRIERS / SYNC
- Header: SyncTopOfPipeX/SyncBottomOfPipeX(flags, control, base, size) at list slots 131/132 (D:27666-27678; flags enum D:15402-15450, control D:15535-15552).
  Flags are cache ops (icache/kcache/GL0/GL1/GL2 invalidate/writeback, color/depth block coherency+flush) plus completion flags: CS/VS/PS partial flush, streamout flush, IDLE (D:15438-15447).
  FlushPipelineX(flags, base, size) is slot 69 (D:18959) (older layout 67): we do not implement it (missing-table log only).
- Ours: list.rs:1658 sync() and list.rs:2279 barrier_groups(): every call = global UAV barrier + state.synced(); barrier() at list.rs:853 already narrows (UAV only if a buffer is named).
- What could be narrowed (safe by contract): a sync whose flags contain none of {CS/VS/PS partial flush, IDLE, SYNC_CPDMA, streamout, color/depth block flush/coherency, GL2 writeback}
  (i.e. pure invalidates of icache/kcache/GL0/GL1/GL2 = read-cache hygiene) orders nothing the host driver does not already do => skip the UAV barrier (keep state.synced()).
  Only CS_PARTIAL/IDLE (and PS_PARTIAL for UAV writes in pixel shaders) need the UAV barrier. A non-zero size/base is a range: a UAV barrier cannot name a range, keep global.
  Likewise barrier_groups: groups with no buffer/UAV-write-access bits could be skipped (needs the access/sync fields of the group, D:Barrier at slot 146).
- MEASURE-FIRST: the shape logger in sync() (first 64 distinct (flags,control,size==0)) is on in diagnostics builds: read the "a pipeline sync" lines + WaitsForGroups counter (copystat) from one existing log before changing; add counters
  {sync calls, flags & PARTIAL|IDLE, pure-cache-only}. Existing switch VICTORY_BARRIER_TEST=groups skips group barriers: A/B it for the upper bound of gain.
- Risk: dropping a UAV barrier that a PS-writes-UAV pass needs gives flicker/corruption; start with pure-cache-only (no completion bit) syncs only.
- Note: Wait/Signal queue variants Signal2X/WaitX carry the same SYNC_PARAMS; WaitX (queue slot 37) has no slot at all (see section 3).

## 3. ABI SWEEP (slot order checked against the function tables in [kit-ref:bde48fb1]; indices from IUnknown=0)
Matches (all verified): list slots 7-8-9-10,12-17,19-26,28-30,32-52, newer layout (+2 from InsertGpuMarker/InsertTimingMarker, D:18900-18906): ExecuteIndirect 61, CopyMemoryToMemoryX 62,
 DepthBoundsX 70, Write32/64 BOP 71/72, Wait32/64 73/74, DispatchX 80, CopyTextureRegionX/CopyResourceX 85/86, DispatchMeshX 100, DriverHintX 101,
 SetShadingRate X 126-128, Sync top/bottom 131/132, ResetX 139, OMSetSampleMaskX 142, Barrier 146 (incl. SetComputeShaderLaunchParametersX that my first pass missed), AllocateFromCommandAllocatorX 148.
 Queue newer layout: Signal 16, Wait 17, TimestampFreq 18, GetDesc 28, CopyPageMappingsBatchX 31, PresentX 32, Signal2X 34, ExecuteCommandLists2X 35: all match.
 Device: indices -1 vs my flattened numbering all match incl. 108/127 (AddToStateObject, CreateProtectedResourceSession1, Serialize/DeserializeStateObjectX are the extra slots).
 XG computer vtable 0..12 matches class order (G:727-850).
Mismatches / risks:
 M1 queue.rs:1297 FUNCTIONS/NEWER_FUNCTIONS are Table<36> (slots 0-35); header newer queue has 38 slots: EnableLiveDebuggingX 36, WaitX 37 (D:21680-21690) => a call to WaitX/EnableLiveDebugging jumps past the table. Make N=40 (missing_table supports up to 160).
 M2 list.rs:2267 wait_value (Wait32BitValueX): header = (addr, cmp, ref u32, mask u32, flags) (D:18984); ours takes ref as u64 and ignores mask+flags. r9 upper half is undefined for a u32 arg: mask to u32, apply mask in ValueWait.met(). Wait64BitValueX (addr, cmp, ref u64, flags) is right.
 M3 list.rs:853 barrier() returns u32; header returns a UINT64 bit set of flush actions (D:15675, :18708). Return u64 (still 0).
 M4 xmem.rs:2097 WorkingSet is 0x50 bytes; header struct is 0x78 (see 4).
 M5 xg.rs:588-590 slots GetResourceSizeBytes(3), GetResourceBaseAlignmentBytes(4), GetMipLevelOffsetBytes(5) point at `unused` returning HRESULT; header returns UINT64. A title calling them reads garbage as a size. Slot 13 GetSwizzlePatternInfo is beyond the 13-entry table (xg.rs:580). Cheap: size from texture.size, alignment 64 KiB, mip offset from layout.
 M6 slots a title may use that we leave as logging stubs (confirm in the logs which are hit before doing anything): list 69 FlushPipelineX, 83 DrawIndexedX, 89 ExecuteCommandListsX, 137/138 Write32/64BitValueBottomOfPipe2X,
   140 ResourceBarrierX, 134 DispatchRaysX, 135/136 Prefetch*X, 99 SetResourceCompressionStateX. Exports missing in xmem.rs: XMemGetPhysicalMemoryLayout, XMemGetAllocationStatistics, XMemGetWin32HeapStatistics,
   XMemGetWriteWatch/ResetWriteWatch/ResumeWriteWatch, XMemSetOption, XMemPreallocateFreeSpace, XMemCreateWin32Heap. XG: only XGCreateTextureComputer/XGSuggestSwizzleMode exported
   (XGComputeTileShape, XGComputeOptimalSwizzleMode, XGCreateTexture1/2/3DComputer, XGComputeBufferLayout... absent). XGSuggestSwizzleMode ignores the PERFORMANCE/MEMORY_FOOTPRINT flags (G:665-670).
 MEASURE-FIRST: grep the last victory.log for the missing-table log lines (they name the slot) before implementing any.

## 4. XMEM WORKING SET (crash relevance: 16 GB AMD out of memory)
- Header X:172-191: GameLimit, GameUsed, ToolsLimit, ToolsUsed (size_t), StackUsed u32, GameAllocatedPhysicalPageCount u32, GpuOptimalBandwidthLimit/Used, ToolsGpuOptimalBandwidthLimit/Used (size_t),
  KernelPoolUsed/Limit u32, DirectStorageUsed u32, FramePreserveBufferSize u32, GameUsedPeak (size_t), GpuPageTableSize u32, CpuPageTableSize u32, reserved[2]. x64 offsets: 0,8,0x10,0x18,0x20,0x24,0x28,0x30,0x38,0x40,0x48,0x4c,0x50,0x54,0x58,0x60,0x64, size 0x78.
  Selector flags X:193-202: TITLE 1, TOOLS 2, STACK 4, KERNEL_POOL 8, CPU_PTE 0x10 (all with 0x20000000): each selects which fields are filled; the call returns only what was asked.
- Ours xmem.rs:2097-2140: struct ends at KernelPool (0x50); test asserts size 0x50 (xmem.rs:2413). We write 0x50 of a 0x78 struct: GameUsedPeak, GpuPageTableSize, CpuPageTableSize, DirectStorageUsed,
  FramePreserveBufferSize stay whatever the title's stack held. A title that budgets streaming from GameUsedPeak or the PTE sizes sees garbage (can be huge => it believes it is out of memory).
  GameUsed = PagefileUsage of the whole process (xmem.rs:2133; log line says 27 GB vs 13.5 GB limit in run 60) so a title that checks used < limit already sees "over budget".
  GameAllocatedPhysicalPageCount = 0 and GpuOptimalBandwidthUsed = 0 (shortcut comment).
- Would let us: write the full 0x78 struct, zero what we do not model, GameUsed/Peak from the title's own tracked bytes (victory_gpu::title_memory_allocated + physical pages mapped; the data exists), honour selector bits (TITLE only => leave tools/stack/kernel untouched),
  and report limit scaled to the real free commit on a 16 GB PC so the title's own streaming budget shrinks instead of the process dying at commit limit.
- MEASURE-FIRST: log (already: "the title asks how much memory it uses" every 1024th call, with `which`) -> read which selector values and how often; add log of title-tracked bytes next to PagefileUsage; check title reads of +0x58/+0x60/+0x64 (the write-watch guard on a test buffer pre-filled with 0xCD would show the read).
- Risk: lowering limit could make the title stream less (lower quality) but not crash; raise only the struct size/zeroing first (zero risk), then used-bytes accuracy.

## Ranked (gain / crash)
1 Skip fetch for WC + GPU-read-only classes (33 of ~51 MB/frame today): biggest frame-time lever; counter exists, one labeled diag run then A/B.
2 XMem working set struct 0x78 + zero unmodelled fields + title-own GameUsed: cheap, directly relevant to the 16 GB OOM.
3 Queue table too short (WaitX/EnableLiveDebuggingX out of table): crash-class bug, 1-line fix (Table<40>).
4 Sync flag narrowing (pure-cache syncs need no UAV barrier): measure shape histogram first.
5 Wait32BitValueX mask/u32 reference; ResourceBarrier u64 return; XG size/alignment/mip-offset slots: correctness.
