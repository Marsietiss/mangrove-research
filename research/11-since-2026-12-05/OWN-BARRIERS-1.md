# OWN-BARRIERS-1: a 32-lane form for 6b82bc7d CS_CollectTriangles_Meshlets (Opus 5.5; 2026-12-07; no game run, nothing pushed)

Branch `max/own-barriers` (from max/drop-truth b96d5723a), worktree `W\build-own-barriers`. Switch `VICTORY_OWN_BARRIERS=0|1`
(launch only; default unset = the old translation byte for byte and the old `VICTORY_TRANSLATOR` key). Ported from Larp
(CNF, GPL-3.0-or-later, a8d0dee: `emit/by_hash.rs` OWN_BARRIERS, `by_hash/own_barriers.rs`, `emit/lower.rs` `wave_local`
and `Lower::new`); credit: Larp. Labels: MEASURED / CODE / KIT / GUESS.

## Why 6b82bc7d had no form (CODE + MEASURED, DROP-TRUTH-1 S2)
CS_CollectTriangles_Meshlets is 1024 threads = 16 console waves with 32 KiB of LDS. Its append (0x394c-0x3c04) crosses
32-lane halves (`s_ff1_i32_b64` of EXEC, `v_mbcnt`, `s_bcnt1_i32_b64`), and it has an LDS read and write in one lane-branch
region, so our translator kept `WaveSize(64)` and the 5080 refused the pipeline (0x80070057).
Our "local waves" form (each host wave of 32 on its own) already existed for the allocation idiom, but only with a
reservation on a BUFFER counter; this program reserves on an LDS counter (`ds_add_rtn_u32` on dword 1), and the local
form still put group barriers around every LDS access, which cannot stand where not every lane runs.

