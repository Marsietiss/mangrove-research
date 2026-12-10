# UMA-POSITIVE-2 (Fable, architecture owner; no game launched)

Continues UMA-POSITIVE-1. Worktree `W\build-uma-positive`, branch `exp/uma-positive` (= `integration` a2efaf3cf + merge of
`exp/guard-hot` 984ab2cdc + this task's commits). Principle (user, 12-06): every memory operation takes the cheapest
semantically valid route; zero-copy MB is not the metric, ms/frame is.
Labels: MEASURED (run log line), CODE (read in the worktree), DERIVED (arithmetic on measured numbers), GUESS. Limits H_Lim / I_Lim / U_Lim.

## 0. Route table (population -> valid routes -> cost per frame -> chosen). FAST, shop, run 064336 unless said

| population (MB/frame copied today) | valid routes | cost of each (per item, per frame) | chosen |
|---|---|---|---|
| **P1 hot view-memory blocks**: page-pool section views, 64 KiB guard blocks the title writes every frame. ~250 blocks written a frame = ~16 MB (MEASURED: 261 faults, 248 protection changes; DERIVED MB). Hot share ~85-90% in the 12-05 count run (hot8 217-231), NOT measured on FAST (U_Lim, the lever's line counts it) | (a) guard cycle (today) (b) untracked + compare per asking, copy on change (c) untracked + copy at every asking (d) direct access under a lease (e) direct access with no lease | (a) ~75 us a block: fault ~25 us on a title thread (6.55 ms / 261), re-arm ~30 us incl. the other views (guards 6.5 ms / ~220 calls; "252 other views 4.1 ms"), copy 16 us (64 KiB at 4 MB/ms). (b) ~7 us a compare + 16 us a changed block, no fault, no VirtualProtect (GUESS, 64 KiB read + compare in cache). (c) 16 us x askings; measured failure 12-05: 147-182 MB/frame. (d) >= 2 VirtualProtect + a title stall per block per frame (21 us a call with leases on, 12-04): never under (a). (e) 0, but the read moment moves (CP-A2 SILENT, PB-23 class): needs the user's sign-off and a canary | **(b)**, built here: `VICTORY_GUARD_HOT=c8` with the lost-write hole closed. (a) stays for cold blocks and for every consumer that cannot be served |
| **P1 cold view-memory blocks** (written now and then) | guard / compare | guard: 0 while unwritten | guard (today) |
| **P2 private write-watched memory outside the heap**: ~9 MB (DERIVED: 25 MB of refresh by the DNM line minus P1) | kernel write watch + 4 KiB copy (today); in place (`VICTORY_INPLACE`, private memory committed whole) | watch asking ~2-17 us per MB walked (bench 12-01), copy 4 MB/ms; in place 0 per frame but live reads (CP-A2 SILENT) and never with late submission as built (inplace.rs header) | write watch + copy (today). In place: U_Lim under late submission, not this stage |
| **P3 the 185 MB graphics heap** (private, twin): 8.7 MB in 2250 4 KiB parts | heap twin (today); ARCH-1 section import; in place | twin: sync 2.45 ms + asking 4.95 ms (aside) + ahead 3.9 ms; on the submitting thread it is in `sweep` 3.70 ms. ARCH-1: not valid while the twin holds the heap (the twin makes it private; ARCH-1 imports sections) | twin (today). Owner of its cost: UMA-HOTSPOTS-1 (O3-RO), PREP-ASK-1 |
| **P4 card copies' sends** (mirror -> upload -> card): 2.5 MB in 132 ranges, + own 2.3 MB | CPU send (today); ARCH-1 B1 direct read under a lease; L0 DMA | send: 2.5 MB = ~0.6 ms. Direct: one lease per run = >= 2 protection calls (14-42 us) + a stall when the title writes again; 132 runs x ~40 us = ~5 ms to save 0.6 ms | **CPU send**. Direct only for a run above the break-even size (section 3) |
| **P5 descriptor-heap mirror**: 4.5 MB read, 6.35 ms (aside), heaps_wait 0.96 ms on the submitting thread | mirror (today) | - | today; not a generic-copy population |
| **P6 copy-back**: 219 pieces fetched 6.9 MB, 5.7 MB changed pages landed; relay thread 5.9 ms | UNIFIED_BACK + LAND_CHANGED (today); GPU-owned classes (SEMANTIC-OWN-1) | off the submitting thread | today + SEMANTIC-OWN-1 when merged (its class rule decides, not this note) |
| **P7 textures**: 22.6 MB/frame uploaded, 0.0 ms preparing, 4.5 ms all threads | texture pass (today) | off the critical path | today |

## 1. The budget of one FAST frame (MEASURED, 064336 04:46:30, exe 641e4078a: 30.7 ms @ 5951 draws)

Submitting thread (the bound: `Host::submit in all 26.99 ms` of 30.7):

| part | ms | what it is | owner |
|---|---|---|---|
| preparing / copies | 9.58 (front +7.74, steps +1.71, flush +0.13) | wall time of the refresh spreads, NOT bytes: see below | this task (P1) |
| preparing / ask | 3.12 | write-watch askings of the submission | PREP-ASK-1 |
| preparing / steps | 2.65 | 29005 refresh + 14092 fill steps walked | PREP-ASK-1 |
| preparing / card | 1.66 (card_record 1.54) | card copies' record | - |
| preparing / front, tail, under, gather, rest | 1.11, 0.99 (heaps_wait 0.96), 0.49, 0.32, 0.4 | | - |
| beside preparing: sweep | 3.70 | twin sync + descriptor round start | UMA-HOTSPOTS-1 |
| sending, settles, card_plan, after, lock, waits | 1.79, 0.58, 0.43, 0.25, 0.14 | | - |
| outside `Host::submit` | 3.7 | DERIVED (30.7 - 27.0) | not attributed |

What "copies 9.58 ms / 38 MB" is made of (MEASURED, all threads, per frame; "spreads": 39.7 a frame, 260 jobs, wall 8.26 ms, jobs 29.34 ms):
- refresh askings 744 calls 10.74 ms (submitting 1.30, helpers 9.44); inside them the guards 6.47 ms (0.73 / 5.15 / 0.59) and kernel askings.
- finding stale runs 1.65 ms; **taking the bytes 2.87 ms** (0.41 / 2.46).
- So the bytes are ~3 ms of CPU for ~25 MB; write tracking is ~12 ms of CPU. The same lesson as ARCH-2's: bytes are cheap, bookkeeping is the cost.
- **Not attributed (U_Lim): ~14 ms of the 29.3 ms of spread job time** (no stage timer inside the jobs at prep_split=1). One `VICTORY_PREP_SPLIT=2` arm would split it.

Bytes by class (MEASURED where a line says so):
- title -> a host copy the card reads directly (window in PC or BAR memory, placed): 18.5-19.1 MB (DNM line "not a two-copy card copy", run 073541).
- title -> mirror with a diff (changes only / landing echo): 4.1 MB; title -> mirror plain: 2.3 MB (the only bytes DNM can remove).
- heap twin sync: 8.7 MB. Sends: 2.5 MB + own 2.3 MB. Sum ~38 MB (DERIVED; matches the frame line).
- Back: 6.9 MB fetched, 5.7 MB landed, 2.48 MB texture read-backs.

Title threads: 261 guard faults 6.55 ms a frame; 247.5 of them on aliased pages (other views protected: 1.98 ms).
Card: busy ~73%, idle 8.2 ms a frame, 7.7 ms of it behind the submitting thread.
**Ceiling (DERIVED): CPU-side memory work can win at most ~7.7 ms here (to ~23 ms). 16.7 ms also needs GPU time (card busy ~22.5 ms): not a memory question.**

## 2. Answers to the brief's questions

**Why DNM refused 19 MB/frame, and what would admit it.** CODE `shadow.rs dnm_skip`: `self.card.is_none() || self.place.is_some()` -> KEPT_NOT_CARD. Those copies have ONE host side, which the card reads (a window in PC memory or mapped card memory). There is no second copy to skip. Admitting them means the card reading title memory itself (in place), which moves the read moment (CP-A2 SILENT) and for section views needs a contiguous import (I_Lim, the PLACE / W4A line). Under the user's principle the question is the cost of the first copy, and that cost is tracking (section 1), which route (b) cuts without moving the read moment.

**Why nothing engages under late submission.** Not late submission (ARCH1-LEASE-COST-1 section 0, confirmed in 075255: only 3 runs a frame reach `admit`). Two causes, both CODE + MEASURED:
1. the heap twin makes the graphics heap private, so its reads never become dirty section runs (ARCH-1 imports sections);
2. ARCH-1 B1 acts only on the SEND of dirty runs of card copies (P4: 2.5 MB/frame on FAST). The title -> mirror refresh and its tracking are kept (UMA-POSITIVE-1 section 1). So even fully engaged it cannot touch the 9.6 ms.

**Is ARCH-1 direct profitable anywhere?** A run is dirty because the title just wrote it, so its lease must flip the page read-only and the title's next store flips it back: per dirty run per frame the lease costs what the guard cycle costs. Break-even (DERIVED): direct saves bytes / 4 MB/ms; a lease costs >= ~40-60 us (2 protection calls at 7-21 us + stall). So **direct pays only for runs >= ~256 KiB per lease, written at most once per GPU read** (I_Lim of the lease design, not H_Lim). Routing rule: `VICTORY_UMAPOS_MIN_KB=256` (the switch exists; 64 was below break-even). On FAST no such population is measured: P4's 132 runs average 19 KiB. ARCH1-LEASE-COST-1's idle pages (no call for quiet pages) do not change this: a quiet page is not dirty, so it is not sent at all.
Not ruled out (U_Lim): the no-twin configuration (9.5-10.4 MiB/frame direct on 12-04) with ARCH1_HOT; that is ARCH1-LEASE-COST-1's arm, and it competes with the twin for the same heap.

**Twin placement and semantic ownership as one routing decision.** Heap (P3): twin. Shader-written ranges the title never reads (P6): GPU-owned (SEMANTIC-OWN-1), which removes fetch/land, not refresh. They do not overlap P1. The 350 across-edge lookups/frame (61 GB asked) cost askings, not bytes ("refreshed from the heap 1 copies 0.00 MB"): UMA-HOTSPOTS-1's.

## 3. Lever 1, built: the hot-block route with its lost-write hole closed

Switch: `VICTORY_GUARD_HOT=c8` (launch). Off / 0 / 1: nothing changes (one atomic load at each new hook).
Base: GUARD-HOT-FIX-2 (984ab2cdc), parked 12-05 for GUARD-HOT-REVIEW-2 P0-1 and never run. What this task adds:

1. **P0-1 closed (WT-A19 / CP-A25).** A copy's take of a bypassed block no longer reads title memory by itself: it is SERVED the snapshot the asking observed (`hot::serve` / `hot::source`, `Shadow::take_hot`, one hook in `host::copy_mapped` and `Shadow::bulk_at`). So what a copy holds differs from title memory exactly when the snapshot does, which is what the next asking compares. A store put back before the next asking leaves the copy holding title memory's bytes.
2. **No snapshot to serve** (another asking has it out): the take reads title memory and the block is FORCED, so the next asking reports it whatever its compare finds.
3. **Consumers that cannot be served refuse (fail closed).** Texture pass, page records, a copy's merge under shader writes, a copy holding shader stores (`ub_left`, card-only), a copy with DNM / L0 / ARCH-1 direct on or placed, and every unlabelled asking: the asking arms the block before that consumer reads and the block is guarded as before for good. This also closes review P1-2 (merges).
4. **P1-1 (vacuous zero).** Looks and refusals are counted per consumer kind and printed, so a refusal zero is read against its looks.

Contract map (docs/contracts, kit GDKX 10.0.26100.9661; kit not reopened: no new title-visible behaviour beyond GUARD-HOT-FIX-2's map):
| rule | what the lever does | status |
|---|---|---|
| WT-A19 / CP-A25 (every CPU write before the submit is in what the work reads) | served takes + force + refusal | KEPT (tests o, o2, p); was BROKEN in 984ab2cdc |
| WT-A1 (a title write to writable memory costs time only) | ~one fault per hot block per frame removed | KEPT, better |
| MEM-A10 / MEM-A11 (protection a query reports) | a bypassed block shows the title's own protection | KEPT, closer than the guard |
| CP-A2 (read moment) | unchanged: bytes are those of an asking of this submission | KEPT (our stricter rule kept) |
| same-value store over shader bytes ("title wins", our rule; contract SILENT) | such copies refuse | KEPT |

Tests (group `watch::tests::compare_mode`, `watch::hot::`), each with its must-fail text:
- (o) `compare_mode_a_take_is_served_what_the_asking_saw_not_a_store_after_it`: the review's exact sequence through `Shadow::update` with a store planted between asking and take.
- (o2) `compare_mode_a_take_with_no_snapshot_to_serve_forces_the_next_report`.
- (p) `compare_mode_a_consumer_that_cannot_be_served_refuses_and_the_block_is_armed` (positive control first; unlabelled fails closed).
- kept: (k) (l) (m) (n) and the count/bypass tests of 984ab2cdc.

Results, commit, check line, exe: section 5.

## 4. The measured arm (for MAX)

- Switch set: the FAST profile + `VICTORY_GUARD_HOT=c8`, and `victory_gpu::watch=info` added to `VICTORY_LOG`. Nothing else.
- Correctness observer: **NOT OBSERVED in the game** for this arm. What covers it is the unit tests above. `VICTORY_REFRESH_CHECK=1` is a sampled in-game detector (first 256 B of each block after a refresh, warns on three misses in a row); it has no positive control, and on blocks the title rewrites continuously it can warn falsely, so it is an eye-arm option, not a gate. Picture: not judged.
- Lines that answer it (once a second, target `victory_gpu::watch`):
  `guard hot (VICTORY_GUARD_HOT=c8 compare, cool 2 frames) per frame: ...`
  - `bypassing_now` and `arms_skipped`: > 0 or the lever is NOT EXERCISED.
  - `detect[asked,changed,same,...]`, `detect_ms`, `detect_MB`: the route's cost.
  - `takes since the start: served_from_snapshot=` must grow with `detect changed`; `read_title_and_forced` should stay small.
  - `looks[...] refused_for_good[...]` by consumer: **if `texture` (or `copy_non_title`) refuses about as many blocks as hot8, the route cannot help this scene as built** (FAST has `VICTORY_GUARD_TELLS_TEXTURES=1` and nearly every guard-opening write lies under a texture view: 2,008,395 of 2,008,986 told addresses in 064336). Then the next step is a served texture take, not a rerun.
  - `preparing split`: `guards` ms and calls, `faults` calls/ms (title threads), `copies` ms and MB (MB must not rise as in the N=2 arm), `front (+copies)`.
  - `guards' lock per frame`: protection changes, aliased faults.
  - frame line at the pinned freecam pose vs the ledgered FAST number.
- Expected: **-1 to -3 ms/frame (GUESS)**. Basis: guards are 6.5 ms of the 29.3 ms of spread job time, so ~1.8 ms of the 8.26 ms spread wall; plus fewer protection calls (~500 a frame, each a cross-core shootdown) and 5-6 ms less fault time on title threads (off the critical path, indirect); minus `detect_ms` (~7 us x compared blocks). ~0 if consumers refuse most of the hot set (the line says so). Not a claim until measured.
- Stop: copies MB at 2-3x FAST's (the N=2 failure), a crash, `refresh_check` warnings repeating on one address if that switch is used.

## 5. Build / check results

- Commits on `exp/uma-positive`: af83c417b (merge of exp/guard-hot), **cf503c4d1** (this lever), 2b206a0a2 (merge of `integration` fbbe49808, clean; HEAD).
- Targeted tests (cf503c4d1, through the lock, single-threaded): 17 passed, 0 failed (`watch::tests::compare_mode`, `watch::hot::`).
- Mutations (each run, caught, restored; MEASURED):
  - M1 `take_hot` serves nothing -> (o) and (o2) FAILED.
  - M2 no `force` in `serve` -> (o2) FAILED.
  - M3 an unaware consumer keeps the compare -> (p) FAILED.
- check.py (quoted): `- 09:18 CHECK build-uma-positive 2b206a0a2 vs base fbbe49808: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS RAN); unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 189/0; replan 23/0; lock 256/1 (1 known); ladder 0/0 (NO TESTS RAN); foxcopyup 7/0; cpuonly_count 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 71/1 (1 known); prot 75/0; darnervis 0/0 (NO TESTS RAN); NO NEW FAILURES; log check-logs\20261206-085320-build-uma-positive.log`. Groups marked NO TESTS RAN are no observation.
- Exe: `W\builds\uma-positive-2b206a0a2\victory-uma-positive-2b206a0a2.exe`, sha256 `ee7160267b199a27846b6c55824f4bd10fc0a3f6bb3476fab15b3f7e706c4b5d`, 17,311,232 B; `cargo build --release -p victory -p mangrove` through the lock; embeds 2b206a0a2; `mangrove-2b206a0a2.exe` sha256 `41b0e168d3b1b24d2f6e077215091c24a68912a4fb49c3af505d525ed5152a39`; MANIFEST.json beside them. Not copied to the rig, not run.
- Benchmark reference (MAX, run 082826, pinned pose): FAST 30.2 / 31.65 ms medians at ~6.0k draws; two identical phases differ by 1.3 ms, so an arm must move > ~2 ms to count. The expected -1..-3 ms of this lever may sit inside that floor: read the counters first.
- ARCH-1 arm proposed by MAX (HEAP_TWIN=0, UMAPOS_RO_ONLY=0, UMAPOS_MIN_KB=64, UMAPOS_REAP=1, PROT_LAZY=4, ARCH1_HOT=1): use `VICTORY_UMAPOS_MIN_KB=256` instead of 64 (break-even per lease, section 2); expected ~0 on the FAST population (2.5 MB/frame of sends replaced, refresh kept), I_Lim.
- Not done: no independent review of cf503c4d1 (CONDUCTOR step 6 is owed before a run decides anything); no game run; off = byte-identical is by reading (each new hook sits behind `hot::compare()`), not by a binary diff.

## 6. Next levers, in order (not built)

1. A served take for the texture pass, if the run shows it refusing the hot set (I_Lim: its reads are its own; the hook exists in `host::copy_mapped`).
2. One `VICTORY_PREP_SPLIT=2` arm on FAST to attribute the ~14 ms of spread job time nobody has a timer for (U_Lim today).
3. `VICTORY_UMAPOS_MIN_KB=256` as the standing floor in any ARCH-1 arm (break-even, section 2).
4. In-place windows for P1/P2 (route (e)): only with the user's sign-off on the read moment and a canary; I_Lim (contiguous import of section views), not H_Lim.

## Files this task changes (coordination)
`watch/hot.rs`, `watch.rs` (the hot exports and tests only), `shadow.rs` (`update_free_legacy` asking label, `copy_stale` -> `take_hot`, `bulk_at`, `merge_under_writes` asking label), `host.rs` (`copy_mapped_inner`, 6 lines), `texture.rs` and `memory.rs` (asking labels). Not touched: `arch2.rs`, `arch1_lease.rs`, `arch1_section.rs`, `arch1_hot.rs`, `prot.rs`, `heap_twin.rs`.

## Sources used
Run logs 064336, 073541, 074657, 075255 (one steady second each, quoted lines). graphify-code (located the refresh / copy nodes; the snapshot has no `watch/hot.rs`, so lines are from the worktree). graphify-notes (in-place / PB-23 lineage). Notes: UMA-POSITIVE-1, UMA-MATRIX-1, UMA-HOTSPOTS-1, ARCH1-LEASE-COST-1, ARCH-PARKED-1, GUARD-HOT-FIX-2, GUARD-HOT-REVIEW-2. Contracts by rule id from those notes and docs/contracts. Kit graph: not queried (no new question about what the console guarantees). Exa: not used (no new driver / D3D12 question; the TLB-shootdown and volatile-handle references are already in the predecessor notes).
