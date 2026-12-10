# LARP-PATH-1: Larp's whole frame-preparing memory path as ONE unit under VICTORY_LARP_PATH

Agent LARP-PATH-1 (Opus 5.5, acct 2), 2026-12-08 03:40-04:3x. Branch `max/larp-path` (worktree `W\build-larp-path`, from integration 3ed909ba6). No push, no posting, no game launch.
Code taken from **Larp, gamingwithhomie/larp, GPL-3.0-or-later**: larp-scout a8d0dee (`W\ref\larp-scout-20261207`) and larp-allkinds 1e2ebf4 (`W\ref\larp-allkinds-20261207`). The file headers, the commit message and this note carry the attribution.

Labels: MEASURED (a run's log), CODE (read in the source), GUESS.

## Answers, item by item

| item | answer | label / evidence |
|---|---|---|
| 1 MAP | DONE | table in sec. 1 (Larp files:lines, ours, slice switches) |
| 2 PORT | DONE for code; see the I_Lim row in sec. 3 | Larp's queued heap delivery (staging.rs whole, host.rs copy_runs, heapfeed queue/send) and Larp's `without_unheld` ported; our overlapping routes are off under =1 (sec. 2, 3) |
| 3 slice switches at Larp's values | DONE | `larp_path::TABLE`, 43 switches set at start; a conflicting live set is refused with a warn line (`Live::set` -> `larp_path::allows`); default 0 = nothing set, every gate the old code (test `off_is_the_old_path_at_every_gate`) |
| 4 accounting + check | DONE | line `larp path (LARP-PATH-1 ...)`: fed heap = queued + written straight + unaccounted 0; COPIES BY POPULATION (count, MB, ms per population, incl. OURS ON THE FED HEAP must be 0); POPULATIONS (13, who serves each). `VICTORY_LARP_PATH=check` = =1 + VICTORY_HEAPFEED=1check + VICTORY_HEAP_HOOKS=check (Larp's Follow / VIOLATIONS check, HEAPFEED-PORT-1 / STRETCH-4) |
| 5 tests | DONE | Larp's own tests (copy_runs 2, staging 2: one ignored by Larp itself, needs D3D12) + 10 of the path's; must-fail `LARP_PATH_MUSTFAIL=1` FAILS `old_routes_are_off_under_the_path` (sec. 5) |
| 6 build / queue | DONE | `cargo check -p victory-gpu -p victory-hle -p victory --tests` exit 0 through tools\lock; queued with `merge_train.py add max/larp-path --owner LARP-PATH-1 --switch "VICTORY_LARP_PATH=0|1|check"`; train NOT run |
| 7 note, board line, target dir | DONE | this file; one WORKBOARD line (printf, CRLF); target dir deleted |
| 8 smear + flashing | (a) writer named for the record pool (GUESS, strong; check region added so the next check run names it), buffer 0 writer U_Lim; (b) DONE: ported; (c) DONE: Larp's way (no card book; submission order); (d) suspects that are re-derivations forced to Larp's values, cause NOT PROVEN = U_Lim, one-launch plan given; (e) acceptance lines + sheet given (sec. 8) |
| 9 6,577 ms frame | DONE for the cause from the log (title side, no submission: U_Lim on which title thread); Larp's guard for exactly that signature (`without_unheld`) ported under the path (sec. 9) |

## 1. The map: title write -> GPU read, per population

Larp paths are under `crates/larp-gpu/src/` unless they start with `apps/`. Ours are under `crates/victory-gpu/src/` (hle: `crates/victory-hle/src/`). Code graph (graphify-code, `docs\graph\src-current`) was asked first; its snapshot predates the slices (no heapfeed / larp_pieces / one_owner_heap nodes), so our side was read in the worktree.

| population | Larp: title write -> card read | ours (files) | slice switches already ported | under VICTORY_LARP_PATH=1 |
|---|---|---|---|---|
| heap / fed buffer (heap title buffer, third part to its end) | hooks announce (`apps/larp/src/heap_events.rs` 240-459 flip/pages, 594-765 kept/enqueue) -> `heapfeed.rs` 494 `written` -> 318-361 `take`/`queue` into `staging.rs` arenas -> host.rs 10030 `heapfeed::send` (heapfeed.rs 1611-1677) -> host.rs 287 `copy_runs`, 7226 `copy_send`, 7386 `behind_copies` -> lists read the one card buffer (heapfeed.rs 458 `card_buffer`) | `heapfeed.rs` (`Feed::take`, `written`), hle `heap_hooks.rs`, `one_owner_heap.rs` (`fed_known`), `heap_twin.rs` | HEAPFEED-PORT-1 (HEAPFEED, HEAPFEED_FROM, HEAP_HOOKS), ONE-OWNER-HEAP-1 (HEAP_NO_STEPS), STRETCH-4 (Follow, HEAP_SETTERS_WAIT) | **Larp's delivery ported** (`larp_path/feed.rs`, `staging.rs`, `copyruns.rs`): staged at the announcement, queued, sent ahead of every submission; HEAPFEED-PORT-1's write straight into the mapped twin is used only when no fed buffer / no upload memory exists (counted "written straight") |
| heap parts a+b (before the fed range) | host copy of its own beside the feed (heapfeed.rs 168 `beside`) | heap twin sync (`heap_twin.rs` sync) | TWIN-IN-ASK (ASK-KERNEL-1) | ours named: twin sync of those chunks under the submission's one asking (Larp: same bytes, a host copy) |
| card's own ranges (frame heap 4) | heapfeed.rs 586 `cards_own`: never a copy destination | `heapfeed.rs` `cards_own` (HEAPFEED-PORT-1) | HEAPFEED | Larp's; our declared-card book (OVER_CARD) off (Larp keeps none) |
| pieces (streamed buffer objects) | `pieces.rs` 151-774 (make / ended / room / cut / upload), `apps/larp/src/pieces.rs` 150-406 hooks | `larp_pieces.rs`, `larp_pieces/card.rs` | LARP-PIECES-1, PIECES-SEND-LARP-1, STRETCH-4 (SIZE, TAIL), LARP_PIECES_* | Larp's (all LARP_PIECES_* at Larp's values); LEAD-OUTSIDE-2 `VICTORY_PIECES` off |
| finals and pager windows | `finals.rs` 96-593 (make, written, refresh 382, read 525), `pager.rs` | `finals.rs`, `pagerwin.rs`, `shadow.rs` update_finals / update_window | LEAD-OUTSIDE-1, PAGER-WIN-2 (FINALS_PARTLY=larp) | Larp's (FINALS=1, FINALS_PARTLY=larp; the journal variant, a re-derivation, refused) |
| uploaded objects (wc / coherent, CPU writes, GPU reads) | `bufobj.rs` (1090 lines), whole takes | `uploaded.rs`, `shadow.rs` update_uploaded | PIECES-ONE-OWNER-1 (UPLOADED, BORROWED, REGISTER, TAKE) | Larp's with TAKE=whole (journal = re-derivation, refused) |
| write-combined heap | `wcheap.rs`, `wcdemand.rs` | `wcheap.rs` | WCHEAP | Larp's |
| descriptor tables and table lists | `tablefill.rs` 76-264 (filled, noted, entries, persistent, written), `slotfree.rs`, `draw.rs` set_table 2435-2459 + table_lists / stage_lists / stand 4964-5562 | `descmirror.rs`, `draw_table_lists.rs`, `draw.rs`, `one_owner_heap.rs` (TABLES_*) | MIRROR-1 (DESC_MIRROR=larpbind), TABLE-LISTS-1 (TABLE_LISTS), TABLES-ALIGN-1 (re-derivation) | Larp's lists; **our fill of a lists stage's table constant is OFF** (draw.rs: the constant view goes to the list's word, counted "lists stages' table constant fills"); TABLES_ALIGN=0; TABLES_KEEP=count |
| tables of programs our shader fixes cover | (Larp has no such programs) | progreplace `covering_live`, our translation | (our shader fixes, user 12-07 20:48) | ours, named: our translation and its tables (fills stay for those programs) |
| textures and their events | `texevents.rs` (4910 lines), `texture.rs` 252-345 host_written / used | `texevents.rs`, `texture.rs` | TEX-REPORT-1 (TEX_EVENTS=larp) | Larp's; our late-write scan STALE_SCAN off |
| write-watch use | `watch.rs` 274-331 `ask_once` / `ask_once_end` (one asking per submission), 80 `ask_ahead` | `watch.rs`, `heap_twin.rs` TWIN_IN_ASK | ASK-KERNEL-1, ASK-LARP-1 | Larp's one asking; ASK_EARLY, TWIN_AHEAD, TWIN_BESIDE, WATCH_CENSUS off; SKIP_VIEW_ASK=1 |
| copy-back / readback | `copyback.rs` 151 mapped / 222 behind / 279 ran, `copyback/readbacks.rs`, `apps/larp/src/copyback.rs` | `declback.rs`, `land.rs`, `sentover.rs` | COPYBACK_DECLARED, STRETCH-BACK-1 | Larp's declared copy-back + readers; SENT_OVER_BACK (ours) off |
| other title memory (host copies of title buffers) | `shadow.rs` (5209 lines) refreshed under `watch::ask_once` | `shadow.rs` (Shadow::update), `host.rs` steps | ASK-KERNEL-1 | ours named, same route as Larp's (refresh under one asking) |
| host RT, present / pacing, our passes | (not in Larp's memory path) | `hostrt*`, `frame.rs`, `host/pace.rs` | - | ours, named (brief: keep) |

## 2. What was ported, from where

| ours (new / changed) | Larp source | notes |
|---|---|---|
| `larp_path/staging.rs` | `crates/larp-gpu/src/staging.rs` whole (294 lines) incl. its tests | adapted: `finished()` = our `host::submissions().1`; upload buffer from `Host::upload_buffer` |
| `larp_path/copyruns.rs` | `crates/larp-gpu/src/host.rs` 249-278 (Spans), 293-492 (GenSpans, copy_runs core), 494-589 (tests), KEEP_BYTES from 3935 | interface: `copy_runs(&[(index, at, len)])` |
| `larp_path/feed.rs` | `crates/larp-gpu/src/heapfeed.rs` 187-195 (Queued), 318-361 (take / queue), 1611-1677 (queued / take_for_send / send) and host.rs 7226-7400 (copy_send, behind_copies) | adapted: the copies are recorded on our direct queue, each run its own ExecuteCommandLists ahead of the submission's lists (stronger than Larp's copy-queue wait: also behind every list sent before) |
| `larp_path.rs` | (ours: switch, Larp-value table, refusal, accounting line) | interfaces only |
| hle `heap_hooks.rs` `without_unheld`, `instance_key`, `map_holds`, `UNHELD` + ViewItems map fields | `apps/larp/src/heap_events.rs` 1253-1379 | same build's offsets as Larp (map 0x876FC48, group 0x90, pool 0xABBE7C0, stride 8, generations 0x28); runs only under the path |
| hle `heap_hooks.rs` record pool named as a check region | (ours: names the part for the VIOLATIONS report) | item 8a |
| `draw.rs`, `heapfeed.rs`, `host.rs`, `perf.rs`, `shadow.rs`, `larp_pieces/card.rs`, `apps/victory/src/main.rs` | (wiring) | gates through `larp_path::{on, leaves_table_constant, feeds_by_queue, keeps_card_book}` |

## 3. Our overlapping mechanisms under =1, and what of ours stays

OFF under =1 (by the table or by a gate in code): HEAPFEED-PORT-1's write straight into the twin (now queued; straight only as a counted fallback), the declared-card book OVER_CARD (`card_wrote`), the lists stages' table constant fills, TABLES_ALIGN (re-derivation), TABLES_KEEP wait/keep (re-derivation of a book Larp does not keep), UPLOADED_TAKE=journal and FINALS_PARTLY=journal (re-derivations), LEAD-OUTSIDE-2 `PIECES`, `SENT_OVER_BACK`, `STALE_SCAN`, `ASK_EARLY`, `TWIN_AHEAD`, `TWIN_BESIDE`, `WATCH_CENSUS`.

STAYS (ours, named, and why): interfaces; the title hooks (hle); our shader fixes and their tables (progreplace covering_live, user rule 12-07 20:48); host RT; present / pacing; the heap twin as the fed buffer's memory and its sync of heap parts a+b (Larp copies those chunks too); the shadow refresh of other title memory under the submission's one asking (Larp's shadow.rs does the same).

Still filled on the old path, in scope, **I_Lim**: table constants outside the fed range and those of our fixes' programs (Larp fills outside the heap too, draw.rs 1579-1582; MAX's 02:1x decision). They are counted in the line ("CPU fills of the lists").

Nothing of ours beside Larp's for the same bytes: the line's `OURS ON THE FED HEAP (must be 0)` and `OURS ON LARP'S PIECES (expected 0)` count any shadow refresh over those populations in the run (the observer the brief asks for; zero means no refresh there, the populations themselves are positive: `fed heap ... queued` and `Larp's pieces` copies count above 0 in a run).

## 4. Expected copies and preparing ms (GUESS until the run)

- MEASURED before (runs 032620 / 033542): preparing 17.5-21 ms, copies 5.5-7 ms / 10.5-12.4 MB, kernel asking 6.2 ms; announced fed-heap bytes 31.3 MB in 23,496 announcements a frame (heapfeed line 033542).
- GUESS under =1: table constant fills of lists stages leave (8,602 a frame, 3.8 MB, ~1-2 ms); the OVER_CARD book leaves (~22k range lookups, ~0.5-1 ms); the heap bytes move from a CPU write into the mapped twin to a CPU write into upload memory + a card copy (same CPU bytes, card copies added: ~31 MB at card copy speed ~1-2 ms of copy-engine time on the direct queue, not on the submitting thread). Preparing 13-17 ms, copies (CPU) ~4-5 ms. Larp's 3-7 ms is not reached by this alone: our ask / refresh machinery on other memory stays (I_Lim, sec. 3).

## 5. Tests (all through tools\lock, owner LARP-PATH-1)

- `cargo check -p victory-gpu -p victory-hle -p victory --tests`: exit 0 (`logs\larp-path-1\check4.log`).
- `cargo test -p victory-gpu --lib -- larp_path heapfeed one_owner_heap table_lists heap_twin every_victory_variable_read_is_declared perf::` (test1.log): 158 passed, 3 failed, 1 ignored. The 3 are NOT new: `heap_twin::a_landing_accounts_for_every_declared_byte` and `heap_twin_admission_obeys_effective_late_submission` fail identically (same values) in `logs\ask-kernel-test3.log` before this branch; `every_victory_variable_read_is_declared` lists only other tasks' variables (CARD_STEPS_*, CODE_SPLICE, RT_DUMP_*, ...; known in tools\check-groups.json), none of LARP_PATH.
- Larp's own tests: `copy_runs_matches_reference_fuzz`, `repeated_copy_spans_keep_the_last_input_index`, `a_spare_waits_for_every_piece_and_its_last_submission` pass; `trimming_a_spare_preserves_the_indices_of_queued_uploads` is ignored by Larp itself ("requires D3D12 upload buffers").
- MUST-FAIL: `LARP_PATH_MUSTFAIL=1` (the old routes run again under the path) -> `old_routes_are_off_under_the_path` FAILED ("On: table constant fills still run beside Larp's lists") as required (`mustfail1.log`).
- test2.log (after the per-population copy hooks): `cargo test -p victory-gpu --lib -- larp_path larp_pieces finals::` 87 passed, 0 failed, 1 ignored (Larp's D3D12 test).
- A last non-test `cargo check` after those hooks was queued but never granted (lock disk floor: 61.8 GB free - 12 GB a build < 50 GB) and was stopped; the hooks compiled in the test build above and none of them is cfg-gated. The train's build checks it.
- Commit a6aee7e8f on max/larp-path, queued on the merge train.

## 6. Switch

`VICTORY_LARP_PATH=0|1|check` (launch; default 0 = nothing set, every gate the old code). `VICTORY_LARP_PATH_ALLOW=<VAR,...>` (launch): slice switches the path leaves alone (to test one suspect inside the path; each is named in a warn line at start).

## 7. Launch line for MAX (after the train)

Profile = `profile-larpmem5f.txt` + `VICTORY_LARP_PATH=check` (first launch, check mode: no frame time from it), then the same with `VICTORY_LARP_PATH=1` (frame time). Recorder on, freecam pose or the start spot, left click against the idle cinematic.
FIRST LAUNCH COLD if TABLE_LISTS programs are not in the cache yet.

## 8. Smear and flashing

(a) Writers of the unannounced bytes (run 20261208-033542, heapfeed CHECK line 21814, MEASURED): VIOLATIONS 1,628.5 B a frame in 288 pages, all "elsewhere in the fed range"; the first bytes are 16-bit values (0x1bc00a50 49>cb, a51 08>0c; d50 fb>f4, d51 09>0d; 1410 0e>e4, 1411 03>0e; 1f20 ac>cd, 1f21 0a>0d) at spacings 0x300, 0x6c0, 0xb10, all multiples of 48 = the record pool's record size (table `RecordPool.record: 48`). So the writer is 16-bit fields of record-pool records written outside the rebuild that `record_rebuild` announces (it reports a record only when the set's rebuild flag is set) (GUESS, strong). Missing hook: the record pool's in-place field updates (no announcing call). AT SUBMISSIONS the differing read ranges were only in the transient pool and frame heap 5 buffer 0, so these record-pool bytes were not read by lists in that run (MEASURED). The record pool is now a named part of the check (`heap_hooks.rs` flip), so the next check run names it in "by part". NEVER STATED by flip 3: 13 a window, all frame heap 5 buffer 0 = the per-LOD instance lists view_finish fills for CPU-path entities (CODE), announced only 31.2 a frame; the writer of the unstated bytes is **U_Lim** (the log names the buffer, not the call).
(b) Larp's route to the card in time: staged at the announcement, queued, copied ahead of the next submission in order (CODE, sec. 2). Ported: our earlier route wrote the bytes into memory lists already sent were reading (a re-derivation; CP-A25 says the title's bytes become visible to GPU work submitted after the write: Larp's order keeps it, the straight write broke it for lists in the air).
(c) "OVER BYTES SHADERS WERE DECLARED TO WRITE" = 22,124.5 of 22,125.8 announcements: the book is coarse (declared ranges cover whole frame heaps), it does not separate real overwrites. Larp keeps no such book: card-owned ranges (frame heap 4) are never fed (`cards_own`), the rest goes in submission order, so a title byte never lands over a card result a later submission reads unless the title wrote it after that card write (its own order). Under =1 the book is off and the order is Larp's (DONE). Whether a real overwrite caused the smear: U_Lim until the check run.
(d) Flashing: config diff (profiles in `rel045-dev2-check\cause-b1-rev\play-coolfox`, WORKBOARD larpmem lines): larpmem2 (no flashing reported) -> larpmem3 ("epilepsy", exposure swings) added FINALS_PARTLY journal, HEAP_NO_STEPS_CARD2=hull, LARP_PIECES_ONE_COPY=1, LARP_READ_RESET=1, TABLES_ALIGN=1, TABLES_KEEP=wait, TEX_EVENTS 1, UPLOADED_BORROWED=1, UPLOADED_TAKE=journal. Flashing stays with ALIGN=0 (user 03:38), so ALIGN is not it. Under the path the re-derivations among them are gone (FINALS_PARTLY=larp, TABLES_KEEP=count, UPLOADED_TAKE=whole); the Larp-valued ones stay (HEAP_NO_STEPS_CARD2=hull, ONE_COPY=1, READ_RESET=1, UPLOADED_BORROWED=1, TEX_EVENTS=larp). Cause NOT PROVEN: **U_Lim** (no log line separates them). One-launch plan if it still flashes under =1: launch with `VICTORY_LARP_PATH=1 VICTORY_LARP_PATH_ALLOW=VICTORY_TEX_EVENTS,VICTORY_LARP_READ_RESET,VICTORY_LARP_PIECES_ONE_COPY` (their Larp values still set by the profile), recorder on, at the start spot: 0-60 s as is; 60-120 s `set_switch VICTORY_TEX_EVENTS count`; 120-180 s back to larp and `VICTORY_LARP_READ_RESET 0`; 180-240 s back to 1 and `VICTORY_LARP_PIECES_ONE_COPY 0`. One blink map per 60 s phase: the phase without flashing names the switch. HEAP_NO_STEPS_CARD2 and UPLOADED_BORROWED are launch switches: if all three live phases flash, the second launch is the same with `ALLOW=VICTORY_HEAP_NO_STEPS_CARD2,VICTORY_UPLOADED_BORROWED` and those two at their larpmem2 values.
(e) Acceptance (next run, `VICTORY_LARP_PATH=check`): in the heapfeed CHECK line `VIOLATIONS 0` with `CONTROL planted N found N` (N > 0), `NEVER STATED by flip 3 0`; in the larp path line `unaccounted 0`, `copies lost for want of a list 0.0`, `OURS ON THE FED HEAP (must be 0) 0.0 copies`; the `without_unheld` warn lines (sec. 9) counted. Picture: ffmpeg 30 consecutive frames of the recording around the character's face in close-up (camera on the face, the character moving its hands) tiled into one sheet, plus a crop of the face and an A-B-A per-pixel blink map, and the same for a whole-screen sheet for the flashing. If VIOLATIONS stay above 0 but only in "the record pool" part with nothing differing AT SUBMISSIONS, those bytes are not read by lists (as in 033542) and the smear is not them.

## 9. The 6,577 ms frame (run 20261208-032620)

MEASURED (its victory.log): no log line between 01:32:34.82 and 01:32:47.84; line 36152 "nothing of ours queued 6548.6 ms (the card about 0% busy) ... the rest while the title had not submitted"; lane split "idle with an empty line 2605.9 ms"; pacing max_ms 13153.4. So the frame stood on the title side: no submission came, our queue was empty, the card idle. The log cannot tell which title thread spun: **U_Lim**. Larp documents exactly this signature in `heap_events.rs` (the comment over `without_unheld`): one object the view map does not hold keeps the finish job turning and the frame never begins (Larp's stall reporter's "no frame begun", then the title's watchdog). Our view-finish hook lacked that guard. PORTED under the path (`heap_hooks.rs` `without_unheld`, Larp 1253-1379): objects the map does not hold are left out of the finish, counted (`unheld_count`) and named in warn lines. Under =1 the next run shows whether it fires at a hitch.

## Sources

- graphify-code: asked (query_graph for the fed / uploaded / finals / journal symbols; the snapshot predates the slices, so the slice modules were read in the worktree).
- graphify-kit: not asked. No title-visible rule changes beyond what the slices recorded: the delivery keeps CP-A25 / LD-A1 as Larp does (the earlier straight write broke CP-A25 for lists in the air; sec. 8b); `without_unheld` changes which objects the title's finish job sees (title-visible, SILENT in the contracts; sign-off before any default, as the slices' SETTERS_WAIT).
- Exa: not used (Larp's source and our logs answer every item; nothing on the web about this title's memory).

## REOPENED 04:1x (items 10-12, MAX): work log

Findings so far (run 20261208-032620 log, MEASURED; Larp a8d0dee, CODE):
- Askings: write-watch census 176.8 calls a frame, 5.94 ms = submission `ask_ahead` 118.4 calls 3.83 ms (1,547 MB asked; EMPTY 69.3, REPEAT 53.0) + submission `ask_rest` 54.0 calls 1.90 ms (1,921 MB; EMPTY 36.0, REPEAT 31.8) + memory.rs RT directory 3.0 calls 0.21 ms (submitter outside a submission) + shadow.rs refresh 1.1 + heap_twin 0.1 + unlabelled 0.3. So ~97% of the calls ARE the submission's one asking (`watch.rs` ask_once = ask_ahead + ask_rest, Larp's watch.rs 80-331 line for line: ASK-KERNEL-1 table 1). Larp's ask_once also makes one kernel call per run of ranges (joined under 8 MiB) plus one per lone range, not one call per submission. The count follows the RANGES the submission's lists refresh.
- Refreshes: list steps a frame refresh 10,7xx, fill 12,6xx-13,0xx; the copies that pass the journal: uploaded candidates 562 (SKIP 87, whole 54, refused "no object of the class holds the range" 419.8 = 5.31 MB, 1.77 ms), finals two-sided card copy 461 (first takes 48.9 = 3.02 MB; refused not final outside window B 411 = 1.50 MB), windows 12.8 (2.35 MB coherent), fills 11,068 (4.07 MB). Fed-heap twin placements: 14,421 steps a frame already NOT made (ONE-OWNER-HEAP-1).
- Larp's route that we lack: `owned` copies (Larp shadow.rs 1846-1918 refresh -> owned_use, 2774-2780 update returns 0): a buffer object's copy (bufobj 'uploaded', shadow.rs 2188 uploaded_copy) and a taken wc-heap buffer (wcheap) are card buffers of the layer's own, filled WHOLE from title memory when the title's write lock closes (shadow.rs 3664 object_written, 3687 taken_written, 3794-3993 Sends / owned_upload / owned_sends, staged and copied ahead of the next submission). A list's refresh of them only holds the copy: no step, nothing asked, nothing copied at the refresh. Ours (PIECES-ONE-OWNER-1, uploaded.rs) is a re-derivation: the steps stay, the decision (skip / take whole) is made at each refresh, and they still go into the submission's asking hull.
- Plan: port Larp's owned-copy model under VICTORY_LARP_PATH=1 for the uploaded objects and the taken wc-heap buffers; then every remaining step population is classified in the line (refresh steps and askings by population), each row named.

## RESUMED 04:2x (items 0, 8, 10-13; MAX 04:22, user "have that ready by morning"): answers first

Commits on `max/larp-path`: 5c2f922a6 (checkpoint: items 0 queue fix + known-good table, 10/11 code) and the head named in the WORKBOARD line (13a/b/c, 10 wiring). Tests: `cargo test -p victory-gpu --lib -- larp_path staging copyruns copy_runs texevents` 46 passed, 0 failed, 1 ignored (Larp's own D3D12-only staging test); book test `drop_truth_refused_six_fit_32_lanes_wave_wide` 1 passed with the three 13b switches (below); must-fail `LARP_PATH_MUSTFAIL=1 ... old_routes_are_off_under_the_path`: see the WORKBOARD line.

| item | answer | evidence |
|---|---|---|
| 0 black / white frames | DONE in code, picture NOT YET SEEN (MAX's ON run judges it) | CAUSE named from log + code, below. Fix = Larp's loop (heapfeed.rs `written` 520-575). Proving line: `larp path ...` per frame `written straight ... 0.0 (0.000 MB)` (was 1.0 (11.485 MB) every frame in 041549) |
| 0 config (55 differences) | DONE | all 55 listed and classed in sec. 10b; under =1 every Larp one is held at Larp's value (`TABLE`, 43 + 3), every picture-changing one of ours at the known-good run's value (`KNOWN_GOOD`, 11), observers left as they are |
| 8 smear + unannounced writes | the smear's likely cause is item 0's (same straight write; spikes = bone / instance data from another frame: GUESS, strong); VIOLATIONS: same as Larp (U_Lim on the writer's call) | Larp hooks the record pool exactly as we do (one hook, `gpupool_record48_rebuild_q`, apps/larp/src/heap_events.rs 1176-1197; ported); Larp has no event for the in-place 16-bit field writes either; in run 033542 no list read them at submissions (MEASURED). No Larp code exists to port for them |
| 10 askings like Larp | code DONE (askings by caller in the path line, every GetWriteWatch site of watch.rs counted; labels stand under the path); the count is set by the ranges lists refresh, which item 11 cuts | Larp's `ask_once` is line for line ours (ASK-KERNEL-1); ~97 % of our 177 calls a frame were that one asking (032620, MEASURED). Expected after item 11: GUESS below |
| 11 refreshes like Larp | code DONE: Larp's owned copies for buffer objects (shadow.rs `uploaded_copy`, `owned_use`, `object_written`, `owned_upload` -> our `feed::queue_owned`, sent with the fed heap's queue); refresh steps counted by population | 041549 MEASURED: two-sided card copies 831.7 a frame 19.6 MB = SKIP 366 + whole takes at a new generation 65.2 (10.76 MB) + whole takes with a lock open 2.9 (6.0 MB) + refused "no object of the class" 409.6 (4.4 MB). Under the port the objects of the class are only held at refresh (no step, no asking) and go up at closes |
| 12 re-estimate | GUESS (sec. 10e) | |
| 13a textures picked by index | PARTLY: writer instrument DONE; Larp's route NOT ported = BLOCKED, I_Lim | warning now names the writer (`writer=` newest texture event over its blocks or their other addresses, or "no event"). Larp serves these through its texture registry (texevents.rs, 4,910 lines: 0x230 registry, mip handles, `Host::texture_send` / `object_send`); ours is our own heap re-check. The registry port is not in this hand-back: I_Lim (size), kept in scope, asked of MAX below |
| 13b six refused compute programs | DONE (offline proof), run NOT YET | why: their translation asks WaveSize(64), the 5080 has 32 lanes only (H_Lim of the card for that form; DROP-TRUTH-1 S2). Loss: known-good 164732 drops 329.0 dispatches a frame as "dispatch refused" (MEASURED), incl. CS_DefragHeap 02384a60 every frame and the particle CS_Emit_Dynamic_Model family. Larp builds them (its log on this PC has no "host pipeline: refused", which Larp warns for). Fix under =1: `VICTORY_CODE_SPLICE=1` (Larp by_hash, 02384a60), `VICTORY_OWN_BARRIERS=1` (Larp OWN_BARRIERS, 6b82bc7d), `VICTORY_WAVE_TOO_WIDE=1` (407eca66 / 5e3dd99e / 57f1b81d / ae0deeaf wave-wide, exact). Book test: all six "runs on the 5080 true (expected true)" |
| 13c slot 0x1c8 | DONE (nothing to port) | 0x1c8 = the title's precompiled pipeline-library fast path (graphics; 0x218 is the compute one, which we implement behind VICTORY_DESERIALIZE_COMPUTE). Larp does NOT implement it: E_NOTIMPL, and the title falls back to its create method (Larp device.rs 344-358). The 16 warn lines are one counter's power-of-two samples (calls up to 16,384), not 29 kinds. Warning reworded. Our own fallback observer (DROP-TRUTH-1 S3) needs VICTORY_DROP_REASONS=1: not in 041549, so the fallback rate is Larp's reading for us (U_Lim) |
| 13d the 7 launch conflicts | DONE | sec. 10c |

### 10a. Item 0: the cause in the log and the code
- MEASURED (041549, every `larp path` line after load): `upload memory made 0.00 arenas + 1.00 own (11.485 MB)` AND `written straight ... 1.0 (11.485 MB)` per frame. One announced range of 11.485 MB a frame needed an upload buffer of its own (over 4 MiB, `staging.rs` ARENA_PIECE_MOST).
- CODE (a6aee7e8f `larp_path/feed.rs` `queue`): on a cut that wanted memory, the range was written STRAIGHT into the fed buffer (mapped card memory the lists already submitted were reading) and the want was kept; `make_wanted` made the own buffer later and `cut_from` gave it to the NEXT range, whatever its size. So every frame the big range went straight: lists of frame N read frame N+1's bytes over 11.5 MB of the heap (CP-A25: a title write must be visible only to GPU work submitted after it; broken). Bone / instance data from the next frame stretches hair into spikes; exposure / lighting constants from another frame black out or blow out the frame (GUESS for which bytes; the range is the same every frame).
- Larp's code (heapfeed.rs `written`, 520-575): drop the lock, make the memory, cut the SAME range again; never written straight. Ported as such (`queue` loops; `made` local to the range). Straight only if no upload memory can be made at all (said once).
- Also `unaccounted` (+-1 in 041549/041340) now counted at the outcome, so it cannot straddle a window.
- What MAX's ON run reads: `written straight ... 0.0 (0.000 MB)`, `upload memory made ... own` > 0 with `SENT` MB up by ~11.5; then the picture (30-frame sheets + blink). If the picture still flashes with straight 0.0: the next suspects are the Larp-valued slice switches of sec. 8d (one-launch live plan there, on the ON config).

### 10b. The configuration differences, 164732 (known good) -> 041549 (from `session_start.py --env`)
Total differing switches: 55
| # | switch | 164732 (good) | 041549 | class and what =1 does |
|---|---|---|---|---|
| 1 | `AMBIENT_HOST_RAYS` | `unset` | `yield` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 2 | `ASK_EARLY` | `2` | `0` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 3 | `CAMERA_KEEP` | `unset` | `off` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 4 | `COPYBACK_DECLARED` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 5 | `COPY_MAPPED_DIRECT` | `unset` | `1` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 6 | `DESC_MIRROR` | `unset` | `larpbind` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 7 | `DROP_REASONS` | `1` | `unset` | not picture: observer (no picture) |
| 8 | `FINALS` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 9 | `FINALS_PARTLY` | `unset` | `larp` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 10 | `FRONT_SUM` | `unset` | `1` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 11 | `HEAPFEED` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 12 | `HEAPFEED_FROM` | `unset` | `larp` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 13 | `HEAP_HOOKS` | `0` | `check` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 14 | `HEAP_HOOKS_CATCH` | `0` | `unset` | not picture: observer (no picture) |
| 15 | `HEAP_NO_STEPS` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 16 | `HEAP_NO_STEPS_CARD2` | `unset` | `hull` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 17 | `HEAP_SETTERS_WAIT` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 18 | `LARP_PATH` | `unset` | `1` | not picture: the path itself |
| 19 | `LARP_PIECES` | `unset` | `liveplus` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 20 | `LARP_PIECES_ALIAS` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 21 | `LARP_PIECES_ASKS` | `unset` | `cached` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 22 | `LARP_PIECES_ONE_COPY` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 23 | `LARP_PIECES_RESEND` | `unset` | `larp` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 24 | `LARP_PIECES_SIZE` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 25 | `LARP_PIECES_STEPS` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 26 | `LARP_PIECES_TAIL` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 27 | `LARP_READ_RESET` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 28 | `LOG` | `warn,victory_gpu::host=info,victory_g...` | `warn,victory_gpu::host=info,victory_g...` | not picture: log levels |
| 29 | `NARROW_BARRIERS` | `unset` | `groups,place` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 30 | `PIECES` | `unset` | `0` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 31 | `PREP_SPLIT_WHOLE` | `unset` | `1` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 32 | `PROGRAM_REPLACE` | `all` | `002e93a6cc2aa355,02737aba304c298a,07c...` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 33 | `RT_REFLECT_CARRY` | `unset` | `1` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 34 | `RUN_DIR` | `%USERPROFILE%\Documents\Codex\2026-11-1...` | `%USERPROFILE%\Documents\Codex\2026-11-1...` | not picture: run folder |
| 35 | `SENT_OVER_BACK` | `unset` | `0` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 36 | `SKIP_VIEW_ASK` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 37 | `SUBRENDER` | `unset` | `8` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 38 | `TABLES_ALIGN` | `unset` | `0` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 39 | `TABLES_FED` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 40 | `TABLES_KEEP` | `unset` | `keep` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 41 | `TABLES_OURS` | `unset` | `fed` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 42 | `TABLES_UNANNOUNCED` | `unset` | `fed` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 43 | `TABLE_LISTS` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 44 | `TEX_EVENTS` | `unset` | `larp` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 45 | `TITLE_CORES` | `unset` | `fast` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 46 | `TWIN_IN_ASK` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 47 | `UPLOADED` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 48 | `UPLOADED_BORROWED` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 49 | `UPLOADED_REGISTER` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 50 | `UPLOADED_TAKE` | `unset` | `journal` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 51 | `WATCH_CENSUS` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |
| 52 | `WATCH_SHARE` | `check` | `unset` | not picture: observer (no picture) |
| 53 | `WATER_TURQ` | `unset` | `local` | OURS, can change the picture: held at the known-good value by `KNOWN_GOOD` |
| 54 | `WAVE_WIDE_ONLY` | `6871d6e4b3ac9a10,926c46bab3b86bd6,a10...` | `6871d6e4b3ac9a10,926c46bab3b86bd6,a10...` | OURS (a shader fix, +71883e40620a567a): kept (user rule: our shader fixes are ours); named |
| 55 | `WCHEAP` | `unset` | `1` | Larp's (a slice of the path): held at Larp's value by `TABLE` |

(MAX counted 56: the 56th is in the consumed configuration only, the path's start overrides, sec. 10c.)

### 10c. Item 13d: the 7 overrides in 041549, and the profile lines that match
`VICTORY_HEAP_HOOKS=check -> 0`, `VICTORY_TWIN_AHEAD=1 -> 0`, `VICTORY_TWIN_BESIDE=1 -> 0`, `VICTORY_STALE_SCAN=1 -> 0`, `VICTORY_TABLES_KEEP=keep -> count`, `VICTORY_UPLOADED_TAKE=journal -> whole`, `VICTORY_WATCH_CENSUS=1 -> 0`. Profile lines for `profile-larppath.txt` (MAX's file, not edited here) so =1 overrides nothing:
```
VICTORY_HEAP_HOOKS=0
VICTORY_TWIN_AHEAD=0
VICTORY_TWIN_BESIDE=0
VICTORY_STALE_SCAN=0
VICTORY_TABLES_KEEP=count
VICTORY_UPLOADED_TAKE=whole
VICTORY_WATCH_CENSUS=0
VICTORY_CODE_SPLICE=1
VICTORY_OWN_BARRIERS=1
VICTORY_WAVE_TOO_WIDE=1
VICTORY_PROGRAM_REPLACE=all
```
and remove: `VICTORY_AMBIENT_HOST_RAYS`, `VICTORY_RT_REFLECT_CARRY`, `VICTORY_SUBRENDER`, `VICTORY_WATER_TURQ`, `VICTORY_CAMERA_KEEP`, `VICTORY_NARROW_BARRIERS`, `VICTORY_COPY_MAPPED_DIRECT`, `VICTORY_FRONT_SUM`, `VICTORY_PREP_SPLIT_WHOLE`, `VICTORY_TITLE_CORES` (all held unset by =1 anyway; `VICTORY_LARP_PATH_ALLOW=<names>` lets any through). The three 13b switches change the translator key: the first launch translates cold (leave load time out of timings).

### 10d. Item 13a detail
Textures in 041549 (MEASURED, warn lines): 0xc928f6000 352,256 B (10; its blocks shown at 4 other addresses), 0x730d30000 45,056 B (10; 1), 0xc60940000 90,112 B (6; 0), 0xc45780000 / 0x743e40000 196,608 B, 0x71fbc0000 / 0x71fb80000 176,128 B (2 each; 3), 0x7c1cc0000 (1). Known-good 164732: 0xd614a0000 55,552 B (63) and its neighbours. Writers: U_Lim until the next ON run prints `writer=`. Texture events themselves are fine (041549: textures found written 6.29 a frame = reported by an event 6.29, unaccounted 0); these are the OTHER population (picked by index from the view heap, our heap re-check in draw.rs ~4423), which no event gate serves. Larp's route for them is its texture registry; asked of MAX: a dedicated port task for texevents.rs (Larp a8d0dee, 4,910 lines + its hooks), or approval to keep our re-check (the warning = the re-check working, a texture 1-4 frames late).

### 10e. Item 12: re-estimate (GUESS until the ON run)
Copies a frame: fed heap ~17-19 MB queued as today, the 11.5 MB moves from straight into the queue (so SENT ~28 MB, written straight 0); card copies 19.6 MB -> ~6 MB? (the 10.8 MB of whole takes become owned uploads at closes, still bytes; refusals 4.4 MB stay on the old path). Askings: down by the ranges owned copies no longer put in the hull, GUESS 177 -> 120-140 a frame; Larp's ~10 needs the "no object of the class" 409.6 refreshes and the fills 4,548 a frame (CPU fills of lists, 2.6 MB) on Larp's routes too. Preparing: GUESS 15-19 ms. Larp's 3-7 ms / 0.4 MB is NOT reached by this hand-back.

### 10f. Launch line for MAX
`Play-larppath.cmd` as before (VICTORY_LARP_PATH=1) on the train's exe; recorder on; read `written straight` = 0.0, `host pipeline refused` = 0 lines, `dispatch refused` 0 (with VICTORY_DROP_REASONS=1 if wanted: observer only), the `writer=` field of any texture warning, `ASKINGS` / `REFRESH ASKS` in the larp path line; then the picture sheets.

### Sources (resumed part)
graphify-code: asked (heapfeed / bink / texture-event queries; `explain` for symbols not in the snapshot fell back to the worktree). graphify-notes: not asked by tool; WORKBOARD and notes grepped for the six hashes (found DROP-TRUTH-1, OWN-BARRIERS-1). graphify-kit: not asked (no title-visible rule changes beyond CP-A25, which the fix restores). Exa: not used (Larp's source, our logs and the book test answered).

## 11. RE-OPENED 04:4x (MAX): items 10-12 at Larp's speed under =1, second commit on c4c6a5b06

Run read: 20261208-044030 (MAX's ON run of c4c6a5b06, exe d7489ac1f), its `larp path` line at 02:45 (MEASURED unless marked).

### 11.0 Answers
| item | status | what |
|---|---|---|
| forced set | DONE | VICTORY_CAMERA_KEEP, VICTORY_RT_REFLECT_CARRY, VICTORY_NARROW_BARRIERS removed from KNOWN_GOOD (MAX 04:4x: not prepare-path switches); test checks they are free under =1 |
| (a) 409.6 "no object" refreshes | DONE (route) / U_Lim (which memory) | In 044030 the population is now 426.4 card copies a frame, 2.870 MB, 1.388 ms (was 831.7 / 19.6 MB in 041549). Ported Larp's alias-pool ownership (regions.rs 107-155, 448, 775-841: POOL = 0x2040_2000 / 0x23 / 0x2404, one pool at a time, ours cut over it) as `larp_path::regions`, hooked from our XMemVirtualAlloc (both the plain path and the twin heap's). Under =1 a copy wholly in the pool is never refreshed and takes no step (Larp `Plan::Owned`, shadow.rs 4504; `refresh` 1846-1856 -> `owned_use`). Every remaining "no object" refresh is now named by the plan Larp's lookup gives its memory (pool / taken / fed / pieces / graphics heap outside the fed range / wc pages / coherent pages / other = Larp `Plan::Mirrored`, which Larp also refreshes under the one asking). Which of the 426 are the pool is not in any log yet (U_Lim: no pool line before this commit); the next ON run's `REFRESHES NO OBJECT OF THE CLASS HOLDS` clause answers it. |
| (b) 4,148 CPU fills | DONE (named, Larp's kinds) / I_Lim (85.5 a frame) | The population counted every `Step::Fill` (table constants are only 156.4 of them: 69.7 outside the fed range + 85.5 not on 256 bytes, one-owner-heap line). Larp fills exactly four kinds (host.rs 3712 StepFrom: FillTable draw.rs 1582, FillRoot 1890, FillUpload 2258, FillFootprint list.rs 1345); our fill sites are now counted by those kinds (lists stages' constants outside the heap view = Larp's FillTable via list_entry; table views of stages on our translation; root views off 256; footprints) + host RT (ours named). Fills Larp would not make: the 85.5 table views not on 256 bytes inside the fed range (Larp reads them in the heap view, `Constants::InHeap`; our shader fixes' translation does not read the heap view; TABLES_ALIGN, our re-derivation, is refused under the path) = I_Lim, and host RT's (ours, not Larp's memory path). |
| (c) askings 243.7 -> ~10 | DONE (Larp's inputs) / GUESS (count) | The ranges handed to ask_ahead / ask_rest were Larp's never-asked copies: 25,897 steps a frame over the fed buffer (25,445 MB asked) and 11,453 over piece slots (2.6 TB asked). Larp only holds both (shadow.rs 1846-1856, `owned_use` 1879-1918): ported, they now take no step and nothing of them is asked (rows "the fed buffer, only held", "slots of piece numbers, only held", and the pool). Our ask_ahead / ask_once grouping is Larp's already (watch.rs 66-131: 8 MB gap, 1 GB max; 257-310 ask_once + ask_once_uncovered). The unlabelled askings (0.9-1.7 a frame, 18-38 in the window) are named: Darner's reset-behind helper -> "fast-ask helper ask_run"; the three find-only probes -> "probe without reset"; `Tracked::take` (descriptor heap records), the ARCH-2 journal stamp and texture guard arming get rows of their own. Rows of ours that ask under =1: heap twin sync 1.4-1.8, RT directory (memory.rs) 2.4-2.8 a frame: both remain ours by name (heap parts a+b route; host RT), not 0 (I_Lim, asked below). Count after the change: GUESS 20-60 a frame (the card copies' 10,083 steps remain, as Larp's mirrored copies); the next ON run measures it. |
| (d) re-estimate | GUESS | see 11.2 |

### 11.1 What MAX's run showed that is Larp's own route, not ours
- FED HEAP queued 30.1 MB / 23,230 announcements a frame, taken 10.4 ms; SENT 39.5 MB, 6.5 ms on the submitting thread. The event kinds are Larp's (heapfeed.rs 66-96: write-back, transient release, transient kick, record pool, draw records, table fills, instance blocks); 15.8 MB are write-backs and 11.2 MB transient releases. This volume is Larp's delivery itself; MAX's 0.4 MB copy target cannot include it (GUESS: Larp's figure counts shadow refreshes only). Taking 30 MB from write-combined title memory at ~3 MB/ms is the cost of reading WC memory on the CPU (U_Lim whether Larp measures the same on this PC; no Larp run of ours).
- Buffer objects' own copies: write-lock closes 63.8 a frame, 10.8 MB, 1.9 ms = Larp bufobj (whole object at each close, bufobj.rs 19-37).

### 11.2 Re-estimate per stage (GUESS, from 044030 minus what this commit removes)
| stage | 044030 MEASURED | after this commit (GUESS) |
|---|---|---|
| askings | 241.7 / 7.25 ms | 20-60 / 1.5-3 ms (fed + pieces steps gone) |
| refresh steps (list work, not copies) | 51,446 | ~14,000 (card copies 10,083 + owned held 4,002) |
| card copies' refreshes | 426 / 2.87 MB / 1.39 ms | same or less (pool part gone; size U_Lim) |
| feed (Larp's) | 30 MB taken 10.4 ms + 6.5 ms send | same (Larp's route) |
| own copies at closes (Larp's) | 10.8 MB / 1.9 ms | same |
| CPU fills | 4,148 / 2.29 MB / ~0 ms counted | same, now named by kind |
Preparing 17-19 ms -> GUESS 12-15 ms. Larp's 3-7 ms is NOT reached by this commit: the feed's 10.4 ms taking + 6.5 ms sending is the largest stage and it is Larp's own route (U_Lim why Larp's is cheaper here: needs Larp's own numbers for the same scene; I_Lim candidates: take the announced bytes on the announcing thread as Larp does (heapfeed.rs 505-575 `written` copies at the announcement), not at the queue).

### 11.3 Contract
Pool: LD-A1 not kept for pool bytes in title memory (no refresh from it, as Larp); title-behaviour rule (no CPU access of pool resources), Larp's reading of the title; no observer of ours yet (NOT OBSERVED). Only-held fed / pieces: their bytes reach the card by the feed's queued copies (CP-A25 kept by the feed) and by the piece model; the list still holds the copy and the card plan counts the read (`note_kept_read`, the route HEAP_NO_STEPS_CARD2=hull already used).

### 11.4 Sources
graphify-code: queried (alias pool / owned copy / regions; it found gpuowned.rs, SEMANTIC-OWN-1, which is the observer-only class, not Larp's pool route). graphify-notes / WORKBOARD: grepped (COPY-REGRESS-1 borrowed creations, 1,274 of 1,305 refused). graphify-kit: not asked (no new title-visible rule; LD-A1 / CP-A25 as in 10). Exa: not used (no driver question).

## 12. CONTINUED 05:xx (MAX steer after 2c31a79e0): items 1-5, third stage on max/larp-path
Larp = gamingwithhomie/larp, GPL-3.0-or-later, larp-scout a8d0dee (`crates/larp-gpu/src`). Each item is DONE or BLOCKED with a label.

| # | item | status | what / evidence |
|---|---|---|---|
| 1 | hair strand (fixed arc, 044030 60 s) | DONE (port); picture U_Lim until MAX's ON run | POPULATION (MEASURED, 044030 wcheap line): taken write-combined-heap buffers, the GPU-written buffers (now 3,259 taken, 308 MB). Shader writes over them were 265.5 MB a frame, and 261.2 MB of that was declared because "another copy holds them": several of our copies (nested title buffers or windows) hold the same taken bytes. The card writes one of them, and the others are refreshed from title memory, whose bytes are older than the card's (copy-back is later or none). A reader through another view sees a stale state, e.g. a strand frozen in an old pose (GUESS: this is the arc; the hair strands are a compute-written buffer of this class). LARP DELIVERS IT DIFFERENTLY: a taken buffer has ONE owned copy (`owned_copy` shadow.rs 2016-2050, `shadow.taken`; `lookup` Plan::Owned 4454-4504). It is only held at refresh (`refresh`/`owned_use` 1846-1918), and its GPU writes are never declared. At each write-lock close the whole buffer goes up from title memory (wcheap.rs `unlocking` 787-800 -> shadow.rs `taken_written` 3687-3711), and the copy leaves the table at release (`let_go_taken` 3738). PORTED under `VICTORY_LARP_PATH=1` with `VICTORY_WCHEAP` on (forced by the path): `shadow::taken_lookup` (one copy per taken buffer, made at the first ask with a first whole upload by `feed::queue_owned`), `Shadow::taken_copy`, refresh = held (step row "taken buffers' own copies, only held"), `gpu_writes` = kept in the copy, `update_inner` = 0, `wcheap::unlocking` close -> `shadow::taken_written`, `wcheap::released` -> `shadow::let_go_taken`. Asks across a taken buffer's edge stay windows as before and are counted (Larp `window_over_taken`). Line: TAKEN BUFFERS' OWN COPIES clause. Order differs from Larp: our fed-heap and twin lookups come before this one, while Larp's Owned comes before Fed. Taken buffers lie in the write-combined heap, not the graphics heap (GUESS; the "asks across" counter and the hair sheet will show it). Test `a_taken_buffer_has_one_copy_title_memory_never_refreshes_as_in_larp` (MUST FAIL with LARP_PATH_MUSTFAIL=1). Drops: 82-84 draws a frame without a host pipeline vs 489-570 in known-good 164732 with normal hair, so the drops are not the cause (MEASURED). |
| 2 | fed-heap delivery 30 MB, 10.4 + 6.5 ms | DONE (take: already Larp's; send: batching ported); BLOCKED I_Lim (copy queue) | Taking at the announcement on the announcing title thread is already Larp's `written` route (heapfeed.rs 480-575): ours is heapfeed `written` -> `Feed::take` -> `larp_path::feed::queue`, called from heap_events.rs 3028/3212/3271/3298. So the 10.4 ms is title-thread time, not the submitting thread's (CODE). The send (6.5 ms, submitting thread): Larp's `LARP_OPT_COPY_BATCH` (host.rs 7244-7330, default on) is ported. It sorts each run by (to, from, at), joins contiguous copies into one CopyBufferRegion, and records all runs in ONE list with a global COPY_DEST->COPY_DEST barrier (ID3D12GraphicsCommandList7) between runs, falling back per run when List7 is absent. Counted: "copy commands recorded after joining", "sends as one list". Test `contiguous_feed_copies_are_joined_as_larp_joins_them` (must-fail). NOT ported: Larp sends on the ASYNC COPY QUEUE with a fence the direct queue waits on (`copy_send`, docs/faq.md). Ours records on the direct queue ahead of the submission, which gives the order for free (I_Lim: a copy queue + fence wait per submission is the next step, at the cost of one cross-queue wait per submission). Larp's own numbers: the larp-scout tree logs none per frame (only docs/environment-variables.md:133 for the switch), so no comparison is possible (U_Lim). |
| 3 | 85.5 table fills a frame not on 256 bytes | BLOCKED U_Lim (ids need one ON run) | A per-program census is added: `larp_path::table_fill_program(program, off256)`, with the program hash set per stage in draw.rs (thread-local STAGE_PROGRAM). The line names the top 16 programs with their `progreplace::covering_live` fix or "none". Rule (Larp draw.rs 1470-1585): a fed table on 256 is read in place; one off 256 that is not in the heap view is filled, as Larp fills it too. So a program WITHOUT a fix of ours = Larp's translation = Larp reads it in the heap view (lists), and its fill is ours to remove. A program WITH a fix = our translation, so the fill stays (I_Lim, named per program). The split comes from the next ON run's line ("TABLE FILLS NOT ON 256 BY PROGRAM"). |
| 4 | twin sync + RT directory through the one asking (MAX decision) | DONE (code); residual MEASURED next run | heap_twin.rs `sync_run_with`: under the path with ask-twin on, a kernel sync with no standing asking is not made. It is left to the submission's own sync under its one asking (C::TwinLeftToAsking; callers already treat None as "synced next time", sync_twin counts Unanswered). memory.rs (RT directory) `possible()`/`bring()` answer from the standing asking first (`watch::asked`) and ask the kernel only where it does not cover. Target "ours by name" = 0: the twin row should reach 0; the RT directory's residual (ranges the asking's journal does not cover) is counted, not assumed 0. |
| 5 | re-estimate per stage | GUESS | see 12.1 |

### 12.1 Re-estimate after this stage (GUESS; base 044030 MEASURED)
| stage | 044030 | after 2c31a79e0 + this stage (GUESS) |
|---|---|---|
| askings | 241.7 / 7.25 ms | 15-50 / 1-2.5 ms (fed + pieces + pool steps gone, twin 1.8 -> 0, RT directory mostly from the asking) |
| refresh steps | 51,446 | ~12,000 (card copies + held rows; taken copies now held) |
| shader-write snapshots/compares over taken buffers | 261 MB declared a frame | ~0 (kept in their own copy) - the largest single change of this stage (GUESS 1-3 ms of snapshot/compare/landing work) |
| feed take (title threads) | 10.4 ms | same (Larp's route; not on the submitting thread) |
| feed send (submitting thread) | 6.5 ms, 13,919 copies in 22.6 runs | 2-4 ms (joined commands, one list; GUESS) |
| own copies at closes | 10.8 MB / 1.9 ms | + taken closes (8.9 a frame, whole buffers; size U_Lim, could be large: watch "AND TAKEN BUFFERS' OWN COPIES" MB) |
| table fills off 256 | 85.5 | 0 for programs without a fix of ours (after the census run) |
Preparing 17-19 ms -> GUESS 10-14 ms. Risk to watch: the whole-buffer upload at a taken close (Larp's rule) can be large for big taken buffers. The line's MB shows it.

### 12.2 Contract
Taken copies: LD-A1 (one copy) is not kept for taken bytes in title memory, the same as WCHEAP=1 already did (sec. WCHEAP-PORT-1). This rests on the title rule (no CPU read of taken buffers), and its observer is wcheap's check (read locks 0, changed bytes 0, positive control 267 of 267 in 044030: MEASURED). CP-A25 is kept: a write lock's bytes go up whole ahead of the next submission. Copy batching: the order of copies to the same bytes is kept (sort is stable within (to, from, at); runs stay ordered with a barrier between). Twin / RT directory: the asking's journal is the same source the submission's sync uses, so the order is unchanged (SILENT on timing; nothing title-visible).

### 12.3 Sources
graphify-code: queried (wcheap taken / shadow refresh / lookup); found shadow.rs lookup_rest, owned_object_lookup, wcheap_declare, others_hold. Larp source read: shadow.rs 1846-1918, 2016-2050, 3682-3711, 4384-4540; wcheap.rs 745-842. Run log 044030 read (wcheap line, larp path line). graphify-kit: not asked (no new title-visible rule; LD-A1 / CP-A25 as in sec. 11). Exa: not used (no driver question; the List7 global barrier is the same API Larp uses).

## 13. Item 2b (MAX 05:1x: the copy queue is not an exclusion): stage 4 b7c3b7e60
DONE (port). Larp, larp-scout a8d0dee, larp-gpu host.rs:
- Larp's copy queue and fence (Host fields 93-103, made at 2180-2184) are now `feed::CopyQueue`, made at the first send.
- Copy lists are COPY type (`copy_list`), with their own pool, reused once their submission has finished.
- `copy_send_refs` 7244-7373 records on that queue: joined copies, one list, a global COPY_DEST barrier between runs.
- `behind_copies` 7386-7415: the fence is signalled behind each send, and the submission's queue is told to Wait for that value unless the fence is already there. It is called right before the submission's lists, as Larp does at 10103 and 10180.
- As in Larp, the copies do not wait for lists sent before.
- `VICTORY_LARP_COPY_QUEUE=0` (launch) keeps stage 1's direct-queue route as the fallback. The default under =1 is the copy queue.
- New on the line: sends on the copy queue, submissions behind it, queue waits put, order lost (must be 0). The copy queue gets no cardzones brackets, because that ring belongs to another queue, so its card time is not split out (I_Lim).

Test: `the_submission_reads_what_larps_copy_queue_copied_behind_its_fence`, on a real device (the 5080). 1 MiB is copied on the feed's copy queue, `behind_copies` runs, then a list on another direct queue reads it back: all bytes are right. MUST FAIL with LARP_PATH_MUSTFAIL=1, and it does. Totals: 20/0, must-fail 5 FAILED, check 0.

Contract (graphify-kit asked: queue Wait / ExecuteCommandLists pages; rules from docs\contracts):
- CP-A25 duty KEPT. A submission reads everything the title wrote before its submit call: the bytes are taken at the announcement, and the submission's queue waits on the copy fence before its lists.
- CP-A25 freedom ("the title's next bytes may replace ours only once every reader has read"). On the direct queue this was given by queue order, which was stricter than needed. Now it rests on GX-A10 (ordering statement 4): the title reuses memory only after it has crossed a fence placed after the GPU's last access.
- That holds as long as our fence signals mean the host work is done. CONDITION, NOT OBSERVED by a counter of ours. A tear in fed bytes read by lists in flight (item 0's look) would be its sign; `VICTORY_LARP_COPY_QUEUE=0` is the A/B.
- CP-A6 kept: the layer removes ordering of its own and adds none the title lacks.

Expected: the 6.5 ms send leaves the submitting thread's queue. What remains on the thread is recording plus one Signal and one Wait (GUESS 1-2 ms after the joining of stage 3). Card side: the copies overlap the previous submission's lists (GUESS: fewer card ms fed late).

## 14. Stage 5 (MAX 05:3x after run 20261208-051923; supervisor RESTART item 4)
Each item below is DONE, or BLOCKED with its label and evidence.

### 14.1 RT directory through the submission's one asking (supervisor item 4; target "ours by name" 0): DONE in code
In run 051923, "point: memory.rs (RT directory)" was 3.5 askings a frame (0.342 ms): the separate kernel asking the stage-3 hand-back kept. It is gone under =1:
- `Memory::possible` no longer asks the kernel under =1.
- `bring` queues its pages.
- `bring_at_submission` (called from `ready`) hands their spans to the host's gather (`memory::spans_for_ask`, host.rs, beside the twin spans), so the submission's one asking covers them.
- It brings them with `HostList::defer_host_read`, at submission, under that asking. `bring_now` answers only from `watch::asked`. A page the asking does not hold is taken whole, with no kernel call, and counted: "RT directory pages brought at the submission under its one asking N (of them not held by it, taken whole, no kernel asking M)".
- Expected: the memory.rs row is 0.
- Contract: CP-A25 kept. The pages are read at submission, after every title write before the submit call, which the asking saw.

### 14.2 Dropped draws 210-231 a frame: cause found, NOT a fault of =1 or the forced set
The line "drops by reason, per frame" in 051923: `total 224.2: dispatch builder-off 224.2`, and the same in every window. These are the title's ray-tracing structure-builder dispatches. They are skipped by design (draw.rs `dispatch_inner`, `pipeline::builder_runs()` false: `VICTORY_BVH_BUILDER` is unset, and host RT `shadow` builds natively).
- The count follows the scene: 044030 has 9.5-296.7 a frame.
- Known-good 20261207-164732 (=0, old path) has 90-1,364 a frame of exactly this reason.
- `larp_path` never sets `VICTORY_BVH_BUILDER`.
- The sample-mask twins are made: "draws under a sample mask 57.0 = with the twin 57.0 + twin not made 0.0". The "drop reasons sample" lines MAX saw are samples of draws RUN with the twin, not of drops.
- Nothing to fix in the path. The frame line's wording ("without a host pipeline") is what misleads.

### 14.3 Taken buffers' own copies made 0.00: why, and fixed
Why: `lookup` asked Larp's pieces, the fed buffer and the twin BEFORE the taken check, which sat in `lookup_rest`. Every ask inside a taken buffer was answered earlier, so `taken_lookup` was never reached ("asks across edge" was 0 too).
Larp orders `Plan::Owned` before `Plan::Fed` (shadow.rs 4454-4504). The taken check is now first in `lookup`. Counted: asks that Larp's pieces / the fed heap would have held (two rows), so the next ON run shows which route had them.

### 14.4 ASKINGS: ask_rest 175 lone ranges a frame (3.6 ms): why. Covering them in fewer kernel calls is BLOCKED (I_Lim / U_Lim), asked of MAX
Why: there are 21.4 submissions a frame (the line's own count), so this is 8.2 lone ranges and 4.7 ask_ahead runs per submission. The submission already makes ONE asking (`ask_once` = `ask_ahead` + `ask_rest`, Larp watch.rs 257-310 line for line). A "lone range" is a refreshed range more than 8 MiB (AHEAD_GAP, Larp's value) from every other range of the submission.
Larp's `ask_ahead` asks such a span by itself as well, through `ask_run` with one piece. The kernel calls are the same in number: one per joined run.
- I_Lim: one GetWriteWatch call answers for one allocation region only (our `reset_now`: "joined across what is not one reservation after all: each range alone"). Joining across the gap walks the pages between, at 2.5 µs/MB (MEASURED, watch.rs `ask_tight` doc). At about 20 µs a call (MEASURED here: 3.59 ms / 175), break-even is 8 MiB, which is the gap in force.
- U_Lim: an ask_rest call costs about 20 µs and an ask_ahead call about 6 µs (0.612 ms / 100.9). Where the extra 14 µs goes (the walk of large hulls, or `Asking::hold_spans` over all the submission's ranges, which Larp does not take) is not measured.
- "Larp ~10 askings" was a GUESS (note sec. 11), never measured. At 21 submissions a frame Larp would make at least 21.
- Routes that would cut the count, for MAX to decide: fewer submissions (VICTORY_MERGE_SUBMISSIONS); or owning the lone populations (which ones is U_Lim: the line has no per-population split of ask_rest).

### 14.5 Fed clause
- "unaccounted 1" (must be 0): DONE. The value came from three counters swapped one at a time; a `queue` call that fell between the swaps showed as ±1.
  - Now every `queue` call tells its outcome once (`feed::Told`: queued / straight), and a call that returns without one counts `Untold`.
  - announced = queued + straight + untold, and unaccounted = untold: exact.
  - Test `a_feed_call_that_tells_no_outcome_is_the_lines_unaccounted_exactly` (must-fail under LARP_PATH_MUSTFAIL).
- "steps over the fed range 0.5" (0.000 MB): DONE in code, U_Lim on the cause.
  - The fed lookup verdicts show 0 across the edge and 0 outside, so the stepping copies did not come through `fed_lookup`.
  - Cause GUESS: copies of registered buffers made before the fed buffer existed. Larp has none, because its heap is fed from its making.
  - Fix: when the fed buffer is made under =1, those copies are let go at the next line (`shadow::let_go_inside_fed`; buffer objects keep theirs; done on the submitting thread, where no lookup holds the table).
  - Line: "copies inside the fed range made before its buffer, let go (run) N".
  - Any step left over the fed range logs ONE warning with the copy, the range and the caller (`#[track_caller]`), so the next ON run names it.

### 14.6 Item 3: the fill for the 10 programs marked "none": DONE in code
Why they kept the fill: run 051923's TABLE-LISTS line says OLD PATH 93.0 = "our shader fix" 93.0. All 10 were kept in the old form by `table_lists::ours_of`, through a fix of ours INSIDE the translator, not by the host's covering_live. The ten are compute programs: 6d7fe7745ab9c6d8 is a reflection-site program and f607780aa8e502d0 is the water/tile one; SKY-LDS is the likely reason for most.
Fix:
- Under =1 (`larp_path::lists_over_ours`), the lists form is laid over the translator's own fixes: RT sites, Larp's resolve rules, SKY-LDS, the water tile.
- The fix is still applied in the same translation (the rewrites are keyed by the container, not by the lists switch). Only the tables are read as Larp reads them, so their constants are read in place and not filled.
- Host replacements (covering_live) and the wave-listed programs keep the old form and their fill, as MAX asked: WAVE_PAIRS_ONLY be6ce5d849d51127 / 922e1d0ee1e19a85, RT_WAVE_WIDE a53a7977fe762268 / 0a5d4f9047b3dce4, WAVE_WIDE_ONLY 2cc4c197ee29e291 / 71883e40620a567a.
- If the lists form refuses, the old form is used (counted "refused").
- The cache key has its own "over-ours:" part, so no old cached translation is served.
- The fill-programs census now prints why each program kept the old form ("kept our form because: ...", or "LISTS LAID OVER").
- Test `lists_are_laid_over_our_translator_fixes_only` (shader; must-fail under TABLE_LISTS_MUSTFAIL).
USER RULE (12-07 20:48, "our shader fixes are our shader fixes no other fork can touch it"): our fixes are kept, combined with Larp's table reads, not replaced. MAX should confirm this reading.
RISK: the RT site program's host bindings with the lists form are not checked by any test. The picture check covers reflections.

## 15. Resumed 06:0x (acct 5) after the 05:56 limit: MAX 05:5x (A)/(B) + MAX 06:1x blue fog
Ported from Larp (gamingwithhomie/larp, GPL-3.0-or-later; larp-scout a8d0dee). Commit 71cc1ee8f on max/larp-path (queued 06:21), then the (A) test commit (see the WORKBOARD line).

### 15.0 Blue fog (run 20261208-060859): item 3 off by default; what item 3 touched
- `VICTORY_LARP_LISTS_OVER_OURS=1` (launch) turns item 3 on. It is OFF by default under `VICTORY_LARP_PATH=1`, so the shader cache key is the 15654cdc6 one again. The copy queue's fallback is `VICTORY_LARP_COPY_QUEUE=0` (default on). The start line logs both states.
- What item 3 moved, 051923 -> 060859 (TABLE-LISTS OLD PATH 93.0 -> 35.0):
  - 7 `CS_RaytracingResolve_*` (resolve rules): a1266cc7391ae0d6, 0ae69044bfd15035, a73284b60aa303ed, 4e69dc8770bf27fc, f018c205b5199d39, 203f78efece5bbdf, 52ab310c43b9f99c;
  - 3 RT-site programs: f607780aa8e502d0 `CS_IrradianceCache_ShadowTrace_WithFar`, 0873f80dd84a3c5c `CS_RaytraceShadows_Mixed`, 6d7fe7745ab9c6d8 `CS_RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar`.
  - None of them is a sky, fog or volumetric program. The water tile (1aa247ed3653b616 `CS_TransmissionVolumetrics_GenerateTiles`) and SKY-LDS (a1bf269d5b19f025 `CS_SortRayTiles`) had no fill off 256, so they were not in that list. (Correction to 14.6: f607780aa8e502d0 is the irradiance cache's shadow trace, not the water tile.)
- Test (A) below shows item 3's TRANSLATION is right: every fix's lowering is identical with and without the lists, and only the table reads differ. If item 3 is the fog's cause, the cause is at run time: these programs' constants are read in place through the lists from title memory / the fed heap instead of our fill. A wrong irradiance cache (an unshadowed, sky-coloured ambient over everything) would fit "a flat blue fog". GUESS, not measured. Suggested bisect: ON config (item 3 off now); if still fogged, add `VICTORY_LARP_COPY_QUEUE=0`; then TEX-LARP.

### 15.1 (A) test per fix family: DONE
`victory-shader emit::lists_over_fixes_tests` (new). It uses 19 of the title's programs from `known-shaders.bin` (cache-0.4.5) and earlier scratch folders: 9 resolve-rule, 8 RT-site, 1 SKY-LDS, 1 water tile. They sit outside the tree: `VICTORY_LISTS_OVER_CONTAINERS`; when unset the test says NOT EXERCISED. Each program goes through the game's whole `translate`, lists off and lists over our fix, as the game translates (`VICTORY_WAVE_SCC=0`, `RT_SITES=host`, `RT_REFLECT=1`, `LDS_LOOP_ATOMICS=1`, `LDS_BOUNDS=1`, 32-lane host). The checks:
1. the program is classified as the family's fix, and the lists are laid over it;
2. the fix's own artefact is identical in both forms: the substituted site program (IR equal), the resolve rules in force and keyed, the SKY-LDS scope, the water tile's rewritten code byte for byte;
3. the host bindings are identical except for t243;
4. the `dxc -dumpbin` bodies are identical instruction for instruction once the table reads are set aside. Table reads are found BY DATA FLOW: handle makings, loads, `getDimensions`, values computed only from those, and index values used only by them.
- Result (06:30, victory-shader 10 passed / 0 failed): resolve_rules 9 programs, rt_sites 8, sky_lds 1, water_tile 1: 0 not as required. Must-fail run (LISTS_OVER_MUSTFAIL=1, rt_sites): FAILED, 16 findings over 8 programs, as required. The Python prototype on the same dumps had all 19 EQUAL; for example 0ae69044bfd15035 matched 45,741 of 45,741 instructions, with 19,471 / 23,711 table-read values.
- What differs is only how constants are read: `cbufferLoadLegacy` rows against Larp's raw list loads, a constant read twice instead of once with its denormal flush and compare, and `getDimensions` on list-made handles.
- MUST FAIL with `LISTS_OVER_MUSTFAIL=1`: the lists-over translation of each site program keeps its walks (our fix dropped).
- A synthetic class test fails if a lane computation changes.

### 15.2 (B) the 175 lone ask_rest ranges
- B1 DONE (code; numbers come with the next =1 run): `larp_path::asks`. A clause on the larp path line: "ASK_REST LONE RANGES BY POPULATION (one kernel call each)".
  - Populations: fed heap / Larp's pieces / taken buffers / alias pool / buffer objects / RT directory / twin (graphics heap outside the fed range) / title private / two-sided card copies / mapped copies / pager windows / copies placed in a heap / other.
  - Each with count, MB, ms, us a call and calls the kernel refused.
  - unaccounted = kernel calls - classified (must be 0).
  - Textures: not an input of the asking (texture copies are not refresh steps; their own askings are census row "point: texture.rs", 0.0 in 051923).
  - Classified after the asking lets go of its holds.
- B2 DONE: how Larp handles each population (file:line in `asks.rs` NAMES).
  - Held / owned, never asked: fed heap (shadow.rs 1903), pieces (1849), taken (2036 / 4504), alias pool (4394, regions.rs 448), buffer objects (4391).
  - Asked: RT directory (memory.rs 202), twin / placed (heapfeed.rs 168), title private / card / mapped (Plan::Mirrored 4400, update 2774), windows (finals.rs 382).
  - Port: our held populations already take no refresh step under =1 (stages 2-3, `Shadow::refresh`). The one asking now also leaves out ranges wholly inside held / owned memory (Larp's gather, host.rs 9799-9836, has none), counted as "LEFT OUT OF THE ASKING AS LARP HOLDS IT".
  - For the populations Larp also asks, Larp asks them the same way, so nothing is left to port there. The split shows how many of the 175 they are.
- B3 DONE: `watch::lone_call_tests::a_lone_kernel_call_against_a_joined_one`, on the real call (`kernel_written` -> GetWriteWatch with reset), real write-watched memory, 30 rounds, debug build:
  - lone call (64 KiB) median 1.00 us;
  - joined call of 8 ranges over 8 MiB 5.70 us (0.71 us a range);
  - one call over 64 ranges' 567 MB hull 166 us (2.60 us a range, 0.293 us a MB).
  - MUST FAIL with `LARP_PATH_MUSTFAIL=1`.
  - So the ~20 us per lone range in the game is NOT the kernel call: the call's floor is ~1 us.
  - The rest is in our path around it: `lowprivate::by_allocation` walking the 32-bit reservation allocation by allocation, the share layer, census, journal noting. U_Lim until the B1 split shows which population carries the cost; title private is the GUESS.
  - Joining past the 8 MiB gap costs 0.29 us a MB walked. At the call's 1 us floor, joining pays only for gaps under ~3.4 MB. At the game's ~20 us a lone range it pays up to ~68 MB, IF those 20 us are per-call overhead. So the join gap is decided by the B1 split, not by this test (U_Lim until then; measured parts are numbers).
- B4: `VICTORY_MERGE_SUBMISSIONS` was not touched.

### 15.3 Taken buffers' own copies "made 0.00" (MAX 06:1x): the route DOES engage
- Run 060859: 13 lines show made 0.12 a frame (about 190 copies over the run). After that, about 9 write-lock closes a frame are "sent up whole" into those copies.
- That count only happens when a copy exists (`shadow::taken_written`, shadow.rs 14877, `Some(true)`).
- Taken buffers are long-lived (3,257 taken, 308 MB, "released 0.0"), so steady state is made 0 and closes sent ~9.
- The overlap counters (pieces / fed 0.0 / 0.0, across an edge 0.1) show no other route held taken memory.
- So "made 0.00" is not a sign that the hair route is off.

### Sources
- graphify-code: ask_rest / kernel_written / GetWriteWatch, and the lookup / bind route for taken buffers.
- graphify-notes: where the title containers are.
- graphify-kit: NOT USED. No title-visible rule changed: the asking's input is ours, and item 3 is now off by default.
- Exa: NOT USED. The kernel call was measured on this PC, not looked up.
- Larp's tree: the file:line citations above, verified at a8d0dee.

## 16. Resumed 06:4x (acct 2) after the 06:33 limit: item 3 ON by default; the twin's fed chunks out of the asking; run 064424's crash
Larp = gamingwithhomie/larp, GPL-3.0-or-later (larp-scout a8d0dee). Commits on max/larp-path: e2d4845d8 (work items 1-2), then a8ba3c8e0 (work item 3).

| # | work item (MAX 06:4x resume brief) | status | evidence |
|---|---|---|---|
| 1 | item 3 ON by default under VICTORY_LARP_PATH=1; VICTORY_LARP_LISTS_OVER_OURS=0 only turns it off; its state on the start line | DONE (e2d4845d8) | `larp_path::lists_over_ours_parse`: unset / anything but `0` = on. The start line (`report_start`) now carries "item 3 ... : ON|off" and the copy queue's state on the one line. Test `lists_over_our_fixes_is_on_under_the_path_and_0_turns_it_off` (MUST FAIL under LARP_PATH_MUSTFAIL, and does). Cause of the fog it was off for: TEX-LARP-1's object_send (TEX-LARP-1.md sec. 4-5), not item 3; test (A) sec. 15.1 shows the translation right. |
| 2 | keep everything else from 71cc1ee8f / 5cf8ecc27 | DONE | no other change; tests below. |
| 3 | read MAX's ON run of the 06:42 train (ask_rest split by population), cut the largest population's lone-range cost Larp's way | DONE in code; the gain is a GUESS until a gameplay ON run | see 16.1-16.3 |

### 16.1 Run 20261208-064424 (0b6f381ff, ON config, item 3 ON per its start line): what it shows (MEASURED)
- It died at 1 m 46 s, still loading: exit 0xC0000005, a write at 0xd2. FED HEAP announced 0.0, 4 submissions a frame, frames ~1 ms. So its split is the loading scene's, not the shop front's.
- ASK_REST LONE RANGES BY POPULATION, 77 lines: 2.3-5.0 a frame, at most 0.243 ms. Largest: **twin (graphics heap outside the fed range)** 3.9 a frame, ~109 MB, 18-23 us a call. Next: title private 1.0, 1.5 MB, ~3 us a call. Every other population 0. Unaccounted 0 on every line. Left out as Larp holds it: 0 (nothing fed yet).
- So a lone call costs by the MB it walks (~0.19 us a MB for the twin's 28 MB calls; ~2 us for 1.5 MB), not by the call (sec. 15.2 B3: the call's floor is 1 us).

### 16.2 The cut: the twin's chunks in the fed range leave the asking (Larp: the fed heap is only held, never asked)
- Why (CODE + 051923, gameplay, MEASURED): `heap_twin::spans_for_ask` gave the submission's one asking the runs of ALL used 2 MiB chunks of the heap (`twinask::used_runs` over `t.used`). The twin's own sync reads only the chunks `synced()` keeps (used and not wholly in the fed range: `heapfeed::leaves_chunk`), and clips its copies with `heapfeed::clip`. In 051923 the fed range is 0x21d00000 + 174 MB, and the sync "left 2,033.6 chunks of 2 MiB to the feed (no kernel asking there)" a frame, i.e. ~87 chunks per sync. Those same chunks were still asked by the submission's asking each time, in one run that straddles the fed edge, so `without_held` (which drops ranges WHOLLY in the fed range) could not leave them out. That is ~174 MB walked per submission (~21 a frame) that nobody reads.
- Larp: the fed heap is only held, never asked (larp-gpu shadow.rs 1903, Plan::Fed). Its title buffers beside the feed are host copies asked by the span of what is refreshed (host.rs 9799-9836; heapfeed.rs 168 `beside`).
- Change (under VICTORY_LARP_PATH=1 only; =0 byte-identical, the closure returns `used` as before): `spans_for_ask` gives only the chunks the sync reads, via `larp_path::asks::twin_chunk_asked(used, used && heapfeed::leaves_chunk(chunk), bytes)`. The sync's standing answer stays covered: it asks `watch::asked(from, to)` over pieces of synced chunks (`pieces(.., synced, ..)`, `sync_bounded`'s touched chunks are synced chunks too), and every synced chunk is still in a run.
- Counted: the ask_rest clause ends with "twin chunks in the fed range (Larp: the fed heap only held, never asked; the twin's sync leaves them to the feed): N (MB)". Positive control in gameplay: N should be ~ the heapfeed line's "twin sync left ... chunks to the feed" over syncs (~87 a submission), not 0. In loading (no fed buffer yet) it is 0 by design.
- Contract: CP-A25 kept. The fed range's bytes reach the card only through the announcements (HEAPFEED-PORT-1 sec. 3), which the asking never fed; the twin never copies those chunks. Nothing title-visible changes (the asking's input is ours). graphify-kit not needed.
- Expected (GUESS): the twin lone calls drop from ~174+ MB to the parts a+b chunks (051923's twin spans ~23 a frame); the asking's ms (ask_rest 3.6 ms in 051923) falls by the share those fed MB had, ~1-3 ms. MEASURED only by the next gameplay ON run (larp path line: the ask_rest clause and ASKINGS ms).
- Test `the_twins_asking_leaves_out_the_fed_chunks_as_larp_never_asks_the_fed_heap`: 8 chunks (3 used outside the fed range, 1 unused, 4 used inside it) -> one run of the 3 synced chunks, each synced chunk covered, the 4 fed chunks counted (8 MB). MUST FAIL with LARP_PATH_MUSTFAIL=1 (the fed chunks back in one straddling run).
- Larp speed (preparing 3-7 ms, copies ~0.4 MB) stays the goal of items 10-12; this cut is part of the asking's share only.

### 16.3 Run 064424's crash: TEX-LARP-1's mip handles reach `texture_at` (not this branch's code; told to MAX at 06:5x)
- Symbolized against builds\integration-0b6f381ff's pdb (exe sha256 0ac0760a... matches the run's build identity): `resource::texture_at` resource.rs:4430 <- `descriptor::host::make_observed_aux` host.rs:6442 <- `HostHeap::make_listed_lux` 4125 <- `draw::State::tables_core` draw.rs:6665 <- `list::thin` recording thread. The line before: "PROT-OWNER: the write watch passes on a store into a read-only page at=0xd2".
- Cause (CODE): TEX-LARP-1 stage 3's `at_handle` (64cedb3b9; mip handles forced on under the path by TEX-LARP-1) returns S_OK with a NULL resource for `AtHandle::Mip`. `texture_at` (a placed view at an address that is a mip handle) trusts S_OK, puts the null into PLACED_TEXTURES and stores through it (`resource(out).host.placed`, null + 0xd2). Larp never sends a mip-handle placed view to `texture_at`: descriptor.rs 921 (`words_for`: `mips::is_handle` -> `mip_words`) and 1569 (`mips::view_of`). That view-side route is missing in our descriptor host. Owner: TEX-LARP-1 (its files; not touched here). Stop-gap: `if made != S_OK || out.is_null() { return None; }` in `texture_at`. Every ON run crashes here until one lands.

### 16.4 Tests (tools\lock, owner LARP-PATH-1)
- e2d4845d8: `cargo test -p victory-gpu --lib -- larp_path lone_call_tests` 24 passed, 0 failed, 1 ignored; must-fail `LARP_PATH_MUSTFAIL=1 ... larp_path` 8 FAILED as required.
- a8ba3c8e0: `cargo test -p victory-gpu --lib -- larp_path lone_call_tests twinask heap_twin` 129 passed, 1 failed (`heap_twin_admission_obeys_effective_late_submission`, pre-existing: it fails the same way in `logssk-kernel-test3.log` before this branch; it does not reach the changed code), 1 ignored (Larp's own D3D12-only staging test); must-fail 9 FAILED as required, among them the new twin test.
- Queued: `merge_train.py add max/larp-path --owner LARP-PATH-1 --switch "VICTORY_LARP_PATH=1"` (a8ba3c8e0). Train not run.

### Sources
- graphify-code: asked (lists_over_ours callers; ask_rest / kernel_written; heap twin spans / sync). Its snapshot predates these symbols, so the worktree was read after it.
- graphify-kit: not used. No title-visible rule changes (the asking's input is ours; item 3's default was decided by MAX on the existing contract rows, sec. 14-15).
- Exa: not used. The run log and Larp's tree answer the question; nothing about this title's memory is on the web.
- Larp's tree: watch.rs 195-330 (ask_once, ask_once_uncovered, ask_kernel), host.rs 9785-9845 (the asking's ranges), heapfeed.rs 140-175 (`beside`), resource.rs 3178-3230 (texture_at), descriptor.rs 910-935 and 1569 (mip-handle views).

## 17. Supervisor RESTART 07:0x (first brief item 2): heap parts a+b and other title memory by Larp's code alone, our twin sync and shadow refresh OFF under =1

Answers first (supervisor's two named parts):
- **Heap parts a+b (graphics heap outside the fed range): DONE in code.** Under `VICTORY_LARP_PATH=1` the heap twin places nothing outside the fed range (`heap_twin::larp_refuses`, in `place` and `place_view`), so those title buffers take host copies, as Larp's buffers beside the feed do (Larp heapfeed.rs 168 `beside`), and those copies are refreshed by Larp's `update` (below). The twin keeps exactly one role: the fed buffer's memory (Larp's fed copy, ONE-OWNER-HEAP-1), filled only by the feed. **The twin sync is OFF**: `sync_with` returns before any sync (the feed's change, `heapfeed::due` -> `feed_tick`, still runs there), `sync_now` refuses (every caller: submissions, `ahead`, the bounded fallback), and the `ahead` thread does nothing. Counted on the line.
- **Other title memory (Larp Plan::Mirrored): DONE in code.** Larp's `Shadow::update` family is ported as `crates/victory-gpu/src/shadow/larp_update.rs` (Larp gamingwithhomie/larp GPL-3.0-or-later, a8d0dee, larp-gpu shadow.rs 2774-3082: `update`, `update_final`, `update_pieces`, `copy_stale_pieces`, `update_free`, `copy_stale`, `copy`; interfaces only adapted, listed in the file header). Both of our refresh routes a host step reaches (`update_finals`, `update_old`; `update_uploaded`'s refusals and journal takes go through them) hand the range to it first (`Shadow::larp_mirrored`). Our "nothing new" pre-checks (`nothing_new`, `nothing_new_snap`: journal, memo, finals, uploaded) answer "ask Larp's update" under the path: Larp has none (its `refresh` only defers the range, shadow.rs 1846-1855). Nothing of ours runs in the refresh: no snapshots, landings, lazy runs, hot sources, resends, epochs, ARCH routes.
- Off switch only: `VICTORY_LARP_MIRRORED=0` (launch; default ON under the path) puts the a8ba3c8e0 state back (twin + our refresh); its state is on the start line. `VICTORY_LARP_PATH=0`: byte-identical old path (every new gate is behind `larp_path::mirrored()`, false off the path).

Sec. 3 STAYS list, corrected: "the heap twin as the fed buffer's memory and its sync of heap parts a+b" and "the shadow refresh of other title memory" are NO LONGER ours under =1. Still ours, named: interfaces; title hooks; our shader fixes; host RT; present/pacing; the twin resource as the fed buffer's memory only (Larp has its own card buffer for the fed copy; ours is the same role in our heap); `Shadow::refresh`'s step accounting and `list.defer_refresh` (Larp's `refresh` -> `defer_refresh`, same shape); `inplace::place_for` (ours, `VICTORY_INPLACE`, default 0, a fallback after the twin at the window and buffer sites) is refused under the path too (Larp has no in-place route; counted "our in-place placements refused").

### 17.1 Accounting (the larp path line, new clause)
"HOST COPIES (Larp Plan::Mirrored) refreshed by Larp's update N + by ours under the path N (must be 0 unless VICTORY_LARP_MIRRORED=0; Larp's: ON|off), our nothing-new pre-checks left to Larp's update N, our in-place placements refused N; heap parts a+b: twin placements refused outside the fed range N (Larp: host copies beside the feed), twin syncs left off N". Positive controls in gameplay: "refreshed by Larp's update" > 0 (every host copy step), "twin syncs left off" ~ host submissions a frame (~21), "twin placements refused" > 0 in loading (heap parts a+b asked for). "by ours" is the violation observer: a refresh that reaches our `update_finals` / `update_old` under the path counts there.

### 17.2 Contract and risk
- CP-A25 kept: every refresh is still made before the lists that read it are sent, asked through the submission's one asking (`watch::writes(.., true)`), as Larp's. Nothing title-visible changes (where the card reads the heap's parts a+b is ours). graphify-kit not needed.
- Risk (GUESS): heap parts a+b move from the twin (card memory) to host copies (upload-heap memory the card reads over PCIe), as in Larp. GPU read cost per draw may rise where those buffers are read heavily; Larp runs this way at 3-7 ms preparing. MEASURED only by the next ON run (frame, GPU busy, copies MB on the line). If the picture or GPU time regresses, `VICTORY_LARP_MIRRORED=0` is the A/B in one launch.
- Fed range not known yet (loading): nothing is placed in the twin; copies made meanwhile inside the later fed range are let go when the fed buffer is made (existing `let_go_inside_fed`).

### 17.3 Tests (tools\lock, owner LARP-PATH-1)
- New: `larp_path::tests::under_the_path_a_host_copy_is_refreshed_by_larps_update_alone` (both routes -> Larp's update, whole take of an unwatched copy, counters Larp +2 / ours +0, pre-check left to Larp), `larp_path::tests::larps_copy_stale_copies_only_the_pages_written_since_their_copy` (Larp page selection, 64 KiB pages), `heap_twin::tests::under_the_larp_path_the_twin_places_only_inside_the_fed_range`, `heap_twin::tests::under_the_larp_path_the_twin_is_never_synced` (control: the same write comes up with the sync off the path), `shadow::larp_update::tests::outside_gives_the_gaps_in_order`.
- Every run under `timeout 600` (MAX 08:1x). `cargo test -p victory-gpu --lib -- larp_path larp_update under_the_larp_path lone_call_tests twinask inplace`: 57 passed, 0 failed, 6 ignored.
- Must-fail `LARP_PATH_MUSTFAIL=1 ... -- larp_path larp_update under_the_larp_path --test-threads=1`: 12 FAILED as required, among them the three new must-fail tests (host copy by Larp, twin places only in the fed range, twin never synced).
- `heap_twin:: the_heap_twin_is_asked one_owner_heap finals uploaded --test-threads=1`: 146 passed, 2 failed, both PRE-EXISTING (fail the same on clean a8ba3c8e0, base-wide1.log): `heap_twin::tests::a_landing_accounts_for_every_declared_byte`, `heap_twin::tests::heap_twin_admission_obeys_effective_late_submission`; now `known` in tools/check-groups.json (heap_twin group).
- `shadow:: --test-threads=1` (skipping unified_back_tests, keep_left_tests and the lazy test below): 218 passed, 0 failed, 1 ignored.
- PRE-EXISTING HANG (MAX 08:1x): `shadow::lazy_tests::a_lazy_landing_is_put_in_title_memory_when_the_cpu_reads_it` spins forever after the earlier shadow:: tests in one single-threaded process, on clean a8ba3c8e0 as on this tree; alone it passes in 0.01 s (lazy-mine.log). Now in the shadow group's `skip` in tools/check-groups.json, with the reason in its desc. Cause not looked for (not this task's code).
- Not covered by a test: the in-place refusal (`inplace::place_for` returns at `level()` 0 before the new gate; the gate acts only with `VICTORY_INPLACE` set, a OnceLock env read).

### 17.4 Hand-back and sources
- max/larp-path 685121d06 (on a8ba3c8e0), queued: `merge_train.py add max/larp-path --owner LARP-PATH-1 --switch "VICTORY_LARP_PATH=1"`. Train not run by this agent. Target dir deleted.
- ON-run fields that answer it: "refreshed by Larp's update" > 0 and "by ours under the path" = 0; "twin syncs left off" ~ host submissions a frame; heap twin line shows no syncs; copies MB/ms and GPU busy against run 051923 (15654cdc6). Picture: 30-frame sheets as usual; `VICTORY_LARP_MIRRORED=0` in the same exe is the A/B if anything regresses.
- graphify-code: asked (callers of heap_twin place / place_view, twin_placed / fed_buffer_with); the worktree read after it for exact lines. graphify-kit: not used, nothing title-visible changes (CP-A25 kept, sec. 17.2). Exa: not used; Larp's tree and our code answer it. Larp's tree: larp-gpu shadow.rs 1846-1855 (refresh defers), 2774-3082 (update family), heapfeed.rs 120-175 (`beside`, fed heap never asked).

## 18. Stage 8 (MAX 09:0x): Larp speed after the Larp-only refresh (runs 20261208-082032 and -083736)

Larp = gamingwithhomie/larp, GPL-3.0-or-later (larp-scout a8d0dee). Labels: MEASURED (run log), CODE (source read), GUESS.

### 18.0 Answers first
| # | item | status | evidence |
|---|---|---|---|
| 1 | split 27.6 MB / ask 12.9 ms / tail 7.7 ms by population and caller; what Larp copies; why ours copies more | DONE | 18.1 (MEASURED from both logs). The 3.6x rise has ONE cause, a bug of 685121d06: no heap twin was ever made, so the feed never went in force and the whole fed heap (174 MB) went through host copies |
| 2a | the cause of the rise | DONE in code (this stage) | 18.2: under the path a submission makes the twin once the heap is known (Larp: the fed heap has its card buffer from its making) |
| 2b | Larp's written-page narrowing | already in (685121d06, `copy_stale` 64 KiB pages, Larp shadow.rs 2934-3082, `copy_stale_pieces` / `copy_stale`); nothing left to port | 18.3 |
| 2c | held / owned memory never asked | already in (stages 2-6); in 082032 499 MB of alias pool and 4.3 GB of the twin's fed chunks a frame were left out of the asking as Larp holds them (MEASURED) | 18.3 |
| 2d | one asking per submission | already Larp's line for line (watch.rs ask_once = Larp watch.rs 80-331). What is left is the kernel call's own cost on title private memory: ~195 us a call, 29.8 calls, 5.8 ms a frame in 082032. Cause **U_Lim** (GUESS: the resetting call's cross-core TLB flush while title threads run; our single-thread test call is 1 us, sec. 15.2 B3). Larp asks these ranges the same way (Plan::Mirrored, shadow.rs 4400), so there is no Larp code to port for it | 18.3 |
| 2e | copy batching | already Larp's (LARP_OPT_COPY_BATCH ported in stage 3/4). It joined 4 of 19,410 copies a frame in 082032 for Larp's own reason: arena pieces are rounded to 16 bytes (Larp staging.rs 113, ours larp_path/staging.rs 126), so the next announcement's piece rarely continues the last. Larp's `small_and_heap_send` (one copy_send for owned + heap) is already ours (`feed::queue_owned` rides the feed's send). Nothing left to port | 18.3 |
| 2f | ours that still runs beside Larp's: the descriptor heaps' record round (the whole "tail", 3.07 ms waited a frame in 082032; 13.6 ms of jobs on other threads) | **BLOCKED, I_Lim, kept in scope, asked of MAX** | Larp has no such round: its submit calls only `descriptor::make_waiting` and `slotfree::send` (host.rs 9731-9733); a record's host view is made at the draw from its bytes (`descriptor/stage.rs`, 2,555 lines, wired through `descriptor/host.rs`, 5,104 lines). Under LarpBind ours still sends 22,628 stage tables a frame through the round's mirrored records ("STAGE TABLES ... nothing described, old path 22627.8", 082032 MEASURED), so the round cannot be switched off without that port. The port touches our `descriptor/host.rs`, which TEX-LARP-1 is editing right now (cast_at, Larp descriptor/host.rs 3229-3290), and the brief says not to touch its files. Needs MAX: a stage of its own after TEX-LARP-1 hands back, or TEX-LARP-1 takes it |
| 3 | 'fed late' GPU idle 13-22 ms | DONE (cause found; fix = 2a) | 18.4: the idle is the card waiting for our submitting thread ("while the submitting thread was working" 11-13 ms in 082032, 10-16 ms in 083736). Larp's copy queue is in effect in both runs |
| 4 | GUESS of preparing ms and MB, and the fields to read | DONE | 18.5 |
| 5 | tests + must-fail; cargo check; =0 byte-identical | DONE | 18.6 |
| 6 | hand-back | DONE | 18.7 |

### 18.1 Item 1: the split (MEASURED; 082032 = before 685121d06, 083736 = with it; per frame, one gameplay second each, 06:23:21 and 06:42:30, the same in the neighbouring lines)

The cause, from both logs:
- 082032: "VICTORY_HEAP_TWIN: the heap has a twin in the card's memory ... start=0x20400000 mb=185" (06:20:42), then "VICTORY_HEAPFEED=1: the title's graphics heap 0x20f00000+174 MB is fed" (06:21:07). heapfeed line: 33.1 MB in 26,121 announcements queued, dropped 0.
- 083736: no twin line at all. Every heapfeed line reads "nothing in force; NEVER CARRIED OUT: no heap twin sync ran", fed range 0x0+0 MB, **dropped (asked for, not in force) 34,701.6 (40.280 MB)** a frame. The one owner heap line: 25,742.9 heap lookups "still on the old path: feed not in force". The heap twin line: "placed 0.0 (0.00 MB) ... twin used 0 MB".
- Why (CODE): the twin is made at its first placement (`heap_twin::twin()`, the OnceLock). 685121d06's `larp_refuses` refuses every placement while the fed range is unknown, and the fed range is set only by the feed's change (`heapfeed::tick`), which runs at a twin's sync (`sync_with` returns at once while no twin is made). So neither was ever made. My 685121d06 test covered placement inside a known fed range only.

So in 083736 the fed heap's bytes went to the card as host copies of title buffers, refreshed by Larp's update under the asking:

| population | 082032 copies / MB / ms | 083736 copies / MB / ms | what Larp copies for it |
|---|---|---|---|
| fed heap (third part to end) | feed: 26,119 announcements, 31.6 MB taken on title threads (12.2 ms); 19,410 copy commands, 48.4 MB on the copy queue; recording 7.8 ms on the submitting thread (in "sweep", outside "preparing") | feed **not in force**: 0. Its bytes went as host copies: "heap parts outside the fed range" 18.0 copies **16.1 MB 2.1 ms**, and their asking "graphics heap outside the fed range" 16.1 lone calls over 2,442 MB (2.2 ms) | the feed: announced ranges staged and copied ahead of the submission (heapfeed.rs 494-575, 1611-1677); never a host copy, never asked (shadow.rs 1903) |
| CPU fills of the lists (table constants outside the heap view) | 4,742 / 2.84 MB | **11,789 / 5.56 MB** (table constants of the unfed heap filled again: 11,738 vs 4,687) | Larp fills only outside its heap view (draw.rs 1579-1582); inside it the lists read the fed heap in place |
| pager windows | 12.9 / 2.47 MB / 0.35 ms | 24.3 / 2.46 MB / 1.16 ms | finals by parts (finals.rs 382) |
| the card's own copies | 199.8 / 1.71 MB / 0.50 ms | 234 / 2.22 MB / 3.46 ms | (card to card; ours) |
| title copy commands | 27 / 0.11 MB / 1.06 ms | 22.7 / 0.12 MB / 0.48 ms | the same |
| buffer objects' and taken buffers' own copies (Larp owned) | 73.1 closes, 18.2 MB, 3.9 ms reading title memory (title threads) | 71.4 closes, 18.4 MB, 3.6 ms | Larp bufobj / wcheap owned: whole at each write-lock close (shadow.rs 3664-3711) |
| frame line "copies" | 7.2-7.5 MB, 1.9-2.5 ms | 27.6-28.6 MB, 6.0-7.2 ms | Larp v1.1.12 on this PC: 0.3-0.4 MB, 0.0 ms (LARP-REF-1) |

The asking (submitting thread, "ask" stage):

| caller / population | 082032 | 083736 |
|---|---|---|
| ASKINGS in all | 74.1 calls 7.9 ms | 57.2 calls **15.8 ms** |
| submission ask_ahead (Larp watch.rs 80) | 14.0 calls 1.5 ms | 12.8 calls **5.5 ms** (the unfed heap's hulls) |
| ask_rest lone: title private memory (Plan::Mirrored) | 29.8 calls, 10.6 MB, **5.8 ms (195 us a call)** | 24.3 calls, 5.8 MB, 4.9 ms (202 us a call) |
| ask_rest lone: graphics heap outside the fed range | 24.9 calls, 50 MB, 0.8 ms | 16.1 calls, 2,442 MB, 2.2 ms |
| ask_rest lone: RT directory | 2.0 calls, 0.002 ms (1.2 us a call) | 2.0 calls, 0.32 ms (158 us a call) |
| point: shadow.rs (a refresh the asking does not hold) | 2.6 calls 0.07 ms | 2.0 calls **3.0 ms** |
| prepsplit kernel_asks on the submitting thread | 72 calls 7.84 ms | 55 calls 13.02 ms |

The tail (083736 7.7 ms by MAX's overlay window; 4.2 ms at 06:42:30): in both runs it is the wait for the descriptor heaps' record round, `heaps_wait` (082032 3.07-3.25 ms, 083736 4.19 ms), the round itself "13.59 ms (3.07 ms waited for); 0.17 ms asking, 2.74 reading and comparing, 6.57 making" over 6,448 changed heap pages a frame (082032). In 083736 the unfed heap added "steps" copies (+6.08 ms vs +2.09) and "card" (1.87 vs 0.55 ms).

Why ours copies more than Larp, after the fix (082032 state): the fed heap's delivery is Larp's own route and volume (48 MB a frame on the copy queue; Larp's frame line does not count it as "copies", GUESS from LARP-REF-1's 0.0 ms); what the frame line still counts is CPU fills 2.8 MB (Larp makes the same kind outside its heap view), pager windows 2.5 MB, the card's own copies 1.7 MB, host copies 1.6 MB. Larp's 0.3-0.4 MB on its own frame line: which of these it counts there is **U_Lim** (no per-population line in Larp's log; LARP-REF-1 has only the total).

### 18.2 Item 2a: the fix (CODE; under VICTORY_LARP_PATH=1 with Larp's host copies on; =0 untouched)
- `larp_path::makes_twin_at_sync(heap_known, made)`: true only under the path (`mirrored()`), with the heap known and no twin made yet.
- `heap_twin::sync_with` (every host submission's twin step) calls it first; when true it makes the twin (`twin()`), counted (`larp_path::twin_made_for_feed`). The feed's change in the same call then finds the twin and puts the fed range in force at the first flip (`heapfeed::tick`), as in 082032. Placements inside the fed range work as before; outside it they stay refused (Larp's host copies beside the feed). The twin sync stays off.
- Not before the heap is known: `twin()` stores None for good when the heap is unknown, so the guard is needed.
- Line: the larp path line's HOST COPIES clause ends with "twin made at a submission for the feed (...) N" (since the start; must be 1 once the heap is known).
- Contract: CP-A25 kept (the fed bytes reach the card by the feed's announcements before the submission's lists, as in 082032; HEAPFEED-PORT-1 sec. 3). Nothing title-visible changes. graphify-kit not needed.

### 18.3 Items 2b-2f: what Larp has, and what is left
- Written-page narrowing (Larp `copy_stale`, shadow.rs 2934-3082, `copy_stale_pieces` / `copy_stale`, 64 KiB pages written since the copy): ported in 685121d06 as `shadow/larp_update.rs`; 083736's host copies went through it ("refreshed by Larp's update 144.5, by ours 0.0"). Nothing left.
- Held / owned memory never asked: the fed heap (shadow.rs 1903), pieces (1849), taken buffers (2036/4504), alias pool (4394), buffer objects (4391) are held and left out of the asking ("LEFT OUT OF THE ASKING AS LARP HOLDS IT" in 082032: alias pool 134.5 (499 MB), taken 1.1, twin chunks in the fed range 2,164.8 (4,305 MB); "REFRESH ASKS ... only held" rows). Nothing left.
- One asking per submission: Larp's (ASK-KERNEL-1 table 1). The cost left is the kernel call on title private memory, ~195 us a call (082032 and 083736 alike; RT directory pages 1.2 us a call in 082032). **U_Lim** why: our single-threaded test makes the same resetting call over 64 KiB in 1 us (sec. 15.2 B3), so the call is cheap when nothing else runs; GUESS: the reset's TLB flush across the cores the title's threads run on, paid per call where pages were written. Larp asks the same ranges the same way, so this is not a Larp port; `VICTORY_ASK_FAST` (find-only, reset behind) was judged +3 ms (PROJECT.md) and is not proposed again.
- Copy batching: Larp's exactly (feed.rs `joined` = Larp host.rs 7255-7290; one list with global barriers = 7296-7330; owned + heap in one send = `small_and_heap_send` 6971-7020). Joins 4 of 19,410: Larp's arena rounding (staging.rs 113 and 154, `len.max(1).next_multiple_of(16)`; ours larp_path/staging.rs 126 and 167) leaves a gap after every piece whose length is not a multiple of 16 (the table fills are ~210 B each), so contiguous announcements are not contiguous in the arena. Larp would join as little. Nothing to port; a change there would be our own (not proposed here).
- Our record round beside Larp's bind side: BLOCKED I_Lim (18.0 row 2f).

### 18.4 Item 3: 'fed late'
- The card's clock line counts "nothing of ours queued N ms, M ms of that while the submitting thread was working (the card idle behind us)": 082032 M = 11.0-12.8 ms of 26.7-26.9; 083736 M = 9.7-15.6 ms. So the GPU waits for our submitting thread to send lists, not for anything else (MEASURED).
- Larp's copy queue and order are in effect in both runs: 082032 "23.1 sends on the copy queue ... with the submission behind its fence 23.1 times, order lost 0.0"; 083736 11.1 (only owned copies: no feed). The submissions per frame are 22.4-24.9 (title 20-21).
- Where Larp sends (CODE): after the lists are prepared (`small_and_heap_send`, host.rs 10018-10032). Ours sends at the start (host.rs `feed::send` before `lap.beside(SWEEP)`), so the copies run on the copy engine while we prepare. Both keep CP-A25 (bytes announced before the title's submit are queued before either point). Ours is left as it is: moving it later adds no order and gives the copy engine less time before the fence wait.
- The fix is 2a: the submitting thread's time falls back toward 082032's (preparing 16.6-16.8 ms + sweep 9.6-9.9 ms, of which 7.8 ms is recording the feed's 19,410 copy commands, Larp's own route).

### 18.5 Item 4: GUESS after this stage, and the fields MAX reads
GUESS (from 082032, MEASURED, with 685121d06's changes on top: twin sync off, heap parts a+b as Larp's host copies narrowed to written 64 KiB pages):
- frame line: copies 6-9 MB, 1.5-2.5 ms (082032: 7.2-7.5 MB).
- preparing 14-18 ms (082032: 13.1-19.5; 083736: 29.7-36.7): ask 7-9 ms (title private ~5.8 of it, U_Lim), tail ~3 ms (the record round, BLOCKED 2f), copies ~2 ms, steps ~1.3 ms.
- GPU idle "while the submitting thread was working": 10-13 ms (082032 level).
- Larp's 3-7 ms is NOT reached by this stage: the record round (2f) and the title private kernel cost (2d) are what stand between.
Fields in the next ON run's log:
1. "VICTORY_HEAP_TWIN: the heap has a twin in the card's memory" once, then "VICTORY_HEAPFEED=1: the title's graphics heap 0x...+174 MB is fed".
2. heapfeed line: "1 in force", "dropped (asked for, not in force) 0.00", HEAP MB QUEUED ~33 MB.
3. larp path line: FED HEAP announced ~26,000 = queued; HOST COPIES clause: "twin made at a submission for the feed ... 1"; "twin syncs left off" ~ host submissions a frame (~23); "by ours under the path 0.0".
4. one owner heap line: "answered by the fed buffer" ~48,000, "feed not in force 0.0".
5. COPIES BY POPULATION: "heap parts outside the fed range" well under 16 MB (a+b only); "CPU fills of the lists" ~4,700 (not 11,800).
6. preparing split line: preparing, ask, tail, kernel_asks; frame line copies MB/ms; card's clock "while the submitting thread was working".

### 18.6 Item 5: tests (tools\lock, owner LARP-PATH-1, every cargo test under `timeout 600`)
- `cargo check -p victory-gpu -p victory-hle -p victory --tests`: exit 0, no warning in the changed lines (`logs\larp-path-1\s8-check.log`).
- New: `larp_path::tests::under_the_path_the_twin_is_made_at_a_submission_so_the_feed_can_go_in_force` (made under the path once the heap is known; not twice; not before the heap is known; never off the path).
- `cargo test -p victory-gpu --lib -- larp_path larp_update under_the_larp_path twinask`: 37 passed, 0 failed, 1 ignored (Larp's own D3D12-only staging test) (`s8-test.log`).
- MUST-FAIL `LARP_PATH_MUSTFAIL=1 ... -- larp_path larp_update under_the_larp_path --test-threads=1`: 13 FAILED as required, the new test among them (`s8-mustfail.log`).
- `cargo test -p victory-gpu --lib -- heap_twin:: the_heap_twin_is_asked one_owner_heap --test-threads=1`: 117 passed, 2 failed, both PRE-EXISTING and recorded in tools/check-groups.json (heap_twin group): `a_landing_accounts_for_every_declared_byte`, `heap_twin_admission_obeys_effective_late_submission` (`s8-twin.log`).
- =0 byte-identical: `makes_twin_at_sync` is false off the path (`mirrored()` needs `on()`), so `sync_with` does what it did; the line clause is printed only on the path's line. The test's off case checks it.

### 18.7 Item 6: hand-back
- Commit on max/larp-path (on 685121d06), queued: `merge_train.py add max/larp-path --owner LARP-PATH-1 --switch "VICTORY_LARP_PATH=1"`. Train not run. Target dir deleted. One WORKBOARD line.
- Asked of MAX (item 2f, BLOCKED I_Lim, kept in scope): the descriptor record round -> Larp's draw-time `descriptor::stage` port, after TEX-LARP-1 hands back `descriptor/host.rs`, or by TEX-LARP-1.

### Sources (stage 8)
- graphify-code: asked (prep_split stages / sweep / heaps_wait; ask_rest, kernel_written, lowprivate); the worktree read after it for exact lines.
- graphify-notes: not asked by tool; the task note and LARP-REF-1 were read directly (named in the brief).
- graphify-kit: not used. No title-visible rule changes (the twin is ours; CP-A25 kept as in 082032).
- Exa: not used. The logs and Larp's tree answer every item; the per-call kernel cost (2d) is a measurement question for this PC, not a web one.
- Larp's tree (a8d0dee): heapfeed.rs 300-361, 470-575, 1611-1677; host.rs 6971-7020, 7220-7415, 9700-9745, 10010-10045; staging.rs 100-140; descriptor.rs 1-80; descriptor/stage.rs 1-60; larp-hle xmem.rs 370-440.
- Runs: 20261208-082032 and -083736 (victory.log; env through `session_start.py --env`).

## 19. Stage 8 item 2d (MAX 09:1x, order change 09:2x): the title-private askings: per-call timer + Larp's root view sizes

MAX 09:1x: "2d DECIDED: not left as U_Lim: add a per-call timer on the title-private asking (kernel call wall time by range size, thread, and whether another thread holds the same lock / is in a write-watch call at that moment; histogram on the larp path line) [...] and port Larp's held/owned treatment for any title-private population Larp never asks. Commit 2d first." MAX 09:2x: commit 2d, queue it, hand back with stage 9 (2f) as NEXT.

**2d part A, the timer: DONE (code; MEASURED only by the next ON run).** `larp_path/askcall.rs` (new). Under `VICTORY_LARP_PATH=1` only (off: one load of the mode at each site), every lone range `watch::ask_rest` asks is timed apart, with each of its `GetWriteWatch` calls (`watch::kernel_written_in`, the `ask` closure):
- wall ns of the kernel call alone, and this thread's CPU cycles in it (`QueryThreadCycleTime`, converted with the TSC rate measured since the first sample). Wall far above CPU = the thread was off the CPU inside the call: waiting on a lock (the process's address-space lock: `GetWriteWatch`, `VirtualProtect`, `VirtualAlloc`/`Free` and view mapping all take it) or the scheduler. Wall ~ CPU = the kernel's own work (walking the range's page tables; the reset). This covers every other holder of the lock, ours, the title's or the driver's, without naming it.
- range size (<64 KiB / 64 KiB-1 MiB / 1-16 MiB / >=16 MiB), pages found (0 / 1-15 / 16+), thread (four thread ids apart, the rest together), call time (<5 / 5-20 / 20-100 / 100-500 / >=500 us).
- what was in flight at that moment (in flight when it began, or begun while it ran): another `GetWriteWatch` of ours (every asking of the watch goes through `kernel_written_in`); a protection change of ours (prot.rs, the single arbiter, through `census::guard_call`, now hooked before the census's own switch); a mapping call of the title (`XMemVirtualAlloc`, `VirtualFree`, `XMemMapPhysicalPages[Scatter]` in victory-hle xmem.rs, `title_space_call`). NOT OBSERVED by name: kernel calls of ours at other sites (texture, inplace, heap_events probes) and the driver's; they read as "none seen" (said in the clause); the CPU/wall split still shows the wait.
- the whole `kernel_written` time per range against the kernel call's (the rest = our bookkeeping around it), and ranges answered with no kernel call (share journal, heap hooks).
Clause on the larp path line: `TITLE-PRIVATE KERNEL ASKINGS, PER CALL (item 2d; ...) title private: ... ; CONTROL, the other lone ranges ...`. Fields that answer the 195 us: `this thread on the CPU in them X ms (Y% of the call's wall ...)`, `by call time`, `at the same moment`, `by range size`.

**2d part B, Larp's treatment of a title-private population Larp never asks: DONE (code), Larp's root view sizes (`rootsize`).** What Larp never asks among title-private memory (title private = no title buffer names it; copy none or a window): Larp's held/owned populations (fed heap, pieces, taken, pool, objects) are by definition not title-private and are already left out of our asking (sec. 15 B2, `asks::without_held`); NOT_WATCHED copies already skipped (ours = Larp host.rs 9802-9806). The one Larp mechanism that takes title-private and other buffer memory out of the asking is the root view size: a root SRV whose size the engine's setter stored is copied whole at submission, nothing asked (Larp `Step::Exact`). Ported whole (Larp gamingwithhomie/larp, GPL-3.0-or-later, a8d0dee):
- `larp_path/rootsize.rs` (new) = Larp `larp-gpu/src/rootsize.rs` 1-324: `hooked`, `learned`, `bound` (carried per thread and kind, same frame or the next, used up at the bind, never a UAV), `used`, `taken_exact`; Larp's diagnostics tallies as plain counters on the line (clause `ROOT VIEW SIZES ... TAKEN EXACTLY, NOTHING ASKED`).
- victory-hle `larp_title.rs`: the replaced `gctx_set_root_srv` / `cctx_set_root_srv` call `learned` (Larp apps/larp pieces.rs 267 / 281); `place` calls `hooked` (pieces.rs 532).
- `list.rs`: root SRV / UAV entries 43-46 of their own (Larp list.rs 2137-2170 `root_size`, `compute_srv`, `graphics_srv`, `compute_uav`, `graphics_uav`); CBV entries unchanged.
- `draw.rs`: the size kept per root slot (`State::view_sizes`; Larp `Root::View(address, size)`), `set_view_sized`; `root_view` = Larp `refresh_root_srv` (draw.rs 1927-1940): with a size, `size.min(left)` bytes taken exactly; without, as before.
- `shadow/larp_update.rs`: `refresh_exact` (Larp shadow.rs 1919-1932), `larp_take_exact` (3080-3125: cut and joined, left alone where shaders of an unlanded submission write, final ranges once per generation, the rest copied whole), `larp_cut` (3127-3131).
- `host.rs`: `Step::Exact` (Larp host.rs 3775), `HostList::defer_exact` (11484-11500; key apart from a plain refresh), the run loop gathers it (12210-12217), `Batch::take_exact` at the flush and at `flush_one` (12408-12432). Exact steps are reads of title memory wherever flights and blockers look (prepared ranges, blockers, LANE-PAR claims, stale under flights, refreshes under others, front step beside) and in `card_steps` a CPU read, never done on the card (Larp: "never done on the card behind the flights"). They are in NO asking site (asked_spans, split, frontsum, line ahead/front spans): nothing asked.
Interface adaptations (not re-derivations): sizes only under `VICTORY_LARP_PATH=1` (`bound` answers none off the path: the old path never sees a size); Larp's owned copies (`owned_use`) and our populations with a route of their own (fed, pieces, taken, pool, objects, placed in a heap, in place, RT directory, twin's heap: `asks::by_address`) are not taken by size (`refresh_exact` answers false, counted as "kept on their population's route") and go as before.
What it assumes (Larp's words): a shader reads no further than the engine's size (Larp: sizes seen up to 0.58 MB). Title-visible: no (host copies only; contract SILENT on host copies, as the rest of the path).
GUESS of the gain: unknown until the ON run: the clause gives sized uses a frame and the MB taken exactly; the title-private lone ranges and their ms on the ask_rest clause show what left the asking. If root views are not where the title-private lone ranges come from, part A's timer is what says why each costs ~195 us (U_Lim until then, with the observer in place).

**Tests** (each under `timeout 600`, through tools\lock; logs W\logs\larp-path-1\s9b-*.log): `cargo check -p victory-gpu -p victory-hle --tests` exit 0 (no errors; warnings pre-existing). `larp_path:: larp_exact_ranges larp_update`: 33 passed, 0 failed, 1 ignored; new: `a_title_private_kernel_asking_is_timed_with_what_ran_beside_it` (a real write-watched GetWriteWatch: one call, one page found, wall and CPU measured, protection change + title mapping call seen beside it, the sample in the histogram and the clause), `off_the_path_no_kernel_asking_is_timed`, `a_root_view_takes_the_size_its_setter_stored_once`, `under_the_path_a_sized_root_view_is_taken_exactly_not_asked`, `host::refresh_tests::larp_exact_ranges_are_taken_whole_at_the_flush_around_shader_writes` (joined per copy, left alone under shader writes, flush_one takes its copy's only, exactly the ranges). Groups `heap_twin host::refresh_tests card_steps` single-threaded: 173 passed, 1 failed = `heap_twin_admission_obeys_effective_late_submission` (KNOWN, pre-existing, tools/check-groups.json). MUST-FAIL (`LARP_PATH_MUSTFAIL=1`): larp_path 13 FAILED as required (the 11 earlier + the 2 new), heap_twin `under_the_larp_path_*` 2 FAILED as required.

**Hand-back (MAX 09:2x order).** Commits on max/larp-path: 698a3332d (part A), 8687c3a4a merge of max/tex-larp d825fc291 (draw.rs / host.rs build on TEX-LARP-1's stage 8), fd5576224 (part B); queued with `merge_train.py add max/larp-path --owner LARP-PATH-1 --switch "VICTORY_LARP_PATH=1"`. Target dir deleted. One WORKBOARD line.
- NEXT, not done, kept in scope (2f, MAX 09:1x DECIDED): stage 9, Larp's draw-time descriptor route (`descriptor/stage.rs`, views made at the draw; submit = make_waiting + slotfree::send, Larp host.rs 9731-9733) so the descriptor record round (~3.1 ms waited a frame) is gone under =1; descriptor/host.rs is free now (TEX-LARP-1 handed back). MAX resumes it in this thread with the ON run's numbers.

### Sources (2d)
- graphify-code: asked (GetWriteWatch / VirtualProtect / VirtualAlloc callers; root view binds); the worktree read after it for exact lines.
- Larp's tree (a8d0dee): rootsize.rs 1-324; apps/larp pieces.rs 245-285, 525-533; list.rs 2125-2170; draw.rs 1880-1940; shadow.rs 1915-1932, 3080-3131; host.rs 3775, 11480-11500, 12200-12235, 12300-12440; finals.rs 365-470 (Path only picks a counter).
- graphify-kit, Exa: not used (no title-visible rule changes; the per-call cost is measured on this PC by part A, not looked up).

## 20. Haze fix (MAX 09:5x) and stage 9 = item 2f (supervisor RESTART 09:3x): Larp's descriptor route

**Status first.** (A) Haze of item 3: DONE in code, e70b01365 (queued 09:54). (B) Stage 9 / 2f, Larp's draw-time descriptor route with the record round gone under `VICTORY_LARP_PATH=1`: DONE in code, this commit. Neither is measured: the ON run decides the picture (30-frame sheet + blink) and the ms. Nothing of 2f is left out; the parts of ours that stay are named in (B3) with why.

### (A) Haze (runs 20261208-093921 hazy vs -094556 clean, one switch apart)
CAUSE (CODE + run log 093921 lines 797-817): the RT site programs f607780aa8e502d0 / 0873f80dd84a3c5c / 6d7fe7745ab9c6d8 are covered by a fix of ours (WHY_SITES), so item 3 translated them through Larp's lists (table dword = list offset, t243); VICTORY_PROGRAM_REPLACE then put in their replacement files, which are retargeted to OUR OLD table layout (table dword = heap byte offset): the files read other descriptors (the haze). FIX: a program that runs a replacement file keeps the old table form whatever item 3 says (`progreplace::keeps_old_tables` in the lists' `set_ours`); a lists translation is refused a file (`Refusal::Lists`, 'table lists' in the program-replace census, must be 0); item 3 OFF by default under =1 (`VICTORY_LARP_LISTS_OVER_OURS=1` turns it on; the start line says so). Tests 53/0/1 (haze-test1.log); must-fail 2 FAILED as required (haze-mustfail1.log). Open for the ON run: =1 with LISTS_OVER_OURS=1 clean? (CS_RaytracingResolve stay on the lists; no file replaces them.)

### (B1) What was ported (Larp, gamingwithhomie/larp, GPL-3.0-or-later; a8d0dee)
- `descriptor/stage.rs` = Larp `descriptor/stage.rs` whole (2,555 lines), interfaces adapted, each marked `LARP-PATH-1 adapt:` (retire_release -> `crate::host::retire`; reaper -> inline drop; pieces::holds -> `larp_pieces::holds`; regions -> `larp_path::regions`; host::make -> `host::make_staged` (our raw twins at slot + RAW_TWINS, no shift table); counts in every build for the line; Larp's diagnostics-build blocks (drawstat, nullviews: not in our tree) compiled out; `changed`/`left` one load with the stage off).
- `descriptor.rs`: Larp's 32-byte records under the stage (descriptor.rs 1354-1425 forget + ENDED log + `stage::forgot`, 1494-1671 record/event_record with `stage::carry`), stripes, `read_record`, `staged_record`, `Record`.
- `descriptor/host.rs`: the staging region (Larp host.rs 345-355 / 515-584: STAGED slots below the null slot, first view heap only), `make_staged`, `fed_bytes`, `texture_use`, `buffer_copy_by`; `larp_path/regions.rs` (Larp regions.rs 91-102, 833-859, 890-907, 981-1028).
- Draw side (Larp draw.rs 448-452, 835, 5038-5041, `list_entry` 5766-5880, `single` 6087-6104): the draw state's `Live` (begun at a lists bind, ended at `tables_done` / reset); a lists stage's table bound in place in the region's heap lists each entry by `stage::take` (Staged -> its slot; Direct/Other -> a single slot made; Refused -> null view of its kind; Gone -> null slot); its list stands while live serial, `stage::moved` and (no fill) its records are the same (Larp `stand` 5321-5348); the bind no longer makes the title's slot for those entries (`table_entry`: readable only).
- Submit (Larp host.rs 810-813 / 9712-9733): `stage::sweep` before the submission counts as started, then `slotfree::send` and `make_waiting` as before. **The record round is gone for the view heap**: `begin_sync_heaps` under the stage starts no thread and returns nothing to wait for (`HEAPS_WAIT` ~3.1 ms/frame waited before: expected ~0, GUESS until the ON run).
- Change hooks (Larp shadow.rs 3598/3618/3650/3746/3999/4591/4850/4902, bufobj.rs 221, pieces.rs 379/456/520, resource.rs 2435/2491/2506/2763/2955, texevents.rs 764/1461/2616) at ours: shadow `register`, `register_object`, `let_go_object`, `let_go_inside_fed`, `unregister`, `let_go_taken`, `in_place_let_go`, the four window inserts, an object leaving the class (`owned_object_lookup`); `larp_pieces::core::changed` + `release_key` (left); resource TARGETS_AT / ADDRESSED in and out (`object_changed`); texlarp `unplace` (left), `told` (changed), `release` (left). (texlarp.rs is TEX-LARP-1's file: three one-line hooks, told here.)

### (B2) Switches
`VICTORY_LARP_PATH=1`: the stage on (default under the path). `VICTORY_LARP_STAGE=0` (launch): the stage off under =1 (the A/B; the old round comes back). =0: byte-identical (every site behind `larp_path::staged()`, one load).

### (B3) What of ours stays, and why
- Heaps without the region (the sampler heap; a second shader-visible view heap, if the title makes one): our `sync_heaps`, now inline at the submission (no thread, no wait), counted. Larp has one view heap and no sampler round; ours keeps it as the cheap valid route there.
- Programs of the old table form (our fixes, replacement files, item 3 off): no lists, so Larp has no route for them: direct entries made at the bind from the record (`table_entry`, as before), and their tables whose entries a root constant picks are made afresh from the records under the stage (the round no longer makes the title's slots there).
- The heap pass over index-picked buffer views (`heap_buffer_pass`): ours, unchanged (it reads the records itself at its pass; its full look every HEAP_ROUND passes catches records copied as bytes). Risk (GUESS): a record copied as bytes into a slot only that pass reads is seen up to HEAP_ROUND passes late (Larp: the same, its picks pass reads `changes_in` / ENDED).

### (B4) Tests
- `draw::table_lists::tests::staged_lists_name_staged_views_and_no_round_waits` (device, run alone with --exact): region in the first staged heap; the entry names a staged slot, not the title's; stands on a second bind; a new record -> its own staged view; the round leaves the heap (positive control, `STAGED_HEAP_LEFT`); `begin_sync_heaps` waits for nothing; `tables_done` ends the list. 1/0 (s9e-staged.log). MUST-FAIL `LARP_PATH_MUSTFAIL=1`: FAILED as required (no staging region; s9e-mustfail.log).
- Groups larp_path::, tablelists::, the lists device test, progreplace::, descriptor:: 163/0/2 ign (s9e-groups.log); hooks' groups (shadow::, larp_pieces::, texlarp::, resource::, the known lazy-landing hang skipped) 343/0/1 ign (s9e-hooks.log); `cargo check --features diagnostics` exit 0 (s9e-diag.log).

### (B5) ON-run fields
larp path line: 'DESCRIPTOR STAGE (stage 9 ...)': rounds left to the draw > 0, staged views made, not staged (no slot free) ~0, refused, ended waiting; TABLE-LISTS line 'LARP-PATH-1 STAGED ENTRIES' = staged + single + refused + null; prepsplit `heaps_wait` ~0 (was ~3.1 ms); preparing ms. Picture: 30-frame sheet + blink (a stale staged view shows as a wrong texture / buffer on a lists stage). A/B: `VICTORY_LARP_STAGE=0`.

Sources: graphify-code (our list/draw/descriptor nodes; asked before each tree search); Larp donor read by file:line; graphify-kit and Exa unused (no title-visible rule changes: host descriptor slots only, SILENT in the kit; no web question).


## 21. Stage 10 (MAX 10:1x): the WHOLE 46-51 ms frame of run 20261208-094556 decomposed; Larp's feed events; the submitting thread split; no round for the sampler / second view heap

Run 20261208-094556 (exe 6d06a9f12, Play-larppath9 = VICTORY_LARP_PATH=1, item 3 off), victory.log frame block 07:50:48-07:50:50 (lines ~32440-32605). All numbers MEASURED from those lines unless labelled.

### (A) Who holds the frame
| part (per frame) | ms | source line |
|---|---|---|
| frame | 49.0 (20.4 fps); pacing mean 59.3, 83 of 91 frames in the 38-55 band | host frame line; frame::pace |
| OUR SUBMITTING THREAD (victory-submit, VICTORY_ASYNC_SUBMIT) worked | 45.9 | queue::behind "that thread worked 45.9 ms" |
| - Host::submit in all | 18.0 | preparing split "Host::submit in all 18.02" |
| -- preparing | 8.4 = ask 3.07 (kernel_asks 2.81, 64 calls) + steps 1.30 (+copies 1.55) + card 0.99 + front 0.76 + rest | preparing split |
| -- lock / sending / after | 1.28 / 1.69 / 0.11 | beside |
| -- "sweep" (the beside slot from the flight waits to `lap.preparing`, host.rs 13630-13820) | 6.59 | beside |
| --- of it Larp's fed-heap send: 9,288 copy commands (45.9 MB) recorded + sent | 4.71 | larp path "recording + sending 4.714 ms on the submitting thread" |
| --- the rest of the slot (texlarp mips/registry/object sends, stage sweep, slotfree, heapfeed::submitted, twin bookkeeping, the heaps' round begun) | ~1.9 | difference (not split by the log) |
| - NOT SPLIT BY THE LOG: presents (swap chain call, compose, DLSS/menu CPU), signals, the parts of a submission outside Host::submit | ~27.9 | 45.9 - 18.0; NEW counter below |
| title threads waited at presents (for room behind our thread: `LANE.wait_presents`) | 25.4 | queue::behind |
| honest pacing held / flip hold | 0.00 / none (VICTORY_FRAME_INTERVAL_MS interval 0 ns: `frame::before_present` waits 0) | frame honest pacing; frame interval lines 70-71 |
| card idle "fed late" (while our submitting thread worked) / idle while the title had not submitted | 5.4 / rest of 51.8 | card's clock |
| other threads of ours: the heaps' record round (desc_make, 40 jobs) | 20.5 CPU on 'others', waited 0.15 by submit | preparing split any-thread; stage 9 removes the round |
| relay thread: waited for the card / landing | 19.7 / 3.4 | relay |
| title threads in the feed: announcements taken / whole time in the feed / the feed's lock held | 7.5 / 10.3 / 31.1 | larp path + heapfeed lines |

So: the frame is held by OUR submitting thread (45.9 of 49.0 ms busy; the title stands 25.4 ms at its presents waiting for it; no pacing hold). The lane-split line ("64.2 ms = working 37.8 + idle 25.8" per CHAIN-1 lane frame, 36 lane frames) counts lane frames, not the frame line's frames: its ratio (59 % working) disagrees with the behind line (94 %); U_Lim until the new split line is read with both in one window.

'Sweep' 6.6 ms is not Larp's `sweep()` (host.rs 810-830, a let-go of what lists left, every few frames): it is the prepsplit slot from the flight waits to the start of preparing, and 4.7 of it is the fed heap's copy recording. Larp records the same per-copy commands (`copy_send_refs`, host.rs 7244-7380, LARP_OPT_COPY_BATCH joins only copies whose upload pieces touch; ours joined 3.7 of 9,288). What Larp does differently is WHAT is announced: 8,659 of our 12,924 announcements a frame are descriptor table fills and 796 draw instance blocks, events Larp's hooks never give the feed.

### (B) Ported (Larp gamingwithhomie/larp, GPL-3.0-or-later, a8d0dee), all under VICTORY_LARP_PATH=1, off = byte-identical (one load)
1. FEED EVENTS = Larp's `heapfeed::Event` only (`larp_path::feed_leaves`, called in `heap_events::reported`): a descriptor table fill (Larp apps/larp/src/hooks.rs 1219-1235 `table_filled` -> `tablefill::filled`, the table told for the bind only), a view slot's free (1939-1944 `view_pool_freed` -> slotfree) and a draw's instance block (apps/larp/src/heap_events.rs 1208-1224: the 92-byte draw record alone) are counted and NOT given to the feed. A/B: `VICTORY_LARP_FEED_EVENTS=ours` (launch). Line clause 'FEED EVENTS (stage 10 ...) NOT given to the feed'.
   Expected (GUESS from 094556's counts): announcements 12,924 -> ~3,470 a frame (-73 %), MB queued 28.1 -> ~25.8; copy commands recorded ~9,288 -> ~2,500-3,000, recording 4.7 -> ~1.3-1.5 ms on the submitting thread; title threads' feed time 10.3 -> ~3-4 ms and the feed's lock 31 -> ~9-12 ms. Risk (U_Lim): a reader of ours that reads a table's records or an instance block from the fed BUFFER on the card; none found in code (tables are read through lists / host slots made from records on the CPU; the 93 old-path tables are made at the bind); Larp's picture is clean with the same event set. The ON run's sheet judges it; =ours is the A/B.
2. NO ROUND FOR ANY HEAP under the staged path (Larp has none): `descriptor::sync_heaps` leaves a sampler heap and a view heap without the staging region too (counted, `STAGED_OTHER_LEFT`); samplers are made at the bind when a table reads a changed slot (Larp descriptor/host.rs 1-9, draw.rs 4947-4961 `sampler_tables` -> `table_entry`: ours `State::table_entry` -> `HostHeap::mirror`, now for every sampler-table entry at every bind, `tables_core`); a second view heap's list entries are single slots made at the draw from the records (Larp draw.rs 5903-5909 + 5958-5974 `list_entry` not staged; stage.rs 224-226; ours `lists_staged(.., staged_here=false)`), its lists stand while the records are the same; its old-form tables picked by a root constant are made afresh (as the region heap's). Counted: sampler tables with entries picked by a root constant (Larp: such an entry is made at its device call only). This is item (3) of the brief.
3. COUNTER (decompose-cost-first; the log could not split 27.9 ms): `larp_path::splits_lane` splits the submitting thread's work by job (submissions / presents with the swap chain's Present call timed apart / signals and waits met), unaccounted against its 'worked' sum (must be 0); printed after the queue::behind line under the path.

### (C) Kept in scope, not done in this stage (with class)
- The ~27.9 ms of the submitting thread outside Host::submit: U_Lim until the new split line is read (presents vs the rest). Then the biggest part gets Larp's code (Larp's present path: host.rs `present`, its frame thread).
- The rest of the 'sweep' slot (~1.9 ms): U_Lim (not split by the log; Tracy zones exist: 'submit: the sweep of what lists let go of', the texlarp send zones).
- preparing 8.4 ms vs Larp 3-7: ask 3.07 (64 kernel calls, 2.8 ms; the twin heap outside the fed range 23.8 lone ranges 1.6 ms and title-private 23.6 / 0.56 ms) is Larp's own asking (stage 8 2d); steps 1.30 + copies 1.55.

### (D) ON-run fields (=1, item 3 off; train with TEX-LARP-1 stage 10)
- queue::behind + the new 'LARP-PATH-1 stage 10, that thread's work per frame by job: submissions X + presents Y (of them the swap chain's Present call Z) + signals W; unaccounted 0' -> which part holds the frame.
- larp path: 'FEED EVENTS ... NOT given to the feed N (MB) = table fills + view frees + instance blocks' (~9,450 a frame expected), 'FED HEAP ranges announced' (~3,470 expected), 'recording + sending X ms on the submitting thread' (~1.3-1.5 expected), heapfeed 'the feed's lock held' (was 31.1 ms).
- 'DESCRIPTOR STAGE ... STAGE 10: sampler heaps left to the draw by N rounds ... other view heaps left by N rounds ..., sampler tables ... picked by a root constant N'; TABLE-LISTS 'of the singles, entries of a view heap without the staging region N'.
- preparing split: beside 'sweep' (was 6.59), 'Host::submit in all' (was 18.0); frame ms; card idle fed late.
- Picture: 30-frame sheet + crop + blink (a wrong instance block shows as wrong / flickering instances; a stale sampler as wrong filtering). A/Bs: VICTORY_LARP_FEED_EVENTS=ours, VICTORY_LARP_STAGE=0.

Sources: graphify-code (prepsplit / beside / sweep nodes, before the tree searches); Larp donor a8d0dee read by file:line (heapfeed.rs, host.rs copy_send_refs, apps/larp hooks.rs + heap_events.rs, descriptor/host.rs, stage.rs, draw.rs list_entry / sampler_tables); Larp's reference log ref\larp-run\logs\max-ref.log.err (frame lines 26.5-32.9 ms at 7,000-11,900 draws, preparing 5.0-7.1, copies 0.3-0.4 MB); profiler capture logs\prof\asksplit-prof-20261207-162534.txt read (old build, not comparable). graphify-kit and Exa unused: no title-visible rule changes (which announcements feed a host buffer and when host descriptor slots are made: SILENT in the kit, host-side only); no web question.

### (E) Stage 10b (MAX 10:2x): Larp's copy-back list behind the submission, in our submit
Merged max/tex-larp 92c153899 into max/larp-path first (merge clean, 8f1263787). PORTED FROM LARP (gamingwithhomie/larp, GPL-3.0-or-later, a8d0dee):
- `crate::larp_copyback::behind_submission(runs)` = Larp copyback.rs 213-283 `behind`: the buffers the runs' lists wrote (`buffers::written(runs)`, deduplicated across lists: a texture written by two lists of one submission is copied ONCE, from what the last list left) plus the ones asked for since the last submission; each texture moved from the state the runs leave it in to COPY_SOURCE and back; recorded in one list behind the submission; `buffers::sent`, `defer_larp_backs` on the last run (counted at its retirement, `larp_ran`); a list that cannot be recorded leaves its copies owed to the next submission (`buffers::not_recorded`, Larp's, now used).
- Called in `Host::submit` (host.rs, after the runs' preludes and the spread compaction, before anything sends `lists`) = Larp host.rs 9940-9946; its list is pushed behind the runs' lists. Ours has no `own` submissions here (Larp's `!own`): only title lists reach this loop (the one prelude site).
- `HostList::record_larp_behind` = Larp host.rs 11533-11549 `record_behind`: this host list's own allocator + list (made once by `Host::make_prelude`, reset like the own prelude's).
- Interfaces adapted: Larp's `crate::barriers::bracket` (enhanced layouts) -> our legacy states (`HostTexture::state`, which each list's prelude plan advances to the state the list leaves: Larp's `layouts_submitted`); Larp's `moved` (order between its host queues) has no counterpart (one queue); Larp's readback objects in the same list (`readbacks::copies`) stay with ours (`crate::readers` / `crate::declback`, as TEX-LARP-1 stage 10 records).
- ONE OWNER: under the copy-back (`larp_copyback::placed()`, VICTORY_TEX_LARP_PAGER=1 with the pager placed), TEX-LARP-1's list-close recording (`larp_copyback::behind(list)`) steps aside; counted 'closes that left theirs to the list behind'; 'lists that copied into buffers at their close' must be 0. A/B: `VICTORY_LARP_COPYBACK_AT=close` (launch) keeps TEX-LARP-1's close recording. Off (not placed): one load in submit, byte-identical.
- Line (victory_gpu::texlarp 'copies back ...'): 'WHERE THE COPIES ARE RECORDED (LARP-PATH-1 stage 10b ...): submissions with a list of copies behind them X, copies in them Y, lists not recorded (owed to the next) 0; lists that copied into buffers at their close 0 (must be 0 behind the submission), closes that left theirs to the list behind Z'.
- Test: `larp_copyback::tests::a_texture_written_by_two_lists_of_one_submission_is_copied_once_behind_it` (real device: two title lists write one card-written texture 0x11 then 0x6B; closes record 0, 2 left to the submission; one list behind with ONE copy; preludes + lists + behind run in order; the buffer holds 0x6B). Must-fail `LARP_PATH_MUSTFAIL=1` (copies at each close: 2, none behind) FAILS as required. TEX-LARP-1's round-trip test is pinned to the close mode (the A/B).

### (F) Commits, tests (all under Git's GNU `timeout 600`, through tools\lock), hand-back
- Commits on max/larp-path: 27c74874f (stage 10a: feed events, lane split, no round for any heap), 8f1263787 (merge max/tex-larp 92c153899), 7c98aafec (stage 10b: copy-back list behind the submission). Queued 7c98aafec.
- cargo check -p victory-gpu --tests: exit 0 (logs\larp-path-1\s10b-check.log).
- larp_copyback:: 6 passed 0 failed (incl. the new two-lists test on the card); larp_path:: + the staged device test 35 passed 0 failed 1 ignored.
- Must-fail: LARP_PATH_MUSTFAIL=1 the two-lists test FAILED as required (copies at the closes); LARP_PATH_MUSTFAIL=1 larp_path::tests::the_ 5 FAILED as required (incl. the feed-events and lane-split tests; s10-mustfail.log); the staged device test under must-fail FAILED as required (s10-mustfail-dev.log); TEX_LARP_MUSTFAIL=1 larp_copyback:: 2 FAILED as required.
- heap_twin + texlarp + larp_pager: 138 passed 2 failed = the two KNOWN heap_twin failures (tools/check-groups.json; pre-existing on a8ba3c8e0).

### (G) Answer to the stage 10 brief
1. Decompose the whole frame of 094556: DONE (table A; MEASURED from its lines). What the log could not split (~27.9 ms on the submitting thread outside Host::submit) now has its counter (lane split, positive control in the test). Its split is U_Lim until the ON run prints it.
2. Port Larp where it differs, for the biggest parts: DONE for the part named and splittable today: the 'sweep' 4.7 ms is the fed heap's copy recording of our extra feed events -> Larp's event set. The ~27.9 ms (presents vs the rest): U_Lim, KEPT IN SCOPE. Next step once the ON run's lane-split line names the part: port Larp's code for it.
3. The second view heap + sampler heap syncing inline: DONE (Larp has no round; samplers at the bind, single slots at the draw).
4. 10:2x addition (copy-back hook in submit): DONE (E).

## 22. Stage 11, resume 3 (acct 7, 11:1x-): the real hair cause, the blur, items 1-3

### Answers first (what is NOT done, with its class)
- (B) BLUR: cause NOT PROVEN (U_Lim). MEASURED from recordings\larppath10-1112.mkv (run 111140) with ffmpeg `blurdetect` on a 1400x900 crop at 10 fps: single-game-frame flashes (2-4 recorded frames at ~20 fps) where the WHOLE picture is blurred and slightly stretched (horizon and feet lower: a lower-resolution image shown in the frame's place; the 8 s one also zoomed), blur 12-13.5 against 3.5-4.5; dense at 5-18 s, then at 22, 45, 65, 79, 92, 95, 101, 109 s. Run 104122 (pager OFF, same stage-10 code apart from c2bf60f37): 2 flashes (38, 58 s). So the pager is NOT the sole cause (it is ruled out as the only one; it may raise the rate). Part of the flashes line up with the (B) table-slot drops (09:13:05, :21, 09:14:05, :18, :35), the dense 8-17 s window does not (TABLE-LISTS 'dropped with the draw 0.0' there). Leading guesses: a post / upscale pass dropped or reading another texture for one frame. NEXT (in scope): the ON run of da88fb9ef+ answers whether (B) removed it (blur flashes count); if not, the DLSS input object -> host texture per frame (streamline upscale inputs) is the next instrument. Run 094556 cannot be compared (its recording is a static night menu scene; the start state was not reached).
- Item 3 '44.7 MB vs Larp 0.4 MB': the comparison was wrong. Larp's frame line 'copies X MB' counts only its shadow refresh copies at preparing (Larp larp-gpu host.rs 12260-12261 / 12410-12428 PREPARING[1] += shadow.update / take_exact). Its fed-heap sends and taken buffers' own copies are not in it, and its log has no fed-heap line (U_Lim: Larp's volume there is unmeasured). Ours, 111140: 43.5 MB sent a frame = fed-heap announcements 25-26 MB (write-back 16-17 + transient released 11-12) + taken buffers' whole copies at write-lock close ~18 MB (71-76 a frame): both are Larp's routes (heapfeed.rs `written`; wcheap.rs 787-800 `taken_written`). The comparable number to Larp's 0.4 MB is our frame line's 'copies up 3.1 ms 11.3 MB'; its split by population is NOT read yet (U_Lim; kept in scope).

### (A) The bald hair: cause and fix (eab96d470)
CAUSE (CODE + logs): stage 10a 27c74874f made `larp_path::feed_leaves` keep our DrawBlock announcement (the instance block `drawpacket_build` fills by memory copy, pointer at item +0x58) out of the fed heap. HEAP-HOOKS-4 S2 (notes\current\HEAP-HOOKS-4.md) had caught exactly those stores on fed-range pages that NO other announcement names (ours or Larp's). Without it the card reads an older frame's per-instance bytes = hair not drawn, and the user's 'stale data'. Evidence: run 094556 (hair) heapfeed 'draw instance block 117-524 a frame' fed; runs 104122 and 111140 (bald) 'FEED EVENTS ... draw instance blocks 1,633-2,404 (1.0-1.4 MB) NOT given to the feed'. c2bf60f37's slot fix was real (298 -> 0 'title slot past the host heap') but not the hair.
FIX: under the path a draw's instance block and a table fill go to the feed (counted 'GIVEN TO THE FEED AGAIN'); the view slot's free stays out (Larp). `VICTORY_LARP_FEED_EVENTS=larp` = stage-10 set (A/B), `=ours` = all. Deviation from Larp (a8d0dee apps/larp/src/heap_events.rs 1208-1224 announces the 92-byte record alone), justified by HEAP-HOOKS-4's catch on this image.
TEST: `larp_path::tests::a_draws_instance_block_reaches_the_feed_under_the_path` (fails on the stage-10 code; `LARP_PATH_MUSTFAIL_A=1` FAILED as required).

### (B) Dynamic slots ran out in 111140 (da88fb9ef)
'no free dynamic descriptor slots: a table is not made n=128', 'a draw whose descriptor table found no free slots is dropped', TABLE-LISTS 'dropped with the draw' up to 20.4 a frame (09:14:36). CAUSE (CODE): c2bf60f37 took Larp's layout (2^17 dynamic) but every host list still took a 128-slot slab (`State::alloc_dynamic`, RAZDA4A-XEN) at its first dynamic slot; ~424 list resets a frame x 128 x 2-3 frames in flight > 2^17. PORTED FROM LARP (a8d0dee draw.rs 1410-1411 `SINGLES_AT_ONCE`, 6083-6103 `single`, 3396): under the staged path single slots 16 at a time (else 1), runs by themselves, no slab (`State::larp_single`). TEST `draw::table_lists::tests::a_lists_single_slots_are_larps_sixteen_at_a_time` (device; `LARP_PATH_MUSTFAIL=1` FAILED as required).

### Item 1 (da88fb9ef): staged route admission counters
TABLE-LISTS line clause 'STAGED ROUTE ADMISSION (stage 11 item 1) lists asked with the stage on N = listed by staged views + of a view heap without the region + made afresh, an entry past the title's host slots + made afresh, other, unaccounted 0 (must be 0); entries left null, constant entries'. The 104122 '0 staged views' was c2bf60f37's cause (the cap); 111140 shows 30-60 k staged views a frame.

### Item 2: who holds the frame (stack capture logs\prof\20261208-111140-...stacks.txt, MEASURED, sampled window)
Our submitting thread waits for work 32 % (does not hold the frame). The TITLE's threads, summed over threads (thread-%): `wcheap::check::now` 41.7 (hash of the whole taken buffer at every write-lock close, read through `read_title` = a VirtualQuery per region) and `heapfeed::written` 43.5, of which ~38 waiting on the feed's lock (`lock_contended`); inside the lock `larp_path::feed::queue_owned` asked `QueryWorkingSetEx` (`texture::committed`) per close; 'reading title memory' 3.8-4.3 ms a frame (094556: 1.6-2.1). PORTED FROM LARP: `check::now` only in the check mode / diagnostics (Larp wcheap.rs 795-797, `#[cfg(feature = "diagnostics")]`), counted 'closes left unhashed'; the owned read by the fault-safe copy (Larp shadow.rs `read` / `read_in_place`: safecopy, no kernel question) when VICTORY_SAFE_COPY is on. Commit below. Expected (GUESS): title threads' share in our code falls by ~0.4 thread, the feed's lock held 5-18 ms falls by the query time.

### ON-run fields for MAX (=1, same profile as larppath10)
- Head crop of Jason, frames at 20 s and 60 s (hair). larp path 'FEED EVENTS ... GIVEN TO THE FEED AGAIN draw instance blocks >0'.
- No 'no free dynamic descriptor slots' WARN; TABLE-LISTS 'dropped with the draw 0.0'; 'STAGED ROUTE ADMISSION ... unaccounted 0'.
- Blur: `ffmpeg -i <rec> -vf "fps=10,crop=1400:900:450:150,scale=700:-1,blurdetect=block_width=32:block_height=32,metadata=print:file=b.txt" -f null -`: values > 7 = flashes (111140: ~20 in 119 s).
- wcheap line 'closes left unhashed' ~71 a frame, 'hashed 0.0'; heapfeed 'the feed's lock held' (111140: 5-18 ms); larp path owned 'reading title memory' (111140: 2.2-4.3 ms); frame ms and 'no work' idle.

Sources: graphify-notes (hair / HEAP-HOOKS / Larp copies queries, before hand searches), graphify-code (feed / DLSS input queries; the graph predates stage 9-10 code, so the tree was read by file); Larp a8d0dee read by file:line; graphify-kit and Exa unused (no title-visible rule changes: which announcements feed a host buffer and how host slots are handed out are SILENT host-side matters).

### 22b. Supervisor restart 11:4x: EVERY visual bug in run 111140's recording (recordings\larppath10-1112.mkv), with its cause and status

Method: blur metric on every 10th frame of each recording (ffmpeg blurdetect, crop 1400:900:450:150; a flash = a frame whose value is >1.25x the median of its 6 neighbours and >0.6 above it), the 30-frame sheet + crop + A-B-A blink at 30 s, flash frames and their neighbours side by side, per-second counters from the run log. Recording start 09:13:00.9 UTC (rec.json), so recording second s = log 09:13:00.9 + s.

| # | bug seen in 111140 | in 094556 / 104122 | cause | status |
|---|---|---|---|---|
| 1 | Jason bald | hair / bald | draw instance blocks no longer fed (stage 10a), sec. 22 A | FIXED in code eab96d470 (fed again; A/B VICTORY_LARP_FEED_EVENTS=larp); test fails on old code |
| 2 | "stale data" | - / yes | same as 1: 1,600-2,400 instance blocks a frame (1.0-1.4 MB) with stale bytes on the card | FIXED with 1 |
| 3 | draws dropped at 09:12:14 ('no free dynamic descriptor slots n=128') | no / no | 128-slot slab per host list on Larp's 2^17 dynamic slots | FIXED in code da88fb9ef (Larp single, 16 at a time); one WARN only, BEFORE the recording began, so not a cause of anything in the recording |
| 4 | BLUR FLASHES: one game frame blurred, about 1.1-1.2x zoomed (vertically stretched), same pose as its neighbours | 0 in 71 s (094556, night shop front, other place) / 2 in 82 s (104122, same street, pager off) | U_Lim, narrowed below | OPEN, IN SCOPE |
| 5 | idle-camera cuts at 44.5 / 64.5 / 78.5 s | yes / yes | the title's idle camera | NOT A BUG |
| 6 | black sign post | same | the asset | NOT A BUG |
| 7 | 104-161 draws a frame dropped (no pipeline) | 227 a frame (094556) | pipelines not made yet | PRE-EXISTING, not this path |
Nothing else was found: the 30-frame sheet + foliage / kerb crop + blink map at 30 s are clean (no flicker, no smear, no haze), and the brightness is steady.

BLUR, 111140: 35 flashes in 119.5 s: 5.1, 8.0, 8.9, 9.3, 9.6, 9.9, 10.2, 10.7, 11.8, 12.2-12.3, 13.7, 14.0, 14.8-15.2, 15.6, 15.9, 16.1, 16.5, 17.2-17.3, 18.3, 18.6, 21.9-22.0, then single ones at 45.6, 65.1, 79.5, 92.7, 95.8, 101.8, 109.5 s. That makes 26 between 8 and 19 s (log 09:13:09-09:13:20).
Ruled OUT for the dense flashes, each from the log at those seconds (MEASURED):
- The pager (VICTORY_TEX_LARP_PAGER=1) as their source: it is QUIET then (0.2-0.7 blocks handed out a frame, 0.3-0.8 commits) and BUSY after them (09:13:20-09:13:32: 8-9.5 blocks, 21-66 commits a frame) when the flashes stop. Anti-correlated. It is still one of the two differences from 104122, and only one launch with the pager alone off can clear it completely.
- Dropped draws: TABLE-LISTS 'dropped with the draw' is 0.0 in every second 09:13:06-09:13:17.
- Dynamic slot exhaustion: one WARN in the whole run, at 09:12:14.
- WARN / ERROR lines: none between 09:13:05 and 09:13:25.
- The DLSS input size: the scene is 2227x1252 -> 3840x2160 the whole time, and DLSS takes every frame (0 failed, 0 no upscaling).
- The stage clause 'changes told 0.0, views cleared 0.0' (my first lead): MISLABELLED. It showed N::Releases (releases told by `forgot`), not the changes `changed` is told, and the views kept by address that a change meets (N::MetPlaced) were not printed at all. So it is not evidence that changes go untold. FIXED in the line (stage 11 B commit): 'changes told' = the SEQ count, plus 'releases told' and 'views kept by address met by a change'. Test b_the_stage_clause_counts_the_changes_told fails on the old text and under LARP_PATH_MUSTFAIL.
What differs between 104122 (2 flashes) and 111140 (35) (env diff = VICTORY_TEX_LARP_PAGER only; exe adds c2bf60f37 + 830aa903a): the staged descriptor route RUNS in 111140 (3,000-4,200 staged views made a frame; 104122: about 0) and the pager is placed.
Leading hypothesis (GUESS, CODE-reasoned): a staged view of a PLACED texture is made at the draw on our submitting thread, by `resource::object_at(address)`: which title object lies at the address WHEN THE VIEW IS MADE. The title re-creates transient targets at the same addresses during the frame (`object_changed` is told at each creation), so a view made after the title has moved on can bind a later object at that address: a downsampled post chain target in place of the full picture (blurred, another size, hence the zoom). The old record round made views at a different moment and showed it 2 times in 82 s.
NEXT (needs one launch: the run answers it, MAX's call): run de69454e9 (or later) with VICTORY_LARP_STAGE=0 and VICTORY_LARP_STAGE=1 (launch switch; two launches) at the street spot, then the blur metric. If =0 is clean, the fix is the moment `object_at` is asked: the object at the address as of the title's draw, not at our making. That needs a draw-time object stamp (not ported yet: Larp's equivalent not yet read, U_Lim).

RUN 20261208-113555 (MAX, de69454e9 = da88fb9ef + 677f82357, profile larppath10, pager ON), read from the log while it ran: the title NEVER LEFT LOADING. Fed heap announced 0.0 the whole 8 minutes; 'first bind' 11 (111140: 3,189); start state NOT reached; pager stuck at 'place calls replaced 45, in use 271.3 MB' from 09:36:08. 111140 sat on the SAME plateau (45 / 271.3 MB) for 5 s (09:11:53-09:11:57) and then went on (first world pipelines 09:11:57.58, frame 4918). The early WARN set is identical to 111140. Cause U_Lim: of my commits, only 677f82357 runs on the title's threads at that point (wcheap close not hashed; queue_owned's fault-safe copy, which only runs with the feed, and the feed was empty); da88fb9ef (singles) runs at draws, and there were none. A random loading stall is not excluded. Needed: a stack capture of the stuck process (logs\prof, as for 111140); and the one-switch A/B for 677f82357's title-thread part, added in the stage 11 B commit: VICTORY_LARP_CLOSE_CHECK=1 (launch) hashes the closes again under the path. The fault-safe copy's A/B is VICTORY_SAFE_COPY=0.

### 22c. Item 3 (supervisor restart 11:5x): the copies by population, MEASURED from the logs (accounting line 'COPIES BY POPULATION', averaged over gameplay seconds = fed heap announced > 1,000)
Parser: scratchpad pop.py / fills.py (same fields as the line). Per frame, MB and ms on the submitting thread:

| population | route (who serves it) | 094556 (143 s) | 104122 (218 s) | 111140 (191 s) |
|---|---|---|---|---|
| fed heap: queued announcements | Larp feed | 28.5 MB, taken 8.33 ms | 27.4 MB, 8.33 ms | 26.1 MB, 8.64 ms |
| fed heap: sent ahead on the copy queue | Larp feed (copy queue) | 45.9 MB, rec+send 5.13 ms | 45.7 MB, 4.24 ms | 44.2 MB, 3.66 ms |
| taken / owned buffers, write-lock closes sent whole | Larp wcheap taken / owned | 18.1 MB, 1.76 ms reading | 18.3 MB, 2.44 ms | 18.2 MB, 3.11 ms |
| OURS ON THE FED HEAP (must be 0) | - | 0.000 MB (1.1 copies) | 0.000 (0.7) | 0.000 (0.7) |
| Larp's pieces / ours on them | Larp pieces | 0 / 0.012 MB | 0 / 0 | 0 / 0 |
| heap parts outside the fed range (our twin) | ours named | 0 | 0 | 0 |
| pager windows | Larp finals by parts | 2.42 MB 0.36 ms | 2.53 MB 0.49 ms | 2.31 MB 0.70 ms |
| the card's own copies (two-sided) | Larp mirrored update | 2.24 MB 0.60 ms | 2.20 MB 1.09 ms | 2.09 MB 1.76 ms |
| other title memory (mirrored; uploaded / wcheap) | Larp shadow refresh, one asking | 0.000 MB (5,774 nothing-new checks) 0.53 ms | 0.000 (5,896) 0.61 ms | 0.000 (5,882) 0.54 ms |
| CPU fills of the lists | Larp FillTable/Root/Footprint + ours named | 2.26 MB (2,725 fills) | 5.54 MB (11,506) | 5.02 MB (10,017) |
|   of them lists stages' constants outside the heap view | Larp FillTable draw.rs 1582 | 1.38 MB (2,596) | 4.52 MB (11,265) | 4.03 MB (9,773) |
|   table constant views on our translation | Larp FillTable (I_Lim inside the fed range) | 0.31 MB (120) | 0.48 (247) | 0.46 (238) |
|   texture copies' footprints / host RT | Larp FillFootprint / ours named | 0.15 / 0.42 MB | 0.15 / 0.40 | 0.15 / 0.39 |
|   their wall (copy engine line, old path) | | 0.34 ms | 1.35 ms | 1.21 ms |
| the title's copy commands | Larp | 0.11 MB 0.48 ms | 0.12 MB 0.30 ms | 0.12 MB 0.28 ms |
| SUM of the rows besides the fed heap (= the frame line's 'copies X MB') | | 7.04 MB | 10.39 MB | 9.54 MB |

Unaccounted: 0 by construction of the line (each copy is put on one row at its site; 'ours on the fed heap' ~0.7 copies of 0 bytes).
Answers:
- The '11.3 MB' MAX read for 104122 is these rows (10.4 MB average; 11.3 at that second). 5.5 MB of it (53 %) is CPU table fills, 97 % of which are Larp's own FillTable route (lists stages' constants outside the heap view), not ours.
- Comparable with Larp's 'copies ~0.4 MB' (Larp counts its shadow refresh copies only, host.rs 12260 / 12410-12428): our pager windows + card's own copies + mirrored + copy commands = 4.4-4.8 MB a frame against ~0.4. That is about 4.4 MB more, all on Larp's routes; Larp's per-population figures are not logged (U_Lim on Larp's side: only its total is printed, and it was measured at another spot).
- The fills grew 1.4 -> 4.0-4.5 MB from 094556 to 104122/111140: 0.62 -> 1.6-1.7 fills per draw (4,157 draws in 094556 at the night shop front, 5,600-7,000 in the daylight street). Both the place and the build differ (stage 9/10 came between 6d06a9f12 and d95e1eff7), so the growth is U_Lim: place or code. One launch of de69454e9+ at the night shop front, or of 6d06a9f12 at the street, splits them.
- The ms per population was vacuous for the fills row (0.000 ms beside 10,000 fills): the gathered fills were noted with no time. FIXED in the stage 11 item 3 commit: the batch's wall goes on the row (`Batch::fill`, host.rs); test item3_gathered_fills_carry_their_wall_on_the_population_row.
- Fed heap (26-28 MB queued, 44-46 MB sent ahead) and taken closes (18 MB) are Larp's delivery routes and are not in Larp's 0.4 either (sec. 22 item 3).
