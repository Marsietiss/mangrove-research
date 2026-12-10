# GDKX general findings (consolidated, our own words)

Date: 2026-11-29 (PC clock about 17:00). Kit: GDKX 10.0.26100.9661 (October 2026).
Read-only consolidation of our notes; the kit itself was not opened for this document. No kit text is copied.
Status tags: PROVEN (our own test), USED (in our code at a named branch/commit), CLAIMED (kit/note says so, no recorded test), CONTRADICTED (our test or a later note disagrees), DROPPED (tested or judged, closed).

## Where the kit lives (markers only)
- Kit folder: [kit-dir]
- The two main ZIPs: NOT valid. Zero-filled partial torrent downloads; no listing or extraction possible (GDKX-INDEX, 16:24).
- complete\ ZIPs: VALID (opened with zipfile; extracted members pass CRC; GDKX-WAVE64, 16:46).
  - [kit-dir]: installer form only. No loose docs or headers.
  - [kit-dir]: the installed development tree: console headers for both console generations, compilers and tools, and an inner archive with the full documentation set (about 9,041 markdown pages). No samples in either ZIP.
- Local working copies (outside every repo): [kit-dir] ([kit-ref:bde48fb1], [kit-ref:cf10e0c2], [kit-ref:0fc521b8], [kit-ref:106796dc]), [kit-dir] and a second doc copy (about 45 doc pages in total), [kit-dir] (3 readmes), [kit-dir:e4f23495] (ebs, docmd), [kit-dir:e540cdd1] (listings).
- Rule (CLAUDE.md): kit material stays out of code, commits and releases; findings are verified with our own tests.
- Early notes (FINDINGS, MINE-1..5) used per-file archive.org fetches; MINE-6 used the docs zip; WAVE64 was the first to read the complete\ ZIPs.

## 1. Command lists, submission, fences, barriers, memory reuse

