# RINGBOOK-REVIEW-1: independent review of ring-book stage 1 (max/ringbook 7174fd8a8, diff c98882eb2)

Documents only: no build, no run, no cargo, no commit, no push, no subagents.
Reader: not the author. Date 2026-12-02.

## Verdict

**RUN WITH CHANGES.**

- The **check** build (counts only, nothing changes in the refresh) may be run
  after P1-1 and P1-2 are answered: the hooks are installed in check mode too,
  so the crash and cost findings apply to it.
- **`live` is DO NOT RUN.** Two P0s below break the note's central claim,
  "why live cannot lose a write silently" (RINGBOOK-1.md, The safety net).
  Live must stay unset until both are fixed and each has a failing test.

Stage 1's own deliverable, the counts, is worth the check run. The live path
as built is not the thing the counts would justify.

## Sources used

- graphify-notes: used (topic ring/epoch/reuse/tell-miss). The notes graph has
  the reference doc's runs (r1check2-rreads9, rtold1-5) and the prior epoch
  refutes.
- graphify-code: used. The worktree has no `graphify-out/graph.json`; I queried
  the snapshot `docs/graph/src-current` (c651a290e), which predates this commit,
  so it cannot show `ringbook.rs`/`ringhook.rs`. The new code was read directly
  in the worktree; the graph only confirmed the surrounding call path
  (`shadow::update_free`, `watch::writes`).
- graphify-kit: used. The kit has no statement about this upload ring (it is
  title-internal memory and a host-side book); the console contracts that
  matter are CP-A25 and WT-A19 (below). Nothing here is a console guarantee,
  so the kit is silent and this review labels the change CODE/host.
- Exa: **not connected.** No web source was used.
- Code read in the worktree: ringbook.rs, ringhook.rs, callhook.rs,
  shadow.rs (update_free, copy_stale, stale_runs, update), watch.rs
  (writes, journal_now, PROTECTED/ARMING/PUBLISHED, the VEH, guarded_all),
  host.rs (submissions, STARTED/FINISHED stores), tls.rs, run.rs, lib.rs.
  Contract rows: docs/contracts/CP.md CP-A25 (duty line), WT.md WT-A1/WT-A19.

## Contract map (rule -> what the change does -> state)

| Rule | What it says (own words) | The change | State |
|---|---|---|---|
| CP-A25 (duty) | No bookkeeping of ours may lose a title write made before the submit call. | `live_pages` replaces the watch's answer for a range inside one booked chunk. | **BREAKS in two windows** (P0-1, P0-2). |
| CP-A25 (freedom) | A write after the call need not be seen. | The copy-at-prepare race is inherited from the watch path; not new. | Kept. |
| WT-A19 | Every write before the submit call is in the journal before the work reads it. | Live skips the journal for its range; the book's spans stand in. | **Not kept** while P0s stand; the spans are not a journal. |
| WT-A1 | A title write never faults or waits (console guarantee). | Guards still open on fault; the book adds no wait. | Kept (host-side; the guest still faults, as today). |
| MEM-5 (CP-A7 row) | A write between the decision and the copy is seen by this or the next submission, never lost. | The named-late-write case can be lost (P0-2). | **Unproven, likely broken** for live. |
| Kit | Silent on the ring (title-internal, host book). | n/a | SILENT. |

## P0 findings

### P0-1: `guarded_all` says guarded while the guard is still being armed, so a write in that window does not fault

`live_pages` trusts a range only while `watch::guarded_all(from, to)`
(ringbook.rs:556, watch.rs:2979-2981). `guarded_all` is `PROTECTED.all(...)`.
`PROTECTED` is documented as "read-only by our hand, **or about to be**: set
under the guards' lock ahead of the protection" (watch.rs:2320-2325), and the
arming is tracked separately in `ARMING` (watch.rs:2327-2333). `arm_run` sets
both bits **before** the protection call (watch.rs:4754-4763), and the code's
own comment says exactly what that means: a block "noted clean, and may be
writable still. Taken for unwritten now, a write that lands before its guard
stands would be in nobody's copy" (watch.rs:4770-4773).

