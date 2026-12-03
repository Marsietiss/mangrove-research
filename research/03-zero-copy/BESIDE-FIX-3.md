# BESIDE-FIX-3: max/beside-fix2 (worktree build-beside2), answers BESIDE-FIX-REVIEW-2 (2026-12-01)

Base 331d99f79 (max/beside-fix). Commits: 7ae440c17 (tests + hooks, fail on base), 30baf0595 (fixes). Defaults stay off (VICTORY_STORE_BESIDE / VICTORY_COPY_BESIDE). No exe, no game, no card run.
Read: PROJECT.md (not Now), CLAUDE.md, AGENTS.md, CONDUCTOR.md, WORKBOARD tail, BESIDE-FIX-REVIEW-2.md, STORE-BESIDE-REVIEW-1.md (head). Sources: code graph `graphify explain ...::put_beside` / `::guard` (pre-fix snapshot; callers store, in_pieces; lines re-read in worktree; `published` ambiguous, read by hand); notes graph query (STORE_BESIDE same-value): only ZEROCOPY notes, no verdict; kit graph query (write watch, CPU store before GPU submission): only XMem write-watch pages, nothing new for the store-visibility rule (CP-A25 stands); Exa search for the memory-order fact (cppreference/N2300): release RMW synchronizes with an acquire read of it or a later RMW value; x86-TSO does not reorder load-load.

## Changes (watch.rs, titlewrite.rs, shadow.rs visibility only)
1. P1-D: `in_flight` / `in_flight_word` are loaded BEFORE the BESIDE (and PUBLISHED) bits in `published`, the `guard` shortcut and the per-word look. Why right: put order is raise, bytes, BESIDE claim, PUBLISHED clear, lower (all SeqCst RMW). An asker that saw the bytes has the raise behind it; reading the count first it finds it up (answers written) or down; down means it read a lower that comes after the claim and clear in the put's order, and the later bit loads see them. On x86 loads are not reordered with loads and RMWs are full fences, so program order is what other threads see. On weaker memory the count load (acquire) reading the lower (release RMW) carries it, as in cppreference's release-acquire rule.
2. P2-E: the count is lowered after `told_beside` (still before return; the tell takes no permit), so a second put that sets no new bit cannot let an asking say "nothing written" before the first put's tell.
3. Same-value refused store: the weight-1 put is not repeated as a weight-8 put (was counted twice: Busy/Low/Full, and a put that did nothing was told twice).
4. Test hooks (cfg(test), thread-local): `between_loads`, `before_tell`.

## Tests (fail first on 331d99f79 + hooks; log W\beside2-mustfail-before.log)
- published_sees_a_put_that_finishes_between_its_two_loads: FAIL before ("told nothing written ..."), pass after.
- guard_shortcut_sees_a_put_that_finishes_between_its_two_loads: FAIL before (told []), pass.
- guard_per_word_sees_a_put_that_finishes_between_its_two_loads: FAIL before, pass.
- a_block_stays_in_flight_until_its_tell_is_made: FAIL before (asking before the tell said true = nothing written), pass.
- a_refused_same_value_store_is_counted_once: FAIL on the old titlewrite.rs (left 2, right 1), pass.
- a_same_value_store_reaches_a_card_that_is_ahead_under_the_real_wc_no_back_flag (the gap): real `Shadow::wc_upstream_keeps` (WC_NO_BACK=2, region write-combined, flag wcnb_up set, keep_stores off), `watch::nothing_new` (journal route, as Shadow::nothing_new asks it), real update/take_dirty. Must-fail: with the same-value put replaced by a drop, this test and the older through_the_copy test both FAIL (nothing sent / nothing_new true); pass with the code. Not covered: Shadow::nothing_new itself needs a D3D12 device (the existing test using it is adapter-only); the keeps-stores limit stays pinned by the old test's third arm.

## Left as is (not simple)
- 64 loads per word under the guards' lock: bounding needs a list of in-flight blocks; only runs when a put is in flight; left.
- GetThreadPriority per store: priority can change per thread, a cache could go stale (a thread dropped below normal would be let in); "only when refused" does not apply; left, count it in the A/B (1-2 us a store, GUESS).
- Others of review 2 section 2 unchanged (same() read before the permit, counter leak on thread death, sparse bucket poisoning, SAME_RECORDS).

## Contract map
| Rule | Standing | Tests |
|---|---|---|
| WT-A1 (no wait in a store) | unchanged: tells wait on views/told-ranges (counted); the count now lives to after the tell, no lock | the_tell_of_a_store_times_its_wait_for_the_views_lock |
| WT-A9 (page at several addresses) | kept, P2-E closed | a_title_store_beside_a_guard_tells_the_texture_pass_at_every_view, a_block_stays_in_flight_until_its_tell_is_made |
| WT-A22 (DirectStorage by page number) | SILENT, untouched | none new |
| CP-A25 (stores before submit are in the submission) | kept; P1-D and P2-E closed | the three load-order tests, the tell test |
| LD-A1 (copy-back loses nothing) | kept in copy-all / WC_NO_BACK=2 (now tested with the real flag and journal route); broken and pinned in keeps-stores modes | the real_wc_no_back_flag test, through_the_copy |

## Check
See WORKBOARD line (tools\check.py build-beside2 --base 4d97b1b0d); full log W\beside2-check.log.
- check line: - 18:52 CHECK build-beside2 30baf0595 vs base 4d97b1b0d: unified_back 6/0; keep_left 0/0; shadow 87/0; inplace 9/0; replan 1/0; lock 138/0; reuse 0/0; NO NEW FAILURES; log check-logs\20261201-184920-build-beside2.log
