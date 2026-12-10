# ARCH-1: canonical backing for the whole-send population (experiment, approach c)

Architecture research sub-agent (T3 thread 8e462611), 2026-12-03. Branch `exp/arch1-canonical`,
worktree `W\build-arch1`, base `max/substrate-wire` fc1b8ebae (the zero-copy substrate line: it
carries the proven L0 heap-open + direct-send mechanism, the GPU_RO_LEAVES fix 32b6f0f8f, and the
prompt canary; the whole-send counters exist on it). Switch `VICTORY_ARCH1_DIRECT` (launch, default
0 = byte-identical old path; needs `VICTORY_LOW_L0_DMA=1`). Experiment, NOT production: off by
default on an isolated branch, correctness gates are for production admission (CONDUCTOR directive).
No game launched, no push. Code lines below are at this branch's head unless marked (base).

Sources used (CLAUDE.md holy-grail): graphify-code (`query l0` -> l0_span_allowed / try_open_low_l0_dma
/ card_l0_dma_allows / Prelude, confirmed in the worktree); contracts `docs/contracts/` LD + MEM + CP
(kit 10.0.26100.9661, checked paraphrases, not re-opened); `zc-docs/docs/zero-copy-findings.md` +
`zero-copy-open-problems.md`; COPYBACK-WHY-1, COPYBACK-SRE-1 + REFUTE-A/B, RING-PUTBACK-1,
PB23-TITLE-SYNC-1, ARCH-PARKED-1; WORKBOARD tail + topic grep; MAX-MORNING. Exa NOT used: every
question is our own code, log and console contract, which the graph, contracts and worktree answer;
no driver/D3D12 behaviour was guessed (the one D3D12 fact, CopyBufferRegion from an opened heap, is
the proven L0 path, send.rs:937). Labels: KIT / MEASURED / CODE / DERIVED / GUESS; classes H_Lim /
I_Lim / U_Lim per CLAUDE.md. Nothing here is declared hardware-impossible.

---

## 0. The bet, and the binding steer

**The bet (brief).** Our frames are CPU-bound (preparing 20-24 ms, copies 9-12 ms) while the GPU is
busy < 1 ms/frame. We spend ~28.8 MB/frame of real CPU traffic re-sending whole title ranges to card
copies (`keep_stores=0` whole sends), plus copy-back, to keep redundant representations coherent.
Instead of optimizing those copies, eliminate their reason to exist: let the card read the title's
own memory directly as the canonical backing. The L0 / opened-existing-heap mechanism is already
proven on the 5080 (run 070512: 1 heap on the 27 MiB GPU-read-only ring, 3.9 MB/frame direct, card
byte-exact PASS). The GPU has huge idle headroom, so slower GPU access over PCIe to system memory may
be cheap compared to CPU copies. **Question: for the whole-send population, can direct GPU access to
title memory replace the send, and what does it cost and break?**

**The user steer (binding, 2026-12-03).** Do not park the architectural objective on the economics of
compare-then-copy. Investigate how to eliminate the need to inspect and transfer those bytes
altogether. The census establishes redundancy (~41-47 MB/frame copied, ~39-44 MB unchanged, ~370-435
copy ops/frame, ~20x potential traffic reduction), NOT recoverable frame time. Three approaches:
(a) compare-then-copy still reads memory to decide and may save little; (b) writer-aware tracking
knows what changed without scanning; (c) canonical shared backing removes the need to synchronize
separate copies at all. (a)'s small saving sets no ceiling for (b) or (c). Reject individual
mechanisms where warranted, but preserve the objective. Even if removing the transfers alone saves
little wall-clock, removing the machinery that requires them (shadows, guards, compares, sends,
copy-back merges) may be worth far more: credit that as eliminated work categories, not only ms.

**This experiment is approach (c).** The card reads title memory directly through the proven L0 heap,
so the send machinery loses its reason to exist for the whole-send population. It is the first
concrete step (the send half); section 5 credits the categories, section 6 gives the route to the
refresh half (B3) and the full machinery removal. It is NOT approach (a): no compare-then-copy is
added; the reset-safe changed-dword send of COPYBACK-SRE-1 2A (approach a) is left parked, and its
~1.5-5 ms band sets no ceiling here.

---

