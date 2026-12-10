# ARCH5-2: copy engine step 2 (the front spread's wall) and the load stall

2026-12-06, ARCH5-2 (Opus 5.5, no game run). Branch `max/arch5-2` (from integration 9ba59e0fe), worktree
`W\build-arch5-2`. Switch family `VICTORY_COPY_ENGINE` (default 0 = old paths). Labels: MEASURED (run log),
CODE (source read), GUESS, NOT OBSERVED.

Sources: the run logs of 110146, 122432, 122657, 125957, 132729 and the lock log (MEASURED); copyengine.rs,
host.rs (`refresh_front`, `run_deferred`, `Batch`), shadow.rs (`wide_with`, `wide_tuned`, `claim`) (CODE);
docs\contracts CP / LD. Not used, and why: code graph (the hook sites were already listed by copyengine.rs's own
call sites, read in the worktree at its exact lines); kit graph (the question is our scheduling of copies we
already make; the console rules it touches are CP-A2 / CP-A25, already distilled in the contracts); Exa (no
driver or D3D12 behaviour is in question).

## 1. The load stall (2 of 4 engine launches)

| finding | label |
|---|---|
| Both dead launches (122432 `count`, 122657 `ab`, exe 2c0d45fe9) went silent at the same load moment: right after the 600th "new card memory waited for" line / the first "hash passes after a send" line (the first world submissions), ~70-80 s after start; ~31 s later the title's watchdog wrote 0 at image+0x2215c35. | MEASURED |
| A launch WITHOUT the engine died the same way: 110146 (exe ca38679d9, no VICTORY_COPY_ENGINE): same address +0x2215c35 / +0x2215eca, same load moment. Today 3 such deaths in ~55 launches: 110146, 122432, 122657. | MEASURED |
| The two engine deaths were back to back (12:24, 12:26) on one exe; the next launches on the same exe (122940, 123432, 123522, no engine) and both later engine launches (125957, 132729) lived. | MEASURED |
| Memory is not what tells them apart: available at the stall moment 6.7-13 GB in the dead runs, 8-12 GB in survivors; no cargo grant during the gate 12:16-12:29 (lock log). | MEASURED |
| A survivor stalls too: 132729 began only 151 frames between 75 s and 85 s (stall stacks 2 and 3); there the submitting thread sits in a kernel wait (two different callers), all eight `victory-wide-*` helpers idle in the queue's condvar, title-main in a kernel wait. No thread is inside copy-engine code. Stacks are unsymbolised (no PDB of 2f08ee7f6 kept). | MEASURED |
| `count` changes no decision; it adds no lock, no wait and no clock per fill: two clock reads per job / spread / refresh, integer adds per table, one mutex in the once-a-second line (dropped before logging). The engine's info line was filtered out of the dead runs' log (target not in VICTORY_LOG), so it printed nothing either. | CODE |
| The one engine cost that grows faster than a table: the 1-in-8 sample copies and sorts the table on the submitting thread (O(n log n)); load makes the largest tables. | CODE |

Verdict: the cause of the stall is **U_Lim** (not known). The engine is not shown to cause it: by code it cannot
block, and the same death happens without it. 2 of 4 against 3 of ~55 is suggestive (Fisher ~0.01) but the two are
one cluster on one exe in two minutes. FIX MADE (hardening, GUESS that it matters): a fill table over 8,192 fills is
no longer sampled (counted as `fill tables too long to look at closer`). What would settle it: a stalled launch WITH
`VICTORY_STALL_STACKS` and the PDB of that exact exe kept (the train overwrites `build-integration\target\release\
victory.pdb`; keep it per exe), so the submitting thread's wait can be named.

## 2. Step 2: the front spread (what the numbers say)

Run 132729 (helipad, FAST + count, 30.6 ms), per frame (MEASURED): 21.1 front spreads (one per submission), wall
5.27 ms; the submitting thread ran 2.50 ms of the jobs itself and waited 2.77 ms; longest job per spread summed
2.20 ms; jobs summed 17.6 (spans) + 4.5 (textures) = 22 ms on nine threads in a 30 ms frame, so the helpers are
idle ~90% of the frame. Per spread: wall 250 us, ideal split ~116 us, longest piece ~104 us.

