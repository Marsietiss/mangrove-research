# COUNTS-CRASH-1: the "store at 0x0" in run 20261206-163607 (exe integration f07c947d4)

Agent COUNTS-CRASH-1, 2026-12-06. Branch `max/counts-crash` (worktree `W\build-counts-crash`), from integration f07c947d4.
Sources: the run's victory.log and ab-launcher.cmd (env.txt not opened); the image DLL disassembled with objdump; the worktree code.
Not used: graphify-code (not needed: the fault is in title code, the stage code was read by hand at named sites), kit and Exa (no title-visible contract question; the watchdog is the title's own code, read from its bytes).

## 1. Symbolized (MEASURED, by disassembly)

`victory-image-b99f876b74d4a77f.dll` is the title's own image (export name `game_scarlett_master.exe`; `rel045-dev2-check\cause-b1-rev\bvh-runs\cache-0.4.5\images\`), no pdb exists for it. The `.pdb` beside the exe is ours and does not cover it. Disassembled at ImageBase 0x140000000:

| frame | address | what is there |
|---|---|---|
| #0 | +0x23cf683 | `c7 04 25 00000000 21d48b4d` = `mov dword [0], 0x4d8bd421`: the last instruction of a crash function that the title registers as a callback. It stores a constant to address 0 **on purpose** |
| #1 | +0x2215c35 | the title's **hang watchdog thread** (thread proc +0x2215a60, made at +0x2215a20): `call [crash callback]`, then its own `mov dword [0], 0` |
| #2 | +0x2215eca | the title's thread start wrapper |

The watchdog loop, from its code: wake every 1000 ms (Sleep, QueryPerformanceCounter). If one wake took > 2.0 s (suspension), the counters are reset. Two checks:
- **scopes**: a global in-flight count (+0x71b6334) of "long-operation scopes" (push +0xb5b6b0, pop +0xb5b6f0; 64 per-thread slots of 8 QPC stamps at +0x6844a20). If any scope is open for 300.0 s or longer, it crashes.
- **heartbeat**: with no scope open, it compares a heartbeat stamp (+0x71b6338, written by +0x22159f0) with the last value it saw. After **30 wakes in a row with no change** (~30 s) it crashes.

Both routes go through #1 (+0x2215c35). The scope route needs a scope 300 s old, and the process lived 85 s (log 14:36:08 to 14:37:33; MEASURED). So the route was the heartbeat (CODE). The timing matches: the last 5-s frame/stats line is at 14:37:02.50 and the crash is at 14:37:33.33, 30.8 s later (MEASURED).

**No stage stores through a null pointer.** Two smaller corrections, both MEASURED:
- `PROT-OWNER ... at=0x0` is our write watch reporting the title's deliberate store. It is not a cause.
- `exit.txt` says `-1073741819` (0xC0000005), not 0.

## 2. The real fault: a hang about 14:37:03.8 (MEASURED shape, cause U_Lim)

- After 14:37:03.78 (the one-time `VICTORY_LAZY_HOLDBACK` notice, which normal runs also print at the same point of the load) the log has nothing for 29.5 s. No 5-s stats line, no census tick.
- Our frame/stats path stopped, and the title's main loop stopped heartbeating, at the same time. In four normal runs of the same hour, "a sample mask that leaves samples out" and the cutscene lines follow within about 0.6 s of the same point (MEASURED: 163816, 164344, 162856).
- So the six-stage combination **hangs** (deadlock or endless wait) early in the story load, and the title's watchdog turns that hang into the crash.
- The log does not say which thread or which stage hangs. This is U_Lim: no stack of the stalled threads was taken. `VICTORY_STALL_STACKS` was not set in the launcher (MEASURED).

### Per stage (code reading; the null-before-made question and the hang question)

| stage (as launched) | used before its heap/twin/table exists? (CODE) | could it hang the submit path? (rank, GUESS unless said) |
|---|---|---|
| `COPY_ENGINE=pipeab` | no: `Pending` owns its `Shared` in an Arc; no table needed | **1**. **Not a count stage** (CODE, copyengine.rs:45,94): it really moves the submission's front refreshes to helper threads and joins them on a condvar (copyengine.rs:1182-1200), in 8-line turns. It is the only one of the six that changes threading. But at the hang it was in an **off** turn: its line at 14:37:02.5 shows 25 lines not piped and 24 piped, so line 49 started an off turn (MEASURED + CODE copyengine.rs:1560). That makes it less likely, but not excluded |
| `SEM_ROUTE=hotpoolcount` | no: `table()` is a `Mutex<Option<Table>>`; the fault book is lock-free | **2**. Its hooks run on the write-fault path (`written`, `meet`) and take the table mutex at the sweep. A lock in the fault path is the usual deadlock site. `hotpool` (live) alone ran normally, but the count mode is a different branch |
| `TWIN_SYNC_EXACT=count` | no: `note_arguments` returns while off or outside the heap (heap_twin.rs:2360); `sent` lives inside the made `Twin` | **3**. It compares twin parts with title bytes inside the heap twin's sync (`after`/`spans` mutexes) |
| `DESC_BOOK=count` | no unwrap outside tests (descbook.rs:1033/1040 are in tests) | 4 |
| `TWIN_HOME=count` | no: `twin()` is `OnceLock<Option<Twin>>`; `make` returns `Err("no host device")` without a host (heap_twin.rs) | 5. Counts only ("count: nothing changed") |
| `MEM_CENSUS=1` | no: `twin_used_bytes` maps `None` to 0; `host()` is an Option | 6. It runs on its own thread, and census 10 finished at 14:37:02.635, before the stall (MEASURED). Its next tick waits for the stats line that never came |

## 3. What the branch changes (the fix that is possible now)

- `crates/victory-loader/src/crash.rs`: when an access violation is a write to 0 by `mov dword [0], imm32`, the report now says so. New line: `(write 0x0: nothing mapped there; a deliberate store of 0x4d8bd421 to address 0 by the code there, a crash on purpose, not a null pointer: in a title image this is its hang watchdog, fired about 30 s after its main loop stopped; the cause is that stall: VICTORY_STALL_STACKS=10 dumps every thread's stack during it)`.
  - The report reads at most 11 bytes and stays inside the faulting page.
  - Test `crash::tests::a_deliberate_store_to_0_is_not_reported_as_a_null_pointer` uses the run's real bytes. It fails before the fix (the old bracket has no "deliberate"). It also has cases that must not match: a store through a register, a store to address 0x10, and bytes cut at the end of a page.
- `crates/victory-loader/src/stall.rs`: the doc said the watchdog "watches its own scopes". It now also names the heartbeat route (30 wakes) and the 300-s scope route.
- No new switch. Title-visible behaviour does not change: this is report text only (no contract rule touched).

## 4. The run that answers which stage (for MAX)

Use the same exe or the next train exe, the same six stages, and add `VICTORY_STALL_STACKS=10`.
- The dumper fires at 10 s and at 20 s of no frame, before the title's watchdog at ~30 s. In both dumps, the frames that did not move name the stalled lock or wait.
- The run lasts about 1.5 min. End it when `crashes.log` has the second dump.
- If it does not reproduce, the hang is timing-dependent. Then split into {pipeab, hotpoolcount, twin_sync_exact} and {the other three}, both halves with `STALL_STACKS=10`.

## Not verified

- Which stage hangs (U_Lim: no stack). The ranking above is code reading only.
- The new report text was not seen in a real crash (no game launch by this agent).
- Whether the hang reproduces with the same six stages (one run only).
- The heartbeat writer (+0x22159f0) is called from the title's main loop. This is GUESS: its callers were not traced.
