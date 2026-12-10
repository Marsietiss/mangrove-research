# SKIP-INTRO-1: skip the title's intro movies (VICTORY_SKIP_BINK, default off)

2026-12-06 ~12:0x PC clock. Sonnet 5.5, routine implementation (a port). No push, no posting, no game run.
Worktree `W\build-skip-intro`, branch `max/skip-intro` (first agent: from `integration` ca38679d9; restart 14:1x (Sonnet 5.5): its WIP committed as 47bbf8a51, `integration` 17700dd9d merged in 2323d8239; one conflict, the module list in `victory-gpu/src/lib.rs`, both sides kept).
Sources used: Darner tree `W\ref\darner\repo` (`crates\darner-hle\src\modules\bink.rs`, `apps\darner\src\run.rs`), notes graph (query, nothing
better than DARNER-VISUAL-1.md line 64 and SCOUT-INTEL), the title's own import table (parsed from `game_scarlett_master.exe`), run logs of
`rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-*`, `logs\max-run-batch3.log`, `tools-ab\ab.py`, `victory-core\src\start\driver.rs`.
Not used: code graph (new module, nothing to explain), kit (the Bink DLL is the title's own middleware, not a console API: SILENT, below),
Exa (nothing from outside needed), CNF's `eaf0d1c` (not read: Darner's was clear enough; the user chose Darner).

