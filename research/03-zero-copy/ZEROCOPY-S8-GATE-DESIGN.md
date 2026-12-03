# ZEROCOPY-S8-GATE-DESIGN: the RAM precondition and the window stop, settled (design, 2026-12-02)

Design agent for MAX. Read-only: no build, no cargo, no game. Labels: KIT / MEASURED / CODE / DESIGN / GUESS.
Kit 10.0.26100.9661, own words; contracts `docs/contracts/{MEM,WT,GX,LD}.md` (rule ids below).
Code lines are `build-s5-fix` (branch `max/s5-fix` + `max/replan-fix`, head `ba5f0872e`); the code graph
(`graphify-code`, src-current) is 59+ lines behind the worktree there and has no `inplace_land/` nodes, so every
line below was re-read in the worktree.

## 0. The two settlements, in one paragraph each

**(a) RAM.** The canary must not gate on free physical RAM. The 2 GB floor protects four different things and
guards none of them well: our per-plan allocations, the block's pages staying resident from take to store, the
relay landing inside the window, and the title's own streaming. It is read every 5 s, it measures the symptom
(free physical) instead of the resource (commit + residency), and on this 32 GB rig it is unsatisfiable by
construction while the title streams (MEASURED 0.17-4.74 GB free, 216/311 lines refused). Replacement:
a **launch budget reserved before the first plan** (our store machinery is small and ours), a **commit floor
that drains** (not a launch gate), a **per-block residency witness** at the take (the real protection the floor
pretended to give), and free RAM **printed only**. Contract: MEM-A1 (a commit is backed at return),
MEM-A12 (fewer pages than asked is a legal refusal), MEM-A33/WT-A14 silence on host backing.

**(b) Window.** The 38 ms stop is not too tight for a cold frame; it is the wrong unit. At 76-85 ms frames
(MEASURED, G2) the old bound was half a frame, so a normal one-frame flight trips it; and the 326 ms outlier was
measured at LANDED, which includes the results read-back, not at the fence, which is when the store is actually
done (CODE: `Late::Run` is processed only after the flight's fence; `own_wire::land` = fenced + ran + landing in
one call). Rule: **the window is in frame tokens; the ms guard is a multiple of the measured origin-token
interval T**; the **stop** is a fence-age breach (a store outside "about one frame"), the **drain** is a
landing-age breach (our read-back late, the store on time) or an environment condition. The 326 ms case is
classified by what G3 prints: fence age vs landing age, token advance, commit and landing ms. Both instrument
holes (the window path bypasses the drain counter; `g.errors` is never printed in production) are closed and
tested.

---

## 1. Facts the design stands on

| # | Fact | Label | Source |
|---|---|---|---|
| F1 | G2: precondition `all met` in 95/311 lines; 216/311 `2 GB of RAM or less free`; free RAM 0.17-4.74 GB over the run; 579 MB at the first ticketed frame; 22609 MB left to commit | MEASURED | ZEROCOPY-RUNG-2.md; run 20261202-015327 memory line |
| F2 | G2: first tickets at 23:55:07, window stop at 23:55:11.573 (made 40, yes 35); age histogram 38/2/0/0+ tokens, `most 326 ms`; 9 record refusals by ms, 0 by tokens; frames 76-85 ms | MEASURED | ZEROCOPY-RUNG-2.md |
| F3 | The stop rule is `tokens >= 2 || ms > 38` at LANDED, take stamp to the landing call | CODE | `own_state.rs:1088-1102`; `Window { record 1/25, stop 2/38, quiet 500 }` at :243 |
| F4 | The record gate refuses when the oldest live flight is `>= 1` token or `> 25 ms` old | CODE | `own_state.rs:817-823` |
| F5 | The store is complete at the flight's fence; `Late::Run` is processed by the relay only after the wait for its fence ends; `own_wire::land` does fenced+ran+landing in one call inside the item loop, after `read_backs_flight` and `relay_card_back` | CODE | host.rs 10362-10530, 11140-11220; own_wire.rs 342-395 |
| F6 | The window numbers were a GUESS: W4A-3 said NO at 2 tokens / stop at 3+; S3 took the refute's 1 token or ~25 ms at record and chose 2 tokens / 38 ms at stop, one constant each, "the user's 'up to about one frame' decides" | CODE/DESIGN | ZEROCOPY-W4A-S3.md P1-C; ZEROCOPY-W4A-3.md A3.3 |
| F7 | `available_physical_ram()` reads `ullAvailPhys` only; `residency::memory_status()` already carries `ullAvailPageFile`; `effective_commit` and `critical_commit()` (< 1536 MiB or a failed allocation) exist | CODE | host.rs:138; residency.rs:16, 538-548, 750-753 |
| F8 | The canary (S8) stores into **our own 2 MiB block**, made with our host call, opened like a part, at no title address | DESIGN | ZEROCOPY-W4A-3.md :66 |
| F9 | S9 stores into 1 then 8 title blocks; those pages are the title's, can be trimmed, and are the case the residency witness exists for | DESIGN | W4A-3 :10, :169 |
| F10 | A queued pass cannot be cancelled (A4); the window cannot prevent a store after send, only refuse before it and detect after it | CODE/DESIGN | W4A-3 A4; S3 P1-C |
| F11 | The window path sets `drained`/`stopped` directly and does **not** increment `counters.drains`; `g.errors` (incl. "window broken") is read only by tests, never logged | CODE | own_state.rs:1097-1102; own_wire.rs:588 |
| F12 | The kit is silent on host RAM (no console counterpart); nothing in MEM/WT/GX/LD requires free physical memory. MEM-A12 makes "fewer pages than asked" a legal outcome the layer must handle | KIT | contracts; MEM-A12 |

