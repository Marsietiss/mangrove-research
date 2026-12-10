# UPLOAD-FENCE-FIX-1: A4 ahead-upload outcome, and checked waits on the fetches of what shaders wrote

Opus child, 2026-12-06 22:17-23:xx PC clock. Branch `max/upload-fence` from integration 4adce7609, worktree `W\build-upload-fence`.
Source of the findings: our own review `notes\current\AMERICAS-REVIEW-1.md` (rows 1, 2), from the defect classes reported in prose by
Zeo (Project Americas, `notes\external\AMERICAS-CONSOLIDATED-20261206.md` 4.2 / 4.4, untrusted, read as a checklist). Nothing of
theirs was seen or copied; credited in CHANGES.md and CREDITS.md. Labels: CODE (file:line in this worktree at 4adce7609 unless said),
MEASURED, CLAIM (Zeo), GUESS. Limits H_Lim / I_Lim / U_Lim.
Sources used: the code graph was not needed past the review's own graph check (`finish` has one caller); every line below was
re-read in the worktree. Kit: not opened (the one rule used, GX-A12, is in `docs\contracts\GX.md`; nothing title-visible changes
on the success paths). Exa: not used (no driver behaviour in question: D3D12 fence semantics are the contract's GX-A12).

## Switch table

| switch | kind | values | default | note |
|---|---|---|---|---|
| none | - | - | - | The outcome fixes (A4 not-sent / uncertain, fetch waits) change only failure paths; success paths byte for byte as before. |
| `VICTORY_AHEAD_CONFIRM` | launch | 0 / 1 | 0 | Only the timeout case: a list whose 1 s wait for an upload ahead ends with it still on its way records NO upload of its own (1) instead of a second writer on the direct queue while the copy queue may still write the texture (0 = as before). Title-visible: that list may sample the texture before the ahead copy lands (it shows when the job's completion flips it); hence a switch. GX SILENT (no rule on our staging); LD SILENT on two host queues writing one resource (our I_Lim, not a contract item). Counted either way: warn "a list waited 1000 ms for an upload ahead still on its way: ..." (power-of-two counts). |

No switch for the rest: the old behaviour on those paths was simply wrong (a texture shown unfilled and never uploaded
again; bytes read from a fetch that was not confirmed). Ordering visible to the title: on a confirmed copy nothing changes (the
blocking wait returned, the fence is >= value: same moment as before). Only on a copy that never reached the queue is the texture
shown later (after the next list's upload, one texture pass later) instead of at once unfilled. Contract: GX SILENT on our internal
staging / when a host copy is shown (as the review says); GX-A12 (a fence completes at or past the wanted value; all ones after
device removal) is the rule both fixes keep for OUR host fences, which is stricter than the contract needs (it speaks of title fences).

## 1. A4: the ahead-upload worker (`crates\victory-gpu\src\texture\ahead.rs`)

**Defect: CONFIRMED (CODE, integration 4adce7609):** `work()` :257-261 `value += 1; if let Err(e) = self.copy(&jobs, value) { warn }
finish(jobs);`; `finish` :318-356 sets `uploaded=true`, `dirty=false`, `note_held`, `ahead=DONE`, subtracts BYTES, counts, runs every
`then` callback (slot flips). `copy` :265-288: errors before `ExecuteCommandLists` (allocator/list Reset, Close, cast) and after
(Signal, blocking SetEventOnCompletion) both fell to `finish`; no fence re-read after the wait, no sentinel check. `finish` removed by
host-copy serial (`retain serial`), so a Done of one job settled any job of that copy. Reachable with `VICTORY_UPLOAD_AHEAD=1` (rig).

**Fix (commit 1):**
- `copy()` returns `Ran::{Landed, NotSent(e), Uncertain(why)}`; everything that can fail before the submit is in one closure ahead of
  `ExecuteCommandLists`; after it, `sent(waited, GetCompletedValue(), value)` (pure): Landed only if the signal+wait returned Ok AND
  completed >= value AND completed != all ones (`host::fence_device_removed`).
- `work()`: Landed -> `finish`; NotSent -> `undo` + one warn (jobs, count since start); Uncertain -> `crate::host::fail` (the run ends,
  as on every host GPU failure; the worker's allocator/list are never reset under a copy that may still run, and no list upload races it).
- `undo`: the copy's `ahead` PENDING -> **LISTED** (not NONE as the review wrote: with NONE the next pass would take it ahead again,
  and a failure that stays would repeat each frame with the slot grey; LISTED = the ordinary list path, which uploads it because the
  staging stays `uploaded=false`), BYTES back, counted in STATS[6], callbacks dropped (`Then::Dropped`), and the slots that waited made
  due again through the new `descriptor::host::due_again(start)` (inserts into the existing next-frame set that `texture_slots_short`
  drains, without counting a short fill). A callback added after the undo (a slot that found the job just before) is dropped and makes
  the slots due again too. Without the due-again the slot would stay on the neutral texture that `show_later` put there.
- Settle once, per job: `Job.settled` + membership by `Arc::ptr_eq` in `ON_THEIR_WAY` (`to_settle`); `finish`/`undo` act only on jobs
  that are still the listed one and not settled; removal by pointer, not serial (`off_their_way`). `ahead` moves by CAS from PENDING
  only. A stale Done settles nothing.
- Unchanged: the info line's text, the order "callbacks, then off the list, then flip_now" (drain still sees every flip).

**Tests (module, `texture::ahead`), each with its must-fail case:**
- `a_failed_ahead_copy_is_not_reported_as_done_and_the_list_uploads_it`: a job with the test fault (fails before the submit) ->
  no callback (also none added late), `!there`, staging not uploaded, `ahead==LISTED`, BYTES back, not taken ahead again, a stale
  Done + a second undo change nothing; then `upload_from` on a host list and level 0 read back equals the detiled title bytes.
  Must fail before: `finish` ran on the error (callback, `there`, `uploaded`), and the list path then skipped the upload.
- `a_stale_done_does_not_settle_a_newer_job`: an undone job, a newer job of the same host copy in its place; the stale Done leaves
  the newer listed, PENDING, callback not run, BYTES counting it; the newer's own Done settles it; a second Done settles nothing.
  Must fail before: `finish` retained by serial (took the newer off), set DONE and uploaded.
- `a_removed_device_or_short_fence_is_not_a_landed_copy`: `sent()` for (Ok, 5>=5), (Ok, all ones), (Ok, 4<5), (Err); and a real
  fence set to all ones from the CPU answers `SetEventOnCompletion` with Ok at once: the rule before took it as landed (asserted),
  the new one does not.
- The two existing tests take the module's test lock (the globals are shared).

**Three outcomes (conductor notice 22:29, Zeo's reply Q3 as a checklist, CLAIM):** confirmed -> `finish`; failed before submit ->
`undo` (ownership back to the list path); sent with uncertain completion -> `host::fail` (terminal, resources never reused). The 1 s
list wait timeout: `listed()` now returns whether the list may record (`listed_by`, counted STATS[7]); with `VICTORY_AHEAD_CONFIRM=1`
the list records none (`texture.rs` `upload_from`, right after the `listed` call). The 2 s `drain()` timeout (bake, draw.rs:3322)
authorizes no upload by itself: it only stops waiting for flips; unchanged.
- Test `a_list_that_waited_in_vain_records_no_upload_when_confirming`: a job on its way that never lands; `listed_by(confirm=true,
  100 ms)` = false, `(confirm=false)` = true, both counted; given back -> true. Must fail before: `listed` gave no answer and the list
  recorded its upload. (The `upload_from` half runs only when the test process has `VICTORY_AHEAD_CONFIRM=1`; not run here.)
- Zeo's other cases against ours: matching vs unrelated fence (ours: each worker's own fence, value checked: `sent()` test); failed
  submission (test 1); late callback (test 1, added after the undo: dropped + due again); descriptor replaced (the flip's record-key
  check, `descriptor/host.rs` flip, unchanged: CODE, not tested here); partial coverage (A4 point 2, staging validation: NOT built).

## 2. M6 class: the fetches of what shaders wrote (`crates\victory-gpu\src\host.rs`)

**Defect: CONFIRMED** at integration 4adce7609: relay fetch, copy queue :11195-11198 and direct queue :11212-11215
(`SetEventOnCompletion(sent, event)?; WaitForSingleObject(event, INFINITE);` result ignored, fence never re-read); and a THIRD
site of the same class the review did not name: `card_back` (the submitting thread's fetch) :11629-11631, same sequence, then
reads the fetched bytes.

**Overlap with TWIN-EXACT-2:** 51f3df6e5 added `wait_fence_value` / `wait_fence` (host.rs after `fence_device_removed`) and used it
at the relay sites, settle and the synchronous submit; d0b5cc166 put the two relay sites back ("left to UPLOAD-FENCE-FIX-1") and kept
the helper. **I did not write a second helper:** commit 2 carries TWIN-EXACT-2's helper hunk **byte for byte at the same place**
(host.rs 4546-4580 of the new file), so the two branches merge clean there (identical change on both sides), and uses it at:
- relay fetch, copy queue (now ~host.rs:11229-11233), direct queue (~11247-11251): `if wait_fence(&fence, sent, event).is_err() { fail(..) }`;
- `card_back` (~11665-11671): same, `fail` names "submitting thread".
`wait_fence` semantics (theirs, checked): completion only when `GetCompletedValue() >= target` and not all ones, read again after every
wait; a failed arming / wait waits again (1 ms sleep), never counts as done; all ones -> Err -> `fail`. This is stricter than the brief's
"WAIT_OBJECT_0 AND value AND sentinel" (the wait result is never trusted, only the value).
Not touched: settle (:12251) and submit_inner (:13451): TWIN-EXACT-2's hunks; heap_twin.rs.
**Merge lines for MAX:** host.rs hunks of this branch: @@4546 (helper, identical to twin's), @@~3361 (new test module
`fetch_wait_tests`, before `mod card_passes;`), @@11192, @@11209 (relay; twin's net change there is zero), @@11626 (card_back; twin
does not touch it). Expected: no conflict with max/twin-exact2 at d0b5cc166 (GUESS until the train merges both).

**Test:** `host::fetch_wait_tests::a_fetch_wait_rejects_the_removal_value` (real D3D12 fence): at 7 -> `wait_fence(.., 5)` = Ok(0);
set to all ones -> the old sequence (arm + wait) returns "landed" (asserted: the must-fail half), `wait_fence` returns Err.

### Every SetEventOnCompletion / WaitForSingleObject in victory-gpu (production code; tests and benches listed last)

| site (4adce7609) | what | after the wait | class | status |
|---|---|---|---|---|
| host.rs:11195/11198 relay fetch, copy queue | CPU reads fetched bytes | unchecked | M6 | **fixed** (wait_fence) |
| host.rs:11212/11215 relay fetch, direct queue | same | unchecked | M6 | **fixed** |
| host.rs:11629/11631 `card_back` | same, submitting thread | unchecked | M6 | **fixed** |
| texture/ahead.rs:285 ahead worker | GPU copy, then state | unchecked | A4 | **fixed** (commit 1, `sent()`) |
| host.rs:12251-12256 `settle` | lands flights | unchecked (arming error warned and landed) | M6 | TWIN-EXACT-2 51f3df6e5 (not mine) |
| host.rs:13451-13460 `submit_inner` sync submit | copy-backs, hand-back | checked only with alias mapping | M6 | TWIN-EXACT-2 51f3df6e5 (not mine) |
| host.rs:7393-7397 `late_helper` | wait for target | sentinel checked before; loop re-reads | - | checked |
| host.rs:7738-7745 `relay_worker` | landing | loop re-reads fence, sentinel -> fail | - | checked |
| host.rs:458 `mapped` | mapping fence | GetCompletedValue < value guard; unchecked wait | sync only, no CPU read of card bytes | unchecked, not fixed (no readback; `host/mapping_fence.rs` is the checked path) |
| host/mapping_fence.rs:71/102 | mapping | WAIT_OBJECT_0 checked, Err out | - | checked |
| host.rs:1298 card clock watch | timing | unchecked | timing only | not fixed |
| host.rs:1555 VRAM ballast | start-up touch | unchecked | no read | not fixed |
| descriptor/host.rs:721 `neutral()` | one-time texture upload | null-event wait, unchecked | GPU-side use only | not fixed (U_Lim on effect: device loss ends the run elsewhere) |
| host/awake.rs:190-202 | keep-awake loop | GetDeviceRemovedReason checked | - | checked enough |
| host/card_steps/learn.rs:956 | card's turn for put-off fills | unchecked by design (comment: "a removed device reads every value as reached") | writes title bytes, no card readback | not fixed (noted) |
| host/send.rs:529, :600 prompt canary | readback | WAIT_OBJECT_0 checked (10 s), value / sentinel not | diagnostic (`VICTORY_L0_PROMPT_CANARY`) | not fixed (the review called it the model; it checks the wait only) |
| host/upcheck.rs:503 | diagnostic check | unchecked | diagnostic | not fixed |
| inplace.rs:1102, tileproof.rs:254/1720, tiles.rs:928 | proofs / tiles | WAIT_OBJECT_0 checked | - | checked |
| indirect.rs:1690 `submit_and_wait` | indirect bench gear | unchecked | test/bench gear | not fixed |
| replay/gpu.rs:88 | replay | GetDeviceRemovedReason after | - | checked |
| shadow/arch1_lease.rs:222 | lease wait (bounded loop) | loop re-reads | - | checked |
| tests/benches: cardzones.rs:1773, fence.rs:274-292, host/stamps.rs:178, host.rs:8294, 9020, 20523, host/cnffix.rs:124/402, modmenu/frame/warp.rs:161, indirect.rs:2998/3157/3317/5080, indirect/bench.rs:437, pipeline/samplers.rs:2151/2262, native_*.rs, v_selected_tap.rs, host/send.rs:1695 | tests | - | - | not touched |

## 3. Not built (by the brief)
R1, R6, occlusion queries, the staging validation (A4 point 2, `refresh` reporting a short read), `VICTORY_FETCH_CHECK` (MAX's switch for a run).

## Lines MAX reads in a run (VICTORY_UPLOAD_AHEAD=1)
- `uploads ahead did not run: the lists upload them` (warn, with `jobs=` and `since_start=`): a batch given back. Expected 0 (MEASURED
  incidence 0 in the 12 newest runs, review). Nonzero: those textures appear one pass later, filled.
- `host GPU failure: uploads ahead (VICTORY_UPLOAD_AHEAD=1): ... after the copy was sent; its completion is not known` /
  `device removed while fetching what shaders wrote (...)`: run-ending; before, these went on silently.
- The info line "textures uploaded ahead of the lists ..." is unchanged; its counts now include only confirmed copies.

## Not verified
- No game run (agents never launch). The due-again path for a given-back job (slot -> next pass -> list upload -> list flip) is
  exercised only up to `due_again`'s insert and the list upload of the texture in the module test; the slot's own re-show in a pass is
  CODE-read, not tested (U_Lim).
- The Uncertain branch ends the process (`host::fail`), so it is tested through the pure `sent()` only, not in the worker.
- Must-fail checks: test 1 run against the old behaviour (NotSent -> `finish`, file restored after): FAILED at ahead.rs:612 "a failed
  copy runs no callback" (MEASURED, 22:37, exit 101). The other must-fail halves are asserted inside the tests (old rule modelled), not
  run against old code.

## Results
Commits: 87e94e4f1 (A4 + `VICTORY_AHEAD_CONFIRM`), b51c66e63 (fetch waits, CHANGES, CREDITS), on max/upload-fence from 4adce7609.
`cargo test -p victory-gpu --lib -- texture::ahead fetch_wait_tests` through tools\lock (22:41): **7 passed, 0 failed** (the 2
existing ahead tests + 5 new). Module tests only; no check.py (the train's).
