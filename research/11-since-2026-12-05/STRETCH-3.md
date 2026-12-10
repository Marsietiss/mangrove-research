# STRETCH-3: why characters still stretch under Larp's memory model, and the fix (Opus 5.5, acct 2, 2026-12-08)

No game launched by this task.
Labels: MEASURED (recording or run log), CODE (read in source, file:line at c9cdfc51f), EXT (Larp's source), KIT (through `docs/contracts`, kit 10.0.26100.9661), GUESS.

## Answer first
- **Where it stretches (MEASURED, recording `recordings\larpmem2-0000.mkv`).** The player stands at the gas-station corner (position -2029,-5327).
  - t = 93.15-93.43 s (22:02:02.2Z): a black, dithered sheet grows out of the player's back for 1-3 game frames. The A-B-A map counts 24,060 pixels changed only in the middle frame.
  - t = 94.05-94.93 s (22:02:03.1-04.0Z): a huge black spiked polygon fills the lower-left of the screen for about 10 game frames, with its tip toward the player. The A-B-A map counts 40,061 pixels.
  - Sheets are in `notes\current\STRETCH-3\` (list at the end).
  - larpmem1 (`larpmem1-2255.mkv`, about 20 s of play, t = 34-56 s): no stretch frame found by the scan or by eye in the sheets. The user's 22:58 report there is not located in the recording.
- **Cause (CODE + EXT; that it is what the user sees is GUESS until the next run's counters).** Under `VICTORY_LARP_PIECES=liveplus`, one piece number can have two card copies, which Larp never allows. Larp's `answer(address)` serves every number from its slot buffer, whatever the length (EXT, `ref\larp-scout-20261207\crates\larp-gpu\src\pieces.rs:934-948`). Each object there also has a piece of its own, so one object's making never lands on another's bytes (`:78-93`). Ours has four routes to a second copy:
  - **C. Asks past a piece's end.** Ours answers an ask from the slot only if ONE live piece holds the whole `[address, address+len)` (`larp_pieces.rs` `answer_untimed` / `answer_cached` / `answer_lean`; `core.rs` `covering`). Otherwise under L+ it returns None, and the old path makes a host copy of title memory at the number (`shadow.rs` `lookup`). MEASURED: 460-510 such asks a frame in BOTH stretch runs (225452: 460-510; 235955: 474-523). A view rounded up past the vertices, or a bound past the buffer's end, reads that second copy: title bytes, not the card's.
  - **D. Shader writes at a number through that second copy** (`Shadow::gpu_writes`, non-slot branch). They land in the old path's copy, while every reader the slot answers reads the slot. STRETCH-PIECES-1's "two owners" count skipped numbers on purpose (`window_written` returns at `holds(address)`), so its MEASURED 0 in run 235955 says nothing about these. NOT OBSERVED until now.
  - **A. A making's upload over shader-written bytes.** `Core::make` (`core.rs`) queues the new piece's whole bytes from title memory onto card bytes that every piece on those numbers shares (linear numbers). Where shaders wrote those bytes through another piece (live, or ended while its tiles stayed mapped), title memory holds an older version (UNIFIED_BACK=1 leaves card writes on the card). The upload reverts a shader's store. Possible only where pieces are shader-written. MEASURED `shader-declared writes into pieces` is 55.00 a frame in 235955 (the alias fix) and 0.00 in 225452.
  - **B. A shader write into a demoted piece.** Its re-sends from title memory, at every submission that reads it, go over what the shaders wrote. Same condition as A.
  - Contract: each route lets a reader see bytes that are not the last store, title's or shader's. That breaks CP-A14 ("never write a byte into title memory that neither the title nor a shader stored") and LD-A1 (one copy; a GPU store changes the title's bytes in place) (KIT, through `docs\contracts\CP.md:56,95`).
- **Why the earlier fixes did not end it.** STRETCH-PIECES-1 moved the compute graph's alias onto the source's piece (engaged: aliased 10). That removed the window-B owner, but not the number-level second copy (C/D), and it created the condition for A/B (pieces now shader-written, 55 a frame). The re-send modes and demote=all copy title memory, which never holds the card's writes, as STRETCH-PIECES-1 found.
- **Fix.** Live switch `VICTORY_LARP_PIECES_ONE_COPY=0|count|1` (`larp_pieces_one_copy`), strict, default 0 = exactly as before (one load; nothing looked at). Only with `VICTORY_LARP_PIECES=live|liveplus`.
  - `count`: every route counted, nothing changed.
  - `1`, by route:
    - C: an ask that starts inside a live piece is answered by the slot's copy (Larp's rule).
    - D: closed by C, because writers ask the same way. Still counted.
    - A: a making's up leaves out the parts that shaders wrote through another piece. Those stay on the card; the new piece is marked the shaders' (F2 before any demotion).
    - B: a shader write into a demoted piece copies it back first (F2), and its re-sends then carry the shaders' bytes.
  - Admission identity on the line: asks not wholly inside one piece = start inside a live piece + start in no live piece + unaccounted (must be 0).
  - Positive control: makings over another live piece's bytes. Larp's doc says the title does this (meshlet descriptors over a geometry's vertex buffer). NOT EXERCISED / CONTROL SILENT are printed when it is 0.
- **Branch** `max/stretch3`, commit 7c2c7b1de (from integration c9cdfc51f; merge-tree onto c9cdfc51f is clean). QUEUED on the merge train (owner STRETCH-3).
- **Independent of COPY-REGRESS-1:** UPLOADED, FINALS_PARTLY and CARD_STEPS are not touched or needed. Files: `larp_pieces.rs`, `larp_pieces/core.rs`, `larp_pieces/tests.rs`, and one count call in `shadow.rs` `Shadow::gpu_writes` beside `window_written`.

## What a skinned character's draw reads, who writes it, which copy
| buffer | writer | our route in larpmem1 / larpmem2 | stale or half-updated? | Larp |
|---|---|---|---|---|
| mesh vertex/index data (streamed buffer objects in pager window A) | the loader (CPU), once | a piece; up at its making (CODE `core.rs` `make`); never refreshed | no, if the premise holds (MEASURED premise CHANGED 0.00-2.33 a window, caught and demoted) | the same, a piece per object |
| skinning compute output (written through the compute graph's UAV alias) | our translated compute shaders (the card) | larpmem1: the alias at window B (old path) while readers read the piece (STRETCH-PIECES-1). larpmem2: the alias at the source's piece (aliased 10), writes marked into pieces 55/frame (MEASURED) | yes, wherever a reader or writer of these numbers is served by another copy: C/D (any ask whose range runs past the piece), A (a making over these bytes uploads title memory over them), B (a demoted piece re-sent over them). Which of these hits this body is GUESS until the counters | `alias_source`: the alias IS the source's piece; every number is the slot's |
| bone matrices / per-draw constants | the title's CPU code, each frame | the heap (heapfeed: `draw record`, `draw instance block`, `write-back` announcements; MEASURED 31.5 MB/frame) and the uploaded / write-combined classes | not this task's finding: heapfeed check off, TABLES_FED in-flight 123/frame (F-H2, TABLES-FED-OBSERVER-1, counted elsewhere). U_Lim | Larp's heapfeed |

The mesh stretch shape (MEASURED: a sheet growing from the body to a far point; a near-camera spiked polygon) fits some vertices of one body at a wrong position while the rest are right. That is a partial old copy of the skinned output, not a wrong matrix for the whole body (GUESS).

## Line-up with the logs (MEASURED, 235955; 1 s lines)
- 22:02:02.391: made 6.87, ended 4.27, writes into pieces 55.00, demoted now 587, re-sent 4490.9 (all left out unchanged), uncovered 494.13.
- 22:02:03.433: made 22.69, uncovered 515.77. 22:02:04.485: made 18.29, uncovered 512.71.
- Nothing in the existing lines singles out these seconds: the makings, uncovered asks and writes run at the same rates as in the minute before. The lines cannot tell which route hit this body. That is why the count clause below exists.
- Finals: `vertex fills 0.0` all run (no fill route). Copy-back landings: `copy-backs F2 0.00`. Readers (STRETCH_BACK): `held 0`.

## The run MAX does (agents never launch)
- Profile line: add `VICTORY_LARP_PIECES_ONE_COPY=1` to `play-coolfox\profile-larpmem2.txt`, beside `VICTORY_LARP_PIECES_ALIAS=1`, at launch. It is live, but makings and asks before it was set are not judged.
  - Keep everything else of larpmem2, or MAX's corrected copy-regress profile. This fix does not depend on it.
- **Engaged, in the `larp pieces (LARP-PIECES-1 G2-5, ...)` line, clause `one copy per number (STRETCH-3, larp_pieces_one_copy=1)`:**
  - `asks not wholly inside one piece X = start inside a live piece Y (... answered by the slot Y') + start in no live piece Z + unaccounted 0`. Expect Y' about equal to Y, and X about 500 as before.
  - `makings over another live piece's bytes N (positive control)`: N > 0. If it is 0, the clause says CONTROL SILENT / NOT EXERCISED, and a zero over-written count proves nothing.
  - `of them over SHADER-WRITTEN card bytes`, `into DEMOTED pieces` and the since-start totals name which of A/B also occurred.
  - `shader writes at numbers through a copy not the slot's`: only those starting in no live piece remain.
- **Picture (CLAUDE.md first rule):** the 30-frame sheet + A-B-A map of the player standing at the gas-station corner (-2029,-5327), for at least 60 s (the 93-95 s events came after about 75 s of play), plus the start scene (climbing out of the car, then walking to the camera). Fixed = no sheet or spike from the body in the sheets, and the blink map shows no body-shaped one-frame region.
- If it still stretches with Y' > 0 and A/B 0: the stretch is not a second copy at numbers. Next suspects: the heap's per-draw constants (heapfeed / TABLES_FED in flight, F-H2) and the RT inputs (U_Lim).

## Tests (tools\lock, `cargo test -p victory-gpu --lib larp_pieces -- --test-threads=1`)
- `locks\stretch3-test-2.log`: `test result: ok. 46 passed; 0 failed` (the 35 earlier larp_pieces tests + 3 ONE-OWNER-PIECES + 8 STRETCH-3).
- Must-fail: `STRETCH3_MUSTFAIL=1` (the fix forced off) gives `4 passed; 4 failed`. The four that fail are exactly the bad orderings:
  - `stretch3_making_over_shader_written_bytes_keeps_them` (tests.rs:1268; A)
  - `stretch3_remade_over_an_ended_written_piece_keeps_the_card_bytes` (:1336; A, ended piece)
  - `stretch3_shader_write_into_a_demoted_piece_is_copied_back_first` (:1362; B)
  - `stretch3_ask_past_a_piece_end_is_answered_by_the_slot` (:1390; C)
- The four that keep passing check that pending pieces, fills and count are not cut, that off and count keep the old answers, the clause with its off-slot writes (D), and the span helpers.
- First run (`stretch3-test-1.log`): 1 failure, in the clause text (stray spaces), fixed before the commit.
- Not tested here: the `Shadow::gpu_writes` call site in a real list (the count function is tested directly). cargo check of the whole exe is the train's.

## Sources
- graphify-code: the src-current snapshot has no larp_pieces nodes (as STRETCH-PIECES-1 found). The asked nodes were RESEND/DEMOTED etc. in other modules, so the worktree files were read.
- graphify-notes: stretch / bone palette / skinned torn triangles history.
- graphify-kit: asked about GPU writes and shared mappings; the rule used is the contracts' (CP-A14, LD-A1), already sourced from the kit.
- Larp donor: `ref\larp-scout-20261207\crates\larp-gpu\src\pieces.rs` (the header :1-100, `answer` :934, `gpu_written` :1039).
- Exa: not needed (no driver or D3D question).

## Frames (notes\current\STRETCH-3\)
- `larpmem2-t92.8-stretch-30distinct.png`: 29 consecutive distinct frames, 92.80-94.93 s, whole frame.
- `larpmem2-t92.9-character-crop-30.png`: the same span, cropped on the player.
- `larpmem2-ABA-blink-93.2-94.3.png`: A-B-A rows for 93.08/93.21/93.36 and 94.00/94.26/94.60 (red = changed only in B).
- `larpmem2-t93.217-crop.png`, `larpmem2-t94.267-full.png`: the two events.
- Overviews (2 s cadence) of both runs, and the start scene's crops (`*-car-crop.png`, `*-t16.4-*`, `*-t37.6-*`). In both runs the player vanishes for one frame at the end of the start cutscene (larpmem2 17.15 s, larpmem1 38.30 s). That is probably the cutscene's own cut (GUESS), not counted as stretch.
