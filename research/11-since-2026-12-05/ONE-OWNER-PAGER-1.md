# ONE-OWNER-PAGER-1: rows P5 (pager windows) and P7 (copy_mapped) taken off our ask path the Larp way (Opus 5.5, acct 5, 2026-12-07 23:1x-23:4x, no game)

Branch `max/one-owner-pager` from integration 4e48d3aad, worktree `W\build-one-owner-pager`, commits b60b636aa + c373d6809 (head c373d6809, queued on the train). Trial merges (git merge-tree) with every branch queued at 23:36 (pieces-one-owner, one-owner-heap, one-owner-pieces, native-opt2-s3): clean. Labels: MEASURED (a log line, named) / CODE (file:line at the branch) / GUESS.
Sources: graphify-code (copy_mapped and its callers, `host.rs` 18277-18287 in the snapshot; finals / pieces nodes are missing from the snapshot, read in the worktree), graphify-notes (REFRESH-CAUSE-1, COPY-TIME-1, LEAD-OUTSIDE-1/2 found), Larp `ref\larp-scout-20261207` (a8d0dee) read by path, contracts `docs\contracts\CP.md` / `LD.md` / `MEM.md`. Kit graph: not queried; no console rule beyond the three contract ids is touched. Exa: not used (no D3D12 or driver question came up). Run 20261207-225452 (profile-larpmem1) is the measured base.

## What the rows really are (MEASURED, run 225452, lines 17880-17962)
- **P5.** finals line `[window] candidates 81.0 = first take 16.9 (0.635 MB, 0.099 ms) + refused: partly final 41.9 (1.713 MB, 0.322 ms) + not final, in window B 0.0 + not final, outside window B 22.2 (0.788 MB, 0.223 ms)`; by memory class `wc 69.1, coherent 10.0, no record 1.9`. So the "pager windows" row is NOT the streaming pager's window B (0.0 there): these are window copies (`loose`, kind 1) over the title's write-combined heap, whose final ranges come from wcheap (`made final 74.2 a frame, ended by locks / takes 66.6`). Every generation is new each frame (SKIP 0.0): the title rewrites them under its locks, so the bytes must go up; what can go is the ASKING. The refresh path's own time is only 0.64 ms a frame (all threads, finals' timer, MEASURED); the asking is in the submission's one asking: `ask 9.03` = `kernel_asks 218 calls 5.52 ms` on the submitting thread (`preparing split` line), the per-refresh `refresh_ask` is 0.04 ms. A window copy enters that asking whenever it is watched (`asked_spans` / `asked_gather`, `Shadow::asked_ahead`). Its share of the 218 calls is NOT SPLIT in the logs (U_Lim; the new line counts the copies left out).
- **P7.** census `O17r host.rs copy_mapped, source asks 19942.2 = outside 19602.1 + A over one 158.0 + B not over a live object 182.1` (MEASURED): these are not the title's copies but OUR reads of title memory through `copy_mapped` (the list fills, COPY ENGINE `FILLS 19054.7`, plus refresh takes). The "lookup" per call is the LARP-PIECES-1 census itself (`larp_census::asked` -> `pieces::census_meet`, on with `VICTORY_LARP_PIECES=liveplus`): 98.3 % answered "outside" after three loads, 1.7 % take the book's read lock. Larp's `copy_mapped` (`crates/larp-gpu/src/host.rs` 12519-12580) asks only `pieces::holds` (title destination) and `regions::touches_taken`, then copies: no census. Our other per-call checks (`larp_pieces::readable`, `hot_source` / `hot_unserved_read`, `noaccess_any`, `lazy::land_range` with `VICTORY_LAZY_LAND=1`, protection pin for title destinations) are correctness and stay. The ms split was not in any capture (the Tracy capture `asksplit-prof-20261207-162534` has no zone inside `copy_mapped`); the count mode prints it.

