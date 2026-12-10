# AUDIT — `readmet3xt-lab/foxhound` and the [#413](https://github.com/readmet3xt-lab/foxhound/issues/413) optimisation stack (2026-12-02, MAX-agent)

Read-only audit. No build, no cargo, no game, no edit of our crates. Clones: `ref/foxhound`
(`--depth 50`, main), `ref/bench` (POMXARK/victory-city-bench, master), patch gists in
`ref/gist-01`, `ref/gist-03`, `ref/gist-09`, `ref/gist-10`, `ref/gist-fa5d`.
Sources used: code graph (`graphify-code`: `watch.rs::GUARDS`, `protect_here`), kit graph
(`graphify-kit`: caches/coherency, XMem write watch), notes graph (`graphify-notes`:
`BENCH-LAB-AUDIT.md`, `ZEROCOPY-POMXARK.md`), our tree at `build-rel046` `1ae06f579`,
`docs/anchors/VICTORY_FLAGS.md`, `docs/contracts/{MEM,WT,CP,GX,LD}.md`, run log
`rel045-dev2-check/beside2/bvh-runs/20261201-232227-.../victory.log`.
Exa not used: the repo, the kit and both graphs held every question; no driver/D3D12
behaviour was needed beyond them.

Labels: **THEIRS-T** = their live A/B on their rig; **THEIRS-TWIN** = their 2-second digital
twin; **OURS-M** = our measured; **OURS-C** = our code read at `build-rel046`; **KIT** =
contract rule; **AUDIT** = our own 2026-11-30 audit of the same lab; **GUESS**.

---

## 0. Verdict in one paragraph

