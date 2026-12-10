# HOST-RT-REVIEW-1: independent review of HOST-RT-1 stage 1 (7bc63cdbf, max/host-rt on b4ea9748c)

Reviewer: Sonnet, 2026-12-05 23:2x. I did not write this code. Nothing was built, run or
launched: no cargo, because C: is low on disk. I checked mutations by reading the code, not by running them.
Labels: KIT (GDKX 261000 = 10.0.26100.9661, in my own words) / CODE (file:line read at 7bc63cdbf) / EXA / GUESS.

Sources: graphify-code (`ImportResolver`, `Provenance`, `frame.rs::current`, against the src-current graph of 22:09);
the kit (the `d3d12_xs.h` Scarlett header for the BATCHED_DESC2 / XDXR_STREAM_DESC layouts and the build-flag values; the
rehydrate reference page; `[kit-ref:29902493]`, which does not mention threading); Exa (MS Learn page for
GetRaytracingAccelerationStructurePrebuildInfo, the DXR functional spec). The diff itself, read in full.

## Verdict: RUN WITH CHANGES

The count arm is transparent to the title as far as I can tell by reading the code. I found no title-visible change,
and the off path binds exactly as before. Two P1 items should be fixed before the run (both small). If MAX runs it
as is, the run is safe, but a missing frame line must then be read as NOT EXERCISED, not as "the title made no call".

## Q1. Off is byte-identical: YES (CODE)

- Binding site: `apps/victory/src/run.rs:225-228`. The main image is bound through `fidelityfx::Interpose { inner: &bvhbuilder::Interpose { inner: &with_dlls } }`.
  `bound()` is called once, after the bind (`run.rs:228`).
- Default: `VICTORY_HOST_RT` is declared with default "0" (`hostrt.rs:39-43`). `launch_var!` is only a compile-time
  declaration (`victory-core/src/switches.rs:41-45`) and sets nothing at run time. `parse_mode` maps anything other than
  "count" to `Off` (`hostrt.rs:46-51`). `mode()` reads the variable once, through a OnceLock (`hostrt.rs:54-64`).
- When off: `interpose()` returns the inner `Resolution` unchanged (`bvhbuilder.rs:56-58`). `ImportResolver` has
  only one method, `resolve` (`victory-loader/src/resolve.rs:31-33`), so the extra wrapper cannot drop an override that
  `WithTitleDlls` has. `bound()` returns at once when the mode is not Count (`hostrt.rs:382`). No thunk is placed and no
  line is logged. The one exception: an unknown value such as `1` logs one warning, which is intended.
- Other bind sites: `run.rs:218` (title DLLs bound before the exe) and `run.rs:580` (DLLs loaded later) still use the
  plain resolver. That is correct, because the author checked that no title DLL imports the builder (MEASURED, by strings).
- In count mode only, the stdout line "bound ... N hle, N title" moves 4 imports from title to hle. `Provenance` is
  used only for those counts (`windows.rs` `bind_imports`), so nothing else changes.

## Q2. Count mode is transparent to the title

### ABI: all four are correct (CODE against the decorated names and the KIT header)
| import | mangled signature | thunk | ok |
|---|---|---|---|
| prebuild | `QEAAX` (const inputs*, const stream*, info*) -> void | `(usize, *const u8, *const u8, *mut u8)` | yes |
| Batched2X build | `QEAAX` (list6*, UINT, const desc2*) -> void | `(usize, usize, u32, *const u8)` | yes |
| Batched2X rehydrate | `QEAAJ` (list8*, UINT, const desc*, const u64*) -> long | `(..., *const u64) -> i32` | yes |
| copy | `QEAAX` (list4*, u64, u64 (`1` = the same type again), enum) -> void | `(usize, usize, u64, u64, u32)` | yes |

- On x64, `this` is passed in rcx and member functions use the normal Win64 convention, so `extern "system"` is right.
  Every argument is passed through unchanged. The rehydrate HRESULT is returned unchanged. The prebuild out-param
  (`info`) is written only by the DLL; the thunk reads it afterwards.
- Layouts against the KIT header: BATCHED_DESC2 = the 48-byte D3D12 build description, then the post-build count at +48
  (followed by 4 pad bytes), the post-build pointer at +56 and the 16-byte stream description at +64. That is 80 bytes,
  matching `BATCHED_DESC2` / `+BUILD_DESC` in `hostrt.rs:92,270`. The D3D12 inputs (24 B), the geometry description
  (56 B, stride at +48, AABB count at +8 and stride at +24) and the top-level enum (TOP = 0) also match. The console's
  only build flag is `DEHYDRATE` = 0x40000000, so `flags & !0x3F` counts it as intended.
