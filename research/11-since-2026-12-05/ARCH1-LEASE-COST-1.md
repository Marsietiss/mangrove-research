# ARCH1-LEASE-COST-1 (Opus, no game launched)

Worktree `W\build-arch1-lease`, branch `max/arch1-lease` from `integration` 6a9bccb8b. Switch `VICTORY_ARCH1_HOT` (new
module `crates/victory-gpu/src/shadow/arch1_hot.rs`; hooks in `prot.rs` repair_in / wake, `arch1_lease.rs` resolve,
`arch1_section.rs` admit + say). Default off = no look, no count, no line, today's admission exactly.
Labels: MEASURED (run logs), CODE (worktree file:line), EXA (web, untrusted), GUESS.
Sources: run logs 081502 / 083408 (12-04, lease on / off), 233416 (12-04, PROT_LAZY=3), 044633 (12-05, RO_ONLY=1),
074104 / 074657 (12-06, sync / late, full arch set) parsed with a scratch parser; notes UMA-POSITIVE-1, ARCH1-B1-LEASE-1,
PROT-LAZY-2, UMA-MATRIX-1 rank 6; contracts CP/LD/MEM/WT; kit graph (GDKX 10.0.26100.9661: `gpu-synchronization-scarlett`
pages, nothing beyond what CP-A2/CP-A25 already own); Exa (TLB shootdown / mprotect cost). Code graph: the src-current
snapshot has no arch1_lease nodes (UMA-POSITIVE-1 found the same), so call sites are from the worktree.

## 0. Answer to MAX's 08:0x message first: why ARCH-1 reads nothing in today's runs (MEASURED + CODE)

**Late submission is not the cause.** The runs that carried 9.7-11.9 MiB/frame direct (081502, 233416) and the RO_ONLY run
044633 all logged `submissions are sent to the card without a wait for each (VICTORY_LATE_WAIT=1) most=64`. ARCH-1
and its leases have run under late submission since 12-04. The lease's end is a fence value, never "the next frame" (section 3).

**`VICTORY_HEAP_TWIN=1` is the cause.** It is on in both 074104 (sync) and 074657 (late) and off in every run that had direct bytes.
- heap_twin.rs header (CODE): with the twin on, the title's 32-bit graphics heap is made **private memory** that the kernel watches. Buffers in it are placed in the GPU-upload twin, and "draws ask no refresh of what is placed in it".
- So these reads never become dirty shadow ranges. `send::prepare` (send.rs:1047-1072) never sees them, and `arch1_section::admit` is never called. That is why every `copied_MiB` reason reads 0.000: they count only the runs that reached `admit`.
- The twin line shows the traffic (MEASURED): 074657 "lookups answered by the twin 36841/frame (5381 MB asked)"; 074104 17493/frame.
- ARCH-1 imports **sections** (`inplace::section_source` -> `Cover::Run`). The private heap has none, so the two mechanisms target the same bytes and only one can hold them.
- What reaches `admit` today is residue from other sections: 074657 "small runs=3.0 MiB=0.012"; 074104 admitted 1.1 runs, 0.066 MiB. The sync/late difference lives only in that residue.

Label: **I_Lim** (two of our mechanisms claim the same memory; neither is impossible). ARCH-1 can only carry bytes in an arm with
`VICTORY_HEAP_TWIN` off (or a future twin that leaves the heap section-backed). Choosing between the twin and ARCH-1 for the heap
is a scope/priority decision for MAX. Proposed, not decided here.

## 1. Cost model: where the +14.9 ms goes

Per second -> per frame at the run's rate (081502: 53.9 ms/frame ≈ 18.5 fps; 233416: 40.6 ms ≈ 24.6 fps). ON 081502 vs OFF 083408 (UMA-POSITIVE-1 pair), medians of the ARCH1 SECTION lines.

