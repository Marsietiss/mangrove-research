# LADDER-LAUNCH-2: done ladder, second shop launch (correctness track, count only)

Run 20261203-000734 (shop, 190231 set level 0, 2 x 60 s, ran to the end), exe max/done-ladder 6117bef5e (C8EB1A6F),
VICTORY_RING_BOOK=1 (check) + VICTORY_DONE_LADDER=1 + ringbook=info. Line gate PASS, VOID not seen, no leftover game.
Frame 44.09 / 44.23 ms (matched draws; ladder-2 vs ladder-1 within noise). All MEASURED from the last ladder line.

## Pass test (set before the run): PASSED
- Ring events seen: takes 361,730, give-backs 361,729, give-chain cuts 0, bases known 216.
- No-chunk reasons sum 586,671 = no-chunk count (check ok; shows no leak, not that a reason is right).

## The answer: an ADDRESS-DOMAIN mismatch, not missing coverage
- L0 opened, 589,685 runs (16,749 MB); judged 0 (0.0 %). Dropped 4,585 (early ring-slot overrun).
- EVERY one of the 586,671 no-chunk copies: 'address below every base'.
- Ring globals as the hooks read them: start 0x3da40000, length 0x1b00000 (27 MiB), chunk 0x20000 (128 KiB).
- The copy census puts the L0/GPU-RO ring at 0xd7c0000 +27 MB (PERF-LAUNCH-1). Same size, different address:
  the L0 runs are recorded at one address of the ring, the ring book's globals hold another (GUESS: the same
  physical ring mapped at two virtual addresses, or one is a GPU-side address). U_Lim until shown.
- Ring book's own line: booked 361,094, reuses 360,878, epoch_violations 0 (its own check, not the ladder's).

## Cost (I_Lim, target < 1 ms/frame MISSED)
- Ring-book hooks 29.7 ms 'per frame' summed: slow path 1,066,308 calls / 533,154 reads / 28.6 ms; take 0.41 ms;
  give-back 0.17 ms; writer 0.52 ms (0 reads). Frame 44.1 ms vs 43.0-43.6 in PERF-LAUNCH-1 (other counts on) =
  within launch noise, so the hook time is mostly off the frame path or overlapped: overhead UNKNOWN.
- The slow path is now the cost (0.5 reads per call; ~27 us per call: GUESS the book mutex, not the reads).

## Verdict
None. Still no correctness statement of any kind about L0 (A/B/C/D all UNKNOWN). ABSENT is unsayable in this build
(flip/present unhooked). Next: (1) map an L0 run address into the ring book's domain (find where each address comes
from; prove the alias by mapping record or byte compare), (2) slow-path cost. Then launch 3.
