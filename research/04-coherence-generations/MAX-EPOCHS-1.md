# MAX-EPOCHS-1: lock-free WRITTEN_EPOCHS (port of trustno1-coder #3756)

Branch `exp/max-epochs`, tip `92a23194e`, worktree `W\build-max-epochs`, based on `exp/max-batch9d` (`453b55735`).
Not pushed. No exe built (MAX builds the batch exe). The worktree's target dir was deleted after the tests; only the source and the commit are kept.

## 1. Kit answer (GDKX 10.0.26100.9661)

**Question 1: host-only bookkeeping, or a change the title or the GPU can observe?** Host-only bookkeeping. The kit is silent on it.

- The journal is our own record of which 64 KiB pages the title wrote since a host copy took them. On the console, write tracking is page-table bookkeeping in the kernel (findings MEM-7, `[kit-ref:e95bdd5d]`). Refreshes and copy-back are steps only we have; the console keeps one copy of each byte (MEM-12, `[kit-ref:2ab7229e]`). The kit has nothing to say about how our journal is locked.
- It could still change what the GPU sees if an answer missed a note. Then a host copy would hold a page as taken after a write it never copied, and the card would read old bytes. That breaks MEM-5 (`[kit-ref:0238014e]`): a CPU write made before a submission is owed to that submission.
- **Contract it must keep:** an answer under asking number `n` holds every note made under a number below `n`, with its 4 KiB parts. Where an answer's "nothing new" or a landing's "before" could be wrong, it must be conservative: ask again or copy again. **Tested:** §5 (randomized concurrency, the step-by-step race, map/table equivalence, six mutants).
- If that holds, nothing observable changes. The table gives the same answers as the map: same pages, same numbers, same parts. Only the lock is gone.

## 2. What the source does (#3756, ScymicX, `88a0f30d`)

Upstream main already had a 3-level radix table, `WRITTEN_EPOCHS` (32,768 x 64 x 1,024 pages, 128 TiB), from the #1094 era. It served only the `nothing_new` checks, and every note still went into `Journal::written`, a `BTreeMap` behind the global `JOURNAL` lock. #3756 extends that table:

