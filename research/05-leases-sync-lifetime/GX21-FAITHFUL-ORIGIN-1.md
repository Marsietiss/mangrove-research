# GX21-FAITHFUL-ORIGIN-1: a frame-throttle level that keeps GX-A21 as written (design, paper only, 2026-12-02)

Author: MAX-agent (Opus). CONDUCTOR step 2. Nothing built, run, committed. Code: `build-substrate-wire` f3ba29f09 (read only),
paths under `crates/victory-gpu/src/`. Kit: GDKX 10.0.26100.9661, read through the kit graph, own words only.
Labels: KIT (kit page), MEASURED (log or board, named), CODE (read in the worktree), EXA (web, untrusted), GUESS.
Sources: (1) code graph: `frame_wait` callers/callees (frame.rs:352 -> throttle.rs:606..627), then lines read in the worktree.
(2) kit graph: WaitFrameEventX, SetFrameIntervalX, ScheduleFrameEventX, FRAME_EVENT_TYPE, frame-scheduling page (workflow +
sample), xfest-2022 gr03 Problem 6. (3) Exa: two searches; one weak hit (RPCS3 #7179: completion signals the game reuses on
are told only after the emulator's DMA has finished) = the same principle, nothing on frame tokens. Notes graph: throttle nodes.

## 0. Verdict in five lines
1. KIT: for THIS title (polls the origin with time-out 0 and token-on-timeout, period 3, blocks on FLIP) the console never holds
   the CPU at the origin: GX-A23 hands the token early and holds only that frame's PresentX. "Token N+P only after N flipped",
   applied to the CPU regardless of the title's time-out, is STRICTER than GX-A21/A23 (it is what `gate` does, at depth P).
2. As written = origin S_OK only after frame N flipped, within the title's time-out; early token -> PresentX(N+P) waits for N's
   flip; FLIP = the next flip of a presented frame (= today's `flip` level, throttle.rs:410). New value `period`, default unchanged.
3. Stretch: predicted NOT cleared (GUESS, ~80 %): MEASURED run 115655 has `flip` = stretch, and the added holds should not bind
   (origin, flip, present are one thread; flip already leaves depth <= 2 < P). So the stretch is not a GX-A21 breach; `gate` is a
   host rule stricter than the contract that hides a landing hazard (LD/CP-A17 side). README row 1 should say so after the run.
4. Row 31 (road quilt): the level makes the late L0 read contract-legal (CP-A2 section 3). Whether the picture clears depends on
   GX-A31(b) (SILENT). It can be asked with NO build: existing `flip` vs `0` vs `gate` at the road with L0 + unified_back=1 (s8).
5. Cost: ~0 ms vs level 0 at cap 64 (MEASURED `flip` 36.5-38.3 ms, same session), ~8-9 ms cheaper than `gate`; 256 unmeasured.

## 1. What the kit promises (KIT, own words)
- WaitFrameEventX, Remarks: the origin wait is the main CPU throttle; "in general" a new token comes only if [REDACTED: kit text]
[REDACTED: kit text] their deadlines are still ahead. With the token-on-timeout flag a timed-out wait still
  hands out the token (return S_FALSE); the frame may be built early, but a PresentX with that token blocks until the real origin.
- SetFrameIntervalX, Remarks: period P (1-4) = intervals from origin to display = how far the CPU may run ahead. A frame not
  presented by the end of interval P-1 after its origin throttles the NEXT frame until the late one is presented and flipped.
  Initial settings apply at the first origin schedule; later changes apply when the next presented frame is flipped.
- frame-scheduling page: "the CPU may get P-1 frames ahead of the GPU"; its P=2 sample comment: starting [REDACTED: kit text]
[REDACTED: kit text] is throttled. This is the only sentence tying "completed" to GPU work: our reading is
  origin N+P => N's GPU work done and N flipped. FRAME_EVENT_TYPE: FLIP fires when presented planes are flipped, possibly
  several times an interval; ScheduleFrameEventX: FLIP/VBLANK are notifications only.
- Not said (GX-A26 SILENT): that PresentX runs behind every earlier list of its queue, or anything about other queues' lists.
  Not said (GX-A31(b) SILENT, LD-A20 SILENT): that a frame event licenses memory reuse or publishes data.
- MEASURED title use (MAX-THROTTLE-1 s1, run 20261129-123909): period 3; ORIGIN `arg=0 flags=2` (poll, token on time-out);
  FLIP infinite; a queue Signal after every Present. MEASURED run 20261130-115655 throttle line: first threads origin = flip =
  present = 14276 (one thread); at `flip`: 1.00 flip wait/frame, held 23-28 ms each, "nothing to flip" 0.00.

## 2. Contract map (rule -> what `period` does -> kept / broken / SILENT -> test)
| Rule | `period` | Status |
|---|---|---|
| GX-A21 (G) | origin about to hand token T returns S_OK only once frame T-P's mark has landed (its present and every earlier flight) | KEPT; today VIOLATED at level 0 (README row 1). Test 6.1 |
| GX-A22 (G) period | P = the title's period from set_interval (frame.rs:103), clamped 1-4; a new P takes effect once the first frame presented after the call has flipped | KEPT. Test 6.3 |
| GX-A22 (G) deadline rule | not implemented: deadlines are wall-clock intervals, and our clock replaces the title's (frame.rs:119-121, UNCAP) | BROKEN, named (looser on latency only). Implemented, it would hold PresentX(N+1) on N's flip = drain-2 shape, judged stretch (MAX-THROTTLE-1 refute 2) |
| GX-A23 (G) | origin waits at most the title's time-out; on time-out with the flag: token handed, S_FALSE, frame marked early; PresentX of an early token waits until its origin would be S_OK | KEPT; today VIOLATED (row 4: present ignores early tokens). Test 6.2 |
| GX-A24 (G) | tokens stay consecutive (frame.rs:393), one present per token; nothing dropped | unchanged |
| GX-A25 (G) | FLIP returns when the oldest presented, unlanded frame lands (existing `flip_wait`) | KEPT (as `flip` today) |
| GX-A26 (S) | "flipped" = our present's mark landed; landings go in line order (I6), so every flight entered before it has run and landed | SILENT on the console; ours is STRICTER (all queues, see s3c). Counted: late flights |
| GX-A31(b) (S) | gives the title no new licence; only stops us telling "done" early | SILENT; the title's reuse habit is what row 31 hangs on |
| CP-A2 / CP-A25 | late read (L0 at card execution) becomes legal: no frame event or fence says "done" before the read | KEPT at `period`; BROKEN at 0 (row 31). Test 6.4 (addendum 12) |
| CP-A16 / LD-A19 | duty "never hand origin/flip earlier than the frames they cover landed" | KEPT within the bound; a give-up (s3f) is an early hand-out, counted |
| GX-A12 / LD-A2 | fences, labels untouched (told after landing, PB23-TITLE-SYNC-1 CODE) | unchanged |
| GX-A16 | no new queue wait; title-thread waits all bounded | KEPT |
| CP-A17 (host rule) | not addressed: a refresh for N+P may still meet N's unlanded writers | open: the stretch's likely home (s4) |

Where we are stricter than the contract: (i) "flipped" covers every queue's earlier flights and their landing, not just the
display; (ii) the existing levels `gate`/`writer*` hold the origin past the title's time-out (GX-A23 lets it go): `period` does not.
Where we stay looser: the deadline rule only. A SILENT rule touched (GX-A26 by our reading) is counted, not assumed.

## 3. The wait conditions and the hooks (CODE targets)
a. **Period.** `set_interval` (frame.rs:103) calls `throttle::period_asked(period, queue::presented())`: first call sets P at once;
   later calls store (P', after = presented()+1). At each origin/present wait, if frame `after`'s mark has landed, P := P'.
   Period 0 or > 4 (the console refuses it): P kept, counted. Never called: P = 3 (MEASURED value), counted "period assumed".
   One relaxed store at every level; the logged line and the return value (S_OK) are unchanged (title-visible part untouched).
b. **Origin.** frame.rs:352 hook gains a verdict at level 5 only: `frame_wait` -> `Signalled | NotYet`. Target = frame of token
   T-P via `origin_wait_for(.., Want::Present, back = P)` (throttle.rs:366; already does token lookup, `Called` wait, and the
   presenting-thread fallback `newest_back`: newest present less P-1). Deadline = now + min(title time-out, MOST).
   - landed in time -> clock as today (frame.rs:354..383); S_OK only if both throttle and clock say so.
   - not landed by the title's time-out -> TIMEOUT; with TOKEN_ON_TIMEOUT the token is handed (frame.rs:391 path) and
     `throttle::early(token, target_frame)` is recorded. Without the flag: no token, as the console.
   - poll (time-out 0): a look, no wait. Infinite: MOST bound, then S_OK + give-up counted (s3f).
c. **Multi-queue / which queue presents.** CODE: one host line for every queue (host.rs:7133 `line_mark`, landings in order, I6);
   with the behind lane a present lets everything before it go first (behind.rs `shows()`), without it `release_held(forces())`
   (queue.rs:1066, default on) does the same. Held lists that enter after the present carry their entry frame (A6,
   host.rs:10943 `throttle::flight(entry_frame,..)`) and raise that frame's mark via `look_for` (throttle.rs:240). A flight of
   frame <= target recorded after the wait passed is counted (`late`, throttle.rs:197): must be 0 for any verdict.
   Note: queue.rs:1066 forcing unmet waits is itself README row 7 (GX-A1/A16); this level neither fixes nor relies on it.
d. **Early present (GX-A23).** queue.rs `present` (L1033), first thing on the title's thread, before `note_plane`, no lock of ours:
   if level 5 and the plane token is in the early book -> wait until its target frame's mark has landed (MOST bound, counted
   "early presents held X ms, given up G"). Frame T-P's present was called before T (GX-A24), so its mark exists or is
   recorded by the lane, which needs nothing from this thread (CODE: `wait_landed` doc host.rs:7141-7144).
e. **Flip.** level 5 runs today's `flip_wait` (throttle.rs:410) unchanged, bounded by min(title time-out, MOST).
   Nothing presented and unlanded -> at once ("nothing to flip"; no frame is falsely told done: all presented ones landed).
f. **Missed present / give-up.** A token never presented: `wait_token` (throttle.rs:274) takes the next later present (stricter)
   or gives up at MOST. Card stall, pipeline hold, loading: give-up at MOST (250 ms), counted apart while held/loading (A5).
   A give-up hands out a token the console would not (early): it is the deadlock guard, counted, and a STOP line in a run.
g. **Counters** (throttle line, always on): origin S_OK / S_FALSE per frame, origin calls per frame, P now + changes, early
   presents held ms + give-ups, "presents not landed at the origin" mean/most (exists), flip held (exists), late flights (exists).

## 4. What it should do to the stretch and to row 31 (prediction)
- Stretch, GUESS ~80 % stays. Reasons: (1) MEASURED 115655: `flip` (= s3e) stretched at cap 64. (2) `period` adds holds at
  depth P=3. With one title thread doing present(N) -> FLIP -> origin(N+1) (MEASURED same thread; order GUESS from MAX-THROTTLE-1),
  flip returns only after the oldest unlanded frame lands, so at origin N+1 at most N-1 and N are unlanded; the P=3 hold needs N-2
  unlanded: it should not bind. (3) MEASURED 11-29 15:10 (exp/frame-origin, same N-P rule, cap 32): held 0 ms, max 1 frame in air.
  (4) `gate` (depth 1, past the time-out) is clean: the hazard needs frame N landed before frame N+1's CPU work. The console lets
  the title write N+1 while N runs (P=3), so a correct layer must survive that: CP-A17 / LD landing order, not GX-A21.
  What would prove me wrong: at 256 lists more than P-1 presents unlanded after the flip (counter "presents not landed at the
  origin, most" >= 3) and then the hold binds; or `flip` at 256 was never judged (it was judged at 64 only).
- Row 31, contract: closed by `period` (no "done" before the L0 read; CP-A2 s3). Picture: GUESS 50/50, decided by what the title
  waits on before rewriting a ring slot: on FLIP/origin -> clean at `flip` already; on its own early token or nothing -> quilt stays
  at `flip` and `period` (the title's race, CP-A25, hidden on the console by its faster GPU); clean only at `gate` -> the title reuses
  between flip and the next frame start; quilt at `gate` too -> in-frame reuse (c): PB-23 snapshot is the only way out.
- Row 30 confounds the quilt: the 070512 run had UNIFIED_BACK=0 (put-back of older bytes). Any quilt test uses unified_back=1.

## 5. Cost and how to measure it
- vs level 0: GUESS ~0 to +1 ms. Basis MEASURED 115655 cap 64: `flip` 36.5-38.3 ms vs level 0 ~37-38 ms (same session, by eye
  pairs, not ab.py); flip held 23-28 ms per wait overlaps card work. The early-present hold adds only where depth >= P.
- vs gate: GUESS 8-9 ms cheaper (gate 45-47 ms; 45.0-45.7 at 256, 6.75k draws). "Origin held ~43 ms" is wait time, not cost.
- Measure: `tools-ab/ab.py`, one launch, live `frame_throttle` ABAB `0` / `period`, 4 x 25-40 s, cap 256 and cap 64, shop front,
  matched draws (fit), noise floor 0.8-1.2 ms (A/A 11-30). Fields: frame ms at matched draws, P95, frames > 50 ms; throttle line:
  origin S_FALSE/frame, origin calls/frame, early presents held ms, flip held ms, presents not landed at origin (most), give-ups,
  late flights. Lock: `tools\lock wait-idle --gate 20`. A result under the floor is "no resolved cost", not "free".

## 6. Conformance tests (each with a case that must fail)
6.1 `contract_gx_21_default_origin_waits_for_the_frame` (TEST-PLAN row 7), CPU, throttle fake timeline (`Card` trait,
    throttle.rs:65): frames 1..k presented, card lands with delays; at each origin S_OK for token T assert mark(T-P) <= landed.
    Default level: `#[ignore = "README row 1: fails at level 0"]`, run by name: MUST FAIL (pinned today by throttle.rs:898).
    Twin at `period`: passes. Must-fail controls: `flip` with a title that never calls FLIP (origin is a tick: fails);
    a mutation back = P-1 (one frame early) is caught; P = 1..4 each.
6.2 `contract_gx_23_early_token_present_waits_for_the_origin`: poll with time-out 0 + flag while T-P unlanded -> S_FALSE with a
    token; the fake PresentX(T) returns only after T-P landed. Must fail: today's present (queue.rs:1033 ignores the token).
    Without the flag: no token, frame count unchanged.
6.3 `contract_gx_22_new_period_applies_at_the_next_flip`: P 1 -> 3 asked at frame k: origins before frame k+1 lands still use
    P=1 (the stricter one); after, 3. Must fail: applying 3 at the call (looser before the flip). Lowering 3 -> 1 at once is
    stricter and allowed: asserted as allowed, not as required.
6.4 `contract_cp_02b_no_late_read_after_done_was_told` (addendum 12), CARD, pattern of `card_l0_flight_snapshot_canary`
    (inplace.rs:2406): flight F of frame N records an L0 copy of a ring slot; the timeline's `Card` lands by F's real fence
    (GetCompletedValue); the title thread rewrites the slot only after it holds an S_OK origin N+P (or a FLIP of N). Assert dest =
    pre-rewrite bytes. MUST FAIL at level 0 (the canary's 4096-byte mismatch, MEASURED CARD-CANARY-1). Must pass: fence-paced
    rewrite (GX-A10). Third case, documented not asserted on bytes: rewrite on an S_FALSE early token = the title's race; the
    test asserts only that S_FALSE was returned (we did not say "done").
6.5 `period_never_deadlocks` (give-up bound): (a) card stalls 1 s: origin (infinite), early present and flip each return at
    MOST +- 20 ms with gave_up counted; (b) the target present is never called and the caller presents (fallback newest less
    P-1) -> no wait beyond MOST; (c) a token never presented, later ones are -> the later present is used; (d) switch to 0 while
    waiting releases the waiter within 1 ms wakes. 30 s watchdog over the test.
6.6 Random timelines (extend the 2,000-timeline harness, throttle.rs `random_timelines_never_return_early`): random P and P
    changes, time-outs 0/finite/infinite, flag on/off, one or two title threads, other-queue late flights, stalls every 100th.
    At every S_OK: 6.1 holds; at every early present return: 6.2 holds; give-ups only in stalled timelines. Positive control:
    count of S_FALSE returns and of early presents held must be > 0 (else the harness never exercised the hold).
6.7 Off: `level_0_is_the_default_and_waits_for_nothing` (throttle.rs:898) and every existing throttle/frame/queue test unchanged.

## 7. Off = identical; title-visible change; sign-off
- New value appended to `FRAME_THROTTLE_CHOICES` (perf.rs:876) as index 5 `period`; default stays "0"; indices 0-4 unchanged;
  `release_defaults.rs:108` keeps it off. At 0-4: `frame_wait`'s verdict is ignored, the present check is one relaxed load,
  `period_asked` is one store: same decisions, same returns (behaviour identical; the binary differs).
- Title-visible at `period`: origin may return S_FALSE where it returned S_OK; PresentX may block; frame pacing changes. This is
  frame pacing toward the contract, but title-visible: any DEFAULT change needs the user's sign-off. A test run needs none.
- STOP lines for a run: origin calls per frame > 1.05 (the title loops on S_FALSE and burns tokens), give-ups > 0 outside
  holds for more than one line, late flights > 0, a hang > 1 s.

## 8. Order (cheapest answer first)
1. NO BUILD: road spot, L0 on (raw: EPOCH_CLASS unset), `unified_back=1` (row 30 out), live `frame_throttle` 0 -> flip -> gate,
   user's eye + recorder, 1 launch. Answers row 31's branch in s4 and whether the quilt exists without row 30 at all.
   Check WORKBOARD/ledger first: L0 with `flip`/`gate` has never been run (L0 is from 12-02).
2. Refute this design (2 Sonnet: contract/data; cost/tests).
3. Build `period` + tests 6.1-6.7 (one commit, switch off by default), review, then one ABAB (s5) that reads both the cost and,
   at 256 lists, whether the hold binds at all ("presents not landed at the origin, most" >= 3).

## 9. Not checked
Lines read: throttle.rs 1-690, frame.rs 60-519, queue.rs 1025-1209, host.rs 7100-7175, 10925-10946, 11115-11130, 17190-17240,
behind.rs 1-80, 880-900, 1036-1044. Not read: perf.rs:1060 parser body, `passframe::issued_frame`, `send_late` / L0 send
(host/send.rs) beyond the README's citation, how the lane orders a present against another queue's unmet wait in detail.
The thread order present -> FLIP -> origin is inferred, not logged. `flip` at 256 lists never judged. Cost figures are eye-phase
means, not ab.py. Kit graph: section text read for the five pages named; PresentX page read only through MAX-THROTTLE-1.
No in-game counter of late L0 reads exists in this tree (grep: only card tests inplace.rs:2219, 2406).

## AFTER REFUTES (MAX, 10:4x 2026-12-02): GX21-REFUTE-A = BUILD WITH CHANGES (count first), GX21-REFUTE-B = BUILD NOTHING YET
Settled by both: the period origin hold is probably a NO-OP for this title (KIT + MEASURED: it polls the origin with time-out 0 and token-on-timeout, flags=2; frame.rs:362-390 hands TIMEOUT + a token whenever the card is behind, so the title writes frame N+P's data before any origin hold can matter). If present -> FLIP -> origin is the real order, period == lip (judged stretch). s0 item 4 ('closes row 31') is withdrawn: unsupported.
Re-aimed by contract: on the console the run-ahead bound for a token-on-timeout title is GX-A22/GX-A23 (an early token's PresentX holds until the real origin), NOT the origin. Ours returns at once (README row 4). So the open door for README row 31 (road quilt) is most likely ROW 4, not row 1 (GUESS until counted).
NEXT = COUNT ONLY (no pacing change), switch VICTORY_PACE_COUNT=1, off = byte-identical, counted at EVERY throttle level incl. 0:
 - origin returns: S_OK / S_FALSE+token (early) / given up; the title's time-out and flags as asked;
 - PresentX with an early token: count, and how long the console WOULD have held it (time to the real origin = frame N-P+1 landed) - recorded, not waited;
 - run-ahead depth at each origin: frames between the token handed out and the newest present landed on the card (the 'presents not landed at the origin, most' figure, now printed at level 0 too);
 - for L0: per frame, direct reads that executed after their frame's token N+P had been handed out (the CP-A2 hazard window), from flight marks only (no write watch).
Must-fail tests: pace_count_sees_an_early_token (a timeline where the card is behind must count S_FALSE > 0; a no-op count fails); period_hold_binds_when_title_never_flips (refute B, kept for any later hold); origin_total_wait_never_exceeds_timeout (refute A P1-2, for any later hold).
Decides: run-ahead depth <= P (2-3) and early presents ~0 => pacing is NOT the road quilt's door, PB-23 snapshot stays the answer; depth > P with early presents => build the GX-A23 PresentX hold (contract-faithful, closes row 4) as a switch and A/B it (cost), eye on the quilt.