| part | ON | OFF | ms/frame | where | label |
|---|---|---|---|---|---|
| lease acquire holds (`acquire_us.holds`: `hold_mask` -> `prot::hold` -> `hold_lazy` VirtualProtect, per 64 KiB entry and sub-run) | 116 ms/s | 0 | **6.3** | submitting thread (`card_record`, send.rs `prompt_send` -> arch1_lease.rs `acquire_inner` :580) | MEASURED (thread: CODE) |
| release (lock wait 16 + bypass check 57 + drop pages 136 ms/s) | 209 ms/s | 0 | 11.3 summed | reap / canary / fault threads; bypass check is canary-only (samples > 0) | MEASURED; thread split GUESS |
| VirtualProtect, all callers | 21.5k calls, 451 ms/s (**21 µs/call**) | 20.6k, 144 ms/s (**7 µs/call**) | +16.6 summed | everywhere, including guard holds/drops on copy threads | MEASURED |
| VirtualQuery | 352 ms/s | 210 ms/s | +7.7 summed | | MEASURED |
| arbiter stripe-lock wait | 478 ms/s | 16 ms/s | **+25 summed** | every thread that holds/drops/guards | MEASURED |
| title stalls (stores into leased pages wait for the fence) | 323/s, 243 ms/s | 0 | 13 summed (≈17 stalls/frame) | title threads | MEASURED |
| frame | 53.9 ms | 39.0 ms | **+14.9** | preparing +15.6 = card_record +9.9 + copies +5.8 | MEASURED (UMA-POSITIVE-1) |

What the numbers say:
- **Syscalls per lease and lease count** (CODE + MEASURED 233416):
  - One lease per section handle per submission.
  - One `prot::hold` per (64 KiB view entry × run of sub-pages), and one VirtualProtect per 64 KiB group not yet read-only (`hold_lazy`, prot.rs ~715). A 1 MiB run costs 16 calls, each under its stripe lock.
  - `vp_by[hold_lease]` 1958/s ≈ 80/frame and `[drop_lease]` 1399/s ≈ 57/frame, for 11.9 MiB ≈ 190 groups/frame.
  - Each hold call costs ~55 µs on the submitting thread (132 ms/s / 2.4k).
- **The calls cost 3× more with leases on.** The guard traffic (~10k hold + ~10k drop calls a second) is the same in both runs, so the extra cost is per-call, not per-count.
  - EXA (OpenBSD mprotect slides; Amit et al. 2020; numaPTE): removing a permission must flush the TLBs of every core that runs a thread of the process (IPI shootdown, several to tens of µs). Lease holds remove write permission from pages the title's threads use right now.
  - CODE: the call runs under the arbiter's stripe lock, so other threads queue behind a slow call. That is the 30× stripe wait.
  - So the extra cost lands on the copy threads too (+5.8 ms copies, same MB). Split between IPI and lock queueing: GUESS.
- **Re-protection at release** is the second flip each frame (`drop_lease` ≈ 57/frame). Granting permission can be lazy on some kernels (EXA, OpenBSD); whether Windows skips the shootdown on RO->RW is U_Lim.
- **Lock contention with the write watch:** the guards use the same stripes (prot.rs `stripe()`). MEASURED wait 478 vs 16 ms/s.
- **RO_ONLY=1** (044633, MEASURED) shows the flip is the cost:
  - Lease VirtualProtect drops to ~0 (hold 7/s, drop 9/s); acquire holds 5.3 ms/s (0.2 ms/frame); lease_ms 65 ms/s.
  - But only 1.9 MiB/frame goes direct, and 8-9.5 MiB/frame are refused `not_ro`.
  - CODE: a refused page never becomes read-only again (nothing protects it but a lease it is refused), so RO_ONLY ratchets to ~0.
  - The remaining protection cost in that run is the guards (21k calls/s, 379 ms/s), which are not leases.

## 2. Candidates (weighed by the model)