## 1. What exists today (the L0 substrate), file:line

- `VICTORY_LOW_L0_DMA` (shadow.rs:1042 `low_l0_dma`, launch_var :1059 base): a heap the device opens
  on the title memory itself (`inplace::place_part` inplace.rs:120 -> `open` From::Part :225,
  `OpenExistingHeapFromAddress1`), and a buffer placed in it. Dirty runs >= 512 B (`L0_RUN_MIN`
  shadow.rs:1038 base) go straight from that heap to the card's side by `CopyBufferRegion`
  (send.rs:937), instead of through the submission's upload memory.
- The open gate `try_open_low_l0_dma` (shadow.rs:1432): needs `len >= L0_DMA_MIN` (16 MiB, :1034
  base), `start < 2^32`, and the memory private committed whole RW (`inplace::private_whole`
  inplace.rs:732: MEM_PRIVATE + MEM_COMMIT + PAGE_READWRITE, one VirtualQuery region covering the
  span). A shader-writable buffer (`allow_uav`) opens only if some part is GPU-RO
  (`buffer_has_gpu_ro` :1741 base); the per-run fallback (`try_open_low_l0_dma_on` :1458) picks the
  largest GPU-RO private run. A post-open watch probe fails closed on a silent watch.
- The per-run gate `l0_run_allowed` (shadow.rs:1710) / `card_l0_dma_allows` (:8485): a run goes
  straight only if `gpu_ro || (!allow_uav && !written)`, not `changes_only`/`send_changed`, and inside
  the opened span. So a GPU-writable buffer's non-GPU-RO runs (the whole-send population) are REFUSED
  today; they go the CPU way.
- The send (send.rs): `prepare` (:792 base) lays out each copy's dirty runs; `l0_runs` go direct,
  the rest go to `moves` (:846 base) = a CPU memcpy from the copy's CPU side `card_data()` (= R3,
  `Shadow.data`) into the submission's upload arena `memory.data`; `take` (:870 base) runs those
  memcpys; `Own::record` (:894 base) issues `CopyBufferRegion` upload->card (:920 base) for `runs`
  and title-heap->card (:937) for `l0_runs`.
- The refresh (the OTHER CPU copy layer): `copy_now` (shadow.rs:8225) does `copy_mapped`
  (host.rs:15919) title memory -> R3 (`Shadow.data`), then `card_changed` marks the range dirty for
  the send. `take_now` (:8147) is the changed-dword variant (`word_runs` :4665), taken only when
  `changes_only || send_changed || (ub_left && UNIFIED_KEEP_STORES.on())`.
- Proven on the 5080: run 070512, 1 heap on the 27 MiB GPU-RO ring, 3.9 MB/frame direct, counters 0,
  card byte-exact PASS (MAX-MORNING 08:3x). Correctness blockers on the ring: PB-23 flight snapshot
  (road quilt, card canary FAIL) and RING-PUTBACK-1 lost title writes (CONFIRMED by code).
- `VICTORY_GPU_RO_LEAVES` (32b6f0f8f, shadow.rs:1687 base): GPU-RO pieces are not fetched or landed
  (the put-back fix for the ring). `refresh_from_writers` (host.rs:5445, B1 ALREADY BUILT, off by
  default): serves a refresh under another copy's writes by a card-to-card copy from the writer.
  MAX: keep it at 1, as measured (run 162631 moved 15.0 refreshes/frame, 217.6 KB in 28.5 card copies).

Two canonical backings exist (COPYBACK-SRE-1): title memory R1 (canonical for CPU-observable bytes,
LD-A1) and the card resource R2 (canonical for GPU-written bytes left under `unified_back=1`). R3
(`Shadow.data`) is the CPU mirror of a card copy: upload staging AND the landing's "before" baseline.
The redundancy is that we keep R1/R2/R3 in step by moving bytes instead of making them views of one
backing.

---

## 2. The target class (biggest by bytes) and the two CPU copy layers

