# PRESENTX-HOLD-REFUTE-B (lens B: cost, evidence, can the tests fail) 2026-12-02, docs only
Sources: code graph skipped (read worktree build-count-launch directly: count.rs resolve_in/present, host/drain.rs gate/Marks; the
snapshot would only add line drift); kit graph skipped (no console-promise question for cost); Exa skipped (no driver question).
Read: PRESENTX-HOLD-1, PACE-COUNT-1, exp-countlaunch-shop.json, WORKBOARD 04:39/04:40 (L1311-1313), 18:58 (L2387), MAX-DRAIN-1 s2.

## Verdict: BUILD THE COUNT ONLY (run the count launch with the changes below; do not build the hold on this evidence)
The count is already built. The hold's go/no-go (W < 1.0 ms, then proxy) cannot be decided by this run as written.

## P0 (decision rule can read low)
P0-1 W is NOT strictly an upper bound; it can under-read, so "W < 1.0 builds" is unsound.
 Sequence: count.rs resolve_in closes a hold only when a LOOK sees the target landed. Holds still open at the take, holds dropped by
 the cap (`dropped_open`, KEPT), early tokens never presented (`stale`, dropped_early) and looks skipped (`try_landed` is None when
 the line is busy landing, i.e. when holds are longest) are all absent from hold_us_sum and the closed mean. The long tail is censored.
 Over-reads exist too (would-hold starts at present start; overlapping intervals sum), so the sign is unknown, not "upper bound".
 Also hold_zero entries count as resolved with 0 us, so "mean per closed" already contains zeros; E x H is ambiguous by which E.
 Smallest fix: gate on hold_us_sum / frames + (age of open holds at the take) / frames, with dropped_open, dropped_early and
 looks_skipped printed beside it; refuse the W < 1 rule unless open + dropped + skipped are under 10 % of the sum.
P0-2 The count cannot see feedback. At level 0 the title runs ahead; a hold removes run-ahead, so later tokens stop being early (E
 and H change). W prices the removed waits of the UNHELD system, not the held one. The proxy's ms/frame is the cost test; W is
 only a screen. The design (s0.4) makes W primary: reverse it.

## P1
P1-1 Proxy is not a clean cost. Phases are 0 flip gate 0 D D: the drain phases come after the comparators, not interleaved, so
 drift (shader warm-up, streaming, thermals) lands on the D arm only. Board floors: 0.5-0.64 ms (15:30, 15:37, 16:21), 0.8-1.2
 (A/A 11-30), CI about +-0.6 per pair. The 1.0 ms threshold sits ON the floor: +1.0 is unresolved, +0.5 cannot prove "< 1.0".
 Fix: 0, D, 0, D, 0, D (3 pairs, 20-30 s, discard kept); accept "cleared" only if D - 0 < 1.0 with CI upper < 1.5, else "unresolved".
P1-2 Proxy fairness. Same place as the hold (end of present, no lock, after sent-ahead; relay off = no-op). Differences: (a) holds
 EVERY present, the hold only early tokens; at throttle 0 with poll + token-on-timeout these coincide whenever F-3 is unlanded.
 (b) Frame-keyed via MARKS, set only when the present is sent ahead; a present not sent ahead is "waited for", so `through` can
 return None or an older mark: the proxy can wait LESS than the hold. No A6 late flights (T6 covers them in the hold).
 (c) Cap 500 vs 250: over-states on stalls. Net: proxy ms leans LOW vs the hold, not a bound. State that in the verdict line.
P1-3 Evidence quoted is thin and partly misread.
 (a) 11-29 04:39 phase E (L1312): "wait 2-6 ms" is the frame line's wait metric (GPU wait), not the gate's waits at the present
 (drain 1 line L1311 reports the present wait separately: 14.3 ms). Design s0.3/s3b reads it as the present's wait: not supported.
 Depth was the default GATE_FRAMES (1), cap 64 lists (not 256), draws not matched (5.6-7.0k vs 7.7k): 37.3-42 vs 40.2-42.2 ms
 is "no resolved difference", not "cheap". User eye there: "stretch", "fast + stretches" (L1312-1313): the proxy will repeat that.
 (b) 12-01 18:58 (L2387, mix6): "drain makes it lag a fuck ton and doesnt fix it" is PRESENT_DRAIN=1 (synchronous drain + lane
 barrier), not level 2: evidence against level 1 only. Correctly excluded; says nothing about depth 3.
 (c) Gate +8-9 ms (11-30) and gate 45-47 vs flip 36.5-38.3 (09:46 refute): one scene (shop), one 5080, one driver, cap 32/64 era.
 Nothing measured exists for depth 3 at 256 lists. "Much less than gate" is a GUESS (the design labels it MEASURED in s0.3).
P1-4 T1-T9 test `throttle::present_hold` on the Fake card only. No test drives `present`: a hold never wired, wired at one of the two
 returns, or placed before release_held passes all nine ("checked by reading the diff"). Same for set_interval -> period_asked.
 Fix: a present-level test (lane and direct path) with the switch on that asserts the title thread returned after the mark landed;
 no-op = hold removed.
P1-5 T7 oracle is circular: due[T-P] and the hold both use the Book token<->frame map; an off-by-one there (the REFUTE-A P0-1
 class) passes both. Fix: compute due from the generator's own token list, not from Book.

## P2
P2-1 T1 passes for a hold on T-P+1 or T-P+2 (stricter); only T2 catches it, and only if its fixture has T-P landed AND T-P+1
 unlanded. Write that into the case, with the same fixture failing for target T-P+1. T1 does catch T-P-1; T3 catches a cap-ignoring hold.
P2-2 No positive control that the hold changes anything for the title: neither tests nor count show it. Only "L0 runs in flight when
 token >= F+P+1 was out = 0" does, and only if E > 0. E = 0 means no conclusion (the design says this once; keep it in the verdict).
P2-3 Count blind spots: count and hold share one landed measure and one Book map, so a map bug moves both (independent check only
 "unmatched = 0"). It sees nothing of title memory reuse; "early" is defined by our line (all queues). P applied at once (looser than
 GX-A22) can over-count early right after a raise.

## Experiment file changes (said, not edited)
1. Order phases 0, D, 0, D, 0, D (or ABBA); keep discard_s; both arms keep the count on (assume its overhead is equal; list it).
2. Quote per D phase from the log: the gate line (waits, ms, give-ups) and the count's would-hold ms. They should agree: a large gap =
   counter or proxy wrong (a free cross-check).
3. Decide only with us_per_draw and draws within 5 % between arms; else "unmatched, no cost claim". on_gave_up abort fires on the
   500 ms gate cap, not the hold's 250 ms; note it.
4. Notes: depth 3, 256 lists, shop, one 5080, one launch; the user's eye on stretch at this spot is the only eye datum.

## Tried and could not break
- Proxy placement matches the hold; no deadlock path found (no lock held, relay-off no-op).
- T3 and T9 fail for a cap-ignoring or switch-leaking hold; T4 and T5 have clear must-fail forms.
- Count off path and never-block (try_lock) hold; looks_skipped < 5 % is a sensible guard, but see P0-1 for its bias.
- Excluding present_drain=1 from the proxy: correct.
