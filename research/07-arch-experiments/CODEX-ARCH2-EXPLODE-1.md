# ARCH2-EXPLODE

Implementation on `exp/arch2-writer-aware` in `build-arch2`, based on `7f8478c02`. Switch `VICTORY_ARCH2_PARTS`, default 0. No game launch.

## Evidence

- **MEASURED** — run `20261203-201834` used BAR 3072 and ARCH-2. At victory.log:16559 the canary had 43,692 differing parts in 36,404 samples and 7,144 whole fallbacks. At line 167 it first observed `0x9047c0000:0x0fff`. Subsequent hot masks include `0x1bff` there and `0xff80` at `0x92f9a0000`. The user saw lines shoot toward the screen centre as a car passed. They did not see those lines in BAR control `20261203-190517`. Neither the log nor the eye report identifies the affected GPU binding.
- **CODE** — at base, `watch.rs:6928` called a partially writable alias covered in `alias_note`. The bench used that unlocked alias path. `watch.rs:5264` could then clean the observing view and remove its mask. An unfaulted store through the first view was invisible to the second. `watch.rs:5243` also re-armed one view and marked it clean without closing the writers in other views.
- **CODE** — a split or locked whole-open or escalation (`watch.rs:6114`, `:6852`, `:6871`, `:7256`) could retain the observing view's part mask, leaving newer bytes outside that mask. `watch.rs:5148` captured masks before a later guard-lock release at `:5215`; a stale mask could then be followed by a re-arm. The fallback at `:2960` could also discard the state of writable pages without re-protecting them.
- **CODE** — `shadow.rs:8485-8493` at base used the part answer to finish the refresh and account for the range. `host.rs:12318-12345` used those bytes in the same submission. A subsequent whole asking cannot repair a previous submission. The classifier at `shadow.rs:8580` used current protection and could hide the omission. Current protection cannot identify when bytes changed.
- **CODE / GUESS** — `shadow.rs:155-172` and `:5596` at base require a first take to fill its span; no skipped initialization was established. Absent source pages can yield zeros through `host.rs:16330-16344`. Whether any affected vertex, index, or transform bytes were actually zero is a guess.
- **CODE / GUESS** — a store to an already-writable view need not fault, regardless of cache policy (`watch.rs:3556`, `:7266` at base). Device or kernel writers can bypass virtual guards and must notify them. The run logged zero DirectStorage physical-page writes. Write combining alone has no demonstrated causal role in this run.

## Implemented model

The shared-page key is the section and 64 KiB section offset from the existing view map. The backing owns a generation for every 4 KiB part. A copy consumes only the generation captured before its take, and each live copy keeps its own cursor. Virtual views retain protection state so the backing can recognize an open interval and re-protect every exposed view. While any view can write a part without faulting, every consumer owes a read. Closing the part advances the generation after Windows has changed protection. The single-view refresh retains its ordinary journal path. The canary examines the actual take mask and keeps mismatches on whole-open blocks visible. Observed generation changes can trigger another take with sampling disabled.

This covers write tracking and the refresh obligation in CP-A25, WT-A19, and MEM-A16. Generations do not synchronize a concurrent CPU write with GPU execution.

## Verification

The regression cases use map decouple 3, guard outside, and unlocked alias protection. They cover a repeat store through another view, a whole-open observed from another view, two independent copies, a later write to the same part during a take, and publication of final bytes on re-protect. Runtime acceptance requires judged partial samples above zero with a flat divergence count, and no lines or stretched geometry when cars pass. Judge savings at matched draws after the visual check.

Local commit `262946d03980a2578b579494d4076c8ac842a97c`. The touched Rust files parsed, the backing module type-checked against a shell stub, and `git diff --check` passed. The attempted preflight waits for an exclusive compile slot expired, and C: then had 17.03 GB free when the slot cleared. The repository check, red replay on the base, and release build remain pending. Both exe destinations and the recipe still refer to base `7f8478c02`. Do not run that build for this experiment.
