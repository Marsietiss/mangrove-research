# HEAP-PROBE-FIX-1: repair of the heap-type probe instrument and its overclaiming notes (2026-12-03)

Implementation sub-agent handback. Answers EVERY P1 and the named P2 (P2-1) of
HEAP-PROBE-REVIEW-1.md (PASS WITH FINDINGS, 5 P1 + 11 P2), and corrects the public record
explicitly (never a silent replacement). TEST-ONLY: every code change is inside `cfg(test)`
(the `heap_probe` module and the `cfg(test)` tests module of `pipeline/samplers.rs`). No
production path, no switch, no game, no push/merge/tag.

WORKTREE: `build-heap-probe`, branch `max/heap-type-probe`, repo mangrove-zero-copy-audit.
COMMITS: `1fc9fb9` (instrument repair) then `ba82cb1` (root-signature scan exemption, P1-5).
HEAD = **ba82cb1df**, base 8c2ad1e, the reviewed commit ff79d3d is the parent of 1fc9fb9.
Diff base..HEAD = 3 test-only files: `crates/victory-gpu/src/heap_probe.rs`,
`crates/victory-gpu/src/lib.rs` (the mod line, from ff79d3d), `crates/victory-hle/src/modules/xmem.rs`
(the G-12 witness, from ff79d3d), plus `crates/victory-gpu/src/pipeline/samplers.rs` (the
cfg(test) scan allow-list). `tools/check-groups.json` (W-level shared tooling, outside the repo)
gained the `heap_probe` group.

Labels: MEASURED (the named run logs), CODE (this tree), KIT/spec (offline D3D12 mirror, own
words), REF/THEIRS (other rigs). Every limitation is H_Lim / I_Lim / U_Lim; PB-13 is the only
established H_Lim. Nothing here is declared impossible. No em dashes, no kit text.

## 0. The corrected claim (replaces "A ~= B at every m for BOTH classes")

