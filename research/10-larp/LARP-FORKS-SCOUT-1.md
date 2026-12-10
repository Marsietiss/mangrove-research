# LARP-FORKS-SCOUT-1: what Larp upstream and its forks did since 1e2ebf4 that we do not (Opus 5.5, 2026-12-07, no game)

Clone: `W\ref\larp-scout-20261207` (blob-filtered, origin = gamingwithhomie/larp, fetched 08:2x; fsck: dangling objects only, complete).
Upstream head a8d0dee (2026-12-07 05:02Z); 94 commits after 1e2ebf4 (88 non-merge). Labels: CODE / MEASURED (whose) / EXA / GUESS.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | upstream 1e2ebf4..a8d0dee: 94 commits listed by kind; releases v1.1.12 -> v1.2.3; 991 forks scanned, 61 ahead, perf ones listed with commits; CNF = upstream; Gimzzy: no source (U_Lim, private build) |
| S2 | done | S2-A memory model (title hooks + heapfeed, file:line both sides, our measured 28.7 ms breakdown), S2-B core placement + 8 recording threads, S2-C small finds; most critical named: S2-A (i) + (ii) |
| S3 | done | 7 ranked ports with switch, source / licence / credit, effect label, cost, first stage |

## URGENT LEADS (RT-SPOTTY-2, MEM-GROW-1, MAX)
**L0 (MAX, perf): Larp's no-copy frame = title hooks + the heap as ONE card buffer (S2-A). Our measured gap: preparing 28.7 ms (copies 11.0, ask 6.4, windows 21 MB / 311 refreshes, 778 cross-part twin misses a frame, 46.5 kernel askings over the heap 5.5 ms, copy-back 3.2 ms) vs Larp 2.7 ms. Ports S3 ranks 1-2. Larp's hook offsets are for b99f876b = our title.**

**L1 (RT-SPOTTY-2): already taken (VICTORY_RT_WAVE_WIDE, dd5d3f38c, MAX 08:28).**
**L1. Larp 3782be1 (aptenstudio, 2026-12-06 23:30 +01:00): exact wave64-to-wave32 rules for the probe / reflection-fallback / shadow-mask programs.**
- CODE (theirs): `crates/larp-shader/src/emit/by_hash/whole.rs` (+56) adds `Rule::WaveWide` / `WaveWideMade` for nine unreplaced
  compute programs that "were falling back to approximate per-half-wave translations on 32-lane hosts (splitting 8x8 wave-wide
  OR/probe walks into mismatched 8x4 halves and producing coarse reflection and lighting squares)": CS_DeferredFallback_Fallback
  40bc5fd052acfdf4, _BVH f8f712930c606707, _Voxels 294e7cdd91ebd1f1, CS_ClusterLightsWorldSpaceIntensityBased 55d2bce91ec9abcc
  (WaveWideMade); CS_Gather b2711644ca5566cc, CS_Gather_Reference 0903802745985664, CS_ResolveVBuffer_Voxels a893b565f10994b2,
  CS_GenerateShadowMasks bc76c37f9fa3672b, _Raytraced 12b0005a30bc18a9 (WaveWide; the two shadow-mask ones also IDLE_LDS_READS).
  `emit/alike.rs` (+451) makes `branches_around` trace not-alike scalar-branch atoms to their makers so that
  **CS_IrradianceCache_Shade a53a7977fe762268** "widens 0x9f4 and translates cleanly past 0x713c instead of falling back to
  approximate half-waves" (ShadeSecondary be14e72d86362031: same code, comment updated). Also CS_TV_Tiled 5dc3b259 /
  TV_Tiled_LocalLights 6f225b64 to IDLE_LDS_READS (NOT wide: consistent with our rule never to run those two wide).
- MEASURED (ours, run 20261207-081201, exe 49ff6133f, log grep): a53a7977fe762268 and be14e72d86362031 ARE translated and bound in our
  game (first bind frame 21333). The nine others: 0 hits in every victory.log under `rel045-dev2-check\cause-b1-rev\bvh-runs`
  (4,341 programs translated in 081201) -> they do not run in our configuration (Series X + host RT); only Shade / ShadeSecondary apply.
