# ARCH-PARKED-1: every item parked or DO NOT BUILD on 2026-12-03, re-labelled under the architectural advancement directive

Research sub-agent (T3 thread 8e462611), 2026-12-03 18:05 PC clock. Read-only: shell and file tools only,
no cargo, no game, no commit. Wrote only this note and one WORKBOARD line.

## 0. The rule this note applies (CONDUCTOR.md, "Architectural advancement directive", user 2026-12-03 18:1x)

- A failed implementation does not disprove the architectural objective. A correctness blocker is a research
  obligation, not a reason to abandon the mechanism. An uncertain benefit earns a bounded prototype. Savings
  estimated under the current architecture are NOT a ceiling for a different architecture.
- Every parking reason is exactly one of: (1) fundamental hardware limitation, (2) implementation limitation,
  (3) insufficient measurement, (4) unfavourable economics under the current implementation, (5) actual
  architectural impossibility. For 2-4, name the smallest alternative implementation or experiment that could
  change the verdict. Reject the broken mechanism, not the research direction.
- Credit is also: eliminated categories of runtime work, removed architectural constraints, demonstrated
  previously unestablished hardware capabilities, and mechanisms that enable later optimizations.

Labels used below: KIT / MEASURED / CODE / SPEC / EXA / GUESS follow the source notes (each source note
records its own graph, kit and Exa use; this note does not re-run them, see section 12). Class numbers are
the list above; "H_Lim" only for class 1/5 when proven, otherwise "I_Lim" (2/4) or "U_Lim" (3), per CLAUDE.md.

## 1. Method, and what counts as "today"

Board range read: WORKBOARD.md lines ~3014-3146 (the 2026-12-03 section; line 3146 is the directive itself).
Grepped for PARK, parked, DO NOT BUILD, "not a lever", I_Lim, CLOSED, "stays" (the "not a lever" phrase
appears only inside DSTORAGE-CENSUS-REFUTE-B quoting MAX-STREAM-1, not on a board line). Read in full:
`WRITER-HOOKS-DESIGN-2.md`, `GUARD-PARTS-REFUTE-A.md`, `GUARD-PARTS-REFUTE-B.md`, `COPYBACK-SRE-1.md`,
`COPYBACK-SRE-REFUTE-A.md`, `COPYBACK-SRE-REFUTE-B.md`, `DSTORAGE-CENSUS-1.md`,
`DSTORAGE-CENSUS-REFUTE-A.md`, `DSTORAGE-CENSUS-REFUTE-B.md`, `TEXGEN-REVIEW-2.md`,
`PB23-TITLE-SYNC-1.md`, `zc-docs/docs/zero-copy-graveyard.md` (G-13..G-15 cite run 20261203-124658, today).

Items deliberately NOT counted as parked directions, with the reason, are in section 11 (PORT1 Stage C,
the COPYBACK-COUNT build defect, the ROAD A1 load stall, the TEXGEN plant arm).

## 2. The nine parked items at a glance

| # | item (today's label) | direction it serves | rejected mechanism | class | ceiling flag |
|---|---|---|---|---|---|
| A | GUARD-PARTS (WRITER-HOOKS-DESIGN-2, S2-S5) | fine-grained write knowledge: read only what the title wrote | per-4KiB dirty-part guard mask + fault-budget escalation | 4 (cost), with a fixable 2 co-blocker | YES |
| B | COPYBACK-SRE 2A | one canonical backing: kill the 28.8 MB/frame whole send | narrow fetch into R3 + `word_runs` value diff | 2 (impl; prize also class 3) | YES |
| C | COPYBACK-SRE 2B/B2 | one holder per physical page: kill the alias second copy | B1 as a new build; B2 one holder on range overlap | 2 (impl) | YES |
| D | DSTORAGE census + PoC | offline conversion + GPU decompression: remove CPU decode/detile | S0 census as written, S1/S2 PoC | 4 (cost), with 3 unmeasured eligibility | YES (clearest) |
| E | TEXGEN-REVIEW-2 P2-C | skip work on unchanged textures with a bounded staleness | mode 1 Skip with no post-hot hash | 3 (U_Lim: reachability unproven) | no |
| F | PB23-TITLE-SYNC-1 pacing/trim | faithful frame events: live reads without a snapshot | `writer_n` throttle as the reuse cure; the reuse count | 4 (cost measured on the crude level) | YES |
| G | zero-copy-graveyard G-13 | live reuse without copy (PB-18 route b) | hold every told signal until its generation retires | 4 (measured; wrong population) | no |
| H | zero-copy-graveyard G-14 | reduce guard re-read cost | GUARD_HOT / longer rests | 4 (cost) | YES (light) |
| I | zero-copy-graveyard G-15 | live read with no copy, no ask, no guard (route b) | "the pool's held bytes are immutable" | 2 (surviving route is (c), I_Lim) | no |

## 3. A. GUARD-PARTS (WRITER-HOOKS-DESIGN-2; GUARD-PARTS-REFUTE-A and -B)

