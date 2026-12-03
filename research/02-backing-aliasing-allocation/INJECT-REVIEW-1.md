# INJECT-REVIEW-1: independent diff review of the count injector (gates A2)

Review sub-agent, 2026-12-03. Not the author. Read: 5d0b7f78e (injector, safe CAS, sequence),
cb7744ddc (report lines, verdict, self-probe), 66ec9a5f1 (switch read before the views lock) on
max/count-batch, against PB18-COUNT-BUILD-1.md, PORT1-RECONCILED-DESIGN-5.md sec 2.3 and 3,
CONDUCTOR.md (reachability, vacuous zero), zero-copy.md PB-12/13/18, WT.md WT-A1.

Tests: NONE run by this review. At review time a game process was up (lock status: EYE,
victory.exe) and a MAX gate was active; the rules forbid cargo while a game runs. So no scratch
clone was made and there is nothing to remove. Every finding below is from code reading, with
file:line where it matters. Where a finding needs a test, the test is named, not claimed.

## Verdict: RUN WITH CHANGES

No P0. The injector cannot change or lose title bytes (ruling below). Two P1s must be closed
before A2's result is read: P1-1 is a small code change in the verdict (or, if A2 runs on the
current exe, an explicit reading rule that overrides line 2), P1-2 is a run condition.

## Rulings asked for

### Can the injector lose or corrupt title bytes? NO for the store itself; induced effects carried

- The store is `victory_safe_cas` (safecopy.rs, global_asm): `mov rax,[rcx]; mov rdx,rax;
  lock cmpxchg [rcx],rdx`. Success writes rdx, which equals the value the locked compare just
  found in memory. Failure loads the current value and, under the lock, writes that same current
  value back. Either way the value written equals the value present at the locked instant.
  A title store (any width, aligned or not) is ordered entirely before or after the locked
  8-byte RMW, so it is never undone. No fallback store exists: the routine has no second store,
  and `identity_cas` (safecopy.rs) only returns the routine's eax.
- Memory type: host title memory is write-back cacheable. xmem.rs:102-105 masks the title's
  protection to 0x1ff, dropping write-combine and no-cache. So the locked RMW is coherent and
  atomic against other cores and snooped DMA. (If that mask ever changes, this ruling must be
  redone: a locked RMW on WC/UC memory becomes a bus lock and the GPU-side reasoning changes.)
- Faults: the three instructions lie in `[victory_safe_cas_at, victory_safe_cas_after)`,
  registered in `failing_exit`. A read fault (unmapped, freed, NOACCESS) leaves at once through
  the failing exit (watch.rs:7735-7736) with no store. A write fault on a block the watch guards
  opens it and resumes AT the cmpxchg with rax/rdx unchanged, so the retry is still identity.
  A write fault on memory read-only for any other reason falls through the open loop to
  `writable(at)` false and the failing exit (watch.rs:7909-7913): ABORTED, no store. The
  store-beside path is skipped for our own instructions (`ours.is_none()`, watch.rs:7771), so the
  instruction is never emulated.
- "Reopen and recopy": the recopy is title memory read INTO our shadow and sent to the card. It
  never writes title memory, so there is no restore step that could undo a concurrent write. The
  premise of question 2 (a restore of prior bytes) does not occur in this design. The PB-12
  question reduces to the watch's existing open, refresh, re-arm cycle, which the injector only
  makes more frequent.
- Induced effects (carried, U_Lim, not a code fault): every effect of an injection (fault,
  opening at V views, block noted written, refresh, re-arm, write-watch bit) is what a title
  store of the SAME value to that word at that moment produces. Titles do rewrite identical
  values, so the watch must already be correct for this input. What is new is WHERE and WHEN:
  Q (sequence) and NEIGHBOUR words may be bytes the title never writes at that moment. See P1-2
  for the one configuration where that matters to the picture.
- Landing race: a landing (our GPU-to-title write) racing the identity CAS is not lost either:
  the locked compare sees the landed value, fails, and writes it back.

### Is the identity CAS identity on every path? YES

Success, failure, fault-then-retry, fault-then-abort: each path either stores the value present
at the locked instant or stores nothing. Verified by reading the asm and both handler exits. The
author's 200 000-iteration race test (contract_count_identity_cas_is_a_write) is a valid witness
for the no-clobber property on this CPU; global_asm emits the same bytes in debug and release,
so the property does not depend on the build profile.

