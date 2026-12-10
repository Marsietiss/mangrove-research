# ASK-STAGE-1: what the prep split's "ask" stage is

2026-12-07, Sonnet 5.5, acct 2. Read-only: no code change, no build, no game. Shop fly pose, integration 84fefc132 unless said.

## Verdict
- The ~18 ms of "untimed" wall in the ask stage is the submitting thread **waiting for the heap twin's sync** on the helper `victory-twin-beside` (`twinbeside::join(At::Asked)`).
- The sync is slow because batch 1 carried **`VICTORY_TWIN_SYNC_EXACT=count`** (the tree-flicker observer). Sync without it: 4-5 ms a frame. With it: 15-37 ms.
- `HEAP_HOOKS=take` looked +10.6 ms worse only because it sends ~3.5x more 4 KiB parts, each of which pays the observer's per-part cost.
- **Batch 1 (154835, 155432, 160030, 160348) and the batch-2 asksplit run (161150) carry `count`: their ask / preparing / frame ms are not perf numbers for the stack.** Drop `count` from perf arms.

## S1. What the stage measures, and where the wall goes
**CODE** (`host.rs` at 84fefc132): the stage runs from `lap.stage(GATHER)` (13496) to `lap.stage(ASK)` (13520). Inside it:
1. the wait for the asking made beside, if one was made, else `watch::ask_once` / `ask_uncovered` / `ask_also` (13501-13515);
2. `twinbeside::join(.., At::Asked)` (13519): blocks until the twin sync handed to the helper is done. `VICTORY_TWIN_BESIDE=1` in all these runs.

The split's "by call" set (kernel_asks, guards, refresh_ask, take, stale_runs) has no entry for the join, and it counts calls over the whole preparing, not this stage. So it could never add up to the stage. The join's wait is printed on its own line: `heap twin syncs beside the submitting thread per frame ... the syncs ran N ms on the helper, the submitting thread waited M ms at the joins`.

**MEASURED** (medians of full-scene log windows, ms per frame):

