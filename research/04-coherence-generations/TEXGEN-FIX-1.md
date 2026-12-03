# TEXGEN-FIX-1: the review's four P1 and the P2 control and cost, fixed (build-texgen2, max/texgen2)

Worktree `build-texgen2` on `max/texgen2`, from `max/count-batch` 684102ee1 (contains 3b69c2261 + 3a910d25e, checked with `merge-base --is-ancestor`). No game run, no push. Every cargo went through `tools\lock` (owner TEXGEN-FIX), `CARGO_INCREMENTAL=0` (disk). Sources used first: `TEXGEN-REVIEW-1.md` (the spec, file:line), the worktree itself (the code graph snapshot is stale for texgen/texture), contracts as named below. Kit text is not copied anywhere.

Default (`texture_gen=0`) is byte-identical in decisions: the texture site is `if mode != Off { judge_turn(..) }` as before; `bump` is an inline `if on()`; the one new off-path call is none (`Live::set` runs `texgen::floor()` only when the switch goes from off to on; `title_memory_freed` calls `undistrust` only inside the `refreshcause::on() || texgen::on()` block it already had).

## Commits (one per item, oldest first)

| item | SHA |
|---|---|
| P2 cost | `9a6b6091d` |
| P1-2 lost bump | `b0f176329` |
| P1-1 hot window + sticky blind | `b991dbb16` |
| P1-4 off->on floor | `4f44c504d` |
| P1-3 pending overlapped read | `d6caa19a7` |
| P2 positive control (check_plant) + integer line | `d1bacd49a` |
| census pin (my tests call the told writers a second time) | `3a6a75e23` |

Gate on the head, quoted (check.py, base 684102ee1):

```
- 16:09 CHECK build-texgen2 3a6a75e23 vs base 684102ee1: hostpoolcount 37/0; injector_admission 8/0; menu 150/1 (1 known); lock 178/0; smoke 336/0; foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); refreshclass 82/0; coz 15/0; NO NEW FAILURES; log check-logs\20261203-160801-build-texgen2.log
```

(The first gate on d1bacd49a had 1 NEW failure, `holdpages::tests::contract_count_s4_writer_census`: my new tests call `writing`, `kernel_writing`, `title_memory_written` once more each; the pin lists them now. The menu failure is the known base one; adding the value `check_plant` did not change the menu group.)

Release exe (tree clean at 3a6a75e23, `cargo build --release -p victory` through the lock, 16:10):
`W\texgen2-exe\victory.exe`, 15,574,528 B, SHA256 `5399FF16F3DEFBFECC408B8C1409629CD18A58802F15C34ABCEECDCD7CC8B1B8` (strings checked inside: `check_plant`, `hash changed with generation moved`, `missed writers: `). Make a fresh byte copy for a run.

## The fixes

Contract rules named per item: CP-A25 (a title store before the submit call is in the bytes: no bookkeeping of ours may lose it), MEM-A16 (every address shows the same bytes), WT A20 (a kernel read may complete after the call: VIOLATED for overlapped by the old code), TX.md:137 (the hot-hash policy: nothing may change what a shader or CPU reader sees). Our house rule: absence of evidence is never evidence of absence (CONDUCTOR reachability/vacuous-zero).

Shared structure: the one TEX-GEN site in `texture.rs` (`refresh_timed`, now :1509) calls `texgen::judge_turn(&mut last.texgen, mode, &Asking{..})` (texgen.rs:351); that function is what the tests drive, so the call site's decision is tested, not only `decide`. `Last.gen_seen` became `Last.texgen: texgen::Seen` (number, moved, exposed, blind).

