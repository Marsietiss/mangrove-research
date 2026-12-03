# MAX batch 9d

Kit: GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`), source of truth. No kit text is copied here.

## Tip
- Branch `exp/max-batch9d`, worktree `W\build-max-batch9d`.
- Tip **453b55735**. Not pushed.
- Base: `exp/max-batch9b` at aa56a2df6. That is 9c: batch 9b + range_memo + frame_throttle writer/writer_n + the throttle probe.
- The uncommitted `writes_title` kinds work in `W\build-max-batch9b` (host.rs, throttle.rs) is **not** in this batch.

| commit | what |
|---|---|
| 9bbd4e0a5 | merge `exp/max-parback` 588ac940e (parallel_copy_back, live, default 0) |
| 453b55735 | merge `exp/max-texback` b8da74eeb (texback_whole and texback_dedupe, live, default 0; detile_fast is on by default, and `VICTORY_DETILE_FAST=0` turns it off) |

## Contract question 1: does any merge resolution change console-visible ordering?
**No.** The resolutions touch only these:
- **Frame-line format.** The tail is now `{refused}{memo}{spread}`, with both arguments kept.
- **perf.rs.**
  - `perf::ALL` keeps every entry: range_memo, parallel_copy_back, texback_whole, texback_dedupe. Its length is 70 → **74**.
  - Both default-0 asserts in the perf test are kept.
- **modmenu.rs.** `SWITCHES` keeps every entry, in the same order as `perf::ALL`. Its length is 90 → **94**.

The texback merge applied cleanly. Its read-back plan (`read_backs_flight` and `texback_plan`) is the branch's own code. It still lands before the flight's bottom-of-pipe writes and fences.

In the parback code, `land::each_on` returns only after every job. Fences, bottom-of-pipe writes and read-backs are still published after that join. This is tested below: `the_title_is_told_only_after_every_piece_landed`, 20/20.

## Tests
All with `--test-threads=1`, from the debug lib test exe, with no game running. Logs: `W\build-max-batch9d-tests.log` and `W\build-max-batch9d-locktests.log`.

| group | result |
|---|---|
| host::modmenu (registry, perf_switches_match_their_module) | 48/48 |
| perf:: (registry names every switch, old behaviour first) | 6/6 |
| land:: | 9/9 (+1 ignored benchmark) |
| shadow::land_tests | 13/13 |
| parback's 5 new tests, each `--exact` | 5/5 |
| texback:: | 7/7 |
| victory-formats (texback's detile and whole-fill tests) | 50/50 (+5 ignored) |
| range_memo: shadow::memo_tests | 5/5 (154 s) |
| range_memo: watch aliasing test `--exact` | 1/1 |
| throttle:: and throttle::probe::, each `--exact` | 17/17 |
| **lock sample: 22 tests, each `--exact` 20 runs** | **440/440** |

The lock sample covered:
- the 13 tests from the 9b sample;
- the land pool tests: calls every number once, panicking job, live thread count, landings beside the title;
- shadow::land_tests: title bytes going in, told only after every piece, same bytes on any thread count;
- host::refresh_tests::landings_title_writes_and_light_refreshes_at_once;
- range_memo's alias-view test.

Build notes:
- The release build adds one warning: `read_backs` is never used in the lean build. It comes from texback, which moved its callers to `read_backs_but`, and is harmless.
- BUILD-HOLD was taken only around cargo, from 12:31 to about 12:35, then released.

## Exe (lean)
`cargo build -j 8 --locked --release -p victory`

- `victory-batch9d.exe` sha256 `77662bfaf8806926cec2d61c9e1f41ce94074ad7d8004a7a9d16c6af8fc9598e`
- `victory-batch9d.pdb` sha256 `334f8e039596449ace3805a2a01f551c5c708d805fd54b189de768bf728a457d`
- Both files are in `W\play-coolfox\` and in `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`, with the same bytes.

## Launcher `Play-max-batch9d.cmd`
- Made from `Play-max-batch9c.cmd`, CRLF kept (`file`: CRLF, 303/303 lines).
- It is in both folders, with the same bytes.
- Run tag: `max-batch9d`. EXE: `victory-batch9d.exe`.

Changes from 9c:
- `VICTORY_OWN_CPUS=auto`
- `VICTORY_FRAMEGEN=0` (frame generation forced off for measuring)
- `VICTORY_PARALLEL_COPY_BACK=0`
- `VICTORY_TEXBACK_WHOLE=0`
- `VICTORY_TEXBACK_DEDUPE=0`
- `VICTORY_LOG` gains `victory_gpu::land=info,victory_gpu::texback=info`

Kept from 9c:
- `VICTORY_RANGE_MEMO=0`
- `VICTORY_FRAME_THROTTLE=0`
- `VICTORY_THROTTLE_PROBE=1`
- `VICTORY_ALIAS_PROTECT_UNLOCKED=1` (A/B 1 vs 0 live)
- passframe/throttle log targets

`VICTORY_TITLE_AFFINITY` is not set.

Live switches to flip in the run: `parallel_copy_back` 0/1, `texback_whole`, `texback_dedupe`, `alias_protect_unlocked` 1/0, `range_memo`, `frame_throttle`.

## Judge lines
- **Frame line:**
  - `copying back X ms`;
  - its tail `; copy-back merges spread (parallel_copy_back=…): batches, jobs, threads (most, allowed)`;
  - `; copies served by the memo …` (only when range_memo is on or served).
- **New line:** `copying back, per frame: texture read-backs …`.
- **land=info:** the landing split ("merging what was fetched").