**The whole-send population.** `unified_pieces` (shadow.rs:6499) sets `ub_left` (:6553 region) when a
non-GPU-RO piece is LEFT on the card under `unified_back=1` (`memclass::leaves` memclass.rs:435). With
`unified_keep_stores=0` (default), `take_now`'s changed-dword filter fails, so `copy_now` refreshes the
range WHOLE and `card_whole_over_left` (memclass.rs:589) counts it. MEASURED (run 162631, COPYBACK-WHY-1
sec 2): **219.8 runs, 28798 KB (~28.8 MB)/frame sent whole to card copies with writes left**; 93% of
the 30.6 MB actually sent up, 47% of the 60.6 MB the frame line calls copies. These are WC
(write-combined, GPU-writable) card copies, NOT GPU-RO, so the strict L0 gate refuses them today.

**Two distinct CPU copy layers (CODE):**
1. REFRESH: title memory R1 -> CPU mirror R3 (`copy_now` shadow.rs:8225, `copy_mapped` host.rs:15919).
2. SEND-STAGING: R3 -> upload arena (`moves` send.rs:846 base), then upload -> card R2 DMA (:920 base).

**The census (MAX input, user-supplied, ~24 fps, per second of play) is layer 1 (REFRESH):**
- Row 1: whole 64 KiB guarded blocks, 230-290 MB/s, 3,300-4,100 calls/s, 92.6-96.7% of 4 KiB pieces
  unchanged. These are guarded SECTION VIEWS.
- Row 2: other runs (kernel-tracked, already 4 KiB), 765-830 MB/s, 5,550-6,350 calls/s, 94.9-95.2%
  unchanged. These are write-watched PRIVATE substrate runs; pages are written with the SAME values,
  so finer tracking cannot fix this row.
- ~1 GB/s (~40 MB/frame) of CPU copying keeps a copy equal to a source that did not change.

---

## 3. The experiment (VICTORY_ARCH1_DIRECT=1)

**What it does.** Admits the whole-send population to the SAME proven L0 direct path:
- Heap open relaxation (`try_open_low_l0_dma` shadow.rs:1432): a GPU-writable buffer with no GPU-RO
  part (a whole-send candidate) opens a heap on its title memory when the experiment is on. The open
  still requires private committed whole RW (fail-closed otherwise); the eligibility counters report
  what opened vs refused.
- Gate relaxation (`l0_run_allowed` :1710 gains `arch1_whole`; `card_l0_dma_allows` :8485 computes
  `arch1_whole = arch1_direct() && ub_left`): the whole-send run is admitted even though it is not
  GPU-RO. It goes direct via `CopyBufferRegion` title-heap -> card (send.rs:937), so the SEND-STAGING
  memcpy (R3 -> upload, send.rs:846) is skipped for it and the upload DMA is replaced by one GPU read
  of title memory.
- Counters `ARCH1_STATS` (shadow.rs, `arch1_stat`): BYTES/RUNS per frame (the whole-send bytes routed
  direct BECAUSE of the experiment, i.e. the upload half eliminated, counted only when `arch1_whole
  && !gpu_ro` so the pre-existing GPU-RO direct bytes are not double-counted); OPENED/OPENED_BYTES/
  REFUSED_NOT_PRIVATE/REFUSED_HOST since start (the eligibility answer).
- Print: "ARCH1 whole-send direct per frame (VICTORY_ARCH1_DIRECT=1): ..." (host.rs, beside the
  L0_DMA line).

**What it KEEPS.** The title -> R3 refresh (`copy_now` shadow.rs:8225). R3 is the landing's "before"
baseline; removing it is blocker B3 (section 6). So this experiment removes the SEND-STAGING layer,
not the REFRESH census rows. Section 4 states this precisely.

**Off = byte-identical.** `arch1_direct()` false -> `arch1_whole` false -> `l0_run_allowed` is exactly
the strict rule (pinned by the T4 boolean-grid test `the_span_rule_is_exactly_the_old_rule_for_a_whole_buffer_heap`,
which now passes `arch1_whole=false`), and `try_open_low_l0_dma` keeps the GPU-RO refusal. The new
counters are not incremented and the ARCH1 line is not printed.