Judged directions:

| direction | verdict | label |
|---|---|---|
| no job for a refresh that takes nothing (300 of 810) | NOT BUILT. Those 300 already passed `nothing_new` (the journal check, done before spreading for spreads of 256 spans or fewer, in the chunk jobs above that): they needed the asking, and the asking IS the decision. A piece costs one claim of a shared counter (8 at a time with WIDE_CHUNK=8), not a job hand-out. I_Lim: only a cheaper tracker (physical record / PREP-ASK) could decide them earlier. | CODE |
| fewer, larger pieces sized to the helpers | partly covered by the pipe (the hand-out no longer sits on the submitting thread); `order` hands the largest out first (the longest piece is ~40% of each spread's wall). | GUESS |
| start earlier, across submissions | NOT BUILT. An early refresh must be asked again at its submission (its submit call is the snapshot moment, CP-A25); the asking is ~75% of a refresh's cost, the bytes ~13% (2.87 of 22 ms summed). So an early pass would move at most the bytes off the wall and double the asking: I_Lim (cost under today's tracking). Smallest experiment that could change it: a count of spans whose pages saw no write between two submissions (from the physical record). | CODE / GUESS |
| the submitting thread goes on instead of waiting | BUILT: `pipe`. | |

## 3. What was built

`VICTORY_COPY_ENGINE` takes tokens joined with `+` or `,`; front tokens alone mean `count` with them.

| value | effect |
|---|---|
| unset / `0` | old paths, nothing counted (one relaxed load; `Batch::front_pending` stays `None`) |
| `count` (and the old `fills` / `check` / `ab`) | as before, plus the front's admission and its cost on the submitting thread |
| `pipe` | the front spread is handed to the helpers (`shadow::wide_spawn`) and `refresh_front` returns; the submitting thread goes on through the steps; `Batch::front_join` runs the pieces no helper took yet and waits for the rest |
| `pipeab` | `pipe` on and off in turns of 8 lines, both halves summed apart on the line (frame ms, front ms on the submitting thread) |
| `order` | the front's spans handed out largest first |

Join points (CODE, host.rs): before any step that is not `Refresh` (notes a range), `Fill` (title memory into list
upload memory) or `Texture` with WIDE_TEXTURES (notes a texture due): so before GpuWrite (reads the copy for its
snapshot), Copy / Placed / Run (write title memory), Host / Plane (run code), and Texture without WIDE_TEXTURES;
at the top of every Batch method that refreshes, flushes or writes (`flush`, `flush_one`, `refresh_textures`,
`title_written`, `title_wrote`, `title_written_at`); between lists when the strict router is requested; at the end
of the steps (before `flush`); and when the Batch goes (Drop). Nothing of one submission is pending in the next.

Why the steps that run beside it are safe (CODE): `Batch::add` touches only the batch (the `ahead` map is filled
before the hand-out); a fill reads title memory and writes list upload memory, which no refresh writes; both a
refresh and a fill land pending lazy copies before reading (`host::read` / `lazy::land_range`), so the bytes read do
not depend on which comes first; `ask_ahead_done` moves to the join (no step beside the spread calls the watch).

Correctness observer: a thread-local count of writes of ours (`ours_wrote` at Copy, Placed when free, Run) is taken
at the hand-out and compared at the join: `WRITES OF OURS WHILE PENDING` must be 0 (a write site that does not join
first). Positive control in the shipping configuration: one piped spread in 256 plants a write in a copy of the count
and the detector must catch it (`planted` = `caught`). The fills' `check` mode does not observe refreshes: the
refreshed BYTES are NOT OBSERVED beyond this ordering detector.

### Contracts

