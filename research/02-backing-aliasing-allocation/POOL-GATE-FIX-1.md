# POOL-GATE-FIX-1: the pool census reservation gate recognizes the real upload pool

Implementation sub-agent, 2026-12-02. Build/test only: no game, no run, no exe,
no push, no subagents. Worktree `build-ringbook`, branch `max/ringbook`, on top
of `1136e664e` (the reviewed census). Count only, default off byte-identical.

Sources used first: the board tail and the POOLCOUNT lines (grepped), the run
folder `rel045-dev2-check\substrate\bvh-runs\20261202-201312-mangrove-series-s-play`
(env.txt + victory.log), the design `RING-POOL-HOST-DESIGN-1.md`, the prior
notes `POOL-COUNT-BUILD-1.md` / `POOL-COUNT-FIX-1.md`, and the code in the
worktree. graphify-code/notes: the graph snapshot predates placepool.rs, so the
hook bodies were read in the worktree (as the prior fixes did). graphify-kit:
no contract rule changes (the census is count-only, the design's stage-1 arm);
the kit-cited rules in `docs/contracts/` MEM/PB are unchanged. Exa: not used, the
question is our own substrate and counters, no driver/web fact needed.

## Diagnosis (the real pool shape, and why the gate booked zero)

MEASURED (run 20261202-201312, VICTORY_POOL_COUNT=1): the census line reads
"0 reservations (414 not pool), 0 pieces (5 orphan)". The positive control
passed (all 12 counters moved), so the counting machinery works; the
reservation gate is what missed.

The real upload pool is at **0x2fb30000, len 0xae00000 (174 MiB)**. Evidence in
the run log (victory_gpu::shadow / host::traffic, info level):
- "a buffer's host copy is in the card's memory start=0x2fb30000 len=182452224"
- "large buffer copied to the host start=0x2fb30000 len=182452224"
- traffic "0x2fb30000+0xae00000: ... 216 different pieces"

CODE: that whole-region shadow copy is fed by `title_memory_allocated`
(xmem.rs:257-258), which fires only when `!placeholder`. So the substrate did
NOT treat the pool reservation as a 64 KiB placeholder
(`placeholder = kind & PAGES_64K == PAGES_64K && kind & MEM_COMMIT == 0`,
xmem.rs:166, was false for it). The census reservation hook (xmem.rs:271) is
gated on `placeholder`, so it never fired for the pool: the pool is neither
booked nor among the 414 not-pool refusals (those count only placeholder
reservations that fail the flags/size test). The five pieces still arrive
through the `MEM_REPLACE_PLACEHOLDER` split branch (xmem.rs:168-176), which is
bookkeeping only (it returns the base, no host call), so it works regardless of
the parent's host state; with no booked parent they read as 5 orphans.

The exact raw kind / flags / protect / base-null of the pool reservation are
NOT in this run's log: the runtime module is filtered to warn
(`VICTORY_LOG=warn,victory_gpu::shadow=info,...`, no `victory_hle=info`), so
`note_protection` and the lowprivate reservation lines never printed. The new
gated diag (below) logs the actual shape next run. What is established: the pool
is a fresh 174 MiB reservation in the 32-bit range that is not the 64 KiB
placeholder shape, and the gate's `placeholder` requirement is the mismatch.
(U_Lim on the precise kind/flags until the diag run; the fix does not depend on
guessing them.)

## The fix (count only, fail-closed)

Two additive pieces, both behind `VICTORY_POOL_COUNT` (off = one launch read,
return; no allocation behaviour changes):

1. **Candidate capture + diag** (`placepool::reservation_candidate`, hooked in
   xmem.rs after a successful fresh reservation): every fresh reservation in
   the pool size band (>= 16 MiB, base null or MEM_RESERVE) is recorded in a
   bounded candidate book with its ACTUAL shape (raw kind, flags, protect, site
   RVA, base-null, placeholder). The first 32 are logged. This is the diag the
   measured run lacked. A candidate is NOT a booked pool.

2. **Fail-closed booking from the pieces** (`placepool::book_parent`, called by
   `piece_split`): when a piece split's parent is not already booked, the
   candidate holding the piece is booked as the pool (once, idempotent) and the
   piece attaches. Only a reservation pieces actually split from is booked, so
   a large non-pool reservation stays a candidate, never a pool. The five
   orphans attach to their booked pool. The noted placeholder shape gate
   (`reservation` / `is_pool_shape`) is unchanged, so a pool that IS the
   placeholder shape is still booked directly at reservation time.

Locks: `CANDIDATE_BOOK` is a leaf like `POOLS`. The split route reads
CANDIDATE_BOOK (let go) before taking the POOLS write; no path takes POOLS then
CANDIDATE_BOOK. POOLS stays a leaf, acyclic.

New globals: `CANDIDATES` (band reservations captured), `BOOKED_FROM_SPLIT`
(pools booked from their pieces). The census line now reads
"N reservations (M not pool, C band candidates, S booked from split), P pieces (O orphan)".

## Switch table

| switch | kind | values | default | what |
|---|---|---|---|---|
| VICTORY_POOL_COUNT | launch only | 0/1 | 0 (off, byte-identical) | the census; unchanged. The diag and the candidate/split route are part of it (no new switch) |

No new switch. No behaviour change: count-only. Off, the candidate hook reads
the switch first and returns (no stack walk, nothing recorded); the split route
is inert (the book is empty).

## Tests

placepool, `cargo test -p victory-gpu --lib placepool:: -- --test-threads=1`
(via the lock): **20 passed, 0 failed** (13 original + 7 new). The 7 new:
- `the_real_pool_is_booked_from_its_pieces` (the decisive one): a candidate of
  the real shape (committed 174 MiB, not the placeholder) is not a pool until
  its ring piece splits; then the parent is booked and the piece attaches.
- `a_candidate_no_piece_splits_from_is_not_booked` (fail-closed): a band
  candidate no piece splits from stays unbooked; a piece elsewhere is an orphan.
- `the_five_orphan_pieces_attach_to_their_booked_pool`: five pieces attach,
  0 orphan, the parent booked once (not per piece).
- `a_split_with_no_candidate_parent_is_an_orphan`: the old orphan behaviour kept.
- `the_candidate_records_the_actual_shape`: the diag's faithfulness (kind,
  flags, protect, size, base-null, placeholder kept as asked).
