# RT-EPOCH-1 (= RT-FLICKER-1 S4): hand-back (Opus 5.5; no game run, nothing pushed)

Design, sources, candidates, contracts and MAX's arm: `notes\current\RT-FLICKER-1.md`, section "S4 = RT-EPOCH-1".

| id | status | evidence |
|---|---|---|
| S1 | done | max/rt-reflect-carry efc76bcf2 (queued on the train, owner RT-EPOCH-1): `VICTORY_RT_REFLECT_CARRY=epoch` (live `rt_reflect_carry` 0/1/2/epoch, default 0 = old rule unchanged); record-order credits + per-layer views, no title frame counter, never answers a miss whose tracer did not run; epoch counts on the `reflection keys` line under every value (unaccounted 0); module tests `cargo test -p victory-gpu --lib rtreflect` 26 passed 0 failed (tools\lock, 17:46). In-game correctness and frame time: NOT MEASURED (MAX's arm). |

## Switch table
| switch | live/launch | values | default |
|---|---|---|---|
| VICTORY_RT_REFLECT_CARRY | live (`rt_reflect_carry`) | 0 = old rule (title counter), 1 / 2 = carry (diagnostic), epoch = RT-EPOCH-1 rule | 0 |

Open limits (labelled): epoch is CPU record order, not GPU order (I_Lim: the clear is recorded before submission);
a second miss of one layer after one tracer is refused (I_Lim: needs a frame boundary or dataflow identity); exact
pairing by the tracer's output image (U_Lim: bindings not mapped).

## RT-EPOCH-FIX-1 (12-07 18:1x): why `epoch` failed in the game, and the fix (details: `notes\current\RT-EPOCH-FIX-1.md`)
- MEASURED, run 20261207-175956 (switch to epoch 16:01:39Z): under epoch **0 of 651** miss dispatches answered (the 131 of
  the 16:01:47 line were the carry-1 part of the window: `rule in force per lookup carry 0/1/2/epoch: 0/131/0/651`); every
  lookup `not opened by their dispatch`; credit surplus +783 per window = every tracer dispatch (no credit ever taken).
- CODE: the miss program is dispatched with ExecuteIndirect; efc76bcf2 called `miss_begin` after direct `Dispatch` only.
  The rule itself (credits + views) was never exercised in the game. The S1 hand-back above said "decided once per miss
  dispatch (draw.rs miss_begin)": that site was not reachable for the miss program (a reachability miss, CONDUCTOR
  'vacuous zero': the keys line DID show it, `unaccounted 751`, under carry 1 before epoch was ever switched on).
- Fix: max/rt-epoch-fix ac9c31246, one helper `State::after_compute_dispatch` for direct and indirect dispatches; tests
  `every_miss_owner_is_opened_by_miss_begin` (fails on efc76bcf2's draw.rs), `an_unopened_miss_reproduces_the_131_of_782_window_and_the_fix_answers_all`,
  `a_tracer_recorded_after_its_miss_on_another_thread_heals_after_one_miss`.
- Proof in the next run under epoch: 'reflection miss image' `N dispatches ... = N answered by host rays` and on the keys
  line `unaccounted 0 (lookups not opened by their dispatch opaque 0, alpha 0, other 0; asks with no dispatch open 0; ...)`,
  surplus no longer growing by the tracer count. Under 0/1 the same keys segment now shows the counterfactual (it read all
  zeros / unopened before).
