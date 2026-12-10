# ONE-OWNER-REVIEW-1: independent review of P1 (UPLOADED), P3 (LARP_PIECES_STEPS), P5/P7 (FINALS_PARTLY, COPY_MAPPED_DIRECT) (Opus 5.5, acct 5 then acct 2 resume, 2026-12-07 23:38-23:5x)

Resume (acct 2, 23:46-23:5x): run 1 died on an account limit after writing the sections below. Added: the F4 test result, a review of MAX's heap merge eff261f33 / integration ce3501522, and the combined state 4e48d3aad..ce3501522. Verdicts unchanged.

Read only (no edit to any branch). No game launched.
Read: each commit's own diff (a857494b5 parent 7b464d7fa, so `diff 4e48d3aad a857494b5` shows STRETCH-PIECES-1 as reverted. That is a base effect, not the commit. Integration c94e278bc kept STRETCH: `alias_over` / `ALIASED_NOW` are present at 082870830), c85288b4d, b60b636aa+c373d6809; integration 082870830 for the merged state; ONE-OWNER-HEAP-1 / -TEX-1 hunks only where they meet these. MAX's later 23:4x merge (ce3501522, Shadow::refresh conflict: pieces no-step check, then heap no-step check) was read from the board only.
Labels: CODE (file:line at 082870830), MEASURED (run line), TEST (my scratch test), GUESS.
Sources: graphify-code (query on larp_census / copy_mapped: the snapshot predates these files, so I read the commits). graphify-notes: not needed, because the branch notes were named. Kit: not opened (no title-visible change; contract ids from the branch notes). Exa: not used (no driver question).

## Verdicts
| switch | verdict | why |
|---|---|---|
| VICTORY_UPLOADED=1 (P1) | **RUN WITH CHANGES** (one line), or RUN as an experiment if MAX accepts F1 | F1 (P1-latent): the class's busy check omits the copy's card-ahead marks, which the pager and the old pre-checks honour. F2/F3 are P2. |
| VICTORY_LARP_PIECES_STEPS=1 (P3) | **RUN** | I found no stale or lost byte. The off path is the old path plus one sharded counter add per slot read. |
| VICTORY_FINALS_PARTLY=1 (P5) | **RUN for this launch, fix before any default** | F4 (P1, proven by TEST): the window route trusts fill-class final ranges that finals refuses with FINALS_FILLS=0 (the profile). MEASURED at 225452: vertex fills 0.0/frame, so this scene does not reach it. The run must show `vertex fills 0.0` in the finals line, or the arm is suspect. |
| VICTORY_COPY_MAPPED_DIRECT=1 (P7) | **RUN** | It removes census counters only (larp_census::asked is counting, no decision reads C1). The loss is declared in the line ("O17r/O17w read 0 now: NOT OBSERVED"). |

## (a) Switch off: byte-identical?
- P1: yes. Every seam is `on()`/`live()` (a OnceLock load) or `ANY.load` first: update_inner, nothing_new, copy_snap, asked_ahead_at (only after asked_ahead() is true), wcheap created/locked/unlocking/released, copyengine ours_writing_as, watch kernel_will_write / kernel_writing / remap / unmap. No behaviour change.
- P3: behaviour identical. Extra cost with LARP_PIECES on and steps=0: `Shadow::refresh` -> `larp_slot_read` -> `slot_read_route()` adds one sharded counter per slot read (~21k/frame, per-thread-group cache line, negligible). `answer_on` reads `LARP_PIECES_STEPS.now_text()` per ask (a live-switch load). With LARP_PIECES off: one field load (`self.larp`).
- P5/P7: yes. `window_on()` / `window_unasked()` / `cm_begin` / `cm_census_skip` are one cfg() OnceLock load. asked_ahead() gained one load ahead of the watched test.

