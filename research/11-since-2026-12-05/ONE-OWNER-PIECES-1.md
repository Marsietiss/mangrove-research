# ONE-OWNER-PIECES-1: Larp pieces without a refresh step per ask, and a cheaper ask (row P3 of PIECES-ONE-OWNER-1-TABLE) (Opus 5.5, 2026-12-07 ~23:3x)

No game launched by this task (agents never launch; the user forbids any launch until all bookkeeping rows are fixed).
Branch `max/one-owner-pieces` (worktree `W\build-one-owner-pieces`, from integration 4e48d3aad, which has STRETCH-PIECES-1's `VICTORY_LARP_PIECES_ALIAS`). Commit **c85288b4d**, queued on the merge train (owner ONE-OWNER-PIECES-1).
Labels: MEASURED (log line named), CODE (file:line), GUESS.

## Answer first
- **What the step was (CODE).** Every ask of a piece number (`shadow.rs:13399` `lookup` -> `larp_pieces::answer`) returns the slot's copy, and the caller's `Shadow::refresh` made a refresh step on its list (`host.rs` `defer_refresh`: a hash-set insert, an Arc clone of the ONE slot copy every recording thread shares, a `Step` push). At submission that step goes through `Batch::add` and every walk over the steps (`prepared_ranges`, front summary, LANE-PAR claims, `flush_all`), and then does nothing: a slot copy is in place (`Shadow::update_inner` returns 0 for `place.is_some()`, shadow.rs ~9053; `stretch_refresh` returns for in place; `asked_ahead` is false for NOT_WATCHED). Its one real user was the demoted-piece re-send: `HostList::larp_asked` (host.rs ~15761) read the steps at numbers. MEASURED (run 20261207-225452, line 17966): asks answered 20,890 a frame (+460 uncovered) = ~20.9k refresh steps; asks 5.588 ms/frame on all threads over 21,351 asks (cached mode: 13,763 from the thread's cache, 7,587 looked up); send 2.148 ms, of which asked ranges 0.418 (12,023 ranges a frame).
- **Larp (CODE, `W\ref\larp-scout-20261207`):** `crates/larp-gpu/src/shadow.rs:1846` `refresh` -> `owned_use` for a buffer of pieces: the list only holds the copy, no step; `crates/larp-gpu/src/pieces.rs:935` `answer`: the slot's copy by index, no book look.
- **The change**, switch `VICTORY_LARP_PIECES_STEPS` / live `larp_pieces_steps` = `0` (default) | `count` | `1`, strict, only with `VICTORY_LARP_PIECES=live|liveplus` (a slot copy exists only then):
  - `1`: a read of a slot copy takes **no refresh step**; the number range goes into the list's **read log** (`larp_pieces::ReadLog`, a `Vec<[from, to)>`, a read touching the last range joins it), kept until the list's reset like the steps. `larp_asked` reads the log beside the steps, so the demoted-piece re-send sees exactly the lists that read a piece, **including a piece demoted after the list was recorded** (premise check at a later send, a UAV made over it). The brief's form ("demoted pieces keep their step") cannot see that case: the step is decided at recording, the demotion comes later; the must-fail `forget` arm below shows the stale result.
  - `1`: an **ask** of a number is answered from the asking thread's memory of the **piece** that covered an earlier ask on the same 64 KiB tile (`core::covered_by_piece`), at any offset and length inside it, while no piece on that tile was made or ended (the tile generation of LARP-SEND-1); the book (CORE read lock + BTreeMap) only on a miss. The per-(address, length) memory of `larp_pieces_asks=cached` missed 35% (MEASURED above). With the step gone the slot copy's shared refcount is cloned once per ask (by `lookup`) instead of twice.
  - `count`: the old path, counted as would-be taken off. `0`: the old path; one per-thread-group counter add per slot read (the line's candidates), nothing else.
- **Correctness:** unchanged by construction for non-demoted pieces (their step copied nothing; their bytes go up at making, fills and our writes only, as before); demoted pieces are re-sent for the same lists as before (the log holds the same ranges the steps held), also for the demoted-after-recording case. Tests below.

## Removed paths (file:line in the worktree)
| path | where | with `1` |
|---|---|---|
| refresh step per read of a slot copy | `shadow.rs:7088` `Shadow::refresh` -> `host.rs` `defer_refresh` | gone: `HostList::larp_slot_read` (host.rs ~15785) notes the range, returns |
| aside refresh steps of slot copies (heap buffer views pass) | `host.rs:14820` `take_coming` splice | slot copies filtered into the log the same way |
| per-step submit work for those steps | `host.rs` `Batch::add` ~17874, `flush_all` ~18631, `prepared_ranges` ~5372, front summary / LANE-PAR walks | no steps to walk |
| the book look per ask | `larp_pieces.rs` `answer_on` -> `answer_cached`/`answer_untimed` (`core().covering` under CORE's read lock) | `answer_lean` (larp_pieces.rs ~1375) -> `core::covered_by_piece` (core.rs ~347); book only on a miss (`Core::covering_span`) |
| kept | `card.rs` send, `take_with`, demotion, F2, premise check, fills, ups at making | unchanged |

## Admission line (per frame, in the `larp pieces (LARP-PIECES-1 G2-5, ...` line, target `victory_gpu::host`, last clause)
`slot reads (ONE-OWNER-PIECES-1, larp_pieces_steps=1): candidates C = taken off our path (no refresh step; range kept in the list's read log for the demoted-piece re-send) T + still a refresh step: switch at 0 K, count (would be taken off) W + unaccounted 0; refresh steps removed T/frame; asks of numbers: answered from the thread's piece memory H, book looks M`
- Engaged: `larp_pieces_steps=1` and T ~ C ~ asks answered (~20.9k at 225452's spot). With `0`, K ~ C (the steps that the old path makes: the "before" of the same launch).
- Positive control: if asks are answered but C is 0 the clause says `NOT REACHED` (hook or observer broken; a zero proves nothing); `NOT EXERCISED` with no slot read at all.
- Unaccounted: candidate and outcome are two adds on the same per-thread counter line; a window boundary between them can show +-1 (said, not a bucket).
- The drop, same launch, ABAB live (`larp_pieces_steps` 0 -> 1 -> 0 -> 1): `asks (all threads, every 16th timed) X ms/frame` (was 5.588), `send split ... asked ranges` (was 0.418), the `preparing split` line's steps / ask, and the copy-engine/steps counts (`list steps: refresh` was 35.8k: expect ~20.9k fewer). Demoted re-sends must stay as with 0: `demoted re-sent R ... demoted not asked by the submission Q` and `write watch (tracked): WRONG 0.00`.

## Profile line (profile-larpmem1.txt)
`VICTORY_LARP_PIECES_STEPS=1` (beside `VICTORY_LARP_PIECES=liveplus`; live, so it may also be flipped by `set_switch larp_pieces_steps` for ABAB; with STRETCH-PIECES-1's `VICTORY_LARP_PIECES_ALIAS=1` at launch).

## Contract (docs\contracts)
- CP-A25 (bytes a submission reads are the title's at that submission): for demoted pieces KEPT as before (same re-send ranges; also the demoted-after-recording case, test); for non-demoted pieces the LARP-PIECES-1 sec. 3 exception stands unchanged (their step never copied).
- LD-A1: unchanged (no write path touched). CP-A14 / MEM rules: unchanged. Title-visible behaviour: none changed; host bookkeeping only. Our design rule "the title wins, told after every piece" is not changed by this switch.

## Tests (module, through tools\lock, `cargo test -p victory-gpu --lib larp_pieces -- --test-threads=1`)
RESULTS: see the section "Test output" at the end (filled from the log files `W\logs\one-owner-pieces-test*.log`).
- `one_owner_pieces_slot_reads_take_no_step_and_the_resend_still_sees_them` (MUST FAIL on 4e48d3aad's behaviour: `ONE_OWNER_PIECES_MUSTFAIL=1` runs it with the switch at 0; and with the log dropped: `ONE_OWNER_PIECES_MUSTFAIL=forget`).
- `one_owner_pieces_steps_off_and_count_keep_every_step` (default and count: a step per read, counted by reason; NOT REACHED control).
- `one_owner_pieces_piece_memory_follows_bounds_makes_and_ends` (must fail if the memory ignored the piece's bounds or the tile generation).

## Sources
- graphify-code (asked 23:2x): `lookup` shadow.rs, `Shadow`, `.refresh()`, `.asked_ahead()`; the snapshot has no `larp_pieces` nodes, so its files were read in the worktree. graphify-notes: LIST-STEPS-2, REFRESH-CAUSE-1 hits; the pieces notes read by path (PIECES-ONE-OWNER-1-TABLE, LARP-PIECES-1, LARP-SEND-1, LARP-STALL-1, LARP-TRACE-1, STRETCH-PIECES-1).
- Kit: not opened (host-only bookkeeping, no title-visible change; contract rows named above from docs\contracts ids in LARP-PIECES-1 sec. 3). Exa: not used (no driver / D3D12 question).
- MEASURED: run 20261207-225452 victory.log line 17966 (pieces line). PROFILER: NO CAPTURE (no launch allowed); the line's timers (asks every 16th timed, send split) are the measurement for the arm.
- Not measured: the ms saved (needs MAX's launch).

## Test output (all through tools\lock)
- `cargo test -p victory-gpu --lib larp_pieces -- --test-threads=1` at c85288b4d: **test result: ok. 38 passed; 0 failed** (35 existing + 3 new; `logs\one-owner-pieces-test3.log`, also test1.log before the last test edit). Warnings in larp_pieces: all pre-existing (Reader variants, NoCard, `kind`, `has_object`, card.rs `len`).
- Must-fail, PROVEN:
  - `ONE_OWNER_PIECES_MUSTFAIL=1` (switch at 0 = 4e48d3aad's behaviour): `one_owner_pieces_slot_reads_take_no_step_and_the_resend_still_sees_them ... FAILED` at tests.rs:1156 "no refresh step for a slot read: 1000 + 1" (exit 101; test2.log).
  - `ONE_OWNER_PIECES_MUSTFAIL=forget` (no step and nothing kept, the brief's first form without the log): FAILED at tests.rs:1165 "the list that read it sends the demoted piece", left [] right [(R+0x100, 0x40, 1, true)] (exit 101; test3.log): the demoted-after-recording piece would be read stale.
  - `one_owner_pieces_piece_memory_follows_bounds_makes_and_ends`: asks at 40 offsets/lengths inside a piece: 2 book looks, 40 from memory; past the end not covered; after the end of the piece not covered.
- `cargo check -p victory-gpu -p victory-hle`: exit 0 (test2.log).
- Not tested here: the host glue (`HostList::larp_slot_read`, `larp_asked`, `take_coming` filter, `Shadow::refresh` hook) needs a device; it is 3 short hunks, read by hand. Not measured: the ms (needs MAX's launch).