The repository is a real, active GPL-3.0 fork (v0.8.2, 2026-11-30; 2,790 stars, 413 forks,
299 open issues). **The [#413](https://github.com/readmet3xt-lab/foxhound/issues/413) stack is not in it**: the patches are an RFC against a different
"Team Green" branch, base `e1251c31` (`v2026.11.30.03`), which is absent from this repo's
history; the repo's own README still lists `VICTORY_WC_BAR` and `VICTORY_COPY_BESIDE` as
measured and left off (flicker / late textures). So "0 visual regressions, 139/139 tests"
describes their patched branch, not `foxhound main`. The useful material is the mechanism
set and — more than the patch percentages — the **digital-twin lab**: 12 Windows/D3D12
micro-proofs with `--broken`/`--fixed` and byte-exact `missed_writes` controls. Our own
2026-11-30 audit (`BENCH-LAB-AUDIT.md`) already showed the lab's headline ratios rest on
single runs, fixed order and checks that inspect one dword per 64 KiB block; **adapt the
test shapes, not the multipliers**. On our rig ReBAR is live (`card memory the CPU maps
supported=true`, `GPU upload heaps yes`), so the ReBAR/L0 tests are runnable here.

---

## 1. License and provenance (verified)

| Item | Result | Consequence for us |
|---|---|---|
| `foxhound` repo `LICENSE` | **GPL-3.0** (35,149 B, GPLv3 text) | Not MIT-0. GPL-3.0 is compatible with Mangrove's GPL-3.0, but our standing rule is stricter: **ideas only, re-implement behind a switch, no credit, never merge**. |
| [#413](https://github.com/readmet3xt-lab/foxhound/issues/413) post / gists | Author declares **MIT-0 / public domain** for the posted patches, notes and gists | The declaration covers the posted text; the patches modify a GPL-3.0 codebase, so the safe reading is GPL-3.0-derived. We still treat them as ideas only. |
| `POMXARK/victory-city-bench` | **No license file** (`license: null`) | Default copyright. Read for ideas/test shapes only; no code copying. Consistent with `ZEROCOPY-POMXARK.md` (2026-11-30). |
| Stack base `e1251c31` | **Not an object in this clone**; not in `main` | The stack cannot be reproduced from this repo alone; reproducibility rests on the gists over an unpublished branch. |
| Current repo head | `94c3c5f` (2026-12-01); latest release `v0.8.2` (2026-11-30) | The repo moves independently of the stack. |

---

## 2. What is where

- `foxhound` main = a playable fork: DLSS/FrameGen, Series X 1440p, launcher, 620-line README,
  `docs/findings.md` (measured choices on RX 7900 XTX / RTX 4070 SUPER), `docs/bug-journal.md`
  (residency/OOM work), `docs/architecture.md`. Switches table at README L485-542.
- The **stack**: issue [#413](https://github.com/readmet3xt-lab/foxhound/issues/413) (0 comments, RFC), 10 patch gists + 3 tooling gists. Patch headers:
  base `e1251c31`, each behind a `VICTORY_*` switch, each with its own A/B line.
- `victory-city-bench`: `docs/THEOREMS_AND_LAWS.md` (T1–T55), `docs/FUNDAMENTAL_AUDIT.md`
  (7 flaws), `docs/simulations/SIM_001..013` (+ JSON), `experiments/EXP-001..050B`.
- The repo's own measured counterpoints (important):
  - README L540: `VICTORY_WC_BAR`, `VICTORY_COPY_BESIDE` **off**: "the first flickers and
    breaks faces, the second makes textures load late" (2026-11-28).
  - `docs/findings.md` L148-150: `VICTORY_WC_BAR=1` flicker/broken faces; `VICTORY_COPY_BESIDE=1`
    textures waiting 3,800-13,000, slower frames; `VICTORY_GUARD_HOT` alone: nothing.
  - README L519: `VICTORY_PORT_CONSTANTS` off: CPU faster, frame slower (GPU waits on PCIe).

---

## 3. Ranked findings and port verdicts

Ranked by value to our lanes, not by their headline size. "Our state" = grep/read in
`build-rel046` unless labelled otherwise.

### F1. Freeze/VAD lead: kill the periodic `VirtualQuery` VAD storm (`PROCESS_MEMORY=0`) — MEASURE FIRST

- **Their mechanism**: a periodic (~5 s) sweep of ~100k `VirtualQuery` calls takes the Windows
  VAD lock and collides with every mapping/protection call; switch `VICTORY_PROCESS_MEMORY=0`
  disables it. [THEIRS-T] frame p75 -13.7 ms; **SIM-005** isolates the same collision:
  `GetWriteWatch` + `VirtualProtect` on one VAD → `GUARDS` wait 14.01 → 0.00 ms, p90 11.33 →
  9.65 ms, `missed_ww/view/tex == 0/0/0`.
- **Why it matters to us**: our two in-world freezes had **none of our locks held**; a single
  title mapping call held our views' lock 56 / 457 ms and waits hit 600 / 839 ms. The only
  stack item that shortens a *title mapping call* (rather than our own lock hold) is removing a
  competing VAD-lock storm. [OURS-M, from handoff]
- **Our state**: no `VICTORY_PROCESS_MEMORY` switch. `VirtualQuery` appears in 16 files
  (`card_steps.rs` walks the whole committed 174 MB span under `VICTORY_MAPPED_CACHE`, `xmem`,
  `watch`, `autotrim`, `copystat`). `VICTORY_AUTO_TRIM` is default off. Whether any path walks
  per frame / per 5 s at 100k scale is **unmeasured**.
- **Contract**: host behaviour only — **SILENT**; WT-A1 still binds (a title write may never
  fault or wait). Removing our own VAD work can only help; adding a switch changes no
  title-visible byte.
- **Verdict**: **COUNT FIRST** — per-frame and per-5 s `VirtualQuery` call count, time, and
  overlap with title mapping stalls (`MAP_TIME=1`, `FREEZE_HOLDER=1` already exist in the
  freeze-batch plan). Port `PROCESS_MEMORY=0` only if a storm exists. This is the cheapest
  freeze lead in the stack.

### F2. `GUARD_SHARDED` (01): 64-stripe `VirtualProtect` outside the global `GUARDS` — BUILD THE COUNT, then port

- **Their mechanism**: `VP_STRIPE[64]` (4 MiB stripes), acquired in ascending order strictly
  outside `GUARDS`; `protect_here_striped` / `cover_striped` run `soft_runs`, `VirtualProtect`,
  `VirtualQuery`, alias scans outside the global lock. Two invariants: `settle()` clears
  `PROTECTED` and `protect_here_striped` re-checks `prev_open == cur_open`; `g.clean` only in
  the final `GUARDS` pass after all resting aliases are covered.
- **Evidence**: [THEIRS-TWIN] SIM-008 H2: `GUARDS` wait 32.04 → 0.02 ms (1,602×), p50 13.38 →
  10.92 ms, `missed_writes == 0`; [THEIRS-T] live A/B 45 s: refreshes 33.2 → 19.4 ms (-41.6%),
  ww_ask 14.3 → 7.8 ms (-45.5%), frame_med 76.3 → 58.7 ms. One run per arm; their own **SIM-009**
  then found the next shape (hot VP + VEH ping-pong) and its live test **regressed** (see F7).
- **Our state**: **MISSING**. One `static GUARDS: Mutex<Guards>` (`watch.rs:2581`), no
  `VP_STRIPE`; `guards()`, `guards_urgent()`, `guards_timed()`, `protect_here`, `protect_alias`
  all under it. We have `arming`/`disturbed` blocks already, and `VICTORY_TITLE_RAISE` (which
  cannot help the freeze shape).
- **Contract**: WT-A1 (title writes any time, no fault/wait) is kept only if the VEH open path
  stays race-free; WT-A9/A10 + MEM-A16/A17 (one physical page at many addresses, one cache
  attribute) must hold across stripes; WT-A26 (VEH / guard pages / title protections) is
  **SILENT**; lock granularity is invisible. Our stricter rule (title wins) still applies.
- **Verdict**: **BUILD THE COUNT** (guard wait ms, `VirtualProtect` calls/f, refreshes,
  `max_fms`), with a must-fail two-stripe alias race and a VEH-open race. If the count shows the
  convoy on our 16C/32T rig, port 01 with its invariants; do not ship on their 8C delta alone.

### F3. `LOCK_TRIM` (09): fast path + 64 RETIRED shards + batched descriptor release — BUILD THE COUNT after 01

- **Their mechanism**: `title_memory_written` fast-path on `PROTECTED || ARMING` bitmaps before
  `lock_vp_all()+guards()`; 64 cacheline-aligned `RETIRED` shards with lock-free `AtomicU64`
  oldest-fence skip in `bury()`; `release_dynamic_batch` in `draw.rs`.
- **Evidence**: [THEIRS-T] 37 s paired: `sub_lock` 1.80 → 0.90 ms (-50%), `sub_tot` -1.90 ms,
  `steps` -2.00 ms, `max_fms` 155.9 → 73.1 ms (-53%); 72/72 watch tests. Patch 09 is cumulative
  on 01..08.
- **Our state**: **PARTIAL**. `RETIRED_SHARDS = 16`, but `[Mutex<VecDeque<(u64, Retired)>>; 16]`
  (`host.rs:81-84`), not 64 lock-free shards; no `release_dynamic_batch`; our `Guards` already
  carries `arming`, so the fast path is plausible but absent.
- **Contract**: same as F2; TM-A1/WT-A4 (a query reports the title's protection) — a bitmap fast
  path must not skip a real opening. SILENT on shard count.
- **Verdict**: **COUNT** the same three numbers; port the fast path and shard widening after 01
  survives review. `max_fms` is the number that would show on our freezes if the convoy is ours.

### F4. `ASK_FLUSH` (10) + `STEPS_FAST`/`LISTED_TWINS` (02): one ask per flush, range-scoped invalidation — BUILD THE COUNT

- **Their mechanism (10)**: one `watch::ask_more(&ranges)` per `Batch::flush` / due pass while
  submission asking is kept; 0 extra threads. (02): `title_written_ranges` envelope + binary
  search, and `LISTED_TWINS=0` removes raw twins; `SIM-011` isolates `title_written_ranges`
  1.54 → 0.32 ms (4.80×), `refresh_front` + `ahead_intact` 1.40 → 0.54 ms (2.59×).
- **Evidence**: [THEIRS-T] 10: 5 s FPS +12%, `ms/1k` -16.6%, `ww_ask` -3.90 ms, `max_fms`
  326.8 → 85.1 ms (-74%). 02: frame_med 71.5 → 63.2 ms, prep 64.7 → 55.9 ms. [THEIRS-TWIN]
  SIM-011 total 3.37 → 1.13 ms. Their `LISTED_TWINS` claim (8,788 → 0) is a count, not a time.
- **Our state**: **MISSING as switches**. We have several asking paths (`ask_ahead`, `ask_once`,
  `ask_beside`, `ask_also`, `ask_uncovered`) and a **global** `title_written` (`host.rs:3783`,
  `14754`, `14802`, `14842`), no range-scoped `title_written_ranges`. `LAZY_AT`/`soft_read` are
  absent. Our copy-up counter run: walked 1,805,479 KiB vs asked 1,441,662 (ratio 1.25), gap
  363,817 KiB = 20% (77/488 askings), 4 KiB dirty share 0.14 → by our arithmetic ~4 ms of the
  ~3.0 ms asking + ~3.7 ms put could be recovered; that is the same target as 10 + 02.
- **Contract**: WT-A7 (a title's own write watch owns the dirty state of its ranges) — a batched
  ask must not consume pages the title would reset; WT-A1; CP-A2 (bytes read at submit); CP-A11
  (upload class written once/read once, no readback). Must-fail: a write that lands between the
  last per-copy ask and the flush is seen; a range skipped by the envelope still invalidates an
  overlapping copy/alias.
- **Verdict**: **COUNT FIRST** (`ask` calls/f, `ww_ask` ms, `steps` split, twins/f), then port 10
  (small, 3.8 KB patch, one call site class) and 02's O(log N) invalidation. This is our best
  copy-up lane from the stack.

### F5. `LOW_L0_DMA` (03) + smart `WC_BAR=3` (F6): zero-copy/copy-up hardware paths — CARD TEST FIRST

- **Their mechanism (03)**: back the un-aliased low 32-bit reservation with
  `MEM_PRIVATE | MEM_WRITE_WATCH`, then `ID3D12Device13::OpenExistingHeapFromAddress1` over it
  and `CopyBufferRegion` dirty runs (>= 512 B) L0 → L1 GDDR7, gated to non-UAV, non-aliased,
  landing-safe ranges. `VICTORY_LOW_PRIVATE_WATCH` backs the same reservation with private
  write-watch (phase 1, shipped on their side).
- **Evidence**: [THEIRS-TWIN] SIM-010 on 174 MiB, 550 hot blocks: M0 (`VirtualProtect`+VEH+memcpy)
  23.65 ms, 550 VP/f, 550 VEH/f; **M4** (`MEM_WRITE_WATCH` 4 KiB + L0→L1 DMA) **5.23 ms
  (4.52×)**, 0 VP/VEH, `missed_writes == 0`, `uav_clobbers == 0`; M5 (same + CPU memcpy)
  6.32 ms (3.74×). [THEIRS-T] 03 live: frame_med 67.60 → 58.45 ms (-13.5%), `card` 2.80 → 0.90 ms
  (3.1×). [THEIRS-TWIN] SIM-002: double copy 88.1 → 37.5 MB/f, submit 12.79 → 5.53 ms.
- **Negative results that matter** (same lab, our audit already flagged the method):
  - SIM-012 T3: `VirtualProtect(PAGE_READONLY)` **after** `OpenExistingHeapFromAddress1`
    succeeds **0 / 112** times; `t3_veh_wake_and_ww_ok == false`. You cannot guard an opened L0
    range; use `MEM_WRITE_WATCH` instead.
  - SIM-010 M1/M2/M3 (blind or GPU-diff DMA without dirty tracking): 26.5-28.6 ms GPU from PCIe
    reads; M1 also clobbers 15,400 UAV writes. SIM-013: 33 MB to ReBAR `WC` = 12.23 ms vs 2.93 ms
    to write-back RAM (4.2× wall).
  - SIM-006: naive `WC_BAR=2` loses **1,000/1,000** GPU writes (`missed_gpu_writes`), corrupts
    mips/geometry; the smart gate (`!allow_uav` + DMA readback of the ~50 GPU-written buffers)
    keeps 0 missed both ways and 91.1% of the speedup.
- **Our state**: **PARTIAL**. `inplace.rs` already opens `OpenExistingHeapFromAddress1` /
  `OpenExistingHeapFromFileMapping`; C1 card tests (`build-c1-card/.../c1_card.rs`) already prove
  narrow GPU stores are exact on `MEM_WRITE_WATCH` + `PAGE_WRITECOMBINE` classes with
  must-fail controls; `VICTORY_WC_BAR`/`VICTORY_LOW_L0_DMA` are **MISSING**; `LOW_PRIVATE_WATCH`
  was parked at 3.74 ms/f (over our 2 ms bar). Our ReBAR is live on this rig.
- **Contract**: CP-A20 (a GPU copy is a producer; needs fences and order like a shader);
  MEM-A22/WT-A13 (page-mapping copy edits GPU tables only); MEM-A16/A17 (aliases share bytes and
  cache attribute); GX-A11 (queues not thread-safe; exactly one graphics queue; DMA queues exist
  per pipe); MEM-A26/WT-A17 (CPU reads of WC are slow but legal); CP-A11 (upload class is
  write-once/read-once, may not be read back). Their gate "non-UAV" is our LD/CP duty: a shader
  may write the buffer.
- **Verdict**: **CARD TEST FIRST** (adapt SIM-006 and SIM-010 M4/M5, with SIM-012 T3 as a negative
  control), then a **COUNT** (`card` ms, copies MB, VP/VEH/f, `missed_*`). Port 03 only for the
  un-aliased 32-bit reservation and ranges that pass the L0-DMA gate; never guard an opened heap.
  Our W4A (store into title memory) and this (copy out of title memory) share the Windows
  primitives but not the direction; keep them separate.

### F6. `WC_BAR` smart ReBAR (their `WC_BAR=3`) — CARD TEST, not default

- Covered by F5's SIM-006 evidence. Their repo main measured `WC_BAR=1` as flicker/broken faces
  (README L540, findings L148); the `=3` shape is the fix. Our `WC_NO_BACK=2` (256 lists, MIN_KB
  256, unified_back 0) already skips copy-back for large WC copies and is experimental because it
  breaks MEM-A26 / LD-A11. **Verdict**: adapt SIM-006; keep off by default; must-fail is
  `missed_gpu_writes == 0` for GPU-written buffers and a visual check on faces/hair.

### F7. `STEPS_FAST`/`SOFT_BATCH`/`SOFT_FAST`/`PRELUDE_SHARED_ALLOC` — count each, port the cheap ones

- **02 `STEPS_FAST`** is covered in F4. **04 `SOFT_BATCH`/`SOFT_FAST`**: 4 MiB `LAZY_AT` batched
  soft views; `Step::Fill` batched 1 QPC vs ~20k; stack `FastHit`. [THEIRS-T] prep 61.30 → 44.85
  ms (-26.8%), ww_ask -51.8%; run_deferred 4.73 → 3.17 ms, steps-refr -1.80 ms.
- **07 `PRELUDE_SHARED_ALLOC`**: one shared `ID3D12CommandAllocator` per submission
  (~136 → 17-31 resets/f) + `Batch::add` last-key cache; prelude_rec max 8.18 → 4.87 ms.
- **Our state**: soft views not present as `LAZY_AT` (we have `VICTORY_SECTION_MB` sections and
  `VICTORY_SOFT_VIEWS` in the foxhound table, not ours); we have `VICTORY_PRELUDE_POOL=1` (a
  pool of state preludes), which is **not** the same as one allocator per submission.
- **Contract**: GX-A2 (execute before close) + GX-A11 (queues not thread-safe): sharing one
  allocator is legal only while no reset overlaps a list still executing on the queue. Must-fail:
  two submissions' lists sharing the allocator → driver error or corrupt commands. MEM-A16/A22
  for soft views; CP-A2 for deferred fills. SILENT where it is only our bookkeeping.
- **Verdict**: **COUNT** (`prelude_rec` resets/f and ms, `run_deferred`, `steps`, `soft_read`
  calls) and port only where the count is > 0.5 ms. These are CPU-prep levers; our prep is
  22-25 ms, so a 0.5-2 ms item is real but not the freeze.

### F8. Our `COPY_BESIDE`+`STORE_BESIDE` stall vs their working both-on — INVESTIGATE OUR CODE FIRST

- **Their evidence**: [THEIRS-T] both-on: frame_med 65.40 → 51.50 ms (-13.90 ms), `ww_ask` -43.8%,
  VAD spikes 23/40 → 0/41, `copies_mb` -31.2%; mechanism = title `memcpy` and single-word stores
  through the alias view beside `PAGE_READONLY` guards, removing `MmAddressCreationLock` storms.
  Patches 05/06 are hardening **from our reviews** (VP_STRIPE reopen guard, drop `ahead_intact`
  heuristic, strict per-range L0 gate, ARMING bitmap + `protect_here_striped` race test).
- **Our state**: we **HAVE** both switches, but our both-on produced a **21 s stall**
  [OURS-M, `FOXHOUND-413-MINE.md` L25]. Their path works on the same class of memory. This is a
  concrete defect in our implementation or in how we combine it, not a reason to drop the idea.
- **Contract**: WT-A1 (a title store may never wait), MEM-A16/A17 (alias bytes/cache), CP-A20.
- **Verdict**: **INVESTIGATE BEFORE NEXT BESIDE RUN** — read our `titlewrite`/beside path against
  patches 05/06, find the 21 s stall (a lock held across a wait? a guard reopen loop?), then run
  the owed measured A/B (shop + heavy, 256 and 32 lists). Do not ship beside until this is closed.

### F9. The 8-core background-thread law — do not import wholesale on 16C/32T

- **Their claim**: on 8C/16T, extra helpers (`ASK_FIRST`, `WIDE_FILLS`, `SWEEP_OFF_THREAD`,
  `UPLOAD_AHEAD`, `SNAP_BESIDE`, `SEND_BESIDE`, `SPLIT_PRELUDE`, `D3D12_BACKGROUND`) starve the
  submission thread; keep all 8 off. [THEIRS-T] WIDE_FILLS=0: frame_med -6.85 ms, p75 -17.9 ms,
  max 358 → 67 ms.
- **Our state**: `D3D12_BACKGROUND`, `WIDE_FILLS`, `COPY_BESIDE`, `STORE_BESIDE`,
  `DESC_MIRROR_CAP`, `SUBMIT_SPLIT` exist; we have 16C/32T. Their law is about 8 physical cores;
  our history has a "6-core ceiling" run, not a 16C law.
- **Contract**: none (host scheduling), SILENT.
- **Verdict**: **PER-FLAG A/B ON OUR RIG**, especially `D3D12_BACKGROUND=0` at 16C and under a
  14+ thread load. Do not turn off `WIDE_FILLS`/`UPLOAD_AHEAD` by their law alone; our own runs
  decide.

### F10. SIM-001 (RT-off ambient fallback) — idea for our lighting, not a lane

- Their 4-stage deferred twin proves a bit-exact darkening chain when RTGI is off: SH probes 0 →
  ambient-adaptive curve at min → `LightControl[6].w = 0.55 nits (0x3f0ccccd)`; fix
  `L = clamp(0.18/E, 0.25, 2200)` restores 124.64 nits indoor, 1190.56 daylight, 6.16 night.
  [THEIRS-TWIN], live translator pass claimed. **Our state**: our RT-off path uses an ambient
  estimate (our own); this is a candidate for the sky/lighting lane, not freezes/copy/zero-copy.
  Verdict: **FILE AS AN IDEA**, no port now.

### F11. SIM-003 (bindless texture queue starvation) — idea for texture pop, not our TREES bug

- `again` rechecks strictly ahead of `fresh`; a resident mip tail 1..8 (176 KiB) sits at
  `looks=0` for 28+ frames behind a 0.50 gray placeholder. Fix fresh-first + 3:1 mip-tail lane +
  7:1 recheck interleave: first upload 0 frames, 11.8× fresh uploads, real texels. [THEIRS-TWIN]
  **Our state**: our TREES bug is a one-frame vanish after look-away-and-back, already narrowed;
  this is a streaming-order idea, not the same shape. Verdict: **PARK**, revisit if texture pop
  returns.

---

## 4. Digital-twin proof table (what each sim proves, and `missed_writes`)

All on their rig (RTX 5080 16 GB + Ryzen 7 5700X, ReBAR on, Agility 1.614.1). Each is a
2-second-class `--broken`/`--fixed` CLI sim; SIM-004 is absent (numbering gap). "Adapt?" is my
recommendation for our card tests.

| SIM | Proves | Headline result | `missed_writes` | Adapt? |
|---|---|---|---|---|
| 001 emissive collapse | RTGI-off → SH 0 → ambient curve min → emissive 0.55 nits; exposure fallback restores | broken 0.55 nits (`0x3f0ccccd`), fixed 124.64 indoor / 1190.56 day / 6.16 night; 2.8-2.9 µs GPU | n/a (visual/numeric parity) | Later, lighting lane |
| 002 double copy + card_before | Copy #1 shadow + Copy #2 WC + serial record; fix = L0 DMA + single-pass write-only + async record | 12.79 → 5.53 ms submit (2.31×), 88.1 → 37.5 MB/f, 420 → 60 dispatches | **0 both modes** | Yes — copy-up shape (with our own byte check, not one dword/64 KiB) |
| 003 texture queue starvation | `again` ahead of `fresh`; resident mip tail starves behind gray placeholder | fresh uploads 616 → 7,260 (11.8×), probe latency ≥28 f → 0 f | n/a (texel parity) | Park (TX idea) |
| 005 VAD/write-watch/VP collision | `GetWriteWatch`+`VirtualProtect` collide on VAD; global `GUARDS` convoy; blind texture digest | GUARDS wait 14.01 → 0.00 ms; ww calls 256 → 70; digest 1.99 → 0.32 ms; p90 11.33 → 9.65 | **0/0/0** | Yes — freeze/VAD card test |
| 006 smart WC_BAR | Naive WC_BAR=2 loses GPU writes; `!allow_uav` + DMA readback fixes | broken 1,000/1,000 GPU writes lost; fixed 0/0, 2.12× CPU, 6.26× GPU, 91.1% retention | **missed_cpu 0 / missed_gpu 0** (broken: 50 / 1000) | **Yes — first card test** |
| 007 chunked cold WW | Floating `ask_ahead` bounds reset quiet counters; 1 MiB chunking + post-VP peek | 3.828 → 0.831 ms (WW), 4,071 → 457 MB scanned; live -50% asking, 3 race aborts reverted safely | **0** | Yes — cold-guard card test |
| 008 GUARDS convoy (H1/H2/H3) | 64-stripe VP outside GUARDS vs lock-free pub vs coalesced cover | H2: wait 32.04 → 0.02 ms, p50 13.38 → 10.92, refresh 11.31 → 8.92 | **0 all modes** | Yes — guard sharding |
| 009 hot VP/VEH thrash | Twin says hot soft-diff wins, live says it loses | twin 4.52 → 1.83 ms; live 57.0 → 99.2 ms, copies 41 → 354 MB/f, reverted | **0 in twin**, live regression | **Anti-test**: use to reject hot-open, not to ship |
| 010 L0 DMA hot cluster | Blind/GPU-diff DMA hits PCIe wall; 4 KiB WW + DMA wins | M0 23.65 ms / 550 VP / 550 VEH; M4 5.23 ms (4.52×), M5 6.32 ms; M1 clobbers 15,400 UAV; M2/M3 26.5-28.6 ms GPU | **0 all**; M0 baseline `verified_ok=false` from 13,860 UAV clobbers | Yes — copy-up/zero-copy card test |
| 011 submit steps | `title_written_ranges` O(N×A), prelude recording, `refresh_front` lookups | 1.54 → 0.32 ms (4.80×); 0.43 → 0.27; 1.40 → 0.54 (2.59×); total 3.37 → 1.13 | n/a (no writes) | Yes — prep microbench |
| 012 WW_low + L0 copy #1 | Full vs subspans vs parallel WW; VP after heap open; sub-512 B DMA | full 2.25 ms, subspans 0.54, 4T 2.99 (0.755×); **VP after open 0/112**; VEH+WW false; sub-512 B DMA all ok | **0** | Yes — negative + small-run card test |
| 013 soft_read + WC_BAR | 57k-view global RwLock; 4 MiB batched views; AVX2 NT; WW descriptor cap | 14.93 → 13.89 ms (1.07×); **33 MB WC 12.23 ms vs RAM 2.93 ms (4.2×)**; WW desc 0.83 → 0.16 ms | **verified_ok true** (no write race) | Yes — WC wall + soft-read microbench |

Read the table with `BENCH-LAB-AUDIT.md` in hand: the ratios are single-run, fixed-order, and
their "byte-exact" checks one dword per 64 KiB block (AUDIT #5); the 174 MiB "full proof" opens
24 MiB (AUDIT #6); "2 GB/f skinning" is ~13 MiB/f (AUDIT #1). The **test shapes** (broken/fixed,
must-fail control, `missed_*` counters) are the transferable part.

---

## 5. Cross-checks

- **Our own 2026-11-30 audit (`BENCH-LAB-AUDIT.md`)** already checked the lab's EXP-046/048 and
  T51/T53: unstable baselines, fixed order, one dword per 64 KiB, 24 MiB not 174 MiB. Nothing in
  the new sim docs contradicts that; the sims add *shapes*, not better statistics. Two of their
  own sims (009, 012) are explicitly negative and are the most useful.
- **`NATIVE-ARCH-LESSONS.md`**: "all upload memory is BAR1" REFUTED; a small BAR is a real
  constraint; readback must be async, not per-submit CPU wait. Their SIM-013 confirms the WC wall
  (4.2× slower than RAM) and SIM-006's DMA readback (19 µs) is the async shape. Our rig logs
  `supported=true` / `GPU upload heaps yes`, so we have a full 16 GiB BAR today; a different card
  or BIOS setting must be re-checked, not assumed.
- **Our dead ends that stand**: `GUARD_HOT=150/300` (+23.6/+54.4 ms), `DUE_INDEX=1` (+7.5 ms),
  `TRIM` (3.1 s freeze), `PORT_CONSTANTS` (GPU waits), parallel `GetWriteWatch` (0.755× in
  SIM-012, matching our own note), `HEAP_ASK_LINES` (regression). Their `VICTORY_WC_BAR`,
  `VICTORY_COPY_BESIDE` measurements on main agree with our caution; only the patched branch
  claims otherwise.
- **Our parked `LOW_PRIVATE_WATCH`** (3.74 ms/f over our 2 ms bar) is the same layer as their
  phase 1, but their win is reported on a different CPU and a diag build; do not reopen it on
  their number alone. If F4's count shows the asking is still 3 ms, a private-write-watch count
  with our own bar is the right next step.
- **ReBAR on our rig (OURS-M)**: `rel045-dev2-check/beside2/.../victory.log:55` —
  `card memory the CPU maps supported=true`; L795 — `GPU upload heaps yes`, 15,209 MB card,
  2,033 MB own use. The L0/ReBAR tests are valid here.

---

## 6. Top 5 actionable

1. **Freeze/VAD count (F1)** — instrument `VirtualQuery` calls/time per frame and per 5 s, and
   overlap with title mapping stalls; if a storm exists, add `PROCESS_MEMORY=0` (host-only,
   SILENT). This is the only stack item aimed at the *title mapping call* shape our freezes show.
2. **Guard sharding count (F2)** — count `GUARDS` wait, `VirtualProtect`/f, refreshes, `max_fms`
   on our 16C rig; then port 01 with the two invariant tests (VEH open race, two-stripe alias).
   Follow with 09 only if `sub_lock`/`max_fms` move.
3. **Ask-flush + range invalidation count (F4)** — count `ask` calls/f, `ww_ask`, twins/f,
   `steps` split; port 10 (small, opt-in) and 02's O(log N) invalidation with must-fail stale-write
   tests. This is the copy-up lane's cheapest win (our own counters say ~4 ms is there).
4. **Card tests for the hardware paths (F5/F6)** — adapt SIM-006 (smart WC_BAR, `missed_gpu==0`)
   and SIM-010 M4/M5 (4 KiB WW + L0→L1 DMA, `missed_writes==0`, UAV-clobber control), with
   SIM-012 T3 as the negative control (VP after `OpenExistingHeap` 0/112). Count `card` ms and
   copies MB before any switch.
5. **Close our beside stall (F8)** — read our `titlewrite`/beside path against patches 05/06 and
   find the 21 s stall before the owed beside A/B; their working both-on is the reference, not a
   reason to ship ours.

## 7. Sim twins to adapt as card tests (ordered)

1. **SIM-006** — WC placement gate + GPU-write DMA readback; two counters
   (`missed_cpu_writes`, `missed_gpu_writes`) and a broken arm that must lose 100% of GPU writes.
2. **SIM-010 M4/M5** — `MEM_PRIVATE | MEM_WRITE_WATCH` + `GetWriteWatch` 4 KiB + L0→L1
   `CopyBufferRegion`, with a concurrent UAV-write control; must include M0 (VP+VEH) as the
   baseline and M1/M2/M3 as the PCIe-wall negatives.
3. **SIM-012 T3/T4** — negative control: `VirtualProtect(RO)` after `OpenExistingHeapFromAddress1`
   must fail (0/112); sub-512 B L0 DMA must be byte-exact. This stops us combining guards with an
   opened heap.
4. **SIM-002** — double-copy elimination and async record shape; replace their per-block dword
   check with our full-byte check and our own background-thread count.
5. **SIM-007** — 1 MiB chunked cold WW + post-VP `GetWriteWatch(0)` peek; the race-abort counter
   (3 live aborts in their run) is the must-fail.
6. **SIM-008 H2** — 64-stripe VP outside GUARDS, with SIM-009 as the anti-test (hot-open loses).
7. **SIM-005** — VAD collision across three pools (`missed_ww/view/tex`), for the freeze lead.
8. **SIM-011/013** — prep micro-twin (`title_written_ranges`, prelude) and the WC wall / soft-read
   micro-twin; use as counts, not as shipped evidence.

---

## 8. What was not checked (labels)

- Not built or run: their sims, patches or repo; all their numbers are **THEIRS**, not verified
  here. No cargo, no game (read-only brief).
- Our code state read at `build-rel046` `1ae06f579`; newer exp2 branches may differ.
- `docs/anchors/VICTORY_FLAGS.md` is stale for the exp2 switches; I used code greps for "have it".
- Not read: `docs/dlss.md`, `docs/replay.md`, `docs/fork-ray-tracing.md`, most `EXP-0xx` reports,
  `victory-pc-opt` beyond the 2026-11-30 audit. Issue [#413](https://github.com/readmet3xt-lab/foxhound/issues/413) has 0 comments; no maintainer reply.
- No Exa: no web-only question arose (driver/D3D12 behaviour was covered by the kit graph and
  their own measurements). Their PCIe link is stated three ways and never logged (AUDIT #12);
  our link is Gen4/Gen5-class but unmeasured — do not reuse their 12.8 GB/s as ours.
- Their free-thread/reBAR numbers are on 8C/16T + 32 GB DDR4; ours is 16C/32T. Re-measure.

## 9. Sources

- `ref/foxhound`: README (L88-542), `docs/findings.md`, `docs/bug-journal.md`,
  `docs/architecture.md`, `THIRD_PARTY_NOTICES.md`, `LICENSE`, `git log`.
- `ref/bench`: `docs/THEOREMS_AND_LAWS.md`, `docs/FUNDAMENTAL_AUDIT.md`, `LAB_STATE.md`,
  `docs/simulations/*.md` + `*.json`, `src/sim_*.rs`.
- `ref/gist-01/03/09/10`, `ref/gist-fa5d` (`LAUNCH_FLAGS_8CORE_AND_WORKFLOW.md`).
- `FOXHOUND-413.md`, `FOXHOUND-413-MINE.md`, `BENCH-LAB-AUDIT.md`, `ZEROCOPY-POMXARK.md`,
  `NATIVE-ARCH-LESSONS.md`, `MAX-MORNING.md`, WORKBOARD tail.
- Our tree: `build-rel046` (watch.rs, host.rs, shadow.rs, inplace.rs, card_steps.rs),
  `build-c1-card/.../c1_card.rs`, `docs/contracts/*`, run log cited above.