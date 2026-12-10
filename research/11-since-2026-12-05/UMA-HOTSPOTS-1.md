# UMA-HOTSPOTS-1 (no game)

Unified-memory hot spots: ranked against the current measurement, the best one built behind a switch.
Labels: MEASURED (run logs), CODE (file:line in `W\build-uma-hot2`), KIT (contracts `W\docs\contracts\`, kit 10.0.26100.9661), EXA (untrusted web text), GUESS.
Writers: Opus 12-04 thread (findings recovered below, section 1), Sonnet 12-06 overnight resume (sections 2-6).

## 1. Recovered findings of the 12-04 Opus thread (stopped on a rate limit mid-analysis; nothing was committed)

Thread "UMA-HOTSPOTS-1 (Opus)" (…86075fc8…), worktree `build-uma-hot` on `exp/uma-hot` reset to a30d174b1 (no own commits). Config then: ARCH-1 B1 lease rig (`my-settings-ab-1024.txt`: ARCH1_DIRECT, L0_PROMPT, ARCH1_LEASE, PROT_STRIPES 1024). It never reached a cost table file or code; what it established:

- MEASURED: the `ARCH1 SECTION per frame` / `prot_cost[...]` counters are per ~1 s interval (the `say()` cadence), not per frame, despite the label; divide by fps (~19). MAX's 12-04 numbers quoted "per frame" were per interval.
- MEASURED, per run (medians, last 20 fps lines):
  | run | config | ms/frame @ draws | preparing | copies | card_record | notes |
  |---|---|---|---|---|---|---|
  | 081502 | lease on, B1 run 18 | 54.0 @ 4237 | 47.7 | 15.95 ms / 51 MB | 21.6 | VQ 23.2k/s 347 ms, VP 21.0k/s 449 ms 316k pages, stripe wait 473 ms/s, arbiter held 831 ms/s, faults 553/frame 38 ms summed (title threads) |
  | 082900 | lease on, known-state fast paths | 42.8 @ 2254 | 37.6 | 12.2 | 16.0 | VP 23.5k/s 470 ms |
  | 083408 | lease OFF control | 40.4 @ 4178 | 33.2 | 10.5 | - | same VP count as lease on, ~4x cheaper per call |
  | 170454 | lease on, stripes 1024 | ~52 @ 3800 | ~32 | 12-13 | 8.8 | L0 prompt: 14 lists/frame 13.3 MB, submit->fence 82-92 ms (upper bound); title-thread lease waits ~34/frame x ~1.5 ms |
  | 233416 | PROT_LAZY=3 | 40-42 @ 4100 (MAX) | 32.9 | 13.9 | 8.6 | VQ 18k -> 4.1k (solved by PROT-LAZY-2); VP 32k calls 432 ms 353k pages per interval, by [hold_lease 833, hold_guard 11221, drop_lease 654, drop_guard 8724, forget 10560] |
- MEASURED: VirtualProtect cost per call ~30 us with leases on vs ~7 us in the lease-off control at the same count. GUESS: kernel address-space lock contention (many threads changing protection at once) plus TLB shootdowns on RW->RO.
- CODE: `prot::forget` issued one VirtualProtect per page (forgets come in bursts on unmap/remap, `watch.rs title_memory_remapped/unmapping`). Batching per run of pages was the first candidate (~45k -> ~2.8k calls). STATUS NOW: built since by others as `VICTORY_PROT_FORGET_BATCH` (on in `my-settings-stack.txt`).
- CODE: `prot` `each_piece` handles one 64 KiB group (16 pages) per stripe lock, so a guard run over N blocks is N VirtualProtect calls; coalescing across groups needs several stripe locks in order (I_Lim, not built). Owner now: PROT-LAZY-3.
- CODE: `VICTORY_GUARD_REST` (default 3 ms) already keeps a just-faulted block open; a longer rest helped nothing on an older build. EXA: Ryujinx `RegionHandle._volatile` (#3830) stops reprotecting handles modified at every use; a volatile-block policy was the open idea (not built; GUARD-HOT-COUNT `exp/guard-hot` counts streaks).
- CODE: the prompt list (lease release) runs on the direct queue behind earlier work; a copy-queue prompt list was considered (cross-queue fence needed; not built).
- Write watch instead of guards for section views: not available, MEM_WRITE_WATCH is for private VirtualAlloc memory only (I_Lim for us: the heap twin and lowprivate make memory private where they apply).

The ARCH-1 lease rig is not in today's stack (ARCH1_DIRECT=0, L0_PROMPT=0), so section 1 is history, not today's ranking.

## 2. Today's ranking (MEASURED, run `bvh-runs\20261206-032253`, stack exe 420c79a9 E2AC46A8, shop, canary ON so not a speed number; steady 01:25-01:27Z: 39-45 ms @ ~5630 draws)

The frame is bound by the submitting thread: "the card idle behind us 14.6 ms" of each frame, `Host::submit in all 35.9 ms`. Only work on that thread moves frame time directly.

| # | cost centre | ms/frame (which thread) | where (CODE) | owner |
|---|---|---|---|---|
| 1 | **submitting thread outside preparing, `sweep` segment: 9.08 ms** = heap-twin O3 ordering waits **4.2-4.9 ms (2.0 waits)** + twin sync 1.22 ms (0.80 asking) + descriptor heap round start + `sweep()` + refresh-from-writers planning | submitting (wall) | `host.rs` `Host::submit` 12320-12428, `twin_order` 11630 | **O3: this task (change 1)** |
| 2 | copies 9.1-10.5 ms, 61 MB | submitting (prep) | `front` +8.3, `steps` +2.0 | SEMANTIC-OWN-1 |
| 3 | copy-back (relay) 7.0-8.1 ms, 12.9 MB; relay idle 19.9 ms; fetch waits 2.6 ms; LAND_CHANGED leaves 12.3 MB unchanged out | relay thread (not the submitting one); its landing is what O3 waits for | `host.rs` relay, landing ~10400-10560 | this task observes; LAND-CHANGED-FIX-1 |
| 4 | ask 4.85, card 3.05 (card_record 2.87), steps 2.44, tail 1.0, heaps_wait 0.99 | submitting (prep) | prepsplit stages | PREP-ASK-1 (ask/steps/tail) |
| 5 | write-watch askings: submitting 258 calls 3.84 ms, others 355 calls 3.43 ms; touching the heap 119.8 (3.64 ms), over descriptor heaps 55.7 (3.21 ms, ~58 us each) | mostly the heap-sync aside thread; 0.99 ms reaches the submitting thread as heaps_wait | `watch.rs kernel_written_in` 712; `descriptor.rs begin_sync_heaps` 244 | open (next candidate) |
| 6 | guard faults 244/frame 6.15 ms (title threads); guards' lock 203 takes waited 2.8-4.3 ms; guards on helpers 139 calls 5.0 ms | title + helper threads | `watch.rs` | PROT-LAZY-3 (prot), GUARD-HOT-COUNT |
| 7 | card side of ours: sync list 0.90-1.07, compares 0.86-0.88, copy-back fetch 0.76 (copy queue, beside), list close 0.24 | GPU | VICTORY_CARD_TIMES line | open |
| 8 | texture refreshes 4.3 ms all threads (1.5 asking) | all | | open |
| 9 | submissions' own bytes 25.6 MB in 1.55 ms | submitting | VICTORY_SEND_OWN | open |

GPU busy 24-26 of 43 ms (title dispatches 12.4, title draws 8.4, ours ~2.7): the card is not the bound.

## 3. Change 1: `VICTORY_TWIN_O3_RO` (built)

What O3 is (CODE, `host.rs twin_order`): before the heap twin's sync of a submission sent ahead, if any flight in the air or being landed declares writes (`Line::written`: shader writes and texture read-backs) touching the twin's spans, the submitting thread waits for those flights to land (`relay_wait`), then syncs. TWIN-SYNC-1.md predicted it: host copies across a part's edge declare writes over the served spans and can serialize submissions. MEASURED: it fires 2.0x a frame, 4.2-4.9 ms, on the critical path.

Why it can go (KIT / CODE):
- With `VICTORY_HEAP_TWIN=ro` the twin serves GPU read-only parts only (CODE `heap_twin.rs eligible`, test `eligible(Mode::Ro, ...)`): here the 38 MB shader-visible descriptor region (offsets 0x0+10 MiB, 0xa00000+1 MiB, 0xb00000+27 MiB, all gpu-ro, run log).
- LD-A12 (REF) / MEM-A29: the GPU must not write GPU read-only memory; such memory never needs landing for a conforming title. So a declared write that lands there brings the twin nothing new, and the wait orders nothing (LD-A1 holds: the card reads what its shaders wrote, which in GPU-RO memory is nothing). MEM-A30 is a LIMIT: a title that breaks MEM-A29 is promised no outcome; the observer counts that case.

What it does (CODE):
- `heap_twin::o3_skip(written, spans)`: with the switch, the bytes the in-air writes share with the spans are classed by `memclass::pieces`; the wait is left out only if every shared byte is GPU_RO (UNKNOWN or any writable class keeps the wait). No redo (nothing landed). Off: one load, the old call sequence (`writes_in_air` then the wait) unchanged.
- Observer (`heap_twin::o3_landed`, in the landing loop where pieces are picked to fetch): every piece of a declared write touching GPU-RO bytes of the spans is counted as compared-same / CHANGED BY THE CARD (must be 0, bytes) / not compared (unknown). It runs on every landing with the switch, so it also sees writers whose O3 wait was left out.
- Frame line (target `victory_gpu::heap_twin`): `heap twin O3-RO per frame (VICTORY_TWIN_O3_RO=1, UMA-HOTSPOTS-1): O3 waits left out N (X MB ...), kept K ...; landing observer: pieces ... S: compared same, CHANGED BY THE CARD C (must be 0 ...), not compared U; observer OBSERVED | NOT OBSERVED (...)`. NOT OBSERVED is printed when no declared write on those spans was compared or landed: a zero there is no observation (CONDUCTOR vacuous-zero rule).

Contract map:
| rule | what the change does | status |
|---|---|---|
| LD-A12 / MEM-A29 | relies on: no GPU store in GPU-RO memory for a conforming title | KEPT for a conforming title; observer counts violations |
| MEM-A30 (LIMIT) | a violating title gets no promised outcome; ours: the twin may hold the pre-write bytes until the landing's next sync | SILENT-ish (LIMIT); counted (CHANGED BY THE CARD) |
| LD-A1 | the card reads what its shaders wrote (one copy) | KEPT where the GPU wrote nothing (GPU-RO); the observer is its witness |
| CP-A2 (read moment SILENT) | none | untouched |

Tests (`heap_twin::o3_ro_tests`, group heap_twin):
- `o3_left_out_only_when_every_shared_byte_is_gpu_read_only`: positive (all RO -> Some(bytes)); MUST FAIL to skip: one WC byte, one UNKNOWN byte; nothing shared.
- `o3_off_never_leaves_a_wait_out`: off -> false; on with no memclass record -> kept.
- `observer_counts_gpu_read_only_bytes_inside_the_spans_only`: RO bytes inside spans counted, WC and outside not.
- `shared_bytes_of_two_joined_lists`: intersection, touching is not sharing.
Mutations: see section 5.

Limits (labelled):
- I_Lim: the observer sees declared shader writes landed through the compare/fetch path; texture read-backs into GPU-RO twin spans (a texture the GPU rendered into in GPU-RO memory, itself a MEM-A29 break) are not observed.
- U_Lim: the ms saved is not measured. Upper bound = the O3 wait, 4.2-4.9 ms/frame on the submitting thread; the real gain is smaller if the next wait (a settle for another reason, the list cap) takes its place.
- I_Lim: in mode `all` the twin serves WC/noncoherent parts too; the switch then keeps every wait whose shared bytes are not all GPU-RO (by the class test), so it does nothing there.

## 4. Also recommended for the same run (no code): `VICTORY_GPU_RO_LEAVES=1`

Already in this tree (GPURO-FIX-1 32b6f0f8f, reviewed, MAX read; board 13:1x 12-02). With `VICTORY_UNIFIED_BACK=0` (the stack's setting) it drops GPU-RO ranges from shader-write declarations: not fetched, not landed (LD-A1/LD-A12). That removes those bytes from `Line::written` at the source, so O3 has less to fire on, and it trims relay fetch/land work (cost centre 3). Never run in a game (ledger / board: no run found). With it on, the O3-RO observer may read NOT OBSERVED (the declarations no longer carry GPU-RO bytes): that is expected, and the O3-RO "left out" count then says how many waits GPU_RO_LEAVES did not already remove.

## 5. Build, tests, exe

See the hand-back line on the board (`- HH:MM UMA-HOTSPOTS-1:`) for commit, check line, exe sha and settings. Settings file: `rel045-dev2-check\cause-b1-rev\play-coolfox\my-settings-umahot.txt` (CRLF) = `my-settings-stack.txt` (no `tools\PROFILES.md` existed at build time) + `VICTORY_TWIN_O3_RO=1` + `VICTORY_GPU_RO_LEAVES=1`.

Lines that answer the run (target `victory_gpu::heap_twin` and `victory_gpu::host`):
- `heap twin sync per frame ... ordering waits: for flights writing the twin's spans (O3) N in X ms`: should drop toward 0 (was 2.0 in 4.2-4.9 ms).
- `heap twin O3-RO per frame ...`: left out > 0 (or ~0 with GPU_RO_LEAVES already removing them), CHANGED BY THE CARD = 0, observer state.
- `preparing split per frame ... beside the preparing on the submitting thread (ms): ... sweep X`: was 9.08.
- `the card's clock per frame: ... X ms of that while the submitting thread was working`: was 14.6.
- frame line `N fps, X ms/frame` at matched draws.
- canary: `canary (VICTORY_TWIN_CANARY=1) ... LOST 0.00 (must be 0)`.
- with GPU_RO_LEAVES: `L0_RING per frame` is only printed with L0_RING_COUNT; the relay line `copying back X MB` should drop.

## 6. Not done (labelled)

- Descriptor-heap write-watch askings (3.21 ms, 55.7/frame, aside thread; 0.99 ms heaps_wait reaches the submitting thread): next candidate. I_Lim: one asking per round over the whole 38 MB heap; the twin's own sync asks the same pages (two consumers of one write watch, coordinated by the journal). Not built: needs a design of a shared asking (U_Lim on the journal's reset semantics).
- A GPU-side forward of writer flights' bytes into the twin (to drop O3 for writable classes in mode `all`): I_Lim (cost/risk: a twin byte the CPU sync and a card copy both write), not built.
- Copy-back relay CPU (7-8 ms, off the critical path) and the guard VP volume: owned elsewhere (LAND-CHANGED, PROT-LAZY-3).

