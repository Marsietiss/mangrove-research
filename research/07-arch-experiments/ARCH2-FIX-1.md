# ARCH-2 batch and epoch ordering

Implementation for FULL-ARCH-1. The isolated worktree is `build-arch2-fix` on `exp/arch2-fix`, based on `4fce9302e`. Commit `047a7f0b3` recovers the BATCH observer from the Codex integration agent's 1809 snapshot. Commit `dd2a017e0` adds write ordering, path-specific observations and regression tests.

## The earlier run

Run `000006` is under `rel045-dev2-check/cause-codex-full-arch/bvh-runs/20261205-000006-mangrove-series-s-play`. Its broader byte check found 31 differing 4 KiB parts over four blocks. The private legacy masks were `0x8000`, `0x1fff` and `0x03ff` (24 parts), with the reported kernel bits clear. The mapped backing contributed `0x00fe` (7 parts). VERFAST judged 1,370,042 rechecks with zero stale hits. COPYFAST lock-free consumes were active. The old byte canary explicitly demanded `canary_rate() == 0` before either BATCH branch could run. The configured value was 64, so zero batched snapshots was a reachability result.

## Ordering and regressions

| Path | Reproduced sequence and correction | Negative control |
|---|---|---|
| Shared epoch bytes (WT-A9, MEM-A16, WT-A19, CP-A25) | An older fill reads A. A reported write changes the backing to B and erases the fill entries. A replacement reads and publishes B through the other alias. The old fill could then overwrite both entries with A and return A. Publication now verifies the original claim across every alias. The table revision prevents a stale lookup from claiming after an intervening invalidation. | Remove the claim check. The cancelled fill returns obsolete bytes and overwrites the replacement. |
| Private kernel write-watch bytes (WT-A19, CP-A25) | The epoch stages A for a repeating private block. A CPU store writes B. The next kernel asking reports the part and resets its bit. A refresh could read A from epoch staging despite the newer journal report. That take could mark the part current, then a later partial take omit it while the kernel bit stays clear. The reset path now retires staged data before its report is published. | Remove that retirement. The real Windows write-watch asking reports and clears the bit, then epoch reuse returns 1 instead of 9. |
| Legacy byte canary (WT-A19) | A later asking may reset a write-watch bit before the prior refresh's canary queries it. The comparison now looks at the outstanding bits and the later journal notes under the asking permit. Late journal differences have their own count. | Ignore the later journal note. An owed part with a clear live bit is counted as a divergence. |
| Batch answer use (WT-A19, CP-A25) | An early block is copied after the batch takes both snapshots. A reported write changes the later block. Before using each carried answer, its consumer, backing identity and version must still match. A stale answer is refreshed under the guard lock. BATCH and VERFAST share the version slots, including with VERFAST disabled. | Bypass validation. The later block's clean answer hides the new bytes. |
| COPYFAST consume (WT-A19, CP-A25) | A reported write lands in an omitted part after a carried dirty mask is used. The consume leaves the later generation dirty. When it sees the generation transition, the refresh retries before submission, as it does on the per-block path. | Break after a carried take despite the reported transition. The omitted part stays stale for this refresh. |
| BATCH byte checks | Check both clean skips and the parts delivered from a carried dirty mask. Require stable backing identity and generations. Once per observed arm, flip one byte of a scratch reference and use the same comparator to check that the correct part is caught. A test additionally corrupts an actual fixture mirror byte and verifies the clean-skip divergence. | Suppress mismatches in the shared comparator. The runtime control reports missed and the fixture fails. |

These code paths can produce the historical symptoms. Run `000006` lacks the writer and fill ordering needed to attribute all 31 events to them. In particular, a clear post-read write-watch bit alone cannot distinguish a missed byte from a later asking that already reset the bit. Attribution of each logged divergence remains U_Lim. The exact CPU/GPU read instant remains SILENT in CP-A2. The fixes preserve the CPU-write-before-execution obligation and keep a later generation owed where the refresh has no stable observation.

A mutation run reached the intended assertions for five regressions. Its private-kernel fixture initially over-specified the write-watch bitmask. The corrected fixture then reached the intended assertion with retirement disabled. The logs are `check-logs/arch2-fix-mutations.log` and `check-logs/arch2-fix-private-mutation.log`. Source was restored after each run.

## Delivered settings and run witnesses

`rel045-dev2-check/cause-b1-rev/play-coolfox/my-settings-arch2-fix.txt` is CRLF and preserves the COPY baseline's settings with the ARCH-2 switches and watch/protection log targets added. The inherited unified-read block file is present.

| Launch setting | Default | Candidate |
|---|---:|---:|
| `VICTORY_ARCH2_PARTS` | 0 | 1 |
| `VICTORY_ARCH2_BATCH` | 0 | 1 |
| `VICTORY_ARCH2_VERFAST` | 0 | 1 |
| `VICTORY_ARCH2_COPYFAST` | 0 | 1 |
| `VICTORY_ARCH2_CANARY` | 0 when PARTS is off, 64 with PARTS on | 64 |
| `VICTORY_ARCH2_VERFAST_CHECK_EVERY` | 16 when the byte canary is on | 16 |
| `VICTORY_VIEW_GUARD` and `VICTORY_PAGE_PARTS` | 1 | 1 |

A refresh still needs multiple shared blocks, or multiple VERFAST misses when VERFAST is enabled. Both branches admit these requests with the byte canary on. COPYFAST needs PARTS and VERFAST as well as its own switch. Run `095806` observed 22,777 carried snapshots with the four switches on and the canary off, on the older branch. The candidate fixture exercises both BATCH arms under the byte canary.

For the rig check, record batches and blocks above zero, positive lock-free consumes and carried snapshots, positive judged counts for both BATCH arms, and both `ARCH2 batch byte control ... CAUGHT` lines. Require zero divergent parts and a positive VERFAST judged count with zero stale hits. Read the general legacy and shared byte result too. A pending control or zero judged count leaves that arm unexercised. The canary-enabled run is for correctness. Frame time requires a separate matched-draw COPY comparison. The reference is run `045200`, 30.2 ms/frame at 3,274 draws.
