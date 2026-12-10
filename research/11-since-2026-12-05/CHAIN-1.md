# CHAIN-1: which edge of the submission chain sets the frame, and a prototype that shortens it (Opus 5.5, 2026-12-07 ~02:20-04:50, two sessions; no game launched)

Branch `max/chain` in `W\build-chain`, from integration 7b40aac1e, commit a22ce6a1d (queued on the merge train). Session 1 (stopped at its account limit, 04:37) found the chain in the Tracy capture and wrote the code; session 2 (this one) checked its model against the capture and the run logs, corrected the puzzle's premise, factored the spread out, added a device test and a mutation run, and wrote this note.
Labels: MEASURED (capture / run log / test log) / CODE (this worktree) / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim. No millisecond claims for the switches: MAX measures. Capture ms are of the TRACY exe (frame 44.4 ms against 37-40 without it).

## Answer in 7 lines
1. MEASURED (Tracy reflect8-20261207-034822, 341 frames): the submitting thread (the lane) prepares its ~20 entries a frame strictly one after another and has 0.38 ms a frame of gaps before an entry. The title's 23 submissions of frame N are all in the line 12-15 ms before the lane takes the first of them. The flip for Present N+1 is let go when frame N has landed, about 13 ms after the lane sent its last entry. So in the capture the frame equals the lane's serial wall (42.8 ms in the typical frame), and the card and the title both wait for it.
2. MEASURED (run logs, "the card's clock" line, 6,000-draw start scene, all three launches): the card has nothing queued for 6-9 ms a frame. 90-97 % of that is "while the submitting thread was working". Only 0.3-0.7 ms is "the title had not submitted". The lane stands waiting for the card 0.6-1.2 ms. The card waits for the lane, never for the title. The card is busy about 31 ms of a 38.5 ms frame: it is the second bound, 7 ms under the first.
3. The brief's premise needs a correction (MEASURED). In run 032053 the 15.6-17.3 ms card-idle lines are from a 12,800-draw stretch at 56 ms frames (01:23:11 on), not from the 37-40 ms stretch. In that stretch 8.4 ms of the idle is "the title had not submitted". At 6,000 draws, runs 032053, 031834 and 041944 all show idle 5.7-9.0 ms. So no launch shows the same frame at idle 7 and at idle 16.5 in the same scene.
4. Model (sec. 2): T = max(L, C, (R + l + tau) / 2), where L = the lane's wall a frame, C = the card's busy time, R = the title's recording after its flip is let go, l = the lane's time after the title's last submission, tau = the card's tail after the lane's last send plus landing. At 6k draws T = L. Predictions: lane halved -> about 31 ms (the card binds); card halved -> no change (about 38); honest pacing origin -> no change beyond ~1 ms (measured -1); both halved -> about 19-20 ms (GUESS). 16.67 ms needs L <= 16.7 AND C <= ~16 at once: I_Lim (today's translation and lane), not H_Lim.
5. Why tonight's 1-4 ms lane cuts did not move the frame (MEASURED + GUESS): the frame line's "preparing" did not fall in any launch with lane switches (032053: 23.4-25.6 ms; 041646 keep-open: 23.5-26.3; 041944 stacked: 25.0-29.3). The cuts' expected 1-3 ms is under the 3-4 ms spread inside one launch. The model and the launches do not contradict each other. The launches cannot resolve effects that small.
6. The capture cannot decide one thing: whether, without Tracy, the lane is ever idle with an empty line while the card is busy. "preparing" (24.5) plus the lane's other work estimated from the capture (~9) is about 33.5 of 38.5 ms (GUESS), so up to ~5 ms is unaccounted. BUILT: `VICTORY_LANE_SPLIT=1` decides it in one launch without Tracy (sec. 4).
7. BUILT (S2): `VICTORY_PRELUDE_SPREAD=1` (launch, default 0). The ~240 list preludes a frame are still planned on the lane in order. They are now recorded on the helper threads, about 2.5 ms a frame of lane self time in the capture. Per-frame line: candidates = spread + retried + on the lane by reason, unaccounted 0. 7 module tests pass. A mutation run of the device test failed as required. Queued on the train with LANE_SPLIT.

