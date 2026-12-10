# GDKX-MINE-4 (read-only; dev.17 tree; kit 10.0.26100.9661; facts only, no SDK text copied)
H = [kit-ref:bde48fb1] (D), [kit-ref:0fc521b8] (X). T = build-0.2.0-dev.17\crates\victory-gpu\src. Logs = bvh-runs\20261129-050204 (dev.17), 035111/034301.
The archive listing (listing.html, 2963 members) has NO FidelityFX/FSR member (0 hits): it is a build-system extract (headers, props, PlayFab, xsapi). Part 3 = header + our code only.

## 1. CPU PER DRAW (~4-7 us)
Our model (checked): the title's descriptor slots hold OUR 12-byte tag records [VIEW_TAG, index, generation] (descriptor.rs:1503 view()), not console words,
 because device.rs:118 sets out_of_line[0]=1: the title's inlined Create*View / CopyDescriptorsSimple come to us as calls (descriptor.rs:1526 create_cbv, :1677 copy_simple).
 Host heaps mirror the title slot order; a table with ANY cbv is re-made per draw (draw.rs:4663 `snapshot = group.has_cbv || ...`, tables() 4647-4935).
Ceiling first (MEASURED, dev.17 busy frames "descriptor copies per frame"): table fills 1.3-2.9 ms in 14-19k calls (115-148k descriptors), others 1.4-3.6 ms in 56-160k calls.
 => ALL descriptor copying = ~3-6 ms/frame = 0.5-1.0 us/draw of 6k draws. Descriptors are NOT the main 4-7 us. Biggest bucket is refresh flushes (PACE-1: 11.8 of 17.5 ms
 "lists' steps"; 05:xx run 8542 of 8990 flushes "known to copy nothing"), i.e. ~1.5-2 us/draw. Rank below accordingly.

F1 (SDK: D:11580 CBV data placement alignment is 16 B on console, PC host needs 256 B; D:22713-22722 console CBV = 16 B: address + size in 16 B units, no more).
   Ours: draw.rs:4905-4925 (snapshot_placed_constants else scratch_held + defer_constants = one deferred fill per distinct CBV) and descriptor/host.rs:4798-4830 (gpu%256 refused).
   Action: move the CBV OUT of fresh tables: pass it as a host root CBV (GPU VA from the scratch/shadow) and let the table group stay a plain mirror of title slots
   (no fresh table, no hash over n records, no n descriptor copies). Needs victory-shader to read cbv-in-table constants through a root CBV param (shader emit + root signature, pipeline/host.rs:1070).
   Measure-first: counters per frame = draws with a has_cbv table, mean n, fresh tables made vs reused (fresh_tables hit rate, draw.rs:4748), bytes of CBV snapshots.
   Gain: table fills + key hashing + alloc_dynamic = est. 0.4-0.8 us/draw (~3-5 ms/frame). Risk: high (shader+root change, alignment 16 vs 256 root CBV rules unverified).
F2 (cheaper variant of F1). Key excludes the table ADDRESS: key=(table,n,hash) at draw.rs:4748 makes identical content at another ring address a new fresh table.
   The title builds each draw's table by raw 32 B copies from CPU staging (D:22808-22830 inline CopyDescriptorsSimple), so ring addresses differ per draw, content often repeats.
   Measure-first (log only): count fresh-table creations whose (n, content hash) already exists under another address. If >30%: reuse by content (keep slot_tabled bookkeeping per address). Gain <=0.3 us/draw, risk medium.
F3. Out-of-line flag (device.rs:118): the SDK inlines CreateCBV/SRV/UAV and CopyDescriptorsSimple as plain stores (D:22705-22830, 16956-16970: CPU handle IS a pointer).
   We pay a call + record() per descriptor (56-160k "other" calls/frame). Letting the title inline would need raw-word decoding (D:12834-12865: buffer view 16 B, texture view 32 B,
   sampler 16 B, RTV 112 B, DSV 128 B) in view(); every slot would then be unknown until decoded -> large change. Measure: title-side calls/frame and ns/call (counter in create_*/copy_simple). Gain unknown, probably <0.3 us/draw. Risk high. Not recommended.