### Assessment of the unproven timing cause (66ec9a5f1): NOT the cause; keep the change as hygiene

- In the timed test (victory-hle xmem.rs:3338-3389), `holdpages::on()` is first read at the first
  `title_memory_section` / `title_memory_view` call, which is `allocate(5)` and
  `XMemMapPhysicalPages(a, 4, ...)` at xmem.rs:3342-3347, BEFORE `asked = Instant::now()`. Inside
  the timed window the read is an initialised OnceLock load (nanoseconds) whether it sits inside
  or outside the lock. Moving it cannot change the window.
- The excess is quantised: each range sleeps 150 ms under the lock; the waiter arrives at 170 ms
  and should get in at about 300 ms (about 130 ms waited). 299-469 ms means one or two more ranges
  were missed. That is the signature of a lost handoff between ranges (the copy thread releases
  and re-takes the lock before the woken waiter runs), which depends on wake latency and load, not
  on nanoseconds of work.
- The counts do not separate the binaries. Probability that all 4 exceedances fall in the stage
  group by chance (hypergeometric): stage 4/45 vs after-fix 0/16, about 0.29; stage vs base 0/30,
  about 0.12; stage vs pre-stage 0/28, about 0.14. None is evidence; the fix is correlation only.
- OFF path under the views write lock after 66ec9a5f1: the four functions
  (title_memory_section, title_memory_section_gone, title_memory_view, views_gone) now test a
  local bool; the two new BTreeMaps stay empty with the count off (no allocation). No added work
  under that lock with the count off. Confirmed by reading.
- What would settle it: (a) interleaved ABAB runs of that single test, 100 or more per binary
  (92670e84d, 58de6a6a8, cb7744ddc, 66ec9a5f1), on an idle PC (no game, no other cargo), with
  exceedances compared by Fisher's exact test; (b) a timestamp per range release and per waiter
  acquire, to show a missed gap directly; (c) better: make the test deterministic (hand the lock
  over through an event between ranges instead of sleeps), which removes the flake for every
  branch. Until (a) or (b), record the cause as U_Lim (load-dependent handoff, most likely).

## Findings

### P1-1 The injected arm can print ANSWERED with nothing exercised (vacuous positive control)

`verdict` (holdpages.rs, cb7744ddc) under `run.injected` only checks misses, then runs the
E1/E2, raced and decile rules ONLY if `det + blind + missed >= E2_MIN`. There is no rule for
DETECTED == 0, no rule for the sequence never done, no rule for three-way below 400, no rule for
`ours_detected == 0`, no rule for `lock_held > 0`, and an all-ABORTED run is silent. Sequence:
A2 runs, every pick returns `no_target` (or every store aborts), the count's observers all run,
would_fire is above 0 or the blind share is under 0.20: line 2 prints `verdict=ANSWERED`. Line 1
prints `agree=NOT EXERCISED (...)`, but the verdict word is what gets read. This breaks the
design's PASS rule (sec 3.3: MISSED == 0 AND DETECTED > 0 AND SEQUENCE exercised AND deciles) and
CONDUCTOR's "no attempted violation is NOT EXERCISED, never a pass".

Smallest fix, inside `if run.injected` after the miss check:
- `lock_held > 0` -> INSTRUMENT BROKEN (production never holds one; a nonzero means a path does).
- `det == 0`, or `three < E2_MIN`, or `i.sequence[0] == 0`, or `i.sequence[1] + i.sequence[2] == 0`,
  or `o[OursDetected] == 0`, or `positions` sum 0 -> a NOT EXERCISED verdict (new word, or VOID
  with why `injector NOT EXERCISED: ...`). Never ANSWERED.
- Must-fail test: `verdict(.., &Injections::default(), .., &Run{ injected: true, .. })` with every
  observer satisfied MUST NOT return Answered or Unanswerable; FAILS on cb7744ddc as written.
If A2 runs on the current exe instead: the run recipe must state that line 2's verdict is NOT
read for the injector; the injector PASS is read only from line 1 by the criteria in "What the
road arm must show" below.

### P1-2 Run A2 only with copy-back by class off (as A1), checked in env.txt

