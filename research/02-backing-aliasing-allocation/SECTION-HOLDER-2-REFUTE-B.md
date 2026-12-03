# SECTION-HOLDER-2-REFUTE-B: cost, evidence, and whether the tests can fail

Independent refute, lens (b), 2026-12-02. Documents only: no code, no build, no run, no commit, no post, no subagent.
Target: `ZEROCOPY-SECTION-HOLDER-2.md` (820 lines), read against `ZEROCOPY-SECTION-HOLDER.md` (design + REFUTE), the
current tree `W\build-substrate-wire` at 5e81405fd, `docs/contracts/`, `docs/anchors/LOCK_ORDER.md`, the notes graph
and the WORKBOARD tail. Labels as in the target: KIT / MEASURED / CODE / THEIRS / DESIGN / GUESS.

**Verdict: BUILD THE COUNT ONLY.** The revision answers the six P0 of the -1 refute in the text, each with a named
test and a control, and the identity model it adopts is real in our tree (checked below). It does not survive this
lens clean: its new lock plan deadlocks against locks the title's own fault and mapping paths already hold (P0-1,
P0-2), and none of its eleven bars can tell whether the holder is cheaper than the copy-back it removes (P1-1). Those
are text fixes, but P0-1/P0-2 must be rewritten and re-refuted before S0a (the engine) or any holding stage. S0
(the count) may be built with the changes in P1-2..P1-5, because its two central counters are blind as written.

---

## 1. Cost (the lens's first question: milliseconds against today, not megabytes)

### 1.1 What the design claims, and what is sound

- The claim: section pages are answered by the guards' clean bit, so the section class pays no `GetWriteWatch` walk,
  and the holder therefore dodges the 3.74 ms / 3428 MB asking that parked the per-mapping substrate (MEASURED run
  142909). **Sound for the walk.** CODE: `ask_run` (watch.rs:1533) only calls `kernel_written` when the range is not a
  known view; a view range is asked and refused by the kernel or skipped with `VICTORY_SKIP_VIEW_ASK=1`
  (perf.rs:293-315, watch.rs:2040-2047), and then the guards answer by bits (`published`, watch.rs:2629). No walk is
  performed over section pages under either setting. **But the sentence "ask_run asks the kernel only for non-view
  memory" is false as written:** with the default `SKIP_VIEW_ASK=0` the kernel *is* asked for a view range and refuses
  it (a syscall per range, then a halving split). The conclusion (no walk) survives; the mechanism sentence could lead
  a builder to remove the switch or to assume zero asking cost. P2.

- The claim does **not** establish a net win, and the design never prices the part it adds. The avoided substrate
  cost was a property of the substrate's class; the section holder pays a different bill. No line in the design gives
  a millisecond estimate for the holder, and section 8's P2 explicitly forbids reading frame times from the count run.
  So the one run the design gates on cannot answer the question this lens exists to ask: is the holder cheaper than
  the 10.4 ms it removes? That is P1-1.

### 1.2 The numbers the design has and does not use

- Prize (MEASURED, census wave 2, run 20261201-023028, **32 lists, copyall, world**): 10.8 MB put, 10.4 ms, 622 pieces
  a frame in section pages; all 2,698 in-scope pages at 3+ title addresses, 416 at 9-64 (15 %), 2,005 at 5-8 (74 %),
  274 at 3. Level 1 is quoted at up to 29 % of the row, about 3.1 MB and about 3 ms (GUESS of the design's, bytes
  follow blocks).
- Baseline config is **not stated**. The row was measured with copy-back all on (`copyall`). Today's default is batch
  11 (`unified_back 1` + `keep_stores 0`, -5.17 ms MEASURED), which already skips copy-back for GPU-read-only memory,
  and the experimental `WC_NO_BACK=2` takes copy-back from 25 MB to 0.5 MB (MEASURED, run 20261201-055020). If the
  would-be-held row under the shipped default is under R10's 2 MB bar, the design is moot for the config the user
  actually plays; if it is large, the count must show that number, not the copyall one. P1-7.
