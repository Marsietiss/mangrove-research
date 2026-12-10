# MAX-GDKX-THREADS-1: the console's thread model vs our priority mapping (freeze 225603)

Read-only. Written 2026-11-29 about 23:55 PC clock. No code edits, no cargo, no game, no kit binaries run.
Kit: **GDKX 10.0.26100.9661 (2026.10)**, text unpack `[kit-dir:52e6d8ab]` (INDEX.txt, FILES.txt grepped first).
Kit paths below are relative to `...\full\[kit-docs-root]/` unless they start with `GRDK\`.
Code: `work\build-max-freeze` at `3b20f0cdd` (exp/max-freeze). Run: `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\20261129-225603-max-batch1-series-s-play\` plus `work\maxrun-1\freezelog.csv`.
Extends GDKX-FREEZE-1 (which covered DirectStorage's two-core rule) and MAX-HOLDER-2 (which said "kit not needed"). No earlier GDKX note covered thread scheduling.

## 1. What the kit says (own words, path per claim)

### 1.1 Cores
- 8 physical cores in two clusters of four. The 8th is the System VM's alone; the title cannot see or use it. The title gets 7 physical cores, or 14 logical ones with SMT on (`[kit-ref:5f6922a1]`, "Core indexing", about lines 380-415).
- OS work (non-title threads) is pinned to the last two title-visible cores and shares them with the title. OS work never runs on the other cores unless the title asks for it, so the title has those cores fully to itself (same section).
- The doc's map for Series (Hercules): with SMT off, physical cores 1-5 are title-only, 6-7 are title + OS, and 8 is system. With SMT on, logical 1-12 are title-only, 13-14 are title + OS, and 15-16 are system. One sentence of the doc names "[REDACTED: kit quote]" and another "[REDACTED: kit quote]" for the shared pair. With SMT these disagree, and the diagram backs the logical reading. Recorded as a kit ambiguity.
- The time split of the 7th core with the System VM: Hercules gives the title 100 % of it (Jaguar 50-80 %) (same section).
- The CPU-usage docs count 7 cores as the title's whole CPU (one core = 14.28 %) (`[kit-ref:d27ccba6]`).
- SMT on or off is set for the whole run in the title's config and cannot change at runtime. With SMT off the clock is 0.2 GHz higher ([kit-ref:5f6922a1], "SMT overview").

### 1.2 Priorities, affinity and time slicing
- On the cores they share with the OS, title threads obey **the standard Windows rules for affinity and priority**, and that work shows up in the title's own tools ([kit-ref:5f6922a1], the note under the core map). The kit defines no other scheduler, no separate priority scale and no reserved range for titles.
- Title code uses the plain Win32 values. Media Foundation's decoder takes an affinity mask with the same meaning as `SetThreadAffinityMask` and priority levels with the same meaning as `SetThreadPriority` (`[kit-ref:95696425]`, software-decode attributes).
- Affinity: by default a thread may run on any core and can move between cores when it is switched back in. The kit warns that a worker can move onto a core the title reserved for a critical thread (its example is the render thread pinned to core 1) and stall it, and that a moved thread loses its cache (`[kit-ref:d506fe2e]`). Titles are expected to pin critical threads themselves.
- Idle cores: the kit's advice is to change other threads' affinities or add work so that an idle core gets used (`[kit-ref:d27ccba6]`). Nothing in the kit gives a thread time on cores outside its mask.
- System components' own threads: GameInput's worker runs slightly above normal by default (`[kit-ref:6c0bce95]`). Party's audio threads are high priority with real-time needs, and their affinity can be set per thread type (`[kit-ref:a43821fc]`, comments near lines 1213-1235 and 10914-10965). DirectStorage's own work runs on [REDACTED: kit text], and `SetCpuAffinity` can move it (`[kit-ref:b64c0f08]` about line 277; `[kit-ref:fdb6fa2b]`).
- "Time-sensitive" threads (`XThreadSetTimeSensitive`) only set a thread-local bit that makes unsafe X-APIs assert. There is no scheduling effect (`[kit-ref:7dd9c4b9]`; `[kit-ref:ae3c3eb5]`).
- Priority inversion appears in the kit only as a title bug to find: a low-priority thread holds a lock that a high-priority one needs (`[kit-ref:01422ba1]`, "Common causes"). The kit names no inheritance, no boost and no starvation relief.
- Constrained mode (a system UI in front) gives the title fewer resources. The kit gives no numbers (`[kit-ref:b7b95da2]` and its siblings).

### 1.3 What the kit does not say (searched: docs + headers for THREAD_PRIORITY, SetThreadPriority, affinity, boost, starvation, inversion, time slice)
- What "idle" or "lowest" means beyond Windows. There is no floor and no guaranteed share for a low-priority title thread.
- Any Windows-style priority boost (ready-thread starvation boost, lock-ownership boost). Since the kit says the standard Windows rules apply, I assume they are the same, but the kit does not confirm it.
- Any limit on which priorities a title may use. The Windows SDK headers that define the values are not in the kit unpack.

**The contract in one line:** on the console, a title thread competes for CPU **only with the title's own threads** on 5 physical (or 12 logical) cores. On the 2 shared ones, OS threads compete too. Within that, the plain Windows priority and affinity rules apply. So an "idle" title thread gets whatever the title's own higher threads leave on its cores. The title's authors chose that knowing every competitor.

## 2. What our code does

### 2.1 Title threads
- **`SetThreadPriority` is the only scheduling call we intercept** (`crates\victory-hle\src\modules\kernel.rs:409-434`, export at :471).
  - Default (switch unset): IDLE (-15) and LOWEST (-2) become BELOW_NORMAL (-1). The rest pass through.
  - `VICTORY_TITLE_PRIORITIES=0`: everything passes through as asked.
  - The value is read once (OnceLock) at the first call, so it is **launch-time only**.
  - Test: `no_title_thread_waits_for_idle_processors` (:689-705).
- **Affinity is not touched.** victory-hle has no hook for `SetThreadAffinityMask`, `SetThreadIdealProcessor`, `SetThreadGroupAffinity`, CPU sets, `GetSystemInfo` or the logical-processor queries (grep, none found).
  - The title's masks go straight to Windows, and it sees the PC's processor count (32 logical on this 9950X3D), not 14.
  - No log anywhere in `work\` shows which masks the title sets.
- **Streaming-thread lift** (`crates\victory-hle\src\modules\xmem.rs:1348-1369`, `lift_thread`, `VICTORY_STREAM_PRIORITY`): when that thread maps, it is lifted to ABOVE_NORMAL, but only if its priority reads -2..-1 (`matches!(.., -2..0)`).
  - Its comment assumes the clamp is on. **With `VICTORY_TITLE_PRIORITIES=0`, a streaming thread at IDLE (-15) is never lifted.**
  - kernel.rs:410-412 says the streaming pager is one of the six title threads that ask for idle.
- **Process class:** ABOVE_NORMAL for the whole run (`crates\victory-hle\src\runtime.rs:281-296`, `VICTORY_PROCESS_PRIORITY=normal` turns it off).

### 2.2 Windows' absolute levels in that class
Windows rule, not kit. These are the numbers the scheduler compares:

| What | Absolute level |
|---|---|
| Title IDLE | 1 |
| Title LOWEST | 8 |
| Title BELOW_NORMAL | 9 |
| Title NORMAL | 10 |
| Title ABOVE_NORMAL | 11 |
| Title HIGHEST | 12 |
| Title TIME_CRITICAL | 15 |
| Other programs' normal threads | 8 |

### 2.3 Our own threads (same class)
| Threads | Level | Where |
|---|---|---|
| 32 DirectStorage workers, priority never set | 10 | `dstorage.rs:745-755` |
| 20 + 8 pipeline workers | LOWEST 8, or BELOW 9 with `PIPELINE_LOWEST=0`; boosted to NORMAL 10 for a pipeline a draw waits on | `pipeline\make.rs:1555-1571` |
| Mapping threads | ABOVE 11 | `xmem.rs:2007-2012` |
| `victory-submit` | ABOVE 11 | `queue\behind.rs:950-955` |
| Freeze counters and freeze holder | HIGHEST 12 | `freeze_counters.rs:120`, `freeze_holder.rs:108` |
| Helpers `victory-heap-sync`, `-aside`, `-relay`, `-late-wait`, `-submit`, `-ask-beside` | (not stated here) | kept on the fast-cache cores by `crates\victory-gpu\src\cores.rs:185-215` |

### 2.4 Why `=0` is set
- It came in with the whole **NX1** switch set, copied from the community release launcher.
  - WORKBOARD.md line 98 (18:27): "...BURY_LAG=16 + TITLE_PRIORITIES=0 (from community release launcher)".
  - `build-0.2.0-dev.18\scripts\play.ps1:18`.
  - Commit `94735d713` made it a launcher default.
- NX1's gain (23.7 fps / 45.2 ms vs TB1 20.0 / 55.0; `scout-applied\2026-11-26_1911.md:14`) was measured **for the set as a whole**. No note, run or commit isolates TITLE_PRIORITIES, and none gives a reason for it.
- **Its own frame-time value is unknown.**
- The only measured evidence about this clamp is **for** it: kernel.rs:413-417 (run stream-3: with priorities as asked, loads landed 1.1 s late on average and 4.8 s at worst).
- Related fork work, not ours:
  - 101Leafy `d89b89f9f`, `VICTORY_STARTUP_PRIORITIES`: raises idle and lowest threads only at startup, caps title threads at normal, and logs each priority asked. Not in our tree.
  - [trustno1 PR #39](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/39): DirectStorage workers below normal, which cut the worst 5 s spikes (`SCOUT-INTEL.md:519`).
  - [Cool_fox PR #41](https://github.com/DoubleGhosty/cool_fox/pull/41): `VICTORY_DSTORAGE_WORKERS` / `_PRIORITY` (`SCOUT-INTEL.md:850`).

## 3. What the 225603 logs show (21:06:55.9-21:07:00.16 UTC)
- `env.txt`: `VICTORY_TITLE_PRIORITIES=0`, `PIPELINE_WORKERS=20`, `WIDE_THREADS=8`. Log: `dstorage: workers workers=32`.
- Freeze counters at 21:06:56.97, 57.97, 58.98 and 59.99: **0 frames; our process had 3 threads running and 3-5 ready** out of 207.
  - In the normal seconds just before, 2-18 were running.
  - DirectStorage `busy_workers=0.36` over the 8.6 s window.
  - Pipelines: `compiling` 0-3.
  - So **our own process was not filling the 32 logical CPUs** during the freeze.
- Holder 36700: "ready, ran in the last 507 ms" at 58.02. Its stack took about 1.8 s to get (MAX-HOLDER-2 §1.3). Four other title threads were ready and had not run for at least 507 ms (23924, 44048, 44680 and 31188, which had run).
  - **Two unnamed title threads, 32464 and 38332, were "running" in the sample.** Their stacks were not taken.
- No line anywhere gives the holder's priority or affinity.
  - `stack_of` drops them, although `frames_of` reads them (`crates\victory-loader\src\stacks.rs:157-203`).
  - `dump_stacks` prints them (:118-121), but it never ran in these runs: no "stacks of N threads" in any log under `work\`.
- System (freezelog.csv): 1.96-1.99 GB free. Pages input 10.5k and 11.2k/s at 57-58, disk reads 42-46 MB/s, game faults and game I/O 0. There is no CPU column.

## 4. What I infer
1. **The mismatch with the console is not one setting but three:**
   - (a) The title's IDLE threads (absolute 1) compete with every thread on the PC: other programs at 8, and our 32+28+ workers at 8-11. On the console they compete only with the title's own threads.
   - (b) The title's affinity masks (if it sets any) are applied to the PC's 32 CPUs. There, our hot helpers are also kept on the fast CCD, and nothing is title-only.
   - (c) A title thread runs **our** code (the write-fault handler and XMem notices) while holding **our** locks. The console has no such code, so on the console its priority can never block anything of ours. That is the inversion.
2. **A ready thread that stays unscheduled for about 4 s, while only 3 of our threads run on a 32-CPU box,** needs one of three things:
   - (i) a narrow affinity, with its CPU(s) taken by higher-priority threads (32464 and 38332 are the candidates, perhaps spinning);
   - (ii) other processes filling the CPUs (not measured);
   - (iii) MAX-HOLDER-2's memory-manager reading.
   - The 4.24 s length fits Windows' balance-set starvation boost, which once a second lifts a thread that has been ready for about 4 s (Windows behaviour, not kit).
   - That boost only applies if the thread's priority lost to everyone on its allowed CPUs. Our own low CPU use **weakens "our workers starved it"** and moves weight to (i) or (ii). Both are cases the console's exclusive cores rule out.
3. **Under `=0` the clamp's two earlier protections are both off:** the idle-to-below-normal floor and the streaming lift for idle threads. That also bears on late streaming (see-through ground). This is inference, not tested.

## 5. Proposed change (console-faithful, smallest first)

### P1, zero code: drop `VICTORY_TITLE_PRIORITIES=0` from the launchers (code default)
- Title IDLE and LOWEST then run at BELOW_NORMAL (9). That is above every other program's normal threads (8) and above our LOWEST pipeline workers (8), and below the title's own NORMAL and higher, so the title's own frame threads still preempt them.
- It is the closest Windows can get to "competes only with the title": Windows has no level between 9 and 10 in this class.
- It also brings back the streaming lift for those threads.
- **Frame-time risk: low but unmeasured.** Six title threads get more CPU, but only CPU left after title NORMAL and our NORMAL-plus work. There is no evidence of a cost, only evidence of a benefit (stream-3). Its share of NX1's gain was never isolated.

### P2, small code, the real fix for the inversion: priority ceiling while a title thread is inside our locked code
- On entry to `install::on_write` (`crates\victory-gpu\src\watch.rs:4670`) and to the XMem map, unmap and protect paths that take PHYSICAL, the views' lock or the guards' lock (where `urgent_guards()` is taken, `xmem.rs:1446`):
  - if the current thread is below NORMAL, raise it to ABOVE_NORMAL, level with our submit and mapping threads;
  - on exit, set back the value read on entry (an RAII guard).
- It must cover the level-3 opening window too (`open_alone_finish`). Waiters spin on that thread's OPENING bit, so a starved opener is the same inversion on one block.
- The kit-side justification: this code does not exist on the console, so raising it does not change the title's scheduling contract. It only stops our emulation overhead from inheriting a priority the title chose for its own work.
- Cost: 2-3 syscalls per guarded write fault, and only from below-normal threads.
  - A per-thread flag, set by our `SetThreadPriority` shim when a title thread asks for less than NORMAL, avoids the `GetThreadPriority` call on normal threads.
  - At about 550 guards' takes per frame across all threads (MAX-HOLDER-2 §1.1), the worst case is well under 1 ms of CPU per frame, summed over threads.
- **Frame-time risk: very low.** A raised thread preempts title frame threads only for the handler's microseconds. If the slow part is the memory manager (reading iii), raising it neither helps nor hurts.
- It is **live**: read per fault, so it can be A/B'd in phases.

### P3, later and not in this batch: put DirectStorage on the kit's footing
- The kit runs DirectStorage's own work on the last two cores. Our 32 workers run at normal on every CPU.
- Options: an affinity subset or BELOW_NORMAL (the [trustno1 #39](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/39) / [cool_fox #41](https://github.com/DoubleGhosty/cool_fox/pull/41) recipes).
- Needs its own A/B: streaming latency is real-time on this title (GDKX-FREEZE-1).

### Diagnostics to ship with P1/P2 (log only)
1. Stall lines print priority, base priority and affinity for the holder **and for every running or ready thread**. `frames_of` already returns them.
2. Our `SetThreadPriority` shim logs each (thread id, asked, given) once, as 101Leafy's commit does.
3. Pass-through hooks that log the title's `SetThreadAffinityMask` / `SetThreadIdealProcessor(Ex)` / `SetThreadGroupAffinity` / `SetThreadSelectedCpuSets` calls once per thread and value.
4. A CPU-busy column (system % and the game's %) in the freeze-log sampler, to tell reading (ii) apart.

## 6. Cheapest test
- **One launch** that is part of the next batch (CLAUDE.md rule 2): P1 for the whole run, P2 behind a live switch alternating in `VICTORY_AB` phases of about 90 s, and the four diagnostics. Same route as 225603.
- **The first question is answered by the first guards' hold over 500 ms in either phase.** The stall line then shows the holder's priority and affinity, plus who was running on its CPUs:
  - priority 1-8 with a narrow mask confirms the inversion;
  - 9 or more with a wide mask and the CPUs idle points to reading (iii).
  - In 225603 such holds came at about 5 and 11 minutes. End the run (STOP-RUN) once one has been seen in each P2 phase, or at about 10 minutes.
- Lines to read per phase:
  - `the guards' lock waited for N ms ... held by thread X` (count over 300 ms, and the longest);
  - `freeze counters ... 0 frames` seconds;
  - pacing `max_ms`;
  - heavy fps and ms medians (frame-time cost of P2);
  - the new `asked/given` lines, to confirm IDLE became BELOW_NORMAL.
