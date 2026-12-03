# GX21-REFUTE-B: independent refute of GX21-FAITHFUL-ORIGIN-1.md, lens B (cost, evidence, can the tests fail)
Author: MAX-agent (Sonnet), documents only, 2026-12-02. Nothing built/run/written in build-substrate-wire.
Labels: KIT / CODE / MEASURED / GUESS. Sources: (1) code: throttle.rs 898-1140 read directly (graph not queried: lines
already named by the design; `timeline_for(.., want, back)` exists, harness already takes a `back` depth); board 11-30
11:59-12:02, 12-02 08:xx-10:xx; WORKBOARD rows. (2) kit graph: skipped, no cost claim rests on a console promise beyond
what the design quotes. (3) Exa: skipped, not expected. Run 115655 log: NOT PRESENT under W\bvh-runs (only
`20261130-115655-max-batch9b-series-s-play` is not in the folder listing; folder lookup failed) so every 115655 number is
board text (user-eye phases), not log lines.

## Verdict: BUILD NOTHING YET, DO THE NO-BUILD TEST FIRST, WITH CHANGES (design is sound on the contract, thin on cost)

## What I could not break
- Contract reading (origin T-P landed; early token -> PresentX waits): consistent with the quoted kit text. Not attacked (lens A).
- Test 6.1 oracle: `due[f]` is set by the lane from its own `pushed` counter, independent of the Book mark logic (CODE
  throttle.rs 957-987), so the oracle is not the implementation. Harness already has a `back` parameter: P=1..4 is cheap.
- Gate cost 8-9 ms: MEASURED on board (37-38 -> 45-47 ms, 12:00 and 12:01, 256+gate 45.0-45.7 @6.75k draws), user eye.

## P0 (stops the build as written)
P0-1. The claim "~0 ms vs level 0" is not a measurement of `period`. MEASURED is `flip` 36.5-38.3 ms (board 12:00) and the
  level-0 figure "~37-38" is quoted without a board line for cap-64 control frame ms in that session (GUESS from eye pairs,
  design s5 says so; s0 line 5 drops the label). `period` = flip + two holds the design itself predicts never bind (s4:
  depth <= 2 < P=3). If they never bind, `period` == `flip` == judged STRETCH; the build buys contract wording, no behaviour.
  If they do bind, cost is unmeasured and between 0 and gate (+8-9). So "~0" and "8-9 cheaper" are both a GUESS, one
  bounded by the prediction that the level does nothing. State that in s0.
P0-2. The title's own habit defeats the level on the one picture question. KIT/MEASURED (design s1): title polls origin with
  time-out 0 + token-on-timeout. Under `period` it gets S_FALSE plus a token at once and starts writing frame N+P's ring
  slots BEFORE its PresentX blocks. The hold sits after the write. Test 6.4's "rewrite only after S_OK origin N+P" is a
  path this title never takes; the only path it takes is the "third case, documented not asserted". So the quilt can
  persist at `period` and it would be contract-faithful (the console does the same). The design says this in s4 (GUESS
  50/50) but the tests 6.4 are built around the case the title does not use.
## P1
P1-1 (cost): no ms measurement exists at 256 for flip or period. Cheapest evidence needs no build: read the existing
  throttle line at `flip`, cap 256: "presents not landed at the origin, most". >= 3 => the P=3 hold can bind; <= 2 =>
  `period` == `flip`, close the design (no build). That counter exists today (design s5/s9).
