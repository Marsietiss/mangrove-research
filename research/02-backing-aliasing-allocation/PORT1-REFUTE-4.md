# PORT1-REFUTE-4: independent re-refute of PORT1-RECONCILED-DESIGN-4 (round 4)

Reviewer: review sub-agent, round 4. Not the author, not a prior refuter. Documents only: no code
written, no cargo, no game, no network writes, no worktree edits, no subagents. Baseline read-only
build-l5-pb14 at 8c2ad1e (git status porcelain empty this pass). Every decisive line below was read
in that worktree; graph line numbers were not trusted. C: 23.8 GB free, nothing built or pruned.
Labels: CODE (read at 8c2ad1e), SPEC, GUESS. Limits H_Lim / I_Lim / U_Lim; PB-13 the only H_Lim.
Nothing is declared impossible.

Standard applied (CONDUCTOR "Reachability and vacuous zero", plus the user's sharpening of
2026-12-03): every mechanism must execute on the real configuration claimed; every zero must
separate no events from no observation; and, binding on this ruling:

> A successful positive control establishes that the observer works when armed, not that it
> observes every possible write.

Framing carried, not re-litigated: four revisions deep because each round finds genuine defects
in the surrounding software machinery (route selection, reader placement, retire sites, observer
arming), not because the dual-view architecture failed. The hardware premise (view B protectable
while the GPU reads through view A) has survived every round and is not touched here.

## VERDICT: BUILD THE COUNT WITH CHANGES

