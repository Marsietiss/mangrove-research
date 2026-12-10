# MAX-GATE-1: hole draws wait for their pipeline at every scene (`gate_always`)

Written 2026-11-30 about 01:25 PC clock by the max-gate agent. No game run, not pushed.

## 1. Build
- Worktree `work\build-max-gate`, branch **`exp/max-gate`**, from `exp/max-batch2` `e92e81464`.
- Commit **`407aed7e5`** "gate_always: draws that would leave a hole wait for their pipeline at every scene". Author Marsietiss (noreply). No fork code was ported, so there is no Credit line.
- Own target dir `build-max-gate\target`. It was seeded by copying the base tree's `debug` and `release` artifacts; the incremental dirs were left out.
- Release exe: `cargo build --locked --release -p victory --features diagnostics`, low priority, under BUILD-HOLD, 53 s.
  - `play-coolfox\mangrove-max-gate.exe` sha256 `FB18845DABDB33C58464916CA8C82A5C359F3447BCD691C009D69966567CA86B`
  - `play-coolfox\mangrove-max-gate.pdb` sha256 `D4CAF9079B37181F884BDAE77B71F337560435FEEB103CE9E05A879C50627F69`
  - The exe contains the strings `VICTORY_GATE_ALWAYS`, `scene start: `, `hole draws waited for their pipelines` and `VICTORY_ENTRY_BURST` (so it still holds batch 2).
- Not staged, no launcher made.

## 2. Console contract (GDKX 10.0.26100.9661, paths under `[kit-docs-root]/`)
- `[kit-ref:8bb7b6a7]` (Return value):
  - Creation returns a finished object.
  - Even a run-time recompile happens inside the call and is reported as a success code.
  - There is no "not ready yet" state that a title could check before drawing.
- `[kit-ref:8de7445a]` (Recompilation): the console's slow case makes the game pause while it compiles. It stalls; it never skips the draw.
- `[kit-ref:82164d29]`:
  - Blending (the colour-block paragraph): a blend is done by the colour block from the shader's export and what the target already holds. A blended draw that is missing leaves the target as it was, which is why blends are the only draws we may drop.
  - Last section: the driver back end caches to keep PSO compile time and memory low. There is no title-side memory admission for pipeline creation.
- Already mined in PIPELINE-SPEED-GDKX.md section 4: R1 (usable at the first draw) and R3 (never dropped). `gate_always` applies R3 to hole draws at any time, within a frame bound.

## 3. What the cold batch-2 run says (bvh-runs\20261130-004156-max-batch2-cold-series-s-play\victory.log)
- **Most of the "270-860 dropped a frame" are not pipelines being made.** The per-reason lines show:
  - `shades ray-tracing hits without BVH, left out`: 419-680 a frame;
  - `a stage of the ray-tracing structure builder, which is off`: 115-186 a frame;
  - a steady 1/frame refused compute `02384a60fda6f2d0`.
  - These are left out on purpose and do the same on a warm cache.
- **Drops for pipelines being made:**
  - 29.6, then 308, then 75.3 a frame (22:42:42, :48, :54Z), and 1.2 a frame at 22:43:20.
  - The last `pso pending` line is at 22:43:32 (drops_total 29,668). No ready-path drop happens after it.
  - So the staircase is the world-entry window.
- **Why the gate let shadows drop:** it was open the whole time (open 22:42:38, never closed). The cause is its 250 ms shared frame budget:
  - The budget was spent. Frames took 295-460 ms, and once the budget is gone every later draw of the frame drops.
  - Compute took most of it. At 22:43:00 compute had 10.2 s waited over 428 pipelines, depth 1.0 s, opaque 4.0 s.
  - The top waits were slow compute: `9faf21803c0d8eea` 4.3 s over 60 waits, never made.
