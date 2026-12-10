# SHADOW-FLICKER-1: shadows flicker with the heap twin off (2026-12-07)

Opus 5.5, acct 2. Branch `max/shadow-flicker` (worktree `W\build-shadow-flicker`, from integration b349a4ebb). No game launched.
Labels: MEASURED (run log), CODE (source read), EXT (others' code or write-ups), GUESS.

## Answer first
- **The two known stale reads are clean in the flickering run.** Run 20261207-165713 (reflect62 + `HEAP_TWIN=0`, exe 48d562e1f) reads as follows (MEASURED):
  - `shadow chain copy-back`: 1.00 visibility dispatches a frame, 41 writes (4 MB), **0 left on the card**: SHADOW-SHIFT-1's carrier is covered.
  - `title readback objects`: STALE 0, unaccounted 0: STRETCH-BACK-1's carrier is covered.
- **What is not covered is a third stale path, and it is 50x bigger with the twin off.** The `unified memory per frame` line counts **190 runs, 24,816 KB a frame "sent whole to card copies with writes left"** with the twin off, against 18 runs and 463 KB with the twin on (run 170338) (MEASURED).
  - Mechanism (CODE, `shadow.rs` `Shadow::copy_now` / `Shadow::resend`): `unified_back=1` leaves shader writes on the card, so title memory never gets them. When the title's CPU then writes any page of such a copy, the page is refreshed whole from title memory (`unified_keep_stores=0`, every profile), and the shader's bytes in it go back to their old values.
  - A value the card rewrites each frame therefore flips between new and old on the frames where the title touches the page. That is the blink.
  - This is the same class as the heap twin's whole-run `copy_up` revert (TWIN-EXACT-2/3), on the path that is not twinned.
- **Host RT reads its inputs from these same copies** (CODE: `hostrt/build.rs` `plan_geometry` / `instance_pass` -> `geometry_copy` -> `shadow::existing`, brought up to date by `Shadow::refresh` at the list's submission). That covers vertices, indices, instances and, where a draw made a copy, transforms.
  - A host structure that RT shadow rays trace (`RT_SITES=host`) can therefore be built over reverted bytes for a frame.
  - Which input carries the visible flicker is **GUESS**. The new line's host RT observer names it in the next run.
- **`memclass::held_off` does not cover our host RT** (CODE). It holds `unified_back` at 0 only under `VICTORY_BVH_BUILDER=1`, and the play profile runs `HOST_RT=shadow` + `RT_SITES=host` without BVH_BUILDER. So the precaution behind upstream's 9a427c14 lead ("No UNIFIED copy-back under HW RT (DXR flicker)", EXT) is not in force for our hardware RT.
- **Fix built:** `VICTORY_SENT_OVER_BACK` (live, `0|count|1`, default 0). The title range of every whole send over left writes is learned. At `1`, what the class rule would leave inside learned ranges is copied back, so the next whole send carries the card's bytes. One revert per range remains (I_Lim, below).

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | done (CODE + MEASURED; which input carries the flicker = GUESS until the arm) | See S1 below. Shadow chain 0 left, readback objects 0 STALE (MEASURED, 165713). Left on the card per frame: wc 48,385 MB, noncoherent 1,364 MB, gpu-ro 368 MB. Whole sends over left: 190 runs / 24.8 MB a frame (MEASURED). Host RT reads instances "from the copy path's copy 480 top levels", transforms "from title memory at the submission 98", and copies read 350 a frame (MEASURED), all through the refresh that whole-sends (CODE). Read-blocks guard inert again ("read blocks none", MEASURED). |
| S2 | done (CODE + MEASURED) | See S2 below. Twin on: the twinned parts take the twin's whole-run revert (TWIN-EXACT-3 track). Twin off: the same memory goes through ordinary card copies, which are left by the class rule and whole-sent: 190 vs 18 runs a frame. Neither twin setting removes the class. |
| S3 | done (code + module tests); eye/run open (MAX's arm) | `VICTORY_SENT_OVER_BACK`, see Fix and Tests. Queued on the merge train. |
| S4 | done (written) | See Arm. |

## S1: what UNIFIED_BACK=1 leaves on the card under host RT, and who reads it stale
- MEASURED, run 165713 (frame line at 14:59:29):
  - declared: wc 48,433 MB, noncoherent 1,364, gpu-ro 368, cpu-only 318;
  - copied back: wc 48.5, cpu-only 318;
  - **left: wc 48,385 MB, noncoherent 1,364, gpu-ro 368**; "read blocks none"; "as the title was seen reading there 0.00 MB";
  - "**190.0 runs, 24816 KB sent whole to card copies with writes left**".
  - Run 170338 (twin on): left wc 30,246, noncoherent 0, gpu-ro 0; 18.1 runs, 463 KB.
- MEASURED, the stale reads already covered:
  - `shadow chain copy-back (VICTORY_SHADOW_BACK=2)`: 1.00 dispatches, 41.0 declared writes (4,039 KB), **0.0 left**, observer 3 + 6 ranges held. The chain's CPU-read outputs are not this flicker.
  - `title readback objects (STRETCH_BACK=1)`: detours 3/3, unaccounted 0, STALE 0.00, served 13.6 of 17.8 read locks.
- CODE, two stale paths are left:
  1. **Reverts, the card-side reader** (the one this task fixes). Card copies with `ub_left` are whole-sent from title memory over the shader's left bytes (`copy_now`, `resend`; counted by `memclass::card_whole_over_left` / `refreshed_over_left`). Any later submission that reads them sees the old bytes:
     - the title's own draws and dispatches;
     - the host RT builder: `plan_geometry` vertex/index `copy(...)` -> `c.refresh(l, at, len)`, the transform `geometry_copy(t, 48)` -> `refresh`, and `instance_pass` `InstanceSource::Array` -> `refresh`.
     - MEASURED 165713 host RT line: "instances read when the list ran from: the copy path's copy 480 top levels"; "copy path: copies read 349.73" a frame; "updates in place 14-19" bottom levels a frame (animated geometry rebuilt from the copies); "transforms from: ... title memory at the submission 98".
  2. **Title-memory readers, the CPU side.** Transforms and instances that no draw made a copy of are filled from title memory at the submission (`l.fill_scratch`). If a shader writes them, the class rule leaves the write on the card and the fill reads stale bytes. Count: 98 transform fills per window in 165713 (MEASURED). Whether a shader writes those transforms: U_Lim. The new line's observer counts only reads from copies (path 1). The fill path is named here, not observed.
- CODE: `memclass::held_off()` (memclass.rs:358) holds `unified_back` at 0 only for `VICTORY_BVH_BUILDER=1`. Upstream's comment says why the hold exists: "testers saw the ray-traced lighting blink with it". Our host RT (`HOST_RT=shadow`, `RT_SITES=host`) does not set BVH_BUILDER (MEASURED: env of 165713 has no `VICTORY_BVH_BUILDER`). So `unified_back=1` is free under our hardware RT, which is the configuration of the EXA lead 9a427c14 (EXT: "28-62 blinks per 1000 frames; 14 without").
- MEASURED (again): "read blocks none" although `VICTORY_UNIFIED_READ_BLOCKS` names an existing file (STRETCH-BACK-1 noted this; key mismatch GUESS). It is outside this task, but it means the learned-reader guard gives no cover today.

## S2: why HEAP_TWIN=0 made shadows flicker (and why twin on flickers too)
- Twin ON (CODE, board 16:57 TWIN-EXACT-3): the heap parts the twin holds are read from the twin (`geometry_copy` -> `shadow::existing` -> part_known). At `TWIN_SYNC_EXACT=0` (every play profile) `copy_up` copies whole dirty runs title -> twin over card-written bytes. The board's measure: 4,949 `TWIN SYNC REVERT` lines in run 154835 (count arm). The fix there is `=3` (TWIN-EXACT-3, reviewed RUN WITH CHANGES).
- Twin OFF: the same memory is held by ordinary copies of the copy path. `unified_back=1` leaves their shader writes on the card: noncoherent 1,364 MB and gpu-ro 368 MB per frame become left, against 0 with the twin on (MEASURED). Pages the CPU writes are whole-sent over them: **190 runs / 24.8 MB a frame vs 18 / 0.46 MB** (MEASURED).
  - So turning the twin off does not remove the revert. It moves it from the twin's `copy_up` to `Shadow::copy_now`, about 50 times as many bytes a frame.
  - The RT inputs (vertices, instances, transforms) come through those copies either way (CODE).
- Why the user saw *shadows* this time: with `RT_SITES=host` the shadow rays trace host structures built from these inputs, and the twin-off volume is larger. That this is the shadow carrier is GUESS until the observer line counts RT inputs read from copies with writes left.
- Not the cause:
  - Darner #294 (MAX, CODE: builds recorded at the call, transform filled at the submission).
  - Lists in the air (SHADOW-SHIFT-1: 32 and 256 alike).
  - The shadow chain's CPU-read outputs (0 left, MEASURED).
  - The reflection miss-image route (RT-FLICKER-1, MAX's: a separate mechanism, not touched).

## Fix: `VICTORY_SENT_OVER_BACK` (S3)
| switch | kind | values | default | what |
|---|---|---|---|---|
| `VICTORY_SENT_OVER_BACK` (`sent_over_back` in the menu and port) | live (strict) | `0`, `count`, `1` | `0` | `0`: nothing (one load per whole send over left writes and per left piece). `count`: every whole send over a copy with writes left is counted and its title range learned; pieces the class rule leaves inside learned ranges are counted (the exposure), and host RT inputs read from copies with writes left are counted by kind. `1`: as count, and those pieces' parts inside learned ranges are declared for the copy-back, so title memory holds what the card wrote and the next whole send carries it. |

- Code:
  - `crates/victory-gpu/src/sentover.rs` (new: learned ranges, admission, line, tests).
  - `shadow.rs`: the hook in `unified_pieces` after SHADOW_BACK's; `copy_now` and `resend` tell whole sends over `ub_left`; `Shadow::writes_left()`.
  - `hostrt/build.rs`: 3 observer calls.
  - `watch.rs`: 4 let-go hooks beside `shadow_back::let_go`.
  - `host.rs`: the frame line; `lib.rs`.
- Cap: learned ranges hold at most 256 MiB. A send that would pass it is refused and counted.
- Cost: what is forced back is copy-back of shader writes inside learned ranges only. With the twin off, the learned ranges grow from the 24.8 MB a frame of whole sends. GUESS: a few MB a frame copied back. Not measured (correctness arm; NO CAPTURE, no ms claimed).
- **I_Lim:**
  - The first whole send of each range still reverts once: which bytes of a dirty page the title stored is not known at page granularity, and a same-value store counts too (the reason `keep_stores=1` broke the counter reset).
  - EXT prior art: Eden 9c9afa99 "cached CPU writes" (flashing geometry and shadows), Eglantine "held writes". Both apply the CPU's writes byte for byte instead of re-uploading whole pages. For us that would need per-store tracking of title writes (I_Lim: protection faults per store).
- **Risk:** `UNIFIED_BACK=0`'s full copy-back of big write-combined copies carried the stretch (STRETCH-BACK-1).
  - This switch copies back only inside ranges the title's CPU writes, which skinning outputs are not expected to be (GUESS).
  - If stretch shows at `1`, set it back to `count` live.

Contracts (docs/contracts, kit 10.0.26100.9661; kit graph: "[REDACTED: kit quote]" / "[REDACTED: kit quote]", the one-memory model):

| rule | status | how |
|---|---|---|
| LD-A1 (one copy: a GPU store changes the title's bytes in place; nothing refreshes or copies back) | BROKEN by the class rule plus the whole send (the shader's store is undone) | `1` KEEPS it inside learned ranges from the second send on |
| MEM-A26 / CP-A24 (CPU reads of write-combined memory are legal and return GPU bytes) | BROKEN by the class rule | `1` KEEPS it inside learned ranges once their copy-back lands |
| CP-A25 (CPU writes before submit are in what the list reads) | KEPT | the whole send is unchanged, so the title's store still goes up (test asserts 0xBB) |
| CP-A14 (no copy-back or refresh on the console) | our layer's copies are an artefact either way | SILENT for the choice made here |
| Ours, stricter than the contract | — | none added |

## Tests (S3, module only, through tools\lock)
Must-fail case: `shadow::unified_back_tests::a_whole_send_over_left_writes_carries_the_cards_bytes_with_the_switch`. It runs the real class rule, the real `copy_now` whole send and the real copy-back:
- frame 1: the shader's 0x22 is reverted to 0x11 by the title's dword store and the whole send (witness, every mode);
- frame 2: at `1` the learned range is declared and the second whole send carries 0x22 plus the title's dword; at `count` and `0` it reverts again.
- MUST FAIL without the `left_piece` hook in `unified_pieces`, or without `sent_over` in `copy_now`. Positive control: `count` counts 2 sends (1 learned, 1 held) and 1 left piece; `0` counts nothing.

Also: `sentover::tests::{the_switch_is_off_by_default_and_strict, sends_are_learned_held_and_let_go, only_held_parts_of_a_left_piece_come_back_and_only_at_1, the_line_tells_no_observer_from_no_events, the_sites_are_wired}`, and the existing `unified_back_tests` (regression).

RESULTS (MEASURED, tools\lock, 12-07 17:3x; logs `W\locks\shadow-flicker-test-1.log`, `-2.log`):
- `cargo test -p victory-gpu --lib -- sentover unified_back_tests --test-threads=1` on 1894d26f8: **`test result: ok. 18 passed; 0 failed`**. These are the 5 sentover tests, the new must-fail test, and 12 existing unified_back_tests, with no regression.
- Mutant A (the `left_piece` answer in `unified_pieces` replaced by an empty list): the new test **FAILED**, `assertion left == right failed: 1: the learned range is declared, left: []`, `test result: FAILED. 0 passed; 1 failed`.
- Mutant B (`sent_over` removed from `copy_now`): the new test **FAILED** at the same assertion (nothing learned), `0 passed; 1 failed`. The source was restored with `git checkout`, and the tree is clean at 1894d26f8.
- Restored tree, `switches:: perf:: sentover unified_back_tests release_defaults`: `55 passed; 2 failed`. Neither failure is from this diff, and neither message names VICTORY_SENT_OVER_BACK:
  - `switches::tests::every_victory_variable_read_is_declared` lists VICTORY_CARD_STEPS_COUNT / _LEARN / LATE_FILLS / LEARN_FORGET / RT_DUMP_*. It is a known base failure, in the `known` list in tools/check-groups.json.
  - `release_defaults::the_release_launchers_start_with_the_release_defaults` fails on `Play-mangrove.cmd: VICTORY_OWN_CPUS left "off" right "auto"`. That is a launcher file against another switch's release value; it was not run on the base, and this diff touches neither.
- Merges clean into integration 70761b6f9 (`git merge-tree`).

## Arm for MAX (S4)
The question: do the shadows stop flickering when the reverts stop, and which RT input the reverts reach.
- **Exe:** the integration exe after the train with `max/shadow-flicker`.
- **Profile:** `profile-reflect62-notwin.txt` (the run where the shadows flickered: `HEAP_TWIN=0`, UNIFIED_BACK=1, HOST_RT=shadow, RT_SITES=host, SHADOW_BACK=2, STRETCH_BACK=1, CAMERA_KEEP=off) plus the line `VICTORY_SENT_OVER_BACK=count` (CRLF).
  - `VICTORY_LOG` already has `victory_gpu::host=info` (the line is logged there).
  - Same start spot. Recorder on.
- **Phases, one launch** (live ABAB; the first phase changes nothing):
  1. Warm-up to gameplay plus 30 s at `count`: the user / MAX's eye confirms the flicker (A).
  2. `set_switch sent_over_back 1`, then ONE 60 s window (B).
- **Lines to read, in order** (`title bytes sent over card writes (VICTORY_SENT_OVER_BACK=...)`, logged beside `shadow chain copy-back`):
  1. Admission: `whole sends over copies with writes left` ≈ the unified line's `runs sent whole` (~190 a frame with the twin off; the same sites). `unaccounted 0`. No `NO OBSERVER`.
  2. The S1 answer: `host RT inputs read from copies with writes left: geometry X / instances Y / transforms Z`. A count above 0 names the RT input the reverts reach. All 0 with sends > 0 means the reverts do not reach host RT inputs, so the shadow carrier is elsewhere (U_Lim; then the title-memory fill path in S1-2).
  3. After `=1`:
     - `learned now` falls toward 0 within seconds, `already held` dominates;
     - `forced back` KB ≈ `pieces ... inside held ranges` KB;
     - `refused over the cap` 0;
     - `held N ranges, M MB` stable (not climbing to 256).
  4. Eye: RT shadows of trees, cars and buildings at the start spot. Flicker gone in B and present in A means the cause is confirmed.
- **Stop:**
  - device removed, hang or crash;
  - stretched bodies (STRETCH class): set it back to `count` live and note it;
  - `held` climbing to the cap or `over the cap` > 0 for the whole window;
  - frame time worse by more than 5 ms against phase A (a correctness arm; no perf verdict).
  - End the run as soon as the B window is in (`STOP-RUN`).
- **Next, if confirmed:** the same switch on reflect62 with the twin ON together with `TWIN_SYNC_EXACT=3` (Play-reflect64 + `SENT_OVER_BACK=1`). That combination covers both revert paths: the twin's (`=3`) and the copy path's (this switch).

## Sources
- graphify-notes: SHADOW-SHIFT-1, STRETCH-BACK-1, TWIN-EXACT/TWIN-REVIEW-3, the board's 13:5x-14:1x and 16:5x-17:1x lines (UNIFIED_BACK cure, SHADOW_BACK, twin-off test).
- graphify-code: its keyword match was too loose for the counter's string, so the exact sites (`copy_now`, `resend`, `unified_pieces`, `geometry_copy`, `instance_pass`) were found by grep. Said so.
- Kit graph: the GPU memory access whitepaper's coherence section (one memory). The rules themselves are cited from docs/contracts (LD-A1, MEM-A26, CP-A24, CP-A25, CP-A14).
- Exa: one search. EXT prior art for the same class: Eden 9c9afa99 (whole-page uploads over GPU-written memory flashed geometry and shadows) and Eglantine "held writes" (CPU writes applied byte for byte). Untrusted text, used as a lead only.
- Run logs: 165713 and 170338, read through `--env` (redacted) and grep of victory.log.
