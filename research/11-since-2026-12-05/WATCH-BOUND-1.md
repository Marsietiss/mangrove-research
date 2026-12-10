# WATCH-BOUND-1: heap-twin host syncs made for our own writes ask only the pages we wrote

Branch `max/watch-bound` (from integration 4b581d43d), worktree W\build-watch-bound. Switch `VICTORY_WATCH_BOUND` (launch; `0` default = today's path, `1`, `check`). Not run in the game (the user was playing; agents never launch).

## What was built (CODE)
- The target (MEASURED, user session 20261207-010951, 12-06 23:12 lines): `VICTORY_TWIN_AHEAD=1`, host syncs made 11.1 a frame, of which "steps of ours that wrote (next sync made)" 6.7-9.1. Each such sync is a whole-heap asking of the twin's used chunks (heap 185 MB). Census 20261206-234319: the twin's whole-heap askings are 25 a frame, 3.90 ms of kernel time, avg 156 us. On the submitting thread: 14.9 a frame, entry wall 3.09 ms.
- `crates/victory-gpu/src/twinbound.rs` (new): the switch, the range book of our own steps, the admission with reasons, the joining (`asks`: cut to 64 KiB pages, sorted, merged when touching or within 1 MiB, giving one kernel asking per joined run = S1 b), the check observer and the per-frame line.
- `heap_twin.rs`: `sync()`. With the switch on, a host sync that was not left out goes to `sync_bound_or_whole`. It is BOUNDED only when it would have been left out as covered (a complete ahead sync began after this submission's stamp) had our own steps not written, and every one of those steps told its range. Otherwise it is WHOLE, as today, counted by reason. `sync_bounded` syncs only the used chunks the asks touch. Each touched run is held and its whole journal list is copied as `sync_run` does, but the kernel is asked only over the joined ranges (S1 a). Ranges are recorded by `ours_at` (placed copies), `wrote_through`, and new `ours_run` (run steps).
- `watch.rs`: `writes_now_bounded` / `bounded_with`, which are `writes_with(guarded=false, standing=false)` with the kernel asking cut to the asks: same owned / known-view handling, the same `Asking::hold` over the whole piece, and the same `note_found` / `journal_now`. `written_find_only` is the observer's find-only asking (flags 0, no reset).
- `list.rs` / `host.rs`: the only run step (`copy_memory`'s deferred copy) tells `dst, len` through a thread-local (`twinbound::run_told`). Without this the bounded path would have refused every run step as "unknown range". O3 landings still call `ours()` (unknown, so whole). They were 0.0 in the session.

## Why it keeps the same answers (CP-A25 kept, WT-A19 kept)
- Title writes before the stamp: the covering ahead sync reset and copied them. This is the condition today's left-out sync already relies on (CP-A25, as FA-TWIN-SYNC-2 keeps it). Our writes: asked now over their told ranges.
- A page the bounded asking does not cover keeps its kernel bit, because nothing reset it (WT-A19: a resetting asking forgets only what it reports, and every report is noted). The next asking that covers it, whether the ahead thread, a whole sync, or any other consumer's resetting asking, notes it under a higher number than the bounded sync's `now`. The twin's next sync of that chunk (`since` = that `now`) then copies it.
- Who else can ask or write between the steps: the piece is held (`Asking::hold`) from before the first kernel asking until the journal answer, so no other asking of any page in it interleaves. Other consumers (shadow refreshes, `writes()`, the ahead thread on `t.after`) ask before or after that hold, and their resets are noted in the journal, which the bounded sync copies from for the whole piece. Title writes during or after the asking set the bit again and are copied at a later sync, as today. With the switch off nothing changes, because every new call returns after one `OnceLock` load.
- Title-visible behaviour: unchanged, so the kit is not needed. What reaches the card for a submission is a superset of what today's left-out (covered) sync gives it: the covered pre-stamp writes plus our told writes.

## Larger lever (S1 "say so")
The guard VirtualQuery / VirtualProtect calls in prot.rs (~540 a frame per the brief) are not on this path (the twin's asking is `guarded=false`), so they do not fit this switch. NOT MEASURED in this task; their own census is the next step (I_Lim: a different task, not attempted here).

## The arm for the conductor
One launch, live ABAB is not possible: launch-time switch. Series X + RT, base config (`VICTORY_TWIN_AHEAD=1`, `VICTORY_TWIN_JOIN=1`), freecam pose, arms `VICTORY_WATCH_BOUND=1` vs the ledgered number, then one short `check` run.
- Judge with `write-watch bound per frame (VICTORY_WATCH_BOUND=On ...)`: `host syncs not left out N = bounded B + whole: <reasons> + unaccounted 0`; expected bounded ≈ 6.7-9.1 a frame, whole ≈ 2-4 (made for the title's writes); `wall on the submitting thread: bounded X ms against whole host syncs ...`.
- The twin line: `write-watch askings` drops, and the frame line's `preparing: copies` should drop.
- Expected (GUESS from census avg 156-207 us per whole asking × ~7 a frame): 1.0-1.5 ms a frame off the submitting thread. Not more: the ahead thread's ~6 ms is off-thread and unchanged.
- `check`: `MISSED 0.00 (must be 0)` and `planted > 0, caught > 0`. If `NOT EXERCISED` appears, the observer saw nothing, which is not a pass.

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | blocked | Built (bounded + joined, `sync_bounded`, `asks`); unit tests below. NOT RUN in the game: the ms gain is unmeasured. Blocker: the user is playing, and agents never launch (I_Lim). |
| S2 | blocked | `check` mode: find-only observer before each bounded asking, deferred pages judged by later whole syncs (MISSED must be 0), planted page every 16th bounded sync in the default build (not cfg(test)). Tests: observer must-fail, `a_bounded_sync_copies_ours_and_leaves_the_rest_for_the_next_sync`. NOT RUN in the game. |
| S3 | blocked | Line `write-watch bound per frame` (candidates = bounded + whole by 6 reasons + unaccounted, askings joined, MB asked, submitting-thread ms bounded vs whole, observer). Switch declared with `launch_var!` (switches test). NOT RUN in the game. |

Sources: code graph not used for the edits, which were resumed from the previous session's reads, and grep was used to confirm call sites (`heap_twin::ours` callers: host.rs 12300 O3, 15737 run). Notes: WRITE-WATCH-1 (WATCH_SHARE failed because it admitted 3.6 of ~890 askings; this design targets the twin's 25 whole-heap askings only), the user session's twin line, the census in the brief. Exa: not used, because the cost model comes from our own measurements in the brief (bounded 6.5 us vs region-wide 586 us is external, unverified).

Tests (tools\lock, 01:51, `cargo test -p victory-gpu --lib -- twinbound heap_twin::tests::a_bounded_sync heap_twin::tests::a_sync_brings heap_twin::tests::a_write_between switches`): 34 passed, 1 failed. The failure is `switches::tests::every_victory_variable_read_is_declared`, a KNOWN failure in tools/check-groups.json. It names 9 other variables (CARD_STEPS_*, TWIN_RANGES_RULE, TWIN_HYBRID_MAP, ...) that come from the integration base. `VICTORY_WATCH_BOUND` is not among them (declared). All 4 twinbound tests pass, and so do the new `a_bounded_sync_copies_ours_and_leaves_the_rest_for_the_next_sync` and the existing twin sync tests.
