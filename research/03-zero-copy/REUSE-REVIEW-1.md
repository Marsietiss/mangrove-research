# REUSE-REVIEW-1: max/alloc-reuse (f1b90972a, 4f04e029d, 23d37f093, 5f40437ac on 4d97b1b0d)

Independent review (not the author), 2026-12-01 12:55. Code read only: no cargo (MEASURE, gate until 13:42, 1.1 GB free), no game, no edits.
Sources: code graph (src-ondemand, callers of `HostHeap::keep`), the worktree, [cool_fox #186](https://github.com/DoubleGhosty/cool_fox/issues/186) 149fe5d1 and #188 8703081e (gh api, untrusted text), check-logs\20261201-123530-build-reuse.log, grep of docs/contracts. Kit and Exa not used: nothing here is title-visible. Contracts: CP, GX, LD, MEM hold no rule found about a host slot's reference or our own heap blocks (SILENT; GX-A30 descriptor contents: not changed, keep never decides whether a descriptor is written). LD-A1 / CP-A25 untouched: no refresh, copy-back, watch or order changes.

| part | verdict |
|---|---|
| 1 keep_fast | OK TO RUN once group reuse has a clean `CHECK` on 5f40437ac (none exists) |
| 2 step_list_reuse | OK TO RUN |
| 3 alloc count | OK TO RUN (count only); FIX FIRST before the share of `refresh_ahead: touches` is quoted |
| 4 exes / leaks | sources clean; build-wcnb\target holds the reuse exe (P1, process) |

No P0.

## 1. keep_fast

Every access to `kept`: `swap_kept` (3746), `keep` (3760), `kept_in` (3828), one test. No other writer, no iteration, no Drop for HostHeap. Both writers store `kept_raw` inside the slot's lock, BEFORE the old resource leaves the slot, whatever the switch says (a live flip is safe).

Invariant: raw == X implies the slot holds X, or a writer inside the lock is about to put X there and holds its own reference (its argument, or the borrowed one it clones). Nothing between the store and the replace can panic (AddRef and a move).

Interleavings (T1 asks, T2 writes the same slot):
- S1 A -> B. T2: lock, store B, replace, unlock, retire(A). T1 keep(A) loads A: T1 came first, same end state as the locked order T1, T2. T1 loads B: not equal, takes the lock, comes after T2. Same as the locked code.
- S2 A seen early. T2: lock, store A, [T1 keep(A): yes, drops its own reference], replace. A lives by T2's reference throughout. OK.
- S3 last reference. T1 yes on A; T2 swaps A out and retires it under its number; the card finishes; T1 then drops the last A at once. The locked code has the same window (the argument is dropped after the guard). Two threads on one slot are kept apart by `made.lock(index)` (title slots) or list ownership (dynamic slots), unchanged.
- S4 ABA. Slot held Y at p. T2: store(Z), replace, unlock, retire(Y); Y freed; the allocator returns p for X; T1 keep(X). The store of Z is sequenced before Y's release; free of Y -> heap -> allocation of X is a happens-before chain, so coherence forbids T1 from reading p. If raw is still p, the slot still holds Y, so X cannot be at p. No hole. (It would be one if the store came after the unlock or the retire; no test sees that: P2-1.)
- S5 retire queue. The skip returns where the locked code returned too (equal pointers retire nothing). Numbers, shard and batch unchanged. No early release, no leak.
- S6 `holds_any` under `made.lock`: 0 is seen at most an instant before the old one leaves, non-zero at most an instant before the new one arrives; both are legal answers of the locked code.
- S7 A yes cannot leave a wrong texture or constants in a slot: the descriptor is written before and regardless; keep is lifetime only.
- S8 `ListCopies`: swap_kept before the flush, the old one retired at the flush, as before.

Ordering: Relaxed is enough (upstream uses Relaxed): nothing is read through the pointer; ABA is covered by the refcount / heap chain plus coherence; same-slot hand-over goes through `next` / `made`. Release / Acquire is stronger than needed and free on x86.

### The failed test (commit 5f40437ac)
Failure: old line 7873, `left: 2, right: 1`, after `keep(2, None)`, a planted stale pointer and `keep(2, Some(c))`. The lines before it (raw 0, not holds_any, keeps(None)) had passed.
- Reading A (wrong test): the released reference sits in the retire queue. `retire_resource` drops at once only if `bury_lag() == 0`; the default is 64 (16 at <= 32 GiB RAM, as here), so it ALWAYS queues. 2 = test + queue, and the skip took nothing.
- Reading B (real hole: the skip did not happen, the slot took a reference): then 3 = test + queue + slot. A 2 with a taken reference needs a retire that dropped at once, which the default lag excludes (VICTORY_BURY_LAG unset assumed).
So the old assertion could not pass; the change fixes a wrong test and hides nothing. The new one still fails if the skip does not happen (before + 1), and `kept_in(2).is_none()` is an independent check without counts. Remaining weakness: a queue drained between two counts (`bury_now`, no frame loop in the test) turns the last assert red; it cannot make it falsely green.

Findings
- P1 (process): no CHECK on HEAD; the only one is 4d97b1b0d+dirty with the old test (10/1). A `reuse` test was in the lock queue at 12:53 and gone at 12:55, no result seen. Fix: `check.py build-reuse --base 4d97b1b0d` at the next idle slot, then un-hold.
- P2-1: no two-thread test. Moving the store after the unlock or the retire (the one real bug this design can have) passes all five tests. Fix: two threads keep A / B / None on one slot for N rounds, then raw == kept_in and the counts are back; mutant = store after unlock.
- P2-2: in `a_slot_changed_since_the_check_is_not_skipped`, `refs(&a) <= 2` can be met and `refs(&a) >= 2` is met by the queue alone; add `kept_in(1)` pointer asserts.
- P2-3: no hit counter. Our base already skips the clone in `make_listed` (`swap_kept`), where upstream's gain was measured; left here is one mostly uncontended lock (plus one AddRef in raw_at / raw_uav_at / constant_at). A zero in exp-keepfast will not say whether it hit. Fix: diagnostics counter yes / no.
- P2-4: `kept_raw` is 8 bytes per slot, written at creation, also when off (about 2 M slots = up to 17 MB). Off is the same behaviour, not the same memory.

## 2. step_list_reuse
Elements are plain (`Touch`, `Does`, pairs of usize: no Arc, no borrow, no destructor), so a reused list cannot carry a reference; emptied at give and at take.
- Stale: `touches.drain(..)` is dropped inside `written_spans` (also on its `break`), then give; `Lists::drop` empties. No early return between take and give; `break 'steps` falls through.
- Panic: touches freed by unwinding, the kept cell left empty; `Lists::drop` gives an emptied list.
- Nested: `execute_parts` recursion: the cell is empty while a Preplan lives, an inner take gets a new Vec, the last give wins, the other is freed. The cut branch drops Lists before recursing.
- Other thread: Preplan stays on the thread (execute_parts -> send_late -> submit -> card_steps -> take_steps). If it ever moved, memory would move, nothing else.
- Thread exit: `try_with`; a give in teardown frees.
- Bound: capacity <= 131,072 elements a list (about 4 + 4 + 2 MiB a submitting thread); over it, dropped as before. What is kept stays after a live switch-off (P2-5, harmless).
- Drop order: does / steps were dropped after chosen / behind, Lists is too. Plain memory.
- Off: `Vec::new()` and a plain drop, as before.
Finding P2-6: the switch is never ON in a host test: scratch tests use a u64 list, card_steps 24/0 ran with it off. Fix: run card_steps once with VICTORY_STEP_LIST_REUSE=1, plus one test that two `does_of` in a row equal fresh ones.

## 3. alloc count
Lean: not compiled in (string absent from victory-lean.exe). Diagnostics, off: one relaxed load per alloc / free, a TLS swap per label, one OnceLock read per submission; nothing else. On: 3 atomics per block, a stack capture per block of 4 KiB and more: timing must not be judged (the exp file says so). Nothing allocates under the hook while marked; `log` unmarks itself. Must-fail honest: 5 x 1 MiB planted = exactly 5; thread unmarked = 0; count off = 0. Mode 2 (the run's control) has no unit test.
- P1-L (reading, not safety): the label `refresh_ahead: touches` lives to the end of the function. It also books the growth of the `copies` and `spans` maps, `ahead_insert`, and everything `wide_each_at` / `Self::update` allocates on this thread. Labelled blocks are keyed by label only, so stacks cannot separate them. Its share is an upper bound, and reuse does not cover the extra. `does_of` is exact; `submit: texture_back_ranges, writes` is slightly wide (also `copystat::submission_ends`, the Handoff box). Fix: put the touches list in a block with its label. Until then quote class totals, the >= 508 KiB counter, does_of and unlabelled rows.
- P2-7: table race at the interval reset: a slot taken again between the count swap and `key = 0` keeps the old label / frames (stored only if count was 0); label pointer and length are two stores read into `from_utf8_unchecked`; frames of a longer earlier stack are not cleared. Fix: reset counts, never keys.
- P2-8: a thread once marked is counted for everything it does after (a title thread: our HLE work between submissions too). Read the row as "by submitting threads", not "by submissions". The first `does_of` of a thread comes before `begin`.

## 4. Builds and leaks
- build-wcnb: HEAD 4d97b1b0d, status clean, no stash, nothing untracked, last reflog entry 05:31. No source leak. Nothing of finish.py / check.py of that agent still runs (process list 12:55).
- P1 (process): build-wcnb\target\release\victory.exe IS the reuse lean exe (byte-identical to rel045-dev2-check\reuse\play-coolfox\victory-lean.exe, sha1 1bb580d1). Whoever copies the wcnb exe from there gets max/alloc-reuse. No tools-ab file names that path. Fix: rebuild wcnb there before any copy, or delete that exe.
- RESULT.txt: the sha1 of victory.exe (5e6aa547) and victory-lean.exe (1bb580d1) match the files; both carry the stamp 23d37f093, NOT 5f40437ac. 5f40437ac changes only lines inside `#[cfg(test)] keep_fast_tests`, and the other sources' mtimes (12:36) precede the builds (12:41:02 and 12:42:00): the non-test code equals HEAD. Run them as "23d37f093 (= HEAD without the test edit)".
- RESULT.txt's CHECK line is of the dirty tree with the old test: not evidence for HEAD.
- exp-reuse* / exp-keepfast*: the switches are live, but each launch holds one arm; live paired phases in one launch would remove launch-to-launch spread. exp-reuse changes both switches, so it says nothing about step_list_reuse alone.

## Not checked
Tests not run (neither old nor new; no must-fail mutant executed); no run, no hit rate, no gain; the new test's pass is argued, not seen; stack capture through title frames on a title thread; the memory-model argument is paper, not loom; `kept` is private to descriptor/host.rs, so other files were not read for it; contracts only grepped; GDKX and Exa not used (host-only).
