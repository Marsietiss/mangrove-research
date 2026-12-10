# ARCH2-V2-1, STAGE A: is the "copies" number measured correctly? (2026-12-06)

Agent: ARCH2-V2-1 (Fable 5.2, architecture). Worktree `build-arch2-v2`, branch `max/arch2-v2` from integration a2efaf3cf.
No game was launched by this agent. Labels: MEASURED = read from a run log; CODE = read in the source; GUESS = neither.
Stage B (the redesign) has NOT started and waits for MAX's controlled A/B.

## Verdict in four lines
1. The HUD's "copies" (15.1 ms, run 074657) and prep_split's "copies" (8.71 ms, run 081249) are the SAME accumulator
   (`host::PREPARING[0]`), CODE. Inside each run the two agree to 0.1-0.5 ms, MEASURED. The split does not hide ARCH-2 work.
2. The 15.1 vs 8.7 gap is WORKLOAD: the 8.71 sample was taken in 081249's low-draw tail (3730-3970 draws, ~45 ARCH2 batches).
   In 081249's body (6383-6502 draws, ~170 batches) the same line reads 15.5-16.5 ms, like 074657. MEASURED.
3. What the copies clock does NOT cover: write-fault handling on the title's threads, and the summed time of the helpers
   (it books wall time of a spread, not thread time). So "copies" understates ARCH-2's total processor cost. CODE.
4. Not established: how much of the ON-vs-OFF frame gap (35.0 vs 30.3 ms, runs 074657/075255) is ARCH-2 itself and how much is
   the instrumentation that only the ON arm carries. Both ran with stage timing forced on by the old exe (see below).
   The A/B below, with the count arm, is what decides it.

## 1. What "copies" covers (CODE, this worktree, `crates/victory-gpu/src/`)
- One accumulator: `host.rs:1321 PREPARING` ([0] = copies in microseconds, [1] = bytes). The HUD line swaps it once a second and
  divides by frames (`host.rs` ~17428, text at ~17688). `prepsplit.rs:100 copies_us()` reads the same cell at stage boundaries
  on the submitting thread. Same quantity; the split can only miss copies that accrue outside a timed submission's stages.
- Writers of `PREPARING[0]`:
  - `Batch::update` (`host.rs` ~16198): one `Instant` around the whole `shadow.update()`, truncated to whole microseconds per
    call. Runs on whichever thread refreshes (submitting thread or a `victory-wide-N` helper).
  - The spreads (`host.rs` ~16431-16511 front, ~16549 ahead, ~16698 flush) REPLACE the helpers' thread sum by the spread's wall
    time. So copies = wall, not processor time: in 074657 the spread is 12.75 ms wall for 61.9 ms of jobs summed over threads.
  - `fill()`, `retain_changed`, `ask_flush_ahead`: wall on the submitting thread.
- Inside `shadow.update()` and therefore INSIDE "copies": the ask (`nothing_new`), guards lock waits, re-arms, and all of
  ARCH-2's per-range work: shared-block lookup, version-cache checks (`VerCache::clean`, `watch/backing.rs:1043`), batched
  snapshots (`snapshot_in`, `backing.rs:519`), the part copies (`take_now` / `copy_now`, `shadow.rs` ~9327 / ~9452), the
  epoch's whole-block read (`watch/epoch.rs` ~358), `consumed`, `still_closed`.
- OUTSIDE "copies": the write-fault handler (`watch.rs:8440 on_write`), which runs on the faulting title thread. It reaches the
  copies clock only indirectly, when a refresh waits for the guards lock the handler holds. prep_split books it as the `faults`
  item under "others". Also outside: ARCH-1 lease work and the texture clock (`PREPARING[2]`).
- Stage: nearly all ARCH-2 copy time lands in stage `front` (+copies 12.4|13.1 ms ON vs 7.2|7.5 ms OFF, MEASURED).
- Contract: host-side bookkeeping only; the kit says nothing about it (SILENT, nothing title-visible is changed here).

## 2. The three runs compared (MEASURED; two steady windows each, median first|second window)
Folders under `rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-<id>-mangrove-series-s-play`. Follow camera in all three.

