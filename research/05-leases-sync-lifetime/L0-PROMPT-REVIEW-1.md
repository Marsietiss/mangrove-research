# L0-PROMPT-REVIEW-1: independent review of VICTORY_L0_PROMPT (dad541dc5)

Date 2026-12-02. Reviewer not the author. Documents only: no build, no cargo, no game, no commit,
no push, no subagent.

Scope: `git diff f3ba29f09..dad541dc5` in `build-substrate-wire`: `host.rs` +34, `host/send.rs`
+475, `shadow.rs` +177. The worktree's UNCOMMITTED work-68 `GPU_RO_LEAVES` delta (host.rs +5/-2,
shadow.rs +491) was not read for this review and is excluded below. All line numbers are the
committed tree (`git show dad541dc5:<path>`), not the worktree.

Sources, in the order the standing rules ask:
- graphify-code (docs/graph/src-current, 21246 nodes, snapshot c651a290e, older than this tree):
  used to confirm `card_record` is the only path that records and submits the sync prelude, and to
  list its callers; every cited line was then read in dad541dc5, because the snapshot is older.
- graphify-kit: queried and no bearing. This change schedules host-side D3D12 copies on the host's
  own direct queue; it interprets no console guarantee. The rules that matter here (CP-A2, read
  moment at execution; CP-A25, a title write after the submit call is the title's race) are our
  contract notes in `docs/contracts`, already cited by S2-CAPTURE-REFUTE-A. No kit text is quoted.
- graphify-notes: not used; the four named notes were read in full (L0-PROMPT-1.md,
  S2-CAPTURE-REFUTE-A.md, ZEROCOPY-EPOCH-1.md, docs/contracts/zero-copy.md PB-18).
- Exa: NOT CONNECTED in this session. No web fact was needed for a code and contract read.
Labels: CODE (read in dad541dc5), MEASURED (our notes and runs, quoted), KIT (our contract notes,
own words), GUESS (not known).

## VERDICT: RUN WITH CHANGES, DIAGNOSTIC ONLY

The build is not a fix and must not be run or judged as one. Its own note says the honest thing:
the L0 copies were already executed at `card_record` in the sync prelude, so prompt-L0 cannot move
the source read relative to the title's ring writes by more than a sub-millisecond slice of one
list. PB-18/PB-23 is unchanged (P0-1). Its only new value is the canary, and the canary as built
can produce a zero that proves nothing (P1-2) and cannot see the fallback frames, which are the
late reads (P1-1). The changes below are the minimum before a canary diagnostic run; without them,
DO NOT RUN (the run would buy no decision and could report a clean canary over a broken frame).

Before any launch: compile and `tools/check.py` must actually pass. This commit has never been
compiled (board 10:2x and 10:5x; the printed "NO NEW FAILURES" line came from a run the lock never
granted, and the author says so). Compile risk by inspection only: the D3D12 calls mirror existing
ones, the imports resolve through `use super::*` (host.rs:8-19), `crate::inplace::{Rig, tests::warp}`
are `pub(crate)` (inplace.rs:805, 1670), and the let-chains follow the tree's existing style.

## P0

### P0-1. It does not change the source-read timing in any way that matters. PB-23 is untouched.

CODE: `card_record` records the sync prelude and executes it at once, on the same call
(host.rs:9845, and the overlap path at 9937-9941). The direct L0 copies were already recorded into
that list (send.rs:930-938), so before this change the copy was submitted at record time, ahead of
the submission's draw lists. The prompt list is submitted inside `Own::record` (send.rs:908-915),
which is a few microseconds earlier than the prelude list, and the prelude no longer records those
copies. That is the whole timing delta.

CODE: the prompt list is one `ExecuteCommandLists` on the same direct queue, behind every older
submission. Nothing on our side orders it against the title's CPU stores: the same argument as
S2-CAPTURE-REFUTE-A P0-1 (a queue orders GPU work, not another process's stores). Its execution
time is bounded by the GPU backlog, not by the small copy.

The real interval: record to execute is the direct queue's backlog. MEASURED context: about 23 fps
(a 43 ms frame) with 22-25 ms CPU prep, so the GPU is roughly a frame behind and the copy executes
about a frame after record. The title's hot ring slot rewrite interval is about a frame or less:
the road quilt is the MEASURED symptom, and the count run 085042 (3.5 to 3.9 MB/frame in one
27 MiB ring) gives an average reuse of about 7 frames, with hot slots inside the window. So the
interval that decides PB-18 is still about one frame against about one frame, and the copy still
lands after the rewrite for hot slots. The delta the prompt buys is the prelude GPU work that used
to precede the copy in its list (upcheck dispatches when on, the staging copies of other dirty
shadows, earlier direct copies), a sub-millisecond class at about 128 runs (GUESS on the figure).

Consequence: the sentence in L0-PROMPT-1.md "is meant to bound the copy's latency to the small run
(~3.5 MB/frame), not to the frame" overstates. The submit point bounds submission latency; the
execution is bounded by the backlog. Do not run this as an epoch fix; do not quote it as narrowing
the window beyond the sub-millisecond list ordering.

## P1

### P1-1. A fallback reintroduces the deferred (late) read and the canary never sees it.

Concrete sequence: the GPU is more than four submissions behind (a hitch, a shader compile, the
canary's own stall) so `free_slot` returns None (send.rs:334-360), `prompt_send` returns false
before recording anything, and `record` puts `vec![false; copies.len()]` in `took` (send.rs:908-917).
Every direct run of that submission stays in the deferred prelude, which is the old late path. The
canary is called only at the end of a successful `prompt_send` (send.rs:410-413), so those runs are
never compared, although `prompt_runs` had already sampled them (send.rs:1019-1030). The frame line
prints a FALLBACK count (host.rs:7561-7573), but it counts submissions, not runs or bytes, and the
canary line reports a mismatch rate over the prompted subset only. A run with many fallbacks (that
is, exactly under load, when the window is most likely shut) can print "canary N compared, 0 not
the record-time bytes" while most of the L0 bytes went the late way.

Smallest fix: count fallback runs and bytes (not submissions) in the prompt stats and print them;
report the canary as "compared X of Y direct runs", so a covered fraction below 1 is visible. A
fallback that is not covered must read as "unmeasured", never as "clean".

### P1-2. The canary biases its own measurement: a zero proves nothing.

CODE: the canary waits for the prompt fence and then for a readback list, with the submitting
thread stalled inside `record` (send.rs:419-533), before the prelude and the submission's draw
lists are submitted. The GPU therefore goes idle waiting for our next submission during each canary
frame, which makes every copy execute sooner after record, that is, biases the window toward open
and the mismatch rate toward zero. A non-zero mismatch count is still a useful existence proof; a
zero is not evidence that the window is closed. This is the CONDUCTOR question "would the test pass
if the claim were false?" answered badly: it can.

Second, smaller: the sample is taken in `prompt_runs` before the copy is submitted (send.rs:1019),
which is the right reference for the record epoch (better than S2-CAPTURE's sample-after-submit),
but it is a live CPU read and can be torn by a title store landing during it; a torn sample that
happens to equal the later bytes is a false pass. Sampled, not sound; label it that way.

Smallest fix: state in the note and the frame line that a zero is not a pass, and keep the canary
out of any perf or correctness verdict. Do not claim the canary licenses production L0.

### P1-3. The signal-failure path double-copies and can overwrite the prompt copy with a later epoch.

CODE: `prompt_send` executes the list, then sets the slot's value, then signals (send.rs:395-410). If
`queue.Signal` fails after the list was executed, it returns false, and `record` records the same
runs again into the deferred list (send.rs:908-917). That second copy executes later and can read a
later epoch, overwriting the prompt copy's bytes with newer ones: PB-18 reintroduced by our own
second copy, with the canary not run on that path. It is an error path (device removed or a bad
queue), so P1 rather than P0.

Smallest fix: distinguish "not sent" from "sent but unsignalable". Set a `sent` flag after the
`ExecuteCommandLists`; on a signal failure return "taken" (do not re-copy), count the fence failure,
and let the existing submission fence cover the list, which it does because the queue is in order
and the submission's own `Signal` is later on the same queue.

### P1-4. The WARP test's slot-reuse must-fail cannot fail.

CODE: `the_prompt_list_sends_at_once_and_its_fence_retires` (send.rs:1240-1293) waits for the
prompt fence to complete and then calls `free_slot`, asserting a slot is free. A `free_slot` that
ignored the fence and handed out any slot would pass this test, because the test has already waited.
So the claimed must-fail ("MUST FAIL if ... a slot is handed out under a list still on the card")
is not exercised. The other half (the fence is signalled) is tested.

Smallest fix: after `prompt_send`, call `free_slot` immediately and assert it returns a slot that is
not the live one (or None when all four are live), then wait and assert the live one is free; or
submit a long list so the fence cannot have completed. Keep the existing fence assertion as the
positive control.

## P2

- P2-1, the note is wrong on the state convention. L0-PROMPT-1.md says "the destination is still
  transitioned to COPY_DEST and back by the prelude". CODE: the prelude does not transition into
  COPY_DEST; it assumes it. `own.record` records the copies first and then records `first` barriers
  `dest -> write` (send.rs:949-961), and the "back" goes to `NON_PIXEL_SHADER_RESOURCE`, not to
  dest, and only when the copy is hashed. The prompt copy inherits exactly the same entry-state
  assumption the prelude already made (same preceding list, same buffer), so this is not a new
  hazard, but the note must say "assumes", or the next implementer will believe the prelude
  establishes the state. The prompt list itself records no barrier, as the old copy site did not.
- P2-2, off path: semantically identical (all four call sites guarded by `l0_prompt()`;
  `deferred_l0` returns the full list), but `prompt_runs` allocates `vec![false; copies.len()]` and
  one `OnceLock` lookup per record even when off (send.rs:1005-1011). Not byte-identical in
  allocations; harmless, but it is not "nothing".
- P2-3, canary holds `PROMPT` across two waits of up to 10 s (send.rs:419-533). `l0_dma_let_go`'s
  `l0_prompt_completed` blocks behind it while the caller holds the runtime's mapping lock
  (shadow.rs:1765-1772), so the diagnostic can blow the 5 s let-go budget and make the title's
  mapping call fail. Diag only, but it is a second, cross-thread stall the note does not name.
- P2-4, canary timeout leaves the slot free under a live list. After the readback list is executed
  and signalled as `done`, a failing `SetEventOnCompletion`/`WaitForSingleObject` returns without
  setting `slot.value = done` (send.rs:500-533), so the next `free_slot` sees the older, completed
  value and may reset that allocator under the readback list. Only reachable on a 10 s GPU hang;
  fix by setting the slot's value before waiting, or by using a slot of the canary's own.
- P2-5, `PROMPT` is a process-global tied to the first device (send.rs:283). If the host recreates
  its device in one process (a device-lost path), a later prompt submit reuses stale objects. Not
  visible in this line; flag only.
- P2-6, the `US` counter includes a submit whose `Signal` failed (the slot's `began` was set before
  the check), so "lists seen complete" can overcount. Counter only.

## The seven questions, answered

1. Timing: no material change; cosmetic for the epoch. The L0 copies already executed at
   `card_record` in the sync prelude (host.rs:9845). The new list is submitted microseconds earlier
   and executes before the prelude's earlier commands only; both wait on the same queue backlog. PB-23
   unchanged. (P0-1)
2. Fallback: yes, it silently reintroduces the late read for that submission, and the canary cannot
   see it because it runs only on a successful prompt send. Counted as submissions, not runs or
   bytes. (P1-1)
3. `deferred_l0`: on the success path, no double copy and no missed copy. `prompt_runs` takes a copy
   only when it has a heap, `prompt_send` records all runs or none, and `took` is all-false whenever
   the send failed before recording. The one double-copy path is the signal failure after execution
   (P1-3). A missed copy needs `prompt_submit` to return true without recording a run; the code
   cannot do that.
4. Let-go ordering: correct. The prompt list is submitted inside `Own::record` (send.rs:908-915) and
   `L0_IN_LAYOUT` is released at the end of the same call (send.rs:996-998), so any let-go that
   samples `l0_prompt_value()` after `L0_IN_LAYOUT` reaches 0 has seen every prompt list that named
   the heap, and no new layout can start after the mark (`card_l0_dma()` returns None while the slot
   is taken). No deadlock: the let-go holds the runtime mapping lock and takes `PROMPT`; no path
   takes the mapping lock while holding `PROMPT` (the canary holds `PROMPT` and waits on the GPU
   only). The only cross-thread stall is the canary (P2-3). A timeout (5 s shared budget) skips the
   flight wait and retires the heaps, which is safe because `retire` keeps them until the
   submission fence, and the prompt list is earlier on the same in-order queue.
5. Canary: the reference shape is right (destination against a sample taken at record, before the
   submit), so it is a reference for the record epoch, unlike a sample after the submit. It is
   sampled, not sound (torn samples can false-pass), it stalls, it is switch-gated off by default,
   and nothing but the label keeps it out of a perf run. Its biggest defect is that the stall
   starves the GPU and biases the window open, so a zero is not evidence (P1-2). It also misses
   fallback runs (P1-1).
6. Off path: semantically identical. All entries guarded (`l0_prompt()` in `record`, `prompt_runs`,
   the let-go, the frame line); `deferred_l0(runs, false)` returns the full slice; the prompt list,
   fence and canary are never created. One allocation per record remains (P2-2).
7. Must-fails: the six tests exercise real helpers, but the WARP test's slot-reuse claim cannot fail
   as written (P1-4), and there is no test for the fallback path, the canary's plumbing (fence wait,
   readback, state restore, the grow), or a card-level record-rewrite-execute case for this canary.
   The canary's only test is the pure comparison. The tests have never been run on this commit.

## What I could not break

- The lifetime argument: the prompt list is submitted before the layout hold is released, and the
  let-go samples the fence value after the hold, so the heap cannot be taken under a prompt copy
  that named it. The timeout path falls back to `retire`, which keeps the objects until the
  submission fence, and the prompt list is earlier on the same in-order queue.
- The copy placement: `l0_source_offset(bias, off, a)` and destination offset `a` are the same
  values the deferred site used (send.rs:1018-1027 vs 930-938), so a prompted copy places bytes
  exactly where the old one did.
- No double copy on the success path, and no missed copy.
- The fallback when no slot is free records nothing, so the runs go the deferred way exactly once.
- The ordering of the prompt copy before the prelude's pair pass and barriers, on one in-order queue.
- The off path (semantics).
- Nothing here depends on a kit rule; the kit could not have decided it.

## What I did not check

- No compile, no test, no run. The compile risks above are inspection only.
- The uncommitted work-68 delta (out of scope by the brief).
- The card behaviour of a separate DIRECT list copying from the placed heap: CARD-CANARY-1 used one
  DIRECT list and got byte-exact PASS; a separate list is still DIRECT, so the result should carry,
  but it is not measured (GUESS).
- The per-slot rewrite interval, the title's lead, and the in-game fallback rate: not measured.
- Whether the debug layer would flag the buffer-state assumption; no debug-layer run was made.
- The pre-existing defects this path inherits and does not fix: PB-23, and the lost title writes
  with `UNIFIED_BACK=0` (RING-PUTBACK-1, board 08:5x).

## Smallest fix, in one line

Keep it off; make the counters say "runs compared of runs taken, runs and bytes fallen back", fix
the signal-failure double copy and the WARP test, and correct the note to "the prelude assumes
COPY_DEST"; then one canary diagnostic run after compile and check.py, no perf claim, and a zero
mismatch read as "not evidence", never as a pass.