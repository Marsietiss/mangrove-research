# Handoff 10 (2026-11-29, about 06:50)

Read this first, then CLAUDE.md, HOW-MAIN-WORKS.md and the last 40 lines of WORKBOARD.md.

## Builds (exes in play-coolfox\, launchers beside them, all Series S: pass ["s"])
| build | state |
|---|---|
| 0.2.0-dev.12 | #1299 port: VICTORY_RENDERER_TEMPORAL=1 = title TAA (renderer 6) instead of FidelityFX (renderer 7). User: NO leaf flicker with it. |
| 0.2.0-dev.15 | + sample-mask reset on graphics bind, 32-bit allocate_upload, #1831 idea, DirectStorage CreateQueue1 option/EnqueueSetEvent/Query1 (headers checked). ~2 ms faster than dev.12. |
| 0.2.0-dev.16 | + live switches settle_unlocked (#1802), send_free_first (#1728), texback_same (#1714): neutral / neutral / ~-0.5 ms. PUBLIC RELEASE Mangrove v0.2.0-dev.16 (TAA on in launchers). |
| **0.2.0-dev.17** | + copy-back split by memory class, live attr_skip (1 GPU-RO, 2 +WC, 3 verify), XMem working set 0x78, queue table 40, Wait32/ResourceBarrier/XG widths, ClearUAV (+thin 297a99a77), SetOptionX. **attr_skip=2: -3.4 ms at the heavy spot** (copy-back 12 -> 7 ms); verify shows GPU bytes differ (expected); user saw no stale data; CPU-read safety NOT proven. ClearUAV did NOT fix leaf flicker. |
| exp/deserialize (worktree build-0.2.0-deser) | diag 'deserialize overlap' line (do the 16-32k failed Deserialize*PipelineStateX calls fall back?) + VICTORY_DESERIALIZE_COMPUTE=1 (untested). Launcher Play-exp-deser.cmd. Run ~1 min in game, grep the line. |

**User test build: play-coolfox\Play-0.2.0-dev.17-best.cmd** = dev.17 + TAA + attr_skip=2 + texback_same=1 + CACHE_CORES off.

## Measuring
- Heavy fixed spot (user-picked): (-2058.00, -5257.83, 5.99), 6-8k draws. Time 12.
- Idle cinematic camera ends only when the PLAYER moves: scripts hold W 1.5 s then re-teleport (scratchpad sample.py / liveab.py / attrab.py; rewrite if scratchpad is gone). J/L are unbound (native mouse camera).
- Not capped: FRAME_UNCAP=max. Compare at matched draws (~1-1.5 ms per 1k draws).
- Frame pacing (PACE-1.md): submit thread serial chain; card ~50% busy. Biggest lever = copy-back.

## Open, in order
1. attr_skip safety: an agent is extending probe.rs (VICTORY_READER_PROBE_CLASS) on dev.17 to count title CPU reads of WC/GPU-RO memory never written by the title. Run it; reads = 0 over a session -> attr_skip=2 default on.
2. deserialize overlap run (above). If the title does not fall back -> serve compute (switch exists), then graphics (bigger).
3. GDKX-MINE-4.md (agent running): per-draw CPU cost via console descriptor semantics, 16 GB over-commit, FidelityFX leaf hypotheses.
4. Upstream merged shader fixes to port as their own run: #1891 (s_min/s_max SCC), #1860 (quad broadcast in divergent pixels).
5. DLSS broken: 0 upscales ('presentCommon() was not observed', getOptimalSettings 0x0). Streamline SDK at C:\dev\sdk\streamline-sdk-v2.14.16.
6. Public: Mangrove main README has progress + frames table (direct pushes to main allowed). UNDER_OTHERS_COUNT=1 still in public launchers (user to decide).

## GDKX
Headers in %USERPROFILE%\Downloads\gdkx-headers\; more files per member from archive.org (see memory gdk-headers-reference). Reference only, never into code. Findings: GDKX-MINE-1..3.md.

## Late addition (06:55)
Read probe READY: commit ae68a3d5c on dev/0.2.0-dev.17 (built + unit-tested, not run; rebuild the exe from dev.17 first). Run with VICTORY_READER_PROBE_CLASS=wc,gpu_ro and add victory_gpu::probe=info to VICTORY_LOG; needs VICTORY_ALLOC_CLASS not 0 and VICTORY_LAZY_LAND unset. Read get_stats attr_skip_cpu_reads / _total / _written_total plus the 10 s summary line (pages armed = coverage). Watch for failed title file or network calls. Scheduled scout: nothing new to port.

## Overnight update (09:55)
- **Newest line: 0.2.0-dev.20** (e85c87307, pushed Chezzuss rtx5080/0.2.0-dev.20) = dev.18 + #1891 + #1860 shader fixes + pso_demand_first + pso-throughput switches. User build: play-coolfox\Play-0.2.0-dev.20-best.cmd (TAA, demand-first, 8 extra demand workers, boost, most-blocking first, dedupe). texback_same and attr_skip OFF everywhere.
- Cold-cache ABBA: demand_first -33% dropped draws; throughput set a further -71% vs neighbouring A (request wait p50 ~0.4-1.7 s vs 1.5-5 s). No frame-time cost.
- CLOSED: attr_skip (title writes those blocks; unsafe), deserialize (title falls back), #1969 (not in our code), texback_same (white/black flashes). UNRESOLVED: CACHE_CORES (a sample was contaminated by an agent's cargo).
- Running: Fable frame-scope prepare stage 0+1 (exp/frame-prep; REWRITE-PLAN-1.md, -15..-20 ms target); exp/lowram (TITLE_LIMIT_SCALE for 16 GB PCs).
- Disk ~23 GB: delete cache-psoq-*/cache-psothru-* after cold runs.

## Stop at usage limit (13:30)
- Best user build: play-coolfox\Play-0.2.0-dev.20-best.cmd (exe replaced with a forced-fresh build at 12:45). Public: Mangrove v0.2.0-dev.20 release + README on main.
- Key finding (CRITPATH-1.md): the lane thread (29 ms) and the card (20 ms) run IN SERIES; the title waits ~33 ms in Present for us. Biggest lever = let the title run a frame ahead (lane || card, ~30 ms). The Fable agent for this (exp/frame-ahead, FRAME-AHEAD-1.md) was STOPPED mid-work: check what exists, then restart it with a fresh agent.
- Neutral/closed today: prep_front (stage 1), prep_wait (stage 2a; mode 2 maybe -1.5 ms, unchecked picture), THIN_THREADS=12 + GUARD_REST=17000, TITLE_LIMIT (16 GB), attr_skip, texback_same, #1988 (presents cost 0.5 ms here).
- Open local fixes from CRITPATH-1: range-exact refresh in cap waits, guards' lock out of fan-outs (VICTORY_GUARD_LOCK_PROFILE=1 to measure).
- Blocked deletion for the user: C:\victory-mod41-target, C:\victory-mod44-target.