## Scope table
| id | item | status | evidence |
|---|---|---|---|
| S1 | the frame's critical path per submission; a model that reproduces the launches; predictions; the extra counter where the capture cannot decide | done | sec. 1 (per-submission table, one typical frame; card start/end per submission NOT OBSERVED, landing per submission NOT OBSERVED, named); sec. 2 (model, reproduces 032053 / 031834 / 041944 and the capture; the premise "same frame at idle 7 and 16.5" corrected, MEASURED); sec. 3 (predictions); undecided part U_Lim, decided by `VICTORY_LANE_SPLIT=1` (built, behind a switch) |
| S2 | one switch-gated prototype that shortens the named edge (the lane), per-frame line, tests that fail without it, queued | done | `VICTORY_PRELUDE_SPREAD=1` (sec. 4); tests `logs\chain1-test2.log` 7 passed 0 failed; mutation `logs\chain1-mutation.log` (see sec. 5); train entry max/chain |

## 1. One typical frame, per submission (Tracy capture, lane frame #302, span 42.80 ms = the capture's median)
t = 0 is the start of the lane's first entry of this frame. "Given to the queue": the zone `submit: the lists given to the queue (ExecuteCommandLists, sent ahead)` has a comma in its name. `tracy-csvexport` does not quote it, so its thread column cannot be read in the export. The fence signal right after it (`submit: the fence signalled (sent ahead)`, host.rs ~13548, CODE: same submission, right after the call) is the stamp used, at most ~0.1 ms after the hand-over. Card start/end per submission: NOT OBSERVED (the capture has no GPU zones; the run logs have only the per-frame card clock). Landed per submission: NOT OBSERVED (the relay's landing zones carry no submission id); the frame's landings are listed below.

| k | lane entry | prepared from (ms) | to (ms) | prep ms | given to the queue / fence signalled (ms) | card start / end | landed |
|---|---|---|---|---|---|---|---|
| 1 | submissions joined | 0.00 | 1.48 | 1.48 | 1.45 | NOT OBSERVED | NOT OBSERVED |
| 2 | submissions joined | 1.50 | 1.70 | 0.20 | 1.68 | " | " |
| 3 | submissions joined | 1.71 | 7.20 | 5.49 | 7.12 | " | " |
| 4 | submissions joined | 7.26 | 7.45 | 0.19 | 7.43 | " | " |
| 5 | submissions joined | 7.55 | 7.93 | 0.38 | 7.91 | " | " |
| 6 | submissions joined | 8.22 | 9.20 | 0.98 | 9.18 | " | " |
| 7 | submissions joined | 9.22 | 9.55 | 0.33 | 9.54 | " | " |
| 8 | submissions joined | 10.11 | 15.40 | 5.29 | 15.34 | " | " |
| 9 | submissions joined | 15.41 | 18.67 | 3.26 | 18.63 | " | " |
| 10 | submissions joined | 18.70 | 20.75 | 2.05 | 20.70 | " | " |
| 11 | submissions joined | 21.18 | 28.50 | 7.32 | 28.45 | " | " |
| 12 | submissions joined | 28.81 | 30.14 | 1.32 | 30.10 | " | " |
| 13 | a submission | 30.14 | 30.42 | 0.28 | 30.41 | " | " |
| 14 | submissions joined | 30.69 | 35.80 | 5.12 | 35.76 | " | " |
| 15 | submissions joined | 35.81 | 36.65 | 0.83 | 36.61 | " | " |
| 16 | submissions joined | 36.66 | 37.39 | 0.73 | 37.36 | " | " |
| 17 | submissions joined | 37.88 | 40.04 | 2.17 | 40.01 | " | " |
| 18 | submissions joined | 40.29 | 40.89 | 0.60 | 40.87 | " | " |
| 19 | submissions joined | 40.90 | 41.77 | 0.87 | 41.73 | " | " |
| 20 | a present | 41.77 | 42.80 | 1.02 | 41.99 | " | (the frame) |

Per-index medians over the 331 frames with 20 entries (prep ms): 6.29, 0.24, 0.21, 0.12, 0.35, 0.90, 0.39, 6.38, 2.19, 1.54, 5.77, 1.56, 0.43, 4.41, 0.64, 0.62, 2.33, 0.69, 0.83, 0.52. Four entries (1, 8, 11, 14 in the median; 3, 8, 11, 14 in this frame) hold ~22 of the ~37 ms. Gaps between entries: 0.38 ms a frame in all. The lane's unzoned time (2.90 ms a frame) is mostly before `closing a host list` (2.44 ms, 224/f), not idle.

