# ONE-OWNER-REVIEW-2: independent review of max/one-owner-heap 6b11f48e9 and max/one-owner-tex e475a3605 (Opus 5.5, 2026-12-07 ~23:40-00:05, no game, no code edits)

Diffs read against integration 4e48d3aad (`git diff 4e48d3aad <commit>`); REVIEW-1 branches a857494b5 / c85288b4d / c373d6809 read where they touch the same files. Labels: CODE (file:line at the commit) / TEST / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Sources: graphify-code not useful here (snapshot predates both modules; commits read directly), notes ONE-OWNER-HEAP-1 / ONE-OWNER-TEX-1, heapfeed.rs module doc (CODE). Kit / Exa: not asked (questions are about our ordering, not console or driver behaviour; contract rows CP-A25 / CP-A13 as the authors cite them). One cargo test (session 2, 23:4x, acct 2, through tools\lock, scratch worktree at ce3501522, deleted afterwards): F-T1 PROVEN by TEST (below). Every other finding is from code reading; its proposed test is not written.

## Verdicts
| switch | verdict | why (short) |
|---|---|---|
| `VICTORY_HEAP_NO_STEPS=1` (P2) | **RUN** | could not break it; the merge conflict with c85288b4d (F-H1) was already resolved by MAX in eff261f33 (integration ce3501522), correctly |
| `VICTORY_TABLES_FED=1` (P4) | **RUN WITH CHANGES** (or RUN labelled NOT OBSERVED + 30-frame sheet) | YES it changes which version an in-flight list sees (F-H2), and no counter observes it |
| `VICTORY_TEX_EVENTS=1` (P6) | **RUN WITH CHANGES**; in this launch run `count` BEFORE `1` | the "8 frames late" bound is not real (F-T1, PROVEN by TEST at ce3501522: a texture refreshed on even frames with an odd turn is never read again, 400 frames); control is vacuous (F-T2) |

## Branch 1: max/one-owner-heap 6b11f48e9

### (a) switches OFF
Byte-identical old path, CODE: every hook is one relaxed load (`HEAP_NO_STEPS.chosen()` in `shadow::lookup_with` and `Shadow::refresh`; `TABLES_FED.chosen()` in `draw.rs` table branch, `defer_fill`, `defer_fill_buffer`, `heapfeed` `Feed::take` -> `one_owner_heap::fed`). Not switch-gated but harmless: `shadow::twin_part` now runs `.inspect(kept_for_run)` at every part MADE (a CAS over 32 slots, once per part, cached afterwards); `holders` does one `OnceLock::get` (None while off). `line()` swaps 48x16 counters once a second. No behaviour change found.

### F-H1 (RESOLVED before this review closed): the merge conflict
Update 00:0x: train 23:43 merged it as eff261f33 -> integration ce3501522. MAX's resolution (ce3501522 shadow.rs:7102-7111) is exactly the fix below (pieces' check first, then the heap's; both methods kept). Checked: correct. Original finding, kept for the record:
`integration` 082870830 has c94e278bc / c8b77af8c / d574ba2dc / 082870830 (uploaded, pieces-steps, pager, tex) but no merge of 6b11f48e9, and the train queue is empty. A trial merge (`git merge-tree --write-tree 082870830 6b11f48e9`, read only) gives **CONFLICT in crates/victory-gpu/src/shadow.rs**: both c85288b4d (ONE-OWNER-PIECES-1) and 6b11f48e9 put an early `return` before `list.defer_refresh` in `Shadow::refresh` and a new method right after it (`larp_slot_copy` vs `one_owner_kind`). draw.rs / host.rs / lib.rs merge clean.
Smallest fix: keep both, pieces' test first (`if self.larp && list.larp_slot_read(..) { return; }` then the heap's `if steps_asked() && no_step(..) { return; }`), keep both methods. Semantics compatible: `one_owner_kind` gives `Kind::Elsewhere` for `self.larp` placements, so the heap never takes a larp slot (it only counts it "placed elsewhere"). Then `merge_train.py add max/one-owner-heap`. Test that would catch a wrong resolution: the two existing tests `heap_no_steps_makes_no_step_for_a_twin_placement_kept_for_the_run` and ONE-OWNER-PIECES-1's slot-read test both on the merged tree.