**DIRECTION.** Fine-grained write knowledge, so a refresh reads only the bytes the title actually wrote and
the guard's blind unit is small. It serves the elimination of the whole "unchanged re-read" category: in run
123403 (still view, matched draws) 31.47 MB/frame sits under 64 KiB-only marks, of which guard REST 15.01,
guard "another view / mapping change" 11.60, guard title-write fault 2.56, kernel write-watch all-16 2.07
(the design's own final line sums 29.17 MB of the first three). It also removes the architectural constraint
that the tracked unit is 64 KiB (watch.rs:36 PAGE, :38 KERNEL_PAGE, :41 PARTS=16, :43 WHOLE; the comment at
:33-35 records the judged cost of a global 4 KiB unit), and it builds the tell infrastructure (per-part notes
through store-beside) that writer hooks later reuse.

**MECHANISM REJECTED.** Per-4KiB dirty-part guard mask with fault-budget escalation (VICTORY_GUARD_PARTS
0|check|1): per-part VirtualProtect in the fault handler, a per-dirty-block u16 mask, part notes, per-part
alias propagation, per-part cover/rest, store-beside carrying the mask, escalation to today's whole open
after k part-faults. Refute A (contract/data loss): BUILD THE COUNT ONLY, 2 P0 + 2 P1 + 3 P2, all I_Lim.
Refute B (cost/evidence/tests): BUILD THE COUNT ONLY, 2 P0 + 6 P1 + 8 P2. Board 16:5x: PARKED, labelled
I_Lim COST/RISK, "NOT impossible".

**CLASS: 4, unfavourable economics under the current implementation.** Evidence, from the design's own
numbers and refute B's arithmetic (ARITH):
- The prize rate used in the design (0.149 ms/MB) is from run 122744, a census arm whose instrument costs
  5.6-13.4 ms/frame; the bytes come from run 123403, which measures the same bucket at 0.085 ms/MB (29.29 MB,
  2.490 ms). At the rate of the run the bytes come from, 29.17 MB is ~2.5 ms summed over threads, ~0.3 ms
  submitting-thread direct, not 4.35/0.47.
- Per-block break-even: a 64 KiB re-read avoided saves ~9.3 us summed (~1.0 us direct); one extra title
  fault costs ~14.5 us measured, upper bound (run 060128 had the block counter on; likely 8-12 us).
  d = 1 written part per block is the only clearly positive case. With k = 2 the first k-1 faults are still
  paid, so escalation bounds the cost at (k-1) x dense blocks, not "dense stays ~1 fault".
- The P0s are a second, fixable blocker: keeping the block in `protected` while parts are open, then
  `cover` -> `clean.insert` at watch.rs:5064 marks a resting writable part clean (lost write, own view), and
  `protect_alias`'s early return at :5657 skips the rest refusal when `protected` is set (lost write on the
  alias). Plus P1s: a beside put straddling two parts masks only one (titlewrite.rs:492 refuses cross-BLOCK
  but not cross-PART), a zero mask must never be noted (Journal::note seeds all 16 with `before` and stamps
  none), and per-part opens must clear PUBLISHED/SOLE. These are implementation defects, named with must-fails,
  not a hardware wall.

**CEILING FLAG: YES.** The parking compared the saved helper-thread copy time against a title-thread fault
cost, both measured inside today's copy architecture and today's fanout. The submitting-thread direct share
is only ~11% of the bucket's time (0.732 of 5.559 ms in 123403), and the share of the fan-out wait that these
reads own is unmeasured (`prep_split` 3391a11b1, pending). The mask's real claim is a category change (the
blind unit 64 KiB -> 4 KiB, and a tell path for hooks); that value is not in the per-block break-even, and it
rises when the whole send (B) and the alias round trip (C) stop dominating the copy list.

**SMALLEST ALTERNATIVE (2-4).**
1. No code, six pending decision runs already named by the design: stage-0 split (fd2a8142a: GuardAlias vs
   GuardAliasRests vs mapping), writers' census (VICTORY_BLOCK_COUNT=2), `prep_split` copies-split (the
   fanout-wait share), Coz ranking of guard_fault/ask_guards/reads, the `VICTORY_GUARD_REST=0` timing arm
   (live switch, never run), and the S0 histogram.
2. One-line experiment: `VICTORY_GUARD_REST=0` at matched draws, the fault/byte trade (CONTRIB row 21
   estimates +0.6-2.5 ms title-thread for up to 15.79 MB of REST re-reads saved; sign unknown).
3. Smallest code fix that removes both P0s and keeps the mask: do NOT keep the block in `protected` on a
   per-part open (refute B P0-1 fix b: let the existing whole-block `protect_alias` re-protect it), report
   WHOLE for every not-protected block, forbid a zero part note, and mask the full [at, at+size) range of
   every beside put. Then S0 must histogram distinct FAULTING 4 KiB addresses per block (not changed parts;
   a same-value store faults and is part of both the prize window and the fault multiplier), with a planted
   same-value store as the positive control. Then S1 probe, then the timing A/B with the picture gate.

## 4. B. COPYBACK-SRE 2A (reset-safe changed-dword send; REFUTE-A and -B)

**DIRECTION.** One canonical backing, many views (user framing 16:5x). Make the card's bytes (R2) the compare
baseline so the 28.8 MB/frame whole send (copy-up) becomes a changed-dword send. The whole send is 93% of the
30.6 MB actually sent up and 47% of the 60.6 MB the frame line calls copies (COPYBACK-WHY-1 sec 5; refute B
sec 1). The direction eliminates the whole-send category and removes the constraint that the stale CPU mirror
(R3) is the only baseline; it is the direct answer to the keep_stores=1 reset bug (the growing mesh,
INDIRECT_LARGEST canary memclass.rs:834) that forces whole sends today.

**MECHANISM REJECTED.** A1: narrow fetch of the written pages into R3 (not R1), then `word_runs(title vs
R3-now-card-current)`. Refute A: DO NOT BUILD as written (I_Lim cost/risk, route open). Refute B: DO NOT
BUILD, count first. Board 17:0x and 18:0x: route open, first behaviour switch follows the count.

**CLASS: 2, implementation limitation.** Evidence:
- P0-2 (CODE): `word_runs` (shadow.rs:4795, called :8551) is a pure AVX2 value diff with no dirty/sent/
  `fetched_after` skip. The cited basis (MAX-UNIFIEDBACK-1 sec 6.6(c)) says "merge as in the normal path";
  the normal merge is `card_merge_relay` (shadow.rs:9270), which reads title just before the store and skips
  title bytes the card had not received. A1 drops that discipline, so a shader-written dword the title never
  stored differs from the stale title value and IS sent, overwriting the shader's write; and whether it is
  overwritten now depends on fetch-vs-shader timing (a new intermittency the default does not have).
- P0-1 (CODE): the "title-changed runs 0.0" MEASURED figure is a vacuous zero. LINE[4]'s only production
  caller is inside the changed-dword branch gated at shadow.rs:8516-8519 (`changes_only || send_changed() ||
  (ub_left && UNIFIED_KEEP_STORES.on())`); with keep_stores=0 the whole send takes the else at :8520-8524 and
  never computes a compare. 0.0 = no observation, not no events.
- P1-2 (CODE): the landing's fetch (host.rs:10500-10538) uses the relay thread's allocator/list/buffer/fence/
  event; A1's fetch would run on the prepare thread and cannot reuse them concurrently.

**CEILING FLAG: YES.** The ~5 ms is a band of ~1.5 ms (byte work alone: copy reads 1.41 + fills 1.82 of the
11.10 copies) to ~5 ms (if the 4.43 fan wait and 1.61 sending scale with the whole send), from one run that
is VOID for timing (162631: idle cinematic drift, memory pressure). Refute B shows the whole send is almost
all of the upload, so the upload side of the prize is larger than the MB-share argument and the CPU side
smaller; neither the fan jobs nor "sending" is split by copy kind, so the band is a current-architecture
estimate, not a bound on eliminating the send.