Rev4 fixed the round-3 reachability defects for real: the road reader path executes in the
default configuration, and the route table is right. But it re-introduced the class once more, at
a new layer: OBSERVATION is judged once, at record time, per 4 KiB page, while the default
observer (the watch's guards) works per 64 KiB block and goes blind for a whole block at the
first write into it until the next refresh re-arms it. As written, the count can print would-fire
0 with held_pages_observed > 0 and a passing injection control while it watched almost nothing
during the hold window. The fix is small and uses lines that already exist (the opening fault
already passes the 7507 hook). With P0-1 fixed, the user's order stands: build the count and get
the measurements, with the BLIND SHARE as its first output.

## EXPLICIT RULINGS

R-a ROAD READER PATH: NON-VACUOUS (reachable) in the default count configuration. Proof by
code, section A2. Its population on the road is still U_Lim until the run shows reads_recorded > 0
with booked_spans > 0 (the gate rev4 already requires).

R-b POSITIVE CONTROL: NON-VACUOUS AS A TEST OF THE ARMED OBSERVER, once the identity-CAS probe
passes. It is NOT evidence of completeness and must never be read as such. As designed it is also
BIASED: it fires right after submit, the moment the block was just re-armed, which is the one
moment the observer is guaranteed to be watching (P0-1). After the P0-1 fix (random delay,
three-way outcome) it also becomes the direct estimator of the blind share.

R-c BLIND SHARE: measuring it MUST BE THE COUNT'S FIRST OUTPUT. The count may be BUILT now. No
would-fire conclusion is admissible before the blind share is measured on the same run. A zero
would-fire with a blind share above a threshold fixed IN THE RUN RECIPE BEFORE THE RUN is printed
UNANSWERABLE (the run stays valid as a blind-share measurement; it is not VOID). It can never be
read as safety. The formatter cannot print a would-fire figure without the blind share beside it.

R-d LOW_PRIVATE_WATCH ARM: run it FROM THE START, in the same first batch as COUNT-DEFAULT, not
as a fallback. It costs no new code (existing launch switch, default 0, CODE
xmem/lowprivate.rs:45,53), and it brackets the answer: S1 (guard faults) is a lower bound blind to
open blocks, S2 (write-watch bits) sees every write in an ask interval but cannot place it in time
(an upper bound). Neither alone admits. Both labelled with their substrate.

R-e SHARED HOLD TABLE: the claim holds for the MODULE and the SITES (record at the drain, resolve
at 12203/12274/12347, retire at 10625/11356/12405), which is the real gain the user endorsed. It
does NOT yet hold for the KEY: the count keys HOLDPAGES by title VA page, the B guard and A gate by
section page offset (rev4 sec 2.2). The key function, exactly where alias and false-sharing bugs
live, is the one piece the count would not exercise (P1-5). Smallest fix below.

## A. WHAT I VERIFIED (and could not break)

A1 Substrate (attack 1). CODE: VICTORY_LOW_PRIVATE_WATCH launch default "0", "views as before"
(xmem/lowprivate.rs:45, on() 48-55). View memory refuses GetWriteWatch; the watch guards it RO and
takes the first write by fault (watch.rs:9-16). The book is told at that fault BEFORE the handler
opens anything (watch.rs:7503-7509, ringbook::on() true in Check, ringbook.rs:75-77). The only
GetWriteWatch is kernel_written_in (watch.rs:718, call 734). E3 is correct.

A2 Road reader path (attack 2), treated guilty, acquitted. CODE:
- shadow.refresh (shadow.rs:6237-6240) calls defer_refresh UNCONDITIONALLY; defer_refresh
  (host.rs:13657-13669) pushes Step::Refresh once per (shadow, address, len) per list. Callers:
  root_view (draw.rs:1373-1382) for SRVs and 256-aligned CBVs, vertex and index bindings.
- run_deferred (host.rs:14153) walks every step; the `taken` skip (14174) is Copy/Fill only; the
  Refresh arm (14253-14263) has no in_place filter and no switch.
- submit calls run_deferred for every list at 12092-12093, after the ordinal is taken at 11939
  (STARTED.fetch_add + 1), before the publish branch (12199), the late branch (12273) and the sync
  loop (12345). No `return` between 12093 and 12243. The card_steps own list is prepended into
  runs (11864-11870), so it is drained too.
- refresh_ahead is default ON on 4+ logical CPUs (host.rs:14840-14843, 14628-14644), so most
  refreshes run BEFORE the drain records; refreshes behind a title-writing step run after it. This
  only matters for record-time classification, which P0-1 replaces.
- Not populated (correctly): misaligned CBVs take fill_scratch (draw.rs:1384), a copy into our
  upload memory, never a live read of the pool.
Ruling R-a above. Residual U_Lim: whether the ring's bytes are bound through a shadow that refresh
reaches on the road (the reads_recorded gate answers it).

A3 Route table (attack 5). CODE, all rows hold:
- late(): late_stage 3 when VICTORY_LATE_WAIT unset and relay() (host.rs:4086-4105); relay() =
  `map_or(!cfg!(test), ..) && !keeps()` (shadow.rs:2692-2699). queue.rs:160-165 sends late,
  166-171 sync. send_late evaluates split_send() per submission (10960) and calls
  submit(late=true, publish=apart) (10963).
- split_send (4545-4554) needs submit_split, relay_exact, relay_copy (VICTORY_RELAY_COPY default
  "0", 4200, 4218-4221), send::own, RELAY_FETCH_COPY==1 (a RUNTIME atomic), !upcheck, !flight,
  !tiles. Note: because RELAY_FETCH_COPY is runtime, the COUNT-SPLIT arm takes the late-unsplit
  path until the copy queue exists, so it must show BOTH resolved_late and resolved_publish; the
  road gate should expect that (P2-6).
- Late: `*submitted += 1` 12274, Execute 12286/12290, Signal 12292, fail() 12299-12300 (fail is
  `-> !`). Publish: 12203, Handoff 12220-12222, return 12243; sender Execute 11128/11132, Signal
  11134, fail() 11140-11141. Sync: 12347, Signal + SetEventOnCompletion 12356-12359, wait 12367,
  Err warn 12371, FINISHED.store 12405.
- Sync ordering: submit waits for published sends (`if !publish { wait_sent() }` 11773-11775) and
  settles every flight first (`if !late { settle(WHY_SYNC) }` 11834-11835), so a sync FINISHED
  store does not overtake an unsent published flight.
- execute_own_marked submits late=true, publish=false (11160).

A4 Defaults of the book (attack 9). CODE: VICTORY_RING_BOOK launch default "" (ringhook.rs:59-63);
asked() maps unset/""/"0" to None, "1"/"check" to Check, "live" to Live (87-97); install returns
before set_mode when None (309-314). Without it nothing is booked and every count is zero by
absence of observation. rev4's VOID on booked_spans == 0 catches the omission. See P2-3 for the
two gaps that remain (Live accepted, partial hook install).

A5 Carried gates (attack 10). Present in rev4 E14 and by reference in rev3 (RT flicker and
skinning before any ms delta, rev3 lines 171, 1386, 1412, 1451-1459; NET pre-filter, 1318-1324;
HT-GATE-INDEP; G-12 no waiver; PB-13 the only H_Lim; 174 MiB UNRESOLVED and GPU-COST only, D8;
exp4 copy-back hidden cost never credited; contributor 35->25 THEIRS). Nothing weakened.

A6 Identity CAS (attack 4), SPEC: a locked compare-exchange always performs a write cycle (the
destination is written back on a failed compare), so on a read-only page it raises a write access
violation and on a write-watched page it sets the dirty bit; an 8-byte aligned word cannot split a
cache line, and a concurrent title store is never clobbered. Not refuted. Still U_Lim until
contract_count_identity_cas_is_a_write passes ON THE BUILT BINARY (see P1-3 for the probe shape).

## B. FINDINGS

### P0-1 Observation is judged at record per 4 KiB; the observer is per 64 KiB block and goes blind at the first write (the class, again)

CODE: the watch's unit is 64 KiB (`PAGE = 64 << 10`, watch.rs:36; `BLOCK = PAGE`, 2172). A write
into a guarded block faults once, and open() gives write access back to the WHOLE block and all
its views (5372-5392; header 9-16, 17-21). Titlewrite store emulation, which could keep a block
guarded, is off unless asked (titlewrite.rs:16-20, 98-101). The block stays open until a later
refresh's guard() re-arms it (watch.rs:4455-4458, arm_run 4758-4768). Rev4 marks a held page
OBSERVED once, at record, by guarded_all (sec 2.3), and VOIDs only when held_pages_observed == 0.

Sequence (default views substrate, Check mode):
1. Submission N refreshes ring chunk C; the refresh re-arms C's blocks; the drain records page P
   (inside block K) as held and OBSERVED.
2. The title continues allocating downward in the same 128 KiB chunk (ringbook.rs:395-416): its
   first store anywhere in block K faults once and opens K. If that byte is not on a held page it
   counts nothing; if it is on P outside the read span it counts one false_share.
3. Before N finishes, the title writes P's read bytes. K is open: no fault, no S1 event, no S3
   event if the writer is not hooked.
4. The count line prints would_fire_unhooked = 0, held_pages_observed > 0, reads_recorded > 0.
   Every VOID condition of contract_count_zero_requires_observer_armed is false. Reassuring zero.
5. The injector arm still passes: it writes RIGHT AFTER submit, before step 2 can happen, i.e. at
   the one moment block K is certain to be armed. missed == 0.

This is exactly the dangerous case CONDUCTOR names: a broken observer producing the result one
wants to see. The positive control proves the armed observer works; it says nothing about the
hold window after the first write (R-b).

Smallest fix (all on lines that already run):
- EVENT-TIME observation. The opening fault already passes the 7507 hook before open(); record
  there, per block, `opened_at` (and per alias block when the view-guard opens all views). The
  re-arm sites (arm_run 4762-4763, protect_here via protect 4721-4730, and the 5216 / 5314 / 6196
  PROTECTED.set sites) clear it. Each held span then accrues OBSERVED page-time (its block armed)
  and BLIND page-time (its block open or never guarded).
- Report, first, on every count line: blind_share_time (held page-time with no standing guard /
  all held page-time), blind_at_record, blind_after_open, and the unguarded-from-start share
  (NOT_WATCHED and in-place shadows).
- would_fire is printed only beside blind_share_time; above the recipe threshold the line reads
  UNANSWERABLE (R-c).
- Injector: fire at a delay drawn uniformly over the hold window (not right after submit), into a
  held page regardless of its state, and classify each injection three ways at event time:
  DETECTED (block armed, fault seen), CLASSIFIED-BLIND (block open, no fault expected, counted as
  blind and NOT as missed), MISSED (block armed, no fault: the instrument is broken). PASS:
  missed == 0 and detected > 0. classified_blind / injected is a direct, unbiased estimate of the
  blind share; it must agree with blind_share_time within its interval, or the accounting is
  wrong.
- Must-fails: contract_count_blind_after_neighbour_open (record P observed; open its block by a
  write to an unheld page in the same 64 KiB; write P's read bytes: the count MUST report
  blind_after_open > 0 and MUST NOT report would_fire 0 as "no events": FAILS under rev4);
  contract_count_injection_three_way (an injection into an opened block is CLASSIFIED-BLIND, an
  injection into an armed block is DETECTED; FAILS if either is counted as missed or as clean).

### P1-1 The count cannot see our own writes into title memory (the A gate's whole workload)

CODE: our writes into the pool do not fault. Drain copies call copy_mapped into title memory
(host.rs:14195) and tell the journal (watch::wrote, 14197; 1760-1769); the landing thread writes
title memory (Late::Write, 10614-10616) and signals title fences in the SAME loop
(Late::Signal, 10618-10620); our writes open guards themselves (watch.rs:23-24). None reaches
note_guard_write (S1), and none is a hooked title writer (S3). In C-build every one of these is an
A write the page-granular gate may make WAIT, on the landing thread, ahead of title fence signals.
Rev4 R2 lists a_gate_waits only for C-build. The count therefore reports nothing about the cost it
exists to estimate for the A gate; its silence there would read as "cheap". Not a false safe for
title writes; a false cheap.
Smallest fix: S4, our writers: a HOLDPAGES lookup at copy_mapped's title writes, watch::wrote,
Late::Write and the relay merge, counting our_writes_seen (always armed: it is our code) and
a_gate_would_wait, split by thread (landing thread separately, since it also signals title
fences). Must-fail contract_count_s4_landing_write_on_held_page.

### P1-2 Synchronous Signal failure: rev4's "NOT released" contradicts its own retire site

CODE: on the Err arm (host.rs:12371) nothing waits, yet FINISHED.store(this_submission) at 12405
runs unconditionally after the loop. Rev4 sec 6.1 retires at 12405 by retire_upto(FINISHED), and
the count judges would-fire by finished_now() (ringbook.rs:228-234). So on that path the span is
retired (mechanism) and treated finished (count), while sec 3.1 says it stays Armed. The named
must-fail would catch it, but the text specifies both behaviours.
Smallest fix: on the Err arm, mark the ordinal signal_failed; retire_upto skips it; it retires only
when the fence's completed value passes a LATER signalled value. The count counts it
hold_signal_failed and does not judge its spans by FINISHED.

### P1-3 Injector safety and probe shape

(a) Locks. "On the submitting thread right after submit returns": submit returns the submission
MutexGuard (host.rs:11758, returned at 12243 / 12330) and the caller still holds it. The fault the
CAS raises runs the VEH, which takes BOOK (ringbook.rs:207-209, 545), then the guards' lock and can
wait (wait_opening 7546, settled 4778). Rev4 also has the injector pick P from HOLDPAGES; if BOOK
or HOLDPAGES were held across the CAS the VEH would self-deadlock on a non-reentrant mutex. Fix: the
injector runs on its own thread, holding NO lock of ours at the CAS (lock-rank assertion in the
test build), and copies the target out before releasing HOLDPAGES.
(b) Cost text. One injection opens and recopies a 64 KiB block and all its views, not "one page".
(c) Probe shape. contract_count_identity_cas_is_a_write must run through the real handler
(watch::install's on_write with the book in Check) on a MAPPED VIEW page made RO the way the watch
does, not on a private RO page, and on the release build's codegen.
(d) Sign-off. The injector stores into live title memory: CONDUCTOR step 6 applies (diff review,
then MAX reads) before the injected arm runs. It needs no extra user ruling beyond that: rev4 lists
it as SILENT (10), diagnostic arm only. The measured arm (INJECT=0) does not need it.
Admission: the count may be BUILT before the probe; no count RESULT is admitted until the probe
passes on the built binary.

### P1-4 Expiry: a GPU-side wait cycle is classified "genuine hang" and owned by nobody

Rev4 sec 5.2: no progress means GENUINE HANG, "the existing device-loss path (fail(),
host.rs:1329) owns the outcome". Sequence: a title thread T writes a held page and waits in the B
guard for value V; the GPU work before V waits on a fence that T would signal after its write.
The queue makes no progress, the device is not removed (a queue Wait is not a timeout), fail() is
never called: an indefinite freeze, neither the loud stop nor a device loss. The cross-submission
exclusion (rev3 3.8(a)) is meant to make this impossible; its completeness is U_Lim, so expiry is
NOT yet shown to occur only on a genuine hang.
Smallest fix: a third diagnosis, NO PROGRESS WITH DEVICE ALIVE: loud stop in diagnostic arms with
the pending waits dumped, counted hold_expiry_waitcycle. Must-fail
contract_pb18_hold_expiry_waitcycle_stops_loud. Max's ruling stands (conservative behaviour; the
private copy on expiry is deferred and not designed here).
Shipping reachability: the loud stop lives in the mechanism code, and C-live-admission would admit
that code. State in the C-live-admission gate that a shipping arm reaching expiry either stops
loudly or holds, and which. Until then the stop is reachable only with VICTORY_PB18_HOLD=1 (default
off), so it is not reachable by accident in today's shipping defaults.

