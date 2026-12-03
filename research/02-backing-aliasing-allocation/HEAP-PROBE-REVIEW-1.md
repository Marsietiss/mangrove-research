# HEAP-PROBE-REVIEW-1: independent review of the heap-type probe and its result (2026-12-03)

Independent reviewer. Not the author. Re-derived, did not trust the handback.

UNDER REVIEW: `build-heap-probe`, branch `max/heap-type-probe`, commit ff79d3d, base 8c2ad1e
(repo mangrove-zero-copy-audit). 3 files, +1795/-0, all test-only. Spec: HEAP-TYPE-HYPOTHESIS-1
REVISION 2. Refute: HEAP-TYPE-REFUTE-1 (BUILD WITH CHANGES, 1 P0 + 9 P1 + 7 P2, closed in text).
Builder handback: HEAP-PROBE-BUILD-1.md. Attached raw output: heap-probe-run.log.

WHAT I DID: read the full diff and the 1775-line probe; re-derived every cost parameter by hand
from the raw log; ran the probe SIX times in a scratch clone (`review-heap-scratch`, my own, the
branch untouched) through `tools/lock.py` with a shared external target (`target-heap-review`);
ran TWO mutations on the gate rule; grounded the confound in the offline D3D12 spec mirror. No
game, no push/merge/tag, no branch edit, no subagents, no background loops. C: stayed above 20 GB
(24-26 GB free); my scratch target is pruned at handback. Labels: MEASURED (my runs / the attached
log), CODE (this tree), KIT/spec (offline mirror, own words), REF/THEIRS (other rigs), GUESS.
Every limitation is H_Lim / I_Lim / U_Lim; PB-13 is the only established H_Lim. No em dashes.

## VERDICT: PASS WITH FINDINGS

The CORE conclusion is robust and reproduces across all six of my runs and the builder's:
on our 5080 there is NO imported-vs-native shader-load difference at the 2x decision margin, and
copying into VRAM beats direct host shader reads on GPU COST at every swept multiplicity >= 1.
The XCL 8-22x imported penalty is THEIRS, not ours. The gate independence holds by construction.
The diff is genuinely test-only.

But the instrument is NOT reliably re-runnable as committed, and two headline words overclaim:
- The as-committed card probe FAILED on my first re-run (meter-independence control, ring class).
- "A ~= B at every multiplicity for BOTH classes" is not established for the 174MiB class: that
  class's own measurement noise is 4.6-21.9 ms (per-class A/A spread, MEASURED my runs), 100-500x
  the ring-derived resolution the probe actually pre-registers (0.06-0.15 ms). The 174MiB A-vs-B
  comparison is UNRESOLVED, and its meter-independence control is VACUOUS (noise > the 5 ms delay).
- The handback's measured tables are not from the attached raw log (two runs mixed).

None of these overturns the placement-relevant direction. They DO mean the probe must be fixed
before it is re-used or its numbers cited as "A ~= B everywhere / all controls PASS", and the
equality claim must be qualified to "no difference at the 2x decision margin". Five P1 and eight
P2 findings below, each with the smallest fix. The result licenses GPU-cost statements ONLY; it
licenses NOTHING about the TOTAL critical path (section 4).

## 1. My own re-run record (scratch clone, through the lock)

| run | code | result |
|---|---|---|
| A | as-committed ff79d3d | 18 HT pass; card probe FAILED at heap_probe.rs:1606, ring meter-independence: "GPU ms rose with the injected CPU delay: the pair is contaminated". exit 101 |
| B-E | scratch diagnostics added | per-class A/A measured; as-built tolerance shown intermittent; 174MiB meter rise up to 23.6 ms on a 5 ms delay (class noise, not contamination) |
| F | scratch, power-aware meter check | exit 0, COMPLETE. Decomposition / CAS / gate reproduce. 174MiB classified LINEAR (residual 0.09) where the builder's run called it NONLINEAR (0.28) |

Per-class A/A spread (MEASURED, my runs B-F), the number the probe never pre-registers per class:
- ring-27MiB: 0.049, 0.058, 0.170 ms (resolution 0.15-0.51 ms). Stable. The meter control HAS
  POWER here (spread << 5 ms delay); GPU rise <= 0.04 ms while CPU rose ~5 ms. Independence shown.
- registered-174MiB: 4.60, 9.69, 21.90 ms (resolution 13.8-65.7 ms). The meter control is VACUOUS
  here (spread >= 5 ms delay): a contaminated pair could not be distinguished from noise. Individual
  m=1 best-of-3 internal spreads reached 23.8 ms; A at m=1 ranged 34-54 ms across runs (~30%).

Mutations on `live_arm_buildable` (pure tests, scratch):
- M1 `gates.all_closed() || probe.favourable` (OR-feed): BOTH gate tests FAIL. Caught. GOOD.
- M2 `gates.all_closed() && !probe.favourable` (favourable BLOCKS): BOTH gate tests PASS. NOT
  caught. The regression enforces "a favourable probe must not ADMIT", not "the probe is IGNORED
  in both directions". A future edit making favourability a negative factor evades it (P2-1).

