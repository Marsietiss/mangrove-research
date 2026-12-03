# S2-BUILD-1: zero-copy per-run L0 heap (build sub-agent, 2026-12-02)

Branch `max/substrate-wire`, worktree `build-substrate-wire`. Head before this
work `5afef8ef9` (NICK-FIXES-1). Commits on it:

- `c29b4cc25` prepare_rw skips substrate runs (`run_covering`, `runs_in`) + T8.
- `8e018db6a` per-run heap open: whole buffer first, then one GPU-RO private
  run; span containment gate; `bias + a - off` source offset; counters and the
  frame line; T1-T6, the two inplace diagnostics now assert.
- `c1dd8e2a1` let-go wait (`L0_IN_LAYOUT`, `FINISHED >= STARTED + queued`, not
  `landed_ticket`); record never silently skips; T7, T9.

Design: `ZEROCOPY-L0-PERRUN-1.md` (both refutes answered); `NICK-FIXES-1.md`;
`ZEROCOPY-PB-CONTRACT.md` PB-12/PB-14 amended. No game run, no exe, no push,
no subagent, no GitHub post. One hand-back, no background loop.

## Sources used

- graphify-code (graph `work\docs\graph\src-current\graphify-out\graph.json`,
  a snapshot of a different line): queried for the L0 symbols; the snapshot's
  line numbers did not match this branch, so every site was read in this
  worktree (`CODE`). graphify-kit: queried for `XMemGetWriteWatch`,
  `XMemResetWriteWatch`, write watch and allocation topics (KIT); no kit text
  is in code, tests, commits or this note.
- Exa: NOT connected in this session (no web search). Driver and D3D12 facts
  come from the tree and the WARP tests, labelled MEASURED here.
- Labels below: CODE = read in this worktree; MEASURED = a test run here;
  THEIRS = the design's/nick's figure, unverified here; GUESS = not known.

## What was built (design steps 1-10)

1. `watch::lowprivate::runs_in(at, len) -> Vec<(u64, u64)>` (RUNS read, the
   noted runs intersected with the range) and `run_covering(at) -> bool`
   (RUNS leaf read). `watch.rs` re-exports `runs_in` for `shadow`.
2. `shadow::try_open_low_l0_dma` split: the old whole-buffer body is
   `try_open_low_l0_dma_on(device, start, len, allow_uav)`. Whole-buffer
   `place_part` first, unchanged (off 0, span_len = len, same log fields plus
   the new ones). On its refusal, `l0_candidates`: `runs_in` intersected with
   the buffer's GPU-RO `memclass::pieces` (the whole buffer when the resource
   is not shader-writable), at least `L0_DMA_MIN` (16 MiB), largest wins, the
   lowest address on a tie (first-max); `prepare_for_l0_dma(candidate)` and
   `place_part(candidate)`; `Ok` gives `L0Dma { off = cand_start - start,
   span_len, bias }`; `Err(None)` counts the run gone, `Err(Some)` the host
   refusal; no candidate or any refusal returns None (fail-closed, the copy
   path). `L0_OPENED[1] += span_len`; the open log adds `off`, `span_len`,
   `whole`, `run_base`.
3. `L0Dma { off, span_len, .. }`; `card_l0_dma() -> (buffer, bias, off)`.
4. `shadow::l0_source_offset(bias, off, a) = bias + a - off`; `host/send.rs`
   records `CopyBufferRegion(&shadow.buffer, a, &l0, l0_source_offset(bias,
   off, a), n)` with the SAFETY comment updated (`CODE`).
5. `l0_run_allowed` takes `off, span_len`; containment
   `from >= off && to <= off + span_len` alongside `to <= len`;
   `card_l0_dma_allows` passes them.
6. `l0_dma_let_go`: mark gone; wait `L0_IN_LAYOUT == 0`; sample
   `let_go_target(started, queued) = started + queued`; wait
   `let_go_reached(FINISHED, target)`; take the slots. `retire` stays the 5 s
   fallback; a timed-out let-go makes the title's mapping call fail (the run is
   freed and kept private, the title retries) and is counted (`L0_LET_GO[1]`).
   The pure helpers `let_go_target` / `let_go_reached` are what T7 drives.
6a. `shadow::L0_IN_LAYOUT`; `host::send::L0InLayout` guard; `record` releases
   it at its end, `Drop` releases it if a prepared submission is dropped
   without record (no leak). Record's slot-gone branch calls
   `Shadow::card_l0_again`, which puts the runs back in the copy's changed
   ranges (they go up the CPU way on the next refresh) and counts
   `L0_NO_SLOT`; `debug_assert!` marks the branch (`CODE`).
7. Frame line: fallback counters tried / no candidate / run gone / host
   refused / opened / no slot, and let-go calls / timeouts (`host.rs`).
