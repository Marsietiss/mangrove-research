# LANE-PAR-2: stage 2 of LANE-PAR-1, a submission's front refresh prepared off the serial path (Opus 5.5, 2026-12-07 ~05:15-05:35; no game launched)

Branch `max/lane-par2` in `W\build-lane-par2`, from integration 0b6a2036f (already holds max/lane-par e022af8c4). Labels: MEASURED (test log / run log) / CODE (this worktree) / GUESS. Limits: H_Lim / I_Lim / U_Lim. No millisecond claims: MAX measures.

## Answer in 8 lines
1. BUILT (CODE): `VICTORY_LANE_PAR2=1|check` (launch, default 0; acts only with `VICTORY_LANE_PAR=1`). At the moment LANE-PAR-1 hands an entry's asking (its put, or its queue's fence wait seen met), the entry's front ranges (per host copy, its `Step::Refresh` ranges joined within 64 KiB) go to a helper `victory-line-front`, which runs the host copy's own incremental refresh (`Shadow::update`) for each range no submission being prepared claims, before the previous submission is sent.
2. "Its own version" is OWNERSHIP of the range, not a second buffer: a claims table (lanepar2.rs `Table`) holds what the submission being prepared refreshes, its shaders write, its placed copies write/read (host.rs `lanepar2_claims`, gathered before the submission lock, claimed under it by `serial_begin`, kept until the next submission begins). An early refresh may run only on a range of a copy no such claim touches (64 KiB pieces; a copy with a card side: no claim on the copy at all); the serial path waits for an early refresh already on a range it claims (`serial_begin` / `serial_more`).
3. The serial front refresh is NOT removed: it runs for every span as before and, being incremental, copies only what changed since the early refresh (title stores and writes of ours noted as the serial path notes them between two refreshes in a row). So the bytes sent are the serial path's by construction; what moves is the work (the kernel/journal asking + the copy of the changed pages), not a decision.
4. Contracts: CP-A25 KEPT (the early refresh begins after the put or the seen-met moment; the serial refresh adds every later change). CP-A2 sec. 3 KEPT (held entries are handed only after their wait was seen met: LANE-PAR-1's moments). The user's rule "a title write between two submissions needs two distinct snapshots; never coalesce" KEPT by the claims (test `a_title_write_between_two_submissions_gives_two_snapshots`, must-fail proof sec. 5). GX-A6 / CP-A19 KEPT (nothing sent, no order changes). WT-A19 KEPT (the same refresh asking, from one more thread, as the wide helpers already do). SILENT, therefore refused and counted: copies in place, ARCH2 parts (epoch = the submission being prepared), GUARD_HOT compare (served snapshots of askings), DNM, L0 DMA, ARCH1 sections (all off in reflect12).
5. Line (per frame, every 5 s, target `victory_gpu::lanepar2`): ranges = prepared ahead + refused by reason + unaccounted (must be 0; counted together under one lock, a forgotten path or a panicked job shows non-zero). Check mode `VICTORY_LANE_PAR2=check`: after the serial front (joined first), every offered range is judged against title memory less the ranges shaders write; early ranges re-taken from title memory on a mismatch (the serial bytes used), control ranges (no early refresh) judged the same and never changed = the compare's own noise floor.
6. Covered population: the front ranges of host copies (buffers and windows) of submissions handed ahead (LANE-PAR-1 run 051453: 17.9 of 46.4 submissions a frame handed at put; 25.6 taken while behind a wait not seen met = NOT covered, counted `entry taken before it was handed`). Not covered: textures (counted apart), copies the submission itself writes (`OwnWrite`), ranges the submission being prepared claims (`Conflict`), card-side copies it touches (`CardShared`). How large each is: U_Lim until the first launch (the line says it).
7. NOT built (the rest, a concrete plan in sec. 4): per-submission upload chunks for the refused ranges (k+1's bytes for a range k reads go to a chunk of its own, the card copies them into the host copy behind k on the queue), and the card side's dirty ranges tagged by submission. I_Lim (cost/risk), not shown possible or impossible.
8. Expected direction (GUESS, MAX measures): the front's "refreshes made first" + front spread wait on the submitting thread shrink by the share of bytes the early refreshes took; the serial refresh still asks (journal) per range. If `Conflict` + `CardShared` dominate, the gain is small and sec. 4 is the route.

## Scope table
| id | item | status | evidence |
|---|---|---|---|
| S1 | stage 2 behind a switch (default off = old path): front refresh prepared on a helper ahead of the previous submission's send, own version per range, conflict test against the earlier submission's writes (ours and the title's) with serial fallback counted by reason, per-frame line (unaccounted 0, can be non-zero), check mode comparing with the serial bytes (mismatch counted, serial bytes used) | done for the first self-contained part: front ranges of host copies of handed entries, by range ownership (sec. 1-3); NOT built: per-submission upload chunks for ranges the submission being prepared touches and card-side copies it touches (sec. 4, I_Lim) | `VICTORY_LANE_PAR2=1|check`; lanepar2.rs, host.rs `line_front_spans` / `lanepar2_claims` / `serial_begin` site / check site, shadow.rs `impl HostCopy for Shadow`, queue/behind.rs note/hand/taken/tick |
| S2 | tests in its own module that fail without it (bytes per submission = serial with a title write between two submissions, two snapshots; a conflict that must fall back), must-fail proof on disk, queued | done: 9/9 in the module, 29/29 with lanepar + queue::behind; mutation 3 FAILED as required; queued on the train | sec. 5 | `lanepar2::tests::*`, `logs\lane-par-2-test*.log`, `logs\lane-par-2-mutation.log`, train entry max/lane-par2 |

## 1. Switch table
| switch | values | default | live? | needs |
|---|---|---|---|---|
| `VICTORY_LANE_PAR2` | `0` old path; `1` early front refresh; `check` = `1` + the compare after each serial front | 0 | launch | `VICTORY_LANE_PAR=1` (its look at the line hands the entries). Independent of `VICTORY_WATCH_SHARE` |
Off: `lanepar2::on()` is one cached load at each site (put, unfold, look, take, submit start, after the front); `Entry`'s note stays `Default` and is never read; same calls in the same order.

## 2. Sites (CODE, this worktree)
- `crates/victory-gpu/src/lanepar2.rs`: switch, `HostCopy` trait, claims `Table` (`try_begin_in`, `serial_begin`, `serial_more`, `going`), `Note` / `hand` / `taken`, helper `victory-line-front` + `prepare`, check (`early_note`, `check_front`), line `text` / `tick`.
- `host.rs`: `line_front_spans` (the candidates, at put), `lanepar2_claims` (what the submission being prepared touches), in `submit_inner`: claims gathered before the submission lock and `serial_begin` under it (prof wait zone "submit wait: an early front refresh on its ranges (LANE-PAR-2)"), `serial_more` for the card steps' list, `check_front` after `refresh_front` (check only, front joined first).
- `shadow.rs` end: `impl HostCopy for Shadow` (`update` = `Shadow::update`; `judge` = compare with title memory around pending / held / tile-list ranges, double read for title stores during the compare, `copy` on a mismatch with `fix`).
- `queue/behind.rs`: `AheadNote::front`, `Work::front_spans` (+ `Job`), `front_note` at put / unfold, `lanepar2::hand` beside `lanepar::hand` in `ahead_scan`, `lanepar2::taken` at the three take sites (entry, along, gather), `lanepar2::tick` beside `lanepar::tick`.
- Locks (LOCK_ORDER): `lanepar2::TABLE` (leaf; never held across a refresh; `serial_begin` waits on its condvar holding only the submission lock, which no early refresh takes), `HAND` (leaf), `TOGETHER` (leaf), `EARLY` (leaf). The helper takes the copy's own locks and the watch's holds exactly as a wide helper's refresh does.

## 3. Why the bytes are the serial path's (the argument the tests encode)
- The only new interleaving is an early refresh of entry e running while another submission X is being prepared or has refreshed and is not through. Claims make that impossible on the same 64 KiB piece of a copy (and on any piece of a copy with a card side, whose preparing sends all of the copy's changed CPU-side ranges, not only X's). So X's bytes, and what X's card side is sent, never contain e's early bytes.
- Flights already sent read the copy as on the serial path (the serial path too refreshes e while they fly).
- For e: early refresh at t_e (after its put / seen-met moment), serial incremental refresh at t_s: the copy ends with title memory at t_s on every page that changed, as with the serial path alone (two refreshes in a row compose: the same rule the serial path relies on between submissions).
- Observer: check mode (sec. 6). NOT OBSERVED in a game yet.

## 4. The rest (not built; I_Lim, the plan)
- (a) Ranges `Conflict` (the submission being prepared reads or writes the same piece): give e its own upload chunk: the helper copies title memory for e's range into a chunk of e's, and at e's send a copy list ahead of e's lists copies the chunk into the host copy (or the card side) on the queue, behind X. Needs: the chunk pool (the list upload pool), a copy list per submission, the copy's page stamps advanced only at e's send, and the serial refresh of e skipping pages the chunk holds unless written since (journal). Contract: GX-A6 order = queue order, KEPT by construction.
- (b) `CardShared`: tag each card-side dirty range with the submission whose refresh made it; `card_before` of X sends only ranges tagged <= X. Then a card copy is refused only on the same piece.
- (c) `NotHanded` (25.6/f in run 051453): hand held entries when their wait is seen met earlier (LANE-PAR-1 W).
- Size first from the line: if `Conflict` + `CardShared` are small, none of this is needed.

## 5. Tests (tools\lock, module only)
Command: `cargo test -p victory-gpu --lib -- lanepar2:: --test-threads=1`.
Tests (module `lanepar2::tests`, file lanepar2_tests.rs; the host copy is a model: title memory and copy as byte vectors, a dirty bit per 4 KiB page as the write watch, an incremental refresh as `Shadow::update`; "what the card reads for a submission" = the copy's bytes at its send):
- `a_title_write_between_two_submissions_gives_two_snapshots`: A refreshed [0,4K), the title writes it again and puts B, B's early refresh comes before A is sent: refused (conflict), A reads AA, B reads BB, both equal to the serial-only run. MUST FAIL without the conflict test.
- `a_free_range_is_prepared_ahead_and_the_card_reads_the_serial_bytes`: a free range is prepared; a title write after the early refresh is in B; B's bytes = serial-only; the serial refresh copies less (4 KiB < 8 KiB).
- `a_card_side_copy_touched_by_the_submission_being_prepared_is_refused`; `every_refusal_is_counted_by_reason` (late, own write, unproven, not handed, uncomputed entry, textures; unaccounted 0); `the_line_accounts_for_every_candidate` (unaccounted 1 / -1 when a way is missed); `check_finds_a_lost_write_and_uses_the_serial_bytes` (early mismatch 4096 B counted and re-taken, control judged with 0 mismatches); `the_serial_path_waits_for_an_early_refresh_on_its_range`; `the_claims_are_those_of_the_submission_being_prepared`; `off_by_default_and_parsed`.
RESULTS (MEASURED, test logs):
- `logs\lane-par-2-test1.log` (05:29): 8 passed, 1 failed (a bug in the test itself: its second half used a piece the first half left claimed; fixed in the test).
- `logs\lane-par-2-test2.log` (05:30): 9 passed, 0 failed.
- `logs\lane-par-2-mutation.log` (05:31): with the serial-claims check in `try_begin_in` disabled, 3 FAILED: `a_title_write_between_two_submissions_gives_two_snapshots` ("A must be sent with its own snapshot, not B's bytes"), `a_card_side_copy_...`, `the_claims_are_those_...`; 6 passed. Source restored (log tail says so; no MUTATION in the file).
- `logs\lane-par-2-test3.log` (05:31, after the restore): `lanepar` + `queue::behind::` = 29 passed, 0 failed (LANE-PAR-1's tests and the line's tests unchanged with the new note on `Entry`).
Not run: check.py (the conductor's), a release build, a device test (the real `Shadow` impl and the helper run only in the game: the check arm observes them).

## 6. The next launch (MAX decides). Lines to read
Arm 1 (check): reflect12 + `VICTORY_LANE_PAR2=check`; `VICTORY_LOG` must contain `victory_gpu::lanepar2=info`.
- `front refreshed ahead per frame (VICTORY_LANE_PAR2, LANE-PAR-2, N frames): ranges R = prepared ahead P + refused: entry taken before it was handed, helper's hands full, its submission already being prepared, the submission being prepared touches the range, a card-side copy the submission being prepared touches, the submission writes that copy itself, in place, a refresh mechanism not proven ahead + unaccounted 0 (must be 0); MB prepared ahead; entries taken (with no ranges computed); texture refreshes not covered; helper ms; the submitting thread: ms claiming, ms waiting for an early refresh on its ranges (waits); title threads ms of ranges at put; check: early ranges E judged JE B mismatched ME B (re-taken) | control ranges C judged JC B mismatched MC B | unjudged U B; records never judged`.
  - unaccounted must be 0. P > 0 and MB > 0: the early refreshes run (else the reasons say why).
  - JE > 0 is the positive control that the check judged early ranges; JE = 0 is NO OBSERVATION (do not go to arm 2).
  - ME must be 0, or at most at the control's rate (MC / JC: title stores during the compare, copies holding card bytes). ME > 0 with MC = 0: an early refresh lost a write: stop, keep the switch off.
  - "ms waiting" on the submitting thread: the cost the claims add; "ms claiming": the claims' gathering (GUESS ~20 us a submission).
  - Picture: nothing should change (the check re-takes on mismatch).
Arm 2 (the measure, only after arm 1 is clean and a review): `VICTORY_LANE_PAR2=1`. Read: the frame line's `preparing`, LANE_SPLIT's working ms, the Tracy-free frame ms; Tracy zone "submit: the refreshes made first (front)" and the front spread.

## 7. Sources used (per source)
- Contracts: CP.md (CP-A25, CP-A2 sec. 3, CP-A19), GX.md (GX-A6), WT-A19 through watch.rs / share.rs text and LANE-PAR-1's contract map. Kit: not opened (nothing title-visible changes; the distilled rules suffice).
- Code graph (graphify): not used: every site is in files changed tonight after the snapshot (host.rs submit_inner, behind.rs, lanepar.rs); lines read in this worktree (grep + reading). LOCK_ORDER.md: new locks are leaves (sec. 2), none taken under an existing lock except the submission lock held while `serial_begin` waits.
- Exa: not used (no D3D12 question: nothing new is sent to the card).
- Notes: LANE-PAR-1 (whole), LANE-FEED-2 (sec. 1-3), the WORKBOARD tail incl. MAX 05:20 (run 051453's line), the reflect12 profile (switches in force).

## LANE-PAR-2-FIX-1 (Opus 5.5, 2026-12-07 ~05:42-05:55; no game launched): check mode's 394-467 ms a frame

Commit `01b693f88` on `max/lane-par2` (on e836825db). Labels: MEASURED / CODE / GUESS. No frame-time gain is claimed: nothing was measured in gameplay.

### Scope table
| id | status | evidence |
|---|---|---|
| S1 | done | Cause: the check's judge reads back windows in card memory the CPU maps across the bus (below). Fix: such copies are never judged, counted apart. Must-fail test `lanepar2::tests::the_check_never_reads_a_copy_in_card_memory_the_cpu_maps`: fails with e836825db's judge-every-span `check_front` (`logs\lane-par-2-fix-1-mutation.log`, 1 FAILED, "the check read a window in card memory the CPU maps (early)"), passes on the fix (`logs\lane-par-2-fix-1-test1.log`, 30 passed incl. lanepar + queue::behind). Off path untouched. Game confirmation pending: the next launch (lines below) |
| S2 | done (answers); the remaining 25.6/f not handed is NOT built: I_Lim, smallest change named | Mode 1 does not run the judge (CODE). NotHanded at the menu = LANE-PAR-1's own split (CODE + MEASURED). In gameplay stage 2 is handed at the same moments as LANE-PAR-1, so ~17.9 of 46.4 entries a frame can be prepared ahead (GUESS from LANE-PAR-1's MEASURED split) |

### S1: cause (CODE + MEASURED)
- MEASURED (run 053455): from the third 5 s line on (menu, 3 submissions a frame, 1 host submission), LANE_SPLIT working = 394-467 ms a frame; lanepar2 line: claiming 0.001-0.003 ms, waiting 0.000 ms, helper 0.000 ms, prepared ahead 0 → nothing of stage 2 except the check ran on the submitting thread; the check judged **1,572,864 B a frame (control ranges 2.0)**. Log line 41: `card memory the CPU maps supported=true`. Switches: `VICTORY_WINDOWS_BAR_MB=3072`, `VICTORY_WC_BAR=0`.
- CODE: `host.rs:13466-13470` (check only): `front_join` then `lanepar2::check_front` → `Shadow::judge` (`shadow.rs`, `impl HostCopy for Shadow`) compares title memory with the copy's held bytes `self.data` byte by byte (`title.iter().zip(held)`). With `VICTORY_WINDOWS_BAR_MB` > 0 a window is `window_mapped_for` (`shadow.rs:1033`, called from `loose`, shadow.rs:13441) = `Host::mapped_card_buffer` = `D3D12_HEAP_TYPE_GPU_UPLOAD` (host.rs:20513: "The CPU should only write it: a read of the mapping crosses the bus a few bytes at a time"); `shadow.mapped = true`. (WC_BAR copies, `wc_mapped_buffer`, also set `mapped`: off in this run.) Every other copy's CPU side is `shared_buffer` = CUSTOM WRITE_BACK L0 (cached): 1.5 MB there costs ~1 ms (GUESS), not 400.
- So ~1.5 MB of uncached reads across PCIe a frame ≈ 0.26 us a byte ≈ the 394-467 ms (the per-read cost is GUESS: derived, not timed apart). Which window held the 1.5 MB is NOT in the log (GUESS: a 4 MiB BAR window at the menu); the new line field proves or refutes it (below).
- "unjudged 6-22 MB" is NOT the cost: those return before any read (in place, ub_left, CARD_ONLY, mirror not defined) or are title moves after one compare (CODE).
- The rest of the judge (`held_in`, `tile_lists::owned_in`, `copy_mapped` = ReadProcessMemory of title memory) is cached-memory work (CODE).

### S1: fix (CODE)
- `HostCopy::slow_to_read()` (lanepar2.rs; `Shadow` = `self.mapped`). `check_front` never calls `judge` on such a copy: its record is let go (`early_take`), its ranges counted `SLOW_EARLY` / `SLOW_CTRL` and bytes `SLOW_BYTES`. Defence in depth: `Shadow::judge` returns unjudged for `mapped` too. The check's whole time on the submitting thread is now counted (`CHECK_NS`).
- Consequence: early refreshes of BAR windows still run in check mode (same population as `1`), but their check is NOT OBSERVED, and the line says how many. An observer for them (a GPU copy of the window to a readback buffer, compared off the submitting thread, or a CPU-side hash taken at the refresh) is I_Lim, not built.
- Off (`VICTORY_LANE_PAR2` unset): no changed line runs (`check_front` / `judge` are reached only with `check`); mode 1: unchanged too.
- Contracts: nothing the title sees changes (an observer's reads removed). Kit not needed (host-only).

### S2 answers
- **Mode 1 cost (CODE):** `check_front` and the `front_join` before it run only under `lanepar2::checking()` (host.rs:13466). Mode 1 on the submitting thread adds the claims (`lanepar2_claims` + `serial_begin`, MEASURED 0.001-0.003 ms a frame here) and waits for early refreshes on its ranges (0.000 ms here). The helper's `Shadow::update` into a BAR window only writes it (the serial path writes the same bytes). So mode 1 does NOT have the 400 ms. Not measured in a game: MAX's arm 2.
- **Why every range was "entry taken before it was handed" at the menu (CODE + MEASURED):** `lanepar2::hand` is called only beside `lanepar::hand` in `ahead_scan` (queue/behind.rs:344-347), i.e. at put for an entry no wait stands before, or once its queue's fence wait was seen met. LANE-PAR-1's line in the same window (053455, 05:35:14): of 3.0 taken, 2.0 "taken while behind a wait not seen met", 1.0 "no ranges"; LANE-PAR-2's 2.0 ranges = those two entries. At the menu the title puts each submission behind a fence wait on its previous work, and nothing looks at the line between the fence being reached and the submitting thread's own take (the look in `step_within` runs right before the take: a hand there would be `Late`).
- **Gameplay:** the same moments, so stage 2 gets what LANE-PAR-1 gets: run 051453 17.9 of 46.4 a frame handed at put (MEASURED for LANE-PAR-1; for stage 2 GUESS until a launch), less `Late` / `Conflict` / `CardShared` refusals. The order does not make stage 2 unable to prepare ahead in gameplay; it caps it at ~39% of entries. Not fixed.
- **Smallest change for the 25.6/f behind unseen waits (NOT built, I_Lim):** run `ahead_scan` when a fence a line entry waits on is reached, from the thread that already watches fences (the relay that lands flights), instead of only at put / at the take. Cost: the line's lock taken from one more thread per fence step; contract CP-A2 sec. 3 kept (hand only after seen met). Gain unknown (U_Lim): it helps only if the fence is reached early enough before the take for the helper to finish (the menu's waits are on the previous frame's work, GUESS).

### Next launch (MAX decides): lines to read, pass values
Arm: the same profile (reflect13 with `VICTORY_LANE_PAR2=check`), `VICTORY_LOG` incl. `victory_gpu::lanepar2=info`.
- `victory_gpu::host` "the submitting thread's wall per frame (VICTORY_LANE_SPLIT=1 ...)" at the menu: PASS = working back near run 051453's 1.4-1.7 ms total (not 394-467).
- `victory_gpu::lanepar2` line, new tail: "not judged, in card memory the CPU maps (a read crosses the bus; NOT OBSERVED): early ranges E, control ranges C, B B; the check's own time on the submitting thread T ms". PASS = B ≈ 1.5 MB a frame at the menu (confirms the cause: the 1.5 MB were BAR windows) and T well under 1 ms at the menu. If B = 0 and the wall is still ~400 ms: the cause is elsewhere (this note's cause REFUTED; read the profiler).
- Gameplay: T is the check's cost (to subtract from any check-mode frame time); E / (E + early judged) = the share of early work the check cannot observe. Old pass rules of sec. 6 hold (unaccounted 0, ME vs MC).

### Sources used
- Code graph (graphify, snapshot): `window_mapped_for` (← `loose`), `Host::mapped_card_buffer` callers: confirms the only CPU-mapped card copies are BAR windows and WC_BAR copies. lanepar2*.rs / host.rs check site read in the worktree (newer than the snapshot).
- Kit: not used: host-only, nothing title-visible changes.
- Exa: not used: the BAR read cost is stated in our own code (host.rs:20513) and the run log; no open Windows / D3D12 question.
- Run log 053455 (ANSI stripped) and LANE-PAR-1's line in it; env via the redacting reader.
