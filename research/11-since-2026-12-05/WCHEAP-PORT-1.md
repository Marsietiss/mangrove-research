# WCHEAP-PORT-1: Larp's wcheap (taken buffers) and declared copy-back, ported (Opus 5.5, 2026-12-07, no game)

Branch `max/wcheap` (worktree W\build-wcheap, from integration a68d878b3). Larp code GPL-3.0-or-later, credited in the commits and in the file headers (Larp a8d0dee, `ref\larp-scout-20261207`).

## 1. Scope table

| id | status | evidence / what is left |
|---|---|---|
| S1 | done | Commits 9585f7a22 and ba9312066 (with the live switch from 0ff0fdbbc); max/wcheap is on the merge train at ba9312066. Larp's wcheap rule, its nine hook sites and its final check (counted VIOLATIONS, planted positive control) are in place behind `wcheap` / `VICTORY_WCHEAP=0\|check\|1`. Tests pass (sec. 5). Not run in the game: MAX's arm (S3). |
| S2 | done | Commits 0ff0fdbbc and ba9312066, on the train. Larp's declared copy-back is behind `copyback_declared` / `VICTORY_COPYBACK_DECLARED=0\|check\|1`. With `1`, only declared writes inside the title's readback objects land, plus bytes another host copy holds. The check mode counts what `1` would leave and which of those bytes the old landing actually changed. Tests pass (sec. 5). Not run in the game: MAX's arm (S3). |
| S3 | done | `tools-ab\exp-arm-wcheap1.json`: one launch, phase check (60 s) then 1 (60 s), recorder on, exe/commit/sha TBD-by-MAX. Identity patterns cover my two switches only. Answer lines are in the arm's notes and in sec. 4. |

## 2. What we had vs Larp (file:line both sides)