8. `prepare_rw` skips a read-only PRIVATE page inside a noted run
   (`run_covering`), so a run going back to views keeps its read-only guard;
   non-run private memory (procotos-art's stale case) is still restored. The existing
   test is re-scoped to a non-run page; T8 adds the run case and its positive
   control.
9. (Counters above.)
10. `inplace::tests::{private_whole_over_two_adjacent_private_runs,
    warp_opens_a_heap_over_two_adjacent_private_runs}` now ASSERT the premise
    (private_whole false; the host refuses with 0x80070057) instead of printing.

## Switch table (off = byte-identical)

| switch | default | gates |
|---|---|---|
| `VICTORY_LOW_L0_DMA` | unset (off) | whole-buffer then per-run heap open, span containment, source offset, prepare_rw skip (via `prepare_for_l0_dma`), let-go, record fallback, counters and frame line |
| `VICTORY_LOW_PRIVATE_WATCH` | 0 | the substrate; without it `RUNS` is empty, `runs_in` returns nothing, the per-run fallback never opens, the whole-buffer path is exactly today's |
| `VICTORY_ASK_FLUSH` | 0 | unchanged (NICK-FIXES-1) |

Off path: no `L0Dma` exists, so `has_l0_dma()` is false, no guard is taken, no
extra list command, no counter; `prepare_rw` is only called from
`prepare_for_l0_dma` (switch off returns at once); the frame line prints only
under the switch. The only off-path addition is one `is_some()` read per dirty
shadow in `send::prepare` (`CODE`).

## Tests (WARP / pure; all in `shadow::l0_dma_tests` unless said)

- T1 `warp_opens_a_heap_over_one_private_run_when_the_whole_buffer_refuses`:
  two adjacent 16 MiB private write-watched runs below 4 GiB; whole-buffer
  open refuses; the fallback opens the first (off 0, span 16 MiB, bias 0) and
  counts the span. MUST FAIL without the fallback: RUN, with `l0_candidates`
  replaced by None the test fails (no heap). Refusal half:
  `a_buffer_whose_runs_are_under_16mib_opens_nothing` (12 MiB runs, None,
  counted no-candidate). `L0_IN_TEST` thread-local override added for
  `low_l0_dma()` (the ASK_FLUSH_IN_TEST pattern).
- T2 `l0_run_allowed_refuses_a_run_outside_the_opened_span`: len 48 MiB,
  off 16 MiB, span 16 MiB; before and past refuse, inside passes; positive
  control off 0, span_len = len. MUST FAIL without containment: RUN, without
  the two containment terms the test fails.
- T3 `warp_direct_copy_from_a_sub_span_heap_is_byte_exact`: two 16 MiB runs,
  GPU-RO only on the second (off 16 MiB); every 8-byte word of the whole
  buffer filled with a pattern of its offset; a 24 KiB run inside the span
  copied through the production `l0_source_offset` and compared byte for
  byte; a page-shifted read is asserted different. MUST FAIL on the old
  formula: RUN with `bias + off + a`; the copy is out of the 16 MiB placed
  span and the fetch fails (a driver would refuse the invalid copy; the
  byte comparison covers any in-range wrong offset).
- T4 `the_span_rule_is_exactly_the_old_rule_for_a_whole_buffer_heap`: 64
  boolean combinations x a (from, to, len) grid, new (off 0, span len)
  equals the old rule. Runtime positive control
  `warp_opens_a_whole_private_buffer_with_off_zero` (one 20 MiB allocation,
  off 0, span the buffer).
- T5 (pin) `let_go_drops_a_sub_span_heap_before_views`: a published shadow
  with a heap; let-go marks gone, takes the slot, returns at once (no
  submitter, no timeout), counts one let-go; `card_l0_dma()` is None.
- T6 (pin, `inplace::tests::a_heap_open_on_a_private_run_refuses_the_free_and_the_restore_keeps_it`):
  a release under a standing heap fails 0x80070057 as `back` sees it; once
  the heap is gone the restore to read-write succeeds and every byte is
  intact; the release then goes. (MEASURED: a `VirtualProtect` under a
  standing heap also fails, so `back` must let the heap go first, which it
  does.)
- T7 `let_go_target_does_not_subtract_bury_lag`: FINISHED = STARTED = 1000,
  no submitter; the new target is reached at once, `FINISHED - bury_lag` is
  not; a flight still in the air is waited for. MUST FAIL with
  `landed_ticket`: RUN, with the target replaced by the old rule the test
  fails.
- T8 `prepare_for_l0_dma_leaves_a_substrate_run_read_only`: a run forced
  read-only stays read-only through `prepare_rw`; the same page is restored
  once it is no longer in a run. MUST FAIL without the skip: RUN (the page
  came back read-write).
- T9 `record_never_silently_skips_l0_runs`: a shadow with the heap slot taken
  and a laid-out run; `card_l0_again` (the exact call record makes) puts the
  range in `card.dirty` and counts it; an empty list does nothing. MUST FAIL
  if the runs are only counted: RUN (the dirty list stayed empty).
- T10 `warp_write_watch_still_names_pages_after_a_heap_open`
  (`inplace::tests`): a heap on the SECOND half of a 128 KiB private
  write-watched allocation (off 64 KiB); CPU stores outside and inside the
  opened run are both named. MUST FAIL if the watch goes silent after the
  open. The GPU half (a GPU `CopyBufferRegion` into the run names nothing on
  the card; on WARP, which copies with the CPU, the count is reported, not
  asserted) was NOT run on the card.

## check.py (run alone, quoted verbatim)

```
- 06:23 CHECK build-substrate-wire c1dd8e2a1 vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 102/0; inplace 14/0; replan 23/0; lock 151/0; smoke 334/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-061944-build-substrate-wire.log
```

The `--base C` of the brief was given as the commit `4030004c9` (the branch
base named in NICK-FIXES-1; `C` alone is not a ref, and without a base only
the smoke group runs). The new tests were also run individually, one
`--exact` each (the MUST FAIL runs above) and the two groups in one thread.

## What I could NOT do, and residual risks

- **Substrate note ordering (real, not fixed).** `xmem::lowprivate::back`
  removes the run from `RUNS` (`xmem/lowprivate.rs:277`) BEFORE it promotes
  the run read-only (`:283`) and frees it (`:299`). `run_covering` is
  therefore false in that window, so a `prepare_rw` that runs between the
  read-only promotion and the free would still restore read-write and remove
  the guard the design's P1-1 fix is about (a concurrent title store could
  land after the copy-out). The design says "a candidate run mid-back stays
  read-only", which holds only while the note stands; the note does not stand
  for most of the window. Reach is narrow (a shadow must be created over a
  range while that range's run is mid-back) but the outcome is a lost title
  store, the class the refuter raised. I did NOT change the substrate (the
  design and the brief forbid a substrate rewrite without their own design,
  refute and review), nor widen the skip to the whole reservation (the
  lowprivate tests leave stale `RANGES` notes over freed addresses, so that
  would make the restore test flaky). Smallest follow-ups for the design
  owner: keep a "going back" note written before the guard and cleared after
  the free and have `prepare_rw` skip it too; or skip read-only private pages
  inside a noted reservation and clean the test reservations.
- **RTX 5080 driver risk (residual, unmeasured here).** Every heap open in
  this work is on WARP. Whether the 5080 driver accepts
  `OpenExistingHeapFromAddress1` on a 16 to 27 MiB part of a
  `MEM_REPLACE_PLACEHOLDER | MEM_WRITE_WATCH` private allocation is unmeasured
  (the design's residual). The WARP positive controls are the 64 KiB part
  (existing `warp_low_private_memory_opens_in_place_and_stays_watched`) and
  this work's 16/20 MiB whole and per-run opens; the card's plain
  VirtualAlloc2 write-watch 20/20 result is the design's MEASURED row 1.1,
  not rerun. Settled by the A/B (`L0_OPENED` and the per-run counters) or one
  card test, not by T1. If the driver refuses write-watched memory, the
  fallback fails closed (copy path): no loss, no gain.
- **T10's card half not run** (the card's own DMA naming no pages); WARP only.
- No game run, exe, push, subagent or GitHub post (as ordered). No card test.

## Deviations from the design, and why

1. The whole-buffer body is factored into `try_open_low_l0_dma_on(device,
   ...)`: production passes `host.device`, the WARP tests pass the software
   adapter. Without that seam T1/T3 cannot drive the production path (the
   host is a global only the game sets).
2. `L0_IN_LAYOUT` is taken around the whole prepare decision (before the
   first gate look, kept only if some run went direct) instead of
   incremented after `l0_runs` is stored. The design's placement leaves the
   window it exists to close: a let-go can mark gone and take the slot
   between `card_l0_dma_allows` returning true and the increment, so the
   layout is neither counted nor waited for and the recorded copy would read
   freed title memory. Same counter, strictly safer; a no-direct-run prepare
   releases it at once.
3. T9 drives `Shadow::card_l0_again`, the exact call `Own::record` makes in
   its slot-gone branch. `Own` is not constructible from `shadow`'s tests
   and `Own::record` needs a Host and a command list; the branch itself is
   one `if` plus the `debug_assert`. The requeue and the counter are what the
   test proves.
4. T6 pins the premise and the restore recipe in `victory-gpu`. `back()`'s
   own error branch is in `victory-hle`, which cannot open a heap (the
   victory-gpu API is crate-private); the hle test `bytes_go_in_and_out...`
   covers the non-heap refusals.
5. `run_covering` is `pub(crate)` in `watch::lowprivate` and used directly by
   `prepare_rw`; only `runs_in` is re-exported through `watch` (for `shadow`).
6. `inplace::tests` and its `Rig::{new, committed, fetch}` are `pub(crate)`
   for the shadow tests (test-only).
7. T3's must-fail reaches a runtime-refused out-of-range copy rather than a
   wrong-byte compare at an in-range offset: with a 16 MiB span, the old
   `bias + off + a` is 2 x 16 MiB past the start, outside the placed
   resource. The byte comparison still runs and a page-shifted negative
   control proves the pattern distinguishes offsets.

## Hand-back state

Worktree `build-substrate-wire`, branch `max/substrate-wire`, head
`c1dd8e2a1`. No uncommitted files. `target/` kept (8 GB, built with
`CARGO_INCREMENTAL=0`) for the integrator's exe rebuild. C: 22 GB free. No
build, game or check is running.