- CODE (ours): our translator has the exact wave-wide form behind a hash list, `VICTORY_WAVE_WIDE_ONLY`
  (`build-integration\crates\victory-shader\src\emit\mod.rs:555-596`); otherwise it tries paired / wave-local / WaveSize(64) and, for
  a program refused on a wave-wide SCC branch, splits those branches per lane ("inexact", `emit/mod.rs:714-756`). The Play-reflect22
  profile's list is `6871d6e4b3ac9a10,926c46bab3b86bd6,a10179ab7eda0dc3,369cbe906ea72764,2cc4c197ee29e291`: a53a / be14 are NOT in it.
  No note or board line names the form a53a / be14 get with us (grep notes + WORKBOARD: only own_bits.rs test text names Shade).
- WHY IT MATTERS (GUESS, lead): IrradianceCache_Shade is the indirect-light probe shader. Larp's own author describes its half-wave
  fallback as "coarse ... lighting squares", which is the shape of our indoor dark ceiling blotches / green wash. Larp needed new
  analysis code (maker-aware widening) to get Shade exact, so our generic wave-wide form may refuse it too (U_Lim until checked).
- CHEAP CHECK (no game): translate a53a7977fe762268 and be14e72d86362031 offline with `VICTORY_WAVE_WHY=1` (as TREE-POPIN-1 did for
  55679a05), once as is and once with `VICTORY_WAVE_WIDE_ONLY=a53a7977fe762268,be14e72d86362031`; read which form each gets
  (WAVE64-RETRY lines). If the wide form translates: add both to the profile's list (no code). If it refuses at 0x9f4 / 0x713c: port
  Larp's maker-aware `branches_around` (alike.rs, GPL-3.0-or-later, credit aptenstudio / Larp 3782be1).

## S1. Upstream commits since 1e2ebf4 (gamingwithhomie/larp main, 1e2ebf4..a8d0dee), grouped
Relevant to picture / frame time / memory / stalls (diff read where marked):
- 3782be1 shader: exact wave32 rules, 9 programs + Shade widening (read; L1 above).
- 0bc14e6 gpu/host.rs: defer cross-queue Touch construction, submit clean-up (+317/-128).
- a9d77b8 descriptor: `read_record` spin budget 32 -> 2048 before the 1 ms sleep (author: "periodic 50-100 ms frame-time spikes on Windows").
- b6c013d descriptor: hashed lock striping, opt-in (adapted from Darner 710852a / ReVIctory 74ff043).
- b3d429e descriptor/host.rs: release takes a slot's kept resource before the slot reads free (race fix).
- 3b064ae drop per-heap draw buffer-view cache + HeapRun when a descriptor heap is destroyed (stale reuse by address).
- d241fd1 pipeline/make.rs: a quad-mask variant never holds the title's frame (was up to 2.7 s); kept once made; commit-headroom guard.
- 631c539 larp-pipeline/cache.rs: coalesce concurrent misses for the same shader cache key.
- 0032e3d pipeline: report in-play creations and blocked wait time (counters only).
- 3a4c0c7 pipeline/samplers.rs: the title's 25 static samplers made in one fixed order (NVIDIA cached-blob sampler numbering).
- a9a94f5 hle/dstorage.rs: head-of-line staging blocking fix with a fairness bound; workers capped by installed RAM (+389).
- bc426bf hle/waits.rs: opt-in worker wait polling.
- de9b9cd xmem: count the title's own memory for XMemGetWorkingSetStatistics (opt-in `LARP_TITLE_MEMORY=title`).
- 950729d gpu: INFO line for streamed-memory hand-outs refused for the budget.
- 78e65bc gpu/object.rs: lock-free empty checks, O(log N) private-data clean-up, SetName fast path, NAMED leak fix.
- 56af558 draw.rs: heap span byte count only when the debug line is emitted.
- 2d63cd7 shader: lazy whole_blocks, flat pdom, batched split_join (translator speed).
- 031bc17 shader: compact replacement lookup keys. 4942312 shadow replacement skip reasons. 2a2078f / 6091bab / 16a6aa1 / 641bf4d shader-replace folder handling, -Qstrip_debug.
- e108d24 formats: 3D thick mip-chain tiling speed. 99dfaf2 audio/formats/files scratch reuse. 29ba7ab audio XMA carry host-side.
- 0a9cc06 hle/xasync use-after-free races. 73cc417 queue suspend test. cddf5b8 telemetry does not init D3D12. dc162e2 fence waits = CardWait.
- e6f4f6c settings: revert automatic taa=0 under DLSS/FSR/DittoSR (title has one upscaler object; mode 7).
- c060b23 / b8f9656 / a8d0dee / 6ef5191 / 6390a1a: measurement and overlay tooling.
Not relevant to the four problems (input, launchers, docs, i18n, CI, codeowners, saves): 105be52 248631e cfae6ef addb9cc 622993a cdf3778
c2549c2 1eba13b 30b76a3 4b5b77a bf53ca5 b902c5e 0faa2cc be26a8b 3d1a55a 5fbac0a 003550c 5e830c8 71db814 d9259d4 244b8de f99f1c0 7f1a213
eb85fe3 297d885 ff772f3 and docs / CI / i18n commits (f9ea03c 89dfa38 bc41aa7 3d355dc 471a0c1 1c4bbf3 60eb7ac 2069888 36f677f 78da089 e7e305e
7ae2063 b41482c 3c8f8b9 8f8bd08 047666f 0cef672 6cfda45 8ab799e c99d279 752d149 a520df3 31e3e85 4e04cdf 5189ef4 5f58c82 a062738 832d188).


