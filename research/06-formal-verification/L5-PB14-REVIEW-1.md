# L5-PB14-REVIEW-1 (2026-12-02, independent reviewer, not the author)

Independent review of the first claimed L5 result. Re-derived every claim from
the commit, the source, the kit-side spec and my own tool runs. The author's
handback (L5-PB14-PRODUCTION-1.md) and logs (l5-pb14-verify\) were read but NOT
trusted; all verification below was re-run by me into l5-pb14-review\.

UNDER REVIEW: W\build-l5-pb14, branch max/l5-pb14, commit
8c2ad1e1de86b36af82b5caf7e20c96de27917a7, base 9207eb3 (repo
mangrove-zero-copy-audit). Diff: 4 files, +118/-8 (confirmed by git diff --stat).

## VERDICT: ALL SEVEN PASS

All seven acceptance criteria genuinely hold for `l0_span_allowed` AT 8c2ad1e
ONLY. Four minor findings (1 low, 3 informational), none P0/P1, none blocking
the L5 claim or the merge. The claim is correctly scoped: this is NOT L5 for the
caller, PB-6 placement, the allocation subsystem, or the crate.

## Criterion-by-criterion (what I ran or read for each)

| # | criterion | verdict | my independent evidence |
|---|---|---|---|
| 1 | move predicate + const, semantics unchanged | PASS | read full diff (shadow.rs -8 = old const+fn only; l0_span.rs +111); re-ran codegen probe (alias); compiled the REAL module cfg-off -O and its asm is instruction-identical to the probe; runtime edge probe ALL_EQUAL=true |
| 2 | annotate the ACTUAL production fn, no twin | PASS | read every cfg site (all ghost/attribute/no-op, none touches exec); whole-worktree grep = one definition; verus on the worktree file PASS; erasure: exec PRESENT, ghost ABSENT |
| 3 | equivalence to architectural spec for EVERY u64 | PASS | read span_ok_math + ensures (universal, unbounded int, alpha = u64->int); read Lean SpanSpec (same formula, same constants); verus 5 verified 0 errors; mutants fail semantically |
| 4 | four must-fail mutants fail | PASS | RE-RAN all 4 + wrong-spec control + witness myself; each mutant/control = "postcondition not satisfied", hints intact; witness PASS |
| 5 | production callers use the verified fn | PASS | grep whole worktree; sole caller shadow.rs:1357 via import :25 -> l0_span.rs:102; test import :12928 and boundary test :13140 exercise the production fn |
| 6 | ordinary build + tests pass, no overhead | PASS | RE-RAN cargo build (exit 0, 0 module warnings, 0 unexpected_cfgs) + cargo test --lib l0 (25 passed/0 failed/2 ignored) through the lock; erasure confirmed; codegen identical |
| 7 | independent review before merge | PASS | this review; confirmed not pushed (no remote contains it, no upstream), not merged (only max/l5-pb14 contains it, base unmoved) |

## Risk A: the cfg(verus) split (the big one) - CLOSED

I read EVERY cfg site in l0_span.rs (111 lines). None changes the exec body that
survives to codegen:

| line | site | under cargo (cfg verus OFF) | under verus (--cfg verus) | touches exec? |
|---|---|---|---|---|
| 54-55 | `#[cfg(verus)] use vstd::prelude::*` | absent | ghost import | no |
| 57-77 | `#[cfg(verus)] verus!{ span_ok_math; boundary_witness }` | absent | ghost spec+proof fns, erased | no |
| 81-82 | `#[cfg(not(verus))] macro_rules! proof { => {} }` | stub, expands to empty block (no-op) | absent (verus proof! used) | no |
| 90 | `#[cfg_attr(verus, verus_spec)]` on const | no attribute | spec attribute; value `16<<20` and type u64 identical | no |
| 99-101 | `#[cfg_attr(verus, verus_spec(b => ensures ...))]` on fn | no attribute | postcondition attached; body tokens identical | no |
| 103-106 | `proof!{ assert ... by(bit_vector) }` inside fn | expands to `{}` (no-op statement) | ghost proof block, erased | no |

The exec expression `len >= L0_DMA_MIN && match start.checked_add(len) {
Some(end) => end <= (1 << 32), None => false }` (lines 107-110) is token-identical
under both configurations. The proof! block is ghost in verus and a no-op empty
block in cargo, so it contributes nothing either way.