---

## 2. Settlement (a): the RAM precondition

### 2.1 What the 2 GB floor is actually protecting

Read against the code, the floor stands for four duties, and it serves none of them at the moment they matter:

| duty | what can go wrong without it | is a global free-physical reading the guard? |
|---|---|---|
| **D1. Our allocations** — the plan's list, arena, marker, results (the budget `Check::room` must one day ask; hard-coded `true` at S5, `own_wire.rs:304`) | an allocation fails between YES and the store: the pass stores nowhere or the value is told without bytes (the P0-1 class) | No. The reading is taken every 5 s at the line, not at the allocation; and free physical is not what an allocation consumes. Commit is. |
| **D2. The block's pages stay resident take→store** | Windows trims/evicts a page of the block (the canary block is ours and fresh; at S9 the panels are the title's, which stream); a shader store into a non-resident page is untested here (C1 ran on resident memory) | No. A block can be evicted while global free RAM is 3 GB (the eviction is per-page LRU), and a 5 s sample cannot speak for a 30 ms store. |
| **D3. The relay lands inside the window** | memory pressure hitches the PC; the flight lands after "about one frame" | No. That is the window rule's job, at the fence, per ticket (section 3). |
| **D4. We do not take RAM the title needs** | our footprint pushes the title into more streaming | Partly — but our footprint is small and bounded (2 MiB canary block + a few plan buffers), and it is reserved once (D1), so a global floor is a sledgehammer. |

MEASURED (F1) says the rig cannot hold the floor at all, so as written the floor does not protect D1-D4; it
prevents the run. The floor is therefore a **rig assumption recorded as a design bar** (W4A-3 :122, :173), not a
console rule (F12). It must be replaced by guards that sit on the duties themselves.

### 2.2 The replacement

**(a1) A launch budget, reserved before the first plan.** At the level's start (before the title's heap grows),
allocate and commit the store machinery for the chosen scope and hold it for the run:
`slots = 4 live per block x blocks in scope`; per slot an arena, a marker word and a results read-back; plus the
canary block (2 MiB) at S8. One line if the reservation fails; the level then refuses (as it does for the table
row). The reservation is the "reservation made at load" the brief asks for, and it is satisfiable because it is
ours, small, and made before the title eats the RAM. `Check::room` becomes "a reserved slot is free", not a
global reading. A plan with no slot is NO(`Why::NoRoom`); nothing is allocated on the store path.

**(a2) The commit floor drains, it does not gate.** While `effective_commit < 1536 MiB` (the layer's existing
`critical_commit` floor, F7) or an allocation failed in the last 500 ms (`residency::upload_refused`), the level
**drains** (`Cause::Commit`): no new MAY/YES, open tickets land as they are, counted and printed. This is a
run-validity condition, not a stop. The live value is printed in the gates line (new field
`room: free MB / commit MB`), so a run that drains for memory says so where the precondition is read.