Complete-run (F) parameters vs the attached log, same code path:
| parameter | builder log | my run F | note |
|---|---|---|---|
| ring R_host ns/byte | 0.0218 | 0.0218 | reproduces |
| 174MiB R_host ns/byte | 0.2275 | 0.2406 | varies with the noisy m=1 point |
| R_VRAM ns/byte | 0.0012 / 0.0010 | 0.0012 / 0.0012 | reproduces |
| copy slope ms/MiB | 0.01816 | 0.01812 | reproduces (~57.7 GB/s, see P2-7) |
| C_DMA intercept ms | 0.0005 | 0.0014 | NOT stable; 1 MiB anchor unprinted (P2-5) |
| ring n* bytes | 25112 | 68378 | both < 1 multiplicity; precise value not reproducible |
| 174MiB nonlinear? | TRUE (0.28) | FALSE (0.09) | noise-driven label, not robust (P2-4) |
| empirical crossover | m=1 both | m=1 both | STABLE, the trustworthy answer |
| CAS store/CAS ratio | 0.98 / 0.98 | 0.99 / 1.01 | reproduces (~1x, strided pattern) |
| gate buildable / OPEN | false / 4 | false / 4 | reproduces |

## 2. Per-claim verification

### Claim 1: A ~= B at every m, both classes; no imported-vs-native delta; XCL 8-22x is THEIRS.
PARTLY SUSTAINED, OVERCLAIMED ON THE LARGE CLASS.
- Ring class: SUSTAINED at the decision margin. Across the builder log and my runs, |A-B| relative
  is <= 1.6% (mostly < 0.5%), never near 2x. By the probe's own ABSOLUTE m=1-derived resolution,
  high-m ring deltas sometimes exceed it (my run F m=256 |A-B| 0.57 ms vs resolution 0.51; run B
  m=256 0.95 vs 0.15) because an absolute threshold derived at m=1 does not scale over a 256x
  sweep. The correct ring statement is "no difference at the 2x decision margin; relative <= 1.6%",
  not "equal within resolution at every m".
- 174MiB class: NOT ESTABLISHED. The per-class A/A spread is 4.6-21.9 ms (MEASURED my runs). Judged
  against its OWN resolution, A-vs-B is unresolved at m=1 and m=4 in every run, and at m=16 the
  delta swings +95.8, +24.6, -21.7, +110.7, +2.7 ms across runs (sign flips). There is no stable
  imported-vs-native effect on this class, and the probe pre-registers only the ring spread, so it
  cannot resolve one. "A ~= B" here means "unresolved, and nowhere near 2x", not "measured equal".
- The XCL 8-22x is THEIRS only: SUSTAINED. No run on our rig reproduces an imported penalty of that
  size; the imported ring read already runs near the PCIe line rate (~39-46 GB/s), leaving no room
  for a hidden 8-22x penalty. F1 fires as "heap TYPE is not a 2x lever for direct reads on our rig".
- Fairness given the confound: the A-B comparison is at DIFFERENT resource flags (section 5). It
  bounds causal attribution, not the practical conclusion. See section 5.
- The probe never wires `aa_spread_verdict` to the measured A/B pairs (CODE: it is called only in
  the pure test). So "A ~= B" is the AUTHOR'S reading of the table, not an instrument verdict. P2-2.

### Claim 2: the confound, the disabled interaction, the two 2-way fallback.
SUSTAINED, LEGITIMATE, AND SPEC-GROUNDED (stronger than the handback states).
- CODE verified: imported requires ALLOW_CROSS_ADAPTER (inplace::place sets CROSS_ADAPTER|UAV;
  smoke imported+UAV-only REFUSE 0x80070057). Native committed CUSTOM L0 WRITE_BACK + CROSS_ADAPTER
  REFUSE 0x80070057; native+UAV-only ACCEPT. `common_flags` = None, confound named, interaction
  DISABLED, two 2-way comparisons at each side's legal flags. `smoke_validate` enforces it
  (HT-SMOKE-CELLS / HT-CONFOUND-NAMED, must-fail witnesses present). This is the design's 3f
  fallback AND the user's board ruling ("backings cannot be matched -> report confounded
  comparisons, NO factorial conclusion"). Not a way to hide a variable: the variable is NAMED.
- WHY native refuses (offline spec mirror, shared-heaps.md, own words): cross-adapter shared
  heaps/resources are supported only in system memory, on DEFAULT or CUSTOM L0 heaps with
  WRITE-COMBINE CPU page properties. The probe's native shape is WRITE-BACK, so cross-adapter is
  refused. The imported path (OpenExistingHeapFromAddress) carries SHARED_CROSS_ADAPTER implicitly
  (flags 0x421) over WRITE_BACK underlying memory. So at CONSTANT WRITE_BACK cache policy there is
  no constant flag set. A flag-matched native arm IS possible (CUSTOM L0 WRITE_COMBINE +
  SHARED_CROSS_ADAPTER + placed CROSS_ADAPTER resource) but it would trade the cache-policy control
  for the flag control. The probe chose to hold cache policy constant (the design's "NOT confounds"
  list) and name the flag confound. Legitimate. Class I_Lim/U_Lim, NOT H_Lim.
- What the confound BOUNDS: see section 5. The handback's "native refuses cross-adapter" is
  shape-specific (one committed WRITE_BACK shape tested), not an absolute API impossibility. P2-3.

