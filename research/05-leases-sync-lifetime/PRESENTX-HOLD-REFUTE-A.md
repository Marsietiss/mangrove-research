# PRESENTX-HOLD-REFUTE-A: lens A (contract, data loss), docs only, 2026-12-02

Verdict: **BUILD THE COUNT ONLY.** Do not build the hold yet: it narrows the live-read hazard by less than the design says, one
placement claim is false in the code, and test T1 as written cannot fail the right way. The changes below make it buildable later.
Sources: contract rows GX-A21..A26 and the code (queue.rs present L1033-1210, throttle.rs Book/look_for/wait_frame_for, drain.rs gate,
frame.rs set_interval) read by me. Kit graph and kit files NOT re-read (the contract rows cite the pages; I checked the design against
those rows only). Code graph skipped (worktree lines read directly; the snapshot drifts). Exa skipped (no driver question).

## P0
None that corrupts data today; the hold is off by default.

## P1-1 The hold is one frame short for the NEXT token (S_OK path), so it does not close what it claims (Q1, Q4)
GX-A21 with A22: origin of N+P signalled => frame N presented and flipped. The design reads the early token's own present right: T-P.
But the title thread then asks for token T+1, and GX-A21 needs T+1-P = T-P+1 landed. After present T returns only T-P is guaranteed.
Sequence at P=3, level 0, clock origin (row 1): present T returns (T-3 landed; T-2, T-1, T still on the card), origin T+1 returns S_OK
on a tick, title builds T+1 and rewrites the ring slot that T-2 reads (ring of P slots) while T-2 may still read it. Hold passed, bytes
lost. The design line "once PresentX(T) returns, frames <= T-P have landed; live reads of frames > T-P are covered" holds only for
rewrites made for T itself after its present. Net: an effective depth of P+1 for a title with a P-deep ring. "KEPT for the present
door" is overclaimed.
Smallest fix: target T-(P-1) at the return of present T (stricter is legal), reason named: the next origin. Count would-hold at both.

## P1-2 "release_held has run at both return paths" is false (Q2, Q3)
queue.rs L1046-1067: with `behind::on()` (VICTORY_ASYNC_SUBMIT=1 or thin lists) present calls NO release_held (first branch empty,
second is `if !behind::on()`). The behind return is L1154 (after `drain::gate`), with lists of T-P held by an unmet title wait still
held. Non-behind with `forces()` false (VICTORY_WAIT_FORCE=0) and `late()` false: no release either. The hold then waits for a flight
that runs only when the title signals, and the title's thread is the blocked one (design says Signal after every Present on the
same thread as origin, flip and present).
Result: 250 ms stall on each such frame, then S_OK. Data is not lost; pacing is. "Deadlock cannot form" is wrong for this path; the
cap is the only safety.
Smallest fix: `release_held(false)` just before the hold in both paths; add a behind-path test with a held target.

## P1-3 T1 is inconsistent and points the wrong way (Q5)
T1: P=2, presents 1..3, marks 10/20/30, card at 10, hold for token 3 "target frame 1, mark 20". By the design's own rule T-P = 1 =
mark 10, already landed, so a correct hold does not wait; the oracle "returned after landed >= 20" would fail the right code, and the
P-1 mutation (frame 2, mark 20) would pass it. As written the positive control is backwards.
Fix: marks 10/20/30 for frames 1/2/3, card at 5; correct hold returns once landed >= 10; a hold on T-P+1 must time out (card stops
at 10) = caught; never-waits caught; P-1 caught. T2's "T-P+1 is caught" then works on the same card.

## P2-1 The design contradicts itself on S_OK tokens (Q1)
Contract map: "an S_OK token's present is not held: T-P had landed at hand-out". At level 0 (clock origin, row 1) that is false: the
origin never looks at the card, so T-P may be unlanded and the present IS held (T8 says so). So the hold is unconditional, a gate at
the present at depth P, stricter than the console for S_OK tokens (legal) and a pacing cost on every frame. W over early tokens only
under-counts it. Fix: state it; define W over all presents with T-P unlanded.

## P2-2 Default P=3 when never asked is looser for a P=1 or 2 title (Q1)
Smaller P = newer target = stricter. "Never asked: 3" is looser for a title that asked 1 or 2 when set_interval did not reach us
(frame.rs L97-123 logs only). Safe for the measured title (P=3); count "P not asked". Tokens are opaque (GX-A24): T-P arithmetic is valid
only for tokens we minted (`st.ours`); for others skip and count instead of subtracting.

## P2-3 A target present with no mark waits the full cap (Q3)
`look_for` returns NotYet when the target present has no mark (held in the line, or unsent); `wait_mark` then waits 250 ms. Loading
and held-pipeline frames cost 250 ms per present. The design counts it but gives no stop line: add "stop if gave_up outside loading
> 0" as the drain proxy has (s6).

## Q4: what it leaves open for onion placement (live reads at execution)
Narrows, does not close. Open: (1) origin S_OK on a clock tick (README row 1) plus P1-1; (2) rewrite on a FLIP at level 0; (3)
in-frame rewrites (CP-A25: bytes written after the submit call with no title fence are legitimately unseen); (4) rewrites made between
token and present of an EARLY token T: the console allows that build, the hold only delays the return and cannot touch it.
So "covers the present door" is true only for the rewrite that follows the return.

## Q2: window between send and hold
The present is on the card when the hold starts (host path after `throttle::sent` L1202; behind path after `behind::present` and
`gate`). The only title thread told by the return is the one held, so the hold's position tells nobody early. What leaks is P1-1.
Others writing state: the line thread sends marks, and A6 `flight` can add flights of the target after the hold passed (design counts
`late`). CP-A2 is kept by the position; the cost is that the mark may not exist yet in the behind path (P2-3).

## Q6: is present_drain=2 the same hold?
No. `gate` (drain.rs L124) keys on our present count F-gate_frames, not token or period; waits on `MARKS` (set only when the present
is sent ahead, no A6 flights); 500 ms cap, not 250; needs `relay()`; holds EVERY present. History: the 12-01 18:58 user judgement
("lags a fuck ton and doesn't fix it") was on PRESENT_DRAIN=1, which settles everything at the present and is stricter than any depth
P hold; trees still vanished. Drain 2 at depth 1 STRETCHED (11-29 04:39, MEASURED, draws unmatched). So the proxy at depth 3 is a new
setting nobody judged; its cost there is GUESS, and the stricter relative did not fix trees.

## Tried and could not break
- GX-A22 timing of a raised P (apply after the next landed present): consistent with "new interval at next flip".
- T = newest token over all planes (plane-0-only `called` is a real miss; the design's fix is right).
- Off = identical: one relaxed load; T9 shape is fine.
- 250 ms cap keeps waits bounded (GX-A16); no Book lock is held across the wait (condvar).
- Placement after the send loses no write by itself: it only delays a return.
- T7 positive control (sleeps > 0 when lag > P, = 0 when lag <= P-1) fails a never-waits hold.
Missing tests: hold in the behind path with a held target (P1-2); after return, T+1-P landed (P1-1).