F4. Root table writes are tiny on console: SetGraphicsRootDescriptorTable stores only the LOW 32 bits of the handle in the packet (D:19655-19670); root data beyond 24 graphics/12 compute user dwords spills (D:19285-19300). No emulator saving; confirms Root::Table(u64) can be hashed as u32 for cheap equality of "same table as last draw" (skip tables() when roots+heap unchanged and no CBV: not helpful with CBVs, see F1).
F5. Bindless: host root sig already CBV_SRV_UAV/SAMPLER_HEAP_DIRECTLY_INDEXED (pipeline/host.rs:1070); D:16687/16688 are the same flags for the title (0x400/0x800); D:16585 adds an UNBOUNDED sampler heap type (unused by us: no hit in crates).
   A title using ResourceDescriptorHeap pays no table cost already. Measure: log title root-signature flags + count of heap-indexed shaders (zero cost).
F6. FORCE_MEMORY_BASED_ABI / RAYTRACING root flag (D:16691-16696): RT root data lives in memory, not user regs; irrelevant to raster draws.
Ranking by est. us/draw saved: (a) refresh-flush skip (already top of MINE-1/PACE-1, not descriptor related) 1.5-2; (b) F1 0.4-0.8; (c) F2 <=0.3; (d) F3 <=0.3; F4-F6 0.

## 2. 16 GB RAM / AMD OOM (LOWRAM-AMD-2; numbers from dev.17 "memory in brief", 32 GB PC)
Process 16.3 GB in RAM (peak 22.4), 27.4 GB private. Shared (PC memory the card uses): windows 2.9-4.5 GB (686-1072 alive; 5.5 GB made since start), staging 60 MB, scratch 127-247 MB, other 1.7 GB.
 Card side: textures host copies 2.0 GB, other textures 1.6 GB, card copies of title memory 1.0 GB (each with a system-RAM staging twin, shadow.rs:123 Card.staging).
M1 Windows are 4 MiB each whatever was asked (shadow.rs:7191 WINDOW, :88 comment). Header: windows come from title allocators of memtype 1/2 WC (X:428-439, MINE-1 s1): CPU writes only, GPU reads
   vertex/index/CB ranges; "shaders write none of them" (shadow.rs:553-560). Items: (a) smaller granule / only touched 64 KiB pieces: measure asked[lo,hi] spread per window (already stored, shadow.rs:88) as a histogram
   -> expect 50-75% of 4.5 GB if allocators append linearly (2-3 GB). (b) VICTORY_WINDOWS_BAR_MB (shadow.rs:598-640, GPU_UPLOAD heap, no system side) on ReBAR cards: moves the whole 3-4.5 GB out of RAM
   into VRAM (AMD 16 GB cards: VRAM 10.6/13 GB used already -> cap at ~2 GB). (c) VICTORY_CARD_WINDOWS_MB does NOT save RAM (CPU side stays, shadow.rs:566).
M2 Card staging twin (shadow.rs:123): for memtype GPU-read-only classes (2,4,5,6,0xB,0xC; X:428-439) the card side is never fetched back, so the PC-RAM staging copy could be a 64 KiB streaming ring
   (changed pieces only) instead of a full-size permanent buffer: saves up to the 1.0 GB card-copy total in RAM. Measure: bytes of card copies by allocclass kind (counter exists, allocclass::back_by_kind). Risk: medium (resend cost when a piece is evicted).
M3 Double backing for GPU-only memory: memtype 0xA GPU-uncached / 4 / 0xB (X:428-439) and XMEM_GPU_OPTIMAL_BANDWIDTH ranges (X:68-74) are GPU-working data (UAV/RT/streamed pools). The shadow (full size, shadow.rs:11-14)
   plus title memory = 2x RAM per byte even if the title never CPU-reads. Only the title's own copy can be dropped when the title promises no CPU access: it does not promise; so keep. Instead: skip creating a shadow until a draw/dispatch names the range (lazy.rs exists; check its coverage by class).
