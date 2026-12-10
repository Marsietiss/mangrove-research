# STRETCH-3-REVIEW: review of max/stretch3 7c2c7b1de (VICTORY_LARP_PIECES_ONE_COPY) (Opus 5.5, acct 2, 2026-12-08)

No game launched. Labels: MEASURED (run log / test log), CODE (source at 7c2c7b1de, file:line), EXT (Larp `ref\larp-scout-20261207`), GUESS.
Reviewed: `git diff c9cdfc51f 7c2c7b1de` (larp_pieces.rs, larp_pieces/core.rs, larp_pieces/tests.rs, shadow.rs). The larp_pieces files are the same in integration 422eab4f8 (the train merged 7c2c7b1de at 00:28).

## Verdict on 7c2c7b1de: RUN WITH CHANGES (two P1s, both proven by failing scratch tests)
The user said "so fix them" (00:29). The fixes are now a follow-up commit on `max/stretch3` (see "Fix" below). With that commit merged: **RUN** (larpmem2 + `VICTORY_LARP_PIECES_ONE_COPY=1`). Without it, do not run `=1`. `0` and `count` are safe either way.

## Findings
### P1-B: the copy-back for a shader write into a demoted piece runs BEFORE that write, then re-sends older bytes over it
- CODE: `Shadow::gpu_writes` (shadow.rs:7234) is called while a list is being RECORDED (it takes the `HostList`). Under `=1`, `Core::gpu_written` (core.rs:704-726 at 7c2c7b1de) queues the copy-back (`backs`, `Landing(None)`).
- CODE: `card::send_inner` (card.rs:815-890) runs before the lists of the next submission, on the same queue, in this order: land, orders, maps, the copy-back list, the ups, then the submission's lists. So the copy-back reads the card BEFORE the declared store runs.
- CODE: it lands once that submission finishes (`land`, card.rs:741-760). `landed` (core.rs:767) puts the piece back to `Yes` with `written=false`, so the next asking send re-sends title memory, which now holds the pre-store bytes, over the store.
- CODE: a second write declared while the piece is `Landing` is ignored (only `Yes` was handled). It is reverted the same way.
- Sequence: demoted piece D. List L is recorded and declares a write into D. Send of submission n queues the copy-back of D (old bytes). L runs (store). Submission n finishes. At send n+k, D lands, then is re-sent from title memory (old bytes) over the store. Readers after that see the store undone: route B is still open, now one write behind instead of at the making.
- Lean send (`larp_pieces_resend=tracked`, larpmem2) does not save it. After landing, the title bytes differ from the piece's hash (`Kept::look`, card.rs:135-147), so the up is sent. The first cycle may be skipped (landed bytes equal the making's); every later cycle reverts.
- MEASURED, failing scratch test on 7c2c7b1de (`locks\stretch3-review-test-1.log`): `review_b_copy_back_is_ordered_before_the_declared_write`: `left: 1, right: 9`.
- The author's test `stretch3_shader_write_into_a_demoted_piece_is_copied_back_first` (tests.rs:1362) passed only because it put the store on the card BEFORE `gpu_written`, which is the reverse of the real order.
- Fix (in the commit): with `=1`, a shader write into a demoted piece ends its re-sends: `Demote::No`, out of `resend`, `written` stays. The card holds the one copy from then on (EXT Larp `gpu_written`, pieces.rs:1039: the GPU's, nothing re-sent). A piece whose F2 copy-back is in flight is remembered (`written_landing`); at `landed` it becomes the card's instead of being re-sent. Cost of the route: none (no copy-back at all).
- What is given up: a title CPU write into such a piece after this point does not reach the card (same as Larp). The premise check still samples it while it has a hash (core.rs `sample`), and demotes it again if the title changes its bytes.

### P1-C: an ask past a piece's end into bytes no live piece holds is answered by the slot, whose bytes there nobody sent
- CODE: with `=1` under L+, `uncovered` (larp_pieces.rs:1087-1115 at 7c2c7b1de) answers any ask that STARTS inside a live piece from the slot, whatever lies past that piece's end.
- Who writes the slot's bytes past a piece's end? Only:
  - (a) another live piece's ups at its making, fill or re-send (core.rs `make` / `filled` / `take_with`; card.rs send CopyBufferRegion at `(number - r) % SLOT`);
  - (b) shader stores through the slot.
- Where no live piece lies, nobody writes them. Two cases:
  - Tile mapped (it is shared with the piece): the bytes are whatever a recycled heap tile held, i.e. another number's old bytes. CODE: `take_tile` (card.rs:498-508) reuses freed tiles uncleared; unmapping returns them to the free list (card.rs:619-621). Heaps are made without NOT_ZEROED (card.rs:483), so only a never-used tile is 0.
  - Tile not mapped: NULL-mapped reads give 0 on tiled-resources tier 2+ (GUESS from the D3D12 spec, not the kit).
- The old path served title memory there: the true bytes for anything the title wrote and no shader wrote.
- So `=1` turns these reads from correct title bytes into zeros or another number's bytes. Zeroed or foreign vertices pull to the origin: the same shape as the stretch (GUESS).
- MEASURED: how many asks hit this is unknown. Uncovered asks are 494/frame at 22:02:02 in run 235955, with no split by where the tail lies.
- MEASURED, failing scratch test on 7c2c7b1de (`locks\stretch3-review-test-1.log`): `review_c_ask_past_a_piece_end_into_no_piece_reads_bytes_nobody_sent`: card `0`s where title memory has `1`s.
- Also (CODE, GUESS on effect): an ask past the piece could run past the SLOT's end (pieces never straddle a slot, but an ask is not bounded). The slot answer then names bytes past the 1 GiB reserved buffer. A view past a resource's end is undefined: a possible page fault or device removal (GUESS). Larp avoids it with its TAIL (EXT pieces.rs header). Under L this was already the case before STRETCH-3 (pre-existing); under L+ `=1` made it new.
- Fix (in the commit): `uncovered` takes the ask's length. With `=1` it answers from the slot only if live pieces TOGETHER hold every byte of `[address, address+len)` inside one slot (`Core::covered_by_union`). Otherwise it keeps the old path, counted as new counter `C_OC_OVERRUN_GAP`, printed as "tail past every live piece, kept on the old path". An overrun into the NEXT live piece is still the slot's, which is the case the author's route C is about.

### P2 (not fixed; reasons given)
- **P2-A: no decider for which writer is newer at a making (Q2).**
  - CODE: the cut (`Core::one_copy_ups`) trusts a per-piece, sticky `written` flag and the `ended_written` spans. It never asks whether the title's CPU wrote those bytes AFTER the shaders.
  - Sequence: piece W written by shaders. The title writes W's bytes with the CPU, unannounced (premise breach; the author reports CHANGED 0.00-2.33 a window). The title makes object Q over them. Q's up is cut, and Q reads the shaders' older bytes.
  - Worse: a cut piece has no hash (`whole=false`), so the premise check (`Core::sample`, core.rs:973 `let Some(hash) = p.hash else continue`) and the undeclared-store probe skip it. A CPU write into a cut piece is never seen. Granularity is per piece, not per byte: a declared UAV range marks all of W.
  - Smallest real fix (I_Lim, not done here): at the cut, hash the title's bytes of W's span and compare with W's last whole-up hash. If they differ, the title wrote since and the bytes go up; count it. Cost: one hash per making over a written piece (rare).
  - Exposure GUESS: low. Larp's premise is that the title's CPU never writes placed buffers after the load, and the measured CHANGED is small.
- **P2-B: route-B variant still open (count only).** Re-sends of a demoted piece over ANOTHER live piece's shader bytes (`C_OC_RESEND_OVER_WRITTEN`) are only counted. MEASURED: re-sends that actually went up (re-sent minus left out) are small: 235955 at most 2.4/frame (22:01:51.281), median 0 over 111 windows; 225452 at most 3.0/frame except one window at 32.7 (20:55:30.294), median 0 over 56 windows. Cutting re-sends safely needs the kept-copy book changed (parts under one id would corrupt `Kept`), so it is not a one-liner (I_Lim).
- **P2-C: the clause's `unaccounted` is 0 by construction.** `C_UNCOVERED`, `C_OC_OVERRUN` and `C_OC_NO_PIECE` are counted in the same function, on every path. It can only be non-zero at a switch flip inside a window. It is not a check: treat it as "not an observer". The new gap counter is the real split.

## Answers by question
1. **Can a draw read wrong bytes with `=1`?** At 7c2c7b1de, yes: P1-C (tail bytes nobody sent) and P1-B (re-send of older bytes over a declared store). CODE plus failing tests. After the fix, the slot answers only where live pieces hold every byte. Bytes inside a live piece went up at its making or fill, or were written by shaders through the slot.
2. **Title CPU writes lost at a making?** Yes, possible (P2-A). Nothing decides which writer is newer: the shaders always win where `written` or `ended_written` says so, and cut pieces are invisible to the premise check. CODE; frequency GUESS (low).
3. **Copy-back ordering, blocking, cost (7c2c7b1de).**
   - Ordering: it never reads card bytes torn by our own queue. It runs after every earlier submitted list on the same queue (CODE card.rs header; whether the title's work can be on another queue is GUESS: the code says "the same (only) queue"). But it is always before the list whose write triggered it (P1-B).
   - Blocking: none. `land` takes only finished submissions, with no fence wait (card.rs:741-760).
   - Cost: one extra list plus ExecuteCommandLists per send with backs; a readback buffer from at most 32 kept spares of up to 1 MiB, else a CreateCommittedResource on the submitting thread; plus the landing memcpy. Demoted pieces total 0.2 MB (MEASURED, 235955), so the bytes are trivial. GUESS: under 0.1 ms/frame unless written demoted pieces cycle every frame, then up to about 0.5 ms (9.7 sends/frame). NOT MEASURED (the counter never ran).
   - After the fix this route has no copy-back: 0 ms.
4. **Off and count.**
   - `0`: same answers and same orders (CODE). Every new branch is gated by `one_copy_mode()`, one atomic load (perf.rs:118). The unconditional additions are no-ops on empty sets (`spans_cut` early return, `made_ups.clear()`). The log line gains the clause "OFF, not looked at": its text is not byte-identical, but nothing the title sees changes.
   - `count`: answers and ups unchanged (CODE `uncovered`, `one_copy_ups` with `cut=false`, `gpu_written` counts only; tests `stretch3_off_and_count_keep_the_old_answers` and the count case in `stretch3_pending_pieces_fills_and_count_are_not_cut`). It costs one CORE read lock per uncovered ask: about 494/frame, beside 13,968 book looks/frame (MEASURED 235955 22:02:02).
5. **Zeros and the positive control.**
   - At `0` the clause says "OFF, not looked at", so a zero there is never read as "no event".
   - The positive control (makings over another live piece's bytes) is NOT MEASURED in the real configuration: no existing counter shows it. Makings are 6.87-22.69/frame (MEASURED). Larp's doc says the title does make objects over others' bytes (EXT pieces.rs header). Whether it fires is GUESS: yes.
   - Route B's preconditions are measured non-zero (writes into pieces 55/frame, demoted 587; run 235955), so a zero `into DEMOTED pieces` there means no event.
   - The off-slot-writes count has no positive control.
   - `unaccounted` is vacuous (P2-C).
6. **Hang, crash, corrupt picture.**
   - Picture corruption: P1-C and P1-B (fixed in the commit). P2-A remains (low).
   - Hang or crash: the slot-crossing view under `=1` L+ (fixed by the same-slot check). No new lock hazard: `uncovered`'s CORE read guard is scoped, and no caller holds CORE (CODE: the `if` conditions in `answer_untimed` drop their guard). Nothing else found.

## Fix (commit on max/stretch3; diff also in `logs\STRETCH-3-REVIEW-fix.patch`)
- core.rs: `gpu_written` with `=1` ends a demoted piece's re-sends (no copy-back); `written_landing` plus `landed` hand an in-flight one to the card; new `covered_by_union` (same slot, no gap); counter `C_OC_OVERRUN_GAP` (COUNTERS 92).
- larp_pieces.rs: `uncovered(address, len, ..)` answers from the slot only when `covered_by_union`; the three callers pass `len`; clause and switch text updated.
- tests.rs:
  - B test rewritten for the new rule: `stretch3_shader_write_into_a_demoted_piece_ends_its_re_sends`.
  - New `stretch3_review_declared_write_into_a_demoted_piece_is_not_reverted`: the real order, plus the in-flight case.
  - C test: union, tail-gap and L cases, with counts.
  - New `stretch3_review_ask_into_no_piece_never_reads_bytes_nobody_sent`: plus the slot-crossing case.
- Test results: see the end of this note.

## Sources
- graphify-code: `explain shadow.rs::gpu_writes` (callees only; the snapshot has no larp_pieces nodes, as STRETCH-3 found), then the named files.
- Larp donor: pieces.rs header (TAIL, per-object pieces), `answer` :934, `gpu_written` :1039.
- Contracts: CP-A14 (no byte in title memory that neither the title nor a shader stored), LD-A1 (one copy), CP-A25 (the bytes a submission reads are the title's at that submission). P1-B breaks LD-A1 (a shader's store is undone by an older copy). P1-C breaks CP-A25 (a read at a number is given bytes nobody stored there). P2-A breaks LD-A1 the other way (a title store is lost).
- Kit: not opened (the contracts already carry the rules). Exa: not needed (no driver question; the NULL-tile behaviour is labelled GUESS).