Title's side (thread 12, same time axis):
- the title's 23 `ExecuteCommandLists` of frame N: -24.71 to -12.35 (two bursts: -24.7..-21.6 and -13.3..-12.35). The first of them waits ~25 ms in the line before the lane takes it.
- its flip wait (honest pacing) before Present N: -12.35 .. 12.78, then Present N at 12.78.
- frame N+1 recorded from 12.78 to 27.39. Its flip wait runs 27.39 .. 55.70: let go when this lane frame (title frame N) landed, 12.9 ms after the lane's last send (42.80).
- relay landings (`landing: the rest` starts) in this window: 4.3, 4.8, 10.1, 11.5, 12.5, 12.7, 13.4, 13.7, 14.8, 16.1, 23.6, 24.2, 31.1, 32.2 (the previous frame's flights as the card finishes them), then 47.8, 47.9, 53.1, 54.6, 55.4, 55.7 (this frame's last).
- Over all frames (p10/p50/p90): the title's Present to the lane doing that present 25.0 / 29.4 / 35.9 ms; the flip let go after the lane did the present 11.9 / 13.4 / 14.6 ms; the flip wait 22.7 / 28.6 / 34.4 ms.

## 2. The model, and the launches it reproduces
Edges per submission: the title records and calls ExecuteCommandLists -> it waits in the line -> the lane prepares it (serial, one entry after another) -> given to the queue + fence -> the card runs it, after the card's earlier work -> the relay lands it -> after the frame's last landing, the title's next flip is let go.
- Serial: the lane's entries (one thread; MEASURED gaps 0.38 ms/f). The card's flights (one direct queue, in order).
- Overlapped: the lane prepares k+1 while the card runs k (sent ahead: 20-21 a frame, settles 0.1-0.2 a frame, the lane stands for the card 0.6-1.2 ms, MEASURED). The title records frame N+1 while the lane prepares frame N (MEASURED, sec. 1).
- The pacing loop: the title's flip before Present N+1 waits for frame N to land. Recording of N+1 begins when frame N-1 has landed. So two frames take at least R + l + tau.

T = max(L, C, (R + l + tau)/2).
| case | L (lane) | C (card) | loop | T predicted | T measured |
|---|---|---|---|---|---|
| Tracy capture | 42.8 (lane frame span, median) | not measured there | R 14.6 + l ~0 + tau 13 -> 13.8 | 42.8 | 44.4 mean (median 42.8) MEASURED |
| 032053, 6k draws | ~38.5 (= T; the card waits only behind the lane) | 38.5 - 7.3 = ~31 | small (title-not-submitted idle 0.4 ms) | 38.5 | 36.8-40.2 |
| 031834 (SCRATCH_BAR off) | ~40 | 40 - 7.7 = ~32 | small | ~40 | 39.5-41 (6k-draw lines) |
| 041944 (lane switches stacked) | ~40 | 40 - 7.3 = ~32.5 | small | ~40 | 39.5-41 |
| 032053, 12.8k draws (01:23:11 on) | ? | 56 - 17 = ~39 | the title late 8.4 ms | the loop / title: 56 | 56.2-56.7 |
The card's idle is T - C when T = L. It is "behind us" because the lane is still preparing when the card runs dry. That is the 6-9 ms at 6k draws. At 12.8k draws the title's own recording grows, so the loop binds: the card idles 8.4 ms with the title not submitted, and the idle reaches 16-17 ms. The model fits all four rows.
Where I differ from the notes:
- the brief / MAX 04:30: "card idle 15.6-17.3 in 032053 at the same frame time" -> MEASURED otherwise (sec. 3 of the answer); the 37-40 ms plateau has idle 6-9 in every launch.
- MAX 04:22 READING ("the per-submission preparing cut as a whole AND the card's 22-25 ms"): agree on both, but the card at 6k draws is ~31 ms busy by the card clock (81 %), not 22-25 (that was the CARD_TIMES sum of draws + dispatches, which leaves out list starts / barriers / our lists).
- LANE-FEED-2 (lane work-bound, 41.5/44.4): agree for the capture. Without Tracy the lane's wall is not measured (U_Lim) -> LANE_SPLIT.
- FRAME-SPLIT-1 (the lane 84 % not idle, ~39 of 47): agrees. Its "the title is parked" holds: the title waits on the flip.
- CARD-IDLE-1 (card ~31 of 40 busy): agrees, same number.
- STAIRCASE-2 (named by the resume brief): a cutscene picture bug, nothing on the chain; not used.