### P1-2 lost bump between `since()` and `now()` (b0f176329)
- Fix: `sample_with` (texgen.rs:196) takes the number FIRST, then asks `since`; a bump in between reads as moved this turn and once more the next (conservative), never as seen.
- Test: `refreshclass_texgen_a_bump_between_the_samples_is_not_lost` (tests.rs:342): drives `judge_turn_with` with a bump placed in the gap (`gap` closure runs between the two samples).
- Must-fail: swapped the order in `sample_with` (since first, then now) -> `the bump landed between the two samples: this turn reads  left: Skip right: Read`; restored.
- Rule kept: CP-A25 (the unjournaled writer's bump is the net).

### P1-1 hot window skipped + sticky blind (b991dbb16)
- Fix: the site passes `turn && !hot` (texgen.rs:`judge_turn_with` -> `decide(mode, asking.turn && !asking.hot, ..)`; texture.rs:1509 builds `Asking{.., turn, hot, ..}`), and `Seen.blind` (set by `texgen::found_blind`, texgen.rs:308, called from texture.rs:1529 in the `found_blind` closure whenever the hash found a change with the journal unmarked) vetoes Skip for good. It is set when the generation stood still at that asking, or the texture was exposed; a change after a moved generation is a writer we do see and does not set it. `decide` has a new `blind` argument.
- Tests: `refreshclass_texgen_the_hot_window_is_hashed` (:223, through `judge_turn`: cold turn Skip, hot turn Read, off-turn Read); `refreshclass_texgen_a_blind_writer_vetoes_the_skip_for_good` (:315: moved change does not stick, still change sticks, 20 turns all Read); the decision table has the blind row; the site pin checks `Asking { start, size, turn, hot, exact,` and `found_blind(&mut last.texgen)` are in texture.rs.
- Must-fail: `asking.turn` instead of `turn && !hot` -> `the_hot_window_is_hashed` FAILED; `seen.blind` -> `false` -> `a_blind_writer_vetoes_the_skip_for_good` FAILED.
- Rule kept: TX.md:137 and CP-A25 for the writers the hot window exists for. NOT done: whether such writers still bypass the guard with VICTORY_VIEW_GUARD on is still UNPROVEN (U_Lim); the fix makes `1` as safe as the old hash there regardless.

### P1-4 off->on toggle (4f44c504d)
- Fix: `texgen::floor()` (texgen.rs:155) raises `FLOOR` above the clock under the map lock; `Live::set` calls it BEFORE storing the new value when texture_gen goes from off (0) to non-zero (perf.rs:89); `since` returns true for any `seen < FLOOR` (texgen.rs, first lines of `since`). Not triggered by on->on changes (`check` <-> `1`).
- Test: `refreshclass_texgen_the_toggle_floor` (:289) through the real `Live::set` and `judge_turn`: Skip while on; set 0, bump (dropped), set 1 -> `since(.., seen_from_before)` true and the first turn Read, then Skip; `check` -> `1` leaves FLOOR unchanged.
- Must-fail: floor check removed from `since` -> FAILED (`the number from before the off vouches for nothing`).
- Rule kept: CP-A25 (writes while off must not be forgotten). Cost: one extra read of the first turn of every guarded texture after each off->on.

### P1-3 overlapped ReadFile (d6caa19a7)
- Fix: `texgen::distrust(at, len, overlapped)` (texgen.rs:217) is filled at `ERROR_IO_PENDING` by `files.rs:712` (`victory_gpu::kernel_write_pending`, new export lib.rs:192). `exposed()` returns true while a pending entry overlaps (so the skip decision, which calls `exposed`, never skips). The entry is cleared ONLY by `poll()` (texgen.rs:266), run at the start of `judge_turn` for the asking's range BEFORE the number is sampled: it reads `OVERLAPPED.Internal` (ReadProcessMemory, no fault possible) and, once it is not STATUS_PENDING (0x103), bumps the range (FILE) and forgets the entry; or by `undistrust` when the memory is freed/unmapped (`title_memory_freed`, watch.rs:7744; the bump of that change tells the new owner's content). An OVERLAPPED that cannot be read is NOT a completion (stays distrusted).
- Counted: the line says `(N of them for a pending read)` after "kept for exposed textures".
- Tests: `refreshclass_texgen_a_pending_read_is_never_passed_over` (:243): Skip before; three Reads while pending; completion written -> Read (bumped), entry forgotten, then Skip; unreadable OVERLAPPED -> Read; freed range -> Skip. `refreshclass_texgen_the_overlapped_read_is_told` (:277) pins the `files.rs` call.
- Must-fail (each a single plant): `exposed` ignores pending -> FAILED; poll forgets the entry without the bump -> FAILED (`completed: its bytes are read`); poll not called from the site -> FAILED.
- Rule: WT A20 (the old code VIOLATED it for overlapped reads; now the late write is never mistaken for "nothing wrote it"). Still open (I_Lim): `ReadFileEx`, `ReadFileScatter`, completion ports, winsock/WinHttp/libHttpClient receives into title buffers are not hooked (no module imports them); only `check` sees those. An overlapped read whose OVERLAPPED is never read again keeps its range exposed for ever (perf loss only).