| | 074657 ARCH-2 ON | 075255 ARCH-2 OFF | 081249 ON, PREP_SPLIT=2 (body) | 081249 tail (MAX's sample) |
|---|---|---|---|---|
| exe | 77e94c73a | 77e94c73a | 6a9bccb8b | same |
| draws | ~6154 | similar | 6383-6502 | 3730-3970 |
| frame ms | 35.0 / 36.5 | 30.3 / 31.1 | ~39 (not a speed number) | - |
| HUD copies ms | 13.8 / 14.7 | 8.6 / 9.0 | 15.55 / 16.55 | 8.71 |
| split copies ms | 14.0 / 14.7 | 8.79 / 9.08 | 15.55 / 16.01 | 8.71 |
| MB copied per frame | ~25 | ~37 | ~26 | 14-15 |
| ARCH2 batches / blocks per frame | 164 / 448 | - | 170 / 460 | ~45 / ~95 |
| part faults per s | 3810 | - | 3937 | 24-68 per frame |
| write faults per frame | 213 | 271 | 221 | - |
| clock reads per frame (prep_split's own count) | 26.2k | 8.3k | ~118k (74k in the tail) | |

Same second, same run (081249, MEASURED; the split line and the frame line are written 60 us apart from the same swap):

| time | split: preparing = copies + rest | frame line: preparing, copies | draws |
|---|---|---|---|
| 06:15:03 | 31.07 = 17.41 + 13.67 | 31.1, 17.4 ms (27.4 MB) | 6734 |
| 06:15:08 | 27.46 = 14.50 + 12.95 | 27.5, 14.5 ms (25.4 MB) | 6341 |
| 06:15:13 | 30.69 = 16.73 + 13.96 | 30.7, 16.7 ms (25.8 MB) | 6320 |
| 06:15:18 | 31.81 = 16.92 + 14.89 | 31.8, 16.9 ms (28.9 MB) | 6357 |
| 06:15:23 | 29.76 = 16.55 + 13.20 | 29.8, 16.6 ms (27.0 MB) | 6558 |

Five of five agree to the rounding of the frame line (0.05 ms). The split line is per second, the frame line every 5 s over
its last second; both divide the same swapped cell by the same frame count. The 8.71 sample (06:16:02) pairs with the
light-scene frame lines after 06:15:54 (10.1 ms, 15.3 MB, 3970 draws), not with these.

ARCH-1 and heap-twin lines are alike in all three (ARCH-1 0.12-0.13 MB in 11-15 runs, L0 1.6-1.8 MB, heap twin 2575-2595 parts,
10.1 MB): not a difference between the arms.

Exe difference (CODE, `git diff 77e94c73a 6a9bccb8b`): ONE file on this path, `prepsplit.rs` (commit cfa65c215). Before it, an
enabled mod menu (`VICTORY_MOD_MENU`, which all three runs had) forced stage timing to level 1 in every frame; after it, only
while the menu or the F6 plate is on screen. Shadow, watch, ARCH-2, host copy code: byte-identical between the two exes.
Consequence: 074657 and 075255 both ran with stage timing ON although `VICTORY_PREP_SPLIT=0` was set. It cost the ON arm 26.2k
clock reads a frame and the OFF arm 8.3k: an overhead that is not equal between the arms.

### The user's four explanations
| explanation | verdict | evidence |
|---|---|---|
| The split books ARCH-2 copies in a different stage | REFUTED | CODE: one accumulator, all ARCH-2 work inside `Batch::update`. MEASURED: HUD and split agree inside each of the three runs. |
| Workload differences | CONFIRMED as the cause of 15.1 vs 8.7 | MEASURED: the 8.71 sample has ~0.6x the draws and ~0.27x the ARCH2 batches of 074657; 081249's body at matched activity reads 15.5-16.5 ms. Two windows, not one line. |
| Instrumentation changed scheduling or faults | UNDECIDED in size, not the cause of the gap | MEASURED: fault rate unchanged (221 vs 213 per frame); 081249 body reads ~+1.3 ms copies / ~+2.9 ms frame over 074657, at draws that are ~4% higher, so the part due to clock reads cannot be separated. |
| ARCH-2 subpaths insufficiently exercised | REFUTED for the body, TRUE for the tail | MEASURED: batches, blocks, part faults in 081249's body match 074657. |

What stays open after this (why the A/B is needed):
- The ON-vs-OFF gap was measured with unequal instrumentation: forced stage timing (above) plus ARCH-2's own `Timed` clocks
  (`arch2.rs`), which read the clock whenever ARCH-2 is on and are not in prep_split's count. Size: GUESS, of the order of 1 ms
  of thread time; not measured.
- Follow camera, two separate launches: scene drift between arms is not excluded.
- Every per-item cost I derived earlier (version check ~0.4 us, fault ~44 us under the lock, ~0.1 ms per MB copied, lock waits
  31 ms summed vs 3.3 ms) rests on those clocks and is GUESS until the count arm and the A/B agree with it.

## 3. The count arm: `VICTORY_COST_COUNT=1` (new, off by default)
File `crates/victory-gpu/src/costcount.rs`. Off: one relaxed load per site, no other change (byte-identical behaviour; the exe
bytes differ by the added code). On: one relaxed add per event to a counter on its own cache line; NO clock read per item; no
lock; nothing decides by it. A thread of its own (`victory-cost-count`) wakes once a second, reads the counters and every
thread's processor time from Windows (`GetThreadTimes`), and writes one line under `victory_gpu::host`:

`COST COUNT over N frames, per frame: <counters> | processor time per frame: <groups>, process ..., threads sum ... = seen P%`

| asked for | counter(s) | site (CODE) |
|---|---|---|
| version checks per frame | `version_calls`, `version_checks` (blocks looked at) | `watch/backing.rs VerCache::clean` |
| protection faults per frame | `write_faults` | `watch.rs on_write`, every write fault the handler looks at, any thread |
| protection changes per frame | `protect_calls`, `protect_pages` | the arbiter's one call (`prot.rs set_run_old`: all guard arming and opening goes through it), `watch.rs` ~913, `lazy.rs protect` (`watch.rs arch2_protect` is also wired but has no caller in this tree: dead code) |
| copy operations per frame | `copy_ops` + size classes `copy_le256 / le4k / le64k / gt64k`; `updates` (refreshes of a watched copy); `epoch_reads` (whole 64 KiB reads, a subset of copy_ops); `snapshots` | `host.rs copy_mapped_inner` (every safe copy, any caller), the two copies out of an epoch's block in `shadow.rs`, `Batch::update`, `epoch.rs`, `backing.rs snapshot_in` |
| bytes copied per frame | `copy_bytes` (all safe copies), `update_bytes` (what the HUD's MB counts) | same |
| total processor time across title threads | per group: `unnamed(title)`, `victory-submit`, `victory-wide`, `other named`, `this counter`; user+kernel and kernel apart, thread count | `costcount.rs cpu` |

Positive controls:
- Each counter prints its total since the start. A site never reached prints `NEVER`, not `0`. So `version_checks NEVER` in
  the OFF arm means "not observed there" (VERFAST is off), and `0.0 (total 812)` means a real quiet second.
- Processor time: the threads' sum is printed against the process's own figure for the same second (`seen P%`). Far below
  100% means threads came and went inside the second; the group figures are then low by that much.
- Tests (in `costcount.rs`), each with a case that must fail: a real `copy_mapped` moves ops/bytes/size class only when on
  (and nothing when off); a real protection change through the arbiter's call is counted with its pages; an unreached counter
  is not printed as zero; a busy thread named `victory-wide-*` shows >= 100 ms in the wide group and in the process figure.

Known limits (I_Lim, implementation; none proven hardware limits):
- `copy_ops` counts ALL safe copies (textures and others too), not only watched buffers; `updates/update_bytes` is the
  watched-buffer view. Direct `copy_nonoverlapping` sites other than the two epoch copies are not counted.
- Protection changes the title asks for itself (HLE `VirtualProtect`) and the test/probe sites are not counted.
- Group "unnamed" = every thread without a name: the title's threads, but also any unnamed host or driver thread.
- A thread that ends inside a second loses that second's share.
- The counter adds are shared atomics: at ~40k adds a frame the cost is small but not zero (not measured; it is the same code
  in both arms, but the ON arm does more adds).
- NOT run in a game by me. The line's format and the sites are covered by unit tests only.

## 4. The controlled A/B for MAX (one session, pinned freecam pose, same exe)
Exe and commit: see the WORKBOARD line / hand-back (filled at hand-back below).

- Common to both arms: the 075255 switch set (its `env.txt`) + `VICTORY_COST_COUNT=1`, `VICTORY_PREP_SPLIT=0`, mod menu and
  F6 plate CLOSED during the samples (an open menu turns stage timing on again).
- ARM OFF: nothing more (all `VICTORY_ARCH2_*` unset).
- ARM ON: `VICTORY_ARCH2_PARTS=1 VICTORY_ARCH2_BATCH=1 VICTORY_ARCH2_VERFAST=1 VICTORY_ARCH2_COPYFAST=1 VICTORY_ARCH2_CANARY=0
  VICTORY_ARCH2_VERFAST_CHECK_EVERY=16` (the 074657 set).
- The ARCH2 switches are read at start (CODE: not checked for every one of them), so this is two launches unless MAX's
  harness shows they flip live; alternate OFF/ON/ON/OFF at the same pose if time allows.

Lines to read, per arm, over the same steady windows:
1. `COST COUNT` (new): the six counters and the processor time per group. This is the cost that does not depend on the HUD.
2. The HUD line (frame ms, preparing, copies, MB, draws): frame time is the success criterion; draws must match between arms.
3. `prep-split` line: must be ABSENT or level 0 in both arms (if present, the run repeated the old asymmetry).
4. `ARCH2 cost frame` / `ARCH2 batch frame` / `arch2 parts` (ON arm): activity, to confirm the subpaths ran (batches ~160+).
5. The guards-lock line (`guard_lock_line`): waits and takes.

What agreement looks like: if ARCH-2 really costs what the HUD said, ON shows more processor time in `victory-wide` +
`victory-submit` + `unnamed(title)` than OFF by several ms per frame, with fewer `update_bytes`, about the same
`write_faults`, more `protect_calls`, `version_checks` in the tens of thousands, `epoch_reads` in the hundreds. If processor
time is equal and only wall "copies" differs, the cost is waiting (the guards lock), not work. If neither differs, the
5 ms gap was instrumentation or scene drift.

## Sources used
- Run logs (three runs above) and direct reading of the code: the question is where our own clocks start and stop.
- graphify-code: one query; its snapshot is older than this tree and gave noise for these symbols, so lines were checked by hand.
- graphify-notes, the kit graph, Exa: not used. The subject is host-side timing and counting; nothing title-visible, so the
  contracts are SILENT here and no kit rule is claimed. Windows thread-time APIs were taken from the patterns already in this
  code (`timeline/report.rs`, `copystat.rs`), not from the web.

## Hand-back, stage A (09:05)
- Commit: 1eeb6f36a on `max/arch2-v2` (base integration a2efaf3cf). Not pushed.
- Exe: `builds/arch2-v2-1-1eeb6f36a/victory-arch2-v2-1-1eeb6f36a.exe`, sha256
  d866475999db66a7c390314ece15314fbd72bc623bc92084f47034d0648170a0 (+ MANIFEST.json). Not in the rig folder. Not launched.
- check.py (09:01, quoted as far as captured): `CHECK build-arch2-v2 1eeb6f36a vs base a2efaf3cf: ... unified_back 6/0; shadow 0/1 (1 known);
  replan 23/0; lock 231/1 (1 known); foxcopyup 7/0; arch2 71/1 (1 known); prot 73/0; NO NE...` (the end of the line was cut by my own output trimming; the table above it shows new = 0 in
  every group; ten groups NO TESTS RAN;
  the shadow group did not run to a test result on this tree or on the base, so shadow.rs is NOT covered by this check).
- The count arm's own tests are not in a check group: run by hand through the lock, `cargo test -p victory-gpu --lib costcount`
  = 6 passed, 0 failed. Mutation (the copy call and the arbiter's protect call removed): the two "MUST FAIL" tests fail.

# STAGE B, step 1 (2026-12-06 10:0x): what the extra copy is, and the smallest change that removes it

Inputs: MAX's four-arm A/B (ARCH-PARKED-1.md, last section); COST COUNT lines of runs 093656 (ARCH-2 on) and 094335 (off),
medians of the second half of each run (111 / 117 one-second lines). No game launched by this agent.

## 1. The extra 13 MB (MEASURED by count)
| per frame | ON 093656 | OFF 094335 |
|---|---|---|
| copy_bytes (every safe copy) | 53.0 MB | 40.1 MB |
| update_bytes (refreshes of watched copies) | 19.3 MB | 30.1 MB |
| copy_bytes - update_bytes | 33.5 MB | 9.9 MB |
| epoch_reads (whole 64 KiB reads) | 359 = 23.5 MB | NEVER |

- The difference outside the refreshes is 23.6 MB; the whole-block epoch read (`watch/epoch.rs`, the `copy_mapped(..., PAGE, ...)`
  in `source()`, counted right after it) is 359 x 64 KiB = 23.5 MB. The count matches: THAT is the extra copy. Net +13 MB =
  +23.5 (epoch reads) - 10.8 (refresh bytes ARCH-2 saves).
- What it buys: ~7.1 MB of delivered ("staged") bytes and 124 reuses for 372 reads per frame (ARCH2 cost line, same run). So most
  blocks are taken ONCE in an epoch, and for those a 64 KiB read (into a freshly zeroed 64 KiB buffer) serves a take that is
  4 KiB or less in ~3/4 of the shared copy operations (1001 of ~1350).
- It is NOT the COPYFAST or batched snapshots: those are generation snapshots (733 a frame), they copy no title bytes.

## 2. Who pays the +58 ms of processor time (MEASURED; correction of the reading)
Per frame, ON vs OFF: process 464.6 vs 406.7 ms; unnamed(title) 157.8 vs 142.3; victory-wide 44.2 vs 27.0; victory-submit
27.7 vs 24.3; other named 226.6 vs 211.6. BUT the ON arm renders 29 frames a second and the OFF arm 37, and threads that work by
the clock, not by the frame, spend more per frame simply because the frame is longer. Per SECOND the process spends LESS with
ARCH-2 on (464.6 x 29 = 13.5 s vs 406.7 x 37 = 15.0 s), and so do the title threads (4.6 vs 5.3 s) and the other named ones.
- Only `victory-wide` does more both per frame (+17.2 ms) and per second (1.28 vs 1.00 s); the increase is user mode
  (29.1 vs 10.5 ms; kernel 15.1 vs 16.5). That is ARCH-2's own work on the helpers: shared-block copies incl. the epoch reads
  (ARCH2 cost line: copy shared 12.5-15.1 ms summed, of which epoch read 3.6-4.7 ms), the 37.9k version checks, and the guards
  lock (take 737-773 acquisitions / 13 ms; contended 828-872 / 30-32 ms summed waits per frame; those are waits measured by
  ARCH-2's own clocks, part spin, part sleep).
- Title threads / other named: NOT attributable to ARCH-2 from these counters (U_Lim: the per-frame rise is what a longer frame
  alone would give). The COST COUNT line now lists the "other named" group by thread family (top five), so the next run names it.

## 3. The change: `VICTORY_ARCH2_EPOCH_AFTER` (commit 96b7c1c47, default 1 = the schedule as it was)
- `=2`: the first take of a block (per physical backing, all its views counted together) in a submission reads only its own
  range from title memory, exactly what a take does when no epoch is open or after a tracked write dropped the snapshot; the
  whole-block read happens at the second take, and later takes are served from it as before. A large value never holds a block.
- Semantics: nothing new. Reading title memory directly is the module's own fallback route (header of `watch/epoch.rs`); the
  consumed generation is still the pre-read one, so a write during or after the read is owed by the next asking. The snapshot the
  second take makes is fresher than the first take's read, never older. Host-side only; contracts SILENT (no title-visible
  change; the copies read title memory at a time ARCH-2 off also reads it).
- Why not "never hold": the 12-03 regression (9,500 whole-block copies a frame) came from blocks taken many times per epoch; the
  threshold keeps one whole read for those. Worst case per block per epoch: its first range + 64 KiB, instead of 64 KiB.
- New counter `epoch_deferred` (takes that read their own range because the hold was put off). Positive control: with `=2` it
  must be above zero while `epoch_reads` falls; `NEVER` with `=1`.
- Expected (GUESS from the counts, not measured): epoch reads fall from ~359 to at most the blocks taken twice or more
  (<= ~124 a frame), i.e. ~15 MB a frame less read and zeroed. Time: the epoch reads cost 3.6-4.7 ms of SUMMED helper time a
  frame (MEASURED), so the gain is 2-3 ms of thread time, well under 1 ms of frame time on 8 helpers. This alone does NOT close
  the 5-8 ms gap.

## 4. What the counts say the gap is (next lever, not built)
Front-stage wall +4.9 ms with helpers at +17 ms of work: the helpers are serialized. The guards lock is taken ~750 times a frame
by takes and ~200 times by faults, with 828-872 contended acquisitions and 30-32 ms of summed waiting (MEASURED, ARCH2 cost
line; its clocks are ARCH-2's own). I_Lim: the per-block snapshot under the guards lock (`backing::snapshot_in`), `still_closed`
(always locked) and the fault's `open_part` under the same lock. The next smallest step is a count split of guards-lock takes by
caller inside the shared-take path (snapshot / still_closed / re-arm / identity), then removing the largest; adaptive
granularity is not indicated by these counts (kept-hot parts 325-385, whole-fallback blocks 5).

## 5. Canary test (MERGE-TESTFIX-1's question)
`arch2_round2_canary_does_not_judge_open_or_unconsumed_parts` expected >= 2 unjudged parts after a take of ONE 4 KiB part.
047a7f0b3 / 9db957dc7 made the canary judge the range the take asked for instead of the copy's whole span. That narrowing is
INTENDED (CODE): a part outside the ask is legitimately stale for this copy, judging it is a false divergence; the sibling test
in shadow.rs says the same ("parts outside the ask are unjudged"). So the TEST was wrong, not the code. Fixed: the narrow take
must count >= 1 unjudged and no divergence; a whole-block take then has both open parts in scope and must add >= 2 unjudged,
with protected parts judged (samples > 0). It passes.

## 6. Plain arm
`VICTORY_PREP_SPLIT_MENU=0` (default 1 = as before): a shown mod menu / plate no longer turns stage timing on by itself, so an
arm that needs MOD_MENU for the fly camera runs without the split's timers when `VICTORY_PREP_SPLIT=0`. Read once at start.
Not covered by a test of its own (the level table and the registration tests pass).

## Tests (targeted, through the lock, single-threaded; NOT check.py)
`cargo test -p victory-gpu --lib -- costcount:: arch2_epoch arch2_round2_canary prepsplit::` = 24 passed, 0 failed, 2 ignored.
The two new epoch tests and the existing ones are each other's control (default: one read after the FIRST take; `=2`: none after
the first, one after the second, reuse on the third, per backing across views). No mutation run was made for this step.
Queued on the merge train: max/arch2-v2 96b7c1c47.

## For MAX's re-run (same four arms + one)
ON arm twice: once as before, once with `VICTORY_ARCH2_EPOCH_AFTER=2`; all arms `VICTORY_PREP_SPLIT_MENU=0`.
Read on COST COUNT: `epoch_reads` (359 -> ?), `epoch_deferred` (> 0), `copy_bytes` (53 -> ~38 MB expected), `victory-wide` ms;
and the frame line. Success criterion unchanged (below ARCH-2 off); this step is not expected to reach it by itself.

Sources: run logs + code. The graphify MCP servers failed to connect in this session (timeout), so no graph was used; kit and Exa
not used (host-side scheduling of our own copies, nothing title-visible).
