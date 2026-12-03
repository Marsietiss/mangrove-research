# SETTLE-REFUSE-LESS-1 - the compare-first cure for the settle wait (12-02, build sub-agent)

Branch max/settle-count, worktree build-settle-count, head a5be8ac4d (settle compare count + Coz).
Behaviour change behind a switch, default off = byte-identical old path. Nothing run, nothing pushed, no exe.
Sources: graphify-notes used (settle topic); code graph SKIPPED (snapshot behind the merged head, every line
below re-read in build-settle-count); kit graph SKIPPED (the wait guards host shadow copies, kit SILENT, the
LD/CP/WT rows are already in docs/contracts from kit 10.0.26100.9661); Exa SKIPPED (nothing outside our code
decides a host shadow compare).

## 1. What the cure does (CODE)

The measured settle (~8-9 ms/frame) is one `relay_wait(WHY_READ)` per frame on the submitting thread
(`wait_for_other_writers`, host.rs:11510), entered when `from_writers_checked` gets `Checked::Wait(TitleWrote)`.
That refusal comes from `from_writers_stale` (host.rs:11653): a planned piece whose `writer.title_wrote_in`
(shadow.rs:6942) returned `Unknown` (could not tell) refuses the WHOLE plan. `Unknown` is `same_as_reference`
(shadow.rs:7165) returning `None`. The measured run (SETTLE-COMPARE-COZ-1) found these pieces are U6 (writer in
the air: covered by one `pending` range, snapshot and title readable) and that 0.95 of 1.00 title-wrote refusals
had ZERO byte change after the wait (CMP zero-change). So the wait was for a landing that changed nothing: the
piece was provably equal but the check could not tell it at that instant.

Why the check could not tell: `same_as_reference` reads `pending` (lock, clone, RELEASE), then takes
`merging.write` + `before.lock`. Between the pending read and the snapshot lock, `copy_back_done`
(shadow.rs:6850, takes pending then before, NOT merging) can empty `pending` and give the snapshot back, and a
relay re-declaration can re-populate them; the split read answers `None` for a piece that a single held look
resolves (REFUTE-A P1-2a). The probe (`settle_probe`, shadow.rs:6967) reads them in ONE section and resolves it.

The cure: `VICTORY_SETTLE_REFUSE_LESS=1`. In `from_writers_stale`, an `Unknown` piece is re-compared by
`Shadow::refuse_less_equal` (new): title memory against the writer's reference bytes (the `before` snapshot for
a PC-memory writer, the CPU side `data` for a card writer), with `pending`, the snapshot and title memory read
in ONE section under `merging.write` (then pending, then before, the order `copy_back_done` takes them). If
PROVABLY equal (`Some(true)`) the piece is `PageNotBytes` (holds): the plan is served on the card instead of
waiting (refuse less). If differing (`Some(false)`) or unresolved (`None`) the piece stays `Unknown`: the wait
is KEPT (fail-closed). A refusal is skipped only when EVERY piece holds and the check would have been stale
without the cure.

This is the EXISTING `PageNotBytes` serve path (`plan_from_writers` -> `send_from_writers`, a card copy from the
writer's buffer queued behind its flight): the cure only reclassifies `Unknown` -> `PageNotBytes` when the bytes
are provably equal, the same condition the shipped serve path already uses. It creates no new serve path. The
plan still goes through `checked_flow`'s move check (`line_moves`) and re-ask on Again, so a landing that moves
the line after the compare is caught (re-plan or wait).

## 2. Correctness argument (why no byte is lost)

The card copy serves reader R from writer W's buffer, queued AFTER W's flight F (queue order). Per byte of the
piece: where F's shaders store, R gets the card bytes (F ran first); where they do not, R gets W's reference
bytes. The cure serves only when title memory == W's reference over the whole piece (proven under the held
locks). So R gets card bytes where stored, title bytes elsewhere = LD-A1.

- A LANDING between the compare and the card copy: the landing merges card bytes into title memory and reads
  W's buffer; it does not change W's buffer, so the card copy still delivers the same bytes. Title memory gets
  the merge (not lost). If the landing rebuilt `by_copy` (moves the line) before the send, `checked_flow`'s move
  check catches it (Again -> re-ask, or Wait). The compare itself holds `merging.write`, which keeps a landing
  (`merging.read`, shadow.rs:9019) and a merge-under-writes (`merging.write`, shadow.rs:7479) out until it is
  done, so title memory and the snapshot cannot change DURING the compare.
