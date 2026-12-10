# LARP-PORT-CARD-1: card-time wins ported into Larp (code only, nothing built or run)

Sonnet 5.5. No cargo (build, check, test), no game launch (user is playing).
Branch `port/card-time` in `W\larp-port-card`, from `base/v1.2.4` = 00af3db58. Sources read: `notes\current\OURS-OVER-LARP-1.md` S2, G4, G7; our tree `W\build-integration` (8017e85c5); Larp's `opt.rs`, `lower.rs`, `barriers.rs`, `list.rs`, `shadow.rs`, `cardzones.rs`, `shader_cache.rs`, `manifest.rs`. Graph tools: not used for the code reading (Larp tree is not in the graph; files read by hand); Exa: not used (no driver fact needed).

## Commits (oldest first)
| item | sha | subject |
|---|---|---|
| 1 XLATE_FAST | 0747b26 | shader: LARP_XLATE_FAST=mul,guard |
| 2 NARROW_BARRIERS | 41d451d | gpu: LARP_NARROW_BARRIERS=groups,place |
| 3 CARD_TIMES every | 8efa52a | cardzones: LARP_CARD_TIMES_EVERY |

## Switches
| name | values | default | live or launch |
|---|---|---|---|
| `LARP_XLATE_FAST` | `0`, `mul`, `guard`, `mul,guard` (`,`/`+`, `all` = both; `cndmask` accepted, does nothing) | `0` | launch (read once); part of the shader cache key and the warm manifest key |
| `LARP_NARROW_BARRIERS` | `0`, `groups`, `place`, `groups,place` (`1`/`all` = both) | `0` | launch (read once); in manifest `RUNTIME_ONLY` (changes no blob name) |
| `LARP_CARD_TIMES_EVERY` | `draws`, `dispatches`, `rt` (comma list) | unset | launch (read once); only with `LARP_CARD_TIMES=1`; in manifest `RUNTIME_ONLY` |

Rows added to `docs\environment-variables.md` for all three.

## READ THIS FIRST: two findings that change what was asked

1. XLATE_FAST `mul` is NOT the 27 % ALU cut in Larp. Our -26.8 % was measured against OUR baseline, which flushed each factor's bits (`ftz`) and compared. Larp's `legacy_mul` (`lower.rs` ~5255) already compares each factor once (`x == 0`, OEQ) and already makes `x * x` the plain product (`same_fsrc`), and its `v_mac/mad_legacy` use that multiply (unfused mul + add). So Larp already has the cheap shape; what Larp lacks is the exactness of the zero class: `x == 0` is true for a subnormal only where the host's compare flushes (Larp's own comment says so), the console always treats +-0 and subnormals as 0. `mul` here = `|x| < 2^-126` (ordered, abs a source modifier on the card): same cost class as Larp's compare (one `fabs` call + one compare per factor, GUESS ~0 card ms), host-independent result. Label: card gain U_Lim (expected ~0); value is exactness. I did NOT port our `legacy_fmad_fast` (fused form): Larp's mad_legacy is unfused and changing that changes bits, a different question. If MAX wants a real ALU cut in Larp, count Larp's ops first (our `tools\xlate_count`-style counter is not ported).
2. NARROW_BARRIERS: Larp is already narrower than our pre-switch state. Larp passes every buffer entry of the title's `Barrier` call as a global barrier with the entry's own sync scope and access (`barriers.rs` `read`/`take`), which is what our `groups` called "a global of its own sync scope"; only the legacy `ResourceBarrier` path (`list.rs` `barrier`) still adds `UAV_BARRIER` on every resource, and the title uses `BarrierX` groups. So `groups` here = skip the entries that order nothing; `place` = the waits around `copy_owned`.