- Rehydrate descriptions: per the KIT, each one must match the original build inputs, so its geometry descriptions are
  real CPU data and reading them is safe.

### Counters, reentrancy and threads
- All counters are `AtomicU64` with Relaxed ordering, and `maybe_report` takes a single CAS on `REPORTED`. Calls from
  several threads are safe. An event on another thread during the swap may be split between two windows; that is
  harmless for averages.
- Reentrancy: the DLL's internal calls do not pass through the exe's IAT, and `after_*` never calls back into title
  code. I found nothing reentrant.
- A panic inside an `extern "system"` thunk aborts the process. The only panic site is `original()`'s `assert_ne!`, which
  cannot fire because the original is stored before the thunk is bound (`bvhbuilder.rs:64-66`). Release builds do not
  panic on arithmetic overflow.

### Extra work the title can observe: timing only (CODE, GUESS on size)
- Per build call: up to 4096 geometry descriptions are read per bottom level, and a `Vec` is allocated on the title's
  thread. Per prebuild: a second read, a second `Vec`, and **one host driver call**. Every 120 frames there is one
  `tracing::info!` on the title's render thread.
- The reads cover only bytes the DLL has just read. Exception: the post-build count, which the DLL also reads. This is
  not a new fault path. U_Lim: if another thread re-protects a page in between, our vectored exception handler sees a
  read from Rust code; I did not check whether it accepts that.
- The cost is unmeasured. The acceptance test ("count vs 0 within the noise floor") needs a second launch to show it.
  See P2-1 for a way to measure it inside the run.

### Is the host prebuild safe on the title's thread? YES (EXA + CODE)
- D3D12 device methods are free-threaded. MS Learn and the DXR spec say the prebuild may look at every CPU field and
  may test GPU addresses only for null; it never follows them. The `STAND_IN` 0x10000 address (`hostrt.rs:538`) is
  therefore legal. `pGeometryDescs` points to a local `Vec` that lives through the call. Build flags are masked to
  0x1F (PERFORM_UPDATE dropped), geometry flags to 3, and formats to ones D3D12 accepts; anything else returns None.
- With the debug layer on, odd inputs (an index count not divisible by 3 for non-53 formats, FAST_TRACE together with
  FAST_BUILD) would log validation errors, but nothing crashes. The prebuild runs on the title's stack inside the
  driver; the title's own D3D12 calls already run Rust and driver code on these threads (GUESS: same depth).

## Q3. Vacuous zero

- **The "N/4 imports observed" count tells "never bound" from "bound".** `bound()` warns with "NOT FULLY OBSERVED n of
  4" when fewer were placed, and the frame line repeats `placed/4`. Caveat P2-3: `PLACED` counts placements, not distinct
  names.
- **It does not tell "no calls" from "not observed" (P1-1).** The frame line is written only from inside a call
  (`maybe_report` from `after_*`). If there is no call, there is no line. The bind-time message even says in advance:
  "none = the title made no call, not zero work" (`hostrt.rs:389`). Absence is thereby written up as evidence. Other
  causes give the same silence: the title reaching the builder another way (a GetProcAddress pointer, a second
  importer), `frame::current()` (counts ended frame waits, `frame.rs:200`) staying below 120, or a run ending before
  frame 120 after the calls. The counts accumulated after the last line are also never written, because there is no
  flush at exit.
- **Would the unit tests fail if the thunks were not installed? No.** The tests call `interpose(mode, ...)` directly.
  Neither `Interpose::resolve` (the wrapper that reads `hostrt::mode()`) nor the `run.rs` wiring is under test. If
  `resolve` passed `Mode::Off`, or `run.rs` went back to `inner: &with_dlls`, all 11 tests would still pass. The run's
  own guard is the 0/4 warning, which still appears as long as the `bound()` line stays. That is acceptable for stage 1
  because the acceptance row asks for 4/4 in the log, but it is a run-time control, not a test.
