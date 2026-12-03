# BESIDE-FIX-4: the "both-on 21 s stall" of run 20261201-232227 is the save's load frame, not the beside path

MAX-agent, 2026-12-02. Worktree `build-beside-fix3`, branch `max/beside-fix3` off `max/beside-fix2`
30baf0595. No game run, no GAME-LOCK, no recording, no ledger row, no push.

Read for this: PROJECT.md, CLAUDE.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md, WORKBOARD tail,
COPYUP-STATUS-1.md, BESIDE-FIX-3.md, FOXHOUND-413.md, FOXHOUND-413-MINE.md, POMXARK-PATCH06-1.md,
fox413-gists/05.patch + 06.patch, the run folder
`rel045-dev2-check\beside2\bvh-runs\20261201-232227-mangrove-series-s-play\victory.log` (38,849 lines,
read whole around the stall and every 5 s line from 21:22:30 to 21:31:00), env.txt, and the code in
the worktree.
Sources per the rules: graphify-code (`query_graph` on put_beside / beside / store / guard; the graph
is the pre-beside 11-30 snapshot - line numbers differ, so the lines are re-read in the worktree);
graphify-notes (query STORE_BESIDE/COPY_BESIDE -> ZEROCOPY notes and WORKBOARD nodes, no verdict on a
stall); graphify-kit: nothing new (host-only; CP-A25 / WT-A1 stand, as BESIDE-FIX-3's map says);
Exa: not used - no driver or D3D12 question arose.

## 1. Root cause (MEASURED, one run, one machine)

The run's A/B windows are wall-clock from the exe's **first present** (`ab.rs`: `started` is set at the
first present; `VICTORY_AB=20,...`). The save's load took about 70 s: from 21:22:31 to 21:23:31 the
game presented 7-13 draws a frame (phases 0-2: 11,101 / 9,681 / 11,715 frames), which is the loading
screen, not a scene. At 21:23:31 the world came up, and its **first frame drew 6,873 draws** and waited
for the pipelines of all of them:

- `pipeline::make: pso throughput ... queued=3518 compiling=28 workers=20` at 21:23:33;
- `pso pending: ... request_p99_ms=1528 demand_p99_ms=1528 queued=3021` at 21:23:53;
- `hole draws waited for their pipelines ... compute 1117/55509ms, opaque 1230/82335ms, depth 24/9681ms,
  shadow 53/3155ms` (about 150 s of thread waits);
- earlier in the same load: `job=352/779.4/14588.8/701.2` (p50 779 ms, p99 14.6 s per pipeline).

That frame is `A/B phase 3 ... 1 frames, mean 21231.1 ms ... 6873 draws a frame` - the first window
that had **both** beside switches on (window 3 = bits 3). Phases 4-6 (off / STORE / COPY) still carried
the pipeline backlog (1753 ms, 543 ms, 35.8 ms means) and recovered. Every later both-on window was
normal:

| phase | arm | frames | median ms |
|---|---|---|---|
| 7 | both | 211 | 40.2 |
| 8 | off | 451 | 40.4 |
| 9 | STORE | 478 | 38.8 |
| 10 | COPY | 482 | 38.8 |
| 11 | both | 484 | 38.6 |
| 12 | off | 541 | 34.0 |
| 13 | STORE | 561 | 33.2 |
| 14 | COPY | 516 | 35.5 |
| 15 | both | 563 | 33.1 |
| 16 | off | 566 | 33.0 |
| 17 | STORE | 551 | 33.6 |
| 18 | COPY | 575 | 32.3 |
| 19 | both | 576 | 32.4 |
| 20 | off | 539 | 34.5 |
| 21 | STORE | 556 | 33.5 |
| 22 | COPY | 589 | 31.5 |
| 23 | both | 586 | 31.7 |

The beside path was **making progress during** the 21 s frame, not waiting on a lock: copies 18,560 ->
27,512, stores 32,858 -> 33,638, `the longest a put held the mapping 0.167 ms`, `the longest waits in a
tell: 0.299 / 0.284 / 0.300 ms` (cumulative), `preparing per frame 23.4 ms` at the frame line. Nothing
in the beside counters is near 21 s; the 21 s is in `pipeline::make`. The board's reading ("both-on =
hang/deadlock in the beside path; 27,513 copies exploded") counted the load's own copies, which the
copy path did beside the guards as designed (25,531 blocks told, then asked about).

So: **the both-on arm did not stall.** The one 21 s frame was the load's first in-world frame, and it
fell into the first both-on window by timing. The A/B is invalid at its start for that reason, and the
run shows no beside frame gain either: the last four both-on windows are 38.6 / 33.1 / 32.4 / 31.7 ms
median against the off windows' 40.4 / 34.0 / 33.0 / 34.5 (inside the run's drift; phase 7, 40.2, still
overlapped the pipeline backlog and is not clean for either side).

## 2. Why theirs does not "stall", and what 05/06 actually fix