| run | switches that differ | ask | join wait | twin sync ran | twin MB | ask minus wait |
|---|---|---|---|---|---|---|
| 145830 gpustack1 (e25d97134) | none | 6.54 | 1.76 | 4.72 | 4.8 | 4.8 |
| 152826 gpustack2-prof (tracy exe) | none | 6.81 | 1.65 | 5.28 | 9.5 | 5.2 |
| 154151 take84-prof (tracy exe) | take | 5.28 | 1.69 | 3.98 | 33.6 | 3.6 |
| 154835 occlshop | count | 21.56 | 18.81 | 21.81 | 8.8 | 2.75 |
| 160348 occlshop-prof (tracy exe) | count | 21.75 | 19.09 | 21.93 | 8.8 | 2.66 |
| 160030 take84 | take + count | 34.79 | 35.17 | 37.18 | 31.3 | ~0 (the two lines' frame counts differ by ~1 ms) |
| 161150 asksplit, 14:13:36-14:16:27Z (means) | count + ASK_SPLIT=1024 | 16.81 | 13.34 | 16.16 | 8.8 | 3.47 |

**MEASURED, Tracy:** in `occlshop-prof-20261207-160401` the zone `submit: asking the write watch` has 18.20 ms/frame of SELF time on the submitting thread (the join has no zone of its own); `submit: the write watch asked` has 2.21. In the three captures without `count` (gpustack1-prof, gpustack2-prof, take84-prof) the first zone is not among the top zones.

**Why `count` is slow (CODE `heap_twin.rs::send_part`, ~4336-4497):** every non-`0` mode handles each 4 KiB part: copy to the stack, shard mutex + HashMap lookup, `changed_runs`, record write, and a 4,096-iteration loop setting two bits per byte (`set_handed`, `set_known`). `0` is one `memcpy` per run. The observer's twin reads are only 0.66-0.97 ms of it (**MEASURED**, `heap twin exact sync` line). About 7 us per part at 2,271 parts, about 4 us at 8,000 (**MEASURED** arithmetic). Which step dominates is a **GUESS** (the per-byte loop). Class: I_Lim.

**What is left without `count` (~6.5 ms):** join wait ~1.7, and the asking itself ~4-5: kernel time of `submission ask_ahead` + `ask_rest` 1.9 ms (**MEASURED** census 20261206-234319, another scene) plus our own code in `submit: the write watch asked`, 3.3 ms self in gpustack2-prof (**MEASURED**; not split further, U_Lim).

**Frame cost of `count` (GUESS):** tracy-exe means 38.7 ms (gpustack2-prof) against 46.6 ms (occlshop-prof), which also differ in CARD_TIMES and occlusion. Not a paired figure.

## S2. Why `HEAP_HOOKS=take` raised the stage
**MEASURED**, 160030 against 154835 (medians): twin sync 37.2 against 21.8 ms; parts sent a frame 8,013 against 2,271; parts with **no byte changed** 5,881 against 151; join wait 35.2 against 18.8; ask 34.8 against 21.6 (MAX's windows: 31.96 against 21.39).

So take hands the sync many pages whose bytes did not change, and under `count` each costs a compare and a record update. The over-naming was already measured: HEAP-HOOKS-1 line 74 (~3,000 of 4,705 reported pages a frame "asked and found unchanged"). Why the hooks name that many was not read in `heap_events` here (U_Lim).

**take's "SAVED" counter is blind to this (CODE, its own line):** it is the askings replaced minus take's own time. The extra copy is not in it.

**Without `count` take did not raise the stage:** 154151 ask 5.28 against 6.81 in 152826 (both tracy exes, one run each: not a verdict). The 160030 "loss" is therefore confounded.

**Standing limits on take:** TAKE-REVIEW-1 says do not default, experiment only (no correctness observer in take mode). In 160030, `SEEN ONLY` (found written, named by no hook) is non-zero in 70 of 82 windows from 14:02Z, mean 0.47 pages a frame, max 2.47 (**MEASURED**). HEAP-HOOKS-7 S5 explains a descriptor-heap SEEN ONLY as its own judging window; which region these pages are in was not split here.

## S3. Existing switches, ranked
All are merged in 84fefc132. ms are on the ask stage.

| rank | switch | state / verdict | arm and answering line |
|---|---|---|---|
| 1 | `VICTORY_TWIN_SYNC_EXACT` unset (remove `count` from perf arms) | Run in all of batch 1/2. Costs ~15 ms of the stage (table above). Live switch `twin_sync_exact`. | Next perf arm without it. `the syncs ran` ~4-5 ms, `waited` ~1.7, `ask` ~6.5, against ledgered 145830. A direct pairing in one launch: live phases `twin_sync_exact` count / 0 / count. Keep `count` for eye / flicker runs only. |
| 2 | `VICTORY_HEAP_HOOKS=take` + `VICTORY_HEAP_HOOKS_PATCH=count`, **without** `count` | Only plain-exe run was with `count` (confounded). Gain GUESS 0-2 ms. Experiment only, not a default (TAKE-REVIEW-1). | Rank-1 arm plus these two. `ask`, `the syncs ran`, `SEEN ONLY in all` (recipe: ~0). |
| 3 | `VICTORY_ASK_FINE=1` (hold only the asked pages, not everything) | No ledger run found (WRITE-WATCH-1 says never judged). GUESS <= 1 ms: the hold wait is not a top zone of the submitting thread. | Rank-1 arm plus it. `ask` minus `waited` (now ~4-5), tracy zone `write watch: waiting to hold the range`. |
| - | `VICTORY_ASK_SPLIT=1024` (PREP-ASK-1) | Run 161150. **No gain:** 0-2 % of hull bytes not walked (4,062 copies became 4,075 spans); ask minus wait 3.47 against 2.75 (different launches, so noise is not bounded). Its 12-06 premise (one 38 MB heap hull) is not seen now. | None further; 256 / 4096 not worth a launch (GUESS). Ledger verdict is MAX's. |
| - | `VICTORY_ADD_LAST_KEY` | In 161150's phases. It acts on the `steps` stage, not `ask`. | Judge from 161150 `steps`. |
| - | `VICTORY_WATCH_BOUND=1` | Run 022449: no gain; parked, I_Lim. | None. |
| - | `VICTORY_WATCH_SHARE=1` (+ `SHARE_RANGED`, `LANE_PAR`) | `check` runs only: 14 of 61 stamped askings shared; the check at waits never fired, so `1` is recorded as not ready. | None until the check fires. |
| - | `VICTORY_ASK_FLUSH=1` | Ledger rows on older lines (12-02/03), no isolated verdict of ours found; never on integration; needs the picture gate (skinning). Acts on flush copies, not this stage. | None for this stage. |
| - | `VICTORY_ASK_FAST` / `ASK_SERIAL` | Measured loss, ~+3 ms. | None. |
| - | `TWIN_BESIDE`, `TWIN_AHEAD`, `TWIN_JOIN`, `TWIN_LATE`, `ASK_EARLY=2`, `PROT_LAZY=3` | Already on in these runs. | None. |

**Instrument patch:** not needed, the existing lines attribute the wall. Not built. Worth doing when someone is in that code: give the join its own stage so "ask" stops meaning two things.

## For TWIN-EXACT-3 (act before it ships)
`1`, `2` and `count` share `send_part`. `max/twin-exact3` has no commit past 84fefc132 yet. If `=3` keeps that per-part path, the flicker fix costs about what `count` costs here (about +15 ms on this stage at the shop). I_Lim, our code: word-wide bit sets for whole parts is the obvious first cut (GUESS, not measured).

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | Sites 13496-13520; join wait = 18.8 of 21.6 ms (twin-beside line); Tracy self 18.20 ms. Left, not part of the 18 ms: the 3.3 ms of our own code inside the asking is not split further (U_Lim). |
| S2 | done | 8,013 against 2,271 parts, 5,881 unchanged, times the `count` per-part cost; take's counter omits the copy. Why hooks over-name was not read (U_Lim). |
| S3 | done | Table above. No patch needed. |

## Sources
- graphify-notes: used (first call). graphify-code: not queried; the brief named the sites and the `prepsplit::` marks led straight to them.
- Code at 84fefc132, run logs, 4 Tracy text summaries (the `.tracy` files were not opened), WORKBOARD, ledger, PREP-ASK-1, WATCH-BOUND-1, WRITE-WATCH-1, PLAYABLE-2.
- Of the brief's research list: PREP-ASK-1 read; TAKE-REVIEW-1 verdict read (and HEAP-HOOKS-1 by search); LEAD-OUTSIDE-1, HEAP-HOOKS-4, UMA-HOTSPOTS-1, UMA-POSITIVE-2, LANE-FEED-2 only searched for the terms here; WRITER-HOOKS-DESIGN-2 not opened.
- Contracts / kit: not used (nothing proposed here changes what the title sees; take and ASK_FINE keep their own owners' CP-A25 claims, not re-checked). Exa: not used (no kernel-cost question left open).
