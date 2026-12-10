# LARP-SEND-1: the LARP pieces' send cost and ask cost (Sonnet 5.5, 2026-12-07 ~20:0x)

User, verbatim (to MAX): "so you spend 8 fucking hours trying to implement it and drop it?" then "put as many agents as you need to fucking port it".
Worktree `W\build-larp-send`, branch `max/larp-send` (from a68d878b3), commit **ed84de1fc**, queued on the merge train 20:48 (merges with integration 1ab68d7e7 without conflict; other queued branches not checked). NOT measured in game.
Tests (module only, `cargo test -p victory-gpu --lib larp -- --test-threads=1`, through tools\lock): 46 passed, 0 failed on the committed code. Must-fail control: with all five new mechanisms broken on purpose in one build (stale-copy check ignored, watched piece read anyway, guard fault not counted, tile generation not raised, probe every send) exactly the five `larp_send_*` tests failed (41 passed, 5 failed); code restored.
Sources: graphify-notes and graphify-code queried first; the `larp_pieces` module is not in the code snapshot, so its files and `watch.rs` / `inplace.rs` / `safecopy.rs` / `texture.rs` were read by hand. Larp's `crates/larp-gpu/src/pieces.rs` header (W\ref\larp-scout-20261207): it sends bytes at the making and at each fill only and has no demotion, so it has nothing to hash. Kit / Exa: not used (host-only bookkeeping). PROFILER: NO CAPTURE; the in-line split timers are the measurement.

## What the cost was (run 20261207-193454, exe 38e5db415)

| finding | label |
|---|---|
| "copy up 7.165 ms for 2.839 MB = 2.5 ms/MB" is the wrong ratio: the copy-up and hash timers also cover the 3,545 demoted pieces (27.759 MB) a frame that were read and hashed and then left out. 30.6 MB in all: ~0.23 ms/MB copy, ~0.13 ms/MB hash | MEASURED (log line) + CODE (`card.rs` loop) |
| per piece, before the copy: `texture::committed` = one `QueryWorkingSetEx` system call (3,600 a frame), and the staging copy was zeroed before being overwritten | CODE (ms share not measured) |
| all 649 demoted pieces were demoted by the premise check (unannounced CPU change); by unordered access 0.00; fills 0.00 a frame: no title announcement covers them | MEASURED |
| sends with only unchanged pieces still reset, closed and executed an empty command list | CODE |
| one undeclared-store probe a send = its own command list, 21 a frame (0.94 ms) | CODE + MEASURED |

## Built (all off by default)

| change | switch | must-fail test |
|---|---|---|
| unchanged demoted piece found by comparing with a kept copy (<= 64 MiB), not hashed; believed only while the book's card hash is the copy's | `larp_pieces_resend=compare` | `larp_send_kept_copy_leaves_out_unchanged_without_hashing` |
| no upload memory / list when nothing goes up; no kernel question before reading title memory; probe every 16th send; premise check one buffer and one lock a send | `compare` (and `tracked`) | same, and `larp_send_probe_cadence_and_title_read` |
| write signal: a piece nothing wrote is not read at all (runtime write tracking on the title's views + new read-only guard on the L+ mirror pages, `larp_pieces/rguard.rs`; kernel writes bar a page); every 64th word checked, one wrong ends it for the run | `larp_pieces_resend=tracked` | `larp_send_watched_piece_is_not_read`, `larp_send_mirror_guard_sees_a_write_through_the_number` |
| orders: a demoted piece no list asked is skipped without a lookup in the 66k-piece book | NOT SWITCHED: identical orders | existing `larp_stall_demoted_piece_goes_up_only_when_asked` |
| asks: per-thread remembered answer (invalidated per 64 KiB tile at make / end), slot copy with no lock, counters per thread group | `larp_pieces_asks=cached` | `larp_send_cached_ask_follows_makes_and_ends` |

Default `asked` / `lock` is today's path, except the orders row above and two seams that are one load with pieces off (`watch::kernel_will_write` / `kernel_writing`) or a no-op until a page was armed (`range.rs` forget).

## Contract
- CP-A25 (a submission reads the title's bytes at that submission): KEPT by `compare` (it reads the bytes; any writer is seen).
- `tracked`: CPU writes through the title's views (runtime tracking), through numbers (mirror guard, MEM-A16 alias), kernel writes (hook) are seen. A shader store into the same title memory in place is NOT seen by either (U_Lim: not shown to happen for these pieces); the 1-in-64 check is the observer. Keep `compare` unless phase `tracked` reads WRONG 0.00 with checked > 0, and the picture check passes.
- Residual risk of `tracked` (GUESS): guarding the 64 KiB blocks around demoted pieces can add faults where the streaming arena writes beside them; the arm's two phases measure it.

## Expected (GUESS, not measured)
send 16.5 -> roughly 5 ms a frame; asks 12.7 -> unknown (depends on the cache's hit rate, now counted). Whether pieces-on goes below 34.7 ms is only answered by the arm.

## Arm
`W\tools-ab\exp-arm-larpsend1.json`: two 30 s phases (`compare`, then `tracked`; both with `larp_pieces_asks=cached`), exe / commit / sha TBD-by-MAX; its notes field has the answer lines.
Changed 20:5x: `VICTORY_PROGRAM_REPLACE` is now canonical v2's 76-program list (user 20:48; `all` is refused). The 34.7 ms pieces-off reference was run with `all`, so the frame-time comparison is not like for like on the card side (GUESS: size of the difference unknown).

## Scope

| id | status | evidence / what is left |
|---|---|---|
| S1 | open | built behind `larp_pieces_resend=compare|tracked`, tests pass; the ms saved is NOT measured (needs MAX's launch of the arm; agents never launch). Not changed: asked ranges (0.39 ms), tile maps (0.37 ms), land (0.05 ms). What is left: read the send split in both phases and work the largest part left |
| S2 | open | built behind `larp_pieces_asks=cached`, test passes; the asks ms and the cache hit rate are NOT measured (same launch). What is left: if the hit rate is low or asks stay high, the thread cache's key or the caller side of the ask is next |
| S3 | open | arm and answer lines written (`tools-ab\exp-arm-larpsend1.json`; exe / commit / sha TBD-by-MAX); "pieces-on frame below 34.7 ms" is NOT measured |

The harness did not accept `blocked` for these (LARP-PREP contract: two tried approaches needed). Waiting for a measurement is not that, so they stay `open`.
