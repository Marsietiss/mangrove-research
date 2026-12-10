# RT-EPOCH-FIX-1: why the epoch rule failed in the game, and the fix (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-epoch-fix` (worktree `W\build-rt-epoch-fix`, from integration 9a06b22b4), commit **ac9c31246**.
Switch unchanged: `VICTORY_RT_REFLECT_CARRY` (live `rt_reflect_carry` 0|1|2|epoch, default 0). Labels: MEASURED / CODE / GUESS.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | Cause (CODE + MEASURED): the title dispatches the miss program `CS_RayMiss` (06bb6e72) with **ExecuteIndirect**; efc76bcf2 put `rtreflect::miss_begin` only after the direct `Dispatch` (draw.rs ~4839), not on the indirect path (draw.rs `execute_indirect` ~7029-7044). So under `epoch` NO miss dispatch ever had a decision open: every ask of `answers_now` found none and answered false. Not the credit cap, not the per-layer views, not cross-thread record order. |
| S2 | done (module-tested; in-game NOT RUN) | ac9c31246: both paths call one helper `State::after_compute_dispatch(list, p, Recorded::Direct/Indirect)` (miss_begin, clear, probe, dump, estimate, owner count: same calls, same order as before on each path, so the commands recorded under 0/1/2 are unchanged). Tests below; the must-fail run on efc76bcf2's draw.rs is in the results. |
| S3 | done | Module tests through tools\lock (results below); queued on the merge train (owner RT-EPOCH-FIX-1); WORKBOARD line written. |
| S4 | blocked (U_Lim) | Cause of the dark car glass NOT established: run 180254's miss image is owned by host rays (749/749, 0 zeroed / 0 left), so it is NOT the stand-ins; whether the car pixels' rays hit, and what, is NOT OBSERVED because the reflection tracer runs Larp's replacement whose ray counters are stubbed (the 'reflection rays' line: traced 0, "tracer 6d7fe774 runs Larp's replacement ... 0 here is no observation"). Ranked GUESSes and the one launch that decides them: section 3. No fix built: a fix without a cause would be the workaround the user ruled out. |

## 1. S1 evidence, run 20261207-175956 (exe 9a06b22b4), window 16:01:37-16:01:47Z (switch to epoch at 16:01:39)
- MEASURED, 'reflection keys' line 16:01:47: `rule in force per lookup carry 0/1/2/epoch: 0/131/0/651`. So the 131 answered are the carry-1 part of the window; **under epoch 0 of 651 were answered**. 651 = 217 a layer: opaque 217 zeroed (the opaque clear), alpha 217 + other 217 left to the title (no stand-in for them).
- MEASURED, same line: `lookups not opened by their dispatch opaque 261, alpha 260, other 261` (= every lookup, also in the carry-1 window before: 250/251/250 of 751) and `asks with no dispatch open 1302` (= 2 asks x 651 epoch lookups: the clear and the owner).
- MEASURED: `tracer dispatches over the credit cap since the start` 3005 -> 3788 = +783 = binds 2349 / 3 = EVERY tracer dispatch of the window: `Epoch::take` never ran once, so `miss_begin` was never reached, while `miss_dispatched` was reached 782 times.
- CODE: the only path that reaches `miss_owner` without `miss_begin` is `execute_indirect` (the direct path calls `miss_begin` under the same `on()` and `miss_layer` guard). Hence the miss program is dispatched indirectly (CODE + MEASURED by elimination).
- VICTORY_HEAP_HOOKS=take (the tree flicker of that run): irrelevant to this count (CODE: it touches no rtreflect / draw dispatch path; MEASURED: the carry-1 window of the same run answered 751/751 and showed the same 'not opened' 751).
- Graph: graphify-code's snapshot predates efc76bcf2 (no `miss_begin` node; `answers_now` callers: reflection.rs `after`, draw.rs `miss_owner`, `follow_ambient`), so the call sites were read in the worktree.

## 2. Tests (crates/victory-gpu/src/rtreflect.rs)
- `every_miss_owner_is_opened_by_miss_begin`: every `self.miss_owner(` in draw.rs must have `rtreflect::miss_begin(` before it in its function; both helper calls present; must-fail on efc76bcf2's shape (and on a commented-out begin). Run against efc76bcf2's draw.rs: see results.
- `an_unopened_miss_reproduces_the_131_of_782_window_and_the_fix_answers_all`: the module's own Epoch / ask / outcome / Tally / line on the measured window (783 tracers, 782 misses from the `other` layer, 131 under carry 1). Not opened: the MEASURED line byte for byte (`782 ... = 131 answered by host rays (opaque 44, alpha 43, other 44) + 0 stand-in ... + 217 zeroed (opaque 217, ...) + 434 left to the title (opaque 0, alpha 217, other 217); unaccounted 0`) and +783 surplus; opened: 782/782 answered, surplus 0.
- `a_tracer_recorded_after_its_miss_on_another_thread_heals_after_one_miss`: the remaining open limit (below), made explicit.

