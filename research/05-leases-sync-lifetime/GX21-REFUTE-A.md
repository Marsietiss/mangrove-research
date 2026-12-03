# GX21-REFUTE-A: independent refute of GX21-FAITHFUL-ORIGIN-1 (`period`), lens A: contract and data loss (2026-12-02)
Refuter: Sonnet agent, documents only. Not built, run, committed. Code read-only: `build-substrate-wire` crates/victory-gpu/src.
Labels: KIT / CODE / MEASURED / EXA / GUESS (MEASURED only what the design or board already names; I ran nothing).
Sources: (1) code graph: NOT used as a graph query (the MCP tools were deferred, not loaded; time); lines read directly in the worktree
(frame.rs 340-440, 218-239; queue.rs 1025-1130; throttle.rs 150-410, 600-627). The design's own graph cites were not re-checked.
(2) kit: the three pages read as files (WaitFrameEventX, SetFrameIntervalX, PresentX) + frame-scheduling workflow page + FRAME_EVENT_TYPE
(graphify-kit MCP not loaded; the .md files are the kit). (3) Exa: not used, nothing here needs the web.
## Verdict: BUILD WITH CHANGES (build the counts first; `period` itself is probably a no-op for this title)
## Kit claims, checked against the text
- KIT holds: poll + token-on-timeout; PresentX of an early token blocks until the origin signal (WaitFrameEventX Remarks, last para).
  S_FALSE on time-out. The token is generated on a non-timed-out wait, else only through the flag. Design s1 bullet 1 is right.
- KIT holds: P1-4; later changes apply at the next flipped presented frame (SetFrameIntervalX Remarks). MISSED by the design: the
  Return-value text says S_FALSE = "takes effect on the next ScheduleFrameEventX call (origin)". Two readings; the design cites one.
  Harmless (stricter-first, test 6.3), but say it. P2.
- KIT, design too loose in a quote: the deadline rule throttles "the subsequent frame ... not permitted to begin" = the CPU START (origin
  wait) of N+1, not PresentX(N+1). Design s2 row GX-A22 says implementing it "would hold PresentX(N+1) on N's flip". Wrong place. P2.
- KIT: "completed" is not tied to GPU work except the workflow sample ("[REDACTED: kit text]"). Design says so (s1). OK.
  The console's rule is "presented (queued) by the deadline OR deadline ahead", not "GPU-landed": waiting for our mark (all queues) is
  STRICTER than the page. The design says this (s2 "stricter" (i)). Said, fine.
- KIT, not in the design: PresentX has DO_NOT_WAIT (returns ERROR_WAS_STILL_DRAWING) and IMMEDIATE (triggers the next origin at once).
  README row 5 says we ignore both. An early-token hold blocks even with DO_NOT_WAIT, and IMMEDIATE leaves `period` holding the next origin.
  The pages are silent on token-hold vs DO_NOT_WAIT: SILENT, name it, count it. P2.
