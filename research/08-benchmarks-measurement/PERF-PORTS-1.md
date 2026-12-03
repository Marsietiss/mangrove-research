# PERF-PORTS-1: confirmed performance wins from the port sources that are not in the 0.4.5-exp4 build

Implementation sub-agent (docs + code, no game, no push, no merge). 2026-12-03.
Worktree `build-perf-ports` (under `ext\VIctory`), branch `max/perf-ports`, base `2ce1ceff0`
(the shipped 0.4.5-exp4 line). Zero-copy code untouched. Nothing was run in a game: no ms figure
below is ours unless it is labelled OURS and cites the log it came from.

## 0. Bottom line

- Two changes ported, each behind a launch switch that is OFF by default, one commit each:
  - `6b7678474` `VICTORY_ASK_FLUSH` (one write-watch asking per flush),
  - `e88cd5aad` `VICTORY_HEAP_LOOK_QUIET` (the heap pass looks once, not twice, at a written slot).
- Honest size: both are small CPU-prep levers. Expected effect 0-1 ms (ASK_FLUSH) and about 1-2 ms of
  heap-pass time (HEAP_LOOK_QUIET, a share of it off the critical path). They are candidates for a
  matched-draw A/B, not wins.
- The reason there are only two: most of what the port sources measured is already banked in this
  tree under another name, was judged neutral or picture-bad here, does not execute in our
  configuration, or is zero-copy adjacent (excluded by instruction). Section 2 lists every one with
  the reason. Section 3 lists switches that already exist in the build, are off, and carry a measured
  basis but were never judged on exp4: those need an A/B arm, not code.
- Gate: `check.py` with `--base 2ce1ceff0`, NO NEW FAILURES (section 5).

## 1. Sources read, in the order asked

1. Graph tools (graphify-code / graphify-notes): not available as tools in this session; I read the
   code directly in the worktree and the notes by grep. Said once here so no row below claims a graph hit.
