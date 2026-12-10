# Combined architecture protection recovery

`exp/codex-full-arch` is an isolated continuation of `exp/full-arch` at `0daf2018b`, descended from `02257a00f`. New commit `4fce9302e`. The diagnostic release executable SHA-256 is `5a9c22d469cbdf299c870ae0c46861e2c3f32f1e9af274077f6042f7d4557d8f`. It is staged at `rel045-dev2-check/cause-codex-full-arch/play-coolfox/victory.exe` with its exact hash pinned in the rig recipe.

## Protection changes

The record path can change at most one page per locked piece. A multi-page transition uses the existing per-region query before applying protection. This keeps the original protection of each region, including a change on the tail of a group and adjacent reservations. Single-page and no-change cases can still use their records. These checks can restore some of the query cost avoided by PROT-LAZY-2. The level-0 path stays unchanged.

At idle-lease levels 2 and 4, registering a kernel pin now visits the relevant stripes even when the idle gauge is still zero. It waits for a release already inside its stripe. Host kernel copies into title memory keep a pin through all their return paths. Restoring a forgotten read-only page in the final fault look or self-check clears its idle mark. Overlapped file completion after the API returns remains outside this seal.

`VICTORY_PROT_FORGET_BATCH=1` enables narrow-range restore batching, off by default. A run is bounded by the stripe group, current committed read-only region, allocation boundaries, ownership gaps and recorded target protection. A failed batched protection call re-queries pages before retrying them individually. It counts pages restored rather than calls made. Batch fallback retains the old path's limitation for protection changes uncoordinated with the arbiter between the query and the protection call.

The returned agent corrected the source measurement. `vp_by` in run `233416` is emitted about once per second. Forget was 32.6% of calls across the run but 7.4% of calls in the steady-shop segment. The 10,560-call interval was outside that segment. The test reduces sixteen eligible restores to one, with end-to-end frame-time benefit unmeasured. Exa was unavailable to the research agent, which used the local Microsoft spec mirror.

## Verification

The combined protection, lease, ARCH-2 and watch test filter passed 295 tests with zero failures and one ignored. All six must-fail regressions failed under deliberate mutations and the original source was restored. The guarded diagnostic release build passed. See `check-logs/codex-full-arch-regressions.log`, `check-logs/codex-full-arch-mutations.log` and `check-logs/codex-full-arch-release.log`.

The original alias extra-buffer change is still missing. The T3 search traces it to a user relay of a parallel-session report, without a source revision, patch or originating session link. The available local and private remote refs did not contain it. The candidate includes ARCH-1, ARCH-2 and the heap twin. It is not the full architecture requested and no substitute alias implementation was attempted.

## Runtime correctness verdict

Private run `20261205-000006-mangrove-series-s-play`, Series S at the shop, canaries on, `VICTORY_PROT_LAZY=3`, `VICTORY_PROT_FORGET_BATCH=1`. The executable was hash-checked before launch. The game closed at the end of the short check. No visual review was done, and the recorder declined to start at its 25 GiB disk threshold.

- ARCH-1 B1 judged 59 gameplay samples and found zero mismatches, failed samples, broken leases, orphans or bypasses. The fixed window contained 31 judged samples. The heap twin placed a 27 MiB span. VERFAST reported zero stale hits among 1,370,042 judged rechecks across the run.
- ARCH-2 failed. It reported 14 differing 4 KiB parts among 11,138 sampled blocks at the validator's final in-window report, and ended at 31 among 11,680. Those 31 parts came from four blocks: three legacy untracked, writable private blocks and one hot mapped backing with two views. The detail lines do not identify the writer or prove that the private discrepancies came from a write after the snapshot. No fast-path skip was reported stale. None of these counts judges the carried batched snapshot, since enabling the canary bypasses that branch.
- Instability in camera and RAM pressure also voided the benchmark window. The ARCH-2 mismatches independently fail the byte check. No frame-time comparison is credited. Keep this candidate out of timing and publication while the discrepancy is unresolved.

Raw log `rel045-dev2-check/cause-codex-full-arch/bvh-runs/20261205-000006-mangrove-series-s-play/victory.log`. Harness disposition `check-logs/codex-full-arch-canary.log`.

The legacy and backing failures warrant separate checks. The legacy observer queries current write-watch bits after the copy. A second overlapping ask can clear the bit and publish a newer journal entry before the observer reads those bits. The detail lines have clear bits and do not show whether that happened. A useful control plants a late store and a second ask, then tests that the new journal generation is present and the next refresh repairs the copy. Log that evidence alongside the original mismatch classification.

The mapped backing failure passed the model's before/after generation and exposure check. The printed zero mask and live fields are placeholders in this path. One candidate observer gap is a live alias writer in the kernel-write table whose generation only advances at writer drop. Capture the judged parts and per-view exposure and kernel-write coverage at both observations to distinguish that case from an untracked writer. The runtime evidence does not establish either cause. The title VirtualProtect hook was unbound in this run, so a zero probe count cannot demonstrate coverage of that route.