**(a3) A per-block residency witness at the take.** Before a block may get MAY (and again at record), read the
working-set state of the block's declared pages (`QueryWorkingSetEx` on the part's own view addresses; one query
per 64 KiB page, microseconds). Any page not resident -> NO with a new reason `not resident`, counted. At S8 this
is trivially satisfiable (the canary block is ours, just written, F8) and acts as the control that the witness
works; at S9 it is the guard D2 actually needs. If the build of S8 does not include the witness, S8's claim is
explicitly "resident pages only" and the line prints the non-resident refusal count (must be 0 at S8).

**(a4) Free physical RAM is printed, never a gate.** The memory line already prints it every second; the gates
line gets the `room:` field above. The W4A-3 stop line `free RAM < 1.5 GB` becomes `commit < 1536 MiB -> drain`
(the same number, the right quantity), and `VICTORY_SIMULATE_RAM_MB` keeps working for tests.

### 2.3 The precondition as the code should print it

Order kept from `supported::precondition`; only the last two rows change:

| # | condition | kind | on failure |
|---|---|---|---|
| 1-13 | late, relay, relay_exact, relay_copy, late_most <= 32, settle room 0, lazy off, WC_NO_BACK unset, UNIFIED_BACK 0, flight capture 0, replan ask+take, no detached part, period >= 3 | launch shape (as today) | refuse the level, one line (as today) |
| 14 | the table row (C1) | launch | refuse (as today) |
| 15 | **the launch budget was reserved** (a1) | launch, once | refuse, one line: `the budget for N plans could not be reserved` |
| 16 | **~~free RAM > 2 GB~~** | retired | - |
| 17 | commit floor (a2) and residency (a3) are **live**, not launch | live | drain / NO, counted, in the line |

The precondition stops flapping: rows 1-15 are facts of the launch, so `all met` stays `all met` while the title
submits. The live quantities live in `room:` and the refusal reasons.

### 2.4 Contract map, settlement (a)

| Rule | What the design does | Standing | Test |
|---|---|---|---|
| MEM-A1 (a 64 KiB / 2 MiB commit is fully backed at the return) | the launch budget is committed and held; it is the memory the store machinery uses | kept | `the_launch_budget_is_committed_and_held_for_the_run` |
| MEM-A12 (fewer pages than asked is legal; failure allocates none) | an allocation failure on the store path is a refusal (`NoRoom`), never a store and never a told value; no allocation happens on the store path at all after the budget | kept (stricter) | `a_failed_allocation_is_a_no_and_the_eager_flow_still_lands`; must-fail `..._stores_with_a_missing_arena_bad_variant` |
| MEM-A33 / WT-A14 (the documentation is silent on backing a title can observe; host RAM has no console counterpart) | a free-RAM launch bar is a host guess, not a guarantee; the witness reads only our own view state | SILENT, host choice, said | - |
| LD-A2 (the value is told only after its bytes are in T) | a refused plan lands eagerly before its value is told; no path tells over a missing landing | kept | S5 P0-1 tests + the allocation-failure test above |
| WT-A1 (no title store waits or faults) | the witness and the budget touch our memory and our threads only; no title-thread wait | kept | `the_witness_and_the_budget_never_wait_on_a_title_thread` |
| GX-A20 (SILENT: our own caps) | the slot cap (a1) is ours, counted, never title-visible | ours, counted | `the_fifth_live_plan_is_no_room` |

### 2.5 Must-fail controls, settlement (a)

1. `a_commit_floor_met_while_free_ram_is_low_allows_the_level` — free physical 0.5 GB, commit 22 GB -> `None`.
   Must fail against the current gate (`Flaw::FreeRamGate`); this is the exact G2 line.
2. `the_launch_budget_is_reserved_before_the_first_plan` — the reservation is taken once and every YES comes
   from a reserved slot; must-fail `a_budget_taken_at_the_first_plan_allocates_on_the_store_path_bad_variant`.
3. `a_not_resident_block_is_never_yes` — the witness reports a non-resident page -> NO(not resident), counted;
   must-fail `the_witness_skipped_lets_a_not_resident_block_through_bad_variant`.
4. `a_failed_allocation_is_a_no_and_the_eager_flow_still_lands` — LD-A2 kept; must-fail the null-arena store /
   tell-without-landing shape.
5. `commit_below_the_floor_drains_and_never_stops_a_store_inside_its_window` — drain, no stop line.
6. `the_line_shows_free_and_commit_while_the_precondition_stays_all_met` — the G2 flap cannot recur (line text
   and counter test).

---

## 3. Settlement (b): the window rule, drain vs stop

### 3.1 What the window measures, and where