M4 Reserved-but-unused: xmem.rs:162-180/:866-905: physical pool = SEC_RESERVE section (6.1 GiB asked), pages commit on first map (commit() 2018): correct, no gain. XMemVirtualAlloc with MEM_COMMIT commits charge not RAM (xmem.rs:207): fine on 32 GB commit; on 16 GB RAM + small pagefile
   commit limit is the failure (commit_limit_message 2060). Action: log commit left at start; advise pagefile >= 32 GB for 16 GB RAM PCs (zero code).
M5 Large pages: PAGES_2M only sets 2 MiB alignment (xmem.rs:140); we never use MEM_LARGE_PAGES (would commit real RAM at once and need SeLockMemory). Keep so; header attr PageSize bits X:464-475 only describe the title's request.
M6 Title budget: XMemGetWorkingSet already returns the 0x78 struct in dev.17 (xmem.rs:2145-2190, offsets tested 2490-2508). Remaining lever: report GameLimit scaled to real free RAM+commit on <=16 GB PCs so the TITLE streams less (title_limit = gpu_optimal+standard minus TRANSFERRED, 2187).
   Measure: log the limit/used the title reads + which selector flags (X:193-202). Gain: up to GBs, quality risk (lower streaming); highest crash-avoidance value per line of code.
Ranked by RAM saved: M6 (title-side, GBs) > M1b (3-4.5 GB to VRAM) ~ M1a (2-3 GB) > M2 (<=1 GB) > M3 (unknown) > M4 (no RAM, avoids commit failure).

## 3. LEAF FLICKER (renderer 7 FidelityFX; renderer 6 TAA fine)
Kit has no FFX material (see top). Platform contract from the headers we have + our code:
- Typed UAV views: host view is refused when the view format is in another family than the texture (descriptor/host.rs:4663-4725 fits(): "view the host does not allow", "view format of another family", once! only)
  and the view then becomes a NULL view: loads give 0, stores vanish. SRGB UAV formats are forced linear (4690). Bit-exact UINT/SINT->FLOAT remap applies to BUFFER typed UAVs only (4388-4425).
- ClearUnorderedAccessViewUint/Float (list.rs:1555-1660, new in dev.17): view made from the title's own desc/format; no UAV barrier when the state is already UAV (list.transition returns None);
  only the FIRST clear is logged (SAID_FORMAT Once); buffers are not cleared at all ("a clear of a buffer view is not made", once).
- Console texture flags DCC/HTILE/FMASK (D:15000-15014, state PRESERVE_* D:15608-15622) have no host twin; wave/LDS/WGP launch flags (D:12986-12991) are performance-only; no wave-size contract in the kit.
H1 (top). FFX history/lock/reactive/spd-counter texture views are refused or mis-formatted (family mismatch, depth-twin path, null view) on some dispatches: loads return 0 -> leaf pixels lose history in a cycle.
   Logging-only check: in fits()/make for every UAV/SRV made during amd_fidelityfx dispatches log (dispatch#, slot, texture fmt, view fmt, dims, outcome) for the first 200 and on every refusal (not once!); count nulls/frame.
H2. Clear UAV order/semantics: (a) Uint API on UNORM/FLOAT-format views (D3D12 converts rather than writes raw bits; console writes raw dwords) -> lock/reactive/mask textures cleared to wrong values;
   (b) missing UAV barrier between the clear and the first dispatch; (c) buffer clears skipped (spd global counter is a buffer or R32_UINT texture; a stale counter breaks the single-pass downsample every other frame = periodic flicker).
   Logging-only check: log every clear (frame, float?, tex fmt, view fmt, dims, values, buffer-or-texture, barrier emitted?) for 3 frames of the FSR path; count buffer clears skipped per frame.
H3. Sample mask / jitter phase (MINE-3 3a): OMSetSampleMaskX mask=0x0000ffffffff0000 (checkerboard, D:27738) discards half the quad pixels; if the title expects the upscaler to fill them with correct per-frame phase,
   a phase error shows as leaf flicker (renderer 6 resolves differently). Logging-only: distinct masks per frame, draws under each mask, parity vs frame number, and the jitter constants the FFX dispatch reads (read_memory of its cbuffer).
Order: H1 > H2 > H3 (H2 is cheapest to confirm since the logging site is the dev.17 code; XG size slots MINE-2 F5 remain a fourth, already queued).
