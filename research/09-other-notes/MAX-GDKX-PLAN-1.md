# MAX-GDKX-PLAN-1: ranked plan after checking MAX-GDKX-THREADS-1 and MAX-GDKX-TRACKING-1 (freeze 225603)

Read-only. Written 2026-11-30, early (PC clock). Kit **GDKX 10.0.26100.9661 (2026.10)**. Doc paths are under `[kit-docs-root]/`. Code is at `build-max-freeze` `3b20f0cdd`. Verdicts are in the `## Check` sections of both notes.

## What changed after the check
- **The holder was not starved outright.** At 21:06:58.02, `36700: ready, ran in the last 507 ms`. "Ran" means its context-switch count moved (`freeze_holder.rs:203`). So CPU starvation and slow kernel work are about equally likely, and nothing that depends on the cause is proven.
- **The title sets thread masks itself.** The exe imports `SetThreadGroupAffinity`, `GetThreadGroupAffinity` and `GetLogicalProcessorInformation`, and none of them is hooked. The kit's contract is that title cores are the title's alone (`[kit-ref:5f6922a1]`, "Core indexing"). On the PC that is false.
- **Today's split covers unaliased blocks only** (`open_alone_here`, watch.rs:3761). Faults on aliased blocks still call `VirtualProtect` several times under the guards' lock (watch.rs:3650-3672).
- **The title has no read-only alias reservations** (recount of run 081633). The kit's caching rule (`[kit-ref:e9704767]`, remarks) lets cached CPU-only views alias only the cached pool. So CPU aliases fall under the clwb rule, not the fence-only rule.
- **The kit says nothing about streaming stores** into cached-noncoherent memory (`[kit-ref:2ab7229e]`, cached garlic rules). A clwb-only tracker could miss writes.

## Ranked (fixes the freeze class / risk / size / one-run proof)

| # | Change | Freeze class | Risk | Size | One run proves it? |
|---|---|---|---|---|---|
| 1 | **Level 3** from MAX-HOLDER-2: force `guard_lock_split` at `map_decouple=3` (watch.rs:4732). `wait_opening` sleeps after 20 ms. New counters: faults still on the locked path (aliased or arming) with their longest `unguard`, and every `VirtualProtect` over 50 ms with tid, priority and whether the lock was held. | Yes for unaliased blocks, **whatever the cause**. Aliased blocks are not covered. | Low to medium: existing code and tests. Loop the four split tests 500 times first. | Small | Yes. Either a slow protection change is logged outside the lock with no guards' wait over 300 ms behind it, or the aliased counter names what is left. |
| 2 | **Diagnostics, no behaviour change.** Stall lines print priority, base and affinity for the holder and for every running or ready thread (`stacks.rs:157-203` already reads them). Pass-through logs of the title's `SetThreadGroupAffinity` masks, `GetLogicalProcessorInformation` and `SetThreadPriority` (asked and given). A CPU % column in freezelog.csv. C1: faults and re-arms by reservation class and by aliased or not. C1 needs the allocclass fix. | It finds the root and does not fix it. | None | Small | Yes. It answers starvation or memory manager, narrow mask or not, and the class of the block. |
| 3 | **P2** (THREADS-1 §5): while a title thread is inside our locked code, raise it to at least ABOVE_NORMAL. Live switch, `VICTORY_AB` phases. Restore the value our shim last gave, not the value read on entry, and only at the outermost fault. | Yes for aliased blocks too, **if the cause is CPU**. Nothing for the memory-manager reading. | Low: no data effect. It needs #1's sleep, or raised spinners take the opener's CPU. | Small | Partly. Long holds came about 6 minutes apart, so a 10-minute run rarely gets one per phase. #2 shows the holder's priority even so. |
| 4 | **P1**: drop `VICTORY_TITLE_PRIORITIES=0` | Only if the holder was IDLE or LOWEST and the threads ahead of it were at level 8 or lower. Not proven. | Medium. Read only at launch, part of the NX1 set, and its frame-time cost is unmeasured. | None | No. It changes the baseline. It gets its own launch, and only after #2 shows priority 1-8. |
| 5 | **Tracking redesign** (TRACKING-1 §5): (a) open aliased blocks with no lock, building on `VICTORY_OPEN_ONE_VIEW` (watch.rs:1988); (b) a clwb dirty set for the cached pool; (c) hot blocks stay open. Drop the read-only alias item. | (a) is the full fix. (b) and (c) are for frame time. | High: (a) lost a write in Biskwit 7dfa5eb9; (b) can miss streaming stores and needs patched title code. | Large | No. Each needs counters first (C1-C3) and a verify gate of two scenes. |

## Next batch (one launch, 225603 route, `=0` kept so the baseline stays the same)
- Ship #1 for the whole run, #2, and #3 alternating in about 90 s phases.
- Watch for three things:
  - the first `VirtualProtect` over 50 ms (priority, mask, lock held or not);
  - any guards' wait over 300 ms;
  - the aliased-path counter.
- Per phase, read: the seconds with 0 frames, the worst frame, and the heavy fps and ms medians.
- Stop at 10 minutes, or as soon as one slow protection change has been logged in each P2 phase.
