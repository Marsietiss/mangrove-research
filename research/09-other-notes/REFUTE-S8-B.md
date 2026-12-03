# REFUTE-S8-B: the S8 gate design, refuted on cost, evidence and whether its tests can fail

Independent refuter B. Read-only (no build, no cargo, no game). Lens: COST, EVIDENCE, and WHETHER THE TESTS CAN FAIL.
Design under refute: ZEROCOPY-S8-GATE-DESIGN.md. Code read in `build-s5-fix` (max/s5-fix + max/replan-fix).
Labels: CODE / MEASURED / DESIGN / GUESS. ASCII only; no kit text.

VERDICT: **BUILD WITH CHANGES**

The two settlements point the right way (the free-physical floor is not the guard; the 38 ms stop is a
half-frame at 76-85 ms frames). But the design as written cannot yet be said to distinguish "the fix works"
from "the run proved nothing": its central quantity T is never wired to the window, its launch budget is
undefined at the very level G3 runs, one must-fail test blesses a wrong S8 behaviour, and three counters (drain,
witness, stop cause) have no positive control that can fail. None of these needs a redesign; each needs a line
of design text and a named test.

---

## P0: the run cannot produce the evidence it claims to produce

### P0-1. T is never wired to the window; Window is fixed at `start_run`, so the fix is inert as specified

Design text contradicted (section 3.3): "T = the measured origin-token interval: the EWMA (8 samples) ...
clamped to [16 ms, 250 ms] ... Printed in the line as `T 84.0 ms`" and "Numbers: record 1 token (kept from S3)
or 1.5T; stop 2 tokens (kept) or 2.5T. At T = 80 ms that is record 120 ms and stop 200 ms (today 25 / 38)".

Code: `own_state::Window` is a `Copy` struct of fixed `u64`s (`own_state.rs:227-245`, default 1/25/2/38 at
:243). `Tickets::new` takes a `Window` and stores it in `Inner.window` once (`own_state.rs:532-549`).
`own_wire::start_run()` calls `start(sink, Window::default())` (`own_wire.rs:63-66`), and `own::level()` calls
`start_run()` exactly once, lazily (`own.rs:143-158`). There is no setter, no atomic, no live update of
`Inner.window`. `record()` reads `w.record_ms` (`own_state.rs:816-823`); `landing()` reads `w.stop_ms`
(`own_state.rs:1097-1098`).

Concrete sequence as written: level resolves -> `start_run()` -> `Window::default()` (record 25 ms, stop 38 ms)
-> the title's normal 80 ms flight lands with `ms = 80 > 38` -> `window_stop` -> `stopped` -> G3 shows
`stop lines 1`, the same false stop G2 showed at 326 ms. The EWMA is printed, but it never reaches a check.
This is the design's own "the 38 ms stop ... is the wrong unit" (section 0b) reproduced.

Smallest fix: put T where the checks can read it without a setter. In `frame::wait`, the ORIGIN branch already
computes `origin_base().elapsed()` and stores `ORIGIN_MS` (`frame.rs:418-421`); keep the previous origin time
in a static and store `T_US: AtomicU64` there (one subtract and one EWMA per frame, see "could not break").
`record()` and `landing()` compute `let t = T_US.load(); let ms_lim = (mul * t) as u64;` at check time; keep
`Window.record_ms`/`stop_ms` only as the fallback when `T_US == 0` (fewer than 4 samples). The Window struct
stays for the token counts.

Test to add: `the_window_uses_the_measured_period_not_the_default_38ms` (T = 80 ms, a 60 ms flight at 1 token
is not a stop; T = 16 ms, a 60 ms flight is a stop). This fails on the current code (38 ms stops the first).
Existing tests that PASS while the claim is false: every `window_case(...)` test (`own_state/tests.rs:284-323`)
and `a_ticket_that_lands_after_the_window_is_a_stop_line` pass on the unchanged fixed window, so none of them
would catch an inert T.

