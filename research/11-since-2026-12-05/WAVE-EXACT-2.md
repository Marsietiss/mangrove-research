# WAVE-EXACT-2: max/wave-exact sent back (run 20261207-135010); unset / `chain` made identical to e80a63aa4

2026-12-07, Opus 5.5 (session a625ad56). No game launched. Worktree `W\build-wave-exact`,
branch `max/wave-exact`. Labels: MEASURED / CODE / GUESS; limits H_Lim / I_Lim / U_Lim.
Sources: notes graph first (graphify-notes: SHADER-XLATE-2 sec. 2 = the same class of fault, solved there for
`VICTORY_XLATE_FAST` by masking; SHADOW-SHIFT-1 = the flicker, found by MAX the same way), code graph for the key
path (`shader_cache.rs` build / translate_one, `pipeline/library.rs` name), the run logs. Kit: SILENT (no CP / GX /
LD / MEM / WT rule covers our cache key; nothing title-visible changes). Exa: not used (the question is our own
build script and our logs).

## Scope table

| id | status | evidence |
|---|---|---|
| S1 | done | Under `chain` the ONLY behaviour change of the merge was the translator cache key (MEASURED + CODE below). The lighting flicker is NOT the branch's (user's eye 14:01-14:11: same flicker on e80a63aa4 and 23994c296; 14:11 'you were right' after UNIFIED_BACK=0 live = SHADOW-SHIFT-1 class). The persistent-state route is closed (sec. 2). |
| S2 | done | a7a5cff80 + cfd771566: WAVE-DEP family keeps WAVE-EXACT-1's code out of the key; built `VICTORY_TRANSLATOR` d8c91110.. = e80a63aa4's; 2763/2763 compute programs identical under `chain` (must-fail controls pass / fail as they must); sec. 3. |
| S3 | done | `max/wave-exact` cfd771566 queued on the train (owner WAVE-EXACT-2); merges clean into integration a86c04e23 with the key unchanged; `dependent` opt-in; the cause in 135010's log: sec. 4. |

## 1. What run 135010 shows (S1)

- **Full cold shader cache, MEASURED.** `shaders from the cache and translated so far`: run 133533 (e80a63aa4)
  `hits=4382 misses=3`; run 135010 (e25d97134) `hits=0 misses=4426`. Only a cache miss prints the translation
  lines, and 135010 has them: 5x `RT chain wave-wide ... translated ... form=exact` (the chain five, the same exact
  form) and 14x `translated in an APPROXIMATE wave form`; 133533 has 0 of each (all hits).
- **Why, CODE + MEASURED.** `victory-gpu/build.rs` hashes every file of `victory-shader/src` and
  `victory-gpu/src/shader_cache.rs` into `VICTORY_TRANSLATOR`, the first part of every cache key. WAVE-EXACT-1
  edited `emit/mod.rs` (the `formed(..)` form recorder), `lower.rs` (two `pub(super)`), added `wave_dep.rs` /
  `wave_dep_tests.rs`, and refactored `translate_one`. The key, reproduced byte for byte by a script that mirrors
  both build scripts (checked against the real build output of e25d97134: `c21c0075..`, shader hash `7f80b4cb..`):
  e80a63aa4 / 8e3ae956c `d8c91110..` vs 21b443516 / e25d97134 `c21c0075..`. So `chain` and unset paid a full cold
  translation of every program. `rtchain::parse` taking `dependent` too changed nothing under `chain` / unset
  (its only caller is `rtchain::on`; the other readers of `VICTORY_RT_WAVE_WIDE` are the key (raw value, unchanged)
  and `RtWide::from_env` (maps both to Off, as before)). `wavedep::retake` returns at once off `dependent` (CODE).
- **Same programs ran, MEASURED + CODE.** The host pipeline library names a pipeline by blake3 of (kind, root
  signature, DXIL bytes, state) (`pipeline/library.rs` `name`). 135010 made 5 new pipelines and loaded 4911 from
  the library e80a63aa4's run saved: the cold translations gave byte-identical DXIL (else the names miss).
- **Frame time, MEASURED (frame lines > 500 draws, different routes, NO CAPTURE: user sessions).** 135010 by minute:
  51.4 / 41.1 / 50.1 / 42.0 / 42.5 ms in its first five minutes, then 37.8 / 39.0 / 37.4 / 39.5 (133533: 34-42,
  median 38.0). The warm relaunch of e80a63aa4 (run 140003) had median 40.5 ms. Draws dropped "without a host
  pipeline": ~1,000-2,000 a minute in every run (133533, 135010, 140003, 140455), not more in 135010. GUESS: the
  early slower minutes are the cold translation's CPU work; the run-level 42.7 vs 38.0 is within route-to-route
  spread (140003 on the old exe: 40.5).

## 2. Persistent state the branch's exe left (asked first by MAX)

