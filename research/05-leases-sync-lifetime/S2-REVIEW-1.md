# S2-REVIEW-1: independent review of the per-run L0 heap diff (2026-12-02)

Review sub-agent, NOT the author. Documents only: no build, no cargo, no game run, no commit,
no push, no subagent. Target: worktree `W\build-substrate-wire`, branch `max/substrate-wire`,
diff `5afef8ef9..c1dd8e2a1` (commits c29b4cc25 prepare_rw skip + runs_in/run_covering;
8e018db6a per-run heap open + containment + offset + counters; c1dd8e2a1 let-go wait +
L0_IN_LAYOUT + record fallback). 6 files, +1231 / -67. Every line below was read in this
worktree (CODE); the check.py result is quoted from `S2-BUILD-1.md`, not re-run.

Labels: CODE = read in this worktree; KIT = console guarantee (GDKX 10.0.26100.9661, own
words); MEASURED/THEIRS = quoted from the design, the card notes or procotos-art, not re-taken;
GUESS = not known. Exa NOT connected in this session (no web search). graphify-code: the
snapshot `docs\graph\src-current\graphify-out\graph.json` does not contain this line's symbols
(prepare_rw, L0_IN_LAYOUT, card_l0_dma_allows were absent from its results), so every site was
read in the worktree instead. graphify-kit: XMemGetWriteWatch / XMemResetWriteWatch read
(KIT: the console's write watch is XMem's own and is "[REDACTED: kit quote]";
the kit says nothing about opening a D3D12 heap on part of a write-watched allocation, so the
per-run heap mechanism is SILENT in the kit and rests on our WARP tests plus the card probe).
No kit text is copied here.

## VERDICT: RUN WITH CHANGES

No P0 found. The offset algebra, the containment gate, the in-layout/wait ordering, the
record fallback and the off path survived every interleaving I could construct. Two changes
before the result is judged:

- P1-1 (known, confirmed and extended): the residual is live and T8 does not reproduce the
  production ordering, so the test passes with the bug in place. A "going back" note closes it
  in about 30 lines; it must be there before any run whose picture is judged or that can remap
  the Card buffer's runs. A shop-front A/B whose log shows zero `back`/let-go events cannot hit
  it (see the run condition at the end of P1-1).
- P1-2 (deviation from an answered P1): T10's card half and the design's "the A/B logs the
  watch result for the opened run" are missing. Before an L0_OPENED > 0 is read as a gain, the
  write watch on the opened run must be known to answer on the card for a
  MEM_REPLACE_PLACEHOLDER part, or the fallback must probe and fail closed.

Everything else is P2 (test coverage, a process-global counter, a debug assert on a legitimate
state). The diff is switch-gated, off is byte-identical in the bytes sent, and the staged
ON/OFF pair is still the right way to measure it.

---

## P1-1 (CODE, data loss; known residual, confirmed and extended): `prepare_rw` is not covered in the window where `back` has dropped the RUNS note and promoted the run read-only

Production ordering in `crates/victory-hle/src/modules/xmem/lowprivate.rs::back` (CODE, lines
as read):

- :272 `title_memory_low_private_let_go(at, len)` (heaps gone, flights waited);
- :275 `title_memory_remapping_in(...)` (the `changing` guard);
- :277 `title_memory_low_private_run(at, len, false)` -> the RUNS note is GONE here;
- :283 `VirtualProtect(at, len, PAGE_READONLY)` -> the guard `came_back` relies on;
- :284-290 copy-out (`copy_page` per slice, PAGES_AT write lock, `shown.forget`);
- :299 `VirtualFree(... MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER)`;
- :305 restore to read-write and :320 re-note, on failure only.

`prepare_rw` (watch.rs:801-834) skips only `lowprivate::run_covering(at)`, i.e. the RUNS note.
Between :277 and :299 the note is absent, so a concurrent `try_open_low_l0_dma_on` (shadow.rs
:1169 whole buffer, :1207 candidate) that lands a `prepare_for_l0_dma` walk in that window sees
a committed private PAGE_READONLY region not covered by a run and restores it to read-write
(watch.rs:829). The guard is removed. A title store then lands with no fault, `came_back` is
never called, and if the store comes after the copy-out (:290) and before the free (:299) it is
destroyed by the free. Lost title write, the stretch class.

