# S3-ASK-LOOP-1: include EVERY asking in the per-reservation loop (design)

Base max/substrate-wire head 3a68ad4fd. User direction: "now include every asking in the
loop". Problem (MEASURED run 20261202-070512): asking 4.5 ms / ~4927 MB walked / 95 askings
per frame; the coalescing (ASK_FLUSH=1) cut the count (504->95) but per-copy askings still
walk individually. Goal: one walk per noted reservation per FLUSH; every asking in that
flush (ahead, more, and every per-copy writes) answers from the journal.

## The askings outside the loop today (CODE, watch.rs)

- ask_ahead (:924) and ask_more (:1056,:1065) return early when pieces.len() < 2, so a LONE
  range is never coalesced/asked by the flush; it is left to the per-copy path.
- writes_with (:1760, and :1788 on the skipped-view retry) calls kernel_written(first,last)
  per copy whenever answer_ahead/owned/published do not cover the range. That is the
  per-copy WALK (the 95 askings / 4.9 GB).
- ask_more's coalesced lone-reservation-span branch (:1099) only fires for a single
  coalesced piece reached past the early return; a lone input piece never reaches it.

## The change (all under ask_by_res() = ASK_FLUSH=1 + a reservation noted; off = old path)

1. A helper `ask_reservation_once(first, last) -> Option<answer>`: when by_res and the range
   lies in a noted reservation (lowprivate::touches / run_covers), find that reservation;
   if journal.ahead does not already cover it THIS flush, do ONE kernel_written over the
   reservation's runs (by_allocation over the whole noted reservation, coalesced), journal
   the union (j.ahead += reservation span, j.note_any the written pages, ahead_asked = now);
   then return the journal answer for [first,last). If already covered this flush, return
   the journal answer with NO kernel call. Re-asked each flush (journal.ahead is per-flush),
   so a write between two flushes is still found.
2. writes_with: at the fallthrough (:1760), when by_res and the range is in a noted
   reservation, call ask_reservation_once instead of the per-copy kernel_written. Ranges
   OUTSIDE noted reservations keep the old per-copy path byte-identical. refused/None and
   the guarded/view branches unchanged (fail-closed).
3. ask_ahead / ask_more: when by_res, do NOT bail on a lone piece that touches a noted
   reservation; route it through ask_reservation_once (one walk) so even a lone asking is
   in the loop. Multi-piece coalescing unchanged.
4. Counters: walks per frame should drop to ~ (reservations touched x flushes); add/keep a
   per-frame "reservation walks" count and the per-copy-asking count so the A/B sees the
   per-copy walks go to ~0 for noted reservations.

## Contract / must-fail

- MEM-7 (write tracking): a title write between two flushes is still found (the reservation
  is re-asked each flush; journal.ahead does not span flushes). MUST FAIL if the cache
  spans flushes.
- A lone range in a noted reservation is asked once (in the loop), not left to a per-copy
  walk. MUST FAIL if the lone early-return remains under by_res.
- Every per-copy asking inside a noted reservation answers from the journal (no
  kernel_written) when by_res: the per-copy walk count for noted reservations ~0.
  MUST FAIL if writes_with still walks per copy under by_res.
- Off (by_res false): byte-identical old per-copy path. Positive control.
- A range outside noted reservations: unchanged per-copy path. Positive control.
- kernel refusal / None: fail-closed to the copy/guard path, unchanged.
- PB-19 (GPU DMA blind): unchanged; declared landings still noted (the journal note path
  is the same).

## Cost

One walk per noted reservation per flush (~185 MiB x flushes) replaces ~95 per-copy walks
(~4.9 GB). At the MEASURED ~0.9 us/MB walk, ~17 flushes x 185 MiB = ~3.1 GB = ~2.8 ms vs
4.5 ms, AND the per-copy asking latency disappears from the refresh threads. Net gain
modest but real; the A/B reads it. Do NOT ResetWriteWatch to hide bits.

## Verdict sought / gate

Build in one commit under the existing ASK_FLUSH/ask_by_res gate (off = byte-identical).
check.py alone. Independent review before any run (the asking path is correctness-critical:
a lost write = the stretch class). MAX reads the diff. Then the user's play / A/B reads the
asking line (walks / askings / ms) against the picture.