- **P1's own frame-time cost** cannot be split out inside that run, because the setting is launch-time. Compare heavy medians with 225603's OFF periods on the same route.
  - If they are worse by more than noise (about 2 ms), give P1 its own A/B launch.
  - Or make it live by porting the handle record from 101Leafy `d89b89f9f`, which keeps duplicated handles so priorities can be given back.

## Check (second reader, 2026-11-29 late; read-only, no kit binaries run; kit GDKX 10.0.26100.9661)
Each kit path below was opened and read. Verdicts are in my own words. "Not proven" is the default when the support is thin.

**Kit claims**
- K1, the core split: **confirmed.** `[kit-ref:5f6922a1]` ("Core indexing", about lines 380-418) gives 7 title cores, the 8th for the System VM, OS work kept to the last two title cores unless the title asks otherwise, and Hercules giving the title all of core 7. The SMT map in the same section puts OS work on logical 13-14, and the non-SMT map on physical 6-7. Read that way, the two maps do not contradict each other. The "ambiguity" is only the sentence that lists both. `[kit-ref:d27ccba6]` (about lines 89-91) counts 7 cores as 100 %.
- K2, plain Windows rules: **confirmed.** The note under the core map (about line 418) says shared-core title threads follow the usual Windows affinity and priority rules. `[kit-ref:95696425]` (about lines 119-121) maps the decoder's mask and priority to the Win32 calls. Kit silence on any other scale was re-checked: no doc mentions THREAD_PRIORITY_IDLE or LOWEST. The only other SetThreadPriority use is the rdtscp sample in [kit-ref:5f6922a1] (about line 722), which raises its own thread for a timing loop.
- K3, floating threads, DirectStorage and time-sensitive: **confirmed in substance.** `[kit-ref:d506fe2e]` describes threads moving between cores by default, using the example of a pinned render thread. "Titles are expected to pin" is a fair reading, but the doc does not state it as a rule. `[kit-ref:b64c0f08]` about line 277 is confirmed. `[kit-ref:7dd9c4b9]` (about lines 15-26) describes only a TLS bit plus a debugger assert.
- K4, inversion only as a bug: **confirmed.** In `[kit-ref:01422ba1]` (about lines 119-120) priority inversion is one bullet under the common causes. A grep of all docs finds no inheritance, boost or starvation rule. The other hits are GPU shader-limit pages and a PC hybrid-CPU page.

