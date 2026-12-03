# MAX-BATCH8 (built 2026-11-30 08:28 PC clock; no game run, nothing pushed)

Kit: GDKX 10.0.26100.9661. No kit text copied here. **Contract question 1 (does any conflict resolution change what the console sees in order: write tracking, guards, landing, refresh?): no.** The only hand edits were the two array lengths below. Both merges auto-merged on disjoint hunks:
- open_unlocked touches watch.rs: opened_for_writing, SOLE bits, and the wait in title_memory_freed after `open`.
- wc_no_back's `memory_gone` hooks sit at the top of title_memory_unmapping/freed and stay first.
- land_free touches only shadow.rs landing bits and the traffic line.

All three new switches default to 0, which is the old path.

## Branch
- Worktree `W\build-max-batch8`, branch `exp/max-batch8`, own `target\`.
- **Tip `921269a71855a63ae19f82c2458a5a999266768c`**
  - `80cca6d86`: merge exp/max-openunlocked `ca2e3eb5b` (from 40e1e6bc3) onto exp/max-wcnoback `a12a061a3`.
  - `921269a71`: merge exp/max-landfree `8477accf6` (cd6274f8c land_free + 8477accf6 VICTORY_AUTO_TRIM; MAX-LANDFREE-1 says tests pass).
- exp/max-aliascard* is not merged.
- Conflicts: none that git marked. The silent ones: both sides of each merge had raised `SWITCHES: [Switch; N]` and `perf::ALL: [&Live; N]` by one, so git kept a single +1.
  - Fixed to 81/61 after the openunlocked merge and 82/62 after landfree. The counted entries match.
  - Every switch is kept, and `choices[0] == "0"` is asserted in the registry test for OPEN_UNLOCKED, WC_NO_BACK and LAND_FREE.
- Identity: Marsietiss, scrubbed messages.

## Tests (lean test build of the tip, `--test-threads=1`, low priority, a game running alongside)
- **A. Targeted modules, 70/70 pass:**
  - `perf::` 5
  - `host::modmenu::` 48 (registry and menu list)
  - `wcnoback::` 1
  - `shadow::wc_no_back_tests::` 2
  - `host::batch::title_writes_at_range_only_invalidate_overlapping_textures` 1 (fc05a1b5)
  - `host::refresh_tests::written_at_*` 2
  - `narrow_title_write*` 2
  - `descriptor::…a_texture_written_at_the_start_of_another_replaces_it` 1
  - `shadow::landing_tests::` 4
  - `autotrim::` 2 (including a real EmptyWorkingSet)
  - `the_guard_lock_line_counts_openings_for_writing` 1
  - `an_aliased_block_opens_for_writing_under_the_lock` 1
- **B. Lock and race tests, each `--exact` alone, one process per run, 50 runs each: 16 tests, 800/800 pass:**
  - the 6 open_unlocked tests;
  - the 8 existing split and level-3 tests (`a_block_opened_outside_the_lock_…` ±level_3, `faults_opening_alone_race_…` ±level_3, `no_write_is_lost_…faults_open_alone` ±level_3, `freeing_waits_…` ±level_3);
  - `landing_bits_lose_and_double_nothing_with_landers_and_a_looker`;
  - `written_at_does_first_whatever_reads_the_written_bytes`.
- Not run: the whole victory-gpu lib (runs come first) and the diagnostics build.

## Exe (LEAN: `cargo build --locked --release -p victory`)
- `victory-batch8.exe` sha256 **05823bc3c83d50a291f59ccaf7630efd7de9abb9b6afcb71952122bd028a4984** (13,388,800 B)
- `victory-batch8.pdb` sha256 5c633e9da1318c93bbeb3e1ddb64d5cd24bb7f60995eef0f4b3a9181e9051611
- Fresh byte copies in `W\play-coolfox\` and in `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`.
- `mod-addresses.local.txt` is now beside the exe in both folders (copied into W\play-coolfox). The launcher's `VICTORY_MOD_ADDRESSES` points at the parent folder's copy, which exists in both folders.
- Lean build: the per-frame lines below are all plain `tracing::info!` lines, with no diagnostics gate. The `spans`/`split` lines are diagnostics-only and are absent.

## Launchers (both folders, byte-identical, CRLF checked with `file`)
`Play-max-batch8.cmd` is made from `Play-max-batch7-flight-nopicked.cmd`.
- Run tag `max-batch8`, `cache-max-batch5`, `EXE=victory-batch8.exe`.
- After the VICTORY_ wipe line (batch 8 block, at the end):
  - `SHOW_NEW_ONLY=0`, `LATE_WAIT_LISTS_UNLOCK=1`
  - `WRITTEN_AT=1`, `WROTE_PARTS=1`, `FENCE_NARROW=1`
  - `OPEN_UNLOCKED=0`, `WC_NO_BACK=0`, `LAND_FREE=0`
  - `AUTO_TRIM=0`: it must stay off here, because this PC sits below the 2560 MB line and would trim every 8 s.
  - `STREAM_TRACE=1`
- The old `WRITTEN_AT=0` line is removed, and so are the batch 7 `victory_gpu::picked=info` addition and its comment.
- `VICTORY_LOG` gains `victory_gpu::wcnoback=info`.
  - open_unlocked and land_free need no target: the guard-lock line is logged by host.rs and the take_landed part by host/traffic, both under `victory_gpu::host`.
  - autotrim's line would need `victory_gpu::autotrim=info`. It is not added, because trim is off.
- `PICKED_WRITES` appears 0 times (grep).

`Play-max-batch8-own.cmd` is identical except for:
- run tag `max-batch8-own`;
- `VICTORY_CARD_ALL=1` and `VICTORY_WINDOWS_OWN=1`, just before EXE.

Both env names were checked in the batch 8 source, and both are read in a lean build (no cfg gate):
- `CARD_ALL` (shadow.rs:611, `OnceLock`, "1") does two things:
  - sets the card-copy minimum size to 0 (shadow.rs:266), so every title buffer copy gets two sides;
  - `card_for` (589) falls back to a card-side copy in PC memory when card room is short (<1 GiB).
- `WINDOWS_OWN` (shadow.rs:769) gives windows outside buffers two sides too (`window_card_for`, 706). It needs `cards()` on, and `VICTORY_CARD_BUFFERS` is not 0 in this launcher.
- Both are launch-only: read once, with no live switch.
- This is the zero-code stretch test of MAX-ALIASCARD-2 "Refute 2". It has never run in our tree. Expect much more upload traffic: the note cites 3.3 GB of window bytes in capture replay2.

## Judge plan (one Play-max-batch8 run, heavy spot = FULL-STACK spot, clock 12, walk ABAB, compare at matched draws ~5.2-5.8k)
Flip one switch at a time with `set_switch <name> 0/1`, about 30-60 s a phase, or use `<name> alt` (20 s halves, MIXED halves dropped). Stop (STOP-RUN) once two ABAB pairs agree for each switch.

1. **open_unlocked** 0→1→0→1. Read the `guards' lock per frame, all threads:` line, giving `takes waited <ms>`. Expect -10 to -30 ms of all-thread waits.
   - Read its `open_unlocked=` part: `taken unlocked (… opened …)` should be about the old under-lock count, and `fell back` should be small.
     - If `fell back` ≈ `under the lock`, the blocks are aliased. Stop: there is nothing to buy there.
   - Then read prep ms and µs per draw, and frame ms.
   - Stop at once on texture flicker, stretch or stale textures with 1, a "refaulted" warning, an access violation, or the freeze holder naming an opening.
