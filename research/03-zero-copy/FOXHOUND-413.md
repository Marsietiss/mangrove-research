> **Scope Note:** This optimization stack was developed and A/B-benchmarked specifically for the **Team Green (RTX)** D3D12.X translation branch (`v2026.11.30.03` / `e1251c31` base, Agility SDK `1.614.1`, ReBAR ON). It is posted here as an RFC / architectural idea in an active community hub so maintainers and contributors can inspect, cherry-pick, or adapt individual mechanisms.
>
> **Open Reuse (MIT-0 / Public Domain):** Any use is welcome — I am only researching and sharing measured results, not maintaining forks or opening PRs myself. Everyone is explicitly free to copy, adapt, integrate into their own code, or open PRs with any of these patches, scripts, or notes (with or without attribution).

---

## Overall End-to-End Speedup on Team Green (RTX 5080) + 8-Core x86-64

Measured end-to-end across the full stack (`patches 01..10` + verified 8-core runtime toggles) on **Ryzen 7 5700X (8C/16T) + RTX 5080 16 GB (ReBAR ON, 1440p + DLSS Quality, warm cache, 3k–4k draws/frame)**:

| Metric (3D-only) | Stock Baseline (`e1251c31`) | Full Optimized Stack (`01..10` + flags) | Net Improvement |
| :--- | ---: | ---: | ---: |
| **3D FPS (median)** | `~13.1 FPS` | **`19.4 – 20.9 FPS`** *(p75 `21.9`, peaks `22.5–26.0`)* | **`+48% .. +59%` FPS** |
| **Frame time (median)** | `~76.3 ms` | **`47.8 – 51.5 ms`** | **`-24.8 .. -28.5 ms (-32% .. -37%)`** |
| **Refreshes (`refr`)** | `~33.2 ms` | **`13.7 – 15.6 ms`** | **`-53% .. -59%`** |
| **Write-watch (`ww_ask`)** | `~27.3 ms` | **`8.6 – 11.1 ms`** | **`-59% .. -68%`** |
| **1s VAD-lock spikes (`WW_hi > 5 ms`)** | `23 / 40` ticks | **`0 / 41` ticks (ZERO)** | **`-100%` VAD spikes** |
| **Worst frame hitch (`max frame_ms`)** | `156 – 358 ms` | **`62.7 – 73.1 ms` (0 hitches >100 ms)** | **`-53% .. -79%` stutter** |
| **Visual / Unit Tests** | baseline | **0 visual regressions, `139/139` unit tests PASS** | lossless |

*(Every individual patch and toggle below is also backed by its own isolated, same-binary paired A/B delta.)*

---

## Hardware & Measurement Methodology

- **Test rig:** AMD Ryzen 7 5700X (8C/16T, 32 MB L3) + 32 GB DDR4 + Team Green RTX 5080 16 GB (ReBAR ON, Agility SDK `1.614.1`) + Windows 11.
- **Methodology:** Same-binary, same-warm-cache back-to-back paired `--release` A/B (`FLAG=0` vs `FLAG=1`), strictly 3D-only frames (`draws >= 1000`), normalized `ms / 1k draws`, 1-second submitting-thread breakdown (`med / mean / p90`), plus visual verification and full unit-test passes (`72/72 watch::`, `48/48 xmem::`, `18/18 send::`, `1/1 bury_tests`).
- **Standalone Clean-Room Benchmark & Digital-Twin Lab (zero proprietary assets):** https://github.com/POMXARK/victory-city-bench

---

## 1. Zero-Rebuild & Runtime-Flag A/B Results (from previous discussion)

All numbers below are same-binary paired `--release` A/B runs on the 8C/16T + RTX 5080 rig:

| Change / Toggle | Paired A/B Delta (3D-only) | Physical Mechanism |
| :--- | :--- | :--- |
| `VICTORY_COPY_BESIDE=1` + `VICTORY_STORE_BESIDE=1` | **`frame_med 65.40 → 51.50 ms (-13.90 ms / -21.3%)`**, **`FPS 15.30 → 19.40 (+26.8%, p75 21.90)`**, **`sub_total 61.60 → 44.60 ms (-17.0 ms)`**, **`ww_ask 15.30 → 8.60 ms (-43.8%)`**, **`WW_hi>5ms spikes 23/40 → 0/41 (ZERO)`**, `copies_mb -31.2%` | Routes title `memcpy` and single-word stores through the alias view beside `PAGE_READONLY` guards, eliminating `MmAddressCreationLock` VAD-lock storms. |
| `VICTORY_D3D12_BACKGROUND=0` | **`ms/1k draws 23.56 → 18.54 (-21.3%)`**, **`max frame_ms 163.3 → 83.5 ms (-48.9%)`**, **`ww_ask 24.20 → 17.00 ms (-29.8%)`** | Disables driver D3D Background Threads that contend with submission/worker threads on 8C/16T CPUs. |
| `VICTORY_PROCESS_MEMORY=0` | **`frame p75 -13.7 ms`** | Disables periodic 5s `~100k` `VirtualQuery` VAD-lock storms. |
| `VICTORY_WIDE_FILLS=0` | **`frame_med 63.55 → 56.70 ms (-6.85 ms, p75 -17.90 ms, max 358 → 67 ms)`**, `Commit -328 MB` | Confirms the **8-Core Background-Thread Law** (8× confirmed): keep `ASK_FIRST=0`, `WIDE_FILLS=0`, `SWEEP_OFF_THREAD=0`, `UPLOAD_AHEAD=0`, `SNAP_BESIDE=0`, `SEND_BESIDE=0`, `SPLIT_PRELUDE=0`, `D3D12_BACKGROUND=0`. |
| `VICTORY_WC_BAR=3` (smart ReBAR) | `card 6.6 → 0.8 ms` (`91.1%` of full WC speedup, `0` `GpuWrite` readback drops) | Places only `!allow_uav` write-combined buffers directly into ReBAR `D3D12_HEAP_TYPE_GPU_UPLOAD`. |

---

## 2. Sequential Patch Series (`01` → `10`, Isolated Secret Gists)

Every patch carries a sanitized header (`Base commit: e1251c31`, `Mechanism`, `Env switch`, `A/B summary`) and sits behind an explicit `VICTORY_*` toggle for risk-free A/B testing on any branch:

