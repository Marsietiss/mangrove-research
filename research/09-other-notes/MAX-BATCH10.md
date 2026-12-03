# MAX-BATCH10: the first combined build (one branch, one exe, every change behind its switch at 0)

**Kit:** GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`), read only through our findings notes; no kit text copied. This is an integration: no new title-visible behaviour. Contract question: does every merged change stay on the old path with its switch at 0? Answer: yes for the five switches (registry test + each branch's default-path tests, below). Two things in the batch have **no switch** and are counters only (see "Not behind a switch").

No game launched, nothing pushed.

## What it is

- Branch **`exp/max-batch10`**, tip **`d6903655a`**, worktree `W\build-max-batch10` (clean; `target\` deleted).
- Exe (LEAN, `cargo build --locked --release -j 8 -p victory`): `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\victory-batch10.exe` (+ `.pdb`)
  SHA256 `899ACCA7B73823D408F712A85F714BAA33C023C0985401061724B20204944704`, built from the clean tree at `d6903655a`.
- Launcher: `Play-max-batch10.cmd` beside it = `Play-max-batch9d.cmd` (LF endings kept, as 9d has them) with run tag `max-batch10`, the exe name, and the five new switches given as 0. Unchanged from 9d: `THROTTLE_PROBE=0`, `OWN_CPUS=auto`, `FRAMEGEN=0`, `GUARD_OUTSIDE=1`, `MAP_DECOUPLE=3`, `ALIAS_PROTECT_UNLOCKED=1`.
- Switch lists after the merges: `perf::ALL` 79, mod menu `SWITCHES` 99.

History on top of `exp/max-batch9d` 453b55735:

| commit | what |
|---|---|
| a58baff8b | the reviewer's three-way merge: portguard 3e95c1b9b + epochs 92a23194e + cheapprep a425480d4 |
| 890d2b0f7 | merge `exp/max-prepsplit` ad499842c |
| abd8a03c3 | merge `exp/max-stretchroute` 0914575fb (brings c136650bb with it, see below) |
| 01ecd8715 | review fix P1 (`port_guard` `free`, first arming) + test |
| d6903655a | `written_epochs` waits on a frame line in the lean build too (added here, see below) |

## Switches in the batch

All live (`set_switch`), all 0 at launch. Every line below is at info under `victory_gpu::host`, which the launcher logs.

| switch (env) | from | values | kind | frame line that shows it |
|---|---|---|---|---|
| `port_guard` (`VICTORY_PORT_GUARD`) | exp/max-portguard 3e95c1b9b + 01ecd8715 | 0, 1, skip, free, alt | live, changes waiting | tail of `guards' lock per frame, all threads`: `port_guard=N: askings past another's arming ..., askings that waited for one ... (ms); armings settled at once ..., left to the next holder ... (... settled by it, ... timed waits ran out), settled after a take that may wait ... (waited ms)`; and `takes waited ... ms` at the head of the same line |
| `cheap_prep` (`VICTORY_CHEAP_PREP`) | exp/max-cheapprep a425480d4 | 0, 1, alt | live, changes work | `cheap prep per frame (VICTORY_CHEAP_PREP N): fan-outs ... spread, ... skipped, ... helpers woken, ... ms waited for helpers; title writes found by index ..., ... items looked at of ... pending` (only printed when something was counted) + the frame line's `preparing` |
| `written_epochs` (`VICTORY_WRITTEN_EPOCHS`) | exp/max-epochs 92a23194e + d6903655a | 0, 1, alt | live, changes locking | NEW lean line: `written_epochs N, per frame, all threads: ... waits for notes under way ... ms, ... quick answers given up; N changes of where the notes are kept` (absent while the switch is 0 and nothing was counted) + frame ms / `preparing` |
| `prep_split` (`VICTORY_PREP_SPLIT`) | exp/max-prepsplit ad499842c | 0, 1, 2 | live, **measure only** | its own once-a-second line of the preparing's stages (level 1), plus steps by kind and draw parts (level 2) |
| `stretch_route` (`VICTORY_STRETCH_ROUTE`) | exp/max-stretchroute 0914575fb | 0, 1, alt | live, **measure only** | `stretch route L, given before landing ...` and `stretch route A', the title's bytes put in under shader writes ...` |

Nothing in the batch is launch-only.

### Not behind a switch (counters only)

- **c136650bb** (frame throttle line: writer flights by kind). **9d does not contain 9b's tip**: `exp/max-batch9b` c136650bb is one commit past aa56a2df6, which is where 9c/9d went on from, and stretchroute was branched from it. So the stretchroute merge brings it in. It is counters only: `writes_title` now returns which kinds as bits, and a flight is a writer exactly when it was before (`!= 0` on the same conditions, checked line by line). Cost: up to 7 relaxed adds per flight, always on. The `frame throttle per frame` line gains `; flights sent ahead ..., writers ... (copy-backs ..., read-backs ..., copies on the card ..., bottom-of-pipe ...; only bottom-of-pipe ...)`. It was already in the stretchroute exe and pushed on the 9c line.
- **d6903655a** (mine, not in the brief). The brief asks MAX to watch `waits for notes under way`, but in the tree as merged that counter is compiled and printed **with diagnostics only** (`watch::lock_waits`, target `victory_gpu::copystat`), so the lean exe could not show it. Added: a second small counter set that is touched only where a read actually waited or gave up, and at a change of where the notes are kept (nothing on the path of an answer or a note that met none, so no shared counter on the lock-free fast path), and one host frame line. At 0 no counter is touched and the line is left out; the only cost is four swaps a second. The diagnostics line is unchanged. Drop the commit if unwanted: it is the tip and nothing depends on it.
  - Still diagnostics-only: `answers` / `notes without the journal's lock` and the journal lock waits (`journal read`, `journal noted in`). In the lean exe the prize of `written_epochs` shows only as frame ms and `preparing`.

