# RING-ROUTE-REFUTE-B-1: independent refute of the direct-read ring route (OP-9)

Lens (b): cost, evidence, and whether the tests can fail. Independent refuter, not the author.
Documents only: no code, no cargo, no game, no network, no worktree edits. Design under attack:
W\RING-ROUTE-DESIGN-1.md (OP-9), 2026-12-02. Read also: CONDUCTOR.md, PROJECT.md,
RING-ROUTE-REFERENCE-1.md, ZEROCOPY-COMPARE-1.md (including its correction), HOW-WE-MEASURE.md,
the WORKBOARD tail, and the code baseline build-l5-pb14 (HEAD 8c2ad1e, the PB-14 L5 commit;
the brief's 9207eb3 is its base, and the PB-14 commit moves only the L0 span predicate, so the
cited lines below are unaffected). Every code claim below was re-read in that tree.

Labels: CODE (read in build-l5-pb14), MEASURED (a named run in the project or the reference),
THEIRS (the reference package), GUESS. Every limit is H_Lim / I_Lim / U_Lim. No em dashes.
No personal handles. No local user paths. No kit text.

## Verdict: BUILD THE COUNT ONLY

S1 is worth building as a census, with the corrections below. S2 and S3 cannot be built as
written. Two P0s break the stage plan, not the idea: P0-1 (the ring-only substitution is inert
through the existing placed serve, and the conditional pieces 3/4 cannot keep the old guarded
shape inside a substituted registered buffer), P0-2 (the live arm's correctness gate has no
detector that can observe the hazard it names). Both are I_Lim, fixable in text and code. Nothing
here is H_Lim, and nothing below says the route is impossible.

The route's core is sound and the design is unusually honest about its knowns (PB-6 by
construction, PB-13 floor, error 87, below 2^37, host memory not card memory, no double count of
the unified_back=1 subsumed part). The problems are that the first live stage does not compose
with the shadow lookup as it exists, and that the one gate that keeps the live read correct has
only a blind witness.

## P0 findings

### P0-1 (I_Lim): the smallest live unit is the registered buffer, not the ring, and pieces 3/4 cannot stay on the old shape inside it

Concrete sequence:
1. S2 replaces the ring's placeholder sub-range, pool+0xb00000 to pool+0x2600000, with one
   committed host region and opens one heap (design step 1b and S2).
2. A draw binds the registered 0xae00000 buffer. shadow.rs lookup_with (CODE shadow.rs:10505)
   resolves the buffer key and then calls `placed_for(key.0, len)` with key.0 = pool+0xb00000
   and `len = entry.end - key.0 = 0xae00000` (CODE shadow.rs:10535-10548).
3. placed_for (CODE placeonion.rs:386-409) returns None: `start + len` = pool+0xb900000 is
   greater than `placement.end()` = pool+0x2600000 (CODE placeonion.rs:405).
4. The buffer falls through to the copy path (placegarlic, inplace::place_for, cards, then the
   normal Shadow). The ring bytes are copied as today. No live read, no asking removed, no
   guards removed. The S2 arm is inert, and the judgement plan's "asks served > 0" line reads 0.
5. The design's step 6 ("the registered 0xae00000 buffer at pool+0xb00000 resolves at bias
   0xb00000") is true only for a placement that covers the whole registered range. That is the
   whole-block substitution, not S2's ring-only substitution.
6. The registered range is exactly ring + piece 3 + piece 4: 0x1b00000 + 0x2f00000 + 0x6400000
   = 0xae00000. So the existing placed serve can only serve live a region that covers the whole
   registered buffer.
7. The design's fallback for pieces 3/4 ("REFUSED: they stay guarded, copy route") is impossible
   inside a substituted registered buffer. If the whole registered range is substituted, the
   split, commit, map and protect no-ops apply to it, so no views and no 4 KB guards exist for
   pieces 3/4. If only some sub-ranges are substituted, the buffer key spans several allocations
   and placed_for fails again (step 3). The "hybrid poolfill" is a new card-copy route with its
   own refresh (asking) and landing; a landing would write into the host region, which is the
   title's memory, so the put-back hazard returns over a larger range. It is not the old shape
   and the design does not price it.