### P2 positive control (d1bacd49a)
- Switch value `check_plant` (perf.rs choices `["0","check","1","check_plant"]`; launch variable `VICTORY_TEXTURE_GEN=check_plant`, or the menu/port). It is `check` (every hash as before) with the bumps of ONE writer class DROPPED: file and streaming (`writer::FILE`: `kernel_writing` start+done, `title_memory_written`, a polled pending read). Why that class: it is the commonest writer of texture memory in a world scene that the journal does not see (the kernel writes it, our guard cannot fault on that, so the bump is its only signal; streaming and DirectStorage are how texture contents arrive while moving). The other classes (our writes, shader writes put back, remaps) open the blocks in the journal beside their bump, so dropping their bump changes nothing the check counts. CODE reasoning, no run: if the window has no file/streaming write into a guarded texture, the plant says NOT FIRED (below) and the control says nothing.
- The line (watch for it beside `texture generations (texture_gen=check_plant)`): `missed writers: K among N (turns with the generation unchanged; X MB hashed changed while the generation did not)`; zero reads `missed writers: 0 among N (turns with the generation unchanged)`, and `missed writers: 0 among 0 (NOT REACHED: ...)` when nothing was observed: always an integer, the word "none" is gone (test asserts both). Second control: `; hash changed with generation moved: M`, with `(NOT EXERCISED: no hash changed in the window, a zero proves nothing)` when K = M = 0 with turns judged. With the plant: `; plant (drops the bumps of file and streaming): dropped D, CAUGHT` (K > 0), `NOT FIRED (no bump of that class in the window; the control says nothing)` (D = 0), `NOT CAUGHT (the check missed a writer it was told of: this run is VOID)` (D > 0, K = 0). Rule for the run: a `check_plant` run whose line does not say CAUGHT is VOID.
- Tests: `refreshclass_texgen_the_plant_is_caught` (:412) through the real switch, `judge_turn` and the writer entries (`title_memory_written`, `kernel_writing` dropped; `writing` and OURS still bump; CAUGHT / NOT CAUGHT / NOT FIRED texts; plain `check` shows M=1, K=0); `check_counts_missed_writers` parses the integer after `missed writers: ` for the NOT REACHED, zero and K cases (`missed_count`).
- Must-fail: plant drops nothing -> FAILED; plant drops another class (OURS) -> FAILED; the text says `none among` -> `check_counts_missed_writers` FAILED.
- Reachability: the plant is a runtime switch value in the shipping binary (checked: the release exe contains `check_plant`), not `cfg(test)`.

### P2 cost (9a6b6091d)
- `bump` is `#[inline] if on() { bump_kept() }`: with 0 it stops at the first look, before any lock, number or allocation (test `refreshclass_texgen_off_bump_touches_nothing`: CLOCK and map unchanged by every writer class over 64 pages; plant: the `on()` check removed -> that test and `a_bump_and_what_saw_it` FAILED). With the switch on, the per-call `Vec` of the ranges inside is gone (taken off one by one under the lock): no allocation in a bump. The new tail-range test covers the replaced loop.
- Remaining costs (NOT measured; `check` and `1` are still NOT timing arms): (1) with 0: `Live::now()` = one atomic load + a `&str` compare per call site (`owner_wrote` per table entry, `wrote`, `writing`, `copy_mapped`, `landed_beside`, the texture check, `count_hashed`); an A/A vs a hook-free build has not been done. (2) with the switch on: one global `Mutex` + a `BTreeMap` insert per bump, a map that never shrinks; `exposed()` calls `inplace::pages_of` (views lock + `Vec` clone) per 64 KiB block of each judged texture; `poll`/`distrusted` take one more leaf lock only while a pending read exists. (3) `judge_turn` takes `now()` (map lock) plus `since` (second lock) per guarded asking.
- Lock order: `last` (texture) -> `DISTRUST` (leaf, `ReadProcessMemory` inside it, no other lock) ; `poll` drops it before `bump` takes `BUMPED`; `BUMPED` stays a leaf. `Live::set` -> `floor()` takes `BUMPED` only. The `exposed()` -> `inplace::views()` pair from review P2-6 is still not in LOCK_ORDER.md (not done).

## Not done (review P2 items outside the brief)
- P2-2 (`K` is a floor), P2-3 (false positives from the read landing after the asking: `K` is an upper bound there), P2-4 (second bump after the `copy_mapped` fallback), P2-5 (`gen_seen` consumed by the partial-read throttle without a read), P2-7 (bump keyed by address, not by physical page: `elsewhere` ranges of `landed_beside`), and the `exposed()` allocation. All are unchanged from the review text; none blocks `check`.

## What a `check_plant` / `check` run must show before `1` is even considered
1. `check_plant`: `plant ... CAUGHT` and `missed writers: K>0`. Anything else: void.
2. `check` over the boot logo video, the loading animation, a streaming section AND the heavy spot: `missed writers: 0 among N` with `hash changed with generation moved: M>0` (M=0 and K=0 = NOT EXERCISED).
3. Then `1`: matched-draw ms/frame vs `0`, and the user's eye on the boot video.