P1-2 (6.6 positive control is the wrong one): "S_FALSE count > 0 and early-presents-held > 0" is satisfied by any poll with
  time-out 0 while the frame is unlanded; it does not show a hold BLOCKED. Require: count of waits that slept > 0 ms
  because depth >= P (origin and early present each), > 0 in a timeline where the fake title never calls FLIP; and 0 in a
  title that calls FLIP before every origin (the real title's shape). The 2,000-timeline fuzz today has NO such case: it
  runs `back` = 1 with flight lists, no title-without-FLIP model; the design does not say 6.6 adds one beyond "one or two
  title threads". Add it explicitly.
P1-3 (eye test confound, README row 16): `unified_back=1` skips landing by class; row 16 (MEM-A26) says that breaks legal
  CPU reads of write-combined memory = face vertices pulled when a class is left on the card. So the proposed picture can
  show face damage that is not the quilt, same in all three phases (constant, so it does not bias the A/B) but it can
  mask or imitate the quilt. Also row 30: the quilt was seen at UNIFIED_BACK=0 (run 070512); at UB=1 the ring stays on the
  card and the 09:4x verification run expected road CLEAN (no result line found). So the quilt may not exist in the
  proposed config at all. Needed: quilt visible at throttle 0 in this config first (positive control); otherwise a clean
  `flip`/`gate` proves nothing.
P1-4 (timing mask): gate adds 8-9 ms per frame; a clean gate picture can be time-shifting a race, not removing it.
  Only flip-clean vs 0-quilt isolates the frame-event cause; gate-clean/flip-quilt says "depth 1 needed", NOT "period".
## P2
P2-1 Cost wording: "origin held ~43 ms" is overlapped wait; the design says this correctly. Keep.
P2-2 6.3 "P := P' at next flip" test needs the real "frame `after` landed" check, not the call: mutation "apply at call" listed, fine.
P2-3 6.5(d) "released within 1 ms wakes" is a timing assert on a loaded CI box: use a count of wakes, not ms.
P2-4 6.7 off-identity: add a decision-trace equality over 2,000 seeds at levels 0-4 (old exe vs new), not only existing tests.

## Can each test fail if the claim were false
6.1 yes (level 0 fails, P-1 mutation); needs the no-FLIP title for the hold to bind (P1-2). 6.2 yes (present ignores token
today, queue.rs:1033). 6.3 yes. 6.4 CARD canary fails at 0 (MEASURED CARD-CANARY-1) but proves only that an honest S_OK
before rewrite is safe, not that this title rewrites after one (P0-2). 6.5 can fail (watchdog). 6.6 as written has a
vacuous positive control (P1-2). 6.7 weak (P2-4).

## The proposed eye test (no build): discriminates only conditionally
Setup as designed: road, L0, `unified_back=1`, live `frame_throttle` 0 -> flip -> gate. Minimum to be decidable:
1. One scene, one launch, same save/time/weather/heading; teleport back each phase (ab.py does). Order 0, flip, gate, 0
   (second 0 = drift control and intermittency check). A quilt that is intermittent needs >= 2 flips per level and
   >= 40 s each; a single 20 s look at 0 that is clean = unresolved, not clean.
2. Recorder on; judge from recorded frames, count quilt frames per 100 per phase (not memory). User needs only to say
   quilt yes/no per phase by frame set.
3. Outcomes: 0 quilt, flip quilt, gate clean = depth-1 needed, `period` cannot help (P0-2) -> do not build.
   0 quilt, flip clean = frame-event cause confirmed, `period`==flip suffices, build is cheap value.
   0 clean = test void (P1-3). 0 quilt, gate quilt = in-frame reuse, PB-23 only.
One scene/one run answers the branch for this scene only; the quilt's dependence on traffic/draw count is unknown (GUESS).
## A/B for cost (after any build)
ab.py ABAB `frame_throttle` 0 / period, then 0 / flip as control (period == flip prediction), caps 256 AND 64 lists
(flip never judged at 256, board), 4 x 25-40 s, matched draws (fit), noise floor 0.8-1.2 ms: below it say "no resolved
cost". Fields: ms at matched draws, P95, frames > 50 ms, us/draw, origin S_FALSE/frame, origin calls/frame, flip held ms,
early presents held ms (blocked count), presents-not-landed most, give-ups, late flights. `tools\lock wait-idle --gate 20`.

## Smallest fix and named must-fail test
Fix: (1) Before building, run the 3-level eye test above (add the second 0) and read "presents not landed at the origin, most"
at `flip` cap 256. (2) In 6.6 add the no-FLIP title and assert blocked-wait count > 0 there, 0 with a FLIP-calling title.
Named must-fail: `period_hold_binds_when_title_never_flips` (timeline_for, back=P=3, title without FLIP, 2,000 seeds):
must fail on a build whose hold uses back = P-1 or a no-op hold; a no-op `period` (== flip) passes the old 6.6 but fails this.