### Claim 3: R_host / R_VRAM / slope / C_DMA / n* < 1; empirical crossover m=1; copy wins everywhere; cap.
DERIVATION SUSTAINED; "EVERYWHERE" AND "NONLINEAR" NEED QUALIFYING.
- Re-derived by hand from the attached log: ring R_host = slope of A_gpu vs bytes read =
  (158.0669-0.7242)/(7247757312-28311552) ms/byte = 0.02179 ns/byte -> 0.0218. MATCHES.
  174MiB R_host via the 3-point least-squares fit = 0.22749 ns/byte -> 0.2275. MATCHES exactly.
  R_VRAM ring = (8.4782-0.0353)/7.2194e9 = 0.00117 -> 0.0012. MATCHES. Copy slope =
  (3.1609-0.4904)/(174-27) = 0.018167 ms/MiB. MATCHES. n* = C_DMA/(R_host-R_VRAM): with the
  fitted intercept ~0.00052 ms, ring n* ~ 25 KB = 0.0009 multiplicity, 174MiB ~ 2.3 KB. Both < 1.
  The arithmetic is correct.
- The empirical crossover (CODE: first swept m where C_copy+C_disp < A) is m=1 for both classes in
  EVERY run. Ring m=1: 0.4904+0.0369 = 0.5273 < 0.7242. 174MiB m=1: 3.1609+0.3028 = 3.4637 < 42.07.
  This is DIRECTLY MEASURED and does NOT depend on the intercept. It is the trustworthy answer.
- "Copy wins at every multiplicity >= 1": MEASURED at every SWEPT m (ring {1,4,16,64,256}, 174MiB
  {1,4,16}). For UNSWEPT m it is a monotonicity extrapolation (A rises ~linearly, the copy term is
  constant, C_disp rises at VRAM speed ~0.001 ns/byte vs host 0.022-0.24), safe in direction but
  still an extrapolation. The 174MiB sweep is CAPPED below m=64 (projected 2.7-3.4 s/dispatch > the
  ~2 s TDR timeout); m=64,256 were NOT measured for that class. The cap is legitimate TDR avoidance
  (CODE: linear projection from m=1, conservative). n* < 1 cannot be bracketed from below at m >= 1
  (m=0 is degenerate, no read); reporting the empirical m=1 crossover is the honest fallback the
  user asked for. So: NOT an extrapolation within the swept range; IS an extrapolation beyond the
  cap and at unswept m. The note's "reported as copy-wins-everywhere, not extrapolated" is slightly
  overconfident. P2-6. The DIRECTION is robust (A >> C by 10-15x at 174MiB m=1 even with A's noise).
- The intercept C_DMA is NOT stable (0.0005 builder vs 0.0014 mine) and its 1 MiB anchor sample is
  never printed, so it is not auditable from the log. n*'s precise value is therefore not
  reproducible (25112 vs 68378 bytes ring); only "n* < 1" is. P2-5.
- The 174MiB "NONLINEAR (residual 0.28)" label is NOT robust: my complete run classified the same
  class LINEAR (residual 0.09). The residual is dominated by the noisy m=1 point (per-class noise
  ~30% at m=1 exceeds the 20% nonlinearity threshold), so the probe cannot distinguish true
  curvature from noise on that class. The empirical crossover is reported either way (good), but
  the nonlinearity should not be presented as a measured property. P2-4.

### Claim 4: GPU-ONLY vs TOTAL (the most important reading check).
SUSTAINED THAT IT IS GPU-ONLY; THE BOTTOM LINE IS CAREFUL BUT THE PROBE'S OWN VERDICT STRING IS NOT.
- CODE: the pivot rule is TOTAL (`total_pivot` = gpu+cpu, `audit_pivot_claim` flags a GPU-only
  pivot to copy when the TOTAL favours direct). The pure test ht_pivot_total_uses_the_cpu_credit
  exercises the REF shape (A_GPU 6 > C_GPU 2, A_total 7 < C_total 10 -> Direct, GPU-only claim
  flagged). BUT neither `total_pivot` nor `audit_pivot_claim` is called on the MEASURED cells in the
  card probe. The probe's CPU terms are submission-only (un-watched cells, no asking/guard/relay),
  so it cannot supply the CPU credit. The card probe prints the GPU-only verdict "copying wins at
  every swept multiplicity >= 1" WITHOUT an in-line GPU-only qualifier (the qualifier lives in the
  REF PRIOR / limits sections elsewhere). P2-2 / P2-8.
- The handback note IS careful: "This is GPU-ONLY. The TOTAL critical-path pivot needs the count
  arm's CPU credit (the contributor's FRAME win was CPU-side, A_GPU > C_GPU but A_total < C_total)".
  So the note does not claim copying is better for the product. The RISK is a reader (or the board
  line) taking "copy wins at every m" as a placement decision. Section 4 states the licensing
  explicitly so that cannot happen.
- What the count arm MUST supply before any placement decision: (a) real-route CPU attribution per
  frame (the asking/open/snapshot/guard/relay work the direct route REMOVES = the CPU credit, and
  the open/DMA-submit/snapshot the copy route RETAINS); (b) the per-region read-multiplicity census
  (the real n, not the synthetic sweep); (c) a matched-draw TOTAL frame-ms A/B. Only then can
  total_pivot(direct, copy) be evaluated. The four correctness gates stay OPEN regardless.

