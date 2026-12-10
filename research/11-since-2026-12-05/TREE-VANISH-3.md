# TREE-VANISH-3: the one-frame "everything cull-fed vanishes" after a look-back, in the heap-twin configuration

2026-12-06, agent TREE-VANISH-3 (Opus 5.5, architecture / difficult implementation). No game run by me.
First agent died on the acct-6 limit at 15:01 with the code written and the first test build failing (6 errors: the new tests sat in `o3_ro_tests`, the test `Rig` lives in `mod tests`). Resumed 15:2x (Opus 5.5, acct 3): tests moved and fixed, accounting fixed, a hazard counter for `1` added, tests run, committed.
CORRECTION (user, via MAX 15:06): the lead relayed at 14:40/14:44 ("heap size, textures, CPU timing, dirty page sync") concerns the unified-memory route as a whole and belongs to UMA-PRIME-1. It is NOT a hypothesis or evidence for this bug and is removed below. The cause here was reached from the code before that message arrived (the first agent's thread was already reading the heap twin's sync when it came).
Branch `max/tree-vanish3` (worktree `build-tree-vanish3`, off integration 7d817252e). Switch: **`VICTORY_TWIN_SYNC_EXACT=0|count|1`** (launch only, default 0 = byte-identical old path).
Labels: MEASURED / CODE / KIT / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Answer in one paragraph
In FAST the title's 185 MB private graphics heap has a twin in card memory (`VICTORY_HEAP_TWIN=1`, "all": every part, gpu-ro 38 + wc 47 + noncoherent 100 MB, is twinned). Shaders write into the twin, and in this mode their writes never reach title memory. Before host submissions, the twin's sync copies every **whole 4 KiB part** the title CPU wrote from title memory into the twin (`heap_twin::sync_run`). Any byte in such a part that a shader wrote (for example an instance count a cull stored into an indirect-argument record) is put back to title memory's stale value. The copy is a CPU store straight into card memory, made while earlier lists can still be on the card. If it lands between a cull and the draws that read its output, every draw fed from those parts draws nothing for that one frame. The next frame's cull writes the counts again. On the console a CPU store changes only the bytes it stores (LD-A1). The new switch's `1` sends only the bytes the title changed since the part's last send. `count` keeps the old send and prints a line for every sync that reverts card-written bytes of indirect-argument parts.

## 1. Cause and labels
- MEASURED (run 20261206-142523, exe 7d817252e, FAST + TREE_CULL_WIDE + HOST_RT=shadow + RT_SITES=host + FREECAM_CONSISTENT; the heap-twin lines at 12:33:57.86 / 58.86 / 59.87Z):
  - heap 0x6000000 + 185 MB is private and twinned (5 parts, all three classes).
  - Per frame: 10 syncs, **~2,700-2,960 4 KiB parts copied (10.6-11.6 MB)**, and 14.3-15.0 syncs with flights in the air (ahead thread included).
  - Per frame: **shader writes declared on placed (twin) copies 59-70 (2.0-2.2 GB declared)**. So shaders do write the twin.
  - Copies across a part's edge are not served by the twin (~370 lookups a frame). Their copy-back ranges never touched the twin ("writer flights sent 0.0"; O3 waits 0).
  - "placed since the start 4" did not change over the turns. So the cover-reset path (below) did not fire in this window.
