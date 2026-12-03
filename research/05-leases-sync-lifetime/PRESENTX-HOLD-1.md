# PRESENTX-HOLD-1: hold the title's PresentX of an early token until frame T-P has landed (design, paper only, 2026-12-02)

Author: MAX-agent (Opus). CONDUCTOR step 2. Nothing built, run or committed. Code read in `build-count-launch` (max/count-launch
0f59631f1), paths under `crates/victory-gpu/src/`. Kit: GDKX 10.0.26100.9661, own words. Labels: KIT / MEASURED / CODE / EXA / GUESS.
Sources: (1) kit graph: WaitFrameEventX, PresentX (section text), xfest-2019 gr04 cadence/scheduling; SetFrameIntervalX and the P=2 sample
from GX21-FAITHFUL-ORIGIN-1 s1 (not re-read). (2) code graph: `graphify explain` on `queue.rs::present` (L1033) and `throttle.rs::frame_wait`
(graph L606, worktree L618: snapshot drift), then worktree lines. (3) Exa: skipped. Nothing here turns on D3D12 or driver behaviour.
Judged history: grep of WORKBOARD and MAX-*.md for present_drain (s3b).

## 0. Verdict in six lines
1. KIT: an early token (handed out on a time-out with the token-on-timeout flag) makes that frame's PresentX block until the
   frame's real origin is signalled. A token handed out because the origin really was signalled (S_OK) has no such hold.
