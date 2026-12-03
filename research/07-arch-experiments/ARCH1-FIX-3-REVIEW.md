# ARCH1-FIX-3 review

Diff `git diff 5babc9abc..89835ff77`, `W\build-arch1` (clean). Paths are `crates/victory-gpu/src` unless said. Recipe `tools\bench\recipes\s5c-arch1-6ca32e5f4.json`; the exe hash matches it. Evidence run: `cause-s5-arch1\...\20261203-201516` (FIX-2 exe), `victory.log`.

## VERDICT: DO NOT RUN (as built)

The mechanism FIX-3 claims to unlock did not occur in the measured config. This is an **I_Lim / U_Lim** verdict on this build and run, not on ARCH-1.

## P0: reachability. FIX-3 changes the open set by nothing on the measured run (MEASURED, one run)

Accounting for every "a buffer's host copy is in the card's memory" line, against the final ARCH1 / L0_DMA counters:

| card copies | count | MB | what happened |
|---|---|---|---|
| heap opened | 3186 | 219.8 | opened under FIX-2 already |
| >=4 GiB, **< 512 B** | 334 | 0.1 | = `REFUSED_GATE` 334; FIX-3 refuses them too |
| >=4 GiB, >= 512 B | 132 | 318.7 | = `REFUSED_NOT_PRIVATE` 132 |
| <4 GiB world heap | 1 | 174.0 | views; refused after the gate |
| total | 3653 | 712.6 | balances exactly |

- Under FIX-2 a >=4 GiB copy of >= 512 B with a GPU-RO part could only be a gate refusal. The gate count is used up by the < 512 B copies. So **no copy >= 512 B was refused for being mixed**.
- The 132 were counted as `arch1_ws` under FIX-2, so they had **no** GPU-RO part. They passed the gate and failed `private_whole`.
- The "~177 mixed in REFUSED_GATE" premise (comment at shadow.rs above :1526, recipe `question`, board 20:47) is not supported. At 3150 / 3154 opened the gate count was 224 / 241, and it grew with tiny buffers.

**Sequence:** run FIX-3 -> same 334 refused, same 132 not private (the world heap, which is mixed, now probably counts too: 133) -> ARCH1 direct stays about 0.13 MB/frame, not 18-21. That is a prediction.

**Where the ~20 MB/frame comes from: U_Lim.** Candidates:
- the 132 `private_whole` refusals (inplace.rs:732-742: one VirtualQuery region, private, committed, RW, over the 64 KiB-rounded span of :120-131; which condition fails is not logged);
- the world heap;
- by-address copies (shadow.rs:11084-11140, `l0_dma: None`, never tried, in no counter; whether they set `ub_left` not established).
- Window card copies (:11431) are ruled out here: `VICTORY_CARD_WINDOWS_MB` unset, `VICTORY_WINDOWS_OWN=0`.

**Smallest fix (count only, same exe, then run once):** (1) at the not-private refusal (:1634-1639) log start, len and the VirtualQuery type / state / protect / region end against the span end; (2) split `REFUSED_GATE` into < 512 B and other; (3) split `SKIP_NO_HEAP` bytes into not private / gate / never tried.

## Answers

**1. Off byte-identical: RUN.** New work short-circuits on `arch1_direct()` (shadow.rs:1484, :1560, :1592, :8634; the ARCH1 print block in host.rs ~7510; watch.rs:7115). One nuance: `changes_only` / `send_changed` / `written` are now loaded even when `epoch_ok` is false; no behaviour change.

**2. GPU-RO part of a mixed buffer: RUN WITH CHANGES.**
- **Yes, it goes direct, live, with no upload snapshot.** `arch1_whole` is per buffer (`ub_left`, :8634) and admits runs of any class. For a non-UAV mixed buffer `gpu_ro` is false (:8651) and `!allow_uav && !written` admits even without `ub_left`. The new test asserts that a run in the 0x1404 half goes direct (~:13971-14135).
- **The canary is blind to the PB-23 loss.** It samples live title memory at record (host/send.rs:1022), after the refresh filled the CPU side. A rewrite between refresh and record is in both the sample and the card: 0 mismatched. It only sees record -> execute, which L0_PROMPT shortens and the canary's own stall hides. The deferred path is not sampled.
- The printed "GPU-RO ring is the byte-exact control" is absent in this config (0 per-run opens). `ARCH1 direct` bytes also include GPU-RO bytes of non-UAV mixed buffers.
- Whether mixed buffers' RO parts are rewritten ring slots: U_Lim.
- **P1, latent until a mixed buffer opens.** Smallest fix: also compare the card destination with the CPU side (`card_data()`, what the copy path would have sent) under its own counter. Must-fail test: rewrite title memory after the refresh and before record; the counter must read 1. Or keep runs in GPU-RO ranges off the direct route.