| rule | what the pipe does | state |
|---|---|---|
| CP-A25 | refreshes read after the submission's asking, i.e. after its submit call, as before; a write of ours that follows in the steps joins first, so the steps before it see the bytes from before it, as before | kept |
| CP-A2 | read moment: the pieces read title memory up to the join, a LATER moment than the old spread's (corrected after ARCH5-2-REVIEW-1 P2-2; the first text said "no later moment is used", which was wrong). Still before our next write of ours and before the lists go to the card, so before the title can be told the work ran: legal under CP-A2. A title write after the call may be seen or missed for longer (CP-A25's freedom, the title's race) | SILENT; a later moment is used, within what CP-A2 allows |
| CP-A14 | no new write into title memory | kept |
| GX-A6 | no reordering of anything the card sees | not used |
| LD (LD-A1, LD-A16) | no landing path changed; refresh and fill both land before reading | kept (CODE) |
| WT | no guard, no wait, no journal change; `ask_ahead_done` later in the same submission | kept; the later end of the asking ahead is SILENT in WT and NOT OBSERVED |
| stricter than the contract | the user's rule (a write between two submissions = two snapshots): each submission's spread is joined inside its own preparing | design rule |

## 4. Tests (targeted, through tools\lock, not check.py)

`cargo test -p victory-gpu --lib -- copyengine::` = 11 passed, 0 failed (6 old + 5 new):
- `copyengine_front_tokens_parse_and_off_stays_off`: unset / `0` = off, front tokens imply count, `ab+pipeab` gives the turns to the front.
- `copyengine_pending_runs_every_piece_once_alone_and_with_helpers`: every piece once, with no helper (join runs all) and with real threads; finish once.
- `copyengine_pending_dropped_is_joined`: a batch that goes leaves nothing pending.
- `copyengine_a_write_of_ours_after_the_pipe_joins_first_and_the_detector_catches_one_that_does_not`: the snapshot rule. Built order: the copy keeps the bytes from before our write, the next submission's own snapshot has the write. MUST FAIL case: a write without the join first leaves the later epoch in the copy (asserted different) and the detector fires.
- `copyengine_pipe_detector_control_is_caught`: the planted control is caught, and nothing is reported without a write.
NOT TESTED by a unit test: the host.rs join placement itself (`Batch::step_beside_front` needs real steps with
shadows); covered in the game by the detector line.

## 5. The run (for MAX)

`VICTORY_COPY_ENGINE=pipeab` + `VICTORY_PREP_SPLIT=1`, VICTORY_LOG must contain `victory_gpu::copyengine=info`
(cecount2's lesson), plus `VICTORY_STALL_STACKS` (load stall history). Helipad, FAST. Read the `COPY ENGINE` line:
- engaged: `FRONT ... ADMISSION front spreads N = piped P + refused [...]`, unaccounted 0.0; in the ON turn `piped`
  ~21 a frame, `pipe_off` ~0; `piped: pieces`, `run by the submitting thread at the join`, `joined by [...]`.
- correctness: `WRITES OF OURS WHILE PENDING 0`; `planted` = `caught` and > 0 after ~13 s (1 in 256 of ~21/frame).
- the answer: `PIPEAB ... not piped X ms/frame, front on the submitting thread A; PIPED Y ms/frame, front B`.
  Today's A = 5.27 ms (the spread wall). Expected B: 2.5-4.5 ms if the first join comes early in the steps (GpuWrite
  15 a submission, Host 5), ~1-1.5 ms if most joins read `end_of_steps` (GUESS; `other work while pending` and
  `joined by` say which). Frame Y - X: the submitting thread is the frame's critical path (the card idles behind it),
  so up to the same ms, GUESS -0.5..-3 ms of 30.6, within the 2.6 ms launch noise only in its upper half: the A/B
  inside one launch is why `pipeab` exists.
- `order` as a second launch only if `PIPED` shows the join waiting (`of it waiting`) for a long piece.

Share of the 16.67 ms contract: the gap is ~14 ms at the helipad; this is GUESS 0.5-3 ms of it (4-20%). No measured
path to 16.67 exists.