**Divergence witness (canary).** Reuses the proven prompt canary `VICTORY_L0_PROMPT_CANARY`
(send.rs:419 `canary`, `prompt_matches` shadow.rs:1592 base): at record it samples each direct run's
title bytes; after the prompt fence it reads the card destination back and counts runs whose bytes
differ (CANARY_MISMATCH). That is exactly "what the GPU read vs what the card copy would have had"
(the CPU whole-send delivers title-as-of-prepare; the direct DMA delivers title-as-of-execution). The
GPU-RO ring is the byte-exact control (MEASURED run 070512), so new mismatches under the experiment
are attributable to the whole-send routing (the PB-23 epoch trade). The canary stalls the submitting
thread: a canary arm is diagnostic, its ms is NOT creditable; a separate canary-OFF arm at matched
draws gives the frame ms.

**Tests (built).**
- `arch1_admits_the_whole_send_run_the_strict_gate_refuses` (pure): a shader-writable, written,
  non-GPU-RO run is refused with `arch1_whole=false` (MUST FAIL off control) and admitted with
  `arch1_whole=true`; no heap / past-the-copy / changes_only / send_changed still refuse.
- `arch1_opens_a_whole_send_buffer_and_counts_the_eliminated_bytes` (WARP): a GPU-writable private
  whole-send buffer's open is counted as an eligibility candidate (OPENED positive control); a
  `ub_left` card copy over it admits the whole-send run with the experiment on and counts 4096
  eliminated bytes (MUST FAIL), and the strict gate refuses the same run with it off (MUST FAIL).
  CORRECTION (finisher, 19:1x): the draft said this test asserts the buffer "opens nothing off".
  That is false at the WARP entry: the GPU-writable open refusal lives in the OUTER
  `try_open_low_l0_dma` (shadow.rs:1438, host-gated, not reachable from a WARP test), while
  `try_open_low_l0_dma_on` opens any single private whole run regardless of the experiment
  (`warp_opens_a_whole_private_buffer_with_off_zero` pins this). The off must-fail is therefore the
  GATE (here and in the pure test), not the open; the test was corrected to pin the OPENED counter
  and the gate, and the false `is_none()` off-control assertion was removed. The production open
  refusal (outer, off = byte-identical) is pinned by code + the T4 grid, not by a WARP open.
- The T4 grid pins off = the strict rule over every boolean combination.
- check.py (both new tests ran and passed: `shadow::fox_zerocopy_tests::arch1_admits...` ok,
  `shadow::l0_dma_tests::arch1_opens...` ok; shadow 118 passed / 0 failed / 1 ignored, 181.74 s):
  `- 19:16 CHECK build-arch1 fc1b8ebae+dirty vs base 60d33ed60: unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 118/0; ladder 0/0 (NO TESTS RAN); cpuonly_count 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 0/0 (NO TESTS RAN); NO NEW FAILURES; log check-logs\20261203-184933-build-arch1.log`
  (the NO TESTS RAN groups are modules absent on this substrate-wire base, not a regression; the
  checked tree fc1b8ebae+dirty is the content committed as 6ca32e5f4).

---

## 4. Which census rows this removes, and whether the CPU side is still needed (MAX's question)

**Which row the experiment class removes (MB/s).** `VICTORY_ARCH1_DIRECT=1` removes the SEND-STAGING
layer (R3 -> upload arena, send.rs:846 base) for the whole-send population: ~28.8 MB/frame of CPU
memcpy (~0.69 GB/s at 24 fps), and replaces the upload -> card DMA with a title -> card DMA. This is a
THIRD CPU-traffic layer, distinct from the two REFRESH census rows. **It does NOT remove census row 1
or row 2** (title -> R3, ~1 GB/s): the refresh is kept as the landing baseline. The card-copies line's
"MB sent up" (send.rs STATS[0], the `moves` bytes) drops by the ARCH1-routed share; the unified line's
"sent whole to card copies with writes left" (`card_whole_over_left`, counted at `copy_now`) stays
~28.8 MB because the refresh still runs. ARCH1 BYTES is the send-direction elimination witness.

**The REFRESH rows are removed by the full canonical backing (B3), not by this experiment.** Row 2
(kernel-tracked private substrate, 765-830 MB/s) is the heap-OPENABLE class (`private_whole` takes
private committed RW); skipping its title -> R3 refresh for LEFT pieces removes it. Row 1 (guarded
section views, 230-290 MB/s) is NOT openable as a heap (`private_whole` refuses non-MEM_PRIVATE); it
needs the section-holder substrate (B1). So the experiment's openable population corresponds to row 2,
and the refresh-row prize is B3's, gated on B1 for row 1.