2. **land_free** `alt`, standing still at the 174 MiB-buffer heavy spot.
   - Read the `landings in title memory looked at by refreshes per frame` line, its `take_landed (land_free=N): X MB given, Y MB gone through page by page, Z ms` part. Y should drop a lot with 1.
   - ECHO MB ("held already and left", "the title's too") must not rise with 1: a rise means missed pages.
   - Pass: page-by-page MB down, prep ms not worse, and nothing visible.
3. **wc_no_back** at the stretch spot (NPCs close) 0/1/0/1 for 40 s each, then `alt` at the heavy spot.
   - Read the `write-combined copies per frame (wc_no_back=…)` line: skipped > 0 and MB not copied back (~25 MB in the tester's case); spoils ~0 and flat; title-changed runs ~0.
   - Read the `write-combined title memory: … not copied back (wc_no_back)` kept lines (target wcnoback), which name the buffers.
   - Compare passes should fall under 1.
   - Stop at once on dark, black or missing content with 1, and record the kept spans.
   - Pass: -1.5 ms at matched draws, or the stretch gone with ms neutral.
4. **written_at** is on at launch (1), together with wrote_parts and fence_narrow (the 06:04 B stack).
   - Read `title writes of ours per frame (VICTORY_WRITTEN_AT): A flushed all (alias or empty), B flushed the refreshes or textures they read, C flushed none`.
   - With #3524 (fc05a1b5), B should fall against batch 7's written_at=1 numbers (the tester was left with 25-31 a frame), and C should be most of them.
   - One live 1→0→1 pair settles whether it still pays on top of the others. Watch for no new texture flicker.
- **Separate run, Play-max-batch8-own** (launch-only stretch test): at the stretch spot, judge by eye whether the stretch is gone. Also note upload MB and frame ms against the batch8 run at the same spot.
  - If it still stretches, that matches the #2185 report, and the stretch is not one-sided copies.
- AUTO_TRIM is not judged here. Per MAX-LANDFREE-1, it needs a 16 GB-class PC, or `VICTORY_AUTO_TRIM=1 VICTORY_AUTO_TRIM_MB=1024 VICTORY_AUTO_TRIM_EVERY_S=20`, in a separate session.