**SMALLEST ALTERNATIVE (2-4).** Refute B's cheap version, "landing-into-R3":
- `card_merge_relay` already fetches the card's bytes and computes the changed span; the bytes the card wrote
  that R3 does not hold are exactly the 0.2 MB put. Make R3 card-current inside `card_merge_relay`, under the
  flight's own fence, with NO new fetch, and re-make its ordering/lock argument for R3 (the landing holds the
  `before` lock; R3 is a different buffer and the argument must be redone, as a must-fail test).
- Count first, one commit: extend C1 with (a) title-written bytes among the whole-send copies from the write
  watch `take_now` already has (shadow.rs:8516 `known`, no compare needed) and (b) the count-only would-send
  volume of a card-baseline diff on a sample, its own cost printed. Coverage control: reasons sum to
  LINE[7]. Positive control: an injected title change and an injected shader-only change are both counted.
- Acceptance gate, corrected: "A1's card bytes after refresh == whole-send's card bytes after refresh" on the
  left pieces, PLUS a same-scene, same-spot INDIRECT_LARGEST baseline pair (949 is normal in the cited run;
  the <=425 absolute bar would fail the baseline), PLUS the unit test
  `a_counter_reset_reaches_the_card_only_without_keep_stores`.
- Blocked today by the COPYBACK-COUNT P0 (see section 11): fix that first, it has a named fix.

## 5. C. COPYBACK-SRE 2B/B2 (alias second copy; REFUTE-A and -B)

**DIRECTION.** One holder per physical page (MEM-A16: one physical page at many addresses, same bytes). It
eliminates the alias guard's reason to exist (the guard forces a landing to R1 so the second copy's refresh
from title memory is current, memclass.rs:42-44, the [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) faces-skinning fix), and with it the second
backing and its refresh round trip (41.84 MB declared; real fetch/put/compare share UNCOUNTED). B1 is the
narrow card-to-card version; B2 is the one-holder version.

**MECHANISM REJECTED.** B1 as a new build; B2 "one holder" decided on title-address range overlap. Refute A:
2B = BUILD WITH CHANGES (B1) / B2 parked behind the section-holder substrate. Refute B: 2B = DO NOT BUILD,
reconcile first.

**CLASS: 2, implementation limitation.** Evidence:
- Refute B P0-2 (CODE): B1 IS ALREADY BUILT. `refresh_from_writers` (host.rs:5513-5537, print :6189-6235)
  serves a refresh under another copy's writes by a card-to-card copy from the writer, in a prelude list of
  its own (host.rs:12085-12135). It is off by default (first choice "0", perf.rs:581-595), but the measured
  run 162631 turned it ON (env: VICTORY_REFRESH_FROM_WRITERS=1) and it moved 15.0 refreshes/frame, 217.6 KB
  in 28.5 card copies. The design's inventory has no row for it and says "neither is built"; both wrong, and
  its 39-42 MB alias figure was measured with this mechanism on.
- Refute A P1-3 (CODE + KIT LD-A23): B1 is valid only between layout-compatible resources; `others_hold`
  (shadow.rs:10848) returns a bool, not kind/dimension/format/tiling, and a raw CopyBufferRegion between a
  tiled texture and a linear buffer corrupts. C2 must count format/layout, not just carded/host/busy.
- Refute A P1-4 (KIT MEM-A16): B2 needs physical-page identity (`inplace::pages_of`, `has_alias`), not range
  overlap; plus the MEM-A15 view-protection fix (xmem.rs:2275 maps every view read-write today, VIOLATES)
  and WT-A9 cross-view write tracking. That is the section-holder substrate, not buildable here.
- Refute A P1-5: C3's per-frame table clear is blind to late landings (the relay lands beside prep and
  often late); key the table by (shadow, flight) and retire at `copy_back_done` (host.rs:10736-10739).

**CEILING FLAG: YES.** Refute B's "copy-back frame ceiling ~0.3 ms" and the relay-thread hidden-cost logic
are current-architecture measurements: the relay lands beside prep, the frame line's copy-back ms is not a
real cost on releases, and the visible symptom is flashes (memory: copyback-cost-hidden-on-released-builds).
Bounding the alias direction on 0.3 ms frame time is exactly the ceiling the directive forbids; the payoff
is eliminating a representation class and the guard's reason to exist.

**SMALLEST ALTERNATIVE (2-4).**
1. Count C2 + C3 on the fixed config with REFRESH_FROM_WRITERS held at its measured value (or report both
   arms): alias overlap kind carded/host/busy (busy = inconclusive, not a vote), and the real alias-guarded
   fetch/put/compare share with the table retired at `copy_back_done`; a positive control must include a LATE
   landing (declared frame N, fetched frame N+1). C2 must record dimension/format/layout.
2. Extend `refresh_from_writers` with the LD-A23 layout/format gate and count its refusal share. That is the
   B1 feasibility gate; building a second B1 path is the wrong smallest step.
3. For B2: count physical-page-identity overlaps separately from range overlaps, then the MEM-A15 + WT-A9
   substrate. Until then B2 stays behind the section-holder work, not behind a hardware limit.

## 6. D. DSTORAGE (offline conversion + GPU delivery; Census-1, REFUTE-A, REFUTE-B)

**DIRECTION.** Replace the CPU decode and CPU detile path with an offline package conversion plus GPU
decompression (GDeflate) into a GPU-only destination. It would eliminate the CPU decode category
(zlib/BCPack), the CPU detile category for eligible textures, and the CPU staging copy, and it demonstrates a
hardware capability not yet established on the 5080 (GPU decompression through our own D3D12 device, Route B
MIT reference, no dstorage.dll). Converted files stay local-only.

**MECHANISM REJECTED.** The S0 census as written, and the S1/S2 PoC route. Refute A: S0 BUILD WITH CHANGES;
C3c READPROBE DO NOT BUILD as written (P0: the eligibility gate is blind to our own detile reads of GPU_RO
destinations, so eligible is overstated; P0: the readprobe arms unsafe/vacuous). Refute B: S0 BUILD WITH
CHANGES, NARROWED (C6 + C3a/b + C4 first; C1/C2 as denominator; C5 behind an unperturbed control; C3c
deferred). Board 18:1x: STAYS PARKED, I_Lim cost.

