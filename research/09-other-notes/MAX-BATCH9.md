# MAX-BATCH9 (assembled and built 2026-11-30 11:22 PC clock; no game run, nothing pushed)

Kit: GDKX 10.0.26100.9661 (`[kit-dir:52e6d8ab]`). No kit text copied here.

**Contract question 1 (does any merge resolution change what the console sees in order?): no.**
- The only hand edits were the two list conflicts, `perf::ALL` and modmenu `SWITCHES`. Both keep every entry: batch 9's three (window_idle_s, window_budget_mb, staging_trim), then submit_split and table_same. Lengths are 68 and 88. Menu order is host-side only.
- host.rs and descriptor/host.rs auto-merged.
  - The one close pair is batch 9's `uav_buffer` -> `title_card_buffer` change inside the card prelude. submitsplit moved that code into `card_whole`, and the merged `card_whole` uses `title_card_buffer` (checked by reading).
  - batch 9's other hunks near submitsplit's add only `watch::submitwait::submitting()` markers in execute/submit. These are counters and log only.
- Submission, fence and queue order are unchanged on the default path, because submit_split=0 and table_same=0 are the old path. With split=1, publishing order equals sending order (the `wait_sent` test, 50/50).
- Shader cache keys are unchanged. submitsplit touches only victory-gpu files, not victory-shader, shader_cache.rs or build.rs, so `cache-max-batch5` stays warm.

## 1. Credit rewrite (local only, unpushed)
Method: `git filter-branch --msg-filter` over `^exp/max-aliasprotect exp/max-batch9 exp/max-batch9-wave`, which rewrites both branches in one pass. Each `Credit: friend/2026-11-30-overnight X` became `Credit: lxcky77 (friend/2026-11-30-overnight X)`.
- Every commit keeps the **same tree**.
- Author, committer and both dates are unchanged on all 12 (Marsietiss noreply).
- Each message changed exactly 1 line (2 diff lines), except `dcd8a2049`, which has no credit line and changed 0 lines.
- The backup refs `refs/original/*` are kept.

| old | new | tree old = new | credit now |
|---|---|---|---|
| `95a9c48ca` | `7918e0481` | `5ed54fae5` = `5ed54fae5` | lxcky77 (friend/2026-11-30-overnight 7713975a1) |
| `19ea52f4d` | `9127136c3` | `4bc03a61d` = `4bc03a61d` | lxcky77 (friend/2026-11-30-overnight a706db4d6) |
| `548ee9720` | `a73e186ee` | `03cbf5e01` = `03cbf5e01` | lxcky77 (friend/2026-11-30-overnight 107c9f652) |
| `1b9a861e6` | `d38d6653c` | `deb3507d5` = `deb3507d5` | lxcky77 (friend/2026-11-30-overnight fb0807e07) |
| `e6d23dfb0` | `496b50388` | `9f9992fc5` = `9f9992fc5` | lxcky77 (friend/2026-11-30-overnight 8a5545485) |
| `1b53c0343` | `9adf52b23` | `90aee0c54` = `90aee0c54` | lxcky77 (friend/2026-11-30-overnight 3889a0574, a9279a8a3) |
| `4acb07788` | `a3087b034` | `8b2baee01` = `8b2baee01` | lxcky77 (friend/2026-11-30-overnight 99f1bc0b4) |
| `6abd58ce0` | `d3d2e51d7` | `eae37a3f5` = `eae37a3f5` | lxcky77 (friend/2026-11-30-overnight 94aad97a0 (notes)) |
| `dcd8a2049` | `41aeaf91d` | `c90370213` = `c90370213` | (none; our sampler-folder port) |
| `3a6e27e30` | `c06761492` | `19bb5956d` = `19bb5956d` | lxcky77 (friend/2026-11-30-overnight 2253923cd (root-signature slot tag)) |
| `1bd4aa100` | `cf8b75a94` | `14f1bccb4` = `14f1bccb4` | lxcky77 (friend/2026-11-30-overnight 6f05f45d9) (wave) |
| `ad95c9cd2` | `c64419cf8` | `591e9eff6` = `591e9eff6` | lxcky77 (friend/2026-11-30-overnight 07bb07cb3) (wave) |