Extended reach (this is where I go past S2-BUILD-1's "narrow"):

- The window is not small in TIME: it spans the whole copy-out of the run, up to 100 MiB, i.e.
  thousands of `copy_page` calls. At the MEASURED asking cost in watch/lowprivate.rs's header
  (14 us / 1 MB, 154 us / 27 MB, 477 us / 100 MB) a 27 MiB run is on the order of 150 us but
  100 MiB and per-page view mappings are much more, and the PAGES_AT write lock and the view
  maps add to it. Call it microseconds to milliseconds, not an instant.
- The trigger is not exotic: `try_open_low_l0_dma` runs at EVERY card-buffer shadow creation
  (shadow.rs:9901, inside `copied_buffer`, under the BUFFERS write lock) and calls
  `prepare_for_l0_dma(start, len)` over the WHOLE buffer range before it even looks for a
  candidate. Card buffers are created and destroyed at level changes, which is exactly when
  processes remap the 32-bit reservation and drive runs `back`. So the race is "a card buffer
  is created while one of its runs is going back", not "two rare events at once".
- The same window can do more than lose a store: with the page restored RW, `private_whole`
  (inplace.rs:732-742, requires PAGE_READWRITE) can pass over the going-back run, a heap can
  open on memory about to be freed, `VirtualFree` then fails 87, the run is kept private and
  the title's mapping call fails and is retried (the counted open/let-go race, T6). No loss
  there, but a stall and a failed map at the same moment.
- T8 does not catch it. T8 (`prepare_for_l0_dma_leaves_a_substrate_run_read_only`, watch.rs
  tests) notes the run and leaves the note standing, then forces RO. Production drops the note
  6 lines before the RO promotion. T8 therefore tests a state production does not have at the
  critical instant: it can fail only if `prepare_rw` stops consulting RUNS, not if `back` stops
  publishing the note in time. That is why the build is green and the bug is live.

Note what does NOT save us: `title_memory_remapping_in` makes title threads' accesses wait, but
a store that no longer faults never reaches `came_back`, so the guard is the only protection and
`prepare_rw` is the only thing that can remove it.

### Smallest correct fix: a "going back" note kept across the guard

Add, next to RUNS in `crates/victory-gpu/src/watch/lowprivate.rs`, a second map
`GOING_BACK: RwLock<BTreeMap<usize, usize>>` with `pub fn title_memory_low_private_going_back(at,
len, there)` (exported like `title_memory_low_private_run`), and a `pub(crate)
going_back_covering(at) -> bool` that `prepare_rw` checks alongside `run_covering`:

- in `xmem::lowprivate::back`, call `(at, len, true)` immediately BEFORE the `VirtualProtect`
  at :283, and `(at, len, false)` right after the `VirtualFree` at :299 (success branch) and
  right after the restore at :305 (failure branch, before the re-note at :320; the re-note is
  then redundant but harmless).
- `runs_in` and `by_allocation` do NOT consult it: the candidate pick and the asking keep
  exactly today's view (a mid-back run is not a candidate; a mid-back run is not walked by an
  asking).
- Must-fail: a new test that mirrors production, not T8's state: allocate a private
  write-watched allocation, note it going back (no RUNS note), force RO, `prepare_rw` -> the
  page must STILL be RO; clear the going-back note, `prepare_rw` -> RW (positive control).
  Additionally re-scope T8 to drop the RUNS note before forcing RO, so T8 and the production
  ordering agree.

Why not the cheaper options:

- Simply moving the RUNS removal from :277 to after :299 is NOT recommended without more work.
  It makes `by_allocation` (watch/lowprivate.rs:178-203) treat the run as askable during the
  copy-out, and the refresh that follows a named page reads title memory in that run; whether
  `title_memory_reading`/the mapping stripes cover exactly that window against a free is not
  something I verified (and the note also survives past the free by a few lines, where an
  asking would hit a placeholder and fail closed). It changes an asking path to fix a prepare
  path; the going-back note does not.
