# SETTLE-WAIT-REFUTE-A - lens A, contract and data loss (12-02, Sonnet, docs only)
Target: SETTLE-WAIT-DESIGN-1.md. Read in worktree build-count-launch: host.rs plan_from_writers 11454, from_writers_stale, checked_flow 5996-6040, hand_back 8980, relay landing 10540-10570; shadow.rs title_wrote_in 6942, same_as_reference 7047, copy_back_done 6850, card_ahead 7108, stale_pages_in 5134; watch.rs landing 4148.
Sources: code graph NOT run (snapshot ~100 lines behind; worktree lines read directly). Kit graph skipped (contracts already hold LD/CP rows; the wait guards host copies, kit SILENT). Exa not needed.

VERDICT: BUILD THE COUNT ONLY (with the count fixes below). a-prime is NOT cleared to build: P0-1 and P1-1 must be answered by count and tests first. The count itself is read-only and found unsafe in nothing.

## P0-1  a-prime without VICTORY_REPLAN_ASK=1 breaks CP-A25 (stale byte to the card)
Sequence: submit N asks the watch (number A). Flight F lands between A and the check: landing() notes the pages (number n > A) and merges into title memory. a-prime drops the piece (pending empty = merged). R's refresh answers pages from the asking's `written` snapshot (stale_pages_in): the note n is not in it, R.copied >= its old write number, so the page is judged clean and R keeps old bytes; the card reads an old byte the shader stored. The design's own sec.1 says the re-ask is what keeps CP-A25 and that P0-1 is open in 190231 (REPLAN_ASK unset).
Fix: the a-prime switch requires REPLAN_ASK=1 (refuse to start otherwise, log it). Order: decide landed (read pending) -> THEN ask again -> THEN refresh. The ask must come after the pending read, never before. T2 must put the landing between the first ask and the check, with R.copied between the old write and the note, or it passes without the re-ask.

## P1-1  journal-clean is not bytes-in-R: landing notes BEFORE the bytes go in
watch::landing (4148): "is about to go in": LANDED.note and writing() run before the merge (the landed_beside comment says noting before lets a copy read old bytes with a number above the note). If R was refreshed in N-1 during that landing, R.copied may exceed the note while R holds OLD bytes. Today the card_ahead mark makes "the next refresh take them whole". a-prime drops the piece and then relies on the journal; if the mark is released (done fence reached) or N-1's copy was unmarked, R is stale and no re-ask fixes it (number above the note).
Fix: dropped pieces are copied by bytes, whole, regardless of the journal (the ahead-mark path), not "the refresh takes them". New test T8: R copied between note and merge, landing finishes, a-prime at N: R must hold the landed byte; MUST FAIL if the drop relies on stale_pages_in.

## P1-2  "uncovered = landed" must be one read, per byte, under the locks
Landed proof = byte not in joined(W.pending) and the merge done. copy_back_done removes ranges only after hand_back / relay merge (9013-9044, 10565): sound for PC-memory W; carded W goes via card_back and the same done loop (keep the PC-memory restriction). Holes:
(a) same_as_reference reads pending, DROPS that lock, then takes `before`; copy_back_done can empty pending and give back the snapshot between them, so it returns None (U4 "no snapshot") for a piece that JUST LANDED. U4 is largely U2 in disguise: the U2/U4 split and the 70%/30% thresholds undercount a-prime and overcount a-double-prime.
(b) The cut must come from one pending read taken with `merging`, and pending re-read after the new ask; a piece in pending at either read stays in the plan (conservative: it goes through the unchanged check or wait).
(c) Relay: a range another flight in the air declared stays in pending (Flights.done): correct, not landed.
(d) "W not in the line" is neither needed nor sufficient (a flight taken by the relay is out of the line while pending still covers it): decide on pending only.

## P1-3  the count can read wrong
- C2 classifies after title_wrote_in returned, so pending is a later read than the one that gave Unknown (P1-2a). Fix: have same_as_reference return the reason (from its own reading) and count that.
- C2v compares title at the check with title after a ~10 ms wait: title writes in that window show as "differ" (noise, not 0), and it cannot show a landing that finished before the check. Fix: take the check-time bytes in the same section as the pending read (under `merging`), and also count U2 bytes the journal says the title wrote since, to subtract noise. Keep the planted positive control (T6).
- Missing C6 (decides P1-1): for U2 pieces, pages where stale_pages_in says clean for R after the re-ask but R.copied > landing note (journal would skip them). a-prime needs 0, or the whole-copy fix.
- C5: writers_landed waits on line.by_copy being rebuilt, not on the landing itself. If the ~10 ms is relay rebuild lag after the landing, a-prime (which leaves by_copy alone) is mis-priced. C5 must split "pending empty" from "by_copy rebuilt".

## P2  overlap, LD-A15, tests
- Overlap (T and S): for a landed piece the merge (shader-wins on a same-byte race, user sign-off 12-01) already decided; title memory is the one truth, a later title write is newest. a-prime never serves overlap from W's buffer; Bytes stays refused. Could not break.
- Cut at pending's edges must be byte-exact; the journal is per 4 KiB page. Add a T4 case with the cut inside a page (off-by-one = lost shader byte).
- Tests that pass on a no-op: T7 passes on today's code (the wait also satisfies it): it must run on the a-prime path and fail with the ask removed. T1 is about serving Bytes, which a-prime never touches: weak. T5 is fine only if one case forces a-prime on (stated). Missing must-fail cases: T8 (above); T9 landing finishing between the pending read and the ask (landing racing the refresh): result is the card copy (covered) or title (landed), never old; T10 snapshot given back between pending read and `before` lock must classify as landed (P1-2a).
- a-double-prime later: a predicate on one writer's pending needs a wake from copy_back_done, or it is a lost wake-up (the 10 ms again).

## Tried and could not break
Ask/read/submit order: checked_flow takes m0, asks, replans, asks again if moves differ; a-prime fits it if the pending read is placed as in P0-1. Our own landing marking pages clean: landing() marks written (landed_beside after the bytes), except the before-bytes race of P1-1. Pending emptied before the merge: not possible (done only after merge). LD-A1 / LD-A15 serving for Bytes: unchanged. Count off = byte-identical: it only reads.
