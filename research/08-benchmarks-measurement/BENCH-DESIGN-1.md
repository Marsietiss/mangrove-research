# BENCH-DESIGN-1: the measurement bench (2026-12-03, BENCH-DESIGN sub-agent for MAX)

Goal: a speed, count or causal claim is reproducible, and a measurement mistake cannot pass silently.
Prototype: `tools\bench\bench.py` (stdlib, `python -I`), recipes in `tools\bench\recipes\`.
`python -I tools\bench\bench.py --self-test` = **SELF-TEST OK (101 checks passed)**.
No game, no cargo, no commit by this agent. `run` is written and has **never been executed**.

## 0. The design in short

1. A **recipe** (JSON) fixes the question, fixture, draw band, window, arms, interleaved order and thresholds **before** the run.
2. Every arm has a **kind**: TIMING (counts off, the only source of ms/frame), COUNT (proportions only), CHECK
   (safety evidence: NOT REACHED is never a pass), COZ (ranks regions by causal frame-ms; never a ms credit by itself).
3. **Pre-flight refuses to launch** unless: exe = pinned SHA256 and embeds the commit (plus clean worktree, release built
   after the commit and after every source file), settings CRLF with every switch and launcher-valid lines, the clock
   file present, no game / GAME-LOCK / BUILD-HOLD / cargo / busy lock slot / recording recorder, C: >= 20 GB, RAM >= 12 GB.
4. **The driver** (`run`) holds a fixture through the control port: keys only until in world, teleport retried until the
   main tick takes it, re-pin every 12 s (hold 600 frames), camera via `set_camera` when `get_camera` is valid, clock reset
   each re-pin, keep-alive under 25 s, STOP-RUN honoured, a journal of every observation.
5. **Post-run checks before reading anything**: env.txt has every switch, `MANGROVE_SETTINGS_SKIPPED=0`, the log's
   `emulator <commit>` line matches, the arm's expected new line is in the window (and forbidden lines are not), >= 90 %
   of frame lines in the draw band, the memory state did not change in the window, the two progress clocks agree, the journal shows the fixture held.
6. **Analysis**: one parser for the frame / memory / pacing / census / Coz lines; window by UTC timestamps; admission by
   the band; per-run mean, median, sd, lag-1 autocorrelation, 60 s block SE; comparison at matched draws with a run-level
   hierarchical bootstrap (runs, then 60 s blocks) plus the A/A launch spread.
7. **Interleaving** is enforced: the recipe's order (ABAB / OFF between COZ runs); a VOID run is run again, it does not advance.
8. **A/A first**: the bench's own launch-to-launch spread is unmeasured today (U_Lim); without it a result is at most PROVISIONAL.
9. **Memory**: all four of today's windows ran with host memory pressure ON and the exe in its CRITICAL memory mode
   (186-1468 MB free); "no pressure warning in the window" would have passed vacuously. The bench derives the state from
   the last transition before the window and refuses comparisons across modes.
10. Results go to the ledger (`ledger.py ingest-run` + `verdict --decision <bench json>`, `invalid` for VOID runs) and one
   WORKBOARD line; a speed claim also needs the user's picture check.

**Resolvable difference from today's logs** (sec 2.4): pooled 60 s block sd 0.83 ms (df 12), SE of a 4-min run mean
0.41 ms: one run per arm resolves **±1.28 ms** (95 %), detects **1.77 ms** with 80 % power; 3 runs per arm 0.74 / 1.02 ms;
4 runs per arm 0.64 / 0.88 ms. Launch-to-launch spread is NOT included (no two of today's runs share exe and arm).

## 1. Fixtures

### 1a. STILL (load-in spot)

- Spot: (-2029.14, -5326.99, 5.98), the save's own load-in position (today's driver log shows the player there on the
  first valid read, before any teleport). Teleport `hold_frames=600` (the maximum) **every 12 s**: at 25-40 ms/frame a
  600-frame hold lasts only 15-24 s, so today's pin at window start + mid-window left most of each window unheld.
- Camera: `VICTORY_NATIVE_MOUSE` is ON by default (`=0` disables), so `get_camera` / `set_camera` should work in these
  builds; today's driver never called them, so today's camera state is U_Lim. The driver reads `get_camera` after each
  pin; if valid it holds the recipe's angles (or the first observed angles) with `set_camera ... hold_ms=12000` and
  records `camera_mode=set_camera`; if never valid it records `accidental still view (camera unverified)` and the draw
  band is the only view proxy. The user saw the camera not follow the teleport: with `set_camera` the bench no longer depends on that.
- Clock: `set_switch time_of_day 12:00` at every re-pin and read back through `list_switches`. It is **hidden** unless the
  exe finds `mod-addresses.local.txt` with the master clock line: today's run folders (`rel045-dev2-check\<arm>\`) have
  none, so **today's clock was not fixed** (each launch started from the same pristine save, so the clocks were roughly
  matched by construction, not controlled). Pre-flight refuses when the clock is asked and the file is missing.
- **Do not use `time_scale`**: per the local address notes it is the title's global time scale (0.1 = weapon-wheel slow
  motion), so it changes the workload itself, not just the clock rate.
- Weather: **not controllable** through the control port (there is a weather command in the in-game menu's gameplay
  page, no port command) and not readable: I_Lim (a `set_weather` port command over the existing gameplay command queue
  would fix it). Mitigation: same pristine save per launch, interleaving, A/A.

### 1b. MOVING (streaming / remap load)

- A route = list of waypoints `{x, y, z, heading, dwell_s, camera}` cycled with teleports (`hold_frames` = dwell),
  `set_camera` after each; waypoints >= 300 m apart so streaming and remaps happen; `dwell_s` >= 15 (frame lines are 5 s
  aggregates, so >= 2 lines per waypoint). Window = whole route cycles; scripted walking keys are not used (physics makes them unrepeatable).
- Admission: per-cycle mean draws inside the band (lines legitimately vary inside a cycle).
- View proof: because the camera may not follow a teleport (U_Lim whether the world streams around the player or the
  view), a moving run is valid only if each waypoint's draws are repeatable across cycles (per-waypoint CV < 10 %), and
  one `capture_frames` per waypoint is taken in the first warm-up cycle (outside the window; never the desktop) for the user's picture check.
- Rule: a still-view win must be confirmed moving before it is claimed for play.
- Status: the route mechanics are in `run` (route list, dwell); the per-waypoint repeatability check is NOT implemented yet.

### 1c. Fixture verification (VOID rules, `check_journal`)

| what | VOID when |
|---|---|
| keys | any key press after the first valid in-world position |
| port | a gap > 25 s between port calls in the window (the port drops a client idle 30 s) |
| position | any read invalid or > 2 m off the spot (still) |
| re-pin | a teleport failed, or a gap > 2.5 x repin_s between pins |
| camera | yaw / pitch moved > 3 deg in the window (when valid); missing when `camera_required` |
| clock | asked but not set / read, or > 30 game-minutes off |
| draws | < 90 % of window frame lines inside the band fixed in the recipe |

## 2. Protocol

1. **Warm-up**: 120 s in world after the first successful pin (today the first minute after a 50 s settle was the slowest
   block in cause-off: 26.98 ms vs 25.22-25.74). The shader cache is warm only if the run folder's cache dir survives
   between launches: same folder per arm, first launch of a fresh folder is a warm-up launch and is not used.
2. **Window**: 240 s (48 frame lines). Frame lines are 5 s aggregates (~150-250 frames each); the log has no per-frame
   times (I_Lim), so p95 comes only from the pacing line's bands.
3. **Draw band** fixed in the recipe before the run (still view today: [3300, 4300]; today's windows 3458-4075).
   Arms' mean draws must agree within 5 % or the comparison is refused; ms is compared at matched draws (common within-run slope).
4. **Runs per arm and the resolvable difference** (`bench.py resolution`, today's four windows):

   | run | kind | n | mean ms | sd | lag-1 | 60 s block means | block sd |
   |---|---|---|---|---|---|---|---|
   | refresh-ms 111121 | count | 48 | 31.51 | 2.61 | -0.06 | 31.48 32.80 30.82 30.92 | 0.91 |
   | cause-ms 122744 | count | 47 | 39.33 | 0.67 | +0.24 | 39.48 38.93 39.16 39.73 | 0.35 |
   | cause-class 123403 | count | 47 | 41.32 | 3.08 | +0.04 | 42.94 40.46 40.81 41.23 | 1.10 |
   | cause-off 124021 | timing | 48 | 25.89 | 2.10 | -0.04 | 26.98 25.22 25.74 25.61 | 0.76 |

   Pooled block sd 0.83 ms -> SE of a run mean 0.41 ms. Resolvable (95 % half-width / 80 %-power detectable):
   1 run/arm 1.28 / 1.77 ms; 2: 0.90 / 1.25; 3: 0.74 / 1.02; 4: 0.64 / 0.88. The white-noise frame-line SE (0.13-0.47 ms)
   would claim about 0.95 ms for one run each; it is optimistic because the minute blocks wander 20-40 % more than white
   noise predicts. This matches ab.py's in-launch floors (0.78-1.20 ms). **Default: 3 runs per arm, ABABAB**, so ~1 ms
   (~4 % of 25.9 ms) is resolvable once the launch spread is known.
5. **A/A**: the first session on a new fixture or exe line is OFF vs OFF2 (same exe, same folder), 3 + 3 launches
   (`recipes\aa-still-loadin.json`). Its run-mean sd is the launch spread passed to `compare --aa-sd`; until then every verdict is PROVISIONAL.
6. **Interleave**: ABAB (or ABBA), an OFF control in the same session for every new arm; never AABB (the recipe refuses).
7. **Memory rule** (new, from today's logs): the `memory limits` line every 5 s gives physical free; the WARN `host memory
   pressure: limiting ...` and INFO `... cleared` are **transitions**. Today every window started with pressure already ON
   (entered 9-66 s before the window, never cleared), free 186-1468 MB, the process at ~18.4 GB private. Below 1536 MiB the
   exe's own policy is its critical mode (one pipeline worker, no prewarming). Rules: pre-launch >= 12 GB free; VOID if
   pressure changes state or the residency mode (critical < 1.5 GiB / pressured <= 3 GiB / moderate <= 4 GiB / normal)
   changes inside the window, or free < 128 MB (paging); compare refuses arms in different modes; the mode is printed
   with every result ("this win holds in critical mode"). Today's four windows were all in critical mode, so they are
   comparable with each other but say nothing about a PC with room.

## 3. Checks

### 3a. Pre-flight (refuses to launch; `bench.py preflight`)

| check | catches (today) |
|---|---|
| order: the arm is the next in the recipe's order | non-interleaved sessions |
| eye-queue test exists; `my-settings.txt` bytes: CRLF only, no BOM, each line launcher-valid, every expected `K=V`, no duplicates; forbidden switches absent; a TIMING folder has no count/coz switch | the LF file the launcher skipped whole (11:5x) |
| run exe SHA256 = recipe (full 64 hex) and the 9-char commit is inside the exe bytes | the stale release exe (12:3x), before launch |
| with `worktree`: HEAD = commit, no tracked change, release exe identical, built after the commit, no tracked source newer than it | "gate passed on test binaries" |
| clock asked -> run folder has the clock address file | unfixed clock |
| no game, GAME-LOCK, BUILD-HOLD, cargo/rustc/link; `lock.py status --json` idle; `rec.py --json status` not recording; C: >= 20 GB; RAM >= 12 GB; no STOP-RUN | recorder left attached; load stalls under pressure |

The real PC at 14:2x: `preflight aa-still-loadin.json --arm off` refused correctly (no clock file in cause-off,
cargo running, lock slot held by a check).

### 3b. Post-run (`postcheck`, before any number is read)

env.txt (VICTORY_/MANGROVE_/EXE lines only: the launcher writes the whole environment with `set > env.txt`, which
includes unrelated API keys and passwords of this PC: never copy, print or bundle env.txt) has `MANGROVE_SETTINGS_FILE`,
`MANGROVE_SETTINGS_SKIPPED=0`, every arm switch, no forbidden switch, no count/coz switch in a TIMING run; the exe at
`EXE` still hashes to the recipe (if not replaced since); the log's `emulator <commit> (<branch>)` header matches;
expected lines present and forbidden lines absent **inside the window**; line count and band admission; memory state;
pacing line vs frame line within 3 % (today 0.0-0.6 %); journal checks (1c); CHECK and COZ arm specifics.

## 4. Analysis

- Parser (`parse_log`): ANSI stripped; frame line -> fps, ms/frame, preparing, copies ms/MB, textures ms/MB, GPU, copying
  back ms/MB, draws; `memory limits`; `frame pacing`; `read census per frame`; `causal profiling per frame`; pressure
  transitions; `emulator` header; any arm marker with its text. Reproduces MAX's figures exactly (31.51 / 39.33 / 41.32 / 25.89 ms; 48/47/47/48 lines).
- Window: UTC start/end from the driver journal (the log is UTC; MAX's local clock is UTC+2).
- Per run: mean, median, sd, lag-1, n_eff, white SE, 60 s block means and block SE, field means.
- Compare (`compare_arms`): matched draws (median of all admitted lines, common within-run slope), hierarchical bootstrap
  (2000: resample runs within an arm, then 60 s blocks within a run; plus N(0, aa_sd) per run when the A/A is known).
  Verdicts: `resolved win/loss` (CI excludes 0, A/A known), `PROVISIONAL win/loss` (no A/A), `within noise`.
- Ledger: `ledger.py ingest-run <run>` per run; `verdict --verdict invalid --by bench` for VOID runs; for each comparison
  `verdict --verdict win|loss|neutral --by bench --why ... --decision <bench json>`; `tools\bench\results.jsonl` keeps the full output.
- WORKBOARD template (`workboard_line`):
  `- HH:Mx MAX: BENCH <recipe> (<question>): fixture still, band [3300, 4300], matched at <d> draws, mode (critical,); off <ms> ms [ci] (3 runs), new <ms> ms [ci] (3 runs); new vs off <+d> ms (<pct> %) CI [lo, hi] floor <f>: <verdict>. Picture: user to judge.`
  or `- HH:Mx MAX: BENCH <recipe> REFUSED: <reasons>`.

## 5. Arm kinds and admissibility

| kind | may carry | admissible output | never |
|---|---|---|---|
| TIMING | the switch under test; no count/census/class/host-pool/block/ring-book-check/COZ switch | ms/frame at matched draws vs another TIMING arm | — |
| COUNT | count switches; `expect_lines` required | proportions, MB, counts | any ms/frame (census-only cost +13.4 ms on ce2d6f27a, +5.6 on 08b35f3eb) |
| CHECK | the check mode; `check.reached` + `check.zero` (`count` among `of`) | "0 among N>0" with the hook reached | a zero with N = 0 or an unreached hook (= NOT REACHED, a failure) |
| COZ | `VICTORY_COZ=<region>` (+ dose); `coz_role` region / null | a causal ranking under sec 7 controls | a ms credit; a ranking without the controls |

**Rules.** A speed claim needs a TIMING arm pair at matched draws, OK post-checks, a known A/A spread, and the user's
picture check. **No claim that a fix will lower frame time, and no priority ranking of fixes by frame-time effect, is
admissible from bytes or summed-thread ms alone: it needs a COZ experiment for the region the fix speeds, at the same
fixture and draw band, against a COZ-off control in the same session, with the bench's A/A spread known. After the fix is
built its real TIMING A/B is still required: Coz ranks, TIMING confirms.**

## 6. Session flow (one question)

1. `ledger.py seen ...` + WORKBOARD grep (judged already?). 2. Write the recipe (question, band, order, thresholds).
3. `lock wait-idle --gate 25 --owner MAX`. 4. Per order item: `bench.py preflight` -> `bench.py run --arm X` (refuses
out of order; VOID runs are repeated). 5. `bench.py compare` (or `coz analyze`), read the refusals first.
6. `--record --board`; ask the user for the picture check before calling a win.

## 7. COZ (causal profiling) in the bench

Sources: `ZEROCOPY-COZ-1.md`; commit 34c540cfd on `max/coz` (`build-coz`), read only.

### 7.1 What 34c540cfd does (read from the diff)

`VICTORY_COZ=ask|prep_copy|copyback|land|desc|gpu_wait` (launch switch, unset = one relaxed load, no pause). A `Zone`
times the region and adds its time to one global `DEBT`; `pause()` at the top of five worker loops (descriptor sync
thread, card clock watch, sender, late helper, relay worker; no lock held, a test proves it for SENDS and the line lock)
swaps the whole debt to zero and sleeps it on **that one thread**; `OWNER` (last charger) skips its own debt. The frame
line prints `causal profiling per frame (VICTORY_COZ=r): X ms in the region itself; other threads took P pauses for it,
asking A ms and sleeping S ms ...; O ms still owed`. Estimator stated in the code: frame ms with COZ on minus off at matched draws.

### 7.2 Where it differs from Coz (each blocks a ranking; all I_Lim)

- **D1 one sleeper per debt.** Coz delays **every** other thread by the region's time; here the first thread to reach a
  pause point takes the whole debt. So it is not a virtual speedup; "on - off" mixes contention relief with a delay
  injected into whichever worker paused, which may be the sender or relay the frame waits for (the code's own limits
  section admits this). The note ZEROCOPY-COZ-1 says "pause all OTHER threads"; the code does not. Fix: Coz's global
  delay counter + a per-thread local counter; each thread sleeps (global - local) at its pause point.
- **D2 no speedup sizes**: always 100 %, so no dose-response. Fix: `VICTORY_COZ_SPEEDUP=<pct>` (delay = pct x d), ideally
  live (`set_switch`) so doses are ABAB inside one launch, which also removes the launch spread from the comparison.
- **D3 single OWNER**: parallel executions (`run_job` on helpers) overwrite it; earlier chargers can sleep their own
  debt; the debt is thread-summed. The per-thread counters of D1 fix this.
- **D4 title threads are never delayed**: regions competing with title CPU threads show a smaller answer (the code says
  so). Possible later at our HLE entry points (I_Lim, not hardware).
- **D5 no null region**: add `VICTORY_COZ=none` (accepted, never charged), else use a region shown to charge 0 here.
- **D6 timer granularity**: debts < 0.2 ms are carried; sleeps round up to ~1 ms. The bench refuses slept/asked > 1.5.
- **D7 `gpu_wait`** is card time: its answer is headroom and may be negative; never ranked with CPU regions.
- **D8 progress point**: the frame line (Meter) and the pacing line come from the submitting/presenting path, which has
  no `pause()` call site, so the progress clock is not paused directly (good); the bench still requires both clocks to agree within 3 %.
- Recommended complement (small code): **slowdown injection** `VICTORY_COZ_SLOW=<pct>` (sleep pct x d inside the region on
  its own thread): sensitivity k = frame-ms added per ms inserted, exact for delays, needs no all-thread pause, gives a
  dose-response for free; a region with k ~ 0 is headroom. Speed-up equals slow-down only under local linearity, so the
  fix's TIMING A/B stays mandatory.

### 7.3 Region coverage for today's questions

| question | 34c540cfd | status | to add (COPY-TIME part in 3391a11b1, `prepsplit.rs part::*`) |
|---|---|---|---|
| guard asking walk | `ask` = `watch::kernel_written` (kernel write-watch asking only) | partial | `ask_guard` + `ask_rest` = ASK_GUARDS, ASK_REST (ASK_KERNEL = `ask`) |
| refresh reads | none (`prep_copy` is the send/upload side: `send::prepare`, `take`, `run_job`) | missing | `refresh_read` = READS (+ BUFFERS copies/fills, STALE lookups) |
| submitting thread's wait on fanned-out work | none | missing; a wait is not a speedable region | speed the work waited on: `fan_work` on wide-pool / landing-pool job bodies; FAN_WAIT stays a measured part |
| texture hashing / detiling (front flush) | none | missing | `tex_hash`, `tex_detile` = TEX_HASH, TEX_DETILE |
| guard faults / guards lock | none | missing | `guard_fault` (fault handler body); `guards_hold` (critical-section hold, not the wait; LOCK_GUARDS measures the wait side) |
| copy-back / landing | `copyback` (`Host::card_back`), `land` (`RelayBack::merge`) | covered | pause points on count-batch's landing-pool helpers |
| descriptor work | `desc` = `descriptor::sync_heaps` (heap-scan thread) | partial | `desc_table` = table writes on the submitting thread (14.4 us/draw) |
| GPU wait | `gpu_wait` | special (D7) | — |

The 16 COPY-TIME parts (FAN_WAIT, ASK_KERNEL, ASK_GUARDS, ASK_REST, STALE, READS, LOCK_JOURNAL/GUARDS/RANGES/COPY/
TEXTURE/MAPPING, BUFFERS, TEX_HASH, TEX_DETILE, REFRESH_REST) are already exclusive-time guards (`copy_part(p)`) on the
submitting thread. The cheapest complete coverage: one generic region `part:<name>` charged from the PartGuard's
**exclusive** time (no double charge when parts nest), lock-wait parts excluded from speedup (Coz speeds the holder, not the waiter).

### 7.4 Porting 34c540cfd onto max/count-batch (not done here)

- The histories are **unrelated** (no merge base: `max/coz` has 249 commits from one root, `max/count-batch` 69 from
  another), so no cherry-pick: a patch apply. Read-only `git apply --check --cached` of the commit against count-batch HEAD (e8b0eae95):
  `coz.rs` (new), `lib.rs`, `descriptor.rs` (2 hunks), `watch.rs` (+110 lines) and all 10 `host.rs` hunks (offsets +3 to
  +306) apply; **`host/send.rs` fails**: in `prepare()` count-batch inserted a read-census guard
  (`readcensus::with_kind(Kind::Send)`) before `let began` (place the Zone after `began`), and the test-import hunk
  (`ID3D12Fence`) is already present on count-batch (drop it).
- `build-count-batch` has an **uncommitted `watch.rs` change** right now (someone's live work): port in a fresh worktree.
- Semantic gaps after the textual port: threads added on count-batch (wide-pool and landing-pool helpers, entry burst,
  census fan-out) have no pause point; COPY-TIME parts are not regions; check the Meter hunk (+306) prints beside the
  frame line; D1-D3 and D5 above; verify no nested Zone of one region double-charges (`prepare` inside `take`, chunked `run_job`).

### 7.5 Controls (all required before a ranking; `coz_analyze`)

- **C1 COZ off**: no Coz line, zero pauses; the OFF arm is the TIMING baseline of the same exe in the same session.
- **C2 null region**: charged 0 ms, 0 pauses, frame ms inside the A/A 95 % prediction interval of the OFF runs.
- **C3 dose-response**: >= 2 non-zero doses and an implementation that supports them; 34c540cfd does **not**.
- **C4 progress point**: presenting thread never pauses (code fact per commit); debt drained (owed <= one frame of
  region time); slept/asked <= 1.5; pacing vs frame line within 3 %.
- **C5 A/A**: >= 2 OFF runs (or `--aa-sd`).
- Implementation flags per commit (`COZ_IMPL`): 34c540cfd = all_threads_delayed false, speedup_sizes false,
  per_thread_debt false, null_region false. With these the bench prints each region as an **UNRANKED contention probe**
  (raw OFF - ON with CI) and refuses the ranking with the reasons.

### 7.6 Estimator

With a conformant implementation: virtual frame ms(s) = ms_on(s) - delay inserted per frame (the same for every thread);
saved(s) = ms_off - virtual(s); removed(s) = s x region ms/frame; causal fraction c = slope through the origin of saved
on removed over the doses; causal ms/frame = c x region ms/frame. CI: bootstrap over OFF runs and region runs (lines
inside), plus N(0, aa_sd) per run. Ranking by causal ms/frame, `=` marks overlapping CIs (ties). Self-test truth:
ask (4 ms region, fully causal) and prep_copy (8 ms region, 25 % causal): the bench ranks ask 3.45 [2.93, 3.91] above
prep_copy 1.53 [0.98, 2.04], although prep_copy has twice the thread time.
Session (`coz plan`): `off, coz:R1@d, off, coz:R2@d, ..., coz:null, off` with OFF between every COZ run.

## 8. The prototype

`tools\bench\bench.py`: `preflight`, `run` (+ `--dry-run` = preflight only), `analyze`, `compare [--record] [--board] [--aa-sd]`,
`coz plan|analyze`, `resolution`, `--self-test`. Reuses: `eye.py start/stop` (fresh save, launcher, recorder start/stop),
`eye.game_names`, `rec.py --json status`, `lock.py status --json` / `wait-idle --gate` / `release`, `ledger.py
ingest-run / verdict`, ab.py's matched-draws model. Writes only `tools\bench\sessions\`, `journal\`, `results.jsonl`
(and the ledger / board only with `--record` / `--board`). Recipes: `recipes\aa-still-loadin.json` (first A/A session),
`recipes\coz-still-loadin.json` (placeholders until Coz is ported; preflight refuses it now).

**Tested** (self-test, 101 checks, plus one live read-only preflight): recipe rules (count switch in a TIMING arm, RING_BOOK=check,
AABB, short SHA, no band, COUNT without its line, COZ without region); settings bytes (LF, BOM, skipped value, missing
switch; today's real file passes); exe (wrong hash, stale commit in bytes, dirty tree, HEAD mismatch, release older than
commit, source newer than release, with a fake git); machine (game, GAME-LOCK, BUILD-HOLD, cargo, lock slot, recorder,
disk, RAM); order and VOID re-run; the four real logs (exact numbers, emulator commit, post-checks OK, pressure ON from
the prior transition, critical mode); real-log must-fails (count vs timing refused, arms swapped -> VOID, commit mismatch
-> VOID, no journal -> VOID, a window over the load-in -> VOID); synthetic bad runs (drifting draws 2369-7317, missing env
switch, skipped settings, unset settings file, missing expected line, pressure starting in the window, stale emulator);
journal (keys in world, position, camera, failed teleport, port gap, camera invalid, clock); CHECK (0 among 0, not
reached, non-zero); compare (resolved, A/A, provisional, mode mismatch, draws mismatch); COZ (plan, 34c540cfd refused,
conformant ranking recovered, no null, no A/A, null moves ms, debt pile-up, single dose, frame-line parse); ledger commands
built; board append on a temp file (also when the board ends without a newline: today the first append glued onto the last entry and was fixed by hand).
**Not tested**: `run` end to end (never executed, by brief): the control-port calls (`get_camera` / `set_camera`,
`time_of_day` via `list_switches` format, the `get_stats` draws field name), the `lock wait-idle --gate` token parsing,
eye.py start from bench; the moving fixture and its per-waypoint check (not implemented); real ledger writes (commands
only); COZ on a real exe (the switch is not on the measured line).

## 9. What MAX must do to adopt it

1. `python -I tools\bench\bench.py --self-test` (expect SELF-TEST OK, 101).
2. Put the clock address file (`mod-addresses.local.txt`, W root copy) beside each run folder the launcher points
   `VICTORY_MOD_ADDRESSES` at (`<run folder>\mod-addresses.local.txt`); keep `time_scale` untouched.
3. Add eye-queue entries for each arm (`eye_test`), fill recipes with the full SHA256, commit and worktree.
4. First session: `recipes\aa-still-loadin.json` (OFF/OFF2 x3, ~50 min) to measure the launch spread; one supervised
   launch first, reading the journal, to confirm the port fields named above.
5. Decide the memory policy: measure in the critical mode (all arms there, as today) or free RAM first; the bench refuses mixed modes.
6. For Coz: port 34c540cfd in a fresh worktree (7.4), fix D1-D3 and D5 (+ the slowdown mode), add the COPY-TIME
   `part:<name>` regions, fill `COZ_IMPL` for the new commit, then run `coz-still-loadin.json`.
7. Results: `compare --record --board`; never quote a COUNT or COZ arm's ms as a speed.

Labels: launch-to-launch spread U_Lim (A/A will measure it); whether the world streams around a teleported player whose
camera stayed behind U_Lim; weather control I_Lim; per-frame times absent from the log I_Lim; Coz D1-D7 I_Lim.
No kit text is used in this note or the code.