- Cost side, per frame, from MEASURED facts the design already has:
  - `arm` closes **one slot under every alias**, one `VirtualProtect` each (DESIGN, 6.1 step 4). C7 (kept by
    reference from -1) allows **200 first holds a frame**; the census says a held page typically has 5-8 aliases and
    up to 64. That is 1,000 to 1,200 protection calls a frame typically, up to 12,800 worst case.
  - Today's protection changes already cost **6-8 ms a frame** normally, 599.3 ms in the freeze, with one
    `VirtualProtect` under the guards' lock measured at **4.24 s** (MEASURED, MAX-HOLDER-2 lines 9-14, 31). The added
    protects are on the same paths and the same lock (P0-1). Even at the low end (5 aliases, 200 holds) the added
    bill is plausibly a whole milliseconds to several; the design has no allowance for it.
  - Against that, holding removes the per-frame asking of those same blocks and their alias protects, which is a
    saving the design does not claim either. The net protection cost is genuinely open in both directions, and it is
    measurable: the diagnostics already print "blocks made read-only" and "ms changing protections" per frame
    (host.rs:14192, watch.rs ASKS[8]); the count build can print them under the shadow rule.
  - Touches: each fault on a held backing lands **64 KiB** (read-back plus merge), against today's 17.4 KiB average
    piece. R7's 20 touches a frame is 1.3 MB of read-back plus merge, affordable; the census's 130 CPU write faults a
    frame are on pages the CPU writes, which refuse the hold, so the bar is plausible but must be counted.
  - Level 2/3 bring-current: one owner-to-B card copy per (copy, block) use, plus the barriers that order it before
    the reader and after the owner. C6 counts uses, not copied MB or barrier count; the CPU cost of issuing those
    copies sits on a frame already spending 31.8 ms in list steps and 13-14 ms in descriptor sync (MEASURED, live log
    03:3x). Unpriced.
  - Per-decision cost: level 2/3 needs the backing of each decided block (a `Views.views` lookup plus `pages_of`, up
    to 64 entries and a Vec clone), about 7,900 decisions a frame, plus the bind hook on every bind (P0-4). The
    design's P2 admits "C1/C6 add a VIEWS read" and then bars the count run from frame times, which is precisely the
    run that would measure it.