## Findings
**P0-1. The title takes the early token, so `period` does not hold its CPU writes (data hazard stays; claim in s0 item 4 is true only by a loophole).**
 MEASURED (design s1): origin is `arg=0 flags=2`: poll, token on time-out. CODE frame.rs:362-390: a poll with limit 0 returns TIMEOUT unless a tick
 has already passed, and with the flag the token is handed anyway. At `period`, whenever the card is behind, the answer is S_FALSE + token.
 The title then writes frame T (including the ring slot of T-P, which T-P's flight may still read late at L0) and PresentX blocks AFTER.
 Contract: legal (KIT: the console does the same, GX-A23; S_FALSE is not "done"; CP-A2 late read stays legal). Data: the late L0 read can still see
 the rewrite = row 31's hazard is unchanged for exactly the case this title takes. Only `gate` (holds past the time-out) hides it, and `gate` is
 a host rule stricter than GX-A23 (design says so). "Makes the late read contract-legal" = true; "closes row 31" = not supported; design s4 says 50/50, s0
 item 4 reads stronger than s4. REFUTE-B finds the same (board).
 Smallest fix: before any hold is built, count at level 0 (CODE, relaxed counters in frame.rs): origin S_OK vs S_FALSE-with-token per frame, and
 how many S_FALSE tokens are consumed by writes before PresentX. If S_FALSE is the norm, `period` cannot test row 31; say so in s0.
 Must-fail test: `period_s_ok_rate_with_polling_title`: fake title (time-out 0, flag) on a card 2 frames behind: assert S_FALSE share > 0.5 and
 that the test reports "ring slot of T-P written before T-P landed" (it must record this, not fail on it); a version asserting the slot is
 untouched must FAIL (proves 6.4's third case is the real case, not a footnote).
**P1-1. "Stretch is not a GX-A21 breach" (s0 item 3) is a GUESS stated as a conclusion.**
 Basis: (a) MEASURED run 115655: `flip` stretches. `flip` is GX-A25, not A21: its origin is still a clock tick, so it says nothing about A21 being met.
 (b) MEASURED 11-29 15:10 exp/frame-origin cap 32 "held 0 ms, max 1 in air": a rule that never binds cannot show it is not the cause at cap 256;
 design itself says 256 was never judged. (c) thread order present -> FLIP -> origin is inferred, not logged (s9). The 80 % is the author's own.
 If (c) is right, `period` == `flip` for the CPU (the P=3 hold needs N-2 unlanded after a flip that waited for the oldest): a build that
 cannot change anything but the early-present hold. Then the build answers only the PresentX hold, at ABAB cost.
 Fix: reword s0 item 3 to "predicted; settled only by `period` at cap 256 with 'presents not landed at origin, most' read". Must-fail:
 `period_hold_binds_when_title_never_flips` (REFUTE-B's name; I concur): no-FLIP title, depth 3 unlanded, S_OK must be withheld.
**P1-2. Double wait can exceed the title's time-out (GX-A23 "at most the title's time-out").** Design s3b: throttle waits min(time-out, MOST),
 then "clock as today". CODE frame.rs:379-390: the clock then sleeps up to `limit` again. Total up to 2x time-out, and an S_OK that the
 console would have returned S_FALSE for. Fix: one deadline for both (clock remainder = limit - throttle held). Must-fail:
 `origin_total_wait_never_exceeds_timeout`: time-out 20 ms, card lands at 15 ms, tick at 18 ms later: return <= 20 ms + 2 ms.
**P1-3. Hold position at PresentX vs `release_held`.** Design s3d puts the hold first in `present` (queue.rs:1033), before `settle_for_present` /
 `release_held(forces())` (CODE queue.rs:1044-1063). Default (`VICTORY_WAIT_FORCE` unset = forces on, queue.rs:121-124) releases every held list
 at each present, so frame T-P's lists were released at present T-P: no deadlock by default. With `VICTORY_WAIT_FORCE=0` or the "late"
 path (host::late), a list of frame <= T-P held by an unmet title wait enters the line only at the release that comes AFTER the hold:
 one-thread deadlock to MOST (250 ms) per early present, mislabeled as card stall. Counted give-up keeps it bounded, so not P0.
 Fix: run the settle/release part first, then hold, then the rest; or assert forces on at level 5 (log + refuse otherwise).
 Must-fail: `early_present_hold_with_held_list_of_target_frame`, forces off: today's order gives up at 250 ms; fixed order returns at landing.
**P1-4. Which plane's token.** CODE: `note_plane`/`called` read the FIRST plane's token only (queue.rs:1083, throttle.rs:586 `planes > 0 ...
 p.token`). KIT GX-A24: tokens per plane, a persisted plane re-presents its OLD token. An overlay in plane 0 + new background in plane 1 =
 the early token is missed (looser: no hold) or a persisted already-landed token is looked up again. Fix: check every plane's token,
 hold on the newest, consume the early-book entry at the first present only. Must-fail: two-plane present, early token on plane 1: must wait.
**P2.** (a) `period_asked` stores (P', presented()+1) from the title thread while the lane reads P at waits: one atomic pair, not two stores
 (tear = old P with new `after`; stricter or looser for one wait). (b) Early book entry never consumed if the title never presents the token
 (GX-A24 forbids, but a title dropping a frame at suspend): drop entries older than the oldest present, count them. (c) A token in the
 early book is keyed by our consecutive numbers; KIT says tokens are opaque: fine, but a title that stores/compares tokens as 64-bit is already
 the case today (frame.rs:401). (d) DO_NOT_WAIT / IMMEDIATE (above).
## State between origin and present (CODE)
 Origin (frame.rs:392-406) increments FRAME, writes the token, `pace::begun`, `winaudit`/`wtaudit::frame_begun`. Present increments FRAMES and
 takes the BOOK mutex in `called` (throttle.rs:157); THREADS slots are a CAS at the first wait. Between them the title thread is the writer
 of its own frame's flights (labelled by `passframe::entry_frame`, host.rs:10946, 11130: I did not read how it is derived: from FRAME or FRAMES
 matters for flights entered after an early token, because FRAME is one ahead of FRAMES then). The lane writes marks (`sent`, `flight`)
 under the same mutex and notifies `moved`; `late` counts a flight of frame <= `passed`. An early token makes FRAME run ahead of FRAMES
 by more than 1 while the present blocks: any flight in that window carries frame T; if `entry_frame` reads FRAMES+1 it is labelled T-P+1..T,
 and a hold target based on `passed` can undercount `late`. GUESS, unread: check `entry_frame` first. P1 if it reads FRAMES.
## Deadlock and starvation
 Single title thread (MEASURED 14276): origin (<= MOST), early present (<= MOST), flip (<= MOST) are each bounded; no lock of ours is held
 while waiting (condvar on BOOK releases it). Worst case a card stall = 3 x 250 ms per frame, counted give-ups, STOP line exists. No
 unbounded wait found; no starve of the lane (it needs nothing from the held thread, apart from P1-3). Two title threads: not MEASURED; the
 design's 6.5/6.6 cover it.
## Did the hold make PresentX break GX-A23/A24, rows 4, 5?
 GX-A24 order and one-present-per-token: unchanged (hold only delays). GX-A23: matches the KIT sentence (present blocks until origin) but uses
 "T-P landed" as "the origin", not the clock: looser on latency, said (s2 row GX-A22). Rows 4 and 5: row 4 closed in the direction wanted;
 row 5 gets worse for DO_NOT_WAIT (P2 d). The console blocking is KIT-supported; blocking "immediate" is not discussed (SILENT).
## What I tried and could not break
 - Contract rows of s2 against the KIT: GX-A21/22/23/24/25 mappings hold (apart from the quotes above).
 - Off = identical: `frame_wait` returns early for levels outside 1-4 today (throttle.rs:625 `_ => return`); a new arm is additive. Not broken.
 - Deadlock on one thread by order (present T-P before T, GX-A24): not broken at defaults.
 - "stricter than the contract" statements (all queues, past-time-out `gate`): honest.
 - 6.1 must-fail (default level) is correct: throttle.rs:898 pins level 0 waiting for nothing.
## Order requested
 1. Counts only (S_OK/S_FALSE, early tokens consumed by writes, `entry_frame` read) + the no-build road eye run (design s8-1).
 2. If S_FALSE is the norm: do not build the hold; row 31 is the title's race (CP-A25) and CP-A17 is the host's cure.
 3. Else build `period` with P1-2..P1-4, tests 6.1-6.7 + the four named above.
