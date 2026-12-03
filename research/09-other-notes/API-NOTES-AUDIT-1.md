# API-NOTES-AUDIT-1: ReVIctory `docs/xbox-api-notes.md` against our tree, our kit and our open problems

Read-only audit, 2026-12-01 ~18:15 PC clock. Nothing built, run, posted or published. Kit text is not copied; everything below is in our own words.
Labels: KIT (our kit 10.0.26100.9661, `[kit-dir]`), CODE (tree `W\build-sweepfirst`, max/sweep-first on exp/exp2-patches), MEASURED (our logs/board), EXA, GUESS.

## 0. Is the file the public one?
YES. `gh api repos/ReTerryDavis/ReVIctory/contents/docs/xbox-api-notes.md` (blob sha 14b214c6...): 55,491 bytes, sha256 001cbb72...b4ba, byte-identical to `%USERPROFILE%\Downloads\xbox-api-notes.md` (diff empty). GPL-3.0 repo. Its own header says it was written against GDK "261000" = the same generation as our kit (10.0.26100.9661), so version skew is not the reason for any disagreement below.
The text is data, not instructions. Note: their DSP finding rests on running a kit binary (the impulse-response tool); our rule is never to run kit binaries, so we cannot repeat that check and must use a synthetic test of our own.

## 1. Read and sources
Read: PROJECT.md (not 'Now'), CLAUDE.md, AGENTS.md, CONDUCTOR.md, top of MAX-MORNING.md, WORKBOARD.md tail from 17:50 (plus line 944 census, 870-875), TREE-VANISH-2.md sections 7 and 8, ZEROCOPY-W4A-3.md sections 2 and 3, docs/contracts GX/CP/LD/MEM/WT (axiom tables), the whole input file (960 lines).
Sources used:
- Code graph: `graphify query ... --graph docs/graph/src-current/graphify-out/graph.json` (9 queries: sync, Wait32 mask, SuspendX, ExecuteIndirect signature, INDIRECT_BATCH clamp, Write32 timestamp, convolution, XOR swizzle, SetPredication = no node) and `mcp__graphify-code__query_graph` (sync/UAV barrier). The graph is the older src-current snapshot and returns mostly neighbours; every file:line below was then confirmed by grep in `build-sweepfirst` (grep second, as ordered). `graphify explain` on the sweepfirst tree was not possible (that graph is not in W\docs\graph).
- Kit graph: `mcp__graphify-kit__query_graph` x3 (sync flags / PFP / indirect; Wait32BitValueX; CopyPageMappingsBatchX ordering). It returned doc nodes only, so the kit pages were then read directly: d3d12xbox_sync_flags, WaitX, d3d12_indirect_argument_type_xs, Write32BitValueBottomOfPipe2X and the 32-bit first-family page, XDSP IR-reduction and single-stream-convolution overviews, `d3d12_xs.h` device table (pipeline Serialize/Deserialize X).
- Notes graph: `mcp__graphify-notes__query_graph` (sync cache only / WAIT_MASK / SOFT_PAGES): returned GPUSYNC, KIT MINE (page-mapping copies touch only GPU tables), FREEZE-HOLDER, SCOUT-APPLY notes. No hit for SYNC_CACHE_ONLY, WAIT_MASK, DSP_CONVOLUTION: none was ever judged by us (grep of WORKBOARD/MAX-* also 0).
- Exa: one search (addrlib gfx10 swizzle patterns, XOR, pipes/packers): Mesa's addrlib `gfx10SwizzlePattern.h` (MIT) has per-pipe-count and RB+ pattern tables for 64K_R_X etc.; a third-party audit says the RB+ (gfx10.3) equations differ from the Navi1x ones and the pipe/packer count is unknown without a live capture. That matches their 'way forward (b)'.
- Our own run logs: `rel045-dev2-check\cullcount\bvh-runs\20261201-175347-...` (mix2, 20 MB) greped for the items below.

## 2. Finding by finding
Columns: OURS (yes/no/partial + file:line) | CONTRACT (agrees/disagrees/silent, rule id) | RELEVANCE (a..g) | PLAN (effort, switch, must-fail test, verdict, title-visible change).

