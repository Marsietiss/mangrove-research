# NATIVE-OPT-3: `VICTORY_XLATE_FAST=cndmask`, the v_cndmask_b32 stage (Opus 5.5, acct 2, 2026-12-07 16:34-17:25)

Branch `max/native-opt3` eaede32bd (worktree `W\build-native-opt3`, from integration 48d562e1f; 3 commits: 506db59ae stage, fea516ebf the switch-list test, eaede32bd paired plants). Queued on the merge train with `VICTORY_XLATE_FAST=mul,guard,cndmask`. Data: `notes\current\NATIVE-OPT-3.counts\`.

## Answer

The user asked whether cndmask "needs instruction code" and would work only on this card. No:
- the stage changes the DXIL we write, so it works on any card;
- SASS was only ever a way to predict profit, and card time decides that instead.

What other translators do (Exa, untrusted, checked against the pages; ideas only, no code taken):
- shadPS4 (GPL-2.0) `V_CNDMASK_B32` = `Select(GetThreadBitScalarReg(reg), src1, src0)`.
- anyps5 `ExecMask.cpp`: a thread bit plus a validity tag per SGPR; the word is extracted only when no valid thread bit exists.
- XCL (`docs/wave64-on-wave32.md`, "Masks read lane by lane"): a mask read only through the lane's own bit is never made whole.

**Our lowering already did all three.** Structurisation keeps every mask as the lane's own bit: a BDD over lane atoms (`structure.rs` `Bools`). It builds the whole word only for masks read as numbers (`Structured::active`, ballots).

The remaining cost was something else:
- `v_cmp` leaves 0 outside EXEC, so the mask is `exec & cmp`;
- the selector therefore lowered the whole EXEC conjunction, one `and i1` per nested condition;
- in 982f3ccc that is 894 ands for 201 selectors.

**Built: `cndmask`.** The selector is the mask restricted to the lanes that run the instruction, using Coudert-Madre `restrict` to the care set `reach[b] & guard`. Why that is exact:
- every lane that enters block b satisfies `reach[b]`;
- a lane outside EXEC keeps its old register value through the write guard (`write_placed`), where `reach & guard == reach & exec`;
- lanes that don't enter the block never run the instruction;
- so the select's value is used only on the care set, and on it the restricted selector equals the mask: the same register in every lane.

The restricted selector:
- depends on no atom the mask did not depend on;
- is taken only where it lowers to fewer operations.

It applies to the `v_cndmask_b32` selector and to the carry-in of `v_add/sub/subrev_co_ci_u32`. Same failures as before: every atom the old selector needed is still requested.

Code:
- `crates/victory-shader/src/emit/xlate_cndmask.rs` (unkeyed): a private BDD per program, restrict, the per-lane lowering memo keyed by the paired form's `upper`, and admission counts;
- hooks in `lower.rs` are `// XLATE-FAST{ }` regions taken only when the bit is set.

**Static effect: these are DXIL instruction counts, not card time.**

| program (ms in 152826) | program host ALU `mul` → `mul,cndmask` | cndmask host ALU | selectors narrowed / all |
|---|---|---|---|
| 982f3ccc (0.086) | 5512 → 4598 (-16.6 %) | 1132 → 220 | 198 / 201 |
| 2dc364df (0.433) | 3388 → 3280 (-3.2 %) | 233 → 125 | 87 / 98 |
| 34fb51b8 (0.452) | 2235 → 2155 (-3.6 %) | 174 → 94 | 81 / 81 |
| 8bbcbda6 (0.632) | 5544 → 5484 (-1.1 %) | 181 → 121 | 68 / 85 |
| c7feccae / bc6ca78d / cf7a9d32 / 915ed81e | -1.5 / -1.2 / -0.2 / -1.0 % | 171→112 / 174→114 / 26→19 / 184→123 | |
| 940c2635 / f0c91b4d | -2.8 / -1.1 % | 259→145 / 253→211 | |
| 9991e29f / a53a7977 / 5a51983c / 2fe07814 | -10.2 / -5.6 / -8.9 / -6.2 % | 537→180 / 2214→629 / 3293→662 / 2654→643 | (fixed-size / fetch-bound kinds) |
| all 33 hot programs | 269,766 → 249,218 (-7.6 %) | 29,569 → 9,413 | 6,370 narrowed; selector i1 ops 52,370 → 627 |

On top of `mul,guard` the per-program deltas are the same within a few instructions (`cndmask-book-1.txt`).

Expected card effect (GUESS):
- NVIDIA folds i1 logic into predicate ops (PLOP3), so part of this was never on the card;
- the most-reduced kind, 982f3ccc, costs 0.086 ms in all;
- the long-loop kinds are fetch-bound;
- guess: 0.02 to 0.1 ms a frame. Only the card arm says.

## The arm for MAX (one launch per value; user 16:46: warm up, then one 60 s window)

`VICTORY_XLATE_FAST=mul,guard,cndmask`:
- It has its own shader-cache key, so give it one warm-up launch first.
- The `mul,guard` key changes after this merges, because the new files feed the set-switch hash: each set value is cold once. The unset key stays the same.
- Compare against the ledgered `mul,guard` arm at the same pose (`ledger.py seen --switch VICTORY_XLATE_FAST=mul,guard`). Launch `mul,guard` itself only if no ledgered number exists (user 12-06: no baseline runs).
- Settings: `VICTORY_CARD_TIMES=0` (card busy) and `victory_gpu::pipeline=info` added to `VICTORY_LOG`; without it the positive control is NOT OBSERVED.

