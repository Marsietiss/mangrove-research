# COPYBACK-SRE-REFUTE-B: cost, evidence, tests (independent refute of COPYBACK-SRE-1)

Review only (no cargo, no game, no commit). Lens: COST, EVIDENCE, TESTS. I did not write the
design and was not given what its author hopes. I read W\CONDUCTOR.md (the refuter's questions,
reachability, vacuous zero), W\CLAUDE.md, COPYBACK-SRE-1.md and its input COPYBACK-WHY-1.md, the
live log `rel045-dev2-check\cause-split\bvh-runs\20261203-162631-mangrove-series-s-play\victory.log`
(ANSI stripped; the run is VOID for timing, camera drift + memory pressure), the code in
`build-texcam` HEAD 604a25b00 (read-only), and the code graph (`graphify explain
shadow.rs::unified_pieces`: callers gpu_writes/submit, callees unified_shared/unified_classes).

Labels: MEASURED = a number in the cited log; CODE = read in the worktree; DERIVED = arithmetic on
those; GUESS = not established. Limitation classes per CLAUDE.md: H_Lim / I_Lim / U_Lim.

Every ms number below is from ONE VOID RUN. None of it is a frame-ms prize, and this refute does
not turn any of it into one.

---

## 0. Verdicts

| part | verdict | level | smallest fix |
|---|---|---|---|
| Count stage (C1-C4) | **BUILD WITH CHANGES** | P1 | keep C1/C2 as written (they are cheap and their observers fire); add the counter that decides 2A (title-written bytes among the whole-send copies, see C1), add a time/wait attribution to C3, make C4 prove an armed cpu-only page before any zero counts, and run the fixed config at the shop plus one character scene |
| 2A (reset-safe changed-dword send) | **DO NOT BUILD** (count first) | P0 + P1 | do not add a fetch: the landing already fetches the card bytes and computes the changed ranges; the stale delta is the 0.2 MB put. Land those changed bytes into the baseline (R3) under the flight's own fence, and count the would-send size before any behaviour stage |
| 2B (alias guard, card-to-card / one holder) | **DO NOT BUILD** (reconcile first) | P0 + P1 | B1 is already built and was ON in the measured run (`VICTORY_REFRESH_FROM_WRITERS=1`, off by default). Extend that path, do not build a second one; count the real put/waits and whether the alias put feeds the whole send; park B2 as a core-mapping change with no cost estimate |

Two verdict-changing facts, stated once:

