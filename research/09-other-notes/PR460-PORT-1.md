# PR460-PORT-1: foxhound PR460 (skip the redundant second guard_ahead) adapted

Branch: max/ringbook, worktree build-ringbook (parent 4161445d4). One commit, host.rs only.
No run, no exe, no push, no subagents.

## What foxhound PR460 does

readmet3xt-lab/foxhound PR460 (commit ab905fb5, `crates/victory-gpu/src/host.rs`, +12 -3):
when `VICTORY_ASK_FIRST=1` and `VICTORY_GUARD_FIRST=1`, `watch::ask_first` already runs
`guard_ahead(&guarded)` on a background thread beside `ask_once`. `Host::submit` then called
`guard_ahead(&batch.guarded)` a second time on the submitting thread, even when the span walk was
not made again and no flight was waited for or settled. The PR records `guarded_from` before
`batch.copy_spans_first(own.list())` and, when `copy_walk_once() && asked_first.is_some() &&
batch.spans_steps == others && guard_first() && !waited_for_flights && !settled_for_sweep`, guards
only `&batch.guarded[guarded_from..]` (usually empty). Reported gain there: "asking the write
watch" 37.5-65.3 ms/frame -> 11.6-11.9, preparing 125-186 ms -> 49.2 (Linux, Proton, RTX 3060).

## Why the diff cannot be applied literally here

`guard_ahead`, `guarded_copy`, `guard_first`, `copy_walk_once` and `spans_steps` do not exist in
this tree, in its history, or in ext/VIctory HEAD: `git grep` and `git log -S` over all refs find
them only in imported foreign branches (fx-pr995, friend/lxcky77-uploads-stage1's
`watch::guard_first` port, which is not merged). Mangrove's batched pass is not a guard batch:
view-memory guarding happens per copy inside `watch::writes` (`Shadow::update`), and the
submission's batched pass is the write-watch asking (`watch::ask_once` / `ask_ahead`).

The asking half of PR460 is already in this tree: with `VICTORY_ASK_FIRST=1`,
`watch::AskBeside` makes the submission's asking on a thread of its own, and `submit` calls
`watch::ask_uncovered`, which asks only what the standing asking does not hold. A full second
asking is made only when the beside asking failed or a flight was waited for or settled
(`asking.end() && !redo`).

