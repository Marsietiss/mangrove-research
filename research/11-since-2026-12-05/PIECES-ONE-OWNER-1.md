# PIECES-ONE-OWNER-1: one owner for the title's CPU-written upload buffers, the Larp way (Opus 5.5, 2026-12-07 23:0x-)

No game launched by this task.
Branch `max/pieces-one-owner` (worktree `W\build-pieces-one-owner`, from integration 7b464d7fa), commit **a857494b5**, merges cleanly with integration 4e48d3aad (git merge-tree). Queued on the merge train with owner PIECES-ONE-OWNER-1.

## What changed in the brief, and why
- First brief: remove the old +0x18 window copies' asking / refresh / copy / fill for bytes live pieces own.
- MAX 23:06 corrected the premise (STRETCH-PIECES-1's census of run 225452): only ~370 of ~117,000 lookups a frame touch windows A/B over live pieces. Removing that path alone saves almost nothing.
- MAX 23:07-23:08 retargeted: (1) a population table of ALL our ask / refresh / fill / copy bookkeeping with Larp's handling of each; (2) this task builds the LARGEST row. Done: `notes\current\PIECES-ONE-OWNER-1-TABLE.md` (rows P1-P8, file:line ours and Larp's). MAX gave the other rows to ONE-OWNER-HEAP-1 / -PIECES-1 / -PAGER-1 / -TEX-1.
- The piece-owned window case (the first brief's item) is in the table as part of P5 (pager windows, ONE-OWNER-PAGER-1) and P3 (pieces' refresh steps, ONE-OWNER-PIECES-1). NOT built here; said plainly.

## Row P1 (mine): CPU-written buffer objects of the write-combined heap + GPU-coherent memory
MEASURED (run 20261207-225452, per frame): 547.5 two-sided card copy refreshes that copy (wc 480.2 = 3.02 MB, coherent 67.2 = 0.25 MB), every one refused by finals as "not final, outside window B" (finals line), all on WATCHED copies, so all in the submission's one write-watch asking (the ASK stage, 9.03 ms of the 20.16 ms preparing; kernel_asks 218 calls 5.52 ms on the submitting thread).

Why finals (LEAD-OUTSIDE-1) never removed them, CODE:
1. The asking is made BEFORE any refresh: `host.rs:13628-13669` asks `watch::ask_once(asked_gather(runs))`, and `asked_gather` (`host.rs:5907`, and `asked_spans` `:5883`, `asked_spans_split` `:6108`, the flush askings `:18328` / `:18660`) takes every refresh step of every watched copy (`Shadow::asked_ahead`, `shadow.rs:7032`). finals only skips inside `Shadow::update`, after the asking.
2. wcheap feeds finals' class WcHeap only at mode-2 unlocks of buffers whose resource it knows (`wcheap.rs:459-475`): the title's discard / no-overwrite locks (4 / 5) and ring members never become final.

How Larp does it: `crates/larp-gpu/src/bufobj.rs:1-50` (class "uploaded"): decided at `gbuf_create_resource` (`bufobj.rs:311` `decide`); its host copy is in card memory; the whole object goes up from title memory at each close of a write lock, seen opened or not (`wcheap.rs:750-772` `unlocking` -> `bufobj::lock_closing` / `closed`); "nothing asks the write watch, refreshes, snapshots, compares or writes back for it"; it leaves the class on a read lock, declared shader writes, a title copy into it, a layer write (`bufobj.rs:216` `leave`).

