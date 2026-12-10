# OCCLUSION-DEEP-1: can VIctory use the title's own visibility pipeline to reject work earlier?

Opus 5.5, acct 2, 2026-12-07 16:38-. Research only; nothing that changes rendering was built. One count-only census
(`VICTORY_OCCLUSION_DEEP=count`) on branch `max/occlusion-deep` (worktree `W\build-occlusion-deep`, from integration 48d562e1f).
Labels: MEASURED (a run's own lines), CODE (read in the tree), KIT (GDKX 10.0.26100.9661, own words), EXA (untrusted web), GUESS.
The user's rules applied throughout: previous-frame invisibility is not taken as proof of current-frame invisibility; when
correctness cannot be established the work runs; no performance claim without a measurement (bounds are stated as bounds).

## Answer in five lines

1. The title's occlusion queries are small: about 19 per frame in the shop and 36 in the street, all resolved in one list. With real
   answers the shop hid 47 % of them and drew 52 fewer draws a frame (-0.95 %); the street hid 32 % and drew no fewer. Frame time did
   not change measurably. MEASURED (S1).
2. The title's main visibility pipeline runs on the card: a depth pyramid (Hi-Z), the meshlet and instance culls, and then
   `ExecuteIndirect` calls whose arguments and counts those culls write. Together the named programs cost about 1.24 ms of 26.3 ms
   card-busy time a frame at the shop. MEASURED (S2).
3. The host cannot know at record time whether a card-written count is 0. Learning that needs a read-back of the current frame and
   a wait for it (new CPU-GPU synchronization), or previous-frame data (not proof). The only work that is provably empty at record
   time is what the title passes with literal zeros: a maximum count of 0, or a direct draw or dispatch with a zero count. CODE + KIT
   (S3, S4).
4. Conservative rules (S5): reject only work that is provably empty at record time, keep the host's own follow-up passes, never
   change a query answer, and never reject a ray-tracing builder dispatch. Everything card-written runs. CODE + KIT; contract rows
   below.
5. The size of what such a rejection could save is NOT MEASURED yet. The count-only census measures it: per frame, how many
   executions are provably empty (known at record, and proven by the card one list run late) and the host milliseconds they took.
   It is built and queued for the merge train; MAX runs one arm (below). S6 stays open until that arm is read.

## Scope table

| id | status | evidence / what is left |
|---|---|---|
| S1 | done | MEASURED from runs 20261207-154835 (shop) and 20261207-161653 (street): rejection rate, affected draws, frame and prep ms by phase (section S1). GPU cost of the title's query proxy draws NOT MEASURED as a separate number (U_Lim: no per-kind card-time arm ran with queries attributed); host cost of the queries: frame neutral within noise. |
| S2 | done | MEASURED (run 152826, per-kind card times) + CODE (shader names in `tools-victory/names.txt`, our clamp in `indirect.rs`): Hi-Z, culls, argument and count buffers located (section S2). |
| S3 | done (by code, kit and an existing measurement); population sizes to be confirmed by the S6 arm | CODE: what host work each indirect execution costs and which empty executions are provable at record (section S3). Sizes: only bounds now; the census prints them. |
| S4 | done (answer: no, for card-written counts, without new synchronization) | CODE + KIT + EXA (section S4). Blocker labelled I_Lim / U_Lim, not H_Lim. |
| S5 | done | Rules R1-R6 with contract rows (section S5). |
| S6 | open: census built and tested at module level; the arm is MAX's | `VICTORY_OCCLUSION_DEEP=count` on `max/occlusion-deep`, queued on the merge train. The upper bound is read from the arm's lines (section S6). |

## S1: the title's occlusion queries today (MEASURED)

Source: the OCCLUSION-1 count line (`occlusion queries (OCCLUSION-1, ...)`, target `victory_gpu::host`, once a second) in the two
runs, averaged per phase, skipping 5 s after each flip and seconds with under 1000 draws (loading). The averaging script was a
scratch file (not kept); the line fields are those named in OCCLUSION-1.

| run (pose) | phase | draws/frame | queries begun = resolved | lists resolving | landed | measured hidden | visible | fallback | title draws inside queries |
|---|---|---|---|---|---|---|---|---|---|
| 154835 (shop) | off (after) | 5499 | 18.8 | 1.0 | - | - | - | - | - |
| 154835 (shop) | real | 5447 | 19.2 | 1.0 | 19.2 | 9.0 (47.1 %) | 10.2 | 0.00 | 18.2 |
| 161653 (street) | off (after) | 8895 | 35.7 | 1.0 | - | - | - | - | - |
| 161653 (street) | real | 8900 | 35.8 | 1.0 | 35.8 | 11.4 (31.8 %) | 24.4 | 0.01 | 34.8 |

- Rejection rate: 47 % (shop) and 32 % (street) of the queries were measured hidden. `unaccounted` was 0 in every line. The
  generation rule's fallbacks were about 0 a frame, so the answers are the current list's own and not a late frame's.
- Affected draws: the title drew 52 fewer draws a frame in the shop (5499 -> 5447, -0.95 %) and none fewer in the street (8895 vs
  8900). The title draws about one draw per query (18.2 of 19.2; 34.8 of 35.8): the queries are proxy draws, and a hidden answer
  makes the title leave out the object they stand for. In the street, 11 hidden answers a frame changed no draw count.
- Frame and preparation time per phase (the frame line `N fps, M ms/frame (P preparing ...)`; few lines per phase, 13-43):
  shop real 45.9 ms / prep 37.2, off after 45.9 / 37.0; street real 58.8 / 48.0, off after 58.3 / 48.5. Neutral within noise.
  This is the rig's diagnostic configuration and not a measured window (no gate, no profiler), so it rules out a large effect
  only.
- GPU cost of the queries: NOT MEASURED as a separate number. The title's proxy draws are about 19-36 small draws a frame. In
  run 152826 the whole card-busy time was 26.3 ms a frame and the title's draws took 7.8 ms over about 5,500 draws; the proxy
  draws were not attributed (U_Lim: needs a card-times arm with the query's draws marked).
- CPU preparation cost: with `off`, Begin and End cost one relaxed atomic each (OCCLUSION-1, CODE). With `real`, host queries
  are added; the prep difference above is inside the noise. A Tracy zone for the query path does not exist (I_Lim).
- Predication: the title does not use it. `SetPredication` (slot 31) is not in our method table (CODE, OCCLUSION-1). So no title
  draw is rejected by a predicate we could read.
- Conclusion for S1: real occlusion answers already remove work at the title's own level (it skips objects), and the measured
  effect is small: at most about 1 % of draws at these two spots. Expanding the query implementation further is not where the
  work is. The user asked not to do that, and the numbers agree.

## S2: where the title's visibility pipeline is (MEASURED card times + CODE names)

Card time per program kind, run 20261207-152826 (shop pose, `VICTORY_CARD_TIMES_EVERY=dispatches,draws`, 94 lines with card busy
over 10 ms, mean card busy 26.32 ms a frame). Names are from our shader census `tools-victory/names.txt` (hash -> name), not guessed.

| what | programs (hash8) | card ms/frame | runs/frame |
|---|---|---|---|
| Hi-Z: the title's depth pyramid, built on the card | `depth_pyramid:CS_InitDepthPyramidWithCpuOcclusion3x3` (42683eeb), `CS_InitDepthPyramid3x3` (2dc60219), `CS_DepthPyramid2/4` (9afd549c, 82849f7a) | 0.067 | 1 + 2 + 3 + 3 |
| the pyramid read back for CPU occlusion (the title's own CPU culling) | the `WithCpuOcclusion` variant above: the name says the title builds a pyramid level for its own CPU-side occlusion. The read-back and the CPU use are the title's (not traced here) | (in the row above) | 1 |
| meshlet culling (GPU-driven; main view and paraboloid shadows) | `meshlet_culling:CS_BatchCullInitArgs` (9146291b), `CS_BatchCullMeshlets` (3b471c12), `..._ParaboloidShadows` (764ca63d), `CS_BatchCullBatchCSMeshlets`, `CS_AllocBatchCSCullOutput`, `CS_BatchCullPreSkinnedMeshlets(+_ParaboloidShadows)`, `CS_BatchCullMeshlets_Prev`, `CS_ClearCulledMeshletOffsets`, `CS_InitBatchCullDispatchArgs`, `CS_PackInstances` | 0.545 | 39 + 14 + 10 + 5 + 5 + 14 + 10 + 2 + 5 + 10 + 5 |
| instance culling (props, trees, grass, LODs) | `InstanceCulling:CS_Prop_BatchCull` (17af15c4), `CS_Tree_BatchCull` (55679a05), `CS_Slod_BatchCull`, `CS_Grass_BatchCull`, `..._ImposterOnly`, `CS_Prop_BatchNoCull` | 0.137 | 5.8 + 0.7 + 0.7 + 0.2 + ... |
| shadow tile classification (the cascades' own visibility) | `cascadeshadows_classify:CS_ShadowTileClassify`, `CS_CalcRasterClassificationListCounts`, `CS_ShadowUnifiedClearRaster`, ... | 0.38 | 1 each |
| other argument writers | `GpuParticleUpdate:CS_DrawBatch`, `shadowmask:CS_SetShadowMaskIndirectArgs`, `weathering:CS_GenerateWeatheringIndirectArgs`, `subsurfacescatter:CS_SetMaterialTileIndirectArgs`, `DistantObjects:CS_HorizonVehicleLightCulling`, water patch culls | 0.11 | ~1 each |
| **all named visibility / argument programs** | | **1.24 of 26.32** | |

- Visibility buffers: the meshlet culls write the meshlet lists and the indirect records with their counts. The instance culls
  write instance lists and records (TREE-VANISH-1/2, CULL-READBACK-1: the cull's narrow views feed `ExecuteIndirect`).
  `PS_VoxelizeVisiblity` (301 variants) is the GI voxel visibility, not draw culling. `PS_HiZSetup` and `PS_DownsampleDepth`
  exist in the census as well; they were not among the costed kinds at this spot.
- Indirect argument and count buffers (CODE, `draw.rs` `State::execute_indirect`, `indirect.rs`): the title's argument and
  count buffers are title memory that the card writes. Under `VICTORY_HEAP_TWIN=All` (the runs' configuration) the card's
  writes go to the heap twin in card memory and never reach title memory (TREE-VANISH-3, CODE). Every execution reads its
  records through our clamp. The clamp is a compute pass of ours that copies and bounds the records into a scratch buffer of
  ours on the card, applies `min(max, count)` there, and only then runs `ExecuteIndirect`. Paths: batched (one record, no count
  buffer: `indirect/batch.rs`), windows clamped ahead (`bound_ahead`), clamped alone (`bound_with`; every count-buffer call),
  split console groups.
- HTILE: a hardware depth-compression structure that is not reachable from D3D12 on PC (no API exposes it). Label I_Lim
  (API), not H_Lim. The title's own pyramid is the usable Hi-Z, and it is title memory the card writes.

## S3: zero-work executions and provably empty draws that still cost the host (CODE; sizes from the S6 arm)

What every title `ExecuteIndirect` costs the host before the card sees it (CODE, `State::execute_indirect` draw.rs ~6659-7008, list.rs
`execute_indirect` ~2580):
- the title-method handler, the signature layout, `shadow::find_any` for the argument and count buffers, the heap twin's notes;
- `args.refresh` (and the count buffer's `refresh`): host-copy refresh steps, run at submission ("submit: a list's steps run",
  6.81 ms a frame on the submitting thread in the Tracy summary `asksplit-prof-20261207-162534`);
- the clamp (a compute pass recorded per execution, or a job in a batch, or a window), plus barriers on our scratch buffer;
- `prepare` / `prepare_for` / `bind`: root tables, views, vertex and index buffers. Their refreshes go to the submission's steps,
  and write-watch asking covers the ranges that are read ("submit: the write watch asked" 3.24 ms, "write watch: GetWriteWatch"
  10.5 ms across threads in the same summary);
- `ExecuteIndirect` itself, then the host's follow-ups after an indirect dispatch: `reflection`, `rt_probe`, `rt_dump`,
  `follow_ambient`, `miss_owner`.
None of this depends on the count. The host pays all of it even when the card later finds the count to be 0.

Which empty work is provable, and when:
| class | provable at record? | how |
|---|---|---|
| `ExecuteIndirect` with a maximum count of 0 | YES (host-known) | KIT pseudo-code: the loop runs `min(count, max)` times, and that is 0 when max is 0 |
| direct `Draw*`/`Dispatch*`/`DispatchMesh` with a zero vertex, index, instance or group count | YES (host-known) | the arguments are in the call |
| `ExecuteIndirect` whose count buffer holds 0 | NO: written by the card (meshlet / instance culls) in the same frame | known on the card only; our clamp reads it there |
| single records of 0 vertices, 0 instances or 0 groups | NO: card-written | known on the card only |
| draws the title skips after a hidden occlusion answer | the title never issues them | nothing to reject (S1) |
| draws under predication | the title uses none | - |

The kit says plainly that zero-count `ExecuteIndirect` is common on the console because of GPU culling, and that it costs the
console's GPU there too (KIT: Xfest 2022 graphics performance deck, "ExecuteIndirect(0)"). Its advice is for the title (compact
the buffer, move frustum culling to the CPU, use the last frame's counts to *order* draws). It does not let a runtime skip work by
an earlier frame's count.

How many executions a frame exist: earlier run 202452 (12-01, an older configuration) had 33 to 18,288 indirect executions in a
frame (CULL-READBACK-2, MEASURED). How many of them are empty, and what they cost the host, is NOT MEASURED. The census answers it
(S6).

## S4: is the visibility known early enough without new synchronization? (CODE + KIT + EXA)

No, for anything the card writes. Three independent reasons:
1. Causality inside the frame (CODE + MEASURED shape): the culls run on the card a few commands before the executions that read
   their counts, usually in the same frame and list (the meshlet culls run 14-39 times a frame, interleaved with the draws they
   feed). The host translates and records the consumer before the card has run the producer. To know the count first, the host
   would have to split the list at the producer, submit, wait for the card and read back. That is a new CPU-GPU synchronization
   on the critical path, which the user forbade. Label: I_Lim (our translate-then-submit model), not H_Lim.
2. Where the count lives (CODE): under the heap twin, the card's writes stay in card memory, and title memory holds the bytes from
   before. Reading the count from title memory gives a stale value: the previous-frame trap the user named. Reading the twin needs a
   copy and a wait, or a CPU-visible placement of the twin (BAR / upload-heap memory), which changes the memory route. Label: I_Lim.
3. Earlier-frame data is not proof (the user's rule; KIT agrees in spirit: the kit offers last frame's counts only to order work).
   A count that was 0 last frame can be non-zero now: the camera turns, and objects stream in. TREE-VANISH-1/2 is a measured
   history of exactly that kind of one-frame error in this title. Label: correctness, not a limitation to work around.

What can be known without new synchronization, and when:
- Host-known zeros (max 0; direct zero counts): at record time. Census class "known at record".
- Card-proven zeros: one list run late, through the budget-notes path that already exists (our clamp writes notes into each
  list's budget buffer; they are read when the list is submitted again, after its earlier run landed: no new wait). That is
  enough to measure (S6). It is not enough to skip current work, because it is about a list's previous run.
- What others do (EXA, untrusted): vkd3d-proton (PR 1694, 2023) skips zero-count `ExecuteIndirect` on the GPU. A compute prologue
  scans the arguments and turns empty calls into a predicated or zero count, so the driver skips the work. The CPU never learns the
  count. Its author reports gains in the single-percent range, from GPU bubbles, not from CPU time. vkd3d-proton's predication goes
  through a GPU-side resolve as well. The card-side analogue for us is the clamp we already have (it runs empty records as no-ops).
  The CPU-side cost per execution cannot be avoided that way.

So the host's own preparation of a card-written-empty execution cannot be skipped without a new synchronization (I_Lim) or a proof we
do not have (U_Lim: whether a producer's submission has always landed before its consumer's list is translated is not measured; if a
title pattern exists where it has, a fence that is already complete could be read without waiting. Measurable, not built).

## S5: conservative rejection rules (CODE + KIT + contracts)

The default is to execute. A rule may reject only what is provably empty at record time, and only behind a switch with the old
path as the default.

| rule | what may be rejected | what must be kept | contract (docs/contracts, kit 10.0.26100.9661) |
|---|---|---|---|
| R1 | the host's preparation of an `ExecuteIndirect` with max 0 (refresh steps, clamp, bind, prepare) | the title's barriers around it (separate commands, untouched); the open-query bookkeeping must still count it as "recorded" (OCCLUSION-1's rule falls back to the old answer when a draw is not recorded: a skipped empty draw must count as recorded, else answers change: I_Lim) | KIT ExecuteIndirect pseudo-code (0 iterations): keeps. CP-A2 (when the card reads command bytes) is SILENT; skipping a refresh of bytes nothing reads keeps every rule we know. GX-A5 (reorder only where the title gave no sync): keeps, nothing reordered. |
| R2 | the same for direct draws and dispatches with a zero count | as R1; also `drew()` and the window state of `draw.rs` (a later draw's window may count on it: I_Lim, needs a test) | as R1 |
| R3 | nothing card-written (count buffers, records) | always executed | GX-A4 / GX-A10: memory is ordered only by the title's fences and barriers. A host decision made from an earlier landing assumes an order the title never set up. |
| R4 | never reject an indirect dispatch whose pipeline is a ray-tracing builder or that carries our follow-up passes (`reflection`, `rt_probe`, `rt_dump`, `follow_ambient`, `miss_owner`, `hostrt::builder_dispatch`) | those passes run after the dispatch whatever its count | RT.md RT-M1 / RT-M2: builder dispatches store structures through raw addresses and the host makes pages ready before them (host mechanisms that key off the dispatch). CODE draw.rs ~6690, ~6990 |
| R5 | shadow passes: no special case. A shadow draw with a zero count is empty like any other; shadow culls (paraboloid, cascades) are card-written, so R3 applies | shadow depth clears and the title's barriers | as R1/R3 |
| R6 | queries: a rejected empty draw inside an open occlusion query contributes 0 samples, the same as running it; pipeline-statistics queries (MEASURED: the title begins none, 0.0 a frame in both runs) would see a missing draw | answers unchanged; statistics: if the title ever begins one, R1/R2 must stop inside it | KIT ResolveQueryData / BeginQuery pages: counts are of work done. SILENT on empty draws; counted in the census, not licensed. |

Memory side effects: an empty draw or dispatch runs no shader, so it writes no title memory. Our clamp writes only our own scratch
buffer. Resource ordering: the title's barriers are separate calls and stay. So R1/R2 keep every title-visible effect we can name.
What is not proven: that no state of ours set during `prepare` is relied on by a later call (I_Lim; a test per path before any build).

## S6: the count-only census (built; the arm is MAX's)

Switch: `VICTORY_OCCLUSION_DEEP` = off (default) | count. Launch only (`victory_core::launch_var`). Module `crates/victory-gpu/src/occdeep.rs`.
- Off: one cached flag read per title draw, dispatch and indirect execution. The clamps are the old ones (`clamp_now` and
  `batch_clamp_now` take the census clamp only when on). The card-budget zeroing and copy-out are unchanged, so nothing reaches the
  card or the title differently. Not byte-identical in machine code (the flag reads); identical in every command recorded.
- Count: never skips, never waits.
  - Host book, exact per second: indirect executions seen = not run by the host + maximum count 0 (known at record) + batched +
    read from a window clamped earlier + clamped ahead as a window + clamped alone (one record / several) + split console groups +
    `unaccounted` (must be 0; an execution that ran with no clamp path noted lands there). Each class carries its host ms (wall
    clock of `State::execute_indirect` on the thread that translates). Direct draws and dispatches: seen, and of no work, with ms.
  - Card book, one list run late: the clamps compiled with eight counting words in each list's budget buffer (bytes 224-255,
    after A0-RIGHT's 32-223). Executions clamped alone / of them count said 0 / one record of no work; records clamped alone / of
    no work; batched executions / reading a record of no work; records clamped ahead of no work. Read where the budget notes are
    already read (`HostList::budget`'s host step), copied out with them (`card_budget_out`). No new read-back and no wait.
  - Vacuous-zero guard: the card part says `NOT OBSERVED` when the census clamp was not in effect (A0-RIGHT's variant or
    `mesh_yz_old` replaced it), or when no list's words came back with executions while the host clamped some. A card zero is
    printed as zero only beside non-zero card totals.
  - Positive control in the default configuration: the host's "indirect executions seen" and "direct draws and dispatches", and the
    card's "executions clamped alone" + "batched executions" next to the host's numbers for the same classes. The title runs
    indirect mesh dispatches every frame in the default configuration (MEASURED: "indirect mesh dispatches: ... 11565 groups asked per
    frame", run 161653), so a zero there means a broken observer, not an empty frame.
- Line (target `victory_gpu::host`, info, once a second beside the "indirect mesh dispatches" line):
  `occlusion deep census (OCCLUSION-DEEP-1, VICTORY_OCCLUSION_DEEP=count; counts only, nothing skipped, no wait), per frame: HOST (exact): ...
  unaccounted 0 (must be 0); ... CARD (observed|NOT OBSERVED ...; a list's run late; lists read N): ... PROVABLY NO WORK (upper bound
  of what an oracle could skip): known at record K + card-proven C ... of S executions`.
- Upper bound the arm gives (state it as a bound): CPU <= ms of the "maximum count 0" class + ms of direct no-work draws (exact,
  per execution) + card-proven no-work executions x the mean host ms of their class (a bound from class means; the
  per-execution pairing is I_Lim). Submission-side steps (refresh, write watch) of those executions are not attributed per
  execution (U_Lim); the bound adds them only as the class's share of the steps, labelled. GPU: the card cost of an empty
  execution is its clamp share plus an empty `ExecuteIndirect`. This arm does not time it (card times off), and the card is not
  the frame's limit at the shop (26.3 ms busy of about 36 ms a frame, run 152826). It is reported as counts only.

### Tests (module only, through tools\lock)
- `occdeep::tests::the_host_book_balances_and_an_escape_is_unaccounted`: fails if an execution that ran with no path balances.
- `occdeep::tests::the_note_puts_each_execution_in_exactly_one_class`: a planted max 0 is "known at record", max 1 is not.
- `occdeep::tests::a_card_zero_is_not_observed_unless_the_card_counted`: the vacuous-zero guard.
- `occdeep::tests::a_planted_max_zero_is_counted_and_a_real_one_is_not`.
- `occdeep::tests::the_counting_words_sit_after_a0_and_inside_the_budget_buffer`.
- `indirect::tests::census_sources_splice_once_and_leave_the_old_clamps_alone`: removing the splice gives the old sources byte for byte.
- `indirect::tests::warp_census_counts_planted_zero_work_and_nothing_else` (WARP, the must-fail pair): a planted count of 0 is
  counted, a count of 1 is not; records of 0 vertices / 0 instances are counted, a record of work is not; batched executions are
  counted per execution (a record read 3 times = 3); records clamped ahead are counted per record and never as executions; the old
  clamps write no census word.
- `indirect::tests::warp_a0_counts_and_rules` (existing, rerun: A0-RIGHT's words are below the census words).
- RESULT: see "Test run" at the end.

### The arm for MAX (one launch)
- Exe: integration after the train with `max/occlusion-deep`; settings as the current default plus `VICTORY_OCCLUSION_DEEP=count`
  (keep `VICTORY_OCCLUSION_QUERIES` at its default, off). Do not set `mesh_yz_old` or A0-RIGHT counting (the census card part would
  read NOT OBSERVED).
- Pose: `pose-shop.json` (the pinned free-fly pose of the Tracy arms 152840 / 162534, so the S2 card table and the Tracy ms are
  at the same spot). Per the user (16:46): warm up, then ONE 60 s window; stop as soon as it is read.
- VICTORY_LOG: `victory_gpu::host=info` must be in the filter (the census line and the frame line are there; the OCCLUSION-1
  and "indirect mesh dispatches" lines in runs 154835/161653 show it is in the current filter).
- Lines that answer:
  - S6 / S3: `occlusion deep census ... per frame: HOST (exact): indirect executions seen ... unaccounted 0` (must be 0), the
    "maximum count 0" and "direct ... of no work" ms (exact bound part), `CARD (observed ...)`: count said 0, one record of no
    work, batched reading a record of no work, and `PROVABLY NO WORK ... known at record K + card-proven C ... of S executions`.
  - The void conditions: `unaccounted` not 0; `CARD (NOT OBSERVED ...)` for the whole window; host "seen" 0 while the frame line
    has draws.
  - Frame time from this arm is not a measurement (atomics in the clamps, a clock pair per execution). Only counts and the host
    ms of the classes are read.

## Feasibility (what could be built after the arm, if the numbers justify it)
- R1/R2 (host-known empties): feasible behind a switch. Cost to build: small. Correctness work: the OCCLUSION-1 "recorded" rule,
  the window state, and the follow-up passes (R4). Worth building only if the arm shows the "known at record" classes above the
  noise of the host's ms (I expect few: the title's culls produce card-written counts, not host zeros; GUESS until measured).
- Card-written empties: the host's preparation cannot be skipped without new synchronization (I_Lim / U_Lim above). On the card,
  our clamp already turns them into no-op executions. A vkd3d-style GPU-side compaction would save only GPU bubbles, and the card
  is not the limit now.
- Recommendation (the assigner decides): park the host-side skip of card-written counts for its labelled class (I_Lim: needs
  new synchronization or a CPU-visible twin; U_Lim: the producer-landed-before-consumer pattern, measurable). Decide R1/R2 on the
  arm's numbers.

## Sources used (per source)
1. graphify-code (`docs\graph\src-current\graphify-out\graph.json`): `graphify explain ...draw.rs::execute_indirect` (54 edges:
   `prepare_for`, `find_any`, `bind`, `reflection`, `rt_probe`, `tile_lists`, `march` ...), query on indirect / clamp / batch.
   Lines re-read in the worktree.
2. graphify-notes: query on occlusion / indirect zero / visibility (OCCLUSION-1, CULL-READBACK-1, indirect.rs notes). Notes read:
   OCCLUSION-1, CULL-READBACK-1/2, TREE-VANISH-3 (heap-twin card writes), the Tracy summaries.
3. Kit (graphify-kit, then the pages in `[kit-dir]`): ExecuteIndirect reference (count = min(max, count buffer);
   pseudo-code loop), PIX ExecuteIndirect page (GPU-generated arguments), Xfest 2022 performance deck "ExecuteIndirect(0)" (zero
   counts common from GPU culling; title-side remedies), SetPredication page. Contracts: GX-A4, GX-A5, GX-A10, CP-A2 (SILENT),
   RT.md RT-M1/RT-M2.
4. Exa (one search; untrusted): vkd3d-proton PR 1694 (GPU-side scan / predication of empty ExecuteIndirect, single-percent gains),
   PR 424 (predication via a GPU resolve), Vulkan `vkCmdDrawIndirectCount` (count read by the device at execution).
5. Our own logs: runs 154835, 161653 (OCCLUSION-1 lines, frame lines), 152826 (per-kind card times), Tracy summaries
   gpustack2-prof-20261207-152840 and asksplit-prof-20261207-162534.

## Test run
- 16:49 queued, granted after the disk floor cleared; `tools\lock run --kind test --owner OCCLUSION-DEEP-1 -- cargo test --manifest-path
  build-occlusion-deep\Cargo.toml -p victory-gpu --lib -- occdeep:: indirect::tests::census_sources indirect::tests::warp_census
  indirect::tests::warp_a0_counts_and_rules`: **8 passed, 0 failed** (exit 0). The WARP tests ran: no `SKIPPED` line in the output.
  No compiler warning points at the new code.
- Must-fail: the WARP test asserts exact counts for planted empty work against work-carrying records, and against the old clamps
  (which must write no census word). So it fails if the census counts work as empty, misses a planted zero, or leaks into the off
  path. I did not run a separate mutation of the shader to watch it fail (not done; the assertions are exact equalities).
- Branch `max/occlusion-deep` at **ace6c4a4d**, queued: `merge_train.py add max/occlusion-deep --owner OCCLUSION-DEEP-1 --switch
  "VICTORY_OCCLUSION_DEEP=count"`. Target dir of `W\build-occlusion-deep` deleted after hand-back.