What is left is the same shape one stage later: `Batch::refresh_front` asks the write watch about
its front spans again (`watch::ask_ahead`), even though the submission's asking was just made on
the same spans (a superset: `asked_spans(runs)` plus the card-steps list's `also`). When the
standing asking holds something, `ask_ahead` returns at its `journal().kept` check. When it holds
nothing (nothing in the spans was watchable), `ask_ahead` repeats the walk, the filtering, the
sort and the kernel ask on the submitting thread, for exactly the ranges the beside thread has
just asked. That is this tree's "second guard_ahead".

## The adaptation (this commit)

`crates/victory-gpu/src/host.rs` only:

- `struct Batch` gains `asked_beside: bool` (default false), documented as the PR460 adaptation.
- New pure helper `asked_beside_stands(once, ask_first, beside_done, redone)`:
  `once && ask_first && beside_done && !redone`. Terms map one to one: `once` =
  `watch::once()` (the one asking per submission, the thing `copy_walk_once` gated upstream);
  `ask_first` = `perf::ASK_FIRST` (`VICTORY_ASK_FIRST`); `beside_done` = the beside asking was
  made on these spans (`asking.end()` true, no `redo`); `redone` = a flight was waited for or a
  sweep settled since (the same condition as `!waited_for_flights && !settled_for_sweep`).
- `Host::submit`: `asked_beside` is set in the `Some(true)` / `ask_first` branch (the beside
  asking ran and `ask_uncovered` made the delta ask). It is cleared when `settle_stale` settles a
  flight, and when `from_writers_checked` falls back and re-asks (`ask_once`). The final flag is
  `batch.asked_beside = asked_beside_stands(watch::once(), ask_first, asked_beside, redo)`.
- `Batch::refresh_front`: the batched asking is skipped when `!self.front_asks_again()`
  (`front_asks_again` is `!asked_beside`). `ask_ahead_done()` still runs, so the journal's state
  after the refresh is what it was.

Default behavior: `VICTORY_ASK_FIRST` is `0` by default in this tree (`perf::ASK_FIRST`, first
choice `0`), and the beside asking also needs `VICTORY_ASK_ONCE` (default on) and `late`. With
`ASK_FIRST` off, `asked_beside` stays false and `refresh_front` asks exactly as before, byte for
byte.

What changes when it is on: in the `journal().kept == false` case the front refresh no longer
makes its own batched asking; the refresh threads answer through `writes`, which asks the kernel
per copy, as they do without a standing asking. Correctness is unchanged (the standing asking is
the documented trade of `VICTORY_ASK_FIRST`: writes made during planning are seen by `writes` or
the next submission's asking). The net cost of this trade is not measured here: no run was made
(rule: this is a source-only port).

## Test

`host::tests::the_front_refresh_asks_again_only_when_the_beside_asking_does_not_stand` (in
`crates/victory-gpu/src/host.rs`, run with `--test-threads=1`). It checks the skip and its four
controls through the same helper and `Batch` predicate the site uses:

1. `(true, true, true, false)` -> the beside asking stands, the front refresh does not ask.
2. `(true, true, true, true)` -> a settle or a waited-for flight: it asks again.
3. `(true, true, false, false)` -> the beside asking failed: it asks.
4. `(true, false, true, false)` -> `ASK_FIRST` off: it asks, as before.
5. `(false, true, true, false)` -> `ASK_ONCE` off: no beside asking, it asks.

Mutations that must fail it (run and recorded below): `front_asks_again` always true, and
`asked_beside_stands` dropping `!redone`.

## Results

Commit 6f8a99d1f on max/ringbook (parent 4161445d4), host.rs only, others' uncommitted
work in the shared build-ringbook tree left out.

- New test, `cargo test -p victory-gpu --lib the_front_refresh_asks_again_only_when_the_beside_asking_does_not_stand -- --test-threads=1`
  (through `tools\lock run --kind test`): `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1350 filtered out`, exit 0.
- Mutation (`front_asks_again` -> always true, temporary, reverted): `test host::tests::the_front_refresh_asks_again_only_when_the_beside_asking_does_not_stand ... FAILED`,
  `test result: FAILED. 0 passed; 1 failed`, exit 101.
- `python -I tools\\check.py build-ringbook --base 4030004c9`, at the tree HEAD after the garlic
  and ring-host commits (6f8a99d1f is its parent chain; the tree was clean):
  `- 18:05 CHECK build-ringbook 44193cc73 vs base 4030004c9: unified_back 6/0; keep_left 0/0;
  shadow 121/0; inplace 15/0; replan 23/0; lock 159/0; smoke 336/0; card_steps 24/0;
  foxcopyup 4/0; NO NEW FAILURES; log check-logs\\20261202-180216-build-ringbook.log`.

Two earlier attempts were blocked by the shared worktree, not by this change. The first test
build failed in another agent's uncommitted `placegarlic.rs` (`list.cast()` without
`windows_core::interface::Interface` in scope, E0599); the garlic agent fixed it. A first
check.py run next to another check.py in the same `target` reported shadow 0/1 with
`LNK1104: cannot open ... victory_gpu-18e7953c127f5c73.exe` (two test slots replacing the same
binary); with the slots clear the same tree gave shadow 121/0 and NO NEW FAILURES.

Not checked: no game run, no exe, no frame-time measurement of the saved CPU; the skip path is
only reachable with `VICTORY_ASK_FIRST=1`, which is off by default here.