## (b) Concrete sequences tried, ON
### F1 (P1-latent, UPLOADED): card-ahead copies are not "busy"
CODE: `uploaded_busy` (shadow.rs, update_uploaded's helper) = written || has_pending || held_in || ub_left || wcnb CARD_ONLY. It does NOT test `self.ahead` / `ahead_in`. The pager's `window_busy` does test `self.ahead`, and the old `nothing_new` / `copy_snap` treat `ahead_in` as "not nothing new". `uploaded_pre` is placed BEFORE that guard, so it answers first.
Sequence (profile has VICTORY_REFRESH_FROM_WRITERS=1):
1. Copy C took object O (generation g).
2. A writer copy W that shares bytes with O is copied into C on the card by the list sent ahead (`card_ahead`, shadow.rs ~8500). C's CPU side keeps the old bytes, and the old path promises that "the next refresh of any of it copies it from title memory and sends it whole".
3. No lock event, so O stays at g. The next refresh is judged SKIP, or `uploaded_pre` answers "nothing new". C's card bytes are now W's, not the title's, and nothing re-sends them. The VIOLATION hash compares only title bytes, so it is blind to this case.
Reachability: UNKNOWN (U_Lim). It needs a GPU-written copy over an in-class object's memory, for example a UAV made over borrowed memory inside an allocated no-UAV buffer. Not measured.
Smallest fix: add `|| self.ahead.load(Ordering::Relaxed)` (or `self.ahead_in(from, to)`) to `uploaded_busy`, as a refusal (reuse V_HELD or add V_AHEAD).
Test: mark C card-ahead over O (the `card_ahead` test helper near shadow.rs:12140), then `update()`. It must take or go down the old path, and must fail at a857494b5.

### F2 (P2, UPLOADED): false VIOLATIONS when a copy holds only part of an object
CODE: the take hash is `hash_title(a, b-a)` over `v.span`, which is the object cut to the copy. `check_skip` hashes `hash_title(verdict.object, o.len)`, which is the whole object. When the copy does not hold the whole object, the two hashes always differ. The result is a false VIOLATION, then a generation bump, then every copy takes again. That is the safe direction (extra copies, never stale), but the VIOLATIONS count becomes unreadable.
Fix: store `(span, hash)` in Taker and hash the same span in check_skip.
Test: copy [obj+0x100, obj_end) over a 0x1000 object, take, then a checked skip with no write. VIOLATIONS must stay 0. That test fails today.

### F3 (P2, UPLOADED): smaller items
- Objects over 256 KiB are never checked: `check_skip` returns false when `hash_title` is None. Their skips are unobserved. "takes not hashed" shows the count, but VIOLATIONS reads as covering everything. Add "skips unobservable (object > 256 KiB) N" to the line.
- "Handed back once" is not once. After `left`, every write-lock open/close still bumps the generation, so `judge` gives V_HANDBACK (a whole take) again for every taker. This is conservative, a perf cost only. Fix: in locked/unlocking, skip the bump when `o.left.is_some()`, or drop the copy from takers after its hand-back take.
- The sampled check's carry (`CHECK_NEXT`) is thread-local. If the pre-check and the refresh run on different threads, the sample lands on another skip or is lost. That skews sampling only.
- `unaccounted` (CREATIONS and REFRESHES) is an identity: both adds happen in one function (`created`, `refreshed`). It reads 0 by construction, so it is not an observer. It does not see refreshes that never reach update_inner (in-place copies, `from >= to`), and it should not claim to. The real positive controls are `takes that saw changed bytes` (live, both hashes from takes: real) and `checked`.

### F4 (P1, proven, PAGER P5): fill-class ranges trusted with FINALS_FILLS=0
CODE: `finals::Book::judge` refuses a fill-class cover with V_CLASS_OFF unless `fills` (finals.rs:336-339). `Book::plan` (new) carries `class` in Part, but `Shadow::update_window` ignores it. K::Final copies and `note_taken`, with no class check (finals.rs note_taken). The next refresh sees K::Taken and skips. Only a 1-in-16 sample is checked (VICTORY_FINALS_PARTLY_CHECK default 16).
Sequence: a vertex-copy fill returns (`finals::filled` -> Class::Fill range). The window copy refresh takes it (noted). The next fill rewrites the vertices before it returns (no event until the return). A submission in between skips it, so the card copy is stale, which is the case finals keeps off by default.
TEST (scratch worktree W\build-one-owner-review1 at 082870830, `review1_fill_class_not_trusted_with_fills_off` in shadow/pagerwin_window_tests.rs, check 0): result in "Test output" below.
MEASURED: run 20261207-225452 finals line `vertex fills 0.0 (0.000 MB)` (every window). This scene does not exercise it.
Smallest fix: in `update_window`, treat `K::Taken{class: Fill}` / `K::Final{class: Fill}` as `GapSmall` (take whole, do not note) when `!fills`, or make `plan` emit them as gaps.

### Tried and could not break
- P1 lock races. Judge at generation g, then the title locks, writes and unlocks during the take: `took()` sees the newer generation and does not note it, so the next refresh takes again. Open lock: V_OPEN, not noted. Write of ours, landing or kernel read: `ours` bumps. Remap/unmap: removed. Fresh allocation over book entries: removed. More than 8 takers: the oldest is evicted, then TAKE (conservative). Asks left out of the ahead asking: the refresh falls back to its own ask (`watch::covers`), so it never reads a stale journal. UNIFIED_BACK / wcnoback: refused via card_left.
- P1 + larp pieces: slot copies are `place` copies, so update_inner returns 0 before the uploaded seam.
- P3: a demotion after recording is still re-sent (the read log is read by `larp_asked`; the author's `forget` must-fail proves it). Slots are never freed (`card::slot` only fills SLOTS), so losing the step's Arc keeps nothing short-lived. Piece memory: the tile generation is read (Acquire) before the book look, the same as covered_cached. A live 1->0 flip mid-list: the log is still read. take_coming filter: number ranges, same as the steps.
- P5 generation races: plan at g, then a lock ends the range, then copy, then `note_taken` sees the generation changed and does not note it. GapSmall / Final copies are fresh title bytes (always valid). GapLarge falls to update_old (its own ask). Busy (written, pending, ahead, ub_left, wcnb, held) takes the old path whole. `window_unasked` also makes nothing_new / copy_snap say "update", which is conservative.
- P7: the census only; no decision reads C1.

## (c) Zero counters
- UPLOADED: VIOLATIONS has a live positive control (`takes that saw changed bytes`, NOT EXERCISED tag at 0) and `checked`. It is blind to F1 (card-side changes) and to objects over 256 KiB (F3). The unaccounted figures are identities (F3).
- STEPS: unaccounted = candidates - (off + kept0 + keptcount), all from one route function (an identity, +-1 at a window edge). `NOT REACHED` if asks were answered but there were 0 slot reads, which is a real control (asks are counted elsewhere).
- PAGER: `[window] candidates` vs routes: routed per call (identity). The positive control is `final parts taken with bytes`. The check is 1 in 16, with "NOT EXERCISED" at 0 checks. With F4 the check still samples fill skips, so a fill rewrite would show as a VIOLATION 1 time in 16, not 0. Finals' own VIOLATIONS: update_window passes its `bytes` to finals::refreshed. On a skip verdict, bytes > 0 only from a failed check, so the two lines double-count the same event, and both are real.
- P7: declared NOT OBSERVED for O17. Honest.

## (d) Must-fail tests
- P1 `PIECES_ONE_OWNER_MUSTFAIL=1` only shows that the switch-off path behaves differently (engagement), not that a stale byte is caught. The stale-byte observer test is `uploaded_check_finds_a_write_with_no_event_and_the_control_fires`. It is fine, but no test covers F1 or F2.
- P3 `forget` arm: a real correctness must-fail (a stale demoted piece). Good.
- P5 `PLANT_BLIND` arm of `pagerwin_a_rewritten_window_range_is_not_read_stale`: a real must-fail for the check. No test covers class handling (F4), and my test below fills that gap.

## (e) Combinations (with HEAP-1 6b11f48e9, TEX-1 e475a3605)
- Same hook, Shadow::refresh: P3's early return (larp slots) and HEAP's `no_step` (twin placements, larp is Kind::Elsewhere). These are disjoint populations, so their order does not matter. MAX resolved them in that order (board 23:4x). Fine.
- Same hook, update_inner: UPLOADED, then finals (then P5 inside update_finals for kind 1). When UPLOADED owns a range, finals and P5 never see it, so the finals book is not told. That is conservative: a later finals path re-takes the range as V_FIRST. When UPLOADED refuses, finals and P5 run as before.
- Same hook, asked_ahead: P5's window test runs inside asked_ahead(); UPLOADED's asked_ahead_at calls it first. They compose.
- Same counter: finals VIOLATIONS gets P5's check failures too (see c). No other shared counter.
- wcheap lock seam: UPLOADED and finals (feed_finals_end / WcHeap finals) both act on the same lock events, as two books over the same WC heap bytes. Both end on a write lock, so neither can make the other skip stale bytes. TEX-1 events are its own (textures are out of the UPLOADED class: TextureOrEmpty).
- HEAP-1 fed heap copies are `place` copies: update_inner returns before UPLOADED.
- No ordering bug found.

## Merge review: eff261f33 (heap branch into 082870830) and integration ce3501522 (resume)
- `git show --cc` on every merge from 4e48d3aad to ce3501522 (c94e278bc, c8b77af8c, ce25f9a81, d574ba2dc, 082870830, ce3501522): no conflict hunks. The only hand resolution is eff261f33 (shadow.rs `Shadow::refresh` and lib.rs mod lines). `git diff eff261f33 ce3501522 -- shadow.rs` is empty, so integration holds that resolution unchanged.
- `Shadow::refresh` (shadow.rs:7102-7111 at ce3501522): first `self.larp && list.larp_slot_read(..)` (P3), then `steps_asked() && no_step(one_owner_kind(), is_fed(..), len)` (HEAP P2), then `defer_refresh`. CODE: `one_owner_kind` maps `self.larp` placements to `Kind::Elsewhere` BEFORE the twin test, and `no_step(Elsewhere)` counts S_ELSE and returns false. A larp slot that P3 did not take (steps 0, or a P3 refusal) therefore keeps its step. The heap check never takes a larp copy, and P3 never takes a twin copy (`larp` is false there). The populations are disjoint, so the order changes no verdict. It does change the count: with P3 on, larp slot reads no longer reach the heap's S_ELSE count, which is a counting difference only. RIGHT.
- Switch encoding: HEAP_NO_STEPS is `["0","count","1"]`. `fed_lookup_on` treats `on == 1` as count (nothing made), and `no_step` takes only when `chosen() == 2`. Both are consistent. Off path: one `chosen()` load in refresh and in lookup_with, plus one `FED_ONE.get()` in `holders()` (`fed_known`, None unless made at "1"). No byte change.
- Lookup order (shadow.rs:13669 `lookup`): `larp_pieces::answer` first (P3 changes only how the covering piece is found), then `fed_lookup` inside `lookup_with`, then heap_one, then the old path. A fed-range address that a piece covers stays the piece's. Only misses reach the fed buffer. The fed buffer is a `place` copy, so `update_inner` returns before UPLOADED / finals / P5. Inside the fed range those three never act, which is conservative for them; the fed buffer's freshness is HEAP-1's own claim (the other reviewer's scope).
- `holders()` now includes the fed buffer. With REFRESH_FROM_WRITERS, a GPU writer over the fed range marks the fed buffer (place: no update_inner effect). Nothing in P1/P3/P5/P7 reads that mark for a place copy. No interaction found.
- No new finding from the merge.

## Test output (F4, proven)
Scratch worktree W\build-one-owner-review1 at 082870830 (pager code is identical at ce3501522), patch kept in `logs\one-owner-review1-F4-test.patch` (a test-only helper `finals::review_fill_final` + test `review1_fill_class_not_trusted_with_fills_off`). Run: `tools\lock.py run --kind test --owner ONE-OWNER-REVIEW-1 -- cargo test -p victory-gpu --lib pagerwin`, log `logs\one-owner-review1-test.log`:
- 10 existing pagerwin tests ok. `review1_fill_class_not_trusted_with_fills_off` **FAILED**: `fills off: the fill-class part must not be skipped`, left 17 (0x11, the old byte held) vs right 85 (0x55, the title's new byte).
- The same test first asserts that `finals::judge` alone gives `V_CLASS_OFF` for that range (it passed that line). So finals refuses the range, and the window route skips it anyway and keeps a stale byte. TEST, not a guess.
- It is the catching test for the fix: it must pass after `update_window` treats fill-class parts as gaps when `!fills`.
Worktree and target deleted after the run.

## For MAX (launch)
1. UPLOADED=1: launch-OK as an experiment. F1's fix (`|| self.ahead.load(Relaxed)` in `uploaded_busy`) is one line. Put it in the next train, and before any default.
2. LARP_PIECES_STEPS=1: RUN.
3. FINALS_PARTLY=1: RUN in this launch only if the finals line shows `vertex fills 0.0`. Otherwise stop the arm (F4 is live). Fix F4 before any default or any scene with vertex fills.
4. COPY_MAPPED_DIRECT=1: RUN (census only, NOT OBSERVED declared).
5. Heap merge ce3501522: resolution correct, no interaction with the three.
Picture rule: every arm here can change the picture, so the 30-frame sheet + blink map before any verdict (CLAUDE.md).