### P1-5 HOLDPAGES: same module, different key; and a third entrance at 64 KiB

(a) Key. The count keys by title VA page; the B guard and A gate by section page offset (rev4 sec
2.2). contract_holdpages_gate_and_count_share_lookup pins the lookup, not the key. Fix: even on the
views substrate, key the count by physical page identity (the watch already resolves other views
of a page: g.aliased, inplace::pages_of, watch.rs:5404-5409) or record both keys and count every
disagreement; extend the contract to the key function. Then the count does exercise exactly what
the mechanism consumes, which is the user's point.
(b) Entrance at 64 KiB (C-build). The watch's open() unguards a whole 64 KiB block on any write in
it (5387-5392). If view B stays under the watch, a title write to an unheld 4 KiB page opens the
held page in the same block. Rev4 sec 6.1 re-checks only the other direction (retire must not
restore RW where the watch wants RO). Fix: open / unguard / came_back / the remap reset consult the
per-4-KiB refcount and leave held pages RO. Must-fail contract_pb18_c2_watch_open_spares_held_page.

### P1-6 Tests: the default retire site 10625 is unreachable in unit tests

CODE: under cfg(test) relay() is false (shadow.rs:2699), so `flown = late && relay()` is false
(host.rs:12143) even when a test forces late=true. Late flights then retire through settle (11356),
never through the relay landing (10625), which is the DEFAULT road retire site.
contract_holdpages_retire_runs_at_each_finished_site cannot reach 10625 as described, and relay()
is a OnceLock read from the environment once per process. Fix: a separate test process with
VICTORY_RELAY=2 set before first read, plus a road line retired_by_site{relay, settle, sync} with
relay > 0 required on COUNT-DEFAULT. Same for contract_route_default_is_late_unsplit: the pure
selector must be what late() and split_send() actually call, or the test checks a copy.