### P0-2. The launch budget (a1) is undefined at `gates`, and `Check::room` = "a reserved slot is free" makes G3's `yes > 0` unreachable or the reservation unbounded

Design text contradicted (section 2.2 a1): "At the level's start (before the title's heap grows), allocate and
commit the store machinery for the chosen scope and hold it for the run: `slots = 4 live per block x blocks in
scope` ... `Check::room` becomes 'a reserved slot is free', not a global reading. A plan with no slot is
NO(`Why::NoRoom`)". And section 4: G3 is "Same rig and shape as G2 (`gates`, nothing stored ...)"; bar 2
requires "a line with `made > 0` and `all met`, and `yes > 0`".

Code: at `gates`, `stores(Level::Gates)` is false (`own.rs:84-86`, `:60-78`). The plans at gates name the
title's blocks (whatever the submissions declare), and those are not known at "the level's start". So "blocks
in scope" is either (i) zero, in which case `Check::room` is false for every plan (`own_wire.rs:304`,
`record()` picks `Decision::No(Why::NoRoom)` at `own_state.rs:844-845`), the level still makes tickets but never
a YES, and bar 2 (`yes > 0`) can never be met; or (ii) every block the run will ever declare, which is not
enumerable before the first plan and would be a per-block reservation of 4 slots across the whole private heap,
which contradicts "our store machinery is small and ours" (section 2.1 D4). In case (ii) the reservation could
fail and precondition row 15 would "refuse the level, one line" (section 2.3), and G3 could never print
`all met`.

Smallest fix: define the budget per level and say it: at a storing level, `blocks in scope` is the level's fixed
set (the canary block at S8, the eight at S9); at `gates` (and any level where `!stores(level)`), reserve the
same fixed canary set, or keep `Check::room = true` when `!stores(level)`. Never size the budget from the
title's declared blocks. Then bar 2 is reachable at gates and the reservation is still small (2 MiB + 4 slots).

Test to add: `the_gates_level_gets_yes_with_no_title_blocks_in_the_budget`; must-fail
`room_is_true_at_a_storing_level_with_no_slot` (room must come from a slot when `stores(level)`).

### P0-3. "in_place emptied" on a fence-age stop is wrong at a storing level, and the must-fail test blesses it

Design text contradicted (section 3.3 STOP row): "`window_stop`: in_place emptied (a store that has not run yet
is not allowed; a store already run is detected and the block struck)". And section 3.6 #5:
`the_window_stop_empties_in_place_and_strikes_the_block` - "at a storing seam no store runs under a stop; must
fail against `StoreOnStop`".

Code: the store runs inside the pass, the fence is signalled after the pass, and `Late::Run` is only processed
after its fence (`host.rs:7060-7079`, `10457-10464`); `own_wire::land` then does fenced+ran+landing in one call
(`own_wire.rs:376-419`). So at the instant the stop is evaluated (the fence / `land`), the store has ALREADY
run. "a store that has not run yet" is never the case at the fence; the only place a window NO prevents a store
is RECORD (`record()` returns `No(Why::Window)` before send, `own_state.rs:842-843`). Emptying `in_place` at
the fence therefore does not prevent anything; at S8/S9 it tells the S6 eager flow that the stored blocks were
not stored, so H does not advance for the card's bytes and the eager flow re-lands the CPU's copy over the card
store. At `gates` nothing stores, so the test passes and blesses the wrong S8 behaviour.

