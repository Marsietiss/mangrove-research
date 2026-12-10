# HOST-RT-3 restart brief (Opus 5.5, architecture and difficult implementation). No game launch. No sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md, W\CONDUCTOR.md
(whole), W\notes\process\RESTART-0830-COMMON.md, then W\notes\gpu\HOST-RT-1.md WHOLE (design, stages, refutes honoured, sec. 6 next stages,
sec. 7 + 7a the user's sign-off S1-S3 with conditions C1-C3), W\notes\current\HOST-RT-REVIEW-1.md, the HOST-RT-REVIEW-2 note (by name under
W\notes), RT-CONTRACT-REFUTE-A/B.md, W\notes\current\RT-CUBES-1.md (the sibling agent's diagnosis and CNF step list).
You continue a predecessor that stopped on an account limit (2026-12-06 ~11:25 PC). NEVER restart from scratch. Its state:
- Worktree W\build-host-rt3, branch max/host-rt3 (from integration ca38679d9): UNCOMMITTED: crates\victory-gpu\src\hostrt\build.rs and
  build\tests.rs. It reported: "Step 1 (P1-5 + run order) is written"; its first test run failed to COMPILE, it corrected it, and the
  corrected test run had not finished. So: read the diff, run `cargo test -p victory-gpu --lib hostrt` and `-p victory-hle --lib bvhbuilder`
  through the lock, fix, mutation-check the new tests (each must fail under its mutation), commit, queue on the merge train.
Task (unchanged; original in the predecessor's thread, restated): one-commit stages behind VICTORY_HOST_RT, off / count / shadow
byte-identical to today:
1. HOST-RT-REVIEW-2 P1-5: instance descriptions and 3x4 transforms read at EXECUTION from the copy path like geometry (`shadow::existing` +
   refresh at submission; counted refusal when no copy), TLAS instance array by a small GPU pass that rewrites each bottom-level address
   through a title-address -> host-address table (mask 0 for misses, counted); port CNF's INSTANCES pass where it already solves this
   (W\ref\cnf-20261205; GPL-3.0-or-later; credit "larp (CNF)" + file author). Records follow the order lists RUN, not recording order (P1-6).
2. `VICTORY_HOST_RT=compare:<family>`: the title's query also run against the host structure, disagreements counted on COMMITTED results and
   shader-visible outputs (condition C3: equal hit sets are not enough where order is visible; classify the family), positive control (mask
   flip > 0), admission line (queries = compared + refusals by reason, unaccounted 0). Family: the one that lights characters if
   RT-CUBES-1.md names it, else 559d9f01; keep it a parameter.
3. Stage 4 `VICTORY_HOST_RT=host:<family>` for that family, with the C1 read observer (positive control) on the title memory that would
   have held console structure bytes, and the C2 size / overlap / pool-reuse counters, each as must-fail tests. Not default; console path
   (VICTORY_BVH_BUILDER=1, VICTORY_HOST_RT=0) stays working.
CRASH ISOLATION (the user: continue it; it blocks validation of every stage). Facts: run 20261206-110146 (FAST + BVH_BUILDER=1 +
HOST_RT=shadow + CARD_TIMES=1) died in the load ~100 s in: the title's own HANG WATCHDOG (your predecessor's disassembly: thread proc
+0x2215ea0, crashes when a registered thread's stamp is 300 "s" old) after 30 s of log silence, 0 thunk calls, shadow NOT EXERCISED.
Run 20261206-111602 (same but HOST_RT=0) loaded and ran in the world (slow: ~165-180 ms a frame). One launch each, so shadow mode is the
suspect but not proven. Wanted from you, in this order of cheapness: (a) anything in shadow mode that runs at start / DLL load / per frame
on a title thread and can block (locks taken in the HLE free / unmap hook `title_memory_freed` / `title_memory_unmapping`, the frame-tick
line, device / pass creation "ready (tier 1.1, both decode passes made)", the positive-control path): name the lock order and whether a
title thread can wait on it for seconds; (b) a stall detector behind the existing switch family, default off (e.g. VICTORY_STALL_STACKS=1:
when no frame begins for N seconds, log every thread's stack once, with module+offset as the exception handler already prints them), so
MAX's rerun of the shadow arm names the stalled thread; if such a facility already exists in the tree (freeze / FREEZE_HOLDER / relay-wait
logs: check the code graph and the notes graph for "freeze holder", "stall", "watchdog"), say how to switch it on instead of building one;
(c) the U_Lim your predecessor raised: the watchdog fired at 98 s uptime, not 300: check what our QueryPerformanceCounter / Frequency (and
any other clock the title can read) return, and whether BVH_BUILDER / CARD_TIMES change them.
Sources in order: code graph (graphify-code MCP or graphify explain ... --graph W\docs\graph\src-current\graphify-out\graph.json), kit graph
(GDKX 10.0.26100.9661; own words), Exa for DXR build rules. Contract: RT is SILENT in W\docs\contracts; name the rule kept (CP-A25,
GX-A10/A12, LD-A1, MEM-A26) or say SILENT. Limits H_Lim / I_Lim / U_Lim.
Hand back at each solid stage through the merge train (`python -I W\tools\merge_train.py add max/host-rt3 --owner HOST-RT-3 --switch "..."
--worktree W\build-host-rt3`); update W\notes\gpu\HOST-RT-1.md (sec. 5d); one line appended to W\WORKBOARD.md per stage (not UTF-8: shell
`>>` only). The stall detector / crash findings come FIRST if they are quick: MAX reruns the shadow arm as soon as they are on the train.
Cargo through the lock (queues behind MAX's run gates: batch builds). Final reply short: commits, per stage what is built, tests, what a
run must read, NOT verified.