### Review fix P1 (01ecd8715)

- `Arming::arm`: `if port_parts().1 && free_before()`, where `free_before()` is `FREE_EVER.swap(true, SeqCst)`. The first arming with `free` takes the old blocking path. A waiter that read `FREE_EVER` off holds the guards' lock until its (untimed) wait lets it go, so that arming's telling comes while the waiter waits. From the second arming on, as before.
- Test `watch::tests::the_first_arming_with_free_tells_a_waiter_that_was_about_to_wait_untimed`: a waiter is kept between its read and its wait (test-only hook) while the arming is done. With the fix reverted the test fails 3/3 (the waiter is never told: `Err(Timeout)`); with it, 10/10 alone.
- Two existing tests assumed the first `free` arming is not waited for (`an_arming_done_while_the_lock_is_held...`, `waiters_for_an_arming_go_on...`); alone they now start with `FREE_EVER` on. No assertion was weakened.
- Seen in a run: the very first arming after `port_guard` first goes to `1`/`free` counts once under `settled after a take that may wait`. One count, once per process.

## Judge order for MAX (one launch, live ABAB)

Heavy route, cap 256, per-draw route script, same segment each phase. One flip at a time, never two together. Skip the first line after each flip. About 45 s a phase (cheap_prep can do with 20 s).

0. **Phase 0, all five at 0 = baseline.** Note frame ms, `preparing`, us/draw, `takes waited` ms. **Read port_guard's prizes here** (and only here): `askings that waited for one` + its ms (the `skip` prize) and `settled after a take that may wait` + its waited ms (the `free` prize). After the first `1`, `FREE_EVER` stays on, so later 0 phases use timed waits and the widened mapping wait and are not the pure old path.
1. **`port_guard` 0/1/0/1.** If the two prizes in phase 0 sum to under ~0.5 ms a frame, the port cannot pay here: one 1 phase to confirm, then move on. At 1: waits near 0, `timed waits ran out` small.
2. **`cheap_prep` 0/1/0/1.** Keep 1 if `preparing` falls 0.5 ms or more and frame ms does not rise. On the cheap prep line: `skipped` should be most passes, helpers woken far under 8, `items looked at` a small part of `pending`.
3. **`written_epochs` 0/1/0/1.** Watch `waits for notes under way` on the new line. Each flip moves the notes (one stall per flip, counted as `changes`), so the first line after a flip is not a sample. The user's picture check comes before any push: this one touches copies.
4. **Winners together**, one more 0-all / winners / 0-all / winners.

Not in the ABAB: `prep_split` and `stretch_route` stay 0 while judging (they cost time when on: prep_split 1 about 0.07 ms a frame, level 2 about 1 ms; stretch_route about 0.7 ms). Use them after, for a look: `prep_split 1` for ~10 lines with the winners on shows where the preparing went.

