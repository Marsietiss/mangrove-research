# FOX-ALL A/B plan (ONE merged exe, MAX drives, no agent waits on a run)

Branch max/fox-all aa8d4f702 (off exp2 e9129ed77). Gates before any run: check.py NO NEW FAILURES
on the joined tree + FOX-ALL-REVIEW-1.md verdict RUN (or RUN WITH CHANGES after the fixes land and
MAX reads them). Recorder ON, GAME-LOCK, fresh byte copy of the exe per launch, copied save,
stop as soon as the question is answered (play-coolfox\STOP-RUN).

## Switch classes (from the port notes)

| switch | live? | arm group |
|---|---|---|
| GUARD_SHARDED | live in diagnostics (VICTORY_AB) | freeze |
| LOCK_TRIM | live in diagnostics | freeze |
| COPY_BESIDE | live in diagnostics | beside |
| STORE_BESIDE | live in diagnostics | beside |
| ASK_FLUSH | launch only | copy-up |
| STEPS_FAST | launch only | copy-up |
| SOFT_FAST | launch only | copy-up |
| PRELUDE_SHARED_ALLOC | launch only | prelude |
| WC_BAR=3 | launch only | zero-copy |
| LOW_L0_DMA | launch only | zero-copy |
| SECTION_MB=2 | launch only | freeze@32 (the owed SECTION32 question) |

## Campaign (USER 03:0x: "run the whole stack at once at first, and measure fps")

0. **WHOLE STACK FIRST — one paired A/B, all-on vs all-off, measure FPS.** Same exe
   (max/fox-all), back-to-back launches (run_paired_ab.ps1), shop front heavy spot, 256 lists,
   matched draws, recorder ON, copied save. Arm OFF = every new switch unset (the exp2 path).
   Arm ON = GUARD_SHARDED=1 LOCK_TRIM=1 ASK_FLUSH=1 STEPS_FAST=1 SOFT_FAST=1
   PRELUDE_SHARED_ALLOC=1 WC_BAR=3 LOW_L0_DMA=1 COPY_BESIDE=1 STORE_BESIDE=1 SECTION_MB=2.
   Read fps / frame_ms / prep / ww_ask / VAD spikes via compare_ab_logs.py (3D-only draws>=1000).
   This is the headline number the user asked for. If all-on wins and the picture holds (user eye,
   recording KEEP), bisect only to attribute the gain; if it breaks or stalls, bisect to find the
   culprit. The settled-world clock (AB_MIN_DRAWS) keeps the save load out of the measurement.
   Steps 1-5 below are the per-group attribution runs, ONLY if the whole-stack result needs it.

1. **Diagnostics live A/B, ONE launch** (shop front, 256 lists, matched draws, ABAB phases via
   VICTORY_AB): off -> GUARD_SHARDED -> LOCK_TRIM -> freeze-both -> COPY_BESIDE -> STORE_BESIDE ->
   beside-both -> all-live-on. Answers the freeze stack + beside in one launch. Use
   compare_ab_logs.py (3D-only draws>=1000) for fps/frame_ms/prep/ww_ask/VAD spikes. The
   settled-world clock (AB_MIN_DRAWS) keeps the save load out of every phase.
2. **Copy-up stack paired A/B** (launch-only): ASK_FLUSH+STEPS_FAST+SOFT_FAST all-on vs all-off,
   same exe back-to-back (run_paired_ab.ps1), shop + heavy. They are independent and all target
   the copy-up path; stack them (CLAUDE.md substantial-batch rule). Bisect only if the stack wins
   or breaks and the cause is unclear.
3. **Zero-copy paired A/B**: WC_BAR=3 + LOW_L0_DMA on vs off. Watch the L0_DMA line: the note says
   the xmem substrate half is NOT ported, so L0 may report 0 MB / 0 buffers (a no-op that says why).
   Picture check: faces, hair, glass, 32-list stretch spot. A glitch A lacks ends the arm.
4. **PRELUDE_SHARED_ALLOC paired A/B**: on vs off (allocator reset timing is the review's risk).
5. **SECTION_MB=2 @ 32 lists paired A/B** (the owed SECTION32 freeze question, run died with the
   session): SECTION_MB=2 vs unset, 32 lists, MAP_TIME=1 FREEZE_HOLDER=1, 10 min each, compare
   map-time WAIT vs HOLD and stalls. This is the freeze-batch question from MAX-MORNING.

Each launch: env.txt + victory.log + exit.txt into rel045-dev2-check\fox-all\bvh-runs\<stamp>;
ledger.py ingest-run + a verdict row per judgement. Quote check.py's WORKBOARD line, never hand-write
'passed'. Eye verdicts are the user's; MAX marks recordings KEEP, never prunes.

## Not in this campaign
D1 stage-0 (separate exe 83d15df35, its own shop measure), S5/S8/S9 zero-copy store levels (gated
behind the RAM-floor + window blockers), W4A. Those are not part of the fox-all merge.