| Larp (a8d0dee) | ours before | ours now |
|---|---|---|
| `crates/larp-gpu/src/wcheap.rs:215` `registering` (taken rule), `:965` `stale_takes`, `:125` `ring_filling`, the `LARP_WCHEAP_FINAL_CHECK` report `:1339` | nothing. `wcnoback.rs` (size/class rule, upstream's) and `gpuowned.rs` (class rule) leave WC writes by class, not by the title's statement. `memclass` `unified_back` leaves them by page class | `crates/victory-gpu/src/wcheap.rs`: `classify` :257, `created` :349, `locked` :427, `unlocking` :457, `released` :501, `split` :581, check `sweep` :759 / `control` :832, `line` :879 |
| `crates/larp-game/src/hooks.rs:1531` `WcHeapWrites` table (b99f876b) | `victory-hle/src/readers_hook.rs` already placed create / tex_lock / release_parts for STRETCH-BACK-1 | readers_hook dispatches those three sites to both modules; new `victory-hle/src/wcheap_hook.rs` places the six others (unlock, ring_fill, four taken-ring makers). The bytes are checked before each detour. `DETOURS = 9` |
| `crates/larp-gpu/src/copyback/readbacks.rs` (`created` :224, `copies` :362, `land` :489, `locked` :553, `closing` :600) + `hooks.rs:1698` `CopyBack` | `readers.rs` (STRETCH-BACK-1) already holds Larp's readback-object table and rule, the read-lock classes (served / in air / stale / quiet), forced declaration and waits. VICTORY_COPYBACK_COUNT / VICTORY_COPYBACK_SPLIT / VICTORY_TAKEN / readback_hooks.rs: NOT in this tree (CODE: no match in the integration crates; they lived on older branches) | `crates/victory-gpu/src/declback.rs` builds on readers' table (`readers::table_on`, `objects_in`, `object_count`, `placed`). The seam is `shadow.rs` `declare_gpu_writes` :7249 → `declback_declare` :7299; the landing observer is in `host.rs` (relay merge :8322, `hand_back` :10157 / :10193, card copies :8201 / :10170); the line is at :19316 |

Where ours differs from Larp (CODE):
- Larp copies a readback object's declared ranges into per-object read-back buffers behind the submission and writes them at the title's address. Ours lands the same declared ranges through our existing landing (relay `RelayBack`, `land::piece`): after the flight's fence, before `readers::landed`, as our own write.
- Larp never refreshes those objects. Ours still refreshes a page the CPU writes (the write-watch), which is how Larp's `closing` upload of a CPU write is met. Readers' write-lock wait (STRETCH-BACK=1) is unchanged.
- WC class: Larp checks its heap reservation; ours checks the title's own protection (`memclass::pieces`, class WC).

## 3. Contract (docs/contracts, kit 10.0.26100.9661)
- `check` (both switches): counts only. SILENT, nothing title-visible changes.
- `wcheap=1`: BREAKS LD-A1 (one memory: once the GPU's work is done its stores are what the CPU sees) for the taken bytes. MEM-A26 (a CPU read of GPU-written write-combined memory sees the GPU's bytes) is KEPT only while the title does not read them. That is a TITLE rule (Larp's analysis: the CPU never reads these buffers), not a console rule. Observed only through the title's locks: a read lock on a taken buffer is a VIOLATION. Plain-pointer reads are not observed (U_Lim: no read hook on title memory without guards).
- `copyback_declared=1`: BREAKS LD-A1 for every declared write it leaves outside readback objects. MEM-A26 is kept only if the title reads shader results solely through its readback rings (Larp's title rule). The check-mode count of "changed title memory outside objects" bounds what could be stale. Whether the title reads those bytes is NOT OBSERVED (U_Lim), apart from `VICTORY_UNIFIED_READ_BLOCKS` and the readers' lock classes.
- Ours is stricter than Larp's: bytes another host copy holds keep landing in both switches, since that copy is refreshed from title memory.
- Neither switch may become a default without the user's sign-off and a clean check run plus picture sheet.

## 4. The arm and the answer lines (S3)
`tools-ab\exp-arm-wcheap1.json`, one launch at the shop pose, recorder on. Launch `VICTORY_WCHEAP=check`, `VICTORY_COPYBACK_DECLARED=check`, NOT `VICTORY_PIECES` (pieces shares the creation site and would place 1 of 2). Phases: `wcheap=check, copyback_declared=check` 60 s, then both `1` 60 s (both live; the hooks, the book and the table exist only when the launch value is not 0, and a live `0` means check).

What answers what:
1. `wcheap (VICTORY_WCHEAP=...) per frame: hooks 9 of 9 placed; CREATIONS c = <verdicts> + unaccounted 0 (must be 0)`. Then `taken X MB`, `SHADER WRITES over taken ... left on the card L MB`, `CHECK: hashed h, judged j` (j = 0 means NOT EXERCISED). Then `VIOLATIONS since the start: read locks on taken buffers r, title bytes changed with no event v (both must be 0)` and `positive control fired f of p (the compare is live)` (want f = p > 0).
2. `declared copy-back (...) per frame: readers hooks 3 placed; readback objects held N; declarations ... = inside A + shared B + (not known C) + would be left by 1 / LEFT D, unaccounted 0 (must be 0)`. In phase 1: `landed spans ... outside o (... MB put, k of them changed title memory: what 1 would leave STALE if the title reads it)`. "landing observer NOT EXERCISED" means no verdict.
3. The gain is phase 2 vs phase 1 on two lines: the relay line `was X ms landing in all` / `... ms for fetches of card copies' pieces`, and the frame line's `copying back`. Run 20261207-195354 had a 3.94 ms landing and 1.10 ms of fetch waits (MEASURED, mean of 71 relay lines).
4. The `unified memory per frame` line, copied back cpu-only / wc MB: should fall in phase 2.
5. Picture check, 30-frame sheet + blink map on both phases, before any verdict.

PROFILER: NO CAPTURE for this arm. It is the first run of two check modes, and the relay and frame lines answer the cost question. A Tracy capture of phase 2 follows if the picture holds.

## 5. Tests (through tools\lock, module tests only)
- MEASURED, S1 at 9585f7a22: `cargo test -p victory-gpu --lib -- wcheap finals::`: 19 passed, 0 failed (logs\wcheap-port-1-test1.log). That covers the rule, the admission accounting, the stale-take give-back, the read-lock violation, the check's must-fail case with its positive control firing 4 of 4, the split, off meeting nothing, and the shadow-declaration leave.
- MEASURED, ba9312066:
  - victory-gpu `declback readers wcheap finals:: switches::`: 63 passed, 1 failed (logs\wcheap-port-1-test2.log). The failure is `switches::every_victory_variable_read_is_declared`. It names 14 undeclared reads in learn.rs, rtdump.rs, heap_twin.rs, shader_cache.rs and xlate_fast.rs, all files unchanged from a68d878b3, so it was there before this branch. None of the variables it names is mine.
  - victory-hle `wcheap_hook readers_hook`: 4 passed (test3.log).
  - `cargo check -p victory`: ok (check.log).
- The first run of 0ff0fdbbc found two bugs of mine, both fixed in ba9312066:
  - `readers::placed` had become test-only, which broke the non-test build.
  - The split test's closure judged a "not known" part by its start instead of its end.
- The arm uses the canonical v2 `VICTORY_PROGRAM_REPLACE` list (76 programs, user 20:48), not `all`.

## 6. Finding for MAX and HEAPFEED-PORT-1 (MEASURED + GUESS)
- MEASURED, run 20261207-195354: the copy-back cost is not the readback rings. The `unified memory` line shows declared shader writes copied back per frame: cpu-only 236.41 MB, wc 51.67 MB "as another copy holds them", coherent 0.61 MB.
- The relay thread spends 3.94 ms landing per frame (mean of 71 lines), almost all of it comparing those declared extents against snapshots.
- LEAD-OUTSIDE-1 row A: the cpu-only class is window copies under views of physical pages, not the graphics heap.
- So `copyback_declared=1` is the switch that removes that comparing. It lands only readback objects (the 0.6 MB class) and leaves the 236 MB of extents on the card unless another copy holds them.
- The wc 51.67 MB that another copy holds stays copied back in both switches (our rule; Larp has no second copy). Removing it needs the copies themselves gone: HEAPFEED / pieces, not this task.
- GUESS: phase 2 saves most of the 3.9 ms relay landing; the share depends on how much of the cpu-only extent another copy holds.

## 7. Labels
- CODE: everything in sec. 1-4 about what the code does.
- MEASURED: the sec. 6 numbers (run log), and the test lines in sec. 5.
- GUESS: the sec. 6 gain.
- KIT: sec. 3, named by rule id only.
- Nothing was run in the game.
