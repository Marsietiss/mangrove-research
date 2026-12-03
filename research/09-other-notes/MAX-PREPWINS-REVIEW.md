# MAX-PREPWINS-REVIEW: an independent review of portguard, cheapprep and epochs

**Kit:** GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`). I read it only through our findings notes (MEM-5, MEM-7, MEM-12, AL-1, AL-2, AL-8, SY-2), and I copied no kit text.

**What I did:**
- Reviewed each diff against `exp/max-batch9d` 453b55735 and read the three write-ups and their logs.
- Ran pairwise `git merge-tree` checks, plus a check against the uncommitted title_wins v2/v3 work.
- Built one integration test exe from a three-way merge and ran targeted tests across the ports.

No game was launched and nothing was pushed.

## Verdicts

| port | tip | verdict | one line |
|---|---|---|---|
| portguard | `exp/max-portguard` 3e95c1b9b | **MERGE** (one small fix advised, not blocking) | At 0 it runs the old path and keeps G1-G3. It has one lost-wakeup window the first time `free` turns on (bounded by the next arming). |
| cheapprep | `exp/max-cheapprep` a425480d4 | **MERGE** | At 0 it runs the old path. The index finds a superset of what the walk finds and every mutation path goes through it. The fan-out join is unchanged. |
| epochs | `exp/max-epochs` 92a23194e | **MERGE** (judge carefully) | The protocol is sound: count in, then take the number, then the reader waits. At 0 it runs the old path. Its tests left no logs in W, so I re-ran them here and they pass. The open risk is that a reader has no bound on how long it waits. |

## Question 1 (kit) for each port

- **portguard:** host bookkeeping on the write-visibility path. It changes who waits and who settles an arming's notes. It never changes when a title store becomes visible. Console contract: MEM-5 / AL-1 / AL-2 (every store before a submission reaches it, through any view of the page) and MEM-7 (no fault or stall in a store, so shorter waits are closer to the console). G1-G3 are argued below and tested.
- **cheapprep:**
  - The fan-out is host-only. `wide_with` still returns only once every job has finished, so the MEM-5 join holds.
  - The title-write index would decide observable things (which fills, refreshes and textures run before our write into title memory). It is host-only by construction: it is a superset lookup, and each item it finds goes through the same `over()` test the walk uses (written_at contract, SY-2 order). Aliased and empty writes still take the full flush.
- **epochs:** host bookkeeping; the kit has nothing on how we lock our journal. Contract: an answer under number n holds every note below n, parts included (MEM-5). The reasoning in section 3 supports it, and the tests (re-run here) check it.

## 1. portguard

**Switch-off path.** At `port_guard=0`, nothing changes in what is decided:
- `asked_settled(..., skip=false)` is the old `settled` plus two counters.
- `Arming::arm` does the old blocking take plus a counter. The settle body moved unchanged into `settle_arming`. I checked it line by line, including the `drop(held); ARMED.notify_all()` order.
- `Held::new` adds one `ARM_DONE_N` load.
- `Held::wait` and `armed_and_opened` each add one `FREE_EVER` load.

The machine code differs, but the decisions are the same.

**Caveat:** `FREE_EVER` stays on. Once `free` or `1` has been on, a later phase at 0 still uses timed `ARMED` waits and the widened G3 wait. In an ABAB run, the 0-phases after the first 1 are not the pure old path. Read the "prize" counters (`askings that waited for one`, `settled after a take that may wait`) from the **first** 0 phase.

**Lost writes and ordering.**
- **G1 (skip).** An asking of another view meets `x`, which another arming holds. It tells `x` as written and leaves it alone.
  - `x` is not clean: armed views are noted protected but not clean. So every later asking tells `x` again until a cover reads it after its protection change.
  - A store made between B's read and A's `VirtualProtect` is therefore taken at B's next asking. That is the same race-with-the-submission window the old path had.
  - Run blocks cannot be met: `Asking::hold` keeps askings of overlapping ranges one after another.
  - `PUBLISHED` is never set for `x`.
  - Verdict: OK.
- **G2 (free).** All four paths that take the guards' lock (`guards`, `guards_urgent`, `guards_if_free`, and `Held::wait`'s re-take) go through `Held::new`, and `Held::new` settles the queue before the caller looks. The asking's own publish takes the lock. So "what rested on a failed change is not clean, and `PUBLISHED` is cleared" lands before anything of it is published. Lock-free readers (`PROTECTED`, `PUBLISHED`, `SOLE`) only ever see the conservative side. Verdict: OK.
- **G3.** `armed_and_opened` waits for every arming once `FREE_EVER` is on, and queued records are settled at the take, before the range goes. Verdict: OK.

**Lock order.**
- `ARM_DONE` is a leaf lock. It is taken under GUARDS in `Held::new`, taken without GUARDS in `arm`, and released before `settle_arming` runs. No inversion.
- `settle_arming` now runs at any guards take, including fault-handler takes. Its callees:
  - `lazy::keep_ahead` returns early on re-entry (`INSIDE`);
  - `wtaudit::protected` only adds to counters;
  - `uncommitted_end` / `placeholder` are kernel queries.
  - These are the same calls `arm()` made before under the same lock, so there is no new lock edge. The cost is that a fault handler may pay for settling someone else's arming (cheap bit work, plus VirtualProtect only for blocks opened meanwhile).

**Finding P1 (small, not blocking): lost wakeup the first time `free` turns on.**
1. Waiter W, holding GUARDS in `Held::wait`, reads `FREE_EVER == false`, then calls the untimed `cv.wait`.
2. Between W's load and W's sleep, arming A stores `FREE_EVER = true`. Its `try_lock` fails because W still holds the lock, so it queues the record and calls `notify_all`. Nobody is waiting yet.
3. W then sleeps untimed until the next `ARMED` notify from any arming.

In game, armings run every frame, so the stall is under a frame and happens once per process. In a quiet test it is a hang until the next arming.

Fix, about 3 lines: in `arm()`, `if port_parts().1 && FREE_EVER.swap(true, SeqCst)` takes the queue path. Otherwise this one arming takes the old blocking path, which notifies after W is already waiting, because A had to wait for W's lock.

**Other notes.**
- `free` relies on a 500 µs timed wait after every queued settle that is missed. Watch `timed waits ran out` in the frame line.
- Fault latency now includes settling queued armings.

**Tests.** The logs agree with the write-up:
- `build-max-portguard-tests.log`: the first skip test failed once (a test bug, as described), then the 20/20, 41/41, 32/32 and 10/10 rows.
- `-mutants.log`: M1-M5 killed by the deterministic tests, as claimed.
- `-check.log`: the 42 warnings are pre-existing.

## 2. cheapprep

**Switch-off path.**
- `wide()` = `wide_with(jobs, None)`: the same `notify_all`, no clock read (`since` is `None`).
- `wide_each_at` / `wide_each_from_at` call the old functions straight away.
- `push_fill`, `push_due`, `ahead_insert`, `texture_due_at` and the `refresh_front` closure behave the same with `keyed: None` (one extra compare in `ahead_insert`).
- `title_written_at` takes the walk.

Old path: yes.

**Index completeness.** I grepped every mutation of `fills`, `due`, `refreshes`, `ahead` and `textures` in `host.rs`:
- Every insert or growth is noted.
- Removals need no note: `flush_one` (`swap_remove` plus `ahead.remove`), `title_wrote`'s retain, `title_written`, `fill`, `flush` and `refresh_textures`.
- Refreshes are looked up by key through `self.index`, so `swap_remove` position changes are harmless. `fills` and `due` are found by position, but they only grow by push and are emptied whole (`fill`, `refresh_textures`).
- Order is unchanged: fills, then refresh-or-due, then forget. `ahead` and `textures` are hash maps that are never walked in order.
- Writes over 64 MiB, aliased writes and empty writes take the old path.

Verdict: OK.

**Fan-out.**
- Every number is visited once, and the join is unchanged.
- Fewer helpers are woken with `notify_one`; the calling thread drains the queue, so nothing waits on a wake that never comes.
- A pass misjudged as small runs inline on the submit thread. Learning half the gap upward softens this.
- `learn` does load-then-store without an atomic update. The race is benign: it only nudges the estimate.

**Tests.** The logs agree:
- `build-max-cheapprep-tests.log`: the 6 new tests plus groups at 0 and at 1.
- `-locktests.log` / `.raw`: 130 ok, 0 FAILED.
- clippy log present.

## 3. epochs

**Switch-off path.** Map behind `JOURNAL` as before. Additions:
- `epochs_start()`: one `try_write` at first use, never a wait; it does nothing at 0.
- One `EPOCHS_GEN` load per call.
- `ASKED` is `SeqCst` (the same `lock xadd` on x86).
- `journal_now`, `note_found`, `note_landed` and `answer_ahead` at even generation do exactly what the inlined old code did. I checked each, including `landed_beside`'s `before` from `j.note`.

Old path: yes.

**Protocol.** I re-derived it.

*Writer:* `leaf_made` (CAS, `SeqCst`), then count in (`SeqCst` RMW), then take its number (`ASKED`, `SeqCst` RMW), then the `fetch_max` stores, then count out (`Release`).

*Answers that wait.* There are two cases, and both hold:
- **Reader takes its own number (`journal_now`).** The reader's `ASKED` RMW reads from the writer's release sequence, so the writer's leaf pointer and count-in are visible to it. A count read as 0 synchronizes with the count-outs of every writer through the RMW release sequence.
- **Reader uses `ahead_asked` (`answer_ahead`, `asked`).** The asking that set `ahead_asked` read from the writer's `ASKED` RMW and then released the journal lock. The reader takes that lock, so the same happens-before chain reaches it.

*Quick checks (GiveUp).* A partial view of a concurrent multi-leaf note only ever errs toward "something new", which is conservative.

*Moves between map and table.* The generation change and the count-in form a Dekker pair (both `SeqCst`). A new leaf that the switcher's `leaves()` missed implies the writer sees the new generation.

*Two semantic differences from the map, both conservative:*
- `fetch_max` lets an answer include notes numbered above its own, which leads to an extra copy.
- `landed_epochs` gives `before` as `u64::MAX` when another writer is under way on the leaf, which also leads to an extra copy.

`parts_since` = max(part, whole) matches the map's `or_insert([before; 16])` in every sequence I traced (parts, then whole, then parts).

**Risks.**
- **Finding E1 (perf, watch it):** the reader's wait in `Leaf::settled` has no bound and waits for **every** writer on the leaf, including writers whose numbers are higher than the reader's.
  - A 64 MiB leaf under a steady stream of notes could hold a reader in spin, then yield, then 20 µs sleeps.
  - A long `ask_ahead` noting thousands of pages holds its count on those leaves for the whole loop.
  - This shows as `waits for notes under way` ms.
  - A later improvement: let readers wait only for writers whose numbers are lower than their own (a per-leaf minimum of the numbers under way). Not needed to merge.
- The table → map move is O(pages noted) under `journal_mut`, one stall per flip, as the write-up says. Don't judge with `alt`.
- The table is never freed (about 25 KiB per leaf). Fine.
- No reader waits while holding GUARDS: `note_found` runs after `guard()` has returned. The quick checks under the journal read lock use GiveUp, never Wait. Writers never block while counted in, so there is no deadlock edge.

**Tests:** no `build-max-epochs*.log` exists in W. Only the write-up's numbers were there, and the agent's scratch files hold no output. **I re-ran them** (see section 5): all pass.

## 4. Cross-port and merge

**Textual merges.** Each pair (`git merge-tree`) conflicts only in `perf.rs` (the `ALL` length and the test asserts) and `host/modmenu.rs` (the `SWITCHES` length). `watch.rs` auto-merges for portguard × epochs. All three together give `ALL` 77 and `SWITCHES` 97, and both registry tests pass.

**Pre-resolved merge.** `W\build-review-prepwins`, detached at **a58baff8b**, holds 3e95c1b9b + epochs + cheapprep with the registry fixed. It is local only, its `target\` is deleted, and MAX can take the resolution from it.

**title_wins v2/v3** (uncommitted in `W\build-max-titlewins`, branch based on 9c aa56a2df6, not 9d). I checked it with `git stash create` against each port: conflicts only in `perf.rs`, `modmenu.rs` and `land/tests.rs`. That last one comes from 9c vs 9d, not from these ports. `watch.rs`, `host.rs` and `shadow.rs` auto-merge.

Semantically:
- title_wins' `arm_for_title` / `arm_for_gate` use the same `Arming`. Its new `title` field sits next to portguard's `ArmDone` split and auto-merges.
- With `free`, a gate arming's protection change still happens before `arm()` returns; only its notes are deferred. A deferred restore of a block opened meanwhile shows up as one more fault that settles and opens it.
- With `skip`, gate-armed blocks are not clean, so they are told as written. G1 holds.
- title_wins v3's `try_guards()` goes through `Held::new`, so it settles the queue too.
- epochs does not touch `landing_note` / `LANDED`.

**alias_protect_unlocked / map_decouple=3 / written_at.**
- portguard builds on `Arming` and `OPENING`, and the faults-open-alone level-3 race passes with port_guard=1 and written_epochs=1.
- `written_at` is host-side. The written_at byte test passes with cheap_prep=1, written_epochs=1 and port_guard=1 together.

**Lock order across ports.**
- epochs adds no lock.
- portguard adds the leaf lock `ARM_DONE`.
- cheapprep adds none, but moves small passes onto the calling thread. With written_epochs=1 that thread could be the one waiting in E1, so judge the switches in separate phases and don't flip two at once.

## 5. Tests run for this review

**Build.**
- Merged exe built under BUILD-HOLD (held only around cargo): `cargo test -j 8 -p victory-gpu --lib --no-run`, debug, rc=0.
- 28 warnings in the lib-test build. I did not compare them with the base build.
- Target dir deleted afterwards (1.7 GB).

**Runs.**
- Every test run `--exact`, `--test-threads=1`, 180 s timeout per run.
- Log: `W\build-review-prepwins-tests.log`; build log: `W\build-review-prepwins-build.log`.

| set | env | result |
|---|---|---|
| epochs `epochs::tests` (4) | written_epochs 0 | 3/3 each |
| epochs `watch::epochs_tests` (6 deterministic) | 0 | 5/5 each |
| epochs `no_note_is_lost_under_concurrent_writers_and_readers` (500-round randomized) | 0 (the test drives the switch itself) | 3/3 |
| portguard race, askings-pass race, aliased-unlocked race, views races (plain, through another view, faults-open-alone level 3), aliased outside-lock race | **written_epochs=1 + port_guard=1** | 5/5 each (7 tests) |
| portguard deterministic: skip, free with lock held, waiters | written_epochs=1 | 5/5 each |
| `written_at_does_first…`, `landings_title_writes_and_light_refreshes_at_once`, `cheap_prep_title_writes_forget_the_same_as_the_walk`, `cheap_prep_index_finds…`, `cheap_prep_passes_visit_every_number_once`, `all_jobs_run_before_wide_returns` | **cheap_prep=1 + written_epochs=1 + port_guard=1** | 3/3 each |
| perf registry and modmenu `perf_switches_match_their_module` after the 3-way merge | none | 1/1 each |

Total: 29 tests, 120 runs, 0 failures.

**Not run:** full suites, the diagnostics build, any game.

## 6. For MAX's batch

1. **Merge order:** portguard, then epochs, then cheapprep (or take a58baff8b). Fix the registry lengths: 77 / 97 on 9d.
2. **Optional fix before merging:** P1, the 3-line `FREE_EVER.swap` change in `Arming::arm`.
3. **Launcher:** keep `GUARD_OUTSIDE=1`, `MAP_DECOUPLE=3` and `ALIAS_PROTECT_UNLOCKED=1`. All three new switches unset (0) at launch.
4. **Judging:**
   - Live ABAB, one switch at a time, about 45 s each, in the same session. Never two flips together.
   - portguard: read its prize from the first 0 phase (P1 caveat).
   - epochs: needs the diagnostics build for the lock-wait line. Skip the first line after each flip.
   - Stop on growth in `waits for notes under way` (E1) or in `timed waits ran out` (P1/free).
   - epochs touches copies, so the user's picture check comes before any push.
