# MAX batch 7 (built 2026-11-30 05:38, not run)

## Exe
- Source: exp/max-batch7ports, worktree `build-max-batch7ports`, tip 40e1e6bc3 (batch6 + SECTION_BY_VIEW + written_at + menu fix). No code changes.
- Build: `cargo build --locked --release -p victory` (lean, no diagnostics), own target dir, 46 s. BUILD-HOLD taken for cargo only and released.
- `victory-batch7.exe` sha256 `293ECDADFA1AD41D0DB3A9B620012B6A9F6349507DDAFA05A4B6890EDC725C9B` (13,326,336 B)
- `victory-batch7.pdb` sha256 `DE896550E401093FC458A9209F76F6C62C804CC7672B5492C04909B4558548FB`
- The same bytes are in `play-coolfox\` and `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`. The exe contains the picked, written_at and frame-line strings (checked).

## Launchers (both folders, from Play-max-batch6-flight.cmd, cache-max-batch5)
- `Play-max-batch7-flight.cmd` (the test, run tag max-batch7-flight). These are set after the VICTORY_ wipe (line 10):
  - `SHOW_NEW_ONLY=0` (line 234, changed in place; it caused texture flicker)
  - batch7 block, lines 244-256: `LATE_WAIT_LISTS_UNLOCK=1`, `PICKED_WRITES=1` (launch-only), `RELAY_COPY=1`, `FETCH_CHECK=1`, `FLIGHT_CAPTURE=0` (MB 256), `PRESENT_DRAIN=0`, `WRITTEN_AT=0` (flip live), `STREAM_TRACE=1`.
  - `LATE_WAIT_LISTS=32` at launch.
  - **Added** `VICTORY_LOG=%VICTORY_LOG%,victory_gpu::picked=info`. Without it the log filter (`warn,...`) hides every picked.rs line, so the run could not confirm the switch took.
- `Play-max-batch7.cmd` (control, run tag max-batch7): the same file without `PICKED_WRITES` and without `UNLOCK`, so the cap stays at most 32. fc shows only these lines differ.

## Kit answer (contract question 1)
- The kit is silent on stores through views picked from the heap. They are ordinary GPU writes to unified memory: no rule in `[kit-ref:798aa357]`, and `[kit-ref:e9704767]` (aliases) says nothing on them either (GDKX 10.0.26100.9661).
- Stage 1 moves ordering **toward** the console. Found buffers are declared with each submission, so no refresh in flight puts older title bytes over what the GPU wrote. On the console the runtime never does that.
- Remaining divergence, unchanged from off: stage 1 does not land. Title memory (CPU reads) still does not see bytes written through picked views, and bytes written before a buffer is found stay on the card (picked.rs:28-31). It is not a new way for CPU refreshes to overwrite GPU bytes. Stage 2 (lands) is the full contract.

## Switch checks (source)
- `written_at` is live. It is in `perf::ALL` (perf.rs:607 `WRITTEN_AT` Live, listed at perf.rs:1247) and in modmenu `SWITCHES` (modmenu.rs:469, ON_OFF_ALT).
- picked_writes is launch-only (`OnceLock`, picked.rs:58-65). The line `a shader stores through views it picks from the heap (VICTORY_PICKED_WRITES=1)` (picked.rs:127) is logged once per picking shader. It is not logged at process start: a background thread logs it about 50 ms after such a shader is first bound, so expect it early in world load or play.

## What to watch
1. **Picked took:** in `victory.log`, look for `a shader stores through views it picks from the heap` (several, about 37 programs exist). Then `a buffer is written through views picked from the heap: 0x...` as buffers are found (about 30 frames to sweep at 32 MB/frame). There is also a per-frame-line `views picked from the heap, per frame (VICTORY_PICKED_WRITES=1): N MB declared ..., M of them found written`. If there is none of these, the switch did not take: stop.
2. **Stretch:** at the stretch spot among NPCs, set late_wait_lists 32 -> 64 live and judge by eye. Stretch was seen within 1-2 min before. Clean at 64 = candidate 1 wins. Stretch still there = picked writes is not the cause.
3. **written_at 0 -> 1 -> 0** in a heavy scene. Compare the submitting thread's `preparing` ms at matched draws. The line `title writes of ours per frame (VICTORY_WRITTEN_AT): a flushed all, b flushed the refreshes they read, c flushed none` appears only while it is on. Large b+c means it is doing work.
4. Texture flicker should be gone with SHOW_NEW_ONLY=0. If it is not, note it.
- Control run (Play-max-batch7.cmd) only if the flight run needs a baseline at cap 32.