Empirical confirmation (my runs):
- `verus --crate-type lib l0_span.rs` WITHOUT `--cfg verus`: EXIT 1, error "the
  `verus_builtin` crate was not imported ... add `use vstd::prelude::*`". The
  vstd import is cfg-gated, so verification REQUIRES the explicit flag; cargo
  never sets cfg(verus), so the ordinary build has no vstd/verus_builtin
  dependency. The split is real (reproduces the author's probe_cfg finding).
- `verus --cfg verus --crate-type lib l0_span.rs`: EXIT 0, 5 verified, 0 errors.
- Plain rustc 1.98.1, cfg verus OFF, -O on the REAL module (scratch copy, only
  visibility changed to force emission): the emitted `l0_span_allowed` body is
  instruction-for-instruction identical to the probe `match_variant` (below).
  The proof! stub added ZERO instructions.

Conclusion: the thing Verus verifies (exec after ghost erasure) IS the thing
cargo compiles. Criterion 2 holds.

## Risk B: match vs is_some_and codegen identity - CLOSED (measured myself)

Re-ran codegen_probe.rs (rustc 1.98.1, -O, --emit asm). The emitted assembly
defines ONE body and aliases the other to it:

```
_RNv...13match_variant:
    cmpq    $16777216, %rdx        ; len >= 16 MiB floor
    jb      .LBB0_1                ; below floor -> false
    addq    %rcx, %rdx             ; end = start + len
    cmpq    %rcx, %rdx             ; overflow check
    setae   %cl                    ; cl = !overflow
    movabsq $4294967297, %rax      ; 2^32 + 1
    cmpq    %rax, %rdx
    setb    %al                    ; al = (end <= 2^32)
    andb    %cl, %al
    retq
.LBB0_1:
    xorl    %eax, %eax             ; false
    retq
...
_RNv...16orig_is_some_and = _RNv...13match_variant   ; ALIAS (one body)
```

The REAL production module (cfg-off, -O) emits the identical instruction
sequence (cmpq 16777216 / jb / addq / cmpq / setae / movabsq 4294967297 / cmpq /
setb / andb / retq; .LBB0_1 xorl/retq). So match == is_some_and == the original
production body at the machine-code level.

None case: the overflow path sets cl=0 (setae fails when end<start), andb -> 0
-> false, exactly `is_some_and(None, f) = false`. Runtime probe (rustc 1.98.1,
-O, executed): 7 edge cases including (1, u64::MAX) and (u64::MAX, u64::MAX),
both none=true, orig=false, match=false; ALL_EQUAL=true, exit 0.

std source note: the rustup `src` component is not installed for any toolchain,
so I could not read the literal std `Option::is_some_and` line. The identity
rests on the measured codegen alias (universal: identical machine code =
identical behavior for all inputs), the runtime probe, and the known std
definition `match self { Some(x) => f(x), None => false }`. Sufficient.

## Risk C: the spec is the architectural bound - CLOSED

Verus spec (l0_span.rs:63-65):
`pub open spec fn span_ok_math(start: int, len: int) -> bool {
    len >= 0x100_0000 && start + len <= 0x1_0000_0000 }`
- 0x100_0000 = 16777216 = 16 MiB; 0x1_0000_0000 = 4294967296 = 2^32. Over
  UNBOUNDED `int`. alpha = `start as int`, `len as int` (u64->int cast).
- ensures (l0_span.rs:100): `b == span_ok_math(start as int, len as int)`. The
  fn has NO `requires`, so the postcondition is universally quantified over ALL
  u64 start,len (not just witness values). A boundary-only spec would not
  discharge this; the mutants fail because Verus finds a counterexample input.

Lean architectural spec (lean-l5-w2/ZeroCopy/Refine.lean:174-175):
`@[reducible] def SpanSpec (s l : Nat) : Prop := MINVAL ≤ l ∧ s + l ≤ LIMITVAL`
with MINVAL=16777216 (:135), LIMITVAL=4294967296 (:133), and theorems
`min_eq_shift : MINVAL = 16 * 2^20` (:143), `limit_eq_shift : LIMITVAL = 2^32`
(:142) proved by `decide`. Same conjunction, same constants, same unbounded
arithmetic, alpha = u64->Nat value cast. The Verus int spec and the Lean Nat
spec are the SAME statement (for non-negative u64 values int and Nat arithmetic
coincide). The tie is spec-to-spec, audited by inspection (I compared the two
formulas line by line). `s + l <= 2^32` over unbounded ints rules out overflow
mathematically (2^32 < 2^64); no machine integers in the spec.

Mutants fail for SEMANTIC reasons with the SAME hints: each mutant keeps both
`by(bit_vector)` asserts (they are among the 3 verified) and the identical
spec/const/ensures; only the exec line differs. Every failure is "postcondition
not satisfied" on the ensures clause at the end of the function body, not a
shift-opacity artifact.

## Risk D: mutants and controls - CLOSED (actual output, my runs)

Command: `verus.exe --cfg verus --crate-type lib <file>`, cwd l5-pb14-review.
Verus 0.2026.11.29.f823b28, toolchain 1.100.0, Z3 4.16.0 bundled.

| file | exec change | EXIT | tally | error |
|---|---|---|---|---|
| production l0_span.rs (worktree) | none (good) | 0 | 5 verified, 0 errors | - |
| mut_a_start.rs | `start < (1<<32)` (old start-only) | 1 | 3 verified, 1 errors | postcondition not satisfied (ensures, end of body) |
| mut_b_strict.rs | `end < (1<<32)` (strict) | 1 | 3 verified, 1 errors | postcondition not satisfied |
| mut_c_wrap.rs | `wrapping_add` | 1 | 3 verified, 1 errors | postcondition not satisfied |
| mut_d_nofloor.rs | floor dropped | 1 | 3 verified, 1 errors | postcondition not satisfied |
| ctrl_wrong_spec.rs | good body, spec bound dropped | 1 | 3 verified, 1 errors | postcondition not satisfied |
| boundary_witness.rs | spec positive control | 0 | 1 verified, 0 errors | - |

All match the author's claimed tallies. The wrong-spec control FAILS, so the
checker really relates body to spec (passes are not vacuous). The boundary
witness (embedded in the module at :71-76 and isolated in boundary_witness.rs)
proves the spec admits exclusive end exactly 2^32
(`span_ok_math(2^32 - 16MiB, 16MiB)`), refuses one-past (`+1`), refuses overflow
(`span_ok_math(1, u64::MAX as int)`), refuses below-floor
(`span_ok_math(0, 16MiB - 1)`). Both-witnesses rule satisfied. My outputs:
l5-pb14-review\review_*.out.

## Risk E: callers - CLOSED

Whole-worktree grep for `l0_span_allowed|L0_DMA_MIN|span_ok_math|boundary_witness|
mod l0_span|l0_span::` (excluding target) returns exactly 3 files: l0_span.rs
(definition), lib.rs:122 (mod), shadow.rs (import/caller/const-uses/doc/test).
- Definition: l0_span.rs:91 (const), :102 (fn). ONE definition.
- Import: shadow.rs:25 `use crate::l0_span::{L0_DMA_MIN, l0_span_allowed};`.
- Sole production caller: shadow.rs:1357 `if !low_l0_dma() || !l0_span_allowed(start, len)`
  inside try_open_low_l0_dma -> resolves to the verified fn.
- Const uses: shadow.rs:1553, :1646. Test import: :12928 (`use super::{...}`).
  Boundary test: :13140-13147 calls the production fn (admits end==2^32, refuses
  one-past/start-at-limit/below-floor/overflow). No verification-only twin in
  the production tree. (Mutant/spike copies live outside the worktree in
  l5-pb14-verify\ and verus-spike\, labelled harness artifacts, not production.)

## Risk F: erasure and overhead - CLOSED (my runs through the lock)

CARGO_TARGET_DIR = W\target-l5-w2 (shared, 3.9G, no second tree). Owner
L5-PB14-REVIEW. C: 26G free before (>20 floor).
- `cargo build -p victory-gpu`: EXIT 0, 5.17s, 50 lib warnings. ZERO warnings
  mention l0_span; ZERO unexpected_cfgs (build.rs check-cfg works). The 50 are
  pre-existing in untouched files.
- `cargo test -p victory-gpu --lib l0`: EXIT 0, 25 passed; 0 failed; 2 ignored;
  1326 filtered out. Includes
  `l0_dma_refuses_spans_outside_the_32_bit_reservation ... ok` and
  `the_span_rule_is_exactly_the_old_rule_for_a_whole_buffer_heap ... ok`.
- Erasure (my grep on the artifacts): rlib libvictory_gpu-2dab36fe...rlib
  (414 MB) and test exe victory_gpu-2567a63316c49ece.exe (39.7 MB):
  `l0_span_allowed` PRESENT in both; `span_ok_math` ABSENT from both;
  `boundary_witness` ABSENT from both.
- No runtime overhead: annotations are cfg-gated out / stub-erased (zero
  instructions in the emitted body), and the exec body is codegen-identical to
  the original (Risk B). The ordinary build IS unannotated.

## Risk G: scope discipline - CLOSED

- Diff = exactly 4 files, +118/-8: l0_span.rs +111 (new), shadow.rs +1/-8
  (import added; old const 4 lines + old fn 4 lines removed, nothing else),
  lib.rs +2 (`#[cfg(windows)] mod l0_span;` beside mod shadow, same platform
  gate), build.rs +4 (3 comment lines + `cargo::rustc-check-cfg=cfg(verus)`
  println; no other build logic touched). No unrelated production change.
- Lean UNCHANGED: no Lean file in the diff; lean dirs are outside the repo (no
  .git); key Lean mtimes (Refine.lean 21:56:40, Audit.lean 21:56:54,
  Limits.lean/Regression.lean 22:07:10, Ordering.lean 21:55:46) all PRECEDE the
  commit (22:25:18); `find -newermt commit` returns no Lean file.
- No other worktree modified: the repo has only 2 worktrees (main checkout
  mangrove-zero-copy-audit at 9207eb3, build-l5-pb14 at 8c2ad1e); main checkout
  status CLEAN; base branch codex/zero-copy-l0-span-audit still at 9207eb3.
- Not pushed: no remote branch contains 8c2ad1e; max/l5-pb14 has NO upstream.
- Not merged: only max/l5-pb14 contains the commit; base unmoved.
- No kit text, personal handles or local user paths in the committed code diff
  (scan for C:\, /Users/, gdkx, kit version, handles, known-*.bin: NONE). Commit
  author/committer Marsietiss noreply (the project public identity, allowed).
  Commit subject neutral.

## Risk H: external assumptions - CLOSED (audited)

1. Constants PROVEN, not assumed: the two `assert(... == literal) by(bit_vector)`
   hints (l0_span.rs:104-105) discharge in verification (part of the 5 verified).
   `1<<32 == 0x1_0000_0000` and `L0_DMA_MIN == 0x100_0000` are proved to the
   solver. The const value `16<<20` and type u64 are unchanged from the original.
2. u64 semantics = rustc u64 (1.98.1 production / 1.100.0 verification); spec
   arithmetic unbounded via `as int`; alpha = u64->int cast (total, injective on
   the u64 range). Correctly stated.
3. checked_add / wrapping_add carry vstd assume_specifications (TRUSTED UPSTREAM,
   part of the TCB, not re-proven here). Confirmed present in the bundled
   vstd.vir: checked_add (72 occurrences), wrapping_add (154). is_some_and: 0
   occurrences (absent), which is exactly why the match route was chosen. The
   vstd source tree is not extracted in the tool dir (only rlib + vstd.vir), so
   I confirmed the specs by symbol presence + behavior (checked_add verifies,
   the wrapping_add mutant fails), not by reading the literal spec text. Honest
   external assumption.
4. TCB: Verus VIR + bundled Z3 4.16.0 + rustc semantics + vstd specs. NO new
   `assume_specification` in the module (grep finds only comment mentions at
   :39,:49,:51, no declaration). Zero new axioms confirmed.
5. PB-6 OUTSIDE the predicate: confirmed by reading the caller
   (shadow.rs:1356-1365): it separately checks low_l0_dma() switch,
   buffer_has_gpu_ro, host(), try_open_low_l0_dma_on -> place_part. span_ok_math
   covers span arithmetic only. No silent assumption.
6. match==is_some_and rests on the std definition + the measured codegen alias
   (Risk B). Stated honestly.

No hidden assumption found. Nothing stated as proven that is actually assumed:
the vstd specs are explicitly labelled trusted upstream; the constants are
genuinely proved by hints; the cross-language spec tie is labelled inspection
(see UNKNOWN).

## Risk I: the L5 claim itself - correctly scoped, one labeling note

The note (sections 7-8) scopes the claim to `l0_span_allowed` ONLY at 8c2ad1e;
states `cargo verus verify` on the FULL crate was NOT RUN; excludes the caller,
PB-6, and any other function. I confirmed all of this. The note does NOT
overclaim crate/caller/subsystem L5.

What IS established: machine-checked refinement of the production
`l0_span_allowed` at 8c2ad1e: for ALL u64 start,len the exec fn returns exactly
`span_ok_math(start as int, len as int)` = (len >= 16 MiB && start+len <= 2^32
over unbounded int), the same statement as the Lean architectural SpanSpec. The
verified fn IS the production fn (no twin), codegen-identical to the pre-change
is_some_and body, ghost erased, ordinary build + tests pass, four must-fail
mutants + wrong-spec control fail semantically, boundary witness passes. This is
L5 for THIS function at THIS commit.

What is NOT established: L5 for try_open_low_l0_dma, PB-6 placement, the
allocation subsystem, or the crate; full-crate cargo verus (NOT RUN).

## Findings (severity, smallest fix)

1. LOW (note labeling, not code). The author's criterion table marks #7
   "PASS (process)". Criterion 7 IS the independent review, which was pending at
   handback; the author cannot self-pass it. Fix: relabel #7 "PENDING independent
   review" in L5-PB14-PRODUCTION-1.md. This review now satisfies it. No code
   change.
2. INFORMATIONAL (visibility). The const moved from shadow-private to `pub` in
   a private module (effective crate-only) and the fn from shadow-private to
   `pub(crate)`. This widens visibility crate-wide vs the old shadow-only. No
   runtime semantics change; required by the module move + the Verus open-proxy
   (documented at l0_span.rs:87-89). Acceptable; recorded for the integrator.
3. INFORMATIONAL (cross-language tie is inspection, not machine-checked). The
   Verus int spec and the Lean Nat spec are the same formula, tied by inspection
   (I compared them). Lean is UNCHANGED, so its `production_l0_span_allowed`
   obligation remains sorryAx/OPEN in Refine.lean; no Lean lemma ties span_ok_math
   to SpanSpec. This is the user's chosen split (Lean architectural, Verus
   refinement, spec-to-spec tie auditable by inspection). Label U_Lim for a
   machine-checked cross-language correspondence (not done, not claimed). Not a
   defect; criterion 3 holds via the Verus universal proof + inspected identity.