1.1 Barrier and sync calls carry flags; many are pure cache operations. (MINE-1 s2, FRAMETIME-2 #4)
- Rule: SyncTop/BottomOfPipeX flags split into cache invalidate/writeback bits and completion bits (partial flushes, idle, command-processor DMA sync). Only completion bits order execution; pure cache bits order nothing a PC driver does not already do. The kit says Xbox issues no flush at ExecuteCommandLists boundaries.
- Status: CONTRADICTED as a speed lever. Census on exp/lane-wake (run 150637): 748 barrier groups/frame, 1 with nothing to wait for, 0 pipeline syncs, so narrowing has nothing to drop. barrier_test=groups (780 -> 2 full barriers) was noise (+0.4 ms draw-corrected) and caused a white-out (run 152127). DROPPED.
- Effect: FRAMETIME-2 #4 dead; no barrier work planned.

1.2 Queue/list table slots checked against the header. (MINE-1 s3, MINE-3, FINDINGS)
- Rule: the newer layout shifts slots by two (marker calls). The queue table must reach WaitX and EnableLiveDebuggingX (slots 36/37); Wait32BitValueX takes a 32-bit reference plus mask and flags; the barrier call returns a 64-bit set; allocator-upload size and alignment are 32-bit.
- Status: USED, dev.17 (queue table 40, Wait32 width, 64-bit return) and dev.15 e9c9bb7f4 (32-bit upload alloc, 0c4fca390). Queue Suspend/Resume/Signal answers are in exp/conformance 1d4452bc5 (SuspendX was called and got E_NOTIMPL in dev.12-17); not noted as on a release line.
- Effect: crash-class and correctness fixes; no separate speed effect recorded.

1.3 OMSetSampleMaskX: a new graphics pipeline bind resets the mask to the pipeline's own. (FINDINGS, MINE-2, MINE-6 s2)
- Status: USED in dev.13 (7088d4320) and dev.15. MINE-6 re-read our code and confirmed a graphics bind clears the override and a compute bind keeps it. Flicker link is a hypothesis only: leaf flicker went away with the title's TAA renderer (RENDERER_TEMPORAL=1), not with this fix. Flicker effect of the reset alone: not tested.
- Note: logged mask 0x0000ffffffff0000 is a per-quad checkerboard (16 bits per pixel); we discard masked pixels. Sample-position state calls are never called by the title; no MSAA path seen. (MINE-3)

1.4 Fence/signal semantics versus our lane. (MINE-5, MINE-6 s1.7)
- Rule: Signal2X top-of-pipe params are ignored by the platform; bottom-of-pipe params choose caches to flush; a fence alone means "work done", memory is visible only after the named flush.
- Our side: our fences are set after prep AND card AND landing, a superset of any flush mask. Status: CLAIMED safe by code read; no conflicting test. Effect: keep as is (conservative).

1.5 Submission merging. (FRAMETIME-2 #1)
- Rule: with no flush at submit boundaries on console, a correct title cannot rely on one, so joining submissions removes no ordering the title used.
- Status: tested once, NO GAIN. Run 152127 (VICTORY_MERGE_SUBMISSIONS=1 plus HEAP_TICKET=1 on exp/lane-wake): submissions 38-40 -> 10-11, but 8.76 us/draw vs 7.25-7.50 off; one launch, switches not separated, no same-session off launch. Merge alone: not proven either way.

1.6 Wake the lane when title memory is complete. (FRAMETIME-2 #2)
- Status: tested, NEUTRAL (exp/lane-wake lane_wake_early: -0.7 in one set, reversed in another; keep 0). DROPPED.

1.7 Descriptor heaps are CPU-written and their records belong to the GPU until a fence. (FRAMETIME-2 #3)
- Status: HEAP_TICKET only ran combined with merge (above); no separate result. Open.

1.8 ExecuteCommandLists2X carries a frame token marking which frame a submission belongs to; we drop it. (MINE-5, MINE-6 s1.6)
- Status: CLAIMED; unused. Could give exact frame boundaries to the lane. Effect: open, small.

## 2. Memory types and CPU access

2.1 Memory type table (MINE-1 s1, MINE-6 s3). Types: CPU heap; graphics write-combined (WC); WC GPU-read-only; cached GPU-coherent; cached non-coherent GPU-read-only; command buffers; physical (cached/WC/uncached); GPU-uncached fence memory; shader code read-only; indirect-args WC executable. The attribute bit layout in our decoder matches the header.
- Status: PROVEN decode is correct (MINE-1). Label bug found: allocation type 1 was printed as cached but is WC. Fixed in the dev.17 copy-back class split.

2.2 "Skip the copy-back for WC and GPU-read-only memory" (attr_skip). (MINE-1 #1)
- Claim: about 65 percent of fetched bytes (33 of 51 MB/frame) are WC or GPU-read-only, and a title never reads WC.
- Status: CONTRADICTED, then DROPPED. Live A/B on dev.17: attr_skip=2 about -3.4 ms with more draws, copy-back 12 -> 7 ms. But the read probe found 71 title read sites of WC pages the title never wrote (5,089 reads, one 1.3 GB allocation, 75 blocks), and run C found 42.5 title CPU writes/frame into skipped blocks; the -3.4 ms came from skipping bytes the title uses. attr_skip stays 0 everywhere; closed (08:35).
- Kit side: CPU reads of WC are legal, only slow; descriptor heaps on this platform are WC and CPU-read. MINE-6 predicted this. Lesson: "WC means write-only" was our inference, not a kit rule.
- Open sub-point: the indirect-args type is not stated GPU-read-only; our table treats it so. One counter suggested, not built.

2.3 Lazy landing for private virtual WC reserves (FRAMETIME-1 #1). Claim -0.3..-0.8 ms; needs commit-over-reserve and title VirtualProtect guards. Status: CLAIMED, not built or tested; the note itself says it is below A/B noise.
- Refuted in the same note (do not re-propose without new data): execution-time reads from BAR memory (Option C), card_bar (CONFLICTS with run 134721; sub-threshold), lazy stage 2, aliased pools. UMA census runs crashed (0xC0000005) twice; parked.
- Doc correction: the kit page does not say WC/no-cache flags are fixed at reserve (MINE-6 claimed it, marked unverified; FRAMETIME-1 corrected it).

2.4 XMem working-set statistics: kit struct is 0x78 bytes; ours was 0x50 with garbage in peak/page-table fields, and "used" was whole-process commit (27 GB vs 13.5 GB limit). (MINE-1 s4, FINDINGS, MINE-4 M6)
- Status: USED, full 0x78 struct in dev.17. The 16 GB lever itself is CONTRADICTED: exp/lowram 75e3a4cc1 (TITLE_LIMIT_MB=7000) changed commit very little, and the title never calls the statistics function in game. DROPPED for 16 GB.
- Physical page units (64 KiB ids, 2 MiB clusters of 32, partial allocation allowed): CLAIMED; our code is all-or-nothing with a fixed stride; never tied to a failure; parked.

2.5 RAM-saving ideas from header facts (MINE-4 s2): 4 MiB windows regardless of ask, double backing, commit limit on small-RAM PCs. Mostly code reading; the shedding that shipped in dev.22 came from our own measurement, not a kit rule. A pagefile advice for 16 GB PCs was suggested, no code.

## 3. Wave64, LDS, cross-lane, dispatch (GDKX-WAVE64; first note to read the compiler docs)

3.1 Wave64 on console = two 32-lane halves: each vector instruction issues once for lanes 0-31 and once for 32-63 (a half with EXEC zero is skipped); scalar instructions run once. CLAIMED (a talk page).
3.2 Cross-lane: ballot, bit-count-below-lane, read-lane, read-last-lane, first-lane all span 64 lanes; permute, swizzle and DPP stay inside a half or smaller groups. CLAIMED.
3.3 The SM 6.6 WaveSize attribute is listed as unsupported on Series; titles never ask for a size in HLSL; our WaveSize(64) is our own device for keeping console semantics. CLAIMED.
3.4 LDS: 128 KB per WGP, group max 64 KB, group max 32 waves; host group-shared limit is 32 KiB, so larger console groups have no direct host form. GDS: only ordered append; none of our refused six use it. CLAIMED.
3.5 Not answered by the kit: lane order of an LDS atomic's returned values; winner when lanes of one ds_write hit one dword; LDS program order inside a single-wave group without barriers; forward progress between waves of a group.

Our tests (branch exp/wave64-tests 5a5d3e517, not pushed; RTX 5080, no game):
- PROVEN: LDS header + slot claim on two host waves of 32 gives the exact slot set in every lane across 64 dispatches; widening took 2 branches wide.
- PROVEN (a difference): slot-to-lane order differs from low-half-first (low half got low slots in 40 of 64). The kit gives no order, so only the set is provable.
- PROVEN (a gap): a scalar written to a low lane inside a half-only branch is seen by lanes in the branch but not by lanes outside; the console's lane write would reach them. Whether the real shaders read it outside the branch: open.
- Not done: claim-loop, mask-as-data, readfirstlane, fold and barrier-pairing tests (T3-T8).
Outcome for the six refused compute pipelines (WORKBOARD 15:51, 16:46): cause is WaveSize(64) on a 32-lane card (PROVEN by the debug layer). 7f61193d fixed on exp/refused-2 190a4b261 (created in game; speed NEUTRAL; not pushed). Four particle hashes (407eca66, 5e3dd99e, 57f1b81d, ae0deeaf) are "test-ready" for lane tests but their wide output is NOT proven; the switch stays off. 6b82bc7d needs a 64-lane fold (mbcnt/ff1/bcnt over 64 in a 16-wave group, over the host LDS limit); 02384a60 has no safe fix (unequal barrier counts between its two console waves; no kit rule to pair them differently).

## 4. Frame pacing and present

4.1 SetFrameIntervalX period (1..4) = intervals from a frame's origin to its display = the title's run-ahead budget; the CPU may be Period-1 frames ahead. WaitFrameEventX(origin) is the platform throttle and implies frame N-Period finished and flipped. PresentX blocks by default until its resources finished earlier presentation. (MINE-6 s1; MINE-5 said the header gives no depth, superseded.)
- Our side: period ignored, origin released by our clock, ScheduleFrameEventX no-op, GetFrameStatisticsX empty. Status: CLAIMED; our code reads confirmed by two notes.
- Titles may reuse per-frame buffers (frame mod Period) without fences. CLAIMED. Risk class: GPU read-backs (exposure, occlusion, streaming) could be stale with frames_most=1. No visible symptom recorded.
- Effect: VICTORY_SUBMIT_FRAMES=2 tested: 48.15 ms vs 47.0 / 49.55, NEUTRAL (13:00). The title already runs one frame ahead; Present's 33 ms is the lane being late, not an extra wait (FRAME-AHEAD-1). exp/frame-origin 60d4faf7d (logs the title period) is built; no result in the notes read. Open: the period value was never recorded in a log.
4.2 Present flags (do-not-wait, immediate, persist) are ignored by us; no run shows the title relying on them. CLAIMED, untested.
4.3 Upscaler guidance from sample readmes (MINE-6 s4): jitter every frame, LOD bias tuned to the title's ratio, transparency/composition and reactive masks, frame ID stepping by one for frame generation. Our DLSS path drops the transparency mask and may differ in LOD bias. Clear-UAV did NOT fix leaf flicker on the FidelityFX path (user check, run 043421); the TAA renderer removes it. Mask/bias hypotheses: not tested.

## 5. Shader compiler, containers, precompiled code

5.1 DeserializeGraphics/ComputePipelineStateX (device slots 0x1c8 graphics, 0x218 compute; MINE-3 corrected MINE-2's swap). The title hands a console GPU-code cache blob; we return E_NOTIMPL. 16k-32k graphics and 2-4k compute calls in the first second after start.
- Claim: titles silently skip these and miss draws. Status: CONTRADICTED. Overlap logging (08:35): 0 matches (canonical and coarse keys); the normal path made 84,245 pipelines from 18,717 code blocks and the picture was complete. Reading: the serialized form is a different encoding and the title falls back (INFERRED). Parked; leave E_NOTIMPL. The kit documents no cache-miss code.
5.2 The console FSPX container layout (register block, pipeline hash, GFX10 code, program metadata) is already understood in victory-shader; a DeserializeCompute bridge was judged feasible (about 100 lines) but not built, because 5.1 removed the need.
5.3 PSO stream subobjects 25-29 (pixel-shader options, depth options, shader limits, tessellation, CS limits) are ignored by our reader; no "unknown size" warnings in dev.15-17 logs, so the title does not use them. SetOptionX answered with S_OK (dev.17). CLAIMED safe.
5.4 Compiler docs also have define/limit pages (wave32 define, LDS spill, shader stats incl. wave size and LDS bytes). Read in WAVE64 only for the six hashes.

## 6. Descriptors and resources

6.1 Descriptor copy cost (MINE-4 s1): all copying is 3-6 ms/frame, about 0.5-1.0 us/draw of 6k draws, not the 4-7 us/draw main cost. Status: measured in a log; ideas F1-F3 (root CBV, content-keyed tables, inline descriptors) NOT built.
6.2 Console CBV alignment is 16 bytes (PC host needs 256); a root table write keeps only the low 32 bits of the handle. CLAIMED, no code change.
6.3 XG texture computer: size, base-alignment and mip-offset slots return 64-bit values (we returned HRESULT); IsTiledResource and GetSwizzlePatternInfo sit past our table; XGSuggestSwizzleMode flags are ignored. USED partly in dev.17 (width fixes). Flicker link (history-buffer aliasing) NOT tested.
6.4 ClearUnorderedAccessViewUint/Float (list slots 0x1a8/0x1b0) were unimplemented. USED in dev.17 incl. thin path (297a99a77). CONTRADICTED as the leaf-flicker cause (run 043421: still flickers; uav_clears about 0 per frame).
6.5 A typed-UAV view in another format family becomes a null view (MINE-4 s3 H1). Logging-only check proposed; no result recorded. Open.
6.6 DirectStorage (FINDINGS; WORKBOARD 03:45-04:25): factory CreateQueue at 0x18, CreateQueue1 at 0x50 (options bit 0 at 0x18 = disable auto-submit); queue EnqueueSetEvent at 0x60, Query1 at 0x68 returning void. USED, dev.14 1a724e64c / ca1d8f5c7, merged into dev.15 e9c9bb7f4 (explicit submit honoured, no rescue warnings, EnqueueSetEvent never called in three logs). dev.15 combined gain 1.1-2.5 ms draw-corrected; attribution to DirectStorage vs sample-mask vs width fixes: not separated.

## 7. Other
- Missing exports (XMem statistics/write-watch family, most XG compute entries, FlushPipelineX, several list stubs) were listed in MINE-1; reachability was checked only for slots the title hit (MINE-2: Clear-UAV, SetOptionX, Deserialize*). CLAIMED unreached otherwise.
- Rasterizer state is copied verbatim to the host pipeline (MINE-3 s3): fill, cull, bias, line AA, conservative raster; no evidence the title uses line topologies. A raster-state histogram was proposed, not run.
- Power-line flicker candidates (MINE-3): checkerboard mask phase, jitter with stale history, line AA. All untested; TAA fixes it in practice.

## What the kit does not answer
- LDS atomic return order, same-dword write winner, forward progress between waves of a group, whether a single-wave group may skip barriers (WAVE64).
- Whether a given title CPU-reads WC memory (the kit says it is legal; only a probe tells).
- The title's actual SetFrameIntervalX period and use of present flags (needs a log).
- How the title falls back after a failed pipeline-cache deserialize; what error a platform miss returns.
- Quad-op and helper-lane behaviour for compute emulation (not covered by the pages read).
- FidelityFX/FSR platform requirements beyond sample readmes (no platform page; no samples in the kit ZIPs).
- Any statement that a title may drop work without changing output (our inference territory).

## Open questions worth mining next (ranked by what could decide a fix)
1. Wave64 emulation rules for the two hard refused pipelines (6b82bc7d fold, 02384a60 barrier pairing): remaining compiler/GPU pages in the inner docs zip. Decides whether dispatches dropped every frame can be restored.
2. Particle-hash lane-test gaps (spill seen outside the branch; slot order; claim loop): intrinsics pages for write-lane/read-lane and EXEC rules, to settle before enabling the wide form.
3. Frame-origin contract versus our clock: exactly what flips/finishes before an origin releases; decides whether stale GPU read-backs (exposure, occlusion, streaming) are a real defect.
4. Upscaler inputs for the DLSS path (LOD bias, transparency/composition mask, jitter phase count): could decide a leaf-flicker fix on the non-TAA path.
5. Descriptor/heap CPU access docs (system-memory details, cached read pointer, cross-core costs): could explain the title's WC reads and the heap-ticket question.
6. Console DCC/HTILE/FMASK texture states with no host twin: only if a texture-corruption case points there.
7. XMem physical-page units and partial allocation: only if an out-of-memory log names an allocation failure.
8. Stretch at cap above 32: DROPPED as of 16:41 today, ranked last; the kit has no cap concept.

## Source index
- GDKX-INDEX.md: ZIP validity, complete\ tree, where each topic lives in the docs, which note used what.
- GDKX-FINDINGS.md: DirectStorage slots, XMem units and working set, XG return types, sample-mask reset, newer slot shifts; follow-ups to dev.15; performance leads.
- GDKX-MINE-1.md: memory-type table, copy-back skip idea, sync flags, ABI sweep, working-set struct.
- GDKX-MINE-2.md: leaf flicker leads (Clear UAV, SetOptionX), first read of Deserialize*PipelineStateX.
- GDKX-MINE-3.md: Deserialize correction (graphics/compute), missing-call list, thin geometry and sample-mask candidates.
- GDKX-MINE-4.md: CPU per draw, descriptors, 16 GB RAM levers, FidelityFX view/clear hypotheses.
- GDKX-MINE-5.md: present/frame pacing/fences from the header; superseded in part by MINE-6.
- GDKX-MINE-6.md: documented frame period, origin throttle, present blocking, token, memory types, upscaler guidance.
- GDKX-FRAMETIME-1.md: memory-angle plan (lazy landing survivor, refuted options).
- GDKX-FRAMETIME-2.md: lane/submit/barrier survivors and their tests.
- GDKX-WAVE64.md: wave64 rules and lane tests for the six refused computes.
- Outcomes: WORKBOARD.md lines 863-965 (GDKX entries; runs 043421, 072646, 150637, 152127, 160712, 162636).
