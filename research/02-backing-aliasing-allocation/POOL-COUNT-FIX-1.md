# POOL-COUNT-FIX-1: the stage-1 pool census, review findings fixed

Implementation sub-agent, 2026-12-02. Build/test only: no game, no run, no exe, no push.
Worktree `build-ringbook`, branch `max/ringbook`, on top of `71b06a266` (the reviewed stage 1).
Fixes `POOL-COUNT-REVIEW-1.md` (verdict FIX-FIRST): P0-1, P1-1, P1-2, P1-3, P2-1.
Commit: `1136e664e` on `max/ringbook` (3 files, 470 insertions, 90 deletions).

Sources: the review note, the design (RING-POOL-HOST-DESIGN-1 sec 5 stage 1), both refutes as
quoted by the review, and the code at the worktree. graphify-code/notes: the graph snapshot
predates `71b06a266` (placepool.rs is new in it), so the hook bodies and the census were read in
the worktree, as the review itself did; the board tail and the POOLCOUNT lines were grepped first.
Exa not used: the question is our own substrate and counters, no driver or web fact is needed.
Kit not touched: no contract rule changes; the census is count-only (the design's stage-1 arm).

## What was fixed

### P0-1 (the decisive alias rate was blind) - `xmem.rs` `pool_map_census` and the scatter census

Before: the census returned at once unless the CALL TARGET lay wholly in a booked pool, and the
only per-page alias test was `shown.at(slice)` at a pool target. Two real alias events counted 0:
(a) a pool page shown at an address outside every booked pool by a plain map/scatter call;
(b) a duplicate page within ONE call (neither target is in SHOWN yet).

Now, count-only:
- The census reads `pool_count_on()` first; off, it returns at once (one launch read).
- A call whose target is not wholly in one pool still gets one SHOWN lookup per mapped slice
  (gated by `pool_booked()`, the ANY atomic: no pool booked, it returns after one atomic read).
  If a slice is shown at a pool address different from its target, an alias event is counted and
  attributed to that pool (`pool_alias_out_event`, new). This also covers a call straddling a pool
  end (its target range is not wholly in one pool): the pool page it shows elsewhere is counted.
- A per-call `seen` map of (section, index) -> first target: a repeated page counts as an alias
  when either target is a pool address, the class `lowprivate::make` already refuses
  (hle lowprivate.rs:386-394). At a pool target a repeat feeds the call's `alias_pages` (so the
  call classifies Alias); at a non-pool target it feeds the out-alias event.
- The scatter group census got the same two rules (per group; across groups SHOWN is already
  updated, so the elsewhere test catches those).
- New globals `ALIAS_OUT_CALLS` / `ALIAS_OUT_PAGES` (calls, pages), printed in the line as
  "pool pages shown elsewhere by other mapping calls"; the pages also join `ALIAS_PAGES` so the
  decisive alias-pages total is complete. Per pool: `alias_calls` / `alias_pages` (below).
- Locks: POOLS stays a leaf. The census holds PHYSICAL (caller) -> PAGES (dropped) -> SHOWN (read)
  -> POOLS (read, in `pool_holds`); the out-event fires after SHOWN is let go. No reversed edge.