2. Assessments: `SCOUT-INTEL.md` (sweeps to 11-28), `scout-applied\` drops 12-01 (1030 to 1826,
   ReVIctory sweep, Fluxer corpus), `PORT-MAP-VERIFY-1.md`, `VICE-TAY-ASSESSMENT-1.md` (ranked table,
   sec 3), `EXPORT-LISTS-ANALYSIS-1.md`, `COMMUNITY-EXPORT-ANALYSIS-1.md` (claim table and sec 7),
   `XCL-AUDIT-1.md` (sec 5 performance claims), `LOCK-FREE-PORT-DESIGN-1.md` (headings), the
   WORKBOARD tail and the MAIN/SCOUT/CODEX lines, `FOXHOUND-413.md`, `FOX-COPYUP-1.md`,
   `COPYUP-COUNT-1.md`, `COPYUP-STATUS-1.md`, `COPYUP-SENDGAP-*`, `SUBMIT-DESCRIPTOR-DESIGN-1`
   (via its board lines).
3. Local reference checkouts: used through the notes above (`ref\foxhound`, `ref\bench`,
   `ref\revictory-clone`, `ref\lobomfz-xmem` already have notes; I did not fetch anything; the
   Marvisak remote was not touched).
4. Offline spec mirror: not needed; every question was about our own code and measured logs.
   Exa: not used.

Our own live evidence used: the published exp4 eye run (`20261203-032026`, the byte copy of the shipped
exe, lean frame lines only, no diagnostics lines) and the older diagnostics runs cited by the notes.

## 2. Ranked candidate table

Evidence labels: OURS = our measurement (run or count named); THEIRS = a donor's measurement on their
rig; CODE = read in the tree; GUESS. "In build?" is about the exp4 tree `2ce1ceff0`.
"Expected ms" is at matched draws on our rig and is a bound, never a prize.

### 2a. Ported (two)

| # | Candidate | Source (idea only) | Evidence and whose | Expected ms | In build? | Status |
|---|---|---|---|---|---|---|
| 1 | One write-watch asking per flush for the copies the standing asking does not hold (`VICTORY_ASK_FLUSH`) | community patch series item 10, paired same-binary A/B, RTX 5080 + 8-core CPU | THEIRS: ww_ask 22.2 to 18.3 ms, +12 % fps, longest frame 327 to 85 ms (isolated switch). OURS: 492-504 kernel askings a frame at the shop and heavy spots, 73-76 of them by `ask_ahead` and the rest one per copy (COPYUP-COUNT-1, exp2-base config); exp4 lean line: texture refreshes spend 0.8 ms a frame (all threads) asking the write watch. CODE: with the default `ask_once`, `ask_ahead` returns at once while the standing asking is held (`watch.rs ask_ahead`), so uncovered copies ask one by one. | 0 to 1 (our asking is byte-bound, about 1.7-2.5 us per MB, so batching calls pays only where concurrent askings contend; the donor rig had 8 cores) | No (absent) | PORTED `6b7678474`, off |
| 2 | The heap pass looks once, not twice, at a slot the title wrote (`VICTORY_HEAP_LOOK_QUIET`) | community PR with an in-run A/B on an RTX 3090 (heap pass looks 6.2 to 4.2 ms a frame; wait at list close 5.98 to 4.51 ms with its thread change) | THEIRS: as stated (6-8 phases per arm, in-run). OURS: exp4 eye run frame line "heap buffers 1.0 passes 4.2 to 7.8 ms" per frame. CODE: `mirror(..., for_draw=true)` calls `note_buffer(seen=true)` which puts the slot back in `changed`; the pass's own look is such a call, so each written buffer slot is looked at in two passes running (descriptor/host.rs `note_buffer`, draw.rs `heap_buffer_pass`). | about 1 to 2 of the pass's 4-8 ms (the pass partly runs beside the lane) | No (absent) | PORTED `e88cd5aad`, off |

### 2b. Already in the build, off, with a measured basis, never judged on exp4 (arm, no code)

| Switch | Basis | Expected | Note |
|---|---|---|---|
| `VICTORY_DESC_MIRROR_CAP=1` | OURS: the exp4 eye run descriptor line, "heap range asked about 781 / 816 / 837 MiB" a frame with 1.92 / 1.72 / 1.63 ms asking (about 2.3 us per MB, as measured elsewhere); THEIRS: descriptor mirror scan 38 to 18.5 MiB, combined with another change. Review `TWINS-REVIEW-1`: run OK, off byte-identical, cap loses nothing. | about 0.5 to 1 | launch-only |
| `VICTORY_VIEW_THREADS=8` (default 4, 6 for records) | THEIRS: wait at list close 5.98 to 4.51 ms (threads alone, in-run A/B, RTX 3090) | 0.5 to 1.5 on a CPU with spare threads | env exists, `land.rs each_view` |
| `VICTORY_CARD_CHANGED_LIST=1` | OURS: card bucket -1.8 ms, consistent (P3-AB1, older base) | up to 1.8, base differs | live in `ab::pick`, off |
| `VICTORY_ASK_TIGHT=1` | OURS: asking walked 1.47 to 1.05 GB, about -0.4 ms (CC2); COPYUP-COUNT-1 says a tighter gap adds calls, "not a clear win" | 0 to 0.4 | off |

### 2c. Excluded as already banked in exp4 (or its line)

Freeze fix `map_decouple=3`; flicker fix `lazy_holdback=1` + `lazy_compare_mb=64`; the fast pair
(`unified_back` 1 + 256 lists, merged as `EXPERIMENTAL_PERF`); DLSS. Banked under other names (code
read): card compare batching = `host/card_passes.rs Batch` (donor "CARD_COMPARE_BATCH", 5080 tester p95 -14 ms);
`release_dynamic` batched in groups of 16 (`descriptor.rs`, ported #1429); AVX2 compare and diff
(`safecopy.rs`, `shadow.rs word_runs_avx2`, `torn.rs`; the donor "AVX2 alone -10.9 ms" is already ours);
drop thread and 16 retirement shards (`host.rs drop_aside`, `RETIRED_SHARDS`); `table_same`;
aligned root views (`draw.rs root_view`); NVIDIA view cap (`PORTABLE_VIEWS`); guard unlock family
(`guard_outside`, `alias_protect_unlocked`, `map_decouple`); `open_unlocked`, `range_memo`,
`parallel_copy_back`, `land_free` (judged neutral, PROJECT.md).

### 2d. Deferred or excluded, with the reason

| Candidate | Source | Evidence | Reason |
|---|---|---|---|
| Retirement queue append-at-end | Vice-Tay 5f14a277 | THEIRS: ~15 % of translation-worker time, +2.4 fps | CODE: ours is 16 shards, each `partition_point` + `VecDeque::insert` near the tail, not a linear mid-queue insert; no count shows the cost here; a retirement change from the same source (#295 batching) measured BAD here (MOD8, board 608). Needs a count first. |
| Scratch spare pool give-path evict-oldest | Vice-Tay | THEIRS: degraded state 7.6 to 13.8 fps (not peak) | CODE: only two chunk sizes (256 KiB, 4 MiB), so exact-size reuse clogs far less; oldest-first trim exists (pressure-gated). No clog counter here. |
| `ASK_ONCE_GAP_KB` / `heap_ask_lines` / `submit_parallel` | #4571, #4653, #4576 | THEIRS: synthetic asking 11.9 to 3.9 ms. OURS (ask-cheap, shop 256): gap 512K -0.46 ms [-0.90,-0.08] drift flagged, others noise | below the noise floor; COPYUP-COUNT-1 models a net loss from added calls. Exists on `max/ask-cheap`, not on this line. |
| STEPS_FAST (O(log n) forget of kept spans) | community series item 02 | THEIRS: -8.3 ms combined with a twin skip we already have | no isolated figure; the design re-sorts an index after every insert; not ported. |
| SOFT_FAST (one timer per fill flush) | series item 08 | THEIRS run_deferred -33 % | our earlier port is recorded as "directly adapted" (provenance gray); do not take; rewrite only if a count shows ~12,000 timer reads a frame in exp4. |
| GUARD_SHARDED, LOCK_TRIM | series items 01, 09 | THEIRS: refreshes 33 to 19 ms on a stock base | our guard path is already unlocked three ways (banked above); mechanism differs. |
| PROCESS_MEMORY=0 (VirtualQuery walk every 5 s) | series | THEIRS: p75 -13.7 ms | does not execute here: no such walk in our tree (board 2257). |
| Win32 thread-local (FastTls) | #4837 | THEIRS: ~29 % of list-thread CPU | claim is about the windows-gnu std target; we build x86_64-pc-windows-msvc (`rust-toolchain.toml`). Mechanism does not execute. |
| Heap round coalescing (`HEAP_TICKET`) | donor doc 04 | OURS: heaps wait 1.85 to 0.1 ms (CC2) | judged picture-bad (shirt corruption CC1-CC4e), ceiling 0.63 ms (DESC-SITES): DISQUALIFIED as a reference. |
| 4 KiB copy-up granularity | OURS count | 3.7x fewer bytes sent, ~6-7 ms thread time | refuted for correctness (COPYUP-SENDGAP-REFUTE-1 P0-1) and copy-path adjacent; not touched. |
| CPU-RO sub-region of the 174 MiB resource | Fluxer corpus | THEIRS: copies -58 %, flight wait 7.2 to 0.2 ms | ring / zero-copy territory; excluded by instruction. |
| `WINDOW_KB=1024` + tails | Fluxer corpus | THEIRS: -0.9 GB | memory, not ms; config only. |
| DStorage oldest-first + wake one | ReVIctory f49e421df | THEIRS [A]: 8.4 s of 44.7 s worker CPU in wake-ups | streaming latency, not frame ms; one author's counters. |
| `FG_REFLEX_OFF` | #4880 | [A] 27.7 to 37.6 fps, FG 4x only | frame-generation runs only; `set_reflex` unverified here. |
| WAVE_FOLDED_SKIP, `CARD_STEPS_LEARN` defaults | #4201, #4815 | THEIRS: GPU-bound gains; four defaults cost 21 % | our frame is CPU-bound (the exp4 frame line reads 0.1-1.1 ms "on the GPU", indicative only); donor regression. |
| Persistent decode cache, AVX-512 BCPack | Vice-Tay, doc 05 | THEIRS: fps within noise | low priority, 7.5 GB vs our 20 GB floor. |

## 3. What the code changes do, and the checks I applied to my own work

### 3.1 `6b7678474` VICTORY_ASK_FLUSH (watch.rs, host.rs)

- `watch::ask_more(ranges)`: while a submission's standing asking is held, the ranges of a flush that
  the standing asking does not cover (`covers(&ahead, ..)`) are asked together, joined as `ask_ahead`
  joins them (8 MiB gap, or 0 under ASK_TIGHT), on the submitting thread before the refresh threads
  start; every page the kernel names is noted under a new asking number before anything reads
  (CP-A25, WT-A19), `ahead` is extended never replaced, and the kernel bits are only reset by an asking
  whose answer the journal keeps (WT-A7).
- Review finding on my own first draft (the earlier branch version re-asked ranges the standing asking
  already holds): that would ask MORE megabytes than today, at about 2.5 us per MB, a likely net loss.
  This version leaves held ranges to the standing asking, exactly the set the per-copy asks would have
  asked, just batched. Also: `ahead` is only extended if the standing asking is still held when the
  journal lock is taken (it may have ended on another thread; the pages found are noted regardless).
- Three call sites in `host.rs Batch`: the front refresh, `flush_all`, and the due textures in `flush`.
  OFF cost per flush: one cached bool load (`ask_flush()`); the due-texture Vec is only built when on.
- Reachability: with the default config (`ask_once` on) the standing asking is held for the whole
  preparing of a submission, and flushes with 2 or more refreshes reach the call. NOT unit-tested: the
  three call sites themselves (a `Batch` needs host copies). Their runtime proof is the new frame line.
- Counters (section 7): "flushes came by" is counted only with the switch on, so a line that prints
  says the switch was on; "came by 0" is no flush reached it, not a missing count. Fallback is counted:
  "found a standing asking" below "came by" means flushes with no asking held.

### 3.2 `e88cd5aad` VICTORY_HEAP_LOOK_QUIET (draw.rs, descriptor/host.rs, descriptor.rs, host.rs)

- Mechanism (CODE): a title write of a buffer view queues its slot (`note_buffer`, `changed.put`). The
  slot is not made by that write (`later` for buffer views). The heap pass's look calls
  `mirror(index, handle, true)`, which makes the slot and calls `note_buffer(seen = true)` which queues
  the slot again; the next pass looks again (quick path, same answer). So every written buffer slot is
  looked at in two consecutive passes. With the switch the pass uses `mirror_pass` (a look that does not
  queue again); a title write, or a draw's look, still queues; a look that found no host copy queues the
  slot again itself (`after_pass_look`), so the old one-extra-retry is kept.
- What it gives up, said plainly: a slot whose host copy is replaced WITHOUT a rewrite of the slot is
  found by the pass over all slots (every 16th pass, `HEAP_ROUND`) instead of by the next pass. The
  extra look of the old path was a one-frame courtesy, not a guard; the every-16th pass is the guard.
  This touches buffers shaders pick by index, which include skinning data: it is a HARD picture gate.
- OFF: `note_buffer` and `mirror` are now thin wrappers passing `requeue = true`; the pass computes one
  cached bool per pass. No lock, allocation or kernel call added.

## 4. Must-fail demonstrations (each shown failing, then restored byte-identical, then green)

`ASK_FLUSH`, test `watch::tests::ask_flush_asks_*` (3 tests):

| Planted fault | Result |
|---|---|
| M1: `ask_more` notes nothing after the kernel's bits are reset | FAILED `ask_flush_asks_what_the_standing_asking_does_not_hold_together`: "page 1's write was lost" |
| M2: asks the ranges `ahead` already holds again | same test: ranges `[1,1,1,3,0]` vs `[1,1,1,2,1]` |
| M3: pieces not joined (gap 0) | same test: `[1,1,0,0,1]` vs `[1,1,1,2,1]` (a piece alone is left to its copy) |
| M4: switch ignored (new route whatever the switch says) | FAILED `ask_flush_asks_nothing_with_the_switch_off`: `[2,2,1,2,3]` vs `[0;5]` |

`HEAP_LOOK_QUIET`, tests `look_quiet_*` (4 tests; they need the host GPU: they ran, and the planted
faults failing proves they are not vacuous):

| Planted fault | Result |
|---|---|
| L1: `requeue` ignored (always queue) | FAILED `look_quiet_a_pass_look_does_not_queue_its_slot_again_a_write_does`: `[3]` vs `[]` |
| L2: quiet decided by `seen` alone (drops title writes too) | same test: `[]` vs `[3]` on the title-write assertion |
| L3: `after_pass_look` does nothing | FAILED `look_quiet_a_look_that_found_no_copy_is_tried_again`: `[]` vs `[2]` |
| L4: `after_pass_look` queues a non-buffer slot | same test: `[5]` vs `[]` |
| L5: `mirror_pass` asks for the queueing | FAILED `look_quiet_mirror_pass_makes_the_slot_and_leaves_it_unqueued`: `[1,2]` vs `[2]` |
| L6: the real pass ignores the switch | FAILED `look_quiet_the_heap_pass_looks_quietly_only_when_on`: `[0,1,1]` vs `[1,1,1]` (this one goes through `draw::heap_buffer_pass`) |

In the real-pass test with the switch on, the synthetic slot's view DID show a host copy (retry count 0)
and the slot was left unqueued; with it off the slot is queued again: the saving itself, observed
through the real pass, not only the helper.

## 5. Regression gate (quoted)

Provided by `tools\check.py ext\VIctory\build-perf-ports --base 2ce1ceff0` (HEAD `e88cd5aad`):

```
- 05:32 CHECK build-perf-ports e88cd5aad vs base 2ce1ceff0: replan 23/0; lock 122/0; ladder 0/0 (NO TESTS RAN); reuse 0/0 (NO TESTS RAN); foxcopyup 3/0; cpuonly_count 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); looksquiet 4/0; NO NEW FAILURES; log check-logs\20261203-053129-build-perf-ports.log
- 05:33 CHECK build-perf-ports e88cd5aad vs base 2ce1ceff0: menu 154/0; NO NEW FAILURES; log check-logs\20261203-053242-build-perf-ports.log
- 05:51 CHECK build-perf-ports e88cd5aad vs base 2ce1ceff0: unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 93/0; inplace 9/0; card_steps 24/0; ab 7/0; settle_count 0/0 (NO TESTS RAN); cullrb 0/0 (NO TESTS RAN); firstread 0/0 (NO TESTS RAN); NO NEW FAILURES; log check-logs\20261203-053306-build-perf-ports.log
```

"NO TESTS RAN" groups are modules absent from this branch: no observation, not passes. No base build was
triggered (nothing failed). I added the group `looksquiet` to `tools\check-groups.json` (module with no
group before: `descriptor/host.rs`, `draw.rs`); the `lock` group already covers `watch::` and
`foxcopyup` matches `ask_flush_asks`. `cargo check -p victory-gpu` passes with and without
`--features diagnostics` (the in-run `ab::pick` arms compile).

## 6. Matched-draw A/B recipe for MAX (nothing here was run)

Build: one diagnostics exe from `max/perf-ports` `e88cd5aad`
(`cargo build --release -p victory --features diagnostics` through `tools\lock`). Both new switches are
launch variables, default off; with `VICTORY_AB` they flip in-run (`ab::pick`), which is the only way to
drive them from one launch (they are not `Live` entries, so ab.py's per-phase `set_switch` cannot).

Launch A (the question): exp4 shipped configuration (`EXPERIMENTAL_PERF=1`: 256 lists and
`unified_back 1`; `MAP_DECOUPLE 3`, `LAZY_HOLDBACK 1`, `LAZY_COMPARE_MB 64` are exe defaults) plus
`VICTORY_AB=20,VICTORY_ASK_FLUSH,VICTORY_HEAP_LOOK_QUIET` and `victory_gpu::ab=info` in `VICTORY_LOG`
(without it the phase lines are filtered out). Bit 0 = ASK_FLUSH, bit 1 = HEAP_LOOK_QUIET; windows
0 (all off, first), 1, 2, 3 (both), repeating. Spot: shop front `(-2029.14, -5326.99, 5.98, 0)` noon, fresh
copy of the pinned save, gameplay camera held, then the heavy spot `(-2058.0, -5257.83, 5.99)`.
At least 12 windows per arm: a cycle is 4 windows of 20 s (80 s) and each switch is on in 2 of them, so
6 cycles, about 8 minutes of play per spot, compared at matched draws (ab.py fit).

What to read per window:
1. `A/B phase N bits X on [...]`: frames, mean, median, p90, draws a frame: the matched-draw ms.
2. Frame line `preparing`, `copies`, and `heap buffers N passes X ms` (the pass cost itself: this is
   where HEAP_LOOK_QUIET must show).
3. New line "write-watch askings of a flush's copies per frame": with bit 0 on, `flushes came by` must
   be above 0 and `with the submission's asking standing` close to it; `asked their copies together`
   above 0. If `came by` is 0 in an on window, the switch never reached the code: VOID, no ms credit.
