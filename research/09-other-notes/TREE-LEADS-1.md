# TREE-LEADS-1: what is left for the one-frame tree/seabed vanish, ranked (research only: no run, no build, no code change)

2026-12-01, MAX-agent (read-only). Work root W. Labels on every claim: **KIT** (kit 10.0.26100.9661, own words), **MEASURED** (a log line,
recording or binary on disk), **CODE** (read in the worktree named), **READ** (someone else's code/diff, untrusted), **EXA/T** (a tester's
number quoted in a scout note, untrusted), **GUESS**.

Sources used, per the rule, and what each gave:
- **graphify-notes** (MCP): `wave64 / folded / twin` -> `VICTORY_WAVE_FOLDED`, `folded_tests.rs`, `twin.rs`, the GDKX-WAVE64 board line; no
  note joined the vanish to the fold backend, so this file does. CLI greps of `WORKBOARD.md`, `MAX-*.md`, `SCOUT-INTEL.md`, `scout-applied\*`
  for WAVE_FOLDED / TWIN / LATE_WAIT_LISTS / "trees missing" gave the history quoted below.
- **graphify-code** (MCP, `docs/graph/src-current`): `emit_forms()`, `emit()`, `paired()`, `widen()`, `emit_program()` at
  `crates/victory-shader/src/emit/mod.rs`; lines then re-read in `build-sectionmb` (the tree the freezebatch exe came from).
- **graphify-kit** (MCP, `[kit-dir:29a184b6]`): "[REDACTED: kit quote]", "Wave64 mode", "D3D12_INDIRECT_ARGUMENT_TYPE",
  and (through `archive\2026-11-30-root\GDKX-WAVE64.md`, GDKX findings in our own words) the cross-lane intrinsic set. KIT statements below.