**Smallest fix for P1-1:** S0 prints one cost table a frame: would-be-held MB and the ms it stands for (MB x 0.96,
the 10.4/10.8 ratio), first holds, aliases per hold, protection calls, the probe's measured microseconds per protect
and per give-back, landings, read-back MB, binds, VIEWS lookups. Add bar **R12**: projected added ms (protections +
landings + binds at the probe's measured unit costs) must be at most half the projected saved ms, else no stage above
S0. Keep the paired A/B as the final word, but do not let a volume-only count authorise S1-S7.

### 1.3 Does bring-current eat the gain?

Not at level 1, because level 1 has no other copy over any alias, so there is nothing to bring current (DESIGN, 6.1
step 2). At levels 2/3 it is unmeasured: what is known is uses per frame (C6), and a use is a 64 KiB card copy plus
an ordering point. The design is right to gate S4/S5/S6 on C1/C6. The weakness is that the gate is a count of uses
with no cost conversion, so "C6 is small" is not the same as "the copies are cheap", and the count cannot see
command-list or barrier cost at all. Folded into P1-1.

### 1.4 The 239 MB commit leak: MEASURED, and irrelevant here

MEASURED. inplace.rs:240-250 is our own probe on this PC (RTX 5080, driver 616.56): a 256 MiB section's heap on the
section itself left 239 MB of system commit after the process ended, one on a view none, and trustno1 measured the
same shape on a 3080/617.42. n=1 per route. It is a post-process commit leak, not a frame cost, and it bears only on
S9's heap choice; the design is right that the holder needs no heap. It should not be allowed to colour the holder's
cost case, and the "WC pool ~1,790 MB" used for R11 is sourceless (the 1,806 MB measured on the board is the private
heap's write-watch walk, a different object). P2.

---

## 2. P0: the new lock plan, which would hang the game

### P0-1. The stated order `VIEWS -> record -> GUARDS` is an ABBA against code that already takes `GUARDS -> VIEWS(read)`

**Sequence (CODE, current tree).**
- Thread A, a submission arming a backing: takes the inplace `VIEWS` write lock for the whole close (the design's
  P0-5 fix names "the current tree's `VIEWS` write lock, inplace.rs 392"), takes the backing record (design 1.2:
  "the record lock is taken UNDER the views' lock"), then closes the aliases, which needs the guards' lock to keep
  `PROTECTED`/`PUBLISHED`/`ALIASES` consistent (that is how `cover`/`protect_alias`/`open` work). Order:
  VIEWS(write) -> record -> GUARDS.
- Thread B, a title thread faulting or refreshing: holds the guards' lock (`Guards` behind `guards()`) and calls into
  `inplace`: `open` at watch.rs:4977 calls `crate::inplace::pages_of` at 5008; `cover` at 4806 calls `elsewhere`
  (1522) which calls `shown_elsewhere` (1526, inplace.rs:512). Order: GUARDS -> VIEWS(read).
- A waits for the guards' lock while B waits for the VIEWS read lock. Deadlock. It is a hang, not slowness, on the
  frame path, with the title's own threads on both sides.

Two more readings of the same sentence, both worse or ambiguous:
- If "above the guards' stripe" means the record is taken *before* the guards (the natural parent reading), then any
  path that holds the guards lock and must touch a record inverts. The design itself creates one: P0-1's
  `kernel_gate` is cleared in `pages_written` (xmem.rs:1361) "AFTER the notice", and the notice (`kernel_will_write` or
  `title_memory_written`) takes the guards lock internally. If the clear is done inside that guarded section, it is
  GUARDS -> record against the stated record -> GUARDS.
- If the order is actually `VIEWS -> GUARDS -> record` (record a leaf), that is safe against the existing code, but it
  contradicts the text, and it still holds VIEWS across the protect loop (P0-2).

**Also an evidence error:** the design attributes this order to `docs/anchors/LOCK_ORDER.md`. That file states no
order; it lists primitives and says proven invariants live in `docs/contracts/`, and `holders.rs:40` lists the five
locks (Views = `xmem` PHYSICAL, Mapping, Guards, Pages, Opening) without an order. The claim is uncited, and the
invented order is the one that deadlocks.

**Smallest fix (text).** Do not hold `VIEWS`, `MAPPING`, or `PHYSICAL` across the close. Snapshot the alias set under
a `views()` read (drop it); take the striped mapping lock (`title_memory_remapping_in`, watch.rs:6564) only to freeze
mappings of those addresses, then re-read the aliases under `views()` and drop it; close each alias with the guards'
lock, the way `cover`/`protect_alias` already do, or outside it with the existing `Arming`/`OPENING` discipline the
tree uses for exactly this race (`open_unlocked`, `armed_with_aliases`, `rest()`, `busy()`); drop the mapping permit;
re-check the backing's mapping epoch and, if a new alias appeared, land it and refuse. Make the record a **leaf** lock
taken only with no other lock of ours held, and clear `kernel_gate` after `title_memory_written` returns, outside the
guards' lock (conservative, no inversion). Name the two-thread test's interleaving with a test-only pause (see P1-4),
because without one the test passes with the deadlock present.

### P0-2. `MAPPING` held across the whole close re-creates the measured freeze class

**Sequence (CODE + MEASURED).** The design's P0-5 fix holds the mapping lock across the entire close loop, and the
close is N protection calls. Two ways this freezes:
- A title mapping call (`XMemMapPhysicalPages`, `map_alias` at xmem.rs:1827) takes `PHYSICAL` and then
  `title_memory_remapping_in` and holds both for the whole OS mapping. MEASURED: the views' lock held **7,384 / 2,753 /
  1,287 / 1,034 ms** by a holder, at the same moments as frame gaps of 7.4 / 2.8 s (run 20261201-060649). An arm that
  waits for the mapping lock is queued behind that: the submitting thread stalls for seconds.
- In the other direction, while arm holds the mapping lock across N `VirtualProtect` calls, every title mapping call
  waits for it, so the mapping call's own wait (measured at 56 / 457 ms on the views' lock, 600 / 839 ms in MAX-MORNING
  for the 12-01 freezes) grows by the close's duration. The 4.24 s `VirtualProtect` under the guards' lock
  (MAX-HOLDER-2) is the demonstrated worst case for one protect; a per-alias loop of them under a lock the title's
  mapping path needs is that shape with more exposure, which is exactly what MAX-HOLDER-2 exists to prevent. The
  design cites MAX-HOLDER-2 to promise "no record lock across a `VirtualProtect`"; the promise does not cover the
  locks that actually hold across the protects.

**Smallest fix (text).** Take the mapping lock only around the alias snapshot and the epoch bump, release it, close
the aliases, then re-check under it (P0-1's fix above). Budget: the close is N protects per first hold; either do the
protects under the guards' lock as `cover` does (with the measured cost counted in R12) or outside it with the
`Arming` bits, and say which.

---

## 3. P1

### P1-1. No bar can fail on cost, and the count run is barred from frame times
Section 1.2 of this refute. Bars R1-R11 gate on volume (MB, touches, uses, remaps) and R10's MB is the only money
number. **Smallest fix:** R12 as above; print the probe's own per-protect/per-give-back microseconds; allow the count
run's cost columns to be read (they are counters, not frame times) even while frame times stay out of count runs.

### P1-2. R2 is blind to the exact thing P0-2 fears: released copies
R2 asks for "another copy's write in the air: live / released / missed by the 256 scan". In the current tree a held
copy is found through `BUFFERS`/`LOOSE` (shadow.rs:9191, 9913, `lookup_with` 9408, `others_hold` 9291), and the
refute's P0-2 established that **Release removes the buffer from both tables with no wait for its flights**. S0 is
built from "the existing tables (Views.pages, BUFFERS/LOOSE, ...)". Therefore the released arm of R2 counts from a
source that by construction no longer holds released copies: it prints 0, passes the bar, and the count says nothing
about the hole. The design does not name any other source. **Smallest fix:** S0 enumerates in-flight landings
(the landing jobs / relay queue that keep the `Arc<Shadow>` alive) or adds a small released-flight registry filled at
Release and drained at landing; the must-fail is "a released copy's flight at another alias makes R2 nonzero" with the
registry removed (R2 goes 0 and the unit test red). Without this, R2 is a dead counter.

### P1-3. The probe contaminates the population it counts
S0 "probes 1-in-16 by the shadow rule", and the probe is "a protection change in count mode". In the port's shape an
armed block is made inaccessible and the title's next access faults; the *existing* guards then open it and note it
written (`open`, watch.rs:4977, clears `PUBLISHED` via `unguard`). So the probe's own armed blocks appear to the census
as title-written, exactly the state that refuses a hold (the "written" split, R6/C4), and their faults inflate R7's
"title touches". The design says our *holder's* faults must not feed the latch; it does not say the probe's
*title-caused* faults are excluded. Worse, "1-in-16 by the shadow rule" is not bounded by landings as the port's probe
was ("1 block in 16 made inaccessible after its landing"); 1-in-16 of a shadow set of thousands is a burst of
protections and faults that changes the run. **Smallest fix:** arm only candidates that also put bytes lately (the
design's own `landed_lately`), cap the arming at a printed number (say <= 40 a frame), tag armed blocks, and exclude
their next fault from R7/R6/C4 and from the "written" split; print the census both with and without the probe's own
landings.

### P1-4. The race tests are timing-blind
P0-5's `a_title_map_during_arming_is_not_left_open_over_a_held_backing` and P1-3's two-thread kernel test have no
deterministic interleaving. Their control ("drop the mapping lock; X4 stays open, test red") depends on the scheduler
landing a map inside the arming window; with the lock removed the test can pass by timing, so it cannot demonstrate
the bug it exists for. The project has been bitten by exactly this class (H's P0-4 test called `update` by hand and
passed). **Smallest fix:** a test-only pause point inside arm (after the alias snapshot, before the first close) and
inside `kernel_writing` (between the HELD look and `open`), driven by a channel; assert red with the lock/mark
removed and a deterministic run of the same test.

### P1-5. P0-1's second control cannot fail
"Drop the `kernel_gate` closing bar and arm during the fill; the fill's write fails on a no-access page." The
DirectStorage fill goes through `Section::window` (xmem.rs:667) and `page_window` (1291), which are **our own views of
the section**, not title aliases. `arm` closes the title addresses in `Views.pages`; our whole-section view is not in
that table (`beside`/`window` are inplace's own). So dropping the gate cannot make the fill fail; the control is
vacuous and would be read as proof. **Smallest fix:** delete it, or make the second control a title thread writing an
alias during the fill (which also exercises P1-3).

### P1-6. Every R bar is a "must print 0 (or a number)" with no positive control
A dead counter prints 0 and passes the bar: R1 (DS writes), R2 (released, see P1-2), R5 (shown twice inside one
buffer), R6 (owner took the whole block), R8 (kernel accesses), R9 (remaps). The 6 P0 tests each name a control; the
bars do not. **Smallest fix:** one line in the S0 row per R: the test or synthetic event that must make it nonzero
(for R5, a copy whose span shows one page twice; for R8, a file write over a would-be-held backing), and that the
counter's removal turns that test red.

### P1-7. The prize's config is unstated, and under the shipped default may be much smaller
Section 1.2. **Smallest fix:** R10 printed for the shipped default (`unified_back 1`, `keep_stores 0`, 256 and 32
lists) and for `copyall`, and the bar applies to the default.

### P1-8. R3's bar is circular
"0 older after the fence-order fix": the fence order is S7, built only after S1/S2, while R3 is a bar before anything
is held. **Smallest fix:** measure today's rate of older-after-newer landings into would-be-held backings (the eager
path exists today and is where the stretch lives), print it as the risk, and move the "0" bar to after S7.

### P1-9. P0-4's tests need a batch harness that does not exist yet
The tests are specified "through the batch, not by calling `update` by hand", which is right and is also the reason
H's test was blind. The design does not name the harness (a host submission path that lands and refreshes one batch)
or say it must be built in S0a. **Smallest fix:** name the harness and make its absence a test failure (the test
fails to compile, not to pass).

### P1-10. P0-3's test is a card test and is not labelled
"sample the texture; assert the new texels" needs the GPU. As a unit test it can only assert that `remapped` was
called at X2, which is not the claim (a descriptor told and a texture showing the bytes are different things).
**Smallest fix:** label it `#[ignore]` card test (the design's own convention) with a WARP/readback fallback, and keep
the note-level assertion as a separate, weaker test.

### P1-11. S0 and S1 must share one predicate
S0 "evaluates the level-1 rule as a shadow decision"; S1 "the eligibility test = `Shadow::landed`". If the two are
separate implementations, the count can pass while S1 holds nothing (the -1 port's failure mode, in reverse).
**Smallest fix:** one `decide`-shaped function over the existing tables used by both, plus a test that S0's decision
and S1's decision agree on the same state, with a disagreement control.

---

## 4. Would each named test pass if the claim were false?

Lettered P0 tests, with the design's own controls marked valid (V) or weak (W). Nothing here is a re-judgement of the
contract lens; it is only "can the test see the bug".

| Test | Passes if the claim is false? | Why |
|---|---|---|
| P0-1 DS fill keeps new bytes at 3 aliases | No, if the owner's bytes differ from the stream's | control (land on `pages_written`) is valid V; second control vacuous (P1-5) |
| P0-2 released flight refuses the hold | No, with a real Release path | control (drop released from `in_flight`) valid V; test must drive the real Release, not remove the Arc by hand W otherwise |
| P0-2 older piece never over newer | No | control (unconditional land-first) valid V; needs the fence plumbed to `piece_at`, which the current signature lacks (P2-6) |
| P0-3 texture at second alias shows new bytes | Only as a card test | unit form can pass by asserting a note; W (P1-10) |
| P0-4 clean second copy gets card bytes same submission | No, through the batch | control valid V; harness unnamed (P1-9) |
| P0-4 remap still tells other aliases | No | control (address-keyed `elsewhere`) valid V |
| P0-4 bind seen when nothing_new | No, through the batch | control valid V; harness unnamed |
| P0-5 map during arming | **Yes, by timing** | W (P1-4) |
| P0-5 same buffer two places refused at every level | No | control valid V; do not implement with the global `pages_twice` (P2-4) |
| P0-6 cut refresh not held | No | controls valid V; `Shadow::landed` is per copy, so another copy's asking cannot satisfy it (checked) |

P1-1..10: each names a control; P1-3's is a two-thread test (W, timing-blind, P1-4). P1-7's "a large buffer under 256
smaller ones is found by backing" is sound because `pages_of` (inplace.rs:535) enumerates every alias with no 64 cap
(only `shown_elsewhere` (512) and `views_of_section` (550) cap). P1-8's control is sound. P1-10's control is sound.

**The S0 count's blindness.** Beyond R2 (P1-2) and the probe (P1-3): the "would-be-held" definition S0 uses must be
the same function S1 ships (P1-11), and R6 needs *two* predicates (the new `Shadow::landed` rule and the old
`published` rule) to report "how much of the row the fix leaves"; the S0 row says it uses `Shadow::landed`, which makes
R6 print 0 by construction unless the old rule is also evaluated. Say so explicitly.

---

## 5. The bars R1-R11: measurable?

| Bar | Measurable in S0? | Control | Note |
|---|---|---|---|
| R1 DS writes | yes, pre-write hook (count mode) | missing (P1-6) | prints nonzero only if a DS request meets a candidate; fine |
| R2 released in flight | **no as specified** | missing | P1-2 |
| R3 older pieces | rate yes, "0 after the fix" no | missing | P1-8 |
| R4 texture slot / arena | slot yes, arena not traced | missing | arena is the fallback refusal (design's own "not checked") |
| R5 shown twice in one buffer | yes, `Views.pages` + copy span | missing | `pages_twice` is global (P2-4) |
| R6 whole-block take | yes with TWO predicates | missing | P1-11 |
| R7 touches read/write/early | yes, but the probe's faults must be excluded | missing | P1-3 |
| R8 kernel / foreign protect | kernel yes, foreign protect **blind** | missing | the exe imports no VirtualProtect (V9), but NvPresent64.dll does (board 3y); R8's arm is vacuous, not proof |
| R9 remaps | yes | missing | printed only |
| R10 MB by alias count / nothing | yes | missing | upper bound of what S1 would hold, not what it will; say so |
| R11 commit charge | arithmetic only, not measured | n/a | label GUESS; the pool size is unsourced (P2-5) |

R11 cannot be measured in the count run: the SEC_COMMIT pool does not exist there. Print the pool's bytes from
`Views.sections` and the free-RAM floor measured in the same run, and label the option choice as an estimate.

---

## 6. Evidence: what is load-bearing, and what depends on unverified native claims

**THEIRS.** The six identities, the run import, and the epoch/generation/last-fence semantics are THEIRS, unverified,
asked of procotos-art and not in hand (the design says so in section 10). **No correctness step at levels 1-3 depends
on them.** The epoch bump, generation retirement and last-fence authority are our own rules (1.4, 6.2), tested by our
own must-fail tests; if native bumped an epoch on a different event or tracked released flights differently, our
design would still honour our stated rule, and its tests would still catch our own bugs. What changes if native
differed is only the *claim* that this is how the console does it. So: stop citing native evidence as confirmation
("the identity model that native evidence confirms"); cite it as a prior and record that no test here is a
native-equivalence test. Overstating it invites accepting levels 2/3 without our own sync proof, which the design
does provide (1.4, I10) and should lean on instead.

**CODE claims checked and found true:**
- `Views.pages` (inplace.rs:366-370), `Views.views` (363), `Views.sections` (372, committed bool), `pages_of` (535,
  no 64 cap), `shown_elsewhere` (512, 2..=64), `views_of_section` (550, cap), `beside` (667), `beside_page` (703,
  `[usize; 8]`), `private_whole` (732). `pages_twice` exists and is global.
- `xmem::runs` (1173), `shown_at` (1320), `page_window` (1291), `write_physical` (1224), `pages_written` (1361),
  `Section::window` (667), pool `SEC_RESERVE` (1031), `map_alias` (1827).
- `dstorage::into_pages` (2405): fill at 2413-2417, `pages_written` at 2418, and `write_physical` then
  `pages_written` (2431-2439). The P0-1 order (fill before notice) is real.
- `land::Notes` (586), `Notes::ahead` (636), `flush` (649), `piece_at` (704). `watch::elsewhere` (1522),
  `landed_beside` (3843) which does note every other address and calls `descriptor::host::remapped` there.
  `note_landed` (3882), `block_published` (3935), `published` (2629), `kernel_writing` (6102), `views_mapped` (6236),
  `MANY_VIEWS` (4786), `cover` (4806), `protect_alias` (4838), `open` (4977), `came_back` (6417).
- `Shadow::landed` (8025) and `landed_ahead` (8055); `BUFFERS` (9191), `LOOSE` (9913), `lookup_with` (9408),
  `others_hold` (9291), `update` (6813), `nothing_new` callers in host.rs around 14900-15642.
- `inplace.rs` header 9-36 (the three heap routes, the 4.24 s precedent, tile mappings removing the device, the
  239 MB probe at 240-250), `from` (215), `open` (225), `section_by_view` (255), `open_section` (273).

**The backing key survives the attack I expected to break it.** A page-mapping copy maps a source slice's physical
pages at a destination address in another section's view; `change`/`map` register the destination through
`title_memory_view` with the **source** slice's `section.handle` and `slice.index * PAGE` (xmem.rs:2224, 2376), not the
destination section's. So the same physical page shown through two sections lands in the same `Views.pages` entry,
and `(section, offset)` really is the physical page for section memory. The design's (b) holds.

**CODE errors in the design:**
- **Units (P2):** `Shadow`'s `copied.pages` is one entry per `watch::PAGE` = **64 KiB** (shadow.rs:25 imports
  `watch::PAGE`; watch.rs:36; `CopiedState` shadow.rs:27), not per 4 KiB. The design's P0-6 text ("`copied.pages` is
  per 4 KiB page", "every 4 KiB page of the 64 KiB block") is wrong; the fix is unaffected because the single entry is
  the whole block, which is what `Shadow::landed` checks. Fix the wording so the builder does not add a per-4 KiB
  check that cannot exist.
- `ask_run` "asks the kernel only for non-view memory" is false without `VICTORY_SKIP_VIEW_ASK=1` (P2, section 1.1).
- `LOCK_ORDER.md` does not contain the order the design attributes to it (P0-1).
- `pages_twice` is "shown more than once, anywhere", not "twice inside one buffer"; using it for P0-5's refusal would
  refuse every aliased page and defeat the design (P2).

---

## 7. What I tried and could not break

- The no-walk cost claim (section 1.1): sound for the walk, with the sentence error noted.
- The "one home per physical backing" key under page-mapping copies and scatter views (section 6): sound.
- The exhaustive alias query (P1-7): `pages_of` has no cap, so an exhaustive query exists without new tables.
- `Shadow::landed`'s whole-block semantics and its per-copy nature: a partial refresh leaves the copy's entry 0, and
  another copy's asking cannot set it. P0-6's fix is implementable as stated.
- Level 1 having no bring-current cost: true by construction (no other copy over any alias).
- The "section pages pay no walk" claim under either `SKIP_VIEW_ASK` setting.
- Option D being dead on these heaps (MEASURED header, inplace.rs:31-32).
- The design's separation of the holder from the substrate and from the S9 heap: correct and worth keeping.

## 8. What was NOT checked

- No build, run, card test, check.py, or code edit. No game touched; the user's session was not touched.
- `ondemand.rs` and the port bae0aa673 are absent from this tree; I did not read them or H's 24 tests.
- I did not trace `memory.rs` (the by-address arena), the queue/flight plumbing that would carry a fence into
  `piece_at`, every writer of a copy's card buffer (P1-8), or `alias_protect_unlocked`/`open_unlocked` in full.
- `docs/contracts`: spot-checked CP-A25, LD-A1/A2/A7/A8/A11/A16, WT-A1/A9, MEM-A1/A14/A16/A33, GX-A10 by id; the rest
  only as the design cites them.
- graphify-kit: one query; no kit page read for the physical-page and alias rules.
- Exa is not connected this session: no driver or D3D12 fact here is verified from the web; the driver facts are the
  tree's MEASURED header and Max-HOLDER-2/MAX-LOWPRIVATE-1, as the design says.
- The lock analysis is by reading only; no lockdep or freeze-holder run.
- I did not re-judge the contract/data-loss answers (lens a) or the correctness of `safecopy::merge`.