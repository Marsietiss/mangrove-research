# MAX cheapprep 1: the cheap prep items of #3905

Kit: GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`), source of truth. No kit text is copied here; findings are cited by our own ids in `W\build-gdkx-findings\docs\gdkx-findings\`.

Branch `exp/max-cheapprep`, worktree `W\build-max-cheapprep`, from `exp/max-batch9d` 453b55735. Tip **a425480d4**. Not pushed. No game was launched.

## 1. Kit answer (question 1, per item)

| item | host-only bookkeeping, or observable? | contract it must keep |
|---|---|---|
| (1) `available_parallelism` cached | host-only, kit silent. Nothing changed (see 3). | none |
| (3) fan-out sized by measured work (`cheap_prep`) | host-only, kit silent. It changes which of our threads does a refresh, fill or texture check, and how many are woken. Every piece is still done, and joined, before the submission goes on. | Every CPU write the title made before the submission reaches the card copy before the lists run (MEM-5: the GPU is owed CPU writes from the next submission on). The join is unchanged: `wide_with` returns only when every job is done. |
| (2) title writes find what they touch by index (`cheap_prep`) | decides observable things: which pending fills, refreshes and texture checks run before a copy of ours writes title memory, and which kept ranges must be checked again after it. Made host-only by construction: the index finds every item a walk would find (a superset, each checked exactly as the walk checks it), so the same work runs at the same step. | Work on one queue runs in the order given (SY-2). A refresh or fill that the lists put before a copy into title memory reads the bytes from before that copy; one after it reads the bytes from after (the `written_at` contract). Pages shown twice still go the old way: `has_alias` runs before the index (aliases-and-remaps). |

## 2. What the source does

[trustno1-coder/VIctory-NVIDIA issue #3905](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/3905) (dyshay, RTX 4090, static scene, 36.3 ms frames) found the submitting thread is the frame. Three cheap items in it:
1. `available_parallelism` was asked again at every refresh fan-out (0.16 ms a frame). dyshay/VIctory-NVIDIA fb8b0cc9f7 reads it once.
2. A `Vec::retain` inside `Host::submit`, 1.4 ms a frame: a linear sweep at each of the 18.3 submissions. In that tree it is the front refreshes' "known to copy nothing" filter: a precomputed `Vec<bool>` drives a `retain` over every front span.
3. The refresh fan-out cost more than it saved. The submitting thread did 3.0 ms of the pieces itself, waited 2.1 ms for eight helpers that did 2.6 ms between them, and spent 0.6 ms waking them: 4.7 ms of work took 6.6 ms. fb8b0cc9f7 (`VICTORY_FANOUT_TUNED`, not yet measured by its author) learns a running cost per item at each pass site. A pass estimated under 150 us runs inline. Otherwise it wakes `E/50us - 2` helpers, and the calling thread takes pieces like a helper.

## 3. What we lacked

- **(1) Nothing.** Our `shadow::wide_threads` has been a `OnceLock` (thread count and all) since our port of PR #139. Every other call site is cached, or off the frame path:
  - cached: `land::threads`, `host::wide_refresh`, `pipeline::make` slow limit and workers;
  - off the frame path: `apps/*` offline tools, `replay`, and dstorage `Files::new`, which runs once per opened file.
  - No per-frame or per-batch call is left, so nothing was changed. Caching dstorage's count would be identical in practice, but std does not promise that the value is constant, so it is not "provably identical", and it is not on the frame anyway.
- **(2) The issue's own retain: nothing.** Our `retain_changed` with `VICTORY_JOURNAL_BATCH` (on by default) already compacts in place in one pass, in chunks of 32 under one journal read. It runs on the submitting thread only for 256 spans or fewer; above that, the check runs on the helpers.
  - **The linear sweep our `Host::submit` does have** is `Batch::title_written_at`. Our baseline turns it on (`VICTORY_WRITTEN_AT=1`, with `VICTORY_JOIN_PARTS=8`, which turns on `refresh_front`).
  - Every copy of ours into title memory (`Step::Copy`, free `Step::Placed`) walks every pending fill, every pending refresh, the textures due, and the whole `ahead` and `textures` tables (two `HashMap::retain`s).
  - With `refresh_front`, `ahead` holds every copy the submission refreshes (thousands in the joined submission), so the cost per frame is (own title writes) x (pending items).
  - This is what (2) ports: a keyed lookup in place of the walk.
- **(3) Missing.**
  - `wide()` always did `notify_all`: all 8 helpers woken (`VICTORY_WIDE_THREADS=8`), even for a pass of 2-9 small pieces.
  - Nothing skipped a small pass, except `wide_each_inline` for a single piece.

## 4. Design (all behind live `cheap_prep` / `VICTORY_CHEAP_PREP`, default 0; choices 0, 1, alt)

**Switch 0 is the old path.**
- `wide_each_at` and `wide_each_from_at` call the old `wide_each` and `wide_each_from` straight away.
- `wide()` is now `wide_with(jobs, None)`: the same `notify_all`, no clock read.
- `Batch::keyed` is `None`, so every index call is a no-op.
- `push_fill`, `push_due` and `ahead_insert` are the old push and insert.
- `title_written_at` takes the old walk.

**(3) Fan-out** (`shadow.rs`: `Fanout`, `wide_tuned`, `helpers_for`, `learn`, `wide_with`). There are 7 pass places:
- front, front ×32;
- ahead;
- fills ×64;
- textures;
- flush, flush ×32.

The ×32 places (and fills, at 64 pieces an item) are kept apart because one item holds 32 or 64 pieces, which would otherwise spoil the cost estimate.

How a pass runs:
- **Cost unknown:** as many threads as before, but only the helpers needed are woken (`notify_one` × jobs−1, not `notify_all`).
- **Cost known:** the estimate is cost per item × items.
  - Under 150 us: done on the calling thread. Nothing is woken or waited for, and the pass counts as "skipped".
  - Otherwise: `min(E/50us − 2, shares − 1, 8)` helpers are woken, and the job count matches.
- Pieces are cut exactly as before: `claim` with the same `single` and `chunk`, the next share to whichever thread is free.
- Every pass is timed: helpers sum their own time, and an inline pass uses its wall time.
- The cost per item moves half-way up at once but only 1/8 of the way down. A pass misjudged as small is therefore spread again on the next pass.

**(2) Title writes** (`host.rs`: `Where`, `Keyed`, `Batch::title_written_keyed`).
- Each kind has an index by 1 MiB block of title memory: fills and due by their place in the list; refreshes, `ahead` and `textures` by copy address.
- Each item is noted on every block from its first byte to its last. An empty or reversed range is noted on its start block. An item over more than 64 blocks goes to a `wide` list that every write looks at.
- **Why every overlapping item is found:** an overlapping range has a byte inside the write, so it shares a block with the write. An empty or reversed range overlaps only when its start is inside the write.
- **Why nothing else changes:** each item found is checked against its range as it stands now, with the same test as the walk. Items let go stay in the index and simply fail the check.
- What is noted, and when:
  - every insert that changes a value;
  - a refresh range that grows, for the part it newly covers;
  - nothing on removal.
- When it is cleared: `fill`, `flush`, `refresh_textures` and `title_written` (and `title_wrote` for textures) clear the index of the kinds they empty.
- **Fallbacks to the walk:** a write over more than 64 MiB. Empty or aliased writes still go through the old flush-all path first.
- `ahead` and `textures` are never iterated in order: their only uses are get, insert, remove, clear and retain. So whether an entry goes through `remove` or `retain` changes nothing.
- The index is created once per submission when the switch is on. Flipping the switch mid-submission does not touch a batch that is already being built.

**Frame line** (once a frame-rate line, only after the switch has been on):

`cheap prep per frame (VICTORY_CHEAP_PREP 1): fan-outs X spread, Y skipped (done on the calling thread alone), Z helpers woken, W ms waited for helpers; title writes found by index K, A items looked at of P pending`

`A` versus `P` is how much of the walk the index saved.

## 5. Tests (debug lib test exe, `--test-threads=1`, no game running)

Logs:
- `W\build-max-cheapprep-tests.log`: per test and per group.
- `W\build-max-cheapprep-locktests.log`: repeats, with raw output in `.raw`.
- `W\build-max-cheapprep-test-build.log` and `W\build-max-cheapprep-clippy.log`: build and clippy.

### New tests (each `--exact`)

| test | what it proves | result |
|---|---|---|
| `host::refresh_tests::cheap_prep_index_finds_every_item_a_write_overlaps` | 200 rounds of up to 300 items each, with empty, reversed, up to 128 MiB, to `usize::MAX` and near the top of the address space, against 200 writes per round. Every overlapping item is found. | 1/1 |
| `host::refresh_tests::cheap_prep_title_writes_forget_the_same_as_the_walk` | 40 × 400 random steps over 256 MiB (many blocks): range inserts, textures (including whole-memory ones), narrow and over-64-MiB writes. A keyed batch and a walked batch hold the same `ahead` and `textures` after every step. At least 100 narrow writes really forgot something. | 1/1, then 10/10 alone |
| `host::refresh_tests::written_at_does_first_whatever_reads_the_written_bytes` (now 3 modes: written_at, old path, written_at with the index; 60 rounds) | Real copies, fills and title writes. No write is lost and none is seen early, in every mode. | 20/20 alone |
| `shadow::wide_tests::cheap_prep_helpers_follow_the_work` | The helper-count rule: none under 3 wakes; never more than the shares or the helpers kept. | 1/1 |
| `shadow::wide_tests::cheap_prep_passes_visit_every_number_once` | Cost unknown, small and large; `wide_each`- and `wide_each_from`-style shares; 4 threads at once. Every number exactly once. | 20/20 alone |
| `shadow::wide_tests::cheap_prep_learns_what_an_item_costs` | Half the way up, an eighth down. A pass of 64 × 200 us learns 150 us to 2 ms per item. | 20/20 alone |

### Module groups (`--test-threads=1`)

| group | switch 0 | `VICTORY_CHEAP_PREP=1` at launch |
|---|---|---|
| `perf::` | 6/6 | not run |
| `host::modmenu` (registry, `perf_switches_match_their_module`) | 48/48 | 48/48 |
| `shadow::wide_tests` | 6/6 | 6/6 |
| `host::refresh_tests` | 11/11 (3 ignored) | 11/11 |
| `host::written_spans_tests` | 3/3 | not run |
| `shadow::land_tests` | 13/13 | 13/13 |

### Lock and timing tests, each `--exact` alone

| test | switch | result |
|---|---|---|
| `shadow::wide_tests::all_jobs_run_before_wide_returns` | 0 | 20/20 |
| `shadow::wide_tests::all_jobs_run_before_wide_returns` | 1 | 10/10 |
| `host::refresh_tests::landings_title_writes_and_light_refreshes_at_once` | 0 | 10/10 |
| `host::refresh_tests::landings_title_writes_and_light_refreshes_at_once` | 1 | 10/10 |
| `host::refresh_tests::cheap_prep_title_writes_forget_the_same_as_the_walk` | 0 | 10 + 10 |

**Total: 230 test passes, 0 failures.**

### Not done

- No release build: MAX builds the batch exe.
- No full suite.
- No card test.
- `clippy -p victory-gpu --lib` reports nothing in the touched code. The 2 warnings nearby (`Touch::Title`, a test-only `texture_due`) were there before.

## 6. Tip, build, credit

**Tip: `a425480d4`** on `exp/max-cheapprep`.
- One commit on 453b55735 (exp/max-batch9d).
- Scrubbed identity Marsietiss. Not pushed.
- Files: `host.rs`, `shadow.rs`, `perf.rs`, `host/modmenu.rs`.
- Switch counts: `perf::ALL` 74 → 75, `SWITCHES` 94 → 95.

**Build:**
- The target dir was seeded from batch9d's debug target.
- `cargo test -j 8 -p victory-gpu --lib --no-run` and `cargo clippy -p victory-gpu --lib` ran under BUILD-HOLD only, released each time (14:18-14:22 PC clock).
- The worktree's `target\` is **deleted**; source and commit are kept.

**Merge note:** the merge touches `perf::ALL` and `modmenu::SWITCHES` (append `cheap_prep` after the batch's last entries and fix the array lengths), and the Meter's frame-line list (`cheap_prep_line(frames)` after `crate::shadow::back_line`).

**Credit:**
- trustno1-coder #3905 (dyshay): frame profile.
- dyshay fork commit fb8b0cc9f7 (dyshay): `helpers_for` rule, per-place cost, read-once thread count.

## 7. Judge plan (rides the next batch; one run, ABAB in session)

- **Exe:** the next batch with `exp/max-cheapprep` merged. It is batch9d plus one commit; the merge touches `perf::ALL`, `modmenu::SWITCHES` and the frame-line list.
- **Route:** the heavy route at cap 256 (`VICTORY_LATE_WAIT_LISTS=256`) with the per-draw route script, batch launcher, `VICTORY_CHEAP_PREP=0` at launch.
- **Phases:** once in the world, `set_switch cheap_prep 0/1/0/1`, about 20 s each (or `alt`). A new value takes effect at the next pass, and at the next submission for the title-write index.
- **Read per phase:**
  1. The frame line: ms/frame, preparing, copies ms, draws (us/draw).
  2. The cheap prep line (phases at 1 only). Expected:
     - "skipped" is most of the passes;
     - helpers woken is far under 8 per pass;
     - "items looked at" is a small fraction of "pending".
     - If "looked at" is close to "pending", the title writes land in the same MiB blocks as the pending work. Then (2) brings nothing, and the fan-out alone is being judged.
  3. Guard lock wait and the submit-wait line, as a check that waking fewer helpers did not shift contention.
- **Stop** when two A/B pairs agree (about 2 min in the world). Stop at once on any visual change at 1. None is expected: same work, same order, and the switch is A/B-able live.
- **Verdict:** keep 1 if preparing falls 0.5 ms or more and ms/frame does not rise.
- **Expected** (not measured yet):
  - fan-out: −0.5 to −1.5 ms of preparing (dyshay's estimate −0.8 to −1.5 on the 4090);
  - title-write index: from 0 up to the walk's share of "copies" (10-12 ms). The cheap prep line's counts will say which.
