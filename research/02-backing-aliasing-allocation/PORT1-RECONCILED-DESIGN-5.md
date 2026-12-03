# PORT1-RECONCILED-DESIGN-5: the direct-read host pool, REVISION 5 answering PORT1-REFUTE-4 (time-of-write observation, one key, our own writes)

Design on paper, CONDUCTOR step 4. Documents only: no code, no cargo, no game, no network writes,
no worktree edits, no subagents, nothing built or pruned. NEW revision; rev1-rev4 untouched. Every
P0 and P1 of PORT1-REFUTE-4.md (verdict BUILD THE COUNT WITH CHANGES) is answered in the text with
a NAMED FAILING TEST; the P2s are folded in. An explicit CORRECTIONS section (F0-F16) says what
changed from rev4 and why. The user's order: close the measurement defects, then run the count.
This revision adds no design round beyond that: sec 12 is the run recipe, ready to execute once
the count is built, reviewed and read by MAX.

Author: design sub-agent (Port 1 revision 5), 2026-12-03. Baseline: build-l5-pb14 at 8c2ad1e
(git status porcelain empty this pass). Every decisive file:line below was re-read in that
worktree this pass (graph snapshots are a different lineage; their line numbers were not trusted).

Labels: CODE (read at 8c2ad1e), SPEC, MEASURED, THEIRS, GUESS. Limits H_Lim / I_Lim / U_Lim; PB-13
the ONLY H_Lim. Nothing is declared impossible. "KEPT (target)" = a design obligation with a named
must-fail, never a verified implementation. A must-fail with no attempted violation is NOT
EXERCISED, never a pass.

## 0. THE USER'S LAYER STATUS (carried in substance, binding framing)