## 7. Resume 12-06 06:4x: re-rank with the latest FAST run numbers, state of the build

Sources used: graphify-notes (COPYBACK-WHY-1 section 3, board nodes), the previous thread, the worktree diff. graphify-code / kit / Exa: not needed (no new code lookup; the work is finishing section 3's change, no new kit or driver question).

Latest FAST per frame (brief, 12-06 06:3x): copies 9-11.5 ms (33-38 MB), copy-back 3.8-4.3 ms (3.9 MB), unified line: wc declared ~30 GB/s-class, 6.1 GB "copied back as the title was seen reading there".
- The two GB figures are DECLARATION accounting (COPYBACK-WHY-1 section 3, `memclass::declared`), not bytes moved: what moves is the 3.9 MB / 3.8-4.3 ms. So they are not a cost centre; they say the class rule re-declares the same ranges each frame. Class for "skip the copy-back of those ranges": I_Lim until a read census exists (U_Lim whether the title reads them).
- Copy-back relay 3.8-4.3 ms (was 7-8): off the critical path; it matters to us only through O3 (the submitting thread waits for its landing). So the O3 cut (section 3) stays the best on-thread unified-memory cut: ranking unchanged: 1 O3 wait (4.2-4.9 ms, submitting thread), 2 copies (SEMANTIC-OWN-1), 3 copy-back (LAND-CHANGED-FIX-1 / GPU_RO_LEAVES, section 4), 4 descriptor-heap asking (not built, U_Lim).
- Built and committed: only change 1 (VICTORY_TWIN_O3_RO, off by default). Changes 2/3 not built: copies and prep are owned by SEMANTIC-OWN-1 / PREP-ASK-1 (same files, would conflict); a declared-GB skip needs the read census.
- Commits: dfc51df1a WIP, c7d2c2f89 merge of play/stack-merged 641e4078a (clean), 51b7596be observer states + end-to-end test on real class records (must fail: o3_skip always false -> first assertion; always true -> three keep asserts).

## 8. Finish 12-06 08:xx (Sonnet, acct 2): re-rank against UMA-MATRIX-1, switches, A/B recipe, exe

Sources used: UMA-MATRIX-1.md, the logs of runs 064336 (FAST) and 032253 (stack) read directly, the worktree diff (HEAD 51b7596be; `git merge-base --is-ancestor 641e4078a HEAD` = yes, nothing to merge). graphify-code / kit / Exa: not used (no new code lookup, kit or driver question; every rule id is quoted from `docs\contracts\README.md` and the notes above).

### 8.1 Re-rank: what the FAST profile says about change 1 (MEASURED)

**O3-RO targets nothing on the FAST profile.** FAST run 064336 (exe 641e4078a, steady 04:46:30-33), `heap twin sync per frame`: `ordering waits: for flights writing the twin's spans (O3) 0.0 in 0.00 ms, for every flight before steps of ours (O4) 0.0 in 0.00 ms; writer flights sent 0.0`, every second. The 4.2-4.9 ms O3 wait (2.0/frame) was measured only on the stack exe 420c79a9 run 032253 (canary on). The two arms differ in exactly the switches that matter (env.txt diff, MEASURED):

| switch | 032253 stack (O3 = 2.0 / 4.2-4.9 ms) | 064336 FAST (O3 = 0.0) |
|---|---|---|
| VICTORY_HEAP_TWIN | ro | 1 |
| VICTORY_UNIFIED_BACK | 0 | 1 |
| VICTORY_TWIN_AHEAD / JOIN / LATE | unset (0) | 1 / 1 / 1 |
| VICTORY_TWIN_CANARY | 1 | 0 |
| VICTORY_LAZY_LAND | 0 | 1 |

Why FAST has no O3 (CODE + MEASURED, cause GUESS): O3 needs flights that declare shader writes over the twin's spans (`writer flights sent` 2.0 in 032253, 0.0 in FAST). Under `UNIFIED_BACK=1` the writable-by-GPU classes stay on the card (`memclass::leaves`), so no such declaration becomes a writer flight (U_Lim: not proven which of UB / TWIN=1 / AHEAD-JOIN removes it). Consequence, labelled:
- Change 1 is **not a lever for the FAST profile** (frame 30.3 ms, prep 18.7-22.5 ms): there is nothing to cut. Claiming a FAST gain from it would be a false claim.
- It is a lever for the **correctness arm** (`UNIFIED_BACK=0` + `HEAP_TWIN=ro`, the contract-faithful reference of UMA-MATRIX-1 section 4 row 9; reference 201921 38-42 ms, copy-back 10.9 ms / 24 MB), where the twin waits are on the submitting thread. This is UMA-MATRIX-1 blocker row 5 ("`=ro` + O3-RO observer, `max/uma-hot2 51b7596be`, NOT in exe"): the matrix names it as existing on this branch only. Nothing in this note duplicates a mechanism that is in the exe but off; the one overlap is `GPU_RO_LEAVES`, which IS in 641e4078a (shadow.rs:2210, README row 30) and is named here as a companion, not re-built.
- Scope: kept in scope (CLAUDE.md "assigned scope"). Proposed exclusion for MAX to approve or refuse: do not spend a FAST-profile run on it; one A/B on the correctness arm decides it (8.3).

Re-ranked cost centres on FAST (064336, steady, per frame; MEASURED), owners per UMA-MATRIX-1 sections 2 and 4, nothing in this task:

| # | centre | ms (submitting thread) | owner / mechanism that already exists | state |
|---|---|---|---|---|
| 1 | copies, prep stages `front` +7.2-7.7 and `steps` +1.6-1.7 (38 MB) | 9.3-9.6 | DNM (in exe, off, run `fast-dnm1-641e4078` was started by MAX 07:35; refuses twinned heap), ARCH-1/L0 (in exe, off) | MAX / UMA-MATRIX-1 rows 2, 6; not touched here |
| 2 | `ask` 3.0-3.1, `steps` 2.6-2.7, `tail` 1.0, `heaps_wait` 0.95-1.0 | ~7.7 | PREP-ASK-1 (`max/prep-ask`) | other task |
| 3 | descriptor-heap write-watch asking (`heaps_wait` 0.95-1.0 reaches the submitting thread; helpers `refresh_ask` 9.2-9.5 ms off-path) | 1.0 | none named in UMA-MATRIX-1 (shared asking with the twin's own sync; journal reset semantics U_Lim) | open, NOT BUILT (new mechanism: not opened before the started ones close) |
| 4 | copy-back 3.7 ms / 4.8 MB (relay thread, off-path) | 0 direct | LAND_CHANGED (in, on), UNIFIED_BACK (in, on), SEMANTIC (branch only) | nothing to add |
| 5 | **O3 wait** | **0.0 on FAST** (4.2-4.9 on the correctness arm) | **this task, change 1** | built, committed, for the correctness arm only |

### 8.2 Switches (each: launch var or live; all read once = launch var)

| switch | kind | default | what it does | contract ids | limit labels |
|---|---|---|---|---|---|
| `VICTORY_TWIN_O3_RO` (heap_twin.rs `o3_ro_on`, `launch_var!`, `OnceLock`) | LAUNCH var (read once; no live toggle, no control-port command) | 0 (byte-identical: one load, old call sequence) | leaves the O3 wait out when every byte the in-air writes share with the twin's spans is GPU_RO by `memclass::pieces`; arms the landing observer | **keeps** LD-A12 / MEM-A29 (relies on: GPU never writes GPU-RO) and LD-A1 (the card reads what its shaders wrote, which in GPU-RO memory is nothing); **MEM-A30 LIMIT** (a title breaking MEM-A29 is promised nothing; counted as CHANGED BY THE CARD); CP-A2 read moment SILENT, untouched | I_Lim: observer does not see texture read-backs into GPU-RO twin spans; I_Lim: in `HEAP_TWIN=1`/`all` the twin serves WC/noncoherent parts too, so it keeps every wait whose shared bytes are not all GPU-RO (does nothing there); U_Lim: ms saved unmeasured (upper bound = the O3 wait, 4.2-4.9 ms, correctness arm) |
| `VICTORY_GPU_RO_LEAVES` (shadow.rs:2210 `gpu_ro_leaves`, `OnceLock`) | LAUNCH var (read once) | unset (off) | with `UNIFIED_BACK=0`: GPU-RO ranges of a shader-write declaration are not fetched or landed (no put-back of older bytes over title memory) | keeps LD-A1 (statement 3) on MEM-A29/A30; README row 30 | I_Lim: residual with 3 flights across a protection flip (GPURO-FIX-REVIEW-1 P1-1); moot under `UNIFIED_BACK=1` (`memclass::leaves` already leaves GPU-RO on the card, UMA-MATRIX-1 finding 2). Measured once: run 190231 (UB=0 + L0): ring fetch 0 pieces (was ~7.5 MB/frame), put back 0.00 MB (was 0.02-0.06) |
| `VICTORY_HEAP_TWIN=ro` | LAUNCH var | 1 in FAST | contract mode: twin serves GPU-RO parts only; a precondition of change 1 (LD-A1 / MEM-A26 hold; `=1` breaks them, `shader writes declared on the twin 45.0 (1857 MB, ro: must be 0)` in 064336) | LD-A1, MEM-A26 | I_Lim (`ro` once could not place the whole heap buffer, UMA-POSITIVE-1 sec 5) |

Settings file for the A/B: `rel045-dev2-check\cause-b1-rev\play-coolfox\my-settings-umahot.txt` = `my-settings-stack.txt` + `VICTORY_TWIN_O3_RO=1` + `VICTORY_GPU_RO_LEAVES=1`. For attribution, make the arms separate (8.3).

### 8.3 A/B recipe (NOT FAST: FAST has O3 = 0)

The pair must be on the **correctness arm** of 032253 (twin `ro`, UB 0, canary on, 256 lists), the merge-train exe (any exe containing branch `max/uma-hot2`: the string `heap twin O3-RO per frame` must be present) for all arms (same exe, only the settings differ; fresh byte copy per run; shop scene; ABBA order; MAX runs it, no game launch here):
- Arm A (control) = `my-settings-stack.txt` (no O3_RO, no GPU_RO_LEAVES).
- Arm B = A + `VICTORY_TWIN_O3_RO=1` (the change, alone).
- Arm C = B + `VICTORY_GPU_RO_LEAVES=1` (= my-settings-umahot.txt; says how much of O3's input GPU_RO_LEAVES removes at the source).
Run B before C; stop each run as soon as 20 steady frame lines are logged (create `STOP-RUN`). Matched draws within ~5% or the ms are not comparable. The 032253 baseline lines are the reference (O3 2.0 in 4.17-4.93 ms, sweep 9.08 ms, idle behind us 14.6 ms, 39-45 ms @ ~5630 draws, canary ON so not a speed number: compare A against B in the same run mode, never against FAST).

Frame-line numbers that must move (victory_gpu::heap_twin / host; per frame; expected, label GUESS where not measured):
| line / field | A (032253) | B / C expected | label |
|---|---|---|---|
| `heap twin sync per frame ... (O3) N in X ms` | 2.0 in 4.2-4.9 | toward 0.0 in 0.0 (B: only waits whose shared bytes are not all GPU-RO remain) | MEASURED baseline, GUESS target |
| `heap twin O3-RO per frame ...: waits left out` | line absent | > 0 (about the 2.0 O3 waits, `MB of in-air writes` > 0); `kept` = the rest | new line |
| `... CHANGED BY THE CARD` | - | **0 (must be)**; > 0 = MEM-A29 broken by the title, twin stale there: stop, do not keep the switch | contract witness |
| `... observer` state | - | OBSERVED (B). C may say `ARMED, NO EVENTS` or `... none on bytes classed GPU read-only`: GPU_RO_LEAVES removed the declarations at the source; then `left out` is also ~0 and the O3 count in the sync line is already ~0 in C. That reading means GPU_RO_LEAVES alone is the lever; keep it, drop O3_RO | CONDUCTOR vacuous-zero rule |
| `preparing split ... sweep X` | 9.08 ms | down by up to 4.2-4.9 ms (B); less if another wait takes its place | upper bound |
| `the card's clock ... idle behind us while the submitting thread was working` | 14.6 ms | down | GUESS |
| `N fps, X ms/frame` at matched draws | 39-45 | down by <= the O3 wait | upper bound |
| `canary (VICTORY_TWIN_CANARY=1) ... LOST 0.00 (must be 0)` and positive control `differing` > 0 | LOST 0 | LOST 0, control > 0 (a LOST 0 with control 0 proves nothing) | LD-A1 witness |
| relay line `copying back X MB` (C) | - | down vs B | GPU_RO_LEAVES |

NOT EXERCISED conditions (no verdict from the run if any holds): (1) `heap twin O3-RO per frame` absent or `NOT ARMED`; (2) O3 in arm A below 0.5/frame (the control did not have the wait: matched-draw scene mismatch); (3) `observer ARMED, NO EVENTS` in B (nothing looked at: the zero of CHANGED BY THE CARD is no observation); (4) positive control `differing` 0; (5) identity: the exe does not embed the train's integration commit, or the settings are not echoed in env.txt; (6) draws not matched within ~5%; (7) FAST profile used (O3 = 0 there by construction). Also NOT exercised anywhere yet: the changed code in a game (no launch by this task; MEASURED nothing about speed).

### 8.4 Tests (group heap_twin, `heap_twin::o3_ro_tests`; must-fail per assertion)

| test | passes when | must fail when |
|---|---|---|
| `o3_left_out_only_when_every_shared_byte_is_gpu_read_only` | all shared GPU_RO -> `Some(bytes)` | one WC byte / one UNKNOWN byte / nothing shared -> `None` asserts fail if the skip ignores class |
| `o3_off_never_leaves_a_wait_out` | off -> false; on without a class record -> kept | `o3_skip` returning true off or on unrecorded memory |
| `observer_counts_gpu_read_only_bytes_inside_the_spans_only` | RO bytes inside spans counted; WC and outside not | counting outside the spans or WC |
| `shared_bytes_of_two_joined_lists` | intersection; touching is not sharing | off-by-one overlap |
| `o3_skip_on_the_real_class_records` (end to end on `memclass::title_memory_protection`) | RO -> left out; WC / unrecorded / mixed -> kept; counters 1 and >= 3; observer counters | `o3_skip` always false fails the first assert; always true fails the three keeps |

Mutations (12-06, this task, each run through the lock on `heap_twin::o3_ro_tests`, worktree restored after; MEASURED):
- M1 touching ranges count as sharing (`lo <= hi`) -> `shared_bytes_of_two_joined_lists` FAILED (caught).
- M2 any class counts as read-only (class filter removed in `ro_only_overlap`) -> 3 FAILED: `o3_left_out_only_when_every_shared_byte_is_gpu_read_only`, `o3_off_never_leaves_a_wait_out`, `o3_skip_on_the_real_class_records` (caught).
- M3 `o3_skip` without its `!o3_ro_on()` guard -> **NOT caught** by the old `o3_off_never_leaves_a_wait_out` (its inputs had no class record, so the skip was false anyway). Test gap closed in 74b98f50d: the off case now runs over bytes recorded GPU-RO via `memclass::title_memory_protection`; the same mutation then FAILS that test (caught, rerun).
- M4 observer counts all classes (GPU_RO filter removed in `ro_bytes_in`) -> `observer_counts_gpu_read_only_bytes_inside_the_spans_only` FAILED (caught).
- Predecessor (section 7): `o3_skip` always false -> first assertion of `o3_skip_on_the_real_class_records` fails; always true -> its three keep assertions fail (not re-run by me).

## 9. Hand-back (merge train, 12-06)

- Branch `max/uma-hot2`, HEAD cd66f3ee3 = 51b7596be + merge of play/stack-merged 06e28aa15 (b36dc67f6: the lib test build did not compile on 641e4078a, so the first `check.py --base 641e4078a` (log `check-logs\20261206-082944-build-uma-hot2.log`) was VACUOUS: every group "did not run to a test result", on the base too; its 0/1 and "NO NEW FAILURES" mean nothing) + 74b98f50d (test gap M3) + merge of `integration` 00fe683ef (clean). Queued: `merge_train.py add max/uma-hot2 --owner UMA-HOTSPOTS-1 --switch VICTORY_TWIN_O3_RO=1 (default 0)`. Not waited on.
- Tests (targeted, quoted as that, not check.py): `cargo test -p victory-gpu --lib -- heap_twin::o3_ro_tests --test-threads=1` on cd66f3ee3: 5 passed, 0 failed. `-- heap_twin::` on cd66f3ee3: 27 passed, 1 failed = `heap_twin::tests::heap_twin_admission_obeys_effective_late_submission`, which fails on the base 06e28aa15 too (check.py log `check-logs\20261206-090454-build-uma-hot2.log`, "1 known"). That check.py (b36dc67f6 vs base 06e28aa15, before the train rule): `replan 23/0; foxcopyup 7/0; heap_twin 28/2 (1 known); NO NEW FAILURES`; 8 groups NO TESTS RAN (no observation, not a pass: hostpoolcount, ladder, cpuonly_count, blockcount, readcensus, refreshclass, coz, twin_contract; their name filters match no test in this tree, unrelated to this change).
- Exe: one was built before the train rule on b36dc67f6 (`builds\umahot-b36dc67f6\victory-umahot-b36dc67f6.exe`, sha256 `8cb13777c5630072c854c5d5fdfcf50c14b9a773a7ad4ef9c72e79db3ef9749a`, 17,149,952 B, embeds b36dc67f6, contains `VICTORY_TWIN_O3_RO` and the `heap twin O3-RO per frame` line; `mangrove-umahot-b36dc67f6.exe` sha256 `3f5942151395258313492822cf89ec3ff4e729cdfd860dd432e93da54e77256c`; no MANIFEST.json). It predates the integration merge and the test-only commit: superseded by the train's exe. Not run in a game.
- NOT VERIFIED: any speed effect (no game run; nothing measured); the observer in a real game; off = byte-identical is by reading (`o3_ro_on()` one load at both hooks, `o3_observer()` None), not by a binary diff.

## 10. Against UMA-POSITIVE-2 (read 12-06 after the hand-back rule)

UMA-POSITIVE-2 budget (MEASURED, same run 064336): the "copies 9.58 ms" are write tracking (refresh askings 10.7 ms, guards 6.5 ms, stale runs 1.65 ms; the bytes themselves ~3 ms of CPU); the ceiling for CPU-side memory work on FAST is ~7.7 ms.
- AGREES: the twin's cost on the submitting thread on FAST is `sweep` 3.70 ms (twin sync + descriptor round), not the 9.08 ms of run 032253 that section 2 above used; 064336 is the right FAST baseline and section 8.1 already says O3 = 0.0 there. POSITIVE-2 names O3-RO / PREP-ASK as the owners of P3 ("twin, today"): consistent. The 350 across-edge lookups "cost askings, not bytes": nothing here claims bytes.
- DIFFERS: sections 2/3 above (written on the 032253 stack run, 39-45 ms) ranked the O3 wait first at 4.2-4.9 ms. On the FAST profile that ranking is superseded: O3 is 0.0 there; the first cost on FAST is write tracking (guards, refresh askings), which UMA-POSITIVE-2 owns (`VICTORY_GUARD_HOT=c8`, `exp/uma-positive`). O3-RO is a correctness-arm lever only (8.1).
- No duplication: UMA-HOTSPOTS-1 touches heap_twin.rs `o3_*` and two host.rs hooks; UMA-POSITIVE-2 touches watch.rs guard/hot code and host `copy_mapped` / `bulk_at`. Its rule "a zero is read against its looks" is the one the O3-RO observer states implement.
