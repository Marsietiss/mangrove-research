# PREP-GAP-1: why Larp prepares in 3-7 ms and we take 24-28 (MAX, 2026-12-07 18:2x)

## 1. Boundaries are the same (CODE)
Both trees share `Host::submit`: "preparing" starts at `started` right after `shadow::preparing(this_submission)` and ends at
`submitting(2)`, settles of flights subtracted (Larp `ref\larp-scout-20261207\crates\larp-gpu\src\host.rs:9767-10177`; ours
`build-integration\crates\victory-gpu\src\host.rs:13479-14023`). Same counter, same frame line.

## 2. Workloads (MEASURED)
| | draws | preparing | copies | frame |
|---|---|---|---|---|
| Larp v1.1.12, this PC (ref\larp-run\logs\max-ref.log.err, 5 s windows, gameplay) | 6,227-7,208 | **2.7-4.9 ms** | 0.0 ms, 0.3-0.4 MB | 24.0-27.8 ms |
| Larp, heavier | 10,128-11,662 | 5.3-9.2 ms | 0.0 ms, 0.3 MB | 26.3-48 ms |
| ours, run 20261207-163821 phase off (exe 48d562e1f, shop pose, prep_split=1 live = instrument on) | 5,430 | **25.1-25.7 ms** | 7.9-8.3 ms | 36.0 ms |
Limit: Larp's log has no per-stage split, so Larp's side of each row below is bounded by its total (<= 4.9 ms), not measured per
stage. Ours is with the stage instrument on; the clean A/B of 18:16 (PREP_SPLIT=0) gives the uninstrumented total.

## 3. Ranked decomposition (ours MEASURED 163821 off phase; Larp = what it does instead, CODE)
| rank | our stage | ours ms (submitting thread) | other threads ms | Larp | architectural difference |
|---|---|---|---|---|---|
| 1 | copies (refresh bytes, steps +8.0, flush +0.3) | 8.3 | - | 0.0 ms, 0.3-0.4 MB | we re-send host copies every submission they changed: ~30 MB/frame, of it **windows 21.8 MB (322 refreshes)** + two-sided card copies 3.9 MB (584) (HEAP-ONE-1 copy-engine line, 12-07). Larp has NO windows ("windows of title memory outside buffers 0 alive", its log): streamed geometry lives in card-buffer pieces, the title's addresses are rewritten (pieces.rs), so nothing is re-sent. Host copies exist in both (Larp 6,448 alive 1,038 MB) but Larp's are final per lock generation (finals.rs) or card-owned (wcheap "taken") |
| 2 | ask (write-watch / guards / refresh asks) | 6.2 | kernel asks 20.3, refresh_ask 10.0, guards 6.0, faults 4.6 (~41 ms CPU) | none for the heap (17 title hooks), none for final / taken buffers | we discover writes by asking the OS per copy per submission; Larp is told by the title. Of our kernel askings 166/frame touch the 185 MB graphics heap = 17.5 ms all threads (heap twin line) |
| 3 | steps bookkeeping (refresh 28,345 + fill 13,356 steps, no bytes) | 3.7 | - | ~0 (nothing re-sent) | scales with rank 1's re-sends |
| 4 | front (front_spans) | 2.9 | - | bounded by its total | refresh of title buffer copies' front spans before the steps; same machinery as 1-2 |
| 5 | card (card_record 1.6) | 1.7 | - | not present (GUESS) | our card-side copy plan (VICTORY_CARD_STEPS=2) |
| 6 | tail 1.2, heaps_wait 1.2, under 0.6, gather 0.4, declare 0.1 | ~2.4 | - | bounded by its total | generic |
| | **sum** | **25.2** | | **2.7-4.9** | gap 20-22 ms |
Outside "preparing", same thread: sweep 2.4, sending 1.7, settles 0.8, card_plan 0.8 (Host::submit 31.6 ms in all); copy-back
thread 7.8 ms landing (Larp copying back 0.0).

## 4. What is recoverable on the critical path (MEASURED 163821)
The frame is the submitting thread: 35.1 ms working of a 36.0 ms frame; the card is busy 25.5 ms and idle ~10 ms waiting for us.
So removing X ms of submitting-thread work buys min(X, ~10) ms of frame time on this scene; past that the card (25.5 ms) holds the
frame. Larp's own frame here is 24-28 ms: Larp is card-bound at about our card time. Estimated recoverable frame ms per row:
rank 1 up to ~8 (MEASURED cost, removal GUESS); rank 2 up to ~6 plus less contention for the title's cores (U_Lim);
rank 3 ~3.7 with rank 1; ranks 1-3 together exceed the ~10 ms ceiling, so the first mechanism that removes ~10 ms of them
reaches the card bound; further CPU work then buys nothing until card time falls.

## 5. Highest-value opportunity
Rank 1 + 3 (and the window part of 2) are one population: the streaming pager's windows (21.8 of ~30 MB, plus their asks
and steps). Larp's mechanism for it is pieces (streamed geometry in card-buffer pieces, title addresses rewritten). It is
LARP-PIECES-1: census G2-0 is in exe 9a06b22b4 (VICTORY_LARP_PIECES=census), the live stages G2-1..G2-5 are built and
checkpointed on max/larp-pieces 6f1830688 (compile-checked, tests not run, not merged). Rank 2's heap part (heap hooks,
HEAP_HOOKS=take) is parked by the user (broken picture, no prep gain: 24.3-24.7 ms in run 175956).
Next: (a) census launch on 9a06b22b4 with VICTORY_LARP_PIECES=census + copy-engine log (confirms the window share in bytes and
the census's DANGEROUS counts = 0); (b) module tests of 6f1830688 through the lock, merge, one live arm L off/on with the
recorder and a 30-frame sheet + blink map.
