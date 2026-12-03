# NOOP-REVIEW-1: independent review of max/noop-flush (d527a11a8, de6e8af15 on 4d97b1b0d)

2026-12-01, Opus, not the author. Paper only: nothing built, run or edited. Line numbers are build-noop at de6e8af15.
Sources: the whole diff; host.rs `submit` / `run_deferred` / `Batch`, watch.rs journal, shadow.rs `nothing_new`, memory.rs, land.rs, host/place.rs, epochs.rs; graphify src-ondemand (`ask_once_end`, `owner_wrote`: callers; a snapshot of another commit, every line re-read in the tree); contracts CP-A2, CP-A25, LD-A1, MEM-A26. Kit and Exa not used: every question here is which of our own steps runs between two of our own steps, and the rule is already in CP.md.

## Verdict: FIX FIRST

## What the change really changes
Off: a refresh is queued at `Batch::add` and judged by the exact check at `flush` / `flush_one`, after the steps in between.
On: judged once at `add`. If "clean" nothing is queued, and **nothing looks at that copy again in this submission unless a later step adds it again**. `noop_expire` (host.rs 14374) drops the entry that would swallow a later add; it does not put the refresh back. The header of the design ("verdicts of a moment that is past ... the entries go") protects only a second add, and a second add is the exception: a list records a (copy, address, length) once until it writes title memory (`defer_refresh`, host.rs 12762, `refreshed.insert`).
So the question is only: can something this submission needs arrive between an add and the flush, with no second add? Yes.

## P0-1: the arenas of memory by address: a Host step writes them after the told-clean add
Contract: CP-A25 (bytes the title wrote before the submit call must be in the bytes that submission reads). Not free here: the title's bytes are older than the submit call; it is our own step that moves them late.

