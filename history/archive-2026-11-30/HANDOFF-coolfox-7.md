# HANDOFF: session 7, 2026-11-27 ~15:30

Rules: work\CLAUDE.md + memory. Log: WORKBOARD.md lines from 13:00.

## Ships
- rtx5080/mod6 = 402ea66c (mod6a: mod5f + MERGE6, 17 picks). Faster than mod5f (16.0 fps at 7.2k draws vs 13.2 at 5.6k). Play-mod6a.cmd, cache-mod5d. Shallow water black.

## Water: FIXED in mod6d, pushed rtx5080/mod6d = a9bf567e (user confirmed "water is fixed")
- mod6d = branch water1 a9bf567e (worktree victory-water1) = mod6 d71e6c71 ([Vice-Tay #208](https://github.com/TaynanGT/Vice-Tay/issues/208) paired lanes for 5dc3b259/6f225b64) + live switches water_inscatter / water_scatter.
- Exe: play-coolfox\victory-mod6d-capture.exe BE00EEDC. Launcher: Play-mod6d.cmd, which runs as victory-mod6b-run.exe on cache-mod6b. It now sets VICTORY_WATER_SCATTER=null.
- Live A/B in run 151649: water_scatter=title gives turquoise water with grey tiles; null gives natural blue-grey water with no tiles. The cause is the paired passes' in-scatter (CS_Transmission cad2edef s1+40). Their transmittance (s1+24) is fine.
- Next steps:
  - The user judges mod6d (also at dusk and in the shallows).
  - Then make null the code default and push as rtx5080/mod6 (or mod7).
  - Later, find out why the paired in-scatter output is wrong (the lane-pairing math in the in-scatter accumulation) to restore real in-scatter.
- Skipping the passes (sley-fork VICTORY_SKIP_PIPELINES) = mod6a's black shallows. Not a fix.

## Perf (open)
- CPU/prep-bound: prep 32-42 ms, the GPU about half idle.
- PERFBIG (victory-perfbig, branch perfbig off d71e6c71) died on the monthly spend limit at about 15:01. Finding: most scout levers are already in our tree under other names.
  - Remaining candidates: TABLED_ALL (FX #1414, with the 240-frame expiry), DIRTY_4K, CARD_HASH_WIDE, Peppa #18 SKIP_WC, PLACED_FORWARD/ALIAS_CAST, and the card-side refresh proposal.
- TEXTURE_POOL=0 is BAD: prep -4.8 ms but frames 100-125 ms vs 51-63 without (run 152144). Removed from all launchers. Judge by ms/frame, not prep.
- Evening lever: constant_slot, about 6 ms (2 descriptor calls x ~7.8k fills).
- Measure with MCP get_stats live A/B in one session, not across separate runs.

## Open
- Glow squares at dusk.
- "exposure does not drop".
- Tree flicker (VRAM).
- 02384a60 / 6b82bc7d refused (LDS); 7f61193d is a driver out-of-memory error.
- DXCache is 76 GB on C:, keyed per exe name.