### F-H2 (P1): P4 changes WHICH version a list in flight observes (the key question: yes)
Sequence (CODE: heapfeed.rs module doc + `Feed::take` heapfeed.rs:374-389 writes the announced bytes into the mapped GPU-upload twin on the announcing thread "with the same (absent) ordering against card work already sent"; the old path's `defer_constants` fill copies title memory into the list's scratch at OUR submission):
1. Title frame N writes table constants at X = A in a frame-heap page and announces; `Feed::take` copies A into twin[X] at once and stamps the page (`one_owner_heap::fed`).
2. Title records list L with a descriptor-table CBV at X, submits. Our submission of L: old = `Step::Fill` snapshots title[X] = A into L's scratch; new (`table_constants` Taken) = CBV on the fed buffer at twin X.
3. L waits on the host GPU queue (we run up to our frames-in-flight behind the CPU).
4. Title reuses X (next use of that frame heap after a flip) and writes B, announces; `Feed::take` writes twin[X] = B immediately; nothing waits for L.
5. The GPU runs L: old path reads A, new path reads **B**.
Step 4 can precede step 5 only if the title's reuse of X is not ordered after L's completion **as the host GPU sees it**: i.e. one of our completion signals (title fences / EOP writes / the frame-heap flip wait) reaches the title before the host GPU has executed L, or the title relies on console latency instead of a wait. A correct title on a correct fence emulation never does it (CP-A13); then old and new read the same bytes. Notes: (i) this is not a new class: under `VICTORY_HEAPFEED=1` + `VICTORY_HEAP_TWIN=1` every other reader of the fed range (SRVs, vertex/index, placed constants, P2 lookups) already reads the twin at execution; P4 adds the descriptor-table constants, which were the last per-list snapshot in the fed range, and constants are where a wrong version shows (transforms: per-object jitter / pop). (ii) heapfeed's `check`/`1check` does not see it: it compares title memory with the model at the flip and at OUR submission, never "announced over bytes a submitted, unfinished list reads". So with P4 on, this class is NOT OBSERVED by any counter (and `VICTORY_HEAPFEED=1` in the profile runs no check at all).
Smallest fix (observer, count only, ~20 lines): when `table_constants` returns Taken, store the list's submission fence value into a per-page `AtomicU64` beside `Pages::at` (fetch_max); in `fed_on`, for each page stamped, compare that value with the graphics queue's completed fence and count `announced over a fed table still in flight` (+ bytes) on the P4 line. Positive control: a test that binds a table, does not complete the fence, announces the page -> count 1; completes the fence, announces -> count 0. If the run shows it > 0, P4 (and the twin generally) shows future constants: then keep the fill for pages with an unfinished binder.
Without the fix: RUN only labelled `P4 in-flight version: NOT OBSERVED`, and the picture check (30-frame sheet + blink map, CLAUDE.md) must cover moving objects / skinned characters, not only foliage.

### F-H3 (P2): P4's guard is per 4 KiB page, so an unannounced table write in a page announced for other bytes is bound stale
CODE `announced_lately` (one_owner_heap.rs, `Pages`): any announcement into the page this or last flip admits every table in it. The author names it (U_Lim, heapfeed premise). It does widen the population that depends on that premise from "twin readers" to "twin readers + tables"; the measuring tool (`VICTORY_HEAPFEED=1check`) is not in the profile. Smallest fix: none needed for an experimental run; state `NOT OBSERVED (HEAPFEED=1, no check)` on the run's verdict, or put `1check` in one phase.

### (b) P2 sequences tried, not broken
- Lookup answered by the one buffer: same twin, same offsets (`twin_placed` = `heap_twin::place` + `Shadow::placed`, as a part), so no byte changes. `count` (chosen 1) returns before making anything; `1` = chosen 2. Correct index use in both `fed_lookup_on` and `table_constants` (`live = chosen()==2`).
- No refresh step for a kept twin placement: `update_inner` returns 0 for placed copies, so no copy is lost; kept = only the fed buffer and parts registered in `KEPT` (32 slots; part 33+ counts as LetGo and keeps its step: conservative). Title-buffer / window placements keep their steps.
- `VICTORY_CARD_STEPS=2` keeps the steps (read once from env; launch switch, fine).
- U_Lim not checked in time: whether any per-`Shadow` hazard bookkeeping (pending card writes on a copy, `blocked_by`) becomes coarser when one Shadow stands for 174 MB instead of parts (would cost serialisation, not bytes). Watch the frame line's waits in phase 2.

### (c) vacuous zeros
- The three `unaccounted` are identities by construction (candidate counted, then exactly one reason counted on every branch); they can only show a race between shards, never a missed byte. They prove the line adds up, nothing about correctness. The correctness observer for P2/P4 bytes is heapfeed's check, OFF in the profile: say NOT OBSERVED.
- Engagement is observable and positive (`answered by the fed buffer` > 0, `not made` > 0, `NO FILL` > 0). A WARN `refused one buffer` means not engaged.

