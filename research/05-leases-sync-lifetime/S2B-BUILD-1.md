# S2B-BUILD-1: the going-back lease, the post-open watch probe, and the review's P2s (2026-12-02)

Build sub-agent for BUILD stage S2b. Branch `max/substrate-wire`, worktree
`W\build-substrate-wire`, head before this work `c1dd8e2a1` (S2). This closes
`S2-REVIEW-1.md` P1-1, P1-2, P2-4 and P2-1. No game run, no exe, no push, no
subagent, no GitHub post. All of it under `VICTORY_LOW_L0_DMA` /
`VICTORY_LOW_PRIVATE_WATCH`; off = byte-identical (no new call on any off
path).

## Sources used

- graphify-code: `work\docs\graph\src-current\graphify-out\graph.json` is a
  snapshot of a different line and has no nodes for this line's symbols
  (`prepare_rw`, `try_open_low_l0_dma_on`, `GOING_BACK`); every site was read
  in this worktree (`CODE`).
- graphify-kit (GDKX 10.0.26100.9661): the console's write watch is XMem's
  own. The kit says nothing about opening a D3D12 host heap on part of a
  write-watched allocation, nor about a host watch after such an open: SILENT
  (`KIT`). No kit text is in code, tests, commits or this note.
- Exa: NOT connected in this session (no web search). The driver facts below
  are MEASURED here (WARP) or quoted from `ZEROCOPY-PRIVATE-CARD.md` (the
  card), never fresh web evidence.

Labels: CODE = read in this worktree; MEASURED = run here; THEIRS/MEASURED
card = quoted from the card note; GUESS = not known.

## P1-1: the going-back (Preparing) lease

`crates/victory-gpu/src/watch/lowprivate.rs`:

- `static GOING_BACK: RwLock<BTreeMap<usize, usize>>` next to `RUNS`; the
  setter `title_memory_low_private_going_back(at, len, there)` exported like
  `title_memory_low_private_run` (through `watch` and `victory_gpu`), and a
  leaf predicate `going_back_covering(at)`.
- `runs_in`, `run_covers` and `by_allocation` do NOT consult it: the
  candidate pick and the asking keep today's view (a mid-back run is not a
  candidate and is not walked). Pinned by
  `watch::lowprivate::tests::a_run_going_back_is_not_a_candidate_and_not_walked`
  (that test fails if either starts consulting the note).
- `watch.rs::prepare_rw` now skips a committed private `PAGE_READONLY` page
  when `run_covering(at) || going_back_covering(at)`.

`crates/victory-hle/src/modules/xmem/lowprivate.rs::back`, the ordering
(CODE, line numbers as now):

```
:272 let_go (heaps gone, flights waited)
:275 changing_ranges (remap guard)
      GOING_BACK note taken here        <- BEFORE the run leaves RUNS
:277 RUNS note dropped
:283 VirtualProtect READONLY (the guard came_back relies on)
      copy-out, shown.forget
:303 VirtualFree
      freed  -> GOING_BACK cleared      (the pages are a placeholder)
      !freed -> restore RW, ..., RUNS re-noted, GOING_BACK cleared
```

Coverage is continuous: the run is described by `RUNS` up to :277, and by
`GOING_BACK` from before :277 until after the free (or after the re-note on
the restore path). There is no instant where a read-only page of the run is
described by neither, so a concurrent `prepare_rw` never restores it. No leak
on either branch; the note is keyed by the run's address like `RUNS`.

One refinement over the review's wording: on the restore path the note is
cleared AFTER the `RUNS` re-note (not between the restore and the re-note).
Then there is no gap at all; the intermediate state is harmless anyway (the
restore left the pages read-write, which `prepare_rw` does not touch).

Tests (CODE + MEASURED here):

- T8 `prepare_for_l0_dma_leaves_a_substrate_run_read_only` RE-SCOPED to the
  production ordering: RUNS note -> going-back note -> RUNS note dropped ->
  force RO -> `prepare_rw` -> page still RO; then the note cleared and the
  same walk restores it (positive control).