## 6. Not verified

- Nothing ran in a game. Every ms above for the pipe is GUESS.
- Where the first join falls in a submission's steps: NOT OBSERVED until the run (`joined by`).
- The refreshed bytes under `pipe`: NOT OBSERVED except by the ordering detector.
- `ask_ahead_done` called at the join instead of right after the spread: CODE says no step beside the spread asks the
  watch; not observed.
- The load stall's cause: U_Lim. The sample cap is hardening, not a proven fix.
- Not reviewed independently (loop step 6): `pipe` reorders work on the submitting thread around title memory reads;
  it should not run before a review of the join placement in run_deferred.

## 7. Review answers (ARCH5-2-FIX-1, 2026-12-06, commit 9c7f677ee on max/arch5-2)

Sources: code graph (graph.json was mid-rebuild; the 12-06 13:31 backup `graph.json.bak-20261206-1331`, callers of
`copy_mapped`, `land_range`, `kernel_will_write`, `write_mapped`, `land_with`; lines checked in the worktree), contracts
CP-A2 / CP-A25 (docs\contracts\CP.md rows 43-44, 82-83). Kit and Exa: not used (host-only bookkeeping; no console guarantee
beyond CP-A2 / CP-A25 and no driver behaviour in question).

| finding | state | test |
|---|---|---|
| P1-1 (a) control was arithmetic | FIXED: planted through the production route (`ours_wrote(R_CONTROL)` while the spread is pending); caught = the submitting thread's count moved | `copyengine_pipe_control_goes_through_ours_wrote` (FAILED on 1d72696aa's logic, passes now) |
| P1-1 (b) observer blind to other routes | FIXED: process-wide `PIPE_PENDING`; a `Writing` scope at every route of ours that writes title memory, counted by route x who (submitting / piece / other); outermost route only; `unnamed` = a title write at `copy_mapped` with no route around it; VIOLATIONS = submitting thread or a piece, not a lazy landing | `copyengine_observer_counts_by_route_and_who`, `copyengine_a_write_of_ours_after_the_pipe_joins_first_and_the_detector_catches_one_that_does_not` (now through `ours_wrote`) |
| P1-2 preparing reads low under pipe | FIXED: pieces' `preparing_add` goes to their spread (`piece_preparing`); the join adds time before the hand-out + hand-out + join; steps keep theirs | `pipe_finish_keeps_step_time_in_preparing` (FAILED on 1d72696aa's logic, passes now) |
| P2-1 pieces run inside `batch.fill()` | FIXED: counted per spread (`inside other spreads' waits`), added to the front's cost, taken out of the fills' wall | `copyengine_pieces_run_elsewhere_by_the_submitting_thread_are_counted` |
| P2-2 note's CP-A2 sentence wrong | FIXED in sec. 3 (a later moment is used, within CP-A2) | - |
| P2-3 helper jobs hold the work | FIXED: `work` taken at the join (RwLock<Option>) | covered by every join test (no separate test) |
| P2-4 join placement untested | FIXED: `copyengine_host_only_notes_and_fills_run_beside_the_front`, `copyengine_host_every_batch_method_that_refreshes_or_writes_joins_the_front` (end_of_steps, flush, flush_one, title_written, title_wrote, title_written_at, refresh_textures). Mutations: see sec. 8 | |
| P2-5 panicking piece hangs the join | FIXED for helper panics (a share counts finished on unwind). A panic on the submitting thread itself leaves `PIPE_PENDING` raised (counts keep running; the submission is lost anyway) | `copyengine_a_piece_that_panics_does_not_hang_the_join` |
| P2-6 non-gathered fill path | NOT FIXED, recorded: unreachable under FAST (wide fills on); U_Lim whether `lux_fill` / `frame_fill` read host copies | - |

