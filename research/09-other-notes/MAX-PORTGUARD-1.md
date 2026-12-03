# MAX-PORTGUARD-1: what of dyshay's PORT_GUARD our tree lacked (`port_guard`, live)

Kit: **GDKX 10.0.26100.9661**, `[kit-dir:52e6d8ab]`, read through our own notes in `W\build-gdkx-findings\docs\gdkx-findings\` (MEM-5, MEM-7, MEM-8, AL-1, AL-2, AL-8). Own words only; no kit text copied. No game run, nothing pushed.

## 1. Kit answer (question 1 first)
**Is it host-only bookkeeping, or does it change what the title or the GPU observes?**
- What moves is host bookkeeping: which thread waits for whom, and which thread settles a refresh's notes and when. The kit is silent on all of it (AL-8: host copies, refreshes and guards have no console counterpart).
- But it sits on the write-visibility path, so it must keep the console contract:
  - MEM-5 / AL-2: the GPU is owed every CPU store made before the submission (or GPU wait) that reads it, through any view of the page.
  - AL-1: a store through one view is a store at every view of the page, at once.
  - MEM-7 / MEM-8: the console has no write fault and no stall in a store. Our faults and lock waits are a host artefact. Shorter waits are closer to the console, never further.
- **Contract kept (the same three as MAX-ALIASPROTECT-1), each tested in §5:**
  - **G1, no lost write.** An asking that meets another asking's armed block tells it as written and leaves it alone. Its copy reads after the asking. A write after that read and before the arming's protection change is in the arming's own copy (read after the change). The journal gives whichever of the two noted later the higher number, so the other copy is taken again. The met block is never noted clean, covered or guarded by the asking that met it.
  - **G2, no window.** An arming's notes (failed changes, blocks resting on them, blocks opened meanwhile) are settled under the guards' lock before anything of them is published. Whoever takes the lock next settles what was left before it looks at anything, and the arming asking's own publish takes the lock.
  - **G3, no protection change on other memory.** Once `free` has been on, a change of mapping or a free waits for every arming of its range (not only those with other views), so no settlement and no restore of a block opened meanwhile lands after the range went.
- Not a change of what the title sees: no store is delayed or reordered. Title threads only wait less (or the same).

## 2. What the source does (dyshay ca21195b, `VICTORY_PORT_GUARD`, issue trustno1-coder #2415)
- Commit `ca21195b2b086483d9d49715bf8b2936bb739dc9` on `dyshay/VIctory-NVIDIA` branch `port-guard` (author dyshay). It is not a PR: #2415 is dyshay's CPU-wall tracking issue, where the A/B numbers were posted. No upstream PR exists yet (gh search: none).
- Upstream before it changed every refresh protection under the guards' lock. The port:
  1. A refresh plans its protections under the lock and **claims** each block it will change (`BUSY`, a bit per 64 KiB block, try-only; a block another holds is left written, `PG_MISSED`). It notes the blocks guarded and clean ahead, lets the lock go, and changes runs and other views outside it.
  2. Claims are released **without the lock** when all changes succeeded. Failures go to a queue that the lock's next holder applies (`apply_fixes` in `guards()`); a `try_lock` does it at once when the lock is free.
  3. A claimed block counts as **unsettled**: other askings tell it as written and leave it, and do not wait.
  4. Faults wait for the claim of their block (≤200 µs spin), not for the lock. `open`, `unguard`, mapping changes, frees, allocations and hole looks wait for the claims of their range (`wait_claims`), applying fixes as they wait.
  5. A per-line held/waited profile of the guards' lock.
- Evidence ([T]): voidharbor 5070 Ti, 44 pairs: preparing −3.0 ± 0.5 ms, frame −0.8 ± 0.7 ms. dyshay 4090, 2 runs: preparing −5.1 ± 1.3, frame −2.0 ± 0.9. 6-core 3080 Ti: lock waits 35.8 → 10.5 ms, frame −1.5. 5900X: frame −1.2 ± 1.0, within noise.
- voidharbor's census: 70 % of refresh time is the aliased CPU-less pool (294 refreshes a frame, 240 took the lock).

## 3. What our tree already had, and what it lacked
| PORT_GUARD part | our tree (exp/max-batch9d) |
|---|---|
| protections of lone runs outside the lock | **have**: `guard_outside` (KainanP #1315, `Arming`), on in the 9d launcher |
| protections of runs with other views, and the other views, outside the lock | **have**: `alias_protect_unlocked` guard side (MAX-ALIASPROTECT-1, after #3760), on in the 9d launcher |
| the guarded-but-not-clean cover outside the lock | **have**: `cover_armed` |
| faults on aliased / lone blocks change protection outside the lock | **have** (different shape): `map_decouple=3` + `alias_protect_unlocked` fault side (`OPENING`) |
| mapping change / free never meet a change in flight | **have**: `armed_and_opened` (alias armings), `OPENING` waits |
| per-line lock profile | **have**: `VICTORY_GUARD_LOCK_PROFILE=1` (launcher arg 5 = `prof`) |
| **other askings do not wait for a refresh's changes**: told as written, left | **lacked**: `guard()` waited in `settled()` on `ARMED` for every armed block in its range |
| **a refresh's claims released with no lock when all went right** (fixes by the next holder) | **lacked**: `Arming::arm` always took the guards' lock again (blocking, spin then sleep) to settle its notes |
| faults on a claimed block wait for the claim, unlocked | not ported: our faults take the lock (briefly) and open an armed block under it (`disturbed`); ~60/s in 9d |

**Which askings waited in `settled`.** Askings of overlapping block ranges already run one after another (`Asking::hold`), so the wait only bites on another view of an arming's pages. That is the aliased pool, where the census puts 70 % of refresh time. In 9d: 189 other views a frame armed outside the lock, 2.35 ms of protection changes.

## 4. Design: `port_guard` / `VICTORY_PORT_GUARD` (live; `0`, `1`, `skip`, `free`, `alt`; default `0`)
- `skip` (read once per asking, in `guard()`):
  - `asked_settled` does not wait on another's arming. It counts `askings past another's arming`.
  - The "all clean" shortcut is not taken while a block of the range is armed.
  - Armed blocks are not "known clean" in the `written` mask, so they are told as written.
  - In the walk, a block in another asking's arming (`!arming.owns`) is left as it is: no cover, no note, no arming of its other views. Counted as `blocks told as written and left`.
