# COPYBACK-COUNT-REVIEW-1: independent review of the coherence-traffic COUNT stage

Review only: no cargo, no game, no commit, no push. I did not write the diff. Target: commit
`eb03fef6e` on `max/cbcount`, worktree `build-cbcount`, from `604a25b00`. Read W\CONDUCTOR.md
(reachability, vacuous zero, the refuter's questions), W\COPYBACK-COUNT-1.md (author note), the
spec W\COPYBACK-SRE-REFUTE-A.md and W\COPYBACK-SRE-REFUTE-B.md, and every touched file in the
worktree (line numbers below are the worktree's, confirmed with grep, not the older graph
snapshot). Lenses: reachability, vacuous zero, locks/behaviour, and whether the tests can fail.

Labels: CODE = read in the worktree; MEASURED = a number in a cited run (run 162631, VOID for
timing); DERIVED = arithmetic; GUESS = not established. Limitation classes per CLAUDE.md:
H_Lim / I_Lim / U_Lim. Nothing here is declared hardware-impossible; every DO NOT is a cost/risk
or correctness finding.

## Verdict

**DO NOT RUN as built.** One P0 (ON self-deadlock on the copied lock, which hangs the submitting
thread on the first write-watched refresh), one P1 (C2 blocks the submit path on journal/owned
locks, contradicting the "try_lock/try_read only" claim), one P1 (the (a) observer has no
positive control at the real path and its per-page "taken" is biased high, so (a) can read a
vacuous low/zero). The design intent and the counter arithmetic are sound; the fixes are small
and local. After the P0 and the two P1s are fixed and re-gated, the stage is OK TO RUN.

OFF is byte-identical and ~zero cost (Q1 passes). The deadlock is ON only, so this verdict does
not touch the shipping default.

---

## Q1. OFF: byte-identical and ~zero cost

**Yes.** Every hook's first statement is a short-circuit on `crate::cbcount::on()`
(cbcount.rs:74, a `OnceLock::get_or_init`: one acquire load after the first call; no lock, no
allocation, no clock, no atomic add, no kernel call). The four reason tags are unconditional
calls to `reason_scope` (shadow.rs:8227, 8414, 8546, 8798), but off they return
`ReasonGuard { armed: false }` and touch no thread-local (cbcount.rs:141-166); the guard's `Drop`
is a no-op. `cbcount_whole` returns at its first line (shadow.rs:8817, before `Instant::now()` at
8828). The guard-site hook is inside `if crate::cbcount::on()` (shadow.rs:6806-6811). `retire`,
`note_alias`, `alias_split`, `note_fetch/put/compare`, `note_submit_wait`, `line` all return
early or are unreached when off. No evaluation order or short-circuit on the production path is
changed: the inserted lines are `let _reason = ...;` or a call that returns immediately, placed
before existing statements, never inside a condition.

One caveat, not a defect: `on()` is read once per hook, and `OnceLock::get_or_init` is an atomic
load, so "~zero" is right (nanoseconds), not literally free. Fine for a count arm.

## Q2. ON: can a hook change behaviour

**Yes, fatally: P0-1.** See below. Apart from that:

- C1b reads title memory a second time (shadow.rs:8848, `host::copy_mapped(..., title_dst=false)`).
  It reads what the refresh reads whole just after, so it is mapped and cannot fault where the
  refresh itself would not. It does NOT touch `GetWriteWatch`: `watch::cbcount_writes`
  (watch.rs:2122) reads the journal, `owned`, `published` only, no kernel call, no reset, no
  mutation. Minor: `copy_mapped` with a title source calls `readcensus::record` (host.rs:16332),
  so the extra read inflates `VICTORY_READ_CENSUS` when that diag is on. Hold the census off, or
  note it.
- C2 (`cbcount_alias`, shadow.rs:8892) reads `BUFFERS`/`LOOSE` with `try_read`, and `copied` /
  `pending` / `card.dirty` with `try_lock` (8898-8975). `GetDesc` on two live resources is a plain
  query. But its journal read `watch::cbcount_writes` is BLOCKING (`owned()` takes `OWNED.read`,
  watch.rs:536; `journal()` takes `JOURNAL.read`, watch.rs:642), see P1-1.
- C3 side table: `ALIAS_TABLE` is a leaf `Mutex`, `try_lock` at populate / read / retire
  (cbcount.rs:285, 305, 355). No blocking, no deadlock.
- `note_submit_wait` (host.rs:7179) is atomics only, inside `relay_wait` beside the existing
  atomics. `note_fetch/put/compare` are atomics. `retire` is `try_lock`.
- Shared state: the counters and `ALIAS_TABLE` are the arm's own; no title memory is written, no
  refresh source / send / landing / guard decision is changed. The only production read added is
  the title read in C1b.

Lock order: `cbcount_whole` reads the journal (released) and then takes `copied`, so the two
guards never overlap; `cbcount_alias` likewise releases the journal before its `try_lock`s. No
new copied-while-journal inversion. The P0 is re-entrancy, not order.

### P0-1. ON self-deadlock: `cbcount_whole` blocks on `self.copied` while the refresh already holds it

- `cbcount_whole` takes `self.copied.lock()` (blocking, `unwrap_or_else`) at **shadow.rs:8830**.
- It is called from `copy_now_one` at **shadow.rs:8666**, which is reached by
  `copy_as` (8622) -> `copy_now` (8640) -> `copy_now_one` (8657).
- The real refresh path is `update` (8020) -> `update_around` (8050) -> `update_free` (8180) ->
  `copy_stale` (8191 / 8205). **`copy_stale` takes `self.copied.lock()` at 8299-8311 and holds the
  guard across `self.take_all(...)` at 8338**, and only releases it after (`copied.took_whole`
  at 8343).
- `take_all` (8355) calls `self.take` (8514) -> `take_now` (8527) -> (keep_stores=0 else branch,
  8546) -> `copy_as` -> `copy_now_one` -> `cbcount_whole` -> `self.copied.lock()`.
- Small runs (`bytes < 1 MiB`, 8358): same thread re-locks a non-reentrant `std::sync::Mutex` =
  deadlock. Large runs (8355 fanout via `wide_each`, 8379-8390): the parent holds `copied` and
  waits for the workers, each worker blocks on `copied` in the same hook = deadlock.
- Reachability: this is the shipping refresh of a write-watched copy with writes left, exactly the
  population C1 exists for (the 219.8-227.7 whole runs/frame measured in run 162631 are these
  `copy_now_one` calls). The first such refresh under `VICTORY_COPYBACK_COUNT=1` hangs the game.

Why the tests miss it: the C1 execution test drives `copy.take(...)` directly
(shadow.rs:13639 onward, `copy.take(wc, wc + PAGE, true)`), which is `take -> take_now -> copy_as`
without `copy_stale`, so the `copied` guard is not held and the deadlock cannot occur. The unit
tests call `count_whole` / `alias_split` directly. No test enters through `update()`.

Smallest fix: never block here. The holder is `copy_stale`; have it capture the per-page last-copied
askings (it already has `copied`) into a `crate::cbcount` thread-local snapshot before `take_all`,
and have `cbcount_whole` read that snapshot; fall back to `try_lock` for the `resend` caller
(shadow.rs:8800, which does not hold `copied`), and on `WouldBlock` count the whole range as
no-observation (not as taken=0, which would turn (a) into an over-count). Add the test that would
have caught this: drive `update()` (not `take`) with the arm on and assert it returns.

## Q3. Reachability under the launcher config (keep_stores=0, MAP_DECOUPLE=3, GUARD_OUTSIDE=1, REFRESH_FROM_WRITERS on)

Assuming P0-1 is fixed, so the path completes:

- **C1 reasons: reachable.** The whole-send funnel `copy_now_one` executes (MEASURED). RefreshWhole
  (8546) is the keep_stores=0 branch, hit on every such refresh. LandingUnnoted (8414) only when
  the landing echo applies. UpdateFreeWhole (8227) only when the write watch cannot answer;
  under GUARD_OUTSIDE=1 that branch is the fallback, so it can be a small population, not a
  vacuous one. Resend (8798) only on the `ub_left` resend path. Any whole send that bypasses all
  four tags shows as `untagged`, which the line prints; that is a coverage reading, not a silent
  zero.
- **C1 (a) title-written: VACUOUS-ZERO RISK (P1-2).** It is reachable only where the journal
  tracks the range (`cbcount_writes` returns `covered`, watch.rs:2122-2132); where it does not,
  the bytes go to `no-observation`, which the line prints. So the zero is interpretable ONLY if a
  reader checks the no-observation column every frame. With MAP_DECOUPLE=3 / GUARD_OUTSIDE=1 the
  whole-send ranges can be largely untracked, so (a) can read near-zero with a huge
  no-observation share, which is no-observation, not no-write. There is no positive control that
  (a) fires from the journal on the real path (see Q5).
- **C1 (b) value-differs: reachable** (the execution test proves `b >= 4` via `copy_now_one`);
  caveat in Q4. The (b) compare runs and its self-cost is printed.
- **C2: reachable** (guard fires; MEASURED 39-42 MB alias in run 162631 with REFRESH_FROM_WRITERS=1).
  Busy folds into the Busy kind (the `None`-equivalent), preserving the guard's conservative
  direction. A busy-dominated reading is INCONCLUSIVE, as the note says.
- **C3: population reachable, attribution possibly partial.** `note_alias` fires wherever the
  guard fires, so `declared` > 0 (not vacuous). The fetch/put/compare reads are the relay path,
  which is the default (hold relay at its default for the run, as the note says). The side table
  is retired per flight at `copy_back_done` (host.rs:10783), and `prepared()` (shadow.rs:2715) is
  the same submission numbering as `flight.number` (set by `preparing`), so retire matches the
  declare tag. A zero attribution with `declared` > 0 and `table-busy` 0 is real "no alias-guarded
  fetch/put", not no-observation.

## Q4. Is C1(b) comparing against the last-SENT bytes, or something already changed?

Partly mislabelled, but NOT blind. `cbcount_whole` runs at the top of `copy_now_one`
(shadow.rs:8666), before the copy overwrites the CPU mirror, so `self.data` (R3) is not overwritten
by this refresh. But R3 is not purely "last sent": the landing's `merge_piece` (shadow.rs:2808-2818)
writes `*h` back into `held`, i.e. into `self.data`, and `card_merge_relay` (9510, `held` mutable at
9525) does this for the bytes the card wrote. So after a landing, R3 holds the card-current bytes,
not the last-sent bytes. The compare is therefore "title-now vs (last sent merged with landed card
bytes)", which is close to "title vs the card's current side", which is actually the right baseline
for a changed-dword send. Crucially it is NOT overwritten by the title (title writes go to R1 =
title memory, never to R3), so the compare is not blind to title writes. The defect is the DOC and
the line label: they say "what the last send uploaded" and give X->Y->X examples that assume R3 =
last sent. Fix: print it as "title vs the card's CPU-side content (last sent, advanced by landings)"
so a reader does not read it as last-sent. Also confirm the run has no landing racing the compare on
the same range (the refresh's ranges hold no shader write, so landings should not write them; state
this in the note). No guard change needed.