Smallest fix: make the substitution unit the registered buffer's range
[pool+0xb00000, pool+0xb900000) as one host region (or the whole 0xb900000 reservation), and
move the pieces 3/4 bus-cost decision to before S2: it is the S2 admission, not an S3 refinement.
Update step 1b, S2, 0b/0c and step 6 together. The alternative is a new per-range placed serve
(a lookup keyed by the run's range, not the buffer key) with its own tests: a run inside the
substituted range is served live, a run crossing the range still copies, and the cached shadow
is never reused for a range it does not cover. That is new integration the design must name.

### P0-2 (I_Lim for the counter, U_Lim for the witness): the correctness gate cannot observe the hazard it names

Concrete sequence:
1. A title writer rewrites a chunk it still holds. This is the reference's residual class:
   taken-chunk users and the kinds' in-place rewrites (RING-ROUTE-REFERENCE-1 section 5, item 5;
   MEASURED as the mirror's stale skinned meshes in that package, rhyb1).
2. Our ring book raises `epoch_violations` only in `chunk_taken` and `chunk_given_back` (CODE
   ringbook.rs:105-106, 299-318, 355-362). A write told for a held chunk sets the chunk's reader
   to the current submission (CODE ringbook.rs:487-500, 580-600) and never compares it with the
   previous reader's finished count. The counter stays 0.
3. The design's MC6 uses a card canary that compares an earlier destination with later bytes
   (design MC6). The live route has no destination: the card reads the source. The only canary
   in our tree, the L0 prompt canary, samples the source at record time and compares a
   destination after the fence (CODE shadow.rs:1075-1088, 8389). It tests the copy route, not
   the live route, and it stalls the submitting thread, so it cannot run in the measured arm.
4. So "CONFIRMED hazardous reuse = 0 with coverage" can be true while the hazard occurs. The
   live arm passes its own gate without a witness. The design's phrase "canary FAIL while the
   book reports 0 = coverage gap" names the right shape but not a canary that exists for this
   route.

Smallest fix: make the book's own counter the primary detector and give it an injected
positive: a take or a give-back before the reading submission's finished count must raise
`epoch_violations` (CODE ringbook.rs:715 already has such a unit test, use it as the model). Add
a write-before-fence counter: for every told write span, if the chunk's current reader is still
unfinished and the span overlaps the chunk, count it; this is the in-place-rewrite hole in step
2. Add a GPU-side witness for the live arm: a diagnostic shader that reads a small known part of
each chunk at execution into a readback buffer, compared by the CPU with the bytes the title
wrote before submit. Run it in a separate canary arm, never the measured arm. The gate then
reads "epoch_violations = 0 AND write_before_fence = 0 AND the canary arm clean", each with its
own injected control.

## P1 findings

### P1-1 (I_Lim): no pre-registered effect size, and the quoted asking figure is not ours

The design gives no ms prediction per stage. It quotes THEIRS at ~4.5 ms/frame of asking and
our pool asking share as unmeasured. Our own asking measurements are smaller: the write-watch
asking was measured at 2.0 to 2.2 ms median of the 4.1 to 4.8 ms the submitting thread waits
WORKBOARD 13:0x, and the asking batch later came out within noise or -0.5 ms at best
(WORKBOARD 15:32). If the pool's share of that is under ~1 ms, the one shop A/B cannot resolve
it against the ~1.2 ms noise floor. Fix: state a bar before S2, for example "the pool's asking
plus guard plus compare share measured by S1 must exceed 1.5 ms before S2 is worth a run", and
quote our own asking numbers next to THEIRS.

### P1-2 (I_Lim): the judgement plan confounds the route with the substrate

The plan says to move the substrate rig's all-on my-settings.txt aside "for the OFF arm"
(design section 9, from the MAX-MORNING trap). If the ON arm keeps that file and the OFF arm
does not, the arms differ by the whole substrate (L0, UNIFIED_BACK, and the rest), not by
VICTORY_RING_SUB. Fix: move the file aside for BOTH arms and set the same substrate switches
explicitly in both, so the only difference is VICTORY_RING_SUB. Check env.txt of every arm.
Measure the hook cost separately (hooks off vs on), and keep the diagnostic switches
(BOOK, PACE_COUNT, POOL_COUNT, PLACEMENT_BOOK) identical in both arms.

### P1-3 (I_Lim): several counters are blind zeros

The plan reads "guard faults in the pool = 0", "asking ms for the pool = 0", "alias/unmap/remap
= 0", "missed = 0", "ladder = 0". Each is also 0 if the instrument was never reached. Fix: add
an instrument-live matrix. Every zero counter needs a positive at the same spot: the OFF arm
shows the same counter above 0 (guard faults, asking ms, put-back under UNIFIED_BACK=0), or a
calls-seen counter above 0 (maps, splits, protects, alias checks, book takes, submissions
observed). A zero without one proves nothing.

### P1-4 (I_Lim): the shop spot is CPU-bound; the route's cost is card-side

The route adds card time (the live ring costs the card 20 to 25 ms a frame in THEIRS versus 15
with copies, and cached pages cost 1.7x per draw, THEIRS rhost5/8/9). The shop A/B at matched
draws is a CPU-side verdict. If the card time rises, a shop win can become a loss in a
card-bound scene. Fix: add a card-bound or heavy arm at the same draws (the heavy spot), or
state plainly that the shop verdict is CPU-side only and the route is not shippable on it alone.

### P1-5 (U_Lim, I_Lim fix): the pieces 3/4 bus cost cannot be measured by the named census

S1 says the read/write census decides whether pieces 3/4 can be served live. The named
machinery cannot see the traffic that matters. readcensus.rs counts our own CPU reads of title
memory (CODE readcensus.rs:3-16). The guard faults count the title's CPU writes. PB-13 says GPU
DMA and shader writes bypass the CPU dirty bit and are invisible to both. So a "many-times"
shader access to piece 3 or piece 4 is exactly what neither counter can see. The design also
gives no threshold: "many-times" is left to judgement. Fix: default pieces 3/4 to REFUSED for
live serve, and name the GPU-side probe that would reopen them: a diagnostic compute pass that
counts accesses, or a card-meter A/B of one live piece against a copied piece. State a numeric
threshold, for example the piece's live access must cost the card less than X ms a frame at the
measured cost per access, else refuse. Until that number exists, S2 cannot admit them, so with
P0-1 the first live stage cannot be the ring alone.

### P1-6 (I_Lim): MC11, MC12 and MC13 are partly about a ledger this design does not own, and MC11 contradicts S3

MC11 requires a per-region fallback. S3's whole-block substitution is one region and the design
itself says it has no per-piece fallback within it (step 1b). So at the end-state a detected
hazard on one piece can only fall back the whole block, which is the global fallback MC11
forbids. MC12 and MC13 are claims about the learning ledger (a book-only graduation of a
GPU-written region is refused; a book demanded for a region the substitution graduates is
refused). The ledger is a parallel agent's design. Fix: state the fallback granularity per
stage (per piece while pieces are separate, whole block at S3), and either accept whole-block
fallback at S3 with the ledger marking the whole region, or keep per-piece regions forever.
For MC12/MC13, name the exact ledger gate assertions this route needs (for example, a graduate
call refuses `by=Book` when `gpu_written(region)`, and refuses `by=Substitution` when
`gpu_ro(region)` is false) and co-own those must-fail tests with the ledger's design.

### P1-7 (U_Lim): the ladder presumes the answer it is supposed to establish

The design says "which fence or frame token authorizes reuse of a given chunk is U_Lim until
shown. The book plus ladder pin it." The ladder rungs are defined against the consuming fence,
so the ladder cannot be built before the consuming fence is identified. Fix: name the
identification procedure. For every give-back, record the latest done signal delivered before
it and the earliest delivered after it; if one signal always separates give-back from reuse
with no others intervening, that signal is the candidate. Validate it with the injected early
done control. If the procedure cannot separate the candidates, the honest disposition is the
run-ahead hold or the count-only live arm refused, not "the book pins it".

### P1-8 (I_Lim): S2's epoch gate needs a road run, not just S1

The quilt is a road phenomenon; the design says so and makes the road picture check mandatory.
But S1 as scoped is a shop/spine census, and S2 is gated on the ladder being honest. Fix: put a
road count run (the ladder plus run-ahead, recorder on, live arm off) into the S1 output or the
S2 gate, and say so in the stage plan. A shop-only ladder cannot clear S2.

### P1-9 (evidence error): the 99.9% bar is a withdrawn figure

The design uses "the reference line covers ~99.9% of guard faults" and "the reference's ~99.9%
is the bar" (design section 4 and K4). RING-ROUTE-REFERENCE-1 section 11 and
ZEROCOPY-COMPARE-1's correction withdraw that number: it is not in the reference package. The
package's own measured numbers are misses of 4.8 to 6.6 percent in booked memory at best
(rclass2) and about 8 percent at lag 6 (rab2). The same applies to the "~60% of the rest of the
buffer" figure, which is our note's summary, not a package measurement. Fix: set the bar from
the package's measured misses (or from our own target) and label the 60% figure as our summary.
As written the design sets a bar the reference never reached and does not say how S1 reaches it.

### P1-10 (GUESS in THEIRS clothing): MC9 tests the property, not the 1.7x cost

MC9 checks one cache attribute and no section view. A test can pass while the card pays the
1.7x per-draw cost. The 1.7x is THEIRS on their card. Fix: either restate MC9 as a property
check and move the cost to the judgement plan (a card-meter A/B of the cached region against a
WC region on our card), or name the measurement that makes the cached choice a verdict rather
than an assumption.

## P2 findings

- P2-1: the header prize 35 to 25 ms is THEIRS at the beach, and their 10 ms included pieces
  3/4 served live unbooked and unproven (the design says so in 0b). Restate the prize in the
  header as "THEIRS 10 ms, ours bounded by S1's measured pool share", so the number cannot be
  read as ours.
- P2-2: MC1 and MC4's positive half ("the card reads the title's bytes live byte-exact at
  bias") needs an end-to-end live-read canary: the title writes a known pattern, a shader reads
  it and writes it to a readback buffer, the CPU compares. The existing card canary is a copy
  canary (CODE inplace.rs:2207, 2396) and does not test the live read.
- P2-3: MC5's controls prove the host refuses a real split/protect under the heap. They do not
  prove our no-op was reached. Add a calls-seen counter and a wrong-export control (the title
  calls VirtualProtect; our export must be the one that answers).
- P2-4: the gate's caller RVA helper is not pinned (site_rva versus region::caller_rva), and
  step 1 inserts before address_range while make needs the highest address. Name the helper,
  its stack-walk cost, and the order.
- P2-5: teardown and leak: the pool lives for the process, 185 MB held to exit, and the design
  does not say what a plain title release at exit does. State it (no-op plus count, region held)
  and the exit cost.
- P2-6: the integration of placepool.rs (build-ringbook, 182f46ffe) and VICTORY_GPU_RO_LEAVES
  (max/substrate-wire, 32b6f0f8f) is named but not scheduled. Say which is brought over and
  which is relied on. If the placed serve covers the range, GPU_RO_LEAVES is moot there; if any
  piece still lands, the merge is required. Name the branch and the conflict risk.

## Per-control table (MC1 to MC13)

| MC | Can it fail? (the false case) | Positive control | Blind? | Smallest fix |
|---|---|---|---|---|
| MC1 | Yes, a forced-high allocation is refused by the address requirement. The card-side half (by-address read above 2^37 reads zeros) is THEIRS only; our must-fail for it is not named. | A below-2^37 region opens and the card reads it live (needs P2-2). | No for the bound; the card half is U_Lim. | Name a local by-address shader probe or label the card half THEIRS/U_Lim. |
| MC2 | Yes in S1, with guards on: neuter a hook and the guard-fault cross-check fails. No independent detector in S2/S3 (P0-2). | A synthetic premature reuse on each path must be reported; a real title write through each hooked path must be reported. | Yes in S2/S3: the book checks itself. | P0-2 detector; name the injection (synthetic event, not a guest write). |
| MC3 | Yes: remove the gate and the off path changes. | The ON arm shows the substitution and counters; the OFF arm shows none. | No. | Keep the placeonion off-test pattern. |
| MC4 | Yes for a two-allocation span, but that is a different case. The registered-buffer lookup (P0-1) is the case that would catch the design and is not tested. | private_whole passes; the card reads the region live at bias (needs P2-2). | The predicate no; the end-to-end claim yes. | Add a placed_for test with start+len <= end for the registered buffer, and the live-read canary. |
| MC5 | Yes, a real host call under the heap fails with 87, but that proves the host refuses, not that our no-op was reached. | The no-op call counter is above 0 and the guest sees success. | Yes if phrased as "0 host calls": blind when the export is never reached. | Add calls-seen and a wrong-export control. |
| MC6 | As written, no: it tests a destination the live route does not have. The epoch counter can fail on take/give-back, not on in-place rewrites. | An injected early done plus take/give-back raises epoch_violations; the canary arm. | Yes for in-place rewrites and for chunks the book never took. | P0-2. |
| MC7 | Yes, but only with UNIFIED_BACK=0. With unified_back=1 the put-back is already absent, so a 0 proves nothing. | The switch-off / UB=0 arm shows the put-back; a non-RO piece still lands a shader write. | Yes on the default arm. | Specify the arm. |
| MC8 | Yes, a content-bearing map loses bytes; the detector is a byte compare. | A fresh zero map no-ops safely; the maps-seen count is above 0. | A 0 content count is blind if no map was seen. | Add the maps-seen counter. |
| MC9 | Only the property (one attribute). A test passes while the card cost is 1.7x. | One attribute; the card meter against a WC region (not run). | Yes, to the cost. | Name the card-meter A/B or restate as a property check (P1-10). |
| MC10 | Yes, an injected alias refuses. | No second home resolves; the alias count is above 0 on the injection. | No. | Name the injection. |
| MC11 | Yes, a global fallback re-guards the pool. But S3's whole block has no per-region fallback, so MC11 and S3 contradict. | A refusal on one piece leaves the other pieces substituted. | Untestable in the whole-block path. | State the granularity per stage (P1-6). |
| MC12 | The must-fail is a ledger behavior this route does not own. The route's PB-15 gate is bypassed by the placed serve, so the test is not defined. | A non-RO piece still lands a real shader write (MC7 positive). | The ledger half. | Name the ledger gate assertion and co-own the test (P1-6). |
| MC13 | The guards-left-armed half is testable; the book-demanded half is a ledger behavior. | The substituted ring has no guards and no book entry. | The ledger half. | Same as MC12. |

## Is S1 actually count-only?

Mostly yes, with two exceptions that must be written into the scope.
- The counters themselves (reservation shape and site, split offsets and protects, map, remap,
  unmap and alias rates, protect, release and decommit calls, the pool's share of guard faults,
  asking ms, compare ms and copy MB, our CPU reads by kind, writer coverage, run-ahead) can be
  produced by observation. The read census and the guard faults change page protections or take
  a fault, but nothing the title can meet changes. The gate at the top of XMemVirtualAlloc is a
  diagnostic behind VICTORY_RING_SUB_COUNT; with it unset the path is byte-identical.
- Exception 1: the per-path positive controls (MC2) must be synthetic events fed to the book,
  or a separate canary arm. A live injected write into the guest's ring is a behaviour change
  and must not run in the count arm.
- Exception 2: the pieces 3/4 bus-cost decision (P1-5) is not producible by the named census.
  S1 can count what it can see, but the disposition of pieces 3/4 must default to REFUSED until
  a GPU-side probe exists. Saying S1 "decides" them overstates the stage.
- The ledger region ids (the Piece record) and the writer map are exports, not behaviour. Fine.
- S1 cannot produce the road epoch (P1-8) and cannot establish RelevantDone (P1-7). Those are
  S2 gates, not S1 outputs, and the stage plan should say so.

## The honest bound versus the prize

The bound (descriptor translation about 14.4 us/draw, non-copy about 12.5 ms, other blocks'
copies and asking about 10.5 ms) is consistent with "not idle". It is not consistent with a
10 ms prize on our line unless the pool's own share is about 10 ms, and the design does not
show that. Our measured asking is about 2 ms, and the pool's share of it is unmeasured. The
design's "do not promise 10 ms at shop" is right; the header number and the 4.5 ms asking quote
still pull the reader the other way. Keep the bound, restate the prize (P2-1), and put the bar
in ms before S2 (P1-1).

## What I tried and could not break

- Off by default: every new path is behind `placering::wanted` or `placering::holds`, which read
  the switch once. With VICTORY_RING_SUB unset the placeholder, split, commit, map, protect,
  asking, L0 and placed_for paths are untouched. MC3 is sound; I could not find a leak.
- The H_Lim register: PB-6 (one allocation), PB-13 (GPU writes bypass the dirty bit), error 87
  under a standing heap, the 40 MB/s CPU read of card memory, and the 2^37 directory reach are
  all correctly labelled and handled. I could not turn any of them into an overclaim.
- The arithmetic: ring + piece 3 + piece 4 = 0xae00000, the registered buffer starts at
  pool+0xb00000, and the whole-block placement ends exactly at the registered buffer's end, so
  placed_for(start+len <= end) holds. The design's bias 0xb00000 is right for the whole block.
- Put-back removal by construction: Shadow::placed has no copy, no fetch and no landing and is
  NOT_WATCHED (CODE shadow.rs:6204-6217). For a range that is actually served by the placed
  shadow, the put-back is gone, not guarded. True.
- The split no-op is necessary: the host refuses PRESERVE on a committed region under a standing
  heap (error 87), and the lowprivate coalesce no-op at xmem.rs:2712 is a precedent. True.
- No double count of the prior mode-S win: the design explicitly excludes the unified_back=1
  subsumed put-back and 7.5 MB fetch, and says the prior estimate was a double count. I looked
  for the same error here and did not find it. The asking figure is an overstatement (P1-1), not
  a double count.
- Fenced reuse: correctly labelled as a reported mechanism, U_Lim under our completion timing,
  and gated. I could not turn it into an H_Lim.
- The 0xb900000 versus 0xae00000 unknown: the gate is fail-closed and S1 resolves it. Fine.

## What I did not check

No game, no cargo, no card, no kit comparison, no reference execution. I did not measure the
bus cost, the 1.7x, the live-read canary, or the run-ahead. I read one code baseline
(build-l5-pb14 at 8c2ad1e) and the documents named above. The reference's own numbers are
THEIRS and I did not re-run them. The ledger and instruction-book designs are parallel work and
I did not review them.

## Handback

One file, this one. Verdict: BUILD THE COUNT ONLY. P0-1 and P0-2 must be answered in the design
text, each with the named failing test (P0-1: the registered-buffer placed_for test plus the
per-range serve test or the whole-buffer S2; P0-2: the injected take/give-back epoch positive,
the write-before-fence counter, and the GPU-side canary arm). P1-1 to P1-10 need text answers
before S2. After the revision, a second refute per CONDUCTOR, then MAX reads, then S1 count only
behind VICTORY_RING_SUB_COUNT. No code, no run, no push, no edits outside this file.