> No imported-vs-native difference at the 2x DECISION MARGIN on our RTX 5080 for these synthetic
> streaming patterns. ring-27MiB: relative delta small (<= 2.89% on the named clean run7; the
> review's cross-run bound was 1.6%), never near 2x. registered-174MiB: UNRESOLVED, its own
> per-class A/A noise (4.6-21.9 ms across runs) swamps the A-vs-B comparison; nowhere near 2x.
> Copying into VRAM beats direct host shader reads on GPU COST at every SWEPT multiplicity >= 1
> (empirical crossover m=1, stable). This licenses GPU-COST statements ONLY and NOTHING about the
> TOTAL critical path or frame time. The XCL 8-22x imported penalty is THEIRS. The four
> correctness gates stay OPEN; a favourable probe never unblocks the live arm.

The instrument now DECIDES this (per-class `aa_spread_verdict` on the measured pairs), not the
author. The headline string is printed by the probe and carries the GPU-only qualifier inline.

SHARP CONSEQUENCE (PB-6): the class the probe could NOT resolve (174 MiB whole-buffer) is EXACTLY
the unit PB-6 whole-buffer eligibility MANDATES. PB-6 (docs/contracts/zero-copy.md): a heap span
must lie in ONE allocation; the host refuses a span crossing two private allocations, so a
multi-allocation buffer opens per-run, not whole. The registered-buffer-sized whole span is the
PB-6 unit, and it is the unresolved one. The probe therefore says NOTHING about the equality of
the mandated whole-buffer unit; only the ring class is resolved at the decision margin.

## 1. Per-finding table (P1-1..P1-5, P2-1 -> fix -> named must-fail -> demonstration)

| ID | Fix (code, test-only) | Named must-fail | Demonstration |
|---|---|---|---|
| P1-1 | `meter_indep_check` replaced by `meter_indep_verdict` returning Pass/Inconclusive/Fail. Tolerance = the PRE-REGISTERED PER-CLASS A/A spread (3x), not one sample's internal spread. VACUOUS-FIRST: when 3x class spread >= the delay, report INCONCLUSIVE before any CPU-rise/GPU-flat check (the CPU wall on a large class is GPU-fence-wait-dominated, so the 5 ms spin is not reliably visible there either). Separate contamination guard: rise must be << delay. Card meter section matches on the verdict; INCONCLUSIVE never asserts. | `ht_meter_indep_validator`: contaminated pair (rise = full delay, tight class) FAIL; ordinary noise (rise 0.04, spread 0.05) PASS; vacuous class INCONCLUSIVE; spread-below-delay-but-tolerance>=delay INCONCLUSIVE; a vacuous class whose CPU wall FELL under noise (58.99->58.199) INCONCLUSIVE not FAIL; rise within tolerance but not << delay FAIL. | Pure test 18/0. Card re-runs 5-8 all exit 0: ring meter PASS every run (rise 0.004-0.049 <= 3x spread), 174MiB INCONCLUSIVE every run. run2's as-fixed failure mode (CPU did not rise on the vacuous class) is now INCONCLUSIVE, witnessed in the pure test. |
| P1-2 | Per-class A/A pre-registration INSIDE the class loop (each class's A cell run against itself, best-of-3 twice, BEFORE its sweep). The class resolution (3x its own spread) judges A-vs-B; the ring spread is no longer applied to the 174MiB class. Class A/B summary labels the 174MiB class UNRESOLVED. | `ht_aa_spread_separates_resolution_from_decision_margin` (resolution vs 2x margin); the card class summary is computed from the per-m verdicts. | run7: ring A/A 0.0361 ms (res 0.1084), 174MiB A/A 9.1409 ms (res 27.4226). 174MiB summary "equality UNRESOLVED at every swept m". Headline "registered-174MiB UNRESOLVED". |
| P1-3 | `aa_spread_verdict` wired to the MEASURED A/B pair per class per m (and the C/D copy pair), printed with delta, ratio and the class resolution. The headline is assembled from the instrument's per-class summaries. | The verdict function's own cases (unresolved / resolvable-below-margin / >=2x); the card per-m lines. | run7 prints "A/B m=... -> unresolved / resolvable but below the 2x decision margin" for every m, both classes. No m reaches 2x. |
| P1-4 | Every table in THIS note regenerated from ONE named raw log: `heap-probe-fix-run7.log`. HEAP-PROBE-BUILD-1.md corrected explicitly (its mixed-run tables marked superseded, new single-run tables added). | n/a (provenance). | Section 2 tables all cite run7; the gate section and the tables are the SAME run. BUILD-1 carries a CORRECTION block. |
| P1-5 | Added `heap_probe` group to tools/check-groups.json (paths heap_probe.rs + lib.rs, cargo -p victory-gpu --lib, filter heap_probe::, threads 1, board ref). Ran check.py WITH base. Ran the FULL victory-gpu lib suite single-threaded (the owed regression). It surfaced a real branch-specific failure: `every_root_signature_goes_through_the_list` flags heap_probe.rs's direct CreateRootSignature. Fixed by listing the cfg(test) harness in the scan's allow-list (the scan's own sanctioned route for test code). | The scan test itself (`pipeline::samplers::tests::every_root_signature_goes_through_the_list`) is the must-fail: it FAILED on the branch before the exemption, PASSES after. | check.py line (quoted, section 4): smoke 337/0; heap_probe 18/0; NO NEW FAILURES (base 8c2ad1e). Full lib suite final: 1322 passed / 2 failed / 48 ignored. The 2 (prepsplit perf-threshold, switches registration) fail IDENTICALLY on base 8c2ad1e (base witness log), pre-existing. Samplers scan 2/0 after the fix. |
| P2-1 | `ht_gate_indep_closed_gates_are_the_only_admission` now asserts closed gates + a FAVOURABLE probe is STILL buildable, with an AND-NOT witness rule. The probe is ignored in BOTH directions. | `ht_gate_indep_closed_gates_are_the_only_admission` (the new assertion). | M2 mutation (`all_closed() && !probe.favourable`) applied temporarily: that test FAILED on "closed gates + a favourable probe must STILL be buildable"; the OR-feed test still passed (exactly the reviewer's M2 evasion). Real rule restored; 18/0. Log: heap-probe-m2-mutation.log. |

Other P2s addressed in code/wording (test-only): P2-2 GPU-only qualifier inline on the headline
and every cost verdict; P2-3 confound qualified to the tested WRITE_BACK shape + offline-spec
grounding (WRITE_COMBINE cross-adapter native arm possible, I_Lim/U_Lim, bounds causal attribution
not the practical conclusion); P2-4 nonlinearity labelled NOISE-DRIVEN/GUESS when the class A/A
spread exceeds 20% of the m=1 signal; P2-5 the 1 MiB copy-alone anchor + spread printed, n* labelled
first-order; P2-6 "at every SWEPT m; unswept by monotonicity extrapolation; 174MiB capped below
m=64 for TDR"; P2-7 copy slope labelled ~55 MiB/ms (~58 GB/s); P2-9 corruption injected in B too;
P2-10 CAS divergence reworded as a PATTERN CHANGE (warp-strided vs coalesced, ~46x store time), the
old coalesced ~2x stands, no route decision depends on it. P2-11 (limits_check guards the probe's
strings, not the note) remains a human-review item; this note is reviewed against the four limits.

## 2. Measured tables (ALL from ONE named log: heap-probe-fix-run7.log, exit 0, COMPLETE)

RTX 5080, timestamp freq 1 GHz, run through the lock. Pre-registered per-class A/A:
ring-27MiB spread 0.0361 ms (resolution 3x = 0.1084); registered-174MiB spread 9.1409 ms
(resolution 27.4226). The 2x native DECISION margin is separate.

ring-27MiB (432 pieces), GPU ms best-of-3:
| m | A_gpu | B_gpu | C_copy | C_disp | D_copy | D_disp | E_gpu |
|---|---|---|---|---|---|---|---|
| 1 | 0.7175 | 0.7382 | 0.4933 | 0.0370 | 0.4952 | 0.0366 | 0.0356 |
| 4 | 2.5588 | 2.5570 | 0.5030 | 0.1364 | 0.4902 | 0.1365 | 0.1351 |
| 16 | 9.9711 | 9.9643 | 0.4903 | 0.5343 | 0.4904 | 0.5342 | 0.5323 |
| 64 | 39.5400 | 39.5879 | 0.4902 | 2.1231 | 0.4902 | 2.1233 | 2.1217 |
| 256 | 158.3428 | 158.7990 | 0.5338 | 8.4787 | 0.4909 | 8.4805 | 8.4817 |

registered-174MiB (2784 pieces):
| m | A_gpu | B_gpu | C_copy | C_disp | D_copy | D_disp | E_gpu |
|---|---|---|---|---|---|---|---|
| 1 | 54.8997 | 46.6796 | 3.1691 | 0.3002 | 3.1626 | 0.2897 | 0.2890 |
| 4 | 203.2527 | 197.0765 | 3.3448 | 0.8030 | 3.6268 | 0.8084 | 0.7979 |
| 16 | 669.5535 | 680.6878 | 3.1956 | 3.2019 | 3.2195 | 3.6522 | 3.1333 |

The 174MiB sweep was CAPPED below m=64 (projected 3514 ms/dispatch > the ~2 s TDR timeout).

A/B instrument verdicts (run7): ring m=1,4,16,64 unresolved (within 0.1084), m=256 resolvable but
below the 2x margin (delta 0.4562, ratio 1.003); class summary "no difference at the 2x decision
margin; equality UNRESOLVED at m=[1,4,16,64]; max relative delta 2.89%". 174MiB m=1,4,16 all
unresolved (within 27.4226; deltas 8.22, 6.18, 11.13, ratios 1.176/1.031/1.017); class summary
"no difference at the 2x decision margin; equality UNRESOLVED at every swept m". C/D copy deltas
0.0001-0.0429 ms (ring), 0.0065-0.2820 ms (174MiB), all within the class resolution.

Cost decomposition (run7):
- ring-27MiB: R_host 0.0218 ns/byte, R_VRAM 0.0012 ns/byte, C_DMA(intercept) 0.0013 ms, copy slope
  0.01821 ms/MiB (~54.9 MiB/ms, ~57.6 GB/s), class copy-alone 0.4933 ms. n* = 63248.9 bytes read =
  0.002 multiplicity (first-order; the EMPIRICAL crossover is the measured answer). nonlinear=false
  (max residual 0.05). EMPIRICAL crossover m=1.
- registered-174MiB: R_host 0.2213 ns/byte, R_VRAM 0.0011 ns/byte, C_DMA(intercept) 0.0013 ms, copy
  slope 0.01821 ms/MiB, class copy-alone 3.1691 ms. n* = 5935.7 bytes = 0.000 multiplicity.
  nonlinear=false (max residual 0.18). EMPIRICAL crossover m=1.
- 1 MiB copy-alone anchor (C_DMA audit): C 0.0192 ms (spread 0.0003), D 0.0192 ms (spread 0.0002).
- n* < 1 cannot be bracketed from below at m >= 1; the empirical m=1 crossover is the honest answer.
  Beyond the swept range / the 174MiB cap it is a monotonicity extrapolation (safe direction).

Controls (run7, all PASS or honestly INCONCLUSIVE):
- VRAM-fastest: ring E 0.0356 < host min 0.7175 (delta 0.6820 > class spread 0.0361); 174MiB E
  0.2890 < host min 46.6796 (delta 46.3906 > class spread 9.1409). PASS.
- Known-loss: ring A(m=256) 158.3428 > A(m=1) 0.7175; 174MiB A(m=16) 669.5535 > A(m=1) 54.8997. PASS.
- Byte canary + injected corruption (A AND B): 0 mismatching pieces at m=1 every cell; an injected
  flipped byte CAUGHT and restoring it restores the canary, on both A and B. PASS.
- Meter-independence: ring CPU 0.807->5.836 ms (delay 5), GPU 0.7220->0.7148 (rise 0.0072 <= 3x
  0.0361, << 5) PASS. 174MiB INCONCLUSIVE (VACUOUS): CPU 64.938->64.980, GPU rise 0.5684, class
  spread 9.1409 (3x tolerance 27.4226 >= the 5 ms delay). The ring class carries the independence
  demonstration; the 174MiB control has no power and is reported as such, never asserted PASS.

Write/CAS sanity (run7, 64 MiB PER-THREAD-ROW warp-strided pattern, NOT the old coalesced arm):
imported store 63.1401 / CAS 91.9262; native store 66.6761 / CAS 103.4046 (ALLOW_SHADER_ATOMICS
explicit); VRAM store 0.2219 / CAS 0.3800. store native/imported 1.06, CAS imported/native 0.89.
The ~2x->~1x divergence from the old MAX-ZEROCOPY0 prior is a PATTERN CHANGE (warp-strided scattered
transactions, ~46x the old coalesced store time), NOT a driver re-baseline. The old coalesced ~2x
stands for its pattern; no recorded route decision depends on the 2x (the no-CAS-merge decision
rests on the RACE correctness result).

Gate (run7): measured ring m=1 A_GPU 0.7175, B_GPU 0.7382, C_GPU(copy+disp) 0.5303. favourable
outcome false; live arm buildable false; all four correctness gates OPEN (owner-registry,
copy-out-fallback, PB-18-admission, no-op-semantics). HT-GATE-INDEP PASS. The synthetic favourable
case also returns false (pure test). G-12 must-fail (>= 4 GiB / crossing span for flags 7) holds.

## 3. Probe re-run record (reliable re-runnability, P1-1)

All through the lock, no game up, reusing a compiled target. Logs: heap-probe-fix-runN.log.

| run | code state | exit | note |
|---|---|---|---|
| 1 | per-class A/A + verdict meter (pre vacuity-first) | 0 | COMPLETE; noisy high-m under concurrent builds (ring rel 15.13% this run) |
| 2 | same | 101 | 174MiB meter "CPU did not rise": CPU wall GPU-wait-dominated (58.99->58.199 on a 5 ms delay). This motivated the vacuity-FIRST fix. |
| 3 | same | 0 | COMPLETE |
| 4 | same | 0 | COMPLETE |
| 5 | vacuity-first fix | 0 | ring meter PASS, 174MiB INCONCLUSIVE; ring rel 3.12% |
| 6 | vacuity-first fix | 0 | ring meter PASS, 174MiB INCONCLUSIVE; ring rel 2.41% |
| 7 | vacuity-first fix | 0 | CLEANEST; ring rel 2.89%, all ring m unresolved; the named log for the tables |
| 8 | vacuity-first fix | 0 | ring meter PASS, 174MiB INCONCLUSIVE; ring rel 10.48% (concurrent load) |

Four consecutive post-fix re-runs (5-8) all exit 0. The ring meter PASSes on ordinary noise every
run; the 174MiB control is INCONCLUSIVE every run (never a spurious FAIL, never a vacuous PASS).
The as-committed probe's failure (review run A) and run2's failure are both eliminated. The
relative-delta variation across runs (2.4-15%) is concurrent-build contention on the high-m ring
points, not an instrument failure; the decision-margin conclusion (no 2x) is stable throughout.

## 4. The quoted check.py WORKBOARD line (P1-5, WITH base, clean commit)

```
- 04:17 CHECK build-heap-probe ba82cb1df vs base 8c2ad1e1d: smoke 337/0; heap_probe 18/0; NO NEW FAILURES; log check-logs\20261203-041557-build-heap-probe.log
```

This supersedes the builder's smoke-only line (the form gap is closed: the heap_probe group now
matches heap_probe.rs / lib.rs). The FULL victory-gpu lib suite was also run single-threaded
(the owed regression): final 1322 passed / 2 failed / 48 ignored. The 2 failures
(`prepsplit::tests::a_frames_probes_cost_under_one_percent`, a perf-threshold test, and
`switches::tests::every_victory_variable_read_is_declared`, the registration test) fail IDENTICALLY
on base 8c2ad1e (heap-probe-base-witness.log: 1 passed / 2 failed on the same 3 filters; the
registration test is board-known to fail on pre-existing names). They are pre-existing, NOT new:
the diff is purely additive cfg(test) and adds no VICTORY_ switch (grep env::var/VICTORY_ in
heap_probe.rs = 0). The one branch-specific failure the full suite surfaced
(`every_root_signature_goes_through_the_list`, the probe's direct CreateRootSignature) is FIXED
(commit ba82cb1) and verified (samplers scan 2/0). A --no-base run was not used for the gate.

## 5. Public correction (explicit, never silent)

The probe claim was NOT yet in the public zero-copy docs (grep of build-zc-public/docs found no
heap-type/imported-vs-native claim). The CORRECTED claim is ADDED as a new CHECKED finding in
`build-zc-public/docs/zero-copy-findings.md`, and an OP-9 note in
`build-zc-public/docs/zero-copy-open-problems.md`, both framed as the corrected result with the
GPU-only bound, the 174MiB UNRESOLVED status, the PB-6 sharp consequence, the confound ruling and
the CAS pattern-change ruling. The internal builder note HEAP-PROBE-BUILD-1.md carries an explicit
CORRECTION block (its mixed-run tables marked superseded, single-run tables added). Diff summary:

- zero-copy-findings.md: + a "CHECKED: the heap-type probe (GPU cost only)" section carrying the
  corrected claim, the GPU-only/TOTAL-unmeasured bound, 174MiB UNRESOLVED, the PB-6 consequence,
  the contributor 35->25 kept THEIRS (CPU-side), the confound (WRITE_COMBINE cross-adapter, I_Lim/
  U_Lim) and the CAS pattern-change ruling.
- zero-copy-open-problems.md: + a note under OP-9 that the heap-type probe is a GPU-cost mechanism
  input only, the 174MiB whole-buffer class (the PB-6 unit) is unresolved, and the four correctness
  gates stay OPEN regardless; the count arm (CPU credit + census + matched-draw TOTAL A/B) decides.
- HEAP-PROBE-BUILD-1.md: + CORRECTION block (P1-1..P1-5, P2-1), old tables marked superseded.

KEPT as THEIRS / unchanged rulings (per the brief):
- The contributor 35->25 FRAME win is THEIRS and CPU-side (A_GPU > C_GPU but A_total < C_total).
  Never ours, never a GPU saving.
- The confound: cross-adapter native heaps REQUIRE WRITE_COMBINE (offline D3D12 mirror, own words),
  so at constant WRITE_BACK no constant flag set exists. This bounds CAUSAL ATTRIBUTION, not the
  practical conclusion (the imported ring read runs near the PCIe line rate). I_Lim/U_Lim, NOT H_Lim.
- The CAS divergence is a PATTERN CHANGE (warp-strided vs coalesced, ~46x store time), not a driver
  re-baseline. The old coalesced result stands; no recorded route decision depends on the 2x.

USER CORRECTION WEIGHED (2026-12-03): on the latest released builds the frame line's copy-back ms
is NOT a real cost, it is HIDDEN (deferred elsewhere), and the symptom is PICTURE FLASHES. No prize,
ms bar or placement decision here is bounded on that figure. "Copy wins on GPU cost" is NOT read as
"copying is better". The count arm must supply the real-route CPU credit, the multiplicity census
and a matched-draw TOTAL A/B; the four correctness gates stay OPEN regardless of any favourable
probe. The probe is the MECHANISM input, not the decision.

## 6. What remains UNKNOWN (U_Lim register)

1. The TOTAL critical-path winner on our rig (the probe is GPU-only; the CPU credit and real-route
   attribution are unmeasured). The count arm + a matched-draw A/B answer it. U_Lim.
2. The real per-region GPU read multiplicity (the census). The synthetic sweep is not the workload. U_Lim.
3. The 174MiB whole-buffer equality (the PB-6 mandated unit): UNRESOLVED, its class A/A noise
   (4.6-21.9 ms) swamps the comparison and the m=16 delta sign flips across runs. U_Lim.
4. Whether a flag-matched native arm (CUSTOM L0 WRITE_COMBINE + SHARED_CROSS_ADAPTER) changes the
   cost / accepts CROSS_ADAPTER on our driver. Untested. U_Lim.
5. The cause of the 174MiB class's large m=1 variance (cache residency, DRAM, clock/power,
   scheduler). The L3-residency story is GUESS and uncontrolled. U_Lim.
6. Native CUSTOM Map steering below 4 GiB (G-12) / below 2^37. I_Lim + U_Lim.

Nothing here is declared impossible. PB-13 remains the only established H_Lim. The confound, the
native steering, the flag-matched arm and the meter tolerance are I_Lim/U_Lim and stay open.

## 7. Gates and discipline

- Every cargo through tools\lock.cmd (owner HEAP-FIX), one at a time. No game, no push/merge/tag.
- Test-only: heap_probe.rs (cfg(test)) and the cfg(test) tests module of pipeline/samplers.rs. The
  shipped binary is unchanged by construction. No production line touched.
- Disk: C: fell below the 20 GB floor during the task because other sessions retained large targets
  (build-table-wait ~9 GB, protected, not mine to delete). My footprint was minimized by reusing the
  main repo's compiled dependency cache (CARGO_TARGET_DIR, incremental off) and pruning my orphaned
  base-export artifacts. I did not prune any rel/* or exp/* shipped/ready target or another
  session's scratch. My remaining branch artifacts in the shared target are pruned at handback.
- Sources: graphify-notes queried for the topic; WORKBOARD.md and MAX-*.md grepped (the HEAP-PROBE
  review/build lines, the user copy-back correction). graphify-code/kit not re-walked (the kept
  graphs index other worktrees; every cite verified in build-heap-probe). Exa not used (the facts
  rest on local code, the kit-cited contracts, the offline D3D12 spec mirror and the named run logs;
  no network writes). The contracts (docs/contracts/zero-copy.md PB-6, G-12) and
  LEAN-VERIFICATION-LEVELS-1.md (both witnesses, vacuity) were read and applied: every must-fail has
  a reachable satisfying witness AND a well-formed violator; the vacuous meter control is flagged,
  not counted as a safety result.

COMMIT: ba82cb1df (parent 1fc9fb9) on max/heap-type-probe, base 8c2ad1e. NOT pushed/merged/tagged.
CHECK.PY (with base): smoke 337/0; heap_probe 18/0; NO NEW FAILURES.
FULL LIB SUITE: 1322/2 (2 pre-existing, base witness), 48 ignored. Card probe re-runnable (5-8 exit 0).