## S2. What Larp does that we do not

### S2-A (MOST CRITICAL). How Larp gives the card the title's buffers with ~0.4 MB of copies a frame and no copy-back
**Short answer: not by a different backing or by zero copy. By TITLE-FUNCTION HOOKS that tell it, from the title's own calls,
which bytes were written and who owns them. It never asks the write watch for those ranges and never compares or fetches back.
This is NOT new upstream: it is in the initial import (85b5b41, 12-05) and in our snapshot 1e2ebf4 (we described it in
`notes\current\LARP-1.md` on 12-05, GIMZZY-1 row 6, CNF-SCAN-FULL-1 B5 "rank low"). What is new is MAX's measurement
(LARP-REF-1) that makes it the biggest gap we have: our preparing 28.7 ms vs Larp's 2.7-3.0 ms at the same scene.**

1. **The hook table is for OUR title build.** CODE: `ref\larp-scout-20261207\crates\larp-game\src\hooks.rs:1275-1276` `HOOKS`
   for blake3 `b99f876b74d4...`, which is exactly the hash our run.rs prints for our title (MEASURED, run 20261206-124110,
   GAME-SETTINGS-PORT-1 line 23; KEY-PROMPTS-1 line 21). Every offset in it applies to our exe as is. Filled groups (hooks.rs
   line): pieces 1278, streamed 1375, stream_pager 1405, render_phases 1455, global/descriptor tables 1509/1518, **wcheap 1531**,
   bvh_alloc/free 1668-1672, view_pool_free 1674, stream_band 1681, **copy_back 1698**, mip_counts 1757, video_planes 1786,
   **heap_events 1799** (17 functions), subrender, capacities, viewports, settings, first_person, ...