Smallest fix: on a fence-age stop, KEEP `in_place` (H must move by the stored mask) and strike the block; only
a record-time window NO removes a block from the store. Rename the test
`the_window_stop_keeps_in_place_and_strikes_the_block`; the must-fail variant is the current "emptied" shape at
a storing level (where the eager re-put over the card's bytes is observable).

---

## P1: findings that make a bar unable to fail, or fail for the wrong reason

### P1-1. A maintained must-fail test contradicts the design's own 1.5T rule at the run's own T

Design text (section 3.3): record NO when "`>= 1` token old **or** `> 1.5 x T`"; and section 3.6 #10: "The
existing must-fails stay: ... `a_stalled_frame_counter_does_not_extend_the_window` ...". The existing test
asserts `window_case(Flaw::None, 0, 80) == No(Why::Window)` with the comment "the flight is 80 ms old"
(`own_state/tests.rs:314-318`). At the G2-observed frames (76-85 ms), T is about 80 ms, so 80 ms is 1.0T, which
is INSIDE `1.5T` (120 ms): the design's rule says YES, the kept test says NO. They cannot both hold at the
run's own T.

Smallest fix: keep the test but make T explicit (a `Window`/Sim field set to 38 in that test, or a new
`at_T_80_a_120ms_flight_at_record_is_no` plus `at_T_80_an_80ms_flight_at_record_is_yes`). The point of the test
(the counter stands and time passes) is kept; only the threshold moves with T.

### P1-2. Bar 4 ("age tokens 2 and 3+ both 0") is on the wrong histogram; a legal case-C drain trips it

Design text (section 4 bar 4): "`age tokens` 2 and 3+ both 0". But section 3.2 and section 4 also say case C (a
late landing, "our read-back late, the store on time") is a DRAIN and "B/C do not void the count run".

Code: `landing()` increments `age_tokens` for EVERY landed ticket, before the YES check
(`own_state.rs:1093-1096`), and the window stop is gated on `has_yes` (`:1097-1098`). So (a) a non-YES plan
that lands at 2 tokens increments `age_tokens[2]`, and (b) a YES plan that is a legal case-C drain (landing age
out, fence age inside) also increments `age_tokens[2]` or `[3]`. Either trips bar 4 and VOIDs a run that
section 4 says is not VOID.

Smallest fix: add a second histogram measured at the FENCE for YES tickets only (`fence_age_tokens` and
`fence_age_ms_max`) and bar on that; keep the landing histogram informational. Test:
`a_late_landing_drain_does_not_count_as_a_window_breach` (assert `fence_age_tokens[2] == 0`,
`age_tokens[2] == 1`).

### P1-3. Bar 5 (drain) cannot fail: "if any", no positive control, and the named causes `Cap`/`Stalled` do not exist

Design text (section 4 bar 5): "if any, the cause is named and is one of `Commit`, `LateLanding`, `Window`
(record), `Cap`, `Stalled`; `drained N` equals the sum of `drain()` calls". Section 3.4 lists only `Commit`,
`NotResident`, `LateLanding` as drains and "`Window` stays the stop cause".

Code: `Cause` has no `Cap` and no `Stalled` (`own_state.rs:159-184`); `list_cap` drains with `Cause::Window`
(`own_state.rs:1002-1009`), so a raised list cap is misreported as a window drain; a Stall is a MAY refusal
`Why::Stalled`, not a drain (`own_state.rs:730-731`). On this rig the commit floor is unlikely to fire: G2 had
22,609 MB left to commit (ZEROCOPY-RUNG-2 F1) and `effective_commit` returns the pagefile when physical <= 6
GiB and `max(pagefile, physical-2GiB)` above (`residency.rs:547-556`), so `critical_commit` is false. If no
LateLanding drain occurs either, G3's line is `drained 0`, the bar "0 equals the sum of drain() calls" is
trivially true, and the drain counter is never exercised.

Smallest fix: (i) add `Cause::Cap` and make `list_cap` `self.drain(Cause::Cap)`; drop `Stalled` from the bar
(it is a refusal, already counted as `stalled N` in the line); (ii) add a one-shot diagnostics switch (e.g.
`VICTORY_INPLACE_DRAIN_ONCE=commit|latelanding`) that fires one drain at a chosen ticket, so G3 prints
`drained 1 (Commit)` and the `room:` field shows commit below the floor once. Test: assert
`drain_cause() == Some(Cause::Cap)` in `raising_the_list_cap_drains_the_level` (that assertion FAILS on today's
code, which drains with Window); add `a_forced_drain_once_shows_one_drain_and_its_cause`.

### P1-4. The witness has no positive control; "not resident refusals 0" passes if the witness is absent

Design text (section 4 bar 7): "`not resident` refusals 0 at `gates` (ours are resident); the witness runs and
is counted (the positive control)". And section 2.2 a3: "If the build of S8 does not include the witness, S8's
claim is explicitly 'resident pages only' and the line prints the non-resident refusal count (must be 0 at
S8)." A count of zero refusals is identically produced by a witness that never runs, so it is not a positive
control; the design's own VOID list ("the witness absent (counted zero without a positive control)") concedes
this but supplies no control.

Smallest fix: the line prints `witness: pages Q, resident R`; the bar is `Q > 0` and `R == Q` at gates (Q =
blocks x pages queried), not `refusals == 0`. Add a unit must-fail that creates a non-resident page (a block
touched, then `VirtualFree(.., MEM_RESET)` or a working-set trim via `SetProcessWorkingSetSize(-1,-1)`, then
`K32QueryWorkingSetEx`) and asserts NO(`not resident`). The query already exists as `look_resident`
(`own_count.rs:279-309`, batched per 64 KiB page). Tests: `the_witness_queries_every_block_page_and_says_so`;
must-fail `the_witness_absent_prints_zero`.

### P1-5. The line is not decidable from: wrong counter, wrong order, no per-stop record

Design text (section 3.4): "`stop_line()` and the window path increment the same `counters.stops`; ... the line
prints `drained N (cause)`, `stop lines N (cause)`, and the last error text." Section 4: "The line to read, in
this order: `canary precondition`, `made/yes`, `stop lines`, `age`, `T`, `room`." Section 4 bar 9: "if a
take->landed > 2.5T occurs, the line says which of A/B/C it was".

Code: the line's `stop lines {}` is `STATS.window_stops` (`own_wire.rs:551`, `:588`), a global incremented
only by the window path (`own_wire.rs:388-392`); `stop_line()` (model) never touches it, so a Twin/Neither stop
(`own_wire.rs:414-416`) is invisible in `stop lines`. `Counters` has no `stops` field (`own_state.rs:304-326`).
The line's field order is fixed by the format string and ends with `canary precondition` (`own_wire.rs:589`);
`stop lines` is near the end, and `T`/`room`/last-error do not exist. In G2 the run note says plainly "My
mid-run checks looked at the precondition text and cut the line before `stop lines`" (ZEROCOPY-RUNG-2, process
note): MAX missed the stop mid-run for exactly this reason.