- **Exa**: MCP is down. Not needed and not used: the only web fact this question turns on (the 5070 tester's WAVE_FOLDED A/B) is already
  quoted verbatim in `scout-applied\2026-12-01_1826_scout.md` and `SCOUT-INTEL.md`, and the HTTP fallback would only re-read the same text.

---

## Q1. Our WAVE_FOLDED: default, code path, and what =0 would do

**Answer, short: our tree does not have the feature at all.** `VICTORY_WAVE_FOLDED` names a *backend* (fold.rs), not a flag on an existing
form; the backend was added upstream on 2026-11-28..29 and **no branch of ours has it**.

- CODE: `git log --all -- crates/victory-shader/src/fold.rs` lists 8f0a0c248 "wave64 programs folded exactly onto 32-lane hosts
  (VICTORY_WAVE_FOLDED, on)", 5c262d7b2, 47acb8c31, and 05d1c5641 "a wave64 compute program is folded before the wave-wide and approximate
  forms (**foliage flickered** from an empty shader cache)". `git branch --contains` those commits: only `up/4526` and
  `remotes/trustno1/main` (plus gurvan/pr remotes). Not `main`, not `exp/exp2-patches`, not `max/cull-count`, not `dev/0.4.5-dev.1`,
  not `mangrove/main` (`git cat-file -e <branch>:crates/victory-shader/src/fold.rs` -> absent on every one).
- MEASURED, binary: `strings -a rel045-dev2-check\freezebatch\play-coolfox\victory.exe | grep -c VICTORY_WAVE_FOLDED` = **0**;
  the same on `cullrb\play-coolfox\victory.exe` = 0; on `up4526\play-coolfox\victory.exe` = **2** (it has the switch and
  `VICTORY_WAVE_FOLDED_ONLY/_SKIP`, and also `VICTORY_SAFE_SINGLE_WAVE`, which our line lacks too).
  => In the freezebatch exe (env unset, or set to anything) **the variable is never read**: the exe is permanently in upstream's
  "folding off" state.
- CODE (build-sectionmb, `emit/mod.rs` ~830-975): for a wave64 compute program our translator tries, in order: exact forms; the
  AlphaCBPPPC split; `paired` (when `wave_pairs_on()`, i.e. the water two or `VICTORY_WAVE_PAIRS_ONLY=tester`); "without skips"; the
  wave-wide form only if `VICTORY_WAVE_WIDE=1` or the container is in `VICTORY_WAVE_WIDE_ONLY`; then **`local waves (APPROXIMATE)`**, and
  last `local waves (APPROXIMATE, any mask)`. There is no exact 64-lane form between "without skips" and APPROXIMATE. The freezebatch env
  sets `VICTORY_WAVE_PAIRS_ONLY=tester` and `VICTORY_WAVE_WIDE_ONLY=6871d6e4b3ac9a10,926c46bab3b86bd6,a10179ab7eda0dc3,369cbe906ea72764,2cc4c197ee29e291`
  — five containers, and **`55679a0547649d0b` (CS_Tree_BatchCull) is not among them** (MEASURED, `...\bvh-runs\20261201-192941...\env.txt`).
- KIT: the console runs compute in 64-lane waves by default, as two 32-lane halves issued separately; the cross-lane intrinsics (ballot,
  count-below-lane, read-lane, read-first/last-lane, LDS atomics) are defined **over 64 lanes**; a wave32 form needs the title to ask for it
  (dispatch flag), and the title never asks. So a "local waves (APPROXIMATE)" lowering — each 32-lane half acting as a wave of its own — is
  not the console's semantics wherever a program uses one of those ops. (GDKX-WAVE64.md, same kit, our words.)
- T (scout 1826, pick 1; DoubleD17, RTX 5070, from #2185): "**WAVE_FOLDED=0 gives 87/300 one-frame artifacts incl. 'trees missing for one
  frame', default 0/300**". That is the same card class as ours, the same symptom word for word, and an A/B on one exe.
- What =0 vs default does, therefore: default (folded) runs each console lane pair inside one host wave with 64-bit masks kept exact, so a
  ballot/count/first-lane read over 64 lanes is right; `=0` (and, for us, "no backend") leaves such a program on the approximate form, where a
  cross-64 reduction covers only half the lanes — a cull can then compute an empty or half population instance list for that dispatch, and the
  batch draws nothing **for that frame**; the next frame's cull is right again.
- Fit to our symptom: one frame, trees (and plausibly the seabed, drawn through its own cull), present at 32 and 256 lists, untouched by
  PRESENT_DRAIN / SWEEP_FIRST / CARD_STEPS / THIN_THREADS / INDIRECT_BATCH — every one of which changes *our* ordering, none of which changes
  the translated shader. **Not explained by it:** the exact "2 game frames after look-away-and-back" (n=2 in TREE-VANISH-2 §8): the fold
  story is view-dependent (which batches exist) but carries no 2-frame constant. GUESS: after a look-away the batch counts change enough to
  cross the "not a multiple of 4 / second batch" boundary, which is when an approximate cross-64 result hurts.

**Verdict for Q1: our freezebatch exe runs the cull programs through the fold-less translator; whether the tree cull itself lands on the
APPROXIMATE form is NOT yet proven (CODE shows the path exists, no log names the form of a named program). That is the one cheap thing to
measure before porting anything.**

---

## Q2. LATE_WAIT_LISTS 256 vs 96 vs 64 vs 32

- CODE (`host.rs:4129-4190`, `late_most()`): it is **one number: how many of our host lists may be in the air** (submitted, not yet settled)
  before the submitting thread settles, or before the relay's `relay_wait(WHY_MOST)` waits for landings. It sizes nothing, orders nothing,
  and is read fresh at every submission and every relay look; a lower value forces more settles inside a frame, a higher one lets more of the
  frame overlap and holds dynamic descriptor slots, upload memory and scratch longer.
- **Our "256" is 512 in effect**: `VICTORY_SETTLE_ROOM=1` doubles it (`late_most()` = asked x 2). MEASURED in the freezebatch env
  (`LATE_WAIT_LISTS=256`, `SETTLE_ROOM=1`). So every arm we call "256" has been run at twice the testers' 256, above `LISTS_LOCKED_MAX` (32),
  which is why `VICTORY_LATE_WAIT_LISTS_UNLOCK=1` was needed to set it at all.
- T (MagroDaniel, 3070, #2185): stretched/one-frame artifacts 64: 0/100, 96: 2/100, 256: 3-5/100. T (bemfaviva, 4090): within-frame overlap
  of up to 256 lists is clean; N+1 recorded while N runs is clean; `PRESENT_DRAIN=1` 0/6,913 frames at 256.
- How it *could* produce a 2-frame look-away delay: only by letting frame N+1's submissions (or their landings) get far enough ahead that the
  title reads a buffer the card has not landed yet — i.e. a cross-frame effect. MEASURED: that road is closed on our build. mix6
  (`PRESENT_DRAIN=1`): "every flight of ours settled before the next frame" (drain line, 32 of 32 frames, 7.4 ms waited at the present) and
  the user still saw the vanish; and the vanish is also seen at 32 lists. So the cap is not the discriminator on our rig, and the testers'
  64/96/256 thresholds are about *their* tree, not ours.
- Consequence: a `LATE_WAIT_LISTS=32` (effective 64) arm would not answer the tree question and re-runs a judged direction (32 was the safe
  default and is the current non-experimental setting). Do not spend a run on it.

---

## Q3. What is left, and what "343/343" says

### 3.1 The 343/343 line, read exactly
MEASURED (run 200133, `tree-sweep-ready\bvh-runs\20261201-200133...\victory.log`, 18:15Z window; 20:10 board line):
- `first translated is not first submitted (VICTORY_SWEEP_FIRST): 25 of 25 frames' first lists asking (...) frame=48107 threads=8` —
  in **every** frame the list translated first is not the list submitted first. Board shorthand "343/343" = the same over 343 frames.
- In the same window, mode 2 still **gave the pass to the first list asking, 1.00 a frame, `given elsewhere ... 0.00 (late)`, `begun by none
  0.00`, `waits that gave up 0.00`, `translated before their pass was begun 0.64-1.04`**.
- What that implies: (a) the default (mode 0/1) really does carry the frame's heap refresh in a list that is not first in submission order —
  the CP-A25 hole is real and universal, ~1 list a frame reads the heap before the pass; (b) but **mode 2 closed exactly that and the flicker
  stayed** (user eye, 20:10). So heap-pass order, as measured, is *not* the cause. The residue mode 2 leaves ("not guaranteeing the first
  consumer always gets the refresh" — CODEX note) is ~0.6-1.0 lists a frame that were *translated* before the pass began; translation does not
  read the heap (steps are carried at submit), so that residue is small and unproven, not a free pass for the hypothesis.

### 3.2 The mechanisms still standing (all within-frame or landing-side; nothing cross-frame)
1. **Translated form of the cull/visibility programs** (Q1). Nothing in any run so far has changed it; it is the only actor that is identical
   across all the arms that failed. CODE + KIT + T above.
2. **The cull's output is read by us before the card's own result exists.** Our clamp reads the args from the title's host copy at list record
   time and writes the records into our scratch; `ExecuteIndirect` then reads our scratch (CODE, `draw.rs` `batches()`/`execute_indirect`,
   `indirect.rs`). If the frame's cull dispatch has written the args on the card and we read the host copy **that same frame**, the records are
   last frame's — unless the cull wrote them through a path we track. TREE-VANISH-2 §7 found the vanish frame is the first/second frame in
   which `CS_Tree_BatchCull_ImposterOnly` runs again after 2-4 frames absent: a frame in which a buffer is *rewritten after a pause* is
   exactly when a stale copy shows. KIT: a UAV barrier is required between two dispatches with a data dependency; that is the title's obligation
   on the console, and our emulation of "the bytes the later dispatch reads" is the copy-back/refresh policy (`unified_back`, `wc_no_back`).
3. **Copy-back by class never lands the bytes.** MEASURED config: `UNIFIED_BACK=0`, `WC_NO_BACK=2`, `WC_NO_BACK_MIN_KB=256`. CODE
   (`wcnoback.rs`): under =2, shader writes into a card copy of a title buffer that lies whole in write-combined memory and is >= 256 KB
   long **stay on the card and are never landed in title memory**; the module header states this is not the console's contract and is only
   safe where the title's CPU does not read those bytes. If the cull's visibility/args buffer is such a buffer and the title reads it, the
   read is stale by however long ago the GPU last wrote it — which after a look-away is "the view before". The user's own observation fits the
   *family* (0.4.5-exp: "flicker REDUCED" with `WC_NO_BACK=2` — i.e. landing policy does move this number), but reduced is not gone.
4. **Refresh left out under in-flight writes (TREE-VANISH-1 5a, `shadow.rs` `update_around`)**: the cull declares the whole 174 MB heap as
   GPU-written, so the refresh of the list it reads can be skipped while anything is in flight. MEASURED (TREE-VANISH-2 §5): the left-out
   share is 0.78-0.96 in *every* frame, so that counter cannot discriminate; the cull readback (202452) sampled 2-3 calls a frame and flagged
   only the sampling artifact.
5. **The title's own 2-frame pipeline (H2/H3 in TREE-VANISH-2 §8)**: the title reads a card-written visibility result 2 frames late by its
   own design; nothing of ours is then wrong and nothing of ours can fix it — except that our emulation has to *give* it the console's bytes,
   which is 3 again. This is the residual if 1-4 all fail.

Excluded by evidence, do not re-open without new data: TWIN_EXACT / null raw twins (MEASURED `raw twins ... made per frame ...: 0` in every
freezebatch log line, and TREE-VANISH-1's trace: twin = None on this host, NVIDIA 1M-view cap), cross-frame list overlap (drain), list order
(sweep-first ready-only), INDIRECT_BATCH, THIN_THREADS, CARD_STEPS.

---

## Q4. Ranked candidates, each with the arm it needs

Judged-config check first (`ledger.py seen` needs `--exe`; grepped `WORKBOARD.md` and `ledger\verdicts.jsonl` for the switch names instead):
`VICTORY_WAVE_FOLDED` never appears in a board run line (no port, no verdict); `VICTORY_WAVE_WIDE_ONLY`/`PAIRS_ONLY` are launch values in the
current launchers, never judged for the tree (pairs judged for water); `VICTORY_WC_NO_BACK=2` judged by eye for stretch/picture, **never** as a
tree-vanish A/B; `VICTORY_PRESENT_DRAIN`, `SWEEP_FIRST`, `CARD_STEPS`, `THIN_THREADS`, `INDIRECT_BATCH` are judged (ruled out) — not proposed.

### A. Fold-less translator: the tree cull may run the APPROXIMATE form  (top pick)
| what | how |
|---|---|
| switch/config | (A1, falsifier) none — run `rel045-dev2-check\up4526\play-coolfox` (MEASURED: has fold + SAFE_SINGLE_WAVE; upstream Series S, own save `data-up4526`). (A2, probe) `VICTORY_WAVE_WIDE_ONLY` += `55679a0547649d0b` on our exe, launch only. (A3, real fix) port fold.rs + emit hook + `SAFE_SINGLE_WAVE` from `up/4526` (design + refute per CONDUCTOR; 3-4 files, shader-visible, needs an eye run and a must-fail lane test each). |
| what answers it | A1: user eye on the same look-away move (trees on/off for one frame over ~10 reps), recorder on; no host counter exists for this in a release exe. A2: same eye test, one launch per value. A3: upstream's own control — WAVE_FOLDED=0 in the ported build **must** reproduce 87/300-style artifacts; if it does not, the port is not doing what upstream's is. |
| must-fail control | A1 has one built in: our freezebatch exe is the "fold off" arm, same save, same move (already known to vanish). A2: the water pairs (`WAVE_PAIRS_ONLY=tester`) are the positive control that per-container form picks change the picture at all; the tree hash added and removed is the A/B. A3: the `=0` phase. |
| stop line | A2: any device-hang/black screen on the tree cull's dispatch (the wave-wide form once left a dispatch on the card until device reset — CODE comment `emit/mod.rs:505-515`); stop at once. |
| cost | A1 ≈ one 10-min eye run; A2 two launches (WAVE_WIDE_ONLY is read once, `wave_wide_only()` OnceLock — **launch only**, no live flip) + a cold-ish shader cache; A3 a real build project. |
| why first | It is the only *directly verified* cure for the exact symptom (5070 A/B), our exe provably lacks it, and it is untouched by every arm that already failed. |

### B. Copy-back class leaves the cull's bytes on the card (WC_NO_BACK=2 / MIN_KB=256)
| what | how |
|---|---|
| switch/config | launch `WC_NO_BACK=2` (as now), then flip **live to `0`** (0 and 1 are live; 2 is launch-only, `perf.rs:788-796`) for 30-40 s at the tree spot, then back to 2. No build. |
| what answers it | the same look-away move under the recorder in each phase; plus `victory_gpu` frame lines: copy-back MB/frame jumps 0.5 -> ~25 MB, and the per-class lines (`unified_back`/`wc` counters) show which classes land; a vanish that disappears in the `0` phase names the class. |
| must-fail control | phase 1 (`=2`) must show the vanish at least twice, else the spot is wrong and the arm proves nothing (this is the arm's own failure case, per CONDUCTOR). A synthetic control is not available without a build. |
| cost | one launch, live flips; slower frames in the `0` phase (25 MB copy-back) — expected, not a stop. |
| risk | "0" restores the *older*, judged-worse picture state for stretch (WC_NO_BACK=2 is the stretch head fix) — it is a diagnostic phase only, minutes long, not a proposed default. |

### C. The cull's result is read by our clamp before it lands (arg/count staleness)
| what | how |
|---|---|
| switch/config | needs the existing instrument rebuilt with denser sampling: `VICTORY_CULL_READBACK=1`, `VICTORY_CULL_COUNT=1`, and the cap raised for **this cull only** (3 -> every tree/prop cull call a frame; CODE: `cullreadback` caps 3/pipeline, 8 when a counted cull feeds it, 48 a frame). Count-only change; no title-visible change. |
| what answers it | `cull readback` lines with `ZERO RECORDS` or an instance total under 60 % of both neighbours **on the frame a vanish is recorded**, for 55679a05 / 89d08e56 / 17af15c4, with `clamp read title copy` changing between the frames; `VICTORY_DROP_REASONS=1` for the "not asked"/"no view" reasons. |
| must-fail control | plant a zeroed record in a scratch buffer on a frame with no vanish and require the flag (`a_planted_zero_record_is_flagged` already exists); and a normal frame must **not** flag. Without both, a clean log proves nothing (202452's lesson). |
| cost | a build (Sonnet) + count run; the run must hold until a vanish happens (~0.2-0.5 a minute by eye, ~2-5 in 10 min). |

### D. Refresh left out under in-flight writes for the cull's heap (5a)
| what | how |
|---|---|
| switch/config | none new: `CULL_COUNT=1` already prints `left out for shaders' writes N bytes of M views` per cull per frame; what is missing is the *identity* of the skipped ranges and whether the cull then reads them. Count-only patch: per skipped range, a bit "the same cull read these bytes this frame". |
| what answers it | a vanish frame whose skipped ranges include a batch list the cull reads (`home`/`exact` copies of that list), while a normal frame's skipped ranges do not. |
| must-fail control | a planted late write into a watched range must produce a skipped-range line and a stale read (the existing `stale bytes` counters do this for `ask`; copy the shape). |
| cost | build + count run. Rank below C: C reads the card's own record, D only reads what we skipped. |

### E. Title-side 2-frame pipeline (H2/H3)
No host arm exists. It is decided by elimination: if A (fold) is refuted on a build that has it, and B/C/D are clean while the vanish persists,
the delay is the title's own and the only remaining lever is giving it the console's bytes at the console's time (C follows from it).

---

## What is still unproven (read this before planning a batch)
- **Which form our tree cull actually gets.** CODE shows the APPROXIMATE branch exists for wave64 CS programs; nothing tells us whether
  `55679a0547649d0b` takes the exact forms first. A1/A2 assume it does not; if it translates exactly, A collapses to "irrelevant" at zero
  cost to us (one eye run on a build that has the feature).
- **The 2-frame constant.** Neither A nor B nor C produces it by construction in our code; TREE-VANISH-2 measured it on n=2 events in one
  recording, with ±2 title frames of alignment uncertainty. Do not design to it; design to "one frame after the imposter cull resumes".
- **The seabed half of the symptom.** Nothing in this file was checked against a seabed event; if a seabed event coincides with a tree event,
  the cull/landing family (B/C) holds; if it does not, a per-object form bug (A) is less likely and a shared landing bug more likely.
- **raw twins / TWIN_EXACT** is excluded **for our configuration** (MEASURED twins = 0). If anyone turns `VICTORY_RAW_VIEWS` on or the heap
  gains twins, re-open it — AVZ #437 is a real, specific, zero-shader description of this exact symptom on another fork.
- **A2's safety**: the wave-wide form's history includes a dispatch that never completed (lightAtlas). The tree cull is a different program;
  the check is one program at a time, stop on the first hang.
- **POP_WATCH is not in the release exe** (`#[cfg(feature = "diagnostics")]`, `lib.rs:83`, `host.rs:16500`): the "count the blips without the
  user's eye" idea needs a diagnostics build. Do not plan an A/B that assumes it is there.

## Not checked
kit text was paraphrased from GDKX-WAVE64.md and the two kit pages above, not re-derived; the 5070 numbers are the scout's quote of a tester,
not our measurement; the up4526 exe was not run by me and its save/scene is not our shop/tree spot; no Exa (down, and not needed);
`ledger.py seen` was not run with `--exe` (no exe chosen yet) — used grep of the board and `verdicts.jsonl` instead.