- CODE (heap_twin.rs header): mode `1`: "Shader writes there stay in the twin, never seen by the title's CPU ... and a 4 KiB part the CPU wrote is sent over what shaders wrote beside it". `sync_run` (old L1787-1825): the journal's written parts are clipped to the placed spans and `copy_nonoverlapping`'d from title memory into the mapped GPU-upload twin. There is no merge with what the card wrote.
- CODE, second trigger of the same fault: `Twin::cover` (every new placement not already covered) sets the chunk's asking to 0. The next sync then re-sends every part the CPU **ever** wrote in those 2 MiB chunks (`parts_since(page, 0)`), inside all spans, old ones included. It did not fire in the vanish window (MEASURED, above), but the fix covers it.
- CODE, why the draws read the twin: indirect args come from `shadow::find_any` → a lookup inside one heap part → the twin's placed copy (`heap_twin::part_cached`). The culls' outputs reach those args only by a card write into the twin. A write through a cross-edge copy would never reach the twin under UNIFIED_BACK=1 (no copy-back ranges), yet trees draw in most frames. So the args the draws use are card-written bytes in the twin: exactly the bytes a whole-part send reverts.
- KIT (GDKX 10.0.26100.9661, GPU memory access whitepaper, "[REDACTED: kit quote]", "[REDACTED: kit quote]"; own words): one physical memory. Partial writes are merged by hardware read-modify-write at 16/32-byte blocks. The CPU's write-back caches work per cache line. Nothing on the console works at page granularity.
- EXA (untrusted): GPU upload heaps forward CPU stores straight into video memory over the bus. There is no ordering with lists already executing; the application orders with fences. So our sync's store lands at an arbitrary point of the card's timeline.
- GUESS (the link to that frame; what proves it): the culls' indirect-argument records share 4 KiB parts with bytes the title CPU writes. The title writes such a part while the card is between the cull and the draws of an earlier frame. That happens when the card falls behind the CPU, as in the ~1 s after a turn: every turn window has 25-27 frames, about 800 copy-queue brackets against 330, and the card idle 16 ms instead of 8 (MEASURED in all twelve turn windows, not only the vanish one). So the per-second log cannot single out the vanish frame (MEASURED: every log field of 12:33:59 matches the other turns' windows). **Count that proves it:** a `TWIN SYNC REVERT ... indirect-argument parts` line within ±1 title frame of each recorded vanish, with `flights in the air yes`, and none (or far fewer) in turns without a vanish. **Count that kills it:** `count` runs whose argument parts are read (`twin read: argument parts > 0`) and show `card-written bytes ... in argument parts 0`. The card then never writes args in the twin, and the cause is elsewhere (U_Lim).
- Why not every turn (GUESS): the race needs both a title store into such a part and the card lagging by more than the cull→draw gap at that moment.
- Scope: the 12-01 vanish runs (TREE-VANISH-1/2, 164350-175347) predate the heap twin. This fault cannot explain those. What is ruled out there stays ruled out (INDIRECT_BATCH, THIN_THREADS, CARD_STEPS, PRESENT_DRAIN were not touched or proposed).