**Code claims** (checked at `3b20f0cdd`)
- Our shim at `kernel.rs:419-434`, the OnceLock read, the clamp from -15..-2 to -1, and the test at :689-705: **confirmed.**
- `runtime.rs:286-296` sets ABOVE_NORMAL: **confirmed.**
- `xmem.rs:1353-1369` `lift_thread` matches only -2..-1, so under `=0` it never lifts an IDLE thread: **confirmed.** When the lift does fire, it is permanent; it is never restored.
- `dstorage.rs:745-755` workers keep the default priority, and `pipeline\make.rs:1563-1571` sets LOWEST and boosts to NORMAL: **confirmed.**
- `stacks.rs:157-203` `frames_of` returns priority, base and affinity: **confirmed.**
- `cores.rs:194-215` CPU sets apply only to our own threads: **confirmed.**
- No hook for affinity or topology: **confirmed.** A grep of the crates finds no `SetThreadGroupAffinity` or `GetLogicalProcessorInformation` export.
- `env.txt` has `VICTORY_TITLE_PRIORITIES=0` and no `VICTORY_PROCESS_PRIORITY`: **confirmed.**

**New evidence (title exe byte scan, `[game folder]\game_scarlett_master.exe`. Names in the import strings, no code run.)**
- The title imports **`SetThreadGroupAffinity`, `GetThreadGroupAffinity` and `GetLogicalProcessorInformation`**, plus `SetThreadPriority`, `GetThreadPriority` and `CreateThread`.
- It does not import `SetThreadAffinityMask`, `SetThreadIdealProcessor(Ex)`, CPU sets, `GetSystemInfo`, `GetActiveProcessorCount` or `SetThreadPriorityBoost`.
- So the title does set group masks, and it builds them from the PC's real topology. Nothing in our tree sees those calls.
- Diagnostic 3 should hook these two calls by name. Its current list names calls the title never makes.
- [INF] Masks the title built for 14 console CPUs would land on logical 0-13, which is the same CCD that our hot helpers ask for (`cores.rs`). This strengthens reading (i), but it is not proven.

