# L0-PROMPT-1: the direct L0 copies sent at once, in a list of their own (VICTORY_L0_PROMPT)

Date 2026-12-02. Worktree `build-substrate-wire`, branch `max/substrate-wire`,
base f3ba29f09, one commit dad541dc5. The worktree's uncommitted work-68
GPU_RO_LEAVES delta (host.rs +5/-2, shadow.rs +491) was not touched and is not
in the commit; `git diff HEAD` after the commit is that delta only.

Switch: `VICTORY_L0_PROMPT` (default off, and it needs `VICTORY_LOW_L0_DMA`).
Diagnostic: `VICTORY_L0_PROMPT_CANARY` (default off).

## Sources

- Read: ZEROCOPY-S2-CAPTURE-1.md, S2-CAPTURE-REFUTE-A.md, ZEROCOPY-EPOCH-1.md,
  docs/contracts/zero-copy.md (PB-18), host/send.rs, host.rs (card_record,
  card_take, send_published, queue Signal, submissions/STARTED/FINISHED),
  shadow.rs (L0Dma, card_l0_dma, card_l0_dma_allows, l0_dma_let_go).
- graphify-code/notes and the kit graph: NOT used. The change is host-side
  copy scheduling in three files whose call sites I read directly (grep and
  Read); no console guarantee is being interpreted, so the kit had no bearing.
- Exa: NOT CONNECTED in this session.
- No kit text anywhere.

## Mechanism (what the code does now)

At `Own::record` (the sync prelude's recording, `host/send.rs`), with the
switch on:

1. `Own::prompt_runs` walks the copies whose `l0_runs` are non-empty and whose
   heap is still there (`Shadow::card_l0_dma`). Each run becomes a
   `PromptRun` (dest card buffer, dest offset, heap resource, source offset
   from `l0_source_offset(bias, off, a)`, length).
2. `send::prompt_submit` takes a free slot from a small ring (4) of
   `D3D12_COMMAND_LIST_TYPE_DIRECT` allocator/list pairs, records the
   `CopyBufferRegion` calls, closes, executes the list on the host's direct
   queue (`Host::queue`), then signals the slot's own fence (one
   `ID3D12Fence` for all slots, a monotonic value). A slot is reused only
   after its fence value has completed; if no slot is free the runs go to
   the deferred list instead (fail-open to the old path, counted).
3. `Own::record` then records the prelude as before, but each prompted copy's
   direct runs are left out: `deferred_l0(runs, took)` returns an empty slice
   for it. The barrier logic is untouched (`copied_any` still includes
   `l0_runs`), so the destination is still transitioned to COPY_DEST and back
   by the prelude, and the draw lists read it as before.

One list per submission, sent inside `record`, hence before the prelude list
and the submission's draw lists are executed (the prompt list is submitted
first, so the queue runs it first among this submission's work).

## Epoch rationale (as designed, not proven)

The direct copy reads live title memory. If it executes after the title's
next ring write, the bytes are a later epoch (PB-18). Sending it at once,
ahead of the submission's lists, is meant to bound the copy's latency to the
small run (~3.5 MB/frame), not to the frame. This is a latency bound on the
L0 copy only.

Honest note on the tree: the L0 copies were ALREADY recorded into the sync
prelude, which is executed immediately at `card_record` (not with the frame's
draw lists). So before this change they were already submitted at record
time, ahead of the draw lists; what is new is a separate list (a little
earlier in submission order), a fence of their own that the lifetime code can
wait on, the counters, the canary, and the guarantee that the deferred list
does not copy them twice. The queue still orders them behind older GPU work,
and nothing orders them against the title's CPU stores (S2-CAPTURE-REFUTE-A
P0-1). That refute stands; this build makes the mechanism measurable, it does
not answer the refute.

## Lifetime