- **P0-1 (2A's basis is a vacuous zero).** The design's "title-changed runs 0.0 (MEASURED), so a
  changed-dword send would send ~nothing" does not observe the 226.8 copies it is about. `word_runs`
  (and `memclass::title_changed`) run only on the changed-dword path, taken when `changes_only ||
  send_changed() || (ub_left && UNIFIED_KEEP_STORES.on())` (shadow.rs:8516-8519). With
  keep_stores=0 the whole-send copies take the `else` branch (`copy_as`, shadow.rs:8524) and never
  compute a compare. `changes_only` is set only by `keep_stores()` (shadow.rs:8743), called at
  wcnoback's card_only site (shadow.rs:6738), the address-builder copy (memory.rs:519) and tests;
  `send_changed()` is an unset env (shadow.rs:4747-4755). So the log's 0.0 is the changed-path
  population (windows/wcnoback), disjoint from the 226.8 whole sends. Absence of evidence from an
  observer that does not run on the population is not evidence of absence (CONDUCTOR, vacuous zero).
- **P0-2 (2B's B1 is already built).** `refresh_from_writers` (host.rs:5513-5537, print 6189-6235)
  serves a refresh under another copy's writes by a card-to-card copy from the writer, in a prelude
  list of its own behind the copies and ahead of the lists (host.rs:12085-12135). It is exactly the
  "change the second copy's refresh source from title memory to the card copy holding the writes"
  that B1 proposes. It is off by default (first choice "0", perf.rs:581-595) but the measured run
  turned it on (env.txt: `VICTORY_REFRESH_FROM_WRITERS=1`), and it moved 15.0 refreshes/frame,
  217.6 KB in 28.5 card copies (log 14:33:47.325299). The design's inventory has no row for it and
  says "Neither is built". Both are wrong. Worse: the 39-42 MB alias figure the design prices was
  measured in a config that already has this mechanism on, while the design's "shipping config
  (unified_back=1, keep_stores=0, wc_pieces=2, alias=1)" omits it (P1-6).

---

## 1. The ~5 ms for the 28.8 MB whole sends is unestablished, not proven

**The derivation.** COPYBACK-WHY-1 sec 5 lever 1 and COPYBACK-SRE-1 sec 2A: "up to ~5 ms prep copies
(DERIVED 11 ms x 28.8/60)". It assumes the 11.10 ms of "copies" is linear in the copies' bytes.

**The line it is checked against** (14:33:47.325369, prep_split=1, 20.0 of 20.0 submissions):
copies 11.10 ms splits into: waiting on fanned-out work 4.43; journal askings (kernel watch 0.08,
guards 0.87, rest 0.45); stale lookups 0.76; copy reads (bytes taken from title memory) 1.41; lock
waits (journal 0.66, guards 0.18, ranges 0.06, pages 0.00, texture 0.01, mapping 0.00); buffer
copies and fills 1.82; texture hashing 0.28; detiling 0.00; refresh bookkeeping 0.11. The parts sum
to 11.12. "Beside the preparing on the submitting thread: sending 1.61 ms". "Any thread by call:
take 111 calls 1.41 ms on the submitting thread, 596 calls 4.34 ms on helpers, 0 elsewhere".

**What is byte-proportional.** `PREPARING[1]` (the frame line's copies MB) is added once per copied
byte, at the deferred-step site (host.rs:14582-14583) and the refresh update (host.rs:15683-15684).
So 60.6 MB is not double counted. The whole send is 28.4 of those 60.6 MB (47%) and 28.4 of the
30.6 MB sent up (93%, card-copies line). The byte-proportional CPU parts are copy reads 1.41 plus
buffer copies and fills 1.82 = 3.23 ms over 60.6 MB (0.053 ms/MB). The whole send's share of that is
~1.5 ms. That is the only part the prep_split line lets you attribute directly.

**What is on the submitting thread's critical path.** The 11.10 ms is the submitting thread's wall
time (COPY-TIME), so all of it is, including 4.43 ms waiting for helpers. The helpers do the same
`take` work (4.34 ms on 596 calls); the whole send is 226.8 of the 707 take calls (32%), so if the
fan-out is byte-bound the whole send could own ~1.4 ms of the 4.43 fan wait, plus ~0.7 ms of the
submitting thread's own 1.41 reads, plus its share of the 1.82 fills, plus ~1.3-1.5 ms of the 1.61
"sending" (226 of 280 up ranges, or 93% of the up bytes). Sum: **a band of ~1.5 ms (byte work
alone) to ~4.5-5 ms (if fan wait and sending scale with the whole send)**.

**Verdict on the figure.** I could not prove 5 ms wrong; I can show the cited line does not support
it, because neither the fan-out jobs nor "sending" is split by copy kind. The lower bound is ~1.5 ms,
the upper ~5 ms. The design must state the band and the missing split, not quote 5 ms as the prize.
The count stage as specified would not close the gap either (C1 counts whole-send bytes, not the
fan-out or sending composition); only an A/B at matched draws, or a split of the fan jobs and
sending by whole-send vs not, settles it. Since the run is VOID for timing this is a design-day
statement, not a measurement.

**One more denominator check.** 28.8 MB is 47% of the 60.6 MB copies but 93% of the 30.6 MB sent up.
Any claim built on "about half of the copies" is wrong about the upload; the whole send is almost
all of what goes up. That makes the upload-bandwidth side of the prize larger than the MB-share
argument suggests and the CPU side smaller. Both directions are in the band above.

---

## 2. 2A: what the replacement costs, and when it loses

### 2.1 The design's fetch duplicates a fetch the landing already does (P1)

Today's landing (`card_merge_relay`, shadow.rs:9270-9324) already: fetches the card's bytes (the
relay's 2.0 MB in 126 pieces, host.rs fetch path), compares them against the CPU mirror `held`
(R3), finds the changed span (`first_difference`/`last_difference`, `merge_piece`) and
`put_changed` into title memory. The bytes the card wrote that R3 does not hold are exactly the
changed bytes it puts: **0.2 MB/frame (MEASURED, frame line "copying back 0.2 MB")**. So making R3
card-current, the whole precondition of a reset-safe changed-dword compare, needs a **0.2 MB copy
inside `card_merge_relay`, under the flight's own fence, with no new fetch and no new wait**. The
design instead proposes a new narrow fetch of the left pieces on the refresh side; that re-fetches
up to the whole send and adds a wait (2.2).

This is the smallest correct version of 2A, and it is much cheaper than the design prices. It is not
free: `card_merge_relay` runs on the relay thread while `take_now` writes R3 on the submitting
thread, so updating R3 from the landing needs an ordering or lock the design does not mention; the
landing already holds the `before` lock and argues the landed ranges are ones no refresh writes, but
R3 is a different buffer and that argument must be re-made. That is a must-fail test, not a cost line.

### 2.2 Costs the design does not price

- **Fetch wait.** The landing's fetch waits 1.6-2.6 ms for 2.0 MB in 126 pieces, merged into 14.8
  landings (relay line). A fetch on the submitting thread before the refresh, per submission (20 a
  frame), adds a wait of that order. For scale: the only frame-visible settle in the run is
  "title memory read 0.3 ms" (settles-by-reason line, 14:33:47.325247), which is the size of a
  single small wait. Any synchronous fetch above ~1.5 ms erases the 1.5 ms CPU lower bound.
- **Compare.** `word_runs` is AVX2 dword runs (shadow.rs:4801-4850). On the title-written pages only
  it is cheap in a quiet scene and up to the full 28.4 MB (1-2 ms, DERIVED at AVX2 compare speed) in
  a writing scene. The design quotes no compare cost.
- **Flight lag.** 20.0 flights, 14.8 landings, oldest held 13 submissions (FROM_WRITERS line,
  14:33:47.325299). R3 cannot be card-current for flights not yet landed. So a refresh-time baseline
  is either lagged (a reset can still compare equal, the correctness risk the whole design exists to
  avoid) or it needs a synchronous fetch (the wait). That trade is the design's real cost centre and
  it is not priced.

### 2.3 When 2A loses vs today

- Today's whole send is a fire-and-forget CPU memcpy (1.4-1.8 ms inside the copies parts) with no
  wait and an upload that overlaps. Any synchronous fetch whose wait exceeds ~1.5 ms makes 2A
  net-negative.
- A scene with frequent title writes (streaming, character-heavy) makes the fetch plus compare the
  whole send; the design's quiet-scene assumption is exactly the population the 0.0 does not measure
  (P0-1).
- The fetch and the sending sit on or block the submitting thread, which is where the frame's 22.4 ms
  preparing lives. Only a matched-draws A/B with the picture gate on both arms can settle it
  (memory: compare correct work against correct work).

Smallest fix: build the count (sec 3), then if built, land the landing's changed bytes into the
baseline (0.2 MB) rather than add a fetch; keep the keep_stores-style send behind a switch; the reset
canary and the INDIRECT_LARGEST canary both need work (2.4).

### 2.4 The reset canary's threshold is not scene-universal (P1)

The design sets the game canary at "INDIRECT_LARGEST <= ~425 under A1". The cited run reads 949 (and
900, 949 earlier) with keep_stores=0 (indirect mesh line, 14:33:47.325118). memclass's own comment
calls a few hundred normal. A pass/fail at 425 would fail the baseline. The must-fail needs a
same-scene, same-spot baseline pair (keep_stores 0 vs the A1 arm), not an absolute number, and the
unit test `a_counter_reset_reaches_the_card_only_without_keep_stores` (shadow.rs:13344) stays the
authoritative positive control.

---

## 3. The count stage: does each counter decide its verdict?

### C1 (whole sends by reason): right counter, wrong question for 2A

- **Decides its own verdict?** Yes for lever 1's declaration: it attributes the 226.8 runs to
  Refresh / Resend / LandingUnnoted / UpdateFree, the observer provably fires in the default config
  (219.8-227.7 runs/frame, MEASURED), and a coverage control (sum of reasons == LINE[7]) catches a
  bypass because every whole send funnels through `copy_now_one` (shadow.rs:8665-8669) and `resend`
  (shadow.rs:8765-8767) is the only direct site; `copy_as -> copy_now -> copy_now_one`
  (shadow.rs:8599-8631) is one funnel. Cheap: one atomic per run. I could not break this (sec 5).
- **Decides 2A?** No. It measures whole-send bytes, not what a changed-dword send would send, and
  not the fetch set. The design's claim that it "confirms ... a reset-safe changed-dword send would
  send ~nothing" is unsupported; the 0.0 is the vacuous zero of P0-1.
- **Negative control that would kill 2A:** title-written bytes among the whole-send copies close to
  28.4 MB (2A sends nearly the whole send, no prize), or a card-written set far above 0.2 MB (the
  baseline cannot be made current cheaply). **Positive:** title-written bytes ~0 and the landing's
  changed bytes ~0.2 MB, which is the design's hope and is currently unmeasured. C1 as written
  cannot produce either reading.
- **Smallest fix:** extend C1 with (a) title-written bytes among the whole-send copies, taken from
  the write watch the whole path already has (`take_now`'s `known` flag, shadow.rs:8516), no compare
  needed; (b) optionally, count-only `word_runs` over a sample of those copies, its own cost
  printed; (c) the landing's changed bytes (already 0.2 MB, one line). The count arm must not be an
  ms arm.

### C2 (alias overlap kind): decides B1 vs B2, cheap, with one honesty rule

- **Decides?** Yes: alias_carded vs alias_host vs alias_busy decides B1 feasibility, and busy torn
  out separately is required because `others_hold` returning `None` is folded into "shared"
  (shadow.rs:6845-6854). The design does split busy; keep that. A busy-dominated reading is
  inconclusive, not a vote for either design; say so in the text.
- **Cost?** Negligible. `unified_shared` only calls `others_hold` when `self.len < alias_max` (1 MiB,
  memclass.rs:459-464), and only for `!back` non-GPU_RO pieces (shadow.rs:6790-6799); PIECE is
  64 KiB (shadow.rs:3381), so the 39-42 MB is ~600-700 pieces a frame. One atomic each. It cannot
  distort ms.
- **Observer fires?** Yes in the measured run (39.44 MB alias, MEASURED), but see sec 4: that is one
  scene, and the [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) overlaps are character/skinning dependent.

### C3 (alias-guarded fetch/put/compare share): right population, wrong metric

- **Decides?** Partly. It gives the real fetch/put/compare share the declaration hides, which is
  what COPYBACK-WHY-1 sec 6 said was missing. But it counts MB and pieces, and the frame-critical
  metric is time: copy-back is on the relay thread beside prep, and the only frame waits are the
  settles (0.1/frame, 0.3 ms, and the only nonzero reason is "title memory read 0.3 ms"). A large
  alias fetch/put share can still be ~0 frame ms. Conversely, a small share can own the 0.3 ms
  settle. C3 cannot bound either.
- **Smallest fix:** add a per-alias share of COPY_BACK[0] (the landing's own time) and of the
  settles by reason; without it, state plainly that C3 bounds declarations and the A/B must give the
  ms.
- **Attribution hole (P2):** ranges are joined per shadow before the scan (relay_hand_back,
  join_ranges). A joined piece that only partially overlaps an alias range is counted whole, which
  over-states the alias share. Intersect per sub-range, or report a both-in and a partly-in column.

### C4 (cpu-only reader probe): cannot yet observe what it must

- **Decides?** Only if it can arm cpu-only pages. `cpu-only` is not an `allocclass::Kind`: memclass
  derives the class from page protection (`of_protection`, memclass.rs:273-302), and its doc records
  `0x801` no-access-either-side as cpu-only (memclass.rs:970). The probe arms allocations of
  allocclass kinds (`wc`, `gpu_ro`, `cached`, `cpu_heap`, class.rs:117-137) and only pages whose
  `Protect == PAGE_READWRITE` and that are in no guarded 64 KiB block (class.rs:384-404). The pages a
  cpu-only read would touch may not be PAGE_READWRITE, and "cpu_only" is not a mask it parses. As
  written, C4 can arm nothing and read zero; that zero would be no observation.
- **Smallest fix:** target pages from the memclass records (not allocclass kinds), log the armed
  cpu-only page count, and require armed > 0 plus a pilot that a known cpu-only page is armed and
  fires before any zero is allowed to count. The probe faults by design; it is not an ms arm.
- **The existing 0.00 MB title-read figure is vacuous too (P2):** the unified line says "read blocks
  none" and COPYBACK-WHY-1 glosses it "(no VICTORY_UNIFIED_READ_BLOCKS file)", but env.txt sets that
  variable to a path that does not exist in the run folder. The guard was named but never armed, so
  "as the title was seen reading there 0.00 MB" is absence of observation.

**Count-stage cost summary.** C1, C2, C3 add atomics on hundreds to thousands of events a frame and
cannot distort ms; C3's populate is bounded by the same ~650 pieces. C4 faults pages and does
distort; keep it out of any ms arm (the design already says so). The census lesson (arms cost 5-13
ms) applies only to C4 and to any count-only compare added under C1; both must self-report and be
run as count-only.

---

## 4. What is only seen in one run or one scene

- Every number here is from run 162631, which is VOID for timing (board 16:4x: idle cinematic camera
  drift, 6300-6734 draws against the 3300-4300 band, memory pressure critical). The design says no
  ms extrapolation, but it still uses the same run's 0.0 title-changed and 39-42 MB alias as the
  basis for the build order.
- The alias population (the [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) skinning overlaps) is character dependent. The shop front may have
  few faces, so alias_carded could read 0 for lack of subjects, not for lack of a carded second
  copy. C2 and C3 need one character scene in addition to the shop.
- C4's probe must run over two scenes plus driving (the design says so; keep it, and add a moving
  camera, since the first census sat in a near-static view).
- The 2A fetch-versus-copy crossing is PCIe and driver specific (one card, one driver). The band in
  sec 1 and the fetch wait in sec 2 are not portable.
- `refresh_from_writers` was ON in this run and off by default. Any count run must either hold it at
  the measured value or report both, because it changes the alias and refresh populations directly.

---

## 5. What I tried and could not break

- **C2's cost.** Bounded by `alias_max` (< 1 MiB) and 64 KiB pieces to ~650 pieces/frame; the
  expensive `others_hold` scan already runs on the same pieces. Adding a kind return and one atomic
  cannot distort ms. Could not break.
- **C1's coverage control.** All whole sends funnel through `copy_now_one`; `resend` is the only
  direct site; `copy_as -> copy_now -> copy_now_one` is one path. A tagged reason plus sum == LINE[7]
  will surface any caller the design's site list missed (e.g. `take_now`'s else branch,
  shadow.rs:8524). Could not break, provided the count prints the total beside the sum.
- **The "5 ms is too high" attack.** I could not prove it wrong. The parts leave the fan-out and
  sending composition unprinted, so 5 ms survives as an upper bound; it is the derivation, not the
  number, that is unsupported. I also could not rescue it from a double count: PREPARING[1] is
  added once per byte.
- **The whole-send observer fires in the default config.** 219.8-227.7 runs every frame, MEASURED.
  This is a real positive control for C1, unlike the 0.0.
- **The put/fetch figures are internally consistent.** 0.2 MB put (frame line) with 2.0 MB fetched
  and 475 card compares, across four frame lines. I could not make them disagree.

## 6. What I did not check

- I did not re-open the kit; the contract classes are taken from COPYBACK-SRE-1 and the checked
  paraphrases, not re-walked (the other lens).
- I did not verify the data-loss sequences (A1-A4, B1-B5) or the console axioms; that is the contract
  lens.
- I did not measure anything: no cargo, no game, no A/B. The band in sec 1 is arithmetic on one VOID
  run.
- I did not confirm whether the alias forced landing's 39 MB feeds the 28.4 MB whole send across
  frames. If it does, 2B's true prize includes part of the whole send and is larger than the 0.3 ms
  ceiling in sec 2 suggests; C3 plus a frame-over-frame overlap check would settle it. This is the
  one coupling that could change the 2B verdict upward, and it is unmeasured.