- `free` (read once per arming, in `Arming::arm`):
  - After the protection changes (outside the lock, as before), the settlement (`settle_arming`, the old code moved out unchanged) runs at once only if `GUARDS.try_lock()` succeeds and no urgent taker waits (`guards_if_free`).
  - Otherwise the `ArmDone` record is queued (`ARM_DONE`, a leaf mutex, plus an `ARM_DONE_N` count). Every take of the lock settles the queue first (`Held::new`, right after `settle_unlocked`) and tells `ARMED`.
  - `FREE_EVER` (set at the first `free` arming) makes waits on `ARMED` timed (500 µs: a holder may settle and notify just before a waiter sleeps). It also widens `armed_and_opened` to every arming of the range (G3).
- `1` = both; `alt` = 20 s of `0` and of `1` in turn.
- **At `0` the path is the old one.** The only additions are:
  - counters: settled waits and their ns, settlement takes and their ns;
  - one switch read per asking and per arming;
  - one `ARM_DONE_N` load per lock take;
  - one `FREE_EVER` load per `ARMED` wait and per `armed_and_opened` look.
- **Frame line** (`victory_gpu::host`, lean build, appended to `guards' lock per frame`):
  `; port_guard=<0|1|skip|free>: askings past another's arming <a> (<b> blocks told as written and left), askings that waited for one <w> (<ms> ms); armings settled at once <n>, left to the next holder <q> (<s> settled by it, <t> timed waits ran out), settled after a take that may wait <k> (waited <ms> ms)`
  - At `0`, `<w>/<ms>` and `<k>/<ms>` are exactly the load each part removes. **A phase-0 run alone already says whether there is anything to win.**
- **#3760 and #2433 interplay.**
  - Our `alias_protect_unlocked` *is* the hand port of #3760. `port_guard` builds on its `Arming` (one mechanism, no second claim bit set), so the two do not conflict. Upstream, applying #3760 and ca21195b together would double up: two claim schemes over one lock.
  - #2433 (placed_copy vs. relay on the CPU side) is a host-shadow race. It does not touch the guards: our own writes into title memory (`writing`) still open under the lock and wait for armings (`settled`, unchanged by `skip`). With `free`, their take settles queued armings first.