Review nits and credits:
- **`2e576c8ad`** (on exp/max-batch9):
  - Removed the stray doc line "Every live switch of this module…" above `WINDOW_IDLE` in perf.rs.
  - `let mut size` -> `let size` in bufferheaps/tests.rs:209. That was the "unused" warning, a needless `mut`; the test build no longer warns there.
  - Added a CREDITS.md line for **lxcky77**: counters, window and write-tracking audits, window idle and budget, staging trim, buffer heaps, sampler slot tags.
- **exp/max-batch9-wave** is now `c64419cf8` -> `f31d977a4` (cherry-pick of 2e576c8ad) -> **`971a439e4`**.
  - "RTX 4090 D3D12 verification" became "D3D12 verification on the card".
  - The 6 `*_on_rtx` tests are now `*_on_card`.
  - Its CREDITS line adds "paired wave64 lowering and fallbacks".
  - Not compiled (pure rename, no other references). Wave exe not built, as asked.
- CHANGES.md has no batch 9 entries yet. The lxcky77 credit goes in the release notes when batch 9 lands in a release.

## 2. Assembly
- **exp/max-batch9 tip `3c72b69ef8d761344357da8f841eb9b578d8eece`** in worktree `W\build-max-batch9`, built from these steps:
  - `c06761492` (rewritten batch 9);
  - `2e576c8ad` (nits and credits);
  - `3c72b69ef`, a merge of exp/max-submitsplit `17b1d9bab`. Both sides sit on aliasprotect `ec5e81c45`.
- Conflicts: only `SWITCHES` (86 vs 85 -> 88) and `perf::ALL` (66 vs 65 -> 68) and their tails. All entries are kept. The registry tests needed no edit.
- Identity: Marsietiss noreply on every new commit. Messages are scrubbed.
- split_send's preconditions hold under this launcher, so the live flip acts:
  - relay stage 2 (VICTORY_RELAY unset), RELAY_COPY=1, SEND_OWN default on;
  - FLIGHT_CAPTURE=0, no UPCOPY_CHECK, no LEVELS_ON_DEMAND.

## 3. Tests (debug lib test binary of the tip, `--test-threads=1`, no game running)
- **Modules: 119/119.**

  | module | passed |
  |---|---|
  | host::modmenu (registry, incl. perf_switches_match_their_module) | 48 |
  | perf:: | 5 |
  | pipeline::samplers | 16 |
  | pipeline::library | 12 |
  | pipeline::host | 11 |
  | bufferheaps | 11 |
  | watch::submitwait | 3 |
  | othercount | 5 |
  | winaudit | 5 |
  | wtaudit | 3 |

- **submitsplit's 4 new tests, each `--exact` 50 runs: 200/200.**
  - `draw::tests::table_same_leaves_what_the_card_reads_as_it_was`
  - `host::split_tests::published_submissions_reach_the_card_in_their_order`
  - `host::split_tests::wait_sent_returns_when_the_sender_is_done`
  - `host::split_tests::waits_without_the_submission_lock_leave_its_counts`
- **Lock sample, each `--exact` 50 runs: 10 tests, 500/500.**
  - `many_askers` ×3: aliased_blocks_protect_unlocked, copies_open_unlocked, faults_open_alone_at_level_3
  - `a_block_opened_outside_the_lock_…_at_level_3`
  - `faults_opening_alone_race_…_at_level_3`
  - `freeing_waits_…_at_level_3`
  - `landing_bits_lose_and_double_nothing_with_landers_and_a_looker`
  - `what_a_landing_wrote_is_not_sent_up_again_without_the_lock`
  - `lazy_landings_and_reads_on_several_threads`
  - `a_spinning_take_still_lets_one_thread_hold_the_lock`
- Not run: the full victory-gpu lib, the victory-shader suite, and the wave branch.
- Warnings left are older: descriptor.rs:2248 `unordered`, host.rs:17240 `mut step`, and known.rs drop-of-Copy.