**Is the CPU side (R3, `Shadow.data`) still needed for anything else? YES (CODE, file:line):**
- The landing's "before" baseline: `card_merge_relay` (shadow.rs:8794) compares the fetched card bytes
  against `held` = R3 and puts only the changed dwords; `land_card` (:8994) -> `land::piece` ->
  `safecopy::merge`. R3 is the "before" that tells a shader write from a title byte (RING-PUTBACK-1
  step 1).
- The changed-dword compare base: `word_runs` (shadow.rs:4665) in `take_now` (:8147) diffs title vs
  R3. Only on the `changes_only || send_changed || (ub_left && keep_stores)` path, NOT the whole-send
  default, but it is why R3 exists for kept-stores copies.
- The title-wins merge: `merge_under_writes` (shadow.rs:7381) keeps title bytes the card had not
  received; it reads R3/title.
- upcheck (diagnostic, off by default) snapshots R3.

**For a LEFT whole-send piece (no landing, keep_stores=0), NONE of these run.** R3 is then pure upload
staging, and with the send routed direct from title memory R3 is unnecessary: the refresh CAN be
skipped (B3). The blockers to skipping it are ordering and short runs (B3, section 6), not a hardware
wall. This is the route to removing census row 2 and the refresh shadow category.

---

## 5. Eliminated work categories (the user steer: credit beyond ms)

Approach (c) removes the machinery that requires the transfers, not just fewer bytes:

| category | today | =1 (built) | full (c) (B3+B1) |
|---|---|---|---|
| upload staging (R3 -> upload memcpy + arena) | ~28.8 MB/frame, ~220 runs | ELIMINATED for the whole-send population (direct title -> card DMA) | eliminated |
| upload DMA (upload -> card) | PCIe from the upload arena | replaced by a title -> card DMA (GPU idle headroom) | same |
| refresh shadow R3 (title -> R3) | ~40 MB/frame, ~1 GB/s census | KEPT (landing baseline) | ELIMINATED for LEFT pieces (B3); row 1 needs B1 |
| compare (word_runs / upcheck) | per changed-dword copy | not on the whole-send default | unnecessary for LEFT pieces (no baseline) |
| copy-back merge (card_merge_relay / land_card) | per landed piece | unchanged | ELIMINATED for LEFT pieces (nothing to land) |
| guard (write tracking for the send) | per guarded block | unchanged | removable where the card reads title directly (no send to track for) |

- =1 credits: the **upload-staging category** gone for the whole-send population (~28.8 MB/frame,
  ~0.69 GB/s of CPU copying, ~220 copy ops/frame), and a **new capability shown**: the 5080 DMAs a
  GPU-WRITABLE whole-send buffer's title memory directly to the card (beyond the GPU-RO ring), with
  byte-exactness measured by the canary.
- The full (c) credits: the **refresh shadow, compare, copy-back merge and guard** categories gone for
  LEFT pieces. The census redundancy (~39-44 MB/frame unchanged, ~20x potential traffic reduction) is
  the architectural prize: the canonical backing removes the need to synchronize separate copies AT
  ALL. Even if the frame-ms is small (the GPU is idle, the relay lands beside prep, copy-back is not
  frame-critical in run 162631), removing the machinery is the win the directive asks to credit.
- This is approach (c), NOT (a). The compare-then-copy saving (COPYBACK-SRE-1 2A's ~1.5-5 ms band,
  REFUTE-B sec 1) sets NO ceiling for (c). The objective is preserved even where a single mechanism
  (the =2 refresh-skip as built this round) is rejected for entanglement (B3).

---

## 6. Blockers, classified 1-5 (directive), each with a research route (do not stop at the blocker)

Class key: 1 fundamental hardware limit (H_Lim, proven), 2 implementation limit (I_Lim), 3 insufficient
measurement (U_Lim), 4 unfavourable economics under the current implementation (I_Lim), 5 architectural
impossibility (H_Lim, proven). **No blocker below is class 1 or 5.** The 5080 opens heaps on private
title memory and DMAs byte-exact (MEASURED run 070512); every blocker is implementation/understanding.