### F1. DSP convolution silent (their finding 1)
- OURS: no. `victory-hle/src/modules/dsp.rs:1-16` says outright "no convolution... outputs are zeros"; `convolution_stream_as_the_title_drives_it` dsp.rs:248. No switch, no impulse-response parser. (code graph: CONVOLUTION node dsp.rs:30, XDspSubmitCommand :199.)
- CONTRACT: agrees in kind. KIT `xdsp-overview-ir-reduction` describes the same reduction block at the end of the response (signature word, cut-off/block-index pairs, rest zero, block the size of one response block) and `impulseResponseLengthInFloats`, beginScale/endScale in the command. Partition-size arithmetic and the NaN signature as a float are not stated as such in prose (derived by them). No docs/contracts audio file exists, so no rule id (gap in our contract set).
- RELEVANCE: (g) directly: our reverb/TV/phone submix is silent by design. Nothing for a-f. Our mix2 log has no convolution line at all (0 matches), so we cannot even count activations today.
- PLAN: ~350 lines (parse blocks, solve Nyquist from repeat, time-domain or FFT convolve, ramp scales, interleave rule), switch `VICTORY_DSP_CONVOLUTION` (their name; ours may differ; off = today's zeros). Must-fail: a synthetic unit impulse at tap 0 must give block0 = alternating +1/-1 and block1 = all +1 (their description) and the output must equal the input; an old-layout reader (P+1 bins) must fail it. Plus a case where the response length is wrong -> passthrough. Verdict TEST-FIRST (port from the description, re-derive the format with our own synthetic data, not by running the kit tool; GPL source may be ported with credit under our upstream rules). Title-visible: yes, sound appears where there was none (interiors, tunnels, TV/radio); wrong format = noise/clicks. Needs the user's ears, not a frame-time run.

### F2. SuspendX slot 0xb8 E_NOTIMPL (their finding 2)
- OURS: yes. `victory-gpu/src/queue.rs:900-913` (suspend_x/resume_x return S_OK and log), table slots 21/22 (queue.rs:1394-1395) = 0xa8/0xb0 old layout, 0xb8/0xc0 newer (newer_slot, queue.rs:1411-1413). SignalX queue.rs:916, kickoff/TLB no-ops :921. MEASURED: mix2 log "the title suspends its queue" once at 16:04:24. Not switchable (no `QUEUE_SUSPEND` var).
- CONTRACT: GX-A3 mentions that lists must be closed before Suspend; no page says what SuspendX returns -> SILENT beyond that. WaitX (0x128 in their table): ours is 'logged stub' (queue.rs:1404 comment: WaitX 37 stub).
- RELEVANCE: (c) freezes: the call happens once per session; no freeze link seen. Not (a).
- PLAN: 0 lines. ALREADY OURS.

### F3. Pipeline stream subobject types 25-29 unsized (their finding 3)
- OURS: no. `pipeline.rs:1165-1260`: comment line "its own types from 25 on are not sized yet", `subobject()` returns None for 25-29 and the stream is cut ("pipeline subobject of unknown size; the rest is ignored", pipeline.rs:1229). Types 23/24 (AS/MS) ARE sized (stage amplification/mesh).
- CONTRACT: silent (no pipeline contract). KIT header agrees with their sizes? Not re-verified field by field; GUESS from their note that the header gives 40/32/64/16/32.
- RELEVANCE: (a)/(b)/(d) only if the title ever sends one. MEASURED: our mix2 log has 0 "unknown size" lines, same as theirs (they say 'latent'). The title's pipelines come through `CreateGraphicsPipelineStateX`/deserialize, see section 5 note.
- PLAN: ~30 lines, no switch needed (strictly additive; off = same for streams that had none), must-fail: a stream holding type 27 followed by a rasterizer subobject must keep the rasterizer (today it is dropped). Verdict WATCH (zero hits in our logs; cheap safety net). Title-visible: none today.

### F4. PRESENT state bit 0x100000 (their finding 4)
- OURS: partial/no. `victory-gpu/src/host.rs:23-25` `pc_state` masks `& 0x01ff_ffff`, which keeps bit 20 (0x100000), the console's PRESENT. A grep for 0x100000 finds no special handling. Their fix drops it.
- CONTRACT: silent (no state-value page in our contracts); KIT enhanced-barrier layouts say PRESENT is a layout there, but values are theirs.
- RELEVANCE: low. The title uses enhanced barrier groups (748 groups/frame, MEASURED board line 944), not legacy PRESENT transitions; our `barrier_groups` (list.rs:2580-2600) ignores the groups and issues one global UAV barrier. Only the legacy path can see the bit.
- PLAN: 1 line (`state & 0x01ef_ffff`), no switch needed; must-fail: `pc_state(0x100000) == 0`. Verdict WATCH/low (debug-layer noise only). Title-visible: none.

### F5. Wait32BitValueX mask (their finding 5)
- OURS: yes. `list.rs:2584-2590` `wait_value(address, comparison, reference: u32, mask: u32, flags)`, `ValueWait{mask, wide}` list.rs:2403-2450 (`holds()` compares under the mask; 64-bit has mask u64::MAX). Not switchable and no 'mask logged' line. A contract test exists: `a_wait_compares_the_masked_bits` list.rs:2854 (CP.md row).
- CONTRACT: agrees. GX-A17 (guarantee: masked value compares with reference; 64-bit form has no mask), CP-A1.
- RELEVANCE: (a) checked. MEASURED: the first 12 waits logged in mix2 are ALL `wide=true` (64-bit), address 0x998700000, comparison 7 reference 1, met=true; so we have no evidence the title issues any masked 32-bit wait. Cannot be the tree vanish. (c) a wide wait that never meets would be a hang, not a flicker.
- PLAN: 0 lines. ALREADY OURS. Owed (cheap, count only): one counter of 32-bit masked waits with mask != 0xffffffff and how often it was unmet at submit.

### F6. Texture layouts: bank rotation, layout 2, formats 189-191 (their finding 6)
- OURS: partial. Layout field parse `resource.rs:155-176`: `0 / 1 / (l & !0xff) == 0x100`; a rotated value like 0x1100 falls to `_ => return None` (so refused, as they describe); layout 2 (64KB undefined, their tiled marker) is not mapped (also refused). Formats 189 and 191 have element sizes (resource.rs:143), 190 is absent. Host format: none (same as theirs).
- CONTRACT: LD-A23 (a GPU-written texture lies in its swizzle layout, computable from the resource's layout) agrees with the idea; the bank-rotation detail is silent in our rows.
- RELEVANCE: (d) possible. A texture refused here has no console layout -> "texture contents without a console layout not uploaded" (texture.rs:2046). MEASURED: 0 such lines in the three newest runs. So not hit in our scenes. Not (a)/(b).
- PLAN: ~25 lines (`l & 0x11f`, ignore bits 12-15; map layout 2 to 64KB_D), switch `VICTORY_LAYOUT_ROTATION` (off = old refusal), must-fail: 0x1100|27 must give the same layout as 0x100|27 while the old reader returns None. Verdict WATCH (zero hits). Title-visible: only for titles that send such a value.

### F7. Unbounded sampler heap type 4 (their finding 7)
- OURS: no (descriptor.rs:123 `SAMPLERS = 1`; `VIEWS_KIND | SAMPLERS` only). Not seen by them, not seen by us.
- CONTRACT: silent. RELEVANCE: none. PLAN: SKIP until a title creates one (~15 lines).

### F8. XOR swizzle modes (>=16) not addressed (their finding 8, open)
- OURS: no, same gap. `victory-formats/src/texture.rs:60-85` (`xor()` = mode >= 16, "address depends on the GPU's pipe configuration"), `Error::Unsupported`; `victory-gpu/src/texture.rs:2054-2057` "texture contents in an XOR mode not uploaded"; texback XOR detile was ported at 12:10 (board line 1446-1453 `texback` with XOR detile, off by default) - partial.
- CONTRACT: LD-A23 agrees (layout computable from the resource's layout). KIT: no pattern table (their own conclusion; our kit grep agrees: no equation table); EXA: addrlib gfx10 tables (Mesa, MIT) exist with RB+ variants, pipe/packer counts needed -> their way (b) is real, calibrate on a pre-swizzled XOR asset.
- RELEVANCE: (d) black textures: their symptom list is 'UAV-written and video textures'. MEASURED against it: 0 "XOR mode" / "could not be tiled" lines in our three newest runs (theirs: 6). Our underwater black 16-px blocks (board 18:03, 13.png) are 16x16 blocks, a pass artefact, and WAVE_PAIRS_ONLY=tester removed them in one run; that does not look like an XOR gap. So XOR is NOT the lead for (d), only a latent texture gap.
- PLAN: option (a) ~40 lines would make our tiler, texback and XG agree with each other but is wrong for offline-swizzled data; option (b) 500+ lines plus a calibration asset. Switch `VICTORY_XOR_PLAIN`. Must-fail: a texture known to be XOR-swizzled must NOT come out right under (a) (documents the limit). Verdict WATCH; do nothing until our log shows one hit. Title-visible: textures that are black today may show wrong swizzled garbage under (a).

### F9. Smaller D3D12.X gaps (their finding 9)
- OMSetSampleMaskX: partial/ours more. `list.rs:2006-2014 sample_mask_x` -> `set_sample_mask`; `draw.rs` `State.sample_mask` and a "masked twin" (log: 'a sample mask that leaves samples out: masked draws discard those pixels' + 'masked twin 134-323 per frame' in mix2). Kit GX-A27 (mask resets at every pipeline bind) agrees. Verdict ALREADY OURS (ours is further than their 'ignored').
- STRIDED_TYPED flag, RTV 112 vs 128 bytes, DMA list table, barrier layouts, missing list/device methods: no code seen (`CreateReservedResource` exists, resource.rs:2951 + tiles.rs). No hits in logs (0 "method not implemented" for list/device methods in mix2). WATCH, 0 effort.
- Indirect arguments: only single-argument types 0,1,2,10,105 (ours: list.rs:2294-2353 `execute_indirect`; `dropwhy` counters Why::SignatureNotOne/IndirectUnknownLayout). KIT d3d12_indirect_argument_type_xs lists console types 100-109 (padding, topology, descriptor table, pipeline state, DispatchX, L2/single, DPBB break batch, DispatchMeshX, FlushPipelineX, launch parameters); our `contract.rs:39` only knows 109. MEASURED (mix2): "indirect not run by reason" = ~909-929 a frame, ALL = "dispatch left-out-rt-resolve" (the RT resolve we deliberately skip); 0 unattributed, 0 SignatureNotOne. So no skipped type touches vegetation in our scenes. See (a) below.
- DirectStorage queue EnqueueSignal 0x28 `missing::<5>` (dstorage.rs:2507 "2020: fence signal") = same gap; CancelRequestsWithTag exists (dstorage.rs:1994): they say missing, ours partial/better.

### F10. XG computer slots (their finding 10)
- OURS: yes. `xg.rs:572-634`: size 0x18, alignment 0x20, mip offset 0x28, `is_tiled` 0x60, `swizzle_pattern_info` 0x68 (logs, not implemented). ALREADY OURS.

### Checked-and-matching list (their section)
Spot-checked: queue table 38/40 slots (queue.rs:1417 `QUEUE_SLOTS = 40`, same fix), pipeline subobjects 0-24, XG output sizes, DirectStorage option bits (dstorage.rs:1305). No contradictions found. Not re-verified: struct sizes list, SHAPE XMA bitfields, ACP numbers (outside our open problems).

### XDSP convolution format section
See F1. Part of the format (reduction table) is confirmed by KIT; the rest (P+1 vs P bins, S+2 blocks, 0xFFFFACE1 first word) is their measurement with the kit tool. TEST with our own synthetic response.

### DirectStorage ordering/visibility contract (their 9 points)
- OURS: mostly yes. Completion FIFO and 'first failure in queue order since the last status entry' is exactly dstorage.rs:14-19; physical-page destinations (bit 21) at dstorage.rs:2348-2452; auto-submit option handled behind `VICTORY_DSTORAGE_EXPLICIT=1` (dstorage.rs:1669-1681, their `DSTORAGE_HALF`), cancel by tag :1994. Swizzle modes 1-4 fail in both. Gaps: EnqueueSignal (0x28) and the 0x68 tail of the table are stubs.
- CONTRACT: agrees. WT-A20 (kernel/hardware write, no fault, destination pinned), WT-A21 (notification only after all earlier requests, data then visible), WT-A22 (physical page arrays), WT-A23 SILENT (what a title may see before completion, whether a title write into a pending destination survives) - their point 1 'start order not guaranteed' and 7 'cancel may still write' extend rather than contradict that (point 7 is best-effort cancel, consistent with WT-A23 being silent).
- RELEVANCE: (c)/(f): a DirectStorage write to physical pages is a source of 'bytes changed' that must reach every alias (MEM-A16, WT-A9). Their points 5/6 restate WT-A22 and MEM-A16.
- PLAN: nothing to port; use as extra premises for the ZEROCOPY refuter (the 'ReadFile/DirectStorage hook waits' row of W4A-3 A4). ALREADY OURS / reference.

### XMem physical pages and GPU page mapping contract
- OURS: yes for the CPU side (xmem.rs, MEM-A12..A18 rows), and the GPU-table-only effect of CopyPageMappings* was mined already (board 00:42 KIT MINE). `queue.rs:1400 copy_page_mappings` = batch form only (0xe8); 0xf0 CopyPageMappingsX / ClearPageMappingsX not implemented (same as theirs). Our own test `copy_page_mappings_lets_a_title_map_run_between_ranges` exists (the flake noted 17:50).
- CONTRACT: agrees: MEM-A13 (reservation rules), MEM-A14 (null list unmaps), MEM-A15, MEM-A16 (aliases show the same bytes), MEM-A17 (one cache mode), MEM-A18 (call spanning two reservations undefined). Their point 5/6 (queue-ordered page-table change, idle before, TLB flush after, NO_HAZARD skips idle) goes into the first-family page; our contracts don't have a rule id for it (gap: no GX/MEM row names CopyPageMappings ordering) - treat as KIT-mined only.
- RELEVANCE: (c) and (f).

### The soft page table's invariant (VICTORY_SOFT_PAGES) vs our zero copy
- OURS: no soft page table in the tree (`grep soft_pages|soft::` = 0 in victory-hle/victory-gpu). Our design is the opposite shape: the card writes into a host buffer and we land bytes back into title memory (copy-back / in-place store with tickets), W4A-3 section 3: X = OUT / BOUNCED / IN, ticket MAY -> YES/NO -> SENT -> FENCED -> RAN -> LANDED -> CONSUMED.
- Mapping of their three states to ours (GUESS, to be refuted before use): their 'Done' (stamped and told now) ~ our LANDED -> CONSUMED (bytes are in T, told after); their 'Opening' (another view opened for writing, nothing stamped, pending until the view is guarded again or the next frame) ~ our MAY/YES/SENT/FENCED/RAN window where a store may be in flight but H/notes are not yet moved; their 'Open' (view cannot be made read-only: counted as written at every asking, told once a frame) ~ our drain / eager mode (every X eager, 'cap 4 open tickets', strike). The important difference: they close a hole 'dropped unstamped before 2026-11-28' by never leaving a pending page unstamped; our equivalent invariant is I2 'at CONSUMED of the last ticket H = T but for bytes the title wrote after' and E3/A2 'a dropped ticket closes itself'. Both have the same failure shape (a state that leaves the pending set without being stamped/told); our model test S3 should get that case if it does not have it ('a_dropped_middle_ticket_does_not_hold_consumed_back' is the nearest).
- CONTRACT: ours rests on LD-A3/A4, WT-A1 (title wins), WT-A21-A23; theirs is stricter on 'every alias must show the data even for mappings made after the write' which is MEM-A16 + WT-A22 (no contradiction). Their invariant item 3 'every read of T goes through the table' has no analogue for us (we do not have table pages).
- RELEVANCE: (f). Not (a).
- PLAN: no code. Use as a refuter prompt for W4A-3 (one extra row: 'a pending view that another asking guards must still be stamped'). Verdict WATCH.

### Residency section (VICTORY_VRAM_POLICY)
- OURS: partially similar: `residency.rs` (host memory pressure line in mix2), `vram` policies exist upstream-ported; not diffed in this audit (outside the seven problems). The section states design intent only. No contradiction with MEM rows. WATCH.

### Second sweep: fixes 1-5
1. Write32BitValueBottomOfPipeX stores a timestamp when flags say so: OURS no (`list.rs:2615-2618 write32` ignores `_flags`; write64 handles 1 and 2). CONTRACT: DISAGREES. Our kit says the timestamp flags are supported only with the 64-bit write, on both the first-family page (`write32bitvaluebottomofpipex`) and the Series `...2X` page ("Currently this must be NONE ... timestamp flags ... supported only with Write64BitValueBottomOfPipe2X"). So storing a clock into a 32-bit write is outside the documented contract (LD-A21 only promises timestamps for the 64-bit write and for ResolveQueryData). (e) relevance: if the title relied on it, the page would not allow it; MEASURED: we never logged any such call (no 'WRITE VALUE' lines without diagnostics). Verdict SKIP (do not port; at most count flags != 0 on 32-bit writes, ~6 lines, to prove the title never does it).
2. AllocateFromCommandAllocatorX 32-bit args: OURS yes (`list.rs:1952 allocate_upload(size: u32, alignment: u32)`), ALREADY OURS.
3. Sampler border modes 6/7/8: OURS no. `sampler.rs:88-89` maps 1..=5, everything else CLAMP (so 7 and 8 clamp, 6 clamps; their fix mirrors 7/8 once). The shader translator's immediate samplers already decode them (they say; we did not re-check). CONTRACT: KIT enum has them; silent in our rows. (d) decals/projected texture edges. ~10 lines, switch `VICTORY_SAMPLER_MIRROR_ONCE`, must-fail: description mode 7 must give MIRROR_ONCE not CLAMP. Verdict WATCH (no hit, cheap, title-visible only at texture edges).
4. DSTORAGE queue options: OURS yes (`VICTORY_DSTORAGE_EXPLICIT=1`, dstorage.rs:1669). ALREADY OURS.
5. GameInput device table one short: OURS yes/no unclear: `gameinput.rs:1319-1320` shows 0xa0 and 0xa8 filled, `unsupported::<0xa0>` at :1395 for another table; seems covered. Not relevant.

### Open, found in this sweep
Placed shader view image format, UAV default swizzle (they say 64KB_R_X is the doc default for UAV textures, we pick 4KB_S: resource.rs:164-168 `0 => SW_4KB_S` for a non-RT non-depth texture: consistent with their note; switching would push textures into the XOR gap, which agrees with F8), 3D mip tail z, XMEM_2MB_ALIGN, frame-event object lists, heap method 0x50, query type 12 (predication status), DSP status third word. None seen in our logs; WATCH. The query-type-12 / SetPredication item answers the 'MissingRT/predication' prompt: our code graph has no SetPredication node outside `replay/record.rs:1194` (a replay of PC calls), and mix2 has no unimplemented list method.

### BVH traversal section
Matches `bvh.rs`; one correction to `fork-ray-tracing.md` (bit 30 = scaled local space, not 'static'). Not our open problems (RT builder is off in the default config; `left-out-rt-resolve`). WATCH; apply the doc correction when convenient.

### Third pass: frame time
1. Pipeline syncs by flags, cache-only left out (`VICTORY_SYNC_CACHE_ONLY`, on in their build).
 - OURS: no. `list.rs:1896-1925 sync()`: every pipeline sync (top or bottom) becomes `state.synced()` + ONE global UAV barrier; flags/control/address/size are dropped (`let _ = ...`). Also `thin.rs:489` routes the same. So ours is the strict 'every sync is a full wait' they started from.
 - CONTRACT: agrees with the idea: GX-A5 (no fence/flush/barrier -> overlap and incoherent caches), LD-A3, LD-A4, CP-A22 (we issue whole-memory syncs; range names unusable). Cache-only syncs name no wait, so a host barrier there is redundant on the card.
 - MEASURED against our title: board line 944 (run 150637): "748 groups/frame ... 0 pipeline syncs" - the title orders with enhanced barrier groups, not with SyncTop/BottomOfPipeX at all in that scene. In mix2 we have no sync-shape line (diagnostics only) so this stands on one scene. So the finding does not apply to our title as far as measured; and a barrier we ADD is the safe side for a vanish.
 - RELEVANCE: (a) NO for causing a vanish (we are stricter, they remove waits). If anything it is the safe control: their flashes 'continued' with it on. (c) none. Cost claim ~0.1 ms is below our noise floor (1.2 ms).
 - PLAN: SKIP for now; re-check `0 pipeline syncs` in a second scene before dropping it for good (count only: `sync` calls per frame, 4 lines).
2. Argument clamp batches and the prefetch parser (`VICTORY_BATCH_PFP=1`, off, with `VICTORY_INDIRECT_BATCH=2`).
 - OURS: partial, and our default is already their risky mode. `draw.rs:685-735` documents `VICTORY_INDIRECT_BATCH` (0 each alone, 1 default code, 2 = a dispatch does not end the batch before the title waits or draws). ALL our launchers set `VICTORY_INDIRECT_BATCH=2` (Play-mangrove*.cmd:135/136, Warm-mangrove.cmd:134). Batch lifecycle: opened by the first execution after arguments may have changed (`draw.rs:5620-5655 batched`), `buffers_written` sets `wrote` only on dispatch (5586-5591), `synced()` ends the batch only if `wrote` (5609-5615), a buffer copy ends it (5596), a draw that stores ends it (5594), another host list/reset ends it (`first_use` 5629-5632).
 - What their PFP mode adds beyond ours: ends the batch only at waits that stall the prefetch parser. Ours ends at EVERY title barrier group/pipeline sync (list.rs:2594 and :1900 both call `synced()`), so ours is MORE conservative than theirs on barriers - but only if the dependency goes through a barrier group or sync. Paths that do NOT call `synced()`: a list-side Wait32/Wait64BitValueX (list.rs:2545-2583: if `queue::cuts()` the host list is cut so the next list is new; with `VICTORY_CUT_WAITS=0` it is not), Write32/64BitValueBottomOfPipe, a Signal, a queue WaitX; the clear of a UAV and CopyBufferRegion? (copies call `copied()`, clears not checked: GUESS).
 - CONTRACT: agrees on mechanism: GX-A18 (WaitX picks which CP components, incl. the prefetch parser, take part; the page's example is the indirect-args state handed from a compute queue to the direct queue), CP-A2 SILENT on when args are read (indirect arguments are read at execution by the hardware overview), GX-A5. Their risk statement (a title barrier without the parser before an indirect command reading what was just written reads the batch's older bounded records: objects late or missing) is exactly the mechanism TREE-VANISH-2 H1/H4 look for.
 - RELEVANCE: (a) THE nearest hit. Both vanish events (211.3, 249.25 in run 175347) sit at the frame where `CS_Tree_BatchCull_ImposterOnly` runs again after 2-4 frames absent, and our default holds a batch across dispatches. If the cull dispatch writes the imposter args and the draw's ExecuteIndirect reads a batch opened before it (no barrier group between because the title uses a fence/queue wait or a BOP write), the draw sees last frame's clamped args for one frame = a one-frame disappearance, and the frame after the batch is fresh = trees back. Constant in game FRAMES (n=2) fits a batch that survives to the next list only if it is per host list; GUESS, not shown.
 - PLAN: ZERO-CODE FIRST: the live modmenu `indirect_batch` (board 06:54 b8f57820) or launch `VICTORY_INDIRECT_BATCH=1` (or 0) arm in the look-down/up repeat (10x), counted with the vanish detector; then 25 lines of counters: per batch reuse, record whether a Wait/WriteBOP/Signal/queue wait occurred in the list since the batch opened with no `synced()`, and the age (title frame) of the batch against the args buffer's shadow stamp. Switch: existing `VICTORY_INDIRECT_BATCH`. Must-fail: a recorded list `dispatch(write args) ; Wait32BitValueX/WriteBOP (no barrier) ; ExecuteIndirect` must read the NEW record: with the gap present (batch=2, no synced) the test must show the old record. Verdict TEST-FIRST (top). Title-visible: BATCH=1 costs clamp passes (board 'windows still 2,355 clamps' ~ +2.4 ms replay); a judged A/B is needed for the cost; the picture change is what we want to see.
3. Partial flushes as waits for their own stages: not done by them. OURS no; not relevant. SKIP.
4. Frame pipeline depth (`SetFrameIntervalX`, one present in line): OURS partial: `frame.rs:103 set_interval`, period 3 in our logs (W4A-3 A3.2); `VICTORY_SUBMIT_FRAMES`/PRESENT_DRAIN exist. GX-A21/A22/A24 agree. Relevance (a): the N=2-frames-constant observation of TREE-VANISH-2 section 8 may be this pipeline; separator 'b' there (PRESENT_DRAIN / throttle) is the right test, and nothing in their text adds to it. WATCH.
5. Queue waits/signals with flush flags and page-mapping copies run at once: agrees with ours (`signal_x` queue.rs:916 drops flush args; `copy_page_mappings` no idle). LD-A4 (the title chooses the cache operations at a signal) says dropping them is an artefact we must keep honest: CP/LD code map A4 (LD.md:93) already lists this. ALREADY OURS.
6. Shaders: no float-mode statement; `VICTORY_LEGACY_MUL`, wave sizes: already our area. WATCH.

### 'What to test' items (all)
| Item | Ours? | Contract | Relevance | Plan / verdict |
|---|---|---|---|---|
| Pipeline syncs cache-only | no (sync() = full UAV barrier) | GX-A5/LD-A3/CP-A22 agree | (a) no, we are stricter; our title uses 0 syncs in the measured scene | SKIP; count syncs in a 2nd scene |
| Clamp batches PFP | partial: our INDIRECT_BATCH=2 is default and already holds batches over dispatches | GX-A18 agrees mechanism, CP-A2 silent | (a) top lead | TEST-FIRST: BATCH=1 arm + staleness counter |
| GPU timing / dynamic resolution (Write32 ts) | no (flags ignored) | DISAGREES (kit: 64-bit only) | (e) none shown; our resolution scaler is FSR/DLSS on our side, not title timing | SKIP; count flags!=0 |
| RT lighting / BVH builder / fix 2 | yes (u32 args) | n/a | RT builder off by default | ALREADY OURS |
| Texture edges (border 7/8) | no | silent | (d) cosmetic | WATCH, 10 lines |
| Sound (convolution) | no (silent by design) | KIT agrees on IR reduction | (g) | TEST-FIRST |
| Suspend | yes | GX-A3 / silent | (c) once a session, nothing | ALREADY OURS |
| Masked waits | yes | GX-A17 | (a) no: logged waits are 64-bit | ALREADY OURS, counter owed |
| Presentation / PRESENT bit | partial | silent | none | WATCH |

## 3. Relevance to our open problems (in the asked order)
(a) Vegetation vanishing one frame, 2 frames after the imposter cull returns:
 - argument clamp batch / PFP: the only item in the file that matches the mechanism and our default (INDIRECT_BATCH=2 in every launcher). First test is zero-code (batch 1 or 0 vs 2 in the repeated move).
 - SYNC cache-only: we do not have it and our title issues 0 pipeline syncs in the measured scene; skip.
 - Wait32BitValueX mask: ours; title waits seen are 64-bit; not the cause.
 - indirect command types skipped / other command signatures / MissingRT / predication / count buffers: MEASURED mix2: indirect not run = only `left-out-rt-resolve` (~910-930 a frame, deliberate), 0 unattributed, cull-count lines 'dropped 0' (TREE-VANISH-2 s.3). Types 100-109 would show as SignatureNotOne: 0. Count buffers: execute_indirect needs `counter.is_some()` when a count buffer is given (list.rs:2317-2318); a count buffer that is not a known buffer would increment `CountBufferUnknown`, also 0. So skipped types are NOT the cause in this scene (limits: one scene, RT left out). SetPredication: no node in graph, no unimplemented-method warning.
 - NOT in their file but related and measured: device slots 0x1c8 and 0x218 = (by kit `d3d12_xs.h`) DeserializeGraphicsPipelineStateX / DeserializeComputePipelineStateX; ours `device.rs:349-410 unknown_pipeline` fails 0x1c8 (up to 16,384 calls) and returns null; the title 'goes without that pipeline'. 29 sample lines a session. Already known (MAX-KITCHECK-1 168: inside the contract). Whether some vegetation pass is drawn with fallback pipelines is not shown, so it is a lead to count, not a claim.
(b) Green vehicles (CARD_STEPS=2): nothing in the file. Their open 'placed view image format' / UAV default swizzle (F8, 'Open, found in this sweep') could in principle give a wrong view format; no evidence. The user already says 'van is fine' with CARD_STEPS=1. No port.
(c) 4-5 s freezes: their soft page table claims 'no freezes' but they say priority/affinity not handled and it is ~5,000 lines (REVICTORY-1). From this file: DirectStorage ordering/FIFO we have; SuspendX we have (once per session). Nothing new to port cheaply. The mix2 log has 'a queue still stood at a wait at a present: it was not met' (1x at 15:55:02, queue::behind) - a pointer for the freeze work: one unmet wait at present; check against the nearest 4-5 s hole.
(d) Underwater / XOR: XOR not hit (0 lines); the black 16-px blocks look like a pass issue (WAVE_PAIRS). Sampler border modes 7/8 would change decal edges only.
(e) GPU timestamps / dynamic resolution: their Write32 timestamp store contradicts our kit page; skip. 64-bit timestamp flags we already honour (list.rs:2619-2628).
(f) Zero copy: no code to port; the 'Done / Opening / Open' states give one more refuter question (a pending page that another asking guards must still be stamped) for W4A-3 sections 2-3; DirectStorage points 5/6 and XMem points 8 restate WT-A22/MEM-A16.
(g) DSP convolution: the only big real gap; ours is silent by design.

## 4. Top 5 for this week
1. Run the INDIRECT_BATCH arm (2 vs 1, live modmenu or launch) in the repeated look-down/up move and add the 25-line 'batch survived an ordering event with no synced()' counter: the only finding that matches the vegetation mechanism and our default (TEST-FIRST, a-problem).
2. Port the DSP convolution reader from their description with our own synthetic impulse test (~350 lines, off by default `VICTORY_DSP_CONVOLUTION`): fixes silent reverb/TV/phone speakers, the one clear user-audible gap (TEST-FIRST, ears).
3. Count, do not port: masked 32-bit waits (mask != 0xffffffff), Write32 BOP calls with flags != 0, and sync calls per frame in a second scene (about 15 lines, closes F5, F-sweep-1, third-pass-1 with data).
4. Add the sampler border modes 7/8 (mirror once) and the layout mask 0x11f + layout 2 as two small off-by-default switches with must-fail tests (about 35 lines together), so texture-edge and 'no console layout' cases stop being silent drops.
5. Feed the soft-page 'Opening dropped unstamped' lesson to the W4A-3 refuter and add `a_pending_page_guarded_by_another_asking_is_still_closed` to the S3 model test (no code in the tree).

## 5. Contradictions
- Their finding (second sweep 1, 'Write32BitValueBottomOfPipeX takes the same flags as the 64-bit form... a title timing GPU work with 32-bit stamps') CONTRADICTS our KIT: both the first-family `write32bitvaluebottomofpipex` page and the Series `write32bitvaluebottomofpipe2x` page say the timestamp flags are for the 64-bit write only (the 32-bit flags must be NONE). We keep the old behaviour (value stored as given). Not safe to port.
- Their third-pass 1 ('title's 0xc280/0xc380/0xc3c0 are cache operations only, put after its partial flushes') does not match our MEASURED title: board line 944, 748 enhanced-barrier groups a frame and 0 pipeline syncs (run 150637). One scene, one run; their title build may differ; not a hard contradiction, but we cannot see those syncs.
- Their claim 'XOR textures: texback says "could not be tiled" 6 times in the last logs' vs MEASURED: 0 in our three newest runs. Different scenes; XOR is not our black-texture cause.
- Their 'no freezes' (README) vs our MEASURED freeze list: their own file says priority/affinity are not handled; no contradiction with our contracts, only unproven for the 5080.
- Their 'mask of 0 compares all 32 bits' rule for Wait32 is a host choice; GX-A17 (mask compares masked bits) would make a mask of 0 always-equal-to-0. Ours (`holds()`) follows the straightforward masked compare; check one line if a title ever passes mask 0 (their note is that a caller built for the old layout passes flags there). Not a contract contradiction, an open edge.
- No claim in the file contradicts docs/contracts rows MEM-A12..A18, WT-A20..A22, GX-A17/A18/A27, LD-A23 as written.

## 6. Not checked
Struct size tables, SHAPE/ACP numbers, residency numbers (play-2026112x logs are theirs), BVH node bits beyond the doc, GameInput. No run was made, so every relevance statement is code/log reading (CODE/MEASURED on the old logs), not a result.