### (d) must-fail tests
Author's mutations M1-M5 (5 of 5 caught, log `W\logs\one-owner-heap-1\test-mut.log`): they test the right things (hook removed, table always filled, every page taken as announced, feed no longer stamping). Not re-run by me. Missing: no test can fail on F-H2 (nothing models an unfinished list); the proposed in-flight test above is that case.

### (e) interaction with REVIEW-1's branches
- c85288b4d (LARP_PIECES_STEPS): same hook `Shadow::refresh` -> F-H1 conflict; compatible once resolved.
- a857494b5 (UPLOADED): hooks in `update_inner` / `asked_ahead_at` for not-placed WC copies; P2 only touches placed twin copies: disjoint. UPLOADED is not in profile-larpmem1 as on disk.
- c373d6809 (FINALS_PARTLY / COPY_MAPPED_DIRECT): its host.rs line printing was placed after wcheap's "no overlap with ONE-OWNER-HEAP-1's insertion after heapfeed's": the trial merge confirms host.rs merges clean.
- Counters: own module, sharded; no shared counter with REVIEW-1's modules.

## Branch 2: max/one-owner-tex e475a3605

### (a) switch OFF
`refresh_timed` calls `texevents::gate` (`mode()`: one `TEX_EVENTS.now()` + one `ARMED` load, returns None) then `refresh_old`, which is the old body moved unchanged (diff shows only the move + four `note_*` calls, each one `ARMED` load). Every event site (fault handler included) is one `ARMED` load. `Last` grows by a `Seen` (~56 bytes per texture). Byte-identical: yes.

### F-T1 (P1): the "at most 8 frames late" bound is not real for textures refreshed on a fixed cadence
CODE texevents.rs `gate`: `turn = (frame + (start >> 16)) % verify_every == 0`, `frame = crate::frame::current()` (global), and a refresh only happens when a list samples the texture. A texture sampled only on even frames (per-frame double-buffered resources, a 30 Hz pass inside a 60 Hz loop) whose `(start>>16) % 8` makes its turn odd **never gets a verify turn**; one sampled every 4th / 8th frame in the wrong phase likewise. After its 64 young frames, a title write with no event to it is then never read: unbounded staleness (CP-A25 broken, not "weakened by 8 frames"), and `found` / `fell back` stay 0 because that texture is never watched while other textures keep `watching passes` > 0. For a texture sampled every frame the bound holds (<= 7 refreshes, once, then fallback for good). The old guarded path had the same phase rule but only for "blind" writes through another view; the new path extends it to every write-watch texture, where the old path saw every write at the next refresh.
Smallest fix: verify by distance, per texture: keep `seen.last_old` (frame of its last old-path pass); `turn = frame >= seen.last_old + verify_every` (the born offset already spreads textures). Bound becomes "the first refresh at least 8 frames after the last read".
**PROVEN by TEST (session 2):** two tests added in a scratch worktree at ce3501522 (diff kept: `W\logs\one-owner-review2-ft1-test.diff`; log `W\logs\one-owner-review2-test.log`): `review2_even_frame_cadence_with_odd_turn_is_caught_within_verify` FAILED: `even-frame texture, odd turn: None (None = never read)` (title write with no event at the first refresh, refreshes every 2nd frame for 400 frames, never read, never fell back). Control `review2_every_frame_cadence_is_caught_within_verify` ok (every-frame cadence is caught within 8). The 12 existing texevents tests pass. Apply the diff with the fix: the first test must then pass.
Test that catches it (fails at e475a3605): grown texture, `start` chosen so its global turn is odd, refreshed only on even frames for 64 frames, a title write with no event at the first of them: assert the texture falls back (or reads) within 8 frames.