## Built: `VICTORY_UPLOADED=0|count|1` (launch; default 0 = old path)
Needs `VICTORY_WCHEAP=check|1` at launch (its hooks feed the book). Without it: refused and said (`NOT IN FORCE` WARN and line).
| file | what |
|---|---|
| `crates/victory-gpu/src/uploaded.rs` (new) | the book (objects by memory, generation, open write locks, takers per copy with the hash of the bytes they took), Larp's rule `decide`, events, `judge` (verdict per refresh), live check, admission line |
| `wcheap.rs` `created` / `locked` / `unlocking` / `released` | one call each into `uploaded` (the same hooks Larp uses: creation, `tex_lock`, `tex_unlock`, `gbuf_release_parts`) |
| `shadow.rs` `Shadow::update_inner` -> `update_uploaded` | every refresh past the in-place / empty checks is a candidate with one verdict. Live: SKIP returns 0 (no asking, no copy); TAKE / OPEN / HANDBACK copy the object's span whole with no asking (`take_uploaded`: the unwatched route, `dnm_skip` then `copy`); refused verdicts run finals' or the old path as before, timed. Count: the old path always runs |
| `shadow.rs` `nothing_new` / `nothing_new_snap` | live: the class answers the pre-checks (SKIP = nothing new; TAKE = update) |
| `shadow.rs` `Shadow::asked_ahead_at` + `host.rs` 6 sites (`asked_spans`, `asked_gather`'s front-sum predicate, `line_ahead_spans`, `asked_spans_split`, both flush askings) | live: a refresh range the class owns leaves the write-watch askings made ahead. Off: `asked_ahead` exactly (one load more) |
| `watch.rs` `kernel_will_write` / `kernel_writing` / `title_memory_remapped` / `_unmapping`, `copyengine.rs` `ours_writing_as` | a write of ours (landing, kernel file read, a title copy we carry out) gives the objects there a new generation; unranged: all; remap / unmap ends them |
| `host.rs` frame lines | the admission line after finals' |

Verdicts (each candidate exactly one): SKIP (this copy took the current generation) / TAKE whole (newer generation) / TAKE whole, not noted (a write lock open now; Larp `note_open_use`) / HANDED BACK (left the class: each copy that held it takes it whole once, then the old path) / refused: no object holds the range / the object left / shaders write the copy (the object leaves) / another copy's flights hold its bytes / the copy holds card-left bytes (unified_back / wcnoback: a whole take would put title bytes over the card's).
Ours vs Larp: borrowed-memory creations are NOT in the class (Larp takes them with a `gbuf_release` detour we do not have; counted "borrowed"). Our copy stays the generic copy (Larp makes its own card copy); the take is the unwatched copy route.