**3. Heap lifetime: RUN.** No release under a card read found.
- `l0_dma_let_go` (shadow.rs:2001-2084): gone -> no layout in progress -> prompt fence **value** (:2046-2050) -> FINISHED (:2053-2062). A 5 s timeout retires the slot, it does not drop it (:2076-2078). A dropped Shadow is covered by `CardPlan._synced` until the card is done (host.rs:3604-3623).
- `lowprivate::back` and the FIX-2 free-path let-go (watch.rs:7103-7120) go through that route.
- The relay path, which this config uses, confirms FINISHED by value (host.rs ~7217-7229, :10647).
- **P2, pre-existing, PR #15 class:** synchronous submit (host.rs:12362-12410) and the non-relay settle (:11285-11378) trust the event wake; the synchronous one advances FINISHED even after warning that it was not waited for. Fix: require `GetCompletedValue() >= submitted`, as host/mapping_fence.rs does. A stale wake there is not demonstrated (U_Lim).

**4. Reachability: DO NOT RUN** (P0 above).

| counter | can it be nonzero on this config? |
|---|---|
| `SKIP_NO_HEAP` | yes (only one with a test positive control); does not say why there is no heap |
| `SKIP_EPOCH` | no: `VICTORY_L0_EPOCH_CLASS` off. Vacuous |
| `SKIP_SEND_CHANGED` | no: `VICTORY_SEND_CHANGED` unset. Vacuous |
| `SKIP_CLASS` | zero by construction |
| `SKIP_GONE` | only during a let-go (0 let-gos in 201516) |
| `SKIP_SPAN` | unlikely: no partial-span heap opened |
| `SKIP_CHANGES_ONLY` | needs a heap plus a changes-only copy; not shown |

The SKIP else-branch also leaves out refused GPU-RO runs. The must-fail test does fail without the fix (by reading: pre-fix `l0_open_eligible` is false for its high mixed buffer; the board reports a revert run; the check log shows it passing, shadow 121 passed). It proves the predicate, not that such a buffer exists in the config.

**5. Corruption / crash: RUN** (no new crash or use-after-release found in this diff).
- **P1, known, carried:** ARCH-1 B4 / RING-PUTBACK on the landed subset. The card holds title bytes as of execution, which differ from the CPU side, and the landing can put them back over newer title writes. FIX-3 should not raise direct traffic here (P0). Any L0-on run: copied save.
- **P1:** title `VirtualFree` / `VirtualProtect` fails (error 87, fail-closed) on pages under a heap, now thousands of heaps. Gaps: let-go finds heaps only through registered buffers; `take(256)` (shadow.rs:2012); overlap uses the buffer range, not the rounded heap span (:2020); `XMemFreeDefault`'s ALLOC_32BIT free has no let-go (victory-hle xmem.rs ~600-635); a second concurrent let-go returns early. A failed decommit would leave stale bytes. "0 let go" does not show no free failed (not logged, U_Lim). Smallest fix: warn with GetLastError when the title's VirtualFree fails (xmem.rs:2711).
- **P2:** thousands of heaps keep pages resident; opens run under the buffers write lock; `prepare_for_l0_dma` restores RW on read-only private regions at any address (whether any is deliberate: U_Lim); the canary stalls the submitter, so no ms from this arm.

## Tried and could not break
Off path; release of a heap under an in-flight copy through let-go, timeout or Shadow drop; the relay's FINISHED; the exe hash; the accounting above (no >= 512 B copy left over for a mixed refusal).

## Not checked, and sources
No build, test or game run. `merge_piece` not read. One run, one scene. graphify-code used for callers (stale snapshot; lines checked in the worktree). GDKX kit and graphify-kit not used: the questions were host code and log, and contract points come only through ARCH-1.md. graphify-notes not used: WORKBOARD grep instead. Exa not used: no outside-behaviour question was settled from the web.