Smallest fix: (i) `Counters.stops` incremented by BOTH `stop_line()` and the window path, and line_of reads it
(not `STATS.window_stops`); (ii) move `stop lines N (cause)`, `T`, `room:`, and the last error to immediately
after `inplace tickets`, before `made`; (iii) write a per-stop record at the stop: fence age ms, landing age ms,
token advance, commit MB. Then MAX can write STOP-RUN on `stop lines > 0` from the first screen, and A vs B vs
C is decidable. Tests: `the_line_puts_stop_lines_first_and_names_the_last_stop`;
`the_line_shows_a_window_stop_and_the_counts_agree` (design's #6) now also asserts the non-window stop_line
path is visible.

### P1-6. The fence stamp is the batch entry, so every flight in a batch is over-aged by the batch spread; that errs toward the bar that voids the run

Design text (section 3.1): "The cheapest honest point is `relay_land` entry (it is after the fence wait, F5; it
over-estimates by at most the batch's spread, i.e. it errs toward stopping, never toward storing late)."

Code: `relay_land` takes `landing = Instant::now()` at entry (`host.rs:10363`), and `land` is called per item in
the loop (`host.rs:10463`). The batch is every item up to the first un-run fence (`host.rs:7069-7079`). With
32 lists in the air, one batch can hold flights that fenced 0-2 frames apart; ageing all of them from the
batch's max over-estimates the earliest by the spread. A false window stop is exactly bar 3 (0 stops) and the
pre-registered VOID, so "errs toward stopping" errs toward voiding a good run.

Smallest fix: stamp each flight at the point it is selected, not at `relay_land` entry: in the relay loop after
`GetCompletedValue`/`landable`, record `Instant::now()` into the `Late::Run` being drained. Test:
`two_flights_of_one_batch_are_aged_by_their_own_fence` (one fenced 0, one 90 ms; the first must not be a stop).
Note: this one is free in cost terms (see "could not break" - the entry stamp already exists and could be
reused if the batch is small).

### P1-7. The effective stop is 2 tokens (2 frames), or 2.5T when the counter stands; the signed bound is "about one frame"

Design text (section 0b): "the stop is a fence-age breach (a store outside 'about one frame')". Section 3.3:
"STOP ... `fence age >= 2` tokens **or** `> 2.5 x T`". Section 3.5 claims LD-A15 "kept (the user's 16:54
sign-off)".