## 2. Contract map (docs/contracts, kit 10.0.26100.9661)
| rule | what it guarantees (own words) | old sync | `1` |
|---|---|---|---|
| LD-A1 | one copy: a GPU store changes bytes in place; bytes nobody else stores keep what was left | BROKEN: a CPU store to byte X makes our sync overwrite card-written bytes beside it with stale title bytes | kept for every byte the title changes; see the limit row |
| CP-A25 | title writes before the submit call are seen by that submission; the title's next bytes may replace ours only once every reader of the range has read it, and not before | BROKEN twice: (a) bytes the title never stored are replaced; (b) the replacing store is a CPU store into card memory made while earlier lists (readers) can still be on the card (14-15 syncs a frame with flights in the air, MEASURED), so even the title's own new bytes can land before the earlier readers ran | (a) kept; (b) NOT fixed: `1` stores at the same moment, only fewer bytes (sec. 6, next design) |
| GX-A10 | the title reuses memory only after a fence says the GPU is done | not the issue (the title's own bytes) | unchanged |
| our design: "title wins" | stricter than the contract | | unchanged |
| limit of `1` (U_Lim / I_Lim) | a title store of the **same value** title memory already holds, over a byte the card changed since, is not sent: the write watch names written parts, not bytes. On the console that store would win. | (old rule sends it, together with the clobber) | NOT SENT; counted as "compared parts with no byte changed" (an upper bound of such parts). Default change needs the user's sign-off (SILENT on how a title resets GPU-written counters). |

## 3. The switch, the observer, the fix (CODE, `crates/victory-gpu/src/heap_twin.rs`, hook in `draw.rs` execute_indirect)
`VICTORY_TWIN_SYNC_EXACT` (launch only; only acts with HEAP_TWIN=ro/1 and a live twin):
- `0` (default): one cached read in `sync_run` and in `note_arguments` (draw.rs). Same copies as before (byte-identical path).
- `count`: the same whole-part send. In addition it keeps a record per 4 KiB part of what the syncs last sent (`Sent`, sharded by chunk). It reads the twin before the send for parts holding indirect arguments (up to 32 per sync run; argument parts are noted from `execute_indirect`'s records and count buffer) and for a sample of 2 others.
  - card-written bytes = twin ≠ last send.
  - REVERTED = card-written bytes the title did not change (the whole-part send puts title memory over them).
- Hazard counter (both modes, read argument parts only): parts the watch names written, with no byte changed, whose twin bytes the card changed: a same-value title store (e.g. a count reset to 0 while title memory already holds 0) that `1` does NOT send. Printed as `hazard of 1 (...) F` a frame. Under `count` it forecasts what `1` would drop; under `1` it counts parts where it may have dropped one (upper bound). Test `the_hazard_of_exact_is_counted` (must-fail: the count must read 1 in the hazard case, 0 in its negative control).
- `1`: sends only the byte-exact runs where title memory differs from the record. A first send (no record) is sent whole as before. Same counts, the reverts now read KEPT. Our other twin writers (`write_through`, `fill_uncovered`) update existing records, so they are not taken for card writes.

Lines:
- Per sync run that reverts (or keeps) card-written bytes of argument parts, a `warn` line (at most 40 a second, the rest counted):
  `TWIN SYNC REVERT at HH:MM:SS.mmmZ title frame F: card-written bytes of indirect-argument parts REVERTED to title memory: N bytes in K parts (first 0x...); flights in the air yes|no; ...`
  (`TWIN SYNC KEEP ...` under `1`). **This is the line that should flag the recorded vanish frame.**
- Per second (with the heap-twin lines): `heap twin exact sync per frame (VICTORY_TWIN_SYNC_EXACT=..., TREE-VANISH-3): <state>; parts sent P = first sends F + compared C + unaccounted U; ... twin read: argument parts + sample = compared - not read (...) - unaccounted; card-written bytes seen W, of them under a whole-part send V (REVERTED|KEPT); in argument parts ...; syncs that reverted argument bytes ... a frame (... with flights in the air; lines, unsaid); positive control: title-changed bytes whose twin still held the last send A; twin reads T ms; parts with a record; argument parts known`.
  - Accounting: both `unaccounted` must print 0. (Resume fix: the parts total is now counted the way `send_run` walks 4 KiB parts; the old `SyncParts` total takes `div_ceil` of byte-range runs, which differs where a span edge is not 4 KiB aligned and would have printed a false non-zero.)
  - State word (vacuous-zero rule): NOT EXERCISED (no part sent) / ARMED, NOTHING READ (card writes NOT OBSERVED) / OBSERVED.
  - Positive control: A > 0 shows the twin read sees real data (the title changed a byte and the twin still held the old send).

Cost (GUESS until measured, printed as "twin reads ms"):
- memory: a 4 KiB record per part the title ever wrote in the twin's spans (the run writes ~11 MB a frame, mostly the same parts), printed as "parts with a record (MB)".
- CPU: a 4 KiB compare per sent part.
- `1` sends fewer bytes over the bus (only changed runs), which may pay back the compare.
- twin reads (uncached card memory): at most 34 parts per sync run.

## 4. Tests (targeted, through tools\lock; must-fail halves)
In `heap_twin::tests`, on the existing write-watch Rig (title memory = write-watched pages, twin = a buffer of ours):
- `the_exact_switch_parses`
- `changed_runs_are_byte_exact`
- `an_exact_sync_keeps_what_the_card_wrote_beside_a_title_store`: title stores byte 0, card stores byte 8 of the same part. `1` → (2, 0x77). **Must-fail half:** `0` and `count` → (2, 0): the old rule reverts the card's byte. The test fails if it did not.
- `the_observer_counts_what_a_whole_part_send_reverts_in_argument_parts`:
  - `count`: looked 1, card 1, reverted 1, part hit 1, positive control agree 1.
  - `1`: the same counts, byte kept.
  - Negative control: no card store → 0 reverted.
- `an_exact_sync_matches_a_model_of_one_shared_memory`: 20 rounds of random title and card stores on disjoint bytes of 4 parts. `1` → 0 bytes off the one-memory model. **Must-fail half:** `0` → > 0.
- `a_write_through_keeps_the_record`: our own write is not counted as a card write.
- Existing heap_twin tests (sync, ordering, spans, canary) run unchanged with the switch off.
- `the_hazard_of_exact_is_counted` (resume): `1` drops a same-value store over a card byte and counts it (1, 0x55); `count` sends it and counts it (1, 1); negative control (title changed the part) 0.
RESULT (15:3x, through tools\lock, `cargo test -p victory-gpu --lib heap_twin`, log results\TREE-VANISH-3\test3.log): 37 passed, 1 failed = `heap_twin_admission_obeys_effective_late_submission`, the known stale test of the base (not touched). All 7 new tests pass. `cargo check -p victory-gpu` (non-test build): see results\TREE-VANISH-3\check.log: clean (exit 0; no new warning).

## 5. The run for the conductor (no eyes; recorder on; scan each return as was done for 12:33:58)
Same pose and procedure as run 142523: free camera (-560, 60, 6) yaw 1.57 pitch -0.08, 180° away 3 s and back, **30 turns per arm**. Profile = FAST as in run 142523 (HEAP_TWIN=1, TWIN_AHEAD=1, TWIN_JOIN=1, TREE_CULL_WIDE=1, ...). Add `victory_gpu::heap_twin=info` to VICTORY_LOG (already in the profile) so the warn line and the per-second line print.
1. Arm A `VICTORY_TWIN_SYNC_EXACT=count`: the old behaviour plus the observer. Expect vanish frames at about the old rate. Each vanish frame should have a `TWIN SYNC REVERT ... indirect-argument parts` line within ±1 title frame (clock matched to the recording as in TREE-VANISH-2: log = recording start + rec s).
   - GO for the cause: ≥ 80% of vanish frames have a REVERT line at ±1 frame with flights in the air, and turns without a vanish have far fewer.
   - NO-GO: argument parts read every second (state OBSERVED, argument parts read > 0) and argument card-written bytes 0 → this route is not the cause (U_Lim; report it).
2. Arm B `VICTORY_TWIN_SYNC_EXACT=1`: the fix. Expect 0 vanish frames in 30 turns, `TWIN SYNC KEEP` lines where A had REVERTs, and frame time within noise of FAST (judge only at matched draws).
   - Stop line: anything new looking wrong (counters that grow: trees multiplying / exploding instances = the same-value-store limit of §2; the `hazard of 1` field > 0 says it can happen). Stop and report.
   - Read arm A's `hazard of 1` first: if it is clearly > 0 at the pose, the title resets card-written bytes with stores of the value title memory already holds, and arm B is expected to show stale or growing counts: run B only with eyes ready to stop, or skip it and build the next design (sec. 6).
3. Zero-build cross-check (existing switch): Arm C `VICTORY_HEAP_TWIN=ro` with the switch off. Only GPU read-only parts are twinned, so there are no shader writes in the twin. Expect 0 vanish frames if this is the cause. (The PLAYABLE-2 profile already proposes HEAP_TWIN=ro.)
4. To move the rate (the timing dependence the GUESS of sec. 1 predicts: the card lagging the CPU; existing switches only):
   - `VICTORY_TWIN_AHEAD=0`: each host submission syncs itself instead of the ahead thread syncing at the title's submit. Later stores mean less CPU-ahead, so the rate is expected to fall.
   - `VICTORY_LATE_WAIT_LISTS` 256 → 32: fewer lists in flight, so fewer syncs with flights in the air (the per-second "syncs with flights in the air" shows it). The rate is expected to fall.
   - A heavier texture load at the turn (more copy-queue work, the card further behind) is expected to raise it.
   - Read "syncs that reverted argument bytes ... a frame" against "syncs with flights in the air".

## 6. Not verified / limits
- NEXT DESIGN if arm A confirms the cause (I_Lim, cost not known, not built): send argument-part bytes on the card's timeline instead of with an immediate CPU store: record the part's send as a copy at the head of the next host submission, so it lands after every earlier list on that queue (CP-A25 'not before the readers ran'), and keep the whole-part send there, so the title's same-value stores win as on the console. Cross-queue readers need the existing flight fences. This fixes both the clobber and the timing; `1` fixes only the clobber and carries the hazard above.
- The test `heap_twin_admission_obeys_effective_late_submission` fails in this module run; it fails on the base too (board, STACK-RUN-1b 12-06 03:2x: stale expectation since VICTORY_TWIN_LATE defaults to 1). Not touched here.
- No game run of the branch (no exe built by me; one train builds it). Whether the culls' argument parts share 4 KiB parts with CPU-written bytes is a GUESS until arm A (U_Lim).
- The per-draw GPU readback observer ("indirect counts as the draws saw them") is NOT in integration. It sits on `codex/cull-readback` (CULL-READBACK-2). My observer watches the mechanism at the host (the revert of card-written argument bytes, and when), not the draw's consumption (I_Lim: porting that probe is the next step if arm A is NO-GO).
- `1`: same-value title stores over card-changed bytes are not sent (§2 limit, U_Lim). The old rule sent them only as a side effect of the clobber.
- The twin read is capped (32 argument parts + 2 sampled per sync run). Over the cap is counted ("argument parts over the cap"), never read as zero.
- The 12-01 (pre-twin) vanish has another route; nothing here addresses it.
- Code graph: `docs\graph\src-current\graphify-out\graph.json` is missing (only .bak files). I used `graph.json.bak-20261206-1331` (integration 2f08ee7f6) for `execute_indirect`'s callers and callees; every line was re-read in the worktree.

## Sources used
- Code graph (CLI, the 13:31 backup): execute_indirect's call chain.
- Contracts: CP.md (CP-A2, CP-A14, CP-A25) and LD-A1 rule texts re-read on resume.
- Notes: TREE-VANISH-1/2, TREE-MECHANISM-1, CULL-READBACK-2, TREE-POPIN-1 read; WORKBOARD + archive grep (tree / vanish / cull readback). graphify-notes not queried separately: the grep covered the topic.
- Kit graph: query on CPU/GPU shared memory → the GPU memory access whitepaper sections (cited above in own words).
- Exa: one search (GPU upload heap CPU stores vs executing lists): NVIDIA, AMD GPUOpen and DirectX-Specs pages; untrusted text.
- Run log 20261206-142523 victory.log (per-second lines 12:33:20-12:34:21Z; freecam commands; heap twin lines).
