# One arbiter handback

The clean ARCH-1 B1 protection baseline is commit `611cbbe045fecd270f4d02dff7994db1eddcb86d` on `exp/arch1-prot-owner`. Use that commit as the baseline. The original checkout contains later work in progress.

## What landed

- `crates/victory-gpu/src/prot.rs` owns the composed lease and write-watch protections. It records owners at 4 KiB granularity, serializes changes in 64 KiB groups, and batches adjacent pages into protection calls. `settle()` distinguishes writable pages, active leases, and faults that belong elsewhere under one page lock.
- B1 leases cover the exact pages read through the imported section's aliases. Prompt leases use the prompt fence, and deferred leases use the host fence value recorded for their submission. Acquisition publishes a lease only after its holds are installed. Acquisition and release do their page-protection work outside the lease-table lock.
- Mapping changes discard stale protection records. Lazy landing and title-memory permission changes notify the arbiter to recheck its cached state. Migrating every remaining permission-changing path into the arbiter is still open.

## Verification

- The workboard records 198 passing tests for the clean state. The tests cover owner-specific release, fault routing, exact 4 KiB coverage, and a lease joiner waiting until the page holds exist.
- All-section run `20261204-081502` judged 5,956 samples and delivered 9.4 MiB/frame directly. All divergence, failure, orphan, broken and bypassed counters were zero.
- All-section run `20261204-082900` judged 4,945 samples and delivered 9.1 MiB/frame directly. The same failure counters were zero. The measured maximum lease wait was 27.5 ms.
- At about 4,200 draws, the workboard estimates lease overhead at roughly 17 ms/frame from the run 18 window and a later lease-off control. Those runs used different builds. The size of the overhead still needs a same-build matched-draw comparison.
- The lease-linger experiment regressed coherence, with 629 bypasses and 629 failed samples, and showed no resolved speed gain. It was reverted before the baseline commit.

## Rerun and next measurement

Use the all-section recipe with `VICTORY_ARCH1_SECTION=all`, `VICTORY_ARCH1_LEASE=1`, `VICTORY_ARCH1_DIRECT=1`, `VICTORY_LOW_L0_DMA=1`, `VICTORY_UNIFIED_BACK=1`, and `VICTORY_L0_PROMPT=1`. For the correctness arm set `VICTORY_L0_PROMPT_CANARY=1`. The launch must set `MANGROVE_SETTINGS_FILE` to load its settings. `VICTORY_ARCH1_LEASE` defaults off and `VICTORY_ARCH1_LEASE_MS` defaults to 50. Require nonzero gameplay direct reads and judged samples with zero divergence, failed samples, orphan recoveries, broken leases and bypasses. Stop if free RAM drops below 2 GB. Use a separate canary-off run for frame timing.

Calibrated GPU timestamps are the next diagnostic for the direct prompt list. A copy queue behind the global direct-queue tail still waits through the earlier graphics backlog. An overlap experiment needs a proven last-use dependency for each destination or separate destination versions, plus GPU-side ordering before consumers. Both dependencies need a byte-exact test that fails when either wait is removed.
