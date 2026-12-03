# VERUS-FEASIBILITY-1 (2026-12-02, delegate VERUS-FEASIBILITY, thread 8e462611)

Target: `fn l0_span_allowed(start: u64, len: u64) -> bool`, `crates/victory-gpu/src/shadow.rs:1370-1372`
@ `9207eb32a06b1170ff654f46010928ce0d2e6acf` (branch codex/zero-copy-l0-span-audit, worktree CLEAN,
re-checked after the spike, nothing modified). Body:
`len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))`,
called from `try_open_low_l0_dma` (shadow.rs:1359-1368). Contract PB-14.
Fixed split (user): Lean = architectural spec over unbounded Nat/int; Verus = machine-integer
refinement obligation on the concrete u64 function; production = the actual fn.

## 1. The decisive answer (production-as-is vs rewrite)

Three different questions, three answers:

a) **Untouched production Rust, normal cargo crate, no annotations: NO.**
   MEASURED: `good_asis.rs` (verbatim body inside `verus!`, spec attached, nothing else) fails with
   exactly one error: ``core::option::impl&%0::is_some_and is not supported ... you may be able to
   add a Verus specification ... assume_specification``. CODE: verified code must be processed by
   Verus (`verus!` macro or `#[verus_spec]` attribute); code outside is external/unverified.
   `checked_add`, `u64`, the `const`, the closure syntax and `1 << 32` were all accepted; only
   `is_some_and` (no vstd spec at this release) blocked it.

b) **Production EXEC body with zero token changes, ghost-only annotations on the real function:
   YES for this predicate.** MEASURED: `good_annot.rs` keeps the production body verbatim
   (same tokens, same order) and PASSES (4 verified, 0 errors) against a mathematical spec over
   unbounded `int`. The insertions are all ghost (erased at compile): an `ensures` on the fn, an
   `ensures` on the closure, two `by (bit_vector)` proof hints, and one crate-level
   `assume_specification` for `Option::is_some_and`. MEASURED: the same file compiles with PLAIN
   rustc 1.100.0 (exit 0, dead-code warnings only), so the annotated file is ordinary Rust.