**B1 (class 2, I_Lim): GPU-writable heap open + guarded-view openability.** The strict gate refuses
`allow_uav` without GPU-RO; =1 relaxes it. But `private_whole` (inplace.rs:732) requires MEM_PRIVATE +
MEM_COMMIT + PAGE_READWRITE, so guarded SECTION VIEWS (census row 1) refuse the open. Route: =1's
OPENED/REFUSED_NOT_PRIVATE/REFUSED_HOST counters measure the eligible population on the real rig; row 1
needs the section-holder substrate (`inplace::open_section` on a SEC_COMMIT section, the MEM-A15
view-protection fix xmem.rs:2275, WT-A9 cross-view write tracking, physical-page identity
`inplace::pages_of`/`has_alias`). That is ARCH-PARKED-1 item C / B2, not a hardware wall. The
experiment fail-closes (a refused buffer keeps the CPU path), so it is safe to run and reports the
eligibility split rather than stopping.

**B2 (class 2/3, I_Lim/U_Lim): PB-23 epoch (the direct read sees title at execution).** The DMA reads
title memory when the submission runs, not when it was prepared (CP-A25 weaker). The title's frame
events are clock ticks by default (`throttle::frame_wait` throttle.rs:606 base, level 0), so it can run
ahead and reuse a slot before the card reads it -> newer-epoch bytes (the road quilt). Route: the
prompt canary MEASURES the divergence (CANARY_MISMATCH, ring as the byte-exact control); the
faithful-origin design (GX21-FAITHFUL-ORIGIN-1, ARCH-PARKED-1 item F) makes the live read legal without
a snapshot by tying origin N+P to frame N's flip. =1 runs with `VICTORY_L0_EPOCH_CLASS` OFF (mutable
sources admitted) to measure the trade; with it ON the whole-send fails closed to the snapshot (0
elimination), which is the safe PB-23 behaviour and a control arm. Frame pacing is SILENT in the
contracts, so a DEFAULT change needs the user's sign-off; an off-by-default experiment does not.

**B3 (class 2, I_Lim): the refresh shadow R3 is the landing baseline (the refresh-row prize).**
Skipping title -> R3 (`copy_now` shadow.rs:8225) to remove census row 2 is blocked by: (i) the refresh
(prep) precedes the left/landed decision (`unified_pieces`, submission), so at refresh time we do not
know which pieces will be left; (ii) short runs (< 512 B, `L0_RUN_MIN`) go through `moves`/pairs
(R3 -> upload), needing R3 current; (iii) the landed subset (alias-guarded) needs R3 for the title-wins
merge. Route (the smallest next experiment, `VICTORY_ARCH1_DIRECT=2`): skip `copy_mapped` in `copy_now`
for `ub_left` copies with an L0 heap, still `card_changed` (mark dirty) so the send routes direct;
route ALL their runs direct (bypass `L0_RUN_MIN` for arch1 copies in send.rs `prepare`) so no `moves`
reads stale R3; carry the left/landed decision to the refresh OR refresh R3 lazily at landing for the
landed subset only; add an arch1 put-back counter at `land_card`/`card_merge_relay` to surface B4.
Must-fail: a LEFT piece's card bytes == title bytes after the direct send with R3 unread; a LANDED
piece's title-wins merge still correct; a short run still reaches the card. This removes census row 2
for the population and the refresh-shadow category. Rejected AS BUILT THIS ROUND for entanglement
(ordering + short runs + put-back), NOT as a direction; the route is precise and buildable next.

**B4 (class 2, I_Lim): RING-PUTBACK lost title writes on the landed subset.** With L0 the card holds
title bytes newer than `held` (R3) wherever the title wrote between refresh and execution; the landing
merge reads them as shader writes and puts them back over newer title writes (RING-PUTBACK-1, MEM-7 /
PB-23). `GPU_RO_LEAVES` fixes it for GPU-RO pieces; the whole-send is GPU-writable, so it does not
apply. =1 keeps the refresh (R3 = title-as-of-prepare), so the divergence is bounded by the
prepare->execution window and confined to the alias-guarded landed subset (most whole-send pieces are
LEFT under unified_back=1, not landed). Route: a land-time skip for arch1 whole-send pieces whose card
content came from the title DMA (carry the decision, not a new class read, per GPU_RO_LEAVES' refute A
P1-1), or confine direct routing to LEFT pieces (B3). Must-fail: a title write made after the DMA
survives the landing (the RING-PUTBACK-1 must-fail, extended to the arch1 class). The prompt canary
surfaces the send-side divergence; an arch1 put-back counter (B3) surfaces the landing-side.

