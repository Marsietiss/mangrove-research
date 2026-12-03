# REFUTE-S8-A: independent refute of ZEROCOPY-S8-GATE-DESIGN

Lens: CONTRACT AND DATA LOSS. Read-only: no build, no cargo, no game.
W = the project work folder. Code read in `W/build-s5-fix/crates/victory-gpu/src`,
branch `max/s5-fix` + `max/replan-fix`, head `ba5f0872e` (the design's own head).
Docs read: `ZEROCOPY-S8-GATE-DESIGN.md` (the design), `docs/contracts/{MEM,WT,GX,LD}.md`,
`ZEROCOPY-RUNG-2.md`, `ZEROCOPY-W4A-3.md` sections 0-4, `ZEROCOPY-W4A-S3.md`.
Rules are cited by the contract ids; code by file:line in the worktree, re-read there
(the graph has no `inplace_land/` nodes, as the design says).

No P0. The count-only build (level `gates`, level `canary`, nothing stored in title
memory) has no path in this design that loses a title byte. Every P1 below is either a
design claim the code does not support, a contradiction inside the design that would
produce a wrong G3 verdict, or a rule that carries a data-loss risk into S9 (the first
level that stores into title blocks). The verdict is BUILD WITH CHANGES, not DO NOT
BUILD, because (a) the RAM settlement is the right shape and the G2 blocker is real,
and (b) the window unit (a fence age in frame tokens, not a fixed 38 ms) is right; what
must change is the stamp point, the case A/B decision, the stop side effects, and the
witness claim.

VERDICT: BUILD WITH CHANGES

---

## P1 findings

### P1-1. The relay-entry stamp is not a fence stamp; it can invent a case A defect

Concrete sequence (state -> event -> bad outcome):

1. Take at t0 (frame F), ticket YES at record, list sent. The check list (compare,
   count, store pass) is executed and then the queue signals the flight's fence
   (`host.rs:10990-10999`: `ExecuteCommandLists(check)` then `Signal(fence)`), so the
   shader store is at or just before the fence, say t0+12 ms at a normal 80 ms frame.
2. The relay thread is still landing the previous batch (`relay_land`'s
   `relay_card_back` fetch plus `hand_back.merge`, `host.rs:10405-10422`) and is
   descheduled under the same memory pressure G2 had (0.5-0.6 GB free). It enters
   `relay_land` at t0+260 ms.
3. The design's stamp is `relay_land` entry (`host.rs:10363`, the local `landing`
   Instant): fence age 260 ms at T = 80 ms = 3.25 T > 2.5 T -> `window_stop`,
   `stopped = true`, ERROR, and section 3.2 calls it case A: "a store outside the
   signed window; block struck; S8 evidence VOID". The store was 12 ms after the take.

The design text contradicted: 3.1 "The cheapest honest point is `relay_land` entry
(it is after the fence wait, F5; it over-estimates by at most the batch's spread, i.e.
it errs toward stopping, never toward storing late)." The estimate is not bounded by
"the batch's spread": `relay_worker` observes completion with `GetCompletedValue` and
drains only the leading flights whose fences are complete (`host.rs:4060-4062`,
`7069-7079`); entry is late by the relay's own backlog, which the memory pressure makes
unbounded. 3.2 case A then turns that backlog into "ours / defect". A stop is not a
benign err: it sets `stopped`, kills all later tickets for the run (own_state.rs:722,
834) and, under the pre-registered bars, VOIDs G3.

Smallest fix: stamp when the relay observes the fence, not when it starts landing:
in `relay_worker`, take an `Instant` right after the `SetEventOnCompletion` wake (or
right after a `landable > 0` sample) and carry it with the batch/flight; pass that to
`land`. Print the relay lag (entry - stamp) in the line; if the lag alone accounts for
the excess, classify the breach as the environment (B/C), never A.

