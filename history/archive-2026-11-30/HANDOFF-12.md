# Handoff 12 (2026-11-29, about 15:35 local)

Read this first, then CLAUDE.md, the last 30 lines of WORKBOARD.md. Memory holds the standing rules. New today: scouts are essential (30-min cron, never skipped); research = ONE normal agent, not a workflow; GDKX/frame-time agents implement their survivors on their own exp branch; I may post on any GitHub repo without asking (no merges without OK; never write "@<number>" on GitHub, it makes mentions); leaf AND power-line flicker are fixed by TAA.

## Builds
| line | where | state |
|---|---|---|
| **0.2.0-dev.23** (tested line) | Chezzuss rtx5080/0.2.0-dev.23 (0d542aa56, PUSHED); worktree build-0.2.0-dev.23; play-coolfox\Play-0.2.0-dev.23-best.cmd | dev.21 + gap-sweep picks: black shore fix (#996 + #1183 + Xeltax 456c9101), crash/OOM guards (#1624, ad3lre residency, [Vice-Tay #350](https://github.com/TaynanGT/Vice-Tay/issues/350)/#351, gurvan topology, upstream #3787 tile fill), D1/D2/D4, COPY_DEST_KEEP default on, banner + room/OOM lines. 47.8-48.0 ms @6.7k (flat vs dev.21). User: coast fixed. |
| exp/fill-on-card | worktree build-exp-fillcard, cfb629884 (dev.21 + [Mangrove #5](https://github.com/Marsietiss/Mangrove/pull/5)+#6), Play-exp-fillcard.cmd | fill_on_card + cap >32 = -5.8 ms matched (48.6 -> 42.8 @6.4k), but MESH STRETCH at any cap >32 (64/128/512), also with resend_split=1. Cap 32: clean but no gain. NOT shippable. |
| exp/lane-wake | worktree build-exp-lanewake (968624392 on dev.23), play-coolfox\mangrove-exp-lanewake.exe (325fe118), Play-exp-lanewake.cmd | BUILT, NOT RUN. Live switches: lane_wake_early 0/1/alt, barrier_test (diag), barrier_narrow 0/groups/all; 'barriers per frame' census line. A/B plan in WORKBOARD 15:30 / agent report: alt halves, read "lane's hand-off" + frame ms; census shares; barrier_test groups/syncs upper bound; barrier_narrow=groups only if census shows a no-wait share. |
| exp/uma-1 + batch23 | build-exp-uma1 | card_bar neutral; uma census still crashes (parked); the UMA base costs ~5 ms (365 MB in GPU_UPLOAD at launch) -> don't base on it. |

## Stretch (DONE building, NOT RUN): exp/stretch-cap 802811a17, worktree build-exp-stretchcap, exe play-coolfox\mangrove-exp-stretchcap.exe (694dc928), Play-exp-stretchcap.cmd. Write-up STRETCH-CAP.md.
- Findings: refresh_waits_writers is a no-op for planned refreshes in refresh_from_writers 1/2 (card plan returned first) -> our 'even with RWW=1' never tested the wait. mod42's 'mostly fixed' was MODE 2; today's runs were mode 1 (recipe not applied whole). resend_cut try_lock skips the split when busy. CPU reads wait only on LAZY_NARROW set.
- Counter: stretch_check (launcher 1): grep 'stretch check per frame' -> STALE x KB (exact stretch-class bytes; plain/mark resend/dropped mark), plans at send MOVED/TITLE WROTE, DROPPED marks, cut LOCK MISSED, NARROW let through.
- Fix switch: stretch_fix 0|1|2 (live, default 0).
- RUN (user's eye at stretch spot, ~40 s per phase, 2 frame lines each; first set card_fill_copy 1, fill_copy_lean 1, fill_on_card 1, resend_split 1): 1) cap 32 (floor) 2) cap 64 (which counter jumps) 3) cap 64 + refresh_from_writers 2 (mod42 whole) 4) cap 64, mode 1, stretch_fix 1 (2 if NARROW jumped) 5) only if 3+4 stretch: refresh_from_writers 0 + refresh_waits_writers 1. Stop at the first clean cap-64 phase with STALE at the phase-1 floor; then restore cap 32, stretch_fix 0, mode 1.
- Disk check was running: C: ~19 GB free (< 20 GB rule) -> free space before the next run (old bvh-runs capture folders; look before deleting).

## Next runs (one game at a time)
1. Lane-wake A/B (above) + stack MERGE_SUBMISSIONS=1 / HEAP_TICKET=1 (GDKX-FRAMETIME-2 #1/#3: env-only, launch-time; judge shirt/face for HEAP_TICKET) as a second launch of the same exe.
2. Stretch counter run when the stretch agent's exe lands: stretch spot, cap 32 vs 64, counters + user's eye.

## Spots (HOW-WE-MEASURE.md)
- Heavy: (-2058.00, -5257.83, 5.99), heading 0. Spawn is in/near a pickup: F toggles the car; check get_position after teleport (teleport fails while seated). Old screenshot tool can capture the desktop if the game isn't focused.
- Shore: (-2023.96, -5120.31, 2.02). Stretch: (-2029.14, -5326.99, 5.98), facing the 'Marbles' shop front.

## External
- [Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7) (fever308, #5+#6 on dev.22, switches default 0): we posted 5080 numbers + stretch at >32 + coords. fever: their 4090 queue fills the same (my CPU-bound guess refuted); they'll look at our spot. Don't merge without the user.
- Google Doc 'VIctory forks: shared findings and research log' https://docs.google.com/document/d/1D_3mN5zYL-mVUiGiatuMWA9ywuFjspBAgv0g_ToK6io/edit — covers all forks; keep updated (not yet: fill_on_card result, resend_split, stretch spot, dev.23 coast fix). Doc-watch cron + work\doc-watch.txt baseline.
- Scout picks waiting: upstream #3835 (FFX jitter divide-by-zero, FFX path only), HUMAN 141c6a18 bake starvation (opt-in A/B), gap-sweep TEST-FIRST list (scout-applied\2026-11-29_1334_gap-sweep.md §2), B1 BCPack (offline check with the kit's BCPack.dll; the user: GDKX kit files can be run), D3 shader lowering (needs full victory-shader suite in a gap).

## Monitors / crons to restart
- scout-applied Monitor; git watch Monitor (skip own login Marsietiss); scout cron :07/:37 (ONE sonnet agent, census fork list in scout-applied\2026-11-29_1246_fork-census.md, never skip); doc-watch cron :22/:52 (inline, Drive list_file_revisions vs doc-watch.txt).