### Claim 5: HT-GATE-INDEP ignores the probe BY CONSTRUCTION; synthetic favourable stays false; four OPEN.
SUSTAINED BY CONSTRUCTION, WITH A REGRESSION COVERAGE GAP.
- CODE: `live_arm_buildable(gates, _probe) = gates.all_closed()`. The probe parameter is UNUSED
  (named `_probe`). It cannot influence the result. The card probe feeds the measured outcome AND a
  synthetic favourable (A=1,B=1,C=5) and asserts both false; asserts names_open().len()==4; the
  positive control (all closed -> true) and the must-fail witness (an OR rule admits) are in the
  pure test. My run F reproduces: favourable=false, buildable=false, four OPEN. My M1 mutation
  (OR-feed) is CAUGHT (both gate tests fail). VERIFIED.
- GAP (P2-1, demonstrated by M2): a rule `all_closed() && !probe.favourable` (a favourable probe
  BLOCKS admission even when gates are closed) passes BOTH gate tests. The regression enforces
  "favourable must not ADMIT", not "the probe is IGNORED in both directions". The design says heap
  performance NEVER determines legality, in either direction. Smallest fix: add to
  ht_gate_indep_closed_gates_are_the_only_admission an assertion that closed gates + a favourable
  probe is STILL buildable. Then any probe dependence (OR or AND-NOT) is caught.
- Note: `CorrectnessGates::open()` is hardcoded in the card probe; "four OPEN" restates the project's
  design state, it is not a live read of the real gates. Fine for the regression (the RULE is what
  is tested), but the report's OPEN list is a constant, not a measurement.

### Claim 6: controls (VRAM-fastest, known-loss, canary+injection, meter-independence); CAS divergence.
THREE SUSTAINED; METER-INDEPENDENCE IS DEFECTIVE; CAS DIVERGENCE IS PATTERN-CONFOUNDED.
- VRAM-fastest: CODE assert e1 < host_min AND host_min-e1 > resolution. Can fail (a PCIe-blind
  instrument gives A/B ~= E -> assert fires). PASS every run (ring E 0.035 vs host 0.71; 174MiB
  E 0.29 vs host 42-54). SUSTAINED.
- Known-loss rising with m: CODE assert m_high>1 AND a_high > a1+resolution. Can fail. PASS every
  run (ring 0.72->158; 174MiB 42-54->676-711). SUSTAINED.
- Byte canary + injected corruption: CODE canary compares the GPU per-piece hash to an exact CPU
  matcher; assert 0 mismatches at m=1; inject a flipped byte into A, re-dispatch, assert bad>0,
  restore, assert bad==0. Demonstrated PASS every run ("caught and restored"). The pure test
  ht_canary_hash_matches_and_corruption_changes proves the matcher changes on corruption. Can fail.
  SUSTAINED. Caveat: the injection runs on A (imported) ONLY; the spec P2-4 names A/B. B's canary is
  positive-only. P2-9 (minor; same shader/matcher/read mechanism).
- Meter-independence: DEFECTIVE (P1-1). CODE passes `base.spread_ms` (the internal worst-best spread
  of ONE best-of-3 sample) as the tolerance, NOT the pre-registered A/A spread the design 3d asks
  for. That tolerance is itself noisy and can be near zero for a stable short dispatch, so the
  control fires on ordinary between-sample noise. My as-committed re-run (A) FAILED on the ring
  class. The GPU pair is NOT actually contaminated: the observed rises (ring <= 0.04 ms, 174MiB
  0.7-23.6 ms) are class noise, far below a systematic ~5 ms contamination, and the delay is
  injected between Close and ExecuteCommandLists so it is outside the GPU pair by construction.
  On the 174MiB class the control is VACUOUS regardless of tolerance (per-class spread 4.6-21.9 ms
  >= the 5 ms delay), so its PASS there is not evidence of independence. Smallest fix: pre-register
  a PER-CLASS A/A spread (design 3d: "run each cell against itself"), use it as the tolerance, and
  report the control as INCONCLUSIVE where the class spread >= the delay (or raise the delay above
  the class noise). The ring control, properly tolerated, does demonstrate independence.
- CAS sanity divergence (~2x prior -> ~1x now): SUSTAINED as a measurement, but it is NOT a
  like-for-like re-baseline. The old MAX-ZEROCOPY0 "every dword in order" arm was COALESCED
  (64 MB store 1.29 ms, ~50 GB/s, 12994 Mops/s). The probe's STORE_SHADER/CAS_SHADER write a 1 KiB
  row PER THREAD, so a warp's lanes hit addresses strided by 1024 B = scattered at the transaction
  level (64 MiB store ~59 ms, ~430 Mops/s order). The ~46x store-time difference confirms the
  pattern changed. So the ~2x->~1x divergence is dominated by the PATTERN, not "the driver/base
  changed" as the log/note say. The old coalesced ~2x is NOT invalidated; it stands for its pattern.
  DOES IT INVALIDATE ANY RECORDED CONCLUSION? NO. I checked MAX-ZEROCOPY0.md: the route decision
  "No CAS merge, use byte-masked stores" rests on the RACE correctness result (CAS loses ~1% of
  racing title bytes, 16-bit masked stores lose 0), NOT on the 2x throughput. The 2x was a
  "still fine" throughput note. Nothing recorded hinges on it. The note's UNKNOWN 5 records the
  pattern difference (good); its "old numbers are stale" wording should be "old numbers are for a
  different pattern; both stand on their own patterns". P2-10.