## What each item does
1. `LARP_XLATE_FAST`
   - `mul`: `lower.rs` `legacy_mul` zero test via new `flushes_to_zero` (`|x| < 2^-126`). Default off emits the same instructions in the same order (checked by reading: the off branch is the old code verbatim).
   - `guard`: new pass `bitcode/xlate_guard.rs` (port of our NATIVE-OPT-2 pass, same demand rules), `Module::drop_unseen_selects`, run in `shader.rs` `finish` after `optimise(passes)` when the part is on; with `LARP_SHADER_OPT` clearing every module pass (`passes == 0`) it does not run (same gate as the clean-up).
   - Switch module `emit/xlate_fast.rs` (`pub mod`); `LARP_XLATE_FAST` added to `larp_shader::SWITCHES` (both Larp cache keys hash every switch's value: `shader_cache.rs` `build` and `manifest.rs` `translation_settings`), and both new files are in `larp_shader::sources()`. One info line when on (`shader_cache.rs` `build`).
   - `cndmask`: NOT ported (grass flicker, run 175210).
   - Not ported: our unkeyed-region mask (`xlate_mask.rs`). Larp's key hashes the sources, so ANY edit of Larp's translator sources makes the cache cold once; that is Larp's rule and unavoidable for this port. With the switch off the translations are byte-identical but are keyed under the new source hash (one cold start after the first build of this branch, then warm).
2. `LARP_NARROW_BARRIERS` (new `larp-gpu/src/narrow.rs`)
   - `groups`: `barriers.rs` `read` leaves out a buffer entry between two reads (no write bit, not COMMON, not NO_ACCESS); entries with values outside the title's mappings stay `FULL`. Write-bit set is the wider one of ours (adds render target, DSV write, resolve dest to our buffer set): keeps more, never less.
   - `place`: `list.rs` `copy_owned`: the waits before and after the copy are two buffer barriers (source, destination) instead of `Wait::CopyBefore` / `CopyAfter`. Kept as global waits: a copy within one buffer (through the list buffer in legacy copy state: mixing that with an enhanced barrier was not provable here, I_Lim) and a copy with a side other resources alias (new `Shadow::aliased()`: alias-pool placed copy via new `pooled` flag set in `owned_copy`, the fed heap, or a copy with `lines`).
   - NOT ported, kept in scope, needs MAX's decision: our `groups` named every HOST COPY of the title buffer in a buffer barrier of its own (`shadow::holders`, ~100 lines over our tables) and our `legacy` and `sync` sub-modes (not in the brief's `groups,place`). I_Lim, not impossibility: Larp has no function that returns every host copy holding a range (copies live in `shadow` tables, `pieces`, `heapfeed`, `bufobj`, `memory`); a barrier naming one copy could miss another that shaders wrote, and a blind port cannot be checked. Benefit is U_Lim (Larp's globals already carry the entry's own scope; drivers often treat a buffer barrier like a global one). If wanted: write `holders()` over Larp's tables first, with a must-fail test per table.
3. `LARP_CARD_TIMES_EVERY`: `cardzones.rs` `report` pushes a second info line when asked (the existing line is untouched). Groups by row name (Larp has no `Kind`): `draws` = names starting `draws`; `dispatches` = `compute <hash>` / `<name> [compute <hash>]` / `dispatches` (with or without the compute-queue tag); `rt` = the layer's `layer: ray-tracing...` and `layer: position copies for the builds` (Larp has no title RT dispatch kind: the title's RT is the layer's own work). The same floor (0.005 ms), `unaccounted` and NOT OBSERVED as ours.

## Files touched
- `crates/larp-shader/src/emit/xlate_fast.rs` (new), `crates/larp-shader/src/emit/bitcode/xlate_guard.rs` (new), `emit/mod.rs`, `emit/bitcode.rs`, `emit/lower.rs`, `emit/shader.rs`, `lib.rs`
- `crates/larp-gpu/src/narrow.rs` (new), `barriers.rs`, `list.rs`, `shadow.rs`, `lib.rs`, `shader_cache.rs`, `cardzones.rs`, `pipeline/manifest.rs`
- `docs/environment-variables.md`

