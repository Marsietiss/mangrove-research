# RUN-PRIORITY-1: a game run never starves behind builds (implementation sub-agent, 2026-12-03)

Problem (user): "there has to be a better approach than queuing 50 builds before the in-game tests".
`bench.py run` preflighted FIRST and refused while any cargo/rustc ran, and only took the lock gate
after preflight, so with 3-4 agents building back to back a timing run starved forever. Game runs are
the scarce resource; builds must yield to them. Built end to end, no game launched, no `bench.py run`,
no cargo, no commits. Backups: `bench.py.bak-prio`, `lock.py.bak-prio`, `lock.cmd.bak-prio`,
`s5-timing-0b51433a7.json.bak`. Coordination: BENCH-STEP edits bench.py too; I re-read each region right
before editing and made surgical changes (its step_walk / step tests / 220 checks are intact).

Labels: CODE = read/built in the tree; MEASURED = the real dummy-process test and the s5 rejudge below;
I_Lim / U_Lim per the standing rule. Nothing here is a hardware limitation.

## 1. What was built

### tools\lock.py (shared helpers + journal + watchdog + CLI)
- `suspend_pid` / `resume_pid` (ntdll NtSuspendProcess / NtResumeProcess via ctypes, PROCESS_SUSPEND_RESUME),
  `get_priority` / `set_priority` (SetPriorityClass), `empty_working_set` (psapi EmptyWorkingSet). No kill.
- `descendants(procs, roots)` and `build_pids(procs, holder_pids)`: the pids to quiet = every descendant
  of a granted lock wrapper (cargo/rustc/link/build scripts), NOT the wrapper itself (it keeps beating,
  so the slot stays alive and the build continues where it stopped on resume), PLUS every ungranted
  BUILD_NAMES process (cargo/rustc/link/...) and its descendants, reported for a warning.
- Suspend journal `locks\suspend-journal.json` (under the lock state dir): `Ctx.record_quiet`,
  `Ctx.resume_journal` (idempotent: resumes each suspended pid once, restores each lowered priority to
  its saved class), `Ctx.journal_load/save`.
- Watchdog: whenever a gate is removed (reap on a dead holder pid / 5 min no beat / time up, `release
  --token`, or `release --force`), `resume_journal` runs, so a DEAD bench's frozen builds are resumed
  automatically at the next lock call (agents poll every 2 s). Manual recovery: `tools\lock resume-all`.
- `status` shows a gate as "<owner> held for game run <purpose> (...)". New CLI `resume-all [--by WHO]`.
  Agents' foreground `tools\lock run` is unchanged: it queues while a gate is held (can_grant already
  refuses on a gate); the gate reason string is unchanged.

### tools\bench\bench.py (gate-first run, trim, count-arm priority, reporting)
- `cmd_run` order is now: **gate FIRST** (timing/check/coz) or an **EYE run hold** (count) -> quiet the
  builds -> trim working sets -> **preflight** -> GAME-LOCK -> eye start -> load -> trim again -> warm-up
  -> window -> eye stop -> **resume builds** -> release gate -> post-check. The gate is a pid-based
  `ctx.gate` beaten every 30 s by a daemon thread (not the old `wait-idle` that waited for idle first).
- Timing arm: SUSPEND every build pid (`_quiet_builds suspend=True`). If free RAM is still below
  `ram_min_free_gb` after suspending (suspended builds HOLD their RAM), resume them and wait a bounded
  time (`ram_wait_s`, default 600 s) for them to FINISH (`_wait_builds_done`, gate keeps new builds out);
  the journal records `ram_short_after_suspend` + `ram_wait` outcome (idle / timeout). Timeout -> Refuse.
- Count arm (kind count): no gate, an EYE run hold (builds keep their 2 slots), LOWER priority to
  BELOW_NORMAL (`_quiet_builds suspend=False`), restore on exit. Never suspends.
- Working-set trim (`_trim_working_sets`, MAX add-on): EmptyWorkingSet on every non-game process at
  `arm_start`, `after_load`, and every 30 s during a timing arm (`window`, inside hold_for). Skips the
  game, System/Registry/csrss/lsass/dwm/audiodg/Memory Compression/smss/wininit/services, pid 0/4 and
  the bench itself. Suspended builds are trimmed too. Journals available GB before/after each trim.
