# PACE-COUNT-REVIEW-1 (independent, docs only; target: build-pace-count uncommitted diff + throttle/count.rs)

Verdict: RUN WITH CHANGES. Not run, not compiled; read only. The worktree HEAD moved during review
(send.rs hunk 831 -> 479, now f3ba29f09); the diff itself is unchanged.
Sources: code graph NOT used (docs-only brief; read the worktree directly, which is the truth for lines);
kit graph NOT used (GX-A21/22/23 read in docs/contracts/GX.md; the design's reading matches them); Exa not expected.

## Q1 Title-visible change: none in values; one lock risk
- No hook writes a return value, HRESULT or token; done() runs after the token write; hooks return ().
  Off = one OnceLock read per hook. Held.
- Lock order: BOOK is taken and released inside landed_frame/unlanded BEFORE the COUNT lock, never nested; present and
  resolve call card.landed() before the COUNT lock too. No cycle with BOOK/THREADS/STATS.
- P1-1 (verify): HostCard.landed() = host::landed_items() = `line().landed_items`, a BLOCKING LINE mutex lock.
  Level 0 never took it at the origin. Now taken on the TITLE thread at every origin (begin, present) and on the
  behind-queue worker (throttle::sent from queue/behind.rs Job::Present -> count::looked). host.rs uses LINE.try_lock
  for the menu ("never waited for"), so LINE is held long enough to matter. Sequence: lane holds LINE in
  submit/flight entry -> title stalls in frame_wait/present = timing change; deadlock if any caller of throttle::sent
  holds LINE (none found at host.rs 17244/17269, queue.rs:1202, behind.rs:895; not all paths traced).
  Smallest fix: try_lock read in the count (host::landed_items_try) and skip that look on contention (counted), or
  mirror landed_items in an AtomicU64.

## Q2 Blindness
- P0-1 UNIT MISMATCH, token vs frame. Book frames are the title's PRESENT COUNT (queue.rs FRAMES+1, every Present
  call, planes or not); T is the origin's TOKEN count (frame.rs FRAME). The count uses T-P and next-1 as Book frames
  (target, depth, landed_frame). They agree only while presents == tokens 1:1 from the start. The throttle itself does
  not assume it (origin_wait_for maps token -> frame through Present.token; Book.unmatched counts presents without
  an origin token). Any present without an origin token (overlay, loading, planes=0) or a token never presented
  (S_FALSE polls abandoned, loading gate) shifts the offset for good k: depth and early off by k (k>0 over-counts;
  k<0 under-counts, saturating_sub can pin depth at 0 = false "no run-ahead").
  Fix: resolve T-P to a frame via presents.find(token == T-P) (NotYet if absent, as origin_wait_for does); print
  Book.unmatched in the count line and say "numbers invalid if > 0".
- P1-2 landed_items() returns u64::MAX when !host::relay(): everything "landed" -> depth 0, early 0, hazard 0 = a
  false all-clear. Fix: print relay() on the count line and mark "blind: no relay".
- P2-1 Early/depth sampled at BEGIN, ok/S_FALSE at DONE; at frame_throttle >= 2 our own hold sits between, so early is
  pre-hold and early_ok post-hold. Fine at level 0 (the intended run); say so in the line.
- P2-2 S_FALSE+token as counted is OUR clock's time-out (frame.rs `wait > limit`), not "frame T-P not landed"; for a
  time-out-0 poller nearly every origin is S_FALSE. Read false_token only through early_false / early_ok.
- Would-hold: upper bound sound (closed at next look: begin/present/sent/line, <= ~1 frame late). Never closed if
  frame T-P is never presented (P0-1); then `pending.remove(0)` at 64 drops it with no counter. Fix: count the drop.
- Off by one: depth = next-1 - landed_frame = newest token out minus newest landed present: right under 1:1.
  target = next - P with target >= 1 matches GX-A21 (origin N+P implies N done). P applied at once, not at the next
  flip (GX-A22): declared looser in the header, fine. ASSUMED_P=3 is shown as "assumed".

