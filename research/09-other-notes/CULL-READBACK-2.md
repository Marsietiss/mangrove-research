# CULL-READBACK-2: the probe can now answer the tree question (sampling and flag repaired)

Branch `codex/cull-readback`, worktree `build-codex-cull-readback`, commit **e7cd08abc** on 3c2b7d1be
(the joined freeze-batch + sweep-first + repaired cull-readback source; touched on the user's explicit OK).
Exe built from that commit: `rel045-dev2-check/cull-readback-fixed/play-coolfox/victory.exe`,
**sha256 195b49086bcb476345d402d9ef8583d51f0b431cfbcad867901ffecbca82547c** (`--version` passed; run by the user/MAX, not by this agent).
Labels: KIT / CODE / MEASURED / EXA / GUESS. No game run was made by this agent.

## Why (MEASURED, run 202452)
1701 `cull readback` lines, no ghost/lost/changed record, all 62 FLAGs "instance total under 60 % of both
neighbours ... N copies missed, total partial". Cause, from the run's own lines: a frame has 33 to 18,288
indirect executions; every copy past the 48th of a frame was refused with `frame cap of copies` (the only
miss reason in the run: 1,626 lines). The first 48 copies of a frame are taken in recording order by
whatever pipelines record first; a tree or seabed draw recorded later was never copied, and the grand-total
comparison then flagged the sampling gap. CULL-READBACK-REVIEW-1 P1 predicted exactly this.

## What changed (CODE; all inside the `VICTORY_CULL_READBACK` on-path)
1. **Targeted sampling** (`cullreadback.rs`: constants 79-90, `claim` 457, `record` 1120).
   A call is *targeted* when it has a title count buffer (`has_count`, the GPU-driven draw form) or its
   arguments lie where a counted cull wrote through a view of at most 16 MiB (`fed`, the tree/grass/prop
   cull output), or it is itself a counted dispatch. A targeted call is copied whatever its pipeline's
   share (16 a pipeline a frame instead of 3), and the frame's cap and bytes keep a reservation free for
   them (24 calls / 96 KiB of the 64 calls / 256 KiB), so a pass recorded late in the frame is not crowded
   out. Ordinary calls keep 3 a pipeline and may use only the unreserved part. The set is deterministic
   (every targeted call, in recording order), not a first-3 draw from whatever arrived first.
2. **The flag** (`settle` 692, `late_flags` 761). The grand-total rule is gone. Per frame and pipeline the
   book keeps seen / copied / read; a pipeline is *complete* only when as many copies were read back as
   executions were seen. The neighbours rule compares **per pipeline** and only over three frames in which
   that pipeline was complete in all three. A targeted pipeline that was complete in both neighbours and
   had no execution at all in the middle frame is flagged as well (the whole-pass vanish shape). A frame
   holding a sample is never compared; a pipeline that ran but was not read is present and incomplete, so
   it is not mistaken for a pass that did not run.
3. **The line** (`describe` 893): per pipeline `; all N executions read (complete)` or `; R of S executions
   read (partial, not compared across frames)`; ALL pipelines adds `{targets} targeted seen, {copied} of
   them copied`. Completeness is in the line signature, so a frame that becomes (in)complete prints a line.
4. Untouched on purpose: the stable-ID recording (`Ident`, travels with the list when a submission
   detaches it) and the fence stamp on all three submit paths including the publish/`SUBMIT_SPLIT` path
   (`host.rs` 11807, 11864, 11939); `sent`/`reset` are per-recording.

## Switch table
| switch | values | default | live/launch | effect |
|---|---|---|---|---|
| `VICTORY_CULL_READBACK` | 0/1/2 | 0 | launch (`my-settings.txt`) | 0 = off: one cached flag read per indirect execution and in `cull_note`; no list command, thread or buffer (byte-identical old path). 1 and 2 = on (the same; level 2 was a widening that is now subsumed by targeting). |

## Tests (must-fail shown, not asserted)
`python -I tools/check.py build-codex-cull-readback --base 3c2b7d1be` ->
**`cullrb 27/0; NO NEW FAILURES; log check-logs\20261201-223116-build-codex-cull-readback.log`**

New tests in `cullreadback::tests` (19 in the module, all pass):
- `a_partial_frame_is_not_flagged_for_a_total_drop` — the run's shape: pipeline B is 5 executions of which
  3 fit its share, its sample drops, nothing is wrong. **Must fail** with the old rule: verified by
  temporarily making every pipeline "complete" — output: `FLAG ... title frame 62: bbbbbbbb: instances 3
  under 60 % of both neighbours (60 before, 60 after)` and the test failed.
- `a_targeted_call_is_copied_past_the_shares` — the 4th call of an ordinary pipeline is refused, the same
  pipeline's count-buffer call is copied, ordinary calls stop at the reservation, a targeted call last in
  the frame still fits. **Must fail** without the target share: verified by temporarily giving targets the
  ordinary share — `panicked ... a count buffer is targeted`.
- `a_complete_pipeline_under_60_percent_is_flagged_by_name` — one complete pipeline drops to a fifth while
  two others hold the grand total at 73 % (the old rule would not flag it); the flag names it.
- `a_pipeline_that_ran_but_was_not_read_is_not_flagged_as_absent` — the probe's own gap (the frame's room
  full before the call) is not a pass that drew nothing.