- NEW must-fail `prepare_for_l0_dma_leaves_a_going_back_run_read_only`: the
  going-back note ALONE (no RUNS note), force RO, `prepare_rw` -> still RO;
  clear -> RW. MUST-FAIL CHECK RUN: with `&& !going_back_covering(at)`
  removed from `prepare_rw`, both this test and T8 FAIL ("prepare_rw restored
  a run that is going back"); the stale-RO test (procotos-art's case) and the
  read-only-view test still pass. Check restored afterwards.

## P1-2: post-open watch probe (fail closed)

- `inplace.rs`: `WatchAnswer { Pages(u32), Many, Refused }` and
  `write_watch_probe(start, len)`: ONE `GetWriteWatch` with flags 0 (no
  reset; the title's dirty bits are never dropped), a 64-page buffer, over
  the whole 4 KiB pages of the span. `ERROR_INSUFFICIENT_BUFFER` (122) =
  `Many` (pages present); any other refusal = `Refused`.
- `shadow.rs::try_open_low_l0_dma_on`: after `place_part` succeeds, on the
  whole-buffer path AND on the per-run candidate, one probe over the opened
  span. The span is probed only when `watch::run_covers(start, len)` says the
  whole of it lies in ONE noted substrate run (the runtime made it
  write-watched, `xmem::lowprivate::make` reserves each run with the write
  watch). A plain allocation (the original whole-buffer path on memory the
  runtime did not make) is NOT probed: today's behaviour.
- `Pages(0)` or `Refused` = the watch is silent on heap-opened memory: the
  heap and its buffer are dropped (the `Placed` local goes out of scope),
  `L0_FALLBACK[L0_WATCH_SILENT]` (new slot, 6) is counted, a `tracing::warn!`
  names the address, length and answer, and the open returns None (the copy
  path). One probe per open, creation time only.
- The open log line (both paths) now carries `watch = Some(Pages(n))` /
  `Some(Many)` / `None` (not a substrate run), and the frame line reports the
  count of silent stops, so the A/B can read the watch's answer.

MEASURED here (WARP, `inplace::tests::warp_the_watch_probe_tells_a_fresh_span_a_refusal_and_an_open_apart`):

| state | answer |
|---|---|
| fresh write-watched span, no store | `Pages(0)` |
| same span, after `place_part` on it | `Pages(16)` (all 16 pages of the 64 KiB span) |
| same span, second probe (no reset) | `Pages(16)` (flags 0 keeps the bits) |
| span not made write-watched | `Refused` (card: error 87, THEIRS card note) |

Must-fail end to end (MEASURED): `shadow::l0_dma_tests::a_run_the_watch_refuses_opens_nothing`
notes a plain (not write-watched) low private allocation as a run, shows the
open returns None and counts `L0_WATCH_SILENT` and does NOT count
`L0_OPENED`, and then shows the same call over a write-watched run opens
(positive control). With the classification forced to "never silent" the
test FAILS at "MUST FAIL without the post-open watch probe"; restored
afterwards.

## P2-4 and P2-1

- P2-4 (`host/send.rs`): the `debug_assert!(false, ...)` in `Own::record`'s
  slot-gone branch is REMOVED. That state is legitimate (a let-go that timed
  out or a run going back while a layout was in flight); `card_l0_again` and
  the `L0_NO_SLOT` count stay, so the bytes still go the CPU way and the event
  is counted.
- P2-1 (`shadow.rs`, T7): the comment now labels T7 a HELPER test and names
  T5 (`let_go_drops_a_sub_span_heap_before_views`) the real P0-2 must-fail
  (no submitter: `landed_ticket` never reaches STARTED+queued, so the real
  wait runs 5 s and T5's `< 1 s` assertion fails).

## check.py (run alone, quoted verbatim; on the committed head)

```
- 06:56 CHECK build-substrate-wire 3a68ad4fd vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 104/0; inplace 15/0; replan 23/0; lock 153/0; smoke 334/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-065358-build-substrate-wire.log
```

(An identical run on the dirty tree before the commit, `c1dd8e2a1+dirty`,
gave the same table: NO NEW FAILURES. Group deltas against S2's line:
shadow 102 -> 104, inplace 14 -> 15, lock 151 -> 153, the new tests.)

## Tests run (individually, `--test-threads=1`, MEASURED)

- `prepare_for_l0_dma` (4): the two going-back tests, the stale-RO restore
  (procotos-art's), the read-only-view control: 4 passed.
- `watch_probe` (2): the WARP probe states; the classification truth table:
  passed.
- `a_run_the_watch_refuses_opens_nothing`: passed (and fails under the
  must-fail mutation above).
- `a_run_going_back_is_not_a_candidate_and_not_walked`: passed.
- T1 `warp_opens_a_heap_over_one_private_run_when_the_whole_buffer_refuses`
  and T3 `warp_direct_copy_from_a_sub_span_heap_is_byte_exact`: passed with
  the probe in place (a healthy WARP open answers `Many`/pages and is taken).

## Deviations, and why

1. Failure path of `back`: the going-back note ends AFTER the `RUNS` re-note
   (the brief allowed "before/around :320"). Tighter, no gap.
2. "Known write-watched" is decided by `watch::run_covers(span)`, not by the
   switch alone: the switch can be on while a given span is a plain
   allocation. It also makes the per-run path and the whole-buffer path use
   one rule.
3. `write_watch_probe` rounds the length DOWN to 4 KiB pages and refuses a
   start that is not 4 KiB aligned, so the asked range is always whole pages
   inside the one opened allocation. Candidates are >= 16 MiB, so nothing
   meaningful is lost.
4. `Many` (buffer too small) rather than a count for spans over 64 pages: on
   the card a healthy open of any span >= 256 KiB reports `Many` (the open
   writes every page). The count is exact only for small test spans.

## Residuals, and what settles them

- The card, `MEM_REPLACE_PLACEHOLDER` + `MEM_WRITE_WATCH` run, opened in
  place: the card note's "the open names every page" row is MEASURED on a
  plain `VirtualAlloc2` write-watch allocation, not on a placeholder part.
  The substrate's runs ARE placeholders. If the RTX 5080 goes silent or
  refuses there, our probe now fails closed: no open, no gain, no loss, and
  it is counted (`L0_WATCH_SILENT`) and logged. The A/B's `L0_OPENED` vs
  `L0_WATCH_SILENT` settles it; no test here can.
- The probe says the watch answers AT THE OPEN. It does not prove the card's
  own DMA names nothing (that is the declared landings' job, PB-19) nor that
  a CPU store later is named (T10's WARP half pins that).
- `L0_IN_LAYOUT` remains process-global (S2-REVIEW-1 P2-5): knowingly not
  changed here.
- The direct copies still sample title memory at record/GPU time, not at
  prepare (S2-REVIEW-1 P2-6): unchanged, to watch in the A/B.

## Hand-back state

Worktree `build-substrate-wire`, branch `max/substrate-wire`, head
`3a68ad4fd` (one commit on `c1dd8e2a1`). No uncommitted files. `target/` kept
for the integrator. No build, game or check running at hand-back. C: 20.4 GB
free (above the 20 GB floor; nothing freed or deleted here).