- Skipping every RO private page inside a noted RESERVATION (`RANGES`) is the smallest diff but
  the bluntest: it disables procotos-art's restore for all pages inside the 32-bit reservation (in our
  tree the design says the restore is a no-op there, so it costs only fail-closed coverage),
  and the lowprivate tests leave stale RANGES entries over freed addresses, so the existing
  restore test can go flaky. It is a defensible variant if the owner prefers no xmem change;
  it still needs a test that fails under the current code.

This is a note and a predicate, not a substrate lifecycle change, so it does not reopen the
substrate rewrite the design parks; it is the ordering the design's P1-1 answer assumed. A
one-commit stage plus the test above is enough, with MAX's call on whether it needs a refute.

### Run condition for the staged A/B (if the owner chooses to run before the fix)

The ON arm (LOW_PRIVATE_WATCH=1 + LOW_L0_DMA=1, shop 256 lists, 6x20 s) holds memory and sends
direct copies. P1-1 needs a run `back` and a card-buffer shadow creation inside its window. The
one-time 27 MiB spike expected at the first asking after the open is harmless; a shop-front A/B
that never remaps the Card buffer's runs cannot hit the residual. Cheap gate: read the
lowprivate frame line (BACK / LET_GO counts) and the L0 let-go counter for the ON arm; if both
are 0 for the whole arm, P1-1 did not fire. Do NOT judge a picture or a level change from that
arm until the note is in.

## P1-2 (CODE, KIT SILENT; deviation from an answered P1): the write watch after the open is pinned only on WARP, and nothing in the build logs or fails closed on it

Design P1-3/T10 (ZEROCOPY-L0-PERRUN-1) says: test on WARP AND the card, and "the A/B logs the
watch result for the opened run"; if the real driver refuses the watch after the open, the
fallback must refuse the direct path and fail closed. The build has T10 on WARP only
(inplace.rs tests) and no post-open watch check or log anywhere in the production path (grep:
the only non-test `GetWriteWatch` is the existing inplace probe).

State of the evidence: WARP T10 pins CPU stores inside and outside the opened sub-span being
named after the open. The card evidence we have (`inplace::private`, the probe, cited in
ZEROCOPY-PRIVATE-CARD row 1.1) is a PLAIN `VirtualAlloc` part, not `MEM_REPLACE_PLACEHOLDER`, and
it checks that the watch ANSWERS after the open, not that a CPU store after the open is named.
The design's own residual (5080 + `MEM_REPLACE_PLACEHOLDER` open) is the unmeasured half.

Why it matters for the A/B: the dangerous shape is not a refusal (refusal fails closed to the
copy path, no loss) but `GetWriteWatch` succeeding and naming nothing for the opened run. Then
the refresh sends nothing for the Card buffer's GPU-RO run, the card keeps stale bytes, and the
picture shows the stale-geometry class with no counter pointing at it. The kit is silent (the
console's watch is XMem's own, KIT above); this is a Windows/D3D12 host behaviour.

Smallest fixes, either one:
1. One card-side check before the A/B's picture is trusted: extend the existing probe
   (`inplace::private`) to open a part of an allocation made with
   `MEM_RESERVE | MEM_COMMIT | MEM_REPLACE_PLACEHOLDER | MEM_WRITE_WATCH` and, after the open,
   make a CPU store and assert `GetWriteWatch` names that page. It is the T10 shape on the
   card, one run, nothing the title sees.