| candidate | removes | title can observe | rule | if a write races the card read | verdict |
|---|---|---|---|---|---|
| A. One VirtualProtect per coalesced run per frame (across 64 KiB groups / leases) | part of the 6.3 ms hold count (≈80 -> ≈runs/frame ≈60; GUESS ~2×) | as today | as today | as today (blocked) | I_Lim: one call must hold several stripe locks at once (new lock order) and still flips every frame, so the shootdown/IPI per call stays. Small win, real risk. Not built. |
| B. Lease held across frames, release by the title's own store (fault-driven) = arbiter stage B (`PROT_LAZY` 2/4: last drop leaves the page read-only **idle**, the next lease takes it with no syscall) | both flips for pages the title does not write (hold 6.3 ms + drop) | WT-A4 / MEM-A11: a title VirtualQuery sees read-only on idle pages (already the stage B condition; sign-off needed). WT-A1: a store into an idle page faults and is resumed (time only, SILENT). WT-A20: kernel writes into idle pages, gaps listed in PROT-LAZY-2 | CP-A25 kept (lease semantics unchanged) | blocked until the read's fence, as today | EXISTS (PROT-LAZY-2, reviewed). Alone it still flips every page the title writes each frame (hold + fault + give-back + stall). |
| B+. B plus a **hot-page admission gate** (built) | the flips and stalls of the pages the title writes: such a run takes the CPU upload for a backoff window | nothing new beyond B (the gate only refuses; a refused run is today's CPU path) | CP-A2 / CP-A25 kept for refused runs (refreshed this frame) | the lease is unchanged: blocked until the fence. A missed or stale mark costs a flip or stall, never a lost write | **BUILT** |
| C. Write-watch bits / existing guards as the observer, redo the read | all flips | — | — | — | ARCH-1 memory is section-backed and MEM_WRITE_WATCH is a VirtualAlloc-only flag: I_Lim (OS API). Our guards are themselves protection (Kind::Guard), so no flip is saved; RO_ONLY already uses guard-held pages. "Redo the read": the card has already read mixed bytes by the time a write is seen, and redoing means re-executing the list: I_Lim (very high cost), U_Lim (feasibility). Not built. |
| D. Epoch/fence batching of release | drop flips | as today | as today | as today | Subsumed by B (stage B release makes no call). Not built. |
| (rejected 12-04) lease linger | — | — | — | — | Not rebuilt. What is different here: linger kept LEASES alive past their fence, so stores stalled and 629 were bypassed. Stage B keeps no lease: an idle page has no fence and a store into it is resumed at once (prot `repair_idle`). |
| (not built) copy-queue prompt | stalls | | | | Not touched. |

## 3. Design built: `VICTORY_ARCH1_HOT=1` (+ `VICTORY_ARCH1_HOT_MS`, default 50)

- **Gate** (arch1_section.rs `admit`, after the UMAPOS levers): a run whose title-view 4 KiB pages include one marked hot (window not over) returns `None`. The CPU upload then takes it: no lease, no flip.
- **Marks** (leaf mutex `HOT`, page -> until/level), from three sources:
  - (1) a title store into an idle page: `prot::repair_in`, only the faulting page;
  - (2) a title store into a leased page: `arch1_lease::resolve`, before the stall;
  - (3) a kernel write that woke idle pages: `prot::wake`, ranges ≤ 16 MiB.
- **Backoff:** the window is 50 ms. A page written again within 2× its window after it ran out doubles it, up to 64× (3.2 s). A page quiet for 4× its window is pruned and starts over.
- **Steady state** (CODE + stage B):
  - a quiet page is flipped once (its first lease), then held idle at no syscall per frame;
  - a hot page is copied, at no syscall;
  - a page changing between the two pays one flip per transition.
- **The ordering rule: which fence ends a lease** (unchanged by this work, CODE arch1_lease.rs `Target`). It works with lists in the air: 256 lists, ~99 in the air at peak, measured by MAX.
  - A lease taken at a prompt list ends when `l0_prompt_completed() >= v` (that list's own fence value).
  - A lease taken for a deferred/late submission n ends when `host_fence_completed() >= submission_fence(n)`: the GPU completion of THE submission that carries the read, however many lists are in the air ahead of it. Never FINISHED, never a frame tick.
  - Contracts: CP-A25 Freedom 2 ("once every reader of a range has read it, and not before, the title's next bytes may replace ours") is the end condition. CP-A2: reading later than the submit call is legal while the title cannot have been told the work is done (GX-A12 fence values / GX-A21 frame events). LD-A1: one copy, in place, which a section import is.
  - **Stricter than the contract:** CP-A25 makes a write after the submit call the title's race with no promised outcome, but the lease blocks it anyway. Kept as our design rule, as briefed.
  - **Not covered (U_Lim/I_Lim):** under late submission a frame event (GX-A21, clock-tick origin/flip, PB-23) can tell the title "done" before our fence. The lease still blocks the store (safe), but it stalls longer with deeper queues. That is exactly what the hot gate learns from.
- **Contract ids per piece:**
  - gate refusal: CP-A2 / CP-A25 kept (CPU path, refreshed this frame);
  - lease on an admitted run: CP-A25 / LD-A1 kept as before;
  - idle pages: WT-A4 / MEM-A11 widened (stage B's existing condition, user sign-off), WT-A1 SILENT on time, WT-A20 gaps as PROT-LAZY-2;
  - MEM-A26: not touched (no WC CPU read added);
  - MEM-A10: no new protection call kind.
- **Per-frame line** (target `victory_gpu::shadow::arch1_section`, once a second, only when on):
  `ARCH1 HOT per frame (VICTORY_ARCH1_HOT=1 base_ms= prot_lazy= stage_b=): exercised|NOT EXERCISED (no section run reached the gate); runs looked=; admitted runs= MiB=; to the CPU upload (hot) runs= MiB=; hot marks pages [idle_store,lease_stall,kernel]=[..]; backed_off_longer=; hot pages now=; flips lease_hold_vp= lease_drop_vp= give_back_vp=; idle pages reused (no syscall)= left idle at release=; redo=0 (...)`.
  The flip counters are separate from `vp_by`, which the section line swaps. Lease ms, stalls and direct MiB stay on the ARCH1 SECTION line.

## 4. Tests (prot group = prot:: + shadow::arch1_lease; single-threaded)
- `hot_idle_lease_takes_no_syscall_and_still_blocks_a_racing_store` (level 2). Must-fail cases:
  - a lease on idle pages makes a VirtualProtect;
  - a racing store (the handler core `resolve` on another thread) gets through before the second lease's fence;
  - the stall does not mark the page hot.

  Positive: the store lands after the fence and its bytes show through the other view.
- `hot_gate_learns_a_store_into_an_idle_page_and_lets_it_go_after_its_window`. Must-fail cases:
  - a title store into an idle page is missed (the missed-write case);
  - the mark spreads to a neighbour page;
  - the window never ends;
  - no longer backoff on a quick re-write.

  Off: no look, no count.
- Results / mutations: section 6.

## 5. Game arm (for MAX; not run by me)
One launch, shop, same exe. Base: the 12-05 044633 switch set (ARCH-1 section all + LEASE + L0 prompt/low L0, late
submission on, LATE_WAIT_LISTS as FAST), with:
`VICTORY_HEAP_TWIN=0` (required, section 0), `VICTORY_UMAPOS_RO_ONLY=0` (per MAX), `VICTORY_UMAPOS_MIN_KB=64`,
`VICTORY_UMAPOS_REAP=1`, `VICTORY_PROT_LAZY=4` (stage B + guard records; stage B = the WT-A4/MEM-A11 widening that needs the
user's sign-off; PROT-LAZY-2 review: "4 only after a canary run of 3"), `VICTORY_ARCH1_HOT=1`, `VICTORY_ARCH1_HOT_MS=50`,
canary on for the first launch (`VICTORY_L0_PROMPT_CANARY=1`) as the correctness observer.
Lines that answer it:
- **ARCH1 HOT:** `exercised`; `admitted MiB` ~8-10 (the old not_ro + admitted ≈ 9.7-11.4 MiB) and `to the CPU upload (hot) MiB` small. `flips lease_hold_vp` should fall within seconds from ~80/frame toward the per-frame transition count; `idle pages reused` high; `left idle at release` > 0.
- **ARCH1 SECTION:** `direct_MiB/frame` ~8-10; `acquire_us[..holds..]` from ~116k toward ~0 (so lease ms on the submitting thread near 0); `lease_stalls` / `lease_ms` falling after the first seconds (hot pages learnt); `broken_leases=0`, `bypassed_leases=0`, `judged_divergences=0` (canary); prot_lazy `idle_not_ro=0`, `probe_miss=0`, `give_back_failed≈0`.
- Stop rule: `broken_leases>0`, `judged_divergences>0` with no break, `idle_not_ro>0`, `probe_miss[guard]>0`, or an `unclaimed read-only` ERROR.
- If `hot MiB` ≈ the old not_ro MiB, the title writes those pages every frame and protection cannot win there. Label that U_Lim -> measured, and copying is the answer for those bytes.

## 6. Build / check results
- Commits on `max/arch1-lease`: e5cc6c6c5 (gate, hooks, line, tests) + 7ebb03e2d (test: the stall's mark is read while the store is blocked). Tree clean.
- Exe: `Wuildsrch1lease-7ebb03e2dictory-arch1lease-7ebb03e2d.exe`, sha256 `07daf849c81ad645f34c58959abb82fa6d1f639eba9e1ae2f8bc99946ed1f207`. Built from the clean tree at 7ebb03e2d (CARGO_INCREMENTAL=0, through the lock). It contains the `VICTORY_ARCH1_HOT` strings. MANIFEST.json beside it. Not copied to the rig.
- Focused tests (lock): `hot_*` 2/2 + umapos 3/3 ok.
- Mutations, each reverted after its run (`logsrch1-lease-cost-mut2.log`). Every one FAILS its named test:
  - (a) no mark on the idle-store repair;
  - (b) no mark on the lease stall. It survived the first test version, because the idle give-back after the fence marked the page too; the test now reads the mark while the store is blocked;
  - (c) the window never ends;
  - (d) the idle mark spreads over the whole given-back run.
- check.py, QUOTED: `- 08:24 CHECK build-arch1-lease 7ebb03e2d vs base 6a9bccb8b: hostcopy 11/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 0/1 (1 known); cpuonly_count 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 71/1 NEW: watch::arch2_tests::round2::arch2_round2_canary_does_not_judge_open_or_unconsumed_parts; prot 75/0; 1 NEW FAILURE(S); log check-logs61206-080902-build-arch1-lease.log`
- The NEW arch2 failure is NOT from this change (MEASURED):
  - the same test, built from the BASE 6a9bccb8b sources in this worktree, fails the same way (`test_count("unjudged") >= 2`, arch2_round2_tests.rs:232). It also fails 3/3 on HEAD;
  - this diff touches no arch2 / watch code. In prot.rs the only path change outside the switch is `wake_locked` -> `wake_pages`, which returns its count with the same work.

  check.py's cached base result says it passed; that base run was not on this worktree's sources and build. To add to `tools/check-groups.json` as known (board reference this line) by whoever owns the arch2 group. I did not edit the shared file.
- The `shadow` group did not run to a test result on base or head (known).

## Not verified / limits
- No game run (by brief). How many of the ~9 MiB/frame are pages the title leaves alone is U_Lim: the line answers it.
- Whether RO->RW on Windows sends a shootdown is U_Lim (EXA covers mprotect on other kernels only).
- Alias views: marks are on the faulting view address and the gate looks at the run's view. A write through another view marks that view only, which costs a stall, not a lost write.
- The twin-vs-ARCH-1 exclusivity (section 0) is from code + logs. No run with twin off on the integration exe yet.
