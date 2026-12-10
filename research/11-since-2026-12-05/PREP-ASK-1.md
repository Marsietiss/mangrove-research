# PREP-ASK-1: cut the write-watch asking cost inside CPU frame prep

Branch `max/prep-ask` (worktree `build-prep-ask`), on play/stack-merged 641e4078a. Measured: false (no game run).
Status: BUILT + TESTED, NOT RUN (finished 12-06 by the Sonnet restart; head `174a89c02` plus whatever is in `git log 641e4078a..HEAD`). Check line and exe hash: section "Result" at the end.

## Added by the finish (12-06): the ask_more guard, the lost-write read, the composition

### REVIEW-MERGE-1 P1-1 fixed in this branch (WT-A7 / CP-A25), `watch.rs::ask_more`
- The merge dropped the release's `if j.kept` around the extension of `ahead` (a racing `ask_once_end` left `ahead` covering ranges while `kept` was false;
  `asked()` tests `covers(ahead)` with no `kept` check). Restored: the kernel walk's findings are still noted (`note_any`: the bits were reset, the
  journal must keep the news), but `ahead` is extended, and the by-reservation marks (`j.res`) are pushed, only if `j.kept` is still true under the journal lock.
  ASK_SPLIT touches `ask_more`'s gap (`join_gap()`), so the guard is in this branch's path. Class of the old bug: I_Lim (our code), only with `VICTORY_ASK_FLUSH=1`.
- Test hook (cfg(test)): `ASK_MORE_ENDS_BEFORE_NOTING` ends the standing asking between the kernel walk and the note.
- Must-fail test `ask_more_adds_nothing_to_ahead_once_the_standing_asking_ended`: with the guard removed, `journal().ahead` holds pages 1..5 with `kept=false`,
  and `asked()` answers for page 1 (the asserts `ahead.is_empty()` and `asked(..).is_none()` fail). Positive: pages 1 and 4 are noted anyway, and a later title write
  to page 1 is found by the next `writes`.

### How ASK_SPLIT composes with ASK_FLUSH
- Both run: `ask_more` (ASK_FLUSH=1, a standing asking) joins a flush's pieces under `join_gap()`: the split gap (e.g. 1 MiB) instead of 8 MiB. `ask_run` asks
  the HULL of a joined run, so what is walked = the pieces + gaps under the split gap, and `ahead` takes exactly what was walked (extended, never replaced, guard above).
  A piece that is alone in its run is not asked by `ask_more` (as before): left to its copy's own `writes`, so it is never counted as clean.
- Test `ask_split_joins_a_flush_under_its_gap_and_loses_no_write`: pages 1 and 5 one run (page 3 between them walked and noted), page 40 alone and left to its copy
  (write found later), page 20 not walked (write found later); control (switch off, 8 MiB join): page 20 and 40 held in `ahead`.
- Under ASK_FLUSH=1 with a noted low-private reservation (`ask_by_res`), `coalesce_by_res` hulls every piece of one reservation before the join, so ASK_SPLIT
  does not narrow inside a noted reservation (I_Lim; correct, just no gain there). Not tested together with ASK_SPLIT (needs a noted reservation): NOT EXERCISED.
- With ASK_FLUSH off (the FAST profile) `ask_more` is not reached at all: the guard and this composition do not run in the FAST A/B.

### Lost-write read of my own diff (every refreshed range in an asked span; nothing un-asked treated as clean)
- `asked_spans_split`: per copy, the refreshed `(address, address+len)` ranges (only copies with `asked_ahead()`, as the hull code); `split_ranges` returns spans
  that each contain whole input ranges (test: every range in exactly one span, 2000 random cases). Zero-length ranges give empty spans: nothing to ask, nothing refreshed. CODE + TEST.
- `ask_ahead`: pieces joined under `join_gap()` in PAGES (`split / PAGE`; `AHEAD_GAP` is pages too); `ask_run` asks the joined hull; `ahead = disjoint(asked)`: only asked
  hulls enter `ahead`. Lone pieces are not asked there (as before). `ask_rest` then asks every span `covers(ahead)` does not hold, adds each to `ahead` ONLY if
  `kernel_written` answered (a refusal leaves it to `writes`, as before), via `insert_disjoint` (same set as `disjoint`, 2000 random cases; touching stays apart).
