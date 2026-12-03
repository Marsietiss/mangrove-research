# MAX-CRASH8-1: batch 8 launch 1 exit 0x80000003

Run: `freezerun-20261129-213123\...\bvh-runs\20261130-082935-max-batch8-series-s-play` (exe victory-batch8.exe 05823bc3, tree exp/max-batch8 921269a71).
Agent: read-only investigation. No game launched, nothing pushed. One diagnostic commit on exp/max-batch8.

## Kit (GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`, 2026.10 extract, 261000 docs)

Question 1: does the crash touch console-visible behaviour (memory guards, landing, write tracking)? **No.** The faulting instruction is the title's own `int3`, and the state it trapped on is in the title image's `.data` section (image+0x77ae2a0..0x77ae4c8). We never guard, land into or write-track the image's `.data`. Our guards and landings cover title GPU allocations at 0x9_xxxx_xxxx, while the image sits at 0x7ffc9ec00000.
The kit has no contract for this case. An inline title `int3` with no debugger attached is an unhandled breakpoint and ends the process, on the console as here. The kit's XErrorOptions page ([kit-dir:6d20f3a7]) covers debug-break and fail-fast handling only for XError API errors. It does not cover a title's own inline `int3`, so it does not apply. **No contract decision is needed.** Skipping the `int3` would not help: the title's code after it jumps back to the same failed compare without reloading, so the trap repeats forever. It is a deliberate fatal stop.

## Evidence

