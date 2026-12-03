# S3-BUILD-1: every asking in the per-reservation loop, built

Branch max/substrate-wire, base 3a68ad4fd, commit c17e3103f0b0d18142377509852f5d6be410dc4d
(one commit). Design S3-ASK-LOOP-1.md. Switch VICTORY_ASK_FLUSH=1 plus a noted
private reservation (`ask_by_res`); off = the old per-copy path.

## What changed

watch.rs
- Journal gains `res` (the flush's whole-reservation walks: page span, flush,
  the asking that walked it), `flush` (the flush counter) and `asking`
  (whether a flush of copies is in progress).
- `begin_flush` (ask_more), `begin_ahead_flush` (ask_ahead): the flush's
  counter moves on and the walks of the flush before it stop answering, so a
  title write between two flushes is found by the next flush's walk.
  `ask_ahead_done` and `ask_once_end` end the window and clear the walks.
- `reservation_covering` (lowprivate): the noted reservation that holds a
  range whole, as a page span. A range that only overlaps one (or is outside)
  keeps the old path.
- `ask_reservation_once(first, last)`: inside a reservation, the flush's walk
  of the WHOLE reservation, made once, held over the reservation while the
  kernel is asked; its written pages noted under a fresh asking and the
  walk marked for the flush. A later asking in the same flush answers from
  the journal with no kernel call. `Some(None)` is a refusal of the whole
  reservation and falls to the guards, as `kernel_written`'s `None` does.
- `walk_reservation` / `reservation_covered`: the walk and its journal answer.
- `writes_with`: a per-copy asking (`standing`, the refresh path) inside a
  noted reservation, with the switch on and a flush in progress, goes through
  `ask_reservation_once` instead of `kernel_written(first, last)`. The
  refused/skipped (view) branches and the guard fallback are the old ones.
- `ask_more` / `ask_ahead`: a lone range in a noted reservation is no longer
  left to the per-copy path; it is asked with the whole reservation, and the
  journal covers it. Multi-piece coalescing is unchanged (the union of the
  flush's ranges), and a lone piece reaching past a reservation still asks
  itself.
- `ask_more` runs under by_res even when it ends up asking nothing: the flush
  begins and its copies may share the flush's walks.

lowprivate.rs
- `reservation_covering`.
- Counters for the frame line: whole-reservation walks, per-copy askings
  inside a reservation, and those answered from the journal without a walk.

## The per-flush re-ask guarantee

A reservation walk answers only askings in the flush that made it. The flush
counter moves in `ask_more` (and in `ask_ahead`), and `ask_ahead_done` /
`ask_once_end` clear the walks. A walk is therefore never reused by the next
flush, and a title write between two flushes is found by the next flush's
walk (the must-fail (a)). Only `ask_more`, which brackets a flush of copies,
opens the per-copy sharing; a walk made for a submission's standing asking
(ask_ahead) is not shared by later flush copies.

## Counters

The `VICTORY_LOW_PRIVATE_WATCH` frame line now ends with
"N whole-reservation walks, M per-copy askings inside one (K from the
journal)" per frame. Walks are counted where the whole reservation is asked
(`walk_reservation`, `reservation_walk_pages`); per-copy askings where
writes_with enters the reservation path. K should be nearly all of M, and M
should be near the number of refresh copies in the reservation rather than
the number of kernel askings.

## Deviations from the design text

1. The walk's coverage is kept in the flush-scoped `res` mark, NOT added to
   `journal.ahead` as the design wrote. `ahead` outlives a flush while the
   submission's asking stands (ask_once), so a span in `ahead` would let a
   later flush answer from an older walk, exactly the lost write must-fail
   (a) forbids. ask_more's own reservation expansion still goes into `ahead`
   (that is its flush asking, as before).
2. A per-copy asking with `standing == false` (Tracked::take_now, the
   descriptor heap tickets, which must not take a standing asking that may be
   older) keeps the old path byte for byte.
3. `ask_ahead` treats a lone in-reservation range the same way but does not
   open the per-copy sharing (`begin_ahead_flush` vs `begin_flush`). With
   VICTORY_ASK_ONCE=0 (no standing asking) the helper stays off; S3's gain
   needs ask_once on, which is the default.
4. A lone piece straddling a reservation boundary keeps the piece walk
   (S2 behavior), not the whole reservation: only a wholly contained range is
   widened.
