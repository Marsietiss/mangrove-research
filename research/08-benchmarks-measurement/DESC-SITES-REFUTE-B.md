# DESC-SITES-REFUTE-B (lens B: cost, evidence, can the tests fail) - 2026-12-02, Sonnet, docs only
Sources: code graph NOT run (read watch.rs/descriptor.rs lines directly in build-count-launch; the lines are small and the graph is a snapshot); kit graph skipped (no console promise changes the cost); Exa skipped (not expected). Log: 190231 victory.log, ANSI stripped, 385 per-second lines.

## Verdict: DO NOT BUILD the hooks on today's numbers (stage 1 count only if one cheap scene run is wanted first; stage 2b is dead by its own go rule)

## Current ms split (MEASURED, run 190231, 385 one-second lines, shop/play)
- Line (descriptor.rs:768): `per frame 206.1 changed heap pages, 33236 slots looked at, ... 4.76 ms (0.63 ms waited for) ... 4.1 MB read; 1.73 ms asking, 0.63 reading and comparing, 1.52 making; heap range asked about 925.7 MiB`.
- Mean over the run: heap-sync thread 4.0 ms a frame (4.5 ms on frames with >100 pages), submit-thread wait 0.63 ms a frame (0.69 on the busy ones). Max single second: 16.5 ms thread, 10.2 ms waited (spike seconds; not located, probably loads).
- So the "13 ms" is STALE: descriptor.rs:209-213 describes session play-1125-0203 BEFORE HEAP_SYNC_ASIDE; WORKBOARD 03:3x "13-14 ms" was a fox-all run (other exe, other switches, 50 ms frame, diag build). Today: 4 ms thread, 0.63 ms on the critical path. "470,000 slots" is also stale: 33k looked at now (DESC_MIRROR_CAP 925 MiB, poll_end).
- Split of the 4 ms: ask 1.73 (43 %), read+compare 0.63, make 1.52. Hooks can only remove ask and part of read; `make` (classify, mirror, tabled/wait) stays.

## P0 (blocks building)
1. The go rule fails on the data we already have. Ceiling of stage 2b = ask 1.73 + read 0.63 = 2.4 ms of the thread, minus take/F2/F3 cost, so < 3 ms (rule i). Submit wait 0.63 < 1 ms (rule ii), so no frame-time claim even in the best case. Sequence: build 9 patch windows + stubs + W2 imports + W3 marks, run count, read V==0, then 2b still fails (i) and (ii). Smallest fix: do not build; or, if the author wants to confirm on a worse scene, run ONLY the existing log on road / world load / cutscene (no new code): the line above already prints A/R/K and waited. Build the count only if one of those scenes shows ask+read >= 4 ms AND waited >= 1 ms sustained.
2. Doc section 0/7 treat 13 ms as "measured today"; it is not (see above). Smallest fix: replace with the 190231 line quotes; strike the 470k and the "13-14 ms" from section 7.

## P1
1. Stage 2a is ALREADY IN THE TREE (open question 1 answered). watch.rs `take_with` (about L2140-2160) returns dirty 4 KiB part ranges when `VICTORY_TAKE_PARTS` is on (default; page-level `last==0` first sight = WHOLE). Evidence: 206 pages and 4.1 MB read = 20 KB a page, a whole-page read would be 13.5 MB. descriptor.rs:536-542 iterates those ranges, `read_into` per range. The "scan reads whole 64 KiB pages" claim (section 0, 230 x 2048 = 471k) is wrong today; 2a would save nothing. The remaining cost is the kernel ask (1.73 ms, GetWriteWatch over a 925 MiB range), which neither 2a nor hooks-for-read touch; hooks save it only by dropping the watch for that heap, and F2 (watch asked once a frame) keeps most of it.
2. Cost model is in ms for the saving but the hook side is GUESS ("12 instr, 0.3-1.5 ms spread over recording threads"). The title threads are the CPU-bound side (about 40-44 ms frame); +0.3..1.5 ms of title-thread time can exceed the 0.63 ms the submit thread waits. Rule iii (+0.5 ms) is right but, by the numbers, the hook cost may be larger than the win. Smallest fix: write "net = save on submit wait (0.63 max) - title prep delta" and state the break-even.
3. THEIRS (90 -> 1 ms, 15-16 ms thread with 290 pages, ~600k slots; mavis 21 -> 0): other trees, other hardware, and their "90" sums "descriptor sync + heap pass" (includes a pass we do not have under the same name). Their baseline had no aside thread and no part reads. Valid for us: only the site bytes (MATCH in our image) and that six stores alone leave 150-300 records a frame (needs memcpy hooks). Not valid: any ms saving. Label as THEIRS, no inference.

## P2
- T3 control is right (detector vs bytes already updated), but the count's "changed-not-marked" is computed from `Copied::changes` of the same round; the doc's re-check against the next round's take (late L) is the guard. Add a test where the mark arrives AFTER the take and the record is rewritten again: must count as late once, not twice, else V is masked.
- Scenes: all of stage-1 go criteria are per scene, but only shop was measured in 190231; the 10.2 ms wait spikes show other conditions exist. The doc's "shop, road, teleport, cutscene" is right; none of road/cutscene data exist yet.

## Tests T1-T10: would they pass if the claim were false?
- T1 (unhooked write stays stale, F2 on makes it): has its must-fail. Positive control present. OK.
- T2 (other bytes patch nothing): fails if the all-or-none rule were per-site. OK.
- T3: control stated. OK, see P2 for the late case.
- T4 stress 1e6 iterations: a no-op mark would fail it (names every slot). But a store-buffer race rarely shows on a test host; T4b model is the real guard and is deterministic. OK. Gap: T4 passes if the taker simply scans everything (fallback masks); run it with F1-F3 off, say so.
- T5, T7, T8, T10: each states what must be seen without the fix. T9 "must fail with W3 off": OK.
- T6 ported lobomfz tests check bytes and registers, but not flags or the red-zone assumption (GUESS-ABI); a stub that clobbers flags before the `cmp` would pass if the harness does not run the real `cmp`/`movzx` tail. Add the tail into the harness.
- MISSING: a test for "mark set, chunk byte lost" (read-before-set chunk store) is T4b only; no test that a WRONG slot index (off by one chunk, +/-32 B) is caught. T6 straddling chunk 0-1 partly does it; add: slot 127 vs 128 boundary, must fail with a shifted index.
- Count blindness: changed-not-marked is blind to a record the title wrote and the store pass (our own mirror/mirror_run, W3) already updated in `Copied` before the count (that is T3's control; keep it as a runtime assertion, not only a unit test). Alias writes (MEM-A16) are blind in both scan and count: SILENT for us, counted only via "page the watch did not report".

## What I tried and could not break
- Site bytes (all 9 windows MATCH offline), all-or-none patching, unconditional chunk store (TSO argument is sound), fallback latch (fail closed), WC refusal, contract map rows (A25, A13, A2, LD-A1). The design is sound; the problem is that the prize is not there. Counter still unknown: ms of the submitting thread blocked in sync, split per scene, is SYNCED[6] ("waited for"), already printed.