| Layer | Status |
|---|---|
| Physical dual-view mechanism | HARDWARE-DEMONSTRATED |
| Canonical page identity | REV5 UNIFICATION PENDING (sec 1 designs it; pending until built and its must-fail fails on rev4's key) |
| Write prevention | IMPLEMENTATION PENDING |
| Observer reachability | ESTABLISHED BY INSPECTION (refute-4 R-a; road population still U_Lim until reads_recorded > 0 with booked_spans > 0) |
| Observer completeness | LIMITED BY GRANULARITY (64 KiB guard blocks; rev5 MEASURES the limit, it does not remove it) |
| Economic viability | UNMEASURED |

Framing: the hardest problem is no longer making zero-copy work; it is establishing whether the
evidence that tells us it works is itself trustworthy. Four refutes, and the hardware premise
(view B protectable while the card reads through view A) still stands; it is not re-litigated.

THE SEMANTICS OF CLASSIFIED-BLIND (stated once here, binding everywhere below): CLASSIFIED-BLIND
means THE DIAGNOSTIC CORRECTLY RECOGNIZES ITS OWN LIMITATION at that moment. It does NOT mean the
underlying write was detected. A run full of CLASSIFIED-BLIND is an honest report of an incomplete
observer, NOT a pass for the mechanism and NOT evidence of safety. Only DETECTED is a detection;
only MISSED == 0 says the instrument is not broken where it claims to be armed.

## CORRECTIONS (what changed from rev4, and why; nothing silently replaced)

F0 (METHOD, extended). Every mechanism row now also states its GRANULARITY (which unit the site
actually uses: 4 KiB kernel page, 64 KiB guard block, section 64 KiB page plus 4 KiB part). The
granularity table (sec G) is the third record beside rev4's reachability (R) and observation (R2)
records.

F1 (P0-1). STRUCK: rev4 sec 2.3 "OBSERVED iff the page was under a standing watch guard at record"
and rev4 R2's observer pair held_pages_observed / held_pages_blind decided ONCE per hold. Under the
default views substrate the observer unit is the 64 KiB block (watch.rs:36 `PAGE = 64 << 10`, 2172
`BLOCK = PAGE`), and a write anywhere in a guarded block opens the WHOLE block (open, watch.rs:5378-
5392; unguard 6419-6460 makes the 64 KiB writable at 6446) until a later guard() re-arms it
(watch.rs:4455-4458; arm_run 4758-4768; protect_here 5273-5316). REPLACED by TIME-OF-WRITE
observation (sec 2): a count-side per-block armed/open state changed at the opening and re-arming
sites themselves, accrued as observed versus blind PAGE-TIME per held 4 KiB part.

F2 (P0-1). STRUCK: rev4 sec 2.4 injector "on the submitting thread right after submit returns",
"pick one page ... that is OBSERVED", outcome missed = truth - detected. REPLACED (sec 3) by: its
own thread holding no lock of ours; Poisson-timed injections that land at a random point of the
hold window; targets chosen among ALL held parts regardless of state; a three-way outcome
(DETECTED / CLASSIFIED-BLIND / MISSED) plus out-of-scope outcomes (RACED, DROPPED, ABORTED);
AND (user refinement) a DETERMINISTIC ADVERSARIAL NEIGHBOUR SEQUENCE as its own must-fail.

F3 (P0-1). STRUCK: rev4's VOID rule "held_pages_observed == 0" as the only coverage gate. REPLACED:
the count's FIRST output is the blind share (sec 11); would-fire is never printed without it; a
zero above the recipe threshold prints UNANSWERABLE (refute-4 R-c).

F4 (KEY). STRUCK: rev4 sec 2.2 "in the count arm the key is the title VA page". REPLACED by ONE key
function, holdkey::of(va), returning the PHYSICAL identity (section, section generation, 64 KiB
page offset) plus the 4 KiB part, in the count arm AS IN the C-build (sec 1). The count now
exercises the address-to-page mapping the mechanism consumes.

F5 (P1-1). NEW observers S4 (our own writes into title memory) and S5 (title writes done by the
kernel on the title's behalf, which never fault either). Rev4 had neither; S5 was not named by any
refuter and was found by the method (sec 4).

F6 (P1-2). STRUCK: rev4 sec 3.1 "on Err: NOT released ... stays Armed" as stated, because rev4 sec
6.1 retires at 12405 by retire_upto(FINISHED), and FINISHED.store(this_submission) at host.rs:12405
runs unconditionally after the Err arm at 12371 (CODE, verified). REPLACED (sec 5): a
signal-failed ordinal set that retire skips.

F7 (P1-3). The injector's lock, cost and live-memory constraints are designed in (sec 3.4-3.6); its
cost is stated as a 64 KiB block per view, not "one page".

F8 (P1-4). Expiry gets a THIRD diagnosis, NO PROGRESS WITH DEVICE ALIVE, which stops loudly (sec
6). The private-copy alternative is DEFERRED by MAX's ruling and not designed.

F9 (P1-5). Every watch opening path is named and, in the C-build, consults HOLDPAGES at 4 KiB
(sec 7). In the count arm the same paths only REPORT (open causes), never change protection.

F10 (P1-6). Unit tests cannot reach host.rs:10625 (relay off under cfg(test), shadow.rs:2699;
`flown = late && relay()` host.rs:12143). REPLACED by a relay-ON child-process test using the
pattern already in the tree (descriptor.rs:2117-2139, re-exec of the test binary with its own
environment) and a road line retired_by_site{relay, settle, sync} (sec 8).

F11 (P2-1). S1 is labelled the LOWER bound, S2 the UPPER bound; never-asked held pages on the S2
arm are blind, not clean.
F12 (P2-2). epoch_violations is paired with give_backs (ringbook.rs Counters 102, 106), not with
reads_recorded.
F13 (P2-3). Count line requires hooks installed == 6 and Mode::Check; Live or a partial install
VOIDs the classes that the missing hook serves.
F14 (P2-4). After send_from_writers (host.rs:12178) the ProvisionalGuard resolves to the next
signalled value instead of releasing.
F15 (P2-5). retire_upto uses a monotonic RETIRED.fetch_max; FINISHED's plain stores (10625, 11356,
12405) are left as they are.
F16 (P2-6). COUNT-SPLIT's road gate expects resolved_late > 0 AND resolved_publish > 0.

CARRIED UNCHANGED (rulings not weakened): count first, no WT-A1 break in the count arm, WT-A1
sign-off later and separate; no architecture beyond route 1 (two views, guard B) + route 2
(cooperative hooked-writer wait, extended to our own A writes); protection follows physical
backing with a per-page refcount; write-once is a performance hypothesis licensing nothing; the
count is PAGES-DIRTIED-PER-INTERVAL with the collapse stated; exp4 copy-back ms is HIDDEN cost never
credited; the probe licenses GPU-COST ONLY and 174 MiB is UNRESOLVED; M2 compares correctly
rendered work against correctly rendered work, a flashing arm DISQUALIFIED; C-build / C-exercise /
C-live-admission separate, every C-build gate producible beforehand, NET pre-filter;
HT-GATE-INDEP; G-12 no waiver; PB-13 the only H_Lim; contributor 35->25 THEIRS. Refute-4 rulings
R-a..R-e carried: road reader path NON-VACUOUS by default; same-value CAS control non-vacuous as a
test of the ARMED observer once its probe passes (real handler, mapped read-only view page,
release build); the count may be BUILT before the probe but NO COUNT RESULT IS ADMITTED until it
passes; blind share first; LOW_PRIVATE_WATCH arm in the first batch. Rev4 sections not touched by
F0-F16 stand as written in PORT1-RECONCILED-DESIGN-4.md and are incorporated by reference.

## G. GRANULARITY TABLE (which unit each site actually uses; CODE)

| Site | Unit | Cite |
|---|---|---|
| Watch tracking, guard, open, recopy | 64 KiB block | watch.rs:33-36 PAGE, 2172 BLOCK; open 5378-5392; unguard VirtualProtect(block*BLOCK, BLOCK) 6446; protect_here (to-from)*BLOCK 5283-5287 |
| Watch journal parts | 4 KiB parts of a 64 KiB page (16 bits, PARTS/WHOLE 41-43; VICTORY_PAGE_PARTS default on, 52-55); but a view block written is taken WHOLE (guard doc 4455-4457) | watch.rs:38-55, 4455 |
| PROTECTED / ARMING bitmaps | one bit per 64 KiB block | watch.rs:2193-2297, 2325, 2333 |
| Kernel dirty bits (GetWriteWatch, S2) | 4 KiB | watch.rs:37-38 KERNEL_PAGE; kernel_written_in 718-742 |
| Ring book spans | bytes; page helper 4 KiB | ringbook.rs:33 `PAGE = 4096`; Chunk.pages 172-193 |
| Title views registry | (section handle, 64 KiB page offset) -> every VA showing it | inplace.rs:366-381 (pages map 369-373), title_memory_view 437-452, pages_of 540-550 |
| PB-1 backing identity | (section, generation, 64 KiB page offset) | zero-copy.md PB-1 line 11 |
| HOLDPAGES (this design) | key = PB-1 identity + 4 KiB part (0..15); spans in bytes | sec 1 |
| C-build B protection | 4 KiB (the OS protection unit inside a 64 KiB view; SPEC) | sec 7 |
| Count blindness state | per 64 KiB VA block, judged per physical key over ALL its views | sec 2 |

Consequence stated once: the watch can only ever say "this 64 KiB block was written since it was
armed"; the hold needs "these 4 KiB of this physical page"; the count therefore reports, per 4 KiB
part, how much of its hold time its 64 KiB blocks were armed at every view.

## 1. THE UNIFIED HOLD-TABLE KEY (answers the KEY MISMATCH, refute-4 P1-5(a))

### 1.1 The key
```
HoldKey = Phys { section: usize, gen: u32, page64: u64 /* offset & !0xFFFF */, part: u8 /* (offset >> 12) & 15 */ }
        | Private { va4k: usize }      // write-watched private memory: one VA per page (SPEC: private
                                       // allocations cannot be aliased); LOW_PRIVATE runs, plain
                                       // write-watched title reservations
        | Unresolved                    // neither: recorded as BLIND, cause unresolved_key, never keyed by VA
```
holdkey::of(va) (NEW, one function): read-lock inplace VIEWS, find the view holding va
(views.range(..=va), the same lookup as pages_of, inplace.rs:540-549), offset = view.offset +
(va - base) -> Phys. Else, if the address is write-watched private memory (lowprivate::touches for
the LOW_PRIVATE runs; the journal's private reservations otherwise) -> Private. Else Unresolved.
gen: NEW per-handle generation, bumped at title_memory_section (inplace.rs:410, which already
handles a handle given out again at 412-415) and at title_memory_section_gone (421); PB-4.
holdkey::views(key) returns every VA block showing the key (the pages map, inplace.rs:373) and
whether it is shown more than MANY_VIEWS times (then BLIND, cause many_views: the watch does not
guard those together, watch.rs:25-26).

C-build: our own view A of our section resolves through holdkey::of_ours(section, offset), which
returns the SAME Phys value; contract_holdkey_ours_equals_title proves equality.

Every consumer calls this one function: the drain record (S0), S1 at the 7507 hook, S2 at the 734
intersection, S3 hook ranges, S4/S5 (sec 4), the injector, and in the C-build the B guard, the A
gate and the opening paths (sec 7). Lock rule: the key is computed BEFORE HOLDPAGES or BOOK is
taken (VIEWS is read-only here; HOLDPAGES never takes VIEWS). Existing edges reused: GUARDS ->
VIEWS read (open, watch.rs:5409) and VIEWS read inside the fault handler (titlewrite store path,
titlewrite.rs:104-106).

### 1.2 Must-fails for the key
- contract_holdkey_alias_two_vas_one_key: register section S; map view V1 at VA1 and V2 at VA2
  over the SAME 64 KiB offset X (title_memory_view twice); record a read span at VA1+0x1000..+0x1100;
  a guard write fault at VA2+0x1010 (real handler) MUST count would_fire byte-hit = 1 and
  key_alias_hits = 1. FAILS under rev4 (VA-page key: VA2's page has no entry, count 0).
- contract_holdkey_alias_neighbour_part: same setup, fault at VA2+0x2000 (part 2, held part is 1)
  MUST count false_share = 0 for part 1 and open_by_neighbour blind time for part 1 (sec 2). FAILS
  if parts are keyed by VA.
- contract_holdkey_generation_changes_on_reuse: section handle closed and given out again: an old
  span's key MUST NOT match a new view's key. FAILS without gen.
- contract_holdkey_unresolved_is_blind_not_va: a held range outside every view and every
  write-watched run MUST be recorded Unresolved and counted blind; FAILS if it is keyed by VA.
- contract_holdkey_ours_equals_title (C-build): of_ours(S, X) == of(VA of X in a title view).
- contract_holdpages_gate_and_count_share_lookup (rev4) EXTENDED to the key: the count, the B guard
  and the A gate call holdkey::of / of_ours and HOLDPAGES::lookup(key) through one code path (a
  source check plus the alias test above run through the gate's entry point).
- ROAD line key{phys, private, unresolved, alias_hits, many_views}. Observation record:
  alias_hits non-zero when the title writes a held page through a view other than the one read;
  its zero means "no cross-view writes seen", meaningful only beside the count of held keys with
  more than one view (held_multi_view); if held_multi_view == 0 the alias path is NOT EXERCISED on
  the road and only the unit must-fail covers it. The injector's ALIAS mode (sec 3.2) is its road
  positive whenever held_multi_view > 0.

## 2. TIME-OF-WRITE OBSERVATION (refute-4 P0-1)

### 2.1 The state, and where it changes (CODE sites, default configuration)
Count-side, per 64 KiB VA block: CS(b) in {ARMED, OPEN}, a NEW bitmap COUNT_ARMED (same Bits
type, watch.rs:2193) plus a NEW per-block AtomicU32 EPOCH (pieces made on demand like Bits, only
when the count is on), bumped at every transition. Default OPEN.

THE ASYMMETRY (the whole design rests on it): mark OPEN EARLY (at the decision, BEFORE any
VirtualProtect to RW), mark ARMED LATE (only AFTER the read-only protection has succeeded and the
block is out of ARMING). Then a write at any moment CS says ARMED MUST fault, and a time CS says
OPEN may in fact have been guarded: the blind share can be OVER-stated, never under-stated, and a
MISSED (armed, no fault) is a real instrument defect, not a race of our own making.

OPEN marks (each reached in the default count configuration: VICTORY_VIEW_GUARD default on,
watch.rs:5150-5152; LOW_PRIVATE_WATCH default 0; titlewrite off, titlewrite.rs:96-102):
- O1 the fault hook, watch.rs:7503-7509 (`if crate::ringbook::on()` ... before `let block`): when
  PROTECTED.any(block) the faulting block is marked OPEN first, cause decided from the key of `at`
  (held part = open_by_held_write, same block other part = open_by_neighbour). Reached by every
  write fault (the hook precedes every return, incl. the titlewrite store path 7515-7523, which
  keeps the block guarded: there O1 marks nothing, see below).
- O2 unguard entry, watch.rs:6425 loop (before VirtualProtect RW at 6446): every block, so every
  caller of open() (5389, 5426: the fault 7599, writing 6482, kernel_writing 6527, the others) and
  every alias block open() adds (5404-5421) is OPEN before it is writable.
- O3 open_alone_note (5581) and open_aliased_note (6091): the notes under the lock, protection
  changed after (open_alone_finish 5664, VirtualProtect 5674): marked at the note.
- O4 open_unlocked (5890) and reopen_if_opening (~5257-5268, VirtualProtect RW 5267).
- O5 Arming::finish failures and disturbed blocks (watch.rs:4986-5015, 5017-5038, 5039-5050,
  VirtualProtect RW 5007/5048): never armed, or reopened.
- O6 mapping changes: title_memory_remapped (7118, PROTECTED.clear 7162), title_memory_changed
  (7403), the forget loops (5250, 5341), views_mapped (6652). Unknown after a remap = OPEN.
- O7 BACKSTOP: PROTECTED becomes a newtype whose clear() marks OPEN before clearing (every
  PROTECTED.clear site of watch.rs, 17 listed at 4997 ... 10182 incl. test-only ones, is then
  covered by type, so a forgotten site errs to OPEN).
ARMED marks (few, named; missing one inflates blind, the safe direction):
- A1 protect_here after `set(from, to)` returns true (watch.rs:5315), blocks not in ARMING.
- A2 Arming::finish for blocks neither failed nor disturbed, at ARMING.clear (5001, 5042).
- A3 protect_alias after its protection (5198-5216).
- The titlewrite beside-store (default OFF) leaves the block RO: no transition.
A block is ARMED for the count only if COUNT_ARMED is set; PROTECTED or guarded_all (2979-2984)
are NOT used for classification (PROTECTED is set ahead of the protection at 4762 / 5314 and
cleared after it at 6459: both windows would mislabel).

A held KEY is ARMED iff every VA block in holdkey::views(key) is ARMED, the key is Phys or Private
with an armed source, and it is not many_views. Otherwise BLIND with a cause: never_guarded (no
guard ever stood: NOT_WATCHED or in-place shadows, rev4 2.1), open_by_neighbour, open_by_held_write,
open_by_our_write (O2 reached from writing / kernel_writing / wrote paths), alias_open (another
view's block open), remap, unresolved_key, many_views.

### 2.2 Accounting
HELD_BLOCKS (Bits): set for every VA block of a key that gains its first unfinished span, cleared
when its last span retires. At every transition of a block with HELD_BLOCKS set,
holdpages::accrue(block, now) runs (HOLDPAGES is a LEAF; called under GUARDS at O2-O6/A1-A3, the
rev4 edge GUARDS -> HOLDPAGES; called at O1 with NO lock held and never inside BOOK: the hook calls
accrue, THEN note_guard_write, never nested). Each held 4 KiB part keeps t_last, state, armed_ns,
blind_ns[cause]; spans close their accrual at retire. Cost bound: only blocks with held parts pay
more than one relaxed load (count off: one OnceLock read per transition, byte-identical behaviour,
contract_mc3_off_inert carried).

Outputs (sec 11, printed FIRST): blind_share_time = sum blind part-ns / sum held part-ns;
blind_at_record (share of spans whose key was BLIND when recorded); blind_ns by cause;
part_transitions; held_multi_view.

### 2.3 Must-fails for P0-1
- contract_count_blind_after_neighbour_open (DETERMINISTIC ADVERSARIAL, the user's sequence, its
  own test, separate from every random-timing control): real watch guard on a mapped view; parts P
  and Q in one 64 KiB block; (1) ESTABLISH a hold on P (drain record, unfinished ordinal);
  (2) WRITE Q from a second thread (real fault through on_write: the block opens, O1 marks OPEN,
  cause open_by_neighbour); (3) ATTEMPT a write to P (identity CAS, injector path); (4) REQUIRE
  outcome CLASSIFIED-BLIND for step 3, blind_ns[open_by_neighbour] > 0 for P, and the count line
  for this state printing UNANSWERABLE (blind share above threshold), NEVER "would_fire 0" as a
  clean zero. FAILS under rev4 (P recorded OBSERVED at step 1, step 3 causes no fault, would_fire
  0 with held_pages_observed > 0, no VOID). Control half: the same sequence with a re-arm (a
  guard() refresh) between steps 2 and 3 MUST give DETECTED. Neither step attempted = NOT EXERCISED.
- contract_count_open_mark_precedes_writable: for each of O1-O6, a test hook between the mark and
  the protection change (slow_open_in_test exists at watch.rs:6442-6443 for unguard; equivalents
  added for the others) writes the block from another thread: the write MUST NOT be classified as
  happening while ARMED. FAILS if any path marks OPEN after the block became writable.
- contract_count_armed_mark_follows_readonly: A1-A3 with a forced VirtualProtect failure: CS MUST
  stay OPEN. FAILS if ARMED is set before or without the protection.
- contract_count_armed_marks_reached: after a real guard() refresh over a view block, CS == ARMED
  (else every share would be 100 % blind and the count useless; this pins that the ARMED sites run
  by default).
- contract_count_formatter_never_prints_wouldfire_without_blind: no format path prints a
  would_fire figure without blind_share_time on the same line.

## 3. THE INJECTOR (refute-4 P0-1 control and P1-3)

### 3.1 Timing: random within the hold window
VICTORY_HOST_POOL_COUNT_INJECT_MS=M (launch, default 0 = off; meaningful only with the count on;
replaces rev4's every-Nth-submission INJECT=N). The injector thread sleeps an exponential interval
of mean M ms, independent of submission timing, then picks UNIFORMLY among held parts with an
unfinished span AT THAT MOMENT, regardless of their state. Poisson arrivals see time averages, so
the share of injections that find the target blind estimates blind part-time directly, and each
injection lands at a random position inside the hold window it hits. Each injection records its
position (t_inj - t_record) / (t_retire - t_record), filled in at retire; deciles are printed.

### 3.2 Modes
- HELD (default): an aligned 8-byte word inside a read span of the part.
- NEIGHBOUR (1 in 8): a word on the same part outside every read span (false-share positive).
- ALIAS (1 in 8 when the key has another view): the word written through a DIFFERENT VA view than
  the one recorded (road positive for sec 1).
- OURS (1 in 8): the identity store made through our told path (watch::writing over the word,
  identity CAS, watch::wrote) under ROLE=Injector: the S4 road positive (sec 4.3).
- SEQUENCE (1 in 16, the road form of 2.3's adversarial sequence): pick held P with an unheld
  part Q in the same 64 KiB block; identity-CAS Q, then identity-CAS P; the P outcome MUST be
  CLASSIFIED-BLIND, or DETECTED with a recorded re-arm between (sequence_rearmed). If no held block
  has an unheld part, the sequence is NOT EXERCISED on that run (reported, never a pass).

### 3.3 One injection, step by step (event-time classification)
1. Lock HOLDPAGES, pick, COPY OUT (key, a VA, the word, ordinal, the key's VA block list), drop the
   lock. Draw nothing else under any lock.
2. Assert this thread holds NO lock of ours (lock-rank counter, test and diagnostics builds).
3. before = key armed (COUNT_ARMED of every block in the copied list) and epochs.
4. Set thread-local INJECTING = token; identity compare-exchange through a NEW safecopy routine
   (victory_safe_cas with at/after/failed symbols registered in failing_exit, safecopy.rs:348-359),
   so an unmapped or vanished page leaves through the failing exit instead of crashing (outcome
   ABORTED). The O1 hook sets fault_seen(token) when the faulting thread is INJECTING.
5. Clear INJECTING; after = epochs; finished = finished_now() (ringbook.rs:228-234).
Outcomes:
- DROPPED: the ordinal finished before the store (not in the three-way; counted).
- DETECTED: fault_seen and S1 counted the matching class (byte-hit or false-share) for this key
  and ordinal. fault_seen without the S1 count = MISSED (accounting broken).
- CLASSIFIED-BLIND: no fault and before == BLIND. (Semantics: sec 0. Not a detection.)
- MISSED: no fault, before == ARMED, epochs unchanged. The instrument is broken.
- RACED: no fault, before == ARMED, an epoch changed between 3 and 5 (a concurrent opening). Not
  missed (the open mark came first by the asymmetry), counted; above RACED_MAX the run is flagged.
- ABORTED: failing exit taken.
PASS for the injected arm: MISSED == 0 AND DETECTED > 0 AND SEQUENCE exercised with every P
outcome CLASSIFIED-BLIND or (re-armed) DETECTED AND the position deciles not concentrated (no
decile above 0.25 of injections). The blind estimate E2 = classified_blind / (detected +
classified_blind) MUST agree with E1 = blind_share_time of the SAME run (sec 12 rule).

### 3.4 Lock constraint
The injector is its own thread, started at count init when INJECT_MS > 0. It never runs under the
submission MutexGuard (submit returns it, host.rs:11758 / 12243 / 12330, and rev4's "after submit
returns" ran with it held) and never holds BOOK (ringbook.rs:204-210) or HOLDPAGES across the
store: the store's fault runs the handler, which takes BOOK in note_guard_write (545) and the
guards' lock (7560-7563) and can wait (wait_opening 7546). Must-fail
contract_count_injector_holds_no_lock_at_cas: a test build that performs the CAS while holding
HOLDPAGES MUST trip the lock-rank assertion (and, without it, the test's 2 s watchdog), proving the
assertion is live; the production path MUST pass it.

### 3.5 Cost (not free; stated so it is never mistaken for free)
One DETECTED injection on a view page costs: one fault dispatch; the whole 64 KiB block opened at
the faulting view AND at every other view of that physical page (open/unguard, one protection
change per block; "some 5 us" each in the game's process, a measured figure recorded in
titlewrite.rs:8-10); the block noted written WHOLE, so the next refresh of any shadow over it
recopies 64 KiB per view block and sends and hashes them on the card again (watch.rs:4455-4457),
then one protection change per block to re-arm. With V views: about 2V protection changes and V x
64 KiB recopy plus upload per injection, plus the blind time it induces in that block (counted as
open_by_injector, its own cause). At M = 20 ms (50 per second) with V = 1, GUESS order of 0.5 ms
of CPU per second and 3.2 MB per second recopied. Reported on the count line as inject_cost_us
from the existing OPEN / PROTECT timers. The injected arm is NEVER a timing arm; its blind share
is reported but the UNINJECTED arm's E1 is the figure carried forward.

### 3.6 Live game memory
The identity store writes live title memory (bytes unchanged; a concurrent title store is never
clobbered: SPEC, locked compare-exchange writes back the current value). CONDUCTOR step 6 applies:
the built diff is reviewed independently, THEN MAX reads it, BEFORE the injected arm runs. SILENT
(10) carried (diagnostic arm only); the measured arm (INJECT_MS = 0) does not need it.

### 3.7 Probe (admission gate, carried and sharpened)
contract_count_identity_cas_is_a_write, run on the RELEASE build's codegen through the REAL
handler (watch::install's on_write, book in Check) on a MAPPED VIEW page made read-only the way the
watch does it (protect_here), plus a write-watched private page and the no-clobber race. The count
may be BUILT before it runs; NO COUNT RESULT IS ADMITTED until it passes.

## 4. OUR OWN WRITES (S4) AND THE TITLE'S KERNEL WRITES (S5) (refute-4 P1-1)

Why it matters (user): the A gate's workload is exactly these writes; a count blind to them would
report the A gate as cheap while hiding its whole cost. They never reach S1 when told, because our
told writes open the guards first (watch.rs:23-24; copy_mapped calls kernel_will_write ->
writing() at host.rs:16007-16009) and the kernel does not fault into our handler (6467-6469).

### 4.1 Enumeration (CODE, each reached in the default configuration unless stated)
S4, ours:
- W1 drain Step::Copy: copy_mapped(dst, src, len, true) host.rs:14195, watch::wrote 14197 (every
  submit, submitting thread, under the submission lock).
- W2 Step::Placed: place.rs:254 watch::wrote.
- W3 landing Late::Write: host.rs:10614-10616 (relay landing thread, the default) and 11351
  (settle). queue.rs:940-975: Written::From goes through copy_mapped (told, 946); Written::Value and
  the timestamps are RAW unaligned stores (969 / 971), NOT told: into a guarded block they fault
  into on_write on our thread and S1 would credit them to the title. The same loop signals title
  fences (Late::Signal 10618-10620) BEFORE FINISHED advances (10625).
- W4 read-backs: read_backs_flight host.rs:8939 (called at 10595 and 11339): raw
  copy_nonoverlapping into title memory at 8966, plus texback::land (8954).
- W5 the relay merge into title memory: victory_safe_merge (safecopy.rs:221, 230; relay doc
  shadow.rs:2685-2688).
- W6 landings beside guards: land.rs:654 -> watch::landed_beside (4203).
- W7 the rest: host.rs:16269 (writing), 18557 and 18678 (wrote); the diagnostic menu
  modmenu/memory.rs:684-686.
S5, the title's writes through the kernel (TITLE writes, invisible to S1): files.rs:698 and 736
(kernel_writing), dstorage.rs:2339-2370 (kernel_will_write / kernel_writing /
title_memory_written), xmem.rs:1401-1403, all entering watch::writing (6471), kernel_writing (6518)
or title_memory_written (6609).

### 4.2 The observer
Hooks at the told choke points (writing 6471, kernel_writing 6518, title_memory_written 6609,
wrote 1760, landed_beside 4203) and at the untold stores (queue.rs:969/971, host.rs:8966, the merge
call sites): holdkey::of over the byte range, HOLDPAGES lookup, counted by a thread-local ROLE set at
each writer's entry {Drain, Placed, Landing, Settle, ReadBack, Merge, Beside, Other, Injector,
TitleKernel}. Counters: our_writes_seen{role}; a_gate_would_wait{role} and its bytes (an unfinished
span on a touched part, ANY part of the range: the page-granular gate of rev4 sec 4); 
landing_wait_ahead_of_signal (a Landing write that would wait, followed in the same item loop by a
Late::Signal: in the C-build the gate would delay a title fence signal); title_kernel_would_fire
(S5, a title write class of its own). S1 faults taken while ROLE is set are counted s1_our_untold
and NOT as title would-fire.
Observation record: our_writes_seen{Drain} is non-zero on the road whenever a Copy step runs (the
existing copy counters say how many): its zero with copies > 0 VOIDs S4. S4 has no blindness:
these hooks run on every enumerated write whatever the guard state; its zero (a_gate_would_wait = 0
with our_writes_seen > 0) means "no enumerated write of ours touched a held part". Not covered: a
writer of ours missing from the list that writes an OPEN block (an untold write into a guarded block
shows as s1_our_untold); that residue is U_Lim and guarded by the census test below.

### 4.3 Positive control on the road and must-fails
- Road: the injector's OURS mode (3.2) MUST count a_gate_would_wait{Injector} for every OURS
  injection whose ordinal is unfinished (DETECTED_OURS); any shortfall is MISSED_OURS and fails the
  arm like MISSED.
- contract_count_s4_landing_write_on_held_page (relay-ON child process, sec 8): a Late::Write
  (Value, the raw store) into a held part on the landing thread, followed by a Late::Signal: MUST
  count a_gate_would_wait{Landing} = 1 and landing_wait_ahead_of_signal = 1. FAILS under rev4 (no
  S4: 0).
- contract_count_s4_drain_copy_on_held_part: a Copy step (host.rs:14195) whose destination bytes
  lie on a held part but outside its read span MUST count a_gate_would_wait{Drain} = 1 (page, not
  range, granularity). FAILS under rev4 (no S4: 0).
- contract_count_s5_title_kernel_write_on_held_part: kernel_writing over a held part MUST count
  title_kernel_would_fire = 1. FAILS under rev4.
- contract_count_s1_untold_our_store_attributed: a Value store from ROLE=Landing into a guarded
  block MUST count s1_our_untold = 1 and title would_fire = 0.
- contract_count_s4_writer_census: a source check (ast-grep) listing every call of copy_mapped(..,
  true), watch::{wrote, writing, kernel_will_write, kernel_writing, title_memory_written,
  landed_beside}, Written::write, victory_safe_merge, and the raw store sites above: each MUST be in
  the hooked list; a new unlisted site FAILS the test.

## 5. SYNCHRONOUS SIGNAL FAILURE (refute-4 P1-2)

VERIFIED (CODE): host.rs:12356-12359 Signal + SetEventOnCompletion; Err arm 12371 only warns; the
loop ends; FINISHED.store(this_submission) at 12405 runs unconditionally; bury 12406. Rev4's sec
3.1 claim "NOT released" contradicted its own retire at 12405. CORRECTED:
- On the Err arm the count / mechanism record SIGNAL_FAILED.insert(this_submission, *submitted).
  The old path (the warn, the FINISHED store) is unchanged, byte-identical.
- holdpages::retire_upto(f) uses RETIRED.fetch_max(f) (F15) and SKIPS ordinals in SIGNAL_FAILED.
  Such spans retire only when host.fence's completed value reaches a value SUCCESSFULLY signalled
  later on the same queue (queue order covers the failed group's lists), checked at later sweeps.
- The count judges those spans unfinished until covered (not by finished_now()); counters
  hold_signal_failed, hold_signal_failed_covered. A device lost here never covers: the expiry
  diagnosis (sec 6, case 1) owns it.
Must-fail contract_pb18_hold_sync_signal_failure_not_released_early: an injected Signal Err
(test-side injection only; detection code has no test branch) at 12356: the sweep at 12405 runs
with FINISHED = this_submission; the span MUST remain; it MUST retire after a later successful
signal completes. FAILS under rev4 as written (retire_upto(FINISHED) retires it at 12405).
Must-fail contract_holdpages_retire_monotonic: a lower FINISHED stored after a higher one MUST NOT
un-retire or re-hold anything.

## 6. EXPIRY: THE THIRD CASE (refute-4 P1-4)

Reachable only in the C-build with VICTORY_PB18_HOLD=1 (default off); not reachable in any count
arm or in today's shipping defaults. At the bound (5 s, the let-go precedent shadow.rs:1766):
1. DEVICE LOST (GetDeviceRemovedReason reports removal): the existing path fail() (host.rs:1329-
   1355) owns the outcome; the hold keeps holding; hold_expiry_device_lost.
2. CARD PROGRESSING (completed value advanced, not to the span's): loud stop, "exclusion gap"
   (rev4 sec 5.2, carried); hold_expiry_progressing.
3. NEW: NO PROGRESS, DEVICE ALIVE (completed value unchanged across the bound, device not
   removed): loud stop through fail() with the named reason "PB18 hold expiry: no progress with
   device alive (possible wait cycle)", after dumping every pending wait (title threads waiting in
   the B guard / A gate / give_before with their keys and awaited (object, value)), the host queue's
   last signalled and completed values, and the title fences with GPU-side waits pending. Counted
   hold_expiry_waitcycle. SPEC: a GPU running one job far past the display driver's timeout is
   removed, so a long alive-and-idle queue points to a queue-side wait, which is the cycle in
   question; the loud stop is chosen over an endless freeze nobody owns.
C-live-admission gate (added): a shipping arm that reaches expiry STOPS LOUDLY with the named
reason; it never holds indefinitely and never releases an outstanding read. MAX's ruling stands:
conservative expiry; the private-copy alternative is DEFERRED as new architecture until
measurements arrive; it is not designed here.
Must-fail contract_pb18_hold_expiry_waitcycle_stops_loud: title thread T writes held P and waits
for host value V; the work before V waits (queue Wait) on a title fence that T signals only after
its write; bound shortened for the test: MUST stop with the waitcycle reason and
hold_expiry_waitcycle = 1 within bound + 1 s. FAILS under rev4 (classified hang, waits forever:
the test watchdog fires). Needs a host device (WARP): if host() is None the child exits NOT
EXERCISED and the parent FAILS (sec 8).

## 7. THE WATCH'S 64 KiB OPENING VERSUS A HELD 4 KiB PART (refute-4 P1-5(b))

Opening paths (CODE; every one turns a whole 64 KiB block writable): O1 the fault open
(watch.rs:7599 -> open 5378 -> unguard 6419, VirtualProtect 6446); writing() 6471-6494 (our told
writes, every copy_mapped to title memory, kernel_will_write); kernel_writing() 6518-6527 (title
file and storage reads); title_memory_written 6609; open_alone_note/finish (5581, 5664, 5674);
open_aliased_note (6091); open_unlocked (5890) and reopen_if_opening (VirtualProtect 5267, PROTECTED
clear 5268); Arming::finish disturbed/failed (5007, 5048); title_memory_remapped (7118, gives write
access back) and title_memory_changed (7403); came_back (6833) only waits for a mapping change and
does not open. Beside-the-guard writes (titlewrite store / copy beside, through our own unguarded
view; VICTORY_STORE_BESIDE / VICTORY_COPY_BESIDE default off, titlewrite.rs:15-20, 96-102) write
the bytes without opening: in the C-build they are A-side writes and go through the A gate.
Other RW protection changes outside the watch, to be classified by the census test as view-B
relevant or not: watch.rs:860, inplace.rs:1114, safecopy.rs:546/698/705, shadow.rs:10186,
hooks.rs:312.
C-build rule: on view B, an opening restores RW per 4 KiB part EXCEPT parts with a HOLDPAGES
refcount > 0, which stay RO; a title write to such a part faults into the B guard and waits; inside
the one GUARDS critical section with HOLDPAGES as a leaf (rev4 sec 6.1). Count arm: no protection
change; the same paths only feed the open causes of sec 2 (open_by_neighbour etc.), which is
exactly the measure of how often the C-build would have to split a 64 KiB opening.
Must-fail contract_pb18_c2_watch_open_spares_held_page, PARAMETERIZED over every path above: held
P and unheld Q in one 64 KiB block; trigger the path on Q; a title-like write to P MUST fault into
the B guard and wait for the fence. FAILS under rev4 (P writable after Q's opening, the write
lands). Plus contract_pb18_c2_open_paths_census: every non-test VirtualProtect(.., PAGE_READWRITE)
in the crate is either routed through the consult or allowlisted with a stated reason; a new one
FAILS.

## 8. TESTS THAT REACH THE DEFAULT RETIRE SITE (refute-4 P1-6)

CODE: relay() reads VICTORY_RELAY once (OnceLock) with default `!cfg!(test)` (shadow.rs:2692-2699;
launch default "2", 2674); late_stage falls back to 3 only when relay() (host.rs:4097-4103); `flown
= late && relay()` (12143). Under unit tests the late landing loop (10590-10627) never runs.
- Child process, the tree's own pattern (descriptor.rs:2117-2139): the parent re-executes the test
  binary with `--exact` and VICTORY_RELAY=2 set (VICTORY_LATE_WAIT and VICTORY_GPU_TIMING removed)
  BEFORE any OnceLock read. contract_holdpages_retire_by_site_relay_on: the child asserts relay()
  and late() true, drives execute_late (10898) on the host device, and asserts
  retired_by_site.relay > 0 with the sweep run after 10625; then a forced settle (11356) and a
  synchronous execute (12405) for the other two sites. If host() is None (no device, host.rs:1376-
  1385) the child exits with a distinct NOT-EXERCISED code and the parent FAILS: never a silent pass.
- contract_route_default_is_late_unsplit: the route predicates become pure functions taking the
  raw environment values and an is_test flag, and relay() / late_stage() / split_send() CALL them
  (no copy). The test evaluates them at the production inputs (relay unset, is_test false) and
  contract_relay_default_matches_launch_var pins that the pure default equals the launch_var
  default "2".
- ROAD line retired_by_site{relay, settle, sync}: COUNT-DEFAULT requires relay > 0 (missing-line
  gate).

## 9. P2 ANSWERS (folded)
- P2-1: S1 (guard faults) is the LOWER bound, blind while a block is open; S2 (GetWriteWatch,
  watch.rs:718-742) the UPPER bound: it reports at the next asking of the range, so a write after
  the reader finished but before that asking counts, and a held part never asked again is reported
  BLIND (never_asked), not clean. Each figure carries its substrate label.
- P2-2: epoch_violations' observer pair is give_backs > 0 (ringbook.rs Counters 102, 106); its
  zero with give_backs == 0 is NO OBSERVATION. (The census sweep's check-mode reader witness on
  another branch is noted, not relied on here: it is not on 8c2ad1e.)
- P2-3: the count line prints hooks_installed; anything but 6 VOIDs the classes the missing hook
  serves; Mode::Live VOIDs the count like Off.
- P2-4: after send_from_writers (host.rs:12178 -> 11656 / 11714) a dropped ProvisionalGuard
  resolves to the next signalled value instead of releasing.
- P2-5: sec 5 (fetch_max).
- P2-6: COUNT-SPLIT expects resolved_late > 0 AND resolved_publish > 0 (RELAY_FETCH_COPY is set at
  runtime).

## 10. NEW REACHABILITY AND OBSERVATION ROWS (adds to rev4 sec R / R2)

| Row | Site (CODE) | Config reaching it; defaults on the path | Granularity | Test that fails if unreachable + road line |
|---|---|---|---|---|
| Key | holdkey::of via inplace VIEWS (366-381, 540-549) | every record and lookup; count on | Phys 64 KiB + 4 KiB part | contract_holdkey_alias_two_vas_one_key; key{phys,private,unresolved,alias_hits} |
| O1 open mark | watch.rs:7503-7509 | every write fault; view_guard on (default), ring book check | 64 KiB block | contract_count_blind_after_neighbour_open; blind_ns[open_by_*] |
| O2-O7 open marks | 6425, 5581, 6091, 5890, 5267, 4986-5050, 7118, 7403, PROTECTED.clear | default watch paths | 64 KiB block | contract_count_open_mark_precedes_writable; part_transitions > 0 |
| A1-A3 armed marks | 5315, 5001 / 5042, 5216 | every refresh guard of a view; default | 64 KiB block | contract_count_armed_marks_reached; armed_ns > 0 |
| Injector | own thread; safecopy CAS | INJECT_MS > 0 (default 0) | 8-byte word, judged per key | contract_count_injection_three_way; inject{...} |
| S4 | 6471, 6518, 6609, 1760, 4203; queue.rs:969/971; host.rs:8966; merge | default (copies every frame; landing with relay on) | byte range -> parts | contract_count_s4_landing_write_on_held_page; our_writes_seen{role} |
| S5 | files.rs:698/736, dstorage.rs:2339-2370, xmem.rs:1401-1403 -> watch | title file/storage reads; default | byte range -> parts | contract_count_s5_title_kernel_write_on_held_part; title_kernel_writes |
| Signal failed | host.rs:12371 | sync path, Err | ordinal | contract_pb18_hold_sync_signal_failure_not_released_early; hold_signal_failed |
| Retire by site | 10625 / 11356 / 12405 | relay on (default) / settle / sync | ordinal | contract_holdpages_retire_by_site_relay_on; retired_by_site |

| Counter | Non-zero on the road when | Its "observer armed" pair | Road positive | What its zero means |
|---|---|---|---|---|
| blind_share_time | any held part-time with a block open or never guarded | held part-ns > 0 and part_transitions > 0 | the injector's CLASSIFIED-BLIND share (E2) agreeing with it | no blind time; only meaningful with held part-ns > 0 |
| would_fire (S1) | a title write faults on an armed held part | armed part-ns > 0 | DETECTED injections | no title write on ARMED part-time; says nothing of blind time |
| our a_gate_would_wait (S4) | our write touches an unfinished held part | our_writes_seen{Drain} > 0 | OURS injections | none of the enumerated writes of ours touched a held part |
| title_kernel_would_fire (S5) | title file/storage read into a held part | title_kernel_writes > 0 | unit must-fail only (no road injection of title kernel reads): NOT EXERCISED on the road unless title_kernel_writes > 0 | no such write among those seen |
| alias_hits | write via another view of a held key | held_multi_view > 0 | ALIAS injections | no cross-view write; NOT EXERCISED if held_multi_view == 0 |
| s1_our_untold | an untold store of ours faults | ROLE set on writer threads | contract_count_s1_untold_our_store_attributed | no untold store of ours hit a guarded block |
| hold_signal_failed | a sync Signal fails | sync submissions > 0 | unit must-fail | no failure seen |

## 11. THE COUNT LINE (formatter rules, fixed)

Line 1, ALWAYS FIRST, per arm:
`count blind arm=<A> substrate=<views|lowprivate> share_time=<x> threshold=<BLIND_MAX> at_record=<y>
causes{never_guarded,neighbour,held_write,our_write,alias_open,remap,unresolved,many_views,
injector,never_asked} key{...} inject{detected,classified_blind,missed,raced,dropped,aborted,
ours_detected,ours_missed,sequence{done,blind,rearmed,missed},positions[10]} e2=<..> agree=<yes|no>`
Line 2: would-fire by source (S1 lower, S2 upper, S3 hooked, S4 ours by role, S5 title kernel),
each with share_time repeated beside it, plus resolution and retire lines (resolved_*,
retired_by_site, unresolved_expired, hold_signal_failed) and the book (booked_spans,
reads_recorded, hooks_installed, give_backs, epoch_violations).
VERDICT word on line 2, by these rules in order:
1. NOT ADMITTED: the identity-CAS probe has not passed on this binary.
2. VOID: booked_spans == 0, reads_recorded == 0, mode != Check, hooks_installed < 6 (for the
   affected classes), resolved_late == 0 or retired_by_site.relay == 0 (default arm),
   unresolved_expired > 0, our_writes_seen{Drain} == 0 with copies > 0 (S4 only).
3. INSTRUMENT BROKEN (injected arm; the whole batch's results not admitted): missed > 0 or
   ours_missed > 0 or sequence missed > 0.
4. ACCOUNTING DISAGREES (not admitted): E1 outside E2's 95 % interval, or raced share > RACED_MAX,
   or positions concentrated (a decile above 0.25).
5. UNANSWERABLE: would_fire == 0 and share_time > BLIND_MAX. The run stays VALID as a blind-share
   measurement.
6. ANSWERED: the would-fire figures, each printed with "on ARMED part-time; blind share x".
Must-fail contract_count_zero_requires_observer_armed (rev4) EXTENDED to rules 1-5, plus
contract_count_formatter_never_prints_wouldfire_without_blind.

## 12. FIRST-BATCH RUN RECIPE (ready to execute after build, independent diff review, MAX read)

FIXED BEFORE THE RUN (MAX may change a value only BEFORE launch, recorded in a WORKBOARD line
first; the formatter prints the value it used):
- BLIND_MAX = 0.20 (VICTORY_HOST_POOL_COUNT_BLIND_MAX, launch, default 0.20).
- RACED_MAX = 0.01. Position rule: no decile above 0.25.
- Agreement: E1 (share_time of the injected run) inside the Wilson 95 % interval of E2.
- Minimum for the injection estimator: 400 three-way-classified injections; fewer = NOT EXERCISED
  for E2 (E1 still reported). Minimum SEQUENCE completions: 20.
- INJECT_MS = 20 on the injected arm.
- Missing-line gate at 60 s: line 1 present with held part-ns > 0, booked_spans > 0,
  reads_recorded > 0, retired_by_site.relay > 0, resolved_late > 0, hooks_installed == 6; else
  STOP-RUN, VOID.

ORDER (one game at a time; GAME-LOCK on; recorder on; stop when answered):
0. Gate: contract_count_identity_cas_is_a_write passes on the release build (real handler, mapped
   view page). Until then nothing below is admitted.
1. A1 COUNT-DEFAULT, measured: VICTORY_HOST_POOL_COUNT=1, VICTORY_RING_BOOK=check, INJECT_MS unset,
   everything else default (views substrate). The heavy spot on the road, 60 s warm-up then 10 min.
   READ FIRST: line 1 (share_time, causes, key). Then line 2.
2. A2 COUNT-DEFAULT, injected (only after the diff review and MAX read, sec 3.6): as A1 +
   VICTORY_HOST_POOL_COUNT_INJECT_MS=20. Same spot, same length. READ FIRST: inject three-way,
   SEQUENCE, positions, agreement. A2 PASS (MISSED 0, ours_missed 0, sequence clean, agree yes) is
   what admits A1's figures as instrument-checked. Never a timing arm.
3. A3 COUNT-LOWPRIVATE, measured: as A1 + VICTORY_LOW_PRIVATE_WATCH=1. Same spot and length.
   Labelled LOW-PRIVATE-SUBSTRATE. S1 (guard faults on any pages left as views) is the lower bound,
   S2 (write-watch bits) the upper bound; never_asked held parts are blind. Its timing baseline,
   if ever needed, is LOW_PRIVATE_WATCH=1 with the count off.
4. Later, not in the first batch: COUNT-SPLIT for resolution lines only (expects resolved_late > 0
   and resolved_publish > 0).
Reading: A1's would-fire is ANSWERED only below BLIND_MAX and with A2 passing; above it, A1 and A3
together bracket the answer (A3's S2 as the upper bound where S1 is blind). The S4 lines of A1 are
the first estimate of the A gate's workload (would-wait by role, landing ahead of signals); they are
read even if the S1 answer is UNANSWERABLE, because S4 has no guard blindness.

## 13. CONTRACT MAP DELTAS (rev4 sec 7 rows changed; others carried)

| Rule | Rev5 | Status | Test |
|---|---|---|---|
| PB-1 / PB-2 / PB-4 | one physical key (section, gen, 64 KiB offset, part) for count, guard, gate | KEPT (target) | contract_holdkey_alias_two_vas_one_key; ..._generation_changes_on_reuse |
| PB-6 | unchanged (a span in one allocation); the key never joins two sections | KEPT (target) | carried |
| PB-11 | unresolved key fails closed to BLIND (count) and to copy (mechanism) | KEPT (target) | contract_holdkey_unresolved_is_blind_not_va |
| PB-12 | our own writes counted (S4) and, in the C-build, gated per part | KEPT (target) | contract_count_s4_landing_write_on_held_page |
| PB-13 | the only H_Lim; untouched | H_Lim | carried |
| PB-14 / PB-16 | untouched by rev5 | carried | carried |
| PB-18 (c) "observer until coverage" | coverage measured at time of write; S4/S5 added; zero beside its blind share | KEPT (target) | sec 2.3, 4.3, 11 tests |
| PB-9 | HOLDPAGES leaf; injector holds no lock; key computed before locks | KEPT (target) | contract_count_injector_holds_no_lock_at_cas; contract_pb09_holdpages_is_leaf |
| GX-A16 | device lost owned by fail(); no-progress-alive stops loud | KEPT (target) | contract_pb18_hold_expiry_waitcycle_stops_loud |
| G-12 | no waiver | carried | carried |
| WT-A1 | count adds no protect and no wait; injector stores are ours | KEPT in the count (target) | contract_wt1_count_stage_title_store_no_fault_no_wait |

SILENT rules counted: rev4's 10, plus (11) the loud stop on NO PROGRESS WITH DEVICE ALIVE in
C-exercise arms (title-visible: the run ends), diagnostic arms only, sign-off before an arm that can
reach it; plus (12) the C-build's 4 KiB RO retention inside an opened 64 KiB block (title-visible
fault and wait), which is route 1 itself and belongs to the WT-A1 sign-off, not to the count.
SILENT count: 12. The SEQUENCE and OURS modes fall under (10) (identity stores of ours, diagnostic).

## 14. WHAT REMAINS U_Lim

- The would-fire RATE and the BLIND SHARE on the road (the count's first job).
- Whether ring bytes land in HOLDPAGES on the road (reads_recorded > 0 with booked_spans > 0).
- Identity-CAS semantics on our CPU and OS through the real handler on a view page (the probe).
- Writers of ours missing from the S4 list that write an OPEN block (the census test bounds new
  sites; s1_our_untold catches untold writes into guarded blocks only).
- Title kernel writes on the road (S5 has no road injection).
- Whether a held key has more than one view on the road (alias path exercised only then).
- Whether a no-progress-alive expiry is always a wait cycle (the loud stop is chosen either way).
- Where the remaining RW protection changes outside the watch (sec 7 list) touch view B.
- WARP availability for the child-process tests (absence FAILS, never passes).
- Carried from rev4 sec 9 unchanged: class (i) road injection, flag-0 GetWriteWatch semantics,
  prelude reads, relay copy queue as reader, GUARDS vs submission-lock order, exclusion
  completeness, keeps() / send::own() defaults, prompt L0 default, and rev3's carried list (low-VA
  room, chunk false-share factor, region-type visibility, PB-16 order, MEM_WRITE_WATCH on section
  views, third release site, pieces 3/4 bus cost, 174 MiB magnitude, hidden copy-back cost, road
  artifact attribution, write-once).
Nothing is declared impossible; PB-13 stays the only H_Lim.

## 15. PER-FINDING TABLE (PORT1-REFUTE-4)

| Finding | Where answered | Named failing test(s) |
|---|---|---|
| P0-1 observation judged once at record; 64 KiB block blind after first write; injector timed at the armed moment | F1-F3; sec 2, 3, 11 | contract_count_blind_after_neighbour_open (DETERMINISTIC, user's sequence); contract_count_injection_three_way; contract_count_injection_positions_cover_window; contract_count_open_mark_precedes_writable; contract_count_armed_mark_follows_readonly; contract_count_armed_marks_reached; contract_count_formatter_never_prints_wouldfire_without_blind; road SEQUENCE mode |
| KEY mismatch (R-e, P1-5(a)) | F4; sec 1 | contract_holdkey_alias_two_vas_one_key; contract_holdkey_alias_neighbour_part; contract_holdkey_generation_changes_on_reuse; contract_holdkey_unresolved_is_blind_not_va; contract_holdkey_ours_equals_title |
| P1-1 our own writes invisible (A gate workload) | F5; sec 4 | contract_count_s4_landing_write_on_held_page; contract_count_s4_drain_copy_on_held_part; contract_count_s5_title_kernel_write_on_held_part; contract_count_s1_untold_our_store_attributed; contract_count_s4_writer_census; road OURS mode |
| P1-2 sync Signal failure retired at 12405 | F6; sec 5 | contract_pb18_hold_sync_signal_failure_not_released_early (now concrete); contract_holdpages_retire_monotonic |
| P1-3 injector locks, cost, live memory, probe shape | F7; sec 3.4-3.7 | contract_count_injector_holds_no_lock_at_cas; contract_count_identity_cas_is_a_write (release, real handler, view page); diff review + MAX read before A2 |
| P1-4 wait-cycle expiry owned by nobody | F8; sec 6 | contract_pb18_hold_expiry_waitcycle_stops_loud |
| P1-5(b) watch 64 KiB opening frees a held part | F9; sec 7 | contract_pb18_c2_watch_open_spares_held_page (per path); contract_pb18_c2_open_paths_census |
| P1-6 10625 unreachable in unit tests | F10; sec 8 | contract_holdpages_retire_by_site_relay_on (child, VICTORY_RELAY=2); contract_route_default_is_late_unsplit; contract_relay_default_matches_launch_var; road retired_by_site |
| P2-1..P2-6 | F11-F16; sec 9 | as listed in sec 9 |

Nothing here is built, run or L5. Next per the user's order: build the count (one-commit stages
behind VICTORY_HOST_POOL_COUNT, default off), independent diff review, MAX reads, the probe, then
the sec 12 batch, reading the blind share first.
