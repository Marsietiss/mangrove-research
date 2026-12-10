# MERGE-TESTFIX-1 (Sonnet, routine implementation)

Worktree build-playable, branch play/stack-merged, from cfa65c215. check vs base 58d80ff6e had 3 NEW failures. Sources: code graph/read of the named ranges, git history; kit and Exa not needed (host-only test hygiene).

## 1. group "reuse" did not compile (fixed, 8c21395c4)
- Cause (CODE): the research line gave `shadow::register` a 4th argument `allow_uav` (shadow.rs:12084, "the resource has ALLOW_UNORDERED_ACCESS"). The release line's two test fixtures (descriptor/host/photo_book.rs:129 SyntheticMirror, native_object_binding.rs:80) still passed three.
- Change: both pass `false`. They register a plain CPU `Vec<u8>` as a 64 KiB buffer no shader writes, like every other test caller (card_steps, upcheck, upload pass false). `false` equals the old three-argument meaning, so no behaviour change.
- Same compile error also kept the `shadow` and `firstread` groups (feature diagnostics) from running on the branch; they compile now.

## 2. every_victory_variable_read_is_declared (fixed, 06e28aa15)
- Cause (CODE): 16 research-line reads had no `launch_var!`. Each is now declared beside its read, default and text from the read site; no read or default changed. Defaults: AB_MIN_DRAWS 0, ARCH2_BATCH/PARTS/VERFAST/COPYFAST/EPOCH_DIFF/LOCK_SITES 0, VERFAST_CHECK_EVERY 16, K 2, CANARY 64 (0 = off), TRACE_BLOCK unset, COOLDOWN_MS 32, MAX_STRIKES 6, GUARD_SHARDED 0, LOCK_TRIM 0.
- VICTORY_BUILD_DIRTY is a compile-time `env!` set by apps/victory/build.rs, not a launch variable. Declared (text says build-time only) rather than put on docs/switches-unregistered.txt, whose cap MOST_UNREGISTERED may only shrink. If the owner prefers the list (like BUILD_COMMIT / BUILD_BRANCH), move it and raise nothing: it is one line either way.
- every_declaration_is_in_the_index also passes (switches:: 20/0).

## 3. watch::arch2_tests::round2::arch2_round2_canary_does_not_judge_open_or_unconsumed_parts
VERDICT: NOT a merge regression. It fails on 58d80ff6e itself. Test left as is (not weakened); stale w.r.t. a deliberate research-line change.
- Evidence MEASURED: built 58d80ff6e (check-logs/base export) and ran it: the test alone fails; `watch::arch2_tests` fails; `watch::` single-threaded: 221 passed, 1 failed (this test). Same assertion line (arch2_round2_tests.rs:232). On the merged tree: unjudged=1, samples=0, diverge=0 (debug print, reverted).
- Why "NEW" appeared: CHECK ARTIFACT. check-logs/cache held a base result for group `lock` = "<group did not run to a test result>" (rc 101, a failed base build at that time), so no failing name matched and the test counted as NEW. Group `arch2` on the same base ran and listed it as known. I removed the 12 stale base cache entries that were "did not run" (cache is derived data; they are re-made on demand). Suggestion for tools/check.py: do not cache a base result that is "did not run".
- Cause of the failure (CODE + history): commits 047a7f0b3 / 9db957dc7 (2026-12-05, "Observe ARCH-2 batch path in byte canary") changed `Shadow::arch2_backing_canary` from the block's whole span (`from = base.max(span.0)`, `to = ...span.1`) to the exercised view range `(from, to)` of the ask. The test (written 12-03 in f46c3199f, ported in cc20e8f2f) asks `update(rig.two, KERNEL_PAGE)` (one 4 KiB part) with part 0 and part 1 open, and expects unjudged >= 2 and samples > 0 (the old whole-block scope: parts 0,1 open = 2 unjudged, 14 clean parts judged). With the ranged scope the ask names only part 0, which is open: unjudged 1, nothing judged. The test was never updated. arch2.rs and the canary function are unchanged by the merge (git diff 58d80ff6e..HEAD touches neither); shadow.rs/watch.rs merge hunks (photo_bulk, cullcount, askfast, ask_flush, map_decouple default) do not touch the canary scope.
- Not decided here: whether the ranged scope is the intended design (it is what 047a7f0b3 states: "whether any part of the exercised view range was judged") or lost coverage the canary should keep (parts outside the ask no longer get an unjudged/judged answer; a canary that should catch a stale part outside the ask would not). That is the ARCH-2 owner's call. A minimal test edit that keeps the "open parts are not judged, clean current parts are" intent under the ranged scope is `copy.update(rig.two, BLOCK)` (unjudged 2: parts 0,1 open; samples > 0), but that drops the "unconsumed part" case, so I did not apply it.
- Label: I_Lim/U_Lim territory, nothing hardware.

## Left
- Test 3 stays failing on both 58d80ff6e and the merge (known, not new). Owner decision above.
- check.py caching of non-results (suggestion).

## Hand-back (merge train rule, MAX 12-06)
- Both commits (8c21395c4 register fix, 06e28aa15 declarations) are already ancestors of `integration` (git branch --contains lists it), so nothing was queued on the merge train.
- Verified myself (through the lock): lib test build compiles (item 1); `switches::` 20 passed incl. every_victory_variable_read_is_declared and every_declaration_is_in_the_index (item 2); item 3 shown failing on 58d80ff6e too.
- NOT verified: the full `check.py build-playable --base 58d80ff6e` after the fixes. It queued behind measured runs for ~1.5 h and was stopped on the new hand-back rule, so no final check line exists. The `reuse`, `shadow` and `firstread` groups compile now but were not run to a result by me.
- Cache note: I removed 12 stale "<group did not run>" base cache entries for 58d80ff6ed21 in check-logs/cache (derived data).