## 5. Tests (RTX 5080 PC, debug lib test exe, every run `--exact`, `--test-threads=1`, below-normal priority beside the running game)
Test exes: `vg-test-1` (the tip's code, first version of test A) and `vg-final` (the tip, less one comment line). Logs: `W\build-max-portguard-tests.log`, `W\build-max-portguard-mutants.log`.

**New tests (229/229 passing runs):**

| test | what it pins | runs |
|---|---|---|
| `an_asking_passes_another_askings_arming_and_tells_it_written` | **`skip`**: an asking of the run block and of the armed view does not wait. Both are told written; the arming's notes are untouched (p clean+armed, x read-only, not clean, armed); nothing published; a third view of the page, not in that arming, stays writable. After: x told again, then covered. **Without `skip`**: it waits, and p is clean by then; the wait is counted. | 20/20 |
| `an_arming_done_while_the_lock_is_held_is_settled_by_its_next_holder` | **`free`**, lock free: settled at once. Lock held by another thread: the arming returns at once (<1 s) with its run read-only and the record queued. The holder of before still sees the old notes. The next take settles first: failed view not guarded, the block that rested on it not clean, nothing armed left, nothing published. | 41/41 |
| `waiters_for_an_arming_go_on_when_its_notes_are_left_to_the_next_holder` | `writing()` waits in `settled`. The arming finishes while a third thread holds the lock. The writer wakes, re-takes the lock (settling the queue) and finds its block writable (disturbed restore). **G3**: once `free` has been on, `title_memory_unmapping` waits for a *lone* arming of its range. | 41/41 |
| `port_guard_races_writers_refreshers_and_mappings` | MAX-ALIASPROTECT's aliased race: 6 writers, a refresher keeping a copy of each view, 2 askers, and a mapper mapping and unmapping a third view 200 times. The parts are mixed over the threads (both / skip / free / neither). Copies end equal to the views; every unmapping finds nothing armed or opening. One run's counters: 1,033 settled at once, 3,364 left to the next holder, 687 blocks passed, 653 askings passed. | 32/32 |
| `no_write_is_lost_between_askers_when_askings_pass_armings` | The views race (3 views plus one coming and going; put-beside, reads in place, `writing`), every thread at level 3 with `guard_outside` + `alias_protect_unlocked` + both parts. One run: 1,275 at once, 2,777 left, 364 blocks passed. | 32/32 |
| `the_guard_lock_line_counts_port_guard` | The line part, exact text. | 21/21 |
| `perf::…the_registry_names_every_switch_once_with_its_old_behaviour_first` | `PORT_GUARD.choices[0] == "0"`; `ALL` 74 → 75. | 21/21 |
| `host::modmenu::…perf_switches_match_their_module` | `SWITCHES` 94 → 95, same var and choices. | 21/21 |

- The first version of the skip test failed (0/1). That was a test bug, not a code bug: its third view was mapped *after* the arming, and the existing rule "a new view opens the other views of its page" rightly opened the armed blocks. Fixed by mapping the third view first and building the arming by hand (`arm_run` + `alias_note`).

**Existing tests, unchanged code paths and the `settle_arming` refactor (207/207):**
- 18 tests × 10 runs, 180/180:
  - aliased races (outside and under the lock);
  - `an_armed_view_that_fails…`, `a_change_of_mapping_and_a_free_wait…`;
  - `guarding_outside_the_lock_answers_the_same`, `one_take…`;
  - the views races: plain, through another view, resting, aliased-unlocked, faults-open-alone at level 3, copies-open-unlocked;
  - level-3 fault/free/not-guarded-again;
  - `kernel_reads_into_guarded_blocks_after_opening`, `a_write_through_another_view…`, `what_the_kernel_writes_through…`.
- Plus 6 single runs, plus the aliased race and the aliased views race 10× each on `vg-final`, plus the aliased line part.

**Mutation checks** (each mutant built, 5 runs per test, 60 s timeout; then the tip restored and byte-compared):

| mutant | killed by | not killed by (expected) |
|---|---|---|
| M1: `Held::new` does not settle left armings | skip/free test 5/5 (assert), waiters 5/5 (hang), both races 5/5 (hang) | — |
| M2: `skip` keeps armed blocks "known clean" | skip test 5/5 | races 0/5: `Asking::hold` keeps askings of overlapping ranges apart, so a race only meets armed *views*, which are never clean |
| M3: `skip` walks a met block (no leave-alone) | skip test 5/5 (third view made read-only) | races 0/5: defence in depth; `alias_note`/`protect_alias` already refuse another's armed blocks |
| M4: G3 wait not widened to lone armings | waiters 5/5 | races 0/5 (their mapper's view is aliased: the old wait covers it) |
| M5: the all-clean shortcut taken with armed blocks | skip test 5/5 | races 0/5 (same reason as M2) |

- **Not checked by a test:** the timed `ARMED` wait (a lost notify after a queued settlement) cannot be forced deterministically. Its worst case is a 500 µs extra wait, counted as `timed waits ran out`.
- **Builds** (BUILD-HOLD taken only around cargo, released each time):
  - `cargo test -j 8 -p victory-gpu --lib --no-run` (1 + 1 + 6 builds incl. mutants);
  - `cargo check -j 8 -p victory-gpu --lib` (lean, non-test).
  - **No new warning** in either; the ones shown are pre-existing.
- **Not run:** full suites (left for a gap), the diagnostics build, and any game.

## 6. Judge plan (stack into the next batch as a live switch; no run of its own)
- **Exe:** MAX's batch exe with `exp/max-portguard` merged (one commit on 9d; conflicts only in `perf::ALL` length / `SWITCHES` length if the other prep ports land too). Fresh byte copy.
- **Launcher:** the batch launcher as is (`VICTORY_GUARD_OUTSIDE=1`, `VICTORY_MAP_DECOUPLE=3`, `VICTORY_ALIAS_PROTECT_UNLOCKED=1` must stay on: `port_guard` only changes their armings). `VICTORY_PORT_GUARD` unset (0) at launch.
- **Where:** heavy route at cap 256, with the per-draw route script (same walk each phase).
- **Phases:** `set_switch port_guard` 0 → 1 → 0 → 1, ~45 s each, same route segment.
  - Optional fifth/sixth: `skip`, then `free`, to tell the parts apart.
  - `alt` (20 s halves) is an alternative if the route is long.
- **Read per phase:**
  1. The new tail of `guards' lock per frame`:
     - at 0: `askings that waited for one` and its ms (the `skip` prize), and `settled after a take that may wait` and its waited ms (the `free` prize);
     - at 1: the waits ~0, `askings past` and `blocks told as written and left` (each a 64 KiB re-copy next asking), `left to the next holder` / `settled by it`, `timed waits ran out`.
  2. `takes waited` ms on the same line (all threads' lock waits; 9d ~3.8 ms/frame), and `waits for such an opening`.
  3. Frame line: `preparing` (copies ms / **MB**: `skip` re-copies passed blocks, so MB may rise slightly), frame ms, us/draw at matched draws.
- **Decide:** if at 0 the two prizes sum to < ~0.5 ms/frame, the port cannot pay here (our 9d already has most of PORT_GUARD's gain through `alias_protect_unlocked`). STOP-RUN as soon as two ABAB pairs agree.
- **Stop at once on:**
  - stale, flickering or mosaic textures (every aliased page is texture memory);
  - `title memory not written`;
  - `refaulted` warnings growing;
  - `timed waits ran out` in the thousands (a missed notify);
  - an access violation or hang.
- **Not in this port (next candidate if the prize is small):** the per-line profile with `prof` shows where the remaining ~3.8 ms of lock waits sit. Upstream's lock-free fault path (faults take no guards' lock at all) is the part PORT_GUARD relied on that we still lack.

## 7. Branch, commit, disk
- Worktree `W\build-max-portguard`, branch **`exp/max-portguard`** from `exp/max-batch9d` 453b55735.
- **Tip `3e95c1b9b614aa32079dc1e89eaa52d3920ae8f6`**: one commit by Marsietiss (repo identity), scrubbed message, with a Credit line for dyshay's port-guard commit ca21195b (trustno1-coder #2415). **Not pushed.**
- Files changed: `watch.rs` (+611/−12, ~330 of it tests), `perf.rs` (`PORT_GUARD`, `PORT_GUARD_CHOICES`, `ALL` 75), `host/modmenu.rs` (`SWITCHES` 95).
- **Merge notes for the batch:**
  - The sibling prep ports (cheapprep, epochs) also lengthen `perf::ALL` / `SWITCHES`. Keep every entry and fix the lengths.
  - `guard_lock_line` gains a trailing part. Its format test checks the part only.
- **Disk:** the worktree's `target\` (seeded from 9d's debug target, 1.7 GB) was **deleted** after the last check. Only the source and the commit remain. No release exe was built here (MAX builds the batch exe). C: 151.6 GB free afterwards.