## 3. Predictions (6k-draw start scene, Series X, host RT + reflections; GUESS from the model, not measured)
- The lane's work halved (L 38.5 -> ~19): T -> ~31-32 (the card binds; its idle -> ~0). The 7 ms gap between L and C is the first ~7 ms of lane cut that pays fully; after that only the card counts.
- The card's work halved (C 31 -> ~15.5): T stays ~38.5; the card idles ~23 ms.
- Honest pacing origin: T unchanged within ~1 ms at 6k draws (the loop is not binding); MEASURED tonight about -1 ms. At 12.8k draws, where the title is late, it should gain more (up to the 8.4 ms "title had not submitted", GUESS).
- Both halved: ~19-20 ms, then the loop ((R ~12.7 + l + tau)/2 ~ 11-12) is not yet binding.
- 60 FPS (16.67) needs L and C both at or under ~16: the lane -57 % and the card -48 % (I_Lim: today's lane and translation; nothing shown to be a hardware wall).

## 4. Built (branch max/chain, module `crates/victory-gpu/src/chain.rs`)
Switch table (both launch, both default 0 = the old path):
| switch | what | default | live? |
|---|---|---|---|
| `VICTORY_PRELUDE_SPREAD=1` | the preludes of a submission's lists are planned on the lane in order (the plan moves the textures' recorded states: order-dependent) and recorded (allocator Reset, list Reset, barriers, copies, Close) spread over the helper threads (`shadow::wide_each`) and the lane, one list's on one thread; the lists given to the queue are the same objects, same order, same commands; a recording that fails on a helper is made again on the lane with the old retries; a prelude that gives nothing leaves no entry (`chain::compact`, as the old path) | 0 | launch |
| `VICTORY_LANE_SPLIT=1` | instrument: per lane frame (present to present) the lane's wall = working + idle with an empty line + standing at an entry not free; and the lag from the title's Present to the lane doing it | 0 | launch |