- **Shader cache** (`bvh-runs\cache-0.4.5\shaders`): 135010 wrote ~4,400 entries under its own key (`c21c0075..`).
  e80a63aa4 never reads them: MEASURED run 140003 (e80a63aa4, right after) `hits=4315 misses=5` = its own entries.
- **Host pipeline library** (`pipelines\host-pipelines.bin`, saved by 135010 at 13:55, 610,340,526 bytes; loaded by
  140003 and later): yes, e80a63aa4 loads this file. CODE: an entry is found only by the blake3 name of its exact
  DXIL + root + state, so it can only give e80a63aa4 the pipeline e80a63aa4 would compile from the same bytes.
  135010 added 5 entries (`made=5`). It cannot swap a program (U_Lim only if the driver compiled identical input
  to different code, which nothing here suggests).
- Other files each run rewrites (`early-pipelines.txt`, `slow-pipelines.txt`, `host-samplers.txt`) are lists of
  names / samplers, not code.
- Verdict: the branch's exe left nothing that changes what e80a63aa4 draws. The flicker is SHADOW-SHIFT-1 class
  (UNIFIED_BACK=1), per the user 14:11.

## 3. The fix (S2) and the tests

Commit a7a5cff80 (fix) + cfd771566 (merge of integration 0fba0a84e into the branch; see sec. 4).
- `crates/victory-shader/xlate_mask.rs`: a second masked family next to SHADER-XLATE-2's XLATE-FAST: whole-line
  markers `// WAVE-DEP{` .. `// WAVE-DEP}` and DEP_FILES (`wave_dep.rs`, `wave_dep_tests.rs`); `split3` gives
  (keyed, fast, dep); `split` drops WAVE-DEP from both its parts, so the XLATE_FAST key is unchanged too.
- `victory-gpu/build.rs` / `victory-shader/build.rs` skip that code; victory-gpu hashes it (plus `src/wavedep.rs`)
  into `VICTORY_WAVE_DEP_SOURCE`, which `shader_cache::build` adds to the key only under `dependent`.
- `emit/mod.rs`, `lower.rs`, `shader_cache.rs`: every WAVE-EXACT-1 change is now an insertion inside a region:
  `translate_one` restored byte for byte (the retake call is a region after it reads the APPROXIMATE marker),
  `translate_form` / `host_wave_of` and lower's two functions reached through region wrappers.
- `tools/xlate_fast_keycheck.py` knows the family and masks both sides (before, a base that itself had regions
  always "differed").

Tests, MEASURED (logs `W\logs\wave-exact-2-*.log`):

| test | result |
|---|---|
| built `VICTORY_TRANSLATOR` (target build output) | `d8c91110..` = e80a63aa4's; shader hash `0e0edb56..` = e80a63aa4's |
| `xlate_fast_keycheck.py e80a63aa4` / `0fba0a84e` | SAME (57 keyed files); must-fail: vs e25d97134 3 files differ, exit 1 |
| victory-shader `wave_dep_code_is_outside_the_translator_key` (new; must-fail cases: an unmarked `formed(..)` is seen, nested / crossed markers are errors, a WAVE-DEP region never lands in the XLATE-FAST part) + `wave_dep` + `xlate_fast_tests::{bad_markers, outside}` | 5 passed |
| victory-gpu `wavedep` / `rtchain` / `shader_cache` | 8 passed |
| `chain_translations_same_as_e80a63aa4` (new, book `cache-0.4.5\pipelines\known-shaders.bin`, run 135010's translator switches, `chain`): merged `translate_one` vs a copy of e80a63aa4's, whole `HostShader` | **2763 of 2763 compute programs identical**; control: the chain five's narrow forms differ from the reference (passed) |
| same test under `dependent` (must-fail run, 4 programs) | FAILED as it must: 4 of 4 differ (8dd8d739 chain, ce2378e5, b7953a05, 0a5ecfee) |

Not covered: other stages than compute in the book comparison (the regions add no code to their paths except
the `formed` thread-local write: CODE); a launch (agents launch nothing; with the key equal, a launch under
`chain` reads the very cache entries e80a63aa4 made).

## 4. Re-hand-back (S3)

- Integration holds 21b443516 (merge e25d97134) and its revert (417ded50a). A plain merge of the branch would
  bring only the newest delta onto the reverted files (MEASURED: `git merge-tree` = 6 conflicts). So the branch
  now carries a merge of integration 0fba0a84e, resolved as integration's version of each file the branch touches
  plus the branch's whole diff from 8e3ae956c. Merging the branch into 0fba0a84e: clean, 14 files, key SAME.
- What run 135010's log shows the cause by: `shaders from the cache and translated so far hits=0 misses=4426`
  (133533: `hits=4382 misses=3`), plus the lines that print only on a cache miss: 5x `RT chain wave-wide ...
  translated` and 14x `translated in an APPROXIMATE wave form` (0 of each in 133533).
- Switch: `VICTORY_RT_WAVE_WIDE=dependent` (launch, opt-in); unset and `chain` identical to e80a63aa4 (same
  translations, same cache keys). Nothing to change in any profile.
