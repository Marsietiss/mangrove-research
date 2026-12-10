# ONE-OWNER-TEX-1: row P6, textures the title fills / places refreshed at title events (Opus 5.5, 2026-12-07 ~23:4x, no game)

Branch `max/one-owner-tex` (worktree `W\build-one-owner-tex`, from integration 4e48d3aad). Switch `VICTORY_TEX_EVENTS` = `0` (default) | `count` | `1`, LIVE (`tex_events`); `VICTORY_TEX_EVENTS_VERIFY` = `8` (default) | 4 | 16 | 32, LIVE (`tex_events_verify`). Labels: MEASURED / CODE / GUESS.
Sources: graphify-code (watch.rs guards/ask nodes, texture refresh), graphify-notes (WRITE-WATCH-1, TEXTURE-WAIT-1, texevents.rs node), PIECES-ONE-OWNER-1-TABLE P6, STALE-TEX-1, LEAD-OUTSIDE-1/2 + STRETCH-REVIEW-2 (no texture row beyond the frame line), Larp donor `W\ref\larp-scout-20261207\crates\larp-gpu\src\texevents.rs:1-14` (+ `:15-90` the event list) and `texheap.rs` (191 lines; read, not ported: it is Larp's texture heap allocator, not bookkeeping). Exa: not used (the question is our code and Larp's, both local). Kit: graphify-kit not asked; contracts CP.md/TX.md as STALE-TEX-1 cites them.