memclass.rs:48-54: with `VICTORY_UNIFIED_BACK` on and `UNIFIED_KEEP_STORES` 0 (its default), a
page the title wrote in a copy with shader writes left goes up WHOLE over what shaders left (the
documented 11-28 write hole). An injection is a title-equivalent write, so it can trigger that
path on pages and at moments the title itself would not, and the card then holds pre-shader
bytes where shader results were: a picture change caused by our instrument. Not a CAS fault;
a run condition. Fix: A2 environment identical to A1 plus INJECT_MS only; confirm in env.txt
that `VICTORY_UNIFIED_BACK` is unset or 0. The user watches the picture on A2; any visible
difference from A1 ends the run. This review did NOT trace the default (unified_back 0) refresh
path to closure for the same effect; it is carried as U_Lim, equal to a same-value title store.

### P2-1 The no-lock must-fail is real but proves a different deadlock than it says

contract_count_injector_holds_no_lock_at_cas uses `watched(PAGE64)`, write-watched private
memory, which never faults (the test's own last line expects ClassifiedBlind, i.e. no fault).
With the check removed, `inject_inner` calls `alive()` under the caller's `with_table`, which
re-locks TABLE on the same thread: that self-deadlock is what the watchdog catches, before the
store is reached. So: deterministic, not watchdog luck (a std Mutex re-lock on one thread blocks
or panics; both fail `recv_timeout`), and the refusal is shown to be live. But the handler path
(store faults, handler takes TABLE) is not exercised. Fix: run it on a guarded view (as in
three_way) with a test-only flag that takes TABLE only around the CAS, so the deadlock, if the
check goes, is the handler's. Production holds nothing at the store: the injector is its own
thread; `pick`, `alive`, `with_table` and `injections_mut` all release before the CAS;
`watch::writing` in OURS mode returns no guard. Verified by reading. `locks_held` sees only the
count's and the book's locks; the watch's guards lock, the views lock and the submission mutex
are never taken by the injector thread outside the handler, by construction.

### P2-2 The sequence's Q store is booked as a title neighbour

`sequence()` stores to Q with INJECTING 0, so `on_fault` books its opening as cause NEIGHBOUR and
counts it in faults_seen. The blind time it induces on P lands under the title's cause. Fix: set
INJECTING (a token) or `cause_scope(cause::INJECTOR)` around Q's CAS.

### P2-3 The production `sequence()` is not unit-tested

contract_count_blind_after_neighbour_open_injected drives the user's sequence correctly through
the REAL opening path (a write from a second thread faults into on_write; precondition
faults_seen == 1 asserted) and the control half re-arms with the real `guard()` and gets
DETECTED. But it calls `inject_at` by hand; the road function `sequence()` (Q choice by
`with_part`, the Q page base, `armed_between`, the binning) is never called by a test. Also: a
RACED P, or a DETECTED P with a re-arm after `armed_between` was read, is binned as sequence
"missed", which forces INSTRUMENT BROKEN (conservative, a false alarm, not a false pass); and
`with_part` on a Private key is untested. Fix: one test calling `sequence(&p)` on a guarded view
with P held and Q free, asserting sequence[0] == 1 and sequence[1] == 1; bin Raced on its own.

### P2-4 Modes fall back silently and outcomes are not split by mode

`start_injector`: `pick(mode).or_else(|| pick(Held))`, then `inject_at(&target, mode)` with the
ORIGINAL mode. An ALIAS draw with no second view becomes a Held injection labelled Alias. Outcomes
are counted only in aggregate, so the alias road positive (design sec 1, sec 3.2) is invisible.
Fix: pass the mode actually picked and count outcomes per mode (alias detected > 0 is the road
witness for the physical key).

### P2-5 Check the page before the store

The title may keep PAGE_GUARD on its memory (xmem.rs:102 keeps 0x100). The CAS's read of a guard
page consumes the title's one-shot guard (the OS clears it before dispatch) and then aborts: a
title-visible protection change. And every abort is an AV that VEHs registered after ours with
first=1 see before ours (lazy.rs:929 lands its page, title-equivalent; any handler the title
adds: U_Lim). Fix: VirtualQuery before the CAS; skip (count `skipped`) unless MEM_COMMIT and
Protect is exactly PAGE_READWRITE or PAGE_READONLY with the watch's guard, never PAGE_GUARD,
WRITECOPY, EXECUTE or NOACCESS. The failing exit stays as the backstop for the race after it.

### P2-6 The cost is stated but not reported

Design sec 3.5 asks for `inject_cost_us` on the count line; it is not implemented (no match in the
tree). The note's figure (about 2V protection changes and V x 64 KiB recopied per DETECTED or
OURS injection, plus the Q opening of each sequence; nothing extra for CLASSIFIED-BLIND) matches
the code. Fix: count injector openings and their OPEN/PROTECT ns on line 1. Until then A2 is
never a timing arm (the note says so; keep it).