### Claim 7: 174MiB m=1 host read ~10x slower per byte, explained as L3 residency snooped by PCIe (GUESS).
SUSTAINED AS LABELLED; NO CONCLUSION DEPENDS ON IT.
- The note's UNKNOWN 1 labels the L3-residency explanation GUESS and states the probe does not
  control cache residency. VERIFIED. The per-byte ratio is real (ring R_host 0.0218 vs 174MiB
  0.2275-0.2406 = ~10-11x), MEASURED. The EXPLANATION (9950X3D L3 holds 27 MiB not 174 MiB, snooped
  by PCIe) is GUESS and is used in NO derivation: n*, the empirical crossover and the slopes are
  per-class measured quantities. The cost RELATIONSHIP (host >> VRAM, no 2x imported penalty) is
  unaffected by whether the explanation is right. SUSTAINED. (My runs add: the 174MiB m=1 point is
  also the NOISIEST, ~30% spread, so its exact per-byte value is soft; the m=16 point is stable and
  dominates the slope.)

### Claim 8: G-12 must-fail and the four synthetic limits ENFORCED, not just stated.
SUSTAINED.
- G-12: CODE `g12_eligible(flags, addr, len)` requires addr < 4 GiB AND len <= 4 GiB - addr for a
  32-bit request (flags & 4). Pure test ht_g12_below4g_must_fail asserts the must-fails: addr >= 4
  GiB, a span crossing 4 GiB, and 1<<37 all INELIGIBLE; a non-32-bit request not bound. The card
  probe asserts !g12_eligible(7, FOUR_GIB, 0x1000). The PRODUCTION witness
  xmem.rs::flags_seven_answers_below_4_gib asserts address_range(GRAPHICS|ADDRESS_32BIT) ==
  (0, u32::MAX) and highest < 1<<32; I verified GRAPHICS=3, ADDRESS_32BIT=4, and address_range
  returns (0, u32::MAX) for any flags&4 request (xmem.rs:126-135). ENFORCED, with a real production
  conformance witness. This witness WAS covered by check.py (it is in victory-hle, smoke group).
- Four limits: CODE `Limits::synthetic()` all false; `limits_check` rejects marking any limit
  established and scans the verdict lines for over-claim phrases (must-fail witnesses in
  ht_limits_check_rejects_overclaim). The card probe runs it on its own verdict lines. ENFORCED for
  the probe's own output. Caveat: the phrase list is narrow and the lines are the probe's own
  (self-referential); it cannot catch an over-claim in the handback NOTE. The note's compliance is a
  human review item: I checked it, and the note does NOT over-claim (it states the four limits and
  the GPU-only bound). P2-11 (nit): limits_check guards the probe's strings, not the note's.

## 3. Gate adequacy and the test-only claim

TEST-ONLY: VERIFIED. The diff is +1795/-0 across 3 files. lib.rs adds only
`#[cfg(all(test, windows))] mod heap_probe;`. xmem.rs adds one test INSIDE the existing
`#[cfg(test)] mod tests` (confirmed the cfg attribute at xmem.rs:2767). heap_probe.rs is a new
module compiled only under cfg(test); it calls existing production helpers (host::transition,
inplace::open) but adds NO production path, NO switch, NO global state shared with other tests, and
deletes nothing. The shipped (non-test) binary is unchanged by construction. No production line is
touched. The claim "all test-only, cfg(test)" holds.

CHECK.PY GATE: INCOMPLETE IN FORM, ADEQUATE IN SUBSTANCE for a test-only diff (P1-5).
- The quoted line "smoke 337/0; NO NEW FAILURES" ran ONLY the smoke group
  (cargo test -p victory-hle -p victory-loader -p victory-pe). I read tools/check-groups.json: NO
  group's `paths` match crates/victory-gpu/src/heap_probe.rs or crates/victory-gpu/src/lib.rs, so
  check.py selected NO victory-gpu group. The 18 HT tests and the 1371 existing victory-gpu lib
  tests were NOT gated by check.py. The xmem.rs G-12 witness WAS gated (victory-hle/smoke).
- The builder ran the 18 HT tests explicitly (I re-ran: 18 pass) and the card probe (which FAILS
  intermittently, P1-1). The existing victory-gpu suite regression against the base is formally
  OWED. Risk is low: the module is purely additive cfg(test) with no shared globals, so it cannot
  change an existing test's behaviour; it compiles (the card run built the lib test binary). I did
  not re-run all 1371 (known parallel-failure groups would muddy a base comparison, and the
  additive risk is nil).
- Smallest fix: add a check-groups entry "heap_probe" (paths crates/victory-gpu/src/heap_probe.rs,
  cargo -p victory-gpu --lib, filters heap_probe::) so check.py covers the probe when it changes,
  and re-run check.py WITH the base. For this test-only diff the substance is covered (HT pass, hle
  witness gated, no production path); the form gap should be closed so the quoted line is honest
  about what ran.