**B5 (class 2, I_Lim): the alias second copy ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)) and the LD-A23 layout gate.** The whole-send
population overlaps alias-guarded copies (`unified_shared` shadow.rs:6582, `others_hold` :10437). B1
(`refresh_from_writers` host.rs:5445) ALREADY serves the second copy card-to-card from the writer; MAX:
keep it at 1 as measured. Its feasibility blocker is the LD-A23 layout gate (a raw CopyBufferRegion
between a tiled texture and a linear buffer corrupts, COPYBACK-SRE-REFUTE-A P1-3). Route: extend
`refresh_from_writers` with the dimension/format/layout gate and count its refusal share (ARCH-PARKED-1
item C smallest alternative 2); do NOT build a second B1 path. The one-holder version (B2) needs
physical-page identity + MEM-A15 + WT-A9 (the section-holder substrate), parked behind that, not H_Lim.

---

## 7. What a run should read (log lines), and the config

Config (MAX runs it; the agent never launches): `VICTORY_LOW_L0_DMA=1`, `VICTORY_ARCH1_DIRECT=1`,
`VICTORY_UNIFIED_BACK=1`, `VICTORY_UNIFIED_KEEP_STORES=0`, `VICTORY_REFRESH_FROM_WRITERS=1` (pinned to
the measured value), `VICTORY_L0_PROMPT=1` + `VICTORY_L0_PROMPT_CANARY=1` for the divergence arm
(stalls; ms NOT creditable), `VICTORY_L0_EPOCH_CLASS` OFF. Shop front (-2029.14,-5326.99,5.98,0) noon
256 lists data-9376, camera held, recorder on, GAME-LOCK, stop when answered. A canary-OFF arm at
matched draws gives the frame ms (both arms picture-gated; memory: compare correct work against
correct work). NOTE: the substrate rig's all-on my-settings.txt runs UNIFIED_BACK=0 (ub_left never
set, whole-send population absent); the experiment needs UNIFIED_BACK=1 (the release config), so move
the rig my-settings aside or use a release-config folder.

Lines that answer it:
- "ARCH1 whole-send direct per frame (VICTORY_ARCH1_DIRECT=1): X MB in Y runs ... a heap opened on N
  whole-send candidates (M MB), refused P not private committed whole ... and Q by the host" (host.rs).
  X = the upload half eliminated (MB/frame); N/P/Q = the eligibility split (B1).
- "card copies ... MB sent up" (send.rs STATS[0]): drops by the ARCH1-routed share (the upload is
  replaced by the direct DMA). The elimination witness.
- "L0_DMA per frame": total direct MB (ring + whole-send); the ring share is the byte-exact control.
- The prompt canary line: CANARY_RUNS / CANARY_MISMATCH (B2 divergence; new mismatches over the ring
  control are the whole-send epoch rate).
