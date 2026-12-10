# MAX-PARBACK-1: parallel copy-back ([Marvisak/VIctory #3878](https://github.com/Marvisak/VIctory/issues/3878)), ported by hand

Written 2026-11-30, about 12:25 PC clock (MAX parback agent, opus). No game was run and nothing was pushed.
Kit: **GDKX 10.0.26100.9661 (2026.10)**, `[kit-dir:52e6d8ab]`. `K` = `...\[kit-docs-root]/`. Kit content is in my own words, with a path for each claim.
Tags: [KIT] [CODE] [TEST] [INF].

Branch `exp/max-parback`, worktree `build-max-parback`, from `exp/max-batch9b` d81fdcd2c (see "Merge note" below). Own target dir (`build-max-parback\target`).
Source: [Marvisak/VIctory #3878](https://github.com/Marvisak/VIctory/issues/3878) "GPU: a submission's copy-backs compare on several threads (VICTORY_PARALLEL_COPY_BACK=1)", by luciano-repetti (Luciano Repetti). Its copy-pool commit is 0xkn0wh3r3's former #2051.

## 0. Kit answer (contract question first)

**Q1: before the title can see a fence or flight as done, every copied-back range must be in title memory. Does spreading the compare and copy of the ranges over several threads keep that order?**

**Yes, under one condition.** The "done" signal must be published after a join that waits for every range's job and is a release/acquire barrier. Our landing pool meets that condition [CODE][TEST].

- [KIT] `[kit-ref:3f277511]`:
  - A bottom-of-pipe point means the work has finished. It gives no promise about memory writes.
  - A fence value is written by an end-of-pipe event. The packet that writes it can first flush and write back the caches, so the memory operations are complete before the value is.
  - So on the console, a CPU that reads the fence value or event finds every byte the GPU wrote in memory. Title memory is the GPU's memory, so there is no copy-back.
  - The kit never says the writes have to land in a particular order, or on a particular number of agents. The only promise is "all of them, before the value".
- [INF] For us, the "value" is everything a landing tells the title. That is `Late::Signal` (fence::set), `Late::Write` (bottom-of-pipe writes), the read-backs, `own.landed()` and `FINISHED`. The contract is: every piece merged into title memory → happens-before → the first of those stores. How many threads did the merging does not matter.
- [CODE] `Host::relay_land` already works in that order. It runs the card-copy merges (`relay_card_back` → `land::each`), then the PC-copy merges (`RelayBack::merge` → `land::each`), then `copy_back_done`, and only after all that the loop that reads back, writes and signals.
  - `land::Pool::each_on` returns only when `next == count` and `running == 0`, both under the pool mutex. Every helper's writes are released by its unlock and acquired by the caller's lock. That is a full happens-before edge to the publication.
  - A job that panics is raised again on the landing thread, and nothing is published (the title would hang rather than see partial data).
- [TEST] `the_title_is_told_only_after_every_piece_landed` tests this directly. Over 200 landings on 8 threads, a slow job is put first, in the middle and last. A watcher that acquires the published value always finds every span landed.
- **Kit silent:** host threads, our PC-side copies, and x86 memory ordering. These are host-only.

## 1. What #3878 changes, and what we already had

#3878 adds three things:
- (a) a copy pool that runs any indexed task;
- (b) `scan_ranges`: before any range goes back, all of a submission's declared copy-back ranges are cut into 1 MiB tasks and compared with their snapshots on the pool;
- (c) `copy_back_scanned`: the merge takes the scan's per-64 KiB answer and only allocates a title buffer for a piece that differs.

Its numbers are synthetic, from the CPU-only `world_frame_preparing` benchmark: copy-back went from -23 to -29 ms. The author warns the in-game gain is smaller (FIND-33: copy-back was 14.4 ms in game).

[CODE] Our tree already has all three parts, in other places:
| #3878 | ours (already in batch9b, on by default) |
|---|---|
| (a) pool for indexed tasks | `shadow::wide` / `wide_each` (8 kept threads, `VICTORY_WIDE_THREADS`) and `land::Pool` (`victory-land`, `VICTORY_LAND_THREADS`, default min(cpus/4, 4) = **4** here) |
| (b) compare of all of a submission's ranges together, 1 MiB tasks | `shadow::find_all` → `find_pieces`, 1 MiB jobs on `wide` (`VICTORY_WIDE_BACK`, default on, "run 86"), with an AVX2 differ. Used by `hand_back` (synchronous settle) and `RelayBack::look` (relay). |
| (c) merge takes the found pieces, buffer only where they differ | `Shadow::copy_back_with(.., Some(found))` and `land_back`, both sized per stretch (`back_piece`) |

[CODE] In game, with the relay on (`VICTORY_RELAY_COPY=1`, the batch launchers), most copies live in the card's memory: "host copies in the card's memory: 3427 copies 976 MB". **The compare runs on the card** (lazy compare: "9595 pieces compared on the card, 1016 of them fetched (55.4 MB)").
- In the last run that logged the landing split (mod17, 11-28), the CPU-side compare that #3878 spreads cost **0.00 ms**: "looking through copies in the PC's memory 0.00 ms beside them and 0.00 ms more".
- That run's landing line was **7.59 ms "merging what was fetched"** (27.5 ms summed over **4 threads**, 200 jobs), plus 0.60 ms for which pieces to fetch, 0.92 ms for read-backs and lists, and 0.57 ms for the rest.

=> A literal port of #3878's compare would spread work that takes about 0 ms on our in-game path. The part of "copying back" that can still grow with threads is **the merge of fetched pieces**, which today is capped at 4 threads. The port applies #3878's idea (more threads, the answer the same either way) to that merge.

## 2. Design (live switch, default 0 = old path)

`parallel_copy_back` / `VICTORY_PARALLEL_COPY_BACK`, live `0|1|alt` (perf registry, mod menu, control port `set_switch`). The thread count comes from `VICTORY_PARALLEL_COPY_BACK_THREADS`, set at launch, 2-16, default 8, with the landing thread counted.

- `land::each` (the only users are the landing merges: card copies in `relay_card_back`, PC copies in `RelayBack::merge`) asks `crate::perf::parallel_copy_back()`:
  - `None` (switch 0) → `land::threads()`, the launch count, exactly as before;
  - `Some(n)` → n threads.
- `land::Pool` keeps the pool we already have, with no new pool:
  - `each_on(threads, ..)` makes helpers up to `threads` the first time a batch asks for more (spawned under the batch lock, pinned like the others).
  - Helpers numbered `>= threads` sit that batch out (`State::allowed`).
  - If any helper is left out, all are woken, so a wake-up is never wasted on a helper that sits out.
  - At switch 0 the pool is never grown, `allowed == threads`, and the wake-up logic is the old logic: same jobs, same order, same threads.
  - Jobs never cut a 64 KiB block, and pieces within a block keep their given order. That is `land::ordered` / `land::jobs`, unchanged, so the merged bytes do not depend on the thread count.
- The other pools on `land::Pool` (`each_under`, `each_view`) call `each_on_launch` and are unchanged.
- Publication: unchanged. It stays after `each_on` returns (section 0).
- Counter at the END of the frame line (after the "buffer views left null ..." part), always printed:
  `; copy-back merges spread (parallel_copy_back=X): B batches J jobs a frame, on T threads (most M, allowed A)`.
  T is the average number of threads that actually took a job, the landing thread counted.

Untouched: `find_all`/`wide`, `copy_back_with`, `hand_back` and texback, so the change merges with exp/max-texback, which touches `texback.rs` and its callers.

## 3. Tests (all `--test-threads=1`)

New:
- `shadow::land_tests::a_landing_leaves_the_same_bytes_on_any_count_of_threads`:
  - Covers 20 random landings, each landed on 1 thread and on 4, 8 and 16.
  - Uses two copies that alias the same title memory, with pieces of 4 B to 64 KiB, overlapping and in shared blocks.
  - It builds the jobs the way `relay_card_back` does (`ordered` → `jobs` → a run per copy → `land_card`).
  - Title memory and both CPU sides must be byte-identical.
- `shadow::land_tests::the_title_is_told_only_after_every_piece_landed`: the publication never comes before the last range (section 0).
- `land::tests::a_live_count_of_threads_calls_every_number_once`:
  - Covers 4 → 8/1/16/2/6 threads, from 3 callers at once.
  - Every number is called once, by no more threads than asked, and the pool grows to 16.
- `land::tests::each_returns_after_the_slowest_call`.
- `perf::tests::parallel_copy_back_threads_are_capped`: the parse is 8 by default and clamped to 2..16, and the switch is registered.
- Registry: `the_registry_names_every_switch_once_with_its_old_behaviour_first` now also asserts the switch's first choice is "0". The mod-menu list grew 90 → 91 and `perf::ALL` grew 70 → 71.
Existing land and pool tests are re-run (the pool code changed). Results are in section 5.

## 4. Judge plan (one run, ABAB in-session)

- Exe: build from `exp/max-parback`, or merge it into the next batch. It contains batch9b. If the batch launcher is on 9c (range_memo), merge first; see the merge note.
- Route: the heavy route at `VICTORY_LATE_WAIT_LISTS=256` (cap 256), as in the 38.5 ms baseline.
- Env: batch launcher + `VICTORY_PARALLEL_COPY_BACK=0` at launch + **`victory_gpu::land=info` added to VICTORY_LOG**.
  - Without that target the landing split ("landing per frame ...", "landed per frame ...") is not logged. The batch9b launcher leaves it out.
  - That split is what tells whether "merging what was fetched" is still the big part.
- Once in the world, ABAB with `set_switch parallel_copy_back 0/1`, about 20 s per phase (or `alt`, which flips every 20 s by itself). Read, per phase:
  1. frame line: `copying back X ms Y MB`, ms/frame, draws/frame (us/draw = ms/frame*1000/draws);
  2. end of frame line: `copy-back merges spread ...`. At 0 expect "allowed 4", at 1 "allowed 8", with T close to the allowed count;
  3. `landing per frame`: "merging what was fetched X ms (Y ms on all threads)". This must drop at 1 while Y stays about the same; otherwise we are bound by memory or lock (watch "waiting for the title's bytes going in");
  4. the relay line "was X ms landing in all".
- Stop when 2 A/B pairs agree (about 2 min in the world). Verdict: keep 1 if copying back falls by 1 ms or more and ms/frame does not rise (the extra helpers also contend with the title's threads; with OWN_CPUS on they sit on the second CCD).
- Optional second knob in the same run: `VICTORY_PARALLEL_COPY_BACK_THREADS=6` or `12` (launch only). Try it only if 8 helps.

Expected [INF]: by the 11-28 split, at most -3 to -4 ms of the 7.6 ms merge. If the current 8.9 ms is mostly fetch wait or read-backs, the change will not help, and the land split will show that.

## 5. Results

Branch tip **588ac940e** (one commit on d81fdcd2c; scrubbed identity; Credit trailer). Built in `build-max-parback	arget` (seeded from batch9b's debug deps); BUILD-HOLD taken only around cargo (12:23-12:40), released.
- New tests: all 5 pass `--exact --test-threads=1`; byte-identity test asserts the landings changed title memory in >=15 of 20 rounds (they do).
- Module suites `--test-threads=1`: `land::` 9/0 (1 ignored benchmark), `shadow::land_tests` 13/0, `perf::` 6/0, `host::modmenu` 48/0; with `VICTORY_PARALLEL_COPY_BACK=1` at launch: `land::` 9/0, `shadow::land_tests` 13/0.
- Lock/race tests `--exact` alone x10 each: the_pool_calls_every_number_once, a_panicking_job_reaches_the_caller, landings_beside_the_title_and_its_refreshes_lose_nothing, a_live_count_of_threads_calls_every_number_once, landings_and_title_bytes_going_in_keep_each_others_bytes, the_title_is_told_only_after_every_piece_landed, a_landing_leaves_the_same_bytes_on_any_count_of_threads = 70/70; host::refresh_tests::landings_title_writes_and_light_refreshes_at_once 10/10 (switch 0) + 5/5 (switch 1).
- clippy -p victory-gpu --lib: nothing new in the touched code (pre-existing warnings only).
- Full victory-gpu suite NOT run (rule: full suites wait for a gap with no queued runs).
- No exe built, no game, nothing pushed.

## Merge note

`exp/max-batch9b` has since moved to aa56a2df6 (9c: + range_memo 014ea0d5b + frame_throttle writer aa56a2df6). This branch is from d81fdcd2c as asked. `git merge-tree` against aa56a2df6 gives conflicts in three files, all trivial:
- `host.rs`: the end of the frame-line format. Their `{memo}` and our `{spread}` meet; keep both as `{refused}{memo}{spread}`, with both named args.
- `modmenu.rs` and `perf.rs`: the switch list and count lines. Keep both and raise the counts.

`exp/max-texback` is still at d81fdcd2c (no commit yet), so there is no conflict. This change touches no texback, `hand_back` or `find_all` code.