## Switches (all launch, default 0 = the old path byte for byte: every seam is one relaxed load)
| switch | values | what |
|---|---|---|
| `VICTORY_FINALS_PARTLY` | 0 / count / 1 | P5. Needs `VICTORY_FINALS=count|1` (its book). count: each window refresh classified by what 1 would do, the old path run and timed per class. 1: the window route below; window copies leave the submission's asking. |
| `VICTORY_FINALS_PARTLY_CAP` | bytes, 65536 | P5: a gap with no final range up to this is taken whole with no asking (MEASURED basis: a window refresh copied 35-41 KB in 6-10 us; one kernel asking 25 us). |
| `VICTORY_FINALS_PARTLY_CHECK` | N, 16 | P5: 1 in N skipped final parts compared with title memory (0 = never: the line says NOT OBSERVED). |
| `VICTORY_COPY_MAPPED_DIRECT` | 0 / count / 1 | P7. count: every call counted, 1 in 64 timed by segment (census, other checks, the move). 1: as count, and the census lookup is not made (counted). |

## Removed paths (CODE, branch)
- `shadow.rs` `Shadow::asked_ahead` (~7032): a window copy with `VICTORY_FINALS_PARTLY=1` is not asked ahead (the submission's one asking, the flush askings, LANE-PAR ahead spans: every caller of `asked_ahead`). Composes with PIECES-ONE-OWNER-1's `asked_ahead_at`, which calls `asked_ahead()` first (their branch): no textual overlap.
- `shadow.rs` `Shadow::nothing_new` / `nothing_new_snap` (~9272 / ~9320): such a window copy is never "known unchanged" from the journal (it is no longer asked, so the journal would not see its writes); its refresh decides.
- `shadow.rs` `Shadow::update_finals` -> new `update_window` (after it): the refresh split by `finals::Book::plan` (`finals.rs`, new): final part taken this generation = nothing (checked 1 in N); final part not taken = `Shadow::copy` whole, no asking, noted for its generation (`finals::note_taken`: not noted if the range ended meanwhile); gap <= cap = `Shadow::copy` whole, no asking; gap > cap = `update_old` for that gap (asks for itself, `watch::writes` from the journal, WT-A19); busy copy (shaders write it, pending, flights hold bytes, bytes sent ahead, `ub_left`, wcnoback card-only) = `update_old` whole. Live, finals' own whole-range skip goes through the plan too (so it is checked).
- `host.rs` `copy_mapped_inner` (~18741): the census lookup O17r / O17w skipped with `VICTORY_COPY_MAPPED_DIRECT=1`; probe around the census and the move.
- `host.rs` `Meter` (~19644): the two lines printed before finals' line. `lib.rs`: `pub mod pagerwin`. New: `pagerwin.rs`, `pagerwin/tests.rs`, `shadow/pagerwin_window_tests.rs`.
- Not touched: wcheap / uploaded (P1), larp_pieces / census (P3), heap (P2/P4), textures (P6).

## Lines for MAX (target victory_gpu::host, each frame line)
1. `pager windows (ONE-OWNER-PAGER-1 row P5, VICTORY_FINALS_PARTLY=..., cap ... B; ...) per frame: engaged: X of Y window refreshes a frame taken off our asking; [window] candidates Y = taken off: every part final and taken this generation (no asking, no copy) a + taken off: final parts and gaps up to the cap taken whole with no asking b + partly on our path: gaps past the cap asked c + on our path: shaders write ... (old path whole) d + taken off by VICTORY_FINALS=1's own skip e + unaccounted 0 (must be 0); PARTS final, taken ... ; final, not taken ...; gap up to the cap ...; gap past the cap ...; final parts taken but ended before noted ...; positive control: final parts taken with bytes N (must be > 0 while final ranges are made); check 1 in 16: n skips checked; VIOLATIONS v a frame (must be 0), unreadable u; window copies left out of ask-ahead questions q`.
   - `NOT ENGAGED: VICTORY_FINALS is 0` = nothing observed. `NOT EXERCISED` = no window refresh came.
   - Y should be near finals' `[window] candidates` (81 in 225452). `b + a` is P5 taken off the asking; `c + d` stay on it, by reason.
   - count: the ms per route are the OLD path's (MEASURED upper bound of the refresh side); live: our route's own.
2. `copy_mapped (ONE-OWNER-PAGER-1 row P7, VICTORY_COPY_MAPPED_DIRECT=...) per frame: calls N (title destination t), MB; timed 1 in 64 ...; sources in the pager's windows %; ESTIMATE scaled to all calls, all threads (ms): census lookup c, our other checks before the move k, the move m; census lookups TAKEN OFF L` (live: the census line's O17r / O17w rows read 0 = NOT OBSERVED).
3. What answers the row: the `preparing split` line's `ask` and `kernel_asks` (submitting thread) with 1 vs 0 at the same spot; and `copies` (small gaps now go whole: watch MB in the COPY ENGINE `window` kind). The verdict is preparing / frame ms, not the counts.

## Profile lines (for profile-larpmem1.txt; CRLF; with VICTORY_FINALS=1 already there)
```
VICTORY_FINALS_PARTLY=1
VICTORY_FINALS_PARTLY_CAP=65536
VICTORY_FINALS_PARTLY_CHECK=16
VICTORY_COPY_MAPPED_DIRECT=1
```
For a count launch first (no change to behaviour): `VICTORY_FINALS_PARTLY=count`, `VICTORY_COPY_MAPPED_DIRECT=count`. The LOG filter already holds `victory_gpu::host=info`.

## Correctness (CP-A25, LD-A1 / CP-A14, MEM-A26; the title rule SILENT)
- A final part is skipped only for the copy that took exactly it in its generation (`Book::plan` -> `Taken`); the title's lock open ends the range before it writes (wcheap `locked` -> `finals::wc_heap_ended`), our writes end it (`finals::ours`, kernel writes, landings), remaps end it. A part taken while its range ended is not noted (taken again next time).
- The premise (no title write between the events) is a TITLE rule, SILENT for the console: measured by the check (1 in 16 skips compared byte for byte with title memory; a difference = VIOLATION, the part taken at once). Off by default; the user's sign-off before any default.
- Gaps and first takes always read title memory now (never older than the old path's). Busy copies (shader writes, flights) are untouched (MEM-A26 / LD-A1: the card's bytes are not replaced).
- P7: nothing title-visible changes (an instrument left out): SILENT.
- Fallbacks counted: busy (old path whole), large gaps (old path, asked), ended before noted, check VIOLATIONS, unreadable.

## Tests (through tools\lock, `--test-threads=1`: finals' book and counters are global)
- `logs\one-owner-pager-test1.log`: `cargo test -p victory-gpu --lib pagerwin`: **10 passed, 0 failed** (pagerwin::tests 5, shadow::pagerwin_window_tests 5; the window tests run real `Shadow::update` on an unbacked window copy over private memory).
- Must-fail (`logs\one-owner-pager-mustfail.log`, exit 101): with the 4e48d3aad behaviour planted (`window_unasked` always false; census never skipped) and the check removed, exactly the three must-fail tests FAILED: `pagerwin_partly_final_window_refresh_leaves_the_asking` (P5: a window copy asked ahead, partly final refused), `pagerwin_copy_mapped_direct_leaves_the_census_out` (P7: census asked), `pagerwin_a_rewritten_window_range_is_not_read_stale` (stale byte kept); the other 7 passed. Plants removed (files restored, `grep PLANT` 0).
- Final run (`logs\one-owner-pager-test2.log`): `cargo test -p victory-gpu --lib -- pagerwin finals --test-threads=1`: **21 passed, 0 failed** (pagerwin 10, finals 11: finals' old behaviour unchanged). `cargo check -p victory` exit 0 (`logs\one-owner-pager-check.log`, again after the line move `-check2.log`); no warning in the new code (the 90 warnings are pre-existing).

## Expected (GUESS until MAX's launch) and open
- P5 live takes the window copies out of the 218 kernel askings a frame; how many of those calls they were is U_Lim (the count line names the refreshes, not the calls). Expected ask saving 0.5-2.5 ms on the submitting thread (GUESS, from 81 of 628.5 watched refreshes by count and 4 MiB window hulls being the largest spans), against copies up by the small gaps taken whole (<= 64 KiB each).
- P5's "not final, outside window B" 22.2: windows over write-combined memory wcheap never made final (borrowed creations, 10.6 a frame never fed: wcheap line). Here they become gaps (small: whole, large: asked). Making them final is P1's feed (`VICTORY_UPLOADED`), not duplicated here.
- P7: the census lookup is ~3 loads for 98 % of calls; expected saving small (GUESS 0.1-0.4 ms all threads); the count line gives the real split (census vs other checks vs move). Removing more of the per-call checks would drop correctness (lazy landing, hot reads): I_Lim, not done.
- Nothing here is H_Lim.
