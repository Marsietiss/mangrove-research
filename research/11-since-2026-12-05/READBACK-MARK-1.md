# READBACK-MARK-1: texture read-back vs the title's signal (user leads 4-7, group B)

Opus 5.5, 12-06 17:55-18:1x. Branch `max/readback-mark` 914952449 (from integration 20db6b328), worktree `W\build-readback-mark`.
Sources used: code graph (`graphify explain ...texback.rs::land`: callers `read_backs_but` only); notes graph (`graphify-notes` query "texback dedupe ... fence signal": nothing judged on this hazard); WORKBOARD grep copy-back/texback/readback (only frame-line ms numbers, no verdict on ordering); contracts LD/GX/CP; kit page `[kit-ref:3f277511]` (the release write-back before the fence value, as LD-A2 states). Exa: not needed (the question is about our own code and the contract).

## How our read-back works (CODE)
- The snapshot is not taken at signal time. Each list that writes a copied-back texture kind records its own GPU copy at close, after its writes, into a fresh read-back buffer: `HostList::textures_back` host.rs ~14175 -> `texback::record` texback.rs:306. So the snapshot sits in GPU order inside the writer's list.
- All title queues run on one host queue (queue.rs:537 "the host picks engines itself"; host.rs:418/1718). Landing is in line order on one thread: sync path host.rs ~13404 (read-backs, then the list's bottom-of-pipe writes); relay `relay_land` host.rs ~11264 and `settle` ~12123 (`Late::Run` -> `read_backs_flight`, then `Late::Write` / `Late::Signal` in item order).
- `land_with` texback.rs:427 checks the ticket under the `TICKETS` lock and writes in the same hold; tickets are invalidated by `released(owner)`, `replaced(at)`, `remapped(range)` (resource.rs:3221/3253, watch.rs:9185/9209).
- Contract: LD-A2 (GUARANTEE: data written before a release that carries a write-back is visible when its value is seen) and LD duty A2/A3 (when the layer gives a fence/label value, every byte of the work before it is in title memory; never give a value before what it covers has landed). GX-A10: the title releases a resource only after a fence after its last GPU access was crossed. Raw-memory remap under GPU work: SILENT (GX-A31, CP-A15).

## The four hazards
(a) Signal advanced with a stale snapshot after an intervening writer: **NOT PRESENT**. The snapshot is the copy recorded at the end of the writer's own list. A later host writer to the same host texture is a later list on the same host queue: GPU-ordered after the copy, with its own read-back that lands later in line order. There is no separate snapshot-then-validate step whose watermark could go stale. Test cover: the existing `dropped_read_backs_leave_the_same_bytes_wherever_the_title_looks` (dedupe off = every one lands in order) and the new random model.
  Side note (not the lead's hazard, UNKNOWN whether the title does it): a non-whole landing reads title memory and writes the whole allocation range back (texback.rs:446 -> 483). A title CPU write to bytes of that allocation that the GPU does not write (another mip), made while the flight is in the air, would be overwritten. On the console those bytes are not touched by the GPU. U_Lim: not observed; `VICTORY_TEXBACK_SAME=1` narrows it to the differing bytes.
(b) Signal advanced past a failed preparation whose writer is still current: **EXISTS, two forms.**
  1. Preparation at close: `record` returns None while the ticket is valid (no host device, no read-back buffer from `read_back_buffer` host.rs:17560, overflow, no subresource on the host texture). The list runs without a copy and the title is told anyway, silently. Fix here: counted only (`preparation failed` on the frame line, warn once). Not fixed: a late copy at landing would need the snapshot-plus-watermark machinery of lead 4, because later in-flight lists may already have rewritten the host texture. I_Lim (cost); the trigger is an allocation failure, expected 0 per run; the counter shows whether that holds.
  2. With `texback_dedupe=1`: the earlier read-back is dropped for a later one that covers it (`dropped` texback.rs:593, plan `texback_plan` host.rs:9400). If the later one then does not land (Map fails, a subresource only it copies does not tile, or its ticket is invalidated after the plan), neither lands and the title is told. Sequence: L1 writes T (back B1), L2 writes T with one more mip (B2); the plan drops B1; B2's extra mip fails to tile -> `land_with` returns before writing -> fence set with B1's texels missing. Breaks LD duty A2. Fixed (below).
(c) A prepared batch used after its writer became active again: **EXISTS, only with `texback_dedupe=1`**: the plan reads `valid` (`Back::shape`) before landing; between plan and landing `released(R2)` can invalidate the cover's ticket without touching B1's (the ticket matches by owner; B1 may be a different resource object over the same range). The race through `released` is excluded for a conforming title by GX-A10 (it releases only after the fence we have not yet set), but `remapped` (GX-A31, SILENT) and the Map/tile failures above are not. Fixed by the same change: the plan no longer has to stay true.
(d) After a failed batch released its reservation: **EXISTS in the same form** (the cover fails at landing; the earlier one's drop was decided on the cover's success). Same fix.
Default config: `texback_dedupe` is a live switch, default 0, in no profile or settings file on the rig (grep of tools\ and play-coolfox\my-settings-*.txt: none). So (b2), (c), (d) are NOT REACHED in any shipping or measured arm so far; they block turning dedupe on.

## What is built (switch table)
| name | kind | values | default |
|---|---|---|---|
| `VICTORY_TEXBACK_MARK` | launch | 0/1 | 0 (old path, byte-identical: `land` only now returns a bool that the old path ignores) |
- With 1 and `texback_dedupe=1`, `land_marked` host.rs (after `land_buffer_back`) replaces `texback_plan` + `read_backs_but` in both places. It builds one step list per group (each list's texture read-backs, buffer read-backs, then with the sync path its bottom-of-pipe writes as a told point) and runs `texback::land_marked`: a read-back covered by a later one is held, not dropped. When the cover lands, it is let go (chains too); when it does not, the held one lands at once, before any told point. It is held only if no step in between touches its allocation (`marked_coverers`), so landing late gives the bytes of every step landing in order.
- With 1 alone: preparation failures are counted.
- Frame line, after the texture read-backs part: `mark: held H let go R landed late L (of them failed F) kept K failed in place X preparation failed P unaccounted U`. Per frame; `unaccounted` is the window total and must be 0 (held = let go + landed late). A nonzero value warns "texture read-backs held and neither let go nor landed (READBACK-MARK-1)".
- Positive control in the shipping config: with dedupe on, `held` fires whenever a flight writes a water texture twice (the case dedupe exists for); `let go` must equal it in a healthy run. `landed late` > 0 is the hazard actually happening. Before this change it was not observed at all (the old path has no counter: absence of observation, not of events).

## Tests (module only, through the lock: `cargo test -p victory-gpu --lib texback`: 13 passed, 0 failed, 18:02)
New, in texback.rs (byte model of a group of landings; `m_old` = the old dropped() plan):
- `mark_an_empty_group_runs_nothing` (lead 6, empty snapshot; groups with no texture read-back).
- `mark_a_covered_read_back_is_let_go_when_its_cover_lands` (nonempty snapshot; not across a told point).
- `mark_a_held_read_back_lands_before_the_title_is_told_when_its_cover_fails` (leads 5/7, current preparation failure; asserts the OLD plan loses the bytes: the case that fails without the fix; chains of 3).
- `mark_steps_in_between_hold_only_when_they_touch_other_memory` (lead 6, unrelated queues/allocations in between; an overlapping step keeps it; the old plan loses bytes there).
- `mark_random_groups_leave_the_bytes_of_every_step_landing` (4000 random groups incl. plan-time-invalid and failing covers: bytes at every told point equal every-step-landing, unaccounted 0; asserts holds > 100, late landings > 20 and the old plan wrong in > 20 groups).
- `texback_mark_starts_off`.

## The arm to run (not run; MAX's call)
Profile + `VICTORY_TEXBACK_DEDUPE=1 VICTORY_TEXBACK_MARK=1`, ocean in view (boats). Answer lines: the frame line's `dropped as overwritten` (> 0) and `mark: held .. let go .. landed late .. unaccounted 0`; any "held and neither let go nor landed" warn = bug; "could not be prepared (READBACK-MARK-1)" = (b1) real. Phase A of ABAB = MARK off with dedupe on is the old risk; better A = dedupe off.

## Not verified
- Nothing ran in the game; whether `landed late` is ever nonzero in GTA VI is unknown (U_Lim). The win is only that dedupe becomes safe to judge.
- (b1) is counted, not repaired (I_Lim, see above).
- Only the texback module tests ran (the lib built with host.rs changes); no check.py, per the brief.