- `kept = !ahead.is_empty()` and `ask_once_end` clearing are untouched. A refresh asks `covers(ahead, first, last)` for its own range: a range inside an asked span is answered from the
  journal, one outside it (e.g. a read wider than the refresh's own range) goes to the kernel: slower, never wrong.
- Not walked = write-watch bits stay set there: the next asker finds the write (test with real MEM_WRITE_WATCH memory, page 20). WT: no write lost (WT-A7: bits are reset only by an
  asking whose answer the journal keeps: unchanged, the walked spans are noted as before).
- Risk that is cost, not loss (U_Lim, to read in the run): copies whose unrefreshed middle other code asks about (it used to be covered by the hull) now ask the kernel themselves;
  if kernel askings of the submitting thread go UP or the asking count rises a lot, that is why.
- MEM: SILENT on the walk cost and on which pages are walked; the title is told nothing different. Count, not a contract claim.

## What it does (both switches off by default: byte-identical behaviour off)

### VICTORY_ASK_SPLIT=<KiB> (launch var, default 0 = off)
- Target: the submission's one write-watch asking (`asked_spans`, host.rs) asks per copy the HULL of every range its lists refresh,
  and `ask_ahead` joins hulls across gaps under 8 MiB (`AHEAD_GAP`). One copy of the 38 MB shader-visible descriptor heap, refreshed at a
  few places, is walked whole: 55.7 askings a frame cost 3.21 ms of the submitting thread's 3.78 ms of kernel askings
  (run 20261206-032253, heap twin's line).
- On: `asked_spans_split` asks the refreshed ranges themselves; `watch::split_ranges` joins them only across gaps under the given KiB
  (rounded up to pages), inside a copy and between copies; `join_gap()` gives `ask_ahead` / `ask_more` the same gap instead of 8 MiB.
  `ask_rest` keeps `ahead` ordered with `insert_disjoint` (same set as `disjoint`, no sort per asking; many more lone spans).
- Contract: not walked = write-watch bits are not reset there, so the next asker (a refresh's own `writes`, the next submission) finds the
  write: WT no write lost; the title is not told anything differently (MEM: SILENT on the walk cost). Every refreshed range lies inside
  one asked span, so each refresh is answered from this asking as before.
- Frame line: `write-watch asking split per frame ...: submissions, copies, hulls MB -> asked MB in spans (x% of the hulls not walked)`;
  `NOT EXERCISED` if no submission went through it, nothing printed off.
- Sites: host.rs `asked_spans`, `asked_spans_split`, Meter frame line; watch.rs `ask_split`, `join_gap`, `split_ranges`, `split_counted`,
  `split_line`, `insert_disjoint`, `ask_ahead`, `ask_more`, `ask_rest`.

### VICTORY_ADD_LAST_KEY (live, default 0 = off)
- `Batch::add`'s last-key cache alone (skips the `ahead`/`index` map lookups of a refresh step whose copy is the one the step before named:
  27,600 refresh steps a frame, "steps" 2.5 ms), without the shared prelude allocator it used to come with (`PRELUDE_SHARED_ALLOC`).
  Reuses the existing cache and its equivalence test; no new decision logic.
- Sites: host.rs `ADD_LAST_KEY`, `add_last_cache()`.

## Merge with the base
Base (641e4078a) already has `askfast` (how the kernel call is made), `ask_flush`, `heap_look_quiet`. Not duplicated: ASK_SPLIT changes WHICH spans
are asked, askfast how. The only conflict was two frame-line blocks in host.rs (both kept). The base has its own unrelated `SPLIT_STATS`
(host.rs ~6350): this counter is `ASK_SPLIT_STATS`.

## Tests (watch.rs `prep_ask_tests`, host.rs `refresh_tests`), each with a must-fail
- `ask_split_reads_kib_and_is_off_otherwise` (a parse taking 0 / garbage as on fails)
- `split_ranges_cover_every_range_and_walk_no_wide_gap` (a split keeping the hull, or cutting inside overlaps, fails; 2000 random cases)
- `insert_disjoint_is_disjoint_of_the_union` (2000 random cases against `disjoint`)
- `ask_split_walks_only_the_refreshed_pages_and_loses_no_write` (real MEM_WRITE_WATCH memory; control: off walks the hull, page 20 held)
- `ask_split_line_is_silent_off_and_never_a_vacuous_zero`
- `add_last_key_turns_on_the_cache_alone` (must fail with `add_last_cache` left as `prelude_shared_alloc()`)

## What it does NOT do (honest scope, labelled)
- Guards' lock (338 takes, 21.75 ms waited over all threads) is untouched: fewer/shorter askings may reduce hold time (GUESS), not measured. I_Lim.
- Texture refresh asking (1.8 ms) and the descriptor mirror asking (2.0 ms): ASK_SPLIT shortens what each asking walks; whether those two
  askings go through `asked_spans` or their own path is for the FAST run's frame line to show (U_Lim). Not changed otherwise.

## What a FAST run should show
`VICTORY_ASK_SPLIT=1024` (1 MiB gap; try 256 and 4096 too) on the Play-playable-FAST launcher: the split line's "% of the hulls not walked"
high on the heap copy; kernel askings of the submitting thread (3.78 ms in 032253) down; prep 22-26 ms down by up to ~3 ms. Add
`VICTORY_ADD_LAST_KEY=1` in the same run (independent, "steps" 2.5 ms). Off must equal the base's frame times.

## Result (finish, 12-06 ~09:0x; head `96351ea02`, branch max/prep-ask, 4 commits on 641e4078a: WIP, merge, rename, ask_more guard + tests, test-build fix)

### Tests (honest account)
- **The first check.py (07:30, 174a89c02) was vacuous**: the lib TEST build did not compile, on the base (Journal initializer in `watch.rs` World::new, fixed on play/stack-merged by cfa65c215) and on my branch (my host.rs test used `PRELUDE_SHARED_ALLOC` / `ADD_LAST_KEY` without `super::`). Its "0/1 (1 known) ... NO NEW FAILURES" proved nothing. Fixed in `96351ea02`: the three Journal fields (the same lines as on play/stack-merged: a clean merge) and the `super::` paths.
- Direct run through the lock (`watch::prep_ask_tests`, `ask_more_adds`, `ask_split_joins`, `add_last_key`, `ask_flush_`): 12 passed, 0 failed (`logs\builds\prepask-test1.log`).
- **Must-fail run** (mutation, then restored, worktree clean): `if kept {` -> `if true {` in `ask_more` and `join_gap()` returning `AHEAD_GAP` under ASK_SPLIT: `ask_more_adds_nothing_to_ahead_once_the_standing_asking_ended`, `ask_split_joins_a_flush_under_its_gap_and_loses_no_write` and `ask_split_walks_only_the_refreshed_pages_and_loses_no_write` FAILED (3 failed, 4 passed) (`logs\builds\prepask-mutation.log`). Mutation of `split_ranges` / `insert_disjoint` / `split_gap` not re-run (their tests carry fixed must-fail cases + 2000 random cases; CODE).
- check.py --base 641e4078a (09:01), the real one: `- 09:01 CHECK build-prep-ask 96351ea02 vs base 641e4078a: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS RAN); replan 23/0; lock 238/1 (1 known); ladder 0/0 (NO TESTS RAN); foxcopyup 7/0; cpuonly_count 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 71/1 (1 known); prot 73/0; NO NEW FAILURES; log check-logs\20261206-083801-build-prep-ask.log`. The one failure (`arch2_round2_canary_does_not_judge_open_or_unconsumed_parts`) is the known one (FREECAM-FLY-1). The groups that say NO TESTS RAN matched no test names in this tree: NOT an observation. My host.rs test (`add_last_key_turns_on_the_cache_alone`) is in no check group: covered only by the direct run above. The base's lib tests do not compile on 641e4078a, so "new vs base" is vs the known-list, not a base run.

### Exe
- `builds\prepask-96351ea02\victory-prepask-96351ea02.exe`, sha256 `31ebe85293fccc1f9b41da0afd7cea1053fd183d4b931f5ba7c167ac8cbdc8f0` (17,141,760 bytes), `mangrove-prepask-96351ea02.exe` b30c17f15f22...79dcb2 (full sha in MANIFEST.json), release, built through the lock 08:42 (1m37) from a clean worktree. Not launched. The older 174a89c02 build was removed (superseded).

### FAST-profile A/B for MAX (all values are for the FAST profile `tools-ab\exp-stack-fast.json` = Play-playable-FAST; the exe name in the profile must be changed to the prepask exe; I did not touch the rig)
- ASK_SPLIT is a **launch var** (read once, OnceLock): it needs a separate launch. ADD_LAST_KEY is a **live switch** (name `add_last_key`, in a phase's `switches`).
- Arm A (base behaviour, both off): the profile unchanged, no `VICTORY_ASK_SPLIT`, `add_last_key` 0. Must equal 641e4078a's frame times (fast-641e4078 064336: 29.2-31.3 ms, ~30.3 @ 5.7-6.0k draws, prep 18.7-22.5): that is the off = byte-identical check.
- Arm B: launch with `VICTORY_ASK_SPLIT=1024` (then 256 and 4096 in later launches, only if 1024 moves something), and in the phases `add_last_key` `1`.
- Suggested single launch for the live part: launch 1 has no ASK_SPLIT, phases A/B/A/B with `{"add_last_key":"0"}` / `{"add_last_key":"1"}` 30-60 s each (ADD_LAST_KEY alone). Launch 2 = `VICTORY_ASK_SPLIT=1024` with the same phases (ASK_SPLIT alone in its `0` phases, both in its `1` phases). Compare launch-1 "0" phases against launch-2 "0" phases for ASK_SPLIT.
- ASK_FLUSH is OFF in the FAST profile and no ASK_ var is in its launch block: asking is the default ASK_ONCE (on). So the `ask_more` guard and the ASK_SPLIT x ASK_FLUSH composition are NOT run by this A/B.
- Frame-line lines that must move if it works (the 032253 numbers are the targets, GUESS for the size):
  1. The new line `write-watch asking split per frame (VICTORY_ASK_SPLIT=1024 KiB ...)`: `hulls` ~ tens of MB -> `asked` a few MB, "% of the hulls not walked" high (heap copy 38 MB). If it says NOT EXERCISED: no submission went through `asked_spans` (the effect cannot be judged, not a pass).
  2. Kernel askings of the submitting thread: 3.78 ms (heap-twin line: 55.7 askings, 3.21 ms) -> expect down by up to ~3 ms; the number of askings may rise (more lone spans): fine if ms fall; if ms rise, U_Lim above (copies asking the unrefreshed middle) is the cause.
  3. `prep` 18.7-22.5 ms (FAST) down by up to ~3 ms; frame ms (~30.3) down by the same at matched draws (5.2 us/draw baseline); copies / copy-back lines unchanged (the picture-side cost must not move: if copy-back MB moves, something was copied that was not before).
  4. ADD_LAST_KEY: "steps" 2.5 ms (27,600 refresh steps) down; GUESS 0.3-1 ms; no line of its own, only that timing and prep.
  Win = prep and frame ms down beyond the A-A noise (60 samples/phase, as in the 29.45 ledger median); anything inside the A-A spread is no result.
- Eye: no picture change is expected (nothing title-visible: only which pages are walked). The user's eye is needed only if a texture/mesh glitch shows (a lost write would look like a stale texture or buffer for a frame).

### NOT EXERCISED / NOT VERIFIED
- No game run, no frame number is measured: every ms above is the 032253 run's cost of the OLD path, the gain is a GUESS (CODE for the mechanism).
- ASK_SPLIT with ASK_FLUSH=1 inside a noted low-private reservation (`ask_by_res`): not tested, the split does not narrow there (coalesce_by_res hulls the reservation's pieces). ASK_BESIDE / ASK_FAST (`fast_asking` scope) with the split: the split changes only WHICH spans are asked; no test of the helper-thread reset path with many lone spans (run it only with them at defaults).
- Guards' lock (338 takes, 21.75 ms waited over all threads): untouched, no claim.
- Texture-refresh asking (1.8 ms) and descriptor-mirror asking (2.0 ms): whether they go through `asked_spans` is read from the split line's copy count (U_Lim).
- Contract map: WT-A7 (bits reset only by an asking whose answer the journal keeps): kept (walked spans are noted as before; the guard restores it for `ask_more`). CP-A25 / WT no write lost: kept (not walked = bits stay). MEM: SILENT on the cost of walking. Both switches are title-invisible.

### Sources used
graphify / code graph MCP: not queried (the sites were named in the draft and read in the worktree: watch.rs ask_ahead/ask_more/ask_rest/ask_once_end/ask_run/covers/disjoint, host.rs asked_spans); notes graph: not queried (REVIEW-MERGE-1 and the draft were given); kit and Exa: not used (no title-visible claim, no driver behaviour asserted). Git: `git show 9498c7bc2` for the release's guard.