**CLASS: 4, unfavourable economics under the current implementation.** Evidence (MEASURED, from 11-30
dstorage.log runs of the same save class, so not from the shop):
- Whole-request execute (file read + decode + destination write + waits) p50 0 ms, zlib p99 7 ms, bcpack p99
  33 ms, none p99 5 ms.
- Worker pool occupancy p50 ~0.00, p90 0.02-0.05, max 0.17-0.34 of 32; the pool is typically idle.
- Bytes by codec: 90-92% zlib, 3-6% bcpack, 3-6% none. Decode is a fraction of the whole request, and it is
  not on the submitting thread (32 below-normal workers, plus 3 real-time at normal).
- The route's frame spikes are 2-15x the 30-35 ms frame (14-21 frames over 70 ms per 5 s, max 505 ms) while
  decode is sub-millisecond per request; MAX-STREAM-1 ranks mapping calls and the texture queue above decode.
- Honest frame-ms bound: direct decode saving 0; contention/hold saving ~0-2 ms, only in bursts, plausibly 0.

**CEILING FLAG: YES, the clearest instance of the day.** The parking used a current-architecture saving
estimate (decode CPU ms) as the ceiling for the whole direction. That estimate bounds only the CPU decode
slice of today's path. It does not bound:
- the ELIGIBLE fraction by bytes (C6), which was never counted, and which is the actual decision number;
- the CPU detile category (C4), never counted with its own timer (the reused `refreshcause::detiled` timer
  is a vacuous 0 unless READ_CENSUS and READER_CLASS are on, texture.rs:1812 / refreshcause.rs:39-41);
- the elimination of the CPU staging copy and the CPU texture path, which is a category, not an ms slice.
Also, refute B's own framing ("decode not the hitch lever") is a measured statement about hitches, not about
conversion; the design says the same.

**SMALLEST ALTERNATIVE (2-4).** Build the narrowed S0 count as ONE count-only commit (off byte-identical):
- C6 eligibility ledger with C3a structural class and C3b our-reader-clean computed as
  `readcensus::census_read(piece) == Clear` for EVERY piece including GPU_RO (all-kinds mask), never
  `read_census_pieces` (memclass.rs:751 skips GPU_RO) and never `asked_consumers` / `read_census_exempt`
  (they exempt Kind::Refresh, which is our detile). Refusal buckets: our_reader_read, our_reader_blind,
  title_read_unknown, layout_unknown, codec_unconvertible, dest_cpu_only. Evaluate our-reader-clean at
  WINDOW CLOSE (READ marks persist), not at landing.
- C4 with its OWN timer (2 Instant reads around `detile_now` / `fill_plane`), independent of
  `refreshcause::on()`, reporting `detiles_observed` beside `detile_ms`.
- Classification after `drop(lanes)` (dstorage.rs:1030-1032), never under the DS scheduler mutex; the ledger
  lock a leaf, compute-before-lock.
- Pin VICTORY_READ_CENSUS=1, VICTORY_READER_CLASS=1, VICTORY_CENSUS_PRODUCER_EXEMPT=0,
  VICTORY_CENSUS_PIECE_GATE=0 (else blind), and run on a STREAMING route, not the shop (the shop is
  near-vacuous for DS); requests_observed > 0 is the armed check.
One run then answers eligible_bytes/total and detile_ms_streamed, the two numbers that decide whether the
direction has an architectural prize. C3c (title reads) stays deferred behind that gate.

## 7. E. TEXGEN-REVIEW-2 P2-C (no staleness bound)

**DIRECTION.** Skip texture refresh work (hash, re-copy, upload) for textures the title has not rewritten,
using a generation watch, so unchanged textures stop costing refresh. It demonstrates a non-perturbing,
staleness-safe skip; `check`/`1` are not timing arms.

**MECHANISM REJECTED.** Mode `1` Skip with no staleness bound for a blind writer that first writes after the
64-frame hot window (`texture.rs:130,1497-1500`): Skip takes no hash, so the sticky blind net
(`found_blind`, texgen.rs:308-312) cannot arm, and a quiet texture is skipped forever.

**CLASS: 3, insufficient measurement (U_Lim).** Evidence: the review's own wording, "the blind net can only
arm while a hash is TAKEN ... Reachability of such a writer is UNPROVEN either way (U_Lim)". The documented
blind classes (boot logo video, loading animation, six-star screen) are hot at creation and are caught; an
unknown late blind writer on an old texture is not. P1-B also makes the check plant vacuous at the still
shop: `PLANT_DROPPED` counts every dropped FILE bump, including non-texture buffers, so a still scene reads
NOT CAUGHT (VOID) spuriously, and FILE does not write guarded textures when still.

**CEILING FLAG: NO.** This is a correctness/staleness bound, not a saving estimate.

**SMALLEST ALTERNATIVE (2-4).**
1. In mode `1`, still hash every K-th turn even when Skip would be taken (e.g. K = 64), bounding staleness
   at K x 8 frames instead of unbounded (I_Lim, a cost choice).
2. Fix P1-B: scope the dropped counter to FILE bumps whose range overlaps a judged guarded texture, and base
   NOT FIRED / NOT CAUGHT on that count; run the plant during movement/streaming.
3. Fix P1-A (`refresh_unlocked` counts a miss but never calls `found_blind`, texture.rs:1743-1767) before any
   VICTORY_TEXTURE_NO_WAIT=1 run; it is not a default-config hole.
4. Then the check over boot video, loading, a streaming section and the heavy spot, with K = 0 and M > 0,
   before `1` is judged at matched draws and by the user's eye.

## 8. F. PB23-TITLE-SYNC-1 (trim / pacing route)

