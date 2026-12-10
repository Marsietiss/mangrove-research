# HANDOFF: session 8, 2026-11-27 ~21:20 (user restarting the PC)

Rules: work\CLAUDE.md plus memory. Log: WORKBOARD.md lines from 15:30. Run DB: tools-victory\rundb.py (RUNDB.md); its ingest skips samples for runs it already knows (bug, Codex task 5).

## Pushed
- rtx5080/mod8 = 32cc61eb: water fix [trustno1 #45](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/45), static-sampler order FX #1461, E2 (launch-only, off).
- rtx5080/mod11 = c824bd8f (latest):
  - It is mod10 plus: every layer root signature goes through the kept sampler order, and the library carries a samplers-v2 mark (cache-mod8's library was dropped once and rebuilt).
  - Also an allocation-class diagnostic and [trustno1 #88](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/88) (RT crash fix, only with the builder).
  - mod10 = mod9 + mod menu (Codex's, committed as branch modmenu c88f168a) + live switches refresh_lockless / refresh_batch / skip_view_ask (all neutral).
  - mod9 = mod8 + #72 (indirect budget 2^30, costs ~4-5 ms GPU wait, about -1 fps) + #474 + #58.
- Launcher: play-coolfox\Play-mod11.cmd (Series S `s`, cache-mod8, E2 off).

## Verified today
- Staircase/banding: root cause is static-sampler numbering on library reload. Fixed by #1461 plus routing all root signatures and the library mark. mod11 had no staircase on both the first (rebuilt) and the warm-reload launch.
- Water: turquoise / rectangles / night haze fixed by #45. Use water_scatter=title (the default); null darkens land.
- Missing face/skin = cold-start bake; warm before playing (Warm-*.cmd), never cold play launches.
- RT (Play-mod9rt / Play-mod10rt, cache-mod9rt warmed with the builder on) gives real bounce lighting at ~9 fps vs ~18. The extra cost is ~34 MB/frame of fetch from title buffers bound to builder dispatches. GPU-only skipping needs a read guard (not built).

## Open, top first
1. **mod11 warm launch 2 ran GPU-bound:** gpu_wait 38-43 ms vs 10-16, GPU 99% at only ~96 W (memory stall), 4.5 GB shared, card ~15/16 GB. The first mod11 launch was fast. Next: relaunch after the PC restart. Fast again = VRAM placement variance (fix VRAM pressure). Slow again on the library = the library path costs GPU, so investigate (compare with the library moved aside; user OK needed).
2. fps ~18-19 at 5-9k draws, target 25 (needs -13-16 ms). Levers: card hash/compare batching (HANDOFF-copyback-leads.md section 3), SSE changed_runs, VRAM breakdown, the ~6.3k empty refreshes/frame. The allocation-attribute lead is modest (only ~12 of 51 MB fetch is WC; no GPU-only class).
3. Rejected: #279 GPU sync, #295 batch_retire (harmful), #286/#284/#59/#294 (neutral), TEXTURE_POOL=0, INPLACE=1, E2 (CPU -3 ms / GPU +5 ms).
4. Codex: work\CODEX-NEXT.md (its own quota). External tester relays: Downloads\REPLY-copyback-leads.md, Downloads\RELAY-alloc-attributes.md.

## Cost
User's wallet is the brake. Frugal tokens, Sonnet for analysis agents, fresh small agents (never resume big ones), few screenshots.