- "unified memory per frame ... sent whole to card copies with writes left" (`card_whole_over_left`):
  stays ~28.8 MB (the refresh still runs; B3 removes it). INDIRECT_LARGEST is the reset canary (the
  whole-send is reset-safe by construction; the direct DMA delivers the title's current bytes).

Interpreting zeros (CONDUCTOR reachability / vacuous-zero): ARCH1 BYTES > 0 with OPENED > 0 = the
mechanism EXECUTES on the shipping config (positive control). ARCH1 BYTES = 0 with OPENED = 0 and
REFUSED_NOT_PRIVATE > 0 = the whole-send population is guarded views (row 1), not openable as a heap
(B1) -> a finding and the precise next step (the section-holder substrate), NOT a failure of the
direction. ARCH1 BYTES = 0 with OPENED > 0 = the gate refused (ub_left not set -> UNIFIED_BACK=0, or
EPOCH_CLASS on -> mutable fails closed): check the config. A canary CANARY_MISMATCH = 0 must distinguish
no-divergence from no-observation: CANARY_RUNS > 0 proves the observer ran; the ring control must be
byte-exact in the same run.

---

## 8. What counts as success (beyond ms)

- **Eliminated work category:** the upload-staging shadow -> upload copy + its arena for the whole-send
  population, ~28.8 MB/frame (~0.69 GB/s at 24 fps, ~220 copy ops/frame), shown by ARCH1 BYTES > 0 and
  the card-copies "sent up" drop. The GPU DMA reads title memory directly into idle headroom.
- **New capability shown:** the 5080 opens a heap on a GPU-WRITABLE whole-send buffer's private title
  memory and DMAs it byte-exact to the card (beyond the proven GPU-RO ring), with the divergence rate
  measured by the canary.
- **Enabling mechanism:** the canonical-backing path for the whole-send population. B3 (refresh skip)
  removes census row 2 + the refresh-shadow category; B1 (section-holder) opens row 1; the full (c)
  removes the refresh / compare / copy-back-merge / guard machinery for LEFT pieces. The ~20x traffic
  reduction potential (census redundancy) is the architectural target; =1 is the first concrete step.
- **ms is NOT the primary credit** (the GPU is idle, the relay lands beside prep, copy-back is not
  frame-critical in run 162631). A matched-draws A/B (canary off, both arms picture-gated) gives the
  frame ms; the census redundancy and the eliminated categories are the prize the directive asks for.
- **The objective is preserved** even though the =2 refresh-skip mechanism is rejected as built this
  round (B3 entanglement): the route is precise and buildable next, and no blocker is class 1/5.

---

## 9. Release, sources, what was not checked

- Release exe: `W\arch1-exe\victory.exe`, SHA256
  `DB53E3F9F9FBAE1F8EB7A55EE88FD672AF7273552E282774B63ED63DDE95327E` (15,061,504 B; built AFTER the
  final commit through `tools\lock run --kind build --owner ARCH1F -- cargo build --release`,
  CARGO_INCREMENTAL=0, exit 0 in 1m06s, warnings only (all pre-existing dead_code/deprecated, none
  from this diff); COPIED not moved, source `build-arch1\target\release\victory.exe` retained).
- Commit: `6ca32e5f4` (6ca32e5f4f9ddb5407503030b65e656561a82721) on exp/arch1-canonical, base
  max/substrate-wire fc1b8ebae; 3 files changed, 269 insertions(+), 17 deletions(-). check.py:
  `- 19:16 CHECK build-arch1 fc1b8ebae+dirty vs base 60d33ed60: unified_back 6/0; shadow 118/0; NO NEW FAILURES`
  (full line in section 3; log check-logs\20261203-184933-build-arch1.log).
- Finisher record (2026-12-03 19:1x, T3 thread 8e462611 implementation sub-agent): reviewed the
  uncommitted diff against this draft (off path byte-identical: arch1_direct() false leaves the
  outer open refusal, l0_run_allowed and the counters untouched, no ARCH1 line; canary present and
  covering arch1 runs: send.rs prompt_runs samples every l0_runs entry with no GPU-RO filter;
  instrumentation: the ARCH1 frame line beside L0_DMA in host.rs late_line). One broken thing fixed:
  the WARP test's false `is_none()` off control (section 3 CORRECTION). The send.rs ID3D12Fence test
  import is a real lib-test-build fix (used at send.rs:1264). No other change. check.py NO NEW
  FAILURES, committed, release built through the lock, exe copied + hashed. No game launched, no push.
- Not measured: no game run (the agent never launches); the exe is for MAX to run. The eligibility
  (OPENED vs REFUSED) on the real whole-send population, the eliminated MB/frame, and the canary
  divergence rate are UNMEASURED until the run. The ~28.8 MB/frame and census figures are from run
  162631 (VOID for timing: idle cinematic drift + memory pressure) and the user-supplied census; they
  are proportions/bytes, not a frame-ms claim.
- Not checked: whether the real whole-send buffers are private committed (openable) or guarded views
  (B1) -- the run's eligibility counters answer it; the per-run heap relaxation for multi-allocation
  whole-send buffers (the fallback picks GPU-RO runs only, so a pure-WC multi-run buffer refuses whole
  and finds no GPU-RO candidate -- a B1 sub-route); the =2 refresh-skip correctness (B3, designed not
  built). Kit not re-opened (checked paraphrases in docs/contracts). Exa not used (own code/log/contract).