The OR means the stop fires on whichever comes first. In the normal case the token clause fires at 2 tokens = 2
frames (160 ms at T = 80), not one frame. When the counter stands (the case the ms guard exists for), the only
bound is 2.5T = 190-212 ms = 2.5 frames. So a store can legally be 2.5 frames late in exactly the stalled case.
The old 38 ms made the normal bound half a frame (the G2 bug); the fix removes that, but 2.5T is not "about
one frame" - it is 2.5x the signature. The design should either tighten the ms guard when the counter stands
(e.g. 1.5T) or state in the design that the user's window is being widened to 2.5 frames and get that said to
the user.

Test to add: `the_ms_guard_when_the_counter_stands_is_the_signed_one_frame` (if tightened), or a design note
naming the widening. This is the answer to the brief's question (3): at 76-85 ms frames a 2.5T stop is
190-212 ms, meaningfully tighter than "no window" (unbounded) but not tighter than "a few frames", and wider
than the one-frame sign-off.

### P1-8. The design does not say which W4A-3 section 7 bars it replaces; one of them is missing from bar 8

Design text (section 2.2 a4): "The W4A-3 stop line `free RAM < 1.5 GB` becomes `commit < 1536 MiB -> drain`"
(free RAM is addressed). Section 4 bar 8: "the old clean bars: hook waits 0 over >= 100k calls, ceiling 0,
mapping-held 0, neither 0, outside 0, kernel would-wait 0, G2 unknown 0, open back to 0, dropped 0".

W4A-3 section 7 stop lines also include: "waits (G1 + G2 + entry + kernel + give-up) > 5 a second for 3 s ...
or > 1 ms a frame; pass > 1.5 ms". The design drops the give-up would-wait (`gate_would_wait`, printed in the
line, `own_wire.rs:105`, `:578`) from bar 8, and says nothing about "pass > 1.5 ms" (not applicable at gates,
but must be said) or "error 87 of ours" (not in the pre-registered stop list). Bar 4 silently tightens "window
3+ = 0, 2 at most 1 in 1,000 tickets" to "2 and 3+ both 0" (stricter; fine, but say it is a replacement).

Smallest fix: add to bar 8 "null-event would wait 0"; add a line "pass > 1.5 ms: not applicable at gates, which
stores nothing"; add error 87 to the pre-registered stop lines; state each section-7 bar as kept / replaced /
not applicable.

### P1-9. The Commit drain latches for the run, so a transient 500 ms allocation failure ends every YES; the design says "while" (resumable)