2. A creation-time guard in the fallback: after `place_part` succeeds on a candidate, one
   `GetWriteWatch` (no reset; the design forbids resetting to hide the title's bits) over the
   candidate span; if it answers and names 0 pages while the span is write-watched, drop the
   heap, count it (a new `L0_FALLBACK` slot) and fail closed. This leans on the MEASURED fact
   that the open marks every page written once; a 0-page answer is then anomalous. Add the
   per-open named-page count to the open log line so the A/B can see the watch answer.

## P2 findings

1. T7 does not catch a production regression. It drives `let_go_target`/`let_go_reached` only; if
   the real wait in `l0_dma_let_go` were changed back to `landed_ticket()`, T7 still passes
   (helpers still used). T5 is the real must-fail there: with no submitter, `landed_ticket()`
   never reaches `STARTED + queued`, so the real wait runs 5 s and T5's `< 1 s` assertion fails.
   Say so in the test comment; T7 should be labelled a helper test, not the P0-2 must-fail.
2. T9 does not drive `Own::record`. It calls `Shadow::card_l0_again`, the exact call the branch
   makes, but the branch itself (one `else if`) and the `debug_assert` are only read. Acceptable
   as documented (deviation 3), but it means the record wiring has no test.
3. T3 exercises `l0_source_offset` and the `L0Dma` fields, not the production getter
   (`Shadow::card_l0_dma`) and not `card_l0_dma_allows` feeding `laid_out_with`, so the wiring
   prepare -> gate -> record is untested end to end. The helper is right (checked by hand:
   `src + n <= bias + span_len <= resource length`), the wiring is not pinned.
4. `debug_assert!(false, ...)` in `Own::record`'s slot-gone branch asserts on a LEGITIMATE state
   (a let-go that timed out while a layout was in flight). In a debug build it panics; in a test
   that ever drives `record` with the slot taken it would panic instead of exercising the
   fallback. Prefer a counter-only assertion (or `debug_assert` on a truly impossible invariant).
5. `L0_IN_LAYOUT` is process-global: a slow layout on any buffer makes an unrelated let-go wait
   up to 5 s. Per-shadow counters would be finer; the global one is simpler and bounded. OK as
   is, told here.
6. The direct copies read title memory at RECORD/GPU-execution time, not at prepare time; the
   old path snapshotted the bytes into the submission's upload memory at prepare. Both refutes
   and the design analysed the lifetime (let-go waits flights) but not this: a title store
   between record and the GPU's read lands in this submission's copy (a newer value than at
   prepare) and the page is named again next refresh. Whole-buffer L0 already had this shape;
   S2 makes it live for the first time. Not a found bug, unproven, worth watching in the A/B
   (compare/hash paths see the newer bytes). Not re-analysed here.
7. T1/T3/T4/T5/T9 return quietly when WARP, `ID3D12Device13` or a low base address is
   unavailable: a "pass" that proves nothing on such a machine. Standard for this repo, stated.
8. T5 asserts `l0_dma_let_go(...) == 1` exactly; correct only if no other registered shadow
   overlaps the address (single-threaded groups, shadows removed by their tests). Fine today,
   brittle.
9. `L0_OPENED[1] += cand_len` counts the intersection, not the 64 KiB-rounded resource; if a
   candidate ends mid-page `place_part` opens (and locks) a little more than counted. Diagnostic
   only.

## Answers to the attack list (what I checked and found)

2. L0_IN_LAYOUT guard, leak and ordering (CODE).
   - Taken in `send::prepare` at the top of the first loop iteration for a shadow with a heap
     (send.rs:442-444), i.e. before the first gate look that could lay out a run against it.
     Kept only when `l0_total > 0` (send.rs:514); released at the end of `Own::record`
     (send.rs:631-633) or by `Drop` (send.rs:227-232, idempotent through the AtomicBool).
   - No leak found: `prepare` early-returns at send.rs:475 (guard dropped); every `?` and
     early return in `card_record`/`card_take` drops the `CardTake`/`Own` (host.rs:9355, 9302,
     and the `taken_own` local), so the guard is released. `Own::memory(self)` is never called
     in production (grep), so no early release through the setter path.
   - Sequence gone -> wait-in-layout -> sample-target -> wait-FINISHED -> take-slot is
     race-free under two facts I verified: (a) the increment happens before any gate look for a
     shadow with a heap, so a layout that races `gone` is counted, and after `gone`
     `card_l0_dma_allows` refuses (`has_heap = !gone`, shadow.rs:7793) so it lays out nothing;
     (b) `STARTED` is taken at host.rs:11697 BEFORE `card_take`/`card_before` (host.rs:11910,
     11912) which hold the layout and record, so a submission whose record released the guard
     is always in `STARTED` or in `queued` at the (c) sample. I walked the interleavings
     (gone between look and slot read; record before the let-go takes the slot; a second
     submission preparing after the sample) and found no path where a direct copy is recorded
     against a slot that has been or will be dropped without the flight being waited.
   - `card_l0_dma_allows` checks `gone` before the gate accepts a run, and `record` uses the
     slot regardless of `gone`: intended, because the wait covers the recorded flight.
3. let-go wait (shadow.rs:1407-1480). `let_go_target = started + queued` sampled after
   `L0_IN_LAYOUT == 0`; `let_go_reached` is `FINISHED >= target`, not `landed_ticket` (which
   subtracts `bury_lag`, host.rs:773). With the mapping thread the sole submitter and nothing
   in the air, `FINISHED == STARTED` and `queued == 0`, so the wait returns at once (T5 pins
   it). FINISHED is stored for every synchronous submission (host.rs:12150) and for every
   published flight that is landed (host.rs:10413, 11118, both set `last = flight.number`), so
   a started submission that lands advances it. I did NOT survey every branch after
   STARTED for an abandoned submission (see below); if one exists, the wait runs its 5 s, which
   is counted (`L0_LET_GO[1]`) and makes the title's map call fail and retry (xmem logs it), never
   a free under a reading flight (the heap is retired).
4. Offset: `bias + a - off` (shadow.rs:1276-1281) is the only formula in production; `a >= off`
   is guaranteed by `l0_run_allowed`'s containment (shadow.rs:1348-1349), `a + n <= off +
   span_len`, and `src + n <= bias + span_len`, which the 64 KiB-rounded resource covers, so no
   underflow and no overflow (bias < 64 KiB, a < 4 GiB). off = 0 with span_len = len gives
   `bias + a`, the old path (T4's exhaustive equality).
5. Containment uses the exact intersection length (`cand_len`), not the aligned heap length, and
   classifies WHOLE dirty runs in `laid_out_with` (send.rs:289-306) and in the `one_pass` path, so
   a straddling run is refused wholly and goes as pairs. Conservative, fail-closed.
6. Record fallback: `card_l0_again` -> `card_changed_runs` (shadow.rs:7678-7698) puts the ranges
   back into `card.dirty`, sets `touched` and (when `changed_kept`) pushes the copy into CHANGED;
   `card_dirty` takes them through either the CHANGED list or the CARDED walk (shadow.rs
   :1730-1783), so the bytes go up the CPU way on the next refresh. `l0_runs` and `runs` are
   disjoint by construction (send.rs:293-300, both layout paths), so no double send. I walked
   the card_dirty/card_l0_again interleavings (both orders of the CHANGED take and the dirty
   take) and found no lost range. Counted (`L0_NO_SLOT`). The `debug_assert` point is P2-4.
7. prepare_rw: acts only on MEM_COMMIT + MEM_PRIVATE + PAGE_READONLY, so views (MEM_MAPPED) and
   guarded pages are untouched; procotos-art's non-run stale-RO case is still restored (the test is
   re-scoped to a non-run allocation, which is the right change); only pages inside a noted run
   are skipped. The residual (P1-1) is the only gap.
8. Off path: with `VICTORY_LOW_L0_DMA` unset, `try_open_low_l0_dma` returns before
   `prepare_for_l0_dma`/`place_part`; no `L0Dma` exists, so `has_l0_dma()` is false and
   `L0_IN_LAYOUT` is never touched; `record` sees empty `l0_runs` (an `is_empty` branch); the
   frame line is inside `if low_l0_dma()`; the counters are only on gated paths; `prepare_rw` is
   only reachable from the gated open; `l0_dma_let_go` returns at `!low_l0_dma()`. The only
   off-path additions are one `is_some()` per dirty shadow in `send::prepare` and one
   `is_empty()` per copy in `record`. Byte-identical in the bytes sent.
9. Must-fail table: T1 fails without the fallback (unwrap panic) and its refusal half fails if
   a 12 MiB run is taken; T2 fails without the containment terms; T3 fails on the old formula
   (runtime refusal) and on any in-range wrong offset (the per-8-byte-word pattern makes any
   shift differ over 0x6000 bytes, and the page shift is a negative control); T4 compares the
   new rule against the old over 64x75 cases; T5 fails if the production wait goes back to
   `landed_ticket` (the real must-fail for P0-2, see P2-1); T8 fails if prepare_rw touches
   RUNS pages, but does not reproduce the production note ordering (P1-1); T9 fails if the runs
   are only counted; T10 fails on WARP if the watch goes silent, but its card half was not run
   (P1-2). T3 and T9 do not drive the production wiring (P2-2/3).
10. Lock order: new edge BUFFERS(write) (card-buffer creation) -> RUNS(read) (runs_in /
    run_covering). RUNS has no edge out to BUFFERS or PHYSICAL; PHYSICAL -> RUNS(write) (back
    :277 and the re-note :320) and PHYSICAL -> BUFFERS(read) (the let-go scan, shadow.rs:1417)
    already exist, so no cycle. No lock is taken under `L0_IN_LAYOUT` that the let-go needs
    before its wait (the wait holds only PHYSICAL, as before; the guard window covers
    `card_l0_dma_allows`' slot mutex / memclass read and the command-list recording, none of
    which the mapping thread takes). The let-go drops the BUFFERS read guard before waiting
    (shadow.rs:1416-1431).

## What I tried and could NOT break

- Offset and bounds: every alignment (bias 0 and non-zero, off 0 and > 0, a at the span edges);
  no in-range wrong offset can pass T3; the resource length covers `src + n`.
- The gate: striping a dirty range across the span boundary, the whole-buffer reduction
  (T4), and the candidate being the SECOND run (T3's off = 16 MiB).
- The in-layout ordering: gone before/after the look, a prepare spanning two heaps, a record on
  the sender thread, a second prepare after the target sample, a timed-out layout that records
  late. No slot use-after-drop.
- The record fallback: CHANGED vs CARDED paths, card_dirty running before/after
  card_l0_again, `touched` already set, `changed_kept` off. No lost or double range.
- The off path, the whole-buffer byte-identity, the lock order, the timeout path (counted,
  retired, never a free under a reading flight).
- prepare_rw's other pages: views and guarded memory untouched by its conditions.

## What I did NOT check

- No build, no test, no game run. The check.py line (six groups, NO NEW FAILURES) is quoted from
  S2-BUILD-1, not re-run, and the new tests are taken as passing.
- The RTX 5080 driver: `OpenExistingHeapFromAddress1` on a `MEM_REPLACE_PLACEHOLDER |
  MEM_WRITE_WATCH` part (T1 is WARP); whether a CPU store after that open is still named by
  `GetWriteWatch` on the card (P1-2); the card's DMA naming no pages (the probe exists; not
  re-run).
- Whether a submission started after `STARTED` can be abandoned without a FINISHED landing. If
  one exists, every let-go runs its 5 s (counted, fail-closed); I read the FINISHED stores but
  did not survey every branch from host.rs:11697 to submission.
- Whether the landing/copy-back path ever takes xmem's PHYSICAL lock (the basis for the 5 s wait
  being bounded and for no deadlock with the mapping thread); relied on FOX-ALL-REVIEW-1 P2-4
  and the comment at shadow.rs:1399-1401.
- The refresh's read guard (`title_memory_reading`) against a run freed while a named page is
  being copied, which is why I do not recommend simply moving the RUNS removal (P1-1).
- The real Card buffer's layout (27 MiB GPU-RO run, one allocation, off 0) and the real
  candidate count: THEIRS/MEASURED from the earlier card work.
- graphify-code has no nodes for this line; graphify-kit has nothing on the host heap API.
  Exa NOT connected.

## Run conditions, if MAX runs before the fixes

- P1-1: the ON arm is safe from it only if the lowprivate line's BACK/LET_GO counts and
  `L0_LET_GO` are 0 for the arm; read them before judging any picture or believing a level
  change was covered.
- P1-2: treat `L0_OPENED > 0` as a bandwidth measurement only, not as proof the card's bytes
  are current, until one card-side watch check or the post-open probe exists. The A/B's new
  frame-line fields (tried / no candidate / run gone / host refused / opened / no slot; let-go /
  timeouts) make the reason for a zero readable, which is the right addition.