- **Shadow classification (task 2), checked offline** on the run's own book (`cache-batch2-cold-20261130-004156\pipelines`, the 5,708 used pipelines; python -I, counts only):
  - Old rule:
    - depth-only (no targets): 1,075. Of these, 593 have a depth bias (shadow casters), 332 have none, and 150 write no depth.
    - "blend": 735.
    - opaque: 1,366.
    - compute: 1,289.
  - No shadow caster was classed as a blend. The old `leaves_hole` already made them wait, so the staircase is budget, not class.
  - The old rule did drop **40 hole draws at once as "blend"**:
    - 37 blends that **write depth** (hair or foliage-card style; a missing head is plausible here);
    - 1 that writes stencil;
    - 1 with a destination factor of zero;
    - 1 blending into an integer target (which the host turns into an overwrite).
  - 41 opaque pipelines have targets bound with every channel masked off. The new rule classes 1 of them as depth and 40 as other (no colour, no depth written). Both stay holes.
- **The head missing at 22:47:35-22:48:16 is not a dropped draw.**
  - The 1-2 "being made" there are sample-mask twins (`sample-mask pipeline queued` at 22:47:34-43).
  - Their draws use the plain pipeline meanwhile (`made_or_start`, draw.rs:2047-2055).
  - copystat shows 0.0 ms waiting for pipelines, and there is no pending drop after 22:43:32.
  - `gate_always` will not change that moment.
  - Next to look at: the crossfade drawn with the plain pipeline while its twin builds, or textures (about 2,844 waiting for their memory at the time).
- **Memory policy (task 3):**
  - The pipeline admission (`residency::pipeline_limits` -> `pipeline_policy`: 1-2 workers and no prewarm under pressure) runs only with `VICTORY_PIPELINE_PRESSURE=1` or `VICTORY_LOW_RAM_PIPELINES=1` while shedding.
  - Neither was set (the launcher says "#1173 VICTORY_PIPELINE_PRESSURE left unset=off").
  - The run entered `host memory pressure` at 22:42:43 (1,344 MiB free) and never cleared it. That limits only texture prefetch, idle upload storage and the title stock, not pipeline builds or the pipeline prewarm.
  - `limited_host_ram` (31 GB box) only lowers the default worker count, to 8, and the launcher sets 20.
  - **So nothing like [trustno1 #3347](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/3347)'s compile admission throttled this run.**
  - With the policy on, the demand lane would be capped by its active-worker limit. Under `gate_always` the new hole lane is exempt from that limit (below).

## 4. The switch (`gate_always`, env `VICTORY_GATE_ALWAYS`, live: `set_switch gate_always 0|1|2`; default 0 = old path)
- **1.** A draw whose pipeline is still being made:
  - **Hole** (compute, shadow, depth, opaque, other): waits at any time, not only in the world-entry window.
    - The budget is one per frame, shared by all threads: the gate's ms from `VICTORY_FIRST_FRAMES_WAIT` (250 ms with the launchers' `60,250,64`, 250 ms when unset). While the world-entry gate is open, its budget applies.
    - It waits again on every frame. `VICTORY_PIPELINE_WAIT_ONCE` does not skip it.
    - Its pipeline goes into a new **hole lane** (`Queue::holes`). Every general and extra worker takes this lane after passes over the screen and before the demand lane, the requested FIFO and the prewarm. Workers that take passes over the screen alone never take it.
    - The lane is **exempt from the memory policy's worker limit**: past the limit, only the hole lane is taken.
  - **Blend**: dropped at once (counted), so blends never use the holes' budget.
- **2.** As 1, plus: a pipeline known to take long (`library::slow`, the seed's list and this run's) waits in a pool of its own, within a quarter of the budget. A 6-s compute then cannot use up the frame the quick shadow and opaque pipelines need. This targets exactly what spent the world-entry budget.
- **Classes** (`hole_class`, used only with the switch on; `VICTORY_GATE_HOLES` alone keeps its old rule):
  - A draw is a blend only if all of these hold:
    - it writes no depth and no stencil;
    - it writes at least one colour channel;
    - every written target blends into a non-integer format, with a destination factor other than zero (or a min/max op).
  - Otherwise, by what it writes:
    - depth-only with a depth bias = shadow;
    - depth-only with no bias = depth;
    - no colour and no depth = other (kept as a hole);
    - anything else = opaque.
  - Targets masked off count as no colour.