Design text (section 2.2 a2): "While `effective_commit < 1536 MiB` ... or an allocation failed in the last 500
ms (`residency::upload_refused`), the level **drains**". The word "while" and section 4 ("Not VOID: a memory
drain (B) ... which are measured and printed") imply a condition that can clear.

Code: `drain()` does `g.drained.get_or_insert(cause)` and nothing ever clears `drained` (`own_state.rs:979-988`);
`may()` refuses with `No(Why::Drained)` as long as `drained.is_some()` (`:722-723`). So one 500 ms allocation
failure (`RETRY_UPLOAD_AT = now+500`, `residency.rs:508`) latches the drain for the whole run, exactly like
G2's window stop latched the machinery 4 s in. On this rig (the title streams) this is a real way to VOID G3
for a condition the design calls non-VOIDing.

Smallest fix: make the commit condition a per-ticket refusal that does NOT set `drained` (e.g. a new
`Why::NoRoom`/a NO at MAY while `critical_commit()` is true, which clears when it clears), or state plainly
that a Commit drain is latched and VOIDs S8 for the run. Test:
`a_commit_dip_refuses_the_next_plan_and_resumes_when_it_clears` (distinguishes resumable from latched).

### P1-10. The T fallback cites `frame::live()`, which is the mod-menu cap, not the title's interval

Design text (section 3.3): "if fewer than 4 samples, the title's own interval from `frame::live()` (F6: the
title's period is already read), else 38 ms."

Code: `fn live()` is the mod-menu interval (`frame.rs:170-177`), set only when the launch had
`VICTORY_FRAME_UNCAP`/`VICTORY_FRAME_INTERVAL_MS` (`frame.rs:197-210`); otherwise `None`. It is also private
(`fn live`, not `pub(crate)`). `frame::period()` returns the pipelining depth (1-4), not milliseconds
(`frame.rs:96-112`). So the fallback does not obtain the title's interval; before 4 samples T is effectively
38 ms. At 80 ms frames, 1.5 x 38 = 57 ms, so a normal one-frame flight is refused at record during the first
few frames after a rate change.

Smallest fix: expose the title's asked interval (`Clock.interval` in `frame.rs:126-164`) as
`frame::interval()`, or say plainly the fallback is 38 ms and why that is safe. Test:
`the_period_fallback_is_the_titles_interval_not_live`.

### P1-11. The landing drain would deadlock: `landing()` holds the line lock and `drain()` takes it again

Design text (section 3.3): "DRAIN at the landing | fence age inside, landing age `> 2.5 x T` | `Cause::LateLanding`".
Section 3.4: "`stop_line`: drain + strike the block + ERROR + stop flag".

Code: `landing()` takes `let mut g = self.locked();` at `own_state.rs:1081`, computes the window at `:1093-1103`.
`drain()` and `stop_line()` both call `self.locked()` (`:980`, `:992`). `std::sync::Mutex` is not reentrant, so
calling `self.drain(Cause::LateLanding)` or `self.stop_line(..)` from inside `landing()` hangs the relay thread
(and with it every hook that waits on a ticket). The must-fail #4 test would hang, not fail.

Smallest fix: an inner `drain_in(&mut Inner, cause)` and `stop_in(&mut Inner, b, cause)` used by both the public
`drain()`/`stop_line()` and `landing()` under the lock it already holds. This also gives `stop_line` the block
parameter section 3.4 asks for (it has none today, `own_state.rs:991`). Test: a direct `drain_in` unit test
(the end-to-end test only proves it by hanging).

---

## P2: smaller, still worth a line of design text

- P2-1. `supported::precondition` still has the free-RAM row (`supported.rs:215-217`) and the test
  `each_precondition_refuses_alone` still lists the "ram" case (`supported.rs:428`). Retiring row 16 requires
  deleting that case and adding a commit case; if the retirement is partial, `the_wanted_environment_meets_every_precondition`
  (`supported.rs:408-410`, free_ram 8.0) still passes and blesses it. Only the design's #1 (free 0.5, commit 22
  -> None) discriminates.