Concrete sequence (CODE):
1. Another asking (any shadow's `watch::writes`) is arming the ring block:
   `PROTECTED` set, `ARMING` set, page still writable.
2. The submit thread's refresh for a ring range calls `live_pages`; the chunk
   is booked, no miss, `guarded_all` reads all `PROTECTED` true -> takes the
   book's pages and skips `watch::writes` (shadow.rs:7601-7609).
3. The title thread writes a byte in that range before the protection lands.
   No fault, so `note_guard_write` never runs (watch.rs:7443-7449).
4. `copy_stale` either reads before the write or does not name the page; the
   watch is not asked; nothing counts the loss. CP-A25 duty broken.

Smallest fix: in `guarded_all`, also require no arming, i.e.
`PROTECTED.all(...) && !ARMING.any(first, last)` (both statics are local to
watch.rs). Better, expose the watch's own `settled`/`published` state and use
that; `published()` already means "read-only, clean, and the journal holds
every write from before it". A test must fail without the change: set
`ARMING` for one block of the range and assert `live_pages` returns `None`.

### P0-2: a page named by a span is copied once, and a fault inside a span does not mark the chunk, so a later write to it can stay stale

`live_pages` returns the pages with the **span's** asking
(`Chunk::pages`, ringbook.rs:172-193; `Some((asking(), pages))`,
ringbook.rs:574-577). `copy_stale`'s `stale_runs` copies a page only when the
page's stamp is greater than the shadow's last copy stamp
(shadow.rs:116-181, condition `taken == 0 || write > taken`), and stamps the
page with `now` after the copy. So for the life of a span, a page is copied at
most once: after the first copy, `write` (span seq) is below `taken` (copy
stamp) forever. A new top span re-opens only the part the top moved over.

The safety net does not cover this: `note_guard_write` marks the chunk only
when no span names the address (ringbook.rs:538-543). A fault **inside** a
span increments `guard_hits` and leaves `misses == 0`, so `live_pages` keeps
trusting the chunk (ringbook.rs:564). The note's claim "a miss therefore falls
back to the watch for that span" is true for misses and false for named late
writes, which the reference doc's own rlag/rleft runs show are a large share
(writers +0x378fb, +0x4d9f38b fell out only at lag 3: "their misses were late
writes").

Concrete sequence (CODE):
1. Chunk B is booked; the tell names [top, end) at seq 5.
2. A refresh of range R inside B copies page P (named at seq 5) and stamps
   P with the live asking N (N > 5).
3. The title writes P again within the same span (a small ring buffer packed
   into the same 4 KiB page as an earlier one; a late writer; a pool tail).
   The page is read-only, so it faults; the span names P, so `guard_hits` rises
   and the chunk is not marked. The fault opens P.
4. Before R's next refresh, another asking re-arms P. That is one of:
   another shadow whose range shares the 4 KiB page (buffers are packed);
   memory.rs:554 / texture.rs:1404 asks; or the mirror's up-direction ask,
   which the reference doc says asks the write watch around the ring today.
5. R's next refresh: `guarded_all` true, no miss, P named with seq 5 < taken
   N -> not copied. The watch is never asked for R; P stays stale for every
   later submission. No counter says so (`guard_hits` is not a fallback).

Smallest fix (stage 1): make **any** guard fault in a booked chunk mark it,
not only an unnamed one. Keep `guard_hits` as the statistic, but also set
`misses` (or a `touched` flag) so `live_pages` falls back. This is one line in
`note_guard_write` and it makes live safe by construction: a chunk with any
write after it was guarded is refused until it is retaken. It will drive
`asks_avoided` near zero for chunks the title writes (most of them), which is
the honest stage-1 answer; the alternative (re-copy every named page at each
refresh) is the lag-class cost the doc already measured as a loss (42 MB
told, 45 MB more copied, rplay1).

A second, independent widening: `live_pages` requires only that some page of
[from, to) is named (`pages.is_empty()` check, ringbook.rs:569-573), not that
every page is. A written-but-unnamed page that did not fault (written while
open, through an alias, or before the guard) is not copied and does not mark
the chunk. Smallest fix: require `pages.len()` to equal the number of pages
of [from, to); otherwise fall back.

## P1 findings

### P1-1: the give-back chain is dereferenced without validation

`give_before` reads `r8` as a node pointer and follows `node+0x38`, reading
`node+0x10` at every step, bounded only by 64 iterations (ringhook.rs:221-237,
`read_u64` at 120-124). A call of the hooked site (+0x1f75eb0, +0x24749d0)
with anything but a chunk chain in `r8`, or a chain whose `+0x38` is not a
next pointer, dereferences an arbitrary address in our hook and crashes the
title. The comment acknowledges the other list but bounds only the count.
Fix: a safe read (the VEH already knows `safecopy::failing_exit`; there is no
public safe-read helper yet, so add one) for both fields; or validate each
node lies in a mapped range and stop on the first that does not. This risk is
present in check mode, so it gates the check run too.

### P1-2: the hook sites are not pinned by a test, and the check line is a placeholder

- The nine ringbook tests drive `chunk_taken`/`allocator_state`/`writer_left`/
  `live_pages` directly. `ringhook.rs` has no test at all. A wrong offset,
  wrong register (`rcx`, `r8`, `rax`) or wrong field pair passes every test.
  This is the PACE-COUNT-REVIEW-1 P1 class ("tests drive Count directly,
  unwired hook passes"). Smallest fix: one test that calls the `extern "C"`
  after-routines with a synthetic state (like
  `the_tell_records_where_the_top_moved` already does) and one that drives
  `slow_before`/`slow_after` with a fake `Regs` and a fake stub slot, asserting
  a chunk is booked and the caller's return address is restored. The callhook
  tests already cover the thunk; the wiring is what is untested.
- RINGBOOK-1.md line 132 still holds the literal `<<CHECK-LINE>>`. The board
  line at 11:48 does report the run: "check.py vs 4030004c9 NO NEW FAILURES
  (652 passed, 8 groups)", so the check did happen (CODE, board). The note
  itself should carry the tool's own line, not a paraphrase, and the literal
  placeholder should go; a later reader of RINGBOOK-1.md alone cannot tell the
  check ran. The wiring-test half of this finding stands independently.

### P1-3: the verification of the sites is outside the repo and cannot be checked here

The six offsets and register conventions are asserted from offline
disassembly of the title image (RINGBOOK-1.md, Verification). I did not open
the image (forbidden scope), so I can neither confirm nor refute: that `rcx` is
the allocator state at both slow paths, that `rax` at the take return is the
node with base at +0x10, that `r8` chains chunk nodes at both give-backs, or
that +0x325b4f0's prologue is `41 57 41 56 41 55`. The scanner makes a wrong
prologue safe (it refuses), but `41 57 41 56 41 55` is three pushes and is not
distinctive; a different build with the same pushes at those RVAs would be
patched. The claim "a different build skips the hook instead of patching it"
is therefore GUESS, not CODE. The real guard is that we run one title build.

## P2 findings

- Epoch boundary and semantics. `reader > finished_now()` (ringbook.rs:315,
  349) is correct only if `FINISHED` is the newest **finished** submission.
  host.rs:761 says "the newest of which all before it have finished too"; if
  that wording is the truth, `reader == finished` is not known finished and
  the test must be `>=`. The burial code (`landed_ticket = FINISHED - lag`)
  implies FINISHED itself is finished, so `>` is probably right (CODE), but
  the two documents disagree and no test pins the boundary. Add a boundary
  test with the intended answer and fix the host.rs wording.
- `epoch_violations` is blind to chunks read through the watch (a fallback
  records no reader) and to the context-local release (+0x144da9f80) that is
  not one of the two hooked give-backs. A zero does not prove zero
  reuse-before-read; the log line must say so.
- The live path does not update `self.watched` (stays 1 instead of GUARDED)
  and skips the diagnostics `copystat` Checked/Unchanged adds
  (shadow.rs:7604-7609 against 7617-7629). The frame line will under-count
  copies in live mode.
- `Chunk::epoch` is written and never read (ringbook.rs:138, 307-318). Dead.
- `asked()` parses `VICTORY_RING_BOOK` by hand (ringhook.rs:87-97) while
  `launch_var!` only declares it (no registry getter). Keep the accepted
  values in one place or the switch listing will drift.
- `tell()`'s per-submission dedup is a single global `LAST`; when
  `submissions().0 == 0` (before the first submission) it repeats on every
  refresh. Harmless, but the "once per submission" comment is not true then.
- The `take` hook uses one pool chunk-size global (+0x75df1cc) for every take
  of the shared pool. Ring bases are filtered by `chunk_len`, so a foreign
  pool is ignored, but a ring-adjacent chunk of another size would be booked
  with the wrong length; `base + usable > ring end` is the only guard.
- `writer_after` pops with `unwrap_or(default)` and writes the slot only when
  `ret != 0` (ringhook.rs:279-302). A desync (an exception or a return that
  bypasses the stub) would write a stale return address; the entry/after
  pairing has no test. Low likelihood, high cost.
- Hook cost is unmeasured. The writer is about 3,700 calls a frame; each call
  now runs two thunks (8 GPRs and 6 XMM saves each way) and two Rust calls
  with a `Vec` push and TLS reads, plus the take/slow hooks. `tell` itself is
  cheap here (only the remembered states, no slot-pool byte maps), so it is
  not the doc's 4-7 ms tell. The check run's frame time still means nothing
  (the author says so); the hook cost needs its own counter before any perf
  claim.
- `live_pages` only fires for a refresh range wholly inside one 128 KiB
  chunk (`find_holding`). Count the refreshes it declines for that reason; if
  most ring refreshes are larger, `asks_avoided` will be misleading without a
  denominator.
- The take of a chunk the book still holds resets it, so the reused chunk's
  old spans are never read (ringbook.rs:309-318) (CODE, correct). But a
  give-back that the book misses leaves `given_back` false; the reuse path
  then counts the violation only if `reader > finished` (correct) but the
  chunk's reuse is detected only at the next take, as the note says.

## Tests and must-fails

Present and correct as far as they go: `off_changes_nothing`,
`a_told_span_is_the_written_set`, `a_miss_falls_back_to_the_watch`,
`a_give_back_before_the_readers_fence_is_counted`,
`a_reuse_before_the_reading_submission_finished_is_counted`,
`the_tell_records_where_the_top_moved`, `a_chunk_given_back_is_not_read_live`,
`check_compares_the_book_with_the_watch`, `the_three_arrays_are_three_tags`.

Missing must-fails:
- P0-1: arming block + `live_pages` -> must return `None`; today it returns
  `Some`.
- P0-2: a named page copied once, a later guard fault inside the span, and a
  second `live_pages` -> must copy again or fall back; today it returns the
  span unchanged with the page untrusted-named.
- Partial coverage: a range with one named and one unnamed page -> must fall
  back.
- Epoch boundary `reader == finished` with the agreed semantics.
- The hooks: no test drives `ringhook`'s routines, so a mis-wire passes.
- `off_changes_nothing` asserts four counters only; assert the whole
  `Counters` is default.

Positive controls: the off test does not need one (counters start zero), but
the fallback tests need a positive (a) and negative (b) case: `a_miss...` has
the negative; add the positive that without the miss the same range is taken
(it is `a_told_span...`, but the two are in different tests; a single test with
both would pin the switch).

## What I could not break

- Off path. `ringhook::install` returns before reading anything when the env
  var is unset (ringhook.rs:309-314); the title's bytes are untouched; the
  only old-path delta is one relaxed `on()` load in `update_free` and one per
  write fault in the VEH. The off test passes, and the shadow changes are all
  inside `if on()`.
- The thunk mechanics (callhook.rs:58-91): I traced the push order against the
  `Regs` layout (r11 lowest .. flags), the `0x88` frame, the `lea rcx,[rsp+0x88]`
  pointing at the return address, xmm0-5 saved above the callee's shadow
  space, and the stack alignment: entry rsp = 8 mod 16, eight pushes -> 8,
  `sub 0x88` (8 mod 16) -> 0, so the `call` is 16-byte aligned. The after
  stub reuses the popped return slot (`lea rdx,[rsp+0x38]` = E), restores rax
  and xmm0, and returns. It holds for a normal entry with a `ret` exit.
- The prologue scanner refuses rip-relative, branch, call, short, and
  multi-prefix forms (callhook.rs:187-270). Re-running the copied prologue
  after restoring rsp is equivalent, including a stack-argument read.
- The allocator bookkeeping math: `base = top - left` (saturating), the first
  look names [top, end), a moved top names [top, old top), over-telling is
  safe for a copy, and a base not in the ring is ignored. `chunk_len` refuses
  a chunk that would pass the ring's end.
- The take/give-back safety: base 0 or len 0 skipped; non-ring bases ignored;
  a give-back marks the chunk unusable for live; a reuse resets it.
- The epoch reading is the submission being prepared: `STARTED` is incremented
  at host.rs:11904 before `shadow::preparing`, which is the prepare phase, so
  `submissions().0` is the submission a live copy serves. The reuse check's
  comparison is safe under the reading that FINISHED is the newest finished
  (burial uses it that way).

## What I did not check

- The title image bytes, the six offsets, the register conventions (outside
  the repo; scope forbids opening the image). P1-3.
- The true frequency of both P0 windows: the arming window and the re-arm
  before a range's next refresh. Neither has a counter. A run cannot show them
  until one is added (proposal: count `guard_hits` on a chunk whose page was
  already copied, and count `live_pages` refusals by reason).
- Whether the ring's pages are aliased, and whether an alias write is seen by
  the watch's PUBLISHED fast path. That is a pre-existing hole (the
  `refresh_check` comment names "a write through another view"), not
  introduced here, but live removes the ask that might otherwise have caught
  it, so it should be stated in the live design.
- The hook cost and the tell cost in a run (no run allowed here).
- The words-array field (+0x918) at runtime. The reference table calls +0x90c
  a down cursor and does not list +0x918 among the live counts; the brief says
  +0x918 is the words count. If it is a cursor, the words array is either
  over-told (safe) or never told (misses, safe but the coverage number moves).
  The check run's per-array counters would settle it; none exists yet.
- Non-Windows builds: `shadow` and `watch` are `#[cfg(windows)]` (lib.rs:114,
  146), and `ringbook` is windows-only, so no break.
- The `check_range` cost is bounded: it runs only when the range lies in one
  chunk (`find_holding`), so at most 32 pages per side; the O(n*m) loops are
  small. I withdraw the O(n*m) concern I would otherwise raise.

## Smallest change set, in order

1. P1-1: safe read in the give chain (also gates the check run).
2. P0-1: `guarded_all` also excludes `ARMING` (one line in watch.rs), with the
   arming must-fail.
3. P0-2: any guard fault in a booked chunk marks it (ringhook `note_guard_write`
   keeps `guard_hits` but sets `misses`), and `live_pages` requires full page
   coverage; must-fails for both.
4. P1-2: put the real check.py line in RINGBOOK-1.md (the board has the
   result); two hook-wiring tests.
5. Then the check run (counts). Only after 2-3 pass: a live run, and only
   with the epoch boundary test.

The note's safety-net paragraph must be rewritten to say what is true: the
guards catch a write that is **not named and not already copied while the
protection stands**; they do not catch a write during arming, and a named late
write is not a miss. The live path is not allowed to own memory; the check
counts are the stage-1 result.