Cost note (honest): with the census ON, every mapping call now does one SHOWN lookup per slice
even when its target is not a pool (the brief's sanctioned fix). The count run is diagnostic,
not a perf arm; OFF the path is unchanged (one launch read, return).

### P1-1 (per-pool line conflated alias calls and pages) - `placepool.rs`

`Res` gained `alias_calls`. It counts calls apart from pages: an Alias-class mapping call into
the pool (+1), a page-mapping copy from it (+1), an out-alias call attributed to it (+1 per call
per pool). `alias_pages` counts pages as before plus the out-alias pages. The per-pool line is
extracted into `res_line` and prints `alias_calls` in the calls slot and `alias_pages` in the
pages slot (before, both slots printed `alias_pages`).

### P1-2 (the in-game control could replace a real pool) - `placepool.rs`

The control key moved from `0x7000_0000` (inside the 32-bit title range) to
`CONTROL_AT = u64::MAX - 16 MiB`, outside the 32-bit range and above every 64-bit title
reservation; real pools are booked only in the 32-bit range, so it cannot collide. The insert
also checks the key is vacant and skips (CONTROL_FAIL) rather than replace, defensively.

### P1-3 (no test exercised the real entry points) - `xmem.rs` tests

`every_entry_point_is_wired`: with the census forced on, the title's own public calls
(XMemVirtualAlloc reserve, XMemMapPhysicalPages map / same-again / unmap,
XMemMapPhysicalPagesScatter with two pages so the scatter path is taken, map_alias source and
target, pages_written for DirectStorage, XMemFreePhysicalPages) each move their counter; a
deleted hook fails the test. Cross-crate test support: `placepool::for_test` (doc(hidden),
re-exported `victory_gpu::pool_test`) forces the census for the process, empties the book, reads
a global counter; a run never calls it (the override starts unset; reading it is one relaxed load
beside the launch read). The census tests serialize on a mutex and restore the override on drop.

### P2-1 (off-path stack walk) - `xmem.rs`

The reservation hook now reads `pool_count_on()` BEFORE evaluating `title_site_rva()`, so with
the switch off no stack walk happens on the fresh-placeholder path.

## Switch table

| switch | kind | values | default | what |
|---|---|---|---|---|
| VICTORY_POOL_COUNT | launch only | 0/1 | 0 (off, byte-identical) | the census; unchanged by this fix |

No new switch. No behaviour change: count-only, off = the old path byte for byte (the off-path
gates are unchanged or cheaper; the new counters and the control move only when on).

## Tests (16: 13 placepool + 3 xmem)

placepool (13 = 11 original + 2 new), `cargo test -p victory-gpu placepool`:
- the_per_pool_line_reports_alias_calls_and_pages_apart (P1-1, new)
- the_in_game_control_does_not_replace_a_booked_pool (P1-2, new; books a real pool at the OLD
  control key 0x7000_0000 and checks it survives)
- the 11 originals unchanged, all pass.

xmem (3 new), `cargo test -p victory-hle -- xmem::tests::a_pool_page_shown ...`:
- a_pool_page_shown_at_a_non_pool_address_is_counted (P0-1a)
- a_duplicate_page_in_one_pool_mapping_is_counted (P0-1b)
- every_entry_point_is_wired (P1-3)

Must-fail verified by mutation (each new test FAILS against the old behaviour, then the mutation
was reverted):
- A: the old target-only gate restored -> a_pool_page_shown... FAILED (alias 0, expected 1).
- B: the duplicate rule removed -> a_duplicate_page... FAILED (alias 0, expected 1).
- C: the scatter hook neutered -> every_entry_point_is_wired FAILED (scatter 0, expected 1).
- D: the line's calls slot prints pages again -> the_per_pool_line... FAILED.
- E: the old control key 0x7000_0000 -> the_in_game_control... FAILED.
All five reverted; the final tree passes 13 + 3.

## check.py

`python -I tools/check.py build-ringbook --base 4030004c9` (exit 0):

```
- 20:08 CHECK build-ringbook 71b06a266+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 159/0; smoke 339/0; card_steps 24/0; reuse 0/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-200400-build-ringbook.log
```

smoke 339 = the base 336 + the 3 new xmem census tests. keep_left and reuse ran 0 tests
(no matching tests in this arm / GPU-gated), as on the base. The check ran on the working
tree (71b06a266 + these changes); the commit is 1136e664e.

## Not done (out of the brief's scope, left as the review's optional P2s)

P2-2..P2-9 except P2-1: the guard-share label, the per-run residual command (the run must set
VICTORY_ASK_FLUSH=1), the control's class-slot coverage, the control subtract-after-fail wrap,
the map_alias range crossing the pool end (P2-7), the PAGES->SHOWN lock-edge test (P2-8), the
switch-off launch-default test (P2-9). None changes the count's answer; P2-7 is the same class
as P0-1 but smaller probability (a copy range crossing the pool end), noted for a later pass.

## Note on the worktree

`docs/contracts/zero-copy.md` was edited by another session during this work (mtime 20:02, the
PB-18 contract text). It is NOT part of this fix and was left uncommitted; this commit carries
only the three code files.

## Handback

- Commit `1136e664e` on `max/ringbook` (base `71b06a266`).
- This note: `W\POOL-COUNT-FIX-1.md`.
- One WORKBOARD line prefixed MAX-POOLCOUNT-FIX (ASCII).
- No exe, no game, no push. MAX merges, reads the diff, then gates the count run (the run must
  set VICTORY_POOL_COUNT=1, VICTORY_LOW_PRIVATE_WATCH=1, VICTORY_ASK_FLUSH=1, VICTORY_LOW_L0_DMA=1
  for the residual to be the stated delta; the alias rate now covers non-pool targets and
  duplicates).