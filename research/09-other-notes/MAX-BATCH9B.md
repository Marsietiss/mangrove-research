# MAX-BATCH9B: batch 9 + pass_frame/frame_throttle + own_cpus (2026-11-30)

Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`. No game launched, nothing pushed.

## 1. Branch
- Worktree `W\build-max-batch9b`, branch `exp/max-batch9b` from exp/max-batch9 3c72b69ef (aliasprotect + friend Track A + submitsplit).
- **Tip d81fdcd2c.**
  - d7c05c97c: merge exp/max-passframe f5b535f74.
  - d81fdcd2c: merge exp/max-owncpus 11c1f20d1. Clean, no conflicts.
- Author and committer: Marsietiss noreply.
- **rangememo NOT merged.** exp/max-rangememo is still at 3c72b69ef. It has no commit of its own, only uncommitted edits in host.rs, modmenu.rs, perf.rs, shadow.rs and watch.rs. `W\MAX-RANGEMEMO-1.md` does not exist. `VICTORY_RANGE_MEMO` is not in the launchers.

**Conflicts.** All three came from the passframe merge, and every entry on both sides was kept:
- `perf::ALL`: 68 (batch 9) + 2 = **70**, adding PASS_FRAME and FRAME_THROTTLE after TABLE_SAME;
- modmenu `SWITCHES`: 88 + 2 = **90**;
- `lib.rs`: the batch-9 mods bufferheaps, neutral, winaudit and wtaudit, plus `mod throttle`.

No test hard-codes these counts. The registry tests check them (below).

**Contract question 1: no.** The resolutions only lengthen the switch arrays and declare modules. Neither branch changes frame or present order, submission order or write tracking while its switch is at its default (pass_frame 0 is the old heap decision, frame_throttle 0 waits for nothing, own_cpus unset does nothing). Nothing to report.

## 2. Tests
Debug lib test binary of the tip, `--test-threads=1`, no game running. BUILD-HOLD was taken for the release build and the test build, then released.

| group | result |
|---|---|
| host::modmenu (registry and menu, includes perf_switches_match_their_module) | 48/48 |
| perf:: (includes the_registry_names_every_switch_once...) | 5/5 |
| passframe:: | 5/5 |
| throttle::, each `--exact` alone | 8/8 (also 8/8 as a group, 17 s) |
| cores:: (owncpus) | 10 passed + 1 ignored (the system test) |
| **lock sample, each `--exact` 30 runs** | **13 tests, 390/390** |

The lock sample covered these tests:
- many_askers: aliased_blocks_protect_unlocked, copies_open_unlocked, faults_open_alone_at_level_3;
- a_block_opened_outside_the_lock..._at_level_3;
- faults_opening_alone_race..._at_level_3;
- freeing_waits..._at_level_3;
- landing_bits_lose_and_double_nothing;
- what_a_landing_wrote_is_not_sent_up_again_without_the_lock;
- lazy_landings_and_reads_on_several_threads;
- a_spinning_take_still_lets_one_thread_hold_the_lock;
- the 3 split_tests: published order, wait_sent, unlocked waits.

Logs: `W\build-max-batch9b-tests.log`, `W\build-max-batch9b-locktests.log`.

Not run: the full victory-gpu lib and the victory-shader suite.

## 3. Exe (LEAN: `cargo build --locked --release -j 8 -p victory`)
- `victory-batch9b.exe` sha256 **abecf0f79f03c67b93d54da46ab54f41de1518d78915e244b0bb94fc412cc8a3** (13,650,432 bytes).
- `victory-batch9b.pdb` sha256 7e580e0c12aa9b3472fd1b28a500d6000d600185a85dc1a96a437814a976c202.
- Copied into both `W\play-coolfox\` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`. The hashes match the build output.

## 4. Launchers (both folders, byte-identical, CRLF verified with `file`)
Both are made from Play-max-batch9.cmd, with these changes:
- run tag changed;
- `EXE=victory-batch9b.exe`;
- one block added just before the EXE line. It sits after the VICTORY_ wipe and after the base VICTORY_LOG, so the log lines append.

**Play-max-batch9b.cmd** (run tag `max-batch9b`): every batch 9 variable, plus:
- `VICTORY_PASS_FRAME=0`, `VICTORY_FRAME_THROTTLE=0`, `VICTORY_TABLE_SAME=0`;
- `VICTORY_LOG += victory_gpu::passframe=info,victory_gpu::throttle=info`. These print the "passes once a frame" and "frame throttle per frame" lines, which come from `host.rs` late_line. late() is on, because batch 9 logs already show "submissions sent ahead per frame";
- `VICTORY_OWN_CPUS` unset; no RANGE_MEMO.

**Play-max-batch9b-owncpus.cmd** (run tag `max-batch9b-owncpus`): the same, plus:
- `VICTORY_OWN_CPUS=auto`, `VICTORY_THREAD_CALLS_LOG=1`;
- `VICTORY_LOG += victory_gpu::cores=info,victory_hle::modules::affinity=info`. These print the "own processors" launch line and the "title thread calls" lines. Both are info level, so they would not show under the base `warn`;
- `VICTORY_TITLE_AFFINITY` and `VICTORY_CACHE_CORES` stay unset.

Batch 9 values that both launchers still carry:
- ALIAS_PROTECT_UNLOCKED=1, SUBMIT_SPLIT=0;
- LATE_WAIT_LISTS=32 with UNLOCK=1;
- PRESENT_DRAIN=0, FLIGHT_CAPTURE=0;
- TIMER_LOG=1.

## 5. Judge plan
**Run A: Play-max-batch9b, at the stretch spot** (-2029.14, -5326.99, 5.98), camera on the shop front, about 7.6k draws. The user's eye decides. Settle 8 s after every `set_switch`.
1. cap 64, pass_frame 0, throttle 0 (control). It must stretch. The passes line should show passes fired ahead of their lists and lists before their frame's pass > 0. If both are 0, skip step 2.
2. pass_frame 1. If clean by eye, this is the full-speed fix. The passes line should show "got none" and "lists prepared before their frame's pass" at about 0, and "lists prepared in a frame other than begun" at about 0.
3. If it still stretches: frame_throttle flip, then frame_throttle gate. In the throttle line:
   - give-ups must be 0 outside holds and loading;
   - "by plane token" should be about 1 per frame;
   - "not an origin token" should be 0.
4. cap 256 with the best clean level. Read ms at matched draws, P95 and the share of frames over 50 ms.

STOP-RUN once 2 (and 3 if needed) has an eye verdict and 4 has an ms number. Stop at once on any of these:
- give-ups outside holds;
- a hang longer than 1 s;
- black or garbage meshes;
- a crash.

**Run B: Play-max-batch9b-owncpus against run A, at the heavy spot.** Walk n=6 matched draws at cap 256 in each arm. Run A's 256 phase is the A arm: same spot and walk, so a separate walk at the heavy spot if A's 256 phase was at the stretch spot.
- In the first minute of B, check these lines; stop B if any is wrong:
  - `own processors (VICTORY_OWN_CPUS=auto): ours 16-31 ... the title's 0-15 (96 MiB) ... process default set: true`;
  - the `title thread calls: SetThreadGroupAffinity ...` masks, which show whether they fall within 0x3fff;
  - the GetLogicalProcessorInformation line.
- Compare frames over 50 ms (per 1000), the worst frame (pacing max_ms) and the median ms at matched draws.
- Verdict: B is better on frames over 50 ms and on the worst frame, and its median is not worse by more than about 1.5 ms. Then own_cpus=auto becomes the launcher default.