- P2-2. `Why::NotResident` grows `Why::COUNT` from 9 to 10, `NAMES`, and `Counters.refused: [u64; 9]`
  (`own_state.rs:137-155`, `:318`); `Why::index` currently shares slot 8 for `Window|NoRoom`. Say where the new
  reason's slot is.
- P2-3. `VICTORY_SIMULATE_RAM_MB` simulates `ullAvailPhys` only (`residency.rs:16-22`); it does not move
  `ullAvailPageFile`, so it cannot positive-control the commit floor in a run. Add a simulate-commit switch or
  use the unit seam.
- P2-4. `line_of` reads `STATS.window_stops`, a process-global (`own_wire.rs:116`, `:588`); a unit test of the
  line is order-dependent unless the counter moves to `Counters.stops` (see P1-5).
- P2-5. Bar 4's "`most N ms` printed with `T`" is satisfied by "most 0 ms, T 0.0". Require `T` in [16,250] and
  `most > 0` (a run where T was never measured proves nothing about the window).
- P2-6. If the commit check calls `drain()` per MAY, each call pushes an `errors` string and loops every known
  block (`own_state.rs:983-987`); over a 3 min run that is an O(blocks) repeat and a growing Vec. Guard
  `if g.drained.is_none()`.
- P2-7. The witness at MAY/record runs in `card_gather`/`card_record` (`host.rs:9267`, `:9823`) on the title's
  submitting thread, so the contract-map row "the witness and the budget touch our memory and our threads only"
  (`WT-A1`) is false for the witness: it is a read-only query on the title's submit thread. Say so; the cost is
  real (see below).
- P2-8. `drained N (cause)` prints the FIRST cause (`get_or_insert`, `own_state.rs:981`); under Commit-then-
  LateLanding the line misattributes. Print per-cause counts, or the last cause beside the first.

---

## Cost (brief question 6)

- Witness per block per take: it lands in the SUBMISSION path, not the frame path. `take`/`record` are called
  from `card_gather`/`card_record` (`host.rs:9267`, `:9823`) on the title's submitting thread; the query is one
  batched `K32QueryWorkingSetEx` per take (the existing `look_resident` shows the shape, `own_count.rs:279-309`).
  At about 13 takes/frame and up to 32 blocks each, that is ~26 batched syscalls a frame on the title's thread,
  tens of microseconds - not free, and on the wrong thread to claim WT-A1. Worth naming; do not call it
  "microseconds, negligible" without saying whose thread.
- Budget at load: fine for the canary-only scope (2 MiB block + 4 slots), not in the frame path. Broken only
  by the gates sizing (P0-2).
- Fence stamp: free. `relay_land` already computes `landing = Instant::now()` at `host.rs:10363`; the design's
  "one Instant::now() per flight, GUESS negligible" is an over-estimate (it is one per batch already, and the
  per-flight version P1-6 asks for is one more per flight, still negligible).
- T update: one subtraction and one EWMA per ORIGIN increment in `frame::wait` (`frame.rs:418-421`), where the
  clock read already happens. Negligible.
- `effective_commit`/`critical_commit` at MAY: `sample_memory` caches for 32 ms (`residency.rs:558-576`), so a
  per-MAY check is an atomic read; cheap. The only cost is repeated `drain()` (P2-6).
- Line additions (`T`, `room`, per-stop record): every 5 s, not per frame; cheap.

---

## Existing tests that would pass if a claim were false (the brief's question 2 in one place)

- If T is never wired (P0-1): every `window_case` test and `a_ticket_that_lands_after_the_window_is_a_stop_line`
  pass on the fixed window. Only the new measured-period test catches it.
- If the window path still bypasses `counters.drains` (design hole 2): `a_ticket_that_lands_after_the_window_is_a_stop_line`
  passes (it asserts `is_drained()`, which `get_or_insert` sets). Only `the_line_shows_a_window_stop_and_the_counts_agree`
  catches it.