- **Logs:**
  - Every frame line (~5 s), only when something happened: `hole draws waited for their pipelines since the last line (VICTORY_GATE_ALWAYS; class waits/ms): compute n/ms (made, dropped); shadow ...`, with the fields mode, budget_ms, waits, waited_ms, made, dropped_past_budget, blend_dropped, hole_lane_claims, past_memory_limit and queued.
  - Once per scene: **`scene start: N hole draws waited X ms, M dropped (non-hole); K hole draws dropped past the budget`**, with the fields frame, first_requests, window_s, made, by_class, queued and why.
    - A scene is a frame whose draws ask for 32 pipelines for the first time, at most one per 3 s. (World entry asked for 1,061; the later bursts in this log were 30-91; menu frames had fewer.)
    - The line comes 10 s after the scene's start, or at the next scene's start.
  - The world-entry gate lines (`open` / `waited for` / `closed`) are unchanged and also count the waits made through the new path.

## 5. Tests (victory-gpu, debug test profile with diagnostics, no game, BUILD-HOLD around each cargo)
- `cargo test -p victory-gpu --features diagnostics --lib -- pipeline:: perf:: modmenu::tests::perf_switches`: **83 passed, 0 failed**. That is 79 before plus 4 new; the perf default-0 and switch-list tests include the new switch.
- New tests, each also run **alone (`--exact`) 25 times, 25/25 passed**:
  - `holes_are_classed_by_what_their_drop_leaves_out`:
    - shadow (fixed and slope bias), depth, a cascade with masked targets and blend on, hair (a blend writing depth), glass, opaque, an integer target, destination factor zero and max, stencil, nothing written, two targets;
    - it also asserts the old `leaves_hole` answers (old drops marked).
  - `a_hole_waits_within_its_frame_budget_on_every_frame`: 80 ms budget, own test pool. It checks:
    - the first wait is 70 ms or more;
    - a second wait in the same frame takes under 30 ms;
    - the next frame waits again despite `waited_out`;
    - a pipeline made after 20 ms ends the wait early;
    - a blend returns at once and is counted.
  - `the_hole_lane_goes_first_and_past_the_memory_limit`: order, once per pipeline, taken past the limit, never by screen-only workers, and switch off = the old limit.
  - `a_scene_starts_at_its_first_requests_and_not_twice_in_a_row`.
- Full victory-gpu / victory-shader suites not run (left for a gap with no queued runs).

## 6. What judges it in a run
- **Setup:** one cold run, as Play-max-batch2-cold.cmd (fresh empty cache), using exe `mangrove-max-gate.exe` and adding `set "VICTORY_GATE_ALWAYS=2"`. Everything else unchanged (gate `60,250,64`, GATE_HOLES, UNTIL_SCENE).
- **0-90 s after world entry:**
  - The by-reason line `dropped N/frame without a host pipeline: being made` should be about 0 for hole classes.
  - The 5-s `hole draws waited` lines should show `dropped_past_budget` near 0 for shadow, depth and opaque.
  - Frames should be at most about 310 ms (250 + 62) while pipelines are made.
  - Eye check: **no shadow staircase** at entry.
- **Later scenes:** each `scene start:` line. The hole draws should have waited, with `K hole draws dropped past the budget` = 0 or near it. Eye check at each new area or cutscene: shadows and heads.
- **A/B in the same run:**
  - `set_switch gate_always 1` (no slow pool) or `0` at a later new area. With 0 the old wait-once path returns, and its drops show up as `being made` lines again.
  - Stop as soon as one entry and two scene lines with their eye checks are in.
- **Cost to watch:** `waited_ms` per 5 s against the fps line. If waits stay high with `made` low, the hole lane is not keeping up; then read `hole_lane_claims` and the `pso pending` demand p50.

## 7. Risks / not done
- Blends are now dropped at once outside the gate too (before, they waited up to 500 ms or once). Particles and glass can come in a few frames later on a cold cache. This is deliberate: it is what kept holes from waiting.
- Mode 1 can stall frames for 250 ms each while a slow hole pipeline builds (a few seconds at 4 fps), which is the console's stall-not-skip contract. Mode 2 caps the slow ones at a quarter.
- The world-entry burst (1,000+ new pipelines) still cannot finish within 250 ms a frame. The wait ends there, and the prefetch has to cover the rest (PIPE-SPEED-2).
- Sample-mask twins are not waited for (their draws have the plain pipeline). The 22:47 head is not covered (section 3).
- The scene threshold (32 first requests) is from one log. A cutscene asking for fewer gets no line of its own, but its waits are still in the 5-s line.