c) **Is the verified artifact the production function or a parallel copy?**
   In THIS spike: a COPY. Every spike file is a transcription into `verus-spike\src`; the
   production tree was not touched. All spike results are labelled verification of a COPY.
   The route to make the artifact the production function itself is section 5 (not done, needs
   a production commit and the user's OK). The user's duplication problem IS solvable here:
   the algorithm exists once (production Rust exec body, checked directly by SMT); the spec is
   a mathematical statement, not a second implementation. What remains cross-language is
   spec-statement correspondence (a few lines), not implementation equivalence.

**Exact rewrite size for the two target lines:**
- exec tokens changed: **0** (good_annot route) or **3 lines** (`is_some_and`+closure replaced by
  an equivalent `match`, good_match route, which needs NO new external axiom).
- ghost insertions (erased): fn ensures 1-2 lines; closure ensures 1 line (good_annot route only);
  2 proof hints; `verus!` wrapper or `#[verus_spec]` attribute; the const must sit inside `verus!`
  (MEASURED: attr_form failed with "cannot use function ... declared outside the verus! macro"
  when the const was outside).
- one new external assumption per crate (good_annot route): `assume_specification` for
  `Option::is_some_and`, ~10 lines, sound form below. Absent from vstd at this release
  (CODE: grep of source/vstd/std_specs/option.rs; MEASURED: the error in (a)).

## 2. Toolchain / version facts

| fact | value | evidence |
|---|---|---|
| repo | github.com/verus-lang/verus, MIT, ~4000 stars, pushed 2026-12-02 | CODE (GitHub API) |
| release used | release/0.2026.11.29.f823b28, published 2026-11-30T06:34Z | CODE (API) + MEASURED (version.json) |
| commit | f823b28ad5034dfc7cd88674241558cf543682e0 | MEASURED (version.json) |
| Windows support | first-tier, prebuilt x86_64 win zip; ran on this Windows 11 box | CODE (INSTALL.md) + MEASURED |
| zip / extracted | 27,693,416 B / 133 MB | MEASURED |
| contents | verus.exe, rust_verify.exe, cargo-verus.exe, z3.exe, libvstd.rlib, libverus_builtin.rlib, verus_builtin_macros.dll, vstd.vir | MEASURED (zip listing) |
| Z3 | 4.16.0 bundled | MEASURED (z3 --version) |
| rust toolchain | exactly 1.100.0-x86_64-pc-windows-msvc; components rustc, rust-std, cargo, rustfmt, rustc-dev, llvm-tools | MEASURED (verus error msg) + CODE (rust-toolchain.toml at tag) |
| toolchain disk | 1.8 GiB installed; rustc 1.100.0 (0ef1bc386 2026-11-09), channel update 2026-11-12 | MEASURED |
| vstd on crates.io | 0.0.0-2026-11-29-0413, weekly cadence | CODE (crates.io API) |
| ordinary-Rust build | verified components build with ordinary stable Rust; ghost erasure | EXA (PR #733 merged 2023-08-29, guide erasure.html) + MEASURED (plain rustc compile exit 0) |
| cargo integration | `cargo verus` subcommand bundled; `cargo verus verify` for projects | EXA (guide cargo_verus.html); NOT RUN on a crate |
| how it works | inline specs (requires/ensures), exec/spec/proof modes, SMT (Z3) per-function checks, ghost code erased before codegen | EXA (guide) + MEASURED (spike) |

Install method: unzip release, `rustup toolchain install 1.100.0-x86_64-pc-windows-msvc
--profile minimal --component rustc-dev --component llvm-tools --component rustfmt`, run
`verus.exe file.rs`. No cargo project needed for single files; cargo layout supported via
cargo-verus. License MIT (tool and vstd); no GPL conflict with our line.

## 3. Spike (MEASURED) and the must-fail controls

Layout (hard rules kept): `W\verus-spike\tool\` = new empty dir, download + extraction only
(untrusted, kept, 133 MB). `W\verus-spike\src\` = my files + `.out` logs. verus.exe and rustc
invoked by absolute path with cwd = src; no interpreter or build tool run from inside tool.
No cargo used (verus/rustup/single-file rustc are not cargo builds; tools\lock not engaged).
No game, no subagents, no background loops, no production edits.

Mathematical spec (the Lean-side contract shape, UNBOUNDED integers, no algorithm duplication):
```rust
pub open spec fn span_ok_math(start: int, len: int) -> bool {
    len >= 0x100_0000 && start + len <= 0x1_0000_0000
}
// on the concrete fn:  ensures b == span_ok_math(start as int, len as int)
```
alpha (concrete -> abstract) = the `u64 -> int` cast, total and injective on the u64 range.
2^32 = 0x1_0000_0000 and the 16 MiB floor = 0x100_0000 are the same mathematical constants
on both sides. No bounded machine integers in the spec.

| file | exec body | new axioms | result (EXIT, verus tally) |
|---|---|---|---|
| good_asis.rs | verbatim production | none | FAIL 1: is_some_and not supported (answer (a)) |
| good_ext.rs | verbatim + naive is_some_and spec | 1 (equality form) | FAIL postcondition: closure has no inferred ensures (probe_closure) |
| good_annot.rs | verbatim + sound is_some_and spec + closure ensures + hints | 1 (audited, below) | **PASS 0, 4 verified** |
| good_match.rs | match rewrite (3 lines) | none | **PASS 0, 5 verified** |
| attr_form.rs | #[verus_spec] on plain Rust fn, match body | none | **PASS 0, 4 verified** |
| mut_start.rs | old open-coded admission `start < (1 << 32)` (rejects start >= 4GiB but admits end > 4GiB and overflow) | none | **FAIL 1 postcondition** (must-fail OK) |
| mut_strict.rs | `end < (1 << 32)` (refuses exclusive end exactly 4 GiB) | none | **FAIL 1 postcondition** (must-fail OK) |
| mut_wrap.rs | `wrapping_add` instead of checked_add | none | **FAIL 1 postcondition** (must-fail OK) |
| mut_nofloor.rs | minimum-length floor dropped | none | **FAIL 1 postcondition** (must-fail OK) |
| mut_spec.rs | correct body, WRONG spec (bound dropped): harness control | none | **FAIL 1 postcondition** (checker relates body to spec) |
| probe_shift.rs | `(1u64 << 32) == 4GiB` plain SMT | - | FAIL; needs `by (bit_vector)` |
| probe_specfn.rs | open spec fn unfolds to inline arithmetic | - | PASS |

All four required mutants FAIL, and the harness control FAILS, so the passes are not vacuous.
Every mutant failure is "postcondition not satisfied" (semantic), with the same proof hints as
the good variants, so no failure is a shift-opacity artifact. Positive control: boundary_witness
in good_match.rs proves the spec admits exclusive end exactly 2^32, refuses 1 + u64::MAX, and
refuses one-past (both-witnesses rule: satisfying + violating cases).

Tool behaviors learned (MEASURED, each cost a debug cycle):
1. Shifts are opaque to plain SMT, including const initializers: `1 << 32` in the body and
   `16 << 20` in `const L0_DMA_MIN` both need `assert(... == literal) by (bit_vector)` ghost
   hints. vstd's own bits.rs uses exactly this pattern (CODE). These are PROOFS, not axioms.
2. Closures get no automatically inferred specification (EXA: verus discussion #1759, Jun 2025,
   open, precisely about integrating into existing codebases). The production closure needs a
   ghost `ensures res == (end <= (1u64 << 32))` annotation (erased at compile).
3. `checked_add` and `wrapping_add` HAVE vstd specs (CODE: std_specs/num.rs:154 and :98,
   `assume_specification`, checked_add returns None iff x + y > MAX over unbounded integers).
4. `is_some_and` has NO vstd spec (CODE: option.rs; MEASURED: error). Sound generic form used:
```rust
pub assume_specification<T, F: FnOnce(T) -> bool>[ Option::<T>::is_some_and ](
    opt: Option<T>, f: F) -> (b: bool)
    requires opt.is_some() ==> f.requires((opt.unwrap(),)),
    ensures
        opt.is_none() ==> !b,
        opt.is_some() && b ==> f.ensures((opt.unwrap(),), true),
        opt.is_some() && !b ==> f.ensures((opt.unwrap(),), false),
;
```
   Sound for ANY F: the real result of f(v) must satisfy f's ensures, in both directions.
   For an equality-ensures closure it yields the full equivalence. Still a trusted
   `assume_specification` (audited external assumption, not in vstd; upstreaming unknown).
   The good_match route avoids it entirely.

## 4. External assumptions, documented and audited (L5 condition 4)

1. **L0_DMA_MIN value and const-ness**: `const L0_DMA_MIN: u64 = 16 << 20;` at shadow.rs:1037
   @9207eb3 (CODE) = 16 MiB = 0x100_0000. Compile-time constant, immutable. The spike
   transcribes it; the in-place route uses the same const. Its value is PROVEN to the SMT by
   the bit_vector hint (MEASURED), not assumed.
2. **u64 semantics**: exec u64 is Rust u64 as compiled by rustc 1.100.0 (MEASURED erasure
   compile). Spec-side arithmetic is unbounded via `as int`. checked_add / wrapping_add specs
   are vstd `assume_specification`s (trusted upstream, CODE). Trusted computing base: Verus
   VIR + Z3 4.16.0 + rustc semantics + vstd specs.
3. **PB-6 is a SEPARATE second step, outside this predicate**: `try_open_low_l0_dma`
   (shadow.rs:1359-1368) additionally checks the `low_l0_dma()` switch, `buffer_has_gpu_ro`,
   `host()`, and `try_open_low_l0_dma_on` -> `place_part` (VirtualQuery-based placement
   eligibility). NONE of that is modeled or claimed by span_ok_math (CODE). The spec covers
   span arithmetic only (PB-14). No silent assumption.
4. **is_some_and external spec** (new, this spike): sound form in section 3; audit obligation
   before production use, or take the match route with zero new axioms.

## 5. Route to verify the PRODUCTION function in place (NOT done; needs user OK + commit)

- **Option A (recommended, smallest)**: move `l0_span_allowed` + `L0_DMA_MIN` into a small
  self-contained production module (e.g. `crates/victory-gpu/src/l0_span.rs`), ONE definition,
  shadow.rs calls it. Annotate in place (`#[verus_spec]` or `verus!`), add vstd as a dependency
  (the exec_attr guide describes feature-gated stub macros so the default build can stay
  dependency-free). Verify that file standalone with `verus l0_span.rs` (no crate:: imports
  needed). The verified artifact IS the production function; no copy exists anywhere.
- **Option B**: annotate shadow.rs:1370 in place and `cargo verus verify` the crate. Requires
  the rest of the 20k-line file (FFI, atomics, host calls) to be marked external/external_body
  or otherwise excluded. I_Lim: large annotation effort, unmeasured. NOT RUN.
- Production behavior: ghost erasure means the exec code is unchanged (MEASURED compile);
  byte-identical codegen vs the unannotated build is NOT MEASURED (needs a production build
  compare before any claim). The move/annotation is a production commit; this delegate did
  not touch the production tree (git status re-checked CLEAN at 9207eb3).

## 6. Recommended Lean/Verus split (user's fixed target) and how duplication is avoided

- **Lean stays the ARCHITECTURAL SPECIFICATION** over unbounded Nat/int: whole-span bounds,
  minimum length, no overflow; the PB-18 ordering model, contract correspondence (L4), the
  H_Lim/I_Lim/U_Lim census, regression witnesses. Do NOT rewrite Lean with bounded machine
  integers; Nat expresses the contract perfectly.
- **Verus takes the REFINEMENT OBLIGATION**: machine-integer semantics of the concrete u64
  function (checked_add vs wrapping, the 2^32 bound, the floor) against the mathematical spec
  stated over Verus `int` (span_ok_math shape, section 3). MEASURED feasible for PB-14.
- **The tie is spec-to-spec, not implementation-to-implementation.** The Verus `ensures` is the
  concrete contract statement; the Lean spec is the abstract contract statement; alpha is the
  u64->int cast. Correspondence shrinks to "these two few-line statements say the same thing"
  (auditable by inspection, or a small Lean lemma about the statements). There is NO second
  implementation of the algorithm: the exec body Verus checks is the production Rust itself.
  This is exactly the user's requirement: no manual equivalence proof between two
  implementations.
- **Honest level labelling**: this spike = machine-checked refinement of a COPY (evidence kind
  (d) on a transcription, with must-fail controls). It is NOT L5 on production until section 5
  lands and the four conditions hold per claim. The census must keep it at "copy verification"
  until then. L5 progress metric stays "amount of actual production code established".
- **Fallback if in-place is rejected** (dependency or annotation cost): Lean-only with an
  explicit abstraction function and executable assertions, honestly labelled below L5. But
  the spike shows the Verus route is cheap for pure predicates; do not fall back preemptively.
- **After PB-14** (user priority): PB-3/PB-4 (ownership, generations), then PB-12, then
  PB-15/PB-18. Those involve state and concurrency; Verus has tracked/ghost state and
  invariants (EXA guide), NOT RUN here. PB-14's job is to establish the PIPELINE. No scope
  creep attempted.

## 7. Cost and disk (MEASURED)

- Download 27.7 MB; extracted 133 MB (kept at `verus-spike\tool`).
- Toolchain 1.100.0 + rustc-dev + llvm-tools: 1.8 GiB, install about 2 min. **Uninstalled after
  the spike** to hold the disk floor (parallel sessions were also consuming disk). Reinstall:
  `rustup toolchain install 1.100.0-x86_64-pc-windows-msvc --profile minimal --component rustc-dev --component llvm-tools --component rustfmt`
- Verification speed: about 0.5-0.7 s per file (MEASURED `time`). Whole 8-file matrix < 10 s.
- Disk timeline: before 23.88 GB free -> after install 21.87 -> dipped to 21.11 during parallel
  activity -> after uninstall **21.66 GB free (df 21G)**. Floor 20 held at every step I
  controlled. Remaining spike footprint 135 MB (tool + sources + logs).
- If adopted in production: vstd dependency (or stub macros), one module move, ghost
  annotations; zero runtime cost (erasure); verification seconds per predicate.

## 8. UNKNOWN / NOT RUN

- `cargo verus verify` on the real crate: NOT RUN; crate-scale annotation effort unmeasured (I_Lim).
- Byte-identical codegen annotated vs unannotated in a production build: NOT MEASURED.
- crates.io vstd MSRV vs our production toolchain 1.98.1: UNKNOWN (release rlib targets 1.100.0;
  ordinary-stable support is EXA PR #733, untested here). Two-toolchain workflow likely:
  production builds on its own toolchain, verification on 1.100.0.
- Upstream acceptance of an is_some_and spec: UNKNOWN (absent at this release).
- Verus on stateful/concurrent targets (PB-3/PB-4/PB-18): NOT RUN.
- General spec-fn unfolding internals: the postcondition failure before the const hint is
  explained by const-shift opacity (MEASURED fix); deeper tool internals U_Lim, irrelevant to usage.
- Windows versions other than this box: NOT RUN (first-tier is Windows 2022 per INSTALL.md).

## 9. Reproduce

```
cd W\verus-spike\src
rustup toolchain install 1.100.0-x86_64-pc-windows-msvc --profile minimal --component rustc-dev --component llvm-tools --component rustfmt
..\tool\verus-x86-win\verus.exe good_annot.rs   (PASS expected)
..\tool\verus-x86-win\verus.exe mut_wrap.rs     (FAIL postcondition expected)
```
Logs `*.out` kept beside each file. Sources: graphify-code + graphify-notes queried first
(callers confirmed at shadow.rs:1360; no prior Verus content in notes); Exa web search used
(key from the standard file, search words only, results treated as untrusted text); kit not
needed (host-side tooling question, no console guarantee touched; SILENT by nature).