1. The log names it: `first-chance exception 0x80000003 at victory-image-b99f876b74d4a77f.dll+0x31f50`, then `unhandled exception` at the same address. `victory-image-*.dll` is the title (`game_scarlett_master.exe` prepared by `victory-loader/src/prepare.rs`). It is not one of our modules. In all logs under `work\` this address appears only in this run. The 198 other 0x80000003 hits are driver `nvgpucomp64.dll` breakpoints, which the driver handles itself.
2. Disassembly of the title at RVA 0x31e30 (ImageBase 0x140000000):
   - The function is a lock-free allocator over a table of transient pools. It has a 64-bit packed cursor per pool at 0x1477ae340 + 8*pool (low dword = bottom, high dword = top), with a CAS update.
   - Allocating from the top: `new_top = (top - size) & ~0x7f`. If `bottom > new_top`, the pool is out of space. The function then lazily initialises a static lock (0x1477ae4a8, `_Init_thread_header` guard 0x1477ae4c8), takes it, executes **`int3` at 0x140031f50**, unlocks and `jmp`s back to the same compare. The bottom path at 0x14003202c has the same trap.
3. Registers at the trap match this path exactly:
   - r12 = 1: pool 1.
   - r14 = 0: pool 1's whole cursor is 0, top 0 and bottom 0.
   - r15 = 0xfffff800 = (0 - 0x7fc) & ~0x7f.
   - rsi = image+0x77ae310 (the base table), rbp = rcx = image+0x77ae4a8 (the lock), r13 = image+0x77ae4c8 (the guard).
   - rax = 0xffffffff00000000: the lock's initial value.
4. Caller chain:
   - #1 0x144e319c0 is a wrapper: `(size, align, pool)`, always from the top. About 25 call sites use pool 1.
   - #2 0x144e310f0 asks for **0x7fc bytes from pool 1**.
   - #3 0x1404d5880 runs a one-time lazy initialiser (#16, flag byte 0x147651190+idx). It is reached from the game thread's main step: #5 0x144fd1b20, then #6 0x144fd1ad0, then the generic title thread loop #7/#8 0x1423cf210.
   - So a single 2 KB allocation failed because pool 1 was empty.
5. What pool 1 is:
   - Init 0x140cc8170 sets sizes from a game-config object (KB<<10, `[cfg+0x4b8]`) and cursors = size<<32. It is called only from the render-system gameSkeleton init/shutdown callback 0x140cba630, mode 2. That callback is registered twice (0x14589fc00 and 0x1458a31cb, hash 0x9eaf5465).
   - Reset 0x142678480 rotates ring buffers (counts 1,2,3,3: **pool 1 is double-buffered per frame**) and writes cursors = size<<32. It is registered as a gameSkeleton update callback (0x1458a1346, hash 0xab4a1e54), so it runs once per main-loop frame.
   - No other writer of the cursor array exists in .text: all rip-relative references were checked, pdata and leaf code both.
6. What the log shows at the time:
   - The crash came 4.4 s after the first log line (about 7 s after process start). Frame 256 was presented at 40.80, `core_licenses_data.rpf` opened at 40.78, the trap came at 41.08.
   - The relaunch passes the same point (frame 256 at 12.82, licenses at 12.82) and goes on. In the crash run, the `slot=0x1c8 calls=16384` unimplemented-pipeline warn came before the licenses file, and in the relaunch after it. Ordering differs between the two runs here, but this does not prove a cause.
   - Our threads at the time: shader translation and host pipelines (20 workers), the dstorage map-decouple line (550 urgent guards' takes found the lock held, 3.18 ms total), and freeze counters at 502 frames/s, 28 running and 176 waiting.
   - No warn or error line from our code in the last 200 lines.

## Ruled out

- **Rust panic:** no `panic =` in any profile, so panics unwind. A panic would print a `panicked` line, and an abort from a non-unwinding frame or `process::abort` ends as 0xC0000409 (`__fastfail`), not 0x80000003.
- **Our breakpoints:** the only one is `DebugBreak()` in `victory-loader/src/thunks.rs:73`. It runs only if `IsDebuggerPresent()`, after logging `unimplemented import ... called`, and then it calls `abort`. Neither the line nor a debugger was present. There is no `core::intrinsics::breakpoint` or asm `int3`.
- **Our exception handlers:** the crash.rs VEH only reports breakpoints and returns CONTINUE_SEARCH. The watch fault path handles only access violations. Nothing raises or re-raises a breakpoint.
- **Batch 8's always-on code (switches 0), read in the diff a12a061a3..921269a71 and 40e1e6bc3..a12a061a3:**
  - `LandBits` (shadow.rs): same bits and same clearing as the old `Mutex<Vec<u64>>`, still under the lock with land_free=0. Out-of-range pages are now skipped instead of indexing.
  - SOLE/OPENING bookkeeping (watch.rs): `note_sole`, `shut_unlocked` and `open_unlocked` do nothing with open_unlocked=0. `open_alone_note` now claims OPENING, but the fault path's `unsole()` already waits out a busy block before it, so a failed claim falls back to the locked open. `settle_unlocked` is one load when SETTLE_N=0.
  - wcnoback XMemVirtualAlloc hook (xmem.rs) and fc05a1b5 texture spans: bookkeeping only. They never change a return value or title bytes.
  - autotrim: no thread with AUTO_TRIM=0.
  - The worst any of these can do to the title is an access violation or a hang on guarded GPU memory. None of them can reach the title's `.data` cursor. They can only change timing.

## Candidates (ranked)

1. **Title ordering or timing race (most likely, ~65%).** The game thread's one-time initialiser #16 allocated from pool 1 before the render-system mode-2 init had set up the pools. The cursor was the all-zero `.data` state (r14 = 0, rbx = 0, all consistent). On the console the order is held by timing alone. Our different load timing (cache-warm shader path, fast DirectStorage, guard-lock waits) can reorder it now and then.
2. **Per-frame exhaustion of pool 1 (~30%).** One main frame allocated more than pool 1 holds before the per-frame reset (for example, a long main-thread frame during load while other threads allocate from pool 1). It is less likely because the full cursor read exactly 0. A top-down exhaustion that also leaves bottom 0 and top exactly 0 is about a 1-in-16 coincidence among the possible remainders.
3. **Batch 8 code (under 5%).** It is implicated only as timing. Batch 5/6/7 never hit it, but this is one hit in hundreds of launches of the same title build, and the relaunch of the same exe and config ran clean for 15 min.

## What was done

- Commit **2a0e33c70** on exp/max-batch8 (identity Marsietiss, not pushed): `crash.rs`. On an `EXCEPTION_BREAKPOINT` whose address is in `victory-image-*`, the report adds up to 3 windows (0xc0 before, 0x80 after, cut to the region) of the **writable image data** the registers point at, as quadwords with `module+rva`. It only adds report lines. No switch, and no behaviour change. For this crash, rsi's window covers the pool sizes, counts, bases and **cursors (0x1477ae340..0x360)**, and the rbp/r13 window covers the lock and guard.
- Tests (victory-loader, own target, BUILD-HOLD taken and released around each cargo call):
  - `a_title_breakpoint_shows_the_pool_state_its_registers_point_at` replays this crash's exact registers and checks the windows.
  - `title_data_near_reads_image_data_and_nothing_else` runs on live memory: a static is shown, a stack pointer and a code pointer are not.
  - victory-loader lib 47/47 pass. Clippy adds no new warnings; the 4 transmute warnings in write_sites.rs were already there.
  - Lock tests were not rerun: nothing in watch.rs or shadow.rs changed.
- Lean exe built: `W\build-max-batch8\victory-batch8-crashdiag.exe` sha256 **6921fd32...** (= 921269a71 + 2a0e33c70). The play-coolfox `victory-batch8.exe` is untouched (05823bc3).

## What a run should show

Nothing new unless it crashes again. If launch 1 of a later batch-8-class exe (with 2a0e33c70) traps at `victory-image-...+0x31f50` or `+0x3202c`, read the `title data near rsi` window, which starts at image+0x77ae250. The table offsets below are relative to that window start.

| Window offset | Address | Contents |
|---|---|---|
| +0x10 | 0x1477ae260 | 4 dword sizes |
| +0x30 | 0x1477ae280 | ring counts |
| +0xc0 | 0x1477ae310 | bases |
| +0xf0 | 0x1477ae340 | cursors |

- **Sizes and the other pools' cursors all 0:** pre-init (candidate 1). Whether the title or we can order it is then a separate question, and probably only "slow the game thread's early lazy init", which is not a contract fix.
- **Sizes non-zero and pool 1's cursor top near 0 while others are non-zero:** exhaustion (candidate 2). Look at main-thread frame length around the crash.

No other run is needed for this. Batch 8 need not stay blocked as unshippable on this evidence: the trap is the title's own, and the batch 8 switches were all 0.