## 4. Exe (LEAN: `cargo build --locked --release -j 8 -p victory`, BUILD-HOLD taken and released)
- `victory-batch9.exe` sha256 **398fe85dbdf6d4350a1280aaa05904ae7e4b738c0bb54f7e71a32d865d865725** (13,633,024 bytes).
- Fresh byte copies, same sha, in `W\play-coolfox\` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`.
- The env names SUBMIT_SPLIT, TABLE_SAME, CARD_BUFFER_HEAPS, STAGING_TRIM, WINDOW_IDLE_S, OTHER_COUNT and ALIAS_PROTECT_UNLOCKED were all found in the exe.
- `mod-addresses.local.txt` is beside the exe in both folders (same md5 as W's).

## 5. Launchers (both folders, byte-identical per name, CRLF checked with `file`)
**`Play-max-batch9.cmd`** is made from Play-max-batch8.cmd.
- Run tag `max-batch9`, `cache-max-batch5`, `EXE=victory-batch9.exe`.
- `VICTORY_LOG` gains `victory_gpu::bufferheaps=info`, which is silent while heaps are off.
- Batch 9 block after the VICTORY_ wipe, just before EXE:
  - `ALIAS_PROTECT_UNLOCKED=1`
  - `SUBMIT_SPLIT=0`, `TABLE_SAME=0` (live A/B)
  - `WRITTEN_AT=1`, `WROTE_PARTS=1`, `FENCE_NARROW=1`
  - `WC_NO_BACK=0`, `LAND_FREE=0`, `OPEN_UNLOCKED=0`
  - `LATE_WAIT_LISTS_UNLOCK=1`, `LATE_WAIT_LISTS=32`
  - `SHOW_NEW_ONLY=0`
- Left unset (grep 0): lxcky77's switches, PICKED_WRITES, CARD_ALL and WINDOWS_OWN.

**`Play-max-batch9-heaps.cmd`** is the same, plus:
- run tag `max-batch9-heaps`;
- `CARD_BUFFER_HEAPS=1`, `TITLE_BUFFER_HEAPS=1`, `STAGING_TRIM=1`, `WINDOW_IDLE_S=10`, `OTHER_COUNT=1`.

Not ours: `Play-max-batch9a.cmd` (09:41, LF-only endings, EXE victory-batch9a.exe) sits in the freezerun folder. It was left untouched.

## Judge plan
**Run 1: Play-max-batch9, heavy spot (FULL-STACK spot, clock 12), compare at matched draws ~5.2-5.8k.** Flip one switch at a time, 30-60 s a phase, or use `alt`.
1. `submit_split` 0/1/0/1.
   - Read the frame line's sender work per frame, submit-thread ms, frame ms and frames over 50 ms.
   - Scout 1111 (#3809, third machine): submit 29.5 -> 20.6 ms; >50 ms frames 6.3 % -> 1.4 %.
   - Stop at once on stale or flickering textures, a stall naming the sender, or an access violation.
2. `table_same` 0/1/0/1.
   - Read the skipped-entries count on the live-switch line, µs per draw, frame ms and frames over 50 ms.
   - Watch for wrong textures or depth with 1.
- STOP-RUN once two ABAB pairs agree for each switch.
- alias_protect_unlocked stays 1 throughout. Its guard-lock line should keep the -67 % waits.

**Run 2: Play-max-batch9-heaps against run 1.** Heaps are launch-only, so this is a second launch.
- World-entry stop: `frame pacing … max_ms` at world entry and the `entry burst per` lines. R4 reference: 3,045-3,577 ms. lxcky77's measure was 1.9-2.1 s -> 0.8-1.0 s, taken on the window-audit line, which needs `VICTORY_WINDOW_AUDIT=1` and is not set here.
- Memory lines: private, working set, free RAM and card/shared. With OTHER_COUNT=1, check the by-caller remainder is never negative.
- `bufferheaps` lines: heaps made, live MB, reused, let go.
- 10-minute soak: the memory line and heap counts flat after load, with no creep.
- Keep submit_split 0 in this run. Heaps + split was never tested together, since pieces return by flight ticket.
- CARD_BUFFER_HEAPS with HASH_SLICES=1 (set in this launcher) is untested live (MAX-BATCH9-INTEGRATE risk). Watch for hash-pass errors and "no buffer in a heap" warnings.
