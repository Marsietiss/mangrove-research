# HEAP-PROBE-BUILD-1: the synthetic heap-type probe, built and run (2026-12-03)

> ## CORRECTION (2026-12-03, HEAP-FIX, explicit not silent)
>
> The independent review (HEAP-PROBE-REVIEW-1.md, PASS WITH FINDINGS, 5 P1 + 11 P2) found this
> note's instrument and headline overclaimed. Repaired in commits 1fc9fb9 + ba82cb1 (HEAD ba82cb1df,
> base 8c2ad1e); full answer in HEAP-PROBE-FIX-1.md. The corrections, kept visible here:
>
> - P1-4 (provenance): the measured tables BELOW are NOT from the attached heap-probe-run.log; they
>   mix at least two runs (the gate section quotes one run, the tables another). They are marked
>   SUPERSEDED. The corrected single-run tables (all from ONE named log, heap-probe-fix-run7.log)
>   are in HEAP-PROBE-FIX-1.md section 2. Do not cite the tables below.
> - P1-1: the meter-independence control used one sample's internal spread as its tolerance, so the
>   as-committed card probe FAILED on re-run. Fixed: the tolerance is the pre-registered PER-CLASS
>   A/A spread, and a class whose noise >= the delay is reported INCONCLUSIVE (vacuous), never PASS.
>   The probe is now reliably re-runnable (re-runs 5-8 all exit 0).
> - P1-2 / P1-3: "A ~= B at every m for BOTH classes" is WITHDRAWN. The 174MiB class's own A/A noise
>   (4.6-21.9 ms) is 100-500x the ring-derived resolution this note applied to it; its A-vs-B is
>   UNRESOLVED (the m=16 delta sign flips across runs). The corrected claim: "no difference at the
>   2x decision margin; ring relative small (<= 2.89% on run7, review bound 1.6%); 174MiB UNRESOLVED."
>   The instrument now decides this (aa_spread_verdict wired to the measured pairs), not the author.
> - P1-5: check.py gated only the hle smoke group (no group path matched heap_probe.rs / lib.rs). A
>   heap_probe group was added; check.py WITH base now reads "smoke 337/0; heap_probe 18/0; NO NEW
>   FAILURES". The owed full victory-gpu lib regression was run (1322/2, the 2 pre-existing on base);
>   it surfaced and fixed a root-signature scan regression (the probe's direct CreateRootSignature).
> - P2-1: the gate regression now also catches a favourable-BLOCKS rule (closed gates + a favourable
>   probe must STILL be buildable); the M2 mutation was demonstrated to fail.
> - The result licenses GPU-COST statements ONLY and NOTHING about the TOTAL critical path or frame
>   time. The 174MiB whole-buffer class is the PB-6 mandated unit and it is the UNRESOLVED one. The
>   contributor 35->25 stays THEIRS (CPU-side). The confound bounds causal attribution (I_Lim/U_Lim,
>   not H_Lim). The CAS ~2x->~1x divergence is a PATTERN CHANGE (warp-strided vs coalesced), not a
>   driver re-baseline; the old coalesced result stands and no route decision depends on the 2x.
> - USER CORRECTION (2026-12-03): the released-build frame-line copy-back ms is HIDDEN, not a real
>   cost (symptom: picture flashes). No prize/ms bar/placement here is bounded on it; "copy wins on
>   GPU cost" is NOT "copying is better". The count arm (CPU credit + census + matched-draw TOTAL A/B)
>   and the four OPEN correctness gates decide placement.
>
> The original text below is kept for audit, with the superseded parts marked.

Builder handback. Worktree `build-heap-probe`, branch `max/heap-type-probe`, base 8c2ad1e
(the PB-14 line, repo mangrove-zero-copy-audit). Design: HEAP-TYPE-HYPOTHESIS-1 REVISION 2
(smoke 3f, decomposition 3g, limits 3h, gate 4a). Refute: HEAP-TYPE-REFUTE-1. Contracts:
docs/contracts/zero-copy.md. Shared external target `target-heap-probe`.

NO production change: the whole probe is a `#[cfg(test)]` module (`heap_probe`), so the
shipped binary is byte for byte the old one. No game, no title memory (the probe allocates
its own backings). No switch default change, no OP-9 substitution, no HEAP_TYPE_COUNT
(that is the next stage on a different branch). NOT pushed, merged, tagged or published.

## What was built (diff summary)

3 files, +1795 lines, all test-only:
- `crates/victory-gpu/src/heap_probe.rs` (new, 1775 lines): the decision logic (gates,
  cost model, pivot, smoke/limits/claim validators), the probe shader (256-byte block
  reads, multiplicity loop, a deterministic per-piece hash with an exact CPU matcher),
  the card rig (its own device + single DIRECT queue, the host/stamps.rs TIMESTAMP
  query-heap pattern), the imported/native/VRAM backing builders, the smoke test, the
  factorial + multiplicity sweep, the cost decomposition, the controls, and 18 pure HT
  tests plus the one `#[ignore]` card test `heap_type_probe`.
- `crates/victory-gpu/src/lib.rs` (+5): `#[cfg(all(test, windows))] mod heap_probe;`.
- `crates/victory-hle/src/modules/xmem.rs` (+15): one conformance test
  `flags_seven_answers_below_4_gib` (G-12: the flags-7 request answers below 4 GiB).

Reused in-tree shapes: `inplace::open` (OpenExistingHeapFromAddress) for imported;
CreateCommittedResource CUSTOM L0 WRITE_BACK with HEAP_FLAG_NONE (the create_shared_buffer
/ WarpHarness shared-buffer shape) for native; the host/stamps.rs query-heap timestamp
pattern; the host::transition barrier helper. No new mechanism invented.

## SMOKE TEST result per cell (the first stage, design 3f)

Resource-flag matrix (ACCEPT/REFUSE, HRESULT on refusal):
- imported + CROSS_ADAPTER|UAV: ACCEPT
- imported + UAV-only: REFUSE 0x80070057 (E_INVALIDARG) -- imported REQUIRES cross-adapter
- native + CROSS_ADAPTER|UAV: REFUSE 0x80070057 -- native refuses cross-adapter
- native + UAV-only: ACCEPT
- native + ALLOW_SHADER_ATOMICS (CAS arm): ACCEPT

Cells: A direct+imported ACCEPT, B direct+native ACCEPT, C DMA+imported ACCEPT,
D DMA+native ACCEPT. Controls held: watch=absent (all four un-watched), cache=WRITE_BACK
L0 on both host backings, coherence=identical DXIL (one shader blob), address=free
(descriptor SRV/UAV). The imported heap reports type CUSTOM(4), CPUPageProperty
WRITE_BACK(3), pool L0(1), flags 0x421 (the CPU caching attribute, not the creation path).

NAMED CONFOUND: "resource flags" -- imported requires CROSS_ADAPTER, native refuses it,
so there is NO constant resource-flag set across A/B. The interaction term (A-B)-(C-D) is
DISABLED; the probe falls back to two 2-way comparisons (A-B, C-D), each side at its own
legal flags (imported CROSS_ADAPTER|UAV, native UAV-only). This is the design's legitimate
fallback, not a forced 2x2. HT-SMOKE-CELLS / HT-CONFOUND-NAMED enforced.

## The probe's actual measured output (RTX 5080, timestamp freq 1 GHz, run alone, no game)

> [SUPERSEDED, P1-4: the tables in this section mix two runs and are NOT from heap-probe-run.log.
> Kept for audit only. The corrected single-run tables are in HEAP-PROBE-FIX-1.md section 2, all
> from heap-probe-fix-run7.log. The "A ~= B at every m, both classes" reading below is WITHDRAWN
> (P1-2/P1-3): the 174MiB class is UNRESOLVED. See the CORRECTION block at the top.]

Pre-registered A/A spread 0.0319 ms; resolution threshold (3x) 0.0957 ms; the 2x native
DECISION margin is separate.

ring-27MiB (432 pieces), GPU ms best-of-3:
| m | A_gpu | B_gpu | C_copy | C_disp | D_copy | D_disp | E_gpu |
|---|---|---|---|---|---|---|---|
| 1 | 0.7354 | 0.7236 | 0.4906 | 0.0370 | 0.4902 | 0.0369 | 0.0354 |
| 4 | 2.5823 | 2.5421 | 0.4903 | 0.1365 | 0.4905 | 0.1364 | 0.1348 |
| 16 | 9.8909 | 9.8815 | 0.4903 | 0.5342 | 0.4903 | 0.5348 | 0.5322 |
| 64 | 39.3891 | 39.4948 | 0.4902 | 2.1235 | 0.4903 | 2.1239 | 2.1209 |
| 256 | 157.6340 | 158.2198 | 0.4905 | 8.4798 | 0.4903 | 8.4814 | 8.4802 |

registered-174MiB (2784 pieces):
| m | A_gpu | B_gpu | C_copy | C_disp | D_copy | D_disp | E_gpu |
|---|---|---|---|---|---|---|---|
| 1 | 52.9915 | 58.3654 | 3.2520 | 0.2943 | 3.2563 | 0.3064 | 0.2930 |
| 4 | 202.2193 | 198.7280 | 3.1538 | 0.8083 | 3.1529 | 0.8015 | 0.7963 |
| 16 | 677.9576 | 702.5882 | 3.1539 | 3.1088 | 3.1536 | 3.1119 | 3.1388 |

The 174MiB sweep was CAPPED below m=64: a DRAM-backed host shader read at m=64 projects to
~3391 ms/dispatch, over the Windows TDR timeout (~2 s), which returns stale timestamps.
The cap keeps every dispatch under ~1.2 s. n* below the swept range is reported as such.

Cost decomposition (parameters table, design 3g):
- ring-27MiB: R_host = 0.0218 ns/byte, R_VRAM = 0.0012 ns/byte, C_DMA(intercept) = 0.0005 ms,
  copy slope = 0.01816 ms/MiB (~55 GB/s), class copy-alone = 0.4904 ms.
  n* = 25112 bytes read = 0.001 multiplicity (< 1). Linear (max residual 0.11).
- registered-174MiB: R_host = 0.2275 ns/byte, R_VRAM = 0.0010 ns/byte, C_DMA(intercept) =
  0.0005 ms, copy slope = 0.01816 ms/MiB, class copy-alone = 3.1609 ms.
  n* = 2288 bytes read = 0.000 multiplicity (< 1). NONLINEAR (max residual 0.28).

The copy is BANDWIDTH-BOUND: its size-intercept C_DMA is ~0 (no measurable fixed overhead),
so the design's linear n* = C_DMA/(R_host-R_VRAM) collapses to ~0. The EMPIRICAL crossover
(the first swept m where copy-alone + dispatch-alone beats A's direct read) is m=1 for BOTH
classes. VERDICT: copying into VRAM wins at every swept multiplicity >= 1, because host
shader reads cost ~20-200x more per byte than VRAM reads and the copy has ~no fixed cost to
amortize. The 174MiB curves are nonlinear, so the empirical crossover is reported rather
than forcing a single linear n* (the user detail preserved). R_host > R_VRAM, so this is
NOT the no-crossover case; it is n* < 1 (copy wins everywhere). The sweep cannot bracket
n* < 1 from below (m >= 1); reported as copy-wins-everywhere, not extrapolated.

Controls (all PASS):
- VRAM control: E (0.0354 / 0.2930) beats the direct host reads A/B (0.72 / 53) by far more
  than the resolution; C_disp/D_disp sit near E (they read VRAM, as expected). Instrument
  sees PCIe.
- Known-loss: A rises with m (0.735 -> 157.6 ring; 53.0 -> 678.0 at m=16 for 174MiB).
- Byte canary: 0 mismatching pieces in every cell at m=1 (hash vs the CPU matcher); an
  injected corrupted byte is CAUGHT and restoring it restores the canary (must-fail holds).
- Meter-independence: an injected 5 ms CPU delay raises CPU ms (0.79 -> 5.82 ring) while
  GPU ms stays flat (0.70 -> 0.70). The timestamp pair excludes CPU submit time.

Write/CAS sanity, RE-RUN on this base (64 MiB, per-thread-row in-order):
- imported: store 59.46 ms, CAS 89.50 ms; native: store 58.05 ms, CAS 91.28 ms
  (ALLOW_SHADER_ATOMICS explicit); VRAM: store 0.22 ms, CAS 0.35 ms.
- store native/imported = 0.98, CAS imported/native = 0.98. imported ~= native for BOTH.
- This DIVERGES from the old MAX-ZEROCOPY0 prior (imported in-order CAS ~2x slower): on
  this base/pattern the CAS penalty is ~1x. Re-baseline noted (the old numbers are stale,
  not a failure). The absolute times are also slower than the old probe (a different
  per-thread-row strided pattern and a different base); the imported-vs-native COMPARISON
  is the point and it holds.

## HT-GATE-INDEP (the P0 regression): PASS

The measured ring m=1 outcome (A=0.7242, B=0.7123, C=0.5273) is NOT the favourable shape
(A ~= B but A > C), and `live_arm_buildable` returns false. A synthetic favourable outcome
(A ~= B, A < C) fed into the rule ALSO returns false (the pure test). All four correctness
gates read OPEN regardless: owner-registry, copy-out-fallback, PB-18-admission,
no-op-semantics. `live_arm_buildable` ignores the probe by construction (it keys only on
the gates). The positive control (all four gates CLOSED -> buildable) and the must-fail
witness (a rule that ORs probe favourability would admit; the real rule rejects it) are
both in the pure test. Heap performance selects preference among already-legal
architectures; it never determines legality and never unblocks the live arm.

G-12 (NO WAIVER): a native heap that cannot answer the title's flags-7 request BELOW 4 GiB
is not an eligible substitute at any speed. The must-fail (address >= 4 GiB, or a span
crossing 4 GiB, for flags 7) holds in `ht_g12_below4g_must_fail` and the production-side
`flags_seven_answers_below_4_gib`.

The four synthetic limits are stated in the report and enforced by `ht_limits_check`: the
probe does NOT establish game frame-time improvement, PB-18 compliance, native-heap
address/aliasing feasibility, or workload representativeness. It establishes hardware cost
relationships only.

## What the result says (and does not)

- F1 FIRES [CORRECTED, P1-2/P1-3: read "no difference at the 2x DECISION MARGIN", NOT "A ~= B at
  every m, both classes". The ring class is resolved at the margin (relative <= 2.89% on run7);
  the 174MiB class is UNRESOLVED (its own A/A noise swamps the comparison). GPU cost only]: NO
  imported-vs-native GPU shader-load delta at the 2x decision margin on our 5080 for these streaming
  patterns (the CAS/store sanity agrees on its own pattern). The XCL 8-22x
  imported penalty is THEIRS only; on our rig the heap TYPE is not the lever for direct
  reads. U_Lim closed as "not our lever" for this pattern (the census may show other
  patterns; F2 bounds it).
- The ROUTE is the lever: direct host shader reads (~0.022-0.228 ns/byte) cost far more
  than VRAM reads (~0.001 ns/byte), and copying into VRAM wins at every multiplicity >= 1
  on GPU cost. This is GPU-ONLY. The TOTAL critical-path pivot needs the count arm's CPU
  credit (the contributor's FRAME win was CPU-side, A_GPU > C_GPU but A_total < C_total);
  the probe alone cannot pivot the live route (the four limits). The OP-9 decision combines
  probe (mechanism) + count arm (real-route attribution + census multiplicity) + a
  matched-draw A/B, behind the four OPEN correctness gates.
- The flags confound is a real finding: a native pivot cannot hold resource flags constant
  with imported (imported requires CROSS_ADAPTER, native refuses it). I_Lim/U_Lim, not
  H_Lim. The interaction term is disabled; the two 2-way comparisons stand.

## UNKNOWN (U_Lim register, never guessed)

1. The 174MiB m=1 host read (~53 ms, ~3.6 GB/s) is ~10x slower per byte than 27MiB
   (~0.73 ms, ~38 GB/s). Likely CPU L3 residency (the 9950X3D's large L3 holds 27MiB but
   not 174MiB) snooped by the PCIe reads. GUESS; the probe does not control cache
   residency. The cost RELATIONSHIP (host >> VRAM, imported ~= native) is unaffected.
2. The real per-region GPU read multiplicity (the census, next stage) -- the probe's
   synthetic sweep is not the workload (limit 4).
3. The copy route's ~1-2 ms real-route attribution (asking/open/snapshot) -- the count
   arm answers it; the probe's C_GPU is synthetic (single queue, no relay/asking/guards).
4. Whether a native CUSTOM Map can be steered below 4 GiB for the ring (G-12) -- not
   answered by descriptor reads at a free address (limit 3).
5. The exact MAX-ZEROCOPY0 CAS pattern vs this re-run's per-thread-row pattern behind the
   ~2x -> ~1x divergence; the comparison (imported ~= native) holds either way.

Nothing here is declared impossible. PB-13 remains the only established H_Lim; every other
limitation is I_Lim or U_Lim and stays open for attempt.

## Gates

- Build and test through `tools/lock.py run --kind build|test --owner HEAP-PROBE`.
- The 18 pure HT tests: 18 passed, 0 failed (normal suite, no card).
- The `#[ignore]` card probe `heap_type_probe`: run ONCE explicitly, exit 0, full report
  above (raw output `heap-probe-run.log`).
- check.py line (quoted): `- 03:08 CHECK build-heap-probe 8c2ad1e1d+dirty vs base 8c2ad1e1d:
  smoke 337/0; NO NEW FAILURES; log check-logs\20261203-030709-build-heap-probe.log`
  (the smoke group is selected by the xmem.rs change; the probe's own 18 HT tests + the
  ignore card test were run explicitly through the lock, above).
- Own diff review: no em dashes, no kit text, no personal handles, no local user paths in
  the committed code; test-only, no production path.
- C: above 20 GB checked before each build (other sessions' targets fluctuated it; the
  probe build and run went through at >= 20 GB). My own scratch `target-heap-probe` pruned
  at handback (the shared check-logs/base-target is left for other bases).

COMMIT: ff79d3d12e5289843259d9622fcdcaa7716b6f7c on max/heap-type-probe (base 8c2ad1e,
repo mangrove-zero-copy-audit). NOT pushed/merged/tagged/published.
CHECK.PY: smoke 337/0, NO NEW FAILURES (base 8c2ad1e).