The signed rule (W4A-3 §1): a byte both the title's CPU and a shader change may end as the shader's **for up to
about one frame** after the take. What must be bounded is therefore take -> **store**, and the store is done by
the pass inside the flight, i.e. **at or before the flight's fence** (F5). The current check measures take ->
LANDED, which includes the results read-back (`relay_card_back`), the item loop and `read_backs_flight`; a late
read-back is counted as a late store. That is why the 326 ms number cannot be read as a defect without G3's
split.

**Design:** stamp the ticket when the relay knows the flight's fence is reached. The cheapest honest point is
`relay_land` entry (it is after the fence wait, F5; it over-estimates by at most the batch's spread, i.e. it errs
toward stopping, never toward storing late). `own_wire::land(t, fenced_at)` uses that stamp for the **stop** and
`now` for the **drain diagnostics**. If the relay cannot pass the stamp in this stage, the ms stop is a drain
until it can (the token bound still stops).

### 3.2 Is 326 ms a real defect or a cold frame?

It is neither, as measured: it is an **unattributed landing age**. The three cases, and what each becomes:

| case | evidence at the stop | class | action |
|---|---|---|---|
| A. Store late (fence age out of window) while the frame counter advanced normally and our landing was fast | tokens >= stop_tokens; `T` normal; landing ms small; commit above the floor | **ours / defect** | stop line + ERROR: a store outside the signed window; block struck; S8 evidence VOID |
| B. Store late because the title/PC stalled (the counter stood still; commit low; the freeze shape) | 0 token advance over the span; commit < floor or the memory line at that second; landing ms may be small | **environment** | drain (`Cause::LateStore`), ERROR as a warning, the run's S8 evidence VOID for that shape, no defect claim |
| C. Store on time, read-back late (fence age inside, landing age out) | fence age within; landing age out; the landing phase accounts for the excess | **ours, bookkeeping** | drain (`Cause::LateLanding`), counted, no stop, the run stays valid |
| D. 60 ms landing at 80 ms frames (inside one frame, over the old 38 ms) | 0 tokens, fence age 60 ms | **inside the window** | store allowed; no stop, no drain |

G2's 326 ms falls in B or C by its fence age; G3 must print which. The fixed 38 ms would have called D a defect,
which is the bug the run note suspected ("is the window too tight for a cold/hitched frame"): it is too tight for
a *normal* frame at 76-85 ms, and it conflates C with A.

### 3.3 The rule