- Each leaf gets `present` and `has_parts` bitmaps and a `fetch_max` stamp per page.
- These read the table without the lock: `writes`, `writes_since`, `asked`, the owned/published/empty answers, and the standing-asking answer (number under the lock, scan after letting go).
- Whole-page notes from `writes`, `landed_beside` and `Journal::note` go to the table without `journal_mut`. Parts stay in the locked map, and a whole note takes the lock only to clear a page that had parts.
- `parts_written` returns WHOLE without the lock when no page has parts.
- Switch: `VICTORY_JOURNAL_LOCKFREE`, on by default upstream.
- Number (author's, 5070 Ti, one profile): `journal_mut` 6.70 -> 1.21 ms/frame and `head` 1.58 -> 0.89 ms/frame, summed over worker threads. No frame-time number was given.

**Two flaws in the source (found reading the diff; both shown by tests here):**

1. **A note can be lost.**
   - An owned/published/empty answer scans the table first and then takes its number (`Some((next_asking(), res))` with `res` computed before).
   - A lock-free writer takes its number first and stores afterwards.
   - So an answer can carry a number above a note's while missing that note. The copy then records the page as taken after a write it never copied.
   - The same can happen to a standing-asking answer when a lock-free landing note is still in flight under a lower number.
   - Test `an_answer_after_a_writer_s_number_has_its_note` plays this interleaving step by step: the source's order loses the note, ours does not.
2. **Parts can be reported as nothing.** A whole-page note stamps the table and only afterwards removes the page's stale parts entry under the lock. A refresh between the two reads the stale entry, which can name no part, and so takes nothing again.

## 3. What we lacked, and why mod31 went nowhere

- `exp/max-batch9d` had no `WRITTEN_EPOCHS` at all. Every note and answer went through the `BTreeMap` under `JOURNAL`.
- Our waits for that lock, from run `20261130-021007` (diagnostics, before alias_protect_unlocked), per frame summed over threads: journal read 220-242 waits, 3.0-3.5 ms; journal noted in 103-116 waits, 1.5-1.7 ms.
- **mod31** (WORKBOARD:761, BATCH31 `VICTORY_LOCKFREE_REFRESH`) was an older partial port of the #1094 watch/shadow part. It is not in our tree.
  - It was a **launch switch**, so it was judged by relaunch A/B.
  - First A/B: OFF 48.3 ms at 6.4k draws vs ON 41.4 at 5.2k. Draw counts differed too much between launches, so it was "inconclusive, likely <=1 ms" (WORKBOARD:763).
  - Re-A/B with camera nudges: 40.0 vs 40.2 ms, "neutral" (WORKBOARD:764). It was never pushed.
  - The problem was the cross-launch noise (draws per spot vary 5.4k-6.8k between launches), not a measured loss.
- **Not repeated here:** `written_epochs` is a **live** switch. It is judged in one session with 0/1/0/1 flips at the same spot, per draw, plus the lock-wait line, which says directly whether the journal's waits went away.

## 4. Design (`crates/victory-gpu/src/epochs.rs`, `watch.rs`)

### Table

- Same three levels as upstream.
- Each leaf (64 MiB) holds:
  - `writers`: a count of notes under way;
  - `present`: a bit per page;
  - `any[page]`: the last note of any kind;
  - `whole[page]`: the last whole-page note;
  - a lazily made `parts[page]`: 16 x u64 per page, made at the page's first parts note.
- A part's number is `max(part, whole)`. Every note is a `fetch_max`.
- `parts_since` gives the map's answers for every page a refresh asks about (written after `taken`). A page never noted by parts gives WHOLE, as the map did.
- Memory: about 25 KiB per touched 64 MiB leaf, plus 128 B per page ever noted by parts. Nothing is freed (as upstream).

### Protocol (why no note is lost)

- **Writer:**
  1. counts itself in on every leaf it notes into (`SeqCst`);
  2. takes its number (`ASKED`, now `SeqCst`; the same `lock xadd` on x86);
  3. stores;
  4. counts out (`Release`).
- **Answer that gives a number:** takes its number, then waits leaf by leaf until none are under way (`Acquire`), then scans.
  - Any writer with a lower number counted in before that number was taken (through the `ASKED` chain), so the answer sees its count.
  - Once the count reads 0, the answer has synchronized with that writer's count-out, so its stores are visible.
- **Quick checks:** `nothing_new` and the batched `nothing_new_min` give up ("ask", the old meaning of `false`) where a note is under way, and never wait under the journal's lock.
- **Landing's "before":** read after the landing's number and before its own notes. While another note is under way on the leaf it is `u64::MAX`, so the copy takes the block again.
- **Deadlock-free by construction:** no writer blocks while counted in (no lock is taken inside), so readers may wait anywhere. Writers under the journal's lock (`ask_ahead`, `ask_rest`, `wrote`, `owner_wrote`) count in while holding it.

### Live switch

- `written_epochs` / `VICTORY_WRITTEN_EPOCHS`, values 0/1/alt, default 0. 0 is the map behind the lock, as before.
- `EPOCHS_GEN` is even for the map and odd for the table. It changes only under `journal_mut`, at the next `ask_once_end` or `ask_ahead_done` (a submission's end). The launch value is taken up at the journal's first use (`try_write`, never waits).
- **Map to table:** `put` every map page into the table (`fetch_max`), then set odd.
- **Table to map:** set even first, then `settle_all` (wait for writers counted in before that), then rebuild the map and its parts from the table.
  - Writers check the generation after counting in, and fall back to the lock if it changed (Dekker pair with `SeqCst`).
  - Answers check it after taking their number.
  - Readers under the lock re-check the mode under it.
- Whole map path with the switch at 0: the same code as before, plus a relaxed load per call. The asking counter's ordering is now `SeqCst`, which is the same instruction on x86.

### What still takes the lock

- `ahead`, `ahead_asked` and `kept` (the standing asking) stay under `JOURNAL`, as upstream. So answer-from-standing-asking still takes a read lock briefly.
- `wrote` and `owner_wrote` still take `journal_mut`, because they set `ahead_asked`. Only their notes go to the table. Upstream #3500's count says `wrote` runs about 14,000 times a frame; this is the next candidate if the waits line shows "journal noted in" still high (see §7).

### Counters

- The diagnostics frame line `waits for the write trackers' locks per frame` (target `victory_gpu::copystat`) now ends with: `written_epochs N: A answers and B notes without the journal's lock, W waits for notes under way X ms, G quick answers given up, C changes`.
- A move logs `written_epochs N: the write journal's notes of P pages are now in ... (X ms)` at info on target `victory_gpu::watch`. That target is at warn in the current launchers: add `victory_gpu::watch=info` to `VICTORY_LOG` to see the moves.

## 5. Tests (debug lib test exe, `--test-threads=1`, no game)

- **New, all pass:**
  - `epochs::tests` (4):
    - the map's parts steps on the table, plus out-of-order notes;
    - scans in order across leaves and L0, and past `MAX_PAGES`;
    - a reader waits for or gives up on a note under way, and `others_under_way`;
    - `put` and `for_each_noted` round trip.
  - `watch::epochs_tests` (8):
    - `no_note_is_lost_under_concurrent_writers_and_readers`, run alone with `--exact`: **500 randomized rounds**, each with 3 lock-free-capable writers, 1 writer under the lock, 1 landing writer, 3 readers, and in 2/5 of the rounds a thread moving the notes between map and table. Totals: 150,000 answers, 191,697 page notes, 362-365 real moves, 3,756-3,838 waits for notes under way. 0 lost notes, 0 lost parts, 0 wrong landing "before". About 2.8 s.
    - `an_answer_after_a_writer_s_number_has_its_note`: ours waits and has the note; the source's order loses it.
    - `a_move_to_the_map_waits_for_a_note_under_way`
    - `a_quick_answer_gives_up_on_a_note_under_way`
    - `the_table_answers_as_the_map_did`: 40 seeds x 600 random notes, map vs table: lists, "before" numbers, parts after any number.
    - `the_notes_move_with_the_switch_and_answer_alike`: map to table to map to table, same lists and parts, and a landing's "before".
    - `the_launch_value_is_taken_up`
- **Mutants:** 6 of 6 caught, each built and run separately:
  - M1 readers never wait: caught by random, interleaving and table tests.
  - M2 answer numbered after its scan (the source's order): caught by random.
  - M3 writer counts in after taking its number: caught by random.
  - M4 landing ignores others under way: caught by random.
  - M5 parts ignore the whole-page note: caught by random, equivalence, move and table tests.
  - M6 move to the map doesn't wait for writers: caught by the move-waits test. The random test alone missed it; its window is too narrow.
- **Existing tests, both modes (unset/`=0` and `VICTORY_WRITTEN_EPOCHS=1`):**
  - `watch::`: 103 pass, plus the new ones (117 with `epochs::` and `written_at`).
  - `host::tests::written_at_*`: 3 pass.
  - `shadow::`: 83 pass, 1 ignored.
  - `land::`: 9 pass. `lazy::`: 5 pass. `memory::`: 9 pass. `texture::`: 1 pass.
  - `perf::` + `modmenu`: 54 pass (registry and menu list include `written_epochs`).
- **Builds:** `cargo check` with and without `--features diagnostics` is clean (no new warnings).

## 6. Judge plan (MAX runs it)

- **Exe:** batch exe with this branch merged, diagnostics build (for the lock-wait line). Optionally add `victory_gpu::watch=info` to `VICTORY_LOG` to see the moves.
- **Route:** heavy route at cap 256, with the per-draw route script (ms and us/draw). In one session, flip `written_epochs` 0 -> 1 -> 0 -> 1 (`set_switch written_epochs 1` or the F8 menu). Settle 8 s after each flip and skip the first 5-s line after each: the move to the map stalls one submission for O(pages).
- **Read per phase:**
  1. The lock-wait line. In 1, "journal read" and "journal noted in" waits should fall (the table paths take neither), "answers/notes without the journal's lock" should be in the hundreds to thousands per frame, and "waits for notes under way" should be small (well under 1 ms).
  2. `preparing` ms and route us/draw.
- **Win:** prep and us/draw lower in both 1-phases than in both 0-phases, beyond about 0.5 ms. Picture unchanged (no new stale or stretched surfaces): copies and tracking are touched, so the user's eyes are needed before a push.
- **Stop at once on:**
  - a frame-time jump in 1;
  - a growing "waits for notes under way" ms (starvation);
  - "quick answers given up" in the thousands (more exact refreshes than before);
  - stale or flickering surfaces in 1 that are absent in 0.

## 7. Risks

- **Gain size unknown.** Our journal waits were about 4.5-5 ms per frame summed over threads before alias_protect_unlocked. The wall-clock gain is probably 0.5-1.5 ms of preparing or less. `wrote` and `owner_wrote` still take `journal_mut` (for `ahead_asked`), so "journal noted in" will not fall to 0. If it stays high in phase 1, the next step is to make `ahead_asked` an atomic so `wrote`/`owner_wrote` run under a read lock.
- **Waiting readers.** A reader waits while a writer is counted in on its leaf. Writers hold the count for a few stores, but a preempted writer (or a long `ask_ahead` noting thousands of pages) makes readers of that leaf spin, then yield, then sleep 20 us. Watch the "waits ... ms" counter.
- **Quick checks give up more.** `nothing_new` returns "ask" where a note is under way, which may cost a few more exact refreshes ("quick answers given up").
- **Memory.** About 25 KiB per touched 64 MiB leaf plus 128 B per parts-noted page, never freed (as upstream). Expected a few MB.
- **Move cost.** A move table -> map is O(noted pages) under `journal_mut`: one stall per flip. Do not judge with `alt` (it flips every 20 s).