4. INFORMATIONAL (tooling). rustup `src` component not installed, so the literal
   std is_some_and source line was not read; identity rests on the measured
   codegen alias + runtime probe. vstd source not extracted; checked_add/
   wrapping_add specs confirmed via vstd.vir symbols + behavior. Sufficient.

No P0. No P1. Nothing that breaks a criterion or blocks merge.

## UNKNOWN / not established (labelled)

- `cargo verus verify` on the FULL crate: NOT RUN (author and reviewer). The
  claim is module-scoped. Crate-scale annotation effort unmeasured (I_Lim).
- Full-crate byte-identical binary annotated-vs-unannotated: NOT measured. Not
  needed: annotations are cfg-gated OUT of the ordinary build, and the module
  exec body is codegen-identical to the original (measured). Residual UNKNOWN.
- Machine-checked cross-language spec correspondence (span_ok_math <-> SpanSpec):
  NOT done; inspection-based (finding 3). U_Lim.
- Literal std is_some_and source and literal vstd checked_add/wrapping_add spec
  text: NOT read (components/source not present); confirmed by alias/probe and
  vstd.vir symbols/behavior respectively. The vstd spec correctness is trusted
  upstream (TCB), not re-proven.
- Verus on stateful/concurrent targets (PB-3/4/18): NOT RUN, out of scope.

