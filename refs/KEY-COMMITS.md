# Key commits (references only, no code)

Code lives in the VIctory repositories under GPL-3.0-or-later with its authors' copyright. Dates are commit
author dates (PC clock). `repo` is the local clone that resolved the hash; the branch list is the first refs
that contain it at the snapshot. The full list of research refs is in [BRANCHES.tsv](BRANCHES.tsv).

| date | commit | author | subject | repo | contained in |
|---|---|---|---|---|---|
| 11-26 19:14 | `50c15a145` | readmet3xt-lab | Write-combined title memory: no write-back of shader writes, one mapped copy (switches) | ext/VIctory | fix/lazy-keep-ahead, pr-t58 (+99 more) |
| 11-30 06:32 | `a12a061a3` | Marsietiss | wc_no_back: the frame line goes out under the host's log target | ext/VIctory | codex/cull-readback, codex/freezebatch (+177 more) |
| 11-30 12:54 | `ece40e7d3` | lxcky77 | docs(zerocopy): add stage 2 pull-in-place design and refute | ext/VIctory | chezzuss/friend/lxcky77-zerocopy-stage2-design |
| 11-30 13:40 | `1a694be59` | lxcky77 | copyback_split: keep nanosecond fetch duration and clear pending on un-ended section drop | ext/VIctory | chezzuss/friend/lxcky77-zerocopy-copyback-counters |
| 11-30 13:40 | `203cb8780` | lxcky77 | inplace: gate private gpu_of off by default and fix tail clamp, refusal cache, and retired budget | ext/VIctory | chezzuss/friend/lxcky77-zerocopy-heaps, chezzuss/friend/lxcky77-zerocopy-stage1 |
| 11-30 13:40 | `69211a347` | lxcky77 | zerocopy_merge: remove dynamic uint4 indexing and global static counters for FXC cs_5_1 | ext/VIctory | chezzuss/friend/lxcky77-zerocopy-shader, chezzuss/friend/lxcky77-zerocopy-stage1 |
| 11-30 13:56 | `a3d274ad5` | Marsietiss | inplace: zero-copy stage 0 probes on the card (ignored tests) | ext/VIctory | exp/max-zerocopy0 |
| 11-30 13:58 | `bae627057` | lxcky77 | Merge Task C (Stage 1 hook points and indirect dispatch) into Stage 1 | ext/VIctory | chezzuss/friend/lxcky77-zerocopy-stage1 |
| 11-30 14:42 | `8e609265c` | Marsietiss | unified_back: copy-back by memory class (live, default 0) | ext/VIctory | codex/cull-readback, codex/freezebatch (+134 more) |
| 11-30 16:06 | `bd6e9a9fc` | Marsietiss | Merge the launch-time start state and the A/B run support into batch 11 | ext/VIctory | codex/cull-readback, codex/freezebatch (+133 more) |
| 11-30 17:55 | `98340e4b6` | Marsietiss | 0.4.5-dev.1: copy-back by memory class and 256 lists by default; held off under ray-traced lighting | ext/VIctory | codex/cull-readback, codex/freezebatch (+132 more) |
| 12-01 02:56 | `b55a6ec3f` | Marsietiss | inplace_land (private wire, W1): the launch switch, the registry of private allocations, the scope predicate | ext/VIctory | max/ab-ceiling, max/ab-ceiling2 (+11 more) |
| 12-01 03:24 | `deb166a9a` | Marsietiss | inplace_land (private wire, W2): the writer class of a declared write | ext/VIctory | max/ab-ceiling, max/ab-ceiling2 (+11 more) |
| 12-01 18:07 | `f186da0e3` | Marsietiss | S3: own_state, the ticket and block state model of the in-place store (pure, unwired) | ext/VIctory | max/c1-card, max/s5-fix (+2 more) |
| 12-01 18:36 | `4edfb1651` | Marsietiss | S2: supported table, refusals and preconditions; the levels gates, canary, one, eight named and refused | ext/VIctory | max/c1-card, max/s5-fix (+2 more) |
| 12-02 00:04 | `c980b1ed0` | Marsietiss | inplace_land: card test C1 (T1/T2/T4) on the host's own memory class | ext/VIctory | max/c1-card |
| 12-02 00:20 | `4f7145e` | Marsietiss | Comments: neutral wording for platform documentation references | ext/VIctory | mangrove/rtx5080/zerocopy-gate |
| 12-02 01:39 | `1ae06f579` | Marsietiss | release: the main launcher turns the hold-back on (VICTORY_LAZY_HOLDBACK=1) | ext/VIctory | rel/0.4.6-dev.1, chezzuss/rel/0.4.6-dev.1 |
| 12-02 07:43 | `c651a290e` | Marsietiss | low_l0_dma: real-card canaries for byte exactness and the flight snapshot | ext/VIctory | exp/arch1-canonical, max/copy-census (+14 more) |
| 12-02 08:27 | `2aca166cc` | Marsietiss | low_l0_dma: epoch count stage, ring attribution and the epoch classifier | ext/VIctory | exp/arch1-canonical, max/copy-census (+12 more) |
| 12-02 08:49 | `5fbeaad01` | Marsietiss | low_l0_dma: declare VICTORY_L0_RING_COUNT and VICTORY_L0_EPOCH_CLASS | ext/VIctory | exp/arch1-canonical, max/copy-census (+12 more) |
| 12-02 09:35 | `f3ba29f09` | Marsietiss | docs/contracts: establish the zero-copy contract (PB-1..22 + settled findings) | ext/VIctory | exp/arch1-canonical, max/copy-census (+12 more) |
| 12-02 10:19 | `dad541dc5` | Marsietiss | L0 prompt: send a submission's direct runs at once, ahead of its lists | ext/VIctory | exp/arch1-canonical, max/copy-census (+11 more) |
| 12-02 10:33 | `c98882eb2` | Marsietiss | low_l0_dma: fix prompt canary compile (owned readback return, fence type) | ext/VIctory | exp/arch1-canonical, max/copy-census (+11 more) |
| 12-02 13:02 | `32b6f0f8f` | Marsietiss | gpu_ro_leaves: GPU-read-only pieces are not fetched or landed (VICTORY_GPU_RO_LEAVES) | ext/VIctory | exp/arch1-canonical, max/copy-census (+6 more) |
| 12-02 13:07 | `0f59631f1` | Marsietiss | pace_count: count the title's run-ahead against the card (VICTORY_PACE_COUNT) | ext/VIctory | max/copy-census, max/count-launch (+4 more) |
| 12-02 13:07 | `7a0b755ef` | Marsietiss | pace_count: count the title's run-ahead against the card (VICTORY_PACE_COUNT) | ext/VIctory | max/pace-count |
| 12-02 13:42 | `c620c3311` | Marsietiss | wc bar: mode 3 size arm places large shader-written write-combined copies | ext/VIctory | max/ringbook, chezzuss/rtx5080/ringbook |
| 12-02 16:59 | `4161445d4` | Marsietiss | place onion: the card reads onion-class reservations in place | ext/VIctory | max/ringbook, chezzuss/rtx5080/ringbook |
| 12-02 20:48 | `b9704be09` | Chezzuss | Require immutable sources for direct L0 DMA | ext/VIctory | mangrove/codex/zero-copy-l0-heap-lifetime |
| 12-02 20:57 | `315d5d3c9` | Marsietiss | lean: machine-checked zero-copy contract formalization (PB-1..22) | ext/VIctory | exp/arch2-writer-aware, exp/freecam (+12 more) |
| 12-02 21:45 | `9207eb32a` | unknown | zero-copy: bound the L0 span by its exclusive end, correct the canary wording | ext/VIctory | exp/arch2-writer-aware, exp/freecam (+12 more) |
| 12-02 22:07 | `1cad87cb7` | Marsietiss | lean: publish the repaired regression suite and limits census | ext/VIctory | exp/arch2-writer-aware, exp/freecam (+12 more) |
| 12-02 22:12 | `c8ed98c73` | Chezzuss | Keep prepared L0 heaps alive through the consuming flight | ext/VIctory | mangrove/codex/zero-copy-l0-heap-lifetime |
| 12-02 22:25 | `8c2ad1e` | Marsietiss | zero-copy: extract the L0 span gate into a Verus-verified module (PB-14) | ext/VIctory | exp/arch2-writer-aware, exp/freecam (+12 more) |
| 12-03 03:55 | `5bb88d9` | Marsietiss | count: report the per-site and pair waits, and name the crash probe's limit | ext/VIctory | max/table-wait-count, mangrove/rtx5080/table-wait-count |
| 12-03 05:31 | `e88cd5a` | Marsietiss | heap_look_quiet: the heap pass's own look at a slot does not queue it for the next pass again (VICTORY_HEAP_LOOK_QUIET, launch, off) | ext/VIctory | max/perf-ports, mangrove/rtx5080/perf-ports |
| 12-03 06:10 | `66634149f` | Marsietiss | docs: measured on the 5080, the dual-view mechanism works and the epoch observer is mostly blind | ext/VIctory | zero-copy, mangrove/codex/zero-copy-l0-heap-lifetime (+1 more) |
| 12-03 06:15 | `76666320c` | unknown | probe: give the start latch back when the host does not exist yet | mangrove-zero-copy-audit | max/zc-ports |
| 12-03 07:13 | `6cd1a2a14` | Chezzuss | Remove redundant casts in L0 admission test | ext/VIctory | mangrove/codex/zero-copy-l0-heap-lifetime |
| 12-03 09:37 | `762dbbb` | Marsietiss | count: read the count's switches when the write-fault handler is installed, so the first read is never inside the handler | ext/VIctory | exp/arch2-writer-aware, exp/freecam (+7 more) |
| 12-03 16:28 | `4e2ba3e` | Marsietiss | docs: 2026-12-03 refresh census, the observed intra-frame hazard, four new open problems | mangrove-zero-copy-audit | docs/zc-update-1203, origin/zero-copy |
| 12-03 19:16 | `6ca32e5f4` | Marsietiss | ARCH-1: canonical backing experiment, whole-send direct send (VICTORY_ARCH1_DIRECT, off by default) | ext/VIctory | exp/arch1-canonical |
| 12-03 19:17 | `11119e449` | Marsietiss | watch: writer-aware 4 KiB guard parts for the 64 KiB guarded class (ARCH-2) | ext/VIctory | exp/arch2-writer-aware |
| 12-03 19:43 | `5586b39f0` | Marsietiss | ARCH-1: open the L0 heap on the whole-send population (size + address reachability fix) | ext/VIctory | exp/arch1-canonical |
| 12-03 20:09 | `5babc9abc` | Marsietiss | ARCH-1: open the L0 heap on the NON-UAV whole-send population (the dominant kind) | ext/VIctory | exp/arch1-canonical |
| 12-03 20:12 | `ec692cc2f` | Marsietiss | watch: the ARCH-2 canary tells a concurrent fault from a lost write | ext/VIctory | exp/arch2-writer-aware |
| 12-03 20:44 | `89835ff77` | Marsietiss | ARCH-1: open the L0 heap on the MIXED whole-send population (the GPU-RO exclusion hid it) | ext/VIctory | exp/arch1-canonical |
| 12-03 20:54 | `7f8478c02` | Marsietiss | watch: the ARCH-2 canary tells a whole-open race from a lost write | ext/VIctory | exp/arch2-writer-aware |
| 12-03 21:23 | `262946d03` | Marsietiss | Track shared guarded writes by backing generation | ext/VIctory | exp/arch2-writer-aware |
| 12-03 21:30 | `6bf276c59` | Marsietiss | ARCH-1 FIX-4: per-run heap on the whole-send copies whose whole span is not one private allocation | ext/VIctory | exp/arch1-canonical |
| 12-03 22:05 | `f46c3199f` | Marsietiss | Close backing exposure before taking shared pages | ext/VIctory | exp/arch2-writer-aware |
| 12-03 22:09 | `56ccff1a4` | Marsietiss | ARCH-1 FIX-5: let go of every overlapping L0 heap before any title free; the failed-free warning was a false alarm | ext/VIctory | exp/arch1-canonical |
| 12-03 22:55 | `4a7a9d50a` | Marsietiss | ARCH-1 B1: import the section-backed whole-send card copies as GPU heaps | ext/VIctory | exp/arch1-canonical |
| 12-03 23:48 | `5d9b56142` | Marsietiss | ARCH-1 B1-LEASE: read lease over the section direct reads; commit only imported sections | ext/VIctory | exp/arch1-canonical |
| 12-04 00:26 | `081003c0e` | Marsietiss | ARCH2: batch a refresh range's shared-block snapshots under one guards take (VICTORY_ARCH2_BATCH=1, off by default) | ext/VIctory | exp/arch2-writer-aware, exp/codex-arch2-vf2 |
| 12-04 01:08 | `7dc3d010a` | Marsietiss | ARCH-1 LEASEFIX: import the pool's reserved sections on a committed view (address API) | ext/VIctory | exp/arch1-canonical |
| 12-04 01:34 | `eab28613d` | Marsietiss | ARCH-1 LEASE: resume the faulting store when the page is writable after lease release | ext/VIctory | exp/arch1-canonical |
| 12-04 01:39 | `44c883992` | Marsietiss | ARCH2: a clean shared block costs one lock-free version check (VICTORY_ARCH2_VERFAST=1, off by default) | ext/VIctory | exp/arch2-writer-aware, exp/codex-arch2-vf2 |
| 12-04 01:45 | `53b97effd` | Marsietiss | ARCH-1 LEASE: reference-count page protection across overlapping leases; orphan safety net | ext/VIctory | exp/arch1-canonical |
| 12-04 02:09 | `2a1859b7b` | Marsietiss | ARCH-1 LEASE: look up holders by view address; protect views mapped under a lease; host writes wait; stage judged samples under the lease | ext/VIctory | exp/arch1-canonical, exp/codex-b1-lease (+1 more) |
| 12-04 02:29 | `846c753e5` | Marsietiss | ARCH2-VERFAST: still_closed always locks; the canary keeps the fast path on and re-checks 1 in N hits | ext/VIctory | exp/arch2-writer-aware, exp/codex-arch2-vf2 |
| 12-04 02:53 | `ca41eb564` | Marsietiss | Keep host writes exclusive with section read leases | ext/VIctory | exp/codex-b1-lease, exp/codex-b1-rev |
| 12-04 03:34 | `176eb3dc9` | Marsietiss | Publish deferred read leases before recording copies | ext/VIctory | exp/codex-b1-rev |
| 12-04 03:46 | `601b701b2` | Marsietiss | ARCH2-VERFAST: correctness arm requires a positive judged count | ext/VIctory | exp/codex-arch2-vf2 |