### P2-7 The count's switch can be read first inside the fault handler

`holdpages::on()` is called at the top of the write-fault branch (watch.rs:7753). If no
section/view call came first in a process, the first environment read (lock and allocation)
happens inside the VEH, on the OFF path too. The handler's own convention reads switches in
`install` ("not first inside the handler", watch.rs:7922-7923). Fix: call `holdpages::on()` (and
`inject_ms()`) inside `INSTALLED.call_once` beside `wtaudit::on()`.

### P2-8 Self-probe scope

The runtime probe covers the guarded-view fault and the write-watch bit, not the no-clobber race
(design 3.7). Acceptable because global_asm is profile-independent (named, not hidden). The probe
runs inside the frame meter on its thread with no `locks_held` check; one fault through the
handler on our own view. Low risk; name it.

## Answers to the six named concerns

1. Own thread, no lock at the CAS: TRUE in production (P2-1 for the test's mechanism). No direct
   dereference of title memory: TRUE; the only access is the safe routine (P2-5 for guard pages).
2. Cost: as stated, not free, not reported (P2-6). Cannot corrupt title bytes: TRUE. The recopy
   restores nothing into title memory; there is no PB-12 restore race on our instrument.
3. Identity on every path: TRUE (ruling above). No plain-store fallback exists.
4. Three-way semantics: CLASSIFIED-BLIND is never counted as a detection (E2 and the verdict keep
   it apart; the code comment says so). MISSED includes a fault S1 did not count. But PASS does
   NOT require a detection or any attempt: P1-1.
5. The deterministic sequence uses the REAL opening path and the control half re-arms through the
   real guard: TRUE. The road function itself is untested: P2-3; Q booked as neighbour: P2-2.
6. What the unit tests do NOT establish: Poisson arrival independence and the hold-window
   position spread (positions are only filled at fixed moments in tests); PASTA unbiasedness of
   E2 under the injector's own induced blindness; Phys keys on real title sections through the
   runtime; the alias mode (no unit test injects through a second view); RACED, DROPPED, ABORTED
   on live timing; `sequence()` itself; behaviour with map_decouple 3 or guard_lock_split, where
   a title fault may wait on the injector's opening outside the lock (a wait on our work, as for
   any other opener; WT-A1 not newly broken); title VEHs; the release handler beyond the probe.

## What the road arm (A2) must show before any injection result is admitted

All on the same run, after the 60 s in-world gate of the note:
- line 2 `probe=pass`; verdict not VOID for an observer reason;
- inject: three-way (detected + classified_blind + missed) at least 400; detected > 0;
  missed == 0; ours_missed == 0; ours_detected > 0; lock_held == 0; aborted reported and small
  (any aborted count is a page that vanished or was protected by someone else: list it);
- sequence: done > 0, not_exercised reported, sequence missed == 0, blind + rearmed == done minus
  the dropped and aborted ones;
- raced / (three-way + raced) at most 0.01; positions placed > 0 and no tenth above 0.25;
- E1 inside E2's Wilson 95 % interval;
- the environment identical to A1 plus INJECT_MS (P1-2), and the user saw no picture difference.
Missing any one: the injector result is NOT EXERCISED (or INSTRUMENT BROKEN for a miss), never a
pass. The UNINJECTED arm's E1 stays the figure carried forward.

## 8. OFF is behaviour-identical, not machine-code-identical: ACCEPTABLE

The rule's purpose is that the old path behaves byte-identically (same outputs, same side
effects, no added lock, allocation, kernel call or wait). No runtime switch can keep machine code
literally identical; every other switch in this tree adds a branch too. Read: every hook starts
with `on()` or an empty `Vec::new()` / `None`; the views lock now holds only a bool test
(66ec9a5f1); `start_injector` is only reachable with the count on and INJECT_MS > 0. Remaining
gap: the first environment read may land in the VEH (P2-7). With P2-7 fixed the deviation is
acceptable for a count arm; keep it named as the author did.

## Limits of this review

U_Lim: the default refresh path under injector-induced dirtying (P1-2 last sentence); title VEHs;
the timing flake's cause. H_Lim: PB-13 only (GPU DMA writes name no dirty bit), unchanged by the
injector. Nothing here is declared impossible.