## What it is (Darner's, ported)
Darner (`DARNER_SKIP_BINK`, GPL-3.0-or-later, written by C-GDev, fork PR 613 / 75fe122c, idea from XCL PR #1053) binds the title's imports of its own
`Bink2Scarlett.dll` to wrappers. The DLL stays loaded and opens every movie as before. A movie to be skipped is put on its last frame
(`frame_num = last_frame_num = frames`) before its first frame is shown, paused (`BinkPause`, stops its sound), and every player call on it
answers "no wait, nothing to skip, decode done, no advance" without calling the DLL. The title's own end-of-movie check then closes it at once.
`1` = movies that play once (logos, intros); `all` = looping ones too (menu backgrounds stay dark). Only until the world is first shown.

Ours: `VICTORY_SKIP_BINK=1|all` (unset / `0` = off). Files:
- `crates\victory-hle\src\modules\bink.rs` (new): `Interpose` import resolver (same pattern as `bvhbuilder::Interpose`), the ten wrappers
  (Close, Wait, ShouldSkip, DoFrame, DoFrameAsync, DoFrameAsyncMulti, DoFrameAsyncWait, NextFrame, Goto, Pause), the movie-header test, the log.
- `crates\victory-gpu\src\world_seen.rs` (new) + one line in `queue.rs` (present): "the world is shown" = the first present of a frame that ran
  >= 500 host draws (Darner's test; intro / menu frames run 1-16 draws, the opening cutscene 11k, per the harness lines). Only watched when the
  switch is on (armed at bind time); off, a present does one relaxed load.
- `apps\victory\src\run.rs`: the resolver chain gets `bink::Interpose` under `bvhbuilder::Interpose` / `fidelityfx::Interpose`, and `bink::bound()` after binding.
Left out of Darner's: `BinkCopyToBuffer(Rect)` wrappers (this title does not import them: its imports are Close, DoFrame, DoFrameAsyncMulti,
DoFrameAsyncWait, FreeGlobals, GetFrameBuffersInfo, GetKeyFrame, GetPlatformInfo, Goto, NextFrame, OpenWithOptions, Pause, RegisterFrameBuffers,
RequestStopAsyncThreadsMulti, SetMemory, SetOSFileCallbacks, SetSoundSystem, SetVolume, SetWillLoop, ShouldSkip, StartAsyncThread, Wait,
WaitStopAsyncThreadsMulti; parsed from the exe), the frame-generation notes (Streamline), and the `GetProcAddress` wrapping (`kernel.rs title_export`;
the title binds Bink by import table only, so a lookup by name is not met; if a future title looks Bink up by name, those movies are NOT skipped
and no line says so: U_Lim).

## Contract / what the title can observe
SILENT. The CP / GX / LD / MEM / WT / DS / TX contracts do not cover the title's own middleware movies; nothing here touches the console API,
frame pacing, memory or the card. This is a mod / QoL switch, off by default; changing title-visible behaviour (it ends a movie early) is
the point and needs no contract sign-off, but the user's eye should see it once (below).
What the title sees on a skipped movie: the movie structure's `frame_num` / `last_frame_num` read the last frame from the first call on; `BinkWait`,
`BinkShouldSkip`, `BinkDoFrame`, `BinkNextFrame`, `BinkGoto` answer 0, the async decode calls answer 1, `BinkPause` stays paused. `BinkOpenWithOptions`,
frame-buffer registration, sound set-up and the async threads go to the DLL as before.
Risks (each a reason for one eye / run check, none measured):
1. A title state machine that waits for something other than the movie's last frame (e.g. a sound callback, a fixed timer, a "movie started" event)
   would hang or run the movie logic with no frames shown. Darner runs the same title (GTA VI, `Bink2Scarlett.dll`) with this skipper on and shipped it,
   so the movie-end path is known to work there; U_Lim whether our title build / our HLE hits a difference.
2. Undecoded planes: `BinkGetFrameBuffersInfo` is not wrapped (this title renders movies from GPU frame buffers), so a skipped movie's planes hold what
   the buffers held (black or stale), shown for the few frames the title takes to notice the end. A flash of black or garbage is possible; Darner has the
   same shortcut.
3. Movies in play (missions) must keep playing: skipped only before the world is first shown (>= 500 draws). A movie that is met after the opening
   cutscene's first frame is never skipped (Darner's codefloe #211: skipping a mission movie crashed the script). A movie that plays before that
   frame, e.g. a loading-screen movie in a state with < 500 draws, IS skipped.
4. `all` skips menu backgrounds (looping): they stay dark; use `1` (the one to use for measured launches).
5. Saves / first-run flows: the intro movies are before the title's main menu / load; nothing here writes the title's save or settings. Whether the
   title records "intro seen" state differently with the movie skipped is U_Lim (it does not on Darner's reports).
6. A second Bink DLL or another Bink header version: logged and left alone (`not skipped`, reason in the line).

## Log lines (the proof it ran)
- Bind time (once): `VICTORY_SKIP_BINK: 9 of 10 Bink exports go through the movie skipper; ...` (the title imports 9 of the 10 wrapped names; 10 = never).
  Switch off: no line (and no wrapper).
- Per movie, on its first wrapped call: `VICTORY_SKIP_BINK: movie met: skipped (N frames, S s)` or `played (it loops...)` / `played (the world is
  shown...)` / `played (its structure is not the known movie header...)` with width, height, frames, looping, in_world fields.
- At the world: `the world: the first frame of 500 draws or more` (victory_gpu::world_seen) then
  `VICTORY_SKIP_BINK: the world is shown; movies met M, skipped S (F frames = T s of movie), refused R (looping a, in the world b, structure not a movie c); C wrapped calls`.
  Zero says why: `the hook never ran: none of the title's Bink imports was bound` (bound 0), or `no movie was met: 9 Bink exports bound, C wrapped calls made, none on an open movie`.
- Needs `VICTORY_LOG` to let `victory_hle::modules::bink` and `victory_gpu::world_seen` at info (the ab.py run logs carry
  `warn,victory_gpu::host=info,victory_gpu::frame=info,...`: add `victory_hle::modules::bink=info,victory_gpu::world_seen=info`, e.g.
  `make_fast_arm.py --log victory_hle::modules::bink=info,victory_gpu::world_seen=info`).

## Where the ~1.5-2.5 minutes go (MEASURED from logs; the regime split is INFERRED)
23 ab.py runs of 2026-12-06 (`bvh-runs\20261206-*`, victory.log timestamps = UTC; the harness log `max-run-batch3.log` has no timestamps on its
`start_state` lines, so the run folder's victory.log is the clock). Per run: first log line = process start; first frame = "display output:
compositing" frame=1; cutscene detected = first `start state: a cutscene plays: skip asked`; teleport; `start state reached`.
Frames per second from the per-second `present drain ... drains X of N frames` lines (they give the frame count of each interval). Run 110408
(the one the batch3 log lines 23-46 belong to), from process start (09:04:09.9 UTC):

| phase | from -> to | s | what the log shows |
|---|---|---|---|
| process start -> first frame | 09:04:09.9 -> 09:04:12.1 | 2.2 | exe mapped, D3D12 device, swap chain |
| title boot, slow frames | -> 09:04:42.7 | ~30 | 1-5 frames / s (only 750 in the first second, then 157, 36, 7, 5, 1, 1 ...) |
| fast trivial frames | 09:04:42.7 -> 09:05:08 | ~25 | 240-480 frames / s (the F regime below) |
| main load | -> 09:05:36 | ~28 | 17-470 frames / s, varying |
| opening cutscene detected -> start state teleport | 09:05:38.6 -> 09:05:49.7 | 11.1 | cutscene state 1, 11k draws, a skip asked once a second (12 asks) |
| teleport -> reached | 09:05:49.8 -> 09:05:57.2 | 7.4 here (2.2-2.5 typical) | settle |
| total, first log line -> reached | | 107 | (the start-state timer says 19.6 s: it counts from the cutscene) |

All 21 complete runs, medians (`tools/skip_intro_split.py` regime cut: F = >= 250 frames/s for >= 4 s): boot 4.5 s, slow 8.3, F 17.4, load 24.1, cutscene 11.2, settle 2.4,
total 88.9 s (range 59-153). Cutscene detected at +77 s median (range +46 .. +117). Process start to reached: 60-110 s typically; the user's
"1.5-2.5 minutes" includes the launcher, the harness's control-port wait and the start-state timer on top.
Frame-rate regimes before the cutscene (`tools/skip_intro_segments.py`, per run S = < 30 fps, M = 30-250, F = >= 250): two shapes. Runs with `VICTORY_ARCH1_DIRECT=0`
(e.g. 073039, 111951): S ~25 s, then F4-5, M, F13, F4, ... cut at +78..+117. Runs with the ARCH-1/2 arms on (074657, 110853, 112612): no S phase,
one block of ~43-46 s F frames (700 fps) and cut at +62..+65. The recurring F block lengths 13 s and 4-5 s (13-14 s in 8 runs) are the same
in every run no matter how fast the load is: that is what real-time-clocked content (movies) looks like; but NO log line names a movie, so the
F regime = movie time is an inference (U_Lim), not a measurement.
F time before the cutscene per run (sum of F blocks >= 2 s): median ~25 s, range 4-48 s.

## What the port removes, and what else could be cut (expected, NOT measured)
- Port: the F time at best (movies decoded at their own pace); expected 15-30 s per launch (lower bound = the fixed 4 + 13 s blocks, upper bound
  = the whole F time, up to 48 s). It saves less if the title loads in the background behind the movies and the load is the bottleneck. The new
  log gives the exact movie seconds skipped per launch (`T s of movie`) and the start-state timer / the cutscene-detected timestamp give the
  rest: ONE run with `VICTORY_SKIP_BINK=1` decides it.
- Cutscene phase (11.2 s median, 6-14 s): the harness asks for the skip once per second from the first detection (`driver.rs` `due(SKIP)`,
  GAP 1000 ms); the 11 s is dominated by the title's own transition after the skip (draws fall 11k -> 3k over ~8 s), not by the asking rate.
  `skip_cutscene` 0/1/2 only picks whether and how the skip is asked (2 marks it skippable first); no cheap gain seen; not changed.
- Settle 2.2-2.5 s: the driver's settle time; leave.
- Boot S phase (25-30 s of 1-5 frames/s in the ARCH1_DIRECT=0 arms only): about 25 s that is NOT movies; whatever the title loads there is
  specific to the arm (ARCH-1/2 arms did not show it). Not in this task; worth a look by the owner of the arm's load speed (U_Lim why).
- Everything else (prefetch order / early-seed files "not read" warnings at 09:04:11) is a pipeline-cache warm-up question, out of scope.

## Harness
No change to `tools-ab`: `make_fast_arm.py <arm> VICTORY_SKIP_BINK=1` already puts a KEY=VALUE into both the experiment's `launch` block and
`identity.effective_config`, which `ab.py`'s identity gate checks against the exe's own `switches` line (and `known_to_exe` against the exe's
switch index, which the new `launch_var!` declaration feeds). So measured arms stay comparable by giving BOTH arms of a pair the same value.
Recommendation: do not default it in `make_fast_arm.py` / `make_profiles.py` until one run shows the log lines and a reached start state;
then add `VICTORY_SKIP_BINK=1` to the standing FAST reference so every measured arm shares it. It changes the load, not the helipad frame time,
but a changed reference is a changed reference: re-baseline once.

## Tests (targeted, through the lock; NOT check.py)
`cargo test -p victory-hle -p victory-gpu --lib -- modules::bink:: world_seen::` : see the result line at the end of this note.
Cases: mode parsing; the decision table (skip: mode 1 / all not looping before the world, all + looping; MUST-NOT-skip: looping in mode 1, any movie
in the world, a header that does not read as a movie, off); off binds nothing and leaves other imports / DLLs / exports / provenances alone;
wrappers: a skipped movie goes to its last frame, the DLL is called 0 times, async calls answer 1, pause is forwarded paused; a looping movie
reaches the DLL and advances; a null handle and a bad header reach the DLL and are not written to; a mission movie after the world plays;
totals add up (299 frames = 9.966 s); the summary text says "hook never ran" vs "no movie was met"; the world detector (500 draws; unwatched
present records nothing; seen once).

## What is NOT verified
No game run, so nothing about the real title: not that the movies end, not that the logo / intro / load order is unchanged, not the seconds
saved, not that the first frames after a skipped movie are clean, not that a skipped movie leaves audio silent, not the 500-draw world test
on this title (taken from Darner; our logs show 1-16 draws in the intro and 11k in the cutscene, consistent). No full `check.py`, no release exe (merge train).
The eye / run check: one launch with `VICTORY_SKIP_BINK=1` (+ the two `VICTORY_LOG` targets above), watch the first 60 s (or the recording): the
movie-met lines, the world line, a clean menu / load / cutscene; then compare time to `start state reached` with the table above.

## RESTART 14:1x (Sonnet 5.5): what changed, the timing split rerun, the launch
CODE: reviewed the first agent's port against the merged tree (queue.rs hook, `draw::drawn()` is the cumulative host draw count, never reset; `bind_imports` order: bink under bvhbuilder under fidelityfx). Added one thing: the world line now ends the books: `... refused R (looping a, in the world b, structure not a movie c), unaccounted U` with U = |met - skipped - refused| (must read 0), and the skipped seconds are worded "of movie that would have played". Test with a must-fail case (a Totals that does not close reads `unaccounted 1`) and an end-of-test check that the live counters close.
CODE: "the intro list" is a rule, not a list of names: a movie is skipped only if (switch on) AND (reads as a movie header) AND (the world has not been shown) AND (plays once, or mode `all`). Tests: off skips nothing and binds nothing; a looping movie (mode 1), a movie after the world, a bad header and a null handle are never skipped and reach the DLL.
MEASURED (the ab.py logs list `bound bink2scarlett.dll: 7 hle, 53 host, 0 title` = the DLL's OWN imports; the exe line `bound game_scarlett_master.exe: ... 68 title` holds the title's 23 Bink imports + bvhbuilder + FidelityFX + http: the wrappers see the exe's imports, provenance Title).

### Timing split, existing logs (MEASURED; `tools\skip_intro_split.py`, `tools\skip_intro_segments.py`; `bvh-runs/20261206-*`, read only)
35 complete runs of 12-06 (6 more have no `start state reached`), seconds, median (range in the per-run lines of the tool):
| segment | median s | what it is |
|---|---|---|
| boot (first log line -> frame 1) | 3.7 | process, device, swap chain (2.2-17) |
| slow (frame 1 -> start of the first long fast run) | 29.0 | 1-5 frames/s title boot; 0.9-1 s in the ARCH-1/2 arms (no slow phase), 25-50 s in the others |
| fast (>= 250 frames/s for >= 4 s) | 13.0 | trivial frames at the host's speed: the movie candidate; a block of exactly 13 s recurs in 14 of 37 runs (12-14 s in 19; looks real-time clocked), 4-5 s in others; 4-48 s |
| load (end of fast -> cutscene detected) | 26.7 | main load (9.6-73) |
| cutscene (skip asked -> teleport) | 11.2 | the title's own transition after the harness skip (6-35) |
| settle (teleport -> reached) | 5.0 | driver settle (2.2 early runs, 5-17 later) |
| total | 94.9 | first log line -> `start state reached` (59-153) |
All fast blocks of >= 2 s before the cutscene (`Ftot`, 37 runs): min 0, median 24 s, max 48 s. That is the ceiling of what a movie skip can buy IF F = movie time. NO log line names a movie (grep of victory.log for bink / movie / video finds only the DLL load line): F = movie is an INFERENCE (U_Lim until one run with `VICTORY_SKIP_BINK=1` prints `T s of movie`). Where the title loads behind the movies, the load segment shrinks less than F: expected saving 13-24 s, GUESS.

### The exact launch for the conductor's self-check (nothing here was run)
- `VICTORY_SKIP_BINK=1` (never `all` for a measured launch: menu backgrounds stay dark) and `VICTORY_LOG` with `victory_hle::modules::bink=info,victory_gpu::world_seen=info` added to the arm's log string (`make_fast_arm.py <arm> VICTORY_SKIP_BINK=1 --log victory_hle::modules::bink=info,victory_gpu::world_seen=info`); both arms of a pair get the same value.
- Lines that prove it, in order: (1) `VICTORY_SKIP_BINK: 9 of 10 Bink exports go through the movie skipper` (bind; 0 of 10 or no line = not bound); (2) one `VICTORY_SKIP_BINK: movie met: skipped (N frames, S s)` per movie, first ones within the first ~40 s; (3) `the world: the first frame of 500 draws or more`; (4) `the world is shown; movies met M, skipped K (F frames = T s of movie that would have played), refused R (...), unaccounted 0`. FAIL if unaccounted != 0, if (4) says `hook never ran` / `no movie was met`, or if no (1).
- Expected: `skipped` >= 1 and T roughly 13-24 s (GUESS); `start state reached` earlier than the same arm's median by about T minus whatever the title loads behind the movies. Compare with the 94.9 s median above (same arm family).
- Stop the run at `start state reached`, as always.

### Restart result (14:5x)
Tests (through the lock, `cargo test -p victory-hle -p victory-gpu --lib -- modules::bink:: world_seen::`): 5 bink + 2 world_seen = 7 passed, 0 failed (incl. the must-fail cases: off skips nothing, looping / in-world / bad-header / null handle never skipped, a leaky Totals reads `unaccounted 1`). `cargo check -p victory` (run.rs after the merge): ok, no errors. No check.py, no release exe. Commits on max/skip-intro: 47bbf8a51 (WIP), 2323d8239 (merge integration 17700dd9d), 39390d621. Queued on the train (switch `VICTORY_SKIP_BINK=1|all (default off)`). Worktree target directory deleted.
Contract: SILENT (CP/GX/LD/MEM/WT/DS/TX/RT/FPS grep: no rule on the title's movie middleware; nothing here touches the console API, frame pacing, memory or the card). A skipped movie is title-visible behaviour (the title's movie ends at once), so it is opt-in, default off = byte-identical (`Mode::Off` returns what the resolver beneath found; present does one relaxed load).
Sources: notes graph / code graph / kit / Exa NOT used this restart (the code is a new module; the Bink DLL is the title's own middleware, not a console API: SILENT); used: the donor clone via the first agent's port, the merged tree, the run logs.
Limits: movies not decoded -> planes undecoded for a few frames (I_Lim, a wrapper of BinkGetFrameBuffersInfo could blank them); a title that looks Bink up by name is not met (U_Lim).
