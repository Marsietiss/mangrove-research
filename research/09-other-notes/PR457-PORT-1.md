# PR457-PORT-1: foxhound PR457 into max/ringbook (watch.rs only)

Commit: 85f9a2bf2 on max/ringbook (worktree build-ringbook), parent 33058f8e8.
Source: readmet3xt-lab/foxhound PR457, head f001988a4, patch at /tmp/pr457.patch.
Only `crates/victory-gpu/src/watch.rs` changed. No game run, no exe, no push.

## What the PR fixes

`protect_alias` and `protect_here` set `PROTECTED` before the
`VirtualProtect(PAGE_READONLY)` completes (it can take milliseconds under a
loaded host). In that window an opening for writing can claim the block and
finish its own `VirtualProtect(PAGE_READWRITE)` first; the read-only change
then lands last. When the opening's notes settle, the block is left
`PAGE_READONLY` in the OS with `PROTECTED` clear and no guard note, so the
title's next write faults to no guard.

## Adaptation to our tree (Unlocked, settle queue)

Theirs signals "opened" with a bool and `OPEN_DONE`; ours returns `Unlocked`
and queues the settle in `SETTLE`/`UNSETTLED`.

* `reopen_if_opening(block)`: if `OPENING.any(block, block + 1)`, restores
  `PAGE_READWRITE` and clears `PROTECTED`, returns true. Same body as theirs,
  with our `Bits`.
* `protect_alias`: after `done && guardable(old)` and only when `old` was
  `PAGE_READWRITE` or `PAGE_READONLY` (their precondition), `reopen_if_opening`
  first; on true, return false before `keep_ahead`/`g.protected.insert`.
  The block is left writable and out of the notes, exactly as theirs.
* `protect_here`, whole-range `set(from, to)` branch: after `note`, if
  `OPENING.any(from, to)`, reopen each block and on true remove it from
  `g.protected`, `g.clean` and clear `PUBLISHED` (their soft branch).
* `protect_here`, per-block branch: `note` only when `reopen_if_opening`
  says false (their per-block branch).
* Their open_unlocked `!done` arm: `open_alone_finish` now returns whether
  the block is writable (VirtualProtect RW took and `guardable`, or
  `open_small_map` opened some runs). `open_unlocked` on false claims the
  settle slot back (`compare_exchange(block + 1, 0)`), decrements `SETTLE_N`,
  takes `UNSETTLED`, and returns `Unlocked::Declined`; the blocked path
  retries the change instead of settling a failed open as done. Our
  equivalent of their `OPEN_DONE` is the settle queue entry, so "do not set
  OPEN_DONE" maps to "drop the queue entry". Their `TOLD.clear(other)` has no
  analog here: our `open_unlocked` tells no other view (BESIDE is the write
  tell and stays; PUBLISHED stays cleared).
* `guarded_all` keeps its ARMING exclusion (RINGBOOK-REVIEW-1 P0-1); not
  touched.

## Invariant now kept

A block whose read-only protection change completes while an opening for
writing is in flight (`VICTORY_OPEN_UNLOCKED`, or a fault's opening under
the split) is made writable again and left out of `PROTECTED` and the
guards' notes, so a settle cannot leave it read-only with `PROTECTED` clear.

## Test

`protect_here_restores_block_when_opening_races` (watch.rs, tests module):
two views of one block, `OPENING.claim(b)`, `protect_here` under the guards'
lock. Without `reopen_if_opening` the block stays in `g.protected` and in
`g.clean` and `one` is read-only (the test fails); with it the block is
writable and out of both notes and `PROTECTED`.

TODO(verify): check.py line and the single-test mutation run.

## Verification (done)

check.py (alone, base 4030004c9; the worktree also held the onion agent's
uncommitted files, hence `+dirty` and the extra groups):

`- 17:00 CHECK build-ringbook 85f9a2bf2+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 159/0; smoke 336/0; card_steps 24/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-165517-build-ringbook.log`

lock group is 159/0 (was 158/0 before this commit): the new test passes.

Single test, `--test-threads=1`:
`watch::tests::protect_here_restores_block_when_opening_races ... ok`
Mutation: the `reopen_if_opening` loop dropped from the whole-range branch
of `protect_here`; the same command then fails with
`left out of the guards' notes` (watch.rs:9682). watch.rs restored to the
commit; the test passes again.

After the check, the onion agent committed 4161445d4 on top of 85f9a2bf2 in
the same worktree (its own files only; `git diff 85f9a2bf2 --
crates/victory-gpu/src/watch.rs` is empty).

## Residuals (I_Lim unless measured otherwise)

1. Window left open: if the opening's own `OPENING.clear` in
   `open_alone_finish` happens after the read-only change completed but the
   read-only change is observed after that clear (the two VirtualProtect
   calls are not ordered by anything we hold), `reopen_if_opening` no longer
   sees `OPENING` and the block stays read-only. The window is now the tail
   of one protection change plus a clear, not the whole change; closing it
   needs an ordering token between the opener and the guarder (I_Lim: cost).
   Same shape as the PR's.
2. `arm_run`/`Arming::finish` (VICTORY_GUARD_OUTSIDE, off by default) sets
   `PROTECTED` and notes the blocks before the protection change outside
   the lock. The same race has the same shape there; PR457 does not cover
   it and this port does not either. The ARMING bits keep such blocks out of
   `guarded_all` and `protect_alias` re-checks `armed_with_aliases`, but an
   `open_unlocked` that claimed `SOLE` before the arm started is not
   excluded. U_Lim until counted in a run.
3. The failed-open path (`open_alone_finish` false) still clears
   `PROTECTED` (as before) and now leaves the block in `g.protected` (no
   settle). If the locked retry cannot open it either, the block stays
   read-only with `PROTECTED` clear and g.protected holding it: the fault
   path can still gather and retry it, unlike a settled block, but this
   path was not exercised (VirtualProtect RW failing on a block we just
   made read-only is not reproducible here).
4. Not built: no switch. The change is on the OPENING paths only; with
   `VICTORY_OPEN_UNLOCKED` off and `guard_lock_split` off, `OPENING` is
   never set, so every new branch is two loads of a bit and false. Byte
   path unchanged. The old path is claimed byte-identical, not proven by a
   run (no exe built).

## Sources used

Code graph not queried for this port (single-file fix named by the brief);
foxhound PR patch read directly; our watch.rs read with line numbers from
the code graph anchors (docs/anchors/CODEBASE_MAP.md is not needed for
watch.rs). Kit not relevant: this is Windows protection bookkeeping, the
console contract (a title store never traps) is kept by the previous code
in both paths. No kit text copied.