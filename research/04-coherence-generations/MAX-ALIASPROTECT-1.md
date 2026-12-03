# MAX-ALIASPROTECT-1: aliased blocks change protection outside the guards' lock (#3760, ported by hand)

Kit: **GDKX 10.0.26100.9661 (2026.10)**, `[kit-dir:52e6d8ab]`. Paths below are relative to `[kit-docs-root]/`. I wrote everything in my own words; no kit text is copied. No game run, nothing pushed.

**Contract question first: does this change what the console lets the title or the GPU see, or when? No.** Only host bookkeeping moves: which protection change runs under which lock. Every refresh still sees every CPU write through every view before the next submission. Tests below check that.

## 1. Kit answer (question 1)
- `[kit-ref:e9704767]` (Remarks and example):
  - one physical page may be mapped at several title addresses, and all its mappings must use the same caching;
  - the example writes through one mapping and compares through the other at once, with no fence or flush between;
  - a map call over mapped pages replaces them, and mapping with no page list decommits the range.
- `[kit-ref:9ab2a59d]`: freed pages go back to the memory manager. Nothing in the kit lets a title's mapping keep any state across that.
- MAX-GDKX-TRACKING-1 §1.3 (already mined): the GPU may count on a CPU write only at a point the title orders (a submission, or a GPU wait on a value it wrote). Aliasing adds no rule there.
- **So our write tracking must guarantee, when the protection of all views of a block changes outside the guards' lock:**
  - **G1, no lost write.** Every asking that begins after a write lands, through any view, tells the block as written at every view whose range it asks. A host copy taken from any view before the next submission holds the write.
  - **G2, no window.** No view of a page is writable while another view of it is noted clean or published (`PUBLISHED` is read with no lock). All notes change under the lock before the first view turns writable. A view that is armed (noted read-only, not yet read-only) is counted on only by the asking that arms it, and that asking takes back whatever rested on it if its change fails.
  - **G3, no protection change on other memory.** Once the runtime unmaps, remaps or frees a range, no change that began before lands on it afterwards. On the console the next mapping there is new memory; a stray read-only page there would be a fault nobody owns, or a failed kernel write.
- No kit file or text is copied here.

## 2. What #3760 does, and how it maps onto our tree
- #3760 (ScymicX, `2789218a0d6a`) is written against upstream's `guard()`. It moves both the primary and the aliased-view `VirtualProtect` of an **asking** out of `GUARDS`:
  - `PROTECTING` bits mark the blocks in flight;
  - a `PROTECT_GATE` RwLock is held for reading by askings and for writing by everything that opens, unmaps or frees;
  - faults spin on `PROTECTING`;
  - `pending_clean` re-checks all alias partners before a block is noted clean.
- Our tree differs. KainanP's `GUARD_OUTSIDE` (`Arming`) already arms runs with no other view outside the lock, with `arming`/`disturbed` and askings waiting in `settled`. And the split (`open_alone`, level 3) already opens lone blocks outside the lock under `OPENING`. So the port reuses those instead of adding a second gate:

| #3760 | Here |
|---|---|
| `PROTECTING` marks | `Guards::arming` (asking side) and `OPENING` (fault side) |
| `PROTECT_GATE.write()` in mutators | `armed_and_opened`: a mapping change or free waits for the armings and openings of its range while `ALIAS_ARMINGS != 0` (none: one load) |
| faults spin on `PROTECTING` | a fault on an armed block opens it under the lock and marks it `disturbed`, and the arming makes it writable again when done (KainanP's rule) |
| `pending_clean` re-verification | `Arming::rests_on`: each block noted clean records the armed blocks it rests on; a failed change uncovers them before the asking returns |
| `restore_rw` | the existing `disturbed` restore, extended to the other views |
| word-batched `Bits`/`publish_pairs` | **not ported** (separate micro-optimisation; independent of the lock) |

- **Added beyond #3760: the fault side** (the brief's 228-a-frame aliased faults under the lock). This is the same design as MAX-ALIASFAULT-1's D1. See §6.

## 3. Branch
- Worktree `W\build-max-aliasprotect`, branch **`exp/max-aliasprotect`** from exp/max-batch8 `921269a71`. Own `target\` (seeded from batch8's debug target).
- **Tip `ec5e81c4590df531a2a576850c9947a4194f6cbc`**. Three commits on 921269a71, all by Marsietiss with scrubbed messages:
  - `52ef15485`: the switch, both sides, counters, tests. Carries the Credit line for ScymicX / trustno1-coder #3760 `2789218a0d6a`.
  - `4c43ad43f`: the fault test also checks that the other view is unpublished.
  - `ec5e81c45`: `cover_armed` counts its asking in `ALIAS_ARMINGS` before it arms any view, and `armed_and_opened` looks at openings again after any wait.
- Not pushed.
- **Lean exe** (`cargo build --locked --release -p victory`): `build-max-aliasprotect\victory-aliasprotect.exe`, 13,374,464 B, sha256 `1ef6e57342329027fac73c354282b7173122d88cc80faa53883be4e6ab0d7faa`. The strings for the new switch and line part are present. Not copied to play-coolfox (one fresh byte copy per run, made by whoever runs it).
- Files: `watch.rs` (+~900 lines, ~600 of them tests), `perf.rs`, `host/modmenu.rs` (switch registry 63 / menu 83).

## 4. The switch
`alias_protect_unlocked` / `VICTORY_ALIAS_PROTECT_UNLOCKED`, live. Choices `0` (default: the old path), `1` (both sides), `fault`, `guard` (one side alone, to tell the gains apart), `alt` (20 s each of 0 and 1).
- It is read once per fault (`alias_sides().0`) and once per asking (`alias_sides().1`).
- At 0 the behaviour is the old path. The only additions are counter adds, one `ALIAS_ARMINGS` load in `protect_alias`, `rearmable` and the free/unmap paths, and a `g.aliased` read per fault.
- **Fault side** needs the split: `guard_lock_split` or `map_decouple=3` (batch 8 runs 3).
- **Asking side** needs `guard_outside` (`VICTORY_GUARD_OUTSIDE=1`, on in batch 8).

## 5. Design and invariants
### 5.1 Fault side (`open_aliased_note`, `install::on_write`)
- Under the lock, for a guarded, aliased block that is not being armed:
  1. It works out the blocks whose protection changes. That is the block alone with `VICTORY_OPEN_ONE_VIEW` on (the default), or the block plus every guarded view of its page with it off.
  2. If any of them is being armed, the locked path runs.
  3. It claims `OPENING` for all of them, all or none (`SOLE` cleared first, as `open_alone_note`). If one is held by another, the locked path runs.
  4. It makes exactly `open()`'s notes: every view of the page not clean and not published (one-view), or the views' alias marks dropped (all views). Then every opened block is not guarded, not clean, not published.
- Lock let go: `open_alone_finish` for each block (VirtualProtect RW, keep_ahead, `PROTECTED`/`OPENING` cleared).
- **G2:** all notes come before any change (Biskwit 7dfa5eb9's order is held by construction).
- **No re-arm mid-opening:** `busy` is checked by `rearmable`, `protect_alias` and `alias_note`.
- **G3:** `title_memory_changed`, `title_memory_freed` (both forms), `writing` and `kernel_writing` already wait for `OPENING` over their range. A view's own range covers its claimed block.
- **Locked path stays:** with the switch off, with the split off, for a block (or view) being armed, or when a claim is held. This is counted as "under the lock (fell back or off)".

### 5.2 Asking side (`guard_run`, `arm_run`, `cover_armed`, `alias_note`, `Arming::arm`)
- **Under the lock:** a written run with other views is noted read-only, clean and in `arming` (as a lone run). `cover_armed` then does what `cover` does, with each other view's change left to the arming (`alias_note`):
  - **not guarded:** noted read-only (`PROTECTED`, `protected`) and armed, not clean, provided it is not left alone, resting or busy (as `protect_alias`). The covered block rests on it.
  - **armed by this asking and still guarded:** counted, and the covered block rests on it.
  - **armed by another asking, or opened meanwhile:** not counted, and the covered block stays not clean.
  - **guarded and settled:** counted unless busy (as before).
- The guard loop's "guarded but not clean" branch uses `cover_armed` too when the switch is on.
- **Outside the lock:** the runs' changes, then each other view's (one block each, the `guardable` check as `protect_here`).
- **Under the lock again:**
  - failed runs: as before;
  - failed views: not guarded, not clean, not published;
  - **every block that rested on a failed change: not clean, not published** (before the asking returns, so before its publish);
  - `arming` cleared;
  - `disturbed` blocks made writable again;
  - `SOLE` for runs;
  - `ALIAS_ARMINGS` minus one;
  - `ARMED` notified.
- **Why the answers stay right (G1):**
  - Until the change, a write through any view lands with no fault and is in the asking's own copy, which reads after `arm` (the views are the same bytes).
  - Other askings of the armed blocks wait (`settled`). The kernel's writes wait. `publish` skips armed blocks.
  - A fault after the change but before the notes are settled opens under the lock and marks the block `disturbed` (KainanP's rule, unchanged).
- **The bug the race test found (and the fix): an armed block must never be counted on by anyone but its arming asking.**
  - In the first build, `alias_note` treated a block that was armed by another asking and opened meanwhile (not guarded, still in `arming`) as a fresh view. It armed it again.
  - The first asking then ended by making it writable again (`disturbed`), while the second asking's notes said read-only and its covered block clean: a lost write. The test failed in 6 of 6 runs.
  - The fix has three parts:
    - `alias_note` refuses any block in `arming` that is not its own, guarded one;
    - `protect_alias` refuses a block in `arming` while `ALIAS_ARMINGS != 0`, both to count it and to protect it;
    - `rearmable` refuses one too.
  - After the fix: 300/300 and more (§7).
  - **The old path has the same hazard in a rarer form** (`protect_alias` on a disturbed block of KainanP's arming). It is not reachable there unless a run that had no other view gets one while armed. It is left as it was at switch 0 (byte-identical path).
- **G3:** while any arming with other views is under way (`ALIAS_ARMINGS`), `title_memory_changed` (unmapping and remapping) and both free paths wait in `armed_and_opened`. They wait on `ARMED` with the lock let go for armings of their range, and on `OPENING` for openings, looking again after each wait.
  - The unmapping range is already `changing` (left alone) by then, so nothing arms it afterwards.
  - KainanP's lone-run armings at switch 0 still do not wait (the old transient: a change lands, then is undone, on memory the runtime has just remapped). It is unchanged and noted as a follow-up.

### 5.3 Counters (on the guards' lock frame line, `victory_gpu::host`, lean)
`...; alias_protect_unlocked=<0|1|fault|guard>: aliased faults <a> protected unlocked (notes <n> ms under the lock, changes <c> ms outside), <u> under the lock (fell back or off); aliased guards <r> blocks armed outside the lock (<v> other views, <vms> ms), <ru> under it`
- All values are per frame.
- `u` and `ru` count at 0 too, so the A phase of an ABAB shows the load the B phase moves.
- `n` answers the MAX-ALIASFAULT refuter's question: how much hold is left under the lock, with `pages_of` inside it.

## 6. MAX-ALIASFAULT-1 (the design workflow): agreements and differences
- **Agree:**
  - the per-second correction: ~228 aliased locked opens a frame, ~26 ms of waits a frame over all threads;
  - the kit reading;
  - the D1 design and its invariants I1-I4: every note change under the lock with the siblings first, busy refusal, waits for `OPENING`.
- **This branch already contains D1** as the fault side of `alias_protect_unlocked`; use `fault` to judge it alone. D1 does not need to be built on top separately.
- **Differences:**
  - **One switch.** D1 had its own switch (`alias_open_alone`); here it is one switch with `fault`/`guard` choices, which gives the same separation in one A/B.
  - **One-view off.** D1 falls back with `VICTORY_OPEN_ONE_VIEW=0`; here all guarded views are claimed and opened outside the lock (tested).
  - **#3760 merge risk (D1's I5/T6).** The two were built together here, and the views race and the new race test run both sides at once.
  - **D1's T3 hook.** The order is asserted directly in `an_aliased_fault_notes_every_view_and_opens_outside_the_lock`, instead of D1's hook in `open_alone_finish`.
- **Not done here:**
  - D2 (`gpu_only_views`) and C1' (the copy-destination origin bit);
  - `pages_of` taken before the lock with a views generation number (D1 v1.1). Judge first by the `notes ... ms under the lock` counter.

## 7. Tests (RTX 5080 PC, no game running, BUILD-HOLD around every cargo; each run `--exact`, one test per process, the tip's test exe)
**New tests:**

| Test | Runs |
|---|---|
| `aliased_protection_outside_the_lock_races_writers_refreshers_and_mappings`: 6 writers through two views (fault or `writing` first; switch flipped per write), each asking at either view after its write; a refresher keeping a copy of each view; 2 askers flipping the switch; a mapper mapping, writing, asking about and unmapping a third one-block view 200 times. Checks: every write is told; the copies end equal to the views, and the views to each other; every unmapping finds nothing opening or armed in its range; both sides' counters rose. | **300/300**; with `VICTORY_OPEN_ONE_VIEW=0`, 100/100 |
| `no_write_is_lost_between_askers_when_aliased_blocks_protect_unlocked`: the existing views race (3 views plus one coming and going, put-beside, reads in place, `writing`) at level 3 with the switch and `guard_outside` on | **300/300**; with all views opening, 100/100 |
| `an_aliased_fault_notes_every_view_and_opens_outside_the_lock` (the order: every view not clean and not published before the change; both views told meanwhile; a kernel write and a free wait; a real fault counted out; switch off counted under) | 100/100; all views opening, 100/100 |
| `an_armed_view_that_fails_leaves_what_rests_on_it_written` (a test hook fails one view's change) | 100/100 |
| `a_change_of_mapping_and_a_free_wait_for_an_arming_with_other_views` (another asking's `protect_alias` refuses the armed view) | 100/100 |
| `aliased_protection_under_the_lock_races_...` (the same race, switch off: the control) | 100/100 |
| `the_guard_lock_line_counts_aliased_protection_changes` | 100/100 |

- **Existing lock, split, level-3, open_unlocked and views tests, 100 runs each, 24 tests, 2,400/2,400:**
  - the split and level-3 tests (8): `a_block_opened_outside_the_lock_...` (with and without level 3), `faults_opening_alone_race_...` (both), `no_write_is_lost_..._faults_open_alone` (both), `freeing_waits_...` (both);
  - `a_slow_protection_change_does_not_hold_the_guards`, `wait_for_an_opening_sleeps_after_20_ms`, `the_level_three_line_says_what_still_waits`;
  - the 6 open_unlocked tests;
  - `guarding_outside_the_lock_answers_the_same` (Arming was reshaped), `one_take_of_the_guards_answers_the_same`;
  - `no_write_to_views_...`, `no_write_to_resting_views_...`, `no_write_through_another_view_...`, `a_write_through_another_view_is_reported_at_the_guarded_one`, `freed_memory_leaves_no_notes_at_every_decouple_level`.
- **Once:** the whole `watch::` module single-threaded, 99/99. `perf::` + `host::modmenu::` + `shadow::landing_tests::`, 57/57 (registry: `choices[0] == "0"`, `alt` last).
- **Mutation checks** (each applied, built, 10 runs per named test, then the original put back and rebuilt, byte-compared):

| Mutation | Killed by |
|---|---|
| M1 `alias_note` counts a block armed by another asking (the bug found) | race 10/10, views race 9/10 |
| M2 the fault leaves the other view clean | fault test 10/10, race 10/10 |
| M3 mapping change/free do not wait for armings | wait test 10/10, race 7/10 |
| M4 a failed view does not uncover what rests on it | failed-view test 10/10 |
| M5 `protect_alias` counts an armed block | wait test 10/10, race 2/10 |
| M6 the fault opening claims no `OPENING` | fault test 10/10, race 10/10 |
| M9 the fault leaves the other view published | fault test 10/10, race 10/10 |
| M10 `cover_armed` not counted in `ALIAS_ARMINGS` | race 3/10 |
| M7 `rearmable` takes an armed view | **survived** (0/10 race and views race; 3/10 before the ec5e81c45 change). It is defence in depth: since every cover that arms views is counted, the case needs a view armed by one asking, opened, and then reached by another asking's own range between its runs. No test reaches that reliably. |

- **Not run:** the full victory-gpu and victory-shader suites (left for a gap with no queued runs), the diagnostics build, and the whole watch suite at 8 threads (MAX-LEVEL3-1 §4 known cross-test flakes).

## 8. Judge plan (stack into the next batch as a live switch; no run of its own)
- **Build and launch:**
  - The exe is `victory-aliasprotect.exe` above, or the batch-9 merge of this branch. Use a fresh byte copy.
  - Use the batch-8 launcher with `VICTORY_ALIAS_PROTECT_UNLOCKED=0` added. Keep `VICTORY_MAP_DECOUPLE=3` and `VICTORY_GUARD_OUTSIDE=1`: the fault side needs the split, the asking side needs guard_outside. `VICTORY_OPEN_ONE_VIEW` stays unset (one view).
  - It fits beside the other batch-9 items; it adds no launch-time change.
- **Where:** heavy spot, the free-roam save, cap 32 as in batch 8's self-judge, so the numbers match the 27.2 ms of `083009`.
- **Phases:** `set_switch alias_protect_unlocked` in the order 1, 0, 1, 0, about 45 s each, on the same walk n=6 as batch 8. Then, if time allows, one phase each of `fault` and `guard` to tell the sides apart. `alt` (20 s halves) is an option.
- **Read in each phase** (all on the guards' lock frame line under `victory_gpu::host`, plus the `map decouple=` line, per second):
  1. `guards' lock per frame ... takes waited <ms>`: the main number (26-27 ms at 0). #3760's [T] gives about 18.5 -> 2.8 for the asking side alone.
  2. The new part: `aliased faults <a> protected unlocked (...), <u> under the lock`.
     - At 0, `u` is about 228 and `a` is 0.
     - At 1, `a` is about 228 and `u` is near 0.
     - `notes ... ms under the lock` is the hold that is left (`pages_of`). If it is large, D1 v1.1 (views looked up before the lock) is next.
     - `aliased guards <r> blocks armed outside the lock (<v> other views)` against `<ru> under it`: at 0 all of it is `ru`.
  3. `map decouple=` level-3 part: `still under it (N aliased` falls from about 5.5k/s; `waits for an opening outside the lock` may rise.
  4. Prep ms and us/draw at matched draws (5.2-5.8k), and frame ms. The sure gain is lock waits; the wall gain may be small (Biskwit, P3-AB1 precedent).
- **Stop at once on:**
  - any stale, flickering or mosaic texture in a 1 phase: every aliased page is texture memory, so a lost write shows as an old or mixed texture;
  - `title memory not written` warnings;
  - `refaulted` warnings growing;
  - an access violation.
- **Otherwise:** STOP-RUN as soon as two ABAB pairs agree on takes-waited ms and the counters.
