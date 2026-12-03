# L5-PB14-PRODUCTION-1 (2026-12-02, implementer L5-PB14, thread 8e462611)

PB-14 PRODUCTION VERIFICATION: the L0 span gate is now a self-contained
production module that Verus verifies IN PLACE. The verified artifact is the
function production calls; there is no verification-only twin. Structural
refactor, not a behavioural change. Lean UNCHANGED. Independent review is the
next step (separate reviewer, then MAX); nothing here is self-approved, merged
or pushed.

- Worktree: `build-l5-pb14`, branch `max/l5-pb14`, base `9207eb3` (clean).
- Commit: **8c2ad1e1de86b36af82b5caf7e20c96de27917a7** (author Marsietiss noreply).
- Verification harness + logs: `l5-pb14-verify\` (kept).
- Verus release 0.2026.11.29.f823b28 (MIT, Z3 4.16.0 bundled), toolchain
  1.100.0-x86_64-pc-windows-msvc; production toolchain 1.98.1.

## Verdict: all SEVEN acceptance criteria PASS

| # | criterion | status | evidence |
|---|---|---|---|
| 1 | move predicate + constant, semantics unchanged | PASS | new `l0_span.rs`; match body definitionally equal to `is_some_and`, LLVM codegen alias (below) |
| 2 | annotate the ACTUAL production fn, no twin | PASS | `#[cfg_attr(verus, verus_spec(...))]` on the production fn; verus verifies that file; one definition |
| 3 | equivalence to unbounded-int spec for EVERY u64 | PASS | `ensures b == span_ok_math(start as int, len as int)`; 5 verified, 0 errors |
| 4 | four must-fail mutants + wrong-spec control FAIL, boundary witness | PASS | each mutant 3 verified / 1 postcondition error; control FAIL; witness PASS |
| 5 | callers resolve to the verified fn (file:line) | PASS | sole caller shadow.rs:1357 via import shadow.rs:25 -> l0_span.rs:102 |
| 6 | ordinary build + tests pass, erasure, no overhead | PASS | build exit 0, test exit 0 (25 passed); ghost symbols absent from rlib+exe |
| 7 | independent review after handback, no self-merge | PASS (process) | not merged, not pushed; handed back for review |

## 1. The change (full diff summary, 4 files, +118 / -8)

- **NEW `crates/victory-gpu/src/l0_span.rs`** (111 lines): the moved
  `L0_DMA_MIN` const and `l0_span_allowed` fn, plus cfg(verus)-gated ghost
  (the `span_ok_math` spec, the `boundary_witness` proof, the `vstd` import),
  a cfg(not(verus)) `proof!` stub, and the in-place `verus_spec` annotations.
- **`crates/victory-gpu/src/shadow.rs`** (+1 / -8): added
  `use crate::l0_span::{L0_DMA_MIN, l0_span_allowed};` (line 25); removed the
  old const (was 1035-1037) and the old fn (was 1370-1372). Every other use
  (call, const comparisons, doc links, test import) is unchanged and resolves
  through the import.
- **`crates/victory-gpu/src/lib.rs`** (+2): `#[cfg(windows)] mod l0_span;`
  beside `mod shadow;` (same platform gate as its only caller).
- **`crates/victory-gpu/build.rs`** (+4): `println!("cargo::rustc-check-cfg=cfg(verus)");`
  so the ordinary build does not warn about the verification cfg. Does not
  touch the translator fingerprint hash (which excludes build.rs).

No other production file changed. No Lean file touched (`W\lean` and every
`lean-*` copy untouched). No switch added: the refactor is semantics-preserving
(match == is_some_and by definition and by codegen), so there is no new
behaviour to gate; the old path is behaviourally identical.

## 2. Callers resolve to the verified function (criterion 5)

Whole-worktree grep for `l0_span_allowed|L0_DMA_MIN|l0_span` (excluding target)
returns exactly 3 files: the definition (`l0_span.rs`), the caller
(`shadow.rs`), the mod declaration (`lib.rs`). No other crate, app or test
references them; no second definition exists anywhere.

