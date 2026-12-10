# Handoff 11 (2026-11-29, about 18:30)

Read this first, then CLAUDE.md, HOW-MAIN-WORKS.md, the last 40 lines of WORKBOARD.md. Memory has the user's standing rules (lean testing, no Fable, opus for deep work + GDKX mining, delete/start/stop at will, PRs merge only with the user's OK, shared notes in Google Docs).

## Builds
| line | where | state |
|---|---|---|
| Mangrove v0.2.0-dev.22 | release, branch dev/0.2.0-dev.22 (067c350) | = private dev.21 + low-RAM shedding (b3244aa09, 3b45cfdf0). For the AMD 16 GB tester. |
| 0.2.0-dev.21 | Chezzuss rtx5080/0.2.0-dev.21; worktree build-0.2.0-dev.21 | conformance fixes, camera lock, COPY_DEST_KEEP (shirt fix, ON), #2072. 47.35 ms @7.0k. User launcher: play-coolfox\Play-0.2.0-dev.21-best.cmd |
| exp/lowram-21 | Chezzuss rtx5080/0.2.0-dev.21-lowram (3b45cfdf0) | shedding without vanishing; sim run OK (no transparency in 3 captures) |

## Ready to run next (built, not run)
- **UMA stage 0b + 1** (exp/uma-1 462393820; exe play-coolfox\mangrove-exp-uma1.exe; launcher Play-exp-uma1.cmd with VICTORY_CARD_BAR=1). Plan in UMA-1.md sec. 6: heavy spot (-2058.00,-5257.83,5.99); check uma_bar_copies >= 2; set_switch uma_census 1 for ~60 s (3+ 'UMA census per frame' lines, target victory_gpu::host::uma; read gate C pass/FAIL + uma_N_cover_pct); then card_bar 0/1/0/1. Gate C passing (title reads < 8 KB/frame on the 174 MB and 50 MB heaps, no aliasing) unlocks Option C (heaps live in GPU_UPLOAD at title addresses, est. -7..-11 ms).

## Agents that were running at the restart (their partial commits stay in their worktrees)
- exp/refused-pipelines (worktree build-exp-refused): why 6 compute pipelines are refused (5x E_INVALIDARG, 1 OOM); REFUSED-1.md if written. Restart a fresh opus agent if unfinished.
- exp/conformance-2 (worktree build-exp-conform2): fixing the 13 listed GDKX mismatches (CONFORMANCE-1.md). Restart a fresh opus agent if unfinished.

## Measured today (keep)
- Critical path (CRITPATH-1.md): lane thread (~29 ms on path, ~37 busy) and GPU (~20 ms) in series; the title waits in Present. Neutral/closed: prep_front, prep_wait 1/2/3, guard-lock split, frame-ahead/SUBMIT_FRAMES=2, frame-origin (title period=3, we are within contract), windows BAR, THIN_THREADS 12, attr_skip (unsafe), texback_same (flashes).
- Cold cache: demand-first -33%, throughput set a further -71% drops (A-B-B-A).
- Dropped draws ~80/frame = ray-tracing builder stages (RT off on purpose) + 1 refused compute.

## Monitors / cron to restart
- scout-applied Monitor; git watch (upstream merges, Mangrove issues/PRs/comments/reviews, Chezzuss PRs/comments, fever308/Mangrove commits); scout cron every 30 min at :07/:37 with the census fork list (see the WORKBOARD 15:40 line and the cron prompt in this conversation's last version: forks Xeltax/VIcky, wzzeus, VibecodedCor, 101Leafy/victory-leafy full-build, Hjgyhfyh, Amar-D3V, gurvancampion, Kemerd/Broadside-RT, Fayberr + the older 9; PR authors ArturoWolff, Ondra97, superhero-520, birdneststream, 101Leafy).

## Shared notes
- User wants a GOOGLE DOC (not a claude.ai artifact). Draft exported to Downloads\Mangrove-dev-notes.docx. After the restart check /mcp for Google Drive; if connected, ask for the doc link and keep it updated.
- [Mangrove PR #5](https://github.com/Marsietiss/Mangrove/pull/5) (fever308): asked to split; test on exp branch with REFRESH_FROM_WRITERS=1 before merging.