**Log claim re-read (225603)**
- The 21:06:58.02 line says `36700 "": ready, ran in the last 507 ms`.
- "Ran" means its context-switch count changed (`freeze_holder.rs:203`). So the holder **was being switched in** 1.6 s into the 4.24 s hold. A thread starved outright would read "not run".
- This **weakens pure CPU starvation.** It fits two readings equally well:
  - very short slices, each preempted at once (narrow mask plus a busier, higher-priority thread on that CPU);
  - kernel-side slowness (reading iii).
- The 4.24 s "starvation boost" fit is therefore suggestive only.

**Would the proposals have prevented the 4.2 s freeze?**
- **P1:** only if 36700 asked for IDLE or LOWEST **and** its competitors were at 8 or lower (other programs, our LOWEST pipeline workers). It would not help if the competitor was a title NORMAL thread (10), our NORMAL DirectStorage workers (10) or our ABOVE helpers (11) on its masked CPUs.
  - The holder's priority is unknown, and so is its mask.
  - **Verdict: not proven.** The frame-time cost on the NX1 set is unmeasured.
- **P2:** helps if the cause is CPU (any reading where 36700 is below 11). It does nothing for reading (iii).
  - No write-loss or ordering risk, because it changes priority only.
  - Required details:
    - restore the value the title last asked for, kept by our shim, not the value read on entry, or a title `SetThreadPriority` made during the window is lost;
    - restore only at the outermost level on nested faults.
  - Hazard: raised waiters that spin or yield in `wait_opening` or `take_urgent` (watch.rs:3740-3755, 2307-2338) keep the CPU from a lower opener that shares their processor. It needs MAX-HOLDER-2's sleep-after-20-ms.
  - **Verdict: plausible partial fix; not proven.**
- **Level 3** (`guard_lock_split` forced, `watch.rs:4732`): removes the convoy for **one unaliased, non-arming block** whatever the cause (`open_alone_here`, watch.rs:3761).
  - It does **not** cover aliased blocks (`open`, watch.rs:3633 and 3650-3672), which still run several `VirtualProtect` calls under the lock.
  - We do not know which path 36700 took. Both show `open <- unguard`. With the split on, the stack would show `open_alone_finish`.
  - **Verdict: the most robust single fix, but complete only for unaliased blocks.** An aliased-path counter must ship with it.