## 4. WHAT THE RESULT LICENSES: GPU COST versus TOTAL FRAME TIME (explicit)

LICENSES (GPU cost only, synthetic streaming patterns, our 5080, this driver/base, MEASURED):
- Direct host shader reads cost ~20-200x more per byte than VRAM reads (R_host 0.0218-0.24 vs
  R_VRAM ~0.0012 ns/byte).
- DMA-to-VRAM + VRAM shader read beats direct host shader read on GPU TIME at every SWEPT
  multiplicity >= 1, both size classes (empirical crossover m=1, stable across all runs). The copy
  is bandwidth-bound (~57.7 GB/s, near-zero fixed intercept).
- There is NO imported-vs-native heap-type difference at the 2x DECISION MARGIN for these patterns
  (ring resolved equal within ~1.6% relative; 174MiB unresolved but never near 2x). The XCL 8-22x
  imported penalty is THEIRS only. Heap TYPE is not the lever for direct reads on our rig.
- The copy ENGINE sees no imported-vs-native delta either (C_copy ~= D_copy at every m, within
  resolution), so the copy route is not heap-bound (F4 direction).

DOES NOT LICENSE (any of these would be an over-claim):
- ANY statement about the TOTAL critical path or TOTAL frame time. The probe measures GPU time
  only; its CPU terms are submission-only. The design's pivot rule is TOTAL, and the REF shape is
  A_GPU > C_GPU but A_total < C_total (the contributor's 35->25 FRAME win came from REMOVING CPU
  copy/ask/guard work, not from a GPU saving). "Copy wins on GPU cost" is exactly the shape that
  must NOT be read as "copying is better for the product". The probe alone CANNOT pivot the route.
- That the OP-9 live arm is buildable, or that any correctness gate is closed. The four gates
  (owner-registry, copy-out-fallback, PB-18-admission, no-op-semantics) stay OPEN regardless; heap
  performance selects preference among ALREADY-LEGAL architectures, never legality.
- Any game frame-ms improvement, PB-18 compliance, native address/aliasing feasibility, or workload
  representativeness (the four synthetic limits).
- A placement decision at the real per-region multiplicity: the census (the real n) is unmeasured;
  the synthetic sweep is not the workload.

THE COUNT ARM MUST SUPPLY, before any placement decision: real-route CPU attribution per frame
(the CPU credit the direct route removes + the residual the copy route retains), the per-region
read-multiplicity census, and a matched-draw TOTAL frame-ms A/B. Then total_pivot can be evaluated,
behind the four OPEN correctness gates. The probe is the MECHANISM input, not the decision.

## 5. THE CONFOUND'S BOUNDS (plain)

The A-B (and C-D) comparisons run at DIFFERENT resource flags: imported CROSS_ADAPTER|UAV, native
UAV-only. No constant flag set exists AT CONSTANT WRITE_BACK CACHE POLICY, because the offline
spec restricts cross-adapter native heaps to WRITE_COMBINE CPU page properties (section 2, claim
2). The interaction term (A-B)-(C-D) is therefore DISABLED and the factorial conclusion is NOT
drawn; two 2-way comparisons stand, each side at its own legal flags, confound NAMED. This is the
design's and the user's sanctioned fallback, not a hidden variable.

WHAT IT BOUNDS:
- The A-B delta cannot be causally attributed to heap PROVENANCE alone. Resource flags differ, and
  the flag carries a caching/coherence attribute. A flag-induced cost could in principle mask or
  mimic a heap-type effect. So "heap type is not our lever" is licensed only as "imported at its
  legal flags vs native at its legal flags shows no >= 2x delta on the ring class", NOT as a clean
  causal isolation of provenance.
- The practical conclusion (no 8-22x imported penalty on our rig) is ROBUST to the confound: the
  imported ring read already runs near the PCIe line rate (~39-46 GB/s), so there is no room for a
  hidden large imported penalty that the flag difference could be concealing.
- The confound is shape-specific (I_Lim/U_Lim, NOT H_Lim): only ONE native shape was tested
  (committed CUSTOM L0 WRITE_BACK, HEAP_FLAG_NONE). A native CUSTOM L0 WRITE_COMBINE +
  SHARED_CROSS_ADAPTER + placed CROSS_ADAPTER arm could match flags, at the cost of the cache-policy
  control (untested, U_Lim). "Native refuses cross-adapter" should be qualified to the tested shape.
- The C-D comparison (copy engine) is at the same flag confound and shows no delta, which
  strengthens "the copy route is not heap-bound" independently of the shader-load confound.

## 6. FINDINGS (severity, evidence, smallest fix)