- `check_machine` / `preflight` gained `run_priority` / `builds_suspended` (default False, so the
  standalone CLI probe and every existing self-test are unchanged). Under run_priority the builder /
  held-slot / own-GAME-LOCK / BUILD-HOLD refusals are skipped (the run handles them); a real second game
  is still caught. The +3 GB RAM margin applies only while builds RUN (count arm); suspended builds drop
  it. RAM check still uses Available (ullAvailPhys).
- Reporting: `print_result` and a `game_memory` journal row now give the game's private MB and the
  minimum available GB over the window (from the log's host-free rows), so the old "game takes ~13 GB"
  constant can be corrected from data.
- Every exit path (exception, Ctrl+C, VOID) runs the finally: stop the beat, eye stop, resume builds,
  remove the hand-made GAME-LOCK (timing, only with no game), release the run hold / gate. A hard kill
  is covered by the lock watchdog.

## 2. Verification

- `python -I tools\lock.py selftest` -> **selftest OK: 133 checks** (was 124, +9: build_pids, journal
  record/resume/idempotent, priority restore, stale-gate watchdog reclaim, status text, release-resumes).
- `python -I tools\bench\bench.py --self-test` -> **SELF-TEST OK (237 checks)** (was 220, +17 prio:
  build_pids, gate-first stops a new grant, timing suspends not the wrapper, ungranted warned, journal
  active, resume once + idempotent, release-on-exception, stale-gate watchdog, count lowers/restores
  never suspends, trim skips game/System/self + journals before/after, machine-check default must-fail
  vs run_priority tolerance, suspended margin drop, count margin kept). All with a fake process list and
  a temp lock ctx; the real locks/state.json and hold files were not touched.
- REAL suspend/resume on a harmless dummy busy-loop child (MEASURED, this PC):
  running CPU delta over 0.5 s = 0.5000 s; after NtSuspendProcess = 0.0000 s; after NtResumeProcess =
  0.5000 s. VERDICT PASS (stops consuming CPU while suspended, resumes after). ntstatus 0 both ways.
- `tools\lock resume-all` CLI smoke: "nothing suspended/lowered (no active journal)" on a clean PC.

## 3. s5 draw band (MAX add-on) and rejudge

Changed ONLY `tools\bench\recipes\s5-timing-0b51433a7.json` `draw_band` [3300,4300] -> [6500,8500]
(.bak kept), source run noted in the question field. `bench.py rejudge` on s5 (MEASURED):
split run 20261203-182843 now VOID **only** on "residency mode changed inside the window
['moderate','normal','pressured']" (draws 7379 fit the new band; the draw-band VOID is gone).
n 48, ms mean 36.00, sd 1.21; **game private MB 20400** (20 GB, not the 13 GB the bench assumed);
**min available GB over window 2.94** (free MB min 3012). "no verdict changed" (it was already VOID;
the band fix removes one of the two VOID reasons, leaving residency). The residency VOID is the trim's
target: the every-30 s trim + after-load trim keep available RAM above the exe's pressured band.

## 4. Files

`tools\lock.py` (+ `.bak-prio`), `tools\lock.cmd` (unchanged, `.bak-prio` kept), `tools\bench\bench.py`
(+ `.bak-prio`), `tools\bench\recipes\s5-timing-0b51433a7.json` (+ `.bak`), `tools\README-testing.md`
(one new section), this note, one WORKBOARD line. No game, no cargo, no commits, no push.

## 5. Next steps (not blockers; the minimum is landed)

- The every-30 s trim is host-wide EmptyWorkingSet; it frees standby pages but does not reduce the
  game's own private bytes. If a timing window still crosses residency bands, the lever is the game's
  RAM (WINDOWS_BAR_MB arm) or closing apps, not more trimming. U_Lim until a trimmed timing run shows
  a single residency mode over the window.
- The bounded RAM wait (600 s) resumes builds to let them finish; a very long build could still time
  out -> Refuse (reported). I_Lim: a future option is to trim the suspended builds' commit, not just
  working sets, but EmptyWorkingSet does not release private commit.
- Count-arm priority lowering is BELOW_NORMAL (not IDLE) so builds still progress; IDLE is available
  (`lk.IDLE_PRIORITY_CLASS`) if MAX wants them quieter.
- The standalone `preflight` CLI still refuses a busy machine by design (read-only probe). A driver
  should call `bench.py run` (which gates first); if a driver loops on standalone `preflight` then
  `run`, it should loop on `run` instead. Not changed here (no driver file found in the tree).