**DIRECTION.** Make frame events faithful to the card (GX-A21: origin N+P after frame N's flip, P = the
title's period), so the title cannot reuse an L0-read ring slot before the card ran it. This removes the
PB-23 snapshot constraint, makes the direct read legal without a snapshot, eliminates the snapshot copy
(~0.45 ms) and the road quilt on rings, and demonstrates console-faithful frame pacing (CP-A2, GX-A21). It is
the door to zero-copy on mutable rings.

**MECHANISM REJECTED.** `writer_n` frame throttle as the reuse cure, and the reuse count as proposed
(VICTORY_L0_REUSE_COUNT). Refute B's P0-2 (board 11-30 12:00) killed the pacing route on cost; the count was
refused by both refutes because the probe `wrote` hook is on the guarded fault path and L0 heaps sit on
unguarded write-watched private runs, so title stores there raise no fault and A=B=C=0 would be a false zero.

**CLASS: 4, unfavourable economics under the current implementation.** Evidence: the gate held the origin
~43 ms/frame (overlapping card work); the frame-time cost was ~8-9 ms (37-38 -> 45-47 ms), against the
~0.45 ms L0 saves. Correction already recorded in the note (MAX, 10:0x 12-02): the 43 ms line was misread;
by contract (README rows 1 and 31, CP-A2, GX-A21) honest frame events make the direct read legal without a
snapshot, and a GX-A21-as-written level (origin N+P after frame N's flip) is being designed in
GX21-FAITHFUL-ORIGIN-1.md.

**CEILING FLAG: YES.** The 8-9 ms is the cost of the crude `writer_n`/gate level, not of a faithful origin.
Using it to close "the pacing route" is exactly a current-implementation estimate used as a ceiling; the
faithful level is a different implementation whose frame cost is unmeasured.

**SMALLEST ALTERNATIVE (2-4).** Build GX21-FAITHFUL-ORIGIN-1's origin N+P level, off by default, one
isolated branch, and measure: (a) frame cost at matched draws, (b) the reuse count with a NON-BLIND observer
(the EPOCH-1 canary, which compares CPU snapshots against the destination at the flight's own fence and does
not need the write watch on L0 heaps), (c) whether B falls to 0 (title uses the frame bound) or C dominates
(title waits on nothing of ours). If the faithful level costs less than the snapshot's ~0.45 ms plus the
quilt risk, PB-23's snapshot can be retired for the rings it covers. Frame pacing is SILENT in the contracts,
so a default change needs the user's sign-off; an off-by-default experiment does not.

## 9. G, H, I. zero-copy-graveyard G-13, G-14, G-15 (all cite today's cause-hold count, run 20261203-124658, exe ce2d6f27a)

### G-13: "hold every told signal until its generation retires" as a reuse cure
**DIRECTION.** Make live reuse of pool bytes legal without a copy by gating reuse on completion signals
(PB-18 route b/c family). **MECHANISM REJECTED.** Holding every told signal until its generation retires.
**CLASS: 4, unfavourable economics under the current implementation.** Evidence: 42692 write-while-held byte
hits; 0 released early; 81% (34775) are title writes with no signal of ours pending; 19% after the card was
seen done. Signals are already told only after the card is seen done, so the cure would have prevented NONE
of the observed hits, while costing 128418 waits / 5566.8 ms summed (longest 3.1 ms). Not a hardware limit.
**CEILING FLAG: no** (a measured cost of this mechanism, not an estimate used as a ceiling). But the
alternative population, the 81% no-signal writes, is untested.
**SMALLEST ALTERNATIVE (2-4).** Target the no-signal writes: extend the cause-hold count to classify the
34775 hits by (a) whether the title re-reads the written byte within the flight window (dead-write share) and
(b) writer identity; if a large share are write-once or dead, a bounded copy-on-write or faulting hold on the
first post-record write is the experiment (I_Lim). Write prevention (G-15 route c) is the stronger sibling.

### G-14: GUARD_HOT / longer guard rests, and "the guards' lock is the big guard cost"
**DIRECTION.** Reduce guard re-read cost, the largest unchanged re-read bucket (REST 15.79 MB/frame).
**MECHANISM REJECTED.** Longer rests / GUARD_HOT. **CLASS: 4, cost.** Longer rests grow the REST bucket; the
guards' lock wait is only 2.23 ms all threads here (versus a contributor's 20.7/15.2 ms at the same fault
rate), and 0.0 faults are handled under the guards' lock here (alias protection outside the lock is a
launcher default), so there is little lock-side saving. A cost/risk verdict, not an impossibility.
**CEILING FLAG: YES, light.** The diagnosis "the guard cost here is re-reads, not lock waiting" is a
current-architecture statement; it does not bound a finer-unit design (GUARD-PARTS), which changes the
re-read unit and the blind window.
**SMALLEST ALTERNATIVE (2-4).** `VICTORY_GUARD_REST=0` timing arm (no code, never run) for the fault/byte
trade, plus the per-part rests that come with the 4 KiB mask (blind unit 16x smaller). Both are in A's
experiment set.

### G-15: "the pool's held bytes are immutable" (PB-18 route b)
**DIRECTION.** Live read of held pool bytes with no copy, no ask, no guard (PB-18 route b).
**MECHANISM REJECTED.** The immutability premise. **CLASS: 2, implementation limitation.** Evidence: the
same count found 81% of write-while-held byte hits are title writes with no signal of ours pending, so the
title rewrites held pool bytes on its own bookkeeping; the premise is measured false. Route b as a
justification is dead; the surviving implementation is route (c), write prevention (U_Lim -> I_Lim, OP-9),
which is in progress as the PORT1 per-chunk hold. **CEILING FLAG: no.**
**SMALLEST ALTERNATIVE (2-4).** None for route b (the premise is false for this title). For the direction,
the smallest step is the PORT1 count stage, already the flagship; its prerequisites are the frozen-contract
text revision and the two P0s of PORT1-REFUTE-4, not a new idea.

## 10. Ranking by architectural payoff, and the top 3

