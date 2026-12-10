# MAX-OPENUNLOCKED-1: our copies open a lone guarded block with no take of the guards' lock (`open_unlocked`)

Written 2026-11-30, 06:10-08:40 PC clock. No game run, nothing pushed, no exe made.
**Tip: `ca2e3eb5b`** on `exp/max-openunlocked` (one commit on 40e1e6bc3, author Marsietiss). Files: `crates/victory-gpu/src/{watch.rs, perf.rs, host/modmenu.rs}`.
Kit: **GDKX 10.0.26100.9661 (2026.10)**, text unpack `[kit-dir:52e6d8ab]`. The doc paths below are relative to `K = ...\full\[kit-docs-root]/`. Everything is in my own words, with no kit text copied.
Source: [trustno1-coder/VIctory-NVIDIA PR #3604](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3604) (diagnostics, by ACSchafer) and mstrmoos's comment of 2026-11-30 03:28Z (RTX 5080, [T]), read with `gh api` (GET only). His fix is not pushed, so ours is designed from his description and our own code. Credit: [trustno1 #3604](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3604) / mstrmoos.

Tags: **[KIT]** the kit · **[CODE]** our code · **[T]** a tester's number · **[INF]** my inference.

## 1. Kit answer (question 1): the console contract for a title CPU write to GPU-visible memory
1. **It never traps, and it never waits for another thread.** [KIT]
   - Pages are resident from allocation, and write tracking on the console is a kernel page-table feature (write-watch bitmaps, kept for PIX). It is not a fault.
   - Sources: `[kit-ref:09a0da96]` (write watch on graphics allocations when PIX capture is possible), `[kit-ref:416c7bcb]` (pool tag `Mmww`), and GDKX-FREEZE-1.
   - **No lock.** No kit page has a CPU store to graphics memory synchronize with anything but the title's own threads. The "one writer at a time" rule for cached non-coherent memory is the *title's* duty (`[kit-ref:2ab7229e]`, the cached-garlic rules), not a system lock.
2. **Visibility comes only at points the title orders.** [KIT]
   - The GPU is owed a CPU write from the next submission, or from a GPU wait on a value the title wrote (MAX-GDKX-TRACKING-1 §1.4; GDKX-GENERAL-FINDINGS 1.x).
   - Before that point the title drains the CPU side itself:
     - write-combined memory: a store fence;
     - cached non-coherent memory: a cache write-back of the range;
     - coherent memory: nothing.
   - Sources: `[kit-ref:0238014e]`, "[REDACTED: kit quote]", about lines 291-357, checked again today. For CPU-written cached non-coherent memory, the ranges in both caches must be flushed before the GPU reads (about line 330). Also `[kit-ref:3f277511]` (GPU caches are non-coherent).
   - The driver flushes nothing on its own. There is no flush at an `ExecuteCommandLists` boundary (`[kit-ref:9e5961b5]`, per GDKX-FRAMETIME-2).
   - A write that lands after the submission point is **not** owed to that submission.
3. **A page may be shown at several addresses.** All its mappings share the cache attributes, so a write through one alias is a write of every alias (`[kit-ref:e9704767]`, Remarks and example).

**So our "open a guarded block for writing" path, run without the guards' lock, must guarantee:** [INF from 1-3]
- **G1, no lost write:** every asking (refresh) that *begins after the write lands* tells the block as written. That covers this view and every other view of its pages. Nothing may leave the block noted clean while it is writable.
- **G2, no wait on another thread for the write:** the console title never waits there. The opener may wait only for another opening of the *same* block, which is the only order the title could observe anyway.
- **G3, a refresh already under way may miss the write.** That is allowed: the write came after that refresh's point. The next one must not miss it (G1).
- **G4, aliases:** the unlocked path handles one view only. Pages shown at several addresses keep the locked path, which tells or opens every view (Biskwit 7dfa5eb9 lost writes on the aliased half).
- **G5, no protection change lands on other memory:** an opening may not outlive an unmap, remap or free of its range.

## 2. Design (branch `exp/max-openunlocked`, worktree `work\build-max-openunlocked`, from `exp/max-batch7ports` 40e1e6bc3)
- **The switch:** `open_unlocked` / `VICTORY_OPEN_UNLOCKED`, live, choices `0 / 1 / alt`, default 0 (the old path). It is in `perf::ALL` and in the menu list. `set_switch open_unlocked 1` works while the game runs.
- **`opened_for_writing` (watch.rs, called by `titlewrite::in_pieces` when `put_beside` declines):** with the switch on it calls `open_unlocked(block)`:
  - **Opened:** no take of the lock. It tells the textures as before.
  - **Open:** `PROTECTED` is clear, so there is nothing to open.
  - **Another:** another thread holds the block's opening. It waits for that (`wait_opening`, which sleeps after 20 ms at level 3).
  - **Declined:** the old locked body (aliased, being armed, not settled, or the queue full).
- **It reuses the split machinery** (`guard_lock_split` / `map_decouple=3`): the `OPENING` bit and count, `open_alone_finish` (`VirtualProtect` RW + `keep_ahead`, `PROTECTED`/`OPENING` cleared after), `wait_opening`, and the holders' "an opening" token at level 3. What is new is that the *note* step, which split does under the lock, is replaced by lock-free steps plus a deferred settle:
  1. `SOLE` (new bit set): "guarded by our hand, read-only, notes settled, no other view known, not being armed". It is set under the lock with the switch on (`note_sole`) at the end of `protect()`, and when an `Arming` (outside-lock arm) completes. It is taken by exactly one thread.
  2. The opener reserves a slot of `SETTLE` (256 slots, lock-free). It then claims `OPENING` (new `Bits::claim`, so a single owner) and *then* takes `SOLE`. If the take fails, it lets the claim go and takes the locked path.
  3. Before the protection change it sets `UNSETTLED`, queues the block, sets `BESIDE` and clears `PUBLISHED`. This is the existing `put_beside` way of telling a write without the lock.
  4. `open_alone_finish`.
  5. **Settle:** `Held::new`, which every take of the guards' lock goes through (including `Condvar` re-takes), first runs `settle_unlocked` when `SETTLE_N != 0`. For each queued block that is still `UNSETTLED`, it removes `protected` and `clean`, clears `PUBLISHED` and does `g.opened(block)` (rest), exactly the notes `open_alone_note` makes.
- **The lock side** (`unsole(b)` = clear `SOLE`, then look at `busy(b)` = `OPENING || UNSETTLED`):
  - `cover`: a page found to have other views is no longer sole. A busy one is "not covered", so it is not clean.
  - `protect_alias` of a protected block: a busy one is not read-only for the other view's sake, so the caller's block is not clean.
  - The fault handler, under the lock: when busy, it lets go, waits and retries (the next look finds the block writable). `open_alone_note` now claims `OPENING` and falls back to `open()` if an unlocked opener holds it.
  - `guard`'s re-arm test and `protect_alias`'s arm test now use `!busy` (it was `!opening`).
  - `unguard`, the unmapping notes and the failed-arm notes clear `SOLE`.
  - `title_memory_changed` clears the range's `SOLE` bits (`shut_unlocked`) before and after each wait for openings.
  - Both free paths wait (outside the lock) for openings of the range after their `open()` (`freed_after_unlocked`).
- **Counter:** the existing "guards' lock per frame" line gains a part:
  `open_unlocked=<0|1>: opens for writing <n> taken unlocked (<o> opened, <f> found open or opening), <l> under the lock (<d> fell back: aliased, being armed or not settled)`
  - The values are per frame.
  - At 0, every call counts as "under the lock".
  - With `d` close to `l` and `o` small, the switch buys nothing: the blocks are aliased.
- **Not ported (hazard #3666):** no RemapQueue compaction (#843/#2607). Nothing in the remap queue changed.
- **Not changed:** the fault handler still opens under the lock (or split, per `map_decouple`). mstrmoos's upstream fault path is lock-free; ours is not part of this brief.

## 3. Invariants and why they hold
Every bit involved (`SOLE`, `OPENING`, `UNSETTLED`, `BESIDE`, `PUBLISHED`, `PROTECTED`) is read and written with SeqCst.
1. **A single owner per opening.** The faults' split notes and unlocked openers both *claim* `OPENING`, so a failed claim never clears someone else's bit. This closes the "late opener clears a newer guard" class (scout 11-28 0944, [trustno1 #834](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/834)).
2. **Lock side vs opener (Dekker pair).** The opener does claim `OPENING`, then take `SOLE`. The lock side does clear `SOLE`, then read `OPENING`/`UNSETTLED`. Either the lock's clear came first (the take fails, and the opener backs off with nothing changed), or the lock sees the block busy. From the take until the settle, `OPENING ∨ UNSETTLED` holds at every instant: `UNSETTLED` is set before `OPENING` is cleared.
3. **G1, the write is told before it can land.** `UNSETTLED`, the queue entry, `BESIDE` and the `PUBLISHED` clear all come before `VirtualProtect` RW.
   - The next take of the lock settles the notes before anyone reads them.
   - The light path (`published()`) sees `PUBLISHED` cleared or `BESIDE` set.
   - A `publish` that raced it clears its own bit when it finds `BESIDE` (the existing rule).
   - A holder that took the lock before step 3 reads the block before the write (G3). Whatever it notes clean is undone by the next take's settle.
4. **G4, aliasing.** Only `SOLE` blocks are opened unlocked. `SOLE` is never set on an aliased or arming block. `cover` and `protect_alias` clear it, or see the block busy, before they rely on it being read-only.
5. **No re-arm of a busy block.** Without this, the settle could land on a block guarded anew: notes "open" while the page is read-only, so the handler would find it neither guarded nor writable. `guard`, `protect_alias` and `note_sole` all refuse busy blocks.
6. **G5, mapping and frees.** An unmap or remap goes through `title_memory_changed`, which clears `SOLE` for the range and then waits for openings. A free waits after its `open()` has cleared `SOLE`. Kernel writes already open under the lock and then wait for openings.
7. **Level 0 and switch 0 are unchanged in behaviour.**
   - `SOLE` is never set, so `unsole` and `busy` return false.
   - The only new costs are one SeqCst load in `Held::new` and a few atomics at `unguard`, the handler and cover.
   - The split/level-3 path behaves as before. Its `open_alone_note` now claims instead of sets, which is the same with no unlocked opener.

## 4. Tests (RTX 5080 PC; the user's game was running for part of it, so test loops ran at idle priority; BUILD-HOLD around every cargo build)
**New tests** (`crates/victory-gpu/src/watch.rs`):
| Test | What it shows |
|---|---|
| `watch::tests::an_opening_for_writing_outside_the_lock_is_told_and_settled` | With the switch on, the opening makes **no** take of the lock (a per-thread take counter in `Held::new`). Only that block becomes writable, it is not known by its bits, and the next asking tells it once and guards it again (sole again). With the switch off, the old path takes the lock. |
| `…::an_aliased_block_opens_for_writing_under_the_lock` | Two views of one section: neither is sole. The opening takes the lock and counts as fell back, and the other view is told as written. |
| `…::a_block_being_opened_for_writing_outside_the_lock_holds_nobody` | The opening's protection change is slowed to 300 ms. Meanwhile `guards()` is free (under 100 ms), an asking tells the block, the block is not re-armed and is settled at the take, and a kernel `writing()` and a `title_memory_freed` of the range both wait until it is writable. |
| `…::an_opening_done_but_not_settled_is_not_guarded_again` | The opening runs whole while another thread holds the lock (taken before it). That holder sees old notes and `busy`, does not re-arm the block (`rearmable` false), and `protect_alias` refuses it. The next take settles it, and it is guarded again. |
| `…::openings_for_writing_outside_the_lock_race_askings_without_a_lost_write` | **Randomized:** 6 writers × 3000 rounds on 8 blocks. Each round flips the switch per thread and opens for writing, faults, or opens for the kernel, then asserts that its own next asking tells the write. Two askers flip the switch each pass. A refresher keeps a byte copy from what its askings tell. At the end the copy **equals the view** (no refresh missed a write), at least one block opened unlocked, and all are settled. |
| `watch::many_askers_tests::no_write_is_lost_between_askers_when_copies_open_unlocked` | The existing views race, with the switch on and writers opening for writing at times. 1 view (plus a one-page view that comes and goes) and 3 views (all aliased: the fall-back is asserted). |
| `…::the_guard_lock_line_counts_openings_for_writing` | The format of the line's new part. |

**Lock tests, 200 runs each, each test alone (`--exact`, one per process, idle priority), 2,800 of 2,800 passed:**
- the six new ones above;
- the existing split and level-3 ones:
  - `a_block_opened_outside_the_lock_is_not_guarded_again_before_it_is_writable` (also `_at_level_3`);
  - `faults_opening_alone_race_askings_without_a_lost_write` (also `_at_level_3`);
  - `no_write_is_lost_between_askers_when_faults_open_alone` (also `_at_level_3`);
  - `freeing_waits_for_a_block_being_opened_outside_the_lock` (also `_at_level_3`).

After the two test fixes below, the three changed tests were run 200 more times each: 600 of 600.

**The tests bite (mutation runs, 20 alone each; the source was restored after each):**
| Mutation | Caught by | Runs |
|---|---|---|
| M1 no settle at the take | told_and_settled | 20/20 |
| | holds_nobody | 20/20 |
| | randomized race | 20/20 |
| | views race | 20/20 |
| M2 no `BESIDE` tell | randomized race | 7/20 |
| M3 open blocks that are not sole | aliased | 20/20 |
| | views race (3 views) | 20/20 |
| | randomized race | 5/20 |
| M5 re-arm an unsettled block | `an_opening_done_but_not_settled…` | 10/10 |

The new test was written for M5, which nothing caught before it.
- **M4 is not caught by any test** (`cover` ignores a busy block of its own). That path needs a holder whose take came before the opener's settle *and* a new view of the page discovered in that window. Registering a view unguards the page's blocks through `views_mapped`, which takes the lock and so settles first. It is kept, and covered by argument only (§3.2/§3.4).
- An unmutated control (M0) found a race in the slow-opening test itself: it looked before the opener had told the write, which G3 allows. **Fixed:** the test now waits for `OPENING && BESIDE`.

**Suites** (`victory-gpu` lib, default threads):
- **`watch::` (92 tests; 95 with diagnostics):**
  - 16 runs of the plain build (8 with `VICTORY_OPEN_UNLOCKED=1` in the environment, which puts every existing test on the switch) and 8 of the diagnostics build: 11 runs fully green.
  - The failures are 1 per failing run, all known cross-test flakes:
    - `nothing_is_asked_ahead_under_a_standing_asking` and `ask_first_completes_…` (MAX-LEVEL3 §3/§4);
    - `an_urgent_taker_is_not_starved_by_spinners` (30/30 alone);
    - `a_slow_protection_change_does_not_hold_the_guards` (30/30 alone, at env 0 and env 1).
  - **The base `40e1e6bc3` binary fails `a_slow_protection_change_…` in 7 of 12 suite runs.** The cause: the tests that slow an opening share `SLOW_OPEN_TEST` and overwrite each other's setting. This branch serializes them (`SLOW_OPEN_ONE`), and that test failed once in 16 suite runs here.
  - Two of my own tests were racy in the suite, and both are fixed: an `UNSETTLED` assertion (another test's take of the lock settles the block first), and the shared slow setting.
- **Other modules:** `perf::` 5/5, `modmenu` 48/48 (the switch is in the menu list and the choice-0 test), `titlewrite` 5/5.
- **Whole `victory-gpu` lib** (853 tests, 40 ignored; the base has 846): 16 runs here, 8 at env 0 and 8 at env 1, against 8 base runs.
  - **Ours: 10 of 16 green. Base: 5 of 8 green.** The failure rate is the same, and each failing run has 1-2 failures from the same cross-test address-reuse family (MAX-LEVEL3 §4).
  - The failures here: `what_is_put_in_beside_the_guards_is_told_at_every_view` ×2 (once at env 0, once at env 1), `freed_memory_leaves_no_notes_at_every_decouple_level`, `what_is_left_alone_is_no_known_hole`, `what_the_kernel_writes_through_is_not_guarded_for_another_view`, `one_take_of_the_guards_answers_the_same`, `view_memory_the_texture_pass_guards_tells_of_the_next_write`.
  - The base failed `what_is_put_in_beside_…` ×2 and `freed_memory_leaves_no_notes…` ×1.
  - The two tests checked alone pass: `what_is_put_in_beside…` 50/50 at env 0 and 50/50 at env 1, and `other_memory_at_a_guarded_address_keeps_its_protection` 50/50.
  - **One whole-lib run of ours spun** (about 4 min, high CPU, killed) before hang detection was in place, so the test is unknown. In the 24 runs after that, with a 90 s watchdog, there was no hang. MAX-LEVEL3 reports the base hanging in 1 of 20-30 runs. Not proven unrelated.
- victory-hle, victory-shader and the release exe were not run or built. Only victory-gpu changed, and its public API did not.
- **Build checks:** the release exe was not built. `cargo test --no-run` built clean with and without `--features diagnostics`, with no new warnings: the three unused-import warnings in watch.rs are pre-existing.

## 5. Judge plan (one session, live 0 -> 1 -> 0 at the heavy spot)
- **Build:** `cargo build --locked --release -p victory --features diagnostics` in `build-max-openunlocked`, with a fresh byte copy of the exe. It stacks onto the next batch: the switch defaults to 0, so it can ride along with anything.
- **Where:** the heavy spot of the 06:00/06:04 A/Bs (clock 12, walk ABAB, matched draws about 5.2-5.8k), in the same launch config as the current baseline.
- **Phases:** `open_unlocked` 0 (60 s) -> 1 (60 s) -> 0 (60 s) -> 1 (60 s), via `set_switch open_unlocked <v>`. The alternative is `VICTORY_OPEN_UNLOCKED=alt` (20 s halves, each change in the log).
- **Read, per phase, at matched draws:**
  1. The `guards' lock per frame, all threads:` line, giving `takes waited <ms>` (ours: about 600 takes and 33 ms per frame). Expect roughly -10 to -30 ms of all-thread waits [T: 56 -> 22].
  2. Its new `open_unlocked=` part: `taken unlocked (… opened …)` should be about the old "under the lock" count (mstrmoos: 764 calls / 3 frames, so about 250 per frame) and `fell back` should be small.
     - If `fell back` is about equal to `under the lock`, the blocks are aliased. Stop the run: the switch can buy nothing there, and the next step is the aliased half.
  3. The frame line's `preparing` ms and µs per draw (the 06:04 style), plus frame ms. Expect a smaller gain than the lock waits: prep about -1 ms [T: frame 41.3-42.6 -> 40.0].
- **Stop early** (STOP-RUN) as soon as two ABAB pairs agree, or at once if:
  - textures flicker, stretch or go stale with it on (a lost write; ask the user);
  - a "write fault at the same block base refaulted" warning appears;
  - there is an access violation;
  - the 4.2 s freeze holder names "an opening" for long.
- **Picture check:** the user's eye during the 1 phases. Any wrong texture with 1 and not with 0 is a lost write, and the switch stays 0.