## Q3 L0 window: thread order is right, attribution leaks
- prepare is called only from card_before (host.rs:9865, inside Host::submit) on the submitting thread; the flight entry
  (host.rs:10943, count::l0_flight) is on the same thread right after submit returns. Own::record runs on a job thread
  but never touches L0_LAID. The author's fear does not apply; the join is by thread and does NOT produce 0 by order.
- P1-3 Leak: L0_LAID is drained at ONE of two flight entry sites. Other submit callers (host.rs 10816/10824, sent-ahead
  false; the second flight at ~11128 `throttle::flight(.., true)`) can run prepare and never call count::l0_flight; also
  prepare returns None after l0_laid_out if `memory()?` fails. Those runs are attributed to the NEXT flight (later
  frame, later mark): window shifts, hazard under-counted. Fix: call count::l0_flight at the second site and
  L0_LAID.replace(0) at each submit entry.
- P1-4 Silent loss: l0 list capped at KEPT=64 flights (pop_front, no counter). A flight must live until a token >= F+P
  (3 frames); with > ~21 L0 flights per frame the oldest are dropped before their window opens = hazard 0 (false
  no-hazard). Fix: aggregate per frame (sum runs, max mark) and cap by frames, or count drops.
- P2-3 Runs counted at prepare include those the L0_PROMPT list takes or the fallback copies (Own::record took/direct):
  hazard_runs is an upper bound of DIRECT runs; say "laid out". Same unit mismatch as P0-1 in `f.frame + p > r.token`.

## Q4 Tests
- pace_count_sees_an_early_token and ..._depth_matches_a_known_timeline: every asserted number recomputed by hand
  (early 2, early_false 2, hold 36 000 / 45 000 us, depth hist [1,2,2,1,0], behind 9, early_ok 1, hazard 0/4/0): all
  hold; a no-op counter fails them. Positive control present (counts > 0, token 3 vs 4 vs 5 edges). BUT they drive
  Count directly with frame == token (poll_turn: book.called(next, next, ..)), so they cannot see P0-1, and they never
  test the wiring (frame::wait -> done, throttle::called -> present): an unwired hook passes. Add: a timeline with an
  unmatched present (token 0) that must show the offset/"invalid"; one test through throttle::frame_wait + frame::wait
  with IN_TEST on asserting origins/handed moved.
- pace_count_off_changes_nothing: `assert_eq!(b, a + 1)` on the process-global FRAME is racy against other tests that
  call frame::wait in parallel (flaky, not a code bug). Fix: assert b > a or serialise. A counter that ignores on()
  does fail untouched(): good. It cannot test "ON changes nothing" (structural: hooks return ()). The two #[ignore]
  empty tests are noise; move them to the doc.

## Q5 Compile risks by eye (none certain)
- text() format string: 38 placeholders, 38 arguments (counted): OK.
- origin_done: `s = &mut i.s` last used before `i.early.push_back` (NLL ok through the MutexGuard, fragile: any later
  use of s gives E0499). resolve_in(&mut i, ..) deref-coerces: ok.
- Privacy: child module uses private Book::lock/look/unlanded, Look, HostCard, State fields: allowed (descendant).
- cfg: frame.rs hooks are cfg(windows) like frame_wait; throttle is windows-only; count.rs has no gates of its own.
  `use std::cell::Cell` is used outside cfg(test): no unused import.
- launch_var! takes 3 literals as the macro expects; VICTORY_PACE_COUNT not declared elsewhere (grep).

## Tried and could not break
Return value / token / HRESULT changes; a lock cycle among BOOK/COUNT/THREADS; format arity; the three hand timelines;
the CP-A2 edge (token 3 vs 4 vs 5 with landed 20); the thread order prepare -> flight.

## Change list before the lock build
P0-1 token->frame mapping + unmatched printed; P1-1 try_lock landed; P1-2 print relay; P1-3 drain L0_LAID at every
submit/flight site; P1-4 per-frame l0 aggregation or drop counter; fix the racy test. Then RUN at frame_throttle=0.