| Order | Patch File & Secret Gist | Env Switch (Default) | Target Bottleneck & Paired A/B Delta |
| :---: | :--- | :--- | :--- |
| **01** | [`01_sim008_guard_sharded_vp_stripe.patch`](https://gist.github.com/procotos-art/1dd2cdb521366b5eb3db588218c3cbff) | `VICTORY_GUARD_SHARDED=1` (ON) | 64-stripe `VP_STRIPE` (`4 MiB`) outside global `GUARDS` lock → **`refreshes 33.2 → 19.4 ms (-41.6%)`**, **`ww_ask 14.3 → 7.8 ms (-45.5%)`**, `frame_med 76.3 → 58.7 ms` |
| **02** | [`02_sim011_steps_fast_and_listed_twins.patch`](https://gist.github.com/procotos-art/59f4eb09b88bf4343ea83b182f24444c) | `VICTORY_STEPS_FAST=1`, `VICTORY_LISTED_TWINS=0` | $O(\log N)$ binary-search `title_written_ranges` + `8,788 → 0` raw twins/f → **`frame_med 71.5 → 63.2 ms (-8.3 ms)`**, **`prep 64.7 → 55.9 ms (-8.8 ms)`** |
| **03** | [`03_sim010_m4_low_l0_dma.patch`](https://gist.github.com/procotos-art/7d6e170d0cf53a20d559573e3e630c81) | `VICTORY_LOW_L0_DMA=1` (ON) | `MEM_PRIVATE \| MEM_WRITE_WATCH` + `OpenExistingHeapFromAddress1` L0→L1 DMA (`>=512 B` runs) → **`frame_med 67.60 → 58.45 ms (-13.5%)`**, **`refr 23.10 → 15.75 ms`**, **`card 2.80 → 0.90 ms (3.1×)`** |
| **04** | [`04_sim013_desc_mirror_cap_and_soft_batch.patch`](https://gist.github.com/procotos-art/83008639836f7c73d76c451d593a7f8a) | `VICTORY_DESC_MIRROR_CAP=1`, `VICTORY_SOFT_BATCH=1` | Cap descriptor mirror scan (`38 → 18.5 MiB`) + `4 MiB` `LAZY_AT` batched soft views → **`prep 61.30 → 44.85 ms (-26.8%)`**, **`ww_ask 27.30 → 13.15 ms (-51.8%)`** *(clean-applies with 0 conflicts onto `XSEmu/core`)* |
| **05** | [`05_marsietiss_review_fixes.patch`](https://gist.github.com/procotos-art/3a0e61f3ea78e8483be166780c26270b) | *(hardening)* | `VP_STRIPE` reopen guard, drop `ahead_intact` heuristic, strict per-range landing-safe `L0_DMA` gate |
| **06** | [`06_marsietiss_arming_and_strict_l0_gate.patch`](https://gist.github.com/procotos-art/156172bb1b8d610322ffe94d28d0a460) | *(hardening)* | `ARMING` bitmap + real-path `protect_here_striped` race test (`72/72 watch::`), strict `card_l0_dma_allows` UAV gate (`18/18 send::`) |
| **07** | [`07_prelude_shared_alloc_and_batch_cache.patch`](https://gist.github.com/procotos-art/f843222e4211d06a0c33f3ff483bddcb) | `VICTORY_PRELUDE_SHARED_ALLOC=1` (ON) | 1 shared prelude `ID3D12CommandAllocator` per submission (`~136 → ~17–31` resets/f) + `Batch::add` last-key cache → **`prelude_rec max 8.18 → 4.87 ms (-40%)`** |
| **08** | [`08_soft_fast_fills_and_stack_read.patch`](https://gist.github.com/procotos-art/2ce36563220c519bd28bc31780e4a9b9) | `VICTORY_SOFT_FAST=1` (ON) | Sequential batched `Step::Fill` (1 QPC/flush vs `~20k`/f) + stack `FastHit::Single` in `soft_read` → **`run_deferred 4.73 → 3.17 ms (-33%)`**, **`steps-refr 8.50 → 6.70 ms (-1.80 ms)`** (`48/48 xmem::`) |
| **09** | [`09_lock_trim_watch_bury_desc.patch`](https://gist.github.com/procotos-art/ad6d247c2853514ea0677cc1e856633c) | `VICTORY_LOCK_TRIM=1` (ON) | `PROTECTED \|\| ARMING` bitmap fast-path in `title_memory_written` + 64 cacheline-aligned `RETIRED` shards with lock-free `AtomicU64` oldest-fence skip in `bury()` + `release_dynamic_batch` → **`sub_lock 1.80 → 0.90 ms (-50%)`**, **`sub_tot -1.90 ms`**, **`steps -2.00 ms`**, **`max_fms 155.9 → 73.1 ms (-53%)`** |
| **10** | [`10_ask_flush_batch_write_watch.patch`](https://gist.github.com/procotos-art/4997d1c77ace242cf2981d9efffcd02e) | `VICTORY_ASK_FLUSH=1` (opt-in) | Single `watch::ask_more(&ranges)` per `Batch::flush` / `due` pass while `watch::is_kept()` is active (0 extra threads, adapted from `XSEmu` PR `#162`) → **`5s FPS +12.0%`**, **`ms/1k 24.20 → 20.18 (-16.6%)`**, **`ww_ask 22.20 → 18.30 ms (-3.90 ms)`**, **`max_fms 326.8 → 85.1 ms (-74%)`** |

---

## 3. Debugging Tools, Codebase Indexer & Launch/Build Guides (Secret Gists)

1. **Debugging, HW Telemetry & Paired A/B Harness (`compare_ab_logs.py`, `parse_diag.py`, `run_paired_ab.ps1`, `run_hw_monitor_bench.ps1`):**
   - https://gist.github.com/procotos-art/460cd39f48544dfdc050ac4620a01374
2. **Fast Zero-Dependency Codebase Indexer (`build_code_index.py`, ~1.5 s) & Local Official API Spec Search Stack (`rg` / `fd` / `ast-grep` / `DirectX-Specs`):**
   - https://gist.github.com/procotos-art/6f93e0a569d9c1a2f21a2e9a36125954
3. **8-Core + Team Green (RTX) Launch Flags, 4.2× Faster Windows Release Build Config (`.cargo/config.toml`), Proven Silicon Laws & Closed Dead Ends:**
   - https://gist.github.com/procotos-art/fa5d926e6a55cb4b7298295c3d22e757

---

## Credits & Reviewers from the Previous Thread

Huge thanks to @Marsietiss (deep code reviews that directly produced hardening patches `05` and `06` plus zero-copy dead-end analysis), @tikD1337 (independent A/B validation on RTX 4070 Ti SUPER + Ryzen 5 7600 and clean `VICTORY_WC_BAR=3` PR), and @zonehammer (RTX 4090 A/B data confirming the `PAGE_READONLY` read-explosion trade-off on `GUARD_LEARN`).