- Their numbers are taken in the world with 3k-4k draws a frame and a warm cache (their method in
  FOXHOUND-413.md; POMXARK's own caveat: one scene, one run per arm, draws differ +9 %). They never
  window an A/B across the load, so the load frame cannot land in an arm.
- 05/06 are hardening of **their** structures: (05) a `VP_STRIPE` reopen when Phase 3 of
  `protect_here_striped` rejects a commit - a page left read-only outside `g.protected` gives a guest
  0xC0000005, a crash, not a 21 s frame; (05) drops `ahead_intact`; (05/06) a per-range `L0_DMA` gate
  (`card_l0_dma_allows`), which needs their `LOW_L0_DMA`, a route our tree does not have; (06) an
  `ARMING` bitmap and a 10 ms wait in the fault handler, which needs their striped path (patch 01) -
  POMXARK-PATCH06-1 section 1 says so itself.
- Our tree has no `VP_STRIPE`, no `LOW_L0_DMA`, and no striped protect: `protect_here` changes
  protections under `GUARDS` and reverts a failed change before clearing `PROTECTED`
  (watch.rs:4603-4668); the outside-the-lock arming (`VICTORY_GUARD_OUTSIDE=1`, `Arming`) notes
  `g.arming` under `GUARDS`, and `settle_arming` reopens every block opened meanwhile (`disturbed`,
  watch.rs:4332-4422). There is no window of the 05/06 shape to close here, and no code change to the
  beside path is justified by this run.

## 3. The fix: the A/B clock begins at the first frame of a settled world (diagnostics only)

`crates/victory-gpu/src/ab.rs` (compiled only with `feature = "diagnostics"`): new
`VICTORY_AB_MIN_DRAWS=<n>`, default 0 = the old clock. With n, the phase clock does not start until a
frame (a) draws n draw calls and (b) has fewer pipelines still queued than a hundredth of its draws
(`pipeline::make::waiting() * 100 <= draws`, the `pso_queued` the frame line prints). That frame begins
phase 0 and is not counted. Condition (b) is what keeps the next windows clean: in run 232227 the queue
was 3,518 behind the first world frame and still 361 for tens of seconds after it, which is why phases
4-5 (off / STORE) took 1.75 s / 0.54 s means even after the 21 s frame. A count of zero would never do:
the queue parks at 1-2 for the rest of that run (21:26:45 onward). Under 48 it reached at 21:26:16,
about 2.7 min after the first world frame. The beside switches themselves are untouched; `pipeline.rs`
only re-exports `make::waiting` for this.

- Must-fail test `the_clock_waits_for_the_world_and_leaves_the_load_out`: a minute of 10-draw presents
  (3,518 queued), then the 6,873-draw world frame (still 3,022 queued), then 6,000-draw frames at 48
  queued; phase 0 must be the world's own 19 frames at 6,000 draws. With the gate removed
  (`Windows::new` -> `lead_in: false`) the first phase ends at the load with ten-draw frames: FAIL
  before, pass after (log `W\beside3-mustfail-broken.log`).
- `without_the_gate_the_first_present_begins_the_clock`: min 0 is the old clock, unchanged.
- New check group `ab` in `tools\check-groups.json` (paths `crates/victory-gpu/src/ab.rs`).

## 4. The A/B to run (prepared, NOT run; MAX gate)

`tools-ab\gen-beside3.py` -> `exp-beside3-{shop,heavy}-{256,32}.json` + `-control-shop-256.json`,
rig `rel045-dev2-check\beside3\play-coolfox` (a copy of the beside2 rig; the beside3 exe). Each
VICTORY_AB launch now carries `VICTORY_AB_MIN_DRAWS=1000`. Judge off vs both from the exe's `A/B phase`
lines after the first one with draws >= 1000 (the load and its pipeline backlog are no phase's, so the
arm comparison starts in a settled world). VOID gates are in each file's notes (first phase line draws
< 1000 = the gate did not reach the code). Order: shop-256, then heavy-256; 32-list arms only if those say something; the control last.
C: 30 GB free at handback - above the 20 GB floor, below the recorder's 25 GB floor; MAX starts the
recorder by hand if wanted.

## 5. Contract map (unchanged; the change is diagnostics only)

| Rule | Standing | Drawn on by |
|---|---|---|
| WT-A1 (no wait in a store) | unchanged; tells wait on views / told ranges (counted) | tell-wait maximums on the beside line |
| WT-A9 / MEM-A16 (a page at several addresses) | kept (P2-E closed in BESIDE-FIX-3) | the beside tests |
| WT-A22 (DirectStorage by page number) | SILENT, untouched | not looked at |
| CP-A25 (stores before submit are in the submission) | kept (P1-D/P2-E closed) | the three load-order tests |
| LD-A1 (copy-back loses nothing) | kept in copy-all / WC_NO_BACK=2; pinned broken in keeps-stores modes | the real-flag test, through_the_copy |
| measurement (our rule, not a kit rule) | NEW: the arm clock starts in the world (`VICTORY_AB_MIN_DRAWS`); a load frame is no arm's | the must-fail test |

Title-visible behaviour: none. `VICTORY_AB` and `VICTORY_AB_MIN_DRAWS` exist only in diagnostics builds;
ab.rs is not compiled in lean builds; with `VICTORY_AB` unset nothing here runs.

## 6. Not done / open

- No game run on this exe; the beside frame gain is still unmeasured (both-on was inside noise in the
  one run that exists). Heavy spot never run for the asking.
- The both-on picture check (eye) is still owed; nothing here changes the picture.
- The gate keys on draw count only; a scene that returns to < 1000 draws later does not restart it
  (no need: it only begins the clock once).