## Q5. Do the tests fail on a broken counter? Missing plants

The two plants the author ran are real and did catch their mutations (commit note, and the check.py
17:38 line: `cbcount 9/1` / `unified_back 6/1`, both restored). But:

- **P1-2 (missing):** no test proves the (a) observer fires from the journal on the real path.
  `c1_title_written_and_value_diff_populations` calls `count_whole` with a hand-fed
  `title_written=4096`; it tests the arithmetic, not `cbcount_whole`'s journal-derived (a). Add a
  test that marks a page written in the journal (the way `copy_stale`/`update` does) and asserts
  `title_written > 0` through `copy_now_one`, plus a must-fail that removing the
  `write > taken` branch zeroes it.
- **P0-1 (missing):** no test enters through `update()` with the arm on, so the deadlock, and any
  future lock regression, is invisible. This is the one reachability test that matters most.
- **P2 (missing plants):** the note lists five must-fail mutations but only A (drop the (b)
  accumulation) and B (drop the authoritative gate) were run. The C3 "clear the table per frame
  instead of per flight" mutation was not run: `c3_alias_split_late_and_retire` calls
  `retire(10)` directly and asserts the entry is gone, but there is no per-frame clear call, so
  the mutation has no failing test. Add a plant that clears on frame and asserts the late
  attribution test fails, or delete the claim. The funnel-drop and reason-tag-drop mutations are
  covered by the `include_str!` site pins (`the_production_hooks_are_wired`), which is acceptable
  but should be named as such.
