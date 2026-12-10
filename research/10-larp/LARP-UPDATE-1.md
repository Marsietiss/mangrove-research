# LARP-UPDATE-1: make perf/larp-update compile, test, build

Started 16:3x 12-10. Worktree W\larp-update, branch perf/larp-update, start head 490e554
(MAX: 55 upstream commits + merge fixes on c9f4408). Base for comparison: c9f4408 (W\larp-defer-lists).
No push, no game launch.

## Status
DONE 17:1x. Compiles, all four crates' tests pass with no new failure, exe built (below). Head aa663ba.
MAX's amendment done: all 36 listed PRs are in (33 were already, 3 added). Not pushed, game not launched.
For MAX to decide: five PRs merged upstream after the list (end of the amendment section).

## Fixes (one commit each)
| # | commit | what | why |
|---|---|---|---|
| 1 | c3d1921 | heapfeed.rs FEED_DIRECT test: the 7 missing `Feed` fields | compile error 1 |
| 2 | 5ca73f4 | settings.rs `env_values`: lists for our 9 extra Targets (from how `env()` parses them) | compile error 2 (merge of #5303) |
| 3 | f84ee50 | heapfeed.rs `Feed::queue`: with a mirror, #936's small-write buffer is skipped (+ test) | SILENT BUG of the merge: buffered writes never told the mirror; `LARP_HEAP_COALESCE=1` joins would have uploaded stale bytes. Default (no mirror) = upstream |
| 4 | b2704fa | mouse.rs: lean (`left_y`) live under the radial wheel with the gameplay camera (+ test) | conflict resolution of #5524 had moved it inside `!radial_wheel_active`; neither side did that |
| 5 | ef4b34f | draw.rs: `#[cfg(test)]` back on `picks_tests` | lost in the #4178 resolution (test code in the product build) |
| 6 | aa663ba | opt.rs: dead pass runs again after `LARP_LEGACY_MUL_PROVE` proves a guard (+ test) | #3758 made the final dead pass skippable; same class as MAX's 4db73e4 (WIDE). Switch default off |

The new tests of fixes 3, 4, 6 passed; they were NOT also run against the unfixed code (must-fail by
reading, not by a run). No other compile error appeared (the one of 16:57 was in my own new test).

Audit method: every cherry-pick's +/- lines compared with its upstream original; 6 of 55 differ
(#5122, #5524, #4178, #3772, #936, #3758), each read. #5122: a test moved from #4178's hunk, once in the tree.
#3772: only the RUNTIME_ONLY array length. None of the 55 touches our list/thin (deferred lists) files.

## MAX amendment 16:48: the 36 merged PRs of LARP-RQ-UPSTREAM-1.md sec 2
- Already on the branch from MAX's 55 cherry-picks (33): #936 (3a6c329, our `_SMALL` rename) #1078 #3062
  #3292 #3758 #3772 #3883 #4014 #4178 #4293 #4355 #4477 #4499 #4726 #4967 #5122 #5145 #5399 #5461 #5464
  #5466 #5469 #5470 #5473 #5484 #5488 #5497 #5499 #5504 #5507 #5538 #5556 #5557.
- Were missing, now picked, all clean (3): #1061 = d90e230 (tools/queue-report, its 3 python tests pass),
  #4362 = f44a9c1 (loader), #4659 = 18c61ef (loader).
- Left out: none of the 36.
- #4039 does NOT revert #3758 on upstream: PR #4039 is CLOSED, mergedAt null (gh, closed 12-08 20:37Z);
  upstream main 1a0ed80 has no revert of #3758/#3883 and its opt.rs still has simplify_cfg. The revert
  lived only in that unmerged 251-commit stack. "Follow upstream" therefore = KEEP #3758.
  Its shadow/ghosting report stays a thing for MAX's 30-frame picture check.
- Merged upstream after c9aa30a, not on the list, NOT picked (for MAX): #5561 (shadow CARDED publish
  order), #5559 (insertq native), #5567 (loader replay guard), #5572 (test only), #5573 (allocator affinity).

## Switches of ours: still working as before
Checked by code and unit tests, NOT in the game.
- All 297 `"LARP_*"` names in the base's .rs code are still in the branch (301: +4 from upstream:
  HEAP_COALESCE_SMALL, OPT_FENCE_WAIT, ROOT_CONSTANTS_FIRST, ROOT_DENY_UNUSED). Same number of lines naming
  HEAP_COALESCE, FEED_DIRECT, RT_COUNTS_VRAM, XLATE_LOADS, AMORTIZE, CACHE_KEY_STABLE, LEGACY_MUL_PROVE;
  35 = 35 `feature = "defer-lists"` sites.
