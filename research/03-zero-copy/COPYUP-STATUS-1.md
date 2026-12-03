# COPYUP-STATUS-1 (MAX-agent, 2026-12-01 23:2x): beside2 exe, ask-cheap state, beside2 A/B prepared

Area: COPY UP (title memory -> card upload path). The named cost is write-watch ASKING: 2.0-2.2 ms
median of the 4.1-4.8 ms the submitting thread waits (CRIT-OTHER / CRIT2, WORKBOARD 11:3x-13:0x).
Nothing in this note was run in a game; no GAME-LOCK, no recording, no ledger row, no push.

Read for this: PROJECT.md, CLAUDE.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md, WORKBOARD tail and
the BESIDE / ask-cheap / CRIT-OTHER lines, COPYUP-PULL-1.md, BESIDE-FIX-3.md, BESIDE-FIX-REVIEW-2.md,
ASKP-REVIEW-A/B.md. Code graph: `perf::ALL` / `perf::find` / `parse_change` / `titlewrite::asked_for!` /
`ab::presented` read in the worktree (lines below). Kit: nothing new (host-only; CP-A25 / WT-A1 stand,
per BESIDE-FIX-3's map). Exa: not used - no host or driver question arose.

## 1. max/beside-fix2 release exe (task 1)

- Branch `max/beside-fix2`, head **30baf0595**, worktree `build-beside2`, clean at build time.
- Build (one slot, tools\lock): `cd build-beside2 && python -I W\tools\lock.py run --kind build
  --owner beside2 -- cargo build --locked --release -p victory --features diagnostics -j 4`
  -> exit 0, 1m59s, log `W\beside2-build.log` (20 warnings; the three in watch.rs are unused-import
  lints at lines 4556 / 4605 / 5717 in `protect_alias` / `unguard`, far from every hunk of the diff,
  so pre-existing; the base was not rebuilt to compare). **`--features diagnostics` is required**: the two switches are read through
  `crate::ab` (`VICTORY_AB`) only under that feature (titlewrite.rs `asked_for!`), and
  `ab::presented` is itself `#[cfg(all(windows, feature = "diagnostics"))]` (queue.rs:1216).
  Verified in the binary: the diagnostics-only string "submissions' write-watch askings per frame"
  (host.rs `split_line`) is present.
- Exe: `build-beside2\target\release\victory.exe`, 19,288,064 B,
  **sha256 4e831c40fd400ad896e8187747ea37ce9df1a13c3d293c72cb7581475f4e2140**;
  `victory --version` -> `victory 0.1.0`.
- Staged rig: `rel045-dev2-check\beside2\play-coolfox\victory.exe` (byte copy, same sha256) with
  launcher + presets + early seed + D3D12 folder + unified-read-blocks.txt; settings file
  comment-only (3c). `sha256sum` of target and staged copy agree.
- check: `python -I tools\check.py build-beside2 --base 4d97b1b0d` (brief's "--base C" was garbled;
  4d97b1b0d is the branch base) -> line below, quoted whole:
  `- 23:20 CHECK build-beside2 30baf0595 vs base 4d97b1b0d: unified_back 6/0; keep_left 0/0; shadow
  87/0; inplace 9/0; replan 1/0; lock 138/0; reuse 0/0; NO NEW FAILURES; log
  check-logs\20261201-231133-build-beside2.log`
  (the run sat queued behind a game process for a while - memory under the 2 GB floor - then took the
  seven groups above; log 79,882 B.)

## 2. max/ask-cheap: state (task 2)

- **Reviewed, fixed, read, built, and already measured at the shop front.** No new review is owed
  before a run. Nothing was built unreviewed.
  - Base 4d97b1b0d; commits 06dad0804 (ask_once_gap), 5608523ed (heap_ask_lines), 0a1dc1c8c
    (submit_parallel), **59a94af2e** (review fixes: ask_rest joins once, line-run cap, no threads
    for tiny runs, a panicking part loses nothing).
  - Two independent Sonnet reviews 14:11-14:13 (ASKP-REVIEW-A contract/data loss: OK TO RUN, no
    P0/P1, 4 P2 incl. P2-3 the panic that 59a94af2e fixes; ASKP-REVIEW-B tests/cost: OK TO RUN,
    singles first, 3 P1 cost items). MAX read the diff at 14:38 (WORKBOARD 2176); check clean.
- What it changes: three live switches, all first choice off = old path -
  `VICTORY_ASK_ONCE_GAP_KB` (default 8192; joins a submission's askings across a smaller gap),
  `VICTORY_HEAP_ASK_LINES` (0; heap rounds ask only the lines not already known),
  `VICTORY_SUBMIT_PARALLEL` (0; spreads one submission's askings over threads). All three cut the
  number/length of `GetWriteWatch` calls (the asking) - not the copy-up bytes.
- Measured 15:31 (shop, one launch per arm, diag exe): gap 512K @256 -0.46 ms [-0.90,-0.08] (drift
  flagged), @32 unusable; gap 2M 32 -0.55 / 256 +0.33 noise; unknown lines -0.14/-0.14; 8 threads
  +0.22/-0.16. **NOT SHIPPED; heavy spot never run** (there is no heavy exp-askx-*.json).
- Staged exes: `rel045-dev2-check\askp\play-coolfox\victory.exe` sha256 4013cbc2f3145a56... and
  `victory-lean.exe` 6294195686fddd1c... (mtime 14:37). **Discrepancy to settle:** WORKBOARD 2176
  names the exes as `e435ddcd12f2` (diag) / `6062674e` (lean); neither prefix matches the staged
  files. Confirm which build is the reviewed one before any heavy arm.
- If a heavy arm is wanted: one more exp file (askx heavy 256 / 32) in the askp rig, same shape as
  exp-askx-gap-256.json. NOT written here (out of this brief's scope). A join with beside2 would
  need care: both branches touch watch.rs.

## 3. The beside2 measured A/B, prepared and NOT run (task 3)

### 3a. Files (all pass ab.py's `normalize`; none run)
| file | lists | WC_NO_BACK | spot | VICTORY_AB |
|---|---|---|---|---|
| `tools-ab\exp-beside2-shop-256.json` | 256 | 2 | shop (-2029.14, -5326.99, 5.98) | 20 s, STORE+COPY |
| `tools-ab\exp-beside2-shop-32.json` | 32 | 0 | shop | 20 s, STORE+COPY |
| `tools-ab\exp-beside2-heavy-256.json` | 256 | 2 | heavy (-2058.0, -5257.83, 5.99) | 20 s, STORE+COPY |
| `tools-ab\exp-beside2-heavy-32.json` | 32 | 0 | heavy | 20 s, STORE+COPY |
| `tools-ab\exp-beside2-control-shop-256.json` | 256 | 2 | shop | none = shipped off path |

Common: rig `rel045-dev2-check\beside2`, pinned save `bvh-runs\data-9376` (fresh copy per run),
clock 12, on foot, gameplay camera, warmup 20 s, discard 4 s, teleport + 500 ms walk each phase,
12 guard phases x 20 s, record true (recorder on), stop 10 min / min_draws 1000 / max_sample_ms 2000.
Generator kept at `tools-ab\gen-beside2.py` (re-run it after editing, it rewrites all five).

### 3b. Why VICTORY_AB and not ab.py's per-phase switches (the one design constraint)
The branch has **no live registry entry** for either switch: `perf::ALL` holds 87 `Live`s and neither
`store_beside` nor `copy_beside` is among them; `modmenu::parse_change` falls through to
`perf::find(other)` and refuses anything else (`requests_and_refusals` test pins exactly that for
`VICTORY_RELAY`). So ab.py's `set_switch` would abort at the first phase, and there is no way to
drive the pair through the control port.
`VICTORY_AB=20,VICTORY_STORE_BESIDE,VICTORY_COPY_BESIDE` makes the exe turn the four combinations
itself, one every 20 s, **first window all off** (ab.rs: bit n on in phases whose number has bit n):
0 = off, 1 = STORE, 2 = COPY, 3 = both, then again. Naming them also turns BESIDE_COLD on, so the
in-run "off" arm carries the in-flight loads - which is why the control launch (no VICTORY_AB) exists.
If MAX wants per-arm ab.py rows instead, the alternative is a ~20-line harness commit adding two
`Live` entries in `perf.rs` (`store_beside`, `copy_beside`) and reading them in
`titlewrite::copies_on/stores_on`; NOT done - it is unreviewed code and would need its own review,
check and rebuild, and MAX must read the diff first (CONDUCTOR 6).

### 3c. What was changed in the rig, and why
Copied from `rel045-dev2-check\exp2-patches` (the exp2 measurement rig), then:
1. `VICTORY_CONTROL=1` (the release launcher has 0; ab.py needs the port; every A/B rig sets 1).
2. `victory_gpu::ab=info` appended to the last `VICTORY_LOG` list - without it the `A/B phase` lines
   are filtered out by the `warn` base and the run answers nothing.
3. the `MANGROVE_SETTINGS_FILE` default line (as the c3 rig has), pointing at my-settings.txt.
4. `my-settings.txt` holds **no VICTORY_ line on purpose**: the launcher applies that file AFTER the
   launch block ab.py writes in front of its EXE line, so a line there would override the experiment
   (the 11:4x trap, WORKBOARD 4j). Every value lives in the exp file's `launch` block; CRLF endings.
5. NOTE: the exp2-patches launcher does not use the `l256` launch argument; lists come from
   `VICTORY_LATE_WAIT_LISTS` in each exp file (set there). Default is 32.

### 3d. How to judge (written into every exp file's notes)
- `victory.log`, per arm: `A/B phase N bits X on [..]: F frames, mean M ms, median m, p90 p, D draws
  a frame` - ~4-5 arms per combination per launch at 20 s (~16 windows per ~5.5 min launch); compare at matched draws.
- the 5 s frame lines inside each 20 s window (timestamps): preparing / copy-back / copy-back wait,
  and the submitting thread's split (`split_write_watch_ms` is the asking itself, `split_lock_wait_ms`,
  `split_flight_wait_ms`) - thread ms first, frame as a bonus (BESIDE-FIX-REVIEW-2 s.10).
- `the title's writes beside the guards ...` lines (cumulative, every 5 s once non-zero): per-arm
  deltas of stores / not understood / full, told-though-unchanged > 0, refusals by reason, longest put
  hold (< 1 ms bar), longest tell waits.
- **VOID gates**: env.txt lacks VICTORY_AB; no `A/B phase` lines; bits 1 and 2 never on; a window
  with bits 0 not first; no beside line, or its stores stay 0 from the first STORE window on (the
  switch never reached the code); a cutscene aborts.
- Must-fail controls (a)-(g) of BESIDE-FIX-REVIEW-2 s.10 are unit-test / planted-site controls, not
  this run; (a)-(g) are not satisfied by a clean game run.

### 3e. Suggested order
1. `exp-beside2-shop-256.json` - the spot where the 2.0-2.2 ms was named.
2. `exp-beside2-heavy-256.json` - the heavy spot was never run for the asking either.
3. `exp-beside2-shop-32.json` / `-heavy-32.json` only if 1-2 say something (copy-all, WC_NO_BACK=0).
4. `exp-beside2-control-shop-256.json` - shipped off path, no VICTORY_AB; its only job is the price of
   naming the switches on the off side. Not before 1.

## 4. Contract map (unchanged from BESIDE-FIX-3; the exe is that branch)
| Rule | Standing | Drawn on by |
|---|---|---|
| WT-A1 (no wait in a store) | not exact with tells on (tells wait on views / told ranges), counted | tell-wait maximums on the beside line |
| WT-A9 / MEM-A16 (a page at several addresses) | kept; more than 8 views = NoPage | refusals by reason |
| WT-A22 (DirectStorage by page number) | SILENT, untouched | not looked at in these runs |
| CP-A25 (bytes before the submit are in the submission) | kept; P1-D/P2-E closed with must-fail tests | the tests, not the run (a ns window cannot be seen) |
| LD-A1 (copy-back loses nothing) | kept in copy-all / WC_NO_BACK=2; broken and pinned in keeps-stores modes | the structure-builder line must be absent (0.4.5-exp2 config is not in the limit) |

## 5. Not done / open
- No game run, no count, no A/B: everything here is prepared and gated on MAX reading the diff.
- ask-cheap exe prefix mismatch (2) and the heavy arm still unrun.
- No live registry entry for the two beside switches (3b): a run driven by ab.py's phases is not
  possible today; the A/B as written uses VICTORY_AB.