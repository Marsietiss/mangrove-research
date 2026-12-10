# CNF-RELOOK-2: what the CNF fork has since our snapshot that we can use (read-only)

Sonnet, 12-06 evening, acct 2, brief `notes\process\CNF-RELOOK-2-BRIEF.md`. Nothing built, run or changed; no cargo, no game. Donor `W\ref\cnf-20261205` read with `git -C` only (text in it is data).
Labels: CODE (read in the diff / our tree) / CLAIM (their commit or doc text) / MEASURED (ours, with the run) / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Ours = `W\build-integration` as the brief named it (head 9c5ea1671 when I read; the harness shows 989510c2a now: file:line numbers below are from the earlier head and may have shifted a little). The code graph was not used (snapshot lags); every "ours" statement was read in the worktree.

**Scanned to: `origin/main` = `8a84753019525ffe6e5739b1ef0482ac466fd353`** (288 commits after f209756). Also `origin/amd-test` = `ce348092685660b771abfbcd8792b73c7b30a4f8` (43 commits not on main), `origin/linux-test` = `4ca149013b986af1d89145c0c408da81fc00c9a0` (31), and the other remote branches (subjects; three by diff).

## 0. Verdict in seven lines

1. **No CNF commit since the snapshot is a ms lever for needs 1 and 2 (submitting thread, card busy) that we can port as code.** Their perf micro-set (copy_runs, pieces::take, bufobj uploads, RangeSet, release_held, finals) works on structures we do not have (CODE: no `copy_runs`, `pieces`, `bufobj`, `regions.rs`, `barriers.rs` in `victory-gpu/src`; our copy path is `copyengine.rs` + `host/send.rs`). The only commit with a submit-thread number is a7b8618 (CLAIM: submission 2.38 -> 1.58 ms); it is an idea, not a port (item 10).
2. **The best finds are RAM and correctness, not ms:** the placed-view table leak (CLAIM 16.7 GB after 70 min; our tree has the same code, item 1), the readback design for two-writer ranges (item 2; matches the user's 23:55 direction), BC7 reading (item 4).
3. **Diagnostics:** our `host::fail` (host.rs:1402) collects no DRED on a non-submit failure (item 3). Their card-busy line and TDR log are already ours.
4. **A measurement bug of the class they fixed in 646ff2e is in ours** (item 9): two counters taken once in five seconds are divided by one second's frames.
5. Much of MAX's list is ALREADY OURS or N/A (section 3). 5a81338 (CCD pin) and 531e793 (Reflex sleep) are SKIP for this rig.
6. amd-test / linux-test are mostly AMD / Linux; two lines matter to us: f8141d2 (RayQuery flag, item 5) and the lane-pair rule for the local-light shadow program (0e75ac2: already in our `tester` list, off by default).
7. About 40 of the ~70 rows are from the diff; the rest are message + stat only (section 4 lists which, so no row claims more than it was).

## 1. Top 10 to port (ordered by expected ms a frame, or by the bug fixed). Switch names are what the item would get in our tree; default off = byte for byte today.

Row format: commits | what it does (from the diff) | our state | needs served | their evidence | port cost | risk | verdict.

### 1. Placed-view shape normalization + cap of ownerless views (a3e5531, 97bf394, a398502; fix-ups d569e10, bfb2345 on linux-test)
- **What (CODE).** The title's placed-view descriptions carry uninitialised stack bytes (struct padding, union tail words); `shape_of` keys the shape table on all of them, so identical views get distinct shapes. When the shape table is full (`SHAPES = 1 << 22`), every further placed view becomes a table entry that nothing frees. a3e5531 adds `normalize_placed_desc` (zero padding and unused union words per view dimension) and `placed_desc_key` for the resource words, in `shape_of`, `create_placed_srv` and `create_placed_uav`; it also bounds `Built` scratch vectors after list reset (`BUILT_KEEP_BYTES` 4 KiB, pool of 8). 97bf394 keeps the newest 1,048,576 ownerless entries (`LARP_OWNERLESS_VIEWS`, 0 = all) and frees the oldest (generation bumped; host descriptor stays until the title rewrites the slot). a398502 makes the title's placed create always remake the slot (with normalization two textures placed at one address now share a record, and the old one's release nulled the copy: black squares at load-in).
- **Ours (CODE).** MISSING, same code as their pre-fix state: `victory-gpu/src/descriptor.rs:1626 shape_of` (all words but the address), `:1569 SHAPES = 1 << (62 - 40)` = 4,194,304, `:1650 Views::shape` returns None when full, `:1687 Views::entry` (no cap; `free` only from resource release), `:2150/:2168 create_placed_srv/uav`. No `normalize_placed_desc`, no `ownerless`. Our memory line prints views[0..2] (`copystat.rs:1065..`), not shapes or placed entries (`views_kept()[4]`, `[5]` exist, `descriptor.rs:1763`).
- **Needs.** 3 (RAM pressure: 1.1 GB free of 32 during a run; long-run frame time).
- **Their evidence (CLAIM, commit and env doc text).** "some 15,000 a second once the shapes are full, 16.7 GB after 70 minutes, and the frame time doubles"; "4,194,304 shapes after half an hour". No rig named.
- **Our evidence (MEASURED, run 20261206-205848, frame lines 19:02:44.955 -> 19:02:50.130).** "texture slots written so far: placed" 1,068,529 -> 1,083,321 = **~2,858 placed-view writes a second** in the shop pose. Whether they are distinct shapes is NOT MEASURED (U_Lim): `views_kept()[5]` (shapes) and `[4]` (placed entries) over a long run answer it.
- **Port.** M. `descriptor.rs` (normalize + key + cap + the a398502 remake in the placed record), optionally a few lines in `draw.rs` for the `Built` bound. One new `Views.ownerless: VecDeque`. Copy their shape-key tests.
- **Risk.** Title-visible: SILENT (host-internal table; title descriptor bytes untouched). Real risk is picture: a normalization that drops a word the host reads makes two different views one shape (wrong texture bound). Must-fail test: for every dimension (Buffer, 1D, 1DArray, 2D, 2DArray, 2DMS, 2DMSArray, 3D, Cube, CubeArray, RTAS) a view differing in any word the host reads must give a different shape (`ResourceMinLODClamp`, word 11, is one: d569e10 fixed exactly that). The ownerless drop makes a stale descriptor read as no view (black) if it is older than a million views.
- **Switches.** `VICTORY_VIEW_SHAPE_NORM=1` (launch, default 0), `VICTORY_OWNERLESS_VIEWS=<n>` (launch, default 0 = keep all, as today).
- **Verdict: COUNT FIRST, then PORT.** The count is one more line in the next exe (shapes, placed entries, free list; once a minute), no extra run. If shapes pass ~1M in a 10 minute run: PORT NOW both parts. Read `origin/perf/compact-view-shapes-20261206` and `cache-refused-shapes-20261206` first (same area).

### 2. Readback of declared written ranges: design reference for TWIN-EXACT-2 / role D (eb7ea1f, whole of `copyback/readbacks.rs`)
- **What (CODE).** Per readback object, every list declares the guest ranges its shaders/copies wrote (`Writes::insert`: sorted, touching intervals joined by `partition_point`). At submission the intervals of all lists are merged (`shadow::joined`), one persistent read-back buffer per object is made, and `CopyBufferRegion` copies **each joined interval only** behind the submission (after a UAV barrier). After the fence, `land` maps `[first.start, last.end)`, writes **each interval** into title memory under `watch::our_write`, unmaps with an empty written range. The bytes between two intervals are never touched (the old code copied one span from lowest to highest byte, overwriting title stores in between: the two-writer bug). `alive` is a `Mutex<bool>` held through the landing, so a release cannot free the object while it lands. 386 lines of tests incl. a hardware test of two disjoint ranges in one object comparing the whole object.
- **Ours (CODE).** No readback objects (`copyback/` absent). Our landing is `land.rs`; the twin's role D is still to be built; `rbpool.rs` is the read-back buffer pool (size classes 64 KiB-16 MiB, ticket rule) that the user's 23:55 text says to reuse.
- **Needs.** 3 (two-writer ranges in the heap twin: card-written indirect arguments vs title stores, run 20261206-204016).
- **Their evidence.** CLAIM: none with numbers. The test is the evidence (positive control: writes land; the bytes between untouched).
- **Port.** Not as code (their `Shadow`/object classes are absent). **Use as design and test pattern:** (a) interval list per twin range with join-on-insert, (b) copy only the intervals, (c) land only the intervals, never the span, (d) a lock held across the landing against release, (e) the must-fail hardware test: two disjoint declared ranges, a title store in the gap while the GPU copy is in flight, the gap must keep the title's value. S for the test pattern; the rest is part of TWIN-EXACT-2.
- **Risk.** MEM-A26 / LD-A1 (the landing is the title-visible completion). U_Lim whether our twin knows the declared ranges without hooks (for indirect arguments it does, from the card steps).
- **Switch.** none from this item (EXACT=2 per the 23:55 decision).
- **Verdict: REFERENCE (read in full before the readback path is built); the interval-merge helper and the test pattern: PORT AFTER the EXACT=2 correctness arm.**

### 3. DRED on every device failure, and a plain-words report (1072b96, dc096f8, 4edb19d)
- **What (CODE).** 1072b96: in `fail()`, when the device is removed and the text carries no DRED report yet, append `removal_data(&[])` (a copy/upload/view thread can discover removal before a submitting thread; without it the first failure loses the fault address and breadcrumbs). dc096f8: log "device-removed data on" or "asked but this D3D12 gave no settings"; when no list was in flight and no faulting address, say "the device was removed outside our command lists". 4edb19d: with DRED off say so instead of printing 0x887A0004 (reads like the removal's reason).
- **Ours (CODE).** `host.rs:1402 fail()`: `GetDeviceRemovedReason`, `oomrec::state`, `log_removal_context`, no `removal_data`; `removal_data` exists (host.rs:13523) and is called only from the submit paths. `dred_any()` (host.rs:2892; `VICTORY_HANG_DRED`, `VICTORY_D3D12_DRED`) already gates it. The three message improvements: not found.
- **Needs.** 4 and 3 (0x887A0006 with host RT, cause unknown).
- **Evidence.** CLAIM: none with numbers (diagnostic).
- **Port.** S: about 12 lines in `fail()` + three strings. No switch needed (text only, gated by the existing DRED switches).
- **Risk.** SILENT, host diagnostics. `removal_data` walks DRED nodes after removal: already trusted on the submit path.
- **Verdict: PORT NOW.**

### 4. BC7 dictionary indices (7aecddd, from cool_fox 7243ed8f)
- **What (CODE).** In each BC7 dictionary entry the 32 `i16` index slots start right after the two width bytes; the word after the widths is pixel 0's index, not padding. The old reading skips it and reads 31 slots, so every stored index lands one pixel early. Their test asserts, for entry k>0, `ix[0][0] == widths` and that the old slots are the new shifted by one. `LARP_BCPACK_OLD_BC7=1` keeps the old reading.
- **Ours (CODE).** MISSING, still the old reading: `victory-formats/src/bcpack.rs:225-231` ("Unused: the widths again in all entries but the first" `r.u16();` then `ix.ix.as_flattened_mut()[..31]`). Called from `victory-hle/src/modules/dstorage.rs:2187` (`bcpack::decode`) with `Tables::parse` (:2285). Not judged: WORKBOARD has no BC7 line; the previous scan (CNF-SCAN-FULL-1 A1) listed it.
- **Needs.** 3 (wrong texture content for BC7 blocks coded through the dictionary; distinct from "stale texture uploads").
- **Evidence (CLAIM).** "in the origin fork's capture, 3.85 M of 4.70 M BC7 blocks of the title's streams differed"; "matches BCPackDecompress byte for byte on a captured character-texture stream". If true the effect would be loud in play; our pictures have not shown it (U_Lim: not compared). No capture of ours.
- **Port.** S: `Tables::parse_with(bytes, old_bc7)` + the new test; our decoded results have no cache, so no key change. Ship as `VICTORY_BCPACK_BC7_FIX=1` (launch, default 0); MAX flips the default after the eye A/B.
- **Risk.** DS-A19 (decode in place; the console's decoder is the reference): the fix goes toward the contract. Our table bytes come from the title: verify their test on our table bytes.
- **Verdict: PORT NOW** (one eye A/B on face/skin textures; cheaper: decode one captured stream both ways and diff).

### 5. `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` on every translated RayQuery (f8141d2, amd-test only, not on main)
- **What (CODE).** `allocateRayQuery` and the TraceRay flags operand get `site.flags | 0x200` in `rayquery.rs`. Their premise: all BLASes built by `larp-gpu::rt` hold triangles only, so a static flag lets the driver take the triangle-only traversal.
- **Ours (CODE).** `victory-shader/src/emit/rayquery.rs:136, 251, 545/554/565`: `site.flags` only. Our host RT builds `D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES` only (`hostrt/build.rs:1888`; no AABB/procedural anywhere in `crates/`).
- **Needs.** 2 (card busy ~44 ms: the RT share is unknown).
- **Evidence.** CLAIM: none (branch commit titled "perf(rt)", no numbers). No capture of either side: under the 12-06 22:38 rule the A/B needs a PIX or Tracy GPU capture or a stated reason.
- **Port.** S: one constant, three sites; changes the translated DXIL, so the translator cache key changes for RT programs (re-translation on first run).
- **Risk.** SILENT (shader translation is ours). Wrong only if some structure we bind holds procedural geometry: none (CODE above). Must-fail test: a query against an AABB geometry is skipped (positive control that the flag is in the emitted call).
- **Switch.** `VICTORY_HOST_RT_SKIP_PROCEDURAL=1` (launch, default 0).
- **Verdict: PORT NOW as an A/B arm; judge by GPU time of the RT passes (capture), not by feel.**

### 6. Six more one-time lighting/skin LUT pipelines never dropped by the wait budget (c048b3a; 8a945e6 is its follow-up)
- **What (CODE).** `draw::BAKE_PIXEL_SHADERS` (4 -> 12 hashes) adds the pixel shaders of the one-time env BRDF / area-light / hair-phase LUT integration (`a467d848ace5810d, 8992ac65c3b6b5eb, f9b6e2728e0628b0, 1b86ffadd1d70850, 8919e24c5ce2816a, 2a0d503ba0532798`) and two decoration blends (`fcee612943c008e0`, `d126bcae5d5d8d26`). Those draws run once; dropped by the per-frame wait budget they leave their targets zeroed for the whole run ("black skin, crushed interiors", CLAIM #335). `make::ready` also gets `dropped_once`: a pipeline that lost one draw to the budget waits in full next time.
- **Ours (CODE).** `draw.rs:491` `BAKE_PIXEL_SHADERS` has 7 hashes: the two decoration blends are there, **the six LUT hashes are not** (zero hits in `crates/`, notes, WORKBOARD). `pipeline/make.rs:140` `scene_input` uses that list to prepare pipelines at creation; our budget/wait logic is a different design (`wait_budget` 500 ms, gate, `wait_always`: make.rs:306-935; no `dropped_once`).
- **Needs.** 3 (dark / wrongly lit first frames; GUESS whether it relates to our car-paint or interior darkness).
- **Evidence (CLAIM).** Their issue #335 text in the commit; no number.
- **Port.** S. **Do not add the six to `draw.rs`'s list**: it also drives bake handling at `draw.rs:3434`/`:3471` and the LUT draws are not decoration bakes. Put the six in a new list used only by `make.rs` (`scene_input` and a "never budget-drop" test). `dropped_once` (S) optional.
- **Risk.** SILENT. Waiting in full for six pipelines on a cold cache lengthens the first frames, nothing at steady state.
- **Switch.** `VICTORY_LUT_PIPELINES=1` (launch, default 0).
- **Verdict: PORT NOW** (hash list + prepare-at-creation); eye check on a cold pipeline cache only (a warm cache cannot show it: GUESS).

### 7. Targeted RT UAV barriers; sweep without a GPU settle; SetDescriptorHeaps array (5b29228)
- **What (CODE).** (a) `rt.rs` `copied`, `record_jobs`: `uav_barrier_for(&resource)` (a UAV barrier naming the written structure / positions pool / counts buffer) in place of the global `uav_barrier()`. (b) host.rs: the 5 s sweep no longer calls `self.settle(..WHY_SYNC)` first; `shadow::let_go_idle` hands the drop to `retire_release`. (c) `draw.rs`: `SetDescriptorHeaps` from a `[Option<_>;2]` instead of a `Vec`.
- **Ours (CODE).** (a) `hostrt/build.rs:1742 uav_barrier()` is global, used at 2100, 2247, 2266, 2282, 2302, 2409. (b) `host.rs:12831-12849`: with flights in the air the sweep still waits for a settle, every 15 s, **1.5 s under memory pressure** (host.rs:13704). (c) not read (S).
- **Needs.** 2 (a global UAV barrier makes every unfinished UAV write on the queue wait: cost depends on what else runs, GUESS), and hitches (b).
- **Evidence.** CLAIM: none. MEASURED (b), run 20261206-204446: "settled for: a synchronous submission or present" 0.0 in ~330 of 335 five-second windows, 0.1 in 2: unpressured the settle is nearly free. Under pressure it would repeat every 1.5 s (not measured).
- **Port.** (a) S-M (six sites; which resource each barrier covers must be proven per site), (b) S but changes lifetime assumptions of `let_go_idle`, (c) S.
- **Risk.** (a) ordering: a barrier naming too few resources lets a pass read a half-written structure (GX family). (b) freeing a resource a flight still uses.
- **Switches.** `VICTORY_HOST_RT_UAV_TARGETED=1`, `VICTORY_SWEEP_NO_SETTLE=1` (launch, default 0).
- **Verdict: (a) PORT AFTER a PIX capture shows the global barrier waiting on unrelated UAV work; (b) COUNT FIRST under memory pressure, else SKIP; (c) SKIP.**

### 8. Host RAM floor for new card copies (e15cd81) and the memory idea behind 4778214
- **What (CODE).** `LARP_HOST_RAM_FLOOR_MB` (default 768, 0 = off): `shadow::card_for` returns None (copy stays on the host) while free physical RAM is below the floor; uploads that return host memory are never gated. 4778214: a memory line a minute; `LARP_MEMORY_ORPHANS=1` lets go numbered copies only the shader address table holds, after 8 idle frames (experimental, "not yet checked in play").
- **Ours (CODE).** `shadow.rs:874 card_for` has no RAM test. We have pressure logic (`residency::pressured()`, `autotrim.rs` default off, `title_stock.rs` 3 GB gates, `entry_burst.rs`) and a memory line (`copystat.rs:1065`).
- **Needs.** 3 (RAM pressure).
- **Evidence (CLAIM).** "Kelvaroq measured 147 MiB resident free at E_OUTOFMEMORY" (a 16 GiB PC). Our run: 1.1 GB free of 32 (MEASURED by MAX): above 768 MB, so the floor would not have fired.
- **Port.** S (one gate + one switch). **Count first:** how often `card_for` is asked with free RAM under 768 MB / 1.5 GB in a long run.
- **Risk.** SILENT; more copies on the host (more title-memory copying: the opposite of what we want) once under the floor.
- **Switch.** `VICTORY_HOST_RAM_FLOOR_MB=<n>` (launch, default 0 = off).
- **Verdict: COUNT FIRST, then PORT AFTER item 1** (item 1 removes the likely growth; the floor is a safety net).

### 9. Per-frame divisor for counters taken once in five seconds (646ff2e): a bug in OUR lines
- **What (CODE).** Their frame line runs every second and divides by that second's frames; counters swapped only in the every-5-s block were divided by one second's frames, so they read ~5x too high. Fix: a `line_frames` counter taken at the 5 s line.
- **Ours (CODE).** Same structure. `host.rs:18077 let frames = f64::from(self.frames)` (one second); inside `if self.logged.elapsed() >= 5 s` (~18288-18583) the counters `WRITTEN_AT` (~18458: "title writes of ours per frame (VICTORY_WRITTEN_AT)"), `MEMO_SERVED` (~18413), `crate::land::spread_line(frames)` and, in diagnostics builds, `PUT[..]` (~18479: "put into title memory per frame (VICTORY_EXACT_BACK)") and the per-reason drops are swapped there and divided by `frames`. By code reading they read ~5x too high (`copy_stats_frames` already exists for copystat/traffic, 17993, 18487-18488). The headline frame-line counters (preparing, copies, copy-back, card pass lines) are swapped every second above that block (18084-18282): not affected. I did not check each of the ~15 `/ frames` uses in the block, and I did not confirm each swap is inside the 5 s block (CODE reading, not a run).
- **Needs.** 4 (a number you quote must be right).
- **Port.** S: take `line_frames` at the 5 s block and divide those counters by it.
- **Risk.** none (log text).
- **Verdict: PORT NOW; until then read WRITTEN_AT, PUT, MEMO_SERVED and spread lines as /5.**

### 10. One upload per buffer object per submission (a7b8618): an idea, count first
- **What (CODE).** In `Host::submit`, each buffer object's upload went once per list that used it, though every upload lands ahead of all of the submission's lists and reads the same title memory; a `HashSet` of object pointers makes it once per submission.
- **Ours (CODE).** No `bufobj`, `take_open_uses`, `object_written` (grep `crates/victory-gpu`): the object class does not exist here. The closest thing is the fill batch of `copyengine.rs` ("a frame makes some 15,700 copy calls ... the rest are fills, a few hundred bytes each"): it joins fills that continue each other exactly and never joins repeats of the same source (no dedupe of identical fills in copyengine.rs / host/send.rs; `copyengine.rs:1601` mentions "repeats" only as input of the join test).
- **Needs.** 1 (copies 13.6 ms, preparing 30.5 ms of Host::submit ~41.6).
- **Evidence (CLAIM, commit text, Tracy, 30 s, rig unstated).** "uploads 62399 -> 14768, submission 2.38 -> 1.58 ms, frames 636 -> 744 (+17%); release run: preparing 2.61 -> 1.42 us per draw". Their architecture, their scene: not ours.
- **Port.** Count first (S): in the batch table count fills whose (source address, length) equals an earlier fill of the same submission, and the bytes. If repeats are a double-digit share of the 15,700, design the dedupe behind `VICTORY_COPY_ENGINE` modes (a check mode that compares the bytes, as that module already does).
- **Risk.** MEM / WT: skipping a fill is title-visible if the title wrote the source between the two fills; their premise does not hold for our per-list fills. U_Lim.
- **Switch.** `VICTORY_COPY_ENGINE=count` exists: add the repeat counter there.
- **Verdict: COUNT FIRST.**

### Also noted (not top 10): ideas worth a count, from the branches
- **1a4d2dc (amd-test): trace a ray only through a descriptor slot that shows a structure.** Their shadow-ray replacements read a heap slot from a light record; a slot holding a texture/null view, read as a structure, page-faulted RDNA 2 or hung the GPU (0x887A0006). Fix: the host marks structure slots (`SHIFT_STRUCTURE 0x80` in the shifts table) and the tracer treats others as a miss. Ours has no hand replacements, but our translated sites also read a structure view out of a table/heap slot (`rtsites/table.rs`, `rayquery.rs`). Cause of our removals with host RT is unknown (U_Lim); run 204016's was the EXACT=1 cascade (MEASURED by MAX), not this. **COUNT FIRST:** how many ray-query handles resolve to a slot that is not a host structure. M if a guard is needed.
- **0e75ac2 (amd-test): `CS_ShadowRenderTiledMiscCB` as lane pairs on 32-lane hosts** (their symptom: 16 x 16 "staircase" local-light shadow blocks on an RTX 5070 Ti). **Already ours as a switch:** `victory-shader/src/emit/mod.rs:606` lists `804b342cb4b9d1e9` in `TESTER_WAVE_PAIRS_HASHES` (`VICTORY_WAVE_PAIRS_ONLY=tester`, default off). If our staircase ever returns, this is the first switch.
- **9680c0b (amd-test): a descriptor joined after a per-lane skip takes the skip wave-wide** (D3D12 leaves a "uniform" handle that differs between lanes undefined). Same hazard class on wave32 hosts. L (112 lines in `lower.rs`, 470 test lines, a retry mechanism). No symptom of ours points at it: U_Lim, not ranked.

## 2. Full table (every candidate on MAX's list, plus what the diffs showed)

Verdict words: PORT NOW / PORT AFTER x / COUNT FIRST / SKIP / REF (design reference) / OURS (already ours). Needs 1-4 as in the brief.

### 2a. Perf: submitting thread, copies, lists, queue

| commit | what it does | ours | needs | their evidence | port / risk | verdict |
|---|---|---|---|---|---|---|
| e9daac5 (stat, host.rs +367) | LARP_OPT_COPY_BATCH: unifies pieces/small/heapfeed sends into one `copy_send`, coalesces contiguous copies, one enhanced global barrier between runs | different: `copyengine.rs` (ARCH5-1, fill batch) is ours; their three send classes do not exist | 1 | none | N/A as code; compare counts only | SKIP |
| 7d96eac (read, host/pieces/watch) | `copy_runs` sort-cluster rewrite, `pieces::take` lock-free, `watch::JOURNAL` RwLock + `KEPT` short-circuit + 4 KiB->64 KiB dedupe, FastMap swaps | `copy_runs`, `pieces`: absent. `watch.rs:1101 is_kept`, `:2113 journal_read`, `epochs.rs` (default 0). AddressHash maps (`host.rs:15572`) | 1 | CLAIM copy_runs 3.0-4.1 -> 0.05-0.50 ms/f (rig unstated) | only the watch dedupe is portable (S); GUESS small. NOTE the 00:15 WRITE-WATCH-1 task (census of every asking) is the owner of anything about the journal | COUNT FIRST (watch part, hand to WRITE-WATCH-1); SKIP rest |
| cab474d (read) | `copy_runs` keeps the last writer directly for repeated identical spans | N/A (no `copy_runs`) | 1 | none | - | SKIP |
| a7b8618 (read) | one upload per buffer object per submission | N/A as code (item 10) | 1 | CLAIM 2.38->1.58 ms | item 10 | COUNT FIRST |
| 28df1ee (stat) | fast path of `heap_buffers`/`view_shifts` list cache | `draw.rs:3220 heap_buffers` is already per list via `first_use(gpu\|1)`; `view_shifts` not read | 1 | none | S | SKIP |
| b65a2f4 (stat+doc) | 64-stripe `HostHeap::made`, per-slot `null_kind` to skip redundant `null_for`, strides WC flush skip, lock-free `is_buffer` bitset | `descriptor/host.rs:291 HostHeap` `made` unsharded; no `NULL_KIND`; our frame line "buffer views left null: 0" (MEASURED run 205848) so `null_for` is not hot | 1 | none | S-M | COUNT FIRST (lock wait on `made`) |
| cc0d9dd (stat+doc) | skip a second `HostList::clear` on reset, `own_back` guard, batched `recycle` locks | `list.rs:327 recycle` unbatched | 1 | none | S | COUNT FIRST |
| 45002a1, ecc6949, 8a34675 (stat) | RELEASE_HELD: try_lock + RECHECK hand-off, reaper thread with a 64 MiB budget; two follow-ups fix coalescing and sync/present paths (three commits to get it right: risk signal) | `queue.rs:315 release_held` + `queue/behind.rs` (MAX-BURYASIDE-1) | 1 | none | S-M | SKIP (ours has the thread hand-off) |
| 4775a57 (stat) | borrow release ranges until merge | not checked | 1 | none | S | SKIP |
| 0a931de (stat) | lock-free `RangeSet` for WC/coherent/committed heap queries | no `regions.rs` (ours `memclass.rs`) | 1 | none | - | SKIP (N/A) |
| 6f1b3f4 (read) | AVX2 `changed_runs` (32 B a step) | OURS: SSE2 mask walk `shadow.rs:4838 changed_runs_wide`, `perf::CHANGED_RUNS` (victory-fork c36971b2); `heap_twin.rs:3618` has the 8-byte scalar one | 1 | none | AVX2 over SSE2: GUESS tiny | SKIP; (heap_twin's could call the wide one: S, GUESS) |
| 5ecd196, 6686d24 (read) | `u16` table slot / copy indices instead of `u32` | `draw.rs` `Built.bytes: Vec<u32>`, `memory.rs` entries `Vec<u32>`: not changed | 1 | none | S | SKIP (GUESS <0.1 ms) |
| 8c33747 (read) | borrow instead of clone the mip layout per slice | N/A (no `mips.rs`) | - | none | - | SKIP |
| 77e4810 (read), dd93db6 (header) | cache stencil-twin copyable footprints; hoist state set-up out of the plane-pass loop | `host.rs:2794 GetCopyableFootprints` still per call; MEASURED (run 205848): "twin copies per frame: 2.0 into depth textures, 1.0 into ..." so ~3 calls a frame | 1 | none | S | SKIP (<0.05 ms) |
| de3ab30 (stat) | skip the query mutex in `query::drawn` when idle | not checked | 1 | none | S | SKIP |
| 072ad72 (stat) | dstorage store scratch reuse | no `store.rs` | - | none | - | SKIP (N/A) |
| 9d68c33 (message) | staged views' bursts (>=32 ended at once; "#889 logged 65,537 waiting") dropped on the reaper thread; card-backed windows let go within 2 s idle when the card is at target | ours: `swept`/`sweep_aside`, `burial` (MAX-BURYASIDE-1), `shadow::let_go_idle` | 1, 3 | CLAIM 65,537 waiting | S | OURS in design; SKIP |

### 2b. RT (host ray tracing)

| commit | what it does | ours | needs | their evidence | port / risk | verdict |
|---|---|---|---|---|---|---|
| 5b29228 (read) | item 7 | item 7 | 2 | none | item 7 | split verdict |
| da4376e (read head) | RT structure `MAP` to RwLock; cache `empty`/`counts` GPU VAs | our RT builder differs (`hostrt/`, map not inspected) | 2 | none | S | COUNT FIRST (lock wait) |
| 33d3e0e (stat) | live holds built without intermediate clones | not checked | 2 | none | S-M | SKIP |
| 8a84753 (read) | hoist 3 transform `Load4` out of the built-in TRIANGLES compute pass | N/A: ours passes `Transform3x4` to the build desc (`hostrt/build.rs:1892`); no TRIANGLES pass | 2 | none | - | SKIP (N/A) |
| f8141d2 (amd-test, read) | item 5 | item 5 | 2 | none | item 5 | PORT NOW (arm) |
| 1a4d2dc (amd-test, read) | structure-slot guard | not present | 3 | none | see "Also noted" | COUNT FIRST |

### 2c. Pipelines / hitches

| commit | what it does | ours | needs | their evidence | port / risk | verdict |
|---|---|---|---|---|---|---|
| 0ef11a7 (read), 19aaf0c | `drawn-pipelines.txt`: graphics pipelines a draw used in earlier runs are kept resident (commit guard at 4 GiB headroom, off with `LARP_PRELOAD`); 19aaf0c opt-in residency of warmed graphics pipelines | different design: `pipeline/library.rs`, `known.rs` (`VICTORY_PIPELINE_BOOK`) | hitches | none | M | SKIP (hitch class, not steady state) |
| 2d63411 (message) | process one cached recipe at a time (no whole decoded catalog in memory) | not checked | 3 (RAM at start) | none | S-M | COUNT FIRST (start-up RAM of our catalog) |
| e168b47 (message) | workers by processors and memory; more while held at the menu; compute lane first | `make.rs:1568 workers()` default two thirds of logical processors, `perf.rs:1300` extra workers | hitches | CLAIM 12-thread 32 GiB PC, whole set made anew with an empty driver cache: 1,854 s (9 workers) -> 1,703-1,731 s (12 held at the menu) | - | SKIP |
| c048b3a (read), 8a945e6 (read) | item 6; 8a945e6: with `LARP_PIPELINE_WAIT_MS` set, a quad-mask variant with a base fallback spends no budget | no quad-mask variant wait budget (our `quad` is a topology case) | 3 | none | item 6 | PORT NOW (c048b3a list); SKIP 8a945e6 |
| 8a9372e, 5e27f49, a4be7f8, 6a288ae (stat) | pipeline blobs scoped to adapter / driver / PIX mode, catalog hygiene | `library.rs:8` refuses another adapter or driver already | hitches | none | M | SKIP |
| 5850c54 (message) | a wait of 250 ms or more for a pipeline in play is said, with pipeline and maker | OURS in kind: `make.rs:740` "pso pending: draws dropped waiting for pipelines" + gate lines | 4 | none | S | SKIP |

### 2d. Correctness

| commit | what it does | ours | needs | their evidence | port / risk | verdict |
|---|---|---|---|---|---|---|
| eb7ea1f (read) | item 2 | item 2 | 3 | tests only | item 2 | REF |
| 57e94fd (read head) | placed texture bytes kept for the title's CPU row reader (a 13-wide loaded texture crashed the run) | N/A: `apps/larp/src/mips.rs` hook layer absent (grep `rows_from_memory`, `tex_rows_u32`: zero) | 3 | none | - | SKIP (N/A) |
| a3e5531, 97bf394, a398502 | item 1 | item 1 | 3 | CLAIM 16.7 GB / 70 min | item 1 | COUNT FIRST then PORT |
| a3eef66 (read) | keep every rebound stride buffer alive until the list completes (only the first heap's table was kept) | OURS: `draw.rs:3220-3245 heap_buffers` keys `first_use(gpu\|1)` per heap's stride-table address; `heap_strides :3292` keeps it too | 3 | test only | - | OURS |
| dfd23d1, eab4d21 (read dfd23d1) | the null UAV (buffer or texture) takes float channels where its view has them, raw where raw (GPU-based validation mismatch; slot null kind) | MISSING: `descriptor/host.rs:6776, 6800` always `R32_UINT` | 3 | CLAIM: their own trial in #819 "shows the device is still removed with no null view mismatched" | M | SKIP unless a GBV run names it (validation noise, no proven link to a removal) |
| 7aecddd (read) | item 4 | item 4 | 3 | CLAIM 3.85 M of 4.70 M blocks | item 4 | PORT NOW |
| 7fbcda4 (prior scan read) | d16 data of integer views keeps bits; normalized buffer codes -> nearest float | OURS per CNF-SCAN-FULL-1 (`lower.rs` `norm_quotient`) | 3 | tests | - | OURS |
| 9150c78 (prior scan read) | shader accesses straddling a 64 KiB guest page resolved against both mappings | MISSING (`lower.rs:3876` one mapping) | 3 | none; tests | M (154 lines + big tests) | COUNT FIRST (frequency unknown) |
| 037e2b7 | unfilled indirect records run empty | OURS (`indirect.rs:70`, MAX checked) | 3 | - | - | OURS |
| 61ad5b8, 7c2e53d (stat, message) | DLSS: restart the history on the next usable dispatch after a skipped or failed evaluation, per feature; evict unsubmitted depth/motion metadata when a list is reset or destroyed; 7c2e53d says it (3 times at most) | ours has history logic (`streamline.rs:1544 history_decision`, `:1658`), `dlss_stall.rs:238`; the "skipped evaluation" path not compared | 3 (ghosting after a dropped dispatch: GUESS) | none | S-M | COUNT FIRST |
| a582c51, b5cc12a, 44218d2 (stat) | shadow: typed views in the fed heap get a buffer on their grid; asks through reused windows checked against taken buffers | N/A (their `regions.rs` taken-buffer classes) | 3 | none | - | SKIP (N/A) |
| 0e75ac2 / 9680c0b / 235cae5 / 1f9a1a6 / 16cacd1 / 5c0e05e / 69b17a9 / e803d71 (amd-test, message) | AMD / wave32 / Vulkan translation fixes; `CS_ShadowRenderTiledMiscCB` lane pairs; heap-picked atomics typed through 32-bit views; `textureLoad.i32` for integer loads | 0e75ac2: OURS as a switch. Others: wave64-on-wave32 and AMD/vkd3d issues; no NVIDIA symptom of ours matches | 3 | CLAIM RTX 5070 Ti 621.24 for 0e75ac2 | - | SKIP (watch list) |

### 2e. Memory

| commit | what it does | ours | needs | their evidence | port / risk | verdict |
|---|---|---|---|---|---|---|
| e15cd81 (read), 4778214 (stat) | item 8 | item 8 | 3 | CLAIM Kelvaroq 147 MiB | item 8 | COUNT FIRST |
| e159429 (message) | enforce the mip-cache ceiling on every keep; return spare upload arenas after an idle interval | upload arenas: OURS in kind (`sweep()` `trim_upload_pool_gone(upload_pool_budget())`, host.rs:700); mip cache: no `mips.rs` | 3 | none | - | SKIP |
| 65f63e3 (message) | `LARP_KEPT_MIPS_MB` caps the kept-mip store (the free-space test counted every pool's holes, so nothing dropped with 1.0 GB fragmented free) | not applicable (kept mips are `copykeep.rs`: different) | 3 | CLAIM only | - | SKIP |
| a086408 (message) | auto-lower stream budget on cards under 10 GiB | N/A: RTX 5080 16 GB | - | - | - | SKIP |
| 151d91f, e9067bc (message) | reserve a virtual-only cushion below 4 GiB before device creation (RX 9070 XT / AMD OOM) | AMD only; ours reserves the low stretch by its own `xmem` | - | - | - | SKIP |

### 2f. CPU / pacing

| commit | what it does | ours | needs | their evidence | port / risk | verdict |
|---|---|---|---|---|---|---|
| 5a81338 (read) | on symmetric multi-CCD CPUs pick one L3 domain that holds 14 console processors | OURS in effect for this CPU: `cores.rs` already selects the cores under the largest L3 (the stacked one) and has a test for the stacked-last record; a 9950X3D has unequal L3 (96 vs 32 MB) where their old rule (and the new) picks the V-Cache CCD | 1 | tests | - | SKIP (only changes symmetric CPUs) |
| 531e793 (read) | `LARP_REFLEX_SLEEP=0`: skip the driver's pre-tick sleep, keep markers | N/A: no `ReflexSleep`/`tick_begin` in `crates/` (grep) | - | CLAIM Linux/Proton | - | SKIP |
| 3df281f, aabc535 (linux-test, message) | Legion Go 2 UMA/RADV pacing; "avoid 1 ms overshoot on sub-ms pacer deadline remainder" | Linux/handheld | - | - | - | SKIP |

### 2g. Diagnostics

| commit | what it does | ours | needs | their evidence | port / risk | verdict |
|---|---|---|---|---|---|---|
| 1072b96, dc096f8, 4edb19d (read) | item 3 | item 3 | 4 | - | item 3 | PORT NOW |
| d52dae5 (stat) | log Windows' TDR settings at device creation | OURS (`tdr.rs`, `host.rs:1646`) | 4 | - | - | OURS |
| 95910ec, d46c566, 59bffbb (message) | unwind a copy of each thread's stack; `LARP_STACKS_AT_KILL`; `LARP_TITLE_WATCHDOG=0` | PARTLY ours: `stacks.rs:22 unwind_capped` bounds the walk to the stack; `crash.rs:529` `VICTORY_STALL_STACKS` (tonight's lock ring was found with it) | 4 | - | S | SKIP |
| f9d5a35, d5b8b74 (read f9d5a35) | frame line ends "the card about N% busy" (or "unknown (no card clock)" until both clock threads watch); card memory + Reflex sleeps on the frame line at info | OURS in substance: `host.rs:1312 card_clock_line` logs "the card's clock per frame: ... about 37% busy by this count" at info (MEASURED line, run 205848); missing: the share on the frame line itself and the "unknown until both threads watch" guard (a 0 reads as 100% busy) | 4 | - | S (add the guard) | PORT AFTER (the guard only) |
| 646ff2e (read) | item 9 | item 9 | 4 | - | item 9 | PORT NOW |
| 2b83a97 (message) | mark DLSS Super Resolution evaluation in `LARP_CARD_TIMES` | ours has `cardzones.rs` (CARDZONES-PORT-1); DLSS zone not checked | 2 | - | S | COUNT FIRST (is DLSS inside our card zones?) |
| 4778214 minute line | see item 8 | OURS (`copystat.rs:1065` "memory, what holds it") | 3 | - | - | OURS |

### 2h. Not wanted (as the brief says), listed so the next scan skips them
Menus, new-look settings, translations, input devices (DualSense, mouse camera, vehicle), MFG / Streamline FG / DittoSR / FSR exposure / HUDless, ultrawide planes, launchers and docs, Linux / Wine / Nix, CI workflows, ziplogs, `agent/*` input/ziplogs branches, `zeref/mfg-*`, `zeref/mvfg-*`, `zeref/overhaul-untested-menu*`, `zeref/live-f10-controls*`, release notes.

### 2i. Remote branches not on main (subject read, three by diff)
`perf/*-20261206`: bits-retained-capacity, cache-refused-shapes, compact-view-shapes, gpu-idle-copy-candidates, refused-pages-bitmap, stage-ready-inline, stage-ready-reserve-batch, state-pool-byte-budget, view-index-hash (one commit each, by subject only: micro allocation / cache trims; `compact-view-shapes` and `cache-refused-shapes` belong to item 1: **read before porting item 1**). `zeref/*`: `gpu-barriers-dedup-kept` (7774086, read: dedupe of `kept` global barriers in `barriers.rs`, a file we do not have: N/A), `host-safe-stamp-retirement` (fae038a, message only: "defer host retirement while submit or run_own is active": a lifetime fix in `host.rs` +171; **U_Lim whether our `retire` has the same hole; read before the next retire/bury change**), `gpu-shadow-chunked-wide-workers` (0845ff4: shadow wide worker batches chunk-stolen, no per-job allocations; ours has the `land.rs` pool; stat only), `shadow-snapshot-pool-cap`, `staging-sweeper-idle-arena-cap`, `descriptor-host-sparse-kept-store` (RAM caps on pools: ideas for item 8; stat only), `blobs-nonblocking-writer-budget`, `loader-console-insn-decode-cache`, `formats-3d-thick-mip-tail`, `fix-purple-outlines-*` (NaN guards in replacement shaders / DLSS+NIS inputs: ours has no hand replacements; a candidate only if we see the symptom; not seen), `fix-nvidia-616-shadow-regression-1201` (compiler OOM on driver 616.x: we run 621.47).

## 3. Already ours (short list: the next scan skips these)

- 037e2b7 unfilled indirect records run empty: `indirect.rs:70`.
- 6f1b3f4 changed_runs (SSE2 form): `shadow.rs:4838`, `perf::CHANGED_RUNS`.
- a3eef66 stride buffers kept per bound heap: `draw.rs:3220-3245`, `:3292`.
- 7fbcda4 d16 integer views / normalized codes: `lower.rs` (per CNF-SCAN-FULL-1).
- d52dae5 TDR log: `tdr.rs`, `host.rs:1646`. f9d5a35 card clock (the line, not the frame-line suffix): `host.rs:1312`. 4778214 memory line: `copystat.rs:1065`.
- 45002a1/ecc6949/8a34675 release_held off the landing thread: `queue/behind.rs` (MAX-BURYASIDE-1). 9d68c33 reaper bursts: `sweep_aside`, `burial`.
- 0e75ac2 lane pairs for `CS_ShadowRenderTiledMiscCB` (`804b342cb4b9d1e9`): `TESTER_WAVE_PAIRS_HASHES`, switch `VICTORY_WAVE_PAIRS_ONLY`, default off.
- 5a81338 CCD pin: `cores.rs` already prefers the largest L3.
- 5850c54 slow-pipeline line: `make.rs:740`. e168b47 workers: `make.rs:1568`. 8a9372e blob scoping: `library.rs:8`.
- 95910ec stack walk bounded to the stack: `stacks.rs unwind_capped`.
- From the previous scan (unchanged): c2821e4 barrier port and 9a25ae9 skip (CNF-FIXES-PORT-1 / CNF-FIXES-REVIEW-1).

## 4. What I did not read, and why

- **Diffs read (about 40):** 7d96eac (host.rs), cab474d, a7b8618, 5ecd196, 6686d24, 8c33747, 77e4810, eb7ea1f (readbacks.rs + host.rs), 6f1b3f4, 5b29228, 8a84753, da4376e (head), 0ef11a7, c048b3a, 8a945e6, a3eef66, a398502, a3e5531, 97bf394, dfd23d1, 57e94fd (head), 7aecddd, 1072b96, dc096f8, 4edb19d, f9d5a35, e15cd81, 646ff2e, 5a81338, 531e793, 7774086, f8141d2, 1a4d2dc, 0e75ac2 (message + hash entry), 9680c0b / 235cae5 / 1f9a1a6 / 16cacd1 / 5c0e05e (message and stat).
- **Message + stat only:** e9daac5, 28df1ee, b65a2f4, cc0d9dd, 45002a1, ecc6949, 8a34675, 4775a57, 0a931de, de3ab30, 072ad72, 33d3e0e, dd93db6 (header), 2d63411, 19aaf0c, e168b47, 8a9372e, 5850c54, 61ad5b8, 7c2e53d, a582c51, b5cc12a, 44218d2, e159429, 65f63e3, 4778214, a086408, 151d91f, 9d68c33, 2b83a97, 95910ec, d46c566, 59bffbb, fae038a, 0845ff4 and the other `perf/*`, `zeref/*` branch commits. A "nothing there" claim for any of these is limited to what the message and the stat say.
- **Not read at all:** host.rs / draw.rs / shadow.rs / rt.rs bodies beyond the hunks above; `mfg.rs`, `dlssfg.rs`, `slfg*`, `fsr*`; input, settings, locales, `apps/larp` (mods, hud_virtual, run, nv-profile, agility); `larp-hle` audio, `bink.rs`, `vehicle.rs`, `dstorage/store.rs`; `dof.rs` (+208: depth of field by program hash, "used by nothing yet"); the 156 `shaders/replace` files; `larp-shader/src/emit/by_hash*`; the ~94 merge commits (no body of their own).
- **Our side:** greps and reads in `build-integration` (file:line per row); the code graph was not used (snapshot lag; the worktree is the truth); notes searched by grep (WORKBOARD, notes\current), not by the notes graph.
- **Sources not used:** kit graph and Exa: no new console rule was interpreted (contract families named in risk lines are rule ids already cited by the previous scan; I did not re-open them). No driver / D3D12 behaviour claim rests on a web source: the barrier / null-view / RayQuery-flag statements are from their commit text, so **item 5 and item 7a need a capture, not an argument.**
- **Logs read (read only):** `victory.log` of runs 20261206-205848 and 204446 (`env.txt` untouched).

## 5. Next scan starts at

`origin/main` `8a84753019525ffe6e5739b1ef0482ac466fd353` (`git -C W\ref\cnf-20261205 log 8a84753019525ffe6e5739b1ef0482ac466fd353..origin/main`; fetch first). Branch heads: `amd-test` `ce348092685660b771abfbcd8792b73c7b30a4f8`, `linux-test` `4ca149013b986af1d89145c0c408da81fc00c9a0`.
