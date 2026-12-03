# HANDOFF: session 6, 2026-11-27 ~09:50

Rules: work\CLAUDE.md + memory. Log: WORKBOARD.md lines from 07:00.

## Ships
- rtx5080/mod4 = 44568372 (07:22): mem10 + mod1-4 + fedad73b staircase fix + perf3.
- rtx5080/mod5 = 2ae6ca9c (09:0x; user: "looks alright"): mod5e = mod4 + cascade_alpha live skip + menu/port step fix + MCP log fix + DUMP_BUFFERS + perf4 diag + perf5 GUARD_LOCK_PROFILE (off) + merge5 picks (FX #1427/#1429/#1431, Tay #166, AVZ #431 VOP1 rekey, Peppa #20 MERGE_SUBMISSIONS off, DG #58+#64 AMBIENT_MARCH off, DG #54/#60 warm) + perf6 GUARD_SPIN (on: lock wait 70->49 ms, prep -3.7 ms).

## Built, not pushed
mod5f = victory-mod5a @bfbb34ba = mod5 + perfreg 24e89295 (count_under_others only when waited/counted, about -1 ms prep) + cache1 ee512637 (the library save now runs on a timer, saves after big batches, and doesn't start its clock on an empty check). Exe play-coolfox\victory-mod5f-capture.exe F703E9A8, tests 114 ok, Play-mod5f.cmd (cache-mod5d, whole at 210 MB). Its unattended check (094513) died 75 s in while Claude Code's low-memory reaper killed the wrapper, so mod5f has never been seen in-world. User: play it first, then push rtx5080/mod5 = bfbb34ba.

## Findings
- Staircase: fedad73b + a cold cache. The dark "cubes" around characters were a 1st-launch transient (pipelines made live), so judge visuals from the 2nd launch after a cold rebuild.
- "perf worse" = in-game evening (22-30 submissions/frame vs ~17 by day), not the build. Spawn bisect: mem10 18.0 fps / mod1 20.4 / mod4 19.8 / mod5e 20.6.
- Stretch: LATE_WAIT_LISTS 512 + REFRESH_WAITS_WRITERS=1 = no stretch, but the wait is a full drain (no gain). The only fast route is a card-side refresh from the holder copy, which is still only a proposal.
- Evening lever: card-steps planning 9-11 ms at 30 submissions/frame. About 6 ms is constant_slot -> 2 driver descriptor calls x ~7.8k fills. Next step is a counter of identical rewrites.
- NVIDIA DXCache = 80.7 GB and is keyed by exe name. The warm exe name != the run exe name, so the warm probably doesn't feed the driver cache. Scout 0111 says reusing one run-exe path gives the BAD state 13/14. User's call.

## Open
- Swamp water black with 16-px steps: first try reflection_miss title / grey:0.3 live. The STANDIN on merge5-standin @ccd18daa is untested (rekeys).
- Bright glow squares at dusk (not f133e35e).
- "exposure does not drop" (deck, 13:40): no data yet.
- C: about 21 GB. RAM pressure: the game takes 18-28 GB of 31.6.