RESULTS (tools\lock, owner RT-EPOCH-FIX-1, CARGO_TARGET_DIR = the handed-back build-rt-reflect-carry target for an incremental build):
- fix ac9c31246: `cargo test -p victory-gpu --lib rtreflect`: **29 passed; 0 failed** (exit 0; 26 old + 3 new).
- must-fail: same commit with draw.rs taken from 9a06b22b4 (= efc76bcf2's), `rtreflect::tests::every_miss_owner_is_opened_by_miss_begin`:
  **FAILED** `left: [7044]` (the indirect path's `self.miss_owner(` in `execute_indirect`), exit 101. draw.rs restored after (worktree clean).

## 3. S4: car glass / paint at the 24/7 (run 20261207-180254, exe 3abfc2b5b, Play-rtflick3, carry 1)
What the log says (MEASURED): miss image 749/749 answered by host rays (opaque 250, alpha 250, other 249), views bound 2241/2241; hit-shading binds 206,283 per 10 s (CS_RaytracingResolve runs); the tracer 6d7fe774 runs Larp's replacement (`VICTORY_PROGRAM_REPLACE=all`, 86 programs, 6d7fe774 replaced at 16:03:07): rays traced / hit / missed NOT OBSERVED (the retargeted file's counters are `VicNoCounts`, a stub). Lane counts: NO OBSERVATION (same reason). The start spot of the profile IS the 24/7 (-2029,-5327), so every run of this profile starts at this car.
So: the reflection IS traced (tracer dispatched, views bound); the miss image is the title's own (not zeroed, not estimated); it is not the stand-ins. Open between: rays hit something wrong (self-hit / stale geometry), hit-shaded wrong, or the title's own weighting.
Ranked GUESSes (none proven):
1. Self-hits on the car's own host geometry (GUESS): the paint and glass show a flat dark colour with fine vertical bands, the look of rays starting on a surface whose host bottom level is not where the raster drew it (a moving / skinned vehicle built from other positions, or another LOD), so the reflection is the car's own inside. Larp's positions pool is not ported (HOST-RT-REFLECT-3: every instance takes the no-positions branch, `rt_triangle` returns RT_NONE, the facing test on the hit triangle is skipped), which removes exactly the console check that rejects such hits (CODE, retargeted 6d7fe774 HLSL ~1821-1840: with no copy the position block is bypassed).
2. Hits found but shaded dark (GUESS): the resolve (CS_RaytracingResolve) shades the V-buffer hit with the wrong instance / material record for vehicles (the bubbly/aquarium family, RT-MISS-1 S4 still U_Lim).
3. The title's own path (GUESS, least likely): console car glass uses screen-space / probe reflection and the RT term is weighted down there.
The launch that decides (MAX's; agents do not launch): reflect62 profile + carry 1 with `VICTORY_PROGRAM_REPLACE` listing the 86 minus 6d7fe7745ab9c6d8 (our translated tracer counts its rays per site) + `VICTORY_RT_DUMP_ONLY=6d7fe774,CS_RaytracingResolve` with `rt_dump=two` at the start spot. Answer lines: 'reflection rays' per site traced / hit / missed (hits vs the A phase); the dump's V-buffer at the car pixels: instance = the car's own and t near 0 -> (1); valid other instances and a dark resolve output -> (2); no hits on the car pixels -> (3) or the far pass. Picture: 30-frame sheet of the car (CLAUDE.md rule) for replace all vs minus 6d7fe774.

## 4. Contract (kit GDKX 10.0.26100.9661, via docs/contracts; own words)
What the console guarantees between the tracer dispatch and the miss dispatch:
- Within one list: packets are processed in their recorded order (GX-A6, the written part), but without a title barrier the tracer's writes and the miss's reads may overlap on the GPU (GX-A5); that barrier is the title's duty. KEPT (we record the title's barriers as they are).
- Across lists: one graphics queue, and the title serialises its threads on it (GX-A11 / CP-A18), so there is one submission order; completion order between lists is SILENT (GX-A6); memory order between submissions comes only from the title's fences / barriers (GX-A4, CP-A6). Lists may be RECORDED on several threads; the kit says nothing that ties record order to submission order: SILENT.
- Our rule decides at record time, in CPU record order (one mutex), because the clear / estimate are recorded into the miss's list before it is submitted (I_Lim: a submit-time decision needs the clear recorded under predication set at submit, not built). CP-A19 (layer freedom: reorder host work inside one submission only if the result equals list order) and CP-A25 kept. The SILENT part is COUNTED on the keys line (`no credit`, `credits held before the lookup 0/1/2/3`), not licensed.
- Design rule stricter than the contract: never answer a miss whose tracer did not run (kept; module tests).
Open limit, labelled (CODE, module test): if a tracer is recorded on another thread just after its miss, the first such miss finds no credit (counted) and the later ones are answered from the banked credit; at a skip onset one miss can take that banked answer (I_Lim of a record-order key; the submit-time route above removes it). The next run's `credits held before the lookup` tells the order: 1/1/1 = interleaved on one thread, 3/2/1 = tracers first, 2/2/1 = a tracer recorded after its miss.

## 5. Sources
- graphify-code: explain `rtreflect.rs::answers_now`, `rtreflect.rs::binds_for` (callers above); `miss_begin` / `tracer_dispatch` not in the snapshot (made by efc76bcf2), read in the worktree.
- Kit: the contracts (GX-A2/A4/A5/A6/A11, CP-A6/A18/A19/A25) and the kit's ExecuteCommandLists and differences-from-PC pages located to confirm the rows exist (nothing copied).
- Exa: not used: the one external fact needed (lists recorded on several threads, GPU order = submission order) is already sourced in RT-FLICKER-1 S4, and the cause turned out to be a missing call, which no outside text can tell.