- LARP_HEAP_COALESCE (mirror join, default off): fix 3. With it or FEED_DIRECT on, #936's buffer is not used.
- LARP_HEAP_COALESCE_SMALL (#936, default on): upstream behaviour when neither mirror switch is on.
- LARP_RT_COUNTS_VRAM (default on): rt::counts_route_tests passes. XLATE_LOADS=wide: its test passes.
  Runtime-only manifest list: memory_route_switches_are_runtime_only passes.
- LARP_DEFER_LISTS: gpu + hle tests and the exe built with the feature.

## Tests vs base
| crate | base c9f4408 passed/failed/ignored | here (aa663ba) passed/failed/ignored | new failures |
|---|---|---|---|
| larp-gpu (defer-lists) | 642 / 0 (from the brief) | 703 / 0 / 35 | none |
| larp-shader | 129 / 1 / 10 | 159 / 0 / 10 | none (base's one failure, rayquery ray_valid_clamps_negative_tmin..._on_gpu, passes here) |
| larp-hle (defer-lists) | 367 / 0 / 8 | 398 / 0 / 8 | none |
| larp-loader (extra: #4362/#4659 touch it) | 24 / 0 / 0 | 28 / 0 / 0 | none |

Logs: builds\larp-update\base-test.log, base-loader-test.log, test.log.

## Exe
W\builds\larp-update\larp-update.exe (21,227,520 bytes, built 17:12 from aa663ba,
`cargo build --release -p larp --features defer-lists`)
sha256 e68555407be28440ed04c858bb573fac1983c5bc21be3561245302a2e8e6dab3
Not launched. Its PDB is in W\builds\larp-update\target\release (target kept; base-target deleted).

## For MAX's A/B (new exe vs d8beaed3)
- Shader translator changed (#3758, #3883, others): expect shaders to be translated again on the first run;
  warm the cache before measuring.
- Picture check: #4039's (unmerged) playtest blamed #3758 / #3765 for shadow ghosting; #3758 is in this exe,
  so the 30-frame sheet should include shadows. If it shows: revert is f3d0609 + MAX's follow-ups 4db73e4,
  5343047 (not tried; aa663ba also touches the code around it).
- #936 is on by default (LARP_HEAP_COALESCE_SMALL=0 turns it off for a same-exe arm).

## Sources: what each answered
- graphify-larp (rc2 snapshot): Feed is at crates/larp-gpu/src/heapfeed.rs:218 in rc2 with coalesce tests around L1899-1947; env() in larp-core config.rs. Lines checked in the worktree.
- graphify-notes: pointed at notes/current/LARP-1.md and upstream sweep notes; nothing records an earlier attempt at this port.
- upstream (git on origin's commits, gh read-only): #5303 = the warning must list every value the variable
  takes (its test checks each choice is listed) -> fix 2; #936 = coalescer sits before the staging write,
  default on -> fix 3; #5524 on main sets lean outside the wheel gate -> fix 4; #4178 added picks_tests under
  cfg(test) -> fix 5; #3758 skips the final dead pass when a round ran it -> fix 6; gh: #4039 closed unmerged;
  upstream main = 1a0ed80.
- graphify-code / graphify-kit: (VIctory code / console contracts) not applicable: this is a merge repair of Larp code.