## What was ported (CODE, all in WAVE-DEP regions / files: unset keeps the translator key)
- `victory-shader/src/own_barriers.rs` (new): the table (6b82bc7d22016cb5 -> 8187 dwords: the program's own arrays end at
  dword 8187, Larp's reading of the console code is in the file), the switch, a thread-local "current entry" set by
  `emit::translate` from the container's BLAKE3 (the log hash) only when the switch is on.
- `emit/lower.rs` `wave_local`: with an entry, `ds_add_rtn_u32` of the wave's total by the first lane is the idiom's
  reservation (Larp lower.rs:1403 and its step rule).
- `emit/lower.rs` `Lower::new`, only as local waves with an entry: LDS cut to the entry (8187 + the host waves' own count
  dword = 32,752 bytes, under the host's 32 KiB); no barriers or meetings added around LDS accesses (`split_lds` off); no
  exchange dwords (host waves on their own exchange nothing). The program keeps its own three `s_barrier`s.
- `emit/mod.rs`: nothing new in the form order: the existing exact local-waves step (`local waves (idiom)`) now takes it.
- `victory-gpu/src/shader_cache.rs`: `VICTORY_OWN_BARRIERS=` joins the key only when set, with the WAVE-DEP source.
- `xlate_mask.rs` DEP_FILES + `own_barriers.rs`, `own_barriers_tests.rs`; `wave_dep_tests` count 2 -> 6 (it was already
  stale at 2 after DROP-TRUTH-1's two files) and `own_barriers` added to the names that must not appear in keyed text.

## Semantics vs the console (KIT + CODE)
- KIT (GDKX 10.0.26100.9661; graphify-kit "Wave64 mode", "LDS Intrinsics"; archive GDKX-WAVE64.md): wave64 is the console
  default; a wave64 is issued as two 32-lane halves; `s_barrier` syncs the waves of a group; the kit itself warns that
  compute code using cross-lane operations or LDS may not be safe as wave32. The order in which waves (or lanes) receive
  the old values of an LDS atomic is not stated (SILENT); `WaveSize` is not a Series feature.
- What the program relies on (Larp's reading, CODE): between its barriers every LDS dword one lane writes and another
  reads is touched only by atomics or by one lane alone; so its own barriers keep every order it needs with each host wave
  running alone. The append: each host wave (half a console wave) reserves its own count on dword 1; every kept triangle
  still gets one slot of its own in the group's range and the group's total is the same. Different from the console: the
  ORDER of triangles inside the range (a console wave's 64 lanes are no longer contiguous). The console's 16 waves race
  for dword 1 too, so the order across waves is not fixed there either. A consumer that depends on the order within one
  console wave: none known. GUESS: draw order of these triangles changes only ties of equal depth.
- Contract (docs\contracts): no GX/CP/MEM/LD/WT rule covers shader wave or LDS semantics: SILENT. Kept: the title's
  dispatch now runs at all (today it is silently not run, which is the violation DROP-TRUTH-1 named).

## Tests (through tools\lock; results below)
Commit **9843dc36b** on `max/own-barriers` (one commit). All through `tools\lock`, module filters only.
- MEASURED `cargo test -p victory-shader --lib -- own_barriers wave_dep_code_is_outside`: **7 passed** (switch parse,
  table, entry restore; the LDS counter is the idiom only when listed (must fail without the entry: `wave_local`
  refuses); the checker sees a dropped half-wave append / a slot taken twice / a wrong count (must-fail cases);
  the lane test; `wave_dep_code_is_outside_the_translator_key`, which now counts 6 WAVE-DEP files and treats
  `own_barriers` / `OWN_BARRIERS` outside a region as a leak).
- MEASURED lane test `own_barriers_half_wave_append_matches_the_console_wave` (`--nocapture`): a console wave64 program
  of 128 threads (2 console waves = 4 host waves) with the meshlet collector's append shape: clear the counter in LDS,
  `s_barrier`, the threads below s0 append themselves with `s_ff1_i32_b64` / `v_mbcnt` / `s_bcnt1_i32_b64` /
  `ds_add_rtn_u32` / `v_readfirstlane_b32`, store t + 1 at their slot, `s_barrier`, thread 0 stores the counter.
  Lowered as local waves with the entry: **wave 32**; ran on the **RTX 5080** for s0 in 128, 100, 64, 40, 33, 31, 1, 0,
  4 dispatches each: counter = kept count, every kept thread in exactly one slot, nothing past it, every time.
  WARP refused the pipeline ("The parameter is incorrect"), so the 5080 is the only device; the test fails when no
  device takes it (no vacuous pass).
- MEASURED book test `drop_truth_refused_six_fit_32_lanes_wave_wide` over the played programs
  (`rel045-dev2-check\cause-b1-rev\bvh-runs\cache-0.4.5\pipelines\known-shaders.bin`, `VICTORY_LDS_BOUNDS=1
  VICTORY_LDS_LOOP_ATOMICS=1`):
  - without the switch (control): 6b82bc7d as played wave [64, 64] -> refused by a 32-lane card, `runs false
    (expected false)`; 1 passed.
  - with `VICTORY_OWN_BARRIERS=1 VICTORY_CODE_SPLICE=1`: **6b82bc7d as played wave [32, 32], approx None, form
    `local waves (idiom)` (taken on the "without early-outs" form), DXIL 58,248 bytes -> runs true (expected true)**;
    all six refused programs now run on the 5080; 1 passed. The other five are not touched by this switch (`owned false`).
- CODE: the keyed text (outside WAVE-DEP regions) of lib.rs, emit/mod.rs, emit/lower.rs and victory-gpu
  shader_cache.rs is byte-identical to the base b96d5723a (regions stripped as `xlate_mask::split3` does): unset =
  the same `VICTORY_TRANSLATOR` key, no cold cache.
- 6b82bc7d is not on canonical.json v2's PROGRAM_REPLACE list (checked 20:5x): our translation is the one that runs.
- NOT DONE: whether `dxil.dll` was found for the lowering tests' validation (not checked); the 5080 driver accepted
  the lane test's pipeline. The real 1024-thread program has not run on the card (no inputs offline): MAX's run.

## S2: arm lines for MAX
Switch table: `VICTORY_OWN_BARRIERS` | launch | `1` = on, anything else / unset = off | default unset (off).
Recipe = DROP-TRUTH-1's: the play profile + `VICTORY_DROP_REASONS=1 VICTORY_WAVE_TOO_WIDE=1 VICTORY_CODE_SPLICE=1`
**+ `VICTORY_OWN_BARRIERS=1`**. It changes the translator key: the first launch with it translates the WAVE-DEP
family cold; leave load time out of any timing.
Expected log lines:
- `shader translated stage="compute" hash=6b82bc7d22016cb5` and **no `host pipeline refused ... [compute
  6b82bc7d22016cb5]`** (today one per launch, MEASURED runs 193929 / 195354 / 200847).
- no `wider waves than the device: translated again hash="6b82bc7d22016cb5"` (its played form is 32 lanes already).
- `drops by reason`: no `dispatch refused` segment (0.0). Note: in run 200847 (both DROP-TRUTH fixes on) there was
  already none after 6b82bc7d's refusal: MEASURED, the title did not dispatch it in that run's windows.
When it binds: created on demand, not at load (MEASURED: 18:12:12 UTC, about 3.5 min into run 200847). It belongs to
the title's `vfx_triangleClip` set (with CS_DefragHeap 02384a60; GDKX-WAVE64 family C): a culling / compaction pass
that keeps a meshlet mesh's visible triangles, writes their indices into a range of an index buffer and the draw's
arguments (thread 0, 0x3c1c-0x3cb0) for an indirect draw. **Culling path, not RT** (no structure, no ray query; CODE,
from Larp's reading of the console code). Which scene: GUESS, VFX clipped onto meshes (decals / effects); no
per-program dispatch counter exists to name it. If it dispatches, the triangles it collects are drawn where nothing is
today: 30-frame sheet per CLAUDE.md in a window where it binds.

## Scope
| id | status | evidence / blocker |
|---|---|---|
| S1 | done | port behind `VICTORY_OWN_BARRIERS=1` (9843dc36b); book test: without -> 6b82bc7d formless (expected), with -> `local waves (idiom)` [32, 32] exact, runs on the 5080 (MEASURED); lane test on the RTX 5080: the half-wave append gives the console's result for 8 s0 x 4 (MEASURED); must-fail checker + idiom-refused-without-entry cases pass; unset keeps the translator key (CODE) |
| S2 | done (arm lines; awaits MAX's run) | recipe + expected lines above; 6b82bc7d created on demand ~3.5 min in and not dispatched in run 200847's windows (MEASURED); meshlet triangle culling/compaction for an indirect draw, not RT (CODE); scene GUESS |

Recommendation (not a scope change): Larp's table also lists CS_CollectTriangles (6832a9da, same layout),
CS_BuildProjDecalTrailVertexBufferFromNodes (1d434307) and ...ProjectionBoxInstances (3b02415f); none is in our
refused set today, so none was added; each needs only a table row (and a book-test check) if it shows up refused.