### P2

- P2-1 S2 is an upper bound, not a peer of S1: GetWriteWatch reports at the next asking of that
  range (watch.rs:1521-1585, 718-742), so a write after the reader finished but before that asking
  counts as would-fire, and a held page that is never asked again is never reported. Label S1 as
  the lower bound and S2 as the upper bound; report never-asked held pages as blind.
- P2-2 epoch_violations' observer pair is wrong: rev4 pairs it with reads_recorded; the observer
  is the give-back hook (give_backs > 0, ringbook.rs:350-365). A zero with give_backs == 0 is no
  observation.
- P2-3 Book install: (a) Check is set even when hooks fail one by one (ringhook.rs:313-374); six
  sites (2 slow paths, take, 2 give-backs, writer). Require installed == 6 on the count line, else
  VOID for the classes the missing hook serves. (b) RING_BOOK=live is accepted (91) and changes
  behaviour; the count arm must VOID on Live as on Off.
- P2-4 Abort release text: between the drain and the fence sites our from-writers list is executed
  (send_from_writers 12178 -> 11656 / 11714). Harmless in the count. In C-build, after 12178 the
  ProvisionalGuard must resolve to the next signalled value, not release, if that list can read a
  held page.
- P2-5 FINISHED is a plain store at 10625, 11356 and 12405 (host.rs:105). Monotonic today only by
  the settle and wait_sent ordering (A3). retire_upto must use fetch_max semantics or assert
  monotonicity.