### Writers of texture memory, and which have no event (the brief's list)
| writer | event? |
|---|---|
| title CPU store into a guarded texture (view memory) | E_FAULT (before the store; the old path's re-arm-then-read order covers the window) |
| **title CPU store into an unguarded (write-watch) texture**: CPU-written dynamic textures, CPU decompression / transcode into place, title memcpy from its staging | **none**. The old path asked the write watch at every refresh (`refresh_old` first branch, per-texture `last.asked` stamp, so skipped refreshes are seen at the next old pass). This is the main population and depends on young + verify only (F-T1) |
| title store through another view / an alias mapped after the texture's alias list was taken (`aliases` re-read only on first / event / owed / partial passes) | none (as before for guarded; new for write-watch textures) |
| our writes with `watch::writing` / `written` | E_OURS before + after |
| `host.rs` safe copy into title memory (~19105-19140): the WriteProcessMemory attempt that succeeds calls no `watch::writing` | E_OPEN only if the caller opened the block for writing; otherwise **none** (GUESS on the callers; U_Lim) |
| **Larp pieces card read-back landing in title memory** (`larp_pieces/card.rs:744-762` `land`: `copy_nonoverlapping` into the piece's system copy, window-A title memory; LARP_PIECES=liveplus is in the profile) | **none** (no watch call, no texevents call). Reaches a texture only if a texture overlaps a piece's memory (U_Lim; `count` measures it) |
| kernel / HLE file reads | E_KERNEL before + `kernel_wrote` / E_TOLD after |
| DirectStorage pages, finished reads | E_TOLD |
| title buffer copies done by us at submission | E_SUBMIT_COPY (`watch::wrote`) |
| map / unmap / free | E_REMAP (`remap_invalidate`, under the mapping lock); a free with no length marks one block |
| placed view (re)written | E_VIEW |
| late write found by the stale scan | E_SCAN (late by design) |
| card writes (render targets, UAV, title copy-engine on the card) | land in our card copy, not title memory; not a refresh question |

### F-T2 (P2, vacuous zero): `control C fired / 0 missed` cannot miss
CODE `after`: the control is `outside_events(true, false, true)`, a pure boolean, every 1024th watched pass. It never exercises `FLAGS` / `note_changed` (the detile hook) or the turn schedule, so it reads "0 missed" whatever those do. (I checked the thread question: `detile` runs synchronously inside `refresh_old` on the gate's thread, `texture.rs:1632/1710/1781/1803/1828/1831/1854/1895`, so the thread-local flag does reach `after` today; the control just would not tell if it stopped.) Smallest fix: count `watched passes that detiled` and `evented passes that detiled` on the line; the evented ones are a live positive control (they must be > 0 while textures change) that the detile flag reaches `after`.

### (b) other sequences tried, not broken
- Event before the read: `mark = GEN` is read before any read; an event during the read makes the next refresh read again. E_OURS / E_KERNEL are told before and after landing, so a refresh between them re-reads.
- Deferred reads keep `owed` and the old generation; partial stays old path; bake always old path; 0 -> on bumps `ARM_EPOCH` (all first look). count -> 1 does not bump, correct since count is armed.
- Wide events (> 4096 blocks) move every texture (cost only). Slot sharing at 4 GiB only adds events.
- STALE_SCAN canonical: `alone` textures return before the gate (unchanged).

### (c) vacuous zeros
`unaccounted` is an identity (CANDIDATES = OFF + KEPT). `found` / `fell back` = 0 is NOT evidence under `1` (F-T1: phase-locked textures are never watched). `would have been missed` under `count` IS a real observer (every would-off refresh runs the old path and is judged; no phase rule), so: **phase order in this launch: 0, then `count` long enough to read `would have been missed` (must be ~0 to go on), then `1`.**

### (d) must-fail tests
Author's mutations A (gate off) and B (no verify + no event) are caught. None models a cadence-locked texture: the F-T1 test above is the missing must-fail.

### (e) interaction with REVIEW-1's branches
- Same hooks: `watch::kernel_writing` (also LARP-SEND-1 / FINALS) and `remap_invalidate` (card_steps); the tex lines are additive, one load each, order irrelevant (event before or after the others' bookkeeping, both before the bytes land).
- c373d6809 `VICTORY_COPY_MAPPED_DIRECT`: changes how `copy_mapped` reads title memory (used by `refresh_old`'s write-watch branch `copy_mapped(read, memory, size, false)`); no event dependency. Not in the profile as on disk.
- a857494b5 UPLOADED changes WC buffer objects (not textures). Merged on integration in order uploaded -> pieces -> pager -> tex: clean (integration 082870830 is the merge).

## What MAX needs for the launch
1. F-H1 done (ce3501522). Play-larpmem2.cmd sets `TEX_EVENTS=1` from the start: put a `count` phase in front of it (live `tex_events`).
2. P4: add the in-flight observer (F-H2) or label it NOT OBSERVED and judge the picture on moving / skinned objects in the 30-frame sheet.
3. P6: run `count` before `1`; apply the F-T1 fix before `1` is trusted for anything but a timing number; read the four `found` / `would have been missed` / `fell back` / `watching passes` numbers.
4. None of the three changes title-visible memory; all live (P4/P6) so one ABAB launch can carry them.