2. **The graphics heap (`heapfeed`).** Larp's log (MEASURED, MAX 08:17, `ref\larp-run\logs\max-ref.log.err`): `the title's
   graphics heap 0x4fc60000+0xae00000: one buffer in the card's memory, fed from title memory at the title's announcements
   through the copy queue; nothing compared, nothing fetched back, no guards`. CODE: `crates\larp-gpu\src\heapfeed.rs:1-50`
   (one card buffer over the WHOLE heap; filled once at creation; after that `written(range)` from the hooks copies the range
   into upload memory on the caller's thread and queues a copy; before every host submission the queued copies go to the copy
   queue and the submission's queue waits on its fence; the card-only frame heaps 4 and 5 are never a copy destination
   (`cards_own`)). The announcements: `apps\larp\src\heap_events.rs:1490-1573` places 17 detours (`xmem_cache_writeback_range`,
   `frameheap_flip`, `gctx_kick_q`, `cctx_kick_async_q`, `gctx_end_phase_submit`, `frame_gpuqueue_enqueue_lists/_batch`,
   `discard_batch`, 7 `gbuf_material_*`, `gpupool_record48_rebuild_q`, `drawpacket_build`, `frameheap_view_finish_fill_items`);
   each turns its arguments into byte ranges (`heapfeed::written` call sites at heap_events.rs:187, 254, 443, 454, 481, 554,
   743, 819, 836, 1197, 1222, 1477). If any hook fails to place, the heap is not fed and the generic path runs.
   Checked by `LARP_HEAP_CHECK=1` (diagnostics builds): a model of every queued byte compared with title memory at each flip
   and at each list's submission (heapfeed.rs:26-50).
3. **Other buffers.** `wcheap.rs` (1,565 lines): buffers in the write-combined heap that shaders write and the CPU never reads
   are "taken" (card-owned from creation, never refreshed / compared / written back); `finals.rs` (789): a range is final from
   a write-lock's unlock until the next lock, so its host copy takes it once per generation and never asks the write watch;
   `copyback/readbacks.rs` + `copy_back` hooks: only ranges the lists DECLARE written land, and only for the title's readback
   rings; `pieces.rs` (1,552) + `streamed.rs`: streamed geometry gets a piece of a card buffer and the title's GPU address is
   rewritten to it (no copies of streamed geometry). Larp's census (MEASURED, its log): `windows of title memory outside buffers
   0 alive 0 MB`, `copies numbered for shaders that read title memory by address 0 alive`, `host copies of title memory 6,448
   alive 1,038 MB` (they exist; they are just not re-sent).
4. **Ours, measured at the same scene (run 20261207-081201, exe 49ff6133f, frame line 39.0 ms, 5,172 draws):**
   `preparing 28.73 ms = copies 11.02 + the rest 17.71`; stages: **ask 6.38** (write-watch kernel askings 2.7 ms on the
   submitting thread + 8.2 ms on others; guards 1.0 + 6.4; refresh_ask 1.7 + 11.1), **front 2.84, steps 4.75 (+10.65 copies)**
   (list steps: refresh 26,709 a frame 7.93 ms), card 2.00, sweep 3.05 beside; **copying back 3.2 ms 0.6 MB**. Refreshes by the
   copy's kind: **windows 311 a frame, 21.0 MB**; two-sided card copies 586, 3.9 MB. Heap twin (VICTORY_HEAP_TWIN=All, our
   Darner-derived design, `build-integration\crates\victory-gpu\src\heap_twin.rs:1-60`): heap 0x5c00000+185 MB in 5 parts
   (gpu-ro 38, wc 47, noncoherent 100 MB); lookups answered 31,159 a frame; **not answered: across a part's edge 778.5 a frame
   (135,466 MB asked, i.e. ~174 MB each = views spanning the whole heap)**; syncs 11 a frame, 1,958 4-KiB parts 7.65 MB,
   4.45 ms, **kernel askings touching the heap 46.5 a frame, 5.46 ms**.
5. **The two differences that explain most of it (GUESS until measured, by the arithmetic above):**
   - (i) **Our twin is per PART, Larp's heap is ONE buffer.** `heap_twin.rs:2240-2248` (`part_of_in`) answers a lookup only
     if it lies inside one part; `missed` (heap_twin.rs:2314-2334) counts the rest "across a part's edge" and "what these read
     comes from the old copies". 778 lookups a frame of ~174 MB each are the title's own buffer over the whole heap (Larp:
     "the heap's title buffer (the title's resource over its transient pool, frame heaps and pools)", heapfeed.rs:4-7). GUESS:
     these are a large share of our 311 window refreshes / 21 MB a frame and of the front / steps refresh time. Check without a
     run: the window refreshes' addresses vs 0x5c00000+185 MB (one log line in count mode), or with the next run's existing
     lines. No hooks needed to fix (i).
   - (ii) **We learn what the CPU wrote by asking the kernel; Larp is told by the title.** Our twin sync asks the write-watch
     journal (heap_twin.rs:45-54; 22 askings, 46.5 kernel askings over the heap, 5.46 ms a frame) and the generic path asks
     again per copy (ask 6.4 ms + guards); Larp's 17 hooks make that zero for the heap, and finals / wcheap make it zero for most
     buffers. Needs the hook layer (ii).
   - Copy-back: ours 3.2 ms / 0.6 MB a frame; Larp 0.0 because wcheap "taken" buffers are never fetched and readbacks land only
     declared ranges (LARP-1 table). Needs the wcheap + copy_back hook groups.
6. **What we have of the hook layer.** `build-integration\crates\victory-loader\src\callhook.rs:142-198` (`redirect_call`,
   `hook_entry`, `patch_bytes`, `after_stub`: used by the prompts / settings / frame-rate patches); `victory-game\src\lib.rs:19`
   `KNOWN_BUILDS = &[]`. Larp's general detour is `crates\larp-loader\src\detour.rs:82-` (368 lines: relay pages within +-2 GB,
   displaced prologue checked byte-for-byte, rip-relative fix-ups; refuses on any other code). So stage 0 of a port is small.
7. **Contracts.** Hooks change nothing the title can see when they only observe arguments and call the original (SILENT for
   the GPU contracts; the title's code bytes are patched, as our prompts / frame-rate patches already do). heapfeed's "nothing
   comes back" and wcheap's "taken" rest on a TITLE rule (no CPU read of those bytes), not on a console rule: LD-A1 / MEM-A26 as
   LARP-1 #2 says; a title that read them would see stale data. Must-fail check: Larp's own `LARP_HEAP_CHECK` /
   `LARP_WCHEAP_FINAL_CHECK` models.

### S2-B. Title threads on the better cores; 8 recording threads
- **Placement.** Larp (MEASURED its log): `the title's threads and the layer's frame threads are bound to the host's better
  cores as each starts; every other thread ... runs on all ... bound="0-15" free="0-31"`. CODE:
  `crates\larp-hle\src\modules\placement.rs:1-45` (`LARP_CORES=fast` default: the title's main thread, every thread the title
  creates (its CreateThread creates suspended and binds), the layer's title-code threads and frame threads go on the better
  cores; the title's own `SetThreadGroupAffinity` / `SetThreadAffinityMask` masks are NOT passed on). Upstream 5a81338
  (vanya890, 12-06, #1223): on a symmetric multi-CCD CPU pick ONE L3 domain (was a union that disabled placement).
  **Ours: not the same.** `build-integration\crates\victory-gpu\src\cores.rs` places only OUR threads (`VICTORY_FAST_CORES=2`
  default, cores.rs:171-178), by last-level cache only with `VICTORY_CACHE_CORES=1` (default OFF, cores.rs:124-135), and the
  title's threads keep their own masks unless `VICTORY_TITLE_AFFINITY=ignore` (cores.rs:397-420); `VICTORY_OWN_CPUS` in the
  Play-reflect22 profile is `off`, which the code refuses ("not understood", MEASURED 081201 log; harmless). This PC has 32
  logical processors; Larp chose 0-15 (GUESS: the stacked-cache CCD). Lead for (b) and (d): the title's render / game
  threads may run on the other CCD or be packed by their console masks.
- **Recording threads.** Larp (MEASURED its log): `recording threads: 8 (index bytes [21, 22, 23] for the added ones), 100
  setters reach each; async compute off`. CODE: `apps\larp\src\subrender.rs:1-45` (797 lines) + `larp-game\src\subrender.rs`
  + `larp-loader` `move_data` / `replay` / `call_after`: the title's compiled-in count of FIVE render-phase recording threads is
  raised to 8 (`LARP_SUBRENDER_WORKERS` 6-8; 5 = as shipped) by moving every per-thread static array, re-running "set all six"
  setters for the added ones, and turning the title's async compute off (track-slot limit). **Ours: none** (our 7,800-draw
  recording is our own translation work, 126 ms of thread time a frame across our recording threads; the title's 5 threads
  are untouched). Lead for (d) (frames where the title's own threads do not submit) and for the submitting thread's wait on
  the title. Heavy title surgery; in the initial import (85b5b41), not new.

### S2-C. Smaller finds (frame time, stalls, memory), each new upstream since 1e2ebf4
| find | theirs (CODE) | ours (nearest) | why it matters |
|---|---|---|---|
| read_record spin 32 -> 2048 before the 1 ms sleep | a9d77b8 descriptor (author: "periodic 50-100 ms frame-time spikes on Windows") | our descriptor record reader: check `rg read_record build-integration\crates\victory-gpu\src\descriptor*` (shared lineage) | stalls (d); one constant |
| quad-mask pipeline variant never holds the frame (was up to 2.7 s) | d241fd1 pipeline/make.rs | our pipeline make path (shared lineage) | hitches |
| concurrent shader-cache misses coalesced | 631c539 larp-pipeline/cache.rs | victory-pipeline cache | hitches at first sight |
| DirectStorage head-of-line staging fix, workers capped by RAM | a9a94f5 hle/dstorage.rs (+389) | victory-hle dstorage | streaming stalls while moving (d), memory (c) |
| descriptor heap destroyed -> drop its view cache + HeapRun | 3b064ae | descriptor/host.rs | stale views by reused address (picture), memory |
| release takes a slot's kept resource before it reads free | b3d429e descriptor/host.rs | descriptor/host.rs | race (crash / wrong view) |
| deferred cross-queue Touch construction | 0bc14e6 gpu/host.rs (+317/-128) | host.rs submit | submitting-thread time (b) |
| lock-free empty checks, O(log N) private-data clean-up, NAMED leak | 78e65bc gpu/object.rs | object.rs | memory growth (c), CPU |
| streamed hand-outs refused for the budget logged | 950729d | (pager I_Lim, MEM-GROW-1) | memory (c) visibility |
| title memory counted for XMemGetWorkingSetStatistics (opt-in) | de9b9cd xmem | victory-hle xmem | the title's own streaming budget sees real use (c); title-visible: contract MEM rule needed, SILENT until checked |
| exact wave32 for 9 RT/probe programs + IrradianceCache_Shade widening | 3782be1 (L1 above) | RT-SPOTTY-2 committed `VICTORY_RT_WAVE_WIDE` dd5d3f38c (MAX 08:28) | picture (a) |
- Checked after the table (grep, build-integration): `SWEEP_SETTLE_MS` and Larp's `read_record` spin have NO match in our
  tree (our host.rs / descriptor code diverged from Larp's), so the a9d77b8 and KittyGasm 303e711 rows are leads to look for
  the same pattern by behaviour, not one-constant ports.

## S1 (cont.). Upstream releases and forks
- Upstream releases (gh, MEASURED 08:5x): v1.1.12 2026-12-06 17:39Z (the user's packaged build), v1.2.0 21:29Z, v1.2.1, v1.2.2,
  **v1.2.3 2026-12-07 04:27Z** (newest). So the user's Larp is ~4 releases behind upstream head a8d0dee. No binary looked at.
- Forks: 991 forks of gamingwithhomie/larp (gh, all pages); 367 pushed after they were made; compared with upstream main
  (default branch only): **61 have commits upstream lacks**. Licence: every one of the 61 reports GPL-3.0 (gh licence field);
  two forks have no common history with upstream (NaxP1, Nikide: not compared). List: scratchpad `cmp.tsv` (not kept).
- **"CNF Larp"** = gamingwithhomie/larp itself (GIMZZY-1 sec. 1; our `ref\cnf-20261205` is its 12-05 head). Forks named CNF:
  hawttawtyprincess/CNF-KittyGasm (368 ahead / 298 behind, GPL-3.0, pushed 12-07 04:51Z: a cherry-pick distribution of upstream
  PRs plus its own reverts), and a dozen others with 0-1 own commits.
- **"Gimzzy-Larp"**: still no source. The leaderboard entry is a private build (GIMZZY-1). Public repos with the name are not
  forks: ancodctrl/GIMZZY-Larp-2.0.0-Zurk-Fix2 (AGENTS.md, AI_HANDOFF.md, CHANGELOG.md, README.md only), IndianStalker/
  gimzzy-larp-mouse-keyboard (a source tree with `.larp-patches`, input work), Qu34tin/... (installer, ignored per the brief).
  Not read further: input-only (U_Lim for anything else Gimzzy has: no source).
- Forks with perf / memory / RT / stall work (subjects read; diffs read only where marked):
  | fork (licence GPL-3.0 all) | own commits | what (subject) |
  |---|---|---|
  | SaymonMaster14/larp | 58 | **heapfeed sharded into 16 / 64 address-striped arenas** (d3e3f2e `LARP_OPT_HEAPFEED_FAST`, cd2efd1 `_64`), heap_pass offloaded to an async worker (193b94c) and 4-thread parallel (728116f), VEH-backed safecopy on private heaps (00bb712), wave32 reductions / quad ops / ScreenProbes barrier fixes (e4ad623), "auto-free hybrid CPUs" (b673ce0), DirectStorage HoL, xmem page reclaim (c45769f) |
  | mauri9911/Blacksi-Port-Larp | 41 | "preparing -23%" release (05eb0d3), heapfeed copy coalescing (d815e97), AVX2 safecopy (a591e5f), APU async; much multiplayer |
  | hawttawtyprincess/CNF-KittyGasm | 368 | **303e711 (diff read): the 5 s sweep no longer settles (drains) the card, targeted RT UAV barriers, shadow drop via a reaper** (hitch every 5 s); placed-view padding / draw::Built / PLACED_RAW leaks (f8e3fc0); host-RAM floor before new card copies (4dd9146); RT structure map RwLock (434f079); memory orphans (7730c34) |
  | hereweareagain12345-afk/larp | 48 | ports of the same: async sweep / RT UAV hitch, 1M ownerless view cap, stale live lists blocking descriptor slots (4913584) |
  | modeape/larp-hybrid | 11 | lock-free `card_dirty`, zero-alloc `watch::writes_into` (9d132b8) |
  | zentros/larp-performance | 10 | ownership / residency for low memory, nested alias resolution (5734df6), layer card memory bound on small cards |
  | Testaross/-pooplarp | 5 | rebase on v1.2.3; PSO residency and draw-state reclaim under RAM pressure (9819340, 21d46ab) |
  | monsterlag/larp | 6 | buffer heaps prepared on a background thread (c18ad2c) |
  | naitangs/larp-rx6600 | 76 | `LARP_EVEN_PACING=1` frame pacing (fb0a3f0), descriptor skip taken wave-wide (9680c0b), barrier dedup (bba4ac4) |
  | ZerefDragnee1l/larpzer | 69 | RTGI and wave32 work (read by the previous session, notes lost at its stop: not re-read; U_Lim) |
  | AMD / Linux forks (iceboerg00, TrinityForever15, MrStuffnStuff, Bad3r, toussoul, Troplo, Solziii) | 35-160 | RADV / RDNA2 / Proton: not relevant to the RTX 5080 rig |
  None of the forks changes the memory MODEL; the perf forks make Larp's heapfeed / heap_pass cheaper still. Their numbers are
  their rigs' only (none measured here).

## S3. Ports ranked (for MAX to start; every one behind a switch, default off; licence GPL-3.0-or-later, credit as named)
| rank | port (switch) | source (origin, licence) | expected effect (label) | cost | first stage |
|---|---|---|---|---|---|
| 1 | **Heap twin as ONE buffer over the whole heap** (`VICTORY_HEAP_TWIN_WHOLE=1`), sync still by our write-watch journal | Larp `heapfeed.rs` shape (gamingwithhomie/larp, 85b5b41, GPL-3.0-or-later; credit Larp); our `heap_twin.rs` (Darner) | removes the 778 cross-part lookups a frame that fall to old copies; GUESS: a large part of the 311 window refreshes / 21 MB and of front / steps refresh time (MEASURED inputs: run 081201 heap twin + copy engine lines) | M (one card buffer, map parts into it; the card-only frame heaps must never be a copy destination: Larp `cards_own`) | count mode first: log the window refreshes' addresses against the heap (proves or kills the GUESS, no new mechanism) |
| 2 | **Title hook layer, stage A: heap announcements** (`VICTORY_HEAP_EVENTS=count|1`) replacing write-watch askings for the heap | Larp `apps\larp\src\heap_events.rs` (1,573), `larp-game\src\hooks.rs:1799-1928` (offsets for b99f876b = our title), `larp-loader\src\detour.rs` (368); GPL-3.0-or-later, credit Larp | removes the heap's 46.5 kernel askings / 5.46 ms a frame and the twin's 4.45 ms sync askings (MEASURED costs on our side; removal GUESS) | L (detour + 17 hooks; `count` = hooks call the original and only log ranges vs our journal) | detour.rs + `count`: compare announced ranges with what the journal reports, per frame (must-fail: a journal range no announcement covers) |
| 3 | **Title threads on the better cores** (`VICTORY_TITLE_CORES=fast`) | Larp `larp-hle\src\modules\placement.rs` (628; + 5a81338 vanya890 one-L3 fix); GPL-3.0-or-later | lead for (b)/(d): title render / game threads off the other CCD; GUESS, unmeasured | S-M (bind each title thread at create; drop the title's masks) | first: try existing switches `VICTORY_CACHE_CORES=1` + `VICTORY_TITLE_AFFINITY=ignore` in one launch (no code) |
| 4 | Title hook layer, stage B: wcheap "taken" + copy_back declared ranges (`VICTORY_TAKEN=count|1`) | Larp `wcheap.rs` (1,565), `copyback\readbacks.rs`, hooks.rs:1531 / 1698 | copy-back 3.2 ms / 0.6 MB a frame toward 0 (MEASURED cost; removal GUESS); title rule (LD-A1 / MEM-A26), needs sign-off | L | after rank 2's detour exists |
| 5 | 5 s sweep without a card drain + targeted RT UAV barriers | CNF-KittyGasm 303e711 (nathan, GPL-3.0) | periodic hitch; first check whether our sweep settles the card (our `sweep 3.05 ms` beside preparing) | S | read our sweep path |
| 6 | 8 recording threads (`VICTORY_SUBRENDER=8`) | Larp `apps\larp\src\subrender.rs` (797) + loader `move_data` / `replay` / `call_after` | lead for (d) and the submitting thread's wait on the title; GUESS | XL (title surgery, async compute off) | after 1-3 |
| 7 | Upstream small fixes: 3b064ae, b3d429e, d241fd1, 631c539, a9a94f5, 78e65bc | Larp upstream, GPL-3.0-or-later | stalls / leaks; each S | S each | by behaviour (our code diverged) |
| - | wave-wide programs (L1) | 3782be1 | RT picture | taken by RT-SPOTTY-2 (`VICTORY_RT_WAVE_WIDE`, dd5d3f38c) | - |

**The one or two most critical:** rank 1 + rank 2 (the heap as one card buffer, then told by the title what was written).
Together they are Larp's answer to our preparing 28.7 ms vs 2.7 ms. Neither is H_Lim: our cost is I_Lim (our twin's per-part
layout and our kernel askings), and the hook offsets for our exact title are already written in Larp's table.

## Sources used
- GitHub `gh` (read only): commits, compare, forks (all 991), releases, two fork diffs. Searches: search words only.
- Code read: `ref\larp-scout-20261207` (head a8d0dee) by hand (Larp is in no graph); our side `build-integration` read only.
- Logs: Larp's `ref\larp-run\logs\max-ref.log.err` (MAX's run), ours `bvh-runs\20261207-081201-...\victory.log`.
- Notes: LARP-1, GIMZZY-1, CNF-SCAN-FULL-1, CNF-RELOOK-2, MEM-GROW-1, LARP-REF-1, GAME-SETTINGS-PORT-1, KEY-PROMPTS-1 (rg).
- Code graph (graphify-code): not used this session: the asked symbols (heap_twin, cores) are this week's files, read directly
  in the worktree as the brief allows. Kit: not used: no find changes what the title can see except de9b9cd (marked SILENT /
  needs a MEM rule) and the title-rule rows (LD-A1 / MEM-A26, from LARP-1). Exa: not used: GitHub held everything needed.

## Not looked at
- ZerefDragnee1l/larpzer RTGI / wave32 diffs (the previous session read them; its notes were lost): U_Lim, re-read if RT-SPOTTY-2 wants it.
- Diffs of upstream 0bc14e6, a9a94f5, 78e65bc beyond their subjects / stats; v1.2.x release notes text.
- Fork branches other than each fork's default branch.
- Whether our window refreshes are inside the heap (rank 1's first stage answers it).