Sites (CODE, this worktree): `Host::submit_inner` host.rs ~13300 (decide before the lists' loop, plan in the loop, `record_preludes_spread` + `spread_done` + `compact` after it, before "submit: the steps ended"); `record_preludes_spread` / `HostList::record_own_prelude_once` host.rs; `Lane::serve` waits (queue/behind.rs ~280), `Job::Present` (behind.rs ~921), `present()` (behind.rs ~1340).
Off: `spread_on()` / `split_on()` are one cached load each; the old prelude call stays in the loop (test `the_sites_are_on_the_path` checks it).
Stays on the lane, by reason (counted): the shared prelude allocator on (`VICTORY_PRELUDE_SHARED_ALLOC`: one allocator = one recording at a time), the strict router on, fewer than 4 preludes in the submission, one host list twice in the submission.
Contracts: nothing the title sees moves. No fence value, flip or landing changes, and no title memory is read or written at another moment. The submission order and its fence signal are KEPT. GX-A8 is KEPT: each Reset is of a closed list, with an allocator no other list records from (one thread per prelude, no list twice). GX-A9 / CP-A5 are KEPT: the same allocator Reset, at the same point of the same submission, as the old `record_own_prelude`. Only the thread differs, and the recording comes a little later inside the same preparing. Neither switch changes what the title is told, so neither needs the user's sign-off under the pacing / landing rule. Both stay off until MAX measures.
Cost side (GUESS): a spread costs one hand-out and a wake of the helpers (~10-20 us). The helpers are the same threads as the front spread's (`victory-wide-*`), which runs earlier in the same submission, not at the same time.

## 5. Tests (tools\lock, module only)
- `logs\chain1-test2.log` (`cargo test -p victory-gpu --lib -- chain:: --test-threads=1 --nocapture`): 7 passed, 0 failed. `both_switches_default_off`, `decide_names_every_reason`, `compact_builds_the_old_paths_lists`, `the_spread_line_accounts_for_every_prelude` (unaccounted 0; one extra candidate shows unaccounted 1), `the_wall_line_splits_the_wall`, `the_sites_are_on_the_path` (decide < plan < spread < steps ended in `submit_inner`; the spread goes through `record_preludes_spread`; the old call stays; the three lane sites), `preludes_recorded_on_the_helpers_run_on_the_card` (device, RTX 5080: 48 preludes recorded by `record_preludes_spread` on the helpers, each made, each its own list, all run by the card, device not removed; no NOT EXERCISED printed).
- Must fail: `logs\chain1-mutation.log`: the spread's recording replaced by "not made" -> `preludes_recorded_on_the_helpers_run_on_the_card` FAILED as required; the source was restored before the commit (the commit's diff has no MUTATION line).
- Session 1's run `logs\chain1-test.log`: 6 passed (before the device test).
Not run: check.py (the conductor's), a release build.

## 6. The next launch (MAX decides; the exe of the next train). Lines to read
One launch, the current best profile (reflect5 / reflect10) + `VICTORY_LANE_SPLIT=1` + `VICTORY_PRELUDE_SPREAD=1`. The spread changes nothing the title sees. For an A/B: one launch with LANE_SPLIT=1 alone first (it decides the model), then one with both.
- `the submitting thread's wall per frame (VICTORY_LANE_SPLIT=1, CHAIN-1, N lane frames): W ms = working A + idle with an empty line B + standing at an entry not free C; the title's Present to the lane doing it D ms on average, most E (n of N matched)`, every 2 s, target victory_gpu::host.
  - W should equal the frame line's ms/frame (positive control: one lane frame per title frame). If it does not, the line is wrong; ignore its split.
  - B near 0 and D near one frame (25-35 ms): the lane is the bound (the model). Then the lane edge is the one to cut, and the 7 ms down to the card's ~31 pays in full.
  - B of several ms: the lane waits for the title, so the pacing loop or the title's recording is on the path. Then honest pacing origin / the title's side are the next edges, not the lane.
  - C of ms: the lane stands at entries waiting for title waits or fences (the card or another queue).
- `list preludes per frame (VICTORY_PRELUDE_SPREAD=1, CHAIN-1, N frames): planned P = recorded spread over threads S + spread but failed there, made again on the submitting thread F + on the submitting thread as before: shared allocator on X, strict router Y, fewer than 4 in the submission Z, a list twice in the submission T + unaccounted 0 (must be 0); K spreads, the submitting thread stood M ms in them`.
  - P should be ~240 (the capture's preludes a frame). S ~ P. F ~ 0 (F > 0 means helper recordings fail: memory shortage). X > 0 means `VICTORY_PRELUDE_SHARED_ALLOC=1` is on in the profile: then the spread never engages (pick one). Y > 0 means the strict router is on.
  - M: the lane's time in the spreads. Against the capture's 2.5 ms a frame of prelude self time (Tracy exe), M well under that = the cut is real on the lane.
  - Frame line: "preparing" should fall by about the difference. The frame falls only if B ~ 0 (the model).
- Picture and device: no "a state prelude made after a memory shortage", no device removal, no missing shadow/depth (preludes carry the twin copies and the texture uploads).

## 7. Sources used (per source)
- Tracy capture: `tracy-csvexport -u` of reflect8-20261207-034822 (session 1's export in its scratchpad, u.csv 1.5 GB -> keep.csv), scripts table.py / chain.py / gaps.py / big.py / kids.py re-run by session 2. Not in the repo; `tools\prof.py` plus a thread filter can redo them.
- Run logs: victory.log of 032053, 031834, 041646, 041944 ("the card's clock", the relay, "submissions sent ahead", the frame line), parsed per 5 s line.
- Code graph: not used for this pass by session 2. The sites are in files changed tonight (snapshot behind), so every line was read in the worktree. Anchors CODEBASE_MAP / LOCK_ORDER: not opened. The new code takes no lock the old path does not, except `PRESENTED` (chain.rs, a leaf mutex taken alone, LANE_SPLIT only).
- Kit: not opened. Nothing title-visible changes; the contract ids are from `docs\contracts` (GX-A8, GX-A9, CP-A5).
- Exa: not used. The D3D12 rule that matters (lists and allocators are free-threaded per object, one recorder at a time) is GX-A8 in the contracts and is already relied on by the recorder threads.
