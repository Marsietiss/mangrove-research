# DLSS-STALL-FIX-1: move DLSS's cold kernel compile off the frame path (branch max/dlss-stall)

Agent DLSS-STALL-FIX-1 (Sonnet 5.5), 2026-12-06 19:xx. No game launched, no exe built. Worktree `W\build-dlss-stall`, branch `max/dlss-stall` from integration a48f2047c. Labels: MEASURED (in STALL-STACKS-1 / on disk), CODE (read in the source), EXA (an official doc, read from the offline Streamline mirror `ref\api-docs\Streamline\docs`), GUESS. Limits: H_Lim / I_Lim / U_Lim as in CLAUDE.md.

Sources: STALL-STACKS-1.md (the finding), the code at file:line below (graphify-code was not used: the finding already names the functions and I read them in the worktree; graphify-notes / kit not used: host-only question; Exa not used: the offline Streamline programming guide answers the one NVIDIA-behaviour question I had, thread safety, and AGENTS.md says Exa MCP is down).

**Contract:** host-only. Nothing the title can see changes: no title call, no title memory, no title-visible ordering (the prewarm uses our own host device, our own stand-in textures and a viewport of its own; the title never learns of it). No CP / GX / LD / MEM / WT rule is kept or broken by it; I named none because none applies (not checked in the kit: the brief says it is not needed).

## 1. What was built (4 parts + 1 config; all off by default except the log line and the dump depth)

| # | part | switch | default | where |
|---|---|---|---|---|
| 1 | stall dump walks 96 frames, not 40 | none (the dumper runs only with `VICTORY_STALL_STACKS`) | n/a | `victory-loader`: `stall.rs` `DUMP_FRAMES = 96`; `stacks::frames_up_to`; `crash::unwind_capped`. The crash report's cap stays 40 (`MAX_FRAMES`, test `the_dump_walks_deeper_than_a_crash_report`) |
| 2 | DLSS prewarm | `VICTORY_DLSS_PREWARM=1` (launch), `VICTORY_DLSS_PREWARM_OUTPUT=WxH` (launch, default 1920x1080) | off | `victory-gpu`: `streamline/dlss_stall.rs` `start` / `prewarm`, called at the end of `streamline::device_made` |
| 3 | narrowed DLSS state lock | `VICTORY_DLSS_CALLS_NARROW=1` (launch) | off | `dlss_stall.rs` `Held`, `held()`; `streamline.rs` `calls_held()` and `record_frame` |
| 4 | slow-call log line | none (reads a clock) | on | `dlss_stall::timed` / `note`: target `victory_gpu::streamline`, info: `DLSS: a call took over 250 ms ...` with fields `call` and `ms`; at most 64 lines per call name |
| 5 | launcher config | (conductor) | | section 5 |

Off = the old path: with `CALLS_NARROW` off `Held` is the old `calls()` guard (the sequence lock is not taken, `release()` does nothing; test `not_narrowed_is_the_old_guard`); with `PREWARM` off `start()` returns at its first line. Part 4 adds a clock read around four library calls and one lock wait (CODE; no behaviour change).

## 2. What CALLS protects (CODE, `streamline.rs`; the invariants I kept)

`static CALLS: Mutex<Calls>` (streamline.rs:334). Holders, all in one process, threads: the title's list translators (`victory-list-N` via `upscale` -> `record` -> `record_frame`), the present path (`present_begins`, the present-end marker code, `resizing`), `upscaler_destroyed` (title thread), `set_dlss_mode` (mod menu / F-keys thread), `upscale`'s "DLSS is off" branch, the `check` command.

State in `Calls`: `history` (`SrHistory`: which frame the temporal history belongs to; decided at the start of `record_frame` and set at its end), `optimal` (the cache of `slDLSSGetOptimalSettings` answers), `last` (mode / sizes of the last options; decides `changed` and the reset flag), `framegen_on` / `framegen_times` / `simulating` (the present path), `turn` / `used` / `retired` (`dlss_mode` viewports, `free_resources` of old ones).