- P2-6 COUNT-SPLIT road gate: expect resolved_late > 0 as well as resolved_publish > 0 (runtime
  RELAY_FETCH_COPY, A3).

## C. WHAT I COULD NOT BREAK

- The road reader path's reachability in the default configuration (A2).
- The configuration table: default late-unsplit, split needing two non-default switches plus the
  runtime copy queue, sync after wait_sent and settle, no return between the drain and the fence
  sites, fail() diverging on late and publish Signal failures (A3).
- E3 (views by default) and E13 (the book switch and its VOID) (A1, A4).
- The identity-CAS semantics as SPEC (A6), pending the probe.
- The sync release after the inline wait (apart from the Signal-failure path, P1-2).
- E10 (title compute and copy submissions take the same host submit) was not contradicted by
  anything read.
- The carried rulings (A5). The dual-view hardware premise was not attacked, by instruction.

## D. RUN ORDER FOR THE COUNT (after the fixes; not executed here)

1. Build the count with P0-1, P1-1, P1-2, P1-3(a), P1-5(a), P1-6 folded in; unit must-fails
   including the identity-CAS probe through the real handler.
2. Independent diff review, then MAX reads (CONDUCTOR step 6), before any run.
3. First batch, same spot: COUNT-DEFAULT (INJECT=0), COUNT-DEFAULT (INJECT=N, after sign-off),
   COUNT-LOWPRIVATE (INJECT=0). First output read: blind_share_time and the injection three-way
   split. Only then the would-fire figures, each beside its blind share and substrate label.
4. COUNT-SPLIT for the resolution lines only.