## Reproduce (my runs)

```
# verification (verus by absolute path, cwd l5-pb14-review, toolchain 1.100.0)
V=W\verus-spike\tool\verus-x86-win\verus.exe
%V% --cfg verus --crate-type lib W\build-l5-pb14\crates\victory-gpu\src\l0_span.rs   (0, 5 verified)
%V% --cfg verus --crate-type lib W\l5-pb14-verify\mut_a_start.rs        (1, postcondition)
%V% --cfg verus --crate-type lib W\l5-pb14-verify\mut_b_strict.rs       (1, postcondition)
%V% --cfg verus --crate-type lib W\l5-pb14-verify\mut_c_wrap.rs         (1, postcondition)
%V% --cfg verus --crate-type lib W\l5-pb14-verify\mut_d_nofloor.rs      (1, postcondition)
%V% --cfg verus --crate-type lib W\l5-pb14-verify\ctrl_wrong_spec.rs    (1, postcondition)
%V% --cfg verus --crate-type lib W\l5-pb14-verify\boundary_witness.rs   (0, 1 verified)
%V% --crate-type lib <production l0_span.rs>   (1, verus_builtin not imported: cfg split real)
# codegen identity (single-file rustc 1.98.1, not cargo)
rustup run 1.98.1-x86_64-pc-windows-msvc rustc -O --crate-type lib --emit asm codegen_probe.rs
# ordinary build + tests (production 1.98.1, through the lock, shared target)
cd W\build-l5-pb14 ; CARGO_TARGET_DIR=W\target-l5-w2
python -I W\tools\lock.py run --kind build --owner L5-PB14-REVIEW -- cargo build -p victory-gpu
python -I W\tools\lock.py run --kind test  --owner L5-PB14-REVIEW -- cargo test -p victory-gpu --lib l0
```

My outputs kept in l5-pb14-review\ (review_*.out, codegen_probe_review.s,
prod_pub_inl.s, none_probe.exe). No branch edit, no merge, no push, no game, no
subagents, no background loops. All cargo through the lock; verus/single-file
rustc are not cargo. C: stayed above 20 GB.