- A TITLE WRITE before the compare that differs: the compare reads live title memory, sees the difference,
  answers `Some(false)` -> the wait is kept. A title write equal to the reference is a no-op (served correctly).
  A title write AFTER the compare is in the existing serve path's window (the compare is at the same point as
  the shipped `PageNotBytes` compare, after `ask_once`); the cure does not widen it. The write watch journal
  notes it and the next refresh takes it (as today); a write after the title's submit call is its race (CP-A25
  freedom, CP-A2).
- Fail-closed: in place, not covered by one declared range, no snapshot, title memory unreadable -> `None` ->
  the wait is kept. Differing -> `Some(false)` -> the wait is kept. Only `Some(true)` serves.

Locks acyclic: `merging.write` -> `pending` -> `before`. `copy_back_done` takes pending -> before (no merging);
`merge_under_writes` and `same_as_reference` take merging -> before (exclusive merging, serialized with the
cure); landing takes merging.read (serialized). No path takes pending or before while holding merging in the
reverse order, and no path holds before while wanting pending or merging. The probe already uses this order
(try locks); the cure uses blocking locks in the same order.

## 3. Contract map (docs/contracts, kit 10.0.26100.9661)

| Rule | What the cure does | Verdict |
|---|---|---|
| LD-A1 (one copy; bytes the GPU never stores keep the CPU value) | R gets card bytes where F stores, title bytes elsewhere; served only when title == W's reference | KEPT (the existing serve path's argument) |
| LD-A2 / LD-A3 (GPU write visible after a release with write-back) | The cure removes the submit thread's wait only; it tells the title nothing early, the landing still publishes via the relay | KEPT (unchanged) |
| PB-12 (a write to a held page loses no bytes; pre-write lands before the notice) | The compare holds merging.write (a landing waits); a landing after the compare merges into title (not lost); the move check catches a line move | KEPT |
| CP-A25 (a submission reads every title write before its submit call) | The compare reads live title after ask_once; a differing write before it refuses; the post-compare window is the existing serve path's, not widened | KEPT (as the existing path) |
| CP-A14 (host copies are artefacts; store only what the card changed) | The landing merge is untouched | KEPT |
| WT-A1 (a title thread writes anytime, no fault, no wait for GPU) | The cure adds no wait or fault on title threads; it removes a submit-thread wait | KEPT |
| WT-A3 (a write to uncommitted memory faults) | Unreadable title memory -> read_into fails -> None -> fail-closed | KEPT |
| HACKS1-REFUTE P0-1 (after a re-plan the write watch is re-asked; no pre-landing bytes) | The cure does not re-plan; it resolves at the check. checked_flow re-asks on Again. The compare reads live title under merging, not pre-landing bytes | KEPT |
| LD-A15 SILENT (title and GPU store the same byte in flight) | The cure never serves a differing byte; equal-only | SILENT stays (nothing new served) |
| Kit on host shadow copies (MEM/LD) | The wait is a host-internal choice, stricter than the contract (which only needs the title to see bytes after it is told, LD-A2/A3) | SILENT; the cure relaxes the host rule only where bytes are provably equal |

## 4. Switch table

| switch | kind | default | what |
|---|---|---|---|
| VICTORY_SETTLE_REFUSE_LESS | launch | 0 (off) | The cure: an Unknown piece provably equal serves (no wait); differing/unresolved keeps the wait. Implies VICTORY_SETTLE_COUNT (the frame line and counters). Off: byte-identical old path (one OnceLock read, no compare, no lock). |
| VICTORY_SETTLE_COUNT | launch | 0 | unchanged (the census). |
| VICTORY_SETTLE_COMPARE | launch | 0 | unchanged (count-only post-wait compare). Independent of the cure. |

## 5. Counters (per frame, only with the cure; the count-only line is unchanged)

- RL refusals skipped: checks the cure made non-stale (a TitleWrote wait avoided).
- RL pieces served equal / differing kept / unresolved kept: the per-piece decisions (fail-closed counts).
- RL eliminated ms (approximate, next relay rebuild): for each skipped refusal, the wall time from the skip to
  the next `by_copy` rebuild (the relay take stamp), resolved at the frame line; the wait the submit thread did
  not do. Approximate (the next rebuild may land a superset of the needed writers); the A/B's exact eliminated
  time is the off-arm minus on-arm `ms title-wrote`. RL skips unmatched: skips with no rebuild found yet.

