# CARD-STEPS-LATE-1: learned-page fills without the wait (Opus, acct 2; no game, nothing pushed)

Branch `max/steps-late` in `W\build-steps-late`, from integration 989510c2a. Brief: `notes\process\CARD-STEPS-LATE-1-BRIEF.md`.
Labels: MEASURED (run logs) / CODE (this tree, file:line) / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 1. Why a wait was 20-34 ms while the card was mostly idle (CODE + MEASURED; MAX's guess holds)
- A learned-page refusal (`take_steps`, card_steps.rs: `Err(WRITTEN_LATE)`) throws away the WHOLE plan of steps on the card, not only the learned fill. `submit_inner` (host.rs ~12809) then finds `own == None`, `late_blocked(runs)` = WHY_READ, and with relay stage 2 waits in `relay_wait(WHY_READ, |line| blocked_by(line.blocking(), runs) == None && !copied_read)`: until NO flight in the air declares a write over ANY read of the submission.
- `Line::written` (= blocking) shrinks only when the relay thread has FINISHED landing a batch: it is rebuilt from the flights still in the line at the end of `relay_land` (host.rs ~11471 `written.clear()` ... `join_ranges(written, ranges)`), and `relay_wait` looks again only on `LINE_LANDED`.
- The skinning passes declare the title's whole 174 MB heap written (card_steps.rs header), and the constants ring lies in it, so practically every flight ahead blocks: the wait is the relay's copy-back of everything in the air, not card work.
- Lines (run 20261206-211252, steady state, last frame lines): `submissions sent ahead per frame: 21.0 in 1.0 settles ... 25.8 ms waiting for the card ... title memory read 1.0 (... a fill of upload memory 1.0 ...)`; `the relay per frame: 21.0 flights landed in 4.9 landings ... that thread waited 12.0 ms for the card with nothing to land ... and was 40.2 ms landing in all`; `the card's clock: ... about 58% busy ... the submitting thread stood waiting for the card 25.8 ms`; learn: `1.00 submissions refused for a learned page; 15 pages learned now; 81.0 fills in 3.00 submissions done when the card got to them`; card steps: `17.00 fills ... 1.00 submissions refused and waited`. So one refusal a frame = one settle = ~26 ms, while the relay spends 40 ms a frame landing.
- Where I differ from earlier notes: SETTLE-10MS-1 / SETTLE-WAIT-DESIGN-1 were about `wait_for_other_writers` (refreshes under other copies, UB=0); this wait is the `late_blocked` path they named as "needs its own trace". SETTLE-WAIT-DESIGN-1 option (c) ("defer the reading list, not the thread", a queue Wait on a fence our thread signals) was PARKED for a deadlock risk "if any landing work needs the same queue": that risk is real (CODE: without `VICTORY_RELAY_COPY=1` the relay's fetch runs on the card's direct queue, host.rs ~11193, and would stand behind our queue Wait). The route below takes (c) only where it holds: with `VICTORY_RELAY_COPY=1` (fetch on the copy queue, ~11179; no GPU wait exists on that queue: the only `.Wait(` calls in host are ours, 12009 / 13324). Without it the fill waits as today, counted (reason 6).

## 2. Refusals today, by kind (run 211252)
The log does not split them: `1.00 submissions refused for a learned page` (steady; 1.75 a frame over the run per the brief), and `refused` merged "reads what a flight writes" with "done on the card". NOT OBSERVED by kind; the new line splits them (section 4). From the code: a fill that reads what a flight writes is always taken on the card by the plan (all `asked` steps are), so every refusal at `=1` was a fill the plan had put on the card.

## 3. The build: `VICTORY_LATE_FILLS=2` (launch only; needs `VICTORY_CARD_STEPS_LEARN=1`; unset and `=1` unchanged)
Routes per learned fill (`learn::routes`, pure, tested):
| learned fill | route at `=2` | rule kept |
|---|---|---|
| left to the CPU, reads nothing a flight writes | at the card's turn (as `=1`) | CP-A2 / GX-A19 / LD-A16 SILENT on the read moment; LD-A1 |
| done on the card because it reads what a flight writes | taken OFF the card; our thread waits for the card to reach the value before the submission AND for the landing of the flights ahead that write its bytes (`mark_of`, line order), then copies title memory into the upload memory; the queue waits on our fence | the same bytes the refused wait gave (landed flight bytes + title writes up to the card's turn): CP-A25 Duty kept, LD-A1 kept |
| done on the card only because a copy on the card behind it writes what it reads | off the card, at the card's turn | order kept (that copy lands with the submission, after the read) |
| read through a placed copy's source (redirected) | waits, reason 3 | I_Lim: those bytes are on the card only |
| a copy done on the card AHEAD of it writes what it reads | waits, reason 4 | I_Lim: they reach title memory only at the submission's landing |
| a copy done on the CPU BEHIND it writes what it reads | waits, reason 5 | I_Lim: that copy is done when prepared, before the card's turn. `=1` has the same hazard and does not look; kept as it was |
| reads what a flight writes, relay fetch on the card's own queue | waits, reason 6 | I_Lim (deadlock otherwise, section 1) |
A fill writes only upload memory, so nothing else of the plan depends on one taken off the card; the plan is otherwise unchanged. If nothing else is left on the card the list of ours goes anyway (one barrier), so the fills still have their fence.
- The wait that remains for the worker: only the landings up to the LAST flight now in the line whose declared writes meet the fill's bytes (relay lands in order: I_Lim; everything ahead of that flight lands first anyway). Mark taken under the submission lock before the submission joins the line (`host::landing_mark`), so it never names a later flight. Bounded at 2 s, then the fills are done anyway and counted.
- The refused path (reasons 0-6) keeps today's `relay_wait`; it is already flight-exact for what the submission then reads on the CPU (all its reads), so not narrowed further.
- Deadlock argument (in the header of learn.rs): the flights the mark names are ahead on the queue, run without the submission, and the relay lands them without the submission lock or anything of the worker; with the copy-queue fetch nothing of the landing is behind our queue Wait. Worker FIFO = queue order. Panics caught, signal always given.
- Where: `crates/victory-gpu/src/host/card_steps/learn.rs` (routes, mark_of, Admission, put_off::{mode, Later, serve}), `card_steps.rs` `take_steps` (routing, taking fills off the plan, the mark), `host.rs` (`landing_mark`, Handoff field type). Unset: `learn::on()` false, nothing learned, routes return empty: same decisions; `=1`: same decisions as `refused` before (tested at mode 1).

## 4. Admission line (target `victory_gpu::host::card_steps::learn`, every frame-rate line, learning on)
`card steps, learned-page fills (VICTORY_LATE_FILLS=N), per frame: C submissions with learned-page fills = P all put off (F fills when the card got there, L also after the landings) + W waited (late fills off, reads what a flight writes (=1), done on the card (=1), placed copy, card copy ahead, CPU copy behind, relay on the card's queue) + B refused by the plan of steps on the card first + A refused by a later check of card steps; unaccounted U; the submitting thread waited X ms after R refusals for a learned page; the card stood behind our fence Y ms (Z of it for landings) in J jobs, K with a landing wait, T landing waits past 2 s, Q jobs whose fills panicked`.
U = 0 by construction (a drop guard counts every way out after the look); a line may show 1 when a submission is counted across the line's moment. Population: submissions whose steps card steps planned (nothing in the air or `copied_read` refusals never reach the plan: not candidates). "Card stood behind our fence" = from the worker seeing the card reach the value before the submission to our signal (an upper bound of the card's idle there).

## 5. Tests (module, through tools\lock; quote of the result below)
New, each with a must-fail case: `late_fills_2_routes_every_kind_or_names_why_it_waits` (=1 refuses the same submissions), `the_submitting_thread_is_not_held_at_2` (refusals counted 0 at =2, 1 at =1), `every_submission_with_learned_fills_is_counted_once` (a lost guard shows unaccounted 1), `the_landing_mark_is_the_last_writer_ahead` (not the first writer's), `a_fill_put_off_after_the_landing_sees_the_flights_bytes` (no mark: old byte), `the_cards_queue_order_is_kept` (fake card + queue; no card wait: S2's fill before S1 ran), `the_worker_always_signals` (without the catch: no signal).
RESULT: see section 8.

## 6. The ONE arm MAX launches
base5's config (exe of the next train with this branch; Series X + host RT, shop pose, `VICTORY_CARD_STEPS=2 VICTORY_CARD_STEPS_COUNT=1 VICTORY_CARD_STEPS_LEARN=1 VICTORY_RELAY_COPY=1`) with `VICTORY_LATE_FILLS=2` instead of 1. Proposed as the base value if it holds. One launch, phase A = `=2` only needs launch (switch is launch-only; no live ABAB).
Lines that judge it (each frame-rate line):
1. the admission line: `all put off` ~ the 1.0-1.75 refusals of base5 moved there, `waited` small and named, `unaccounted 0`, `landing waits past 2 s` 0, `panicked` 0;
2. `submissions sent ahead per frame: ... in N settles ... X ms waiting for the card ... title memory read ... a fill of upload memory`: settles from 1.0-1.8 toward 0.1 (base3), ms from 25-60 toward 0.5;
3. `the card's clock ... the submitting thread stood waiting for the card`: falls; the admission line's "card stood behind our fence" says what moved onto the card;
4. the count line `differing ... on the CPU` and region 0xd40000000..0xd80000000 lines: must not rise against base5 (correctness observer for the moved fills; they are compared at landing as CPU fills);
5. frame ms against base3's 39.8 / 36.0 and base5.
Stop as soon as lines 1-3 have two steady minutes.

## 7. Not verified / open
- Not run in a game. Whether the card's new idle behind our fence (it now waits for landings it did not wait for before) costs more than the submitting thread saved: U_Lim until the arm. The relay lands 40 ms a frame serially; if the moved fills' writers are always the last flights, the card waits for that landing.
- Other landing work on the direct queue that I did not find (I checked `.Wait(` and `ExecuteCommandLists` in host.rs; the bound + counter is the observer).
- Learned fills of submissions card steps never plans (nothing blocks them) are still filled when prepared (as `=1`): counted nowhere (they are not refusals). The lazy `narrow` mode: the mark uses the flights' full declared writes (superset: may wait for more, never less).
- Sources: code graph tried first (`graphify explain`): the snapshot predates `learn.rs` (no node) and is ~380 lines behind in host.rs (`relay_wait` L7124 vs L7502), so lines were read in the worktree. Kit graph not used: the rules are in the header's map from docs/contracts (same kit) and nothing new reaches the title beyond the read moment (SILENT, as the map says). Exa not used: the one D3D12 point (a queue Wait does not hold another queue's work) is how our own code already uses the copy queue. Ref clones (trustno1-coder/VIctory-NVIDIA put-off): not searched for a later version (no `W\ref\` clone of it found by name in this session: NOT CHECKED).
- Full check.py not run (conductor's, once per train).

## 8. Test result
`tools\lock run --kind test --owner CARD-STEPS-LATE-1 -- cargo test -p victory-gpu --lib card_steps::` (exit 0): `test result: ok. 40 passed; 0 failed; 1 ignored` (33 before + the 7 new; the ignored one wants a process of its own, as before). Commit `a4ea95e10` on `max/steps-late`. (A doc-comment move in host.rs, the header line and CHANGES.md were edited while that build ran: comments only.)
Switch table: `VICTORY_LATE_FILLS` launch only; unset/0 = as before, 1 = the port's (unchanged), 2 = this; needs `VICTORY_CARD_STEPS_LEARN=1`; the landing route also needs `VICTORY_RELAY_COPY=1`. Default unset. Proposed base value after the arm: 2.