Late submissions (review "not checked" item 1), CODE: YES, a submission can be prepared after the title's submit call has
returned: (a) held parts (`queue.rs` release_held -> `execute_late` L389 / the synchronous branch), prepared when the title's
wait is met, default path; (b) `VICTORY_ASYNC_SUBMIT=1` (queue/behind.rs `Lane`, `execute_late` L877; not in FAST). There the
old path's refreshes already read after the call. The pipe's longer window stays inside that `submit_inner`: every piece is
joined at JOIN_END, before `flush` and before the lists go to the queue, so before the title can be told the work ran (fence
values / bottom-of-pipe writes are written by flights after the card ran them). CP-A2: kept (read before execution and before
any tell; for a held list after its wait is met, as before). CP-A25: duty kept (pre-call writes are read), freedom used longer
(a post-call write may be seen or missed). WT: SILENT. No join before the call's return is needed; behaviour unchanged.

Routes and what reaches them under FAST (CODE; all count only while `PIPE_PENDING` > 0, i.e. `VICTORY_COPY_ENGINE` with
`pipe`/`pipeab` in a piped turn):
| route | site | reached under FAST by |
|---|---|---|
| step_copy | host.rs `run_deferred` Step::Copy | title buffer copies on the CPU (joined first: 0 by construction on the submitting thread) |
| placed | host/place.rs `Placed::prepare` (free) | placed copies with a free destination (joined first) |
| run | host.rs `run_deferred` Step::Run `work()` | code of ours on title memory (joined first) |
| texture_read_back | texback.rs `land_with` | texture read-backs (any thread) |
| queue_write | queue.rs `Written::write` | bottom-of-pipe values / timestamps / buffer copies behind a list (flight settle) |
| merge_put_back | host.rs `write_mapped` (callers: `Shadow::put_changed`) | copy-back of what shaders wrote (LAND_ON_HELPER=1: helper threads) |
| lazy_land | lazy.rs `land_ahead` put | LAZY_LAND=1: a read of a page ahead, a fault, a let-go (allowed beside: order-free) |
| kernel_write | watch.rs `kernel_will_write` / `kernel_writing` | runtime file reads (hle files.rs, dstorage.rs, xmem.rs), mod menu writes, prot pins |
| unnamed | host.rs `copy_mapped_inner` with title_dst | any title-destination copy with no route above |
| control | Pending::begin_with (1 in 256 piped spreads) | the pipe itself |
NOT OBSERVED: raw stores of ours into title memory that go through none of these (none found by grep of `safecopy::copy`,
`write_mapped`, `copy_mapped(.., true)`, `WriteProcessMemory`, `NtWriteVirtualMemory`; heap_twin writes the twin, not title
memory); writes inside a `run` closure count as one; the title's own stores; the bytes themselves (no byte check, review fix (c)
not built: I_Lim, cost).

## 8. Mutations (ARCH5-2-FIX-1)
Each applied alone on 9c7f677ee, run (`cargo test -p victory-gpu --lib -- copyengine --test-threads=1`), reverted with
`git checkout`, `git status --porcelain` empty after each:
- M1 end-of-steps join removed (`Batch::end_of_steps` keeps only `fill()`): 17 passed / 1 FAILED,
  `copyengine_host_every_batch_method_that_refreshes_or_writes_joins_the_front`.
- M2 Copy marked safe beside the front (`step_beside_front`): 17 passed / 1 FAILED,
  `copyengine_host_only_notes_and_fills_run_beside_the_front` ("copy must join the front spread first").
Not covered by a unit test: the loop-top join in `run_deferred` itself (needs a HostList with steps); it calls
`step_beside_front`, which M2 covers. Step::Texture and Step::Placed are not in the beside test (no Staging / Placed
constructor from the tests: `Placed::from` is private); Placed falls in the `_ => false` arm.

Off path (switch unset): `PIPE_PENDING` is raised only in `Pending::begin_with`, reached only under `counting() &&
pipe_now()`; each route site adds one relaxed load of it (copy_mapped_inner only when title_dst), `preparing_add` one relaxed
load, `Batch::fill` reads the thread-local only when counting. No decision changes; checked by reading every hunk of
`git diff 1d72696aa 9c7f677ee`.
