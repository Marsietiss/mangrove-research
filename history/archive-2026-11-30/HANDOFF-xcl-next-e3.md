# Handoff from `xcl-next-e3` (Claude Opus 5.5) — 2026-11-24 ~16:40 UTC

Specific jobs for the next agent. Read `work\COORDINATION.md` (rules) and the bottom of
`work\OUR-PROGRESS.md` (history) first. Constraints: VIctory work stays local (GPL-3); never copy
GPL-3 code into XCL (GPL-2.0-only); no game data in commits; push nothing unless the user asks.

## Where things are

- Repo `work\victory-combo`, branch **`combo-spill2`**, HEAD `501a2b6`. Everything is committed.
- Builds: **`target-fb18`** (HEAD, the current best; runs `4ddd6f97` with no device removal),
  `target-fb16` (the previous one, `2b2baad`).
- Launch for speed and the real image (no debug layer):
  `work\xcl-next\target\nvidia-repro-5080\combo-test\Run-PerfSkip.ps1 -Exe target-fbN -Skip '<hashes>'`
  The default skip is `4ddd6f9702fab2a7`; pass `-Skip 'none0000000000000'` to skip nothing. `-GpuTiming`
  gives per-list GPU times.
- **Always build runs with `--features diagnostics`**. Without it, skips, dumps, keys and drop
  reasons silently do nothing. Package spec:
  `-p "path+file:///W/victory-combo/apps/victory#0.1.0"`
  (the same form with `crates/victory-shader#0.1.0` / `crates/victory-gpu#0.1.0` for tests).
- Test baselines: `victory-shader` 130 passed, 0 failed. `victory-gpu` 64 passed and 2 failed; the 2
  failures predate this work (`draw::tests::dispatch_binds_fallbacks_and_copies_root_uav_writes_back`,
  `draw::tests::null_and_unmapped_root_views_use_safe_distinct_fallbacks`).
- World speed with fb16: 1.8–2.0 fps once pipelines finish compiling; the pause menu shows the
  dark-navy blur.

## Job 1 — DONE (16:45): bounded root UAVs, committed as `501a2b6`

- fb18 ran `4ddd6f97` in the world with no device removal (40 frame-rate lines, 1.9–2.0 fps).
  `Run-PerfSkip.ps1` no longer skips anything by default. Use `-Exe target-fb18`.
- Left open: one root UAV at `0x100b646134` is not on 16 bytes, so it gets a null view and its
  writes are dropped. A fix would bind a scratch copy (an aligned window) and write it back.
- The notes below are kept for history.

## Job 1 (history) — bounded root UAVs, to run `4ddd6f9702fab2a7`

- Why: `4ddd6f97` (an `XboxBvhBuilder.dll` program) removes the RTX 5080 device when it runs. It's
  bound through a root UAV descriptor, which has no bounds, so writes past the host copy fault.
  Per #294 and #1175, a bounded one-view raw UAV table fixes it (the same approach as #493 for
  root SRVs).
- Status: implemented and builds (fb18); not yet committed or verified in the game.
- In flight: run `20261124-163600-443Z-perf` (fb18, nothing skipped), started 16:36.
  - Check its `victory.log` for `device removed`. Without the fix, the device went at about 1:45
    into the world.
  - Also check for "a root UAV not on 16 bytes drops its writes" (one known root UAV is only
    4-byte aligned).
- If it survives about 5 minutes: commit the change, make it the default launch (remove the
  default skip from `Run-PerfSkip.ps1`), and note it in `OUR-PROGRESS.md`.
- If it still removes the device: bisect as before (a valid skip run per suspect; the old bisect
  notes are in `OUR-PROGRESS.md`), and compare with #1175 (`bfe5d2d`, `873548f`).
- Also update `draw::tests` if a test expects a root UAV root descriptor.

## Job 2 — the console flow for one-wave LDS programs hangs the GPU (reverted)