P1-1 METER-INDEPENDENCE CONTROL MIS-WIRED, PROBE FAILS ON RE-RUN. heap_probe.rs:1606 passes
`base.spread_ms` (one sample's internal spread) as the GPU-flatness tolerance instead of the
pre-registered A/A spread (design 3d). It is noisy and can be near zero, so the control fires on
ordinary noise: my as-committed re-run FAILED on the ring class. On the 174MiB class the control is
VACUOUS (per-class spread 4.6-21.9 ms >= the 5 ms delay). The pair is NOT actually contaminated
(rises << a systematic 5 ms; delay is outside the pair by construction). FIX: pre-register a
PER-CLASS A/A spread, use it as the tolerance, and report INCONCLUSIVE where class spread >= delay
(or raise the delay above the class noise). Keep a separate "rise << delay" contamination guard.
Evidence: run A panic; runs B-F per-class spreads and rises.

P1-2 A/A PRE-REGISTRATION IS RING-ONLY; "A ~= B BOTH CLASSES" OVERCLAIMS. The probe pre-registers
the ring imported cell's spread (0.02-0.05 ms) and applies that resolution to the 174MiB class,
whose own spread is 4.6-21.9 ms (MEASURED my runs), 100-500x larger. The 174MiB A-vs-B is UNRESOLVED
(m=16 delta sign flips across runs). Design 3d asks to "run each cell against itself". FIX:
pre-register per class (and ideally per cell), judge A-vs-B against the class resolution, and
state the 174MiB result as "unresolved, below the 2x margin", not "A ~= B". Evidence: run F
per-class A/A 9.69 ms vs ring-derived 0.0198 ms; A/B verdicts.

P1-3 "NO DELTA / A ~= B AT EVERY M" IS NOT THE INSTRUMENT'S VERDICT. `aa_spread_verdict` (the
resolution-vs-2x-margin function) is never called on the measured A/B pairs in the card probe; the
headline is the author's reading. Even on ring, an absolute m=1-derived resolution is exceeded at
high m (relative < 1%). FIX: wire aa_spread_verdict per class per m into the report; state the
claim as "no difference at the 2x decision margin (ring relative <= 1.6%; 174MiB unresolved)".
Evidence: CODE call sites (pure test only); run F ring m=256 |A-B| 0.57 > resolution 0.51.

P1-4 HANDBACK TABLES NOT FROM THE ATTACHED RAW LOG (provenance). HEAP-PROBE-BUILD-1.md's ring
table (m=1 A 0.7354/B 0.7236; m=256 157.634/158.2198) and 174MiB table (m=1 52.99/58.37) match
NEITHER heap-probe-run.log (0.7242/0.7123; 158.0669/158.1162; 42.07/50.76) NOR my runs. The note's
own HT-GATE-INDEP section quotes the LOG's numbers (0.7242/0.7123/0.5273), so the note mixes at
least two runs. The brief's claimed numbers come from the note, not the log. Both runs support the
ring conclusion, but the 174MiB tables differ materially. FIX: cite the log that matches each
table, or attach the run the tables came from; do not present one run's table with another's gate
numbers. Evidence: side-by-side above.

P1-5 CHECK.PY DID NOT COVER VICTORY-GPU. No check-groups path matches heap_probe.rs or
victory-gpu/src/lib.rs, so only the hle smoke group ran (337/0). The 18 HT tests were run
explicitly (pass), but the existing victory-gpu suite regression vs base is owed. Low risk
(additive cfg(test), no shared state). FIX: add a "heap_probe" check-groups entry and re-run
check.py with the base; quote a line that names what actually ran. Evidence: tools/check-groups.json
paths; check log "groups: smoke", cargo -p victory-hle -p victory-loader -p victory-pe.

P2-1 GATE REGRESSION DOES NOT CATCH A FAVOURABLE-BLOCKS RULE. M2 mutation
(`all_closed() && !favourable`) passes both gate tests. FIX: assert closed gates + favourable probe
is STILL buildable in ht_gate_indep_closed_gates_are_the_only_admission. Evidence: M2 run, 2 passed.

P2-2 PIVOT/VERDICT FUNCTIONS NOT WIRED TO MEASURED DATA. total_pivot / audit_pivot_claim /
aa_spread_verdict are pure-test-only; the card probe's verdict string "copying wins at every swept
multiplicity >= 1" carries no in-line GPU-only qualifier. FIX: append "(GPU cost only; TOTAL
unmeasured)" to the verdict string and wire aa_spread_verdict (see P1-3). Evidence: CODE call sites.

P2-3 CONFOUND WORDING ABSOLUTE; SPEC SHOWS A FLAG-MATCHED NATIVE ARM IS POSSIBLE. "Native refuses
cross-adapter" is true only for the tested WRITE_BACK committed shape; cross-adapter native heaps
require WRITE_COMBINE (offline spec). FIX: qualify to the tested shape; note the WRITE_COMBINE
cross-adapter arm as an untested I_Lim/U_Lim route to matching flags (trades cache-policy control).
Evidence: spec mirror shared-heaps.md; smoke matrix.

P2-4 174MiB "NONLINEAR" LABEL IS NOISE-DRIVEN. Builder residual 0.28 (TRUE) vs my run F 0.09
(FALSE); the m=1 point's ~30% noise exceeds the 20% threshold. FIX: report nonlinearity only when
it exceeds the per-class noise, or label it GUESS; rely on the empirical crossover (already done).
Evidence: run F decomposition vs builder log.

P2-5 C_DMA INTERCEPT NOT AUDITABLE / NOT STABLE. 0.0005 (builder) vs 0.0014 (mine); the 1 MiB
copy-alone anchor sample is never printed. n*'s precise value varies (25112 vs 68378 bytes ring).
FIX: print the 1 MiB copy-alone sample and its spread; present n* as "n* < 1 (first-order, the
empirical crossover is the measured answer)". Evidence: run F vs log; CODE stage 3 small point.