What the lock was used for, in two kinds:
- **I1 (state):** read-modify-write of those fields by one holder at a time. `record_frame` reads `history`, `turn`, `last` near its start and writes `history`, `last`, `used` at its end, so another upscaling must not run between (two threads would both see the old history / last).
- **I2 (the library):** Streamline calls are one at a time across the upscaling and the present path. EXA: `slEvaluateFeature` and `slGetNewFrameToken` are "NOT thread safe"; `slDLSSSetOptions` options are one set per viewport that the next evaluate reads (so SetOptions -> SetConstants -> Evaluate of one upscaling must not interleave with another's); `slSetConstants` / `slSetTag*` are "thread safe" (ProgrammingGuide.md); `slDLSSGetOptimalSettings` and the PCL / DLSS-G calls are not stated (U_Lim: not assumed thread safe). The code comment "(its present shares this lock and Streamline with the upscaling)" says the same (streamline.rs:1520).

**What I narrowed, and what I did not.** Narrowed (`VICTORY_DLSS_CALLS_NARROW=1`): every holder that calls Streamline or writes the state takes a second mutex `SEQ` first, then `CALLS` (one order; no cycle). `record_frame` lets go of `CALLS` (not `SEQ`) around `slDLSSGetOptimalSettings`, `slDLSSSetOptions`, and `slSetConstants` + `slEvaluateFeature`, and takes it back after. Other holders cannot run in those windows because they wait at `SEQ`, so I1 and I2 both hold: the state read before a call is the state found after it (test `no_update_is_lost_across_a_release...` loses nothing with `Held`, and its control without `SEQ` does lose updates). Only a *reader* that does not call Streamline (`set_dlss_mode`'s read of `optimal`, the check's size list) takes `CALLS` alone, and gets in during a call.

**I did not (cannot, I_Lim) narrow the sequence itself:** `SetOptions -> SetConstants -> Evaluate` must stay one at a time (I2, EXA), so the thread that waits behind a cold evaluate (list-6 in the stall) still waits, and the present path still takes `SEQ` for its Streamline calls, so it waits too. **Therefore part 3 is not expected to shorten this stall** (GUESS, from the code): the second list needs the same DLSS feature, and the JIT has to run once before any upscaling can complete. Its gain is only that the menu / check readers and lock-free state users do not freeze behind a slow call. Label: I_Lim (our single Streamline sequence); H_Lim not claimed; a per-viewport sequence or a separate lock for the one-time feature creation is U_Lim (not known whether Streamline allows two viewports' evaluates at once; the guide says "NOT thread safe" without scope).

## 3. The prewarm: what it does and what is not known

`dlss_stall::prewarm` (thread `victory-dlss-prewarm`, started at the end of `device_made` when DLSS is ready and the switch is on):
1. waits for the host (`host()` returns when the device creation that is calling `device_made` returns),
2. makes small stand-in textures (render = asked mode's size of the output, default output 1920x1080: about 40 MB),
3. under the same lock the upscaling uses (`held()`, state let go of where narrowed): `slDLSSGetOptimalSettings`, `slDLSSSetOptions` on a viewport of its own (`0x00D15500`, never one of the title's `1 + turn`), `slSetConstants`, `slEvaluateFeature` on a list of ours, run synchronously with `execute_sync_internal`, then `free_resources` for that viewport. It uses none of the `Calls` state (no `history`, `last`, `used`, `optimal`), so the title's first real upscaling decides exactly as before.
4. logs `DLSS prewarm: ...` lines with the result and the time.

The existing `victory upscaler-check --device` path already runs DLSS this way on stand-in textures (three rounds, `check_run`), standalone; the prewarm reuses that recipe (CODE). Which call does the kernel compile is **U_Lim** (STALL-STACKS-1: the stack was cut at 40 frames). I therefore do the whole sequence including the evaluate, not only the optimal-settings query. A query-only prewarm would very likely not help (GUESS: the 1.1 s between the `getOptimalSettings` warning and the first cache file says the compile is after it).

**Not known / risks (all U_Lim, unverified, why the switch is off):**
- Whether the kernels the stand-in feature compiles are the same ones the title's feature needs (a different output size, the title's own mode / preset, or HDR / auto-exposure flags may select other kernels). The default output size is a guess; `VICTORY_DLSS_PREWARM_OUTPUT` sets it, e.g. the output of the title's first upscaling in the log (`DLSS: slDLSSGetOptimalSettings` line).
- Whether the compile lands in the compute cache (the driver's, `%APPDATA%\NVIDIA\ComputeCache`, or `CUDA_CACHE_PATH`): the prewarm helps only if the title's feature then loads compiled kernels from it. STALL-STACKS-1 shows the cache gets 11 new files at the stall (MEASURED).
- `dlss_window::hold()` (`VICTORY_DLSS_WINDOW_HOLD=1`) covers only `slSetD3DDevice`, not feature creation (CODE, streamline.rs:787); so with the prewarm NGX / CUDA may reserve address space inside the title's window at a different time than before (earlier, while the title makes its heap), the Darner finding that `dlss_window.rs` documents. I did not take the hold in the prewarm: it would stop the title's own reservations for the 10 s of the compile. Watch the memory lines of the run.
- The prewarm runs from a worker thread during the title's load (`host.new_list()` and `execute_sync_internal`, documented deadlock-safe from list workers); it was only tested standalone before. If the title's first upscaling arrives while it runs, the title waits for the lock for the rest of the compile, which is no worse than the old path (same lock, same compile).
- CPU: 10 s of compile on one thread while the title loads (competes with load threads, GUESS: small).

## 4. The one run arm (for MAX; not launched here)

Exe: the next train exe containing `max/dlss-stall`. Arm = the measured config of the 18:50 stall run (the stages of its arm), plus `VICTORY_DLSS_PREWARM=1`, `VICTORY_DLSS_CALLS_NARROW=1`, `VICTORY_STALL_STACKS=5`, and `CUDA_CACHE_PATH` = a **new empty folder** (cold by construction; no `CUDA_CACHE_MAXSIZE` needed for a single run). End at the first frame line after the scene change (~60-75 s), `STOP-RUN`.

Lines that answer (victory.log, ANSI stripped; Grep `DLSS`):
- `DLSS prewarm: one throwaway upscaling on stand-in textures` (`result=Ok(())`, `freed`) and `DLSS prewarm: done ... ms=` at about the time the device is made (~15-25 s after launch, well before the story load): ms of about 10 000 = it compiled there. Its own `DLSS: a call took over 250 ms` lines with `call="prewarm slEvaluateFeature"` (or `SetOptions` / `GetOptimalSettings` / `SetConstants`) **name the call that compiles**: that answers the U_Lim of STALL-STACKS-1.
- At the story point (the line `a sample mask that leaves samples out` +1-2 s) **no** `DLSS: a call took over 250 ms` line for `slEvaluateFeature` / `slDLSSSetOptions` / `record_frame: wait for the DLSS lock`, and no gap over 4 s between frame lines. Present = the prewarm did not help (different kernels, or the cache did not take them): then the stall dump (96 frames) names the call and the new `call=` line names it again.
- 11 files in the new `CUDA_CACHE_PATH` folder, dated at the prewarm time, none at the story point.

One arm answers "does the prewarm move the compile off the frame path". If it does, the controls are cheap and in the same sitting: the same arm with only `PREWARM=0` (expect the 10 s stall again, now with the call named), and a second launch on the now-warm folder (F1, section 5: no stall without the prewarm either).

## 5. Launcher config (NOT edited by me; for the conductor), the two lines for the rig launcher

```
set CUDA_CACHE_PATH=W\rel045-dev2-check\cause-b1-rev\cuda-cache
set CUDA_CACHE_MAXSIZE=4294967296
```
(R = `rel045-dev2-check\cause-b1-rev`, per FIND.md; a stable folder under the rig, 4 GiB.) F1 caveat from STALL-STACKS-1 stands (U_Lim): whether the DLSS compile uses `CUDA_CACHE_PATH` at all is not known; the arm's "11 files in the folder" check answers it. The prewarm and the cache setting are independent: the cache keeps a warm launch warm, the prewarm moves the first (cold) compile out of the frame.

## 6. Tests (module tests only, through `tools\lock`, owner DLSS-STALL-FIX-1)

Both through `tools\lock run --kind test --owner DLSS-STALL-FIX-1` (slots granted 19:11:42 with no wait; logs `logs\dlss-stall-test-loader.txt`, `logs\dlss-stall-test-gpu.txt`); no warning from my files:
- `cargo test -p victory-loader --lib stall`: 6 passed, 0 failed (`the_dump_walks_deeper_than_a_crash_report` new; `the_dump_reads_another_threads_stack` runs the changed `frames_up_to` path and passes).
- `cargo test -p victory-gpu --lib dlss_stall`: 6 passed, 0 failed: `the_switches_are_off_by_default`, `the_prewarm_size_reads_or_falls_back`, `a_call_is_slow_above_250_ms_and_a_name_logs_a_few_times`, `not_narrowed_is_the_old_guard` (off = old guard), `narrowed_lets_readers_in_and_keeps_other_callers_out`, `no_update_is_lost_across_a_release_and_a_naive_release_loses_them` (the test that must fail without the invariant: its control, the same dance without `SEQ`, loses updates, so it can fail; with `Held` none is lost).
- Not run: full check.py, the other tests of `victory-gpu` (2,228 filtered out), any exe (brief).

## 7. What is not verified

- Nothing was run: no game, no exe. The stand-in DLSS run inside the title's process (prewarm), the title's behaviour with the narrowed lock, and the compute-cache effect are all unverified (U_Lim). The tests cover the lock protocol (the invariant that must fail without it), the switch defaults, the size parser, the slow-call rule and the dump depth, not Streamline.
- Part 3 is expected to change little for this stall (section 2); it is built because it was asked for and costs nothing off.
- Which Streamline call compiles (U_Lim until the run).
- Whether the 14:36 crash was this stall (STALL-STACKS-1 section 5, U_Lim, unchanged).
- The `present_begins` / present-end / `resizing` paths now take `SEQ` first when narrowed: lock order `SEQ` then `CALLS` everywhere; no code takes `SEQ` while holding `CALLS` (CODE, grep of `calls()` / `calls_held()` sites at the head of this branch); not exercised under frame generation.
