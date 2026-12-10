# RT-CUBES-1 restart brief (Opus 5.5, architecture and difficult implementation). No game launch. No sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md, W\CONDUCTOR.md
(whole; end sections: PRIMARY OBJECTIVE, Revised research priorities), W\notes\process\RESTART-0830-COMMON.md.
You continue a predecessor that died on an account limit (2026-12-06 ~11:25 PC). NEVER restart from scratch. Its state:
- Note W\notes\current\RT-CUBES-1.md (16 KB: cause for today's default, route table, what CNF does that we lack + ordered steps, traversal
  order per family (condition C3), step S0 `VICTORY_RT_SITES=count`, what a run must look at, not verified). Read it whole first.
- Worktree W\build-rt-cubes, branch max/rt-cubes (from integration ca38679d9): UNCOMMITTED work: draw.rs, frame.rs, lib.rs, pipeline.rs
  modified; new crates\victory-gpu\src\rtsites.rs and rtsites\. Read the diff, finish what is half-done, run its own-module tests through
  the lock, COMMIT, and queue it on the merge train before starting anything new.
What the user decided (all 2026-12-06; verbatim texts in CONDUCTOR.md and W\notes\gpu\HOST-RT-1.md sec. 7a):
- The bug: block-shaped wrong light on the character = ray queries over structures that are not built in our default (confirmed by eye with
  bvh_no_hit=1, which leaves dark patches). "we run with no RT, but RT is the default, and cnf fixed it, we need that": target = the CNF
  route (title RT on, host structures, CNF's replaced programs; clone W\ref\cnf-20261205, GPL-3.0-or-later, credit "larp (CNF)" + author).
- Sign-offs S1-S3 approved for the EXPERIMENTAL implementation with conditions C1-C3 (sec. 7a); never default until proven; console RT path
  stays as reference and fallback.
- Native shader replacements are now "very high" priority on their own: NATIVE-RANK-1 (W\notes\current\NATIVE-RANK-1.md) measured ~21 of
  ~26 ms of card time in the title's translated programs; the heaviest, 1f1fbd86759b3da2 (a decal program, 2.18-2.29 ms/frame), has a CNF
  replacement (one of CNF's 21 non-RT ones). YOU own the ONE program-replacement mechanism for both uses (CNF's 64 trace programs for host
  RT, and hot non-RT programs): enable per program hash, independent of VICTORY_HOST_RT, per-frame line per hash (dispatches replaced /
  refused by reason / not offered, unaccounted 0), original translated program kept as the reference arm; first non-RT candidate 1f1fbd86,
  with an output compare on sampled frames (it writes shader-visible results: equality is checked, not assumed).
- HOST-RT-3 (worktree W\build-host-rt3; W\notes\gpu\HOST-RT-1.md sec. 5d when written) owns hostrt instance / TLAS input (P1-5), run order,
  compare mode and stage 4 host:<family>. Stay out of crates\victory-gpu\src\hostrt; meet at one seam; coordinate by WORKBOARD lines.
New facts from MAX's runs (helipad pose, exe ca38679d9): BVH_BUILDER=1 + HOST_RT=shadow died in the load on the title's hang watchdog
(run 20261206-110146); BVH_BUILDER=1 alone loaded and ran (run 20261206-111602) but at ~165-180 ms a frame (card busy only ~17 ms, title
ray-tracing dispatches 1.2-1.6 ms): the console builder path is a correctness reference, not playable. If your diagnosis can say why the
builder path costs ~150 ms of non-card time per frame, add it (it bounds what host RT must avoid).
Order now: (1) commit + queue S0; (2) the replacement table / loader (switch, default off, not enabled by any existing mode), 1f1fbd86 as
first wired program; (3) the next CNF step from your own ordered list that does not collide with HOST-RT-3. Hand back at each solid step
through the merge train (`python -I W\tools\merge_train.py add max/rt-cubes --owner RT-CUBES-1 --switch "..." --worktree W\build-rt-cubes`);
update your note; one line appended to W\WORKBOARD.md per step (not UTF-8: shell `>>` only). Cargo through the lock (it queues behind MAX's
run gates: batch builds). Final reply short: commits, switches, what a run must read, NOT verified.