## 6. Tests (must-fail each)

shadow (device):
- M1 refuse_less_equal_differing_byte_waits: title differs from the reference by one byte -> Some(false); the
  integration check stays stale (wait). MUST FAIL if a differing byte serves.
- M2 refuse_less_equal_unresolved_waits: not covered / no snapshot / in place / unreadable -> None; the check
  stays stale. MUST FAIL if an unresolved piece serves.
- M3 a_landing_between_compare_and_refresh_is_not_lost: the compare holds merging.write (a landing waits during
  it); after the compare a landing's bytes are in title memory and the move check catches a line move. MUST FAIL
  if the compare reads pre-landing bytes or a landing's byte is lost.
- M4 byte_exact_positive_canary: title == reference (material bytes M) -> Some(true), the check serves
  (stale=false); the reference delivered == M. Control: title = M' -> stale=true. MUST FAIL if equal does not
  serve or the served bytes are not M.
- refuse_less_off_is_byte_identical: with the cure off, an Unknown piece stays Unknown (the check is stale), no
  compare, no lock taken. MUST FAIL if the cure runs with the switch off.

settle_count (host-only, pure folds):
- the_cure_counters_fold: rl_skipped / equal / differing / unresolved accumulate; eliminated_us resolves a skip
  against the next rebuild; unmatched kept. MUST FAIL if a differing piece counts as skipped or eliminated_us
  charges nothing.
- the_cure_line_fields: the RL fields appear once each only with the cure; off the line is unchanged. MUST FAIL
  if a field is dropped or appears off.

## 6b. Tests run (build-settle-count)

- settle_count (host-only, single-threaded): 19/19 = 16 existing + 3 new cure folds
  (the_cure_counters_fold_and_eliminated_ms_resolves, the_cure_line_fields_only_with_the_cure,
  the_cure_off_counts_nothing).
- shadow (device): the 3 new cure tests pass (the_cure_compare_serves_only_provably_equal_bytes
  [M1/M2/M4], the_cure_compare_holds_the_merging_lock_and_pending [M3],
  the_cure_check_keeps_the_wait_unless_provably_equal [fail-closed integration]).
- MUST-FAIL PROVED BY MUTATION: making refuse_less_equal ignore differing bytes (return Some(true)
  for any covered piece with a snapshot) made the_cure_compare_serves_only_provably_equal_bytes FAIL
  (left Some(true), right Some(false)); reverted.
- The Unknown-resolves-equal serving is the timing race the cure fixes (REFUTE-A P1-2a); in a stable
  single-threaded state Unknown ⟺ refuse_less_equal None, so the serve decision is proven at the
  compare level (Some(true) iff title == reference) plus the wiring (equal → holds) plus the
  rl_skipped fold. The live intervene A/B is the end-to-end proof (MAX runs it).

## 6c. Check (tools/check.py vs base 4030004c9)

`- 21:32 CHECK build-settle-count a5be8ac4d+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 124/0; inplace 15/0; replan 23/0; lock 158/0; smoke 334/0; settle_count 19/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-212942-build-settle-count.log`

(shadow 124 = 121 + the 3 new cure device tests; settle_count 19 = 16 + 3 cure folds.) The first
check run flagged smoke `modules::xmem::tests::copy_page_mappings_lets_a_title_map_run_between_ranges`
as NEW; it is a pre-existing flake in victory-hle (a crate this change does not touch), passes
single-threaded and on the re-run (smoke 334/0). Not caused by the cure.

## 7. Not checked / limits

- No real run: the cure is exercised by unit folds and device probe/check tests, not a live frame. The intervene
  A/B (cure on vs off, matched draws, shop) is MAX's to run: it reports eliminated wait ms AND frame ms.
- The eliminated ms counter is approximate (next rebuild); the exact eliminated time is the A/B's off-minus-on
  `ms title-wrote`. One scene, one card, one driver for every number.
- The post-compare title-write window is the existing serve path's (not widened); the cure inherits its
  correctness. The compare holds merging.write briefly (as same_as_reference does today), blocking a landing for
  the compare's duration (~0.02 ms for 100 KB, GUESS).
- All limitations I_Lim/U_Lim; nothing declared impossible.