# LARP-STALL-1: the 3 s frame with LARP pieces live (Opus 5.5, 2026-12-07 ~19:3x)

User, verbatim (watching run 20261207-190247): "3 second prep".
Worktree `W\build-larp-pieces`, branch `max/larp-pieces`. Commit: ba6761561 (on a33958e9a), queued on the merge train (owner LARP-STALL-1).
Sources: graphify-code was queried first; the `larp_pieces` module is NOT in the snapshot (no node under
`crates/victory-gpu/src/larp_pieces/`), so the files were read by hand. Kit / Exa: not used. This is our own host
bookkeeping (upload heaps, our book of pieces), with no title-visible rule beyond CP-A25, which is kept (below).

## Cost split (S1)

| where | ms / frame | label | evidence |
|---|---|---|---|
| hashing each up's bytes by reading them back out of the upload mapping (`card.rs` send loop, old `core::hash(into)` with `into` = the D3D12 UPLOAD heap's write-combined mapping) | ~2,800 of 2,919.6 at 178.5 MB/frame | MEASURED correlation + CODE | log of run 20261207-190247: send ms/frame / MB up per frame is 13.3-15.7 ms per MB on EVERY line, from 22 MB (309 ms) through 115 MB (1,534 ms) to 178 MB (~2,810 ms): one per-byte cost, not a per-call one (97 ups took 274 ms and 6,745 ups took 1,534 ms). ~70 MB/s is the speed of uncached CPU reads; upload heaps are write-combined (CPU reads uncached). The other per-byte steps in that loop (copy_mapped from cached title memory into the mapping; `texture::committed` is not VirtualQuery by default, texture.rs:2084) run at GB/s. |
| the early 594 ms frame (17:03:38) and the 300-700 ms frames 17:03:32-17:04:00 | 590 at 44 MB/frame | MEASURED, same cost | those frames send FIRST ups of newly made pieces (re-sent only 8/frame then), 22-51 MB/frame, at the same ~13.4 ms/MB. They are not a second cause (no mirror-view / tile-mapping cost is needed to explain them). The new split timers confirm or refute this in the check run. |
| why 178 MB/frame: every demoted piece re-sent at every submission (`core.rs` orders builder: `for p in self.pieces.values() { if p.demote == Demote::Yes { o.ups.push(..) } }`) | multiplies the above x20 | CODE + MEASURED | "up 1780.0 (178.531 MB) of which demoted re-sent 1780.0" = 89 demoted x 20 submissions; nothing moved a piece out of `Demote::Yes`. The loop also walked all ~81.7k pieces per submission (small next to the hash). |
| a read-back buffer made by `CreateCommittedResource` at every probe (20/frame) | unknown, small | CODE / GUESS (ms) | `card.rs` `readback()` before the fix; now kept and reused |
| `sample` / `probe` collected and sorted all ~81.7k ids at every send | a few ms (GUESS) | CODE | `by_id` was a HashMap; now a BTreeMap walked from the cursor |
| asks (`answer_on`, ~36k/frame, CORE read lock + SLOTS) | not measured yet | U_Lim | timed now: every 16th ask, x16, in the line |

## Fixes (all behind `VICTORY_LARP_PIECES=live|liveplus`; default off = byte-identical old path)

| fix | site | must-fail test |
|---|---|---|
| S3a: stage each up in a cached copy; hash that copy; write upload memory only (never read it) | `card.rs` `stage`, send loop | `larp_stall_stage_hashes_the_staging_copy_not_upload_memory` (the sink keeps nothing a stager could read back; fails for any stager that hashes upload memory) |
| S2a: a demoted piece goes up again only ahead of a submission whose lists read it (their `Step::Refresh` at piece numbers, `HostList::larp_asked`, host.rs); the set of demoted pieces is kept beside the book (`Core::resend`) | `core.rs` `take_with`, `host.rs` `larp_asked` + `submit_inner` | `larp_stall_demoted_piece_goes_up_only_when_asked`, `larp_stall_landed_piece_joins_the_resend_set`, `larp_stall_asked_ranges_merge_and_meet` |
| S2b: of those asked, one whose title bytes hash as the bytes that last went up (and that shaders did not write since) is left out: they are already on the card | `core.rs` `Orders::same_if`, `card.rs` `unchanged` | `larp_stall_unchanged_demoted_piece_is_left_out` (fails without `same_if`/`unchanged`, or if `written` is ignored) |
| S3b: the send's book work does not grow with live pieces (`resend` set, `by_id` BTreeMap range walks) | `core.rs` | `larp_stall_send_work_does_not_grow_with_live_pieces` (150k pieces, 20 sends: entries looked at bounded; fails with the old walks) |
| S3c: read-back buffers kept (up to 32, <= 1 MiB) and reused | `card.rs` `Spares`, `readback`, `give_back` | `larp_stall_read_backs_are_kept_and_reused` |
| S1 timers: send split by part + sampled ask time, in the pieces line | `card.rs` `lap`, `larp_pieces.rs` `answer_on`, `line` | (instrument) |