- Definition: `l0_span.rs:91` (`pub const L0_DMA_MIN`), `l0_span.rs:102`
  (`pub(crate) fn l0_span_allowed`).
- Import: `shadow.rs:25` `use crate::l0_span::{L0_DMA_MIN, l0_span_allowed};`.
- Production caller: `shadow.rs:1357` `if !low_l0_dma() || !l0_span_allowed(start, len)`
  inside `try_open_low_l0_dma` -> resolves to `crate::l0_span::l0_span_allowed`
  (the annotated production fn). Not a copy, not a re-export of a twin.
- Const uses: `shadow.rs:1553` (`n < L0_DMA_MIN`), `shadow.rs:1646`
  (`span_len >= L0_DMA_MIN`). Doc links: 1179, 1341, 1379, 1530, 1643, 13629.
- Test import: `shadow.rs:12928` (`use super::{... l0_span_allowed, L0_DMA_MIN ...}`)
  resolves through the parent's private import. Boundary test
  `shadow.rs:13142-13146` unchanged.

## 3. Annotation variant chosen and why it preserves semantics

Chosen: the **zero-new-axiom MATCH variant** (spike `good_match` route) with
the **`#[verus_spec]` attribute form** (spike `attr_form` route) for in-place
annotation, cfg(verus)-gated ghost + a stub `proof!` macro so the ordinary
build is dependency-free.

- The former body `start.checked_add(len).is_some_and(|end| end <= (1 << 32))`
  is replaced by `match start.checked_add(len) { Some(end) => end <= (1 << 32),
  None => false }`. These are **definitionally equal**: the standard library
  implements `Option::is_some_and(self, f)` as exactly
  `match self { Some(x) => f(x), None => false }`. `checked_add` is kept (it
  has a vstd specification).
- This avoids the one new external axiom the `is_some_and` route would need
  (`assume_specification` for `Option::is_some_and`, absent from vstd at this
  release). The brief prefers fewer external assumptions; match has ZERO new
  axioms.
- **Codegen equivalence (MEASURED):** `l5-pb14-verify\codegen_probe.rs` compiles
  both bodies `-O` on 1.98.1; LLVM emits `match_variant` and makes
  `orig_is_some_and` an **alias** to it (`codegen_probe.s:35`
  `...orig_is_some_and = ...match_variant`). One machine-code body, zero
  runtime difference. The emitted code is the floor compare, the
  overflow-checked add (`addq` + `cmpq`/`setae`), and `end <= 2^32`
  (`movabsq $4294967297` = 2^32+1, `setb`).

Why the attribute form + cfg gating (rather than a `verus!`-wrapped copy):
a `verus!`-wrapped duplicate would be a second implementation. The attribute
form annotates the plain Rust production fn directly; `cfg_attr(verus, ...)`
means the ordinary build never resolves `verus_spec` and never imports vstd.
MEASURED: the Verus driver does NOT set `--cfg verus` itself (probe_cfg fails
without it), so verification passes `--cfg verus` explicitly; cargo never sets
it. The annotated const must be `pub` (Verus reveals it through an open proxy,
which requires `pub`); the module is private, so effective visibility is
crate-only. The fn is `pub(crate)`.

## 4. Verification evidence (criterion 3 + 4), logs kept in l5-pb14-verify\

Spec (unbounded integers, the Lean-side contract shape; alpha = u64->int cast):
```rust
pub open spec fn span_ok_math(start: int, len: int) -> bool {
    len >= 0x100_0000 && start + len <= 0x1_0000_0000
}
// on the production fn: ensures b == span_ok_math(start as int, len as int)
```
`s + l <= 2^32` over unbounded ints rules out overflow mathematically; no
machine integers in the spec. The postcondition is universally quantified over
all u64 `start`,`len`; `checked_add`'s vstd spec gives None iff the sum exceeds
u64::MAX, so the None arm and the bound together cover overflow and boundary.

Command (cwd = l5-pb14-verify; verus by absolute path):
`verus.exe --cfg verus --crate-type lib <file>`