- C2/C3 execution is pin + logic only (live device/relay needed); the note says so and defers the
  firing confirmation to the run. Acceptable for a count arm, provided the run report states which
  C2/C3 figures actually moved.

## P1-1. C2 claims "try_lock/try_read only" but takes blocking journal/owned read locks on the submit path

`cbcount_alias` (shadow.rs:8892) is called at the alias guard (6809) for every alias-guarded piece
(~600-700/frame, MEASURED population) on the submit/prepare path, and it calls
`watch::cbcount_writes` (watch.rs:2122), which takes `owned()` = `OWNED.read()` (536),
`published()` (atomics, fine) and `journal()` = `JOURNAL.read()` (642). These are blocking. If the
submit thread ever holds `JOURNAL` write or `OWNED` write across `unified_pieces` (the write path
`wrote`/`owner_wrote`/`own` take `journal_mut`/`OWNED.write`, e.g. watch.rs:557, 1186, 1262), this
is a self-deadlock; I could not prove the submit thread holds them there, but I could not rule it
out either, and the design explicitly promised it does not take blocking locks here. At minimum it
adds submission-critical-path stalls (contending the refresh's journal writer) under the arm.

Smallest fix: add a `try_read`-based variant (`try_owned`, `try_journal`) used by `cbcount_writes`
that returns `covered=false` (no-observation) on `WouldBlock`, and use it from `cbcount_alias` (the
C1 path can keep the blocking read, it is off the submit critical path). Re-state the claim to match.

## P2 findings

- **P2-1 (a) taken is biased high.** shadow.rs:8832-8834 uses
  `copied.pages.get(p - base).copied().unwrap_or(0).max(copied.ranged(from, to))` per page.
  `CopiedState::ranged` (shadow.rs:67) returns the max asking of a whole-taken range CONTAINING the
  query; applying it to every page over-states "last copied", so `write > taken` fails more often
  and `title_written` undercounts. Use the per-page `copied.pages[p]` alone (plus a single
  whole-range `taken` only if the whole-range take semantics are what you mean), and label it.
- **P2-2 (allocation/latency):** `cbcount_whole` allocates a `Vec` per whole send
  (cbcount_writes' `writes`, `taken`, `SCRATCH` resize, `changed_runs`), ~226/frame. This is the
  count-arm self-cost, already printed; confirm the run's `C1b compare self-cost` stays small
  enough to read, and keep the arm out of any timing claim (the note does).
- **P2-3 (readcensus):** the C1b extra title read records into `readcensus` (host.rs:16332) when
  that diag is on; either set the census off for the count run or note the inflation.
- **P2-4 (label):** Q4. Print (b) as "title vs card CPU-side content (last sent, advanced by
  landings)", not "what was last sent".

## What I tried to break and could not

- **OFF byte-identical / zero cost.** Every hook is a short-circuited `on()`; the reason guard is
  inert off; no production line changes order or short-circuit. Could not break.
- **Counter arithmetic and formatting.** `changed_runs` returns `(offset, length)` and the code
  sums lengths (shadow.rs:8868), correct after the in-build fix; the line's percentages and the
  coverage columns are internally consistent. Could not break.
- **C1 coverage control.** All whole sends funnel through `copy_now_one` (8666) and `resend`
  (8800); the reason split sums to the total and `untagged` is visible. Could not break (given the
  path completes).
- **C2 busy/None conservatism.** Busy folds to the Busy kind, never to "not shared"; the guard's
  decision is unchanged. Could not break.
- **C3 per-flight retire identity.** `prepared()` and `flight.number` are the same submission
  counter; retire matches the declare tag. Could not break.
- **The C1b baseline is not title-overwritten.** Landings write R3, not title; title writes do not
  reach R3. Not blind (only mislabelled). Could not break the blindness concern.

## What I did not check

- No cargo, no game, no A/B, no commit. I did not run the tests; I read them and the diff.
- I did not trace the full submit lock context to prove or disprove the C2 self-deadlock (P1-1);
  I proved only that it uses blocking locks on the submit path.
- I did not measure the (a) coverage share or the C1b compare cost in a run (the count run must
  report them).
- I did not re-open the kit; contract classes are taken from the two refutes and checked
  paraphrases, not re-walked.
- The deadlock is code-reading, not observed: no game was run. It follows from `std::sync::Mutex`
  re-entrancy and the `copy_stale` guard lifetime at shadow.rs:8299-8343, which I read in the
  worktree.