4. New line "heap pass looks per frame": with bit 1 on, `passes` about 1 per frame, `queueings left out`
   about the number of slots the title wrote (the saving, in events); `queued again for showing no host
   copy` should be small. Passes 0 in an on window: VOID.
5. Lean-line `texture refreshes ... asking the write watch and the guards` ms and the submitting-thread
   split line (`asking the write watch`) for ASK_FLUSH.

Noise floor 0.4 to 1.2 ms; expected effects are at or under it, so a result inside the floor is NEUTRAL,
not a win. A win needs the CI to exclude 0 and the picture gate to pass.

Picture gate (binding, before any ms is admissible): both arms must be picture-correct. Skinning faces
(the prison and Hawaiian-shirt scenes where faces explode on a bad copy) and RT flicker. HEAP_LOOK_QUIET
touches buffers picked by index (bone data): recorder on, KEEP, user eye. Any glitch the all-off window
lacks disqualifies that arm as a reference and its ms is not credited. ASK_FLUSH changes when
write-watch bits are reset: same gate.

Zero-code arms to add in the same session (section 2b; the picture gate applies to each):
`VICTORY_VIEW_THREADS=8` and `VICTORY_DESC_MIRROR_CAP=1` as launch pairs against the all-off
window; `VICTORY_CARD_CHANGED_LIST` can ride in the `VICTORY_AB` list (it is `ab::pick`-aware, up to 8
names). Run Launch A first, then these only if A says something.