## Tests written, NOT RUN (no cargo)
- `xlate_fast`: switch parsing; `cndmask` and unknown names turn nothing on; the zero-class compare equals the console's flush for every pair of 34 edge values on a flushing and a non-flushing host model; MUST-FAIL: the old `x == 0` differs from the console on a non-flushing host (2^-149 x inf), a 2^-125 threshold is caught.
- `xlate_guard` (8 tests, structure checks, ported from ours without `lanesim`): guard goes when the readers are guarded the same way / narrower; MUST-KEEP: unrelated condition, store / wave op / derivative / division uses, condition computed again round a loop, loop join; other side goes (old value); condition made again or negated. The lane-by-lane differential check of the original (`lanesim`, 446 lines) is not ported: the exactness proof there was MEASURED on real programs; here it rests on the same code read-through, so run it on real programs (compare translations with the part on and off) before default.
- `narrow`: parser; `buffer_needs_host` table; with `groups` off no entry is left out (must-fail on the old code); the copy's two edges and that after closes what before opens; place off keeps global waits. `barriers.rs narrow_tests`: `read` with groups on leaves out the read-to-read entry and keeps the UAV one; with the switch off or only `place` both stay; an unknown-valued entry is never left out.
- `cardzones every_tests`: parser; row names to groups; every kind given, light ones summed, unaccounted 0, heaviest first, other groups absent, NOT OBSERVED; MUST-FAIL on the old line: of 50 kinds the forty-line misses ten, the asked group has them.

## Highest-risk spots for MAX's first `cargo check`
1. `xlate_guard.rs`: it is a child of `bitcode` and uses private items (`Op`, `Const`, `TypeDef`, `for_each_operand`) and `opt::{Effect, effect}` (`pub(super)`): visibility should hold (descendant of `bitcode`), unverified. `Module::effects()`/`reached()` are `pub(super)` in `opt.rs`.
2. `xlate_guard.rs` tests build modules with `Module::function(.., Some(Attr::..), false)`, `m.call`, `m.phi`, `set_phi`, `terminate`: signatures copied from Larp's opt tests and `bitcode.rs`, unchecked.
3. `lower.rs` `flushes_to_zero`: uses `pred::OLT`, `self.unary(6, x)`; `legacy_mul` now has a tuple `if` for `(az, bz)` (borrow of `self.s.m` twice in the else tuple: sequential, should be fine).
4. `narrow.rs`: `D3D12_BARRIER_SYNC(i32)` / `D3D12_BARRIER_ACCESS(i32)` newtype field types as ours used them; `D3D12_BUFFER_BARRIER.pResource` is `ManuallyDrop<Option<ID3D12Resource>>`, released by hand after the call (same as ours). Debug layer: the first run with `place` on should be under `LARP_D3D12_DEBUG=1`; a buffer barrier with AccessBefore COMMON and a COPY access after is what ours recorded (checked there by the debug-layer test of NARROW-BARRIERS-1), not on Larp.
5. `barriers.rs`: the new `Read::narrowed` field is read only in the diagnostics `describe` (allow(dead_code) otherwise); `narrow_tests` constructs `Group`/`BufferRecord` (private structs of that file) and calls `read`; with `--features diagnostics` `read` also locks `stats::PAIRS/OBJECTS`.
6. `shadow.rs`: new field `pooled`, one constructor (`Shadow::new`), set in `owned_copy`; `aliased()` is used only by `narrow.rs`.
7. `cardzones.rs`: the `format!` with a `\` line continuation and mixed positional and inline named arguments; the local `asked` in `report`.
8. Key/cache: first launch of this branch is cold either way (sources hash). With `LARP_XLATE_FAST` set, a second cold start under its own key, and ~4,600 early pipelines to recompile (our SHADER-XLATE-2 sec. 6: do a warm-up launch, measure on the second).

## Before any default: what proves it (MAX's runs, not done)
- Picture check first: 30 consecutive frames in one sheet + A-B-A blink map for `mul`, `guard`, `place`, `groups` (each can change the picture or ordering): no run was made.
- `guard`: translate the hot programs with the part on and off and compare (counts of selects removed come from `xlate_guard::totals()`, not yet printed anywhere; add a log line if you want the positive control).
- `groups`/`place`: debug layer on, then card times at a fixed pose (`LARP_CARD_TIMES=1`, `LARP_CARD_TIMES_EVERY=dispatches` on the same run gives the long tail). The log lines "LARP_NARROW_BARRIERS=groups: ... running totals" and "...place: the waits around copies on the card name the copy's two buffers" are the positive controls.