P2-6 "COPY WINS EVERYWHERE" SHOULD BE "AT EVERY SWEPT m". Beyond the 174MiB cap (m=16) and at
unswept m it is a monotonicity extrapolation (safe direction). FIX: word it "measured at every
swept m >= 1; unswept m by monotonicity (extrapolated, safe direction); 174MiB capped below m=64
for TDR". Evidence: CODE cap; sweep ranges.

P2-7 "~55 GB/s" UNIT MIX. 0.01816 ms/MiB = 55.06 MiB/ms = 57.7 GB/s, not 55 GB/s. FIX: label
"~55 MiB/ms (~58 GB/s)". Evidence: arithmetic; consistent with Gen5 x16 (MAX-ZEROCOPY0 ~50 GB/s).

P2-8 (folded into P2-2) verdict string GPU-only qualifier.

P2-9 CANARY INJECTION ON A ONLY. Spec P2-4 names A/B. FIX: inject in B too (same mechanism, minor).
Evidence: CODE corruption block uses a.ptr only.

P2-10 CAS "RE-BASELINE" IS A PATTERN CHANGE, NOT A DRIVER RE-BASELINE. The probe's per-thread-row
store/CAS is warp-strided (scattered, ~59 ms/64 MiB) vs the old coalesced in-order (~1.29 ms/64 MB).
The ~2x->~1x divergence is pattern-confounded; the old coalesced result stands; NO recorded route
decision depends on the 2x (the no-CAS-merge decision rests on the race correctness result). FIX:
reword "old numbers are stale" to "old numbers are for a different pattern; both stand on their own
patterns"; optionally re-run the coalesced pattern for a like-for-like comparison. Evidence:
MAX-ZEROCOPY0.md:33-47 vs STORE_SHADER/CAS_SHADER; run F ratios 0.99/1.01.

P2-11 LIMITS_CHECK GUARDS THE PROBE'S STRINGS, NOT THE NOTE. Narrow phrase list, self-referential.
The note's compliance is a human review item (I checked it: the note does not over-claim). FIX:
none required in code; keep the note review. Evidence: CODE limits_check; note section "What the
result says (and does not)".

## 7. WHAT REMAINS UNKNOWN (U_Lim register, never guessed)

1. The TOTAL critical-path winner on our rig. The probe is GPU-only; the CPU credit (asking/open/
   snapshot/guard/relay) and the real-route attribution are unmeasured. The count arm + a
   matched-draw A/B answer it. U_Lim.
2. The real per-region GPU read multiplicity (the census). The synthetic sweep is not the workload
   (limit 4). The placement policy at the real n is unknown. U_Lim.
3. Whether a native CUSTOM Map can be steered below 4 GiB for the ring (G-12) and below 2^37 for
   the by-address directory. Descriptor reads at a free address do not answer it (limit 3). The
   below-4-GiB steering is crowded and undemonstrated. I_Lim + U_Lim.
4. Whether a flag-matched native arm (CUSTOM L0 WRITE_COMBINE + SHARED_CROSS_ADAPTER) changes the
   measured cost, and whether it accepts CROSS_ADAPTER on our driver. Untested. U_Lim.
5. The cause of the 174MiB class's large m=1 variance (~30%, per-class A/A 4.6-21.9 ms): cache
   residency, DRAM page/refresh, clock/power state, or scheduler noise. The L3-residency story is
   GUESS and uncontrolled. The cost RELATIONSHIP is unaffected; the fine-grained 174MiB equality
   and meter claims are unresolved because of it. U_Lim.
6. The exact old coalesced CAS pattern vs this strided re-run behind the ~2x -> ~1x divergence.
   Both stand on their own patterns; no route decision depends on it. U_Lim (pattern identity).
7. Whether the existing victory-gpu lib suite (1371 tests) has any new failure vs base: not re-run
   here (additive cfg(test), low risk), formally owed via a check-groups entry. U_Lim until run.

Nothing here is declared impossible. PB-13 remains the only established H_Lim. The confound, the
native steering, the flag-matched arm and the meter tolerance are I_Lim/U_Lim and stay open for
attempt. Their numbers (XCL 8-22x, REF ~1.7x, the contributor 35->25) stay THEIRS.

## 8. Bottom line for the conductor

The measurement DIRECTION is trustworthy and reproduces: heap TYPE is not a 2x lever for direct
reads on our 5080, the ROUTE (host vs VRAM) is the GPU-cost lever, and copying wins on GPU cost at
every swept m. That is a real, first-of-its-kind result on our rig and it correctly does NOT unblock
the live arm. But before this probe steers effort or its numbers are cited: fix the meter tolerance
(P1-1, it fails on re-run), pre-register per-class resolution and qualify "A ~= B" to "no 2x
difference" (P1-2/P1-3), reconcile the note's tables with the attached log (P1-4), and close the
check.py victory-gpu gap (P1-5). The GPU-cost result licenses NOTHING about the TOTAL frame time;
the count arm (CPU credit + census + matched-draw A/B) and the four OPEN correctness gates decide
placement. PASS WITH FINDINGS.