5. `ask_rest` (the second half of the submission's one asking) still asks
   uncovered ranges one by one, without the reservation treatment. The design
   named ask_ahead and ask_more only.
6. Multi-piece coalescing stays the union of the flush's ranges in the
   reservation. A copy in the reservation but outside that union walks the
   whole reservation once through the helper, so a multi-piece flush can be
   two walks (union plus whole) for that reservation, not one. The per-copy
   walks still go to ~0.

## Residuals

- A `flush()` whose texture section called ask_more and whose copy section
  has at most one range (so no ask_more and no ask_ahead_done) shares the
  texture section's walk with that one copy. A title write between the
  texture refresh and that copy is seen by the next flush, not by that copy.
  This is the same class as writes during a flush, which ask_once already
  defers; the window is within one flush().
- Consecutive flushes with no flush-level ask are not shared (asking is
  false after ask_ahead_done), so they keep the old per-copy path: correct,
  no stale reuse, no gain there.
- Cost: a reservation touched by a flush is walked whole (about 185 MiB in
  the run), even for a tiny range. This is the design's cost model (one walk
  per reservation per flush against ~95 per-copy walks).
- The helper's whole-reservation walk can reset kernel bits outside the
  caller's range; the pages are in the journal, so the later askings answer
  from it (the same as ask_more's existing behavior).

## Tests (new, in watch/lowprivate/tests.rs)

- `a_lone_range_in_a_reservation_is_asked_once_by_the_flush`: must-fail (b),
  fails while the lone early return stays under by_res.
- `per_copy_askings_in_a_reservation_answer_from_the_flushs_one_walk`:
  must-fails (a) and (c), fails before S3 (one walk per copy) and with a mark
  that spans flushes (the between-flush write is lost).
- `the_switch_off_keeps_the_old_per_copy_path`: must-fail (d), byte-for-byte
  old behavior with the switch off.
- `ranges_outside_reservations_keep_the_old_path`: must-fail (e), an outside
  range and a straddling range are not widened.
- `a_refused_reservation_walk_fails_closed`: must-fail (f), a view in a hole
  refuses the whole reservation and the asking fails closed; positive
  controls with the switch off and with the view gone.

## Verification

- `python -I tools/check.py build-substrate-wire --base 4030004c9`, through
  the build lock (it queued behind the user's EYE run, then ran):
  `- 07:46 CHECK build-substrate-wire 89bc8592b vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 104/0; inplace 15/0; replan 23/0; lock 158/0; smoke 334/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-073149-build-substrate-wire.log`
  The check ran at HEAD 89bc8592b, which is c17e3103f plus one docs-only
  commit from the parallel session. The S3 files are unchanged from
  c17e3103f (checked with `git diff c17e3103f --`).
- The lock group ran 158/0, up from 153 at 3a68ad4fd: the five new tests all
  ran. All 12 `watch::lowprivate::tests` pass at `--test-threads=1`
  (benchmark ignored).
- MUST-FAIL proofs by mutation, each run alone at `--test-threads=1`, then
  restored (`git checkout --`):
  - (a) `begin_flush` without the flush counter and the clear: the
    between-flush walk answered the next flush. Test failed at "MUST FAIL if
    the flush's mark spans flushes: the next flush asks again".
  - (b) `ask_more`'s old `pieces.len() < 2` early return put back: the lone
    range was not asked. Test failed at "MUST FAIL while the lone early
    return stays under by_res".
  - (c) the writes_with reservation branch forced off (`&& false`): the
    second per-copy asking walked. Test failed at "MUST FAIL if
    writes_with walks per copy: the next asking answers from the journal"
    (BY[0] +2).
  - (d) `ask_by_res` made `lowprivate::any()` alone (the switch ignored):
    the switch-off test saw the new path. Test failed at its first
    `assert!(!ask_more(...))`.
  - (e) `reservation_covering` made overlap instead of containment: a
    straddling range was widened. Test failed at the straddling assertion.
  - (f) `walk_reservation` swallowing a kernel refusal: the refused walk
    answered from the journal. Test failed at "MUST FAIL if a refused
    whole-reservation walk answers from the journal".
- After the restores, the whole lowprivate module passed again (12 passed,
  0 failed, 1 ignored) and `git status` is clean: no mutation is left in the
  tree.