`l0_dma_let_go` now waits, after `L0_IN_LAYOUT` reaches 0 (every laid-out
submission recorded, hence every prompt list submitted) and before it samples
the flights, for the prompt fence to reach the newest value signalled at that
point (`host::l0_prompt_value` / `l0_prompt_completed`, a 5 s bound shared
with the existing waits). The wait is guarded by `l0_prompt()`, so with the
switch off the path is unchanged. The existing submission wait stays too: the
prompt list is signalled on the same queue before the submission's own
Signal, so STARTED/FINISHED already covers it; the explicit fence wait makes
that a check rather than an assumption.

## Counters (VICTORY_L0_PROMPT=1, the L0 prompt line per frame)

- lists sent, runs, bytes;
- submit-to-fence-seen-complete ms (an upper bound: the value is read when a
  slot or the canary next looks), lists seen complete;
- submissions that fell back to the deferred list;
- canary runs compared and mismatches, when `VICTORY_L0_PROMPT_CANARY=1`.

The canary (diag only) samples each run's source bytes at record
(`Shadow::l0_prompt_sample`, the title address), then, after the prompt
fence, copies the destination back through the same slot's allocator and
compares with `prompt_matches`. It stalls the submitting thread, as labelled.

## Must-fail tests added

- `a_prompted_copy_keeps_no_run_in_the_deferred_list` (send.rs): off or not
  taken, the deferred list keeps every direct run; taken, none. Fails if a
  prompted copy is copied twice.
- `the_prompt_list_sends_at_once_and_its_fence_retires` (send.rs, WARP): one
  list is sent, its fence retires, and the slot is free only after that.
  Fails if the fence is never signalled or a slot is reused under a live
  list.
- `a_let_go_waits_for_the_prompt_fence_to_reach_its_target` (shadow.rs): the
  let-go's wait looks at the target and does not return before it. Fails if
  the wait ignores the target.
- `the_prompt_wait_times_out_and_returns_at_once_when_reached` (shadow.rs).
- `a_canary_mismatch_does_not_pass` (shadow.rs): a differing destination is
  a mismatch. Fails if the canary would pass it.
- `the_prompt_switch_is_off_unless_set` (shadow.rs).

## What is NOT changed

- Off: the deferred path is byte-identical (the prompt functions are not
  entered; `deferred_l0` returns the full run list; the let-go wait is
  guarded off).
- No queue is created (the host's direct queue is used); no title-visible
  memory or GPU state is changed on purpose.
- The canary's readback is not in the default path.
- The work-68 GPU_RO_LEAVES code and its tests are untouched and uncommitted.

## Residuals and what was not verified

- The build could not be compiled or tested in this session: a game
  (`victory.exe`) is up for the user's eye and only 0.6 GB of RAM was free,
  so `tools/lock` granted no build slot. `python -I tools/check.py
  build-substrate-wire --base 4030004c9 --wait 5` printed "the lock did not
  grant in time; nothing more was run" and every group is "NOT RUN (lock not
  granted)". Its printed WORKBOARD line says NO NEW FAILURES; that line is
  from a run that did not happen and must not be read as a pass.
- Compile risks accepted by inspection only: the D3D12 calls mirror the
  existing `make_prelude`, `make_relay_fetch` and readback patterns; the
  command list cast and the `Map`/`Unmap` pair follow the tree's own usages.
- Epoch correctness is not established: S2-CAPTURE-REFUTE-A's P0-1 (the title
  runs ahead; a queue priority orders GPU work, not title CPU stores) is
  unchanged. `VICTORY_L0_PROMPT_CANARY` is the measurement that would show
  it; it has never been run.
- The prompt canary holds the prompt mutex while it waits for its fences
  (diag only), so a let-go's `l0_prompt_completed` can block behind a canary
  for up to 10 s. Not in the default path.
- The prompt list's destination state is COPY_DEST, as the prelude assumes
  after its own copies; the canary restores COPY_DEST after its readback.
  This relies on the same (existing) state convention as the prelude.
- No perf claim: the change moves work and adds a submit and a fence; the
  measured question (does prompt narrow the reuse window) needs a run with
  the canary, which is the user's call.