Ranked by categories eliminated, constraints removed, capabilities demonstrated (not by today's ms):

1. **D1: one canonical backing, many views** (items B and C). It eliminates the alias guard's reason to
   exist, the second backing, the refresh round trip and (via 2A) the whole-send category. It removes the
   constraint that title memory is the only compare baseline. It is the user's own framing (16:5x). The
   biggest structural win, and the one whose cost estimates are the most clearly current-architecture bound.
2. **D4: faithful frame events** (item F). It removes the snapshot constraint, makes live reads legal
   without a copy and demonstrates console-faithful present/origin. Highest leverage on the zero-copy
   direction. It is already resourced (GX21-FAITHFUL-ORIGIN-1.md), so it is ranked, not allocated below.
3. **D2: fine-grained write knowledge** (item A). It eliminates the 64 KiB unchanged re-read category,
   removes the constraint that the tracked unit is 64 KiB, and is the tell substrate for finer sends, hooks
   and per-part rests. An enabling mechanism, not just an ms lever.
4. **D3: asset-delivery architecture** (item D). It demonstrates a new capability (GPU decompression on the
   5080) and would eliminate the CPU decode/detile/staging categories, but its measured decode payoff is ~0
   and its decision number (eligible fraction) has never been taken; it also adds a conversion pipeline.
5. **D5: texture staleness watch** (item E). Narrow but clean; a bounded skip with a staleness floor.
6. **D6: signal-hold / rest sub-mechanisms** (items G, H) and route-b premise (item I). Refinements of the
   live-read and guard directions; both are now subordinate to the per-part mask and write prevention.

**Top 3 candidates for the ~25% research allocation, with their smallest experiments:**

1. **D1, one canonical backing (C, then B).** Smallest experiment: (i) C2/C3 count (alias overlap kind with
   layout/format, alias-guarded fetch/put/compare share retired at `copy_back_done`) on the fixed config with
   REFRESH_FROM_WRITERS held at its measured value; (ii) enable/extend `refresh_from_writers` with the LD-A23
   layout gate and count refusals; (iii) the 2A "landing-into-R3" prototype (no new fetch) behind a switch
   with the reset canary. Prerequisite: the COPYBACK-COUNT P0 fix (section 11). Payoff: the whole-send and
   alias-second-copy categories, and the guard's reason to exist, all disappear together.
2. **D2, fine-grained write knowledge (A).** Smallest experiment: S0 fault histogram (distinct FAULTING
   4 KiB addresses per block, not changed parts) plus S1 OS probe (per-4KiB VirtualProtect on a section view
   faults independently; an inplace-opened range refuses with error 87), plus the P0 fix (drop `protected` on
   a per-part open, report WHOLE for not-protected blocks, mask the full beside range), then a matched-draws
   timing A/B with the picture gate. Payoff: the 64 KiB unchanged re-read category and the tell path for
   every later mechanism. This is the cheapest high-information research slot of the three.
3. **D3, DSTORAGE eligibility (D).** Smallest experiment: the narrowed S0 count (C6 + C3a/b + C4) on a
   streaming route with the four co-switches pinned, classification after `drop(lanes)`, all-kinds census
   query, own detile timer. Payoff: a new hardware capability and the CPU decode/detile/staging categories;
   the count is cheap and has never been run, and the parking estimate does not cover it.

If D4 (faithful origin) stalls, it takes the third slot ahead of D3: it is the only item whose payoff is a
removed constraint on the zero-copy direction itself.

## 11. Open items that are NOT parked directions (so they are not mis-filed)

- **COPYBACK-COUNT (eb03fef6e) DO NOT RUN AS BUILT** (17:45 review): an ON-only self-deadlock
  (cbcount_whole blocks on `self.copied` at shadow.rs:8830 while `copy_stale` holds it across `take_all`,
  :8299-8311/:8338, same thread), plus blocking DBG reads on the submit path and a vacuous C1(a). OFF is
  byte-identical and ~zero cost; the deadlock is ON only. Smallest fix named (thread-local taken snapshot,
  try_read, an update()-path test). This is a build defect in the count that D1 needs, not a research
  direction to classify.
- **PORT1 Stage C (zero-copy per-chunk hold)** was refused by refute 2 and 3 (BUILD THE COUNT ONLY), then
  refute 4 (05:4x) ruled BUILD THE COUNT WITH CHANGES with the road reader path non-vacuous; rev5 answers
  refute 4. It is IN PROGRESS, not parked. Its live arm is production admission, not the experimental
  branch the directive now allows.
- **ROAD A1 load stall** (09:4x) is an open blocker reported as open: six launches stay at the title menu,
  isolation exhausted, remaining candidates U_Lim (GPU/driver state after about ten launches and abrupt
  stops, or a leaked system resource); a reboot would settle it and MAX cannot reboot the user PC. Not a
  mechanism verdict.
- **TEXGEN plant arm stopped at start** (16:3x) is a vacuous-control defect (P1-B in item E), not a parking
  of the direction.
- **MEM-REDUCE (15:0x)** is a research inventory with levers, not a parking; its zero-copy note ("ZERO COPY
  lowers RAM only where it deletes windows or CPU sides") is a current-architecture statement about RAM,
  not a verdict on the copy direction, and should not be used as one.

## 12. What was not checked, and the honesty labels

- No cargo, no game, no commit, no exe. No code re-read in the worktrees: every file:line above is quoted
  from the source note that read it (each note states its own head: build-count-batch 684102ee1,
  build-texcam 604a25b00, build-cbcount eb03fef6e, build-substrate-wire c651a290e). A line could have moved
  since; a builder must re-verify at its own head.
- No graphify explain/query and no Exa call in this session (the brief allows shell and file tools only, and
  the questions here are a synthesis of notes that already record their graph, kit and Exa use; Exa MCP is
  down per AGENTS.md). The kit was not re-opened; contract ids are quoted from the source notes and from
  docs/contracts, kit 10.0.26100.9661.
- No measurement was made. Every ms above is the source note's MEASURED or DERIVED/GUESS label as quoted;
  none is a new frame-ms claim.
- The ranking is a judgement on the directive's criteria, not a measurement. D1 and D4 both have high payoff
  for different reasons (D1 category elimination, D4 constraint removal); D4 is already resourced, which is
  why it is not in the allocated top 3.
- Every class above is I_Lim (2/4) or U_Lim (3). Nothing here is H_Lim; no item is declared hardware-
  impossible, and no parked design is declared dead as a direction.
## MEASURED NEGATIVE RESULTS 2026-12-06 (MAX; exe 77e94c73a / 641e4078a, shop spot, follow camera, late submission unless said)
Read this before proposing fine-grained dirty tracking, a second-copy removal, or "turn the whole architecture on". Each row is a cost verdict under the
current implementation (reason 4, unfavourable economics = I_Lim), NOT a statement that the objective is wrong.

### ARCH-2 as IMPLEMENTED (4 KiB guard parts + BATCH + VERFAST + COPYFAST): about +5 ms/frame NET LOSS. This IMPLEMENTATION is parked for cost.
User, 12-06: "park the implementation, not the concept". The concept (refresh only what the title really changed, at a granularity finer than a whole
copy) stays OPEN. What is parked is this way of doing it: per-4-KiB protection faults + a version check on every lookup + part-by-part copies.
- Runs (same exe 36279595, same switch file fa-all-3, observers off: ARCH2_CANARY=0, TWIN_CANARY=0, L0_PROMPT_CANARY=0, PREP_SPLIT=0):
  archlate 074657 (ARCH-2 on): medians 35.6 / 36.2 ms, copies 15.1 ms for 26.5 MB, prep 27.3 ms @ 6247 draws.
  archlate-noarch2 075255 (every ARCH2_* removed): medians 30.75 / 31.2 ms, copies 9.1 ms for 38.7 MB, prep 21.8 ms @ 6111 draws.
- What it buys: ~12 MB/frame less copied (642.8 MB/s "no longer copied"). What that is worth: a straight copy runs ~4 MB/ms here, so ~3 ms at most.
- What it costs per frame (counts MEASURED in 074657; ms per item NOT split, GUESS): ~33,400 verfast version checks, ~400 blocks copied by part (~800 part
  copies) instead of whole, 69 batched snapshots over ~150 blocks, ~150 write faults (4116/s) each = exception + protection change, ~115 re-arms.
  Copy time went UP 6 ms while bytes went DOWN 12 MB.
- THE LESSON (do not rediscover the same implementation): THIS strategy (fault per 4 KiB part, check per lookup, copy per part) costs more than the bytes
  it saves, because the bytes are cheap (sequential memcpy ~4 MB/ms) and its bookkeeping is paid per item on the hot path. Any design whose saving is "copy fewer bytes of the same
  ranges" is bounded by ~8-9 ms for ALL 35-40 MB and must spend well under ~0.2 us per tracked item to win. That is the budget a new implementation of the concept has to
  meet (e.g. dirty information that is free at copy time: write-watch bits already asked, title events, ownership / final ranges, coarser parts).
- To reopen the CONCEPT with a new implementation: first one arm with PREP_SPLIT=2 to split checks vs part copies vs faults; then a design that (a) checks per 64 KiB block or coarser,
  (b) does not fault per 4 KiB part, (c) shows its per-frame item count x cost budget on paper first.
- Also seen: with synchronous submission (LATE_WAIT=0, run 074104) the same stack is 53-58 ms (15.6 ms GPU wait; that run's workload was spoiled by freecam
  flight). ARCH-2 does run under late submission (first time, no crash); its correctness there is NOT OBSERVED (canary off).

### Direct no mirror (DNM) on the FAST stack: removes 1.95 MB/frame. PARKED for FAST.
- Run fast-dnm1 073541 (exe 3ae57370, FAST + DIRECT_NO_MIRROR=1): medians 32.0 / 32.9 ms; CPU copy removed 1.95 MB/frame net; refused: 19.13 MB/frame
  "not a two-copy card copy (the mirror is what the card reads)", 4.09 MB/frame mirror diffed. Prep 20.67 ms = copies 8.09 + rest 12.57.
- THE LESSON: on FAST the cost is the FIRST copy (title -> the mapped copy the card reads), not a redundant second copy. A mechanism that removes second
  copies has nothing to remove. (On the plain COPY config DNM removed 24 MB/frame, run 190507: different copy topology.)

### ARCH-1 direct reads in the integrated recipe: carry ~0. Not a verdict on ARCH-1, a verdict on the recipe.
- UMAPOS_RO_ONLY=1 admits only read-only-classed memory: 0.375 MiB/frame (12-05 runs), 0.066 (074104). Without it: 9.5-10.4 MiB/frame (12-04) at +14.9 ms
  of lease protection. Under LATE submission: direct_MiB/frame 0.000, gpu_reads_issued 0 (074657, 075255). Open work: ARCH1-LEASE-COST-1.

### Net of the day
FAST (twin + alias + LAND_CHANGED + late 256, UNIFIED_BACK=1) is still the fastest config: ~30.3 ms @ 5.7-6.0k draws (064336). The architecture stack minus
ARCH-2 equals it (30.75). Nothing measured beat it.

### CORRECTION 2026-12-06 ~14:5x (ARCH2-V2-1 stage A; user: "enough to invalidate a clean attribution")
The "+5 ms net loss" of ARCH-2 above (runs 074657 ON vs 075255 OFF, exe 77e94c73a) is CONFOUNDED and NOT ESTABLISHED: that exe
timed the preparing stages in every frame, and the ON arm made ~26.2k clock reads per frame against ~8.3k in the OFF arm (3.16x).
How much of the 5 ms is instrumentation is unknown. The per-item ARCH-2 costs listed above rest on the same runs: GUESS.
What stands: the two frame-time medians as measured, and that the "copies" figures are one clock (host::PREPARING[0]).
Decides it: the controlled A/B on one exe at the pinned pose (ON/OFF without instrumentation; ON/OFF with VICTORY_COST_COUNT=1;
COST_COUNT on/off as the observer's own overhead): `tools-ab\make_arch2_ab.py`, results on the WORKBOARD. The ARCH-2 redesign
(stage B) and any re-parking wait for it.

### ARCH-3 backing rotation, first implementation: PARKED FOR COST 2026-12-06 (ARCH3-1; concept open)
Standalone bench `apps/arch3-bench` (max/arch3 bd0c8bd84), one run, busy machine (MEASURED, noisy): rotating a 4 KiB-paged section
view under a fixed address costs 11-16 us per rotation per view plus a soft fault per page at first touch (~0.6 us/page,
~150 us/MiB; PrefetchVirtualMemory does not remove it): 64 KiB 21 us, 1 MiB 162 us, 16 MiB 3.3 ms against a plain copy of
0.5 us / 14 us / 0.4-0.6 ms. Card side WORKS: a buffer placed in a heap opened once per backing keeps its version for a list
executed after the address was rotated and rewritten, at zero cost per submission; UpdateTileMappings into imported heaps removes
the device. Contract: the console's Map has no discard / no-overwrite flag (KIT), so a discard boundary must come from ARCH-4.
Break-even: rotation beats a WHOLE-buffer copy only for buffers >= ~512 KiB, one view, < ~15 % of pages touched, true discard
known ahead; never against a copy that knows the written extent; never when found reactively.
Reopen lever (U_Lim, being measured as stage 2b): remove the per-page fault (large-page sections, AWE physical pages, a
round-robin pool of already-touched backings, all backings permanently mapped). Details and the pasteable route row:
`notes\current\ARCH3-1.md`.

### ARCH-2 controlled A/B 2026-12-06 (MEASURED; replaces "confounded, not established")
One exe (integration 5806fb068, sha 2492b7ad), pinned fly pose, late submission, 4 launches x 2 phases of 60 s; runs 092141 / 092842 / 093656 / 094335.
| arm | phase medians ms |
|---|---|
| ARCH-2 off, no counter | 33.05 / 33.0 |
| ARCH-2 on, no counter | 36.45 (4 samples, user clicked the camera) / 38.8 |
| ARCH-2 on, COST_COUNT | 38.9 / 37.2 |
| ARCH-2 off, COST_COUNT | 30.6 / 30.3 |
- ARCH-2 ON is slower by 5-8 ms: ESTABLISHED for this implementation (I_Lim). Launch-to-launch noise: the two OFF launches differ by 2.6 ms.
- Counter overhead: not resolvable (on: +0.1 / -1.6 ms; off: -2.6 ms); below launch noise.
- NOT clean: `preparing split` printed prep_split=1 in every arm although VICTORY_PREP_SPLIT=0 (MOD_MENU=1, needed by the fly hook, forces it). Equal in all arms, so the difference stands; the absolute numbers carry the split's timers.
- Activity per frame (medians of the 1 s COST COUNT lines), ON vs OFF: bytes copied 53.0 vs 40.1 MB (ARCH-2 copies 13 MB MORE); copy ops 16.3k vs 15.5k; version checks 37.9k vs none; snapshots 733 vs none; updates 2167 (19.3 MB) vs 879 (30.2 MB); protection calls 375 vs 554, pages 1.2k vs 8.9k; write faults 179 vs 270; process CPU 465 vs 407 ms/frame over all threads (+58: title threads +15, wide workers +17, other named +15). Split: copies 13.9 vs 8.9 ms, all of it in `front` (+11.7 vs +6.8).
So the mechanism does save protection work and update bytes, and loses more in extra copying on the front stage plus the checks. Reopen lever: find what the extra 13 MB/frame of front copies are (snapshots: 733/frame) and remove them; then re-measure with this same four-arm set.

## ARCH-2 funding test, HELIPAD pose, 2026-12-06 (exe integration ca38679d9; one gate; 2x60 s each; no counters; PREP_SPLIT_MENU=0)
| arm | phase 1 median | phase 2 median | us/draw |
|---|---|---|---|
| plain FAST (fasthelipad; the reference) | 30.5 ms | 30.2 ms | 5.86-5.93 |
| ARCH reproduction profile, ARCH-2 OFF (arch2offplain) | 33.1 ms | 32.4 ms | 6.28-6.39 |
| same, ARCH-2 ON (4 KiB parts, batch, verfast, copyfast) + VICTORY_ARCH2_EPOCH_AFTER=2 (arch2epoch2plain) | 36.05 ms | 36.1 ms | 7.07-7.30 |
VERDICT (user's funding rule, CONDUCTOR.md): hurdle 1 (beat its own stack with ARCH-2 off by > 2.6 ms) FAILED: ON is 3.0-3.7 ms SLOWER
than OFF, beyond the launch noise, with the deferred whole-block reads in (which did remove ~91% of those reads and ~20 MB/frame of copies
in the counter run 110853: the bytes were not the cost). Hurdle 2 (a route to beating FAST): the stack itself is 2-3 ms slower than FAST
with ARCH-2 off, and 5.6-5.9 ms slower with it on. PARKED: this IMPLEMENTATION of ARCH-2 (per-part tracking with shared per-part state),
class I_Lim (cost: bookkeeping exceeds the copies it saves; +3 ms). The concept (economical dirty tracking) is not parked: reopen budget =
a design whose tracking cost per frame is measured below the copies it removes BEFORE any tuning (well under 0.2 us per tracked item,
PROJECT.md), most plausibly on top of the shared physical-backing record (PHYS-RECORD-1) rather than per-view parts. No agent time on its
remaining levers (helper-lock contention, per-part version checks, granularity) until then.

## SHADER-XLATE-1 legacy-multiply lowering: HELD (12-06, I_Lim: priority and one cold shader cache)
Measured: static counts only (v_mul_legacy_f32 50% of host ALU in 24 hot programs; cheaper exact lowering -26.7% host ALU; patch `notes\current\SHADER-XLATE-1.legacy-mul.patch`, branch max/shader-xlate 68716466f). Card ms never measured (GUESS 0.2-0.5 ms). Held because the helipad frame is bound by the submitting thread (card busy 19.1 of 33.4 ms), so card savings do not reach the frame, and a merge changes the shader-cache key. Reopen: card idle under ~3 ms a frame, or any other cache-key bump. Test then: VICTORY_LEGACY_MUL_FAST off/on with CARD_TIMES=1 at the helipad; park if the named programs' sum moves < 0.1 ms. The concept (cheaper exact translation) is not parked.

## DESC_BY_CONTENT=1 (content-keyed store of made descriptors): PARKED FOR COST (12-06, I_Lim; concept open)
Implementation: max/desc-dedup 2363d68f4 (in integration 7d817252e; VICTORY_DESC_BY_CONTENT=0|count|1, default 0). Measured with =count, run 20261206-142523, downtown pose, PREP_SPLIT=1: 4020 records a frame (unaccounted 0); texture views already served from the existing store 212.9 of 212.9 offered; null views made 2013; summed thread time in the making jobs 17.82 ms = lock 0.65 + making (the driver calls a content store could replace) 0.37 + bookkeeping 16.80. The store can remove at most ~0.3-0.4 ms of summed thread time, nothing on the frame. Parked: this implementation (replace descriptor creation by a copy from a content-keyed store). Not parked: descriptor deduplication as a goal. The measured prize is the 16.8 ms of bookkeeping around each record (4.2 us a record; wall bound on the submitting thread = heaps_wait 2.75 ms): DESC-BOOK-1 works on it. Reopen =1 if a pose or driver shows making above 2 ms summed, or a view hit rate under 100 % (one =count run answers it).

## TWIN_HOME=title (whole graphics heap read in place): PARKED FOR COST, 2026-12-06 16:40
MEASURED (run 20261206-163348, exe f07c947d4, FAST + TWIN_HOME=title + TREE_CULL_WIDE=1, pose-shop, frame lines before the window, one launch): 68.9-75.0 ms/frame vs 29.2-31.0 ms for fastref (run 162856); engaged 21.0/21.0 syncs left out in place, unaccounted 0; preparing 16.8-21.3 vs 19.2-21.3 ms. Class: I_Lim (one route for the whole 185 MB heap) + U_Lim (which ranges cost the GPU time; TREE_CULL_WIDE was on too: its share is unmeasured, earlier runs showed no such cost). NOT H_Lim. Reopen: per-range placement (CONDUCTOR.md "Hybrid placement", task HYBRID-PLACE-1); budget one count run + one prototype arm.