## What it removes (CODE)
The per-submission texture refresh (`Staging::refresh_timed`, `crates/victory-gpu/src/texture.rs:1568`) asked, for every texture a list samples, the write watch (`texture.rs:1622` `watch::writes(.., false)`) or the guards (`texture.rs:1655` `watch::writes(.., true)`, which re-arms protection under the guards' lock), then took the mapping lock (`:1728`, `:1747` `reading_range`) and hashed / detiled what may have changed (`:1811`). MEASURED run 225452 (profile-larpmem1, every Larp mechanism on): `texture refreshes per frame, all threads: 4.8 / 7.4 / 5.6 ms, of them 1.9 / 4.8 / 2.5 ms asking the write watch and the guards` (victory.log 17858 / 17917 / 17997), 500 texture steps and 17.8 MB textures a frame.
With `1`: a gate at the top (`texture.rs:1597`, `crate::texevents::gate`) passes a texture over with NO asking, NO mapping lock and NO read when none of its 64 KiB blocks (nor the other addresses its pages are shown at) saw an event since its last read. The old path is moved unchanged into `Staging::refresh_old` (`texture.rs:1611`); with `0` the gate returns `None` after one load and `refresh_old` runs exactly as before (default = old path).

## Events (all are sites our layer already had; one line each, one load with the switch off)
| kind | site |
|---|---|
| title store at a guard (fault, before the store goes through) | `watch.rs:10039` (beside `heap_events::fault_saw`) |
| opening for writing | `watch.rs:3634` `opened_for_writing` |
| our writes, before / after landing | `watch.rs:8245` `writing`, `watch.rs:8300` `written` |
| kernel writes for the title, before / after | `watch.rs:8829` `kernel_writing`, `watch.rs:8315` `kernel_wrote` |
| told writes (DirectStorage pages, finished reads) | `watch.rs:8985` `title_memory_written` |
| our buffer copies at submission | `watch.rs:2257` `wrote` |
| maps / unmaps / frees | `watch.rs:9502` `remap_invalidate` (a free with no length: its first block, counted) |
| placed view (re)written (Larp's 0x230 event) | `descriptor/host.rs:3825` `note_buffer_with` |
| late write found by the stale scan | `stale_scan.rs:415` |
Generation slots: 65,536 AtomicU64 by block number modulo (4 GiB before two blocks share one; sharing only adds events), tag = generation<<4 | kind; an event over >4096 blocks (256 MiB) moves every texture. Lock-free, no allocation (the fault handler calls it).

## Correctness: writes no event tells (CODE + tests)
- A texture takes the old path for its first 64 frames under events (`young`) and on its verify turn (`(frame + start>>16) % 8 == 0`, the same turn as the old guarded path's every-eighth-frame hash). If that pass finds a write (the old path detiled) with no event since the texture's last read, it is a **write outside events**: counted, and that texture **falls back to the old path for good** (`fell back`). So such a write shows at most one verify period (8 frames) late, once per texture; a texture written that way while young never leaves the old path.
- Deferred reads (remap under way, page not there, `texture.rs` the three `last.asked = 0` sites) keep the texture owed (`looked at again`) with its generation unchanged; partly mapped textures stay on the old path (`partly mapped`); bakes (`exact`) always old path; switching 0 -> on voids every texture's state (arm epoch).
- `count`: the old path runs at every refresh; what `1` would have taken off is counted, and of it what the old path found written (`would have been missed`) -- the evidence before `1`.
- VICTORY_STALE_SCAN (canonical): untouched. It serves textures picked by index (filled once, `alone`), which return before the gate; its finds are also events here. It stays necessary (different population).
- Contract: CP-A25 KEPT with `0` and `count`; with `1` KEPT for every write an event tells, WEAKENED for writes no event tells to a bounded latency (one verify period, once per texture), counted -- a design rule of ours weaker than the contract, needs the user's sign-off before `1` becomes default. LD-A1 unchanged. TX: SILENT (no rule on when the host re-reads texture memory).

## The admission line (target `victory_gpu::texevents`, every frame line, after `texture refreshes per frame`)
`texture events (VICTORY_TEX_EVENTS=1, verify every 8 frames) per frame: texture refreshes N = taken off the asking path A (X MB not read; asks and reads not made; est. Y ms on all threads at Z ms a quiet old-path refresh) + would be taken off (count) W + still on it by reason: first look, bake, fell back, looked at again, partly mapped, young, event, verify turn + unaccounted 0 ("event" by the newest event's kind: ...); writes outside events: found F (by P watching passes), would have been missed (count) M, textures fallen back since the start B; control C fired / 0 missed; events: <per kind>, wide, no length`
- ENGAGED: `taken off the asking path` > 0 with `1` (or `would be taken off` > 0 with `count`). DROP / problem lines: `unaccounted` != 0; `control ... missed` > 0; `watching passes` 0 while refreshes > 0 (observer not armed); `found` / `would have been missed` high or `fallen back` growing every line (title writes with no event: the gate falls back to the old path, cost back where it was); `event` dominating with `placed views written` (views restated every frame: no gain, then say so).
- Ms removed: `est. Y ms` = taken-off refreshes x mean old-path time of a refresh that found nothing (an estimate, labelled); the real answer is the `texture refreshes per frame` line's `asking the write watch and the guards` and total (old 1.9-4.8 / 4.8-7.4 ms) in the same run, plus a Tracy capture.

## Profile line for profile-larpmem1.txt
`VICTORY_TEX_EVENTS=1` (or `count` first if MAX wants the miss count before acting; both live, `tex_events` in the mod menu port / set_switch).

## Tests (module only, through tools\lock; logs W\logs\one-owner-tex\)
- `cargo test -p victory-gpu --lib texevents`: 12 passed, 0 failed (test2.log). Final run (final.log): non-test `cargo check -p victory-gpu` exit 0; `cargo test -p victory-gpu --lib -- texevents stale_scan texture::` 41 passed, 0 failed, 3 ignored (texevents 12, stale_scan 9, texture tests). Commit e475a3605, queued on the train.
- MUST-FAIL on 4e48d3aad behaviour: `with_no_event_a_grown_texture_is_not_asked` (old behaviour = every refresh asks). Mutation A (gate always `None` = the old path, 4e48d3aad): 10 of 12 FAIL incl. the must-fail (mutA.log). Mutation B (no verify turn + no event recorded): 5 FAIL -- `a_write_outside_events_is_caught_at_the_verify_turn_and_falls_back`, `an_event_over_the_texture_makes_the_next_refresh_read`, `an_event_at_an_alias_of_its_pages_counts`, `with_no_event...`, `the_line_adds_up` (mutB.log). Restored.
- Other tests: switch off = old path at every refresh; count never takes off and counts the would-miss; young write falls back before any take-off; deferred read keeps its generation; bake never taken off; switching on again voids old state; line adds up (unaccounted 0, 17 refreshes / 16 frames, 14 taken off).

## Not verified (no game)
Event coverage in the real title (how many refreshes `1` takes off, how many writes come with no event: `count` answers it); whether placed views are restated every frame (would make `event` the main reason); alias lookups (`inplace::pages_of`, up to 64 blocks per texture, only on first/event/owed/partial passes) cost; ms saved (estimate only until the run + capture). No profiler capture: none exists for this exe (newest `logs\prof\asksplit-prof-20261207-162534.txt` is an older exe and has no per-texture split) -- MAX's run needs one.