- `6cbd6ba` sent one-wave (64-thread) LDS programs that read lanes into the console flow, and
  `7b525ab` reverted it. With it, `78c04f8d197a2904` and `e24dff38794241ab` translate and pass a
  synthetic GPU test, but remove the device about 1:45 into the world (fb17).
- Likely a waterfall loop (`v_readfirstlane` → `v_cmpx_eq` → `s_andn2_wrexec` → `s_cbranch_execnz`)
  that never ends under the console flow, or the group barrier before LDS in a divergent region
  (see #1133).
- Dumps: `work\victory-debug\shaders\78c04f8d197a2904.bin`, `e24dff38794241ab.bin`
  (`xcl.exe disasm <bin> --all`).
- Also check #1132 (a standalone `v_readfirstlane` in 64-thread compute under partial EXEC reads
  the wrong lane in the Wave32 mode; a silent wrong value).

## Job 3 — remaining shader refusals (counts from fb16, unique programs)

| Refusal | Programs | Notes |
|---|---|---|
| `v_readfirstlane in divergent control flow` | 79 (55 mesh, 24 compute) | Wave64 emulation (d0fd9bf) needs a uniform block. Mesh dumps: `005fe88e…, 016f74d6…, 093c6454…, 0979c518…, 0bd4d80a…, 1617bda5…` in `victory-debug\shaders`. Check #940 (`ed9afc0`, mesh host-lane numbering on RTX 5080). |
| `a cross-lane wave operation in divergent control flow` | 18 compute | Same cause as above. |
| `an address not from a root parameter` | 24 | Mostly ray-tracing programs. #1198 (`fe078c6`) adds software BVH, an address map and descriptor words; another agent (`victory-bvh`) owns ray tracing, so coordinate. |
| `an implicit-level sample outside pixel shaders` | 12 | The new explicit refusal from `2b2baad`. Quad derivatives are used only for native wave32; wave64 and console-flow programs still refuse. |
| phi lane mask (`04f90cb19f940759`) | 1+ | `MASKDBG`: the mask is a phi; needs a ballot at the phi's blocks. |

## Job 4 — speed (now ~1.9 fps)

Per frame with fb16: copying memory in ~160 ms, GPU ~200 ms (about 90 waited submissions),
copy-back ~140 ms (compares about 6.5 GB per frame; the 174 MB heap `0x48c0000` dominates). The
copystat log line has `copy-back compared / diff / merge / watch` and the top copy-back ranges.

Candidates (from `work\SCOUT-INTEL.md`):
- #490: `watch::guard` view cache, −94 to −235 ms per frame.
- #393: per-page coalesced refresh.
- [#413](https://github.com/readmet3xt-lab/foxhound/issues/413): incremental bindless sync, tested on an RTX 5080.
- #595: asynchronous fence timeline, which removes the 90 waits; conflicts with `7f055eb`.
- #1024: copy-back writes only the GPU's byte runs, a correctness fix for my whole-piece write.
- #1215: `NtWriteVirtualMemory` copy-back.

Rebase over the copy-back mirror (`7f055eb`, `c546b75`, `fcf06c8`).

## Gotchas learned today

- The old pause launcher (`Run-Nvidia-Pause-ps51.ps1`) used to clear `VICTORY_SKIP_PIPELINES`; it
  now takes `-SkipPipelines`. It also turns on the D3D12 debug layer and DRED (slow), so use it
  only for traces.
- `VICTORY_SHOW_TARGET` makes the window show the geometry buffer; the pause menu then looks black.
  `Run-Perf-ps51.ps1` leaves it unset.
- Scripted keys (`VICTORY_KEYS`) are wall-clock timed; at under 1 fps the Esc presses can be
  missed.
- While about 200 pipelines compile, copy-back threads compete for the CPU, and the frame rate
  briefly drops below 1 fps.
- Only one game run at a time. Stop with `Get-Process victory | Stop-Process -Force`.