Tests: `cargo test -p victory-gpu --lib larp_pieces -- --test-threads=1` through tools\lock: 26 passed (19 before + 7 new), 0 failed.
Must-fail check (one build, all fixes reverted at once: `asked` ignored, no `same_if`, the old walks over every piece / every id,
nothing kept in `Spares`; files restored byte-identical after): `larp_stall_demoted_piece_goes_up_only_when_asked` FAILED (both
pieces went up), `larp_stall_unchanged_demoted_piece_is_left_out` FAILED (1 sent, 0 expected), `larp_stall_send_work_does_not_grow_with_live_pieces`
FAILED (3,001,920 entries looked at for 20 sends), `larp_stall_read_backs_are_kept_and_reused` FAILED (None). Not must-fail, said plainly:
`..._stage_hashes_the_staging_copy_not_upload_memory` is structural (the stager has no way to read the sink, so a stager that hashes
upload memory cannot be written against this signature; it checks the bytes and hash are right), `..._landed_piece_joins_the_resend_set`
and `..._asked_ranges_merge_and_meet` are positive tests of the bookkeeping.

Switch (live, strict): `larp_pieces_resend` / `VICTORY_LARP_PIECES_RESEND` = `asked` (default: asked and changed) |
`asked-all` (asked, changed or not) | `every` (as first built: 178 MB/frame). Only read with pieces live.

Contract: CP-A25 (the bytes a submission reads are the title's at that submission) is KEPT under `asked`: every
range a list of the submission reads at numbers is a `Step::Refresh` on that list (shadow.rs:13295 `lookup` ->
`larp_pieces::answer` -> slot copy -> `Shadow::refresh` -> `HostList::defer_refresh`, which records every refresh,
slot copies included); `larp_asked` reads the steps (not the `refreshed` set, cleared at title copies). An asked
piece is sent unless its title bytes hash equal (64-bit) to what is on the card. Residual (CODE, not observed): a
read of piece numbers that does not go through `refresh` would not be seen; `asked-all`/`every` are the escapes.
`unchanged` leaves GPU-written pieces alone (written -> always sent, as before).

## Status

| id | status | evidence |
|---|---|---|
| S1 | done (CODE + MEASURED correlation; split timers confirm in the arm) | table above; 13.3-15.7 ms/MB on every line of run 20261207-190247 |
| S2 | done (tests); live confirmation in the arm | `asked` + unchanged-skip; tests above |
| S3 | done (tests) | staging, book walks, read-back reuse |
| S4 | done: handed back (arm `tools-ab\exp-arm-larpstall1.json`; MAX fills exe/commit/sha after the train) | answers below |

## The arm (S4): one <= 60 s phase `liveplus`, required_activation as LARP-TRACE-1 (live now > 0, asks answered > 0)
Lines that answer it (target victory_gpu::host, "larp pieces (LARP-PIECES-1 G2-5" line, per frame):
1. the frame line: ms/frame < ~40 with `live now` > 0 and `asks answered` > 0;
2. `own cost: send X ms/frame` over `up N (M MB)`: ms per MB must fall from 13.5-15.7 to well under 1;
3. `demoted re-sent R (of these left out, title bytes unchanged U), demoted not asked by the submission (not sent) Q, asked ranges A (larp_pieces_resend=asked)`;
4. `send split ms/frame (LARP-STALL-1)`: asked ranges, land, orders, tile maps, copy-backs+probe, upload memory+list, copy up, hash, record+send+book, premise check, unsplit;
5. `asks (all threads, every 16th timed) X ms/frame`;
6. VICTORY_LANE_SPLIT wall line of the submitting thread (was working 2,919.6 ms).
If (1) fails: (4) names the part; (3) says whether asked re-sends are the volume (then the next step is a change check
cheaper than a hash: a kept copy and memcmp, or the title's write watch, I_Lim).
