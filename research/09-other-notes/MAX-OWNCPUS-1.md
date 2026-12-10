# MAX-OWNCPUS-1: VICTORY_OWN_CPUS ([cool_fox #183](https://github.com/DoubleGhosty/cool_fox/issues/183)) ported by hand, with the two dies handled explicitly

Written 2026-11-30, about 11:20-12:00 PC clock, by the MAX owncpus agent. No game, no push, no exe.
Kit: **GDKX 10.0.26100.9661 (2026.10)**, unpacked text at `[kit-dir:52e6d8ab]` (FILES.txt grepped first). Doc paths below are under `...\[kit-docs-root]/`. No kit text went into code, tests or commits.
Worktree `work\build-max-owncpus`, branch **`exp/max-owncpus`**, from `exp/max-submitsplit` `17b1d9bab`. It has its own `target` dir (seeded from a copy of submitsplit's debug target).

## 1. Kit answer (question 1): which cores a title gets, how it places its threads, what the host should do

**Which cores** (`[kit-ref:5f6922a1]`, "Core indexing", about lines 380-418; already mined in MAX-GDKX-THREADS-1, re-read now):
- The console has 8 physical cores in two clusters of 4. Each cluster has its own L3.
- The 8th core belongs to the system VM, and the title cannot see it. **The title gets 7 cores**: 14 logical processors with SMT, 7 without. SMT is fixed for the whole run.
- OS work is kept to the last two title-visible processors (logical 13-14, one-based, with SMT) and shares them with the title. **The other 12 logical processors run title threads only.**
- On the shared processors the title's threads follow the plain Windows affinity and priority rules (the note under the map).

**How it places its threads:**
- The title sets its own masks.
  - The binary imports `SetThreadGroupAffinity`, `GetThreadGroupAffinity`, `GetLogicalProcessorInformation`, `SetThreadPriority` and `CreateThread`.
  - It does not import `SetThreadAffinityMask`, the ideal-processor calls or CPU sets (byte scan, MAX-GDKX-THREADS-1 "Check").
- The kit expects critical threads to be pinned. Its example is a render thread kept on core 1, which a floating worker can stall (`[kit-ref:d506fe2e]`).
- It also suggests masking the second logical processor of the cores that hold the critical threads, so that each of those threads gets a whole core (`[kit-ref:5f6922a1]`, about line 677).
- The title's DirectStorage work runs on the last two cores with the OS, unless the title moves it with `IDStorageFactoryX::SetCpuAffinity` (`[kit-ref:fdb6fa2b]`; directstorage-white-paper about line 277). Our `set_cpu_affinity` logs that mask and does not apply it (`dstorage.rs:340-344`).

**Contract in one line:** the title's masks name processors 0-13 of a machine where every one of them is the title's. Twelve are its alone; two are shared with OS and storage work, never with anything that is not the title's on the other twelve.

**What the host should do on a 9950X3D** (16 cores / 32 logical; two dies of 8 cores; die 0 = logical 0-15, with 96 MB of stacked L3; die 1 = 16-31, 32 MB):
- The title's numbers 0-13 are logical 0-13 here, a core's two threads side by side as on the console. **All 14 fall on die 0**, one L3 (larger than the console's two 4-core clusters). So the title's own masks already mean "7 cores, one cache domain" here without any remapping. Die 0's 8th core (14-15) is the analogue of the console's system core.
- What breaks the contract is everything else on those processors: our threads (submit, translators, pipeline and DirectStorage workers, mapping threads) and the driver's threads, which today float over all 32.
- **The faithful move is to give the title die 0 and keep the host on die 1.** Die 1 is the analogue of the system VM plus the OS cores, where storage work also runs on the console.
  - Nothing in the kit asks the host to remap the title's numbers.
  - The kit's PC guidance (`[kit-ref:a726844b]`, about lines 209-262 and 581-606) prefers CPU sets to hard masks and says frame-critical threads should keep at least 3-4 cores to float on. Both dies keep 8 cores each.
- Not answered by the kit, and not yet observed: which masks the title actually asks for. `VICTORY_THREAD_CALLS_LOG=1` exists since exp/max-threads but has never been run (no `title thread calls:` line in any log under `work\`). The judge run below turns it on.

## 2. What [cool_fox #183](https://github.com/DoubleGhosty/cool_fox/issues/183) does (`gh pr view/diff -R DoubleGhosty/cool_fox 183`, merged as 0ae86023, author waldyss)
- It is one file, `crates/victory-gpu/src/cores.rs` (+87). The idea is from KyleS98/VIctory-Neo `cores.rs`.
- `VICTORY_OWN_CPUS=auto` takes every CPU set whose `LastLevelCacheIndex` is not processor 0's. On a 9950X3D that is **die 1, the die without the stacked cache**. `=<first>-<last>` takes a range of logical processors instead.
- Unset, or a value that names no processor or every processor: nothing changes.
- When the value is set:
  - `SetProcessDefaultCpuSets(ours)`;
  - every `ask()` (the `keep_*_on_fast_cores` callers) does `SetThreadSelectedCpuSets(ours)` before the `VICTORY_FAST_CORES` stage check. So stage 0 is overridden too.
- The choice is made on the first `ask()` (lazily, when the first host helper thread starts).
- [T, 9950X3D + RX 9070 XT, our CPU] typical 17.7 -> 22.3 fps, worst 5.2 -> 17.8, under 10 fps 5/29 -> 0/29. One run each, same route, 5 s log samples.

## 3. Reconcile with what we already have (no duplicates)
| Ours | What it does | With OWN_CPUS |
|---|---|---|
| `VICTORY_FAST_CORES` (default 2), `cores.rs` | CPU sets for our hot helpers on the fastest efficiency class. Both dies are one class on a 9950X3D, so it **asks nothing here** | Overridden: OWN_CPUS returns first (as #183) |
| `VICTORY_CACHE_CORES=1` (off in the batch launchers; A/B "~1.5 ms" then "unresolved", WORKBOARD 864/879/880) | Our helpers on the **larger** L3 = die 0, the title's die | Overridden. It was the opposite idea (ours with the title on die 0). A launch line says so if both are set |
| `VICTORY_TITLE_AFFINITY=ignore` (Marvisak #3635, exp/max-threads `affinity.rs`; not judged) | The title's masks are not given to Windows | **Bad together**: no title thread keeps a mask, so all of them follow the process default onto die 1 and die 0 idles. A warning line is logged; do not combine |
| `VICTORY_THREAD_CALLS_LOG=1` | Log only, pass-through | Use it in the judge run, to see which title threads have masks |
| `VICTORY_TITLE_PRIORITIES` / `title_raise` | Priorities only | Independent |
| [trustno1 #1093](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1093) CACHE_CORES (not ported; MOD30 SUBMIT_CORE judged no gain) | Process default on the V-cache die, pipelines/dstorage moved to die 1 | Not ported |

## 4. Our design (commit on exp/max-owncpus)
- **`auto` and the range are #183 whole** (CLAUDE.md rule 3): the same choice, the same process default, and the same override in `ask()`.
- **Differences (explicit two-die handling):**
  1. The choice is made **at launch**: `victory_hle::runtime::use_console_timers()` calls `victory_gpu::own_cpus_at_launch()` right after the priority class is set, and before any title thread runs (run.rs:303). Unset, this only reads the variable once and returns. It changes nothing else, and no line is logged.
  2. **One launch line** names both sides by logical processor and by L3 size, and says which side has the larger (stacked) cache:
     `own processors (VICTORY_OWN_CPUS=auto): ours 16-31 (16 of 32, last-level cache 32 MiB), the title's 0-15 (96 MiB); the larger cache is the title's; process default set: true. Our threads that ask (...) and every thread that asks nothing (...) run on ours; title threads with a mask of their own keep it`
  3. **Which die `auto` picks is fixed by processor 0, not by cache size.** The title's masks are console numbers from 0, so the title must keep the die that holds 0-13. On a 7950X3D/9950X3D that is the stacked die. If a machine ever lists the stacked die second, the split is the same and the line says "ours (the title's die has the smaller cache)". Tested.
  4. One last-level cache (8C/16T 9800X3D, 6C/12T, Intel hybrid on one L3): `auto` is refused with "one last-level cache: nothing to split", and nothing is asked. A range still works there.
  5. Warning lines for `VICTORY_TITLE_AFFINITY=ignore` (see §3) and a note when `VICTORY_CACHE_CORES=1` is also set.
- **Where each thread goes with `auto` on our 9950X3D:**
  - **Die 1 (ours), by their own selected CPU sets:** victory-submit, -send, -relay, -late-wait, -aside, -heap-sync, -ask-beside, -wide-*, -list-*, the landing helpers.
  - **Die 1, by the process default** (they never ask): the 20+8 pipeline workers, the DirectStorage workers (32, or RT_WORKERS), the mapping threads, freeze counters/holder, the mod menu, and the **driver's and Streamline/DLSS threads**.
  - **Title threads with their own mask (`SetThreadGroupAffinity`) stay on their mask.** If the mask lies on 0-13 it does not overlap die 1, so the mask wins (Windows rule; §5 checks it on this machine).
  - **Title threads without a mask follow the process default onto die 1** (as in #183). That is not console-faithful: on the console every title thread is on title cores. It is the open point. §6 shows how big it is, and §7 gives the follow-up.
- Not changed: priorities, `VICTORY_FAST_CORES` with the variable unset, the affinity module.

## 5. Tests (no game; BUILD-HOLD held around each cargo; `cargo test -j 8 -p victory-gpu --lib cores::`)
- **New, on made-up topologies** (set ids from 256, a core's two threads side by side):
  - `own_cpus_auto_on_two_dies_is_the_die_without_processor_0`:
    - 16C/32T with 96/32 MiB (9950X3D): ours = 16-31 (ids 272-287, not numbers), title = 0-15, "the larger cache is the title's", and the full line text. The console's 0-13 all fall on the title's die. `" AUTO "` gives the same result.
    - 16C/32T with 32/32 MiB (9950X): the same split, "neither".
    - Stacked cache on die 1: the same split, "ours (the title's die has the smaller cache)".
    - Sizes unknown: the same split, "not known".
  - `own_cpus_auto_on_one_die_asks_nothing`: 8C/16T 96 MiB, 6C/12T, and 8C/8T each give "one last-level cache: nothing to split".
  - `own_cpus_unset_is_nothing_and_a_range_is_by_number`:
    - unset, empty or spaces give Unset;
    - `12-19` across the dies leaves the title "0-11, 20-31";
    - ` 16 - 31 ` equals `auto` on the X3D;
    - `8-11` on 6C/12T splits;
    - `0-31` and `0-11` (6C) are refused as every processor; `40-50` and `9-3` as no processor;
    - `1`, `x`, `on`, `16-`, `-3`, `a-b`, `0-300` are not understood;
    - no sets gives "processor 0 is not among the sets".
  - `processor_numbers_are_said_in_runs`: the run formatting.
  - `this_machines_own_cpus` (prints): **this PC: ours 16-31 (32 MiB), the title's 0-15 (96 MiB); the larger cache is the title's.** So `auto` here leaves the stacked die to the title, matching #183's tester.
- **New, the system's behaviour, verified on this PC** (`a_process_default_and_a_threads_mask`, `#[ignore]`, run alone with `--ignored --exact`, 4 runs, all pass):
  - A thread made **before** `SetProcessDefaultCpuSets` ran only on die 1 afterwards ([18, 22, 31], [22], [22, 26]). So the default also reaches threads that already exist.
  - A thread made after it ran on [23] / [22].
  - A thread with `SetThreadAffinityMask(0-13)`, outside the default, ran on [0, 2] / [0, 5]. **The mask wins**, so the title's masked threads keep die 0.
  - Asserted now: before, after and masked.
- **Old cores tests:** 6/6 pass (11 in `cores::` with the new ones; 10 ran, 1 ignored).
- `cargo check -p victory-hle -p victory --features victory/diagnostics`: clean. No new warnings in the touched files.
- Not run: full victory-gpu / victory-hle suites, clippy, release build. Unset behaviour is unchanged by construction: `own_of(None)` returns before any system query, and `ask()` then falls through to the old code.
- **Commit:** `11c1f20d1` on exp/max-owncpus (author Marsietiss noreply; Credit line [DoubleGhosty/cool_fox #183](https://github.com/DoubleGhosty/cool_fox/issues/183) (waldyss), after KyleS98/VIctory-Neo). Not pushed. No exe.

## 6. Judge plan (one batch item; launch-time, so two launches)
- **Exe:** this branch's lean or diag build, merged into the batch-9 line. The switch is launch-only, so it can ride in a batch launcher **as two launchers that differ in one line**:
  - A: `VICTORY_OWN_CPUS` unset (the baseline; byte-identical behaviour);
  - B: `set "VICTORY_OWN_CPUS=auto"`.
  - Both also get `set "VICTORY_THREAD_CALLS_LOG=1"` (log only). Leave `VICTORY_TITLE_AFFINITY` and `VICTORY_CACHE_CORES` unset.
- **First minute of B (stop B at once if any of these is wrong):**
  - the `own processors (VICTORY_OWN_CPUS=auto): ours 16-31 ... the title's 0-15 (96 MiB); the larger cache is the title's; process default set: true` line;
  - the `title thread calls: SetThreadGroupAffinity ... asked mask 0x...` lines, which show how many title threads carry masks, and whether the masks lie in 0x3fff (0-13: the title keeps die 0) or are wide (the default pulls them onto die 1 with us);
  - the `GetLogicalProcessorInformation` topology line.
- **Measurement** at the heavy spot, cap 32, the walk script, **n = 6 matched draws per arm** (walk-then-teleport, as dev.15 onwards). Per arm:
  - median frame ms and fps at matched draws (us/draw);
  - **frames over 50 ms** (count per 1000) and the **worst frame** (pacing `max_ms`);
  - 0-frame seconds (freeze counters).
  - #183's claim is mostly about the worst samples (5.2 -> 17.8 fps), so the >50 ms count and the worst frame decide, not only the median.
- **Verdict rule:**
  - B better on >50 ms frames and worst frame, and median not worse by more than noise (~1.5 ms): make it the batch launcher default.
  - B worse, or the masks turn out wide (title threads on die 1): see §7 before retrying.
  - Stop each launch once its 6 walks are done (STOP-RUN). About 5 min each.
- A Task Manager per-CPU glance (die 0 vs die 1 busy) or `freezelog2.ps1`'s `cpu_total_pct` is a cheap extra, not required.

## 7. Follow-ups (not built)
- **Title threads without a mask.**
  - If the log shows many unmasked title threads, the console-faithful step is to put title threads on the title's die: a pass-through `CreateThread` hook in `affinity.rs` that gives the new thread the title's CPU sets.
  - This only covers threads the title makes through its own import, not ones made from inside host DLLs.
  - Judge it only after A/B above, as its own launch.
- **Title DirectStorage mask:** `SetCpuAffinity` is logged and not applied. Under `auto` our DirectStorage workers sit on die 1 anyway, the analogue of the console's OS cores.
- AMD's "game mode" core parking may park die 1 when Windows takes victory.exe for a game (scout 2026-11-27_1625). CPU sets on parked cores unpark them on demand, but the first wakes may cost latency. Watch the first seconds of B.