## 7. Counters: no event versus no observation

- `VICTORY_ASK_FLUSH` line prints only when the switch is on (or a window had it on): zero then means
  the event did not happen; the line is absent when off (no observation made, none claimed).
- `VICTORY_HEAP_LOOK_QUIET` line likewise. Its `passes` and `slots` count the pass itself with the
  switch on, so `queueings left out` of 0 beside `slots` above 0 is a pass that found nothing written,
  not a counter that did not run.

## 8. Provenance and limits

- Every donor figure above is THEIRS and on their rig; none is a prize on our bar. All code is our own
  implementation of the idea in this tree's idiom; no donor code, kit text or kit binary was used or
  run. XCL was not taken from (the local snapshots are pre-relicense; nothing here needed them).
  An earlier branch commit of ours that is marked "directly adapted" (SOFT_FAST) was NOT taken.
- Untested here: the three `host.rs` call sites of ASK_FLUSH (runtime proof only), the interaction
  with `VICTORY_ASK_BESIDE` and `VICTORY_HEAP_TICKET` (both off by default, not exercised together),
  the diagnostics-only `ab::pick` flip mid-run (compiles; not run).
- The `look_quiet_*` tests return early on a machine without a host GPU; read their count in the check
  line as 4 only where a GPU is present.
- Disk: C: was 17-19 GB during this work, below the 20 GB floor, caused by other sessions (my target
  was 0.46 GB and is removed). No `rel/*` or `exp/*` target touched.