- If `list_cap` still drains with `Cause::Window`: `raising_the_list_cap_drains_the_level` passes (it only
  asserts `is_drained`). Only asserting `drain_cause() == Some(Cause::Cap)` catches it.
- If the free-RAM gate is only half-retired: `the_wanted_environment_meets_every_precondition` passes. Only
  design #1 (free 0.5, commit 22 -> None) catches it.
- If the witness is absent: bar 7 (0 refusals) passes. Only the `pages Q, resident R` bar plus the
  non-resident unit must-fail catches it.
- If the stop is still at the landing (not the fence): `a_ticket_that_lands_after_the_window_is_a_stop_line`
  passes (2 tokens). Only `a_late_read_back_after_an_on_time_fence_drains_not_stops` catches it, and only if
  `land` takes a fence stamp (P1-11).

---

## Tests to add or change (named)

Add: `the_window_uses_the_measured_period_not_the_default_38ms`; `at_T_80_an_80ms_flight_at_record_is_yes`;
`at_T_80_a_120ms_flight_at_record_is_no`; `a_late_landing_drain_does_not_count_as_a_window_breach`;
`a_forced_drain_once_shows_one_drain_and_its_cause`; `the_witness_queries_every_block_page_and_says_so`;
`the_line_puts_stop_lines_first_and_names_the_last_stop`; `two_flights_of_one_batch_are_aged_by_their_own_fence`;
`the_gates_level_gets_yes_with_no_title_blocks_in_the_budget`;
`a_commit_dip_refuses_the_next_plan_and_resumes_when_it_clears`;
`the_period_fallback_is_the_titles_interval_not_live`; `drain_in_is_reentrant_under_the_landing_lock`.

Change: `raising_the_list_cap_drains_the_level` (assert `Cause::Cap`); `a_stalled_frame_counter_does_not_extend_the_window`
(make T explicit); `the_window_stop_empties_in_place_and_strikes_the_block` -> `..._keeps_in_place...`;
`each_precondition_refuses_alone` (drop the ram case, add commit); `the_line_shows_a_window_stop_and_the_counts_agree`
(move to `Counters.stops`, assert non-window stops visible); `a_ticket_that_lands_after_the_window_is_a_stop_line`
(assert `Cause::Window`, the strike, the per-stop record).

Must-fail to add: `room_is_true_at_a_storing_level_with_no_slot`; `the_witness_absent_prints_zero`;
`the_witness_skipped_lets_a_not_resident_block_through_bad_variant` (design's own, now with a real non-resident
page); `the_window_stop_emptied_loses_the_store_bad_variant`.

---

## What I tried and could not break

- The fence stamp cost: the design calls it a new GUESS; it already exists (host.rs:10363) and is free.
- T's obtainability: frame.rs computes `origin_base().elapsed()` on every ORIGIN increment (frame.rs:418-421),
  so T is one delta and one EWMA there, off the submission path. (Only the wiring is missing, P0-1.)
- The commit floor's two clauses: `critical_commit()` (`residency.rs:752-755`) is exactly "allocation refused
  in the last 500 ms or commit < 1536 MiB", matching a2; and it is cached (32 ms), so a per-MAY check is cheap.
- The model's existing must-fails: `TokensOnly`, `NoCap`, `PutDuringYes`, `NoGate`, `ConsumedAtLanded` all make
  their tests fail for the stated reason (read in `own_state.rs:429-458` and `own_state/tests.rs`); the design's
  keep-list of must-fails is sound where T is not involved.
- WT-A1 at the model level: nothing in `may/record/landing/drain/strike` waits on a title thread; the design's
  "no title-thread wait" tests can fail for the right reason.
- The budget at load, for a canary-only scope: small and off the frame path.
- The line additions: every 5 s, cheap.