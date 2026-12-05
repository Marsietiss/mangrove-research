# GUARD-HOT-REVIEW-2 (Sonnet, independent; no game, no cargo)

Subject: exp/guard-hot 984ab2cdc (on WIP ba1349f96 on 3bb330fd4), `git diff 4fce9302e 984ab2cdc`,
author's note GUARD-HOT-FIX-2.md. Compare mode `VICTORY_GUARD_HOT=cN`.
Labels: KIT / MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## Verdict: RUN WITH CHANGES (frame time only; NO correctness or picture verdict until P0-1 is fixed)

The exe can measure what compare mode costs and saves. P0-1 below does not change that cost
materially, since the fix adds work only when a block is taken, not at every asking. But compare
mode as built CAN lose a title write (a stale copy reaches the GPU) in a reachable sequence, so it
breaks the user's rule "faster, not more permissive" and WT-A19. The changes for this run are
settings and reading only (sec. 5). The code fix (P0-1 + test o) is owed before any second run,
any picture judgement, any canary run, or any default.

## Contract rows read
WT-A1 (writable title memory never faults): KEPT, and better than today. WT-A19 / CP-A25 (every CPU
write before the submit is in the journal before the work reads it): **BROKEN by P0-1**.
WT-A20 (kernel/DirectStorage writes into title pages): a compare does see these (bytes change): KEPT.
MEM-A10 / MEM-A11 (graphics protections and the protection a query reports): KEPT (a bypassed block
shows the title's writable protection).

## P0-1: a write is lost when the consumer reads later than the snapshot and the bytes go back (ABA between snapshot and take)

CODE. The author's argument (hot.rs:80-100, note sec. 1) assumes every consumer's copy equals the
snapshot. It does not. The snapshot is the bytes `detect` read at time tS (hot.rs:722). A consumer
reads title memory at its take, tc > tS, after `writes()` returns and after `drop(asking)`
(shadow.rs:8819-8829: `copy_stale` reads title memory then). A later compare checks memory against
S, not against what each consumer holds.

Sequence (one consumer is enough):
1. Asking #m of bypassed block B: `detect` reads B at tS (offset o = v0), and it is first sight or
   changed, so it is reported. S = that read, and the journal notes #m.
2. A title thread stores v1 at o. B is writable, so there is no fault and nothing observes it.
3. Consumer C takes B (journal #m > its last take) and reads title memory at tc: C's copy[o] = v1.
   It records its take as #m.
4. The title stores v0 at o again (a flag set and cleared, a refcount inc/dec, or the common
   "zero, then refill with the same values" rewrite of per-frame constants).
5. Asking #m+1: `detect` reads o = v0 == S[o], so B is the same, it is NOT reported, and the
   journal stays at #m.
6. C's take #m >= #m, so C does not take again. C holds v1, title memory holds v0, and the GPU work
   of this submission reads v1. **Lost write (v0).**

Healing: C is corrected at the next asking that sees any byte of B differ from S, or when B cools
(`COOL_FRAMES`=2 whole frames with no change, then reported once more). So the stale bytes reach the
GPU for up to about 3 frames (CODE). A wrong GPU input can also land in title memory through
unified_back's copy-back of results (GUESS, not traced).

Why it matters here in particular: compare mode's whole saving (`detect[same]`) comes from blocks the
title rewrites every frame with mostly the same bytes. That is exactly the population where a take
that overlaps a rewrite (step 3 mid-rewrite, step 4 the rewrite finishing with the old values) is
then hidden by "same". The default guard has no such window: it arms the block (read-only) before the
caller reads it, and any store after the arm faults.

A torn read (a store during the 64 KiB read, (1a) in the brief) is only a special case of this. A
store between the compare and the snapshot update is safe by itself: it differs next time unless it
is reverted, which is P0-1 again.

Smallest fix (I_Lim, cheap): make the consumer's copy, not the asking, the thing the snapshot must
match. After a consumer takes a bypassed block in compare mode (the shadow's `copy_stale` / `take`,
and the texture pass's take if it can hold such a block), compare the bytes it took with the current
snapshot (under SNAPS). If they differ, set a per-block FORCE bit (like BESIDE). `detect` then reports
the block whatever the compare finds, and clears the bit when it installs the new snapshot. This costs
one 64 KiB compare per take of a bypassed block (once per reported change and consumer), not per
asking. It converges once a take equals the snapshot. An alternative is to serve the take from the
snapshot buffer, which is exact but needs more plumbing.

Must-fail test (o), single-threaded, deterministic, fails today. It works at the watch level, because
`Shadow::update` does its asking and its read back to back, leaving no gap for a store:
`make_hot` (compare, B bypassed with a snapshot) → `let (now, w) = writes(B)` (B reported in `w`,
the consumer's asking) → store X at o (writable, no fault) → the "consumer" reads B from title memory
and records its take as `now` → store the old bytes back at o → `let (_, w2) = writes(B)` → assert
that B's note in `w2` is > `now` (the consumer must take again). Today B's note stays at `now`
(`detect` finds the bytes the same), so the assert fails. A shadow-level version needs a test-only
hook between `writes` and `copy_stale` in `update_free_legacy`.

## P1-1: `refusals = 0` has no observer witness (vacuous zero)

CODE. `Shadow::hot_refused` is reached only from `update_free_legacy` (shadow.rs:8829). The same
ub_left copy also asks at `merge_under_writes` (shadow.rs:8068), and other consumers ask in
texture.rs:1404/1434 and memory.rs:293/554. None of these refuses. The line counts refusals only
when a refusal happened. It does not count how often a ub_left / CARD_ONLY copy LOOKED (compare on
and holding non-title bytes) or MET a bypassed block. So `refusals=0 refused_now=0` reads as "the
hazard doesn't apply here", but it may only mean that no ub_left copy reached `update_free_legacy`
over a hot block. That is exactly the "safe to enable" zero the CONDUCTOR rule forbids.

Fix: two counters, `refuse_looked` (calls with compare on and ub_left or CARD_ONLY true) and
`refuse_met` (`BYPASSING.any` true in `refuse`), both printed. A zero is then read only with
`refuse_looked` > 0.

## P1-2: the refusal is reached at one site only; merges keep the compare

CODE. A ub_left copy with a flight pending over B refreshes that part by `merge_under_writes`
(update_free skips the busy ranges, shadow.rs:~8440). There, a same-value store is not reported and
not refused. It is refused and taken whole only at the copy's next `update_free_legacy` over B. So
title-wins is delayed by at least one refresh, and in that time the card keeps the shader's value.
(The merge path's own content compare against `before` already misses same-value stores on the
default path too, so part of this is pre-existing. The part that is new is the missing refusal.)
Smallest fix: call `hot_refused` (or `hot_refuse` on the busy range) at the end of
`merge_under_writes` as well, counted under P1-1's counters.

## P2

- P2-1 cost (GUESS from MEASURED inputs): one 64 KiB read + compare per bypassed block per asking,
  on the asking thread, under the range's `Asking` hold, so other askings of the range wait. The N=2
  run made ~6000 skips/frame on 988 hot blocks. At c8 (hot8 ~220) and ~6 askings a block that is
  ~1300 detects/frame ≈ 85 MB/frame read+compare ≈ 10-20 ms of asking-thread time. The author's
  estimate is 6-10 ms. UMA-POSITIVE-1 measured that the frame is bound by the submitting thread, so
  the saving (~230 faults ≈ 15 ms of TITLE-thread time) may land off the critical path while
  `detect_ms` lands on it. The run decides; read `detect_ms` against `card_record` / preparing.
- P2-2: in compare mode `blocks_written` / hot2/4/8 / `top_streak` mix fault observations with
  `D_CHANGED` (hot.rs:760-765). They are not like for like with the count run (=1). Compare
  `guard_cycles` and the frame line, not the hot counts.
- P2-3: `rechecks=0` is zero by construction in compare mode (hot.rs:946), so it means nothing.
  `detect[forced]` is non-zero only when a put beside the guard (copy-back) wrote bytes equal to the
  snapshot, so it is normally 0 and not an observer.
- P2-4: texture copies holding GPU bytes do not refuse (the author's sec. 8 U_Lim). It is NOT
  reachable through the tells in the rig config: `VICTORY_GUARD_TELLS_TEXTURES` is unset (default 0,
  watch.rs:3045). The texture pass's own askings (texture.rs:1434) remain, and are untested.
- P2-5: the tests run on one thread with no concurrent store. None covers sweep/refuse racing
  `detect` (by reading, those race only toward reporting more; see below).

## (2) Is reading title memory while the title writes it acceptable?

As a copy of a moving target, yes. Askings of one block are serialized by `Asking::hold`
(watch.rs:614, held across `guard` + `note_found`, watch.rs:1999-2050; `guard`'s only non-test caller
is `writes_with`:2012, confirmed by grep). So a later asking's read happens after the earlier one, and
any store not in S differs at the next compare. **Except** when the store is reverted before that
compare while a consumer read it in between: P0-1. So "a later asking always sees the newer bytes" is
true. "A later asking always reports what some consumer is missing" is false.

## (1) Other interleavings tried, not broken (CODE)

- Cool-down vs a store: the idle cool (`sweep`, hot.rs:863-873) clears the bit and drops the
  snapshot. The block was never armed, so it is not `clean` and not `PUBLISHED` (`publish` sets the bit
  only for clean or held blocks, watch.rs:3156). The next asking reports it (decide → Normal) and arms
  it. A store before the arm is reported then, and a store after it faults. If the cool races a
  `detect` in progress on another thread: `snapshot_take` gives None → reported, or the compare says
  same and `snapshot_put` discards (bit clear, hot.rs:688). Either way the next asking reports. No loss.
- Two consumers with different previous takes: per-consumer "since my take" is the journal's
  (`note_found` / `journal_now` return the per-page last note, and `copy_stale` gets `now`). A
  consumer whose asking finds "same" still takes on an older reporting note (test l). No loss beyond
  P0-1.
- Refusal path, first asking: `hot_refused` runs after `copy_stale` and takes the refused blocks
  whole at that same refresh. A same-value store before that refresh is covered. One before the
  bypass began faulted and was reported (the first bypassed asking is `D_FIRST`). A ub_left copy that
  turns ub_left after its last take refuses at its next legacy refresh. Not broken (but see P1-2).
- Remap / forget concurrent with `detect`: the bit is cleared and the snapshot dropped, `read_into`
  of a gone page → `D_UNREAD` → reported. A late `snapshot_put` is discarded. Correct.
- Lock order: guards → HOT → SNAPS (decide/excluded/guarded_again under g; set_bypassing →
  snapshot_drop). `detect` takes SNAPS then HOT, never nested. `forget` takes HOT before guards and
  lets go first. No inversion found.
- ARCH-2: `arch2::on()` = `VICTORY_ARCH2_PARTS=1` (default off, arch2.rs:37). With it on, `decide`
  returns Normal in compare mode, so `masks` stays parallel to `written`. Not set in the rig.
- `written.retain(... same.binary_search ...)`: `same` is built in `written` order, so it is sorted.

## (3) Reachability on my-settings-guardhot2.txt (lazy-3 + VICTORY_GUARD_HOT=c8)

The path runs, given that the N=2 run executed the same Skip path on the same config.
- `VICTORY_GUARD_HOT=c8` → `parse_switch` trims (so CRLF `\r` is safe) → (8, compare)
  (hot.rs:159-169, unit-tested). Default "0". Pre-read in `install` (watch.rs:8660).
- Askings reach `guard`: view memory is placeholder section views and the kernel refuses them, and
  with the bypass on `writes_with`'s `refused` (watch.rs:1972-1978) sends them to `guard`
  (watch.rs:2003-2012). The submission's `ask_ahead` asks the kernel only (`ask_run`, watch.rs:1879),
  so it never covers view memory and never short-cuts these askings.
- `decide` → Skip (watch.rs:5296-5321) needs: not PROTECTED, ARCH-2 off (default off, unset),
  `g.rearmable` (`rest()`), a hot run (8 frames of faults: the guard's PROTECTED path, which the count
  run measured, hot8 217-231). MEASURED reachable on this config: run 20261205-011226 (lazy-3,
  `=2`) logged arms_skipped ~6000/frame and hot_blocks_now 988. Compare mode only adds
  `hot_compared` → `detect` after `drop(g)` (watch.rs:5339-5355).
- Refusal: `update_free` → `update_free_legacy` with ARCH-2 off (shadow.rs:8547-8549).
  `ub_left` is set when a unified_back copy leaves a range on the card (shadow.rs:7202);
  VICTORY_UNIFIED_BACK=1, KEEP_STORES=0 are set. Whether a ub_left copy overlaps a hot block in
  this scene: NOT known (P1-1, no witness).
- Texture tells: `VICTORY_GUARD_TELLS_TEXTURES` unset, so they are off (no `hot_told` effect).
  Throttle probe (`throttle::probe::wrote`, fed by faults, loses hot-block writes): gated by its own
  `on()`. It is not set in the rig; its default was not traced (GUESS off).
- The line: `host.rs:16738` → `hot::line` under target `victory_gpu::watch`, and the rig's
  VICTORY_LOG has `victory_gpu::watch=info`.
- Positive control for this run (shipping config): **`detect[asked]` must equal `arms_skipped`
  × frames**. Every Skip in compare mode pushes exactly one `detect`. If asked < skipped, the
  observer is broken. `asked` = 0 with `bypassing_now` > 0 = NO OBSERVER.

## (4) Vacuous zeros in the 'guard hot' line

- `refusals` / `refused_now` / `refused_kept`: no observer witness. P1-1.
- `rechecks`: structurally 0 (P2-3). `detect[forced]`: normally 0 (P2-3).
- `detect[*]`: has a witness (`bypassing_now`, plus the asked == skipped identity above). `[0] ==
  [1]+[2]+[3]+[4]` is checked in test (k). OK.
- `hot_reported_MB/frame` = (changed+first+unread+forced)×64 KiB and `reports_saved_MB` =
  (same−forced)×64 KiB: consistent with what `detect` reports. They count reports, not bytes copied
  (each consumer copies a report again). Read the copies MB in 'preparing split' for the bytes.

## (5) Can tests k / l / m / n fail if the claim is false?

- (k): fails if the compare never reports (M1) or always reports (M2). Good. It cannot fail for
  P0-1: no consumer reads between the snapshot and a revert.
- (l): fails if the journal does not carry another consumer's report. Same blind spot.
- (m): has a positive control (a plain copy misses a same-value store) and fails without the
  refusal. Good. `ub_left` is set by a test helper (`left_on_the_card`), not by the unified_back path.
  Reachability in the real config is P1-1's question.
- (n): fails without the idle cool, and if the snapshot outlives the bypass. Good.
- All four run on one thread. No test has a concurrent store, a sweep/refuse/forget racing `detect`,
  or a refusal through `merge_under_writes`. So the claim "no write is lost" is tested only for
  stores that stay put. Test (o) (P0-1) is the missing must-fail.

## Changes for this run (no code)

1. Label it a FRAME-TIME run of compare mode. No picture, B1 or "no stale" verdict may be drawn
   from it (P0-1 open). Do not judge the picture.
2. Read: `detect[asked]` vs `arms_skipped` (positive control); `detect_ms` vs preparing /
   `card_record` (P2-1); `refusals`, noting that a zero is unwitnessed (P1-1); copies MB vs ~47.
3. The stop rules stay as in the note sec. 7.

## Before any next run or a default: P0-1 fix + test (o); P1-1 counters; P1-2 refusal in `merge_under_writes`.

## Sources
graphify-code: `guard` neighbours. The graph snapshot predates the diff, so the callers were
confirmed by grep in the worktree. Contracts: WT-A1/A19/A20, MEM-A10/A11. Kit: not opened (the
contract rows cite it, and the question is the internal journal discipline). Exa: not used (the
review needed no outside fact). Not done: no build, no cargo, no run (a game run was in progress).