## Explicit hand-back (nothing goes stale)
A read lock or declared shader writes make the object leave (generation raised). Each copy that held it then takes it whole once (HANDBACK) before the old path's write watch owns it. Our whole takes never mark the copy's journal fresh, so the write watch, taking over, can only copy more, never less (CODE: `update_free_legacy` compares the copy's own page stamps).

## Observers (absence of evidence is not evidence of absence)
- VIOLATIONS: the object's title bytes hashed at each take (objects up to 256 KiB) and again at a skip; a difference = a CPU write with no lock event. count: every skip checked; 1: every `VICTORY_UPLOADED_CHECK_EVERY`th (default 8), and a violating object is taken whole at once. A page-granular compare with the old path's copies would be wrong (objects share pages; a neighbour's write makes the old path copy unchanged bytes), so the observer is the bytes.
- Positive control: takes after a close whose bytes differ from the copy's last take. 0 prints `NOT EXERCISED`.
- `unaccounted` (candidates minus verdicts; creations minus buckets) must be 0; a test makes it 1.

## Contract (docs\contracts, kit 10.0.26100.9661)
- CP-A25 (a submission reads the title's bytes at that submission): kept while the title's statement holds (every CPU write to these objects is inside a `tex_lock` ... `tex_unlock` window; Larp's analysis). That is a TITLE rule, not a console rule: SILENT on the console side, measured by VIOLATIONS. Off by default; the user's sign-off before any default.
- LD-A1 / MEM-A26: unchanged (no shader writes these objects; a declared one makes the object leave first).
- LD-A1 / CP-A25 for pieces (the first brief's rule): NOT changed by this branch.

## Tests (module only, through tools\lock)
Through tools\lock (logs\pieces-one-owner-test1/2/3.log, -check.log):
- `cargo test -p victory-gpu --lib -- --test-threads=1 uploaded wcheap finals every_victory_variable_read_is_declared`: 26 passed, 1 failed. The failure is `switches::tests::every_victory_variable_read_is_declared`, PRE-EXISTING: it names 18 other tasks' undeclared switches (CARD_STEPS_COUNT/_LEARN, CODE_SPLICE, LATE_FILLS, LEARN_FORGET, OWN_BARRIERS, RT_DUMP_*, SHADER_XLATE_FAST_HASH, TWIN_HYBRID_MAP/OFFSETS_MAP/RANGES_RULE, WATER_TURQ, WAVE_DEP_SOURCE, WAVE_TOO_WIDE, XLATE_FAST_SOURCE), not VICTORY_UPLOADED / _CHECK_EVERY. uploaded 6/6, wcheap 8/8, finals 11/11 passed.
- Must-fail PROVEN: `PIECES_ONE_OWNER_MUSTFAIL=1` (switch off = 7b464d7fa behaviour): `one_owner_skip_neither_asks_nor_copies_and_a_close_takes_whole ... FAILED` at tests.rs:216 (the old path takes the 16 bytes asked, not the object; it would then ask and copy the unannounced change).
- `cargo check -p victory-gpu -p victory` (non-test): exit 0, no warning from the new code.
Tests: `uploaded_decide_follows_larps_rule`, `uploaded_generations_follow_the_lock_events`, `uploaded_leaving_hands_back_once_per_copy_that_held_it`, `uploaded_check_finds_a_write_with_no_event_and_the_control_fires`, `uploaded_line_accounts_every_candidate_and_creation`, `one_owner_skip_neither_asks_nor_copies_and_a_close_takes_whole` (through a real `Shadow`).

## For MAX: the profile line and the log lines
Add to `play-coolfox\profile-larpmem1.txt` (beside `VICTORY_WCHEAP=1`; launch switch):
`VICTORY_UPLOADED=count` for the first launch (nothing changes; VIOLATIONS must read 0.00 with the control > 0), then `VICTORY_UPLOADED=1`. If the user wants one launch only: `VICTORY_UPLOADED=1` (the sampled check still runs and takes a violating object whole).
Engaged (target victory_gpu::host, beside the finals line), `uploaded (VICTORY_UPLOADED=Live, PIECES-ONE-OWNER-1, Larp bufobj 'uploaded' port) per frame:`
- `book alive N objects` N > 0; `CREATIONS c = IN CLASS k + out [...] + unaccounted 0`.
- `REFRESHES candidates C [two-sided card copy ~547 ...] = SKIP s + TAKE t + ... + unaccounted 0`; `OWNED BY THE CLASS o, still on the old path p`: the drop is o.
- `write-watch asking: ranges left out a (MB)`: a > 0 = the asking lost them.
- `VIOLATIONS 0.00 ... of checked k` with k > 0; `positive control: takes that saw changed bytes` > 0.
The drop, in the lines that already exist: `preparing split`: `ask` (was 9.03 ms) and `kernel_asks` on the submitting thread (was 218 calls 5.52 ms); COPY ENGINE `two-sided card copy 547.5 3.271` refreshes (the copies stay for TAKEs, fall for SKIPs); finals `[two-sided card copy] candidates 547.5` falls by the class's share.
If `out [borrowed memory ...]` is the large bucket and IN CLASS small, the refreshed WC buffers are borrowed-memory objects: the next step is Larp's borrowed rule with a `gbuf_release` detour (I_Lim).

## Sources
graphify-code / graphify-notes queried (the code snapshot has no nodes for uploaded / finals / wcheap / larp_pieces; files read in the worktree). Larp donor read at the file:line above. Kit: rule ids from docs\contracts only. Exa: not needed (no driver question).