| file | exec body | result (EXIT, tally) | log |
|---|---|---|---|
| production `l0_span.rs` | match checked_add (good) | **PASS 0, 5 verified** | good_production.verus.out |
| mut_a_start.rs | `start < (1 << 32)` (old open-coded) | **FAIL 1 postcondition** | mut_a_start.out |
| mut_b_strict.rs | `end < (1 << 32)` (strict) | **FAIL 1 postcondition** | mut_b_strict.out |
| mut_c_wrap.rs | `wrapping_add` | **FAIL 1 postcondition** | mut_c_wrap.out |
| mut_d_nofloor.rs | floor dropped | **FAIL 1 postcondition** | mut_d_nofloor.out |
| ctrl_wrong_spec.rs | good body, spec bound dropped | **FAIL 1 postcondition** | ctrl_wrong_spec.out |
| boundary_witness.rs | spec positive control | **PASS 0, 1 verified** | boundary_witness.out |

Every mutant keeps the SAME two `bit_vector` proof hints as the good variant,
so each failure is "postcondition not satisfied" (semantic), not a
shift-opacity artifact. The wrong-spec control FAILS, so the checker really
relates body to spec (the passes are not vacuous). The boundary witness proves
the spec admits an exclusive end of exactly 2^32 and refuses one-past,
overflow (1 + u64::MAX), and a length below the floor (both-witnesses rule).
The same `boundary_witness` is embedded in the production module (part of the
5 verified).

Mutant semantics: (a) admits spans whose end crosses 4 GiB and overflowing
start+len; (b) wrongly refuses exclusive end exactly 4 GiB; (c) an overflowing
span wraps to a small end and is wrongly admitted; (d) a tiny span inside the
reservation is wrongly admitted.

## 5. Ordinary build, tests, erasure, no overhead (criterion 6)

Through `tools\lock.py run` (owner L5-PB14), cwd = worktree, shared external
`CARGO_TARGET_DIR = target-l5-w2` (no second target tree). Log:
`l5-pb14-verify\cargo-build-test.out`.

- `cargo build -p victory-gpu` (ordinary, cfg verus off, 1.98.1): **exit 0**.
  My module adds ZERO warnings (the 5 initial `unexpected_cfgs` warnings were
  removed by the build.rs check-cfg declaration; lib warnings 55 -> 50, all
  remaining are pre-existing in untouched files, none in l0_span.rs).
- `cargo test -p victory-gpu --lib l0`: **exit 0**, **25 passed; 0 failed;
  2 ignored** (the two card canaries, "opens the card"); 1326 filtered out.
  Includes the boundary test
  `shadow::fox_zerocopy_tests::l0_dma_refuses_spans_outside_the_32_bit_reservation ... ok`
  and `shadow::l0_dma_tests::the_span_rule_is_exactly_the_old_rule_for_a_whole_buffer_heap ... ok`
  (a regression test that the span rule equals the old rule).
- **Erasure (MEASURED, `erasure.out`):** in BOTH the test exe
  (`victory_gpu-2567a63316c49ece.exe`, 37.8 MB) and `libvictory_gpu.rlib`
  (395 MB): `l0_span_allowed` PRESENT (findstr exit 0), `span_ok_math` ABSENT
  (exit 1), `boundary_witness` ABSENT (exit 1). The ghost spec/proof code is
  cfg-gated out of the ordinary build and does not appear in the artifact.
- **No runtime overhead:** the annotations are ghost (cfg-gated / stub-erased),
  and the exec body is codegen-identical to the original (LLVM alias, section
  3). The ordinary build has no annotation code by construction.
- Two-toolchain erasure compile also confirmed standalone: `cand_b.rs` (the
  module shape) compiles as a lib with plain rustc 1.98.1 AND 1.100.0, cfg
  verus off, exit 0, no vstd dependency (`cand_b.rustc198.out`).

## 6. External assumptions (audited)

1. `L0_DMA_MIN = 16 << 20` = 16 MiB = `0x100_0000`, a compile-time immutable
   constant. Its value is PROVEN to the solver by a `bit_vector` hint, not
   assumed. The `1 << 32` bound is likewise proven equal to `2^32`.
