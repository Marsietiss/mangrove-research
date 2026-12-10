# STALL-STACKS-1: what the 10 s stall of run 20261206-185027 was (exe integration 14d43b85a)

Agent STALL-STACKS-1 (Sonnet 5.5), 2026-12-06 19:0x. No game launched, no cargo, no code changed.
Labels: MEASURED (in the dump / on disk), CODE (read in the source), GUESS. Limits: H_Lim / I_Lim / U_Lim as in CLAUDE.md.
Sources: the dump `logs\counts2-stall.txt` (211 lines) and the run's victory.log (ANSI stripped, env.txt never opened); the pdb of the exe; the code at `build-integration` (head e4c813399; it differs from 14d43b85a only in `stale_scan.rs`, so every file:line below holds for the exe); the NVIDIA compute cache folder (file times only). Not used: graphify-code (the stack named the functions, I read them at file:line in the worktree), kit and Exa (host-only question, no title-visible contract), WORKBOARD grep for the stage names (the board tail already holds the dump line).

## 0. Answer in five lines

1. **The stall of this run was not any of the six count stages. It was NVIDIA's CUDA PTX JIT compiler, run cold inside DLSS, on one of our list-translation threads (`victory-list-2`), which held the `CALLS` mutex of `streamline.rs`.** (MEASURED stack + MEASURED file times + CODE.)
2. The stack of that thread ends (frame #39, the dump's 40-frame cap) in `nvngx_dlss -> nvapi64_impl -> nvwgf2umx -> nvcuda64 -> nvobjectloader64 -> nvptxJitCompiler64`: it is compiling PTX to machine code. During the stall window 11 new files (170-280 KB each) appear in `%APPDATA%\NVIDIA\ComputeCache`, one about every second (16:51:27.3 to 16:51:37.3 UTC clock = 18:51 local); frames resume at 16:51:37.355, 0.08 s after the last file (MEASURED).
3. A second thread (`victory-list-6`) waits for the same mutex (`streamline::record_frame`, streamline.rs:1523, `let mut calls = calls();`) and the title's present thread waits behind the lists (MEASURED + CODE).
4. None of the six stages has a thread in the dump that is in its code: no copy-engine helper, no sem-route hook, no twin-sync compare, no desc-book, no twin-home, no census thread; `victory-heap-twin`, `victory-heap-sync`, `victory-relay`, `victory-late-wait`, `victory-ask-early`, `victory-card-clock` are all idle in a condvar wait (MEASURED). So this stall is **not evidence against or for any stage**.
5. **It does not prove the 14:36 crash had the same cause** (U_Lim, section 5). The two hangs begin at the same point of the story load, but the crash run never printed the DLSS warning that this run printed before its stall, so its hang started earlier in the same neighbourhood or is another thing.

## 1. How it was symbolized

No llvm-symbolizer, llvm-pdbutil, cdb or dumpbin is installed. Used: `dbghelp.dll` from `C:\Program Files (x86)\Windows Kits\10\Debuggers\x64` (read-only, loaded by a small ctypes script in the session scratchpad) with the exe loaded at ImageBase 0x140000000. The pdb is looked up by the name inside the exe's CodeView record, `victory.pdb`, so a read-only copy of `victory-integration-14d43b85a.pdb` was placed under that name in the scratchpad (the original is untouched). Result: every frame of the exe resolves to function + line (e.g. `victory_gpu::streamline::record_frame+0x10d1 [streamline.rs:1523]`). System DLL frames resolve to exports of the installed ntdll / KERNELBASE / KERNEL32 (same machine, same files). **Not resolvable (no pdb exists): the title image `victory-image-b99f876b74d4a77f.dll`, the NVIDIA DLLs, `victory-image-cb71456919aada87.dll`.** Those stay as module+offset. The full symbolized dump, grouped by identical stacks: `logs\counts2-stall-symbolized.txt` (81 distinct stacks over 210 threads).

## 2. The 210 threads, grouped (MEASURED, symbolized)

| threads | top of the stack (symbolized) | state |
|---|---|---|
| 32 `dstorage 0-31` + 3 `dstorage real-time` | `victory_hle::modules::dstorage::work` (dstorage.rs:1064) in `Condvar::wait` | idle workers |
| 30 `victory-pipelines-N` | `victory_gpu::pipeline::make::next` (make.rs:1549 / :1553) in `Condvar::wait(_timeout)` | idle: no pipeline to make |
| 16 `victory-records/under/views/land-N` | `victory_gpu::land::Pool::help` (land.rs:284) in `Condvar::wait` | idle |
| 8 `victory-wide-N` | `victory_gpu::shadow::workers` (shadow.rs:3928) in `Condvar::wait` | idle |
| 6 `victory-list-0,1,3,4,5,7` | `victory_gpu::list::thin::start::closure` (thin.rs:349) in `Condvar::wait` | idle list workers |
| **1 `victory-list-6`** | `Mutex::lock_contended` <- **`streamline::record_frame` (streamline.rs:1523)** <- `streamline::record` (:1499) <- `list::run_external` (list.rs:196) <- `list::thin::translate` (thin.rs:1449) <- `Recording::run` (thin.rs:274) | **blocked on the `CALLS` mutex** |
| **1 `victory-list-2`** (tid 34992) | frames #0-#15 `nvptxJitCompiler64`, #16-#19 `nvobjectloader64`, #20-#25 `nvcuda64`, #26-#28 `nvwgf2umx`, #29 `nvapi64_impl`, #30-#38 `nvngx_dlss`, #39 `_nvngx` (cap of 40 frames: nothing below is recorded) | **running, compiling PTX for DLSS** |
| 1 present thread (tid 55112, title side, priority 15) | `Condvar::wait` <- `victory_gpu::queue::behind::present` (behind.rs:1324, `LANE.wait_presents`) <- `queue::present` (queue.rs:1187) <- title image +0x24824c7 | waits for earlier presents to be sent |
| 1 `victory-submit` (tid 2796) | `Condvar::wait_timeout` in `Lane::serve` (behind.rs:284) | in the 1 ms "stands at something" poll (CODE, behind.rs:278-286): the line has an item it cannot yet do |
| 1 `title-main` (tid 8384, priority 15) | `WaitForSingleObjectEx` <- title image +0x56a0d <- +0x23cf735 <- +0x8126a7 <- +0x53ec040 ... | waiting on a title event (title code, not resolvable) |
| 1 title thread tid 20760 (priority 11) | title image +0x4fb0bda <- ... <- +0x23cf4f2 <- +0x23cf2d3 <- +0x23cf104 | running or in a short title call (not resolvable) |
| 1 `main` | `JoinInner::join` <- `victory::run::run` (run.rs:417) | waits for the title thread: normal |
| about 87 unnamed threads | title worker pool (+0x2215ea0 start, `WaitForSingleObjectEx`), thread-pool, NVIDIA driver threads (`nvwgf2umx`, `nvcuda64`, `NvMessageBus`, `nvdiagclt64`) | idle waits |
| 4 `D3D Background Thread 0-3` (priority 1) | deep in `nvgpucomp64` (driver shader compiler) | the driver compiling shaders in the background (not on our path; low priority) |
| one each | `victory-known` (sleep, known.rs:85), `victory-heap-twin`, `victory-heap-sync` (descriptor.rs:289), `victory-late-wait` (host.rs:7288), `victory-relay` (host.rs:7579), `victory-ask-early`, `victory-card-clock` (host.rs:1286), `victory-drops`, `victory-aside`, `XMA decoder`, `victory-caption`, `victory-start`, `victory-control`, `victory-mod-menu`, `victory-mouse`, `victory-discord`, `sl.log`, `uploads ahead 0-1` | all in sleeps, condvar or I/O waits |

## 3. The blocked path and the holder

**Blocked (MEASURED + CODE).** The title's frame path is: title thread -> `queue::present` -> pushes the present, then `LANE.wait_presents(frames_most())` (behind.rs:1326-1329, CODE); that wait ends only when the line has sent earlier presents; the line (`victory-submit`) polls because its front item is not yet runnable. The front item needs a list that is still being translated: translation of a title list runs on a `victory-list-N` thread (thin.rs:274 -> :1449 -> `run_external`). **Which exact list the lane stood at is GUESS** (the dump has no lane contents); that a list translation was in flight is MEASURED by list-2 and list-6 both being inside `thin::translate`/DLSS.

**Holder (MEASURED + CODE).** `record_frame` takes `let mut calls = calls();` at streamline.rs:1523 (a `std::sync::Mutex`, `CALLS`, streamline.rs:334) and keeps it through `slDLSSGetOptimalSettings` (about :1543), `slDLSSSetOptions` (about :1620), `set_constants` and `evaluate_feature` (about :1665; line numbers in 14d43b85a, approximate by a few lines): the guard is dropped only at the end of the function (CODE, read in `git show 14d43b85a:...`). The log shows `victory-list-2`'s own thread id (tid 34992) in the Streamline warning at 16:51:26.140 (`dlssEntry.cpp:847 [slGetData] DLSSContext 'getOptimalSettings' returns invalid size (0 x 0), due to unsupported mode or output size`), so list-2 was inside that function, holding the guard, when the JIT began (MEASURED). list-6 is the one that wanted the same guard (it is the only thread at `lock_contended`).

**What it waits for.** It is not a deadlock: the holder is making progress (one compute-cache file about every second), nothing in the dump waits for anything list-2 waits for. It is one thread doing 10 s of CPU work (the JIT) while holding a lock the frame needs.

## 4. Timing from victory.log and the compute cache (MEASURED; UTC for the log, local = UTC + 2 h for the cache)

| time (UTC) | what |
|---|---|
| 16:51:22.687 | `a queue still stood at a wait at a present: it was not met` (last 1 s frame line is at about 16:51:22) |
| 16:51:24.369 | the one-time `VICTORY_LAZY_HOLDBACK` notice (as in the crash run before its hang) |
| 16:51:24.647 | `a sample mask that leaves samples out` (the cutscene follows in normal runs; here it is the last normal line) |
| about 16:51:24.7 | **last frame begun** (the dumper's "no frame begun for 10011 ms" at 16:51:34.706 puts it there) |
| 16:51:26.063 / .096 / .121 | reflection image cleared first time; zero view warning; ambient-hue warning (the first frame of the new scene) |
| 16:51:26.140 | **Streamline warning from tid 34992 = `victory-list-2`: DLSS `getOptimalSettings` ... (0 x 0)** |
| 16:51:27.256 .. 16:51:37.277 | **11 new files in `%APPDATA%\NVIDIA\ComputeCache`** (27.26, 27.96, 28.94, 30.29, 31.52, 32.59, 33.88, 34.93, 35.86, 36.68, 37.28; 175-280 KB; file times converted from local) |
| 16:51:27.339 | `victory-submit` entry burst: a resident call of 1024 MB took 685 ms, 4279 MB of the PC's memory available (11-12 GB earlier in the run). The lane was not frozen at that moment; memory fell during the stall |
| 16:51:34.706 | the dump (no frame begun for 10011 ms), between the cache writes at 33.88 and 34.93 = in the JIT of kernel 8 of 11 |
| 16:51:37.355 | first log line of the new frame (`gpu::memory` for frame 35354) = frames resume 0.08 s after the last cache write |
| 16:51:39-46 | normal: cutscene skips, teleport; start state reached 16:51:54 |

The first line of the cache folder's housekeeping files (`.gclock`, `.metadata`, `index`) is dated 18:27:19-20 local the same day, and about 50 files from 18:27:49-53; before 18:27 no cache file of 12-06 exists (the older ones are dated 11-28 to 11-30 and 09-01) (MEASURED). So the cache was collected / rewritten at 18:27 and the DLSS kernels were not in it at 18:51 (MEASURED by the 11 new files). Why they were missing is **U_Lim** (a GC that dropped them, a different key, another cache owner: not determined; the driver is dated 11-29, so no driver change at 18:27).

## 5. What this proves and what it does not

Proves (MEASURED + CODE, one run):
- In this stall the title's frame path was blocked behind a list translation that was inside DLSS's cold PTX JIT, under our `CALLS` mutex. The length (about 12.6 s from the last frame to the resume) is the JIT time of 11 kernels at about 1 s each.
- No count stage was in the picture (no thread in their code).
- The stall ended by itself: nothing in it needs a wake-up from another thread.

Does not prove:
- That the **14:36 crash** (run 20261206-163607) was this. Evidence for: same story point (the stall comes 0.33 s after the LAZY_HOLDBACK notice here; the crash hang begins right after that notice, 14:37:03.78), the same 55-58 s after process start, the same silent first-DLSS neighbourhood; the title's watchdog needs 30 s and a cold JIT of 11 kernels that takes 1 s each on this PC would need a machine about 3 times slower (cargo builds on six slots at the same time are a GUESS for that). Evidence against: **the crash run printed no Streamline `getOptimalSettings` warning** (this run printed it 1.1 s before the first cache write; both normal runs of the same hour, 163816 and 164344, print it at 58 s and 57 s without a stall and without any gap over 4 s), so the crash run's hang began before DLSS answered, or elsewhere; also the crash run's compute cache cannot be inspected (no cache files from 12-06 before 18:27 survive). Label: **U_Lim** for the crash cause; the six-stage hypothesis for the crash is neither supported nor excluded by this dump.
- Why the JIT was cold at 18:51 (U_Lim, section 4) or whether the same exe on a warm cache stalls at all (the two normal runs at 16:3x say no, MEASURED).
- Which Streamline call does the JIT: the stack is cut at 40 frames (`crash::MAX_FRAMES`, crash.rs:31, also used by the stall dumper at stall.rs:171-176), so the frames between `_nvngx` and our `record_frame` were not recorded. The 1.1 s between the warning and the first cache write is compatible with the first kernel being compiled inside `getOptimalSettings`, `SetOptions` or the first `evaluate` (U_Lim).
- Cause class of "the JIT is slow": I_Lim (we call DLSS on the frame path of the first scene and hold a mutex across it; a prewarm or a different lock scope could remove the cost from the frame) and U_Lim for why the cache missed. Not H_Lim: nothing here is a hardware or API necessity.

## 6. Proposed fix (smallest), not applied

**F1, config only, no code (try first):** make the CUDA JIT cache ours and big so a later launch cannot lose it: in the launcher / `ab-launcher.cmd` set `CUDA_CACHE_PATH=<rig>\cuda-cache` (a stable folder the project owns; the project already has `VICTORY_CACHE_DIR`) and `CUDA_CACHE_MAXSIZE=4294967296`. One launch warms it (11 files, about 10 s), every later launch of the same DLSS dll skips the JIT. This changes nothing the title sees. Caveat (U_Lim): the driver may place the DLSS JIT cache elsewhere than `CUDA_CACHE_PATH`; the one run below shows it (new files appear in the folder or not).

**F2, code, only if F1 shows the cold start must also be survived (a fresh machine): move the JIT off the frame.**
- File/function: `crates/victory-gpu/src/streamline.rs`, `record_frame` (line 1510-1523) and the Streamline init that fills `functions.dlss_optimal` (line 819 area). Change: (a) add a one-time `prewarm` (switch `VICTORY_DLSS_PREWARM`, default off) that runs `slDLSSGetOptimalSettings` and `slDLSSSetOptions` for the launch output size on a background thread right after Streamline init (the title is in its first 55 s of load then); (b) do not hold `CALLS` across `set_options` / `evaluate_feature` for the first use (take it only for `calls.optimal`, `calls.last`, `calls.turn`); (c) which call JITs decides whether (a) is enough or a dummy evaluate is needed: the run below tells.
- File/function for the diagnostic: `crates/victory-loader/src/stall.rs:171` (`stacks::frames_of`): dump with a depth of 96 instead of the crash report's 40, so the next stall shows the frames under `_nvngx`. (No title-visible change; tests in stall.rs stay valid.)
- Not recommended now: refreshing the title's heartbeat stamp from the host during a known host stall to keep the title's 30 s watchdog quiet. That is title-visible (the title's own watchdog logic, +0x71b6338) and needs the user's sign-off; it would hide a stall instead of removing it (I_Lim, a possible later mitigation).

**The one run that confirms it (for MAX, not launched here):** exe = integration 14d43b85a or the next train exe with the stall-dump depth change; the same six stages as the crash arm; `VICTORY_STALL_STACKS=5`; **`CUDA_CACHE_PATH` = a new empty folder** (cold by construction, independent of the machine's cache state), STOP-RUN at the first frame line after the scene change (about 60-75 s). Expected if this note is right: a stall of about 10 s at the same story point, the dump shows `victory-list-N` in `nvptxJitCompiler64` and with the deeper dump the Streamline call; about 11 files in the new folder. If **no** stall: the 12-06 18:51 cold cache was something else (U_Lim open). Then, same arm, second launch on the now-warm folder (F1 check): expected no gap over 4 s in the log. Together these two launches answer both "is the stall the JIT" and "does F1 remove it". They do not answer the crash question; if the crash run's hang reproduces with a cold folder and a 30 s+ stall, the dump of that launch decides it.

## 7. Not verified

- The crash run's cause (section 5). The six stages are not cleared by this dump for that run.
- Which Streamline call runs the JIT (stack cut at 40 frames).
- Which list the lane stood at, and the title-side waits (`title-main` +0x23cf735, tid 20760): title image, no symbols; the earlier note found the same image region near the title's watchdog (+0x23cf683) but I did not trace what the title waits for.
- Why the compute cache lost the DLSS kernels (U_Lim).
- That F1's environment variables reach the DLSS JIT (the driver may use its own cache path).
- The symbolizer was checked on the frames I use (names agree with the log's own thread names and with the source lines I opened); the full list is in `logs\counts2-stall-symbolized.txt`.