### P1-2. "in_place emptied" at a stop contradicts the store-at-the-fence fact and breaks the H move

Concrete sequence (S9, the first storing level):

1. A YES ticket's store pass runs in the check list, before the fence; T holds the
   shader's bytes.
2. At landing the fence age breaches; the design's stop is "in_place emptied".
3. The `Landing` the model returns puts YES blocks only in `in_place`
   (`own_state.rs:1088-1090`); the S6 landing step uses `in_place` to leave them out
   of the eager flow and to move H by the arena's mask (W4A-3 section 3, landing step
   (3), and E15 "H moves by the mask only"). Emptying `in_place` after that point
   leaves the block in neither list: H does not move and the eager flow does not land
   it. H is now behind T with no actor to repair it; the model invariant I2 ("at
   CONSUMED H = T but for bytes the title wrote after", W4A-3 section 3) is broken,
   and the next refresh of X can send stale H bytes to the card side.
4. If instead the implementer moves the block to `eager` (the charitable reading), the
   eager flow would land C for a block whose C was deliberately not fetched for an
   in-place piece (W4A-3 landing step (4): in-place pieces are left out of the flags
   gathered at 9475-9560). That is a put of a copy nobody fetched.

The design text contradicted: 3.3 "a YES ticket with `fence age >= 2` tokens or
`> 2.5 x T` | `window_stop`: in_place emptied (a store that has not run yet is not
allowed; a store already run is detected and the block struck)" and 3.6 must-fail 5
"`the_window_stop_empties_in_place_and_strikes_the_block` - at a storing seam no store
runs under a stop; must fail against `StoreOnStop`." Compare 3.4: "The stop is
detection after the store (A4, F10) and is said so in the line: `store already run`."
The design cannot both say the store is done at the fence (F5, 3.1) and that a fence
check prevents it. A queued pass cannot be cancelled (A4, F10).

Smallest fix: delete "in_place emptied" and must-fail 5. A stop is detection only; H
moves by the stored mask exactly as E15 says. If any store prevention is wanted it
must be at record (a NO before the send), never at the landing.

### P1-3. Case B (environment) is still a window stop that stops the run; the bars contradict each other

Concrete sequence (the G2 shape, re-run as G3):

1. One YES ticket lands at 326 ms with 0 token advance (RUNG-2: age tokens 38/2/0/0,
   most 326 ms; the 326 ms ticket is a 0-token ticket). At T = 80, 2.5 T = 200 ms, so
   the new ms bound still fires.
2. 3.3's STOP row fires for any fence-age breach (`>= 2` tokens or `> 2.5 T`), sets
   `drained.get_or_insert(Cause::Window)` and `stopped = true` (own_state.rs:1098-1103).
3. 3.2 classifies it as case B: "drain (`Cause::LateStore`), ERROR as a warning, the
   run's S8 evidence VOID for that shape, no defect claim". But `stopped` is already
   set and `drained` is a one-way latch (`drained: Option<Cause>`, own_state.rs:350;
   never cleared), so every later MAY/record is `No(Drained)` (own_state.rs:722, 834).
   The ticket machinery dies for the rest of the run, which is exactly what happened
   in G2 (yes stuck at 35 for 4.5 minutes).

The design text contradicted: 4 bar 3 "`stop lines` | 0 from `Cause::Window`; any
other stop line is a defect and voids S8" and 4 bar 9 "A case A voids S8 (a real late
store); B/C do not void the count run", against 3.6 must-fail 2 "`a_store_at_four_frame_
periods_with_a_frozen_counter_is_a_stop` - the G2 326 ms class at T = 80 (fence age 4T,
0 tokens): must fail against a tokens-only stop". If test 2 demands a stop for the G2
shape, and a stop is `stopped` (3.3), then case B does void and stop the run; bar 9 is
false. 3.5's GX-A17 row also says "a counter-standing span is a drain, never a silent
extension", which the stop table contradicts.

Smallest fix: make the stop check return three outcomes, not one flag. A breach with
0 token advance and (commit below the floor, or a memory line at that second showing
pressure) is `drain(Cause::LateStore)`: no `stopped`, no window stop line, counted as a
drain. Only the token/majority-frames breach or a non-environment one is case A and
sets `stopped`. Restate bars 3 and 9 accordingly.

### P1-4. The allowed window (2 tokens / 2.5 T) is 2 to 2.5 frames, beyond the signed "about one frame"

Concrete sequence:

1. Take at t0, YES at record (record allows only < 1 token / <= 1.5 T old,
   own_state.rs:817-823). The flight runs and stores at t0 + 1.9 frames (152 ms at
   T = 80). The title writes the same byte at t0 + 1.5 frames.
2. No stop fires: 1 token and 152 ms < 200 ms. 3.6 test 3 explicitly calls this
   "inside": "`a_store_at_one_token_and_two_frame_periods_is_inside` - 0/1 token within
   2.5 T: no stop".
3. The shader's byte wins over a title byte written 1.5 frames after the take, which is
   outside the sign-off ("may win for up to about one frame after the take", W4A-3
   section 1; 3.5's LD-A15 row claims "over the bound is never a legal store").

The design text contradicted: 3.3 "Numbers: record 1 token (kept from S3) or 1.5T; stop
2 tokens (kept) or 2.5T. At T = 80 ms that is record 120 ms and stop 200 ms". 2 tokens
at T = 80 is 160 ms, and 2.5 T is 200 ms; both are more than one frame. The design's
own 3.1 says "What must be bounded is therefore take -> store" by "about one frame".

Smallest fix: stop at 1 token (or 1.5 T) so the enforced bound matches the sign-off;
or take the wider window back to the user for a fresh sign-off. A stop bound wider than
the signed window is not a bound at all.

### P1-5. The commit drain is a permanent latch fed by unrelated allocation failures

Concrete sequence:

1. At second 4 of the run an unrelated texture/buffer allocation returns
   E_OUTOFMEMORY; `residency::allocation_error` sets `RETRY_UPLOAD_AT` for 500 ms
   (residency.rs:502-509; the callers are `bufferheaps.rs:381`, `pool.rs:660`,
   `resource.rs:2978`, `host.rs:16059`).
2. The design's a2 drains on `residency::upload_refused` (residency.rs:543-545):
   `drain(Cause::Commit)`.
3. `drained` is never cleared (own_state.rs:350, 979-988); every later MAY/record is
   `No(Drained)` for the rest of the run. G3's bar 2 (made > 0 and all met, yes > 0)
   is met only once; the run yields no further count evidence.

The design text contradicted: 2.2(a2) "While `effective_commit < 1536 MiB` ... or an
allocation failed in the last 500 ms (`residency::upload_refused`), the level drains
(`Cause::Commit`)" (the word "while" promises a live condition that recovers) and 3.4
"Drain = ... counted and printed with its cause; the run continues and can still yield
count evidence" (the latch ends the evidence). Note also that the cited
`critical_commit()` already includes `upload_refused` (residency.rs:752-755), so the
two clauses are not independent.

Smallest fix: drive the drain from our own reservation/commit check at plan admission
and make it a per-plan refusal (`No(Commit)`), or clear `drained` when the condition
clears. Do not feed it from the renderer-wide `upload_refused`; if a global OOM is
used at all, it must be a stop (a run-validity statement), not a silent permanent
drain.

### P1-6. The residency witness is a point sample, not the guard D2 needs

Concrete sequence (S9):

1. MAY at take: all declared pages report resident; YES at record: resident again.
2. Between the record and the GPU's store (tens of milliseconds later; the whole point
   of the window is up to a frame) the memory manager trims a page of the block; the
   title is streaming and the rig has 0.5 GB free (PROJECT open problem 2: "spare
   buffers are trimmed and rebuilt").
3. The shader stores into a page that was resident when asked and is not resident when
   stored. The witness said "resident", so nothing refused. What the GPU store does to
   a trimmed page is exactly what section 5 lists as not checked.

The design text contradicted: 2.2(a3) "Before a block may get MAY (and again at record),
read the working-set state ... Any page not resident -> NO" and 2.1 D2 "at S9 it is the
guard D2 actually needs", against 2.1 D2's own argument "a 5 s sample cannot speak for a
30 ms store" (the same argument applies to a take-time sample) and section 5 "whether
Windows pages a mapped section page while a GPU PTE shows it ... left as the witness's
job". Also, the query reads the process working set through our CPU view, not the GPU
page tables; and 2.2(a3)'s "one query per 64 KiB page" is one query per 16 host pages:
the existing `look_resident` queries one address per 4 KiB page inside each 64 KiB block
(own_count.rs:291-305), i.e. 16 queries per block. Written as "one per 64 KiB", the
witness examines 1/16 of the block.

Smallest fix: call it a sample everywhere, not "the guard"; add a landing-time re-check
(after the fence, before H/notes/telling) and count "resident at take, not at landing";
and state the query granularity as one per host page (4 KiB), or say explicitly that
the block is sampled. If a real guard is wanted, pin the pages for the flight
(VirtualLock) and count the refusals; do not claim the sample is the guard.

### P1-7. Bar 7 demands 0 not-resident refusals at `gates`, where the blocks are the title's

Concrete sequence (G3, the design's own run):

1. G3 is `gates` ("gates unchanged in behaviour except ..."). At `gates` the tickets are
   made from the title's private-heap blocks (`own_wire::blocks_of` over `own::current()`,
   own_wire.rs:231-244); the canary block of F8 is the `canary` level only.
2. Under the run's own pressure (the G2 memory line: 579 MB free) the title's pages are
   the ones trimmed. The witness refuses some MAY with "not resident".
3. Bar 7 says "`not resident` refusals 0 at `gates` (ours are resident)". A nonzero
   count is then read as a failure, though it is the expected behaviour on the title's
   pages and no defect.

The design text contradicted: 4 bar 7 "`not resident` refusals 0 at `gates` (ours are
resident); the witness runs and is counted (the positive control)" against F8/F9 (the
2 MiB block is ours; the title blocks are S9's) and 2.2(a3) "at S8 this is trivially
satisfiable (the canary block is ours, just written, F8)". The positive control belongs
at `canary`, not `gates`. 2.2(a3)'s fallback is also impossible: "If the build of S8
does not include the witness ... the line prints the non-resident refusal count" - no
witness, no count.

Smallest fix: at `gates`, print the not-resident refusals as informational (counted,
explained); put the zero bar and the positive control at `canary` on the canary block
(resident, non-resident plant must be refused), and say which level each bar is for.

### P1-8. "A stop at the fence" cannot be before the store; a stop can also fire with no store

The first half is P1-2. The second half is here.

Concrete sequence (S8/G3):

1. A YES ticket has a block in scope but no changed dword (record does not require any
   change: own_state.rs:830-850 decides on holds/window/room/cpu_until only), or the
   run is `gates`, where the store step is a counted no-op (own_wire.rs:382-386).
2. The landing age breaches; the window stop fires and the run is VOID under 3.2 case A
   ("a store outside the signed window").
3. No byte was stored, so there was no same-byte race and no data at risk. The verdict
   calls a timing measurement a defect.

The design text contradicted: 3.2 case A "Store late (fence age out of window) ... stop
line + ERROR: a store outside the signed window; block struck; S8 evidence VOID", and
3.4 "Stop = a YES store whose fence age broke the signed window", against the fact that
gates has no store (the design's own section 4 "Nothing stored") and that a YES plan can
store zero dwords. The G2 window stop itself is this case (gates, no store).

Smallest fix: require a real stored count for a window stop (the arena's stored dwords
> 0, or at `gates` never). A late landing with no store is `LateLanding` (a drain), not
case A. This also fixes the pre-registered "VOID for S8: a fence-age stop (case A)" so
it cannot fire on a store that never happened.

---

## P2 findings

P2-1. Causes by name do not match the code's enum. 3.2 uses `Cause::LateStore`; 3.4
lists the new causes as `Commit`, `NotResident`, `LateLanding` and keeps `Window` as the
stop cause; bar 5 lists `Cap` and `Stalled` as drain causes. `Cause` (own_state.rs:159-
184) has none of `Commit`, `NotResident`, `LateLanding`, `LateStore`; `Cap` and `Stalled`
are `Why` variants (own_state.rs:126-128), not causes. Fix: name one enum and one
mapping.

P2-2. Must-fail 2 names an existing test variant that cannot fail: "must fail against a
tokens-only stop (`TokensOnly` at the landing)". `Flaw::TokensOnly` is read only in
`record` (own_state.rs:819-823); `landing`'s stop test (own_state.rs:1098) ignores the
flaw and always checks ms. The stated must-fail would pass against the "bad" code. Fix:
read the flaw in `landing` too, or add a landing-specific variant.

P2-3. 3.4 "`stop_line()` and the window path increment the same `counters.stops`" is not
in the code: `Counters` has no `stops` field (own_state.rs:304-326), `stop_line` bumps
nothing (own_state.rs:991-1000), and the line's "stop lines" is `STATS.window_stops`
(own_wire.rs:551, 588), which only the window path increments. `stop_line` calls for
Twin/Neither are invisible there (own_wire.rs:414-416). Fix: add the field and count
both paths; print it.

P2-4. T's fallback is not available. 3.3 "the title's own interval from `frame::live()`
(F6: the title's period is already read)" - `live()` is the mod menu's interval
(frame.rs:167-177), the title's `set_interval(length)` is only logged (frame.rs:136-
151), and `period()` is the pipeline depth (1-4), not a time (frame.rs:148-152). With
fewer than 4 samples and no menu, T falls to 38 ms. Fix: store the title's `length` at
`set_interval` and use it; or drop the claim.

P2-5. Contract-map rows cite the wrong owners. 2.4 "MEM-A1 ... the launch budget"
(MEM-A1 is a title-visible XMem commit being backed at return, MEM.md line 38), "MEM-A12
(fewer pages than asked ...)" (XMemAllocatePhysicalPages, MEM.md line 49), and "MEM-A33
/ WT-A14 (the documentation is silent on backing a title can observe ... the witness
reads only our own view state)" (WT-A14 is a mapping-change visibility silence, WT.md
line 32; the witness reads the title's pages through our view). Our host allocation and
the D3D12 plan objects are host guesses with no console counterpart. Fix: cite the host
guarantee (VirtualAlloc commit / CreateCommittedResource) and MEM-A33 alone; drop WT-A14.

P2-6. 2.3 "rows 1-15 are facts of the launch, so `all met` stays `all met`" is false for
three rows: `late_most` can be raised live by the mod menu (`set_late_most`,
host.rs:4247), `period` is asked at the title's first `set_interval` (supported.rs:210-
214), and `part_detached` latches true when a part opens detached mid-run
(parts.rs:117-127). A precondition line can still flip after ticketing starts. Fix:
move these to live fields (or latch them at the first ticketed second) and say so.

P2-7. 2.2(a1) "nothing is allocated on the store path" is not true of the record path
today. `plan_for` (`host.rs:9509`) calls `uav_buffer` (a committed D3D12 resource,
host.rs:17733), `make_prelude` allocates a command allocator and list (`host.rs:9510-
9526`), `make_capture_gear` (host.rs:9496) allocates too; list failures call `fail()`
(a process end), not `NO(NoRoom)`. The launch budget does not cover these unless the
pools are pre-filled. Fix: name each allocation and pre-fill its pool at load; make a
missing plan/prelude a `NO(NoRoom)`, not a `fail()`.

P2-8. 2.2(a1) "`Check::room` becomes 'a reserved slot is free', not a global reading" -
the current `room` is not a global reading: `record_in` starts it at `true` and ANDs the
per-range `compared` flag (own_wire.rs:304-312). The change is additive ("slot free AND
plan made AND list made"), not a replacement. Say so.

P2-9. 2.2(a1) "At the level's start (before the title's heap grows)" is not guaranteed:
`level()` resolves lazily at the first feed (own.rs:143-158), which can be seconds into
the run after the title has committed gigabytes. If the reservation must precede the
title's heap, it needs a process-start hook.

P2-10. `VICTORY_SIMULATE_RAM_MB` "keeps working for tests" (2.2 a4) changes meaning: it
simulates `ullAvailPhys` (residency.rs:16-22) and `effective_commit` only uses physical
above 6 GiB (residency.rs:547-556). With the free-RAM gate retired, a test that
simulated 2 GB to force a refusal no longer gets one. Say which tests move to the
commit field.

---

## What I tried and could not break

- "`Late::Run` is processed after the fence" (F5). Verified: `relay_worker` drains only
  the prefix of flights whose fence <= `GetCompletedValue` (`landable`, host.rs:4060-
  4062; relay_worker host.rs:7053-7097), and the non-relay `settle` waits on the last
  submitted fence before telling (host.rs:11126-11209). The check list (store pass) is
  executed before the queue `Signal` (host.rs:10990-10999). So the store is at or
  before the fence; the fence bounds it from above (assuming the layer's FIFO guess,
  GX-A6, which the code already rests on).
- The window path bypasses `counters.drains`, and `g.errors` is never logged: F11
  confirmed (own_state.rs:1098-1103; `errors()` is read only by tests, and `line_of`
  prints no error text, own_wire.rs:551-590).
- A drain does not let a NEW YES through: both `may` and `record` refuse once
  `drained`/`stopped` (own_state.rs:722, 834). A YES already recorded can still store
  on the card; that is A4/F10 and the design says so in 3.4 ("detection after the
  store"). Only 3.4's "a YES may still store only if its fence age is inside the
  window" is wrong (there is no mechanism); delete that clause.
- The ticket closes after the telling, after the landing: `close_landed` runs at the
  next `Late::Run` or at the end (host.rs:10452-10455, 10519; own_state.rs:1116-1128),
  and the null-event gate waits for `consumed >= newest` (own_state.rs:1143-1158).
- LD-A2 for a failed store at a storing level: a missing plan or a failed check list
  leaves the marker wrong, and `landing` fails the run before telling (own_state.rs:1074-
  1078). That is a process end, not a tell over missing bytes. (At `gates` the value is
  told with no store, but gates is the count level and no title bytes are claimed; this
  is P1-8's "no store" case, not LD-A2 at a storing level.)
- WT-A1 for the new paths: the budget (load), the commit check (read), the drain and
  the stop (state changes under our locks) do not wait on any other thread; the witness
  is a query, not a wait. The wording "touch our memory and our threads only" is wrong
  for the witness (it reads the title's page state on the title's submit thread), but
  no title store waits or faults. What the design must still bound is the witness's
  cost: it runs under the submission lock, once per page per block, and a 64 MiB part
  is 1024 blocks; "microseconds" per query is not yet a bound on the submit call.
- The 38 ms stop is too tight for a normal one-frame flight at 76-85 ms: correct, and
  the fence/token unit is the right fix. What is wrong is where the stamp is taken and
  how wide the stop is (P1-1, P1-4).
- That the design's own G3 would be VOIDed by the G2 326 ms again unless the split
  shows a small fence age: correct, and this is why P1-1's stamp point matters.