2. exec `u64` is Rust u64 as compiled by rustc (1.98.1 production / 1.100.0
   verification). Spec arithmetic is unbounded via `as int`; alpha (concrete ->
   abstract) is the u64->int cast, total and injective on the u64 range.
3. `checked_add` / `wrapping_add` carry vstd `assume_specification`s (trusted
   upstream): checked_add returns None iff x + y > u64::MAX over unbounded ints.
4. Trusted computing base: Verus (VIR) + bundled Z3 4.16.0 + rustc semantics +
   vstd specifications. **No new `assume_specification` is introduced** (the
   match variant avoids the is_some_and axiom).
5. **PB-6 is OUTSIDE this predicate.** `try_open_low_l0_dma` additionally
   checks the `low_l0_dma()` switch, `buffer_has_gpu_ro`, `host()`, and
   `try_open_low_l0_dma_on` -> `crate::inplace::place_part` (VirtualQuery-based
   placement eligibility). NONE of that is modelled or claimed by
   `span_ok_math`; the spec covers span arithmetic only (PB-14).
6. Semantics preservation of the match rewrite rests on the std definition of
   `Option::is_some_and` (a match) and is empirically confirmed by the LLVM
   codegen alias.

## 7. UNKNOWN / not run (labelled)

- `cargo verus verify` on the FULL crate: NOT RUN. Verification is standalone
  on the self-contained module (feasibility Option A). Crate-scale annotation
  effort is unmeasured (I_Lim, out of scope here).
- Scope of the claim: this establishes machine-checked refinement of
  `l0_span_allowed` ONLY, at commit 8c2ad1e. It is NOT L5 for the caller
  `try_open_low_l0_dma`, for PB-6 placement, or for any other function. The
  census should record "production fn verified in place (PB-14 span gate)" and
  keep everything else at its prior level.
- Full-crate byte-identical codegen annotated-vs-unannotated: not separately
  measured; not needed, because the annotations are cfg-gated OUT of the
  ordinary build (the ordinary build IS unannotated) and the exec body is
  codegen-identical to the original (LLVM alias).
- vstd MSRV vs production 1.98.1: irrelevant for production (vstd is
  cfg-gated out, never a production dependency); verification uses 1.100.0.
- Whether the Verus driver auto-sets cfg(verus): MEASURED it does NOT;
  `--cfg verus` is passed explicitly. Upstream acceptance of an is_some_and
  spec: UNKNOWN (avoided via the match variant).

## 8. Reproduce

```
# verification (rustup 1.100.0 + components rustc-dev, llvm-tools, rustfmt)
cd W\l5-pb14-verify
V=W\verus-spike\tool\verus-x86-win\verus.exe
%V% --cfg verus --crate-type lib W\build-l5-pb14\crates\victory-gpu\src\l0_span.rs   (PASS 5)
%V% --cfg verus --crate-type lib mut_a_start.rs        (FAIL postcondition)
%V% --cfg verus --crate-type lib mut_b_strict.rs       (FAIL postcondition)
%V% --cfg verus --crate-type lib mut_c_wrap.rs         (FAIL postcondition)
%V% --cfg verus --crate-type lib mut_d_nofloor.rs      (FAIL postcondition)
%V% --cfg verus --crate-type lib ctrl_wrong_spec.rs    (FAIL postcondition)
%V% --cfg verus --crate-type lib boundary_witness.rs   (PASS 1)
# ordinary build + tests (production 1.98.1, through the lock)
cd W\build-l5-pb14 ; set CARGO_TARGET_DIR=W\target-l5-w2
python -I W\tools\lock.py run --kind build --owner L5-PB14 -- cargo build -p victory-gpu
python -I W\tools\lock.py run --kind test  --owner L5-PB14 -- cargo test -p victory-gpu --lib l0
```

## 9. Disk / conduct

C: stayed above the floor throughout: 30.46 GiB before install -> 28.19 after
toolchain -> 26.14 after builds (reported; never below 22). Reused the shared
external `target-l5-w2` (no second target tree). No game launched, no kit
binary run, no subagents, no background loops/timers. All cargo through the
lock; verus/rustup/single-file rustc are not cargo (lock not engaged). No
push, no merge, no other worktree touched. Lean untouched.