Lines to read:
- **Positive control:**
  - `VICTORY_XLATE_FAST: cheaper translations ... on: mul (exact), guard (...), cndmask (exact: selectors narrowed to the lanes that run them)`;
  - `VICTORY_XLATE_FAST=cndmask: selectors narrowed to the lanes that run them, so far lowerings=… selectors=… narrowed=… unaccounted=0` (cache misses only).
- **The answer:** card busy, and the per-kind `card times per frame ... every kind of title dispatches` lines for 8bbcbda6, 982f3ccc, 2dc364df and 34fb51b8, from a stamped launch.
- **Negative control:** 191ecaed and 6d7fe774 are replaced by Larp in game. Our translation of them changes (-14 % / -5 % ALU), but their card ms must not move.

## Tests (module tests only, all through tools\lock)

- **UNIT** = MEASURED. Run 1 (`unit-1-failed.txt`, exit 101) failed one test: `the_switch_reads_its_list` still expected `cndmask` to be idle. That test was changed in fea516ebf. Re-run (`unit.txt`, exit 0): `cargo test -p victory-shader --lib xlate_ -- --skip card::` = 18 passed, 0 failed, 3 ignored. The card tests had passed in run 1 (skipped in the re-run because this change does not touch them). Passing tests include:
  - `restrict_agrees_on_the_care_set`: 7 functions over 5 atoms, every assignment; restrict adds no atom; must fail: the negation is caught on the care set;
  - `cndmask_is_a_part_of_its_own`: the parse; `1` does not include it;
  - `outside_the_regions_nothing_names_the_switch`.
- **CHECK** = MEASURED (`check-gpu.txt`, exit 0): `cargo check -p victory-gpu`, which includes the log line.
- **KEY** = MEASURED: `python -I tools/xlate_fast_keycheck.py 48d562e1f` = "57 keyed files compared with 48d562e1f: SAME" (`keycheck.txt`, exit 0). Must fail: against e25d97134, "3 differ" (`keycheck-mustfail.txt`, exit 1).
- **BOOK** = MEASURED (`cndmask-book-1.txt`, exit 0): `xlate_cndmask_book` on the 33 hot programs, 32 lanes each in `lanesim`. Write-calls, stores, atomics and branches are compared in order.
  - `mul` vs `mul,cndmask`, and `mul,guard` vs `mul,guard,cndmask`: **0 programs whose lanes differ**.
  - Programs with 0 narrowed selectors give identical DXIL (9146291b, 04be1ad6).
  - Admission: `unaccounted` = 0 in every program. Totals: narrowed 6,370; same 487; costlier 2; no_site 0; over_budget 0.
  - Planted faults in narrowed selectors, unpaired: negated (the other arm) caught in 19 of 62; top atom taken as set (one bit flipped where it is clear) caught in 5 of 62. The test requires both > 0. An uncaught plant sits where the 32 simulated lanes never reach a lane that reads the change.
- **PAIRED** (the game's wave-pairs form, two console lanes a thread, each with its own memo):
  - On the 5 tester-list programs (191ecaed, 65de113e, 71883e40, be6ce5d8, 922e1d0e): 0 differ, 5,070 narrowed. But **no plant is seen in these programs, paired or unpaired**: 0 of 25 paired, 0 of 20 unpaired (`cndmask-book-paired.txt`). Alone, that run would be a vacuous pass.
  - Positive control (`XLATE_PAIRED_ALL=1`, `cndmask-book-paired2.txt`, exit 0): the paired form forced on 5 programs where it takes (17af15c4, 731a3917, a53a7977, c89f7bd3, cf7a9d32). Result: 0 differ, 1,202 narrowed; planted negated caught 5 of 15, top atom 3 of 10.

## Sources, per source

- **graphify-code** (first): `graphify explain lower.rs::boolean`, which gave the 11 callers and the lane-mask lowering. Then read by hand at the lines it gave: `valu_op` `v_cndmask_b32`, `guard` / `write_placed`, `structure.rs` `Structured::{reach, guards}` / `edge` (a wide branch adds no lane fact) / `Bools::given`, and `paired.rs` `swap_lanes`.
- **graphify-notes**: NATIVE-OPT-2 (counts, guard stage, the U_Lim this answers), SHADER-XLATE-2 sec. 3 ("needs a mask-bit reuse across blocks") and the XLATE_FAST mechanism.
- **Exa** (search words only; untrusted): shadPS4 `vector_alu.cpp`, anyps5 `ExecMask.cpp`, XCL `wave64-on-wave32.md`. They confirmed that the thread-bit pattern is what our structuriser already does. No code was ported: shadPS4 is GPL-2.0, ideas only; XCL was not needed, so no provenance entry.
- **Kit**: not used (shader-internal; contract SILENT; results bit-identical).

## Scope

| id | status | evidence / blocker |
|---|---|---|
| S1 | done | `cndmask` stage built behind `VICTORY_XLATE_FAST=cndmask` (CNDMASK=2, not in `1`), commits 506db59ae/fea516ebf/eaede32bd. Per-lane thread bit already present (BDD); new part = selector restricted to `reach & guard`; word extracted only where read whole (unchanged). Exact by construction + book (0 differ). Default off = keyed source SAME; own cache key only when set |
| S2 | done | book differential 33 programs, both arm pairs, 0 differ; plants caught 19/62 + 5/62 unpaired, 5/15 + 3/10 paired (positive control); unit 18/0, check-gpu exit 0, keycheck SAME (must-fail 3 differ); all through tools\lock |
| S3 | done | `max/native-opt3` eaede32bd queued (`mul,guard,cndmask`); this note; WORKBOARD line; arm + lines + negative control above; target dir deleted after hand-back |