- **Spot-check of two mutations (by reading; no cargo):**
  - M1, batched stride 80 -> 72: the second description is read at descs+72, so its inputs come from descs+80. That is
    the third description's destination word (low half 0xDE570000, so not top-level) and its type field (count = 1),
    and layout = 0x24 is unknown, so it counts as unreadable. `Built` differs from the expected value, so the test is
    **CAUGHT**. The fixture writes offsets as the literal 80, so the constant cannot move the fixture with it.
  - M6, post-build count read at +52: the fixture puts the count at +48 and 0 at +52. The sum becomes 0 instead of 3, so
    the test is **CAUGHT**.
  - I also read M5 (rehydrate's 5th argument): `SEEN` expects 0x44 in position 5, so it is caught.
- **Mutations that would SURVIVE (by reading):**
  - S-a: in the prebuild thunk, swap `stream`/`info` or pass null for `stream`.
  - S-b: in the build thunk, drop or alter `count` or `list`.
  - S-c: `HostLarger` with `<` in place of `>`.
  - S-d: `after_prebuild` reading the scratch size at `info+16` (the update scratch) in place of +8.
  - S-e: `Interpose::resolve` hard-wired to `Mode::Off`.

  Only two of the four thunks have a pass-through test (rehydrate and copy, `bvhbuilder.rs:175-198`). Neither
  `after_prebuild` nor `host_sizes` is tested at all.

## Findings

### P1-1 Zero calls give no line at all (vacuous-zero rule)
Sequence: count run with 4/4 placed. The title reaches the builder by another path, or the run stops before frame 120
after the calls. No "host ray tracing (count, ...)" frame line appears, and the bind message has already told the reader
that this means "the title made no call". The vacuous-zero rule asks for a positive control here, and there is none.
Smallest fix:
- In Count mode only, call a `hostrt::tick()` where `frame.rs` increments `FRAME`. It writes the line every 120 frames
  even when no call came ("build calls 0.00 over 120 frames"). It also writes once at exit (or at the stop line).
- Replace the bind-time wording with "no frame line = NOT EXERCISED".
- Positive control in the default count config: with `VICTORY_BVH_BUILDER=1`, the builder's compute pipelines are
  dispatched (`pipeline.rs:633` gate). Count those dispatches into the same line, so that "builder dispatches > 0 and
  build calls 0" reads as a broken observer.

### P1-2 Two of four thunks have no pass-through test (test-can-fail rule)
The claim "count mode is transparent" covers prebuild and build, and those are the two that write title-visible
outputs (sizes) and record onto the title's list. Survivors S-a and S-b show that nothing catches a wrong argument
there. Smallest fix: extend `thunks_pass_through` with a `fake_prebuild` (null `inputs`, so `after_prebuild` reads
nothing) and a `fake_build` (`count` 0). Assert all 4 / 4 values in order, including distinct `stream` and `info`, and
assert that the fake's write into `info` reaches the caller unchanged.

### P2-1 Thunk cost is not measured inside the run
Accumulate QPC time spent in `after_*` (and separately in `host_sizes`) and print µs/frame in the line. Then "counting
must be free" is answered by the same launch, not by a second identity launch (the user's day: one run, one answer).

### P2-2 `host_sizes` caches `None` forever, and "not sized" mixes reasons
`DEVICE.get_or_init` caches `None` if `host::existing()` is still `None` at the first prebuild (`hostrt.rs:522-536`).
After that, every ask counts as "not sized", with no log. GUESS: the host device exists by then, because the builder's
constructor takes the title's device. Fix: do not cache the absent case. Count the reasons apart: no device / no tier
1.1 / procedural / format / more than 4096 geometries.

### P2-3 `PLACED` counts placements, not distinct names
`hostrt.rs:371`: if the same name appears in both the import and delay-import tables, the line can say 4/4 while one
of the four is missing. Fix: an `AtomicU8` bitmask indexed by `NAMES`, reporting `popcount/4`.

### P2-4 More than 4096 geometries: the host is sized on a truncated list
`geometries()` caps the list at `MOST_GEOMETRIES`, and `host_sizes` then sizes a smaller structure. That reads as
"host smaller" and biases `host larger in` low. Fix: return `None` (counted as not sized, reason "too many") when
`count > MOST_GEOMETRIES`.

### P2-5 "stream" counts a non-null pointer, not extra options
`PrebuildStream` counts `stream != 0`. Per the KIT, the stream description carries a size. Fix: count it only when
the size word at `stream+0` is not 0. Do the same for the batched description's ExtraOptions size at +64, which is
not counted at all today.

### P2-6 Unwinding across the thunk (U_Lim, low)
The thunks are `extern "system"`, which cannot unwind. A foreign C++ or SEH unwind from the DLL to a handler in the
title would abort the process here instead of reaching that handler. No such handler is known (GUESS: titles are built
without exceptions on these calls). If a crash in count mode shows an abort at a thunk, look here first.

## Q4. Option B against R1-R9 (design note sec. 1-2, 6)

B is sound as a direction: no title offsets, the console path kept as reference, and sizes unchanged. But three
stage-4 holes have no requirement, or no test that can fail on the real configuration:

- **B-1 (P1, design) "skip the DLL build when every walker of the frame is replaced" is unsound for persistent
  structures.** A bottom-level structure is built once and walked for many frames. If the DLL build of X is skipped in
  frame N, and in frame N+k a console walker walks X (a family turned off live, or compare mode), it reads bytes the DLL
  never wrote. Fix: decide the skip per run (every family on from the launch, not live), or force a DLL rebuild of every
  live record before any console walker family comes back. Add an R-row with a must-fail case: toggle one family back
  after a skipped build, then count console walks of unbuilt records.
- **B-2 (P1, design) No requirement that every GPU reader of structure memory is a replaced program.** S1's read
  observer covers CPU reads only (MEM-A26). Once the DLL build is skipped, any unreplaced shader that reads structure
  bytes directly reads stale bytes. Examples: the V-buffer family's triangle-node reads, a header read, or a program
  outside CNF's 85 on our build. Fix: a new R10. Using the by-address page directory, count bindings of unreplaced
  programs that cover a known structure range. Positive control: leave one trace program unreplaced, which must give
  a count above 0.
- **B-3 (P1, design, reachability) R6's test does not reach the path the title may use.** R6 frees a range through our
  HLE `xmem`. CNF needed title-offset detours on `xmem_alloc_wc_256_or_break` / `xmem_free_bvh` plus an arena global,
  which suggests the title may sub-allocate structures inside arenas without an XMem free per structure (U_Lim).
  Exact-address reuse is handled. A new build overlapping an old record at a different start is not: the old record
  stays (a leak, and a stale address match). Fix: drop every record that overlaps [dest, dest+size) on each new build
  or rehydrate. Make R6's must-fail case an overlapping rebuild with no free. Cheap evidence now: count xmem frees that
  cover a seen destination, and builds that overlap an older record (stage 1 or 2).
- **Requirements with no test that can actually fail:**
  - Post-build info: compacted / current / serialized size written where `pPostbuildInfoDescs` asks, visible after
    the fence. This is S2, but there is no R-row and no test.
  - R9: B never places host structures in title memory, so the put-back probe on structure ranges reads 0 by
    construction. LAND-CHANGED's probe is also not on this branch (b4ea9748c), so the test needs that component first.
  - R8: an eye test, so it has no automatic must-fail case. Acceptable as the user's verdict.
- **R1's bar contradicts S3.** R1 demands 0 disagreements including the same primitive index, while S3 admits a
  different tie order. A ray hitting a shared edge can report the neighbouring triangle in a correct host build. Fix:
  count ties (both hit, |Δt| within tolerance, adjacent primitive) apart from disagreements, and set the bar on the
  disagreements.
- R2-R5 and R7 each name a must-fail case that can fail as written (R7 is `off_binds_as_before`; M3 is caught).
- Not covered by any row: VRAM for two structure sets during stages 2-3 on a memory-pressured 16 GB card. Report
  host structure + scratch MB per frame in the stage 2 line.

## What I tried and could not break
- Off binding: the trait-method loss, the side effects of `launch_var!`, the OnceLock warning, the order of the
  fidelityfx wrapper. All unchanged.
- ABI of all four thunks against the decorated names (`this` in rcx, u32/enum widths, `_K1` back-reference, `J`
  return).
- Description layouts against the KIT header (80 / 48 / 24 / 56 bytes, post-build count at +48, TOP = 0, the console
  flag above 0x3F).
- Reads beyond what the DLL read: none, apart from the post-build count, which the DLL reads too. Rehydrate geometry
  descriptions are real per the KIT. Top-level instance addresses are never followed.
- Host prebuild: legal inputs, stand-in addresses allowed by the spec (EXA), no GPU address followed, thread-safe
  device.
- Panic paths in the thunks: none reachable.
- Test isolation: `ORIGINALS` is shared but serialized by `ONE_AT_A_TIME`, and `off_binds_as_before` does not touch it.

## Not checked
- Nothing built or run. The mutation results above come from reading the code; M2/M3/M4 are not re-checked.
- The title's exe import table (taken from the author's MEASURED strings).
- Whether our exception handler accepts a fault from Rust code on a re-protected page (P2 note in Q2).
- The NVIDIA prebuild cost per call.