- `a_reservation_below_the_band_is_not_a_candidate`: the band floor holds.
- `with_the_switch_off_the_candidate_route_is_inert`: off, nothing captured,
  booked or counted (byte-identical).

xmem, `cargo test -p victory-hle --lib xmem::tests:: -- --test-threads=1`
(via the lock): **32 passed, 0 failed, 1 ignored** (a benchmark). Includes the
3 prior census tests and the new `a_non_placeholder_pool_is_booked_from_its_piece_split`
(a fresh reserve-only 174 MiB reservation through the real entry point, missed
by the placeholder gate, booked from its ring-piece split, piece attaches).

Must-fail verified by mutation: neutering `book_parent` (return None) made
`the_real_pool_is_booked_from_its_pieces` FAIL (reservations 0 != 1) and
`the_five_orphan_pieces_attach_to_their_booked_pool` FAIL (pieces 0 != 5); the
other 18 passed. The mutation was reverted; the final tree passes 20 + 32.
The original must-fail tests (`with_the_switch_off_nothing_is_booked_or_counted`,
`a_non_pool_reservation_is_not_counted_as_pool`,
`the_pool_shape_is_the_noted_reservation_shape`) are unchanged and still pass:
the noted placeholder shape gate was not widened.

## check.py

`python -I tools/check.py build-ringbook --base 4030004c9` (exit 0):

```
- 20:45 CHECK build-ringbook 1136e664e+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 159/0; smoke 340/0; card_steps 24/0; reuse 0/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-203937-build-ringbook.log
```

smoke 340 = the base 336 + the 3 prior xmem census tests + the 1 new xmem test
(`a_non_placeholder_pool_is_booked_from_its_piece_split`). keep_left and reuse
ran 0 tests (no matching tests in this arm / GPU-gated), as on the base. The
check ran on the working tree (1136e664e + these changes).

## Limitations (labelled, hard rule)

- U_Lim: the pool reservation's exact raw kind/flags/protect/base-null are not
  in the measured run's log (hle filtered to warn). The diag logs them next run.
  The fix books the pool from its pieces regardless of those bits, so it does
  not depend on the guess.
- I_Lim: the fail-closed route books a pool only when pieces split from it. A
  pool whose pieces do not arrive through `MEM_REPLACE_PLACEHOLDER` in some
  future build would not be booked by this route (the diag still shows its
  shape, and the placeholder gate still books the noted shape). The measured
  substrate splits five pieces, so the route applies.
- I_Lim: the candidate book is bounded (256) and keeps the first shape recorded
  per address; the pool is reserved early in load, so it is captured.

## Handback

- Commit `182f46ffe` on `max/ringbook` (base `1136e664e`), worktree
  `build-ringbook` (3 files, 376 insertions, 7 deletions).
- This note: `W\POOL-GATE-FIX-1.md`. One WORKBOARD line prefixed MAX-POOL-GATE (ASCII).
- No exe, no game, no push. `docs/contracts/zero-copy.md` was already modified
  by another session; left uncommitted, not part of this fix.