T = the measured origin-token interval: the EWMA (8 samples) of the time between successive `frame::current()`
increments, clamped to [16 ms, 250 ms]; if fewer than 4 samples, the title's own interval from `frame::live()`
(F6: the title's period is already read), else 38 ms. Printed in the line as `T 84.0 ms`.

| event | condition | outcome |
|---|---|---|
| MAY | level on, block eligible, the **quiet** rule (an origin wait in the last 500 ms), **room** from the budget, **resident**, cap, not drained | as today |
| RECORD (NO) | oldest live flight or the plan `>= 1` token old **or** `> 1.5 x T` | NO(`window`), counted by tokens / by ms |
| STOP at the fence | a YES ticket with `fence age >= 2` tokens **or** `> 2.5 x T` | `window_stop`: in_place emptied (a store that has not run yet is not allowed; a store already run is detected and the block struck), `Cause::Window`, ERROR, stop flag; class A or B by the evidence in §3.2 |
| DRAIN at the landing | fence age inside, landing age `> 2.5 x T` | `Cause::LateLanding`, no stop, the run continues |
| DRAIN (live) | commit < 1536 MiB / allocation just failed / list cap / period < 3 / quiet | no new MAY, counted with the cause |

Numbers: record 1 token (kept from S3) or 1.5T; stop 2 tokens (kept) or 2.5T. At T = 80 ms that is record
120 ms and stop 200 ms (today 25 / 38); at T = 16 ms it is 24 / 40 ms (today's shape). The constants are in
frames; the ms form is the guard against a frozen counter (W4A-3 / S3's `TokensOnly` must-fail stays).

### 3.4 Drain vs stop: the definitions, the causes, the counters

- **Drain** = a deliberate, safe degradation: no new MAY/YES; open tickets land as they are (a YES may still
  store only if its fence age is inside the window); every block eager once its tickets close; counted and
  printed with its cause; the run continues and can still yield count evidence. Not an error of ours.
- **Stop** = a YES store whose **fence age** broke the signed window (A) or a fatal invariant of ours (STALE,
  witness, A2, dropped-at-sent, error 87). `stop_line`: drain + strike the block + ERROR + stop flag; MAX writes
  STOP-RUN; the run's S8/S9 evidence is VOID, and the cause is printed.
- **Causes** (new, in `Cause`): `Commit`, `NotResident`, `LateLanding` (drains); `Window` stays the stop cause.
- **Counters**: `stop_line()` and the window path increment the same `counters.stops`; every `drain()` increments
  `counters.drains`; the line prints `drained N (cause)`, `stop lines N (cause)`, and the **last error text**.
  The two G2 instrument holes are thereby closed: the window path goes through one function, and the production
  line (not only `errors()`) carries the text. Must-fail: `the_line_shows_a_window_stop_and_the_counts_agree`
  fails against the G2 code (stop lines 1, drained 0, no text).
- The stop is **detection after the store** (A4, F10) and is said so in the line: `store already run`.

### 3.5 Contract map, settlement (b)

| Rule | What the design does | Standing | Test |
|---|---|---|---|
| LD-A15 (SILENT: a byte both write; our reading) | the signed same-byte race is bounded by the fence-age rule in frames; over the bound is never a legal store | kept (the user's 16:54 sign-off) | `a_store_at_two_tokens_is_a_stop`, `a_store_at_one_token_and_one_frame_is_not` |
| LD-A2, GX-A12 (told after landing; a null wait ends only at the value) | a drain/stop never tells early; the eager flow lands before the value; the ticket still closes after the telling; no ceiling at a storing level | kept | S5 P1-2 tests; `a_stop_after_a_store_still_lands_and_tells_after` |
| LD-A1, LD-A14, LD-A16 (only the card's changed bytes) | unchanged | kept | S5 tests |
| WT-A1 (no title store waits or faults) | drain/stop/window touch our threads and our decisions only; never a title-thread wait | kept | `a_drain_and_a_stop_never_wait_on_a_title_thread` |
| CP-A25 / WT-A19 (a write before a submit is in the journal) | take inside the submit (unchanged); the record gate is before the send | kept | S4 tests |
| GX-A17 / CP-A2 (a wait met by a later CPU store; the read moment is silent) | the window stands in for the silence; a counter-standing span is a drain, never a silent extension | kept (SILENT, counted) | `a_stalled_counter_never_extends_the_window` (exists as a must-fail) |
| GX-A20 (SILENT: our caps and window) | ours; counted; never title-visible | ours | `the_fifth_live_plan_is_no_room`, window tests |
| GX-A31a / MEM-A31 (SILENT: raw memory reuse while the GPU works) | the window's frame unit is the reuse licence we accept; a later token = reuse = drain | SILENT, ours | - |
| MEM-A1 / MEM-A12 | see (a) | kept | see (a) |

### 3.6 Must-fail controls, settlement (b)

1. `a_store_at_two_tokens_is_a_stop` (exists as `a_ticket_that_lands_after_the_window_is_a_stop_line`): keep;
   it must now assert `Cause::Window`, the strike, no in-place list, and the line text.
2. `a_store_at_four_frame_periods_with_a_frozen_counter_is_a_stop` — the G2 326 ms class at T = 80 (fence age
   4T, 0 tokens): must fail against a tokens-only stop (`TokensOnly` at the landing).
3. `a_store_at_one_token_and_two_frame_periods_is_inside` — 0/1 token within 2.5T: no stop; must fail against
   the fixed 38 ms rule (`FixedMs`), which is the D case.
4. `a_late_read_back_after_an_on_time_fence_drains_not_stops` — fence age inside, landing age out: drain
   `LateLanding`, no stop line; must fail against the landed-age stop (`LandedAge`).
5. `the_window_stop_empties_in_place_and_strikes_the_block` — at a storing seam no store runs under a stop; must
   fail against `StoreOnStop`.
6. `the_line_shows_a_window_stop_and_the_counts_agree` — closes the G2 instrument holes; must fail against the
   current direct `drained.get_or_insert` path (drained 0, no text).
7. `the_record_gate_uses_the_measured_period` — 100 ms at T=80 passes (1.25T < 1.5T), 30 ms at T=16 fails; must
   fail against the fixed 25 ms gate.
8. `a_drain_and_a_stop_never_wait_on_a_title_thread` (WT-A1).
9. `a_stop_after_a_store_still_lands_and_tells_after` (LD-A2).
10. The existing must-fails stay: `a_stalled_frame_counter_does_not_extend_the_window`,
    `a_window_in_tokens_only_lets_a_stalled_counter_through_bad_variant`,
    `no_ticket_while_the_frame_counter_stands`, `raising_the_list_cap_drains_the_level`,
    `a_period_below_three_refuses_the_level`.

---

## 4. What a corrected run G3 must show

Same rig and shape as G2 (`gates`, nothing stored; 32 lists, shop, 3 x 60 s, recorder, GAME-LOCK), on the
corrected exe (settlements a+b built behind the same launch switch; `gates` unchanged in behaviour except the
precondition, the window bounds, the witness/drain counters and the line). Bars, pre-registered:

| # | Line / counter | Bar |
|---|---|---|
| 1 | `canary precondition:` | `all met` on every 5 s line where `made` rose; the words `2 GB` and `RAM` never appear as a refusal. (This is the G2 blocker 1.) |
| 2 | `made` while `all met` | a line with `made > 0` and `all met`, and `yes > 0`; the first YES within the first 10 s of ticketing. (G2's early window had made = 0.) |
| 3 | `stop lines` | 0 from `Cause::Window`; any other stop line is a defect and voids S8. |
| 4 | window | `age tokens` 2 and 3+ both 0; `window refusals ... by tokens` and `... by ms` printed; `most N ms` printed with `T`; no fence-age breach. |
| 5 | drain | if any, the cause is named and is one of `Commit`, `LateLanding`, `Window` (record), `Cap`, `Stalled`; `drained N` equals the sum of `drain()` calls; the last error text is in the line. |
| 6 | `room:` | free MB and commit MB printed; commit >= 1536 MiB on every ticketed line (or the drain cause says Commit and the run is VOID for S8 under pressure). |
| 7 | residency | `not resident` refusals 0 at `gates` (ours are resident); the witness runs and is counted (the positive control). |
| 8 | the old clean bars | hook waits 0 over >= 100k calls, ceiling 0, mapping-held 0, neither 0, outside 0, kernel would-wait 0, G2 unknown 0, open back to 0, dropped 0, drained-cause consistency. |
| 9 | the stall | if a take->landed > 2.5T occurs, the line says which of A/B/C it was: fence age, landing age, token advance, commit. A case A voids S8 (a real late store); B/C do not void the count run. |

**VOID for S8:** a fence-age stop (case A); `all met` never overlapping `made > 0`; the witness absent (counted
zero without a positive control). **Not VOID:** a memory drain (B) or a late landing (C), which are measured and
printed. **Pre-registered stop lines:** a case A, a non-window stop line, a ceiling hit, a mapping-held wait, an
`inplace ERROR` of the store path, a residency refusal above 0 at S8, a dropped ticket, `outside` > 0, `neither`
> 0. The line to read, in this order: `canary precondition`, `made/yes`, `stop lines`, `age`, `T`, `room`.

**What G3 cannot show:** a real store (it is `gates`); the card's byte-exactness (C1 + S8 canary); the window
under a storing pass's added cost (the store pass changes the frame time; T is re-measured at S8); the title's
pages under trim (S9's witness). S8 still needs: the settlement built and reviewed (the review gate: no run that
holds memory before an independent review of the diff), the S6 wiring, the user's WT-A1 answer for title-thread
waits at a storing level, and the canary floor (W4A-3 §A5).

---

## 5. Sources, and what was not checked

- **graphify-notes**: queried (canary precondition / window / drain); it returned WORKBOARD and scout nodes,
  not the design rows — the rows were read directly in ZEROCOPY-W4A-3.md, ZEROCOPY-W4A-S3.md, ZEROCOPY-RUNG-2.md,
  ZEROCOPY-S5-FIX.md, ZEROCOPY-W4A-S4.md. **graphify-code**: queried (Window/landing/drain); the snapshot is
  `src-current`, has no `inplace_land/` nodes, and was 59+ lines behind; every line quoted was re-read in
  `build-s5-fix`. **graphify-kit / Exa**: not used — no console question and no web question; the one host
  question (Windows paging of a mapped section under a GPU store) has no source in either and is left as the
  witness's job (said, not guessed).
- Not checked: a real card store under memory pressure; whether Windows pages a mapped section page while a GPU
  PTE shows it (the witness reduces it, C1/S8 decide); the relay's per-flight fence stamp's exact cost (one
  `Instant::now()` per flight, GUESS negligible); run G3's actual T.

## 6. Refute record

(two independent refuters; verdicts and the answers to every P0/P1 follow in the next revision of this file)