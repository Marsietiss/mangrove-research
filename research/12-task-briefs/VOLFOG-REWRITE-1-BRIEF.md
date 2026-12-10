# VOLFOG-REWRITE-1 brief (user 12-10 16:5x: "a qwen could probs rewrite the volumetrics shader, make sure to run 2 reviews on it tho i don trust it completely")

No game launch (MAX runs it). Cargo only through `W\tools\lock.cmd run --kind build|test --owner VOLFOG-REWRITE-1 -- cargo ... --target-dir W\builds\larp-volfog\target`, started in the background.
HARD RULE (CLAUDE.md "Assigned scope"): do all of this, no less; anything you cannot do stays in scope, labelled H_Lim / I_Lim / U_Lim with evidence, said in the first lines of the hand-back.
Shared rules: `W\notes\process\DC-COMMON.md`.

## Where
- Worktree `W\larp-volfog`, branch `perf/larp-volfog` (from c9f4408, the play test line). You own it. Do not touch `W\larp-defer-lists`, `W\larp-update` or any `build-*`.
- Note: `W\notes\current\VOLFOG-REWRITE-1.md`: write a skeleton AT ONCE, fill it as you go.

## Task
Rewrite the volumetric fog compute programs (title pass `scattering_transmittance_system`) as hand-written native replacements, which must be faster on the card than the translation and have the same output.
1. First 87df9971 (CS_Gather_Classified_19, 0.938-0.974 ms/frame at the waterfront night spot, the hottest translated program: DC-PROFILE-1.md row 2, LARP-RQ-CARD-1.md C6).
2. Then every other program in that pass costing >= 0.05 ms/frame at that spot, from the CARD_TIMES_ALL census (`W\logs\prof\dc1-census-m1135-ma.tsv`; `python -I W\tools\card_census.py`). That includes the other classified gathers (6697dff1 0.222, 776d835d 0.188, 915ed81e 0.60 when present). List the set with ms before you start.
Mechanism: the replace folder (`shaders/replace/<hash>.compute.*`, loader `shader_replace.rs`, `LARP_SHADER_REPLACE`). Default off: add `LARP_VOLFOG_NATIVE=0|1|check` (0 = exactly today's path; check = run both, compare outputs on the card, count differing texels).

## The known failure (read before writing a line)
- The hand-written HLSL for 915ed81e was 0.93x, i.e. SLOWER (LARP-SHADER-1 sec. 0.1/6): dxc `-Gis` marks every op precise, so nothing fuses; without `-Gis` ~500 texels differ. The translation's DXIL has neither mark. RQ-CARD-1 C6: the route is a replacement that keeps the translation's arithmetic freedom (DXIL-level, or HLSL whose compile gives the same op marks), not `-Gis` HLSL. Say how yours avoids it.
- Occupancy and latency are the limits, not instruction issue (XLATE-COST-1 sec 0: SM issue 18%). Measure registers / occupancy for both versions (dxc output, `W\tools\ngfx_classify.py` on a capture MAX takes).
- Title CPU readbacks of fog density exist (5aaa5696, 13698681; DC-ARCH-1.md sec 2c): their inputs must stay exact.
- DC-ARCH-1 is designing an APPROXIMATE temporal reuse for fog (DC-ARCH-1.md sec 4). This task is the EXACT rewrite; do not build reuse. Different switch, different branch.

## Tests (each with a case that must fail)
- Offline differential: the console program's translation and your replacement on captured inputs (emit/equiv_tests.rs harness, or a card test in the larp-gpu tests); state the tolerance (bit-exact or a named ULP bound, with why); a planted wrong replacement (one changed constant) MUST fail.
- `check` mode counter on the card, with a positive control that fires.
- 30-frame picture check is MAX's at run time: give the fog crop region and the time of day.

## Hand-back
Branch + commits (one per program), switch table, tests run with output, exe (`builds\larp-volfog\larp.exe` + sha256), expected ms per program (GUESS until MAX's run), the A/B recipe (waterfront night, CARD_TIMES_ALL, rows per hash; reject if a program is not faster than the translation or check differs beyond tolerance). Then TWO independent reviews run on it before any game run (MAX launches them; user's order).

## Sources (all, and say what each answered)
graphify-larp (shader_replace, cardzones, amortize fog group; it is an rc2 snapshot, re-check lines), graphify-notes (LARP-SHADER-1, LARP-RQ-CARD-1 C6, XLATE-COST-1, LARP-120-1, DC-PROFILE-1, DC-ARCH-1), graphify-kit if a console guarantee is touched (readbacks: LD-A2/A3), Exa / web for froxel gather / NVIDIA occupancy.

OPPORTUNITY: 87df9971 0.94 + siblings ~0.4-1.0 ms/frame (MEASURED rows). RECOVERABLE: GUESS -0.2..-0.5 (C6), I_Lim. MINIMUM: replace files + switch + harness. EXPERIMENT: A/B above.