**Not in this exe: `bury_aside`** (exp/max-buryaside 4cf4dbd84). MAX's request arrived after the exe was built and copied out, so by the request's own rule it is left for the next batch. What it needs there: merge (conflict expected only in the `perf::ALL` / `SWITCHES` lengths: 79 / 99 here, plus its own), `VICTORY_BURY_ASIDE=0` given explicitly in the launcher (its `retired objects per frame` line is on whenever the variable is given), and in the judge order after written_epochs: `bury_aside` 0/1/0/1, keep if the relay's burying falls 0.2 ms or more with 0 in-place buries.

## Stop at once on

- `timed waits ran out` in the thousands (port_guard `free`: a missed telling), `refaulted` warnings growing, `title memory not written`.
- `waits for notes under way` ms growing phase over phase (review finding E1).
- Stale, flickering or mosaic textures; an access violation or a hang.

## Known risks per switch

- **port_guard:** `skip` re-copies each passed block at the next asking (64 KiB each; copies MB may rise a little). `free` leans on a 500 us timed wait after a queued settle that is missed. A fault handler may pay for settling someone else's arming. Once on, later 0 phases are not the pure old path.
- **cheap_prep:** a pass misjudged as small runs on the submitting thread alone. With `written_epochs=1` that thread may be the one waiting on notes (E1), which is why the two are never flipped together.
- **written_epochs:** E1: a reader's wait has no bound and waits for every writer on its leaf, also those with higher numbers. The move back to the map is O(pages noted) under the journal's write lock, one stall per flip, so do not judge it with `alt`. The table is never freed (about 25 KiB a leaf).
- **prep_split / stretch_route:** measure only; they cost time when on and nothing is decided by them. prep_split's spread counts were not checked against cheap_prep's inline passes: read them with cheap_prep at the value being described.
- **The merge itself:** `shadow::wide_with` now carries both cheap_prep's wait timing and prep_split's spread timing; the join is unchanged and `all_jobs_run_before_wide_returns` passes with all five on.

## Tests (5080 PC, no game, `--test-threads=1`; log `W\build-max-batch10-tests.log`)

Debug lib test exe unless said; BUILD-HOLD only around cargo.

| set | env | result |
|---|---|---|
| registry: `perf::tests::the_registry_names_every_switch_once_with_its_old_behaviour_first`, `host::modmenu::tests::perf_switches_match_their_module` | default | pass (debug 2/2, release 3/3) |
| P1 test + the two `free` tests, `--exact` alone | default | 10/10 each |
| P1 mutant (fix reverted) | default | P1 test fails 3/3, as it should (`W\build-max-batch10-mutant.log`) |
| locks (4), races (7), epochs (8, with the 500-round one), prep (8), each `--exact` alone | default | 5/5, 3/3, 3/3, 3/3 each |
| the same 27 | all five switches on at launch | 5/5, 3/3, 3/3, 3/3 each |
| groups `stretchroute::`, `host::refresh_tests`, `shadow::wide_tests`, `land::`, `shadow::land_tests`, `host::send`, `host::written_spans_tests` | all five on | all pass |
| groups `perf::` 6, `host::modmenu` 48, `stretchroute::` 9, `epochs::tests` 4, `throttle::` 18, `passframe::` 5 | default | all pass |
| default-path groups `watch::` 118, `shadow::` 86, `land::` 9, `host::` 253 (19 ignored), `merge` 17, `lazy` 10, `relay` 9 | default | all pass |
| `prepsplit::` 6, `stretchroute::` 9, both micro tests, `epochs` 12 | **release** test exe | all pass |

258 runs, 1 failure: `prepsplit::tests::a_frames_probes_cost_under_one_percent` in the **debug** exe (11 ns a probe unoptimized against a 5 ns bound). It is a release micro test, as its branch ran it, and passes 3/3 on the release test exe.

`cargo check -j 8 --locked -p victory`: rc 0 (42 warnings, as on 9d's ports). `--features diagnostics`: rc 0 (20 warnings). Logs `W\build-max-batch10-check.log`, `-build.log`.

**Not run:** the full victory-gpu and victory-shader suites, the GPU-submit `--ignored` tests, the diagnostics exe, any game.