Sequence, one list, front pass off (or the arena's entry gone, see "Where it is live"):
1. `memory::ready` for dispatch 1: `defer_host(land a1)`, `bring_up` -> records `Step::Refresh(arena, whole)`.
2. `memory::ready` for dispatch 2, another packed address: `defer_host(land a2)` (memory.rs 1052), `bring_up` -> **no step**: `defer_refresh` has this key already, and `defer_host`, unlike `defer`, does not call `deferred.title_written`.
3. Submit. Steps: Host(land a1); Refresh(arena); Host(land a2).
   - `Step::Host` does not flush and does not end the asking (host.rs 13366-13391).
   - Refresh(arena): arenas are `own`ed, so `nothing_new` is true whenever land a1 wrote nothing (same header lately: `land` returns) -> told clean, not queued.
   - land a2 -> `take` copies the title's bytes into the arena, `owner_wrote` notes them, `shadow.resend(...)` marks the range to go up whole; `place` / `hold` / `fill` write the **directory** the same way (also owned, also a Refresh told clean).
4. Off: the queued refresh sees the note at the last flush and copies. On: nothing queued. `card_before` then sends the resend range **from the copy's older CPU side** over what the card holds, and the directory on the card lacks the new page (memory.rs header: a page not there = a lost access).
5. Not healed by the next submission for a packed structure: `land` returns early on the same header within AGAIN frames, so the builder does not come to it again; the late bytes go up after the builder ran.

Where it is live: `Use::Builds` = the structure builder (launcher argument `rt`), **or any program that stores through raw addresses** (draw.rs 2454, `stores_by_address`; whether a non-rt run has such a program was not looked up). With `VICTORY_JOIN_PARTS=8` (Play-mangrove.cmd 146) the front pass puts the arenas into `ahead` as front entries first, so the early check is not reached for them until a Copy over memory shown twice (`title_written_at` -> `has_alias` -> `title_written`) or a wide clear empties `ahead`. With JOIN_PARTS unset or 1 and no REFRESH_FRONT it is live at once. The held experiment (no `rt`, front on) probably never meets it: a clean picture there proves nothing.

Smallest fix (either):
- a. Owned memory is never told clean early: `nothing_new_with` returns `Some(false)` where `owned(first, last)` (or `Shadow::changes_only`); V2's owned snapshot then has no purpose and goes out. About 5 lines. Closes this sequence only.
- b. Better, closes the class: keep (Arc copy, from, to) of everything told clean since the last flush; at the head of `flush` (before its `refreshes.is_empty()` return), in `flush_one` (that copy's) and through both in `title_written*`, if `clean_token() != token` push them back into `refreshes` for the exact check. `title_written_at` / `_keyed` must count them as pending refreshes when they look for an overlap.
Test that must fail without it: add (clean) -> `owner_wrote` on the arena -> `flush`, **no second add** -> copy equals memory. The same with `landed_beside`, and with `ask_once_end` + title store in place of `owner_wrote`.

Beside it, not this branch: by reading, the base has the same hole with the front pass on (arena refreshed in front, later adds swallowed by the front entry, then land). Worth its own look before the next `rt` verdict; unproven.

## P1
**P1-1 Landings between add and flush, general.** A flight lands on the landing thread while steps are walked: `landed_beside` notes pages of copy S that was told clean; no second add. Off copies the landed bytes at the flush; on sends S with the older bytes (LD-A1, reader half). Whether this submission *needs* them is decided before the batch: `VICTORY_REFRESH_FROM_WRITERS=1` (launcher) or REFRESH_WAITS_WRITERS=1 wait or copy on the card; with neither (exe default) the base already races, and the switch widens the window from "flush" to "add" (the length of the step walk). Lasts one submission: the skip stamps nothing, so the next asking's check sees the note. Fix = P0-1 b. Without b: state in the switch text that it is only for REFRESH_FROM_WRITERS / WAITS_WRITERS, and refuse otherwise.

**P1-2 The tests cannot see P0-1 or P1-1.** Every danger test calls `batch.add` a second time after the change (gap, snapshot dies, landing, same value, pending, owned, remap). No test has change -> flush without a second add. None sets `front = true`, which is the shipped configuration. They also ran "apart", so the CHECK line on the board (unified_back, keep_left, shadow, menu, lock) does not contain one of them.

**P1-3 The A/B cannot answer.** (a) With JOIN_PARTS=8 the front pass has told and copied nearly every span before the first add (its own `retain_changed` / chunks are untouched by the switch), so `add` returns at `ahead` and the early check is left with what copies made due again. Expect "spans asked" small and no gain; upstream's figures (28-32 ms of refreshes, ~92 % no-op spans) are for a batch that goes through `add`. (b) No counter tells a saving from a lost refresh. See "From a run".

## P2
- **The token does not see every landing.** `CleanToken` claims "a landing's too". A landing through the title's address (`watch::landing` -> `writing`: opens the guard, clears the PUBLISHED bit) takes no number, and so does a guard fault by the title. A clean entry outlives it and swallows a second add which off would refresh (bit gone -> asked). Async only, race in base too; LAND_ANYTIME on makes it rare. Fix: `published` looked at again when an entry swallows an add, or correct the comment.
- **Front entries become droppable.** `noop_insert` (14476) takes `cur` from `self.ahead` whoever made it, joins or replaces it, and lists it in `noop.clean`; the next note drops the *whole* front (or `refresh_ahead`) entry. No wrong bytes found (the re-add refreshes around pending writes), but more refreshes than off. Fix: if `ahead[key]` exists and is not in `noop.clean`, leave it alone and insert nothing.
- **Entries live very short.** `ASKED` goes up with every `wrote` (one per Step::Copy, ~14,000 a frame by our own comment), every `journal_now` (textures, trackers, heap rounds, other threads) and every update of a flush. One number ends all entries of the batch, so each distinct range is judged again (pending lock + copied lock + scan) where off judged one merged span per copy per flush. `flush_one` pays twice when not clean.
- Remap test checks only the drop counter, not bytes. Plants 1 and 5 also force `still`, so the generation re-read after the verdict and the second `is_kept` have no failing test.
- `a_store_of_the_same_value_after_a_card_write...` has no card write, no landing and no kernel asking: it notes by hand with `wrote`. The counter-reset class is untested (by reading it is safe, below).
- CHANGES/board say "byte-identical off": picture yes; the code is not (SHAPE_GEN add and KEPT_NOW store at every asking, 14 swaps per frame line, a bigger Batch). Cost nil.

## Asked, and could not break
- **Title store between asking and skip, or skip and send.** Write-watched memory: the standing asking answers at add and at flush alike, so nothing changes. Guarded memory: off sees a store up to the flush, on up to the add; both are after the submit call (`ask_once` is inside `Host::submit`, before the batch): free under CP-A25. Exception is the existing ASSUMES row (GX-A17: a list wait met by a CPU store while the list is held whole), widened by milliseconds. Not lost for the next submission: the skip stamps no `taken`.
- **Landing, then a title same-value store before the submit** (counter reset): the kernel's bit or the guard makes the asking note the page under a number above every `taken`; `epochs_holds` is false. `Shadow::landed` stamps only if no write was pending noting, and the branch does not touch it.
- **Compare, snapshot, send, readback of the copy** (`take_snapshots`, `card_before`, `Placed::prepare`, picked views): all after the flush or reading title memory; a truly clean copy gives the same bytes. Only P0-1's resend reads stale CPU bytes.
- **Our own copies into title memory** (Step::Copy, Placed free, Step::Run): refreshes over `dst` were already equal to title memory when told clean, `title_written_at` / `title_wrote` / keyed forget `ahead` over dst (or all, with aliases), `wrote` notes after the bytes and needs `kept`, which the verdict requires. Run: `title_written`, then `ask_once_end` -> `is_kept` false, early check off for the rest.
- **Asks ending mid submission.** In this tree `ask_once_end` mid batch is only after Step::Run. `ask_also` / `ask_uncovered` / `settle_stale` / `from_writers_checked` are before the first add. `VICTORY_REPLAN_ASK` (build-replan `reask_after_again`) is inside `from_writers_checked`, also before: safe to merge.
- **SHAPE_GEN / KEPT_NOW ordering, wrap, read outside the lock.** Bumped while the writer holds the journal, re-read after the verdict; a verdict between a writer's change and its bump is ordered before the change. `epochs_follow` bumps before it moves the notes, so a scan across the move is thrown away. u64, no wrap. own/disown bump under their lock.
- **Notes lost by ring overflow.** There is no ring: map or table, largest number kept, never freed.
- **Number below token, note not in yet.** Writers count in on the leaf before they take the number; the scan gives up (`GiveUp` -> not clean).
- **Pending shader writes, `card_ahead`, memo, lazy copies.** `nothing_new_with` is look for look `nothing_new`; planned-ahead mode 2 skips in base on the same condition. GpuWrite goes through `flush_one`; non-front removes the entry.
- **Two threads.** The only Batch is a local of `submit`, under the submission lock. The fan-out threads never see `noop`.
- **Texture and index paths.** Textures use `Staging::refresh`, not `nothing_new`; nothing outside Batch calls it.
- **Pointer reuse of keys.** The submission's lists hold the copies while the batch lives, as for `ahead` before.
- **Off path / live flips.** Off: one relaxed load and one `is_empty` per add, one load per flush_one. Flipping either switch or written_epochs mid batch is safe (entries dropped at the next add; V2's list is checked by generation each time).

## From a run: less work, or skipped refreshes?
At matched draws, per frame, off against on:
- must not move: copies actually done (`REFRESH_SPLIT[3]`), MB they copied (`PREPARING[1]`), MB to go up, `FLUSHES[1] - FLUSHES[2]`. If these fall, refreshes are being lost, not checks.
- may fall: `FLUSHES[1]`, `FLUSHES[2]` (those told no longer arrive), telling time (`REFRESH_SPLIT[7]`), `split_refreshes_ms`. Only this is the honest gain. `split_refreshes_ms` falling alone proves nothing, and the check's own time now sits in the steps stage, not in the refreshes split: judge by `preparing_ms`.
- needed before any picture verdict: **"told clean at add, not clean at the flush"**: keep the told-clean list in the diagnostics build, run the exact `nothing_new` on each at the flush, count and print address / owned / landed-lately. 0 expected over owned memory. Positive control: the P0-1 test must raise it.

## Not checked
Upstream's diff of #4774 / #4532 against ours; `Placed` beside a front entry in depth; whether a non-rt run has a program that stores by address; lazy landing faults inside a step (VICTORY_LAZY_LAND=1) beyond reading that the note is made when the bytes are left; whether the 11 tests pass (not run); timing.