- `a_pipeline_that_drew_nothing_in_a_frame_is_flagged` — present and complete in both neighbours, absent in
  the middle one; grand total at 70 % so the old rule would miss it.
- Existing tests kept and updated (share, overflow/abandon, fence, stale slot, planted zero, lost record).

## Exe and how to read the next run
Built `cargo build --locked --release -p victory -j 8` through `tools/lock.py --kind build` (1m13s, exit 0),
copied to the run folder above. The settings file there already sets `VICTORY_CULL_READBACK=1`,
`VICTORY_CULL_COUNT=1`, `VICTORY_SUBMIT_SPLIT=0`, `SECTION_MB=2`, `SWEEP_FIRST=2`.
Read: `N targeted seen, M of them copied` per frame (if M is 0, the targeted set is empty in this config and
that is the next thing to fix); per pipeline `all N executions read (complete)`; FLAG lines naming a
pipeline (drop or absence); `CLAMP DIFFERS FROM SOURCE`, `ZERO RECORDS`. Match the user's flicker time to
the clock and the recording as before. Do not read frame time from this run.

## Contract map (kit 10.0.26100.9661; own words)
| rule | what it says | this change | status |
|---|---|---|---|
| GX-A12 | a fence is 64-bit; a wait ends when completed >= wanted; all ones after removal | reads only after the signalled value is reached; unchanged | kept |
| GX-A20 | no page limit on lists or submissions in flight; only frame bounds | the ring counts a full slot, a full frame and a late fence; it never stalls a submission; unchanged | kept |
| GX-A17 | a list-side 32-bit wait is satisfied when memory compares true | nothing here is a list-side wait | SILENT |
| barrier/argument state of our own clamp batches | the kit says nothing about a host clamp's scratch buffer or a host-side readback ring | our scratch is transitioned INDIRECT_ARGUMENT -> COPY_SOURCE -> INDIRECT_ARGUMENT around our own copy; the state is not a console guarantee but an internal convention of our own clamp batches | SILENT (counted, not a licence; no title-visible resource is transitioned) |
| the title's count buffer | not read (state untracked; a transition would be a guess at a title-visible resource) | count-buffer calls are targeted and their clamped records are copied; the count itself is not, so a count of 0 is not visible here | SILENT (unchanged limitation) |
Where ours is stricter than the contract: a refused read is printed, never guessed; the ring never blocks.

## Not checked / risks (say plainly)
- No game run: whether the tree/seabed passes actually carry a count buffer or lie inside a counted cull's
  narrow view is still a GUESS. The run now answers it with `targeted seen/copied` and the per-pipeline
  markers; if the targeted set turns out empty or does not include the tree pass, the next step is to widen
  `fed` (the cull's views are often wider than 16 MiB — 22 "wide writes not attributed" a frame in 202452)
  or to attribute by dispatch name.
- More copies a frame (48 -> up to 64, 64 KiB -> 256 KiB ring): more of the peek's drain, which
  CULL-READBACK-REVIEW-1 P1-2 says may mask the vanish (a vanish seen is real; none proves nothing). The
  printed `us` per frame measures the CPU side only; frame time is not to be judged from this run.
- The absence rule can fire on a pass that legitimately did not run; it is restricted to pipelines whose
  calls were targeted in both neighbours, and the line prints the neighbours' totals for the reader.
- `fed` matches title address ranges, not dispatch names; a counted cull's view wider than 16 MiB still
  feeds nothing (counted as `wide writes not attributed`).

## Sources used
- Code graph (`graphify-code`, `docs/graph/src-current`): `execute_indirect`, `bound_with`, `record` — the
  call chain; line numbers checked in the worktree.
- Kit graph (`graphify-kit`): ExecuteIndirect / barrier pages — no rule on a host clamp's scratch state or a
  host readback ring (hence SILENT above).
- Notes graph (`graphify-notes`): query for the count buffer / tree pass / sampling — nothing on which pass
  carries a count buffer (same answer as CULL-READBACK-REVIEW-1 gave from the code).
- Exa: not used (no D3D12 fact was missing; this change adds no API use).