Not resolvable locally:
- `c7a5bb0`, head of `codex/zero-copy-op1-op8-followup`: preserved in the private remote as `archive/public-mangrove/*`.
- `df08f665` in run 20261202-070512 is an executable hash, not a commit.
- `c8ed98c73`, `b9704be09`, `6cd1a2a14` (Chezzuss) are on fetched `codex/zero-copy-l0-heap-lifetime` refs.
| 12-05 04:20 | `e3de1549f` | Marsietiss | UMA-POSITIVE-1: section admission levers and record-time lease reap (all off by default) | ext/VIctory | exp/codex-full-arch |
| 12-05 04:21 | `b61026de3` | Marsietiss | UMA-POSITIVE-1: name the contract rules the levers keep (comment only) | ext/VIctory | exp/codex-full-arch |
| 12-05 05:07 | `83c6742ce` | Marsietiss | DIRECT-NO-MIRROR-1: skip the title->mirror refresh copy of plain-copy card copies (VICTORY_DIRECT_NO_MIRROR, off = today) | ext/VIctory | exp/codex-full-arch |
| 12-05 18:11 | `047a7f0b3` | Marsietiss | Observe ARCH-2 batch path in byte canary | ext/VIctory | exp/codex-full-arch |
| 12-05 18:16 | `b981b8c12` | Marsietiss | Port independently gated presentation and visual corrections | ext/VIctory | exp/codex-full-arch |
| 12-05 18:11 | `9db957dc7` | Marsietiss | Observe ARCH-2 batch path in byte canary | ext/VIctory | exp/codex-full-arch |
| 12-05 18:16 | `266780d00` | Marsietiss | Gate heap twin on effective submission ordering | ext/VIctory | exp/codex-full-arch |
| 12-05 18:16 | `105bb608a` | Marsietiss | Bind structured pool views through extra heap buffers | ext/VIctory | exp/codex-full-arch |
| 12-05 18:16 | `adc94a319` | Marsietiss | Integrate UMA admission levers and record-time lease reap | ext/VIctory | exp/codex-full-arch |
| 12-05 18:19 | `a8e8967b9` | Marsietiss | DIRECT-NO-MIRROR-2: finish the no-mirror send (B1 lease gate, echo/writer/twin refusals) and arm a cheap poison check with a positive control | ext/VIctory | exp/codex-full-arch |
| 12-05 18:23 | `310daeb7e` | Marsietiss | Count only extra buffers that replaced the original view | ext/VIctory | exp/codex-full-arch |
| 12-05 18:23 | `1a240eaef` | Marsietiss | Cover both BATCH byte-canary paths | ext/VIctory | exp/codex-full-arch |
| 12-05 18:23 | `2d6330b17` | Marsietiss | Report when DXGI accepts a tearing present | ext/VIctory | exp/codex-full-arch |
| 12-05 18:21 | `dd2a017e0` | Marsietiss | Keep ARCH-2 batch and epoch reads ordered with writes | ext/VIctory | exp/codex-full-arch |
| 12-05 18:32 | `20f8b4adc` | Marsietiss | FULL-ARCH-1: merge exp/arch2-fix (dd2a017e0) into the integration branch | ext/VIctory | exp/codex-full-arch |
| 12-05 18:32 | `39047ea23` | Marsietiss | FULL-ARCH-1: merge exp/direct-no-mirror (a8e8967b9) into the integration branch | ext/VIctory | exp/codex-full-arch |
| 12-05 18:32 | `48b7419ee` | Marsietiss | FULL-ARCH-1: epochs::Table::last outside cfg(test) (arch2-fix's ARCH-2 byte canary reads it in release builds) | ext/VIctory | exp/codex-full-arch |
| 12-05 18:37 | `d48a731c5` | Marsietiss | FULL-ARCH-1: print the B1 section and DIRECT-NO-MIRROR lines outside late_line | ext/VIctory | exp/codex-full-arch |
| 12-05 18:39 | `b405f8509` | Marsietiss | Launchers: VICTORY_OWN_CPUS off by default (user, 12-05) | ext/VIctory | exp/codex-full-arch |
| 12-05 19:09 | `95ed9599a` | Marsietiss | FULL-ARCH-1: alias extra buffers count why a structured view falls back | ext/VIctory | exp/codex-full-arch |
| 12-05 18:31 | `548b5bba0` | Marsietiss | FA-TWIN-SYNC-2: heap twin sync timing (Darner's) with the ordering kept under late submission | ext/VIctory | exp/twin-sync |