2. Hold: switch `VICTORY_PRESENTX_HOLD` (live `presentx_hold`, `0`|`period`, default 0; apart from `frame_throttle` so it stacks with 0/flip/writer_n).
   At the END of `present` the title waits until frame T-P has landed (T = newest plane token, P = title's period). Cap 250 ms, then let go + count.
3. No build is needed for most of this. `present_drain=2` with `VICTORY_PRESENT_GATE_FRAMES=3` (host/drain.rs:124) already holds every present
   until frame F-3 has landed. MEASURED at depth 1 (11-29 04:39, cap 64, eye phases): 40.2-42.2 ms, waiting 2-6 ms a frame, against gate's
   8-9 ms cost. So a hold at the present costs much less than a hold at the origin. Add the proxy to the count launch (s6).
4. Cost rule: W = early presents per frame x mean would-hold ms (pace-count line). Build if W < 1.0 ms. For 1-8 ms, decide on the proxy's ms.
   At 8 ms or more, do not build.
5. Stretch: predicted NOT cleared (MEASURED basis: drain 2 at depth 1 stretched, 11-29 04:39; P=3 is looser). The hold neither causes
   the stretch nor cures it.
6. It closes README row 4 (GX-A23), and with it the frame-event door of rows 31/PB-23 for live reads (L0, VICTORY_PLACE_ONION).
   It does not close row 1 (the origin's return code), in-frame reuse (the title's own race, CP-A25) or reuse on a clock-tick FLIP at level 0.

## 1. The console promise (KIT, own words)
- WaitFrameEventX: a new token is made when the origin event is signalled and the wait returns without timing out (S_OK). The origin
  is the CPU throttle. In general it is signalled only once [REDACTED: kit text] while their
  deadlines are still ahead. With PROCESS_TOKEN_ON_TIMEOUT a timed-out wait (S_FALSE) still hands out the token, so the frame may be
  built early, but it may not be presented early: a PresentX with that token blocks until that frame's origin signal is issued.
- Same page, return text: a GPU hang that keeps an earlier PresentX from being processed fails a finite ORIGIN wait. So the origin depends
  on an earlier present having been processed. Which one: the P=2 sample throttles starting n+2 before n has completed and flipped
  (GX21 s1), so origin(T) needs frame T-P done (the GX-A21/A22 reading).
- So an early token T's PresentX returns only once (a) T's origin time has passed and (b) T-P is done. For an S_OK token both were true at
  hand-out, so its present never waits. PresentX S_OK means "queued for presentation" (KIT), not "shown".
- Silent (KIT): whether the hold is before or after queueing (the title cannot tell); DO_NOT_WAIT (about resources on screen) or
  IMMEDIATE combined with an early token. MEASURED title (runs 20261129-123909, 20261130-115655): period 3; origin `arg=0 flags=2`
  (poll, token on time-out); FLIP infinite; a Signal after every Present; origin, flip and present on one thread.

## 2. Contract map (rule -> what the hold does -> status -> test in s5)
| Rule | `presentx_hold=period` | Status |
|---|---|---|
| GX-A23 (G) early token's PresentX blocks to the real origin | waits for half (b): frame T-P landed. Half (a), our clock tick, is NOT waited for | KEPT for (b), which is the memory half; LOOSER on (a), pacing only, named. Today VIOLATED (row 4). T1, T7 |
| GX-A23 (G) an S_OK token's present is not held | a token whose T-P had landed at hand-out finds it landed (landing only grows): no wait | KEPT. T2 |
| GX-A21 (G) origin S_OK only once T-P is done | origin untouched; it stays a clock tick at level 0 | NOT addressed (row 1 stays). Residual: a title that rewrites T-P's memory because it got S_OK. T8 counts how often |
| GX-A22 (G) P 1-4; a new P applies once the next presented frame has flipped | P from `set_interval` (frame.rs:103; today only `count::asked`); lowering at once, raising after the first frame presented after the call has landed; never asked: 3, counted | KEPT, stricter-first. T4 |
| GX-A24 (G) one present per token, in order; per-plane tokens; a persisted plane re-sends its old token | hold only delays the return; T = the NEWEST token over all planes (`called` reads plane 0 only, queue.rs:1074) | KEPT (fixes REFUTE-A P1-4 for the hold). T5 |
| GX-A24 flags (row 5) | DO_NOT_WAIT, IMMEDIATE not read (flags ignored today); the hold blocks regardless | SILENT combination; our reading of "will block" is unconditional; named |
| GX-A25 (G) flip | untouched (stack with `flip` for an honest flip) | - |
| GX-A26 (S) present behind its frame's lists | "T-P landed" = Book mark: the present, every earlier flight in our line (all queues), and A6 late flights | SILENT; ours is STRICTER (all queues, landed rather than displayed). Late flights counted |
| GX-A31(b) (S) reuse on frame events | gives the title no new licence; stops us letting it run further ahead than the console | SILENT kept, not widened |
| CP-A2 / CP-A25 (S / L) late read legal while "done" not told | once PresentX(T) returns, frames <= T-P have landed. Live reads of frames > T-P are covered against any rewrite the title could justify by presents | KEPT for the present door. Origin (row 1) and flip at level 0 stay open. T6 |
| GX-A16 (bounded waits; ours) | 250 ms cap, then let go and count; no lock of ours held; the lane needs nothing from the title thread (host.rs:7155 doc, CODE) | KEPT. T3 |
| title-visible | PresentX may block longer: pacing changes | console behaviour, but a DEFAULT change needs the user's sign-off; a test run does not |
Where we are stricter than the contract: "done" = landed in our line, all queues. Looser: the clock half (a), and the origin's
return code (row 1). The kit is silent on: hold vs DO_NOT_WAIT/IMMEDIATE, and on whether the hold comes before or after queueing.

## 3. The hold (CODE targets, one commit, off = identical)
a. Switch `presentx_hold` (perf.rs registry next to `PRESENT_DRAIN`, perf.rs:704): `0` | `period`, default 0, live. Off = one relaxed load in `present`.
b. P: `throttle::period_asked(p)` from `set_interval` (frame.rs:127, beside `count::asked`), stored as one atomic (P, P', after-frame)
   word (REFUTE-A P2a). Raise -> P' applies once the present of frame `after = presented()+1` has landed. Lower -> at once.
c. Target: T = the max over planes of `plane.token` (all `planes`, not just plane 0). T = 0 or T <= P: no hold. Else the target is the
   frame of the newest present whose token is <= T-P (`Book`; a skipped token -> the present before it, which is stricter). Older than
   the book's 16 kept presents: landed. Mark = `Book::look_for(frame, Want::Present)` (present plus every flight of frames <= it), waited
   by `wait_mark` then `Card::wait_landed`. The existing `wait_frame_for` (throttle.rs:441) does exactly this. New fn
   `throttle::present_hold(frame, newest_token) -> Held`.
d. Where: in `present` (queue.rs:1033) at BOTH returns, as the last thing before `called.end()`: behind path after
   `drain::gate(frame)` (L1154); host path after `throttle::sent` / `present_prepared` (L1202-1203). So the present is already on the
   card (no GPU bubble), `release_held` has run (REFUTE-A P1-3 deadlock with forces off cannot form at this present), and only the title's
   return is late.
e. Cap: `MOST` (250 ms, throttle.rs:60). At the cap: return S_OK, count `gave_up`, split by `pipeline::held_or_loading` (as A5).
   Relay off (`host::relay()` false): `landed_items` is MAX, so it never waits, and the line says "blind". Switch to 0 mid-wait: the
   waiter re-reads the level at each wake (bounded by MOST anyway).
f. Counted per frame (one line, whenever the switch is not 0): presents held, of them landed at once, held ms mean/most, gave up / gave up while
   held or loading, holds of tokens the origin had returned S_OK for (T8), late flights of a target after its hold passed (`Book.late`),
   P in use and deferred raises, L0 direct runs in flight when token >= F+P+1 was out (must be 0 except give-ups: the in-game check).
g. Not done: clock half (a) (a frame-rate cap: pacing); honest origin code (row 1; a later value `period_ok`, own A/B); flags (row 5).

## 3b. Judged history (grep, MEASURED, eye phases, not ab.py)
`present_drain=2` (MAX-DRAIN-1; host/drain.rs:124) is this hold with a fixed depth (1-3), keyed by frame count rather than token, on present
marks only (`MARKS`, set only when the present is sent ahead, host.rs:17268; no A6 flights), with a 500 ms cap. Batch6 11-29 (cap 64, eye):
drain 0 37.3-42 ms @5.6-7.0k draws, stretch; drain 2 (depth 1) 40.2-42.2 @7.7k, waits 2-6 ms/frame, STRETCH; drain 1 50-55.7, clean;
gate clean, +8-9 ms (11-30). The draws are not matched, so the most this supports is "no resolved cost".

## 4. Cost model (against today's ms)
- Why it can cost far less than `gate` (CODE + MEASURED): gate holds the ORIGIN of T until T-1 has landed, so the CPU build of T cannot
  overlap the card's T-1: frame time tends to CPU + card. A present hold at depth P lets the build of T overlap frames T-P+1..T-1 on the card and
  waits only for the rest, and only when the card is more than P frames behind. At depth 1 that was measured at 2-6 ms of waiting
  with no resolved frame-time rise (s3b); at P=3 it binds less (GUESS, monotone in depth).
- Steady state (GUESS): card-bound -> the title is blocked today anyway (list cap `late_most` 32/256); the hold moves that block to the
  present at depth P, with the same throughput. Title-bound -> T-P has landed and the hold never binds. The cost is only buffering lost above depth P.
- Predictor (from the pace count): W = (presents with an early token per frame) x (mean would-hold ms per closed one). W is an UPPER
  bound: would-hold starts at the present's start (count.rs:330, `called`), the hold starts at its end, and it is read at the next look.
- Decision rule, X = 1.0 ms: build if W < 1.0 ms/frame (mean of the two throttle-0 phases, 256 lists). Why: the A/B floor is 0.8-1.2 ms
  (A/A 11-30), so even the worst case cannot cost a resolvable amount; and it stays near the L0 prize (<=0.3-0.5 ms, MEASURED 12-02).
  1 <= W < 8: decide on the proxy's ms (s6): build if it costs < 1.0 ms at matched draws. W >= 8 (gate's cost): no build. The title then
  runs more than P frames ahead most of the time, and the deep line is the problem. Per consumer: a live-read design must save more than the
  hold's measured cost, or it takes the PB-23 snapshot.

## 4b. Interaction with existing levels and the stretch (README row 1)
- `0`: independent; the hold is then the only run-ahead bound. `flip`: stacks (flip paces one landing per FLIP, the hold caps the depth at P;
  counted which binds); the recommended pair for live reads (GX-A25 + GX-A23; MEASURED flip ~0 ms vs 0 at cap 64).
- `gate`: origin T waits for T-1, so T-P (P >= 2) has landed and the hold never binds (counted "landed at once"; a non-zero held count at
  gate is a bug signal). P=1: equal to gate, at the present.
- `writer` / `writer_n`: they wait for WRITER flights of T-1/T-2 only. Read-only flights of T-P (the L0 direct reads among them) can still fly,
  and the hold covers exactly those (PB23 refute B: writer_n does not wait for read-only L0 flights). Stacks.
- `present_drain=2`: same place, two waits, the larger wins. Do not stack in a run (the proxy is drain 2 alone).
- Stretch: not cured (s0.5). MAX-STRETCH-ATTRIB-1: our preparation of N+1 overlapping N decides it (drain 1 clean), not the title's depth.
  The hold only delays the title, so it cannot worsen it (GUESS). A clean proxy at depth 3 would overturn that attribution (the launch is at the spot).

## 5. Conformance tests (throttle.rs tests, `Fake` card + `Book`, `-- presentx_hold`)
Each test runs its oracle on the real hold AND on a no-op hold in the same test; the no-op run MUST be flagged (negative control).
T1 `contract_gx_23_early_token_present_waits_for_t_minus_p`: P=2, presents 1..3 (tokens 1..3) with marks 10/20/30, card at 10. Hold for
   token 3 (target frame 1, mark 20): a lander thread lands 20 after 20 ms; assert the return came after landed >= 20, `gave_up` false. No-op hold:
   the oracle "returned before mark(T-P) landed" fires (must fail). Mutation back = P-1 (waits for frame 2) is caught: it times out.
T2 `contract_gx_23b_on_time_token_present_never_waits`: T-P landed before the present -> `How::Nothing`/landed at once, 0 condvar
   waits (count wakes, not ms: REFUTE-B P2-3). Must-fail: a hold targeting T-P+1 (stricter by one) is caught, since T-P+1 is unlanded.
T3 `presentx_hold_releases_at_the_cap`: the card never lands -> return at MOST, `gave_up` counted; switch to 0 mid-wait -> released at the
   next wake; relay off -> no wait, "blind". 30 s watchdog over the test.
T4 `contract_gx_22_raised_period_waits_for_the_next_landed_present`: P 2->3 asked at frame k; holds before frame k+1 lands use 2.
   Must fail: applying 3 at the call. Lowering 3->2 applies at once (asserted as allowed).
T5 `presentx_hold_uses_the_newest_plane_token`: plane 0 re-sends a landed old token, plane 1 carries early T -> waits; plane 0 alone
   -> no wait. Must fail: a plane-0-only hold returns early.
T6 `presentx_hold_covers_late_flights_of_the_target`: another queue's flight of T-P recorded after its present (A6) raises the mark;
   the hold waits for it. Must fail: present-mark-only (drain::MARKS shape) returns before it.
T7 `random_presentx_timelines_never_return_early` (extends `timeline_for`, 2,000 seeds): the title polls (never calls FLIP), the line lags 0-6
   presents, the card lands at random, every 100th seed stalls. At every non-give-up return, due[T-P] <= landed. Positive control
   (REFUTE-B P1-2): holds that SLEPT > 0 must be > 0 in seeds with lag > P, and = 0 in seeds with lag <= P-1.
T8 `presentx_hold_counts_s_ok_tokens_it_held`: an origin that returns S_OK while T-P is unlanded (today's clock) -> its present is held
   and counted under "S_OK held" (the row-1 residual made visible). Must fail: a counter keyed on S_FALSE only reads 0.
T9 `presentx_hold_off_changes_nothing`: at 0 no Book lock is taken; decision-trace equality over 2,000 seeds at frame_throttle 0-4; throttle.rs:920 unchanged.
Placement after `release_held` at both return paths: checked by reading the diff (no unit test).

## 6. What the count launch (tools-ab/exp-countlaunch-shop.json, not yet run) must show
Valid only if: the line is in every phase; `relay true`; `presents with no origin token` = 0; looks skipped < 5 %; `period P 3 (asked)`.
Read, per throttle-0 phase: early per frame and its split S_FALSE / S_OK (S_OK share = the row-1 residual), presents with an early
token per frame (E), would-hold ms each (H, closed) and open ones, depth histogram (share at 4+), presents not landed at the origin (most),
L0 runs in flight when token >= F+P was out (the row-31 window). W = E x H.
Go: W < 1.0 -> build (s3), refute, review, one ABAB `presentx_hold` 0/period at 256 (and a pair stacked with `flip`). E = 0 everywhere:
still build (costs 0, licenses live reads) but say "no in-game positive control here"; get E > 0 on the road before claiming row 31.
Proposed addition to the launch, zero build: launch env `VICTORY_PRESENT_GATE_FRAMES=3` (read once; inert unless present_drain=2) and two
phases `throttle-0 + present_drain 2` after the existing four (frame_throttle 0, 30 s each, teleport). They give the hold's measured cost at
depth 3 (drain gate line: waits, ms, give-ups), and the user can say "stretch" or not at this spot. It is frame-keyed with no A6 flights (looser than T6). Stop: gate give-ups > 0 outside loading.

## 7. Open questions
1. Does the title branch on S_OK vs S_FALSE? If so, row 1 stays a live-read hazard under the hold (T8 counts it; fix = honest origin code, sign-off).
2. Does the title reuse per-frame memory on a FLIP at level 0? Then stack `flip` (s4b). 3. Kit off-by-one: the sample supports T-P;
a stricter T-(P-1) deadline reading (REFUTE-A P2) would bind more. 4. DO_NOT_WAIT/IMMEDIATE with an early token: SILENT (row 5).
5. Every figure is from the shop/stretch spot on one 5080; the road is unmeasured. Not checked: SetFrameIntervalX not re-read; drain MARKS
when the present is not sent ahead (host.rs:17268; looser); `passframe::entry_frame` (REFUTE-A open item).

## VERDICT (MAX, 16:58 2026-12-02): BUILD THE COUNT ONLY (both refutes agree)
- REFUTE-A (contract): P1-1 the hold is one frame short: target T-(P-1), not T-P (else depth P+1 vs GX-A21). P1-2 with behind::on() present never calls release_held: call release_held(false) before the hold + a behind-path test. P1-3 T1 points the wrong way (its target already landed). P2: S_OK presents ARE held at level 0 (fix the contract map); default P=3 looser for P=1/2 titles; a target with no mark waits the full cap.
- REFUTE-B (cost/tests): P0-1 W = E x H under-reads (open/dropped/skipped holds censored, skipped looks cluster at long holds): screen with hold_us_sum/frames + open-hold age + dropped + skipped. P0-2 the count cannot see lost run-ahead once a hold exists: the PROXY's paired ms/frame is the cost test, W only a screen. P1: 11-29 '2-6 ms wait' was the GPU-wait metric, not a present wait; depth 3 at 256 lists never measured; interleave 0,D,0,D,0,D with draws within 5 %; T1-T9 never drive the present call site (an unwired hold passes): add one; T7 oracle shares the Book map.
- present_drain=2 is NOT the same hold (present-count keyed, holds every present, no late flights, 500 ms cap) but leans LOW-cost vs the hold only on late flights; with GATE_FRAMES=2 it is the stricter depth, so its cost bounds the faithful hold from above. present_drain=1 (user 12-01: heavy lag, no fix) stays excluded; depth 2/3 never judged.
- DONE: exp-countlaunch-shop.json = flip, gate, A0/D2 x3 interleaved, GATE_FRAMES=2, reading rules in its notes. NEXT: the count launch (needs the user's go after the 13:13 reap); build the hold only if D2-A0 is unresolved (< ~1.2 ms) at matched draws AND the count shows early presents, with every P1 above answered and re-refuted.
